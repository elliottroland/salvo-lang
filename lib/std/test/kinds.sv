// The test kinds std ships: `plain` (a test with no kind written), `actor`
// and `property`.
//
// A test kind is a `comptime fn` whose first parameter is a `Test`. It is
// stamped at a `test` block that names it, `test property(runs=200) "…"
// (xs: List<Int>) { … }`: the fn's other parameters are the kind's arguments,
// the compiler makes the block's body into a fn of its own, `[test.body]`,
// that the kind runs, and what the kind answers is the test's [Verdict].
//
// A kind lists the powers its body may use as its own effect list (`[use,
// spawn]` lets the body spawn), says which runtime it needs with a `runtime`
// argument (`"threaded"` or `"virtual"`; the runner writes one program per
// runtime), and may take any other arguments, constants with defaults. A test
// can override one with `--arg name=value` on the command line, and the
// manifest's `[test.args]` supplies one the test does not write.
//
// To write your own, copy `plain` below. What a template may read of the
// test: `test.name`, `test.id`, `[test.body]` (the body, called with the
// test's parameters), `[test.config]` (a `TestConfig`), and `[for p in
// test.params]` over its parameters: `p.name`, `[p.type]`, `[p]` for the
// local, `p.type.slots` for a parameter type's qualifier slots.
//
// ```no-check
// // A test that runs its body twice, to see that it can.
// comptime fn twice(test: Test) [use] -> Verdict {
//     [test.body]()
//     return plain_verdict(try { [test.body]() })
// }
// ```
// @compilerrules [test-kind]

import std/test/actor/
import std/test/property/
import std/test/random/
import std/throw/

// A test with no kind written: its body, in the threaded runtime, a failed
// expectation or a trap its failure.
// @compilerrules [test-kind, test-recover, error-trace-test]
comptime fn plain(test: Test, runtime: Str = "threaded") [use] -> Verdict {
    let failure = std/test/trapped_by(() -> {
        let outcome = try {
            [test.body]()
        }
        let trace = ErrorTrace.from(outcome)
        return when outcome {
            is Ok {
                None
            }
            is Err why {
                std/test/with_trace(basic/copy(why.message), trace)
            }
        }
    })
    if failure is Str packed {
        return Failed { message: std/test/failure_message(packed), detail: std/test/failure_trace(packed) }
    }
    return Passed {}
}

// A test that may spawn actors, on the virtual runtime: one thread, a clock
// the scheduler moves when nothing can run, randomness from `seed`. A trap in
// its own frame ends the process, which the runner recovers from in a fresh
// one (an actor test cannot be wrapped in a trap catch, since its body spawns
// and a lambda cannot).
// @compilerrules [test-kind, test-actor, error-trace-test]
comptime fn actor(test: Test, seed: Long = 0, runtime: Str = "virtual") [use, spawn] -> Verdict {
    std/test/actor/begin_actor_test(seed)
    let outcome = try {
        [test.body]()
    }
    let trace = ErrorTrace.from(outcome)
    return when outcome {
        is Ok {
            Passed {}
        }
        is Err why {
            Failed { message: basic/copy(why.message), detail: std/test/trace_lines(trace) }
        }
    }
}

// A property test: its body run over `runs` draws of its parameters, each
// from its type's generator, shrunk to the simplest failure. `seed` pins the
// run; without one, it is derived from the run's seed and the test's id, and
// the report's `re-run:` line names it.
// @compilerrules [test-kind, test-property, error-trace-test]
comptime fn property(test: Test, runs: Int = 100, seed: Long? = None, runtime: Str = "virtual") [use] -> Verdict {
    let pinned = seed ?: std/test/property/derive_seed([test.config], test.id)
    let run = std/test/property/property_run(runs, pinned)
    while std/test/property/next_attempt(run) {
        let rng = std/test/property/attempt_rng(run)
        std/test/property/begin_property_attempt(std/test/random/long(rng))
        [for p in test.params] {
            let [p]: [p.type] = std/test/random/draw_with<[p.type]>(rng, [site]/gen([...for s in p.type.slots] { [s] }))
        }
        let shown: Mut List<Str> = Mut List<Str>()
        if std/test/property/wants_shown(run) {
            [for p in test.params] {
                std/core/list/add(shown, std/test/property/shown_line(p.name, [site]/to_str([p])))
            }
        }
        let failure = std/test/trapped_by_once(() -> {
            let outcome = try {
                [test.body]([...for p in test.params] { [p] })
            }
            let trace = ErrorTrace.from(outcome)
            return when outcome {
                is Ok {
                    None
                }
                is Err why {
                    std/test/with_trace(basic/copy(why.message), trace)
                }
            }
        })
        std/test/property/record(run, failure, std/test/random/draws_of(rng), shown)
    }
    return std/test/property/report_of(run, pinned, test.id)
}
