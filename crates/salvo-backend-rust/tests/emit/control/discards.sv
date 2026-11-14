// `_` bindings are held under a name the compiler makes [var-discard].

//--- a_discard_is_held_to_the_scope_end
// [var-discard] [name-reserved] A `let _` is a named local, not Rust's `_`
// pattern (which would drop the value at once): it holds the value to the
// end of the scope, as a named local does, under a fresh generated name, so
// two never collide. A `_` parameter is named by its position.
fn noisy(n: Int) [Console] -> Int {
    println("${n}")
    return n
}

//~ emits: pub fn two(mut __unused0_: i32, __unused1_: &String) -> i32 {
fn two(_: Int, _: Str) [] -> Int {
    return 2
}

fn main() [use] -> None {
    use StdConsole
    //~ emits: let mut __unused__3_: i32 = crate::noisy(&__handle__2_, 1i32);
    let _ = noisy(1)
    //~ emits: let mut __unused__4_: i32 = crate::noisy(&__handle__2_, 2i32);
    let _ = noisy(2)
    //~ emits: let mut f = |mut __unused__5_: i32| -> i32 {
    let f: (Int) -> Int = (_) -> two(1, "a")
    //~ !emits: let _ =
    println("${f(3)}")
}
