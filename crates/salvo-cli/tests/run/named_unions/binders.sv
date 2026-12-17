// [binder-projection] An `is T name` binder of a `Mut` arm is a projection of its subject's payload
// (`Mut T in subject`): a write through it lands in the subject, and the subject stays usable
// between the writes. On Rust each use of the binder is the arm matched again at that use, so no
// `&mut` of the subject is held across a read of it.

//--- binder_writes_field_through_mut_arm_param_and_the_subject_stays_usable
struct Circle canbe Mut { r: Int }
struct Square canbe Mut { side: Int }
type Shapes = Mut Circle | Mut Square

fn show(s: Shapes) [use] -> None {
    use StdConsole()
    if s is Circle c { println("circle ${c.r}") }
    if s is Square q { println("square ${q.side}") }
}

fn grow(s: Shapes) [use] -> None {
    use StdConsole()
    if s is Circle c {
        c.r = c.r + 1
        show(s)
        c.r = c.r + 1
        show(s)
    }
    if s is Square q {
        q.side = q.side * 2
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a: Shapes = Mut Circle { r: 1 }
    grow(a)
    show(a)
    let b: Shapes = Mut Square { side: 4 }
    grow(b)
    show(b)
}
//= stdout
//= circle 2
//= circle 3
//= circle 3
//= square 8

//--- binder_over_a_field_subject_is_handed_whole_to_a_callee
struct Counter canbe Mut { n: Int }
struct Other canbe Mut { name: Str }
type Slot = Mut Counter | Mut Other

struct Holder canbe Mut { slot: Slot, tag: Int }

fn bump(c: Mut Counter) -> None {
    c.n = c.n + 10
}

fn on_field(h: Mut Holder) -> None {
    if h.slot is Counter c {
        c.n = 5
        c.n = c.n + h.tag
        bump(c)
    }
}

fn show(s: Slot) [use] -> None {
    use StdConsole()
    if s is Counter c { println("counter ${c.n}") }
    if s is Other o { println("other ${o.name}") }
}

fn exclaim(s: Slot) -> None {
    if s is Other o {
        o.name = "${o.name}!"
    }
}

fn main() [use] -> None {
    use StdConsole()
    let h = Mut Holder { slot: Mut Counter { n: 1 }, tag: 3 }
    on_field(h)
    show(h.slot)
    let o: Slot = Mut Other { name: "x" }
    exclaim(o)
    exclaim(o)
    show(o)
}
//= stdout
//= counter 18
//= other x!!

//--- binder_in_a_loop_over_a_kept_parameter
struct Circle canbe Mut { r: Int }
struct Square canbe Mut { side: Int }
type Shapes = Mut Circle | Mut Square

fn show(s: Shapes) [use] -> None {
    use StdConsole()
    if s is Circle c { println("circle ${c.r}") }
    if s is Square q { println("square ${q.side}") }
}

fn tick(s: Shapes) [use] -> None {
    let i = 0
    while i < 3 {
        if s is Circle d {
            d.r = d.r + i
            show(s)
            d.r = d.r + 1
        }
        i++
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a: Shapes = Mut Circle { r: 1 }
    tick(a)
    show(a)
}
//= stdout
//= circle 1
//= circle 3
//= circle 6
//= circle 7

//--- write_through_a_recursive_arm_and_an_optional_subject
struct Node canbe Mut { kids: Mut List<Tree>, n: Int }
type Tree = Leaf | Mut Node

struct Counter canbe Mut { n: Int }
type Maybe = Mut Counter | Empty

fn grow(t: Tree) -> None {
    if t is Node nd {
        nd.n = nd.n + 1
        nd.n = nd.n + 1
    }
}

fn opt(o: Maybe?) -> None {
    if o is Counter c {
        c.n = c.n + 1
    }
}

fn main() [use] -> None {
    use StdConsole()
    let t: Tree = Mut Node { kids: Mut List(), n: 0 }
    grow(t)
    if t is Node nd { println("${nd.n}") }
    let m: Maybe? = Mut Counter { n: 1 }
    opt(m)
    if m is Counter c { println("${c.n}") }
}
//= stdout
//= 2
//= 2

//--- a_when_arm_binder_of_a_mut_arm_is_a_projection_too
struct Circle canbe Mut { r: Int }
struct Square canbe Mut { side: Int }
type Shapes = Mut Circle | Mut Square

fn show(s: Shapes) [use] -> None {
    use StdConsole()
    when s {
        is Circle c { println("circle ${c.r}") }
        is Square q { println("square ${q.side}") }
    }
}

fn grow(s: Shapes) [use] -> None {
    when s {
        is Circle c {
            c.r = c.r + 1
            show(s)
            c.r = c.r + 1
        }
        is Square q {
            q.side = q.side * 2
        }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a: Shapes = Mut Circle { r: 1 }
    grow(a)
    show(a)
    let b: Shapes = Mut Square { side: 4 }
    grow(b)
    show(b)
}
//= stdout
//= circle 2
//= circle 3
//= square 8

// The binders that stay what they are (a shared-fate borrow, `?:`'s kept value) read as before.
//--- binders_borrow_when_only_read_and_recursion_through_them
type Expr = Lit Int | Neg Expr | Add (Expr, Expr)

fn size_of(e: Expr) -> Int {
    return when e {
        is Lit { 1 }
        is Neg child { 1 + size_of(child) }
        is Add pair { 1 + size_of(pair.0) + size_of(pair.1) }
    }
}

fn eval(e: Expr) -> Int {
    return when e {
        is Lit n { n }
        is Neg child { 0 - eval(child) }
        is Add pair { eval(pair.0) + eval(pair.1) }
    }
}

fn borrow_then_read(e: Expr) -> Int {
    if e is Neg child {
        let n = size_of(child)
        return n + size_of(e)
    }
    return 0
}

fn both(a: Int?, b: Int?) -> Int {
    if a is Some x && b is Some y && x < y {
        return y - x
    }
    return 0
}

fn pick(x: Int?) -> Int {
    return x ?: 0
}

fn first_or_return(x: Int?) -> Int {
    let v = x ?: return -1
    return v + 1
}

fn main() [use] -> None {
    use StdConsole()
    let e: Expr = Add((Neg(Lit(3)), Lit(10)))
    println("${size_of(e)} ${eval(e)}")
    let n: Expr = Neg(Lit(5))
    println("${borrow_then_read(n)}")
    println("${both(1, 5)} ${both(5, 1)} ${both(None, 1)}")
    println("${pick(4)} ${pick(None)} ${first_or_return(2)} ${first_or_return(None)}")
}
//= stdout
//= 4 7
//= 3
//= 4 0 0
//= 4 0 3 -1

//--- a_binder_after_a_prefix_chain_binds_the_inner_value
type Inner = Fine Int | Bad Str
type Outer = Good Inner | Worse Str

fn f(v: Outer) [use] -> None {
    use StdConsole()
    if v is Good Bad b {
        println("bad ${b}")
    }
    if v is Good Fine n {
        println("fine ${n}")
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a: Outer = Good Bad "x"
    f(a)
    let b: Outer = Good Fine 3
    f(b)
}
//= stdout
//= bad x
//= fine 3

//--- a_binder_over_an_owned_local_is_a_projection_until_it_is_moved
struct Circle canbe Mut { r: Int }
struct Square canbe Mut { side: Int }
type Shapes = Mut Circle | Mut Square

fn show(s: Shapes) [use] -> None {
    use StdConsole()
    if s is Circle c { println("circle ${c.r}") }
    if s is Square q { println("square ${q.side}") }
}

fn eat(c: Mut Circle) -> Int {
    return c.r
}

fn pick(s: Shapes) -> Int => !s {
    if s is Circle c {
        c.r = c.r + 1
        return eat(c)
    }
    return 0
}

fn main() [use] -> None {
    use StdConsole()
    let a: Shapes = Mut Circle { r: 1 }
    if a is Circle c {
        c.r = c.r + 1
        show(a)
        c.r = c.r + 1
        show(a)
    }
    println("${pick(a)}")
    let i = 0
    let b: Shapes = Mut Circle { r: 10 }
    while i < 2 {
        if b is Circle d {
            d.r = d.r + i
            show(b)
        }
        b = Mut Square { side: i }
        show(b)
        b = Mut Circle { r: 20 }
        i++
    }
}
//= stdout
//= circle 2
//= circle 3
//= 4
//= circle 10
//= square 0
//= circle 21
//= square 1

//--- binders_of_an_option_and_after_a_prefix_chain_write_into_the_subject
struct Counter canbe Mut { n: Int }
struct Node canbe Mut { n: Int }
type Inner = Fine Int | Bad Mut Node
type Outer = Good Inner | Worse Str

fn show(o: Counter?) [use] -> None {
    use StdConsole()
    if o is Some c { println("n ${c.n}") }
}

fn bump(o: Mut Counter?) [use] -> None {
    if o is Some c {
        c.n = c.n + 1
        show(o)
        c.n = c.n + 1
    }
}

fn deep(v: Outer) -> None {
    if v is Good Bad b {
        b.n = b.n + 1
        b.n = b.n + 1
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a: Mut Counter? = Mut Counter { n: 1 }
    bump(a)
    show(a)
    if a is Some d {
        d.n = d.n + 5
        show(a)
    }
    let v: Outer = Good Bad Mut Node { n: 1 }
    deep(v)
    if v is Good Bad b { println("bad ${b.n}") }
    if v is Good Bad b {
        b.n = b.n * 10
    }
    if v is Good Bad b { println("bad ${b.n}") }
}
//= stdout
//= n 2
//= n 3
//= n 8
//= bad 3
//= bad 30

//--- let_arm_binds_a_projection_of_a_value_that_is_the_arm
// [let-arm] `let Circle c = s` on a value whose type is the arm binds what `is Circle c` would.
// [binder-projection] So does a test of a one-arm subject, which needs no test at run time.
struct Circle canbe Mut { r: Int }
struct Square canbe Mut { side: Int }
type Shapes = Mut Circle | Mut Square
type Expr = Lit Int | Neg Expr | Name Str
type Verdict = Good Int | Bad Str

fn grow(s: Shapes.Circle) -> None {
    let Circle c = s
    c.r = c.r + 1
    c.r = c.r + 1
}

fn kid(x: Expr.Neg) -> Str {
    let Neg child = x
    if child is Name n { return copy(n) }
    return "?"
}

fn good(v: Verdict.Good) -> Int {
    let Good g = v
    if v is Good h { return g + h }
    return g
}

fn bump(s: Shapes.Circle) -> None {
    if s is Circle c { c.r = c.r * 10 }
}

fn name_of(e: Expr) -> Str => !e {
    if e is Name n { return n }
    return "lit"
}

fn take(x: Expr.Neg) -> Str => !x {
    let Neg child = x
    return name_of(child)
}

fn main() [use] -> None {
    use StdConsole()
    let a: Shapes.Circle = Mut Circle { r: 1 }
    grow(a)
    bump(a)
    let Circle c = a
    println("${c.r}")
    let e: Expr.Neg = Neg Name "x"
    println(kid(e))
    println(take(e))
    let v: Verdict.Good = Good 3
    println("${good(v)}")
}
//= stdout
//= 30
//= x
//= x
//= 6

//--- let_arm_binds_a_projection_of_a_name_narrowed_to_the_arm
// [let-arm] A name a flow narrowed to exactly the arm is that arm: by a test, an early exit, an assert.
struct Circle canbe Mut { r: Int }
struct Square canbe Mut { side: Int }
type Shapes = Mut Circle | Mut Square
type Expr = Lit Int | Neg Expr | Name Str

fn kid(e: Expr) -> Str {
    if e is Neg {
        let Neg child = e
        if child is Name n { return copy(n) }
    }
    return "?"
}

fn early(e: Expr) -> Str {
    if e !is Neg { return "no" }
    let Neg child = e
    if child is Name n { return copy(n) }
    return "deep"
}

fn asserted(e: Expr) -> Str {
    assert!(e is Neg)
    let Neg child = e
    if child is Lit n { return "lit ${n}" }
    return "other"
}

fn grow(s: Shapes) -> None {
    if s is Circle {
        let Circle c = s
        c.r = c.r + 1
    }
}

fn main() [use] -> None {
    use StdConsole()
    println(kid(Neg Name "x"))
    println(kid(Lit 1))
    println(early(Neg Name "y"))
    println(early(Name "z"))
    println(asserted(Neg Lit 4))
    let s: Shapes = Mut Circle { r: 1 }
    grow(s)
    grow(s)
    if s is Circle c { println("${c.r}") }
}
//= stdout
//= x
//= ?
//= y
//= no
//= lit 4
//= 3

//--- a_narrowed_name_passes_as_the_arm_to_a_parameter_of_the_arm
// [union-narrow-view] A name narrowed to an arm whose payload is its own union (`Neg Expr`) passes the payload to a
// parameter of the whole union (Q84), and the arm to a parameter of the arm or of some of the arms.
type Expr = Lit Int | Neg Expr | Name Str

fn kid(x: Expr.Neg) -> Str {
    let Neg child = x
    if child is Name n { return copy(n) }
    return "?"
}

fn two(x: Expr.Neg | Expr.Lit) -> Str {
    if x is Neg _ { return "neg" }
    return "lit"
}

fn whole(x: Expr) -> Str {
    if x is Name n { return copy(n) }
    return "other"
}

fn main() [use] -> None {
    use StdConsole()
    let e: Expr = Neg Name "x"
    if e is Neg {
        println(kid(e))
        println(two(e))
        println(whole(e))
    }
}
//= stdout
//= x
//= neg
//= x

//--- a_binder_of_a_plain_arm_writes_through_its_mut_field_and_a_union_payload_binder_is_lent
// [binder-projection] A binder of a plain arm is read-only, but a `Mut` field inside it is written through, into the
// subject. A binder of an arm whose payload is a union is a projection of it, handed whole to a parameter of that union.
struct C { xs: Mut List<Int> }
type U = C | D Int
struct P canbe Mut { n: Int }
type Verdict<T> = Good T | Bad Str

fn f(u: U) -> None {
    if u is C c { add(c.xs, 1) }
}

fn bump(v: Verdict<List<Mut P>>) -> None {
    if v is Good v_good { for p in v_good { p.n += 10 } }
}

fn show(v: Verdict<List<Mut P>>) [Console] -> None {
    if v is Good v_good2 { for p in v_good2 { println(p.n) } }
}

fn via_nested(v: Verdict<Verdict<List<Mut P>>>) -> None {
    if v is Good inner { bump(inner) }
}

fn main() [use] -> None {
    use StdConsole()
    let u: U = C { xs: Mut List(1) }
    f(u)
    f(u)
    if u is C c { println("${size(c.xs)}") }
    let nested: Verdict<Verdict<List<Mut P>>> = Good(Good(Mut List(Mut P { n: 3 })))
    via_nested(nested)
    if nested is Good inner { show(inner) }
}
//= stdout
//= 3
//= 13

//--- a_union_payload_binder_is_lent_to_writers_of_its_union
// [binder-projection] A binder of an arm whose payload is a union of `Mut` arms is read-only, and handed to a
// parameter of that union it is lent: a writer of an arm reaches the subject, a call after a call.
struct A canbe Mut { xs: Mut List<Int> }
struct B canbe Mut { name: Str }
type Ab = Mut A | Mut B
type Wide = W Ab | Other Int

fn grow(ab: Ab) -> None {
    if ab is A a { add(a.xs, 1) }
}

fn relabel(ab: Ab) -> None {
    if ab is B b { b.name = "relabeled" }
}

fn poke(w: Wide) -> None {
    if w is W ab {
        grow(ab)
        relabel(ab)
        grow(ab)
    }
}

fn show(w: Wide) [Console] -> None {
    if w is W ab {
        if ab is A a { println("${size(a.xs)}") }
        if ab is B b { println(b.name) }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let wa: Wide = W(Mut A { xs: Mut List(1) })
    poke(wa)
    show(wa)
    let wb: Wide = W(Mut B { name: "b" })
    poke(wb)
    show(wb)
}
//= stdout
//= 3
//= relabeled

//--- a_plain_arm_binder_over_a_one_arm_subject_writes_through_its_mut_field
// [binder-projection] [let-arm] The same over a subject of one arm, which needs no test at run time.
struct C { xs: Mut List<Int> }
type U = C | D Int

fn f(u: U.C) -> None {
    if u is C c { add(c.xs, 1) }
    let C d = u
    add(d.xs, 1)
}

fn main() [use] -> None {
    use StdConsole()
    let u: U.C = C { xs: Mut List(1) }
    f(u)
    if u is C c { println("${size(c.xs)}") }
}
//= stdout
//= 3

//--- binder_moves_payload_out_of_owned_subject_and_scalar_arms_are_written_by_assigning_the_subject
// [binder-projection] A moved binder takes the payload out of a consumed subject; a scalar arm's binder is a copy,
// and the subject is written by assigning it (`o = n + 1`, QS), on a local and on a field.
struct Holder canbe Mut { v: Number }
type Number = Int | Long

fn consume(xs: List<Int>) -> Int => !xs {
    return size(xs)
}

fn take(r: Result<List<Int>, Str>) -> Int => !r {
    if r is Ok v { return consume(v) }
    return 0
}

fn bump_local() -> Number {
    let o: Number = 1
    if o is Int n { o = n + 1 }
    if o is Int n {
        let m = n
        m = m + 10
    }
    return o
}

fn bump_field(h: Mut Holder) -> None {
    if h.v is Int n { h.v = n + 1 }
}

fn main() [use] -> None {
    use StdConsole()
    println("${take(Ok(List(1, 2, 3)))}")
    let o = bump_local()
    if o is Int n { println("${n}") }
    let h = Mut Holder { v: 5 }
    bump_field(h)
    if h.v is Int n { println("${n}") }
}
//= stdout
//= 3
//= 2
//= 6

//--- binder_on_a_one_arm_subject
// [binder-projection] [let-arm] `is` and `let` on subjects written as one arm that is its payload at run time: a
// payload-less arm, a row arm and an arm of a union with a literal arm.
struct ParseError { at: Int }
type Verdict = Good Int | Bad Str | Done
type Outcome<T, ...E> = Ok T ?| Fail ...E
type Lit = "a" | Num Int

fn done(v: Verdict.Done) -> Str {
    let Done _first = v
    if v is Done { return "done" }
    return "?"
}

fn fail(r: Outcome<Int, ParseError>.Fail) -> Int {
    let Fail e = r
    if r is Fail f { return e.at + f.at }
    return e.at
}

fn num(l: Lit.Num) -> Int {
    let Num n = l
    if l is Num m { return n + m }
    return n
}

fn main() [use] -> None {
    use StdConsole()
    println(done(Done))
    println("${fail(ParseError { at: 3 })}")
    println("${num(Num 4)}")
}
//= stdout
//= done
//= 6
//= 8

//--- binder_recreated_per_iteration_and_read_only_binder_beside_a_later_mut_call
// [binder-projection] An `Option`'s `Some` of a `Mut` payload written through; a loop re-arming its subject at the
// end of each iteration; a read-only binder of a field followed by a call that takes the whole holder `Mut`.
struct Circle canbe Mut { r: Int }
struct Square canbe Mut { side: Int }
type Shapes = Mut Circle | Mut Square
struct Plain { r: Int }
type Flat = Plain | Other Int
struct Holder canbe Mut { slot: Flat }
struct Counter canbe Mut { n: Int }

fn opt(o: Mut Counter?) -> None {
    if o is Some c { c.n = c.n + 1 }
}

fn rearm_each(k: Int) [Console] -> None {
    let s: Shapes = Mut Circle { r: 1 }
    for i in range(0, k) {
        if s is Circle c {
            c.r = c.r + 1
            println("circle ${c.r}")
        }
        s = Mut Circle { r: i * 10 }
    }
}

fn reset(h: Mut Holder, i: Int) -> None {
    h.slot = Plain { r: i }
}

fn reads_then_mut(h: Mut Holder, k: Int) [Console] -> None {
    for i in range(0, k) {
        if h.slot is Plain p { println("plain ${p.r}") }
        reset(h, i + 100)
    }
}

fn main() [use] -> None {
    use StdConsole()
    let o: Mut Counter? = Mut Counter { n: 1 }
    opt(o)
    if o is Some c { println("${c.n}") }
    rearm_each(3)
    let h = Mut Holder { slot: Plain { r: 7 } }
    reads_then_mut(h, 2)
}
//= stdout
//= 2
//= circle 2
//= circle 1
//= circle 11
//= plain 7
//= plain 100

//--- a_binder_of_a_name_narrowed_through_an_arm_into_its_payload_union
// [let-arm] [binder-projection] `Timeout` is an arm of `Inner`, an arm of `Code`: the binder narrows the
// storage level by level, not at `Inner`'s arm index on a `Code`.
struct Timeout { after: Int }
struct Late { at: Int }
struct Other { s: Str }
type Inner = Timeout | Late
type Code = Inner | Other

fn by_test(c: Code) -> Int {
    if c !is Timeout { return 0 }
    if c is Timeout t { return t.after }
    return 1
}

fn by_let(c: Code) -> Int {
    if c !is Timeout { return 0 }
    let Timeout t = c
    return t.after
}

fn main() [use] -> None {
    use StdConsole()
    let a: Code = Timeout { after: 5 }
    let b: Code = Other { s: "x" }
    let l: Code = Late { at: 9 }
    println(by_test(a))
    println(by_test(b))
    println(by_test(l))
    println(by_let(a))
    println(by_let(b))
}
//= stdout
//= 5
//= 0
//= 0
//= 5
//= 0

//--- a_binder_of_a_field_narrowed_through_an_arm_into_its_payload_union
// [let-arm] The storage of a field subject is narrowed one union at a time too.
struct Timeout { after: Int }
struct Late { at: Int }
struct Other { s: Str }
type Inner = Timeout | Late
type Code = Inner | Other
struct Holder { code: Code }

fn field(h: Holder) -> Int {
    if h.code !is Timeout { return 0 }
    if h.code is Timeout t { return t.after }
    return 1
}

fn main() [use] -> None {
    use StdConsole()
    let a: Code = Timeout { after: 4 }
    let x: Code = Other { s: "x" }
    println(field(Holder { code: a }))
    println(field(Holder { code: x }))
}
//= stdout
//= 4
//= 0
