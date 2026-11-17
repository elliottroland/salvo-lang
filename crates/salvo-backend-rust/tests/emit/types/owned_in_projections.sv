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

//--- a_list_of_projections_given_a_computed_value_is_refused
// [rs-proj-slot] A list of read-only projections given a computed owned value
// may hold either kind, which Rust does not render yet. A literal stays a
// `&'static str`.
fn label(n: Int) -> Str {
    return "#${n}"
}

fn main() [use] {
    use StdConsole()
    let xs = List("a")
    let views: Mut List<proj(xs) Str> = Mut List()
    //~ refused[rs-proj-slot:unsupported]
    add(views, label(1))
    add(views, "extra")
    println("${size(views)}")
}

//--- a_proj_field_given_a_computed_value_is_refused
// [rs-proj-slot] So is a struct's `proj` field.
struct Holder { elem: proj Str }

fn label(n: Int) -> Str {
    return "#${n}"
}

fn main() [use] {
    use StdConsole()
    //~ refused[rs-proj-slot:unsupported]
    let h = Holder { elem: label(2) }
    println(h.elem)
}
