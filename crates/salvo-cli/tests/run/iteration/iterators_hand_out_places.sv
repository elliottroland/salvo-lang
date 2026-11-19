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
    if a is Emitted { println(a.name) }
    if b is Emitted { println(b.name) }
    println(c is Finished)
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
// BACKENDS: kotlin
// [iter-for-elem-write] A walk writes through what it finds; on Rust an
// iterator holds a borrow of its source, not positions (`rs-iter-place`).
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
