// A write that would drop a state qualifier a struct field's declaration
// fixes is refused [proj-write-own-state]: with `inner: Healthy Mut P`,
// `s.inner.hp = -1` would leave `s.inner` without `Healthy`, which its
// declared type says of every `S`. So is a write deeper down, into an
// element of such a field, a call that would drop it, and the same through a
// view, a handle or a `for` element. Assigning the field whole, with a value
// that has the qualifier, is the way to change it. A variable's own declared
// type is not a field declaration: a write drops the qualifier there, and so
// it does where a field's qualifier comes from the variable's type
// arguments (`b: Mut Box<Healthy Mut P>`).

//--- a_write_inside_a_declared_field_is_refused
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

fn fresh() -> Healthy Mut P {
    let p = Mut P { hp: 5 }
    if p is Healthy {
        return p
    }
    unreachable!()
}

fn bump(p: Mut P) -> None => p: Mut {
    p.hp = -1
}

fn peek(p: Mut P) -> Int => p {
    return p.hp
}

// Directly, by a step, and by a call whose deductions drop it, a dot call
// included; a call that keeps it is not a write.
fn direct(s: Mut S) -> None => s: Mut {
    //~ error[proj-write-own-state:declared-field]
    s.inner.hp = -1
    //~ error[proj-write-own-state:declared-field]
    s.inner.hp++
    //~ error[proj-write-own-state:declared-field]
    bump(s.inner)
    //~ error[proj-write-own-state:declared-field]
    s.inner.bump()
    let _a = peek(s.inner)
    //~ type[Healthy Mut P]
    type?(s.inner)
}

// Assigned whole a value that has the qualifier, the field is changed; a
// value without it is not one for the field.
fn assigned(s: Mut S) -> None => s: Mut {
    s.inner = fresh()
    //~ type[Healthy Mut P]
    type?(s.inner)
    //~ error[var-no-widen:assign-mismatch]
    s.inner = Mut P { hp: 1 }
}

// A write to another field drops `s`'s own state qualifiers only: `s`'s
// type is the variable's, and no field's declaration is broken.
fn other_field(s: Counted Mut S) -> None => s: Mut {
    s.n = 1
    //~ type[Mut S]
    type?(s)
}

// A variable's own declared type keeps its rule: the write drops it.
fn own(p: Healthy Mut P) -> None => p: Mut {
    p.hp = -1
    //~ type[Mut P]
    type?(p)
}

fn own_elements(squad: Mut List<Healthy Mut P>) -> None => squad: Mut {
    let p = get(squad, 0) ?: return
    p.hp = -1
    //~ type[Mut List<Mut P>]
    type?(squad)
}

// A qualifier a type argument gives the field is the variable's type's: the
// write drops it there.
struct Box<T> canbe Mut { v: T }

fn boxed(b: Mut Box<Healthy Mut P>) -> None => b: Mut {
    b.v.hp = -1
    //~ type[Mut P]
    type?(b.v)
    //~ type[Mut Box<Mut P>]
    type?(b)
}

// …but a type argument a field's declaration writes is that declaration's:
// `S2.b` fixes `Healthy` for `s.b.v`, directly, by a call and through a
// view.
struct S2 canbe Mut { b: Mut Box<Healthy Mut P> }

struct V(r) { p: proj(r) Mut P }

fn view(p: Mut P) -> V(p) {
    return V { p: p }
}

fn boxed_field(s: Mut S2) -> None => s: Mut {
    //~ error[proj-write-own-state:declared-field]
    s.b.v.hp = -1
    //~ error[proj-write-own-state:declared-field]
    bump(s.b.v)
    let _a = peek(s.b.v)
    let v = view(s.b.v)
    //~ error[proj-write-own-state:declared-field]
    v.p.hp = -1
}

// A call whose refinements keep the qualifier does not drop it: `add`
// makes a list non-empty, `swap` keeps a non-empty one so.
struct Team canbe Mut { members: NonEmpty Mut List<P> }

fn refined(t: Mut Team, p: P) -> None => t: Mut, !p {
    add(t.members, p)
    ignore(swap(t.members, 0, 1))
    //~ type[NonEmpty Mut List<P>]
    type?(t.members)
}

//--- deeper_and_in_elements
struct P canbe Mut { hp: Int }

qualifier Healthy for P {
    fn qualifies(p: P) -> Bool {
        return p.hp > 0
    }
}

fn fresh() -> Healthy Mut P {
    let p = Mut P { hp: 5 }
    if p is Healthy {
        return p
    }
    unreachable!()
}

struct A canbe Mut { b: Healthy Mut P }

qualifier Ok for A {
    fn qualifies(a: A) -> Bool {
        return a.b.hp > 1
    }
}

struct T canbe Mut { a: Ok Mut A, plain: Mut A }

// Two levels down: one refusal for the write, at the first field on the
// way whose declaration fixes a qualifier.
fn nested(t: Mut T) -> None => t: Mut {
    //~ error[proj-write-own-state:declared-field]
    t.a.b.hp = -1
    //~ error[proj-write-own-state:declared-field]
    t.plain.b.hp = -1
    t.plain.b = fresh()
}

// A field's elements: a write into one would drop the element type's
// qualifier; an element replaced whole keeps it.
struct Team canbe Mut { arr: Mut Array<Healthy Mut P>, xs: Mut List<Healthy Mut P> }

fn hurt_each<T>(xs: Mut List<Mut T>, f: (x: Mut T) -> None) -> None => xs: Mut {
    for x in xs {
        f(x)
    }
}

fn hurt(p: Mut P) -> None => p: Mut {
    p.hp = -1
}

fn element(t: Mut Team) -> None => t: Mut {
    //~ error[proj-write-own-state:declared-field]
    t.arr[0].hp = -1
    t.arr[0] = fresh()
    //~ type[Mut Array<Healthy Mut P>]
    type?(t.arr)
    //~ error[proj-write-own-state:declared-field]
    hurt_each(t.xs, (p) -> hurt(p))
}

// A field declared in an element's struct, written through a handle `get`
// answers or through a `for` element: the handle's `b` is a `Q`'s field.
struct Q canbe Mut { b: Healthy Mut P }

fn got(xs: Mut List<Mut Q>) -> None => xs: Mut {
    let q = get(xs, 0) ?: return
    //~ error[proj-write-own-state:declared-field]
    q.b.hp = -1
    q.b = fresh()
}

struct Squad canbe Mut { qs: Mut List<Mut Q>, ps: Mut List<Healthy Mut P> }

fn handles(s: Mut Squad) -> None => s: Mut {
    for q in s.qs {
        //~ error[proj-write-own-state:declared-field]
        q.b.hp = -1
    }
    // An element of a field whose declared element type has the qualifier.
    for p in s.ps {
        //~ error[proj-write-own-state:declared-field]
        p.hp = -1
    }
    let p = get(s.ps, 0) ?: return
    //~ error[proj-write-own-state:declared-field]
    p.hp = -1
    // A call writing a handle, or a value a call answers; a call keeping
    // the handle is no write.
    //~ error[proj-write-own-state:declared-field]
    bump(p)
    let _k = peek(p)
    //~ error[proj-write-own-state:declared-field]
    bump(get(s.ps, 1) ?: unreachable!())
    // Through a list of places over the field.
    let hurt = filter(s.ps, (x) -> x.hp < 5)
    for h in hurt {
        //~ error[proj-write-own-state:declared-field]
        h.hp = -1
    }
}

fn bump(p: Mut P) -> None => p: Mut {
    p.hp = -1
}

fn peek(p: Mut P) -> Int => p {
    return p.hp
}

//--- through_views
struct P canbe Mut { hp: Int }

qualifier Healthy for P {
    fn qualifies(p: P) -> Bool {
        return p.hp > 0
    }
}

fn fresh() -> Healthy Mut P {
    let p = Mut P { hp: 5 }
    if p is Healthy {
        return p
    }
    unreachable!()
}

// A view over the field: the write lands in it.
struct V(r) { p: proj(r) Mut P }

fn view(p: Mut P) -> V(p) {
    return V { p: p }
}

struct H canbe Mut { inner: Healthy Mut P }

fn aliased(h: Mut H) -> None => h: Mut {
    let v = view(h.inner)
    //~ error[proj-write-own-state:declared-field]
    v.p.hp = -1
}

// A view's own projection field declared with the qualifier: the view's
// declaration fixes it.
struct W(r) { p: proj(r) Healthy Mut P }

fn view_healthy(p: Healthy Mut P) -> W(p) {
    return W { p: p }
}

fn viewed() -> None {
    let x = fresh()
    let w = view_healthy(x)
    //~ error[proj-write-own-state:declared-field]
    w.p.hp = -1
}

// Below the place the link names: `b` is a field of the `Q` the view
// projects.
struct Q canbe Mut { b: Healthy Mut P }

struct VQ(r) { q: proj(r) Mut Q }

fn view_q(q: Mut Q) -> VQ(q) {
    return VQ { q: q }
}

struct H2 canbe Mut { q: Mut Q }

fn deep_view(h: Mut H2) -> None => h: Mut {
    let v = view_q(h.q)
    //~ error[proj-write-own-state:declared-field]
    v.q.b.hp = -1
}
