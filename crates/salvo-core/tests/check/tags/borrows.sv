// [tag-claims] [union-unwrap] The borrow checks guard a value whatever its
// tags: a write needs the base to be `Mut`, a consumed value is gone, and a
// view stays tied to what it views, tagged or not. A tag over a `Mut`, a
// borrow or a linear payload is `union-tag-payload:not-yet`, so these are the
// cases a program can write today.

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
    g.n = 1
}

fn nested(g: Good (Bad P)) [] -> None {
    //~ error[struct-mut:immutable-field-assign]
    g.n = 1
}

fn deeper(g: Good P) [] -> None {
    //~ error[struct-mut:immutable-field-assign]
    g.a.b = 1
}

fn compound(g: Good P) [] -> None {
    //~ error[struct-mut:immutable-field-assign]
    g.n += 1
}

fn element(g: Good Array<Int>) [] -> None {
    //~ error[type-array:immutable-write]
    g[0] = 1
}

fn through_a_call(g: Good P) [] -> None {
    //~ error[call-resolve:no-overload]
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
