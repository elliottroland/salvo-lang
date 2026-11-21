// [proj-root-slot] Root slots in the checker's types, run: a slot binds the
// roots its arguments are in, a type variable the element, and a slot
// against a mixed union binds arm by arm, so what a call collects or takes
// out keeps each value's kind.

//--- a_map_collects_projections
// The Rust backend refused this before slots reached the types (a list of
// positions built in `map`'s body) and now fails rustc on the lambda's
// lifetimes: ROADMAP §0ce records the regression, owned by WP-J.
// BACKENDS: kotlin
struct Player canbe Mut { name: Str, hp: Int }

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "ann", hp: 3 }, Mut Player { name: "bo", hp: 9 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    let views = map(hurt, (p) -> p)
    for v in views {
        println(v.name)
    }
    println(size(views))
}
//= stdout
//= ann
//= 1

//--- a_list_of_mixed_values_is_taken_from_arm_by_arm
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn main() [use] {
    use StdConsole()
    let xs = List("a", "b")
    let ms: Mut List<proj(xs) Str | Str> = Mut List()
    add(ms, get(xs, 0) ?: unreachable!())
    add(ms, label(3))
    let first = remove_first(ms)
    when first {
        is None { println("none") }
        is proj Str { println("view ${first}") }
        is Str { println("own ${first}") }
    }
    println(size(ms))
}
//= stdout
//= view a
//= 1

//--- a_map_collects_mixed_values_arm_by_arm
// The Rust backend cannot yet name the element type of a mixed union bound
// to a bare `T` (rustc E0282, ROADMAP's WP-J0 defect).
// BACKENDS: kotlin
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn main() [use] {
    use StdConsole()
    let xs = List("a", "b")
    let ms: Mut List<proj(xs) Str | Str> = Mut List()
    add(ms, get(xs, 0) ?: unreachable!())
    add(ms, label(3))
    let both = map(ms, (v) -> v)
    for v in both {
        if v is Str { println("own ${v}") } else { println("view ${v}") }
    }
}
//= stdout
//= view a
//= own #3
