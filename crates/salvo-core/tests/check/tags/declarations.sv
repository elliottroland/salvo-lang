// [tag-decl] Tag declarations: accepted, with no meaning yet. A tag shares
// the names of types, qualifiers and effects. Test tags are named apart
// from std's `Ok` and `Err`, which are still provenance qualifiers.

//--- declarations_are_accepted
// A generic tag, a payload-less one, an exported one, and one whose doc
// comment says the compiler knows it.

tag Good<T>
tag Timeout
export tag Bad<E>
// A tag the compiler names.
// @compilerknown
tag Known<T>

// Names called `tag` stay names.
struct Event {
    tag: Str
}

fn tag(e: Event) -> Str { return e.tag }

fn main() -> None {
    let e = Event { tag: "a" }
    let tag = tag(e)
    let _n = tag
}

//--- a_tag_clashes_with_a_type_of_its_module
// [tag-decl] One name, two kinds, one module.
//~ error[tag-decl:clash]
tag Point<T>
struct Point {
    x: Int
}

//--- a_tag_clashes_with_a_qualifier_and_an_effect
//~ error[tag-decl:clash]
tag Stamp
qualifier Stamp for Int
//~ error[tag-decl:clash]
tag Log
effect Log {
    fn log(s: Str) -> None => s
}

//--- a_tag_clashes_with_a_part_list
//~ error[tag-decl:clash]
tag Key
over Key = Int | *

//--- a_tag_clashes_with_std_core
// [tag-decl] `std.core`'s names are every file's: `Ok` is a qualifier there.
//~ error[tag-decl:clash]
tag Ok<T>

//--- an_import_clashes_with_a_tag
// [tag-decl] A struct imported beside a tag of the module.
// FILE: main.sv
//~ error[tag-decl:clash]
import shapes.Shape
tag Shape

// FILE: shapes.sv
export struct Shape {
    x: Int
}

//--- an_exported_tag_is_imported
// FILE: main.sv
import marks.Flag

fn main() -> None {
    let _f = Flag
}

// FILE: marks.sv
export tag Flag

//--- a_private_tag_is_not_imported
// FILE: main.sv
//~ error[mod-export:not-exported]
import marks.Flag

// FILE: marks.sv
tag Flag

//--- a_tag_with_several_parameters_is_refused
// [tag-decl] A tag has one payload.
//~ error[tag-decl:params]
tag Pair<A, B>

//--- a_tag_in_a_namespace_is_refused
// [tag-decl] A tag is written before its payload; a namespaced name has no
// such spelling.
namespace Marks {
    //~ error[tag-decl:namespace]
    tag Flag<T>
}

//--- a_tag_name_is_declared_once
// [tag-decl] A tag is its written name in a type until the erase boundary
// keys them, so two modules declaring one name would be one type.
// FILE: main.sv
import marks.Flag

fn main() -> None {
    let _f = Flag
}

// FILE: marks.sv
export tag Flag

// FILE: other.sv
//~ error[tag-decl:duplicate]
tag Flag
