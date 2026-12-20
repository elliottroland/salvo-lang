// [union-decl-self-qualified] A tag written with its union's name (`Stops.Failed Int`) is the tag
// whatever types of that name are in scope: the struct `Failed` and the tag `Failed` are told apart
// by how they are written, and both run.

//--- a_self_qualified_tag_beside_a_struct_of_its_name
struct Failed {
    n: Int
}

type Stops = Timeout | Stops.Failed Int

fn code(s: Stops) -> Int {
    return when s {
        is Timeout { 1 }
        is Stops.Failed n { n }
    }
}

fn main() [use] {
    use StdConsole()
    let a: Stops = Timeout
    let b: Stops = Stops.Failed 7
    let f = Failed { n: 3 }
    println("${code(a)} ${code(b)} ${f.n}")
}
//= stdout
//= 1 7 3

//--- a_payload_less_self_qualified_tag_beside_a_struct_of_its_name
// [tag-unit-name] The tag's empty struct is named by its union, so the struct `Cancelled` keeps
// its own name: both are built, matched and written on the wire (the wire names the tag).
import std/codec/

struct Cancelled {
    n: Int
}

type Stops = Timeout | Stops.Cancelled
type Jobs = Jobs.Cancelled | Done

fn code(s: Stops) -> Int {
    return when s {
        is Timeout { 1 }
        is Stops.Cancelled { 2 }
    }
}

fn job(j: Jobs) -> Str {
    return when j {
        is Jobs.Cancelled { "cancelled" }
        is Done { "done" }
    }
}

fn main() [use] {
    use StdConsole()
    let a: Stops = Stops.Cancelled
    let t = Stops.Cancelled
    let bare: Stops = Cancelled
    let c = Cancelled { n: 3 }
    println("${code(a)} ${code(t)} ${code(bare)} ${code(Timeout)} ${c.n}")
    if a is Stops.Cancelled {
        println("is cancelled")
    }
    let bytes = encode(a)
    println(to_hex(copy(bytes)))
    let back = decode<Stops>(bytes)
    if back is Stops back_stops {
        println(code(back_stops))
    }
    let held = decode<Cancelled>(encode(c))
    if held is Cancelled held_cancelled {
        println(held_cancelled.n)
    }
    let j: Jobs = Jobs.Cancelled
    println("${job(j)} ${job(Done)}")
}
//= stdout
//= 2 2 2 1 3
//= is cancelled
//= 0000000943616e63656c6c6564
//= 2
//= 3
//= cancelled done

//--- a_payload_less_tag_beside_a_struct_of_its_name_in_another_module
import errors/Shiny

type Stops = Timeout | Stops.Shiny

fn code(s: Stops) -> Int {
    return when s {
        is Timeout { 1 }
        is Stops.Shiny { 2 }
    }
}

fn main() [use] {
    use StdConsole()
    let a: Stops = Stops.Shiny
    let s = Shiny { n: 5 }
    println("${code(a)} ${s.n}")
}
// FILE: errors.sv
export struct Shiny {
    n: Int
}
//= stdout
//= 2 5
