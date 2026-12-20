// Mutable element handles render as positions into their container
// [proj-handle] [rs-elem-mut] [rs-path] [rs-loc].

//--- elem_mut_handles_render_as_get_mut_and_captured_indices
// [proj-handle] Mutation through element handles of a `List<Mut T>`: a
// statement-scoped one (`bump(get(xs, 0)!)` → an `Option<&mut T>` from `get`), a bound
// one in a callee (a captured-index virtual binding), and reads afterwards
// observing both mutations — the aliasing semantics Kotlin gets natively.
//
// [rs-elem-mut] [rs-path] The three renderings: the container parameter
// arrives `&mut` (element-level `Mut` lends), the statement-scoped handle is
// `get`'s path materialized as `&mut xs[pos]` in place, and the bound handle
// is a captured index re-materialized at every use — never a bound `&mut`.
struct Counter canbe Mut {
    n: Int
}

fn bump(c: Mut Counter) -> None => c: Mut {
    c.n = c.n + 1
}

//~ emits: pub fn poke(xs: &mut Vec<crate::Counter>)
fn poke(xs: List<Mut Counter>) -> None {
    //~ emits: let __h1__: usize = crate::std_core_list::List_get_platform_::<_, crate::seq::Owned>(&*xs, 1i32).expect(
    let h = get(xs, 1) ?: unreachable!()
    //~ emits: xs[__h1__].n = i32::wrapping_add(xs[__h1__].n, 10i32);
    h.n = h.n + 10
    //~ emits: crate::bump(&mut xs[__h1__]);
    bump(h)
}

fn main() [use] {
    use StdConsole()
    let xs: List<Mut Counter> = List(Mut Counter { n: 1 }, Mut Counter { n: 2 })
    // A temporary handle is `get`'s position, read from a shared borrow and
    // only then materialized as the element borrowed `&mut` in place.
    //~ emits: let __h1__: Option<usize> = crate::std_core_list::List_get_platform_::<_, crate::seq::Owned>(&xs, 0i32);
    //~ emits: let __h2__ = __h1__.expect("salvo: value is absent");
    //~|             &mut xs[__h2__]
    bump(get(xs, 0) ?: unreachable!())
    poke(xs)
    let a = get(xs, 0) ?: unreachable!()
    let b = get(xs, 1) ?: unreachable!()
    println("${a.n} ${b.n}")
}

//--- a_search_loop_returns_the_found_position
// [rs-loc] ④a slice 5 — a **search loop** whose element binding is
// returned: in the minting fn's path rendering the `for` over a list becomes
// an *indexed* loop and the binding a captured-index handle, so the found
// **position** travels out [rs-path]. Rust can write this function (NLL accepts an
// `iter_mut` search returning `Option<&mut T>`); what it cannot do is read
// the container while the result is live, which is what the position
// rendering buys — see `examples/borrowing/README.md`.
struct Entity canbe Mut { hp: Int }

fn heal(e: Mut Entity) -> None => e: Mut {
    e.hp = e.hp + 10
}

//~ emits: pub fn wounded(es: &Vec<crate::Entity>) -> Option<usize>
// The position fn is the only rendering.
//~ !emits: Option<&mut crate::Entity>
fn wounded(es: List<Mut Entity>) -> (Mut Entity in es)? {
    //~ emits: for __li1__ in 0..es.len()
    for e in es {
        if e.hp < 10 {
            //~ emits: return Some(__li1__);
            return e
        }
    }
    return None
}

fn main() [use] {
    use StdConsole()
    let es: List<Mut Entity> = List(Mut Entity { hp: 50 }, Mut Entity { hp: 3 })
    // …and the caller materializes it.
    //~ emits: let __h1__: Option<usize> = crate::wounded(&es);
    heal(wounded(es) ?: unreachable!())
    println("${(get(es, 0) ?: unreachable!()).hp} ${(get(es, 1) ?: unreachable!()).hp}")
}

//--- a_mint_into_a_nested_field_paths_through_the_fields
// [rs-path] A user mint whose container is a **nested field** of structs
// that have no accessor of their own: the path fn takes the outer struct
// by shared borrow and answers the list position, and every use indexes the
// same field path (`a.b.c[pos]`) — a statement-scoped handle and a bound
// one alike.
struct Entity canbe Mut { hp: Int }

struct B canbe Mut {
    c: List<Mut Entity>
}

struct A canbe Mut {
    b: B
}

//~ emits: pub fn get(a: &crate::A, mut index: i32) -> Option<usize>
fn get(a: A, index: Int) -> (Mut Entity in a)? {
    return a.b.c.get(index)
}

fn heal(e: Mut Entity) -> None => e: Mut {
    e.hp = e.hp + 10
}

fn main() [use] {
    use StdConsole()
    let a = Mut A { b: Mut B { c: List(Mut Entity { hp: 1 }, Mut Entity { hp: 2 }) } }
    //~ emits: &mut a.b.c[__h2__]
    heal(get(a, 1) ?: unreachable!())
    //~ emits: let __h3__: usize = crate::get(&a, 0i32).expect(
    let h = get(a, 0) ?: unreachable!()
    //~ emits: a.b.c[__h3__].hp = i32::wrapping_add(a.b.c[__h3__].hp, 100i32);
    h.hp = h.hp + 100
    println("${(get(a.b.c, 0) ?: unreachable!()).hp} ${(get(a.b.c, 1) ?: unreachable!()).hp}")
}

//--- ref_handles_render_as_their_container_and_positions
// [proj-anchor] [rs-loc] ④b — a callee whose two handle parameters are
// `in c` of one container parameter takes two element handles that **may
// be the same element**: the handles render as the container once plus a
// position each (two `&mut` into one container cannot coexist), and the
// same-call rule stands down without any disjointness proof.
struct Entity canbe Mut { hp: Int, energy: Int }

//~ emits: pub fn attack(c: &mut Vec<crate::Entity>, __c1_: usize, __c2_: usize)
fn attack(c: List<Mut Entity>, a: Mut Entity in c, d: Mut Entity in c) -> None {
    //~ emits: c[__c1_].energy = i32::wrapping_sub(c[__c1_].energy, 1i32);
    a.energy = a.energy - 1
    d.hp = d.hp - 2
    return None
}

fn main() [use] {
    use StdConsole()
    let es: List<Mut Entity> = List(
        Mut Entity { hp: 10, energy: 5 },
        Mut Entity { hp: 20, energy: 8 })
    let i = 0
    let j = 1
    // Each handle is minted as a position before the container is lent.
    //~ emits: let __q1__ = crate::std_core_list::List_get_platform_::<_, crate::seq::Owned>(&es, i).expect(
    //~ emits: let __c2__ = __q1__;
    //~ emits: crate::attack(&mut es, __c2__, __c4__)
    attack(es, get(es, i) ?: unreachable!(), get(es, j) ?: unreachable!())
    // …and the aliasing case `in c` exists for: one element, both
    // handles.
    attack(es, get(es, i) ?: unreachable!(), get(es, i) ?: unreachable!())
    println("${(get(es, 0) ?: unreachable!()).hp} ${(get(es, 0) ?: unreachable!()).energy} ${(get(es, 1) ?: unreachable!()).hp}")
}

//--- a_ref_anchored_handle_indexes_its_container_parameter
// [proj-anchor] [rs-loc] A handle container that is a **field path** at the
// call: the callee's container parameter is the `&mut` the call lends
// (`&mut squad.members`) and the handles add nothing but an index each — no
// second borrow of the container is synthesized, which made every such call
// E0499 before the defect closed 2026-09-25.
struct Fighter canbe Mut { name: Str, hp: Int, energy: Int }

struct Squad canbe Mut {
    banner: Str,
    members: List<Mut Fighter>
}

// One borrow of the container, two positions — and no `__anchor`, since
// the container is a parameter the callee already has.
//~ emits: pub fn trade(members: &mut Vec<crate::Fighter>, __c1_: usize, __c2_: usize)
//~ !emits: __anchor
fn trade(members: List<Mut Fighter>, one: Mut Fighter in members, other: Mut Fighter in members) -> None {
    //~ emits: members[__c1_].energy = i32::wrapping_sub(members[__c1_].energy, 1i32);
    one.energy = one.energy - 1
    other.energy = other.energy + 1
    return None
}

fn main() [use] {
    use StdConsole()
    let squad = Mut Squad { banner: "red", members: List(
        Mut Fighter { name: "Ada", hp: 30, energy: 4 },
        Mut Fighter { name: "Bo", hp: 8, energy: 9 }) }
    let i = 0
    let j = 1
    //~ emits: crate::trade(&mut squad.members, __c2__, __c4__) };
    //~ emits: let __q1__ = crate::std_core_list::List_get_platform_::<_, crate::seq::Owned>(&squad.members, i).expect(
    trade(squad.members, get(squad.members, i) ?: unreachable!(), get(squad.members, j) ?: unreachable!())
    // …and the aliasing case `in c` exists for: one fighter, both roles.
    trade(squad.members, get(squad.members, i) ?: unreachable!(), get(squad.members, i) ?: unreachable!())
    println("${(get(squad.members, 0) ?: unreachable!()).energy} ${(get(squad.members, 1) ?: unreachable!()).energy}")
}

//--- an_element_picked_with_an_escape_is_a_handle
// [rs-pick-handle] `get(squad, 0) ?: return 0` binds the element's position,
// the escape where it is absent, and resolves it at each use: the reads of
// `squad` beside it share no `&mut` with it, and writes go through it.
struct P canbe Mut { name: Str, hp: Int }

fn read(squad: Mut List<Mut P>) -> Int => squad: Mut {
    //~ emits:     let __h1__: Option<usize> = crate::std_core_list::List_get_platform_::<_, crate::seq::Owned>(&*squad, 0i32);
    //~|     let __h3__: usize = match __h1__ { Some(__l2__) => __l2__, None => { return 0i32; } };
    let p = get(squad, 0) ?: return 0
    let n = size(squad)
    //~ emits: return i32::wrapping_add(squad[__h3__].hp, n);
    return p.hp + n
}

fn write(squad: Mut List<Mut P>) -> Int => squad: Mut {
    let p = get(squad, 0) ?: return 0
    //~ emits: squad[__h3__].hp = 3i32;
    p.hp = 3
    let n = size(squad)
    //~ emits: squad[__h3__].hp = n;
    p.hp = n
    return n
}

fn main() -> None {
}

//--- two_picked_elements_lent_for_reading_are_shared_borrows
// [rs-pick-handle] Picks lent to read-only parameters are shared borrows of
// their list, so one call may take two.
struct P canbe Mut { name: Str, hp: Int }

fn same(a: P, b: P) -> Bool => a, b {
    return a.hp == b.hp
}

fn both(hurt: Mut List<Mut P>) -> Bool => hurt: Mut {
    //~ emits: return crate::same({ let __h1__: Option<usize> = crate::std_core_list::List_get_platform_::<_, crate::seq::Owned>(&*hurt, 0i32); let __l3__ = match __h1__ { Some(__l2__) => __l2__, None => { return false; } }; &hurt[__l3__] }, {
    return same(get(hurt, 0) ?: return false, get(hurt, 1) ?: return false)
}

fn main() -> None {
}

//--- an_element_picked_with_a_default_is_held_shared
// [rs-pick-handle] [rs-proj-held] With a named default the pick is a
// writable projection into the list or the default (`Mut P in (squad |
// d)`), held as its position or the default's name: no borrow is held, so a
// read of the list beside it compiles.
struct P canbe Mut { name: Str, hp: Int }

fn hp(p: P) -> Int {
    return p.hp
}

fn read(squad: Mut List<Mut P>) -> Int => squad: Mut {
    let d = Mut P { name: "d", hp: 50 }
    //~ emits: crate::seq::Held::At(__h2__)
    //~ emits: crate::seq::Held::Name(0)
    let p = get(squad, 5) ?: d
    let n = size(squad)
    let h = hp(p)
    return h + n
}

fn main() -> None {
}

//--- an_element_picked_with_another_element_as_default_is_borrowed_shared
// [rs-pick-handle] `get(squad, i) ?: get(squad, 0) ?: return 0` has no single
// place (the checker lets it only be read), so it is a shared borrow: both
// elements are borrowed `&`, and `size(squad)` beside it compiles.
struct P canbe Mut { name: Str, hp: Int }

fn read(squad: Mut List<Mut P>, i: Int) -> Int => squad: Mut {
    //~ emits: Some(&squad[__h2__])
    let p = get(squad, i) ?: get(squad, 0) ?: return 0
    //~ emits: { match crate::std_core_list::List_get_platform_::<_, crate::seq::Owned>(&*squad, 0i32) { Some(__l3__) => Some(&squad[__l3__]), None => None } }
    let n = size(squad)
    return p.hp + n
}

fn main() -> None {
}

//--- a_pick_inside_another_pick_is_bound_once
// [rs-pick-handle] A nested locator's path is bound in the call's `pre`, and
// the outer locator is lent that path, not the inner pick evaluated again.
struct P canbe Mut { name: Str, hp: Int }
struct Team canbe Mut { members: Mut List<Mut P> }

fn second(teams: Mut List<Mut Team>) -> Int => teams: Mut {
    //~ emits:     let __q3__ = match __h1__ { Some(__l2__) => __l2__, None => { return 0i32; } };
    //~|     let __h4__: Option<usize> = crate::std_core_list::List_get_platform_::<_, crate::seq::Owned>(&teams[__q3__].members, 1i32);
    let p = get((get(teams, 0) ?: return 0).members, 1) ?: return 0
    let n = size(teams)
    return p.hp + n
}

fn main() -> None {
}
