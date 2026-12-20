// Names Rust derives from a Salvo name [rs-derived-names]
// [backend-derived-names]: a type of the same module named like one is
// refused at emission, naming both declarations, rather than handed to rustc
// as a name defined twice. The near misses run in the CLI's run data
// (`platform/derived_names.sv`).

//--- a_type_named_like_an_effects_host_trait_is_refused
// `CounterPlatform` is the trait the host implements for `Counter`'s
// platform handlers. (No host file here, which is refused too.)
effect Counter {
    fn next(step: Int) -> Int => step
}

//~ refused[platform-tree:missing-host-file]
platform handler HostCounter(start: Int) for Counter

//~ refused[rs-derived-names:platform-trait]
struct CounterPlatform {
    n: Int
}

fn main() [use] {
    use StdConsole()
    use HostCounter(10)
    let c = CounterPlatform { n: next(1) }
    println("${c.n}")
}

//--- a_type_named_like_a_threadsafe_handlers_host_trait_is_refused
// A `threadsafe` platform handler's trait is `<Effect>PlatformSync`.
effect Counter {
    fn next(step: Int) -> Int => step
}

//~ refused[platform-tree:missing-host-file]
threadsafe platform handler HostCounter(start: Int) for Counter

//~ refused[rs-derived-names:platform-trait]
type CounterPlatformSync = Int | Str : ToStr<self> by auto/

fn main() [use] {
    use StdConsole()
    use HostCounter(10)
    let c: CounterPlatformSync = next(1)
    println("${c}")
}

//--- a_module_at_a_runtime_files_path_is_refused
// Module `wire` would be emitted as `wire.rs`, the runtime's codec file.
//~ refused[backend-derived-names:runtime-file]
import wire/

fn main() [use] {
    use StdConsole()
    println(hi())
}
// FILE: wire.sv
export fn hi() -> Str {
    return "hi"
}

//--- a_type_named_like_a_namespaced_effects_host_trait_is_refused
// A namespace's members are flattened (`Env.Counter` is `Env_Counter`), and so
// is the trait derived from one: `Env_CounterPlatform`.
namespace Env {
    effect Counter {
        fn next(step: Int) -> Int => step
    }
}

//~ refused[platform-tree:missing-host-file]
platform handler HostCounter(start: Int) for Env.Counter

//~ refused[rs-derived-names:platform-trait]
struct Env_CounterPlatform {
    n: Int
}

fn main() [use] {
    use StdConsole()
    use HostCounter(10)
    let c = Env_CounterPlatform { n: next(1) }
    println("${c.n}")
}
