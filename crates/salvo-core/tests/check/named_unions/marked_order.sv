// [union-marked-order] [arm-marked] `?|` separates a marked arm and every `?|` arm comes after
// all the `|` arms, so a union always has an arm a pick keeps. The first arm is never marked.

//--- a_marked_arm_after_the_unmarked_ones
type Held = Got Int ?| Gone

fn f(h: Held) [] -> Int {
    return h ?: 0
}

//--- a_marked_arm_before_an_unmarked_one_is_refused
//~ error[union-decl:marked-order]
type Mixed = A Int ?| B Str | C Bool

//--- a_second_marked_run_is_refused_once_per_bar
//~ error[union-decl:marked-order]
//~ error[union-decl:marked-order]
type Mixed = A Int ?| B Str | C Bool ?| D | E

//--- a_multi_line_declaration_continues_with_bars_and_marked_bars
type Wide = (
    A Int
    | B Str
    ?| C Bool
    ?| D
)

fn f(w: Wide) [] -> Int {
    let _kept = w ?: return 0
    //~ type[Wide.(A Int | B Str)]
    type?(_kept)
    return 1
}

//--- a_multi_line_declaration_keeps_the_order_rule
type Wide = (
    A Int
    //~ error[union-decl:marked-order]
    ?| B Str
    | C Bool
)

//--- a_pick_on_a_union_with_no_marked_arm_is_nothing_to_pick
fn f(n: Number) [] -> Int {
    //~ error[arm-marked:none]
    return n ?: 0
}

//--- a_pick_on_a_subset_of_only_marked_arms_is_nothing_to_keep
fn f(r: Result<Int, Str>) [] -> Int {
    if r is Err {
        //~ error[arm-marked:all]
        return r ?: 0
    }
    return 1
}

//--- an_optional_payload_is_not_a_separator
type Slot = Held Int? | Empty

fn f(s: Slot) [] -> Int {
    //~ error[arm-marked:none]
    return s ?: 0
}

//--- a_marked_arm_after_an_optional_payload
type Slot = Held Int? ?| Empty

fn f(s: Slot) [] -> Int {
    let n = s ?: return 0
    let v: Int? = n
    return v ?: 1
}

//--- a_bar_touching_the_question_mark_marks_the_next_arm
type Slot = Held Int?| Empty

fn f(s: Slot) [] -> Int {
    let n = s ?: return 0
    //~ type[Slot.Held Int]
    type?(n)
    return n
}

//--- a_first_arm_is_never_marked
//~ error[syntax-expected:identifier]
type Unit = ?None

//--- a_marked_arm_first_among_several_is_refused
//~ error[syntax-expected:identifier]
type Pair = ?A Int | B Str
