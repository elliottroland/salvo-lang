// Platform handlers [platform-handler].

//--- a_missing_host_file_for_a_platform_handler_names_the_command
// [platform-handler] The phase-4 shape in miniature (FILE_SYSTEM.md §5.8):
// a host handler of an ordinary effect at the bottom, an ordinary Salvo
// handler depending on it above, and application code that names neither.
// The dependency switches the program into the fused emission, which is the
// path phase 4 will take. Verbatim the Kotlin backend's demo.
//
// [platform-handler] [platform-tree] [backend-never-wrong] A `use` of a
// platform handler with no host file is an error naming the command, not
// generated code referencing a struct nobody wrote.
effect RawClock {
    fn raw_now() [] -> Int
}

// The host implements this one, in Kotlin or Rust: bodyless here, and
// constructed at its `use` like any handler.
//~ refused[platform-tree:missing-host-file]
platform handler HostRawClock(offset: Int) for RawClock

effect Clock {
    fn stamp(label: Str) -> Str => label
}

handler DefaultClock [RawClock] for Clock {
    fn stamp(label: Str) -> Str => label {
        return "${label}@${raw_now()}"
    }
}

fn main() [use] {
    use StdConsole()
    use HostRawClock(35)
    use DefaultClock()
    println(stamp("boot"))
}

//--- a_list_of_places_passed_to_a_user_platform_fn_is_refused
// [rs-pos-list] A user's platform function may hold places (no capability
// over its `T`), but its Rust host code is written against the element type:
// it would receive positions into a root it is not given. (Emit data has no
// platform root, so the host file is missing too.)
struct Fighter canbe Mut { hp: Int }

//~ refused[platform-tree:missing-host-file]
platform fn count<T>(xs: List<proj(?root) T>) [] -> Int => xs

fn main() [use] {
    use StdConsole()
    let squad: List<Mut Fighter> = List(Mut Fighter { hp: 3 }, Mut Fighter { hp: 9 })
    let hurt = filter(squad, (f) -> f.hp < 5)
    //~ refused[rs-pos-list:host]
    println(count(hurt))
}
