// [union-nominal] A named union is one arm of another: a value of it enters
// that arm whole, a `when` names the arm, `is` reaches into it for a tag no
// other arm has, and an optional of it is an `Option` of it, one arm of
// which is the named union.

//--- a_named_union_is_one_arm_at_run_time
struct Timeout { after: Int }
type ParseError = UnexpectedEnd | InvalidValue Str
type Code = ParseError | Timeout

fn parse(p: ParseError) -> Str {
    return when p {
        is UnexpectedEnd { "end" }
        is InvalidValue p_invalidvalue { "invalid ${p_invalidvalue}" }
    }
}

fn whole(c: Code) -> Str {
    return when c {
        is ParseError c_parseerror { parse(c_parseerror) }
        is Timeout c_timeout { "timeout ${c_timeout.after}" }
    }
}

fn reach(c: Code) -> Str {
    if c is UnexpectedEnd {
        return "reached end"
    }
    if c is InvalidValue c_invalidvalue {
        return "reached ${c_invalidvalue}"
    }
    return "other"
}

fn main() [use] -> None {
    use StdConsole()
    let p: ParseError = InvalidValue "x"
    let a: Code = UnexpectedEnd
    let b: Code = p
    let t: Code = Timeout { after: 3 }
    println(whole(a))
    println(whole(b))
    println(whole(t))
    println(reach(a))
    println(reach(b))
    println(reach(t))
}
//= stdout
//= end
//= invalid x
//= timeout 3
//= reached end
//= reached x
//= other

//--- an_optional_of_it_is_an_option_of_it
struct Num { value: Int }
struct Txt { value: Str }
type Json = Num | Txt
type Key = Json | Str

fn json(j: Json) -> Str {
    return when j {
        is Num { "num" }
        is Txt { "txt" }
    }
}

fn flat(x: Json | Str | None) -> Str {
    return when x {
        is Json x_json { json(x_json) }
        is Str { "str" }
        is None { "none" }
    }
}

fn key(k: Key) -> Str {
    return when k {
        is Json { "json" }
        is Str k_str { "str ${k_str}" }
    }
}

fn opt(k: Key?) -> Str {
    let f = flat(k)
    if k is None {
        return f
    }
    let Some k_some = k
    return "${f} ${key(k_some)}"
}

fn main() [use] -> None {
    use StdConsole()
    let j: Json = Txt { value: "t" }
    let k: Key = j
    println(opt(k))
    println(opt("s"))
    println(opt(None))
    let k2: Key? = Num { value: 1 }
    println(opt(k2))
}
//= stdout
//= txt json
//= str str s
//= none
//= num json

//--- two_unions_of_the_same_arms_convert_with_the_rebuild
struct A { n: Int }
struct B { s: Str }
struct C {}
type AB = A | B
type ABC = A | B | C

fn name(v: ABC) -> Str {
    return when v {
        is A v_a { "a ${v_a.n}" }
        is B v_b { "b ${v_b.s}" }
        is C { "c" }
    }
}

fn conv(w: AB) -> Str => !w {
    return name(w ::)
}

fn main() [use] -> None {
    use StdConsole()
    let x: AB = B { s: "q" }
    let y: AB = A { n: 1 }
    println(conv(x))
    println(conv(y))
}
//= stdout
//= b q
//= a 1

//--- two_unions_of_the_same_arms_are_two_arms
struct Num { value: Int }
struct Txt { value: Str }
type Json = Num | Txt
type Plain = Num | Txt
type Key = Json | Str
type Key3 = Plain | Json

fn k3(k: Key3) -> Str {
    return when k {
        is Plain { "plain" }
        is Json { "json" }
    }
}

fn key(k: Key) -> Str {
    return when k {
        is Json { "json" }
        is Str { "str" }
    }
}

fn via(k: Key) -> Str {
    if k is Json k_json {
        return "${k3(k_json)} ${key(k)}"
    }
    return key(k)
}

fn main() [use] -> None {
    use StdConsole()
    let j: Json = Txt { value: "t" }
    let p: Plain = Txt { value: "p" }
    let q: Key3 = p
    println(via(j))
    println(via("s"))
    println(k3(q))
}
//= stdout
//= json json
//= str
//= plain

//--- a_tagged_named_arm_is_one_arm_of_an_optional
type AB = A Int | B Int
type Wrap = AB | Str

fn ab(v: AB) -> Str {
    return when v {
        is A v_a { "a ${v_a}" }
        is B v_b { "b ${v_b}" }
    }
}

fn flat(o: Wrap?) -> Str {
    return when o {
        is AB o_ab { ab(o_ab) }
        is Str o_str { "s ${o_str}" }
        is None { "none" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let b: AB = AB.B 1
    let x: Wrap = b
    let a: AB = AB.A 2
    let y: Wrap = a
    println(flat(x))
    println(flat(y))
    println(flat("q"))
}
//= stdout
//= b 1
//= a 2
//= s q

//--- a_check_reaches_through_a_tag_over_a_named_union
type SB = Str | Bool
type Verdict = Good Int | Bad SB

fn f(v: Verdict) -> Int {
    if v is Bad Str {
        return 1
    }
    if v is Bad {
        return 2
    }
    return 0
}

fn g(v: Verdict) -> Str {
    if v is Bad Bool {
        return "bb"
    }
    if v is Str v_str {
        return "s ${v_str}"
    }
    return "other"
}

fn main() [use] -> None {
    use StdConsole()
    let a: Verdict = Good 1
    let b: Verdict = Bad "x"
    let c: Verdict = Bad true
    println("${f(a)} ${f(b)} ${f(c)}")
    println("${g(a)} ${g(b)} ${g(c)}")
}
//= stdout
//= 0 1 2
//= other s x bb
