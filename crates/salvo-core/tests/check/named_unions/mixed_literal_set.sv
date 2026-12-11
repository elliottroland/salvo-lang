// [union-set] A literal beside another type is refused (N17b-3 S4b, Q54).

//--- a_literal_beside_another_type_is_refused
//~ error[union-set:none]
fn f(x: "a" | Int) [] -> None {}

type Found = Int | "missing"

fn g(x: Found) [] -> None {}

//--- a_set_of_literals_alone_is_fine
fn h(x: "a" | "b") [] -> None {}

//--- a_none_a_variable_and_a_named_union_are_not_this_rule
type Num = Int | Long

fn a(x: "a" | None) [] -> None {}

fn b(x: "a" | Num) [] -> None {}

//~ error[union-set:untagged-variable]
fn c<T>(x: T | "a") [] -> None {}

//~ error[union-set:none]
fn d(x: "a" | Int | None) [] -> None {}
