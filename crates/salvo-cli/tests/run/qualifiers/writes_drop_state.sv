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

//--- a_write_to_part_of_a_field_drops_the_field_s_state
// `s.inner.hp = …` with `inner: Healthy Mut P`: `s.inner` takes the plain
// overload after the write, and `s` is passed whole again once a test (or a
// whole assignment) gives `s.inner` its `Healthy` back; two levels down and
// through a view's field the same.

struct P canbe Mut { hp: Int }

qualifier Healthy for P {
    fn qualifies(p: P) -> Bool {
        return p.hp > 0
    }
}

struct S canbe Mut { inner: Healthy Mut P, n: Int }

struct A canbe Mut { b: Healthy Mut P }

struct T canbe Mut { a: Mut A }

struct V(r) { p: proj(r) Healthy Mut P }

fn status(p: P) -> Str => p {
    return "unknown (${p.hp})"
}

fn status(p: Healthy P) -> Str => p {
    return "healthy (${p.hp})"
}

fn total(s: S) -> Int => s {
    return s.inner.hp + s.n
}

fn deep(t: T) -> Int => t {
    return t.a.b.hp
}

fn seen(v: V(?r)) -> Int {
    return v.p.hp
}

fn view(p: Healthy Mut P) -> V(p) {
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
    s.inner.hp = s.inner.hp - 5
    println(status(s.inner))
    if s.inner is Healthy {
        println("still ${total(s)}")
    } else {
        println("down")
    }
    s.inner = fresh(9)
    println(status(s.inner))
    println("total ${total(s)}")
}

fn nested(t: Mut T) [Console] -> None => t: Mut {
    t.a.b.hp = t.a.b.hp + 1
    println(status(t.a.b))
    if t.a.b is Healthy {
        println("deep ${deep(t)}")
        return
    }
    t.a.b = fresh(1)
}

fn viewed() [Console] -> None {
    let x = fresh(4)
    let v = view(x)
    v.p.hp = 0
    println(status(v.p))
    if v.p is Healthy {
        println("seen ${seen(v)}")
    } else {
        println("view down")
    }
}

fn main() [use] -> None {
    use StdConsole()
    let s = Mut S { inner: fresh(3), n: 10 }
    field(s)
    let t = Mut T { a: Mut A { b: fresh(2) } }
    nested(t)
    viewed()
}
//= stdout
//= healthy (3)
//= unknown (-2)
//= down
//= healthy (9)
//= total 19
//= unknown (3)
//= deep 3
//= unknown (0)
//= view down
