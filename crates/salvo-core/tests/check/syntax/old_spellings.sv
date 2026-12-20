// The spellings the naming rework replaced are plain parse errors, one program
// each: a parse error stops a program. The new spellings are the corpus's and
// the other areas'.

//--- a_module_selector
// [at-selector]
// A module is written `module/name`.
//~ error[fn-must-return:missing-return]
fn probe(xs: List<Int>) -> Int {
    //~ error[at-selector:removed]
    return size@list(xs)
}

//--- a_type_selector
// [at-selector]
// A function of a type is written `Type.name`.
//~ error[fn-must-return:missing-return]
fn probe(a: Int, b: Int) -> Int {
    //~ error[at-selector:removed]
    return cmp@Person(a, b)
}

//--- an_effect_selector
// [at-selector]
// A member of an effect is written `Effect.member`.
//~ error[fn-must-return:missing-return]
fn probe(h: Int) -> Int {
    //~ error[at-selector:removed]
    return close@Fs(h)
}

//--- a_dotted_import
// A module is written `std/json/`, a name of one `std/json/Json`.
//~ error[mod-import-module:path-prefix]
//~ error[syntax-expected:item]
import std.json

//--- a_type_named_head
// A constructor is a `constructor fn` in its type's namespace.
//~ error[name-casing:value-name-uppercase]
//~ error[syntax-expected:token]
fn Mut List<T>(first: T) -> Mut List<T> => !first {
    return Mut List(first)
}

//--- a_rename
// A function that needs its own name is declared in a namespace of its own.
//~ error[syntax-expected:item]
//~ error[syntax-expected:token]
rename fn add2 = add(a: Int, b: Int)

//--- a_refn_with_a_module_selector
// A refinement names a module as a call does: `refn core/list/add(…)`.
//~ error[syntax-expected:token]
refn add@core.list(list: Mut List<Int>, elem: Int) => list: +NonEmpty

//--- an_unmarked_by_module
// A module on its own ends with `/`: `by auto/`.
//~ error[syntax-expected:identifier]
struct Point : Hashed<self> by @auto {
    x: Int
}

//--- an_unmarked_by_module_without_a_slash
// [obligation-by] [path-slash] `by auto` names a comptime fn, and none is called `auto`:
// the module is `by auto/`.
//~ error[obligation-by:unmarked-module]
struct Point : Ordered<self> by auto {
    x: Int
}

//--- the_sugar_still_calls_the_constructors
// `List(1, 2)` and `Mut List<Int>()` are the language: calls of
// `List.new` and `List.Mut.new_empty`.
fn probe() -> Int {
    let xs = List(1, 2)
    let ys = Mut List<Int>()
    ys.add(3)
    return xs.size() + ys.size()
}
