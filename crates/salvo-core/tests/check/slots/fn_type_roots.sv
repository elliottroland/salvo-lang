// [fn-type-roots] A fn type names its result's roots by its own parameters,
// by index: `(a: Mut List<Int>, b: Mut List<Int>) -> proj(a) List<Int>`
// answers a projection into its first argument, whatever the parameters are
// called. A call through the value is typed in the arguments' places, as a
// declared fn's call is, and shares their fate; a declared fn or a lambda
// taken as a value names its result's roots the same way.

//--- a_call_through_a_fn_value_is_in_the_argument_it_names
fn first_of(a: Mut List<Int>, b: Mut List<Int>) -> proj(a) List<Int> {
    return a
}

fn in_first(xs: Mut List<Int>, ys: Mut List<Int>, mk: (a: Mut List<Int>, b: Mut List<Int>) -> proj(a) List<Int>) -> None {
    //~ type[(a: Mut List<Int>, b: Mut List<Int>) -> proj(a) List<Int>]
    type?(mk)
    let r = mk(xs, ys)
    //~ type[proj(xs) List<Int>]
    type?(r)
    // The other argument is not where the result lives.
    add(ys, 5)
    let _n = size(r)
}

fn first_written(xs: Mut List<Int>, ys: Mut List<Int>, mk: (a: Mut List<Int>, b: Mut List<Int>) -> proj(a) List<Int>) -> None {
    let r = mk(xs, ys)
    add(xs, 3)
    //~ error[fate-poison:shared-root]
    let _n = size(r)
}

fn swapped(xs: Mut List<Int>, ys: Mut List<Int>, mk: (a: Mut List<Int>, b: Mut List<Int>) -> proj(a) List<Int>) -> None {
    let r = mk(ys, xs)
    //~ type[proj(ys) List<Int>]
    type?(r)
    add(xs, 3)
    let _n = size(r)
    add(ys, 3)
    //~ error[fate-poison:shared-root]
    let _m = size(r)
}

fn main() -> None {
    let xs = Mut List(1)
    let ys = Mut List(2)
    in_first(xs, ys, first_of)
    first_written(xs, ys, first_of)
    swapped(xs, ys, first_of)
}

//--- fn_types_differing_only_in_parameter_names_are_one
fn first_of(a: Mut List<Int>, b: Mut List<Int>) -> proj(a) List<Int> {
    return a
}

fn second_of(a: Mut List<Int>, b: Mut List<Int>) -> proj(b) List<Int> {
    return b
}

fn takes(xs: Mut List<Int>, ys: Mut List<Int>, mk: (a: Mut List<Int>, b: Mut List<Int>) -> proj(a) List<Int>) -> None {
    let _r = mk(xs, ys)
}

fn renamed(xs: Mut List<Int>, ys: Mut List<Int>, mk: (p: Mut List<Int>, q: Mut List<Int>) -> proj(p) List<Int>) -> None {
    type!(mk: (x: Mut List<Int>, y: Mut List<Int>) -> proj(x) List<Int>)
    //~ error[type-assert:mismatch]
    type!(mk: (x: Mut List<Int>, y: Mut List<Int>) -> proj(y) List<Int>)
    takes(xs, ys, mk)
}

fn main() -> None {
    let xs = Mut List(1)
    let ys = Mut List(2)
    renamed(xs, ys, first_of)
    // The other parameter's root is another type.
    //~ error[proj-type:root-mismatch]
    takes(xs, ys, second_of)
}

//--- a_declared_fn_as_a_value_names_its_result_s_roots_by_parameter
fn first_of(a: Mut List<Int>, b: Mut List<Int>) -> proj(a) List<Int> {
    return a
}

fn main() -> None {
    let xs = Mut List(1)
    let ys = Mut List(2)
    let f: (x: Mut List<Int>, y: Mut List<Int>) -> proj(x) List<Int> = first_of
    //~ type[(a: Mut List<Int>, b: Mut List<Int>) -> proj(a) List<Int>]
    type?(f)
    let q = f(ys, xs)
    //~ type[proj(ys) List<Int>]
    type?(q)
    add(xs, 1)
    let _m = size(q)
    add(ys, 1)
    //~ error[fate-poison:shared-root]
    let _o = size(q)
}

//--- a_lambda_is_checked_against_the_roots_its_position_names
fn first_of(a: Mut List<Int>, b: Mut List<Int>) -> proj(a) List<Int> {
    return a
}

fn takes(xs: Mut List<Int>, ys: Mut List<Int>, mk: (a: Mut List<Int>, b: Mut List<Int>) -> proj(a) List<Int>) -> None {
    let _r = mk(xs, ys)
}

fn main() -> None {
    let xs = Mut List(1)
    let ys = Mut List(2)
    takes(xs, ys, (a, b) -> first_of(a, b))
    // Named otherwise, the parameters are still the position's, by place.
    takes(xs, ys, (p, q) -> first_of(p, q))
    //~ error[proj-type:root-mismatch]
    takes(xs, ys, (a, b) -> first_of(b, a))
}

//--- a_view_over_two_roots_answered_by_a_fn_value
// The view a fn value answers names both arguments, each in its own slot.
struct Pair<T, U>(a, b) {
    first: proj(a) Mut List<T>,
    second: proj(b) Mut List<U>
}

fn pair_up(xs: Mut List<Int>, ys: Mut List<Int>) -> Pair<Int, Int>(xs, ys) {
    return Pair { first: xs, second: ys }
}

fn make(xs: Mut List<Int>, ys: Mut List<Int>, zs: Mut List<Int>, mk: (xs: Mut List<Int>, ys: Mut List<Int>) -> Pair<Int, Int>(xs, ys)) -> None {
    let p = mk(xs, ys)
    //~ type[Pair<Int, Int>(xs, ys)]
    type?(p)
    add(zs, 1)
    let _n = size(p.first)
    add(ys, 1)
    //~ error[fate-poison:shared-root]
    let _m = size(p.first)
}

fn make_swapped(xs: Mut List<Int>, ys: Mut List<Int>, mk: (xs: Mut List<Int>, ys: Mut List<Int>) -> Pair<Int, Int>(xs, ys)) -> None {
    let q = mk(ys, xs)
    //~ type[Pair<Int, Int>(ys, xs)]
    type?(q)
    let _n = size(q.first)
}

fn main() -> None {
    let f: (a: Mut List<Int>, b: Mut List<Int>) -> Pair<Int, Int>(a, b) = pair_up
    //~ type[(xs: Mut List<Int>, ys: Mut List<Int>) -> Pair<Int, Int>(xs, ys)]
    type?(f)
    make(Mut List(1), Mut List(2), Mut List(3), f)
    make_swapped(Mut List(1), Mut List(2), pair_up)
}

//--- a_fn_type_s_parameter_names_shadow_the_signature_s
// Inside a fn type, its own parameters' names are its parameters: the
// enclosing fn's `a` and slot `?r` are other things.
fn shadow(a: List<Int>, ys: Mut List<Int>, mk: (a: Mut List<Int>) -> proj(a) List<Int>) -> None {
    let r = mk(ys)
    //~ type[proj(ys) List<Int>]
    type?(r)
    let _n = size(a) + size(r)
}

fn slotted<T>(x: proj(?r) T, f: (r: List<Str>) -> proj(r) Str?) -> proj(?r) T {
    //~ type[(r: List<Str>) -> proj(r) Str?]
    type?(f)
    return x
}

fn main() -> None {
    let ws = List("a")
    let _w = slotted(ws, (r) -> get(r, 0))
    shadow(List(1), Mut List(2), (a) -> a)
}

//--- a_lambda_at_a_parameter_written_with_the_signature_s_slot_is_typed_from_it
// [proj-root-slot] A fn type's parameter written with a slot of the
// enclosing signature is that slot: the lambda bound there is handed the
// root the call binds it to.
struct Player canbe Mut { name: Str, hp: Int }

fn count_if<T>(xs: List<proj(?l) T>, keep: (x: proj(?l) T) -> Bool) -> Int {
    let n = 0
    for x in xs {
        if keep(x) {
            n = n + 1
        }
    }
    return n
}

fn main() -> None {
    let squad = Mut List(Mut Player { name: "Ann", hp: 3 }, Mut Player { name: "Bo", hp: 9 })
    let hurt = filter(squad, (q) -> q.hp < 5)
    let _n = count_if(hurt, (q) -> {
        //~ type[proj(squad) Mut Player]
        type?(q)
        return q.hp < 5
    })
}

//--- a_call_through_a_fn_typed_field_is_in_the_argument_its_result_names
// A call through the fn type borrows only the argument its result names; a
// call through a fn-typed field does too, so a lambda answering `bx.f(b)`
// is in `b`'s roots and does not fit where the result is `a`'s.
struct Bx { f: (x: Mut List<Int>) -> proj(x) List<Int> }

fn in_first(xs: Mut List<Int>, ys: Mut List<Int>, mk: (a: Mut List<Int>, b: Mut List<Int>) -> proj(a) List<Int>) -> None {
    let r = mk(xs, ys)
    add(ys, 5)
    let _n = size(r)
}

fn maybe_first(xs: Mut List<Int>, ys: Mut List<Int>, mk: (a: Mut List<Int>, b: Mut List<Int>) -> proj(a) List<Int>?) -> None {
    let _r = mk(xs, ys)
}

fn use_fs(xs: Mut List<Int>, ys: Mut List<Int>, fs: List<(a: Mut List<Int>, b: Mut List<Int>) -> proj(a) List<Int>>) -> None {
    let f = get(fs, 0) ?: return
    let _r = f(xs, ys)
}

fn id(x: Mut List<Int>) -> proj(x) List<Int> {
    return x
}

fn main() -> None {
    let xs = Mut List(1)
    let ys = Mut List(2)
    let bx = Bx { f: id }
    //~ error[proj-type:root-mismatch]
    in_first(xs, ys, (a, b) -> bx.f(b))
    in_first(xs, ys, (a, b) -> bx.f(a))
    // Inside a type argument too.
    let fs = List((a: Mut List<Int>, b: Mut List<Int>) -> bx.f(b))
    //~ error[call-resolve:no-overload]
    use_fs(xs, ys, fs)
    in_first(xs, ys, (a, b) -> id(a))
    // An optional result is judged by its arms.
    //~ error[proj-type:root-mismatch]
    maybe_first(xs, ys, (a, b) -> bx.f(b))
    maybe_first(xs, ys, (a, b) -> bx.f(a))
    maybe_first(xs, ys, (a, b) -> id(a))
}

// The field call's result is a view of its argument, as a declared fn's
// is: a write to the argument ends it.
fn ends(bx: Bx) -> None {
    let xs = Mut List(1)
    let r = bx.f(xs)
    add(xs, 3)
    //~ error[fate-poison:shared-root]
    let _n = size(r)
}

//--- a_nested_fn_type_cannot_name_an_outer_one_s_parameter
//~ error[fn-type-roots:outer-param]
fn outer(a: Mut List<Int>, f: (a: Mut List<Int>) -> (b: Int) -> proj(a) List<Int>) -> None {
    let _g = f(a)
}

fn main() -> None {
    // Its own parameter, it may.
    let _h: (a: Mut List<Int>) -> (b: Mut List<Int>) -> proj(b) List<Int> = (a) -> (b) -> b
}

//--- a_value_s_result_in_its_parameter_is_in_the_places_that_parameter_views
// A value whose result is in its parameter fits where that parameter views
// named places and the result is in them; where the expected result names
// a parameter, the value's must name the same one, even when both views
// are of the same places.
fn second(a: proj(?r) Str, b: proj(?q) Str) -> proj(b) Str => b {
    return b
}

fn first(a: proj(?r) Str, b: proj(?q) Str) -> proj(a) Str => a {
    return a
}

fn both_in(xs: List<Str>, f: (a: proj(xs) Str, b: proj(xs) Str) -> proj(a) Str) -> None {
}

fn in_xs(xs: List<Str>, f: (a: proj(xs) Str) -> proj(xs) Str) -> None {
}

fn keep(w: proj(?root) Str) -> proj(w) Str => w {
    return w
}

fn main() -> None {
    let words = List("ann", "bo")
    //~ error[proj-type:root-mismatch]
    both_in(words, second)
    both_in(words, first)
    in_xs(words, keep)
}
