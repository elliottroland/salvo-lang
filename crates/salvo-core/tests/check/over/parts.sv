// [call-over] Named part lists: `over Key = Json | *` names alternatives a
// clause takes in its place, in written order. How many calls each makes is
// asserted in `over_tests.rs`.

//--- used
struct Num { value: Int }
struct Txt { value: Str }
struct Nul {}
type Json = Num | Txt | Nul

over Key = Json | *
over Cross = (Json, Str) | (Str, Json)
// A list naming another, which expands in turn.
over All = Key | Cross
over Wrapped = All

fn Json.f(a: Json, b: Json) [] -> Int { return 1 }
fn Str.f(a: Str, b: Str) [] -> Int { return 2 }
fn Num.f(a: Json, b: Str) [] -> Int { return 3 }
fn Txt.f(a: Str, b: Json) [] -> Int { return 4 }
fn Json.show(j: Json) [] -> Str { return "json" }
fn Str.show(s: Str) [] -> Str { return "str" }

// A list used alone, at one position and at two.
fn alone(u: Json | Str) [] -> Str {
    return show(u) over Key
}
fn pair(a: Json | Str, b: Json | Str) [] -> Int {
    return f(a, b) over Key else { 0 }
}

// Mixed with a written alternative, which keeps its place in the claims.
fn mixed(a: Json | Str, b: Json | Str) [] -> Int {
    let r = f(a, b) over Key | (Str, Json) else { 0 }
    //~ type[Int]
    type?(r)
    return r
}

// A list in a list, and a list of nothing but a list.
fn nested(a: Json | Str, b: Json | Str) [] -> Int {
    return f(a, b) over Wrapped
}

// A list claims like what it stands for: `All` already claims `(Str, Json)`.
fn overlap(a: Json | Str, b: Json | Str) [] -> Int {
    //~ error[call-over:overlap]
    return f(a, b) over All | (Str, Json)
}

// A list of tuples fixes the arity; the error names the list.
fn arity(u: Json | Str) [] -> Str {
    //~ error[call-over:arity]
    return show(u) over Cross
}

// A list stands for alternatives, never for a part.
fn inside(a: Json | Str, b: Json | Str) [] -> Int {
    //~ error[call-over:parts-in-part]
    return f(a, b) over (Key, Str) | * else { 0 }
}

type JsonOrStr = Json | Str

//--- declarations
provenance qualifier Valid<T> for T
struct Num { value: Int }
struct Txt { value: Str }
type Json = Num | Txt

//~ error[call-over:cyclic-parts]
over A = B | Str
//~ error[call-over:cyclic-parts]
over B = A | Json
//~ error[call-over:cyclic-parts]
over Me = Me
//~ error[call-over:parts-generic]
over G = T | Str
//~ error[call-over:parts-generic]
over G2 = (Valid K2, Str)
//~ error[name-resolve:unknown-type]
over Typo = Jsno | Str
//~ error[call-over:parts-in-part]
over In = (A, Str)
// An unused list is not an error.
over Unused = Json | Str

fn Json.show(j: Json) [] -> Str { return "json" }
fn Str.show(s: Str) [] -> Str { return "str" }

// A clause naming a broken list adds nothing to what its declaration says.
fn uses(u: Json | Str) [] -> Str {
    let _a = show(u) over A
    let _b = show(u) over Typo
    return show(u) over G
}

type JsonOrStr = Json | Str

//--- a_part_with_value_arguments
// A part's value arguments name values: the list is as sound as the clause
// that writes the part itself.
fn h(k: Int) [] -> Long { return 1 }
fn e(a: Int, b: Int) [] -> Bool { return a == b }

over Keyed = Set<Int>(h, e) | *

fn Set.show(s: Set<Int>(h, e)) [] -> Str { return "set" }
fn Str.show(s: Str) [] -> Str { return "str" }

fn direct(u: Set<Int>(h, e) | Str) [] -> Str {
    return show(u) over Set<Int>(h, e) | *
}
fn listed(u: Set<Int>(h, e) | Str) [] -> Str {
    let r = show(u) over Keyed
    //~ type[Str]
    type?(r)
    return r
}

type SetOrStr = Set<Int>(h, e) | Str

//--- else_is_never_part_of_a_list
//~ error[call-over:parts-else]
over E = Str else { 1 }

//--- imported
// FILE: keys.sv
export struct Num { value: Int }
export struct Txt { value: Str }
export type Json = Num | Txt
// Its types resolve here, where it is declared.
export over Key = Json | *
over Private = Json | *

// FILE: main.sv
import keys/Json
import keys/Num
import keys/Key

fn Json.show(j: Json) [] -> Str { return "json" }
fn Str.show(s: Str) [] -> Str { return "str" }

fn shown(u: Json | Str) [] -> Str {
    return show(u) over Key
}

fn private(u: Json | Str) [] -> Str {
    //~ error[name-resolve:unknown-type]
    return show(u) over Private
}

type JsonOrStr = Json | Str

//--- its_types_are_its_own
// FILE: keys.sv
export struct Num { value: Int }
export struct Txt { value: Str }
export type Json = Num | Txt
export over Key = Json | *

// FILE: main.sv
// Neither `Json` nor its arms are imported, and `Json` here is another type:
// the list's `Json` is still the one its declaration sees.
import keys/Key

struct Json { value: Int }
type JsonOrStr = Json | Str

fn Json.show(j: Json) [] -> Str { return "mine" }
fn Str.show(s: Str) [] -> Str { return "str" }

fn shown(u: Json | Str) [] -> Str {
    //~ error[call-over:no-such-arm]
    return show(u) over Key
}

//--- a_renamed_import_is_no_cycle
// FILE: other.sv
export over Key = Str

// FILE: main.sv
import other/Key as OtherKey

over Key = OtherKey | Int

fn Str.show(s: Str) [] -> Str { return "s" }
fn Int.show(i: Int) [] -> Str { return "i" }

fn shown(u: Str | Int) [] -> Str {
    return show(u) over Key
}

type StrOrInt = Str | Int

//--- a_whole_module_import_gives_way
// FILE: other.sv
export struct Key { value: Int }
export over Other = Str

// FILE: main.sv
// A whole-module import never fights a declaration: its `Key` is left out.
import other/

over Key = Str | *
struct Other {}

//~ error[name-resolve:unknown-type]
fn k(x: Key) [] -> Int { return 1 }
fn o(x: Other) [] -> Int { return 1 }

//--- a_list_and_a_type_of_one_name
struct Dup {}
//~ error[mod-collision:part-list]
over Dup = Str
//~ error[mod-collision:part-list]
over Console = Str
//~ error[mod-collision:part-list]
over Int = Str

//--- a_list_and_a_type_across_imports
// FILE: keys.sv
export over Key = Str | *
export struct Other {}

// FILE: other.sv
export struct Key {}
export over Other = Str

// FILE: main.sv
import keys/Key
//~ error[mod-collision:part-list]
import other/Key
import keys/Other
//~ error[mod-collision:part-list]
import other/Other

//--- in_a_namespace
namespace Ns {
    //~ error[mod-namespace:not-a-declaration]
    over Key = Str
}
