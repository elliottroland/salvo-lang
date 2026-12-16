// [union-ceiling] A written set with a `Mut` or a claim below its tag is its
// holder's subset (check data `named_unions/held_claim_arms.sv`): a value of
// the set passes to a parameter of the union and back, and a write through
// its `Mut` elements reaches the caller.

//--- a_held_set_with_mut_elements_passes_to_its_union_and_writes_through
struct P canbe Mut { n: Int }
type Verdict<T> = Good T | Bad Str

fn bump(v: Good List<Mut P> | Bad Str) -> None {
    if v is Good { for p in v { p.n += 10 } }
}

fn describe(v: Verdict<List<Mut P>>) -> Str {
    return when v {
        is Good { "good ${size(v)}" }
        is Bad { "bad ${v}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let v: Good List<Mut P> | Bad Str = Good(Mut List(Mut P { n: 1 }, Mut P { n: 2 }))
    bump(v)
    println(describe(v))
    if v is Good { for p in v { println(p.n) } }
    let b: Good List<Mut P> | Bad Str = Bad "none"
    bump(b)
    println(describe(b))
}
//= stdout
//= good 2
//= 11
//= 12
//= bad none

//--- a_held_set_with_a_claim_below_its_tag_reads_its_arms
type Verdict<T> = Good T | Bad Str

fn first(v: Good NonEmpty Str | Bad Str) -> Str {
    return when v {
        is Good v_good { "first ${v_good}" }
        is Bad v_bad { "bad ${v_bad}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    println(first(Good("salvo" as! NonEmpty)))
    let bad: Good NonEmpty Str | Bad Str = Bad "empty"
    println(first(bad))
}
//= stdout
//= first salvo
//= bad empty
