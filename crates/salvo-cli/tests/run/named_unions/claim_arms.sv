// [union-decl] Arms told apart only by a claim are written with tags, so which arm a value is in
// is the tag it was given, never what was proved about it: two equal strings given one tag are in
// one arm and compare equal, one proved non-empty and one not; given different tags they are not.
// The comparison is written out first, then derived with `by auto` [union-derive].

//--- the_tag_not_the_proof_decides_the_arm
type Text = Proved NonEmpty Str | Unproved Str

fn same(a: Text, b: Text) -> Bool {
    return when a {
        is Proved x {
            when b {
                is Proved y { x == y }
                is Unproved { false }
            }
        }
        is Unproved x {
            when b {
                is Proved { false }
                is Unproved y { x == y }
            }
        }
    }
}

fn label(t: Text) -> Str {
    return when t {
        is Proved { "proved" }
        is Unproved { "unproved" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let word = "abc"
    let plain = copy(word)
    if word is NonEmpty {
        // A proved value given the `Unproved` tag is in that arm, as an unproved one is.
        let a: Text = Unproved word
        let b: Text = Unproved plain
        println("${same(a, b)} ${label(a)} ${label(b)}")
        let c: Text = Proved word
        println("${same(a, c)} ${label(c)}")
        let d: Text = Proved word
        println("${same(c, d)}")
    }
}
//= stdout
//= true unproved unproved
//= false proved
//= true

//--- the_derived_eq_compares_the_tag_then_the_payload
type Text = Proved NonEmpty Str | Unproved Str : Eq<self> by auto/, Hashed<self> by auto/

fn main() [use] -> None {
    use StdConsole()
    let word = "abc"
    let plain = copy(word)
    if word is NonEmpty {
        let a: Text = Unproved word
        let b: Text = Unproved plain
        let c: Text = Proved word
        let d: Text = Proved word
        println("${a == b} ${a == c} ${c == d}")
        println("${hash(a) == hash(b)} ${hash(a) == hash(c)}")
    }
}
//= stdout
//= true false true
//= true false
