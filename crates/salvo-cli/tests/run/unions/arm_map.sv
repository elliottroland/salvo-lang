// [ir-coerce] [union-arm-entry] A re-wrap's arm map is computed in the core
// and each backend spells it: every arm of the value enters its most
// specific accepting arm of the target, tags and claims included.

//--- tags_swap_places
// Two tags over one host type swap places: each value keeps its tag, at a
// call argument, into a wider optional and at an annotated `let`.
type Fwd = Good Int | Bad Int
type Swapped = Bad Int | Good Int

fn read(b: Bool) -> Fwd {
    if b { return Fwd.Good 1 }
    return Fwd.Bad 2
}

fn show(x: Swapped) [use] -> None {
    use StdConsole
    when x {
        is Bad x_bad { println("err ${x_bad}") }
        is Good x_good { println("ok ${x_good}") }
    }
}

fn kept(x: Swapped?) [use] -> None {
    use StdConsole
    when x {
        is Bad x_bad2 { println("kept err ${x_bad2}") }
        is Good x_good2 { println("kept ok ${x_good2}") }
        is None { println("kept none") }
    }
}

fn main() [use] -> None {
    use StdConsole
    let r = read(true)
    let e = read(false)
    show(r ::)
    show(e ::)
    kept(r ::)
    kept(e ::)
    let w: Swapped = e
    show(w)
}
//= stdout
//= ok 1
//= err 2
//= kept ok 1
//= kept err 2
//= err 2

//--- a_tag_enters_its_own_arm
// `Good Int | Str` into `Bad Int | Good Int | Str`: the `Good Int` arm finds the
// target's `Good Int` arm though the target has another `Int` arm.
type Small = Good Int | Plain Str
type Wide = Bad Int | Good Int | Plain Str

fn y_of(b: Bool) -> Small {
    if b { return Small.Good 1 }
    return Small.Plain "s"
}

fn which(x: Wide) -> Str {
    return when x {
        is Bad { "err" }
        is Good { "ok" }
        is Plain { "str" }
    }
}

fn main() [use] -> None {
    use StdConsole
    let a: Wide = y_of(true)
    let b: Wide = y_of(false)
    println("${which(a)} ${which(b)}")
}
//= stdout
//= ok str

//--- a_claim_arm_keeps_its_claim
// A `NonEmpty Str` enters the arm whose tag it is given, beside a `Str` arm, and keeps its
// claim when the union is passed on: the tag says which arm, not what was proved.
type Text = Proved NonEmpty Str | Unproved Str

fn main() [use] -> None {
    use StdConsole
    let word = "x"
    if word is NonEmpty {
        let s: Text = Proved word
        let t: Text = s
        when t {
            is Proved { println("proved") }
            is Unproved { println("unproved") }
        }
    }
}
//= stdout
//= proved

//--- literal_arms_enter_their_base
// A literal arm enters the arm of its base, at its runtime position.
type Lit = "a" | Int

fn lit(b: Bool) -> Lit {
    if b { return "a" }
    return 4
}

fn main() [use] -> None {
    use StdConsole
    for b in List(true, false) {
        let l: Bool | Int | Str = lit(b)
        when l {
            is Bool { println("bool") }
            is Int l_int { println("int ${l_int}") }
            is Str l_str { println("str ${l_str}") }
        }
    }
}

type AnyBoolIntStr = Bool | Int | Str
//= stdout
//= str a
//= int 4

//--- a_narrowed_claim_at_a_call
// A place narrowed by `is NonEmpty` passed tagged `Proved` to a `Text` parameter enters that
// arm; a plain `Str` the `Unproved` one.
type Text = Proved NonEmpty Str | Unproved Str

fn label(u: Text) -> Str {
    return when u {
        is Proved { "a name" }
        is Unproved { "nothing" }
    }
}

fn main() [use] -> None {
    use StdConsole
    let s = "abc"
    if s is NonEmpty {
        println(label(Proved s))
    }
    println(label(Unproved ""))
}
//= stdout
//= a name
//= nothing

//--- borrowed_tags_swap_places
// [rs-union-convert] [kt-union-convert] The same swap of two tags over a
// `Str`, from an owned parameter and local: each value keeps its tag. (A kept or
// borrowed source is refused: a conversion would copy it.)
type Fwd = Good Str | Bad Str
type Swapped = Bad Str | Good Str

fn read(b: Bool) -> Fwd {
    if b { return Fwd.Good "yes" }
    return Fwd.Bad "no"
}

fn show(x: Swapped) -> Str {
    return when x {
        is Bad x_bad { "err ${x_bad}" }
        is Good x_good { "ok ${x_good}" }
    }
}

fn pass(x: Fwd) -> Str => !x {
    return show(x ::)
}

fn main() [use] -> None {
    use StdConsole
    let r = read(true)
    let e = read(false)
    println(show(r ::))
    println(show(e ::))
    println(pass(read(true)))
    println(pass(read(false)))
}
//= stdout
//= ok yes
//= err no
//= ok yes
//= err no
