// A projection is written after its type: `in` binds after its qualifiers
// and `?`s, before a union's `|`. One root stands bare, several are
// bracketed, a chain's links are joined by `&` innermost first.
platform fn roots(
    a: Mut Player in squad,
    b: Str in (xs | ys),
    c: Player in (a | b) & list,
    d: Player in squad & list,
    e: Int? in s
) -> None

// Brackets only where `in` would otherwise take a part: a union's last arm,
// a fn type's result; and around a projection under `?` or a spread.
platform fn brackets(
    a: (A | B) in c,
    b: (() -> R) in c,
    c: (once () -> R) in c,
    d: (T in xs)?,
    e: Str in xs | Str,
    f: Emitted (T in e) | Finished
) -> None

// Struct roots stay in their brackets and combine with `in`.
platform fn views(a: List<Window<Mut Cell>(cells) in ws>, b: ListIter<T>(l) in c) -> None

// A deduction's projection entry, and an `is` test's roots.
fn deduced(list: List<Str>, other: List<Str>) -> Bag => .items: in (list | other) {
    return todo!()
}

fn tests(v: Str in xs | Str) -> Bool {
    return v is Str in xs || v is Str in _
}

fn bound(v: Str in xs | Str) -> Int {
    if v is Str in xs s {
        return size(s)
    }
    return 0
}

type AOrB = A | B
