// The re-typing `e :: -Q` and `place ::= -Q` [qual-retype] (user decisions
// 2026-10-30, replacing the `^` lift).
//
// A re-typing only drops qualifiers, and tests nothing: the runtime work is
// `is`'s. Its list is the deduction clause's [deduce-syntax] — `-A -B` drops
// those, `A B` keeps only those, optionally ending in the value's own base
// type — less `+Q`, `None` and `Never`. `Ok` and `Err` are `Result`'s tags,
// no qualifiers [qual-result-tags].

//--- what_a_re_typing_drops
struct Person canbe Mut {
    name: Str
}

qualifier Surname for Person

fn note(text: Str) [] -> None => text {}
fn read(p: Person) [] -> None => p {}
fn touch(p: Mut Person) [] -> None => p: Mut {}

// Two provenance claims of this file: std's `Ok Int | Err Str` is `Result<Int, Str>`,
// whose `Ok` and `Err` are tags, not claims.
provenance qualifier Good<T> for T
provenance qualifier Bad<T> for T
fn good<T canbe linear>(value: T) [] -> +Good T => !value { return value }
fn bad<T canbe linear>(value: T) [] -> +Bad T => !value { return value }

// [qual-retype] The motivating case: after the arm test, dropping the claim
// opens the qualified union inside the arm.
// Each set of claimed arms here is held by a declaration of those arms.
type Nested = Good (Result<Int, Str>) | Bad Str
fn nested() [] -> Good (Result<Int, Str>) | Bad Str { return bad("e") }

fn a_dropped_claim_opens_a_nested_union() [] -> None {
    let o = nested()
    when o {
        is Good {
            o ::= -Good
            when o {
                is Ok { note("value") }
                is Err { note("inner error") }
            }
        }
        is Bad { note("outer error") }
    }
}

// [qual-retype] Inline, for one use: the unqualified overload.
fn an_inline_drop_picks_the_plain_overload(p: Mut Person) [] -> None => p: Mut {
    read(p :: -Mut)
    touch(p)
}

// [qual-retype] As a statement it lasts: the value no longer grants what the
// qualifier did.
fn a_dropped_mut_stays_dropped(p: Mut Person) [] -> None => p: Mut {
    p ::= -Mut
    read(p)
    //~ error[call-resolve:no-overload]
    touch(p)
}

// [qual-retype] `p ::=` is `p = p :: …`, which a drop or keep list on the
// place itself reads as a re-typing: no write, so a parameter may.
fn the_assignment_spelling_is_a_re_typing(p: Mut Person) [] -> None => p: Mut {
    p = p :: Person
    //~ error[call-resolve:no-overload]
    touch(p)
}

// [qual-retype] A kept list may end in the value's own base type.
fn a_kept_list_names_the_base(p: Mut Person) [] -> None => p: Mut {
    let _a = p :: Person
    let _b = p :: Mut
    let _c = p :: Mut Person
}

// [qual-retype] Several arms at once, after the test that leaves them: each
// arm drops the claim.
// `Bad Bool`, not `Bad Str`: `Good Str | Bad Str` would differ only by claims, which needs tags.
type Three = Good Int | Good Str | Bad Bool
fn three() [] -> Good Int | Good Str | Bad Bool { return bad(false) }

fn several_arms_drop_together() [] -> None {
    let o = three()
    if o is Good {
        let _lifted = o :: -Good
    }
}

// [qual-retype] A dropped claim is lost at a join where any path lost it.
fn lost_on_one_path(p: Mut Person, flag: Bool) [] -> None => p: Mut {
    if flag {
        p ::= -Mut
    }
    //~ error[call-resolve:no-overload]
    touch(p)
}

//--- what_a_re_typing_refuses
struct Person canbe Mut {
    name: Str
}

qualifier Surname for Person

// Two provenance claims of this file: std's `Ok Int | Err Str` is `Result<Int, Str>`,
// whose `Ok` and `Err` are tags, not claims.
provenance qualifier Good<T> for T
provenance qualifier Bad<T> for T
fn good<T canbe linear>(value: T) [] -> +Good T => !value { return value }
fn bad<T canbe linear>(value: T) [] -> +Bad T => !value { return value }

// Holds the set `two` answers.
type Two = Good Int | Bad Str
fn two() [] -> Good Int | Bad Str { return bad("e") }
fn made() [] -> Mut Person { return Mut Person { name: "a" } }

fn refused(p: Mut Person, f: once () -> None) [] -> None => p: Mut, !f {
    // [qual-retype] Never adds a qualifier.
    //~ error[qual-retype:not-carried]
    let _a = p :: -Surname
    //~ error[qual-retype:not-carried]
    let _b = p :: Surname
    // A base that is not the value's own is a written type, which the value
    // must convert to…
    //~ error[qual-retype:no-conversion]
    let _c = p :: Int
    // …and as a statement, `q ::= Int` is `q = q :: Int`: the conversion
    // refused, and assigned back.
    let q = Mut Person { name: "b" }
    //~ error[qual-retype:no-conversion]
    q ::= Int
    // [qual-retype] On a union every value arm must carry what is dropped…
    let o = two()
    //~ error[qual-retype:arm-not-carried]
    let _d = o :: -Good
    // …and a base type names one arm, which a union is not: a conversion
    // to it leaves the other arms with no home.
    //~ error[qual-retype:missing-arms]
    let _e = o :: Good Int
    //~ error[qual-retype:missing-arms]
    o ::= Good Int
    // [qual-retype] The single exclusion list, shared with `Qual T <: T`.
    //~ error[qual-retype:cannot-remove]
    let _g = f :: -once
    // [qual-retype] `::=` is an assignment, to a place.
    //~ error[op-assign:not-a-place]
    made() ::= -Mut
}

//--- a_plus_is_a_parse_error
struct Person canbe Mut {
    name: Str
}

fn f(p: Mut Person) [] -> None => p: Mut {
    //~ error[qual-retype:reapply]
    let _a = p :: +Mut
}

//--- none_is_a_parse_error
struct Person canbe Mut {
    name: Str
}

fn f(p: Mut Person) [] -> None => p: Mut {
    //~ error[qual-retype:none-or-never]
    let _a = p :: None
}

//--- keep_and_drop_is_a_parse_error
struct Person canbe Mut {
    name: Str
}

fn f(p: Mut Person) [] -> None => p: Mut {
    //~ error[qual-retype:keep-and-drop]
    let _a = p :: Mut -Mut
}

//--- a_top_level_call_colon_is_a_pair
// [qual-retype] [col-pairs] At the top of a call argument `k: v` is a pair,
// and `p :: -Mut` a re-typing.
struct Person canbe Mut {
    name: Str
}

fn read(p: Person) [] -> None => p {}

//~ error[deduce-default:promised-back-moved]
fn f(p: Mut Person) [] -> None => p: Mut {
    read(p :: -Mut)
    //~ error[name-ident-resolve:not-a-value]
    //~ error[call-resolve:no-overload]
    read(p: Person)
}

//--- a_drop_assignment_lowers_the_claim
// [var-drop-assign] A value with fewer qualifiers is assigned, and the
// variable reads without them until a value gives them back.
fn head2(xs: NonEmpty List<Int>) [] -> Int => xs { return first(xs) }

fn f(flag: Bool) [] -> None {
    let xs = List(1, 2)
    let _a = head2(xs)
    if flag {
        xs = List<Int>()
    }
    //~ error[call-resolve:no-overload]
    let _b = head2(xs)
    xs = List(3)
    let _c = head2(xs)
}
