// [union-root] A union generic over a root (`type Text(l) = View (Str in l) | Owned
// Str`) is written with the roots it views (`Text(xs)`, or a slot a parameter binds,
// `Text(?l)`). A value of it is linked to its roots like a projection: a change to a
// root poisons it, a borrow of a dying local cannot leave in it, and an arm that
// views another root than the type names is refused.

//--- a_root_generic_union
type Text(l) = View (Str in l) | Owned Str

struct Note(r) { text: Text(r), n: Int }

fn pick(xs: List<Str>, b: Bool) -> Text(xs) {
    if b {
        return View(get(xs, 0) ?: unreachable!())
    }
    return Owned "x"
}

fn show(t: Text(?l)) -> Int {
    return when t {
        is View t_view { size(t_view) }
        is Owned t_owned { size(t_owned) }
    }
}

fn read(xs: List<Str>) -> Int {
    let t = pick(xs, true)
    let n = Note { text: pick(xs, false), n: 1 }
    return show(t) + show(n.text) + n.n
}

fn owned_kept(xs: List<Str>) -> Text(xs) {
    let t: Text(xs) = Owned "o"
    return t
}

fn two_roots_join(xs: List<Str>, ys: List<Str>, b: Bool) -> Int {
    let a = pick(xs, true)
    let c = pick(ys, false)
    let d = if b { a } else { c }
    return show(d)
}

//~ error[proj-root-slot:unsaid]
fn no_roots_named(xs: List<Str>) -> Text {
    return Owned "x"
}

//~ error[proj-root-slot:unbound]
fn unbound_slot() -> Text(?l) {
    return Owned "o"
}

fn another_root(xs: List<Str>, ys: List<Str>) -> Int {
    //~ error[proj-root-slot:mismatch]
    let a: Text(xs) = pick(ys, true)
    return show(a)
}

fn a_dying_local(xs: List<Str>) -> Text(xs) {
    let local = List("q")
    //~ error[proj-infer:local-borrow]
    return pick(local, true)
}

fn in_a_struct(xs: List<Str>) -> Note(xs) {
    let local = List("q")
    //~ error[fn-syntax:return-mismatch]
    //~ error[proj-infer:local-borrow]
    return Note { text: pick(local, true), n: 1 }
}

//--- a_change_to_the_root
type Text(l) = View (Str in l) | Owned Str

struct Note(r) { text: Text(r), n: Int }

fn pick(xs: List<Str>, b: Bool) -> Text(xs) {
    if b {
        return View(get(xs, 0) ?: unreachable!())
    }
    return Owned "x"
}

fn show(t: Text(?l)) -> Int {
    return when t {
        is View { 1 }
        is Owned { 2 }
    }
}

fn after_a_call() -> Int {
    let xs = Mut List("a", "b")
    let t = pick(xs, true)
    add(xs, "z")
    //~ error[fate-poison:shared-root]
    return show(t)
}

fn after_a_tag() -> Int {
    let xs = Mut List("a")
    let t = View(get(xs, 0) ?: unreachable!())
    add(xs, "q")
    //~ error[fate-poison:shared-root]
    return show(t)
}

fn narrowed_to_the_view() -> Int {
    let xs = Mut List("a")
    let t = pick(xs, true)
    if t is View t_view {
        add(xs, "b")
        //~ error[fate-poison:shared-root]
        return size(t_view)
    }
    return 0
}

fn in_a_list() -> Int {
    let xs = Mut List("a")
    let all: Mut List<Text(xs)> = Mut List()
    add(all, pick(xs, true))
    add(xs, "b")
    //~ error[fate-poison:shared-root]
    return size(all)
}

fn in_a_struct() -> Int {
    let xs = Mut List("a")
    let n = Note { text: pick(xs, true), n: 1 }
    add(xs, "b")
    //~ error[fate-poison:shared-root]
    return show(n.text)
}

//--- two_roots
type Two(a, b) = A (Str in a) | B (Str in b) | Neither Int

fn both(xs: List<Str>, ys: List<Str>, b: Bool) -> Two(xs, ys) {
    if b {
        return A(get(xs, 0) ?: unreachable!())
    }
    return B(get(ys, 0) ?: unreachable!())
}

fn crossed(xs: List<Str>, ys: List<Str>, b: Bool) -> Two(xs, ys) {
    if b {
        //~ error[type-union:no-arm]
        return A(get(ys, 0) ?: unreachable!())
    }
    return Neither 1
}

fn either_root_poisons() -> Int {
    let xs = Mut List("a")
    let ys = Mut List("b")
    let t = both(xs, ys, true)
    add(ys, "c")
    //~ error[fate-poison:shared-root]
    return when t { is A { 1 } is B { 2 } is Neither { 3 } }
}

//--- a_borrow_that_outlives_its_root
type Text(l) = View (Str in l) | Owned Str
type Two(a, b) = A (Str in a) | B (Str in b) | Neither Int

struct Note(r) { text: Text(r) }

fn pick(xs: List<Str>, b: Bool) -> Text(xs) {
    if b {
        return View(get(xs, 0) ?: unreachable!())
    }
    return Owned "x"
}

fn a_tag_over_a_local(xs: List<Str>) -> Text(xs) {
    let local = List("q")
    //~ error[type-union:no-arm]
    //~ error[proj-infer:local-borrow]
    return View(get(local, 0) ?: unreachable!())
}

fn a_list_of_them(xs: List<Str>) -> List<Text(xs)> {
    let local = List("q")
    let all: Mut List<Text(local)> = Mut List()
    add(all, pick(local, true))
    //~ error[fn-syntax:return-mismatch]
    //~ error[proj-infer:local-borrow]
    return all
}

fn a_struct_of_one(xs: List<Str>) -> Note(xs) {
    let local = List("q")
    let n = Note { text: pick(local, true) }
    //~ error[fn-syntax:return-mismatch]
    //~ error[proj-infer:local-borrow]
    return n
}

fn the_second_root(xs: List<Str>, ys: List<Str>) -> Two(xs, ys) {
    let local = List("q")
    //~ error[type-union:no-arm]
    //~ error[proj-infer:local-borrow]
    return B(get(local, 0) ?: unreachable!())
}

fn a_join_of_roots(xs: List<Str>, ys: List<Str>, c: Bool) -> Text(xs | ys) {
    if c {
        return pick(xs, true)
    }
    return pick(ys, false)
}

//~ error[proj-infer:lends-disagree]
fn a_join_one_root_names(xs: List<Str>, ys: List<Str>, c: Bool) -> Text(xs) {
    if c {
        return pick(xs, true)
    }
    return pick(ys, false)
}

fn show(t: Text(?l)) -> Int {
    return when t {
        is View { 1 }
        is Owned { 2 }
    }
}

fn a_captured_one() -> Int {
    let xs = Mut List("q")
    let t = pick(xs, true)
    let f = () -> show(t)
    add(xs, "z")
    //~ error[fate-poison:shared-root]
    return f()
}

//--- an_actor_message_cannot_carry_one
// [actor-sendable] A union over a root borrows the sender's value, as a view
// struct does, so a message cannot carry it.
type Text(l) = View (Str in l) | Owned Str
type Plain = Good Int | Bad Str

actor effect Peek {
    //~ error[actor-sendable:unsendable-payload]
    send fn text(t: Text(?r)) => !t
    //~ error[actor-sendable:unsendable-payload]
    send fn texts(ts: List<Text(?r)>) => !ts
    send fn plain(p: Plain) => !p
}

//--- a_rooted_declaration_holds_a_join_of_places
// [union-join] Values that name places and differ in type join in a declaration over the
// root: the projection is its arm in the root the join names, an owned value its owned arm.
type Got(l) = Text (Str in l) | Num Int

struct Holder(r) { elem: Str in r }

type Seen(l) = Word (Str in l) | Box Holder(l)

fn main() -> Int {
    let xs = List("a", "b")
    let ys = List("c")
    let n = size(xs)
    let g = if n > 1 { get(xs, 0) ?: unreachable!() } else { 7 }
    //~ type[Got(xs)]
    type?(g)
    let s = if n > 1 { get(ys, 0) ?: unreachable!() } else { Holder { elem: get(xs, 0) ?: unreachable!() } }
    //~ type[Seen(xs | ys)]
    type?(s)
    let _s = s
    let _three = if n > 2 { get(xs, 0) ?: unreachable!() } else { if n > 1 { get(ys, 0) ?: unreachable!() } else { 7 } }
    //~ type[Got(xs | ys)]
    type?(_three)
    let _w = when g {
        is Text { 1 }
        is Num { 2 }
    }
    return n
}

//--- a_join_of_places_of_different_types_needs_a_declared_union
// [union-join] With no declaration over the root that holds them, such a join is refused,
// naming its types; a type written for the value holds it, and values of one type join as they did.
fn main() -> Int {
    let xs = List("a", "b")
    let n = size(xs)
    //~ error[union-join:none]
    let _g = if n > 1 { get(xs, 0) ?: unreachable!() } else { 7 }
    let same = if n > 1 { get(xs, 0) ?: unreachable!() } else { "x" }
    return n + size(same)
}

//--- a_written_type_holds_a_join_of_places
// [union-join] A type written for the value holds the join, as before.
type Got(l) = Text (Str in l) | Num Int

fn main() -> Int {
    let xs = List("a")
    let g: Got(xs) = if size(xs) > 0 { get(xs, 0) ?: unreachable!() } else { 7 }
    let _h = g
    return 0
}
