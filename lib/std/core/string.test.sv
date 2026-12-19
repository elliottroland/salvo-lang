// [test-file] The tests of module `std.core.string` — its annex. Today these
// cover the span surface ([col-span], the refinement-types sequence, step
// 3): the claimed pair, its filled test, and the total `substr`; the
// slices `substr` answers ([str-slice]); and the rest of the surface.

test "a span within the string passes the SpanOf test" {
    let s = "salvo"
    let sp = Span { start: 1, end: 4 }
    expect(sp is SpanOf(s), "1..4 lies within a five-character string")
}

test "a span past the end fails the SpanOf test" {
    let s = "salvo"
    let sp = Span { start: 2, end: 9 }
    expect(!(sp is SpanOf(s)), "9 is past the end")
}

test "a backwards span fails the SpanOf test" {
    let s = "salvo"
    let sp = Span { start: 3, end: 1 }
    expect(!(sp is SpanOf(s)), "start must not pass end")
}

test "a proven span slices with no optional" {
    // [col-span] The total `substr`: the optionality was paid at the test,
    // not at the use.
    let s = "salvo"
    let sp = Span { start: 1, end: 4 }
    assert!(sp is SpanOf(s))
    expect_eq(substr(s, sp), "alv")
}

test "an unproven range still answers the optional" {
    let s = "salvo"
    expect(substr(s, 2, 9) is None, "the range is not in the string")
}

// ===== [str-slice] =====

test "a slice reads as the string it is a run of" {
    let s = "héllo wörld"
    let w = substr(s, 6, 11) ?: unreachable!()
    expect_eq(w, "wörld")
    expect_eq(size(w), 5)
    expect(byte_size(w) == 6L, "ö is two bytes")
    expect_eq("<${w}>", "<wörld>")
    expect(contains(s, w), "a slice is found in its string")
}

test "a slice across multi-byte characters takes whole characters" {
    let s = "日本語のテキスト"
    expect_eq(substr(s, 1, 3) ?: unreachable!(), "本語")
    expect_eq(substr(s, 8, 8) ?: unreachable!(), "")
    expect(substr(s, 7, 9) is None, "past the end")
}

test "a copied slice is a string of its own" {
    let s = "salvo"
    let own: Str = copy(substr(s, 0, 3) ?: unreachable!())
    let seen: Mut Set<Str> = Mut Set()
    seen.add(own)
    seen.add("sal")
    expect_eq(size(seen), 1)
}

// ===== [str-char] =====

test "the total char_at reads every proven index" {
    let s = "héllo"
    let out = Mut Str()
    let i = -1
    while ++i is Idx(s) {
        append_char(out, char_at(s, i))
    }
    expect_eq(out, s)
    expect_eq(i, 5)
}

test "appending a character" {
    let word = Mut Str("ca")
    append_char(word, 't')
    append_char(word, 'é')
    expect_eq(word, "caté")
    expect_eq(size(word), 4)
}

// ===== [str-search] [str-salvo] [str-mut-results] =====

// An index or -1, for comparing.
fn at(i: Int?) [] -> Int {
    if i is Int i_int {
        return i_int
    }
    return -1
}

test "index_of from an offset, and last_index_of" {
    let s = "a/b/c"
    expect_eq(at(index_of_from(s, "/", 2)), 3)
    expect_eq(at(index_of_from(s, "/", 4)), -1)
    expect_eq(at(last_index_of(s, "/")), 3)
    expect_eq(at(last_index_of(s, "x")), -1)
}

test "split answers a list of your own" {
    let parts = split("a/b/c", "/")
    let _name = remove_back(parts, 1)
    expect_eq(join(parts, "/"), "a/b")
}

test "replace, the one-sided trims, repeat and is_empty" {
    expect_eq(replace("a-b-c", "-", "+"), "a+b+c")
    expect_eq(trim_start("  x "), "x ")
    expect_eq(trim_end("  x "), "  x")
    expect_eq(repeat("ab", 3), "ababab")
    expect(is_empty(""), "empty")
    expect(!is_empty(" "), "a space is a character")
}

test "lines drops a carriage return and the empty last line" {
    let ls = lines("one\r\ntwo\nthree\n")
    expect_eq(join(ls, "|"), "one|two|three")
}

test "split_once and split_last" {
    let p = split_last("/var/data/board.db", "/")
    if p is None {
        throw(Failure { message: "no slash found" })
    }
    let Some p_some = p
    let (dir, name) = p_some
    expect_eq(dir, "/var/data")
    expect_eq(name, "board.db")
    expect(split_once("abc", "/") is None, "no separator")
}
