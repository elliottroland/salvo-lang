// Reading the `Result` a `try` outcome holds after an arm test [throw-try].

//--- widening_materializes_the_peel
// [throw-try] `is Ok` on a `try` outcome narrows to its `Ok` arm, and a binding
// at the payload's type reads the `Result` the body returned, so a branch can
// `when` the union inside the outcome; the members of a free-union row are
// `when` heads beside `Ok`.
//
// The peel is *materialized*: the arm's value is bound to a
// local, so a nested `when` scrutinizes the inner union rather
// than the wrapper it came out of. Without it the inner match reads the
// outer arm and the second branch is dead code — which is what this program
// caught while the `^` lift this replaced was being built.
import std.throw

fn wrapped(n: Int) [Throw<Str>] -> Result<Int, Str> {
    if n < 0 {
        throw("negative")
    }
    if n == 0 {
        return Err("zero")
    }
    return Ok(n)
}

struct Over {
    n: Int
}

struct Bad {
    why: Str
}

fn limit(n: Int) [Throw<Over>] -> Int {
    if n > 4 {
        throw(Over { n: n })
    }
    return n
}

fn vet(n: Int) [Throw<Bad>] -> Int {
    if n < 0 {
        throw(Bad { why: "negative" })
    }
    return n
}

fn describe(n: Int) [Console] -> None {
    let nested = try { wrapped(n) }
    // The widened value peeled into a local, by reference; the nested `when`
    // then tests the peeled (inner) value.
    //~ emits(main.rs):     if matches!(nested, crate::std_core_result::Result::Ok(_)) {
    //~|         let mut nested__1_ = match &nested { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
    //~|         let mut inner = nested__1_;
    //~|         if matches!(inner, crate::std_core_result::Result::Ok(_)) {
    when nested {
        is Ok {
            let inner: Result<Int, Str> = nested
            when inner {
                is Ok {
                    println("value ${inner :: -Ok}")
                }
                is Err {
                    println("error ${inner :: -Err}")
                }
            }
        }
        is Err {
            println("thrown ${nested :: -Err}")
        }
    }
}

fn main() [use] -> None {
    use StdConsole
    describe(7)
    describe(0)
    describe(-1)
    let mixed = try {
        let a = vet(1)
        limit(9)
    }
    when mixed {
        is Ok {
            println("mixed ok ${mixed :: -Ok}")
        }
        is Bad {
            println("message text ${mixed.why}")
        }
        is Over {
            println("message number ${mixed.n}")
        }
    }
}
