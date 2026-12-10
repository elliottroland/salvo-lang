// [expr-cond-bool] [op-equality] [union-unwrap] A one-arm subset is its payload in a condition,
// and lifts into its union beside it in a comparison, which is the union's `eq`.
//
// Compile-and-run data ([test-run-data]).

//--- a_one_arm_subset_of_a_bool_is_a_condition
type Verdict = Good Bool | Bad Str

fn cond(g: Verdict.Good) -> Int {
    if g {
        return 1
    }
    return 0
}

fn narrowed(v: Verdict) -> Str {
    if v is Good {
        if v && true {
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
        is Good { b is Good && (b :: -Good) == (a :: -Good) }
        is Bad { b is Bad && (b :: -Bad) == (a :: -Bad) }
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

//--- a_fn_value_answering_one_arm_is_adapted_to_its_payload
// [union-arm-reading] `g` answers one arm of `Wide`; the fn type answers its payload.
type IS = Int | Str
type Wide = Wrapped IS | Empty

fn g() -> Wide.Wrapped {
    let v: IS = 3
    return Wrapped(v)
}

fn main() [use] -> None {
    use StdConsole()
    let k: () -> IS = g
    let r = k()
    when r {
        is Int n { println("int ${n}") }
        is Str s { println("str ${s}") }
    }
}
//= stdout
//= int 3
