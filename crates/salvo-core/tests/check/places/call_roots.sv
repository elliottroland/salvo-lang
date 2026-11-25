// [proj-root-subst] A call's parameter and result types name the caller's
// places: each root naming a parameter is the argument's place (or, for a
// view or a projection argument, the roots it lives in), a temporary's own
// roots, or none. So `type?` shows a value's roots after a locator, an
// adaptor, a minted iterator, a join, a `for` element and a field read
// through a view, and `type!` checks them exactly [type-assert].

//--- a_locator_answers_a_projection_into_the_argument
struct Player canbe Mut { name: Str, hp: Int }

fn main() -> None {
    let squad = Mut List(Mut Player { name: "Ann", hp: 3 }, Mut Player { name: "Bo", hp: 9 })
    let p = get(squad, 0) ?: unreachable!()
    //~ type[proj(squad) Mut Player]
    type?(p)
    type!(p: proj(squad) Mut Player)
    //~ error[type-assert:mismatch]
    type!(p: proj(bench) Mut Player)
    p.hp = 4
}

//--- an_adaptor_and_an_iterator_name_the_caller_s_places
struct Player canbe Mut { name: Str, hp: Int }

fn main() -> None {
    let squad = Mut List(Mut Player { name: "Ann", hp: 3 }, Mut Player { name: "Bo", hp: 9 })
    let hurt = filter(squad, (x) -> x.hp < 5)
    //~ type[Mut List<proj(squad) Mut Player>]
    type?(hurt)
    // A projection of a list of projections collapses onto the inner root.
    let first = get(hurt, 0) ?: unreachable!()
    //~ type[proj(squad) Mut Player]
    type?(first)
    let it = iter(hurt)
    //~ type[Mut ListIter<proj(squad) Mut Player>(hurt)]
    type?(it)
    let _n = next(it)
    let _k = first.hp
}

//--- a_join_unions_the_roots_of_its_branches
fn main(c: Bool) -> None {
    let xs = List("a", "b")
    let ys = List("c")
    let g = if c { get(xs, 0) } else { get(ys, 0) }
    //~ type[proj(xs | ys) Str?]
    type?(g)
    let h = get(xs, 1) ?: get(ys, 0) ?: unreachable!()
    //~ type[proj(xs | ys) Str]
    type?(h)
    let _s = size(g ?: "") + size(h)
}

//--- a_for_element_lives_in_what_the_loop_walks
struct Player canbe Mut { name: Str, hp: Int }

fn main() -> None {
    let squad = Mut List(Mut Player { name: "Ann", hp: 3 })
    let hurt = filter(squad, (x) -> x.hp < 5)
    for _e in squad {
        //~ type[proj(squad) Mut Player]
        type?(_e)
    }
    for _e in hurt {
        //~ type[proj(squad) Mut Player]
        type?(_e)
    }
    for _e in iter(hurt) {
        //~ type[proj(squad) Mut Player]
        type?(_e)
    }
}

//--- a_field_read_through_a_view_is_in_its_roots
fn main() -> None {
    let xs = List("a", "b")
    let it = iter(xs)
    let _items = it.items
    //~ type[proj(xs) List<Str>]
    type?(_items)
    // An element reached through a projection keeps its root.
    let _s = get(it.items, 0) ?: unreachable!()
    //~ type[proj(xs) Str]
    type?(_s)
}

//--- a_struct_result_names_the_caller_s_places
struct Pair<A, B>(l, r) {
    first: proj(l) A,
    second: proj(r) B
}

fn zip_heads<T, U>(xs: List<T>, ys: List<U>) -> Pair<T, U>(xs, ys)? {
    let x = get(xs, 0) ?: return None
    let y = get(ys, 0) ?: return None
    return Pair<T, U>(xs, ys) { first: x, second: y }
}

fn main() -> None {
    let names = List("a")
    let ages = List(30)
    let p = zip_heads(names, ages) ?: unreachable!()
    //~ type[Pair<Str, Int>(names, ages)]
    type?(p)
    let _n = p.first
    //~ type[proj(names) Str]
    type?(_n)
}

//--- a_temporary_s_projection_is_lent_within_its_statement
// A temporary is no root: what a call finds in one is used where it is
// found, and its projection names no place of the caller's.
fn names() -> List<Str> {
    return List("a", "b")
}

fn main() [use] -> None {
    use StdConsole()
    println(get(names(), 0) ?: "-")
    let _n = size(get(names(), 1) ?: "")
    //~ type[Int]
    type?(_n)
    // Bound, it would outlive what it is in.
    //~ error[proj-anywhere:temporary]
    let _p = get(names(), 0)
}

//--- a_temporary_is_a_root_no_local_is_in
// [proj-root-temp] A projection into a temporary names it (`proj(names())
// Str`, which no program can write): a place of its own, so a local in
// another root cannot take it, and a container of views in another root
// cannot hold it.
fn names() -> List<Str> {
    return List("a", "b")
}

fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn main() [use] -> None {
    use StdConsole()
    let xs = List("q")
    let keep = get(xs, 0) ?: return
    let out: Mut List<proj(xs) Str> = Mut List()
    when g = get(names(), 0) {
        is Str {
            println(g)
            //~ error[var-no-widen:roots]
            keep = g
            //~ error[proj-type:root-mismatch]
            add(out, g)
        }
        is None {}
    }
    // A temporary a pick in a loop borrows is replaced each turn: a local
    // from outside the loop cannot keep it.
    let saved: proj(xs) Str = get(xs, 0) ?: ""
    let i = 0
    while i < 3 {
        let k = substr(label(i), 0, 1) ?: ""
        if i == 0 {
            //~ error[var-no-widen:assign-mismatch]
            saved = k
        }
        i = i + 1
    }
    // Two temporaries are two roots: a local bound from one is fixed at it,
    // and no annotation can name either.
    let k0 = substr(label(0), 0, 1) ?: ""
    //~ error[var-no-widen:roots]
    k0 = substr(label(1), 0, 1) ?: ""
    // What a re-typed read of a local finds is in the local.
    let ws = List("w")
    let in_ws: Mut List<proj(ws) Str> = Mut List()
    add(in_ws, get((ws: -NonEmpty), 0) ?: unreachable!())
    println(keep)
    println(saved)
    println(k0)
    println(size(in_ws))
    println(size(out))
}

//--- a_projection_argument_stands_for_the_roots_it_lives_in
// Reaching into a projection keeps its root, and an iterator's elements
// live in its source.
struct Player canbe Mut { name: Str, hp: Int }
struct Team canbe Mut { roster: Mut List<Mut Player>, coach: Str }

fn main(league: Mut List<Mut Team>, squad: List<Player>) -> None {
    let team = get(league, 0) ?: return
    let _p = get(team.roster, 0) ?: return
    //~ type[proj(league) Mut Player]
    type?(_p)
    let it = iter(squad)
    let _a = next(it)
    //~ type[proj(squad) Emitted Player | Finished]
    type?(_a)
    // A struct's roots are checked exactly.
    //~ error[type-assert:mismatch]
    type!(it: Mut ListIter<Player>(league))
    type!(it: Mut ListIter<Player>(squad))
}

//--- a_callee_s_names_never_reach_the_caller
// `filter` over a pass is typed by the pass's `: Next<self, proj(l) T>`
// clause, whose `l` is the struct's root: the caller's locals named like
// the callee's parameters and roots are other values.
struct Player canbe Mut { name: Str, hp: Int }

fn main(squad: List<Player>) -> None {
    let l = List("x")
    let list = List("y")
    let p = List("z")
    let pass = iter(squad)
    let _standing = filter(pass, (q) -> q.hp > 0)
    //~ type[Mut List<proj(squad) Player>]
    type?(_standing)
    type!(_standing: Mut List<proj(squad) Player>)
    //~ error[type-assert:mismatch]
    type!(_standing: Mut List<proj(l) Player>)
    let _u = size(l) + size(list) + size(p)
}

//--- a_call_through_a_fn_value_names_the_caller_s_places
fn head(xs: List<Str>) -> proj(xs) Str? {
    return get(xs, 0)
}

fn main(xs: List<Str>, pick: (c: List<Str>) -> proj(c) Str?) -> None {
    let _v = pick(xs)
    //~ type[proj(xs) Str?]
    type?(_v)
    // A declared fn as a value: its result's roots name its own
    // parameter, which a fn type cannot say yet, so they are unsaid, and a
    // binding of a call through it takes them from its fate links.
    let f = head
    let _w = f(xs)
    //~ type[proj(xs) Str?]
    type?(_w)
}

//--- a_when_binding_shares_its_subject_s_fate
// [fate-link] `when v = s { … }` binds the subject's value, so a change to
// what it is in poisons it, as for a `let` of it; a pick over a name leaves
// the name usable.
fn main(xs: Mut List<Str>, name: Str?) -> None {
    when v = get(xs, 0) {
        is Str {
            //~ type[proj(xs) Str]
            type?(v)
            add(xs, "c")
            //~ error[fate-poison:shared-root]
            let _n = size(v)
        }
        is None {}
    }
    let s = name ?: "d"
    let _k = size(s)
    let _j = name
}

//--- a_fn_value_s_list_of_projections_shares_its_argument_s_fate
// [proj-infer] A call through a fn value whose result holds projections in
// its type arguments is typed in the argument's roots, and shares its fate:
// a change to the argument poisons the result.
fn total(d: Mut List<Str>, pick: (c: List<Str>) -> Mut List<proj(c) Str>) -> Int => d: Mut {
    let p = pick(d)
    //~ type[Mut List<proj(d) Str>]
    type?(p)
    add(d, "x")
    //~ error[fate-poison:shared-root]
    return size(p)
}

//--- a_caller_s_root_spelled_like_a_callee_parameter_is_the_caller_s
// `get`'s parameter is `list`: the caller's own `list`, which a type
// argument brings into the result, is not it.
fn main(list: List<Str>) -> None {
    let ws: Mut List<proj(list) Str> = Mut List()
    add(ws, get(list, 0) ?: unreachable!())
    let _w = get(ws, 0) ?: unreachable!()
    //~ type[proj(list) Str]
    type?(_w)
}

//--- a_computed_callee_s_result_is_in_its_arguments
// A call through a fn-typed field, or through any computed callee, borrows
// the arguments its result names, as a call through a local fn value does:
// its result is in their roots.
struct Holder { pick: (c: List<Str>) -> proj(c) Str? }

fn picker() -> (c: List<Str>) -> proj(c) Str? {
    return (c) -> get(c, 0)
}

fn main(d: List<Str>, h: Holder) -> None {
    let _p = h.pick(d)
    //~ type[proj(d) Str?]
    type?(_p)
    let _q = picker()(d)
    //~ type[proj(d) Str?]
    type?(_q)
}

//--- a_struct_literal_names_the_places_its_fields_project
// [proj-root-subst] A literal's root is where its fields' values live: an
// owned place stands for itself, as at a call. A root a spread also gives
// is the spread value's too: `_e`'s one root is in `t` or `s`, `Two(t |
// s)`, which a comma would make two roots.
struct Two(a) {
    first: proj(a) Str
    second: proj(a) Str
}

fn main() -> None {
    let s = "abc"
    let t = "def"
    let d = Two { first: t, second: t }
    //~ type[Two(t)]
    type?(d)
    let _e = Two { ...d, first: s }
    //~ proj[s in .first live, t live]
    proj?(_e)
    //~ type[Two(t | s)]
    type?(_e)
    type!(_e: Two(t | s))
    let d2 = Two { first: t, second: t }
    let _f: Two(s | t) = Two { ...d2, second: s }
    //~ type[Two(t | s)]
    type?(_f)
}

//--- a_root_that_may_be_one_of_several_places_is_a_struct_root
// [proj-root-slot] `t | s` stands where a struct's roots do, nothing else's
// argument.
struct Two(a) {
    first: proj(a) Str
}

fn main() -> None {
    let s = "abc"
    let t = "def"
    //~ error[proj-root-slot:one-of-not-a-root]
    let _l: List<Str>(t | s) = List()
    let _e = Two { first: s }
    let _h = Two { first: t }
}

fn keyed(m: Map<Str, Int>, n: Map<Str, Int>, k: Str) -> None {
    //~ error[proj-root-slot:one-of-not-a-root]
    let _k: KeyOf(m | n) (Str | Int) = k
    //~ error[proj-root-slot:one-of-not-a-root]
    let _j: KeyOf(m | n) Str = k
}

//--- a_root_that_may_be_one_of_several_places_names_places
// [proj-root-slot] Each of the places is a local or a parameter: no slot,
// no `None`.
struct Two(a) {
    first: proj(a) Str
}

fn main() -> None {
    let s = "abc"
    let _e = Two { first: s }
    //~ error[proj-root-slot:one-of-not-a-place]
    let _g: Two(s | None) = _e
}

//--- a_projection_s_roots_are_separated_by_a_bar
// [proj-type] A projection that may be in one of several places names them
// with `|`; a comma is refused.
//~ error[proj-type:roots-comma]
fn pick(xs: List<Str>, ys: List<Str>, left: Bool) -> proj(xs, ys) Str? {
    if left { return get(xs, 0) }
    return get(ys, 0)
}

//--- a_view_returned_with_its_roots_swapped_is_refused
// [proj-root-subst] A literal's roots are the places its fields are given,
// so a result written `Pair(xs, ys)` refuses a literal over `ys` and `xs`
// (until a literal named its owned places, its roots were unsaid and fitted
// any; the Rust backend refused it, `rs-view:unsupported`, and Kotlin ran a
// program whose callers believed `p.first` was in `xs`).
struct Pair<T, U>(a, b) {
    first: proj(a) Mut Array<T>,
    second: proj(b) Mut Array<U>
}

fn pair_up(xs: Mut Array<Int>, ys: Mut Array<Int>) -> Pair<Int, Int>(xs, ys) {
    //~ error[fn-syntax:return-mismatch]
    return Pair { first: ys, second: xs }
}

fn pair_right(xs: Mut Array<Int>, ys: Mut Array<Int>) -> Pair<Int, Int>(xs, ys) {
    return Pair { first: xs, second: ys }
}

fn main() -> None {
    let xs = array_of(1)
    let ys = array_of(2)
    let p = pair_up(xs, ys)
    p.first[0] = 3
    let q = pair_right(xs, ys)
    q.first[0] = 4
}

//--- a_view_held_in_a_field_of_a_rootless_struct_ends_with_what_it_views
// `Held` declares no roots, so the view in its field is read, and
// destructured, in `held`; what the view looks into is reached through
// `held`'s own links, so writing it ends both.
struct Win(s) { xs: proj(s) List<Int>, pos: Int }

struct Held { cur: Win, n: Int }

fn main() -> None {
    let s = Mut List(1, 2)
    let held = Held { cur: Win { xs: s, pos: 0 }, n: 1 }
    let c = held.cur
    //~ type[Win(held)]
    type?(c)
    let { cur: { xs } } = held
    //~ type[proj(held) List<Int>]
    type?(xs)
    add(s, 3)
    //~ error[fate-poison:shared-root]
    let _a = size(c.xs)
    //~ error[fate-poison:shared-root]
    let _b = size(xs)
}
