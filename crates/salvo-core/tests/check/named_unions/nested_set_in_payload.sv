// [union-decl] [union-tag-apply] A declaration's payload may be a written set: it reads as the
// subset of the declaration that holds it, whichever order the declarations are written in.

//--- a_payload_set_is_the_held_subset
type Key = Int | Str
type Wrapped = Boxed (Int | Str) | Plain Bool

fn boxed() -> Wrapped {
    return Boxed 5
}

fn boxed_text() -> Wrapped {
    return Boxed "five"
}

fn plain() -> Wrapped {
    return Plain true
}

fn wrong() -> Wrapped {
    // The refused value is reported once for the tag and once for each union it is tried against.
    //~ error[fn-syntax:return-mismatch]
    //~ error[type-union:no-arm]
    //~ error[type-union:no-arm]
    return Boxed 1.5
}

fn read(w: Wrapped) -> Int {
    return when w {
        is Boxed { 1 }
        is Plain { 2 }
    }
}

//--- a_payload_set_inside_a_container_is_the_held_subset
type Key = Int | Str
type Many = Several List<Int | Str> | Maybe (Int | Str)? | Plain Bool

fn several() -> Many {
    return Several List<Key>(1, "b")
}

fn maybe() -> Many {
    return Maybe None
}

fn plain() -> Many {
    return Plain false
}

//--- a_payload_set_without_a_declaration_to_hold_it
//~ error[union-set:none]
type Wrapped = Boxed (Int | Str) | Plain Bool

fn boxed() -> Wrapped {
    return Boxed 5
}

fn read(w: Wrapped) -> Int {
    return when w {
        is Boxed { 1 }
        is Plain { 2 }
    }
}
