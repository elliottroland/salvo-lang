// [expr-cond-bool] [op-equality] [union-unwrap] A one-arm subset is its payload in a condition,
// and lifts into its union beside it in a comparison, which is the union's `eq`.
//
// Compile-and-run data ([test-run-data]).

//--- a_one_arm_subset_of_a_bool_is_a_condition
type Verdict = Good Bool | Bad Str

fn cond(g: Verdict.Good) -> Int {
    let Good g_good = g
    if g_good {
        return 1
    }
    return 0
}

fn narrowed(v: Verdict) -> Str {
    if v is Good v_good {
        if v_good && true {
            return "good and true"
        }
        return "good but false"
    }
    return "bad"
}

fn main() [use] -> None {
    use StdConsole()
    println("${cond(Verdict.Good true)} ${cond(Verdict.Good false)}")
    let a: Verdict = Good true
    let b: Verdict = Good false
    let c: Verdict = Bad "no"
    println(narrowed(a))
    println(narrowed(b))
    println(narrowed(c))
}
//= stdout
//= 1 0
//= good and true
//= good but false
//= bad

//--- a_one_arm_subset_compared_with_its_union_uses_the_unions_eq
type Score = Good Int | Bad Int

fn eq(a: Score, b: Score) -> Bool {
    return when a {
        is Good ag {
            if b is Good bg { bg == ag } else { false }
        }
        is Bad ab {
            if b is Bad bb { bb == ab } else { false }
        }
    }
}

fn same(s: Score.Good, u: Score) -> Bool {
    return s == u
}

fn main() [use] -> None {
    use StdConsole()
    let s: Score.Good = Score.Good 3
    let u: Score = Score.Good 3
    let v: Score = Score.Bad 3
    let w: Score = Score.Good 4
    println("${same(s, u)} ${same(s, v)} ${same(s, w)}")
}
//= stdout
//= true false false

//--- a_fn_value_answering_one_arm_is_called_and_its_result_bound
// [union-arm-reading] `g` answers one arm of `Wide`, and so does the fn type holding it: its
// result is bound to reach the payload.
type IS = Int | Str
type Wide = Wrapped IS | Empty

fn g() -> Wide.Wrapped {
    let v: IS = 3
    return Wrapped(v)
}

fn main() [use] -> None {
    use StdConsole()
    let k: () -> Wide.Wrapped = g
    let Wrapped r = k()
    when r {
        is Int n { println("int ${n}") }
        is Str s { println("str ${s}") }
    }
}
//= stdout
//= int 3
