// [proj-local] A local bound to a field it can never own (of a kept
// parameter, of a projection) is a projection of the field's root: Rust
// binds a borrow of the field, copying nothing, and a local bound to a
// `Mut` field is a writable view of it, the place itself.

//--- a_field_bound_to_a_local_is_a_view_of_its_root
struct Order { id: Int, customer: Str, lines: List<Str>, note: Str? = None }

fn note_of(o: Order) -> (Str in o)? {
    let n = o.note
    return n
}

fn name_of(o: Order) -> Str in o {
    let who = o.customer
    return who
}

fn longest_line(o: Order) -> Int {
    let ls = o.lines
    let best = 0
    for l in ls {
        if size(l) > best {
            best = size(l)
        }
    }
    return best
}

fn first_customer(os: List<Order>) -> Str in os {
    let o = get(os, 0) ?: unreachable!()
    let who = o.customer
    return who
}

fn main() [use] -> None {
    use StdConsole()
    let o = Order { id: 1, customer: "Ann", lines: List("ab", "abcd") }
    println(name_of(o))
    println(note_of(o) ?: "no note")
    println("${longest_line(o)}")
    let os = List(o, Order { id: 2, customer: "Bo", lines: List() })
    println(first_customer(os))
}
//= stdout
//= Ann
//= no note
//= 4
//= Ann

//--- a_local_bound_to_a_mut_field_writes_the_field
struct Player canbe Mut { hp: Int }
struct Team { p: Mut Player, name: Str }

fn heal(t: Team) [Console] -> None {
    let q = t.p
    q.hp = 3
    println("${t.p.hp}")
    q.hp = q.hp + 1
    println("${q.hp}")
}

fn main() [use] -> None {
    use StdConsole()
    let t = Team { p: Mut Player { hp: 1 }, name: "t" }
    heal(t)
    println("${t.p.hp}")
}
//= stdout
//= 3
//= 4
//= 4

//--- field_views_lent_captured_reassigned_and_indexed
struct Player canbe Mut { hp: Int, name: Str }
struct Team { p: Mut Player, name: Str, pair: (Str, Int) }
struct Job { run: () -> Int }

fn first_hp(team: Array<Mut Player>) [Console] -> None {
    let h = team[0]
    h.hp = 5
    println("${team[0].hp}")
}

fn read_in_a_lambda(t: Team) [Console] -> None {
    let q = t.p
    let g = () -> q.hp
    println("${g()}")
}

fn kept(t: Team) -> Job {
    let n = t.name
    return Job { run: () -> size(n) }
}

fn rebound(t: Team, d: Str) [Console] -> None {
    let n = t.name
    println(n)
    n = d
    println(n)
    n = "lit"
    println(n)
}

fn first_of(t: Team) -> Str in t {
    let s = t.pair.0
    return s
}

fn heal(p: Mut Player) -> None {
    p.hp = 50
}

fn lent(t: Team) [Console] -> None {
    let q = t.p
    heal(q)
    println("${t.p.hp}")
}

fn in_a_loop(t: Team) [Console] -> None {
    let q = t.p
    for i in List(1, 2, 3) {
        q.hp = q.hp + i
    }
    println("${t.p.hp}")
}

fn main() [use] -> None {
    use StdConsole()
    first_hp(array_of(Mut Player { hp: 1, name: "a" }))
    let t = Team { p: Mut Player { hp: 2, name: "b" }, name: "team", pair: ("x", 1) }
    read_in_a_lambda(t)
    println("${kept(t).run()}")
    rebound(t, "other")
    println(first_of(t))
    lent(t)
    in_a_loop(t)
}
//= stdout
//= 5
//= 2
//= 4
//= team
//= other
//= lit
//= x
//= 50
//= 56
