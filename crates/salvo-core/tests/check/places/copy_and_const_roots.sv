//--- a_copy_of_a_view_keeps_its_roots
// [proj-copy-view] `copy` of a view is a view of the same roots, linked to
// them: a write to the root ends the copy as it ends the original.
struct Cursor(r) {
    str: Str in r
    pos: Int
}

fn main() -> None {
    let xs = "${1}hello"
    let c = Cursor { str: xs, pos: 0 }
    let d = copy(c)
    //~ type[Cursor(xs)]
    type?(d)
    let _before = d.str
    xs = "other"
    //~ error[fate-poison:shared-root]
    let _after = d.str
}

//--- a_copy_of_a_view_parameter_keeps_its_slot
// [proj-copy-view] A view parameter's copy is in the parameter's slot, so
// the result may be it.
struct Cursor(r) {
    str: Str in r
    pos: Int
}

fn copied(c: Cursor(?r)) -> Cursor(?r) => c {
    let d = copy(c)
    return d
}

fn main() -> None {
    let xs = "${1}hello"
    let _d = copied(Cursor { str: xs, pos: 0 })
}

//--- a_string_literals_view_is_in_the_constant_root
// [proj-root-const] A view into a string literal is in the constant root,
// `const`: it fits wherever a root is asked, and nothing writes it.
fn main() -> None {
    let xs = "${1}hello"
    let k = substr("hello", 0, 1) ?: ""
    k = substr("other", 1, 2) ?: ""
    // Written as it prints: `Str in const`.
    let o = substr("hey", 0, 1) ?: ""
    //~ type[Str in const]
    type?(o)
    let c: Str in const = o
    let _u = c
    // In `const`, it fits a written root.
    let w: Str in xs = k
    let ls = Mut List<Str in xs>()
    add(ls, substr("hi", 0, 1) ?: unreachable!())
    add(ls, substr(xs, 0, 1) ?: unreachable!())
    let b = substr(xs, 0, 2) ?: substr("zz", 0, 1) ?: ""
    add(ls, b)
    let _n = size(ls) + size(w)
}

//--- a_copy_of_what_holds_a_view_keeps_its_roots
// [proj-copy-view] So does a copy of an optional view, of a list of views,
// and a dot call's.
struct Cursor(r) {
    str: Str in r
    pos: Int
}

fn main() -> None {
    let xs = "${1}hello"
    let c = Cursor { str: xs, pos: 0 }
    let o: Cursor(xs)? = c
    let oc = copy(o)
    //~ type[Cursor(xs)?]
    type?(oc)
    let d = c.copy()
    let ccs = copy(List(c))
    xs = "z"
    //~ error[fate-poison:shared-root]
    let _a = oc
    //~ error[fate-poison:shared-root]
    let _c = d.str
    //~ error[fate-poison:shared-root]
    let _b = ccs
}

//--- a_local_of_literals_views_takes_a_place_later
// [proj-root-const] An inferred local whose roots only the constant root
// gave takes a place's view by assignment: the constant root fits any
// root, so nothing it was read as is lost. A container written with a
// place's root takes literals' views too.
fn main() -> None {
    let xs = "${1}hello"
    let k = substr("hello", 0, 1) ?: ""
    k = substr(xs, 0, 1) ?: ""
    let ls = Mut List<Str in xs>()
    add(ls, substr("hi", 0, 1) ?: "")
    add(ls, substr(xs, 0, 1) ?: "")
    //~ type[Mut NonEmpty List<Str in xs>]
    type?(ls)
    let ms = Mut List(k)
    add(ms, substr(xs, 0, 1) ?: "")
    let ns = Mut List<Str in xs>(substr("a", 0, 1) ?: "")
    add(ns, substr(xs, 0, 1) ?: "")
    let _n = size(ls) + size(ms) + size(ns)
}

//--- an_inferred_container_of_literals_views_keeps_its_roots
// [proj-root-const] [proj-body-roots] An inferred container's roots are its
// initializer's, the constant root's alone here: a place's view stored in
// it later is refused, as any other root is (write the place's root in its
// type, as above).
fn main() -> None {
    let xs = "${1}hello"
    let ns = Mut List(substr("a", 0, 1) ?: "")
    //~ error[proj-type:root-mismatch]
    add(ns, substr(xs, 0, 1) ?: "")
    let ds = Mut List(substr("a", 0, 1) ?: "")
    //~ error[var-no-widen:roots]
    ds = Mut List(substr(xs, 0, 1) ?: "")
    let _n = size(ns) + size(ds)
}

//--- a_copy_of_a_writable_view_is_a_second_writer
// [proj-copy-view] A copy of a writable view writes the view's root: a shape
// change through the copy ends the original, and the two cannot meet in one
// call that may write through either.
struct Cell canbe Mut { v: Int }

struct Dq<T> canbe Mut { items: Mut List<T>, head: Int }

struct Window<T>(d) {
    deque: Mut Dq<T> in d,
    from: Int
}

fn window<T>(d: Mut Dq<T>, from: Int) -> Window<T>(d) {
    return Window { deque: d, from: from }
}

fn both(a: Window<Mut Cell>(?d), b: Window<Mut Cell>(?e)) -> None {
    a.deque.head = 1
    b.deque.head = 2
}

fn main() -> None {
    let q = Mut Dq<Mut Cell> { items: Mut List<Mut Cell>(), head: 0 }
    let w = window(q, 0)
    let d = copy(w)
    //~ type[Window<Mut Cell>(q)]
    type?(d)
    //~ error[proj-independent:two-views]
    both(w, d)
}

fn shape(q: Mut Dq<Mut Cell>) -> None => q: Mut {
    let w = window(q, 0)
    let d = copy(w)
    add(d.deque.items, Mut Cell { v: 1 })
    //~ error[fate-poison:shared-root]
    w.deque.head = 3
}

//--- const_is_reserved
// [proj-root-const] `const` is a keyword: no local may be named so.
fn main() -> None {
    //~ error[syntax-expected:identifier]
    let const = 1
}
