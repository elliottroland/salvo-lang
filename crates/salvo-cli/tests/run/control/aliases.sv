// `alias` statements [alias]
//
// Compile-and-run data ([test-run-data]): after `alias { str, pos } = c`,
// `pos` is `c.pos`, so a write through `pos` is a write of the field, a read
// sees its current value, and both backends print the same.

// A cursor over a string, as a JSON reader's: every loop reads and steps the
// cursor's own `pos` through its alias, so nothing is checked back in.
// Rust only: a union declared in a namespace or named like one is refused on Kotlin
// (`kt-union-namespaced`) until its design is picked up.
//--- a_cursor_parsing_loop
// BACKENDS: rust
struct Cursor(r) canbe Mut {
    str: Str in r
    pos: Int
}

namespace Token {
    struct Number {
        value: Int
    }
    struct Word {
        text: Str
    }
    struct End {}
}

type Token = Token.Number | Token.Word | Token.End

fn skip_spaces(c: Mut Cursor(?r)) [] -> None => c: Mut {
    alias { str, pos } = c
    while pos is Idx(str) && str.char_at(pos) == ' ' {
        ++pos
    }
}

fn next_number(c: Mut Cursor(?r)) [] -> Int => c: Mut {
    let digits = Mut Str()
    alias { str: text, pos: at } = c
    while at is Idx(text) {
        let ch = text.char_at(at)
        if ch < '0' || ch > '9' {
            break
        }
        digits.append(ch)
        at += 1
    }
    return parse_int(digits) ?: 0
}

fn next_word(c: Mut Cursor(?r)) [] -> Str => c: Mut {
    let word = Mut Str()
    alias { str, pos } = c
    if pos !is Idx(str) {
        return word
    }
    do {
        let ch = str.char_at(pos)
        if ch == ' ' {
            break
        }
        word.append(ch)
    } while ++pos is Idx(str)
    return word
}

fn next_token(c: Mut Cursor(?r)) [] -> Token => c: Mut {
    c.skip_spaces()
    alias { str, pos } = c
    if pos !is Idx(str) {
        return Token.End {}
    }
    let ch = str.char_at(pos)
    if ch >= '0' && ch <= '9' {
        return Token.Number { value: next_number(c) }
    }
    return Token.Word { text: next_word(c) }
}

fn show(t: Token) [] -> Str {
    when t {
        is .Number {
            return "number ${t.value}"
        }
        is .Word {
            return "word ${t.text}"
        }
        is .End {
            return "end"
        }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let c = Mut Cursor { str: "12 apples  and 7 pears", pos: 0 }
    let done = false
    while !done {
        let t = next_token(c)
        println(show(t))
        done = t is Token.End
    }
    alias at = c.pos
    println("stopped at ${at}")
}
//= stdout
//= number 12
//= word apples
//= word and
//= number 7
//= word pears
//= end
//= stopped at 22

// The demo's JSON reader in small: an object of string keys and integer
// values, its cursor's `str` and `pos` named once per fn.
//--- a_json_object_scanner
struct ParsingJson(s) canbe Mut {
    str: Str in s
    pos: Int
}

struct Entry {
    key: Str
    value: Int
}

fn skip_whitespace(parsing: Mut ParsingJson(?s)) [] -> Int => parsing: Mut {
    alias { str, pos } = parsing
    let consumed = 0
    while pos is Idx(str) && str.char_at(pos) == ' ' {
        ++pos
        ++consumed
    }
    return consumed
}

fn next_str(parsing: Mut ParsingJson(?s)) [] -> Str? => parsing: Mut {
    alias { str, pos } = parsing
    if pos !is Idx(str) || str.char_at(pos) != '"' {
        return None
    }
    ++pos
    let out = Mut Str()
    while pos is Idx(str) {
        let ch = str.char_at(pos)
        ++pos
        if ch == '"' {
            return out
        }
        out.append(ch)
    }
    return None
}

fn next_int(parsing: Mut ParsingJson(?s)) [] -> Int => parsing: Mut {
    alias { str, pos } = parsing
    let digits = Mut Str()
    while pos is Idx(str) && str.char_at(pos) >= '0' && str.char_at(pos) <= '9' {
        digits.append(str.char_at(pos))
        ++pos
    }
    return parse_int(digits) ?: 0
}

fn next_object(parsing: Mut ParsingJson(?s)) [] -> List<Entry>? => parsing: Mut {
    alias { str, pos } = parsing
    if pos !is Idx(str) || str.char_at(pos) != '{' {
        return None
    }
    ++pos
    let entries = Mut List<Entry>()
    parsing.skip_whitespace()
    while pos is Idx(str) {
        if str.char_at(pos) == '}' {
            break
        }
        let key = next_str(parsing) ?: return None
        parsing.skip_whitespace()
        if pos !is Idx(str) || str.char_at(pos) != ':' {
            return None
        }
        ++pos
        parsing.skip_whitespace()
        entries.add(Entry { key, value: next_int(parsing) })
        parsing.skip_whitespace()
        if pos is Idx(str) && str.char_at(pos) == ',' {
            ++pos
            parsing.skip_whitespace()
        }
    }
    ++pos
    return entries
}

fn main() [use] -> None {
    use StdConsole()
    let parsing = Mut ParsingJson { str: "{ \"a\": 1, \"bc\" : 23 }", pos: 0 }
    let entries = next_object(parsing) ?: unreachable!()
    for e in entries {
        println("${e.key} = ${e.value}")
    }
    println("at ${parsing.pos}")
}
//= stdout
//= a = 1
//= bc = 23
//= at 21

// An alias in a nested block ends with it; a field path off a place and a
// bound handle may be named too.
//--- nested_blocks_and_handles
struct Inner canbe Mut {
    pos: Int
}

struct Outer canbe Mut {
    pos: Int
    inner: Mut Inner
}

struct Entity canbe Mut {
    hp: Int
}

fn main() [use] -> None {
    use StdConsole()
    let o = Mut Outer { pos: 1, inner: Mut Inner { pos: 10 } }
    if o.pos > 0 {
        alias { pos } = o
        pos += 5
    }
    alias { pos: deep } = o.inner
    deep = o.pos * 2
    println("${o.pos} ${o.inner.pos}")
    let squad = Mut List<Mut Entity>(Mut Entity { hp: 50 }, Mut Entity { hp: 20 })
    let h = get(squad, 0) ?: unreachable!()
    alias { hp } = h
    hp -= 10
    println("${(get(squad, 0) ?: unreachable!()).hp}")
}
//= stdout
//= 6 12
//= 40

// A lambda reads an alias's place as any capture does.
//--- a_lambda_reads_an_alias
struct Offset {
    by: Int
}

fn main() [use] -> None {
    use StdConsole()
    let o = Offset { by: 3 }
    alias { by } = o
    let xs = List(1, 2, 3)
    let ys = xs.map((x: Int) -> Int { return x + by })
    println("${ys}")
}
//= stdout
//= [4, 5, 6]

// An alias in an `iter fn`'s body names its parameter's field, which the
// walk's state holds.
//--- an_iter_fn_body
struct Upto {
    start: Int
    end: Int
}

iter fn iter(r: Upto) -> Emitted Int | Finished {
    state UptoIter {
        at: Int = r.start
    }
    alias { end } = r
    if at >= end {
        return finished()
    }
    let v = copy(at)
    at = at + 1
    return emitted(v)
}

fn main() [use] -> None {
    use StdConsole()
    let u = Upto { start: 2, end: 5 }
    for x in u {
        println("${x}")
    }
}
//= stdout
//= 2
//= 3
//= 4
