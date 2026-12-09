// [rs-pick-handle] [proj-handle] An element taken with `?:` from a `Mut`
// list is a handle, as one taken with `get` and tested with `is`: reads of
// the list beside it (a `size`, a second pick) and writes through it both
// run. On Rust the element is a position resolved at each use, or a shared
// borrow where it is lent for reading.

//--- a_picked_element_read_after_the_list_is_read
struct P canbe Mut { name: Str, hp: Int }

fn hp_of(p: P) -> Int {
    return p.hp
}

fn hp_plus_size(squad: Mut List<Mut P>) -> Int => squad: Mut {
    let p = get(squad, 0) ?: return 0
    let n = size(squad)
    return p.hp + n
}

fn trapped(squad: Mut List<Mut P>) -> Int => squad: Mut {
    let p = get(squad, 1) ?: unreachable!()
    let n = size(squad)
    return p.hp + n
}

fn defaulted(squad: Mut List<Mut P>, i: Int) -> Int => squad: Mut {
    let d = Mut P { name: "d", hp: 50 }
    let p = get(squad, i) ?: d
    let n = size(squad)
    let h = hp_of(p) over *
    return h + n
}

fn chained(squad: Mut List<Mut P>, i: Int) -> Int => squad: Mut {
    let p = get(squad, i) ?: get(squad, 0) ?: return 0
    let n = size(squad)
    return p.hp + n
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut P { name: "a", hp: 3 }, Mut P { name: "b", hp: 4 })
    println(hp_plus_size(squad))
    println(hp_plus_size(Mut List<Mut P>()))
    println(trapped(squad))
    println(defaulted(squad, 0))
    println(defaulted(squad, 5))
    println(chained(squad, 1))
    println(chained(squad, 7))
    println(chained(Mut List<Mut P>(), 7))
}
//= stdout
//= 5
//= 0
//= 6
//= 5
//= 52
//= 6
//= 5
//= 0

//--- a_picked_element_written_through_around_a_read_of_its_list
struct P canbe Mut { name: Str, hp: Int }

fn write(squad: Mut List<Mut P>) [Console] -> None => squad: Mut {
    let p = get(squad, 0) ?: return
    p.hp = 3
    println(size(squad))
    p.hp = 4
}

fn heal(p: Mut P) -> None => p: Mut {
    p.hp = p.hp + 100
}

fn lend(squad: Mut List<Mut P>) [Console] -> None => squad: Mut {
    let p = get(squad, 1) ?: return
    heal(p)
    println(size(squad))
    heal(p)
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut P { name: "a", hp: 1 }, Mut P { name: "b", hp: 2 })
    write(squad)
    lend(squad)
    write(Mut List<Mut P>())
    for p in squad { println("${p.name} ${p.hp}") }
}
//= stdout
//= 2
//= 2
//= a 4
//= b 202

//--- picked_elements_in_a_loop
struct P canbe Mut { name: Str, hp: Int }

fn skip_missing(squad: Mut List<Mut P>) -> Int => squad: Mut {
    let t = 0
    for i in range(0, 4) {
        let p = get(squad, i) ?: continue
        let n = size(squad)
        t = t + p.hp + n
    }
    return t
}

fn bump_until_missing(squad: Mut List<Mut P>) [Console] -> None => squad: Mut {
    for i in range(0, 9) {
        let p = get(squad, i) ?: break
        p.hp = p.hp + 1
        println("${i} ${size(squad)} ${p.hp}")
    }
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut P { name: "a", hp: 3 }, Mut P { name: "b", hp: 5 })
    println(skip_missing(squad))
    bump_until_missing(squad)
}
//= stdout
//= 12
//= 0 2 4
//= 1 2 6

//--- two_picked_elements_lent_to_one_call
// [proj-generic-lend] Both picks are lent for reading, so both borrow the
// list at once.
struct P canbe Mut { name: Str, hp: Int }

fn eq(a: P, b: P) -> Bool => a, b {
    return a.hp == b.hp
}

fn same<T>(a: T, b: T, ?eq: (x: T, y: T) -> Bool) -> Bool => a, b {
    return eq(a, b)
}

fn both(hurt: Mut List<Mut P>) -> Bool => hurt: Mut {
    return same(get(hurt, 0) ?: return false, get(hurt, 1) ?: return false)
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut P { name: "a", hp: 3 }, Mut P { name: "b", hp: 3 }, Mut P { name: "c", hp: 9 })
    println(both(squad))
    println(both(Mut List(Mut P { name: "x", hp: 1 })))
    let hurt = filter(squad, (p) -> p.hp < 5)
    println(same(get(hurt, 0) ?: unreachable!(), get(hurt, 1) ?: unreachable!()))
}
//= stdout
//= true
//= false
//= true

//--- a_picked_element_of_a_list_of_positions_written_through
struct P canbe Mut { name: Str, hp: Int }

fn heal_first(squad: Mut List<Mut P>) [Console] -> None => squad: Mut {
    let hurt = filter(squad, (p) -> p.hp < 5)
    let x = get(hurt, 0) ?: return
    x.hp = 5
    println(size(hurt))
    x.hp = x.hp + 1
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut P { name: "a", hp: 9 }, Mut P { name: "b", hp: 2 }, Mut P { name: "c", hp: 1 })
    heal_first(squad)
    for p in squad { println("${p.name} ${p.hp}") }
}
//= stdout
//= 2
//= a 9
//= b 6
//= c 1

//--- a_picked_element_with_a_throw_or_in_a_lambda
// A `throw` is an escape too; inside a lambda, `return` leaves the lambda.
import std.throw

struct P canbe Mut { name: Str, hp: Int }

fn first_hp(squad: Mut List<Mut P>) [Throw<Str>] -> Int => squad: Mut {
    let p = get(squad, 0) ?: throw("empty")
    let n = size(squad)
    p.hp = p.hp + n
    return p.hp
}

fn bump_each(squad: Mut List<Mut P>) [Console] -> None => squad: Mut {
    let f = (i: Int) -> {
        let p = get(squad, i) ?: return
        p.hp = p.hp + 1
        println("${size(squad)} ${p.hp}")
    }
    f(0)
    f(9)
    f(1)
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut P { name: "a", hp: 3 }, Mut P { name: "b", hp: 5 })
    let r = try { first_hp(squad) }
    when r { is Ok { println("ok ${r :: -Ok}") } is Err { println("thrown ${r :: -Err}") } }
    let e = try { first_hp(Mut List<Mut P>()) }
    when e { is Ok { println("ok ${e :: -Ok}") } is Err { println("thrown ${e :: -Err}") } }
    bump_each(squad)
}
//= stdout
//= ok 5
//= thrown empty
//= 2 6
//= 2 6

//--- a_picked_element_inside_another_pick_is_found_once
// [rs-pick-handle] The inner pick is the outer one's container: its path is
// bound once, so its index is evaluated once.
struct P canbe Mut { name: Str, hp: Int }
struct Team canbe Mut { members: Mut List<Mut P> }

fn idx() [Console] -> Int {
    println("idx")
    return 0
}

fn second(teams: Mut List<Mut Team>) [Console] -> Int => teams: Mut {
    let p = get((get(teams, idx()) ?: return 0).members, 1) ?: return 0
    let n = size(teams)
    p.hp = p.hp + 1
    return p.hp + n
}

fn trapped(teams: Mut List<Mut Team>) [Console] -> Int => teams: Mut {
    let p = get((get(teams, idx()) ?: unreachable!()).members, 1) ?: unreachable!()
    p.hp = p.hp + 1
    return p.hp
}

fn main() [use] {
    use StdConsole()
    let teams = Mut List(Mut Team { members: Mut List(Mut P { name: "x", hp: 1 }, Mut P { name: "y", hp: 2 }) })
    println(second(teams))
    println(second(Mut List<Mut Team>()))
    println(trapped(teams))
}
//= stdout
//= idx
//= 4
//= idx
//= 0
//= idx
//= 4

//--- a_for_over_a_field_of_a_picked_element
struct P canbe Mut { name: Str, hp: Int }
struct Team canbe Mut { members: Mut List<Mut P> }

fn total(teams: Mut List<Mut Team>) -> Int => teams: Mut {
    let t = 0
    for x in (get(teams, 0) ?: return 0).members {
        t = t + x.hp
    }
    return t + size(teams)
}

fn bump(teams: Mut List<Mut Team>) -> None => teams: Mut {
    for x in (get(teams, 0) ?: unreachable!()).members {
        x.hp = x.hp + 10
    }
}

fn main() [use] {
    use StdConsole()
    let teams = Mut List(Mut Team { members: Mut List(Mut P { name: "x", hp: 1 }, Mut P { name: "y", hp: 2 }) })
    println(total(teams))
    bump(teams)
    println(total(teams))
    println(total(Mut List<Mut Team>()))
}
//= stdout
//= 4
//= 24
//= 0
