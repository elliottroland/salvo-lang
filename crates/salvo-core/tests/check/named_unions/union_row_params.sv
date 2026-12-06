// [union-row] R2: a row parameter is the last parameter of a declaration, and
// a declaration has at most one; only a `type`, an `effect` and a `fn` take one.

//--- a_row_parameter_before_another
//~ error[union-row:param-position]
//~ error[union-decl:not-yet]
type Lead<...E, T> = Ok T

//--- two_row_parameters
//~ error[union-row:param-position]
//~ error[union-decl:not-yet]
type Pair<T, ...E, ...F> = Ok T

//--- a_row_on_a_struct
//~ error[union-row:param-misplaced]
struct Holder<T, ...E> {
    value: T
}

//--- a_marked_arm_outside_a_declaration
//~ error[union-decl:marked-outside]
fn pick(x: ?Int) -> Int {
    return 1
}
