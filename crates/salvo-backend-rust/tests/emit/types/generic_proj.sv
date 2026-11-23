// [rs-generic-proj] A call whose type variable, with no slot written over
// it, binds a projection the callee holds, or a type with roots, is refused
// on Rust where the backend does not render it yet (the checker accepts it,
// and Kotlin runs it: run data `types/free_binding.sv`). A bare kept `x: T`
// is lent, so it renders; positions are `types/free_callbacks.sv`.

//--- a_list_of_projections_at_a_bare_variable
// Read-only projections held as borrows: `T` is the borrow.
fn count_owned<T>(xs: List<T>) -> Int => xs {
    return size(xs)
}

fn main() [use] -> None {
    use StdConsole()
    let words = Mut List("a", "bbbb", "cccc")
    let long = filter(words, (w) -> size(w) > 3)
    //~ emits: crate::count_owned::<&str>(&long)
    println(count_owned(long))
}

//--- a_result_holding_the_variable
fn first_of<T>(xs: List<T>) -> T? => xs {
    return None
}

fn main() -> None {
    let words = Mut List("a", "bbbb")
    let long = filter(words, (w) -> size(w) > 3)
    //~ refused[rs-generic-proj:unsupported]
    let _f = first_of(long)
}

//--- a_type_with_roots_at_a_bare_variable
fn sum_rootless<It>(it: Mut It, ?Next<It, Int>) -> Int {
    let s = 0
    for x in it { s = s + x }
    return s
}

fn main() [use] -> None {
    use StdConsole()
    let xs = Mut List(1, 2, 3)
    println(sum_rootless(range(1, 4)))
    //~ refused[rs-generic-proj:unsupported]
    println(sum_rootless(iter(xs)))
}

//--- a_view_struct_at_a_bare_variable
struct Window<T>(d) {
    deque: proj(d) Mut List<T>,
    from: Int
}

fn keep<T>(xs: List<T>) -> Int => xs {
    return size(xs)
}

fn main() [use] -> None {
    use StdConsole()
    let cells = Mut List(1, 2)
    let ws = List(Window { deque: cells, from: 0 })
    //~ refused[rs-generic-proj:unsupported]
    println(keep(ws))
}

//--- a_variable_met_only_through_implicits
fn total<C, It, T>(c: C, ?iter: (c: C) -> Mut It(?i), ?Next<It, T>) -> Int => c {
    let it = iter(c)
    let n = 0
    for _x in it { n = n + 1 }
    return n
}

fn main() [use] -> None {
    use StdConsole()
    let words = Mut List("a", "bbbb")
    //~ refused[rs-generic-proj:unsupported]
    println(total(words))
}

//--- a_slotted_body_passing_its_t_on
// The body rule: a slotted body's own `T` may be a projection, so handing it
// to a generic with no slot is refused at the definition, whatever its
// callers bind.
fn keep<T>(xs: List<T>) -> Int => xs {
    return size(xs)
}

fn pass_on<T>(xs: List<proj(?root) T>) -> Int => xs {
    //~ refused[rs-generic-proj:unsupported]
    return keep(xs)
}

fn main() [use] -> None {
    use StdConsole()
    println(pass_on(List(1, 2)))
}

//--- a_lent_projection_and_owned_values_render
fn show<T>(x: T, ?to_str: (T) -> Str) [Console] -> None => x {
    println(to_str(x))
}

fn count_owned<T>(xs: List<T>) -> Int => xs {
    return size(xs)
}

fn main() [use] -> None {
    use StdConsole()
    let words = Mut List("a", "bbbb")
    show(get(words, 0) ?: unreachable!())
    println(count_owned(words))
    //~ emits: count_owned::<String>(&words)
}

//--- a_callback_over_the_variable_does_not_hold_it
// `T` met only bare and in a callback's type is not held: rendered.
fn apply<T>(x: T, f: (x: T) -> Int) -> Int => x {
    return f(x)
}

fn main() [use] -> None {
    use StdConsole()
    let words = Mut List("a", "bbbb")
    let long = filter(words, (w) -> size(w) > 3)
    println(apply(long, (l) -> size(l)))
    //~ emits: apply::<
}
