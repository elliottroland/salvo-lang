// [implicit-recursive] [union-recursive] A recursive union's own `to_str` and `eq`, declared in its
// body, fill the implicits of the `List<Json>` and `Map<Str, Json>` calls they make: the
// function declared for the type fills an implicit for that same type, from inside its own body
// too, which is ordinary recursion at run time.

//--- a_recursive_json_prints_and_compares
type Json = Object Map<Str, Json> | Array List<Json> | Str | Number | Bool | Null : ToStr<self>, Eq<self> {
    fn to_str(json: Json) -> Str {
        return when json {
            is Object o { o.to_str() }
            is Array a { a.to_str() }
            is Str s { "\"${s}\"" }
            is Number { "0" }
            is Bool b { b.to_str() }
            is Null { "null" }
        }
    }
    fn eq(a: Json, b: Json) -> Bool {
        if a is Array x {
            if b is Array y {
                return x == y
            }
            return false
        }
        if a is Object x {
            if b is Object y {
                return x == y
            }
            return false
        }
        return a.to_str() == b.to_str()
    }
}

fn main() [use] {
    use StdConsole()
    let xs: Json = Array(List<Json>("a", true, Null, Array(List<Json>(false))))
    let ys: Json = Array(List<Json>("a", true, Null, Array(List<Json>(false))))
    let zs: Json = Array(List<Json>("a", true, Null, Array(List<Json>(true))))
    let m = Mut Map<Str, Json>()
    m.put("k", copy(xs))
    let o: Json = Object(m)
    println(xs.to_str())
    println(o.to_str())
    println("${xs == ys} ${xs == zs} ${o == o}")
}
//= stdout
//= ["a", true, null, [false]]
//= {k: ["a", true, null, [false]]}
//= true false true

//--- the_demo_json_compares_over_its_arms_and_folds_optionals
// The demo's shapes: `eq` dispatched over every arm (the `Object` arm reaches `Map`'s `eq`,
// whose `?eq` is this `eq`), a `to_str` binding the `Number` arm, and a generic `to_json` over
// an optional whose missing value is `Json.Null`.
type Json = Object Map<Str, Json> | Array List<Json> | Str | Number | Bool | Null : Eq<self>, ToStr<self> {
    fn eq(a: Json, b: Json) -> Bool {
        // `Null` has no `eq` of its own: an `over` leaf for it would reach this `eq` again.
        if a is Null {
            return b is Null
        }
        return eq(a, b) over * else { false }
    }
    fn to_str(json: Json) -> Str {
        return when json {
            is Object o { o.to_str() }
            is Array a { a.to_str() }
            is Str s { "\"${s}\"" }
            is Number n { n.to_str() }
            is Bool b { b.to_str() }
            is Null { "null" }
        }
    }
}

fn to_json(i: Int) [] -> Json {
    return i
}

fn to_json<T>(value: T?, ?to_json: (T) -> Json) [] -> Json {
    return value?.to_json() ?: Json.Null
}

fn main() [use] {
    use StdConsole()
    let some: Int? = 3
    let none: Int? = None
    let a: Json = Array(List<Json>(to_json(some), to_json(none), 2.5))
    let b: Json = Array(List<Json>(to_json(some), Json.Null, 2.5))
    let m = Mut Map<Str, Json>()
    m.put("k", copy(a))
    let o: Json = Object(m)
    println(a.to_str())
    println(o.to_str())
    println("${a == b} ${a == o} ${o == o} ${Json.Null == to_json(none)}")
}
//= stdout
//= [3, null, 2.5]
//= {k: [3, null, 2.5]}
//= true false true true

//--- a_number_arm_binds_and_an_optional_of_a_recursive_union_folds
// [union-narrow-arm] `is Number n` binds the arm's payload, a `Number`; `?:` over an optional of
// a union that names itself keeps the union, on Rust read through the narrowing.
type V = Text Str | Number | Null
type W = Arr List<W> | Text2 Str | Null2

fn show(x: V) [] -> Str {
    return when x {
        is Text t { t }
        is Number n { n.to_str() }
        is Null { "null" }
    }
}

fn first_number(x: V) [] -> Str {
    if x is Number n {
        return n.to_str()
    }
    return "other"
}

fn or_null(x: W?) [] -> W {
    return x ?: Null2
}

fn or_v_null(x: V?) [] -> V {
    return x ?: V.Null
}

fn main() [use] {
    use StdConsole()
    println("${show(3)} ${show(2.5)} ${show(Text "a")} ${show(Null)}")
    println("${first_number(4L)} ${first_number(Null)}")
    let none: W? = None
    let some: W? = Arr(List<W>(Text2 "x"))
    println("${or_null(none) is Null2} ${or_null(some) is Arr}")
    let nv: V? = None
    println(or_v_null(nv) is Null)
}
//= stdout
//= 3 2.5 a null
//= 4 other
//= true true
//= true
