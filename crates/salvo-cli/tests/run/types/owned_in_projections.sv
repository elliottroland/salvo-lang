// [proj-type] [proj-local] [rs-proj-owner] A read-only projection is a value
// of its type a program cannot tell from a copy, so an owned value stands
// wherever one does, stored as well as passed: a pick falls back to one, a
// projection local is assigned one, and a result union answers one in an
// owned arm. On Rust the owned value gets an owner that lives as long as the
// binding, assigned on the path that makes it.

//--- a_pick_falls_back_to_an_owned_value
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn main() [use] {
    use StdConsole()
    let xs = List("ada", "bo")
    let name = get(xs, 1) ?: "anonymous"
    let missing = get(xs, 5) ?: "anonymous"
    println("${name} ${missing}")
    let computed = get(xs, 7) ?: label(size(xs))
    println(computed)
    let text = "hello"
    let part = substr(text, 1, 3) ?: ""
    let none = substr(text, 4, 9) ?: label(size(text))
    println("${part} ${none} [${substr(text, 9, 2) ?: ""}]")
    let c = size(xs) > 1
    let joined = if c { label(3) } else { get(xs, 0) ?: unreachable!() }
    println(joined)
    let i = 0
    while i < 3 {
        let e = get(xs, i) ?: label(i)
        println(e)
        i = i + 1
    }
}
//= stdout
//= bo anonymous
//= #2
//= el #5 []
//= #3
//= ada
//= bo
//= #2

//--- a_projection_local_is_assigned_an_owned_value
fn up(s: Str) [] -> Str? {
    if size(s) > 1 {
        return copy(substr(s, 1, size(s)))
    }
    return None
}

fn walk_list(xs: List<Str>) [] -> Int => xs {
    let k = get(xs, 0)
    let n = 0
    while k !is None {
        let here = copy(k)
        n = n + 1
        k = up(here)
    }
    return n
}

fn main() [use] {
    use StdConsole()
    let xs = List("xyz", "b")
    println(walk_list(xs))
    let k = get(xs, 1) ?: unreachable!()
    println(k)
    k = "now owned"
    println(k)
    let v: proj(xs) Str = "literal"
    println(v)
}
//= stdout
//= 3
//= b
//= now owned
//= literal

//--- a_result_union_answers_an_owned_arm
fn first_or_size(s: Str, n: Int) [] -> proj(s) Str | Int => s {
    if n > 0 {
        return n
    }
    return s
}

fn show(r: Str | Int) [Console] -> None {
    if r is Int {
        println("int ${r}")
    } else {
        println("str ${r}")
    }
}

fn main() [use] {
    use StdConsole()
    let word = "word"
    show(first_or_size(word, 3))
    show(first_or_size(word, 0))
}
//= stdout
//= int 3
//= str word

// [proj-type] [rs-proj-owner] A list of read-only projections and a struct's
// `proj` field hold owned values beside projections. A string literal is a
// `&'static str` on Rust, so these run on both backends.
//--- a_projection_slot_holds_a_literal_beside_a_projection
struct Holder { elem: proj Str }

fn show_all(vs: List<proj Str>) [Console] -> None {
    for v in vs {
        println(v)
    }
}

fn main() [use] {
    use StdConsole()
    let xs = List("a", "b")
    let views: Mut List<proj(xs) Str> = Mut List()
    add(views, get(xs, 0) ?: unreachable!())
    add(views, "extra")
    show_all(views)
    println(views)
    let h = Holder { elem: "own" }
    let g = Holder { elem: get(xs, 1) ?: unreachable!() }
    println("${h.elem} ${g.elem}")
}
//= stdout
//= a
//= extra
//= [a, extra]
//= own b

// [proj-type] [rs-proj-slot] [proj-slot-store] A computed owned value in a
// list of projections or a struct's `proj` field, and a projection local that
// may hold one stored in the list: the slot may hold either kind (on Rust a
// `Slot`, read like the value), printed and passed to a function that reads
// a list of projections.
//--- a_projection_slot_holds_a_computed_owned_value
struct Holder { elem: proj Str }

fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn show_all(vs: List<proj Str>) [Console] -> None {
    for v in vs {
        println(v)
    }
}

fn head_of(vs: List<proj Str>) [] -> Str {
    return copy(get(vs, 0) ?: "")
}

fn main() [use] {
    use StdConsole()
    let xs = List("a", "b")
    let views: Mut List<proj(xs) Str> = Mut List()
    add(views, get(xs, 0) ?: unreachable!())
    add(views, label(3))
    let e = get(xs, 9) ?: label(4)
    add(views, e)
    show_all(views)
    println(views)
    println("${head_of(views)} ${get(views, 1) ?: "?"}")
    let h = Holder { elem: label(5) }
    let g = Holder { elem: get(xs, 1) ?: unreachable!() }
    println("${h.elem} ${g.elem} ${size(views)}")
}
//= stdout
//= a
//= #3
//= #4
//= [a, #3, #4]
//= a #3
//= #5 b 3

// [proj-type] [rs-proj-slot] A parameter that reads a list of projections
// takes a list holding owned values, a list `filter` answers and a list of
// `for` elements alike; a second fn's list local is its own (not a `Slot`
// list), and a generic `proj T` field given an owned value and a literal.
//--- a_list_of_projections_parameter_takes_every_kind
struct Box2<T> { item: proj T, tag: T }

fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn show_all(vs: List<proj Str>) [Console] -> None {
    for v in vs {
        println(v)
    }
    println(get(vs, 0) ?: "-")
}

fn other(xs: List<Str>) [] -> List<proj(xs) Str> {
    let ws: Mut List<proj(xs) Str> = Mut List()
    add(ws, get(xs, 0) ?: unreachable!())
    return ws
}

fn main() [use] {
    use StdConsole()
    let xs = List("a", "b")
    let views: Mut List<proj(xs) Str> = Mut List()
    views.add(label(1))
    add(views, get(xs, 1) ?: unreachable!())
    show_all(views)
    show_all(filter(xs, (s) -> s == "a"))
    let ws: Mut List<proj(xs) Str> = Mut List()
    for e in xs {
        add(ws, e)
    }
    show_all(ws)
    println(other(xs))
    let b = Box2 { item: "lit", tag: "q" }
    let c = Box2 { item: label(3), tag: "r" }
    println("${b.item} ${c.item} ${b.tag}${c.tag}")
}
//= stdout
//= #1
//= b
//= #1
//= a
//= a
//= a
//= b
//= a
//= [a]
//= lit #3 qr

// [proj-type] [rs-proj-owner] A read-only projection result may be an owned
// value the function computes (on Rust a `Slot` the caller owns), and a
// function returning such a call passes it on.
//--- a_read_only_result_answers_a_computed_owned_value
fn label(xs: List<Str>, i: Int) [] -> proj(xs) Str {
    if i < size(xs) {
        return get(xs, i) ?: unreachable!()
    }
    return to_str(i)
}

fn relabel(xs: List<Str>, i: Int) [] -> proj(xs) Str {
    return label(xs, i + 1)
}

fn show(s: Str) [Console] -> None {
    println("<${s}>")
}

fn main() [use] {
    use StdConsole()
    let xs = List("a", "b")
    println(label(xs, 0))
    println(label(xs, 7))
    let r = label(xs, 9)
    show(r)
    show(relabel(xs, 0))
    show(relabel(xs, 5))
    let i = 0
    while i < 3 {
        println(label(xs, i))
        i = i + 1
    }
}
//= stdout
//= a
//= 7
//= <9>
//= <b>
//= <6>
//= a
//= b
//= 2

// [proj-type] [rs-proj-slot] A union's projection arm given a computed owned
// value: on Rust the arm is a `Slot` inside the union.
//--- a_union_slot_holds_a_computed_owned_value
struct Tagged { v: proj Str | Int }

fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn main() [use] {
    use StdConsole()
    let xs = List("a", "b")
    let t = Tagged { v: label(1) }
    let u = Tagged { v: get(xs, 0) ?: unreachable!() }
    let w = Tagged { v: 3 }
    for x in List(t, u, w) {
        if x.v is Int {
            println("int ${x.v}")
        } else {
            println("str ${x.v}")
        }
    }
}
//= stdout
//= str #1
//= str a
//= int 3

// [rs-loop-temp] A pick over a view of a temporary, as an argument: the
// temporary is an owner of the body, so the view outlives the pick's block.
//--- a_pick_over_a_view_of_a_temporary_is_an_argument
fn main() [use] {
    use StdConsole()
    println(substr("hello", 1, 3) ?: "")
    println(substr("hello", 7, 9) ?: "none")
}
//= stdout
//= el
//= none

// [proj-local] A projection local assigned another inside a branch is
// re-pointed.
//--- a_projection_local_is_re_pointed_in_a_branch
fn main() [use] {
    use StdConsole()
    let xs = List("a", "b")
    let saved = get(xs, 0) ?: unreachable!()
    let i = 0
    for e in xs {
        if i == 1 {
            saved = e
        }
        i = i + 1
    }
    println(saved)
}
//= stdout
//= b

// [proj-type] [rs-proj-generic] A string pick in a generic `proj T` field at
// `T = Str`: Kotlin runs it; Rust refuses it (`rs-proj-generic:str-field`,
// the emit data's), the field being a `&String`.
//--- a_string_pick_in_a_generic_proj_field
// BACKENDS: kotlin
struct Pair<T, U>(a, b) {
    first: proj(a) T,
    second: proj(b) U
}

fn main() [use] {
    use StdConsole()
    let xs = List("a", "b")
    let ys = List(1, 2)
    let p = Pair { first: get(xs, 0) ?: unreachable!(), second: get(ys, 1) ?: unreachable!() }
    println("${p.first} ${p.second}")
}
//= stdout
//= a 2

// [copy-scalar-free] [rs-proj-slot] A scalar pick stored in a generic `proj T`
// field is the number, owned by the field: the struct may be returned, and a
// `for` element and a literal fit beside it.
//--- a_scalar_pick_in_a_generic_proj_field_is_returned
struct Pair<T, U>(a, b) {
    first: proj(a) T,
    second: proj(b) U
}

fn both_heads(xs: List<Int>, ys: List<Int>) -> Pair<Int, Int>(xs, ys) {
    return Pair { first: get(xs, 0) ?: unreachable!(), second: get(ys, 1) ?: unreachable!() }
}

fn pairs(xs: List<Int>, ys: List<Int>) [Console] -> None {
    for x in xs {
        for y in ys {
            let p = Pair { first: x, second: y }
            println("${p.first}${p.second}")
        }
    }
}

fn main() [use] {
    use StdConsole()
    let xs = List(1, 2)
    let ys = List(3, 4)
    let p = both_heads(xs, ys)
    println("${p.first} ${p.second}")
    let q = Pair { first: 5, second: p.second }
    println(q.first + q.second)
    pairs(List(7, 8), ys)
}
//= stdout
//= 1 4
//= 9
//= 73
//= 74
//= 83
//= 84

// [proj-type] [rs-proj-slot] An optional's projection arm and a union's, given
// computed owned values, borrows, `None` and scalars, read by narrowing, by
// `?:`, by `when` and passed on.
//--- optional_and_union_slots_are_read_every_way
struct Tagged { v: proj Str | Int }
struct Maybe(a) { v: proj(a) Str? }

fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn show(v: proj Str | Int) [Console] -> None {
    if v is Str { println("show ${v}") } else { println("show int ${v}") }
}

fn head_of(xs: List<Str>) -> Maybe(xs) {
    return Maybe { v: get(xs, 0) }
}

fn retag(v: proj Str | Int) [Console] -> None {
    let r = Tagged { v: v }
    show(r.v)
}

fn main() [use] {
    use StdConsole()
    let xs = List("a", "b")
    let t = Tagged { v: label(1) }
    let u = Tagged { v: get(xs, 0) ?: unreachable!() }
    show(t.v)
    show(u.v)
    retag(t.v)
    retag(7)
    let m = Maybe { v: label(2) }
    let n = Maybe { v: None }
    let o = head_of(xs)
    for x in List(m, n, o) {
        if x.v is Str { println("some ${x.v}") } else { println("none") }
        println(x.v ?: "dflt")
    }
    let k = t.v
    when k {
        is Str { println("k ${k}") }
        is Int { println("k int ${k}") }
    }
}
//= stdout
//= show #1
//= show a
//= show #1
//= show int 7
//= some #2
//= #2
//= none
//= dflt
//= some a
//= a
//= k #1

// [proj-type] [rs-proj-slot] An owned optional and an owned union stored whole
// into optional and union projection fields: on Rust each present projection
// arm is owned by its `Slot`.
//--- owned_optionals_and_unions_fill_slot_fields_whole
struct Tagged { v: proj Str | Int }
struct Maybe(a) { v: proj(a) Str? }

fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn find(n: Int) [] -> Str? {
    if n > 1 { return "f${n}" }
    return None
}

fn either(n: Int) [] -> Str | Int {
    if n > 1 { return "e${n}" }
    return n
}

fn main() [use] {
    use StdConsole()
    let a = Maybe { v: find(2) }
    let b = Maybe { v: find(0) }
    let c = Maybe { v: label(3) }
    println(a.v ?: "none")
    println(b.v ?: "none")
    println(c.v ?: "none")
    let t = Tagged { v: label(1) }
    let u = Tagged { v: either(2) }
    let w = Tagged { v: either(0) }
    for x in List(t, u, w) {
        if x.v is Int { println("int ${x.v}") } else { println("str ${x.v}") }
    }
}
//= stdout
//= f2
//= none
//= #3
//= str #1
//= str e2
//= int 0
