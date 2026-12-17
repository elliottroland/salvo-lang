// [free-widen] `?: return _` hands the arm a pick removed on, as another instance of the union:
// its payload is rebuilt as the arm's payload there (`ParseError` into `HttpError | ParseError |
// Timeout`), whatever the `Done` arms' types. Tags are `Done` and `Fail` until std's `Result` lands.

//--- the_removed_arm_is_propagated_across_instances
struct ParseError { at: Int }
struct HttpError { code: Int }
struct Timeout { ms: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

fn parse(n: Int) -> Outcome<Int, ParseError> {
    if n < 0 { return Fail(ParseError { at: n }) }
    return Done n
}

fn fetch(n: Int) -> Outcome<Int, HttpError | ParseError> {
    if n == 0 { return Fail(HttpError { code: 404 }) }
    if n < 0 { return Fail(ParseError { at: n }) }
    return Done n
}

fn load(n: Int) -> Outcome<Str, ParseError | HttpError | Timeout> {
    let a = parse(n) ?: return _
    let b = fetch(a) ?: return _
    if b > 100 { return Fail(Timeout { ms: b }) }
    return Done "got ${b}"
}

fn describe(r: Outcome<Str, ParseError | HttpError | Timeout>) -> Str => r {
    if r is ParseError { return "parse ${r.at}" }
    if r is HttpError { return "http ${r.code}" }
    if r is Timeout { return "timeout ${r.ms}" }
    return when r {
        is Done r_done { "done ${r_done}" }
        is Fail { "other" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    println(describe(load(-1)))
    println(describe(load(0)))
    println(describe(load(5)))
    println(describe(load(500)))
}
//= stdout
//= parse -1
//= http 404
//= done got 5
//= timeout 500

//--- the_payload_is_passed_straight_on_under_its_tag
struct Beta { b: Int }
struct Gamma { g: Int }
struct Alpha { a: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

fn narrow(n: Int) -> Outcome<Int, Beta | Gamma> {
    if n == 1 { return Fail(Beta { b: 1 }) }
    if n == 2 { return Fail(Gamma { g: 2 }) }
    return Done n
}

fn prop(n: Int) -> Outcome<Str, Alpha | Beta | Gamma> {
    let v = narrow(n) ?: return Fail(_)
    return Done "v${v}"
}

fn show(r: Outcome<Str, Alpha | Beta | Gamma>) -> Str => r {
    if r is Alpha { return "alpha ${r.a}" }
    if r is Beta { return "beta ${r.b}" }
    if r is Gamma { return "gamma ${r.g}" }
    return "done"
}

fn main() [use] -> None {
    use StdConsole()
    println(show(prop(0)))
    println(show(prop(1)))
    println(show(prop(2)))
}
//= stdout
//= done
//= beta 1
//= gamma 2

//--- a_one_member_row_propagates_into_a_member_union
type Slow = Slow Int
type Gone = Gone Str
type Outcome<T, ...E> = Done T ?| Fail ...E

fn first(n: Int) -> Outcome<Int, Slow> {
    if n == 1 { return Fail(Slow 7) }
    return Done n
}

fn second(n: Int) -> Outcome<Long, Slow | Gone> {
    let v = first(n) ?: return Fail _
    if v == 2 { return Fail(Gone "two") }
    return Done 10L
}

fn show(r: Outcome<Long, Slow | Gone>) -> Str => r {
    return when r {
        is Slow r_slow { "slow ${r_slow}" }
        is Gone r_gone { "gone ${r_gone}" }
        is Done r_done { "done ${r_done}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    println(show(second(1)))
    println(show(second(2)))
    println(show(second(3)))
}
//= stdout
//= slow 7
//= gone two
//= done 10
