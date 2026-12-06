// [ir-coerce] [union-arm-entry] A re-wrap's arm map is computed in the core
// and each backend spells it: every arm of the value enters its most
// specific accepting arm of the target, tags and claims included.

//--- tags_swap_places
// Two tags over one host type swap places: each value keeps its tag, at a
// call argument, into a wider optional and at an annotated `let`.
fn read(b: Bool) -> Ok Int | Err Int {
    if b { return ok(1) }
    return err(2)
}

fn show(x: Err Int | Ok Int) [use] -> None {
    use StdConsole
    when x {
        is Err Int { println("err ${x}") }
        is Ok Int { println("ok ${x}") }
    }
}

fn kept(x: Err Int | Ok Int | None) [use] -> None {
    use StdConsole
    when x {
        is Err Int { println("kept err ${x}") }
        is Ok Int { println("kept ok ${x}") }
        is None { println("kept none") }
    }
}

fn main() [use] -> None {
    use StdConsole
    let r = read(true)
    let e = read(false)
    show(r)
    show(e)
    kept(r ::)
    kept(e ::)
    let w: Err Int | Ok Int = e
    show(w)
}
//= stdout
//= ok 1
//= err 2
//= kept ok 1
//= kept err 2
//= err 2

//--- a_tag_enters_its_own_arm
// `Ok Int | Str` into `Err Int | Ok Int | Str`: the `Ok Int` arm finds the
// target's `Ok Int` arm though the target has another `Int` arm.
fn y_of(b: Bool) -> Ok Int | Str {
    if b { return ok(1) }
    return "s"
}

fn which(x: Err Int | Ok Int | Str) -> Str {
    return when x {
        is Err Int { "err" }
        is Ok Int { "ok" }
        is Str { "str" }
    }
}

fn main() [use] -> None {
    use StdConsole
    let a: Err Int | Ok Int | Str = y_of(true)
    let b: Err Int | Ok Int | Str = y_of(false)
    println("${which(a)} ${which(b)}")
}
//= stdout
//= ok str

//--- a_claim_arm_keeps_its_claim
// A `NonEmpty Str` enters the arm whose tag it is given, beside a `Str` arm, and keeps its
// claim through a wider union: the tag says which arm, not what was proved.
type Text = Proved NonEmpty Str | Unproved Str

fn main() [use] -> None {
    use StdConsole
    let word = "x"
    if word is NonEmpty {
        let s: Text | Int = Proved word
        let t: Int | Text = s
        when t {
            is Int { println("int") }
            is Proved { println("proved") }
            is Unproved { println("unproved") }
        }
    }
}
//= stdout
//= proved

//--- literal_arms_enter_their_base
// A literal arm enters the arm of its base, at its runtime position.
fn lit(b: Bool) -> "a" | Int {
    if b { return "a" }
    return 4
}

fn main() [use] -> None {
    use StdConsole
    for b in List(true, false) {
        let l: Bool | Int | Str = lit(b)
        when l {
            is Bool { println("bool") }
            is Int { println("int ${l}") }
            is Str { println("str ${l}") }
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
// `Str`, from a kept parameter, a lent local and a borrowed `for` element
// (a `BorrowAs`, paired by the core): each value keeps its tag.
fn read(b: Bool) -> Ok Str | Err Str {
    if b { return ok("yes") }
    return err("no")
}

fn show(x: Err Str | Ok Str) -> Str {
    return when x {
        is Err Str { "err ${x}" }
        is Ok Str { "ok ${x}" }
    }
}

fn pass(x: Ok Str | Err Str) -> Str {
    return show(x)
}

fn main() [use] -> None {
    use StdConsole
    let r = read(true)
    let e = read(false)
    println(show(r))
    println(show(e))
    println(pass(r))
    println(pass(e))
    let xs = List(read(true), read(false))
    for v in xs {
        println(show(v))
    }
}
//= stdout
//= ok yes
//= err no
//= ok yes
//= err no
//= ok yes
//= err no
