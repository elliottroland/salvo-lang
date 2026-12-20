// joins of paths that disagree on a variable's arm
//
// [flow-join] [ir-narrow] After a join, a variable reads as the join of its
// types on the paths that reach it, and the IR reads it from its storage, not
// from a narrowing one path made. Each program takes every path. The unsound
// forms (an `Int` read where a path left a `Str`) are refused at compile time
// (`salvo-core`'s `tests/check/flow/path_joins.sv`); these are the sound
// versions, with an explicit test where an arm is needed.

//--- a_narrowing_one_path_made_is_tested_again
fn show(v: Int | Str) [] -> Str {
    when v {
        is Int v_int { return "int ${v_int + 1}" }
        is Str v_str { return "str ${v_str}" }
    }
}

fn after_an_if(x: Int | Str, c: Bool) [Console] -> None {
    let v = x
    if c {
        if v !is Int {
            println("left")
            return
        }
    }
    println(show(v))
    if v is Int v_int2 {
        println("${v_int2 + 1}")
    }
}

fn after_a_while(x: Int | Str, n: Int) [Console] -> None {
    let v = x
    let k = 0
    while k < n {
        k++
        if v !is Int {
            println("left")
            return
        }
    }
    println(show(v))
}

fn after_a_for_else(x: Int | Str, xs: List<Int>) [Console] -> None => xs {
    let v = x
    for _e in xs {
        let _k = 1
    } else {
        if v !is Int {
            println("left")
            return
        }
    }
    println(show(v))
}

fn main() [use] -> None {
    use StdConsole()
    after_an_if("s", false)
    after_an_if(1, true)
    after_an_if("s", true)
    after_a_while("s", 0)
    after_a_while(2, 3)
    after_a_while("s", 3)
    after_a_for_else("s", List(1))
    after_a_for_else(3, List<Int>())
    after_a_for_else("s", List<Int>())
}

type IntOrStr = Int | Str
//= stdout
//= str s
//= int 2
//= 2
//= left
//= str s
//= int 3
//= left
//= str s
//= int 4
//= left

// Two paths narrow to different arms: the join is the union of the two in
// the declared order, read from storage and passed where that union is
// expected.
//--- two_paths_two_arms
fn show(v: Int | Bool) [] -> Str {
    when v {
        is Int v_int { return "int ${v_int}" }
        is Bool v_bool { return "bool ${v_bool}" }
    }
}

fn pick(x: Int | Str | Bool, c: Bool) [Console] -> None {
    let v = x
    if c {
        if v !is Bool {
            println("not a bool")
            return
        }
    } else {
        if v !is Int {
            println("not an int")
            return
        }
    }
    println(show(v))
}

fn chain(x: Int | Str | Bool) [Console] -> None {
    let v = x
    when v {
        is Str { println("a str") }
        is Bool { println("a bool") }
        is Int { return }
    }
    let w: Str | Bool = v
    when w {
        is Str w_str { println("str ${w_str}") }
        is Bool w_bool { println("bool ${w_bool}") }
    }
}

fn main() [use] -> None {
    use StdConsole()
    pick(true, true)
    pick(1, false)
    pick("s", true)
    pick("s", false)
    chain("x")
    chain(false)
    chain(3)
}

type AnyIntStrBool = Int | Str | Bool
//= stdout
//= bool true
//= int 1
//= not a bool
//= not an int
//= a str
//= str x
//= a bool
//= bool false

// The loop head joins the entry with the back edge: the body tests the arm
// again on every turn, including the first, where the entry's arm holds.
//--- the_head_of_a_loop
fn walk(x: Int | Str, n: Int) [Console] -> None {
    let v = x
    let k = 0
    while k < n {
        when v {
            is Int v_int { println("int ${v_int}") }
            is Str v_str { println("str ${v_str}") }
        }
        k++
        if v is Str {
            v = k
        }
    }
}

fn main() [use] -> None {
    use StdConsole()
    walk("a", 3)
    walk(7, 2)
}

type IntOrStr = Int | Str
//= stdout
//= str a
//= int 1
//= int 1
//= int 7
//= int 7

// A throw lands just after its `try`, so a guard that throws narrows nothing
// past it: what follows tests the arm again.
//--- a_throw_is_a_path_out_of_its_try
import std/throw/

fn after_a_try(x: Int | Str) [Console] -> None {
    let v = x
    let r = try {
        if v !is Int {
            throw("not an int")
        }
        let Int v_int2 = v
        v_int2 + 1
    }
    when r {
        is Ok r_ok { println("ok ${r_ok}") }
        is Err r_err { println("thrown ${r_err}") }
    }
    when v {
        is Int v_int { println("int ${v_int}") }
        is Str v_str { println("str ${v_str}") }
    }
}

fn main() [use] -> None {
    use StdConsole()
    after_a_try(1)
    after_a_try("s")
}

type IntOrStr = Int | Str
//= stdout
//= ok 2
//= int 1
//= thrown not an int
//= str s

// A call through a fn value throws after its arguments run: a write in an
// argument is on the throw's path, so after the `try` the variable is what
// that write left.
//--- a_throw_after_the_arguments
import std/throw/

fn checked(n: Int) [Throw<Str>] -> Int {
    if n > 1 {
        throw("too big")
    }
    return n
}

fn call(x: Int | Str, n: Int, g: (n: Int) [Throw<Str>] -> Int) [Console] -> None => g {
    let v = x
    if v !is Int {
        return
    }
    let _r = try {
        let _m = g({
            v = "written"
            n
        })
        return
    }
    println("thrown, ${v}")
}

fn main() [use] -> None {
    use StdConsole()
    call(1, 2, checked)
    call(1, 0, checked)
}

type IntOrStr = Int | Str
//= stdout
//= thrown, written
