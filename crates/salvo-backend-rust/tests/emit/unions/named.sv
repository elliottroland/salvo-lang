// [union-narrow] [union-unwrap] A set of a named union is its ceiling's runtime union: a
// `when` over a subset tests its own arms and ends in a trap for the rest, a narrowing to
// several arms makes no copy, and a narrowing to one arm is the arm's payload.

//--- a_when_over_a_subset_ends_in_a_trap
type Number = Int | Long | Double

fn read(x: Int | Long) -> Str {
    //~ emits: pub fn read(x: &crate::unions::Union3<i32, i64, f64>) -> String {
    //~ emits: return if matches!(x, crate::unions::Union3::U1(_)) {
    //~ emits: } else if matches!(x, crate::unions::Union3::U2(_)) {
    //~ emits: panic!("salvo: unhandled union arm at main:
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
        //~ emits: return crate::show(n);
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
    //~ emits: let mut n__1_ = match &n { crate::unions::Union3::U1(__v_) => *__v_, _ => unreachable!() };
    //~ emits: return i32::wrapping_add(n__1_, 1i32);
    if n is Int {
        return n + 1
    }
    return 0
}

fn main() -> None {
    let _a = one(3 ::)
}
