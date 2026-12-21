//! [error-trace-continue] [error-trace-cause] [error-trace-element] [error-trace-store] What the
//! IR says about where a failure is recorded and whose trace a throw extends: a `site` on each
//! call that may throw and on each `try`, the origin of a throw, its cause, and the trace a
//! narrowing of a `Result` binds when its `Err` arm is selected.

use salvo_core::ir::{self, ExprKind, Stmt};

const SRC: &str = r#"
import std/throw/

struct Pair canbe Mut {
    r: Result<Int, Str>
    s: Result<Int, Str>
}

fn step() [Throw<Str>] -> Int {
    throw("step failed")
}

fn quiet() -> Int {
    return 1
}

fn load() [Throw<Str>] -> Result<Int, Str> {
    return Ok(1)
}

// A continuation: the trace of `r` goes on.
fn continues() [Throw<Str>] -> Int {
    let r = try { step() }
    return r ?: throw(_)
}

// A new throw: what is written wins, a payload bound by `is Err` is a plain value.
fn fresh(r: Result<Int, Str>) [Throw<Str>] -> Int => !r {
    when r {
        is Ok n { return n }
        is Err e { throw(e) }
    }
}

// A message that is more than `_` starts a trace.
fn wrapped() [Throw<Str>] -> Int {
    let r = try { step() }
    return r ?: throw("while loading: ${_}")
}

// The moved payload: `cause = result` after `is Err err` reads what the narrowing bound.
fn moved(result: Result<Int, Str>) [Throw<Str>] -> Int {
    when result {
        is Ok n { return n }
        is Err err { throw("bad ${err}", cause = result) }
    }
}

// Not in an arm of it: the place is read where the throw is.
fn elsewhere(r: Result<Int, Str>) [Throw<Str>] -> Int {
    throw("outer", cause = r)
}

// Two places of one value are two places.
fn places(a: Pair) [Throw<Str>] -> Int {
    if a.r is Err e {
        throw("in r: ${e}", cause = a.s)
    }
    return 0
}

fn same_place(a: Pair) [Throw<Str>] -> Int {
    if a.r is Err e {
        throw("in r: ${e}", cause = a.r)
    }
    return 0
}

// Evaluated once into a compiler local, after the message.
fn computed() [Throw<Str>] -> Int {
    throw("ctx", cause = try { step() })
}

fn computed_call() [Throw<Str>] -> Int {
    throw("ctx", cause = load())
}

fn indexed(xs: Array<Result<Int, Str>>) [Throw<Str>] -> Int {
    throw("ctx", cause = xs[0])
}

// Two continuations in one fn are two traces.
fn two(xs: Array<Result<Int, Str>>) [Throw<Str>] -> Int {
    let a = xs[0] ?: throw(_)
    let b = xs[1] ?: throw(_)
    return a + b
}

fn through(f: (n: Int) [Throw<Str>] -> Int) [Throw<Str>] -> Int => f {
    return f(1)
}

fn lambdas() [Throw<Str>] -> Int {
    return through((n: Int) -> {
        return step() + n
    })
}

// What the narrowing selected is not what the place holds once it is assigned.
fn reassigned(a: Mut Pair) [Throw<Str>] -> Int {
    if a.r is Err e {
        let why = copy(e)
        a.r = try { step() }
        throw("again ${why}", cause = a.r)
    }
    return 0
}

fn repair(a: Mut Pair) -> None => a: Mut {
    a.r = Ok(1)
}

fn repaired(a: Mut Pair) [Throw<Str>] -> Int {
    if a.r is Err e {
        let why = copy(e)
        repair(a)
        throw("repaired ${why}", cause = a.r)
    }
    return 0
}

fn looped(a: Mut Pair, again: Bool) [Throw<Str>] -> Int {
    if a.r is Err e {
        let why = copy(e)
        while true {
            if again {
                throw("again ${why}", cause = a.r)
            }
            a.r = try { step() }
        }
    }
    return 0
}

// A lambda in the arm that reads the narrowing's trace captures it.
fn captured(result: Result<Int, Str>) [Throw<Str>] -> Int => !result {
    when result {
        is Ok n { return n }
        is Err err {
            return through((n: Int) -> {
                throw("in the lambda ${err}", cause = result)
            })
        }
    }
}

fn main() {
    let _ = try { continues() }
    let _ = quiet()
}
"#;

fn program() -> salvo_core::Program {
    salvo_testkit::front::clean_program("kt", &[("main.sv", SRC)])
}

fn dump() -> String {
    let program = program();
    let (text, errors) = salvo_testkit::front::dump_ir("kt", &program, false, None).expect("checks");
    assert!(errors.is_empty(), "{errors:?}");
    text
}

/// The text of one function of the dump, from its header to the next blank line.
fn func<'a>(dump: &'a str, name: &str) -> &'a str {
    let head = format!("fn main/{name}(");
    let start = dump.find(&head).unwrap_or_else(|| panic!("no `{head}` in\n{dump}"));
    let rest = &dump[start..];
    &rest[..rest.find("\n}\n").map_or(rest.len(), |i| i + 3)]
}

#[test]
fn a_pick_continues_the_trace_of_its_result() {
    let ir = dump();
    let f = func(&ir, "continues");
    assert!(f.contains("narrow#4[switch#2.arm#1] __rest1_: Str = r trace __trace4_: Trace"), "{f}");
    assert!(f.contains("throw(read __rest1_) continues __trace4_ site[rethrown main:"), "{f}");
    assert!(!f.contains(" cause "), "{f}");
}

#[test]
fn a_payload_thrown_on_and_a_wrapped_message_start_a_trace() {
    let ir = dump();
    for name in ["fresh", "wrapped"] {
        let f = func(&ir, name);
        assert!(!f.contains("continues"), "{name}:\n{f}");
        assert!(f.contains("site[thrown main:"), "{name}:\n{f}");
        assert!(!f.contains("trace __"), "{name}: nothing reads a trace, so no narrowing binds one\n{f}");
    }
}

#[test]
fn a_cause_in_the_arm_reads_the_trace_its_narrowing_bound() {
    let ir = dump();
    let f = func(&ir, "moved");
    // The narrowing that moves the payload out binds the trace first, and the cause reads it.
    assert!(f.contains("narrow#3[switch#1.arm#1] err: Str in result = result trace __trace3_: Trace"), "{f}");
    assert!(f.contains("cause __trace3_ site[thrown main:"), "{f}");
}

#[test]
fn a_cause_outside_the_arm_reads_its_place() {
    let ir = dump();
    let f = func(&ir, "elsewhere");
    assert!(f.contains("cause place r site[thrown main:"), "{f}");
}

#[test]
fn two_places_of_one_value_are_two_places() {
    let ir = dump();
    let f = func(&ir, "places");
    // `a.s` is not the place `a.r` was narrowed from: it is read where the throw is, and the
    // narrowing of `a.r` binds no trace.
    assert!(f.contains("cause place a.s site[throw"), "{f}");
    assert!(!f.contains("trace __trace"), "{f}");
    // `a.r` is the place: the narrowing's binding.
    let g = func(&ir, "same_place");
    assert!(g.contains("trace __trace") && g.contains("cause __trace") && !g.contains("cause place"), "{g}");
}

#[test]
fn a_computed_or_indexed_cause_is_bound_to_a_compiler_local() {
    let ir = dump();
    for name in ["computed", "computed_call", "indexed"] {
        let f = func(&ir, name);
        let bound = f.lines().find(|l| l.contains("let __cause~")).unwrap_or_else(|| panic!("{name}: no `__cause` local\n{f}"));
        assert!(!bound.contains("place"), "{bound}");
        assert!(f.contains("cause __cause~"), "{name}:\n{f}");
        assert!(!f.contains("cause place"), "{name}:\n{f}");
        // The message is bound ahead of it, so the two are evaluated in the order written.
        let message = f.find("let __thrown~").unwrap_or_else(|| panic!("{name}: no message local\n{f}"));
        assert!(message < f.find("let __cause~").unwrap(), "{name}:\n{f}");
    }
}

#[test]
fn an_assignment_or_a_writable_pass_ends_what_a_narrowing_says_of_its_place() {
    let ir = dump();
    for name in ["reassigned", "repaired", "looped"] {
        let f = func(&ir, name);
        assert!(f.contains("cause place a.r site[thrown main:"), "{name}:\n{f}");
        assert!(!f.contains("trace __trace"), "{name}: the trace read before the assignment is not the place's now\n{f}");
    }
}

#[test]
fn a_lambda_captures_the_trace_it_reads() {
    let ir = dump();
    let f = func(&ir, "captured");
    let read = f.split("cause __trace").nth(1).and_then(|r| r.split(' ').next()).unwrap_or_else(|| panic!("{f}"));
    let trace = format!("__trace{read}");
    let captures = f.split("captures [").nth(1).and_then(|r| r.split(']').next()).unwrap_or_else(|| panic!("{f}"));
    assert!(captures.split(", ").any(|c| c == trace), "{f}");
    assert!(f.contains(".<lambda>]"), "{f}");
}

#[test]
fn two_continuations_name_two_traces() {
    let ir = dump();
    let f = func(&ir, "two");
    let traces: Vec<&str> = f.lines().filter(|l| l.contains("continues __trace")).map(|l| l.split("continues ").nth(1).unwrap().split(' ').next().unwrap()).collect();
    assert_eq!(traces.len(), 2, "{f}");
    assert_ne!(traces[0], traces[1], "{f}");
}

#[test]
fn a_throwing_call_and_a_try_have_a_site_and_no_other_call_has() {
    let ir = dump();
    let f = func(&ir, "main");
    // `continues` throws; `quiet` does not.
    assert!(f.contains("call main/continues() site[called main:"), "{f}");
    assert!(f.contains("call main/quiet()") && !f.contains("call main/quiet() site"), "{f}");
    assert!(f.contains("try[") && f.contains("site[caught main:"), "{f}");
    // Over the whole program: a `site[called` for each call of a throwing callee, a `site[caught` for each `try`.
    let throwing_callees = ["step", "continues", "load"];
    let mut calls = 0;
    let mut quiet_calls = 0;
    for line in ir.lines().filter(|l| l.contains("call main/")) {
        let callee = line.split("call main/").nth(1).unwrap().split('(').next().unwrap();
        let sited = line.contains("site[called");
        if throwing_callees.contains(&callee) {
            assert!(sited, "{line}");
            calls += 1;
        } else {
            assert!(!sited, "{line}");
            quiet_calls += 1;
        }
    }
    assert!(calls >= 6 && quiet_calls >= 1, "{calls} {quiet_calls}\n{ir}");
    assert_eq!(ir.matches("try[").count(), ir.matches("site[caught").count(), "{ir}");
}

#[test]
fn a_site_names_its_place_and_function() {
    let ir = dump();
    let f = func(&ir, "continues");
    assert!(f.contains("site[called main:"), "{f}");
    assert!(f.contains(" in main/continues]"), "{f}");
    let l = func(&ir, "lambdas");
    assert!(l.contains(".<lambda>]") || l.contains(" in main/lambdas]"), "{l}");
}

// The harness's own code records nothing, and the user's test body records as any fn does.
#[test]
fn a_stamped_test_kind_records_no_site_and_the_body_does() {
    let files = [
        ("k.sv", "import std/throw/\n\nexport fn fail() [Throw<Str>] -> Int { throw(\"boom\") }\n"),
        ("k.test.sv", "import std/throw/\n\ntest \"first\" {\n    let _ = fail()\n}\n\ntest \"second\" {\n    let _ = try { fail() }\n}\n"),
    ];
    let program = salvo_testkit::front::clean_program("kt", &files);
    let (text, errors) = salvo_testkit::front::dump_ir("kt", &program, false, Some("k/test")).expect("checks");
    assert!(errors.is_empty(), "{errors:?}");
    // The body: where `origin::landing` says, in `test "name"`.
    assert!(text.contains("call k/fail() site[called k/test:4:13 in test \"first\"]"), "{text}");
    assert!(text.contains("try[Int | Str] site[caught k/test:8:13 in test \"second\"]"), "{text}");
    // The run fn is the kind's: its call of the body and its `try` have none.
    let run = text.split("export fn k/test/__salvo_test_k_test_0_(").nth(1).expect("run fn");
    let run = &run[..run.find("\nexport fn ").unwrap_or(run.len())];
    assert!(!run.contains("site["), "{run}");
    // The escape the body is wrapped in rethrows the outcome's trace and adds no element.
    let body = text.split("export fn k/test/__salvo_test_k_test_0_body_(").nth(1).expect("body fn");
    let body = &body[..body.find("\nexport fn ").unwrap_or(body.len())];
    assert!(body.contains("narrow#4[switch#3.arm#1] __escaped~3: Str = __outcome~2 trace __escaped_trace_: Trace"), "{body}");
    assert!(body.contains("continues __escaped_trace_") && !body.contains("continues __escaped_trace_ site"), "{body}");
}

// The compiler's own escape rethrows with whatever text its arm gives, and the trace goes on.
#[test]
fn every_arm_of_a_test_escape_continues_the_outcomes_trace() {
    let files = [
        (
            "k.sv",
            "import std/throw/\n\nexport struct Boom {\n    code: Int\n}\n\nexport struct Quiet {\n    n: Int\n}\n\nexport fn to_str(b: Boom) [] -> Str => b {\n    return \"boom ${b.code}\"\n}\n\nexport fn either(n: Int) [Throw<Boom | Quiet>] -> Int {\n    if n == 0 {\n        throw(Boom { code: 2 })\n    }\n    throw(Quiet { n: n })\n}\n",
        ),
        ("k.test.sv", "import std/throw/\n\ntest \"mixed\" {\n    let _ = either(1)\n    throw(Failure { message: \"no\" })\n}\n"),
    ];
    let program = salvo_testkit::front::clean_program("kt", &files);
    let (text, errors) = salvo_testkit::front::dump_ir("kt", &program, false, Some("k/test")).expect("checks");
    assert!(errors.is_empty(), "{errors:?}");
    let body = text.split("export fn k/test/__salvo_test_k_test_0_body_(").nth(1).expect("body fn");
    let body = &body[..body.find("\nexport fn ").unwrap_or(body.len())];
    // Rethrow (`Failure` as it is), Fill (`Boom`'s `to_str`) and Name (`Quiet`).
    assert_eq!(body.matches("continues __escaped_trace_").count(), 3, "{body}");
    assert!(body.contains("call k/to_str(") || body.contains("to_str"), "{body}");
    assert!(body.lines().filter(|l| l.contains("continues __escaped_trace_")).all(|l| !l.contains("site[")), "{body}");
}

fn throws_of(p: &ir::Program) -> Vec<(&ir::FnDecl, Vec<&ir::Expr>)> {
    let mut out = Vec::new();
    for m in &p.modules {
        for d in &m.decls {
            if let ir::Decl::Fn(f) = d {
                let mut found = Vec::new();
                if let Some(b) = &f.body {
                    collect_throws(b, &mut found);
                }
                out.push((f, found));
            }
        }
    }
    out
}

fn collect_throws<'a>(b: &'a ir::Block, out: &mut Vec<&'a ir::Expr>) {
    fn expr<'a>(e: &'a ir::Expr, out: &mut Vec<&'a ir::Expr>) {
        if matches!(e.kind, ExprKind::Throw { .. }) {
            out.push(e);
        }
        match &e.kind {
            ExprKind::Branch { arms, otherwise, .. } => {
                for (c, b) in arms {
                    expr(c, out);
                    collect_throws(b, out);
                }
                if let Some(o) = otherwise {
                    collect_throws(o, out);
                }
            }
            ExprKind::Switch { subject, arms, .. } => {
                expr(subject, out);
                arms.iter().for_each(|a| collect_throws(&a.body, out));
            }
            ExprKind::Try { body, .. } | ExprKind::Lambda { body, .. } => collect_throws(body, out),
            ExprKind::Call { args, .. } => args.iter().for_each(|a| expr(a, out)),
            _ => {}
        }
    }
    for s in &b.stmts {
        match s {
            Stmt::Let { value, .. } | Stmt::Expr(value) | Stmt::Return(Some(value), _) => expr(value, out),
            _ => {}
        }
    }
    if let Some(v) = &b.value {
        expr(v, out);
    }
}

// The IR check reads the sources: a local nothing before the throw binds fails it.
#[test]
fn a_source_naming_an_undeclared_local_fails_the_ir_check() {
    let program = program();
    let mut built = salvo_testkit::front::build_ir("kt", &program).expect("builds");
    assert!(ir::check::check(&built).iter().all(|d| d.id != "error-trace-cause:source-undeclared"));
    let mut broken = 0;
    ir::walk::exprs_mut(&mut built, &mut |e| {
        if let ExprKind::Throw { cause: cause @ Some(_), .. } = &mut e.kind {
            *cause = Some(ir::TraceSource::Local(ir::Local("__nowhere_".into())));
            broken += 1;
        }
    });
    assert!(broken > 0);
    let found = ir::check::check(&built);
    assert!(found.iter().any(|d| d.id == "error-trace-cause:source-undeclared" && d.message.contains("__nowhere_")), "{}", found.iter().map(|d| d.message.as_str()).collect::<Vec<_>>().join("\n"));
}

#[test]
fn a_source_naming_an_indexed_place_fails_the_ir_check() {
    let program = program();
    let mut built = salvo_testkit::front::build_ir("kt", &program).expect("builds");
    ir::walk::exprs_mut(&mut built, &mut |e| {
        if let ExprKind::Throw { cause, .. } = &mut e.kind {
            let index = ir::Expr { ty: ir::Ty::named("Int"), span: e.span, kind: ExprKind::Int(0) };
            *cause = Some(ir::TraceSource::Place(ir::Place { root: ir::Local("xs".into()), steps: vec![ir::Step::Index(Box::new(index))] }));
        }
    });
    let found = ir::check::check(&built);
    assert!(found.iter().any(|d| d.id == "error-trace-cause:source-indexed"));
}

// Every walker visits what a throw reads: the sources are in the list `trace_sources` gives, and a
// throw's reads are non-consuming places.
#[test]
fn the_walkers_see_the_reads_of_a_throw() {
    let program = program();
    let built = salvo_testkit::front::build_ir("kt", &program).expect("builds");
    let mut reads = 0;
    let mut throws = 0;
    for (f, found) in throws_of(&built) {
        for t in found {
            throws += 1;
            for s in t.kind.trace_sources() {
                reads += 1;
                let read = s.read(ir::Ty::Trace, t.span);
                assert!(matches!(&read.kind, ExprKind::Read { consume: false, .. }), "{}", f.name);
            }
        }
    }
    assert!(throws >= 10 && reads >= 6, "{throws} {reads}");
}

// [error-trace-returned] A `Returned` node wraps what a function or lambda declared to return
// std's `Result` hands to its caller, and nothing else.
const RETURNED_SRC: &str = r#"
import std/throw/

fn plain(n: Int) -> Result<Int, Str> {
    if n < 0 {
        return Err "negative"
    }
    return Ok n
}

fn only_ok(n: Int) -> Result<Int, Str> {
    let ok: Result<Int, Str> = Ok n
    return ok
}

fn generic<T>(x: T) -> T => !x {
    return x
}

fn optional(r: Result<Int, Str>) -> Result<Int, Str>? => !r {
    return r
}

fn count(n: Int) -> Int {
    return n
}

fn apply(f: (Int) -> Result<Int, Str>, n: Int) -> Int {
    let _r = f(n)
    return n
}

fn lambdas() -> Int {
    let _a = apply((n) -> {
        if n < 0 {
            return Err "negative"
        }
        let r: Result<Int, Str> = Ok n
        r
    }, 1)
    return generic(0)
}
"#;

fn returned_dump() -> String {
    let program = salvo_testkit::front::clean_program("kt", &[("main.sv", RETURNED_SRC)]);
    let (text, errors) = salvo_testkit::front::dump_ir("kt", &program, false, None).expect("checks");
    assert!(errors.is_empty(), "{errors:?}");
    text
}

#[test]
fn a_return_of_a_result_has_a_site_and_nothing_else_has() {
    let ir = returned_dump();
    let plain = func(&ir, "plain");
    // Each `return` of the `Result` is wrapped, an `Ok` too: only the arm decides at run time.
    assert_eq!(plain.matches("returned(").count(), 2, "{plain}");
    assert!(plain.contains("site[returned main:6:9 in main/plain]"), "{plain}");
    assert!(plain.contains("site[returned main:8:5 in main/plain]"), "{plain}");
    assert_eq!(func(&ir, "only_ok").matches("returned(").count(), 1);
    // The return type decides: a type variable, an optional and an `Int` add nothing.
    for name in ["fn main/generic", "fn main/optional(", "fn main/count("] {
        let start = ir.find(name).unwrap_or_else(|| panic!("no `{name}` in\n{ir}"));
        let rest = &ir[start..];
        assert!(!rest[..rest.find("\n}\n").unwrap()].contains("returned("), "{name}\n{ir}");
    }
    let lambdas = func(&ir, "lambdas");
    assert!(lambdas.matches("returned(").count() >= 1, "{lambdas}");
    assert!(lambdas.contains(".<lambda>]"), "{lambdas}");
}
