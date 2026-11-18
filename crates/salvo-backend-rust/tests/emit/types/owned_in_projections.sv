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

//--- a_list_of_projections_given_a_computed_value_is_a_list_of_slots
// [rs-proj-slot] [proj-slot-store] A list local into which both owned values
// and projections flow is a list of `Slot`s: the checker marks every store
// into it, the owned one owned and the borrow (a literal included) borrowed.
// A parameter that reads a list of projections and is given one is generic
// over the element, and reads each through it.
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
    //~ emits: crate::std_core_list::add_platform_(&mut views, crate::seq::Slot::<str, String>::Owned(crate::label(1i32)));
    add(views, label(1))
    //~ emits: crate::std_core_list::add_platform_(&mut views, crate::seq::Slot::<str, String>::Borrowed("extra"));
    add(views, "extra")
    show_all(views)
    //~ emits: Some(__l
    //~ emits: => Some(crate::seq::Holds::<str>::held(&views[__l
    println(get(views, 0) ?: "")
    println("${size(views)}")
}

//--- a_proj_field_given_a_computed_value_is_a_slot
// [rs-proj-slot] So is a struct's `proj` field some literal gives an owned
// value: every literal of the struct fills it as a `Slot`, and a read of the
// field reads the value it holds.
//~ emits: pub elem: crate::seq::Slot<'s_, str, String>,
struct Holder { elem: proj Str }

fn label(n: Int) -> Str {
    return "#${n}"
}

fn main() [use] {
    use StdConsole()
    let xs = List("a")
    //~ emits: crate::Holder { elem: crate::seq::Slot::Owned(crate::label(2i32)) }
    let h = Holder { elem: label(2) }
    //~ emits: crate::Holder { elem: crate::seq::Slot::Borrowed({
    let g = Holder { elem: get(xs, 0) ?: unreachable!() }
    //~ emits: &(*h.elem)
    println(h.elem)
    println(g.elem)
}

//--- a_computed_owned_result_is_a_slot
// [rs-proj-owner] A fn whose read-only projection result may be an owned
// value it computes answers a `Slot`: the owned value is owned by it, a
// projection borrowed, and a fn returning such a call passes the `Slot` on.
// The caller owns the `Slot`, in an owner declared at the top of its body.
//~ emits: pub fn label(xs: &Vec<String>, mut i: i32) -> crate::seq::Slot<'_, str, String> {
//~ emits: return crate::seq::Slot::<str, String>::Owned(format!("{}", i));
fn label(xs: List<Str>, i: Int) -> proj(xs) Str {
    if i < size(xs) {
        //~ emits: return crate::seq::Slot::<str, String>::Borrowed({
        return get(xs, i) ?: unreachable!()
    }
    return to_str(i)
}

//~ emits: return crate::label(xs, i32::wrapping_add(i, 1i32));
fn relabel(xs: List<Str>, i: Int) -> proj(xs) Str {
    return label(xs, i + 1)
}

fn main() [use] {
    use StdConsole()
    let xs = List("a")
    //~ emits: let mut __own
    //~ emits: = crate::label(&xs, 3i32); &*__own
    println(label(xs, 3))
    println(relabel(xs, 0))
}

//--- a_computed_owned_result_kept_beyond_the_body_is_refused
// [rs-proj-owner] The caller owns that `Slot` for its body only: a result
// bound and returned on (or stored where the body does not keep it) is
// refused.
fn label(xs: List<Str>, i: Int) -> proj(xs) Str {
    if i < size(xs) {
        return get(xs, i) ?: unreachable!()
    }
    return to_str(i)
}

//~ refused[rs-proj-owner:unsupported]
fn again(xs: List<Str>) -> proj(xs) Str {
    let r = label(xs, 4)
    return r
}

fn main() [use] {
    use StdConsole()
    println(again(List("a")))
}

//--- a_union_slot_holds_a_computed_value
// [rs-proj-slot] A union's or an optional's projection arm given a computed
// owned value is a `Slot` inside the union; a read of the field is the union
// of borrows its type is elsewhere.
struct Tagged { v: proj Str | Int }
//~ emits: pub v: crate::unions::Union2<crate::seq::Slot<'s_, str, String>, i32>,
struct Maybe(a) { v: proj(a) Str? }
//~ emits: pub v: Option<crate::seq::Slot<'s_, str, String>>,

fn label(n: Int) -> Str {
    return "#${n}"
}

fn show(v: proj Str | Int) [Console] -> None {
    if v is Str { println(v) }
}

fn find(n: Int) -> Str? {
    if n > 1 { return "f${n}" }
    return None
}

fn either(n: Int) -> Str | Int {
    if n > 1 { return "e${n}" }
    return n
}

fn head_of(xs: List<Str>) -> Maybe(xs) {
    //~ emits: .map(|__a_| crate::seq::Slot::<str, String>::Borrowed(__a_)) };
    return Maybe { v: get(xs, 0) }
}

fn main() [use] {
    use StdConsole()
    //~ emits: crate::Tagged { v: crate::unions::Union2::U1(crate::seq::Slot::<str, String>::Owned(crate::label(1i32))) };
    let t = Tagged { v: label(1) }
    //~ emits: crate::show(&__handle__2_, (match &t.v { crate::unions::Union2::U1(__a_) => crate::unions::Union2::U1(&**__a_), crate::unions::Union2::U2(__a_) => crate::unions::Union2::U2(*__a_) }).clone());
    show(t.v)
    //~ emits: crate::Maybe { v: Some(crate::seq::Slot::<str, String>::Owned(crate::label(2i32))) };
    let m = Maybe { v: label(2) }
    println(m.v ?: "none")
    println(head_of(List("a")).v ?: "none")
    //~ emits: crate::Maybe { v: (crate::find(2i32)).map(|__a_| crate::seq::Slot::<str, String>::Owned(__a_)) };
    let f = Maybe { v: find(2) }
    println(f.v ?: "none")
    //~ emits: crate::Tagged { v: (match crate::either(2i32) { crate::unions::Union2::U1(__a_) => crate::unions::Union2::U1(crate::seq::Slot::<str, String>::Owned(__a_)), crate::unions::Union2::U2(__a_) => crate::unions::Union2::U2(__a_) }) };
    let u = Tagged { v: either(2) }
    show(u.v)
}

//--- a_list_of_union_slots_is_refused
// [rs-proj-slot] A list of union or optional projections given an owned value
// would hold a `Slot` per arm, which its reads do not know; Kotlin runs it.
fn label(n: Int) -> Str {
    return "#${n}"
}

fn main() [use] {
    use StdConsole()
    let xs = List("a", "b")
    let vs: Mut List<proj(xs) Str | Int> = Mut List()
    //~ refused[rs-proj-slot:unsupported]
    add(vs, label(1))
    add(vs, 4)
    for v in vs { println("${v}") }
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

//--- a_list_of_slots_given_to_another_std_call_is_refused
// [rs-proj-slot] A list of `Slot`s is walked, measured, read, stored into,
// printed and passed to a parameter that reads a list of projections; a std
// call over its elements by other means (`contains`) is refused.
fn label(n: Int) -> Str {
    return "#${n}"
}

fn main() [use] {
    use StdConsole()
    let xs = List("a")
    let views: Mut List<proj(xs) Str> = Mut List()
    add(views, label(1))
    //~ refused[rs-proj-slot:unsupported]
    println(contains(views, "a"))
}

//--- a_list_of_slots_given_elements_where_it_is_made_is_refused
// [rs-proj-slot] Only the stores the checker marks are `Slot`s: elements the
// constructor is given are not.
fn label(n: Int) -> Str {
    return "#${n}"
}

fn main() [use] {
    use StdConsole()
    let xs = List("a")
    //~ refused[rs-proj-slot:unsupported]
    let views: Mut List<proj(xs) Str> = Mut List(get(xs, 0) ?: unreachable!())
    add(views, label(1))
    println("${size(views)}")
}

//--- a_kept_join_over_a_slot_answer_is_refused
// [rs-proj-owner] A local bound to a join one path of which answers a `Slot`
// borrows the body's owner; assigned to a local that outlives the next run of
// the site, it is refused.
fn label(xs: List<Str>, i: Int) -> proj(xs) Str {
    if i < size(xs) {
        return get(xs, i) ?: unreachable!()
    }
    return to_str(i)
}

//~ refused[rs-proj-owner:unsupported]
fn main() [use] {
    use StdConsole()
    let xs = List("a")
    let best = get(xs, 0) ?: unreachable!()
    let i = 0
    while i < 3 {
        let c = get(xs, 7) ?: label(xs, i)
        if i == 2 {
            best = c
        }
        i = i + 1
    }
    println(best)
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
