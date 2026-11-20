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

//--- a_list_of_places_reaches_a_generic_host_as_its_positions
// [rs-host-wrap] [platform-proj] The host never resolves a projection: a
// list of places given to a generic platform fn's `List<T>` is the host's
// `T` (positions), and the compiler wraps each callback over `T` so the
// Salvo lambda sees the element resolved at the root: nothing but the
// missing host file is refused (emit data has no platform root; run data
// `platform/boundary.sv` runs it).
struct Fighter canbe Mut { hp: Int }

//~ refused[platform-tree:missing-host-file]
platform fn tally_by<T>(xs: List<proj(?root) T>, weight: (x: T) -> Int) [] -> Int => xs, weight

fn main() [use] {
    use StdConsole()
    let squad: List<Mut Fighter> = List(Mut Fighter { hp: 3 }, Mut Fighter { hp: 9 })
    let hurt = filter(squad, (f) -> f.hp < 5)
    println(tally_by(hurt, (f) -> f.hp))
}

//--- a_host_answering_one_of_its_places_is_refused
// [rs-host-wrap] What the call cannot wrap stays refused: a host answering
// one of the positions it holds, outside a list of them, would hand back a
// position with no root.
struct Fighter canbe Mut { hp: Int }

//~ refused[platform-tree:missing-host-file]
platform fn last_of<T>(xs: List<proj(?root) T>) [] -> (proj(xs) proj(?root) T)? => xs

fn main() [use] {
    use StdConsole()
    let squad: List<Mut Fighter> = List(Mut Fighter { hp: 3 }, Mut Fighter { hp: 9 })
    let hurt = filter(squad, (f) -> f.hp < 5)
    //~ refused[rs-pos-list:host]
    println(last_of(hurt)?.hp ?: 0)
}

//--- a_writing_callback_beside_another_is_refused
// [rs-host-wrap] Two wrapped callbacks capture the root, so a writing one
// beside another would need it `&mut` twice: refused, as is one callback
// writing two elements at once.
struct Fighter canbe Mut { hp: Int }

//~ refused[platform-tree:missing-host-file]
platform fn heal_by<T>(xs: List<proj(?root) Mut T>, f: (x: Mut T) -> None, w: (x: T) -> Int) [] -> None => xs, f, w

fn main() [use] {
    use StdConsole()
    let squad: List<Mut Fighter> = List(Mut Fighter { hp: 3 }, Mut Fighter { hp: 9 })
    let hurt = filter(squad, (f) -> f.hp < 5)
    //~ refused[rs-pos-list:host]
    heal_by(hurt, (f) -> { f.hp = 1 }, (f) -> f.hp)
}
