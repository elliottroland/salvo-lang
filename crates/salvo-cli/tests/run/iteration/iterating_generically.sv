// A function over any source [iter-group] [proj-type-var]: Projections.md
// "Iterating generically". The `It` and `T` an `?Iter` binds come from the
// instance at the source the call gives (`List<T> : Iter<self,
// ListIter<T>(self), proj(self) T>`), so the signature writes no roots.

//--- a_function_over_any_source
import std.core.deque.deque_of

struct Player canbe Mut { hp: Int }

struct Countdown : Iter<self, CountdownIter, Int> { from: Int }

iter fn iter(c: Countdown) -> Emitted Int | Finished {
    state CountdownIter {
        at: Int = c.from
    }
    if at <= 0 {
        return finished()
    }
    at = at - 1
    return emitted(at + 1)
}

fn total<C, It, T>(c: C, f: (x: T) -> Int, ?Iter<C, It, T>) -> Int => c, f {
    let sum = 0
    for x in c {
        sum = sum + f(x)
    }
    return sum
}

fn count_of<C, It, T>(c: C, ?Iter<C, It, T>) -> Int => c {
    let n = 0
    for _x in c {
        n = n + 1
    }
    return n
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 2 })
    println(total(List(1, 2, 3), (n) -> n))
    println(total(squad, (p) -> p.hp))
    let names = List("ab", "c")
    println(total(names, (s) -> size(s)))
    println(total(deque_of(4, 5), (n) -> n))
    let line = deque_of(Mut Player { hp: 3 }, Mut Player { hp: 4 })
    println(total(line, (p) -> p.hp))
    let row = array_of(Mut Player { hp: 5 }, Mut Player { hp: 6 })
    println(total(row, (p) -> p.hp))
    println(total(Set(1, 2, 2), (n) -> n))
    println(total("abc", (_c) -> 1))
    println(total(Countdown { from: 3 }, (n) -> n))
    println(count_of(List(1, 2)))
}
//= stdout
//= 6
//= 3
//= 3
//= 9
//= 7
//= 11
//= 3
//= 3
//= 6
//= 2

//--- over_a_list_of_places
// BACKENDS: kotlin
// Rust refuses a list of positions given as a generic source
// (`rs-generic-proj:shape`: the body would walk the positions themselves).
struct Player canbe Mut { hp: Int }

fn total<C, It, T>(c: C, f: (x: T) -> Int, ?Iter<C, It, T>) -> Int => c, f {
    let sum = 0
    for x in c {
        sum = sum + f(x)
    }
    return sum
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 2 }, Mut Player { hp: 9 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    println(total(hurt, (p) -> p.hp))
}
//= stdout
//= 3

//--- a_generic_for_writes_through_the_source
// BACKENDS: kotlin
// Rust refuses the writing walk inside the generic body
// (`rs-iter-place:unsupported`: its walk is minted inside, from the source,
// and holds a borrow of it rather than positions).
struct Player canbe Mut { hp: Int }

fn each_in<C, It, T>(c: C(?s), f: (x: Mut T) -> None, ?Iter<C, It, proj(?e) Mut T>) -> None => c, f {
    for x in c {
        f(x)
    }
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 2 })
    each_in(squad, (p) -> { p.hp = p.hp + 10 })
    let hurt = filter(squad, (p) -> p.hp < 12)
    each_in(hurt, (p) -> { p.hp = 0 })
    for p in squad {
        println(p.hp)
    }
}
//= stdout
//= 0
//= 12
