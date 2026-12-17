// Programs the Rust backend refuses (each with its id, Rust emit data) that
// the Kotlin backend runs.

//--- a_kept_lambda_assigning_a_capture
// BACKENDS: kotlin
// Rust: rs-fn-field:writes-capture (emit data functions/kept_fn_values.sv).
fn keeper(f: (x: Int) -> Int) -> (x: Int) -> Int => !f {
    return f
}

fn main() [use] -> None {
    use StdConsole()
    let c = 0
    let k = keeper((x) -> {
        c = c + x
        return c
    })
    println(k(1))
    println(k(2))
}
//= stdout
//= 1
//= 3

//--- a_handler_used_at_the_enclosing_fn_s_type_variable
// BACKENDS: kotlin
// Rust: rs-handle:generic-use (emit data effects/generic_handlers.sv).
effect Store<T> {
    fn put(value: T) -> None => !value
    fn first() -> Str
}

handler Keep<T>(?to_str: (x: T) -> Str) for Store<T> {
    state { held: Mut List<T> = Mut List<T>() }
    fn put(value: T) -> None => !value { add(held, value) }
    fn first() -> Str {
        let v = get(held, 0) ?: return "none"
        return to_str(v)
    }
}

fn inside<T>(x: T, ?to_str: (x: T) -> Str) [use, Console] -> None => !x {
    use Keep<T>()
    put(x)
    println(first())
}

fn main() [use] -> None {
    use StdConsole()
    let xs = Mut List("a", "b")
    inside(get(xs, 0) ?: unreachable!())
    inside("c")
}
//= stdout
//= a
//= c

//--- elements_of_read_only_lists_of_positions_written
// BACKENDS: kotlin
// Rust: rs-canbe-proj:elem-written (emit data handles/position_lists.sv).
struct Player canbe Mut { name: Str, hp: Int }

fn zip_heal<T, U>(xs: List<T in ?a>, ys: List<U in ?b>, f: (x: Mut T, y: Mut U) -> None) -> None {
    for i in range(0, size(xs)) {
        let x = get(xs, i)
        let y = get(ys, i)
        if x is None { return }
        if y is None { return }
        let Some x_some = x
        let Some y_some = y
        f(x_some, y_some)
    }
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "ada", hp: 1 }, Mut Player { name: "bo", hp: 9 })
    let team = Mut List(Mut Player { name: "di", hp: 3 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    let tired = filter(team, (p) -> p.hp < 5)
    zip_heal(hurt, tired, (a, b) -> {
        a.hp = a.hp + 10
        b.hp = b.hp + 20
    })
    for p in squad { println("${p.name} ${p.hp}") }
    for p in team { println("${p.name} ${p.hp}") }
}
//= stdout
//= ada 11
//= bo 9
//= di 23

//--- an_owned_list_at_a_concrete_list_of_projections
// BACKENDS: kotlin
// Rust: rs-slot-root:concrete-element (emit data types/owned_in_projections.sv).
struct Fighter { name: Str, hp: Int }

fn total_ro(xs: List<Fighter in ?r>) -> Int {
    let n = 0
    for x in xs { n = n + x.hp }
    return n
}

fn main() [use] {
    use StdConsole()
    let ro = List(Fighter { name: "a", hp: 3 }, Fighter { name: "b", hp: 4 })
    println(total_ro(ro))
    let few = filter(ro, (f) -> f.hp > 3)
    println(total_ro(few))
}
//= stdout
//= 7
//= 4

//--- a_lambda_handed_round_a_call_cycle_of_kept_callbacks
// BACKENDS: kotlin
// Rust: rs-fn-field:recursive-callback (emit data functions/kept_fn_values.sv).
fn a(f: (x: Int) -> Int, n: Int) -> (x: Int) -> Int => !f {
    if n > 5 {
        let _m = b((x) -> x * 2, 0)
    }
    return f
}

fn b(g: (x: Int) -> Int, n: Int) -> Int => !g {
    let k = a(g, n)
    return k(1)
}

fn main() [use] -> None {
    use StdConsole()
    println(b((x) -> x + 1, 7))
}
//= stdout
//= 2
