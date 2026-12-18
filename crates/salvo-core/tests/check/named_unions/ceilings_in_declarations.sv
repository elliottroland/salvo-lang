// [union-set] A written set is resolved where a declaration writes it, used
// or not: a struct's field, an actor message, an alias target.

//--- an_unused_struct_field_with_no_union
struct P {
    n: Int
}
struct Holder {
    //~ error[union-set:none]
    q: P | Bool
}

//--- an_unused_struct_field_with_several_unions
type Wide = Int | Str | Bool
type Same = Int | Str

struct Holder {
    //~ error[union-set:ambiguous]
    q: Int | Str
}
