// [proj-type-var] A type variable binds any type: a projection, a view or a
// type with roots. Kotlin only: the Rust backend still refuses a call
// binding an unslotted type variable to a view (`sum_rootless(iter(xs))`,
// `rs-generic-proj:unsupported`, Rust emit data `types/generic_proj.sv`);
// positions render (run data `types/free_callbacks.sv`).

//--- a_generic_holds_projections_and_views
// BACKENDS: kotlin
struct Player canbe Mut { hp: Int }

fn count_owned<T>(xs: List<T>) -> Int => xs {
    return size(xs)
}

fn sum_rootless<It>(it: Mut It, ?Next<It, Int>) -> Int {
    let s = 0
    for x in it { s = s + x }
    return s
}

fn second<T>(xs: List<T>) -> proj(xs) T? => xs {
    return get(xs, 1)
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 9 }, Mut Player { hp: 2 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    println(count_owned(hurt))
    let xs = Mut List(1, 2, 3)
    println(sum_rootless(iter(xs)))
    let p = second(hurt) ?: unreachable!()
    println(p.hp)
    p.hp = 7
    for q in squad { println(q.hp) }
}
//= stdout
//= 2
//= 6
//= 2
//= 1
//= 9
//= 7
