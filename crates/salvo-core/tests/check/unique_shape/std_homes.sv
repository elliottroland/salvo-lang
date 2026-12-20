// [op-unique-shape] Shapes on std's types and on the structural types, from a
// program file: each is refused, and since std's file is not the program's
// to edit, the remedy is another name. Each shape is a program of its own:
// one function name is declared once per program [fn-unique].

//--- on_std_types
// D-2: the first explicit parameter's *base* type, qualifiers stripped: on
// `List` (module `std.core.list`) and on `Str` (`std.core.string`).
//~ error[op-unique-shape:outside-home]
fn eq<T>(a: NonEmpty List<T>, b: List<T>) [] -> Bool => a, b { return true }
//~ error[op-unique-shape:outside-home]
fn next(s: Mut Str) [] -> Char? => s: Mut { return None }

//--- ordinary_functions
// D-3: a name with another arity, or `eq`/`cmp`/`next` with another return,
// is an ordinary fn; implicit parameters are not counted.
struct Stepped canbe Mut { at: Int }
fn iter(list: List<Str>, step: Int) [] -> Mut Stepped => list, step { return Mut Stepped { at: step } }
fn eq(a: Int, b: Int) [] -> Int => a, b { return 0 }
fn cmp(a: Str, b: Str) [] -> Bool => a, b { return true }
fn List.next(n: Mut List<Int>) [] -> Int => n: Mut { return 0 }
fn to_str(a: Int, b: Int) [] -> Str => a, b { return "" }
fn plus(a: Int) [] -> Int => a { return a }
effect Counter {
    fn next(step: Int) -> Int => step
}

//--- one_explicit_parameter
// Only this is refused: one explicit parameter, the implicit not counted.
//~ error[op-unique-shape:outside-home]
fn to_str(x: Long, ?f: (x: Long) -> Str) [] -> Str => x { return f(x) }

//--- bare_type_parameter
// D-5: a bare type parameter has no home, so a shape on one is refused —
// the catch-all `fn to_str<T>(x: T)`.
//~ error[op-unique-shape:bare-type-param]
fn to_str<T>(x: T) [] -> Str => x { return "?" }
//~ error[op-unique-shape:bare-type-param]
fn eq<T>(a: T, b: T) [] -> Bool => a, b { return true }

// D-5: the structural types' homes in std — tuples and fn types in
// `std.core.basic`, arrays in `std.core.array`, an `eff[E]` handle where
// `Eff` is declared (`std.core.actor`); a literal type is on its base
// (`Str`, `std.core.string`). [union-arm-home] A union's home is per arm, so
// `Int | Str` and `Bool?` are refused for their arms (`Int`'s and `Bool`'s
// file, `std.core.basic`).

//--- tuple_home
//~ error[op-unique-shape:outside-home]
fn eq<A, B>(a: (A, B), b: (A, B)) [] -> Bool => a, b { return true }

//--- fn_type_home
//~ error[op-unique-shape:outside-home]
fn to_str(f: (x: Int) -> Int) [] -> Str => f { return "fn" }

//--- union_home
//~ error[union-arm-home:foreign-arm]
fn to_str(x: Int | Str) [] -> Str => x { return "u" }

type IntOrStr = Int | Str

//--- optional_home
//~ error[union-arm-home:foreign-arm]
fn to_str(x: Bool?) [] -> Str => x { return "o" }

//--- array_home
//~ error[op-unique-shape:outside-home]
fn to_str(xs: Array<Int>) [] -> Str => xs { return "a" }

//--- eff_handle_home
//~ error[op-unique-shape:outside-home]
fn to_str(c: eff[Console]) [] -> Str => c { return "h" }

//--- literal_home
//~ error[op-unique-shape:outside-home]
fn to_str(x: "A") [] -> Str => x { return "A" }

//--- a_declared_unions_arms_are_the_files
// [union-arm-home] A declared union's shapes live where its arms are (here,
// `A` and `B` are this file's).
struct A {}
struct B {}
type Shape = A | B
fn to_str(s: Shape) [] -> Str => s { return "shape" }

//--- an_alias_names_its_type
// A non-union alias names the type it expands to [type-alias], so its shapes
// live with that type (`List`).
type Grid = List<Int>
//~ error[op-unique-shape:outside-home]
fn to_str(g: Grid) [] -> Str => g { return "grid" }
