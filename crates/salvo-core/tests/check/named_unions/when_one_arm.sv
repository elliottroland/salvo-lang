// [when-bind-one-arm] A `when` over a one-arm subset, written or inferred, binds the head's binder to
// the arm's payload, as an `is` test does; nothing is left to test, so the head decides.

//--- binders_of_a_one_arm_subject
type V = Good Int | Bad Str
type P = Pt { x: Int, y: Int } | Other Str

fn main() -> None {
    let e = Err "a"
    when e {
        is Err m { let _a: Str = m }
    }
    let w: Result<Never, Str>.Err = Err "w"
    when w {
        is Err m { let _a: Str = m }
    }
    let v: V.Good = Good 4
    when v {
        is Good n { let _a: Int = n }
    }
    let p: P.Pt = Pt { x: 1, y: 2 }
    when p {
        is Pt q { let _a: Int = q.x }
    }
}

//--- a_head_of_another_arm_is_a_dead_branch
type V = Good Int | Bad Str

fn main() -> None {
    let v: V.Good = Good 4
    when v {
        //~ error[when-exhaustive:dead-branch]
        is Bad s { let _a: Str = s }
        is Good n { let _b: Int = n }
    }
}
