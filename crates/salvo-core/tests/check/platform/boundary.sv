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
// places where the host body gets no capability over it (no callback,
// implicit, group or fn slot over `T`): it can only store and hand back what
// it was given. Where it can reach elements, places held there are refused at
// the call; a place lent to a bare kept `T` is not held.
platform fn tally<T>(xs: List<proj(?root) T>) [] -> Int => xs
platform fn tally_by<T>(xs: List<proj(?root) T>, weight: (x: T) -> Int) [] -> Int => xs, weight
platform fn tally_each<T>(xs: List<proj(?root) T>, weights: List<(x: T) -> Int>) [] -> Int => xs, weights
platform fn tally_set<T>(xs: List<proj(?root) T>, seen: Set<proj(?root) T>(?hash, ?eq)) [] -> Int => xs, seen
platform fn tally_ranked<T>(xs: List<proj(?root) T>, ?Ordered<T>) [] -> Int => xs
struct Weigher<T> { f: (x: T) -> Int }
platform fn tally_weigher<T>(xs: List<proj(?root) T>, w: Weigher<proj(?root) T>) [] -> Int => xs, w
platform fn tally_values<K, V>(m: Map<proj(?k) K, proj(?v) V>(?hash, ?eq)) [] -> Int => m
platform fn weigh<T>(x: T) [] -> Int => x
fn hp_of(u: Unit) -> Int { return u.hp }

fn use_tally(words: List<Str>, units: List<Mut Unit>) [Console] -> None {
    let long = filter(words, (w) -> size(w) > 3)
    println(tally(long))
    println(tally_by(long, size))
    let hurt = filter(units, (u) -> u.hp < 5)
    println(tally(hurt))
    //~ error[platform-proj:writable-held]
    println(tally_by(hurt, (u) -> u.hp))
    //~ error[platform-proj:writable-held]
    println(tally_each(hurt, List()))
    // The empty `Set()` of places is refused itself (the host hashes them
    // through `?Hashed<T>`), and so is `tally_set` (through `seen`'s slots).
    //~ error[implicit-resolve:no-fit]
    //~ error[platform-proj:writable-held]
    //~ error[platform-proj:writable-held]
    println(tally_set(hurt, Set()))
    //~ error[platform-proj:writable-held]
    println(tally_weigher(hurt, Weigher { f: (u) -> u.hp }))
    let by_name = Mut Map<Str, proj(units) Mut Unit>()
    println(tally_values(by_name))
    let u = get(units, 0) ?: return
    println(weigh(u))
    println(hp_of(u))
}

// [platform-proj] The chain rule: a Salvo fn's `canbe proj` parameter passed
// on to host code that can reach its elements is accepted at the definition,
// and places instantiating it are refused at the call, one hop or more; one
// passed on to host code that cannot reach them is not.
fn names<T>(xs: List<proj(?root) T>, weight: (x: T) -> Int) -> Int {
    return tally_by(xs, weight)
}
fn names_twice<T>(xs: List<proj(?root) T>, weight: (x: T) -> Int) -> Int {
    return names(xs, weight) + names(xs, weight)
}
fn count_of<T>(xs: List<proj(?root) T>) -> Int {
    return tally(xs)
}

fn use_chain(words: List<Str>, units: List<Mut Unit>) [Console] -> None {
    let hurt = filter(units, (u) -> u.hp < 5)
    //~ error[platform-proj:writable-held]
    println(names(hurt, (u) -> u.hp))
    //~ error[platform-proj:writable-held]
    println(names_twice(hurt, (u) -> u.hp))
    println(count_of(hurt))
    println(names(filter(words, (w) -> size(w) > 3), size))
}

// [platform-proj] std's rows are read with the program's: `sort` hands its
// list to the host `sort_by` with the `cmp` it found, so sorting places is
// refused; sorting the list itself, or read-only projections, is not. A
// user's platform fn with an implicit group over `T` reaches its elements.
struct Rank : Ordered<self> by auto canbe Mut { n: Int }

fn use_std_chain(ranks: List<Mut Rank>, fixed: List<Rank>) [Console] -> None {
    let low = filter(ranks, (r) -> r.n < 5)
    // (No `cmp` takes places either: a stamped `cmp` is over the values.)
    //~ error[implicit-resolve:no-fit]
    //~ error[platform-proj:writable-held]
    println(size(sort(low)))
    println(size(sort(ranks)))
    println(size(sort(filter(fixed, (r) -> r.n < 5))))
    //~ error[platform-proj:writable-held]
    println(tally_ranked(low))
    println(tally_ranked(filter(fixed, (r) -> r.n < 5)))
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
