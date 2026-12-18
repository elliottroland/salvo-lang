// [union-widen] [union-join] A subset widens into its ceiling and values join to a subset
// of it without a conversion: the value stays at its ceiling position, so a wrong position
// would print another arm's text. Both backends.

//--- a_subset_widens_by_itself
struct A { n: Int }
struct B { n: Int }
struct C { n: Int }
struct D { n: Int }
type Any4 = A | B | C | D

fn describe(v: Any4) -> Str {
    return when v {
        is A v_a { "a ${v_a.n}" }
        is B v_b { "b ${v_b.n}" }
        is C v_c { "c ${v_c.n}" }
        is D v_d { "d ${v_d.n}" }
    }
}

fn pass_on(x: B | C) -> Str {
    return describe(x)
}

// A one-arm subset is its payload at run time: into the ceiling it is wrapped.
fn one(x: Any4.D) -> Str {
    return describe(x)
}

fn assign(x: C | D) -> Str => !x {
    let w: Any4 = A { n: 0 }
    w = x
    return describe(w)
}

fn main() [use] -> None {
    use StdConsole()
    let b: B | C = B { n: 5 }
    let c: B | C = C { n: 7 }
    println(pass_on(b))
    println(pass_on(c))
    println(assign(C { n: 9 }))
    println(assign(D { n: 1 }))
    let d: Any4 = D { n: 4 }
    if d is D {
        println(one(d))
    }
}
//= stdout
//= b 5
//= c 7
//= c 9
//= d 1
//= d 4

//--- values_join_to_a_subset_of_their_ceiling
struct A { n: Int }
struct B { n: Int }
struct C { n: Int }
struct D { n: Int }
type Any4 = A | B | C | D

fn describe(v: Any4) -> Str {
    return when v {
        is A v_a { "a ${v_a.n}" }
        is B v_b { "b ${v_b.n}" }
        is C v_c { "c ${v_c.n}" }
        is D v_d { "d ${v_d.n}" }
    }
}

fn pick(k: Int) -> Str {
    let joined = if k == 0 { B { n: 1 } } else { if k == 1 { C { n: 2 } } else { D { n: 3 } } }
    return describe(joined)
}

fn by_when(v: Any4) -> Str {
    let r = when v {
        is A { C { n: 10 } }
        is B { D { n: 20 } }
        is C { C { n: 30 } }
        is D { B { n: 40 } }
    }
    return describe(r)
}

fn main() [use] -> None {
    use StdConsole()
    println(pick(0))
    println(pick(1))
    println(pick(2))
    println(by_when(A { n: 0 }))
    println(by_when(B { n: 0 }))
    println(by_when(D { n: 0 }))
}
//= stdout
//= b 1
//= c 2
//= d 3
//= c 10
//= d 20
//= b 40

//--- a_join_lifts_each_branch_into_the_expected_union
// The view branch enters `View`, the owned one `Owned`: no tag is written.
type Text(l) = View (Str in l) | Owned Str

fn label(n: Int) -> Str {
    return "#${n}"
}

fn pick(xs: List<Str>, i: Int) -> Text(xs) {
    return get(xs, i) ?: label(i)
}

fn show(t: Text(?l)) -> Str {
    return when t {
        is View t_view { "view ${t_view}" }
        is Owned t_owned { "owned ${t_owned}" }
    }
}

struct Done { n: Int }
struct Failed { why: Str }
type Outcome = Win Done | Loss Failed

fn run(n: Int) -> Outcome {
    let o: Outcome = if n > 0 { Done { n: n } } else { Failed { why: "none" } }
    return o
}

fn main() [use] -> None {
    use StdConsole()
    let xs = List("a", "bc")
    println(show(pick(xs, 1)))
    println(show(pick(xs, 5)))
    let both: Text(xs) = if size(xs) > 1 { get(xs, 0) ?: unreachable!() } else { label(0) }
    println(show(both))
    for n in List(2, 0) {
        println(when o = run(n) {
            is Win o_win { "ok ${o_win.n}" }
            is Loss o_loss { "err ${o_loss.why}" }
        })
    }
}
//= stdout
//= view bc
//= owned #5
//= view a
//= ok 2
//= err none

//--- a_join_lifts_by_claim_into_the_most_specific_arm
// Two arms over `Str`, told apart by their tags: a proven `NonEmpty` value enters
// `Full`, a plain one `Blank`. A wrong arm would print the other word.
type Name = Full NonEmpty Str | Blank Str

fn name_of(s: Str) -> Name {
    return if s is NonEmpty { copy(s) } else { "?" }
}

fn show(n: Name) -> Str {
    return when n {
        is Full n_full { "full ${n_full}" }
        is Blank n_blank { "blank ${n_blank}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    println(show(name_of("ada")))
    println(show(name_of("")))
}
//= stdout
//= full ada
//= blank ?

//--- a_join_drops_the_claims_not_every_branch_has
type Verdict = Good Str | Bad Int

fn show(v: Verdict) [] -> Str {
    return when v {
        is Good s { "good ${s}" }
        is Bad n { "bad ${n}" }
    }
}

fn pick(c: Bool, a: NonEmpty Str, b: Str) [] -> Verdict => !a, !b {
    return if c { Good a } else { Good b }
}

fn plain(c: Bool, a: NonEmpty Str, b: Str) [] -> Str => !a, !b {
    return if c { a } else { b }
}

fn main() [use] {
    use StdConsole()
    println(show(pick(true, "yes" as! NonEmpty, "no")))
    println(show(pick(false, "yes" as! NonEmpty, "no")))
    println(plain(true, "left" as! NonEmpty, "right"))
    println(plain(false, "left" as! NonEmpty, "right"))
}
//= stdout
//= good yes
//= good no
//= left
//= right
