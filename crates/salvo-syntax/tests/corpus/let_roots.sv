// [let-in-roots] A `let` or `const` annotation naming only roots, as
// docs/language/Projections.md "When a binding is a projection" writes it.

struct Order { customer: Str, note: Str }

fn pick(o: Order, note: Bool) -> Str in o {
    let who: in o = o.customer
    if note { who = o.note }
    return who
}

fn widen(mine: List<Str>, ws: List<Str>) -> Int {
    const out: in (mine | ws) = filter(mine, (s) -> size(s) > 1)
    add(out, get(ws, 0) ?: "")
    return size(out)
}

fn main() {}
