// [proj-mixed] [proj-local] A slot typed `T in xs` holds only
// projections: an owned value enters one through a literal (a constant
// place) or a name, and a value that may be either is the mixed union
// `Str in xs | Str` a pick or a join infers, whose arms a test tells apart;
// written, such a type is a union generic over the root with tagged arms
// (`type Text(l) = View (Str in l) | Owned Str`). A pick falls back to a
// literal as a projection, and to a computed value as the mixed union; a
// result union answers an owned arm.

//--- a_pick_falls_back_to_a_literal_or_keeps_both_arms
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
    when computed {
        is Str in _ { println("view ${computed}") }
        is Str { println("own ${computed}") }
    }
    let text = "hello"
    let part = substr(text, 1, 3) ?: ""
    let none = substr(text, 4, 9) ?: label(size(text))
    println("${part} [${substr(text, 9, 2) ?: ""}]")
    when none {
        is Str in _ { println("view ${none}") }
        is Str { println("own ${none}") }
    }
    let c = size(xs) > 1
    let joined = if c { label(3) } else { get(xs, 0) ?: unreachable!() }
    when joined {
        is Str in _ { println("view ${joined}") }
        is Str { println("own ${joined}") }
    }
    let i = 0
    while i < 3 {
        let e = get(xs, i) ?: label(i)
        when e {
            is Str in _ { println("view ${e}") }
            is Str { println("own ${e}") }
        }
        i = i + 1
    }
}
//= stdout
//= bo anonymous
//= own #2
//= el []
//= own #5
//= own #3
//= view ada
//= view bo
//= own #2

// [proj-mixed] [fate-mixed-arm] [rs-proj-partial] A change to the root
// poisons only the arms that might be projections: the tag test stays legal
// after it, and a value narrowed to the owned arm reads, narrowed before the
// change or after it. On Rust the value is held as positions (its
// projection arm an index into the root).
//--- a_mixed_value_reads_its_owned_arm_after_a_change_to_the_root
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn main() [use] {
    use StdConsole()
    let xs = Mut List("a", "b")
    let p = get(xs, 0) ?: label(3)
    let q = get(xs, 9) ?: label(4)
    if q is Str {
        add(xs, "c")
        println("early ${q}")
    }
    add(xs, "d")
    if p is Str { println("own ${p}") } else { println("p was a view") }
    when q {
        is Str in _ { println("q was a view") }
        is Str { println("own ${q}") }
    }
}
//= stdout
//= early #4
//= p was a view
//= own #4

//--- a_projection_local_is_assigned_a_literal_or_a_mixed_value
fn up(s: Str) [] -> Str? {
    if size(s) > 1 {
        return copy(substr(s, 1, size(s)))
    }
    return None
}

type Text(l) = View (Str in l) | Owned Str

fn walk_list(xs: List<Str>) [] -> Int => xs {
    let first = get(xs, 0)
    let k: Text(xs)? = if first is None { None } else { View first }
    let n = 0
    while k !is None {
        let here = when k {
            is View { copy(k) }
            is Owned { copy(k) }
        }
        n = n + 1
        let next = up(here)
        if next is None {
            k = None
        } else {
            k = Owned next
        }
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
    let v: Str in xs = "literal"
    println(v)
}
//= stdout
//= 3
//= b
//= now owned
//= literal

//--- a_result_union_answers_an_owned_arm
type Arm(l) = Seen (Str in l) | Count Int

fn first_or_size(s: Str, n: Int) [] -> Arm(s) => s {
    if n > 0 {
        return Count n
    }
    return Seen s
}

fn show(r: Arm(?l)) [Console] -> None {
    when r {
        is Count { println("int ${r}") }
        is Seen { println("str ${r}") }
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

// [proj-type] A list of read-only projections and a struct's
// `proj` field hold literals beside projections. A string literal is a
// `&'static str` on Rust, so these run on both backends.
//--- a_projection_slot_holds_a_literal_beside_a_projection
struct Holder(r) { elem: Str in r }

fn show_all(vs: List<Str in ?root>) [Console] -> None {
    for v in vs {
        println(v)
    }
}

fn main() [use] {
    use StdConsole()
    let xs = List("a", "b")
    let views: Mut List<Str in xs> = Mut List()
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

// [proj-mixed] A named value stored into a list of projections is a root of
// the list, which names it (`in (xs | l3 | e)`): the list borrows it, and a
// struct's `proj` field borrows one too. The list is printed and passed to
// a function that reads a list of projections.
//--- a_projection_slot_holds_a_named_owned_value
struct Holder(r) { elem: Str in r }

fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn show_all(vs: List<Str in ?root>) [Console] -> None {
    for v in vs {
        println(v)
    }
}

fn head_of(vs: List<Str in ?root>) [] -> Str {
    return copy(get(vs, 0) ?: "")
}

fn main() [use] {
    use StdConsole()
    let xs = List("a", "b")
    let l3 = label(3)
    let e = label(4)
    let views: Mut List<Str in (xs | l3 | e)> = Mut List()
    add(views, get(xs, 0) ?: unreachable!())
    add(views, l3)
    add(views, e)
    show_all(views)
    println(views)
    println("${head_of(views)} ${get(views, 1) ?: "?"}")
    let l5 = label(5)
    let h = Holder { elem: l5 }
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

// [proj-mixed] A list of projections given computed values is a list of the
// mixed union: it holds both, told apart by a test.
//--- a_list_of_mixed_values_holds_both_kinds
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn main() [use] {
    use StdConsole()
    let xs = List("a", "b")
    let views = Mut List(get(xs, 0) ?: label(0))
    add(views, label(3) ::)
    add(views, get(xs, 9) ?: label(4))
    for v in views {
        if v is Str { println("own ${v}") } else { println("view ${v}") }
    }
    println(size(views))
}
//= stdout
//= view a
//= own #3
//= own #4
//= 3

// [proj-type] A parameter that reads a list of projections takes a list
// holding borrows of named values, a list `filter` answers and a list of
// `for` elements alike; a second fn's list local is its own, and a generic
// `T in _` field given a named owned value and a literal.
//--- a_list_of_projections_parameter_takes_every_kind
struct Box2<T>(r) { item: T in r, tag: T }

fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn show_all(vs: List<Str in ?root>) [Console] -> None {
    for v in vs {
        println(v)
    }
    println(get(vs, 0) ?: "-")
}

fn other(xs: List<Str>) [] -> List<Str in xs> {
    let ws: Mut List<Str in xs> = Mut List()
    add(ws, get(xs, 0) ?: unreachable!())
    return ws
}

fn main() [use] {
    use StdConsole()
    let xs = List("a", "b")
    let l1 = label(1)
    let views: Mut List<Str in (xs | l1)> = Mut List()
    views.add(l1)
    add(views, get(xs, 1) ?: unreachable!())
    show_all(views)
    show_all(filter(xs, (s) -> s == "a"))
    let ws: Mut List<Str in xs> = Mut List()
    for e in xs {
        add(ws, e)
    }
    show_all(ws)
    println(other(xs))
    let b = Box2 { item: "lit", tag: "q" }
    let l3 = label(3)
    let c = Box2 { item: l3, tag: "r" }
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

// [proj-mixed] A result that may be a projection or an owned value the
// function computes says so, `-> Text(xs)`, and a function returning such a
// call passes it on.
//--- a_mixed_result_answers_a_computed_owned_value
type Text(l) = View (Str in l) | Owned Str

fn label(xs: List<Str>, i: Int) [] -> Text(xs) {
    if i < size(xs) {
        return View(get(xs, i) ?: unreachable!())
    }
    return Owned to_str(i)
}

fn relabel(xs: List<Str>, i: Int) [] -> Text(xs) {
    return label(xs, i + 1)
}

fn show(v: Text(?root)) [Console] -> None {
    when v {
        is View { println("<${v}>") }
        is Owned { println("(${v})") }
    }
}

fn main() [use] {
    use StdConsole()
    let xs = List("a", "b")
    show(label(xs, 0))
    show(label(xs, 7))
    let r = label(xs, 9)
    show(r)
    show(relabel(xs, 0))
    show(relabel(xs, 5))
    let i = 0
    while i < 3 {
        show(label(xs, i))
        i = i + 1
    }
}
//= stdout
//= <a>
//= (7)
//= (9)
//= <b>
//= (6)
//= <a>
//= <b>
//= (2)

// [proj-type] [proj-mixed] A union's projection arm given a named owned
// value borrows it.
//--- a_union_slot_holds_a_named_owned_value
type Arm(l) = Seen (Str in l) | Count Int
struct Tagged(r) { v: Arm(r) }

fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn tell(x: Tagged(?r)) [Console] -> None {
    let v = x.v
    when v {
        is Count { println("int ${v}") }
        is Seen { println("str ${v}") }
    }
}

fn main() [use] {
    use StdConsole()
    let xs = List("a", "b")
    let l1 = label(1)
    let t = Tagged { v: Seen l1 }
    let u = Tagged { v: Seen(get(xs, 0) ?: unreachable!()) }
    let w = Tagged { v: Count 3 }
    tell(t)
    tell(u)
    tell(w)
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

// [proj-root-const] Views into string literals are in the constant root:
// one stored in a list of a place's views, a local re-pointed from one into
// a place.
//--- literals_views_fit_a_places_root
fn main() [use] {
    use StdConsole()
    let xs = "${1}hello"
    let k = substr("hello", 0, 1) ?: ""
    println(k)
    k = substr(xs, 1, 3) ?: ""
    println(k)
    let ls = Mut List<Str in xs>()
    add(ls, substr("hi", 0, 1) ?: unreachable!())
    add(ls, substr(xs, 0, 1) ?: unreachable!())
    let j = substr(xs, 0, 2) ?: substr(xs, 0, 1) ?: ""
    add(ls, j)
    for s in ls {
        println(s)
    }
}
//= stdout
//= h
//= he
//= h
//= 1
//= 1h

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

// [proj-type] [rs-proj-generic] A string pick in a generic `T in _` field at
// `T = Str`: Kotlin runs it; Rust refuses it (`rs-proj-generic:str-field`,
// the emit data's), the field being a `&String`.
//--- a_string_pick_in_a_generic_proj_field
// BACKENDS: kotlin
struct Pair<T, U>(a, b) {
    first: T in a,
    second: U in b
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

// [copy-scalar-free] [rs-proj-generic] A scalar pick stored in a generic
// `T in _` field: on Rust the field borrows the element picked, so the
// struct may be returned, and a `for` element and a literal fit beside it.
//--- a_scalar_pick_in_a_generic_proj_field_is_returned
struct Pair<T, U>(a, b) {
    first: T in a,
    second: U in b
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

// [proj-type] An optional's projection arm and a union's, given
// named owned values, borrows, `None` and scalars, read by narrowing, by
// `?:`, by `when` and passed on.
//--- optional_and_union_slots_are_read_every_way
type Arm(l) = Seen (Str in l) | Count Int
struct Tagged(r) { v: Arm(r) }
struct Maybe(a) { v: (Str in a)? }

fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn show(v: Arm(?root)) [Console] -> None {
    when v {
        is Seen { println("show ${v}") }
        is Count { println("show int ${v}") }
    }
}

fn head_of(xs: List<Str>) -> Maybe(xs) {
    return Maybe { v: get(xs, 0) }
}

fn retag(v: Arm(?root)) [Console] -> None {
    let r = Tagged { v: v }
    show(r.v)
}

fn tell(x: Maybe(?a)) [Console] -> None {
    if x.v is Str { println("some ${x.v}") } else { println("none") }
    println(x.v ?: "dflt")
}

fn main() [use] {
    use StdConsole()
    let xs = List("a", "b")
    let l1 = label(1)
    let t = Tagged { v: Seen l1 }
    let u = Tagged { v: Seen(get(xs, 0) ?: unreachable!()) }
    show(t.v)
    show(u.v)
    retag(t.v)
    retag(Count 7)
    let l2 = label(2)
    let m = Maybe { v: l2 }
    let n = Maybe { v: None }
    let o = head_of(xs)
    tell(m)
    tell(n)
    tell(o)
    let k = t.v
    when k {
        is Seen { println("k ${k}") }
        is Count { println("k int ${k}") }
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

// [proj-type] [proj-mixed] A named owned optional stored whole into an
// optional projection field borrows it.
//--- named_optionals_and_unions_fill_projection_fields_whole
struct Maybe(a) { v: (Str in a)? }

fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn find(n: Int) [] -> Str? {
    if n > 1 { return "f${n}" }
    return None
}

fn main() [use] {
    use StdConsole()
    let f2 = find(2)
    let f0 = find(0)
    let l3 = label(3)
    let a = Maybe { v: f2 }
    let b = Maybe { v: f0 }
    let c = Maybe { v: l3 }
    println(a.v ?: "none")
    println(b.v ?: "none")
    println(c.v ?: "none")
}
//= stdout
//= f2
//= none
//= #3

// [proj-mixed] [rs-proj-mixed] A mixed field is read through its arms, a
// named optional is lent into a field of borrowed arms, and a join whose
// arms come in the other order is rewrapped into a mixed parameter.
//--- a_mixed_field_and_a_lent_optional
type Text(l) = View (Str in l) | Owned Str
struct Holder(r) { elem: Text(r) }
struct Maybe(a) { v: (Str in a)? }

fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn find(n: Int) [] -> Str? {
    if n > 1 { return "f${n}" }
    return None
}

fn say(v: Text(?root)) [Console] -> None {
    when v {
        is View { println("view ${v}") }
        is Owned { println("own ${v}") }
    }
}

fn main() [use] {
    use StdConsole()
    let xs = List("a", "b")
    let h = Holder { elem: Owned label(2) }
    let g = Holder { elem: View(get(xs, 1) ?: unreachable!()) }
    say(h.elem)
    say(g.elem)
    let f = find(3)
    let m = Maybe { v: f }
    println(m.v ?: "none")
    let c = size(xs) > 1
    let joined: Text(xs) = if c { Owned label(4) } else { View(get(xs, 0) ?: unreachable!()) }
    say(joined)
}
//= stdout
//= own #2
//= view b
//= f3
//= own #4

//--- a_concrete_list_of_projections_given_a_list_of_borrows
// [rs-slot-root] A list `filter` answered over a read-only list is a list
// of borrows on Rust, which `xs` takes; an owned list is refused there
// (`rs-slot-root:concrete-element`, Rust emit data
// `types/owned_in_projections.sv`).
struct Fighter { name: Str, hp: Int }

fn total_ro(xs: List<Fighter in ?r>) -> Int {
    let n = 0
    for x in xs { n = n + x.hp }
    return n
}

fn main() [use] {
    use StdConsole()
    let ro = List(Fighter { name: "a", hp: 3 }, Fighter { name: "b", hp: 4 })
    let few = filter(ro, (f) -> f.hp > 3)
    println(total_ro(few))
}
//= stdout
//= 4
