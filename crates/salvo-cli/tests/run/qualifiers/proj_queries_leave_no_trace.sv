// [proj-query] [proj-assert] `proj?(place)` and `proj!(place: roots)` are
// the flow pass's: stripped before emission, so a program holding them
// prints what it would without them, identically on both backends.

//--- proj_queries_and_root_assertions_print_nothing
struct P canbe Mut { hp: Int }

fn main() [use] -> None {
    use StdConsole()
    let xs = Mut List(Mut P { hp: 1 }, Mut P { hp: 2 })
    println("start")
    let h = get(xs, 0) ?: return
    proj?(h)
    proj!(h: xs)
    if h.hp > 0 {
        proj?(h.hp)
        println("hp ${h.hp}")
    }
    add(xs, Mut P { hp: 3 })
    proj?(h)
    proj!(h: None)
    // As a value it is `None`.
    let q = proj?(xs)
    if q is None {
        println("none")
    }
    println("end ${size(xs)}")
}
//= stdout
//= start
//= hp 1
//= none
//= end 3
