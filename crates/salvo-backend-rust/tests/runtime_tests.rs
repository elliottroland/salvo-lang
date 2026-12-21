//! [rs-runtime-source] The backend's *runtime modules* — `runtime/*.rs`,
//! included verbatim by the emitter and written into a program's output when
//! it touches the feature — compiled directly by `rustc`.
//!
//! Why this exists: those modules used to be Rust string literals inside
//! `emit.rs`, which meant they were only ever compiled as part of a whole
//! generated program. A syntax error in one showed up as a failure in some
//! unrelated end-to-end test, and reviewing a change to one meant reviewing
//! a diff of an escaped string. As real source files they are reviewable as
//! code and verified here on their own — which is the standing form of the
//! "hand-verify the generated shape before teaching it to the emitter"
//! rule from COMPLETED.md's gotchas.
//!
//! Each module must compile **warning-free** as a library crate: it is
//! spliced into user output, where a warning is noise the user cannot fix.
//! Skipped when `rustc` is not on PATH, like every other toolchain test.

use std::process::Command;

/// Every static runtime module, with the emitter accessor that ships it.
/// A new one belongs here the moment it exists — the list is what makes
/// this test complete rather than a sample.
const RUNTIME_MODULES: &[&str] = &[
    "strings.rs",
    "lent.rs",
    "seq.rs",
    "index.rs",
    "trace.rs",
    "scheduler.rs",
    "hoststreams.rs",
    "hosttime.rs",
    "wire.rs",
];

/// The bytes the emitter will splice, read from the same path `include_str!`
/// reads at compile time.
fn runtime_source(file: &str) -> String {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("runtime")
        .join(file);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("failed to read the runtime module {}: {e}", path.display()))
}

/// Compiles one runtime module as a library crate and asserts that `rustc`
/// accepted it *and* said nothing.
fn compile_runtime_module(file: &str) {
    let rustc = salvo_testkit::rustc();
    if !rustc.available {
        return;
    }
    // [runtime-sched] The scheduler shims onto the Salvo core
    // (`lib/std/runtime.sv`), and the wire and the stream table name the
    // scheduler, so those three compile only inside a generated program:
    // they are checked in the files example's output, with the current
    // sources put in place, and must add no warning of their own.
    if file == "scheduler.rs" || file == "wire.rs" || file == "hoststreams.rs" {
        compile_in_example(file, &rustc.version);
        return;
    }
    // [rs-lent] The lent form's macros name it as `$crate::lent`, so it
    // compiles in the module it is part of a program as.
    // `seq.rs` names an array, which `lent.rs` defines.
    let source = match file {
        "lent.rs" => format!("pub mod lent {{\n{}}}\n", runtime_source(file)),
        "seq.rs" => format!("{}\npub mod lent {{\n{}}}\n", runtime_source(file), runtime_source("lent.rs")),
        _ => runtime_source(file),
    };
    let parts: Vec<&[u8]> = vec![
        b"rust-runtime-module",
        rustc.version.as_bytes(),
        file.as_bytes(),
        source.as_bytes(),
    ];
    let Some(stamp) = salvo_testkit::cached(
        env!("CARGO_TARGET_TMPDIR"),
        &format!("rust-runtime {file}"),
        &parts,
    ) else {
        return;
    };
    let dir = salvo_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), &format!("rt-{file}"));
    let src = dir.join(file);
    std::fs::write(&src, &source).expect("failed to write the runtime module");
    let out = Command::new("rustc")
        .arg("--edition")
        .arg("2021")
        .arg("--crate-type")
        .arg("lib")
        .arg(&src)
        .arg("-o")
        .arg(dir.join("libruntime.rlib"))
        .output()
        .expect("failed to run rustc");
    assert!(
        out.status.success(),
        "rustc rejected runtime/{file}:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let noise = String::from_utf8_lossy(&out.stderr);
    assert!(
        noise.trim().is_empty(),
        "runtime/{file} compiles with warnings, which would land in user output:\n{noise}"
    );
    stamp.verified();
}

/// [runtime-sched] Compiles the files example's generated tree with the
/// current runtime sources in place, and asserts no warning names `file`.
fn compile_in_example(file: &str, version: &str) {
    let example = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/files/rust");
    let sources: Vec<String> = ["scheduler.rs", "wire.rs", "hoststreams.rs", "hosttime.rs"]
        .iter()
        .map(|f| runtime_source(f))
        .collect();
    let runtime = std::fs::read(example.join("std/runtime.rs")).unwrap_or_default();
    let mut parts: Vec<&[u8]> = vec![b"rust-runtime-in-example", version.as_bytes(), file.as_bytes(), &runtime];
    for s in &sources {
        parts.push(s.as_bytes());
    }
    let Some(stamp) = salvo_testkit::cached(env!("CARGO_TARGET_TMPDIR"), &format!("rust-runtime {file}"), &parts) else {
        return;
    };
    let dir = salvo_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), &format!("rt-{file}"));
    copy_tree(&example, &dir);
    for (f, s) in ["scheduler.rs", "wire.rs", "hoststreams.rs", "hosttime.rs"].iter().zip(&sources) {
        std::fs::write(dir.join(f), s).unwrap();
    }
    let out = Command::new("rustc")
        .arg("--edition")
        .arg("2021")
        .arg(dir.join("main.rs"))
        .arg("-o")
        .arg(dir.join("program"))
        .output()
        .expect("failed to run rustc");
    let noise = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "rustc rejected the files example with runtime/{file}:\n{noise}");
    assert!(
        !noise.contains(&format!("/{file}:")),
        "runtime/{file} compiles with warnings, which would land in user output:\n{noise}"
    );
    stamp.verified();
}

#[test]
fn every_runtime_module_compiles_warning_free() {
    for file in RUNTIME_MODULES {
        compile_runtime_module(file);
    }
}

/// The emitted content and the file on disk must be the same bytes: the
/// emitter uses `include_str!`, so a stale copy cannot drift silently, but a
/// *renamed* or accidentally rewritten module would slip past that. Reading
/// both here keeps the list above honest.
/// Compiles and runs a driver against one or more runtime modules, each mounted
/// under its own module name exactly as the emitter mounts it. The generic form
/// of `run_scheduler_program`, for a module whose behaviour is worth running
/// rather than only compiling.
fn run_runtime_program(tag: &str, modules: &[&str], driver: &str, expected_stdout: &str) {
    let rustc = salvo_testkit::rustc();
    if !rustc.available {
        return;
    }
    let mut source = String::from("#![allow(dead_code)]\n");
    for file in modules {
        let name = file.trim_end_matches(".rs");
        source.push_str(&format!("pub mod {name} {{\n{}\n}}\n", runtime_source(file)));
    }
    source.push_str(driver);
    let parts: Vec<&[u8]> = vec![
        b"rust-runtime-behaviour",
        rustc.version.as_bytes(),
        tag.as_bytes(),
        source.as_bytes(),
        expected_stdout.as_bytes(),
    ];
    let Some(stamp) = salvo_testkit::cached(
        env!("CARGO_TARGET_TMPDIR"),
        &format!("rust-runtime-run {tag}"),
        &parts,
    ) else {
        return;
    };
    let dir = salvo_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), &format!("rtrun-{tag}"));
    let src = dir.join("main.rs");
    std::fs::write(&src, &source).expect("failed to write the runtime program");
    let bin = dir.join("program");
    let compile = Command::new("rustc")
        .arg("--edition")
        .arg("2021")
        .arg(&src)
        .arg("-o")
        .arg(&bin)
        .output()
        .expect("failed to run rustc");
    assert!(
        compile.status.success(),
        "rustc rejected the runtime program {tag}:\n{}",
        String::from_utf8_lossy(&compile.stderr)
    );
    let run = Command::new(&bin).output().expect("failed to run the program");
    let stdout = String::from_utf8_lossy(&run.stdout);
    assert_eq!(
        stdout,
        expected_stdout,
        "unexpected stdout from the runtime program {tag}\nstderr:\n{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(run.status.success(), "the runtime program {tag} failed");
    stamp.verified();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn runtime_modules_are_not_empty_and_are_generated_headers() {
    for file in RUNTIME_MODULES {
        let source = runtime_source(file);
        assert!(
            source.starts_with("// Generated by the Salvo compiler:"),
            "runtime/{file} must open with the generated-by header, since it is \
             spliced into user output"
        );
        assert!(
            source.ends_with('\n'),
            "runtime/{file} must end with a newline"
        );
    }
}

/// [rs-place] `Placed<M>` collapses the places of a generic body's `T` at
/// each instantiation: an owned element's place is the path into its
/// container, a stored place's (a position, a borrow, a Copy scalar) is
/// the element itself, through a nested generic too; a body may write its
/// container while it holds one; and a caller generic over its own `T`
/// passes `Owned` unless its `T` takes the bound, when it passes its own
/// marker.
#[test]
fn placed_collapses_places_at_each_instantiation() {
    let driver = r#"
use seq::{Owned, Placed, Stored};

#[derive(Clone, Debug)]
struct Player { hp: i32 }

fn second<T: Placed<M>, M>(xs: &Vec<T>) -> Option<T::Place<usize>> {
    if xs.len() > 1 { Some(T::place_in(xs, 1usize)) } else { None }
}

fn first<T: Placed<M>, M>(xs: &Vec<T>) -> Option<T::Place<usize>> {
    if xs.is_empty() { None } else { Some(T::place_in(xs, 0usize)) }
}

fn dfirst<T: Placed<M>, M>(d: &std::collections::VecDeque<T>) -> Option<T::Place<usize>> {
    if d.is_empty() { None } else { Some(T::place_in(d, 0usize)) }
}

// Every place of `xs`, handed on to a generic over the places themselves.
fn all_places<T: Placed<M>, M>(xs: &Vec<T>) -> Vec<T::Place<usize>> {
    (0..xs.len()).map(|i| T::place_in(xs, i)).collect()
}

fn last_of_places<T: Placed<M>, M>(xs: &Vec<T>) -> T::Place<usize> {
    let ps: Vec<T::Place<usize>> = all_places::<T, M>(xs);
    first::<T::Place<usize>, Stored>(&vec![ps[ps.len() - 1]]).unwrap()
}

// A body writing its container while it holds a place.
fn bump_then_grow<T: Placed<M> + Clone, M>(xs: &mut Vec<T>, f: impl FnOnce(&mut T)) -> T::Place<usize> {
    let at = T::place_in(&*xs, 0usize);
    T::write(xs, at, f);
    let again = xs[0].clone();
    xs.push(again);
    at
}

// An unbounded caller passes `Owned` and reads through the path.
fn second_then<T: Clone>(xs: &Vec<T>, f: &mut dyn FnMut(&T) -> i32) -> i32 {
    let p: usize = second::<T, Owned>(xs).unwrap();
    f(&xs[p])
}

// A bounded caller answers the callee's place, so it passes its own marker.
fn second_on<T: Placed<M>, M>(xs: &Vec<T>) -> Option<T::Place<usize>> {
    second::<T, M>(xs)
}

// A bounded body using the callee's place as a path passes `Owned`, under
// its own `Placed<M>` bound, and answers its own place of the path.
fn second_kept<T: Placed<M>, M>(xs: &Vec<T>) -> Option<T::Place<usize>> {
    let p: usize = second::<T, Owned>(xs)?;
    Some(T::place_in(xs, p))
}

fn main() {
    let mut squad = vec![Player { hp: 1 }, Player { hp: 9 }, Player { hp: 2 }];
    // An owned element: a place in `squad`.
    let h: usize = second::<Player, Owned>(&squad).unwrap();
    squad[h].hp = 5;
    println!("owned {} {}", h, squad[1].hp);
    // A position: the stored one, a place in `squad`, not in `hurt`.
    let hurt: Vec<usize> = vec![0, 2];
    let p: usize = second::<usize, Stored>(&hurt).unwrap();
    squad[p].hp = 7;
    println!("position {} {}", p, squad[2].hp);
    // A borrow: the borrow itself.
    let names = vec!["a".to_string(), "bb".to_string()];
    let ws: Vec<&String> = names.iter().collect();
    let w: &String = first::<&String, Stored>(&ws).unwrap();
    println!("borrow {}", w);
    // A Copy scalar: the value.
    let ns = vec![4, 5, 6];
    let n: i32 = second::<i32, Stored>(&ns).unwrap();
    println!("scalar {}", n);
    // A deque of owned elements and one of positions.
    let mut d: std::collections::VecDeque<Player> = std::collections::VecDeque::new();
    d.push_back(Player { hp: 4 });
    let dh: usize = dfirst::<Player, Owned>(&d).unwrap();
    d[dh].hp = 40;
    println!("deque owned {} {}", dh, d[0].hp);
    let mut hd: std::collections::VecDeque<usize> = std::collections::VecDeque::new();
    hd.push_back(2);
    let dp: usize = dfirst::<usize, Stored>(&hd).unwrap();
    squad[dp].hp = 70;
    println!("deque position {} {}", dp, squad[2].hp);
    // The collapse through a nested generic over the places.
    let ps: Vec<usize> = all_places::<usize, Stored>(&hurt);
    println!("nested {:?} {}", ps, last_of_places::<usize, Stored>(&hurt));
    println!("nested owned {}", last_of_places::<Player, Owned>(&squad));
    // A writing body holding a place.
    let mut ints = vec![3];
    let at: i32 = bump_then_grow::<i32, Stored>(&mut ints, |x| *x += 1);
    let at2: usize = bump_then_grow::<Player, Owned>(&mut squad, |x| x.hp += 1);
    println!("write {} {:?} {} {}", at, ints, at2, squad.len());
    println!("callers {} {:?} {:?}", second_then(&squad, &mut |x: &Player| x.hp), second_on::<usize, Stored>(&hurt), second_on::<Player, Owned>(&squad));
    println!("kept {:?} {:?}", second_kept::<usize, Stored>(&hurt), second_kept::<Player, Owned>(&squad));
    // [rs-array] A position in an array: read, written, and split from another.
    let mut arr = lent::SalvoArray(vec![Player { hp: 1 }, Player { hp: 2 }]);
    let (i, j): (usize, usize) = (0, 1);
    <usize as seq::ProjMut<lent::SalvoArray<Player>, Player>>::elem_mut(&mut { i }, &mut arr).hp += 10;
    let (a, b) = <usize as seq::Path<lent::SalvoArray<Player>, Player>>::resolve_split(&i, &j, &mut arr).unwrap();
    std::mem::swap(&mut a.hp, &mut b.hp);
    let same = <usize as seq::Path<lent::SalvoArray<Player>, Player>>::resolve_split(&i, &i, &mut arr).is_none();
    let written = <usize as seq::Path<lent::SalvoArray<Player>, Player>>::resolve(&j, &mut arr).hp;
    println!("array {} {} {} {}", <usize as seq::Proj<lent::SalvoArray<Player>, Player>>::elem(&i, &arr).hp, <usize as seq::Path<lent::SalvoArray<Player>, Player>>::resolve_ref(&j, &arr).hp, written, same);
    let _ = (Player { hp: 0 }).clone();
}
"#;
    run_runtime_program(
        "placed",
        &["seq.rs", "lent.rs"],
        driver,
        "owned 1 5\nposition 2 7\nborrow a\nscalar 5\ndeque owned 0 40\ndeque position 2 70\nnested [0, 2] 2\nnested owned 2\nwrite 3 [3, 3] 0 4\ncallers 5 Some(2) Some(1)\nkept Some(2) Some(1)\narray 2 11 11 true\n",
    );
}

// ===== The scheduler's *behaviour* — asynchronous effect handlers' runtime
// ([actor-kind] … [actor-watch]) =====
//
// The module above is only compiled; a scheduler also has to *behave*, and
// the semantics are decided ones: run-to-completion activations, per-actor
// bounded queues that block the sender, replies with reserved capacity, the
// gate (while gated, only the awaited reply is delivered), death by faulted
// activation with `watch` notification, sends to the dead as silent no-ops,
// and the idle-with-parked-gates report instead of a hang. Each case below
// compiles the real runtime module together with a small driver `main` and
// asserts the program's output.
//
// **The same scenarios, with the same expected output, exist in the Kotlin
// backend's `runtime_tests.rs`** — that equality is the parity assertion:
// the two schedulers must be one design, not two implementations.

/// Runs a child process with a wall-clock limit, so a scheduler bug shows
/// up as a failing test rather than a hung suite (AGENTS.md: watch the
/// clock).
fn wait_with_timeout(mut child: std::process::Child, secs: u64) -> std::process::Output {
    let start = std::time::Instant::now();
    loop {
        if let Some(_status) = child.try_wait().expect("failed to poll the child") {
            return child
                .wait_with_output()
                .expect("failed to collect the child's output");
        }
        if start.elapsed() > std::time::Duration::from_secs(secs) {
            let _ = child.kill();
            let out = child
                .wait_with_output()
                .expect("failed to collect the child's output");
            panic!(
                "the scheduler program did not finish within {secs}s (deadlock or lost wakeup)\
                 \nstdout so far:\n{}\nstderr so far:\n{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            );
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

/// Copies a directory tree, files and subdirectories.
fn copy_tree(from: &std::path::Path, to: &std::path::Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let dest = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_tree(&e.path(), &dest);
        } else {
            std::fs::copy(e.path(), dest).unwrap();
        }
    }
}

/// Compiles the generated runtime plus a driver `main` and runs it, asserting the
/// exact stdout, whether the run succeeded, and a stderr marker.
fn run_scheduler_program(
    tag: &str,
    driver: &str,
    expected_stdout: &str,
    expect_success: bool,
    stderr_contains: &str,
) {
    let rustc = salvo_testkit::rustc();
    if !rustc.available {
        return;
    }
    // [runtime-sched] The scheduler is Salvo (`lib/std/runtime.sv`), so a driver
    // runs against a whole generated runtime: the actors example's checked-in
    // output, which a test keeps current, with its `main.rs` cut down to the
    // module header and the driver put in place of the program.
    let example = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/actors/rust");
    let main = std::fs::read_to_string(example.join("main.rs")).expect("the actors example's main.rs");
    let header: String = main
        .lines()
        .take_while(|l| l.starts_with("#") || l.starts_with("pub mod ") || l.starts_with("mod "))
        .map(|l| format!("{l}\n"))
        .collect();
    let source = format!("{header}use scheduler::*;\n{driver}");
    let sched_src = runtime_source("scheduler.rs");
    let runtime_rs = std::fs::read(example.join("std/runtime.rs")).unwrap_or_default();
    let parts: Vec<&[u8]> = vec![
        b"rust-scheduler-behaviour",
        rustc.version.as_bytes(),
        tag.as_bytes(),
        source.as_bytes(),
        main.as_bytes(),
        sched_src.as_bytes(),
        runtime_rs.as_slice(),
        expected_stdout.as_bytes(),
        stderr_contains.as_bytes(),
    ];
    let Some(stamp) = salvo_testkit::cached(
        env!("CARGO_TARGET_TMPDIR"),
        &format!("rust-scheduler {tag}"),
        &parts,
    ) else {
        return;
    };
    let dir = salvo_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), &format!("sched-{tag}"));
    copy_tree(&example, &dir);
    for file in ["scheduler.rs", "wire.rs", "hoststreams.rs", "hosttime.rs"] {
        std::fs::write(dir.join(file), runtime_source(file)).unwrap();
    }
    let src = dir.join("main.rs");
    std::fs::write(&src, &source).expect("failed to write the scheduler program");
    let bin = dir.join("program");
    let compile = Command::new("rustc")
        .arg("--edition")
        .arg("2021")
        .arg(&src)
        .arg("-o")
        .arg(&bin)
        .output()
        .expect("failed to run rustc");
    assert!(
        compile.status.success(),
        "rustc rejected the scheduler program {tag}:\n{}",
        String::from_utf8_lossy(&compile.stderr)
    );
    let child = Command::new(&bin)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("failed to start the scheduler program");
    let run = wait_with_timeout(child, 30);
    let stdout = String::from_utf8_lossy(&run.stdout);
    let stderr = String::from_utf8_lossy(&run.stderr);
    assert_eq!(
        stdout, expected_stdout,
        "unexpected stdout from the scheduler program {tag}\nstderr:\n{stderr}"
    );
    assert_eq!(
        run.status.success(),
        expect_success,
        "unexpected exit status from the scheduler program {tag}\nstderr:\n{stderr}"
    );
    if !stderr_contains.is_empty() {
        assert!(
            stderr.contains(stderr_contains),
            "the scheduler program {tag} did not report {stderr_contains:?}:\nstderr:\n{stderr}"
        );
    }
    stamp.verified();
    let _ = std::fs::remove_dir_all(&dir);
}

/// Sends, a bounded queue the sender has to wait on, a reply token, and the
/// `waitfor` bridge: six messages through a queue bounded at four, then a
/// request whose reply crosses back into `main`.
#[test]
fn scheduler_delivers_sends_and_replies_through_a_bounded_queue() {
    run_scheduler_program(
        "queue-and-reply",
        r#"
struct Adder {
    sum: i64,
}

impl SalvoActor for Adder {
    fn handle(&mut self, _ctx: &SalvoCtx, msg: SalvoMsg) {
        match msg.downcast::<i64>() {
            Ok(n) => self.sum += *n,
            Err(other) => {
                if let Ok(reply) = other.downcast::<SalvoReply>() {
                    reply.send(Box::new(self.sum));
                }
            }
        }
    }
    fn resume(&mut self, _ctx: &SalvoCtx, _slot: u64, _value: SalvoMsg) {}
}

fn main() {
    let pool = salvo_pool(2);
    let adder = salvo_spawn(pool, 4, Box::new(Adder { sum: 0 }), None);
    // Six user messages through a queue bounded at four: the sender blocks
    // twice and nothing is lost.
    for n in 1..=6i64 {
        salvo_send(adder, Box::new(n));
    }
    let (token, wid) = salvo_waiter();
    salvo_send(adder, Box::new(token));
    let total = salvo_wait(wid);
    println!("sum: {}", total.downcast_ref::<i64>().unwrap());
}
"#,
        "sum: 21\n",
        true,
        "",
    );
}

/// The gate: while a gated continuation is outstanding, the process serves
/// *only* the awaited reply — a user message that arrived first waits.
#[test]
fn scheduler_gate_defers_user_messages_until_the_awaited_reply() {
    run_scheduler_program(
        "gate",
        r#"
/// The gated caller: on "go" it parks on a gated reply from the echo
/// process; "late" must not be served until the reply has landed.
struct Caller {
    echo: usize,
    log: Vec<String>,
}

impl SalvoActor for Caller {
    fn handle(&mut self, ctx: &SalvoCtx, msg: SalvoMsg) {
        let text = msg.downcast::<String>();
        match text {
            Ok(word) => {
                if *word == "go" {
                    let (token, _slot) = salvo_mint_gated(ctx.addr);
                    salvo_send(self.echo, Box::new(token));
                } else {
                    self.log.push(format!("user {word}"));
                }
            }
            Err(other) => {
                if let Ok(reply) = other.downcast::<SalvoReply>() {
                    // The finishing request: report the order things ran in.
                    reply.send(Box::new(self.log.join(", ")));
                }
            }
        }
    }
    fn resume(&mut self, _ctx: &SalvoCtx, _slot: u64, value: SalvoMsg) {
        let word = value.downcast::<String>().unwrap();
        self.log.push(format!("reply {word}"));
    }
}

/// Answers any reply token it is sent, after a beat so the "late" user
/// message is certainly queued first.
struct Echo;

impl SalvoActor for Echo {
    fn handle(&mut self, _ctx: &SalvoCtx, msg: SalvoMsg) {
        if let Ok(reply) = msg.downcast::<SalvoReply>() {
            std::thread::sleep(std::time::Duration::from_millis(120));
            reply.send(Box::new("R".to_string()));
        }
    }
    fn resume(&mut self, _ctx: &SalvoCtx, _slot: u64, _value: SalvoMsg) {}
}

fn main() {
    let pool = salvo_pool(3);
    let echo = salvo_spawn(pool, 4, Box::new(Echo), None);
    let caller = salvo_spawn(
        pool,
        4,
        Box::new(Caller {
            echo,
            log: Vec::new(),
        }),
        None,
    );
    salvo_send(caller, Box::new("go".to_string()));
    salvo_send(caller, Box::new("late".to_string()));
    let (token, wid) = salvo_waiter();
    salvo_send(caller, Box::new(token));
    let order = salvo_wait(wid);
    // The reply is served before the user message that was enqueued first.
    println!("order: {}", order.downcast_ref::<String>().unwrap());
}
"#,
        "order: reply R, user late\n",
        true,
        "",
    );
}

/// Death: a faulted activation kills the actor, `watch` reports the
/// reason as an ordinary one-shot reply, and later sends to the corpse are
/// silent no-ops rather than errors. The `Exit` value is built by the *watch
/// site*, since the language's struct is not the runtime's to construct
/// [actor-watch].
#[test]
fn scheduler_reports_a_faulted_activation_to_watchers() {
    run_scheduler_program(
        "fault-and-watch",
        r#"
struct Fragile;

impl SalvoActor for Fragile {
    fn handle(&mut self, _ctx: &SalvoCtx, msg: SalvoMsg) {
        let word = msg.downcast::<String>().unwrap();
        if *word == "boom" {
            panic!("boom");
        }
    }
    fn resume(&mut self, _ctx: &SalvoCtx, _slot: u64, _value: SalvoMsg) {}
}

fn main() {
    let pool = salvo_pool(2);
    let fragile = salvo_spawn(pool, 4, Box::new(Fragile), None);
    let (token, wid) = salvo_waiter();
    crate::std_runtime::watch(fragile as i32, token.take_local().unwrap());
    salvo_send(fragile, Box::new("boom".to_string()));
    let exit = salvo_wait(wid);
    println!("exit: exit({})", exit.downcast_ref::<crate::std_core_actor::Exit>().unwrap().reason);
    // A send to the dead is a no-op: this neither blocks nor fails.
    salvo_send(fragile, Box::new("ignored".to_string()));
    // And a watch registered after the death answers immediately, with the
    // reason the death recorded.
    let (late_token, late_wid) = salvo_waiter();
    crate::std_runtime::watch(fragile as i32, late_token.take_local().unwrap());
    let late = salvo_wait(late_wid);
    println!("late watch: exit({})", late.downcast_ref::<crate::std_core_actor::Exit>().unwrap().reason);
}
"#,
        "exit: exit(boom)\nlate watch: exit(boom)\n",
        true,
        "",
    );
}

/// [actor-main-pool] [waitfor-pump] `main` is the single worker of its own pool,
/// and a wait *serves* that pool: an actor spawned on the main pool runs on
/// `main`'s own thread, while `main` waits — including while it waits for an
/// answer from somewhere else entirely. `salvo_thread()`, the dedicated
/// placement, is the somewhere else.
#[test]
fn scheduler_runs_main_pool_actors_while_main_waits() {
    run_scheduler_program(
        "main-pool",
        r#"
struct Adder {
    sum: i64,
}

impl SalvoActor for Adder {
    fn handle(&mut self, _ctx: &SalvoCtx, msg: SalvoMsg) {
        match msg.downcast::<i64>() {
            Ok(n) => self.sum += *n,
            Err(other) => {
                if let Ok(reply) = other.downcast::<SalvoReply>() {
                    reply.send(Box::new(self.sum));
                }
            }
        }
    }
    fn resume(&mut self, _ctx: &SalvoCtx, _slot: u64, _value: SalvoMsg) {}
}

/// Answers any reply token it is sent. Placed on a dedicated thread, so it
/// runs without `main` doing anything.
struct Echo;

impl SalvoActor for Echo {
    fn handle(&mut self, _ctx: &SalvoCtx, msg: SalvoMsg) {
        if let Ok(reply) = msg.downcast::<SalvoReply>() {
            reply.send(Box::new("R".to_string()));
        }
    }
    fn resume(&mut self, _ctx: &SalvoCtx, _slot: u64, _value: SalvoMsg) {}
}

fn main() {
    let dedicated = salvo_thread();
    let echo = salvo_spawn(dedicated, 2, Box::new(Echo), None);
    // No thread serves the main pool: `main` is its single worker, so
    // nothing queued here can have run before the first wait.
    let adder = salvo_spawn(SALVO_MAIN_POOL, 4, Box::new(Adder { sum: 0 }), None);
    for n in 1..=3i64 {
        salvo_send(adder, Box::new(n));
    }
    println!("queued on pool {}", salvo_current_pool());
    // A wait for an answer from the *dedicated* actor still serves the main
    // pool while it waits — which is where the three sends above run.
    let (echo_token, echo_wid) = salvo_waiter();
    salvo_send(echo, Box::new(echo_token));
    println!("echo: {}", salvo_wait(echo_wid).downcast_ref::<String>().unwrap());
    let (token, wid) = salvo_waiter();
    salvo_send(adder, Box::new(token));
    let total = salvo_wait(wid);
    println!("sum: {}", total.downcast_ref::<i64>().unwrap());
}
"#,
        "queued on pool 0\necho: R\nsum: 6\n",
        true,
        "",
    );
}

/// [actor-main-pool] The full-main-pool-mailbox report: `main` fills a main-pool
/// actor's queue past its bound, and the only thread that could drain it is
/// the one blocked on it. A named error, not a hang.
#[test]
fn scheduler_reports_a_full_main_pool_mailbox() {
    run_scheduler_program(
        "main-pool-wedge",
        r#"
struct Sink;

impl SalvoActor for Sink {
    fn handle(&mut self, _ctx: &SalvoCtx, _msg: SalvoMsg) {}
    fn resume(&mut self, _ctx: &SalvoCtx, _slot: u64, _value: SalvoMsg) {}
}

fn main() {
    let sink = salvo_spawn(SALVO_MAIN_POOL, 2, Box::new(Sink), None);
    println!("filling");
    for n in 1..=3i64 {
        salvo_send(sink, Box::new(n));
    }
    println!("unreachable");
}
"#,
        "filling\n",
        false,
        "salvo: deadlock: the main pool's actor 0 has a full mailbox",
    );
}

/// [task-mint] [task-pool-inherit] A **task**: a reply token whose fulfilment
/// schedules a detached closure on a pool instead of delivering to an actor's
/// mailbox. Two of them here — one on an ordinary pool, one on the main pool,
/// where it runs on `main`'s own thread while `main` waits [waitfor-pump].
#[test]
fn scheduler_schedules_a_task_when_its_token_is_answered() {
    run_scheduler_program(
        "task",
        r#"
/// Answers any reply token it is sent with 21.
struct Echo;

impl SalvoActor for Echo {
    fn handle(&mut self, _ctx: &SalvoCtx, msg: SalvoMsg) {
        if let Ok(reply) = msg.downcast::<SalvoReply>() {
            reply.send(Box::new(21i64));
        }
    }
    fn resume(&mut self, _ctx: &SalvoCtx, _slot: u64, _value: SalvoMsg) {}
}

fn main() {
    let pool = salvo_pool(2);
    let echo = salvo_spawn(pool, 4, Box::new(Echo), None);

    // The task doubles the answer and hands it to `main`. It has no mailbox,
    // no identity and no capacity reserved: the closure *is* the continuation.
    let (waiter, wid) = salvo_waiter();
    let task = salvo_mint_task(
        pool,
        Box::new(move |value| {
            let n = *value.downcast::<i64>().expect("the answer");
            waiter.send(Box::new(n * 2));
        }),
        |_| None,
    );
    salvo_send(echo, Box::new(task));
    println!("doubled: {}", salvo_wait(wid).downcast_ref::<i64>().unwrap());

    // The same on the main pool: nothing serves it but `main`'s own wait.
    let (main_waiter, main_wid) = salvo_waiter();
    let on_main = salvo_mint_task(
        SALVO_MAIN_POOL,
        Box::new(move |value| {
            let n = *value.downcast::<i64>().expect("the answer");
            main_waiter.send(Box::new(format!("ran on pool {}, n={n}", salvo_current_pool())));
        }),
        |_| None,
    );
    let echoed = salvo_spawn(pool, 4, Box::new(Echo), None);
    salvo_send(echoed, Box::new(on_main));
    println!("{}", salvo_wait(main_wid).downcast_ref::<String>().unwrap());
}
"#,
        "doubled: 42
ran on pool 0, n=21
",
        true,
        "",
    );
}

/// [actor-pool-fault-sink] A task that faults has no addr to `watch`, so the fault
/// goes to the **pool's sink**: an ordinary actor, sent an ordinary message
/// the *pool creation site* built (the runtime cannot construct a Salvo
/// value). Without a sink it is the named report on stderr instead.
#[test]
fn scheduler_reports_a_faulted_task_to_the_pools_sink() {
    run_scheduler_program(
        "task-fault-sink",
        r#"
/// Holds `main`'s token, then forwards the first fault it is told about.
struct Sink {
    done: Option<SalvoReply>,
}

impl SalvoActor for Sink {
    fn handle(&mut self, _ctx: &SalvoCtx, msg: SalvoMsg) {
        match msg.downcast::<SalvoReply>() {
            Ok(reply) => self.done = Some(*reply),
            Err(other) => {
                if let Ok(text) = other.downcast::<String>() {
                    if let Some(done) = self.done.take() {
                        done.send(Box::new(format!("sink got {text}")));
                    }
                }
            }
        }
    }
    fn resume(&mut self, _ctx: &SalvoCtx, _slot: u64, _value: SalvoMsg) {}
}

fn main() {
    let sink_pool = salvo_pool(1);
    let sink = salvo_spawn(sink_pool, 4, Box::new(Sink { done: None }), None);
    let (token, wid) = salvo_waiter();
    salvo_send(sink, Box::new(token));

    // The faulting task runs on a pool whose faults go to the sink.
    let work = salvo_pool_with_sink(1, Some((sink, |reason| Box::new(format!("fault({reason})")))));
    let task = salvo_mint_task(work, Box::new(|_value| panic!("boom")), |_| None);
    task.send(Box::new(0i64));
    println!("{}", salvo_wait(wid).downcast_ref::<String>().unwrap());

    // A pool with no sink names the fault on stderr instead, and the program
    // carries on: a task's death is not the program's.
    let quiet = salvo_pool(1);
    let unheard = salvo_mint_task(quiet, Box::new(|_value| panic!("unheard")), |_| None);
    unheard.send(Box::new(0i64));
    let (last, last_wid) = salvo_waiter();
    let done = salvo_mint_task(quiet, Box::new(move |_value| last.send(Box::new(1i64))), |_| None);
    done.send(Box::new(0i64));
    let _ = salvo_wait(last_wid);
    println!("done");
}
"#,
        "sink got fault(boom)
done
",
        true,
        "salvo: an uncaught fault on pool",
    );
}

/// The idle-with-parked-gates report: `main` waits for a reply nothing can
/// ever send, and the scheduler says so and exits non-zero instead of
/// hanging [actor-watch].
#[test]
fn scheduler_reports_idle_while_main_waits() {
    run_scheduler_program(
        "idle-report",
        r#"
struct Idle;

impl SalvoActor for Idle {
    fn handle(&mut self, _ctx: &SalvoCtx, _msg: SalvoMsg) {}
    fn resume(&mut self, _ctx: &SalvoCtx, _slot: u64, _value: SalvoMsg) {}
}

fn main() {
    let pool = salvo_pool(1);
    let _idle = salvo_spawn(pool, 2, Box::new(Idle), None);
    println!("waiting");
    // Nobody holds this token, so nothing can ever fulfil it.
    let (_token, wid) = salvo_waiter();
    let _never = salvo_wait(wid);
    println!("unreachable");
}
"#,
        "waiting\n",
        false,
        "salvo: deadlock: nothing can run while main waits",
    );
}

/// [waitfor-pump] The same report when the waiting frame is an **occupied
/// actor** — the shape hidden waits make common, and a silent hang until
/// 2026-09-18. An activation parked in a nested wait holds its actor's
/// `running` flag, so its own mailbox is served by nobody; it is therefore not
/// progress, and the scheduler must count it out of the running frames rather
/// than let it mask the deadlock.
///
/// Either thread may notice first — the actor's own wait, or `main`'s — so the
/// assertion is on the part of the report both produce: the actor named as
/// parked in a wait.
#[test]
fn scheduler_reports_a_deadlock_when_the_waiter_is_an_occupied_actor() {
    run_scheduler_program(
        "occupied-waiter",
        r#"
struct Parking;

impl SalvoActor for Parking {
    fn handle(&mut self, _ctx: &SalvoCtx, _msg: SalvoMsg) {
        // The token is dropped on the spot, so nothing can ever fulfil it —
        // and this activation keeps running, stalling its own mailbox, for as
        // long as it waits.
        let (_token, wid) = salvo_waiter();
        let _never = salvo_wait(wid);
    }
    fn resume(&mut self, _ctx: &SalvoCtx, _slot: u64, _value: SalvoMsg) {}
}

fn main() {
    let pool = salvo_pool(1);
    let parking = salvo_spawn(pool, 2, Box::new(Parking), None);
    println!("waiting");
    salvo_send(parking, Box::new(0i64));
    let (_token, wid) = salvo_waiter();
    let _never = salvo_wait(wid);
    println!("unreachable");
}
"#,
        "waiting\n",
        false,
        "(parked in a wait: actor 0)",
    );
}

/// [waitfor-pump] The other side of that accounting, which is what keeps the
/// report honest: a frame parked in a wait is **not** a deadlock while `main`
/// is still running. `main`'s thread is the one thread that runs program code
/// without being a frame the scheduler counts, so its liveness is invisible —
/// and a report that ignored it would kill this program, where the actor's
/// token is fulfilled by `main` after a stretch of ordinary work.
#[test]
fn a_parked_actor_is_not_a_deadlock_while_main_runs() {
    run_scheduler_program(
        "parked-not-stuck",
        r#"
/// Where the actor leaves its token for `main`: the runtime has no channel,
/// and the point of the case is that `main` fulfils it from outside any wait.
/// Spelled out, because the scheduler module this driver is compiled beside
/// has already imported `Mutex` into the same module.
static STASH: std::sync::Mutex<Vec<SalvoReply>> = std::sync::Mutex::new(Vec::new());

struct Parking;

impl SalvoActor for Parking {
    fn handle(&mut self, _ctx: &SalvoCtx, msg: SalvoMsg) {
        let back = *msg.downcast::<SalvoReply>().unwrap();
        let (token, wid) = salvo_waiter();
        println!("parked");
        STASH.lock().unwrap().push(token);
        let _answer = salvo_wait(wid);
        println!("resumed");
        back.send(Box::new(1i64));
    }
    fn resume(&mut self, _ctx: &SalvoCtx, _slot: u64, _value: SalvoMsg) {}
}

fn main() {
    let pool = salvo_pool(1);
    let parking = salvo_spawn(pool, 2, Box::new(Parking), None);
    let (back, back_wid) = salvo_waiter();
    salvo_send(parking, Box::new(back));
    // Ordinary program code, outside any wait, while the actor is parked: the
    // scheduler sees one active frame and one parked frame, and only `main`'s
    // own liveness says the program is not stuck.
    let token = loop {
        if let Some(token) = STASH.lock().unwrap().pop() {
            break token;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    };
    std::thread::sleep(std::time::Duration::from_millis(100));
    token.send(Box::new(0i64));
    let _answer = salvo_wait(back_wid);
    println!("done");
}
"#,
        "parked\nresumed\ndone\n",
        true,
        "",
    );
}

/// [actor-on-idle] The quiescence hook: a registered token is answered the
/// moment nothing anywhere can run, and the payload says whether the program
/// is *done* or merely *stuck*. Registered twice, so both answers are in one
/// run: first with the pool settled and nothing outstanding, then with an
/// actor gated on a reply another actor has parked and will never send.
///
/// The counts are what make the hook a test instrument rather than a bell:
/// "the work I sent has finished" is otherwise a guess about how many
/// messages the code under test sends.
#[test]
fn scheduler_answers_a_quiescence_hook_with_the_parked_counts() {
    run_scheduler_program(
        "idle-hook",
        r#"
/// Parks every token it is given and answers none: the obligation stays
/// outstanding, which is what the second report has to see.
struct Holder {
    held: Vec<SalvoReply>,
}

impl SalvoActor for Holder {
    fn handle(&mut self, _ctx: &SalvoCtx, msg: SalvoMsg) {
        self.held.push(*msg.downcast::<SalvoReply>().unwrap());
    }
    fn resume(&mut self, _ctx: &SalvoCtx, _slot: u64, _value: SalvoMsg) {}
}

/// Gates itself on an answer from the holder, so its mailbox is stalled for
/// good.
struct Asker {
    holder: usize,
}

impl SalvoActor for Asker {
    fn handle(&mut self, ctx: &SalvoCtx, _msg: SalvoMsg) {
        let (token, _slot) = salvo_mint_gated(ctx.addr);
        salvo_send(self.holder, Box::new(token));
    }
    fn resume(&mut self, _ctx: &SalvoCtx, _slot: u64, _value: SalvoMsg) {}
}

/// The core answers an idle hook with `std.core.actor`'s `Idle`.
fn idle_text(v: &SalvoMsg) -> String {
    let i = v.downcast_ref::<crate::std_core_actor::Idle>().unwrap();
    format!("gates {}, tokens {}", i.parked_gates, i.parked_tokens)
}

fn main() {
    let pool = salvo_pool(1);
    let holder = salvo_spawn(pool, 4, Box::new(Holder { held: Vec::new() }), None);
    let asker = salvo_spawn(pool, 4, Box::new(Asker { holder }), None);
    // Nothing has been sent, so the answer is "done".
    let (first, w1) = salvo_waiter();
    crate::std_runtime::on_idle(pool as i32, first.take_local().unwrap());
    println!("settled: {}", idle_text(&salvo_wait(w1)));
    // The hook cannot fire before the message it was registered after has
    // run: a queued entry is deliverable, so the scheduler is not idle.
    salvo_send(asker, Box::new("go".to_string()));
    let (second, w2) = salvo_waiter();
    crate::std_runtime::on_idle(pool as i32, second.take_local().unwrap());
    println!("stuck: {}", idle_text(&salvo_wait(w2)));
}
"#,
        "settled: gates 0, tokens 0\nstuck: gates 1, tokens 1\n",
        true,
        "",
    );
}

/// [actor-on-idle] The same hook registered *by an actor*, on a continuation
/// of its own: quiescence is observed by whichever thread runs dry, so nobody
/// has to be waiting for the answer to arrive. The pool it asks about is
/// `main`'s, whose one outstanding token is the one the actor is holding — so
/// the count is 1 while the actor's own pool is clean.
#[test]
fn a_quiescence_hook_registered_by_an_actor_is_fired_by_a_worker() {
    run_scheduler_program(
        "idle-hook-actor",
        r#"
struct Watcher {
    out: Option<SalvoReply>,
}

impl SalvoActor for Watcher {
    fn handle(&mut self, ctx: &SalvoCtx, msg: SalvoMsg) {
        // `main`'s token is kept, so the main pool is owed one answer, and
        // the registration is a continuation on this actor.
        self.out = Some(*msg.downcast::<SalvoReply>().unwrap());
        let (token, _slot) = salvo_mint(ctx.addr);
        crate::std_runtime::on_idle(SALVO_MAIN_POOL as i32, token.take_local().unwrap());
    }
    fn resume(&mut self, _ctx: &SalvoCtx, _slot: u64, value: SalvoMsg) {
        self.out.take().unwrap().send(value);
    }
}

/// The core answers an idle hook with `std.core.actor`'s `Idle`.
fn idle_text(v: &SalvoMsg) -> String {
    let i = v.downcast_ref::<crate::std_core_actor::Idle>().unwrap();
    format!("gates {}, tokens {}", i.parked_gates, i.parked_tokens)
}

fn main() {
    let pool = salvo_pool(1);
    let watcher = salvo_spawn(pool, 4, Box::new(Watcher { out: None }), None);
    let (token, wid) = salvo_waiter();
    salvo_send(watcher, Box::new(token));
    println!(
        "from the actor: {}",
        idle_text(&salvo_wait(wid))
    );
}
"#,
        "from the actor: gates 0, tokens 1\n",
        true,
        "",
    );
}

/// [net-addr-capability] Every forged identity of this node imports as the same
/// dead entry, so forging addrs cannot grow the actor table; a genuine one
/// still imports as the actor itself.
#[test]
fn forged_identities_share_one_dead_entry() {
    run_scheduler_program(
        "forged-identities-share-one-dead-entry",
        r#"
struct Quiet;
impl SalvoActor for Quiet {
    fn handle(&mut self, _ctx: &SalvoCtx, _msg: SalvoMsg) {}
    fn resume(&mut self, _ctx: &SalvoCtx, _slot: u64, _value: SalvoMsg) {}
}

fn main() {
    let real = salvo_spawn(SALVO_MAIN_POOL, 4, Box::new(Quiet), None);
    let me = salvo_addr_identity(real);
    let forged: Vec<usize> = (1u64..=100)
        .map(|n| salvo_import_addr(RemoteRef { node: me.node, actor: me.actor, bits: me.bits ^ n }))
        .collect();
    let stray = salvo_import_addr(RemoteRef { node: me.node, actor: 9999, bits: 7 });
    let one = forged.iter().all(|&i| i == forged[0]) && stray == forged[0];
    println!("one dead entry: {one}");
    println!("genuine is itself: {}", salvo_import_addr(me) == real);
    // A send to the dead entry is the silent no-op.
    salvo_send(forged[0], Box::new("hello"));
    let again = salvo_import_addr(RemoteRef { node: me.node, actor: 1234, bits: 1 });
    println!("table grew by: {}", again - real);
}
"#,
        "one dead entry: true\ngenuine is itself: true\ntable grew by: 1\n",
        true,
        "",
    );
}
