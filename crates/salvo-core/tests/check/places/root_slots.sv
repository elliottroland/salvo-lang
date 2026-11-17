// A struct declares the roots its projection fields look into in
// parentheses after its type parameters; a use names them there
// [proj-root-slot] [proj-field] [proj-infer].

//--- a_result_names_its_roots
// [proj-root-slot] `-> Pair<T, U>(xs, ys)` lends `xs` and `ys`, and not
// `log`: a shape change of either root poisons the pair, one of `log` does
// not.
struct Pair<T, U>(a, b) {
    first: proj(a) T,
    second: proj(b) U
}

fn pair_up<T, U>(xs: List<T>, ys: List<U>, log: Mut List<Str>) -> Pair<T, U>(xs, ys) {
    add(log, "pair")
    return Pair { first: get(xs, 0) ?: unreachable!(), second: get(ys, 0) ?: unreachable!() }
}

fn show(p: Pair<Str, Int>) [use] -> None {
    use StdConsole()
    println("${p.first} ${p.second}")
}

fn main() [use] -> None {
    use StdConsole()
    let xs = Mut List("a")
    let ys = Mut List(1)
    let log = Mut List<Str>()
    let p = pair_up(xs, ys, log)
    add(log, "more")
    show(p)
    add(ys, 2)
    //~ error[fate-poison:shared-root]
    println(p.first)
}

//--- a_local_names_its_roots_and_is_checked
// [proj-root-slot] On a `let` the roots are inferred, or written and
// checked against what the value projects into.
struct Pair<T, U>(a, b) {
    first: proj(a) T,
    second: proj(b) U
}

fn pair_up<T, U>(xs: List<T>, ys: List<U>) -> Pair<T, U>(xs, ys) {
    return Pair { first: get(xs, 0) ?: unreachable!(), second: get(ys, 0) ?: unreachable!() }
}

fn main() -> None {
    let xs = List("a")
    let ys = List(1)
    let zs = List(2)
    let _n = size(zs)
    let _p: Pair<Str, Int>(xs, ys) = pair_up(xs, ys)
    //~ error[proj-root-slot:mismatch]
    let _q: Pair<Str, Int>(xs, zs) = pair_up(xs, ys)
    //~ error[proj-root-slot:not-a-value]
    let _r: Pair<Str, Int>(xs, nowhere) = pair_up(xs, ys)
}

//--- roots_are_named_all_or_none
// [proj-root-slot] A use names every root, or (in a parameter) none; a
// parameter's roots are anchors [proj-anchor], so each names another
// parameter.
struct Pair<T, U>(a, b) {
    first: proj(a) T,
    second: proj(b) U
}

//~ error[proj-root-slot:arity]
fn left<T, U>(xs: List<T>, ys: List<U>) -> Pair<T, U>(xs) {
    return unreachable!()
}

fn read<T, U>(xs: List<T>, ys: List<U>, p: Pair<T, U>(xs, ys)) -> None {
}

//~ error[proj-root-slot:param]
fn read_stray<T, U>(xs: List<T>, ys: List<U>, p: Pair<T, U>(xs, zs)) -> None {
}

//~ error[proj-root-slot:not-a-value]
fn stray<T, U>(xs: List<T>, ys: List<U>) -> Pair<T, U>(xs, zs) {
    return unreachable!()
}

//--- a_field_names_a_declared_root
// [proj-field] [proj-root-slot] A field's root must be one of the struct's.
struct One<T>(a) {
    //~ error[proj-field:source-named]
    item: proj(b) T
}

//--- roots_come_first_and_only_on_structs
// [proj-root-slot] Roots lead a struct's parentheses; a qualifier or type
// declares none.
//~ error[proj-root-slot:after-slot]
struct Late<T>(?cmp: (T, T) -> Int, a) {
    item: proj(a) T
}

//~ error[proj-root-slot:not-a-struct]
qualifier Odd<T>(a) for T {
    fn qualifies(x: T) -> Bool { return true }
}

//--- a_generic_literal_holding_a_projection_is_linked
// [proj-field] [fate-link] A literal whose type parameter is instantiated at
// a projection holds that borrow as a declared `proj` field does: a shape
// change of the root poisons it. A copy holds nothing.
struct Box<T> { item: T }

fn main() -> None {
    let xs = Mut List("a", "b", "c")
    let b = Box { item: get(xs, 0) ?: unreachable!() }
    let c = Box { item: copy(get(xs, 1) ?: unreachable!()) }
    add(xs, "d")
    //~ error[fate-poison:shared-root]
    let _i = b.item
    let _j = c.item
}

//--- a_fn_types_struct_roots_are_its_lends
// [proj-root-slot] [proj-infer-fn-type] A struct's roots on a fn type's
// result are the fn type's lends, as on a fn: `pick(xs, ys)` lends `xs`
// only, so `ys` may change while the pair lives.
struct Pair<T, U>(a, b) {
    first: proj(a) T,
    second: proj(b) U
}

fn use_pick(xs: Mut List<Str>, ys: Mut List<Str>, pick: (xs: List<Str>, ys: List<Str>) -> Pair<Str, Str>(xs, xs)) [Console] -> None => xs: Mut, ys: Mut, pick {
    let p = pick(xs, ys)
    add(ys, "z")
    println("${p.first} ${p.second}")
    add(xs, "w")
    //~ error[fate-poison:shared-root]
    println(p.first)
}
