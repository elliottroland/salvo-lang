// [union-refusal] [interp-union] An implicit parameter over a union that no
// function takes whole is a refusal asking for the carved form, `f(u) over
// *`, which fills the implicit once per arm. The one place a union's arms are
// filled with no `over` is an interpolation's part (and an `assert!`'s
// subject text), including the fills it reaches: `"${xs}"` with `xs:
// List<Str | Int>` fills the nested `?to_str` per arm, `println(xs)` does not.

//--- a_plain_call_is_refused_and_over_fills_it
fn show(n: Int) [] -> Str {
    return "int ${n}"
}

fn show(s: Str) [] -> Str {
    return "str ${s}"
}

fn label<T>(v: T, ?show: (T) -> Str) [] -> Str {
    return show(v)
}

fn labels(u: Int | Str, w: Int | Str | None) [] -> None {
    //~ error[implicit-resolve:no-fit]
    let _a = label(u)
    let _b = label(u) over *
    // `None` is no arm to fill: it is the arm `over *` skips when it is
    // narrowed away, and a union holding it is not filled whole either.
    //~ error[implicit-resolve:no-fit]
    let _c = label(w)
}

type IntOrStr = Int | Str

//--- println_of_a_union_is_refused_and_over_prints_it
fn prints(u: Int | Str, xs: List<Str | Int>) [Console] -> None {
    //~ error[implicit-fit:no-fill]
    println(u)
    println(u) over *
    //~ error[implicit-recursive:incomplete]
    println(xs)
}

type IntOrStr = Int | Str

//--- a_union_with_only_one_arms_text_is_refused_by_name
// `Result<Int, Int>` has no `to_str` of its own and `to_str(Int)` takes each
// arm: a plain call is refused, an interpolation runs per arm.
fn read(n: Int) [] -> Result<Int, Int> {
    if n > 0 {
        return Ok(n)
    }
    return Err(n)
}

fn arms_of_one_text() [Console] -> None {
    let r = read(5)
    //~ error[implicit-fit:no-fill]
    println(r)
    println(r) over *
    println("${r}")
}

//--- an_interpolated_union_runs_per_arm_without_a_whole_to_str
fn pick(b: Bool) [] -> Str | Int {
    if b {
        return "s"
    }
    return 3
}

fn maybe(b: Bool) [] -> Int | Str | None {
    if b {
        return None
    }
    return 1
}

fn texts() [] -> None {
    let u = pick(true)
    let _a = "${u}"
    let o = maybe(false)
    // `None` among the arms is not interpolated, whatever the other arms hold.
    //~ error[interp-no-none:optional-value]
    let _b = "${o}"
    if o !is None {
        let _c = "[${u}, ${o}]"
    }
}

type StrOrInt = Str | Int

//--- an_interpolated_union_prefers_the_whole_to_str
struct Circle { r: Int }
struct Square { side: Int }

fn to_str(c: Circle) [] -> Str {
    return "circle"
}

fn to_str(q: Square) [] -> Str {
    return "square"
}

type Shape = Circle | Square

fn to_str(s: Shape) [] -> Str {
    return "shape"
}

fn shapes(s: Shape) [Console] -> None {
    let _a = "${s}"
    println(s)
}

//--- a_nested_union_is_filled_per_arm_only_in_an_interpolation
fn texts(xs: List<Str | Int>, ms: List<List<Str | Int>>) [] -> None {
    let _a = "${xs}"
    let _b = "${ms}"
}

fn apply(f: (n: Int) -> Str) [] -> Str {
    return f(1)
}

fn in_a_lambda(xs: List<Str | Int>) [] -> None {
    let _a = apply((n) -> "${n} ${xs}")
}

fn a_body_inside_a_part_does_not_keep_the_flag(xs: List<Str | Int>) [Console] -> None {
    //~ error[implicit-recursive:incomplete]
    let _a = apply((n) -> show_it(xs))
}

fn show_it(xs: List<Str | Int>, ?to_str: (List<Str | Int>) -> Str) [] -> Str {
    return to_str(xs)
}

type StrOrInt = Str | Int

//--- a_struct_with_a_union_field_is_interpolated
struct Holder : ToStr<self> by auto { u: Str | Int }

fn holders(h: Holder) [Console] -> None {
    let _a = "${h}"
    println(h)
}

type StrOrInt = Str | Int

//--- a_to_str_with_an_implicit_over_a_union
struct W { u: Str | Int }

fn to_str(w: W, ?to_str: (Str | Int) -> Str) [] -> Str {
    return to_str(w.u)
}

fn texts(w: W) [Console] -> None {
    let _a = "${w}"
    //~ error[implicit-recursive:incomplete]
    println(w)
}

type StrOrInt = Str | Int

//--- an_assert_text_is_built_per_arm_of_a_nested_union
qualifier Short for List<Str | Int> {
    fn qualifies(xs: List<Str | Int>) -> Bool {
        return size(xs) < 2
    }
}

fn nested(xs: List<Str | Int>) [] -> None {
    assert!(xs is Short)
}

type StrOrInt = Str | Int

//--- an_explicit_to_str_over_a_union_asks_for_over
struct A { x: Int }
struct B { x: Int }

fn to_str(a: A) [] -> Str {
    return "a"
}

fn to_str(b: B) [] -> Str {
    return "b"
}

fn explicit(u: A | B) [] -> None {
    //~ error[call-resolve:no-overload]
    let _a = to_str(u)
    let _b = to_str(u) over *
    let _c = "${u}"
}

type AOrB = A | B

//--- the_flag_is_restored_after_an_interpolation
fn after(u: Int | Str, xs: List<Str | Int>) [Console] -> None {
    let _a = "${u} ${xs}"
    //~ error[implicit-fit:no-fill]
    println(u)
    assert!(xs is Short)
    //~ error[implicit-fit:no-fill]
    println(u)
}

qualifier Short for List<Str | Int> {
    fn qualifies(xs: List<Str | Int>) -> Bool {
        return size(xs) < 2
    }
}

type IntOrStr = Int | Str
