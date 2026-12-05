// [proj-local] [let-in-roots] A binding of a field is a view by one path,
// whether the field is a parameter's or an owned local's: each program runs
// a parameter's case and an owned local's twin, which print the same.

//--- a_writable_field_view_writes_the_field
struct Player canbe Mut { hp: Int }
struct Grid canbe Mut { name: Str, cells: Mut List<Int>, p: Mut Player }

fn grid() -> Mut Grid {
    return Mut Grid { name: "g", cells: Mut List<Int>(1), p: Mut Player { hp: 0 } }
}

fn param(t: Mut Grid) -> Int {
    let k: in t = t.cells
    add(k, 2)
    t.name = "x"
    add(k, 3)
    let j: Mut List<Int> in t = t.cells
    add(j, 4)
    let q: in t = t.p
    q.hp = 5
    return size(t.cells) * 10 + t.p.hp
}

fn local() -> Int {
    let t = grid()
    let k: in t = t.cells
    add(k, 2)
    t.name = "x"
    add(k, 3)
    let j: Mut List<Int> in t = t.cells
    add(j, 4)
    let q: in t = t.p
    q.hp = 5
    return size(t.cells) * 10 + t.p.hp
}

fn main() [use] -> None {
    use StdConsole()
    println(param(grid()))
    println(local())
}
//= stdout
//= 45
//= 45

//--- a_list_of_views_is_stored_where_its_type_names_the_root
// [proj-local-holder] A list of views moves into a store whose element type
// names the views' root: a local list, a parameter's, a struct literal's
// field.
struct Shelf(d) { names: List<Str in d>, n: Int }

fn keep(s: Str) -> Bool { return size(s) > 1 }

fn local(mine: List<Str>) -> Int {
    let h = Mut List<List<Str in mine>>()
    let out = filter(mine, keep)
    add(h, out)
    return size(h) * 10 + (size(get(h, 0) ?: List<Str in mine>()) over *)
}

fn into(mine: List<Str>, h: Mut List<List<Str in mine>>) -> None {
    let out = filter(mine, keep)
    add(h, out)
}

fn shelf(mine: List<Str>) -> Int {
    let out = filter(mine, keep)
    let s = Shelf(mine) { names: out, n: 1 }
    return size(s.names)
}

fn main() [use] -> None {
    use StdConsole()
    let xs = List("a", "bb", "ccc")
    println(local(xs))
    let h = Mut List<List<Str in xs>>()
    into(xs, h)
    into(xs, h)
    println(size(h))
    println(shelf(xs))
}
//= stdout
//= 12
//= 2
//= 2

// [proj-local-holder] A map whose values name the views' root takes the
// list. Kotlin only: Rust does not render a map of views yet.
//--- a_list_of_views_is_put_into_a_map_typed_with_the_root
// BACKENDS: kotlin
fn keep(s: Str) -> Bool { return size(s) > 1 }

fn into_map(mine: List<Str>) -> Int {
    let m = Mut Map<Int, List<Str in mine>>()
    let out = filter(mine, keep)
    put(m, 1, out)
    return size(m)
}

fn main() [use] -> None {
    use StdConsole()
    println(into_map(List("a", "bb")))
}
//= stdout
//= 1
