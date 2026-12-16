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
