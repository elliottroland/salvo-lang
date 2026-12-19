//! Test data files: one `.sv` file holding many programs (`//--- name`), each
//! with files of its own (`// FILE: name`) — the format of the check data and
//! the run data. Each program is analysed on its own over the standard
//! library (through a warmed check cache) and rewritten in place.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use salvo_core::CheckCache;

use crate::driver::{finish, FileResult, Options, Prepared};
use crate::edit::Edit;
use crate::syntax::{Note, Out};

/// One file of one program, as a byte range of the data file.
struct CaseFile {
    name: String,
    start: usize,
    end: usize,
}

struct Case {
    name: String,
    files: Vec<CaseFile>,
}

/// Whether `text` is a data file (it has a `//---` header).
pub fn is_data_file(text: &str) -> bool {
    text.lines().any(|l| l.starts_with("//---"))
}

fn split(text: &str) -> Vec<Case> {
    let mut cases: Vec<Case> = Vec::new();
    let mut offset = 0usize;
    // The text before the first header is a program of its own (the harness reads it so).
    let first = text.lines().position(|l| l.trim().starts_with("//---")).unwrap_or(0);
    let head_len: usize = text.split_inclusive('\n').take(first).map(str::len).sum();
    let has_head = !text[..head_len].trim().is_empty();
    let mut current: Option<Case> = has_head.then(|| Case { name: "(before the first header)".to_string(), files: Vec::new() });
    let mut open: Option<CaseFile> = has_head.then(|| CaseFile { name: "main.sv".to_string(), start: 0, end: 0 });
    let close = |open: &mut Option<CaseFile>, case: &mut Option<Case>, at: usize| {
        if let (Some(mut f), Some(c)) = (open.take(), case.as_mut()) {
            f.end = at;
            c.files.push(f);
        }
    };
    for line in text.split_inclusive('\n') {
        let t = line.trim_end_matches(['\n', '\r']);
        if let Some(name) = t.strip_prefix("//---") {
            close(&mut open, &mut current, offset);
            if let Some(c) = current.take() {
                cases.push(c);
            }
            current = Some(Case { name: name.trim().to_string(), files: Vec::new() });
            open = Some(CaseFile { name: "main.sv".to_string(), start: offset + line.len(), end: 0 });
        } else if let Some(name) = t.strip_prefix("// FILE:") {
            if current.is_some() {
                close(&mut open, &mut current, offset);
                open = Some(CaseFile { name: name.trim().to_string(), start: offset + line.len(), end: 0 });
            }
        }
        offset += line.len();
    }
    close(&mut open, &mut current, offset);
    if let Some(c) = current.take() {
        cases.push(c);
    }
    cases
}

/// A scratch directory inside the repository (AGENTS.md: scratch stays in the repo).
fn scratch() -> PathBuf {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tmp/naming-migrate-scratch");
    std::fs::create_dir_all(&dir).expect("scratch directory");
    dir.canonicalize().expect("scratch directory")
}

/// A cache holding the checked standard library, to clone per program.
pub fn warm_cache() -> CheckCache {
    salvo_cli::analysis::warm_std_cache("")
}

pub fn run_data_file(path: &Path, rel: &str, text: &str, opts: &Options, warm: &CheckCache) -> FileResult {
    let cases = split(text);
    let scratch = scratch();
    let mut edits: Vec<Edit> = Vec::new();
    let mut notes: Vec<Note> = Vec::new();
    let mut unchecked = 0usize;
    let mut skipped_cases: Vec<String> = Vec::new();
    for case in &cases {
        let mut overlay: HashMap<PathBuf, String> = HashMap::new();
        let mut at: Vec<(&CaseFile, PathBuf)> = Vec::new();
        for (k, f) in case.files.iter().enumerate() {
            // a later file of the same name replaces an earlier one (the implicit `main.sv` before a `FILE: main.sv`)
            if !f.name.ends_with(".sv") || case.files[k + 1..].iter().any(|g| g.name == f.name) {
                continue;
            }
            let p = scratch.join(&f.name);
            overlay.insert(p.clone(), text[f.start..f.end].to_string());
            at.push((f, p));
        }
        if overlay.is_empty() {
            continue;
        }
        let mut cache = warm.clone();
        let analysis = match salvo_cli::analysis::analyze_for_document_cached(&scratch.join("main.sv"), &scratch, &overlay, &mut cache) {
            Ok(a) => a,
            Err(e) => {
                skipped_cases.push(format!("{}: {e}", case.name));
                continue;
            }
        };
        let prep = match Prepared::new(&analysis, opts, false) {
            Ok(p) => p,
            Err(e) => {
                skipped_cases.push(format!("{}: {e}", case.name));
                continue;
            }
        };
        for (f, p) in &at {
            let rel_name = p.strip_prefix(&scratch).unwrap().display().to_string();
            let Some(idx) = analysis.program.files.iter().position(|pf| pf.name == rel_name && pf.doc_example.is_none()) else { continue };
            if !prep.checks(idx) {
                unchecked += 1;
                notes.push(Note { kind: "case-unchecked", offset: f.start, msg: format!("program `{}` ({}) does not check: syntactic rewrites only", case.name, f.name) });
            }
            match prep.out_for(idx) {
                Ok(out) => {
                    edits.extend(out.edits.into_iter().map(|e| Edit { start: e.start + f.start, end: e.end + f.start, ..e }));
                    notes.extend(out.notes.into_iter().map(|n| Note { offset: n.offset + f.start, ..n }));
                }
                Err(e) => skipped_cases.push(format!("{} ({}): {e}", case.name, f.name)),
            }
        }
    }
    if opts.recheck {
        let allowed: Vec<Edit> = edits.iter().filter(|e| opts.groups.allows(e.kind)).cloned().collect();
        recheck(&cases, text, &allowed, &mut notes, warm, &scratch);
    }
    let mut res = FileResult {
        rel: rel.to_string(),
        path: path.to_path_buf(),
        original: text.to_string(),
        rewritten: text.to_string(),
        edits: Vec::new(),
        notes: Vec::new(),
        checks: Some(unchecked == 0),
        skipped: None,
        attempt: None,
    };
    notes.extend(skipped_cases.into_iter().map(|m| Note { kind: "case-skipped", offset: 0, msg: m }));
    finish(&mut res, Out { edits, notes }, opts, unchecked == 0);
    res
}

/// Applies `edits` to every program of the data file and analyzes each again: a program that checked before and
/// does not now is reported. A program that did not check before has nothing to lose.
fn recheck(cases: &[Case], text: &str, edits: &[Edit], notes: &mut Vec<Note>, warm: &CheckCache, scratch: &Path) {
    let Ok(rewritten) = crate::edit::apply(text, &edits.iter().cloned().filter(|e| !matches!(e.kind, crate::edit::Kind::DeclDrop)).collect::<Vec<_>>()) else { return };
    // offsets move with the edits: map each file's range through them
    let shift = |at: usize| -> usize {
        let mut delta = 0isize;
        for e in edits {
            if e.end <= at {
                delta += e.text.len() as isize - (e.end - e.start) as isize;
            }
        }
        (at as isize + delta) as usize
    };
    for case in cases {
        let mut before: HashMap<PathBuf, String> = HashMap::new();
        let mut after: HashMap<PathBuf, String> = HashMap::new();
        for (k, f) in case.files.iter().enumerate() {
            if !f.name.ends_with(".sv") || case.files[k + 1..].iter().any(|g| g.name == f.name) {
                continue;
            }
            let p = scratch.join(&f.name);
            before.insert(p.clone(), text[f.start..f.end].to_string());
            after.insert(p, rewritten[shift(f.start)..shift(f.end)].to_string());
        }
        if before.is_empty() || before == after {
            continue;
        }
        let errors = |overlay: &HashMap<PathBuf, String>| -> Option<usize> {
            let mut cache = warm.clone();
            let a = salvo_cli::analysis::analyze_for_document_cached(&scratch.join("main.sv"), scratch, overlay, &mut cache).ok()?;
            if std::env::var_os("NAMING_MIGRATE_DEBUG").is_some() {
                for d in a.diagnostics.iter().filter(|d| d.is_error()) {
                    eprintln!("recheck {}: {}", a.program.files.get(d.file).map_or("?", |f| f.name.as_str()), d.message);
                }
            }
            Some(a.diagnostics.iter().filter(|d| d.is_error() && a.program.files.get(d.file).is_some_and(|f| f.doc_example.is_none())).count())
        };
        if let (Some(b), Some(a)) = (errors(&before), errors(&after)) {
            if a > b {
                notes.push(Note { kind: "recheck", offset: case.files.first().map_or(0, |f| f.start), msg: format!("program `{}` had {b} error(s) and has {a} after the rewrite", case.name) });
            }
        }
    }
}
