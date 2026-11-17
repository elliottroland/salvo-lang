// [proj-type] [proj-local] [rs-proj-owner] A read-only projection is a value
// of its type a program cannot tell from a copy, so an owned value stands
// wherever one does, stored as well as passed: a pick falls back to one, a
// projection local is assigned one, and a result union answers one in an
// owned arm. On Rust the owned value gets an owner that lives as long as the
// binding, assigned on the path that makes it.

//--- a_pick_falls_back_to_an_owned_value
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn main() [use] {
    use StdConsole()
    let xs = List("ada", "bo")
    let name = get(xs, 1) ?: "anonymous"
    let missing = get(xs, 5) ?: "anonymous"
    println("${name} ${missing}")
    let computed = get(xs, 7) ?: label(size(xs))
    println(computed)
    let text = "hello"
    let part = substr(text, 1, 3) ?: ""
    let none = substr(text, 4, 9) ?: label(size(text))
    println("${part} ${none} [${substr(text, 9, 2) ?: ""}]")
    let c = size(xs) > 1
    let joined = if c { label(3) } else { get(xs, 0) ?: unreachable!() }
    println(joined)
    let i = 0
    while i < 3 {
        let e = get(xs, i) ?: label(i)
        println(e)
        i = i + 1
    }
}
//= stdout
//= bo anonymous
//= #2
//= el #5 []
//= #3
//= ada
//= bo
//= #2

//--- a_projection_local_is_assigned_an_owned_value
fn up(s: Str) [] -> Str? {
    if size(s) > 1 {
        return copy(substr(s, 1, size(s)))
    }
    return None
}

fn walk_list(xs: List<Str>) [] -> Int => xs {
    let k = get(xs, 0)
    let n = 0
    while k !is None {
        let here = copy(k)
        n = n + 1
        k = up(here)
    }
    return n
}

fn main() [use] {
    use StdConsole()
    let xs = List("xyz", "b")
    println(walk_list(xs))
    let k = get(xs, 1) ?: unreachable!()
    println(k)
    k = "now owned"
    println(k)
    let v: proj(xs) Str = "literal"
    println(v)
}
//= stdout
//= 3
//= b
//= now owned
//= literal

//--- a_result_union_answers_an_owned_arm
fn first_or_size(s: Str, n: Int) [] -> proj(s) Str | Int => s {
    if n > 0 {
        return n
    }
    return s
}

fn show(r: Str | Int) [Console] -> None {
    if r is Int {
        println("int ${r}")
    } else {
        println("str ${r}")
    }
}

fn main() [use] {
    use StdConsole()
    let word = "word"
    show(first_or_size(word, 3))
    show(first_or_size(word, 0))
}
//= stdout
//= int 3
//= str word
