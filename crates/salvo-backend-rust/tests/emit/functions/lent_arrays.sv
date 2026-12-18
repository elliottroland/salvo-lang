// [rs-array] [rs-lent] An owned array is `crate::lent::SalvoArray<T>`, a kept
// one the slice `&[T]` (`&mut [T]` written), so a generic at `T =
// Array<X>` lends a kept array, a variadic tail and an owned local alike, and
// nothing is copied. Run data: `salvo-cli/tests/run/types/lent_arrays.sv`.

//--- a_lent_array_binds_a_generic
fn measure<T>(x: T, ?sz: (v: T) -> Int) -> Int => x {
    return sz(x)
}

fn asize(v: Array<Int>) -> Int {
    return size(v)
}

//~ emits: pub fn lent(a: &[i32]) -> i32 {
//~ emits: crate::measure::<crate::lent::SalvoArray<i32>>(a, &mut |__a0_: &[i32]| crate::asize(__a0_))
//~ !emits: clone()
//~ !emits: SalvoArray((a)
fn lent(a: Array<Int>) -> Int {
    return measure(a, sz = asize)
}

//~ emits: pub fn tail(mut first: i32, mut rest: crate::lent::SalvoArray<i32>) -> i32 {
//~ emits: crate::measure::<crate::lent::SalvoArray<i32>>(&rest, &mut |__a0_: &[i32]| crate::asize(__a0_))
//~ !emits: clone()
fn tail(first: Int, ...rest: Array<Int>) -> Int {
    return first + measure(rest, sz = asize)
}

//~ emits: let mut a: crate::lent::SalvoArray<i32> = crate::lent::SalvoArray(vec![1i32, 2i32]);
//~ emits: crate::tail(1i32, crate::lent::SalvoArray(vec![2i32, 3i32]))
//~ !emits: clone()
fn main() [use] -> None {
    use StdConsole()
    let a: Array<Int> = array_of(1, 2)
    println("${lent(a)} ${tail(1, 2, 3)}")
}

//--- a_mut_array_binds_a_generic
fn poke<T>(x: Mut T, ?f: (v: Mut T) -> None) -> None => x: Mut {
    f(x)
}

fn bump(v: Mut Array<Int>) -> None {
    v[0] += 10
}

//~ emits: pub fn again(v: &mut [i32]) {
//~ emits: crate::poke::<crate::lent::SalvoArray<i32>>(&mut *v, &mut |__a0_: &mut [i32]| crate::bump(&mut *__a0_));
//~ !emits: clone()
fn again(v: Mut Array<Int>) -> None {
    poke(v, f = bump)
}

//~ emits: crate::poke::<crate::lent::SalvoArray<i32>>(&mut a, &mut |__a0_: &mut [i32]| crate::bump(&mut *__a0_));
//~ !emits: clone()
fn main() [use] -> None {
    use StdConsole()
    let a = array_of(1, 2, 3)
    poke(a, f = bump)
    again(a)
    println("${a[0]}")
}
