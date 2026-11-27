// [proj-local] [let-in-roots] A binding of a field is a view by one path,
// whether the field is a parameter's or an owned local's: the same type, the
// same writes, the same refusals. Every case here is a pair, `p_…` over a
// parameter and `l_…` over an owned local, annotated alike; the pairing is
// what keeps the two from drifting apart, so a new case comes as a pair.
// The one difference allowed is an unannotated binding of an owned local's
// field, which is use-decided (it may take the field) rather than a view.
struct Player canbe Mut { hp: Int }
struct Grid canbe Mut { name: Str, note: Str, cells: Mut List<Int>, p: Mut Player }

fn grid() -> Mut Grid {
    return Mut Grid { name: "g", note: "n", cells: Mut List<Int>(1), p: Mut Player { hp: 0 } }
}

fn eat(s: Str) -> Int => !s { return size(s) }

// Unannotated: a parameter's field is a view, an owned local's is
// use-decided and keeps the field's type.
fn p_unannotated(t: Mut Grid) -> Int {
    let k = t.cells
    //~ type[Mut List<Int> in t.cells]
    type?(k)
    add(k, 2)
    return size(t.cells)
}

fn l_unannotated() -> Int {
    let t = grid()
    let k = t.cells
    //~ type[Mut List<Int>]
    type?(k)
    return size(k) + size(t.cells)
}

// A roots-only annotation: a writable view of a `Mut` field.
fn p_roots_only(t: Mut Grid) -> Int {
    let k: in t = t.cells
    //~ type[Mut List<Int> in t]
    type?(k)
    add(k, 2)
    let q: in t = t.p
    //~ type[Mut Player in t]
    type?(q)
    q.hp = 1
    return size(t.cells) + t.p.hp
}

fn l_roots_only() -> Int {
    let t = grid()
    let k: in t = t.cells
    //~ type[Mut List<Int> in t]
    type?(k)
    add(k, 2)
    let q: in t = t.p
    //~ type[Mut Player in t]
    type?(q)
    q.hp = 1
    return size(t.cells) + t.p.hp
}

// A full annotation writing the projection.
fn p_full(t: Mut Grid) -> Int {
    let j: Mut List<Int> in t = t.cells
    add(j, 2)
    let n: Str in t = t.name
    //~ type[Str in t]
    type?(n)
    return size(t.cells) + size(n)
}

fn l_full() -> Int {
    let t = grid()
    let j: Mut List<Int> in t = t.cells
    add(j, 2)
    let n: Str in t = t.name
    //~ type[Str in t]
    type?(n)
    return size(t.cells) + size(n)
}

// A written root contains where the value is: another field is refused.
fn p_another_field(t: Mut Grid) -> Int {
    //~ error[proj-local:root-outside]
    let m: Str in t.note = t.name
    //~ error[proj-local:root-outside]
    let r: in t.note = t.cells
    return size(m) + size(r)
}

fn l_another_field() -> Int {
    let t = grid()
    //~ error[proj-local:root-outside]
    let m: Str in t.note = t.name
    //~ error[proj-local:root-outside]
    let r: in t.note = t.cells
    return size(m) + size(r)
}

// A write to the field's contents through its owner ends the view; a write
// through the view, or to a sibling field, does not.
fn p_owner_write(t: Mut Grid) -> Int {
    let k: in t = t.cells
    add(k, 3)
    t.name = "x"
    add(k, 4)
    add(t.cells, 5)
    //~ error[fate-poison:shared-root]
    return size(k)
}

fn l_owner_write() -> Int {
    let t = grid()
    let k: in t = t.cells
    add(k, 3)
    t.name = "x"
    add(k, 4)
    add(t.cells, 5)
    //~ error[fate-poison:shared-root]
    return size(k)
}

// Replacing the field ends the view too.
fn p_replaced(t: Mut Grid) -> Int {
    let k: in t = t.cells
    t.cells = Mut List<Int>()
    //~ error[fate-poison:shared-root]
    return size(k)
}

fn l_replaced() -> Int {
    let t = grid()
    let k: in t = t.cells
    t.cells = Mut List<Int>()
    //~ error[fate-poison:shared-root]
    return size(k)
}

// Moving the viewed field's immutable data while the view is read would be
// a copy: refused, naming `copy`. Re-reading the field itself stays a copy.
fn p_moved_while_viewed(t: Mut Grid) -> Int {
    let n: in t = t.name
    let x = eat(t.name)
    //~ error[fate-partial-move:viewed-copy]
    return x + size(n) + eat(t.name) + size(t.name)
}

fn l_moved_while_viewed() -> Int {
    let t = grid()
    let n: in t = t.name
    let x = eat(t.name)
    //~ error[fate-partial-move:viewed-copy]
    return x + size(n) + eat(t.name) + size(t.name)
}

// The written copy keeps the view.
fn p_copied(t: Mut Grid) -> Int {
    let n: in t = t.name
    let x = eat(copy(t.name))
    return x + size(n)
}

fn l_copied() -> Int {
    let t = grid()
    let n: in t = t.name
    let x = eat(copy(t.name))
    return x + size(n)
}

// So for an unannotated binding over a kept parameter, and a read-only
// alias of an owned local's field, and a whole local.
fn p_alias_moved(t: Grid) -> Int {
    let n = t.name
    let x = eat(t.name)
    //~ error[fate-partial-move:viewed-copy]
    return x + size(n)
}

fn l_alias_moved() -> Int {
    let t = grid()
    let n = t.name
    let x = eat(t.name)
    //~ error[fate-partial-move:viewed-copy]
    return x + size(n)
}

// What follows has no parameter twin: a parameter cannot be moved whole
// while kept, and the rest is not about a field's owner.
fn l_whole_moved() -> Int {
    let s = to_str(3)
    let a = s
    let x = eat(s)
    //~ error[fate-poison:shared-root]
    return x + size(a)
}

// A field handed away inside a loop over the records reads the element
// again, which stays a copy; a loop over the place itself is refused.
struct Rec { name: Str, names: List<Str> }
struct Holder { s: Str }

fn eatl(s: List<Str>) -> Int => !s { return size(s) }

fn records(rs: List<Rec>) -> Int {
    let n = 0
    for r in rs {
        n += eat(r.name)
        n += size(r.name)
    }
    return n
}

fn wider(t: Rec) -> Int {
    let u = t
    let x = eat(t.name)
    return x + size(u.name)
}

fn loop_over_the_place(t: Rec) -> Int {
    let n = 0
    //~ error[fate-partial-move:viewed-copy]
    for _s in t.names {
        n += eatl(t.names)
    }
    return n
}

// Any consuming position copies: a store, a struct literal's field.
fn stored(t: Rec, out: Mut List<Str>) -> Int {
    let n = t.name
    add(out, t.name)
    //~ error[fate-partial-move:viewed-copy]
    return size(n)
}

fn literal(t: Rec) -> Int {
    let n = t.name
    let h = Holder { s: t.name }
    //~ error[fate-partial-move:viewed-copy]
    return size(n) + size(h.s)
}

//--- a_list_of_views_is_stored_where_its_type_names_the_root
// [proj-local-holder] A list of views moves into a store whose type names
// the views' root, a local's or a parameter's, a list's or a map's; a store
// naming the root elsewhere, or another root, does not take it.
fn keep(s: Str) -> Bool { return size(s) > 1 }

fn into(mine: List<Str>, h: Mut List<List<Str in mine>>) -> None {
    let out = filter(mine, keep)
    add(h, out)
}

fn local(mine: List<Str>) -> Int {
    let h = Mut List<List<Str in mine>>()
    let out = filter(mine, keep)
    add(h, out)
    //~ error[flow-use-after-move:consumed]
    return size(h) + size(out)
}

fn into_map(mine: List<Str>) -> Int {
    let m = Mut Map<Int, List<Str in mine>>()
    let out = filter(mine, keep)
    put(m, 1, out)
    return size(m)
}

fn wrong_root(xs: List<Str>, ys: List<Str>) -> Int {
    let hx = Mut List<List<Str in xs>>()
    //~ error[proj-type:root-mismatch]
    into(ys, hx)
    return size(hx)
}

// The key names `mine`, the value does not: the value's type refuses the
// list of views (the key and an owned value are taken).
fn keyed_elsewhere(mine: List<Str>) -> Int {
    let m = Mut Map<Str in mine, List<Str>>()
    let out = filter(mine, keep)
    put(m, get(mine, 0) ?: return 0, List<Str>())
    //~ error[call-resolve:no-overload]
    put(m, get(mine, 0) ?: return 0, out)
    return size(m)
}
