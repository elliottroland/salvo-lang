// [literal-subset] [literal-qualified] A union of literals is a subset of its base type. A bare
// literal fits any union listing it with no `::`; `Method."GET"` has the type of the union that
// names it; a body may not declare `eq`, `hash` or `cmp`.

//--- a_bare_literal_argument_is_no_lift
type Mixed = "x" | "y" | Fst Int | Snd Int
type Method = "GET" | "POST"

fn take(m: Mixed) -> Int => !m {
    return 1
}

fn method(m: Method) -> Int {
    return 1
}

fn calls() -> Int {
    return take("y") + method("GET")
}

//--- a_bare_literal_into_a_base_arm_is_implicit
type IntOrStr = Int | Str

fn take(v: IntOrStr) -> Int => !v {
    return 1
}

fn calls() -> Int {
    return take("y")
}

//--- a_literal_two_unions_list_is_ambiguous_bare_and_picked_qualified
type Method = "GET" | "POST"
type Verb = "GET" | "PUT"

fn describe(m: Method) -> Int {
    return 1
}

fn describe(v: Verb) -> Int {
    return 2
}

fn calls() -> Int {
    let a = describe(Method."GET")
    let b = describe(Verb."GET")
    let c = describe("POST")
    //~ error[fn-overload-ambiguous:call]
    let d = describe("GET")
    return a + b + c + d
}

//--- a_qualified_literal_is_checked_against_its_union
type Method = "GET" | "POST"

fn calls() -> Int {
    //~ error[type-literal:not-listed]
    let _a = Method."PUT"
    //~ error[literal-qualified:not-a-union]
    let _b = Str."x"
    //~ error[literal-qualified:not-a-union]
    let _e = Unknown."x"
    //~ error[literal-qualified:not-a-union]
    let _f: Unknown."x" = "x"
    //~ error[type-literal:not-listed]
    let _c: Method."DELETE" = "GET"
    let _d: Method."GET" = "GET"
    return 1
}

//--- a_literal_union_body_declares_no_eq
type Direction = "north" | "south" {
    //~ error[union-arm-home:foreign-arm]
    fn eq(a: Direction, b: Direction) -> Bool {
        return true
    }
}

//--- a_literal_union_flattens_inside_another
type Kms = "KmsDisabled" | "KmsThrottled"
type Code = Kms | "X" | Other Str

fn describe(c: Code) -> Int {
    return when c {
        is Kms { 1 }
        is "X" { 2 }
        is Other { 3 }
    }
}

fn calls() -> Int {
    return describe("X") + describe("KmsThrottled")
}

//--- a_part_of_only_literals_fits_its_base_and_its_literals_whatever_its_size
type Mixed = "x" | "y" | Fst Int | Snd Int

fn want_str(s: Str) -> Int {
    return 1
}

fn want_set(s: "x" | "y") -> Int {
    return 2
}

fn want_one(s: "x") -> Int {
    return 3
}

fn one_literal(m: Mixed) -> Int {
    if m is "x" {
        return want_str(m) + want_set(m) + want_one(m)
    }
    return 0
}

fn two_literals(m: Mixed) -> Int {
    if m is "x" | "y" {
        return want_str(m) + want_set(m)
    }
    return 0
}

fn parts(a: Mixed.("x" | "y"), b: Mixed."x") -> Int {
    return want_str(a) + want_set(a) + want_str(b) + want_set(b) + want_one(b)
}
