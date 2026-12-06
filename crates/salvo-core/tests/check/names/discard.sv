// [var-discard] `_` written where a binding goes binds no name (user decision
// 2026-11-14): the value is still evaluated and held as a named local's is,
// but nothing can read it, so any number of `_` bindings may share a scope
// and none meets the shadowing rule [var-no-shadow] or the unused warning
// [var-unused]. Reading `_` stays the placeholder of a pick's or pipe's right
// side [expr-placeholder], and an outer `let _` never changes what it reads.

//--- every_binding_position
struct Totals {
    apples: Int,
    pears: Int,
    plums: Int
}

effect Greet {
    fn greet(_: Int, _: Str) -> None
}

handler Hello(_: Int, _: Str) for Greet {
    fn greet(_: Int, _: Str) -> None {}
}

iter fn ones(_: Str, _: Int) -> Emitted Int | Finished {
    state Ones {
        left: Int = 2
    }
    if left <= 0 {
        return finished()
    }
    left = left - 1
    return emitted(1)
}

comptime fn field_count(t: Totals) [] -> Int => t {
    let n = 0
    [for _ in Totals.fields] {
        n = n + 1
    }
    [for _ in Totals.fields] {
        n = n + 1
    }
    return n
}

fn two(_: Int, _: Str) [] -> Int {
    return 2
}

fn lets() [] -> Int {
    let _ = two(1, "a")
    let _ = two(2, "b")
    let (_, y) = (1, 2)
    let ((_, _), _, z) = ((1, 2), 3, 4)
    let { apples: _, pears: _, plums } = Totals { apples: 1, pears: 2, plums: 3 }
    for _ in List(1, 2) {}
    for _ in List(3) {}
    for (_, _) in List((1, "a")) {}
    let f: (Int, Int) -> Int = (_, _) -> 0
    let g: (Int) -> Int = (_) -> 1
    return y + z + plums + f(1, 2) + g(3) + field_count(Totals { apples: 1, pears: 2, plums: 3 })
}

fn tests(x: Int | Str) [] -> Int {
    let _ = 1
    if x is Int _ {
        let _ = 1
    }
    when x {
        is Int _ { return 2 }
        is Str _ { return 3 }
    }
}

fn whens(x: Int | Str) [] -> Int {
    let _ = 1
    when _ = x {
        is Int { return 1 }
        is Str { return 2 }
    }
}

fn uses() [use] -> Int {
    use Hello(1, "a")
    greet(1, "b")
    let it = ones("a", 1)
    let _ = it
    return 0
}

// [var-discard] [expr-placeholder] In a pick's or a pipe's right side `_` is
// the placeholder, whatever `_` bindings came before it.
fn placeholder_unaffected(m: Int?) [] -> Str {
    let _ = "outer"
    let _ = 5
    return (m ?> to_str(_)) ?: "none"
}

fn pipe_unaffected() [] -> Int {
    let _ = 100
    return 3 |> two(_, "x")
}

type IntOrStr = Int | Str

//--- reading_a_discard_is_refused
// [var-discard] [expr-placeholder] A `_` binding is not a name, so reading
// `_` anywhere but a pick's or pipe's right side is the placeholder error.
fn reads() [] -> Int {
    let _ = 1
    //~ error[expr-placeholder:outside-pick]
    return _
}

fn reads_param(_: Int) [] -> Int {
    //~ error[expr-placeholder:outside-pick]
    return _
}

fn reads_loop() [] -> Int {
    let n = 0
    for _ in List(1, 2) {
        //~ error[expr-placeholder:outside-pick]
        n = n + _
    }
    return n
}

//--- a_deduction_cannot_name_a_discard
// [var-discard] A `_` parameter is always kept, so a bodiless declaration
// needs no clause for it, and a clause cannot name it.
effect Sink {
    fn put(_: Str) -> None
}

//~ error[var-discard:deduction]
fn consume(_: Str) [] -> None => !_ {}

//--- a_linear_value_bound_to_a_discard_leaks
// [var-discard] [linear-obligation] A linear value bound to `_` can never be
// discharged, since nothing can name it: the leak error, never a silent
// discharge. Binding an existing linear local to `_` is an alias, as a named
// binding is, so the local still owes its discharge.
linear struct FileHandle {
    fd: Int
}

fn close(x: FileHandle) [] -> None => !x {}

fn open() [] -> FileHandle {
    return FileHandle { fd: 1 }
}

fn leaks() [] -> None {
    //~ error[ir-linear-check:leak-at-exit]
    let _ = open()
}

fn leaks_from_a_slot() [] -> Int {
    //~ error[ir-linear-check:leak-at-exit]
    let (_, n) = (open(), 1)
    return n
}

fn alias_then_close() [] -> None {
    let h = open()
    let _ = h
    close(h)
}

fn alias_and_leak() [] -> None {
    //~ error[ir-linear-check:leak-at-exit]
    let h = open()
    let _ = h
}

//--- a_waitfor_discard_leaks
// [var-discard] [linear-obligation] A `waitfor _` token can never be named
// to send it, so it is the leak error.
fn main() [use] -> None {
    //~ error[ir-linear-check:leak-at-exit]
    let _ = waitfor _: Reply<Int> {}
}
