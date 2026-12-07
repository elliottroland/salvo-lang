// The named-union syntax the checker does not build yet (NAMED_UNIONS_BUILD.md):
// each form parses, and is refused by a transitional id that the package owning
// the form removes ([literal-qualified]). Rows are built ([union-row], `rows.sv`).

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
