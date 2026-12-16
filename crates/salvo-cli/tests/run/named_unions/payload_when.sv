// [union-unwrap] A `when` over a name narrowed to one arm of a wider subset, that arm holding a
// union, matches the payload's arms: the value is the payload at run time. An auto-tagged arm
// of a member of a free row is a head too.

//--- a_when_over_a_narrowed_arm_matches_its_payloads_arms
fn nest(n: Int) [] -> Result<Result<Int, Str>, Str> {
    if n == 0 {
        let e: Result<Int, Str> = Err("inner")
        return Ok(e)
    }
    if n < 0 {
        return Err("outer")
    }
    let i: Result<Int, Str> = Ok(n)
    return Ok(i)
}

fn show(r: Result<Result<Int, Str>, Str>) -> Str {
    when r {
        is Ok {
            return when r {
                is Ok { "value ${r :: -Ok}" }
                is Err { "inner error ${r :: -Err}" }
            }
        }
        is Err { return "outer error ${r :: -Err}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    println(show(nest(5)))
    println(show(nest(0)))
    println(show(nest(-1)))
}
//= stdout
//= value 5
//= inner error inner
//= outer error outer

//--- a_member_arm_is_a_head_through_a_free_row
struct A { n: Int }
struct B { n: Int }
struct C { n: Int }
type AB = A | B

fn show(r: Result<Int, AB | C>) -> Str {
    return when r {
        is Ok r_ok { "ok ${r_ok}" }
        is A r_a { "a ${r_a.n}" }
        is B r_b { "b ${r_b.n}" }
        is C { "c ${r.n}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let ok: Result<Int, AB | C> = Ok(1)
    let a: Result<Int, AB | C> = Err(A { n: 2 })
    let b: Result<Int, AB | C> = Err(B { n: 3 })
    let c: Result<Int, AB | C> = Err(C { n: 4 })
    println(show(ok))
    println(show(a))
    println(show(b))
    println(show(c))
}
//= stdout
//= ok 1
//= a 2
//= b 3
//= c 4
