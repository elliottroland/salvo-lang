// [tag-claims] [union-tag-payload] A claim inside a tagged arm's payload is read as
// the untagged payload's would be: a borrow is poisoned by a change to its root, a
// `once` payload is spent by a call, a claim about a place goes when the place
// changes, and a join keeps only what every path keeps. Arms told apart only by a
// projection or by what a claim is about are refused untagged [union-set].

//--- a_borrow_under_a_tag
type Verdict<T> = Good T | Bad T

fn poisoned() [] -> Int {
    let xs = Mut List("a")
    let g = Good(get(xs, 0) ?: unreachable!())
    add(xs, "b")
    //~ error[fate-poison:shared-root]
    return size(g)
}

fn read_before(xs: Mut List<Str>) [] -> Int => xs: Mut {
    let g = Good(get(xs, 0) ?: unreachable!())
    let n = size(g)
    add(xs, "b")
    return n
}

//--- a_once_payload_under_a_tag
type Verdict<T> = Good T | Bad T

fn twice(f: Good (once () -> Int)) [] -> Int => !f {
    //~ error[flow-use-after-move:consumed]
    return f() + f()
}

fn called_once(f: Good (once () -> Int)) [] -> Int => !f {
    return f()
}

//--- a_claim_about_a_place_under_a_tag
type Verdict<T> = Good T | Bad T

fn need(xs: List<Int>, i: Good (Idx(xs) Int)) [] -> Int { return 1 }

fn kept(xs: List<Int>, i: Good (Idx(xs) Int)) [] -> Int {
    //~ type[Good Idx(xs) Int]
    type?(i)
    return need(xs, i)
}

fn dropped_from_a_parameter(xs: Mut List<Int>, i: Good (Idx(xs) Int)) [] -> Int => xs: Mut {
    let _gone = remove_last(xs)
    //~ type[Good Int]
    type?(i)
    //~ error[call-resolve:no-overload]
    return need(xs, i)
}

fn dropped_from_a_local(xs: Mut List<Int>) [] -> Int => xs: Mut {
    let j = 0
    if j is Idx(xs) {
        let i = Good j
        //~ type[Good Idx(xs) Int]
        type?(i)
        let _gone = remove_last(xs)
        //~ type[Good Int]
        type?(i)
        //~ error[call-resolve:no-overload]
        return need(xs, i)
    }
    return 0
}

//--- a_join_under_a_tag
type Verdict<T> = Good T | Bad T

fn first_of(xs: Good NonEmpty List<Int>) [] -> Int { return 1 }

// One path assigns a payload without the claim: the join keeps the tag and
// drops the claim, as it would of the plain payload.
fn assigned_on_one_path(c: Bool, a: Good NonEmpty List<Int>, b: Good List<Int>) [] -> Int {
    let g = a
    if c {
        g = b
    }
    //~ type[Good List<Int>]
    type?(g)
    //~ error[call-resolve:no-overload]
    return first_of(g)
}

fn assigned_alike(c: Bool, a: Good NonEmpty List<Int>, b: Good NonEmpty List<Int>) [] -> Int {
    let g = a
    if c {
        g = b
    }
    return first_of(g)
}

//--- arms_told_apart_by_a_projection
struct A {}

//~ error[union-set:projection-arm]
fn a_parameter(v: (A in ?root) | A) [] -> Int {
    return 0
}

type View(l) = Borrowed (A in l) | Owned A

fn tagged(v: View(?root)) [] -> Int {
    return when v {
        is Borrowed { 0 }
        is Owned { 1 }
    }
}

//--- arms_told_apart_by_a_dependent_claim
type Which = ByA Int | ByB Int

//~ error[union-set:dependent-claims]
fn untagged(a: List<Int>, b: List<Int>, x: Idx(a) Int | Idx(b) Int) [] -> Int {
    return 0
}

fn tagged(a: List<Int>, b: List<Int>, x: ByA Idx(a) Int | ByB Idx(b) Int) [] -> Int {
    return when x {
        is ByA { 0 }
        is ByB { 1 }
    }
}

//--- a_for_over_tagged_elements
// An element of a `List<Bad (Str | Bool)>` is a tag over a borrow of the
// union, tested by the union's arms as an untagged borrowed union is.
type StrOrBool = Str | Bool
type Verdict<T> = Bad T | Int

fn f(vs: List<Bad (Str | Bool)>) [] -> Int {
    let n = 0
    for v in vs {
        //~ type[Bad ((Str | Bool) in vs)]
        type?(v)
        if v is Str {
            //~ type[Bad (Str in vs)]
            type?(v)
            n = n + size(v)
        }
    }
    return n
}

fn by_get(vs: List<Bad (Str | Bool)>) [] -> Int {
    let v = get(vs, 0) ?: return 0
    if v is Bool {
        return 1
    }
    return 0
}
