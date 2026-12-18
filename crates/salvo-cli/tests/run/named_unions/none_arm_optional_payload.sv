// [option-arms] [option] A declaration with a `None` arm whose other arm holds an optional keeps
// the arm holding `None` (`Good2 None`) apart from the declaration's own `None`.

//--- the_arm_holding_none_is_not_the_unions_none
type Weird = Good2 (Int?) | None

fn show(w: Weird) -> Str {
    if w is None {
        return "none"
    }
    return "good"
}

fn main() [use] -> None {
    use StdConsole()
    let a: Weird = Good2 None
    let b: Weird = Good2 3
    let c: Weird = None
    println(show(a))
    println(show(b))
    println(show(c))
}
//= stdout
//= good
//= good
//= none

//--- a_when_over_the_union_reads_each_value
type Weird = Good2 (Int?) | None

fn show(w: Weird) -> Str {
    return when w {
        is None { "none" }
        is Good2 { "good" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a: Weird = Good2 None
    let b: Weird = Good2 3
    let c: Weird = None
    println(show(a))
    println(show(b))
    println(show(c))
}
//= stdout
//= good
//= good
//= none

//--- the_payload_of_the_arm_is_read_back
type Weird = Good2 (Int?) | None

fn payload(w: Weird) -> Str {
    if w is Good2 {
        let inner: Int? = w
        if inner is Int inner_int {
            return "good, holding ${inner_int}"
        }
        return "good, holding none"
    }
    return "none"
}

fn main() [use] -> None {
    use StdConsole()
    let a: Weird = Good2 None
    let b: Weird = Good2 3
    let c: Weird = None
    println(payload(a))
    println(payload(b))
    println(payload(c))
}
//= stdout
//= good, holding none
//= good, holding 3
//= none

//--- the_levels_survive_a_field_a_list_a_second_optional_and_a_call
type Weird = Good2 (Int?) | None

struct Holder { w: Weird }

fn show(w: Weird) -> Str {
    if w is None {
        return "none"
    }
    return "good"
}

fn pass(w: Weird) -> Weird => !w {
    return w
}

fn main() [use] -> None {
    use StdConsole()
    let h = Holder { w: Good2 None }
    println(show(h.w))
    let xs: List<Weird> = List<Weird>(Good2 None, None, Good2 4)
    for x in xs {
        println(show(x))
    }
    println(show(pass(Good2 None)))
    let o: Weird? = Good2 None
    if o is None {
        println("outer none")
    } else {
        println("outer some")
    }
}
//= stdout
//= good
//= good
//= none
//= good
//= good
//= outer some

//--- a_payload_that_is_an_optional_of_a_union_keeps_its_levels
// A value lifted into the payload (`G 3`) is not here: lifting `3` into `IntOrStr??` is a rustc
// error on Rust with no `G` in sight (ROADMAP 0cy).
type IntOrStr = Int | Str
type Wide = G (IntOrStr?) | None

fn show(w: Wide) -> Str {
    if w is None {
        return "none"
    }
    return "good"
}

fn main() [use] -> None {
    use StdConsole()
    let a: Wide = G None
    let d: Wide = None
    println(show(a))
    println(show(d))
}
//= stdout
//= good
//= none

//--- a_generic_declaration_keeps_the_levels_of_its_argument
type W<T> = G (T?) | None

fn show(w: W<Int>) -> Str {
    if w is None {
        return "none"
    }
    return "good"
}

fn main() [use] -> None {
    use StdConsole()
    let a: W<Int> = G None
    let b: W<Int> = G 3
    let c: W<Int> = None
    println(show(a))
    println(show(b))
    println(show(c))
}
//= stdout
//= good
//= good
//= none
