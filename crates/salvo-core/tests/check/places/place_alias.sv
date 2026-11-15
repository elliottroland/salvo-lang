// [let-alias] `ref`/`proj` place aliases: `let pos = ref p.pos` and the
// pattern form `let { ref pos } = p` make `pos` the place itself, so every
// read and write of `pos` is one of `p.pos` and an `is` test narrows the
// place. A `proj` alias only reads. The annotation only checks: a `ref`
// annotation needs a `ref` value, and an alias's annotation says which.

struct Inner canbe Mut {
    n: Int
}

struct P canbe Mut {
    pos: Int
    name: Str
    maybe: Int?
    inner: Mut Inner
}

fn bump(i: Mut Inner) [] -> None => i: Mut {
    i.n = i.n + 1
}

fn eat(p: Mut P) [] -> None => !p {}

fn read(n: Int) [] -> Int => n {
    return n
}

fn accepted(p: Mut P) [] -> None => p: Mut {
    let pos: ref Int = ref p.pos
    pos++
    pos += 2
    pos = read(pos) + 1
    let at: ref(p.pos) Int = ref p.pos
    at = at * 2
    let whole: ref(p) Int = ref p.pos
    whole--
    let { ref maybe, proj name } = p
    if maybe is Int {
        //~ type[Int]
        type?(maybe)
        //~ type[Int]
        type?(p.maybe)
    }
    // The write ends the narrowing, as a write to the place does.
    maybe = None
    //~ type[Int?]
    type?(p.maybe)
    let _len = name.size()
    let inner = ref p.inner
    inner.n = 5
    bump(inner)
    // An alias of an alias's field is a path off the first's root.
    let n = ref inner.n
    n++
    let { inner: { ref n: deep } } = p
    deep--
    // A write to the place itself, or below it, is no reassignment.
    p.inner.n = 1
    let label: proj Str = proj p.name
    let _shown = "${label}"
}

// An alias of one fn is nothing in the next, whose locals are numbered
// afresh: a reassignment and a dot call through a fn-typed parameter there
// are plain.
fn first_alias() [] -> None {
    let q = Mut P { pos: 0, name: "", maybe: None, inner: Mut Inner { n: 0 } }
    let pos = ref q.pos
    pos++
}

fn after_an_alias() [] -> Int {
    let a = 0
    let add = (x: Int, y: Int) -> x + y
    a = 2
    return a + 1.add(2)
}

// An alias with no use is unused.
fn unused_alias(p: Mut P) [] -> None => p: Mut {
    //~ warning[var-unused:never-used]
    let pos = ref p.pos
}

// A `proj` alias reads any base, a `Mut` one or not.
fn read_only(frozen: P) [] -> Int => frozen {
    let name = proj frozen.name
    let { proj inner } = frozen
    return name.size() + inner.n
}

struct Scored canbe Mut {
    cmp: (Int, Int) -> Int
    size: Int
}

// A call of an alias calls the field's value, which a dot call cannot
// reach by name; a call of an alias that holds no fn is no call, even where
// a fn of that name exists.
fn calls(s: Mut Scored, xs: List<Int>) [] -> Int => s: Mut, xs {
    let cmp = ref s.cmp
    let direct = cmp(1, 2)
    //~ error[let-alias:called-by-name]
    let _dotted = 1.cmp(2)
    let size = proj s.size
    //~ error[fn-member-call:not-callable]
    let _n = size(xs)
    return direct + size
}

fn refused(p: Mut P, frozen: P) [] -> None => p: Mut, frozen {
    //~ error[let-alias:annotation-not-alias]
    let _a: ref Int = p.pos
    //~ error[let-alias:annotation-kind]
    let _b: Int = ref p.pos
    //~ error[let-alias:annotation-kind]
    let _c: proj Int = ref p.pos
    //~ error[var-let-infer:annotation-mismatch]
    let _d: ref(p.name) Int = ref p.pos
    //~ error[var-let-infer:annotation-mismatch]
    let _e: ref Str = ref p.pos
    //~ error[let-alias:ref-immutable]
    let _f = ref frozen.pos
    //~ error[let-alias:root-not-local]
    let _g = ref nowhere.pos
    let ro = proj p.pos
    //~ error[let-alias:proj-write]
    ro = 3
    //~ error[let-alias:proj-write]
    ro++
    //~ error[let-alias:proj-write]
    ro += 1
    let view = proj p.inner
    //~ error[let-alias:proj-write]
    view.n = 4
    //~ error[let-alias:ref-through-proj]
    let _deep = ref view.n
    //~ error[ref-handle:plain-projection-mutated]
    bump(view)
    let n = ref p.inner.n
    n++
    //~ error[let-alias:base-reassigned]
    p.inner = Mut Inner { n: 9 }
    //~ error[let-alias:base-reassigned]
    p = Mut P { pos: 0, name: "", maybe: None, inner: Mut Inner { n: 0 } }
}

// A move of the base leaves the alias reading a moved place.
fn moved(p: Mut P) [] -> None => !p {
    let pos = ref p.pos
    eat(p)
    //~ error[flow-use-after-move:consumed]
    pos++
}

// In a `for` head, the element is the place.
fn walk(squad: List<Mut Inner>, frozen: List<Inner>) [] -> None {
    for { ref n } in squad {
        n += 10
    }
    //~ error[let-alias:ref-immutable]
    for { ref n } in frozen {
        n++
    }
}

//--- syntax_and_expansion
struct Inner canbe Mut {
    n: Int
}

struct P canbe Mut {
    pos: Int
    inner: Mut Inner
}

fn make() [] -> Mut P {
    return Mut P { pos: 0, inner: Mut Inner { n: 0 } }
}

fn refused(p: Mut P, t: (Int, Mut P)) [] -> None => p: Mut, t {
    //~ error[let-alias:not-a-place]
    let _a = ref make().pos
    //~ error[let-alias:not-a-place]
    let _b = ref p
    //~ error[let-alias:not-a-place]
    let _c = proj p.pos + 1
    //~ error[let-alias:pattern-nested]
    let { ref inner: { n: _n } } = p
    //~ error[let-alias:pattern-not-a-place]
    let { ref pos: _p1 } = make()
    //~ error[let-alias:pattern-annotated]
    let { ref pos: _p2 }: P = p
    //~ error[let-alias:pattern-in-tuple]
    let (_x, { ref pos: _p3 }) = t
    //~ error[let-alias:pattern-nested]
    let (_y, _z) = ref p.pos
}
