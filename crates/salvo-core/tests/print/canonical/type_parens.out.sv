// A prefix qualifier binds tighter than `?` and `|`, so none of these needs
// parentheses: `(NonEmpty List<Int>)?`, `(Mut Str)?`, `(Mut Str) | Int`; an
// optional projection is bracketed, `(T in xs)?`; an array's element is
// bracketed, `Array<Q T>`.
platform fn qualified(a: NonEmpty List<Int>?, b: Mut Str?, c: Array<Q T>, d: Mut Str | Int) -> (T in xs)? => xs

platform fn nested(
    a: Mut NonEmpty List<T>?,
    b: (Mut T in c)?,
    c: Array<Heap<T>(?cmp) Mut List<T>>,
    d: Array<T?>
) -> None

// Written parentheses are kept: here they change the reading.
platform fn grouped(a: NonEmpty (List<Int>?), b: (Mut Str)?) -> (T in xs)?

// The array's own qualifiers stand before `Array`, a `?` after it is the
// whole qualified array's, and a written pair keeps the other reading.
platform fn arrays(a: Mut Array<T>, b: Mut Array<T>?, c: Mut (Array<T>?), d: Array<T> in ?root) -> None

// A fn type after a qualifier needs none; under `?` and in a union it does.
platform fn fn_types(f: once () -> Q, g: once (t: T) [Console] -> None, h: (() -> Q)?, i: A | (() -> B) | C) -> None

platform fn fn_types_written(f: once (() -> Q), g: (once () -> Q)?) -> None

// A fn type is grouped in every arm of a union. First and in the middle the
// pair is written (without it the return type takes the arms after it) and
// kept, not doubled; last it parses bare and the pair is added, so `A | () ->
// B` does not read as `(A | ()) -> B`.
platform fn fn_arm_first(a: (() -> A) | B, b: (once (x: Int) -> A) | B) -> None

platform fn fn_arm_middle(a: A | ((x: Int) -> B) | C, b: A | (once () [Console] -> B) | C) -> None

platform fn fn_arm_last(a: A | (() -> B), b: A | B | ((x: Int) [Console] -> C), c: A | (once () -> B)) -> A | (() -> B)

// The same in a type argument, after a qualifier, inside a union under `?`
// and as an array's element, and in an effect's type argument; an arm
// `(() -> A)?` is a nullable, whose fn type is grouped once, for the `?`.
platform fn fn_arm_nested(
    a: List<A | (() -> B)>,
    b: Ok (A | (() -> B)),
    c: (A | (() -> B))?,
    d: Array<A | (() -> B)>,
    e: B | (() -> A)?,
    f: () [Throws<A | (() -> B)>] -> None
) -> None

// A spread's fn type is grouped too, before another arm, and a spread under `?`.
platform fn spreads(a: ...(() -> R) | B, b: (...T)?) -> None

// A qualifier is a space away from what it qualifies, so a tuple after one
// needs no pair of its own: `Ok (1, 2)` is a tuple of literal types, and
// `Ok(1, 2)`, touching, is `Ok` with two constants, qualifying the type after
// it. Written pairs are kept.
platform fn tuples(a: Ok (A, B), b: Ok ((A, B)), c: InRange(0, 5) (A, B)) -> None

platform fn literals(d: Ok (1, 2), e: Ok(1, 2) Int, f: Ok ((1, 2))) -> None

// A tuple of literal types stands before `in` as it is, and a qualifier
// still reads value arguments touching it; a fn type whose first parameter
// is a literal type stands after the space as it is.
platform fn value_args(a: (1, 2) in c, b: Ok (1) -> R, c: (A, B) in ?root, d: Heap<T>(?cmp) Mut List<T>) -> None

platform fn unions(a: Ok (Result<Str, Int>), b: List<Result<A, B>>, c: Map<Str, Int | Str>) -> Ok (A, B) | Failures E

type BOrOption = B | (() -> A)?
type IntOrStr = Int | Str
