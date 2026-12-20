// [fn-overload-rank] [option-arms] A named union and the `Option` of one of its arms are not
// ranked against each other: each is reached by a conversion (into the union, or lifting into the
// optional), and nothing says which, so a call both take is ambiguous. [union-tag-apply] A tag
// application at a call argument takes the parameter's type when every candidate agrees on it.

//--- the_union_and_the_optional_are_not_ranked
struct Num {
    value: Int
}

struct Txt {
    value: Str
}

type Json = Num | Txt

fn eq(a: Json?, b: Json?) [] -> Bool => a, b {
    return true
}

type Pair = Json | Str

fn Pair.eq(a: Pair, b: Pair) [] -> Int => a, b {
    return 0
}

fn arm(j: Json) [] -> Int => j {
    //~ error[fn-overload-ambiguous:call]
    let _r = eq(j, j)
    return 0
}

// An optional argument is not an arm of `Pair`: only `Json?`'s takes it.
fn optional(j: Json?) [] -> Bool => j {
    let r = eq(j, j)
    //~ type[Bool]
    type?(r)
    return r
}

// A `Str` takes its own `eq`, which is more specific than `Pair`'s.
fn text(s: Str) [] -> Bool => s {
    return eq(s, s)
}

//--- the_optional_of_another_type_is_not_ranked
// `Num` is an arm of `Other`, and reaches `Json?` through `Json`: the optional's payload is not
// the arm itself, so the two stay unranked.
struct Num {
    value: Int
}

struct Txt {
    value: Str
}

type Json = Num | Txt

fn eq(a: Json?, b: Json?) [] -> Bool => a, b {
    return true
}

type Other = Num | Str

fn Other.eq(a: Other, b: Other) [] -> Bool => a, b {
    return false
}

fn arm(n: Num) [] -> Bool => n {
    //~ error[fn-overload-ambiguous:call]
    return eq(n, n)
}

//--- a_tag_at_an_argument_takes_the_parameters_type
fn take(r: Result<Int, Str>) [] -> Int => r {
    return 1
}

fn Int.two(r: Result<Int, Str>, n: Int) [] -> Int => r, n {
    return n
}

fn Str.two(r: Result<Int, Str>, s: Str) [] -> Int => r, s {
    return 0
}

fn Int.other(r: Result<Int, Bool>, n: Int) [] -> Int => r, n {
    return n
}

fn Str.other(r: Result<Int, Str>, s: Str) [] -> Int => r, s {
    return 0
}

fn calls() [] -> Int {
    let a = take(Err "x")
    let b = take(Ok 1)
    // Both overloads take a `Result<Int, Str>` first.
    let c = two(Err "y", 1)
    // These disagree on the parameter, so the tag is typed alone [type-union-open-never]
    // and the argument's own type picks the overload.
    let d = other(Err "z", "s")
    let e = other(Err true, 1)
    return a + b + c + d + e
}
