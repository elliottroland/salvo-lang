// [union-claim] A set of `Mut` arms is a `Mut` on the subset of their union
// (`Mut A | Mut B` is `Mut (AnyABC.A | B)`): it keeps its `Mut`, so a write
// through the narrowed arm reaches the caller's value.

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
