// The named-union forms: `?`-marked arms, a row parameter, `...E` as an
// argument and an arm, a literal named through its union, a leading-dot tag.
type Option<T> = Some T | ?None
type Result<T, ...E> = Ok T | ?Err ...E
type Read<T, ...E> = Ok T | ?End | ?Err ...E
type Unit = ?None

effect Throw<...M> {
    fn throw(message: ...M) -> Never => !message
}

fn parse<T, ...E>(s: Str) -> Result<T, ...E | Timeout> {
    return .Ok 3
}

fn load<...E>(path: Str) [Throw<...E>] -> Result<Str, ...E> {
    return Err Timeout
}

fn quiet() -> Result<Int> {
    return .Ok .Err x
}

fn pick(n: Number.Int | Long, m: Method."GET" | "POST") -> Method {
    return Method."GET"
}
