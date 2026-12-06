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
// [proj-mixed] [union-root] A list of projections given computed values is
// written over a union generic over the root, `List<Text(xs)>`: a `Vec` of
// the union.
type Text(l) = View (Str in l) | Owned Str

fn label(n: Int) -> Str {
    return "#${n}"
}

fn main() [use] {
    use StdConsole()
    let xs = List("a")
    let views: Mut List<Text(xs)> = Mut List()
    //~ emits: crate::std_core_list::add_platform_(&mut views, crate::unions::Union2::U2(crate::label(1i32)));
    add(views, Owned label(1))
    //~ emits: crate::std_core_list::add_platform_(&mut views, crate::unions::Union2::U1({
    add(views, View(get(xs, 0) ?: unreachable!()))
    for v in views {
        if v is Owned { println(v) }
    }
}

//--- a_list_of_projections_given_a_named_value_borrows_it
// [proj-mixed] A named value stored into a list of read-only projections is
// a root of the list (its type names it): the list borrows it, and a
// parameter that reads a list of projections takes the list as it is.
fn label(n: Int) -> Str {
    return "#${n}"
}

//~ emits: pub fn show_all(console_: &crate::std_core_console::Console, vs: &Vec<&str>) {
fn show_all(vs: List<Str in ?root>) [Console] -> None {
    for v in vs {
        println(v)
    }
}

fn main() [use] {
    use StdConsole()
    let xs = List("a")
    let d = label(1)
    let views: Mut List<Str in (xs | d)> = Mut List()
    //~ emits: crate::std_core_list::add_platform_(&mut views, &(&d)[..]);
    add(views, d)
    //~ emits: crate::std_core_list::add_platform_(&mut views, "extra");
    add(views, "extra")
    show_all(views)
    println(d)
}

//--- a_mixed_field_is_a_union
// [proj-mixed] [union-root] A struct field typed `Text(r)` is the union of a
// borrow and an owned value.
type Text(l) = View (Str in l) | Owned Str

//~ emits: pub elem: crate::unions::Union2<&'s_ str, String>,
struct Holder(r) { elem: Text(r) }

fn label(n: Int) -> Str {
    return "#${n}"
}

fn main() [use] {
    use StdConsole()
    let xs = List("a")
    //~ emits: crate::Holder { elem: crate::unions::Union2::U2(crate::label(2i32)) }
    let h = Holder { elem: Owned label(2) }
    let g = Holder { elem: View(get(xs, 0) ?: unreachable!()) }
    if h.elem is Owned { println(h.elem) }
    if g.elem is View { println(g.elem) }
}

//--- a_computed_owned_result_is_a_mixed_union
// [proj-mixed] A fn whose read-only projection result may be an owned value
// it computes says so, `-> Text(xs)`: it answers the union.
type Text(l) = View (Str in l) | Owned Str

//~ emits: pub fn label(xs: &Vec<String>, mut i: i32) -> crate::unions::Union2<&str, String> {
//~ emits: return crate::unions::Union2::U2(format!("{}", i));
fn label(xs: List<Str>, i: Int) -> Text(xs) {
    if i < size(xs) {
        return View(get(xs, i) ?: unreachable!())
    }
    return Owned to_str(i)
}

fn main() [use] {
    use StdConsole()
    let xs = List("a")
    let r = label(xs, 3)
    when r {
        is Owned { println(r) }
        is View { println(r) }
    }
}

//--- a_mixed_value_read_after_a_change_to_its_root_is_held_as_positions
// [rs-proj-partial] [fate-mixed-arm] A mixed value narrowed to its owned arm
// is readable after a shape change of its root: it is held as positions, its
// projection arm the element's index, read in the root when narrowed to it.
fn label(n: Int) -> Str {
    return "#${n}"
}

fn main() [use] {
    use StdConsole()
    let xs = Mut List("a")
    //~ emits: let mut p: crate::unions::Union2<crate::seq::At<str>, String> = { match crate::std_core_list::get_platform_::<_, crate::seq::Owned>(&xs, 5i32) { Some(__l1__) => crate::unions::Union2::U1(crate::seq::At::Ix(__l1__)), None => {
    let p = get(xs, 5) ?: label(3)
    when p {
        //~ emits: crate::unions::Union2::U1(__v_) => __v_.of(&xs)
        is Str in _ { println(p) }
        is Str { println("own") }
    }
    add(xs, "b")
    if p is Str { println(p) }
}

//--- a_string_pick_in_a_generic_field_is_refused
// [rs-proj-generic] A generic `T in _` field at `T = Str` is a `&String`; a
// pick (a `&str`) cannot fill it. An element a `for` binds can.
struct Pair<T, U>(a, b) {
    first: T in a,
    second: U in b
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

//--- a_scalar_in_a_generic_proj_field_is_borrowed
// [copy-scalar-free] [rs-proj-generic] A generic `T in _` field is a `&T`: a
// scalar pick borrows the element picked, so the struct may be returned; a
// literal is a constant.
struct Pair<T, U>(a, b) {
    //~ emits: pub first: &'s_ T,
    first: T in a,
    second: U in b
}

fn both_heads(xs: List<Int>, ys: List<Int>) -> Pair<Int, Int>(xs, ys) {
    //~ emits: return crate::Pair { first: { match crate::std_core_list::get_platform_::<_, crate::seq::Owned>(xs, 0i32) { Some(__l1__) => &xs[__l1__], None => panic!(
    return Pair { first: get(xs, 0) ?: unreachable!(), second: get(ys, 1) ?: unreachable!() }
}

fn main() [use] {
    use StdConsole()
    let xs = List(1)
    let ys = List(2, 3)
    let p = both_heads(xs, ys)
    //~ emits: crate::Pair { first: &5i32, second: &p.second };
    let q = Pair { first: 5, second: p.second }
    println(q.first + q.second)
}

//--- a_computed_scalar_in_a_generic_proj_field_is_refused
// [rs-proj-generic] A computed scalar would be a borrow of a temporary the
// struct outlives.
struct Pair<T, U>(a, b) {
    first: T in a,
    second: U in b
}

fn main() [use] {
    use StdConsole()
    let xs = List(1)
    //~ refused[rs-proj-generic:scalar-field]
    let q = Pair { first: size(xs) + 1, second: 2 }
    println(q.first + q.second)
}

//--- an_owned_list_at_a_concrete_list_of_projections_is_refused
// [rs-slot-root] `xs` is a list of borrows on Rust; an owned list is not
// one (the Kotlin backend runs it). A list `filter` answered renders (run
// data `types/owned_in_projections.sv`).
struct Fighter { name: Str, hp: Int }

fn total_ro(xs: List<Fighter in ?r>) -> Int {
    let n = 0
    for x in xs { n = n + x.hp }
    return n
}

fn main() -> None {
    let ro = List(Fighter { name: "a", hp: 3 }, Fighter { name: "b", hp: 4 })
    //~ refused[rs-slot-root:concrete-element]
    let _a = total_ro(ro)
}
