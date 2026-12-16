// [loop-do] [kt-do-while] A `do` loop is Kotlin's own `do { … } while (c)`,
// read back out of the IR's flag loop (`salvo_backend::do_while`).

//--- a_do_loop_is_a_native_do_while
// No flag, and the condition after the body: Kotlin's `continue` reaches it,
// as Salvo's does.
fn count(n: Int) [Console] -> None => n {
    let i = 0
    //~ emits: do {
    //~|         i = (i + 1)
    //~|         if ((i == 2)) {
    //~|             continue
    //~|         }
    //~|         salvo.std.core.console.println__T_(console_, i, { __a0_ -> (__a0_).toString() })
    //~|     } while ((i < n))
    //~ !emits: __first
    do {
        i = i + 1
        if i == 2 {
            continue
        }
        println(i)
    } while i < n
}

// The terminal form is the same loop.
fn terminal(n: Int) [Console] -> None => n {
    let k = n
    //~ emits: } while ((k > 0))
    do ... while k > 0
    println(k)
    k = k - 1
}

//--- a_narrowing_the_body_reads_is_written_out
// The body reads what the checker found there, the join of the entry and the
// back edge: a narrowing local each turn, since Kotlin's smart cast does not
// follow a test round the loop.
fn step(n: Int) [] -> Int | Str {
    if n > 2 {
        return "done"
    }
    return n
}

fn walk(x: Int | Str) [Console] -> None {
    let v = x
    if v !is Int {
        return
    }
    //~ emits: do {
    //~|         val v__4_: Int = ((v as IntOrStr.Int).value as Int)
    //~ emits: } while ((v is IntOrStr.Int))
    do {
        println(v)
        let Int v_int = v
        v = step(v_int + 1)
    } while v is Int
}

type IntOrStr = Int | Str

//--- a_narrowing_named_like_a_program_local_keeps_the_native_loop
// [name-reserved] Kotlin's condition is in the body's scope, so a name the
// body declares that the condition reads would capture it; a narrowing `v~3`
// the body declares is spelled `v__3_`, which no program's local is, so the
// condition's `v_3` is the program's and the loop stays native.
fn shadowing(x: Int | Str, n: Int) [Console] -> None {
    let v = x
    if v !is Int {
        return
    }
    let v_3 = n
    //~ emits: do {
    //~|         val v__3_: Int = ((v as IntOrStr.Int).value as Int)
    //~ !emits: __first
    do {
        println(v + 1)
    } while --v_3 > 0
}

type IntOrStr = Int | Str
