// `scope` blocks [expr-scope]
//
// Compile-and-run data ([test-run-data]): `.name` inside `scope x { … }` is
// `x.name`, so a write through `.pos` is a write of the field, a read sees
// its current value, and both backends print the same.

// A cursor over a string, as a JSON reader's: every loop reads and steps the
// cursor's own `pos`, so nothing is checked back in at the end.
//--- a_cursor_parsing_loop
struct Cursor(r) canbe Mut {
    str: proj(r) Str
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
    scope c {
        while .pos is Idx(.str) && .str.char_at(.pos) == ' ' {
            ++.pos
        }
    }
}

fn next_number(c: Mut Cursor(?r)) [] -> Int => c: Mut {
    let digits = Mut Str()
    scope c {
        while .pos is Idx(.str) {
            let ch = .str.char_at(.pos)
            if ch < '0' || ch > '9' {
                break
            }
            digits.append(ch)
            c.pos += 1
        }
    }
    return parse_int(digits) ?: 0
}

fn next_word(c: Mut Cursor(?r)) [] -> Str => c: Mut {
    let word = Mut Str()
    scope c ...
    if .pos !is Idx(.str) {
        return word
    }
    do {
        let ch = .str.char_at(.pos)
        if ch == ' ' {
            break
        }
        word.append(ch)
    } while ++.pos is Idx(.str)
    return word
}

fn next_token(c: Mut Cursor(?r)) [] -> Token => c: Mut {
    c.skip_spaces()
    scope Token {
        if c.pos !is Idx(c.str) {
            return .End {}
        }
        let ch = c.str.char_at(c.pos)
        if ch >= '0' && ch <= '9' {
            return .Number { value: next_number(c) }
        }
        return .Word { text: next_word(c) }
    }
}

fn show(t: Token) [] -> Str {
    scope Token {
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
    println("stopped at ${c.pos}")
}
//= stdout
//= number 12
//= word apples
//= word and
//= number 7
//= word pears
//= end
//= stopped at 22

// Nested scopes: the inner one hides the outer, and its subject may be a
// member of the outer's.
//--- nested_scopes_innermost_wins
struct Inner canbe Mut {
    pos: Int
}

struct Outer canbe Mut {
    pos: Int
    inner: Mut Inner
}

fn main() [use] -> None {
    use StdConsole()
    let scope = 5
    let o = Mut Outer { pos: 1, inner: Mut Inner { pos: 10 } }
    scope o {
        o.pos += scope
        scope .inner {
            o.inner.pos = .pos * 2
        }
        println("${.pos} ${.inner.pos}")
    }
}
//= stdout
//= 6 20

// A bound handle is a place, so it may be scoped: `.hp` writes the element.
//--- a_scoped_handle
struct Entity canbe Mut {
    hp: Int
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List<Mut Entity>(Mut Entity { hp: 50 }, Mut Entity { hp: 20 })
    let h = get(squad, 0) ?: unreachable!()
    scope h {
        h.hp -= 10
    }
    println("${(get(squad, 0) ?: unreachable!()).hp}")
}
//= stdout
//= 40

// A lambda inside a scope reads the subject's member as any capture does,
// and a wrapped chain inside it continues its own line.
//--- a_lambda_in_a_scope
struct Offset {
    by: Int
}

fn main() [use] -> None {
    use StdConsole()
    let o = Offset { by: 3 }
    let xs = List(1, 2, 3)
    scope o {
        let ys = xs.map((x: Int) -> Int {
            let y = x
                .copy()
            return y + .by
        })
        println("${ys}")
    }
}
//= stdout
//= [4, 5, 6]
