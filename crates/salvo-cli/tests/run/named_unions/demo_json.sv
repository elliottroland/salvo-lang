// The shapes of a JSON module, run: a tag's payload is one primary expression
// [union-tag-payload-primary], a subset group under a tag [union-subset-spelling], tuples whose
// elements lift into the union at a call [union-lift-tuple], a qualified auto-tagged arm applied
// to a value [union-tag-auto-apply], a tagged value lifted through a nested union
// [union-lift-nested], a kept arm read as its payload, and unit arms answering `over` leaves
// [call-over-unit].

//--- a_json_module_parses_and_compares
struct Diagnostic {
    pos: Int,
    message: Str
}

type JsonError = Empty | UnexpectedEnd | Invalid Diagnostic

type Json = Array List<Json> | Str | Bool | Null : Eq<self>, ToStr<self> {
    fn eq(a: Json, b: Json) -> Bool {
        return eq(a, b) over * else { false }
    }
    fn to_str(json: Json) -> Str {
        return to_str(json) over *
    }
}

fn show(r: Ok Json | Err JsonError) -> Str {
    return when r {
        is Ok r_ok { r_ok.to_str() }
        is Err r_err {
            when r_err {
                is Empty { "empty" }
                is UnexpectedEnd { "unexpected end" }
                is Invalid r_invalid { "invalid at ${r_invalid.pos}: ${r_invalid.message}" }
            }
        }
    }
}

fn literal(text: Str) -> Ok Json.(Bool | Null) | Err JsonError {
    let known = List<(Str, Json)>(("true", Json.Bool true), ("false", false), ("null", Null))
    for (word, json) in known {
        if word == text {
            when json {
                is Bool { return Ok json }
                is Null { return Ok json }
                is Array { return Err Empty }
                is Str { return Err Empty }
            }
        }
    }
    if text.size() == 0 {
        return UnexpectedEnd
    }
    return Err Invalid Diagnostic { pos: 0, message: "unknown ${text}" }
}

fn key(text: Str) -> Ok Json.Str | Err JsonError {
    if text.size() == 0 {
        return Err(Invalid Diagnostic { pos: 1, message: "empty key" })
    }
    return Ok Json.Str text.copy()
}

fn object(k: Str, v: Str) -> Ok Json | Err JsonError {
    let m = Mut Map<Str, Json>()
    let name = key(k) ?: return _
    let value = literal(v) ?: return _
    let json = value :: Json
    m.put(name, copy(json))
    return Ok Array(List<Json>(Json.Str "${m.size()}", json))
}

fn main() [use] {
    use StdConsole()
    println(show(literal("true") :: Result<Json, JsonError>))
    println(show(literal("null") :: Result<Json, JsonError>))
    println(show(literal("") :: Result<Json, JsonError>))
    println(show(literal("nope") :: Result<Json, JsonError>))
    println(show(object("a", "false")))
    println(show(object("", "false")))
    println(show(UnexpectedEnd))
    let a: Json = Array(List<Json>(Json.Null, "x", true))
    let b: Json = Array(List<Json>(Null, "x", true))
    let c: Json = Array(List<Json>("x", Null, true))
    let n: Json = Null
    println("${a == b} ${a == c} ${n == n} ${n == a}")
}
//= stdout
//= true
//= Null
//= unexpected end
//= invalid at 0: unknown nope
//= [1, false]
//= invalid at 1: empty key
//= unexpected end
//= true false true false

//--- a_function_declared_for_a_unit_arm_answers_its_leaf
// [call-over-unit] A `to_str` declared for `Json.Null` is called; `Flag`'s `Off` has none, so its
// leaf is the tag's name.
type Json = Str | Null : ToStr<self> {
    fn to_str(json: Json) -> Str {
        return to_str(json) over *
    }
}

fn to_str(n: Json.Null) -> Str {
    return "null"
}

type Flag = On | Off : ToStr<self> {
    fn to_str(f: Flag) -> Str {
        return to_str(f) over *
    }
}

fn main() [use] {
    use StdConsole()
    let n: Json = Null
    let s: Json = "s"
    let f: Flag = Off
    println("${n} ${s} ${f}")
}
//= stdout
//= null s Off
