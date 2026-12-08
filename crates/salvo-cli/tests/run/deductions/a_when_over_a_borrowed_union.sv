// [when-proj-subject] a `when` over a borrowed union narrows to borrowed arms
//
// `Json in _` is matched arm by arm, each arm a `Json.Str in _` whose fields
// read as borrows: on Rust the subject is a union of borrows (a kept
// parameter) or an `&UnionN` (a `for` element, an entry's value), and a
// borrowed union handed on to a `proj` parameter lends with `as_ref`. The
// elements are built with an explicit type argument, which each one widens
// to [call-type-args].

// Rust only: a union declared in a namespace or named like one is refused on Kotlin
// (`kt-union-namespaced`) until its design is picked up.
//--- the_json_printer
// BACKENDS: rust
namespace Json {
    struct Object { value: Map<Str, Json> }
    struct Array { value: List<Json> }
    struct Str { value: Str }
    struct Number { value: Int }
    struct Bool { value: Bool }
    struct Null {}
}

type Json = Json.Object | Json.Array | Json.Str | Json.Number | Json.Bool | Json.Null

fn to_str(json: Json in ?root) -> Str {
    return when json {
        is .Object { json.to_str() }
        is .Array { json.to_str() }
        is .Str { "\"${json.value}\"" }
        is .Number { "${json.value}" }
        is .Bool { "${json.value}" }
        is .Null { "null" }
    }
}

fn to_str(json: Json.Object) -> Str {
    let str = Mut Str("{")
    let remaining_entries = json.value.size()
    for entry in json.value {
        str.append("${entry.key}: ")
        str.append(entry.value.to_str())
        if remaining_entries-- > 1 {
            str.append(", ")
        }
    }
    str.append("}")
    return str
}

fn to_str(json: Json.Array) -> Str {
    let str = Mut Str("[")
    let remaining = json.value.size()
    for elem in json.value {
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
    m.put("a", Json.Str { value: "x" })
    m.put("b", Json.Number { value: 3 })
    m.put("c", Json.Array { value: List<Json>(Json.Bool { value: true }, Json.Null {}) })
    let j: Json = Json.Object { value: m }
    println(to_str(j))
}
//= stdout
//= {a: "x", b: 3, c: [true, null]}

// Rust only: a union declared in a namespace or named like one is refused on Kotlin
// (`kt-union-namespaced`) until its design is picked up.
//--- the_json_printer_in_the_alias_body
// BACKENDS: rust
// [type-union-body] The same printer with the union's `to_str` written in
// its body: the body fn and the arms' top-level overloads rank as before —
// the entry's `Json in _` value and the whole `Json` reach the body fn, a
// `Json.Object` and the narrowed `json` inside `is .Object` reach the arm's.
namespace Json {
    struct Object { value: Map<Str, Json> }
    struct Array { value: List<Json> }
    struct Str { value: Str }
    struct Number { value: Int }
    struct Bool { value: Bool }
    struct Null {}
}

type Json = Json.Object | Json.Array | Json.Str | Json.Number | Json.Bool | Json.Null {
    fn to_str(json: Json in ?root) -> Str {
        return when json {
            is .Object { json.to_str() }
            is .Array { json.to_str() }
            is .Str { "\"${json.value}\"" }
            is .Number { "${json.value}" }
            is .Bool { "${json.value}" }
            is .Null { "null" }
        }
    }
}

fn to_str(json: Json.Object) -> Str {
    let str = Mut Str("{")
    let remaining_entries = json.value.size()
    for entry in json.value {
        str.append("${entry.key}: ")
        str.append(entry.value.to_str())
        if remaining_entries-- > 1 {
            str.append(", ")
        }
    }
    str.append("}")
    return str
}

fn to_str(json: Json.Array) -> Str {
    let str = Mut Str("[")
    let remaining = json.value.size()
    for elem in json.value {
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
    m.put("a", Json.Str { value: "x" })
    m.put("b", Json.Number { value: 3 })
    m.put("c", Json.Array { value: List<Json>(Json.Bool { value: true }, Json.Null {}) })
    let j: Json = Json.Object { value: m }
    println(to_str(j))
    println(to_str(Json.Object { value: Map<Str, Json>() }))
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
