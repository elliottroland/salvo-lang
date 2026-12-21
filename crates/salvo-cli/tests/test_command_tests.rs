//! Integration tests for `salvo test` [test-run]: discovery, the report, and
//! std's own suite.
//!
//! The command compiles a generated harness and runs it with the backend's
//! toolchain, so the running tests need one (`rustc` by default, `kotlinc` for
//! the parity check) and skip gracefully without it. Discovery and the
//! refusals need none: they happen before anything is built.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// A fresh working directory under the target tmp dir.
fn work_dir(test: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("test_{test}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn salvo_in(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_salvo"))
        // [kt-std-library] The compiled std is cached in the test target.
        .env("SALVO_CACHE_DIR", concat!(env!("CARGO_TARGET_TMPDIR"), "/salvo-cache"))
        .current_dir(dir)
        .args(args)
        .output()
        .expect("failed to run salvo")
}

fn have(tool: &str) -> bool {
    salvo_testkit::tool(env!("CARGO_TARGET_TMPDIR"), tool).available
}

/// The stamp shape `run_tests.rs` uses, for the same reason: what decides the
/// outcome is the `salvo` binary, this test binary, and the toolchain.
fn e2e_stamp(test: &str, tools: &[&str]) -> Option<salvo_testkit::Stamp> {
    let mut parts: Vec<Vec<u8>> = vec![
        test.as_bytes().to_vec(),
        salvo_testkit::file_fingerprint(env!("CARGO_BIN_EXE_salvo")).into_bytes(),
        salvo_testkit::self_fingerprint().into_bytes(),
    ];
    for tool in tools {
        parts.push(
            salvo_testkit::tool(env!("CARGO_TARGET_TMPDIR"), tool)
                .version
                .into_bytes(),
        );
    }
    let refs: Vec<&[u8]> = parts.iter().map(|p| p.as_slice()).collect();
    salvo_testkit::cached(env!("CARGO_TARGET_TMPDIR"), &format!("test {test}"), &refs)
}

/// A module and its annex: one passing test, one failing, and one reaching a
/// *private* declaration — which is the whole point of the companion
/// [test-visibility].
const CALC: &str = r#"
export fn double(n: Int) -> Int {
    return n * 2
}

fn secret(n: Int) -> Int {
    return n + 1
}
"#;

const CALC_TESTS: &str = r#"
test "doubling works" {
    expect_eq(double(3), 6)
}

test "the annex sees a private helper" {
    expect_eq(secret(1), 2)
}

test "a failure names both values" {
    expect_eq(double(2), 5)
}
"#;

fn calc_dir(name: &str) -> PathBuf {
    let dir = work_dir(name);
    fs::write(dir.join("calc.sv"), CALC).unwrap();
    fs::write(dir.join("calc.test.sv"), CALC_TESTS).unwrap();
    dir
}

// ===== discovery, which needs no toolchain =====

/// [test-report] `--list` enumerates without running: the id is the module a
/// program would `import`, then the name as written.
#[test]
fn list_enumerates_every_test() {
    let dir = calc_dir("list");
    let out = salvo_in(&dir, &["test", "--src", ".", "--list"]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "calc :: doubling works\n\
         calc :: the annex sees a private helper\n\
         calc :: a failure names both values\n"
    );
}

/// [test-filter] The filter is a substring of the whole id.
#[test]
fn a_filter_selects_by_substring() {
    let dir = calc_dir("filter");
    let out = salvo_in(&dir, &["test", "--src", ".", "--list", "private"]);
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "calc :: the annex sees a private helper\n"
    );
}

/// [test-file] An annex with no module to be the annex *of* is a mistake —
/// a renamed or deleted production file with its tests left behind.
#[test]
fn an_orphan_annex_is_refused() {
    let dir = work_dir("orphan");
    fs::write(dir.join("calc.test.sv"), CALC_TESTS).unwrap();
    let out = salvo_in(&dir, &["test", "--src", ".", "--list"]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "stdout: {:?}", out.stdout);
    assert!(
        stderr.contains("no module `calc` to test") && stderr.contains("looking for a `calc.sv` beside it"),
        "{stderr}"
    );
}

/// [test-file] A `test` block in a production file names the annex as the fix
/// rather than being quietly compiled into the program.
#[test]
fn a_test_in_a_production_file_is_refused() {
    let dir = work_dir("in_production");
    fs::write(
        dir.join("calc.sv"),
        "export fn double(n: Int) -> Int {\n    return n * 2\n}\n\n\
         test \"nope\" {\n    expect(true, \"never runs\")\n}\n",
    )
    .unwrap();
    let out = salvo_in(&dir, &["-v", "test", "--src", ".", "--list"]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success());
    assert!(
        stderr.contains("calc.test.sv") && stderr.contains("error[test-file:test-in-production]"),
        "{stderr}"
    );
}

/// [test-file] `compile` does not walk annexes at all, which is the whole of
/// how tests stay out of a production build: nothing to strip.
#[test]
fn a_production_build_ignores_the_annex() {
    let dir = calc_dir("production_build");
    let out = salvo_in(&dir, &["compile", "--backend", "rust", "--src", ".", "--target", "out"]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{stderr}");
    assert!(
        !stderr.contains("calc.test.sv"),
        "the annex took part in the build: {stderr}"
    );
    assert!(!dir.join("out").join("calc").join("test.rs").exists());
}

/// [test-decl] Two tests cannot share a name: the name is what identifies one
/// to the runner.
#[test]
fn duplicate_names_are_refused() {
    let dir = work_dir("duplicate");
    fs::write(dir.join("calc.sv"), CALC).unwrap();
    fs::write(
        dir.join("calc.test.sv"),
        "test \"same\" {\n    expect(true, \"a\")\n}\n\n\
         test \"same\" {\n    expect(true, \"b\")\n}\n",
    )
    .unwrap();
    let out = salvo_in(&dir, &["test", "--src", ".", "--list"]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success());
    assert!(stderr.contains("a test called `same` is already declared in this file"), "{stderr}");
}

// ===== running =====

/// Tests that print: a passing one, one that ends without a newline, and a
/// failing one.
const PRINTING_TESTS: &str = r#"
test "a quiet pass" {
    use StdConsole()
    println("pass line")
    expect_eq(double(1), 2)
}

test "an unterminated print" {
    use StdConsole()
    print("partial")
}

test "a loud failure" {
    use StdConsole()
    println("fail line")
    expect_eq(double(2), 5)
}
"#;

/// [test-report] [test-output] The report and the output under it, the same
/// on both backends: a pass with its milliseconds, a failure with its message
/// indented under it, and a closing count (asserted with the timings
/// normalized away); a test's stdout shown under it — by default only for a
/// failure, with `--output all` for every test, and not at all with
/// `--streams stderr`. Output a test leaves without a newline keeps its
/// verdict (it was glued to the protocol line, lost, and the test reported
/// `DIED`). A failing test fails the command: the exit code is what a CI
/// reads. `[test]` in the manifest sets the same, and its `backend` wins over
/// `[build]`'s.
///
/// What a backend contributes is the harness's report, every test's output
/// in it, which `--output all` shows whole: that runs on both, over one annex
/// holding both kinds of test (merged 2026-10-29: the report and the output
/// were a build per backend each). Which of it is shown is the CLI's
/// rendering of the same report (`render_stream`), so the default and
/// `--streams stderr` run on Rust alone — each run is a whole build, and on
/// Kotlin a `kotlinc`.
#[test]
fn the_report_and_its_output_read_the_same_on_both_backends() {
    // Keyed on the binary: `salvo test` builds annexes, which `compile` does not emit.
    let Some(stamp) = e2e_stamp("report_and_output", &["rustc", "kotlinc"]) else {
        return;
    };
    let annex = format!("{CALC_TESTS}{PRINTING_TESTS}");
    let calc = "test calc :: doubling works ... ok (N ms)\n\
                test calc :: the annex sees a private helper ... ok (N ms)\n\
                test calc :: a failure names both values ... FAILED\n\
                \x20   expected 5, got 4\n\
                \x20   thrown    std/test:N:N    in std/test/expect_eq\n\
                \x20   called    calc/test:11:5  in test \"a failure names both values\"\n";
    let failure = "test calc :: a loud failure ... \n  fail line\ntest calc :: a loud failure ... FAILED\n    expected 5, got 4\n    thrown    std/test:N:N    in std/test/expect_eq\n    called    calc/test:28:5  in test \"a loud failure\"\n";
    for (backend, tool) in [("rust", "rustc"), ("kotlin", "kotlinc")] {
        if !have(tool) {
            eprintln!("skipping {backend}: {tool} not found on PATH");
            continue;
        }
        let dir = work_dir(&format!("report_{backend}"));
        fs::write(dir.join("calc.sv"), CALC).unwrap();
        fs::write(dir.join("calc.test.sv"), &annex).unwrap();
        let run = |args: &[&str]| {
            let mut all = vec!["test", "--backend", backend, "--src", "."];
            all.extend_from_slice(args);
            let out = salvo_in(&dir, &all);
            (normalize_std_places(&normalize_ms(&String::from_utf8_lossy(&out.stdout))), out.status.success(), String::from_utf8_lossy(&out.stderr).to_string())
        };
        let (stdout, ok, stderr) = run(&["--output", "all"]);
        assert_eq!(
            stdout,
            format!(
                "{calc}\
                 test calc :: a quiet pass ... \n  pass line\ntest calc :: a quiet pass ... ok (N ms)\n\
                 test calc :: an unterminated print ... \n  partial\ntest calc :: an unterminated print ... ok (N ms)\n\
                 {failure}\n6 tests: 4 passed, 2 failed\n"
            ),
            "{backend}: `--output all` (stderr: {stderr})"
        );
        // A failing test fails the command: exit code is what a CI reads.
        assert!(!ok, "{backend} reported success");
        if backend != "rust" {
            continue;
        }
        assert_eq!(
            run(&[]).0,
            format!(
                "{calc}\
                 test calc :: a quiet pass ... ok (N ms)\n\
                 test calc :: an unterminated print ... ok (N ms)\n\
                 {failure}\n6 tests: 4 passed, 2 failed\n"
            ),
            "{backend}: the default shows a failure's output only"
        );
        assert!(!run(&["--output", "all", "--streams", "stderr"]).0.contains("line"), "{backend}: `--streams stderr`");
    }
    // The manifest: `[test] backend` over `[build] backend`, and `output`.
    if have("rustc") {
        let dir = work_dir("output_manifest");
        fs::write(dir.join("calc.sv"), CALC).unwrap();
        fs::write(dir.join("calc.test.sv"), PRINTING_TESTS).unwrap();
        fs::write(
            dir.join("salvo.toml"),
            "[project]\nname = \"calc\"\nversion = \"0.1.0\"\n\n[build]\nbackend = \"*\"\n\n[test]\nbackend = \"rust\"\noutput = \"all\"\n",
        )
        .unwrap();
        let out = salvo_in(&dir, &["test"]);
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(!stdout.contains("rust:") && !stdout.contains("kotlin:"), "one backend: {stdout}");
        assert!(stdout.contains("  pass line\n"), "`output = \"all\"`: {stdout}");
    }
    stamp.verified();
}

/// A run where everything passes succeeds, and says so. [test-run] Modules
/// `a.b` and `a_b` make run fns of one name, and each test still runs its own.
#[test]
fn a_green_run_succeeds() {
    if !have("rustc") {
        eprintln!("skipping: rustc not found on PATH");
        return;
    }
    let dir = calc_dir("green");
    fs::create_dir_all(dir.join("a")).unwrap();
    fs::write(dir.join("a/b.sv"), "fn one() -> Int {\n    return 1\n}\n").unwrap();
    fs::write(dir.join("a/b.test.sv"), "test \"doubling a.b\" {\n    expect_eq(one(), 1)\n}\n").unwrap();
    fs::write(dir.join("a_b.sv"), "fn two() -> Int {\n    return 2\n}\n").unwrap();
    fs::write(dir.join("a_b.test.sv"), "test \"doubling a_b\" {\n    expect_eq(two(), 2)\n}\n").unwrap();
    let out = salvo_in(&dir, &["test", "--src", ".", "doubling"]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{stderr}");
    assert_eq!(
        normalize_ms(&String::from_utf8_lossy(&out.stdout)),
        "test a.b :: doubling a.b ... ok (N ms)\n\
         test a_b :: doubling a_b ... ok (N ms)\n\
         test calc :: doubling works ... ok (N ms)\n\n3 tests: 3 passed\n"
    );
}

/// [diag-generated-hidden] A project whose tests are in a non-main module
/// gets a harness calling `__salvo_test_…@mod.test(config)`; nothing the
/// compiler wrote there is the user's to see.
#[test]
fn the_generated_harness_draws_no_warning() {
    if !have("rustc") {
        eprintln!("skipping: rustc not found on PATH");
        return;
    }
    let dir = work_dir("harness_no_warning");
    fs::create_dir_all(dir.join("a")).unwrap();
    fs::write(dir.join("a/b.sv"), "fn one() -> Int {\n    return 1\n}\n").unwrap();
    fs::write(dir.join("a/b.test.sv"), "test \"one\" {\n    expect_eq(one(), 1)\n}\n\ntest \"again\" {\n    expect_eq(one(), 1)\n}\n").unwrap();
    let out = salvo_in(&dir, &["test", "--src", "."]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{stderr}");
    assert!(!stderr.contains("__salvo_test_"), "{stderr}");
    assert!(!stderr.contains("warning"), "{stderr}");
}

/// [std-shadow] std's own suite, run the way a session runs it: the checkout's
/// `lib/` replaces the copy compiled into the binary, so these tests exercise
/// the working tree. Once per backend, each gated on its own toolchain.
#[test]
fn std_tests_pass_on_rust() {
    std_tests_pass_on("rust", "rustc");
}

#[test]
fn std_tests_pass_on_kotlin() {
    std_tests_pass_on("kotlin", "kotlinc");
}

fn std_tests_pass_on(backend: &str, tool: &str) {
    // Keyed on the binary: `salvo test` builds annexes, which `compile` does not emit.
    let Some(stamp) = e2e_stamp(&format!("std_tests_{backend}"), &[tool]) else {
        return;
    };
    if !have(tool) {
        eprintln!("skipping: {tool} not found on PATH");
        return;
    }
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    let target = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("std_suite_{backend}"));
    // A wall-clock limit: std's tests now drive the runtime's own scheduler,
    // and a scheduler bug is a hang — which has to fail the suite rather than
    // stall it (AGENTS.md: watch the clock).
    let child = Command::new(env!("CARGO_BIN_EXE_salvo"))
        // [kt-std-library] The compiled std is cached in the test target.
        .env("SALVO_CACHE_DIR", concat!(env!("CARGO_TARGET_TMPDIR"), "/salvo-cache"))
        .current_dir(&repo)
        .args(["test", "--backend", backend, "--src", "lib", "--target"])
        .arg(&target)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("failed to run salvo");
    let out = wait_with_limit(child, 240);
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{backend}: stdout: {stdout}\nstderr: {stderr}");
    assert!(stdout.contains("std.heap :: "), "{backend}: no heap tests ran: {stdout}");
    assert!(
        !stdout.contains("FAILED") && !stdout.contains("failed"),
        "{backend}: {stdout}"
    );
    stamp.verified();
}

/// A line and column inside std (`std/test:148:9`) move with every edit of
/// std's source, so a report that names one is compared with `N:N`. The
/// token keeps its width, so the expected text still assumes a three-digit
/// line and a one-digit column.
fn normalize_std_places(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find("std/test:") {
        let after = at + "std/test:".len();
        out.push_str(&rest[..after]);
        let tail = &rest[after..];
        let len = tail.find(|c: char| !c.is_ascii_digit() && c != ':').unwrap_or(tail.len());
        out.push_str("N:N");
        out.push_str(&" ".repeat(len.saturating_sub(3)));
        rest = &tail[len..];
    }
    out.push_str(rest);
    out
}

/// Timings are the one part of the report that cannot be asserted.
fn normalize_ms(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(" ms)") {
        let head = &rest[..at];
        let cut = head.rfind('(').expect("a timing has its parenthesis");
        out.push_str(&head[..=cut]);
        out.push_str("N ms)");
        rest = &rest[at + " ms)".len()..];
    }
    out.push_str(rest);
    out
}

/// [test-recover] A test that traps — a failed `assert!` [assert-trap], a
/// subscript out of range — is **that test's failure**, not the end of the run:
/// the generated harness catches it and the report names it like any other
/// failure (user decision 2026-09-23, A-5, revised the same day to catch in the
/// harness rather than restart the process).
#[test]
fn a_trapping_test_fails_and_the_run_continues() {
    // Keyed on the binary: `salvo test` builds annexes, which `compile` does not emit.
    let Some(stamp) = e2e_stamp("trap_recovery", &["rustc"]) else {
        return;
    };
    if !have("rustc") {
        eprintln!("skipping: rustc not found on PATH");
        return;
    }
    let dir = work_dir("trap_recovery");
    fs::write(dir.join("calc.sv"), CALC).unwrap();
    fs::write(
        dir.join("calc.test.sv"),
        "test \"before\" {\n    expect_eq(double(2), 4)\n}\n\n\
         test \"traps\" {\n    let n = double(3)\n    \
         assert!(n > 100, \"n should exceed 100, was ${n}\")\n}\n\n\
         test \"after\" {\n    expect_eq(double(5), 10)\n}\n",
    )
    .unwrap();
    let out = salvo_in(&dir, &["test", "--src", "."]);
    let stdout = normalize_ms(&String::from_utf8_lossy(&out.stdout));
    let stderr = String::from_utf8_lossy(&out.stderr);
    // The trap's own words, under the test that caused it — and reported as a
    // failure, in the one process.
    assert_eq!(
        stdout,
        "test calc :: before ... ok (N ms)\n\
         test calc :: traps ... FAILED\n\
         \x20   salvo: n should exceed 100, was 6 at calc/test:7:5\n\
         test calc :: after ... ok (N ms)\n\
         \n\
         3 tests: 2 passed, 1 failed\n",
        "stderr: {stderr}"
    );
    // Nothing died, so nothing was re-run and no host trace reached the user.
    assert!(!stderr.contains("re-running"), "{stderr}");
    assert!(!stderr.contains("panicked"), "{stderr}");
    assert!(!out.status.success());
    stamp.verified();
}

/// [test-filter] `salvo test --clean-target both` deletes the generated harness
/// after the report, exactly as `run` deletes a program's sources (user decision
/// 2026-09-26). The default stays `before`, so a failure can be read.
#[test]
fn test_honours_clean_target() {
    // Keyed on the binary: `salvo test` builds annexes, which `compile` does not emit.
    let Some(__stamp) = e2e_stamp("test_clean_target", &["rustc"]) else {
        return;
    };
    if !have("rustc") {
        eprintln!("skipping: rustc not found on PATH");
        return;
    }
    let dir = work_dir("clean_target");
    fs::write(dir.join("m.sv"), "export fn two() -> Int {\n    return 2\n}\n").unwrap();
    fs::write(
        dir.join("m.test.sv"),
        "test \"two is two\" {\n    expect(two() == 2, \"two\")\n}\n",
    )
    .unwrap();
    let target = dir.join(".out");

    // The default leaves the harness in place.
    let out = salvo_in(
        &dir,
        &["test", "--src", ".", "--target", ".out"],
    );
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(target.exists(), "the default keeps the generated harness");

    // `both` deletes it.
    let out = salvo_in(
        &dir,
        &["test", "--src", ".", "--target", ".out", "--clean-target", "both"],
    );
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(!target.exists(), "`both` should delete the target after the report");
    __stamp.verified();
}

/// Waits for [child], killing it and failing after [secs] seconds. Both pipes
/// are drained on threads of their own, so a chatty child cannot fill one and
/// block while the limit is being watched.
fn wait_with_limit(mut child: std::process::Child, secs: u64) -> std::process::Output {
    use std::io::Read;
    let mut out_pipe = child.stdout.take().expect("piped stdout");
    let mut err_pipe = child.stderr.take().expect("piped stderr");
    let out_thread = std::thread::spawn(move || {
        let mut b = Vec::new();
        let _ = out_pipe.read_to_end(&mut b);
        b
    });
    let err_thread = std::thread::spawn(move || {
        let mut b = Vec::new();
        let _ = err_pipe.read_to_end(&mut b);
        b
    });
    let start = std::time::Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().expect("failed to poll salvo") {
            break status;
        }
        if start.elapsed() > std::time::Duration::from_secs(secs) {
            let _ = child.kill();
            let _ = child.wait();
            let stdout = out_thread.join().unwrap_or_default();
            panic!(
                "`salvo test --src lib` ran past {secs}s and was killed — a hang\nstdout: {}",
                String::from_utf8_lossy(&stdout)
            );
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    };
    std::process::Output {
        status,
        stdout: out_thread.join().unwrap_or_default(),
        stderr: err_thread.join().unwrap_or_default(),
    }
}

/// [test-body-throw] A test body may throw any error: a call that throws something other than a
/// `Failure`, or a `throw` of one, fails the test with the member's `to_str` text, or its
/// declared name where it has none, the same on both backends. Passing bodies pass, a `try` of
/// the body catches first, and the property and actor kinds fail the same way.
#[test]
fn a_test_body_may_throw_any_error() {
    let Some(stamp) = e2e_stamp("test_body_throw", &["rustc", "kotlinc"]) else {
        return;
    };
    let source = r#"import std/throw/Throw

export struct Boom {
    code: Int
}

export struct Quiet {
    n: Int
}

export type Code = Bad Int | Worse Str

export fn to_str(b: Boom) [] -> Str => b {
    return "boom ${b.code}"
}

export fn boom() [Throw<Boom>] -> None {
    throw(Boom { code: 7 })
}

export fn quiet() [Throw<Quiet>] -> None {
    throw(Quiet { n: 1 })
}

export fn fine() [Throw<Boom>] -> Int {
    return 3
}

export fn either(n: Int) [Throw<Boom | Quiet>] -> Int {
    if n == 0 {
        throw(Boom { code: 1 })
    }
    if n == 1 {
        throw(Quiet { n: 2 })
    }
    return n
}

export fn coded(n: Int) [Throw<Code | Boom>] -> Int {
    if n == 0 {
        throw(Bad 4)
    }
    if n == 1 {
        throw(Boom { code: 5 })
    }
    return n
}

export fn maybe(n: Int) -> Int? {
    if n > 0 {
        return n
    }
    return None
}
"#;
    let tests = r#"import std/throw/Throw

test "to_str is the message" {
    boom()
}

test "no to_str: the name" {
    quiet()
}

test "a body that throws nothing passes" {
    expect_eq(fine(), 3)
}

test "a row: the first member" {
    either(0)
}

test "a row: the second member" {
    either(1)
}

test "a row that is not thrown passes" {
    expect_eq(either(5), 5)
}

test "a written throw of a Str" {
    throw("own text")
}

test "a Str and a Failure" {
    expect_eq(1, 1)
    if true {
        throw("second")
    }
    throw(Failure { message: "first" })
}

test "a Failure keeps its message" {
    throw(Failure { message: "my failure" })
}

test "a named union member" {
    coded(0)
}

test "a named union row, its other member" {
    coded(1)
}

test "a removed arm thrown on" {
    let n = maybe(0) ?: throw(Quiet { n: 3 })
    expect_eq(n, 1)
}

test "an expectation before a throw" {
    expect_eq(1, 2)
    quiet()
}

test "a try of the body catches first" {
    let r = try {
        boom()
    }
    expect(r is Err, "caught")
}

test "a return before the throw" {
    if fine() == 3 {
        return
    }
    quiet()
}

test "a throw in a loop" {
    let xs = List(0, 1, 2)
    for i in xs {
        either(i + 1)
    }
}

test "a struct and a Str: the Str" {
    if fine() == 3 {
        throw("str branch")
    }
    boom()
}

test "a struct and a Str: the struct" {
    if fine() == 4 {
        throw("str branch")
    }
    boom()
}

test property "a property"(n: Int) {
    boom()
}

test actor "an actor test" {
    boom()
}
"#;
    let expected = [
        "test errs :: to_str is the message ... FAILED",
        "    boom 7",
        "    thrown    errs:18:5      in errs/boom",
        "    called    errs/test:4:5  in test \"to_str is the message\"",
        "test errs :: no to_str: the name ... FAILED",
        "    Quiet",
        "    thrown    errs:22:5      in errs/quiet",
        "    called    errs/test:8:5  in test \"no to_str: the name\"",
        "test errs :: a body that throws nothing passes ... ok (N ms)",
        "test errs :: a row: the first member ... FAILED",
        "    boom 1",
        "    thrown    errs:31:9       in errs/either",
        "    called    errs/test:16:5  in test \"a row: the first member\"",
        "test errs :: a row: the second member ... FAILED",
        "    Quiet",
        "    thrown    errs:34:9       in errs/either",
        "    called    errs/test:20:5  in test \"a row: the second member\"",
        "test errs :: a row that is not thrown passes ... ok (N ms)",
        "test errs :: a written throw of a Str ... FAILED",
        "    own text",
        "    thrown    errs/test:28:5  in test \"a written throw of a Str\"",
        "test errs :: a Str and a Failure ... FAILED",
        "    second",
        "    thrown    errs/test:34:9  in test \"a Str and a Failure\"",
        "test errs :: a Failure keeps its message ... FAILED",
        "    my failure",
        "    thrown    errs/test:40:5  in test \"a Failure keeps its message\"",
        "test errs :: a named union member ... FAILED",
        "    Code",
        "    thrown    errs:41:9       in errs/coded",
        "    called    errs/test:44:5  in test \"a named union member\"",
        "test errs :: a named union row, its other member ... FAILED",
        "    boom 5",
        "    thrown    errs:44:9       in errs/coded",
        "    called    errs/test:48:5  in test \"a named union row, its other member\"",
        "test errs :: a removed arm thrown on ... FAILED",
        "    Quiet",
        "    thrown    errs/test:52:25  in test \"a removed arm thrown on\"",
        "test errs :: an expectation before a throw ... FAILED",
        "    expected 2, got 1",
        "    thrown    std/test:N:N    in std/test/expect_eq",
        "    called    errs/test:57:5  in test \"an expectation before a throw\"",
        "test errs :: a try of the body catches first ... ok (N ms)",
        "test errs :: a return before the throw ... ok (N ms)",
        "test errs :: a throw in a loop ... FAILED",
        "    Quiet",
        "    thrown    errs:34:9       in errs/either",
        "    called    errs/test:78:9  in test \"a throw in a loop\"",
        "test errs :: a struct and a Str: the Str ... FAILED",
        "    str branch",
        "    thrown    errs/test:84:9  in test \"a struct and a Str: the Str\"",
        "test errs :: a struct and a Str: the struct ... FAILED",
        "    boom 7",
        "    thrown    errs:18:5       in errs/boom",
        "    called    errs/test:93:5  in test \"a struct and a Str: the struct\"",
        "test errs :: a property ... FAILED",
        "    boom 7",
    ]
    .join("\n")
        + "\n";
    for (backend, tool) in [("rust", "rustc"), ("kotlin", "kotlinc")] {
        if !have(tool) {
            eprintln!("skipping {backend}: {tool} not found on PATH");
            continue;
        }
        let dir = work_dir(&format!("test_body_throw_{backend}"));
        fs::write(dir.join("errs.sv"), source).unwrap();
        fs::write(dir.join("errs.test.sv"), tests).unwrap();
        let out = salvo_in(&dir, &["test", "--src", ".", "--backend", backend]);
        let stdout = normalize_std_places(&normalize_ms(&String::from_utf8_lossy(&out.stdout)));
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success(), "{backend}: the failing tests fail the run");
        assert!(stdout.starts_with(&expected), "{backend}:\n{stdout}\nstderr: {stderr}");
        // The property test's counterexample and the actor test's failure follow its message.
        assert!(stdout.contains("test errs :: an actor test ... FAILED\n    boom 7\n"), "{backend}: {stdout}");
        assert!(stdout.contains("20 tests: 4 passed, 16 failed"), "{backend}: {stdout}");
    }
    stamp.verified();
}

// ===== error traces under a failed test [error-trace-test] =====

const TRACE_SOURCE: &str = r#"import std/throw/

export fn read_port(text: Str) [Throw<Str>] -> Int {
    let n = parse_int(text)
    if n is Some port { return port }
    throw("not a number: ${text}")
}

export fn load_checked(text: Str) [Throw<Str>] -> Int {
    let result = try { read_port(text) }
    when result {
        is Ok port { return port }
        is Err why { throw("bad config: ${why}", cause = result) }
    }
}

export fn small(xs: List<Int>) [Throw<Str>] -> Int {
    if size(xs) > 2 {
        throw("too long: ${size(xs)}")
    }
    return size(xs)
}
"#;

const TRACE_TESTS: &str = r#"test "port is 80" {
    let port = 8080
    expect_eq(port, 80)
}

test "loads checked" {
    let port = load_checked("80x")
    expect_eq(port, 80)
}

test "traps" {
    assert!(1 > 2, "nope")
}

test property(runs=50) "short lists"(xs: List<Int>) {
    let n = small(xs)
    expect(n < 3, "short")
}

test actor "an actor test" {
    let port = load_checked("x")
    expect_eq(port, 1)
}

test "a long message" {
    throw("bad input at 3:\n  {\"a\": x\n\n         ^\n")
}

test "a nul" {
    throw("a\0b")
}
"#;

/// The report of `TRACE_SOURCE` and `TRACE_TESTS` on each backend, built once
/// for the four tests below; `None` when a toolchain is missing.
fn trace_reports() -> &'static Option<[String; 2]> {
    static REPORTS: std::sync::OnceLock<Option<[String; 2]>> = std::sync::OnceLock::new();
    REPORTS.get_or_init(|| {
        if !have("rustc") || !have("kotlinc") {
            eprintln!("skipping: rustc or kotlinc not found on PATH");
            return None;
        }
        let mut reports = Vec::new();
        for backend in ["rust", "kotlin"] {
            let dir = work_dir(&format!("trace_report_{backend}"));
            fs::write(dir.join("config.sv"), TRACE_SOURCE).unwrap();
            fs::write(dir.join("config.test.sv"), TRACE_TESTS).unwrap();
            let out = salvo_in(&dir, &["test", "--src", ".", "--backend", backend, "--arg", "run_seed=7"]);
            let stdout = normalize_std_places(&normalize_ms(&String::from_utf8_lossy(&out.stdout)));
            assert!(!out.status.success(), "{backend}: {stdout}");
            reports.push(stdout);
        }
        Some([reports.remove(0), reports.remove(0)])
    })
}

/// One test's block of the report: its header line up to the next header.
fn report_of(report: &str, test: &str) -> String {
    let header = format!("test config :: {test} ... ");
    let start = report.find(&header).unwrap_or_else(|| panic!("no `{test}` in\n{report}"));
    let rest = &report[start..];
    let end = rest[1..].find("\ntest ").or_else(|| rest.find("\n\n")).map(|at| at + 2).unwrap_or(rest.len());
    rest[..end].trim_end_matches('\n').to_string() + "\n"
}

fn trace_block(test: &str, expected: &str) {
    let Some(stamp) = e2e_stamp(&format!("trace_{test}"), &["rustc", "kotlinc"]) else {
        return;
    };
    let Some([rust, kotlin]) = trace_reports() else {
        return;
    };
    assert_eq!(report_of(rust, test), expected, "rust");
    assert_eq!(report_of(kotlin, test), expected, "kotlin");
    stamp.verified();
}

/// [error-trace-test] A failed `expect_eq` reports the throw inside std and
/// the line of the user's call, and nothing of the harness that ran the test.
#[test]
fn a_failed_expect_eq_prints_its_error_trace() {
    trace_block(
        "port is 80",
        "test config :: port is 80 ... FAILED\n\
         \x20   expected 80, got 8080\n\
         \x20   thrown    std/test:N:N     in std/test/expect_eq\n\
         \x20   called    config/test:3:5  in test \"port is 80\"\n",
    );
}

/// [error-trace-test] A failure that chains its cause prints both traces,
/// the new failure first and the cause after `caused by:`.
#[test]
fn a_json_style_cause_prints_both_sections() {
    trace_block(
        "loads checked",
        "test config :: loads checked ... FAILED\n\
         \x20   bad config: not a number: 80x\n\
         \x20   thrown    config:13:22      in config/load_checked\n\
         \x20   called    config/test:7:16  in test \"loads checked\"\n\
         \x20   caused by:\n\
         \x20   thrown    config:6:5    in config/read_port\n\
         \x20   called    config:10:24  in config/load_checked\n\
         \x20   caught    config:10:18  in config/load_checked\n",
    );
}

/// [error-trace-test] A trap is not a throw: its report keeps the message and
/// the place it names, and has no trace.
#[test]
fn a_trap_prints_no_trace() {
    trace_block(
        "traps",
        "test config :: traps ... FAILED\n\
         \x20   salvo: nope at config/test:12:5\n",
    );
}

/// [error-trace-test] A property test shows the trace of the shrunk failure's
/// last attempt, under its arguments and above the line that runs it again.
#[test]
fn a_property_failure_prints_the_trace_of_the_shrunk_case() {
    trace_block(
        "short lists",
        "test config :: short lists ... FAILED\n\
         \x20   too long: 3\n\
         \x20   falsified after 1 of 50 runs, shrunk 31 times\n\
         \x20     xs = [0, 0, 0]\n\
         \x20   thrown    config:19:9        in config/small\n\
         \x20   called    config/test:16:13  in test \"short lists\"\n\
         \x20   re-run: salvo test \"config :: short lists\" --arg seed=7057546455894103815\n",
    );
}

/// [error-trace-test] A message of several lines keeps its layout and the
/// trace follows it.
#[test]
fn a_multi_line_message_keeps_its_layout_above_the_trace() {
    trace_block(
        "a long message",
        "test config :: a long message ... FAILED\n\
         \x20   bad input at 3:\n\
         \x20     {\"a\": x\n\
         \x20   \n\
         \x20            ^\n\
         \x20   \n\
         \x20   thrown    config/test:26:5  in test \"a long message\"\n",
    );
}

/// [error-trace-test] A NUL inside a message is part of the message: the
/// kinds pack a trace after the last one.
#[test]
fn a_nul_in_a_message_stays_in_the_message() {
    trace_block(
        "a nul",
        "test config :: a nul ... FAILED\n\
         \x20   a\0b\n\
         \x20   thrown    config/test:30:5  in test \"a nul\"\n",
    );
}

/// [error-trace-test] An actor test reports the trace of its failure too.
#[test]
fn an_actor_failure_prints_its_error_trace() {
    trace_block(
        "an actor test",
        "test config :: an actor test ... FAILED\n\
         \x20   bad config: not a number: x\n\
         \x20   thrown    config:13:22       in config/load_checked\n\
         \x20   called    config/test:21:16  in test \"an actor test\"\n\
         \x20   caused by:\n\
         \x20   thrown    config:6:5    in config/read_port\n\
         \x20   called    config:10:24  in config/load_checked\n\
         \x20   caught    config:10:18  in config/load_checked\n",
    );
}

/// [test-actor] [test-kind] Actor tests run on the virtual runtime, in a
/// program of their own after the plain tests: a timer fires without the wait,
/// a wait nothing can answer is the deadlock report (the test's death, and the
/// rest re-run in a fresh process), and the seed is what the declaration says.
#[test]
fn actor_tests_run_on_the_virtual_runtime() {
    // Keyed on the binary: `salvo test` builds annexes, which `compile` does not emit.
    let Some(stamp) = e2e_stamp("actor_tests", &["rustc"]) else {
        return;
    };
    if !have("rustc") {
        eprintln!("skipping: rustc not found on PATH");
        return;
    }
    let dir = work_dir("actor_tests");
    fs::write(dir.join("calc.sv"), CALC).unwrap();
    fs::write(
        dir.join("calc.test.sv"),
        r#"import std/time/

actor effect Hoard {
    send fn ask(out: Reply<Int>) => !out
}

// Keeps every reply, answering none.
handler Hoarding() for Hoard {
    mailbox { capacity: 2 }
    state {
        kept: Mut List<Reply<Int>> = Mut List()
    }

    send fn ask(out: Reply<Int>) {
        add(kept, out)
    }
}

test actor "a day passes at once" {
    let timer = spawn DefaultTimer() on pool(1)
    use DefaultTicker()
    let fired = waitfor answer: Reply<Fired> {
        timer.after(hours(24), answer)
    }
    expect_eq(fired.at.nanos, hours(24).nanos)
}

test "a plain test" {
    expect_eq(double(2), 4)
}

test actor(seed=3) "nobody answers" {
    let hoard = spawn Hoarding() on pool(1)
    let n = waitfor answer: Reply<Int> {
        hoard.ask(answer)
    }
    expect_eq(n, 1)
}

test actor "after the death" {
    use DefaultTicker()
    expect_eq(tick().nanos, 0L)
}
"#,
    )
    .unwrap();
    let out = salvo_in(&dir, &["test", "--src", "."]);
    let stdout = normalize_ms(&String::from_utf8_lossy(&out.stdout));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stdout.contains("test calc :: a plain test ... ok"), "{stdout}\n{stderr}");
    assert!(stdout.contains("test calc :: a day passes at once ... ok"), "{stdout}\n{stderr}");
    assert!(stdout.contains("test calc :: after the death ... ok"), "{stdout}\n{stderr}");
    // The plain test runs first, in the threaded program.
    assert!(
        stdout.find("a plain test").unwrap() < stdout.find("a day passes").unwrap(),
        "{stdout}"
    );
    assert!(stdout.contains("salvo: deadlock"), "{stdout}\n{stderr}");
    assert!(!out.status.success());
    stamp.verified();
}

/// [test-property] A property test's runs, shrinking and report: a failure
/// shrinks to a small counterexample, printed with its parameters and the
/// line that runs it again; the same seed gives the same report on both
/// backends and under a filter; `--runs` overrides the test's own `runs=`;
/// a dependent parameter and a derived generator take part.
#[test]
fn property_tests_shrink_and_report_their_counterexample() {
    let Some(stamp) = e2e_stamp("property_tests", &["rustc", "kotlinc"]) else {
        return;
    };
    if !have("rustc") || !have("kotlinc") {
        eprintln!("skipping: rustc or kotlinc not found on PATH");
        return;
    }
    let dir = work_dir("property_tests");
    fs::write(
        dir.join("sums.sv"),
        r#"export struct Pair : ToStr<self> by auto/ {
    a: Int,
    b: Int
}

// Wrong on purpose: adds the first three elements only.
export fn short_sum(xs: List<Int>) -> Int {
    let s = 0
    let i = 0
    while i < size(xs) && i < 3 {
        s = s + (get(xs, i) ?: 0)
        i = i + 1
    }
    return s
}
"#,
    )
    .unwrap();
    fs::write(
        dir.join("sums.test.sv"),
        r#"fn gen() -> Gen<Pair> by random/

test property(runs=3) "the sum adds everything"(xs: List<Int>) {
    let s = 0
    for x in xs {
        s = s + x
    }
    expect_eq(short_sum(xs), s)
}

test property "an index is in bounds"(xs: NonEmpty List<Int>, i: Idx(xs) Int) {
    expect(i >= 0 && i < size(xs), "in bounds")
    let _v: Int = get(xs, i)
}

test property "pairs add both ways"(p: Pair) {
    expect_eq(p.a + p.b, p.b + p.a)
}
"#,
    )
    .unwrap();
    let report = |backend: &str, extra: &[&str]| {
        let mut args = vec!["test", "--src", ".", "--backend", backend, "--arg", "run_seed=7", "--arg", "runs=200"];
        args.extend_from_slice(extra);
        let out = salvo_in(&dir, &args);
        let stdout = normalize_ms(&String::from_utf8_lossy(&out.stdout));
        let stderr = String::from_utf8_lossy(&out.stderr).to_string();
        assert!(!out.status.success(), "{stdout}\n{stderr}");
        (stdout, stderr)
    };
    let (rust, stderr) = report("rust", &[]);
    assert!(rust.contains("test sums :: the sum adds everything ... FAILED"), "{rust}\n{stderr}");
    // `--runs 200` over the test's `runs=3`.
    assert!(rust.contains("of 200 runs"), "{rust}");
    assert!(rust.contains("      xs = [0, 0, 0, "), "{rust}");
    assert!(rust.contains("    re-run: salvo test \"sums :: the sum adds everything\" --arg seed="), "{rust}");
    assert!(rust.contains("test sums :: an index is in bounds ... ok"), "{rust}");
    assert!(rust.contains("test sums :: pairs add both ways ... ok"), "{rust}");
    let failure = |s: &str| s.lines().skip_while(|l| !l.contains("FAILED")).take(5).collect::<Vec<_>>().join("\n");
    let (kotlin, _) = report("kotlin", &[]);
    assert_eq!(failure(&kotlin), failure(&rust), "the same counterexample on both backends");
    let (filtered, _) = report("rust", &["adds everything"]);
    assert_eq!(failure(&filtered), failure(&rust), "a filter moves no property's seed");
    stamp.verified();
}

/// [test-kind] A kind written in an annex and used there: its argument takes
/// the site's value, `--arg` overrides it, and a failure reports through the
/// kind's own message.
#[test]
fn a_user_written_test_kind_runs_and_takes_arguments() {
    let Some(stamp) = e2e_stamp("user_test_kind", &["rustc"]) else {
        return;
    };
    if !have("rustc") {
        eprintln!("skipping: rustc not found on PATH");
        return;
    }
    let dir = work_dir("user_test_kind");
    fs::write(dir.join("counter.sv"), r#"export fn bump(n: Int) -> Int {
    return n + 1
}
"#).unwrap();
    fs::write(dir.join("counter.test.sv"), r#"// Runs the body `times` times; the first failure ends the test.
comptime fn repeated(test: Test, times: Int = 2, runtime: Str = "threaded") [use] -> Verdict {
    let i = 0
    while i < times {
        let failure = std/test/trapped_by(() -> {
            let outcome = try {
                [test.body]()
            }
            return when outcome {
                is Ok {
                    None
                }
                is Err why {
                    basic/copy(why.message)
                }
            }
        })
        if failure is Str failure_str {
            return Failed { message: "${test.name}, run ${i + 1}: ${failure_str}", detail: List<Str>() }
        }
        i = i + 1
    }
    return Passed {}
}

test repeated(times=3) "bump adds one" {
    expect_eq(bump(1), 3)
}

test repeated "bump is not identity" {
    expect(bump(1) != 1, "bump changes its argument")
}
"#).unwrap();
    let out = salvo_in(&dir, &["test", "--src", ".", "--backend", "rust"]);
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(!out.status.success(), "{stdout}");
    assert!(stdout.contains("bump adds one ... FAILED"), "{stdout}");
    assert!(stdout.contains("bump adds one, run 1: expected 3, got 2"), "{stdout}");
    assert!(stdout.contains("bump is not identity ... ok"), "{stdout}");
    stamp.verified();
}
