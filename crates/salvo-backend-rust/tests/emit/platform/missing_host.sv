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
// [rs-host-abi] [platform-proj] A platform fn gets the ABI a Salvo fn of its
// signature gets: a slotted list of places reaches the host as positions,
// with the group's root last and the callback over the element, as a
// rooted Salvo fn's; nothing but the missing host file is refused (emit data
// has no platform root; run data `platform/boundary.sv` runs it).
struct Fighter canbe Mut { hp: Int }

//~ refused[platform-tree:missing-host-file]
platform fn tally_by<T>(xs: List<proj(?root) T>, weight: (x: T) -> Int) [] -> Int => xs, weight

fn main() [use] {
    use StdConsole()
    let squad: List<Mut Fighter> = List(Mut Fighter { hp: 3 }, Mut Fighter { hp: 9 })
    let hurt = filter(squad, (f) -> f.hp < 5)
    //~ emits: crate::tally_by_platform_::<usize, Vec<crate::Fighter>, crate::Fighter>(
    println(tally_by(hurt, (f) -> f.hp))
}

//--- a_slotted_host_locator_over_positions_is_refused
// [rs-host-abi] [rs-pos-list] A host locator over a slotted list is
// refused over positions as a Salvo locator of its signature is (a locator
// takes no group root); unslotted (`List<T>`), it is a `Placed` locator and
// answers the stored position (run data `platform/boundary.sv`).
struct Fighter canbe Mut { hp: Int }

//~ refused[platform-tree:missing-host-file]
platform fn last_of<T>(xs: List<proj(?root) T>) [] -> (proj(xs) proj(?root) T)? => xs

fn main() [use] {
    use StdConsole()
    let squad: List<Mut Fighter> = List(Mut Fighter { hp: 3 }, Mut Fighter { hp: 9 })
    let hurt = filter(squad, (f) -> f.hp < 5)
    //~ refused[rs-pos-list:unsupported]
    println(last_of(hurt)?.hp ?: 0)
}

//--- a_writing_callback_beside_another_is_refused
// [rs-host-abi] [rs-pos-list] As for a Salvo fn of this signature: a
// group with a writing callback beside another takes no root (it would be
// lent `&mut` beside a shared borrow), so a list of positions is refused.
struct Fighter canbe Mut { hp: Int }

//~ refused[platform-tree:missing-host-file]
platform fn heal_by<T>(xs: List<proj(?root) Mut T>, f: (x: Mut T) -> None, w: (x: T) -> Int) [] -> None => xs, f, w

fn main() [use] {
    use StdConsole()
    let squad: List<Mut Fighter> = List(Mut Fighter { hp: 3 }, Mut Fighter { hp: 9 })
    let hurt = filter(squad, (f) -> f.hp < 5)
    //~ refused[rs-pos-list:unsupported]
    heal_by(hurt, (f) -> { f.hp = 1 }, (f) -> f.hp)
}

//--- a_host_over_projections_of_a_concrete_type_is_refused
// [rs-host-abi] A host signature holding projections of a concrete type
// inside a parameter's type is refused at the declaration: over an owned
// list they would be borrows, over places positions, two ABIs for one host
// fn (Kotlin runs it, run data `platform/boundary.sv`).
struct Unit canbe Mut { hp: Int }

//~ refused[platform-tree:missing-host-file]
//~ refused[rs-host-abi:concrete-element]
platform fn total_hp(xs: List<proj(?r) Unit>) [] -> Int => xs

fn main() [use] {
    use StdConsole()
    println(total_hp(List(Unit { hp: 1 })))
}
