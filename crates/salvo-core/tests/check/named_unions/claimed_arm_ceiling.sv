// [union-ceiling] [union-claim-arm] A declared union whose arms carry provenance claims
// (`Good Int | Bad Str`) has a ceiling like any other: a use is its subset, a held written
// set is the same subset, its arms narrow by claim and by payload type, and two such
// declarations are two types.

//--- a_claimed_union_is_its_ceiling
provenance qualifier Good<T> for T
provenance qualifier Bad<T> for T
fn good<T canbe linear>(value: T) [] -> +Good T => !value { return value }
fn bad<T canbe linear>(value: T) [] -> +Bad T => !value { return value }

type Verdict = Good Int | Bad Str

fn take(v: Good Int | Bad Str) [] -> Int {
    //~ type[Verdict]
    type?(v)
    return 1
}

fn pass(v: Verdict) [] -> Int {
    return take(v)
}

fn by_claim(v: Verdict) [] -> Int {
    if v is Good {
        //~ type[Verdict.Int]
        type?(v)
        let n = v :: -Good
        return n
    }
    return 0
}

fn by_type(v: Verdict) [] -> Str {
    if v is Int {
        return "int"
    }
    //~ type[Bad Str in v]
    type?(v)
    return v :: -Bad
}

fn arms(v: Verdict) [] -> Int {
    return when v {
        is Good { 1 }
        is Bad { 2 }
    }
}

fn drop_on_the_union(v: Verdict) [] -> Int {
    //~ error[qual-retype:arm-not-carried]
    let _x = v :: -Good
    return 0
}

type GoodList = Good Mut List<Int> | Bad Str

fn list(l: GoodList) [] -> Int {
    //~ type[GoodList]
    type?(l)
    return 0
}

// An untagged arm with a claim that is no provenance claim keeps the structural union.
type Words = Good NonEmpty Str | Int

fn words(w: Words) [] -> Int {
    //~ type[Good NonEmpty Str | Int]
    type?(w)
    return 0
}

fn join(c: Bool) [] -> Int {
    let v: Verdict = if c { good(1) } else { bad("e") }
    //~ type[Verdict]
    type?(v)
    return take(v)
}

//--- two_declarations_of_the_same_claimed_arms_are_two_types
provenance qualifier Good<T> for T
provenance qualifier Bad<T> for T

type Verdict = Good Int | Bad Str
type Outcome = Good Int | Bad Str

// Written by its arms, the set is ambiguous between them; by name, each is its own.
//~ error[union-set:ambiguous]
fn either(v: Good Int | Bad Str) [] -> Int { return 0 }

fn verdict(v: Verdict) [] -> Int {
    //~ type[Verdict]
    type?(v)
    return 1
}

fn outcome(v: Outcome) [] -> Int {
    //~ type[Outcome]
    type?(v)
    return 2
}

// A value of one entering the other at an annotated `let` converts arm by arm, as between two
// tagged unions of the same arms.
fn converted(v: Verdict) [] -> Int => !v {
    let o: Outcome = v
    //~ type[Outcome]
    type?(o)
    return outcome(o)
}
