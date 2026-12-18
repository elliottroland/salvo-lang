// Root slots in the types: what a slot binds at a call, and the fate links
// the bound type's roots carry.

//--- slot_join_names_every_root
// [proj-root-slot] [fate-link] A slot used twice binds the join of both
// arguments' roots, and the result's fate links reach each of them: a
// write to either root, then a use of the pick, is refused.
struct Player canbe Mut { name: Str, hp: Int }

fn pick<T>(a: T in ?r, b: T in ?r, first: Bool) -> T in ?r {
    //~ warning[assert-fn:todo]
    return todo!()
}

fn across(squad: Mut List<Mut Player>, other: Mut List<Mut Player>, c: Bool) -> None => squad: Mut, other: Mut {
    let p = get(squad, 0) ?: return
    let q = get(other, 0) ?: return
    let w = pick(p, q, c)
    //~ type[Mut Player in (squad | other)]
    type?(w)
    add(other, Mut Player { name: "n", hp: 2 })
    //~ error[fate-poison:shared-root]
    let _hp = w.hp
}

fn with_owned(squad: Mut List<Mut Player>, d: Mut Player, c: Bool) -> None => squad: Mut, d: Mut {
    let p = get(squad, 0) ?: return
    let x = pick(p, d, c)
    // A slot's join over a container and an owned place is the position a written
    // `Mut Player in (squad | d)` is: a write through it lands in `squad` or in `d`.
    proj!(x: squad d)
    x.hp = 4
    d.hp = 3
    //~ error[fate-poison:shared-root]
    let _hp = x.hp
}

fn owned_temporaries(c: Bool) -> None {
    let o = pick(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 2 }, c)
    //~ type[Mut Player]
    type?(o)
    let _o = o
}

//--- slot_join_of_a_container_and_a_named_value_stays_read_only_elsewhere
// [proj-mixed] [proj-root-slot] A slot's join is a position over one container and
// writable named values only: a read-only value, a projection of another container, and a
// second container's slot keep the join read-only.
struct Player canbe Mut { name: Str, hp: Int }

fn pick<T>(a: T in ?r, b: T in ?r, first: Bool) -> T in ?r {
    //~ warning[assert-fn:todo]
    return todo!()
}

fn three<T>(a: T in ?r, b: T in ?r, o: T in ?s, first: Bool) -> T in (?r | ?s) {
    //~ warning[assert-fn:todo]
    return todo!()
}

fn read_only_value(squad: Mut List<Mut Player>, d: Player, c: Bool) -> None => squad: Mut {
    let p = get(squad, 0) ?: return
    let x = pick(p, d, c)
    //~ type[Player in (squad | d)]
    type?(x)
    //~ error[proj-readonly:field-write]
    x.hp = 4
}

fn two_containers(squad: Mut List<Mut Player>, other: Mut List<Mut Player>, d: Mut Player, c: Bool) -> None => squad: Mut, other: Mut, d: Mut {
    let p = get(squad, 0) ?: return
    let q = get(other, 0) ?: return
    let x = three(p, d, q, c)
    //~ type[Mut Player in (squad | d | other)]
    type?(x)
    //~ error[proj-handle:several-roots]
    x.hp = 4
}

fn projection_value(squad: Mut List<Mut Player>, other: Mut List<Mut Player>, c: Bool) -> None => squad: Mut, other: Mut {
    let p = get(squad, 0) ?: return
    let d = get(other, 0) ?: return
    let x = pick(p, d, c)
    //~ error[proj-handle:several-roots]
    x.hp = 4
}

//--- slot_types_at_calls
// [proj-root-slot] [proj-root-subst] What a slot binds, as `type?` reports
// it: a type variable binds the element, the slot its roots, and the
// result names them (collapsed: `hurt`'s elements are in `squad`). A slot
// against a mixed union binds arm by arm (`map`'s `U in ?u` collects
// both kinds; `remove_first` keeps both arms).
struct Player canbe Mut { name: Str, hp: Int }

fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn reads(squad: Mut List<Mut Player>) -> None => squad: Mut {
    let hurt = filter(squad, (p) -> p.hp < 5)
    let _g = get(hurt, 0)
    //~ type[(Mut Player in squad)?]
    type?(_g)
    let _f = first(hurt)
    //~ type[(Mut Player in squad)?]
    type?(_f)
    let _it = iter(hurt)
    //~ type[Mut ListIter<Mut Player in squad>(hurt)]
    type?(_it)
    let _names = map(hurt, (p) -> p.name)
    //~ type[Mut List<Str>]
    type?(_names)
    let _r = remove_first(hurt)
    //~ type[(Mut Player in squad)?]
    type?(_r)
}

fn copies(xs: List<Str>) -> None {
    let _c = copy(get(xs, 0))
    //~ type[Str?]
    type?(_c)
}

// [union-root] A union generic over a root binds the slot through its arms.
type Text(l) = View (Str in l) | Owned Str

fn mixed(xs: List<Str>) -> None {
    let ms: Mut List<Text(xs)> = Mut List()
    add(ms, View(get(xs, 0) ?: unreachable!()))
    add(ms, Owned label(3))
    let _both = map(ms, (v) -> v)
    //~ type[Mut List<Text(xs)>]
    type?(_both)
    let _rm = remove_first(ms)
    //~ type[Text(xs)?]
    type?(_rm)
}

//--- slot_join_refuses_what_the_container_does_not_hold
// [proj-root-slot] [proj-type-arg] `add(hurt, …)` binds `hurt`'s slot from
// both arguments: an owned temporary is not a projection into `squad`, and a
// place in `other` joins `{squad, other}`, which `hurt`'s exact element type
// refuses.
struct Player canbe Mut { name: Str, hp: Int }

fn adds(squad: Mut List<Mut Player>, other: Mut List<Mut Player>) -> None => squad: Mut, other: Mut {
    let hurt = filter(squad, (p) -> p.hp < 5)
    //~ error[proj-handle:owned-in-positions]
    add(hurt, Mut Player { name: "n", hp: 1 })
    let o = get(other, 0) ?: return
    //~ error[proj-handle:foreign-place]
    add(hurt, o)
}

//--- a_join_in_one_container_keeps_the_position
// [proj-root-slot] [proj-handle] Two positions in one container join to a
// position in it (the kind join: `ref` for one root), which a write may go
// through; an owned value stored into a list of positions is in no
// container, named or not; a pick of a projection and a temporary may be
// the temporary, so it is not bound.
struct Player canbe Mut { name: Str, hp: Int }

fn pick<T>(a: T in ?r, b: T in ?r, first: Bool) -> T in ?r {
    //~ warning[assert-fn:todo]
    return todo!()
}

fn one(squad: Mut List<Mut Player>, c: Bool) -> None => squad: Mut {
    let a = get(squad, 0) ?: return
    let b = get(squad, 1) ?: return
    let w = pick(a, b, c)
    //~ type[Mut Player in squad]
    type?(w)
    w.hp = 3
}

fn named(squad: Mut List<Mut Player>, d: Mut Player) -> None => squad: Mut, !d {
    let hurt = filter(squad, (p) -> p.hp < 5)
    //~ error[proj-handle:owned-in-positions]
    add(hurt, d)
}

fn temp(squad: Mut List<Mut Player>, c: Bool) -> None => squad: Mut {
    let a = get(squad, 0) ?: return
    //~ error[proj-anywhere:temporary]
    let _w = pick(a, Mut Player { name: "t", hp: 1 }, c)
}

//--- a_mixed_list_of_positions_takes_an_owned_value
// [proj-root-slot] [proj-mixed] A list whose element type has an owned arm
// takes an owned value there: only a slot of positions alone refuses one.
struct Player canbe Mut { name: Str, hp: Int }

type Slot(l) = Kept (Mut Player in l) | Own Mut Player

fn mixed(squad: Mut List<Mut Player>) -> None => squad: Mut {
    let ms: Mut List<Slot(squad)> = Mut List()
    add(ms, Own(Mut Player { name: "o", hp: 1 }))
    let _n = size(ms)
}

//--- a_write_through_several_roots_is_refused
// [proj-handle] A pick across two containers may be in either, so a
// write through it is refused with its own message; reads stay valid, and a
// read of one container between two reads of the pick ends nothing.
struct Player canbe Mut { name: Str, hp: Int }

fn pick<T>(a: T in ?r, b: T in ?r, first: Bool) -> T in ?r {
    //~ warning[assert-fn:todo]
    return todo!()
}

fn write(squad: Mut List<Mut Player>, other: Mut List<Mut Player>, c: Bool) -> None => squad: Mut, other: Mut {
    let p = get(squad, 0) ?: return
    let q = get(other, 0) ?: return
    let p2 = pick(p, q, c)
    //~ error[proj-handle:several-roots]
    p2.hp = 1
}

fn read(squad: Mut List<Mut Player>, other: Mut List<Mut Player>, c: Bool) -> Int => squad: Mut, other: Mut {
    let p = get(squad, 0) ?: return 0
    let q = get(other, 0) ?: return 0
    let p2 = pick(p, q, c)
    let a = p2.hp
    let n = size(squad)
    return a + n + p2.hp
}

//--- a_copy_of_a_mixed_value_is_one_owned_type
// [proj-mixed] [proj-root-slot] `copy` binds its slot arm by arm, so a mixed
// value's arms, alike but for the borrow, copy into one owned type.
fn mixed(xs: List<Str>, w: Str, i: Int) -> None {
    let m = get(xs, i) ?: w
    let _c = copy(m)
    //~ type[Str]
    type?(_c)
    let o = get(xs, i)
    let _n = copy(o)
    //~ type[Str?]
    type?(_n)
}

//--- an_effect_members_slot_binds_as_a_fns
// [proj-root-slot] [fate-link] An effect member's slots bind from the call's
// slot entries, as a fn's: the join with an owned place standing for itself,
// and the result's fate links reaching each root.
struct Player canbe Mut { name: Str, hp: Int }

effect Pick {
    fn both<T>(a: T in ?k, b: T in ?k) -> T in ?k => a, b
}

fn with_owned(squad: Mut List<Mut Player>, d: Mut Player) [Pick] -> None => squad: Mut, d: Mut {
    let p = get(squad, 0) ?: return
    let x = both(p, d)
    proj!(x: squad d)
    d.hp = 3
    //~ error[fate-poison:shared-root]
    let _hp = x.hp
}

//--- a_written_root_override_is_checked_against_the_arguments
// [proj-root-slot] `root = x` binds the slot to `x`'s place, an explicit
// entry: the arguments' bindings must be that root (a root they are not
// in, or an owned place standing for itself, is refused), its value must
// be a local or a parameter, and a result writing the slot borrows `x`.
struct Player canbe Mut { name: Str, hp: Int }

fn total<T>(list: List<T in ?root>, f: (x: T) -> Int) -> Int {
    let sum = 0
    for x in list { sum = sum + f(x) }
    return sum
}

fn first_or<T>(list: List<T in ?root>, d: T in ?root) -> T in ?root {
    //~ warning[assert-fn:todo]
    return todo!()
}

fn uses(squad: Mut List<Mut Player>, other: Mut List<Mut Player>) -> None => squad: Mut, other: Mut {
    let hurt = filter(squad, (p) -> p.hp < 5)
    let _m = total(hurt, (q) -> q.hp, root = squad)
    //~ error[proj-root-slot:override-disagrees]
    let _k = total(hurt, (q) -> q.hp, root = other)
    //~ error[proj-root-slot:override-not-a-root]
    let _j = total(hurt, (q) -> q.hp, root = 3)
    let mine = List<Mut Player>()
    //~ error[proj-root-slot:override-disagrees]
    let _o = total(mine, (q) -> q.hp, root = squad)
}

fn owned_place(squad: Mut List<Mut Player>, d: Mut Player) -> None => squad: Mut, d: Mut {
    let hurt = filter(squad, (p) -> p.hp < 5)
    // `d` stands for its own place beside `hurt`'s elements: the slot is
    // `{squad, d}`, not `squad`.
    //~ error[proj-root-slot:override-disagrees]
    let _w = first_or(hurt, d, root = squad)
}

fn view<T>(x: T in ?r) -> T in ?r => x {
    //~ warning[assert-fn:todo]
    return todo!()
}

fn mixed(xs: List<Str>, w: Str, i: Int) -> None {
    // A mixed value's owned arm is in `m` itself, so `r = xs` does not say
    // where the argument is.
    let m = get(xs, i) ?: w
    //~ error[proj-root-slot:override-disagrees]
    let _v = view(m, r = xs)
}

fn agrees(squad: Mut List<Mut Player>) -> None => squad: Mut {
    // An override that agrees changes nothing: the position stays one.
    let a = get(squad, 0) ?: return
    let v = view(a, r = squad)
    //~ type[Mut Player in squad]
    type?(v)
    v.hp = 2
}

fn borrows(squad: Mut List<Mut Player>) -> None => squad: Mut {
    let hurt = filter(squad, (p) -> p.hp < 5)
    let p = get(squad, 0) ?: return
    let w = first_or(hurt, p, root = squad)
    //~ type[Mut Player in squad]
    type?(w)
    add(squad, Mut Player { name: "z", hp: 1 })
    //~ error[fate-poison:shared-root]
    let _hp = w.hp
}

//--- an_owned_list_of_obligations_binds_its_slot_to_none
// [proj-root-slot] [linear-container] A list of linear elements at
// `List<X in ?r>` binds `?r := None` and `X` to the element: the call
// reads the list and its elements stay in it, owed by the caller, which
// still drains it.
linear struct Token { id: Int }

fn spend(t: Token) [] -> None => !t {
}

fn count<X canbe linear>(xs: List<X in ?r>) [] -> Int => xs {
    return size(xs)
}

fn first_id(xs: List<Token in ?r>) [] -> Int => xs {
    let t = get(xs, 0) ?: return 0
    return t.id
}

fn reads_then_drains() [] -> Int {
    let queue: Mut List<Token> = Mut List()
    add(queue, Token { id: 1 })
    let n = count(queue)
    let i = first_id(queue)
    drain(queue, spend)
    return n + i
}

//--- a_set_of_writable_places_is_refused_through_the_slot
// [generic-canbe-mut] [proj-root-slot] `to_set`'s `T` binds the element
// (`Mut Unit`); the slot pattern instantiated (`ref(units) Mut Unit`, a
// writable place) is what the set would hash, so the call is refused. A set
// of read-only views is a key.
struct Unit canbe Mut { name: Str, hp: Int }

fn hash(u: Unit) [] -> Long {
    return hash(u.name)
}

fn eq(a: Unit, b: Unit) [] -> Bool {
    return a.name == b.name
}

fn sets(words: List<Str>, units: Mut List<Mut Unit>) [] -> Int => units: Mut {
    let long = filter(words, (w) -> size(w) > 3)
    let s = to_set(long)
    let hurt = filter(units, (u) -> u.hp < 5)
    //~ error[generic-canbe-mut:binds-mut]
    let t = to_set(hurt)
    return size(s) + size(t)
}

//--- a_pick_with_its_natural_body_answers_its_arguments_places
// [proj-root-slot] [deduce-default] `pick` written as it reads: returning a
// parameter `a: T in ?r` as the `T in ?r` result answers its place,
// so `a` and `b` stay kept. A pick of two places in one container is
// written through; a pick across two containers is read, and a write
// through it is refused (`proj-handle:several-roots`).
struct Player canbe Mut { name: Str, hp: Int }

fn pick<T>(a: T in ?r, b: T in ?r, first: Bool) -> T in ?r {
    if first {
        return a
    }
    return b
}

fn within(squad: Mut List<Mut Player>, c: Bool) -> None => squad: Mut {
    let p = get(squad, 0) ?: return
    let q = get(squad, 1) ?: return
    let w = pick(p, q, c)
    //~ type[Mut Player in squad]
    type?(w)
    w.hp = 9
}

fn across(squad: Mut List<Mut Player>, other: Mut List<Mut Player>, c: Bool) -> Int => squad: Mut, other: Mut {
    let p = get(squad, 0) ?: return 0
    let q = get(other, 0) ?: return 0
    let w = pick(p, q, c)
    let hp = w.hp
    //~ error[proj-handle:several-roots]
    w.hp = 1
    return hp
}

//--- a_struct_roots_slot_over_a_variable_is_a_projection_the_fn_answers
// [proj-root-slot] A slot bound to a struct's root (`Walk<…>(?l)`) is no
// type variable's own slot, even written over one (`T in ?l`): the
// result answers places in the walked list, so a shape change of the list
// ends it.
struct Walk<T>(l) canbe Mut {
    items: List<T> in l
    at: Int
}

fn walk<T>(xs: List<T in ?root>) -> Mut Walk<T in ?root>(xs) => xs {
    return Mut Walk { items: xs, at: 0 }
}

fn step<T>(p: Mut Walk<T in ?root>(?l)) -> (T in ?l)? => p: Mut {
    let elem = get(p.items, p.at)
    p.at = p.at + 1
    return elem
}

fn main() [use] -> None {
    use StdConsole()
    let xs = Mut List("a", "b")
    let w = walk(xs)
    let e = step(w) ?: return
    println(e)
    add(xs, "c")
    //~ error[fate-poison:shared-root]
    println(e)
}

//--- a_slot_only_writable_locator_lends_its_argument
// [proj-root-slot] [proj-handle] A writable result rooted only by a slot the
// parameter writes (`Mut P in ?r`, a position once `positions` has run)
// answers a place in that argument: the result is the source's element.
struct P canbe Mut { hp: Int }

fn same(p: Mut P in ?r) -> Mut P in ?r {
    return p
}

fn main() -> None {
    let ys = Mut List(Mut P { hp: 1 })
    //~ error[fate-poison:loop-source]
    for i in indices(ys) {
        let a = get(ys, i)
        let b = same(a)
        //~ type[Mut P in ys]
        type?(b)
        b.hp = 4
        add(ys, Mut P { hp: 2 })
        //~ error[fate-poison:shared-root]
        let _g = b.hp
    }
}

//--- a_join_of_handles_in_two_roots_is_read_only
// [proj-handle] [proj-type-var] A position is in one container: two handles
// in different roots joined at a consumed bare `T` are a read-only
// projection of both, `Mut` kept, and a write through it is refused.
struct Player canbe Mut { name: Str, hp: Int }

fn pk<T>(a: T, b: T, c: Bool) -> T => !a, !b {
    if c {
        return a
    }
    return b
}

fn main() -> None {
    let squad = Mut List(Mut Player { name: "a", hp: 1 })
    let bench = Mut List(Mut Player { name: "z", hp: 9 })
    let p = get(squad, 0) ?: return
    let q = get(bench, 0) ?: return
    let r = pk(p, q, true)
    //~ type[Mut Player in (squad | bench)]
    type?(r)
    //~ error[proj-handle:several-roots]
    r.hp = 4
}
