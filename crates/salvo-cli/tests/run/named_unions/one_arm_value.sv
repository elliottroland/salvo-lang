// [union-arm-reading] [union-subset] A value written as one arm of a named union is that union at
// run time: built by wrapping the payload, passed whole where the union (or the arm) is wanted, and
// its payload reached by a binder (`let Ok n = r`).
//
// Compile-and-run data ([test-run-data]).

//--- a_parameter_a_field_and_a_result_of_one_arm
struct Held { r: Result<Int, Str>.Ok }

fn ok_of(n: Int) [] -> Result<Int, Str>.Ok {
    return n
}

fn twice(r: Result<Int, Str>.Ok) [] -> Int {
    let Ok n = r
    return n * 2
}

fn whole(r: Result<Int, Str>) [] -> Str {
    return when r {
        is Ok n { "ok ${n}" }
        is Err e { "err ${e}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let r = ok_of(4)
    let h = Held { r: ok_of(5) }
    println("${twice(r)} ${twice(h.r)} ${twice(6)}")
    println("${whole(r)} ${whole(h.r)}")
    let Ok back = h.r
    println("${back + 1}")
}
//= stdout
//= 8 10 12
//= ok 4 ok 5
//= 6

//--- lists_of_one_arm_values
// A list of one arm holds its union's values; each element's payload is its binder's.
type Text = Plain Str | Rich List<Str>

fn plains(xs: List<Text.Plain>) [] -> Str {
    let out = ""
    for x in xs {
        let Plain p = x
        out = "${out}[${p}]"
    }
    return out
}

fn oks(rs: List<Result<Int, Str>.Ok>) [] -> Int {
    let total = 0
    for r in rs {
        let Ok n = r
        total = total + n
    }
    return total
}

fn main() [use] -> None {
    use StdConsole()
    let a: Text.Plain = Plain "a"
    let b: Text.Plain = Plain "b"
    let ps: List<Text.Plain> = List(a, b)
    let one: Result<Int, Str>.Ok = 1
    let two: Result<Int, Str>.Ok = 2
    let three: Result<Int, Str>.Ok = 3
    let rs: List<Result<Int, Str>.Ok> = List(one, two, three)
    println("${plains(ps)} ${oks(rs)} ${size(ps)} ${size(rs)}")
}
//= stdout
//= [a][b] 6 2 3

//--- every_reader_of_a_held_arm_reads_its_binder
struct P { x: Int }
type Shape = Dot P | Line (Int, Int) | Many List<Int>

fn dot(s: Shape.Dot) [] -> Int {
    let Dot p = s
    return p.x * 10
}

fn line(l: Shape.Line) [] -> Int {
    let Line t = l
    let (a, b) = t
    return t.0 + a + b
}

fn many(m: Shape.Many) [] -> Int {
    let Many xs = m
    let total = 0
    for i in xs {
        total = total + i
    }
    return total + size(xs)
}

fn main() [use] -> None {
    use StdConsole()
    println("${dot(P { x: 2 })} ${line((1, 2))} ${many(List(4, 5))}")
}
//= stdout
//= 20 4 11

//--- a_held_fn_value_is_called_through_its_binder
// BACKENDS: kotlin
// Rust builds a union's fn arm from a bare closure where the enum holds an `Arc<dyn Fn>` (ROADMAP).
type Shape = Fns ((Int) -> Int) | Other Str

fn inc(n: Int) [] -> Int {
    return n + 1
}

fn call(f: Shape.Fns) [] -> Int {
    let Fns g = f
    return g(3)
}

fn main() [use] -> None {
    use StdConsole()
    let f: (Int) -> Int = inc
    println("${call(f)}")
}
//= stdout
//= 4

//--- a_write_through_a_mut_arm_reaches_the_caller
struct Counter canbe Mut { n: Int }
type Slot = Busy (Mut Counter) | Spare Str

fn bump(c: Mut Counter) [] -> None => c: Mut {
    c.n = c.n + 1
}

fn bump_arm(s: Slot.Busy) [] -> None {
    let Busy c = s
    bump(c)
    c.n = c.n + 10
}

fn make(busy: Bool) [] -> Slot {
    if busy {
        return Busy(Mut Counter { n: 1 })
    }
    return Spare "x"
}

fn main() [use] -> None {
    use StdConsole()
    let s = make(true)
    when s {
        is Busy {
            bump_arm(s)
            let Busy c = s
            bump(c)
            c.n = c.n + 100
            println("${c.n}")
        }
        is Spare { println("spare") }
    }
    if s is Busy c {
        println("${c.n}")
    }
}
//= stdout
//= 113
//= 113

//--- over_and_when_on_one_arm_values
type Num = I Int | L Long
type Wide = Good Num | Bad Str

fn Num.I.show(n: Num.I) [] -> Str {
    let I i = n
    return "int ${i}"
}

fn Long.show(n: Long) [] -> Str {
    return "long ${n}"
}

fn either(n: Num) [] -> Str {
    return show(n) over *
}

fn good(w: Wide.Good) [] -> Str {
    let Good n = w
    return when n {
        is I { "i" }
        is L { "l" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let i: Num = I 3
    let l: Num = L 4L
    println("${either(I 1)} ${either(L 2L)} ${good(Good(i))} ${good(Good(l))}")
}
//= stdout
//= int 1 long 2 i l

//--- a_recursive_arm_held_as_its_union
type Expr = Lit Int | Neg Expr

fn eval(e: Expr) [] -> Int {
    return when e {
        is Lit child { child }
        is Neg child { 0 - eval(child) }
    }
}

fn negated(n: Expr.Neg) [] -> Int {
    let Neg child = n
    return 100 * eval(n) + eval(child)
}

fn main() [use] -> None {
    use StdConsole()
    let two: Expr = Lit(2)
    println("${negated(Neg(two))}")
}
//= stdout
//= -198

//--- subsets_of_a_union_of_three_arguments
// `R<Int, Str, Bool>.(Ok | Err)` and the generic `R<Int, Str, C>.(Ok | Err)` hold the union's
// values, and one arm of it (`.Other`) does too.
type R<T, E, C> = Ok T | Err E | Other C

fn two_arms(x: R<Int, Str, Bool>.(Ok | Err)) [] -> Str {
    return when x {
        is Ok n { "ok ${n}" }
        is Err e { "err ${e}" }
    }
}

fn declared<C>(x: R<Int, Str, C>.(Ok | Err)) [] -> Str {
    return when x {
        is Ok n { "ok ${n + 1}" }
        is Err e { "err ${e}!" }
    }
}

fn other(x: R<Int, Str, Bool>.Other) [] -> Bool => !x {
    let Other b = x
    return b
}

fn main() [use] -> None {
    use StdConsole()
    let a: R<Int, Str, Bool>.(Ok | Err) = Ok(1)
    let b: R<Int, Str, Bool>.(Ok | Err) = Err "no"
    let c: R<Int, Str, Bool>.Other = true
    println("${two_arms(a)} ${two_arms(b)} ${declared(a)} ${declared(b)} ${other(c)}")
}
//= stdout
//= ok 1 err no ok 2 err no! true

//--- an_optional_of_one_arm_is_the_unions_optional
// `(Json | Int)?` narrowed past `Int` is a `JsonOrInt.Json?`, held as a `JsonOrInt?`: it passes
// where the union's optional is wanted as it is, and is rebuilt arm by arm where the payload's
// optional (`Json?`) is; a `Json?` enters a `JsonOrInt.Json?` slot the other way.
struct Num { n: Int }
struct Txt { t: Str }
type Json = Num | Txt
type JsonOrInt = Json | Int

fn take(j: Json?) -> Str {
    if j is None {
        return "none"
    }
    return when j {
        is Num { "num" }
        is Txt { "txt" }
    }
}

fn whole(j: JsonOrInt?) -> Str {
    if j is None {
        return "none"
    }
    return when j {
        is Json { "json" }
        is Int { "int" }
    }
}

fn held(j: JsonOrInt.Json?) -> Str {
    return whole(j)
}

fn narrowed(u: JsonOrInt?) -> Str {
    if u is Int {
        return "int"
    }
    let k = u
    return "${take(u)} ${whole(u)} ${take(k)} ${held(u)}"
}

fn main() [use] {
    use StdConsole()
    println(narrowed(Txt { t: "a" }))
    println(narrowed(None))
    println(narrowed(1))
    let j: Json? = Num { n: 1 }
    println(held(j))
}
//= stdout
//= txt json txt json
//= none none none none
//= int
//= json

