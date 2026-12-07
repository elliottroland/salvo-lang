// [flow-join] [loop-do] Loops whose narrowings travel down a chain of copies:
// the checker walks each body until its head stops changing, so every read
// is typed for every turn, and both backends run what it accepts.

//--- a_chain_of_copies_in_each_kind_of_loop
// The repro's shape, with the read the third turn breaks tested: a chain of
// three links in a `while`, four in a `do`, three in a `for`.
fn step(n: Int) -> Int | Str {
    if n > 0 {
        return "s${n}"
    }
    return n + 10
}

fn chain3(x: Int | Str, n: Int) [Console] -> None {
    let a = x
    let b = x
    let c = x
    if a !is Int || b !is Int || c !is Int {
        return
    }
    let t = 0
    let k = 0
    while k < n {
        when c {
            is Int { t = t + c }
            is Str { println("chain3 turn ${k}: ${c}") }
        }
        c = copy(b)
        b = copy(a)
        a = step(k)
        k++
    }
    println("chain3 t = ${t}")
}

fn chain4(x: Int | Str, n: Int) [Console] -> None {
    let a = x
    let b = x
    let c = x
    let d = x
    if a !is Int || b !is Int || c !is Int || d !is Int {
        return
    }
    let t = 0
    let k = 0
    do {
        if d is Int {
            t = t + d
        } else {
            println("chain4 turn ${k}: ${d}")
        }
        d = copy(c)
        c = copy(b)
        b = copy(a)
        a = step(k)
        k++
    } while k < n
    println("chain4 t = ${t}")
}

fn chain_for(x: Int | Str) [Console] -> None {
    let a = x
    let b = x
    let c = x
    if a !is Int || b !is Int || c !is Int {
        return
    }
    let t = 0
    for k in List(0, 1, 2, 3, 4) {
        if c is Str {
            println("for turn ${k}: ${c}")
        } else {
            t = t + c
        }
        c = copy(b)
        b = copy(a)
        a = step(k)
    }
    println("for t = ${t}")
}

fn main() [use] -> None {
    use StdConsole()
    chain3(1 ::, 6)
    chain4(2 ::, 7)
    chain_for(3 ::)
}

type IntOrStr = Int | Str
//= stdout
//= chain3 turn 4: s1
//= chain3 turn 5: s2
//= chain3 t = 13
//= chain4 turn 5: s1
//= chain4 turn 6: s2
//= chain4 t = 18
//= for turn 4: s1
//= for t = 19

//--- a_chain_in_a_stamped_loop_and_across_an_outer_loop
// A comptime copy's loop is walked the same way (one loop per field), and an
// inner loop is walked to its own fixpoint on every walk of the outer one.
fn step(n: Int) [] -> Int | Str {
    if n > 0 {
        return "s${n}"
    }
    return n + 10
}

fn start(n: Int) [] -> Int | Str {
    return n
}

struct Pair {
    left: Int,
    right: Int

    fn chained(p: Pair) -> Int by chained
}

comptime fn chained<T is Struct>(p: T) -> Int {
    let total = 0
    [for field in T.fields] {
        let a = start@main(p.[field])
        let b = start@main(p.[field])
        let c = start@main(p.[field])
        if a is Int && b is Int && c is Int {
            let k = 0
            while k < 5 {
                if c is Int {
                    total = total + c
                }
                c = copy@basic(b)
                b = copy@basic(a)
                a = step@main(k)
                k++
            }
        }
    }
    return total
}

fn nested(x: Int | Str, n: Int) [Console] -> None {
    let a = x
    let b = x
    let c = x
    if a !is Int || b !is Int || c !is Int {
        return
    }
    let t = 0
    let k = 0
    while k < n {
        let j = 0
        while j < 2 {
            when c {
                is Int i { t = t + i }
                is Str s { println("nested ${k}.${j}: ${s}") }
            }
            j++
        }
        c = copy(b)
        b = copy(a)
        a = step(k)
        k++
    }
    println("nested t = ${t}")
}

fn main() [use] -> None {
    use StdConsole()
    println("chained ${chained(Pair { left: 1, right: 2 })}")
    nested(1 ::, 5)
}

type IntOrStr = Int | Str
//= stdout
//= chained 29
//= nested 4.0: s1
//= nested 4.1: s1
//= nested t = 26
