// [union-tag-scope] A tag is a name in scope wherever its union is; a bare use
// of one tag two unions declare is ambiguous, and a type of the tag's name
// wins. A use of a declared union's tag waits for N3 (`union-decl:not-yet`).

//--- a_tag_of_one_union_is_found_bare
type Wait = Timeout | Done

fn main() -> None {
    //~ error[union-decl:not-yet]
    let _t = Timeout
}

//--- a_tag_two_unions_declare_is_ambiguous_bare
type FromNet = Timeout | Refused
type FromDisk = Timeout | Missing

fn main() -> None {
    //~ error[union-tag-scope:ambiguous]
    let _t = Timeout
    //~ error[union-decl:not-yet]
    let _r = Refused
}

//--- a_payload_tag_is_found_bare
type Either<T, E> = Left T | Right E

fn main() -> None {
    //~ error[union-decl:not-yet]
    let _l = Left 3
}

//--- a_user_declaration_of_a_prelude_name_shadows_it
// [union-tag-scope] U17: `Ok` is std's provenance qualifier; this module's
// union declares the tag `Ok`.
type Mine<T, E> = Ok T | ?Err E

fn main() -> None {
    //~ error[union-decl:not-yet]
    let _v = Ok 3
}

//--- a_type_of_the_tags_name_wins_over_the_tag
struct Hold {
    n: Int
}
type Parked = Hold Int | Gone

fn main() -> None {
    let _h = Hold { n: 1 }
}

//--- the_leading_dot_waits_for_n3
type Mine<T, E> = Ok T | ?Err E

fn main() -> None {
    //~ error[tag-leading-dot:not-yet]
    let _v = .Ok 3
}

//--- the_arms_of_an_old_declaration_are_not_tags
// A declaration with no tag of its own, `?` arm or row keeps `Ok` and `Err` claims.
type Old1 = Ok Int | Err Str
type Old2 = Ok Str | Err Int

fn main() -> None {
    //~ error[tag-application:not-a-tag]
    let _v = Ok 3
}
