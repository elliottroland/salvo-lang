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

//--- a_writable_projection_may_hold_none
// [proj-mixed] A writable projection's roots may hold `None`: a position on
// the path that borrowed, a value of its own on the path that owned. It is
// written in a parameter, a result, an annotation, a struct's field, a
// union's arm and a handler's state, and a join of a position and an owned
// value of its type infers it.
struct Player canbe Mut { hp: Int }

struct Slot(r) canbe Mut {
    at: Mut Player in (r | None)
}

type Spot(r) = At (Mut Player in (r | None)) | Gone

effect Keep {
    fn keep() -> Int
}

handler Keeper(squad: Mut List<Mut Player>) for Keep {
    state {
        //~ error[proj-field:source-named]
        p: Mut Player in (squad | None) = get(squad, 0) ?: unreachable!()
    }
    fn keep() -> Int { return 1 }
}

fn hit(p: Mut Player in (squad | None), squad: Mut List<Mut Player>) [] -> None => p: Mut {
    p.hp = 1
}

fn first(squad: Mut List<Mut Player>) [] -> Mut Player in (squad | None) => squad: Mut {
    return get(squad, 0) ?: Mut Player { hp: 0 }
}

fn main() [] -> None {
    let squad = Mut List(Mut Player { hp: 3 })
    let q: Mut Player in (squad | None) = get(squad, 0) ?: unreachable!()
    q.hp = 4
    let w = get(squad, 0) ?: Mut Player { hp: 9 }
    //~ type[Mut Player in (squad | None)]
    type?(w)
    w.hp = 5
    let c = size(squad) > 1
    let j = if c { get(squad, 0) ?: unreachable!() } else { Mut Player { hp: 1 } }
    //~ type[Mut Player in (squad | None)]
    type?(j)
    j.hp = 6
    let f = first(squad)
    f.hp = 7
}

//--- a_named_value_in_a_join_is_a_root
// [proj-mixed] [proj-assert] A join whose path names a value has that value
// among its roots: `get(squad, 9) ?: o` is a projection into `squad` or `o`,
// and `o` stays usable; its type prints, and is written, `Mut Player in
// (squad | o)`. A local's roots are fixed at its `let`, so a join naming a
// value it does not name is no new value for it.
struct Player canbe Mut { hp: Int }

struct Team canbe Mut { p: Mut Player }

fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 3 })
    let o = Mut Player { hp: 7 }
    let a = get(squad, 9) ?: o
    proj!(a: squad o)
    a.hp = 5
    println(o.hp)
    let t = Mut Team { p: Mut Player { hp: 1 } }
    let w = get(squad, 9) ?: t.p
    proj!(w: squad t.p)
    w.hp = 2
    let c = size(squad) > 1
    let j = if c { get(squad, 0) ?: unreachable!() } else { o }
    proj!(j: squad o)
    j.hp = 6
    let k = if c { get(squad, 0) ?: Mut Player { hp: 1 } } else { o }
    proj!(k: squad o None)
    k.hp = 6
    let o2 = Mut Player { hp: 8 }
    let b = get(squad, 0) ?: Mut Player { hp: 1 }
    //~ error[var-no-widen:roots]
    b = get(squad, 9) ?: o2
    b.hp = 6
    println(o2.hp)
    let xs = List("a", "b")
    let e = label(4)
    let r = get(xs, 9) ?: e
    //~ type[Str in (xs | e)]
    type?(r)
    let m = if c { get(xs, 0) ?: label(1) } else { e }
    //~ type[Str in (xs | e | None)]
    type?(m)
    println(r)
    println(m)
}

//--- a_join_naming_a_value_is_never_given_away
// [proj-mixed] [proj-consume] A join naming a value is a projection: it is
// never consumed, and a copy of it is a value of one's own.
struct Player canbe Mut { hp: Int }

fn eat(p: Mut Player) [] -> None => !p {}

fn main() [] -> None {
    let squad = Mut List(Mut Player { hp: 3 })
    let o = Mut Player { hp: 7 }
    let u = get(squad, 9) ?: o
    //~ error[proj-consume:moved]
    eat(u)
    eat(copy(u))
}

//--- a_named_root_shares_its_fate
// [proj-mixed] [fate-link] A named value's root shares fate as any root:
// moving or reassigning the value (or what holds a field path) while the
// join lives poisons it; reading it does not.
struct Player canbe Mut { hp: Int }

struct Team canbe Mut { p: Mut Player }

fn eat(p: Mut Player) [] -> None => !p {}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 3 })
    let o = Mut Player { hp: 7 }
    let u = get(squad, 9) ?: o
    eat(o)
    //~ error[fate-poison:shared-root]
    println(u.hp)
    let o2 = Mut Player { hp: 7 }
    let u2 = get(squad, 9) ?: o2
    o2 = Mut Player { hp: 1 }
    //~ error[fate-poison:shared-root]
    println(u2.hp)
    let o3 = Mut Player { hp: 7 }
    let u3 = get(squad, 9) ?: o3
    println(o3.hp)
    u3.hp = 4
    println(o3.hp)
    let t = Mut Team { p: Mut Player { hp: 3 } }
    let w = get(squad, 9) ?: t.p
    t.p = Mut Player { hp: 9 }
    //~ error[fate-poison:shared-root]
    w.hp = 1
    let t2 = Mut Team { p: Mut Player { hp: 3 } }
    let w2 = get(squad, 9) ?: t2.p
    t2 = Mut Team { p: Mut Player { hp: 4 } }
    //~ error[fate-poison:shared-root]
    w2.hp = 1
}

//--- a_named_root_goes_where_its_name_is_a_root
// [proj-mixed] A join naming a value is stored only where its holder names
// that value: a list of `(squad | None)` holds no place in `o`, and a
// struct's root takes both (`Slot(squad | o)`). A list's element type written over one container
// and a named value is the position it is at a `let`, so a write through one read from a list
// naming `o` lands in `squad` or in `o`.
struct Player canbe Mut { hp: Int }

struct Slot(r) canbe Mut {
    at: Mut Player in (r | None)
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 })
    let o = Mut Player { hp: 7 }
    let held: Mut List<Mut Player in (squad | None)> = Mut List()
    //~ error[proj-handle:foreign-place]
    add(held, get(squad, 9) ?: o)
    let named: Mut List<Mut Player in (squad | o)> = Mut List()
    add(named, get(squad, 9) ?: o)
    let h = get(named, 0) ?: unreachable!()
    h.hp = 40
    let s = Mut Slot { at: get(squad, 9) ?: o }
    //~ type[Mut Slot(squad | o)]
    type?(s)
    s.at.hp = 70
    println(o.hp)
}

//--- a_test_of_the_type_a_value_owned_on_some_path_always_has
// [proj-mixed] `v is Str` on a `Str in (xs | None)` is always true: it
// says nothing of which path the value took.
struct Player canbe Mut { hp: Int }

fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn main() [use] -> None {
    use StdConsole()
    let xs = List("a", "b")
    let u = get(xs, 0) ?: label(1)
    //~ warning[proj-mixed:always-true]
    if u is Str {
        println(u)
    }
    let squad = Mut List(Mut Player { hp: 3 })
    let p = get(squad, 0) ?: Mut Player { hp: 1 }
    //~ warning[proj-mixed:always-true]
    if p is Player {
        p.hp = 2
    }
    //~ error[proj-mixed:is-path]
    if u is Str in xs {
        println(u)
    }
}

//--- a_named_value_owned_on_some_path_is_stored_where_its_name_is_a_root
// [proj-mixed] A named value borrowed on one path and owned on the other
// is in its roots or its own name: it fits a slot naming both.
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn main() [use] -> None {
    use StdConsole()
    let xs = List("a", "b")
    let e = get(xs, 9) ?: label(4)
    let named: Mut List<Str in (xs | e)> = Mut List()
    add(named, e)
    let views: Mut List<Str in xs> = Mut List()
    //~ error[proj-type:root-mismatch]
    add(views, e)
    for s in named {
        println(s)
    }
    println(e)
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

//--- a_written_projection_naming_a_value_is_the_inferred_one
// [proj-mixed] A written `Mut T in (c | o)` means what the inferred type means: a root whose local
// holds the projection's own type is that value, so the local is written through, and the type
// asserts as written. Two containers stay no position.
struct Player canbe Mut { hp: Int }

fn main() [] -> None {
    let squad = Mut List(Mut Player { hp: 3 })
    let bench = Mut List(Mut Player { hp: 4 })
    let o = Mut Player { hp: 7 }
    let p: Mut Player in (squad | o) = get(squad, 9) ?: o
    p.hp = 5
    let _u = get(squad, 9) ?: o
    type!(_u: Mut Player in (squad | o))
    //~ type[Mut Player in (squad | o)]
    type?(p)
    let c = size(squad) > 1
    let two: Mut Player in (squad | bench) = if c { get(squad, 0) ?: unreachable!() } else { get(bench, 0) ?: unreachable!() }
    //~ error[proj-handle:several-roots]
    two.hp = 1
}

//--- a_written_value_root_is_checked_and_shares_its_fate
// [proj-mixed] The written value root is checked against the value (another local of the same
// type is no `o`), a parameter is a value root like a local, a projection local is no value of its
// own, and the written local's fate is the inferred one's.
struct Player canbe Mut { hp: Int }

fn eat(p: Player) [] -> Int => !p { return p.hp }

fn other_value(squad: Mut List<Mut Player>) [] -> None => squad: Mut {
    let o = Mut Player { hp: 7 }
    let other = Mut Player { hp: 8 }
    //~ error[proj-local:root-outside]
    let p: Mut Player in (squad | o) = get(squad, 9) ?: other
    p.hp = o.hp
}

fn param_root(squad: Mut List<Mut Player>, o: Mut Player) [] -> None => squad: Mut, o: Mut {
    let p: Mut Player in (squad | o) = get(squad, 9) ?: o
    p.hp = 3
}

fn moved_value(squad: Mut List<Mut Player>) [] -> Int => squad: Mut {
    let o = Mut Player { hp: 1 }
    let p: Mut Player in (squad | o) = get(squad, 9) ?: o
    let k = eat(o)
    //~ error[fate-poison:shared-root]
    return p.hp + k
}

fn mutated_container(squad: Mut List<Mut Player>, o: Mut Player) [] -> Int => squad: Mut, o: Mut {
    let p: Mut Player in (squad | o) = get(squad, 9) ?: o
    add(squad, Mut Player { hp: 0 })
    //~ error[fate-poison:shared-root]
    return p.hp
}
