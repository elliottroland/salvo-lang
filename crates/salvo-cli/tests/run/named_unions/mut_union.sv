// [union-claim] A union declares `Mut` on the arms that are written through, and
// a write through any of its arms lands in the caller's value, on both backends. A
// subset keeps its ceiling's positions at run time, so one re-lent with `::` to a
// function over the whole ceiling is read there at the arm it holds (a wrong
// position would print another arm's text).

//--- a_mut_subset_of_a_larger_ceiling_is_read_through_the_whole
struct A canbe Mut { xs: Mut List<Int> }
struct B canbe Mut { name: Str }
struct C canbe Mut { n: Int }
type Abc = Mut A | Mut B | Mut C

fn describe(v: Abc) -> Str {
    return when v {
        is A v_a { "a ${size(v_a.xs)}" }
        is B v_b { "b ${v_b.name}" }
        is C v_c { "c ${v_c.n}" }
    }
}

fn bump(v: Abc) -> None {
    when v {
        is A v_a { add(v_a.xs, 7) }
        is B v_b { v_b.name = "${v_b.name}!" }
        is C v_c { v_c.n = v_c.n + 1 }
    }
}

fn pass_up(v: Abc.(B | C)) [Console] -> None {
    bump(v ::)
    println(describe(v ::))
}

fn spelled(v: Abc.(B | C)) [Console] -> None {
    pass_up(v)
}

fn main() [use] {
    use StdConsole()
    let b: Abc.(B | C) = Mut B { name: "bee" }
    spelled(b)
    if b is B b_b {
        println("caller sees ${b_b.name}")
    }
    let c: Abc.(B | C) = Mut C { n: 1 }
    pass_up(c)
    if c is C c_c {
        println("caller sees ${c_c.n}")
    }
    let w: Abc = Mut A { xs: Mut List(1) }
    bump(w)
    println(describe(w))
    if w is A | B {
        let _n = size_of(w)
    }
}

fn size_of(v: Abc.(A | B)) -> Int {
    return when v {
        is A v_a2 { size(v_a2.xs) }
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
    if b is Some2 b_some2 {
        add(b_some2, 5)
    }
}

fn fill_taken(t: Taken) -> None {
    if t is List<Int> t_list {
        add(t_list, 6)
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
    if b is Some2 b_some22 {
        println("box ${size(b_some22)}")
    }
    let t: Taken = Mut List(1, 2)
    fill_taken(t)
    if t is List<Int> t_list2 {
        println("taken ${size(t_list2)}")
    }
}
//= stdout
//= got 3
//= busy 3
//= left 2
//= right 1
//= box 2
//= taken 3

//--- a_slot_reaches_a_fn_value
struct A canbe Mut { n: Int }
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

fn main() [use] {
    use StdConsole()
    let s: Slot = Got(Mut A { n: 4 })
    println("${apply(count, s)}")
}
//= stdout
//= 4

//--- a_slot_is_written_through_each_relend_and_a_copy_is_its_own
struct A canbe Mut { xs: Mut List<Int> }
type Slot = Got Mut A | Busy Int

fn poke(s: Slot) -> None {
    if s is Got a {
        add(a.xs, 1)
    }
}

fn relend(s: Slot) -> None {
    poke(s)
    poke(s)
    let c = copy(s)
    poke(c)
}


fn main() [use] {
    use StdConsole()
    let s: Slot = Got(Mut A { xs: Mut List(1) })
    relend(s)
    if s is Got a {
        println("got ${size(a.xs)}")
    }
}
//= stdout
//= got 3

//--- a_write_through_a_nested_mut_armed_arm_reaches_the_caller
// An arm that is itself a union of `Mut` arms is lent as that union's lent
// form: a write through the inner arm reaches the caller's value, through
// every relend.
struct A canbe Mut { xs: Mut List<Int> }
struct B canbe Mut { name: Str }
type Ab = Mut A | Mut B
struct Q canbe Mut { ns: Mut List<Int> }
type Wide = W Ab | Other Mut Q

fn poke(w: Wide) -> None {
    if w is W ab {
        if ab is A { add(ab.xs, 9) }
    }
    if w is Other q { add(q.ns, 2) }
}

fn twice(w: Wide) -> None {
    poke(w)
    poke(w)
}

fn main() [use] -> None {
    use StdConsole()
    let a = Mut A { xs: Mut List(1) }
    poke(W a)
    twice(W a)
    println(size(a.xs))
    let q = Mut Q { ns: Mut List() }
    twice(Other q)
    println(size(q.ns))
}
//= stdout
//= 4
//= 2
