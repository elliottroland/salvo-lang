// [union-arm-reading] [qual-erasure] A claimed value enters its base type wherever that type is
// written (the claim is dropped), and a union of several arms is narrowed to one and its payload
// bound first. A one-arm subset of a named union is the arm, never its payload: check data
// `named_unions/narrow_payload.sv` pins the refusal at the same targets.

//--- a_claimed_value_enters_its_base_at_every_written_target
// `Fresh Int` into `Int` at an annotated `let`, a typed local, a declared return type, a struct
// field, a field assignment and a default; `is` narrows a union of two arms to one.
provenance qualifier Fresh<T> for T
type Read = Good Int | Bad Int

fn read(n: Int) -> Read {
    if n > 0 { return Read.Good n }
    return Read.Bad n
}

fn good(n: Int) [] -> +Fresh Int {
    return n
}

struct Pair canbe Mut {
    left: Int
    right: Int = good(7)
}

fn first(n: Int) -> Int {
    return good(n)
}

fn shift(by: Int = good(1)) -> Int {
    return by * 10
}

fn either(r: Read) -> Int {
    return when r {
        is Good r_good { r_good }
        is Bad r_bad { 0 - r_bad }
    }
}

fn main() [use] -> None {
    use StdConsole
    let a: Int = good(1)
    let c: Int = 0
    c = good(3)
    println("${a} ${c} ${first(4)}")
    let p = Mut Pair { left: good(6) }
    println("${p.left} ${p.right}")
    p.left = good(8)
    println(p.left)
    let r = read(-2)
    if r is Bad r_bad2 {
        let b: Int = r_bad2
        println(b)
    }
    println("${shift()} ${either(read(5))} ${either(read(-5))}")
}
//= stdout
//= 1 3 4
//= 6 7
//= 8
//= -2
//= 10 5 5
