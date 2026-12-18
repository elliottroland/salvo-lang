// [kt-option-box] std's host-backed collections answer a generic `T?`: at an element that is
// itself optional, the element `None` (`inner`) stays apart from the absent one (`absent`), and a
// `Result<Int?, Str>` element reads back whole.

//--- host_collections_keep_an_inner_none
fn show(x: Int??) [] -> Str => x {
    if x is Some None {
        return "inner"
    }
    if x is None {
        return "absent"
    }
    if x is Int x_int {
        return "${x_int}"
    }
    return "?"
}

fn res(r: Result<Int?, Str>?) [] -> Str => r {
    if r is None {
        return "absent"
    }
    return when r {
        is Ok r_ok {
            let v: Int? = r_ok
            "ok ${v ?: -1}"
        }
        is Err r_err { "err ${r_err}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let xs: Mut List<Int?> = Mut List<Int?>(None, 1)
    println("list ${show(copy(xs.get(0)))} ${show(copy(xs.get(1)))} ${show(copy(xs.get(2)))}")
    println("list ${show(remove_last(xs))} ${show(remove_first(xs))} ${show(remove_first(xs))}")
    let d: Mut Deque<Int?> = mut_deque_of()
    add_last(d, None)
    add_last(d, 2)
    println("deque ${show(copy(d.get(0)))} ${show(remove_first(d))} ${show(remove_last(d))} ${show(remove_last(d))}")
    let m: Mut Map<Str, Int?> = Mut Map()
    put(m, "a", None)
    put(m, "b", 3)
    println("map ${show(copy(m.get("a")))} ${show(copy(m.get("b")))} ${show(copy(m.get("c")))}")
    println("map ${show(replace(m, "a", 4))} ${show(remove(m, "b"))} ${show(remove(m, "b"))}")
    let s: Mut SortedMap<Int, Int?> = Mut SortedMap()
    put(s, 1, None)
    println("sorted ${show(copy(s.get(1)))} ${show(copy(s.get(2)))}")
    let none: Int? = None
    let five: Int? = 5
    let arr: Array<Int?> = array_of(none, five)
    println("array ${show(copy(arr.get(0)))} ${show(copy(arr.get(1)))} ${show(copy(arr.first()))}")
    let r0: Result<Int?, Str> = Ok None
    let r1: Result<Int?, Str> = Ok 7
    let r2: Result<Int?, Str> = Err "no"
    let rs = List<Result<Int?, Str>>(r0, r1, r2)
    println("results ${res(copy(rs.get(0)))} ${res(copy(rs.get(1)))} ${res(copy(rs.get(2)))} ${res(copy(rs.get(3)))}")
}
//= stdout
//= list inner 1 absent
//= list 1 inner absent
//= deque inner inner 2 absent
//= map inner 3 absent
//= map inner 3 absent
//= sorted inner absent
//= array inner 5 inner
//= results ok -1 ok 7 err no absent

//--- a_result_with_an_optional_payload_through_host_collections
// The element is a `Result` holding an `Int?`, one level of `None`: both backends.
fn res(r: Result<Int?, Str>?) [] -> Str => r {
    if r is None {
        return "absent"
    }
    return when r {
        is Ok r_ok {
            let v: Int? = r_ok
            "ok ${v ?: -1}"
        }
        is Err r_err { "err ${r_err}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let r0: Result<Int?, Str> = Ok None
    let r1: Result<Int?, Str> = Ok 7
    let r2: Result<Int?, Str> = Err "no"
    let rs: Mut List<Result<Int?, Str>> = Mut List<Result<Int?, Str>>(r0, r1, r2)
    println("list ${res(copy(rs.get(0)))} ${res(copy(rs.get(1)))} ${res(copy(rs.get(2)))} ${res(copy(rs.get(3)))}")
    println("list ${res(remove_last(rs))} ${res(remove_first(rs))}")
    let m: Mut Map<Str, Result<Int?, Str>> = Mut Map()
    let r3: Result<Int?, Str> = Ok None
    put(m, "a", r3)
    println("map ${res(copy(m.get("a")))} ${res(copy(m.get("b")))} ${res(remove(m, "a"))}")
    let d: Mut Deque<Result<Int?, Str>> = mut_deque_of()
    let r4: Result<Int?, Str> = Ok 2
    add_last(d, r4)
    println("deque ${res(remove_first(d))} ${res(remove_first(d))}")
}
//= stdout
//= list ok -1 ok 7 err no absent
//= list err no ok -1
//= map ok -1 absent ok -1
//= deque ok 2 absent
