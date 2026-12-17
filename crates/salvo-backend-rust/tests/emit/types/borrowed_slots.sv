// Borrowed optionals and unions of borrows in kept owned slots.

//--- borrowed_optionals_in_owned_optional_slots
// [proj-opt-slot] [rs-opt-borrow] A borrowed optional — `get`'s answer, an
// optional handle, a `Mut Str` element — fits a kept owned `T?` parameter,
// of a fn or an effect member; owned optionals, literals and `None` still
// do; `copy` of one is an owned optional. On Rust the parameter is
// `Option<&T>`, so the body's lets, narrowings and `?:` read the
// borrow it holds.
struct Entity canbe Mut { name: Str, hp: Int }

// A kept optional is the optional of a borrow.
//~ emits: pub fn inner(mut s: Option<&str>) -> String
fn inner(s: Str?) -> Str {
    return s ?: "-"
}

fn outer(s: Str?) -> Str {
    let t = s
    let u = inner(t)
    let n = if s is Str v { to_upper(v) } else { "?" }
    let c = copy(s)
    let none = if s is None { "absent" } else { "present" }
    return "${u} ${n} ${inner(c)} ${none}"
}

fn named(e: Entity?) -> Str {
    if e is Entity f {
        return "${f.name}:${f.hp}"
    }
    return "nobody"
}

fn view(s: Str?) -> (Str in s)? => s {
    return s
}

effect Shower {
    // An effect member's too.
    //~ emits: fn show(&self, s: Option<&str>);
    fn show(s: Str?) -> None => s
}

handler PrintShower [Console] for Shower {
    fn show(s: Str?) -> None => s {
        println("shown ${inner(s)}")
    }
}

fn main() [use] {
    use StdConsole()
    use PrintShower()
    let xs: List<Str> = List("abc", "de")
    println(outer(get(xs, 0)))
    println(outer(get(xs, 9)))
    let o: Str? = "own"
    // An owned optional lends with `.as_ref()`.
    //~ emits: (&o).as_deref()
    println(outer(o))
    println(outer("lit"))
    println(outer(None))
    let ws: List<Mut Str> = List(Mut Str("w"))
    println(outer(get(ws, 0)))
    println(outer(get(ws, 0)))
    let cw = copy(get(ws, 0))
    println(outer(cw))
    let es: List<Mut Entity> = List(Mut Entity { name: "e", hp: 3 })
    println("${named(get(es, 0))} ${named(get(es, 0))} ${named(get(es, 4))} ${named(None)}")
    let h = get(es, 0)
    println(named(h))
    let ce = copy(get(es, 0))
    let hh = h ?: unreachable!()
    hh.hp = 40
    println("${named(ce)} ${named(get(es, 0))}")
    println(inner(view(get(xs, 1))))
    show(get(xs, 0))
    show(o)
}

//--- unions_of_borrows
// [proj-opt-slot] [rs-opt-borrow] [rs-union-enum] Unions of borrows: a
// `Mut A in _ | B` value, an owned union and an optional `get` all reach kept
// `A | B` and `(A | B)?` parameters, which bind, narrow and pass the union
// on; `A | B` is the enum `AOrB`, kept as its borrow, so a union of borrows
// reaching it is copied into one; a `MAB` (declared with `Mut` arms)
// parameter is a union of `&mut` borrows, mutated through its arm; `copy` of
// a borrowed union is an owned one.
struct A canbe Mut { n: Int }
struct B canbe Mut { s: Str }

//~ emits: pub fn describe(x: &crate::AOrB) -> String
//~ emits: pub fn describe_mab(mut x: crate::MAB__Lent<&mut crate::A, &mut crate::B>) -> String
fn describe(x: A | B) -> Str => x {
    if x is A x_a {
        return "a${x_a.n}"
    }
    if x is B x_b {
        return "b${x_b.s}"
    }
    return "?"
}

fn relay(x: A | B) -> Str => x {
    let y = x
    return "${describe(y)}/${describe(x)}"
}

fn maybe(x: (A | B)?) -> Str => x {
    if x is None {
        return "none"
    }
    if x is A x_a2 {
        return "A${x_a2.n}"
    }
    return "other"
}

//~ emits: x: crate::MAB__Lent<&mut crate::A, &mut crate::B>
fn bump(x: MAB) -> None => x: None {
    if x is A x_a {
        x_a.n = x_a.n + 1
    }
    if x is B x_b {
        x_b.s = "${x_b.s}+"
    }
}

fn describe_mab(x: MAB) -> Str => x {
    if x is A x_a3 {
        return "a${x_a3.n}"
    }
    return "b"
}

fn pick(flag: Bool, xs: List<Mut A>, b: B) -> Str => xs, b {
    if flag {
        return maybe(get(xs, 0))
    }
    return maybe(b)
}

// A declared union over the root holds a borrow beside an owned value: the enum is generic over its arms.
//~ emits: pub fn describe_lent(x: &mut crate::Lend<&crate::A, crate::B>) -> String
//~ emits: pub enum Lend<A_arm0, A_arm1>
fn describe_lent(x: Lend(?l)) -> Str => x {
    return when x {
        is Lent x_lent { "a${x_lent.n}" }
        is Own x_own { "b${x_own.s}" }
    }
}

fn pick_lent(flag: Bool, xs: List<Mut A>, b: B) -> Str => xs, b {
    let v = if flag { get(xs, 0) ?: unreachable!() } else { b }
    return describe_lent(v)
}

fn main() [use] {
    use StdConsole()
    let xs: List<Mut A> = List(Mut A { n: 1 })
    let b = B { s: "x" }
    println("${pick(true, xs, b)} ${pick(false, xs, b)}")
    println("${pick_lent(true, xs, b)} ${pick_lent(false, xs, b)}")
    let own: A | B = A { n: 7 }
    // An optional borrow of one arm lands in the optional enum's variant.
    //~ emits: { Some(__v_) => Some(crate::AOrB::A((**__v_).clone())), None => None }
    println("${describe(own)} ${relay(own)} ${maybe(own ::)} ${maybe(None)} ${maybe(get(xs, 0))} ${maybe(get(xs, 3))}")
    let m: MAB = Mut B { s: "q" }
    bump(m)
    bump(m)
    let h = get(xs, 0) ?: unreachable!()
    let w: MAB = Mut A { n: 0 }
    bump(w)
    println("${describe_mab(m)} ${describe_mab(w)} ${(get(xs, 0) ?: unreachable!()).n}")
    let c = copy(get(xs, 0))
    println(maybe(c))
    let _ = h
}

type AOrB = A | B
type Lend(l) = Lent (Mut A in l) | Own B
type MAB = Mut A | Mut B

//--- mut_optional_slots
// [proj-opt-slot] [rs-opt-borrow] A `Mut T?` parameter takes an optional
// handle, a bound one more than once, an owned optional and `None`; it is
// handed on to another `Mut T?` parameter. On Rust it is `Option<&mut T>`.
struct Entity canbe Mut { hp: Int }

//~ emits: pub fn heal(mut e: Option<&mut crate::Entity>) -> i32
fn heal(e: Mut Entity?) -> Int => e: Mut {
    if e is Entity e_entity {
        e_entity.hp = e_entity.hp + 1
        return e_entity.hp
    }
    return -1
}

fn heal_twice(e: Mut Entity?) -> None => e: Mut {
    heal(e)
    heal(e)
}

fn shout(s: Mut Str?) -> None => s: Mut {
    if s is Mut Str s_mut {
        append(s_mut, "!")
    }
}

fn main() [use] {
    use StdConsole()
    let es: List<Mut Entity> = List(Mut Entity { hp: 3 }, Mut Entity { hp: 10 })
    println("${heal(get(es, 0))} ${heal(get(es, 9))}")
    let h = get(es, 1)
    heal(h)
    heal_twice(h)
    heal_twice(get(es, 0))
    let own: Mut Entity? = Mut Entity { hp: 100 }
    heal(own)
    heal(None)
    let ws: List<Mut Str> = List(Mut Str("hey"))
    shout(get(ws, 0))
    shout(get(ws, 0))
    println("${(get(es, 0) ?: unreachable!()).hp} ${(get(es, 1) ?: unreachable!()).hp} ${(own ?: unreachable!()).hp} ${get(ws, 0) ?: unreachable!()}")
}
