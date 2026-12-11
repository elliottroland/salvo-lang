// [implicit-recursive] [union-recursive] [union-arm-home] A function declared for a recursive
// union fills an implicit wanted for that union, inside its own body too (Q58): `J`'s `eq`
// fills the `?eq: (J, J) -> Bool` of `List<J>`'s `eq`. Walks over the union's view stop at its
// recursive positions, so none of these overflows the checker's stack; and a function in a named
// union's own body is at home there, whatever its arms are.

//--- an_eq_over_its_arms_fills_itself
type J = Arr List<J> | Str : Eq<self> {
    fn eq(a: J, b: J) -> Bool {
        return eq(a, b) over * else { false }
    }
}

//--- a_derived_eq
type J = Arr List<J> | Str : Eq<self> by auto

//--- a_body_function_is_at_home_in_its_union
type K = Brr List<K> | Str : Eq<self> {
    fn eq(a: K, b: K) -> Bool {
        return true
    }
}

//--- a_to_str_over_its_containers
type Json = Object Map<Str, Json> | Array List<Json> | Str | Number | Bool | Null : ToStr<self> {
    fn to_str(json: Json) -> Str {
        return when json {
            is Object o { o.to_str() }
            is Array a { a.to_str() }
            is Str s { "\"${s}\"" }
            is Number n { n.to_str() }
            is Bool b { b.to_str() }
            is Null { "null" }
        }
    }
}

//--- an_eq_over_every_arm_of_the_demo_json
// The `Object` arm reaches `Map`'s `eq` (its identities are no part of the payload's type) and
// the `Number` arm `Number`'s; `Null` has no `eq` of its own, so its leaf hands `a` and `b`
// back to this `eq`, which never ends if it is reached.
type Json = Object Map<Str, Json> | Array List<Json> | Str | Number | Bool | Null : Eq<self> {
    fn eq(a: Json, b: Json) -> Bool {
        //~ warning[fn-recursion-same:same-values]
        return eq(a, b) over * else { false }
    }
}

//--- the_demo_to_json_folds_an_optional_into_json_null
// [union-tag-scope] `Json.Null` is the payload-less tag as a value, and the join of the kept
// `Json` with it is `Json`, its `Number` arm holding every number.
type Json = Object Map<Str, Json> | Array List<Json> | Str | Number | Bool | Null
export fn to_json<T>(value: T?, ?to_json: (T) -> Json) -> Json { return value?.to_json() ?: Json.Null }
fn none_of(j: Json?) -> Json { return j ?: Null }

//--- two_recursive_unions_of_one_shape_are_two_types
// [union-recursive] [union-nominal] Relating two unions that name themselves ends: neither is
// the other, through their arms or as a whole.
type Json = Array List<Json> | Number : Eq<self> by auto
type J2 = Array List<J2> | Number : Eq<self> by auto
fn f(x: J2) [] -> Int { return 1 }
fn g(y: Json) [] -> Int {
    //~ error[call-resolve:no-overload]
    return f(y)
}
fn h(ys: List<Json>) [] -> List<J2> => !ys {
    //~ error[fn-syntax:return-mismatch]
    return ys
}

//--- a_generic_reached_for_the_union
type Json = Object Map<Str, Json> | Array List<Json> | Str | Null {
    fn to_json(j: Json) -> Json { return Null }
}
fn to_json<T>(value: T?, ?to_json: (T) -> Json) -> Json {
    if value is None {
        return Null
    }
    return to_json(value)
}
fn wrap(j: Json?) -> Json {
    return to_json(j)
}

//--- a_function_whose_own_implicit_needs_itself_is_refused
// A fill whose candidate needs an implicit only it answers, at the same type, is the cycle
// refusal: the knot is not tied through a candidate's own implicits.
struct Foo { n: Int }
fn show(x: Foo, ?show: (Foo) -> Str) [] -> Str => x { return "foo" }
fn shout(x: Foo, ?show: (Foo) -> Str) [] -> Str => x { return show(x) }
fn main() [use] {
    use StdConsole()
    //~ error[implicit-resolve:no-fit]
    println(shout(Foo { n: 1 }))
}

//--- an_implicit_wanted_at_an_uninferred_type_says_nothing_more
// [type-unknown-lenient] `v` could not be typed: its `to_str` is not refused again as a cycle.
type Json = Object Map<Str, Json> | Array List<Json> | Str | Null : ToStr<self> {
    fn to_str(json: Json) -> Str {
        return when json {
            is Object o {
                //~ error[struct-field-resolve:not-a-struct]
                let v = o.value
                v.to_str()
            }
            is Array a { a.to_str() }
            is Str s { s }
            is Null { "null" }
        }
    }
}

//--- derived_hash_order_and_text_fill_themselves
// [implicit-recursive] `hash`, `cmp` and `to_str` derived for a union that names itself fill the
// `List<J>` implicits of their own arms with themselves, as `eq` does.
type J = Arr List<J> | Str : Eq<self> by auto, Hashed<self> by auto, Ordered<self> by auto, ToStr<self> by auto
fn use_them(a: J, b: J) [] -> Str {
    return "${a} ${hash(a)} ${cmp(a, b)} ${a == b}"
}

//--- the_demo_json_derives_eq
type Json = Object Map<Str, Json> | Array List<Json> | Str | Number | Bool | Null : Eq<self> by auto

//--- a_generic_recursive_union_at_two_arguments
// [union-recursive] Two instances of one union that names itself are related by their arguments,
// and relating them through their arms ends.
type Tree<T> = Node List<Tree<T>> | Leaf T
fn ints(t: Tree<Int>) [] -> Int { return 1 }
fn longs(t: Tree<Long>) [] -> Int {
    //~ error[call-resolve:no-overload]
    return ints(t)
}

//--- a_join_with_no_type_written_finds_the_recursive_union
// [union-join] The holder's arms read with the union unfolded, as a value's type does: the join
// is `W`'s subset of `Arr` and `Nothing`, which a `W` takes.
type W = Arr List<W> | Text Str | Nothing
fn pick(c: Bool) [] -> W {
    let x = if c { Arr(List<W>()) } else { Nothing }
    let w: W = x
    return w
}
