// Provenance arms whose payload is itself a union [qual-group] [qual-arm-infer].

//--- a_provenance_arm_holding_a_union
// `good(Ok(1))` carries the flat `Good Ok`, which arm inference reads as the
// payload of the outer `Good` arm; that payload is the union `Ok Int | Err
// Str` (std's `Result<Int, Str>`, which the `Ok` claim enters by its tag), so
// the value is wrapped into it first. (Before std's `Result`, the outer arm
// was `Ok` too: `Ok(Ok(1))`, one flat `Ok`.) Found 2026-10-28: both backends were handed the value
// wrapped once, and rustc and kotlinc refused it.
provenance qualifier Good<T> for T
provenance qualifier Bad<T> for T
fn good<T canbe linear>(value: T) [] -> +Good T => !value { return value }
fn bad<T canbe linear>(value: T) [] -> +Bad T => !value { return value }

fn step(n: Int) [] -> Good (Result<Int, Str>) | Bad Str {
    if n == 0 {
        return good(Ok(1))
    }
    return bad("outer")
}

fn show(s: Good (Result<Int, Str>) | Bad Str) -> Str {
    when s {
        is Good {
            let inner: Result<Int, Str> = s
            when inner {
                is Ok { return "ok ok ${inner}" }
                is Err { return "ok err ${inner}" }
            }
        }
        is Bad { return "err ${s}" }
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
