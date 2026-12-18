// [rs-array] [rs-lent] An array is lent as a slice (`&[T]`, `&mut [T]`) and a
// list whole (`&Vec<T>`, `&mut Vec<T>`), so on Rust an `Array<T>` is a type
// of its own, `SalvoArray<T>`: a generic at `T = Array<X>` lends a kept array,
// a variadic tail and a run of a list alike, and nothing is copied. Emitted
// text: `salvo-backend-rust/tests/emit/functions/lent_arrays.sv`.

//--- a_generic_measures_a_lent_array
// The generic's `T` is bound to `Array<Int>`; the array reaches it lent.
fn measure<T>(x: T, ?sz: (v: T) -> Int) -> Int => x {
    return sz(x)
}

fn asize(v: Array<Int>) -> Int {
    return size(v) * 10 + v[0]
}

fn lent(a: Array<Int>) -> Int {
    return measure(a, sz = asize)
}

fn main() [use] -> None {
    use StdConsole()
    let a: Array<Int> = array_of(4, 5, 6)
    println("${lent(a)} ${measure(a, sz = asize)} ${a[2]}")
}
//= stdout
//= 34 34 6

//--- a_generic_measures_a_variadic_tail
fn measure<T>(x: T, ?sz: (v: T) -> Int) -> Int => x {
    return sz(x)
}

fn asize(v: Array<Int>) -> Int {
    return size(v)
}

fn tail(first: Int, ...rest: Array<Int>) -> Int {
    return first * 100 + measure(rest, sz = asize)
}

fn main() [use] -> None {
    use StdConsole()
    println("${tail(7)} ${tail(7, 1, 2, 3)}")
}
//= stdout
//= 700 703

//--- a_generic_measures_a_run_of_a_list_and_a_list
// A run of a list is an array with no storage of its own; the list beside it
// is lent whole.
fn measure<T>(x: T, ?sz: (v: T) -> Int) -> Int => x {
    return sz(x)
}

fn asize(v: Array<Int>) -> Int {
    return size(v) * 10 + v[0]
}

fn lsize(v: List<Int>) -> Int {
    return size(v)
}

fn main() [use] -> None {
    use StdConsole()
    let xs = List(1, 2, 3, 4)
    println("${measure(slice(xs, 1, 3), sz = asize)} ${measure(xs, sz = lsize)}")
}
//= stdout
//= 22 4

//--- a_generic_writes_through_a_mut_array
// `Mut T` at `T = Array<Int>`: the write reaches the caller's array, through
// a lent array as well as an owned one.
fn poke<T>(x: Mut T, ?f: (v: Mut T) -> None) -> None => x: Mut {
    f(x)
    f(x)
}

fn bump(v: Mut Array<Int>) -> None {
    v[0] += 10
}

fn again(v: Mut Array<Int>) -> None {
    poke(v, f = bump)
}

fn main() [use] -> None {
    use StdConsole()
    let a = array_of(1, 2, 3)
    poke(a, f = bump)
    again(a)
    println("${a[0]} ${a[1]}")
}
//= stdout
//= 41 2

//--- a_generic_answers_a_lent_element_of_an_array
// `pick` answers an element where it stands; `copy` of the whole array is
// the program's own.
struct P { name: Str }

fn pick<T>(xs: Array<T>, i: Int) -> T in xs => xs {
    return xs[i]
}

fn main() [use] -> None {
    use StdConsole()
    let ps: Array<P> = array_of(P { name: "ann" }, P { name: "bo" })
    let p = pick(ps, 1)
    let names: Array<Str> = array_of("x", "y", "z")
    let c = copy(names)
    println("${p.name} ${pick(names, 2)} ${pick(c, 0)} ${size(c)}")
}
//= stdout
//= bo z x 3

//--- a_writable_run_of_a_list_bound_to_a_type_variable
// `T` bound to a writable run of a list where `poke` holds it only lent is
// `SalvoArray<i32>` on Rust, whose `Mut` form is the run where it stands
// (`&mut [i32]`); a read-only run is `&[i32]`.
fn poke<T>(x: Mut T, ?f: (v: Mut T) -> None) -> None => x: Mut {
    f(x)
}

fn measure<T>(x: T, ?f: (v: T) -> Int) -> Int => x {
    return f(x)
}

fn bump(v: Mut Array<Int>) -> None {
    v[0] += 10
}

fn asize(v: Array<Int>) -> Int {
    return size(v) + v[0]
}

fn main() [use] -> None {
    use StdConsole()
    let xs = Mut List(1, 2, 3, 4)
    poke(slice(xs, 2, 4), f = bump)
    println("${xs}")
    println("${measure(slice(xs, 1, 3), f = asize)}")
}
//= stdout
//= [1, 2, 13, 4]
//= 4
