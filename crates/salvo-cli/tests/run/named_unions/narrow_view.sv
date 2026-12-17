// [union-arm-reading] [binder-projection] A name narrowed to one arm is that arm, the same type as
// the arm written: it ranks as the union's, it is passed whole wherever its union is wanted, and its
// payload is reached by a binder (`is Neg child`, `let Neg child = e`). An arm written as a type is
// the same.

//--- a_written_arm_is_the_unions_for_an_implicit_eq
import std.test
import std.throw

type Json = Object Map<Str, Json> | Str | Number | Null : Eq<self>, ToStr<self> {
    fn eq(a: Json, b: Json) -> Bool {
        return eq(a, b) over * else { false }
    }
    fn to_str(json: Json) -> Str {
        return when json {
            is Object { "object" }
            is Str s { "\"${s}\"" }
            is Number { "number" }
            is Null { "null" }
        }
    }
}

fn next_str(text: Str) -> Json.Str {
    return Json.Str text.copy()
}

fn same() [Throw<Failure>] -> None {
    let Str s = next_str("hello, world!")
    expect_eq(s, "hello, world!")
}

fn main() [use] {
    use StdConsole()
    let r = try { same() }
    println(r is Ok)
    let j: Json = "x"
    println(j.to_str())
}
//= stdout
//= true
//= "x"

//--- a_narrowed_name_ranks_as_its_union
type Number = Int | Long | Double

fn f(x: Int) [] -> Str { return "int" }
fn f(x: Number) [] -> Str { return "number" }
fn g(x: Number) [] -> Str { return "g" }
fn h(x: Int) [] -> Str { return "h" }

fn calls(w: Number) [use] -> None {
    use StdConsole()
    let o = w
    if o is Int i {
        println(f(o))
        println(g(o))
        println(h(i))
        println(f(i))
    }
}

fn main() [use] {
    use StdConsole()
    calls(3)
}
//= stdout
//= number
//= g
//= h
//= int

//--- a_scalar_binder_is_a_copy_and_the_local_is_assigned
type Number = Int | Long | Double

fn main() [use] {
    use StdConsole()
    let o: Number = 3
    if o is Int n {
        o = n + 1
        let m = n
        println("${m} ${n}")
    }
    if o is Int k {
        println("${k}")
    }
    println("${o is Int}")
}
//= stdout
//= 3 3
//= 4
//= true

//--- a_payload_moves_out_of_an_owned_root
fn consume(s: Str) [] -> Int { return s.size() }

fn run(r: Result<Str, Str>) [] -> Int => !r {
    if r is Ok s {
        return consume(s)
    }
    return 0
}

fn main() [use] {
    use StdConsole()
    println(run(Ok "abc"))
    println(run(Err "abc"))
}
//= stdout
//= 3
//= 0

//--- the_whole_arm_is_passed
// [union-arm-reading] Under `is Neg`, `e` is the `Neg` arm: `show(e)` gets the whole `Neg`, the
// child is the binder's.
type Expr = Lit Int | Neg Expr

fn show(e: Expr) [] -> Str => e {
    return when e {
        is Lit n { "${n}" }
        is Neg c { "-(${show(c)})" }
    }
}

fn eval(e: Expr) [] -> Int => e {
    if e is Neg child {
        return 0 - eval(child)
    }
    let Lit n = e
    return n
}

fn whole(e: Expr) [] -> Str => e {
    if e is Neg {
        return show(e)
    }
    return "lit"
}

fn main() [use] {
    use StdConsole()
    println(eval(Neg(Neg(Lit 5))))
    println(whole(Neg(Lit 5)))
}
//= stdout
//= 5
//= -(5)

//--- a_write_through_a_union_of_mut_arms_is_seen_after_the_call
struct C canbe Mut { n: Int }
struct D canbe Mut { s: Str }
type U = Mut C | Mut D

fn bump(u: U) [] -> None => u {
    if u is C c {
        c.n = c.n + 1
    }
}

fn main() [use] {
    use StdConsole()
    let u: U = Mut C { n: 1 }
    if u is C {
        bump(u)
        let C c = u
        c.n = c.n + 10
        println("${c.n}")
    }
}
//= stdout
//= 12

//--- every_slot_of_its_union_takes_the_arm_whole
// `e` under `is Neg` is the `Neg` arm wherever an `Expr` is wanted: a return, a typed `let`, a field
// and an element alike.
type Expr = Lit Int | Neg Expr
struct Holder { e: Expr }

fn depth(e: Expr) -> Int => e {
    return when e {
        is Lit { 0 }
        is Neg c { 1 + depth(c) }
    }
}

fn inner(e: Expr) -> Expr => !e {
    if e is Neg {
        return e
    }
    return e
}

fn slots(e: Expr) -> Int => !e {
    if e is Neg {
        let z: Expr = copy(e)
        let h = Holder { e: copy(e) }
        let xs = List<Expr>(copy(e))
        return depth(z) * 100 + depth(h.e) * 10 + xs.size()
    }
    return 0
}

fn main() [use] {
    use StdConsole()
    println(depth(inner(Neg(Neg(Lit 1)))))
    println(slots(Neg(Neg(Lit 1))))
}
//= stdout
//= 2
//= 221

//--- over_carves_the_payload_of_a_binder
// `over *` on the binder of `Number` carves `Number`'s arms.
type Json = Str | Number | Null : ToStr<self> {
    fn to_str(json: Json) -> Str {
        return when json {
            is Str s { "\"${s}\"" }
            is Number n { "${n.to_str() over *}" }
            is Null { "null" }
        }
    }
}

fn main() [use] {
    use StdConsole()
    let j: Json = 3
    let k: Json = 2.5
    let s: Json = "x"
    let n: Json = Null
    println("${j.to_str()} ${k.to_str()} ${s.to_str()} ${n.to_str()}")
}
//= stdout
//= 3 2.5 "x" null

//--- a_picked_scalar_is_a_copy
fn half(n: Int) [] -> Result<Int, Str> {
    if n % 2 == 0 {
        return Ok(n / 2)
    }
    return Err "odd"
}

fn bumped(n: Int) [] -> Int {
    let v = half(n) ?: return 0
    v++
    return v
}

fn main() [use] {
    use StdConsole()
    println(bumped(4))
    println(bumped(3))
}
//= stdout
//= 3
//= 0

//--- a_narrowed_arm_is_assigned_whole
type Expr = Lit Int | Neg Expr

fn depth(e: Expr) [] -> Int => e {
    if e is Neg c {
        return 1 + depth(c)
    }
    return 0
}

fn peel(e: Expr) [] -> Expr => !e {
    let w: Expr = Lit 0
    if e is Neg {
        w = e
    }
    return w
}

fn main() [use] {
    use StdConsole()
    println(depth(peel(Neg(Neg(Lit 1)))))
    println(depth(peel(Lit 1)))
}
//= stdout
//= 2
//= 0

//--- a_narrowed_arm_keeps_its_tag_where_another_arm_holds_its_payload_type
// Under `is Count`, `u` is `U.Count`, and `Int` is also an arm of `U`: the arm is passed whole, so
// the value keeps its `Count` tag.
type U = Int | Count Int

fn label(u: U) [] -> Str {
    if u is Count {
        return "count"
    }
    return "int"
}

fn via(u: U) [] -> Str => u {
    if u is Count {
        return label(u)
    }
    return "other"
}

fn back(u: U) [] -> U => !u {
    if u is Count {
        return u
    }
    return u
}

fn main() [use] {
    use StdConsole()
    println(via(Count 5))
    println(label(back(Count 5)))
}
//= stdout
//= count
//= count

//--- an_implicit_and_a_call_pick_the_same_function_for_an_arm
// A written arm and a narrowed one reach the union's functions, by a call and by an implicit.
type J = Num Int | Obj Map<Str, J> {
    fn to_str(j: J) -> Str { return "J" }
}

fn obj() [] -> J.Obj { return Obj Map("a": Num 1) }

fn show<T>(a: T, ?to_str: (T) -> Str) [] -> Str { return to_str(a) }

fn narrowed(j: J) [] -> Bool {
    if j is Obj {
        return show(j) == to_str(j)
    }
    return false
}

fn main() [use] {
    use StdConsole()
    let x = obj()
    println(to_str(x))
    println(show(x))
    println(narrowed(obj()))
}
//= stdout
//= J
//= J
//= true

//--- a_chain_test_narrows_the_name_to_the_outer_arm
type Verdict<T> = Good T | Bad T

fn whole(r: Verdict<Verdict<Int>>) [] -> Str {
    return when r {
        is Good { "good" }
        is Bad { "bad" }
    }
}

fn chain(r: Verdict<Verdict<Int>>) [] -> Str {
    if r is Good Bad b {
        return "inner ${b} in ${whole(r)}"
    }
    return "other ${whole(r)}"
}

fn main() [use] {
    use StdConsole()
    let a: Verdict<Verdict<Int>> = Good Bad 3
    let b: Verdict<Verdict<Int>> = Good Good 4
    let c: Verdict<Verdict<Int>> = Bad Good 5
    println(chain(a))
    println(chain(b))
    println(chain(c))
}
//= stdout
//= inner 3 in good
//= other good
//= other bad

//--- a_when_binder_over_a_borrowed_union_binds_the_payload
fn show(r: Result<Result<Int, Str>, Str>) [] -> Str {
    if r is Ok inner {
        return when inner {
            is Ok v { "int ${v}" }
            is Err e { "str ${e}" }
        }
    }
    return "outer"
}

fn main() [use] {
    use StdConsole()
    let one: Result<Int, Str> = Ok(1)
    let bad: Result<Int, Str> = Err("x")
    let a: Result<Result<Int, Str>, Str> = Ok(one)
    let b: Result<Result<Int, Str>, Str> = Ok(bad)
    let c: Result<Result<Int, Str>, Str> = Err("y")
    println(show(a))
    println(show(b))
    println(show(c))
}
//= stdout
//= int 1
//= str x
//= outer

//--- a_binderless_chain_test_leaves_the_name_the_outer_arm
type Verdict<T> = Good T | Bad T

fn whole(r: Verdict<Verdict<Int>>) [] -> Str {
    return when r {
        is Good { "good" }
        is Bad { "bad" }
    }
}

fn arm(g: Verdict<Verdict<Int>>.Good) [] -> Str {
    return "arm"
}

fn chain(r: Verdict<Verdict<Int>>) [] -> Str {
    if r is Good Bad {
        return "${whole(r)} ${arm(r)}"
    }
    return "other ${whole(r)}"
}

fn main() [use] {
    use StdConsole()
    let a: Verdict<Verdict<Int>> = Good Bad 3
    let b: Verdict<Verdict<Int>> = Good Good 4
    let c: Verdict<Verdict<Int>> = Bad Good 5
    println(chain(a))
    println(chain(b))
    println(chain(c))
}
//= stdout
//= good arm
//= other good
//= other bad

//--- a_binder_of_an_arm_beside_literal_arms
type Cmd = "go" | "stop" | Move Int

fn f(c: Cmd) [] -> Int {
    if c is Move m {
        return m + 1
    }
    if c is "go" {
        return 100
    }
    return 0
}

fn show(c: Cmd) [] -> Str {
    if c is Move m {
        return "move ${m}"
    }
    if c is "go" {
        return "go"
    }
    return "stop"
}

fn pick(x: Cmd) [] -> Str { return "cmd" }
fn pick(x: Int) [] -> Str { return "int" }

fn whole(c: Cmd) [] -> Str => !c {
    if c is Move {
        let back: Cmd = c
        return "${show(c)} ${pick(c)} ${show(back)}"
    }
    return show(c)
}

fn main() [use] {
    use StdConsole()
    let a: Cmd = Move 4
    let b: Cmd = "go"
    let c: Cmd = "stop"
    println(f(a))
    println(f(b))
    println(f(c))
    println(whole(a))
    println(whole(b))
}
//= stdout
//= 5
//= 100
//= 0
//= move 4 cmd move 4
//= go

//--- a_copy_payload_of_a_picks_rest_leaves_the_subject
fn code(n: Int) [] -> Int {
    return n * 2
}

fn pick(r: Result<Str, Int>) [] -> Str {
    let s = r ?: "code ${code(_)}"
    return when r {
        is Ok v { "${s} ok ${v}" }
        is Err e { "${s} err ${e}" }
    }
}

fn main() [use] {
    use StdConsole()
    let a: Result<Str, Int> = Err(3)
    let b: Result<Str, Int> = Ok("x")
    println(pick(a))
    println(pick(b))
}
//= stdout
//= code 6 err 3
//= x ok x
