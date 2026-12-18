// [loop-do] `do { … } while c` and `do ... while c`: the body runs, then
// the condition is tested, and the loop goes round while it holds. A
// statement, with no value and no `else`; `break` leaves it, `continue`
// goes to the condition.

fn counts(n: Int) [] -> Int => n {
    let i = 0
    let total = 0
    do {
        i++
        if i == 2 {
            continue
        }
        if i > 10 {
            break
        }
        total = total + i
    } while i < n
    return total
}

fn the_terminal_form(n: Int) [] -> None => n {
    let i = 0
    do ... while i < n
    i++
}

fn nested(n: Int) [] -> Int => n {
    let i = 0
    let seen = 0
    do {
        let j = 0
        do {
            j++
            seen++
        } while j < i
        i++
    } while i < n
    return seen
}

// A name the condition binds would be read by nothing.
fn a_binding_in_the_condition(x: Int | Str) [] -> None {
    do {
        let _ = 1
    //~ error[loop-do:binding]
    } while x is Int n
}

// The condition is a `Bool`, as a `while`'s is.
fn a_condition_that_is_no_bool() [] -> None {
    do {
        let _ = 1
    //~ error[expr-cond-bool:not-bool]
    } while 1
}

type IntOrStr = Int | Str

//--- the_while_is_on_the_bodys_line
fn f(c: Bool) [] -> None => c {
    //~ error[loop-do:missing-while]
    do {
        let _ = 1
    }
    while c {
        let _ = 2
    }
}

//--- no_while_at_all
fn f() [] -> None {
    //~ error[loop-do:missing-while]
    do ...
    let _ = 1
}

//--- no_else
fn f(c: Bool) [] -> None => c {
    do {
        let _ = 1
    //~ error[loop-do:else]
    } while c else {
        let _ = 2
    }
}

//--- no_value
fn f(c: Bool) [] -> None => c {
    //~ error[loop-do:value]
    let _v = do {
        let _ = 1
    } while c
}

//--- a_body_on_the_terminal_line
fn f(n: Int) [] -> None => n {
    let i = 0
    //~ error[stmt-line:after-terminal]
    do ... while i < n i++
}
