// Pins of today's union conversion and dispatch behaviour, before the
// declared-tags work changes it: each outcome below is what the checker
// does now, not what it should do. A later change that moves one of them
// rewrites the case with the change.

//--- bare_value_into_a_tagged_union
// [union-lift] `Ok Int | Err Str` is std's `Result<Int, Str>`: a bare value lifts
// into the one arm whose payload takes it at an annotated `let` and a
// typed-local assignment, and a call argument says where it lifts.
fn takes_r(r: Result<Int, Str>) [] -> Int { return 1 }

fn at_a_call() [] -> Int {
    //~ error[call-resolve:no-overload]
    return takes_r(3)
}

fn lifts_at_a_let_and_an_assignment() [] -> None {
    let _r: Result<Int, Str> = 3
    let _s: Result<Int, Str> = Err("x")
    _s = 4
    //~ type[Result<Int, Str>]
    type?(_r)
    //~ type[Result<Int, Str>]
    type?(_s)
}

//--- a_tag_over_the_same_tag
// [qual-arm-infer] A provenance qualifier is a flat sorted list:
// `valid(valid(1))` is a `Valid Int`.
provenance qualifier Valid<T> for T
fn valid<T>(value: T) [] -> +Valid T => !value { return value }

fn nested() [] -> None {
    let _o = valid(valid(1))
    //~ type[Valid Int]
    type?(_o)
}

//--- over_a_tagged_union
// [call-over] A union under a provenance qualifier is no subject.
fn g(e: Str) [] -> Int { return 1 }
fn g(e: Bool) [] -> Int { return 2 }

provenance qualifier Bad<T> for T

fn carve(e: Bad (Str | Bool)) [] -> Int {
    //~ error[call-over:no-subjects]
    return g(e) over Str | Bool
}

type StrOrBool = Str | Bool

//--- a_union_into_a_non_union
// [union-convert] [type-union] A union is no value of a non-union type: an
// annotated `let`, a typed-local assignment and a call's argument, generic or
// plain `Int`, fit it only arm by arm and are refused (the local keeps its
// written type, so `println(c)` takes an `Int`).
fn read() [] -> Result<Int, Int> { return Ok(1) }
fn takes(n: Int) [] -> Int { return n }

fn refused() [] -> Int {
    //~ error[type-union:no-whole]
    let n: Int = read()
    let _c: Int = 0
    //~ error[type-union:no-whole]
    _c = read()
    //~ type[Int]
    type?(_c)
    let b = Mut List<Int>()
    //~ error[type-union:no-whole]
    b.add(read())
    //~ error[type-union:no-whole]
    return takes(read()) + n
}

fn the_assigned_local_reads_at_its_type() [use] -> None {
    use StdConsole
    let c: Int = 0
    //~ error[type-union:no-whole]
    c = read()
    println(c)
}

//--- a_rewrap_across_tags_and_a_claim_arm
// [ir-coerce] A union re-wrapped into one whose tags are in another order is
// accepted, and a narrowed `NonEmpty Str` is accepted into the tagged arm that holds
// a `NonEmpty Str` (the run data shows which arms they enter).
type Answer = Yes Int | Other Str
type Swapped = Other Str | Yes Int

fn y_of(b: Bool) [] -> Answer {
    if b { return 1 }
    return "s"
}

fn rewrap() [] -> None {
    let y = y_of(true)
    let _x: Swapped = y
}

type Text = Full NonEmpty Str | Plain Str

fn claim(s: Str) [] -> None => !s {
    if s is NonEmpty {
        let _u: Text = Full s
    }
}

//--- every_kind_of_automatic_dispatch
// [union-refusal] [op-safe-nav] [expr-safe-pipe] [interp-to-str] The checker
// dispatches over a union's arms on its own nowhere: a call by name, an
// implicit fill and an interpolation need `over` (or the union's own `to_str`,
// declared in its body), and a field read, an operator and a `?.` or `?>`
// link ask for narrowing. A fn value over such a union is refused.
struct A { x: Int }
struct B { x: Int }

fn f(a: A) [] -> Int { return 1 }
fn f(b: B) [] -> Int { return 2 }
fn shout(a: A) [] -> Str { return "a" }
fn shout(b: B) [] -> Str { return "b" }
fn show(a: A) [] -> Str { return "A" }
fn show(b: B) [] -> Str { return "B" }
fn show(n: Int) [] -> Str { return "int ${n}" }
fn label<T>(v: T, ?show: (T) -> Str) [] -> Str { return show(v) }
fn to_str(a: A) [] -> Str { return "A${a.x}" }
fn to_str(b: B) [] -> Str { return "B${b.x}" }
fn read(n: Int) [] -> Result<Int, Int> {
    if n > 0 { return Ok(n) }
    return Err(n)
}
fn pick(b: Bool) [] -> Str | Int {
    if b { return "s" }
    return 3
}

fn kinds(u: A | B, m: A | B | None, l: Int | Long) [use] -> None {
    use StdConsole
    let _i = f(u) over *
    //~ type[Int]
    type?(_i)
    //~ error[struct-field-resolve:not-a-struct]
    let _x = u.x
    //~ error[call-resolve:no-overload]
    let _s = l + 1
    //~ error[call-resolve:no-overload]
    let _t = m?.shout()
    //~ error[call-resolve:no-overload]
    let _w = m ?> shout(_)
    let _text = "${u}"
    let _shown = label(u) over *
    let r = read(5)
    //~ error[interp-to-str:no-text]
    let _fit = "${r}"
    let _carved = "${to_str(r) over *}"
    let xs: List<Str | Int> = List(pick(true), pick(false))
    let _list = "${xs}"
    println(r) over *
    let rs: List<Result<Int, Int>> = List(read(1), read(-2))
    //~ error[fn-value-select:no-fit]
    let _m = rs.map(show)
}

type StrOrInt = Str | Int : ToStr<self> by auto
type AOrB = A | B : ToStr<self> by auto
