// [name-casing] [name-dot] Namespaced structs and qualifiers, and the
// collision ban that keeps Rust's flattened spelling unambiguous.

// [name-dot] [mod-namespace] A namespaced name resolves as one dotted name,
// and its own struct is no namespace of it.
struct Holder {
    id: Environment.Id
}

namespace Environment {
    struct Id {
        value: Str
    }

    qualifier Tag for Str
}

//--- a union and a namespace may not share a name
// [name-kind] A union named like the namespace beside it is refused: an
// enum's cases are the union's tags (`type StorageClass = Standard | Unknown Str`).

// FILE: sc.sv
export namespace StorageClass {
    struct Standard {}
    struct Unknown { value: Str }
}

//~ error[name-kind:block]
export type StorageClass = StorageClass.Standard | StorageClass.Unknown

//--- a generic struct may not share its name with a namespace
// [name-kind] A struct defines the namespace of its name, generic or not.
//~ error[name-kind:block]
struct Pair<S, T> {
    first: S,
    second: T
}

namespace Pair {
    struct Entry {
        value: Str
    }
}

fn entry() [] -> Pair.Entry {
    return Pair.Entry { value: "x" }
}

//--- the concatenated spelling collides
// [name-dot] Nothing visible may carry the concatenated spelling — Rust
// flattens namespaced names and overload mangling uses the same form.
namespace Environment {
    //~ error[name-dot:flattened-collision]
    struct Id {
        value: Str
    }
}

struct EnvironmentId {
    value: Str
}

//--- the joined spelling collides
// [name-dot] Rust joins the segments with `_`, so `Environment.Id` is `Environment_Id`: a type
// of that name is refused beside it.
namespace Environment {
    //~ error[name-dot:flattened-collision]
    struct Id {
        value: Str
    }
}

struct Environment_Id {
    value: Str
}

//--- two dotted names that join alike
// [name-dot] A segment that holds an `_` can make two dotted names one: `A_b.c` and `A.b_c` are
// both `A_b_c`.
struct A { n: Int }
struct A_b { n: Int }

//~ error[name-dot:flattened-collision]
fn A.b_c(a: A) [] -> Int {
    return a.n
}

//~ error[name-dot:flattened-collision]
fn A_b.c(a: A_b) [] -> Int {
    return a.n
}

//--- the concatenated spelling collides with an import
// [name-dot] The ban reaches *imported* names too, which a file-scoped check
// would miss.

// FILE: other.sv
export struct EnvironmentId {
    value: Str
}

// FILE: main.sv
import other/EnvironmentId

namespace Environment {
    //~ error[name-dot:flattened-collision]
    struct Id {
        value: Str
    }
}

//--- importing a namespace brings its members
// [name-dot-import] Importing a namespace brings its members; importing a
// member directly works too.

// FILE: types.sv
export struct Holder {
    id: Environment.Id
}

export namespace Environment {
    struct Id {
        value: Str
    }
}

// FILE: main.sv
import types/Environment
import types/Holder

fn read(e: Holder) -> Str {
    return e.id.value
}

// FILE: member.sv
import types/Environment.Id

fn read(id: Environment.Id) -> Str {
    return id.value
}
