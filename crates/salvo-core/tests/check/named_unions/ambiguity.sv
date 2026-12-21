// [union-ceiling] [union-set] An import can make a written set ambiguous: code
// that named one union holding its arms stops naming it once a second union
// holding the same arms is in scope. Qualifying one arm names the union, and
// a name the module declares itself is the one it writes.

//--- an_import_makes_a_set_ambiguous
// FILE: shapes.sv
export struct Circle {
    r: Int
}
export struct Square {
    side: Int
}
export struct Tri {
    base: Int
}
export type Round = Circle | Square | Tri

// FILE: main.sv
import shapes/

type Flat = Circle | Square

//~ error[union-set:ambiguous]
fn which(s: Circle | Square) -> Int {
    return 1
}

fn qualified(s: Flat.(Circle | Square)) -> Int {
    return 2
}

fn the_other_union(s: Round.(Circle | Square)) -> Int {
    return 3
}

//--- a_set_only_one_union_holds_is_not_ambiguous
// FILE: shapes.sv
export struct Circle {
    r: Int
}
export struct Square {
    side: Int
}
export struct Tri {
    base: Int
}
export type Round = Circle | Square | Tri

// FILE: main.sv
import shapes/

fn all_three(s: Circle | Square | Tri) -> Int {
    return 1
}

//--- two_unions_of_the_same_arms
struct A {
    n: Int
}
struct B {
    s: Str
}
type First = A | B
type Second = A | B

//~ error[union-set:ambiguous]
fn which(x: A | B) -> Int {
    return 1
}

fn named(x: First) -> Int {
    return 2
}
