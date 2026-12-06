// The named-union syntax the checker does not build yet (NAMED_UNIONS_BUILD.md,
// package N1): each form parses, and each is refused by a transitional id that
// the package owning the form removes ([union-decl] [union-row]
// [literal-qualified] [tag-leading-dot]).

//--- a_marked_arm_is_not_built
//~ error[union-decl:not-yet]
type Outcome<T, E> = Ok T | ?Err E

//--- a_row_on_a_type_is_not_built
//~ error[union-decl:not-yet]
type Answer<T, ...E> = Ok T | Err T

//--- a_row_on_a_fn_is_not_built
//~ error[union-row:not-yet]
fn first<T, ...E>(x: T) -> T => !x {
    return x
}

//--- a_row_on_an_effect_is_not_built
//~ error[union-row:not-yet]
effect Raise<...M> {
    fn go() -> Int
}

//--- a_row_argument_is_not_built
//~ error[union-row:not-yet]
fn keep<T>(xs: List<...T>) -> Int {
    return 1
}

//--- a_qualified_literal_is_not_built
//~ error[literal-qualified:not-yet]
fn tell(m: Method."GET") -> Int {
    return 1
}

fn make() -> Int {
    //~ error[literal-qualified:not-yet]
    let _m = Method."GET"
    return 1
}

//--- a_leading_dot_tag_is_not_built
fn ok() -> Int {
    //~ error[tag-leading-dot:not-yet]
    let _t = .Ok 3
    return 1
}

//--- a_row_after_a_tag_is_not_built
//~ error[union-row:not-yet]
fn after<T>(x: Err ...T) -> Int {
    return 1
}
