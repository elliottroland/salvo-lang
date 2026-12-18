// [union-claim] `Mut` never applies to a union: a named union is a type of its own
// and a fixed one. A union whose payloads are written through declares `Mut` on
// those arms (`type MAB = Mut A | Mut B`), and a written set's arms are the
// declared arms, claims included. Other claims, qualifiers and borrows of a
// whole union are kept.

//--- mut_on_a_union_is_refused
struct Circle canbe Mut { r: Int }
struct Square canbe Mut { side: Int }
struct Tri canbe Mut { base: Int }
type Shape = Circle | Square | Tri
type Shapes = Mut Circle | Mut Square

//~ error[union-claim:mut-on-union]
fn whole(s: Mut Shape) [] -> None {}

//~ error[union-claim:mut-on-union]
fn some(s: Mut (Shape.(Circle | Square))) [] -> None {}

//~ error[union-claim:mut-on-union]
fn declared(s: Mut Shapes) [] -> None {}

fn local() [] -> None {
    //~ error[union-claim:mut-on-union]
    let _s: Mut Shape = Circle { r: 1 }
}

// A one-arm subset is its payload and takes the claim as any type does.
fn one_arm(s: Mut Shape.Circle) [] -> None {
    s.r = 1
}

//--- a_declared_mut_arm_is_written_through
struct Circle canbe Mut { r: Int }
struct Square canbe Mut { side: Int }
struct Tri canbe Mut { base: Int }
type Shapes = Mut Circle | Mut Square | Mut Tri

fn grow(s: Shapes) [] -> None {
    when s {
        is Circle s_circle { s_circle.r = s_circle.r + 1 }
        is Square s_square { s_square.side = s_square.side + 1 }
        is Tri s_tri { s_tri.base = s_tri.base + 1 }
    }
}

fn round(s: Shapes.(Circle | Square)) [] -> None {
    if s is Circle s_circle {
        s_circle.r = 0
    }
}

fn both(s: Shapes) [] -> None {
    //~ type[Shapes]
    type?(s)
    if s is Circle | Square {
        //~ type[Shapes.(Circle | Square)]
        type?(s)
        round(s)
    }
    grow(s)
}

//--- a_union_without_mut_arms_cannot_be_written_through
struct Circle canbe Mut { r: Int }
struct Square canbe Mut { side: Int }
type Shape = Circle | Square

fn write_without(s: Shape) [] -> None {
    if s is Square s_square {
        //~ error[proj-readonly:field-write]
        s_square.side = 2
    }
}

//--- a_set_of_mut_arms_is_the_union_declaring_them
struct A canbe Mut { n: Int }
struct B canbe Mut { m: Int }
type MAB = Mut A | Mut B

fn takes(x: Mut A | Mut B) [] -> None {
    //~ type[MAB]
    type?(x)
    if x is A x_a {
        x_a.n = 1
    }
}

fn caller(a: Mut A) [] -> None {
    takes(a)
}

//--- a_set_that_adds_or_drops_a_claim_is_not_the_union
struct A canbe Mut { n: Int }
struct B canbe Mut { m: Int }
type MAB = Mut A | Mut B
type Only = A | B

// Only `Only` declares these arms without `Mut`; `MAB` declares them with it.
fn plain(x: A | B) [] -> None {
    //~ type[Only]
    type?(x)
}

fn claimed(x: Mut A | Mut B) [] -> None {
    //~ type[MAB]
    type?(x)
}

//--- a_set_of_bare_arms_with_only_a_mut_union_in_scope_is_none
struct A canbe Mut { n: Int }
struct B canbe Mut { m: Int }
type MAB = Mut A | Mut B

//~ error[union-set:none]
fn plain(x: A | B) [] -> None {}

//--- a_set_of_mut_arms_with_only_a_plain_union_in_scope_is_none
struct A canbe Mut { n: Int }
struct B canbe Mut { m: Int }
type AB = A | B

//~ error[union-set:none]
fn claimed(x: Mut A | Mut B) [] -> None {}

//--- a_borrow_of_a_whole_union_is_kept
struct Circle { r: Int }
struct Square { side: Int }
type Shape = Circle | Square

fn area(s: Shape in ?root) [] -> Int {
    return 1
}

fn reads(s: Shape) [] -> Int {
    return area(s)
}

//--- a_claim_inside_an_arm_stays_in_its_payload
type Text = Full NonEmpty Str | Plain Str

fn first_char(t: Text) [] -> Int {
    if t is Full {
        //~ type[Text.Full NonEmpty Str]
        type?(t)
        return 1
    }
    return 0
}

fn make(s: Str) [] -> Text => !s {
    if s is NonEmpty {
        return Full s
    }
    return Plain s
}

//--- a_declared_mut_union_is_re_lent_with_a_double_colon
struct A canbe Mut { xs: Mut List<Int> }
struct B canbe Mut { name: Str }
struct C canbe Mut { n: Int }
type MAbc = Mut A | Mut B | Mut C

fn whole(v: MAbc) [] -> None {}

fn bound(v: MAbc.(A | B)) [] -> None {
    whole(v ::)
}

//--- a_qualified_arm_is_the_arm_as_its_union_declares_it
// `U.Tag` names the arm as `U` declares it, its claims included; a claim the
// declaration does not make on it is no arm of `U`.
struct A canbe Mut { n: Int }
struct B canbe Mut { m: Int }
type AB = A | B
type MAB = Mut A | Mut B

fn through_mab(x: MAB.(A | B)) [] -> None {
    //~ type[MAB]
    type?(x)
    if x is A x_a {
        x_a.n = 1
    }
}

fn plain(x: AB.(A | B)) [] -> None {
    //~ type[AB]
    type?(x)
    if x is A x_a {
        //~ error[proj-readonly:field-write]
        x_a.n = 1
    }
}

type Text = Full NonEmpty Str | Plain Str

fn declared_claims(x: Text.(Plain Str | Full NonEmpty Str), y: Text.Plain Str | Text.Full NonEmpty Str) [] -> None {
    //~ type[Text]
    type?(x)
    //~ type[Text]
    type?(y)
}

// An arm written with a tag and a payload is the declared one: no claim left off.
//~ error[union-set:arm-claims]
fn leaves_off_non_empty(x: Text.(Plain Str | Full Str)) [] -> None {}

// A claim it does not make cannot be put on one.
//~ error[union-set:arm-claims]
fn adds_mut(x: AB.(A | Mut B)) [] -> None {}

//~ error[union-set:arm-claims]
fn adds_mut_to_both(x: AB.(Mut A | Mut B)) [] -> None {}

//~ error[name-resolve:unknown-type]
fn not_a_spelling(x: MAB.Mut A | B) [] -> None {}

//--- a_qualified_tag_alone_is_the_declared_arm
type Text = Full NonEmpty Str | Plain Str
type Verdict<T, E> = Good T | Bad E

fn first(t: Text.Full) [] -> Int {
    //~ type[Text.Full NonEmpty Str]
    type?(t)
    return 1
}

fn written_payload(t: Text.Full NonEmpty Str) [] -> Int {
    return first(t)
}

fn make(s: NonEmpty Str) [] -> Text.Full NonEmpty Str => !s {
    return Full s
}

// The payload written must be the declared one.
//~ error[union-set:arm-claims]
fn other_payload(t: Text.Full Str) [] -> Int { return 1 }

// A generic union's arguments are written or declared, as in any subset.
//~ error[union-subset:open-argument]
fn open(t: Verdict.Good) [] -> Int { return 1 }

fn declared<T, E>(t: Verdict<T, E>.Good) [] -> Int { return 1 }

// A tag with no union to qualify it is still a tag over no payload.
//~ error[union-tag-apply:payload-missing]
fn bare(t: Full) [] -> Int { return 1 }

//--- one_arm_of_a_declared_mut_union_is_its_payload
struct A canbe Mut { n: Int }
struct B canbe Mut { m: Int }
type MAB = Mut A | Mut B

fn one(x: MAB.A) [] -> None {
    //~ error[union-arm-reading:payload-read]
    x.n = 1
}

//--- no_owned_value_is_passed_twice_to_one_call
// The parameters of a call are independent: a union with a `Mut` arm or a struct
// with a `Mut` field given to two of them could be written through one and read
// through the other, and Rust cannot lend the place mutably twice.
struct A canbe Mut { xs: Mut List<Int> }
struct Busy {}
type Slot = Got Mut A | Wait Busy
type Taken = Mut A | Busy
struct T { f: Mut List<Int> }
struct P { n: Int }

fn two(a: Slot, b: Slot) [] -> None {}
fn two_taken(a: Taken, b: Taken) [] -> None {}
fn both(a: T, b: T) [] -> None {}
fn plain(a: P, b: P) [] -> None {}
fn generic<X>(a: X, b: X) [] -> None {}

effect Pair {
    fn both_slots(a: Slot, b: Slot) -> None => a, b
}

fn direct(s: Slot, k: Taken, t: T, p: P) [] -> None {
    //~ error[proj-independent:shared]
    two(s, s)
    //~ error[proj-independent:shared]
    two_taken(k, k)
    //~ error[proj-independent:shared]
    both(t, t)
    // A bare type variable is read-only, another value, a copy, and a value with
    // nothing to write are fine.
    generic(t, t)
    both(t, copy(t))
    plain(p, p)
}

fn through_value(f: (a: Slot, b: Slot) -> None, s: Slot) [] -> None {
    //~ error[proj-independent:shared]
    f(s, s)
}

fn through_effect(s: Slot) [Pair] -> None {
    //~ error[proj-independent:shared]
    both_slots(s, s)
}

fn through_a_field(t: T) [] -> None {
    //~ error[proj-independent:shared]
    both(t, t)
}

fn through_an_arm(s: Slot) [] -> None {
    if s is Got {
        //~ error[proj-independent:shared]
        two(s, s)
    }
}

//--- overlapping_places_and_re_lends_are_one_value
struct A canbe Mut { xs: Mut List<Int> }
struct Busy {}
type Slot = Got Mut A | Wait Busy
struct Inner canbe Mut { ys: List<Int> }
struct T { m: Mut Inner, count: Int }

fn deep_first(ys: List<Int>, t: T) [] -> Int { return size(ys) }
fn deep_last(t: T, ys: List<Int>) [] -> Int { return size(ys) }
fn scalar(t: T, n: Int) [] -> Int { return n }
fn two(a: Slot, b: Slot) [] -> None {}

fn places(t: T, s: Slot) [] -> Int {
    //~ error[proj-independent:shared]
    let a = deep_first(t.m.ys, t)
    //~ error[proj-independent:shared]
    let b = deep_last(t, t.m.ys)
    // A copied scalar read off the value is no lend of it.
    let c = scalar(t, t.count)
    //~ error[proj-independent:shared]
    two(s, s ::)
    return a + b + c
}

//--- a_callback_may_write_a_generic_value_passed_twice
struct A canbe Mut { xs: Mut List<Int> }
struct Busy {}
type Slot = Got Mut A | Wait Busy

fn bump(s: Slot) [] -> None {
    if s is Got a {
        add(a.xs, 1)
    }
}

fn apply2<X>(a: X, b: X, f: (x: X) -> None) [] -> None {
    f(a)
}

fn read2<X>(a: X, b: X) [] -> None {}
fn implicit2<X>(a: X, b: X, ?f: (x: X) -> None) [] -> None {}

fn through(s: Slot) [] -> None {
    //~ error[proj-independent:shared]
    apply2(s, s, bump)
    // No callback takes the variable: nothing to write through it. An implicit one is the
    // type's own reading function.
    read2(s, s)
    implicit2(s, s, f = bump)
}

//--- mut_on_a_type_variable_bound_to_a_union_is_dropped
struct Circle canbe Mut { r: Int }
struct Square canbe Mut { side: Int }
type Shape = Circle | Square
struct Box<X> { v: Mut X }

fn holds(b: Box<Shape>) [] -> None {
    if b.v is Circle {
        //~ error[struct-mut:immutable-field-assign]
        //~ error[union-arm-reading:payload-read]
        b.v.r = 9
    }
}

//--- a_declared_mut_arm_over_a_variable_keeps_its_mut
type Cell<X> = Full Mut X | Empty

//~ error[union-set:arm-claims]
fn leaves_off(c: Cell.(Full List<Int> | Empty)) [] -> None {}

//--- the_rule_is_decided_by_type_not_by_what_the_callee_does
// A callee that only reads is refused the same value twice when its parameters
// hold a `Mut`: the parameters are presumed independent, and a callee's body is
// no part of its signature.
struct T { f: Mut List<Int> }

fn reads(a: T, b: T) [] -> Int {
    return size(a.f) + size(b.f)
}

fn compare(a: T, b: T) [] -> Bool {
    return true
}

fn go(t: T) [] -> Int {
    //~ error[proj-independent:shared]
    let n = reads(t, t)
    //~ error[proj-independent:shared]
    let same = compare(t, t)
    if same {
        return n
    }
    return 0
}
