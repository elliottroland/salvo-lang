// Owned values held by read-only projection slots, and mixed values.

//--- a_computed_default_keeps_its_own_arm
// [proj-mixed] A pick of a projection and a literal is the projection, the
// literal a `&'static str`; with a computed default it is the mixed union,
// an ordinary union enum whose projection arm is a borrow.
fn label(n: Int) -> Str {
    return "#${n}"
}

fn show(xs: List<Str>) [Console] -> None {
    //~ emits: let mut lit: &str = {
    let lit = get(xs, 1) ?: "anonymous"
    //~ emits: "anonymous"
    let made = get(xs, 5) ?: label(size(xs))
    //~ emits: let mut made: crate::unions::Union2<&str, String> = {
    //~ emits: crate::unions::Union2::U2(crate::label(crate::std_core_list::size_platform_::<String>(xs)))
    if made is Str {
        //~ emits: let mut made__3_ = match &made { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        println("${lit} ${made}")
    }
}

fn main() [use] {
    use StdConsole()
    show(List("a"))
}

//--- a_list_of_mixed_values_is_a_list_of_unions
// [proj-mixed] A list of projections given computed values is written
// mixed, `List<proj(xs) Str | Str>`: a `Vec` of the union.
fn label(n: Int) -> Str {
    return "#${n}"
}

fn main() [use] {
    use StdConsole()
    let xs = List("a")
    let views: Mut List<proj(xs) Str | Str> = Mut List()
    //~ emits: crate::std_core_list::add_platform_(&mut views, crate::unions::Union2::U2(crate::label(1i32)));
    add(views, label(1))
    //~ emits: crate::std_core_list::add_platform_(&mut views, crate::unions::Union2::U1({
    add(views, get(xs, 0) ?: unreachable!())
    for v in views {
        if v is Str { println(v) }
    }
}

//--- a_list_of_projections_given_a_named_value_is_a_list_of_slots
// [rs-proj-slot] [proj-slot-store] A named owned value stored into a list of
// read-only projections moves into it: the list holds both kinds, a list
// of `Slot`s, the named value owned and the literal borrowed. A parameter
// that reads a list of projections and is given one is generic over the
// element, and reads each through it.
fn label(n: Int) -> Str {
    return "#${n}"
}

//~ emits: pub fn show_all<__S1_: crate::seq::Holds<str>>(console_: &crate::std_core_console::Console, vs: &Vec<__S1_>) {
//~|     for mut v in vs.iter().map(|__s_| crate::seq::Holds::<str>::held(__s_)) {
fn show_all(vs: List<proj Str>) [Console] -> None {
    for v in vs {
        println(v)
    }
}

fn main() [use] {
    use StdConsole()
    let xs = List("a")
    let views: Mut List<proj(xs) Str> = Mut List()
    let d = label(1)
    //~ emits: crate::std_core_list::add_platform_(&mut views, crate::seq::Slot::<str, String>::Owned(d));
    add(views, d)
    //~ emits: crate::std_core_list::add_platform_(&mut views, crate::seq::Slot::<str, String>::Borrowed("extra"));
    add(views, "extra")
    show_all(views)
    //~ emits: Some(__l
    //~ emits: => Some(crate::seq::Holds::<str>::held(&views[__l
    println(get(views, 0) ?: "")
    println("${size(views)}")
}

//--- a_mixed_field_is_a_union
// [proj-mixed] A struct field typed `proj Str | Str` is the union of a
// borrow and an owned value.
//~ emits: pub elem: crate::unions::Union2<&'s_ str, String>,
struct Holder { elem: proj Str | Str }

fn label(n: Int) -> Str {
    return "#${n}"
}

fn main() [use] {
    use StdConsole()
    let xs = List("a")
    //~ emits: crate::Holder { elem: crate::unions::Union2::U2(crate::label(2i32)) }
    let h = Holder { elem: label(2) }
    let g = Holder { elem: get(xs, 0) ?: unreachable!() }
    if h.elem is Str { println(h.elem) }
    if g.elem is proj Str { println(g.elem) }
}

//--- a_computed_owned_result_is_a_mixed_union
// [proj-mixed] A fn whose read-only projection result may be an owned value
// it computes says so, `-> proj(xs) Str | Str`: it answers the union.
//~ emits: pub fn label(xs: &Vec<String>, mut i: i32) -> crate::unions::Union2<&str, String> {
//~ emits: return crate::unions::Union2::U2(format!("{}", i));
fn label(xs: List<Str>, i: Int) -> proj(xs) Str | Str {
    if i < size(xs) {
        return get(xs, i) ?: unreachable!()
    }
    return to_str(i)
}

fn main() [use] {
    use StdConsole()
    let xs = List("a")
    let r = label(xs, 3)
    when r {
        is Str { println(r) }
        is proj Str { println(r) }
    }
}

//--- a_mixed_value_read_after_a_change_to_its_root_is_refused
// [rs-proj-position] [fate-mixed-arm] A mixed value narrowed to its owned
// arm is readable after a shape change of its root, but on Rust the value
// is one borrow of the root until it renders as positions; Kotlin runs it.
fn label(n: Int) -> Str {
    return "#${n}"
}

//~ refused[rs-proj-position:unsupported]
fn main() [use] {
    use StdConsole()
    let xs = Mut List("a")
    let p = get(xs, 5) ?: label(3)
    add(xs, "b")
    if p is Str { println(p) }
}

//--- a_string_pick_in_a_generic_field_is_refused
// [rs-proj-generic] A generic `proj T` field at `T = Str` is a `&String`; a
// pick (a `&str`) cannot fill it. An element a `for` binds can.
struct Pair<T, U>(a, b) {
    first: proj(a) T,
    second: proj(b) U
}

fn main() [use] {
    use StdConsole()
    let xs = List("a", "b")
    let ys = List(1, 2)
    for e in xs {
        let p = Pair { first: e, second: get(ys, 1) ?: unreachable!() }
        println("${p.first} ${p.second}")
    }
    //~ refused[rs-proj-generic:str-field]
    let q = Pair { first: get(xs, 0) ?: unreachable!(), second: get(ys, 1) ?: unreachable!() }
    println("${q.first}")
}

//--- a_scalar_in_a_generic_proj_field_is_owned
// [copy-scalar-free] [rs-proj-slot] A scalar stored in a generic `proj T`
// field is the number: the field is a `Slot` owning it, so the struct may be
// returned.
struct Pair<T, U>(a, b) {
    //~ emits: pub first: crate::seq::Slot<'s_, T, T>,
    first: proj(a) T,
    second: proj(b) U
}

fn both_heads(xs: List<Int>, ys: List<Int>) -> Pair<Int, Int>(xs, ys) {
    //~ emits: return crate::Pair { first: crate::seq::Slot::Owned({
    return Pair { first: get(xs, 0) ?: unreachable!(), second: get(ys, 1) ?: unreachable!() }
}

fn main() [use] {
    use StdConsole()
    let xs = List(1)
    let ys = List(2, 3)
    let p = both_heads(xs, ys)
    //~ emits: crate::Pair { first: crate::seq::Slot::Owned(5i32), second: crate::seq::Slot::Owned((*p.second).clone()) };
    let q = Pair { first: 5, second: p.second }
    println(q.first + q.second)
}
