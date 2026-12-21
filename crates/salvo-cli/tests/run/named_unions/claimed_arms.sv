// [union-ceiling] [union-claim-arm] A declared union whose arms carry provenance claims is its
// declaration's type on both backends: built, narrowed by claim and by payload type, its claim
// dropped, its payload passed where the bare type is expected, and a `Mut` payload written
// through a narrowed arm.
//
// Compile-and-run data ([test-run-data]).

//--- a_claimed_union_runs_as_its_declaration
provenance qualifier Good<T> for T
provenance qualifier Bad<T> for T
fn good<T canbe linear>(value: T) [] -> +Good T => !value { return value }
fn bad<T canbe linear>(value: T) [] -> +Bad T => !value { return value }

type Verdict = Good Int | Bad Str
type GoodList = Good Mut List<Int> | Bad Str

fn pick(n: Int) -> Verdict {
    if n > 0 {
        return good(n)
    }
    return bad("no ${n}")
}

fn twice(n: Int) -> Int {
    return n * 2
}

fn show(v: Verdict) -> Str {
    if v is Good {
        return "good ${twice(v :: -Good)}"
    }
    return "bad ${v :: -Bad}"
}

fn kind(v: Good Int | Bad Str) -> Str {
    return when v {
        is Int { "int" }
        is Str { "str" }
    }
}

fn grow(l: GoodList) -> None {
    if l is Good l_good {
        add(l_good, 9)
    }
}

fn grown(l: GoodList) -> Int => !l {
    if l is Good {
        l ::= -Good
        add(l, 7)
        return size(l)
    }
    return 0
}

fn main() [use] -> None {
    use StdConsole()
    println(show(pick(4)))
    println(show(pick(-1)))
    println(kind(pick(1)))
    println(kind(pick(0)))
    let l: GoodList = good(Mut List(1, 2))
    grow(l)
    if l is Good l_good2 {
        println("list ${size(l_good2)}")
    }
    println("grown ${grown(l)}")
}
//= stdout
//= good 8
//= bad no -1
//= int
//= str
//= list 3
//= grown 4

//--- a_claimed_union_crosses_the_wire_as_its_declaration
import std/codec/

provenance qualifier Good<T> for T
provenance qualifier Bad<T> for T
fn good<T canbe linear>(value: T) [] -> +Good T => !value { return value }
fn bad<T canbe linear>(value: T) [] -> +Bad T => !value { return value }

type Verdict = Good Int | Bad Str
struct Envelope { body: Verdict }

fn show(e: Envelope) -> Str => e {
    let b = e.body
    return when b {
        is Int { "good ${b :: -Good}" }
        is Str { "bad ${b :: -Bad}" }
    }
}

fn main() [use] {
    use StdConsole()
    for e in List(Envelope { body: good(5) }, Envelope { body: bad("x") }) {
        let back = decode<Envelope>(encode(e))
        println(if back is Some back_some { show(back_some) } else { "refused" })
    }
}
//= stdout
//= good 5
//= bad x

//--- claimed_arms_regroup_into_a_claimed_group
provenance qualifier Good<T> for T
provenance qualifier Bad<T> for T
fn good<T canbe linear>(value: T) [] -> +Good T => !value { return value }
fn bad<T canbe linear>(value: T) [] -> +Bad T => !value { return value }
struct A { n: Int }
struct B { s: Str }
struct C {}
type AnyABC = A | B | C
type Calls = Good A | Good B | Bad Str
type Grouped = Good AnyABC | Bad Str

fn describe(v: Grouped) -> Str {
    if v is Good {
        let g = v :: -Good
        return when g {
            is A a { "a ${a.n}" }
            is B b { "b ${b.s}" }
            is C { "c" }
        }
    }
    return "bad ${v :: -Bad}"
}

fn regroup(o: Calls) -> Str => !o {
    return describe(o ::)
}

fn main() [use] -> None {
    use StdConsole()
    let x: Calls = good(A { n: 1 })
    let y: Calls = good(B { s: "two" })
    let z: Calls = bad("three")
    println(regroup(x))
    println(regroup(y))
    println(regroup(z))
}
//= stdout
//= a 1
//= b two
//= bad three
