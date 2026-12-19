//! Loading a tree, resolving what the checker knows, running the rules.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

use salvo_cli::analysis::Analysis;
use salvo_core::check::Callee;
use salvo_core::decl_id::DeclKind;
use salvo_core::DeclId;
use salvo_syntax::ast::Item;

use crate::edit::{apply, Edit, Kind};
use crate::syntax::{self, DeclInfo, Note, Out, View};
use crate::table::{Row, RowKind, Table};

/// The groups of rules, switched on and off together.
#[derive(Clone, Copy, Debug)]
pub struct Groups {
    /// Imports, `by`, `refn` and `replyto` selectors.
    pub paths: bool,
    /// `name@module`, `name@Type`, `Type@module`.
    pub selectors: bool,
    /// A user's type-named heads, written as `constructor fn`s.
    pub ctors: bool,
    /// The std renames of the table that change a base name (declarations and callers).
    pub renames: bool,
    /// The std namespaces of the table (a dotted head for each declaration).
    pub namespaces: bool,
    /// Functions and refinements leave the bodies of types, and a block beside its type becomes dotted heads.
    pub members: bool,
    /// A module named on its own (an import, a `by` clause, a doc link) ends with `/`.
    pub modules: bool,
}

impl Groups {
    pub fn all() -> Groups {
        Groups { paths: true, selectors: true, ctors: true, renames: true, namespaces: true, members: true, modules: true }
    }

    pub fn parse(list: &str) -> Result<Groups, String> {
        let mut g = Groups { paths: false, selectors: false, ctors: false, renames: false, namespaces: false, members: false, modules: false };
        for word in list.split(',').map(str::trim).filter(|w| !w.is_empty()) {
            match word {
                "paths" => g.paths = true,
                "selectors" => g.selectors = true,
                "ctors" => g.ctors = true,
                "renames" => g.renames = true,
                "namespaces" => g.namespaces = true,
                "members" => g.members = true,
                "modules" => g.modules = true,
                "all" => g = Groups::all(),
                other => return Err(format!("unknown rule group `{other}` (paths, selectors, ctors, renames, namespaces, members, modules, all)")),
            }
        }
        Ok(g)
    }

    pub fn allows(&self, k: Kind) -> bool {
        match k {
            Kind::ImportPath | Kind::By | Kind::RefnSelector | Kind::ReplyTo => self.paths,
            Kind::ModuleSelector | Kind::TypeSelector | Kind::ModuleType => self.selectors,
            Kind::TypeHead => self.ctors,
            Kind::DeclNamespace => self.namespaces,
            Kind::BodyMemberOut | Kind::BodyMemberIn | Kind::BlockMember => self.members,
            Kind::ModuleMark => self.modules,
            Kind::RangeEnd | Kind::DeclRename | Kind::CallRename | Kind::CtorCaller | Kind::DeclDrop | Kind::DeclEdit => self.renames,
        }
    }
}

pub struct Options {
    pub table: Table,
    pub groups: Groups,
    /// Analyze each rewritten test-data program again and report one that checked before and no longer does.
    pub recheck: bool,
}

impl Options {
    pub fn new(table: Table, groups: Groups) -> Options {
        Options { table, groups, recheck: false }
    }
}

/// What became of one file.
pub struct FileResult {
    /// The path relative to the run's directory.
    pub rel: String,
    pub path: PathBuf,
    pub original: String,
    pub rewritten: String,
    pub edits: Vec<Edit>,
    pub notes: Vec<Note>,
    /// Whether the file checks (`None`: a fragment the checker never sees).
    pub checks: Option<bool>,
    /// Why the file was left alone, when it was.
    pub skipped: Option<String>,
    /// The text that failed to parse, for a skipped file.
    pub attempt: Option<String>,
}

impl FileResult {
    pub fn changed(&self) -> bool {
        self.original != self.rewritten
    }
}

fn module_text(m: &salvo_core::source::ModulePath) -> String {
    m.to_string()
}

/// The result of a run over one tree.
pub struct Run {
    pub files: Vec<FileResult>,
    /// Table rows the tool left alone, and why.
    pub rows_left: Vec<String>,
}

/// What an analysis knows, in the shapes the rules read.
pub struct Prepared<'a> {
    pub analysis: &'a Analysis,
    pub opts: &'a Options,
    pub std_tree: bool,
    broken: HashSet<usize>,
    example_failed: HashSet<usize>,
    calls_of: HashMap<usize, HashMap<(u32, u32), DeclInfo>>,
    names_of: HashMap<usize, HashMap<(u32, u32), DeclInfo>>,
    rows_of_file: HashMap<usize, Vec<Row>>,
    renamed_bases: std::collections::BTreeSet<String>,
    by_host: BTreeMap<usize, Vec<usize>>,
    pub rows_left: Vec<String>,
}

impl<'a> Prepared<'a> {
    pub fn new(analysis: &'a Analysis, opts: &'a Options, std_tree: bool) -> Result<Prepared<'a>, String> {
        let program = &analysis.program;
        let checked = analysis.checked.as_ref().ok_or("the analysis produced no checker tables")?;
        let mut rows_left: Vec<String> = Vec::new();

        // Files with an error: they do not check.
        let mut broken: HashSet<usize> = HashSet::new();
        for d in &analysis.diagnostics {
            if d.is_error() && !d.doc_example {
                broken.insert(d.file);
            }
        }
        // A doc example fails when a diagnostic reported at its comment lies inside its fence.
        let mut example_failed: HashSet<usize> = HashSet::new();
        for d in analysis.diagnostics.iter().filter(|d| d.doc_example) {
            for (i, f) in program.files.iter().enumerate() {
                let Some(doc) = &f.doc_example else { continue };
                if doc.host != d.file {
                    continue;
                }
                let host = &program.files[doc.host].content;
                let last = doc.lines.iter().copied().filter(|l| *l != u32::MAX).max().unwrap_or(doc.fence) as usize;
                let end = last + host[last.min(host.len())..].find('\n').unwrap_or(0);
                if d.span.start >= doc.fence && d.span.start as usize <= end {
                    example_failed.insert(i);
                }
            }
        }

        // Table rows to declarations, over every std module the table names (own or embedded).
        let mut row_of: HashMap<DeclId, Row> = HashMap::new();
        let mut rows_of_file: HashMap<usize, Vec<Row>> = HashMap::new();
        let wants_rows = opts.groups.renames || opts.groups.namespaces || opts.groups.ctors;
        for (i, f) in program.files.iter().enumerate() {
            if !wants_rows || !f.is_std || f.is_test || f.doc_example.is_some() || f.dependency.is_some() {
                continue;
            }
            let mut rows: Vec<Row> = opts.table.of_module(&module_text(&f.module)).into_iter().cloned().collect();
            if rows.is_empty() {
                continue;
            }
            let (module, _) = salvo_syntax::parse_module(&f.content);
            // A new base name another declaration of the module already has would meet the old one by reach: leave the row.
            let mut fns = Vec::new();
            syntax::all_fns(&module.items, &mut fns);
            rows.retain(|r| {
                if !matches!(r.kind, RowKind::Fn | RowKind::Effect) || r.dropped() || r.new_base() == r.old {
                    return true;
                }
                let clash = fns.iter().any(|f| f.name.name.rsplit('.').next() == Some(r.new_base()));
                if clash {
                    rows_left.push(format!("{}:{}: `{}` to `{}` left: the module already declares a `{}`", f.name, r.line, r.old, r.new, r.new_base()));
                }
                !clash
            });
            let m = &program.modules[i];
            let mut bound: HashSet<(usize, String)> = HashSet::new();
            for (idx, item) in m.items.iter().enumerate() {
                let mut bind = |fd: &salvo_syntax::ast::FnDecl, id: Option<DeclId>| {
                    let (Some(id), Some(row)) = (id, syntax::find_row(&f.content, &rows, fd)) else { return };
                    bound.insert((row.line, row.old.clone()));
                    row_of.insert(id, row);
                };
                match item {
                    Item::Fn(fd) => bind(fd, checked.decls.item(i, idx)),
                    Item::Effect(e) => e.fns.iter().enumerate().for_each(|(k, fd)| bind(fd, checked.decls.member(i, idx, k + 1))),
                    Item::Handler(h) => h.fns.iter().chain(h.init.iter()).enumerate().for_each(|(k, fd)| bind(fd, checked.decls.member(i, idx, k + 1))),
                    Item::Qualifier(q) => q.fns.iter().enumerate().for_each(|(k, fd)| bind(fd, checked.decls.member(i, idx, k + 1))),
                    Item::Fns(g) => g.fns.iter().enumerate().for_each(|(k, fd)| bind(fd, checked.decls.member(i, idx, k + 1))),
                    _ => {}
                }
            }
            // a comptime function is expanded away, so no declaration of the program is its own: the raw tree binds it
            for fd in fns.iter().filter(|fd| fd.compfn.is_some()) {
                if let Some(row) = syntax::find_row(&f.content, &rows, fd) {
                    bound.insert((row.line, row.old.clone()));
                }
            }
            for r in &rows {
                if matches!(r.kind, RowKind::Fn | RowKind::Effect | RowKind::CtorFn) && !bound.contains(&(r.line, r.old.clone())) {
                    rows_left.push(format!("{}:{}: `{}` to `{}` bound to no declaration: the table is stale against this tree", f.name, r.line, r.old, r.new));
                }
            }
            rows_of_file.insert(i, rows);
        }
        let mut renamed_bases = std::collections::BTreeSet::new();
        for r in row_of.values() {
            if r.changes_callers() && !r.dropped() {
                renamed_bases.insert(r.old.clone());
            }
        }

        let info_of = |d: &DeclId| -> DeclInfo {
            let is_fn = matches!(d.kind(), DeclKind::Fn | DeclKind::EffectMember | DeclKind::HandlerMember | DeclKind::QualifierFn | DeclKind::GroupMember);
            DeclInfo { name: d.name().to_string(), is_fn, module: d.module().to_string(), sig: d.sig().unwrap_or("").to_string(), row: row_of.get(d).cloned() }
        };

        // The call table: each call expression to the function it resolved to.
        let mut calls_of: HashMap<usize, HashMap<(u32, u32), DeclInfo>> = HashMap::new();
        for (k, call) in checked.calls.iter() {
            if !k.span.is_written() || k.span.start >= k.span.end || k.node.0 & 0x8000_0000 != 0 {
                continue;
            }
            let decl = match &call.callee {
                Callee::Fn { decl, .. } => Some(*decl),
                Callee::Member { interface, index, .. } => checked.decls.loc(*interface).and_then(|loc| checked.decls.member(loc.file, loc.item, *index + 1)),
                _ => None,
            };
            if let Some(d) = decl {
                calls_of.entry(k.file()).or_default().insert((k.span.start, k.span.end), info_of(&d));
            }
        }
        // Fn names used as values.
        let mut names_of: HashMap<usize, HashMap<(u32, u32), DeclInfo>> = HashMap::new();
        for (k, d) in checked.fn_refs.iter() {
            if !k.span.is_written() || k.span.start >= k.span.end {
                continue;
            }
            names_of.entry(k.file()).or_default().insert((k.span.start, k.span.end), info_of(d));
        }

        syntax::set_module_info(syntax::ModuleInfo::of(program));

        let mut by_host: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for (i, f) in program.files.iter().enumerate() {
            if let Some(doc) = &f.doc_example {
                by_host.entry(doc.host).or_default().push(i);
            }
        }
        Ok(Prepared { analysis, opts, std_tree, broken, example_failed, calls_of, names_of, rows_of_file, renamed_bases, by_host, rows_left })
    }

    pub fn checks(&self, file: usize) -> bool {
        !self.broken.contains(&file)
    }

    fn view<'v>(&'v self, file: usize, text: &'v str, checks: bool, std_tree: bool, rows: Vec<Row>) -> View<'v> {
        View {
            text,
            checks,
            std_tree,
            calls: if checks { self.calls_of.get(&file).cloned().unwrap_or_default() } else { HashMap::new() },
            decls: if checks { self.names_of.get(&file).cloned().unwrap_or_default() } else { HashMap::new() },
            rows,
            ctors: self.opts.groups.ctors,
            renames: self.opts.groups.renames,
            namespaces: self.opts.groups.namespaces,
            groups: self.opts.groups,
            fragment: false,
            renamed_bases: &self.renamed_bases,
            module: self.analysis.program.files[file].module.0.clone(),
        }
    }

    /// The edits and notes for file `i` and for the doc examples of its comments (in the file's own offsets).
    pub fn out_for(&self, i: usize) -> Result<Out, String> {
        let program = &self.analysis.program;
        let f = &program.files[i];
        let (mut module, diags) = salvo_syntax::parse_module(&f.content);
        if diags.iter().any(|d| d.is_error()) {
            return Err("does not parse".to_string());
        }
        let checks = self.checks(i);
        let mut out = Out::default();
        let rows = if f.is_test { Vec::new() } else { self.rows_of_file.get(&i).cloned().unwrap_or_default() };
        syntax::rewrite(&self.view(i, &f.content, checks, self.std_tree, rows), &mut module, &mut out);
        for &e in self.by_host.get(&i).map(|v| v.as_slice()).unwrap_or(&[]) {
            let ef = &program.files[e];
            let doc = ef.doc_example.as_ref().unwrap();
            let (mut emod, diags) = salvo_syntax::parse_module(&ef.content);
            if diags.iter().any(|d| d.is_error()) {
                continue;
            }
            let echecks = !self.example_failed.contains(&e);
            let mut eout = Out::default();
            let view = self.view(e, &ef.content, echecks, false, Vec::new());
            syntax::rewrite(&view, &mut emod, &mut eout);
            // The members group's edits span lines: all of an example's or none, each mapped by its two ends, with the comment's
            // prefix written on every line it adds.
            let (member_edits, other): (Vec<Edit>, Vec<Edit>) = eout.edits.into_iter().partition(|e| matches!(e.kind, Kind::BodyMemberOut | Kind::BodyMemberIn | Kind::BlockMember));
            let mut placed: Vec<Edit> = Vec::new();
            let mut failed = false;
            for ed in &member_edits {
                let (mut s, mut t) = (doc.host_offset(&ef.content, ed.start as u32) as usize, doc.host_offset(&ef.content, ed.end as u32) as usize);
                if t < s || s == doc.fence as usize || t == doc.fence as usize {
                    failed = true;
                    break;
                }
                // a range of whole lines of the example is whole lines of the comment, prefixes included
                let at_line_start = |off: usize| off == 0 || ef.content.as_bytes().get(off - 1) == Some(&b'\n');
                if ed.kind != Kind::BodyMemberIn && ed.start < ed.end {
                    if at_line_start(ed.start) {
                        s = f.content[..s].rfind('\n').map_or(0, |i| i + 1);
                    }
                    if at_line_start(ed.end) && ed.end < ef.content.len() {
                        t = f.content[..t].rfind('\n').map_or(0, |i| i + 1);
                    }
                }
                let ls = f.content[..s].rfind('\n').map_or(0, |i| i + 1);
                // the comment's prefix on that line: the host text before the example's code starts
                let line = ef.content[..ed.start.min(ef.content.len())].matches('\n').count();
                let base = doc.lines.get(line).copied().filter(|b| *b != u32::MAX).map_or(ls, |b| b as usize);
                let prefix = &f.content[ls..base.max(ls).min(s)];
                let lead = prefix.trim_end_matches(' ');
                let mut text = String::new();
                for (k, line) in ed.text.split('\n').enumerate() {
                    if k > 0 {
                        text.push('\n');
                        text.push_str(if line.trim().is_empty() { lead } else { prefix });
                    }
                    text.push_str(line);
                }
                placed.push(Edit { start: s, end: t, text, ..ed.clone() });
            }
            let other = if failed {
                out.notes.push(Note { kind: "example-edit", offset: doc.fence as usize, msg: "the members of a doc example could not be moved into its comment: move them by hand".to_string() });
                // the other groups' edits the move had taken along are made where they stand
                let mut view = self.view(e, &ef.content, echecks, false, Vec::new());
                view.groups.members = false;
                let (mut again, _) = salvo_syntax::parse_module(&ef.content);
                let mut plain = Out::default();
                syntax::rewrite(&view, &mut again, &mut plain);
                plain.edits
            } else {
                out.edits.extend(placed);
                other
            };
            for ed in other {
                let (s, t) = (doc.host_offset(&ef.content, ed.start as u32) as usize, doc.host_offset(&ef.content, ed.end as u32) as usize);
                let same_text = f.content.get(s..t) == ef.content.get(ed.start..ed.end);
                if t < s || !same_text || s == doc.fence as usize {
                    out.notes.push(Note { kind: "example-edit", offset: s, msg: format!("an edit in a doc example could not be placed in the comment: `{}`", ed.text) });
                } else {
                    out.edits.push(Edit { start: s, end: t, ..ed });
                }
            }
            for n in eout.notes {
                out.notes.push(Note { offset: doc.host_offset(&ef.content, n.offset as u32) as usize, ..n });
            }
        }
        Ok(out)
    }
}

/// Runs the rules over the tree at `dir`.
pub fn run_dir(dir: &Path, opts: &Options) -> Result<Run, String> {
    let dir = dir.canonicalize().map_err(|e| format!("{}: {e}", dir.display()))?;
    let project = salvo_core::Project::find(&dir)?;
    let src = project.as_ref().map(|p| p.src()).unwrap_or_else(|| dir.clone());
    let std_tree = project.as_ref().is_some_and(|p| p.is_std());
    let analysis = salvo_cli::analysis::analyze_sources(&src, project, "", &HashMap::new())?;
    let root = analysis.root.clone();
    let prep = Prepared::new(&analysis, opts, std_tree)?;
    let program = &analysis.program;
    syntax::set_fragment_info(syntax::ModuleInfo::of(program));

    let mut results: Vec<FileResult> = Vec::new();
    for i in 0..program.files.len() {
        let f = &program.files[i];
        if !(f.dependency.is_none() && f.doc_example.is_none() && (!f.is_std || f.is_shadow)) {
            continue;
        }
        let path = root.join(&f.name);
        if !path.starts_with(&dir) {
            continue;
        }
        let rel = path.strip_prefix(&dir).unwrap().display().to_string();
        let mut res = FileResult { rel, path, original: f.content.clone(), rewritten: f.content.clone(), edits: Vec::new(), notes: Vec::new(), checks: Some(prep.checks(i)), skipped: None, attempt: None };
        match prep.out_for(i) {
            Ok(out) => finish(&mut res, out, opts, prep.checks(i)),
            Err(e) => res.skipped = Some(e),
        }
        results.push(res);
    }
    Ok(Run { files: results, rows_left: prep.rows_left.clone() })
}

/// Filters by group, applies, and checks the result still parses.
pub fn finish(res: &mut FileResult, out: Out, opts: &Options, checks: bool) {
    let mut edits: Vec<Edit> = out.edits.into_iter().filter(|e| opts.groups.allows(e.kind)).collect();
    // A dropped declaration takes the edits inside it with it.
    let drops: Vec<(usize, usize)> = edits.iter().filter(|e| e.kind == Kind::DeclDrop).map(|e| (e.start, e.end)).collect();
    edits.retain(|e| e.kind == Kind::DeclDrop || !drops.iter().any(|(s, t)| *s <= e.start && e.end <= *t));
    res.notes = out.notes;
    if !checks && (opts.groups.renames || opts.groups.ctors) {
        scan_unchecked(res, &opts.table);
    }
    match apply(&res.original, &edits) {
        Ok(text) => {
            let (_, diags) = salvo_syntax::parse_module(&text);
            let before = salvo_syntax::parse_module(&res.original).1.iter().filter(|d| d.is_error()).count();
            let after = diags.iter().filter(|d| d.is_error()).count();
            if after > before {
                let first = diags.iter().find(|d| d.is_error()).map(|d| format!("{} at line {}", d.message, crate::edit::line_of(&text, d.span.start as usize))).unwrap_or_default();
                res.skipped = Some(format!("the rewrite would not parse ({} parse errors, {} before): {first}", after, before));
                res.attempt = Some(text);
            } else {
                res.rewritten = text;
                res.edits = edits;
            }
        }
        Err(e) => res.skipped = Some(e),
    }
}

/// An unchecked file gets no call-table renames: list the renamed names it mentions.
fn scan_unchecked(res: &mut FileResult, table: &Table) {
    let names = table.renamed_bases();
    let text = res.original.clone();
    let mut chars = text.char_indices().peekable();
    while let Some((s, c)) = chars.next() {
        if !(c.is_alphabetic() || c == '_') {
            continue;
        }
        let mut end = s + c.len_utf8();
        while let Some(&(i, d)) = chars.peek() {
            if d.is_alphanumeric() || d == '_' {
                end = i + d.len_utf8();
                chars.next();
            } else {
                break;
            }
        }
        let word = &text[s..end];
        let prev = text[..s].chars().next_back();
        let prev_ok = !matches!(prev, Some('/') | Some('@'));
        if names.contains(word) && prev_ok && text[end..].trim_start().starts_with(['(', '<']) && !text[..s].trim_end().ends_with("fn") {
            res.notes.push(Note { kind: "unchecked-name", offset: s, msg: format!("`{word}` may be a call of a renamed std function in a file that does not check") });
        }
    }
}

/// Prints what the call table holds for the name tokens of one line (debugging aid).
pub fn explain(dir: &Path, file: &str, line: usize) -> Result<String, String> {
    let dir = dir.canonicalize().map_err(|e| e.to_string())?;
    let project = salvo_core::Project::find(&dir)?;
    let src = project.as_ref().map(|p| p.src()).unwrap_or_else(|| dir.clone());
    let analysis = salvo_cli::analysis::analyze_sources(&src, project, "", &HashMap::new())?;
    let checked = analysis.checked.as_ref().ok_or("no tables")?;
    let mut out = String::new();
    for (k, d) in checked.fn_refs.iter() {
        let f = &analysis.program.files[k.file()];
        if f.name != file || !k.span.is_written() {
            continue;
        }
        if crate::edit::line_of(&f.content, k.span.start as usize) == line {
            out.push_str(&format!("{}..{} `{}` -> {:?} kind {:?} sig {:?} module {}\n", k.span.start, k.span.end, &f.content[k.span.start as usize..k.span.end as usize], d.to_string(), d.kind(), d.sig(), d.module()));
        }
    }
    Ok(out)
}

const SKIP_DIRS: &[&str] = &["target", ".git", "build", "out", "node_modules", "tmp", "wiki", ".vscode", "rust", "kotlin"];

/// Runs the rules over a path: a project directory, a directory of files, or one file.
pub struct Walker<'o> {
    pub opts: &'o Options,
    /// Also rewrite Salvo inside the strings of `.rs` files.
    pub rust: bool,
    warm: Option<salvo_core::CheckCache>,
    pub run: Run,
    seen: HashSet<PathBuf>,
}

impl<'o> Walker<'o> {
    pub fn new(opts: &'o Options, rust: bool) -> Walker<'o> {
        Walker { opts, rust, warm: None, run: Run { files: Vec::new(), rows_left: Vec::new() }, seen: HashSet::new() }
    }

    /// The modules a fence or a string is read against, when no project of this walk gave them: std's.
    fn fragment_modules(&mut self) {
        if syntax::has_fragment_info() {
            return;
        }
        let scratch = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tmp/naming-migrate-scratch");
        let _ = std::fs::create_dir_all(&scratch);
        let scratch = scratch.canonicalize().unwrap_or(scratch);
        let warm = self.warm.get_or_insert_with(crate::cases::warm_cache);
        let mut overlay: HashMap<PathBuf, String> = HashMap::new();
        overlay.insert(scratch.join("main.sv"), String::new());
        let mut cache = warm.clone();
        // A failed analysis leaves the fragments with no modules at all (and is not retried for every file).
        let info = match salvo_cli::analysis::analyze_for_document_cached(&scratch.join("main.sv"), &scratch, &overlay, &mut cache) {
            Ok(analysis) => syntax::ModuleInfo::of(&analysis.program),
            Err(_) => syntax::ModuleInfo::default(),
        };
        syntax::set_fragment_info(info);
    }

    pub fn path(&mut self, arg: &Path) -> Result<(), String> {
        let arg = arg.canonicalize().map_err(|e| format!("{}: {e}", arg.display()))?;
        syntax::reset_fragment_info();
        let base = if arg.is_dir() { arg.clone() } else { arg.parent().unwrap().to_path_buf() };
        self.visit(&arg, &base)
    }

    fn visit(&mut self, path: &Path, base: &Path) -> Result<(), String> {
        if path.is_dir() {
            if path.join(salvo_core::MANIFEST_FILE).is_file() {
                let mut run = run_dir(path, self.opts)?;
                for f in &mut run.files {
                    f.rel = f.path.strip_prefix(base).unwrap_or(&f.path).display().to_string();
                    self.seen.insert(f.path.clone());
                }
                self.run.files.extend(run.files);
                for r in run.rows_left {
                    if !self.run.rows_left.contains(&r) {
                        self.run.rows_left.push(r);
                    }
                }
                // Markdown beside the sources, and nested projects and other directories, are read too.
                let mut entries: Vec<PathBuf> = std::fs::read_dir(path).map_err(|e| e.to_string())?.filter_map(|e| e.ok()).map(|e| e.path()).collect();
                entries.sort();
                for e in entries {
                    let name = e.file_name().and_then(|n| n.to_str()).unwrap_or("");
                    if e.is_dir() && (SKIP_DIRS.contains(&name) || name.starts_with(".salvo")) {
                        continue;
                    }
                    if e.is_dir() || e.extension().is_some_and(|x| x == "md") {
                        self.visit(&e, base)?;
                    }
                }
                return Ok(());
            }
            let mut entries: Vec<PathBuf> = std::fs::read_dir(path).map_err(|e| e.to_string())?.filter_map(|e| e.ok()).map(|e| e.path()).collect();
            entries.sort();
            for e in entries {
                let name = e.file_name().and_then(|n| n.to_str()).unwrap_or("");
                if e.is_dir() && (SKIP_DIRS.contains(&name) || name.starts_with(".salvo")) {
                    continue;
                }
                self.visit(&e, base)?;
            }
            return Ok(());
        }
        if self.seen.contains(path) {
            return Ok(());
        }
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(_) => return Ok(()),
        };
        let rel = path.strip_prefix(base).unwrap_or(path).display().to_string();
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        let mut res = FileResult { rel, path: path.to_path_buf(), original: text.clone(), rewritten: text.clone(), edits: Vec::new(), notes: Vec::new(), checks: None, skipped: None, attempt: None };
        match ext {
            "sv" => {
                if self.warm.is_none() {
                    self.warm = Some(crate::cases::warm_cache());
                }
                res = if crate::cases::is_data_file(&text) {
                    crate::cases::run_data_file(path, &res.rel, &text, self.opts, self.warm.as_ref().unwrap())
                } else {
                    let single = format!("//--- {}\n{text}", path.file_name().and_then(|n| n.to_str()).unwrap_or("main"));
                    let mut r = crate::cases::run_data_file(path, &res.rel, &single, self.opts, self.warm.as_ref().unwrap());
                    // offsets were taken in the wrapped text: map back
                    let shift = single.len() - text.len();
                    r.original = text.clone();
                    r.edits = r.edits.into_iter().map(|e| Edit { start: e.start - shift, end: e.end - shift, ..e }).collect();
                    r.notes = r.notes.into_iter().map(|n| Note { offset: n.offset.saturating_sub(shift), ..n }).collect();
                    r.rewritten = apply(&text, &r.edits).unwrap_or_else(|_| text.clone());
                    r
                };
            }
            "md" => {
                self.fragment_modules();
                let found = crate::snippet::markdown(&text, self.opts.groups);
                let out = Out { edits: found.edits, notes: found.notes };
                finish_text(&mut res, out, self.opts);
                for at in found.unparsed {
                    res.notes.push(Note { kind: "fence-unparsed", offset: at, msg: "a Salvo fence that does not parse was left as it is".to_string() });
                }
            }
            "rs" if self.rust => {
                self.fragment_modules();
                let found = crate::snippet::rust_source(&text, self.opts.groups);
                let out = Out { edits: found.edits, notes: found.notes };
                finish_text(&mut res, out, self.opts);
                for at in found.unparsed {
                    res.notes.push(Note { kind: "string-unparsed", offset: at, msg: "a string that looks like Salvo and does not parse was left as it is".to_string() });
                }
            }
            _ => return Ok(()),
        }
        self.run.files.push(res);
        Ok(())
    }
}

/// [`finish`] for a file that is not Salvo (a Rust source): applied without the re-parse.
pub fn finish_text(res: &mut FileResult, out: Out, opts: &Options) {
    let edits: Vec<Edit> = out.edits.into_iter().filter(|e| opts.groups.allows(e.kind)).collect();
    res.notes = out.notes;
    match apply(&res.original, &edits) {
        Ok(text) => {
            res.rewritten = text;
            res.edits = edits;
        }
        Err(e) => res.skipped = Some(e),
    }
}
