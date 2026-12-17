// [fate-poison] A change to a projection's root poisons it, so the accepted
// form fetches the element again after the change: both backends write the
// element the list holds now. (Writing through the narrowed `h` after the
// change is refused: check/places/root_changes.sv.)

//--- fetching_again_after_a_change_writes_the_current_element
struct P canbe Mut { hp: Int }

fn main() [use] {
    use StdConsole()
    let xs = Mut List(Mut P { hp: 1 }, Mut P { hp: 2 })
    let h = get(xs, 0)
    if h is Some h_some {
        h_some.hp = 10
        let gone = remove_front(xs, 1)
        let again = get(xs, 0)
        if again is Some again_some { again_some.hp = 50 }
        for g in gone { println("gone ${g.hp}") }
    }
    for p in xs { println("${p.hp}") }
}
//= stdout
//= gone 10
//= 50

//--- a_loop_may_change_its_source_and_stop
// [fate-poison] The loop does not step again after the change.
struct P canbe Mut { hp: Int }

fn main() [use] {
    use StdConsole()
    let xs = Mut List(Mut P { hp: 1 }, Mut P { hp: 2 })
    for p in xs {
        p.hp = p.hp + 10
        if p.hp == 12 {
            add(xs, Mut P { hp: 3 })
            break
        }
    }
    for p in iter(xs) {
        if p.hp == 3 {
            let _first = remove_front(xs, 1)
            break
        }
    }
    for p in xs { println("${p.hp}") }
}
//= stdout
//= 12
//= 3
