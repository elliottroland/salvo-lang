// [str-slice] `substr` answers a slice of its string, no copy: compared,
// hashed, printed and interpolated like any `Str`, kept in a list or an optional,
// returned as a projection, and copied with `copy`. Indexes count
// characters, so a slice across multi-byte characters takes whole ones on
// both backends.

//--- a_slice_reads_like_any_string
fn first_word(s: Str) [] -> proj(s) Str => s {
    let at = index_of(s, " ") ?: size(s)
    return substr(s, 0, at) ?: unreachable!()
}

fn label(s: Str) [] -> Str {
    return "<${s}>"
}

fn main() [use] {
    use StdConsole()
    let text = "héllo wörld 日本語"
    let word = first_word(text)
    println("${word} ${size(word)} ${byte_size(word)}")
    println(word == "héllo")
    println(word < "hz")
    println(word > "hello")
    println(label(word))
    let jp = substr(text, 12, 15)
    println(jp ?: unreachable!())
    let o = substr(text, 7, 9) ?: unreachable!()
    println("[${o}]")
    println(substr(text, 3, 99) is None)
    println(substr(text, -1, 2) is None)
    println(substr(text, 4, 2) is None)
    println(substr(text, 15, 15) ?: unreachable!())
    let seen: Mut Set<Str> = Mut Set()
    seen.add(copy(word))
    seen.add("héllo")
    seen.add(copy(substr(text, 6, 11) ?: unreachable!()))
    println(size(seen))
    println(contains(seen, copy(word)))
    let own: Str = copy(word)
    println(own)
    let sp = Span { start: 6, end: 11 }
    if sp is SpanOf(text) {
        let total = substr(text, sp)
        println(to_upper(total))
    }
}
//= stdout
//= héllo 5 6
//= true
//= false
//= true
//= <héllo>
//= 日本語
//= [ör]
//= true
//= true
//= true
//=
//= 2
//= true
//= héllo
//= WÖRLD

//--- slices_in_a_list_and_a_union
fn words(s: Str) [] -> Mut List<proj Str> holds proj(s) => s {
    let out = Mut List<proj Str>()
    let start = 0
    let i = 0
    for c in s {
        if c == ' ' {
            add(out, substr(s, start, i) ?: unreachable!())
            start = i + 1
        }
        i = i + 1
    }
    add(out, substr(s, start, i) ?: unreachable!())
    return out
}

fn prefix(s: Str, n: Int) [] -> proj(s) Str? => s {
    if n < 0 {
        return None
    }
    return substr(s, 0, n)
}

fn main() [use] {
    use StdConsole()
    let text = "uno dos tres"
    let ws = words(text)
    println(size(ws))
    for w in ws {
        println("${w}:${size(w)}")
    }
    let owned: List<Str> = List(copy(get(ws, 2) ?: unreachable!()))
    println(owned)
    let p = prefix(text, 3)
    println(p ?: unreachable!())
    println(prefix(text, -4) is None)
    println(prefix(text, 40) is None)
}
//= stdout
//= 3
//= uno:3
//= dos:3
//= tres:4
//= [tres]
//= uno
//= true
//= true
