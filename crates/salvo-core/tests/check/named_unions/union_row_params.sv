// [union-row] R2: a row parameter is the last parameter of a declaration, and
// a declaration has at most one; only a `type`, an `effect` and a `fn` take one.

//--- a_row_parameter_before_another
//~ error[union-row:param-position]
type Lead<...E, T> = Ok T

//--- two_row_parameters
//~ error[union-row:param-position]
type Pair<T, ...E, ...F> = Ok T

//--- a_row_on_a_struct
//~ error[union-row:param-misplaced]
struct Holder<T, ...E> {
    value: T
}

//--- a_prefix_question_mark_is_no_marked_arm
//~ error[syntax-expected:identifier]
fn pick(x: ?Int) -> Int {
    return 1
}
