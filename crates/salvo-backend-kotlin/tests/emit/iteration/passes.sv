// Passes: how a `for` drives a hand-written pass, the protocol's own types,
// and the union wrappers a pass's elements and implicits render to.

//--- a_pass_lowers_to_a_guarded_while_loop
// Kotlin has no pattern-matching loop condition, so the driving loop is
// `while (true)` plus a guard. The arm is spelled with its *real* type
// arguments where it can be (a non-generic `next`), which is what keeps the
// element read free of an unchecked cast — a warning in code the user cannot
// edit.
// [iter-protocol] A hand-written **pass** driven by `for` (`PASS_DEMO` in
// codegen_tests.rs). `zip` is the point — it reads two sources at once,
// which `yield` cannot express.
struct Zip : Next<self, (Str, Int)> canbe Mut {
    left: List<Str>,
    right: List<Int>,
    at: Int
}

fn Zip.next(z: Mut Zip) -> (Str, Int)? => z: Mut {
    let l = get(z.left, z.at)
    let r = get(z.right, z.at)
    if l is Str l_str && r is Int {
        z.at = z.at + 1
        // `get` hands back borrows [copy-opt-in]: building a tuple *stores*
        // the element, so the copy is written where it happens.
        return (copy(l_str), r)
    }
    return None
}

fn zip(left: List<Str>, right: List<Int>) -> Zip => !left, !right {
    return Zip { left: left, right: right, at: 0 }
}

struct Countdown : Next<self, Int> canbe Mut {
    at: Int
}

fn Countdown.next(c: Mut Countdown) -> Int? => c: Mut {
    if c.at <= 0 {
        return None
    }
    let v = copy(c.at)
    c.at = c.at - 1
    return v
}

fn countdown(from: Int) -> Countdown {
    return Countdown { at: from }
}

fn main() [use] {
    use StdConsole()
    //~ emits: : Countdown = salvo.main.countdown(3)
    //~ emits: : Int? = salvo.main.Countdown_next(
    // [ir-loop] The pass is driven by one `while (true)` testing whether the
    // step answered an element; `None` breaks [iter-option].
    //~ emits: (__step__4_ != null) ->
    //~ emits: else -> {
    //~|                 break
    for n in countdown(3) {
        println("n ${n}")
    }
    let names = List("ada", "grace", "alan")
    let ages = List(36, 45)
    for pair in zip(names, ages) {
        println("${pair.0} is ${pair.1}")
    }
    println("done")
}

//--- a_fieldless_struct_is_a_plain_class
// [kt-struct-empty] A fieldless struct is a plain class, not a data class:
// Kotlin requires a data class to have at least one primary-constructor
// parameter.
//~ emits: class Marker
//~ !emits: data class Marker
struct Marker {}

struct Zip : Next<self, (Str, Int)> canbe Mut {
    left: List<Str>,
    right: List<Int>,
    at: Int
}

fn Zip.next(z: Mut Zip) -> (Str, Int)? => z: Mut {
    let l = get(z.left, z.at)
    let r = get(z.right, z.at)
    if l is Str l_str && r is Int {
        z.at = z.at + 1
        return (copy(l_str), r)
    }
    return None
}

fn zip(left: List<Str>, right: List<Int>) -> Zip => !left, !right {
    return Zip { left: left, right: right, at: 0 }
}

struct Countdown : Next<self, Int> canbe Mut {
    at: Int
}

fn Countdown.next(c: Mut Countdown) -> Int? => c: Mut {
    if c.at <= 0 {
        return None
    }
    let v = copy(c.at)
    c.at = c.at - 1
    return v
}

fn countdown(from: Int) -> Countdown {
    return Countdown { at: from }
}

fn main() [use] {
    use StdConsole()
    let _m = Marker {}
    for n in countdown(3) {
        println("n ${n}")
    }
    let names = List("ada", "grace", "alan")
    let ages = List(36, 45)
    for pair in zip(names, ages) {
        println("${pair.0} is ${pair.1}")
    }
    println("done")
}

//--- a_fallible_pass_answers_a_result_element
// [iter-protocol] [throw] A **fallible** pass (`FALLIBLE_PASS_DEMO` in
// codegen_tests.rs): the producer yields a result and the *consumer* throws.
// This is the answer to "does the protocol need `Throw` support" — it does
// not, so `next` answers `T?` and a `yield` fn never has to declare an effect
// it cannot perform while suspended. The element is a union itself, answered
// as the optional's payload, as it is [iter-option].
import std/throw/

struct Reader : Next<self, Result<Str, Str>> canbe Mut {
    lines: List<Str>,
    at: Int
}

fn next(r: Mut Reader) -> (Result<Str, Str>)? => r: Mut {
    let line = get(r.lines, r.at)
    if line is Str line_str {
        r.at = r.at + 1
        if line_str == "boom" {
            let bad: Result<Str, Str> = Err("bad line at ${r.at}")
            //~ emits: return bad
            return bad
        }
        // The element is a borrow [copy-opt-in]; wrapping it in a result
        // stores it, so the copy is explicit.
        let good: Result<Str, Str> = Ok(copy(line_str))
        return good
    }
    return None
}

fn reader(lines: List<Str>) -> Reader => !lines {
    return Reader { lines: lines, at: 0 }
}

fn read_all(lines: List<Str>) [Throw<Str>, Console] -> Int
=> !lines {
    let count = 0
    for outcome in reader(lines) {
        when outcome {
            is Ok outcome_ok {
                println("line ${outcome_ok}")
                count = count + 1
            }
            is Err outcome_err {
                return throw("stopped: ${outcome_err}")
            }
        }
    }
    return count
}

fn main() [use] {
    use StdConsole()
    let good = try { read_all(List("alpha", "beta")) }
    when good {
        is Ok good_ok { println("read ${good_ok}") }
        is Err good_err { println("failed: ${good_err}") }
    }
    let bad = try { read_all(List("alpha", "boom", "gamma")) }
    when bad {
        is Ok bad_ok { println("read ${bad_ok}") }
        is Err bad_err { println("failed: ${bad_err}") }
    }
}

//--- a_raw_pass_is_driven_in_place_with_no_finally
// [iter-drive-in-place] [linear-group] No implicit discharge sites
// (user decision 2026-09-12): no finally splice — the program's own
// `close(lines)` is the discharge, an ordinary call.
// (`RAW_CLOSE_DEMO` in codegen_tests.rs.)
//~ !emits: } finally {
//~ !emits: __loop1_pass
linear struct Ticks : Next<self, Int> canbe Mut {
    at: Int
}

fn next(l: Mut Ticks) -> Int? => l: Mut {
    if l.at <= 0 {
        return None
    }
    let v = copy(l.at)
    l.at = l.at - 1
    return v
}

fn close(l: Ticks) [Console] -> None => !l {
    println("closed")
}

fn drained() [Console] -> None {
    let lines = Mut Ticks { at: 2 }
    for n in lines {
        println("n ${n}")
    }
    // Plain: the program's module declares one `close` [fn-emit-name].
    //~ emits: close(console_, lines)
    close(lines)
    println("after drain")
}

fn abandoned() [Console] -> None {
    let lines = Mut Ticks { at: 5 }
    for n in lines {
        println("m ${n}")
        break
    }
    close(lines)
    println("after break")
}

fn main() [use] {
    use StdConsole()
    drained()
    abandoned()
}

//--- a_union_returning_implicit_renders_the_wrapper_type
// The spread position renders as a Kotlin function type whose result is the
// union *wrapper*, not the Salvo text.
// (`YIELD_SPREAD_DEMO` in codegen_tests.rs.)
struct Slice<T>(r) : Next<self, T in r> canbe Mut {
    items: List<T> in r,
    at: Int
}

fn slice_of<T>(items: List<T>) -> Mut Slice<T>(items) => items {
    return Mut Slice<T> { items: items, at: 0 }
}

fn next<T>(p: Mut Slice<T>(?r)) -> (T in p)? => p: Mut {
    let e = get(p.items, p.at)
    if e is None {
        return None
    }
    p.at = p.at + 1
    return e
}

//~ emits: next: (It) -> T?
fn map2<It, T, U>(it: Mut It(?i), mapper: (T) -> U, ?Next<It, T>) -> Mut List<U> => it: Mut, mapper {
    let out = Mut List<U>()
    let going = true
    while going {
        let step = next(it)
        when step {
            is Some step_some {
                add(out, mapper(step_some))
            }
            is None {
                going = false
            }
        }
    }
    return out
}

fn double(n: Int) -> Int {
    return n * 2
}

fn main() [use] {
    use StdConsole()
    let xs = List(1, 2, 3)
    let doubled = map2(slice_of(xs), double)
    for d in doubled {
        println("d ${d}")
    }
}

//--- the_combinator_surface
// [seq-into] The combinator surface — same source and stdout as the Rust
// backend's `rustc_compiles_and_runs_the_combinator_surface`, which is the
// parity claim for the eager/into pair. The lazy pair went with the
// 2026-09-10 removal, so the generic bodies are reached by handing a pass in
// explicitly. (`SEQ_SURFACE_DEMO` in codegen_tests.rs.)
// The generic body drives its subject through the `next` the call site
// resolved, which arrives as an ordinary function parameter — no trait, no
// bound [implicit-group].
fn double(n: Int) -> Int {
    return n * 2
}

fn is_even(n: Int) -> Bool {
    return n % 2 == 0
}

fn main() [use] -> None {
    use StdConsole()
    let xs = List(1, 2, 3, 4)
    let doubled = map(xs, double)
    println("eager ${doubled.size()}")
    //~ emits(std/core/seq.kt): next: (It) -> T?
    let generic = map(iter(copy(xs)), double)
    println("generic ${generic.size()}")
    let snapshot = copy(xs)
    let kept = filter(iter(snapshot), is_even)
    println("kept ${kept.size()}")
    let out = map_to(Mut List<Int>(), iter(copy(xs)), double)
    println("sink ${out.size()}")
    let chained = filter_to(map_to(Mut List<Int>(), iter(copy(xs)), double), iter(xs), is_even)
    println("chained ${chained.size()}")
}
