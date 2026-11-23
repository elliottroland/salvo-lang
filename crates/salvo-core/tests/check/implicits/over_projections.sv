// [proj-generic-lend] [implicit-resolve] A generic implicit over values
// lent from a projection resolves to the element's function: `same`'s `T`
// binds the element `get(hurt, i)` projects, and `contains`'s binds
// `proj(squad) Mut P`; both fills find the program's `eq(a: P, b: P)`, the
// only `eq` over a `P` (std declares none for a struct), so a fill that
// found nothing would be refused.

//--- a_generic_implicit_over_a_projection_finds_the_element_s_function
struct P canbe Mut { name: Str, hp: Int }

fn eq(a: P, b: P) -> Bool => a, b {
    return a.hp == b.hp
}

fn same<T>(a: T, b: T, ?eq: (x: T, y: T) -> Bool) -> Bool => a, b {
    return eq(a, b)
}

fn lent(squad: Mut List<Mut P>) -> None => squad: Mut {
    let hurt = filter(squad, (p) -> p.hp < 5)
    let a = get(hurt, 0) ?: return
    let b = get(hurt, 1) ?: return
    //~ type[proj(squad) Mut P]
    type?(a)
    let _s = same(a, b)
    //~ type[Bool]
    type?(_s)
    let _t = same(get(hurt, 0) ?: unreachable!(), get(hurt, 1) ?: unreachable!())
    let _c = contains(hurt, a)
    //~ type[Bool]
    type?(_c)
}
