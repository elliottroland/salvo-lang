// [literal-other] `Other` is the tag of the open arm of a union of literals: `"A" | "B" | Other Str`
// is `Str` divided into the listed literals and the rest. A written literal must be listed, so a
// typo is caught where it is written; `Other "C"` says an unlisted one is deliberate. A plain `Str`
// enters the union with no ceremony and is classified by its value.

//--- a_written_literal_must_be_listed
type Code = "A" | "B" | Other Str

fn take(c: Code) -> Int {
    return 1
}

fn uses() -> Int {
    //~ error[type-literal:not-listed]
    let _c: Code = "C"
    let _d: Code = Other "C"
    //~ error[type-literal:not-listed]
    return take("Q") + take("A") + take(Other "Q")
}

//--- a_plain_str_is_classified_by_value
type Code = "A" | "B" | Other Str

fn describe(c: Code) -> Int {
    return when c {
        is "A" { 1 }
        is "B" { 2 }
        is Other { 3 }
    }
}

fn code(s: Str) -> Code => !s {
    return s
}

fn uses(s: Str) -> Int {
    let c: Code = s
    //~ type[Code]
    type?(c)
    return describe(c) + describe(code("x")) + describe(s)
}

//--- other_over_a_listed_literal_is_refused
type Code = "A" | "B" | Other Str

fn take(c: Code) -> Int {
    return 1
}

fn uses() -> Int {
    //~ error[literal-other:listed]
    let _c: Code = Other "A"
    //~ error[literal-other:listed]
    return take(Other "B")
}

//--- a_closed_literal_union_still_needs_narrowing
type Closed = "A" | "B"

fn uses(s: Str) -> Int {
    //~ error[type-literal:needs-narrowing]
    let _c: Closed = s
    if s is "A" | "B" {
        let _d: Closed = s
    }
    return 1
}

//--- other_is_only_the_open_arm_beside_literals_of_its_base
// `Other` over a base the union lists no literals of is an ordinary tag: a plain value
// needs the tag.
type Legacy = Held Int | Other Int

fn take(l: Legacy) -> Int {
    return 1
}

fn uses() -> Int {
    //~ error[call-resolve:no-overload]
    return take(3) + take(Other 3)
}

//--- other_over_a_listed_literal_is_refused_with_no_union_expected
// With no union expected, `Other "A"` is refused when a union of literals in scope lists `"A"`,
// through a named arm too; `Other "C"` is a value of the open arm.
type Kms = "KmsDisabled" | "KmsThrottled"
type Code = Kms | "X" | Other Str

fn uses() -> Int {
    //~ error[literal-other:listed]
    let _a = Other "X"
    //~ error[literal-other:listed]
    let _b = Other "KmsThrottled"
    let _c = Other "C"
    return 1
}

//--- a_when_over_an_open_union_needs_its_open_arm
type Code = "A" | "B" | Other Str

fn missing(c: Code) -> Int {
    //~ error[when-exhaustive:missing-arms]
    return when c {
        is "A" { 1 }
        is "B" { 2 }
    }
}

fn open_first(c: Code) -> Int {
    return when c {
        is Other { 3 }
        is "A" { 1 }
        is "B" { 2 }
    }
}

//--- a_narrowed_value_enters_by_value
// A value narrowed to an unlisted literal is no written literal: it enters the open arm, classified
// by value.
type Code = "A" | "B" | Other Str

fn take(c: Code) -> Int {
    return 1
}

fn uses(s: Str) -> Int {
    if s is "C" {
        let _c: Code = s
        return take(s)
    }
    return 0
}

//--- a_borrowed_str_is_no_value_of_the_union
// As into any union, a borrowed `Str` does not enter `Code`: copy it.
type Code = "A" | "B" | Other Str

fn take(c: Code) -> Int {
    return 1
}

fn uses(names: List<Str>) -> Int => names {
    let n = 0
    for s in names {
        //~ error[type-union:no-arm]
        n += take(s)
        n += take(copy(s))
    }
    return n
}

//--- an_exact_match_wins_between_a_base_and_its_open_union
// `f(Str)` and `f(Code)` both take a `Str` and a `Code` (one widening, one classifying); the one that
// takes the argument's own type wins, and no conversion is made for it ([fn-overload-exact]).
type Code = "A" | Other Str

fn Str.f(s: Str) -> Int { return 1 }
fn Code.f(c: Code) -> Str { return "code" }

fn uses(s: Str, c: Code) -> None {
    let _a = f(s)
    //~ type[Int]
    type?(_a)
    let _b = f(c)
    //~ type[Str]
    type?(_b)
}

//--- an_open_union_alone_classifies_a_str
type Code = "A" | Other Str

fn g(c: Code) -> Int { return 2 }

fn uses(s: Str) -> Int {
    return g(s)
}

//--- other_beside_a_union_where_it_is_an_ordinary_tag
// Two unions of literals share their open arm, but beside a union where `Other` is an ordinary
// tag over another payload a bare `Other` needs its union.
type Small = "a" | Other Str
type Wide = "a" | "b" | Other Str
type Legacy = Held Int | Other Int

fn uses() -> Int {
    let _s: Small = Other "z"
    let _w: Wide = Other "z"
    let _l: Legacy = Other 3
    //~ error[union-tag-scope:ambiguous]
    let _x = Other "z"
    return 1
}

//--- a_plain_arm_of_the_base_beside_the_open_arm_is_refused
//~ error[union-decl:overlapping-base]
type Reply = "ok" | Other Str | Str
