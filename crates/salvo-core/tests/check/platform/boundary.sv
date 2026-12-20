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

// [platform-proj] A platform signature is read as a Salvo fn's, its host
// trusted to answer what the backend asks for: a projection into a value of
// a platform type (a `List`), or of a Salvo struct, read-only or writable (a
// locator, whose host answers the struct's path). Not one into a value of a
// type parameter, whose representation no backend knows.
struct Box { v: Str }
struct Unit canbe Mut { hp: Int }
struct Team canbe Mut { captain: Mut Unit, bench: Mut List<Mut Unit> }

platform fn best(t: Team, i: Int) [] -> Mut Unit in t => t, i
platform fn peek(b: Box) [] -> Str in b => b
platform fn pick(units: List<Mut Unit>, i: Int) [] -> (Mut Unit in units)? => units, i
platform fn first_of<T>(xs: List<T>) [] -> (T in xs)? => xs
// [proj-root-path] A platform fn's roots name whole parameters: its host
// answers a place in one, not in a path below it.
//~ error[proj-root-path:platform]
platform fn benched(t: Team, i: Int) [] -> Mut Unit in t.bench => t, i
platform fn into<C>(
//~ error[platform-proj:generic-root]
    c: C, unit: Mut Unit in c
) [] -> None => c, unit
//~ error[platform-proj:generic-root]
platform fn look<C>(c: C) [] -> Str in c => c

// [platform-proj] Projections of a concrete type inside a parameter's type
// are accepted as a Salvo fn's are (the Rust backend refuses them in host
// code, `rs-host-abi:concrete-element`). A projection parameter itself is
// materialized at the call.
platform fn total_hp(xs: List<Unit in ?r>) [] -> Int => xs
platform fn total_hp_of(xs: Array<Mut Unit in ?r>) [] -> Int => xs
platform fn named(xs: List<(Str, Unit in ?r)>) [] -> Int => xs
platform fn hp(u: Unit in ?r) [] -> Int => u

// [platform-proj] Places are opaque elements to a generic host, whatever it
// is given beside them: a callback (the compiler resolves each element for
// it), a callback inside a list, a slotted set, an implicit group, a struct
// holding a callback. A place lent to a bare kept `T` is materialized.
platform fn tally<T>(xs: List<T in ?root>) [] -> Int => xs
platform fn tally_by<T>(xs: List<T in ?root>, weight: (x: T) -> Int) [] -> Int => xs, weight
platform fn tally_each<T>(xs: List<T in ?root>, weights: List<(x: T) -> Int>) [] -> Int => xs, weights
platform fn tally_ranked<T>(xs: List<T in ?root>, ?Ordered<T>) [] -> Int => xs
platform fn tally_set<T !canbe Mut>(xs: List<T in ?root>, seen: Set<T in ?root>(?hash, ?eq)) [] -> Int => xs, seen
struct Weigher<T> { f: (x: T) -> Int }
platform fn tally_weigher<T>(xs: List<T in ?root>, w: Weigher<T in ?root>) [] -> Int => xs, w
platform fn tally_values<K !canbe Mut, V>(m: Map<K in ?k, V in ?v>(?hash, ?eq)) [] -> Int => m
platform fn weigh<T>(x: T) [] -> Int => x
fn hp_of(u: Unit) -> Int { return u.hp }

fn use_tally(words: List<Str>, units: List<Mut Unit>) [Console] -> None {
    let long = filter(words, (w) -> size(w) > 3)
    println(tally(long))
    println(tally_by(long, size))
    let hurt = filter(units, (u) -> u.hp < 5)
    println(tally(hurt))
    println(tally_by(hurt, (u) -> u.hp))
    println(tally_by(hurt, hp_of))
    println(tally_each(hurt, List()))
    println(tally_weigher(hurt, Weigher { f: (u) -> u.hp }))
    // [generic-canbe-mut] A writable place is no key: the set hashes its
    // value, which a write through the place would change.
    //~ error[implicit-resolve:no-fit]
    //~ error[generic-canbe-mut:binds-mut]
    println(tally_set(hurt, Set()))
    let by_name = Mut Map<Str, Mut Unit in units>()
    println(tally_values(by_name))
    let u = get(units, 0) ?: return
    println(weigh(u))
    println(hp_of(u))
    println(hp(u))
}

// [platform-proj] A Salvo fn passing its slot on to host code is a call
// checked against the host's signature, one hop or more.
fn names<T>(xs: List<T in ?root>, weight: (x: T) -> Int) -> Int {
    return tally_by(xs, weight)
}
fn names_twice<T>(xs: List<T in ?root>, weight: (x: T) -> Int) -> Int {
    return names(xs, weight) + names(xs, weight)
}

fn use_chain(words: List<Str>, units: List<Mut Unit>) [Console] -> None {
    let hurt = filter(units, (u) -> u.hp < 5)
    println(names(hurt, (u) -> u.hp))
    println(names_twice(hurt, (u) -> u.hp))
    println(names(filter(words, (w) -> size(w) > 3), size))
}

// [platform-proj] std's `sort`, `mut_sort` and `binary_search` over places:
// `cmp` reads each place as the value it is, and the host's `sort_by` holds
// the places opaque. A user's platform fn with an implicit group over `T`
// takes places too.
struct Rank : Ordered<self> by auto/ canbe Mut { n: Int }

fn use_std_sort(ranks: List<Mut Rank>, fixed: List<Rank>) [Console] -> None {
    let low = filter(ranks, (r) -> r.n < 5)
    let sorted = sort(low)
    println(size(sorted))
    println(size(mut_sort(low)))
    for r in sorted {
        println(binary_search(sorted, r) ?: -1)
    }
    println(size(sort(ranks)))
    println(size(sort(filter(fixed, (r) -> r.n < 5))))
    println(tally_ranked(low))
    println(tally_ranked(filter(fixed, (r) -> r.n < 5)))
}

// [platform-check] D10 C2: the host builds a keyed container by its own
// identity, so a container keyed by a Salvo function is refused: a struct's
// stamped pair, and the floats' IEEE `cmp`, which no host ordering is. A
// key the host hashes itself crosses.
struct Pt : Hashed<self> by auto/ { x: Int }

platform fn plain_keys() [] -> Set<Str>
//~ error[platform-check:custom-key]
platform fn struct_keys() [] -> Set<Pt>
//~ error[platform-check:custom-key]
platform fn float_keys() [] -> SortedSet<Double>

// FILE: lib.sv
export qualifier Clean for Str

// FILE: other.sv
import lib/Clean

//~ error[platform-check:foreign-constructive]
platform fn scrub(s: Str) [] -> Clean Str => s
