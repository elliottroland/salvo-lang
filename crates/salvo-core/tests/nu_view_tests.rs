//! The view listing hook (`SALVO_NU_VIEW`, named-unions build N23b): a program with one
//! site of each kind it records, and the hook off by default (`nu_view_off_tests.rs`).

use std::sync::Once;

fn listing(name: &str) -> String {
    static SET: Once = Once::new();
    let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("nu_view_listing-{}.tsv", std::process::id()));
    SET.call_once(|| {
        let _ = std::fs::remove_file(&path);
        std::env::set_var("SALVO_NU_VIEW", &path);
    });
    let _ = name;
    std::fs::read_to_string(&path).unwrap_or_default()
}

fn run(src: &str) {
    listing("start");
    let checked = salvo_testkit::front::check(&[("main.sv", src)]);
    assert!(checked.errors().is_empty(), "{:?}", checked.errors());
}

/// Records of `kind` in `main.sv`, as `line:detail`.
fn records(kind: &str) -> Vec<String> {
    listing("read")
        .lines()
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(|f| f.len() == 7 && f[0] == kind && f[2].starts_with("main.sv:"))
        .map(|f| format!("{}:{}", f[2].trim_start_matches("main.sv:"), f[4]))
        .collect()
}

const PROGRAM: &str = r#"
type Number = Int | Long | Double
type Json = Str | Num Int | Nul

fn f(x: Int) [] -> Str { return "int" }
fn f(x: Number) [] -> Str { return "number" }

fn payload(r: Result<Int, Str>) [] -> Int {
    if r is Ok {
        return r + 1
    }
    return 0
}

fn pick() [] -> Str {
    let o: Number = 3
    if o is Int {
        return f(o)
    }
    return "other"
}

fn write() [] -> Int {
    let o: Number = 3
    if o is Int {
        o++
    }
    return 0
}

fn copy_scalar() [] -> Int {
    let o: Number = 3
    if o is Int {
        let n = o
        return n
    }
    return 0
}

fn retype() [] -> Number {
    let o: Number = 3
    if o is Int {
        return o :: Number.Int
    }
    return 5
}

fn kept(r: Result<Int, Str>) [] -> Int {
    let v = r ?: return 0
    return v
}
"#;

#[test]
fn a_payload_read_of_a_narrowed_name_is_a_p_record() {
    run(PROGRAM);
    let p = records("P");
    assert!(p.iter().any(|r| r.ends_with(":r")), "{p:?}");
    assert!(p.iter().any(|r| r.ends_with(":o")), "{p:?}");
}

#[test]
fn a_narrowed_name_with_a_payload_and_a_union_candidate_is_a_b_record() {
    run(PROGRAM);
    let b = records("B");
    assert!(b.iter().any(|r| r.ends_with(":o")), "{b:?}");
}

#[test]
fn a_write_through_a_view_is_a_w_record() {
    run(PROGRAM);
    assert!(!records("W").is_empty(), "{:?}", listing("w"));
}

#[test]
fn a_let_of_a_view_is_an_l_record() {
    run(PROGRAM);
    assert!(!records("L").is_empty());
}

#[test]
fn a_retype_of_an_arm_is_an_r_record() {
    run(PROGRAM);
    assert!(!records("R").is_empty());
}

#[test]
fn a_pick_the_written_arm_would_change_is_a_b_bang_record() {
    run(PROGRAM);
    let b = records("B!");
    assert!(b.iter().any(|r| r.ends_with(":o")), "{b:?}");
}

/// [pick-kept-binder] A pick's kept value is its generated binder, a copy or a move of the
/// arm's payload: no `?:` keeps a view.
#[test]
fn a_pick_keeps_no_view() {
    run(PROGRAM);
    assert!(records("K").is_empty(), "{:?}", records("K"));
}
