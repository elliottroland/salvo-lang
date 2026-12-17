// [tag-claims] [union-unwrap] The borrow checks guard a value whatever its
// tags: a write needs the base to be `Mut`, a consumed value is gone, a linear
// payload is owed, and a view stays tied to what it views, tagged or not. Each
// case from `writes_and_mut_through_a_tag` on is a program written twice, plain
// and tagged, that reports the same diagnostics in both spellings; the tagged
// one is kept here.

//--- a_write_through_an_immutable_tagged_base_is_refused
type Verdict<T> = Good T | Bad T

struct Inner canbe Mut {
    b: Int
}

struct P canbe Mut {
    n: Int,
    items: List<Int> canbe Mut,
    a: Inner canbe Mut
}

fn field(g: Good P) [] -> None {
    //~ error[struct-mut:immutable-field-assign]
    //~ error[union-arm-reading:payload-read]
    g.n = 1
}

fn nested(g: Good (Bad P)) [] -> None {
    //~ error[struct-mut:immutable-field-assign]
    //~ error[union-arm-reading:payload-read]
    g.n = 1
}

fn deeper(g: Good P) [] -> None {
    //~ error[struct-mut:immutable-field-assign]
    //~ error[union-arm-reading:payload-read]
    g.a.b = 1
}

fn compound(g: Good P) [] -> None {
    //~ error[struct-mut:immutable-field-assign]
    //~ error[union-arm-reading:payload-read]
    g.n += 1
}

fn element(g: Good Array<Int>) [] -> None {
    //~ error[type-array:immutable-write]
    //~ error[union-arm-reading:payload-read]
    g[0] = 1
}

fn through_a_call(g: Good P) [] -> None {
    //~ error[call-resolve:no-overload]
    //~ error[union-arm-reading:payload-read]
    g.items.add(1)
}

fn plain_control(g: P) [] -> None {
    //~ error[struct-mut:immutable-field-assign]
    g.n = 1
}

//--- a_tagged_value_where_mut_is_required_is_refused
type Verdict<T> = Good T

struct P canbe Mut {
    n: Int
}

fn grow(x: Mut List<Int>) [] -> None => x: Mut { }

fn touch(x: Mut P) [] -> None => x: Mut { }

fn list(g: Good List<Int>) [] -> None {
    //~ error[call-resolve:no-overload]
    grow(g)
}

fn record(g: Good P) [] -> None {
    //~ error[call-resolve:no-overload]
    touch(g)
}

//--- a_tagged_value_read_after_a_move
// A tag application holds its payload: it consumes a moved payload and is
// tied to a shared one, as the payload alone is.
type Verdict<T> = Good T

fn eat(s: Str) [] -> None => !s { }

fn consumed_through_the_tag(s: Str) [Console] -> None => !s {
    let g = Good s
    eat(g)
    //~ error[flow-use-after-move:consumed]
    println("${g}")
}

fn consumed_under_the_tag(s: Str) [Console] -> None => !s {
    let g = Good s
    eat(s)
    //~ error[fate-poison:shared-root]
    println("${g}")
}

fn consumed_under_a_call_form_tag(s: Str) [Console] -> None => !s {
    let g = Good(s)
    eat(s)
    //~ error[fate-poison:shared-root]
    println("${g}")
}

fn read_beside_the_tag() [Console] -> None {
    let s = "a"
    let g = Good s
    println("${s}${g}")
}

fn the_same_without_a_tag(s: Str) [Console] -> None => !s {
    let g = s
    eat(s)
    //~ error[fate-poison:shared-root]
    println("${g}")
}

//--- a_tagged_view_stays_tied_to_what_it_views
// A struct with roots may sit in a tag: the tag holds the view, so the call
// rule and the poison of a changed root reach through it.
type Verdict<T> = Good T

struct Win(s) {
    xs: List<Int> in s,
    pos: Int
}

fn pos(w: Win(?r)) [] -> Int => w { return w.pos }

fn grow(s: Mut List<Int>, w: Win(?r)) [] -> None => s: Mut, w {
    add(s, 1)
}

fn into_the_call(s: Mut List<Int>) [] -> None => s: Mut {
    //~ error[proj-independent:shared]
    grow(s, Good(Win { xs: s, pos: 0 }))
}

fn from_a_local(s: Mut List<Int>) [] -> None => s: Mut {
    let w = Good(Win { xs: s, pos: 0 })
    //~ error[proj-independent:shared]
    grow(s, w)
}

fn after_the_root_changed(s: Mut List<Int>) [] -> Int => s: Mut {
    let w = Good(Win { xs: s, pos: 0 })
    add(s, 3)
    //~ error[fate-poison:shared-root]
    return pos(w)
}

fn the_same_without_a_tag(s: Mut List<Int>) [] -> None => s: Mut {
    //~ error[proj-independent:shared]
    grow(s, Win { xs: s, pos: 0 })
}

//--- a_key_holding_a_mut_field_through_a_tag_is_refused
// [generic-canbe-mut] A keyed container's key never holds `Mut`, below a tag
// as anywhere.
type Verdict<T> = Good T

struct Player canbe Mut {
    hp: Int
}

struct Holder {
    p: Mut Player
}

fn hash(h: Holder) [] -> Long { return 1 }

fn eq(a: Holder, b: Holder) [] -> Bool { return true }

fn tagged() [] -> None {
    //~ error[generic-canbe-mut:binds-mut]
    let s = Mut Set<Good Holder>()
    let _n = size(s)
}

fn plain() [] -> None {
    //~ error[generic-canbe-mut:binds-mut]
    let s = Mut Set<Holder>()
    let _n = size(s)
}

//--- a_group_says_the_claims_of_its_type
// [qual-group] [tag-claims] A parameter written `NonEmpty (Mut List<Int>)` is
// the one written `NonEmpty Mut List<Int>`: it is `Mut`, so a call drops what
// the call may write, as the flat form's does. (The grouped form was read as
// not `Mut` by the contracts, which is how a tag over a `Mut` payload,
// `Good (Mut List<Int>)`, is written.)
fn push_grouped(xs: NonEmpty (Mut List<Int>)) [] -> None {
    add(xs, 1)
}

fn push_flat(xs: NonEmpty Mut List<Int>) [] -> None {
    add(xs, 1)
}

fn first_of(xs: NonEmpty List<Int>) [] -> Int {
    return first(xs)
}

fn grouped() [] -> Int {
    let ws = Mut List(1)
    if ws is NonEmpty {
        push_grouped(ws)
        //~ error[call-resolve:no-overload]
        return first_of(ws)
    }
    return 0
}

fn flat() [] -> Int {
    let ws = Mut List(1)
    if ws is NonEmpty {
        push_flat(ws)
        //~ error[call-resolve:no-overload]
        return first_of(ws)
    }
    return 0
}

//--- a_step_drops_the_claims_of_a_tagged_value
// [var-drop-assign] `i++` makes a new value: the claims about the old one go,
// under a tag as without it.
type Verdict<T> = Good T

qualifier Pos for Int {
    fn qualifies(n: Int) -> Bool {
        return n > 0
    }
}

fn takes_tagged(n: Good Pos Int) [] -> Int { return 1 }

fn takes_plain(n: Pos Int) [] -> Int { return 1 }

fn tagged(n: Good Pos Int) [] -> Int {
    let i = n
    i++
    //~ error[call-resolve:no-overload]
    return takes_tagged(i)
}

fn plain(n: Pos Int) [] -> Int {
    let i = n
    i++
    //~ error[call-resolve:no-overload]
    return takes_plain(i)
}

fn unstepped(n: Good Pos Int) [] -> Int {
    let i = n
    return takes_tagged(i)
}

//--- writes_and_mut_through_a_tag
type Verdict<T> = Good T | Bad T

struct Inner canbe Mut {
    b: Int
}

struct P canbe Mut {
    n: Int,
    items: List<Int> canbe Mut,
    a: Inner canbe Mut
}

fn need(x: Mut List<Int>) [] -> None => x: Mut { }
fn need_p(x: Mut P) [] -> None => x: Mut { }
fn read_p(x: P) [] -> Int { return x.n }

//~ error[struct-mut:immutable-field-assign]
//~ error[union-arm-reading:payload-read]
fn w_field_i(g: Good P) [] -> Int { g.n = 1
 return 1 }
//~ error[struct-mut:immutable-field-assign]
//~ error[union-arm-reading:payload-read]
fn w_nested_i(g: Good P) [] -> Int { g.a.b = 1
 return 1 }
//~ error[struct-mut:immutable-field-assign]
//~ error[union-arm-reading:payload-read]
fn w_compound_i(g: Good P) [] -> Int { g.n += 1
 return 1 }
//~ error[call-resolve:no-overload]
//~ error[union-arm-reading:payload-read]
fn w_call_i(g: Good P) [] -> Int { g.items.add(1)
 return 1 }
//~ error[union-arm-reading:payload-read]
fn w_field_m(g: Good Mut P) [] -> Int { g.n = 1
 return 1 }
//~ error[union-arm-reading:payload-read]
fn w_nested_m(g: Good Mut P) [] -> Int { g.a.b = 1
 return 1 }
//~ error[union-arm-reading:payload-read]
fn w_compound_m(g: Good Mut P) [] -> Int { g.n += 1
 return 1 }
//~ error[union-arm-reading:payload-read]
fn w_call_m(g: Good Mut P) [] -> Int { g.items.add(1)
 return 1 }
//~ error[call-resolve:no-overload]
fn w_add_i(g: Good List<Int>) [] -> Int { add(g, 1)
 return 1 }
//~ error[union-arm-reading:payload-read]
fn w_add_m(g: Good Mut List<Int>) [] -> Int { add(g, 1)
 return 1 }
//~ error[call-resolve:no-overload]
fn p_plain(g: Good List<Int>) [] -> Int { need(g)
 return 1 }
//~ error[union-arm-reading:payload-read]
fn p_mut(g: Good Mut List<Int>) [] -> Int { need(g)
 return 1 }
//~ error[union-arm-reading:payload-read]
fn p_mut_p(g: Good Mut P) [] -> Int { need_p(g)
 return 1 }
//~ error[call-resolve:no-overload]
fn p_plain_p(g: Good P) [] -> Int { need_p(g)
 return 1 }
//~ error[union-arm-reading:payload-read]
fn p_read(g: Good Mut P) [] -> Int { return read_p(g) }

//--- a_tagged_alias_of_a_list_element
type Verdict<T> = Good T | Bad T

fn drop_first(list: Mut List<Str>, t: Str) [Console] -> None => list: Mut, t {
    remove_first(list)
    println(t)
}
fn add_to(a: Mut List<Str>, b: List<Str>) -> None => a: Mut, b { add(a, "x") }
fn eat_after(t: Str, list: List<Str>) [Console] -> None => !list, t { println(t) }

//~ error[proj-independent:shared]
//~ error[union-arm-reading:payload-read]
//~ error[union-arm-reading:payload-read]
fn al1(g: Good Mut List<Str>) -> None { add_to(g, g) }
//~ error[union-arm-reading:payload-read]
//~ error[union-arm-reading:payload-read]
fn al1b(g: Good Mut List<Str>, h: Good Mut List<Str>) -> None { add_to(g, h) }
fn al2() [Console] -> None {
    let ws = Mut List("a", "b")
    let g = Good(get(ws, 0) ?: unreachable!())
    //~ error[proj-independent:shared]
    drop_first(ws, g)
}
fn al3() [Console] -> None {
    let ws = Mut List("a", "b")
    //~ error[proj-independent:shared]
    drop_first(ws, Good(get(ws, 0) ?: unreachable!()))
}
fn al4() [Console] -> None {
    let vs = List("e")
    //~ error[proj-independent:shared]
    eat_after(Good(get(vs, 0) ?: unreachable!()), vs)
}
fn al5() [Console] -> None {
    let ws = Mut List("a", "b")
    let g = Good(get(ws, 0) ?: unreachable!())
    remove_first(ws)
    //~ error[fate-poison:shared-root]
    println(g)
}
fn al6() [Console] -> None {
    let ws = Mut List("a", "b")
    let g = Good ws
    add(g, "c")
    //~ error[fate-move-mode:bound-away]
    println("${ws}")
}
fn al7() [Console] -> None {
    let ws = Mut List("a", "b")
    let g = Good ws
    println("${g}")
}

//--- a_tagged_value_moved
type Verdict<T> = Good T | Bad T

fn consume(s: Str) [] -> None => !s { }
fn keep(s: Str) [] -> Int { return 1 }

fn mv1() [Console] -> None {
    let s = "a"
    let g = Good s
    consume(g)
    //~ error[flow-use-after-move:consumed]
    println("${g}")
}
fn mv2() [Console] -> None {
    let s = "a"
    let g = Good s
    consume(s)
    //~ error[fate-poison:shared-root]
    println("${g}")
}
fn mv3() [Console] -> None {
    let s = "a"
    //~ warning[var-unused:never-used]
    let g = Good s
    println("${s}")
}
fn mv4() [Console] -> None {
    let s = "a"
    //~ warning[var-unused:never-used]
    let g = Good(s)
    println("${s}")
}
fn mv5() [Console] -> None {
    let s = "a"
    let t = Good(s)
    consume(s)
    //~ error[fate-poison:shared-root]
    println("${t}")
}
//~ error[deduce-default:kept-by-default-moved]
fn mv6(s: Good Str) [Console] -> None {
    //~ error[union-arm-reading:payload-read]
    consume(s)
    //~ error[union-arm-reading:payload-read]
    println("${s}")
}
//~ error[deduce-default:kept-by-default-moved]
fn mv7(s: Good Str) [Console] -> None {
    let t = s
    //~ error[union-arm-reading:payload-read]
    consume(s)
    //~ error[union-arm-reading:payload-read]
    println("${t}")
}

//--- a_tagged_linear_value
type Verdict<T> = Good T | Bad T

linear struct Handle {
    id: Int
}
fn close(h: Handle) [] -> None => !h { }
fn lin1(h: Handle) [] -> None => !h {
    //~ warning[var-unused:never-used]
    let g = Good h
}
fn lin2(h: Handle) [] -> None => !h {
    let g = Good h
    close(g)
}
fn lin3(h: Handle) [] -> None => !h {
    let g = Good h
    close(g)
    //~ error[flow-use-after-move:consumed]
    close(g)
}
fn lin4(g: Good Handle) [] -> None => !g { }
fn lin5(g: Good Handle) [] -> None { }
//~ error[union-arm-reading:payload-read]
fn lin6(g: Good Handle) [] -> None => !g { close(g) }
fn lin7(h: Handle) [] -> None => !h {
    //~ warning[var-unused:never-used]
    //~ error[ir-linear-check:leak-at-exit]
    let xs = List(Good h)
}
fn lin8(g: Good Handle) [] -> Int => !g { return 1 }
fn lin9(g: Good Handle, c: Bool) [] -> None => !g {
    //~ error[union-arm-reading:payload-read]
    if c { close(g) }
}
fn lin10(h: Handle) [] -> Good Handle => !h {
    return Good h
}
fn lin11(h: Handle) [] -> None => !h {
    let g = Good h
    let k = g
    close(k)
}
fn lin12(h: Handle) [] -> None => !h {
    close(h)
    //~ warning[var-unused:never-used]
    //~ error[flow-use-after-move:consumed]
    let g = Good h
}

//--- a_group_over_a_tagged_mut
type Verdict<T> = Good T | Bad T

//~ error[union-arm-reading:payload-read]
fn grp1(g: Good (Mut List<Int>)) [] -> None => g: Mut { add(g, 1) }
//~ error[union-arm-reading:payload-read]
fn grp2(g: Good (Mut List<Int>)) [] -> None { add(g, 1) }
//~ error[union-arm-reading:payload-read]
fn grp3(g: Good Mut List<Int>) [] -> None { add(g, 1) }
//~ error[call-resolve:no-overload]
//~ error[deduce-gained:qualifier-not-established]
fn grp4(g: Good List<Int>) [] -> None => g: Mut { add(g, 1) }
//~ error[union-arm-reading:payload-read]
fn inferred(g: Good Mut List<Int>) [] -> None { add(g, 1) }
fn caller(g: Good Mut List<Int>) [] -> None => g: Mut {
    grp1(g)
    grp2(g)
    grp3(g)
}
fn caller2() [] -> None {
    let xs = Mut List(1)
    grp1(Good xs)
    add(xs, 2)
}

//--- arrays_sets_and_copies_under_a_tag
type Verdict<T> = Good T | Bad T

struct P canbe Mut {
    n: Int,
    items: List<Int> canbe Mut
}
//~ error[type-array:immutable-write]
//~ error[union-arm-reading:payload-read]
fn arr_i(g: Good Array<Int>) [] -> Int { g[0] = 1
 return 1 }
//~ error[union-arm-reading:payload-read]
fn arr_m(g: Good Mut Array<Int>) [] -> Int { g[0] = 1
 return 1 }
//~ error[call-resolve:no-overload]
fn set_i(g: Good List<Int>) [] -> Int { set(g, 0, 1)
 return 1 }
//~ error[call-resolve:no-overload]
fn set_m(g: Good Mut List<Int>) [] -> Int { set(g, 0, 1)
 return 1 }
fn pat_m(g: Good Mut P) [] -> Int {
    //~ error[union-arm-reading:payload-read]
    let { n } = g
    return n
}
fn cp_i(g: Good P) [] -> Int {
    //~ warning[var-unused:never-used]
    //~ error[union-arm-reading:payload-read]
    let c = copy(g)
    return 1
}
fn cp_m(g: Good Mut P) [] -> Int {
    //~ warning[var-unused:never-used]
    //~ error[union-arm-reading:payload-read]
    let c = copy(g)
    return 1
}
fn cp_m2(g: Good Mut P) [] -> Int {
    let c = Mut P { n: 1, items: Mut List(1) }
    c.n = 2
    return 1
}
fn mv_into(g: Good Mut P) [] -> Good Mut P => !g { return g }
fn mv_twice(g: Good Mut P) [] -> None => !g {
    //~ warning[var-unused:never-used]
    let a = g
    //~ warning[var-unused:never-used]
    let b = g
}
//~ error[deduce-default:kept-by-default-moved]
fn drop_mut(g: Good Mut P) [] -> Good P {
    return g
}
fn drop_mut2(g: Good Mut P) [] -> Good P {
    //~ error[fate-move-mode:kept-mutable]
    return g ::
}
fn elem_mut(g: Good Mut P) [] -> Int {
    //~ warning[var-unused:never-used]
    let h: Good P = g
    return 1
}

//--- keys_and_views_under_a_tag
type Verdict<T> = Good T | Bad T

struct Win(s) { xs: List<Int> in s, pos: Int }
struct Player canbe Mut { hp: Int }
struct Holder { p: Mut Player }
fn hash(h: Holder) [] -> Long { return 1 }
fn eq(a: Holder, b: Holder) [] -> Bool { return true }
//~ error[proj-root-slot:unsaid]
fn rd(w: Win) [] -> Int { return w.pos }
//~ error[proj-root-slot:unsaid]
fn tl(s: Mut List<Int>, w: Win) [] -> None => s: Mut, w { add(s, 1) }
fn v1() [] -> None {
    let s = Mut List(1, 2)
    let w = Good(Win { xs: s, pos: 0 })
    add(s, 3)
    let _a = rd(w)
}
fn v2() [] -> None {
    let s = Mut List(1, 2)
    //~ error[proj-independent:shared]
    tl(s, Good(Win { xs: s, pos: 0 }))
}
fn v3() [] -> None {
    let s = Mut List(1, 2)
    let w = Good(Win { xs: s, pos: 0 })
    //~ error[proj-independent:shared]
    tl(s, w)
}
fn k1() [] -> None {
    //~ error[generic-canbe-mut:binds-mut]
    let s = Mut Set<Good Holder>()
    let _n = size(s)
}
fn k2() [] -> None {
    //~ error[generic-canbe-mut:binds-mut]
    let s = Mut Set<Holder>()
    let _n = size(s)
}

//--- a_tagged_claim_on_a_mut_struct
type Verdict<T> = Good T | Bad T

struct P canbe Mut { hp: Int }
qualifier Healthy for P {
    fn qualifies(p: P) -> Bool {
        return p.hp > 0
    }
}
struct S canbe Mut { inner: Good Healthy Mut P, n: Int }
fn fresh() -> Good Healthy Mut P {
    let p = Mut P { hp: 5 }
    if p is Healthy {
        return Good(p)
    }
    unreachable!()
}
fn bump(p: Mut P) -> None => p: Mut {
    p.hp = -1
}
fn direct1(s: Mut S) -> None => s: Mut {
    //~ error[proj-write-own-state:declared-field]
    //~ error[union-arm-reading:payload-read]
    s.inner.hp = -1
}
fn direct2(s: Mut S) -> None => s: Mut {
    //~ error[proj-write-own-state:declared-field]
    //~ error[union-arm-reading:payload-read]
    s.inner.hp++
}
fn direct3(s: Mut S) -> None => s: Mut {
    //~ error[proj-write-own-state:declared-field]
    //~ error[union-arm-reading:payload-read]
    bump(s.inner)
}
fn assigned(s: Mut S) -> None => s: Mut {
    s.inner = fresh()
}
fn assigned2(s: Mut S) -> None => s: Mut {
    //~ error[var-no-widen:assign-mismatch]
    s.inner = Good(Mut P { hp: 1 })
}

//--- a_tagged_linear_value_in_a_branch
type Verdict<T> = Good T | Bad T

linear struct Handle {
    id: Int
}
//~ error[linear-composite:field]
struct Box { h: Good Handle }
fn c1(xs: List<Good Handle>) [] -> None { }
fn c2(h: Handle) [] -> None => !h {
    //~ warning[var-unused:never-used]
    let b = Box { h: Good(h) }
}
fn c3(h: Good Handle) [] -> None => !h {
    //~ warning[var-unused:never-used]
    //~ error[ir-linear-check:leak-at-exit]
    let t = (1, h)
}
fn c4(h: Handle) [] -> None => !h {
    //~ warning[var-unused:never-used]
    let o: (Good Handle)? = Good(h)
}

//--- narrowing_a_tagged_payload
type Verdict<T> = Good T | Bad T

fn first_of(xs: Good NonEmpty List<Int>) [] -> Int { return 1 }
fn n2(g: Good List<Int>) [] -> Int {
    if g is NonEmpty {
        let _a = 1
    }
    //~ error[call-resolve:no-overload]
    return first_of(g)
}
fn n3(g: Good List<Int>) [] -> Int {
    if g !is NonEmpty {
        return 0
    }
    return first_of(g)
}
fn n4(c: Bool, g: Good List<Int>) [] -> Int {
    if c {
        if g is NonEmpty {
            return first_of(g)
        }
    }
    return 0
}
fn n5(g: Good List<Int>, h: Good List<Int>) [] -> Int {
    let k = g
    if h is NonEmpty {
        k = h
    }
    //~ error[call-resolve:no-overload]
    return first_of(k)
}
fn n6(g: Good List<Int>) [] -> Int {
    let k = g
    if k is NonEmpty {
        k = g
    }
    //~ error[call-resolve:no-overload]
    return first_of(k)
}
fn n7(n: Good Int) [] -> Int {
    let i = n
    //~ error[union-arm-reading:payload-read]
    i++
    //~ error[union-arm-reading:payload-read]
    return i
}
