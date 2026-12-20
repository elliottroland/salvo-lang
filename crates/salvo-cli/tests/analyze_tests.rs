//! Integration tests for `salvo analyze` [cli-analyze]: parse + resolve +
//! check without code generation, text/JSON diagnostics, exit codes.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

/// Creates a fresh source directory under the target tmp dir.
fn src_dir(test: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("analyze_{test}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn salvo(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_salvo"))
        // [kt-std-library] The compiled std is cached in the test target.
        .env("SALVO_CACHE_DIR", concat!(env!("CARGO_TARGET_TMPDIR"), "/salvo-cache"))
        .args(args)
        .output()
        .expect("failed to run salvo")
}

const CLEAN: &str = "fn main() [use] {\n    use StdConsole()\n    println(\"hello\")\n}\n";

#[test]
fn clean_program_exits_zero() {
    let dir = src_dir("clean");
    fs::write(dir.join("main.sv"), CLEAN).unwrap();
    let out = salvo(&["analyze", "--src", dir.to_str().unwrap()]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "stderr: {stderr}");
    assert!(stderr.contains("no errors"), "stderr: {stderr}");
}

/// [diag-id] A diagnostic's id shows only under `-v`: in the text
/// (`error[id]:`) and as the JSON's `"id"`.
#[test]
fn ids_are_shown_only_under_verbose() {
    let dir = src_dir("ids");
    fs::write(dir.join("main.sv"), "fn main() [] -> None {\n    let x = 1!\n}\n").unwrap();
    let src = dir.to_str().unwrap();
    let id = "assert-op:postfix-bang";
    let plain = String::from_utf8_lossy(&salvo(&["analyze", "--src", src]).stderr).to_string();
    assert!(plain.contains("error: a postfix `!`") && !plain.contains(id), "{plain}");
    let verbose = String::from_utf8_lossy(&salvo(&["-v", "analyze", "--src", src]).stderr).to_string();
    assert!(verbose.contains(&format!("error[{id}]: a postfix `!`")), "{verbose}");
    let json = String::from_utf8_lossy(&salvo(&["analyze", "-v", "--format", "json", "--src", src]).stdout).to_string();
    assert!(json.contains(&format!("\"id\": \"{id}\"")), "{json}");
    let json = String::from_utf8_lossy(&salvo(&["analyze", "--format", "json", "--src", src]).stdout).to_string();
    assert!(!json.contains("\"id\""), "{json}");
}

/// [body-member] A member left in a type's body is accepted unless the test-only
/// switch `SALVO_REFUSE_BODY_MEMBERS` is set, which turns the refusal on through
/// `expand_file`, for a body inside a `namespace` block too.
#[test]
fn the_body_member_switch_refuses_members_in_type_bodies() {
    let dir = src_dir("body_member_switch");
    fs::write(
        dir.join("main.sv"),
        "struct Json {\n    text: Str\n\n    fn to_str(json: Json) -> Str {\n        return json.text\n    }\n}\n\nnamespace Shapes {\n    struct Pool {\n        n: Int\n\n        fn size(p: Shapes.Pool) -> Int {\n            return p.n\n        }\n    }\n}\n",
    )
    .unwrap();
    let src = dir.to_str().unwrap();
    let off = String::from_utf8_lossy(&salvo(&["analyze", "--src", src]).stderr).to_string();
    assert!(off.contains("no errors"), "{off}");
    let on = Command::new(env!("CARGO_BIN_EXE_salvo"))
        .env("SALVO_CACHE_DIR", concat!(env!("CARGO_TARGET_TMPDIR"), "/salvo-cache"))
        .env("SALVO_REFUSE_BODY_MEMBERS", "1")
        .args(["-v", "analyze", "--src", src])
        .output()
        .expect("failed to run salvo");
    let on = String::from_utf8_lossy(&on.stderr).to_string();
    assert!(on.contains("error[body-member:fn]") && on.contains("fn Json.to_str(…)") && on.contains("fn Pool.size(…)"), "{on}");
}

/// [path-slash] A module named on its own without the trailing `/` is accepted
/// unless the test-only switch `SALVO_REFUSE_UNMARKED_MODULE_IMPORT` is set,
/// which makes it an error naming the `/` form; a marked import and an import
/// of a member pass either way.
#[test]
fn the_unmarked_module_import_switch_names_the_slash_form() {
    let dir = src_dir("unmarked_module_switch");
    fs::create_dir_all(dir.join("shop")).unwrap();
    fs::write(dir.join("shop/util.sv"), "export fn weigh(n: Int) -> Int {\n    return n + 1\n}\n").unwrap();
    fs::write(dir.join("shop.sv"), "export fn count(n: Int) -> Int {\n    return n\n}\n").unwrap();
    fs::write(dir.join("main.sv"), "import shop/util\nimport shop/count\n\nfn run() -> Int {\n    return weigh(count(1))\n}\n").unwrap();
    let src = dir.to_str().unwrap();
    let off = String::from_utf8_lossy(&salvo(&["analyze", "--src", src]).stderr).to_string();
    assert!(off.contains("no errors"), "{off}");
    let refuse = |src: &str| {
        let out = Command::new(env!("CARGO_BIN_EXE_salvo"))
            .env("SALVO_CACHE_DIR", concat!(env!("CARGO_TARGET_TMPDIR"), "/salvo-cache"))
            .env("SALVO_REFUSE_UNMARKED_MODULE_IMPORT", "1")
            .args(["-v", "analyze", "--src", src])
            .output()
            .expect("failed to run salvo");
        String::from_utf8_lossy(&out.stderr).to_string()
    };
    let on = refuse(src);
    assert!(on.contains("error[mod-import-module:unmarked]") && on.contains("write `import shop/util/`"), "{on}");
    assert!(!on.contains("import shop/count"), "{on}");
    fs::write(dir.join("main.sv"), "import shop/util/\nimport shop/count\n\nfn run() -> Int {\n    return weigh(count(1))\n}\n").unwrap();
    let marked = refuse(src);
    assert!(marked.contains("no errors"), "{marked}");
}

#[test]
fn type_errors_render_with_location_and_exit_nonzero() {
    let dir = src_dir("type_error");
    fs::write(
        dir.join("bad.sv"),
        "fn broken() -> Int {\n    let x: Int = \"hello\"\n    return x\n}\n",
    )
    .unwrap();
    let out = salvo(&["analyze", "--src", dir.to_str().unwrap()]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success());
    assert!(
        stderr.contains("expected `Int`, found `Str` --> bad.sv:2:18"),
        "stderr: {stderr}"
    );
    assert!(stderr.contains("1 error, 0 warnings"), "stderr: {stderr}");
}

#[test]
fn json_output_lists_structured_diagnostics() {
    let dir = src_dir("json");
    fs::write(
        dir.join("bad.sv"),
        "fn broken() -> Int {\n    let x: Int = \"hello\"\n    return x\n}\n",
    )
    .unwrap();
    let out = salvo(&[
        "analyze",
        "--src",
        dir.to_str().unwrap(),
        "--format",
        "json",
    ]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(!out.status.success());
    assert!(stdout.trim().starts_with('['), "stdout: {stdout}");
    assert!(stdout.trim().ends_with(']'), "stdout: {stdout}");
    assert!(stdout.contains("\"file\": \"bad.sv\""), "stdout: {stdout}");
    assert!(stdout.contains("\"line\": 2"), "stdout: {stdout}");
    assert!(stdout.contains("\"col\": 18"), "stdout: {stdout}");
    assert!(
        stdout.contains("\"severity\": \"error\""),
        "stdout: {stdout}"
    );
    // Message quotes (`Int`) survive; embedded double quotes are escaped.
    assert!(
        stdout.contains("\"message\": \"expected `Int`, found `Str`\""),
        "stdout: {stdout}"
    );
}

#[test]
fn json_output_is_empty_array_for_clean_program() {
    let dir = src_dir("json_clean");
    fs::write(dir.join("main.sv"), CLEAN).unwrap();
    let out = salvo(&[
        "analyze",
        "--src",
        dir.to_str().unwrap(),
        "--format",
        "json",
    ]);
    assert!(out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "[]");
}

// [diag-std-hidden] A program whose only errors are located in the embedded
// std. A project cannot reach std any more [std-root], so the construction is
// a `std = true` dependency adding a module under `std.core`: implicitly
// visible to std, it makes std's own `by auto` sites name two modules.
// Neither `analyze` nor a build lists a std position; each says so in one
// line and fails.
#[test]
fn errors_in_the_embedded_std_are_one_line() {
    let dir = src_dir("std_hidden");
    let fork = dir.join("salvo_modules/fork");
    fs::create_dir_all(fork.join("salvo/std/core/extra")).unwrap();
    fs::write(
        dir.join("salvo.toml"),
        "[project]\nname = \"app\"\nversion = \"0.1.0\"\n\n[build]\nmodules = \"salvo_modules\"\n\n\
         [dependencies]\nfork = \"0.1.0\"\n",
    )
    .unwrap();
    fs::write(
        fork.join("salvo.toml"),
        "[project]\nname = \"fork\"\nversion = \"0.1.0\"\nstd = true\n\n[build]\nsrc = \"salvo\"\n",
    )
    .unwrap();
    fs::write(fork.join("salvo/std/core/extra/auto.sv"), "export fn helper() [] -> Int {\n    return 1\n}\n").unwrap();
    fs::write(dir.join("main.sv"), "fn main() [] {\n    let _x = helper()\n}\n").unwrap();
    let line = "the standard library does not check with this program";
    let out = salvo(&["analyze", "--src", dir.to_str().unwrap()]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "stderr: {stderr}");
    assert!(stderr.contains(line), "stderr: {stderr}");
    assert!(!stderr.contains("--> std/"), "a std position was shown: {stderr}");
    assert!(stderr.contains("1 error, 0 warnings"), "stderr: {stderr}");
    let out = salvo(&["analyze", "--src", dir.to_str().unwrap(), "--format", "json"]);
    assert!(!out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "[]");
    assert!(String::from_utf8_lossy(&out.stderr).contains(line));
    let target = dir.with_file_name("analyze_std_hidden_out");
    let _ = fs::remove_dir_all(&target);
    let out = salvo(&["compile", "--backend", "rust", "--src", dir.to_str().unwrap(), "--target", target.to_str().unwrap()]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "stderr: {stderr}");
    assert!(stderr.contains(line), "stderr: {stderr}");
    assert!(!stderr.contains("--> std/"), "a std position was shown: {stderr}");
}

// [std-root] `std` is a reserved root: a project's module under it is refused
// where it is written, and is not implicitly visible — so std's own expansion
// is untouched, and the program's one mistake is two lines (the misplaced
// module, and the name it would have supplied).
#[test]
fn a_project_module_under_std_is_refused() {
    let dir = src_dir("std_root");
    fs::create_dir_all(dir.join("std/core/extra")).unwrap();
    fs::write(dir.join("std/core/extra/auto.sv"), "export fn helper() [] -> Int {\n    return 1\n}\n").unwrap();
    fs::write(dir.join("main.sv"), "fn main() [] {\n    let _x = helper()\n}\n").unwrap();
    let out = salvo(&["analyze", "--src", dir.to_str().unwrap()]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "stderr: {stderr}");
    assert!(
        stderr.contains("module `std.core.extra.auto` is under `std`, which is reserved for the standard library")
            && stderr.contains("move this file out of its `std/` directory --> std/core/extra/auto.sv:1:1"),
        "stderr: {stderr}"
    );
    assert!(!stderr.contains("the standard library does not check"), "std itself checks: {stderr}");
    assert!(stderr.contains("2 errors, 0 warnings"), "stderr: {stderr}");
}

// [std-root] The bare spelling of a std module is refused with the corrected
// path named, and resolves nothing; a project's own module of that name is
// its own business.
#[test]
fn a_bare_std_import_names_the_corrected_path() {
    let dir = src_dir("std_bare");
    fs::write(
        dir.join("main.sv"),
        "import time\nimport core/list\nimport fs/mem/MemFs\n\nfn main() [] {\n    let _d = seconds(1)\n}\n",
    )
    .unwrap();
    let out = salvo(&["analyze", "--src", dir.to_str().unwrap()]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "stderr: {stderr}");
    for corrected in ["import std.time`", "import std.core.list`", "import std.fs.mem.MemFs`"] {
        assert!(
            stderr.contains(&format!("the standard library's modules are under `std`: write `{corrected} --> ")),
            "{corrected}: {stderr}"
        );
    }
    assert!(stderr.contains("no function named `seconds` is in scope"), "not a fallback: {stderr}");

    fs::write(dir.join("time.sv"), "export fn seconds(n: Int) [] -> Int {\n    return n\n}\n").unwrap();
    fs::write(dir.join("main.sv"), "import time\n\nfn main() [] {\n    let _d = seconds(1)\n}\n").unwrap();
    let out = salvo(&["analyze", "--src", dir.to_str().unwrap()]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "a project module `time` is the project's: {stderr}");
}

// [mod-ignore] `.svignore` entries exclude files and directories from
// analysis.
#[test]
fn svignore_excludes_sources() {
    let dir = src_dir("svignore");
    fs::write(dir.join("main.sv"), CLEAN).unwrap();
    fs::create_dir_all(dir.join("scratch")).unwrap();
    fs::write(dir.join("scratch/broken.sv"), "fn broken( {\n").unwrap();

    // Without .svignore the broken scratch file fails the analysis...
    let out = salvo(&["analyze", "--src", dir.to_str().unwrap()]);
    assert!(!out.status.success());

    // ...with it, the analysis is clean.
    fs::write(dir.join(".svignore"), "scratch/\n").unwrap();
    let out = salvo(&["analyze", "--src", dir.to_str().unwrap()]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "stderr: {stderr}");
    assert!(stderr.contains("no errors"), "stderr: {stderr}");
}

// [diag-import-suggest] Unresolved names suggest imports from modules that
// declare them: `use DefaultRandom` without the import gets a rendered
// help line (std `random` module) and a JSON `imports` array.
#[test]
fn unresolved_names_suggest_imports() {
    let dir = src_dir("import_suggest");
    fs::write(
        dir.join("main.sv"),
        "fn main() [use] {\n    use DefaultRandom\n}\n",
    )
    .unwrap();

    let out = salvo(&["analyze", "--src", dir.to_str().unwrap()]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success());
    assert!(
        stderr.contains("unknown handler `DefaultRandom` in `use`"),
        "stderr: {stderr}"
    );
    assert!(
        stderr.contains("help: add `import std.random.DefaultRandom`"),
        "stderr: {stderr}"
    );

    let out = salvo(&[
        "analyze",
        "--src",
        dir.to_str().unwrap(),
        "--format",
        "json",
    ]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("\"imports\": [\"std.random.DefaultRandom\"]"),
        "stdout: {stdout}"
    );
}

// [diag-import-suggest] Suggestions also cover user modules (an effect
// declared in a sibling module) and misspelled import paths.
#[test]
fn import_suggestions_cover_user_modules_and_bad_imports() {
    let dir = src_dir("import_suggest_user");
    fs::write(
        dir.join("audit.sv"),
        "export effect Audit {\n    fn audit(message: Str)\n}\n",
    )
    .unwrap();
    fs::write(
        dir.join("main.sv"),
        "import wrong/path/Audit\n\nfn log_it() [Audit] {\n    audit(\"x\")\n}\n",
    )
    .unwrap();
    let out = salvo(&["analyze", "--src", dir.to_str().unwrap()]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success());
    // The bad import suggests the right path...
    assert!(
        stderr.contains("unresolved import: no module matching `wrong.path`"),
        "stderr: {stderr}"
    );
    assert!(
        stderr.contains("help: add `import audit.Audit`"),
        "stderr: {stderr}"
    );
    // ...and the effect list's unknown `Audit` gets the same suggestion.
    assert!(
        stderr.contains("unknown effect `Audit`"),
        "stderr: {stderr}"
    );
}

// [flow-use-after-move] The IR flow pass is a gate: `salvo analyze` (and so
// the LSP), `salvo compile` on both backends, and `salvo dump --phase generate-ir` (inline) all
// report a use after a move, naming the move's line; a test file's bodies
// are checked too.
#[test]
fn every_gate_reports_a_use_after_move() {
    let dir = src_dir("flow_gate");
    fs::write(
        dir.join("main.sv"),
        "fn eat(s: Str) -> None => !s {\n}\n\n\
         fn twice() {\n    let s = \"a${1}\"\n    eat(s)\n    eat(s)\n}\n",
    )
    .unwrap();
    let message = "`s` cannot be used here: it was consumed (moved) at line 6; reassign it before use, or `copy` it where it is moved";
    let out = salvo(&["analyze", "--src", dir.to_str().unwrap()]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "stderr: {stderr}");
    assert!(stderr.contains(&format!("{message} --> main.sv:7:9")), "stderr: {stderr}");
    assert!(stderr.contains("1 error"), "stderr: {stderr}");
    for backend in ["rust", "kotlin"] {
        let target = dir.join(format!("out_{backend}"));
        let out = salvo(&["compile", "--backend", backend, "--src", dir.to_str().unwrap(), "--target", target.to_str().unwrap()]);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success(), "{backend} compiled a use after a move: {stderr}");
        assert!(stderr.contains(message), "{backend}: {stderr}");
    }
    // The IR dump shows the program and the use where it happens.
    let out = salvo(&["dump", "--phase", "generate-ir", "--src", dir.to_str().unwrap()]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains(&format!("!!! main:7:9: {message}")), "stdout: {stdout}");

    // A test file's bodies are checked by the flow pass as well.
    fs::write(dir.join("main.sv"), "fn eat(s: Str) -> None => !s {\n}\n").unwrap();
    fs::write(
        dir.join("main.test.sv"),
        "test \"twice\" {\n    let s = \"a${1}\"\n    eat(s)\n    eat(s)\n}\n",
    )
    .unwrap();
    let out = salvo(&["analyze", "--src", dir.to_str().unwrap()]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "stderr: {stderr}");
    assert!(
        stderr.contains("`s` cannot be used here: it was consumed (moved) at line 3; reassign it before use"),
        "stderr: {stderr}"
    );
}

// [ir-analyze] [cli-analyze] Ownership errors are per declaration (R8 piece
// 9): a type error in one fn does not hide another fn's use after a move, on
// `salvo analyze` or in a build's error list (which still emits nothing). A
// fn with a type error of its own reports only that; a fn calling one whose
// signature broke is skipped; a stamped fn's error (reported at the struct's
// field) breaks the stamp only, not the struct; a fn holding a parse error
// is skipped.
#[test]
fn ownership_errors_are_reported_beside_type_errors_elsewhere() {
    let dir = src_dir("per_decl_gate");
    fs::write(
        dir.join("main.sv"),
        "fn eat(s: Str) -> None => !s {\n}\n\n\
         fn typo() -> Int {\n    return \"x\"\n}\n\n\
         fn twice() {\n    let s = \"a${1}\"\n    eat(s)\n    eat(s)\n}\n\n\
         fn both() -> Int {\n    let s = \"a${1}\"\n    eat(s)\n    eat(s)\n    return \"y\"\n}\n\n\
         fn odd(s: Str) -> Nope {\n    return s\n}\n\n\
         fn caller() {\n    let s = \"a${1}\"\n    eat(s)\n    eat(s)\n    let _ = odd(\"q\")\n}\n\n\
         struct Sample : Hashed<self> by auto/ {\n    at: Double\n}\n\n\
         fn gone(p: Sample) -> None => !p {\n}\n\n\
         fn sampled() {\n    let p = Sample { at: 1.0 }\n    gone(p)\n    gone(p)\n}\n",
    )
    .unwrap();
    fs::write(
        dir.join("broken.sv"),
        "fn eat2(s: Str) -> None => !s {\n}\n\n\
         fn thrice() {\n    let s = \"a${1}\"\n    eat2(s)\n    eat2(s)\n    let = 3\n}\n",
    )
    .unwrap();
    let moved = |line: u32| format!("cannot be used here: it was consumed (moved) at line {line}");
    let reports = |stderr: &str, what: &str, at: &str| stderr.lines().any(|l| l.contains(what) && l.ends_with(at));
    let out = salvo(&["analyze", "--src", dir.to_str().unwrap()]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "stderr: {stderr}");
    // The type errors, each once.
    assert!(stderr.contains("expected return type `Int`, found `Str` --> main.sv:5:12"), "stderr: {stderr}");
    assert!(stderr.contains("expected return type `Int`, found `Str` --> main.sv:18:12"), "stderr: {stderr}");
    assert!(stderr.contains("unknown type `Nope` --> main.sv:21:19"), "stderr: {stderr}");
    // [type-unknown-lenient] A refused return type is not a second mistake
    // at its `return` (it was reported there too until 2026-10-30).
    assert!(!stderr.contains("expected return type `Nope`"), "stderr: {stderr}");
    assert!(stderr.contains("`s` is kept by default, but the body moves it"), "stderr: {stderr}");
    assert!(stderr.contains("in `Struct.hash` from `auto` for `Sample.at: Double`"), "stderr: {stderr}");
    assert!(stderr.contains("expected identifier, found `=` --> broken.sv:8:9"), "stderr: {stderr}");
    // `twice` is clean: its use after a move is reported beside them.
    assert!(reports(&stderr, &format!("`s` {}", moved(10)), "--> main.sv:11:9"), "stderr: {stderr}");
    // So is `sampled`: the stamp's error broke the stamped `hash`, not
    // `Sample`.
    assert!(reports(&stderr, &format!("`p` {}", moved(41)), "--> main.sv:42:10"), "stderr: {stderr}");
    // `both` has a type error of its own, `caller` calls `odd`, whose
    // signature broke, and `thrice` holds a parse error: none of them
    // reports its use after a move.
    assert!(!stderr.contains("main.sv:17:9"), "stderr: {stderr}");
    assert!(!stderr.contains("main.sv:28:9"), "stderr: {stderr}");
    assert!(!stderr.contains("broken.sv:7"), "stderr: {stderr}");
    let errors = stderr.matches("error: ").count();
    assert_eq!(errors, 8, "stderr: {stderr}");
    assert!(stderr.contains("8 errors"), "stderr: {stderr}");

    // A build lists both kinds, and still emits nothing.
    fs::remove_file(dir.join("broken.sv")).unwrap();
    for backend in ["rust", "kotlin"] {
        let target = dir.join(format!("out_{backend}"));
        let out = salvo(&["compile", "--backend", backend, "--src", dir.to_str().unwrap(), "--target", target.to_str().unwrap()]);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success(), "{backend}: {stderr}");
        assert!(stderr.contains("expected return type `Int`, found `Str`"), "{backend}: {stderr}");
        assert!(stderr.contains(&format!("`s` {}", moved(10))), "{backend}: {stderr}");
        assert!(stderr.contains(&format!("`p` {}", moved(41))), "{backend}: {stderr}");
        assert!(!stderr.contains(&moved(16)), "{backend}: {stderr}");
        assert!(!stderr.contains(&moved(27)), "{backend}: {stderr}");
        assert!(!target.exists() || fs::read_dir(&target).unwrap().next().is_none(), "{backend} emitted code");
    }
}

/// The file `a_parse_error_hides_its_declaration_only` analyses: a struct
/// and a fn that do not parse, a fn with a type error, a fn with a use after
/// a move, and a fn whose signature names the struct that did not parse.
const PARSE_SCOPED: &str = "\
struct Point {
    x: Int,
    y: = 3,
}

struct Bag {
    items: List<Int>,
}

fn broken() -> Int {
    else z = 1
    return z
}

fn typed() -> Int {
    let q: Int = \"nope\"
    return q
}

fn moved() -> Int {
    let items = List<Int>()
    let bag = Bag { items }
    let n = items.size()
    return n
}

fn uses(p: Point) -> Int {
    return p.x
}

fn main() {
}
";

// [diag-parse-scope] [cli-analyze] A parse error hides the diagnostics of the
// declaration it lies in, not of its file: `typed`'s type error and `moved`'s
// use after a move (with its unused-binding warning) are reported beside the
// two parse errors. `broken` reports nothing past its parse error (no
// unresolved `z`, no missing return), and `uses` nothing about `Point`, which
// did not parse. A build still fails on the parse errors.
#[test]
fn a_parse_error_hides_its_declaration_only() {
    let dir = src_dir("parse_scoped");
    fs::write(dir.join("main.sv"), PARSE_SCOPED).unwrap();
    let out = salvo(&["analyze", "--src", dir.to_str().unwrap()]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "stderr: {stderr}");
    let reported: Vec<&str> = stderr.lines().filter(|l| l.starts_with("error: ") || l.starts_with("warning: ")).collect();
    let expected = [
        ("error: expected identifier, found `=`", "--> main.sv:3:8"),
        ("error: expected expression, found `else`", "--> main.sv:11:5"),
        ("error: expected `Int`, found `Str`", "--> main.sv:16:18"),
        ("warning: `bag` is never used", "--> main.sv:22:9"),
        ("error: `items` cannot be used here: it was consumed (moved) at line 22", "--> main.sv:23:13"),
    ];
    assert_eq!(reported.len(), expected.len(), "stderr: {stderr}");
    for (what, at) in expected {
        assert!(reported.iter().any(|l| l.starts_with(what) && l.ends_with(at)), "missing {what} {at}: {stderr}");
    }
    assert!(stderr.contains("4 errors, 1 warning"), "stderr: {stderr}");

    for backend in ["rust", "kotlin"] {
        let target = dir.join(format!("out_{backend}"));
        let out = salvo(&["compile", "--backend", backend, "--src", dir.to_str().unwrap(), "--target", target.to_str().unwrap()]);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success(), "{backend}: {stderr}");
        assert!(stderr.contains("aborting due to 2 parse errors"), "{backend}: {stderr}");
        assert!(!target.exists() || fs::read_dir(&target).unwrap().next().is_none(), "{backend} emitted code");
    }
}

// [diag-parse-scope] What a parse error hides past its own declaration: a
// broken `import` hides its file (what it named is unknown); a struct or
// handler that does not parse is skipped to its closing brace, so its
// members (`get`, `bump`, reading `total`) report nothing of their own, while
// a misuse of the effect's `bump`, which still parses, is reported; and a
// program-level expansion error (a refused stamp) hides its file, the IR's
// findings too. Another file's type error is still reported.
#[test]
fn a_parse_error_hides_no_more_than_it_must() {
    let dir = src_dir("parse_scoped_more");
    fs::write(dir.join("main.sv"), "fn main() {\n}\n").unwrap();
    fs::write(
        dir.join("imports.sv"),
        "import std.core.\n\nfn typed() -> Int {\n    let q: Int = \"nope\"\n    return q\n}\n",
    )
    .unwrap();
    fs::write(
        dir.join("spill.sv"),
        "struct P {\n    x: = 1,\n\n    fn get(p: P) -> Int {\n        return p.x + nothing\n    }\n}\n\n\
         effect Count {\n    fn bump(n: Int) -> None\n}\n\n\
         handler Counter for Count {\n    state {\n        total: = 0\n    }\n\n    \
         fn bump(n: Int) -> None {\n        total = total + n\n    }\n}\n\n\
         fn typed() -> Int {\n    let q: Int = \"nope\"\n    return q\n}\n\n\
         fn misuse() [Count] {\n    bump(1, 2)\n}\n",
    )
    .unwrap();
    fs::write(
        dir.join("stamp.sv"),
        "struct F { f: Int }\n\n\
         comptime fn never<T is Struct>(v: T) -> Str => v {\n    refuse!(\"never\")\n    return \"x\"\n}\n\n\
         fn shown(v: F) -> Str by never\n\n\
         struct Bag {\n    items: List<Int>,\n}\n\n\
         fn moved() -> Int {\n    let items = List<Int>()\n    let _bag = Bag { items }\n    return items.size()\n}\n\n\
         fn typed() -> Int {\n    let q: Int = \"nope\"\n    return q\n}\n",
    )
    .unwrap();
    let out = salvo(&["analyze", "--src", dir.to_str().unwrap()]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "stderr: {stderr}");
    let reported: Vec<&str> = stderr.lines().filter(|l| l.starts_with("error: ") || l.starts_with("warning: ")).collect();
    let expected = [
        ("error: expected identifier, found `fn`", "--> imports.sv:3:1"),
        ("error: expected identifier, found `=`", "--> spill.sv:2:8"),
        ("error: expected identifier, found `=`", "--> spill.sv:15:16"),
        ("error: expected `Int`, found `Str`", "--> spill.sv:24:18"),
        ("error: no matching overload for `bump(Int, Int)`", "--> spill.sv:29:5"),
        ("error: `F` refused: never", "--> stamp.sv:8:23"),
    ];
    assert_eq!(reported.len(), expected.len(), "stderr: {stderr}");
    for (what, at) in expected {
        assert!(reported.iter().any(|l| l.starts_with(what) && l.ends_with(at)), "missing {what} {at}: {stderr}");
    }
}

// [flow-use-after-move] [fate-partial-move] [fate-poison] ROADMAP 0o's
// unsound rules, fixed in the IR flow pass (R8 piece 5): each of these
// checked clean before and failed rustc with E0382 (or, `linked`, printed 0
// on Rust and 1 on Kotlin). Every gate that emits now refuses them, at the
// read: an `if` arm that assigns and then moves (`arm`), a `when` arm that
// assigns and leaves (`leaving`), a move before `continue` read at the top
// of the next iteration (`skips`, at the read and at the move itself), a
// value linked and poisoned in an arm (`linked`), and a field's new value
// reading the moved field (`back`).
#[test]
fn the_gates_refuse_what_the_flow_pass_let_through() {
    let dir = src_dir("flow_0o");
    fs::write(dir.join("main.sv"), r#"struct Rec canbe Mut {
    name: Str,
    tags: Mut List<Str>
}

fn eat(s: Str) -> None => !s {
}

fn look(s: Str) -> Int {
    return size(s)
}

fn mk() -> Str {
    return "a${1}"
}

fn eatl(xs: Mut List<Str>) -> None => !xs {
}

fn relist(xs: Mut List<Str>) -> Mut List<Str> => !xs {
    return xs
}

fn takep(p: Rec) -> None => !p {
}

fn arm(c: Bool) -> Int {
    let s = mk()
    if c {
        s = mk()
        eat(s)
    }
    return look(s)
}

fn leaving(v: Int | Bool) -> Int {
    let s = mk()
    eat(s)
    when v {
        is Int {
            s = mk()
            return look(s)
        }
        is Bool {
        }
    }
    return look(s)
}

fn skips(d: Bool) -> Int {
    let s = mk()
    let n = 0
    let i = 0
    while i < 2 {
        i = i + 1
        n = n + look(s)
        if d {
            eat(s)
            continue
        }
    }
    return n
}

fn linked(c: Bool) -> Int {
    let xs = Mut List<Str>()
    let t = Mut List<Str>()
    if c {
        t = xs
        add(xs, "a")
    }
    return size(t)
}

fn back(p: Mut Rec) -> None => !p {
    eatl(p.tags)
    p.tags = relist(p.tags)
    takep(p)
}

fn main() {
}

type IntOrBool = Int | Bool
"#).unwrap();
    let wanted = [
        "`s` cannot be used here: it was consumed (moved) at line 31; reassign it before use, or `copy` it where it is moved --> main.sv:33:17",
        "`s` cannot be used here: it was consumed (moved) at line 38; reassign it before use, or `copy` it where it is moved --> main.sv:47:17",
        "`s` cannot be used here: it was consumed (moved) at line 58; reassign it before use, or `copy` it where it is moved --> main.sv:56:22",
        "`s` cannot be used here: it was consumed (moved) at line 58; reassign it before use, or `copy` it where it is moved --> main.sv:58:17",
        "`t` cannot be used here: it was bound from `xs` and shares its fate, and `xs` was mutated at line 70 after the binding; bind it with `copy(...)` to keep an independent value, or reassign it before use --> main.sv:72:17",
        "`p.tags` cannot be used here: `p.tags` was moved out of `p` at line 76, and this reads the same data; `copy` at the site that moved it to keep this readable --> main.sv:77:21",
    ];
    let out = salvo(&["analyze", "--src", dir.to_str().unwrap()]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "stderr: {stderr}");
    for w in wanted {
        assert!(stderr.contains(w), "missing `{w}` in: {stderr}");
    }
    assert!(stderr.contains(&format!("{} errors", wanted.len())), "stderr: {stderr}");
    for backend in ["rust", "kotlin"] {
        let target = dir.join(format!("out_{backend}"));
        let out = salvo(&["compile", "--backend", backend, "--src", dir.to_str().unwrap(), "--target", target.to_str().unwrap()]);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success(), "{backend} compiled a use after a move: {stderr}");
        for w in wanted {
            let message = w.split(" --> ").next().unwrap();
            assert!(stderr.contains(message), "{backend}: missing `{message}` in: {stderr}");
        }
    }
}

/// [binder-projection] [fate-poison] A read of a binder another binder of the same arm wrote through names that
/// binder in the message.
#[test]
fn a_poisoned_binder_names_the_binder_written_through() {
    let dir = src_dir("poison_names_binder");
    let source = "\
struct Circle canbe Mut { r: Int }
struct Square canbe Mut { side: Int }
type Shapes = Mut Circle | Mut Square

fn two_then_read(s: Shapes) -> Int {
    if s is Circle a {
        if s is Circle b {
            a.r = 1
            return b.r
        }
    }
    return 0
}

fn main() {
}
";
    fs::write(dir.join("main.sv"), source).unwrap();
    let out = salvo(&["analyze", "--src", dir.to_str().unwrap()]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    let wanted = "`b` cannot be used here: it was bound from `s` and shares its fate, and `s` was mutated through `a` at line 8 after the binding";
    assert!(stderr.contains(wanted), "missing `{wanted}` in: {stderr}");
}

/// [fn-overload-at] [diag-structured] A redundant selector is a **warning**:
/// the program is correct, so it must still compile, and the warning has to
/// reach the CLI's report and its JSON — a severity the emission gate ignores.
/// (The warning itself is checker data: `overloads/selector.sv`; what stays
/// here is the exit status, the summary line and the JSON.)
#[test]
fn a_redundant_selector_warns_without_failing() {
    let dir = src_dir("redundant_selector");
    let source = "\
fn main() [use] {
    let xs: Mut List<Int> = Mut List()
    add(xs, 1)
    let _n = core/list/size(xs)
}
";
    fs::write(dir.join("main.sv"), source).unwrap();
    let out = salvo(&["analyze", "--src", dir.to_str().unwrap()]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "a redundant `@` is not an error: {stderr}");
    assert!(
        stderr.contains("warning: the module `core/list` written before `size` is not needed"),
        "stderr: {stderr}"
    );
    assert!(stderr.contains("0 errors, 1 warning"), "stderr: {stderr}");

    // …and the warning is a warning in the JSON too [diag-structured].
    let out = salvo(&[
        "analyze",
        "--src",
        dir.to_str().unwrap(),
        "--format",
        "json",
    ]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success());
    assert!(
        stdout.contains("\"severity\": \"warning\""),
        "stdout: {stdout}"
    );
}

/// [manifest-src] The project of these tests: `[build] src = "src"`, with
/// `src/main.sv` importing `app.util` — which only resolves when `src/` is
/// the source root.
fn src_root_project(test: &str) -> PathBuf {
    let dir = src_dir(test).canonicalize().unwrap();
    fs::create_dir_all(dir.join("src/app")).unwrap();
    fs::write(dir.join("salvo.toml"), "[project]\nname = \"p\"\nversion = \"0.1.0\"\n\n[build]\nsrc = \"src\"\n").unwrap();
    fs::write(dir.join("src/main.sv"), "import app/util\n\nfn main() [] -> None {\n    return f()\n}\n").unwrap();
    fs::write(dir.join("src/app/util.sv"), "export fn f() [] -> None {\n    return None\n}\n").unwrap();
    dir
}

/// [manifest-src] `--src` is the source root: one strictly inside the found
/// project's root would re-root `app/util.sv` as `util` (and break the
/// project's own `import app.util`), so every command taking `--src` refuses
/// it with one error naming the root to pass.
#[test]
fn a_src_inside_the_projects_source_root_is_refused() {
    let dir = src_root_project("src_inside_root");
    let inner = dir.join("src/app");
    let root = dir.join("src");
    let expected = format!(
        "error: `{}` is inside the project's source root `{}` (from `{}`): pass `--src {}`, or \
         no `--src`; scope a command to one module with `--module` where it has one",
        inner.display(),
        root.display(),
        dir.join("salvo.toml").display(),
        root.display()
    );
    let inner = inner.to_str().unwrap();
    let target = dir.join(".out");
    let target = target.to_str().unwrap();
    for args in [
        &["analyze", "--src", inner][..],
        &["test", "--src", inner],
        &["dump", "--phase", "generate-ir", "--src", inner],
        &["dump", "--phase", "parse-ast", "--src", inner],
        &["dump", "--phase", "type-check", "--src", inner],
        &["dump", "--phase", "resolve", "--src", inner],
        &["run", "--src", inner],
        &["compile", "--backend", "rust", "--src", inner, "--target", target],
        &["build", "--src", inner],
        &["platform", "generate", "--backend", "rust", "--src", inner],
    ] {
        let out = salvo(args);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success(), "{args:?}: {stderr}");
        assert_eq!(stderr.trim(), expected, "{args:?}");
    }
}

/// [manifest-src] The mirror case: a `--src` that contains the found
/// project's root without being it (the manifest's own directory, with
/// `[build] src = "src"`) would re-root `src/main.sv` as `src.main`; it is
/// refused the same way. A relative `--src` is answered in relative paths.
#[test]
fn a_src_around_the_projects_source_root_is_refused() {
    let dir = src_root_project("src_around_root");
    let out = Command::new(env!("CARGO_BIN_EXE_salvo"))
        .env("SALVO_CACHE_DIR", concat!(env!("CARGO_TARGET_TMPDIR"), "/salvo-cache"))
        .current_dir(dir.parent().unwrap())
        .args(["analyze", "--src", "analyze_src_around_root"])
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "{stderr}");
    assert_eq!(
        stderr.trim(),
        "error: `analyze_src_around_root` contains the project's source root \
         `analyze_src_around_root/src` (from `analyze_src_around_root/salvo.toml`): pass \
         `--src analyze_src_around_root/src`, or no `--src`; scope a command to one module \
         with `--module` where it has one"
    );
}

/// [diag-id] Under `-v`, an error the project loader reports as a line of
/// text leads with its id, and without it no id shows: a malformed manifest
/// [manifest], and a `--src` inside the project's source root [manifest-src].
#[test]
fn a_manifest_error_shows_its_id_under_v() {
    let dir = src_dir("manifest_error_id").canonicalize().unwrap();
    fs::write(dir.join("salvo.toml"), "[project]\nname = \"p\"\n\n[build]\nbackend = \"wasm\"\n").unwrap();
    fs::write(dir.join("main.sv"), CLEAN).unwrap();
    let src = dir.to_str().unwrap();
    let text = format!(
        "`{}`: `[build] backend` is `wasm`; it names a backend (`rust`, `kotlin`) or `*` for every backend",
        dir.join("salvo.toml").display()
    );
    let plain = salvo(&["analyze", "--src", src]);
    assert!(!plain.status.success());
    assert_eq!(String::from_utf8_lossy(&plain.stderr).trim(), format!("error: {text}"));
    let verbose = salvo(&["-v", "analyze", "--src", src]);
    assert!(!verbose.status.success());
    assert_eq!(
        String::from_utf8_lossy(&verbose.stderr).trim(),
        format!("error: [manifest:unknown-backend] {text}")
    );

    let dir = src_root_project("src_inside_root_id");
    let inner = dir.join("src/app");
    let out = salvo(&["-v", "analyze", "--src", inner.to_str().unwrap()]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "{stderr}");
    assert!(stderr.trim().starts_with("error: [manifest-src:overlaps-root] `"), "{stderr}");
}

/// [manifest-src] What still works: `--src` equal to the root (spelled with
/// a `..`, compared canonically), no `--src` at all, a `--src` beside the
/// root (neither inside nor around it), and any `--src` with no manifest
/// found.
#[test]
fn a_src_that_is_the_root_or_has_no_manifest_still_works() {
    let dir = src_root_project("src_is_root");
    let spelled = dir.join("src/app/..");
    let out = salvo(&["analyze", "--src", spelled.to_str().unwrap()]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success() && stderr.contains("(2 user,"), "{stderr}");
    let out = Command::new(env!("CARGO_BIN_EXE_salvo"))
        .env("SALVO_CACHE_DIR", concat!(env!("CARGO_TARGET_TMPDIR"), "/salvo-cache"))
        .current_dir(&dir)
        .arg("analyze")
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success() && stderr.contains("(2 user,"), "{stderr}");
    fs::create_dir_all(dir.join("other")).unwrap();
    fs::write(dir.join("other/lone.sv"), CLEAN).unwrap();
    let out = salvo(&["analyze", "--src", dir.join("other").to_str().unwrap()]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success() && stderr.contains("(1 user,"), "beside the root: {stderr}");

    let bare = src_dir("src_no_manifest");
    fs::create_dir_all(bare.join("app")).unwrap();
    fs::write(bare.join("app/main.sv"), CLEAN).unwrap();
    let out = salvo(&["analyze", "--src", bare.join("app").to_str().unwrap()]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success() && stderr.contains("no errors"), "{stderr}");
}

/// [manifest-src] `--src lib/std` finds `lib/salvo.toml` and is refused at
/// once, naming `lib`. Before the rule it loaded std twice (the tree's files
/// as `core.*`, `time`, … beside the embedded `std.*`) and did not finish
/// (ROADMAP 0t; COMPLETED.md's 2026-10-14 implicit-resolution entry); the
/// deadline guards against that.
#[test]
fn src_lib_std_is_refused_promptly() {
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_salvo"))
        .env("SALVO_CACHE_DIR", concat!(env!("CARGO_TARGET_TMPDIR"), "/salvo-cache"))
        .current_dir(&repo)
        .args(["analyze", "--src", "lib/std"])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while child.try_wait().unwrap().is_none() {
        if std::time::Instant::now() > deadline {
            let _ = child.kill();
            panic!("`salvo analyze --src lib/std` did not finish within 60s");
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let out = child.wait_with_output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "{stderr}");
    assert!(
        stderr.contains(
            "`lib/std` is inside the project's source root `lib` (from `lib/salvo.toml`): pass `--src lib`"
        ),
        "{stderr}"
    );
}

/// [implicit-recursive] The winner's own implicits are filled after it is
/// chosen, and a failure there is an error naming the chain — no other
/// candidate stands in (user decision 2026-10-14). A list nested past the
/// depth cap is that error: std's `List` overload wins at every level, and the
/// cap is the error. (Before 2026-10-14 a module's catch-all `to_str<T>` made
/// the top fall back and print `?`; a catch-all is now refused where it is
/// declared, [op-unique-shape], so it cannot stand in either.) The plain chain
/// names each link down to the type with no text form.
#[test]
fn an_unfillable_winner_is_an_error_naming_the_chain() {
    // [op-unique-shape] The catch-all itself: a `to_str` on a type parameter has
    // no type's file to live in, so it is refused at its declaration.
    let dir = src_dir("implicit_unfillable_catch_all");
    fs::write(
        dir.join("main.sv"),
        "fn to_str<T>(x: T) [] -> Str => x { return \"?\" }\n\
         \n\
         fn main() [use] {\n    use StdConsole()\n    println(\"${List(1)}\")\n}\n",
    )
    .unwrap();
    let out = salvo(&["analyze", "--src", dir.to_str().unwrap()]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "{stderr}");
    assert!(
        stderr.contains("`to_str(T)` has the shape of `to_str` on the type parameter `T`, which has no declaring file")
            && stderr.contains("(`to_str = by_name`) --> main.sv:1:4"),
        "{stderr}"
    );

    let dir = src_dir("implicit_unfillable_winner");
    fs::write(
        dir.join("main.sv"),
        "fn main() [use] {\n    use StdConsole()\n    \
         let deep = List(List(List(List(List(List(List(List(List(List(List(1)))))))))))\n    \
         println(\"${deep}\")\n}\n",
    )
    .unwrap();
    let out = salvo(&["analyze", "--src", dir.to_str().unwrap()]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "{stderr}");
    assert!(
        stderr.contains("` for `to_str` cannot be completed: it nests more than 8 levels deep (the `to_str` for `?to_str: (NonEmpty List<NonEmpty List<Int>>) -> Str` needs implicits of its own); chain: ")
            && stderr.contains(" → … 6 more … → `NonEmpty List<NonEmpty List<Int>>`; pass `to_str = …` explicitly"),
        "{stderr}"
    );

    let dir = src_dir("implicit_unfillable_chain");
    fs::write(
        dir.join("main.sv"),
        "struct Foo { n: Int }\n\
         \n\
         fn main() [use] {\n    use StdConsole()\n    println(\"${List(List(Foo { n: 1 }))}\")\n}\n",
    )
    .unwrap();
    let out = salvo(&["analyze", "--src", dir.to_str().unwrap()]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "{stderr}");
    assert!(
        // [implicit-resolve] How many `to_str`s std has is not this test's
        // business: the text says none of them fits, rather than naming one.
        stderr.contains("`?to_str: (NonEmpty List<Foo>) -> Str` for `to_str` cannot be completed: it needs `?to_str: (Foo) -> Str`, and no `to_str` fits (none of the ")
            && stderr.contains(" `to_str` functions in scope is `(Foo) -> Str`); pass `to_str = …` explicitly"),
        "{stderr}"
    );
    // Two links: the chain is the headline, and is not repeated.
    assert!(!stderr.contains("chain:"), "{stderr}");

    // A longer chain lists the wanted types between the two ends.
    let dir = src_dir("implicit_unfillable_chain_listed");
    fs::write(
        dir.join("main.sv"),
        "struct Foo { n: Int }\n\
         \n\
         fn main() [use] {\n    use StdConsole()\n    println(\"${List(List(List(List(Foo { n: 1 }))))}\")\n}\n",
    )
    .unwrap();
    let out = salvo(&["analyze", "--src", dir.to_str().unwrap()]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "{stderr}");
    assert!(
        stderr.contains("it needs `?to_str: (Foo) -> Str`, and no `to_str` fits (")
            && stderr.contains("; chain: `NonEmpty List<NonEmpty List<NonEmpty List<Foo>>>` → `NonEmpty List<NonEmpty List<Foo>>` → `NonEmpty List<Foo>` → `Foo`; pass `to_str = …` explicitly"),
        "{stderr}"
    );

    // [implicit-needs-itself] A candidate that needs itself at the same type
    // fits nothing, and the refusal says why.
    let dir = src_dir("implicit_unfillable_cycle");
    fs::write(
        dir.join("main.sv"),
        "struct Foo { n: Int }\n\
         \n\
         fn show(x: Foo, ?show: (Foo) -> Str) [] -> Str => x { return \"foo\" }\n\
         \n\
         fn shout(x: Foo, ?show: (Foo) -> Str) [] -> Str => x { return show(x) }\n\
         \n\
         fn main() [use] {\n    use StdConsole()\n    println(shout(Foo { n: 1 }))\n}\n",
    )
    .unwrap();
    let out = salvo(&["analyze", "--src", dir.to_str().unwrap()]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "{stderr}");
    assert!(
        stderr.contains("for `shout`: the `show` from `main` that takes `(Foo) -> Str` needs itself there, a cycle"),
        "{stderr}"
    );
}

/// [implicit-recursive] The error for a chain that cannot be completed stays
/// a few types long however deep the chain went: before 2026-10-14 every
/// level repeated the whole phrase of the level below, and the 11-deep
/// case reached the depth cap in a 3 KB line. Now the position written and
/// the one that failed are named once, and the chain between is elided in the
/// middle: at most four of its types are printed. (The program had a
/// catch-all `to_str<T>` beside it, refused since [op-unique-shape]; the cap
/// needs none.)
#[test]
fn an_unfillable_chain_error_stays_short_at_the_depth_cap() {
    let dir = src_dir("implicit_unfillable_bounded");
    fs::write(
        dir.join("main.sv"),
        "fn main() [use] {\n    use StdConsole()\n    \
         let deep = List(List(List(List(List(List(List(List(List(List(List(1)))))))))))\n    \
         println(\"${deep}\")\n}\n",
    )
    .unwrap();
    let out = salvo(&["analyze", "--src", dir.to_str().unwrap()]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "{stderr}");
    let line = stderr.lines().find(|l| l.starts_with("error:")).unwrap_or_else(|| panic!("{stderr}"));
    // The outermost wanted type, printed once in full: the bound is a few
    // times its length, not the depth times it.
    let outer = "(NonEmpty List<NonEmpty List<NonEmpty List<NonEmpty List<NonEmpty List<NonEmpty List<NonEmpty List<NonEmpty List<NonEmpty List<NonEmpty List<Int>>>>>>>>>>) -> Str";
    assert!(line.contains(&format!("`?to_str: {outer}` for `to_str` cannot be completed")), "{line}");
    assert_eq!(line.matches(outer).count(), 1, "{line}");
    assert!(line.len() < 5 * outer.len(), "{} bytes:\n{line}", line.len());
    assert_eq!(line.matches(" → ").count(), 3, "{line}");
    assert!(line.contains("… 6 more …"), "{line}");
    assert_eq!(line.matches("needs implicits of its own").count(), 1, "{line}");
}

/// [implicit-recursive] The user's doubled-std recipe — a copy of `lib/std`
/// with its own `std = true` manifest inside it — finishes promptly. Before
/// 2026-10-14 an implicit tried every candidate's own implicits before
/// choosing, and the old route to a std loaded twice (`--src lib/std`, before
/// [manifest-src] refused it) never finished: each nested `to_str`/`eq`/`hash`
/// had two candidates per level. Now only the winner's are filled, so the
/// width is one by construction.
#[test]
fn a_doubled_std_analysis_finishes_promptly() {
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
    let dir = src_dir("doubled_std");
    let copy = dir.join("std");
    fn copy_tree(from: &std::path::Path, to: &std::path::Path) {
        fs::create_dir_all(to).unwrap();
        for entry in fs::read_dir(from).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            if path.is_dir() {
                if entry.file_name() != "platform" {
                    copy_tree(&path, &to.join(entry.file_name()));
                }
            } else {
                fs::copy(&path, to.join(entry.file_name())).unwrap();
            }
        }
    }
    copy_tree(&repo.join("lib/std"), &copy);
    fs::write(copy.join("salvo.toml"), "[project]\nname = \"std\"\nversion = \"0.1.0\"\nstd = true\n").unwrap();
    // The diagnostics go to a file: a std checked against another std reports
    // hundreds of errors, more than a pipe holds while nothing reads it.
    let log = dir.join("stderr.txt");
    let mut child = Command::new(env!("CARGO_BIN_EXE_salvo"))
        .env("SALVO_CACHE_DIR", concat!(env!("CARGO_TARGET_TMPDIR"), "/salvo-cache"))
        .args(["analyze", "--src", copy.to_str().unwrap()])
        .stdout(std::process::Stdio::null())
        .stderr(fs::File::create(&log).unwrap())
        .spawn()
        .unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while child.try_wait().unwrap().is_none() {
        if std::time::Instant::now() > deadline {
            let _ = child.kill();
            panic!("`salvo analyze` of a doubled std did not finish within 60s");
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let stderr = fs::read_to_string(&log).unwrap();
    assert!(stderr.contains("analyzed "), "{stderr}");
}

/// [cli-dump] [dump-resolve] `salvo dump --phase resolve` prints each user
/// module's text with its names' resolutions in it, under a header naming the
/// file and module; `--module` keeps one. A program's errors go to stderr and
/// the dump is printed regardless.
#[test]
fn dump_prints_the_resolve_phase() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("analyze_dump_resolve");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("shapes.sv"), "export struct Point {\n    x: Int\n}\n").unwrap();
    fs::write(dir.join("main.sv"), "import shapes.Point\n\nfn main() [use] {\n    use StdConsole()\n    let p = Point { x: 1 }\n    println(\"${p.x} ${missing}\")\n}\n").unwrap();
    let out = salvo(&["dump", "--phase", "resolve", "--src", dir.to_str().unwrap(), "--module", "main"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{stderr}");
    assert!(stdout.starts_with("// main.sv — module main\n"), "{stdout}");
    assert!(stdout.contains("let p = Point@shapes { x: 1 }"), "{stdout}");
    assert!(stdout.contains("println(\"${p#{5:9}.x} ${missing#{???}}\")"), "{stdout}");
    assert!(!stdout.contains("shapes.sv"), "only the module asked for: {stdout}");
    assert!(stderr.contains("missing"), "the error is reported: {stderr}");
}

/// [cli-dump] [dump-parse-ast] [dump-generate-ir] The tree the parser built
/// and the IR, as `salvo dump` phases (they replaced `compile --emit-ast` and
/// `salvo ir`); a program whose type errors leave no IR exits 1.
#[test]
fn dump_prints_the_parse_ast_and_generate_ir_phases() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("analyze_dump_ast_ir");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("main.sv"), "fn twice(n: Int) -> Int {\n    return n * 2\n}\n").unwrap();
    let src = dir.to_str().unwrap();
    let out = salvo(&["dump", "--phase", "parse-ast", "--src", src]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(stdout.starts_with("// main.sv — module main\nModule {"), "{stdout}");
    assert!(stdout.contains("name: \"twice\""), "{stdout}");
    let out = salvo(&["dump", "--phase", "parse-ast", "--src", src, "--module", "std.core.list"]);
    assert!(String::from_utf8_lossy(&out.stdout).starts_with("// std/core/list.sv — module std.core.list\n"));
    let out = salvo(&["dump", "--phase", "generate-ir", "--src", src]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(stdout.contains("fn twice@main("), "{stdout}");
    fs::write(dir.join("main.sv"), "fn twice(n: Int) -> Int {\n    return \"no\"\n}\n").unwrap();
    let out = salvo(&["dump", "--phase", "generate-ir", "--src", src]);
    assert!(!out.status.success());
}

/// [cli-dump] [dump-type-check] [dump-rows] `salvo dump --phase type-check`
/// prints each file with the checker's choices written out (`--expr-types`
/// adds every expression's type), `--rows` the checker's facts per node,
/// and the flags belong to that phase alone. [type-query] [type-assert]
/// `type?` and `type!` print in the two dumps that print source
/// (resolution's bindings and the checker's choices) and in none of the IR;
/// a `type?` is a warning and leaves the exit code alone.
#[test]
fn dump_prints_the_type_check_phase() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("analyze_dump_type_check");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("main.sv"), "fn main() [use] {\n    use StdConsole()\n    let n = 1 + 2\n    type?(n)\n    type!(n: Int)\n    println(\"${n}\")\n}\n").unwrap();
    let src = dir.to_str().unwrap();
    let out = salvo(&["-v", "analyze", "--src", src]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "a type report fails nothing: {stderr}");
    assert!(stderr.contains("warning[type-query:type]") && stderr.contains("--> main.sv:4:5"), "{stderr}");
    let out = salvo(&["dump", "--phase", "type-check", "--src", src]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(stdout.starts_with("// main.sv — module main\n"), "{stdout}");
    assert!(stdout.contains("let n: Int = plus@std.core.basic(1, 2)\n    type?(n)\n    type!(n: Int)\n"), "{stdout}");
    assert!(stdout.contains("println@std.core.console(\"${to_str@std.core.basic(n)}\")"), "{stdout}");
    let out = salvo(&["dump", "--phase", "resolve", "--src", src]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("type?(n#{3:9})\n    type!(n#{3:9}: Int)"), "{stdout}");
    let out = salvo(&["dump", "--phase", "generate-ir", "--src", src]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(!stdout.contains("type?") && !stdout.contains("type!"), "nothing is lowered: {stdout}");
    let out = salvo(&["dump", "--phase", "type-check", "--expr-types", "--src", src]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("plus@std.core.basic(1#{: Int}, 2#{: Int})#{: Int}"), "{stdout}");
    let out = salvo(&["dump", "--phase", "type-check", "--rows", "--src", src]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.starts_with("module main (main.sv)\n"), "{stdout}");
    assert!(stdout.contains("`1 + 2`"), "{stdout}");
    let out = salvo(&["dump", "--phase", "resolve", "--rows", "--src", src]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("type-check phase"));
}

/// [doc-example] The examples in doc comments are checked with the program,
/// and what they get wrong is a warning at the comment line, keeping its id:
/// a module doc's or an exported declaration's example sees the module's
/// exported names, and a name it declares collides with the module's; a
/// private declaration's sees the private ones too; a `test` block is checked
/// as a test; `no-check` and other languages are skipped; an example's own
/// warnings (the unused `a`) are dropped; and only warnings, so the exit is 0.
#[test]
fn doc_examples_are_checked_and_reported_at_their_comments() {
    let dir = src_dir("doc_examples");
    let source = "\
// Squares, and the [area] of one.
//
// ```
// let a = area(Square { side: 2 })
// let n = secret()
// ```
//
// ```
// struct Square { edge: Int }
// ```

// A square, by its side.
//
// ```no-check
// this is not Salvo at all
// ```
//
// ```text
// nor is this
// ```
export struct Square {
    side: Int
}

// The area of a square.
//
// ```
// test \"the area of a unit square\" {
//     expect_eq(area(Square { side: 1 }), \"one\")
// }
// ```
export fn area(s: Square) -> Int {
    return s.side * s.side
}

// A private helper; its example sees private names.
//
// ```
// let n = secret() + helper()
// ```
fn helper() -> Int {
    return secret()
}

fn secret() -> Int {
    return 1
}
";
    fs::write(dir.join("shapes.sv"), source).unwrap();
    let out = salvo(&["-v", "analyze", "--format", "json", "--src", dir.to_str().unwrap()]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let got: Vec<(i64, String, String)> = json
        .as_array()
        .unwrap()
        .iter()
        .map(|d| (d["line"].as_i64().unwrap(), d["severity"].as_str().unwrap().to_string(), d["id"].as_str().unwrap().to_string()))
        .collect();
    let want = [
        (9, "mod-collision:import-conflict"),
        (5, "call-resolve:unknown-fn"),
        (29, "call-resolve:no-overload"),
    ];
    let want: Vec<(i64, String, String)> = want.iter().map(|(l, id)| (*l, "warning".to_string(), id.to_string())).collect();
    assert_eq!(got, want, "{}", String::from_utf8_lossy(&out.stdout));
}

/// [comptime-template-note] An error a stamp reports at its `by` site says
/// which line of the comptime fn raised it, and a mistake in the template
/// itself is reported at the template, once, whether or not anything stamps
/// it [comptime-template-check].
#[test]
fn a_stamp_error_names_the_template_line_and_a_template_mistake_is_reported_there() {
    let dir = src_dir("template_note");
    fs::write(
        dir.join("main.sv"),
        "struct Person {\n    name: Str\n    callback: (Int) -> Int\n}\n\nfn Person.describe(t: Person) -> Str by describe\n\ncomptime fn describe<T is Struct>(t: T) -> Str {\n    let out = Mut Str(\"\")\n    [for field in T.fields] {\n        [when field.type.kind] {\n            is Struct { out.(string/append)(\"s\") }\n            is Union { out.(string/append)(\"u\") }\n            is Tuple { out.(string/append)(\"t\") }\n            is FnType { refuse!(\"Cannot encode a function\") }\n            is Opaque { out.(string/append)(\"o\") }\n        }\n    }\n    return out\n}\n",
    )
    .unwrap();
    let out = salvo(&["analyze", "--src", dir.to_str().unwrap()]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "{stderr}");
    assert!(
        stderr.contains("Cannot encode a function (from comptime fn `describe`, main.sv:15:25)"),
        "the template line: {stderr}"
    );
    assert!(stderr.contains("main.sv:6:"), "still reported at the site: {stderr}");

    // A mistake in the template: at the template, once, with no stamp needed.
    fs::write(
        dir.join("main.sv"),
        "struct Person {\n    name: Str\n}\n\nfn Person.describe(t: Person) -> Str by describe\n\ncomptime fn describe<T is Struct>(t: T) -> Str {\n    let out = Mut Str(\"\")\n    [for field in t.fields] {\n        out.(string/append)(field.name)\n    }\n}\n",
    )
    .unwrap();
    let out = salvo(&["analyze", "--src", dir.to_str().unwrap()]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("`t` is not a binder") && stderr.contains("`T.fields`"), "{stderr}");
    assert!(stderr.contains("main.sv:9:") && stderr.contains("missing return"), "at the template: {stderr}");
    assert_eq!(stderr.matches("is not a binder").count(), 1, "once, not at each stamp: {stderr}");
}
