// [union-narrow-view] A name narrowed to one arm is a view of the arm's payload in the variable: it
// ranks as the payload, `let n = o` copies a scalar payload, writes land in the variable's payload,
// and a narrowed name no payload-typed candidate takes is passed as the whole variable. An arm
// written as a type is opaque: the union's functions rank first.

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
            is Str { "\"${json}\"" }
            is Number { "number" }
            is Null { "null" }
        }
    }
}

fn next_str(text: Str) -> Json.Str {
    return Json.Str text.copy()
}

fn same() [Throw<Failure>] -> None {
    expect_eq(next_str("hello, world!"), "hello, world!")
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

//--- a_narrowed_name_ranks_as_its_payload
type Number = Int | Long | Double

fn f(x: Int) [] -> Str { return "int" }
fn f(x: Number) [] -> Str { return "number" }
fn g(x: Number) [] -> Str { return "g" }
fn h(x: Int) [] -> Str { return "h" }

fn calls(w: Number) [use] -> None {
    use StdConsole()
    let o = w
    if o is Int {
        println(f(o))
        println(g(o))
        println(h(o))
        println(f(o :: Number.Int))
        println(f(o :: Number.*))
    }
}

fn main() [use] {
    use StdConsole()
    calls(3)
}
//= stdout
//= int
//= g
//= h
//= number
//= number

//--- a_scalar_view_is_written_and_copied
type Number = Int | Long | Double

fn main() [use] {
    use StdConsole()
    let o: Number = 3
    if o is Int {
        o++
        let n = o
        o++
        println("${n} ${o}")
    }
    println("${o is Int}")
}
//= stdout
//= 4 5
//= true

//--- a_payload_moves_out_of_an_owned_root
fn consume(s: Str) [] -> Int { return s.size() }

fn run(r: Result<Str, Str>) [] -> Int => !r {
    if r is Ok {
        return consume(r)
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

//--- the_payload_of_a_recursive_arm_is_passed_for_the_name_and_the_arm_for_the_cast
type Expr = Lit Int | Neg Expr

fn eval(e: Expr) [] -> Int => e {
    if e is Neg {
        return 0 - eval(e)
    }
    return e :: -Lit
}

fn depth(e: Expr) [] -> Int => e {
    if e is Neg {
        return 1 + depth(e)
    }
    return 0
}

fn whole(e: Expr) [] -> Int => e {
    if e is Neg {
        return 100 + eval(e :: Expr.Neg)
    }
    return 0
}

fn main() [use] {
    use StdConsole()
    println(eval(Neg(Neg(Lit 5))))
    println(depth(Neg(Neg(Lit 5))))
    println(whole(Neg(Lit 5)))
}
//= stdout
//= 5
//= 2
//= 95

//--- a_write_through_a_union_of_mut_arms_is_seen_after_the_call
struct C canbe Mut { n: Int }
struct D canbe Mut { s: Str }
type U = Mut C | Mut D

fn bump(u: U) [] -> None => u {
    if u is C {
        u.n = u.n + 1
    }
}

fn main() [use] {
    use StdConsole()
    let u: U = Mut C { n: 1 }
    if u is C {
        bump(u)
        u.n = u.n + 10
        println("${u.n}")
    }
}
//= stdout
//= 12

//--- every_slot_of_its_union_takes_the_payload_of_a_recursive_arm
// `e` under `is Neg` is `Expr in e`, the child, wherever an `Expr` is wanted: a return, a typed
// `let`, a field and an element alike.
type Expr = Lit Int | Neg Expr
struct Holder { e: Expr }

fn depth(e: Expr) -> Int => e {
    return when e {
        is Lit { 0 }
        is Neg { 1 + depth(e) }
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
//= 1
//= 111

//--- over_carves_a_view_whose_payload_is_a_named_union
// [union-narrow-view] Under `is Number`, `json` is `Number in json`: `over *` carves `Number`'s arms.
type Json = Str | Number | Null : ToStr<self> {
    fn to_str(json: Json) -> Str {
        return when json {
            is Str { "\"${json}\"" }
            is Number { "${json.to_str() over *}" }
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

//--- a_recursive_view_is_assigned_as_its_payload
type Expr = Lit Int | Neg Expr

fn depth(e: Expr) [] -> Int => e {
    if e is Neg {
        return 1 + depth(e)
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
//= 1
//= 0

//--- a_view_whose_payload_fits_its_union_through_another_arm
// Q93 (b): under `is Count`, `u` is `Int in u`, and `Int` is also an arm of `U`. Only an own-union
// payload is passed as the payload; a payload that fits through another arm takes the arm, so the
// value keeps its `Count` tag.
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
// A written arm type with a generic payload reaches the union's functions, a narrowed view the
// payload's, by a call and by an implicit.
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
