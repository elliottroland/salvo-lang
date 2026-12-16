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
        //~ error[fate-partial-move:whole-use]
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
    //~ error[fate-partial-move:whole-use]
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
fn narrowed_to_another(e: Expr) -> Int {
    if e is Pos {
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
    //~ error[fate-partial-move:whole-use]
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

//--- binder_moves_payload_out_of_owned_subject
// [binder-projection] [fate-move-mode] A binder moved takes the payload out of a consumed subject: the subject is
// then unusable whole.
fn consume(xs: List<Int>) -> Int => !xs {
    return size(xs)
}

fn whole(r: Result<List<Int>, Str>) -> Int {
    return 0
}

fn take(r: Result<List<Int>, Str>) -> Int => !r {
    if r is Ok v {
        let n = consume(v)
        //~ error[fate-partial-move:whole-use]
        return n + whole(r)
    }
    return 0
}

//--- binder_moved_on_one_branch
// [binder-projection] [fate-move-mode] A binder moved on one branch takes the payload out at the binding, as
// `let h = t.field` does: the subject is unusable whole on the other branch too.
type Expr = Lit Int | Neg Expr | Name Str

fn name_of(e: Expr) -> Str => !e {
    if e is Name n { return n }
    return "other"
}

fn show(e: Expr) -> Str {
    return "?"
}

fn one_branch(flag: Bool) -> Str {
    let e: Expr = Neg Name "x"
    if e is Neg c {
        if flag { return name_of(c) }
        //~ error[fate-partial-move:whole-use]
        return show(e)
    }
    return "?"
}

struct T { f: List<Int>, g: Int }

fn eat(xs: List<Int>) -> Int => !xs {
    return size(xs)
}

fn field_shape(flag: Bool) -> Int {
    let t = T { f: List(1, 2), g: 1 }
    let h = t.f
    if flag { return eat(h) }
    //~ error[fate-partial-move:overlapping-use]
    return size(t.f)
}

//--- binder_on_a_one_arm_subject_of_an_option
// [binder-projection] [let-arm] `Option`'s `Some` written as the arm: `let Some v = x` and `is Some w` bind its payload.
fn some(x: Option.Some Int) -> Int {
    let Some v = x
    if x is Some w { return v + w }
    return v
}

//--- binder_recreated_per_iteration_and_read_after_a_rearm
// [binder-projection] [fate-poison] A loop re-arming its subject at the end of an iteration is valid (the binder is
// dead at the back edge); reading the binder after a re-arm in the same iteration is not. So is a read after a call
// that takes the whole subject `Mut`.
struct Circle canbe Mut { r: Int }
struct Square canbe Mut { side: Int }
type Shapes = Mut Circle | Mut Square
struct Plain { r: Int }
type Flat = Plain | Other Int
struct Holder canbe Mut { slot: Flat }

fn per_iteration(k: Int) -> Int {
    let s: Shapes = Mut Circle { r: 1 }
    let t = 0
    for i in range(0, k) {
        if s is Circle c {
            c.r = c.r + 1
            t = t + c.r
        }
        s = Mut Circle { r: i }
    }
    return t
}

fn after_rearm(k: Int) -> Int {
    let s: Shapes = Mut Circle { r: 1 }
    let t = 0
    for i in range(0, k) {
        if s is Circle c {
            s = Mut Circle { r: i }
            //~ error[fate-poison:shared-root]
            t = t + c.r
        }
    }
    return t
}

fn reset(h: Mut Holder, i: Int) -> None {
    h.slot = Plain { r: i }
}

fn read_after_mut(h: Mut Holder, k: Int) -> Int {
    let t = 0
    for i in range(0, k) {
        if h.slot is Plain p {
            reset(h, i)
            //~ error[fate-poison:shared-root]
            t = t + p.r
        }
    }
    return t
}

//--- a_moved_binder_owns_the_payload
// [binder-projection] [fate-move-mode] A binder that is moved took the payload at its binding: the subject may be
// reassigned afterwards (and then read), a `when` arm's binder and a field subject's do the same, and a loop moves it
// each iteration, as `let h = t.field` does.
type Expr = Lit Int | Neg Expr | Name Str
type Flat = Plain List<Int> | Other Int
struct Holder canbe Mut { slot: Flat }

fn name_of(e: Expr) -> Str => !e {
    if e is Name n { return n }
    return "other"
}

fn eat(xs: List<Int>) -> Int => !xs {
    return size(xs)
}

fn show(e: Expr) -> Str {
    return "?"
}

fn flat(f: Flat) -> Int {
    return 0
}

fn then_reassigned() -> Str {
    let e: Expr = Neg Name "x"
    let out = ""
    if e is Neg c {
        out = name_of(c)
        e = Lit 1
    }
    return "${out}${show(e)}"
}

fn in_when() -> Str {
    let e: Expr = Neg Name "x"
    let out = when e {
        is Neg c { name_of(c) }
        is Lit n { "lit${n}" }
        is Name s { s }
    }
    //~ error[fate-partial-move:whole-use]
    return "${out}${show(e)}"
}

fn of_field() -> Int {
    let h = Mut Holder { slot: Plain List(1, 2) }
    if h.slot is Plain p {
        let n = eat(p)
        h.slot = Other n
    }
    return flat(h.slot)
}

fn of_field_read() -> Int {
    let h = Mut Holder { slot: Plain List(1, 2) }
    if h.slot is Plain p {
        let n = eat(p)
        //~ error[fate-partial-move:overlapping-use]
        return n + flat(h.slot)
    }
    return 0
}

fn in_loop(k: Int) -> Int {
    let t = 0
    for _i in range(0, k) {
        let e: Expr = Neg Name "x"
        if e is Neg c { t = t + size(name_of(c)) }
    }
    return t
}

//--- let_arm_takes_a_name_narrowed_to_the_arm
// [let-arm] A name a flow narrowed to exactly that arm is that arm.
type Expr = Lit Int | Neg Expr | Pos Expr | Name Str
fn whole_of(e: Expr) -> Int { return 0 }

fn by_test(e: Expr) -> Int {
    if e is Neg {
        let Neg child = e
        return whole_of(child)
    }
    return 0
}
fn by_early_exit(e: Expr) -> Int {
    if e !is Neg { return 1 }
    let Neg child = e
    return whole_of(child)
}
fn by_assert(e: Expr) -> Int {
    assert!(e is Neg)
    let Neg child = e
    return whole_of(child)
}

type Wait = Done | Pending Int
fn payload_less(w: Wait) -> Int {
    if w is Done {
        let Done _d = w
        return 1
    }
    return 0
}

//--- let_arm_refuses_a_name_narrowed_into_an_arms_union
// [let-arm] A name narrowed through an arm into its payload's union is no arm of its own union.
struct Timeout { after: Int }
struct Late { at: Int }
struct Other { s: Str }
type Inner = Timeout | Late
type Code = Inner | Other

fn describe(c: Code) -> Int => c {
    if c !is Timeout {
        return 0
    }
    //~ error[let-arm:not-the-arm]
    let Timeout t = c
    return t.after
}

//--- let_arm_refuses_a_narrowed_option
// [let-arm] A name a test narrowed to `Some` is not a value written as the arm.
fn f(x: Int?) -> Int {
    if x is Some {
        //~ error[let-arm:not-the-arm]
        let Some v = x
        return v
    }
    return 0
}
