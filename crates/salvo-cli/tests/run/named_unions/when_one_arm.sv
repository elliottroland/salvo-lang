// [when-bind-one-arm] A `when` over a one-arm subset, written or inferred, binds a head's binder to the
// arm's payload on both backends, as `if e is Err m` does.

//--- written_and_inferred_result_arms
fn main() [use] -> None {
    use StdConsole()
    let e: Result<Never, Str>.Err = Err "a"
    when e { is Err m { println(m) } }
    let e2 = Err "b"
    when e2 { is Err m { println(m) } }
    let o = Ok 7
    when o { is Ok k { println(k + 1) } }
    let size = when e { is Err m { m.size() } }
    println(size)
}
//= stdout
//= a
//= b
//= 8
//= 1

//--- a_named_union_arm_and_a_struct_arm
type V = Good Int | Bad Str
type P = Pt { x: Int, y: Int } | Other Str

fn main() [use] -> None {
    use StdConsole()
    let v: V.Good = Good 4
    when v { is Good n { println(n + 1) } }
    let w: V.Bad = Bad "w"
    let r = when w { is Bad s { "bad ${s}" } }
    println(r)
    let p: P.Pt = Pt { x: 1, y: 2 }
    when p { is Pt q { println(q.x + q.y) } }
}
//= stdout
//= 5
//= bad w
//= 3

//--- chain_heads_over_a_one_arm_subject
type V = Good Int | Bad Str
type N = Wrap V | Num Int

fn main() [use] -> None {
    use StdConsole()
    let n: N.Wrap = Wrap(Good 9)
    when n {
        is Wrap Good g { println(g) }
        is Wrap Bad s { println(s) }
    }
    when n {
        is Wrap b {
            when b {
                is Good g { println(g + 100) }
                is Bad s { println(s) }
            }
        }
    }
}
//= stdout
//= 9
//= 109

//--- a_narrowed_optional_of_an_optional
fn show(o: Int??) [use] -> None {
    use StdConsole()
    if o is None { return }
    when o {
        is Some s { println(s ?: -1) }
    }
}

fn main() [use] -> None {
    use StdConsole()
    show(5)
    show(None)
}
//= stdout
//= 5
