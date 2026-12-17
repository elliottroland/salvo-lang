// [rs-mut-field] A binding of a value holding `Mut` elements (`List<Mut P>`,
// a tuple or a struct holding one) is the value it was bound from, never a
// copy: every write through the binding reaches the caller, as on Kotlin,
// where both names are one object.

//--- a_binding_of_mut_elements_handed_to_a_writer_writes_the_callers_value
struct P canbe Mut { n: Int }
struct T { p: Mut P, tag: Int }
struct H { items: List<Mut P> }
struct Box<E> { item: E }

fn inc_all(xs: List<Mut P>) -> None { for p in xs { p.n += 100 } }
fn heal(t: T) -> None { t.p.n += 7 }
fn inc_h(h: H) -> None { for p in h.items { p.n += 1000 } }
fn inc_pair(q: (List<Mut P>, Int)) -> None { for p in q.0 { p.n += 10000 } }
fn inc_box(b: Box<Mut P>) -> None { b.item.n += 5 }

fn alias_list(v: List<Mut P>) -> None {
    let w = v
    inc_all(w)
}
fn alias_mut_list(v: Mut List<Mut P>) -> None {
    let w = v
    inc_all(w)
}
fn alias_struct_field(t: T) -> None {
    let u = t
    heal(u)
}
fn alias_struct_of_list(h: H) -> None {
    let g = h
    inc_h(g)
}
fn alias_tuple(q: (List<Mut P>, Int)) -> None {
    let w = q
    inc_pair(w)
}
fn alias_generic(b: Box<Mut P>) -> None {
    let c = b
    inc_box(c)
}
fn alias_twice(v: List<Mut P>) -> None {
    let w = v
    inc_all(w)
    inc_all(w)
}
fn alias_in_a_loop(v: List<Mut P>) -> None {
    for _i in List(1, 2) {
        let w = v
        inc_all(w)
    }
}
fn alias_then_read(v: List<Mut P>) -> Int {
    let w = v
    inc_all(w)
    return size(w)
}

fn main() [use] -> None {
    use StdConsole()
    let xs = Mut List(Mut P { n: 1 })
    alias_list(xs)
    alias_mut_list(xs)
    alias_twice(xs)
    alias_in_a_loop(xs)
    println(alias_then_read(xs))
    let ys = xs
    inc_all(ys)
    for p in xs { println(p.n) }
    let t = T { p: Mut P { n: 1 }, tag: 0 }
    alias_struct_field(t)
    println(t.p.n)
    let h = H { items: Mut List(Mut P { n: 1 }) }
    alias_struct_of_list(h)
    for p in h.items { println(p.n) }
    let q = (Mut List(Mut P { n: 1 }), 0)
    alias_tuple(q)
    for p in q.0 { println(p.n) }
    let b = Box { item: Mut P { n: 1 } }
    alias_generic(b)
    println(b.item.n)
}
//= stdout
//= 1
//= 801
//= 8
//= 1001
//= 10001
//= 6

//--- a_binding_of_a_struct_field_holding_a_union_of_mut_elements_writes_through
// A struct field of a declared union whose arm holds `Mut` elements: the
// struct parameter is lent mutably and the binding of its field is the field.
struct P canbe Mut { n: Int }
type Verdict<T> = Good T | Bad Str
struct H { v: Verdict<List<Mut P>> }

fn bump(h: H) -> None {
    let v = h.v
    if v is Good v_good { for p in v_good { p.n += 10 } }
}

fn main() [use] -> None {
    use StdConsole()
    let h = H { v: Good(Mut List(Mut P { n: 1 })) }
    bump(h)
    if h.v is Good ps { for p in ps { println(p.n) } }
}
//= stdout
//= 11

//--- a_binding_of_mut_elements_in_a_tuple_an_array_or_a_nested_generic_writes_through
// `Mut P` at a tuple or array position, below a generic struct held by
// another, and in a recursive generic struct.
struct P canbe Mut { n: Int }
struct Box<E> { item: E }
struct Wrap<E> { inner: Box<E>, tag: Int }
struct Node<E> { v: E, rest: List<Node<E>> }

fn inc_tup(t: (Mut P, Int)) -> None { t.0.n += 2 }
fn inc_arr(a: Array<Mut P>) -> None { a[0].n += 4 }
fn inc_wrap(w: Wrap<Mut P>) -> None { w.inner.item.n += 8 }
fn inc_node(x: Node<Mut P>) -> None { x.v.n += 16 }

fn alias_tup(t: (Mut P, Int)) -> None {
    let w = t
    inc_tup(w)
}
fn alias_arr(a: Array<Mut P>) -> None {
    let w = a
    inc_arr(w)
}
fn alias_wrap(x: Wrap<Mut P>) -> None {
    let w = x
    inc_wrap(w)
}
fn alias_node(x: Node<Mut P>) -> None {
    let w = x
    inc_node(w)
}


fn main() [use] -> None {
    use StdConsole()
    let t = (Mut P { n: 0 }, 1)
    alias_tup(t)
    println(t.0.n)
    let a = array_of(Mut P { n: 0 })
    alias_arr(a)
    for p in a { println(p.n) }
    let w = Wrap { inner: Box { item: Mut P { n: 0 } }, tag: 0 }
    alias_wrap(w)
    println(w.inner.item.n)
    let x = Node { v: Mut P { n: 0 }, rest: List<Node<Mut P>>() }
    alias_node(x)
    println(x.v.n)
}
//= stdout
//= 2
//= 4
//= 8
//= 16
