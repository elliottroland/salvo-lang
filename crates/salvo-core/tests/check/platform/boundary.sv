// [platform-check] What crosses from host to Salvo.

// [platform-check] A constructive qualifier — no `qualifies`, so nothing can
// prove it of a host value — is trusted when the platform declaration sits in
// its module, as its constructors are (here), and refused from another
// (`other.sv`) (ABI D7).
qualifier Clean for Str

platform fn scrub(s: Str) [] -> Clean Str => s

// [platform-check] A check that walks a collection warns on the declaration
// (D10 C3); one that does not, does not.
//~ warning[platform-check:element-cost]
platform fn tiers() [] -> List<"a" | "b">
platform fn tier() [] -> "a" | "b"

// [platform-proj] A projection written in a platform signature is fine,
// read-only or writable: the declared type fixes its shape. A writable one's
// root must have a concrete type, which host code can build a position into.
struct Box { v: Str }
struct Unit canbe Mut { hp: Int }

platform fn peek(b: Box) [] -> proj(b) Str => b
platform fn pick(units: List<Mut Unit>, i: Int) [] -> (proj(units) Mut Unit)? => units, i
platform fn first_of<T>(xs: List<T>) [] -> (proj(xs) T)? => xs
platform fn into<C>(
//~ error[platform-proj:generic-root]
    c: C, unit: proj(c) Mut Unit
) [] -> None => c, unit

// [platform-proj] `canbe proj` on a platform function's type parameter admits
// read-only projections only: places held by host code are refused at the
// call; a place lent to a bare kept `T` is not held.
platform fn tally<T canbe proj>(xs: List<T>) [] -> Int => xs
platform fn weigh<T>(x: T) [] -> Int => x

fn use_tally(words: List<Str>, units: List<Mut Unit>) [Console] -> None {
    let long = filter(words, (w) -> size(w) > 3)
    println(tally(long))
    let hurt = filter(units, (u) -> u.hp < 5)
    //~ error[platform-proj:writable-held]
    println(tally(hurt))
    let u = get(units, 0) ?: return
    println(weigh(u))
}

// [platform-check] D10 C2: the host builds a keyed container by its own
// identity, so a container keyed by a Salvo function is refused: a struct's
// stamped pair, and the floats' IEEE `cmp`, which no host ordering is. A
// key the host hashes itself crosses.
struct Pt : Hashed<self> by auto { x: Int }

platform fn plain_keys() [] -> Set<Str>
//~ error[platform-check:custom-key]
platform fn struct_keys() [] -> Set<Pt>
//~ error[platform-check:custom-key]
platform fn float_keys() [] -> SortedSet<Double>

// FILE: lib.sv
export qualifier Clean for Str

// FILE: other.sv
import lib.Clean

//~ error[platform-check:foreign-constructive]
platform fn scrub(s: Str) [] -> Clean Str => s
