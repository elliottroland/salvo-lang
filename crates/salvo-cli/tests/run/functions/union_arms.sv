// [call-union-arms] A call, an operator or a field read on a union operand
// that no callee takes whole runs on whichever arm the operand is, with that
// arm's own overload (or field): a switch with one arm per union arm, the
// results joined, the same on both backends.
//
// Compile-and-run data ([test-run-data]).

//--- calls_operators_and_fields_over_a_union
struct A { x: Int }
struct B { x: Str }

linear struct Ticket { id: Int }
linear struct Pass { code: Str }

struct P canbe Mut { items: Mut List<Int> }
struct Q canbe Mut { items: Mut List<Int> }

fn f(a: A) [] -> Int {
    return a.x * 10
}

fn f(b: B) [] -> Str {
    return "b:${b.x}"
}

fn add(n: Int, a: A) [] -> Int {
    return n + a.x
}

fn add(n: Int, b: B) [] -> Str {
    return "${n}${b.x}"
}

fn twice(n: Int) [] -> Int {
    return n * 2
}

fn twice(s: Str) [] -> Str {
    return "${s}${s}"
}

// The arms treat the operand differently: each overload consumes its own.
fn spend(t: Ticket) [] -> Int
=> !t {
    return t.id
}

fn spend(p: Pass) [] -> Int
=> !p {
    return p.code.size()
}

fn note(a: A) [Console] -> None {
    println("note A ${a.x}")
}

fn note(b: B) [Console] -> None {
    println("note B ${b.x}")
}

fn grow(xs: Mut List<Int>) [] -> None {
    xs.add(1)
}

fn bump(p: Mut P) [] -> None {
    p.items.add(2)
}

fn bump(q: Mut Q) [] -> None {
    q.items.add(3)
}

fn pick(n: Int) [] -> A | B {
    if n > 0 {
        return A { x: n }
    }
    return B { x: "s" }
}

fn ticket(n: Int) [] -> Ticket | Pass {
    if n > 0 {
        return Ticket { id: n }
    }
    return Pass { code: "abc" }
}

fn shown(v: Int | Str | Long) [] -> Str {
    return when v {
        is Int { "int ${v}" }
        is Str { "str ${v}" }
        is Long { "long ${v}" }
    }
}

fn maybe(v: Int | Str | None) [] -> Str {
    return when v {
        is Int { "int ${v}" }
        is Str { "str ${v}" }
        is None { "nothing" }
    }
}

fn main() [use] {
    use StdConsole()
    for n in range(0, 2) {
        let u = pick(n)
        // A call, a dot call, a union operand after a name.
        println("${shown((f(u) over *) ::)} ${shown((u.f() over *) ::)} ${shown((add(7, u) over *) ::)}")
        // A receiver that is not a place, evaluated once.
        println(shown((pick(n).f() over *) ::))
        // A field read on each arm, and a call on it.
        println("${shown(u.x ::)} ${shown((twice(u.x) over *) ::)}")
        // An effectful overload per arm, as a statement.
        u.note() over *
        // A linear operand, consumed once by whichever overload runs.
        println("spent ${spend(ticket(n)) over *}")
        // Operators are the calls they name.
        let l: Int | Long = if n > 0 { 2 } else { 2L }
        println("${shown(l + 1 ::)} ${shown(-l ::)}")
        // A safe pipe's right side, over the kept arms.
        let o: A | B | None = if n > 0 { A { x: 4 } } else { None }
        println(maybe(o ?> f(_)))
    }
    // A `Mut` handle read off each arm is mutated through.
    let m: Mut P | Mut Q = Mut Q { items: Mut List<Int>() }
    grow(m.items)
    m.items.add(5)
    m.bump() over *
    when m {
        is P { println("p ${m.items.size()}") }
        is Q { println("q ${m.items.size()}") }
    }
}
//= stdout
//= str b:s str b:s str 7s
//= str b:s
//= str s str ss
//= note B s
//= spent 3
//= long 3 long -2
//= nothing
//= int 10 int 10 int 8
//= int 10
//= int 1 int 2
//= note A 1
//= spent 1
//= int 3 int -2
//= int 40
//= q 3
