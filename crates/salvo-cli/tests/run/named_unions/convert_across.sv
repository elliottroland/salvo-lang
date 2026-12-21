// [union-convert] A value of one named union rebuilt as another, on both backends: each arm enters
// the arm of its tag (whatever its position or type), a named union held as one arm maps as one arm,
// a payload of another named union is rebuilt in turn, and only the arms a narrowed source holds
// count. Every source is owned: the rebuild consumes it.

//--- arms_enter_the_arm_of_their_tag
type Fst2 = Fst Int | Snd Int
type Snd2 = Snd Int | Fst Int
struct Holder { v: Snd2 }

fn name(s: Snd2) -> Str {
    return when s {
        is Fst s_fst { "fst ${s_fst}" }
        is Snd s_snd { "snd ${s_snd}" }
    }
}

fn returned(a: Fst2) -> Snd2 => !a {
    return a
}

fn stored(a: Fst2) -> Holder => !a {
    return Holder { v: a }
}

fn main() [use] -> None {
    use StdConsole()
    let a: Fst2 = Fst2.Fst 1
    let b: Fst2 = Fst2.Snd 2
    println(name(returned(a)))
    println(name(stored(b).v))
    let c: Fst2 = Fst2.Fst 3
    let d: Snd2 = c
    println(name(d))
    let e: Fst2 = Fst2.Snd 4
    println(name(e ::))
}
//= stdout
//= fst 1
//= snd 2
//= fst 3
//= snd 4

//--- a_named_union_arm_maps_as_one_arm
struct Num { value: Int }
struct Txt { value: Str }
type Json = Num | Txt
type Plain = Str | Json
type Key = Json | Str

fn conv(p: Plain) -> Key => !p {
    return p ::
}

fn json(j: Json) -> Str {
    return when j {
        is Num j_num { "num ${j_num.value}" }
        is Txt j_txt { "txt ${j_txt.value}" }
    }
}

fn show(k: Key) -> Str {
    return when k {
        is Json k_json { json(k_json) }
        is Str k_str { "str ${k_str}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let p: Plain = Num { value: 3 }
    println(show(conv(p)))
    let q: Plain = "s"
    println(show(conv(q)))
    let t: Json = Txt { value: "t" }
    let r: Plain = t
    println(show(conv(r)))
}
//= stdout
//= num 3
//= str s
//= txt t

//--- a_payload_of_another_union_is_rebuilt_too
type PE = InvalidValue Str | Eof Int
type PH = Http Int | InvalidValue Str | Eof Int
type R1 = Ok2 Int | Err2 PE
type R2 = Ok2 Int | Err2 PH

fn conv(r: R1) -> R2 => !r {
    return r
}

fn err(p: PH) -> Str {
    return when p {
        is InvalidValue p_invalidvalue { "invalid ${p_invalidvalue}" }
        is Eof p_eof { "eof ${p_eof}" }
        is Http { "http" }
    }
}

fn name(r: R2) -> Str => !r {
    return when r {
        is Ok2 r_ok2 { "ok ${r_ok2}" }
        is Err2 r_err2 { err(r_err2) }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a: R1 = R1.Ok2 7
    println(name(conv(a)))
    let e: PE = PE.InvalidValue "bad"
    let b: R1 = R1.Err2 e
    println(name(conv(b)))
    let f: PE = PE.Eof 4
    let c: R1 = R1.Err2 f
    println(name(conv(c)))
}
//= stdout
//= ok 7
//= invalid bad
//= eof 4

//--- a_narrowed_source_maps_only_its_arms
type Wide = Bad Str | Ok1 Int | Extra Long
type Small = Ok1 Int | Bad Str

fn name(s: Small) -> Str {
    return when s {
        is Ok1 s_ok1 { "ok ${s_ok1}" }
        is Bad s_bad { "bad ${s_bad}" }
    }
}

fn narrow(w: Wide) -> Str => !w {
    if w is Ok1 | Bad {
        return name(w ::)
    }
    return "extra"
}

fn main() [use] -> None {
    use StdConsole()
    println(narrow(Wide.Ok1 1))
    println(narrow(Wide.Bad "b"))
    println(narrow(Wide.Extra 3L))
}
//= stdout
//= ok 1
//= bad b
//= extra

//--- literal_arms_share_one_runtime_arm
// The literals of one base are one arm at run time, on both sides: the map is moved to those arms.
type Lit1 = "x" | "y" | Fst Int | Snd Int
type Lit2 = Snd Int | "x" | "y" | Fst Int

fn conv(a: Lit1) -> Lit2 => !a {
    return a
}

fn name(b: Lit2) -> Str {
    return when b {
        is Fst b_fst { "fst ${b_fst}" }
        is Snd b_snd { "snd ${b_snd}" }
        is "x" { "x" }
        is "y" { "y" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    println(name(conv(Lit1.Snd 2)))
    println(name(conv("y")))
    println(name(conv(Lit1.Fst 1)))
}
//= stdout
//= snd 2
//= y
//= fst 1

//--- a_tagged_payload_union_is_rebuilt_inside_its_arm
// A structural union whose tagged arm's payload widens: the payload is re-wrapped inside the arm.
type Verdict<T, E> = Good T | Bad E
type AnyIntStrBool = Int | Str | Bool

fn wide(u: Good (Int | Str) | Bad Int) -> Good (Int | Str | Bool) | Bad Int => !u {
    return u
}

fn payload(p: AnyIntStrBool) -> Str {
    return when p {
        is Int p_int { "int ${p_int}" }
        is Str p_str { "str ${p_str}" }
        is Bool { "bool" }
    }
}

fn show(w: Good (Int | Str | Bool) | Bad Int) -> Str {
    if w is Good w_good {
        return payload(w_good)
    }
    return "bad"
}

fn main() [use] -> None {
    use StdConsole()
    let g: Good (Int | Str) | Bad Int = Good "s"
    println(show(wide(g)))
    let h: Good (Int | Str) | Bad Int = Good 3
    println(show(wide(h)))
    let i: Good (Int | Str) | Bad Int = Bad 3
    println(show(wide(i)))
}
//= stdout
//= str s
//= int 3
//= bad

//--- an_arm_enters_the_arm_its_type_takes_before_a_tagged_one
// `Int` lifts into the `N` arm, as `let t: T = 3` would, not into `Wrap Int` by its payload.
type N = Int | Bool
type T = N | Wrap Int | Str
type IS = Int | Str

fn conv(x: IS) -> T => !x {
    return x ::
}

fn name(t: T) -> Str {
    if t is N {
        return "n"
    }
    if t is Str t_str {
        return "str ${t_str}"
    }
    return "wrap"
}

fn main() [use] -> None {
    use StdConsole()
    let a: IS = 3
    let b: IS = "s"
    println(name(conv(a)))
    println(name(conv(b)))
}
//= stdout
//= n
//= str s

//--- a_join_of_owned_values_is_rebuilt
type A1 = Fst Str | Snd Str : ToStr<self> by auto/
type A2 = Snd Str | Fst Str

fn name(s: A2) -> Str {
    return when s {
        is Fst s_fst { "fst ${s_fst}" }
        is Snd s_snd { "snd ${s_snd}" }
    }
}

fn joined(a: A1, b: A1, c: Bool) -> A2 => !a, !b {
    return if c { a } else { b }
}

fn main() [use] -> None {
    use StdConsole()
    let x: A1 = A1.Fst "x"
    let y: A1 = A1.Snd "y"
    println(name(joined(x, y, false)))
    let p: A1 = A1.Fst "p"
    let q: A1 = A1.Snd "q"
    println(name(joined(copy(p), copy(q), true)))
    println("${p}")
}
//= stdout
//= snd y
//= fst p
//= p

//--- a_tagged_arm_drops_a_claim_on_the_way
// A structural re-wrap: `Good NonEmpty Str` into `Good Str` moves the payload as it is.
type Verdict<T, E> = Good T | Bad E

fn drop_claim(u: Good NonEmpty Str | Bad Int) -> Good Str | Bad Int => !u {
    return u
}

fn main() [use] -> None {
    use StdConsole()
    let s = "abc"
    if s is NonEmpty {
        let a: Good NonEmpty Str | Bad Int = Good s
        let b = drop_claim(a)
        if b is Good b_good {
            println("good ${b_good}")
        }
    }
    let e: Good NonEmpty Str | Bad Int = Bad 2
    let f = drop_claim(e)
    if f is Bad f_bad {
        println("bad ${f_bad}")
    }
}
//= stdout
//= good abc
//= bad 2
