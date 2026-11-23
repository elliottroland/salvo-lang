// A write to a part of a field changes the field [proj-write-own-state]:
// `s.inner.hp = -1` with `inner: Healthy Mut P` is accepted, and afterwards
// `s.inner` reads without `Healthy` and `s` without its own state
// qualifiers. The field's declared type still says `Healthy`, so `s` cannot
// be used whole (passed, assigned, returned, handed back to the caller at
// the fn's end) until `s.inner` has it again: tested, or assigned whole.
// Which field a qualifier reads is not tracked: a write to `s.n` drops
// `s`'s own state qualifiers and leaves `s.inner`'s declared type standing.

//--- a_write_to_part_of_a_field_drops_the_field_s_state
struct P canbe Mut { hp: Int }

qualifier Healthy for P {
    fn qualifies(p: P) -> Bool {
        return p.hp > 0
    }
}

struct S canbe Mut { inner: Healthy Mut P, n: Int }

qualifier Counted for S {
    fn qualifies(s: S) -> Bool {
        return s.n > 0
    }
}

fn need(p: Healthy P) -> Int => p {
    return p.hp
}

fn take_s(s: S) -> Int => s {
    return s.n
}

fn fresh() -> Healthy Mut P {
    let p = Mut P { hp: 5 }
    if p is Healthy {
        return p
    }
    unreachable!()
}

// The direct case: the field and the variable lose their state, a position
// needing `Healthy` says which write took it, `s` whole is refused until a
// test gives it back, and after the test's branch it is lost again.
//~ error[proj-write-own-state:field-lost-at-exit]
fn direct(s: Counted Mut S) -> None => s: Mut {
    s.inner.hp = -1
    //~ type[Mut P]
    type?(s.inner)
    //~ type[Mut S]
    type?(s)
    //~ error[call-resolve:no-overload-why]
    let _a = need(s.inner)
    //~ error[proj-write-own-state:field-lost]
    let _b = take_s(s)
    if s.inner is Healthy {
        let _c = take_s(s)
        let _d = need(s.inner)
    }
    //~ error[proj-write-own-state:field-lost]
    let _e = take_s(s)
}

// Assigned whole a `Healthy` value (the field's type), the field has it
// back.
fn assigned(s: Mut S) -> None => s: Mut {
    s.inner.hp = -1
    s.inner = fresh()
    //~ type[Healthy Mut P]
    type?(s.inner)
    let _b = take_s(s)
}

// Every whole use is one: a binding, a return.
fn whole_uses() -> S {
    let s = Mut S { inner: fresh(), n: 1 }
    s.inner.hp = -1
    //~ error[proj-write-own-state:field-lost]
    let _t = s
    //~ error[proj-write-own-state:field-lost]
    return s
}

// A second write keeps it lost; a write on one path leaves it lost after
// the join; a loop's next pass sees the write its last pass made.
//~ error[proj-write-own-state:field-lost-at-exit]
fn twice(s: Mut S) -> None => s: Mut {
    s.inner.hp = -1
    s.inner.hp = 3
    //~ type[Mut P]
    type?(s.inner)
    //~ error[proj-write-own-state:field-lost]
    let _b = take_s(s)
}

//~ error[proj-write-own-state:field-lost-at-exit]
fn one_path(s: Mut S, c: Bool) -> None => s: Mut {
    if c {
        s.inner.hp = -1
    }
    //~ type[Mut P]
    type?(s.inner)
}

//~ error[proj-write-own-state:field-lost-at-exit]
fn looped(s: Mut S, c: Bool) -> None => s: Mut {
    while c {
        //~ error[proj-write-own-state:field-lost]
        let _b = take_s(s)
        s.inner.hp = -1
    }
}

// Given back before the fn ends, the parameter goes back whole; a
// parameter the fn consumes does not go back.
fn retested(s: Mut S) -> None => s: Mut {
    s.inner.hp = -1
    if s.inner is Healthy {
        return
    }
    s.inner = fresh()
}

fn consumed(s: Mut S) -> None => !s {
    s.inner.hp = -1
}

// A write to another field drops `s`'s own state qualifiers only: no
// field's declared type is broken.
fn other_field(s: Counted Mut S) -> None => s: Mut {
    s.n = 1
    //~ type[Mut S]
    type?(s)
    let _b = take_s(s)
}

fn bump(p: Mut P) -> None => p: Mut {
    p.hp = -1
}

// A call writing the field takes what its deductions drop from it.
//~ error[proj-write-own-state:field-lost-at-exit]
fn called(s: Mut S) -> None => s: Mut {
    bump(s.inner)
    //~ type[Mut P]
    type?(s.inner)
    //~ error[call-resolve:no-overload-why]
    let _a = need(s.inner)
}

//--- two_levels_and_a_view
struct P canbe Mut { hp: Int }

qualifier Healthy for P {
    fn qualifies(p: P) -> Bool {
        return p.hp > 0
    }
}

fn need(p: Healthy P) -> Int => p {
    return p.hp
}

struct A canbe Mut { b: Healthy Mut P }

qualifier Ok for A {
    fn qualifies(a: A) -> Bool {
        return a.b.hp > 1
    }
}

struct T canbe Mut { a: Ok Mut A }

fn take_a(a: A) -> Int => a {
    return a.b.hp
}

fn take_t(t: T) -> Int => t {
    return t.a.b.hp
}

// Every field on the way loses its state: `t.a` its `Ok`, `t.a.b` its
// `Healthy`, and each has to be given back for its container to be used.
fn nested(t: Mut T) -> None => t: Mut {
    t.a.b.hp = -1
    //~ type[Mut A]
    type?(t.a)
    //~ type[Mut P]
    type?(t.a.b)
    //~ error[proj-write-own-state:field-lost]
    let _x = take_a(t.a)
    if t.a.b is Healthy {
        let _y = take_a(t.a)
        //~ error[proj-write-own-state:field-lost]
        let _z = take_t(t)
        if t.a is Ok {
            let _w = take_t(t)
            return
        }
    }
    t.a.b.hp = 5
    if t.a.b is Healthy {
        if t.a is Ok {
            return
        }
    }
    unreachable!()
}

// A view's writable projection field: the same.
struct V(r) { p: proj(r) Healthy Mut P }

fn view(p: Healthy Mut P) -> V(p) {
    return V { p: p }
}

fn look(v: V(?r)) -> Int {
    return v.p.hp
}

fn viewed(x: Healthy Mut P) -> None => x: Mut {
    let v = view(x)
    v.p.hp = -1
    //~ type[proj(x) Mut P]
    type?(v.p)
    //~ error[call-resolve:no-overload-why]
    let _a = need(v.p)
    //~ error[proj-write-own-state:field-lost]
    let _b = look(v)
    //~ type[Mut P]
    type?(x)
    if v.p is Healthy {
        let _c = look(v)
    }
}

// A field's elements: a write into one drops the state of the field's
// writable element types, which only a whole assignment gives back.
struct Team canbe Mut { xs: Mut Array<Healthy Mut P> }

fn take_team(t: Team) -> Int => t {
    return size(t.xs)
}

//~ error[proj-write-own-state:field-lost-at-exit]
fn element(t: Mut Team) -> None => t: Mut {
    t.xs[0].hp = -1
    //~ type[Mut Array<Mut P>]
    type?(t.xs)
    //~ error[proj-write-own-state:field-lost]
    let _b = take_team(t)
}

//--- through_elements_aliases_and_assignments
struct P canbe Mut { hp: Int }

qualifier Healthy for P {
    fn qualifies(p: P) -> Bool {
        return p.hp > 0
    }
}

fn need(p: Healthy P) -> Int => p {
    return p.hp
}

fn fresh() -> Healthy Mut P {
    let p = Mut P { hp: 5 }
    if p is Healthy {
        return p
    }
    unreachable!()
}

struct Q canbe Mut { b: Healthy Mut P }

fn fresh_q() -> Mut Q {
    return Mut Q { b: fresh() }
}

fn take_q(q: Q) -> Int => q {
    return q.b.hp
}

struct Team canbe Mut { xs: Mut Array<Mut Q> }

fn take_team(t: Team) -> Int => t {
    return size(t.xs)
}

// A field of an element stands for that field of every element: a write
// to another element's, or another element replaced whole, does not give
// it back; an element is not used whole either. Only the collection
// assigned whole does.
fn in_elements(t: Mut Team, fresh_xs: Mut Array<Mut Q>) -> None => t: Mut, !fresh_xs {
    t.xs[0].b.hp = -1
    t.xs[1].b = fresh()
    //~ error[call-resolve:no-overload]
    let _a = need(t.xs[0].b)
    t.xs[1] = fresh_q()
    //~ error[proj-write-own-state:field-lost]
    let _b = take_q(t.xs[0])
    //~ error[proj-write-own-state:field-lost]
    let _c = take_team(t)
    t.xs = fresh_xs
    let _d = take_team(t)
}

struct S canbe Mut { inner: Q }

fn take_s(s: S) -> Int => s {
    return s.inner.b.hp
}

// A field above the one that lost its state, assigned whole, gives
// everything below it back.
fn above_assigned(s: Mut S) -> None => s: Mut {
    s.inner.b.hp = -1
    //~ error[proj-write-own-state:field-lost]
    let _a = take_s(s)
    s.inner = fresh_q()
    let _b = take_s(s)
}

struct V(r) { p: proj(r) Mut P }

fn view(p: Mut P) -> V(p) {
    return V { p: p }
}

struct H canbe Mut { inner: Healthy Mut P }

// Through a view over the field: the write lands in it.
//~ error[proj-write-own-state:field-lost-at-exit]
fn aliased(h: Mut H) -> None => h: Mut {
    let v = view(h.inner)
    v.p.hp = -1
    //~ type[Mut P]
    type?(h.inner)
    //~ error[call-resolve:no-overload-why]
    let _a = need(h.inner)
}

// Dot calls are calls: the receiver is an argument.
fn take_h(h: H) -> Int => h {
    return h.inner.hp
}

fn dotted(h: Mut H) -> None => h: Mut {
    h.inner.hp = -1
    //~ error[proj-write-own-state:field-lost]
    let _a = h.take_h()
    //~ error[call-resolve:no-overload-why]
    let _b = h.inner.need()
    h.inner = fresh()
}

// Through a handle into a field's elements, and through a view over a
// field, below the place the link names: the fields on the way lose it.
struct Squad canbe Mut { qs: Mut List<Mut Q> }

fn take_squad(s: Squad) -> Int => s {
    return size(s.qs)
}

//~ error[proj-write-own-state:field-lost-at-exit]
fn handles(s: Mut Squad) -> None => s: Mut {
    for q in s.qs {
        q.b.hp = -1
    }
    //~ error[proj-write-own-state:field-lost]
    let _b = take_squad(s)
}

struct W(r) { p: proj(r) Mut Q }

fn view_q(q: Mut Q) -> W(q) {
    return W { p: q }
}

struct H2 canbe Mut { q: Mut Q }

fn take_h2(h: H2) -> Int => h {
    return h.q.b.hp
}

//~ error[proj-write-own-state:field-lost-at-exit]
fn deep_view(h: Mut H2) -> None => h: Mut {
    let w = view_q(h.q)
    w.p.b.hp = -1
    //~ type[Mut P]
    type?(h.q.b)
    //~ error[proj-write-own-state:field-lost]
    let _a = take_h2(h)
}

// A field of an element handle bound to a local is a read-only alias: no
// write goes through it. A handle `get` answers is an element of the list
// field, and a write below it is a write to that field of every element.
fn field_of_an_element(s: Mut Squad) -> None => s: Mut {
    for q in s.qs {
        let b = q.b
        //~ error[fate-derived-readonly:shares-fate]
        b.hp = -1
    }
    let _b = take_squad(s)
}

//~ error[proj-write-own-state:field-lost-at-exit]
fn got(s: Mut Squad) -> None => s: Mut {
    let q = get(s.qs, 0) ?: unreachable!()
    q.b.hp = -1
    //~ error[proj-write-own-state:field-lost]
    let _b = take_squad(s)
}
