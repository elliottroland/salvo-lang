// [union-set] [union-claim-arm] A provenance qualifier leading an arm is a claim, never a
// tag: `Good Int` is the arm `Int` carrying `Good`. A written set of claimed arms is held by a
// union that declares those arms, claims included, or it is `union-set:none` (Q52, Q57).

//--- an_unheld_set_of_claimed_arms_is_refused
provenance qualifier Good<T> for T
provenance qualifier Bad<T> for T
type Picked = Lost Int | Str

//~ error[union-set:none]
fn a(v: Good Int | Bad Str) [] -> Int { return 1 }
//~ error[union-set:none]
fn b(v: Good Int | Picked) [] -> Int { return 2 }
//~ error[union-set:none]
fn c(v: Good Mut List<Int> | Bad Str) [] -> Int { return 3 }

//--- the_claim_is_part_of_the_arm
// `Int | Bad Str` is no set of `Verdict`'s, whose arm is `Good Int`.
provenance qualifier Good<T> for T
provenance qualifier Bad<T> for T
type Verdict = Good Int | Bad Str
//~ error[union-set:none]
fn d(v: Int | Bad Str) [] -> Int { return 4 }

//--- a_declaration_of_the_claimed_arms_holds_the_set
provenance qualifier Good<T> for T
provenance qualifier Bad<T> for T
fn good<T canbe linear>(value: T) [] -> +Good T => !value { return value }
struct A {}
struct B {}

type Verdict = Good Int | Bad Str
type Calls = Good A | Good B | Bad Str
type Picked = Lost Int | Str
type Mixed = Good Int | Picked

fn verdict(n: Int) [] -> Good Int | Bad Str {
    let v = good(n) :: Good Int | Bad Str
    //~ type[Verdict]
    type?(v)
    return v
}

fn calls(o: Good A | Good B | Bad Str) [] -> Int {
    //~ type[Calls]
    type?(o)
    return 1
}

fn mixed(n: Int) [] -> Good Int | Picked {
    return good(n)
}

//--- claims_are_matched_with_the_arms_type
// Two declarations over the same provenance names hold different sets: no ambiguity.
provenance qualifier Good<T> for T
provenance qualifier Bad<T> for T
struct A {}
struct B {}
type AB = A | B
type GoodBad = Good Int | Bad Long
// `Good (A | B)` is the claim on the set `A | B`, which `AB` holds.
type Grouped = Good AB | Bad Str
// A declaration names the holder: the group itself has no type name to tag the arm by.
//~ error[union-decl:untagged-arm]
type Spelled = Good (A | B) | Bad Long

fn grouped(v: Good (A | B) | Bad Str) [] -> Int {
    //~ type[Grouped]
    type?(v)
    return 3
}

//--- arms_that_differ_only_by_a_claim_need_tags
provenance qualifier Good<T> for T
provenance qualifier Bad<T> for T
//~ error[union-decl:claim-only-arms]
type Same = Good Int | Bad Int
type Tagged = GoodInt (Good Int) | BadInt (Bad Int)
// A claimed type variable names no tag either.
//~ error[union-decl:untagged-variable]
type Wrapped<T> = Good T | Str
type Wrap<T> = W (Good T) | Str
// A literal listed under two claim sets is the literal rule's, a `Bool` as a `Str`.
//~ error[type-literal-qualified:listed-twice]
type Flags = Good true | Bad true
//~ error[type-literal-qualified:listed-twice]
type Words = Good "a" | Bad "a"

//--- a_claimed_group_whose_set_two_unions_hold
// `A | B` is held by `AB` and, as a subset, by `ABC`: the inner set is ambiguous, so the group
// names no union and the outer set is held by none.
provenance qualifier Good<T> for T
provenance qualifier Bad<T> for T
struct A {}
struct B {}
struct C {}
type AB = A | B
type ABC = A | B | C
type Grouped = Good AB | Bad Str

//~ error[union-set:ambiguous]
//~ error[union-set:none]
fn grouped(v: Good (A | B) | Bad Str) [] -> Int { return 3 }
