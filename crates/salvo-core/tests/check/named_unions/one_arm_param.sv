// [union-generic] R6 for a parameter: a partial tagged set written in a parameter's type
// (`Either.Left Lines`) leaves the arguments its payload does not fix as type variables of the
// fn, inferred at each call from the argument. Two overloads on `Either.Left Lines` and
// `Either.Right Lines` are distinct, and a call picks one by its argument's tag.

//--- a_parameter_hole_is_inferred_from_the_argument
type Either<A, B> = Left A | Right B
struct Lines { n: Int }

fn spend(l: Either.Left Lines) [] -> Int { return l.n }
fn spend(l: Either.Right Lines) [] -> Int { return l.n + 1 }

fn left(a: Either<Lines, Int>) [] -> Int => !a {
    if a is Left {
        return spend(a)
    }
    return 0
}

fn right(b: Either<Int, Lines>) [] -> Int => !b {
    if b is Right {
        return spend(b)
    }
    return 0
}

//--- an_argument_that_fixes_no_hole_is_refused
type Either<A, B> = Left A | Right B
struct Lines { n: Int }

fn spend(l: Either.Left Lines) [] -> Int { return l.n }

fn a_plain_value(l: Lines) [] -> Int => !l {
    //~ error[call-resolve:no-overload]
    return spend(l)
}

//--- a_hole_in_a_container_is_the_fns_too
type Either<A, B> = Left A | Right B

fn count(xs: List<Either.Left Int>) [] -> Int => xs { return 0 }

fn read(xs: List<Either<Int, Str>>) [] -> Int => xs {
    return 0
}

//--- a_hole_in_a_return_type_is_still_an_error
type Either<A, B> = Left A | Right B

//~ error[union-set:cannot-infer]
fn make() [] -> Either.Left Int {
    return Either.Left 3
}

//--- a_partial_set_of_several_arms_in_a_parameter_has_no_hole_to_carry
type Tri<A, B, C> = X A | Y B | Z C

//~ error[union-set:cannot-infer]
fn many(t: X Int | Y Str) [] -> Int { return 1 }

//--- a_hole_in_a_field_is_still_an_error
type Either<A, B> = Left A | Right B

struct Holder {
    //~ error[union-set:cannot-infer]
    e: Either.Left Int
}

//--- identical_signatures_are_duplicates
type Either<A, B> = Left A | Right B

fn same(l: Either.Left Int) [] -> Int { return 1 }
//~ error[fn-overload-return:duplicate-fn]
fn same(l: Either.Left Int) [] -> Int { return 2 }

//--- a_hole_fn_in_an_effect_member
type Either<A, B> = Left A | Right B

effect Spend {
    fn spend(l: Either.Left Int) -> Int => l
}

//--- a_function_value_of_a_hole_fn
type Either<A, B> = Left A | Right B

fn spend(l: Either.Left Int) [] -> Int { return 1 }

fn viewed(e: Either<Int, Str>) [] -> Int => !e {
    let g = spend
    if e is Left {
        return g(e)
    }
    return 0
}
