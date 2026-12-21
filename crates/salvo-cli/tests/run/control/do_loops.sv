// `do` loops [loop-do]: the body runs once before the condition is first
// tested; `continue` goes to the condition, `break` leaves. Kotlin writes its
// own `do … while`, Rust the IR's flag loop.

//--- do_loops_run_their_body_first

struct Parsing(r) canbe Mut {
    str: Str in r
    pos: Idx(str) Int
}

fn step(n: Int) -> Int | Str {
    if n > 2 {
        return "done"
    }
    return n
}

// A condition false from the start still runs the body once.
fn just_once(n: Int) [Console] -> None {
    let i = n
    do {
        println("once ${i}")
        i++
    } while i < 0
}

// `continue` reaches the condition: a body that always continues still ends.
fn skips(n: Int) [Console] -> None {
    let i = 0
    let seen = 0
    do {
        i++
        if i % 2 == 0 {
            continue
        }
        seen++
    } while i < n
    println("skips ${i} ${seen}")
}

fn breaks(n: Int) [Console] -> None {
    let i = 0
    do {
        i++
        if i == 3 {
            break
        }
    } while i < n
    println("breaks ${i}")
}

fn nested(n: Int) [Console] -> None {
    let i = 0
    let pairs = 0
    do {
        let j = 0
        do {
            pairs++
            j++
        } while j < i
        i++
    } while i < n
    println("nested ${pairs}")
}

// The terminal form, at the end of the block: the rest is the body.
fn countdown(n: Int) [Console] -> None {
    let k = n
    do ... while k > 0
    println("down ${k}")
    k--
}

// The demo's shape: the index claimed on entry, stepped and tested again.
fn digits(parsing: Mut Parsing(?r)) [Console] -> None => parsing: Mut {
    let { str, pos } = parsing
    let out = Mut Str()
    do {
        out.append_char(char_at(str, pos))
    } while ++pos is Idx(str)
    println("digits ${out}")
}

// A narrowing the body reads, made again each turn.
fn walk(x: Int | Str) [Console] -> None {
    let v = x
    if v !is Int {
        return
    }
    do {
        let Int v_int = v
        println("walk ${v_int}")
        v = step(v_int + 1)
    } while v is Int
    let Str v_str = v
    println("walk ended at ${v_str}")
}

// The body declares a local spelled like a name the condition reads (the
// narrowing `v~3`, spelled `v_3`): the condition still reads the program's
// own. (The body does not read `v_3`: there a fresh name spelled like the
// program's is an open defect, ROADMAP.)
fn shadowing(x: Int | Str, n: Int) [Console] -> None {
    let v = x
    if v !is Int {
        return
    }
    let v_3 = n
    do {
        let Int v_int2 = v
        println("shadow ${v_int2}")
    } while --v_3 > 0
}

fn main() [use] -> None {
    use StdConsole()
    just_once(5)
    skips(5)
    breaks(10)
    nested(3)
    countdown(2)
    let text = "123"
    let p = Mut Parsing { str: text, pos: 0 as! Idx(text) }
    digits(p)
    walk(1)
    shadowing(10, 2)
}

type IntOrStr = Int | Str
//= stdout
//= once 5
//= skips 5 3
//= breaks 3
//= nested 4
//= down 2
//= down 1
//= digits 123
//= walk 1
//= walk 2
//= walk ended at done
//= shadow 10
//= shadow 10
