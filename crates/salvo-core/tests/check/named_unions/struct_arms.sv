// [union-struct-arm] An arm declares its payload in place (`InvalidValue { pos: Int, message: Str }`):
// the fields are members of the arm type, read through a name narrowed to the arm and through a
// binder, never through the whole union.

//--- fields_are_read_through_the_arm_and_the_binder
type JsonParseError = UnexpectedEnd | InvalidValue { pos: Int, message: Str }

fn narrowed(e: JsonParseError) [] -> Int {
    if e is InvalidValue {
        return e.pos
    }
    return 0
}

fn on_param(e: JsonParseError.InvalidValue) [] -> Int {
    return e.pos
}

fn on_err(r: Result<Int, JsonParseError.InvalidValue>) [] -> Int {
    return when r {
        is Ok n { n }
        is Err bad { bad.pos }
    }
}

fn binder(e: JsonParseError) [] -> Int {
    return when e {
        is InvalidValue v { v.pos }
        is UnexpectedEnd { 0 }
    }
}

//--- no_field_through_the_whole_union
type JsonParseError = UnexpectedEnd | InvalidValue { pos: Int, message: Str }

fn whole(e: JsonParseError) [] -> Int {
    //~ error[struct-field-resolve:not-a-struct]
    return e.pos
}

//--- a_field_the_arm_does_not_have
type JsonParseError = UnexpectedEnd | InvalidValue { pos: Int, message: Str }

fn missing(e: JsonParseError) [] -> Int {
    if e is InvalidValue {
        //~ error[struct-field-resolve:no-field]
        return e.nope
    }
    return 0
}

//--- a_literal_names_every_field
type JsonParseError = UnexpectedEnd | InvalidValue { pos: Int, message: Str }

fn lacking() [] -> JsonParseError {
    //~ error[struct-defaults:missing-field]
    return InvalidValue { pos: 1 }
}

fn spelled() [] -> JsonParseError {
    return InvalidValue { pos: 1, message: "bad" }
}

//--- a_literal_with_no_expected_type_names_the_one_union_declaring_its_arm
type JsonParseError = UnexpectedEnd | InvalidValue { pos: Int, message: Str }

fn plain() [] -> Int {
    let g = InvalidValue { pos: 1, message: "" }
    let e: JsonParseError = g
    return when e {
        is InvalidValue v { v.pos }
        is UnexpectedEnd { 0 }
    }
}

//--- two_unions_declaring_one_arm_ask_for_the_union
type First = Stop | Bad { pos: Int }
type Second = Halt | Bad { pos: Int }

fn ambiguous() [] -> None {
    //~ error[union-tag-scope:ambiguous]
    let _g = Bad { pos: 1 }
}

fn by_type() [] -> First {
    return Bad { pos: 1 }
}

//--- a_duplicate_field
//~ error[union-struct-arm:duplicate-field]
type Dup = A | B { x: Int, x: Int }

//--- a_field_and_a_function_of_the_union_with_one_name
//~ error[union-struct-arm:field-fn-collision]
type G = A | Pos { pos: Int } {
    fn pos(g: G) -> Int {
        return 1
    }
}

//--- a_struct_named_like_the_arms_struct
struct Tree_Node { y: Int }
//~ error[mod-collision:duplicate]
type Tree = Leaf | Node { value: Int }

//--- an_empty_field_list_is_no_struct
type Done1 = Waiting | Done

fn unit() [] -> Done1 {
    //~ error[tag-unit:not-a-struct]
    return Done { }
}

//--- a_tagged_payload_arm_stays_unreadable_by_field_through_its_name
struct Rect { w: Int, h: Int }
type Shape = Circle Int | Plain Rect

fn read(s: Shape) [] -> Int {
    if s is Plain {
        //~ error[union-arm-reading:payload-read]
        return s.w
    }
    return 0
}

fn bound(s: Shape) [] -> Int {
    if s is Plain r {
        return r.w
    }
    return 0
}

//--- a_field_is_written_through_a_binder_of_a_mut_arm_only
type Shapes = Circle { r: Int } | Mut Rect { w: Int, h: Int }

fn widen(s: Shapes) [] -> None {
    when s {
        is Circle c {
            //~ error[proj-readonly:field-write]
            c.r = 1
        }
        is Rect r { r.w = r.w + 1 }
    }
}

fn through_the_name(s: Shapes) [] -> None {
    if s is Rect {
        //~ error[union-struct-arm:write-through-name]
        s.w = 4
    }
}

//--- derived_functions_cover_the_fields
type Token = Done | Word { text: Str, at: Int } : ToStr<self> by auto, Eq<self> by auto

fn show(t: Token) [] -> Str {
    return "${t}"
}

fn same(a: Token, b: Token) [] -> Bool {
    return a == b
}

fn narrowed(t: Token) [] -> Str {
    if t is Word {
        return "${t}${to_str(t)}"
    }
    return ""
}

//--- defaults_and_generics
type Page<T> = Empty | Full { items: List<T>, next: Int = 0 }

fn make() [] -> Page<Int> {
    return Full { items: List(1, 2) }
}

fn count<T>(p: Page<T>) [] -> Int {
    return when p {
        is Full f { size(f.items) + f.next }
        is Empty { 0 }
    }
}

//--- an_arm_typed_value_is_typed_as_the_arm
type JsonParseError = UnexpectedEnd | InvalidValue { pos: Int, message: Str }

fn typed() [] -> Int {
    let err = InvalidValue { pos: 3, message: "bad" }
    //~ type[JsonParseError.InvalidValue]
    type?(err)
    return err.pos
}

//--- a_field_and_a_function_of_the_arm_type_with_one_name
//~ error[union-struct-arm:field-fn-collision]
type H = A | Pos { pos: Int }

fn pos(h: H.Pos) -> Int {
    return 1
}

//--- a_marked_struct_arm
type Parsed = Done | Bad { at: Int } ?| Fine { text: Str }

fn read(p: Parsed) [] -> Int {
    return when p {
        is Done { 0 }
        is Bad b { b.at }
        is Fine f { size(f.text) }
    }
}

//--- mut_on_a_literal_of_an_arm_that_is_not_mut
type Shapes = Circle { r: Int } | Mut Rect { w: Int, h: Int }

fn bad() [] -> Shapes {
    //~ error[struct-mut:not-canbe-mut]
    return Mut Circle { r: 1 }
}

fn good() [] -> Shapes {
    return Mut Rect { w: 1, h: 2 }
}

//--- a_plain_tag_beside_a_struct_arm_is_reported_once
struct Rect { w: Int }
type First = Stop | Bad { pos: Int }
type Second = Halt | Bad Rect

fn ambiguous() [] -> None {
    //~ error[union-tag-scope:ambiguous]
    let _g = Bad { w: 1 }
}
