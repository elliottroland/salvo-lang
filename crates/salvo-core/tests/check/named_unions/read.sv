// [stream-read] `std.stream`'s `Read<T, ...E> = Ok T ?| End ?| Err ...E`: what a read answers.
// `End` is a unit tag, `End` and `Err` are both marked, so a pick keeps the data and passes
// the ending or the failure on, and a `when` covers the three arms.

//--- end_is_a_tag_not_a_struct
import std/stream/Read

fn ends() [] -> Read<Int, Str> {
    //~ error[tag-unit:not-a-struct]
    return End {}
}

//--- a_written_ok_err_set_is_ambiguous_beside_read
// [union-set] With `std.stream` in scope, `Ok T | Err E` is held by `Result` and by `Read`: it
// is refused, and `Result<T, E>` or an arm qualified with its union says which.
import std/stream/

//~ error[union-set:ambiguous]
fn bare(x: Ok Int | Err Str) [] -> Int { return 1 }
fn spelled(x: Result<Int, Str>) [] -> Int { return 1 }
fn qualified(x: Result.(Ok Int | Err Str)) [] -> Int { return 1 }
