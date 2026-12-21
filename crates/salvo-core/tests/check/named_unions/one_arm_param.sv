// [union-subset-arguments] A one-arm subset in a parameter's type names every argument of its
// union, written or a generic the fn declares (`Either<Lines, B>.Left`); the generic is inferred
// at each call from the argument. Two overloads on `Either<Lines, B>.Left` and
// `Either<A, Lines>.Right` are distinct, and a call picks one by its argument's tag. A type
// argument left open (`Either.Left Lines`) is refused wherever it is written.

//--- a_generic_argument_is_inferred_from_the_argument
type Either<A, B> = Left A | Right B
struct Lines { n: Int }

//~ error[union-arm-reading:payload-read]
fn Either.spend<B>(l: Either<Lines, B>.Left) [] -> Int { return l.n }
//~ error[union-arm-reading:payload-read]
fn Lines.spend<A>(l: Either<A, Lines>.Right) [] -> Int { return l.n + 1 }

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

//--- an_argument_that_binds_nothing_is_refused
type Either<A, B> = Left A | Right B
struct Lines { n: Int }

//~ error[union-arm-reading:payload-read]
fn spend<B>(l: Either<Lines, B>.Left) [] -> Int { return l.n }

fn a_plain_value(l: Lines) [] -> Int => !l {
    //~ error[call-resolve:no-overload]
    return spend(l)
}

//--- a_generic_argument_in_a_container_is_the_fns_too
type Either<A, B> = Left A | Right B

fn count<B>(xs: List<Either<Int, B>.Left>) [] -> Int => xs { return 0 }

fn read(xs: List<Either<Int, Str>>) [] -> Int => xs {
    return 0
}

//--- an_open_argument_in_a_parameter_is_refused
type Either<A, B> = Left A | Right B

//~ error[union-subset:open-argument]
fn spend(l: Either.Left Int) [] -> Int { return 1 }

//--- an_open_argument_in_a_return_type_is_refused
type Either<A, B> = Left A | Right B

//~ error[union-subset:open-argument]
fn make() [] -> Either.Left Int {
    return Either.Left 3
}

//--- an_open_argument_of_a_set_of_several_arms_is_refused
type Tri<A, B, C> = X A | Y B | Z C

//~ error[union-subset:open-argument]
fn many(t: X Int | Y Str) [] -> Int { return 1 }

//--- an_open_argument_in_a_field_is_refused
type Either<A, B> = Left A | Right B

struct Holder {
    //~ error[union-subset:open-argument]
    e: Either.Left Int
}

//--- identical_signatures_are_duplicates
type Either<A, B> = Left A | Right B

fn same<B>(l: Either<Int, B>.Left) [] -> Int { return 1 }
//~ error[fn-overload-return:duplicate-fn]
fn same<B>(l: Either<Int, B>.Left) [] -> Int { return 2 }

//--- a_generic_fn_in_an_effect_member
type Either<A, B> = Left A | Right B

effect Spend {
    fn spend<B>(l: Either<Int, B>.Left) -> Int => l
}

//--- a_function_value_of_a_generic_fn
type Either<A, B> = Left A | Right B

fn spend<B>(l: Either<Int, B>.Left) [] -> Int { return 1 }

fn viewed(e: Either<Int, Str>) [] -> Int => !e {
    let g = spend
    if e is Left {
        return g(e)
    }
    return 0
}
