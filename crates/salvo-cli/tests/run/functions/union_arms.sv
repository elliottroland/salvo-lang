// [union-refusal] A call carved with `over` runs on whichever arm the
// operand is, with that arm's own overload: a branch per union arm, the
// results joined, the same on both backends. An operator, a field read and a
// `?>` link are narrowed with `when`, which reads the same on each arm.
//
// Compile-and-run data ([test-run-data]).

//--- calls_operators_and_fields_over_a_union
struct A { x: Int }
struct B { x: Str }

linear struct Ticket { id: Int }
linear struct Pass { code: Str }

struct P canbe Mut { items: Mut List<Int> }
struct Q canbe Mut { items: Mut List<Int> }

fn A.f(a: A) [] -> Int {
    return a.x * 10
}

fn B.f(b: B) [] -> Str {
    return "b:${b.x}"
}

fn A.add(n: Int, a: A) [] -> Int {
    return n + a.x
}

fn B.add(n: Int, b: B) [] -> Str {
    return "${n}${b.x}"
}

fn Int.twice(n: Int) [] -> Int {
    return n * 2
}

fn Str.twice(s: Str) [] -> Str {
    return "${s}${s}"
}

// The arms treat the operand differently: each overload consumes its own.
fn Ticket.spend(t: Ticket) [] -> Int
=> !t {
    return t.id
}

fn Pass.spend(p: Pass) [] -> Int
=> !p {
    return p.code.size()
}

fn A.note(a: A) [Console] -> None {
    println("note A ${a.x}")
}

fn B.note(b: B) [Console] -> None {
    println("note B ${b.x}")
}

fn grow(xs: Mut List<Int>) [] -> None {
    xs.add(1)
}

fn P.extend(p: Mut P) [] -> None {
    grow(p.items)
    p.items.add(5)
}

fn Q.extend(q: Mut Q) [] -> None {
    grow(q.items)
    q.items.add(5)
}

fn P.bump(p: Mut P) [] -> None {
    p.items.add(2)
}

fn Q.bump(q: Mut Q) [] -> None {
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
        is Int v_int { "int ${v_int}" }
        is Str v_str { "str ${v_str}" }
        is Long v_long { "long ${v_long}" }
    }
}

fn maybe(v: Int | Str | None) [] -> Str {
    return when v {
        is Int v_int2 { "int ${v_int2}" }
        is Str v_str2 { "str ${v_str2}" }
        is None { "nothing" }
    }
}

fn main() [use] {
    use StdConsole()
    for n in range(0, 2) {
        let u = pick(n)
        // A call, a dot call, a union operand after a name.
        println("${shown((f(u) over *))} ${shown((u.f() over *))} ${shown((add(7, u) over *))}")
        // A receiver that is not a place, evaluated once.
        println(shown((pick(n).f() over *)))
        // A field read on each arm, and a call on it.
        let ux = when u {
            is A u_a { u_a.x }
            is B u_b { u_b.x }
        }
        println("${shown(ux ::)} ${shown((twice(ux) over *))}")
        // An effectful overload per arm, as a statement.
        u.note() over *
        // A linear operand, consumed once by whichever overload runs.
        println("spent ${spend(ticket(n)) over *}")
        // Operators are the calls they name, narrowed to each arm.
        let l: Number.(Int | Long) = if n > 0 { 2 } else { 2L }
        let plus1: AnyIntStrLong = when l {
            is Int l_int { l_int + 1 }
            is Long l_long { l_long + 1 }
        }
        let negated: AnyIntStrLong = when l {
            is Int l_int2 { -l_int2 }
            is Long l_long2 { -l_long2 }
        }
        println("${shown(plus1 ::)} ${shown(negated ::)}")
        // A call on each kept arm of an optional.
        let o: A | B | None = if n > 0 { A { x: 4 } } else { None }
        println(maybe(when o {
            is A o_a { f(o_a) }
            is B o_b { f(o_b) }
            is None { None }
        }))
    }
    // A `Mut` handle of each arm is mutated through.
    let m: MPQ = Mut Q { items: Mut List<Int>() }
    m.extend() over *
    m.bump() over *
    when m {
        is P m_p { println("p ${m_p.items.size()}") }
        is Q m_q { println("q ${m_q.items.size()}") }
    }
}

type AOrB = A | B
type TicketOrPass = Ticket | Pass
type AnyIntStrLong = Int | Str | Long

type POrQ = P | Q
type MPQ = Mut P | Mut Q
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
