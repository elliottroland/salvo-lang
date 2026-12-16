// [binder-projection] An `is T name` binder of a `Mut` arm is a projection of its subject's payload.

//--- a_binder_of_a_mut_arm_is_a_writable_projection_of_a_kept_parameter
struct Circle canbe Mut { r: Int }
struct Square canbe Mut { side: Int }
type Shapes = Mut Circle | Mut Square

fn grow(s: Shapes) -> None {
    if s is Circle c {
        //~ type[Mut Circle in s]
        type?(c)
        c.r = c.r + 1
        c.r = c.r + 1
    }
    if s is Square q {
        q.side = q.side * 2
    }
}

fn read_beside(s: Shapes) -> Int {
    if s is Circle c {
        c.r = 1
        let n = size_of(s) + c.r
        c.r = n
        return c.r
    }
    return 0
}

fn size_of(s: Shapes) -> Int {
    if s is Circle c {
        return c.r
    }
    return 0
}

//--- a_binder_is_written_through_and_never_assigned_whole
struct Circle canbe Mut { r: Int }
struct Square canbe Mut { side: Int }
type Shapes = Mut Circle | Mut Square

fn whole(s: Shapes) -> None {
    //~ warning[var-unused:never-used]
    if s is Circle c {
        //~ error[binder-projection:assigned-whole]
        c = Mut Circle { r: 1 }
    }
}

//--- a_binder_of_a_plain_arm_is_read_only
struct Circle canbe Mut { r: Int }
struct Square canbe Mut { side: Int }
type Plain = Circle | Square

fn plain(s: Plain) -> None {
    if s is Circle c {
        //~ error[proj-readonly:field-write]
        c.r = 1
    }
}

//--- a_change_to_the_subject_poisons_the_binder_and_a_read_never_does
struct Counter canbe Mut { n: Int }
struct Other canbe Mut { name: Str }
type Slot = Mut Counter | Mut Other
struct Holder canbe Mut { slot: Slot, tag: Int }

fn reset(h: Mut Holder) -> None {
    h.slot = Mut Other { name: "x" }
}

fn rearm(h: Mut Holder) -> Int {
    if h.slot is Counter c {
        c.n = 1
        h.slot = Mut Other { name: "x" }
        //~ error[fate-poison:shared-root]
        c.n = 2
        //~ error[fate-poison:shared-root]
        return c.n
    }
    return 0
}

fn by_call(h: Mut Holder) -> Int {
    if h.slot is Counter c {
        c.n = 1
        reset(h)
        //~ error[fate-poison:shared-root]
        return c.n
    }
    return 0
}

fn tag_write_leaves_it(h: Mut Holder) -> Int {
    if h.slot is Counter c {
        c.n = 1
        h.tag = 2
        c.n = h.tag
        return c.n
    }
    return 0
}

//--- two_binders_of_one_arm_a_write_through_one_poisons_the_other
// A conservative refusal, as two writable projections of one root give: not a requirement of the model.
struct Circle canbe Mut { r: Int }
struct Square canbe Mut { side: Int }
type Shapes = Mut Circle | Mut Square

fn two_then_read(s: Shapes) -> Int {
    if s is Circle a {
        if s is Circle b {
            a.r = 1
            //~ error[fate-poison:shared-root]
            return b.r
        }
    }
    return 0
}

//--- only_an_assignment_of_the_binder_itself_is_refused
struct Circle canbe Mut { r: Int }
struct Square canbe Mut { side: Int }
type Shapes = Mut Circle | Mut Square

fn tuple_assign(s: Shapes) -> None {
    //~ warning[var-unused:never-used]
    let n = 0
    //~ warning[var-unused:never-used]
    if s is Circle c {
        //~ error[binder-projection:assigned-whole]
        (c, n) = (Mut Circle { r: 1 }, 2)
    }
}

fn a_local_bound_from_a_binder_is_a_projection_of_its_own(s: Shapes) -> Int {
    if s is Circle c {
        let d = c
        d = Mut Circle { r: 9 }
        return d.r
    }
    return 0
}

//--- a_when_arm_binder_is_a_projection_and_never_assigned_whole
struct Circle canbe Mut { r: Int }
struct Square canbe Mut { side: Int }
type Shapes = Mut Circle | Mut Square

fn in_when(s: Shapes) -> None {
    when s {
        is Circle c {
            //~ type[Mut Circle in s]
            type?(c)
            c.r = 1
        }
        //~ warning[var-unused:never-used]
        is Square q {
            //~ error[binder-projection:assigned-whole]
            q = Mut Square { side: 1 }
        }
    }
}

//--- a_binder_over_an_owned_local_is_poisoned_by_a_change_of_its_arm
struct Circle canbe Mut { r: Int }
struct Square canbe Mut { side: Int }
type Shapes = Mut Circle | Mut Square

fn eat(c: Mut Circle) -> Int => !c {
    return c.r
}

fn read_beside() -> Int {
    let a: Shapes = Mut Circle { r: 1 }
    if a is Circle c {
        c.r = 2
        let n = size_of(a)
        c.r = n
        return c.r
    }
    return 0
}

fn size_of(s: Shapes) -> Int {
    if s is Circle c {
        return c.r
    }
    return 0
}

fn rearmed() -> Int {
    let a: Shapes = Mut Circle { r: 1 }
    if a is Circle c {
        c.r = 2
        a = Mut Square { side: 1 }
        //~ error[fate-poison:shared-root]
        return c.r
    }
    return 0
}

fn moved_out(a: Shapes) -> Int => !a {
    if a is Circle c {
        let n = eat(c)
        //~ error[flow-use-after-move:consumed]
        return size_of(a) + n
    }
    return 0
}

fn whole() -> None {
    let a: Shapes = Mut Circle { r: 1 }
    //~ warning[var-unused:never-used]
    if a is Circle c {
        //~ error[binder-projection:assigned-whole]
        c = Mut Circle { r: 1 }
    }
}

//--- binders_of_options_chains_and_elements_are_projections
struct Counter canbe Mut { n: Int }
struct Node canbe Mut { n: Int }
type Inner = Fine Int | Bad Mut Node
type Outer = Good Inner | Worse Str
struct Circle canbe Mut { r: Int }
struct Square canbe Mut { side: Int }
type Shapes = Mut Circle | Mut Square

fn opt(o: Mut Counter?) -> None {
    if o is Some c {
        //~ type[Mut Counter in o]
        type?(c)
        c.n = c.n + 1
    }
}

fn chain(v: Outer) -> None {
    if v is Good Bad b {
        //~ type[Mut Node in v]
        type?(b)
        b.n = b.n + 1
        b.n = b.n + 1
    }
}

fn chain_rearmed() -> Int {
    let v: Outer = Good Bad Mut Node { n: 1 }
    if v is Good Bad b {
        b.n = 2
        v = Worse "x"
        //~ error[fate-poison:shared-root]
        return b.n
    }
    return 0
}

fn eat(n: Mut Node) -> Int => !n {
    return n.n
}

fn whole(v: Outer) -> Int {
    return 0
}

fn chain_moved_out() -> Int {
    let v: Outer = Good Bad Mut Node { n: 1 }
    let k = 0
    if v is Good Bad b {
        b.n = 4
        k = eat(b)
    }
    //~ error[flow-use-after-move:consumed]
    return whole(v) + k
}

fn element(xs: Mut List<Shapes>) -> None {
    for e in xs {
        if e is Circle c {
            //~ error[proj-handle:no-place-write]
            c.r = 1
        }
    }
}

//--- a_local_bound_from_an_owned_binder_is_its_own
struct Circle canbe Mut { r: Int }
struct Square canbe Mut { side: Int }
type Shapes = Mut Circle | Mut Square

fn copied() -> Int {
    let a: Shapes = Mut Circle { r: 1 }
    if a is Circle c {
        let d = c
        d.r = 5
        d = Mut Circle { r: 7 }
        return d.r
    }
    return 0
}

//--- let_arm_needs_a_value_that_is_the_arm
// [let-arm] `let Neg child = x` is refused unless `x`'s type is that one arm.
type Expr = Lit Int | Neg Expr | Pos Expr | Name Str
fn eat(e: Expr) -> Int => !e { return 0 }
fn whole(e: Expr.Neg) -> Int { return 0 }

fn wide(e: Expr) -> Int {
    //~ error[let-arm:not-the-arm]
    let Neg child = e
    return whole_of(child)
}
fn two(e: Expr.(Neg | Pos)) -> Int {
    //~ error[let-arm:not-the-arm]
    let Neg child = e
    return whole_of(child)
}
fn other(e: Expr.Pos) -> Int {
    //~ error[let-arm:not-the-arm]
    let Neg child = e
    return whole_of(child)
}
fn narrowed(e: Expr) -> Int {
    if e is Neg {
        //~ error[let-arm:not-the-arm]
        let Neg child = e
        return whole_of(child)
    }
    return 0
}
fn whole_of(e: Expr) -> Int { return 0 }
fn moved(x: Expr.Neg) -> Int => !x {
    let Neg child = x
    let k = eat(child)
    //~ error[flow-use-after-move:consumed]
    return whole(x) + k
}

//--- let_arm_binds_like_an_is_binder
struct Circle canbe Mut { r: Int }
struct Square canbe Mut { side: Int }
type Shapes = Mut Circle | Mut Square
type Plain = Dot Circle | Box Square

fn kept(s: Shapes.Circle) -> Int {
    let Circle c = s
    //~ type[Mut Circle in s]
    type?(c)
    c.r = 2
    return c.r
}
fn whole(s: Shapes.Circle) -> None {
    //~ warning[var-unused:never-used]
    let Circle c = s
    //~ error[binder-projection:assigned-whole]
    c = Mut Circle { r: 1 }
}
fn plain(p: Plain.Dot) -> None {
    let Dot d = p
    //~ error[proj-readonly:field-write]
    d.r = 1
}

//--- let_arm_takes_no_nested_pattern
fn f(x: Int) -> Int {
    //~ error[syntax-expected:identifier]
    let Neg (Pos c) = x
    return 0
}

//--- let_arm_takes_no_written_type
type Expr = Lit Int | Neg Int
fn f(x: Expr.Neg) -> Int {
    //~ error[syntax-expected:token]
    let Neg c: Str = x
    return 0
}

//--- a_binder_of_an_arm_whose_payload_is_a_union_is_a_projection_too
// [binder-projection] `Neg Expr`'s binder is the payload of the arm, not a value of its own.
type Expr = Lit Int | Neg Expr

fn size_of(e: Expr) -> Int {
    if e is Neg child { return 1 + size_of(child) }
    return 1
}

fn assigned(e: Expr) -> Int {
    if e is Neg child {
        //~ error[binder-projection:assigned-whole]
        child = Lit 1
        return size_of(child)
    }
    return 0
}

fn changed() -> Int {
    let e: Expr = Neg Lit 1
    if e is Neg child {
        e = Lit 2
        //~ error[fate-poison:shared-root]
        return size_of(child)
    }
    return 0
}

//--- a_binder_of_a_union_of_scalars_is_a_copy
type Num = Int | Bool
type V = Good Num | Bad Str

fn f(v: V) -> Int {
    if v is Good g {
        g = 1
        if g is Int n { return n }
    }
    return 0
}
