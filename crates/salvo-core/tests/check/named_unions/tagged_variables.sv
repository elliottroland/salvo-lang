// [union-decl] [union-set] An arm whose type is a type variable is explicitly tagged: a variable
// names no tag, and nothing about it is known.

//--- a_bare_variable_arm_is_refused_in_a_declaration
//~ error[union-decl:untagged-variable]
type Anon<T> = T | Str

//--- the_variable_may_be_any_arm
//~ error[union-decl:untagged-variable]
type Late<T> = Left Int | T

//--- both_variables_are_reported
//~ error[union-decl:untagged-variable]
//~ error[union-decl:untagged-variable]
type Both<T, S> = T | S

//--- a_tagged_variable_arm_declares_cleanly
type Either<T, S> = Left T | Right S
type Mixed<T> = First T | Second Str

fn left<T, S>(x: T) [] -> Either<T, S> => !x {
    return Left x
}

fn count<T>(m: Mixed<T>) [] -> Int {
    return when m {
        is First { 1 }
        is Second { 2 }
    }
}

//--- a_written_set_with_a_variable_arm_is_refused
//~ error[union-set:untagged-variable]
fn f<T>(x: T | Str) [] -> None {}

//~ error[union-set:untagged-variable]
fn g<T, S>(x: T | S) [] -> None {}

//--- a_variable_inside_a_tagged_payload_is_not_an_arm
type Wrap<T> = Left T | Right Str

fn f<T>(x: Wrap<T>) [] -> None {}

//--- a_variable_beside_a_claim_or_a_literal_is_refused
//~ error[union-set:untagged-variable]
fn f<T>(x: T | NonEmpty Str) [] -> None {}

//~ error[union-set:untagged-variable]
fn g<T>(x: T | "a") [] -> None {}
