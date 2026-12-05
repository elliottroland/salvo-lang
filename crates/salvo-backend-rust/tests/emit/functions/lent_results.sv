// [rs-lent] A generic fn answering a value it was lent (`-> T in ?r`, no
// locator) answers `crate::lent::Ref<'a_, T>`, its sources at `'a_`; the
// caller holds the answer as a kept parameter of the bound type, and a
// lent value meeting a slot or local of another lifetime is shortened.
// Run data: `salvo-cli/tests/run/types/lent_results.sv`.

//--- a_lent_result_answers_its_lent_form
struct A { n: Int }
struct B { s: Str }

//~ emits: pub fn pick<'a_, T: crate::lent::Own>(mut a: crate::lent::Ref<'a_, T>, mut b: crate::lent::Ref<'a_, T>, mut first: bool) -> crate::lent::Ref<'a_, T> {
//~|     if first {
//~|         return a;
//~|     };
//~|     return b;
//~ !emits: clone()
//~ !emits: crate::lent::Own>::own
fn pick<T>(a: T in ?r, b: T in ?r, first: Bool) -> T in ?r {
    if first {
        return a
    }
    return b
}

fn show(v: A | B) -> Str {
    return when v {
        is A { "A${v.n}" }
        is B { "B${v.s}" }
    }
}

fn sa(v: A) -> Int => v {
    return v.n
}

fn main() [use] -> None {
    use StdConsole()
    let x = A { n: 5 }
    let y = A { n: 6 }
    // Held as a kept `A` is: the borrow the call answers.
    //~ emits: let mut q = crate::pick::<crate::A>(&x, &y, true);
    let q = pick(x, y, true)
    println("${q.n} ${sa(q)}")
    let k: A | B = A { n: 4 }
    let l: A | B = B { s: "qq" }
    //~ emits: crate::show(crate::pick::<crate::unions::Union2<crate::A, crate::B>>((&k).as_ref(), (&l).as_ref(), false))
    println(show(pick(k, l, false)))
}

type AOrB = A | B

//--- an_owned_answer_is_the_callees_copy_moved_out
// Where the caller wants an owned value (a list keeps it), the answer is
// copied there, as the callee did before it answered the lent form.
struct A { n: Int }

fn pick<T>(a: T in ?r, b: T in ?r, first: Bool) -> T in ?r {
    if first {
        return a
    }
    return b
}

fn main() [use] -> None {
    use StdConsole()
    let x = A { n: 5 }
    let y = A { n: 6 }
    let held = Mut List<A>()
    //~ emits: <crate::A as crate::lent::Own>::own(crate::pick::<crate::A>(&x, &y, false))
    add(held, pick(x, y, false))
    println("${size(held)}")
}

//--- lent_values_are_shortened_to_one_lifetime
// `pick` takes both its sources at `'a_`; a body's own lent parameters,
// each of its own lifetime, are shortened to it, and so are the values a
// local seeded from a parameter is assigned.
//~ emits: let mut p = crate::pick::<T>(<T as crate::lent::Lent>::shorten(a), <T as crate::lent::Lent>::shorten(b), false);
//~ emits: let mut best = <T as crate::lent::Lent>::shorten(a);
//~ emits: best = <T as crate::lent::Lent>::shorten(b);
//~ !emits: clone()
//~ !emits: crate::lent::Own>::own
fn pick<T>(a: T in ?r, b: T in ?r, first: Bool) -> T in ?r {
    if first {
        return a
    }
    return b
}

fn measure<T>(a: T, b: T, ?sz: (v: T) -> Int) -> Int => a, b {
    let p = pick(a, b, false)
    return sz(p)
}

fn pick_best<T>(a: T, b: T, ?better: (x: T, y: T) -> Bool, ?sz: (v: T) -> Int) -> Int => a, b {
    let best = a
    if better(b, best) {
        best = b
    }
    return sz(best)
}

fn sz(v: Int) -> Int {
    return v
}

fn better(x: Int, y: Int) -> Bool {
    return x > y
}

fn main() [use] -> None {
    use StdConsole()
    println("${measure(1, 2)} ${pick_best(3, 4)}")
}

//--- one_sources_answer_is_shortened_where_it_meets_another_lifetime
// `id` answers its one source at that source's lifetime: assigned to a
// local seeded from another parameter, or handed to `pick`'s shared slot,
// it is shortened; a fn value of `pick` answering an owned `A` copies.
struct A { n: Int }

fn id<T>(a: T in ?r) -> T in ?r {
    return a
}

fn pick<T>(a: T in ?r, b: T in ?r, first: Bool) -> T in ?r {
    if first {
        return a
    }
    return b
}

//~ emits: best = <T as crate::lent::Lent>::shorten(crate::id::<T>(b));
//~ emits: crate::pick::<T>(<T as crate::lent::Lent>::shorten(crate::id::<T>(a)), <T as crate::lent::Lent>::shorten(b), false)
fn single<T>(a: T, b: T, ?sz: (v: T) -> Int) -> Int => a, b {
    let best = a
    if sz(b) > sz(best) {
        best = id(b)
    }
    return sz(pick(id(a), b, false)) + sz(best)
}

fn choose(x: A, y: A, f: (a: A, b: A, c: Bool) -> A) -> Int => x, y {
    let r = f(x, y, true)
    return r.n
}

fn sa(v: A) -> Int => v {
    return v.n
}

fn main() [use] -> None {
    use StdConsole()
    let x = A { n: 5 }
    let y = A { n: 6 }
    //~ emits: <crate::A as crate::lent::Own>::own(crate::pick::<crate::A>(__a0_, __a1_, __a2_))
    println("${choose(x, y, pick)} ${single(x, y, sz = sa)}")
}

//--- a_lent_result_at_a_writable_binding_written_is_refused
// `q` is written, so it would need the value itself writable; Rust holds a
// lent answer read-only, and a copy would part from `x` (Kotlin's `q` is
// `x`): refused rather than copied.
struct A canbe Mut { n: Int }

fn pick<T>(a: T in ?r, b: T in ?r, first: Bool) -> T in ?r {
    if first {
        return a
    }
    return b
}

fn main() [use] -> None {
    use StdConsole()
    let x = Mut A { n: 1 }
    let y = Mut A { n: 3 }
    //~ refused[rs-lent:mut-result]
    let q = pick(x, y, true)
    q.n = 7
    println("${x.n}")
}

//--- a_lent_results_source_written_while_it_is_read_is_refused
// `q` is a borrow of `x` on Rust, and `x` is written while `q` is still
// read: Kotlin's `q` is `x`, so the read sees the write, and a borrow cannot
// outlive the write: refused rather than copied. Read before the write, or in
// another branch arm than the write, it renders (`fine`).
struct A canbe Mut { n: Int }

fn pick<T>(a: T in ?r, b: T in ?r, first: Bool) -> T in ?r {
    if first {
        return a
    }
    return b
}

fn fine() [Console] -> None {
    let x = Mut A { n: 1 }
    let y = Mut A { n: 3 }
    //~ emits: let mut q = crate::pick::<crate::A>(&x, &y, true);
    let q = pick(x, y, true)
    println("${q.n}")
    x.n = 2
    println("${x.n}")
    //~ emits: let mut r = crate::pick::<crate::A>(&x, &y, false);
    let r = pick(x, y, false)
    if r.n > 0 {
        x.n = 4
    }
    let s = pick(x, y, true)
    if x.n > 3 {
        println("${s.n}")
    } else {
        x.n = 5
    }
    println("${x.n}")
    //~ emits: let mut t = crate::pick::<crate::A>(&x, &y, true);
    let t = pick(x, y, true)
    if x.n > 9 {
        x.n = 0
        return
    }
    println("${t.n}")
}

fn bump(a: Mut A) -> Bool {
    a.n = a.n + 1
    return a.n > 1
}

fn guarded() [Console] -> None {
    let x = Mut A { n: 1 }
    let y = Mut A { n: 3 }
    //~ refused[rs-lent:written-source]
    let g = pick(x, y, true)
    if bump(x) {
        println("b")
    }
    println("${g.n}")
}

fn main() [use] -> None {
    use StdConsole()
    fine()
    guarded()
    let x = Mut A { n: 1 }
    let y = Mut A { n: 3 }
    //~ refused[rs-lent:written-source]
    let q = pick(x, y, true)
    if q.n > 0 {
        x.n = 2
    }
    println("${q.n}")
}
