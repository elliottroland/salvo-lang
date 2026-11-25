// Programs the Rust backend once handed rustc unrendered (the roots-in-types
// build's recorded failures, closed by WP-X), run on both backends.

//--- a_list_of_places_beside_its_root_parameter
// [rs-pos-list] `hurt`'s positions resolve in `squad`, the fn's own
// parameter: no hidden root beside it.
struct Player canbe Mut { name: Str, hp: Int }

fn count(squad: List<Mut Player>, hurt: Mut List<proj(squad) Mut Player>) -> Int {
    for p in hurt { p.hp = p.hp + 100 }
    let n = 0
    for q in squad { n = n + q.hp }
    return size(hurt) * 1000 + n
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "ann", hp: 3 }, Mut Player { name: "bo", hp: 90 })
    let hurt = filter(squad, (p) -> p.hp < 50)
    println(count(squad, hurt))
    for p in squad { println("${p.name} ${p.hp}") }
}
//= stdout
//= 1193
//= ann 103
//= bo 90

//--- a_writable_slice_handed_to_a_generic_for_reading
// [col-slice] The slice is lent shared, so the lambda reading `squad`
// beside it shares the borrow.
struct Player canbe Mut { hp: Int }

fn walk<It>(it: It, f: () -> None) -> None {
    f()
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 9 })
    let h = get(squad, 1) ?: unreachable!()
    let n = 0
    walk(slice(squad), () -> { n = h.hp })
    println(n)
}
//= stdout
//= 9

//--- a_view_over_a_writable_parameter_is_read_through_its_field
// [rs-view] The field looks into the whole parameter, a reference.
struct P canbe Mut { hp: Int }
struct V(r) { p: proj(r) Mut P }

fn view(p: Mut P) -> V(p) {
    return V { p: p }
}

fn status(p: P) -> Str {
    return "hp ${p.hp}"
}

fn viewed(x: Mut P) [Console] -> None => x: Mut {
    let v = view(x)
    v.p.hp = 0
    println(status(v.p))
}

fn main() [use] {
    use StdConsole()
    let x = Mut P { hp: 5 }
    viewed(x)
    println(x.hp)
}
//= stdout
//= hp 0
//= 0

//--- an_empty_list_of_borrows_of_a_type_variable
// `out` is said to hold borrows, so reading its elements beside the
// variable's own values infers no list of values.
fn ssort_by<T>(list: List<proj(?root) T>, cmp: (a: T, b: T) -> Int) -> Mut List<proj(list) proj(?root) T> {
    let out = Mut List<proj(list) proj(root) T>()
    for x in list {
        let at = 0
        for y in out {
            if cmp(y, x) <= 0 { at = at + 1 }
        }
        insert_at(out, at, x)
    }
    return out
}

fn main() [use] {
    use StdConsole()
    let xs = List(3, 1, 2)
    let s = ssort_by(xs, (a, b) -> a - b)
    for x in s { println(x) }
}
//= stdout
//= 1
//= 2
//= 3

//--- a_bound_adaptor_left_unused_beside_a_write_to_its_source
// [rs-root-bundle] The adaptor nothing names again is dropped where it is
// bound, so its borrow of `squad` ends there.
struct Player canbe Mut { name: Str, hp: Int }

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "ada", hp: 1 }, Mut Player { name: "bo", hp: 7 })
    let f2 = filtering(iter(squad), (q) -> q.hp < 5)
    for p in filtering(iter(squad), (q) -> q.hp < 5) { p.hp = p.hp + 10 }
    for p in squad { println("${p.name} ${p.hp}") }
}
//= stdout
//= ada 11
//= bo 7

//--- a_nested_pick_over_a_literal_s_view
// [rs-loop-temp] The literal `substr` keeps a borrow of is the
// `'static` one, no temporary.
fn main() [use] -> None {
    use StdConsole()
    let xs = "hello"
    let j = substr(xs, 0, 2) ?: substr("zz", 0, 1) ?: ""
    let ls = Mut List(j)
    let k = substr(xs, 1, 2) ?: substr("zz", 0, 1) ?: ""
    add(ls, k)
    for s in ls {
        println(s)
    }
}
//= stdout
//= he
//= e

//--- an_optional_slot_beside_a_slot_of_one_root
// `eq(a, b)` at `b: proj(?r) T?`.
fn longer<T>(a: proj(?r) T, b: proj(?r) T?, ?eq: (T, T) -> Bool) -> Bool {
    return eq(a, b)
}

fn main() [use] -> None {
    use StdConsole()
    let xs = List("a", "b")
    let u = get(xs, 1) ?: unreachable!()
    println(longer(u, get(xs, 0)))
    println(longer(u, get(xs, 1)))
}
//= stdout
//= false
//= true
