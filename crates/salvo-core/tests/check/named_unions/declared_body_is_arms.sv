// [union-ceiling] A declared union's body is read as its arms: a use of the name is the union itself
// (never the body's structural expansion), however the arms are claimed or typed.

//--- a_claim_below_an_arm_still_reads_as_the_declared_union
type Words = Many List<NonEmpty Str> | Str

fn count(w: Words) [] -> Int => w {
    //~ type[Words]
    type?(w)
    return 0
}

//--- a_generic_body_reads_as_the_instance
type Pair<T> = Left T | Right Str

fn first(p: Pair<Int>) [] -> Int => p {
    //~ type[Pair<Int>]
    type?(p)
    return 0
}

//--- a_bare_variable_takes_the_part_of_the_union_the_argument_leaves
struct Num { value: Int }
struct Txt { text: Str }
struct Nul {}
type Json = Num | Txt | Nul

fn keep<T>(x: T?) [] -> T? => !x {
    return x
}

fn pass(j: Json?) [] -> Int => !j {
    let _k = keep(j)
    //~ type[Json?]
    type?(_k)
    return 0
}
