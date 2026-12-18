// A write changes the value written into [proj-write-own-state]: the state
// qualifiers of the variable written through go, as a call taking it `Mut`
// would drop them, and so do those of a container's writable elements when
// the write lands in one of them. Provenance qualifiers stay. Which field a
// qualifier reads is not tracked: every state qualifier of the value goes.

//--- a_field_write_drops_the_value_s_state
// The direct case: `s` is `Mut P` after the write, a position needing
// `Healthy` refuses it and says which write dropped it, and a test gives it
// back.
struct P canbe Mut { hp: Int, name: Str }

qualifier Healthy for P {
    fn qualifies(p: P) -> Bool {
        return p.hp > 0
    }
}

provenance qualifier Loaded for P

fn need(p: Healthy P) -> Int => p {
    return p.hp
}

fn direct(s: Healthy Mut P) -> None => s: Mut {
    let _a = need(s)
    s.hp = -1
    //~ type[Mut P]
    type?(s)
    //~ error[call-resolve:no-overload-why]
    let _b = need(s)
    if s is Healthy {
        let _c = need(s)
    }
}

// A field the qualifier does not read counts the same: what a qualifier
// depends on is not tracked.
fn other_field(s: Healthy Mut P) -> None => s: Mut {
    s.name = "x"
    //~ type[Mut P]
    type?(s)
}

// A provenance qualifier says where the value came from, which no write
// changes.
fn came_from(s: Healthy Loaded Mut P) -> None => s: Mut {
    s.hp++
    //~ type[Loaded Mut P]
    type?(s)
}

// A local, narrowed by a test, then written in a branch: lost after the
// join.
fn local(c: Bool) -> None {
    let s = Mut P { hp: 3, name: "a" }
    if s is Healthy {
        if c {
            s.hp += 1
        }
        //~ type[Mut P]
        type?(s)
    }
}

//--- an_element_write_drops_the_element_s_state
// Through an element handle: the handle loses `Healthy`, and so does the
// list's element type, which says every element alike.
struct P canbe Mut { hp: Int }

qualifier Healthy for P {
    fn qualifies(p: P) -> Bool {
        return p.hp > 0
    }
}

fn need(p: Healthy P) -> Int => p {
    return p.hp
}

fn handle(squad: List<Healthy Mut P>) -> None {
    let p = get(squad, 0) ?: return
    p.hp = -1
    //~ type[Mut P in squad]
    type?(p)
    //~ type[List<Mut P>]
    type?(squad)
    let q = get(squad, 1) ?: return
    //~ error[call-resolve:no-overload]
    let _n = need(q)
}

fn rechecked(squad: List<Healthy Mut P>) -> None {
    let p = get(squad, 0) ?: return
    p.hp = -1
    //~ error[call-resolve:no-overload-why]
    let _a = need(p)
    if p is Healthy {
        let _b = need(p)
    }
}

// A `for` writing its elements: lost after the loop as well as in it.
fn looped(squad: List<Healthy Mut P>) -> None {
    for p in squad {
        p.hp = 0
    }
    //~ type[List<Mut P>]
    type?(squad)
}

fn bump(p: Mut P) -> None {
    p.hp = p.hp - 5
}

// A call writing through an element it is lent.
fn lent(squad: List<Healthy Mut P>) -> None {
    bump(get(squad, 0) ?: unreachable!())
    //~ type[List<Mut P>]
    type?(squad)
}

fn hurt(squad: List<Healthy Mut P>) -> None {
    let p = get(squad, 0) ?: return
    p.hp = -1
}

// A callee that may write the elements (its parameter's are `Mut`) counts
// at the call, whether or not it writes.
fn caller(squad: List<Healthy Mut P>) -> None {
    hurt(squad)
    //~ type[List<Mut P>]
    type?(squad)
}

// Lost on one path, lost after the join, an optional list's too.
fn one_path(o: List<Healthy Mut P>?, c: Bool) -> None {
    if c {
        if o is None {
            return
        }
        let Some o_some = o
        let p = get(o_some, 0) ?: return
        p.hp = -1
    }
    //~ type[List<Mut P>?]
    type?(o)
}

// A value holding projections into the list says the same elements: a
// write through either drops it from both.
fn held(squad: Mut List<Healthy Mut P>) -> None => squad: Mut {
    let hurt = filter(squad, (p) -> p.hp < 5)
    let q = get(hurt, 0) ?: return
    q.hp = -1
    //~ type[Mut List<Mut P in squad>]
    type?(hurt)
    //~ type[Mut List<Mut P>]
    type?(squad)
    let r = get(hurt, 0) ?: return
    //~ error[call-resolve:no-overload]
    let _n = need(r)
}

fn held_the_other_way(squad: Mut List<Healthy Mut P>) -> None => squad: Mut {
    let _hurt = filter(squad, (p) -> p.hp < 5)
    let q = get(squad, 0) ?: return
    q.hp = -1
    //~ type[Mut List<Mut P in squad>]
    type?(_hurt)
}

// A read keeps everything.
fn read(squad: List<Healthy Mut P>) -> None {
    let p = get(squad, 0) ?: return
    let _hp = p.hp
    //~ type[List<Healthy Mut P>]
    type?(squad)
}

//--- a_write_through_a_projection_or_a_part_drops_the_state
// Through a view's writable projection field and an element it answers,
// both land in the root `q`: its state qualifiers and its writable
// elements' go. A write to a part of `q` holding no element keeps its
// elements' qualifiers, and so does an element replaced whole, which must
// be a value of the element type.
struct Cell canbe Mut { v: Int }

qualifier Live for Cell {
    fn qualifies(c: Cell) -> Bool {
        return c.v > 0
    }
}

struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int, len: Int }

qualifier Fresh<T> for Deque<T>

struct Window<T>(d) {
    deque: Mut Deque<T> in d,
    from: Int,
    len: Int
}

fn window<T>(d: Mut Deque<T>, from: Int, len: Int) -> Window<T>(d) {
    return Window { deque: d, from: from, len: len }
}

fn at<T>(w: Window<T>(?d), i: Int) -> T in w {
    let slot = (w.deque.head + w.from + i) % size(w.deque.items)
    return w.deque.items[slot]
}

fn through_an_element(q: Fresh Mut Deque<Live Mut Cell>) -> None => q: Mut {
    let w = window(q, 0, 1)
    let a = at(w, 0)
    a.v = -5
    //~ type[Mut Deque<Mut Cell>]
    type?(q)
    //~ type[Window<Mut Cell>(q)]
    type?(w)
}

fn through_a_field(q: Fresh Mut Deque<Live Mut Cell>) -> None => q: Mut {
    let w = window(q, 0, 1)
    w.deque.head = 1
    //~ type[Mut Deque<Mut Cell>]
    type?(q)
}

fn a_part_without_elements(q: Fresh Mut Deque<Live Mut Cell>) -> None => q: Mut {
    q.head = 2
    //~ type[Mut Deque<Live Mut Cell>]
    type?(q)
}

fn a_part_of_an_element(q: Fresh Mut Deque<Live Mut Cell>) -> None => q: Mut {
    q.items[0].v = -1
    //~ type[Mut Deque<Mut Cell>]
    type?(q)
}

fn an_element_replaced(xs: Mut Array<Live Mut Cell>, c: Live Mut Cell) -> None => xs: Mut, !c {
    xs[0] = c
    //~ type[Mut Array<Live Mut Cell>]
    type?(xs)
    xs[1].v = 0
    //~ type[Mut Array<Mut Cell>]
    type?(xs)
}

struct Pack canbe Mut { deque: Mut Deque<Live Mut Cell> }

qualifier Packed for Pack

// A place lent to a locator is not written by the lend: the position it
// answers is, when a write is made through it.
fn lent_to_a_locator(s: Packed Mut Pack) -> None => s: Mut {
    let w = window(s.deque, 0, 1)
    //~ type[Packed Mut Pack]
    type?(s)
    let _n = w.len
}
