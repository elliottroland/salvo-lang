// [type-widen] [qual-retype] A `::` on a subset of a union declared with `Mut`
// arms lends it again into a wider subset: nothing is copied, so a write
// through the wider union reaches the original, on both backends.

//--- a_write_through_the_wider_union_reaches_the_original
struct A canbe Mut { xs: Mut List<Int> }
struct B canbe Mut { name: Str }
struct C canbe Mut { n: Int }
type MAbc = Mut A | Mut B | Mut C

fn grow3(v: MAbc) -> None {
    when v {
        is A va { add(va.xs, 7) }
        is B { }
        is C { }
    }
}

fn through_a_call(v: MAbc.(A | B)) -> None {
    grow3(v ::)
}

fn through_a_written_type(v: MAbc.(A | B)) -> None {
    grow3(v :: MAbc)
}

fn from_a_narrowing(u: MAbc) -> None {
    if u is A | B {
        grow3(u ::)
    }
}

fn main() [use] {
    use StdConsole()
    let m: MAbc.(A | B) = Mut A { xs: Mut List(1) }
    through_a_call(m)
    through_a_written_type(m)
    if m is A m_a {
        println("narrowed from a call: ${size(m_a.xs)}")
    }
    let u: MAbc = Mut A { xs: Mut List(1) }
    from_a_narrowing(u)
    if u is A u_a {
        println("from a narrowing: ${size(u_a.xs)}")
    }
    let b: MAbc.(A | B) = Mut B { name: "b" }
    through_a_call(b)
    if b is B b_b {
        println("untouched: ${b_b.name}")
    }
}
//= stdout
//= narrowed from a call: 3
//= from a narrowing: 2
//= untouched: b
