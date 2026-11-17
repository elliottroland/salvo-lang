// Owned values held by read-only projection slots.

//--- an_owned_default_gets_a_hoisted_owner
// [rs-proj-owner] [proj-type] A pick of a projection and an owned value is
// the projection: the local stays `&str`, a string literal is a `&'static
// str`, and a computed value moves into an owner declared at the top of the
// body, assigned on the path that makes it, so it outlives the binding.
fn label(n: Int) -> Str {
    return "#${n}"
}

fn show(xs: List<Str>) [Console] -> None {
    //~ emits: let mut __own3__;
    let lit = get(xs, 1) ?: "anonymous"
    //~ emits: "anonymous"
    let made = get(xs, 5) ?: label(size(xs))
    //~ emits: let mut made: &str = {
    //~ emits: { __own3__ = crate::label(crate::std_core_list::size_platform_::<String>(xs)); __own3__.as_str() }
    println("${lit} ${made}")
}

fn main() [use] {
    use StdConsole()
    show(List("a"))
}
