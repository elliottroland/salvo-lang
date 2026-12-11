// [union-ceiling] A written set whose arm holds a `Mut` or a claim below its
// tag is its holder's subset when a declared union holds it, as any other
// written set is. A set with such an arm that no union holds keeps its
// structural type and is not reported: a dependent claim's payload
// (`Idx(a.str) Int`) is not the declared `Int`, and a projection written
// before the tag (`Good Str in xs` is `proj(xs)` then `Good`) leaves the arm
// no tag the lookup reads. An untagged arm with a claim other than `Mut`
// (`NonEmpty Str | Int`, `Mut NonEmpty Str | Int`) is not looked up at all,
// held or not.

//--- a_mut_below_a_tag_takes_its_holder
struct P canbe Mut { n: Int }
type Verdict<T> = Good T | Bad Str

fn total(v: Good List<Mut P> | Bad Str) -> None {
    //~ type[Verdict<List<Mut P>>]
    type?(v)
}

//--- a_claim_takes_its_holder_below_a_tag_and_at_its_top
type Verdict<T> = Good T | Bad Str

fn below(v: Good List<NonEmpty Str> | Bad Str) -> None {
    //~ type[Verdict<List<NonEmpty Str>>]
    type?(v)
}

fn top(v: Good NonEmpty Str | Bad Str) -> None {
    //~ type[Verdict<NonEmpty Str>]
    type?(v)
}

//--- a_set_no_union_holds_is_not_reported
type Verdict<T> = Good T | Bad Str
type Which = ByA Int | ByB Int
struct Cursor(r) {
    str: Str in r
    pos: Idx(str) Int
}

fn dependent(a: Cursor(?r), b: Cursor(?r2), x: ByA Idx(a.str) Int | ByB Idx(b.str) Int) [] -> None => a, b, x {
    //~ type[ByA Idx(a.str) Int | ByB Idx(b.str) Int]
    type?(x)
}

fn projection(xs: List<Str>, p: Good Str in xs | Bad Str) [] -> None => p {
    //~ type[Good Str in xs | Bad Str]
    type?(p)
}

fn unheld(v: NonEmpty Str | Int) -> None {
    //~ type[NonEmpty Str | Int]
    type?(v)
}

//--- an_untagged_claim_arm_is_not_looked_up
type Either = NonEmpty Str | Int

fn untagged(v: NonEmpty Str | Int) -> None {
    //~ type[NonEmpty Str | Int]
    type?(v)
}

//--- an_untagged_mut_arm_with_another_claim_is_not_looked_up
struct P canbe Mut { n: Int }
type Either = Mut NonEmpty List<P> | Int

fn untagged(v: Mut NonEmpty List<P> | Int) -> None {
    //~ type[Mut NonEmpty List<P> | Int]
    type?(v)
}
