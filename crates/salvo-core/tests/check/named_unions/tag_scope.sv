// [union-tag-scope] A tag is a name in scope wherever its union is; a bare use
// of one tag two unions declare is ambiguous, and a type of the tag's name
// wins.

//--- a_tag_of_one_union_is_found_bare
type Wait = Timeout | Done

fn main() -> None {
    let _t = Timeout
}

//--- a_tag_two_unions_declare_is_ambiguous_bare
type FromNet = Timeout | Refused
type FromDisk = Timeout | NoDisk

fn main() -> None {
    //~ error[union-tag-scope:ambiguous]
    let _t = Timeout
    let _r = Refused
}

//--- a_payload_tag_is_found_bare
type Either<T, E> = Left T | Right E

fn main() -> None {
    //~ error[union-tag-apply:no-expected]
    let _l = Left 3
}

//--- a_user_declaration_of_a_prelude_name_shadows_it
// [union-tag-scope] U17: `Ok` is std's provenance qualifier; this module's
// union declares the tag `Ok`.
type Mine<T, E> = Ok T ?| Err E

fn main() -> None {
    //~ error[union-tag-apply:no-expected]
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

//--- a_leading_dot_provenance_tag_waits
type Mine<T, E> = Ok T ?| Err E

fn main() -> None {
    //~ error[union-tag-apply:no-expected]
    let _v = .Ok 3
}

//--- the_arms_of_an_old_declaration_are_not_tags
// A declaration with no tag of its own, `?` arm or row keeps `Ok` and `Err` claims.
type Old1 = Result<Int, Str>
type Old2 = Result<Str, Int>

fn main() -> None {
    // `Ok` is std's `Result`'s tag: nothing here says which `Result`.
    //~ error[union-tag-apply:no-expected]
    let _v = Ok 3
}
