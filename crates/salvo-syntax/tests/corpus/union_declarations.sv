// [union-decl] [union-row] [literal-qualified] [union-tag-apply] The forms a
// named-union declaration is written with (the named-unions design record 4.1, 4.2, 4.6, 4.7,
// 6.1): `?|` marked arms, a row parameter, `...E` as an argument and an arm,
// a literal named through its union, and a tag applied with a leading dot.

type Option<T> = Some T ?| None

type Result<T, ...E> = Ok T ?| Err ...E

type Either<T, E> = Left T ?| Right E

type Read<T, ...E> = Ok T ?| End ?| Err ...E

type OptionalPayload = Held Int? | Empty

type GluedBar = Held Int?| Empty

type MarkedAfterOptional = Held Int? ?| Empty

type Wrapped = (
    Ok Int
    | Warn Str
    ?| End
    ?| Err Str
)

type Number = Int | Long | Double | Float

type Method = "GET" | "POST" | Other Str

effect Throw<...M> {
    fn throw(message: ...M) -> Never => !message
}

fn parse<T, ...E>(s: Str) -> Result<T, ...E | Timeout> {
    return .Ok 3
}

fn load<...E>(path: Str) [Throw<...E>] -> Result<Str, ...E> {
    return Err Timeout
}

fn quiet() [Throw<>] -> Result<Int> {
    return Ok 1
}

fn pick(n: Number.(Int | Long), m: Method."GET" | "POST") -> Method {
    return Method."GET"
}

fn mark(x: Int) -> Number {
    return .Int x
}
