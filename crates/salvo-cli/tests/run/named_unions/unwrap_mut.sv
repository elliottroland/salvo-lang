// [union-variance] [union-lift-one-arm] A subset widens through a read-only container, a value
// lifts into a one-arm subset by itself (a tag as a type alias), and a one-arm subset is its
// payload by value and through a `Mut` payload; all of it on both backends, with no rebuilt
// value, so the right arm is read at the other end.

//--- a_container_of_a_subset_is_read_as_a_container_of_its_ceiling
type Number = Int | Long | Double

fn total(xs: List<Number>) -> Double {
    let sum = 0.0
    for n in xs {
        sum += when n {
            is Int { n.to_double() }
            is Long { n.to_double() }
            is Double { n }
        }
    }
    return sum
}

fn kind(n: Number) -> Str {
    return when n {
        is Int { "i" }
        is Long { "l" }
        is Double { "d" }
    }
}

fn kinds(xs: Array<Number>) -> Str {
    let out = ""
    for n in xs {
        out = "${out}${kind(n)}"
    }
    return out
}

fn pairs(t: (Number, Str)) -> Str {
    let n = t.0
    return "${t.1}:${kind(n)}"
}

fn main() [use] -> None {
    use StdConsole()
    let xs: Mut List<Int | Long> = Mut List()
    add(xs, 1)
    add(xs, 2L)
    println(total(xs))
    let ys: Array<Int | Long> = array_of<Int | Long>(4, 5L)
    println(kinds(ys))
    let t: (Int | Long, Str) = (7L, "seven")
    println(pairs(t))
}
//= stdout
//= 3.0
//= il
//= seven:l

//--- a_value_lifts_into_a_one_arm_subset_and_unwraps_back
type Text = Plain Str | Full NonEmpty Str
struct Doc { body: Text.Plain }

fn shout(s: Str) -> Str {
    return "${s}!"
}

fn make() -> Text.Plain {
    return "returned"
}

fn show(t: Text.Plain) -> Str {
    let Plain t_plain = t
    return shout(t_plain)
}

fn main() [use] -> None {
    use StdConsole()
    let s: Text.Plain = "something"
    let Plain s_plain = s
    println(shout(s_plain))
    println(size(s_plain))
    let d = Doc { body: "field" }
    let Plain d_plain = d.body
    println(shout(d_plain))
    println(show("argument"))
    let Plain made = make()
    println(shout(made))
    s = "again"
    println(s)
}
//= stdout
//= something!
//= 9
//= field!
//= argument!
//= returned!
//= again

//--- a_mut_payload_below_the_top_of_a_tag_is_read_through
// A union parameter whose arm holds `Mut` elements is borrowed mutably on
// Rust, so its narrowed arm walks them in place.
struct P canbe Mut { n: Int }
type Verdict<T> = Good T | Bad Str

fn total(v: Good List<Mut P> | Bad Str) -> Int {
    if v is Good v_good {
        let sum = 0
        for p in v_good {
            sum += p.n
        }
        return sum
    }
    return -1
}

fn main() [use] -> None {
    use StdConsole()
    let v: Good List<Mut P> | Bad Str = Good(Mut List(Mut P { n: 1 }, Mut P { n: 5 }))
    println(total(v))
}
//= stdout
//= 6

//--- a_union_arm_copied_from_a_place_of_mut_elements_is_refused_on_rust
// BACKENDS: kotlin
// Kotlin shares `ps`'s elements with `v`'s arm, so the write is seen
// through `ps`. On Rust the arm would be a copy, so the binding is refused
// (`rs-mut-field:copied-union`, Rust emit data `unions/mut_payloads.sv`).
struct P canbe Mut { n: Int }
type Verdict<T> = Good T | Bad Str

fn bump(v: Good List<Mut P> | Bad Str) -> None {
    if v is Good v_good {
        for p in v_good { p.n += 10 }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let ps: Mut List<Mut P> = Mut List(Mut P { n: 1 })
    let v: Good List<Mut P> | Bad Str = Good ps
    bump(v)
    for p in ps { println(p.n) }
}
//= stdout
//= 11

//--- a_write_through_a_mut_payload_below_a_tag_reaches_the_caller
// The narrowed arm's `Mut` elements are the caller's: a write through
// them is read back in the caller.
struct P canbe Mut { n: Int }
type Verdict<T> = Good T | Bad Str

fn bump(v: Good List<Mut P> | Bad Str) -> None {
    if v is Good v_good {
        for p in v_good {
            p.n += 10
        }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let v: Good List<Mut P> | Bad Str = Good(Mut List(Mut P { n: 1 }, Mut P { n: 5 }))
    bump(v)
    bump(v)
    if v is Good v_good2 {
        for p in v_good2 { println(p.n) }
    }
}
//= stdout
//= 21
//= 25

//--- a_written_through_enum_parameter_with_mut_elements_is_lent_mutably
// A declared union's parameter whose arm holds `Mut` elements and is
// written through (here, and by a callee it is handed to) is lent mutably, so
// every write reaches the caller; a reading walk of the same shape is lent
// mutably too, as a list of `Mut` elements is.
struct P canbe Mut { n: Int }
type Verdict<T> = Good T | Bad Str

fn bump(v: Verdict<List<Mut P>>) -> None {
    if v is Good v_good {
        for p in v_good { p.n += 10 }
    }
}

fn bump_twice(v: Verdict<List<Mut P>>) -> None {
    bump(v)
    bump(v)
}

fn total(v: Verdict<List<Mut P>>) -> Int {
    if v is Good v_good2 {
        let s = 0
        for p in v_good2 { s += p.n }
        return s
    }
    return -1
}

fn main() [use] -> None {
    use StdConsole()
    let v: Verdict<List<Mut P>> = Good(Mut List(Mut P { n: 1 }, Mut P { n: 5 }))
    bump(v)
    bump_twice(v)
    println(total(v))
    if v is Good v_good3 {
        for p in v_good3 { println(p.n) }
    }
    let bad: Verdict<List<Mut P>> = Bad "no"
    bump(bad)
    println(total(bad))
}
//= stdout
//= 66
//= 31
//= 35
//= -1

//--- writes_through_an_alias_an_arm_a_nested_arm_and_an_optional_reach_the_caller
// The same lending through a binding handed to a writer, a narrowed arm
// handed to a list's writer, an arm of a nested union and an optional of the
// union: each write is read back in the caller.
struct P canbe Mut { n: Int }
type Verdict<T> = Good T | Bad Str

fn bump(v: Verdict<List<Mut P>>) -> None {
    if v is Good v_good { for p in v_good { p.n += 10 } }
}
fn inc_all(xs: List<Mut P>) -> None {
    for p in xs { p.n += 100 }
}
fn via_alias(v: Verdict<List<Mut P>>) -> None {
    let w = v
    bump(w)
}
fn via_arm(v: Verdict<List<Mut P>>) -> None {
    if v is Good v_good2 { inc_all(v_good2) }
}
fn via_nested(v: Verdict<Verdict<List<Mut P>>>) -> None {
    if v is Good inner { bump(inner) }
}
fn via_optional(v: Verdict<List<Mut P>>?) -> None {
    if v is Good v_good3 { for p in v_good3 { p.n += 1000 } }
}
fn show(v: Verdict<List<Mut P>>) [Console] -> None {
    if v is Good v_good4 { for p in v_good4 { println(p.n) } }
}

fn main() [use] -> None {
    use StdConsole()
    let v: Verdict<List<Mut P>> = Good(Mut List(Mut P { n: 1 }))
    via_alias(v)
    via_arm(v)
    show(v)
    let u: Verdict<List<Mut P>> = Good(Mut List(Mut P { n: 2 }))
    let w = u
    bump(w)
    show(u)
    let nested: Verdict<Verdict<List<Mut P>>> = Good(Good(Mut List(Mut P { n: 3 })))
    via_nested(nested)
    if nested is Good inner { show(inner) }
    let o: Verdict<List<Mut P>>? = Good(Mut List(Mut P { n: 4 }))
    via_optional(o)
    if o is Good o_good { for p in o_good { println(p.n) } }
}
//= stdout
//= 111
//= 12
//= 13
//= 1004
