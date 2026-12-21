// Namespaced names [name-dot].

//--- dot_names_flatten
// The same namespace program the Kotlin backend nests: Rust flattens the
// names instead.
// [name-dot] [rs-fn-mangling] Rust joins a namespaced name with `_`
// (`Environment.Id` → `Environment_Id`), and a function of a namespaced qualifier likewise.
struct Setup {
    //~ emits(main.rs): pub id: crate::Environment_Id,
    id: Environment.Id,
    name: Environment.Name
}

namespace Environment {
    // No dots survive in emitted Rust identifiers.
    //~ !emits(main.rs): crate::Environment.Id
    //~ emits(main.rs): pub struct Environment_Id {
    struct Id {
        value: Str
    }

    //~ emits(main.rs): pub struct Environment_Name {
    struct Name {
        value: Str
    }

    qualifier Tag for Str

    //~ emits(main.rs): pub fn Environment_Tag_label(
    fn Tag.label(t: Environment.Tag Str) -> Str {
        return "tagged ${t}"
    }
}

fn tag(value: Str) -> +Environment.Tag Str
=> !value {
    return value
}

fn Str.label(t: Str) -> Str {
    return "plain ${t}"
}

fn main() [use] -> None {
    use StdConsole()
    let env = Setup {
        id: Environment.Id {value: "prod"},
        name: Environment.Name {value: "Production"}
    }
    println("${env.id.value} / ${env.name.value}")
    println(label(tag("t1")))
    println(label("t2"))
}
