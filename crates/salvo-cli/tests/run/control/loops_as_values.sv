// loops as values
//
// Compile-and-run data ([test-run-data]), moved from the codegen tests.

//--- loops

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
//= stdout
//= last: 40
//= never: -1
//= found: 4
//= empty range
//= capped: 2
//= ok: 2
