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

fn P.status(p: P) -> Str => p {
    return "unknown (${p.hp})"
}

fn Healthy.status(p: Healthy P) -> Str => p {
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

//--- a_declared_field_keeps_its_qualifier
// `inner: Healthy Mut P` is changed by assigning it whole a `Healthy` value
// (a write to a part of it is refused); a field declared without the
// qualifier is written in part, and a test gives the qualifier back; a
// write through a view drops the viewed local's.

struct P canbe Mut { hp: Int }

qualifier Healthy for P {
    fn qualifies(p: P) -> Bool {
        return p.hp > 0
    }
}

struct S canbe Mut { inner: Healthy Mut P, n: Int }

struct T canbe Mut { inner: Mut P }

struct V(r) { p: Mut P in r }

fn P.status(p: P) -> Str => p {
    return "unknown (${p.hp})"
}

fn Healthy.status(p: Healthy P) -> Str => p {
    return "healthy (${p.hp})"
}

fn total(s: S) -> Int => s {
    return s.inner.hp + s.n
}

fn view(p: Mut P) -> V(p) {
    return V { p: p }
}

fn fresh(hp: Int) -> Healthy Mut P {
    let p = Mut P { hp: hp }
    if p is Healthy {
        return p
    }
    unreachable!()
}

fn field(s: Mut S) [Console] -> None => s: Mut {
    println(status(s.inner))
    s.inner = fresh(9)
    println(status(s.inner))
    println("total ${total(s)}")
}

fn plain(t: Mut T) [Console] -> None => t: Mut {
    println(status(t.inner))
    if t.inner is Healthy {
        println(status(t.inner))
    }
    t.inner.hp = t.inner.hp - 5
    println(status(t.inner))
    if t.inner is Healthy {
        println(status(t.inner))
    } else {
        println("down")
    }
}

fn viewed() [Console] -> None {
    let x = fresh(4)
    println(status(x))
    let v = view(x)
    v.p.hp = 0
    println(status(v.p))
    println(status(x))
}

fn main() [use] -> None {
    use StdConsole()
    let s = Mut S { inner: fresh(3), n: 10 }
    field(s)
    let t = Mut T { inner: Mut P { hp: 4 } }
    plain(t)
    viewed()
}
//= stdout
//= healthy (3)
//= healthy (9)
//= total 19
//= unknown (4)
//= healthy (4)
//= unknown (-1)
//= down
//= healthy (4)
//= unknown (0)
//= unknown (0)
