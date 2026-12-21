// [col-key-eligible] [type-slot-resolve] What may be a **key**: a `Set`
// element or a `Map` key is any type the container's slots (`?hash`, `?eq`)
// resolve at, where the container is written. No list of key types: the
// functions that exist decide.
//
// A key can arrive two ways: *written* (`Map<Double, Str>` in a signature,
// whose slots resolve where it is written) and *inferred* (`Set(1.5)`, whose
// constructor asks for `?Hashed<T>` like any call).

// The intrinsic key types are keys, in both containers.
fn intrinsic_keys(a: Set<Str>, b: Set<Int>, c: Map<Long, Str>, d: Map<Char, Int>, e: Map<Bool, Str>) -> Int => a, b, c, d, e {
    return size(a)
}

// [type-slot-resolve] std declares no `hash` for `Double`, so it is no key.
//~ error[type-slot-resolve:no-fit]
fn double_set(s: Set<Double>) -> Int => s {
    return size(s)
}

//~ error[type-slot-resolve:no-fit]
fn double_map(m: Map<Double, Str>) -> Int => m {
    return size(m)
}

// A map's **value** side is unrestricted: only the key has slots.
fn float_value(m: Map<Str, Double>) -> Int => m {
    return size(m)
}

// [type-slot-resolve] [obligation-by] A struct with no `hash` is not a key,
// reported once: its missing `eq` is the same mistake.
struct Point {
    x: Int,
    y: Int
}

//~ error[type-slot-resolve:no-fit]
fn struct_key(m: Map<Point, Str>) -> Int => m {
    return size(m)
}

// The written rule reaches every declaration site the type walk visits, not
// just parameters: a return type, a struct field, and inside another
// container. A `let` annotation is a pattern its initializer fills, so the
// call is what reports there.
//~ error[type-slot-resolve:no-fit]
fn in_a_return() -> Set<Double> {
    return Set()
}

struct Holder {
    //~ error[type-slot-resolve:no-fit]
    seen: Set<Double>
}

fn in_a_let() -> Int {
    //~ error[implicit-resolve:no-fit]
    let s: Set<Double> = Set()
    return size(s)
}

//~ error[type-slot-resolve:no-fit]
fn nested(xs: List<Map<Double, Int>>) -> Int => xs {
    return 0
}

// [type-slot-resolve] [cmp-auto] A struct with the structural pair *is* a
// valid key — the whole point of asking for it.
struct Spot : Hashed<self> by auto/ {
    x: Int,
    y: Int
}

fn hashed_key(s: Set<Spot>, m: Map<Spot, Str>) -> Int => s, m {
    return size(s) + size(m)
}

// Tuples up to six parts, lists, sets and maps are keys when their parts
// are: std declares their `hash` and `eq` over their parts' own.
fn composite_keys(
    a: Set<(Int, Str, Bool, Char, Long, Spot)>,
    b: Map<List<Str>, Int>,
    c: Set<Set<Int>>,
    d: Set<Map<Str, List<Int>>>
) -> Int => a, b, c, d {
    return size(a) + size(b) + size(c) + size(d)
}

// …and a part that is no key makes the whole no key: the tuple's `hash`
// needs one for `Double`.
//~ error[implicit-recursive:incomplete]
fn composite_bad(a: Set<(Int, Double)>) -> Int => a {
    return size(a)
}

// A generic parameter is *not* resolved at the declaration: generics are
// opaque, so a `Map<K, Str>` says nothing about how it is keyed, and an
// operation that needs the identity asks for it.
fn count<K !canbe Mut>(m: Map<K, Str>) -> Int => m {
    return size(m)
}

// [type-slot-resolve] A named union with the structural pair is a key, and a
// sorted container of floats is legal: std declares `cmp(Double)`. Its arms
// are this file's own [union-arm-home].
struct Round : Hashed<self> by auto/, Ordered<self> by auto/ { r: Int }
struct Square : Hashed<self> by auto/, Ordered<self> by auto/ { side: Str }
type Shape = Round | Square : Hashed<self> by auto/, Ordered<self> by auto/

fn union_and_float_keys(a: Set<Shape>, b: SortedSet<Shape>, c: SortedSet<Double>, d: SortedMap<Float, Str>) -> Int => a, b, c, d {
    return size(a) + size(b) + size(c) + size(d)
}

// An anonymous union has no `hash` (`Round | Square` would be `Shape`, the
// same type).
//~ error[type-slot-resolve:no-fit]
fn anonymous_union(a: Set<Int | Bool>) -> Int => a {
    return size(a)
}

// A function value has neither.
//~ error[type-slot-resolve:no-fit]
fn fn_key(a: Set<(Int) -> Int>) -> Int => a {
    return size(a)
}

// [type-slot-resolve] The **inferred** half: `Set(1.5)` writes no type
// anywhere, and its constructor's `?Hashed<T>` finds no `hash` for `Double`.
// A slot a written type of the same declaration already missed is not
// reported again by the call it types (one mistake, one diagnostic).

type IntOrBool = Int | Bool
// FILE: inferred_set.sv
fn inferred_set() -> Int {
    //~ error[implicit-resolve:no-fit]
    let s = Set(1.5)
    return size(s)
}

// FILE: inferred_map.sv
fn inferred_map() -> Int {
    //~ error[implicit-resolve:no-fit]
    let _m = Map((1.5, 2))
    return 0
}

// FILE: per_declaration.sv
// Each declaration's own mistake is its own report, while a signature's and
// the call it types stay one.
fn first() -> Int {
    //~ error[implicit-resolve:no-fit]
    let s = Set(2.5)
    return size(s)
}

fn second() -> Int {
    //~ error[implicit-resolve:no-fit]
    let s = Set(3.5)
    return size(s)
}

//~ error[type-slot-resolve:no-fit]
fn typed() -> Set<Double> {
    return Set()
}

// …and so do they for a key with neither half: the signature reports its
// missing `hash`, and the call it types reports nothing more.
struct Bare { x: Int }

//~ error[type-slot-resolve:no-fit]
fn typed_bare() -> Set<Bare> {
    return Set()
}

// A call missing the pair reports it, and the calls after it that miss the
// same are the same mistake.
fn call_then_calls() -> Int {
    //~ error[implicit-resolve:no-fit]
    let s: Mut Set<Bare> = Mut Set()
    add(s, Bare { x: 1 })
    let _ = contains(s, Bare { x: 2 })
    return size(s)
}

// [type-slot-resolve] Any type that declares slots resolves them where it is
// written: a user struct too.
// FILE: ranked.sv
struct Ranked<T>(?cmp: (T, T) -> Int) {
    items: List<T>
}

struct Plain { x: Int }

fn ranked_ints(r: Ranked<Int>) -> Int => r {
    return size(r.items)
}

//~ error[type-slot-resolve:no-fit]
fn ranked_plain(r: Ranked<Plain>) -> Int => r {
    return size(r.items)
}
