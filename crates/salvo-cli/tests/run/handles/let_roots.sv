// [let-in-roots] A `let` naming only roots holds a view at the inferred
// type re-rooted: `in o` takes any field of `o`, so the local can be given
// another one.

//--- a_local_in_a_parameter_takes_another_field
struct Order { customer: Str, note: Str }

fn pick(o: Order, note: Bool) -> Str in o {
    let who: in o = o.customer
    if note { who = o.note }
    return who
}

fn widen(mine: List<Str>, ws: List<Str>) -> Int {
    let out: in (mine | ws) = filter(mine, (s) -> size(s) > 1)
    add(out, get(ws, 0) ?: "")
    return size(out)
}

fn main() [use] -> None {
    use StdConsole()
    let o = Order { customer: "ann", note: "fragile" }
    println(pick(o, false))
    println(pick(o, true))
    println("${widen(List("ab", "c"), List("xy"))}")
}
//= stdout
//= ann
//= fragile
//= 2
