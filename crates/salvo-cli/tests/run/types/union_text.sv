// [interp-to-str] [interp-union] An interpolated part is the call
// `to_str(part)`, and an implicit `?to_str` is that call as a value: a union
// no `to_str` takes whole is dispatched over its arms, each arm's `to_str`
// chosen as a call on that arm would choose it. A named union's own
// `to_str` takes it whole, so it wins.

//--- a_union_prints_arm_by_arm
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
    if o !is None {
        println("${o}")
    }
}

type StrOrInt = Str | Int
type POrInt = P | Int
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
// [union-arm-home], and it wins over the arms' own. A union of other arms
// (`"a" | Int`) prints arm by arm.
struct Circle { r: Int }
struct Square { side: Int }

fn to_str(c: Circle) [] -> Str => c {
    return "circle"
}

fn to_str(q: Square) [] -> Str => q {
    return "square"
}

type Shape = Circle | Square

fn to_str(s: Shape) [] -> Str => s {
    return "shape"
}

fn code(b: Bool) [] -> "a" | Bool {
    if b { return "a" }
    return false
}

fn main() [use] {
    use StdConsole()
    let s: Shape = Circle { r: 3 }
    println(s)
    println("${s}")
    println("${code(true)} ${code(false)}")
    println(code(false)) over *
    let c: "a" | Int = 4
    println("${c}")
}
//= stdout
//= shape
//= shape
//= a false
//= false
//= 4

//--- a_mixed_value_prints
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn main() [use] {
    use StdConsole()
    let xs = List("ada", "bo")
    let computed = get(xs, 7) ?: label(size(xs))
    println(computed) over *
    println("[${computed}]")
    let view = get(xs, 0) ?: label(1)
    println("[${view}]")
    println(view) over *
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

type StrOrInt = Str | Int
//= stdout
//= 9 and 9
//= 9
//= tag 1
//= (tag 1)
//= 2
//= (2)

// [interp-union] An `assert!` subject's text is built like an interpolated
// part: a union nested in the value is shown arm by arm.
//--- an_assert_text_of_a_nested_union_is_built_per_arm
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

type StrOrInt = Str | Int
//= trap [s, 3] is not Short at main:
//= stdout
//= before
