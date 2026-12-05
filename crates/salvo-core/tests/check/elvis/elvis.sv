// [op-elvis] [op-elvis-last] [expr-placeholder] The optional-or-else operator
// `?:` and the placeholder `_`. `?:` **keeps every arm but the last** (user
// decision 2026-11-13, replacing the first-arm pick of 2026-10-14): the
// subject's value when it holds one of those arms; the right side runs
// otherwise, with `_` bound to the last arm (`None` wherever it is written). The right side is an
// ordinary expression, which since [expr-escape] includes
// `return`/`break`/`continue` — so `maybe_t() ?: return None` is the form the
// whole sequence was for.

// A reader of a plain `Str`: the probe the narrowing cases below pass `t` to.
fn takes_str(s: Str) [] -> None => s {}

fn parse(t: Str) [] -> Ok Int | Err Str
=> !t {
    return err(t)
}

// [op-elvis] The two shapes that matter: a right side that **escapes** (the
// result is just the picked type) and one that gives a **value** (the result
// is the join). On a `Str?` it keeps the `Str` arm and `_` is the `None`.
fn nick(s: Str?) [] -> Str? => !s {
    let n: Str = s ?: return None
    return n
}

fn greet(s: Str?) [] -> Str {
    return s ?: "friend"
}

// [op-elvis] A pick on a one-arm subject leaves nothing for the right side —
// the same "dead scaffolding" refusal a throw-free `try` gets.
fn one_arm(s: Str) [] -> Str {
    //~ error[op-elvis:single-arm]
    return s ?: "other"
}

// [expr-placeholder] `_` is the arm a pick elides, so it reads only in
// the right-hand side of a pick. Outside one it is an error, not a silent
// `Unknown`.
fn stray_placeholder() [] -> Str {
    //~ error[expr-placeholder:outside-pick]
    return _
}

// [op-elvis] [type-rewrap] Widening is now allowed (user decision
// 2026-10-11): a right side outside the subject's arms joins into the result.
// `Int? ?: "none"` is `Int | Str`.
fn widening(n: Int?) [] -> Str | Int {
    return n ?: "none"
}

// [op-elvis] `_` carries the elided arm, tag and all, so the right side can
// route on it.
fn routed(t: Str) [] -> Ok Int | Err Str
=> !t {
    let n: Ok Int = parse(t) ?: return _
    return n
}

// [op-elvis-last] [type-rewrap] A pick on a multi-arm subject keeps every arm
// but the last, a sub-union of the storage, and leaves the last to `_`. On
// `Ok Int | Ok Str | Err Str` it keeps `Ok Int | Ok Str` and `_` is `Err
// Str`. Either way the value returned is `r`'s, so the fn declares the move.
fn multi_arm(r: Ok Int | Ok Str | Err Str) [] -> Ok Int | Ok Str | Err Str
=> !r {
    let kept: Ok Int | Ok Str = r ?: return _
    return kept
}

// [op-elvis-last] Keeping one arm of three is no longer what a pick does:
// the kept side is two arms, which a one-arm slot refuses.
fn first_only(r: Ok Int | Ok Str | Err Str) [] -> None {
    //~ error[var-let-infer:annotation-mismatch]
    let _kept: Ok Int = r ?: return
}

// [op-elvis-last] `None` is the last arm wherever it is written: it holds no
// position among a union's runtime arms [type-union-arm-identity].
fn none_first(n: None | Int | Str) [] -> Int | Str
=> !n {
    let kept: Int | Str = n ?: return 0
    return kept
}

// [op-elvis-last] With no `None`, the written last arm is elided, whatever it
// is: the order the arms are written in is the rule.
fn no_none(u: Int | Str | Bool) [] -> Int | Str
=> !u {
    return u ?: "no"
}

// [op-elvis-last] [expr-placeholder] `_` is the last arm alone.
fn placeholder_is_last(u: Int | Str | Bool) [] -> Bool
=> !u {
    let _kept: Int | Str = u ?: return _
    return false
}

// [op-elvis-last] [type-union] A named union inside an optional flattens, and
// the pick keeps all of it: `Json?` is `Json.Num | Json.Text | Json.Null |
// None`, and `j ?: d` is a `Json`.
namespace Json {
    struct Num { value: Int }
    struct Text { value: Str }
    struct Null {}
}

type Json = Json.Num | Json.Text | Json.Null

fn json_or_null(j: Json?) [] -> Json {
    return j ?: Json.Null {}
}

// [op-elvis-guard] A `?:` whose right side **leaves** has proved its subject
// was one of the picked arms, so the place narrows on the path below — the
// same facts an `is` guard leaves [is-narrow-guard], reached from an
// expression. Passing `t` where a `Str` is wanted is the probe: it refuses a
// possibly-`None` value, so it passes only if the narrowing landed.
fn guarding(t: Str?) [] -> None {
    let _v: Str = t ?: return
    takes_str(t)
}

// [op-elvis-guard] A right side that **yields a value** proves nothing: that
// path is the one where the subject was not picked, so the place keeps its
// type.
fn valued(t: Str?) [] -> None {
    let _v: Str = t ?: "other"
    //~ error[call-resolve:no-overload]
    takes_str(t)
}

// [op-elvis-guard] After a guarding pick the place reads as the picked arm,
// tag included.
fn guarding_pick(text: Str) [] -> None
=> !text {
    let r = parse(text)
    let _n: Ok Int = r ?: return
    let _again: Ok Int = r
}

type AnyIntStrBool = Int | Str | Bool
