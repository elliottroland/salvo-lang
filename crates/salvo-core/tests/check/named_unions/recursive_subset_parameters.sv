// [union-subset-arguments] A recursive named union reached through a subset parameter of a
// generic fn is checked, not unfolded without end: collecting the type variables of a subset
// reads its ceiling's arguments, never the arms it would unfold (`Json` holds `List<Json>`).

//--- a_generic_fn_takes_a_subset_of_a_recursive_union
type Json = Object Map<Str, Json> | Array List<Json> | Text Str | Number Int

fn pick<T>(json: Json.Object, fallback: T) -> T
=> !json, !fallback {
    return fallback
}

fn first<T>(items: Json.Array, fallback: T) -> T
=> !items, !fallback {
    return fallback
}

fn use_them(o: Json.Object, a: Json.Array) -> Int
=> !o, !a {
    let x = pick(o, 1)
    return first(a, x)
}

//--- a_subset_of_a_generic_union_over_a_recursive_union
type Tree = Node List<Tree> | Leaf Int

fn keep<T>(maybe: Tree?, fallback: T) -> T
=> !maybe, !fallback {
    return fallback
}

fn keep_result<T>(r: Result<Tree, Str>, fallback: T) -> T
=> !r, !fallback {
    return fallback
}

fn go(t: Tree?) -> Int
=> !t {
    return keep(t, 1)
}

//--- a_borrowed_optional_of_a_recursive_union_as_a_parameter
// The demo's `repr(value)` over `map.get(…)`: the parameter's subset is `Option` over a
// projection of the recursive union, whose variables are collected at the call.
type Doc = Fields Map<Str, Doc> | Items List<Doc> | Word Str | Blank

fn repr(doc: (Doc in ?s)?) -> Str {
    return "x"
}

fn look(m: Map<Str, Doc>, k: Str) -> Str {
    let v = m.get(k)
    return repr(v)
}
