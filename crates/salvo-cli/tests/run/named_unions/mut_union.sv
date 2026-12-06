// [union-claim] A `Mut` on a union value is on the whole value, and a write
// through any of its arms lands in the caller's value, on both backends. A
// subset under `Mut` keeps its ceiling's positions at run time, so one
// re-lent with `::` to a function over the whole ceiling is read there at the
// arm it holds (a wrong position would print another arm's text).

//--- a_mut_subset_of_a_larger_ceiling_is_read_through_the_whole
struct A canbe Mut { xs: Mut List<Int> }
struct B canbe Mut { name: Str }
struct C canbe Mut { n: Int }
type Abc = A | B | C

fn describe(v: Mut Abc) -> Str {
    return when v {
        is A { "a ${size(v.xs)}" }
        is B { "b ${v.name}" }
        is C { "c ${v.n}" }
    }
}

fn bump(v: Mut Abc) -> None {
    when v {
        is A { add(v.xs, 7) }
        is B { v.name = "${v.name}!" }
        is C { v.n = v.n + 1 }
    }
}

fn pass_up(v: Mut (B | C)) [Console] -> None {
    bump(v ::)
    println(describe(v ::))
}

fn spelled(v: Mut B | Mut C) [Console] -> None {
    pass_up(v)
}

fn main() [use] {
    use StdConsole()
    let b: Mut (B | C) = Mut B { name: "bee" }
    spelled(b)
    if b is B {
        println("caller sees ${b.name}")
    }
    let c: Mut (B | C) = Mut C { n: 1 }
    pass_up(c)
    if c is C {
        println("caller sees ${c.n}")
    }
    let w: Mut Abc = Mut A { xs: Mut List(1) }
    bump(w)
    println(describe(w))
    if w is A | B {
        let _n = size_of(w)
    }
}

fn size_of(v: Mut (A | B)) -> Int {
    return when v {
        is A { size(v.xs) }
        is B { 0 }
    }
}
//= stdout
//= b bee!
//= caller sees bee!
//= c 2
//= caller sees 2
//= a 2

//--- a_mut_payload_arm_is_written_through_a_read_only_union
struct A canbe Mut { xs: Mut List<Int> }
struct Q canbe Mut { ns: Mut List<Int> }
type Slot = Got Mut A | Busy Int
type Two = Left Mut A | Right Mut Q
type Box = Some2 Mut List<Int> | Empty Str
type Taken = Mut List<Int> | Str

fn take(full: Bool) -> Slot {
    if full {
        return Got(Mut A { xs: Mut List(1, 2) })
    }
    return Busy 3
}

fn show(s: Slot) -> Str {
    return when s {
        is Got a { "got ${size(a.xs)}" }
        is Busy n { "busy ${n}" }
    }
}

fn poke(s: Slot) -> None {
    if s is Got a {
        add(a.xs, 1)
    }
}

fn poke_two(t: Two) -> None {
    when t {
        is Left a { add(a.xs, 1) }
        is Right q { add(q.ns, 2) }
    }
}

fn fill(b: Box) -> None {
    if b is Some2 {
        add(b, 5)
    }
}

fn fill_taken(t: Taken) -> None {
    if t is List<Int> {
        add(t, 6)
    }
}

fn main() [use] {
    use StdConsole()
    let s = take(true)
    poke(s)
    println(show(s))
    println(show(take(false)))
    let l: Two = Left(Mut A { xs: Mut List(1) })
    poke_two(l)
    if l is Left a {
        println("left ${size(a.xs)}")
    }
    let r: Two = Right(Mut Q { ns: Mut List() })
    poke_two(r)
    if r is Right q {
        println("right ${size(q.ns)}")
    }
    let b: Box = Some2(Mut List(1))
    fill(b)
    if b is Some2 {
        println("box ${size(b)}")
    }
    let t: Taken = Mut List(1, 2)
    fill_taken(t)
    if t is List<Int> {
        println("taken ${size(t)}")
    }
}
//= stdout
//= got 3
//= busy 3
//= left 2
//= right 1
//= box 2
//= taken 3

//--- a_mut_union_drops_into_a_read_only_one_and_a_slot_reaches_a_fn_value
struct A canbe Mut { n: Int }
struct B canbe Mut { name: Str }
type Abc = A | B
type Slot = Got Mut A | Busy Int

fn count(s: Slot) -> Int {
    return when s {
        is Got p { p.n }
        is Busy n { n }
    }
}

fn apply(f: (a: Slot) -> Int, s: Slot) -> Int {
    return f(s)
}

fn show(v: Abc) -> Str {
    return when v {
        is A { "a ${v.n}" }
        is B { "b ${v.name}" }
    }
}

fn from_mut(v: Mut Abc) -> Str {
    return show(v)
}

fn main() [use] {
    use StdConsole()
    let s: Slot = Got(Mut A { n: 4 })
    println("${apply(count, s)}")
    let m: Mut Abc = Mut B { name: "bee" }
    println(from_mut(m))
    let a: Mut Abc = Mut A { n: 9 }
    println(from_mut(a))
}
//= stdout
//= 4
//= b bee
//= a 9

//--- a_slot_is_passed_twice_to_one_call
// BACKENDS: kotlin
// Rust cannot lend one place mutably twice, and refuses the call.
struct A canbe Mut { n: Int }
type Slot = Got Mut A | Busy Int

fn count(s: Slot) -> Int {
    return when s {
        is Got p { p.n }
        is Busy n { n }
    }
}

fn two(a: Slot, b: Slot) -> Int {
    let x: Int = count(a)
    let y: Int = count(b)
    return x + y
}

fn main() [use] {
    use StdConsole()
    let s: Slot = Got(Mut A { n: 4 })
    println("${two(s, s)}")
}
//= stdout
//= 8
