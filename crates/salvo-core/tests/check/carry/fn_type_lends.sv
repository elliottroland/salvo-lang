// [proj-infer-fn-type] A fn-typed slot whose return is a bare type parameter
// lends its named kept positions by inference (2026-09-26); a concrete
// return says for itself what it borrows, by naming the fn type's parameter
// (`ListIter<T>(c)`). Neither writes anything.

//--- an_opaque_slot_lends_without_saying_so
fn total<C, It, T>(c: C, ?iter: (c: C) -> Mut It(?i), ?Next<It, proj(?e) T>) -> Int
=> c {
    let n = 0
    for _ in iter(c) {
        n = n + 1
    }
    return n
}

fn main() [use] -> None {
    use StdConsole()
    println("${total(List("a", "b"))}")
}

//--- a_concrete_borrowing_return_says_so_itself
fn walk<T>(xs: List<T>, ?iter: (c: List<T>) -> Mut ListIter<T>(c)) -> Int
=> xs {
    let n = 0
    for _ in iter(xs) {
        n = n + 1
    }
    return n
}

fn main() [use] -> None {
    use StdConsole()
    println("${walk(List(1, 2, 3))}")
}

//--- the_iterator_a_concrete_slot_answers_is_poisoned_by_its_source
// The slot's result borrows its argument: a shape change of the list it was
// given poisons it.
fn walk_after(xs: Mut List<Int>, ?iter: (c: List<Int>) -> Mut ListIter<Int>(c)) -> Int => xs: Mut {
    let it = iter(xs)
    add(xs, 3)
    let n = 0
    //~ error[fate-poison:shared-root]
    for _ in it { n = n + 1 }
    return n
}

fn main() [use] -> None {
    use StdConsole()
    println("${walk_after(Mut List(1, 2))}")
}
