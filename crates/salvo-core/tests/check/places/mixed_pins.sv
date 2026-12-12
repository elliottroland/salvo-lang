// [proj-mixed] A value borrowed on one path and owned on the other: its
// type, what is refused while it lives, and where it may go.

//--- a_join_of_a_borrowed_and_an_owned_text_is_a_projection_owned_on_some_path
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn join(xs: List<Str>) [] -> None {
    let _u = get(xs, 0) ?: label(1)
    //~ type[Str in (xs | None)]
    type?(_u)
    let c = size(xs) > 1
    let _v = if c { get(xs, 0) ?: unreachable!() } else { label(2) }
    //~ type[Str in (xs | None)]
    type?(_v)
}


//--- a_value_owned_on_some_path_is_written_so
// [proj-mixed] `Str in (xs | None)` is an ordinary type: a parameter, a
// result, a local's annotation; `proj!` lists `None` among its roots. A
// value owned on some path is no place: it is refused where only a
// projection of `xs` may stand.
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn pick(xs: List<Str>, c: Bool) [] -> Str in (xs | None) => xs {
    if c {
        return get(xs, 0) ?: label(1)
    }
    return label(2)
}

fn only(xs: List<Str>, c: Bool) [] -> Str in xs => xs {
    let u = pick(xs, c)
    //~ error[proj-type:owned-value]
    return u
}

fn main() [] -> None {
    let xs = List("a", "b")
    let u: Str in (xs | None) = get(xs, 0) ?: label(1)
    //~ type[Str in (xs | None)]
    type?(u)
    let _v = pick(xs, true)
    //~ type[Str in (xs | None)]
    type?(_v)
    let _w: Str in (xs | None) = label(3)
    //~ type[Str in (xs | None)]
    type?(_w)
    let views: Mut List<Str in xs> = Mut List()
    //~ error[proj-type:root-mismatch]
    add(views, u)
    //~ error[proj-type:root-mismatch]
    add(views, get(xs, 0) ?: label(4))
}

//--- a_writable_projection_never_holds_none
// [proj-mixed] A writable projection is a place: `None` among its roots is
// refused in a parameter, a result, an annotation, a struct's field, a
// union's arm and a handler's state.
struct Player canbe Mut { hp: Int }

struct Slot(r) {
    //~ error[proj-mixed:writable]
    at: Mut Player in (r | None)
}

//~ error[proj-mixed:writable]
type Spot(r) = At (Mut Player in (r | None)) | Gone

effect Keep {
    fn keep() -> Int
}

handler Keeper(squad: Mut List<Mut Player>) for Keep {
    state {
        //~ error[proj-mixed:writable]
        //~ error[proj-field:source-named]
        p: Mut Player in (squad | None) = get(squad, 0) ?: unreachable!()
    }
    fn keep() -> Int { return 1 }
}

//~ error[proj-mixed:writable]
fn hit(p: Mut Player in (squad | None), squad: Mut List<Mut Player>) [] -> None => squad: Mut {
    p.hp = 1
}

//~ error[proj-mixed:writable]
fn first(squad: Mut List<Mut Player>) [] -> Mut Player in (squad | None) => squad: Mut {
    return get(squad, 0) ?: unreachable!()
}

fn main() [] -> None {
    let squad = Mut List(Mut Player { hp: 3 })
    //~ error[proj-mixed:writable]
    let _q: Mut Player in (squad | None) = get(squad, 0) ?: unreachable!()
}

//--- proj_assert_lists_none_among_the_roots
// [proj-mixed] [proj-assert] `None` beside roots says the value may be
// owned: a value owned on some path has it, a projection does not.
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn main() [] -> None {
    let xs = List("a", "b")
    let _u = get(xs, 0) ?: label(1)
    proj!(_u: xs None)
    //~ error[proj-assert:mismatch]
    proj!(_u: xs)
    let _k = get(xs, 0) ?: "none"
    proj!(_k: xs)
    //~ error[proj-assert:mismatch]
    proj!(_k: xs None)
}

//--- a_write_to_the_root_while_a_mixed_value_lives_is_refused
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn write(xs: Mut List<Str>) [] -> None {
    let u = get(xs, 0) ?: label(1)
    add(xs, "c")
    //~ error[fate-poison:shared-root]
    let _v = u
}

//--- a_mixed_value_in_a_container_or_a_tuple_keeps_its_type
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn hold(xs: List<Str>) [] -> None {
    let u = get(xs, 0) ?: label(1)
    let w = get(xs, 1) ?: label(2)
    //~ error[proj-consume:moved]
    let _t = (u, 1)
    //~ type[(Str in (xs | None), Int)]
    type?(_t)
    let _ms = List(w)
    //~ type[NonEmpty List<Str in (xs | None)>]
    type?(_ms)
    let c = size(xs) > 1
    let _o = if c { None } else { get(xs, 0) ?: label(3) }
    //~ type[(Str in (xs | None))?]
    type?(_o)
}

//--- a_mixed_value_is_its_type_to_a_call
// [proj-mixed] Every operation of `Str` applies: a call taking a `Str`
// takes it, and moving it into an owned `Str` is refused as for any
// projection.
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn take(s: Str) [] -> Int {
    return size(s)
}

fn call(xs: List<Str>) [] -> None {
    let u = get(xs, 0) ?: label(1)
    let _a = "${u}"
    let _n = take(u)
    //~ error[proj-local:owned-annotation]
    let _o: Str = u
    let _p: Str = copy(u)
}

//--- a_field_holds_a_value_owned_on_some_path
// [proj-mixed] [proj-root-slot] A field of a struct that declares its root
// holds `Str in (r | None)`: `None` is no root to declare.
struct Tag(r) {
    text: Str in (r | None)
}

fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn main() [] -> None {
    let xs = List("a", "b")
    let _t = Tag { text: get(xs, 0) ?: label(1) }
    //~ type[Str in (xs | None)]
    type?(_t.text)
}

//--- a_value_owned_on_some_path_is_no_place_where_a_view_is_asked
// [proj-mixed] `Str in (xs | None)` fits no `Str in xs`: a struct whose
// root it fills is in `(xs | None)` too, and neither it nor a list of such
// values goes where only `xs` is named.
struct View(r) {
    text: Str in r
}

fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn show(v: View(xs), xs: List<Str>) [] -> Int {
    return size(v.text)
}

fn main() [] -> None {
    let xs = List("a", "b")
    let u = get(xs, 0) ?: label(1)
    let a = View { text: u }
    //~ type[Str in (xs | None)]
    type?(a.text)
    //~ error[proj-anchor:not-a-handle]
    let _n = show(a, xs)
    let ms: List<Str in (xs | None)> = List(u)
    //~ error[var-let-infer:annotation-mismatch]
    let _vs: List<Str in xs> = ms
}

//--- a_field_owning_a_value_still_ties_the_struct_to_its_root
struct Tag(r) {
    text: Str in (r | None)
}

fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn main() [] -> None {
    let xs = Mut List("a", "b")
    let t = Tag { text: get(xs, 0) ?: label(1) }
    add(xs, "c")
    //~ error[fate-poison:shared-root]
    let _u = t
}

//--- a_plain_projection_tested_with_a_projection_is_no_mixed_test
fn only(xs: List<Str>) [] -> None {
    let s = get(xs, 0) ?: unreachable!()
    //~ error[is-qualifies:unknown-qualifier]
    let _b = s is Str in xs
}
