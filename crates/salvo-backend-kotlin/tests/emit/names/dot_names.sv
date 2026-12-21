// Namespaced names [name-dot] [kt-nested-dot-name]: nested classes and the
// flat spelling of a namespaced qualifier in a function's name.

//--- dot_names_emit_nested_classes
// [name-dot] [kt-nested-dot-name] Namespaced structs emit as *nested*
// classes (never `inner`) and are referenced with the dotted name; a
// function of a namespaced qualifier takes its flat spelling as its name
// [fn-emit-name].
// A namespace of two structs, plus a namespaced qualifier with a function
// of its own, and a struct that holds them. (`DOT_NAMES` in codegen_tests.rs.)
// The namespace is an `object` holding its members, declared under their
// member segment only.
// Never `inner`: that would need an outer instance to construct.
//~ !emits: inner class
// References keep the dotted spelling — valid Kotlin nested access.
//~ emits: val id: Environment.Id
struct Setup {
    id: Environment.Id,
    name: Environment.Name
}

namespace Environment {
    //~ emits:     data class Id(
    struct Id {
        value: Str
    }

    //~ emits:     data class Name(
    struct Name {
        value: Str
    }

    qualifier Tag for Str

    //~ emits: fun Environment_Tag_label(
    fn Tag.label(t: Environment.Tag Str) -> Str {
        return "tagged ${t}"
    }
}

fn tag(value: Str) -> +Environment.Tag Str => !value {
    return value
}

fn Str.label(t: Str) -> Str {
    return "plain ${t}"
}

fn main() [use] -> None {
    use StdConsole()
    let env = Setup {
        //~ emits: Environment.Id(value = "prod")
        id: Environment.Id {value: "prod"},
        name: Environment.Name {value: "Production"}
    }
    println("${env.id.value} / ${env.name.value}")
    println(label(tag("t1")))
    println(label("t2"))
}
