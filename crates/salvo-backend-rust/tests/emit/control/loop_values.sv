// Loops as values lower to block expressions.

//--- loops_lower_to_block_expressions
// [loop-while-value] [rs-loop-value]
// Its own pass, named `Upto` rather than `RangeIter`: `std.core.range` exports a
// `RangeIter` of its own [mod-export], and two same-named structs in two modules
// confuse the pass-driving resolution (an open defect — ROADMAP.md).
struct Upto {
    start: Int,
    end: Int
}

fn upto(start: Int, end: Int) -> Upto {
    return Upto {start: start, end: end}
}

iter fn iter(r: Upto) -> Emitted Int | Finished {
    state UptoIter2 {
        at: Int = r.start
    }
    if at >= r.end {
        return finished()
    }
    let v = copy(at)
    at = at + 1
    return emitted(v)
}

fn failed(why: Str) -> Result<Int, Str> {
    return Err(why)
}

fn done(n: Int) -> Result<Int, Str> {
    return Ok(n)
}

fn main() [use] -> None {
    use StdConsole

    let i = 0
    // Value loops become block expressions with an Option result local,
    // unwrapped when the join type has no None arm.
    //~ emits: let mut __loop__3_: Option<i32> = None;
    //~ emits: __loop__3_ = Some(i32::wrapping_mul(i, 10i32));
    //~ emits: let mut __loop_value__6_ = __loop__3_.unwrap();
    // `else` runs only when the loop never did.
    //~ emits: let mut __ran__4_: bool = false;
    //~ emits: if !(__ran__4_) {
    let last = while i++ < 4 {
        i * 10
    } else {
        -1
    }
    println("last: ${last}")

    let j = 9
    let never = while j < 3 {
        j
    } else {
        -1
    }
    println("never: ${never}")

    // `break value` assigns before breaking.
    //~ emits: __loop__10_ = Some(x);
    //~|                 break;
    // Optional joins keep the plain Option local (no unwrap).
    //~ emits: let mut __loop_value__11_ = __loop__10_;
    let found = for x in List(0, 1, 2, 3, 4, 5) {
        if x * x > 10 {
            break x
        }
        x
    }
    if found is Int f {
        println("found: ${f}")
    }

    for x in upto(0, 0) {
        println("unreachable")
    } else {
        println("empty range")
    }

    let k = 0
    let capped = while k < 5 {
        k++
        if k == 3 {
            break
        }
        k
    }
    println("capped: ${capped ?: unreachable!()}")

    let n = 0
    // A union-typed loop value keeps the declared arm order.
    //~ emits: let mut __loop__20_: Option<crate::std_core_result::Result<i32, String>> = None;
    let verdict: Result<Int, Str> = while n < 3 {
        if n == 2 {
            break done(n)
        }
        n++
        failed("not yet")
    } else {
        failed("empty")
    }
    when verdict {
        is Ok {
            println("ok: ${verdict :: -Ok}")
        }
        is Err {
            println("err: ${verdict :: -Err}")
        }
    }
}
