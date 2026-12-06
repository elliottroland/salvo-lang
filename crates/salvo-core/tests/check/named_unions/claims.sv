// [union-claim] A claim on a union value applies to the whole value: `Mut
// Shape` and `Mut (Shape.Circle | Square)` are a `Shape` (or a subset of it)
// that may be written through, and `Mut Circle | Mut Square` is the same type
// as `Mut (Circle | Square)`. A claim inside an arm stays in its payload.

//--- a_mut_on_a_union_is_on_the_whole_value
struct Circle canbe Mut { r: Int }
struct Square canbe Mut { side: Int }
struct Tri canbe Mut { base: Int }
type Shape = Circle | Square | Tri

fn grow(s: Mut Shape) [] -> None {
    when s {
        is Circle { s.r = s.r + 1 }
        is Square { s.side = s.side + 1 }
        is Tri { s.base = s.base + 1 }
    }
}

fn round(s: Mut (Shape.Circle | Square)) [] -> None {
    if s is Circle {
        s.r = 0
    }
}

fn spelled(s: Mut Circle | Mut Square) [] -> None {
    // The two spellings are one type.
    round(s)
    //~ type[Mut (Circle | Square)]
    type?(s)
}

fn both(s: Mut Shape) [] -> None {
    //~ type[Mut Shape]
    type?(s)
    if s is Circle | Square {
        //~ type[Mut (Circle | Square)]
        type?(s)
        round(s)
        spelled(s)
    }
    grow(s)
}

fn reads(s: Shape) [] -> Int {
    return 1
}

fn drops(s: Mut Shape) [] -> Int {
    // A read-only position takes the value without its claim.
    return reads(s)
}

//--- what_a_mut_union_refuses
struct Circle canbe Mut { r: Int }
struct Square canbe Mut { side: Int }
struct Tri canbe Mut { base: Int }
type Shape = Circle | Square | Tri
type Mixed = Circle | Int

fn grow(s: Mut Shape) [] -> None {}
fn round(s: Mut (Shape.Circle | Square)) [] -> None {}

fn refusals(whole: Mut Shape, some: Mut (Shape.Circle | Square), plain: Shape, part: Shape.Circle | Square) [] -> None {
    // A wider `Mut` takes a subset only by a `::` that re-lends it.
    //~ error[type-widen:explicit]
    grow(some)
    grow(some ::)
    // A subset is no narrowing of the whole.
    //~ error[call-resolve:no-overload]
    round(whole)
    // Without the claim the value cannot be written through.
    //~ error[call-resolve:no-overload]
    grow(plain)
    //~ error[call-resolve:no-overload]
    round(part)
}

fn write_without(s: Shape) [] -> None {
    if s is Square {
        //~ error[struct-mut:immutable-field-assign]
        s.side = 2
    }
}

// `Mut` applies to a union only where it applies to every arm.
//~ error[struct-mut:not-canbe-mut]
fn not_every_arm(m: Mut Mixed) [] -> None {}

//--- two_lends_through_union_arms_are_one_place
struct Circle canbe Mut { r: Int }
struct Square canbe Mut { side: Int }
type Shape = Circle | Square

fn two(s: Mut Shape, c: Mut Circle) [] -> None {}
fn two_sets(s: Mut Shape, t: Mut Shape) [] -> None {}

fn aliases(c: Mut Circle, s: Mut Shape) [] -> None {
    //~ error[proj-independent:shared]
    two(c, c)
    //~ error[proj-independent:shared]
    two_sets(s, s)
    if s is Circle {
        //~ error[proj-independent:shared]
        two(s, s)
    }
}

//--- a_local_bound_from_a_mut_union_is_read_only
// A local bound from a `Mut` union shares its fate, as one bound from a `Mut`
// struct does, whichever way the union is spelled.
struct A canbe Mut { xs: Mut List<Int> }
struct B canbe Mut { name: Str }
struct C canbe Mut { n: Int }
type Abc = A | B | C

fn whole(v: Mut Abc) [] -> None {}
fn spelled(v: Mut A | Mut B | Mut C) [] -> None {}

fn bound(v: Mut (A | B)) [] -> None {
    let w: Mut Abc = v ::
    //~ error[fate-derived-readonly:shares-fate]
    whole(w)
    let x: Mut Abc = v ::
    //~ error[fate-derived-readonly:shares-fate]
    spelled(x)
    // The place itself is lent again.
    whole(v ::)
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

//--- a_written_set_of_mut_arms_held_two_ways_is_ambiguous
struct A canbe Mut { n: Int }
struct B canbe Mut { m: Int }
type AB = A | B
type MAB = Mut A | Mut B

//~ error[union-set:ambiguous]
fn both(x: Mut A | Mut B) [] -> None {}

//--- a_qualified_arm_is_the_arm_as_its_union_declares_it
// `U.Tag` names the arm as `U` declares it, its claims included; a claim
// written outside it applies on top.
struct A canbe Mut { n: Int }
struct B canbe Mut { m: Int }
type AB = A | B
type MAB = Mut A | Mut B

fn through_mab(x: MAB.A | B) [] -> None {
    //~ type[MAB]
    type?(x)
    if x is A {
        x.n = 1
    }
}

fn claimed_group(x: Mut (AB.A | B)) [] -> None {
    //~ type[Mut AB]
    type?(x)
}

fn claimed_arms(x: Mut AB.A | Mut B) [] -> None {
    //~ type[Mut AB]
    type?(x)
    claimed_group(x)
}

fn plain(x: AB.A | B) [] -> None {
    if x is A {
        //~ error[struct-mut:immutable-field-assign]
        x.n = 1
    }
}

type Text = Full NonEmpty Str | Plain Str

fn declared_claims(x: Text.Plain Str | Full Str, y: Text.Plain Str | Text.Full Str) [] -> None {
    //~ type[Text]
    type?(x)
    //~ type[Text]
    type?(y)
}

//~ error[union-set:double-claim]
fn twice(x: Mut MAB.A | B) [] -> None {}

//~ error[union-set:double-claim]
fn twice_alone(x: Mut MAB.A) [] -> None {}

//~ error[union-set:double-claim]
fn twice_on_the_other_arm(x: MAB.A | Mut B) [] -> None {}

//~ error[union-set:double-claim]
fn twice_on_both(x: Mut MAB.A | Mut B) [] -> None {}

//~ error[union-set:double-claim]
fn twice_on_the_set(x: Mut (MAB.A | B)) [] -> None {}

//~ error[union-set:double-claim]
fn twice_on_the_union(x: Mut MAB) [] -> None {}

//~ error[union-set:double-claim]
fn twice_on_one_grouped_arm(x: Mut (MAB.A)) [] -> None {}

//~ error[name-resolve:unknown-type]
fn not_a_spelling(x: MAB.Mut A | B) [] -> None {}

//--- a_slot_passed_twice_through_any_call_is_not_a_shared_lend
// A read-only union with a `Mut` arm given to two parameters is accepted, as a
// struct with a `Mut` field is: no call reports it. Rust cannot lend the place
// mutably twice and refuses the call at codegen (ROADMAP 0cr).
struct A canbe Mut { xs: Mut List<Int> }
struct Busy {}
type Slot = Got Mut A | Wait Busy
type Taken = Mut A | Busy

fn two(a: Slot, b: Slot) [] -> None {}
fn two_taken(a: Taken, b: Taken) [] -> None {}

effect Pair {
    fn both(a: Slot, b: Slot) -> None => a, b
}

fn through_value(f: (a: Slot, b: Slot) -> None, s: Slot) [] -> None {
    f(s, s)
}

fn through_effect(s: Slot) [Pair] -> None {
    both(s, s)
}

fn direct(s: Slot, t: Taken) [] -> None {
    two(s, s)
    two_taken(t, t)
}
