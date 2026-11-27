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

//--- a_written_root_over_an_owned_local_is_a_view
// [let-in-roots] [proj-local] A root written over a field of an owned local
// makes a view of the field: the local stays whole.
struct Order canbe Mut { id: Int, name: Str, note: Str }
struct Inner { name: Str }
struct Outer { inner: Inner, tag: Str }

fn main() [use] -> None {
    use StdConsole()
    let t = Mut Order { id: 1, name: "name", note: "x" }
    let n: in t = t.name
    const k: Str in t.name = t.name
    println("${n} ${k} ${t.name}")
    t.note = "y"
    println("${n} ${t.note}")
    let o = Outer { inner: Inner { name: "in" }, tag: "t" }
    let m: in o.inner = o.inner.name
    let p = ("a", "bb")
    let q: in p = p.1
    println("${m} ${o.tag} ${q} ${p.0}")
}
//= stdout
//= name name name
//= name y
//= in t bb a
