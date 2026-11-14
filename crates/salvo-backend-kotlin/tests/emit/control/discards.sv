// `_` bindings are named by the compiler [var-discard].

//--- a_discard_is_a_generated_name
// [var-discard] [name-reserved] Kotlin refuses `_` as a fn parameter and as
// a local (`val _` is experimental), so each `_` binding gets a fresh
// generated name, and a `_` parameter one by its position.
fn noisy(n: Int) [Console] -> Int {
    println("${n}")
    return n
}

//~ emits: fun two(__unused0_: Int, __unused1_: String): Int {
fn two(_: Int, _: Str) [] -> Int {
    return 2
}

fn main() [use] -> None {
    use StdConsole
    //~ emits: val __unused__3_: Int = salvo.main.noisy(__handle__2_, 1)
    let _ = noisy(1)
    //~ emits: val __unused__4_: Int = salvo.main.noisy(__handle__2_, 2)
    let _ = noisy(2)
    //~ emits: val f: (Int) -> Int = fun(__unused__5_: Int): Int {
    let f: (Int) -> Int = (_) -> two(1, "a")
    //~ !emits: val _:
    println("${f(3)}")
}
