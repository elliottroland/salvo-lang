// [type-widen] [qual-retype] A `::` on a union of `Mut` arms lends it again
// into a wider union: nothing is copied, so a write through the wider union
// reaches the original, on both backends.

//--- a_write_through_the_wider_union_reaches_the_original
struct A canbe Mut { xs: Mut List<Int> }
struct B canbe Mut { name: Str }
struct C canbe Mut { n: Int }

fn grow3(v: Mut A | Mut B | Mut C) -> None {
    when v {
        is A { add(v.xs, 7) }
        is B { }
        is C { }
    }
}

fn grow_opt(v: (Mut A | Mut B)?) -> None {
    if v is A {
        add(v.xs, 5)
    }
}

fn through_an_optional(v: Mut A | Mut B) -> None {
    grow_opt(v ::)
}

fn through_a_call(v: Mut A | Mut B) -> None {
    grow3(v ::)
}

fn through_a_written_type(v: Mut A | Mut B) -> None {
    grow3(v :: Mut A | Mut B | Mut C)
}

fn from_a_narrowing(u: Mut A | Mut B | Mut C) -> None {
    if u is Mut A | Mut B {
        grow3(u ::)
    }
}

fn main() [use] {
    use StdConsole()
    let m: Mut A | Mut B = Mut A { xs: Mut List(1) }
    through_a_call(m)
    through_a_written_type(m)
    through_an_optional(m)
    if m is A {
        println("narrowed from a call: ${size(m.xs)}")
    }
    let u: Mut A | Mut B | Mut C = Mut A { xs: Mut List(1) }
    from_a_narrowing(u)
    if u is A {
        println("from a narrowing: ${size(u.xs)}")
    }
    let b: Mut A | Mut B = Mut B { name: "b" }
    through_a_call(b)
    if b is B {
        println("untouched: ${b.name}")
    }
}

type AnyABC = A | B | C
//= stdout
//= narrowed from a call: 4
//= from a narrowing: 2
//= untouched: b
