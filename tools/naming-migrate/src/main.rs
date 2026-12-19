//! `naming-migrate [OPTIONS] PATH...`: the naming build's migration tool (NAMING_PLAN.md, P5).
//!
//! A dry run unless `--write` or `--out` says otherwise: it prints what it would change.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::ExitCode;

use naming_migrate::driver::{Groups, Options, Walker};
use naming_migrate::table::Table;

const HELP: &str = "naming-migrate [OPTIONS] PATH...

PATH is a project directory (one with a salvo.toml), a directory of files, or one file:
.sv (a program, or test data with `//---` cases), .md (fenced salvo blocks), .rs with --rust.

  --table FILE    the std table (python3 tools/naming-table.py --json FILE); without it no std rename applies
  --only LIST     rule groups: paths, selectors, ctors, renames, namespaces, members, modules, all (default all)
  --write         rewrite the files in place
  --out DIR       write the rewritten files under DIR, leave the tree alone
  --check         exit 1 when any file would change
  --rust          also rewrite Salvo inside the string literals of .rs files
  --notes         print every note (what the tool could not decide)
  --recheck       analyze each rewritten test program again; report one that checked before and no longer does
                  (only meaningful for rules the current std accepts: paths, selectors)
  --explain F:N   print the call table of line N of file F of the project at PATH (debugging)
";

fn main() -> ExitCode {
    let mut table = Table::empty();
    let mut groups = Groups::all();
    let mut paths: Vec<PathBuf> = Vec::new();
    let mut out: Option<PathBuf> = None;
    let (mut write, mut rust, mut check, mut notes, mut recheck) = (false, false, false, false, false);
    let mut explain: Option<(String, usize)> = None;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--table" => {
                let p = args.next().expect("--table FILE");
                table = match Table::parse(&std::fs::read_to_string(&p).expect("table file")) {
                    Ok(t) => t,
                    Err(e) => {
                        eprintln!("{p}: {e}");
                        return ExitCode::from(2);
                    }
                };
            }
            "--only" => match Groups::parse(&args.next().expect("--only LIST")) {
                Ok(g) => groups = g,
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::from(2);
                }
            },
            "--out" => out = Some(PathBuf::from(args.next().expect("--out DIR"))),
            "--write" => write = true,
            "--check" => check = true,
            "--rust" => rust = true,
            "--notes" => notes = true,
            "--recheck" => recheck = true,
            "--explain" => {
                let spec = args.next().expect("--explain FILE:LINE");
                let (f, l) = spec.rsplit_once(':').expect("FILE:LINE");
                explain = Some((f.to_string(), l.parse().expect("line")));
            }
            "-h" | "--help" => {
                print!("{HELP}");
                return ExitCode::SUCCESS;
            }
            other => paths.push(PathBuf::from(other)),
        }
    }
    if paths.is_empty() {
        eprint!("{HELP}");
        return ExitCode::from(2);
    }
    let opts = Options { table, groups, recheck };
    if let Some((file, line)) = explain {
        for dir in &paths {
            match naming_migrate::driver::explain(dir, &file, line) {
                Ok(text) => print!("{text}"),
                Err(e) => eprintln!("{e}"),
            }
        }
        return ExitCode::SUCCESS;
    }
    let mut walker = Walker::new(&opts, rust);
    for p in &paths {
        if let Err(e) = walker.path(p) {
            eprintln!("{}: {e}", p.display());
            return ExitCode::from(2);
        }
    }
    let run = &walker.run;
    let mut counts = BTreeMap::new();
    let mut note_kinds: BTreeMap<&'static str, usize> = BTreeMap::new();
    let (mut changed, mut skipped, mut unchecked) = (0usize, 0usize, 0usize);
    for line in &run.rows_left {
        println!("ROW-LEFT {line}");
    }
    for r in &run.files {
        for e in &r.edits {
            *counts.entry(e.kind).or_insert(0usize) += 1;
        }
        if let Some(s) = &r.skipped {
            skipped += 1;
            println!("SKIPPED {}: {s}", r.rel);
        }
        if r.checks == Some(false) {
            unchecked += 1;
            println!("UNCHECKED {}", r.rel);
        }
        for n in &r.notes {
            *note_kinds.entry(n.kind).or_insert(0) += 1;
            if notes || !matches!(n.kind, "unchecked-name" | "case-unchecked") {
                println!("NOTE {} {} @{}: {}", r.rel, n.kind, n.offset, n.msg);
            }
        }
        if let (Some(a), Some(o)) = (&r.attempt, &out) {
            let dest = o.join(format!("{}.attempt", r.rel));
            std::fs::create_dir_all(dest.parent().unwrap()).unwrap();
            std::fs::write(dest, a).unwrap();
        }
        if r.changed() {
            changed += 1;
            println!("CHANGED {} ({} edits)", r.rel, r.edits.len());
            if let Some(o) = &out {
                let dest = o.join(&r.rel);
                std::fs::create_dir_all(dest.parent().unwrap()).unwrap();
                std::fs::write(dest, &r.rewritten).unwrap();
            }
            if write {
                std::fs::write(&r.path, &r.rewritten).unwrap();
            }
        }
    }
    for (k, n) in &counts {
        println!("{n:6} {}", k.label());
    }
    for (k, n) in &note_kinds {
        println!("NOTES {n:5} {k}");
    }
    println!("FILES {} read, {changed} changed, {skipped} skipped, {unchecked} not checking", run.files.len());
    if check && changed > 0 {
        return ExitCode::from(1);
    }
    ExitCode::SUCCESS
}
