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

fn owned_or_in(xs: List<Str>, keep: Bool) -> Str in xs | Str => xs {
    if keep {
        return get(xs, 0) ?: "none"
    }
    return "owned"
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
    //~ type[Str in xs | Str]
    type?(_o)
}

//--- is_tests_name_roots_exactly
// [proj-mixed] `is Str in xs` names the arm's roots exactly; `is Str in _`
// is the projection arm in any root; a test naming no `in` is the owned arm.
fn owned_or_in(xs: List<Str>, keep: Bool) -> Str in xs | Str => xs {
    if keep {
        return get(xs, 0) ?: "none"
    }
    return "owned"
}

fn tests(xs: List<Str>, ys: List<Str>) -> Int => xs, ys {
    let v = owned_or_in(xs, true)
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
    if v is Str {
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
fn owned_or_in(xs: List<Str>, keep: Bool) -> Str in xs | Str => xs {
    if keep {
        return get(xs, 0) ?: "none"
    }
    return "owned"
}

fn either(a: List<Str>, b: List<Str>, left: Bool) -> Str in (a | b) | Int => a, b {
    if left {
        return get(a, 0) ?: 0
    }
    return get(b, 0) ?: 1
}

fn tests(xs: List<Str>, ys: List<Str>) -> Int => xs, ys {
    let v = owned_or_in(xs, true)
    let n = 0
    if v is Str in xs s {
        //~ type[Str in xs]
        type?(s)
        n = n + size(s)
    }
    if v is Str in None {
        //~ type[Str]
        type?(v)
        n++
    }
    //~ error[proj-mixed:unknown-root]
    if v is Str in ?r {
        n++
    }
    let k = substr("hey", 0, 1) ?: ""
    let u: Str in const | Int = k
    if u is Str in const {
        //~ type[Str in const]
        type?(u)
        n++
    }
    let e = either(xs, ys, true)
    //~ error[is-union:no-arm-matches]
    if e is Str in xs & ys {
        n++
    }
    if e is Str in (xs | ys) {
        n++
    }
    return n
}

//--- canbe_proj_with_a_type_is_one_error
// [proj-type-var] `canbe proj` is refused, and a type written after it is
// read with it: one diagnostic.
//~ error[proj-type-var:canbe-proj]
fn keep<T canbe proj Foo>(xs: List<T>) -> Int => xs {
    return size(xs)
}
