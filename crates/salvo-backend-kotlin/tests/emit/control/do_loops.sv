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
    //~|         salvo.std.core.console.println__T(console, i, { __a0 -> (__a0).toString() })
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
    //~|         val v_4: Int = ((v as Union2.U1<*, *>).value as Int)
    //~ emits: } while ((v is Union2.U1<*, *>))
    do {
        println(v)
        v = step(v + 1)
    } while v is Int
}

//--- a_condition_naming_a_body_local_keeps_the_flag_loop
// Kotlin's condition is in the body's scope: where the body declares a name
// the condition reads (here the narrowing `v~3` is spelled as the program's
// `v_3`), the native loop would read the body's, so the flag loop is kept.
fn shadowing(x: Int | Str, n: Int) [Console] -> None {
    let v = x
    if v !is Int {
        return
    }
    let v_3 = n
    //~ emits: var __first_2: Boolean = true
    //~|     while (true) {
    //~|         if (!(__first_2)) {
    //~ !emits: do {
    do {
        println(v + 1)
    } while --v_3 > 0
}
