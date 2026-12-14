// [stream-read] `std.stream`'s `Read<T, ...E> = Ok T ?| End ?| Err ...E`: what a read answers.
// `End` is a unit tag, `End` and `Err` are both marked, so a pick keeps the data and passes
// the ending or the failure on, and a `when` covers the three arms.

//--- the_three_arms_and_the_pick
import std.stream
import std.stream.Read

fn first(s: InStream) [Streams] -> Read<Int, Checked<StreamError>> => s {
    let r = read_int(s)
    //~ type[Read<Int, Checked<StreamError>>]
    type?(r)
    let n = r ?: return _
    //~ type[Read.Ok Int]
    type?(n)
    return Ok(n + 1)
}

fn ends() [] -> Read<Int, Str> {
    return End
}

fn fails() [] -> Read<Int, Str> {
    return Err "bad"
}

fn describe(r: Read<Int, Str>) [] -> Str => r {
    return when r {
        is Ok { "number ${r :: -Ok}" }
        is End { "end" }
        is Err { "failed: ${r :: -Err}" }
    }
}

fn defaults(r: Read<Int, Str>) [] -> Int => r {
    return r ?: 0
}

//--- every_arm_must_be_covered
import std.stream.Read

fn describe(r: Read<Int, Str>) [] -> Str => r {
    //~ error[when-exhaustive:missing-arms]
    return when r {
        is Ok { "number ${r :: -Ok}" }
        is Err { "failed" }
    }
}

//--- end_is_a_tag_not_a_struct
import std.stream.Read

fn ends() [] -> Read<Int, Str> {
    //~ error[tag-unit:not-a-struct]
    return End {}
}

//--- a_written_ok_err_set_is_ambiguous_beside_read
// [union-set] With `std.stream` in scope, `Ok T | Err E` is held by `Result` and by `Read`: it
// is refused, and `Result<T, E>` or an arm qualified with its union says which.
import std.stream

//~ error[union-set:ambiguous]
fn bare(x: Ok Int | Err Str) [] -> Int { return 1 }
fn spelled(x: Result<Int, Str>) [] -> Int { return 1 }
fn qualified(x: Result.(Ok Int | Err Str)) [] -> Int { return 1 }
