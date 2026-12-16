// [option-arms] An `Option` of a proper subset of a named union (`Json.(Bool | Null)?`) is held in
// its ceiling's runtime form with a `None` beside it: a `for` that breaks with a value of the
// subset gives that optional, never an optional of it, and a pick over it tests the subset's arms
// of the ceiling (it tested none, `matches!(value, )` on Rust).

//--- a_pick_over_an_optional_of_a_written_subset
import std.throw.Throw

struct Bad { message: Str }

type Json = Array List<Json> | Str | Bool | Null

fn pick(text: Str) [Throw<Bad>] -> Json.(Bool | Null) {
    let value = for (literal, json) in List<(Str, Json.(Bool | Null))>(("true", Json.Bool true), ("false", Json.Bool false), ("null", Null)) {
        if literal == text {
            break json
        }
    }
    return value ?: throw(Bad { message: "unknown ${text}" })
}

fn show(j: Json.(Bool | Null)) -> Str {
    return when j {
        is Bool { "bool ${j :: Bool}" }
        is Null { "null" }
    }
}

fn kind(text: Str) [use] -> Str {
    let r = try { show(pick(text)) }
    when r {
        is Bad r_bad {
        return r_bad.message
    }
        is Ok r_ok {
    return r_ok
        }
    }
}

fn found(text: Str) -> Str {
    let value = for (literal, json) in List<(Str, Json.(Bool | Null))>(("true", Json.Bool true), ("null", Null)) {
        if literal == text {
            break json
        }
    }
    if value is None {
        return "absent"
    }
    return "present"
}

fn main() [use] -> None {
    use StdConsole()
    println(kind("true"))
    println(kind("false"))
    println(kind("null"))
    println(kind("zzz"))
    println(found("null"))
    println(found("zzz"))
}
//= stdout
//= bool true
//= bool false
//= null
//= unknown zzz
//= present
//= absent
