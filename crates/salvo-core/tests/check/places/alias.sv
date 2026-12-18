// [alias] `alias { str, pos } = p` names the places `p.str` and `p.pos` from
// the statement to the end of its block: every use is the place, written in
// before the checker, so a read, a write, a step, an `is` test and a
// qualifier's value argument through `pos` are ones of `p.pos`. What may be
// written through a name is what may be written through its place. `alias`
// is a keyword only where a statement starts with it and a name follows.

struct Inner canbe Mut {
    n: Int
}

struct P canbe Mut {
    str: Str
    pos: Int
    maybe: Int?
    inner: Mut Inner
}

fn bump(i: Mut Inner) [] -> None => i: Mut {
    i.n = i.n + 1
}

fn shift(p: Mut P, by: Int) [] -> None => p: Mut {
    p.pos = p.pos + by
}

fn reads(p: P) [] -> Int {
    alias { str, pos } = p
    return pos + str.size()
}

fn writes(p: Mut P) [] -> None => p: Mut {
    alias { pos, inner, maybe } = p
    pos = 0
    ++pos
    pos += 2
    p.shift(1)
    inner.n = 5
    bump(inner)
    if maybe is Int {
        //~ type[Option.Some Int]
        type?(maybe)
        //~ type[Option.Some Int]
        type?(p.maybe)
    }
    maybe = None
    //~ type[Int?]
    type?(p.maybe)
}

// Narrowing through a name is narrowing of its place.
fn walk(p: Mut P) [] -> None => p: Mut {
    alias { str, pos } = p
    while ++pos is Idx(str) {
        //~ type[Idx(p.str) Int]
        type?(pos)
        //~ type[Idx(p.str) Int]
        type?(p.pos)
    }
    if pos is Idx(str) {
        let _c = str.char_at(pos)
    }
}

// Renaming, the single form, a field path and an alias of an alias.
fn forms(p: Mut P) [] -> Int => p: Mut {
    alias { str: text, pos: at } = p
    alias n = p.inner.n
    alias { inner } = p
    alias { n: count } = inner
    at = text.size()
    n += 1
    count += 1
    //~ type[Int]
    type?(count)
    return at + n
}

// In force to the end of its block only, in a lambda's body too.
fn blocks(p: Mut P, xs: List<Int>) [] -> Int => p: Mut {
    if p.pos > 0 {
        alias { pos } = p
        pos = 0
    }
    alias { pos } = p
    let total = xs.map((x: Int) -> Int { return x + pos })
    return total.size()
}

struct Pair {
    pair: (Int, Str)
}

fn tuples(q: Pair) [] -> Int {
    alias first = q.pair.0
    return first
}

// A struct literal's shorthand reads the place.
struct At {
    pos: Int
}

fn shorthand(p: P) [] -> At {
    alias { pos } = p
    return At { pos }
}

// A type's root naming an alias is the variable its place is reached from.
struct Named {
    str: Str
}

fn rooted(n: Named) [] -> Int {
    alias s = n.str
    let t: Str in s = s
    return t.size()
}

fn names() [] -> Int {
    let alias = 2
    return alias + 1
}

//--- read_only
// A place reached read-only cannot be written through its name.
struct P canbe Mut {
    pos: Int
}

fn f(p: P) [] -> Int {
    alias { pos } = p
    //~ error[struct-mut:immutable-field-assign]
    pos = 1
    return pos
}

//--- not_a_place
struct P {
    pos: Int
}

fn make() [] -> P {
    return P { pos: 0 }
}

fn f() [] -> Int {
    //~ error[alias:not-a-place]
    alias { pos } = make()
    return pos + pos
}

//--- dynamic_step
struct P {
    xs: List<Int>
}

fn f(p: P) [] -> Int {
    //~ error[alias:dynamic-step]
    alias x = p.xs[0]
    return x
}

//--- unknown_field
struct P {
    pos: Int
}

fn f(p: P) [] -> Int {
    //~ error[struct-field-resolve:no-field]
    alias { pso } = p
    return pso
}

//--- unused
struct P {
    pos: Int
    tag: Int
}

fn f(p: P) [] -> Int {
    //~ warning[alias:unused]
    alias { pos, tag } = p
    return pos
}

//--- shadowing
// Aliases follow `let`'s rule: a name is bound once in a scope.
struct P {
    pos: Int
    tag: Int
}

fn shadows_a_local(p: P) [] -> Int {
    let pos = 1
    //~ error[var-no-shadow:already-declared]
    alias { pos } = p
    return pos
}

fn shadowed_by_a_let(p: P) [] -> Int {
    alias { tag } = p
    //~ error[var-no-shadow:already-declared]
    let tag = 2
    return tag
}

fn twice(p: P) [] -> Int {
    //~ error[var-no-shadow:already-declared]
    alias { pos, tag: pos } = p
    return pos
}

fn itself(p: P) [] -> Int {
    //~ error[alias:names-itself]
    alias { p } = p
    return 0
}

//--- every_binding_form_is_refused
// Each way of binding a name meets an alias's name as `let` would.
struct P canbe Mut {
    pos: Int
    maybe: Int?
    xs: List<Int>
}

fn lambda_param(p: P) [] -> Int {
    alias { pos } = p
    //~ error[var-no-shadow:already-declared]
    let f = (pos: Int) -> Int { return 1 }
    return f(pos)
}

fn is_binding(p: P, o: Int?) [] -> Int {
    alias { pos } = p
    //~ error[var-no-shadow:already-declared]
    if o is Int pos {
        return 1
    }
    return pos
}

fn for_pattern(p: P) [] -> Int {
    alias { pos } = p
    let total = 0
    //~ error[var-no-shadow:already-declared]
    for pos in p.xs {
        total += 1
    }
    return total + pos
}

fn nested(p: P, q: P) [] -> Int {
    alias { pos } = p
    if pos > 0 {
        //~ error[var-no-shadow:already-declared]
        //~ warning[alias:unused]
        alias { pos } = q
    }
    return pos
}

effect Counter {
    fn bump() -> Int
}

struct C canbe Mut {
    n: Int
}

handler Count for Counter {
    state {
        c: Mut C = Mut C { n: 0 }
        n: Int = 0
    }

    fn bump() -> Int {
        //~ error[var-no-shadow:already-declared]
        alias { n } = c
        return n
    }
}

//--- member_call
// `x.f()` is the call `f(x)`: it does not call an alias's fn-typed place.
struct Cfg {
    f: (Int) -> Int
}

fn f(x: Int) [] -> Int {
    return x + 100
}

fn g(cfg: Cfg) [] -> Int {
    alias { f } = cfg
    //~ error[alias:member-call]
    return 3.f() + f(3)
}

//--- reported_once
// A field the place lacks and an unknown root are reported at the statement
// only, a loop body's re-walk included.
struct P canbe Mut {
    pos: Int
}

fn field(p: Mut P, o: Int?) [] -> Int => p: Mut {
    let m = o
    while m is Int {
        //~ error[struct-field-resolve:no-field]
        alias { pso } = p
        pso = 1
        m = None
    }
    return 0
}

fn root() [] -> Int {
    //~ error[name-ident-resolve:unknown]
    alias { pos } = pp
    return pos + pos
}

fn single_root() [] -> Int {
    //~ error[name-ident-resolve:unknown]
    alias s = qq
    return s + s
}

struct Q {
    pair: (Int, Int)
}

fn tuple_step(q: Q) [] -> Int {
    //~ error[expr-tuple-index:out-of-range]
    alias x = q.pair.5
    return x + x
}
