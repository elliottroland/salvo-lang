// [col-nonempty] std's generic `NonEmpty`: one `qualifies`, its `size` the
// subject's own.

//--- the_generic_claim_is_tested_at_the_subjects_size
// The test binds `T` from the subject, so each call passes that type's `size`
// — the list's for a list, the string's for a string — and a `Mut Str`
// subject is dropped to a `String` for it, since `Mut Str` is a
// `StringBuilder` here.
export fn main() [use] -> None {
    use StdConsole
    let xs = List<Int>()
    //~ emits: salvo.std.core.nonempty.NonEmpty_qualifies_(xs, { __a0_ -> salvo.std.core.list.sizePlatform_(__a0_) })
    if xs is NonEmpty {
        println("list")
    }
    let s = Mut Str()
    s.append("a")
    //~ emits: salvo.std.core.nonempty.NonEmpty_qualifies_(s.toString(), { __a0_ -> salvo.std.core.string.sizePlatform_(__a0_) })
    if s is NonEmpty {
        println("str")
    }
}
