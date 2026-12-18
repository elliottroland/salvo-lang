//! [union-struct-arm] A struct-like arm is read by its own name, `JsonParseError.InvalidValue`, in
//! every message; the flat name of the struct its fields live in is never shown.

const SRC: &str = "type JsonParseError = UnexpectedEnd | InvalidValue { pos: Int, message: Str }

fn missing_field(e: JsonParseError) [] -> Int {
    if e is InvalidValue {
        return e.nope
    }
    return 0
}

fn missing_value() [] -> JsonParseError {
    return InvalidValue { pos: 1 }
}

fn wrong_type(e: JsonParseError.InvalidValue) [] -> Str {
    return e
}
";

#[test]
fn messages_name_the_arm_not_its_struct() {
    let messages = salvo_testkit::front::check_main(SRC).error_messages();
    assert!(messages.len() >= 3, "{messages:#?}");
    for m in &messages {
        assert!(!m.contains("JsonParseError_InvalidValue"), "the flat name leaked: {m}");
    }
    assert!(messages.iter().any(|m| m.contains("struct `JsonParseError.InvalidValue` has no field `nope`")), "{messages:#?}");
    assert!(messages.iter().any(|m| m.contains("missing field `message` in `JsonParseError.InvalidValue` literal")), "{messages:#?}");
    assert!(messages.iter().any(|m| m.contains("found `JsonParseError.InvalidValue`")), "{messages:#?}");
}
