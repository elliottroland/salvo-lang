//! [ir-union-tables] The IR's tables of named-union instances and free-union
//! member sets, as `salvo dump --phase generate-ir` prints them after the modules.

fn dump(src: &str) -> String {
    let program = salvo_testkit::front::clean_program("kt", &[("main.sv", src)]);
    let (text, errors) = salvo_testkit::front::dump_ir("kt", &program, false, None).expect("dump");
    assert!(errors.is_empty(), "{errors:?}");
    text
}

fn tables(text: &str) -> &str {
    text.find("\nunion ").map_or("", |i| &text[i..])
}

#[test]
fn a_declared_union_has_a_table_with_tags_and_payloads() {
    let text = dump("type Shape = Circle Int | Square Int\nexport fn area(s: Shape) -> Int { return 1 }\n");
    let t = tables(&text);
    assert!(t.contains("union Shape§main\n  0 Circle Int\n  1 Square Int"), "{t}");
    assert!(!t.contains("[positional-only]"), "{t}");
}

#[test]
fn an_instance_of_result_and_of_option_has_a_table() {
    let text = dump("export fn f(r: Result<Int, Str>, o: Int?) -> Int { return 1 }\n");
    let t = tables(&text);
    assert!(t.contains("union Result<Int, Str>\n  0 Ok Int\n  1 ?Err Str"), "{t}");
    assert!(t.contains("union Option<Int>\n  0 Some Int\n  1 ?None ()"), "{t}");
}

#[test]
fn a_union_under_mut_is_positional_only() {
    let text = dump("struct Circle canbe Mut { r: Int }\nstruct Square canbe Mut { w: Int }\ntype Shapes = Mut Circle | Mut Square\nexport fn f(s: Shapes) -> Int { return 1 }\n");
    let t = tables(&text);
    assert!(t.contains("[positional-only]"), "{t}");
}

#[test]
fn a_recursive_union_is_refused_with_a_diagnostic_not_tabled() {
    let errors = salvo_testkit::front::check(&[("main.sv", "type Expr = Num Int | Add (Expr, Expr)\nexport fn f(e: Expr) -> Int { return 1 }\n")]).errors();
    assert!(errors.iter().any(|d| d.contains("declared with a recursive payload")), "{errors:?}");
}

#[test]
fn a_union_only_ever_owned_is_not_positional_only() {
    let text = dump("type Shape = Circle Int | Square Int\nexport fn g(s: Shape) -> Int { return 1 }\n");
    assert!(!tables(&text).contains("positional-only"), "{text}");
}

#[test]
fn a_free_union_has_a_member_line() {
    let text = dump("struct A { x: Int }\nstruct B { y: Int }\nexport fn f(r: Result<Int, A | B>) -> Int { return 1 }\n");
    assert!(tables(&text).contains("free A | B"), "{text}");
}
