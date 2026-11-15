// `ref`/`proj` place aliases [let-alias]
//
// Compile-and-run data ([test-run-data]): an alias is its place, so a write
// through it changes the field, a read sees the field's current value, and
// both backends print the same.

// A `ref` alias written by `++`, `+=` and `=`, read in a call and in
// arithmetic; the field holds every write.
//--- a_ref_alias_writes_the_field
struct Counter canbe Mut {
    pos: Int
    name: Str
}
fn twice(n: Int) -> Int {
    return n * 2
}
fn main() [use] -> None {
    use StdConsole()
    let c = Mut Counter { pos: 0, name: "c" }
    let pos = ref c.pos
    pos++
    pos += 10
    println("${twice(pos)} ${pos + 1}")
    pos = pos - 1
    println("${c.pos}")
    c.pos = 100
    println("${pos}")
}
//= stdout
//= 22 12
//= 10
//= 100

// The pattern form: `{ str, ref pos }` reads `str` and aliases `pos`, so
// the cursor needs no check-in at each exit, and `++pos is Idx(str)`
// narrows the field.
//--- a_pattern_alias_moves_a_cursor
struct Cursor canbe Mut {
    str: proj Str
    pos: Int
}
fn next_word(cursor: Mut Cursor) -> Str? {
    let { str, ref pos } = cursor
    if pos !is Idx(str) {
        return None
    }
    let out = Mut Str()
    do {
        let char = str.char_at(pos)
        if char == ' ' {
            pos++
            return out
        }
        out.append(char)
    } while ++pos is Idx(str)
    return out
}
fn main() [use] -> None {
    use StdConsole()
    let cursor = Mut Cursor { str: "ab cd efg", pos: 0 }
    while true {
        let word = next_word(cursor)
        if word is None {
            break
        }
        println("${word} ${cursor.pos}")
    }
}
//= stdout
//= ab 3
//= cd 6
//= efg 9

// An `is` test on an alias narrows the place; an alias of a struct field
// passes it on to a `Mut` parameter, and a `for` head aliases each element's
// field.
//--- narrowing_and_handles_through_aliases
struct Inner canbe Mut {
    n: Int
}
struct Box canbe Mut {
    maybe: Int?
    inner: Mut Inner
}
fn bump(i: Mut Inner) -> None => i: Mut {
    i.n = i.n + 1
}
fn main() [use] -> None {
    use StdConsole()
    let b = Mut Box { maybe: None, inner: Mut Inner { n: 1 } }
    let { ref maybe, ref inner } = b
    maybe = 4
    if maybe is Int {
        println("${maybe + 1}")
    }
    inner.n = 10
    bump(inner)
    let n = ref inner.n
    n *= 3
    println("${b.inner.n}")
    let all: List<Mut Inner> = List(Mut Inner { n: 1 }, Mut Inner { n: 2 })
    for { ref n: k } in all {
        k += 10
    }
    for i in all {
        println("${i.n}")
    }
}
//= stdout
//= 5
//= 33
//= 11
//= 12

// A `proj` alias reads the place's current value, after a write to it.
//--- a_proj_alias_reads_the_current_value
struct Named canbe Mut {
    name: Str
    count: Int
}
fn show(s: Str) [Console] {
    println(s)
}
fn main() [use] -> None {
    use StdConsole()
    let n = Mut Named { name: "a", count: 1 }
    let name = proj n.name
    let { proj count } = n
    n.name = "b"
    n.count = 2
    show(name)
    println("${count + 1}")
}
//= stdout
//= b
//= 3

// A pattern with a plain field and an alias over an owned local: the plain
// field is read out, the alias writes the local's field.
//--- a_mixed_pattern_over_an_owned_local
struct Counter canbe Mut {
    name: Str
    pos: Int
}
fn main() [use] -> None {
    use StdConsole()
    let c = Mut Counter { name: "c", pos: 1 }
    let { name, ref pos } = c
    pos++
    pos *= 5
    println("${name} ${c.pos} ${pos}")
}
//= stdout
//= c 10 10

// A `proj` alias of a non-scalar, bound again, walked and passed on; a
// `proj` alias of a base that is not `Mut`.
//--- a_proj_alias_of_a_list_is_bound_and_walked
struct Bag canbe Mut {
    items: List<Str>
    label: Str
}
fn total(items: List<Str>) -> Int {
    let n = 0
    for s in items {
        n += s.size()
    }
    return n
}
fn main() [use] -> None {
    use StdConsole()
    let b = Mut Bag { items: List("ab", "c"), label: "bag" }
    let items = proj b.items
    let again = items
    for s in items {
        println(s)
    }
    println("${total(again)} ${total(items)}")
    let frozen = Bag { items: List("xyz"), label: "frozen" }
    let { proj label } = frozen
    let name = proj frozen.label
    println("${label} ${name.size()}")
}
//= stdout
//= ab
//= c
//= 3 3
//= frozen 6

