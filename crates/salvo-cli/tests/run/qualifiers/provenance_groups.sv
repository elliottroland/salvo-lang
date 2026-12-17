// Provenance arms whose payload is itself a union [qual-group].

//--- a_provenance_arm_holding_a_union
// `good(r)` of a `Result<Int, Str>` is the payload of the outer `Good` arm,
// itself a union, so the value is the inner union wrapped in the outer arm.
// Found 2026-10-28: both backends were handed the value wrapped once, and
// rustc and kotlinc refused it.
provenance qualifier Good<T> for T
provenance qualifier Bad<T> for T
type Nested = Good (Result<Int, Str>) | Bad Str
fn good<T canbe linear>(value: T) [] -> +Good T => !value { return value }
fn bad<T canbe linear>(value: T) [] -> +Bad T => !value { return value }

fn step(n: Int) [] -> Good (Result<Int, Str>) | Bad Str {
    if n == 0 {
        let r: Result<Int, Str> = Ok(1)
        return good(r)
    }
    return bad("outer")
}

fn show(s: Good (Result<Int, Str>) | Bad Str) -> Str => !s {
    when s {
        is Good inner {
            inner ::= -Good
            when inner {
                is Ok v { return "ok ok ${v}" }
                is Err e { return "ok err ${e}" }
            }
        }
        is Bad b { return "err ${b}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    println(show(step(0)))
    println(show(step(1)))
}
//= stdout
//= ok ok 1
//= err outer
