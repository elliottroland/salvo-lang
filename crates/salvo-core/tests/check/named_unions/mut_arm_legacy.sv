// [union-ceiling] A set with a `Mut` arm has no ceiling yet: it stays the
// structural union with its claims, so a write through the narrowed arm
// reaches the caller's value.

//--- a_mut_set_keeps_its_mut
struct A canbe Mut {
    xs: Mut List<Int>
}
struct B canbe Mut {
    name: Str
}
struct C canbe Mut {
    n: Int
}
type AnyABC = A | B | C

fn grow(v: Mut A | Mut B) -> None {
    when v {
        is A { add(v.xs, 9) }
        is B { }
    }
}

fn caller(a: Mut A) -> None {
    grow(a)
}
