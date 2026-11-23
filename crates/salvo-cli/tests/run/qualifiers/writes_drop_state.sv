// A write drops the written value's state qualifiers [proj-write-own-state]:
// after `s.hp = …` the qualifier's overload no longer applies until a test
// gives it back, directly and through an element of a list.

//--- a_write_drops_the_value_s_state_until_it_is_tested_again

struct P canbe Mut { hp: Int }

qualifier Healthy for P {
    fn qualifies(p: P) -> Bool {
        return p.hp > 0
    }
}

fn status(p: P) -> Str => p {
    return "unknown (${p.hp})"
}

fn status(p: Healthy P) -> Str => p {
    return "healthy (${p.hp})"
}

fn direct(s: Healthy Mut P) [Console] -> None => s: Mut {
    println(status(s))
    s.hp = s.hp - 5
    println(status(s))
    if s is Healthy {
        println(status(s))
    } else {
        println("down")
    }
}

fn element(squad: List<Healthy Mut P>) [Console] -> None {
    let p = get(squad, 0) ?: return
    println(status(p))
    p.hp = 1
    println(status(p))
    if p is Healthy {
        println(status(p))
    }
    let q = get(squad, 1) ?: return
    println(status(q))
}

fn main() [use] -> None {
    use StdConsole()
    let s = Mut P { hp: 3 }
    if s is Healthy {
        direct(s)
    }
    let a = Mut P { hp: 4 }
    let b = Mut P { hp: 7 }
    if a is Healthy && b is Healthy {
        element(List(a, b))
    }
}
//= stdout
//= healthy (3)
//= unknown (-2)
//= down
//= healthy (4)
//= unknown (1)
//= healthy (1)
//= unknown (7)
