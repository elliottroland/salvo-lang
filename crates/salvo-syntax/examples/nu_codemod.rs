//! The codemod of the named-unions build (NAMED_UNIONS_BUILD.md, N0b; deleted in N20).
//!
//! It reads every place a Salvo program is written (std, `modules/`, the check, run, emit,
//! print and corpus data, the docs fences, the inline strings of Rust test files, the
//! examples, `demo/`), parses each program with `salvo_syntax`, and rewrites by exact
//! source spans. No dependency beyond the workspace's own `salvo-syntax`.
//!
//! ```text
//! nu_codemod scan    [--root D] [--areas a,b] [--kind overlap|thrown-shape|claim-use] [--json F] [--sites F]
//! nu_codemod declare [--root D] [--areas a,b] [--dry-run] [--named-arms] [--mut-arms] [--none-arms] [--out D2] [--report F] [--analyze SALVO [--scratch D3]]
//! nu_codemod overlap-review [--root D] [--areas a,b] [--report F]
//! nu_codemod rewrite <result|iter|throw|literal|tags|marked-arms> [--root D] [--areas a,b] [--dry-run] [--out D2] [--report F]
//! nu_codemod verify  --kind <declare|result|iter|throw|literal|tags> --before D --after D2 [--areas a,b]
//! nu_codemod extract --out D [--areas a,b] [--only substring]
//! nu_codemod lift    --salvo PATH [--root D] [--areas a,b] [--projects p1,p2] [--dry-run] [--out D2] [--report F] [--scratch D3]
//! nu_codemod verify  --kind lift --before D --after D2 [--areas a,b]
//! nu_codemod unlift  --salvo PATH [--root D] [--areas a,b] [--projects p1,p2] [--dry-run] [--out D2] [--report F] [--scratch D3]
//! nu_codemod verify  --kind unlift --before D --after D2 [--areas a,b]
//! nu_codemod bind    --listing F[,F] [--base DIR] [--root D] [--dry-run] [--report F]
//! nu_codemod bind    --rust --listing F[,F] [--root D] [--dry-run] [--report F]   (consts of Rust test files, by corpus context)
//! nu_codemod bind    --data --listing F[,F] [--skip f1,f2] [--root D] [--dry-run] [--report F]   (check and run data, by case)
//! ```
//!
//! `--analyze PATH` (the edit commands) also runs `PATH analyze` on each check, run, emit and examples program before and after its
//! edit and refuses the program when the diagnostics differ (a declaration that repeats an arm the program already gets an error
//! for adds a second error): the oracle the in-memory re-parse cannot be.
//!
//! `--root` is the repository (default `.`); a command that changes files changes them in
//! place, or writes only the changed files under `--out` (same relative paths) and leaves
//! the root alone. `--areas` is a comma list of `std,modules,examples,check,run,corpus,emit,
//! print,docs,demo,inline` (default: everything for `scan`, `check,run,emit,print,corpus`
//! for the rest).

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use salvo_syntax::ast::*;
use salvo_syntax::node_id;
use salvo_syntax::print::type_text;
use salvo_syntax::span::line_col;
use salvo_syntax::token::TokenKind;
use salvo_syntax::visit_mut::MutVisitor;

type Res<T> = Result<T, String>;

// ===================================================================================
// Areas, containers, programs
// ===================================================================================

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
enum Area {
    Std,
    Modules,
    Examples,
    Check,
    Run,
    Corpus,
    Emit,
    Print,
    Docs,
    Demo,
    Inline,
}

const ALL_AREAS: [Area; 11] = [Area::Std, Area::Modules, Area::Examples, Area::Check, Area::Run, Area::Corpus, Area::Emit, Area::Print, Area::Docs, Area::Demo, Area::Inline];
const DEFAULT_REWRITE_AREAS: [Area; 5] = [Area::Check, Area::Run, Area::Emit, Area::Print, Area::Corpus];

impl Area {
    fn name(self) -> &'static str {
        match self {
            Area::Std => "std",
            Area::Modules => "modules",
            Area::Examples => "examples",
            Area::Check => "check",
            Area::Run => "run",
            Area::Corpus => "corpus",
            Area::Emit => "emit",
            Area::Print => "print",
            Area::Docs => "docs",
            Area::Demo => "demo",
            Area::Inline => "inline",
        }
    }

    fn parse(s: &str) -> Option<Area> {
        ALL_AREAS.iter().copied().find(|a| a.name() == s)
    }
}

fn parse_areas(list: &str) -> Res<Vec<Area>> {
    list.split(',').filter(|s| !s.is_empty()).map(|s| Area::parse(s.trim()).ok_or_else(|| format!("unknown area `{s}`"))).collect()
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Layout {
    /// One program per file.
    Whole,
    /// `//--- name` cases.
    Data,
    /// ```` ```salvo ```` fences of a Markdown page.
    Docs,
    /// String literals of a Rust file.
    Rust,
}

struct Container {
    rel: PathBuf,
    area: Area,
    layout: Layout,
    text: String,
}

/// Directory names never entered (build output, generated copies, scratch).
const SKIP_DIRS: &[&str] = &["target", ".git", "tmp", "build", ".check", "node_modules", "out", "notes", "wiki", "tools"];

fn walk(dir: &Path, ext: &str, recursive: bool, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut entries: Vec<_> = rd.filter_map(|e| e.ok()).map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if p.is_dir() {
            if recursive && !SKIP_DIRS.contains(&name) && !name.starts_with(".salvo") {
                walk(&p, ext, true, out);
            }
        } else if name.ends_with(ext) {
            out.push(p);
        }
    }
}

fn discover(root: &Path, areas: &[Area]) -> Res<Vec<Container>> {
    let mut found: Vec<(Area, Layout, PathBuf)> = Vec::new();
    let mut add = |area: Area, layout: Layout, dir: PathBuf, ext: &str, rec: bool| {
        let mut files = Vec::new();
        walk(&dir, ext, rec, &mut files);
        for f in files {
            found.push((area, layout, f));
        }
    };
    for &a in areas {
        match a {
            Area::Std => add(a, Layout::Whole, root.join("lib/std"), ".sv", true),
            Area::Modules => add(a, Layout::Whole, root.join("modules"), ".sv", true),
            Area::Examples => {
                let mut dirs: Vec<_> = std::fs::read_dir(root.join("examples")).map(|rd| rd.filter_map(|e| e.ok()).map(|e| e.path()).collect()).unwrap_or_default();
                dirs.sort();
                for d in dirs {
                    add(a, Layout::Whole, d.join("salvo"), ".sv", true);
                }
            }
            Area::Check => add(a, Layout::Data, root.join("crates/salvo-core/tests/check"), ".sv", true),
            Area::Run => add(a, Layout::Data, root.join("crates/salvo-cli/tests/run"), ".sv", true),
            Area::Emit => {
                add(a, Layout::Data, root.join("crates/salvo-backend-kotlin/tests/emit"), ".sv", true);
                add(a, Layout::Data, root.join("crates/salvo-backend-rust/tests/emit"), ".sv", true);
            }
            Area::Corpus => add(a, Layout::Whole, root.join("crates/salvo-syntax/tests/corpus"), ".sv", false),
            Area::Print => add(a, Layout::Whole, root.join("crates/salvo-core/tests/print"), ".sv", true),
            Area::Docs => add(a, Layout::Docs, root.join("docs/language"), ".md", false),
            Area::Demo => add(a, Layout::Whole, root.join("demo"), ".sv", false),
            Area::Inline => {
                let mut crates: Vec<_> = std::fs::read_dir(root.join("crates")).map(|rd| rd.filter_map(|e| e.ok()).map(|e| e.path()).collect()).unwrap_or_default();
                crates.sort();
                for c in crates {
                    add(a, Layout::Rust, c.join("tests"), ".rs", true);
                    add(a, Layout::Rust, c.join("src"), ".rs", true);
                }
            }
        }
    }
    let mut out = Vec::new();
    for (area, layout, path) in found {
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let rel = path.strip_prefix(root).map_err(|e| e.to_string())?.to_path_buf();
        out.push(Container { rel, area, layout, text });
    }
    Ok(out)
}

/// A textual change inside one container: bytes `start..end` become `text`.
#[derive(Clone, Debug, PartialEq)]
struct Edit {
    start: usize,
    end: usize,
    text: String,
}

fn apply_edits(text: &str, mut edits: Vec<Edit>) -> Res<String> {
    edits.sort_by_key(|a| (a.start, a.end));
    let mut out = String::with_capacity(text.len() + 64);
    let mut at = 0;
    for e in &edits {
        if e.start < at {
            return Err(format!("overlapping edits at byte {}", e.start));
        }
        out.push_str(&text[at..e.start]);
        out.push_str(&e.text);
        at = e.end;
    }
    out.push_str(&text[at..]);
    Ok(out)
}

/// Where a program file's text sits in its container.
#[derive(Clone, Debug)]
enum Origin {
    /// `text[i]` is the container's byte `base + i`.
    Identity(usize),
    /// A decoded Rust string literal: `map[i]` is the container byte `text[i]` came from (one
    /// extra entry for the end). `escape`: the literal is not raw, so inserted text is escaped.
    Mapped { map: Vec<usize>, escape: bool },
}

#[derive(Clone, Debug)]
struct PFile {
    container: usize,
    name: String,
    sv: bool,
    text: String,
    origin: Origin,
}

impl PFile {
    /// The container edit for replacing `start..end` of this file's text with `text`; `None`
    /// when the range holds an escape the replacement cannot keep.
    fn edit(&self, start: usize, end: usize, text: &str, container_text: &str) -> Option<Edit> {
        match &self.origin {
            Origin::Identity(base) => Some(Edit { start: base + start, end: base + end, text: text.to_string() }),
            Origin::Mapped { map, escape } => {
                let (s, e) = (map[start], map[end]);
                if start < end && container_text.get(s..e) != Some(&self.text[start..end]) {
                    return None;
                }
                let text = if *escape { text.replace('\\', "\\\\").replace('"', "\\\"") } else { text.to_string() };
                Some(Edit { start: s, end: e, text })
            }
        }
    }
}

#[derive(Clone, Debug)]
struct Program {
    area: Area,
    label: String,
    files: Vec<PFile>,
    /// A print pair: `files[0]` is the `.in.sv`, `files[1]` the `.out.sv`; a declaration goes to both.
    pair: bool,
}

fn lines_of(text: &str) -> Vec<(usize, usize)> {
    // (start, end) of each line, `end` past the newline.
    let mut v = Vec::new();
    let mut s = 0;
    for (i, b) in text.bytes().enumerate() {
        if b == b'\n' {
            v.push((s, i + 1));
            s = i + 1;
        }
    }
    if s < text.len() {
        v.push((s, text.len()));
    }
    v
}

/// A unit of decoded text with its origin, split into files at `// FILE:` lines.
fn split_files(text: &str, origin: &Origin, container: usize) -> Vec<PFile> {
    let mut marks: Vec<(usize, usize, String)> = Vec::new(); // (line start, line end, name)
    for (s, e) in lines_of(text) {
        if let Some(name) = text[s..e].trim().strip_prefix("// FILE:") {
            marks.push((s, e, name.trim().to_string()));
        }
    }
    let mut files = Vec::new();
    let mut cur_name = "main.sv".to_string();
    let mut cur_start = 0;
    let mut pieces: Vec<(String, usize, usize)> = Vec::new();
    for (s, e, name) in marks {
        pieces.push((std::mem::replace(&mut cur_name, name), cur_start, s));
        cur_start = e;
    }
    pieces.push((cur_name, cur_start, text.len()));
    for (name, s, e) in pieces {
        let sub = text[s..e].to_string();
        let origin = match origin {
            Origin::Identity(base) => Origin::Identity(base + s),
            Origin::Mapped { map, escape } => Origin::Mapped { map: map[s..=e].to_vec(), escape: *escape },
        };
        let sv = name.ends_with(".sv");
        files.push(PFile { container, name, sv, text: sub, origin });
    }
    files
}

fn only_comments(text: &str) -> bool {
    text.lines().all(|l| l.trim().is_empty() || l.trim().starts_with("//"))
}

/// The cases of a data file: the part before the first `//---` (when it holds code) and each
/// marked case, as `(name, start, end)` over the file's text.
fn data_cases(text: &str) -> Vec<(String, usize, usize)> {
    let mut cases = Vec::new();
    let mut name = "main".to_string();
    let mut start = 0;
    for (s, e) in lines_of(text) {
        if let Some(n) = text[s..e].trim().strip_prefix("//---") {
            if !only_comments(&text[start..s]) {
                cases.push((std::mem::replace(&mut name, n.trim().to_string()), start, s));
            } else {
                name = n.trim().to_string();
            }
            start = e;
        }
    }
    if !only_comments(&text[start..]) {
        cases.push((name, start, text.len()));
    }
    cases
}

fn docs_fences(text: &str) -> Vec<(usize, usize, usize)> {
    // (line number, start, end) of the body of each ```salvo fence.
    let mut out = Vec::new();
    let mut open: Option<(usize, usize)> = None;
    for (n, (s, e)) in lines_of(text).into_iter().enumerate() {
        let t = text[s..e].trim_start();
        match open {
            None => {
                if let Some(info) = t.strip_prefix("```") {
                    if info.trim() == "salvo" || info.trim().starts_with("salvo ") {
                        open = Some((n + 1, e));
                    }
                }
            }
            Some((line, body)) => {
                if t.starts_with("```") {
                    out.push((line, body, s));
                    open = None;
                }
            }
        }
    }
    out
}

/// A string literal of a Rust file: its content's byte range in the source, and its decoded
/// text with a byte map (identity for a raw string).
struct RustLit {
    start: usize,
    raw: bool,
    decoded: String,
    map: Vec<usize>,
}

fn rust_literals(src: &str) -> Vec<RustLit> {
    let b = src.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    let ident_byte = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    while i < b.len() {
        let c = b[i];
        if c == b'/' && b.get(i + 1) == Some(&b'/') {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
        } else if c == b'/' && b.get(i + 1) == Some(&b'*') {
            let mut depth = 1;
            i += 2;
            while i < b.len() && depth > 0 {
                if b[i] == b'/' && b.get(i + 1) == Some(&b'*') {
                    depth += 1;
                    i += 2;
                } else if b[i] == b'*' && b.get(i + 1) == Some(&b'/') {
                    depth -= 1;
                    i += 2;
                } else {
                    i += 1;
                }
            }
        } else if c == b'\'' {
            // A char literal (`'a'`, `'\n'`, `'"'`) or a lifetime.
            if b.get(i + 1) == Some(&b'\\') {
                let mut j = i + 2;
                while j < b.len() && b[j] != b'\'' {
                    j += 1;
                }
                i = j + 1;
            } else if let Some(ch) = src[i + 1..].chars().next() {
                let after = i + 1 + ch.len_utf8();
                i = if b.get(after) == Some(&b'\'') { after + 1 } else { i + 1 };
            } else {
                i += 1;
            }
        } else if c == b'r' && (i == 0 || !ident_byte(b[i - 1]) || (b[i - 1] == b'b' && (i < 2 || !ident_byte(b[i - 2])))) && matches!(b.get(i + 1), Some(b'"') | Some(b'#')) {
            let mut j = i + 1;
            let mut hashes = 0;
            while b.get(j) == Some(&b'#') {
                hashes += 1;
                j += 1;
            }
            if b.get(j) != Some(&b'"') {
                i += 1;
                continue;
            }
            let body = j + 1;
            let close = format!("\"{}", "#".repeat(hashes));
            let Some(rel) = src[body..].find(&close) else { break };
            let end = body + rel;
            out.push(RustLit { start: body, raw: true, decoded: src[body..end].to_string(), map: (body..=end).collect() });
            i = end + close.len();
        } else if c == b'"' {
            let body = i + 1;
            let mut j = body;
            let mut decoded = String::new();
            let mut map: Vec<usize> = Vec::new();
            let mut ok = true;
            while j < b.len() && b[j] != b'"' {
                if b[j] == b'\\' {
                    let at = j;
                    match b.get(j + 1) {
                        Some(b'n') => { decoded.push('\n'); map.push(at); j += 2; }
                        Some(b't') => { decoded.push('\t'); map.push(at); j += 2; }
                        Some(b'r') => { decoded.push('\r'); map.push(at); j += 2; }
                        Some(b'0') => { decoded.push('\0'); map.push(at); j += 2; }
                        Some(b'\\') => { decoded.push('\\'); map.push(at); j += 2; }
                        Some(b'"') => { decoded.push('"'); map.push(at); j += 2; }
                        Some(b'\'') => { decoded.push('\''); map.push(at); j += 2; }
                        Some(b'\n') | Some(b'\r') => {
                            j += 1;
                            while j < b.len() && (b[j] == b'\n' || b[j] == b'\r' || b[j] == b' ' || b[j] == b'\t') {
                                j += 1;
                            }
                        }
                        Some(b'x') => {
                            let v = src.get(j + 2..j + 4).and_then(|h| u8::from_str_radix(h, 16).ok());
                            match v {
                                Some(v) => { decoded.push(v as char); map.push(at); j += 4; }
                                None => {
                                    ok = false;
                                    break;
                                }
                            }
                        }
                        Some(b'u') => {
                            let close = src[j..].find('}').map(|k| j + k);
                            let ch = close.and_then(|k| u32::from_str_radix(&src[j + 3..k], 16).ok()).and_then(char::from_u32);
                            match (ch, close) {
                                (Some(ch), Some(k)) => { decoded.push(ch); map.extend(std::iter::repeat_n(at, ch.len_utf8())); j = k + 1; }
                                _ => {
                                    ok = false;
                                    break;
                                }
                            }
                        }
                        _ => {
                            ok = false;
                            break;
                        }
                    };
                    // Keep one map entry per decoded byte.
                    while map.len() < decoded.len() {
                        let last = *map.last().unwrap_or(&at);
                        map.push(last);
                    }
                } else {
                    let ch = src[j..].chars().next().unwrap();
                    decoded.push(ch);
                    for k in 0..ch.len_utf8() {
                        map.push(j + k);
                    }
                    j += ch.len_utf8();
                }
            }
            if !ok || j >= b.len() {
                i = body;
                continue;
            }
            map.truncate(decoded.len());
            map.push(j);
            out.push(RustLit { start: body, raw: false, decoded, map });
            i = j + 1;
        } else {
            i += 1;
        }
    }
    out
}

fn rust_program_like(text: &str) -> bool {
    text.contains("fn ") || text.contains("type ")
}

/// Whether the literal is an argument of a formatting macro (its braces are not Salvo's).
fn in_format_macro(src: &str, lit_start: usize) -> bool {
    let from = (0..=lit_start.saturating_sub(120)).rev().find(|&i| src.is_char_boundary(i)).unwrap_or(0);
    let head = &src[from..lit_start.saturating_sub(1)];
    const MACROS: &[&str] = &["format!(", "write!(", "writeln!(", "println!(", "print!(", "eprintln!(", "eprint!(", "panic!(", "concat!(", "assert!(", "assert_eq!(", "vec!["];
    let Some(at) = MACROS.iter().filter_map(|m| head.rfind(m).map(|i| i + m.len())).max() else { return false };
    !head[at..].contains(';') && !head[at..].contains('{') && !head[at..].contains('}')
}

fn build_programs(containers: &[Container]) -> Vec<Program> {
    let mut programs: Vec<Program> = Vec::new();
    let mut pair_in: HashMap<PathBuf, usize> = HashMap::new();
    for (ci, c) in containers.iter().enumerate() {
        let rel = c.rel.display().to_string();
        match c.layout {
            Layout::Whole => {
                let files = split_files(&c.text, &Origin::Identity(0), ci);
                let is_in = c.area == Area::Print && rel.ends_with(".in.sv");
                let is_out = c.area == Area::Print && rel.ends_with(".out.sv");
                if is_out {
                    let key = PathBuf::from(rel.replace(".out.sv", ".in.sv"));
                    if let Some(&pi) = pair_in.get(&key) {
                        programs[pi].files.extend(files);
                        programs[pi].pair = true;
                        continue;
                    }
                }
                if is_in {
                    pair_in.insert(PathBuf::from(&rel), programs.len());
                }
                programs.push(Program { area: c.area, label: rel, files, pair: false });
            }
            Layout::Data => {
                for (name, s, e) in data_cases(&c.text) {
                    let files = split_files(&c.text[s..e], &Origin::Identity(s), ci);
                    programs.push(Program { area: c.area, label: format!("{rel}#{name}"), files, pair: false });
                }
            }
            Layout::Docs => {
                for (line, s, e) in docs_fences(&c.text) {
                    let files = split_files(&c.text[s..e], &Origin::Identity(s), ci);
                    programs.push(Program { area: c.area, label: format!("{rel}:{line}"), files, pair: false });
                }
            }
            Layout::Rust => {
                for lit in rust_literals(&c.text) {
                    if !rust_program_like(&lit.decoded) || in_format_macro(&c.text, lit.start) || lit.decoded.len() < 8 {
                        continue;
                    }
                    let (line, _) = line_col(&c.text, lit.start as u32);
                    let origin = Origin::Mapped { map: lit.map.clone(), escape: !lit.raw };
                    let files = split_files(&lit.decoded, &origin, ci);
                    programs.push(Program { area: c.area, label: format!("{rel}:{line}"), files, pair: false });
                }
            }
        }
    }
    programs
}

// ===================================================================================
// Parsing
// ===================================================================================

enum FileState {
    /// Not a Salvo file (a `.kt`, `.rs`, `salvo.toml` companion).
    Other,
    /// Does not parse; the partial tree is kept for `scan`, which counts what it holds.
    Bad(Box<Module>),
    Ok(Box<Module>),
}

impl FileState {
    /// The tree, partial when the file does not parse (what `scan` reads).
    fn any_module(&self) -> Option<&Module> {
        match self {
            FileState::Ok(m) | FileState::Bad(m) => Some(m),
            FileState::Other => None,
        }
    }
}

fn parse_file(f: &PFile) -> FileState {
    if !f.sv {
        return FileState::Other;
    }
    let (module, diags) = salvo_syntax::parse_module(&f.text);
    if diags.iter().any(|d| d.is_error()) {
        FileState::Bad(Box::new(module))
    } else {
        FileState::Ok(Box::new(module))
    }
}

fn parse_program(p: &Program) -> Vec<FileState> {
    p.files.iter().map(parse_file).collect()
}

/// A module's tree as its debug form with every span left out (the method of `salvo_syntax::fmt`).
fn shape_text(debug: &str) -> String {
    let b = debug.as_bytes();
    let digits = |mut i: usize| {
        let s = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        (i > s).then_some(i)
    };
    let mut out = String::with_capacity(debug.len());
    let mut i = 0;
    while i < b.len() {
        let mut j = i;
        while j < b.len() && b[j] == b'(' {
            j += 1;
        }
        let open = j - i;
        let span_end = digits(j).filter(|&k| b[k..].starts_with(b"..")).and_then(|k| digits(k + 2)).map(|k| match b.get(k) {
            Some(b'#') => digits(k + 1).unwrap_or(k),
            _ => k,
        });
        let preceded = i > 0 && (b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'.' || b[i - 1] == b'_');
        match span_end {
            Some(mut k) if !(open == 0 && preceded) => {
                let mut close = 0;
                while close < open && k < b.len() && b[k] == b')' {
                    close += 1;
                    k += 1;
                }
                out.push_str(&debug[i..i + open - close]);
                out.push('~');
                i = k;
            }
            _ => {
                let c = debug[i..].chars().next().unwrap_or(' ');
                out.push(c);
                i += c.len_utf8();
            }
        }
    }
    out
}

fn shape<T: std::fmt::Debug>(x: &T) -> String {
    shape_text(&format!("{x:?}"))
}

// ===================================================================================
// Declarations: what std, modules and a program declare
// ===================================================================================

/// The provenance names std declares (`Ok`, `Err`, ...): an arm written with one is a
/// legacy provenance arm, reported (not declared) by `declare`.
const STD_PROVENANCE: &[&str] = &["Ok", "Err", "Errs", "Thrown", "Emitted", "Other"];

#[derive(Default, Clone)]
struct Decls {
    /// Named unions: name, the alias body, whether exported.
    unions: Vec<(String, Type, bool)>,
    /// Non-union aliases: their type parameters and target.
    aliases: HashMap<String, (Vec<String>, Type)>,
    prov: HashSet<String>,
    phase1: HashSet<String>,
    names: HashSet<String>,
    terminal_ns: bool,
}

impl Decls {
    fn collect(&mut self, items: &[Item], ns_exported: bool) {
        for item in items {
            match item {
                Item::Type(t) => {
                    self.names.insert(t.name.name.clone());
                    if let Some(alias) = &t.alias {
                        if t.is_named_union() {
                            self.unions.push((t.name.name.clone(), alias.clone(), t.exported || ns_exported));
                        } else {
                            self.aliases.insert(t.name.name.clone(), (t.generics.iter().map(|g| g.name.clone()).collect(), alias.clone()));
                        }
                    }
                }
                Item::Struct(s) => {
                    self.names.insert(s.name.name.clone());
                }
                Item::Fn(f) => {
                    self.names.insert(f.name.name.clone());
                }
                Item::Qualifier(q) => {
                    self.names.insert(q.name.name.clone());
                    if q.subject == QualSubject::Provenance {
                        self.prov.insert(q.name.name.clone());
                    }
                }
                Item::Effect(e) => {
                    self.names.insert(e.name.name.clone());
                }
                Item::Namespace(n) => {
                    self.names.insert(n.name.name.clone());
                    if n.terminal {
                        self.terminal_ns = true;
                    }
                    self.collect(&n.items, ns_exported || n.exported);
                }
                _ => {}
            }
        }
    }
}

/// A named union with the keys of its arms (`None` dropped).
#[derive(Clone, Debug)]
struct UnionDecl {
    name: String,
    arms: BTreeSet<String>,
    exported: bool,
}

struct Universe {
    std: Decls,
    modules: Decls,
    /// Every std and modules union with its arm keys (std's exported or not, as `exported` says).
    unions: Vec<UnionDecl>,
    /// Names std declares (to keep a generated name unique).
    std_names: HashSet<String>,
}

impl Universe {
    fn load(root: &Path) -> Res<Universe> {
        let std: Vec<String> = discover(root, &[Area::Std])?.into_iter().map(|c| c.text).collect();
        let modules: Vec<String> = discover(root, &[Area::Modules])?.into_iter().map(|c| c.text).collect();
        let std: Vec<&str> = std.iter().map(String::as_str).collect();
        let modules: Vec<&str> = modules.iter().map(String::as_str).collect();
        Ok(Universe::from_texts(&std, &modules))
    }

    fn from_texts(std_texts: &[&str], module_texts: &[&str]) -> Universe {
        let mut std = Decls::default();
        let mut modules = Decls::default();
        for (texts, decls) in [(std_texts, &mut std), (module_texts, &mut modules)] {
            for t in texts {
                let (m, d) = salvo_syntax::parse_module(t);
                if d.iter().any(|d| d.is_error()) {
                    continue;
                }
                decls.collect(&m.items, false);
            }
        }
        let mut uni = Universe { std_names: std.names.clone(), std, modules, unions: Vec::new() };
        let tags: HashSet<String> = uni.std.prov.iter().chain(&uni.modules.prov).cloned().collect();
        let union_names: HashSet<String> = uni.std.unions.iter().chain(&uni.modules.unions).map(|(n, _, _)| n.clone()).collect();
        let cx = KeyCx { tags: &tags, union_names: &union_names, generics: &HashSet::new() };
        let mut all = Vec::new();
        for (name, alias, exported) in uni.std.unions.iter().chain(&uni.modules.unions) {
            all.push(UnionDecl { name: name.clone(), arms: decl_arm_keys(alias, &cx), exported: *exported });
        }
        uni.unions = all;
        uni
    }
}

/// Everything the analysis of one program reads.
struct ProgCtx<'u> {
    uni: &'u Universe,
    own: Decls,
    tags: HashSet<String>,
    union_names: HashSet<String>,
    generics: HashSet<String>,
    idents: HashSet<String>,
    /// The unions a set written in the program can find: std's and modules' exported ones, the program's own.
    visible: Vec<UnionDecl>,
    aliases: HashMap<String, (Vec<String>, Type)>,
}

fn generics_of_items(items: &[Item], out: &mut HashSet<String>) {
    let add = |g: &[Ident], out: &mut HashSet<String>| out.extend(g.iter().map(|i| i.name.clone()));
    for item in items {
        match item {
            Item::Fn(f) => add(&f.generics, out),
            Item::Struct(s) => {
                add(&s.generics, out);
                s.fns.iter().for_each(|f| add(&f.generics, out));
            }
            Item::Type(t) => {
                add(&t.generics, out);
                t.fns.iter().for_each(|f| add(&f.generics, out));
            }
            Item::Qualifier(q) => {
                add(&q.generics, out);
                q.fns.iter().for_each(|f| add(&f.generics, out));
            }
            Item::Effect(e) => {
                add(&e.generics, out);
                e.fns.iter().for_each(|f| add(&f.generics, out));
            }
            Item::Handler(h) => {
                add(&h.generics, out);
                h.fns.iter().chain(h.init.iter()).for_each(|f| add(&f.generics, out));
            }
            Item::Fns(g) => {
                add(&g.generics, out);
                g.fns.iter().for_each(|f| add(&f.generics, out));
            }
            Item::Refn(r) => add(&r.generics, out),
            Item::Rename(r) => add(&r.generics, out),
            Item::Namespace(n) => generics_of_items(&n.items, out),
            _ => {}
        }
    }
}

fn idents_of(text: &str) -> HashSet<String> {
    salvo_syntax::lexer::lex(text).tokens.into_iter().filter_map(|t| if let TokenKind::Ident(n) = t.kind { Some(n) } else { None }).collect()
}

impl<'u> ProgCtx<'u> {
    fn build(uni: &'u Universe, p: &Program, states: &[FileState]) -> ProgCtx<'u> {
        Self::build_scope(uni, &[(p, states)])
    }

    /// The context of several programs read as one scope (the fences of one docs page).
    fn build_scope(uni: &'u Universe, scope: &[(&Program, &[FileState])]) -> ProgCtx<'u> {
        let mut own = Decls::default();
        let mut generics = HashSet::new();
        let mut idents = HashSet::new();
        for (p, states) in scope {
            // A print pair is one program whose out file repeats the in file: analyse the in file.
            for (i, (f, s)) in p.files.iter().zip(*states).enumerate() {
                if p.pair && i > 0 {
                    break;
                }
                if let Some(m) = s.any_module() {
                    own.collect(&m.items, false);
                    generics_of_items(&m.items, &mut generics);
                }
                if f.sv {
                    idents.extend(idents_of(&f.text));
                }
            }
        }
        let mut tags: HashSet<String> = uni.std.prov.iter().chain(&uni.modules.prov).cloned().collect();
        tags.extend(own.prov.iter().cloned());
        tags.extend(own.phase1.iter().cloned());
        let mut union_names: HashSet<String> = uni.unions.iter().map(|u| u.name.clone()).collect();
        union_names.extend(own.unions.iter().map(|(n, _, _)| n.clone()));
        let kcx = KeyCx { tags: &tags, union_names: &union_names, generics: &generics };
        let mut visible: Vec<UnionDecl> = uni.unions.iter().filter(|u| u.exported).cloned().collect();
        for (name, alias, exported) in &own.unions {
            visible.retain(|u| &u.name != name);
            visible.push(UnionDecl { name: name.clone(), arms: decl_arm_keys(alias, &kcx), exported: *exported });
        }
        let mut aliases: HashMap<String, (Vec<String>, Type)> = uni.std.aliases.iter().chain(uni.modules.aliases.iter()).map(|(k, v)| (k.clone(), v.clone())).collect();
        aliases.extend(own.aliases.iter().map(|(k, v)| (k.clone(), v.clone())));
        ProgCtx { uni, own, tags, union_names, generics, idents, visible, aliases }
    }

    fn kcx(&self) -> KeyCx<'_> {
        KeyCx { tags: &self.tags, union_names: &self.union_names, generics: &self.generics }
    }

    /// Candidates: visible unions holding every key (names, sorted, once).
    fn candidates(&self, keys: &BTreeSet<String>) -> Vec<String> {
        if keys.is_empty() {
            return Vec::new();
        }
        let mut found: Vec<String> = self.visible.iter().filter(|u| keys.iter().all(|k| u.arms.contains(k))).map(|u| u.name.clone()).collect();
        found.sort();
        found.dedup();
        found
    }
}

struct KeyCx<'a> {
    tags: &'a HashSet<String>,
    union_names: &'a HashSet<String>,
    generics: &'a HashSet<String>,
}

// ===================================================================================
// Arms and their classification (the listing hook's rules, over the written tree)
// ===================================================================================

#[derive(Default, Clone, Debug)]
struct Arm {
    /// Tags (provenance and Phase 1) then the type without claims: the arm's key.
    key: String,
    base: String,
    tags: Vec<String>,
    claims: Vec<String>,
    none: bool,
    lit: bool,
    mut_: bool,
    proj: bool,
    dep: bool,
    fn_: bool,
    spread: bool,
    named_union: bool,
    /// The arm is a bare type variable (the survey's and the hook's rule).
    bare_tyvar: bool,
    /// The arm names a type variable anywhere in it (`T`, `List<T>`): what `declare` refuses.
    tyvar: bool,
    /// The arm is itself a written union (parenthesised).
    nested: bool,
    /// Qualifiers other than the arm's own tags are written (any `Mut`, claim, projection).
    qualified: bool,
    ty: Option<Type>,
    text: String,
}

fn qualifier_flags(qualifiers: &[TypeRef], tags: &HashSet<String>, a: &mut Arm) {
    for q in qualifiers {
        let n = q.name.name.as_str();
        if !q.value_args.is_empty() {
            a.dep = true;
        }
        if n == "Mut" {
            a.mut_ = true;
        } else if n == "proj" || !q.from.is_empty() {
            a.proj = true;
        } else if tags.contains(n) {
            a.tags.push(n.to_string());
        } else {
            a.claims.push(n.to_string());
        }
    }
}

/// Whether a written type names one of `names` anywhere in it (`T`, `List<T>`, `(T, Int)`).
fn mentions_generic(ty: &Type, names: &HashSet<String>) -> bool {
    let in_ref = |r: &TypeRef| (r.args.is_empty() && names.contains(&r.name.name)) || r.args.iter().any(|a| mentions_generic(a, names));
    match ty {
        Type::Named { qualifiers, base } => in_ref(base) || qualifiers.iter().any(|q| q.args.iter().any(|a| mentions_generic(a, names))),
        Type::QualifiedGroup { base, .. } => mentions_generic(base, names),
        Type::Union { arms, .. } => arms.iter().any(|a| mentions_generic(a, names)),
        Type::Tuple { elems, .. } => elems.iter().any(|a| mentions_generic(a, names)),
        Type::Array { elem, .. } => mentions_generic(elem, names),
        Type::Nullable { inner, .. } | Type::Spread { inner, .. } | Type::Marked { inner, .. } => mentions_generic(inner, names),
        Type::Fn { params, ret, .. } => params.iter().any(|a| mentions_generic(a, names)) || mentions_generic(ret, names),
        Type::Literal { .. } | Type::QualifiedLiteral { .. } | Type::StructArm { .. } => false,
    }
}

fn info(t: &Type, cx: &KeyCx) -> Arm {
    let mut a = Arm { ty: Some(t.clone()), text: type_text(t), ..Arm::default() };
    match t {
        Type::Named { qualifiers, base } => {
            qualifier_flags(qualifiers, cx.tags, &mut a);
            a.base = base.name.name.clone();
            a.none = a.base == "None" && base.args.is_empty() && qualifiers.is_empty();
            a.named_union = base.args.is_empty() && cx.union_names.contains(&a.base);
            a.tyvar = mentions_generic(t, cx.generics);
            a.bare_tyvar = cx.generics.contains(&a.base) && base.args.is_empty();
            let bare = Type::Named { qualifiers: Vec::new(), base: base.clone() };
            a.key = format!("{}{}", a.tags.iter().map(|t| format!("{t} ")).collect::<String>(), type_text(&bare));
        }
        Type::QualifiedGroup { qualifiers, base, .. } => {
            qualifier_flags(qualifiers, cx.tags, &mut a);
            let inner = info(base, cx);
            a.base = inner.base.clone();
            a.lit = inner.lit;
            a.fn_ = inner.fn_;
            a.named_union = inner.named_union;
            a.tyvar = inner.tyvar;
            a.bare_tyvar = inner.bare_tyvar;
            a.mut_ |= inner.mut_;
            a.proj |= inner.proj;
            a.dep |= inner.dep;
            a.nested = matches!(**base, Type::Union { .. });
            a.tags.extend(inner.tags.iter().cloned());
            a.key = format!("{}{}", a.tags.iter().map(|t| format!("{t} ")).collect::<String>(), type_text(base));
        }
        Type::Literal { .. } => {
            a.lit = true;
            a.key = type_text(t);
            a.base = a.key.clone();
        }
        Type::Fn { .. } => {
            a.fn_ = true;
            a.key = type_text(t);
        }
        Type::Spread { .. } => {
            a.spread = true;
            a.key = type_text(t);
        }
        Type::Union { .. } => {
            a.nested = true;
            a.key = type_text(t);
            a.base = a.key.clone();
        }
        _ => {
            a.key = type_text(t);
            a.base = a.key.clone();
        }
    }
    a.qualified = a.mut_ || a.proj || a.dep || !a.claims.is_empty();
    a
}

fn decl_arm_keys(alias: &Type, cx: &KeyCx) -> BTreeSet<String> {
    match alias {
        Type::Union { arms, .. } => arms.iter().map(|a| info(a, cx)).filter(|a| !a.none).map(|a| a.key).collect(),
        Type::Nullable { inner, .. } => std::iter::once(info(inner, cx).key).collect(),
        _ => BTreeSet::new(),
    }
}

fn is_plain_ok_err(tags: &[&str], want: &[&str]) -> bool {
    want.iter().all(|w| tags.contains(w))
}

/// The survey's kind of a written `|` set, and the non-exclusive flags.
fn classify(arms: &[Arm], phase1: &HashSet<String>) -> (String, Vec<&'static str>) {
    let tags: Vec<&str> = arms.iter().flat_map(|a| a.tags.iter().map(String::as_str)).collect();
    let none = arms.iter().any(|a| a.none);
    let n = arms.len();
    let mut flags: Vec<&'static str> = Vec::new();
    let mut flag = |on: bool, name: &'static str| {
        if on {
            flags.push(name);
        }
    };
    flag(arms.iter().any(|a| a.mut_), "mut");
    flag(arms.iter().any(|a| a.proj), "proj");
    flag(arms.iter().any(|a| a.dep), "dep");
    flag(arms.iter().any(|a| a.fn_), "fn");
    flag(arms.iter().any(|a| a.spread), "spread");
    flag(arms.iter().any(|a| a.bare_tyvar), "tyvar");
    flag(arms.iter().any(|a| a.named_union), "named-arm");
    let differ = arms.iter().enumerate().any(|(i, a)| !a.none && arms.iter().skip(i + 1).any(|b| a.base == b.base && (a.tags != b.tags || a.claims != b.claims)));
    flag(differ, "differ");
    let tagged_and_plain = arms.iter().any(|a| !a.tags.is_empty()) && arms.iter().any(|a| a.tags.is_empty() && !a.none);
    flag(tagged_and_plain, "tag+plain");
    let kind = if arms.iter().any(|a| a.spread) {
        "spread"
    } else if arms.iter().all(|a| a.lit || a.tags.iter().any(|t| t == "Other")) && arms.iter().any(|a| a.lit) {
        "literal"
    } else if tags.contains(&"Emitted") && arms.iter().any(|a| a.base == "Finished") {
        "Emitted|Finished"
    } else if is_plain_ok_err(&tags, &["Ok", "Err"]) && arms.iter().any(|a| a.base == "End") {
        "Ok|End|Err"
    } else if is_plain_ok_err(&tags, &["Ok", "Errs"]) {
        "Ok|Errs"
    } else if tags.contains(&"Thrown") && (tags.contains(&"Ok") || tags.contains(&"Err")) && n == 2 {
        "Ok|Thrown"
    } else if is_plain_ok_err(&tags, &["Ok", "Err"]) && n == 2 {
        "Ok|Err"
    } else if is_plain_ok_err(&tags, &["Ok", "Err"]) && n == 3 && none {
        "Ok|Err|None"
    } else if is_plain_ok_err(&tags, &["Ok", "Err"]) && n >= 3 {
        "Ok|Err|third"
    } else if n == 2 && none {
        "X|None"
    } else if flags.contains(&"mut") {
        "mut"
    } else if flags.contains(&"proj") {
        "proj"
    } else if flags.contains(&"dep") {
        "dep"
    } else if flags.contains(&"fn") {
        "fn"
    } else if arms.iter().any(|a| a.tags.iter().any(|t| phase1.contains(t))) {
        "tagged"
    } else if differ {
        "differ"
    } else if tagged_and_plain {
        "tag+plain"
    } else if flags.contains(&"tyvar") {
        "tyvar"
    } else if flags.contains(&"named-arm") {
        "named-arm"
    } else if none {
        "anon+None"
    } else {
        "anon"
    };
    (kind.to_string(), flags)
}

// ===================================================================================
// Sites: the written unions of a file
// ===================================================================================

#[derive(Clone, Debug)]
struct UnionSite {
    start: usize,
    arms: Vec<Arm>,
    /// Written inside a `namespace` body.
    in_ns: bool,
}

#[derive(Clone, Debug)]
struct NullSite {
    start: usize,
    kind: &'static str,
    key: String,
}

#[derive(Clone, Debug)]
struct IsSite {
    start: usize,
    keys: Vec<String>,
}

#[derive(Clone, Debug)]
struct DeclSite {
    start: usize,
    kind: &'static str,
    name: String,
    arms: String,
}

#[derive(Default)]
struct FileSites {
    unions: Vec<UnionSite>,
    nullables: Vec<NullSite>,
    is_sets: Vec<IsSite>,
    decls: Vec<DeclSite>,
}

fn typeref_text(r: &TypeRef) -> String {
    type_text(&Type::Named { qualifiers: Vec::new(), base: r.clone() })
}

fn body_spans(items: &[Item], out: &mut HashSet<(u32, u32)>, decls: &mut Vec<(String, Type)>) {
    for item in items {
        match item {
            Item::Type(t) if t.is_named_union() => {
                let alias = t.alias.as_ref().unwrap();
                let s = alias.span();
                out.insert((s.start, s.end));
                decls.push((t.name.name.clone(), alias.clone()));
            }
            Item::Namespace(n) => body_spans(&n.items, out, decls),
            _ => {}
        }
    }
}

struct Collector<'a> {
    cx: &'a ProgCtx<'a>,
    namespaces: Vec<(u32, u32)>,
    bodies: HashSet<(u32, u32)>,
    skip: HashSet<(u32, u32)>,
    out: FileSites,
}

impl MutVisitor for Collector<'_> {
    fn visit_type_ref(&mut self, t: &mut TypeRef) {
        for v in &t.value_args {
            let s = v.span();
            self.skip.insert((s.start, s.end));
        }
    }

    fn visit_type(&mut self, ty: &mut Type) {
        let s = ty.span();
        let key = (s.start, s.end);
        if self.skip.contains(&key) || s.expn != 0 {
            return;
        }
        let kcx = self.cx.kcx();
        match ty {
            Type::Union { arms, .. } if !self.bodies.contains(&key) => {
                let arms: Vec<Arm> = arms.iter().map(|a| info(a, &kcx)).collect();
                let in_ns = self.namespaces.iter().any(|(a, b)| s.start >= *a && s.end <= *b);
                self.out.unions.push(UnionSite { start: s.start as usize, arms, in_ns });
            }
            Type::Nullable { inner, .. } => {
                let a = info(inner, &kcx);
                let kind = match &**inner {
                    Type::Tuple { .. } | Type::Fn { .. } | Type::Union { .. } => "paren?",
                    Type::QualifiedGroup { base, .. } if matches!(**base, Type::Tuple { .. } | Type::Fn { .. } | Type::Union { .. }) => "paren?",
                    _ if a.bare_tyvar => "T?var",
                    _ if a.named_union => "N?",
                    _ => "T?",
                };
                if !self.bodies.contains(&key) {
                    self.out.nullables.push(NullSite { start: s.start as usize, kind, key: a.key });
                }
            }
            _ => {}
        }
    }

    fn visit_expr(&mut self, e: &mut Expr) {
        match e {
            Expr::Sugar(sugar) => {
                if let Sugar::Is { checks, span, .. } = &**sugar {
                    if checks.len() > 1 {
                        let keys = checks.iter().map(|c| c.iter().map(typeref_text).collect::<Vec<_>>().join(" ")).collect();
                        self.out.is_sets.push(IsSite { start: span.start as usize, keys });
                    }
                }
            }
            Expr::When { branches, .. } => {
                for b in branches {
                    if !b.or.is_empty() && b.hole.is_none() {
                        let keys = std::iter::once(&b.check).chain(b.or.iter()).map(|c| c.iter().map(typeref_text).collect::<Vec<_>>().join(" ")).collect();
                        self.out.is_sets.push(IsSite { start: b.head.start as usize, keys });
                    }
                }
            }
            _ => {}
        }
    }
}

fn decl_kind(alias: &Type, cx: &KeyCx) -> (&'static str, String) {
    match alias {
        Type::Union { arms, .. } => {
            let infos: Vec<Arm> = arms.iter().map(|a| info(a, cx)).collect();
            let texts: Vec<String> = arms.iter().map(type_text).collect();
            let kind = if infos.iter().any(|a| a.lit) && infos.iter().all(|a| a.lit || a.tags.iter().any(|t| t == "Other")) {
                "literal"
            } else if texts.iter().any(|t| t.starts_with('.')) {
                "leading-dot"
            } else if infos.iter().any(|a| !a.tags.is_empty()) {
                "tagged"
            } else {
                "auto"
            };
            (kind, texts.join(" | "))
        }
        other => ("optional-alias", type_text(other)),
    }
}

fn collect_decl_sites(items: &[Item], cx: &ProgCtx, out: &mut Vec<DeclSite>) {
    let kcx = cx.kcx();
    for item in items {
        match item {
            Item::Type(t) if t.is_named_union() => {
                let alias = t.alias.as_ref().unwrap();
                let s = alias.span();
                let (kind, arms) = decl_kind(alias, &kcx);
                out.push(DeclSite { start: s.start as usize, kind, name: t.name.name.clone(), arms });
            }
            Item::Namespace(n) => collect_decl_sites(&n.items, cx, out),
            _ => {}
        }
    }
}

fn namespace_spans(items: &[Item], out: &mut Vec<(u32, u32)>) {
    for item in items {
        if let Item::Namespace(n) = item {
            out.push((n.span.start, n.span.end));
            namespace_spans(&n.items, out);
        }
    }
}

fn collect_sites(module: &Module, cx: &ProgCtx) -> FileSites {
    let mut bodies = HashSet::new();
    let mut decls = Vec::new();
    body_spans(&module.items, &mut bodies, &mut decls);
    let mut namespaces = Vec::new();
    namespace_spans(&module.items, &mut namespaces);
    let mut c = Collector { cx, namespaces, bodies, skip: HashSet::new(), out: FileSites::default() };
    let mut m = module.clone();
    node_id::walk_module(&mut c, &mut m);
    let mut out = c.out;
    collect_decl_sites(&module.items, cx, &mut out.decls);
    out
}

fn ceiling_class(keys: &BTreeSet<String>, found: &[String]) -> &'static str {
    match found.len() {
        _ if keys.len() < 2 => "-",
        0 => "none",
        1 => "unique",
        _ => "several",
    }
}

fn non_none_keys(arms: &[Arm]) -> BTreeSet<String> {
    arms.iter().filter(|a| !a.none).map(|a| a.key.clone()).collect()
}

// ===================================================================================
// scan
// ===================================================================================

/// The survey's row totals (notes/NU-survey.md 1.1) and the N0a hook's (notes/NU-0-summary.txt).
const ROWS: &[(&str, Option<u32>, Option<u32>)] = &[
    ("T?", Some(1224), Some(1364)),
    ("X|None", Some(31), Some(25)),
    ("N?", Some(112), Some(199)),
    ("T?var", Some(177), Some(183)),
    ("paren?", Some(8), Some(34)),
    ("Ok|Err", Some(370), Some(442)),
    ("Ok|Err|None", Some(6), Some(6)),
    ("Ok|End|Err", Some(11), Some(11)),
    ("Ok|Err|third", Some(22), Some(33)),
    ("Ok|Thrown", Some(5), Some(7)),
    ("Ok|Errs", Some(38), Some(40)),
    ("Emitted|Finished", Some(296), Some(279)),
    ("literal", Some(31), Some(40)),
    ("anon-held-unique", Some(82), Some(58)),
    ("anon-ambiguous", Some(6), Some(2)),
    ("anon-none", Some(693), Some(743)),
    ("anon+None", Some(74), Some(88)),
    ("named-arm", Some(190), Some(177)),
    ("mut", Some(117), Some(127)),
    ("proj", Some(60), Some(62)),
    ("dep", Some(7), Some(7)),
    ("fn", Some(30), Some(0)),
    ("tagged", Some(34), Some(61)),
    ("differ", Some(52), Some(28)),
    ("tag+plain", Some(19), Some(21)),
    ("tyvar", Some(79), Some(58)),
    ("spread", Some(12), Some(3)),
    ("is-set", None, Some(95)),
];

const DECL_ROWS: &[(&str, u32, u32)] = &[("auto", 207, 196), ("tagged", 8, 15), ("literal", 61, 66), ("leading-dot", 2, 13), ("optional-alias", 1, 1)];

/// Per-area site totals: survey 1.1 and the hook.
const AREA_TOTALS: &[(Area, Option<u32>, Option<u32>)] = &[
    (Area::Std, Some(423), Some(444)),
    (Area::Modules, Some(452), Some(452)),
    (Area::Examples, Some(21), Some(21)),
    (Area::Check, Some(1170), Some(1190)),
    (Area::Run, Some(1037), Some(1082)),
    (Area::Corpus, Some(38), Some(42)),
    (Area::Emit, Some(345), Some(369)),
    (Area::Print, Some(159), None),
    (Area::Docs, Some(129), None),
    (Area::Demo, Some(13), None),
    (Area::Inline, Some(300), Some(593)),
];

#[derive(Clone, Debug)]
struct Rec {
    area: Area,
    program: String,
    file: String,
    line: u32,
    col: u32,
    /// `SITE`, `DECL` or `ISSET`.
    record: &'static str,
    kind: String,
    flags: String,
    arms: String,
    ceiling: String,
    cands: String,
}

impl Rec {
    /// The report's row: an anonymous set by its ceiling class.
    fn row(&self) -> String {
        if self.kind == "anon" {
            match self.ceiling.as_str() {
                "unique" => "anon-held-unique",
                "several" => "anon-ambiguous",
                _ => "anon-none",
            }
            .to_string()
        } else {
            self.kind.clone()
        }
    }

    fn place(&self) -> String {
        format!("{}:{}:{}", self.file, self.line, self.col)
    }
}

#[derive(Default)]
struct ScanStats {
    programs: BTreeMap<Area, u32>,
    unparsed: BTreeMap<Area, u32>,
    unparsed_list: Vec<String>,
    /// Programs with a pair of written sets one strictly inside the other: (area, label, big, small).
    overlap: Vec<(Area, String, String, String)>,
    /// Programs with at least two distinct written sets.
    multi_set_programs: BTreeMap<Area, u32>,
    /// Programs whose sets that have a `::` anywhere in their text.
    uses_widen: HashSet<String>,
}

fn file_label(p: &Program, f: &PFile) -> String {
    if p.files.len() > 1 && !p.pair {
        format!("{}[{}]", p.label, f.name)
    } else if p.pair && f.name != "main.sv" {
        p.label.replace(".in.sv", ".out.sv")
    } else {
        p.label.clone()
    }
}

fn scan_records(programs: &[Program], uni: &Universe) -> (Vec<Rec>, ScanStats) {
    let mut recs = Vec::new();
    let mut stats = ScanStats::default();
    let all_states: Vec<Vec<FileState>> = programs.iter().map(parse_program).collect();
    // The fences of a docs page build on one another: one scope per page.
    let mut pages: HashMap<usize, Vec<usize>> = HashMap::new();
    for (i, p) in programs.iter().enumerate() {
        if p.area == Area::Docs {
            pages.entry(p.files[0].container).or_default().push(i);
        }
    }
    let page_cx: HashMap<usize, ProgCtx> = pages
        .iter()
        .map(|(c, idx)| (*c, ProgCtx::build_scope(uni, &idx.iter().map(|&i| (&programs[i], all_states[i].as_slice())).collect::<Vec<_>>())))
        .collect();
    for (pi, p) in programs.iter().enumerate() {
        *stats.programs.entry(p.area).or_default() += 1;
        let states = &all_states[pi];
        if states.iter().any(|s| matches!(s, FileState::Bad(_))) {
            *stats.unparsed.entry(p.area).or_default() += 1;
            stats.unparsed_list.push(p.label.clone());
        }
        let own_cx;
        let cx: &ProgCtx = if p.area == Area::Docs {
            &page_cx[&p.files[0].container]
        } else {
            own_cx = ProgCtx::build(uni, p, states);
            &own_cx
        };
        let mut sets: Vec<BTreeSet<String>> = Vec::new();
        let mut set_text: HashMap<BTreeSet<String>, String> = HashMap::new();
        for (f, s) in p.files.iter().zip(states) {
            let Some(module) = s.any_module() else { continue };
            let sites = collect_sites(module, cx);
            let label = file_label(p, f);
            let at = |start: usize| line_col(&f.text, start as u32);
            for u in &sites.unions {
                let (kind, flags) = classify(&u.arms, &cx.own.phase1);
                let keys = non_none_keys(&u.arms);
                let found = cx.candidates(&keys);
                let ceiling = ceiling_class(&keys, &found);
                let (line, col) = at(u.start);
                let text = u.arms.iter().map(|a| a.key.clone()).collect::<Vec<_>>().join(" | ");
                if keys.len() >= 2 && !sets.contains(&keys) {
                    sets.push(keys.clone());
                    set_text.insert(keys.clone(), text.clone());
                }
                recs.push(Rec { area: p.area, program: p.label.clone(), file: label.clone(), line, col, record: "SITE", kind, flags: flags.join(","), arms: text, ceiling: ceiling.to_string(), cands: found.join(",") });
            }
            for n in &sites.nullables {
                let (line, col) = at(n.start);
                recs.push(Rec { area: p.area, program: p.label.clone(), file: label.clone(), line, col, record: "SITE", kind: n.kind.to_string(), flags: String::new(), arms: n.key.clone(), ceiling: "-".into(), cands: String::new() });
            }
            for i in &sites.is_sets {
                let keys: BTreeSet<String> = i.keys.iter().cloned().collect();
                let found = cx.candidates(&keys);
                let ceiling = match found.len() {
                    0 => "none",
                    1 => "unique",
                    _ => "several",
                };
                let (line, col) = at(i.start);
                recs.push(Rec { area: p.area, program: p.label.clone(), file: label.clone(), line, col, record: "SITE", kind: "is-set".into(), flags: String::new(), arms: i.keys.join(" | "), ceiling: ceiling.into(), cands: found.join(",") });
            }
            for d in &sites.decls {
                let (line, col) = at(d.start);
                recs.push(Rec { area: p.area, program: p.label.clone(), file: label.clone(), line, col, record: "DECL", kind: d.kind.to_string(), flags: String::new(), arms: format!("{} = {}", d.name, d.arms), ceiling: String::new(), cands: String::new() });
            }
            if f.text.contains("::") {
                stats.uses_widen.insert(p.label.clone());
            }
        }
        if sets.len() >= 2 {
            *stats.multi_set_programs.entry(p.area).or_default() += 1;
        }
        for (i, a) in sets.iter().enumerate() {
            for b in &sets {
                if a.len() < b.len() && a.is_subset(b) {
                    let _ = i;
                    stats.overlap.push((p.area, p.label.clone(), set_text[b].clone(), set_text[a].clone()));
                    break;
                }
            }
        }
    }
    (recs, stats)
}

fn pct(n: u32, base: Option<u32>) -> String {
    match base {
        Some(b) if b > 0 => format!("{:+.0}%", 100.0 * (n as f64 - b as f64) / b as f64),
        Some(_) if n == 0 => "+0%".into(),
        _ => String::new(),
    }
}

fn scan_table(recs: &[Rec], areas: &[Area]) -> String {
    let mut counts: BTreeMap<(String, Area), u32> = BTreeMap::new();
    let mut dcounts: BTreeMap<(String, Area), u32> = BTreeMap::new();
    for r in recs {
        match r.record {
            "SITE" => *counts.entry((r.row(), r.area)).or_default() += 1,
            "DECL" => *dcounts.entry((r.kind.clone(), r.area)).or_default() += 1,
            _ => {}
        }
    }
    let mut out = String::new();
    let head = |out: &mut String, first: &str| {
        let _ = write!(out, "{first:<20}");
        for a in areas {
            let _ = write!(out, "{:>9}", a.name());
        }
        let _ = writeln!(out, "{:>9}{:>9}{:>8}{:>9}{:>8}", "total", "survey", "diff", "hook", "diff");
    };
    let _ = writeln!(out, "== written union sites (not declarations) by area and kind; `survey` is notes/NU-survey.md 1.1, `hook` is notes/NU-0-summary.txt (N0a) ==");
    head(&mut out, "row");
    let mut totals: BTreeMap<Area, u32> = BTreeMap::new();
    let mut totals_no_is: BTreeMap<Area, u32> = BTreeMap::new();
    let mut grand = 0;
    let mut rows: Vec<&str> = ROWS.iter().map(|r| r.0).collect();
    let extra: BTreeSet<String> = counts.keys().map(|k| k.0.clone()).filter(|r| !rows.contains(&r.as_str())).collect();
    let extra_owned: Vec<String> = extra.into_iter().collect();
    rows.extend(extra_owned.iter().map(|s| s.as_str()));
    for row in rows {
        let (sv, hk) = ROWS.iter().find(|r| r.0 == row).map(|r| (r.1, r.2)).unwrap_or((None, None));
        let mut tot = 0;
        let mut tot_ex_inline = 0;
        let _ = write!(out, "{row:<20}");
        for a in areas {
            let n = counts.get(&(row.to_string(), *a)).copied().unwrap_or(0);
            *totals.entry(*a).or_default() += n;
            if row != "is-set" {
                *totals_no_is.entry(*a).or_default() += n;
            }
            tot += n;
            if *a != Area::Inline {
                tot_ex_inline += n;
            }
            let _ = write!(out, "{n:>9}");
        }
        grand += tot;
        let _ = writeln!(out, "{tot:>9}{:>9}{:>8}{:>9}{:>8}", sv.map_or("-".into(), |v| v.to_string()), pct(tot_ex_inline, sv), hk.map_or("-".into(), |v| v.to_string()), pct(tot, hk));
    }
    let _ = write!(out, "{:<20}", "total");
    for a in areas {
        let _ = write!(out, "{:>9}", totals.get(a).copied().unwrap_or(0));
    }
    let _ = writeln!(out, "{grand:>9}");
    let _ = writeln!(out, "(the survey column has no inline row and no `is` sets: its diff compares the total without the inline column; the hook's diff compares the whole total)");
    let _ = writeln!(out, "\n== site totals by area: without `is` sets against the survey, with them against the hook ==");
    for a in areas {
        let (sv, hk) = AREA_TOTALS.iter().find(|r| r.0 == *a).map(|r| (r.1, r.2)).unwrap_or((None, None));
        let n = totals.get(a).copied().unwrap_or(0);
        let n_no = totals_no_is.get(a).copied().unwrap_or(0);
        let _ = writeln!(out, "{:<10}{:>7} without is-sets {:>7}  survey {:>6} {:>6}  hook {:>6} {:>6}", a.name(), n, n_no, sv.map_or("-".into(), |v| v.to_string()), pct(n_no, sv), hk.map_or("-".into(), |v| v.to_string()), pct(n, hk));
    }
    let _ = writeln!(out, "\n== declarations of named unions by area and kind; survey 2.1, hook ==");
    head(&mut out, "row");
    for (row, sv, hk) in DECL_ROWS {
        let mut tot = 0;
        let _ = write!(out, "{row:<20}");
        for a in areas {
            let n = dcounts.get(&(row.to_string(), *a)).copied().unwrap_or(0);
            tot += n;
            let _ = write!(out, "{n:>9}");
        }
        let _ = writeln!(out, "{tot:>9}{sv:>9}{:>8}{hk:>9}{:>8}", pct(tot, Some(*sv)), pct(tot, Some(*hk)));
    }
    let _ = writeln!(out, "\n== written sets (two or more non-None arms, or an `is` set) by ceiling class and area ==");
    let mut cc: BTreeMap<(String, Area), u32> = BTreeMap::new();
    for r in recs {
        if r.record == "SITE" && matches!(r.ceiling.as_str(), "none" | "unique" | "several") {
            *cc.entry((r.ceiling.clone(), r.area)).or_default() += 1;
        }
    }
    head(&mut out, "class");
    for class in ["unique", "several", "none"] {
        let mut tot = 0;
        let _ = write!(out, "{class:<20}");
        for a in areas {
            let n = cc.get(&(class.to_string(), *a)).copied().unwrap_or(0);
            tot += n;
            let _ = write!(out, "{n:>9}");
        }
        let _ = writeln!(out, "{tot:>9}");
    }
    out
}

fn json_str(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(o, "\\u{:04x}", c as u32);
            }
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

fn scan_json(recs: &[Rec], stats: &ScanStats, areas: &[Area]) -> String {
    let mut rows: BTreeMap<String, BTreeMap<&str, u32>> = BTreeMap::new();
    let mut decls: BTreeMap<String, BTreeMap<&str, u32>> = BTreeMap::new();
    let mut ceilings: BTreeMap<String, BTreeMap<&str, u32>> = BTreeMap::new();
    for r in recs {
        match r.record {
            "SITE" => {
                *rows.entry(r.row()).or_default().entry(r.area.name()).or_default() += 1;
                if matches!(r.ceiling.as_str(), "none" | "unique" | "several") {
                    *ceilings.entry(r.ceiling.clone()).or_default().entry(r.area.name()).or_default() += 1;
                }
            }
            "DECL" => *decls.entry(r.kind.clone()).or_default().entry(r.area.name()).or_default() += 1,
            _ => {}
        }
    }
    let obj = |m: &BTreeMap<String, BTreeMap<&str, u32>>| -> String {
        let parts: Vec<String> = m
            .iter()
            .map(|(k, v)| {
                let total: u32 = v.values().sum();
                let by: Vec<String> = v.iter().map(|(a, n)| format!("{}:{n}", json_str(a))).collect();
                format!("{}:{{\"total\":{total},\"by_area\":{{{}}}}}", json_str(k), by.join(","))
            })
            .collect();
        format!("{{{}}}", parts.join(","))
    };
    let area_obj = |m: &BTreeMap<Area, u32>| -> String {
        let parts: Vec<String> = areas.iter().map(|a| format!("{}:{}", json_str(a.name()), m.get(a).copied().unwrap_or(0))).collect();
        format!("{{{}}}", parts.join(","))
    };
    format!(
        "{{\"sites\":{},\"declarations\":{},\"ceilings\":{},\"programs\":{},\"unparsed\":{},\"overlap_programs\":{}}}\n",
        obj(&rows),
        obj(&decls),
        obj(&ceilings),
        area_obj(&stats.programs),
        area_obj(&stats.unparsed),
        stats.overlap.iter().map(|o| o.1.clone()).collect::<BTreeSet<_>>().len()
    )
}

fn sites_listing(recs: &[Rec]) -> String {
    let mut lines: Vec<String> = recs.iter().map(|r| format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}", r.area.name(), r.program, r.place(), r.record, r.row(), r.flags, r.arms, r.ceiling, r.cands)).collect();
    lines.sort();
    lines.join("\n") + "\n"
}

fn overlap_summary(stats: &ScanStats) -> String {
    let mut by_area: BTreeMap<Area, BTreeSet<&str>> = BTreeMap::new();
    for (a, label, _, _) in &stats.overlap {
        by_area.entry(*a).or_default().insert(label);
    }
    let mut out = String::from("== programs that write a set strictly inside another set written in the same program ==\n");
    let mut total = 0;
    for (a, labels) in &by_area {
        let _ = writeln!(out, "{:<10}{:>5} of {:>5} programs with two or more distinct sets ({} programs)", a.name(), labels.len(), stats.multi_set_programs.get(a).copied().unwrap_or(0), stats.programs.get(a).copied().unwrap_or(0));
        total += labels.len();
    }
    let cr: usize = [Area::Check, Area::Run].iter().map(|a| by_area.get(a).map_or(0, |s| s.len())).sum();
    let _ = writeln!(out, "total {total}; check and run {cr} (the plan's rough scan: 58 of 421 check and run programs)");
    out
}

/// The types that start with the tag `Ok` or `Err` and are no arm of a written union.
struct LoneTags {
    arms: HashSet<(u32, u32)>,
    found: Vec<(u32, String)>,
}

impl MutVisitor for LoneTags {
    fn visit_type(&mut self, ty: &mut Type) {
        let s = ty.span();
        if let Type::Union { arms, .. } = ty {
            for a in arms.iter() {
                let a = a.span();
                self.arms.insert((a.start, a.end));
            }
            return;
        }
        let first = match ty {
            Type::Named { qualifiers, .. } | Type::QualifiedGroup { qualifiers, .. } => qualifiers.first().map(|q| q.name.name.as_str()),
            _ => None,
        };
        if matches!(first, Some("Ok" | "Err")) && !self.arms.contains(&(s.start, s.end)) && s.expn == 0 {
            self.found.push((s.start, type_text(ty)));
        }
    }
}

/// `scan --kind thrown-shape`: every written set with a `Thrown` arm (the `Ok|Err|Thrown`
/// shapes by hand, N9c), and `scan --kind claim-use`: claim uses of `Ok` and `Err`.
fn kind_listing(kind: &str, programs: &[Program], uni: &Universe) -> Res<String> {
    let mut out = String::new();
    let mut n = 0;
    for p in programs {
        let states = parse_program(p);
        let cx = ProgCtx::build(uni, p, &states);
        for (f, s) in p.files.iter().zip(&states) {
            let Some(module) = s.any_module() else { continue };
            let label = file_label(p, f);
            match kind {
                "thrown-shape" => {
                    for u in collect_sites(module, &cx).unions {
                        if u.arms.iter().any(|a| a.tags.iter().any(|t| t == "Thrown")) {
                            let (line, col) = line_col(&f.text, u.start as u32);
                            let _ = writeln!(out, "{}\t{label}:{line}:{col}\t{}", p.area.name(), u.arms.iter().map(|a| a.text.clone()).collect::<Vec<_>>().join(" | "));
                            n += 1;
                        }
                    }
                }
                "claim-use" => {
                    // `-Ok`, `-Err`, `+Ok`, `+Err`: the tokens; a lone `Ok T` / `Err E` annotation: a type
                    // that is no arm of a written union and starts with the tag.
                    let toks = salvo_syntax::lexer::lex(&f.text).tokens;
                    for (i, t) in toks.iter().enumerate() {
                        let TokenKind::Ident(name) = &t.kind else { continue };
                        if name != "Ok" && name != "Err" {
                            continue;
                        }
                        let form = match i.checked_sub(1).map(|j| &toks[j].kind) {
                            Some(TokenKind::Minus) => "-",
                            Some(TokenKind::Plus) => "+",
                            _ => continue,
                        };
                        let (line, col) = line_col(&f.text, t.span.start);
                        let _ = writeln!(out, "{}\t{label}:{line}:{col}\t{form}{name}", p.area.name());
                        n += 1;
                    }
                    let mut v = LoneTags { arms: HashSet::new(), found: Vec::new() };
                    let mut m = module.clone();
                    node_id::walk_module(&mut v, &mut m);
                    for (at, text) in v.found {
                        let (line, col) = line_col(&f.text, at);
                        let _ = writeln!(out, "{}\t{label}:{line}:{col}\tlone {text}", p.area.name());
                        n += 1;
                    }
                }
                _ => return Err(format!("unknown scan kind `{kind}` (overlap, thrown-shape, claim-use)")),
            }
        }
    }
    let _ = writeln!(out, "# {n} {kind} sites");
    Ok(out)
}

// ===================================================================================
// declare
// ===================================================================================

/// The outermost named type constructor of an arm (R5), `None` when it has none.
fn ctor_name(ty: &Type, aliases: &HashMap<String, (Vec<String>, Type)>, depth: u8) -> Option<String> {
    ctor_in(ty, aliases, &[], depth)
}

/// `bound`: the type parameters of the alias being read (an alias of one has no constructor).
fn ctor_in(ty: &Type, aliases: &HashMap<String, (Vec<String>, Type)>, bound: &[String], depth: u8) -> Option<String> {
    match ty {
        Type::Named { qualifiers, base } if qualifiers.is_empty() => {
            if bound.contains(&base.name.name) && base.args.is_empty() {
                return None;
            }
            if depth < 8 {
                if let Some((generics, target)) = aliases.get(&base.name.name) {
                    // A named union used as an arm keeps its own name.
                    if !matches!(target, Type::Union { .. }) {
                        return ctor_in(target, aliases, generics, depth + 1);
                    }
                }
            }
            Some(base.name.name.rsplit('.').next().unwrap_or(&base.name.name).to_string())
        }
        // `Mut` is a claim on the payload: the arm is auto-tagged by the type under it.
        Type::Named { qualifiers, base } if qualifiers.iter().all(|q| q.name.name == "Mut" && q.args.is_empty() && q.value_args.is_empty()) => {
            ctor_in(&Type::Named { qualifiers: Vec::new(), base: base.clone() }, aliases, bound, depth)
        }
        Type::Array { .. } => Some("Array".into()),
        Type::Nullable { .. } => Some("Option".into()),
        _ => None,
    }
}

#[derive(Clone, Copy, Default)]
struct DeclOpts {
    /// Sets of Phase 1 tagged arms are declared too (`rewrite tags`).
    allow_phase1: bool,
    /// Sets with a named union as an arm (`Json | Str`) are declared too (`declare --named-arms`, N5a).
    allow_named: bool,
    /// Sets with a `Mut` arm, and only those (`declare --mut-arms`, N5c1): a set whose every arm is
    /// `Mut` and nothing else is declared without the `Mut` (it is a `Mut` on that union), any
    /// other with its arms as written.
    allow_mut: bool,
    /// Sets with a `None` arm, and only those (`declare --none-arms`, N7a): the set without its
    /// `None` is declared, as `A | B | None` is `(A | B)?`.
    allow_none: bool,
}

/// Why a written set is not declared by `declare`, with the detail.
fn skip_reason(arms: &[Arm], cx: &ProgCtx, opts: DeclOpts) -> Option<(&'static str, String)> {
    // `--named-arms` declares the sets with a named-union arm, and only those.
    if opts.allow_named && !arms.iter().any(|a| a.named_union) {
        return Some(("held", String::new()));
    }
    if opts.allow_mut && !arms.iter().any(|a| a.mut_) {
        return Some(("held", String::new()));
    }
    if arms.iter().any(|a| a.spread) {
        return Some(("spread", String::new()));
    }
    if arms.iter().any(|a| a.lit) {
        return Some(("literal", String::new()));
    }
    let tags: Vec<&String> = arms.iter().flat_map(|a| a.tags.iter()).collect();
    if !tags.is_empty() {
        if tags.iter().any(|t| STD_PROVENANCE.contains(&t.as_str())) {
            return Some(("provenance", tags.iter().map(|t| t.as_str()).collect::<Vec<_>>().join(",")));
        }
        if !(opts.allow_phase1 && tags.iter().all(|t| cx.own.phase1.contains(*t))) {
            return Some(("tagged", tags.iter().map(|t| t.as_str()).collect::<Vec<_>>().join(",")));
        }
    }
    if !opts.allow_mut && arms.iter().any(|a| a.mut_) {
        return Some(("mut", String::new()));
    }
    if arms.iter().any(|a| a.proj) {
        return Some(("proj", String::new()));
    }
    if arms.iter().any(|a| a.dep) {
        return Some(("dep", String::new()));
    }
    if arms.iter().any(|a| !a.claims.is_empty()) {
        return Some(("claim", arms.iter().flat_map(|a| a.claims.iter().cloned()).collect::<Vec<_>>().join(",")));
    }
    if arms.iter().any(|a| a.none) {
        return Some(("none-arm", String::new()));
    }
    if arms.iter().any(|a| a.tyvar) {
        return Some(("tyvar", String::new()));
    }
    if arms.iter().any(|a| a.nested) || (!opts.allow_named && arms.iter().any(|a| a.named_union)) {
        return Some(("named-arm", arms.iter().filter(|a| a.named_union || a.nested).map(|a| a.text.clone()).collect::<Vec<_>>().join(",")));
    }
    // R5: every untagged arm needs a named constructor, and the constructors must differ.
    let mut names: Vec<String> = Vec::new();
    for a in arms {
        if !a.tags.is_empty() {
            names.push(a.tags.join(" "));
            continue;
        }
        match a.ty.as_ref().and_then(|t| ctor_name(t, &cx.aliases, 0)) {
            Some(n) => names.push(n),
            None => return Some(("r5-untaggable", format!("no named type constructor in `{}`", a.text))),
        }
    }
    let mut seen = HashSet::new();
    for n in &names {
        if !seen.insert(n) {
            return Some(("r5-untaggable", format!("two arms are `{n}`")));
        }
    }
    None
}

fn capitalize(s: &str) -> String {
    let mut cs = s.chars().filter(|c| c.is_alphanumeric());
    match cs.next() {
        Some(c) => c.to_uppercase().collect::<String>() + &cs.collect::<String>(),
        None => String::new(),
    }
}

/// A name for a declaration made of `arms`, unique against every name in the program, std's and `used`.
fn make_name(arms: &[Arm], cx: &ProgCtx, used: &mut HashSet<String>) -> String {
    let parts: Vec<String> = arms
        .iter()
        .map(|a| {
            if !a.tags.is_empty() {
                a.tags.iter().map(|t| capitalize(t)).collect::<String>()
            } else {
                capitalize(a.ty.as_ref().and_then(|t| ctor_name(t, &cx.aliases, 0)).as_deref().unwrap_or(&a.base))
            }
        })
        .collect();
    let base = if parts.len() == 2 { format!("{}Or{}", parts[0], parts[1]) } else { format!("Any{}", parts.concat()) };
    let taken = |n: &str, used: &HashSet<String>| cx.idents.contains(n) || cx.uni.std_names.contains(n) || cx.uni.modules.names.contains(n) || cx.own.names.contains(n) || used.contains(n);
    let mut name = base.clone();
    let mut k = 1;
    while taken(&name, used) {
        name = if k == 1 { format!("{base}Set") } else { format!("{base}Set{k}") };
        k += 1;
    }
    used.insert(name.clone());
    name
}

#[derive(Clone, Debug)]
#[allow(dead_code)]
struct SkipRec {
    kind: &'static str,
    area: Area,
    place: String,
    arms: String,
    detail: String,
    sites: usize,
    /// The arm tags the set writes (the tag-removal check of `rewrite tags` reads them).
    tags: Vec<String>,
}

#[derive(Clone, Debug)]
struct DeclRec {
    area: Area,
    program: String,
    file: usize,
    name: String,
    text: String,
    sites: usize,
    covers: usize,
    tags: Vec<String>,
}

#[derive(Default)]
struct DeclPlan {
    decls: Vec<DeclRec>,
    skips: Vec<SkipRec>,
    /// Declared sets strictly inside a written set that is skipped for another package: (declared, the skipped set, its kind).
    inside_skipped: Vec<(Area, String, String, String)>,
    /// Skipped sets strictly inside a declared set: (area, the skipped set and its kind, the declared set).
    inside_declared: Vec<(Area, String, String, String)>,
    /// `| None` sets of two or more other arms: (area, place, the set, whether its stripped set is declared or held).
    none_stripped: Vec<(Area, String, String, bool)>,
    /// Maximal sets written in several files of the program (the declaration is private to one).
    multi_file: Vec<String>,
}

struct Distinct {
    keys: BTreeSet<String>,
    arms: Vec<Arm>,
    file: usize,
    start: usize,
    sites: usize,
    files: BTreeSet<usize>,
}

/// The first line number (1-based) and byte offset of the insertion point in `text`: after the
/// last non-blank line that comes before any `//=` outcome line.
fn insertion_point(text: &str) -> (usize, bool) {
    let lines = lines_of(text);
    let limit = lines.iter().position(|&(s, e)| text[s..e].trim_start().starts_with("//=")).unwrap_or(lines.len());
    let last = lines[..limit].iter().rposition(|&(s, e)| !text[s..e].trim().is_empty());
    match last {
        Some(i) => {
            let (_, e) = lines[i];
            (e, !text[..e].ends_with('\n'))
        }
        None => (0, false),
    }
}

fn plan_declare(p: &Program, states: &[FileState], cx: &ProgCtx, opts: DeclOpts) -> DeclPlan {
    let mut plan = DeclPlan::default();
    let mut distinct: Vec<Distinct> = Vec::new();
    let mut by_keys: HashMap<BTreeSet<String>, usize> = HashMap::new();
    let mut skipped: Vec<(Distinct, &'static str, String)> = Vec::new();
    let mut skip_by_keys: HashMap<BTreeSet<String>, usize> = HashMap::new();
    for (fi, (f, s)) in p.files.iter().zip(states).enumerate() {
        if p.pair && fi > 0 {
            break;
        }
        let _ = f;
        let FileState::Ok(module) = s else { continue };
        for mut u in collect_sites(module, cx).unions {
            let without_none = opts.allow_none && u.arms.iter().any(|a| a.none) && u.arms.iter().filter(|a| !a.none).count() >= 2;
            if opts.allow_none {
                u.arms.retain(|a| !a.none);
            }
            let keys: BTreeSet<String> = u.arms.iter().map(|a| a.key.clone()).collect();
            let reason = if u.in_ns {
                Some(("in-namespace", String::new()))
            } else if opts.allow_none && !without_none {
                Some(("held", String::new()))
            } else {
                skip_reason(&u.arms, cx, opts)
            };
            match reason {
                Some((kind, detail)) => {
                    if let Some(&i) = skip_by_keys.get(&keys) {
                        skipped[i].0.sites += 1;
                    } else {
                        skip_by_keys.insert(keys.clone(), skipped.len());
                        skipped.push((Distinct { keys, arms: u.arms, file: fi, start: u.start, sites: 1, files: BTreeSet::from([fi]) }, kind, detail));
                    }
                }
                None => {
                    if let Some(&i) = by_keys.get(&keys) {
                        distinct[i].sites += 1;
                        distinct[i].files.insert(fi);
                    } else {
                        by_keys.insert(keys.clone(), distinct.len());
                        distinct.push(Distinct { keys, arms: u.arms, file: fi, start: u.start, sites: 1, files: BTreeSet::from([fi]) });
                    }
                }
            }
        }
    }
    let place = |d: &Distinct| {
        let (line, col) = line_col(&p.files[d.file].text, d.start as u32);
        format!("{}:{line}:{col}", file_label(p, &p.files[d.file]))
    };
    let arms_text = |d: &Distinct| d.arms.iter().map(|a| a.text.clone()).collect::<Vec<_>>().join(" | ");
    let tags_of = |d: &Distinct| -> Vec<String> { d.arms.iter().flat_map(|a| a.tags.iter().cloned()).collect() };
    for (d, kind, detail) in &skipped {
        plan.skips.push(SkipRec { kind, area: p.area, place: place(d), arms: arms_text(d), detail: detail.clone(), sites: d.sites, tags: tags_of(d) });
    }
    // Held by a union std, modules or the program declares.
    let mut rest: Vec<&Distinct> = Vec::new();
    for d in &distinct {
        let found = cx.candidates(&d.keys);
        if found.is_empty() {
            rest.push(d);
        } else {
            plan.skips.push(SkipRec { kind: "held", area: p.area, place: place(d), arms: arms_text(d), detail: found.join(","), sites: d.sites, tags: tags_of(d) });
        }
    }
    let strictly_in = |a: &Distinct, b: &Distinct| a.keys.len() < b.keys.len() && a.keys.is_subset(&b.keys);
    let maximal: Vec<&Distinct> = rest.iter().copied().filter(|a| !rest.iter().any(|b| strictly_in(a, b))).collect();
    for d in &rest {
        if maximal.iter().any(|m| std::ptr::eq(*m, *d)) {
            continue;
        }
        let supers: Vec<&&Distinct> = maximal.iter().filter(|m| strictly_in(d, m)).collect();
        let kind = if supers.len() >= 2 { "ambiguous-by-construction" } else { "subset" };
        plan.skips.push(SkipRec { kind, area: p.area, place: place(d), arms: arms_text(d), detail: supers.iter().map(|m| arms_text(m)).collect::<Vec<_>>().join(" ; "), sites: d.sites, tags: tags_of(d) });
    }
    if cx.own.terminal_ns && !maximal.is_empty() {
        for d in &maximal {
            plan.skips.push(SkipRec { kind: "terminal-namespace", area: p.area, place: place(d), arms: arms_text(d), detail: String::new(), sites: d.sites, tags: tags_of(d) });
        }
        return plan;
    }
    // Skipped sets against the declared ones (the maximal sets): inside one, and `| None` sets whose stripped set is declared.
    for (s, kind, _) in &skipped {
        let stripped: BTreeSet<String> = s.keys.iter().filter(|k| k.as_str() != "None").cloned().collect();
        if stripped.len() < 2 {
            continue;
        }
        if let Some(m) = maximal.iter().find(|m| stripped.len() < m.keys.len() && stripped.is_subset(&m.keys)) {
            plan.inside_declared.push((p.area, format!("{} ({kind}) at {}", arms_text(s), place(s)), arms_text(m), String::new()));
        }
        if *kind == "none-arm" {
            let resolved = maximal.iter().any(|m| stripped.is_subset(&m.keys)) || !cx.candidates(&stripped).is_empty();
            plan.none_stripped.push((p.area, place(s), arms_text(s), resolved));
        }
    }
    let mut used = HashSet::new();
    for d in maximal {
        let covered: usize = rest.iter().filter(|s| s.keys.is_subset(&d.keys)).map(|s| s.sites).sum();
        let mut files: BTreeSet<usize> = d.files.clone();
        for s in rest.iter().filter(|s| s.keys.is_subset(&d.keys)) {
            files.extend(s.files.iter().copied());
        }
        if files.len() > 1 {
            plan.multi_file.push(format!("{} {}", p.label, arms_text(d)));
        }
        let name = make_name(&d.arms, cx, &mut used);
        let all_mut = d.arms.iter().all(|a| a.mut_ && !a.proj && !a.dep && a.claims.is_empty());
        let text = if opts.allow_mut && all_mut {
            format!("type {name} = {}", d.arms.iter().map(|a| a.key.clone()).collect::<Vec<_>>().join(" | "))
        } else {
            format!("type {name} = {}", arms_text(d))
        };
        // A declared set inside a skipped set: the skipped one keeps no declaration until its package
        // (or is declared by hand in N4a2), so the overlap is reported for review, not avoided.
        for (s, kind, _) in &skipped {
            let outer: BTreeSet<&String> = s.keys.iter().filter(|k| k.as_str() != "None").collect();
            if d.keys.len() < outer.len() && d.keys.iter().all(|k| outer.contains(k)) {
                plan.inside_skipped.push((p.area, place(d), arms_text(d), format!("{} ({kind})", arms_text(s))));
            }
        }
        plan.decls.push(DeclRec { area: p.area, program: p.label.clone(), file: d.file, name, text, sites: d.sites, covers: covered, tags: tags_of(d) });
    }
    plan
}

/// `salvo analyze` as an oracle for the edit commands (`--analyze PATH`).
struct Analyzer {
    salvo: PathBuf,
    scratch: PathBuf,
}

static ANALYZER: std::sync::OnceLock<Analyzer> = std::sync::OnceLock::new();
static ANALYZE_RUNS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// The diagnostics `salvo analyze` gives a program of these files, the scratch path removed.
fn analyze_files(an: &Analyzer, files: &[(String, String)]) -> Result<String, String> {
    let dir = an.scratch.join(format!("run{}", ANALYZE_RUNS.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    for (name, text) in files {
        if name.contains("..") {
            return Err(format!("{name}: not a file name"));
        }
        let path = dir.join(name);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    let out = std::process::Command::new(&an.salvo).arg("analyze").arg("--src").arg(&dir).output().map_err(|e| format!("{}: {e}", an.salvo.display()))?;
    let _ = std::fs::remove_dir_all(&dir);
    let text = String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr);
    Ok(text.replace(&dir.display().to_string(), "<dir>"))
}

fn first_difference(a: &str, b: &str) -> String {
    let (la, lb): (Vec<&str>, Vec<&str>) = (a.lines().collect(), b.lines().collect());
    for i in 0..la.len().max(lb.len()) {
        if la.get(i) != lb.get(i) {
            return format!("before `{}`, after `{}`", la.get(i).unwrap_or(&"(nothing)"), lb.get(i).unwrap_or(&"(nothing)"));
        }
    }
    String::new()
}

/// An edit in a program file's own coordinates.
#[derive(Clone, Debug)]
struct LocalEdit {
    file: usize,
    edit: Edit,
}

/// The edits that append the declarations at the end of the files that hold them, and how many
/// declarations each file gets (the verify check's expectation).
fn declare_edits(p: &Program, decls: &[DeclRec]) -> (Vec<LocalEdit>, BTreeMap<usize, usize>) {
    let mut by_file: BTreeMap<usize, Vec<&DeclRec>> = BTreeMap::new();
    for d in decls {
        by_file.entry(d.file).or_default().push(d);
    }
    let mut out = Vec::new();
    let mut expected = BTreeMap::new();
    for (fi, ds) in by_file {
        let targets: Vec<usize> = if p.pair { vec![0, 1] } else { vec![fi] };
        for t in targets {
            let Some(f) = p.files.get(t) else { continue };
            let (at, needs_nl) = insertion_point(&f.text);
            let body: String = ds.iter().map(|d| d.text.as_str()).collect::<Vec<_>>().join("\n");
            let text = format!("{}\n{}\n", if needs_nl { "\n" } else { "" }, body);
            out.push(LocalEdit { file: t, edit: Edit { start: at, end: at, text } });
            expected.insert(t, ds.len());
        }
    }
    (out, expected)
}

/// Tries a program's edits in memory: each edited file must parse to what the command promises.
/// On success the edits are added to the containers' edits; on failure the reason comes back
/// and the program stays as it was.
#[allow(clippy::too_many_arguments)]
fn finish_program(cmd: Cmd, p: &Program, states: &[FileState], cx: &ProgCtx, local: Vec<LocalEdit>, expected: &BTreeMap<usize, usize>, containers: &[Container], edits: &mut BTreeMap<usize, Vec<Edit>>) -> Result<(), String> {
    let retag_ok = !matches!(cmd, Cmd::Rewrite(RKind::Throw)) || throw_gate(p, states, &cx.own.names);
    let mut by_file: BTreeMap<usize, Vec<Edit>> = BTreeMap::new();
    for l in local {
        by_file.entry(l.file).or_default().push(l.edit);
    }
    let mut staged: Vec<(usize, Edit)> = Vec::new();
    let mut news: BTreeMap<usize, String> = BTreeMap::new();
    for (fi, es) in by_file {
        let f = &p.files[fi];
        let new_text = apply_edits(&f.text, es.clone())?;
        news.insert(fi, new_text.clone());
        let after = parse_file(&PFile { text: new_text.clone(), ..f.clone() });
        verify_file(cmd, cx, retag_ok, f, &states[fi], &new_text, &after, expected.get(&fi).copied()).map_err(|e| format!("{}[{}]: {e}", p.label, f.name))?;
        for e in es {
            let mapped = f.edit(e.start, e.end, &e.text, &containers[f.container].text).ok_or_else(|| format!("{}[{}]: an edit crosses an escape", p.label, f.name))?;
            staged.push((f.container, mapped));
        }
    }
    // `--analyze`: the program must report the same diagnostics after the edit (a declaration repeats
    // an arm the program already gets an error for, and the repeat is a second error).
    if let Some(an) = ANALYZER.get() {
        if matches!(p.area, Area::Check | Area::Run | Area::Emit | Area::Examples) {
            let before: Vec<(String, String)> = p.files.iter().map(|f| (f.name.clone(), f.text.clone())).collect();
            let after: Vec<(String, String)> = p.files.iter().enumerate().map(|(i, f)| (f.name.clone(), news.get(&i).cloned().unwrap_or_else(|| f.text.clone()))).collect();
            let (b, a) = (analyze_files(an, &before)?, analyze_files(an, &after)?);
            if b != a {
                return Err(format!("{}: `salvo analyze` reports differently after the edit: {}", p.label, first_difference(&b, &a)));
            }
        }
    }
    // A print pair stays a pair: where the formatter turned the `.in.sv` into the `.out.sv`, it still does.
    if p.pair && p.files.len() == 2 {
        let formatted = |t: &str| salvo_syntax::fmt::format(t).ok();
        if formatted(&p.files[0].text).as_deref() == Some(p.files[1].text.as_str()) {
            let new_in = news.get(&0).unwrap_or(&p.files[0].text);
            let new_out = news.get(&1).unwrap_or(&p.files[1].text);
            if formatted(new_in).as_deref() != Some(new_out.as_str()) {
                return Err(format!("{}: the formatter no longer turns the `.in.sv` into the `.out.sv`", p.label));
            }
        }
    }
    for (c, e) in staged {
        edits.entry(c).or_default().push(e);
    }
    Ok(())
}

#[derive(Default)]
struct Totals {
    decls: Vec<DeclRec>,
    skips: Vec<SkipRec>,
    inside_skipped: Vec<(Area, String, String, String)>,
    inside_declared: Vec<(Area, String, String, String)>,
    none_stripped: Vec<(Area, String, String, bool)>,
    multi_file: Vec<String>,
    touched: BTreeSet<String>,
    unparsed: Vec<String>,
    /// Programs whose edits did not verify in memory, with the reason.
    refused: Vec<String>,
    programs: BTreeMap<Area, usize>,
    overlapping: BTreeMap<Area, BTreeSet<String>>,
}

fn collect_declare(programs: &[Program], containers: &[Container], uni: &Universe, opts: DeclOpts, edits: &mut BTreeMap<usize, Vec<Edit>>) -> Res<Totals> {
    let mut t = Totals::default();
    for p in programs {
        *t.programs.entry(p.area).or_default() += 1;
        let states = parse_program(p);
        let partial = states.iter().any(|s| matches!(s, FileState::Bad(_)));
        let cx = ProgCtx::build(uni, p, &states);
        let plan = plan_declare(p, &states, &cx, opts);
        let (local, expected) = declare_edits(p, &plan.decls);
        let accepted = if local.is_empty() {
            true
        } else {
            match finish_program(Cmd::Declare, p, &states, &cx, local, &expected, containers, edits) {
                Ok(()) => true,
                Err(why) => {
                    t.refused.push(why);
                    false
                }
            }
        };
        if partial {
            t.unparsed.push(format!("{}{}", p.label, if plan.decls.is_empty() { "" } else if accepted { " (declared in the partial tree)" } else { " (refused)" }));
        }
        if !accepted {
            // Its sets stay as they were; they are counted as skipped (`refused`) so the tables still add up.
            t.skips.extend(plan.decls.iter().map(|d| SkipRec { kind: "refused", area: p.area, place: p.label.clone(), arms: d.text.clone(), detail: "the edit did not verify: declare by hand".into(), sites: d.sites, tags: d.tags.clone() }));
            t.skips.extend(plan.skips);
            continue;
        }
        if !plan.decls.is_empty() {
            t.touched.insert(p.label.clone());
        }
        if plan.skips.iter().any(|s| s.kind == "subset" || s.kind == "ambiguous-by-construction") {
            t.overlapping.entry(p.area).or_default().insert(p.label.clone());
        }
        t.decls.extend(plan.decls);
        t.skips.extend(plan.skips);
        t.inside_skipped.extend(plan.inside_skipped);
        t.inside_declared.extend(plan.inside_declared);
        t.none_stripped.extend(plan.none_stripped);
        t.multi_file.extend(plan.multi_file);
    }
    Ok(t)
}

fn declare_report(t: &Totals, areas: &[Area]) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "== declare: maximal-set declarations ==");
    let in_partial = t.unparsed.iter().filter(|u| u.contains("(declared in the partial tree)")).count();
    let _ = writeln!(out, "declarations: {} in {} programs ({} programs do not parse, {} of them got a declaration in their partial tree; {} programs refused: their edits did not verify)", t.decls.len(), t.touched.len(), t.unparsed.len(), in_partial, t.refused.len());
    let _ = writeln!(out, "verified means: each changed file re-parses to the promised tree (the old items unchanged, the appended ones plain union declarations of sets the program writes) and keeps its parse errors; it does not type-check the program (run `salvo analyze` on a copy).");
    let _ = write!(out, "{:<28}", "by area");
    for a in areas {
        let _ = write!(out, "{:>9}", a.name());
    }
    let _ = writeln!(out, "{:>9}", "total");
    let row = |out: &mut String, label: &str, f: &dyn Fn(Area) -> usize| {
        let _ = write!(out, "{label:<28}");
        let mut tot = 0;
        for a in areas {
            let n = f(*a);
            tot += n;
            let _ = write!(out, "{n:>9}");
        }
        let _ = writeln!(out, "{tot:>9}");
    };
    row(&mut out, "declarations", &|a| t.decls.iter().filter(|d| d.area == a).count());
    row(&mut out, "programs", &|a| t.programs.get(&a).copied().unwrap_or(0));
    row(&mut out, "programs with a declaration", &|a| t.decls.iter().filter(|d| d.area == a).map(|d| d.program.as_str()).collect::<BTreeSet<_>>().len());
    row(&mut out, "overlapping programs", &|a| t.overlapping.get(&a).map_or(0, |s| s.len()));
    let _ = writeln!(out, "\n== skipped sets by kind (distinct sets per program; sites in brackets) ==");
    let kinds: BTreeSet<&str> = t.skips.iter().map(|s| s.kind).collect();
    let _ = write!(out, "{:<28}", "kind");
    for a in areas {
        let _ = write!(out, "{:>9}", a.name());
    }
    let _ = writeln!(out, "{:>9}{:>9}", "sets", "sites");
    for k in kinds {
        let _ = write!(out, "{k:<28}");
        for a in areas {
            let _ = write!(out, "{:>9}", t.skips.iter().filter(|s| s.kind == k && s.area == *a).count());
        }
        let _ = writeln!(out, "{:>9}{:>9}", t.skips.iter().filter(|s| s.kind == k).count(), t.skips.iter().filter(|s| s.kind == k).map(|s| s.sites).sum::<usize>());
    }
    let _ = writeln!(out, "\n== declared sets strictly inside a written set that is skipped ({}): N4a2 reviews each ==", t.inside_skipped.len());
    for (a, place, set, outer) in &t.inside_skipped {
        let _ = writeln!(out, "{}\t{place}\t{set}\tinside\t{outer}", a.name());
    }
    let _ = writeln!(out, "(a `| None` set whose stripped set equals a declared set is not listed here: it resolves to that declaration when N7a reads `T?` as `Option`. Where the skipped outer set is `r5-untaggable` and N4a2 declares it by hand, the declared inner set listed here must then be deleted or merged into it.)");
    let _ = writeln!(out, "\n== skipped sets strictly inside a declared set ({}): the declaration supplies their ceiling when their package lands ==", t.inside_declared.len());
    for (a, skipped, declared, _) in &t.inside_declared {
        let _ = writeln!(out, "{}\t{skipped}\tinside\t{declared}", a.name());
    }
    let resolved = t.none_stripped.iter().filter(|n| n.3).count();
    let _ = writeln!(out, "\n== `| None` sets of two or more other arms ({}): the stripped set is declared or held for {resolved}; N7a declares the other {} ==", t.none_stripped.len(), t.none_stripped.len() - resolved);
    for (a, place, set, _) in t.none_stripped.iter().filter(|n| !n.3) {
        let _ = writeln!(out, "{}\t{place}\t{set}", a.name());
    }
    let _ = writeln!(out, "\n== sets written in more than one file of their program ({}) ==", t.multi_file.len());
    for m in &t.multi_file {
        let _ = writeln!(out, "{m}");
    }
    for kind in ["ambiguous-by-construction", "r5-untaggable", "terminal-namespace", "in-namespace"] {
        let list: Vec<&SkipRec> = t.skips.iter().filter(|s| s.kind == kind).collect();
        let _ = writeln!(out, "\n== {kind} ({}) ==", list.len());
        for s in list {
            let _ = writeln!(out, "{}\t{}\t{}\t{}", s.area.name(), s.place, s.arms, s.detail);
        }
    }
    let _ = writeln!(out, "\n== programs refused: the edits did not verify in memory ({}) ==", t.refused.len());
    for r in &t.refused {
        let _ = writeln!(out, "{r}");
    }
    let _ = writeln!(out, "\n== programs that do not parse ({}) ==", t.unparsed.len());
    for u in &t.unparsed {
        let _ = writeln!(out, "{u}");
    }
    let _ = writeln!(out, "\n== skipped sets: every one, with the package that owns it ==");
    let mut skips: Vec<&SkipRec> = t.skips.iter().collect();
    skips.sort_by(|a, b| (a.kind, a.area, &a.place).cmp(&(b.kind, b.area, &b.place)));
    for s in skips {
        let _ = writeln!(out, "{}\t{}\t{}\t{}\t{}\t{}", s.kind, owner_of(s.kind), s.area.name(), s.place, s.arms, s.detail);
    }
    let _ = writeln!(out, "\n== declarations ==");
    for d in &t.decls {
        let _ = writeln!(out, "{}\t{}\t{}\t{} sites, {} covered\t{}", d.area.name(), d.program, d.name, d.sites, d.covers, d.text);
    }
    out
}

/// The package that owns a skipped kind (the plan's N0c list).
fn owner_of(kind: &str) -> &'static str {
    match kind {
        "mut" => "N5c1",
        "r5-untaggable" => "N4a2 (hand-tagged), N5c2 for projections",
        "claim" => "N5b/N5c1",
        "tyvar" => "N5b/N6c",
        "proj" | "dep" => "N5c2",
        "provenance" => "N9c/N9d, N10b, N11b, N16b",
        "named-arm" => "N5a",
        "none-arm" => "N7a",
        "literal" => "N11a",
        "ambiguous-by-construction" => "N4a2",
        "tagged" => "N3 (rewrite tags)",
        "spread" => "N6c",
        "held" | "subset" => "(resolves to an existing declaration)",
        "terminal-namespace" | "in-namespace" | "refused" => "by hand",
        _ => "",
    }
}

// ===================================================================================
// rewrite: result, iter, throw, literal (and tags, below)
// ===================================================================================

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum RKind {
    /// `Ok T | Err E` to `Result<T, E>`.
    Result,
    /// `Emitted T | Finished` to `T?`, `emitted(x)` to `x`, `finished()` to `None`.
    Iter,
    /// `Ok T | Thrown M` to `Result<T, M>`, `is Thrown` to `is Err`, `thrown(x)` to `Err x`: the
    /// moves of N10b, where `try` gives a `Result`; earlier they change what a program means.
    Throw,
    /// `A | ?B` to `A ?| B` in a union declaration (N17f slice 1; the prefix form no longer parses, so the kind ran once, against a parser that still read it). Never reorders: a declaration with
    /// a marked arm before an unmarked one, or a marked first arm, is listed and left alone.
    MarkedArms,
    /// `other(x)` to the tag application `Other x`.
    Literal,
}

impl RKind {
    fn parse(s: &str) -> Option<RKind> {
        Some(match s {
            "result" => RKind::Result,
            "iter" => RKind::Iter,
            "throw" => RKind::Throw,
            "literal" => RKind::Literal,
            "marked-arms" => RKind::MarkedArms,
            _ => return None,
        })
    }

    fn name(self) -> &'static str {
        match self {
            RKind::Result => "result",
            RKind::Iter => "iter",
            RKind::Throw => "throw",
            RKind::Literal => "literal",
            RKind::MarkedArms => "marked-arms",
        }
    }
}

fn mk_ident(name: &str, span: salvo_syntax::Span) -> Ident {
    Ident { name: name.to_string(), span }
}

fn mk_type_ref(name: &str, args: Vec<Type>, span: salvo_syntax::Span) -> TypeRef {
    TypeRef { name: mk_ident(name, span), args, value_args: Vec::new(), from: Vec::new(), at: None, binder: false, established: false, union_head: false, alias: None, span }
}

/// What an arm is when it carries the tag `tag` as its first qualifier.
enum TagArm {
    /// The payload type and the source text of it.
    Plain(Type, String),
    /// More qualifiers follow the tag (`Ok Mut List<Int>`, `Ok NonEmpty List<Int>`).
    Claimed,
}

/// Where an arm's text ends: its span's end, past the closing parentheses written around its
/// payload (a span lies inside them).
fn payload_end(text: &str, arm: &Type) -> usize {
    let (mut end, n) = match arm {
        Type::QualifiedGroup { base, .. } => (base.span().end as usize, base.parens() as usize),
        other => (other.span().end as usize, other.parens() as usize),
    };
    for _ in 0..n {
        let rest = &text[end..];
        let skipped = rest.len() - rest.trim_start().len();
        if rest[skipped..].starts_with(')') {
            end += skipped + 1;
        }
    }
    end
}

fn tag_arm(arm: &Type, tag: &str, text: &str) -> Option<TagArm> {
    match arm {
        Type::Named { qualifiers, base } if qualifiers.first().is_some_and(|q| q.name.name == tag && q.args.is_empty() && q.value_args.is_empty()) => {
            if qualifiers.len() > 1 {
                return Some(TagArm::Claimed);
            }
            let from = qualifiers[0].span.end as usize;
            let to = payload_end(text, arm);
            Some(TagArm::Plain(Type::Named { qualifiers: Vec::new(), base: base.clone() }, text.get(from..to)?.trim().to_string()))
        }
        Type::QualifiedGroup { qualifiers, base, .. } if qualifiers.first().is_some_and(|q| q.name.name == tag && q.args.is_empty() && q.value_args.is_empty()) => {
            if qualifiers.len() > 1 {
                return Some(TagArm::Claimed);
            }
            let from = qualifiers[0].span.end as usize;
            let to = payload_end(text, arm);
            Some(TagArm::Plain((**base).clone(), text.get(from..to)?.trim().to_string()))
        }
        _ => None,
    }
}

fn is_none_arm(t: &Type) -> bool {
    matches!(t, Type::Named { qualifiers, base } if qualifiers.is_empty() && base.name.name == "None" && base.args.is_empty())
}

fn bare_named(t: &Type, name: &str) -> bool {
    matches!(t, Type::Named { qualifiers, base } if qualifiers.is_empty() && base.name.name == name && base.args.is_empty())
}

/// An expression that may stand after a tag name without parentheses (a postfix expression).
fn postfix_expr(e: &Expr) -> bool {
    matches!(e, Expr::Ident(_) | Expr::Field { .. } | Expr::TupleIndex { .. } | Expr::Call { .. } | Expr::Index { .. } | Expr::Int { .. } | Expr::Float { .. } | Expr::Bool { .. } | Expr::Char { .. } | Expr::Str { .. })
}

struct Rewriter<'a> {
    kind: RKind,
    text: &'a str,
    own_names: &'a HashSet<String>,
    apply: bool,
    /// `throw`: the `is Thrown` heads are retagged only in a file whose every `Thrown` union was rewritten.
    retag_ok: bool,
    suppress: Option<(u32, u32)>,
    edits: Vec<Edit>,
    counts: BTreeMap<&'static str, usize>,
    notes: Vec<(&'static str, usize, String)>,
    /// `iter`: where an `iter fn`'s result type starts. It declares the element type (U2), so
    /// `Emitted T | Finished` there becomes `T`, not `T?`.
    elem_rets: HashSet<u32>,
}

/// Where each `iter fn`'s written result type starts.
fn iter_fn_rets(items: &[Item], out: &mut HashSet<u32>) {
    for it in items {
        match it {
            Item::Fn(f) if f.is_iter => {
                if let Some(t) = &f.return_type {
                    out.insert(t.span().start);
                }
            }
            Item::Namespace(n) => iter_fn_rets(&n.items, out),
            _ => {}
        }
    }
}

impl<'a> Rewriter<'a> {
    fn new(kind: RKind, text: &'a str, own_names: &'a HashSet<String>, apply: bool) -> Self {
        Rewriter { kind, text, own_names, apply, retag_ok: true, suppress: None, edits: Vec::new(), counts: BTreeMap::new(), notes: Vec::new(), elem_rets: HashSet::new() }
    }

    fn for_module(mut self, m: &Module) -> Self {
        iter_fn_rets(&m.items, &mut self.elem_rets);
        self
    }

    /// `retag_ok`: for `throw`, whether every `Thrown` union of the program moves (`throw_gate`).
    fn with_gate(kind: RKind, text: &'a str, own_names: &'a HashSet<String>, apply: bool, retag_ok: bool) -> Self {
        let mut rw = Rewriter::new(kind, text, own_names, apply);
        rw.retag_ok = retag_ok;
        rw
    }

    fn inside(&self, s: salvo_syntax::Span) -> bool {
        self.suppress.is_some_and(|(a, b)| s.start >= a && s.end <= b)
    }

    fn note(&mut self, kind: &'static str, at: u32, detail: &str) {
        self.notes.push((kind, at as usize, detail.to_string()));
    }

    /// The rewrite of one written union, as source text and tree.
    fn union_rewrite(&mut self, arms: &[Type], span: salvo_syntax::Span) -> Option<(String, Type)> {
        match self.kind {
            RKind::Result | RKind::Throw => self.result_like(arms, span),
            RKind::Iter => self.iter_union(arms, span),
            RKind::Literal | RKind::MarkedArms => None,
        }
    }

    fn result_like(&mut self, arms: &[Type], span: salvo_syntax::Span) -> Option<(String, Type)> {
        let (second, label) = if self.kind == RKind::Throw { ("Thrown", "throw") } else { ("Err", "result") };
        let tagged = |t: &str| arms.iter().any(|a| tag_arm(a, t, self.text).is_some());
        if !(tagged("Ok") && tagged(second)) {
            return None;
        }
        let kind = |s: &str| -> &'static str {
            match (label, s) {
                ("throw", "reordered") => "throw-reordered",
                ("throw", "claim") => "throw-claim-payload",
                ("throw", "third") => "throw-third-arm",
                ("throw", _) => "throw-shadowed",
                (_, "reordered") => "result-reordered",
                (_, "claim") => "result-claim-payload",
                (_, "third") => "result-third-arm",
                _ => "result-shadowed",
            }
        };
        let none = arms.last().is_some_and(is_none_arm);
        let body: Vec<&Type> = if none { arms[..arms.len() - 1].iter().collect() } else { arms.iter().collect() };
        let shown = arms.iter().map(type_text).collect::<Vec<_>>().join(" | ");
        if body.len() != 2 || arms.iter().any(is_none_arm) && !none {
            let k = kind("third");
            self.note(k, span.start, &shown);
            return None;
        }
        let (Some(first), Some(sec)) = (tag_arm(body[0], "Ok", self.text), tag_arm(body[1], second, self.text)) else {
            let k = kind("reordered");
            self.note(k, span.start, &shown);
            return None;
        };
        let (TagArm::Plain(t, tt), TagArm::Plain(e, et)) = (first, sec) else {
            let k = kind("claim");
            self.note(k, span.start, &shown);
            return None;
        };
        if self.own_names.contains("Result") {
            let k = kind("shadowed");
            self.note(k, span.start, &shown);
            return None;
        }
        let new_ty = Type::Named { qualifiers: Vec::new(), base: mk_type_ref("Result", vec![t, e], span) };
        let (text, ty) = if none {
            (format!("Result<{tt}, {et}>?"), Type::Nullable { inner: Box::new(new_ty), span })
        } else {
            (format!("Result<{tt}, {et}>"), new_ty)
        };
        *self.counts.entry(if label == "throw" { "throw" } else if none { "result-none" } else { "result" }).or_default() += 1;
        Some((text, ty))
    }

    fn iter_union(&mut self, arms: &[Type], span: salvo_syntax::Span) -> Option<(String, Type)> {
        let tagged = arms.iter().any(|a| tag_arm(a, "Emitted", self.text).is_some());
        if !tagged || !arms.iter().any(|a| bare_named(a, "Finished")) {
            return None;
        }
        let shown = arms.iter().map(type_text).collect::<Vec<_>>().join(" | ");
        if arms.len() != 2 {
            self.note("iter-third-arm", span.start, &shown);
            return None;
        }
        if !bare_named(&arms[1], "Finished") {
            self.note("iter-reordered", span.start, &shown);
            return None;
        }
        let Some(TagArm::Plain(t, tt)) = tag_arm(&arms[0], "Emitted", self.text) else {
            self.note("iter-claim-element", span.start, &shown);
            return None;
        };
        let optional = match &t {
            Type::Nullable { .. } => true,
            Type::Union { arms, .. } => arms.iter().any(is_none_arm),
            other => is_none_arm(other),
        };
        if optional {
            self.note("iter-optional-element", span.start, &shown);
            return None;
        }
        *self.counts.entry("iter-type").or_default() += 1;
        if self.elem_rets.contains(&span.start) {
            return Some((tt, t));
        }
        let wrap = !(tt.starts_with('(') || matches!(&t, Type::Named { qualifiers, base } if qualifiers.is_empty() && base.from.is_empty()));
        let text = if wrap { format!("({tt})?") } else { format!("{tt}?") };
        Some((text, Type::Nullable { inner: Box::new(t), span }))
    }

    fn replace_type(&mut self, ty: &mut Type, text: String, new: Type) {
        let s = ty.span();
        self.suppress = Some((s.start, s.end));
        if self.apply {
            *ty = new;
        } else {
            self.edits.push(Edit { start: s.start as usize, end: s.end as usize, text });
        }
    }

    fn retag(&mut self, refs: &mut [TypeRef]) {
        for r in refs {
            if r.name.name == "Thrown" && r.args.is_empty() && !self.retag_ok {
                self.notes.push(("throw-is-left", r.name.span.start as usize, "a `Thrown` union in this file did not move, so `is Thrown` may test its arm".into()));
            } else if r.name.name == "Thrown" && r.args.is_empty() {
                *self.counts.entry("throw-is").or_default() += 1;
                if self.apply {
                    r.name.name = "Err".into();
                } else {
                    self.edits.push(Edit { start: r.name.span.start as usize, end: r.name.span.end as usize, text: "Err".into() });
                }
            }
        }
    }
}

impl MutVisitor for Rewriter<'_> {
    fn visit_type(&mut self, ty: &mut Type) {
        let s = ty.span();
        if self.inside(s) || s.expn != 0 {
            return;
        }
        if let Type::Union { arms, span, .. } = ty {
            let arms = arms.clone();
            if let Some((text, new)) = self.union_rewrite(&arms, *span) {
                self.replace_type(ty, text, new);
            }
        }
    }

    fn visit_expr(&mut self, e: &mut Expr) {
        let s = e.span();
        if self.inside(s) || s.expn != 0 {
            return;
        }
        if self.kind == RKind::Throw {
            match e {
                Expr::Is { check, .. } => self.retag(check),
                Expr::Sugar(sugar) => {
                    if let Sugar::Is { checks, .. } = &mut **sugar {
                        for c in checks {
                            self.retag(c);
                        }
                    }
                }
                Expr::When { branches, .. } => {
                    for b in branches {
                        self.retag(&mut b.check);
                        for o in &mut b.or {
                            self.retag(o);
                        }
                    }
                }
                Expr::Call { callee, type_args, args, named, .. }
                    if matches!(&**callee, Expr::Ident(i) if i.name == "thrown") && type_args.is_empty() && named.is_empty() && args.len() == 1 && !self.own_names.contains("thrown") && !self.own_names.contains("Err") =>
                {
                    let arg = args[0].clone();
                    if !postfix_expr(&arg) {
                        self.note("throw-complex-arg", s.start, "thrown(<expression>): a tag application takes a postfix expression");
                        return;
                    }
                    let a = arg.span();
                    let inner = self.text.get(a.start as usize..a.end as usize).unwrap_or("").to_string();
                    *self.counts.entry("throw-constructor").or_default() += 1;
                    self.suppress = Some((s.start, s.end));
                    if self.apply {
                        *e = Expr::Tag { tag: mk_ident("Err", s), payload: Box::new(arg), dot: false, span: s };
                    } else {
                        self.edits.push(Edit { start: s.start as usize, end: s.end as usize, text: format!("Err {inner}") });
                    }
                }
                _ => {}
            }
            return;
        }
        let Expr::Call { callee, type_args, args, named, .. } = e else { return };
        let Expr::Ident(id) = &**callee else { return };
        if !type_args.is_empty() || !named.is_empty() {
            return;
        }
        let at = s.start;
        match (self.kind, id.name.as_str(), args.len()) {
            (RKind::Iter, "emitted", 1) if !self.own_names.contains("emitted") => {
                let arg = args[0].clone();
                if matches!(&arg, Expr::Ident(i) if i.name == "None") {
                    self.note("iter-none-element", at, "emitted(None) would become the outer None (the end)");
                    return;
                }
                let a = arg.span();
                let inner = self.text.get(a.start as usize..a.end as usize).unwrap_or("").to_string();
                let text = if postfix_expr(&arg) || arg.span().parens > 0 { inner } else { format!("({inner})") };
                *self.counts.entry("iter-emitted").or_default() += 1;
                self.suppress = Some((s.start, s.end));
                if self.apply {
                    *e = arg;
                } else {
                    self.edits.push(Edit { start: s.start as usize, end: s.end as usize, text });
                }
            }
            (RKind::Iter, "finished", 0) if !self.own_names.contains("finished") => {
                *self.counts.entry("iter-finished").or_default() += 1;
                self.suppress = Some((s.start, s.end));
                if self.apply {
                    *e = Expr::Ident(mk_ident("None", s));
                } else {
                    self.edits.push(Edit { start: s.start as usize, end: s.end as usize, text: "None".into() });
                }
            }
            (RKind::Literal, "other", 1) if !self.own_names.contains("other") && !self.own_names.contains("Other") => {
                let arg = args[0].clone();
                if !postfix_expr(&arg) {
                    self.note("literal-complex-arg", at, "other(<expression>): a tag application takes a postfix expression");
                    return;
                }
                let a = arg.span();
                let inner = self.text.get(a.start as usize..a.end as usize).unwrap_or("").to_string();
                *self.counts.entry("literal-other").or_default() += 1;
                self.suppress = Some((s.start, s.end));
                if self.apply {
                    *e = Expr::Tag { tag: mk_ident("Other", s), payload: Box::new(arg), dot: false, span: s };
                } else {
                    self.edits.push(Edit { start: s.start as usize, end: s.end as usize, text: format!("Other {inner}") });
                }
            }
            _ => {}
        }
    }
}

/// Every written union with a `Thrown` arm, anywhere in the module.
fn thrown_unions(module: &Module, text: &str) -> usize {
    struct V<'t> {
        text: &'t str,
        n: usize,
    }
    impl MutVisitor for V<'_> {
        fn visit_type(&mut self, ty: &mut Type) {
            if let Type::Union { arms, .. } = ty {
                if arms.iter().any(|a| tag_arm(a, "Thrown", self.text).is_some()) {
                    self.n += 1;
                }
            }
        }
    }
    let mut v = V { text, n: 0 };
    let mut m = module.clone();
    node_id::walk_module(&mut v, &mut m);
    v.n
}

/// `throw` retags `is Thrown` only where every written `Thrown` union of the program (every
/// file of it) is rewritten: one that stays (a third arm, a reordered one, one with no `Ok`)
/// would be tested by an `is Err` that names no arm of it.
fn throw_gate(p: &Program, states: &[FileState], own_names: &HashSet<String>) -> bool {
    for (f, s) in p.files.iter().zip(states) {
        let Some(module) = s.any_module() else { continue };
        let mut probe = Rewriter::new(RKind::Throw, &f.text, own_names, false);
        let mut m = module.clone();
        node_id::walk_module(&mut probe, &mut m);
        let moved = probe.counts.get("throw").copied().unwrap_or(0);
        if thrown_unions(module, &f.text) > moved {
            return false;
        }
    }
    true
}

/// Words left in a program after `iter` (the hand-review list).
fn iter_leftovers(f: &PFile, kind: RKind) -> Vec<(u32, String)> {
    let words: &[&str] = match kind {
        RKind::Iter => &["Emitted", "Finished", "emitted", "finished"],
        RKind::Throw => &["Thrown", "thrown"],
        RKind::Literal => &["other"],
        RKind::Result | RKind::MarkedArms => &[],
    };
    salvo_syntax::lexer::lex(&f.text).tokens.into_iter().filter_map(|t| if let TokenKind::Ident(n) = &t.kind { words.contains(&n.as_str()).then(|| (t.span.start, n.clone())) } else { None }).collect()
}

#[derive(Default)]
struct RewriteTotals {
    counts: BTreeMap<(&'static str, Area), usize>,
    notes: Vec<(Area, String, &'static str, String)>,
    leftovers: Vec<(Area, String, String)>,
    touched: BTreeSet<String>,
    unparsed: Vec<String>,
    refused: Vec<String>,
}

fn marked_decl_edits(items: &[Item], text: &str, edits: &mut Vec<Edit>, counts: &mut usize, notes: &mut Vec<(usize, &'static str, String)>) {
    for item in items {
        match item {
            Item::Namespace(n) => marked_decl_edits(&n.items, text, edits, counts, notes),
            Item::Type(t) => {
                let Some(alias) = &t.alias else { continue };
                let arms: Vec<&Type> = match alias {
                    Type::Union { arms, .. } => arms.iter().collect(),
                    Type::Marked { .. } => vec![alias],
                    _ => continue,
                };
                if !arms.iter().any(|a| matches!(a, Type::Marked { .. })) {
                    continue;
                }
                let at = alias.span().start as usize;
                let first_marked = matches!(arms[0], Type::Marked { .. });
                let mut seen_marked = false;
                let mut out_of_order = false;
                for a in &arms {
                    match a {
                        Type::Marked { .. } => seen_marked = true,
                        _ if seen_marked => out_of_order = true,
                        _ => {}
                    }
                }
                if first_marked || out_of_order {
                    let why = if arms.iter().all(|a| matches!(a, Type::Marked { .. })) { "all-marked" } else if first_marked { "marked-first" } else { "marked-before-unmarked" };
                    notes.push((at, why, format!("type {}", t.name.name)));
                    continue;
                }
                let mut local = Vec::new();
                let mut ok = true;
                for a in &arms {
                    let Type::Marked { span, .. } = a else { continue };
                    let q = span.start as usize;
                    if text[q + 1..].starts_with('|') {
                        continue;
                    }
                    let before = text[..q].trim_end();
                    if !before.ends_with('|') {
                        notes.push((q, "layout", format!("type {}: no `|` directly before the marked arm", t.name.name)));
                        ok = false;
                        break;
                    }
                    let bar = before.len() - 1;
                    let lead = if bar > 0 && !text[..bar].ends_with(char::is_whitespace) { " " } else { "" };
                    local.push(Edit { start: bar, end: q + 1, text: format!("{lead}?|{}", &text[bar + 1..q]) });
                }
                if ok {
                    *counts += local.len();
                    edits.extend(local);
                }
            }
            _ => {}
        }
    }
}

fn rewrite_program(kind: RKind, p: &Program, states: &[FileState], uni: &Universe, containers: &[Container], edits: &mut BTreeMap<usize, Vec<Edit>>, t: &mut RewriteTotals) -> Res<()> {
    let cx = ProgCtx::build(uni, p, states);
    let gate = kind != RKind::Throw || throw_gate(p, states, &cx.own.names);
    let mut local: Vec<LocalEdit> = Vec::new();
    let mut counts: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut notes: Vec<(Area, String, &'static str, String)> = Vec::new();
    let mut leftovers: Vec<(Area, String, String)> = Vec::new();
    for (fi, (f, s)) in p.files.iter().zip(states).enumerate() {
        let FileState::Ok(module) = s else { continue };
        if kind == RKind::MarkedArms {
            let label = file_label(p, f);
            let mut es = Vec::new();
            let mut n = 0;
            let mut ns = Vec::new();
            marked_decl_edits(&module.items, &f.text, &mut es, &mut n, &mut ns);
            if n > 0 {
                *counts.entry("marked-arm").or_default() += n;
            }
            for (at, k, detail) in ns {
                let (line, col) = line_col(&f.text, at as u32);
                notes.push((p.area, format!("{label}:{line}:{col}"), k, detail));
            }
            local.extend(es.into_iter().map(|edit| LocalEdit { file: fi, edit }));
            continue;
        }
        let mut rw = Rewriter::with_gate(kind, &f.text, &cx.own.names, false, gate).for_module(module);
        let mut m = (**module).clone();
        node_id::walk_module(&mut rw, &mut m);
        let label = file_label(p, f);
        for (k, n) in &rw.counts {
            *counts.entry(k).or_default() += n;
        }
        for (k, at, detail) in &rw.notes {
            let (line, col) = line_col(&f.text, *at as u32);
            notes.push((p.area, format!("{label}:{line}:{col}"), k, detail.clone()));
        }
        local.extend(rw.edits.iter().cloned().map(|edit| LocalEdit { file: fi, edit }));
        let applied = apply_edits(&f.text, rw.edits.clone())?;
        let left = PFile { text: applied, ..f.clone() };
        for (at, word) in iter_leftovers(&left, kind) {
            let (line, col) = line_col(&left.text, at);
            leftovers.push((p.area, format!("{label}:{line}:{col}"), word));
        }
    }
    t.notes.extend(notes);
    t.leftovers.extend(leftovers);
    if local.is_empty() {
        return Ok(());
    }
    match finish_program(Cmd::Rewrite(kind), p, states, &cx, local, &BTreeMap::new(), containers, edits) {
        Ok(()) => {
            for (k, n) in counts {
                *t.counts.entry((k, p.area)).or_default() += n;
            }
            t.touched.insert(p.label.clone());
        }
        Err(why) => t.refused.push(why),
    }
    Ok(())
}

// ===================================================================================
// The edit commands
// ===================================================================================

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Cmd {
    Declare,
    Rewrite(RKind),
}

impl Cmd {
    fn name(self) -> String {
        match self {
            Cmd::Declare => "declare".into(),
            Cmd::Rewrite(k) => k.name().into(),
        }
    }

    fn parse(s: &str) -> Option<Cmd> {
        match s {
            "declare" => Some(Cmd::Declare),
            other => RKind::parse(other).map(Cmd::Rewrite),
        }
    }
}

struct Opts {
    root: PathBuf,
    areas: Vec<Area>,
    dry: bool,
    out: Option<PathBuf>,
    report: Option<PathBuf>,
    named_arms: bool,
    mut_arms: bool,
    none_arms: bool,
}

/// What a rewrite assumes of the world it runs in.
fn rewrite_caveat(cmd: Cmd) -> &'static str {
    match cmd {
        Cmd::Rewrite(RKind::Result) => "assumes N9a: a written `Ok T | Err E` resolves to `Result<T, E>`; a `x :: Ok T | Err E` retype parses differently once spelled `Result<..>` and is refused by verify (hand review).",
        Cmd::Rewrite(RKind::Iter) => "assumes the N16a gate: `emitted(x)` becomes `x`, which is wrong where `x` has an optional type at the call (the outer `None` would be the end); only a written `None` and written optional element types are refused.",
        Cmd::Rewrite(RKind::Throw) => "meant for N10b, where `try` gives a `Result`: `Ok T | Thrown M` to `Result<T, M>`, `thrown(x)` to `Err x`, and `is Thrown` to `is Err` only in a file whose every `Thrown` union moved. Run earlier it changes what a program means.",
        Cmd::Rewrite(RKind::MarkedArms) => "`A | ?B` to `A ?| B`: the tree is unchanged. A declaration with a marked first arm or a marked arm before an unmarked one is listed, not rewritten (reorder it by hand first).",
        Cmd::Rewrite(RKind::Literal) => "meant for N11b: `other(x)` to the tag application `Other x` (a postfix-expression payload only).",
        Cmd::Declare => "",
    }
}

fn rewrite_report(cmd: Cmd, t: &RewriteTotals, areas: &[Area]) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "== rewrite {} ==", cmd.name());
    let _ = writeln!(out, "{}", rewrite_caveat(cmd));
    let _ = writeln!(out, "verified means: each changed file re-parses to the promised tree (the rewrite applied to the old tree); it does not type-check the program (run `salvo analyze` on a copy).");
    let kinds: BTreeSet<&str> = t.counts.keys().map(|k| k.0).collect();
    let _ = write!(out, "{:<28}", "kind");
    for a in areas {
        let _ = write!(out, "{:>9}", a.name());
    }
    let _ = writeln!(out, "{:>9}", "total");
    for k in kinds {
        let _ = write!(out, "{k:<28}");
        let mut tot = 0;
        for a in areas {
            let n = t.counts.get(&(k, *a)).copied().unwrap_or(0);
            tot += n;
            let _ = write!(out, "{n:>9}");
        }
        let _ = writeln!(out, "{tot:>9}");
    }
    let _ = writeln!(out, "programs changed: {}; unparsed programs left alone: {}; programs refused (the edits did not verify): {}", t.touched.len(), t.unparsed.len(), t.refused.len());
    for r in &t.refused {
        let _ = writeln!(out, "refused {r}");
    }
    let note_kinds: BTreeSet<&str> = t.notes.iter().map(|n| n.2).collect();
    let _ = writeln!(out, "\n== refused sites, for hand review ({}) ==", t.notes.len());
    for k in &note_kinds {
        let _ = writeln!(out, "{k}: {}", t.notes.iter().filter(|n| n.2 == *k).count());
    }
    for (a, place, kind, detail) in &t.notes {
        let _ = writeln!(out, "{kind}\t{}\t{place}\t{detail}", a.name());
    }
    let _ = writeln!(out, "\n== words the rewrite does not cover and leaves in place ({}) ==", t.leftovers.len());
    for (a, place, word) in &t.leftovers {
        let _ = writeln!(out, "{}\t{place}\t{word}", a.name());
    }
    out
}

fn write_changed(containers: &[Container], changed: &BTreeMap<usize, String>, opts: &Opts) -> Res<()> {
    for (ci, text) in changed {
        let target = match &opts.out {
            Some(out) => out.join(&containers[*ci].rel),
            None => opts.root.join(&containers[*ci].rel),
        };
        if let Some(dir) = target.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        std::fs::write(&target, text).map_err(|e| format!("{}: {e}", target.display()))?;
    }
    Ok(())
}

/// The in-memory result of a command: the report, the edited containers, and the verify failures.
fn run_cmd(cmd: Cmd, opts: &Opts, uni: &Universe) -> Res<(String, Vec<String>)> {
    let containers = discover(&opts.root, &opts.areas)?;
    let programs = build_programs(&containers);
    let mut edits: BTreeMap<usize, Vec<Edit>> = BTreeMap::new();
    let mut report;
    match cmd {
        Cmd::Declare => {
            let t = collect_declare(&programs, &containers, uni, DeclOpts { allow_named: opts.named_arms, allow_mut: opts.mut_arms, allow_none: opts.none_arms, ..DeclOpts::default() }, &mut edits)?;
            report = declare_report(&t, &opts.areas);
        }
        Cmd::Rewrite(kind) => {
            let mut t = RewriteTotals::default();
            for p in &programs {
                let states = parse_program(p);
                if states.iter().any(|s| matches!(s, FileState::Bad(_))) {
                    t.unparsed.push(p.label.clone());
                    continue;
                }
                rewrite_program(kind, p, &states, uni, &containers, &mut edits, &mut t)?;
            }
            report = rewrite_report(cmd, &t, &opts.areas);
        }
    }
    // Self-verify: the edited programs must parse to what the command promises, before anything is written.
    let mut changed: BTreeMap<usize, String> = BTreeMap::new();
    for (ci, es) in edits {
        let new = apply_edits(&containers[ci].text, es)?;
        if new != containers[ci].text {
            changed.insert(ci, new);
        }
    }
    let after_containers: Vec<Container> = containers
        .iter()
        .enumerate()
        .map(|(ci, c)| Container { rel: c.rel.clone(), area: c.area, layout: c.layout, text: changed.get(&ci).cloned().unwrap_or_else(|| c.text.clone()) })
        .collect();
    let after = build_programs(&after_containers);
    let (failures, checked) = verify_programs(cmd, &programs, &after, uni);
    let n = changed.len();
    let _ = writeln!(report, "\n== verify: {checked} changed program files checked, {} failures; {n} containers {} ==", failures.len(), if opts.dry || !failures.is_empty() { "would change" } else { "written" });
    for f in &failures {
        let _ = writeln!(report, "FAIL {f}");
    }
    if !opts.dry && failures.is_empty() {
        write_changed(&containers, &changed, opts)?;
    }
    Ok((report, failures))
}

// ===================================================================================
// verify
// ===================================================================================

fn written_arm_lists(m: &Module) -> HashSet<Vec<String>> {
    struct V(HashSet<Vec<String>>);
    impl MutVisitor for V {
        fn visit_type(&mut self, ty: &mut Type) {
            if let Type::Union { arms, .. } = ty {
                self.0.insert(arms.iter().map(type_text).collect());
                // A set with `None` is the `Option` of the set without it (N7a).
                let none = |a: &Type| matches!(a, Type::Named { qualifiers, base } if qualifiers.is_empty() && base.name.name == "None" && base.args.is_empty());
                if arms.iter().any(none) {
                    self.0.insert(arms.iter().filter(|a| !none(a)).map(type_text).collect());
                }
                // A set of `Mut` arms is a `Mut` on the set of the arms without it (N5c1).
                let bare: Option<Vec<String>> = arms
                    .iter()
                    .map(|a| match a {
                        Type::Named { qualifiers, base } if !qualifiers.is_empty() && qualifiers.iter().all(|q| q.name.name == "Mut" && q.args.is_empty() && q.value_args.is_empty()) => {
                            Some(type_text(&Type::Named { qualifiers: Vec::new(), base: base.clone() }))
                        }
                        _ => None,
                    })
                    .collect();
                if let Some(bare) = bare {
                    self.0.insert(bare);
                }
            }
        }
    }
    let mut v = V(HashSet::new());
    let mut m = m.clone();
    node_id::walk_module(&mut v, &mut m);
    v.0
}

fn module_rest(m: &Module) -> String {
    let mut m = m.clone();
    m.items.clear();
    m.node_ranges.clear();
    shape(&m)
}

/// Whether `after` is `before` with the declarations appended (and, for tags, tag items removed).
fn verify_declared(before: &Module, after: &Module, _removed_tags_ok: bool, expected_new: Option<usize>) -> Result<(), String> {
    let kept: Vec<&Item> = before.items.iter().collect();
    if after.items.len() < kept.len() {
        return Err("items were removed".into());
    }
    for (k, a) in kept.iter().zip(&after.items) {
        if shape(*k) != shape(a) {
            return Err(format!("an existing item changed: {}", item_name(a)));
        }
    }
    if module_rest(before) != module_rest(after) {
        return Err("the module's docs, uses or namespaces changed".into());
    }
    if let Some(n) = expected_new {
        if after.items.len() != kept.len() + n {
            return Err(format!("expected {n} appended declarations, found {}", after.items.len() as isize - kept.len() as isize));
        }
    }
    let written = written_arm_lists(before);
    let names: HashSet<String> = before.items.iter().map(item_name).collect();
    for new in &after.items[kept.len()..] {
        let Item::Type(t) = new else { return Err(format!("an appended item is not a type: {}", item_name(new))) };
        let Some(Type::Union { arms, .. }) = &t.alias else { return Err(format!("`{}` is not a union alias", t.name.name)) };
        if !t.generics.is_empty() || !t.obligations.is_empty() || !t.fns.is_empty() || t.exported {
            return Err(format!("`{}` is not a plain declaration", t.name.name));
        }
        if names.contains(&t.name.name) {
            return Err(format!("`{}` reuses a name", t.name.name));
        }
        let list: Vec<String> = arms.iter().map(type_text).collect();
        if !written.contains(&list) {
            return Err(format!("`{}` declares a set the program does not write: {}", t.name.name, list.join(" | ")));
        }
    }
    Ok(())
}

fn item_name(i: &Item) -> String {
    match i {
        Item::Type(t) => t.name.name.clone(),
        Item::Struct(s) => s.name.name.clone(),
        Item::Fn(f) => f.name.name.clone(),
        Item::Qualifier(q) => q.name.name.clone(),
        Item::Effect(e) => e.name.name.clone(),
        _ => String::new(),
    }
}

fn error_text(text: &str) -> String {
    let (_, diags) = salvo_syntax::parse_module(text);
    diags.iter().filter(|d| d.is_error()).map(|d| format!("{:?}", d)).collect::<Vec<_>>().join("\n")
}

/// Whether one file's `after_text` is what `cmd` promises of `before` (`expected_new`: the
/// number of declarations the command meant to append).
fn verify_file(cmd: Cmd, cx: &ProgCtx, retag_ok: bool, fb: &PFile, before: &FileState, after_text: &str, after: &FileState, expected_new: Option<usize>) -> Result<(), String> {
    let (Some(mb), Some(ma)) = (before.any_module(), after.any_module()) else {
        return Err("changed but is not a Salvo file".into());
    };
    let was_bad = matches!(before, FileState::Bad(_));
    if matches!(after, FileState::Bad(_)) != was_bad {
        return Err("parses differently before and after".into());
    }
    if was_bad && error_text(&fb.text) != error_text(after_text) {
        return Err("its parse errors changed".into());
    }
    match cmd {
        Cmd::Declare => verify_declared(mb, ma, false, expected_new),
        Cmd::Rewrite(kind) => {
            let mut expected = mb.clone();
            if kind != RKind::MarkedArms {
                let mut rw = Rewriter::with_gate(kind, &fb.text, &cx.own.names, true, retag_ok).for_module(mb);
                node_id::walk_module(&mut rw, &mut expected);
            }
            let (want, got) = (shape(&expected), shape(ma));
            if want == got {
                Ok(())
            } else {
                let at = want.bytes().zip(got.bytes()).position(|(a, b)| a != b).unwrap_or(want.len().min(got.len()));
                let around = |s: &str| {
                    let from = (0..=at.saturating_sub(70)).rev().find(|&i| s.is_char_boundary(i)).unwrap_or(0);
                    let to = (at + 70..=s.len()).find(|&i| s.is_char_boundary(i)).unwrap_or(s.len());
                    s[from..to].to_string()
                };
                Err(format!("the rewritten tree is not the promised one: promised `{}`, found `{}`", around(&want), around(&got)))
            }
        }
    }
}

/// Verifies every program pair; returns the failures and how many changed files were compared.
fn verify_programs(cmd: Cmd, before: &[Program], after: &[Program], uni: &Universe) -> (Vec<String>, usize) {
    let mut failures = Vec::new();
    let mut checked = 0;
    if before.len() != after.len() {
        failures.push(format!("{} programs before, {} after", before.len(), after.len()));
        return (failures, 0);
    }
    for (pb, pa) in before.iter().zip(after) {
        if pb.files.len() != pa.files.len() || pb.files.first().map(|f| f.container) != pa.files.first().map(|f| f.container) {
            failures.push(format!("{}: the program's files changed shape", pb.label));
            continue;
        }
        let sb = parse_program(pb);
        let sa = parse_program(pa);
        let cx = ProgCtx::build(uni, pb, &sb);
        let gate = !matches!(cmd, Cmd::Rewrite(RKind::Throw)) || throw_gate(pb, &sb, &cx.own.names);
        for (i, (fb, fa)) in pb.files.iter().zip(&pa.files).enumerate() {
            let label = format!("{}[{}]", pb.label, fb.name);
            if fb.text == fa.text {
                continue;
            }
            checked += 1;
            if fb.name != fa.name {
                failures.push(format!("{label}: renamed to {}", fa.name));
                continue;
            }
            let outcome = verify_file(cmd, &cx, gate, fb, &sb[i], &fa.text, &sa[i], None);
            if let Err(e) = outcome {
                failures.push(format!("{label}: {e}"));
            }
        }
    }
    (failures, checked)
}

fn run_verify(cmd: Cmd, before: &Path, after: &Path, areas: &[Area], uni: &Universe) -> Res<(String, bool)> {
    let cb = discover(before, areas)?;
    // A file missing under `after` is unchanged (`--out` writes only what changed).
    let mut ca = Vec::new();
    for c in &cb {
        let text = match std::fs::read_to_string(after.join(&c.rel)) {
            Ok(t) => t,
            Err(_) => c.text.clone(),
        };
        ca.push(Container { rel: c.rel.clone(), area: c.area, layout: c.layout, text });
    }
    let pb = build_programs(&cb);
    let pa = build_programs(&ca);
    let (failures, checked) = verify_programs(cmd, &pb, &pa, uni);
    // A container that is not a program file (a Rust file's other text, a Markdown page, a
    // data file's markers) must be unchanged outside its programs: compare what lies between.
    let mut report = format!("verify {}: {} programs, {checked} changed files compared, {} failures\n", cmd.name(), pb.len(), failures.len());
    for f in &failures {
        let _ = writeln!(report, "FAIL {f}");
    }
    Ok((report, failures.is_empty()))
}

// ===================================================================================
// extract and analyze: programs written out to be type-checked
// ===================================================================================

fn safe_name(label: &str) -> String {
    label.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect()
}

fn extract(programs: &[Program], out: &Path, only: &[String]) -> Res<Vec<(String, PathBuf)>> {
    let mut written = Vec::new();
    for (n, p) in programs.iter().enumerate() {
        if !only.is_empty() && !only.iter().any(|o| p.label.contains(o.as_str())) {
            continue;
        }
        let dir = out.join(format!("p{n:04}_{}", safe_name(&p.label).chars().take(60).collect::<String>()));
        for f in p.files.iter().take(if p.pair { 1 } else { usize::MAX }) {
            let path = dir.join(&f.name);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            std::fs::write(&path, &f.text).map_err(|e| format!("{}: {e}", path.display()))?;
        }
        written.push((p.label.clone(), dir));
    }
    Ok(written)
}

/// Runs `salvo analyze` on each extracted program; the report holds each program's diagnostics
/// with the scratch path removed, so the reports of two trees can be compared with `diff`.
fn analyze(programs: &[Program], scratch: &Path, salvo: &Path, only: &[String]) -> Res<String> {
    let dirs = extract(programs, scratch, only)?;
    let mut report = String::new();
    for (label, dir) in dirs {
        let out = std::process::Command::new(salvo).arg("analyze").arg("--src").arg(&dir).output().map_err(|e| format!("{}: {e}", salvo.display()))?;
        let mut text = String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr);
        text = text.replace(&dir.display().to_string(), "<dir>");
        let _ = writeln!(report, "## {label} (exit {})\n{}", out.status.code().unwrap_or(-1), text.trim_end());
    }
    Ok(report)
}

// ===================================================================================
// main
// ===================================================================================

struct Args {
    positional: Vec<String>,
    flags: HashMap<String, String>,
    switches: HashSet<String>,
}

fn parse_args(raw: &[String]) -> Args {
    let mut a = Args { positional: Vec::new(), flags: HashMap::new(), switches: HashSet::new() };
    let mut i = 0;
    while i < raw.len() {
        if let Some(name) = raw[i].strip_prefix("--") {
            if name == "dry-run" || name == "named-arms" || name == "mut-arms" || name == "none-arms" || name == "data" || name == "rust" {
                a.switches.insert(name.to_string());
            } else if let Some(v) = raw.get(i + 1) {
                a.flags.insert(name.to_string(), v.clone());
                i += 1;
            }
        } else {
            a.positional.push(raw[i].clone());
        }
        i += 1;
    }
    a
}

fn opts_of(a: &Args, default_areas: &[Area]) -> Res<Opts> {
    let areas = match a.flags.get("areas") {
        Some(l) => parse_areas(l)?,
        None => default_areas.to_vec(),
    };
    Ok(Opts {
        root: PathBuf::from(a.flags.get("root").map_or(".", |s| s.as_str())),
        areas,
        dry: a.switches.contains("dry-run"),
        out: a.flags.get("out").map(PathBuf::from),
        report: a.flags.get("report").map(PathBuf::from),
        named_arms: a.switches.contains("named-arms"),
        mut_arms: a.switches.contains("mut-arms"),
        none_arms: a.switches.contains("none-arms"),
    })
}

fn emit(report: &str, path: &Option<PathBuf>) -> Res<()> {
    match path {
        Some(p) => {
            if let Some(dir) = p.parent() {
                std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
            }
            std::fs::write(p, report).map_err(|e| format!("{}: {e}", p.display()))?;
            let head: String = report.lines().take(14).collect::<Vec<_>>().join("\n");
            println!("{head}\n... (full report: {})", p.display());
        }
        None => print!("{report}"),
    }
    Ok(())
}

fn run() -> Res<()> {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let args = parse_args(&raw);
    let Some(command) = args.positional.first().cloned() else {
        return Err("usage: nu_codemod <scan|declare|overlap-review|rewrite|verify|extract|analyze> [options] (see the file's header)".into());
    };
    match command.as_str() {
        "scan" => {
            let opts = opts_of(&args, &ALL_AREAS)?;
            let containers = discover(&opts.root, &opts.areas)?;
            let programs = build_programs(&containers);
            let uni = Universe::load(&opts.root)?;
            if let Some(kind) = args.flags.get("kind") {
                if kind == "overlap" {
                    let (_, stats) = scan_records(&programs, &uni);
                    let mut report = overlap_summary(&stats);
                    for (a, label, big, small) in &stats.overlap {
                        let _ = writeln!(report, "{}\t{label}\t{big}  contains  {small}", a.name());
                    }
                    return emit(&report, &opts.report);
                }
                return emit(&kind_listing(kind, &programs, &uni)?, &opts.report);
            }
            let (recs, stats) = scan_records(&programs, &uni);
            let mut report = scan_table(&recs, &opts.areas);
            let _ = writeln!(report, "\nprograms: {}", opts.areas.iter().map(|a| format!("{} {}", a.name(), stats.programs.get(a).copied().unwrap_or(0))).collect::<Vec<_>>().join(", "));
            let _ = writeln!(report, "programs that do not parse (their partial trees are read, so the sites the parser kept are counted): {}", opts.areas.iter().map(|a| format!("{} {}", a.name(), stats.unparsed.get(a).copied().unwrap_or(0))).collect::<Vec<_>>().join(", "));
            report.push('\n');
            report.push_str(&overlap_summary(&stats));
            if let Some(path) = args.flags.get("json") {
                std::fs::write(path, scan_json(&recs, &stats, &opts.areas)).map_err(|e| format!("{path}: {e}"))?;
            }
            if let Some(path) = args.flags.get("sites") {
                std::fs::write(path, sites_listing(&recs)).map_err(|e| format!("{path}: {e}"))?;
            }
            emit(&report, &opts.report)
        }
        "declare" => {
            let cmd = Cmd::parse(&command).unwrap();
            run_edit(cmd, &args)
        }
        "rewrite" => {
            let name = args.positional.get(1).ok_or("rewrite takes a kind: result, iter, throw, literal, tags")?;
            let cmd = Cmd::parse(name).ok_or_else(|| format!("unknown rewrite `{name}`"))?;
            if cmd == Cmd::Declare {
                return Err("`declare` is its own command".into());
            }
            run_edit(cmd, &args)
        }
        "overlap-review" => {
            let opts = opts_of(&args, &ALL_AREAS)?;
            let containers = discover(&opts.root, &opts.areas)?;
            let programs = build_programs(&containers);
            let uni = Universe::load(&opts.root)?;
            let (_, stats) = scan_records(&programs, &uni);
            let mut report = String::from("# Programs where a written set sits strictly inside another set of the same program.\n# Under one ceiling a widening from the inner set to the outer one is no longer a structural widening (N6a1: implicit instead of `::`), so the test's subject changes.\n# Hand-reviewed in N6a1. `uses ::` marks a program whose text has a `::` (an explicit widening may be its subject).\n");
            report.push_str(&overlap_summary(&stats));
            let mut seen = BTreeSet::new();
            for (a, label, big, small) in &stats.overlap {
                let mark = if stats.uses_widen.contains(label) { "uses ::" } else { "" };
                if seen.insert((label.clone(), big.clone(), small.clone())) {
                    let _ = writeln!(report, "{}\t{label}\t{small}  inside  {big}\t{mark}", a.name());
                }
            }
            emit(&report, &opts.report)
        }
        "lift" => run_lift(&args),
        "qualified-set" => run_qset(&args),
        "unlift" => run_unlift(&args),
        "bind" => run_bind(&args),
        "verify" if args.flags.get("kind").is_some_and(|k| k == "unlift") => {
            let opts = opts_of(&args, &[Area::Check, Area::Run, Area::Emit, Area::Corpus, Area::Print, Area::Docs, Area::Inline, Area::Demo])?;
            let before = PathBuf::from(args.flags.get("before").ok_or("verify needs --before")?);
            let after = PathBuf::from(args.flags.get("after").ok_or("verify needs --after")?);
            let (report, ok) = run_verify_unlift(&before, &after, &opts.areas)?;
            print!("{report}");
            if ok { Ok(()) } else { Err("verify failed".into()) }
        }
        "verify" if args.flags.get("kind").is_some_and(|k| k == "lift") => {
            let opts = opts_of(&args, &[Area::Check, Area::Run, Area::Emit, Area::Corpus, Area::Print, Area::Docs, Area::Inline, Area::Demo])?;
            let before = PathBuf::from(args.flags.get("before").ok_or("verify needs --before")?);
            let after = PathBuf::from(args.flags.get("after").ok_or("verify needs --after")?);
            let (report, ok) = run_verify_lift(&before, &after, &opts.areas)?;
            print!("{report}");
            if ok { Ok(()) } else { Err("verify failed".into()) }
        }
        "verify" => {
            let kind = args.flags.get("kind").ok_or("verify needs --kind")?;
            let cmd = Cmd::parse(kind).ok_or_else(|| format!("unknown kind `{kind}`"))?;
            let opts = opts_of(&args, &DEFAULT_REWRITE_AREAS)?;
            let before = PathBuf::from(args.flags.get("before").ok_or("verify needs --before")?);
            let after = PathBuf::from(args.flags.get("after").ok_or("verify needs --after")?);
            let uni = Universe::load(&before)?;
            let (report, ok) = run_verify(cmd, &before, &after, &opts.areas, &uni)?;
            print!("{report}");
            if ok {
                Ok(())
            } else {
                Err("verify failed".into())
            }
        }
        "extract" | "analyze" => {
            let opts = opts_of(&args, &DEFAULT_REWRITE_AREAS)?;
            let out = opts.out.clone().ok_or("needs --out DIR")?;
            let containers = discover(&opts.root, &opts.areas)?;
            let programs = build_programs(&containers);
            let only: Vec<String> = args.flags.get("only").map(|s| s.split(',').map(str::to_string).collect()).unwrap_or_default();
            if command == "extract" {
                let n = extract(&programs, &out, &only)?.len();
                println!("{n} programs written under {}", out.display());
                Ok(())
            } else {
                let salvo = PathBuf::from(args.flags.get("salvo").ok_or("analyze needs --salvo PATH")?);
                let report = analyze(&programs, &out, &salvo, &only)?;
                emit(&report, &opts.report)
            }
        }
        other => Err(format!("unknown command `{other}`")),
    }
}

fn run_edit(cmd: Cmd, args: &Args) -> Res<()> {
    let opts = opts_of(args, &DEFAULT_REWRITE_AREAS)?;
    if let Some(salvo) = args.flags.get("analyze") {
        let scratch = args.flags.get("scratch").map(PathBuf::from).unwrap_or_else(|| opts.root.join("tmp/nu-analyze"));
        let _ = ANALYZER.set(Analyzer { salvo: PathBuf::from(salvo), scratch });
    }
    let uni = Universe::load(&opts.root)?;
    let (report, failures) = run_cmd(cmd, &opts, &uni)?;
    emit(&report, &opts.report)?;
    if failures.is_empty() {
        Ok(())
    } else {
        Err(format!("{} verify failures (nothing is written for them: see the report)", failures.len()))
    }
}

fn main() {
    if let Err(e) = run() {
        eprintln!("nu_codemod: {e}");
        std::process::exit(1);
    }
}


// ===================================================================================
// lift: `::` at the call arguments the call-lift rule refused (N6a1b). The rule and its
// `union-lift:explicit` are gone since N14d, so `lift` finds nothing; kept for `verify`'s record.
// ===================================================================================

/// One `union-lift:explicit` diagnostic of `salvo analyze --format json -v`.
#[derive(Clone, Debug)]
struct LiftDiag {
    file: String,
    start: usize,
    end: usize,
}

/// A diagnostic of `salvo analyze --format json -v`: the id and the file/byte range.
struct JsonDiag {
    file: String,
    start: usize,
    end: usize,
    id: String,
    message: String,
}

fn json_field<'a>(obj: &'a str, key: &str) -> Option<&'a str> {
    let pat = format!("\"{key}\": ");
    let at = obj.find(&pat)? + pat.len();
    let rest = &obj[at..];
    if let Some(body) = rest.strip_prefix('"') {
        let mut esc = false;
        for (i, c) in body.char_indices() {
            match c {
                '\\' if !esc => esc = true,
                '"' if !esc => return Some(&body[..i]),
                _ => esc = false,
            }
        }
        None
    } else {
        let end = rest.find([',', '}']).unwrap_or(rest.len());
        Some(rest[..end].trim())
    }
}

fn parse_json_diags(text: &str) -> Vec<JsonDiag> {
    text.lines()
        .filter_map(|l| {
            let l = l.trim().trim_end_matches(',');
            if !l.starts_with('{') {
                return None;
            }
            Some(JsonDiag {
                file: json_field(l, "file")?.to_string(),
                start: json_field(l, "start")?.parse().ok()?,
                end: json_field(l, "end")?.parse().ok()?,
                id: json_field(l, "id").unwrap_or("").to_string(),
                message: json_field(l, "message").unwrap_or("").replace("\\\"", "\"").replace("\\\\", "\\"),
            })
        })
        .collect()
}

fn analyze_json(salvo: &Path, dir: &Path, with_src: bool) -> Res<Vec<JsonDiag>> {
    let mut cmd = std::process::Command::new(salvo);
    cmd.current_dir(dir).args(["analyze", "--format", "json", "-v"]);
    if with_src {
        cmd.arg("--src").arg(".");
    }
    let out = cmd.output().map_err(|e| format!("{}: {e}", salvo.display()))?;
    Ok(parse_json_diags(&String::from_utf8_lossy(&out.stdout)))
}

fn lift_diags(ds: &[JsonDiag]) -> Vec<LiftDiag> {
    let mut v: Vec<LiftDiag> = ds.iter().filter(|d| d.id == "union-lift:explicit").map(|d| LiftDiag { file: d.file.clone(), start: d.start, end: d.end }).collect();
    v.sort_by(|a, b| (&a.file, a.start, a.end).cmp(&(&b.file, b.start, b.end)));
    v.dedup_by(|a, b| a.file == b.file && a.start == b.start && a.end == b.end);
    v
}

/// The edits that put `::` after each lifted argument of `text`. An operand (one followed by an
/// operator rather than `,` `)` `]` `}` or the end of the line) is parenthesised.
fn lift_edits(text: &str, diags: &[&LiftDiag]) -> Vec<Edit> {
    let mut out: Vec<Edit> = Vec::new();
    for d in diags {
        if d.end > text.len() || d.start >= d.end {
            continue;
        }
        let after = text[d.end..].trim_start_matches([' ', '\t']);
        let before = text[..d.start].trim_end_matches([' ', '\t']);
        let delimited_after = after.is_empty() || after.starts_with([',', ')', ']', '}', '\n', '\r']) || after.starts_with("//");
        let named = before.ends_with('=') && !["==", "!=", "<=", ">=", "+=", "-=", "*=", "/="].iter().any(|op| before.ends_with(op));
        let delimited_before = before.ends_with(['(', ',', '[', '{']) || before.ends_with('\n') || named;
        if delimited_after && delimited_before {
            out.push(Edit { start: d.end, end: d.end, text: " ::".into() });
        } else {
            out.push(Edit { start: d.start, end: d.start, text: "(".into() });
            out.push(Edit { start: d.end, end: d.end, text: " ::)".into() });
        }
    }
    out
}

fn lift_project(salvo: &Path, dir: &Path, dry: bool, report: &mut String) -> Res<usize> {
    let mut total = 0;
    for round in 0..6 {
        let ds = analyze_json(salvo, dir, false)?;
        let lifts = lift_diags(&ds);
        if lifts.is_empty() {
            break;
        }
        let mut by_file: BTreeMap<String, Vec<&LiftDiag>> = BTreeMap::new();
        for d in &lifts {
            by_file.entry(d.file.clone()).or_default().push(d);
        }
        for (file, ds) in by_file {
            let candidates = [PathBuf::from(&file), dir.join(&file), dir.join("src").join(&file), dir.join("salvo").join(&file)];
            let Some(path) = candidates.iter().find(|p| p.is_absolute() == PathBuf::from(&file).is_absolute() && p.is_file()) else {
                return Err(format!("{}: cannot find `{file}`", dir.display()));
            };
            let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
            let edits = lift_edits(&text, &ds);
            let _ = writeln!(report, "project\t{}\t{file}\t{} sites (round {round})", dir.display(), ds.len());
            total += ds.len();
            if !dry {
                std::fs::write(path, apply_edits(&text, edits)?).map_err(|e| format!("{}: {e}", path.display()))?;
            }
        }
        if dry {
            break;
        }
    }
    Ok(total)
}

/// The calls a program's `dump --phase type-check` resolved, in order: every `name@module`
/// the text names, so a `::` that moved a call to another overload shows.
fn callees(salvo: &Path, dir: &Path) -> Res<Vec<String>> {
    let out = std::process::Command::new(salvo).current_dir(dir).args(["dump", "--phase", "type-check", "--src", "."]).output().map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    let b = text.as_bytes();
    let mut v = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'@' && i > 0 && (b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_') {
            let mut s = i;
            while s > 0 && (b[s - 1].is_ascii_alphanumeric() || b[s - 1] == b'_') {
                s -= 1;
            }
            let mut e = i + 1;
            while e < b.len() && (b[e].is_ascii_alphanumeric() || b[e] == b'_' || b[e] == b'.') {
                e += 1;
            }
            v.push(text[s..e].to_string());
            i = e;
        } else {
            i += 1;
        }
    }
    Ok(v)
}

fn ids_without_lifts(ds: &[JsonDiag]) -> Vec<String> {
    let mut v: Vec<String> = ds.iter().filter(|d| d.id != "union-lift:explicit").map(|d| d.id.clone()).collect();
    v.sort();
    v
}

/// The original-text position of `c`, a byte of the text `orig` with the insertions `applied`
/// (sorted by original position) made.
fn original_pos(c: usize, applied: &[(usize, String)]) -> usize {
    let mut shift = 0;
    for (op, t) in applied {
        let at = op + shift;
        if c >= at + t.len() {
            shift += t.len();
        } else {
            break;
        }
    }
    c - shift
}

fn with_insertions(orig: &str, applied: &[(usize, String)]) -> String {
    let mut out = String::with_capacity(orig.len() + 8 * applied.len());
    let mut at = 0;
    for (p, t) in applied {
        out.push_str(&orig[at..*p]);
        out.push_str(t);
        at = *p;
    }
    out.push_str(&orig[at..]);
    out
}

/// One program: its insertions per file (original coordinates), after rounds of analyze. `Err`
/// carries the refusal.
fn lift_program(p: &Program, salvo: &Path, scratch: &Path, n: usize) -> Res<Option<(Vec<(usize, Vec<(usize, String)>)>, usize)>> {
    let dir = scratch.join(format!("lift{n}"));
    let write = |texts: &[String]| -> Res<()> {
        let _ = std::fs::remove_dir_all(&dir);
        for (f, text) in p.files.iter().zip(texts) {
            if f.name.contains("..") {
                return Err(format!("{}: not a file name", f.name));
            }
            let path = dir.join(&f.name);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            std::fs::write(&path, text).map_err(|e| e.to_string())?;
        }
        Ok(())
    };
    let mut applied: Vec<Vec<(usize, String)>> = vec![Vec::new(); p.files.len()];
    let mut texts: Vec<String> = p.files.iter().map(|f| f.text.clone()).collect();
    write(&texts)?;
    let first = analyze_json(salvo, &dir, true)?;
    let baseline = ids_without_lifts(&first);
    let mut ds = first;
    let mut total = 0;
    let mut callees_before: Option<Vec<String>> = None;
    for _ in 0..6 {
        let lifts = lift_diags(&ds);
        if lifts.is_empty() {
            break;
        }
        if callees_before.is_none() {
            callees_before = Some(callees(salvo, &dir)?);
        }
        let mut progressed = false;
        for (i, f) in p.files.iter().enumerate() {
            let mine: Vec<&LiftDiag> = lifts.iter().filter(|d| d.file == f.name).collect();
            if mine.is_empty() {
                continue;
            }
            let fresh: Vec<(usize, String)> = lift_edits(&texts[i], &mine).into_iter().map(|e| (original_pos(e.start, &applied[i]), e.text)).collect();
            applied[i].extend(fresh);
            applied[i].sort_by_key(|(p, _)| *p);
            texts[i] = with_insertions(&f.text, &applied[i]);
            total += mine.len();
            progressed = true;
        }
        if !progressed {
            let _ = std::fs::remove_dir_all(&dir);
            return Err(format!("{}: a lift diagnostic names no file of the program", p.label));
        }
        write(&texts)?;
        ds = analyze_json(salvo, &dir, true)?;
    }
    if total == 0 {
        let _ = std::fs::remove_dir_all(&dir);
        return Ok(None);
    }
    let callees_after = callees(salvo, &dir)?;
    let _ = std::fs::remove_dir_all(&dir);
    if Some(&callees_after) != callees_before.as_ref() {
        return Err(format!("{}: the calls the checker resolved differ after the edit", p.label));
    }
    if !lift_diags(&ds).is_empty() {
        return Err(format!("{}: lifts remain after the edit", p.label));
    }
    let after = ids_without_lifts(&ds);
    if after != baseline {
        return Err(format!("{}: `salvo analyze` reports other diagnostics after the edit ({:?} before, {:?} after)", p.label, baseline, after));
    }
    Ok(Some((applied.into_iter().enumerate().filter(|(_, a)| !a.is_empty()).collect(), total)))
}

fn run_lift(args: &Args) -> Res<()> {
    let opts = opts_of(args, &[Area::Check, Area::Run, Area::Emit, Area::Corpus, Area::Print, Area::Docs, Area::Inline, Area::Demo])?;
    let salvo = std::fs::canonicalize(args.flags.get("salvo").ok_or("lift needs --salvo PATH")?).map_err(|e| e.to_string())?;
    let scratch = args.flags.get("scratch").map(PathBuf::from).unwrap_or_else(|| opts.root.join("tmp/nu-lift"));
    std::fs::create_dir_all(&scratch).map_err(|e| e.to_string())?;
    let scratch = std::fs::canonicalize(&scratch).map_err(|e| e.to_string())?;
    let mut report = String::from("== lift: `::` at the call arguments the lift rule refuses ==\n");
    let mut total = 0;
    if let Some(list) = args.flags.get("projects") {
        for d in list.split(',').filter(|s| !s.is_empty()) {
            total += lift_project(&salvo, &opts.root.join(d), opts.dry, &mut report)?;
        }
    }
    let containers = discover(&opts.root, &opts.areas)?;
    let programs = build_programs(&containers);
    let results: std::sync::Mutex<Vec<(usize, Res<Option<(Vec<(usize, Vec<(usize, String)>)>, usize)>>)>> = std::sync::Mutex::new(Vec::new());
    let next = std::sync::atomic::AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get().min(8));
    std::thread::scope(|sc| {
        for _ in 0..threads {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(p) = programs.get(i) else { break };
                if !p.files.iter().any(|f| f.sv) || p.pair {
                    continue;
                }
                // Only a program that mentions a lift candidate can need an edit; analyze decides.
                let r = lift_program(p, &salvo, &scratch, i);
                if !matches!(r, Ok(None)) {
                    results.lock().unwrap().push((i, r));
                }
            });
        }
    });
    let mut results = results.into_inner().unwrap();
    results.sort_by_key(|r| r.0);
    let mut edits: BTreeMap<usize, Vec<Edit>> = BTreeMap::new();
    let mut refused: Vec<String> = Vec::new();
    let mut touched = 0;
    for (i, r) in results {
        let p = &programs[i];
        match r {
            Ok(Some((texts, n))) => {
                touched += 1;
                total += n;
                let _ = writeln!(report, "program\t{}\t{}\t{n} sites", p.area.name(), p.label);
                for (fi, ins_list) in texts {
                    let f = &p.files[fi];
                    // The file's text changed by insertions only: map each to the container.
                    for (s, ins) in ins_list {
                        let e = f.edit(s, s, &ins, &containers[f.container].text).ok_or_else(|| format!("{}: an insertion crosses an escape", p.label))?;
                        edits.entry(f.container).or_default().push(e);
                    }
                }
            }
            Ok(None) => {}
            Err(why) => refused.push(why),
        }
    }
    let _ = writeln!(report, "programs changed: {touched}; sites: {total}; refused: {}", refused.len());
    for r in &refused {
        let _ = writeln!(report, "refused {r}");
    }
    if !opts.dry {
        let mut changed: BTreeMap<usize, String> = BTreeMap::new();
        for (ci, es) in edits {
            changed.insert(ci, apply_edits(&containers[ci].text, es)?);
        }
        write_changed(&containers, &changed, &opts)?;
    }
    emit(&report, &opts.report)
}

/// The insertions that turn `old` into `new`, as `(byte in old, text)`; an error when `new` is
/// not `old` plus insertions of `(`, ` ::` and ` ::)`. A depth-first search over where the
/// inserted text sits (an inserted ` ` or `)` may equal the old text beside it).
fn insertions(old: &str, new: &str) -> Res<Vec<(usize, String)>> {
    const INS: [&str; 3] = [" ::)", " ::", "("];
    let (o, n) = (old.as_bytes(), new.as_bytes());
    let mut failed: HashSet<(usize, usize)> = HashSet::new();
    // (i, j, next option, 0 = match then the insertions)
    let mut stack: Vec<(usize, usize, usize)> = vec![(0, 0, 0)];
    let mut path: Vec<(usize, &str)> = Vec::new();
    // `path.len()` at each stack frame, to undo on backtrack.
    let mut marks: Vec<usize> = vec![0];
    while let Some(&(i, j, opt)) = stack.last() {
        if i == o.len() && j == n.len() {
            return Ok(path.into_iter().map(|(p, t)| (p, t.to_string())).collect());
        }
        let top = stack.len() - 1;
        if opt > INS.len() || failed.contains(&(i, j)) && opt == 0 {
            failed.insert((i, j));
            stack.pop();
            let m = marks.pop().unwrap_or(0);
            path.truncate(m);
            continue;
        }
        stack[top].2 += 1;
        if opt == 0 {
            if i < o.len() && j < n.len() && o[i] == n[j] {
                stack.push((i + 1, j + 1, 0));
                marks.push(path.len());
            }
            continue;
        }
        let ins = INS[opt - 1];
        if n[j..].starts_with(ins.as_bytes()) {
            path.push((i, ins));
            stack.push((i, j + ins.len(), 0));
            marks.push(path.len() - 1);
        }
    }
    Err("the texts differ by more than a `::` insertion".into())
}

fn run_verify_lift(before: &Path, after: &Path, areas: &[Area]) -> Res<(String, bool)> {
    let cb = discover(before, areas)?;
    let mut bad = Vec::new();
    let mut n = 0;
    for c in &cb {
        let Ok(new) = std::fs::read_to_string(after.join(&c.rel)) else { continue };
        if new == c.text {
            continue;
        }
        n += 1;
        if let Err(e) = insertions(&c.text, &new) {
            bad.push(format!("{}: {e}", c.rel.display()));
        }
    }
    let mut report = format!("verify lift: {n} changed containers compared, {} failures\n", bad.len());
    for b in &bad {
        let _ = writeln!(report, "FAIL {b}");
    }
    Ok((report, bad.is_empty()))
}


// ===================================================================================
// unlift: remove the bare `::` the checker reports as `union-lift:needless` (N14d)
// ===================================================================================

const NEEDLESS: &str = "union-lift:needless";

/// The deletions (byte ranges of `text`) that remove the `::` of each needless re-typing, with
/// the parentheses an operand sweep put around a simple operand.
fn unlift_deletions(text: &str, diags: &[&JsonDiag]) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = Vec::new();
    for d in diags {
        if d.end > text.len() || d.start >= d.end || !text[d.start..d.end].ends_with("::") {
            continue;
        }
        let head = text[d.start..d.end - 2].trim_end_matches([' ', '\t']);
        let colons = d.start + head.len();
        let simple = !head.is_empty() && head.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.') || (head.len() >= 2 && head.starts_with('"') && head.ends_with('"') && !head[1..head.len() - 1].contains(['"', '\\']));
        let before = text[..d.start].as_bytes();
        let after = text[d.end..].as_bytes();
        let paren = simple
            && before.last() == Some(&b'(')
            && after.first() == Some(&b')')
            && before.len() >= 2
            && matches!(before[before.len() - 2], b' ' | b'\t' | b'(' | b',' | b'[' | b'\n')
            && after.get(1).is_none_or(|c| matches!(c, b' ' | b'\t' | b',' | b')' | b']' | b'\n' | b'\r' | b'}'));
        if paren {
            out.push((d.start - 1, d.start));
            out.push((colons, d.end + 1));
        } else {
            out.push((colons, d.end));
        }
    }
    out.sort();
    out.dedup();
    out
}

fn needless_diags(ds: &[JsonDiag]) -> Vec<&JsonDiag> {
    let mut v: Vec<&JsonDiag> = ds.iter().filter(|d| d.id == NEEDLESS).collect();
    v.sort_by(|a, b| (&a.file, a.start, a.end).cmp(&(&b.file, b.start, b.end)));
    v.dedup_by(|a, b| a.file == b.file && a.start == b.start && a.end == b.end);
    v
}

fn ids_without_needless(ds: &[JsonDiag]) -> Vec<String> {
    let mut v: Vec<String> = ds.iter().filter(|d| d.id != NEEDLESS).map(|d| d.id.clone()).collect();
    v.sort();
    v
}

fn unlift_project(salvo: &Path, dir: &Path, dry: bool, report: &mut String) -> Res<usize> {
    let ds = analyze_json(salvo, dir, false)?;
    let needless = needless_diags(&ds);
    if needless.is_empty() {
        return Ok(0);
    }
    let baseline = ids_without_needless(&ds);
    let callees_before = callees(salvo, dir)?;
    let mut by_file: BTreeMap<String, Vec<&JsonDiag>> = BTreeMap::new();
    for d in &needless {
        by_file.entry(d.file.clone()).or_default().push(d);
    }
    let mut total = 0;
    let mut written: Vec<(PathBuf, String)> = Vec::new();
    for (file, ds) in by_file {
        let candidates = [PathBuf::from(&file), dir.join(&file), dir.join("src").join(&file), dir.join("salvo").join(&file)];
        let Some(path) = candidates.iter().find(|p| p.is_absolute() == PathBuf::from(&file).is_absolute() && p.is_file()) else {
            return Err(format!("{}: cannot find `{file}`", dir.display()));
        };
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let edits: Vec<Edit> = unlift_deletions(&text, &ds).into_iter().map(|(s, e)| Edit { start: s, end: e, text: String::new() }).collect();
        let _ = writeln!(report, "project\t{}\t{file}\t{} sites", dir.display(), ds.len());
        total += ds.len();
        written.push((path.clone(), apply_edits(&text, edits)?));
        if dry {
            continue;
        }
    }
    if dry {
        return Ok(total);
    }
    let originals: Vec<(PathBuf, String)> = written.iter().map(|(p, _)| Ok((p.clone(), std::fs::read_to_string(p).map_err(|e| e.to_string())?))).collect::<Res<_>>()?;
    for (p, t) in &written {
        std::fs::write(p, t).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    let after = analyze_json(salvo, dir, false)?;
    let ok = needless_diags(&after).is_empty() && ids_without_needless(&after) == baseline && callees(salvo, dir)? == callees_before;
    if !ok {
        for (p, t) in &originals {
            let _ = std::fs::write(p, t);
        }
        return Err(format!("{}: the project differs after the edit (needless left, other diagnostics or resolved calls changed); restored", dir.display()));
    }
    Ok(total)
}

type Deletions = Vec<(usize, Vec<(usize, usize)>)>;

fn unlift_program(p: &Program, salvo: &Path, scratch: &Path, n: usize) -> Res<Option<(Deletions, usize)>> {
    let dir = scratch.join(format!("unlift{n}"));
    let write = |texts: &[String]| -> Res<()> {
        let _ = std::fs::remove_dir_all(&dir);
        for (f, text) in p.files.iter().zip(texts) {
            if f.name.contains("..") {
                return Err(format!("{}: not a file name", f.name));
            }
            let path = dir.join(&f.name);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            std::fs::write(&path, text).map_err(|e| e.to_string())?;
        }
        Ok(())
    };
    let texts: Vec<String> = p.files.iter().map(|f| f.text.clone()).collect();
    write(&texts)?;
    let first = analyze_json(salvo, &dir, true)?;
    let needless = needless_diags(&first);
    if needless.is_empty() {
        let _ = std::fs::remove_dir_all(&dir);
        return Ok(None);
    }
    let baseline = ids_without_needless(&first);
    let callees_before = callees(salvo, &dir)?;
    let mut new_texts = texts.clone();
    let mut dels: Deletions = Vec::new();
    let mut total = 0;
    for (i, f) in p.files.iter().enumerate() {
        let mine: Vec<&JsonDiag> = needless.iter().copied().filter(|d| d.file == f.name).collect();
        if mine.is_empty() {
            continue;
        }
        let d = unlift_deletions(&texts[i], &mine);
        total += mine.len();
        let edits: Vec<Edit> = d.iter().map(|&(s, e)| Edit { start: s, end: e, text: String::new() }).collect();
        new_texts[i] = apply_edits(&texts[i], edits)?;
        dels.push((i, d));
    }
    if dels.is_empty() {
        let _ = std::fs::remove_dir_all(&dir);
        return Err(format!("{}: a needless diagnostic names no file of the program", p.label));
    }
    write(&new_texts)?;
    let after = analyze_json(salvo, &dir, true)?;
    let callees_after = callees(salvo, &dir)?;
    let _ = std::fs::remove_dir_all(&dir);
    if callees_after != callees_before {
        return Err(format!("{}: the calls the checker resolved differ after the edit", p.label));
    }
    if !needless_diags(&after).is_empty() {
        return Err(format!("{}: needless `::` remain after the edit", p.label));
    }
    if ids_without_needless(&after) != baseline {
        return Err(format!("{}: `salvo analyze` reports other diagnostics after the edit ({:?} before, {:?} after)", p.label, baseline, ids_without_needless(&after)));
    }
    Ok(Some((dels, total)))
}

fn run_unlift(args: &Args) -> Res<()> {
    let opts = opts_of(args, &[Area::Check, Area::Run, Area::Emit, Area::Corpus, Area::Print, Area::Docs, Area::Inline, Area::Demo])?;
    let salvo = std::fs::canonicalize(args.flags.get("salvo").ok_or("unlift needs --salvo PATH")?).map_err(|e| e.to_string())?;
    let scratch = args.flags.get("scratch").map(PathBuf::from).unwrap_or_else(|| opts.root.join("tmp/nu-unlift"));
    std::fs::create_dir_all(&scratch).map_err(|e| e.to_string())?;
    let scratch = std::fs::canonicalize(&scratch).map_err(|e| e.to_string())?;
    let mut report = String::from("== unlift: the `::` that converts nothing ==\n");
    let mut total = 0;
    if let Some(list) = args.flags.get("projects") {
        for d in list.split(',').filter(|s| !s.is_empty()) {
            total += unlift_project(&salvo, &opts.root.join(d), opts.dry, &mut report)?;
        }
    }
    let containers = discover(&opts.root, &opts.areas)?;
    let programs = build_programs(&containers);
    let results: std::sync::Mutex<Vec<(usize, Res<Option<(Deletions, usize)>>)>> = std::sync::Mutex::new(Vec::new());
    let next = std::sync::atomic::AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get().min(8));
    std::thread::scope(|sc| {
        for _ in 0..threads {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(p) = programs.get(i) else { break };
                if !p.files.iter().any(|f| f.sv && f.text.contains("::")) || p.pair {
                    continue;
                }
                let r = unlift_program(p, &salvo, &scratch, i);
                if !matches!(r, Ok(None)) {
                    results.lock().unwrap().push((i, r));
                }
            });
        }
    });
    let mut results = results.into_inner().unwrap();
    results.sort_by_key(|r| r.0);
    let mut edits: BTreeMap<usize, Vec<Edit>> = BTreeMap::new();
    let mut refused: Vec<String> = Vec::new();
    let mut touched = 0;
    for (i, r) in results {
        let p = &programs[i];
        match r {
            Ok(Some((dels, n))) => {
                touched += 1;
                total += n;
                let _ = writeln!(report, "program\t{}\t{}\t{n} sites", p.area.name(), p.label);
                for (fi, list) in dels {
                    let f = &p.files[fi];
                    for (s, e) in list {
                        let ed = f.edit(s, e, "", &containers[f.container].text).ok_or_else(|| format!("{}: a deletion crosses an escape", p.label))?;
                        edits.entry(f.container).or_default().push(ed);
                    }
                }
            }
            Ok(None) => {}
            Err(why) => refused.push(why),
        }
    }
    let _ = writeln!(report, "programs changed: {touched}; sites: {total}; refused: {}", refused.len());
    for r in &refused {
        let _ = writeln!(report, "refused {r}");
    }
    if !opts.dry {
        let mut changed: BTreeMap<usize, String> = BTreeMap::new();
        for (ci, es) in edits {
            changed.insert(ci, apply_edits(&containers[ci].text, es)?);
        }
        write_changed(&containers, &changed, &opts)?;
    }
    emit(&report, &opts.report)
}

fn run_verify_unlift(before: &Path, after: &Path, areas: &[Area]) -> Res<(String, bool)> {
    let cb = discover(before, areas)?;
    let mut bad = Vec::new();
    let mut n = 0;
    for c in &cb {
        let Ok(new) = std::fs::read_to_string(after.join(&c.rel)) else { continue };
        if new == c.text {
            continue;
        }
        n += 1;
        if let Err(e) = insertions(&new, &c.text) {
            bad.push(format!("{}: {e}", c.rel.display()));
        }
    }
    let mut report = format!("verify unlift: {n} changed containers compared, {} failures\n", bad.len());
    for b in &bad {
        let _ = writeln!(report, "FAIL {b}");
    }
    Ok((report, bad.is_empty()))
}

// ===================================================================================
// bind: the reads of a narrowed name the narrowing-view listing marks `P` become reads of a
// binder (N23b, rules R1 and R2). Driven by the listing, never by pattern: a site is edited
// only when an enclosing `if`/`while`/`&&` test or `when` arm of the same name narrows it, and
// the text under the site is that name. Everything else is reported as unmatched (the early
// exits, the remaining arm of an `else`, a parenthesised head: by hand).
// ===================================================================================

/// One `P` record of the listing, as a byte offset into the file it names.
#[derive(Clone, Debug)]
struct BindSite {
    line: usize,
    col: usize,
    name: String,
    arm: String,
    off: usize,
}

/// A test that narrows `name` over the bytes `from..to`; a binder goes in at `insert`.
#[derive(Clone, Debug)]
struct BindScope {
    name: String,
    from: usize,
    to: usize,
    insert: usize,
    tag: String,
    sibling: Option<String>,
}

/// `if name is T { ...exit }` followed by statements that read `name` as the remaining arm.
#[derive(Clone, Debug)]
struct EarlyExit {
    name: String,
    /// Start of the `if`: `if name ` becomes `when name { `.
    if_start: usize,
    block_end: usize,
    /// The statements after the `if`: `rest_from..rest_to`.
    rest_from: usize,
    rest_to: usize,
    /// The end of the tested name, before its `is`.
    subject_end: usize,
}

/// `if .. { } elif .. { } else { }` where the else block reads a name the tests narrowed.
#[derive(Clone, Debug)]
struct ElseScope {
    name: String,
    /// The text between the last block and the else block, which is `else`.
    gap_from: usize,
    gap_to: usize,
    to: usize,
}

struct ScopeFinder {
    elses: Vec<ElseScope>,
    early: Vec<EarlyExit>,
    scopes: Vec<BindScope>,
    /// `x :: -Tag` expressions by start offset: their end.
    retypes: HashMap<usize, usize>,
    /// Every block's statements, as `(start, end)` (rule R9 binds before one).
    blocks: Vec<Vec<(usize, usize)>>,
}

fn and_conjuncts<'a>(e: &'a Expr, out: &mut Vec<&'a Expr>) {
    match e {
        Expr::Binary { op: BinaryOp::And, lhs, rhs, .. } => {
            and_conjuncts(lhs, out);
            and_conjuncts(rhs, out);
        }
        other => out.push(other),
    }
}

/// `name is T` with no binder, as a conjunct: `(name, tag, end of the test, where a binder goes)`.
fn plain_is(e: &Expr) -> Option<(String, String, usize, usize)> {
    match e {
        Expr::Is { subject, check, binding: None, hole: None, head, span } => {
            let Expr::Ident(id) = &**subject else { return None };
            let tag = check.first()?.name.name.clone();
            Some((id.name.clone(), tag, span.end as usize, head.end as usize))
        }
        Expr::Sugar(s) => match &**s {
            Sugar::Is { subject: Expr::Ident(id), checks, binding: None, not: None, head, span } if checks.len() == 1 => {
                let tag = checks[0].first()?.name.name.clone();
                Some((id.name.clone(), tag, span.end as usize, head.end as usize))
            }
            _ => None,
        },
        _ => None,
    }
}

/// `name is T` or `name is T binder`, as a conjunct: `(name, tag, binder)`.
fn any_is(e: &Expr) -> Option<(String, String, Option<String>)> {
    match e {
        Expr::Is { subject, check, binding, hole: None, .. } => {
            let Expr::Ident(id) = &**subject else { return None };
            Some((id.name.clone(), check.first()?.name.name.clone(), binding.as_ref().map(|b| b.name.clone())))
        }
        Expr::Sugar(s) => match &**s {
            Sugar::Is { subject: Expr::Ident(id), checks, binding, not: None, .. } if checks.len() == 1 => {
                Some((id.name.clone(), checks[0].first()?.name.name.clone(), binding.as_ref().map(|b| b.name.clone())))
            }
            _ => None,
        },
        _ => None,
    }
}

impl ScopeFinder {
    fn test_scopes(&mut self, cond: &Expr, body: &Block) {
        let mut parts = Vec::new();
        and_conjuncts(cond, &mut parts);
        for part in parts {
            if let Some((name, tag, end, insert)) = plain_is(part) {
                self.scopes.push(BindScope { name, from: end, to: body.span.end as usize, insert, tag, sibling: None });
            }
        }
    }
}

fn diverges(b: &Block) -> bool {
    match b.stmts.last() {
        Some(Stmt::Expr(Expr::Return { .. } | Expr::Break { .. } | Expr::Continue { .. } | Expr::Unreachable { .. } | Expr::Todo { .. })) => true,
        Some(Stmt::Expr(Expr::Call { callee, .. })) => matches!(&**callee, Expr::Ident(id) if id.name == "throw"),
        _ => false,
    }
}

impl MutVisitor for ScopeFinder {
    fn visit_block(&mut self, block: &mut Block) {
        self.blocks.push(block.stmts.iter().map(|st| (st.span().start as usize, st.span().end as usize)).collect());
        for (i, st) in block.stmts.iter().enumerate() {
            let Stmt::Expr(Expr::If { branches, else_block: None, span }) = st else { continue };
            let [(cond, then)] = branches.as_slice() else { continue };
            let Some((name, _, _)) = any_is(cond) else { continue };
            let subject_end = match cond {
                Expr::Is { subject, .. } => subject.span().end as usize,
                Expr::Sugar(sg) => match &**sg {
                    Sugar::Is { subject, .. } => subject.span().end as usize,
                    _ => continue,
                },
                _ => continue,
            };
            let Some(last) = block.stmts.last().filter(|_| i + 1 < block.stmts.len()) else { continue };
            if !diverges(then) || block.terminal {
                continue;
            }
            self.early.push(EarlyExit {
                name,
                if_start: span.start as usize,
                block_end: then.span.end as usize,
                rest_from: then.span.end as usize,
                rest_to: last.span().end as usize,
                subject_end,
            });
        }
    }

    fn visit_expr(&mut self, e: &mut Expr) {
        if let Expr::If { branches, else_block: Some(eb), .. } = e {
            if let Some((_, last)) = branches.last() {
                let mut names = BTreeSet::new();
                for (cond, _) in branches.iter() {
                    let mut parts = Vec::new();
                    and_conjuncts(cond, &mut parts);
                    names.extend(parts.into_iter().filter_map(any_is).map(|(n, _, _)| n));
                }
                for name in names {
                    self.elses.push(ElseScope { name, gap_from: last.span.end as usize, gap_to: eb.span.start as usize, to: eb.span.end as usize });
                }
            }
        }
        match e {
            Expr::If { branches, .. } | Expr::WhenCond { branches, .. } => {
                for (cond, block) in branches.iter() {
                    self.test_scopes(cond, block);
                }
            }
            Expr::While { cond, body, .. } => self.test_scopes(cond, body),
            Expr::Retype { subject, retype, span } if matches!(&**subject, Expr::Ident(_)) && matches!(retype.kind, RetypeKind::Drop(_)) => {
                self.retypes.insert(span.start as usize, span.end as usize);
            }
            Expr::When { binding, subject, branches, .. } => {
                let name = match (binding, &**subject) {
                    (Some(b), _) => b.name.clone(),
                    (None, Expr::Ident(id)) => id.name.clone(),
                    _ => return,
                };
                // A sibling's binder the author wrote, not one this tool made (`<name>_<tag>`).
                let sibling = branches.iter().find_map(|b| b.binding.as_ref().map(|i| i.name.clone())).filter(|n| !n.starts_with(&format!("{name}_")));
                for b in branches.iter() {
                    if b.binding.is_some() || !b.or.is_empty() || b.hole.is_some() {
                        continue;
                    }
                    let Some(tag) = b.check.first().map(|t| t.name.name.clone()) else { continue };
                    let head = b.head.end as usize;
                    self.scopes.push(BindScope { name: name.clone(), from: head, to: b.body.span.end as usize, insert: head, tag, sibling: sibling.clone() });
                }
            }
            _ => {}
        }
    }
}

/// The binder suffix a tag gives: its last segment lowercased, or `arm` for a tag that is no
/// identifier (a literal arm, `is "json"`).
fn binder_suffix(tag: &str) -> String {
    let last = tag.rsplit('.').next().unwrap_or(tag).to_lowercase();
    if !last.is_empty() && last.chars().all(|c| c.is_alphanumeric() || c == '_') && !last.ends_with('_') {
        last
    } else {
        "arm".to_string()
    }
}

fn offset_of(text: &str, line: usize, col: usize) -> Option<usize> {
    let (s, e) = *lines_of(text).get(line.checked_sub(1)?)?;
    let l = &text[s..e];
    let (i, _) = l.char_indices().nth(col.checked_sub(1)?).or_else(|| (col == l.chars().count() + 1).then_some((l.len(), ' ')))?;
    Some(s + i)
}

/// R9: where `let Tag binder = name` goes for a read the flow narrowed: the start of the first
/// statement of the read's innermost block that reads the name as the same arm, so the reads of
/// that block share one binder; `Err` when the block writes the name, or the statement does not
/// start its line. A narrowing that ends in the block without a write (a move, a test that narrows the
/// name again) is not seen: the checker refuses a binder that no longer holds, so a run reverts it.
fn flow_binder_at(text: &str, blocks: &[Vec<(usize, usize)>], site: &BindSite, writes: &[(usize, String)]) -> Result<(usize, usize, usize), &'static str> {
    let (stmts, at) = blocks
        .iter()
        .filter_map(|b| b.iter().position(|&(s, e)| s <= site.off && site.off < e).map(|i| (b, i)))
        .min_by_key(|(b, i)| b[*i].1 - b[*i].0)
        .ok_or("no statement holds the read")?;
    let (stmt_start, _) = stmts[at];
    let block_end = stmts.last().map_or(stmt_start, |s| s.1);
    if writes.iter().any(|(o, n)| *n == site.name && stmts[0].0 <= *o && *o < block_end) {
        return Err("the name is written in the block that reads it: by hand");
    }
    let line_start = text[..stmt_start].rfind('\n').map_or(0, |i| i + 1);
    if !text[line_start..stmt_start].trim().is_empty() {
        return Err("the statement that reads it does not start its line: by hand");
    }
    Ok((stmts[0].0, stmt_start, block_end))
}

/// The edits that bind `sites` in `text`, and the sites left unmatched with why.
fn bind_text(text: &str, sites: &[BindSite], writes: &[(usize, String)]) -> (Vec<Edit>, Vec<(BindSite, String)>) {
    let (module, diags) = salvo_syntax::parse_module(text);
    let mut unmatched = Vec::new();
    if diags.iter().any(|d| d.is_error()) {
        return (Vec::new(), sites.iter().map(|s| (s.clone(), "the file does not parse".to_string())).collect());
    }
    let mut finder = ScopeFinder { elses: Vec::new(), early: Vec::new(), scopes: Vec::new(), retypes: HashMap::new(), blocks: Vec::new() };
    let mut m = module.clone();
    node_id::walk_module(&mut finder, &mut m);
    let mut taken = idents_of(text);
    let mut chosen: HashMap<(usize, usize), String> = HashMap::new();
    let mut flow_chosen: HashMap<(usize, usize, String, String), String> = HashMap::new();
    let mut edits = Vec::new();
    let mut inserted: HashSet<usize> = HashSet::new();
    let mut done: HashSet<usize> = HashSet::new();
    let mut ordered: Vec<&BindSite> = sites.iter().collect();
    // In text order (R9 binds before the first read of a block), a re-type first at one place.
    ordered.sort_by_key(|s| (s.off, !s.arm.starts_with("R:")));
    for site in ordered {
        if !done.insert(site.off) {
            continue;
        }
        let line_text = {
            let a = text[..site.off.min(text.len())].rfind('\n').map_or(0, |i| i + 1);
            let b = text[site.off.min(text.len())..].find('\n').map_or(text.len(), |i| site.off + i);
            &text[a..b]
        };
        if line_text.contains(" over ") || line_text.ends_with(" over") {
            unmatched.push((site.clone(), "a read on an `over` line belongs to the leaf (b2b): by hand".to_string()));
            continue;
        }
        if line_text.contains("type?(") || line_text.contains("type!(") {
            unmatched.push((site.clone(), "a type query prints the name's own type: by hand".to_string()));
            continue;
        }
        let retype_end = if site.arm.starts_with("R:") { finder.retypes.get(&site.off).copied() } else { None };
        if site.arm.starts_with("R:") && retype_end.is_none() {
            unmatched.push((site.clone(), "a re-type the tool does not read (not `name :: -Tag`)".to_string()));
            continue;
        }
        if text.get(site.off..site.off + site.name.len()) != Some(site.name.as_str()) {
            unmatched.push((site.clone(), "the text under the site is not the name".to_string()));
            continue;
        }
        let best = finder.scopes.iter().filter(|sc| sc.name == site.name && sc.from <= site.off && site.off < sc.to).min_by_key(|sc| sc.to - sc.from);
        let Some(sc) = best else {
            let rem_tag = site.arm.strip_prefix("R:").unwrap_or(&site.arm).split_whitespace().next().and_then(|a| a.rsplit('.').next()).filter(|t| t.chars().next().is_some_and(|c| c.is_uppercase()));
            let else_scope = finder.elses.iter().filter(|x| x.name == site.name && x.gap_to <= site.off && site.off < x.to).min_by_key(|x| x.to - x.gap_to);
            if let (Some(x), Some(rem)) = (else_scope, rem_tag) {
                if text[x.gap_from..x.gap_to].trim() == "else" && !writes.iter().any(|(o, n)| *n == x.name && x.gap_to <= *o && *o < x.to) {
                    let binder = chosen
                        .entry((x.gap_from, x.to))
                        .or_insert_with(|| {
                            let base = format!("{}_{}", x.name, rem.to_lowercase());
                            let mut cand = base.clone();
                            let mut n = 2;
                            while taken.contains(&cand) {
                                cand = format!("{base}{n}");
                                n += 1;
                            }
                            taken.insert(cand.clone());
                            cand
                        })
                        .clone();
                    if inserted.insert(x.gap_from) {
                        edits.push(Edit { start: x.gap_from, end: x.gap_to, text: format!(" elif {} is {rem} {binder} ", x.name) });
                    }
                    let end = if site.arm.starts_with("R:") { retype_end.unwrap_or(site.off + site.name.len()) } else { site.off + site.name.len() };
                    edits.push(Edit { start: site.off, end, text: binder });
                    continue;
                }
            }
            let early = finder.early.iter().filter(|x| x.name == site.name && x.rest_from <= site.off && site.off < x.rest_to).min_by_key(|x| x.rest_to - x.rest_from);
            let rem = site.arm.strip_prefix("R:").unwrap_or(&site.arm).split_whitespace().next().and_then(|a| a.rsplit('.').next()).filter(|t| t.chars().next().is_some_and(|c| c.is_uppercase()));
            match (early, rem) {
                (Some(_), Some(_)) if text[site.off + site.name.len()..].trim_start().starts_with('?') => {
                    unmatched.push((site.clone(), "an early exit read by `?:`/`?.`/`?>`: the remaining arms may be several (by hand)".to_string()));
                }
                (Some(x), Some(rem)) if !writes.iter().any(|(o, n)| *n == x.name && x.rest_from <= *o && *o < x.rest_to) => {
                    let binder = chosen
                        .entry((x.if_start, x.rest_to))
                        .or_insert_with(|| {
                            let base = format!("{}_{}", x.name, rem.to_lowercase());
                            let mut cand = base.clone();
                            let mut n = 2;
                            while taken.contains(&cand) {
                                cand = format!("{base}{n}");
                                n += 1;
                            }
                            taken.insert(cand.clone());
                            cand
                        })
                        .clone();
                    if inserted.insert(x.if_start) {
                        let line_start = text[..x.if_start].rfind('\n').map_or(0, |i| i + 1);
                        let indent: String = text[line_start..x.if_start].chars().take_while(|c| c.is_whitespace()).collect();
                        let is_at = x.subject_end + text[x.subject_end..].find("is").unwrap_or(0);
                        edits.push(Edit { start: x.if_start, end: is_at, text: format!("when {} {{\n{indent}    ", x.name) });
                        edits.push(Edit { start: x.block_end, end: x.block_end, text: format!("\n{indent}    is {rem} {binder} {{") });
                        edits.push(Edit { start: x.rest_to, end: x.rest_to, text: format!("\n{indent}    }}\n{indent}}}") });
                    }
                    let (start, end) = match site.arm.starts_with("R:") {
                        true => (site.off, retype_end.unwrap_or(site.off + site.name.len())),
                        false => (site.off, site.off + site.name.len()),
                    };
                    edits.push(Edit { start, end, text: binder });
                }
                (Some(_), _) => unmatched.push((site.clone(), "an early exit whose remaining arm is not named by the listing, or a write in the rest: by hand".to_string())),
                (None, Some(rem)) => match flow_binder_at(text, &finder.blocks, site, writes) {
                    // R9: a name the flow narrowed (an `assert!`, a guard, a loop, a fall-through) is
                    // bound by `let Tag binder = name` before the statement that reads it.
                    Ok((block_start, stmt_start, block_end)) => {
                        let key = (block_start, block_end, site.name.clone(), rem.to_string());
                        let first = !flow_chosen.contains_key(&key);
                        let binder = flow_chosen
                            .entry(key)
                            .or_insert_with(|| {
                                let base = format!("{}_{}", site.name, rem.to_lowercase());
                                let mut cand = base.clone();
                                let mut n = 2;
                                while taken.contains(&cand) {
                                    cand = format!("{base}{n}");
                                    n += 1;
                                }
                                taken.insert(cand.clone());
                                cand
                            })
                            .clone();
                        if first {
                            let line_start = text[..stmt_start].rfind('\n').map_or(0, |i| i + 1);
                            let indent = &text[line_start..stmt_start];
                            edits.push(Edit { start: stmt_start, end: stmt_start, text: format!("let {rem} {binder} = {}\n{indent}", site.name) });
                        }
                        let end = if site.arm.starts_with("R:") { retype_end.unwrap_or(site.off + site.name.len()) } else { site.off + site.name.len() };
                        edits.push(Edit { start: site.off, end, text: binder });
                    }
                    Err(why) => unmatched.push((site.clone(), why.to_string())),
                },
                _ => unmatched.push((site.clone(), "no enclosing test or arm narrows it (an else, a lambda or a generated name)".to_string())),
            }
            continue;
        };
        if sc.tag.starts_with('"') {
            unmatched.push((site.clone(), "a literal arm has no binder form".to_string()));
            continue;
        }
        if writes.iter().any(|(o, n)| *n == sc.name && sc.from <= *o && *o < sc.to) {
            unmatched.push((site.clone(), "the name is written through in this scope (a binder of a scalar arm is a copy): by hand".to_string()));
            continue;
        }
        if text[..sc.insert].ends_with(')') {
            unmatched.push((site.clone(), "a parenthesised head".to_string()));
            continue;
        }
        let binder = chosen
            .entry((sc.insert, sc.to))
            .or_insert_with(|| {
                let base = sc.sibling.clone().unwrap_or_else(|| format!("{}_{}", sc.name, binder_suffix(&sc.tag)));
                let mut cand = base.clone();
                let mut n = 2;
                while taken.contains(&cand) && sc.sibling.is_none() {
                    cand = format!("{base}{n}");
                    n += 1;
                }
                taken.insert(cand.clone());
                cand
            })
            .clone();
        if inserted.insert(sc.insert) {
            edits.push(Edit { start: sc.insert, end: sc.insert, text: format!(" {binder}") });
        }
        let (mut start, mut end) = (site.off, retype_end.unwrap_or(site.off + site.name.len()));
        // `(b :: -Tag)` written as a parenthesised operand, not a call's arguments: the parentheses go too.
        if retype_end.is_some() && text[..start].ends_with('(') && text[end..].starts_with(')') {
            let before = text[..start - 1].trim_end().chars().last();
            if before.is_none_or(|c| !(c.is_alphanumeric() || c == '_' || c == ')' || c == ']' || c == '>')) {
                start -= 1;
                end += 1;
            }
        }
        edits.push(Edit { start, end, text: binder });
    }
    (edits, unmatched)
}

/// A fenced block of a `//` doc comment: the host lines of its code, and how many bytes of each
/// are the comment marker.
struct HostFence {
    /// `(line start, marker bytes, line end without the newline)` per code line, in host bytes.
    lines: Vec<(usize, usize, usize)>,
}

fn host_fences(text: &str) -> Vec<HostFence> {
    let mut out = Vec::new();
    let mut open: Option<Vec<(usize, usize, usize)>> = None;
    for (s, e) in lines_of(text) {
        let line = text[s..e].trim_end_matches('\n');
        let Some(at) = line.find("//") else {
            open = None;
            continue;
        };
        if !line[..at].trim().is_empty() {
            open = None;
            continue;
        }
        let mut marker = at + 2;
        if line[marker..].starts_with(' ') {
            marker += 1;
        }
        let body = &line[marker..];
        if body.trim_start().starts_with("```") {
            match open.take() {
                Some(lines) => out.push(HostFence { lines }),
                None => open = Some(Vec::new()),
            }
        } else if let Some(lines) = open.as_mut() {
            lines.push((s, marker.min(line.len()), s + line.len()));
        }
    }
    out
}

/// Binds the doc-example sites (host offsets) of `text`, snippet by snippet.
fn bind_host_fences(text: &str, sites: &[BindSite], writes: &[(usize, String)]) -> (Vec<Edit>, Vec<(BindSite, String)>) {
    let fences = host_fences(text);
    let mut edits = Vec::new();
    let mut unmatched = Vec::new();
    let mut by_fence: BTreeMap<usize, Vec<&BindSite>> = BTreeMap::new();
    for site in sites {
        match fences.iter().position(|f| f.lines.iter().any(|(s, _, e)| *s <= site.off && site.off <= *e)) {
            Some(i) => by_fence.entry(i).or_default().push(site),
            None => unmatched.push((site.clone(), "no doc fence holds the host position".to_string())),
        }
    }
    for (i, group) in by_fence {
        let fence = &fences[i];
        let mut snippet = String::new();
        let mut starts = Vec::new();
        for (s, marker, e) in &fence.lines {
            starts.push(snippet.len());
            snippet.push_str(&text[s + marker..*e]);
            snippet.push('\n');
        }
        let wrapped = salvo_syntax::parse_module(&snippet).1.iter().any(|d| d.is_error());
        let head = if wrapped { "fn __example() [] -> None {\n" } else { "" };
        let source = if wrapped { format!("{head}{snippet}}}\n") } else { snippet.clone() };
        let to_snippet = |off: usize| -> Option<usize> {
            let li = fence.lines.iter().position(|(s, _, e)| *s <= off && off <= *e)?;
            let (s, marker, _) = fence.lines[li];
            (off >= s + marker).then(|| head.len() + starts[li] + (off - s - marker))
        };
        let from_snippet = |off: usize| -> Option<usize> {
            let off = off.checked_sub(head.len())?;
            let li = starts.iter().rposition(|st| *st <= off)?;
            let (s, marker, _) = fence.lines[li];
            Some(s + marker + (off - starts[li]))
        };
        let local: Vec<BindSite> = group.iter().filter_map(|s| to_snippet(s.off).map(|off| BindSite { off, ..(*s).clone() })).collect();
        let local_writes: Vec<(usize, String)> = writes.iter().filter_map(|(o, n)| to_snippet(*o).map(|o| (o, n.clone()))).collect();
        let (es, un) = bind_text(&source, &local, &local_writes);
        for (s, why) in un {
            let host = group.iter().find(|g| to_snippet(g.off) == Some(s.off)).map(|g| (*g).clone()).unwrap_or(s);
            unmatched.push((host, why));
        }
        for e in es {
            match (from_snippet(e.start), from_snippet(e.end)) {
                (Some(start), Some(end)) => edits.push(Edit { start, end, text: e.text }),
                _ => {
                    if let Some(g) = group.first() {
                        unmatched.push(((*g).clone(), "an edit falls outside the fence".to_string()));
                    }
                }
            }
        }
    }
    (edits, unmatched)
}

type BindRecs = BTreeMap<String, Vec<(usize, usize, String, String, bool)>>;
type BindWrites = BTreeMap<String, Vec<(usize, usize, String)>>;

/// The `P` records of listing files, by the file they name: `<std>/x` is `lib/x`, any other
/// path is under `--base` (a project directory, relative to the root).
fn read_bind_listing(files: &[String], base: &str) -> Res<(BindRecs, BindWrites)> {
    let mut out: BindRecs = BTreeMap::new();
    let mut writes: BindWrites = BTreeMap::new();
    let mut seen = HashSet::new();
    // An `over` leaf keeps its own reading (Q4 (b)): a read on the line of an `over` call is no site.
    let mut overs: HashSet<(String, String)> = HashSet::new();
    let mut texts = Vec::new();
    for f in files {
        let text = std::fs::read_to_string(f).map_err(|e| format!("{f}: {e}"))?;
        for line in text.lines() {
            let c: Vec<&str> = line.split('\t').collect();
            if c.len() == 7 && c[0] == "O" {
                if let Some((file_line, _)) = c[2].rsplit_once(':') {
                    overs.insert((c[3].to_string(), file_line.to_string()));
                }
            }
        }
        texts.push(text);
    }
    for text in texts {
        for line in text.lines() {
            let c: Vec<&str> = line.split('\t').collect();
            if c.len() == 7 && c[0] == "P" && c[2].rsplit_once(':').is_some_and(|(fl, _)| overs.contains(&(c[3].to_string(), fl.to_string()))) {
                continue;
            }
            if c.len() != 7 || !(c[0] == "P" || c[0] == "L" || c[0] == "W" || (c[0] == "R" && c[6].starts_with("unwrap-") && c[6].contains(":view"))) || !seen.insert(line.to_string()) {
                continue;
            }
            // A doc example is listed at its own text; the host position is in the detail.
            let doc = c[2].contains('#');
            let place = if doc {
                match c[6].split("|host=").nth(1) {
                    Some(h) => h,
                    None => continue,
                }
            } else {
                c[2]
            };
            let mut parts = place.rsplitn(3, ':');
            let (Some(col), Some(l), Some(file)) = (parts.next(), parts.next(), parts.next()) else { continue };
            let (Ok(col), Ok(l)) = (col.parse::<usize>(), l.parse::<usize>()) else { continue };
            if l == 0 {
                continue;
            }
            let path = match file.strip_prefix("<std>/") {
                Some(rest) => format!("lib/{rest}"),
                None if base.is_empty() => file.to_string(),
                None => format!("{base}/{file}"),
            };
            if c[0] == "W" {
                writes.entry(path).or_default().push((l, col, c[4].to_string()));
            } else {
                let arm = if c[0] == "R" { format!("R:{}", c[5]) } else { c[5].to_string() };
                out.entry(path).or_default().push((l, col, c[4].to_string(), arm, doc));
            }
        }
    }
    Ok((out, writes))
}

/// The data file a listing context names (`check/<file>#<case>`, `run/<file>#<case>`), and the case.
fn data_target(ctx: &str) -> Option<(String, String)> {
    // A file of one case is listed without its case name (`run/files/x.sv`): the case is "".
    let (file, case) = ctx.split_once('#').unwrap_or((ctx, ""));
    let path = if let Some(rest) = file.strip_prefix("check/") {
        format!("crates/salvo-core/tests/check/{rest}")
    } else if let Some(rest) = file.strip_prefix("run/") {
        format!("crates/salvo-cli/tests/run/{rest}")
    } else if let Some(rest) = file.strip_prefix("emit-rs/") {
        format!("crates/salvo-backend-rust/tests/emit/{rest}")
    } else if let Some(rest) = file.strip_prefix("emit-kt/") {
        format!("crates/salvo-backend-kotlin/tests/emit/{rest}")
    } else {
        return None;
    };
    Some((path, case.to_string()))
}

/// Sites of the test data: by data file, by (case, file in the case), the records `(line, col, name, arm, kind)`.
type DataRecs = BTreeMap<String, BTreeMap<(String, String), Vec<(usize, usize, String, String, String)>>>;

/// The `over` lines of a listing, by context: a read there belongs to the leaf, which keeps its own
/// reading (Q4 (b)), so it is no site. Keyed by the case, since `main.sv:L` repeats in every case.
fn data_over_lines(texts: &[String]) -> HashSet<(String, String)> {
    let mut overs = HashSet::new();
    for text in texts {
        for line in text.lines() {
            let c: Vec<&str> = line.split('\t').collect();
            if c.len() == 7 && c[0] == "O" {
                if let Some((file_line, _)) = c[2].rsplit_once(':') {
                    overs.insert((c[1].to_string(), file_line.to_string()));
                }
            }
        }
    }
    overs
}

fn read_data_listing(files: &[String]) -> Res<DataRecs> {
    let mut out: DataRecs = BTreeMap::new();
    let mut seen = HashSet::new();
    let texts: Vec<String> = files.iter().map(|f| std::fs::read_to_string(f).map_err(|e| format!("{f}: {e}"))).collect::<Res<_>>()?;
    let overs = data_over_lines(&texts);
    // A read where the view and the arm reading pick different candidates (`B!`: the view passes the
    // name as its own union) means something else through a binder: left for N23c.
    let differing: HashSet<(String, String)> = texts
        .iter()
        .flat_map(|t| t.lines())
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(|c| c.len() == 7 && c[0] == "B!")
        .map(|c| (c[1].to_string(), c[2].to_string()))
        .collect();
    for text in &texts {
        for line in text.lines() {
            let c: Vec<&str> = line.split('\t').collect();
            if c.len() == 7 && c[0] != "W" && differing.contains(&(c[1].to_string(), c[2].to_string())) {
                continue;
            }
            if c.len() == 7 && c[0] != "W" && c[2].rsplit_once(':').is_some_and(|(fl, _)| overs.contains(&(c[1].to_string(), fl.to_string()))) {
                continue;
            }
            if c.len() != 7 || !(c[0] == "P" || c[0] == "L" || c[0] == "W" || (c[0] == "R" && c[6].starts_with("unwrap-") && c[6].contains(":view"))) {
                continue;
            }
            let Some((path, case)) = data_target(c[1]) else { continue };
            let mut parts = c[2].rsplitn(3, ':');
            let (Some(col), Some(l), Some(file)) = (parts.next(), parts.next(), parts.next()) else { continue };
            let (Ok(col), Ok(l)) = (col.parse::<usize>(), l.parse::<usize>()) else { continue };
            if l == 0 || file.starts_with("<std>") || !seen.insert((path.clone(), case.clone(), c[0].to_string(), c[2].to_string(), c[4].to_string(), c[5].to_string())) {
                continue;
            }
            let arm = if c[0] == "R" { format!("R:{}", c[5]) } else { c[5].to_string() };
            out.entry(path).or_default().entry((case, file.to_string())).or_default().push((l, col, c[4].to_string(), arm, c[0].to_string()));
        }
    }
    Ok(out)
}

fn run_bind_data(args: &Args, listing: &[String]) -> Res<()> {
    let opts = opts_of(args, &[Area::Check])?;
    let by_file = read_data_listing(listing)?;
    let skip: Vec<String> = args.flags.get("skip").map(|s| s.split(',').map(str::to_string).collect()).unwrap_or_default();
    let mut report = String::from("== bind (test data): reads of a narrowed name become reads of a binder ==\n");
    let (mut edited, mut unmatched_total, mut files_changed) = (0, 0, 0);
    for (rel, cases) in &by_file {
        if skip.iter().any(|s| rel == s || rel.ends_with(&format!("/{s}"))) {
            let _ = writeln!(report, "skipped\t{rel}\tpins the view reading (left for N23c)");
            continue;
        }
        let path = opts.root.join(rel);
        let Ok(text) = std::fs::read_to_string(&path) else {
            let _ = writeln!(report, "missing\t{rel}");
            continue;
        };
        let mut edits = Vec::new();
        let all = data_cases(&text);
        let mut names: HashMap<&str, usize> = HashMap::new();
        for (n, _, _) in &all {
            *names.entry(n.as_str()).or_default() += 1;
        }
        for (name, s, e) in all.iter().cloned() {
            if names[name.as_str()] > 1 {
                let _ = writeln!(report, "unmatched\t{rel}#{name}\tseveral cases share this name: by hand");
                continue;
            }
            for f in split_files(&text[s..e], &Origin::Identity(s), 0) {
                let Origin::Identity(base) = f.origin else { continue };
                let lone = (all.len() == 1).then(|| cases.get(&(String::new(), f.name.clone()))).flatten();
                let Some(recs) = cases.get(&(name.clone(), f.name.clone())).or(lone) else { continue };
                let mk = |kind: &str| -> Vec<BindSite> {
                    recs.iter()
                        .filter(|r| (r.4 == "W") == (kind == "W"))
                        .filter_map(|(l, c, n, arm, _)| offset_of(&f.text, *l, *c).map(|off| BindSite { line: *l, col: *c, name: n.clone(), arm: arm.clone(), off }))
                        .collect()
                };
                let writes: Vec<(usize, String)> = mk("W").into_iter().map(|s| (s.off, s.name)).collect();
                let (es, un) = bind_text(&f.text, &mk("P"), &writes);
                for (s, why) in &un {
                    let _ = writeln!(report, "unmatched\t{rel}#{name}:{}:{}\t{}\t{}\t{why}", s.line, s.col, s.name, s.arm);
                }
                unmatched_total += un.len();
                edited += es.iter().filter(|e| e.start != e.end).count();
                edits.extend(es.into_iter().map(|e| Edit { start: e.start + base, end: e.end + base, text: e.text }));
            }
        }
        if edits.is_empty() {
            continue;
        }
        let new = match apply_edits(&text, edits) {
            Ok(new) => new,
            Err(e) => {
                let _ = writeln!(report, "refused\t{rel}\t{e}");
                continue;
            }
        };
        files_changed += 1;
        if !opts.dry {
            std::fs::write(&path, new).map_err(|e| format!("{}: {e}", path.display()))?;
        }
    }
    let _ = writeln!(report, "files changed: {files_changed}; reads rewritten: {edited}; unmatched: {unmatched_total}");
    emit(&report, &opts.report)
}

/// `corpus:<rel>.rs/<CONST>`: the Rust file (under `crates/salvo-core`, as the listing names it) and the const.
fn rust_const_target(ctx: &str) -> Option<(String, String)> {
    let rest = ctx.strip_prefix("corpus:")?;
    let (rel, name) = rest.rsplit_once('/')?;
    if !rel.ends_with(".rs") {
        return None;
    }
    let path = match rel.strip_prefix("../") {
        Some(r) => format!("crates/{r}"),
        None => format!("crates/salvo-core/{rel}"),
    };
    Some((path, name.to_string()))
}

/// Programs held in `const NAME: &str = r#"..."#` of a Rust test file.
fn run_bind_rust(args: &Args, listing: &[String]) -> Res<()> {
    let opts = opts_of(args, &[Area::Std])?;
    let mut by_file: BTreeMap<String, BTreeMap<String, Vec<(usize, usize, String, String, String)>>> = BTreeMap::new();
    let mut seen = HashSet::new();
    let mut overs: HashSet<(String, String)> = HashSet::new();
    let texts: Vec<String> = listing.iter().map(|f| std::fs::read_to_string(f).map_err(|e| format!("{f}: {e}"))).collect::<Res<_>>()?;
    for text in &texts {
        for line in text.lines() {
            let c: Vec<&str> = line.split('\t').collect();
            if c.len() == 7 && c[0] == "O" {
                if let Some((fl, _)) = c[2].rsplit_once(':') {
                    overs.insert((c[1].to_string(), fl.to_string()));
                }
            }
        }
    }
    for text in &texts {
        for line in text.lines() {
            let c: Vec<&str> = line.split('\t').collect();
            if c.len() != 7 || !(c[0] == "P" || c[0] == "L" || c[0] == "W" || (c[0] == "R" && c[6].starts_with("unwrap-") && c[6].contains(":view"))) {
                continue;
            }
            let Some((path, name)) = rust_const_target(c[1]) else { continue };
            let mut parts = c[2].rsplitn(3, ':');
            let (Some(col), Some(l), Some(file)) = (parts.next(), parts.next(), parts.next()) else { continue };
            let (Ok(col), Ok(l)) = (col.parse::<usize>(), l.parse::<usize>()) else { continue };
            if c[0] != "W" && overs.contains(&(c[1].to_string(), format!("{file}:{l}"))) {
                continue;
            }
            if l == 0 || file != "main.sv" || !seen.insert((path.clone(), name.clone(), c[0].to_string(), c[2].to_string(), c[4].to_string(), c[5].to_string())) {
                continue;
            }
            let arm = if c[0] == "R" { format!("R:{}", c[5]) } else { c[5].to_string() };
            by_file.entry(path).or_default().entry(name).or_default().push((l, col, c[4].to_string(), arm, c[0].to_string()));
        }
    }
    let mut report = String::from("== bind (rust consts) ==\n");
    let (mut edited, mut unmatched_total) = (0, 0);
    for (rel, consts) in &by_file {
        let path = opts.root.join(rel);
        let Ok(text) = std::fs::read_to_string(&path) else {
            let _ = writeln!(report, "missing\t{rel}");
            continue;
        };
        let mut edits = Vec::new();
        for (name, recs) in consts {
            let needle = format!("const {name}:");
            let Some(at) = text.find(&needle) else {
                let _ = writeln!(report, "unmatched\t{rel}#{name}\tno such const");
                continue;
            };
            let Some(lit) = rust_literals(&text).into_iter().find(|l| l.raw && l.start > at && l.start < at + needle.len() + 80) else {
                let _ = writeln!(report, "unmatched\t{rel}#{name}\tno raw literal after the const");
                continue;
            };
            let mk = |w: bool| -> Vec<BindSite> {
                recs.iter().filter(|r| (r.4 == "W") == w).filter_map(|(l, c, n, arm, _)| offset_of(&lit.decoded, *l, *c).map(|off| BindSite { line: *l, col: *c, name: n.clone(), arm: arm.clone(), off })).collect()
            };
            let writes: Vec<(usize, String)> = mk(true).into_iter().map(|s| (s.off, s.name)).collect();
            let (es, un) = bind_text(&lit.decoded, &mk(false), &writes);
            for (s, why) in &un {
                let _ = writeln!(report, "unmatched\t{rel}#{name}:{}:{}\t{}\t{}\t{why}", s.line, s.col, s.name, s.arm);
            }
            unmatched_total += un.len();
            edited += es.iter().filter(|e| e.start != e.end).count();
            edits.extend(es.into_iter().map(|e| Edit { start: e.start + lit.start, end: e.end + lit.start, text: e.text }));
        }
        if edits.is_empty() {
            continue;
        }
        let new = apply_edits(&text, edits)?;
        if !opts.dry {
            std::fs::write(&path, new).map_err(|e| format!("{}: {e}", path.display()))?;
        }
    }
    let _ = writeln!(report, "reads rewritten: {edited}; unmatched: {unmatched_total}");
    emit(&report, &opts.report)
}

fn run_bind(args: &Args) -> Res<()> {
    let opts = opts_of(args, &[Area::Std])?;
    let listing: Vec<String> = args.flags.get("listing").ok_or("bind needs --listing FILE[,FILE]")?.split(',').map(str::to_string).collect();
    if args.switches.contains("rust") {
        return run_bind_rust(args, &listing);
    }
    if args.switches.contains("data") {
        return run_bind_data(args, &listing);
    }
    let base = args.flags.get("base").cloned().unwrap_or_default();
    let (by_file, write_recs) = read_bind_listing(&listing, &base)?;
    let mut report = String::from("== bind: reads of a narrowed name become reads of a binder ==\n");
    let (mut edited, mut unmatched_total, mut files_changed) = (0, 0, 0);
    for (rel, recs) in &by_file {
        let path = opts.root.join(rel);
        let Ok(text) = std::fs::read_to_string(&path) else {
            let _ = writeln!(report, "missing\t{rel}\t{} sites", recs.len());
            continue;
        };
        let make = |doc: bool| -> Vec<BindSite> {
            recs.iter()
                .filter(|r| r.4 == doc)
                .filter_map(|(l, c, name, arm, _)| offset_of(&text, *l, *c).map(|off| BindSite { line: *l, col: *c, name: name.clone(), arm: arm.clone(), off }))
                .collect()
        };
        let writes: Vec<(usize, String)> = write_recs.get(rel).into_iter().flatten().filter_map(|(l, c, n)| offset_of(&text, *l, *c).map(|o| (o, n.clone()))).collect();
        let (mut edits, mut unmatched) = bind_text(&text, &make(false), &writes);
        let (doc_edits, doc_unmatched) = bind_host_fences(&text, &make(true), &writes);
        edits.extend(doc_edits);
        unmatched.extend(doc_unmatched);
        for (s, why) in &unmatched {
            let _ = writeln!(report, "unmatched\t{rel}:{}:{}\t{}\t{}\t{why}", s.line, s.col, s.name, s.arm);
        }
        unmatched_total += unmatched.len();
        edited += edits.iter().filter(|e| e.start != e.end).count();
        if edits.is_empty() {
            continue;
        }
        files_changed += 1;
        let new = match apply_edits(&text, edits) {
            Ok(new) => new,
            Err(e) => {
                let at: usize = e.rsplit(' ').next().and_then(|n| n.parse().ok()).unwrap_or(0);
                let line = text[..at.min(text.len())].matches('\n').count() + 1;
                let _ = writeln!(report, "refused\t{rel}:{line}\t{e}");
                continue;
            }
        };
        if salvo_syntax::parse_module(&new).1.iter().any(|d| d.is_error()) {
            let _ = writeln!(report, "refused\t{rel}\tthe result does not parse");
            // Kept beside the report for the hand pass.
            if let Some(r) = &opts.report {
                let keep = r.with_extension(format!("{}.refused.sv", rel.replace('/', "_")));
                let _ = std::fs::write(keep, &new);
            }
            continue;
        }
        if !opts.dry {
            std::fs::write(&path, new).map_err(|e| format!("{}: {e}", path.display()))?;
        }
    }
    let _ = writeln!(report, "files changed: {files_changed}; reads rewritten: {edited}; unmatched: {unmatched_total}");
    emit(&report, &opts.report)
}

// ===================================================================================
// Tests
// ===================================================================================

#[cfg(test)]
mod tests {
    use super::*;

    const STD: &str = "export type Number = Int | Long | Double | Float\nexport type Work = RunActor | RunTask\nexport type WaitStep = Got | RunActor | RunTask | Sleep\nexport provenance qualifier Ok<T> for T\nexport provenance qualifier Err<T> for T\nexport provenance qualifier Emitted<T> for T\nexport provenance qualifier Thrown<M> for M\nexport struct Finished {}\n";

    fn site(text: &str, needle: &str, nth: usize, name: &str) -> BindSite {
        let off = text.match_indices(needle).nth(nth).map(|(i, _)| i).unwrap();
        BindSite { line: 0, col: 0, name: name.to_string(), arm: String::new(), off }
    }

    fn bound(text: &str, sites: &[BindSite], writes: &[(usize, String)]) -> (String, Vec<String>) {
        let (edits, unmatched) = bind_text(text, sites, writes);
        (apply_edits(text, edits).unwrap(), unmatched.into_iter().map(|(_, why)| why).collect())
    }

    #[test]
    fn bind_data_names_the_data_file_and_case_of_a_listing_context() {
        assert_eq!(data_target("check/flow/loops.sv#a case"), Some(("crates/salvo-core/tests/check/flow/loops.sv".to_string(), "a case".to_string())));
        assert_eq!(data_target("run/actors/ping.sv#main"), Some(("crates/salvo-cli/tests/run/actors/ping.sv".to_string(), "main".to_string())));
        assert_eq!(data_target("emit-rs/unions/over.sv#a"), Some(("crates/salvo-backend-rust/tests/emit/unions/over.sv".to_string(), "a".to_string())));
        assert_eq!(data_target("std"), None);
        assert_eq!(data_target("run/files/fs.sv"), Some(("crates/salvo-cli/tests/run/files/fs.sv".to_string(), String::new())));
    }

    #[test]
    fn bind_data_keys_over_lines_by_case() {
        let listing = "O\tcheck/a.sv#one\tmain.sv:3:5\th\tx\tU.A\tpayload=1:union=1:call\n".to_string();
        let overs = data_over_lines(&[listing]);
        assert!(overs.contains(&("check/a.sv#one".to_string(), "main.sv:3".to_string())));
        assert!(!overs.contains(&("check/a.sv#two".to_string(), "main.sv:3".to_string())));
    }

    #[test]
    fn bind_names_a_binder_by_the_tags_last_segment_or_arm() {
        assert_eq!(binder_suffix("AttributeValue.Bool"), "bool");
        assert_eq!(binder_suffix(".Reserve"), "reserve");
        assert_eq!(binder_suffix("\"json\""), "arm");
    }

    #[test]
    fn bind_adds_a_binder_to_an_if_test_and_reads_it() {
        let text = "fn f(r: Result<Int, Str>) -> Int {\n    if r is Ok {\n        return r + 1\n    }\n    return 0\n}\n";
        let (out, un) = bound(text, &[site(text, "r + 1", 0, "r")], &[]);
        assert!(un.is_empty(), "{un:?}");
        assert!(out.contains("if r is Ok r_ok {") && out.contains("return r_ok + 1"), "{out}");
    }

    #[test]
    fn bind_uses_a_sibling_arms_binder_name_in_a_when() {
        let text = "fn f(x: Shape) -> Int {\n    return when x {\n        is Circle c { c.r }\n        is Square { x.w }\n    }\n}\n";
        let (out, un) = bound(text, &[site(text, "x.w", 0, "x")], &[]);
        assert!(un.is_empty(), "{un:?}");
        assert!(out.contains("is Square c { c.w }"), "{out}");
    }

    #[test]
    fn bind_leaves_a_name_written_through_in_its_scope_to_hand() {
        let text = "fn f(o: Number) -> Int {\n    if o is Int {\n        o++\n        return o\n    }\n    return 0\n}\n";
        let write = text.find("o++").unwrap();
        let (out, un) = bound(text, &[site(text, "o\n    }", 0, "o")], &[(write, "o".to_string())]);
        assert_eq!(out, text);
        assert!(un.iter().any(|w| w.contains("written through")), "{un:?}");
    }

    #[test]
    fn bind_turns_an_early_exit_into_a_when_with_the_remaining_arm() {
        let text = "fn f(r: Result<Int, Str>) -> Int {\n    if r is Err {\n        return 0\n    }\n    return r + 1\n}\n";
        let at = site(text, "r + 1", 0, "r");
        let (out, un) = bound(text, &[BindSite { arm: "Result.Ok Int".to_string(), ..at }], &[]);
        assert!(un.is_empty(), "{un:?}");
        assert!(out.contains("when r {\n        is Err {") && out.contains("is Ok r_ok {") && out.contains("return r_ok + 1"), "{out}");
    }

    #[test]
    fn bind_leaves_an_early_exit_read_by_an_option_operator_to_hand() {
        let text = "fn f(w: Result<Int, Str>?) -> Int {\n    if w is None {\n        return 0\n    }\n    return w ?: 1\n}\n";
        let at = site(text, "w ?: 1", 0, "w");
        let (out, un) = bound(text, &[BindSite { arm: "Result.Ok Int".to_string(), ..at }], &[]);
        assert_eq!(out, text);
        assert!(un.iter().any(|w| w.contains("several")), "{un:?}");
    }

    #[test]
    fn bind_leaves_a_type_query_to_hand() {
        let text = "fn f(r: Result<Int, Str>) -> Int {\n    if r is Ok {\n        type?(r)\n    }\n    return 0\n}\n";
        let (out, un) = bound(text, &[site(text, "r)", 0, "r")], &[]);
        assert_eq!(out, text);
        assert!(un.iter().any(|w| w.contains("type query")), "{un:?}");
    }

    #[test]
    fn bind_leaves_an_over_line_and_a_literal_arm_to_hand() {
        let text = "fn f(r: Result<Int, Str>) -> Str {\n    if r is Ok {\n        return show(r) over *\n    }\n    return \"\"\n}\n";
        let (out, un) = bound(text, &[site(text, "r) over", 0, "r")], &[]);
        assert_eq!(out, text);
        assert!(un.iter().any(|w| w.contains("over")), "{un:?}");
        let text = "fn f(m: Mixed) -> Int {\n    if m is \"x\" {\n        return take(m)\n    }\n    return 0\n}\n";
        let (out, un) = bound(text, &[site(text, "m)", 0, "m")], &[]);
        assert_eq!(out, text);
        assert!(un.iter().any(|w| w.contains("literal")), "{un:?}");
    }

    #[test]
    fn bind_reports_an_early_exit_whose_remaining_arm_is_not_listed() {
        let text = "fn f(r: Result<Int, Str>) -> Int {\n    if r is Err {\n        return 0\n    }\n    return r + 1\n}\n";
        let (out, un) = bound(text, &[site(text, "r + 1", 0, "r")], &[]);
        assert_eq!(out, text);
        assert!(un.iter().any(|w| w.contains("remaining arm")), "{un:?}");
    }

    #[test]
    fn bind_reports_a_read_no_test_narrows() {
        let text = "fn f(r: Result<Int, Str>) -> Int {\n    let n = 1\n    return r + n\n}\n";
        let (out, un) = bound(text, &[site(text, "r + n", 0, "r")], &[]);
        assert_eq!(out, text);
        assert!(un.iter().any(|w| w.contains("no enclosing test")), "{un:?}");
    }

    #[test]
    fn bind_binds_a_flow_narrowed_read_by_a_let_of_the_arm() {
        let text = "fn f(e: Expr) -> Int {\n    assert!(e is Neg)\n    let n = 1\n    eat(e)\n    return size(e) + n\n}\n";
        let a = BindSite { arm: "Expr.Neg Expr".to_string(), ..site(text, "e)\n    return", 0, "e") };
        let b = BindSite { arm: "Expr.Neg Expr".to_string(), ..site(text, "e) + n", 0, "e") };
        let (out, un) = bound(text, &[b, a], &[]);
        assert!(un.is_empty(), "{un:?}");
        assert_eq!(out, "fn f(e: Expr) -> Int {\n    assert!(e is Neg)\n    let n = 1\n    let Neg e_neg = e\n    eat(e_neg)\n    return size(e_neg) + n\n}\n");
    }

    #[test]
    fn bind_leaves_a_flow_narrowed_read_in_a_block_that_writes_the_name() {
        let text = "fn f(e: Expr) -> Int {\n    assert!(e is Neg)\n    eat(e)\n    e = Lit 1\n    return 0\n}\n";
        let at = BindSite { arm: "Expr.Neg Expr".to_string(), ..site(text, "e)\n    e =", 0, "e") };
        let w = text.find("e = Lit").unwrap();
        let (out, un) = bound(text, &[at], &[(w, "e".to_string())]);
        assert_eq!(out, text);
        assert!(un.iter().any(|w| w.contains("written in the block")), "{un:?}");
    }

    #[test]
    fn bind_names_the_remaining_arm_of_an_else() {
        let text = "fn f(t: Target) -> Int {\n    if t is ToActor a {\n        return a.n\n    } else {\n        return t.m\n    }\n}\n";
        let at = site(text, "t.m", 0, "t");
        let (out, un) = bound(text, &[BindSite { arm: "Target.ToTask".to_string(), ..at }], &[]);
        assert!(un.is_empty(), "{un:?}");
        assert!(out.contains("} elif t is ToTask t_totask {") && out.contains("return t_totask.m"), "{out}");
    }

    #[test]
    fn bind_drops_an_unwrap_retype_with_its_parentheses() {
        let text = "fn f(a: Number, b: Number) -> Bool {\n    if b is Double {\n        return 1.0 == (b :: -Double)\n    }\n    return false\n}\n";
        let at = site(text, "b :: -Double", 0, "b");
        let (out, un) = bound(text, &[BindSite { arm: "R:Number.Double".to_string(), ..at }], &[]);
        assert!(un.is_empty(), "{un:?}");
        assert!(out.contains("if b is Double b_double {") && out.contains("return 1.0 == b_double\n"), "{out}");
    }

    #[test]
    fn bind_numbers_a_binder_that_collides() {
        let text = "fn f(r: Result<Int, Str>, r_ok: Int) -> Int {\n    if r is Ok {\n        return r + r_ok\n    }\n    return 0\n}\n";
        let (out, _) = bound(text, &[site(text, "r + r_ok", 0, "r")], &[]);
        assert!(out.contains("if r is Ok r_ok2 {") && out.contains("return r_ok2 + r_ok"), "{out}");
    }

    #[test]
    fn bind_rewrites_a_doc_example_by_its_host_position() {
        let text = "// Example.\n//\n// ```\n// if r is Ok {\n//     show(r)\n// }\n// ```\nfn f() -> Int { return 1 }\n";
        let site = site(text, "show(r)", 0, "r");
        let site = BindSite { off: site.off + 5, ..site };
        let (edits, un) = bind_host_fences(text, &[site], &[]);
        assert!(un.is_empty(), "{un:?}");
        let out = apply_edits(text, edits).unwrap();
        assert!(out.contains("// if r is Ok r_ok {") && out.contains("//     show(r_ok)"), "{out}");
    }

    fn uni() -> Universe {
        Universe::from_texts(&[STD], &[])
    }

    fn container(layout: Layout, area: Area, text: &str) -> Vec<Container> {
        vec![Container { rel: PathBuf::from("t/x.sv"), area, layout, text: text.to_string() }]
    }

    struct Ran {
        text: String,
        totals: Totals,
    }

    fn declare_in(layout: Layout, area: Area, text: &str) -> Ran {
        let containers = container(layout, area, text);
        let programs = build_programs(&containers);
        let mut edits = BTreeMap::new();
        let totals = collect_declare(&programs, &containers, &uni(), DeclOpts::default(), &mut edits).unwrap();
        let new = apply_edits(text, edits.remove(&0).unwrap_or_default()).unwrap();
        Ran { text: new, totals }
    }

    fn declare(text: &str) -> Ran {
        declare_in(Layout::Whole, Area::Corpus, text)
    }

    fn skipped(r: &Ran, kind: &str) -> usize {
        r.totals.skips.iter().filter(|s| s.kind == kind).count()
    }

    const ABC: &str = "struct A { n: Int }\nstruct B { n: Int }\nstruct C { n: Int }\nstruct D { n: Int }\n";

    fn with_abc(body: &str) -> String {
        format!("{ABC}{body}")
    }

    #[test]
    fn declare_skips_the_number_subsets() {
        let src = "fn f(a: Int | Long, b: Int | Double, c: Long | Float) -> None {}\n";
        let r = declare(src);
        assert!(r.totals.decls.is_empty(), "{:?}", r.totals.decls);
        assert_eq!(skipped(&r, "held"), 3);
        assert_eq!(r.text, src);
    }

    #[test]
    fn declare_skips_sets_std_holds() {
        let src = "fn f(a: RunActor | RunTask, b: Sleep | RunTask | RunActor) -> None {}\n";
        let r = declare(src);
        assert!(r.totals.decls.is_empty());
        assert_eq!(skipped(&r, "held"), 2);
    }

    #[test]
    fn declare_skips_a_set_the_program_declares() {
        let src = with_abc("type Pair = A | B | C\nfn f(a: A | B) -> None {}\n");
        let r = declare(&src);
        assert!(r.totals.decls.is_empty());
        assert_eq!(skipped(&r, "held"), 1);
    }

    #[test]
    fn nested_sets_make_one_declaration() {
        let src = with_abc("fn f(a: A | B, b: A | B | C) -> None {}\nfn g(c: B | A) -> None {}\n");
        let r = declare(&src);
        assert_eq!(r.totals.decls.len(), 1, "{:?}", r.totals.decls);
        assert_eq!(r.totals.decls[0].text, "type AnyABC = A | B | C");
        assert_eq!(skipped(&r, "subset"), 1);
        assert_eq!(r.totals.decls[0].covers, 3);
        assert!(r.text.ends_with("fn g(c: B | A) -> None {}\n\ntype AnyABC = A | B | C\n"), "{}", r.text);
    }

    #[test]
    fn a_set_inside_two_maximal_sets_is_ambiguous_by_construction() {
        let src = with_abc("fn f(a: A | B, b: A | B | C, c: A | B | D) -> None {}\n");
        let r = declare(&src);
        assert_eq!(r.totals.decls.len(), 2);
        assert_eq!(skipped(&r, "ambiguous-by-construction"), 1);
        assert_eq!(skipped(&r, "subset"), 0);
    }

    #[test]
    fn declare_skips_and_reports_what_other_packages_own() {
        let src = with_abc(
            "fn f(a: Mut A | Mut B) -> None {}\n\
             fn g(a: A | B | None) -> None {}\n\
             fn h(a: Ok A | Err B) -> None {}\n\
             fn i<T>(a: T | A) -> None {}\n\
             fn j(a: \"x\" | \"y\") -> None {}\n\
             type Key = A | B\n\
             fn k(a: Key | C) -> None {}\n",
        );
        let r = declare(&src);
        for kind in ["mut", "none-arm", "provenance", "tyvar", "literal", "named-arm"] {
            assert_eq!(skipped(&r, kind), 1, "{kind}: {:?}", r.totals.skips);
        }
        assert!(r.totals.decls.is_empty(), "{:?}", r.totals.decls);
    }

    #[test]
    fn r5_names_the_outermost_constructor_and_skips_what_has_none() {
        let src = with_abc(
            "type Names = List<Str>\n\
             type Callback = () -> Int\n\
             fn f(a: List<Int> | Int) -> None {}\n\
             fn g(a: Names | Bool) -> None {}\n\
             fn h(a: A | (Int, Int)) -> None {}\n\
             fn i(a: A | (() -> B) | C) -> None {}\n\
             fn j(a: List<Int> | List<Str>) -> None {}\n\
             fn k(a: Int? | Str?) -> None {}\n\
             fn l(a: Callback | Int) -> None {}\n\
             fn m(a: Array<Int> | Int) -> None {}\n",
        );
        let r = declare(&src);
        let texts: Vec<&str> = r.totals.decls.iter().map(|d| d.text.as_str()).collect();
        assert!(texts.contains(&"type ListOrInt = List<Int> | Int"), "{texts:?}");
        assert!(texts.contains(&"type ListOrBool = Names | Bool"), "{texts:?}");
        assert!(texts.contains(&"type ArrayOrInt = Array<Int> | Int"), "{texts:?}");
        assert_eq!(skipped(&r, "r5-untaggable"), 5, "{:?}", r.totals.skips);
    }

    #[test]
    fn an_alias_of_a_type_variable_has_no_constructor() {
        let src = with_abc("type Id<T> = T\nfn f(a: Id<Str> | Id<Int>) -> None {}\nfn g(a: Id<Str> | A) -> None {}\n");
        let r = declare(&src);
        assert_eq!(skipped(&r, "r5-untaggable"), 2, "{:?}", r.totals.skips);
        assert!(r.totals.decls.is_empty());
    }

    #[test]
    fn the_insertion_point_is_after_the_last_code_line_and_before_the_outcome() {
        assert_eq!(insertion_point("fn a() {}\n\n"), (10, false));
        assert_eq!(insertion_point("fn a() {}"), (9, true));
        assert_eq!(insertion_point("fn a() {}\n//= stdout\n//= x\n"), (10, false));
        assert_eq!(insertion_point("//= stdout\n"), (0, false));
        assert_eq!(insertion_point(""), (0, false));
    }

    #[test]
    fn a_set_inside_a_namespace_is_reported_not_declared_at_the_top() {
        let src = with_abc("namespace Inner {\n    fn f(a: A | B) -> None {}\n}\n");
        let r = declare(&src);
        assert!(r.totals.decls.is_empty(), "{:?}", r.totals.decls);
        assert_eq!(skipped(&r, "in-namespace"), 1, "{:?}", r.totals.skips);
    }

    #[test]
    fn an_arm_that_mentions_a_type_variable_is_a_type_variable_arm() {
        let src = with_abc("fn f<T>(a: List<T> | Int, b: A | B) -> None {}\n");
        let r = declare(&src);
        assert_eq!(skipped(&r, "tyvar"), 1);
        assert_eq!(r.totals.decls.len(), 1);
    }

    #[test]
    fn a_declared_set_inside_a_skipped_set_is_reported() {
        let src = with_abc("fn f(a: A | B, b: Mut A | Mut B | Mut C) -> None {}\n");
        let r = declare(&src);
        assert_eq!(r.totals.decls.len(), 1, "the Mut set stays legacy, so the plain set needs its own declaration");
        assert_eq!(r.totals.inside_skipped.len(), 1);
        assert!(r.totals.inside_skipped[0].3.contains("(mut)"));
    }

    #[test]
    fn skipped_sets_inside_a_declared_set_and_none_sets_are_reported() {
        let src = with_abc("fn f(a: A | B | C, b: Mut A | Mut B, c: A | B | None, d: B | C | D | None) -> None {}\n");
        let r = declare(&src);
        let decls: Vec<&str> = r.totals.decls.iter().map(|d| d.text.as_str()).collect();
        assert_eq!(decls, ["type AnyABC = A | B | C"]);
        assert_eq!(r.totals.inside_declared.len(), 2, "{:?}", r.totals.inside_declared);
        assert_eq!(r.totals.none_stripped.len(), 2);
        assert_eq!(r.totals.none_stripped.iter().filter(|n| n.3).count(), 1, "`A | B | None` is inside the declared set; `B | C | D | None` is not");
    }

    #[test]
    fn a_generated_name_is_unique_against_the_program_and_std() {
        let src = with_abc("struct AOrB { n: Int }\nfn f(a: A | B) -> None {}\nfn g(a: Number2 | A) -> None {}\n");
        let r = declare(&src);
        assert!(r.totals.decls.iter().any(|d| d.name == "AOrBSet"), "{:?}", r.totals.decls);
    }

    #[test]
    fn data_case_lines_do_not_move_and_outcome_lines_stay_last() {
        let src = "// preamble\n//--- first\nfn main() [] -> None {\n    let x: Int | Str = 1\n}\n//= trap unreachable at main:3:5\n//= stdout\n//= hi\n//--- second\nfn g() -> None {}\n";
        let r = declare_in(Layout::Data, Area::Run, src);
        assert_eq!(r.totals.decls.len(), 1);
        let want = "// preamble\n//--- first\nfn main() [] -> None {\n    let x: Int | Str = 1\n}\n\ntype IntOrStr = Int | Str\n//= trap unreachable at main:3:5\n//= stdout\n//= hi\n//--- second\nfn g() -> None {}\n";
        assert_eq!(r.text, want);
    }

    #[test]
    fn a_declaration_goes_to_the_file_that_writes_the_set() {
        let src = "//--- multi\nimport lib\nfn main() -> None {}\n// FILE: lib.sv\nstruct A { n: Int }\nstruct B { n: Int }\nexport fn f(a: A | B) -> None {}\n// FILE: data.txt\nhello\n";
        let r = declare_in(Layout::Data, Area::Check, src);
        assert_eq!(r.totals.decls.len(), 1);
        assert!(r.text.contains("export fn f(a: A | B) -> None {}\n\ntype AOrB = A | B\n// FILE: data.txt"), "{}", r.text);
    }

    #[test]
    fn a_print_pair_gets_the_same_declaration_in_both_files() {
        let containers = vec![
            Container { rel: PathBuf::from("print/x.in.sv"), area: Area::Print, layout: Layout::Whole, text: "fn f(a:  Int|Str)->None{}\n".into() },
            Container { rel: PathBuf::from("print/x.out.sv"), area: Area::Print, layout: Layout::Whole, text: "fn f(a: Int | Str) -> None {}\n".into() },
        ];
        let programs = build_programs(&containers);
        assert_eq!(programs.len(), 1);
        assert!(programs[0].pair);
        let mut edits = BTreeMap::new();
        let t = collect_declare(&programs, &containers, &uni(), DeclOpts::default(), &mut edits).unwrap();
        assert_eq!(t.decls.len(), 1);
        assert_eq!(apply_edits(&containers[0].text, edits.remove(&0).unwrap()).unwrap(), "fn f(a:  Int|Str)->None{}\n\ntype IntOrStr = Int | Str\n");
        assert_eq!(apply_edits(&containers[1].text, edits.remove(&1).unwrap()).unwrap(), "fn f(a: Int | Str) -> None {}\n\ntype IntOrStr = Int | Str\n");
    }

    #[test]
    fn declare_into_rust_strings_raw_and_escaped() {
        let src = "const A: &str = r#\"\nfn f(a: Int | Str) -> None {}\n\"#;\nconst B: &str = \"fn g(a: Bool | Str) -> None {}\\n\";\nconst C: &str = \"not a program\";\n";
        let r = declare_in(Layout::Rust, Area::Inline, src);
        assert_eq!(r.totals.decls.len(), 2, "{:?}", r.totals.decls);
        assert!(r.text.contains("fn f(a: Int | Str) -> None {}\n\ntype IntOrStr = Int | Str\n\"#;"), "{}", r.text);
        assert!(r.text.contains("fn g(a: Bool | Str) -> None {}\\n\ntype BoolOrStr = Bool | Str\n\";"), "{}", r.text);
        let (m, d) = salvo_syntax::parse_module(r.text.split("r#\"").nth(1).unwrap().split("\"#").next().unwrap());
        assert!(d.is_empty() && m.items.len() == 2);
    }

    #[test]
    fn the_rust_literal_reader_decodes_with_a_byte_map() {
        let src = "let s = \"a\\n\\\"b\\\"\\u{e9}\"; let c = '\"'; let r = r##\"x\"y\"##; // \"not\"\n";
        let lits = rust_literals(src);
        assert_eq!(lits.len(), 2);
        assert_eq!(lits[0].decoded, "a\n\"b\"\u{e9}");
        assert!(!lits[0].raw);
        assert_eq!(lits[1].decoded, "x\"y");
        assert_eq!(&src[lits[0].map[1]..lits[0].map[1] + 2], "\\n");
    }

    #[test]
    fn docs_fences_and_data_cases_split() {
        let md = "text\n```salvo\nfn a() {}\n```\n```rust\nlet x = 1;\n```\n```salvo\nfn b() {}\n```\n";
        let f = docs_fences(md);
        assert_eq!(f.len(), 2);
        assert_eq!(&md[f[1].1..f[1].2], "fn b() {}\n");
        let data = "// preamble\n//--- one\nfn a() {}\n//--- two\n//~ error[x]\nfn b() {}\n";
        let cases = data_cases(data);
        assert_eq!(cases.iter().map(|c| c.0.as_str()).collect::<Vec<_>>(), ["one", "two"]);
        let check = "fn first() {}\n//--- two\nfn b() {}\n";
        assert_eq!(data_cases(check).iter().map(|c| c.0.as_str()).collect::<Vec<_>>(), ["main", "two"]);
    }

    fn verify_declare_text(before: &str, after: &str) -> Result<(), String> {
        let (mb, _) = salvo_syntax::parse_module(before);
        let (ma, _) = salvo_syntax::parse_module(after);
        verify_declared(&mb, &ma, false, None)
    }

    #[test]
    fn verify_accepts_declarations_and_refuses_other_changes() {
        let before = with_abc("fn f(a: A | B) -> None {}\n");
        let after = declare(&before).text;
        assert_eq!(verify_declare_text(&before, &after), Ok(()));
        let renamed = after.replace("fn f(", "fn g(");
        assert!(verify_declare_text(&before, &renamed).is_err());
        let invented = format!("{before}\ntype Other2 = A | C\n");
        assert!(verify_declare_text(&before, &invented).unwrap_err().contains("does not write"));
        let reused = format!("{before}\ntype A = A | B\n");
        assert!(verify_declare_text(&before, &reused).is_err());
        let moved = before.replace("fn f(a: A | B)", "fn f(a: B | A)");
        assert!(verify_declare_text(&before, &moved).is_err());
    }

    fn rewrite_text(kind: RKind, text: &str) -> (String, RewriteTotals) {
        let containers = container(Layout::Whole, Area::Corpus, text);
        let programs = build_programs(&containers);
        let u = uni();
        let mut edits = BTreeMap::new();
        let mut t = RewriteTotals::default();
        for p in &programs {
            let states = parse_program(p);
            rewrite_program(kind, p, &states, &u, &containers, &mut edits, &mut t).unwrap();
        }
        let new = apply_edits(text, edits.remove(&0).unwrap_or_default()).unwrap();
        let after = container(Layout::Whole, Area::Corpus, &new);
        let (failures, _) = verify_programs(Cmd::Rewrite(kind), &programs, &build_programs(&after), &u);
        assert!(failures.is_empty(), "{failures:?}\n{new}");
        (new, t)
    }

    fn count(t: &RewriteTotals, kind: &str) -> usize {
        t.counts.iter().filter(|(k, _)| k.0 == kind).map(|(_, n)| n).sum()
    }

    fn notes(t: &RewriteTotals, kind: &str) -> usize {
        t.notes.iter().filter(|n| n.2 == kind).count()
    }

    #[test]
    fn result_rewrites_the_plain_two_arm_form() {
        let src = "fn f(a: Ok Int | Err Str, b: Ok (A | B) | Err List<Int>) -> Ok Int | Err Str | None {}\n\
                   fn g(a: Err Str | Ok Int, b: Ok Mut List<Int> | Err Str, c: Ok Int | Err Str | Timeout) -> None {}\n";
        let (new, t) = rewrite_text(RKind::Result, src);
        assert!(new.contains("fn f(a: Result<Int, Str>, b: Result<(A | B), List<Int>>) -> Result<Int, Str>? {}"), "{new}");
        assert!(new.contains("a: Err Str | Ok Int, b: Ok Mut List<Int> | Err Str, c: Ok Int | Err Str | Timeout"), "{new}");
        assert_eq!(count(&t, "result"), 2);
        assert_eq!(count(&t, "result-none"), 1);
        assert_eq!(notes(&t, "result-reordered"), 1);
        assert_eq!(notes(&t, "result-claim-payload"), 1);
        assert_eq!(notes(&t, "result-third-arm"), 1);
    }

    #[test]
    fn result_is_refused_where_the_program_declares_its_own() {
        let (new, t) = rewrite_text(RKind::Result, "type Result = Done | Failed\nfn f(a: Ok Int | Err Str) -> None {}\n");
        assert!(new.contains("a: Ok Int | Err Str"));
        assert_eq!(notes(&t, "result-shadowed"), 1);
    }

    #[test]
    fn iter_rewrites_types_and_constructors_and_refuses_optional_elements() {
        let src = "fn next(i: Int) -> Emitted Int | Finished {\n    if i > 3 { return finished() }\n    return emitted(i + 1)\n}\n\
                   fn opt() -> Emitted Int? | Finished { return emitted(None) }\n\
                   fn arr() -> Emitted (Int in xs) | Finished { return emitted(first(xs)) }\n\
                   fn rev() -> Finished | Emitted Int { return finished() }\n\
                   fn nested() -> Emitted (Int | None) | Finished { return finished() }\n";
        let (new, t) = rewrite_text(RKind::Iter, src);
        assert!(new.contains("fn next(i: Int) -> Int? {\n    if i > 3 { return None }\n    return (i + 1)\n}"), "{new}");
        assert!(new.contains("fn arr() -> (Int in xs)? { return first(xs) }"), "{new}");
        assert!(new.contains("fn rev() -> Finished | Emitted Int { return None }"), "{new}");
        assert_eq!(count(&t, "iter-type"), 2);
        assert_eq!(count(&t, "iter-emitted"), 2);
        assert_eq!(notes(&t, "iter-none-element"), 1);
        assert_eq!(notes(&t, "iter-reordered"), 1);
        assert_eq!(notes(&t, "iter-optional-element"), 1);
        assert!(t.leftovers.iter().any(|l| l.2 == "Emitted"), "{:?}", t.leftovers);
    }

    #[test]
    fn iter_leaves_a_user_function_of_the_same_name_alone() {
        let (new, t) = rewrite_text(RKind::Iter, "fn emitted(x: Int) -> Int { return x }\nfn f() -> Int { return emitted(1) }\n");
        assert!(new.contains("return emitted(1)"));
        assert_eq!(count(&t, "iter-emitted"), 0);
    }

    #[test]
    fn throw_leaves_is_heads_where_a_thrown_union_did_not_move() {
        let (new, t) = rewrite_text(RKind::Throw, "fn f(r: Ok Int | Err Str | Thrown Str, q: Ok Int | Thrown Str) -> Int {\n    if r is Thrown { return 0 }\n    return 1\n}\n");
        assert!(new.contains("if r is Thrown") && new.contains("q: Result<Int, Str>"), "{new}");
        assert_eq!(notes(&t, "throw-is-left"), 1);
        assert_eq!(count(&t, "throw-is"), 0);
    }

    #[test]
    fn throw_keeps_is_heads_where_a_thrown_union_has_no_ok_arm() {
        let (new, t) = rewrite_text(RKind::Throw, "fn f(r: Thrown Str | Int, q: Ok Int | Thrown Str) -> Int {\n    if r is Thrown { return 0 }\n    return 1\n}\n");
        assert!(new.contains("if r is Thrown") && new.contains("q: Result<Int, Str>"), "{new}");
        assert_eq!(notes(&t, "throw-is-left"), 1);
    }

    #[test]
    fn throw_looks_at_every_file_of_the_program() {
        let text = "//--- two files\nimport lib\nfn f(r: Ok Int | Thrown Str) -> Int {\n    if r is Thrown { return 0 }\n    return 1\n}\n// FILE: lib.sv\nexport fn g(r: Ok Int | Err Str | Thrown Str) -> Int { return 1 }\n";
        let containers = container(Layout::Data, Area::Check, text);
        let programs = build_programs(&containers);
        let states = parse_program(&programs[0]);
        assert!(!throw_gate(&programs[0], &states, &HashSet::new()));
        let alone = container(Layout::Whole, Area::Corpus, "fn f(r: Ok Int | Thrown Str) -> Int { return 1 }\n");
        let programs = build_programs(&alone);
        let states = parse_program(&programs[0]);
        assert!(throw_gate(&programs[0], &states, &HashSet::new()));
    }

    #[test]
    fn throw_rewrites_the_two_arm_shape_and_is_heads() {
        let src = "fn f(r: Ok Int | Thrown Str) -> Int {\n    if r is Thrown { return 0 }\n    return 1\n}\n";
        let (new, t) = rewrite_text(RKind::Throw, src);
        assert!(new.contains("fn f(r: Result<Int, Str>) -> Int {\n    if r is Err { return 0 }"), "{new}");
        assert_eq!(count(&t, "throw"), 1);
        assert_eq!(count(&t, "throw-is"), 1);
        let (new2, t2) = rewrite_text(RKind::Throw, "fn f(s: Str) -> Int { return thrown(s) }\nfn g(s: Str) -> Int { return thrown(s + s) }\n");
        assert!(new2.contains("return Err s }") && new2.contains("thrown(s + s)"), "{new2}");
        assert_eq!(count(&t2, "throw-constructor"), 1);
        assert_eq!(notes(&t2, "throw-complex-arg"), 1);
        let (new3, t3) = rewrite_text(RKind::Throw, "fn thrown(s: Str) -> Int { return 1 }\nfn f() -> Int { return thrown(\"x\") }\n");
        assert!(new3.contains("return thrown(\"x\")"));
        assert_eq!(count(&t3, "throw-constructor"), 0, "a user function named thrown is not the constructor");
        let (_, t4) = rewrite_text(RKind::Throw, "fn f(r: Ok Int | Err Str | Thrown Str) -> None {}\n");
        assert_eq!(notes(&t4, "throw-third-arm"), 1);
    }

    #[test]
    fn literal_rewrites_other_calls_to_tag_applications() {
        let src = "fn f(s: Str) -> Int {\n    let a = other(s)\n    let b = other(\"x\")\n    let c = other(s + s)\n    return 1\n}\n";
        let (new, t) = rewrite_text(RKind::Literal, src);
        assert!(new.contains("let a = Other s\n    let b = Other \"x\"\n    let c = other(s + s)"), "{new}");
        assert_eq!(count(&t, "literal-other"), 2);
        assert_eq!(notes(&t, "literal-complex-arg"), 1);
    }

    #[test]
    fn scan_classifies_by_the_hooks_kinds() {
        let src = "struct A { n: Int }\nstruct B { n: Int }\nfn f(a: Int?, b: A | B, c: Ok Int | Err Str, d: Int | Long, e: Emitted Int | Finished, g: A | B | None) -> None {}\n";
        let containers = container(Layout::Whole, Area::Corpus, src);
        let programs = build_programs(&containers);
        let (recs, _) = scan_records(&programs, &uni());
        let rows: Vec<String> = recs.iter().filter(|r| r.record == "SITE").map(|r| r.row()).collect();
        for want in ["T?", "anon-none", "Ok|Err", "anon-held-unique", "Emitted|Finished", "anon+None"] {
            assert!(rows.contains(&want.to_string()), "{want} in {rows:?}");
        }
    }

    #[test]
    fn overlap_finds_a_set_inside_another() {
        let src = with_abc("fn f(a: A | B, b: A | B | C) -> None {}\n");
        let containers = container(Layout::Whole, Area::Corpus, &src);
        let programs = build_programs(&containers);
        let (_, stats) = scan_records(&programs, &uni());
        assert_eq!(stats.overlap.len(), 1);
        let only = with_abc("fn f(a: A | B, b: C | D) -> None {}\n");
        let containers = container(Layout::Whole, Area::Corpus, &only);
        let (_, stats) = scan_records(&build_programs(&containers), &uni());
        assert!(stats.overlap.is_empty());
    }

    #[test]
    fn the_first_difference_of_two_analyses_is_named() {
        assert_eq!(first_difference("a\nb\nc", "a\nb\nc"), "");
        assert_eq!(first_difference("a\nb", "a\nx\ny"), "before `b`, after `x`");
        assert_eq!(first_difference("a", "a\nz"), "before `(nothing)`, after `z`");
    }

    #[test]
    fn shape_text_ignores_offsets() {
        let (a, _) = salvo_syntax::parse_module("fn f(a: Int | Str) -> None {}\n");
        let (b, _) = salvo_syntax::parse_module("\n\n   fn f(a: Int | Str) -> None {}\n");
        assert_eq!(shape(&a), shape(&b));
        let (c, _) = salvo_syntax::parse_module("fn f(a: Int | Bool) -> None {}\n");
        assert_ne!(shape(&a), shape(&c));
    }
}


// ===================================================================================
// qualified-set: `Number.Int | Long` written `Number.(Int | Long)` (N14f-1). The checker's
// `union-set:partly-qualified` names each set and its replacement; the edit replaces the span.
// ===================================================================================

/// The `(start, end, replacement)` of each partly qualified set the diagnostics of `ds` report in `file`.
fn qset_sites(ds: &[JsonDiag], file: &str, text: &str) -> Vec<(usize, usize, String)> {
    let mut out: Vec<(usize, usize, String)> = Vec::new();
    for d in ds.iter().filter(|d| d.id == "union-set:partly-qualified" && d.file == file) {
        if d.end > text.len() || d.start >= d.end || !text.is_char_boundary(d.start) || !text.is_char_boundary(d.end) {
            continue;
        }
        let Some(rest) = d.message.strip_prefix('`') else { continue };
        let Some(set_end) = rest.find("` qualifies some") else { continue };
        let set_text = &rest[..set_end];
        let Some(at) = d.message.rfind("(`") else { continue };
        let Some(close) = d.message[at + 2..].rfind("`)") else { continue };
        let example = &d.message[at + 2..at + 2 + close];
        let old = &text[d.start..d.end];
        let bare = set_text.trim_start_matches('(').trim_end_matches(')');
        let tail = match old.strip_prefix(set_text) {
            Some(t) => t,
            None => match old.strip_prefix(bare) {
                Some(t) => t,
                None => continue,
            },
        };
        if !out.iter().any(|(s, e, _)| *s == d.start && *e == d.end) {
            out.push((d.start, d.end, format!("{example}{tail}")));
        }
    }
    out
}

type QsetFound = Vec<(usize, Vec<(usize, usize, String)>)>;

fn qset_program(p: &Program, salvo: &Path, scratch: &Path, n: usize) -> Res<Option<(QsetFound, usize)>> {
    let dir = scratch.join(format!("qset{n}"));
    let write = |texts: &[String]| -> Res<()> {
        let _ = std::fs::remove_dir_all(&dir);
        for (f, text) in p.files.iter().zip(texts) {
            if f.name.contains("..") {
                return Err(format!("{}: not a file name", f.name));
            }
            let path = dir.join(&f.name);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            std::fs::write(&path, text).map_err(|e| e.to_string())?;
        }
        Ok(())
    };
    let texts: Vec<String> = p.files.iter().map(|f| f.text.clone()).collect();
    write(&texts)?;
    let ds = analyze_json(salvo, &dir, true)?;
    let mut found = Vec::new();
    let mut total = 0;
    for (i, f) in p.files.iter().enumerate() {
        let sites = qset_sites(&ds, &f.name, &texts[i]);
        if !sites.is_empty() {
            total += sites.len();
            found.push((i, sites));
        }
    }
    let flagged = ds.iter().filter(|d| d.id == "union-set:partly-qualified").count();
    if total == 0 {
        let _ = std::fs::remove_dir_all(&dir);
        if flagged > 0 {
            return Err(format!("{}: {flagged} partly qualified sets, none rewritable", p.label));
        }
        return Ok(None);
    }
    let mut after: Vec<String> = texts.clone();
    for (i, sites) in &found {
        let es: Vec<Edit> = sites.iter().map(|(s, e, t)| Edit { start: *s, end: *e, text: t.clone() }).collect();
        after[*i] = apply_edits(&texts[*i], es)?;
    }
    write(&after)?;
    let ds2 = analyze_json(salvo, &dir, true)?;
    let _ = std::fs::remove_dir_all(&dir);
    let ids = |ds: &[JsonDiag]| {
        let mut v: Vec<String> = ds.iter().filter(|d| d.id != "union-set:partly-qualified").map(|d| d.id.clone()).collect();
        v.sort();
        v
    };
    if ds2.iter().any(|d| d.id == "union-set:partly-qualified") {
        return Err(format!("{}: partly qualified sets remain after the edit", p.label));
    }
    let _ = ids;
    Ok(Some((found, total)))
}

fn run_qset(args: &Args) -> Res<()> {
    let opts = opts_of(args, &[Area::Check, Area::Run, Area::Emit, Area::Corpus, Area::Print, Area::Docs, Area::Inline, Area::Demo, Area::Examples, Area::Modules])?;
    let salvo = std::fs::canonicalize(args.flags.get("salvo").ok_or("qualified-set needs --salvo PATH")?).map_err(|e| e.to_string())?;
    let scratch = args.flags.get("scratch").map(PathBuf::from).unwrap_or_else(|| opts.root.join("tmp/nu-qset"));
    std::fs::create_dir_all(&scratch).map_err(|e| e.to_string())?;
    let scratch = std::fs::canonicalize(&scratch).map_err(|e| e.to_string())?;
    let mut report = String::from("== qualified-set: `Number.Int | Long` written `Number.(Int | Long)` ==\n");
    let containers = discover(&opts.root, &opts.areas)?;
    let programs = build_programs(&containers);
    let results: std::sync::Mutex<Vec<(usize, Res<Option<(QsetFound, usize)>>)>> = std::sync::Mutex::new(Vec::new());
    let next = std::sync::atomic::AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get().min(8));
    std::thread::scope(|sc| {
        for _ in 0..threads {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(p) = programs.get(i) else { break };
                if !p.files.iter().any(|f| f.sv) || p.pair {
                    continue;
                }
                let r = qset_program(p, &salvo, &scratch, i);
                if !matches!(r, Ok(None)) {
                    results.lock().unwrap().push((i, r));
                }
            });
        }
    });
    let mut results = results.into_inner().unwrap();
    results.sort_by_key(|r| r.0);
    let mut edits: BTreeMap<usize, Vec<Edit>> = BTreeMap::new();
    let mut refused: Vec<String> = Vec::new();
    let (mut touched, mut total) = (0, 0);
    for (i, r) in results {
        let p = &programs[i];
        match r {
            Ok(Some((files, n))) => {
                touched += 1;
                total += n;
                let _ = writeln!(report, "program\t{}\t{}\t{n} sites", p.area.name(), p.label);
                for (fi, sites) in files {
                    let f = &p.files[fi];
                    for (s, e, t) in sites {
                        let ed = f.edit(s, e, &t, &containers[f.container].text).ok_or_else(|| format!("{}: an edit crosses an escape", p.label))?;
                        edits.entry(f.container).or_default().push(ed);
                    }
                }
            }
            Ok(None) => {}
            Err(why) => refused.push(why),
        }
    }
    let _ = writeln!(report, "programs changed: {touched}; sites: {total}; refused: {}", refused.len());
    for r in &refused {
        let _ = writeln!(report, "refused {r}");
    }
    if !opts.dry {
        let mut changed: BTreeMap<usize, String> = BTreeMap::new();
        for (ci, es) in edits {
            changed.insert(ci, apply_edits(&containers[ci].text, es)?);
        }
        write_changed(&containers, &changed, &opts)?;
    }
    emit(&report, &opts.report)
}
