// Dropping a claim after an arm test [qual-retype].

//--- widening_materializes_the_peel
// [qual-retype] `is Ok` tests the arm and `::= -Ok` removes the claim, so a
// branch can `when` the union inside a qualified one — the shape `try`
// outcomes produce.
//
// [qual-retype] The peel is *materialized*: the arm's value is bound to a
// shadowing local, so a nested `when` scrutinizes the inner union rather
// than the wrapper it came out of. Without it the inner match reads the
// outer arm and the second branch is dead code — which is what this program
// caught while the `^` lift this replaced was being built.
import std.throw

fn wrapped(n: Int) [Throw<Str>] -> Ok Int | Err Str {
    if n < 0 {
        throw("negative")
    }
    if n == 0 {
        return err("zero")
    }
    return ok(n)
}

fn limit(n: Int) [Throw<Int>] -> Int {
    if n > 4 {
        throw(n)
    }
    return n
}

fn describe(n: Int) [Console] -> None {
    let nested = try { wrapped(n) }
    // The widened value peeled into a local, by reference; the nested `when`
    // then tests the peeled (inner) value.
    //~ emits(main.rs):     if matches!(nested, crate::unions::Union2::U1(_)) {
    //~|         let mut nested__1_ = match &nested { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
    //~|         if matches!(nested__1_, crate::unions::Union2::U1(_)) {
    when nested {
        is Ok {
            nested ::= -Ok
            when nested {
                is Ok {
                    println("value ${nested}")
                }
                is Err {
                    println("error ${nested}")
                }
            }
        }
        is Thrown {
            println("thrown ${nested}")
        }
    }
}

fn main() [use] -> None {
    use StdConsole
    describe(7)
    describe(0)
    describe(-1)
    let mixed = try {
        let a = wrapped(1)
        limit(9)
    }
    when mixed {
        is Ok {
            println("mixed ok ${mixed}")
        }
        is Thrown {
            mixed ::= -Thrown
            when mixed {
                is Str {
                    println("message text ${mixed}")
                }
                is Int {
                    println("message number ${mixed}")
                }
            }
        }
    }
}
