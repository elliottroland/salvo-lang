// [union-narrow] [union-unwrap] A set of a named union is its ceiling's runtime union: a
// `when` over a subset tests its own arms and ends in a throw for the rest, a narrowing to
// several arms makes no copy, and a narrowing to one arm is the arm's payload.

//--- a_when_over_a_subset_ends_in_a_throw
type Number = Int | Long | Double

//~ emits: fun read(x: salvo.Union3<Int, Long, Double>): String {
fn read(x: Int | Long) -> Str {
    //~ emits: (x is salvo.Union3.U1<*, *, *>) -> {
    //~ emits: (x is salvo.Union3.U2<*, *, *>) -> {
    //~ emits: else -> {
    //~ emits: throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:
    return when x {
        is Int { "int" }
        is Long { "long" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a: Int | Long = 5
    println(read(a))
}

//--- a_narrowing_to_several_arms_is_the_same_value
type Number = Int | Long | Double

fn show(x: Int | Long) -> Int {
    return 1
}

//~ !emits: Union2
fn go(n: Number) -> Int {
    if n is Int | Long {
        //~ emits: return salvo.main.show(n)
        return show(n)
    }
    return 0
}

fn main() -> None {
    let _a = go(3 ::)
}

//--- a_narrowing_to_one_arm_is_its_payload
type Number = Int | Long | Double

fn one(n: Number) -> Int {
    //~ emits: val n__1_: Int = ((n as salvo.Union3.U1<*, *, *>).value as Int)
    //~ emits: return (n__1_ + 1)
    if n is Int {
        return n + 1
    }
    return 0
}

fn main() -> None {
    let _a = one(3 ::)
}
