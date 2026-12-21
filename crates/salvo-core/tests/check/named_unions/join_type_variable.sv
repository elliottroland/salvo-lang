// [type-union-join] A type variable bound by several arguments joins them as the branches of an
// `if` do, in every case: the same values give the same type, or both refuse. Each case checks the
// two forms side by side.

//--- plain_types_join_in_a_declared_union
type IntOrStr = Int | Str

fn pick<T>(a: T, b: T, first: Bool) -> T {
    return if first { a } else { b }
}

fn pick3<T>(a: T, b: T, c: T, first: Bool) -> T {
    return if first { a } else { b }
}

struct Pair<T> {
    a: T
    b: T
}

fn main() -> None {
    let c = true
    let _if = if c { 1 } else { "s" }
    type!(_if: IntOrStr)
    let _call = pick(1, "s", c)
    type!(_call: IntOrStr)
    let _flip = pick("s", 1, c)
    type!(_flip: IntOrStr)
    let _three = pick3(1, "s", 2, c)
    type!(_three: IntOrStr)
    let _list = List(1, "s")
    type!(_list: NonEmpty List<IntOrStr>)
    let _pair = Pair { a: 1, b: "s" }
    type!(_pair: Pair<IntOrStr>)
    let _same = pick(1, 2, c)
    type!(_same: Int)
}

//--- an_arm_subset_of_a_larger_union
type Three = Int | Str | Bool

fn pick<T>(a: T, b: T, first: Bool) -> T {
    return if first { a } else { b }
}

fn main() -> None {
    let c = true
    let _if = if c { 1 } else { "s" }
    type!(_if: Three.(Int | Str))
    let _call = pick(1, "s", c)
    type!(_call: Three.(Int | Str))
    let _more = pick(pick(1, "s", c), true, c)
    type!(_more: Three)
    let _more_if = if c { if c { 1 } else { "s" } } else { true }
    type!(_more_if: Three)
}

//--- tags_and_arm_subsets
type V = Good Int | Bad Str | Ugly

fn pick<T>(a: T, b: T, first: Bool) -> T {
    return if first { a } else { b }
}

fn main() -> None {
    let c = true
    let g: V.Good = Good 1
    let _if = if c { Good 1 } else { Bad "x" }
    type!(_if: V.(Good | Bad))
    let _call = pick(Good 1, Bad "x", c)
    type!(_call: V.(Good | Bad))
    let _set = pick(g, Ugly, c)
    type!(_set: V.(Good | Ugly))
    let _set_if = if c { g } else { Ugly }
    type!(_set_if: V.(Good | Ugly))
}

//--- never_is_the_bottom
type IntOrStr = Int | Str

fn pick<T>(a: T, b: T, first: Bool) -> T {
    return if first { a } else { b }
}

//~ warning[fn-recursion-always:every-path]
fn stop(n: Int) -> Never {
    return stop(n + 1)
}

fn main() -> None {
    let c = true
    let _if = if c { 1 } else { stop(0) }
    type!(_if: Int)
    let _call = pick(1, stop(0), c)
    type!(_call: Int)
    let _flip = pick(stop(0), "s", c)
    type!(_flip: Str)
}

//--- claimed_values_join_in_a_claimed_union
provenance qualifier Good<T> for T
provenance qualifier Bad<T> for T
fn good<T canbe linear>(value: T) [] -> +Good T => !value { return value }
fn bad<T canbe linear>(value: T) [] -> +Bad T => !value { return value }

type Verdict = Good Int | Bad Str

fn pick<T>(a: T, b: T, first: Bool) -> T {
    return if first { a } else { b }
}

fn main() -> None {
    let c = true
    let g = good(1)
    let b = bad("x")
    let _if = if c { g } else { b }
    type!(_if: Verdict)
    let _call = pick(g, b, c)
    type!(_call: Verdict)
}

//--- values_no_union_holds_are_refused_by_both
type IntOrStr = Int | Str

fn pick<T>(a: T, b: T, first: Bool) -> T {
    return if first { a } else { b }
}

fn main() -> None {
    let c = true
    //~ error[union-join:none]
    let _if = if c { 1 } else { true }
    //~ error[call-resolve:no-overload]
    let _call = pick(1, true, c)
}

//--- two_unions_holding_the_values_are_ambiguous_for_both
type First = Int | Str
type Second = Str | Int | Bool

fn pick<T>(a: T, b: T, first: Bool) -> T {
    return if first { a } else { b }
}

fn main() -> None {
    let c = true
    //~ error[union-join:ambiguous]
    let _if = if c { 1 } else { "s" }
    //~ error[call-resolve:no-overload]
    let _call = pick(1, "s", c)
}

//--- a_written_type_names_the_union
type First = Int | Str
type Second = Str | Int | Bool

fn pick<T>(a: T, b: T, first: Bool) -> T {
    return if first { a } else { b }
}

fn main() -> None {
    let c = true
    let _if: First = if c { 1 } else { "s" }
    let _call: First = pick(1, "s", c)
    let _call2: Second = pick(1, "s", c)
}

//--- a_join_ranks_below_a_fit_without_one
type IntOrStr = Int | Str

fn IntOrStr.which<T>(a: T, b: T) -> Int {
    return 1
}

fn which<A, B>(a: A, b: B) -> Str {
    return "two"
}

fn main() -> None {
    let _joined = which(1, "s")
    type!(_joined: Str)
}

//--- a_concrete_overload_beside_a_generic_one
type IntOrStr = Int | Str

fn IntOrStr.both(a: IntOrStr, b: IntOrStr) -> Str {
    return "union"
}

fn both<T>(a: T, b: T) -> Int {
    return 1
}

fn main() -> None {
    let _mixed = both(1, "s")
    type!(_mixed: Str)
    let _ints = both(1, 2)
    type!(_ints: Str)
}

//--- the_unions_of_the_scope_the_join_is_written_in
// FILE: lib.sv
type Theirs = Int | Str

export fn pick<T>(a: T, b: T, first: Bool) -> T {
    return if first { a } else { b }
}

export struct Pair<T> {
    a: T
    b: T
}

export fn theirs(c: Bool) -> Int {
    let _v = pick(1, "s", c)
    type!(_v: Theirs)
    let _w = if c { 1 } else { "s" }
    type!(_w: Theirs)
    return 1
}

// FILE: main.sv
import lib/

type Mine = Int | Str

fn main() -> None {
    let c = true
    let _if = if c { 1 } else { "s" }
    type!(_if: Mine)
    let _call = pick(1, "s", c)
    type!(_call: Mine)
    let _pair = Pair { a: 1, b: "s" }
    type!(_pair: Pair<Mine>)
    let _nested = pick(pick(1, "s", c), "t", c)
    type!(_nested: Mine)
}

//--- a_union_of_the_callee_is_not_the_callers
// FILE: lib.sv
type Hidden = Int | Bool

export fn pick<T>(a: T, b: T, first: Bool) -> T {
    return if first { a } else { b }
}

export fn inside(c: Bool) -> Int {
    let _v = pick(1, true, c)
    let _w = if c { 1 } else { true }
    type!(_w: Hidden)
    type!(_v: Hidden)
    return 1
}

// FILE: main.sv
import lib/

fn main() -> None {
    let c = true
    //~ error[union-join:none]
    let _if = if c { 1 } else { true }
    //~ error[call-resolve:no-overload]
    let _call = pick(1, true, c)
    //~ error[call-resolve:no-overload]
    let _nested = pick(pick(1, 2, c), true, c)
}

//--- a_stamped_template_joins_in_its_files_union
// FILE: deriv.sv
export fns Tagged<T> {
    fn tag(value: T) -> Int
}

type Inner = Int | Str

export fn pick<T>(a: T, b: T, first: Bool) -> T {
    return if first { a } else { b }
}

export comptime fn tag<T is Struct>(value: T) [] -> Int => value {
    let c = true
    let _call = deriv/pick(1, "s", c)
    type!(_call: Inner)
    let _if = if c { 1 } else { "s" }
    type!(_if: Inner)
    return 1
}
// FILE: main.sv
import deriv/

struct Point : Tagged<self> by deriv/ {
    n: Int
}

//--- a_stamp_sees_the_sites_union_for_a_call
// The stamp's scope holds the site's types too: two unions hold the values, which an `if` there
// is also ambiguous over.
// FILE: deriv.sv
export fns Tagged<T> {
    fn tag(value: T) -> Int
}

type Inner = Int | Str

export fn pick<T>(a: T, b: T, first: Bool) -> T {
    return if first { a } else { b }
}

export comptime fn tag<T is Struct>(value: T) [] -> Int => value {
    let c = true
    let _call = deriv/pick(1, "s", c)
    return 1
}
// FILE: main.sv
import deriv/

type Site = Int | Str

//~ error[call-resolve:no-overload]
struct Point : Tagged<self> by deriv/ {
    n: Int
}

//--- a_one_arm_union_is_no_member_of_a_row
// A one-arm union that is none of a row's members converts into it on no path, though its payload
// would enter a member's arm (`C1 Int`'s `Int` into `A1 Int`): not a binding, an argument, a return,
// a field, a list element, a tag's payload, a `?:` or a generic's row.
type A = A1 Int
type B = B1 Int
type C = C1 Int

struct S {
    v: Result<Int, A | B>
}
struct G<T> {
    v: T
}

fn ab(c: Bool) -> Result<Int, A | B> {
    return Ok 1
}
fn rc(c: Bool) -> Result<Int, C> {
    return Ok 1
}
fn take(r: Result<Int, A | B>) -> Int {
    return 1
}
fn fail<...E>(e: ...E) -> Result<Int, ...E> {
    return Err(e)
}
fn ret(c: C) -> Result<Int, A | B> => !c {
    //~ error[type-union:no-arm]
    //~ error[fn-syntax:return-mismatch]
    return Err(c)
}
fn ret2(r: Result<Int, C>) -> Result<Int, A | B> => !r {
    //~ error[fn-syntax:return-mismatch]
    return r
}

fn main() -> None {
    let flag = true
    let c: C = C1 1
    let r = rc(flag)
    //~ error[var-let-infer:annotation-mismatch]
    let _let: Result<Int, A | B> = r
    //~ error[type-union:no-arm]
    //~ error[var-let-infer:annotation-mismatch]
    let _err: Result<Int, A | B> = Err(c)
    //~ error[call-resolve:no-overload]
    let _arg = take(r)
    //~ error[struct-decl:field-mismatch]
    let _field = S { v: r }
    let _gen = G { v: ab(flag) }
    //~ error[struct-decl:field-mismatch]
    let _gen2: G<Result<Int, A | B>> = G { v: r }
    //~ error[var-let-infer:annotation-mismatch]
    let _fail: Result<Int, A | B> = fail(c)
    //~ error[ctor-sugar:no-fit]
    let _list: List<Result<Int, A | B>> = List(ab(flag), r)
    //~ error[var-let-infer:annotation-mismatch]
    let _elvis: Result<Int, A | B> = ab(flag) ?: r
}

//--- rows_join_in_a_type_variable_as_in_an_if
type A = A1 Int
type B = B1 Int
type C = C1 Int

fn ra(c: Bool) -> Result<Int, A> {
    return Ok 1
}
fn rb(c: Bool) -> Result<Int, B> {
    return Ok 2
}
fn rc(c: Bool) -> Result<Int, C> {
    return Ok 3
}
fn rab(c: Bool) -> Result<Int, A | B> {
    return Ok 4
}

fn pick<T>(a: T, b: T, first: Bool) -> T {
    return if first { a } else { b }
}

fn pick3<T>(a: T, b: T, c: T, first: Bool) -> T {
    return if first { a } else { b }
}

fn main() -> None {
    let c = true
    let _if = if c { ra(c) } else { rb(c) }
    type!(_if: Result<Int, A | B>)
    let _call = pick(ra(c), rb(c), c)
    type!(_call: Result<Int, A | B>)
    let _into = pick(rab(c), rc(c), c)
    type!(_into: Result<Int, A | B | C>)
    let _into_if = if c { rab(c) } else { rc(c) }
    type!(_into_if: Result<Int, A | B | C>)
    let _out = pick(rc(c), rab(c), c)
    type!(_out: Result<Int, A | B | C>)
    let _three = pick3(ra(c), rb(c), rc(c), c)
    type!(_three: Result<Int, A | B | C>)
    let _three_if = if c { ra(c) } elif c { rb(c) } else { rc(c) }
    type!(_three_if: Result<Int, A | B | C>)
}

//--- a_nested_join_is_no_join_of_the_struct_literal
// A field whose value is itself a joining call leaves the literal's own argument as the field's type.
type IntOrStr = Int | Str

fn pick<T>(a: T, b: T, first: Bool) -> T {
    return if first { a } else { b }
}

struct Box<T> {
    v: T
}

fn main() -> None {
    let c = true
    let _boxed = Box { v: pick(1, "s", c) }
    type!(_boxed: Box<IntOrStr>)
    let _plain = Box { v: 1 }
    type!(_plain: Box<Int>)
}
