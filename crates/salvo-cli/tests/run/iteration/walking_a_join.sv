// A `for` over a join that is no place (a pick, an `if`) walks a pass in
// what each of its tails is: a field's root, a temporary's own.

//--- a_pick_of_a_field_and_a_temporary
// [proj-root-subst] [proj-root-temp] `next(iter(b.items ?: List<Int>()))`:
// the pass is in `b | List<Int>()`.
struct Box { items: List<Int>? }

fn show(b: Box) [Console] {
    for m in b.items ?: List<Int>() {
        println("${m}")
    }
}

fn main() [use] {
    use StdConsole()
    show(Box { items: List<Int>(1, 2) })
    show(Box { items: None })
    println("done")
}
//= stdout
//= 1
//= 2
//= done

//--- joins_over_a_writable_holder
// [proj-root-subst] A pick off a `Mut` parameter, a branch of a field and a
// call, and a pick of two fields.
struct Box canbe Mut { items: Mut List<Int>?, all: Mut List<Int> }

fn one(b: Mut Box) [Console] => b: Mut {
    for m in b.items ?: (Mut List<Int>()) { println("one ${m}") }
    add(b.all, 9)
}

fn spare() -> Mut List<Int> { return Mut List<Int>(7) }

fn two(b: Box, x: Bool) [Console] {
    for m in if x { b.all } else { spare() } { println("two ${m}") }
}

fn three(b: Box) [Console] {
    for m in b.items ?: b.all { println("three ${m}") }
}

fn main() [use] {
    use StdConsole()
    let b = Mut Box { items: Mut List<Int>(1, 2), all: Mut List<Int>(3) }
    one(b)
    two(b, true)
    two(b, false)
    three(b)
    three(Box { items: None, all: Mut List<Int>(4) })
}
//= stdout
//= one 1
//= one 2
//= two 3
//= two 9
//= two 7
//= three 1
//= three 2
//= three 4

//--- a_block_s_value_moved_out_of_its_own_local
// [proj-root-temp] The block's value is moved out of a local that dies at
// its end: an owned temporary, walked as `List<Int>(1, 2)` is; so is an
// `if` whose branch is such a block.
struct Box { items: List<Int>?, all: List<Int> }

fn walk(n: Int) [Console] -> None {
    for m in {
        let c = Box { items: None, all: List<Int>(n, n + 1) }
        c.all
    } {
        println("${m}")
    }
}

fn walk_if(n: Int) [Console] -> None {
    for m in if n > 0 {
        let c = Box { items: None, all: List<Int>(n, n + 1) }
        c.all
    } else {
        List<Int>()
    } {
        println("if ${m}")
    }
}

fn main() [use] {
    use StdConsole()
    walk(1)
    walk_if(3)
    walk_if(0)
}
//= stdout
//= 1
//= 2
//= if 3
//= if 4

//--- a_pass_bound_from_a_pick_of_two_fields
// [proj-root-temp] Neither tail of `b.items ?: b.all` is a temporary, so
// the pass bound from it is a view in `b`; likewise from an `if` and a
// `when` over the fields.
struct Box { items: List<Int>?, all: List<Int> }

fn walk(b: Box) [Console] -> None {
    let it = iter(b.items ?: b.all)
    while next(it) is Some m {
        println("pick ${m}")
    }
}

fn walk_if(b: Box, first: Bool) [Console] -> None {
    let it = iter(if first { b.all } else { b.items ?: b.all })
    while next(it) is Some m {
        println("if ${m}")
    }
}

fn walk_when(b: Box) [Console] -> None {
    let it = iter(when xs = b.items { is None { b.all } is List<Int> xs_list { xs_list } })
    while next(it) is Some m {
        println("when ${m}")
    }
}

fn main() [use] {
    use StdConsole()
    walk(Box { items: None, all: List<Int>(5, 6) })
    walk(Box { items: List<Int>(7), all: List<Int>(5, 6) })
    walk_if(Box { items: List<Int>(7), all: List<Int>(5, 6) }, false)
    walk_if(Box { items: List<Int>(7), all: List<Int>(5, 6) }, true)
    walk_when(Box { items: None, all: List<Int>(8) })
    walk_when(Box { items: List<Int>(9), all: List<Int>(8) })
}
//= stdout
//= pick 5
//= pick 6
//= pick 7
//= if 7
//= if 5
//= if 6
//= when 8
//= when 9
