// The named-union syntax the checker does not build yet (NAMED_UNIONS_BUILD.md,
// package N1; N2b accepts the declarations): each form parses, and each is
// refused by a transitional id that the package owning the form removes ([union-decl] [union-row]
// [literal-qualified] [tag-leading-dot]).

//--- a_marked_arm_declares_and_its_use_waits
// [union-decl] The declaration is accepted (N2b); a use of it waits for N3.
type Outcome<T, E> = Ok T | ?Err E

//~ error[union-decl:not-yet]
fn consume(x: Outcome<Int, Str>) -> Int {
    return 1
}

//--- a_row_on_a_type_declares_and_its_use_waits
type Answer<T, ...E> = Ok T | Err T

//~ error[union-decl:not-yet]
fn consume(x: Answer<Int, Str>) -> Int {
    return 1
}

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

//--- a_declared_union_in_another_declarations_payload_is_a_use
type Inner = Mark Int | ?Gone

//~ error[union-decl:not-yet]
type Outer = Wrap Inner | Int
