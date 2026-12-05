// [tag-ir] A tag is checked but not lowered yet: a program that declares one
// outside std is refused where it is emitted, once per declaration.

//--- a_declared_tag_is_refused
//~ refused[tag-ir:not-yet]
tag Good<T>

fn main() -> None {
    let _g = Good 3
}

//--- two_declared_tags_are_two_refusals
//~ refused[tag-ir:not-yet]
tag Good<T>
//~ refused[tag-ir:not-yet]
tag Timeout
