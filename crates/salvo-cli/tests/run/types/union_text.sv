// [interp-to-str] [union-derive] An interpolated part is the call
// `to_str(part)`, and an implicit `?to_str` is that call as a value. A
// union's `to_str` is the one its body declares (`: ToStr<self> by auto`
// prints the arm it holds, by that arm's own `to_str`); nothing prints a
// union arm by arm unless the call says so with `over`.

//--- a_union_prints_by_its_declared_text
struct P { x: Int }

fn to_str(p: P) [] -> Str => p {
    return "P(${p.x})"
}

fn pick(b: Bool) [] -> Str | Int {
    if b { return "s" }
    return 3
}

fn show<T>(x: T, ?to_str: (x: T) -> Str) [] -> Str => x, to_str {
    return "<${x}>"
}

fn maybe(b: Bool) [] -> (P | Int)? {
    if b { return None }
    return P { x: 5 }
}

fn main() [use] {
    use StdConsole()
    let u = pick(true)
    let v = pick(false)
    println("${u} ${v}")
    println(u) over *
    println(v) over *
    let w: P | Int = P { x: 2 }
    println("${w}")
    println(w) over *
    let xs: List<Str | Int> = List(pick(false), pick(true))
    let text = "${xs}"
    println(text)
    println("${xs}")
    println(show(u) over *)
    println(show(w) over *)
    let o = maybe(false)
    if o is Some o_some {
        println("${o_some}")
    }
}

type StrOrInt = Str | Int : ToStr<self> by auto/
type POrInt = P | Int : ToStr<self> by auto/
//= stdout
//= s 3
//= s
//= 3
//= P(2)
//= P(2)
//= [3, s]
//= [3, s]
//= <s>
//= <P(2)>
//= P(5)

//--- a_named_union_s_own_to_str_wins
// Its arms are this file's own, so the union may have a `to_str`
// [union-arm-home], and it wins over the arms' own. A union with
// no `to_str` of its own (`Coded`) prints per arm only through `over`.
struct Circle { r: Int }
struct Square { side: Int }

fn Circle.to_str(c: Circle) [] -> Str => c {
    return "circle"
}

fn Square.to_str(q: Square) [] -> Str => q {
    return "square"
}

type Shape = Circle | Square

fn Shape.to_str(s: Shape) [] -> Str => s {
    return "shape"
}

type Code = "a" | Bool
type Coded = "a" | Int

fn code(b: Bool) [] -> Code {
    if b { return "a" }
    return false
}

fn main() [use] {
    use StdConsole()
    let s: Shape = Circle { r: 3 }
    println(s)
    println("${s}")
    println("${to_str(code(true)) over *} ${to_str(code(false)) over *}")
    println(code(false)) over *
    let c: Coded = 4
    println("${to_str(c) over *}")
}
//= stdout
//= shape
//= shape
//= a false
//= false
//= 4

//--- a_mixed_value_prints
// [proj-mixed] A value borrowed on one path and owned on another (`Str in
// (xs | None)`) is a `Str`: it prints as one.
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn main() [use] {
    use StdConsole()
    let xs = List("ada", "bo")
    let computed = get(xs, 7) ?: label(size(xs))
    println(computed)
    println("[${computed}]")
    let view = get(xs, 0) ?: label(1)
    println("[${view}]")
    println(view)
}
//= stdout
//= #2
//= [#2]
//= [ada]
//= ada

//--- a_field_and_a_forwarded_arm_print
struct Holder { u: Str | Int }
type Either<T, S> = Left T | Right S

fn both<T>(x: Either<T, Int>, ?to_str: (x: T) -> Str) [Console] -> None => x, to_str {
    when x {
        is Left t {
            println(to_str(t))
            println("(${to_str(t)})")
        }
        is Right k {
            println(k)
            println("(${k})")
        }
    }
}

struct Tag { n: Int }

fn to_str(t: Tag) [] -> Str => t {
    return "tag ${t.n}"
}

fn main() [use] {
    use StdConsole()
    let h = Holder { u: 9 }
    println("${h.u} and ${h.u}")
    println(h.u) over *
    let t: Either<Tag, Int> = Left(Tag { n: 1 })
    both(t)
    let i: Either<Tag, Int> = Right(2)
    both(i)
}

type StrOrInt = Str | Int : ToStr<self> by auto/
//= stdout
//= 9 and 9
//= 9
//= tag 1
//= (tag 1)
//= 2
//= (2)

// [interp-to-str] An `assert!` subject's text is built like an interpolated
// part: a union nested in the value is shown by its declared text.
//--- an_assert_text_of_a_nested_union_shows_its_declared_text
qualifier Short for List<Str | Int> {
    fn qualifies(xs: List<Str | Int>) -> Bool {
        return size(xs) < 2
    }
}

fn pick(b: Bool) [] -> Str | Int {
    if b { return "s" }
    return 3
}

fn main() [use] {
    use StdConsole()
    let xs: List<Str | Int> = List(pick(true), pick(false))
    println("before")
    assert!(xs is Short)
    println("after")
}

type StrOrInt = Str | Int : ToStr<self> by auto/
//= trap [s, 3] is not Short at main:
//= stdout
//= before

// [interp-to-str] std's `Number` declares its `to_str` (and `eq`) in its body,
// so a number of any of the four types prints and compares.
//--- std_s_number_prints_by_the_to_str_its_body_declares
fn main() [use] {
    use StdConsole()
    let o: Number = 2.5
    let i: Number = 3
    println("${o} ${i}")
    println(o)
    let xs: List<Number> = List<Number>(1, 2L, 0.5)
    println("${xs}")
    println(o == i)
}
//= stdout
//= 2.5 3
//= 2.5
//= [1, 2, 0.5]
//= false

//--- result_prints
// std's `Result` declares a generic `to_str`: a result prints its arm's payload, and a list of
// results each one's. A name narrowed to `Ok` is still a `Result`, read as its payload where
// only the payload fits (`a + 1`); its text is the payload's either way, written `a :: -Ok`.
fn half(n: Int) [] -> Result<Int, Str> {
    if n % 2 != 0 {
        return Err "odd ${n}"
    }
    return Ok(n / 2)
}

fn main() [use] -> None {
    use StdConsole()
    let a = half(4)
    let b = half(3)
    println("${a} ${b}")
    let rs: List<Result<Int, Str>> = List(half(8), half(5))
    println("${rs}")
    if a is Ok a_ok {
        println("${a_ok + 1} ${a_ok} ${a}")
    }
}
//= stdout
//= 2 odd 3
//= [4, odd 5]
//= 3 2 2
