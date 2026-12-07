// An owned value is not a place: where the type says the answer is a
// `T in …` the call binds to a root, a copy, a computed value or a named
// one answered there is in none of the caller's places
// [proj-mixed] [proj-readonly-return] [proj-root-slot].

//--- a_body_answering_a_copy_at_its_slot_is_refused
// [proj-mixed] [proj-root-slot] `pick` answers a place in what `a` and `b`
// are in; a copy of either is in neither (moved here from the Rust emit
// data, where it was refused only by the backend).
struct Player canbe Mut { name: Str, hp: Int }

fn pick<T>(a: T in ?r, b: T in ?r, first: Bool) -> T in ?r {
    if first {
        //~ error[proj-type:owned-value]
        return copy(a)
    }
    //~ error[proj-type:owned-value]
    return copy(b)
}

fn one(squad: Mut List<Mut Player>, c: Bool) [use] -> None {
    use StdConsole()
    let a = get(squad, 0) ?: return
    let b = get(squad, 1) ?: return
    let w = pick(a, b, c)
    w.hp = 50
    println(w.name)
}

//--- a_copy_reached_through_a_helper_is_refused_in_the_helper
// [proj-mixed] [proj-root-slot] The refusal is `helper`'s: `pick` and
// `outer` answer what `helper` answers, and raise nothing of their own.
struct Player canbe Mut { name: Str, hp: Int }

fn helper<T>(x: T in ?s) -> T in ?s {
    //~ error[proj-type:owned-value]
    return copy(x)
}

fn pick<T>(a: T in ?r) -> T in ?r {
    return helper(a)
}

fn outer(squad: Mut List<Mut Player>) [use] -> None {
    use StdConsole()
    let a = get(squad, 0) ?: return
    let w = pick(a)
    w.hp = 50
    println(w.hp)
}

//--- a_fn_value_s_owned_answer_and_a_consumed_value_are_refused
// [proj-mixed] [proj-readonly-return] `f` answers an owned `T`, and `d` is
// the caller's value moved in: neither is a place in what `x` is in.
fn h2<T>(x: T in ?s, f: (y: T) -> T) -> T in ?s {
    //~ error[proj-type:owned-value]
    return f(x)
}

fn h5<T>(x: T in ?s, d: T) -> T in ?s
=> !d {
    //~ error[proj-type:owned-value]
    return d
}

//--- a_join_with_an_owned_arm_is_refused
// [proj-mixed] [proj-root-slot] A pick or an `if` joining the place with a
// copy answers an owned value on one path.
fn pk<T>(a: T in ?r, b: (T in ?r)?) -> T in ?r {
    //~ error[proj-type:owned-value]
    return b ?: copy(a)
}

fn pi<T>(a: T in ?r, c: Bool) -> T in ?r {
    //~ error[proj-type:owned-value]
    return if c { a } else { copy(a) }
}

//--- a_named_fn_answering_an_owned_value_is_refused
// [proj-mixed] [proj-root-slot] `copy` given where `h3` takes a fn
// answering a place in `squad`: its `T` is the element its slot is over,
// owned. A fn answering its argument itself (`same`) is the place.
struct Player canbe Mut { name: Str, hp: Int }

fn h3<T>(x: T in ?s, f: (y: T in ?s) -> T in ?s) -> T in ?s {
    return f(x)
}

fn same<T>(y: T in ?r) -> T in ?r {
    return y
}

fn copied(squad: Mut List<Mut Player>) -> None {
    let a = get(squad, 0) ?: unreachable!()
    //~ error[proj-type:owned-value]
    let w = h3(a, copy)
    w.hp = 1
}

// [union-root] A union generic over its element and a root.
type Either<T>(l) = In (T in l) | Out T

fn h4<T>(x: T in ?s, f: (y: T in ?s) -> Either<T>(?s)) -> Either<T>(?s) {
    return f(x)
}

// [proj-mixed] An owned arm of the result takes `copy`'s owned answer.
fn mixed(squad: List<Player>) -> None {
    let a = get(squad, 0) ?: unreachable!()
    let _w = h4(a, (y) -> Out copy(y))
}

fn kept(squad: Mut List<Mut Player>) -> None {
    let a = get(squad, 0) ?: unreachable!()
    let w = h3(a, same)
    w.hp = 1
}

//--- a_writable_result_rooted_in_the_lambda_s_parameter_takes_places_only
// [proj-mixed] A writable result answers places only, whatever names its
// root: an owned value there is refused.
struct Player canbe Mut { name: Str, hp: Int }

fn first(f: (ys: Mut List<Mut Player>) -> Mut Player in ys, l: Mut List<Mut Player>) -> None {
    let w = f(l)
    w.hp = 1
}

fn built(squad: Mut List<Mut Player>) -> None {
    //~ error[proj-type:owned-value]
    first((ys) -> Mut Player { name: "x", hp: 1 }, squad)
}

//--- a_lambda_answering_an_owned_value_at_a_bound_slot_is_refused
// [proj-mixed] [proj-root-slot] `h3`'s `?s` is bound to `squad` through
// `x`, so the lambda answers a place in `squad`: a copy, a captured owned
// value, written or read-only, is refused at the answer, in a statement
// too; the parameter itself is the place.
struct Player canbe Mut { name: Str, hp: Int }

fn h3<T>(x: T in ?s, f: (y: T in ?s) -> T in ?s) -> T in ?s {
    return f(x)
}

fn written(squad: Mut List<Mut Player>) -> None {
    let a = get(squad, 0) ?: unreachable!()
    //~ error[proj-type:owned-value]
    let w = h3(a, (p) -> copy(p))
    w.hp = 50
}

fn unwritten(squad: Mut List<Mut Player>) [use] -> None {
    use StdConsole()
    let a = get(squad, 0) ?: unreachable!()
    //~ error[proj-type:owned-value]
    let w = h3(a, (p) -> copy(p))
    println(w.hp)
}

fn in_statement(squad: Mut List<Mut Player>) [use] -> None {
    use StdConsole()
    let a = get(squad, 0) ?: unreachable!()
    //~ error[proj-type:owned-value]
    println(h3(a, (p) -> copy(p)).hp)
}

fn in_a_block(squad: Mut List<Mut Player>) [use] -> None {
    use StdConsole()
    let a = get(squad, 0) ?: unreachable!()
    let w = h3(a, (p) -> {
        //~ error[proj-type:owned-value]
        return copy(p)
    })
    println(w.hp)
}

fn captured(squad: Mut List<Mut Player>) -> None {
    let a = get(squad, 0) ?: unreachable!()
    let d = Mut Player { name: "d", hp: 1 }
    //~ error[proj-type:owned-value]
    let w = h3(a, (p) -> d)
    w.hp = 3
}

fn joined_read_only(squad: List<Player>, c: Bool) -> None {
    let a = get(squad, 0) ?: unreachable!()
    //~ error[proj-type:owned-value]
    let _w = h3(a ::, (p) -> if c { p } else { copy(p) })
}

fn captured_read_only(squad: List<Player>) [use] -> None {
    use StdConsole()
    let a = get(squad, 0) ?: unreachable!()
    let d = Player { name: "d", hp: 1 }
    //~ error[proj-type:owned-value]
    let w = h3(a, (p) -> d)
    println(w.hp)
}

//--- places_and_free_values_still_check
// [proj-mixed] [proj-root-slot] The parameter answered back is a place,
// written or read-only; a body returning its parameter, `pick`'s natural
// body, `copy`, and an answer that binds its own slot (`map`'s `U in ?u`, bound to `None` by the lambda) all check.
struct Player canbe Mut { name: Str, hp: Int }

fn h3<T>(x: T in ?s, f: (y: T in ?s) -> T in ?s) -> T in ?s {
    return f(x)
}

fn same<T>(a: T in ?r) -> T in ?r {
    return a
}

fn pick<T>(a: T in ?r, b: T in ?r, first: Bool) -> T in ?r {
    if first {
        return a
    }
    return b
}

fn written(squad: Mut List<Mut Player>) -> None {
    let a = get(squad, 0) ?: unreachable!()
    let w = h3(a, (p) -> p)
    w.hp = 50
}

fn picked(squad: Mut List<Mut Player>) -> None {
    let a = get(squad, 0) ?: unreachable!()
    let b = get(squad, 1) ?: unreachable!()
    let v = pick(same(a), b, true)
    v.hp = 7
}

fn unwritten(squad: List<Player>, names: List<Str>) [use] -> None {
    use StdConsole()
    let a = get(squad, 0) ?: unreachable!()
    let w = h3(a, (p) -> p)
    println(w.hp)
    let c = copy(a)
    println(c.hp)
    let loud = map(names, (n) -> "${n}!")
    println(size(loud))
}
