//! The fixtures: `fixtures/<case>/before` rewritten must equal `fixtures/<case>/after`, a second run
//! over the result must change nothing, and a run over `after` must change nothing either.
//! A case may carry `table.json` (the std table rows it applies) and `groups` (a rule-group list).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use naming_migrate::driver::{Groups, Options, Walker};
use naming_migrate::table::Table;

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("naming-fixtures").join(name);
    if dir.exists() {
        fs::remove_dir_all(&dir).unwrap();
    }
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let (src, dst) = (entry.path(), to.join(entry.file_name()));
        if src.is_dir() {
            copy_tree(&src, &dst);
        } else {
            fs::copy(&src, &dst).unwrap();
        }
    }
}

fn read_tree(root: &Path) -> BTreeMap<String, String> {
    fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<String, String>) {
        for entry in fs::read_dir(dir).unwrap() {
            let p = entry.unwrap().path();
            if p.is_dir() {
                walk(root, &p, out);
            } else if let Ok(text) = fs::read_to_string(&p) {
                out.insert(p.strip_prefix(root).unwrap().display().to_string(), text);
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(root, root, &mut out);
    out
}

fn options(case: &Path) -> Options {
    let table = match fs::read_to_string(case.join("table.json")) {
        Ok(json) => Table::parse(&json).unwrap(),
        Err(_) => Table::empty(),
    };
    let groups = match fs::read_to_string(case.join("groups")) {
        Ok(list) => Groups::parse(list.trim()).unwrap(),
        Err(_) => Groups::all(),
    };
    Options::new(table, groups)
}

/// Runs the tool over `dir` and writes what changed; returns how many files changed.
fn rewrite(dir: &Path, opts: &Options) -> usize {
    let mut walker = Walker::new(opts, true);
    walker.path(dir).unwrap();
    let mut changed = 0;
    for f in &walker.run.files {
        assert!(f.skipped.is_none(), "{} was skipped: {:?}", f.rel, f.skipped);
        if f.changed() {
            fs::write(&f.path, &f.rewritten).unwrap();
            changed += 1;
        }
    }
    changed
}

fn cases() -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(fixtures())
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().join("before").is_dir())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    names.sort();
    names
}

#[test]
fn every_fixture_rewrites_to_its_after() {
    let names = cases();
    assert!(names.len() >= 8, "fixtures are missing: {names:?}");
    let mut failures = Vec::new();
    for name in &names {
        let case = fixtures().join(name);
        let opts = options(&case);
        let work = scratch(name).join("work");
        copy_tree(&case.join("before"), &work);
        rewrite(&work, &opts);
        let got = read_tree(&work);
        let want = read_tree(&case.join("after"));
        if got != want {
            let mut why = String::new();
            for (path, text) in &want {
                match got.get(path) {
                    None => why.push_str(&format!("  {path}: missing\n")),
                    Some(g) if g != text => why.push_str(&format!("  {path} differs:\n--- got\n{g}\n--- want\n{text}\n")),
                    _ => {}
                }
            }
            for path in got.keys().filter(|p| !want.contains_key(*p)) {
                why.push_str(&format!("  {path}: not expected\n"));
            }
            failures.push(format!("{name}:\n{why}"));
            continue;
        }
        // Idempotent: a second run over the result changes nothing.
        let again = rewrite(&work, &opts);
        if again != 0 {
            failures.push(format!("{name}: a second run changed {again} file(s)"));
        }
        // And `after` is a fixed point.
        let after = scratch(name).join("after");
        copy_tree(&case.join("after"), &after);
        let moved = rewrite(&after, &opts);
        if moved != 0 {
            failures.push(format!("{name}: running over `after` changed {moved} file(s)"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a_rule_group_off_leaves_its_forms() {
    let case = fixtures().join("selectors");
    let work = scratch("selectors-groups").join("work");
    copy_tree(&case.join("before"), &work);
    let opts = Options::new(Table::empty(), Groups::parse("paths").unwrap());
    rewrite(&work, &opts);
    let got = read_tree(&work);
    let text = &got["selectors.sv"];
    assert!(text.contains("import std/fs"), "paths still rewrite");
    assert!(text.contains("size@core.list(xs)"), "selectors stay when their group is off");
    assert!(text.contains("by auto/eq"), "the `by` forms are the paths group's");
}
