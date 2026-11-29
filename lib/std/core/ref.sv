// The proof that two writable projections do not overlap.
//
// A **writable projection** is a view of an element inside a container
// that may be written through, such as the one `get(xs, i)` answers on a
// `List<Mut X>`: a write through it changes the element in place. Two
// projections into one container might name the same element, so the
// compiler refuses to keep two of them live at once, or to pass both to one
// call, until it knows they do not. Testing `d is Disjoint(a)` tells it:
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
//     let a = get(squad, i) ?: unreachable!()
//     let d = get(squad, j) ?: unreachable!()
//     if d is Disjoint(a) {
//         duel(a, d)                                   // both at once
//     }
// }
// ```
//
// The test runs at run time, through a `disjoint(a, b)` function found where
// the claim is tested. For two projections of elements, std's [disjoint]
// compares the projections' identity, not their contents; for two array
// slices, std's other `disjoint` compares their ranges. Any other type whose
// values can overlap declares its own, and `Disjoint` on a type with none, or
// on a scalar, is an error. A write *through*
// either keeps the claim, since it is still the same element; binding either
// name to another projection strips it. Projections made inside one
// expression have no name to prove anything about, so bind them with `let`
// first. The Projections topic has the whole story.
// @compilerrules [proj-disjoint]

// Whether two writable projections name **different elements**: the test
// `Disjoint` runs for two projections of elements, by identity rather than
// contents.
//
// Two projections of one element are not disjoint, whatever the elements
// hold; two equal elements stored apart are. Salvo has no identity
// comparison, so each backend answers it: Kotlin by reference (`!==`), Rust
// by address (`std::ptr::eq` on the two references).
//
// **Only for writable projections of elements.** The compiler accepts this
// test only where both values are `Mut` and neither is a view (a struct with
// roots), so it is never the answer for a scalar, a read-only value or a
// view: a type whose values can overlap declares its own `disjoint(a, b)`,
// and testing `Disjoint` on a type with none is an error.
//
// ```
// struct Entity canbe Mut { hp: Int }
//
// fn apart(squad: List<Mut Entity>) -> Bool => squad {
//     let a = get(squad, 0) ?: unreachable!()
//     let d = get(squad, 1) ?: unreachable!()
//     return d is Disjoint(a)                          // true
// }
// ```
// @compilerrules [proj-disjoint]
export intrinsic fn disjoint<T>(a: T, b: T) [] -> Bool => a, b

// The claim that a projection does not overlap one particular other one:
// `d is Disjoint(a)`, bound to `a`.
//
// With it the two may be live at once: a write through one leaves the other
// usable, and one call may take both. Two projections of the same element
// fail the test. The claim is about the projections themselves, so it
// holds however they were found: an index into a list, a key into a map, a
// search through a struct of your own.
//
// The test is a `disjoint(a, b)` function for the projections' type, found
// where the claim is tested, so the type reads `Disjoint(a) T` whatever it
// is: for an element std's [disjoint], for a slice the array one, for a view
// the view type's own.
// @compilerrules [proj-disjoint, fate-elem-distinct, rs-path, qual-depend]
// @compilerknown
export qualifier Disjoint<T>(a: T) for T {
    // Whether [b] does not overlap [a].
    //
    // @param disjoint  found where the claim is tested: the test for the projections' type
    fn qualifies(b: T, a: T, ?disjoint: (T, T) -> Bool) -> Bool {
        return disjoint(a, b)
    }
}
