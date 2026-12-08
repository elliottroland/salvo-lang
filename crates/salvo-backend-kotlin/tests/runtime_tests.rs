//! [kt-runtime-source] The backend's *runtime modules* — `runtime/*.kt`,
//! included verbatim by the emitter and written into a program's output when
//! it touches the feature — compiled directly by `kotlinc`.
//!
//! Same reasoning as the Rust backend's `runtime_tests.rs`: these were Rust
//! string literals inside `emit.rs`, so they were only ever compiled as part
//! of a whole generated program and only ever reviewed as escaped text. As
//! real source files they are verified on their own here.
//!
//! Skipped when `kotlinc` is not on PATH.

use std::process::Command;

/// Every static runtime module. A new one belongs here as soon as it exists.
/// (`bytes.kt` was added by the filesystem work without joining this list,
/// and `hostargs.kt` by the command-line work; both are here now, which is
/// what makes this test complete rather than a sample.)
const RUNTIME_MODULES: &[&str] =
    &["throwsignal.kt", "compare.kt", "bytes.kt", "scheduler.kt", "hoststreams.kt", "hosttime.kt", "wire.kt", "hostargs.kt", "index.kt", "option.kt"];

/// The bytes the emitter will splice, read from the same path `include_str!`
/// reads at compile time.
fn runtime_source(file: &str) -> String {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("runtime")
        .join(file);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("failed to read the runtime module {}: {e}", path.display()))
}

/// [runtime-sched] The scheduler shims onto the Salvo core
/// (`lib/std/runtime.sv`), so it compiles only beside a generated runtime: the
/// files example's checked-in output, without its `main.kt`, with the
/// current runtime sources put in place. Answers every source file written.
fn example_sources(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let example = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/files/kotlin");
    let mut out = Vec::new();
    copy_kt(&example, dir, &example, &mut out);
    for file in ["scheduler.kt", "wire.kt", "hoststreams.kt", "hosttime.kt", "bytes.kt"] {
        std::fs::write(dir.join(file), runtime_source(file)).unwrap();
    }
    out
}

fn copy_kt(from: &std::path::Path, to: &std::path::Path, root: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let dest = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_kt(&e.path(), &dest, root, out);
        } else if e.path().extension().is_some_and(|x| x == "kt") && e.path() != root.join("main.kt") {
            std::fs::copy(e.path(), &dest).unwrap();
            out.push(dest);
        }
    }
}

/// The checked-in generated runtime a driver compiles against: part of the
/// cache key, so a change to the core re-runs the cases.
fn example_runtime() -> Vec<u8> {
    let example = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/files/kotlin");
    std::fs::read(example.join("std/runtime.kt")).unwrap_or_default()
}

/// The modules that compile only inside a generated tree (`example_sources`):
/// the scheduler, the wire and the stream table name each other and the
/// Salvo core. One compile checks the three.
const IN_EXAMPLE: &[&str] = &["scheduler.kt", "wire.kt", "hoststreams.kt"];

/// Compiles `files` — one module alone, or [`IN_EXAMPLE`] inside the
/// example's tree — and answers what `kotlinc` refused or warned about in
/// them. Warnings are asserted away for the same reason as on Rust: this
/// code lands in user output, where the user cannot fix it.
fn compile_runtime_modules(files: &[&str], in_example: bool, version: &str) -> Result<(), String> {
    let label = files.join("+");
    let sources_text: Vec<String> = if in_example {
        // `example_sources` writes all five tree modules: each is an input.
        ["scheduler.kt", "wire.kt", "hoststreams.kt", "hosttime.kt", "bytes.kt"].iter().map(|f| runtime_source(f)).collect()
    } else {
        files.iter().map(|f| runtime_source(f)).collect()
    };
    let example_rt = example_runtime();
    let mut parts: Vec<&[u8]> = vec![b"kotlin-runtime-module", version.as_bytes(), label.as_bytes(), &example_rt];
    parts.extend(sources_text.iter().map(|t| t.as_bytes()));
    let Some(stamp) = salvo_testkit::cached(env!("CARGO_TARGET_TMPDIR"), &format!("kotlin-runtime {label}"), &parts) else {
        return Ok(());
    };
    let dir = salvo_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), &format!("rt-{label}"));
    // [time-timer] `scheduler.kt`'s deadline thread reads the monotonic clock,
    // so `hosttime.kt` is compiled beside it exactly as the emitter emits the
    // two together; and it is checked on its own as well, as every other
    // module is.
    // [kt-wire] The scheduler and the wire name each other (the typed send
    // encodes; the `Eff` codec asks the scheduler), and the wire names
    // `SalvoBytes`: the three travel with the scheduler.
    // [runtime-sched] The scheduler, the wire and the stream table name each
    // other and the Salvo core, so those three are checked inside the files
    // example's generated tree — once, for all three; the rest stand alone.
    let sources = if in_example {
        example_sources(&dir)
    } else {
        let src = dir.join(files[0]);
        std::fs::write(&src, runtime_source(files[0])).expect("failed to write the runtime module");
        vec![src]
    };
    let out = Command::new("kotlinc")
        .args(&sources)
        .arg("-d")
        .arg(dir.join("classes"))
        .output()
        .expect("failed to run kotlinc");
    let noise = String::from_utf8_lossy(&out.stderr);
    if !out.status.success() {
        return Err(format!("kotlinc rejected runtime/{label}:\n{noise}"));
    }
    let mine = |l: &&str| !in_example || files.iter().any(|f| l.contains(&format!("/{f}:")));
    if noise.lines().filter(mine).any(|l| l.contains("warning:")) {
        return Err(format!("runtime/{label} compiles with warnings, which would land in user output:\n{noise}"));
    }
    stamp.verified();
    Ok(())
}

/// Every runtime module compiles warning-free: [`IN_EXAMPLE`] in one
/// compile of the example's tree, every other module alone — the compiles
/// side by side, since each is a `kotlinc` start-up (they ran one after
/// another before, three of them the same tree: 197s fresh with the machine
/// loaded, 2026-10-29).
#[test]
fn every_runtime_module_compiles_warning_free() {
    let kotlinc = salvo_testkit::kotlinc(env!("CARGO_TARGET_TMPDIR"));
    if !kotlinc.available {
        return;
    }
    let mut jobs: Vec<(Vec<&str>, bool)> = vec![(IN_EXAMPLE.to_vec(), true)];
    jobs.extend(RUNTIME_MODULES.iter().filter(|f| !IN_EXAMPLE.contains(f)).map(|f| (vec![*f], false)));
    let failures: Vec<String> = std::thread::scope(|scope| {
        let handles: Vec<_> = jobs
            .iter()
            .map(|(files, in_example)| scope.spawn(|| compile_runtime_modules(files, *in_example, &kotlinc.version)))
            .collect();
        handles.into_iter().filter_map(|h| h.join().unwrap().err()).collect()
    });
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

/// A runtime module is spliced into user output, so it carries the
/// generated-by header and a trailing newline like everything else the
/// emitter writes.
#[test]
fn runtime_modules_carry_the_generated_header() {
    for file in RUNTIME_MODULES {
        let source = runtime_source(file);
        assert!(
            source.starts_with("// Generated by the Salvo compiler:"),
            "runtime/{file} must open with the generated-by header"
        );
        assert!(
            source.ends_with('\n'),
            "runtime/{file} must end with a newline"
        );
    }
}

// ===== The scheduler's *behaviour* — asynchronous effect handlers' runtime
// ([actor-kind] … [actor-watch]) =====
//
// **The scenarios and the expected output are verbatim the Rust backend's
// `runtime_tests.rs`** — that equality is the parity assertion: the two
// schedulers implement one decided design (run-to-completion activations,
// per-actor bounded queues that block the sender, replies with reserved
// capacity, the gate, death by faulted activation with `watch`, sends to
// the dead as no-ops, the idle-with-parked-gates report), so they must
// answer identically.
//
// All the drivers are compiled in **one** `kotlinc` invocation and then run
// in sequence: a `kotlinc` start-up costs about as much as a small compile
// (COMPLETED.md's gotchas), so one invocation per case would dominate the
// suite. Each driver gets its own package, since every one of them declares
// `MainKt`.

/// One behaviour case: a driver program, its expected stdout, whether the
/// program is expected to succeed, and a stderr marker to look for.
struct SchedulerCase {
    tag: &'static str,
    driver: &'static str,
    expected_stdout: &'static str,
    expect_success: bool,
    stderr_contains: &'static str,
}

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

#[test]
fn scheduler_behaves_as_decided() {
    let cases = &[
        // Sends, a bounded queue the sender has to wait on, a reply token,
        // and the `waitfor` bridge: six messages through a queue bounded at
        // four, then a request whose reply crosses back into `main`.
        SchedulerCase {
            tag: "queue-and-reply",
            driver: r#"
class Adder : SalvoActor {
    var sum = 0L

    override fun handle(ctx: SalvoCtx, msg: Any?) {
        if (msg is Long) {
            sum += msg
            return
        }
        if (msg is SalvoReply) {
            msg.send(sum)
        }
    }

    override fun resume(ctx: SalvoCtx, slot: Long, value: Any?) {}
}

fun main() {
    val pool = SalvoSched.pool(2)
    val adder = SalvoSched.spawn(pool, 4, Adder())
    // Six user messages through a queue bounded at four: the sender blocks
    // twice and nothing is lost.
    for (n in 1L..6L) {
        SalvoSched.send(adder, n)
    }
    val (token, wid) = SalvoSched.waiter()
    SalvoSched.send(adder, token)
    println("sum: ${SalvoSched.awaitReply(wid)}")
}
"#,
            expected_stdout: "sum: 21\n",
            expect_success: true,
            stderr_contains: "",
        },
        // The gate: while a gated continuation is outstanding, the actor
        // serves *only* the awaited reply — a user message that arrived
        // first waits.
        SchedulerCase {
            tag: "gate",
            driver: r#"
class Caller(val echo: Int) : SalvoActor {
    val log = mutableListOf<String>()

    override fun handle(ctx: SalvoCtx, msg: Any?) {
        when {
            msg == "go" -> {
                val (token, _slot) = SalvoSched.mintGated(ctx.addr)
                SalvoSched.send(echo, token)
            }
            msg is String -> log.add("user $msg")
            msg is SalvoReply -> msg.send(log.joinToString(", "))
        }
    }

    override fun resume(ctx: SalvoCtx, slot: Long, value: Any?) {
        log.add("reply $value")
    }
}

class Echo : SalvoActor {
    override fun handle(ctx: SalvoCtx, msg: Any?) {
        if (msg is SalvoReply) {
            Thread.sleep(120)
            msg.send("R")
        }
    }

    override fun resume(ctx: SalvoCtx, slot: Long, value: Any?) {}
}

fun main() {
    val pool = SalvoSched.pool(3)
    val echo = SalvoSched.spawn(pool, 4, Echo())
    val caller = SalvoSched.spawn(pool, 4, Caller(echo))
    SalvoSched.send(caller, "go")
    SalvoSched.send(caller, "late")
    val (token, wid) = SalvoSched.waiter()
    SalvoSched.send(caller, token)
    // The reply is served before the user message that was enqueued first.
    println("order: ${SalvoSched.awaitReply(wid)}")
}
"#,
            expected_stdout: "order: reply R, user late\n",
            expect_success: true,
            stderr_contains: "",
        },
        // Death: a faulted activation kills the actor, `watch` reports the
        // reason as an ordinary one-shot reply — built by the *watch site*,
        // since the language's `Exit` is not the runtime's to construct
        // [actor-watch] — and later sends to the corpse are silent no-ops
        // rather than errors. A watch registered *after* the death answers
        // immediately, with the reason the death recorded.
        SchedulerCase {
            tag: "fault-and-watch",
            driver: r#"
class Fragile : SalvoActor {
    override fun handle(ctx: SalvoCtx, msg: Any?) {
        if (msg == "boom") {
            throw RuntimeException("boom")
        }
    }

    override fun resume(ctx: SalvoCtx, slot: Long, value: Any?) {}
}

fun main() {
    val pool = SalvoSched.pool(2)
    val fragile = SalvoSched.spawn(pool, 4, Fragile())
    val (token, wid) = SalvoSched.waiter()
    token.takeLocal()?.let { salvo.std.runtime.watch(fragile, it) }
    SalvoSched.send(fragile, "boom")
    println("exit: exit(${(SalvoSched.awaitReply(wid) as salvo.std.core.actor.Exit).reason})")
    // A send to the dead is a no-op: this neither blocks nor fails.
    SalvoSched.send(fragile, "ignored")
    // And a watch registered after the death answers immediately.
    val (lateToken, lateWid) = SalvoSched.waiter()
    lateToken.takeLocal()?.let { salvo.std.runtime.watch(fragile, it) }
    println("late watch: exit(${(SalvoSched.awaitReply(lateWid) as salvo.std.core.actor.Exit).reason})")
}
"#,
            expected_stdout: "exit: exit(boom)\nlate watch: exit(boom)\n",
            expect_success: true,
            stderr_contains: "",
        },
        // [actor-main-pool] [waitfor-pump] Main is the single worker of its own
        // pool, and a wait *serves* that pool: an actor spawned on the main
        // pool runs on main's own thread, while main waits — including while
        // it waits for an answer from somewhere else entirely.
        // `SalvoSched.thread()`, the dedicated placement, is the somewhere
        // else.
        SchedulerCase {
            tag: "main-pool",
            driver: r#"
class Adder : SalvoActor {
    var sum = 0L

    override fun handle(ctx: SalvoCtx, msg: Any?) {
        if (msg is Long) {
            sum += msg
            return
        }
        if (msg is SalvoReply) {
            msg.send(sum)
        }
    }

    override fun resume(ctx: SalvoCtx, slot: Long, value: Any?) {}
}

/** Answers any reply token it is sent, from a dedicated thread of its own. */
class Echo : SalvoActor {
    override fun handle(ctx: SalvoCtx, msg: Any?) {
        if (msg is SalvoReply) {
            msg.send("R")
        }
    }

    override fun resume(ctx: SalvoCtx, slot: Long, value: Any?) {}
}

fun main() {
    val dedicated = SalvoSched.thread()
    val echo = SalvoSched.spawn(dedicated, 2, Echo())
    // No thread serves the main pool: main is its single worker, so nothing
    // queued here can have run before the first wait.
    val adder = SalvoSched.spawn(SalvoSched.MAIN_POOL, 4, Adder())
    for (n in 1L..3L) {
        SalvoSched.send(adder, n)
    }
    println("queued on pool ${SalvoSched.currentPool()}")
    // A wait for an answer from the *dedicated* actor still serves the main
    // pool while it waits — which is where the three sends above run.
    val (echoToken, echoWid) = SalvoSched.waiter()
    SalvoSched.send(echo, echoToken)
    println("echo: ${SalvoSched.awaitReply(echoWid)}")
    val (token, wid) = SalvoSched.waiter()
    SalvoSched.send(adder, token)
    println("sum: ${SalvoSched.awaitReply(wid)}")
}
"#,
            expected_stdout: "queued on pool 0\necho: R\nsum: 6\n",
            expect_success: true,
            stderr_contains: "",
        },
        // [actor-main-pool] The full-main-pool-mailbox report: main fills a
        // main-pool actor's queue past its bound, and the only thread that
        // could drain it is the one blocked on it. A named error, not a hang.
        SchedulerCase {
            tag: "main-pool-wedge",
            driver: r#"
class Sink : SalvoActor {
    override fun handle(ctx: SalvoCtx, msg: Any?) {}

    override fun resume(ctx: SalvoCtx, slot: Long, value: Any?) {}
}

fun main() {
    val sink = SalvoSched.spawn(SalvoSched.MAIN_POOL, 2, Sink())
    println("filling")
    for (n in 1L..3L) {
        SalvoSched.send(sink, n)
    }
    println("unreachable")
}
"#,
            expected_stdout: "filling\n",
            expect_success: false,
            stderr_contains: "salvo: deadlock: the main pool's actor 0 has a full mailbox",
        },
        // [task-mint] [task-pool-inherit] A **task**: a reply token whose
        // fulfilment schedules a detached closure on a pool instead of
        // delivering to an actor's mailbox. Two of them — one on an ordinary
        // pool, one on the main pool, where it runs on main's own thread while
        // main waits [waitfor-pump].
        SchedulerCase {
            tag: "task",
            driver: r#"
/** Answers any reply token it is sent with 21. */
class Echo : SalvoActor {
    override fun handle(ctx: SalvoCtx, msg: Any?) {
        if (msg is SalvoReply) {
            msg.send(21L)
        }
    }

    override fun resume(ctx: SalvoCtx, slot: Long, value: Any?) {}
}

fun main() {
    val pool = SalvoSched.pool(2)
    val echo = SalvoSched.spawn(pool, 4, Echo())

    // The task doubles the answer and hands it to main. It has no mailbox, no
    // identity and no capacity reserved: the closure *is* the continuation.
    val (waiter, wid) = SalvoSched.waiter()
    val task =
        SalvoSched.mintTask(pool) { value ->
            waiter.send((value as Long) * 2)
        }
    SalvoSched.send(echo, task)
    println("doubled: ${SalvoSched.awaitReply(wid)}")

    // The same on the main pool: nothing serves it but main's own wait.
    val (mainWaiter, mainWid) = SalvoSched.waiter()
    val onMain =
        SalvoSched.mintTask(SalvoSched.MAIN_POOL) { value ->
            mainWaiter.send("ran on pool ${SalvoSched.currentPool()}, n=$value")
        }
    val echoed = SalvoSched.spawn(pool, 4, Echo())
    SalvoSched.send(echoed, onMain)
    println(SalvoSched.awaitReply(mainWid))
}
"#,
            expected_stdout: "doubled: 42\nran on pool 0, n=21\n",
            expect_success: true,
            stderr_contains: "",
        },
        // [actor-pool-fault-sink] A task that faults has no addr to `watch`, so the
        // fault goes to the **pool's sink**: an ordinary actor, sent an
        // ordinary message the *pool creation site* built (the runtime cannot
        // construct a Salvo value). Without a sink it is the named report on
        // stderr instead.
        SchedulerCase {
            tag: "task-fault-sink",
            driver: r#"
/** Holds main's token, then forwards the first fault it is told about. */
class Sink : SalvoActor {
    var done: SalvoReply? = null

    override fun handle(ctx: SalvoCtx, msg: Any?) {
        if (msg is SalvoReply) {
            done = msg
            return
        }
        if (msg is String) {
            done?.send("sink got $msg")
            done = null
        }
    }

    override fun resume(ctx: SalvoCtx, slot: Long, value: Any?) {}
}

fun main() {
    val sinkPool = SalvoSched.pool(1)
    val sink = SalvoSched.spawn(sinkPool, 4, Sink())
    val (token, wid) = SalvoSched.waiter()
    SalvoSched.send(sink, token)

    // The faulting task runs on a pool whose faults go to the sink.
    val work = SalvoSched.poolWithSink(1, sink, { reason -> "fault($reason)" })
    val task = SalvoSched.mintTask(work) { throw RuntimeException("boom") }
    task.send(0L)
    println(SalvoSched.awaitReply(wid))

    // A pool with no sink names the fault on stderr instead, and the program
    // carries on: a task's death is not the program's.
    val quiet = SalvoSched.pool(1)
    val unheard = SalvoSched.mintTask(quiet) { throw RuntimeException("unheard") }
    unheard.send(0L)
    val (last, lastWid) = SalvoSched.waiter()
    val doneTask = SalvoSched.mintTask(quiet) { last.send(1L) }
    doneTask.send(0L)
    SalvoSched.awaitReply(lastWid)
    println("done")
}
"#,
            expected_stdout: "sink got fault(boom)\ndone\n",
            expect_success: true,
            stderr_contains: "salvo: an uncaught fault on pool",
        },
        // The idle-with-parked-gates report: `main` waits for a reply
        // nothing can ever send, and the scheduler says so and exits
        // non-zero instead of hanging [actor-watch].
        SchedulerCase {
            tag: "idle-report",
            driver: r#"
class Idle : SalvoActor {
    override fun handle(ctx: SalvoCtx, msg: Any?) {}

    override fun resume(ctx: SalvoCtx, slot: Long, value: Any?) {}
}

fun main() {
    val pool = SalvoSched.pool(1)
    SalvoSched.spawn(pool, 2, Idle())
    println("waiting")
    // Nobody holds this token, so nothing can ever fulfil it.
    val (_, wid) = SalvoSched.waiter()
    SalvoSched.awaitReply(wid)
    println("unreachable")
}
"#,
            expected_stdout: "waiting\n",
            expect_success: false,
            stderr_contains: "salvo: deadlock: nothing can run while main waits",
        },
        // [waitfor-pump] The same report when the waiting frame is an
        // **occupied actor** — the shape hidden waits make common, and a
        // silent hang until 2026-09-18. An activation parked in a nested wait
        // holds its actor's `running` flag, so its own mailbox is served by
        // nobody; it is therefore not progress, and the scheduler counts it
        // out of the running frames rather than let it mask the deadlock.
        // Either thread may notice first, so the assertion is on the part of
        // the report both produce.
        SchedulerCase {
            tag: "occupied-waiter",
            driver: r#"
class Parking : SalvoActor {
    override fun handle(ctx: SalvoCtx, msg: Any?) {
        // The token is dropped on the spot, so nothing can ever fulfil it —
        // and this activation keeps running, stalling its own mailbox, for as
        // long as it waits.
        val (_, wid) = SalvoSched.waiter()
        SalvoSched.awaitReply(wid)
    }

    override fun resume(ctx: SalvoCtx, slot: Long, value: Any?) {}
}

fun main() {
    val pool = SalvoSched.pool(1)
    val parking = SalvoSched.spawn(pool, 2, Parking())
    println("waiting")
    SalvoSched.send(parking, 0L)
    val (_, wid) = SalvoSched.waiter()
    SalvoSched.awaitReply(wid)
    println("unreachable")
}
"#,
            expected_stdout: "waiting\n",
            expect_success: false,
            stderr_contains: "(parked in a wait: actor 0)",
        },
        // [waitfor-pump] The other side of that accounting, which is what
        // keeps the report honest: a frame parked in a wait is **not** a
        // deadlock while main is still running. main's thread is the one
        // thread that runs program code without being a frame the scheduler
        // counts, so its liveness is invisible — and a report that ignored it
        // would kill this program, where the actor's token is fulfilled by
        // main after a stretch of ordinary work.
        SchedulerCase {
            tag: "parked-not-stuck",
            driver: r#"
/** Where the actor leaves its token for main: the runtime has no channel, and
 * the point of the case is that main fulfils it from outside any wait. */
val stash = java.util.concurrent.ConcurrentLinkedQueue<SalvoReply>()

class Parking : SalvoActor {
    override fun handle(ctx: SalvoCtx, msg: Any?) {
        val back = msg as SalvoReply
        val (token, wid) = SalvoSched.waiter()
        println("parked")
        stash.add(token)
        SalvoSched.awaitReply(wid)
        println("resumed")
        back.send(1L)
    }

    override fun resume(ctx: SalvoCtx, slot: Long, value: Any?) {}
}

fun main() {
    val pool = SalvoSched.pool(1)
    val parking = SalvoSched.spawn(pool, 2, Parking())
    val (back, backWid) = SalvoSched.waiter()
    SalvoSched.send(parking, back)
    // Ordinary program code, outside any wait, while the actor is parked: the
    // scheduler sees one active frame and one parked frame, and only main's
    // own liveness says the program is not stuck.
    var token = stash.poll()
    while (token == null) {
        Thread.sleep(5)
        token = stash.poll()
    }
    Thread.sleep(100)
    token.send(0L)
    SalvoSched.awaitReply(backWid)
    println("done")
}
"#,
            expected_stdout: "parked\nresumed\ndone\n",
            expect_success: true,
            stderr_contains: "",
        },
        // [actor-on-idle] The quiescence hook: a registered token answered
        // the moment nothing anywhere can run, with the counts that say
        // whether the program is *done* or merely *stuck*. Registered twice,
        // so both answers are in one run — settled, then an actor gated on a
        // reply another actor has parked and will never send.
        SchedulerCase {
            tag: "idle-hook",
            driver: r#"
/** Parks every token it is given and answers none. */
class Holder : SalvoActor {
    val held = mutableListOf<SalvoReply>()

    override fun handle(ctx: SalvoCtx, msg: Any?) {
        held.add(msg as SalvoReply)
    }

    override fun resume(ctx: SalvoCtx, slot: Long, value: Any?) {}
}

/** Gates itself on an answer from the holder, for good. */
class Asker(val holder: Int) : SalvoActor {
    override fun handle(ctx: SalvoCtx, msg: Any?) {
        val (token, _slot) = SalvoSched.mintGated(ctx.addr)
        SalvoSched.send(holder, token)
    }

    override fun resume(ctx: SalvoCtx, slot: Long, value: Any?) {}
}

fun main() {
    val pool = SalvoSched.pool(1)
    val holder = SalvoSched.spawn(pool, 4, Holder())
    val asker = SalvoSched.spawn(pool, 4, Asker(holder))
    // Nothing has been sent, so the answer is "done".
    val (first, w1) = SalvoSched.waiter()
    first.takeLocal()?.let { salvo.std.runtime.onIdle(pool, it) }
    println("settled: ${idleText(SalvoSched.awaitReply(w1))}")
    // The hook cannot fire before the message it was registered after has
    // run: a queued entry is deliverable, so the scheduler is not idle.
    SalvoSched.send(asker, "go")
    val (second, w2) = SalvoSched.waiter()
    second.takeLocal()?.let { salvo.std.runtime.onIdle(pool, it) }
    println("stuck: ${idleText(SalvoSched.awaitReply(w2))}")
}
"#,
            expected_stdout: "settled: gates 0, tokens 0\nstuck: gates 1, tokens 1\n",
            expect_success: true,
            stderr_contains: "",
        },
        // [actor-on-idle] The same hook registered *by an actor*, on a
        // continuation of its own: quiescence is observed by whichever thread
        // runs dry, so nobody has to be waiting for the answer. The pool it
        // asks about is main's, whose one outstanding token is the one the
        // actor is holding.
        SchedulerCase {
            tag: "idle-hook-actor",
            driver: r#"
class Watcher : SalvoActor {
    var out: SalvoReply? = null

    override fun handle(ctx: SalvoCtx, msg: Any?) {
        // main's token is kept, so the main pool is owed one answer, and the
        // registration is a continuation on this actor.
        out = msg as SalvoReply
        val (token, _slot) = SalvoSched.mint(ctx.addr)
        token.takeLocal()?.let { salvo.std.runtime.onIdle(SalvoSched.MAIN_POOL, it) }
    }

    override fun resume(ctx: SalvoCtx, slot: Long, value: Any?) {
        val token = out!!
        out = null
        token.send(value)
    }
}

fun main() {
    val pool = SalvoSched.pool(1)
    val watcher = SalvoSched.spawn(pool, 4, Watcher())
    val (token, wid) = SalvoSched.waiter()
    SalvoSched.send(watcher, token)
    println("from the actor: ${idleText(SalvoSched.awaitReply(wid))}")
}
"#,
            expected_stdout: "from the actor: gates 0, tokens 1\n",
            expect_success: true,
            stderr_contains: "",
        },
        // [net-addr-capability] Every forged identity of this node imports as the
        // same dead entry, so forging addrs cannot grow the actor table; a
        // genuine one still imports as the actor itself.
        SchedulerCase {
            tag: "forged-identities-share-one-dead-entry",
            driver: r#"
class Quiet : SalvoActor {
    override fun handle(ctx: SalvoCtx, msg: Any?) {}
    override fun resume(ctx: SalvoCtx, slot: Long, value: Any?) {}
}

fun main() {
    val real = SalvoSched.spawn(SalvoSched.MAIN_POOL, 4, Quiet())
    val me = SalvoSched.addrIdentity(real)
    val forged = (1L..100L).map { SalvoSched.importAddr(SalvoRemoteRef(me.node, me.actor, me.bits xor it)) }
    val stray = SalvoSched.importAddr(SalvoRemoteRef(me.node, 9999L, 7L))
    println("one dead entry: ${forged.toSet().size == 1 && stray == forged[0]}")
    println("genuine is itself: ${SalvoSched.importAddr(me) == real}")
    // A send to the dead entry is the silent no-op.
    SalvoSched.send(forged[0], "hello")
    println("table grew by: ${SalvoSched.importAddr(SalvoRemoteRef(me.node, 1234L, 1L)) - real}")
}
"#,
            expected_stdout: "one dead entry: true\ngenuine is itself: true\ntable grew by: 1\n",
            expect_success: true,
            stderr_contains: "",
        },
    ];

    let kotlinc = salvo_testkit::kotlinc(env!("CARGO_TARGET_TMPDIR"));
    if !kotlinc.available {
        return;
    }
    let module = runtime_source("scheduler.kt");
    // [time-timer] Compiled beside the scheduler, as the emitter ships them.
    let hosttime = runtime_source("hosttime.kt");
    let mut parts: Vec<Vec<u8>> = vec![
        b"kotlin-scheduler-behaviour".to_vec(),
        kotlinc.version.as_bytes().to_vec(),
        module.as_bytes().to_vec(),
        hosttime.as_bytes().to_vec(),
        runtime_source("bytes.kt").into_bytes(),
        runtime_source("wire.kt").into_bytes(),
        runtime_source("hoststreams.kt").into_bytes(),
        example_runtime(),
    ];
    for case in cases {
        parts.push(case.tag.as_bytes().to_vec());
        parts.push(case.driver.as_bytes().to_vec());
        parts.push(case.expected_stdout.as_bytes().to_vec());
        parts.push(case.stderr_contains.as_bytes().to_vec());
    }
    let refs: Vec<&[u8]> = parts.iter().map(|p| p.as_slice()).collect();
    let Some(stamp) =
        salvo_testkit::cached(env!("CARGO_TARGET_TMPDIR"), "kotlin-scheduler", &refs)
    else {
        return;
    };

    let dir = salvo_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "sched-kt");
    let mut sources = example_sources(&dir);
    for case in cases {
        // Its own package and directory, since every driver declares
        // `main`. `internal` members stay visible: one `kotlinc` invocation
        // is one module.
        let pkg = format!("sched_{}", case.tag.replace('-', "_"));
        // The file's *name* decides the facade class, so each driver is a
        // `main.kt` in its own directory: `<pkg>.MainKt`.
        let case_dir = dir.join(&pkg);
        std::fs::create_dir_all(&case_dir).expect("failed to create a driver directory");
        let path = case_dir.join("main.kt");
        std::fs::write(
            &path,
            format!(
                "package {pkg}\n\nimport salvo.*\n\n\
                 fun idleText(v: Any?): String {{\n    val i = v as salvo.std.core.actor.Idle\n    \
                 return \"gates ${{i.parkedGates}}, tokens ${{i.parkedTokens}}\"\n}}\n{}",
                case.driver
            ),
        )
        .expect("failed to write a scheduler driver");
        sources.push(path);
    }
    let classes = dir.join("classes");
    let compile = Command::new("kotlinc")
        .args(&sources)
        .arg("-d")
        .arg(&classes)
        .output()
        .expect("failed to run kotlinc");
    let noise = String::from_utf8_lossy(&compile.stderr);
    assert!(
        compile.status.success(),
        "kotlinc rejected the scheduler programs:\n{noise}"
    );

    for case in cases {
        let pkg = format!("sched_{}", case.tag.replace('-', "_"));
        let child = Command::new("kotlin")
            .arg("-cp")
            .arg(&classes)
            .arg(format!("{pkg}.MainKt"))
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .expect("failed to start the scheduler program");
        let run = wait_with_timeout(child, 60);
        let stdout = String::from_utf8_lossy(&run.stdout);
        let stderr = String::from_utf8_lossy(&run.stderr);
        assert_eq!(
            stdout, case.expected_stdout,
            "unexpected stdout from the scheduler program {}\nstderr:\n{stderr}",
            case.tag
        );
        assert_eq!(
            run.status.success(),
            case.expect_success,
            "unexpected exit status from the scheduler program {}\nstderr:\n{stderr}",
            case.tag
        );
        if !case.stderr_contains.is_empty() {
            assert!(
                stderr.contains(case.stderr_contains),
                "the scheduler program {} did not report {:?}:\nstderr:\n{stderr}",
                case.tag,
                case.stderr_contains
            );
        }
    }
    stamp.verified();
    let _ = std::fs::remove_dir_all(&dir);
}
