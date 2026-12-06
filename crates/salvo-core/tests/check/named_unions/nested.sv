// [union-nominal] A named union is one arm of another: a `when` over the
// outer union names it, a value of it enters that arm whole, and `is` on the
// inner union's arms reaches through it where no other arm has them. Two
// named unions of the same arms are two types.

//--- a_named_union_is_one_arm
struct Timeout { after: Int }
type ParseError = UnexpectedEnd | InvalidValue Str
type Code = ParseError | Timeout

fn whole(c: Code) [] -> Int => c {
    //~ type[Code]
    type?(c)
    when c {
        is ParseError {
            //~ type[Code.ParseError]
            type?(c)
            return parse(c)
        }
        is Timeout { return c.after }
    }
}

fn parse(p: ParseError) [] -> Int => p {
    return when p {
        is UnexpectedEnd { 0 }
        is InvalidValue { 1 }
    }
}

fn spelled_out(c: Code) [] -> Int => c {
    //~ error[when-exhaustive:missing-arms]
    when c {
        //~ error[when-exhaustive:dead-branch]
        is UnexpectedEnd { return 0 }
        //~ error[when-exhaustive:dead-branch]
        is InvalidValue { return 1 }
        is Timeout { return 2 }
    }
}

fn wrapped(p: ParseError) [] -> Code => !p {
    let c: Code = p
    return c
}

fn lifted() [] -> Code {
    // `UnexpectedEnd` lifts into `ParseError`, then into `Code`.
    let c: Code = UnexpectedEnd
    return c
}

//--- is_reaches_into_the_arm_that_holds_the_tag
struct Timeout { after: Int }
type ParseError = UnexpectedEnd | InvalidValue Str
type Code = ParseError | Timeout

fn reach(c: Code) [] -> Str => c {
    if c is UnexpectedEnd {
        //~ type[ParseError.UnexpectedEnd]
        type?(c)
        return "end"
    }
    if c is InvalidValue {
        //~ type[ParseError.InvalidValue Str]
        type?(c)
        return "invalid"
    }
    // The other side keeps every arm: the `ParseError` arm still holds the rest.
    //~ type[Code]
    type?(c)
    if c is ParseError {
        return "parse"
    }
    return "timeout"
}

//--- a_check_that_two_arms_hold_is_ambiguous
struct Boom {}
type A = Boom | Int
type B = Boom | Str
type Both = A | B

fn which(x: Both) [] -> Int => x {
    //~ error[union-nominal:reach-ambiguous]
    if x is Boom {
        return 1
    }
    if x is A {
        return 2
    }
    return 3
}

//--- two_unions_of_the_same_arms_are_two_types
struct Num { value: Int }
struct Txt { value: Str }
type Json = Num | Txt
type Key = Json | Str
type Plain = Json | Str

fn key(k: Key) [] -> Int => k { return 1 }

fn passes(k: Key, p: Plain) [] -> Int => k, !p {
    //~ error[call-resolve:no-overload]
    let _a = key(p)
    // `::` rebuilds it arm by arm, and consumes it.
    return key(p ::) + key(k)
}

fn joined(j: Json, s: Str) [] -> Int => j, s {
    // A `Json` is the `Json` arm of `Key`.
    return key(j) + key(s)
}

//--- an_optional_of_it_stays_flat
// A set with `None` is the flat legacy union until optionals are named: the
// arms of `Json` spelled out, and read back as a `Key` they nest again.
struct Num { value: Int }
struct Txt { value: Str }
type Json = Num | Txt
type Key = Json | Str

fn key(k: Key) [] -> Int => k { return 1 }

fn opt(k: Key?) [] -> Int => k {
    //~ type[Num | Txt | Str | None]
    type?(k)
    if k is None {
        return 0
    }
    return key(k)
}

fn into(k: Key) [] -> Int => k {
    return opt(k)
}

//--- a_value_two_unions_down_enters_in_steps
// A flat union read back into a union two named unions deep: the arms of
// `ParseError` would enter `Code`, an arm of `Outer`, through `ParseError`,
// which is not converted in one step yet.
struct Timeout {}
type ParseError = UnexpectedEnd | InvalidValue Str
type Code = ParseError | Timeout
type Outer = Code | Bool

fn name(o: Outer) [] -> Str => o {
    return when o {
        is Code { "code" }
        is Bool { "bool" }
    }
}

fn opt(o: Outer?) [] -> Str => o {
    if o is None {
        return "none"
    }
    //~ error[union-nominal:nested-rewrap]
    return name(o)
}

//--- a_tag_dropped_into_a_named_arm_is_refused
type Nums = Int | Long
type K = Nums | Str

fn f(k: K) [] -> Str => k {
    return when k {
        is Nums { "nums" }
        is Str { "str" }
    }
}

fn g(x: Ok Int | Err Int | Str | None) [] -> Str => x {
    if x is None {
        return "none"
    }
    //~ error[union-nominal:nested-rewrap]
    return f(x)
}

//--- two_unions_of_the_same_arms_are_two_arms
struct Num { value: Int }
struct Txt { value: Str }
type Json = Num | Txt
type Plain = Num | Txt
type Both = Plain | Json

fn both(b: Both) [] -> Str => b {
    if b is Plain {
        //~ type[Both.Plain]
        type?(b)
        return "plain"
    }
    //~ type[Both.Json]
    type?(b)
    return when b {
        is Json { "json" }
    }
}

//--- arms_told_apart_only_by_their_tags_are_not_read_back
// A flat `Wrap?` holds `A Int` and `B Int`, which nothing but the tag tells
// apart once flat: reading one back into the `AB` arm is refused.
type AB = A Int | B Int
type Wrap = AB | Str

fn w(x: Wrap) [] -> Int => x { return 1 }

fn back(o: Wrap?) [] -> Int => o {
    if o is None {
        return 0
    }
    //~ error[union-nominal:nested-rewrap]
    return w(o)
}

fn into(x: Wrap) [] -> Int => x {
    // The other way is spread arm by arm.
    return back(x)
}
