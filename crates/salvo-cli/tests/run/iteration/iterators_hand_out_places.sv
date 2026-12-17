// [iter-yield-proj] [proj-root-slot] An iterator views its source: what it
// hands out lives in the source, so advancing it poisons nothing it handed
// out, and over writable elements it hands out places.

//--- advancing_poisons_nothing_handed_out
struct Player canbe Mut { name: Str, hp: Int }

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "ada", hp: 1 }, Mut Player { name: "bo", hp: 7 })
    let it = iter(squad)
    let a = next(it)
    let b = next(it)
    let c = next(it)
    if a is Some a_some { println(a_some.name) }
    if b is Some b_some { println(b_some.name) }
    println(c is None)
}
//= stdout
//= ada
//= bo
//= true

//--- reading_writable_elements_through_an_iterator
// [rs-iter-place] Read only: Rust reads through the iterator's borrow.
struct Player canbe Mut { name: Str, hp: Int }

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "ada", hp: 1 }, Mut Player { name: "bo", hp: 7 })
    for p in iter(squad) { println("${p.name} ${p.hp}") }
    for p in reversed(squad) { println(p.name) }
}
//= stdout
//= ada 1
//= bo 7
//= bo
//= ada

//--- writing_through_an_iterators_elements
// [iter-for-elem-write] [rs-iter-place] A walk writes through what it finds;
// on Rust a written walk steps through positions in its source.
struct Player canbe Mut { name: Str, hp: Int }

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "ada", hp: 1 }, Mut Player { name: "bo", hp: 7 })
    for p in iter(squad) { p.hp = p.hp + 1 }
    let it = reversed(squad)
    for p in it { p.hp = p.hp * 10 }
    for p in squad { println("${p.name} ${p.hp}") }
}
//= stdout
//= ada 20
//= bo 80

//--- an_adaptor_hands_out_what_its_source_does
// [iter-yield-proj] An adaptor holds the view it was given: its elements are
// the source's own, read through on both backends, over a named list and
// over a temporary the loop keeps alive.
struct Player canbe Mut { name: Str, hp: Int }

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "ada", hp: 3 }, Mut Player { name: "bo", hp: 7 }, Mut Player { name: "cy", hp: 1 })
    for p in filtering(iter(squad), (q) -> q.hp < 5) { println(p.name) }
    for p in taking(iter(squad), 2) { println("${p.name} ${p.hp}") }
    for p in taking(filtering(iter(squad), (q) -> q.hp < 5), 1) { println(p.name) }
    for p in skipping_while(iter(squad), (q) -> q.hp < 5) { println(p.name) }
    let names = List("x", "y", "z")
    for n in taking(filtering(iter(names), (s) -> s != "x"), 3) { println(n) }
    for p in filtering(iter(List(Mut Player { name: "dee", hp: 2 })), (q) -> q.hp < 5) { println(p.name) }
    println("${count(filtering(iter(squad), (q) -> q.hp < 5))}")
}
//= stdout
//= ada
//= cy
//= ada 3
//= bo 7
//= ada
//= bo
//= cy
//= y
//= z
//= dee
//= 2

//--- a_bound_iterator_given_to_an_adaptor_and_detached
// [iter-yield-proj] A view bound to a local travels into the adaptor that
// takes it over, and back out through `detach`.
struct Player canbe Mut { name: Str, hp: Int }

fn main() [use] {
    use StdConsole()
    let xs = List(1, 2, 3, 4, 5)
    let first = taking(iter(xs), 2)
    for x in first { println("${x}") }
    let rest = detach(first)
    println("${count(rest)} more")
    let squad = Mut List(Mut Player { name: "ada", hp: 3 }, Mut Player { name: "bo", hp: 7 })
    let it = iter(squad)
    let hurt = filtering(it, (q) -> q.hp < 5)
    for p in hurt { println(p.name) }
}
//= stdout
//= 1
//= 2
//= 3 more
//= ada

//--- writing_through_an_adaptors_elements
// [iter-for-elem-write] [rs-root-bundle] An adaptor's element is a place in
// the source: the write lands in `squad` (on Rust, a position the adaptor's
// callbacks resolve in the root its steps are handed).
struct Player canbe Mut { name: Str, hp: Int }

fn heal(p: Mut Player) -> None { p.hp = p.hp + 100 }

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "ada", hp: 3 }, Mut Player { name: "bo", hp: 7 }, Mut Player { name: "cy", hp: 1 })
    for p in filtering(iter(squad), (q) -> q.hp < 5) { p.hp = 10 }
    for p in taking(iter(squad), 1) { heal(p) }
    for p in squad { println("${p.name} ${p.hp}") }
}
//= stdout
//= ada 110
//= bo 7
//= cy 10

//--- writing_through_what_next_answers
// [iter-for-elem-write] [rs-iter-place] `next` over writable elements
// answers a place in the source; on Rust a position in it.
struct Player canbe Mut { name: Str, hp: Int }

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "ada", hp: 1 }, Mut Player { name: "bo", hp: 7 })
    let it = iter(squad)
    let a = next(it)
    if a is Some a_some { a_some.hp = 50 }
    let b = next(it)
    if b is Some b_some { b_some.hp = b_some.hp + 1 }
    for p in squad { println("${p.name} ${p.hp}") }
}
//= stdout
//= ada 50
//= bo 8

//--- each_mut_writes_through_a_walk
// [iter-yield-proj] [rs-iter-place] `each_mut` hands each element to a
// callback that writes it in place: over a list of places and a list itself,
// a list of positions, a reversed walk, and with a named fn.
struct Player canbe Mut { name: Str, hp: Int }

fn heal(p: Mut Player) -> None { p.hp = p.hp + 1 }

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "ada", hp: 1 }, Mut Player { name: "bo", hp: 7 })
    each_mut(iter(squad), (p) -> { p.hp = p.hp + 1 })
    each_mut(reversed(squad), (p) -> heal(p))
    let hurt = filter(squad, (q) -> q.hp < 5)
    each_mut(iter(hurt), (p) -> { p.hp = p.hp * 100 })
    for p in iter(hurt) { p.hp = p.hp + 2 }
    let it = iter(hurt)
    let a = next(it)
    if a is Some a_some { heal(a_some) }
    for p in squad { println("${p.name} ${p.hp}") }
}
//= stdout
//= ada 303
//= bo 9

//--- each_mut_over_an_adaptor
// [iter-yield-proj] [rs-root-bundle] `each_mut` over an adaptor writes the
// places it lets through, and over a walk bound first.
struct Player canbe Mut { name: Str, hp: Int }

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "ada", hp: 1 }, Mut Player { name: "bo", hp: 7 })
    each_mut(filtering(iter(squad), (q) -> q.hp < 5), (p) -> { p.hp = 50 })
    let it = iter(squad)
    each_mut(it, (p) -> { p.hp = p.hp + 1 })
    for p in squad { println("${p.name} ${p.hp}") }
}
//= stdout
//= ada 51
//= bo 8

//--- two_slots_over_one_root_share_one_bundle_entry
// [rs-root-bundle] The adaptor's slot (`?i`) and the element's (`?e`) both
// bind `squad`, through a chain of two adaptors and into a fn of the
// program's own with two callbacks over the elements: Rust passes `squad`
// once, as the bundle every callback and step is handed.
struct Player canbe Mut { name: Str, hp: Int }

fn both<It, T, [E]>(it: Mut It(?i), f: (x: Mut T) [E] -> None, g: (x: T) [E] -> None, ?Next<It, Mut T in ?e, [E]>) [E] -> None => it: Mut {
    for x in it {
        f(x)
        g(x)
    }
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "ada", hp: 1 }, Mut Player { name: "bo", hp: 7 }, Mut Player { name: "cy", hp: 2 })
    each_mut(taking(filtering(iter(squad), (q) -> q.hp < 5), 1), (p) -> { p.hp = p.hp + 40 })
    both(filtering(iter(squad), (q) -> q.hp > 5), (p) -> { p.hp = p.hp * 2 }, (p) -> println("saw ${p.name}"))
    for p in reversed(squad) { p.hp = p.hp + 1 }
    for p in squad { println("${p.name} ${p.hp}") }
}
//= stdout
//= saw ada
//= saw bo
//= ada 83
//= bo 15
//= cy 3

//--- an_adaptors_own_values_are_no_places
// [rs-iter-place] [rs-root-bundle] `mapping` answers values of its own, so
// writing one leaves the source alone, and its walk stays a borrow; on Rust
// the pass is dropped as the loop ends, so the list may be written after it.
struct Player canbe Mut { name: Str, hp: Int }

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "ada", hp: 1 }, Mut Player { name: "bo", hp: 7 })
    for m in mapping(iter(squad), (q) -> Mut Player { name: q.name, hp: 0 }) {
        m.hp = 3
        println("${m.name} ${m.hp}")
    }
    for p in filtering(iter(squad), (q) -> q.hp > 5) { println("big ${p.name}") }
    for p in squad { p.hp = p.hp + 1 }
    for p in squad { println("${p.name} ${p.hp}") }
}
//= stdout
//= ada 3
//= bo 3
//= big bo
//= ada 2
//= bo 8

//--- a_step_of_any_name_hands_out_places
// [iter-hands-out] [rs-iter-place] Which fn hands out places is read off its
// signature, whatever it is called: `skip_one` advances a list's walk and
// answers what it walks, so over writable elements it answers places in the
// source, as `next` does; on Rust a walk it steps is held as positions.
struct Player canbe Mut { name: Str, hp: Int }

fn skip_one<T>(p: Mut ListIter<T in ?root>(?l)) [] -> (T in ?root & ?l)? => p: Mut {
    let _ = next(p)
    return next(p)
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "ada", hp: 1 }, Mut Player { name: "bo", hp: 7 }, Mut Player { name: "cy", hp: 2 })
    let it = iter(squad)
    let a = skip_one(it)
    if a is Some a_some { a_some.hp = 50 }
    let b = skip_one(it)
    println(b is None)
    for p in squad { println("${p.name} ${p.hp}") }
}
//= stdout
//= true
//= ada 1
//= bo 50
//= cy 2

//--- a_walk_of_ones_own_hands_out_places
// [iter-hands-out] [rs-iter-place] A walk of the program's own, stepped by a
// fn not called `next`: what it answers over writable elements is a place in
// the list. On Rust it is held as positions as std's walk is, read off its
// maker's signature, over a list and over a list of positions alike.
struct Player canbe Mut { name: Str, hp: Int }

struct Walk<T>(l) canbe Mut {
    items: List<T> in l
    at: Int
}

fn walk<T>(list: List<T in ?root>) [] -> Mut Walk<T in ?root>(list) => list {
    return Mut Walk<T in root> { items: list, at: 0 }
}

fn step<T>(p: Mut Walk<T in ?root>(?l)) [] -> (T in ?root & ?l)? => p: Mut {
    let elem = get(p.items, p.at)
    if elem is None {
        return None
    }
    p.at = p.at + 1
    return elem
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "ada", hp: 1 }, Mut Player { name: "bo", hp: 7 })
    let w = walk(squad)
    let a = step(w)
    if a is Some a_some { a_some.hp = 50 }
    let b = step(w)
    if b is Some b_some { b_some.hp = b_some.hp + 1 }
    let hurt = filter(squad, (q) -> q.hp < 10)
    let v = walk(hurt)
    let c = step(v)
    if c is Some c_some { c_some.hp = c_some.hp + 100 }
    for p in squad { println("${p.name} ${p.hp}") }
}
//= stdout
//= ada 50
//= bo 108

//--- walks_over_a_list_of_positions
// [rs-iter-place] [rs-pos-list] Walks over a list of places (`filter`'s
// answer): written through, front to back and back to front, stepped by hand,
// and enumerated, the pair's element read through; on Rust every one is a
// walk of the positions themselves, each step copying its position out.
struct Player canbe Mut { name: Str, hp: Int }

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "ada", hp: 3 }, Mut Player { name: "bo", hp: 7 }, Mut Player { name: "cy", hp: 1 })
    let hurt = filter(squad, (q) -> q.hp < 5)
    for p in iter(hurt) { p.hp = p.hp + 10 }
    for p in reversed(hurt) { println(p.name) }
    let it = reversed(hurt)
    let a = next(it)
    if a is Some a_some { a_some.hp = a_some.hp * 2 }
    for e in enumerate(hurt) { println("${e.index} ${e.elem.name} ${e.elem.hp}") }
    for e in enumerate_rev(hurt) {
        let f = e
        println("${f.index} ${f.elem.name}")
    }
    for p in squad { println("${p.name} ${p.hp}") }
}
//= stdout
//= cy
//= ada
//= 0 ada 13
//= 1 cy 22
//= 1 cy
//= 0 ada
//= ada 13
//= bo 7
//= cy 22

//--- the_list_a_walk_is_over_is_found_once
// [rs-iter-place] The list a walk is over is found where the walk is made:
// an index written inside the loop moves neither the walk nor the elements
// it hands out (on Rust each step finds the list again, so the index is
// evaluated once, ahead of the walk).
struct Player canbe Mut { name: Str, hp: Int }

fn main() [use] {
    use StdConsole()
    let rows = array_of(Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 2 }), Mut List(Mut Player { name: "c", hp: 3 }, Mut Player { name: "d", hp: 4 }))
    let r = 0
    if r is Idx(rows) {
        for p in iter(rows[r]) {
            p.hp = p.hp + 10
            r = 1
        }
    }
    for u in rows { for p in u { println("${p.name} ${p.hp}") } }
}
//= stdout
//= a 11
//= b 12
//= c 3
//= d 4

//--- a_step_of_the_program_s_own_filled_by_name
// [implicit-infer] `next = step` at callees whose callbacks are generic in
// the element: the fill teaches the element only once the walk's type is
// known, so what it reads back before (`It` as `ListIter<Mut ?>`) binds
// nothing, and the lambdas are typed `Mut Player`.
struct Player canbe Mut { name: Str, hp: Int }

fn both<It, T, [E]>(it: Mut It(?i), f: (x: Mut T) [E] -> None, g: (x: T) [E] -> None, ?Next<It, Mut T in ?e, [E]>) [E] -> None => it: Mut {
    for x in it {
        f(x)
        g(x)
    }
}

fn step<T>(p: Mut ListIter<T in ?root>(?l)) [] -> (T in ?root & ?l)? => p: Mut {
    return next(p)
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "ada", hp: 1 }, Mut Player { name: "bo", hp: 7 })
    both(iter(squad), (p) -> { p.hp = p.hp * 2 }, (p) -> println("saw ${p.name}"), next = step)
    each_mut(iter(squad), (p) -> { p.hp = p.hp + 1 }, next = step)
    for p in squad { println("${p.name} ${p.hp}") }
}
//= stdout
//= saw ada
//= saw bo
//= ada 3
//= bo 15
