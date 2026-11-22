// [test-file] The tests of module `std.core.map` — its annex. Today these cover
// the dependent qualifier `KeyOf` ([qual-depend], the refinement-types
// sequence, step 2): the filled `is` test, its `assert!` form, and the
// narrowing both install.

test "a contained key passes the KeyOf test" {
    let m = Mut Map(("a", 1), ("b", 2))
    let k = "a"
    expect(k is KeyOf(m), "the map holds an entry under `a`")
}

test "an absent key fails the KeyOf test" {
    let m = Mut Map(("a", 1))
    let k = "z"
    expect(!(k is KeyOf(m)), "the map holds nothing under `z`")
}

test "the same key is a different fact per map" {
    let with_it = Mut Map(("a", 1))
    let without_it = Mut Map(("b", 2))
    let k = "a"
    expect(k is KeyOf(with_it), "present in the first map")
    expect(!(k is KeyOf(without_it)), "absent from the second")
}

test "assert! establishes the claim for the rest of the scope" {
    let m = Mut Map(("a", 1))
    let k = "a"
    assert!(k is KeyOf(m))
    // The claim is in `k`'s type from here on, and the total [get] consumes
    // it: no `None` arm, nothing to `!`. Written as a **comparison** rather
    // than `expect_eq` on purpose — a borrowed Copy scalar in that position
    // is what [rs-cmp-deref] fixed (the defect this line found).
    expect(get(m, k) == 1, "the total read answers the stored value")
}

test "put preserves KeyOf claims, so the total read follows a write" {
    // [qual-preserve] Writing under a key never removes one: the claim
    // survives the mutation, and the total `get` still applies below it.
    let m = Mut Map(("a", 1))
    let k = "a"
    assert!(k is KeyOf(m))
    put(m, "b", 2)
    expect_eq(get(m, k), 1)
}

// ---- the shared behaviour (ROADMAP §0j step 7): what both backends' host
// maps must agree on.

fn len_hash(s: Str) [] -> Long => s {
    return to_long(size(s))
}

fn len_eq(a: Str, b: Str) [] -> Bool => a, b {
    return size(a) == size(b)
}

fn put_generic<K !canbe Mut, V>(m: Mut Map<K, V>(?hash, ?eq), k: K, v: V) [] -> None => m: Mut, !k, !v {
    put(m, k, v)
}

test "an overwrite keeps the key's place; a removed key comes back last" {
    let m = Mut Map(("a", 1), ("b", 2), ("c", 3))
    put(m, "a", 10)
    let _gone = remove(m, "b")
    put(m, "b", 20)
    expect_eq("${m}", "{a: 10, c: 3, b: 20}")
}

test "a repeated key keeps its first place and takes its last value" {
    let m = Map(("k", 1), ("j", 2), ("k", 3))
    let lit: Map<Str, Int> = Map("x": 1, "y": 2, "x": 9)
    expect_eq("${m} ${lit}", "{k: 3, j: 2} {x: 9, y: 2}")
}

test "replace answers what it displaced" {
    let m = Mut Map(("a", 1))
    let old = replace(m, "a", 5)
    let fresh = replace(m, "b", 6)
    expect((old ?: unreachable!()) == 1 && fresh is None, "the old value, then nothing")
    expect_eq("${m}", "{a: 5, b: 6}")
}

test "removing many keeps the rest findable and in order" {
    let m: Mut Map<Int, Int> = Mut Map()
    for i in range(0, 50) {
        put(m, copy(i), i * 2)
    }
    for i in range(1, 50) {
        if i % 10 != 0 {
            let _gone = remove(m, i)
        }
    }
    expect_eq("${m}", "{0: 0, 10: 20, 20: 40, 30: 60, 40: 80}")
    expect((get(m, 30) ?: unreachable!()) == 60 && get(m, 31) is None, "survivors found, the removed not")
}

test "a custom identity keys the map, through a generic call too" {
    let m: Mut Map<Str, Int>(len_hash, len_eq) = Mut Map("ab": 1, hash = len_hash, eq = len_eq)
    put(m, "xy", 2)
    put_generic(m, "zz", 3)
    expect_eq("${m} ${size(m)}", "{zz: 3} 1")
}

test "drain hands every value over, in insertion order" {
    let m: Mut Map<Int, Mut List<Int>> = Mut Map()
    put(m, 2, Mut List(20))
    put(m, 1, Mut List(10))
    let seen = into_values(m)
    expect_eq("${size(seen)} ${get(get(seen, 0) ?: unreachable!(), 0) ?: unreachable!()} ${get(get(seen, 1) ?: unreachable!(), 0) ?: unreachable!()}", "2 20 10")
}

test "two maps are equal with the same entries in any order" {
    let a = Map(("x", 1), ("y", 2))
    let b = Mut Map(("y", 2), ("x", 1))
    expect(a == b, "same entries, other order")
    put(b, "x", 5)
    expect(a != b, "a value differs")
    let _gone = remove(b, "x")
    expect(a != b, "a key is missing")
}

test "a map, its keys and its values walk the live entries in insertion order" {
    let m = Mut Map(("a", 1), ("b", 2), ("c", 3))
    let _gone = remove(m, "b")
    let seen = Mut Str("")
    for e in m {
        append(seen, "${e.key}=${e.value} ")
    }
    for { key, value: n } in m {
        append(seen, "${key}${n} ")
    }
    for k in m.keys() {
        append(seen, "${k} ")
    }
    let total = 0
    for v in values(m) {
        total = total + v
    }
    expect_eq("${seen}${total}", "a=1 c=3 a1 c3 a c 4")
}

test "a map's keys are a snapshot, so a walk over them may change the map" {
    let m = Mut Map(("a", 1), ("b", 2), ("c", 3))
    for k in m.keys() {
        if k != "b" {
            let _gone = remove(m, k)
        }
    }
    expect_eq("${m}", "{b: 2}")
}
