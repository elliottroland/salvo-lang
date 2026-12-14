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

fn eq(a: Pair, b: Pair) [] -> Int => a, b {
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

fn eq(a: Other, b: Other) [] -> Bool => a, b {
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

fn two(r: Result<Int, Str>, n: Int) [] -> Int => r, n {
    return n
}

fn two(r: Result<Int, Str>, s: Str) [] -> Int => r, s {
    return 0
}

fn other(r: Result<Int, Bool>, n: Int) [] -> Int => r, n {
    return n
}

fn other(r: Result<Int, Str>, s: Str) [] -> Int => r, s {
    return 0
}

fn calls() [] -> Int {
    let a = take(Err "x")
    let b = take(Ok 1)
    // Both overloads take a `Result<Int, Str>` first.
    let c = two(Err "y", 1)
    // These disagree: nothing says which `Result` the tag makes.
    //~ error[union-tag-apply:no-expected]
    let d = other(Err "z", 1)
    return a + b + c + d
}

//--- a_narrowed_ok_between_the_union_and_its_payload
// [union-narrow-view] A name narrowed to `Result`'s `Ok` fits `Result`'s `eq` and `Str`'s: it is
// a view of the `Str` and ranks as one; a written type says the union.
fn read() [] -> Result<Str, Int> {
    return Ok "x"
}

fn compare() [] -> Bool {
    let back = read()
    if back is Ok {
        let text: Str = back
        let _payload = eq(back, back)
        return eq(back :: -Ok, back :: -Ok) && eq(back :: Result<Str, Int>.*, back :: Result<Str, Int>.*) && eq(text, "x")
    }
    return false
}
