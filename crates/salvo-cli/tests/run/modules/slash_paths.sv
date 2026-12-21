// [path-slash] Module paths with `/`, the leading `/` and the receiver form,
// compiled and run on every backend: they mean what the `@module` selector and
// the `.` import meant.

//--- a_function_through_its_module
import a/
import b/

fn twice(f: (Int) -> Int, n: Int) -> Int {
    return f(f(n))
}

fn main() [use] -> None {
    use StdConsole()
    println("${a/tally(3)} ${b/tally(3)}")
    println("${twice(a/step, 1)} ${twice(b/step, 1)}")
    println("${3.(a/tally)()}")
    println("${14 / 2} ${14/2}")
}
// FILE: a.sv
export fn tally(n: Int) -> Int {
    return n + 1
}
export fn step(n: Int) -> Int {
    return n + 1
}
// FILE: b.sv
export fn tally(n: Int) -> Int {
    return n * 10
}
export fn step(n: Int) -> Int {
    return n * 2
}
//= stdout
//= 4 30
//= 3 4
//= 4
//= 7 7

//--- the_leading_slash_names_the_modules_own_top_level
fn by_len(a: Str, b: Str) [] -> Int => a, b {
    return size(b) - size(a)
}

namespace Person {
    fn by_len(a: Str, b: Str) [] -> Int => a, b {
        return size(a) - size(b)
    }
}

fn smaller(a: Str, b: Str, cmp: (Str, Str) -> Int) -> Str => !a, !b {
    if cmp(a, b) < 0 {
        return a
    }
    return b
}

fn main() [use] -> None {
    use StdConsole()
    println(smaller("fig", "banana", /by_len))
    println(smaller("fig", "banana", /Person.by_len))
    println("${/by_len("a", "bb")} ${/Person.by_len("a", "bb")}")
}
//= stdout
//= banana
//= fig
//= 1 -1

//--- a_qualified_function_after_a_receiver
effect Net {
    fn close(socket: Int) -> Str
}

handler Loopback() for Net {
    fn close(socket: Int) -> Str {
        return "closed ${socket}"
    }
}

namespace Box {
    fn pick(xs: List<Int>, i: Int) -> Int {
        return size(xs) * 100 + i
    }
}

fn main() [use] -> None {
    use StdConsole()
    use Loopback()
    let n = 7
    println(n.(Net.close)())
    println(Net.close(n))
    println(List(1, 2, 3).(Box.pick)(1))
}
//= stdout
//= closed 7
//= closed 7
//= 301
