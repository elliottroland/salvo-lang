// The proof that two mutable handles do not overlap.
//
// A **handle** is a `Mut` view of an element inside a container, such as the
// one a list's `at(xs, i)` answers: a write through it changes the element
// in place. Two handles into one container might name the same element, so
// the compiler refuses to keep two of them live at once, or to pass both to
// one call, until it knows they do not. Testing `d is Disjoint(a)` tells it:
//
// ```
// struct Entity canbe Mut { hp: Int, energy: Int }
//
// fn duel(a: Mut Entity, d: Mut Entity) -> None => a: Mut, d: Mut {
//     a.energy = a.energy - 1
//     d.hp = d.hp - 2
// }
//
// fn fight(squad: List<Mut Entity>, i: Int, j: Int) -> None => squad {
//     let a = at(squad, i) ?: unreachable!()
//     let d = at(squad, j) ?: unreachable!()
//     if d is Disjoint(a) {
//         duel(a, d)                                   // both handles at once
//     }
// }
// ```
//
// The test runs at run time, through a `disjoint(a, b)` function found where
// the claim is tested. For a handle to an element, std's [disjoint] compares
// the handles' identity, not their contents. A write *through* either handle
// keeps the claim, since it is still the same element; binding either name
// to another handle strips it. Handles made inside one expression have no
// name to prove anything about, so bind them with `let` first. The Mutable
// handles topic has the whole story.
// @compilerrules [ref-disjoint]

// Whether [a] and [b] are the **same storage**: two handles of
// one element, or one value seen twice. Not expressible in Salvo, which has
// no identity comparison, so each backend answers it its own way: Kotlin by
// reference (`===`), Rust by address (`std::ptr::eq`), both exact for a
// handle, whose element is never a scalar (`Mut` does not apply to one).
// Private: [disjoint] is the surface, and a name this plain is the user's.
// @compilerrules [ref-disjoint]
intrinsic fn same<T>(a: T, b: T) [] -> Bool => a, b

// Whether two handles name **different elements**: the test `Disjoint`
// runs for a handle to an element, by identity rather than contents.
//
// Two handles of one element are not disjoint, whatever the elements hold;
// two equal elements stored apart are. A type whose values can overlap in
// another way declares its own `disjoint(a, b)` for its values, and that one
// is found instead.
//
// **Meant for handles.** A scalar such as an `Int` has no storage of its own
// to compare, so what this answers for two scalars says nothing.
//
// ```
// struct Entity canbe Mut { hp: Int }
//
// fn apart(squad: List<Mut Entity>) -> Bool => squad {
//     let a = at(squad, 0) ?: unreachable!()
//     let d = at(squad, 1) ?: unreachable!()
//     return disjoint(a, d)                            // true
// }
// ```
// @compilerrules [ref-disjoint]
export fn disjoint<T>(a: T, b: T) [] -> Bool => a, b {
    return !same(a, b)
}

// The claim that a handle does not overlap one particular other handle:
// `d is Disjoint(a)`, bound to `a`.
//
// With it the two handles may be live at once: a write through one leaves
// the other usable, and one call may take both. Two handles of the same
// element fail the test. The claim is about the handles themselves, so it
// holds however they were found: an index into a list, a key into a map, a
// search through a struct of your own.
//
// The test is a `disjoint(a, b)` function for the handles' type, found
// where the claim is tested, so the type reads `Disjoint(a) T` whatever it
// is; for an element it is std's [disjoint].
// @compilerrules [ref-disjoint, fate-elem-distinct, rs-path, qual-depend]
// @compilerknown
export qualifier Disjoint<T>(a: T) for T {
    // Whether [b] does not overlap [a].
    //
    // @param disjoint  found where the claim is tested: the test for the handles' type
    fn qualifies(b: T, a: T, ?disjoint: (T, T) -> Bool) -> Bool {
        return disjoint(a, b)
    }
}
