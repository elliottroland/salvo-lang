// [rs-narrow-mut] Mutating through a narrowed place on the Rust backend: every
// mutable use borrows into the storage, never into a clone of it.

//--- a_mutable_use_of_a_narrowed_place_borrows_the_storage
// [rs-narrow-mut] Mutating through a **narrowed** place. Every shape the
// unwrap can take is here, because the read form of each was silently wrong:
// `&mut` of `p.as_ref().unwrap().clone()` compiles and mutates the clone, so
// a pass driven through a narrowed handle re-emitted its first element for
// ever while Kotlin — whose smart cast *is* the storage — advanced.
//
// - a narrowed optional passed to a `Mut` parameter (`Option::as_mut`);
// - a narrowed union arm, same thing through `u1_mut()`;
// - an assignment whose *base* is narrowed (`r.at = 2`), which reached for a
//   field of the `Option` and was an E0609 rather than a silent wrong answer;
// - a narrowed `state` slot of an `iter fn`, which is the shape that found it:
//   a lazy flatten holding the inner pass. That one also needed the
//   desugaring to stop giving the synthesized `__p` base the read's span.
//
// [rs-narrow-mut] The same thing read off the generated source, so the
// regression is caught with no toolchain on PATH: a mutable use borrows into
// the storage, and the tell-tale `&mut` of a clone appears nowhere.
struct Flat {
    rows: List<List<Int>>
}

fn show(step: Int?) [Console] {
    when step {
        is Some step_some {
            println("got ${step_some}")
        }
        is None { println("end") }
    }
}

iter fn iter(f: Flat) -> Int {
    state FlatIter { at: Int = 0, inner: Mut ListIter<Int>? = None }
    while true {
        // The `state` slot inside the generated pass, narrowed into a `&mut`
        // binding of the storage.
        //~ emits: next__ListIter_::<i32>(&mut (*match &mut __p_.inner { Some(__v_) => &mut *__v_, _ => unreachable!() }))
        if inner is Mut ListIter<Int> inner_mut {
            let step = next(inner_mut)
            when step {
                is Some {
                    return step
                }
                is None { inner = None }
            }
        }
        let row = get(f.rows, at)
        if row is None {
            return None
        }
        at = at + 1
        let Some row_some = row
        inner = iter(row_some)
    }
    return None
}

fn main() [use] {
    use StdConsole()
    let base = List(1, 2)
    let p: Mut ListIter<Int>(base)? = iter(base)
    // The optional, narrowed into a `&mut` binding of the storage.
    //~ !emits: &mut (p.as_ref
    if p is Mut ListIter<Int> p_mut {
        //~ emits: next__ListIter_::<i32>(&mut (*match &mut p { Some(__v_) => &mut *__v_, _ => unreachable!() }))
        show(next(p_mut))
        show(next(p_mut))
        show(next(p_mut))
    }
    let qs = List(7, 8)
    let q: Mut ListIter<Int>(qs) | Int = iter(qs)
    // The union arm.
    //~ emits: next__ListIter_::<i32>(&mut (*match &mut q { crate::free_unions::Free_ListIter_Int_Int_16790ade_B::ListIter_Int(__v_) => __v_, _ => unreachable!() }))
    if q is Mut ListIter<Int> {
        show(next(q))
        show(next(q))
    }
    let rs = List(1, 2, 3)
    let r: Mut ListIter<Int>(rs)? = iter(rs)
    if r is Mut ListIter<Int> r_mut {
        // The assignment base.
        //~ emits: (*match &mut r { Some(__v_) => &mut *__v_, _ => unreachable!() }).at = 2i32;
        r_mut.at = 2
        show(next(r_mut))
    }
    // Literals, not constructor calls: the element constructors claim
    // `NonEmpty` [col-of-nonempty], which a plain `List<List<Int>>` field
    // refuses (type arguments are invariant).
    let all = Flat { rows: List<List<Int>>(List(1, 2), List(3, 4, 5)) }
    for n in iter(all) {
        println("n ${n}")
    }
}

type ListIterOrInt = Mut ListIter<Int>(qs) | Int

//--- a_mut_payload_is_peeled_by_borrowing_the_storage
// Two provenance claims of this file: std's `Ok T | Err E` is `Result<T, E>`,
// whose `Ok` and `Err` are tags, not claims.
provenance qualifier Good<T> for T
provenance qualifier Bad<T> for T
fn good<T canbe linear>(value: T) [] -> +Good T => !value { return value }
fn bad<T canbe linear>(value: T) [] -> +Bad T => !value { return value }
type GoodList = Good Mut List<Int> | Bad Str
// [rs-narrow-mut] The other two halves of the same rule, found 2026-09-20
// while designing `?.` and silently wrong until then: the **intrinsic**
// argument path and the **branch shadow** of a dropped claim [rs-widen-shadow].
//
// The 2026-09-10 fix covered declared calls (`ParamMode::RefMut` →
// `borrowed_mut_arg`) and assignment bases. It missed:
//
// - an **intrinsic** whose parameter is `Mut` — `intrinsic_arg_code` rendered
//   every place with `emit_place`, so `add(a, 9)` on a narrowed
//   `Mut List<Int>?` emitted `a.as_ref().unwrap().clone().push(9)`: compiles,
//   warns about nothing, drops the element. Every read cloned afresh, so the
//   mutation was gone on the next line;
// - the branch shadow (then of the `^` lift), which bound an owned clone, so a mutation *held*
//   inside the branch and vanished when it ended.
//
// Both disagreed with Kotlin, which casts the storage and mutates the real
// value — the repro and the reasoning are in COMPLETED.md. The shapes here are
// the ones that were wrong, each with a different storage: a variable and a
// struct field over the nullable representation, a wrapper arm through `::= -Good` and
// through `when`/`is`, a wrapper behind an `Option`, a **moved** union
// parameter (whose binder needs `mut`), and a handler **state field**
// (`self.held`).
//
// [rs-narrow-mut] The same regression caught off the generated source, with no
// toolchain on PATH. The negative assertions are the sharp ones: the two
// clone-then-mutate shapes that were the defect must appear nowhere.
struct Shelf canbe Mut {
    items: Mut List<Int>? = None
}

effect Bag {
    fn stash(n: Int) -> None
    fn dump() -> Str
}

handler Holder for Bag {
    state {
        held: Good Mut List<Int> | Bad Str = good(Mut List(0))
    }

    fn stash(n: Int) -> None {
        // A handler state field peels through `self`.
        //~ emits: let mut held__1_ = match &mut self.held { crate::GoodList::List(__v_) => __v_, _ => unreachable!() };
        if held is Good {
            held ::= -Good
            add(held, n)
        }
    }

    fn dump() -> Str {
        if held is Good {
            held ::= -Good
            return to_str(held)
        }
        return "err"
    }
}

// A moved union parameter binds `mut`, or the peel cannot borrow it.
//~ emits: pub fn eat(mut o: 
fn eat(o: Good Mut List<Int> | Bad Str) [] -> Str => !o {
    if o is Good {
        o ::= -Good
        add(o, 7)
        return to_str(o)
    }
    return "err"
}

fn main() [use] {
    use StdConsole()
    use Holder()

    let a: Mut List<Int>? = Mut List(1)
    // A variable and a field over the nullable repr, each narrowed into
    // a `&mut` binding of the storage.
    //~ emits: crate::std_core_list::add_platform_::<i32>(&mut (*match &mut a { Some(__v_) => &mut *__v_, _ => unreachable!() }), 9i32);
    //~ !emits: .as_ref().unwrap().clone().push(
    if a is Mut a_mut { add(a_mut, 9) }
    if a is Mut a_mut2 { println("var ${to_str(a_mut2)}") }

    let b = Mut Shelf { items: Mut List(1) }
    //~ emits: add_platform_::<i32>(&mut (*match &mut b.items { Some(__v_) => &mut *__v_, _ => unreachable!() }), 9i32);
    if b.items is Mut List<Int> items { add(items, 9) }
    if b.items is Mut List<Int> items2 { println("field ${to_str(items2)}") }

    let c: Good Mut List<Int> | Bad Str = good(Mut List(1))
    // The arm's shadow: a borrow into the storage.
    //~ emits: add_platform_::<i32>(&mut (*match &mut c { crate::GoodList::List(__v_) => __v_, _ => unreachable!() }), 9i32);
    //~ !emits: .u1().clone().push(
    //~ !emits: let mut c = c.u1().clone();
    if c is Good {
        c ::= -Good
        add(c, 9)
    }
    if c is Good {
        c ::= -Good
        println("widen ${to_str(c)}")
    }

    let d: Good Mut List<Int> | Bad Str = good(Mut List(1))
    // A wrapper arm, narrowed by `when`/`is`.
    //~ emits: add_platform_::<i32>(&mut (*match &mut d { crate::GoodList::List(__v_) => __v_, _ => unreachable!() }), 9i32);
    when d { is Good d_good { add(d_good, 9) } is Bad { } }
    if d is Good {
        d ::= -Good
        println("when ${to_str(d)}")
    }

    let e: Good Mut List<Int> | Bad Str | None = good(Mut List(1))
    //~ emits: match &mut e { Some(crate::GoodList::List(__v_)) => __v_, _ => unreachable!() }
    if e is Good {
        e ::= -Good
        add(e, 9)
    }
    if e is Good {
        e ::= -Good
        println("nullable ${to_str(e)}")
    }

    println("moved ${eat(good(Mut List(1)))}")
    stash(5)
    println("state ${dump()}")
}

//--- peeling_a_mut_arm_out_of_a_borrowed_parameter
// Two provenance claims of this file: std's `Ok T | Err E` is `Result<T, E>`,
// whose `Ok` and `Err` are tags, not claims.
provenance qualifier Good<T> for T
provenance qualifier Bad<T> for T
fn good<T canbe linear>(value: T) [] -> +Good T => !value { return value }
fn bad<T canbe linear>(value: T) [] -> +Bad T => !value { return value }
type GoodList = Good Mut List<Int> | Bad Str
// [rs-narrow-mut] [rs-opt-borrow] A union-typed parameter whose arm is `Mut`
// is lent mutably, arm by arm (`GoodList__Lent<&mut Vec<i32>, &str>`), so peeling
// the `Mut` arm out of it and mutating reaches the caller's value — as on
// Kotlin. (Until 2026-10-10 the frame received it read-only, and this was a
// reported error.)
//~ emits: o: crate::GoodList__Lent<&mut Vec<i32>, &str>
fn bump(o: Good Mut List<Int> | Bad Str) [] -> None {
    if o is Good {
        o ::= -Good
        add(o, 7)
    }
}

fn main() [use] {
    use StdConsole()
    let r: Good Mut List<Int> | Bad Str = good(Mut List(1))
    bump(r)
    bump(r)
    if r is Good {
        r ::= -Good
        println("${size(r)}")
    }
}

//--- a_narrowing_written_through
// [rs-narrow-mut] A struct narrowed out of an optional and written through
// (`p.n = …`, `p.n++`) borrows the storage's payload `&mut`; before
// 2026-11-11 it was an `&` and rustc refused the write.
struct Inner canbe Mut {
    n: Int
}

fn inner() [] -> Mut Inner? {
    return Mut Inner { n: 1 }
}

fn name() [] -> Str? {
    return "a"
}

fn main() [use] -> None {
    use StdConsole()
    let p = inner()
    //~ emits: (*match &mut p { Some(__v_) => &mut *__v_, _ => unreachable!() }).n
    if p is Inner p_inner {
        p_inner.n++
    }
    let s = name()
    //~ emits: let mut k = s.as_ref().unwrap();
    if s is Str k {
        println(k)
    }
}

//--- a_binding_assigned_whole_is_refused
// [binder-projection] An `is` binding is a projection of its subject, so
// it is written through, never assigned as a whole; the checker refuses the
// assignment on both backends.
struct Inner canbe Mut {
    n: Int
}

fn inner() [] -> Mut Inner? {
    return Mut Inner { n: 1 }
}

fn main() [use] -> None {
    use StdConsole()
    let p = inner()
    //~ refused[binder-projection:assigned-whole]
    if p is Inner k {
        k.n = 3
        k = Mut Inner { n: 5 }
        println("${k.n}")
    }
}
