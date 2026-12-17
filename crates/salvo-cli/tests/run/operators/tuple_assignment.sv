// [assign-tuple] A tuple of places is an assignment target: the right side
// is evaluated first, into a temporary, and then each place is written from
// its element, so a swap needs no temporary of its own and a struct whose
// field claims a sibling can have both rewritten at once.
//
// Compile-and-run data ([test-run-data]).

//--- swaps
fn main() [use] -> None {
    use StdConsole()
    let a = 1
    let b = 2
    (a, b) = (b, a)
    let s = "left"
    let t = "right"
    (s, t) = (t, s)
    println("${a} ${b} ${s} ${t}")
    (a, b, s) = (b, a + b, "${s}!")
    println("${a} ${b} ${s}")
}
//= stdout
//= 2 1 right left
//= 1 3 right!

//--- a_claimed_pair_rewritten
struct Cursor(r) canbe Mut {
    str: Str in r
    pos: Idx(str) Int
}

fn main() [use] -> None {
    use StdConsole()
    let first = "abc"
    let second = "xyz"
    let c = Mut Cursor { str: first, pos: 2 as! Idx(first) }
    println("${c.str.char_at(c.pos)}")
    (c.str, c.pos) = (second, 0 as! Idx(second))
    println("${c.str.char_at(c.pos)}")
    c.(str, pos) = (first, 1 as! Idx(first))
    println("${c.str.char_at(c.pos)}")
}
//= stdout
//= c
//= x
//= b

//--- from_a_call
struct P canbe Mut {
    n: Int
    name: Str
}

fn pair(k: Int) -> (Int, Str) {
    return (k * 10, "p${k}")
}

fn main() [use] -> None {
    use StdConsole()
    let p = Mut P { n: 0, name: "" }
    (p.n, p.name) = pair(4)
    println("${p.n} ${p.name}")
    p.(n, name) = pair(5)
    println("${p.n} ${p.name}")
    let xs = array_of(1, 2, 3)
    let i = 0
    let n = 0
    (xs[i], n) = (xs[2], xs[i])
    println("${xs[0]} ${xs[1]} ${xs[2]} ${n}")
    let o: Int? = None
    let k = 0
    (o, k) = (7, 8)
    if o is Int {
        println("${o + k}")
    }
    ((k, n), _) = ((1, 2), "unused")
    println("${k} ${n}")
}
//= stdout
//= 40 p4
//= 50 p5
//= 3 2 3 1
//= 15
//= 1 2

//--- a_narrowed_local_and_a_field_swap
// A write to a narrowed local writes the local, read after the branch; two
// fields holding strings swap.
struct Names canbe Mut {
    first: Str
    last: Str
}

fn main() [use] -> None {
    use StdConsole()
    let o: Int? = 10
    let k = 0
    if o is Int o_int {
        (o, k) = (o_int + 1, 2)
    }
    if o is Int o_int2 {
        println("${o_int2} ${k}")
    }
    let n = Mut Names { first: "ada", last: "lovelace" }
    (n.first, n.last) = (n.last, n.first)
    n.(first, last) = (n.last, "${n.first}!")
    println("${n.first} ${n.last}")
}
//= stdout
//= 11 2
//= ada lovelace!

//--- state_and_iter_fn_locals
// A handler's state fields and an `iter fn`'s state locals are places too.
effect Tally {
    fn add(n: Int) -> None => !n
    fn read() -> Str
}

handler Summing() for Tally {
    state {
        count: Int = 0
        last: Str = ""
    }

    fn add(n: Int) -> None {
        (count, last) = (count + n, "added ${n}")
    }

    fn read() -> Str {
        return "${count} ${last}"
    }
}

struct Fib {
    limit: Int
}

iter fn iter(f: Fib) -> Int {
    state FibIter {
        a = 0
        b = 1
    }
    if a > f.limit {
        return None
    }
    let v = copy(a)
    (a, b) = (b, a + b)
    return v
}

fn main() [use] -> None {
    use StdConsole()
    use Summing()
    add(2)
    add(3)
    println(read())
    let out = ""
    let fib = Fib { limit: 20 }
    for n in fib {
        out = "${out}${n} "
    }
    println(out)
}
//= stdout
//= 5 added 3
//= 0 1 1 2 3 5 8 13 

//--- elements_into_unions_and_one_element_twice
// An element of a right side that is not written out (a call's result, a
// tuple local) is converted to its place's type: an optional and a union
// place. Two subscripts that turn out to name one element are written in
// order, so the element keeps the later value.
fn pair(k: Int) -> (Int, Str) {
    return (k, "s${k}")
}

fn show(o: Int?, u: Int | Str) [use] -> None {
    use StdConsole()
    let n = o ?: 0
    when u {
        is Int u_int { println("${n} int ${u_int}") }
        is Str u_str { println("${n} str ${u_str}") }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let o: Int? = None
    let u: Int | Str = 0
    (o, u) = pair(1)
    show(o, u)
    let t = pair(2)
    (o, u) = t
    show(o, u)
    let xs = array_of(0, 0)
    let i = 1
    let j = 1
    (xs[i], xs[j]) = (5, 6)
    println("${xs[0]} ${xs[1]}")
}

type IntOrStr = Int | Str
//= stdout
//= 1 str s1
//= 2 str s2
//= 0 6

//--- fields_take_converted_elements
// The conversion of an element into its place's type, for field places in
// both forms.
struct S canbe Mut {
    o: Int?
    u: Int | Str
}

fn pair(k: Int) -> (Int, Str) {
    return (k, "s${k}")
}

fn show(s: S) [use] -> None => s {
    use StdConsole()
    let n = s.o ?: 0
    let u = s.u
    when u {
        is Int u_int { println("${n} int ${u_int}") }
        is Str u_str { println("${n} str ${u_str}") }
    }
}

fn main() [use] -> None {
    let s = Mut S { o: None, u: 0 }
    (s.o, s.u) = pair(3)
    show(s)
    s.(o, u) = pair(4)
    show(s)
}

type IntOrStr = Int | Str
//= stdout
//= 3 str s3
//= 4 str s4
