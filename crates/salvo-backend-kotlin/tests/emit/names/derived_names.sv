// Names Kotlin derives from a Salvo name [kt-derived-names]
// [backend-derived-names]: a type of the same package named like one is
// refused at emission, naming both declarations, rather than handed to
// kotlinc as a redeclaration. The near misses run in the CLI's run data
// (`platform/derived_names.sv`).

//--- a_type_named_like_an_effects_host_interface_is_refused
// `CounterPlatform` is the interface the host implements for `Counter`'s
// platform handlers. (No host file here, which is refused too.)
effect Counter {
    fn next(step: Int) -> Int => step
}

//~ refused[platform-tree:missing-host-file]
platform handler HostCounter(start: Int) for Counter

//~ refused[kt-derived-names:platform-interface]
struct CounterPlatform {
    n: Int
}

fn main() [use] {
    use StdConsole()
    use HostCounter(10)
    let c = CounterPlatform { n: next(1) }
    println("${c.n}")
}

//--- a_type_named_like_its_files_facade_is_refused
// `main.sv`'s top-level functions compile into the class `MainKt`.
//~ refused[kt-derived-names:file-facade]
struct MainKt {
    n: Int
}

fn main() [use] {
    use StdConsole()
    let m = MainKt { n: 2 }
    println("${m.n}")
}

//--- a_module_at_a_runtime_files_path_is_refused
// Module `wire` would be emitted as `wire.kt`, the runtime's codec file.
//~ refused[backend-derived-names:runtime-file]
import wire

fn main() [use] {
    use StdConsole()
    println(hi())
}
// FILE: wire.sv
export fn hi() -> Str {
    return "hi"
}

//--- a_module_at_a_runtime_files_path_without_case_is_refused
// Module `unions.union2` would be emitted as `unions/union2.kt`, which is the
// runtime's `unions/Union2.kt` on a file system that ignores case.
//~ refused[backend-derived-names:runtime-file]
import unions.union2

fn main() [use] {
    use StdConsole()
    println(pick(true)) over *
}
// FILE: unions/union2.sv
export fn pick(b: Bool) -> Int | Str {
    if b {
        return 1
    }
    return "one"
}

type IntOrStr = Int | Str
