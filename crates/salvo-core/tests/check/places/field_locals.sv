// [proj-local] An unannotated local bound to a place below a root it can
// never own (a kept parameter's field, a field of a projection) is a
// projection of that place [proj-root-path]: `let who = o.customer` is
// `Str in o.customer`. A Copy scalar is the value; a field of an owned local
// keeps the field's type, since the binding may take it; a `Mut` field is a
// writable view.

//--- a_field_bound_to_a_local_is_a_projection_of_its_root
struct Order { id: Int, customer: Str, lines: List<Str>, note: Str? = None }
struct Player canbe Mut { hp: Int }
struct Team { p: Mut Player, name: Str, maybe: (Mut Player)? = None }

fn name_of(o: Order) -> Str in o {
    let who = o.customer
    //~ type[Str in o.customer]
    type?(who)
    let _ls = o.lines
    //~ type[List<Str> in o.lines]
    type?(_ls)
    let _n = o.id
    //~ type[Int]
    type?(_n)
    let _note = o.note
    //~ type[(Str in o.note)?]
    type?(_note)
    return who
}

fn through_a_projection(os: List<Order>) -> Str in os {
    let o = get(os, 0) ?: unreachable!()
    let who = o.customer
    //~ type[Str in os]
    type?(who)
    return who
}

fn of_an_owned_local() -> Str {
    let o = Order { id: 1, customer: "Ann", lines: List() }
    let who = o.customer
    //~ type[Str]
    type?(who)
    return who
}

fn a_writable_view(t: Team) -> None {
    let q = t.p
    //~ type[Mut Player in t.p]
    type?(q)
    q.hp = 2
    // An optional writable view has no rendering: the field's type stays.
    let m = t.maybe
    //~ type[Mut Player?]
    type?(m)
    if m is Mut Player {
        //~ error[fate-derived-readonly:shares-fate]
        m.hp = 3
    }
}

fn main() -> None { }

//--- a_field_local_is_no_owned_value
struct Order { id: Int, customer: Str, lines: List<Str> }

fn owned(o: Order) -> Str {
    let who = o.customer
    //~ error[proj-consume:moved]
    return who
}

fn rebound(o: Order, xs: List<Str>) -> None {
    let name = o.customer
    name = "anon"
    //~ error[proj-local:place-bound]
    name = to_str(3)
    let _n = size(name)
    let other = o.customer
    //~ error[proj-local:place-bound]
    other = get(xs, 0) ?: unreachable!()
    let _m = size(other)
    let _either: Str in (o | xs) = o.customer
}

fn copied(o: Order) -> Str {
    let mine = copy(o.customer)
    mine = to_str(3)
    return mine
}

fn main() -> None { }
