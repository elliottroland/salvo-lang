// [type-query] [type-assert] What a place's type is, step by step, as the
// checker's flow facts say: `//~ type[T]` asserts the `type` diagnostic a
// `type?(place)` reports, judged as `type!` judges; `type!(place: T)` checks
// the same thing in the program itself, and reports only when it is wrong.

// An `is` test narrows inside the branch, and only there.
fn narrowing_by_is(v: Int | Str) [] -> None => v {
    //~ type[Int | Str]
    type?(v)
    if v is Str {
        //~ type[IntOrStr.Str]
        type?(v)
        type!(v: IntOrStr.Str)
    }
    //~ type[Str | Int]
    type?(v)
    type!(v: Str | Int)
}

// The guard idiom narrows the rest of the scope.
fn a_guard_narrows_what_follows(v: Int | Str) [] -> None => v {
    if v !is Int {
        return
    }
    //~ type[Int]
    type?(v)
}

// `T?` and `T | None` are one type, in either order.
fn an_optional(o: Int?) [] -> None => o {
    //~ type[None | Int]
    type?(o)
    type!(o: Int?)
    type!(o: None | Int)
    if o is Int {
        //~ type[Option.Some Int]
        type?(o)
    }
}

// `assert!(x is Q)` narrows for good; `type!(x: T)` checks and narrows
// nothing.
fn an_assertion_narrows(s: Str, i: Int) [] -> None => s, i {
    //~ type[Int]
    type?(i)
    assert!(i is Idx(s))
    //~ type[Idx(s) Int]
    type?(i)
    type!(i: Idx(s) Int)
}

// A step leaves the claim behind; an `is` test gives it back.
fn a_step_drops_the_claim(s: Str) [] -> None => s {
    let i = 0 as! Idx(s)
    //~ type[Idx(s) Int]
    type?(i)
    i++
    //~ type[Int]
    type?(i)
    type!(i: Int)
    if i is Idx(s) {
        //~ type[Idx(s) Int]
        type?(i)
    }
}

// A prefix step's value is the new one, without the claim.
fn a_prefix_step(s: Str) [] -> None => s {
    let i = 0 as! Idx(s)
    let _j = ++i
    //~ type[Int]
    type?(_j)
}

// A branch that steps the tested variable hands no fact on.
fn a_branch_that_steps(s: Str) [] -> None => s {
    let i = 0 as! Idx(s)
    if i is Idx(s) {
        i++
    } else {
        return
    }
    //~ type[Int]
    type?(i)
}

// Two paths with claims of one name about different strings keep neither.
fn paths_with_different_claims(s: Str, t: Str, c: Bool) [] -> None => s, t {
    let i = 0 as! Idx(t)
    let k = 0 as! Idx(s)
    //~ type[Idx(s) Int]
    type?(k)
    if c {
        i = k
    }
    //~ type[Int]
    type?(i)
    let _ = i
}

// A mutation strips every claim about the value mutated.
fn a_claim_lost_by_mutation(xs: Mut List<Int>) [] -> None => xs: Mut {
    let i = 0
    if i is Idx(xs) {
        //~ type[Idx(xs) Int]
        type?(i)
        let _gone = remove_last(xs)
        //~ type[Int]
        type?(i)
    }
    //~ type[Mut List<Int>]
    type?(xs)
    type!(xs: Mut List<Int>)
}

// A call that may mutate a cursor strips the claims read from it.
struct Cursor(r) canbe Mut {
    str: Str in r
    pos: Idx(str) Int
}

fn touch(cursor: Mut Cursor(?r)) [] -> None => cursor: Mut {
    let _ = cursor
}

fn a_claim_lost_by_a_call(cursor: Mut Cursor(?r)) [] -> None => cursor: Mut {
    let i = cursor.pos
    //~ type[Idx(cursor.str) Int]
    type?(i)
    touch(cursor)
    //~ type[Int]
    type?(i)
    let _ = i
}

// A field narrowing is the place's, and a mutation of its claim's subject
// strips it too.
struct Slot { i: Int }

fn a_place_narrowing(xs: Mut List<Int>, p: Slot) [] -> None => xs: Mut, p {
    if p.i is Idx(xs) {
        //~ type[Idx(xs) Int]
        type?(p.i)
        let _gone = remove_last(xs)
        //~ type[Int]
        type?(p.i)
    }
}

fn main() {}

// [op-bool-narrow] A `&&` or `||` that is a value narrows its right side as a
// condition's does: `&&`'s by what the left side proves when it holds, `||`'s
// by what it proves when it fails, through written parentheses and nested
// operators. Nothing after the expression is narrowed.
fn a_value_and_narrows_its_right_side(a: Int?, b: Int?, ?eq: (Int, Int) -> Bool) [] -> Bool {
    let v = a !is None && {
        //~ type[Option.Some Int]
        type?(a)
        let Some a_some = a
        a_some > 0
    }
    //~ type[None | Int]
    type?(a)
    let _w = a is None || {
        //~ type[Option.Some Int]
        type?(a)
        let Some a_some2 = a
        a_some2 > 0
    }
    //~ type[None | Int]
    type?(a)
    return v && ((a is None && b is None) || (a !is None && b !is None && {
        //~ type[Option.Some Int]
        type?(b)
        let Some a_some = a
        let Some b_some = b
        a_some == b_some
    }))
}

// The generic shape, over an implicit `eq`. A `||`'s right side runs where
// its left side failed: below, `a` is `None` there, and `b` is not narrowed,
// so `a == b` is std's `eq` over two optionals.
fn a_generic_optional<T>(a: T?, b: T?, ?eq: (T, T) -> Bool) [] -> Bool {
    let both = (a is None && b is None) || (a !is None && b !is None && {
        let Some a_some = a
        let Some b_some = b
        a_some == b_some
    })
    let _either = a !is None || {
        //~ type[None]
        type?(a)
        //~ type[None | T]
        type?(b)
        a == b
    }
    return both
}

// A value position is any expression: an argument, an interpolation, a
// field place.
struct Holder { n: Int? }

// It takes the arm a narrowed optional is.
fn positive(n: Option.Some Int) [] -> Bool {
    let Some v = n
    return v > 0
}

fn shown(b: Bool) [] -> Str {
    return if b { "y" } else { "n" }
}

fn in_any_position(h: Holder) [] -> Str => h {
    let s = shown(h.n is Int && positive(h.n))
    return "${s} ${!(h.n is None) && positive(h.n)}"
}

// The operands are still the operator's: a non-`Bool` leaf reports as one.
fn operands_stay_bool(a: Int?) [] -> Bool {
    //~ error[op-bool:not-bool]
    return a is Int && a
}

type IntOrStr = Int | Str

// [when-proj-subject] A borrowed union narrowed by `when` to several of its arms
// is the subset of its union under the borrow, in a branch and after one.
struct NA {}
struct NB {}
struct NC {}
type NABC = NA | NB | NC

fn a_borrowed_union_narrowed_to_several_arms(xs: List<NABC>) [] -> None => xs {
    for v in xs {
        when v {
            is NB | NC {
                //~ type[(NABC.(NB | NC)) in xs]
                type?(v)
            }
            is NA { continue }
        }
        //~ type[(NABC.(NB | NC)) in xs]
        type?(v)
    }
}

// [option-arms] [when-proj-subject] An optional of a borrowed union (what `get` answers over a
// list of a union) is matched by the union's arms, each borrowed; several taken together are
// the union's subset under the borrow, and a missing one is reported.
fn a_borrowed_optional_of_a_union(xs: List<NABC>) [] -> None => xs {
    when z = get(xs, 0) {
        is None {}
        is NB | NC {
            //~ type[(NABC.(NB | NC)) in xs]
            type?(z)
        }
        is NA {
            //~ type[Option.Some (NA in xs)]
            type?(z)
        }
    }
    //~ error[when-exhaustive:missing-arms]
    when y = get(xs, 0) {
        is None {}
        is NA {}
    }
}
