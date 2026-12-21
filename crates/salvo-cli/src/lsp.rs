//! `salvo lsp`: a language server speaking LSP over stdio [cli-lsp].
//!
//! The server reuses the `analyze` pipeline ([cli-analyze],
//! `analysis::analyze_sources`) on every document event — the compiler is
//! fast enough at Salvo-project scale that there is no incremental state:
//! open-editor buffers are handed to the pipeline as an overlay and the
//! whole workspace is re-checked.
//!
//! Supported: publish-diagnostics on open/change/close/save (with
//! clearing), hover showing the checker's type for the smallest
//! expression under the cursor (`Checked::expr_ty` [diag-structured]),
//! and go-to-definition [lsp-definition].
//! Positions are converted between byte offsets (Salvo spans) and UTF-16
//! line/character pairs (the LSP default encoding).

use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use lsp_server::{Connection, Message, Notification, Request, Response};
use lsp_types::notification::{
    DidChangeTextDocument, DidCloseTextDocument, DidOpenTextDocument, DidSaveTextDocument,
    Notification as _, PublishDiagnostics,
};
use lsp_types::request::{
    CodeActionRequest, Completion, DocumentHighlightRequest, ExecuteCommand, GotoDefinition,
    Formatting, HoverRequest, OnTypeFormatting, PrepareRenameRequest, References, Rename, Request as _,
    SignatureHelpRequest,
};
use lsp_types::{
    CodeAction, CodeActionKind, CodeActionOrCommand, CodeActionParams,
    CodeActionProviderCapability, CompletionItem, CompletionItemKind, CompletionOptions,
    CompletionParams, CompletionResponse, Diagnostic, DiagnosticSeverity,
    DidChangeTextDocumentParams, DidCloseTextDocumentParams, DidOpenTextDocumentParams,
    DidSaveTextDocumentParams, DocumentFormattingParams, DocumentOnTypeFormattingOptions,
    DocumentOnTypeFormattingParams,
    GotoDefinitionParams, GotoDefinitionResponse, Hover,
    HoverContents, HoverParams, HoverProviderCapability, InitializeParams,
    Location, MarkupContent, MarkupKind, OneOf, ParameterInformation, ParameterLabel, Position,
    PrepareRenameResponse, PublishDiagnosticsParams, Range, RenameOptions, RenameParams,
    ServerCapabilities, SignatureHelp, SignatureHelpOptions, SignatureHelpParams,
    SignatureInformation, TextDocumentPositionParams, TextDocumentSyncCapability,
    TextDocumentSyncKind, TextEdit, Url, WorkDoneProgressOptions, WorkspaceEdit,
    CompletionTextEdit, DocumentHighlight, DocumentHighlightKind, DocumentHighlightParams,
    ExecuteCommandOptions, ExecuteCommandParams, InsertTextFormat, InsertTextMode, NumberOrString,
    ReferenceParams,
};

use salvo_core::{
    Checked, DefSite, FileDiagnostic, DeclId, ModulePath, ParamDeduction, Program, QualEffect, Ty,
};
use salvo_syntax::ast::{FnDecl, Item, QualSubject};
use salvo_syntax::diag::Severity;
use salvo_syntax::Span;

mod actions;
mod comptime;
mod namespace;
mod rename;

/// [lsp-stub] The command behind "Generate platform host skeletons".
const PLATFORM_GENERATE_COMMAND: &str = "salvo.platformGenerate";

use crate::analysis::{analyze_for_document_cached, Analysis};
use std::rc::Rc;
use crate::docs;

/// [lsp-debounce] How long the loop waits for the edit stream to go quiet
/// before analysing. Long enough that a run of keystrokes collapses into one
/// analysis, short enough to feel immediate once typing pauses. A fast typist
/// hits ~100ms between keys, so 120ms coalesces a burst without a visible lag
/// after the last keystroke.
const DEBOUNCE: Duration = Duration::from_millis(120);

/// [lsp-trace] Whether `SALVO_LSP_TRACE` is set in the environment: when it
/// is, the server logs every message it dispatches, every diagnostics
/// publish, and every debounce wake to stderr with a monotonic timestamp.
/// Computed once — reading the environment per message would itself be work
/// on the hot path we are trying to observe. The point is diagnosing a
/// runaway (100% CPU "while idle"): if the log scrolls with no edits, the
/// loop is being fed, and the line that repeats names the driver.
fn trace_enabled() -> bool {
    use std::sync::OnceLock;
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("SALVO_LSP_TRACE").is_some())
}

/// [lsp-trace] Milliseconds since the process started, for ordering trace
/// lines without pulling in a clock dependency.
fn trace_ms() -> u128 {
    use std::sync::OnceLock;
    use std::time::Instant;
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_millis()
}

/// [lsp-slow-dump] The wall-time past which `analyze_for` dumps the buffer it
/// was analysing (see `Server::dump_slow_pass`). Default 2000ms — well above a
/// normal whole-program pass (~0.5s at Salvo-project scale), so a dump means a
/// genuine runaway, not routine work. `SALVO_LSP_SLOW_MS` overrides it (`0`
/// dumps every pass, for testing). Read once; the env is not re-read per pass.
fn slow_dump_threshold() -> Duration {
    use std::sync::OnceLock;
    static MS: OnceLock<u64> = OnceLock::new();
    let ms = *MS.get_or_init(|| {
        std::env::var("SALVO_LSP_SLOW_MS")
            .ok()
            .and_then(|v| v.trim().parse::<u64>().ok())
            .unwrap_or(2000)
    });
    Duration::from_millis(ms)
}

/// [lsp-slow-dump] The single fixed pair of paths the slow-pass dump writes,
/// in the OS temp dir and **overwritten every time** so nothing accumulates:
/// the analysed source (`.sv`) and a metadata header (`.txt`).
/// `SALVO_LSP_SLOW_DIR` overrides the directory.
fn slow_dump_paths() -> (PathBuf, PathBuf) {
    let dir = std::env::var_os("SALVO_LSP_SLOW_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    (dir.join("salvo-lsp-slow.sv"), dir.join("salvo-lsp-slow.txt"))
}


/// A macro so the formatting cost is paid only when tracing is on.
macro_rules! lsp_trace {
    ($($arg:tt)*) => {
        if trace_enabled() {
            eprintln!("salvo lsp [{:>8}ms] {}", trace_ms(), format_args!($($arg)*));
        }
    };
}

/// [lsp-watchdog] Exit the process when our parent (the editor that spawned
/// us) dies, independent of stdin. The LSP transport already exits cleanly on
/// a clean stdin EOF, but a force-killed editor can leave the stdio pipe in a
/// state that never signals EOF — and then a server that is somehow busy
/// (the 100%-CPU report) spins forever, reparented to `init`, with nothing
/// left to tell it to stop. This watchdog is that backstop: a cheap poll of
/// the parent PID, and `exit(0)` the moment it changes.
///
/// Unix only (reparenting to PID 1 is the signal); a no-op elsewhere. Costs
/// one `getppid()` per second on a sleeping thread — negligible, and only
/// while the server runs.
#[cfg(unix)]
fn spawn_parent_death_watchdog() {
    extern "C" {
        fn getppid() -> i32;
    }
    // SAFETY: `getppid` is a trivial, always-safe POSIX call.
    let original = unsafe { getppid() };
    // A server started not from a parent process (`original <= 1`) has no
    // parent to watch — don't risk a spurious exit.
    if original <= 1 {
        return;
    }
    std::thread::Builder::new()
        .name("salvo-lsp-parent-watchdog".to_owned())
        .spawn(move || loop {
            std::thread::sleep(Duration::from_secs(1));
            // SAFETY: as above.
            let now = unsafe { getppid() };
            if now != original {
                // The editor is gone (reparented to init, or a new parent):
                // nothing we do matters now, so stop burning CPU.
                lsp_trace!("parent {original} is gone (now {now}); exiting");
                cleanup_std_copies();
                std::process::exit(0);
            }
        })
        .ok();
}

#[cfg(not(unix))]
fn spawn_parent_death_watchdog() {}

/// Runs the server until the client disconnects or asks for shutdown.
/// Backend-neutral, like `salvo analyze` [cli-analyze]: nothing a backend
/// selects participates in checking.
pub fn run() -> ExitCode {
    // [lsp-read-cache] Every edit loads the tree again: unchanged files are
    // not read again.
    salvo_core::source::cache_reads();
    match serve() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("salvo lsp: {err}");
            ExitCode::FAILURE
        }
    }
}

fn serve() -> Result<(), Box<dyn Error + Sync + Send>> {
    // [lsp-watchdog] Backstop against a server outliving its editor and
    // spinning (see the fn docs). Started before anything blocks.
    spawn_parent_death_watchdog();
    // [lsp-std-source] Sweep std-copy directories left by servers that exited
    // without cleanup (a hard kill). Each server's copies are per-pid, so a
    // directory whose pid is no longer a live process is safe to remove.
    sweep_dead_std_copies();
    let (connection, io_threads) = Connection::stdio();
    serve_connection(&connection, None)?;
    // The writer thread only terminates once its channel sender — owned
    // by the connection — is dropped; joining first would deadlock.
    drop(connection);
    io_threads.join()?;
    // [lsp-std-source] Remove the read-only std copies this server extracted
    // for navigation, so they do not accumulate in the temp dir across runs.
    cleanup_std_copies();
    Ok(())
}

/// [cli-lsp] The server over `connection`, from `initialize` to `exit`:
/// `salvo lsp` runs it over stdio, and the tests over an in-memory connection
/// (TESTS.md C6), handing in a cache warmed with std once for every server of
/// the test process ([lsp-check-cache]). With `None`, the server warms its own
/// on its first analysis.
pub fn serve_connection(
    connection: &Connection,
    warm: Option<std::sync::Arc<salvo_core::CheckCache>>,
) -> Result<(), Box<dyn Error + Sync + Send>> {
    let capabilities = serde_json::to_value(ServerCapabilities {
        // Full-document sync: the analysis re-reads everything anyway.
        text_document_sync: Some(TextDocumentSyncCapability::Kind(
            TextDocumentSyncKind::FULL,
        )),
        hover_provider: Some(HoverProviderCapability::Simple(true)),
        // Go-to-definition [lsp-definition].
        definition_provider: Some(OneOf::Left(true)),
        // [lsp-references] Every use of the name under the cursor, and its
        // occurrences in the open file highlighted as the cursor moves.
        references_provider: Some(OneOf::Left(true)),
        document_highlight_provider: Some(OneOf::Left(true)),
        // Quickfixes adding suggested imports [diag-import-suggest], the
        // fixes the checker's own diagnostics call for [lsp-quickfix], the
        // stubs a declaration is missing [lsp-stub], and organize-imports
        // [lsp-organize-imports].
        code_action_provider: Some(CodeActionProviderCapability::Options(lsp_types::CodeActionOptions {
            code_action_kinds: Some(vec![
                CodeActionKind::QUICKFIX,
                CodeActionKind::SOURCE_ORGANIZE_IMPORTS,
                CodeActionKind::REFACTOR,
            ]),
            ..Default::default()
        })),
        // [lsp-stub] Commands the server runs itself (`salvo platform generate`).
        execute_command_provider: Some(ExecuteCommandOptions {
            commands: vec![PLATFORM_GENERATE_COMMAND.to_string()],
            ..Default::default()
        }),
        // [lsp-completion] Functions in scope, and after a `.` the ones the
        // receiver can be the first argument of.
        completion_provider: Some(CompletionOptions {
            // `.` opens dot-field/dot-call completion; `[` opens the
            // doc-reference list inside a `//` comment's `[…]`, so a reference
            // auto-suggests as it is typed, the way code completion does
            // (user request 2026-10-14). `,` auto-suggests a struct literal's
            // remaining fields right after a just-typed field separator
            // (user request 2026-10-20) — the field-completion logic itself
            // already covered this position; only the auto-trigger was
            // missing, so writing `Person { name: "a", ` offers the rest
            // without a manual completion request.
            trigger_characters: Some(vec![".".to_string(), "[".to_string(), ",".to_string(), "/".to_string()]),
            ..Default::default()
        }),
        // [lsp-signature-help] The parameter list of the call being written,
        // one signature per overload, re-triggered on `(` and `,`.
        signature_help_provider: Some(SignatureHelpOptions {
            trigger_characters: Some(vec!["(".to_string(), ",".to_string()]),
            retrigger_characters: Some(vec![",".to_string()]),
            work_done_progress_options: Default::default(),
        }),
        // [lsp-rename] Rename-symbol, with `prepareRename` so the client
        // only offers it (and only highlights the renameable range) on a
        // name the server actually resolves.
        rename_provider: Some(OneOf::Right(RenameOptions {
            prepare_provider: Some(true),
            work_done_progress_options: WorkDoneProgressOptions::default(),
        })),
        // [lsp-comment-continuation] Continuing a `// `-prefixed comment on
        // Enter aligns to the comment's own paragraph start, not just past
        // `// ` — `// TODO: text` wraps its next line under `text`, where
        // `onEnterRules`' static `appendText` cannot reach (it can only
        // insert a fixed string, never one sized to the previous line's
        // content; user request 2026-10-20). Triggered on `\n`, since VS
        // Code requests on-type formatting using the FIRST character typed
        // on the new line, not the newline that produced it — see
        // `fn on_type_format`.
        document_on_type_formatting_provider: Some(DocumentOnTypeFormattingOptions {
            first_trigger_character: "\n".to_string(),
            more_trigger_character: None,
        }),
        // [lsp-format] The whole document, as `salvo fmt` formats it; no
        // range formatting.
        document_formatting_provider: Some(OneOf::Left(true)),
        ..Default::default()
    })?;
    let init_params: InitializeParams =
        serde_json::from_value(connection.initialize(capabilities)?)?;

    // The workspace root: the client's rootUri, falling back to the
    // current directory.
    #[allow(deprecated)] // rootUri itself is deprecated in LSP, still ubiquitous
    let root = init_params
        .root_uri
        .as_ref()
        .and_then(|uri| uri.to_file_path().ok())
        .unwrap_or_else(|| PathBuf::from("."));
    let root = root.canonicalize().unwrap_or(root);
    let snippets = init_params
        .capabilities
        .text_document
        .as_ref()
        .and_then(|t| t.completion.as_ref())
        .and_then(|c| c.completion_item.as_ref())
        .and_then(|i| i.snippet_support)
        .unwrap_or(false);
    // [lsp-rename-more] A module rename moves files: the client must apply
    // `documentChanges` with a `rename` resource operation.
    let file_renames = init_params
        .capabilities
        .workspace
        .as_ref()
        .and_then(|w| w.workspace_edit.as_ref())
        .is_some_and(|e| {
            e.document_changes == Some(true)
                && e.resource_operations
                    .as_ref()
                    .is_some_and(|ops| ops.contains(&lsp_types::ResourceOperationKind::Rename))
        });

    let mut server = Server {
        root,
        overlay: HashMap::new(),
        doc_uris: HashMap::new(),
        published: HashSet::new(),
        connection,
        dirty: false,
        warm: std::cell::RefCell::new(warm),
        cache: std::cell::RefCell::new(None),
        analyses: std::cell::RefCell::new(Vec::new()),
        std_analysis: std::cell::RefCell::new(None),
        snippets,
        file_renames,
    };
    server.main_loop()
}

/// [lsp-std-source] Delete the temp directory holding this build's extracted
/// std copies (`embedded_std_copy`). The copies are read-only, so clear each
/// file's read-only flag is unnecessary — `remove_dir_all` removes them
/// regardless on the platforms we target. Best-effort: a failure (another
/// server still using it, a permission quirk) is ignored, since the OS clears
/// its temp dir eventually anyway.
fn cleanup_std_copies() {
    let dir = crate::analysis::std_copy_root();
    // The extracted files are read-only; on some platforms `remove_dir_all`
    // refuses a read-only file, so clear the flag first (best-effort).
    if let Ok(entries) = walk_files(&dir) {
        for f in entries {
            if let Ok(meta) = std::fs::metadata(&f) {
                let mut perms = meta.permissions();
                #[allow(clippy::permissions_set_readonly_false)]
                perms.set_readonly(false);
                let _ = std::fs::set_permissions(&f, perms);
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Every regular file under `dir`, recursively (for clearing read-only flags
/// before removal). `Err` only when `dir` cannot be read.
fn walk_files(dir: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&d) else { continue };
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                stack.push(p);
            } else {
                out.push(p);
            }
        }
    }
    Ok(out)
}

/// [lsp-std-source] Remove std-copy directories (`salvo-std-<version>-<pid>`)
/// whose process is no longer alive — leftovers from a server that was hard-
/// killed before its own `cleanup_std_copies` ran. Best-effort; a directory
/// whose liveness cannot be determined is left alone. Unix checks liveness
/// with `kill(pid, 0)`; elsewhere it is a no-op (the per-pid dir still gets
/// cleaned on this server's own clean shutdown).
fn sweep_dead_std_copies() {
    let prefix = format!("salvo-std-{}-", env!("CARGO_PKG_VERSION"));
    let temp = std::env::temp_dir();
    let Ok(entries) = std::fs::read_dir(&temp) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        let Some(pid_str) = name.strip_prefix(&prefix) else { continue };
        let Ok(pid) = pid_str.parse::<i32>() else { continue };
        if pid == std::process::id() as i32 {
            continue;
        }
        if pid_is_dead(pid) {
            let dir = entry.path();
            if let Ok(files) = walk_files(&dir) {
                for f in files {
                    if let Ok(meta) = std::fs::metadata(&f) {
                        let mut perms = meta.permissions();
                        #[allow(clippy::permissions_set_readonly_false)]
                        perms.set_readonly(false);
                        let _ = std::fs::set_permissions(&f, perms);
                    }
                }
            }
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
}

/// Whether `pid` is definitely not a running process. Conservative: only
/// `true` when we can confirm the pid is gone, so a live or unknown process's
/// directory is never swept.
#[cfg(unix)]
fn pid_is_dead(pid: i32) -> bool {
    extern "C" {
        fn kill(pid: i32, sig: i32) -> i32;
    }
    // SAFETY: `kill` with signal 0 performs only the existence/permission
    // check, sending no signal. errno is not read; the return value suffices.
    let r = unsafe { kill(pid, 0) };
    if r == 0 {
        return false; // alive (and we may signal it)
    }
    // r == -1: either ESRCH (no such process -> dead) or EPERM (alive, not
    // ours). Distinguish via errno; EPERM means alive.
    std::io::Error::last_os_error().raw_os_error() == Some(/* ESRCH */ 3)
}

#[cfg(not(unix))]
fn pid_is_dead(_pid: i32) -> bool {
    false
}

/// [lsp-analysis-reuse] A hash of the open buffers an analysis saw, so a
/// patched buffer (completion's probe) is a different analysis.
fn overlay_hash(overlay: &HashMap<PathBuf, String>) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut entries: Vec<(&PathBuf, &String)> = overlay.iter().collect();
    entries.sort();
    let mut h = std::collections::hash_map::DefaultHasher::new();
    entries.hash(&mut h);
    h.finish()
}

struct Server<'c> {
    root: PathBuf,
    /// Open-editor buffers: canonical absolute path -> contents [cli-lsp].
    overlay: HashMap<PathBuf, String>,
    /// The URI each open document was opened under: diagnostics must be
    /// published against the client's own URI (clients compare exactly;
    /// canonicalization may have rewritten the path, e.g. macOS
    /// `/var` -> `/private/var`).
    doc_uris: HashMap<PathBuf, Url>,
    /// URIs we last published diagnostics for; publishing an empty list
    /// clears them client-side when they disappear.
    published: HashSet<Url>,
    connection: &'c Connection,
    /// [lsp-coalesce] A document changed since diagnostics were last
    /// published: they are published once the queue is drained.
    dirty: bool,
    /// [lsp-check-cache] A cache warmed with the embedded std alone, handed in
    /// or made on the first analysis: what `cache` starts from.
    warm: std::cell::RefCell<Option<std::sync::Arc<salvo_core::CheckCache>>>,
    /// [lsp-check-cache] What every file's parse, stamping, scopes, checking
    /// and IR analyses made, kept across analyses: an edit redoes only what it
    /// can have changed. A `RefCell` because the request handlers analyse
    /// through `&self`; the server loop is single-threaded, so there is never
    /// contention.
    cache: std::cell::RefCell<Option<salvo_core::CheckCache>>,
    /// [lsp-analysis-reuse] The analyses made since the last document event,
    /// by (project root, hash of the overlay analysed): a hover, a completion
    /// and a go-to-definition between two edits answer from one analysis
    /// instead of re-running the pipeline each (the pipeline record §7 step 1).
    /// Cleared on every document notification, which is also what re-reads
    /// the disk. A few entries, since completion analyses a patched buffer.
    analyses: std::cell::RefCell<Vec<(PathBuf, u64, std::rc::Rc<Analysis>)>>,
    /// [lsp-std-source] The standalone std analysis, built once: std does not
    /// change within a server run.
    std_analysis: std::cell::RefCell<Option<std::rc::Rc<Analysis>>>,
    /// [lsp-completion] The client renders snippets (`$0` placeholders) in
    /// completion items; otherwise an inserted arm is plain text.
    snippets: bool,
    /// [lsp-rename-more] The client applies file renames in a workspace edit.
    file_renames: bool,
}

impl Server<'_> {
    /// [lsp-coalesce] Edits only update the overlay; diagnostics are
    /// published once nothing is waiting. Each keystroke used to re-analyse the
    /// whole program before the next message was read, so a completion asked
    /// for after five keystrokes waited behind five analyses.
    ///
    /// [lsp-debounce] Publishing is also debounced: after the queue drains
    /// with edits pending, the loop waits for a short quiet period before
    /// analysing, and any message arriving inside that window is handled and
    /// resets the wait. A burst of keystrokes therefore produces **one**
    /// analysis, of the latest buffer — the whole-program check is the
    /// expensive step [cli-lsp], and running it once per burst instead of once
    /// per keystroke is what keeps diagnostics from trailing several edits
    /// behind. Requests (hover, completion, go-to-definition) are unaffected:
    /// they analyse on demand and always see the current overlay.
    fn main_loop(&mut self) -> Result<(), Box<dyn Error + Sync + Send>> {
        while let Ok(msg) = self.connection.receiver.recv() {
            if self.dispatch(msg)? {
                return Ok(());
            }
            // Drain whatever is already queued, then — if an edit is pending —
            // wait out a quiet period, absorbing any late-arriving messages so
            // only the final buffer state is analysed [lsp-debounce].
            loop {
                while let Ok(msg) = self.connection.receiver.try_recv() {
                    if self.dispatch(msg)? {
                        return Ok(());
                    }
                }
                if !self.dirty {
                    break;
                }
                // A message inside the window keeps the burst open; silence (or
                // disconnect — the outer `recv` exits next) ends it and we
                // publish. `recv_timeout`'s error does not distinguish the two,
                // but publishing on a disconnect is harmless.
                match self.connection.receiver.recv_timeout(DEBOUNCE) {
                    Ok(msg) => {
                        lsp_trace!("debounce wake: message arrived, burst continues");
                        if self.dispatch(msg)? {
                            return Ok(());
                        }
                    }
                    Err(_) => {
                        lsp_trace!("debounce quiet: publishing");
                        break;
                    }
                }
            }
            if self.dirty {
                self.dirty = false;
                self.publish_diagnostics()?;
            }
        }
        Ok(())
    }

    /// Handles one message. Returns `true` when it was a shutdown request and
    /// the loop should exit.
    fn dispatch(&mut self, msg: Message) -> Result<bool, Box<dyn Error + Sync + Send>> {
        // [lsp-trace] Name the message, so a flood of them (the 100%-CPU
        // "while idle" case) shows exactly what the loop is being fed.
        if trace_enabled() {
            let what = match &msg {
                Message::Request(r) => format!("request {}", r.method),
                Message::Notification(n) => format!("notification {}", n.method),
                Message::Response(_) => "response".to_string(),
            };
            lsp_trace!("dispatch {what} (dirty={})", self.dirty);
        }
        match msg {
            Message::Request(req) => {
                if self.connection.handle_shutdown(&req)? {
                    return Ok(true);
                }
                self.handle_request(req)?;
            }
            Message::Notification(note) => self.handle_notification(note)?,
            Message::Response(_) => {}
        }
        Ok(false)
    }

    fn handle_request(&mut self, req: Request) -> Result<(), Box<dyn Error + Sync + Send>> {
        match req.method.as_str() {
            HoverRequest::METHOD => {
                let params: HoverParams = serde_json::from_value(req.params)?;
                let result = self.hover(&params);
                self.respond(Response::new_ok(req.id, result))?;
            }
            GotoDefinition::METHOD => {
                let params: GotoDefinitionParams = serde_json::from_value(req.params)?;
                let result = self.goto_definition(&params);
                self.respond(Response::new_ok(req.id, result))?;
            }
            Completion::METHOD => {
                let params: CompletionParams = serde_json::from_value(req.params)?;
                let result = self.completion(&params);
                self.respond(Response::new_ok(req.id, result))?;
            }
            SignatureHelpRequest::METHOD => {
                let params: SignatureHelpParams = serde_json::from_value(req.params)?;
                let result = self.signature_help(&params);
                self.respond(Response::new_ok(req.id, result))?;
            }
            CodeActionRequest::METHOD => {
                let params: CodeActionParams = serde_json::from_value(req.params)?;
                let result = self.code_actions(&params);
                self.respond(Response::new_ok(req.id, result))?;
            }
            References::METHOD => {
                let params: ReferenceParams = serde_json::from_value(req.params)?;
                let result = self.references(&params);
                self.respond(Response::new_ok(req.id, result))?;
            }
            DocumentHighlightRequest::METHOD => {
                let params: DocumentHighlightParams = serde_json::from_value(req.params)?;
                let result = self.document_highlight(&params);
                self.respond(Response::new_ok(req.id, result))?;
            }
            ExecuteCommand::METHOD => {
                let params: ExecuteCommandParams = serde_json::from_value(req.params)?;
                let result = self.execute_command(&params);
                self.respond(Response::new_ok(req.id, result))?;
            }
            PrepareRenameRequest::METHOD => {
                let params: TextDocumentPositionParams = serde_json::from_value(req.params)?;
                let result = self.prepare_rename(&params);
                self.respond(Response::new_ok(req.id, result))?;
            }
            Formatting::METHOD => {
                let params: DocumentFormattingParams = serde_json::from_value(req.params)?;
                let result = self.format_document(&params);
                self.respond(Response::new_ok(req.id, result))?;
            }
            OnTypeFormatting::METHOD => {
                let params: DocumentOnTypeFormattingParams = serde_json::from_value(req.params)?;
                let result = self.on_type_format(&params);
                self.respond(Response::new_ok(req.id, result))?;
            }
            Rename::METHOD => {
                let params: RenameParams = serde_json::from_value(req.params)?;
                match self.rename(&params) {
                    Ok(result) => self.respond(Response::new_ok(req.id, result))?,
                    Err(message) => self.respond(Response::new_err(
                        req.id,
                        lsp_server::ErrorCode::InvalidRequest as i32,
                        message,
                    ))?,
                }
            }
            _ => self.respond(Response::new_err(
                req.id,
                lsp_server::ErrorCode::MethodNotFound as i32,
                format!("unsupported request `{}`", req.method),
            ))?,
        }
        Ok(())
    }

    fn handle_notification(
        &mut self,
        note: Notification,
    ) -> Result<(), Box<dyn Error + Sync + Send>> {
        // [lsp-analysis-reuse] Any document event may change what an analysis
        // sees (a buffer, or the disk behind a save or a close).
        if matches!(
            note.method.as_str(),
            DidOpenTextDocument::METHOD | DidChangeTextDocument::METHOD | DidCloseTextDocument::METHOD | DidSaveTextDocument::METHOD
        ) {
            self.analyses.borrow_mut().clear();
        }
        match note.method.as_str() {
            DidOpenTextDocument::METHOD => {
                let params: DidOpenTextDocumentParams = serde_json::from_value(note.params)?;
                if let Some(path) = file_path(&params.text_document.uri) {
                    self.doc_uris.insert(path.clone(), params.text_document.uri);
                    self.overlay.insert(path, params.text_document.text);
                    self.dirty = true;
                }
            }
            DidChangeTextDocument::METHOD => {
                let params: DidChangeTextDocumentParams = serde_json::from_value(note.params)?;
                // Full sync: the last change carries the whole document.
                if let (Some(path), Some(change)) = (
                    file_path(&params.text_document.uri),
                    params.content_changes.into_iter().last(),
                ) {
                    self.doc_uris.insert(path.clone(), params.text_document.uri);
                    self.overlay.insert(path, change.text);
                    self.dirty = true;
                }
            }
            DidCloseTextDocument::METHOD => {
                let params: DidCloseTextDocumentParams = serde_json::from_value(note.params)?;
                if let Some(path) = file_path(&params.text_document.uri) {
                    // Back to the on-disk contents.
                    self.overlay.remove(&path);
                    self.doc_uris.remove(&path);
                    self.dirty = true;
                }
            }
            DidSaveTextDocument::METHOD => {
                let _params: DidSaveTextDocumentParams = serde_json::from_value(note.params)?;
                self.dirty = true;
            }
            _ => {}
        }
        Ok(())
    }

    /// [manifest-discovery] The analysis a document belongs to: its
    /// project's source root, or the workspace root when no manifest is
    /// above it.
    fn analyze_for(&self, path: &Path) -> Option<Rc<Analysis>> {
        // [lsp-std-source] A copy of the embedded std the user navigated into:
        // analyse std as its own program so hover and go-to-definition work
        // *inside* std (its references resolve to other std files, which
        // `site_location` routes back to their read-only copies). Built on
        // demand, once — navigating within std is rare, and std does not change.
        if is_embedded_std_copy(path) {
            let mut std = self.std_analysis.borrow_mut();
            return Some(std.get_or_insert_with(|| Rc::new(crate::analysis::analyze_std())).clone());
        }
        self.analysis_with(path, &self.overlay)
    }

    /// [lsp-analysis-reuse] The analysis of `path`'s project with `overlay`
    /// as the open buffers: the one made since the last document event when
    /// there is one, else a fresh one, remembered.
    fn analysis_with(&self, path: &Path, overlay: &HashMap<PathBuf, String>) -> Option<Rc<Analysis>> {
        let root = match salvo_core::Project::find(path) {
            Ok(Some(project)) => project.src(),
            _ => self.root.clone(),
        };
        let key = overlay_hash(overlay);
        if let Some((_, _, hit)) = self.analyses.borrow().iter().find(|(r, k, _)| *r == root && *k == key) {
            lsp_trace!("analysis reused for {}", path.display());
            return Some(hit.clone());
        }
        let analysis = {
            let _t = salvo_core::timing::phase("analysis");
            Rc::new(self.fresh_analysis(path, overlay)?)
        };
        let mut analyses = self.analyses.borrow_mut();
        if analyses.len() >= 4 {
            analyses.remove(0);
        }
        analyses.push((root, key, analysis.clone()));
        Some(analysis)
    }

    fn fresh_analysis(&self, path: &Path, overlay: &HashMap<PathBuf, String>) -> Option<Analysis> {
        // [lsp-check-cache] The first analysis starts from std, warmed once.
        if self.cache.borrow().is_none() {
            let warm = self.warm.borrow_mut().get_or_insert_with(|| std::sync::Arc::new(crate::analysis::warm_std_cache(""))).clone();
            *self.cache.borrow_mut() = Some((*warm).clone());
        }
        // [lsp-slow-dump] Time the pass so a runaway (the 100%-CPU report) can
        // be caught in the act: an analysis slower than the threshold dumps the
        // exact buffer it was given to a single fixed file, overwritten each
        // time, so the transient editor state that no saved file reproduces is
        // captured without filling the disk. Timing is one `Instant`; the dump
        // only runs past the threshold.
        let started = std::time::Instant::now();
        let result = analyze_for_document_cached(
            path,
            &self.root,
            overlay,
            self.cache.borrow_mut().as_mut().expect("made above"),
        );
        let elapsed = started.elapsed();
        if elapsed >= slow_dump_threshold() {
            self.dump_slow_pass(path, elapsed);
        }
        match result {
            Ok(analysis) => Some(analysis),
            Err(err) => {
                eprintln!("salvo lsp: {err}");
                None
            }
        }
    }

    /// [lsp-slow-dump] Write the buffer that `analyze_for` was analysing when
    /// a pass ran long to a **single fixed path, overwritten every time**, so
    /// a slow pass can be reproduced from the exact (often unsaved) source that
    /// caused it. One `.sv` plus a `.txt` header (the path, elapsed ms, which
    /// other buffers were open); never accumulates. Any I/O error is ignored —
    /// this is a diagnostic, never a reason to disturb the server.
    fn dump_slow_pass(&self, path: &Path, elapsed: Duration) {
        let (sv_path, meta_path) = slow_dump_paths();
        // The source actually analysed: the open-editor overlay if there is
        // one (the transient state), else the on-disk file.
        let source = self
            .overlay
            .get(path)
            .cloned()
            .or_else(|| std::fs::read_to_string(path).ok())
            .unwrap_or_default();
        let ms = elapsed.as_millis();
        lsp_trace!("slow pass: {ms}ms analysing {}; dumping to {}", path.display(), sv_path.display());
        eprintln!(
            "salvo lsp: analysis took {ms}ms for {} (threshold {}ms); \
             buffer dumped to {} [lsp-slow-dump]",
            path.display(),
            slow_dump_threshold().as_millis(),
            sv_path.display()
        );
        let mut others: Vec<String> = self
            .overlay
            .keys()
            .filter(|p| p.as_path() != path)
            .map(|p| p.display().to_string())
            .collect();
        others.sort();
        let meta = format!(
            "salvo lsp slow-pass dump\n\
             document: {}\n\
             elapsed:  {ms}ms (threshold {}ms)\n\
             overlay:  {} open buffer(s){}\n\
             source dumped to: {}\n\n\
             This file is overwritten on every slow pass. To reproduce:\n\
             copy the .sv into a scratch project and run `salvo analyze`.\n",
            path.display(),
            slow_dump_threshold().as_millis(),
            self.overlay.len(),
            if others.is_empty() { String::new() } else { format!("\nother open buffers:\n  {}", others.join("\n  ")) },
            sv_path.display(),
        );
        let _ = std::fs::write(&sv_path, source);
        let _ = std::fs::write(&meta_path, meta);
    }

    /// Re-analyzes every project an open document belongs to and publishes
    /// diagnostics per file URI, clearing files that no longer have any
    /// [cli-lsp] [manifest-discovery].
    fn publish_diagnostics(&mut self) -> Result<(), Box<dyn Error + Sync + Send>> {
        let _t = salvo_core::timing::phase("publish");
        lsp_trace!("publish_diagnostics: analysing {} open doc(s)", self.doc_uris.len());
        // Every open document gets a publish — an explicit empty list
        // tells the client the file was re-checked and is clean, and
        // clears anything it showed before.
        let mut by_uri: HashMap<Url, Vec<Diagnostic>> = self
            .doc_uris
            .values()
            .map(|uri| (uri.clone(), Vec::new()))
            .collect();
        // One analysis per project root: documents under one manifest share
        // it, and a workspace holding several projects analyses each as its
        // own program.
        let mut done: HashSet<PathBuf> = HashSet::new();
        let docs: Vec<PathBuf> = if self.doc_uris.is_empty() {
            vec![self.root.clone()]
        } else {
            self.doc_uris.keys().cloned().collect()
        };
        for doc in docs {
            let Some(analysis) = self.analyze_for(&doc) else { continue };
            if !done.insert(analysis.root.clone()) {
                continue;
            }
            if analysis.project.is_none() && doc.is_file() && self.workspace_has_manifests() {
                // No manifest above this document, in a workspace that has
                // projects: the fallback is visible rather than silent, since
                // it is what makes a repository of several trees check as one
                // program. A workspace with no manifest anywhere is one
                // project, as it always was, and gets no note.
                if let Some(uri) = self.doc_uris.get(&doc) {
                    by_uri.entry(uri.clone()).or_default().push(Diagnostic {
                        range: Range::new(Position::new(0, 0), Position::new(0, 0)),
                        severity: Some(DiagnosticSeverity::INFORMATION),
                        // [diag-id] The text alone: the language server sends no ids.
                        message: salvo_syntax::messages::manifest_discovery_workspace_fallback(
                            salvo_core::MANIFEST_FILE,
                            &self.root.display(),
                        )
                        .text,
                        source: Some("salvo".to_string()),
                        ..Diagnostic::default()
                    });
                }
            }
            // [diag-std-hidden] The analysis left out what is located in the
            // embedded std; errors there show as one line on the document,
            // naming no std position.
            if analysis.std_errors > 0 {
                if let Some(uri) = self.doc_uris.get(&doc) {
                    by_uri.entry(uri.clone()).or_default().push(Diagnostic {
                        range: Range::new(Position::new(0, 0), Position::new(0, 0)),
                        severity: Some(DiagnosticSeverity::ERROR),
                        // [diag-id] The text alone: the language server sends no ids.
                        message: salvo_syntax::messages::diag_std_hidden_std_errors(analysis.std_errors).text,
                        source: Some("salvo".to_string()),
                        ..Diagnostic::default()
                    });
                }
            }
            for diag in &analysis.diagnostics {
                let file = &analysis.program.files[diag.file];
                if file.is_std && !file.is_shadow {
                    // Embedded std has no on-disk URI, and its diagnostics
                    // were dropped from the analysis [diag-std-hidden].
                    // [std-shadow] A shadowing file is on disk — the standard
                    // library being developed — so its diagnostics go to the
                    // editor like any file's.
                    continue;
                }
                // Open documents keep the URI the client opened them under
                // (clients compare URIs exactly).
                let (content, span) = (&file.content, diag.span);
                let path = analysis.root.join(&file.name);
                let uri = match self.doc_uris.get(&path) {
                    Some(uri) => uri.clone(),
                    None => match Url::from_file_path(&path) {
                        Ok(uri) => uri,
                        Err(()) => continue,
                    },
                };
                by_uri
                    .entry(uri)
                    .or_default()
                    .push(to_lsp_diagnostic(diag, content, span));
            }
        }

        let current: HashSet<Url> = by_uri.keys().cloned().collect();
        for uri in self.published.difference(&current) {
            self.send_diagnostics(uri.clone(), Vec::new())?;
        }
        for (uri, diagnostics) in by_uri {
            self.send_diagnostics(uri, diagnostics)?;
        }
        self.published = current;
        Ok(())
    }

    /// [manifest-discovery] Whether any `salvo.toml` lies under the
    /// workspace root (a few levels down), which is what makes a file with
    /// none above it worth a note.
    fn workspace_has_manifests(&self) -> bool {
        fn walk(dir: &Path, depth: u32) -> bool {
            if dir.join(salvo_core::MANIFEST_FILE).is_file() {
                return true;
            }
            if depth == 0 {
                return false;
            }
            let Ok(entries) = std::fs::read_dir(dir) else { return false };
            entries.flatten().any(|e| {
                let p = e.path();
                p.is_dir()
                    && !p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with('.'))
                    && p.file_name().and_then(|n| n.to_str()) != Some("target")
                    && walk(&p, depth - 1)
            })
        }
        walk(&self.root, 3)
    }

    fn send_diagnostics(
        &self,
        uri: Url,
        diagnostics: Vec<Diagnostic>,
    ) -> Result<(), Box<dyn Error + Sync + Send>> {
        let params = PublishDiagnosticsParams {
            uri,
            diagnostics,
            version: None,
        };
        self.connection
            .sender
            .send(Message::Notification(Notification::new(
                PublishDiagnostics::METHOD.to_string(),
                params,
            )))?;
        Ok(())
    }

    /// Hover contents for the position, as markdown: a `salvo` code block
    /// with the declaration or type, plus the doc comment of the
    /// declaration under the cursor [doc-comment].
    ///
    /// * a fn name — the full signature with inferred deductions
    ///   ([fn-ref-table]) and its docs;
    /// * any other declared name — its declaration line and docs, with a
    ///   **Fields** section for a struct [doc-struct-fields];
    /// * anything else — the checker's type for the smallest expression
    ///   under the cursor (`Checked::expr_ty`), which for a variable is
    ///   the type *known at that point*, qualifiers included
    ///   [doc-hover-narrowed].
    fn hover(&self, params: &HoverParams) -> Option<Hover> {
        let doc = &params.text_document_position_params;
        let path = file_path(&doc.text_document.uri)?;
        let analysis = self.analyze_for(&path)?;
        let checked = analysis.checked.as_ref()?;

        let view = doc_view(&analysis, &path)?;
        let offset = view.offset(doc.position);
        // [doc-example] Inside an example the hover is the example file's,
        // placed back at the comment.
        if let Some((example, at)) = example_view(&analysis, &view, offset) {
            let mut hover = self.hover_at(&analysis, checked, &example, at)?;
            hover.range = hover.range.map(|r| host_range(&analysis, example.file, view.content, r));
            return Some(hover);
        }
        // [lsp-namespace] A namespace's name, in its header or in a full name that goes through it.
        if let Some(hover) = self.namespace_hover(&analysis, &view, offset) {
            return Some(hover);
        }
        let hover = self.hover_at(&analysis, checked, &view, offset);
        // [union-decl] [lsp-hover] A bare type written as an arm of a union says so beneath its own hover.
        match analysis.arm_hovers.get(view.file).into_iter().flatten().find(|h| h.note && h.span.holds(offset)) {
            Some(note) => match hover {
                Some(mut h) => {
                    if let HoverContents::Markup(m) = &mut h.contents {
                        m.value = format!("{}\n\n---\n\n{}", m.value, note.markdown);
                    }
                    Some(h)
                }
                None => Some(markdown_hover(note.markdown.clone(), view.range(note.span))),
            },
            None => hover,
        }
    }

    /// The hover at `offset` of the analysed file `view` is about.
    fn hover_at(
        &self,
        analysis: &Analysis,
        checked: &Checked,
        view: &DocView<'_>,
        offset: u32,
    ) -> Option<Hover> {
        let file_idx = view.file;
        let link = self.doc_linker(analysis);

        // [comptime-fields] Inside a `comptime fn` body the checker has no
        // tables (the body is stamped, never checked as itself), so the
        // expansion's own record of each comptime name's type answers first:
        // `T is Struct`, `field: Field`, `field.type: Type`, `T.fields:
        // List<Field>`.
        let mut best_comp: Option<&salvo_core::CompHover> = None;
        for h in &analysis.comptime_hovers {
            if h.file == file_idx
                && h.span.holds(offset)
                && best_comp.is_none_or(|b| h.span.len() < b.span.len())
            {
                best_comp = Some(h);
            }
        }
        if let Some(h) = best_comp {
            // [doc-module] A `by` site names a module too: its docs follow the
            // comptime fn's.
            let module = h
                .module
                .as_ref()
                .and_then(|m| self.module_section(&analysis, m, file_idx, &link));
            let mut text = h.text.clone();
            // [lsp-comptime-help] The words about a compile-time name are the
            // model's own declaration's, not a copy of them here.
            if let Some((owner, member)) = &h.doc_of {
                if let Some(docs) = self.model_docs(&analysis, owner, member, &link) {
                    let code_end = text.find("\n```\n").map(|i| i + 5).unwrap_or(0);
                    text = format!("{}\n\n{docs}", &text[..code_end]);
                }
            }
            if let Some(section) = module {
                text.push_str("\n\n---\n\n");
                text.push_str(&section);
            }
            return Some(markdown_hover(text, view.range(h.span)));
        }

        // [doc-module] A module *name*: a `/` path the checker
        // resolved, or the module part of an `import` path. Its hover is the
        // module's own documentation — the file's leading comment — and where
        // the module lives.
        if let Some((span, module)) = module_at(&analysis, checked, file_idx, offset) {
            let module_file = module_file(&analysis, &module)?;
            let ast = analysis.program.modules.get(module_file)?;
            let source = &analysis.program.files.get(module_file)?.content;
            let scope = docs::DocScope {
                locals: Vec::new(),
                file: module_file,
                source,
                modules: &analysis.program.modules,
                link: &link,
            };
            let docs = docs::render(&ast.docs, &scope);
            let origin = self.module_origin(&analysis, module_file, file_idx);
            let exports = module_exports_section(ast, module_file, file_idx);
            return Some(markdown_hover(
                docs::hover_markdown(&format!("module {}", module.slashed()), &[docs, exports, origin]),
                view.range(span),
            ));
        }

        // [union-decl] [lsp-hover] A tag a union declaration writes: which union it is an arm of, and
        // with what payload.
        if let Some(h) = analysis.arm_hovers.get(file_idx).into_iter().flatten().find(|h| !h.note && h.span.holds(offset)) {
            return Some(markdown_hover(h.markdown.clone(), view.range(h.span)));
        }

        // [union-tag-scope] [lsp-hover] A use of a tag says which union it is an arm of.
        for site in &analysis.tag_sites {
            let Some((_, span)) = site.uses.iter().find(|(f, s)| *f == file_idx && s.holds(offset)) else { continue };
            if let Some(h) = analysis.arm_hovers.get(site.file).into_iter().flatten().find(|h| h.span == site.span) {
                return Some(markdown_hover(h.markdown.clone(), view.range(*span)));
            }
        }

        // A fn name under the cursor hovers as the full signature,
        // including inferred deductions [fn-ref-table].
        let mut best_ref: Option<(Span, DeclId)> = None;
        for (k, key) in &checked.fn_refs {
            let (file, span) = (&k.file(), &k.span);
            if *file != file_idx {
                continue;
            }
            if span.holds(offset)
                && best_ref.is_none_or(|(b, _)| (span.len(), span.node) < (b.len(), b.node))
            {
                best_ref = Some((*span, *key));
            }
        }
        // [lsp-import-fn-hover] The item name of an `import` is no reference
        // the checker recorded; when it names a top-level fn, the first
        // overload of that name in the imported module answers, and the
        // overload section lists the rest.
        if best_ref.is_none() {
            best_ref = import_fn_ref(analysis, checked, file_idx, offset);
        }
        if let Some((span, key)) = best_ref {
            if let Some(signature) = fn_signature(&analysis.program, &checked, key) {
                // [decl-id] The file the resolved fn is declared in.
                let key_file = checked.decls.file(key);
                let decl = checked.decls.fn_decl(&analysis.program.modules, key);
                let docs = decl.and_then(|decl| {
                    let source = &analysis.program.files.get(key_file)?.content;
                    let scope = docs::fn_scope(
                        decl,
                        key_file,
                        source,
                        &analysis.program.modules,
                        &link,
                    );
                    docs::render(&decl.docs, &scope)
                });
                // [qual-refn-docs] The refinements that apply *here* — in
                // the file the cursor is in, since that is what decides
                // which qualifiers are in scope — with their own docs
                // merged in. A refinement is written somewhere else
                // entirely, so this is the only place a reader can find it.
                let refinements = decl.and_then(|decl| {
                    let groups = checked.refinements.for_call(file_idx, key);
                    let source = &analysis.program.files.get(key_file)?.content;
                    let scope = docs::fn_scope(
                        decl,
                        key_file,
                        source,
                        &analysis.program.modules,
                        &link,
                    );
                    docs::refinement_section(groups, &scope)
                });
                // [lsp-fn-origin] Which module the *resolved* overload came
                // from. With overloading by scope ladder [fn-overload-scope]
                // this is load-bearing rather than decoration: `size` may be
                // std's, an import's, or this module's, and the signature
                // alone does not say which won.
                let origin = self.origin_section(&analysis, key_file, file_idx);
                // [lsp-hover-iter-fn] An `iter fn` reads as itself: no docs
                // or overload set of the generated halves (the step's name,
                // `next`, is shared by every iterator).
                let iter_fn = decl.is_some_and(|d| iter_fn_signature(&analysis.program.modules[key_file], d).is_some());
                let docs = if iter_fn {
                    decl.and_then(|d| iter_fn_minter(&analysis.program.modules[key_file], d)).and_then(|m| {
                        let source = &analysis.program.files.get(key_file)?.content;
                        let scope = docs::fn_scope(m, key_file, source, &analysis.program.modules, &link);
                        docs::render(&m.docs, &scope)
                    })
                } else {
                    docs
                };
                // [lsp-hover-overloads] The rest of the overload set, so the
                // resolved signature reads as *a choice* rather than as the
                // only candidate.
                let others = decl.filter(|_| !iter_fn).and_then(|d| {
                    self.overload_section(
                        &analysis,
                        file_idx,
                        // [fn-reach] The base name: what a bare call of it reaches.
                        d.name.name.rsplit('.').next().unwrap_or(&d.name.name),
                        DefSite {
                            file: key_file,
                            span: d.name.span,
                        },
                        &link,
                    )
                });
                return Some(markdown_hover(
                    docs::hover_markdown(&signature, &[docs, refinements, origin, others]),
                    view.range(span),
                ));
            }
        }

        // [alias] An alias's name, declared or used: the place it names,
        // and its type, before the field's own hover.
        if let Some(hover) = alias_hover(analysis, checked, view, offset) {
            return Some(hover);
        }

        // Any other declared name: the declaration under the cursor, or
        // the declaration a name refers to [lsp-definition].
        if let Some(hover) = self.declaration_hover(&analysis, &checked, &view, offset, &link) {
            return Some(hover);
        }

        // [node-id] The smallest expression under the cursor; of two at one
        // span, the outer (numbered first).
        let mut best: Option<(salvo_core::check::Key, &Ty)> = None;
        for (k, ty) in &checked.expr_ty {
            if k.file() != file_idx || matches!(ty, Ty::Unknown) {
                continue;
            }
            if k.span.holds(offset) && best.is_none_or(|(b, _)| (k.span.len(), k.span.node) < (b.span.len(), b.span.node)) {
                best = Some((*k, ty));
            }
        }
        let Some((at, ty)) = best else {
            return self.comptime_body_hover(analysis, view, offset, &link);
        };
        let span = at.span;
        // [let-const] A `const` local reads as its declaration would:
        // `const str: Mut Str`.
        let const_name = checked
            .const_names
            .contains_key(&at)
            .then(|| view.content.get(span.start as usize..span.end as usize))
            .flatten();
        let shown_as = |line: String| match const_name {
            Some(name) => format!("const {name}: {line}"),
            None => line,
        };
        // A fate-linked (derived) variable presents its compiler
        // qualifier: the type line carries a bare `proj`, and the
        // qualifier's parameters (roots, binding sites) follow as
        // on-request detail [fate-link] (progressive disclosure — user
        // decision 2026-09-02).
        if let Some(reads) = checked.fate_reads.get(&at) {
            let roots: Vec<String> = reads
                .iter()
                .map(|r| {
                    let pos = view.range(r.bind.span).start;
                    // [fate-field-disjoint] Name the storage actually
                    // shared: a link to `p.name` is not a link to all of
                    // `p`, and the hover must not overstate it.
                    let place = match &r.path {
                        Some(path) => format!("{}{}", r.root, path),
                        None => r.root.clone(),
                    };
                    format!(
                        "`{}` (bound at {}:{})",
                        place,
                        pos.line + 1,
                        pos.character + 1
                    )
                })
                .collect();
            let detail = format!(
                "Compiler qualifier `proj` — shares fate with {}. Reads are \
                 free; moving or mutating it is rejected; `copy(...)` makes an \
                 independent value.",
                roots.join(", ")
            );
            // [proj-type] The prefix is skipped when the *type* already leads
            // with a `proj` — a `get` result is `(T in list)?`, and
            // the fate link and the declared borrow are the same claim, so
            // prefixing one anyway read `((T in _) in _)?` (the heap demo's item 3,
            // fixed 2026-09-22). The detail line names the binding sites.
            // [proj-local] The type line names the roots, as a written
            // `T in xs` would: the root is part of what the type says.
            let mut root_names: Vec<&str> = Vec::new();
            for r in reads {
                if !root_names.contains(&r.root.as_str()) {
                    root_names.push(r.root.as_str());
                }
            }
            let rooted = format!("in {}", salvo_syntax::roots::in_roots_text(&root_names));
            let is_view = match ty.strip_quals() {
                Ty::Named { name, .. } => struct_has_roots(&analysis.program, name),
                Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => false,
                _ => false,
            };
            // [proj-root-subst] A type that names its roots shows them; one
            // that names none is given the fate links' roots.
            let shown = ty.to_string();
            let line = if !ty.roots_of().is_empty() {
                shown
            } else if is_view && !ty.presents_proj() {
                format!("{shown}({})", root_names.join(", "))
            } else if let Some(at) = shown.rfind(" in _").filter(|_| ty.presents_proj()) {
                // The value's own link prints last, after any nested one.
                format!("{} {rooted}{}", &shown[..at], &shown[at + " in _".len()..])
            } else if ty.presents_proj() {
                shown
            } else if let Some(inner) = shown.strip_suffix('?').filter(|_| ty.has_none_arm() && ty.value_arms().len() == 1) {
                format!("({inner} {rooted})?")
            } else if ty.strip_quals().is_union_like() || matches!(ty.strip_quals(), Ty::Fn { .. }) {
                // `in` would take the last arm, or the fn type's result.
                format!("({shown}) {rooted}")
            } else {
                format!("{shown} {rooted}")
            };
            return Some(markdown_hover(
                docs::hover_markdown(&shown_as(line), &[Some(detail)]),
                view.range(span),
            ));
        }
        // The variable's type as narrowed at this position, with its
        // qualifiers; `narrowed_reads` holds the declared type whenever flow
        // analysis narrowed it, which is the fact worth showing next to
        // it [doc-hover-narrowed].
        let declared = checked
            .flow_stored(at)
            .filter(|d| **d != *ty)
            .map(|d| {
                format!(
                    "Declared as `{d}` — narrowed here by an `is` test or a `when` arm.",
                )
            });
        let line = ty.to_string();
        Some(markdown_hover(
            docs::hover_markdown(&shown_as(line), &[declared]),
            view.range(span),
        ))
    }


    /// [lsp-fn-origin] Where a declaration came from, as a hover section: the
    /// module, and what kind of place that is — the standard library, another
    /// file of the program, or the file being edited. The module path is as
    /// source writes it (`std/core/list`), so a reader can act on it directly.
    fn origin_section(
        &self,
        analysis: &Analysis,
        decl_file: usize,
        here: usize,
    ) -> Option<String> {
        let file = analysis.program.files.get(decl_file)?;
        let module = file.module.slashed();
        if file.is_std {
            return Some(format!("From `{module}` — the standard library."));
        }
        // [manifest-deps] A dependency's module says which dependency.
        if let Some(dep) = &file.dependency {
            return Some(format!("From `{module}` — dependency `{dep}`."));
        }
        if decl_file == here {
            return Some("Declared in this file.".to_string());
        }
        let same_module = analysis
            .program
            .files
            .get(here)
            .is_some_and(|h| h.module == file.module);
        Some(if same_module {
            format!("From `{module}` — this module, in `{}`.", file.name)
        } else {
            format!("From `{module}`.")
        })
    }

    /// [doc-module] Where a *module* lives, as a hover section: the standard
    /// library, a dependency (named), the file being edited, or another file
    /// of the program (its path).
    fn module_origin(&self, analysis: &Analysis, module_file: usize, here: usize) -> Option<String> {
        let file = analysis.program.files.get(module_file)?;
        if file.is_std && !file.is_shadow {
            return Some("The standard library.".to_string());
        }
        if let Some(dep) = &file.dependency {
            return Some(format!("Dependency `{dep}`, in `{}`.", file.name));
        }
        if module_file == here {
            return Some("This file.".to_string());
        }
        Some(format!(
            "In `{}`{}.",
            file.name,
            if file.is_std { " — the standard library" } else { "" }
        ))
    }

    /// [doc-module] A module's documentation as a hover section of its own,
    /// for a site whose hover is about something else (a `by` site): the
    /// module named, then its docs when it has any.
    fn module_section(
        &self,
        analysis: &Analysis,
        module: &ModulePath,
        here: usize,
        link: &dyn Fn(usize, Span) -> Option<String>,
    ) -> Option<String> {
        let module_file = module_file(analysis, module)?;
        let ast = analysis.program.modules.get(module_file)?;
        let source = &analysis.program.files.get(module_file)?.content;
        let scope = docs::DocScope {
            locals: Vec::new(),
            file: module_file,
            source,
            modules: &analysis.program.modules,
            link,
        };
        let mut out = format!("Module `{}`", module.slashed());
        match self.module_origin(analysis, module_file, here) {
            Some(origin) => out.push_str(&format!(" — {}", lowercase_first(&origin))),
            None => out.push('.'),
        }
        if let Some(docs) = docs::render(&ast.docs, &scope) {
            out.push_str("\n\n");
            out.push_str(&docs);
        }
        Some(out)
    }

    /// A markdown link target for a definition site, or `None` for the
    /// embedded std (not on disk, so nothing to link to).
    fn doc_linker<'a>(
        &'a self,
        analysis: &'a Analysis,
    ) -> impl Fn(usize, Span) -> Option<String> + 'a {
        move |file: usize, span: Span| {
            let (uri, range) = self.site_location(analysis, file, span)?;
            let pos = range.start;
            Some(format!("{uri}#L{},{}", pos.line + 1, pos.character + 1))
        }
    }

    /// Where a span of the analysis is, as a document: the file's own URI —
    /// the one an open document was opened under. A file of the embedded std
    /// is written to a read-only copy on disk first [lsp-std-source], so
    /// navigation and doc links reach it too.
    ///
    /// A file's `name` resolves against the analysis's source root
    /// [manifest-discovery], which is the workspace root only when no
    /// manifest was found.
    fn site_location(&self, analysis: &Analysis, file: usize, span: Span) -> Option<(Url, Range)> {
        // [node-origin] A copied node is where it lands (`origin::landing`),
        // in the file it lands in.
        let (file, span) = salvo_core::origin::landing(&analysis.program.modules, file, span);
        let mut target = analysis.program.files.get(file)?;
        // [doc-example] A declaration of an example is at its comment.
        let span = match &target.doc_example {
            Some(doc) => {
                let at = doc.host_span(&target.content, span);
                target = analysis.program.files.get(doc.host)?;
                at
            }
            None => span,
        };
        if target.is_std && !target.is_shadow {
            let path = embedded_std_copy(&target.name, &target.content)?;
            let uri = Url::from_file_path(&path).ok()?;
            return Some((uri, span_to_range(&target.content, span)));
        }
        let (content, span) = (&target.content, span);
        let path = analysis.root.join(&target.name);
        let uri = match self.doc_uris.get(&path) {
            Some(uri) => uri.clone(),
            None => Url::from_file_path(&path).ok()?,
        };
        Some((uri, span_to_range(content, span)))
    }

    /// Hover for a declared name: the declaration the cursor sits on, or
    /// the one a reference points at [lsp-definition]. Structs add a
    /// **Fields** section [doc-struct-fields].
    fn declaration_hover(
        &self,
        analysis: &Analysis,
        checked: &Checked,
        view: &DocView<'_>,
        offset: u32,
        link: &dyn Fn(usize, Span) -> Option<String>,
    ) -> Option<Hover> {
        let file_idx = view.file;
        // The name the cursor is on: a reference to a declaration
        // or to a field (`refs`), else a declaration's
        // own name span in this file.
        let mut site: Option<(Span, DefSite)> = None;
        for (span, target) in ref_parts(checked, file_idx) {
            if span.holds(offset)
                && site.is_none_or(|(b, _)| (span.len(), span.node) < (b.len(), b.node))
            {
                site = Some((span, target));
            }
        }
        let (span, target) = match site {
            Some(found) => found,
            None => {
                let items = &analysis.program.modules.get(file_idx)?.items;
                let hit = |s: Span| s.holds(offset);
                // [doc-comment] The cursor may be on an `import`'s item name
                // (`import shapes.Point`), which is where a reader looks to
                // learn what was imported. The name is not a *reference* the
                // checker recorded, so it is resolved here by finding the
                // declaration it names (user request 2026-09-11).
                match import_target(items, &hit, analysis) {
                    Some(found) => found,
                    None => {
                        let name_span = decl_name_span_at(items, &hit)?;
                        (
                            name_span,
                            DefSite {
                                file: file_idx,
                                span: name_span,
                            },
                        )
                    }
                }
            }
        };

        let items = &analysis.program.modules.get(target.file)?.items;
        let found = decl_at(items, &|s: Span| s == target.span)?;
        // [lsp-hover-overloads] Read before the rendering match below consumes
        // `found`; the name is what the other declarations are looked up by.
        let decl_name: Option<String> = match &found {
            DeclAt::Member { decl, .. } => Some(decl.name.name.clone()),
            DeclAt::Field { decl, .. } => Some(decl.name.name.clone()),
            DeclAt::Struct(s) => Some(s.name.name.clone()),
            DeclAt::Qualifier(q) => Some(q.name.name.clone()),
            DeclAt::Effect(e) => Some(e.name.name.clone()),
            DeclAt::Fns(g) => Some(g.name.name.clone()),
            DeclAt::Handler(h) => Some(h.name.name.clone()),
            DeclAt::Type(t) => Some(t.name.name.clone()),
            DeclAt::OverParts(o) => Some(o.name.name.clone()),
        };
        // [lsp-hover-ref-name] A reference hover must land on a declaration
        // whose name is the token under the cursor. A built-in auto-qualifier
        // (`Mut`) has no declaration, but a spurious def-ref can still point
        // its span at some `canbe Mut` type (`Set`) — which showed `type
        // Set<T>` when hovering the `Mut` of `Mut Map`. When the hovered text
        // is a bare identifier that disagrees with the resolved declaration's
        // name, the resolution is wrong: fall through rather than show it.
        // Only applied to recorded references (`site`), never the
        // hover-your-own-declaration fallback, and only for a plain-identifier
        // token so an alias or dotted path is unaffected.
        if site.is_some() {
            if let Some(dname) = &decl_name {
                let hovered = view
                    .content
                    .get(span.start as usize..span.end as usize)
                    .unwrap_or("")
                    .trim();
                let plain_ident = !hovered.is_empty()
                    && hovered
                        .chars()
                        .all(|c| c.is_alphanumeric() || c == '_');
                if plain_ident && hovered != dname {
                    // A namespaced declaration (`Ns.Name`) is declared by its
                    // last segment; that is a match, not a mismatch.
                    let last_seg = dname.rsplit('.').next().unwrap_or(dname);
                    if hovered != last_seg {
                        return None;
                    }
                }
            }
        }
        let source = &analysis.program.files.get(target.file)?.content;
        let scope = |locals: Vec<(String, Span)>| docs::DocScope {
            locals,
            file: target.file,
            source,
            modules: &analysis.program.modules,
            link,
        };
        let (signature, body, fields) = match found {
            DeclAt::Struct(s) => {
                let scope = docs::struct_scope(
                    s,
                    target.file,
                    source,
                    &analysis.program.modules,
                    link,
                );
                let fields = docs::field_section(&s.fields, &scope);
                (struct_signature(s), docs::render(&s.docs, &scope), fields)
            }
            DeclAt::Qualifier(q) => {
                // Members (`qualifies`, constructors) are in scope for
                // `[symbol]` references in the qualifier's own docs.
                let scope = scope(
                    q.qualifies
                        .iter()
                        .map(|f| (f.name.name.clone(), f.name.span))
                        .collect(),
                );
                (
                    qualifier_signature(q),
                    docs::render(&q.docs, &scope),
                    // [doc-qualifies-body] A *predicate* qualifier is defined
                    // by its `qualifies`, so a one-line one is shown as the
                    // condition itself. Anything longer is an implementation
                    // rather than a rule, and the qualifier's doc comment is
                    // the better place for it (user decision 2026-09-11).
                    qualifies_section(q, source),
                )
            }
            DeclAt::Effect(e) => {
                let scope = scope(
                    e.fns
                        .iter()
                        .map(|f| (f.name.name.clone(), f.name.span))
                        .collect(),
                );
                (effect_signature(e), docs::render(&e.docs, &scope), None)
            }
            DeclAt::Fns(g) => {
                // The group's own members are in scope for `[symbol]`
                // references in its docs [doc-symbol-ref].
                let scope = scope(
                    g.fns
                        .iter()
                        .map(|f| (f.name.name.clone(), f.name.span))
                        .collect(),
                );
                (fns_signature(g), docs::render(&g.docs, &scope), None)
            }
            DeclAt::Handler(h) => {
                let scope = scope(
                    h.fns
                        .iter()
                        .map(|f| (f.name.name.clone(), f.name.span))
                        .chain(h.params.iter().map(|p| (p.name.name.clone(), p.name.span)))
                        .chain(h.state.iter().map(|f| (f.name.name.clone(), f.name.span)))
                        .collect(),
                );
                (handler_signature(h), docs::render(&h.docs, &scope), None)
            }
            DeclAt::Type(t) => {
                let scope = scope(Vec::new());
                (type_signature(t), docs::render(&t.docs, &scope), None)
            }
            DeclAt::OverParts(o) => {
                let scope = scope(Vec::new());
                (over_parts_signature(o), docs::render(&o.docs, &scope), None)
            }
            // A field: its own declaration line, who declares it, its docs
            // [doc-struct-fields], and — when its type is a struct — that
            // struct's own field list [lsp-hover-field-struct].
            DeclAt::Field {
                owner,
                siblings,
                decl,
            } => {
                let scope = scope(siblings);
                let default = decl
                    .default
                    .as_ref()
                    .and_then(|e| {
                        let s = e.span();
                        source
                            .get(s.start as usize..s.end as usize)
                            .map(|text| format!(" = {text}"))
                    })
                    .unwrap_or_default();
                // The owner note, then the referenced struct's fields when
                // there is one — one section, so both reach the hover.
                let mut extra = format!("Field of {owner}.");
                // [handler-state-infer] A nested-field section needs the written type
                // to resolve the referenced struct; an inferred field has none.
                if let Some(fty) = &decl.ty {
                    if let Some(fields) = struct_field_section(analysis, file_idx, fty, link) {
                        extra.push_str("\n\n");
                        extra.push_str(&fields);
                    }
                }
                (
                    format!("{}: {}{}", decl.name.name, field_ty_display(&decl.ty), default),
                    docs::render(&decl.docs, &scope),
                    Some(extra),
                )
            }
            // An effect, handler, or qualifier member fn: its signature
            // rendered from the declaration (members are not keyed by their `DeclId`, so
            // there are no inferred deductions to show) [doc-comment].
            DeclAt::Member {
                owner,
                siblings,
                decl,
            } => {
                // The member's own parameters and generics, then the
                // owner's names (state, sibling members)
                // [doc-symbol-ref].
                let mut scope = docs::fn_scope(
                    decl,
                    target.file,
                    source,
                    &analysis.program.modules,
                    link,
                );
                scope.locals.extend(siblings);
                (
                    fn_decl_signature(decl, None),
                    docs::render(&decl.docs, &scope),
                    Some(format!("Member of {owner}.")),
                )
            }
        };
        // [lsp-fn-origin] Where it came from, for a declaration that is not
        // in this file — hovering a *local* declaration to be told it is
        // local would be noise, so that case is left out.
        let origin = (target.file != file_idx)
            .then(|| self.origin_section(analysis, target.file, file_idx))
            .flatten();
        // [lsp-hover-overloads] Same-named declarations visible here — the
        // effect-member case is the one that matters most (`read_to` of
        // `std.core.fs` has three), and it arrives through this path rather than
        // the fn-ref one, since a member is not keyed by its `DeclId`.
        let others = decl_name
            .and_then(|name| self.overload_section(analysis, file_idx, &name, target, link));
        Some(markdown_hover(
            docs::hover_markdown(&signature, &[body, fields, origin, others]),
            view.range(span),
        ))
    }

    /// [lsp-hover-overloads] The *other* declarations visible under this
    /// name, as a hover section (user request 2026-09-18).
    ///
    /// A name in Salvo can carry several declarations at once — overloads by
    /// argument type [fn-overload-rank], effect members of the same name
    /// [effect-member-overload], and both mixed, since a call site cannot tell
    /// a member from a fn. Showing only the one the cursor resolved to hides
    /// the choice that was made: `read_to` in `std.core.fs` has three, and a
    /// reader hovering it needs to see which three.
    ///
    /// `here` is the resolved declaration, left out of the list; everything
    /// else is rendered from its own declaration, so a member reads as a
    /// member and a fn shows its deductions.
    fn overload_section(
        &self,
        analysis: &Analysis,
        file_idx: usize,
        name: &str,
        here: DefSite,
        link: &dyn Fn(usize, Span) -> Option<String>,
    ) -> Option<String> {
        let sites = analysis.overloads.get(file_idx)?.get(name)?;
        let mut lines: Vec<String> = Vec::new();
        for site in sites {
            if site.file == here.file && site.span == here.span {
                continue;
            }
            let Some(items) = analysis.program.modules.get(site.file) else {
                continue;
            };
            let source = analysis.program.files.get(site.file).map(|f| f.content.as_str()).unwrap_or("");
            // A **top-level fn** is not a `DeclAt` — `decl_at` covers the
            // declarations that hover through `declaration_hover`, and a fn
            // resolves through `fn_refs` instead — so it is matched here by
            // its name span before falling back to the declaration kinds.
            let fn_decl = items.items.iter().find_map(|item| match item {
                Item::Fn(f) if f.name.span == site.span => Some(f),
                _ => None,
            });
            // [lsp-hover-overloads] [iter-fn] The `next` an `iter fn` became
            // is not a user-visible overload: its body is the `iter fn`'s,
            // and listing `next(__p_: Mut Range)` beside the real ones only
            // leaks the desugaring.
            if fn_decl.is_some_and(is_generated_next) {
                continue;
            }
            // The note is kept out of the code span: an owner renders with
            // backticks of its own (`effect `Store``), and nesting them makes
            // markdown swallow the line.
            let mut note: Option<String> = None;
            // [lsp-hover-overloads] A sibling's own doc comment, rendered the
            // same way the resolved overload's is — a reader comparing
            // candidates needs more than a bare signature to choose between
            // them.
            let mut docs: Option<String> = None;
            let signature = if let Some(f) = fn_decl {
                let scope = docs::fn_scope(f, site.file, source, &analysis.program.modules, link);
                docs = docs::render(&f.docs, &scope);
                fn_decl_signature(f, None)
            } else {
                let Some(found) = decl_at(&items.items, &|s: Span| s == site.span) else {
                    continue;
                };
                match found {
                    DeclAt::Member { owner, decl, .. } => {
                        note = Some(format!("of {owner}"));
                        let scope = docs::fn_scope(decl, site.file, source, &analysis.program.modules, link);
                        docs = docs::render(&decl.docs, &scope);
                        fn_decl_signature(decl, None)
                    }
                    DeclAt::Field { owner, decl, .. } => {
                        note = Some(format!("field of {owner}"));
                        format!("{}: {}", decl.name.name, field_ty_display(&decl.ty))
                    }
                    DeclAt::Struct(s) => struct_signature(s),
                    DeclAt::Qualifier(q) => qualifier_signature(q),
                    DeclAt::Effect(e) => format!("effect {}", e.name.name),
                    DeclAt::Fns(g) => format!("fns {}", g.name.name),
                    DeclAt::Handler(h) => handler_signature(h),
                    DeclAt::Type(t) => type_signature(t),
                    DeclAt::OverParts(o) => over_parts_signature(o),
                }
            };
            let module = analysis
                .program
                .files
                .get(site.file)
                .map(|f| f.module.slashed())
                .unwrap_or_default();
            let heading = match note {
                Some(note) => format!("- `{signature}` — {note} *({module})*"),
                None => format!("- `{signature}` *({module})*"),
            };
            // A doc comment renders as an indented continuation of the
            // bullet, so it reads as *that* overload's description rather
            // than a new list item.
            lines.push(match docs {
                Some(docs) => {
                    let indented: Vec<String> = docs.lines().map(|l| format!("  {l}")).collect();
                    format!("{heading}\n{}", indented.join("\n"))
                }
                None => heading,
            });
        }
        if lines.is_empty() {
            return None;
        }
        lines.sort();
        Some(format!(
            "Also visible under this name:\n{}",
            lines.join("\n")
        ))
    }


    /// [lsp-comptime-body-hover] The ordinary names in a `comptime fn` body,
    /// which the checker never sees as themselves (the body is stamped, not
    /// checked): a parameter reads as its written `name: Type`, a local as
    /// the `let` that binds it, and a call as the fns of that name visible
    /// here, with their docs. Comptime names (`T`, binders, projections) are
    /// answered before this, from the expansion's own record.
    fn comptime_body_hover(
        &self,
        analysis: &Analysis,
        view: &DocView<'_>,
        offset: u32,
        link: &dyn Fn(usize, Span) -> Option<String>,
    ) -> Option<Hover> {
        let file_idx = view.file;
        // A generic comptime fn is removed from the analysed program once
        // its uses are stamped, so the open file's text is read again: one
        // file, for the one declaration under the cursor.
        let (mut written, _) = salvo_syntax::parse_module(view.content);
        // [mod-namespace] A namespace's declarations, at top level.
        salvo_syntax::desugar::flatten_namespaces(&mut written);
        let f = written.items.iter().find_map(|item| match item {
            Item::Fn(f) if f.compfn.is_some() && f.span.holds(offset) => Some(f),
            _ => None,
        })?;
        let text = view.content;
        let bytes = text.as_bytes();
        let word_char = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
        let at = offset as usize;
        if at >= bytes.len() || !word_char(bytes[at]) {
            return None;
        }
        let (mut start, mut end) = (at, at);
        while start > 0 && word_char(bytes[start - 1]) {
            start -= 1;
        }
        while end < bytes.len() && word_char(bytes[end]) {
            end += 1;
        }
        let word = &text[start..end];
        if word.is_empty() || word.as_bytes()[0].is_ascii_digit() {
            return None;
        }
        let range = span_to_range(text, Span::new(start as u32, end as u32));
        let here = |s: String| Some(markdown_hover(s, range));
        // A name of the compile-time model (`Struct`, `Kind`, `Field`…).
        if word.starts_with(|c: char| c.is_uppercase())
            && !written.items.iter().any(|i| matches!(i, Item::Struct(s) if s.name.name == word))
        {
            if let Some(hover) = self.model_word_hover(analysis, word, link) {
                return here(hover);
            }
        }
        // A call: the fns of this name in scope, a `module/` path narrowing them.
        if let Some(selector) = comptime::call_selector(text, start, end) {
            let keys = comptime::call_keys(text, start, end);
            let mut sites = comptime::sites_by_keys(analysis, file_idx, &keys);
            // A `/` that is a division names no module: the selector narrows only when it matches.
            if let Some(sel) = selector.as_deref().filter(|s| !s.starts_with('[')) {
                let narrowed: Vec<_> = sites
                    .iter()
                    .filter(|s| analysis.program.files.get(s.file).is_some_and(|f| comptime::module_named(&f.module, sel)))
                    .cloned()
                    .collect();
                if !narrowed.is_empty() {
                    sites = narrowed;
                }
            }
            let mut parts: Vec<String> = Vec::new();
            for site in &sites {
                let Some(module) = analysis.program.modules.get(site.file) else { continue };
                let Some(decl) = module.items.iter().find_map(|item| match item {
                    Item::Fn(d) if d.name.span == site.span => Some(d),
                    _ => None,
                }) else {
                    continue;
                };
                if is_generated_next(decl) {
                    continue;
                }
                let source = &analysis.program.files.get(site.file)?.content;
                let scope = docs::fn_scope(decl, site.file, source, &analysis.program.modules, link);
                let docs = docs::render(&decl.docs, &scope);
                let from = analysis.program.files.get(site.file).map(|f| f.module.slashed()).unwrap_or_default();
                let mut part = format!("```salvo\n{}\n```\n\n*({from})*", fn_decl_signature(decl, None));
                if let Some(docs) = docs {
                    part.push_str("\n\n");
                    part.push_str(&docs);
                }
                parts.push(part);
            }
            if parts.is_empty() {
                return None;
            }
            return here(parts.join("\n\n---\n\n"));
        }
        let preceded_by_dot = start > 0 && bytes[start - 1] == b'.';
        if preceded_by_dot {
            return None;
        }
        // A parameter.
        if let Some(param) = f.params.iter().find(|p| p.name.name == word) {
            let written = span_text(text, param.span).trim();
            return here(format!(
                "```salvo\n{written}\n```\n\nA parameter of the `comptime fn` `{}`.",
                f.name.name
            ));
        }
        // A local: the nearest `let` of the name before the cursor.
        let body = f.body.as_ref().filter(|b| b.span.holds(offset))?;
        let before = &text[body.span.start as usize..start];
        let mut found: Option<&str> = None;
        for line in before.lines() {
            let t = line.trim();
            let Some(rest) = t.strip_prefix("let ").or_else(|| t.strip_prefix("const ")) else { continue };
            let rest = rest.strip_prefix("mut ").unwrap_or(rest);
            let name: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
            if name == word {
                found = Some(t);
            }
        }
        let decl = found?;
        here(format!("```salvo\n{decl}\n```\n\nA local of the `comptime fn` `{}`.", f.name.name))
    }

    /// Go-to-definition [lsp-definition]: a fn name resolves through
    /// `Checked::fn_refs` (overload-precise) to its declaration's name
    /// span; every other name (struct, effect, handler, qualifier, type
    /// alias, effect member) through `Checked::refs`. Definitions in
    /// the embedded std have no on-disk URI and yield `None`.
    fn goto_definition(&self, params: &GotoDefinitionParams) -> Option<GotoDefinitionResponse> {
        let doc = &params.text_document_position_params;
        let path = file_path(&doc.text_document.uri)?;
        let analysis = self.analyze_for(&path)?;
        let checked = analysis.checked.as_ref()?;

        let view = doc_view(&analysis, &path)?;
        let offset = view.offset(doc.position);
        // [doc-example] Inside an example, its own file's references.
        let (file_idx, offset) = match example_view(&analysis, &view, offset) {
            Some((example, at)) => (example.file, at),
            None => (view.file, offset),
        };
        // [lsp-namespace] A namespace's name goes to its header.
        if file_idx == view.file {
            if let Some(found) = self.namespace_definitions(&analysis, &view, offset) {
                return Some(GotoDefinitionResponse::Array(found));
            }
        }

        // The smallest name span containing the cursor wins, whichever
        // table it comes from.
        let mut best: Option<(Span, DefSite)> = None;
        // [node-id] Of two references at one span, the node numbered first.
        let consider = |span: Span, site: DefSite, best: &mut Option<(Span, DefSite)>| {
            if span.holds(offset)
                && best.is_none_or(|(b, _)| (span.len(), span.node) < (b.len(), b.node))
            {
                *best = Some((span, site));
            }
        };
        for (k, key) in &checked.fn_refs {
            let (file, span) = (&k.file(), &k.span);
            if *file != file_idx {
                continue;
            }
            if let Some(site) = fn_def_site(&analysis.program, checked, *key) {
                consider(*span, site, &mut best);
            }
        }
        // Declared names and fields alike [lsp-definition].
        for (span, site) in ref_parts(checked, file_idx) {
            consider(span, site, &mut best);
        }

        // [lsp-comptime-help] A call in a comptime fn's body: the checker has
        // no table for it, so it is found by name.
        if best.is_none() {
            let mut locations = self.comptime_definition(&analysis, &view, offset);
            match locations.len() {
                0 => {}
                1 => return Some(GotoDefinitionResponse::Scalar(locations.remove(0))),
                _ => return Some(GotoDefinitionResponse::Array(locations)),
            }
        }
        let (_, site) = match best {
            Some(found) => found,
            // [doc-module] A module name jumps to the top of its file.
            None => {
                let (_, module) = module_at(&analysis, checked, file_idx, offset)?;
                let file = module_file(&analysis, &module)?;
                (
                    Span::new(0, 0),
                    DefSite {
                        file,
                        span: Span::new(0, 0),
                    },
                )
            }
        };
        // The embedded std is not on disk; nothing to navigate to.
        // [std-shadow] A shadowing file is, and navigates like any.
        let (uri, range) = self.site_location(&analysis, site.file, site.span)?;
        Some(GotoDefinitionResponse::Scalar(Location { uri, range }))
    }

    /// [lsp-format] `textDocument/formatting`: one edit replacing the
    /// document with its formatting ([cli-fmt], `salvo_syntax::fmt::format`),
    /// none when it is formatted already, and none (a null result) when it
    /// does not parse, so a half-typed file is never rewritten.
    fn format_document(&self, params: &DocumentFormattingParams) -> Option<Vec<TextEdit>> {
        let path = file_path(&params.text_document.uri)?;
        let text = match self.overlay.get(&path) {
            Some(t) => t.clone(),
            None => std::fs::read_to_string(&path).ok()?,
        };
        let formatted = salvo_syntax::fmt::format(&text).ok()?;
        if formatted == text {
            return Some(Vec::new());
        }
        let end = offset_to_position(&text, text.len() as u32);
        Some(vec![TextEdit { range: Range::new(Position::new(0, 0), end), new_text: formatted }])
    }

    /// [lsp-comment-continuation] `textDocument/onTypeFormatting`, fired
    /// right after Enter inserts a newline (trigger `\n`): when the line
    /// just left is a `//` comment, replaces whatever the client's own
    /// `onEnterRules` already put on the new line (that rule only knows the
    /// static `// `, since `appendText` cannot be computed from the
    /// previous line) with a continuation aligned to the comment's
    /// **paragraph start** — the first word after a `label: ` (`// TODO:
    /// text` continues under `text`), after a doc tag [doc-tags] (`// @returns
    /// text` under `text`; `// @param name  text` under `text`), or under the
    /// text of a continuation line that is itself indented (so the third line
    /// of a tag lines up with the second); else after `// ` itself. A line
    /// that is not a `//` comment, or a `//` with nothing to align past (no
    /// label and no body text yet), returns no edit — the client's own
    /// static rule already did the only sensible thing.
    ///
    /// [lsp-enter-indent] After any other line, the new line is indented to
    /// its scope by the rule the VS Code extension's language configuration
    /// states as patterns (`enter_indent`), and an edit is returned only
    /// where the client put something else.
    ///
    /// [lsp-comment-end] After a line that is only `//`, that line is
    /// removed and the new one takes the code's indentation, which ends the
    /// comment block (the extension's Shift+Enter keeps it going instead).
    fn on_type_format(&self, params: &DocumentOnTypeFormattingParams) -> Option<Vec<TextEdit>> {
        if params.ch != "\n" {
            return None;
        }
        let doc = &params.text_document_position;
        let path = file_path(&doc.text_document.uri)?;
        let text = match self.overlay.get(&path) {
            Some(t) => t.clone(),
            None => std::fs::read_to_string(&path).ok()?,
        };
        let new_line_idx = doc.position.line as usize;
        let lines: Vec<&str> = text.split('\n').collect();
        let prev = *lines.get(new_line_idx.checked_sub(1)?)?;
        let unit = if params.options.insert_spaces { " ".repeat(params.options.tab_size as usize) } else { "\t".to_string() };
        // [lsp-comment-end] Enter on a line that is only `//` ends the
        // comment block: that line goes, and the cursor's line takes the
        // code's indentation. Whatever the client put before the cursor
        // (the extension's rule leaves indentation; an older one, `// `) is
        // replaced; text after the cursor means the comment goes on.
        if prev.trim() == "//" {
            let line = *lines.get(new_line_idx)?;
            let cursor = (doc.position.character as usize).min(line.len());
            let (typed, rest) = (line.get(..cursor)?, line.get(cursor..)?);
            let typed = typed.trim();
            if (typed.is_empty() || typed == "//") && rest.trim().is_empty() {
                let mut without: Vec<&str> = lines.clone();
                without.remove(new_line_idx - 1);
                let want = enter_indent(&without, new_line_idx - 1, &unit).unwrap_or_default();
                let start = Position { line: doc.position.line - 1, character: 0 };
                return Some(vec![TextEdit { range: Range { start, end: doc.position }, new_text: want }]);
            }
        }
        // Only a line that is all comment continues as one, as the
        // extension's `onEnterRules` read it: a comment after code does not.
        let Some(comment_at) = comment_start(prev).filter(|at| prev[..*at].trim().is_empty()) else {
            let want = enter_indent(&lines, new_line_idx, &unit)?;
            let line = *lines.get(new_line_idx)?;
            let typed = line.get(..(doc.position.character as usize).min(line.len()))?;
            if !typed.chars().all(|c| c == ' ' || c == '\t') || typed == want {
                return None;
            }
            let line_start = Position { line: doc.position.line, character: 0 };
            return Some(vec![TextEdit { range: Range { start: line_start, end: doc.position }, new_text: want }]);
        };
        // The paragraph start: right after a `label: ` immediately following
        // `// ` (`TODO: `, `NOTE: `, any single bare word then `: `), else
        // right after `// ` itself. Byte-based (not UTF-16-code-unit-based,
        // unlike `Position`) is fine here — the slash, colon and space are
        // all ASCII, and only their count becomes the indent width below.
        let after_slashes = &prev[comment_at + 2..];
        let body_start = usize::from(after_slashes.starts_with(' '));
        let body = &after_slashes[body_start..];
        let label_end = body.find(": ").and_then(|i| {
            let label = &body[..i];
            (!label.is_empty() && label.chars().all(|c| c.is_alphanumeric() || c == '_'))
                .then(|| comment_at + 2 + body_start + i + 2)
        });
        // [doc-tags] `@name text`, and `@param name text`: the text.
        let tag_end = body.strip_prefix('@').and_then(|rest| {
            let name_len = rest.chars().take_while(|c| c.is_ascii_alphabetic()).count();
            if name_len == 0 || !rest[name_len..].starts_with(' ') {
                return None;
            }
            let mut at = 1 + name_len;
            let skip_spaces = |at: usize| at + body[at..].chars().take_while(|c| *c == ' ').count();
            at = skip_spaces(at);
            if &rest[..name_len] == "param" {
                at += body[at..].chars().take_while(|c| !c.is_whitespace()).count();
                at = skip_spaces(at);
            }
            Some(comment_at + 2 + body_start + at)
        });
        // An indented continuation keeps its indentation.
        let indent_end = (body_start == 1 && body.starts_with(' ')).then(|| comment_at + 3 + body.chars().take_while(|c| *c == ' ').count());
        let label_end = label_end.or(tag_end).or(indent_end);
        let align_to = label_end.unwrap_or(comment_at + 2 + body_start);
        // Nothing to align to beyond the client's own static `// `: no
        // label (an ordinary continuing comment), or a label with no text
        // after it yet (just-opened `// TODO:` or `//`) — the already-
        // inserted `// ` is exactly right, so no edit is needed at all.
        let Some(align_to) = label_end.filter(|_| !prev[align_to..].trim().is_empty()) else {
            return None;
        };
        let indent = " ".repeat(align_to.saturating_sub(comment_at + 2));
        let leading_ws: String = prev.chars().take_while(|c| *c == ' ' || *c == '\t').collect();
        let new_text = format!("{leading_ws}//{indent}");
        let line_start = Position { line: doc.position.line, character: 0 };
        Some(vec![TextEdit {
            range: Range { start: line_start, end: doc.position },
            new_text,
        }])
    }

    /// [lsp-references] `textDocument/references`: every occurrence of the
    /// name under the cursor across the program — the ones a rename would
    /// rewrite, std's included — with the declaration itself when the client
    /// asks for it.
    fn references(&self, params: &ReferenceParams) -> Option<Vec<Location>> {
        let doc = &params.text_document_position;
        let path = file_path(&doc.text_document.uri)?;
        let analysis = self.analyze_for(&path)?;
        let checked = analysis.checked.as_ref()?;
        let view = doc_view(&analysis, &path)?;
        let offset = view.offset(doc.position);
        // [lsp-namespace] A namespace: its headers and every name that goes through it.
        if let Some((path, _)) = namespace::namespace_at(&analysis, view.file, view.content, offset) {
            let headers = namespace::headers(&analysis);
            let mut out = Vec::new();
            for (file, span) in namespace::occurrences(&analysis, &path) {
                let is_header = headers.iter().any(|h| h.file == file && h.name == span);
                if is_header && !params.context.include_declaration {
                    continue;
                }
                if let Some((uri, range)) = self.site_location(&analysis, file, span) {
                    out.push(Location { uri, range });
                }
            }
            return Some(out);
        }
        let (_, target) = resolve_rename_target(&analysis, checked, view.file, offset)?;
        let declaration = match target {
            RenameTarget::Fn(key) => fn_def_site(&analysis.program, checked, key),
            RenameTarget::Def(site) => Some(site),
        };
        let mut out = Vec::new();
        for (file, span) in all_occurrences(&analysis, checked, target)? {
            if !params.context.include_declaration
                && declaration.is_some_and(|d| d.file == file && d.span == span)
            {
                continue;
            }
            if let Some((uri, range)) = self.site_location(&analysis, file, span) {
                out.push(Location { uri, range });
            }
        }
        Some(out)
    }

    /// [lsp-references] `textDocument/documentHighlight`: the occurrences of
    /// the name under the cursor within the open file; the declaration's own
    /// name is marked as a write.
    fn document_highlight(&self, params: &DocumentHighlightParams) -> Option<Vec<DocumentHighlight>> {
        let doc = &params.text_document_position_params;
        let path = file_path(&doc.text_document.uri)?;
        let analysis = self.analyze_for(&path)?;
        let checked = analysis.checked.as_ref()?;
        let view = doc_view(&analysis, &path)?;
        let offset = view.offset(doc.position);
        let (_, target) = resolve_rename_target(&analysis, checked, view.file, offset)?;
        let declaration = match target {
            RenameTarget::Fn(key) => fn_def_site(&analysis.program, checked, key),
            RenameTarget::Def(site) => Some(site),
        };
        let mut out = Vec::new();
        for (file, span) in all_occurrences(&analysis, checked, target)? {
            if file != view.file {
                continue;
            }
            let write = declaration.is_some_and(|d| d.file == file && d.span == span);
            out.push(DocumentHighlight {
                range: view.range(span),
                kind: Some(if write { DocumentHighlightKind::WRITE } else { DocumentHighlightKind::READ }),
            });
        }
        Some(out)
    }

    /// [lsp-rename] `textDocument/prepareRename`: whether the cursor sits on
    /// a renameable name, and if so, the exact range the client should
    /// highlight as being renamed. Nothing is offered on a std declaration
    /// the server could not actually edit (unshadowed embedded std).
    fn prepare_rename(&self, params: &TextDocumentPositionParams) -> Option<PrepareRenameResponse> {
        let path = file_path(&params.text_document.uri)?;
        let analysis = self.analyze_for(&path)?;
        let checked = analysis.checked.as_ref()?;
        let view = doc_view(&analysis, &path)?;
        let offset = view.offset(params.position);
        // [lsp-rename-more] A test's name, or a module.
        match self.other_rename_target(&analysis, checked, &view, offset) {
            Some(rename::Other::TestName(range)) => return Some(PrepareRenameResponse::Range(range)),
            Some(rename::Other::Tag { range, .. }) => return Some(PrepareRenameResponse::Range(range)),
            Some(rename::Other::Namespace { range, .. }) => return Some(PrepareRenameResponse::Range(range)),
            Some(rename::Other::Module { segment, .. }) if self.file_renames => {
                return Some(PrepareRenameResponse::Range(segment))
            }
            _ => {}
        }
        let (span, target) = resolve_rename_target(&analysis, checked, view.file, offset)?;
        rename_occurrences(&analysis, checked, target)?;
        Some(PrepareRenameResponse::Range(view.range(span)))
    }

    /// [lsp-rename] `textDocument/rename`: resolves the cursor the same way
    /// `prepareRename` does, then rewrites every occurrence — across every
    /// file of the program, not only the one being edited — to `new_name`.
    /// `Err` names a reason the client can show the user, rather than
    /// quietly returning no edit (indistinguishable from "nothing here").
    fn rename(&self, params: &RenameParams) -> Result<Option<WorkspaceEdit>, String> {
        let doc = &params.text_document_position;
        let path = file_path(&doc.text_document.uri)
            .ok_or_else(|| "cannot resolve this document's path".to_string())?;
        let analysis = self
            .analyze_for(&path)
            .ok_or_else(|| "cannot analyze this document".to_string())?;
        let checked = analysis
            .checked
            .as_ref()
            .ok_or_else(|| "the program has no successful analysis to rename against".to_string())?;
        let view = doc_view(&analysis, &path)
            .ok_or_else(|| "this document is not part of the analyzed program".to_string())?;
        let offset = view.offset(doc.position);
        if let Some(other) = self.other_rename_target(&analysis, checked, &view, offset) {
            return self.rename_other(&analysis, checked, &view, other, &params.new_name);
        }
        let (_, target) = resolve_rename_target(&analysis, checked, view.file, offset)
            .ok_or_else(|| "nothing renameable at this position".to_string())?;
        // [lsp-rename-more] A send fn's message arm is spelled after it in
        // upper camel case (`.Reserve`, `Inventory.Reserve`): it moves too.
        let arm = message_arm_of(&analysis, target);
        let sites = rename_occurrences(&analysis, checked, target)
            .ok_or_else(|| "this name is declared in the standard library and cannot be renamed".to_string())?;

        let mut changes: HashMap<Url, Vec<TextEdit>> = HashMap::new();
        let mut covered: Vec<(usize, u32, u32)> = Vec::new();
        for (file, span) in sites {
            let written = analysis.program.files.get(file).map(|f| span_text(&f.content, span)).unwrap_or("");
            // [lsp-rename] A name written through its namespace (`Json.Deep.Leaf`) changes only its last segment.
            let (span, written) = match (&arm, written.rsplit_once('.')) {
                (None, Some((_, last))) => (Span::new(span.end - last.len() as u32, span.end), last),
                _ => (span, written),
            };
            let (uri, range) = self
                .site_location(&analysis, file, span)
                .ok_or_else(|| "one occurrence has no editable location".to_string())?;
            // The arm as written: `Reserve`, `.Reserve` or `Inventory.Reserve`.
            let new_text = match &arm {
                Some((old, _)) => {
                    let (old_arm, new_arm) = (
                        salvo_core::naming::msg_variant_name(old),
                        salvo_core::naming::msg_variant_name(&params.new_name),
                    );
                    if written == old_arm || written.ends_with(&format!(".{old_arm}")) {
                        covered.push((file, span.start, span.end));
                        format!("{}{new_arm}", &written[..written.len() - old_arm.len()])
                    } else {
                        params.new_name.clone()
                    }
                }
                None => params.new_name.clone(),
            };
            changes.entry(uri).or_default().push(TextEdit { range, new_text });
        }
        if let Some((old, Some(effect))) = &arm {
            // `Inventory.Reserve`, written out: the path is not a reference
            // the checker records, so it is found in the text.
            let want = format!("{effect}.{}", salvo_core::naming::msg_variant_name(old));
            let camel = salvo_core::naming::msg_variant_name(&params.new_name);
            for (idx, f) in analysis.program.files.iter().enumerate() {
                if f.is_std && !f.is_shadow {
                    continue;
                }
                let mut from = 0;
                while let Some(i) = f.content[from..].find(&want) {
                    let at = from + i;
                    from = at + want.len();
                    let before_ok = f.content[..at].chars().next_back().is_none_or(|c| !(c.is_alphanumeric() || c == '_' || c == '.'));
                    let after_ok = f.content[from..].chars().next().is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
                    if !(before_ok && after_ok) {
                        continue;
                    }
                    if covered.iter().any(|&(f, s, e)| f == idx && s as usize <= at && from <= e as usize) {
                        continue;
                    }
                    let span = Span::new((at + effect.len() + 1) as u32, from as u32);
                    if let Some((uri, range)) = self.site_location(&analysis, idx, span) {
                        changes.entry(uri).or_default().push(TextEdit { range, new_text: camel.clone() });
                    }
                }
            }
        }
        Ok(Some(WorkspaceEdit {
            changes: Some(changes),
            document_changes: None,
            change_annotations: None,
        }))
    }

    /// [lsp-completion] Completion at a position: every function the file can
    /// call; after `receiver.`, only those whose first parameter the receiver
    /// fills [fn-uniform] — matched by the receiver's type name — then those
    /// taking any type, ranked after.
    ///
    /// The buffer is analysed with the word being typed and its dot removed,
    /// so a half-written call still parses and the receiver has a type.
    fn completion(&self, params: &CompletionParams) -> Option<CompletionResponse> {
        let doc = &params.text_document_position;
        let path = file_path(&doc.text_document.uri)?;
        let text = match self.overlay.get(&path) {
            Some(t) => t.clone(),
            None => std::fs::read_to_string(&path).ok()?,
        };
        let cursor = position_to_offset(&text, doc.position) as usize;
        // [lsp-completion] On an `import` line: modules, then a module's items.
        let line_start = text[..cursor.min(text.len())].rfind('\n').map(|i| i + 1).unwrap_or(0);
        let line = &text[line_start..cursor.min(text.len())];
        let trimmed = line.trim_start();
        // [lsp-completion] [doc-symbol-ref] Inside a `//` comment, ordinary
        // code completion does not apply. A `[` reference links to code
        // (`[Notice]`, `[read_notice]`), so when the cursor sits inside an
        // unclosed `[…]` on the comment line, offer the symbols a
        // `[symbol]` reference resolves to; anywhere else in a comment,
        // offer nothing (prose is not code).
        if let Some(rel) = comment_start(line) {
            let after = &line[rel..];
            let in_ref = after.rfind('[').is_some_and(|o| !after[o..].contains(']'));
            if !in_ref {
                return Some(CompletionResponse::Array(Vec::new()));
            }
            let analysis = self.analysis_with(&path, &self.overlay)?;
            let view = doc_view(&analysis, &path)?;
            return Some(CompletionResponse::Array(doc_ref_completions(&analysis, view.file, cursor as u32)));
        }
        let import_path = trimmed
            .strip_prefix("export import ")
            .or_else(|| trimmed.strip_prefix("import "));
        if let Some(written) = import_path {
            if written.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '/') {
                let analysis = self.analysis_with(&path, &self.overlay)?;
                return Some(CompletionResponse::Array(import_completions(&analysis, written)));
            }
        }
        let bytes = text.as_bytes();
        let mut word = cursor.min(bytes.len());
        while word > 0 && (bytes[word - 1].is_ascii_alphanumeric() || bytes[word - 1] == b'_') {
            word -= 1;
        }
        // [lsp-completion] [path-slash] The cursor right after a `/` that joins a module path
        // (`list/`, `std/core/`) or leads a name of this module (`/cmp`).
        let slash = if word > 0 && bytes[word - 1] == b'/' { slash_path_before(&text, word - 1) } else { None };
        // [lsp-completion] [fn-member-call] The dot of the receiver: written (`xs.|`), or the
        // one before the parenthesized selector (`xs.(|`).
        let recv_paren = word >= 2 && &bytes[word - 2..word] == b".(";
        let dot_pos = if word > 0 && bytes[word - 1] == b'.' {
            Some(word - 1)
        } else if recv_paren {
            Some(word - 2)
        } else {
            None
        };
        let dot = dot_pos.is_some();
        // [lsp-completion] The cursor may sit mid-token: completion
        // triggered right after the dot of `arg.description` (cursor before
        // the already-typed `description`) has nothing between the dot and
        // the cursor, so `word == cursor` — but `description` itself is
        // still sitting in the buffer right after the cursor. Patching with
        // only a backward trim glues the receiver straight onto that
        // trailing identifier (`arg` + `description` → `argdescription`),
        // which parses as one broken name instead of `receiver.field`, and
        // the receiver's type lookup below (keyed on an expression actually
        // ending at the dot) then finds nothing. Scanning forward past any
        // trailing identifier characters at the cursor excises the whole
        // mid-edit word, not just its prefix, so the patched buffer reads
        // `arg` (bare receiver) rather than a fused identifer.
        let mut patch_end = cursor.min(bytes.len());
        while patch_end < bytes.len() && (bytes[patch_end].is_ascii_alphanumeric() || bytes[patch_end] == b'_') {
            patch_end += 1;
        }
        // [lsp-completion] [fn-member-call] A dot call already written
        // (`parsing.|skip_whitespace()`): its argument list goes with the
        // name, or the probe would read `parsing()`, a call of the receiver,
        // and the receiver have no type. An unclosed list stays.
        if dot && bytes.get(patch_end) == Some(&b'(') {
            if let Some(close) = closing_paren(bytes, patch_end) {
                patch_end = close + 1;
            }
        }
        // [lsp-completion] [when-exhaustive] A line that can only be an arm
        // head — blank, or a partial `is …` with no `{` yet — may be inside a
        // `when`'s braces. A partial head is cut whole from the probe buffer:
        // half an `is` check would make the parser drop the entire `when`.
        let arm_head = arm_head_at(&text, line_start, cursor.min(text.len()));
        // [lsp-completion] [mod-namespace] A dot after a capitalized path
        // (`Json.`, `A.B.`) names a namespace's member; a dot that begins an
        // operand (`= .`, `| .`, `(.`) is the leading-dot shorthand. The
        // probe drops `.word` after a path (`Map<Str, Json>` still parses)
        // and writes `None` for a leading dot, so the declaration around it
        // still parses.
        let namespace_path = if bytes.get(word.wrapping_sub(1)) == Some(&b'.') { namespace_path_before(&text, word - 1) } else { None };
        let leading_dot = !recv_paren && dot && namespace_path.is_none() && leading_dot_at(&text, word - 1);
        if recv_paren && bytes.get(patch_end) == Some(&b')') {
            patch_end += 1;
        }
        let patched = if let Some((head, end, true)) = arm_head {
            format!("{}{}", &text[..head], &text[end..])
        } else if let Some((start, _)) = &slash {
            format!("{}None{}", &text[..*start], &text[patch_end..])
        } else if leading_dot {
            format!("{}None{}", &text[..word - 1], &text[patch_end..])
        } else if let Some(dp) = dot_pos {
            format!("{}{}", &text[..dp], &text[patch_end..])
        } else {
            format!("{}{}", &text[..word], &text[patch_end..])
        };
        // [lsp-completion] A block header still being typed — `while pos <
        // parsing.str.ch` with no `{` yet — leaves the probe without a body,
        // and the parse error drops the whole fn, receiver and locals with
        // it: close the header with an empty block, in the probe only.
        let patched = close_open_header(patched, line_start);
        let mut overlay = self.overlay.clone();
        overlay.insert(path.clone(), patched);
        let analysis = self.analysis_with(&path, &overlay)?;
        let checked = analysis.checked.as_ref()?;
        let view = doc_view(&analysis, &path)?;
        // [lsp-completion] [path-slash] After a `/`: the modules a path continues into, then the
        // members of the modules it names.
        if let Some((_, written)) = &slash {
            return Some(CompletionResponse::Array(slash_completions(&analysis, written, view.file)));
        }
        // [lsp-comptime-help] Inside a comptime fn's body: its constructs and
        // the compile-time model's members.
        if let Some(items) = self.comptime_completion(&analysis, &text, word, dot) {
            return Some(CompletionResponse::Array(items));
        }
        // [lsp-completion] [when-exhaustive] Inside a `when`'s braces, between
        // arms: the arms still to write, and nothing else — no other text is
        // legal there.
        if let Some((head, _, _)) = arm_head {
            if let Some(missing) = when_missing_arms(&analysis, checked, view.file, head as u32) {
                let range = Range::new(offset_to_position(&text, head as u32), offset_to_position(&text, cursor as u32));
                let indent = &text[line_start..head];
                return Some(CompletionResponse::Array(when_arm_items(&missing, range, indent, self.snippets)));
            }
        }
        let fns = analysis.completions.get(view.file)?;
        // [effect-member-completion] The effects available at the cursor: the
        // expanded effect set of the innermost fn/handler-member body that
        // contains the cursor (smallest such span wins). Names are the
        // effects' keys, to match an owning effect's key [type-identity].
        // Empty when the cursor is in no effectful body — then no member is
        // offered.
        let available_effects: HashSet<String> = {
            let cursor_off = word as u32;
            // The fns with a body reaching the cursor, each with the handler
            // it is a member of: a member also has its handler's
            // dependencies [effect-handler-deps].
            let mut bodies: Vec<(&salvo_syntax::ast::FnDecl, Option<&salvo_syntax::ast::HandlerDecl>)> = Vec::new();
            if let Some(module) = view.module() {
                for item in &module.items {
                    match item {
                        Item::Fn(f) => bodies.push((f, None)),
                        Item::Fns(d) => bodies.extend(d.fns.iter().map(|f| (f, None))),
                        Item::Effect(e) => bodies.extend(e.fns.iter().map(|f| (f, None))),
                        Item::Handler(h) => bodies.extend(h.fns.iter().chain(&h.init).map(|f| (f, Some(h)))),
                        _ => {}
                    }
                }
            }
            let innermost = bodies
                .into_iter()
                .filter_map(|(f, h)| f.body.as_ref().map(|b| (f, h, b.span)))
                .filter(|(_, _, span)| span.reaches(cursor_off))
                .min_by_key(|(_, _, span)| span.len());
            let mut tys: Vec<Ty> = Vec::new();
            if let Some((f, h, _)) = innermost {
                tys.extend(checked.effects_taken_by(view.file, f).into_iter().flatten().cloned());
                if let Some(h) = h {
                    let deps = checked.handler_deps.get(&checked.key_at(view.file, h.name.span));
                    tys.extend(deps.into_iter().flatten().map(|(t, _)| t.clone()));
                }
            }
            // [type-identity] By key: another module's effect of the same
            // name is not available here.
            tys.iter()
                .filter_map(|ty| match ty {
                    Ty::Named { name, .. } => Some(name.clone()),
                    Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => None,
                    _ => None,
                })
                .collect()
        };
        // The receiver: the smallest typed expression ending at the dot.
        let receiver_ty = dot_pos.and_then(|dp| dot_receiver(checked, view.file, dp as u32));
        let receiver: Option<String> = receiver_ty.and_then(receiver_name);
        let receiver_effect = receiver_ty.and_then(addr_effect_key);
        // Whether `receiver` is a key (the checker's type) rather than a
        // written name (a comptime body's text).
        let receiver_is_key = receiver.is_some();
        // [lsp-comptime-help] A comptime body has no types: a local's comes
        // from the text of its `let`.
        let receiver = receiver.or_else(|| if dot { self.comptime_receiver(&text, word) } else { None });
        // [lsp-completion] [mod-namespace] A namespace's members after its
        // path, and the leading dot's names; nothing else fits there. A
        // capitalized path is never a value [name-casing], whatever typed
        // expression happens to end at the dot (`j is Json`).
        if namespace_path.is_some() || leading_dot {
            let types = analysis.type_completions.get(view.file).map(Vec::as_slice).unwrap_or(&[]);
            let mut items = match &namespace_path {
                Some(path) => namespace_member_items(types, fns, path),
                None => leading_dot_items(types, enclosing_namespace(&text, word).as_deref()),
            };
            if let Some(path) = &namespace_path {
                items.extend(effect_member_items(fns, path));
                items.extend(union_arm_items(analysis.tag_completions.get(view.file).map(Vec::as_slice).unwrap_or(&[]), path));
            }
            if !items.is_empty() {
                return Some(CompletionResponse::Array(items));
            }
        }
        let mut items: Vec<CompletionItem> = Vec::new();
        // [lsp-completion] After a dot on a struct: its fields, first.
        if let (true, Some(r)) = (dot, &receiver) {
            for f in struct_fields(&analysis.program, r, view.file) {
                items.push(CompletionItem {
                    label: f.0.clone(),
                    kind: Some(CompletionItemKind::FIELD),
                    detail: Some(f.1),
                    sort_text: Some(format!("0{}", f.0)),
                    ..Default::default()
                });
            }
        }
        // [lsp-completion] Where a type is written (after `:`, `->`, `<` or
        // `,` inside `<…>`), types come first; elsewhere after the fns.
        let before = text[..word].trim_end();
        let type_position = before.ends_with(':') || before.ends_with("->") || before.ends_with('<') || before.ends_with('|');
        // [lsp-completion] Inside a struct literal's braces (`Person { name:
        // "x", | }`): the struct's own remaining field names — the ones not
        // already written — ranked first, the same as a dot-completion's
        // fields. Not offered after a dot (dot-completion above already
        // answered that case) or where a type is expected (a field's own
        // *value* position is neither).
        if !dot && !type_position {
            if let Some((key, written)) = struct_lit_at(&analysis.program, checked, view.file, word as u32) {
                for f in struct_fields(&analysis.program, &key, view.file) {
                    if written.contains(&f.0) {
                        continue;
                    }
                    items.push(CompletionItem {
                        label: f.0.clone(),
                        kind: Some(CompletionItemKind::FIELD),
                        detail: Some(f.1),
                        sort_text: Some(format!("0{}", f.0)),
                        ..Default::default()
                    });
                }
            }
        }
        if !dot {
            let type_rank = if type_position { "0" } else { "2" };
            for (name, kind) in analysis.type_completions.get(view.file).into_iter().flatten() {
                use crate::analysis::TypeKind;
                let k = match kind {
                    TypeKind::Struct => CompletionItemKind::STRUCT,
                    TypeKind::Effect => CompletionItemKind::INTERFACE,
                    TypeKind::Handler => CompletionItemKind::CLASS,
                    TypeKind::Qualifier => CompletionItemKind::TYPE_PARAMETER,
                    TypeKind::Type => CompletionItemKind::CLASS,
                    TypeKind::Parts => CompletionItemKind::ENUM,
                };
                items.push(CompletionItem {
                    label: name.clone(),
                    kind: Some(k),
                    sort_text: Some(format!("{type_rank}{name}")),
                    ..Default::default()
                });
            }
        }
        // [union-tag-scope] [lsp-completion] The tags of the unions in scope, bare when one union declares
        // the tag and qualified with its union otherwise.
        if !dot && (!type_position || before.ends_with('|')) {
            items.extend(tag_items(analysis.tag_completions.get(view.file).map(Vec::as_slice).unwrap_or(&[])));
        }
        // [lsp-completion] Local bindings in scope — parameters and `let`/
        // binding locals of the enclosing fn, declared before the cursor.
        // Offered where a value is written (not after a `.`, not where a
        // type is expected), and ranked first there, since the thing a
        // reader reaches for is usually a name already in hand.
        if !dot && !type_position {
            let cursor_off = word as u32;
            let mut seen_locals: HashSet<String> = HashSet::new();
            for local in checked.local_decls.get(&view.file).into_iter().flatten() {
                let in_scope = local.fn_body.reaches(cursor_off)
                    && local.span.is_written()
                    // A parameter or state field is in scope for the whole
                    // body; an ordinary binding only after its declaration.
                    && (local.always_in_scope || local.span.start < cursor_off);
                if !in_scope || !seen_locals.insert(local.name.clone()) {
                    continue;
                }
                items.push(CompletionItem {
                    label: local.name.clone(),
                    kind: Some(CompletionItemKind::VARIABLE),
                    detail: Some(local.ty.to_string()),
                    sort_text: Some(format!("0{}", local.name)),
                    ..Default::default()
                });
            }
        }
        // [lsp-completion] [assert] [unreachable] The two assertion builtins,
        // offered where a statement/value is written (not after a `.`, not in
        // a type position). They match by prefix like any name (`unr` →
        // `unreachable!`, `ass` → `assert!`), and a bare `!` just typed
        // offers exactly these two. The `!` is part of the inserted text, not
        // the match word, so completing replaces the typed prefix with the
        // full `name!`.
        if !dot && !type_position {
            let bang = word > 0 && bytes[word - 1] == b'!';
            for name in ["assert", "unreachable", "todo"] {
                items.push(CompletionItem {
                    label: format!("{name}!"),
                    kind: Some(CompletionItemKind::KEYWORD),
                    detail: Some(match name {
                        "assert" => "assert!(cond, message)".to_string(),
                        "todo" => "todo!(message?) — warns, not implemented".to_string(),
                        _ => "unreachable!(message?)".to_string(),
                    }),
                    // A bare `!` ranks these first; otherwise after names.
                    sort_text: Some(format!("{}{name}", if bang { "0" } else { "3" })),
                    ..Default::default()
                });
            }
        }
        // [lsp-completion] One entry per function *name* when typing a bare
        // prefix (`ne` → one `next`, however many overloads it has): the
        // overloads differ only in signature, which the reader picks among
        // after choosing the name. After a dot, where the receiver already
        // narrows the set, each distinct signature stays its own entry.
        let overloads: HashMap<&str, usize> = {
            let mut m: HashMap<&str, usize> = HashMap::new();
            for f in fns {
                *m.entry(f.name.as_str()).or_default() += 1;
            }
            m
        };
        let mut seen: HashSet<(String, String)> = HashSet::new();
        let mut seen_name: HashSet<String> = HashSet::new();
        for f in fns {
            // [effect-member-completion] An effect member is offered only
            // where its owning effect is available at the cursor.
            // [fn-member-call] After the dot of an `eff[E]`, `E`'s send
            // members first, whether or not `E` is available here: the
            // message goes to the receiver.
            let own_member = dot && f.send && f.effect.is_some() && f.effect == receiver_effect;
            if let Some(eff) = &f.effect {
                if !own_member && !available_effects.contains(eff) {
                    continue;
                }
            }
            let rank = if own_member {
                "1"
            } else if dot {
                // [type-identity] A key is compared with the key the first
                // parameter's type resolves to where the fn is declared, so
                // another module's struct of the same name does not fit.
                let fits = |r: &str, p: &str| match (&f.receiver_key, receiver_is_key) {
                    (Some(k), true) => r == k,
                    _ => salvo_core::typekey::plain(r) == p,
                };
                match (&receiver, &f.receiver) {
                    (Some(r), Some(p)) if fits(r, p) => "1",
                    (_, _) if f.generic_receiver => "2",
                    _ => continue,
                }
            } else if type_position {
                "1"
            } else {
                "0"
            };
            let detail = match (f.key, &f.detail) {
                (Some(key), _) => fn_signature(&analysis.program, checked, key).unwrap_or_default(),
                (None, Some(d)) => d.clone(),
                (None, None) => String::new(),
            };
            if !dot {
                // Collapse overloads of one name to a single entry; note the
                // count so a reader knows to expand it.
                if !seen_name.insert(f.name.clone()) {
                    continue;
                }
                let n = overloads.get(f.name.as_str()).copied().unwrap_or(1);
                let detail = if n > 1 { format!("{n} overloads") } else { detail };
                items.push(CompletionItem {
                    label: f.name.clone(),
                    kind: Some(CompletionItemKind::FUNCTION),
                    detail: Some(detail),
                    sort_text: Some(format!("{rank}{}", f.name)),
                    ..Default::default()
                });
                continue;
            }
            if !seen.insert((f.name.clone(), detail.clone())) {
                continue;
            }
            items.push(CompletionItem {
                label: f.name.clone(),
                kind: Some(CompletionItemKind::FUNCTION),
                detail: Some(detail),
                sort_text: Some(format!("{rank}{}", f.name)),
                ..Default::default()
            });
        }
        // [lsp-completion] [fn-member-call] Inside `xs.(…)` a function is named in full: the
        // effects and modules it is written through come beside the functions that fit.
        if recv_paren {
            for (name, kind) in analysis.type_completions.get(view.file).into_iter().flatten() {
                if matches!(kind, crate::analysis::TypeKind::Effect) {
                    items.push(CompletionItem {
                        label: name.clone(),
                        kind: Some(CompletionItemKind::INTERFACE),
                        sort_text: Some(format!("3{name}")),
                        ..Default::default()
                    });
                }
            }
            items.extend(module_head_items(&analysis));
        }
        Some(CompletionResponse::Array(items))
    }


    /// [lsp-signature-help] The parameter list of the call being written.
    /// Walks left from the cursor to the enclosing unmatched `(`, reads the
    /// callee name before it, and returns one signature per overload of that
    /// name — with the active parameter (the top-level comma count before the
    /// cursor) highlighted. In a dot call `x.f(a)`, which is `f(x, a)`
    /// [fn-uniform], the receiver is the first parameter, so the count is one
    /// more — except for a member of the effect the receiver is, which is
    /// called on it [fn-member-call].
    fn signature_help(&self, params: &SignatureHelpParams) -> Option<SignatureHelp> {
        let doc = &params.text_document_position_params;
        let path = file_path(&doc.text_document.uri)?;
        let text = match self.overlay.get(&path) {
            Some(t) => t.clone(),
            None => std::fs::read_to_string(&path).ok()?,
        };
        let cursor = position_to_offset(&text, doc.position) as usize;
        let (name_end, written) = enclosing_call(&text, cursor.min(text.len()))?;
        // The callee name immediately before the `(`; a module path before it
        // (`list/size(`) is not part of the name.
        let bytes = text.as_bytes();
        let ident_start = |end: usize| {
            let mut start = end;
            while start > 0 && (bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'_') {
                start -= 1;
            }
            start
        };
        let start = ident_start(name_end);
        if start == name_end {
            return None;
        }
        let name = &text[start..name_end];
        let dot = start > 0 && bytes[start - 1] == b'.';
        let analysis = self.analysis_with(&path, &self.overlay)?;
        let checked = analysis.checked.as_ref()?;
        let view = doc_view(&analysis, &path)?;
        let fns = analysis.completions.get(view.file)?;
        // The receiver's type, as completion finds it: the smallest typed
        // expression ending at the dot (`?.` included).
        let receiver_ty = dot
            .then(|| {
                let end = if start >= 2 && bytes[start - 2] == b'?' { start - 2 } else { start - 1 } as u32;
                dot_receiver(checked, view.file, end)
            })
            .flatten();
        // [fn-member-call] [type-identity] The effect whose member is
        // called on the receiver, by key: an `eff[E]`'s `E`.
        let receiver_effect = receiver_ty.and_then(addr_effect_key);
        let mut signatures: Vec<SignatureInformation> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        for f in fns.iter().filter(|f| f.name == name) {
            let member = f.effect.is_some() && receiver_effect.is_some() && receiver_effect == f.effect;
            let active = written + usize::from(dot && !member);
            let label = match (f.key, &f.detail) {
                (Some(key), _) => match fn_signature(&analysis.program, checked, key) {
                    Some(l) => l,
                    None => continue,
                },
                (None, Some(d)) => d.clone(),
                (None, None) => continue,
            };
            if !seen.insert(label.clone()) {
                continue;
            }
            let parameters = signature_parameters(&label);
            signatures.push(SignatureInformation {
                label,
                documentation: None,
                parameters: Some(parameters),
                active_parameter: Some(active as u32),
            });
        }
        if signatures.is_empty() {
            return None;
        }
        let active_parameter = signatures[0].active_parameter;
        Some(SignatureHelp { signatures, active_signature: Some(0), active_parameter })
    }

    /// Quickfix code actions for the import suggestions carried on
    /// diagnostics [diag-import-suggest]: one "Add `import …`" action per
    /// suggested path, inserting the import line after the file's last
    /// existing import (or at the top). The suggestions ride on
    /// `Diagnostic::data`, which the client echoes back in
    /// `context.diagnostics` — no re-analysis needed.
    fn code_actions(&self, params: &CodeActionParams) -> Vec<CodeActionOrCommand> {
        let Some(path) = file_path(&params.text_document.uri) else {
            return Vec::new();
        };
        let uri = params.text_document.uri.clone();
        let content = match self.overlay.get(&path) {
            Some(content) => content.clone(),
            None => match std::fs::read_to_string(&path) {
                Ok(content) => content,
                Err(_) => return Vec::new(),
            },
        };
        let insert = import_insert_position(&content);

        let mut actions = Vec::new();
        for diag in &params.context.diagnostics {
            let imports = diag
                .data
                .as_ref()
                .and_then(|d| d.get("imports"))
                .and_then(|v| v.as_array());
            let Some(imports) = imports else { continue };
            for import in imports.iter().filter_map(|v| v.as_str()) {
                let edit = TextEdit {
                    range: Range::new(insert, insert),
                    new_text: format!("import {import}\n"),
                };
                let changes = HashMap::from([(uri.clone(), vec![edit])]);
                actions.push(CodeActionOrCommand::CodeAction(CodeAction {
                    title: format!("Add `import {import}`"),
                    kind: Some(CodeActionKind::QUICKFIX),
                    diagnostics: Some(vec![diag.clone()]),
                    edit: Some(WorkspaceEdit {
                        changes: Some(changes),
                        ..Default::default()
                    }),
                    ..Default::default()
                }));
            }
            // [lsp-effect-fix] A missing effect: add it to the enclosing
            // fn's effect list.
            if let Some(effect) = missing_effect(&diag.message) {
                let at = position_to_offset(&content, diag.range.start) as usize;
                if let Some((offset, text)) = effect_list_edit(&content, at, &effect) {
                    let pos = offset_to_position(&content, offset as u32);
                    let edit = TextEdit { range: Range::new(pos, pos), new_text: text };
                    let changes = HashMap::from([(uri.clone(), vec![edit])]);
                    actions.push(CodeActionOrCommand::CodeAction(CodeAction {
                        title: format!("Add `{effect}` to the function's effects"),
                        kind: Some(CodeActionKind::QUICKFIX),
                        diagnostics: Some(vec![diag.clone()]),
                        edit: Some(WorkspaceEdit { changes: Some(changes), ..Default::default() }),
                        ..Default::default()
                    }));
                }
            }
        }
        self.extra_actions(params, &path, &content, &mut actions);
        actions
    }

    fn respond(&self, response: Response) -> Result<(), Box<dyn Error + Sync + Send>> {
        self.connection.sender.send(Message::Response(response))?;
        Ok(())
    }
}

/// [handler-state-infer] A field type for display: the written type, or `_` for an
/// inferred state field whose type is whatever its initializer resolves to.
fn field_ty_display(ty: &Option<salvo_syntax::ast::Type>) -> String {
    match ty {
        Some(t) => t.to_string(),
        None => "_".to_string(),
    }
}

/// [lsp-hover-field-struct] When a field's type is (possibly through `Mut`,
/// `?`, or a module key) a **struct**, the struct's own `docs::field_section`
/// — so hovering a struct-typed field shows that struct's shape, as hovering
/// the struct name does. `None` for a non-struct field type, or a struct the
/// viewer may not see inside [struct-opaque]. The heading names the struct so
/// a reader can tell these fields apart from the field's own owner note.
fn struct_field_section(    analysis: &Analysis,
    viewer: usize,
    ty: &salvo_syntax::ast::Type,
    link: &dyn Fn(usize, Span) -> Option<String>,
) -> Option<String> {
    let name = type_struct_name(ty)?;
    for (idx, (file, module)) in analysis
        .program
        .files
        .iter()
        .zip(&analysis.program.modules)
        .enumerate()
    {
        for item in &module.items {
            if let salvo_syntax::ast::Item::Struct(s) = item {
                if s.name.name == name {
                    // [struct-opaque] An opaque struct's fields are hidden
                    // outside its module (and its test annex), exactly as
                    // completion hides them.
                    if s.opaque && !sees_inside(&analysis.program, &file.module, viewer) {
                        return None;
                    }
                    let source = file.content.as_str();
                    let scope = docs::struct_scope(s, idx, source, &analysis.program.modules, link);
                    let section = docs::field_section(&s.fields, &scope)?;
                    // Re-head the reused **Fields** section with the struct's
                    // name: without it, two field lists (the owner's and this
                    // one's) would read as one.
                    return Some(section.replacen(
                        "**Fields**",
                        &format!("**`{name}` fields**"),
                        1,
                    ));
                }
            }
        }
    }
    None
}

/// [lsp-hover-field-struct] The base **type name** of a field type when it is
/// a plain named type — through `Mut`/qualifiers and `?` (a `Str?` field is a
/// `Str`, an `Address?` field is an `Address`). `None` for arrays, tuples, fn
/// types and unions, whose shape a single struct's field list would not
/// describe. The module key (`§…`) is stripped, as `receiver_name` does.
fn type_struct_name(ty: &salvo_syntax::ast::Type) -> Option<String> {
    use salvo_syntax::ast::Type;
    match ty {
        Type::Named { base, .. } => {
            Some(base.name.name.split('§').next().unwrap_or(&base.name.name).to_string())
        }
        Type::Nullable { inner, .. } => type_struct_name(inner),
        _ => None,
    }
}

/// [lsp-completion] [when-exhaustive] Where an arm head may be being written:
/// the line up to the cursor is blank or a partial `is …`, and neither it nor
/// the rest of the line opens a `{`. Answers the head's start (after the
/// indentation), the end of the line, and whether there is a partial head to
/// cut from the probe buffer.
fn arm_head_at(text: &str, line_start: usize, cursor: usize) -> Option<(usize, usize, bool)> {
    let before = &text[line_start..cursor];
    let head_text = before.trim_start();
    let head = cursor - head_text.len();
    let line_end = text[cursor..].find('\n').map(|i| cursor + i).unwrap_or(text.len());
    let after = &text[cursor..line_end];
    if before.contains('{') || after.contains('{') || after.contains('}') {
        return None;
    }
    let partial = head_text == "is" || head_text.starts_with("is ");
    if !(head_text.is_empty() || partial) {
        return None;
    }
    Some((head, line_end, partial))
}

/// [lsp-completion] The arms a `when` (or a comptime `[when …]`) at `offset`
/// has yet to cover — `offset` inside its braces and outside every arm body
/// — each with whether `is *` covers the rest (a type dispatch). `None` when
/// no `when` encloses the offset that way.
fn when_missing_arms(analysis: &Analysis, checked: &salvo_core::Checked, file_idx: usize, offset: u32) -> Option<(Vec<String>, bool)> {
    use salvo_syntax::ast::{Expr, Item};
    use salvo_syntax::visit::{walk_fn, Visitor};
    struct Finder {
        offset: u32,
        /// The innermost enclosing `when`: its span, and whether it is
        /// comptime.
        best: Option<(Span, bool)>,
    }
    impl Finder {
        fn consider(&mut self, span: Span, bodies: &[Span], comptime: bool) {
            // [node-origin] Only written code is at an offset of the file.
            let inside = span.is_written() && span.start < self.offset && self.offset < span.end;
            let in_body = bodies.iter().any(|b| b.start < self.offset && self.offset < b.end);
            if inside && !in_body && self.best.is_none_or(|(b, _)| span.len() < b.len()) {
                self.best = Some((span, comptime));
            }
        }
    }
    impl Visitor for Finder {
        fn visit_expr(&mut self, expr: &Expr) {
            if let Expr::When { branches, span, .. } = expr {
                let bodies: Vec<Span> = branches.iter().map(|b| b.body.span).collect();
                self.consider(*span, &bodies, false);
            }
        }
    }
    let module = analysis.program.modules.get(file_idx)?;
    let mut finder = Finder { offset, best: None };
    for item in &module.items {
        if let Item::Fn(f) = item {
            walk_fn(&mut finder, f);
        }
    }
    // A comptime `[when …]` is gone from the program by now (its fn is
    // expanded), so the expansion's record carries its span and arm bodies.
    for w in analysis.comptime_when_arms.iter().filter(|w| w.file == file_idx) {
        finder.consider(w.span, &w.bodies, true);
    }
    let (span, comptime) = finder.best?;
    if comptime {
        let w = analysis.comptime_when_arms.iter().find(|w| w.file == file_idx && w.span == span)?;
        let mut missing = w.missing.clone();
        if w.types && !missing.is_empty() {
            missing.push("*".to_string());
        }
        return Some((missing, w.types));
    }
    checked.when_missing.get(&checked.key_at(file_idx, span)).map(|m| (m.clone(), false))
}

/// [lsp-completion] One item per missing arm (`is Str { }`), and one writing
/// them all when more than one is missing. With snippets the cursor lands in
/// the (first) body; without, the arms are inserted empty. The text carries
/// the line's indentation itself, inserted as is.
fn when_arm_items((missing, _types): &(Vec<String>, bool), range: Range, indent: &str, snippets: bool) -> Vec<CompletionItem> {
    let arm = |check: &str, stop: usize| -> String {
        if snippets {
            format!("is {check} {{\n{indent}    ${stop}\n{indent}}}")
        } else {
            format!("is {check} {{}}")
        }
    };
    let item = |label: String, new_text: String, sort: String, detail: String| CompletionItem {
        label: label.clone(),
        kind: Some(CompletionItemKind::ENUM_MEMBER),
        detail: Some(detail),
        sort_text: Some(sort),
        filter_text: Some(label),
        text_edit: Some(CompletionTextEdit::Edit(TextEdit { range, new_text })),
        insert_text_format: Some(if snippets { InsertTextFormat::SNIPPET } else { InsertTextFormat::PLAIN_TEXT }),
        insert_text_mode: Some(InsertTextMode::AS_IS),
        ..Default::default()
    };
    let mut items: Vec<CompletionItem> = missing
        .iter()
        .enumerate()
        .map(|(i, m)| item(format!("is {m}"), arm(m, 0), format!("1{i:03}"), "an arm this `when` has yet to cover".to_string()))
        .collect();
    // The catch-all `is *` of a type dispatch covers the others, so writing
    // "all of them" means the named ones.
    let named: Vec<&String> = missing.iter().filter(|m| m.as_str() != "*").collect();
    if named.len() > 1 {
        let all: Vec<String> = named.iter().enumerate().map(|(i, m)| arm(m, i + 1)).collect();
        items.push(item(
            format!("is … (all {} missing arms)", named.len()),
            all.join(&format!("\n{indent}")),
            "0".to_string(),
            named.iter().map(|m| format!("is {m}")).collect::<Vec<_>>().join(", "),
        ));
    }
    items
}

/// [lsp-completion] The innermost `Person { name: "x", | }` struct literal
/// containing `offset`, as `(type name, field names already written)` — so
/// completion there can offer the struct's *remaining* fields. `None` for a
/// bare `{...}` literal (no written type to look fields up against) and
/// wherever the cursor is not inside any struct literal's braces at all.
/// Walks every top-level `fn`'s body (field defaults included, via
/// `walk_fn`'s own walk of each field's default) — the only places a struct
/// literal can be written at file scope.
/// The struct literal around `offset`: [type-identity] [name-table] the key
/// of the struct its written type means where it is written, and the fields
/// it already names.
fn struct_lit_at(program: &salvo_core::Program, checked: &Checked, file_idx: usize, offset: u32) -> Option<(String, HashSet<String>)> {
    use salvo_syntax::ast::{Expr, Item, StructLitFieldKind};
    use salvo_syntax::visit::{walk_fn, Visitor};

    struct Finder<'c> {
        checked: &'c Checked,
        offset: u32,
        best: Option<(Span, String, HashSet<String>)>,
    }
    impl Visitor for Finder<'_> {
        fn visit_expr(&mut self, expr: &Expr) {
            let Expr::StructLit { ty, fields, span } = expr else { return };
            if !span.reaches(self.offset) {
                return;
            }
            // Smallest enclosing literal wins, same tie-break as every other
            // offset-containment scan in this file.
            if self.best.as_ref().is_some_and(|(b, ..)| span.len() >= b.len()) {
                return;
            }
            let Some(salvo_syntax::ast::Type::Named { base, .. }) = ty else { return };
            let written: HashSet<String> = fields
                .iter()
                .filter_map(|f| match &f.kind {
                    StructLitFieldKind::Named { name, .. } => Some(name.name.clone()),
                    _ => None,
                })
                .collect();
            self.best = Some((*span, self.checked.written_key(base).to_string(), written));
        }
    }

    let module = program.modules.get(file_idx)?;
    let mut finder = Finder { checked, offset, best: None };
    for item in &module.items {
        if let Item::Fn(f) = item {
            walk_fn(&mut finder, f);
        }
    }
    finder.best.map(|(_, name, written)| (name, written))
}

/// [proj-root-slot] Whether the struct whose type key is `key` declares
/// roots (`struct Pair<T, U>(a, b)`): a value of it is a view, and its type
/// is shown with the roots it was built over.
fn struct_has_roots(program: &salvo_core::Program, key: &str) -> bool {
    let name = salvo_core::typekey::plain(key);
    let declaring = salvo_core::typekey::module_of(key);
    program.files.iter().zip(&program.modules).any(|(file, module)| {
        let here = match declaring {
            Some(m) => file.module.to_string() == m,
            None => true,
        };
        here && module.items.iter().any(|item| {
            matches!(item, salvo_syntax::ast::Item::Struct(s) if s.name.name == name && s.fn_slots.iter().any(|x| matches!(x, salvo_syntax::ast::SlotDecl::Root(_))))
        })
    })
}

/// [lsp-completion] The fields of the struct whose type key is `key`, as
/// `(name, type)` [type-identity]: `Name§module` is that module's `Name`,
/// a plain key std's first. (By written name, the first struct of the name
/// in the program answered, another module's included — the pipeline record C1.)
fn struct_fields(program: &salvo_core::Program, key: &str, viewer: usize) -> Vec<(String, String)> {
    let name = salvo_core::typekey::plain(key);
    let declaring = salvo_core::typekey::module_of(key);
    for (file, module) in program.files.iter().zip(&program.modules) {
        let here = match declaring {
            Some(m) => file.module.to_string() == m,
            None => file.is_std,
        };
        if !here {
            continue;
        }
        for item in &module.items {
            if let salvo_syntax::ast::Item::Struct(s) = item {
                if s.name.name == name {
                    // [struct-opaque] Outside its module (and that module's
                    // test annex) an opaque struct's fields are not offered.
                    if s.opaque && !sees_inside(program, &file.module, viewer) {
                        return Vec::new();
                    }
                    return s.fields.iter().map(|f| (f.name.name.clone(), field_ty_display(&f.ty))).collect();
                }
            }
        }
    }
    Vec::new()
}

/// [struct-opaque] Whether the file `viewer` is the declaring module or its
/// `*.test.sv` annex (module `<m>.test`).
fn sees_inside(program: &salvo_core::Program, declaring: &salvo_core::ModulePath, viewer: usize) -> bool {
    let Some(here) = program.files.get(viewer) else { return false };
    here.module == *declaring
        || (here.is_test
            && here.module.0.len() == declaring.0.len() + 1
            && here.module.0.last().is_some_and(|l| l == "test")
            && here.module.0[..declaring.0.len()] == declaring.0[..])
}

/// [lsp-completion] The name and kind a module's item is offered under, when it is offered:
/// its exported ones, or all of them (`all`).
fn module_item_kind(item: &salvo_syntax::ast::Item, all: bool) -> Option<(String, CompletionItemKind)> {
    use salvo_syntax::ast::Item;
    let (name, kind) = match item {
        Item::Fn(f) if f.exported || all => (f.name.name.clone(), CompletionItemKind::FUNCTION),
        Item::Struct(s) if s.exported || all => (s.name.name.clone(), CompletionItemKind::STRUCT),
        Item::Effect(e) if e.exported || all => (e.name.name.clone(), CompletionItemKind::INTERFACE),
        Item::Handler(h) if h.exported || all => (h.name.name.clone(), CompletionItemKind::CLASS),
        Item::Type(t) if t.exported || all => (t.name.name.clone(), CompletionItemKind::CLASS),
        Item::Qualifier(q) if q.exported || all => (q.name.name.clone(), CompletionItemKind::TYPE_PARAMETER),
        _ => return None,
    };
    (!name.starts_with("__")).then_some((name, kind))
}

/// [lsp-completion] [path-slash] The module path written before the `/` at `slash`
/// (`std/core` of `std/core/`), with where it starts, read off the text: touching segments, or none
/// for a leading `/` (`/cmp`, a name of this module) that does not follow an operand.
fn slash_path_before(text: &str, slash: usize) -> Option<(usize, Vec<String>)> {
    let bytes = text.as_bytes();
    let mut start = slash;
    while start > 0 && (bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'_' || bytes[start - 1] == b'/') {
        start -= 1;
    }
    let path = &text[start..slash];
    if path.is_empty() {
        let after_operand = text[..start].trim_end().chars().next_back().is_some_and(|c| c.is_alphanumeric() || matches!(c, '_' | ')' | ']' | '"' | '\''));
        return (!after_operand).then_some((start, Vec::new()));
    }
    let segs: Vec<String> = path.split('/').map(str::to_string).collect();
    let module_seg = |s: &String| s.chars().next().is_some_and(|c| c.is_ascii_lowercase() || c == '_');
    segs.iter().all(module_seg).then_some((start, segs))
}

/// [lsp-completion] [path-slash] What follows `written/`: the next segment of every module path
/// that holds `written` as a run of its segments (`core/` offers `list/`, `string/`), then the
/// items of the modules it ends (the suffix rule [mod-suffix]); with no segments, the items of
/// this module, private ones too.
fn slash_completions(analysis: &Analysis, written: &[String], file_idx: usize) -> Vec<CompletionItem> {
    let mut out: Vec<CompletionItem> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut push = |out: &mut Vec<CompletionItem>, label: String, filter: String, kind: CompletionItemKind, rank: &str| {
        if seen.insert(format!("{rank}{label}")) {
            out.push(CompletionItem {
                filter_text: Some(filter.clone()),
                insert_text: Some(label.clone()),
                label,
                kind: Some(kind),
                sort_text: Some(format!("{rank}{filter}")),
                ..Default::default()
            });
        }
    };
    if written.is_empty() {
        if let Some(module) = analysis.program.modules.get(file_idx) {
            for item in &module.items {
                if let Some((name, kind)) = module_item_kind(item, true) {
                    push(&mut out, name.clone(), name, kind, "1");
                }
            }
        }
        return out;
    }
    for (idx, (file, ast)) in analysis.program.files.iter().zip(&analysis.program.modules).enumerate() {
        if file.is_test {
            continue;
        }
        let m = &file.module.0;
        let n = written.len();
        for i in 0..m.len().saturating_sub(n - 1) {
            if i + n > m.len() || m[i..i + n] != *written {
                continue;
            }
            if i + n < m.len() {
                let seg = &m[i + n];
                push(&mut out, format!("{seg}/"), seg.clone(), CompletionItemKind::MODULE, "0");
            } else {
                for item in &ast.items {
                    if let Some((name, kind)) = module_item_kind(item, idx == file_idx) {
                        push(&mut out, name.clone(), name, kind, "1");
                    }
                }
            }
        }
    }
    out
}

/// [lsp-completion] [path-slash] The short name of every module with its `/`: where a full name
/// may begin.
fn module_head_items(analysis: &Analysis) -> Vec<CompletionItem> {
    let mut seen: HashSet<String> = HashSet::new();
    let mut out = Vec::new();
    for file in &analysis.program.files {
        if file.is_test {
            continue;
        }
        let Some(last) = file.module.0.last() else { continue };
        if seen.insert(last.clone()) {
            out.push(CompletionItem {
                label: format!("{last}/"),
                filter_text: Some(last.clone()),
                kind: Some(CompletionItemKind::MODULE),
                sort_text: Some(format!("4{last}")),
                ..Default::default()
            });
        }
    }
    out
}

/// [lsp-completion] [fn-reach] The members of the effect written as `path` before a dot
/// (`Net.`): an effect is the namespace of its members.
fn effect_member_items(fns: &[crate::analysis::CompletionFn], path: &str) -> Vec<CompletionItem> {
    let mut seen: HashSet<String> = HashSet::new();
    fns.iter()
        .filter(|f| f.effect.as_deref().is_some_and(|e| salvo_core::typekey::plain(e) == path))
        .filter(|f| seen.insert(f.name.clone()))
        .map(|f| CompletionItem {
            label: f.name.clone(),
            kind: Some(CompletionItemKind::METHOD),
            detail: f.detail.clone(),
            sort_text: Some(format!("1{}", f.name)),
            ..Default::default()
        })
        .collect()
}

/// [lsp-completion] [path-slash] What may follow `import <written>`: the next segment of
/// every module path extending `written`'s module part, and — when that part
/// names a module — its exported items.
fn import_completions(analysis: &Analysis, written: &str) -> Vec<CompletionItem> {
    let (parent, _) = written.rsplit_once(['.', '/']).unwrap_or(("", written));
    let parent: Vec<&str> = if parent.is_empty() { Vec::new() } else { parent.split(['.', '/']).collect() };
    let mut out: Vec<CompletionItem> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for (file, ast) in analysis.program.files.iter().zip(&analysis.program.modules) {
        if file.is_test {
            continue;
        }
        let m = &file.module.0;
        if m.len() > parent.len() && m.iter().zip(&parent).all(|(a, b)| a == b) {
            let seg = &m[parent.len()];
            if seen.insert(format!("m:{seg}")) {
                // [path-slash] A module on its own ends with `/`, so a module
                // written after a `/` is offered with it (`import std/json/`);
                // the dotted spelling cannot carry the mark.
                let label = if written.contains('.') { seg.clone() } else { format!("{seg}/") };
                out.push(CompletionItem {
                    filter_text: Some(seg.clone()),
                    insert_text: Some(label.clone()),
                    label,
                    kind: Some(CompletionItemKind::MODULE),
                    sort_text: Some(format!("0{seg}")),
                    ..Default::default()
                });
            }
        }
        if !parent.is_empty() && m.len() == parent.len() && m.iter().zip(&parent).all(|(a, b)| a == b) {
            for item in &ast.items {
                let Some((name, kind)) = module_item_kind(item, false) else { continue };
                if seen.insert(format!("i:{name}")) {
                    out.push(CompletionItem {
                        label: name.clone(),
                        kind: Some(kind),
                        sort_text: Some(format!("1{name}")),
                        ..Default::default()
                    });
                }
            }
        }
    }
    out
}

/// [lsp-signature-help] From `cursor`, walk left to the `(` of the call the
/// cursor is inside, skipping balanced `()`/`[]` and string literals. Returns
/// the byte offset just after that `(` (where the callee name ends) and the
/// active parameter index — the number of top-level commas between the `(`
/// and the cursor. `None` when the cursor is not inside a call's argument
/// list, or a statement boundary (`{`, `}`, `;`) is reached first.
fn enclosing_call(text: &str, cursor: usize) -> Option<(usize, usize)> {
    let bytes = text.as_bytes();
    let mut depth = 0i32; // nested () inside the arg list
    let mut brackets = 0i32; // nested [] inside the arg list
    let mut commas = 0usize;
    let mut i = cursor;
    // Whether offset `j` sits inside a string literal on its own line. Cheap
    // per-line scan: a call rarely spans many lines, and this only runs on a
    // signature-help request.
    let in_string = |j: usize| -> bool {
        let line_start = text[..j].rfind('\n').map(|p| p + 1).unwrap_or(0);
        let mut s = false;
        let mut k = line_start;
        let lb = text.as_bytes();
        while k < j {
            match lb[k] {
                b'\\' if s => {
                    k += 2;
                    continue;
                }
                b'"' => s = !s,
                _ => {}
            }
            k += 1;
        }
        s
    };
    while i > 0 {
        i -= 1;
        if in_string(i) {
            continue;
        }
        match bytes[i] {
            b')' => depth += 1,
            b']' => brackets += 1,
            b'(' => {
                if depth == 0 {
                    // The opening paren of the enclosing call: commas counted
                    // at this level are the active parameter index.
                    return Some((i, commas));
                }
                depth -= 1;
            }
            b'[' => {
                if brackets == 0 {
                    return None; // inside an index or a comptime bracket, not a call
                }
                brackets -= 1;
            }
            b',' if depth == 0 && brackets == 0 => commas += 1,
            b'{' | b'}' | b';' if depth == 0 && brackets == 0 => return None,
            _ => {}
        }
    }
    None
}

/// [lsp-signature-help] The parameter spans of a signature label
/// (`fn f(a: Int, b: Str) -> …`): each parameter rendered as its own
/// `ParameterInformation` with an offset range into the label, so the client
/// can highlight the active one. The split is on top-level commas between the
/// first `(` and its matching `)`.
fn signature_parameters(label: &str) -> Vec<ParameterInformation> {
    let bytes = label.as_bytes();
    let Some(open) = label.find('(') else { return Vec::new() };
    let mut depth = 0i32;
    let mut params = Vec::new();
    let mut seg_start = open + 1;
    let mut i = open;
    while i < bytes.len() {
        match bytes[i] {
            b'(' | b'[' | b'<' => depth += 1,
            // The `>` of a fn type's `->` closes nothing.
            b'>' if i > 0 && bytes[i - 1] == b'-' => {}
            b')' | b']' | b'>' => {
                depth -= 1;
                if depth == 0 {
                    // The closing `)` of the parameter list.
                    push_param(label, seg_start, i, &mut params);
                    return params;
                }
            }
            b',' if depth == 1 => {
                push_param(label, seg_start, i, &mut params);
                seg_start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    params
}

/// Pushes the parameter spanning `[start, end)` of `label` (trimmed of
/// surrounding spaces) as a `ParameterInformation` with its label offsets.
fn push_param(label: &str, start: usize, end: usize, out: &mut Vec<ParameterInformation>) {
    let raw = &label[start..end];
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return;
    }
    let lead = raw.len() - raw.trim_start().len();
    let begin = (start + lead) as u32;
    let finish = begin + trimmed.len() as u32;
    out.push(ParameterInformation {
        label: ParameterLabel::LabelOffsets([begin, finish]),
        documentation: None,
    });
}

/// [lsp-completion] The byte offset within `line` where a `//` comment
/// begins, or `None` when the cursor's line prefix is not in a comment. A
/// `//` inside a string literal does not start a comment, so string state is
/// tracked across the line prefix.
fn comment_start(line: &str) -> Option<usize> {
    let bytes = line.as_bytes();
    let mut in_str = false;
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' if in_str => {
                i += 2;
                continue;
            }
            b'"' => in_str = !in_str,
            b'/' if !in_str && i + 1 < bytes.len() && bytes[i + 1] == b'/' => return Some(i),
            _ => {}
        }
        i += 1;
    }
    None
}

/// [lsp-enter-indent] The indentation a new line `new_line` of `lines`
/// takes, the rule `vscode/language-configuration.json` writes as
/// `indentationRules` (keep the two in step): the indentation of the nearest
/// non-blank line above, one `unit` more when that line opens a bracket it
/// does not close (`line_opens`), and one less when the new line's own text
/// starts with a closing bracket. `None` with no line above to follow.
fn enter_indent(lines: &[&str], new_line: usize, unit: &str) -> Option<String> {
    let above = lines[..new_line.min(lines.len())].iter().rev().find(|l| !l.trim().is_empty())?;
    let mut indent: String = above.chars().take_while(|c| *c == ' ' || *c == '\t').collect();
    if line_opens(above) {
        indent.push_str(unit);
    }
    let closes = lines.get(new_line).is_some_and(|l| l.trim_start().starts_with(['}', ')', ']']));
    if closes {
        let cut = if indent.ends_with(unit) { unit.len() } else { usize::from(!indent.is_empty()) };
        indent.truncate(indent.len() - cut);
    }
    Some(indent)
}

/// [lsp-enter-indent] Whether `line` opens a bracket for the lines below:
/// outside its trailing `//` comment, some `{`, `(` or `[` is followed by
/// neither its closing bracket nor a quote — the `increaseIndentPattern` of
/// the extension's language configuration. So `if x {`, `} else {`, `struct
/// P {`, `is A {`, `f(a,` and `if c ... else {` open; `is A { 1 }`, a
/// terminal head `if x ...` and a comment-only line do not.
fn line_opens(line: &str) -> bool {
    let code = &line[..comment_start(line).unwrap_or(line.len())];
    code.char_indices().any(|(i, c)| {
        let close = match c {
            '{' => '}',
            '(' => ')',
            '[' => ']',
            _ => return false,
        };
        !code[i + 1..].contains(|d| d == close || d == '"' || d == '\'')
    })
}

/// [lsp-completion] [doc-symbol-ref] The symbols a `[symbol]` reference in a
/// comment may point to: the program's declared types, qualifiers, effects,
/// handlers, and functions — the same set [`docs::DocScope::resolve`]
/// accepts — **plus** the names in scope where the comment sits (a fn's or
/// handler member's parameters, a handler's or `iter fn`'s state fields, and
/// the body's bindings). A doc-ref resolves against those locals first
/// ([`docs::DocScope`] carries them), so a comment in a handler member can
/// link its state field (`[notice_by_id]`) and completion offers it. One
/// entry per name.
fn doc_ref_completions(analysis: &Analysis, view_file: usize, cursor: u32) -> Vec<CompletionItem> {
    use crate::analysis::TypeKind;
    let mut out: Vec<CompletionItem> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    // In-scope locals at the comment's position, offered first — the same
    // bindings code completion offers (parameters, state fields, body
    // `let`s), so a `[…]` ref auto-suggests "things there, as in normal code".
    if let Some(checked) = analysis.checked.as_ref() {
        for local in checked.local_decls.get(&view_file).into_iter().flatten() {
            let in_scope = local.fn_body.reaches(cursor)
                && local.span.is_written()
                && (local.always_in_scope || local.span.start < cursor);
            if in_scope && seen.insert(local.name.clone()) {
                out.push(CompletionItem {
                    label: local.name.clone(),
                    kind: Some(CompletionItemKind::VARIABLE),
                    detail: Some(local.ty.to_string()),
                    sort_text: Some(format!("0{}", local.name)),
                    ..Default::default()
                });
            }
        }
    }
    for (name, kind) in analysis.type_completions.get(view_file).into_iter().flatten() {
        if seen.insert(name.clone()) {
            let k = match kind {
                TypeKind::Struct => CompletionItemKind::STRUCT,
                TypeKind::Effect => CompletionItemKind::INTERFACE,
                TypeKind::Handler => CompletionItemKind::CLASS,
                TypeKind::Qualifier => CompletionItemKind::TYPE_PARAMETER,
                TypeKind::Type => CompletionItemKind::CLASS,
                TypeKind::Parts => CompletionItemKind::ENUM,
            };
            out.push(CompletionItem {
                label: name.clone(),
                kind: Some(k),
                sort_text: Some(format!("0{name}")),
                ..Default::default()
            });
        }
    }
    for f in analysis.completions.get(view_file).into_iter().flatten() {
        if !f.name.starts_with("__") && seen.insert(f.name.clone()) {
            out.push(CompletionItem {
                label: f.name.clone(),
                kind: Some(CompletionItemKind::FUNCTION),
                sort_text: Some(format!("1{}", f.name)),
                ..Default::default()
            });
        }
    }
    out
}

/// [lsp-completion] [mod-namespace] The capitalized path written right
/// before the dot at `dot` (`Json` in `Map<Str, Json.`, `A.B` in `A.B.`), or
/// `None` when what precedes the dot is not such a path: a lowercase
/// segment is a value's field or call, not a namespace.
fn namespace_path_before(text: &str, dot: usize) -> Option<String> {
    let bytes = text.as_bytes();
    let mut start = dot;
    while start > 0 && (bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'_' || bytes[start - 1] == b'.') {
        start -= 1;
    }
    let path = &text[start..dot];
    let capitalized = |seg: &str| seg.chars().next().is_some_and(|c| c.is_ascii_uppercase());
    (!path.is_empty() && path.split('.').all(capitalized)).then(|| path.to_string())
}

/// [lsp-completion] [mod-namespace] Whether the dot at `dot` begins an
/// operand — the leading-dot shorthand `.Thing` — rather than following a
/// value: after `=`, `|`, `(`, `,`, `:`, `<`, `{`, or the keyword `is` or
/// `return`, on the same line. A line-leading dot continues the line
/// before [expr-wrap], and `?.` is a safe call.
fn leading_dot_at(text: &str, dot: usize) -> bool {
    let line_start = text[..dot].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let before = text[line_start..dot].trim_end();
    if before.is_empty() {
        return false;
    }
    if let Some(c) = before.chars().last() {
        if matches!(c, '=' | '|' | '(' | ',' | ':' | '<' | '{') {
            return true;
        }
    }
    let last_word = before.rsplit(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).next().unwrap_or("");
    matches!(last_word, "is" | "return")
}

/// [lsp-completion] [mod-namespace] The path of the namespaces whose
/// bodies hold `offset` (`Json`, `Outer.Inner`), read off the text so a
/// declaration being edited does not hide it: a `namespace X {` opens one
/// until its brace closes, `namespace X ...` until the end of the file.
/// Strings and `//` comments are skipped.
fn enclosing_namespace(text: &str, offset: usize) -> Option<String> {
    let bytes = text.as_bytes();
    let mut depth = 0usize;
    // Open namespaces: the name, and the depth inside their braces
    // (`usize::MAX` for the terminal form).
    let mut open: Vec<(String, usize)> = Vec::new();
    let mut i = 0;
    let mut line_start = true;
    while i < offset.min(bytes.len()) {
        let c = bytes[i];
        if line_start && !c.is_ascii_whitespace() {
            line_start = false;
            let rest = &text[i..];
            let rest = rest.strip_prefix("export ").unwrap_or(rest);
            if let Some(after) = rest.strip_prefix("namespace ") {
                let name: String = after.trim_start().chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
                let tail = after.trim_start()[name.len()..].trim_start();
                if name.chars().next().is_some_and(|c| c.is_ascii_uppercase()) {
                    if tail.starts_with("...") {
                        open.push((name, usize::MAX));
                    } else if tail.starts_with('{') {
                        open.push((name, depth + 1));
                    }
                }
            }
        }
        match c {
            b'\n' => line_start = true,
            b'"' => {
                i += 1;
                while i < bytes.len() && bytes[i] != b'"' && bytes[i] != b'\n' {
                    i += if bytes[i] == b'\\' { 2 } else { 1 };
                }
            }
            b'/' if bytes.get(i + 1) == Some(&b'/') => {
                while i < bytes.len() && bytes[i] != b'\n' {
                    i += 1;
                }
                continue;
            }
            b'{' => depth += 1,
            b'}' => {
                if open.last().is_some_and(|(_, d)| *d == depth) {
                    open.pop();
                }
                depth = depth.saturating_sub(1);
            }
            _ => {}
        }
        i += 1;
    }
    (!open.is_empty()).then(|| open.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>().join("."))
}

fn type_kind_item(kind: crate::analysis::TypeKind) -> CompletionItemKind {
    use crate::analysis::TypeKind;
    match kind {
        TypeKind::Struct => CompletionItemKind::STRUCT,
        TypeKind::Effect => CompletionItemKind::INTERFACE,
        TypeKind::Handler => CompletionItemKind::CLASS,
        TypeKind::Qualifier => CompletionItemKind::TYPE_PARAMETER,
        TypeKind::Type => CompletionItemKind::CLASS,
        TypeKind::Parts => CompletionItemKind::ENUM,
    }
}

/// [lsp-completion] [mod-namespace] What follows `path.`: the next segment
/// of every visible type named under it (a nested namespace once, as a
/// module), then its fns.
fn namespace_member_items(types: &[(String, crate::analysis::TypeKind)], fns: &[crate::analysis::CompletionFn], path: &str) -> Vec<CompletionItem> {
    let prefix = format!("{path}.");
    let mut items: Vec<CompletionItem> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for (name, kind) in types {
        let Some(rest) = name.strip_prefix(&prefix) else { continue };
        let (segment, nested) = match rest.split_once('.') {
            Some((segment, _)) => (segment, true),
            None => (rest, false),
        };
        if !seen.insert(segment.to_string()) {
            continue;
        }
        items.push(CompletionItem {
            label: segment.to_string(),
            kind: Some(if nested { CompletionItemKind::MODULE } else { type_kind_item(*kind) }),
            detail: Some(format!("{prefix}{segment}")),
            sort_text: Some(format!("0{segment}")),
            ..Default::default()
        });
    }
    for f in fns {
        let Some(rest) = f.name.strip_prefix(&prefix) else { continue };
        if rest.contains('.') || !seen.insert(rest.to_string()) {
            continue;
        }
        items.push(CompletionItem {
            label: rest.to_string(),
            kind: Some(CompletionItemKind::FUNCTION),
            detail: Some(f.name.clone()),
            sort_text: Some(format!("1{rest}")),
            ..Default::default()
        });
    }
    items
}

/// [union-tag-scope] [lsp-completion] The arms of the union written as `path` before a dot
/// (`Stops.`): its tags, and its type arms by their tag.
fn union_arm_items(tags: &[crate::analysis::TagEntry], path: &str) -> Vec<CompletionItem> {
    tags.iter()
        .filter(|t| t.union == path)
        .map(|t| CompletionItem {
            label: t.tag.clone(),
            kind: Some(CompletionItemKind::ENUM_MEMBER),
            detail: Some(tag_detail(t)),
            sort_text: Some(format!("0{}", t.tag)),
            ..Default::default()
        })
        .collect()
}

/// A tag as completion shows it: `Stops.Cancelled Int`, `?` when marked.
fn tag_detail(t: &crate::analysis::TagEntry) -> String {
    let mark = if t.marked { "?" } else { "" };
    match &t.payload {
        Some(p) => format!("{mark}{}.{} {p}", t.union, t.tag),
        None => format!("{mark}{}.{}", t.union, t.tag),
    }
}

/// [union-tag-scope] [lsp-completion] The tags unions in scope declare, each bare when only one
/// union declares it and qualified with its union when several do.
fn tag_items(tags: &[crate::analysis::TagEntry]) -> Vec<CompletionItem> {
    let mut items = Vec::new();
    for t in tags.iter().filter(|t| t.declared) {
        let unique = tags.iter().filter(|o| o.declared && o.tag == t.tag).count() == 1;
        let label = if unique { t.tag.clone() } else { format!("{}.{}", t.union, t.tag) };
        items.push(CompletionItem {
            label: label.clone(),
            kind: Some(CompletionItemKind::ENUM_MEMBER),
            detail: Some(tag_detail(t)),
            sort_text: Some(format!("1{label}")),
            ..Default::default()
        });
    }
    items
}

/// [lsp-completion] [mod-namespace] What the leading-dot shorthand `.Thing`
/// may name: the members of the namespace the cursor is in first (a `type`
/// alias's arms resolve there), then the last segment of every other
/// namespaced type, which an expected type in view may expose.
fn leading_dot_items(types: &[(String, crate::analysis::TypeKind)], namespace: Option<&str>) -> Vec<CompletionItem> {
    let own = namespace.map(|n| format!("{n}."));
    let mut items: Vec<CompletionItem> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for (name, kind) in types {
        let Some((_, last)) = name.rsplit_once('.') else { continue };
        let sibling = own.as_deref().and_then(|o| name.strip_prefix(o)).is_some_and(|rest| !rest.contains('.'));
        if !seen.insert(format!("{sibling}{last}")) {
            continue;
        }
        items.push(CompletionItem {
            label: last.to_string(),
            kind: Some(type_kind_item(*kind)),
            detail: Some(name.clone()),
            sort_text: Some(format!("{}{last}", if sibling { "0" } else { "1" })),
            ..Default::default()
        });
    }
    items
}

/// [lsp-completion] Closes a block header the cursor's line leaves open: a
/// line of the probe buffer starting at `line_start` that opens a `while`,
/// `if`, `elif`, `for` or `when` and has no `{` gets ` {}` at its end, so the
/// probe parses and the enclosing fn is still checked. Any other line is
/// left as written.
fn close_open_header(mut probe: String, line_start: usize) -> String {
    let line_end = probe[line_start..].find('\n').map(|i| line_start + i).unwrap_or(probe.len());
    let line = &probe[line_start..line_end];
    let head = line.trim_start().trim_start_matches("} ");
    let opens = ["while ", "if ", "elif ", "for ", "when "].iter().any(|k| head.starts_with(k));
    if opens && !line.contains('{') && !line.trim_end().ends_with("&&") && !line.trim_end().ends_with("||") {
        probe.insert_str(line_end, " {}");
    }
    probe
}

/// [lsp-completion] The offset of the `)` closing the `(` at [open], past
/// nested parentheses and braces, string and character literals and `//`
/// comments; `None` when it is not closed before the enclosing block is, or
/// a literal is left open (as the lexer reads it, at the end of its line).
fn closing_paren(bytes: &[u8], open: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut braces = 0usize;
    let mut i = open;
    while i < bytes.len() {
        match bytes[i] {
            b'{' => braces += 1,
            // The enclosing block closes first: the list is not closed.
            b'}' if braces == 0 => return None,
            b'}' => braces -= 1,
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            b'/' if bytes.get(i + 1) == Some(&b'/') => {
                while i < bytes.len() && bytes[i] != b'\n' {
                    i += 1;
                }
            }
            b'"' | b'\'' => i = literal_end(bytes, i)?,
            _ => {}
        }
        i += 1;
    }
    None
}

/// [lsp-completion] The offset of the quote closing the string or character
/// literal opened at [open], past escapes and a string's `${…}`
/// interpolations; `None` when the line ends first.
fn literal_end(bytes: &[u8], open: usize) -> Option<usize> {
    let quote = bytes[open];
    let mut i = open + 1;
    while i < bytes.len() {
        match bytes[i] {
            b'\n' => return None,
            b'\\' => i += 1,
            b'$' if quote == b'"' && bytes.get(i + 1) == Some(&b'{') => {
                let mut depth = 0usize;
                i += 1;
                while i < bytes.len() {
                    match bytes[i] {
                        b'{' => depth += 1,
                        b'}' => {
                            depth -= 1;
                            if depth == 0 {
                                break;
                            }
                        }
                        b'"' | b'\'' => i = literal_end(bytes, i)?,
                        b'\n' => return None,
                        _ => {}
                    }
                    i += 1;
                }
            }
            q if q == quote => return Some(i),
            _ => {}
        }
        i += 1;
    }
    None
}

/// [lsp-completion] The type of the receiver a dot ending at [end] follows:
/// the smallest typed expression of [file] ending there.
fn dot_receiver(checked: &salvo_core::Checked, file: usize, end: u32) -> Option<&Ty> {
    checked
        .expr_ty
        .iter()
        .filter(|(k, ty)| k.file() == file && k.span.is_written() && k.span.end == end && !matches!(ty, Ty::Unknown))
        .min_by_key(|(k, _)| (k.span.len(), k.span.node))
        .map(|(_, ty)| ty)
}

/// [fn-member-call] [type-identity] The key of the effect an `eff[E]` of
/// type [ty] is sent the members of; `None` for any other type (a
/// multi-face `eff[A, B]` is a tuple of addrs, which no dot sends to).
fn addr_effect_key(ty: &Ty) -> Option<String> {
    match ty.strip_quals() {
        Ty::Named { name, args, .. } if name == "Eff" && args.len() == 1 => match args[0].strip_quals() {
            Ty::Named { name, .. } => Some(name.clone()),
            _ => None,
        },
        _ => None,
    }
}

/// [lsp-completion] The type a receiver of type [ty] matches a first
/// parameter by: the base, without qualifiers, as its key (`struct_fields`
/// reads the module in it). A first parameter is matched by the key it
/// resolves to where it is declared (`CompletionFn::receiver_key`), and by
/// `typekey::plain`, the name it is written as, only when either side is
/// not a key.
fn receiver_name(ty: &Ty) -> Option<String> {
    match ty {
        Ty::Named { name, .. } => Some(name.clone()),
        Ty::Qualified { base, .. } => receiver_name(base),
        Ty::Lit(lit) => Some(lit.base().to_string()),
        Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => None,
        _ => None,
    }
}

/// [lsp-std-source] The embedded std's file `name` as a read-only file on
/// disk, for an editor to open: under the system's temporary directory, in a
/// directory per compiler version, rewritten only when its content differs.
/// `None` when it cannot be written.
fn embedded_std_copy(name: &str, content: &str) -> Option<PathBuf> {
    let path = crate::analysis::std_copy_root().join(name);
    if std::fs::read_to_string(&path).ok().as_deref() != Some(content) {
        std::fs::create_dir_all(path.parent()?).ok()?;
        if let Ok(meta) = std::fs::metadata(&path) {
            let mut perms = meta.permissions();
            #[allow(clippy::permissions_set_readonly_false)]
            perms.set_readonly(false);
            let _ = std::fs::set_permissions(&path, perms);
        }
        std::fs::write(&path, content).ok()?;
        let mut perms = std::fs::metadata(&path).ok()?.permissions();
        perms.set_readonly(true);
        let _ = std::fs::set_permissions(&path, perms);
    }
    Some(path)
}

/// Whether [path] is one of [`embedded_std_copy`]'s files, which belong to no
/// project and are not analysed as one.
fn is_embedded_std_copy(path: &Path) -> bool {
    let dir = crate::analysis::std_copy_root();
    let dir = dir.canonicalize().unwrap_or(dir);
    let path = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    path.starts_with(&dir)
}

/// Where a new `import` line goes: after the last existing top-level
/// import, or at the very top of the file [diag-import-suggest].
fn import_insert_position(content: &str) -> Position {
    let mut line = 0u32;
    for (i, text) in content.lines().enumerate() {
        if text.trim_start().starts_with("import ") {
            line = i as u32 + 1;
        }
    }
    Position::new(line, 0)
}

/// The definition site of a fn declaration [lsp-definition]: the file it
/// lives in and the span of its *name*.
fn fn_def_site(program: &Program, checked: &Checked, key: DeclId) -> Option<DefSite> {
    let decl = checked.decls.fn_decl(&program.modules, key)?;
    // [node-origin] A stamped member's name may be one the stamp made (at a
    // generic target): it is defined where its origin says, the `by` site.
    let span = match &decl.stamped {
        Some(stamp) if decl.name.span.is_expanded() => salvo_core::origin::render(stamp, decl.name.span, String::new()).0,
        _ => decl.name.span,
    };
    Some(DefSite {
        file: checked.decls.file(key),
        span,
    })
}

/// [lsp-definition] Every written part of what the checker recorded a name in `file` to refer to:
/// the range and the declaration, a dotted name's effect and member separately.
fn ref_parts(checked: &Checked, file: usize) -> impl Iterator<Item = (Span, DefSite)> + '_ {
    checked.refs.iter().filter(move |(k, _)| k.file() == file).flat_map(|(k, r)| r.parts(k.span))
}

/// [lsp-rename] What a rename affects: either a fn, identified precisely by
/// its [`DeclId`] (overload-exact, since `fn_refs` already resolved it), or
/// any other declaration, identified by its [`DefSite`]. Fns are kept
/// separate from `refs`' `DefSite`s for the same reason
/// `goto_definition` keeps them separate: a fn's `DefSite` is derived
/// (`fn_def_site`), not stored, so matching occurrences needs the key the
/// table is actually keyed by.
#[derive(Clone, Copy, PartialEq, Eq)]
enum RenameTarget {
    Fn(DeclId),
    Def(DefSite),
}

/// Resolves the cursor to the thing a rename would affect, exactly the way
/// `Server::goto_definition` resolves it to a definition: the smallest
/// reference span containing the cursor, in `fn_refs` first, then
/// `refs`; falling back, when the cursor sits on a
/// declaration's own name rather than a use of it, to the top-level fn
/// whose name span matches, else `decl_name_span_at` for every other
/// declaration kind.
fn resolve_rename_target(
    analysis: &Analysis,
    checked: &Checked,
    file_idx: usize,
    offset: u32,
) -> Option<(Span, RenameTarget)> {
    let mut best: Option<(Span, RenameTarget)> = None;
    let consider = |span: Span, target: RenameTarget, best: &mut Option<(Span, RenameTarget)>| {
        if span.holds(offset)
            && best.is_none_or(|(b, _)| (span.len(), span.node) < (b.len(), b.node))
        {
            *best = Some((span, target));
        }
    };
    for (k, key) in &checked.fn_refs {
        let (file, span) = (&k.file(), &k.span);
        if *file != file_idx {
            continue;
        }
        consider(*span, RenameTarget::Fn(*key), &mut best);
    }
    for (span, site) in ref_parts(checked, file_idx) {
        consider(span, RenameTarget::Def(site), &mut best);
    }
    if let Some(found) = best {
        return Some(found);
    }
    // The cursor is on a declaration's own name, not a reference to it.
    let items = &analysis.program.modules.get(file_idx)?.items;
    let hit = |s: Span| s.holds(offset);
    // A top-level fn is not a `DeclAt` [lsp-definition]; match its name span
    // directly, keyed by its `DeclId` so every overload (not just this
    // file's declaration) collects correctly.
    if let Some((item_idx, f)) = items.iter().enumerate().find_map(|(i, item)| match item {
        Item::Fn(f) if hit(f.name.span) => Some((i, f)),
        _ => None,
    }) {
        return Some((
            f.name.span,
            RenameTarget::Fn(checked.decls.fn_at(file_idx, item_idx)),
        ));
    }
    // [lsp-rename-more] The item name of an `import` is the declaration it
    // imports.
    if let Some((span, key)) = import_fn_ref(analysis, checked, file_idx, offset) {
        return Some((span, RenameTarget::Fn(key)));
    }
    if let Some((span, site)) = import_target(items, &hit, analysis) {
        return Some((span, RenameTarget::Def(site)));
    }
    // [handler-dep-name] The name a handler's dependency is written with.
    let binder = items.iter().find_map(|item| match item {
        Item::Handler(h) => h.effect_names.iter().flatten().find(|n| n.span.is_written() && hit(n.span)),
        _ => None,
    });
    let name_span = match binder {
        Some(n) => n.span,
        None => decl_name_span_at(items, &hit)?,
    };
    Some((
        name_span,
        RenameTarget::Def(DefSite { file: file_idx, span: name_span }),
    ))
}

/// [lsp-rename-more] For a rename of a send member of an effect: the member's
/// name, and the effect's when it is one. The message arm is spelled after the
/// member.
fn message_arm_of(analysis: &Analysis, target: RenameTarget) -> Option<(String, Option<String>)> {
    let RenameTarget::Def(site) = target else { return None };
    let items = &analysis.program.modules.get(site.file)?.items;
    match decl_at(items, &|s: Span| s == site.span)? {
        DeclAt::Member { owner, decl, .. } if decl.is_send => {
            let effect = owner.strip_prefix("effect `").and_then(|o| o.strip_suffix('`')).map(str::to_string);
            Some((decl.name.name.clone(), effect))
        }
        _ => None,
    }
}

/// Every occurrence of `target` across the whole program — every reference
/// plus the declaration's own name — as `(file, span)` pairs [lsp-references].
fn all_occurrences(
    analysis: &Analysis,
    checked: &Checked,
    target: RenameTarget,
) -> Option<Vec<(usize, Span)>> {
    let mut sites: Vec<(usize, Span)> = Vec::new();
    match target {
        RenameTarget::Fn(key) => {
            let decl_site = fn_def_site(&analysis.program, checked, key)?;
            sites.push((decl_site.file, decl_site.span));
            // [node-origin] A copied node is not text of the file it is in.
            for (at, k) in &checked.fn_refs {
                let (file, span) = (&at.file(), &at.span);
                // [call-over-cells] An `over` call's per-leaf copies are the
                // written node, once.
                if *k == key && span.is_written() {
                    sites.push((*file, span.uncopied()));
                }
            }
        }
        RenameTarget::Def(site) => {
            sites.push((site.file, site.span));
            for (k, r) in checked.refs.iter() {
                for (span, s) in r.parts(k.span) {
                    if s == site && span.is_written() {
                        sites.push((k.file(), span.uncopied()));
                    }
                }
            }
        }
    }
    // [lsp-rename-more] The item name in an `import` that names the
    // declaration.
    if let Some(&(decl_file, decl_span)) = sites.first() {
        if let (Some(f), true) = (analysis.program.files.get(decl_file), decl_span.is_written()) {
            let declared = span_text(&f.content, decl_span).to_string();
            for (idx, m) in analysis.program.modules.iter().enumerate() {
                for item in &m.items {
                    let Item::Import(decl) = item else { continue };
                    let Some((name, module)) = decl.path.split_last() else { continue };
                    if name.name == declared
                        && module.iter().map(|s| s.name.as_str()).eq(f.module.0.iter().map(String::as_str))
                    {
                        sites.push((idx, name.span));
                    }
                }
            }
        }
    }
    sites.sort_unstable_by_key(|(file, span)| (*file, span.expn, span.start));
    sites.dedup();
    Some(sites)
}

/// [lsp-rename] The occurrences a rename rewrites. `None` once any lands in
/// the embedded, read-only std (unshadowed): renaming call sites in user code
/// while leaving the std declaration untouched would break the program, so
/// the rename is refused outright rather than silently dropping that
/// occurrence.
fn rename_occurrences(
    analysis: &Analysis,
    checked: &Checked,
    target: RenameTarget,
) -> Option<Vec<(usize, Span)>> {
    let sites = all_occurrences(analysis, checked, target)?;
    for (file, _) in &sites {
        let f = analysis.program.files.get(*file)?;
        if f.is_std && !f.is_shadow {
            return None;
        }
    }
    Some(sites)
}

/// Renders the full source-like signature of a fn declaration, with the
/// *effective* deduction list — inferred/validated (`Checked::deductions`)
/// when available, else as declared — and an explicit return type
/// [fn-ref-table]:
///
/// ```text
/// fn add(a: Int, b: Int) -> [] Int
/// fn greet(person: Person) [Console] -> [person] None
/// fn ok<T>(value: T) -> +Ok [] T
/// ```
/// A declaration found at a name span, including the ones nested inside
/// another declaration's body.
enum DeclAt<'a> {
    Struct(&'a salvo_syntax::ast::StructDecl),
    Qualifier(&'a salvo_syntax::ast::QualifierDecl),
    Effect(&'a salvo_syntax::ast::EffectDecl),
    Handler(&'a salvo_syntax::ast::HandlerDecl),
    Type(&'a salvo_syntax::ast::TypeDecl),
    /// [doc-comment] A `fns` group — the obligation/spread bundle.
    Fns(&'a salvo_syntax::ast::FnsDecl),
    /// [call-over] A named part list, `over Key = Json | *`.
    OverParts(&'a salvo_syntax::ast::OverPartsDecl),
    /// A struct field, handler state field, or qualifier field override.
    Field {
        owner: String,
        /// The owner's own names, in scope for `[symbol]` references
        /// [doc-symbol-ref].
        siblings: Vec<(String, Span)>,
        decl: &'a salvo_syntax::ast::FieldDecl,
    },
    /// A member fn of an effect, handler, or qualifier.
    Member {
        owner: String,
        siblings: Vec<(String, Span)>,
        decl: &'a FnDecl,
    },
}

/// The names a declaration brings into scope for its members' docs:
/// fields, state, constructor parameters and member fns.
fn own_names(item: &Item) -> Vec<(String, Span)> {
    let idents = |names: Vec<(&str, Span)>| -> Vec<(String, Span)> {
        names.into_iter().map(|(n, s)| (n.to_string(), s)).collect()
    };
    match item {
        Item::Struct(s) => idents(
            s.fields
                .iter()
                .map(|f| (f.name.name.as_str(), f.name.span))
                .collect(),
        ),
        Item::Qualifier(q) => idents(
            q.field_overrides
                .iter()
                .map(|f| (f.name.name.as_str(), f.name.span))
                .chain(q.qualifies.iter().map(|f| (f.name.name.as_str(), f.name.span)))
                .collect(),
        ),
        Item::Effect(e) => idents(
            e.fns
                .iter()
                .map(|f| (f.name.name.as_str(), f.name.span))
                .collect(),
        ),
        Item::Handler(h) => idents(
            h.state
                .iter()
                .map(|f| (f.name.name.as_str(), f.name.span))
                .chain(h.params.iter().map(|p| (p.name.name.as_str(), p.name.span)))
                .chain(h.fns.iter().map(|f| (f.name.name.as_str(), f.name.span)))
                .collect(),
        ),
        _ => Vec::new(),
    }
}

/// The declaration whose *name* span satisfies `hit`. Searches top-level
/// declarations and the ones nested in their bodies — struct fields,
/// handler state, effect/handler/qualifier member fns — so hover and
/// go-to-definition reach all of them.
fn decl_at<'a>(items: &'a [Item], hit: &dyn Fn(Span) -> bool) -> Option<DeclAt<'a>> {
    for item in items {
        match item {
            Item::Struct(s) => {
                if hit(s.name.span) {
                    return Some(DeclAt::Struct(s));
                }
                if let Some(f) = s.fields.iter().find(|f| hit(f.name.span)) {
                    return Some(DeclAt::Field {
                        owner: format!("struct `{}`", s.name.name),
                        siblings: own_names(item),
                        decl: f,
                    });
                }
            }
            Item::Qualifier(q) => {
                if hit(q.name.span) {
                    return Some(DeclAt::Qualifier(q));
                }
                let owner = format!("qualifier `{}`", q.name.name);
                if let Some(f) = q.field_overrides.iter().find(|f| hit(f.name.span)) {
                    return Some(DeclAt::Field {
                        owner: format!("{owner} (field override)"),
                        siblings: own_names(item),
                        decl: f,
                    });
                }
                if let Some(f) = q.qualifies.as_ref().filter(|f| hit(f.name.span)) {
                    return Some(DeclAt::Member {
                        owner,
                        siblings: own_names(item),
                        decl: f,
                    });
                }
            }
            Item::Effect(e) => {
                if hit(e.name.span) {
                    return Some(DeclAt::Effect(e));
                }
                if let Some(f) = e.fns.iter().find(|f| hit(f.name.span)) {
                    return Some(DeclAt::Member {
                        owner: format!("effect `{}`", e.name.name),
                        siblings: own_names(item),
                        decl: f,
                    });
                }
            }
            Item::Handler(h) => {
                if hit(h.name.span) {
                    return Some(DeclAt::Handler(h));
                }
                let owner = format!("handler `{}`", h.name.name);
                if let Some(f) = h.state.iter().find(|f| hit(f.name.span)) {
                    return Some(DeclAt::Field {
                        owner: format!("{owner} (state)"),
                        siblings: own_names(item),
                        decl: f,
                    });
                }
                if let Some(f) = h.fns.iter().find(|f| hit(f.name.span)) {
                    return Some(DeclAt::Member {
                        owner,
                        siblings: own_names(item),
                        decl: f,
                    });
                }
            }
            Item::Type(t) => {
                if hit(t.name.span) {
                    return Some(DeclAt::Type(t));
                }
            }
            Item::OverParts(o) => {
                if hit(o.name.span) {
                    return Some(DeclAt::OverParts(o));
                }
            }
            Item::Fns(g) => {
                if hit(g.name.span) {
                    return Some(DeclAt::Fns(g));
                }
                for f in &g.fns {
                    if hit(f.name.span) {
                        return Some(DeclAt::Member {
                            owner: g.name.name.clone(),
                            siblings: own_names(item),
                            decl: f,
                        });
                    }
                }
            }
            _ => {}
        }
    }
    None
}

/// The name span of the declaration satisfying `hit`, for locating the
/// declaration the cursor sits on.
fn decl_name_span_at(items: &[Item], hit: &dyn Fn(Span) -> bool) -> Option<Span> {
    Some(match decl_at(items, hit)? {
        DeclAt::Struct(s) => s.name.span,
        DeclAt::Qualifier(q) => q.name.span,
        DeclAt::Effect(e) => e.name.span,
        DeclAt::Handler(h) => h.name.span,
        DeclAt::Type(t) => t.name.span,
        DeclAt::OverParts(o) => o.name.span,
        DeclAt::Fns(g) => g.name.span,
        DeclAt::Field { decl, .. } => decl.name.span,
        DeclAt::Member { decl, .. } => decl.name.span,
    })
}

/// [call-over] A part list as hover shows it: `over Key = Json | *`.
pub(crate) fn over_parts_signature(o: &salvo_syntax::ast::OverPartsDecl) -> String {
    let alts: Vec<String> = o.alts.iter().map(salvo_syntax::print::over_alt_text).collect();
    format!("over {} = {}", o.name.name, alts.join(" | "))
}

/// [alias] The hover on an alias's name: `parsing.pos: Int`, at the
/// statement that names it and at every use. The expansion wrote each use as
/// a copy of the place, its outermost node at the written name and the
/// nodes inside it at the statement's spans, before the use: which is how a
/// use is told from a written place, whose parts lie inside it.
fn alias_hover(analysis: &Analysis, checked: &Checked, view: &DocView<'_>, offset: u32) -> Option<Hover> {
    use salvo_syntax::ast::{Expr, Stmt};
    use salvo_syntax::visit::{walk_fn, Visitor};
    struct Finder<'s> {
        offset: u32,
        source: &'s str,
        best: Option<(Span, String)>,
    }
    fn path(e: &Expr) -> Option<String> {
        match e {
            Expr::Ident(id) => Some(id.name.clone()),
            Expr::Field { base, field, .. } => Some(format!("{}.{}", path(base)?, field.name)),
            Expr::TupleIndex { base, index, .. } => Some(format!("{}.{index}", path(base)?)),
            _ => None,
        }
    }
    impl Visitor for Finder<'_> {
        fn visit_stmt(&mut self, stmt: &Stmt) {
            let Stmt::Alias(decl) = stmt else { return };
            for b in &decl.bound {
                if b.name.span.is_written() && b.name.span.holds(self.offset) {
                    if let Some(text) = path(&b.place) {
                        self.best = Some((b.name.span, text));
                    }
                }
            }
        }
        fn visit_expr(&mut self, expr: &Expr) {
            let span = expr.span();
            if !span.is_written() || !span.holds(self.offset) {
                return;
            }
            let copied = match expr {
                Expr::Field { base, .. } | Expr::TupleIndex { base, .. } => base.span().end <= span.start,
                Expr::Ident(id) => self.source.get(span.start as usize..span.end as usize).is_some_and(|t| t != id.name),
                _ => false,
            };
            if copied {
                if let Some(text) = path(expr) {
                    self.best = Some((span, text));
                }
            }
        }
    }
    let module = analysis.program.modules.get(view.file)?;
    let mut finder = Finder { offset, source: view.content, best: None };
    for item in &module.items {
        if let Item::Fn(f) = item {
            walk_fn(&mut finder, f);
        }
    }
    let (span, text) = finder.best?;
    let ty = checked.ty_of(view.file, span)?;
    Some(markdown_hover(docs::hover_markdown(&format!("{text}: {ty}"), &[]), view.range(span)))
}

/// A hover whose contents are markdown [doc-markdown].
fn markdown_hover(value: String, range: Range) -> Hover {
    Hover {
        contents: HoverContents::Markup(MarkupContent {
            kind: MarkupKind::Markdown,
            value,
        }),
        range: Some(range),
    }
}



/// [doc-comment] The declaration an `import`'s item name refers to, when the
/// cursor sits on it. `import a.b.Point` names `Point`; the last path
/// segment is the item, and the segments before it are the module — so only
/// a declaration in *that* module counts, which is what keeps two structs of
/// the same name apart.
fn import_target(
    items: &[Item],
    hit: &dyn Fn(Span) -> bool,
    analysis: &Analysis,
) -> Option<(Span, DefSite)> {
    for item in items {
        let Item::Import(decl) = item else { continue };
        let (name, module) = decl.path.split_last()?;
        if !hit(name.span) {
            continue;
        }
        let module_path: Vec<&str> = module.iter().map(|m| m.name.as_str()).collect();
        for (file_idx, (file, ast)) in analysis
            .program
            .files
            .iter()
            .zip(&analysis.program.modules)
            .enumerate()
        {
            if file.module.0 != module_path {
                continue;
            }
            if let Some(span) = decl_name_span_at(&ast.items, &|s: Span| {
                span_text(&file.content, s) == name.name
            }) {
                return Some((
                    name.span,
                    DefSite {
                        file: file_idx,
                        span,
                    },
                ));
            }
        }
    }
    None
}

/// [lsp-import-fn-hover] The fn an `import a.b.name` names, when the cursor
/// is on `name`: its span in the import and the declaration's id.
fn import_fn_ref(
    analysis: &Analysis,
    checked: &Checked,
    file_idx: usize,
    offset: u32,
) -> Option<(Span, DeclId)> {
    let items = &analysis.program.modules.get(file_idx)?.items;
    for item in items {
        let Item::Import(decl) = item else { continue };
        let (name, module) = decl.path.split_last()?;
        if !name.span.holds(offset) {
            continue;
        }
        let module_path: Vec<&str> = module.iter().map(|m| m.name.as_str()).collect();
        for (target, (file, ast)) in analysis
            .program
            .files
            .iter()
            .zip(&analysis.program.modules)
            .enumerate()
        {
            if file.module.0 != module_path {
                continue;
            }
            let found = ast
                .items
                .iter()
                .position(|i| matches!(i, Item::Fn(f) if f.name.name == name.name));
            if let Some(index) = found {
                return Some((name.span, checked.decls.fn_at(target, index)));
            }
        }
    }
    None
}

/// The source text a span covers, for matching a declaration by name.
fn span_text(source: &str, span: Span) -> &str {
    source
        .get(span.start as usize..span.end as usize)
        .unwrap_or("")
}

/// A sentence with its first letter lowered, for splicing after a dash.
fn lowercase_first(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(c) => c.to_lowercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// [doc-module] The file declaring `module` — the one non-annex file with
/// that path, since a module is a file.
fn module_file(analysis: &Analysis, module: &ModulePath) -> Option<usize> {
    analysis
        .program
        .files
        .iter()
        .position(|f| !f.is_test && f.module == *module)
}

/// [doc-module] The module *named* under the cursor, with the span of the
/// name: a `/` module path the checker resolved (`Checked::refs`
/// [fn-overload-at]), or the module part of an `import` path — every
/// segment of a whole-module import [mod-import-module], the segments before
/// the item of a named one. The module part is one name however many
/// segments it has, so the hover covers all of it: `std/fs/mem` in
/// `import std/fs/mem/MemFs`, whichever segment the cursor is on.
fn module_at(
    analysis: &Analysis,
    checked: &Checked,
    file_idx: usize,
    offset: u32,
) -> Option<(Span, ModulePath)> {
    let mut best: Option<(Span, ModulePath)> = None;
    for (k, module) in checked.refs.iter().filter_map(|(k, r)| Some((k, r.module()?))) {
        let (file, span) = (&k.file(), &k.span);
        if *file == file_idx
            && span.holds(offset)
            && best.as_ref().is_none_or(|(b, _)| (span.len(), span.node) < (b.len(), b.node))
        {
            best = Some((*span, module.clone()));
        }
    }
    if best.is_some() {
        return best;
    }
    let items = &analysis.program.modules.get(file_idx)?.items;
    for item in items {
        let Item::Import(decl) = item else { continue };
        let Some(first) = decl.path.first() else { continue };
        let Some(last) = decl.path.last() else { continue };
        if !(first.span.start <= offset && offset < last.span.end) {
            continue;
        }
        // Whole-module import, or the module part of a named one.
        let full: Vec<&str> = decl.path.iter().map(|p| p.name.as_str()).collect();
        let is_module = |segs: &[&str]| {
            analysis
                .program
                .files
                .iter()
                .any(|f| !f.is_test && f.module.0.iter().map(String::as_str).eq(segs.iter().copied()))
        };
        let module_len = if is_module(&full) {
            full.len()
        } else if full.len() > 1 && is_module(&full[..full.len() - 1]) {
            full.len() - 1
        } else {
            return None;
        };
        let end = decl.path[module_len - 1].span.end;
        if offset >= end {
            // On the item name, which `import_target` answers.
            return None;
        }
        let span = Span::new(first.span.start, end);
        let module = ModulePath(full[..module_len].iter().map(|s| s.to_string()).collect());
        return Some((span, module));
    }
    None
}

/// [doc-module] How many of a module's functions its hover lists before
/// counting the rest.
const MODULE_HOVER_FNS: usize = 20;

/// [doc-module] What a module offers, for its hover: the first
/// [`MODULE_HOVER_FNS`] functions a file `here` can call (its exports, or
/// every function when `here` is the module's own file), one signature per
/// name, then a count of the rest; and its exported types by name.
fn module_exports_section(
    ast: &salvo_syntax::ast::Module,
    module_file: usize,
    here: usize,
) -> Option<String> {
    let all = module_file == here;
    let mut fns: Vec<String> = Vec::new();
    let mut seen: HashSet<&str> = HashSet::new();
    let mut types: Vec<&str> = Vec::new();
    for item in &ast.items {
        match item {
            Item::Fn(f) if (f.exported || all) && !f.name.name.starts_with("__") => {
                if seen.insert(f.name.name.as_str()) {
                    fns.push(fn_decl_signature(f, None));
                }
            }
            Item::Struct(s) if s.exported || all => types.push(&s.name.name),
            Item::Effect(e) if e.exported || all => types.push(&e.name.name),
            Item::Handler(h) if h.exported || all => types.push(&h.name.name),
            Item::Type(t) if t.exported || all => types.push(&t.name.name),
            Item::OverParts(o) if o.exported || all => types.push(&o.name.name),
            _ => {}
        }
    }
    if fns.is_empty() && types.is_empty() {
        return None;
    }
    let mut out = String::new();
    if !fns.is_empty() {
        let shown: Vec<&String> = fns.iter().take(MODULE_HOVER_FNS).collect();
        out.push_str("**Functions**\n\n```salvo\n");
        for sig in &shown {
            out.push_str(sig);
            out.push('\n');
        }
        out.push_str("```");
        if fns.len() > shown.len() {
            out.push_str(&format!("\n\nand {} more", fns.len() - shown.len()));
        }
    }
    if !types.is_empty() {
        if !out.is_empty() {
            out.push_str("\n\n");
        }
        let names: Vec<String> = types.iter().map(|t| format!("`{t}`")).collect();
        out.push_str(&format!("**Types**: {}", names.join(", ")));
    }
    Some(out)
}

/// [doc-qualifies-body] The *condition* a predicate qualifier holds under,
/// when its `qualifies` is a single `return <expression>` — then the
/// expression alone is shown, inline. Anything longer is hidden and the
/// qualifier's own doc comment is left to explain it (user decision
/// 2026-09-11): a one-line predicate is the rule itself, while a body with
/// branches or locals is an implementation the reader did not ask for.
///
/// `None` for a qualifier with no `qualifies` (a constructive or provenance
/// one — there is no predicate), a body that is not exactly one `return`, or
/// an expression that does not fit on one line.
fn qualifies_section(
    decl: &salvo_syntax::ast::QualifierDecl,
    source: &str,
) -> Option<String> {
    let f = decl.qualifies.as_ref()?;
    let body = f.body.as_ref()?;
    // [expr-escape] A one-line `qualifies` body is `return <expr>`, which is an
    // expression statement since 2026-09-21.
    let [salvo_syntax::ast::Stmt::Expr(salvo_syntax::ast::Expr::Return {
        value: Some(expr),
        ..
    })] = &body.stmts[..]
    else {
        return None;
    };
    let span = expr.span();
    let text = source
        .get(span.start as usize..span.end as usize)?
        .trim();
    if text.is_empty() || text.contains('\n') {
        return None;
    }
    Some(format!("Holds when `{text}`."))
}

/// A struct's declaration line, without its body: `struct Person canbe Mut`.
pub(crate) fn struct_signature(decl: &salvo_syntax::ast::StructDecl) -> String {
    // [linear-group] [lsp-hover-linear] The `linear` modifier leads the
    // signature, as it does in source: it is the obligation, so a hover that
    // omitted it described the type as if it were ordinary data.
    let mut sig = String::new();
    if decl.linear {
        sig.push_str("linear ");
    }
    sig.push_str(&format!("struct {}", decl.name.name));
    sig.push_str(&generic_list_with_bounds(&decl.generics, &decl.generic_canbe, &decl.generic_not_canbe, &[]));
    if !decl.auto_qualifiers.is_empty() {
        let quals: Vec<String> = decl.auto_qualifiers.iter().map(|q| q.to_string()).collect();
        sig.push_str(&format!(" canbe {}", quals.join(", ")));
    }
    sig
}

/// [linear-generics] [lsp-hover-linear] The generic list *with its bounds*:
/// `<T canbe linear>`. A bound is the only thing that says a generic function
/// or a container may carry an obligation, so leaving it out of a hover hid the
/// one fact a reader is looking for (user request 2026-09-18).
///
/// A `canbe` entry may name a parameter that is not in `generics` — the parser
/// accepts `fn hold<T canbe linear>(…)` with the bound as the declaration — so
/// those are appended rather than dropped.
/// [effect-var] An effect variable reads as written: `[E]`.
pub(crate) fn generic_list_with_bounds(
    generics: &[salvo_syntax::ast::Ident],
    bounds: &[(salvo_syntax::ast::Ident, salvo_syntax::ast::TypeRef)],
    not_bounds: &[(salvo_syntax::ast::Ident, salvo_syntax::ast::TypeRef)],
    effect_vars: &[salvo_syntax::ast::Ident],
) -> String {
    let mut names: Vec<String> = generics.iter().map(|g| g.name.clone()).collect();
    for (g, _) in bounds {
        if !names.contains(&g.name) {
            names.push(g.name.clone());
        }
    }
    if names.is_empty() {
        return String::new();
    }
    let rendered: Vec<String> = names
        .iter()
        .map(|name| {
            if effect_vars.iter().any(|e| &e.name == name) {
                return format!("[{name}]");
            }
            let mut out = name.clone();
            // [linear-generics] One `canbe`, its opt-ins joined by `|`;
            // [proj-type-var] never the `proj` the root-slot lowering adds.
            let mut first = true;
            for (g, bound) in bounds {
                if &g.name == name && bound.name.name != "proj" {
                    out.push_str(&format!("{}{bound}", if first { " canbe " } else { " | " }));
                    first = false;
                }
            }
            // [generic-canbe-mut]
            for (g, bound) in not_bounds {
                if &g.name == name {
                    out.push_str(&format!(" !canbe {bound}"));
                }
            }
            out
        })
        .collect();
    format!("<{}>", rendered.join(", "))
}

fn generic_list(generics: &[salvo_syntax::ast::Ident]) -> String {
    if generics.is_empty() {
        return String::new();
    }
    let names: Vec<&str> = generics.iter().map(|g| g.name.as_str()).collect();
    format!("<{}>", names.join(", "))
}

/// `provenance qualifier Authenticated for Request with Old`.
pub(crate) fn qualifier_signature(decl: &salvo_syntax::ast::QualifierDecl) -> String {
    let mut sig = String::new();
    if decl.subject == QualSubject::Provenance {
        sig.push_str("provenance ");
    }
    sig.push_str(&format!(
        "qualifier {}{} for {}",
        decl.name.name,
        generic_list(&decl.generics),
        decl.of
    ));
    sig
}

/// `effect Random<T>` plus its member signatures, which are the whole
/// point of hovering an effect.
pub(crate) fn effect_signature(decl: &salvo_syntax::ast::EffectDecl) -> String {
    let mut sig = format!("effect {}{}", decl.name.name, generic_list_with_bounds(&decl.generics, &[], &decl.generic_not_canbe, &[]));
    if !decl.fns.is_empty() {
        sig.push_str(" {");
        for f in &decl.fns {
            let params: Vec<String> = f
                .params
                .iter()
                .map(|p| format!("{}: {}", p.name.name, p.ty))
                .collect();
            let ret = match &f.return_type {
                Some(t) => format!(" -> {t}"),
                None => String::new(),
            };
            // [actor-send-fn] A send member reads as it is written.
            let send = if f.is_send { "send " } else { "" };
            sig.push_str(&format!("\n    {send}fn {}({}){}", f.name.name, params.join(", "), ret));
        }
        sig.push_str("\n}");
    }
    sig
}

/// [doc-comment] `fns Next<It, T> { fn next(it: Mut It) -> … }` — the
/// members are the point of a group, so they are always shown.
pub(crate) fn fns_signature(decl: &salvo_syntax::ast::FnsDecl) -> String {
    // [effect-var] A group's effect variable shows as `[E]`, and a member's
    // effect list as written.
    let mut sig = format!("fns {}{}", decl.name.name, generic_list_with_bounds(&decl.generics, &[], &[], &decl.effect_generics));
    if !decl.fns.is_empty() {
        sig.push_str(" {");
        for f in &decl.fns {
            let params: Vec<String> = f
                .params
                .iter()
                .map(|p| format!("{}: {}", p.name.name, p.ty))
                .collect();
            let effects = match &f.effects {
                Some(es) => format!(" [{}]", es.iter().map(|e| e.to_string()).collect::<Vec<_>>().join(", ")),
                None => String::new(),
            };
            let ret = match &f.return_type {
                Some(t) => format!(" -> {t}"),
                None => String::new(),
            };
            sig.push_str(&format!(
                "\n    fn {}({}){}{}",
                f.name.name,
                params.join(", "),
                effects,
                ret
            ));
        }
        sig.push_str("\n}");
    }
    sig
}

/// `handler CyclicRandom<T>(values: List<T>) for Random<T>` — several faces
/// comma-separated, as the declaration writes them [effect-handler-multi].
pub(crate) fn handler_signature(decl: &salvo_syntax::ast::HandlerDecl) -> String {
    let params: Vec<String> = decl
        .params
        .iter()
        .map(|p| format!("{}: {}", p.name.name, p.ty))
        .collect();
    let params = if params.is_empty() {
        String::new()
    } else {
        format!("({})", params.join(", "))
    };
    let faces: Vec<String> = decl.of.iter().map(|of| of.to_string()).collect();
    format!(
        "handler {}{}{} for {}",
        decl.name.name,
        generic_list_with_bounds(&decl.generics, &[], &decl.generic_not_canbe, &[]),
        params,
        faces.join(", ")
    )
}

/// `type Number = Int | Long`, or `intrinsic type List<T> canbe Mut`.
pub(crate) fn type_signature(decl: &salvo_syntax::ast::TypeDecl) -> String {
    let mut sig = String::new();
    // [linear-group] [lsp-hover-linear] `linear intrinsic type Reply<T>`, in
    // the source order of its modifiers.
    if decl.linear {
        sig.push_str("linear ");
    }
    if decl.intrinsic {
        sig.push_str("intrinsic ");
    }
    sig.push_str(&format!(
        "type {}{}",
        decl.name.name,
        generic_list_with_bounds(&decl.generics, &decl.generic_canbe, &decl.generic_not_canbe, &[])
    ));
    if !decl.auto_qualifiers.is_empty() {
        let quals: Vec<String> = decl.auto_qualifiers.iter().map(|q| q.to_string()).collect();
        sig.push_str(&format!(" canbe {}", quals.join(", ")));
    }
    if let Some(alias) = &decl.alias {
        sig.push_str(&format!(" = {alias}"));
    }
    sig
}

pub(crate) fn fn_signature(program: &Program, checked: &Checked, key: DeclId) -> Option<String> {
    let module = program.modules.get(checked.decls.loc(key)?.file)?;
    let decl = checked.decls.fn_decl(&program.modules, key)?;
    // [lsp-hover-iter-fn] An `iter fn` is desugared into a minter and a
    // `next` over a generated struct; either reads as the `iter fn` written.
    if let Some(sig) = iter_fn_signature(module, decl) {
        return Some(sig);
    }
    // [effect-alias] [effect-prereq] The effects as the program means them
    // (the pipeline record R6): aliases flattened, prerequisites and the effects of
    // fn-typed parameters added.
    let expanded = checked.effects_taken_by(checked.decls.loc(key)?.file, decl).map(|v| v.as_slice());
    Some(fn_decl_signature_with(decl, checked.deductions.get(&salvo_core::check::Key::name_of(key)).map(|d| d.as_slice()), expanded))
}

/// [lsp-hover-iter-fn] Whether `f` is the `next` an `iter fn` became: it
/// is named `State.next` for the state's name, and its one parameter is the generated `__p_`.
pub(crate) fn is_generated_next(f: &FnDecl) -> bool {
    f.iter_state_name.as_ref().is_some_and(|s| f.name.name == format!("{}.next", s.name)) && f.params.len() == 1 && f.params[0].name.name == "__p_"
}

/// [lsp-hover-iter-fn] The minter and the `next` an `iter fn` became, found
/// from either half by the state name both carry.
fn iter_fn_halves<'a>(module: &'a salvo_syntax::ast::Module, decl: &FnDecl) -> Option<(&'a FnDecl, &'a FnDecl)> {
    let state = decl.iter_state_name.as_ref()?;
    let mut minter = None;
    let mut next = None;
    for item in &module.items {
        let Item::Fn(f) = item else { continue };
        if f.iter_state_name.as_ref().is_none_or(|n| n.name != state.name) {
            continue;
        }
        if is_generated_next(f) {
            next = Some(f);
        } else {
            minter = Some(f);
        }
    }
    Some((minter?, next?))
}

/// [lsp-hover-iter-fn] The minter an `iter fn` became, from either half.
fn iter_fn_minter<'a>(module: &'a salvo_syntax::ast::Module, decl: &FnDecl) -> Option<&'a FnDecl> {
    iter_fn_halves(module, decl).map(|(minter, _)| minter)
}

/// [lsp-hover-iter-fn] `iter fn name(params) [effects] -> T`
/// for the minter or the `next` an `iter fn` became, from the two of them.
pub(crate) fn iter_fn_signature(module: &salvo_syntax::ast::Module, decl: &FnDecl) -> Option<String> {
    let (minter, next) = iter_fn_halves(module, decl)?;
    let mut sig = fn_decl_signature(minter, None);
    // Swap the generated return type for the declared element shape.
    let ret = next.return_type.as_ref()?.to_string();
    if let Some(at) = sig.find(" -> ") {
        let tail_end = sig[at + 4..].find(" => ").map(|e| at + 4 + e).unwrap_or(sig.len());
        sig.replace_range(at + 4..tail_end, &ret);
    }
    if let Some(effects) = &next.effects {
        if minter.effects.as_ref().is_none_or(|e| e.is_empty()) && !effects.is_empty() {
            let list: Vec<String> = effects.iter().map(|e| e.to_string()).collect();
            if let Some(at) = sig.find(" -> ") {
                sig.insert_str(at, &format!(" [{}]", list.join(", ")));
            }
        }
    }
    // The minter's effect list is the generated `[]` when the written fn had
    // none; the `next` carries what it declared.
    if next.effects.as_ref().is_none_or(|e| e.is_empty()) {
        sig = sig.replacen(" [] -> ", " -> ", 1);
    }
    Some(format!("iter {sig}"))
}

/// A fn's source-like signature. `inferred` is the whole-program deduction
/// list when there is one — effect and handler members are not keyed by their `DeclId`, so
/// they render their declared list only [doc-comment].
pub(crate) fn fn_decl_signature(decl: &FnDecl, inferred: Option<&[ParamDeduction]>) -> String {
    fn_decl_signature_with(decl, inferred, None)
}

/// `fn_decl_signature` with the checker's expanded effect list, rendered in
/// place of the written one: the capabilities (`use`, `spawn`) and the `any`
/// entries as written, then every effect the list means.
pub(crate) fn fn_decl_signature_with(decl: &FnDecl, inferred: Option<&[ParamDeduction]>, effects: Option<&[Ty]>) -> String {
    let mut sig = String::from("fn ");
    sig.push_str(&decl.name.name);
    // [linear-generics] [lsp-hover-linear] With bounds: `<T canbe linear>` is
    // what tells a reader this function may be handed an obligation.
    sig.push_str(&generic_list_with_bounds(&decl.generics, &decl.generic_canbe, &decl.generic_not_canbe, &decl.effect_generics));
    let params: Vec<String> = decl
        .params
        .iter()
        .map(|p| {
            format!(
                "{}{}: {}",
                if p.variadic { "..." } else { "" },
                p.name.name,
                p.ty
            )
        })
        .collect();
    sig.push_str(&format!("({})", params.join(", ")));

    match effects {
        Some(expanded) if decl.effects.is_some() || !expanded.is_empty() => {
            use salvo_syntax::ast::EffectRef;
            let mut shown: Vec<String> = Vec::new();
            let mut weak: Vec<&str> = Vec::new();
            for e in decl.effects.iter().flatten() {
                match e {
                    EffectRef::Effect(_) => {}
                    // [effect-claim] A claimed entry is shown as written.
                    EffectRef::Claimed { effect: r, .. } => {
                        weak.push(r.name.name.as_str());
                        shown.push(e.to_string());
                    }
                    _ => shown.push(e.to_string()),
                }
            }
            for t in expanded {
                let text = t.to_string();
                let base = text.split('<').next().unwrap_or(&text);
                if !weak.contains(&base) {
                    shown.push(text);
                }
            }
            sig.push_str(&format!(" [{}]", shown.join(", ")));
        }
        _ => {
            if let Some(effects) = &decl.effects {
                let effects: Vec<String> = effects.iter().map(|e| e.to_string()).collect();
                sig.push_str(&format!(" [{}]", effects.join(", ")));
            }
        }
    }

    // [proj-infer] Nested roots render where they are written, on the
    // return type's positions.
    match &decl.return_type {
        Some(ty) => sig.push_str(&format!(" -> {ty}")),
        None => sig.push_str(" -> None"),
    }
    if let Some(cref) = &decl.constructs {
        sig.push_str(&format!(" as {cref}"));
    }
    // [deduce-syntax] The *effective* contract, in the source spelling: the
    // whole-program pass's list when there is one (written entries and the
    // inferred rest, indistinguishable here — which is the point), else the
    // declared clause alone (effect and handler members are not keyed by their `DeclId`).
    let clause = match inferred {
        Some(deductions) => render_deductions(deductions, decl),
        None => decl
            .deductions
            .as_ref()
            .map(|list| render_declared(list))
            .unwrap_or_default(),
    };
    if !clause.is_empty() {
        sig.push_str(&format!(" => {clause}"));
    }
    // Fn-typed parameters with a written group render theirs too. (The
    // opaque lends entry renders inline in the parameter's own type — a
    // list holding only that would render an empty group.)
    for p in &decl.params {
        if let salvo_syntax::ast::Type::Fn { deductions: Some(list), .. } = &p.ty {
            let rendered = render_declared(list);
            if !rendered.is_empty() {
                sig.push_str(&format!(" =>[{}] {rendered}", p.name.name));
            }
        }
    }
    sig
}

/// Renders an effective deduction clause [deduce-syntax]: `!p` for a moved
/// parameter, bare for keep-all, `p: A B` for an exhaustive set (`p: None`
/// when it is empty), `p: -A` for a delta, and `in (a | b)` for the
/// parameters the result holds borrows of [proj-infer]. Empty when there is
/// nothing to say (every parameter kept whole, nothing lent).
fn render_deductions(
    deductions: &[ParamDeduction],
    decl: &salvo_syntax::ast::FnDecl,
) -> String {
    // [copy-scalar-free] A Copy scalar's fate is nothing to deduce, so the
    // hover leaves it out, as the clause may.
    let scalar = |name: &str| -> bool {
        decl.params.iter().any(|p| {
            p.name.name == name
                && salvo_syntax::is_copy_scalar_type(&p.ty)
        })
    };
    let mut entries: Vec<String> = deductions
        .iter()
        .filter(|d| !scalar(&d.param))
        .filter_map(|d| {
            if !d.kept {
                return Some(format!("!{}", d.param));
            }
            match &d.effect {
                QualEffect::KeepAll => None,
                QualEffect::Exhaustive(keep) if keep.is_empty() => Some(format!("{}: None", d.param)),
                QualEffect::Exhaustive(keep) => Some(format!("{}: {}", d.param, keep.join(" "))),
                QualEffect::Remove(dropped) => Some(format!(
                    "{}: {}",
                    d.param,
                    dropped
                        .iter()
                        .map(|q| format!("-{q}"))
                        .collect::<Vec<_>>()
                        .join(" ")
                )),
            }
        })
        .collect();
    // [proj-infer] Lends already shown on the return type's nested
    // positions (`-> Mut List<T in p>`) are not repeated here; what remains is lends
    // written per field (`.f: in a`) or inferred from the body.
    let opaque: HashSet<&str> = decl
        .deductions
        .iter()
        .flatten()
        .filter(|d| matches!(d.target, salvo_syntax::ast::DeductionTarget::Opaque))
        .filter_map(|d| d.proj_sources())
        .flatten()
        .map(|i| i.name.as_str())
        .collect();
    let lent: Vec<&str> = deductions
        .iter()
        .filter(|d| d.lent)
        .filter(|d| !opaque.contains(d.param.as_str()))
        .map(|d| d.param.as_str())
        .collect();
    if !lent.is_empty() {
        entries.push(format!("in {}", salvo_syntax::roots::in_roots_text(&lent)));
    }
    entries.join(", ")
}

/// Renders a written clause as written [deduce-syntax].
fn render_declared(list: &[salvo_syntax::ast::Deduction]) -> String {
    use salvo_syntax::ast::{DeductionKind, DeductionTarget};
    let names = |items: &[salvo_syntax::ast::TypeRef]| -> Vec<String> {
        items.iter().map(|q| q.to_string()).collect()
    };
    let target = |d: &salvo_syntax::ast::Deduction| -> String {
        match &d.target {
            DeductionTarget::Param { name, path } => {
                let mut s = name.name.clone();
                for f in path {
                    s.push('.');
                    s.push_str(&f.name);
                }
                s
            }
            DeductionTarget::Result { path } => {
                let mut s = String::new();
                for f in path {
                    s.push('.');
                    s.push_str(&f.name);
                }
                s
            }
            DeductionTarget::Opaque => String::new(),
        }
    };
    let entries: Vec<String> = list
        .iter()
        // A bare kept entry says what the default says: nothing to show.
        .filter(|d| !matches!(d.kind, DeductionKind::KeepAll))
        // [proj-infer] The opaque lends render on the return type
        // (`-> Mut List<T in p>`), where they are written.
        .filter(|d| !matches!(d.target, DeductionTarget::Opaque))
        .map(|d| {
            let t = target(d);
            match &d.kind {
                DeductionKind::KeepAll => t,
                // [implicit-with] The fill-together relation, as written: a
                // chain renders as one entry, which is how it was read.
                DeductionKind::With { others } => format!(
                    "{t} with {}",
                    others
                        .iter()
                        .map(|i| i.name.clone())
                        .collect::<Vec<_>>()
                        .join(" with ")
                ),
                DeductionKind::Moved => format!("!{t}"),
                DeductionKind::Deferred => format!("defer {t}"),
                DeductionKind::Exhaustive { quals, reapplied }
                    if quals.is_empty() && reapplied.is_empty() =>
                {
                    format!("{t}: None")
                }
                // [deduce-reapply] The `+` is part of the contract a reader
                // needs: it says this function *establishes* the claim rather
                // than passing one along.
                DeductionKind::Exhaustive { quals, reapplied } => {
                    let mut shown = names(quals);
                    shown.extend(names(reapplied).iter().map(|q| format!("+{q}")));
                    format!("{t}: {}", shown.join(" "))
                }
                DeductionKind::Remove(items) => format!(
                    "{t}: {}",
                    names(items).iter().map(|q| format!("-{q}")).collect::<Vec<_>>().join(" ")
                ),
                // [qual-preserve] Part of the contract a reader needs: the
                // call keeps other values' dependent claims about this
                // parameter alive.
                DeductionKind::Preserve(quals) => {
                    format!("{t}: preserve {}", names(quals).join(" "))
                }
                DeductionKind::Proj(sources) => {
                    let srcs: Vec<&str> = sources.iter().map(|s| s.name.as_str()).collect();
                    if t.is_empty() {
                        format!("in {}", salvo_syntax::roots::in_roots_text(&srcs))
                    } else {
                        format!("{t}: in {}", salvo_syntax::roots::in_roots_text(&srcs))
                    }
                }
            }
        })
        .collect();
    entries.join(", ")
}

/// URI -> canonical absolute path (`None` for non-file URIs, which the
/// server ignores). For files that do not exist on disk yet (unsaved
/// buffers), the *parent* is canonicalized so symlinked directories
/// (macOS `/var` -> `/private/var`) still match the workspace root.
fn file_path(uri: &Url) -> Option<PathBuf> {
    let path = uri.to_file_path().ok()?;
    if let Ok(canonical) = path.canonicalize() {
        return Some(canonical);
    }
    let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else {
        return Some(path);
    };
    match parent.canonicalize() {
        Ok(parent) => Some(parent.join(name)),
        Err(_) => Some(path),
    }
}

/// An open document as the analysis sees it: one of `program.files`.
struct DocView<'a> {
    file: usize,
    content: &'a str,
    /// [node-origin] The program's modules, the file's among them: where a
    /// copied node's stamp is.
    modules: &'a [std::sync::Arc<salvo_syntax::ast::Module>],
}

impl DocView<'_> {
    /// The document position as an offset into the file.
    fn offset(&self, position: Position) -> u32 {
        position_to_offset(self.content, position)
    }

    /// The file's module.
    fn module(&self) -> Option<&salvo_syntax::ast::Module> {
        self.modules.get(self.file).map(|m| &**m)
    }

    /// A span of the file as a range of this document: [node-origin] a copied
    /// node's where it lands (`origin::landing`) — or, when that is another
    /// file (a stamp's copy for a field of an imported type), the `by` site
    /// the copy was stamped at.
    fn range(&self, span: Span) -> Range {
        let (file, at) = salvo_core::origin::landing(self.modules, self.file, span);
        let at = match self.module().and_then(|m| salvo_core::origin::stamp_of(m, span)) {
            Some((_, stamp)) if file != self.file => stamp.site,
            _ => at,
        };
        span_to_range(self.content, at)
    }
}

/// The document at `path`: a file of the analysis. Normally a user `.sv`
/// file; for the std self-analysis [lsp-std-source] the open document *is* a
/// std file (a read-only copy under the temp root), so std files are matched
/// too — the `root.join(name) == path` test is exact, and a project
/// analysis's std files live under the project root, never at an opened path.
/// The document at `path`: a file of the analysis. Normally a user `.sv`
/// file; for the std self-analysis [lsp-std-source] the open document *is* a
/// std file (a read-only copy under the temp root `analysis.root`), so std
/// files are matched too. A **non-std** file is preferred when both would
/// match, so a project analysis (whose std files live under the project root
/// but are never the opened path) is unaffected.
fn doc_view<'a>(analysis: &'a Analysis, path: &Path) -> Option<DocView<'a>> {
    let files = &analysis.program.files;
    let exact = |f: &salvo_core::SourceFile| analysis.root.join(&f.name) == path;
    // Exact match, non-std preferred (a project analysis's std files live
    // under the project root and are never the opened path).
    if let Some(file) = files
        .iter()
        .position(|f| (!f.is_std || f.is_shadow) && exact(f))
        .or_else(|| files.iter().position(exact))
    {
        return Some(DocView { file, content: &files[file].content, modules: &analysis.program.modules });
    }
    // [lsp-std-source] Fallback for a std-copy path: the opened URI may be
    // canonicalized (macOS resolves `/var` to `/private/var`) while
    // `analysis.root` is not, so an exact compare misses. Compare canonical
    // forms. Confined to this fallback so normal resolution stays byte-exact.
    let want = path.canonicalize().ok()?;
    let file = files
        .iter()
        .position(|f| analysis.root.join(&f.name).canonicalize().ok() == Some(want.clone()))?;
    Some(DocView { file, content: &files[file].content, modules: &analysis.program.modules })
}

/// [doc-example] The example file `offset` of `view` is inside, as a view
/// of its own, with the offset into it: `None` outside every example.
fn example_view<'a>(analysis: &'a Analysis, view: &DocView<'a>, offset: u32) -> Option<(DocView<'a>, u32)> {
    let files = &analysis.program.files;
    files.iter().enumerate().find_map(|(i, f)| {
        let doc = f.doc_example.as_ref().filter(|d| d.host == view.file)?;
        let at = doc.example_offset(&f.content, offset)?;
        Some((DocView { file: i, content: &f.content, modules: view.modules }, at))
    })
}

/// [doc-example] A range of example file `example` as a range of its host,
/// whose text is `host`.
fn host_range(analysis: &Analysis, example: usize, host: &str, range: Range) -> Range {
    let file = &analysis.program.files[example];
    let Some(doc) = &file.doc_example else { return range };
    let at = |p: Position| offset_to_position(host, doc.host_offset(&file.content, position_to_offset(&file.content, p)));
    Range { start: at(range.start), end: at(range.end) }
}

/// `diag` as the LSP sees it, at `span` of `content`.
fn to_lsp_diagnostic(diag: &FileDiagnostic, content: &str, span: Span) -> Diagnostic {
    Diagnostic {
        range: span_to_range(content, span),
        severity: Some(match diag.severity {
            Severity::Error => DiagnosticSeverity::ERROR,
            // [type-query] [proj-query] A type or proj report shows as a
            // warning: never an error.
            Severity::Warning | Severity::Type | Severity::Proj => DiagnosticSeverity::WARNING,
        }),
        source: Some("salvo".to_string()),
        // [diag-id] The id, so a quickfix keys on what the diagnostic is
        // rather than on its wording.
        code: diag.id.map(|id| NumberOrString::String(id.to_string())),
        message: diag.message.clone(),
        // Import suggestions ride along for codeAction [diag-import-suggest].
        data: (!diag.suggested_imports.is_empty())
            .then(|| serde_json::json!({ "imports": diag.suggested_imports })),
        ..Default::default()
    }
}

fn span_to_range(content: &str, span: Span) -> Range {
    // [node-origin] A copied node no stamp places (`origin::landing` found
    // none) has its template's range, not text of this document: placed at
    // its end, where nothing is.
    if span.is_expanded() {
        let end = offset_to_position(content, content.len() as u32);
        return Range { start: end, end };
    }
    Range {
        start: offset_to_position(content, span.start),
        end: offset_to_position(content, span.end),
    }
}

/// Byte offset -> LSP position (0-based line, UTF-16 code-unit column).
pub fn offset_to_position(text: &str, offset: u32) -> Position {
    let mut offset = (offset as usize).min(text.len());
    // Clamp to a char boundary (spans always are; belt and braces).
    while offset > 0 && !text.is_char_boundary(offset) {
        offset -= 1;
    }
    let mut line = 0u32;
    let mut line_start = 0usize;
    for (i, b) in text.as_bytes()[..offset].iter().enumerate() {
        if *b == b'\n' {
            line += 1;
            line_start = i + 1;
        }
    }
    let character = text[line_start..offset]
        .chars()
        .map(|c| c.len_utf16() as u32)
        .sum();
    Position { line, character }
}

/// LSP position (0-based line, UTF-16 code-unit column) -> byte offset,
/// clamped to the document / line end.
pub fn position_to_offset(text: &str, position: Position) -> u32 {
    let mut line_start = 0usize;
    if position.line > 0 {
        let mut line = 0u32;
        let mut found = false;
        for (i, b) in text.bytes().enumerate() {
            if b == b'\n' {
                line += 1;
                if line == position.line {
                    line_start = i + 1;
                    found = true;
                    break;
                }
            }
        }
        if !found {
            return text.len() as u32;
        }
    }
    let mut units = 0u32;
    for (i, c) in text[line_start..].char_indices() {
        if c == '\n' || units >= position.character {
            return (line_start + i) as u32;
        }
        units += c.len_utf16() as u32;
    }
    text.len() as u32
}

#[cfg(test)]
mod closing_paren_tests {
    use super::closing_paren;

    // [lsp-completion] The argument list a dot-call probe cuts.
    #[test]
    fn the_list_ends_where_the_lexer_says() {
        fn at(text: &str) -> Option<&str> {
            closing_paren(text.as_bytes(), text.find('(').unwrap()).map(|i| &text[..=i])
        }
        assert_eq!(at("skip()"), Some("skip()"));
        assert_eq!(at("skip(f(1), 2) + 1"), Some("skip(f(1), 2)"));
        assert_eq!(at("skip(\")(\", ')') x"), Some("skip(\")(\", ')')"));
        assert_eq!(at("skip(\"a ${g(\"b)\")} c\") x"), Some("skip(\"a ${g(\"b)\")} c\")"));
        assert_eq!(at("skip(1, // don't (\n 2) x"), Some("skip(1, // don't (\n 2)"));
        assert_eq!(at("skip({ 1 }) x"), Some("skip({ 1 })"));
        // Not closed: before the block closes, at the end of the text, or
        // with a literal left open on its line.
        assert_eq!(at("skip(\n}\nfn f(x) {}"), None);
        assert_eq!(at("skip(1, 2"), None);
        assert_eq!(at("skip(\"ab\nlet x = \")\""), None);
    }
}

#[cfg(test)]
mod enter_tests {
    use super::{enter_indent, line_opens};

    // [lsp-enter-indent]
    #[test]
    fn a_new_line_takes_its_scopes_indentation() {
        let at = |text: &str| {
            let lines: Vec<&str> = text.split('\n').collect();
            enter_indent(&lines, lines.len() - 1, "    ")
        };
        assert_eq!(at("fn f() {\n").as_deref(), Some("    "), "after a `{{`");
        assert_eq!(at("struct P {\n    a: Int\n").as_deref(), Some("    "), "in a struct body");
        assert_eq!(at("fn f() {\n    if x {\n        y()\n    }\n\n").as_deref(), Some("    "), "after a `}}` and a blank line");
        assert_eq!(at("fn f() {\n    if x ...\n").as_deref(), Some("    "), "after a terminal head");
        assert_eq!(at("    when x {\n        is A { 1 }\n").as_deref(), Some("        "), "after a closed arm");
        assert_eq!(at("    when x {\n        is A {\n").as_deref(), Some("            "), "in an open arm");
        assert_eq!(at("    } else {\n").as_deref(), Some("        "), "after `}} else {{`");
        assert_eq!(at("    if x {\n}").as_deref(), Some("    "), "a closing bracket on the new line");
        assert_eq!(at("    f(a,\n").as_deref(), Some("        "), "an open call");
        assert_eq!(at("    // a {\n").as_deref(), Some("    "), "a comment's bracket opens nothing");
        assert_eq!(at("").as_deref(), None, "nothing above");
        assert!(line_opens("if x { // don't"), "a comment after the bracket");
        assert!(!line_opens("    is .Str { \"\\\"${json.value}\\\"\" }"), "a closed arm with a string");
        assert!(!line_opens("    let s = \"{\""), "a bracket in a string");
    }

    /// The extension states the same rule as patterns. There is no
    /// JavaScript regex engine here to run them, so they were compared with
    /// `line_opens` outside the suite (on these cases and every line of std
    /// and the examples); this guards against editing one without the other.
    #[test]
    fn the_extension_states_the_same_rule() {
        let config = include_str!("../../../vscode/language-configuration.json");
        let increase = r#""increaseIndentPattern": "^((?!//).)*(\\{[^}\"']*|\\([^)\"']*|\\[[^\\]\"']*)(//.*)?$""#;
        assert!(config.contains(increase), "vscode/language-configuration.json changed its increaseIndentPattern: update `line_opens` and this test together");
        assert!(config.contains(r#""decreaseIndentPattern": "^\\s*[}\\])]""#), "decreaseIndentPattern changed");
        // [lsp-comment-end] The client half of ending a comment block: Enter
        // on a `//`-only line adds no `// `, ahead of the continuing rule.
        let ends = r#""beforeText": "^\\s*//\\s*$",
      "afterText": "^\\s*$",
      "action": { "indent": "none" }"#;
        let at = config.find(ends).expect("vscode/language-configuration.json lost the rule ending a comment block on an empty `//` line");
        assert!(at < config.find(r#""appendText": "// ""#).unwrap(), "the empty-comment rule must come before the continuing one");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // [cli-lsp] Byte offsets and UTF-16 positions round-trip, including
    // multi-byte (é: 2 bytes / 1 unit) and supplementary-plane characters
    // (🎉: 4 bytes / 2 units).
    #[test]
    fn utf16_position_mapping() {
        let text = "let é = \"🎉\"\nlet x = 1\n";
        // Offset of `x` on line 1: line 0 is 14 bytes + newline.
        let x_off = text.find("x").unwrap() as u32;
        assert_eq!(offset_to_position(text, x_off), Position::new(1, 4));
        assert_eq!(position_to_offset(text, Position::new(1, 4)), x_off);

        // `é` is 1 UTF-16 unit but 2 bytes.
        let quote_off = text.find('"').unwrap() as u32;
        assert_eq!(offset_to_position(text, quote_off), Position::new(0, 8));
        // The emoji counts as 2 UTF-16 units: the closing quote sits at
        // unit 11 (8 + open quote + 2).
        let close_off = text.rfind('"').unwrap() as u32;
        assert_eq!(offset_to_position(text, close_off), Position::new(0, 11));
        assert_eq!(position_to_offset(text, Position::new(0, 11)), close_off);
    }

    // [generic-canbe-mut] An effect's and a handler's hover show the mark.
    #[test]
    fn effect_and_handler_signatures_show_not_canbe_mut() {
        let (module, _) = salvo_syntax::parse_module(
            "effect Registry<T !canbe Mut> {\n    fn all() -> Set<T>\n}\n\nhandler Mem<T !canbe Mut> for Registry<T> {\n}\n",
        );
        let salvo_syntax::ast::Item::Effect(e) = &module.items[0] else { panic!("expected an effect") };
        assert!(effect_signature(e).starts_with("effect Registry<T !canbe Mut> {"), "{}", effect_signature(e));
        let salvo_syntax::ast::Item::Handler(h) = &module.items[1] else { panic!("expected a handler") };
        assert_eq!(handler_signature(h), "handler Mem<T !canbe Mut> for Registry<T>");
    }

    #[test]
    fn positions_clamp_to_document_bounds() {
        let text = "ab\ncd";
        assert_eq!(position_to_offset(text, Position::new(0, 99)), 2);
        assert_eq!(position_to_offset(text, Position::new(9, 0)), 5);
        assert_eq!(offset_to_position(text, 99), Position::new(1, 2));
    }
}

/// [lsp-effect-fix] The effect a "no handler for effect `E` in scope"
/// diagnostic names.
fn missing_effect(message: &str) -> Option<String> {
    let rest = message.strip_prefix("no handler for effect `")?;
    Some(rest[..rest.find('`')?].to_string())
}

/// [lsp-effect-fix] Where `effect` goes in the top-level fn enclosing
/// `offset`, and the text to insert: `, E` before an existing list's `]`, `E`
/// into an empty `[]`, or ` [E]` after the parameter list.
fn effect_list_edit(text: &str, offset: usize, effect: &str) -> Option<(usize, String)> {
    let before = &text[..offset.min(text.len())];
    let mut start = None;
    let mut at = 0;
    for line in before.split_inclusive('\n') {
        let t = line.strip_prefix("export ").unwrap_or(line);
        let t = t.strip_prefix("iter ").unwrap_or(t);
        if t.starts_with("fn ") {
            start = Some(at);
        }
        at += line.len();
    }
    let start = start?;
    let header_end = start + text[start..].find('{')?;
    let header = &text[start..header_end];
    // The parameter list's closing paren, by depth.
    let open = header.find('(')?;
    let mut depth = 0;
    let mut close = None;
    for (i, c) in header[open..].char_indices() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    close = Some(open + i);
                    break;
                }
            }
            _ => {}
        }
    }
    let close = close?;
    let after = &header[close + 1..];
    let trimmed = after.trim_start();
    if trimmed.starts_with('[') {
        let lb = close + 1 + (after.len() - trimmed.len());
        let rb = lb + header[lb..].find(']')?;
        let inside = header[lb + 1..rb].trim();
        let text = if inside.is_empty() { effect.to_string() } else { format!(", {effect}") };
        return Some((start + rb, text));
    }
    Some((start + close + 1, format!(" [{effect}]")))
}

#[cfg(test)]
mod effect_fix_tests {
    use super::effect_list_edit;

    fn apply(text: &str, needle: &str) -> String {
        let at = text.find(needle).unwrap();
        let (o, t) = effect_list_edit(text, at, "Console").unwrap();
        format!("{}{}{}", &text[..o], t, &text[o..])
    }

    /// [lsp-effect-fix] No list, an empty one, and one with an effect.
    #[test]
    fn the_effect_goes_into_the_enclosing_fns_list() {
        assert_eq!(apply("fn f(x: Int) -> None {\n    println(\"\")\n}\n", "println"), "fn f(x: Int) [Console] -> None {\n    println(\"\")\n}\n");
        assert_eq!(apply("fn f() [] {\n    println(\"\")\n}\n", "println"), "fn f() [Console] {\n    println(\"\")\n}\n");
        assert_eq!(apply("export fn f(g: (Int) -> Int) [Fs] {\n    println(\"\")\n}\n", "println"), "export fn f(g: (Int) -> Int) [Fs, Console] {\n    println(\"\")\n}\n");
    }
}
