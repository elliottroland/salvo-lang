// [option] [kt-option-box] Nested optionals at run time: `Int??` holds `None`, `Some None` and
// `Some (Some 3)` apart, through lifts, `is` tests per level, `?:`, `flat`, generic code over a
// `T?` at an optional `T`, generic structs and named unions whose arms hold `T?`, and fn values.
// Kotlin spells a nested level with `SomeBox`; Rust lifts its refusal in N13c, so these run on
// Kotlin alone until then.

//--- the_levels_of_a_nested_optional
fn depth(x: Int??) [] -> Str => x {
    if x is Some None {
        return "Some None"
    }
    if x is None {
        return "None"
    }
    if x is Int x_int {
        return "Some (Some ${x_int})"
    }
    return "unreachable"
}

fn wrap<T>(x: T) [] -> T? => !x {
    return x
}

fn id<T>(x: T?) [] -> T? => !x {
    return x
}

fn absent<T>(x: T?) [] -> Bool => x {
    return x is None
}

fn unwrap_or<T>(x: T?, d: T) [] -> T => !x, !d {
    return x ?: d
}

fn back(x: Int??) [] -> Int?? => !x {
    if x is None {
        return None
    }
    let inner: Int? = x
    let again: Int?? = inner
    return again
}

fn picked(a: Int??) [] -> Str => a {
    let q = a ?: 7
    return "${q ?: -1}"
}

fn three(x: Int???) [] -> Str => x {
    if x is Some Some None {
        return "SSN"
    }
    if x is Some None {
        return "SN"
    }
    if x is None {
        return "N"
    }
    return "SSS"
}

fn main() [use] -> None {
    use StdConsole()
    let a: Int?? = None
    let b: Int?? = Some None
    let c: Int?? = Some(Some 3)
    let d: Int?? = 4
    let e: Int? = None
    let f: Int?? = e
    println("${depth(a)} | ${depth(b)} | ${depth(c)} | ${depth(d)} | ${depth(f)}")
    println("${depth(wrap(e))} | ${depth(wrap(Some 5))} | ${depth(id(b))} | ${depth(id(c))}")
    println("${absent(a)} ${absent(b)} ${absent(wrap(e))} ${absent(e)}")
    let u: Int? = unwrap_or(b, 9)
    let v: Int? = unwrap_or(a, 9)
    println("${u ?: -1} ${v ?: -1}")
    println("${depth(back(a))} | ${depth(back(b))} | ${depth(back(c))}")
    println("${picked(a)} ${picked(b)} ${picked(c)}")
    let xs = List<Int?>(None, 2)
    println("${depth(copy(xs.get(0)))} | ${depth(copy(xs.get(1)))} | ${depth(copy(xs.get(5)))}")
    println("${flat(b) ?: -1} ${flat(c) ?: -1} ${flat(a) ?: -1}")
    let t0: Int??? = None
    let t1: Int??? = Some None
    let t2: Int??? = Some(Some None)
    let t3: Int??? = 8
    println("${three(t0)} ${three(t1)} ${three(t2)} ${three(t3)}")
}
//= stdout
//= None | Some None | Some (Some 3) | Some (Some 4) | Some None
//= Some None | Some (Some 5) | Some None | Some (Some 3)
//= true false false true
//= -1 9
//= None | Some None | Some (Some 3)
//= 7 -1 3
//= Some None | Some (Some 2) | None
//= -1 3 -1
//= N SN SSN SSS

//--- generic_code_holds_its_type_variable_under_an_optional
struct Slot<T> {
    v: T?
}

type Verdict<T> = Good T

type Boxed<T> = Held T? | Bare

fn absent<T>(x: T) [] -> Bool => x {
    let y: T? = x
    return y is None
}

fn through<U>(u: U) [] -> Bool => u {
    return absent(u)
}

fn empty<T>(s: Slot<T>) [] -> Bool => s {
    return s.v is None
}

fn apply(f: (x: Int?) -> Bool, v: Int?) [] -> Bool => f, v {
    return f(v)
}

fn held(b: Boxed<Int?>) [] -> Str => b {
    return when b {
        is Held b_held {
            let inner: Int?? = b_held
            if inner is None {
                "held none"
            } else {
                "held some"
            }
        }
        is Bare { "bare" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let n: Int? = None
    let three: Int? = 3
    println("${absent(n)} ${absent(three)} ${through(n)} ${absent(Good n)}")
    let s = Slot<Int?> { v: n }
    let t = Slot<Int?> { v: None }
    println("${s.v is None} ${t.v is None} ${empty(s)} ${empty(t)}")
    println("${apply(absent, n)}")
    let w = Some n
    let z = Some None
    println("${w is None} ${z is None}")
    println("${held(Held n)} ${held(Held three)} ${held(Bare)}")
}
//= stdout
//= false false false false
//= false true false true
//= false
//= false false
//= held some held some bare

//--- a_place_narrowed_into_the_payload_tests_the_inner_none
// After the outer `None` is out, `x` is the arm `Some`: `x is Some None` is the inner `None`, and `x`
// lifted back is `Some None`.
fn f(x: Int??) [] -> Str => !x {
    if x is None {
        return "outer"
    }
    if x is Some None {
        let y: Int?? = x
        if y is Some None {
            return "inner, lifted back as Some None"
        }
        return "wrong"
    }
    return "value"
}

fn main() [use] -> None {
    use StdConsole()
    let a: Int?? = None
    let b: Int?? = Some None
    let c: Int?? = 1
    println(f(a))
    println(f(b))
    println(f(c))
}
//= stdout
//= outer
//= inner, lifted back as Some None
//= value

//--- a_narrowed_optional_tests_its_own_arms
// [option-arms] On a name narrowed to `Some`, `is Some` is the arm (always true); the payload's arms
// are the chain `is Some None` / `is Some Some`, a binder, `flat`, or two `?:`.
fn level(x: Int??) [] -> Str => x {
    if x is Some {
        if x is Some {
            if x is Some None {
                return "Some None"
            }
            if x is Some Some n {
                return "Some (Some ${n})"
            }
        }
        return "unreachable"
    }
    return "None"
}

fn chain(x: Int??) [] -> Str => x {
    if x !is Some {
        return "None"
    }
    if x is Some Some {
        return "value"
    }
    return "inner none"
}

fn reach(x: Int??) [] -> Int => x {
    if x is Some {
        let Some inner = x
        return (inner ?: 10) + (x.flat() ?: 100)
    }
    return 1000
}

fn picks(x: Int??) [] -> Int => x {
    return (x ?: None) ?: 7
}

fn three(x: Int???) [] -> Str => x {
    if x is Some {
        if x is Some None {
            return "SN"
        }
        if x is Some Some None {
            return "SSN"
        }
        if x is Some Some Some n {
            return "SSS ${n}"
        }
        return "unreachable"
    }
    return "N"
}

fn main() [use] -> None {
    use StdConsole()
    let a: Int?? = None
    let b: Int?? = Some None
    let c: Int?? = Some(Some 3)
    println("${level(a)} | ${level(b)} | ${level(c)}")
    println("${chain(a)} | ${chain(b)} | ${chain(c)}")
    println("${reach(a)} ${reach(b)} ${reach(c)}")
    println("${picks(a)} ${picks(b)} ${picks(c)}")
    let n: Int??? = None
    let sn: Int??? = Some None
    let ssn: Int??? = Some(Some None)
    let sss: Int??? = Some(Some(Some 4))
    println("${three(n)} ${three(sn)} ${three(ssn)} ${three(sss)}")
}
//= stdout
//= None | Some None | Some (Some 3)
//= None | inner none | value
//= 1000 110 6
//= 7 7 3
//= N SN SSN SSS 4

//--- a_tag_holding_an_optional_lifts_one_level
// `Held (Int?)` read as an `Int??` is `Some` of the held optional: one lift, so an inner `None` stays the
// inner one.
type Boxed<T> = Held T? | Bare

fn level(b: Boxed<Int?>) [] -> Str => b {
    return when b {
        is Held b_held {
            let x: Int?? = b_held
            if x is Some None {
                "inner none"
            } else {
                if x is None { "outer none" } else { "some" }
            }
        }
        is Bare { "bare" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let n: Int? = None
    let three: Int? = 3
    println("${level(Held n)} ${level(Held three)} ${level(Bare)}")
}
//= stdout
//= inner none some bare

//--- an_expected_type_gives_some_none_its_level
// [option-level] `Some None` takes its level from the type it is written for: for an `Int???` it is
// `Some` of the `Int??`'s `None`, as Rust's `Some(None)`; one level up it is `Some (Some None)`.
fn three(x: Int???) [] -> Str => x {
    if x is Some Some None {
        return "SSN"
    }
    if x is Some None {
        return "SN"
    }
    if x is None {
        return "N"
    }
    return "SSS"
}

fn main() [use] -> None {
    use StdConsole()
    let t: Int??? = Some None
    let u: Int??? = Some(Some None)
    let n: Int??? = None
    let v: Int??? = Some(Some 3)
    let w: Int?? = Some None
    println("${three(t)} ${three(u)} ${three(n)} ${three(v)}")
    println("${t is Some None} ${w is Some None} ${w is None}")
}
//= stdout
//= SN SSN N SSS
//= true true false

//--- a_narrowed_optional_when_names_its_own_arms
// [when-own-arm] [when-chain] A `when` over a name narrowed to `Some` names the arms of its own union: `is Some` is
// the arm (its binder the payload), the payload's arms are the chain or a type it holds.
fn whole(o: Int??) [] -> Str => o {
    if o is None {
        return "None"
    }
    return when o {
        is Some s { "Some ${s ?: -1}" }
    }
}

fn chains(o: Int??) [] -> Str => o {
    if o is None {
        return "None"
    }
    return when o {
        is Some Some n { "Some (Some ${n})" }
        is Some None { "Some None" }
    }
}

fn a_type_head(o: Int??) [] -> Str => o {
    if o is None {
        return "None"
    }
    return when o {
        is Int n { "Int ${n}" }
        is Some None { "Some None" }
    }
}

fn deeper(o: Int???) [] -> Str => o {
    if o is None {
        return "None"
    }
    return when o {
        is Some Some Some n { "SSS ${n}" }
        is Some Some None { "SSN" }
        is Some None { "SN" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a: Int?? = None
    let b: Int?? = Some None
    let c: Int?? = Some(Some 3)
    println("${whole(a)} | ${whole(b)} | ${whole(c)}")
    println("${chains(a)} | ${chains(b)} | ${chains(c)}")
    println("${a_type_head(a)} | ${a_type_head(b)} | ${a_type_head(c)}")
    let n: Int??? = None
    let sn: Int??? = Some None
    let ssn: Int??? = Some(Some None)
    let sss: Int??? = Some(Some(Some 4))
    println("${deeper(n)} ${deeper(sn)} ${deeper(ssn)} ${deeper(sss)}")
}
//= stdout
//= None | Some -1 | Some 3
//= None | Some None | Some (Some 3)
//= None | Some None | Int 3
//= None SN SSN SSS 4

//--- a_when_over_a_nested_optional_reaches_its_levels
// [when-chain] A `when` over a nested optional names the chain of `Some`s to the depth it is written.
fn two(x: Int??) [] -> Str => x {
    return when x {
        is Some Some n { "Some (Some ${n})" }
        is Some None { "Some None" }
        is None { "None" }
    }
}

fn by_type(x: Int??) [] -> Str => x {
    return when x {
        is Int n { "Int ${n}" }
        is Some None { "Some None" }
        is None { "None" }
    }
}

fn the_arm_whole(x: Int??) [] -> Str => x {
    return when x {
        is Some Some n { "deep ${n}" }
        is Some { "Some" }
        is None { "None" }
    }
}

fn three(x: Int???) [] -> Str => x {
    return when x {
        is Some Some Some n { "SSS ${n}" }
        is Some Some None { "SSN" }
        is Some None { "SN" }
        is None { "N" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a: Int?? = None
    let b: Int?? = Some None
    let c: Int?? = Some(Some 3)
    println("${two(a)} | ${two(b)} | ${two(c)}")
    println("${by_type(a)} | ${by_type(b)} | ${by_type(c)}")
    println("${the_arm_whole(a)} | ${the_arm_whole(b)} | ${the_arm_whole(c)}")
    let n: Int??? = None
    let sn: Int??? = Some None
    let ssn: Int??? = Some(Some None)
    let sss: Int??? = Some(Some(Some 4))
    println("${three(n)} ${three(sn)} ${three(ssn)} ${three(sss)}")
}
//= stdout
//= None | Some None | Some (Some 3)
//= None | Some None | Int 3
//= None | Some | deep 3
//= N SN SSN SSS 4
