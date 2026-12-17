// [when-proj-subject] a `when` over a borrowed union narrows to borrowed arms
//
// `Json in _` is matched arm by arm, each arm a `Json.Str in _` whose fields
// read as borrows: on Rust the subject is a union of borrows (a kept
// parameter) or an `&UnionN` (a `for` element, an entry's value), and a
// borrowed union handed on to a `proj` parameter lends with `as_ref`. The
// elements are built with an explicit type argument, which each one widens
// to [call-type-args].

//--- the_json_printer
type Json = Object Map<Str, Json> | Array List<Json> | Str Str | Number Int | Bool Bool | Null

fn to_str(json: Json in ?root) -> Str {
    return when json {
        is Object { object_text(json) }
        is Array { array_text(json) }
        is Json.Str { "\"${json}\"" }
        is Number { "${json}" }
        is Json.Bool { "${json}" }
        is Null { "null" }
    }
}

fn object_text(json: Map<Str, Json> in ?r) -> Str {
    let str = Mut Str("{")
    let remaining_entries = json.size()
    for entry in json {
        str.append("${entry.key}: ")
        str.append(entry.value.to_str())
        if remaining_entries-- > 1 {
            str.append(", ")
        }
    }
    str.append("}")
    return str
}

fn array_text(json: List<Json> in ?r) -> Str {
    let str = Mut Str("[")
    let remaining = json.size()
    for elem in json {
        str.append(elem.to_str())
        if remaining-- > 1 {
            str.append(", ")
        }
    }
    str.append("]")
    return str
}

fn main() [use] {
    use StdConsole()
    let m = Mut Map<Str, Json>()
    m.put("a", Json.Str "x")
    m.put("b", Json.Number 3)
    let items = List<Json>(Json.Bool true, Null)
    m.put("c", Json.Array items)
    let entries: Map<Str, Json> = m
    let j: Json = Json.Object entries
    println(to_str(j))
}
//= stdout
//= {a: "x", b: 3, c: [true, null]}

//--- the_json_printer_in_the_alias_body
// [type-union-body] The same printer with the union's `to_str` written in
// its body: the entry's `Json in _` value and the whole `Json` reach the body
// fn, by name, by `to_str@Json` and through interpolation.
type Json = Object Map<Str, Json> | Array List<Json> | Str Str | Number Int | Bool Bool | Null {
    fn to_str(json: Json in ?root) -> Str {
        return when json {
            is Object { object_text(json) }
            is Array { array_text(json) }
            is Json.Str { "\"${json}\"" }
            is Number { "${json}" }
            is Json.Bool { "${json}" }
            is Null { "null" }
        }
    }
}

fn object_text(json: Map<Str, Json> in ?r) -> Str {
    let str = Mut Str("{")
    let remaining_entries = json.size()
    for entry in json {
        str.append("${entry.key}: ")
        str.append(entry.value.to_str())
        if remaining_entries-- > 1 {
            str.append(", ")
        }
    }
    str.append("}")
    return str
}

fn array_text(json: List<Json> in ?r) -> Str {
    let str = Mut Str("[")
    let remaining = json.size()
    for elem in json {
        str.append(elem.to_str())
        if remaining-- > 1 {
            str.append(", ")
        }
    }
    str.append("]")
    return str
}

fn main() [use] {
    use StdConsole()
    let m = Mut Map<Str, Json>()
    m.put("a", Json.Str "x")
    m.put("b", Json.Number 3)
    let items = List<Json>(Json.Bool true, Null)
    m.put("c", Json.Array items)
    let entries: Map<Str, Json> = m
    let j: Json = Json.Object entries
    println(to_str(j))
    let none = Map<Str, Json>()
    let empty: Json = Json.Object none
    println(to_str(empty))
    println(to_str@Json(j))
    let f = to_str@Json
    println(f(j))
    println("${j}")
}
//= stdout
//= {a: "x", b: 3, c: [true, null]}
//= {}
//= {a: "x", b: 3, c: [true, null]}
//= {a: "x", b: 3, c: [true, null]}
//= {a: "x", b: 3, c: [true, null]}

//--- heads_bindings_and_guards
struct A { x: Int, name: Str }
struct B { s: Str }
struct C {}
type ABC = A | B | C

fn len(s: Str) [] -> Int => s { return s.size() }

fn label(v: ABC in ?root) [] -> Str {
    return when v {
        is A a { "A${a.x}" }
        is B | C { "other" }
    }
}

fn guard(v: ABC in ?root) [] -> Str {
    when v {
        is C { return "c" }
        is A | B { }
    }
    return when v {
        is A { "a${len(v.name)}" }
        is B { "b${len(v.s)}" }
    }
}

fn main() [use] {
    use StdConsole()
    let l = List<ABC>(A { x: 1, name: "one" }, B { s: "bee" }, C {})
    for v in l {
        let t = when v {
            is A { "A${v.x}" }
            is B {
                let s = v.s
                "B${s}${len(s)}"
            }
            is C { "C" }
        }
        println("${t} ${label(v)} ${guard(v)}")
    }
    let second = when e = get(l, 1) ?: unreachable!() {
        is B { e.s }
        is A | C { "?" }
    }
    println(second)
}
//= stdout
//= A1 A1 a3
//= Bbee3 other b3
//= C other c
//= bee

//--- a_borrowed_optional
struct A { x: Int, name: Str }

fn describe(a: A in ?root) [] -> Str { return "d${a.x}" }

fn main() [use] {
    use StdConsole()
    let opts = List<A?>(A { x: 7, name: "seven" }, None)
    for o in opts {
        let w = when o {
            is A { o.name }
            is None { "absent" }
        }
        println("${o?.x ?: -1} ${o?.name ?: "none"} ${o?.describe() ?: "nd"} ${w}")
    }
}
//= stdout
//= 7 seven d7 seven
//= -1 none nd absent

//--- a_borrow_of_a_union_is_a_union_of_borrows
// A borrowed union is a borrow of whichever arm it holds: matched, each arm
// reads as a borrow; narrowed by a guard it passes on to a narrower `proj`
// union, Copy-scalar arms read as values, and a kept `(A?) in _` parameter
// takes `?.`.
struct A { x: Int }
struct B { s: Str }
struct C {}
type ABC = A | B | C

fn takes_int(n: Int) [] -> Int { return n + 1 }

fn spread(v: ABC in ?root) [] -> Str {
    return when v {
        is A { "A${v.x}" }
        is B { v.s }
        is C { "c" }
    }
}

fn opt_param(o: (A?) in ?root) [] -> Int {
    return o?.x ?: -1
}

fn pair(v: (A | B) in ?root) [] -> Str {
    return when v {
        is A { "pa" }
        is B { "pb" }
    }
}

fn narrowed_on(v: ABC in ?root) [] -> Str {
    when v {
        is C { return "nc" }
        is A | B { }
    }
    return pair(v)
}

fn main() [use] {
    use StdConsole()
    let l = List<ABC>(A { x: 1 }, B { s: "bee" }, C {})
    for v in l {
        println(spread(v))
        let w: ABC in v = v
        println(spread(w))
        println(narrowed_on(v))
    }
    let ns = List<Int | Str>(1, "two")
    for v in ns {
        let t = when v {
            is Int { "${takes_int(v)}" }
            is Str { "${v}" }
        }
        println(t)
    }
    let os = List<Int?>(4, None)
    let n = 0
    for o in os {
        n += o ?: 0
    }
    println("${n}")
    let ao = List<A?>(A { x: 3 }, None)
    for o in ao {
        println("${opt_param(o)}")
    }
}

type IntOrStr = Int | Str
//= stdout
//= A1
//= A1
//= pa
//= bee
//= bee
//= pb
//= c
//= c
//= nc
//= 2
//= two
//= 4
//= 3
//= -1

//--- a_when_over_a_borrowed_optional_of_a_union
// [option-arms] [when-proj-subject] `get` over a list of a union answers an optional of the
// borrowed union: written heads take its arms, each borrowed, and `is` reaches them too.
struct A { x: Int }
struct B { s: Str }
type AB = A | B

fn g(vs: List<AB>, i: Int) [Console] -> None {
    when z = get(vs, i) {
        is None { println("none") }
        is A z_a { println("a ${z_a.x}") }
        is B z_b { println("b ${z_b.s}") }
    }
    let w = get(vs, i)
    if w is B { println("is b ${w.s}") }
}

fn h(vs: List<Number.(Int | Long)>) [Console] -> None {
    let w = get(vs, 1)
    if w is Long { println("long ${w}") } else { println("not long") }
}

fn main() [use] {
    use StdConsole()
    let vs = List<AB>(B { s: "q" }, A { x: 1 })
    g(vs, 0)
    g(vs, 1)
    g(vs, 2)
    h(List<Number.(Int | Long)>(1, 2L))
    h(List<Number.(Int | Long)>(1, 2))
}
//= stdout
//= b q
//= is b q
//= a 1
//= none
//= long 2
//= not long
