// [type-query] [type-assert] Asking for a place's type, and asserting it,
// as docs/language/Control-Flow.md "Finding out a type" writes them.

struct Parsing(r) canbe Mut {
    str: Str in r
    pos: Idx(str) Int
}

fn step(parsing: Mut Parsing(?r)) [] -> None => parsing: Mut {
    let { str, pos } = parsing
    type?(pos)
    type?(parsing.pos)
    type!(pos: Idx(str) Int)
    type!(pos: Idx(parsing.str) Int)
    pos++
    type!(pos: Int)
    if pos is Idx(str) {
        type!(pos: Idx(str) Int)
        parsing.pos = pos
    }
    let _shown = type?(parsing)
    type!(_shown: None)
}

provenance qualifier Good<T> for T

fn arms(v: Good Int | Str) [] -> None => v {
    type!(v: Good Int | Str)
    if v is Good {
        assert!((v :: -Good) is Int)
    }
}

fn main() {}

// `type!(place: T)` takes a whole type, a union and a `proj` included, and a
// field for its place; `assert!` is the runtime assertion, and `assert!(b:
// Bool)` is a parse error.
fn assertions(parsing: Parsing(?r), x: Int, o: Int?, b: Bool, xs: List<Str>, s: Str in xs | None) [] -> None => parsing, xs, s {
    type!(parsing.pos: Idx(parsing.str) Int)
    type!(o: Int | None)
    type!(s: Str in xs | None)
    assert!(x is Int)
    type!(b: Bool)
}
