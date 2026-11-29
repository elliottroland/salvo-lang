// [generic-canbe-mut] keys of read-only views
//
// A keyed container's key is never writable, but a read-only view is a key:
// a set of the views a `filter` over a list of immutable players answers
// keeps one per name, and walks them in insertion order.

//--- a_set_of_read_only_views
struct Player canbe Mut { name: Str, hp: Int }

fn hash(p: Player) [] -> Long {
    return hash(p.name)
}

fn eq(a: Player, b: Player) [] -> Bool {
    return a.name == b.name
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Player { name: "a", hp: 1 }, Player { name: "b", hp: 9 }, Player { name: "a", hp: 3 }, Player { name: "c", hp: 2 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    let s = to_set(hurt)
    println(size(s))
    for p in s {
        println("${p.name} ${p.hp}")
    }
}
//= stdout
//= 2
//= a 3
//= c 2
