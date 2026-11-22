// [fn-type-roots] A fn type names its result's roots by its own
// parameters, and a call through the value is in the arguments' places.
// Kotlin only: a fn value answering a view over two roots is
// `rs-view:unsupported` on Rust (Rust emit data
// `handles/views.sv#a_view_over_two_roots_answered_by_a_fn_value_is_refused`).

//--- a_fn_value_answering_a_view_over_two_roots
// BACKENDS: kotlin
struct Pair<T, U>(a, b) {
    first: proj(a) Mut Array<T>,
    second: proj(b) Mut Array<U>
}

fn pair_up(xs: Mut Array<Int>, ys: Mut Array<Int>) -> Pair<Int, Int>(xs, ys) {
    return Pair { first: xs, second: ys }
}

fn bump(p: Pair<Int, Int>(?a, ?b)) -> None {
    p.first[0] += 10
    p.second[0] += 1
}

fn make(xs: Mut Array<Int>, ys: Mut Array<Int>, mk: (a: Mut Array<Int>, b: Mut Array<Int>) -> Pair<Int, Int>(a, b)) -> None {
    let p = mk(xs, ys)
    bump(p)
    let q = mk(ys, xs)
    bump(q)
}

fn main() [use] -> None {
    use StdConsole()
    let xs = array_of(1)
    let ys = array_of(2)
    make(xs, ys, pair_up)
    println("${xs[0]} ${ys[0]}")
    make(xs, ys, (a, b) -> pair_up(a, b))
    println("${xs[0]} ${ys[0]}")
}
//= stdout
//= 12 13
//= 23 24
