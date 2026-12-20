// [union-derive] A union instance with a free union anywhere in it (a row argument of two or
// more members, or an arm's payload that holds one) has no `eq`, `hash`, `cmp` or `to_str`: none
// is derived, filled in by a generic function's implicit or stamped automatically, and an instance
// of std's unions is declared nowhere. A use is written per member with `over` (`eq(a, b) over *
// else { false }`), which the refusal names; a union of the program's own with a row may declare
// the functions of an instance in its own file. A row of one type keeps std's generic functions,
// and an interpolation writes its `over *` too (`"${to_str(r) over *}"`). [free-union] A plain type variable never binds a free union.

//--- an_instance_with_a_free_union_has_no_derived_functions
struct A : Eq<self> by auto/, Hashed<self> by auto/, Ordered<self> by auto/, ToStr<self> by auto/ { n: Int }
struct B : Eq<self> by auto/, Hashed<self> by auto/, Ordered<self> by auto/, ToStr<self> by auto/ { n: Int }
type Bag<T, ...E> = Has T ?| Lost ...E
type Holder = Got Result<Int, A | B> | Nul

fn same<T>(a: T, b: T, ?eq: (T, T) -> Bool) [] -> Bool => a, b { return eq(a, b) }

fn a_result(r: Result<Int, A | B>, s: Result<Int, A | B>) [] -> Bool => r, s {
    //~ error[union-derive:free-union]
    let _ne = r != s
    //~ error[union-derive:free-union]
    let _lt = r < s
    //~ error[union-derive:free-union]
    let _h = hash(r)
    //~ error[union-derive:free-union]
    let _t = to_str(r)
    //~ error[implicit-recursive:incomplete]
    let _g = same(r, s)
    //~ error[union-derive:free-union]
    let _i = "${r}"
    let _j = "${to_str(r) over *}"
    //~ error[union-derive:free-union]
    return r == s
}

fn a_user_union_with_a_row(g: Bag<Int, A | B>, h: Bag<Int, A | B>) [] -> Bool => g, h {
    //~ error[union-derive:free-union]
    return g == h
}

fn a_union_holding_one_in_an_arm(x: Holder, y: Holder) [] -> Bool => x, y {
    //~ error[union-derive:free-union]
    return x == y
}

fn a_row_of_one_type(one: Result<Int, A>, two: Result<Int, A>) [] -> Bool => one, two {
    return one == two && same(one, two)
}

//--- a_set_or_an_expectation_fills_nothing_for_it
struct A : Eq<self> by auto/, Hashed<self> by auto/ { n: Int }
struct B : Eq<self> by auto/, Hashed<self> by auto/ { n: Int }

fn keys(r: Result<Int, A | B>) [] -> Int => !r {
    //~ error[implicit-resolve:no-fit]
    let s = Mut Set<Result<Int, A | B>>()
    add(s, r)
    return 0
}

//--- declared_per_instance_with_a_stamp
struct A : Eq<self> by auto/, Hashed<self> by auto/, Ordered<self> by auto/, ToStr<self> by auto/ { n: Int }
struct B : Eq<self> by auto/, Hashed<self> by auto/, Ordered<self> by auto/, ToStr<self> by auto/ { n: Int }
type Bag<T, ...E> = Has T ?| Lost ...E

fn eq(a: Bag<Int, A | B>, b: Bag<Int, A | B>) [] -> Bool => a, b by auto/eq
fn hash(value: Bag<Int, A | B>) [] -> Long => value by auto/hash
fn cmp(a: Bag<Int, A | B>, b: Bag<Int, A | B>) [] -> Int => a, b by auto/cmp
fn to_str(value: Bag<Int, A | B>) [] -> Str => value by auto/to_str

fn same<T>(a: T, b: T, ?eq: (T, T) -> Bool) [] -> Bool => a, b { return eq(a, b) }

fn uses(g: Bag<Int, A | B>, h: Bag<Int, A | B>) [] -> Bool => g, h {
    let _lt = g < h
    let _h = hash(g)
    let _t = to_str(g)
    let _s = same(g, h)
    return g == h
}

//--- a_stamp_or_a_field_needing_a_free_union_instance_is_refused
struct A : Eq<self> by auto/ { n: Int }
struct B : Eq<self> by auto/ { n: Int }
type Holder = Got Result<Int, A | B> | Nul

//~ error[union-derive:free-union]
type Keyed = Kept Result<Int, A | B> | Nul : Eq<self> by auto/

//~ error[union-derive:free-union]
struct Box : Eq<self> by auto/ { r: Result<Int, A | B> }

//--- a_set_led_by_a_tag_no_union_holds_is_none_beside_ok
struct Eof {}
type Verdict = Good Int | Bad Str

//~ error[union-set:none]
fn mixed(n: Int) [] -> Ok Int | Eof | Bad Str {
    return Eof {}
}

//--- an_instance_of_stds_result_declares_nothing
// The functions of an instance of std's `Result` are not declared in a program's file (std's
// union is no union of the file's); a use goes through `over`.
struct A : Eq<self> by auto/ { n: Int }
struct B : Eq<self> by auto/ { n: Int }

//~ error[union-arm-home:foreign-arm]
fn eq(a: Result<Int, A | B>, b: Result<Int, A | B>) [] -> Bool => a, b by auto/eq

fn same(r: Result<Int, A | B>, s: Result<Int, A | B>) [] -> Bool => r, s {
    return eq(r, s) over * else { false }
}

//--- a_plain_type_variable_binds_no_free_union
struct A : Eq<self> by auto/ { n: Int }
struct B : Eq<self> by auto/ { n: Int }

fn first<T, E>(a: Result<T, E>, b: Result<T, E>) [] -> Int => a, b { return 1 }
fn rowed<T, ...E>(a: Result<T, ...E>, b: Result<T, ...E>) [] -> Int => a, b { return 2 }

fn uses(r: Result<Int, A | B>, one: Result<Int, A>) [] -> Int => r, one {
    //~ error[call-resolve:no-overload]
    let _a = first(r, r)
    let _b = rowed(r, r)
    return first(one, one)
}
