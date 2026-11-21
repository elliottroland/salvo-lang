// [str-slice] [proj-consume] [proj-local] `substr` answers a slice of its
// string: a read-only projection `proj(s) Str`, optional or total. It is
// read like any `Str`, it never silently becomes an owned string (`copy`
// makes one), and a change to the variable holding its root ends it.

//--- substr_answers_a_slice_of_its_string
fn main() -> None {
    let text = "value: false"
    let word = substr(text, 7, 12)
    //~ type[proj(text) Str?]
    type?(word)
    let _same = word == "false"
    let sp = Span { start: 0, end: 5 }
    if sp is SpanOf(text) {
        let head = substr(text, sp)
        //~ type[proj(text) Str]
        type?(head)
        let _n = size(head)
    }
}

//--- a_slice_is_not_an_owned_string
fn owned_word(s: Str) -> Str? {
    //~ error[proj-consume:moved]
    return substr(s, 0, 1)
}

fn kept_word(s: Str) -> proj(s) Str? {
    return substr(s, 0, 1)
}

fn copied_word(s: Str) -> Str? {
    return copy(substr(s, 0, 1))
}

fn main() -> None {
    let text = "salvo"
    //~ error[proj-local:owned-annotation]
    let _a: Str? = substr(text, 0, 2)
    let b: Str? = copy(substr(text, 0, 2))
    //~ type[Str?]
    type?(b)
    let _again = b
    let _c = kept_word(text)
    let _d = copied_word(text)
    let _e = owned_word(text)
}

//--- reassigning_the_root_ends_its_slices
fn main() -> None {
    let text = "salvo"
    let part = substr(text, 0, 2)
    text = "other"
    //~ error[fate-poison:shared-root]
    let _p = part == "sa"
}
