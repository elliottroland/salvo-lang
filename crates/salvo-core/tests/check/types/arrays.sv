// [type-array] The array type is `Array<T>`, written like every other
// container: the qualifiers before `Array` are the array's own, the element's
// are inside the brackets, and no parentheses are needed for either.

//--- the_array_type
struct Player canbe Mut { name: Str }

fn count(...names: Array<Str>) -> Int => names {
    return size(names)
}

// The array's own `Mut` reads as written: a `Mut Array` may have its
// elements replaced and rearranged, an `Array<Mut Player>` its elements
// written through.
fn players(team: Array<Mut Player>, whole: Mut Array<Player>) -> None => team, whole {
    //~ type[Array<Mut Player>]
    type?(team)
    //~ type[Mut Array<Player>]
    type?(whole)
}

fn main() -> None {
    let _lists: Array<Mut List<Int>> = array_of(Mut List<Int>(), Mut List<Int>())
    //~ type[Array<Mut List<Int>>]
    type?(_lists)
    let _maybe: Array<Int>? = None
    //~ type[Array<Int>?]
    type?(_maybe)
    let _nested: Array<Mut Array<Int>> = array_of(array_of(1))
    //~ type[Array<Mut Array<Int>>]
    type?(_nested)
    let _n = count("a", "b")
}

//--- postfix_brackets_are_not_a_type
// The postfix spelling is retired: `[]` after a type is a plain parse error.
//~ error[syntax-expected:token]
fn f(xs: Int[]) -> None {
}

//--- one_type_argument
//~ error[type-array:arity]
fn f(xs: Array<Int, Str>) -> None => xs {
}

//~ error[type-array:arity]
fn g(xs: Array) -> None => xs {
}

//--- the_name_is_reserved
// A declaration may not take the name, since every type written `Array`
// is the array type.
//~ error[type-array:reserved-name]
struct Array { a: Int }

//~ error[type-array:reserved-name]
fn h<Array>(x: Int) -> Int {
    return x
}

//--- a_namespace_member_may_take_the_name
// A namespace's member is named through its namespace, so `Json.Array` and
// the array type never meet.
namespace Json {
    struct Array { items: List<Str> }
}

fn wrap(...items: Array<Str>) -> Json.Array => items {
    let list = Mut List<Str>()
    for s in items {
        add(list, copy(s))
    }
    return Json.Array { items: list }
}

//--- a_type_parameter_in_a_namespace_may_not
// A type parameter is named bare, inside a namespace as anywhere.
namespace N {
    //~ error[type-array:reserved-name]
    struct S<Array> { a: Int }
}
