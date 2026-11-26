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
