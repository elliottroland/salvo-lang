// [proj-type] A projection is written after its type, `T in root`: `in`
// binds after the type's qualifiers and `?`s and before a union's `|`; an
// unbracketed `in` takes one root, several are bracketed; a chain reads
// innermost first, its links joined by `&`.

struct Player canbe Mut { name: Str, hp: Int }

fn either(a: List<Str>, b: List<Str>, left: Bool) -> (Str in (a | b))? => a, b {
    if left {
        return get(a, 0)
    }
    return get(b, 0)
}

// [union-root] A projection arm is written under its tag.
type Text(l) = View (Str in l) | Owned Str

fn owned_or_in(xs: List<Str>, keep: Bool) -> Text(xs) => xs {
    if keep {
        return View(get(xs, 0) ?: "none")
    }
    return Owned "owned"
}

fn spellings(squad: Mut List<Mut Player>, xs: List<Str>, ys: List<Str>) -> None => squad: Mut {
    let hurt = Mut List<Mut Player in squad>()
    let p = get(squad, 0) ?: return
    add(hurt, p)
    //~ type[Mut Player in squad]
    type?(p)
    let _h = get(hurt, 0)
    //~ type[(Mut Player in squad)?]
    type?(_h)
    let _e = either(xs, ys, true)
    //~ type[(Str in (xs | ys))?]
    type?(_e)
    let _o = owned_or_in(xs, true)
    //~ type[Text(xs)]
    type?(_o)
}

//--- is_tests_name_roots_exactly
// [proj-mixed] `is Str in xs` names the arm's roots exactly; `is Str in _`
// is the projection arm in any root. A value borrowed on one path and
// owned on another is one value, not a union: its roots are not tested.
// (The subjects here join a place and an `Int`, which no declaration holds: the join is refused.)
fn label() -> Str {
    return "owned"
}

fn tests(xs: List<Str>, ys: List<Str>) -> Int => xs, ys {
    //~ error[union-join:none]
    let v = get(xs, 0) ?: 7
    let n = 0
    if v is Str in xs {
        n++
    }
    //~ error[is-union:no-arm-matches]
    if v is Str in ys {
        n++
    }
    if v is Str in _ {
        n++
    }
    if v is Int {
        n++
    }
    let m = get(xs, 0) ?: label()
    //~ error[proj-mixed:is-path]
    if m is Str in xs {
        n++
    }
    //~ error[proj-mixed:unknown-root]
    if v is Str in nosuch {
        n++
    }
    return n
}

//--- a_projection_of_a_projection_is_a_chain
// [proj-type] A chain's links are joined by `&`; `in` over a bracketed
// projection is refused and read as the chain.
fn first(xs: List<Str>) -> Int => xs {
    let ys = Mut List<Str in xs>()
    add(ys, get(xs, 0) ?: unreachable!())
    // [proj-local] A chain's annotation names every link's roots: the
    // value, `Str in xs`, borrows one of them.
    let _w: Str in xs & ys = get(ys, 0) ?: unreachable!()
    // A root outside the chain is still refused.
    let zs = List("z")
    //~ error[proj-local:root-mismatch]
    let _v: Str in xs & ys = get(zs, 0) ?: unreachable!()
    //~ error[proj-type:nested-in]
    let _y: (Str in xs) in ys = get(ys, 0) ?: unreachable!()
    //~ error[proj-type:nested-in]
    let _z: Mut List<Mut (Str in xs) in ys> = Mut List()
    return 0
}

//--- an_optional_projection_is_bracketed
// [proj-type] A `?` right after the roots would read as applying to the
// root: an optional projection is written `(T in xs)?`.
//~ error[proj-type:optional-unbracketed]
fn first(xs: List<Str>) -> Str in xs? => xs {
    return get(xs, 0)
}

//--- in_takes_a_root
// [proj-type] What follows `in` is a root: a local or parameter, a slot,
// `None`, `const`, several bracketed.
//~ error[proj-type:expected-root]
fn first(xs: List<Str>) -> Str in List<Str> => xs {
    return get(xs, 0) ?: unreachable!()
}

//--- a_comma_between_roots_is_refused
// [proj-type] Places one of which a projection may be in are joined by `|`.
//~ error[proj-type:roots-comma]
fn either(a: List<Str>, b: List<Str>) -> (Str in (a, b))? => a, b {
    return get(a, 0)
}

//--- is_tests_bind_and_read_roots_as_types_do
// [proj-mixed] After the roots only a binding may follow; `in None` is no
// projection, as in a type; `in const` is the constant root; a slot names no
// local; a chain is compared link by link, so it is not a one-of link.
fn label() -> Str {
    return "owned"
}

fn either(a: List<Str>, b: List<Str>, left: Bool) -> (Str in (a | b))? => a, b {
    if left {
        return get(a, 0)
    }
    return get(b, 0)
}

fn tests(xs: List<Str>, ys: List<Str>) -> Int => xs, ys {
    //~ error[union-join:none]
    let v = get(xs, 0) ?: 7
    let n = 0
    if v is Str in xs s {
        //~ type[Str in xs]
        type?(s)
        n = n + size(s)
    }
    let w = if n > 2 { label() } else { None }
    if w is Str in None {
        //~ type[Option.Some Str]
        type?(w)
        n++
    }
    //~ error[proj-mixed:unknown-root]
    if v is Str in ?r {
        n++
    }
    //~ error[union-join:none]
    let u = substr("hey", 0, 1) ?: 7
    if u is Str in const {
        //~ type[Str in const]
        type?(u)
        n++
    }
    //~ error[union-join:none]
    let e = either(xs, ys, true) ?: 0
    //~ error[is-union:no-arm-matches]
    if e is Str in xs & ys {
        n++
    }
    if e is Str in (xs | ys) {
        n++
    }
    return n
}

//--- is_tests_name_roots_of_a_join_a_declaration_holds
// [proj-mixed] [union-join] The same tests over a join that stays valid: a declared union over
// the root holding a place beside an owned value; its tag tests name the root exactly.
type Got(l) = Text (Str in l) | Num Int

fn tests(xs: List<Str>, ys: List<Str>, left: Bool) -> Int => xs, ys {
    let g = if left { get(xs, 0) ?: unreachable!() } else { 7 }
    //~ type[Got(xs)]
    type?(g)
    let n = 0
    if g is Text in xs t {
        //~ type[Str in xs]
        type?(t)
        n = n + size(t)
    }
    //~ error[is-union:no-arm-matches]
    if g is Text in ys {
        n++
    }
    if g is Text in _ {
        n++
    }
    if g is Num {
        n++
    }
    //~ error[proj-mixed:unknown-root]
    if g is Text in nosuch {
        n++
    }
    let h = if left { get(xs, 0) ?: unreachable!() } else { get(ys, 0) ?: unreachable!() }
    //~ type[Str in (xs | ys)]
    type?(h)
    return n + size(h)
}
