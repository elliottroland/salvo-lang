// [proj-type-arg] A written list of writable projections is a list of
// positions, as `filter` answers one: a local's annotation, a struct
// field's and a lambda parameter's, run.

//--- an_annotated_local_holds_the_positions_filter_answers
struct Player canbe Mut { name: Str, hp: Int }

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "ann", hp: 3 }, Mut Player { name: "bo", hp: 90 }, Mut Player { name: "cy", hp: 9 })
    let h2: Mut List<proj(squad) Mut Player> = filter(squad, (p) -> p.hp < 50)
    for p in h2 {
        p.hp = p.hp + 1
    }
    println(size(h2))
    let hurt: List<proj(squad) Mut Player> = filter(squad, (p) -> p.hp < 50)
    for p in hurt {
        p.hp = p.hp * 10
    }
    println(size(hurt))
    for p in squad {
        println(p.hp)
    }
}
//= stdout
//= 2
//= 2
//= 40
//= 90
//= 100

//--- a_struct_field_and_a_lambda_parameter_hold_positions
// The Rust backend refuses these (`rs-pos-list:unsupported`, Rust emit data
// handles/position_lists.sv): a struct carries no root beside its positions,
// and a lambda parameter, or a fn type's, takes none. The struct is WP-S's (a
// struct root group); the lambda parameter is open.
// BACKENDS: kotlin
struct Player canbe Mut { name: Str, hp: Int }

struct Hold(e) {
    items: Mut List<proj(e) Mut Player>
}

fn apply(squad: List<Mut Player>, hurt: Mut List<proj(squad) Mut Player>, f: (h: Mut List<proj(squad) Mut Player>) -> Int) -> Int {
    return f(hurt)
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "ann", hp: 3 }, Mut Player { name: "bo", hp: 90 }, Mut Player { name: "cy", hp: 9 })
    let hold = Hold(squad) { items: filter(squad, (p) -> p.hp < 50) }
    for p in hold.items {
        p.hp = 1
    }
    println(size(hold.items))
    let hurt = filter(squad, (p) -> p.hp < 50)
    let heal = (h: Mut List<proj(squad) Mut Player>) -> size(h)
    println(heal(hurt))
    println(apply(squad, hurt, (h: Mut List<proj(squad) Mut Player>) -> size(h)))
    for p in squad {
        println(p.hp)
    }
}
//= stdout
//= 2
//= 2
//= 2
//= 1
//= 90
//= 1
