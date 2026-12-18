// [when-own-arm] [when-chain] A `when` over a name narrowed to one arm of a named union names the arms of the
// name's own union (the arm's tag is the arm, its payload's arms are the chain), and a chain head in a
// `when` reaches the arm it names, to the depth it is written. Both backends run them.

//--- a_when_over_a_narrowed_arm_names_the_arm
type BadOrInt = Bad | Int
type R = Good BadOrInt | Fail Str

fn the_arm(r: R) [] -> Str => r {
    if r is Fail {
        return "fail"
    }
    return when r {
        is Good g {
            when g {
                is Bad { "bad" }
                is Int i { "int ${i}" }
            }
        }
    }
}

fn chains(r: R) [] -> Str => r {
    if r is Fail {
        return "fail"
    }
    return when r {
        is Good Bad { "bad" }
        is Good Int i { "int ${i}" }
    }
}

fn a_type_head(r: R) [] -> Str => r {
    if r is Fail {
        return "fail"
    }
    return when r {
        is Good Bad { "bad" }
        is Int i { "int ${i}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a: R = Good(Bad)
    let b: R = Good(5)
    let c: R = Fail("x")
    println("${the_arm(a)} ${the_arm(b)} ${the_arm(c)}")
    println("${chains(a)} ${chains(b)} ${chains(c)}")
    println("${a_type_head(a)} ${a_type_head(b)} ${a_type_head(c)}")
}
//= stdout
//= bad int 5 fail
//= bad int 5 fail
//= bad int 5 fail

//--- a_when_chain_reaches_into_a_payload
type BadOrInt = Bad | Int
type R = Good BadOrInt | Fail Str

fn exhaustive(r: R) [] -> Str => r {
    return when r {
        is Good Bad { "bad" }
        is Good Int i { "int ${i}" }
        is Fail f { "fail ${f}" }
    }
}

fn the_whole_arm_after_a_chain(r: R) [] -> Str => r {
    return when r {
        is Good Bad { "bad" }
        is Good _ { "good" }
        is Fail f { "fail ${f}" }
    }
}

fn by_type(r: R) [] -> Str => r {
    return when r {
        is Good Bad { "bad" }
        is Int i { "int ${i}" }
        is Fail f { "fail ${f}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a: R = Good(Bad)
    let b: R = Good(5)
    let c: R = Fail("x")
    println("${exhaustive(a)} | ${exhaustive(b)} | ${exhaustive(c)}")
    println("${the_whole_arm_after_a_chain(a)} | ${the_whole_arm_after_a_chain(b)} | ${the_whole_arm_after_a_chain(c)}")
    println("${by_type(a)} | ${by_type(b)} | ${by_type(c)}")
}
//= stdout
//= bad | int 5 | fail x
//= bad | good | fail x
//= bad | int 5 | fail x

//--- a_when_chain_goes_as_deep_as_it_is_written
type Inner = Bad | Int
type Mid = Wrapped Inner | Other Str
type Top = Outer Mid | Plain Str

fn three_levels(t: Top) [] -> Str => t {
    return when t {
        is Outer Wrapped Bad { "ob" }
        is Outer Wrapped Int i { "oi ${i}" }
        is Outer Other s { "oo ${s}" }
        is Plain p { "p ${p}" }
    }
}

fn narrowed_to_one_arm(t: Top) [] -> Str => t {
    if t is Plain {
        return "p"
    }
    return when t {
        is Outer Wrapped Bad { "ob" }
        is Outer Wrapped Int i { "oi ${i}" }
        is Outer Other s { "oo ${s}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a: Top = Outer(Wrapped(Bad))
    let b: Top = Outer(Wrapped(7))
    let c: Top = Outer(Other("s"))
    let d: Top = Plain("q")
    println("${three_levels(a)} | ${three_levels(b)} | ${three_levels(c)} | ${three_levels(d)}")
    println("${narrowed_to_one_arm(a)} | ${narrowed_to_one_arm(b)} | ${narrowed_to_one_arm(c)} | ${narrowed_to_one_arm(d)}")
}
//= stdout
//= ob | oi 7 | oo s | p q
//= ob | oi 7 | oo s | p

//--- a_when_over_a_narrowed_place_or_binding_names_its_own_arms
// [when-own-arm] [when-bind] The binding form over a narrowed name or a narrowed field reads the arm's payload
// out of the binding once; the binding stays the arm.
type BadOrInt = Bad | Int
type R = Good BadOrInt | Fail Str

struct Holder {
    o: Int??
    r: R
}

fn name(r: R) [] -> Str => r {
    return when r {
        is Good _ { "good" }
        is Fail _ { "fail" }
    }
}

fn a_field(h: Holder) [] -> Str => h {
    if h.o is None {
        return "None"
    }
    return when x = h.o {
        is Some Some n { "SS ${n} ${x.flat() ?: 0}" }
        is Some None { "SN ${x.flat() ?: 0}" }
    }
}

fn a_named_field(h: Holder) [] -> Str => h {
    if h.r is Fail {
        return "fail"
    }
    return when x = h.r {
        is Good Bad { "bad ${name(x)}" }
        is Good Int i { "int ${i} ${name(x)}" }
    }
}

fn a_binding(o: Int??) [] -> Str => o {
    if o is None {
        return "None"
    }
    return when x = o {
        is Some s { "S ${s ?: 0}" }
    }
}

fn a_named_binding(r: R) [] -> Str => r {
    if r is Fail {
        return "fail"
    }
    return when x = r {
        is Good g {
            when g {
                is Bad { "bad" }
                is Int i { "int ${i}" }
            }
        }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let h1 = Holder { o: Some(Some 3), r: Good(4) }
    let h2 = Holder { o: Some None, r: Good(Bad) }
    let h3 = Holder { o: None, r: Fail("z") }
    println("${a_field(h1)} ${a_field(h2)} ${a_field(h3)}")
    println("${a_named_field(h1)} ${a_named_field(h2)} ${a_named_field(h3)}")
    let a: Int?? = Some(Some 3)
    let b: Int?? = Some None
    let c: Int?? = None
    println("${a_binding(a)} ${a_binding(b)} ${a_binding(c)}")
    let r1: R = Good(2)
    let r2: R = Good(Bad)
    println("${a_named_binding(r1)} ${a_named_binding(r2)}")
}
//= stdout
//= SS 3 3 SN 0 None
//= int 4 good bad good fail
//= S 3 S 0 None
//= int 2 bad
