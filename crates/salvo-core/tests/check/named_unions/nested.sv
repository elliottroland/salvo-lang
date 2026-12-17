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
        is ParseError c_parseerror {
            //~ type[Code.ParseError]
            type?(c)
            return parse(c_parseerror)
        }
        is Timeout c_timeout { return c_timeout.after }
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

//--- an_optional_of_it_is_an_option_of_it
// [option-arms] `Key?` is `Option<Key>`: the `Json` arm stays one arm, and the
// value without its `None` is a `Key` again.
struct Num { value: Int }
struct Txt { value: Str }
type Json = Num | Txt
type Key = Json | Str

fn key(k: Key) [] -> Int => k { return 1 }

fn opt(k: Key?) [] -> Int => k {
    //~ type[Key?]
    type?(k)
    if k is None {
        return 0
    }
    //~ type[Option.Some Key]
    type?(k)
    let Some k_some = k
    return key(k_some)
}

fn into(k: Key) [] -> Int => k {
    return opt(k)
}

//--- an_optional_two_unions_down_is_its_payload_without_none
// [option-arms] `Outer?` is `Option<Outer>`: without its `None` it is the `Outer`
// it holds, so nothing is read back through `ParseError` and `Code`.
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
    let Some o_some = o
    return name(o_some)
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

provenance qualifier Good<T> for T
provenance qualifier Bad<T> for T
type Graded = Good Int | Bad Long | Str

fn g(x: Graded?) [] -> Str => !x {
    if x is None {
        return "none"
    }
    let Some y = x
    //~ error[union-nominal:nested-rewrap]
    return f(y ::)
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

//--- an_optional_keeps_arms_told_apart_only_by_their_tags
// [option-arms] `Wrap?` is `Option<Wrap>`: its `AB` arm stays one arm, so `A Int`
// and `B Int` are never read back from a flat union, and a `Wrap` lifts into it.
type AB = A Int | B Int
type Wrap = AB | Str

fn w(x: Wrap) [] -> Int => x { return 1 }

fn back(o: Wrap?) [] -> Int => o {
    if o is None {
        return 0
    }
    let Some o_some = o
    return w(o_some)
}

fn into(x: Wrap) [] -> Int => x {
    return back(x)
}

//--- a_check_reaches_through_a_tag_over_a_named_union
// [union-nominal] `v is Str` and `v is Bad Str` on a `Bad (Str | Bool)`: the tag, then the
// payload union's arm. The side that fails keeps every arm.
type SB = Str | Bool
type Verdict = Good Int | Bad SB

fn f(v: Verdict) [] -> Int => v {
    if v is Bad Str {
        //~ type[Verdict.Bad SB]
        type?(v)
        return 1
    }
    if v is Str {
        return 2
    }
    return 0
}

fn g(v: Verdict) [] -> Int => v {
    if v is Bad Bool {
        return 1
    }
    return 0
}

//--- a_tag_over_a_union_reaches_only_what_it_holds
type SB = Str | Bool
type Verdict = Good Int | Bad SB

fn f(v: Verdict) [] -> Int => v {
    //~ error[is-union:no-arm-matches]
    if v is Bad Int {
        return 1
    }
    //~ error[is-union:no-arm-matches]
    if v is Good Str {
        return 2
    }
    return 0
}
