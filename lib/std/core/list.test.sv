// [test-file] The tests of module `std.core.list` — its annex. Today these cover
// the step-0 iteration vocabulary of the refinement-types sequence
// ([col-reversed], [col-enumerate]); the module's older surface is covered by
// the compiler's own corpus and e2e tests.

test "reversed walks back to front" {
    let xs = List(1, 2, 3)
    let out: Mut List<Int> = Mut List()
    for x in reversed(xs) {
        add(out, copy(x))
    }
    expect_eq(to_str(out), "[3, 2, 1]")
}

test "reversed of an empty list emits nothing" {
    let xs: List<Int> = List<Int>()
    let seen: Mut List<Int> = Mut List()
    for x in reversed(xs) {
        add(seen, copy(x))
    }
    expect_eq(size(seen), 0)
}

test "reversed is an iterator, so the list is still usable after it" {
    let xs = List("a", "b")
    for _x in reversed(xs) {}
    expect_eq(size(xs), 2)
}

test "enumerate pairs ascending indices with elements" {
    let xs = List("a", "b", "c")
    let out: Mut List<Str> = Mut List()
    for pair in enumerate(xs) {
        add(out, "${pair.index}:${pair.elem}")
    }
    expect_eq(to_str(out), "[0:a, 1:b, 2:c]")
}

test "enumerate_rev descends from the last index to zero" {
    let xs = List("a", "b", "c")
    let out: Mut List<Str> = Mut List()
    for pair in enumerate_rev(xs) {
        add(out, "${pair.index}:${pair.elem}")
    }
    expect_eq(to_str(out), "[2:c, 1:b, 0:a]")
}

test "enumerate of an empty list emits nothing" {
    let xs: List<Str> = List<Str>()
    let seen: Mut List<Str> = Mut List()
    for pair in enumerate(xs) {
        add(seen, "${pair.index}")
    }
    expect_eq(size(seen), 0)
}

test "the descending index loop reads every element" {
    // The founding example of the refinement-types design, in its step-0
    // shape: the element arrives with its index, no index arithmetic, and
    // the `get` it replaces is gone entirely.
    let xs = List(10, 20, 30)
    let total: Mut List<Int> = Mut List()
    for pair in enumerate_rev(xs) {
        add(total, pair.elem + pair.index)
    }
    expect_eq(to_str(total), "[32, 21, 10]")
}

test "a proven index reads the element with no optional" {
    // [col-idx] The total `get`: after the assert the claim is in `i`'s
    // type, the qualified overload wins [fn-overload-rank], and no `!`
    // appears anywhere.
    let xs = List(10, 20, 30)
    let i = 2
    assert!(i is Idx(xs))
    expect_eq(get(xs, i), 30)
}

test "an unproven index still answers the optional" {
    let xs = List(10, 20, 30)
    let i = 7
    expect(get(xs, i) is None, "out of range answers None")
}

test "an out-of-range index fails the Idx test" {
    let xs = List(1)
    let i = 5
    expect(!(i is Idx(xs)), "5 is not an index of a one-element list")
}

test "a proven pair swaps totally" {
    // [col-idx] The total `swap`: no `Bool` to check — the claims did the
    // checking [col-bounds].
    let xs: Mut List<Int> = Mut List(1, 2, 3)
    let i = 0
    let j = 2
    assert!(i is Idx(xs))
    assert!(j is Idx(xs))
    swap(xs, i, j)
    expect_eq(to_str(xs), "[3, 2, 1]")
}

test "add and swap preserve Idx claims" {
    // [qual-preserve] Growth keeps every existing index valid, and an
    // exchange moves no boundary — so the total `get` still applies after
    // both.
    let xs: Mut List<Int> = Mut List(1, 2, 3)
    let i = 1
    assert!(i is Idx(xs))
    add(xs, 4)
    // `i + 1` carries no claim, so this is the fallible overload: its answer is
    // a `Checked<Bool>` and has to be looked at [col-bounds].
    expect(detach(swap(xs, i + 1, i + 1)), "in range, so it swapped")
    expect_eq(get(xs, i), 2)
}

test "the founding example: a descending index loop is total" {
    // The loop the refinement-types design was opened with (2026-09-23):
    // from `size(xs) - 1` down to `0`, `get(xs, i)` answers the element —
    // no `!` anywhere. The iterator's element carries `Idx(xs)` [qual-depend],
    // and the total `get` consumes it [col-idx].
    let xs = List(1, 2, 3)
    let digits = 0
    for i in rev_indices(xs) {
        digits = digits * 10 + get(xs, i)
    }
    expect_eq(digits, 321)
}

test "indices walks front to back with the same claim" {
    let xs = List(5, 6)
    let digits = 0
    for i in indices(xs) {
        digits = digits * 10 + get(xs, i)
    }
    expect_eq(digits, 56)
}

// A pass minted by a dot call borrows its receiver,
// so the claim its elements carry binds the receiver too.
test "indices through a dot call carries the claim" {
    let xs = List(5, 6)
    let digits = 0
    for i in xs.indices() {
        digits = digits * 10 + get(xs, i)
    }
    expect_eq(digits, 56)
}

test "binary_search answers a proven index" {
    // [col-idx] The found arm carries `Idx(list)`: narrowing the optional
    // is the last check the result ever needs.
    let xs = sort(List(30, 10, 20))
    let found = binary_search(xs, 20)
    if found is Int found_int {
        expect_eq(get(xs, found_int), 20)
    } else {
        expect(false, "20 is in the list")
    }
}

test "an Idx claim applied by `is`, or the fall-through" {
    // Without a pick, the total `get` is reached by testing `is Idx`: inside
    // the branch the index carries the claim, so `get` needs no `!`.
    let xs = List(10, 20, 30)
    let sum = 0
    let i = 0
    while i < 10 {
        let child = i * 2 + 1
        if child !is Idx(xs) {
            break
        }
        sum = sum + get(xs, child)
        i = i + 1
    }
    // i = 0 reads index 1 (20); i = 1 asks for index 3, which does not
    // exist, so the loop broke.
    expect_eq(sum, 20)
}

test "a widening pick joins like an if" {
    let xs = List(7)
    // `5` is a plain `Int`, out of range: `size(xs) | None`'s pick is on the
    // optional `get` instead. Here the right side's value is the result.
    let picked = get(xs, 5) ?: 0
    expect_eq(picked + 0, 0)
}

test "an out-of-range swap answers false, and the answer cannot be dropped" {
    // [col-bounds] The failure a swap reports is invisible at the call site,
    // which is why the answer is a `Checked`: `detach` reads it, `ignore` says
    // the miss was expected. Dropping it is a compile-time error.
    let xs: Mut List<Int> = Mut List(1, 2)
    expect(!detach(swap(xs, 0, 9)), "out of range, so nothing moved")
    expect_eq(to_str(xs), "[1, 2]")
    ignore(swap(xs, 0, 1))
    expect_eq(to_str(xs), "[2, 1]")
}

// ===== [col-salvo] the Salvo-written surface =====

// An index or -1, for comparing: `?:` cannot widen an `Idx` claim yet.
fn found(i: Int?) [] -> Int {
    if i is Int i_int {
        return i_int
    }
    return -1
}

test "remove_front and remove_back take n elements in order" {
    let xs = Mut List(1, 2, 3, 4, 5)
    let front = remove_front(xs, 2)
    let back = remove_back(xs, 2)
    expect_eq(to_str(front), "[1, 2]")
    expect_eq(to_str(back), "[4, 5]")
    expect_eq(to_str(xs), "[3]")
    expect_eq(to_str(remove_back(xs, 9)), "[3]")
    expect_eq(size(xs), 0)
}

test "the while forms stop at the first refusal" {
    let xs = Mut List(1, 2, 7, 3, 8, 9)
    let small = remove_front_while(xs, (x: Int) -> x < 5)
    let big = remove_back_while(xs, (x: Int) -> x > 5)
    expect_eq(to_str(small), "[1, 2]")
    expect_eq(to_str(big), "[8, 9]")
    expect_eq(to_str(xs), "[7, 3]")
}

test "insert_at shifts up, and hands the element back out of range" {
    let xs = Mut List("a", "c")
    expect(insert_at(xs, 1, "b") is None, "inserted inside")
    expect(insert_at(xs, 3, "d") is None, "the size appends")
    let back = insert_at(xs, 9, "z")
    expect_eq(to_str(xs), "[a, b, c, d]")
    expect(back is Str, "out of range comes back")
}

test "slice views a range of a list without copying it" {
    let xs = Mut List(1, 2, 3, 4)
    expect_eq(to_str(slice(xs, 1, 3)), "[2, 3]")
    expect_eq(size(slice(xs, 2, 2)), 0)
    let tail = slice(xs, 2, 4)
    tail[0] = 9
    expect_eq(to_str(xs), "[1, 2, 9, 4]")
    expect_eq(to_str(copy(slice_all(xs))), "[1, 2, 9, 4]")
}

test "find_first and find_last answer indices" {
    let xs = List(5, 8, 3, 8, 1)
    let first = find_first(xs, (x: Int) -> x == 8)
    let last = find_last(xs, (x: Int) -> x == 8)
    expect_eq(found(first), 1)
    expect_eq(found(last), 3)
    expect(find_first(xs, (x: Int) -> x > 100) is None, "no match")
}

test "index_of, last_index_of and contains compare by eq" {
    let xs = List("a", "b", "a")
    expect_eq(found(index_of(xs, "a")), 0)
    expect_eq(found(last_index_of(xs, "a")), 2)
    expect(contains(xs, "b"), "contains b")
    expect(!contains(xs, "z"), "lacks z")
}

test "partition splits in order" {
    let xs = List(1, 2, 3, 4, 5, 6)
    let (even, odd) = partition(xs, (x: Int) -> x % 2 == 0)
    expect_eq(to_str(even), "[2, 4, 6]")
    expect_eq(to_str(odd), "[1, 3, 5]")
}

test "any, all, count, last, is_empty and reverse" {
    let xs = Mut List(1, 2, 3)
    expect(any(xs, (x: Int) -> x == 2), "any")
    expect(all(xs, (x: Int) -> x > 0), "all")
    expect_eq(count(xs, (x: Int) -> x > 1), 2)
    expect_eq(last(xs) ?: 0, 3)
    expect(!is_empty(xs), "not empty")
    reverse(xs)
    expect_eq(to_str(xs), "[3, 2, 1]")
}

// The total positional write answers what it displaced.
// @compilerrules [col-replace]
test "replace writes in place and hands back the old element" {
    let xs = Mut List(1, 2, 3)
    let i = 1
    if i is Idx(xs) {
        expect_eq(replace(xs, i, 20), 2)
    }
    expect_eq(to_str(xs), "[1, 20, 3]")
}

// Taking from a list of optionals leaves `None` behind.
// @compilerrules [col-replace]
test "replace with None takes an element out" {
    let ys: Mut List<Str?> = Mut List()
    add(ys, "a")
    add(ys, "b")
    let j = 0
    if j is Idx(ys) {
        let taken = replace(ys, j, None)
        expect_eq(taken ?: unreachable!(), "a")
    }
    expect_eq(size(ys), 2)
}

test "the total read of a list of optionals answers a stored None" {
    let ys: Mut List<Str?> = Mut List()
    add(ys, None)
    let j = 0
    assert!(j is Idx(ys))
    expect(get(ys, j) is None, "a stored None is a value, not absence")
}
