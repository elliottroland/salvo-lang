// [option-arms] `T?` is std's `Option<T>`, at run time the optional it always was:
// lifting into `Some`, `Some` written out, reach-through checks on an optional of
// a named union, joins with `None`, and a written `A | B | None` naming its union.

//--- option_sugar_runs_on_both_backends
struct Num { value: Int }
struct Null {}
type Json = Num | Null
type IntOrStr = Int | Str

fn describe(x: Number?) [] -> Str => x {
    if x is Int x_int {
        return "int ${x_int + 1}"
    }
    if x is None {
        return "none"
    }
    return when x {
        is Long x_long { "long ${x_long}" }
        is Double | Float { "real" }
    }
}

fn json(j: Json?) [] -> Str => j {
    if j is None {
        return "none"
    }
    return when j {
        is Num j_num { "num ${j_num.value}" }
        is Null { "null" }
    }
}

fn mixed(x: Int | Str | None) [] -> Str => x {
    return when x {
        is Int x_int2 { "i${x_int2}" }
        is Str x_str { "s${x_str}" }
        is None { "-" }
    }
}

fn wrap(n: Number) [] -> Str => n {
    return describe(n)
}

fn pick(c: Bool, d: Bool) [] -> Number? {
    let j = if c { 1 } else { if d { 2L } else { None } }
    return j
}

fn main() [use] -> None {
    use StdConsole()
    let a: Int? = Some 3
    let b: Option<Int> = 4
    println("${a ?: 0} ${b ?: 0}")
    println(describe(41))
    println(describe(7L))
    println(describe(None))
    println(describe(2.5))
    println(wrap(9))
    println(json(Num { value: 5 }))
    println(json(Null {}))
    println(json(None))
    println(mixed(1))
    println(mixed("x"))
    println(mixed(None))
    println(describe(pick(true, true)))
    println(describe(pick(false, true)))
    println(describe(pick(false, false)))
}
//= stdout
//= 3 4
//= int 42
//= long 7
//= none
//= real
//= int 10
//= num 5
//= null
//= none
//= i1
//= sx
//= -
//= int 2
//= long 2
//= none

//--- an_optional_two_unions_down_is_its_payload_without_none
// `Outer?` is `Option<Outer>`: its value without `None` is the `Outer` it holds,
// the `Code` arm (and the `ParseError` inside it) kept whole.
struct Timeout {}
type ParseError = UnexpectedEnd | InvalidValue Str
type Code = ParseError | Timeout
type Outer = Code | Bool

fn code(c: Code) -> Str {
    return when c {
        is ParseError { "parse" }
        is Timeout { "timeout" }
    }
}

fn name(o: Outer) -> Str {
    return when o {
        is Code o_code { code(o_code) }
        is Bool o_bool { "bool ${o_bool}" }
    }
}

fn opt(o: Outer?) -> Str {
    if o is None {
        return "none"
    }
    let Some o_some = o
    return name(o_some)
}

fn main() [use] {
    use StdConsole()
    let p: ParseError = InvalidValue "x"
    let c: Code = p
    let a: Outer = c
    let t: Code = Timeout {}
    let b: Outer = t
    let n: Outer? = None
    println(opt(a))
    println(opt(b))
    println(opt(true))
    println(opt(n))
}
//= stdout
//= parse
//= timeout
//= bool true
//= none
