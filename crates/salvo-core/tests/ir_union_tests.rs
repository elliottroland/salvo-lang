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

/// [union-recursive] A union that holds itself is tabled, marked recursive.
#[test]
fn a_recursive_union_is_tabled_as_recursive() {
    let text = dump("type Expr = Num Int | Add (Expr, Expr)\nexport fn f(e: Expr) -> Int { return 1 }\n");
    assert!(tables(&text).contains("[recursive]"), "{text}");
}

/// [union-recursive] A name narrowed past an exit to an arm that holds its own union is refused:
/// read in place it would be the whole value.
#[test]
fn an_exit_narrowing_to_an_arm_of_the_union_itself_is_refused() {
    let src = "type Expr = Num Int | Neg Expr | Pos Expr\nexport fn f(e: Expr) -> Int {\n    if e !is Neg {\n        return 0\n    }\n    return 1 + f(e :: -Neg)\n}\n";
    let program = salvo_testkit::front::clean_program("kt", &[("main.sv", src)]);
    let errors = salvo_testkit::front::build_ir("kt", &program).err().unwrap_or_default();
    assert!(errors.iter().any(|e| e.contains("holds its own union")), "{errors:?}");
}

/// [union-recursive] A field narrowed to an arm that holds its own union is
/// `union-recursive:narrow-place`, read whole and through `:: -Neg` alike; a binding is the way.
#[test]
fn a_narrowed_recursive_field_is_refused_and_a_binding_is_not() {
    let refused = "type Expr = Lit Int | Neg Expr\nstruct Box { e: Expr }\nexport fn f() -> Int {\n    let b = Box { e: Neg(Lit(1)) }\n    if b.e is Neg {\n        let _w = b.e\n        let _c = b.e :: -Neg\n    }\n    return 0\n}\n";
    let program = salvo_testkit::front::clean_program("kt", &[("main.sv", refused)]);
    let errors = salvo_testkit::front::build_ir("kt", &program).err().unwrap_or_default();
    assert_eq!(errors.iter().filter(|e| e.contains("`b.e` is narrowed here to an arm that holds its own union")).count(), 2, "{errors:?}");
    let bound = "type Expr = Lit Int | Neg Expr\nstruct Box { e: Expr }\nexport fn d(e: Expr) -> Int {\n    return when e {\n        is Lit { 0 }\n        is Neg child { 1 + d(child) }\n    }\n}\nexport fn f() -> Int {\n    let b = Box { e: Neg(Lit(1)) }\n    return when e = b.e {\n        is Neg child { d(child) }\n        is Lit { 0 }\n    }\n}\n";
    let program = salvo_testkit::front::clean_program("kt", &[("main.sv", bound)]);
    assert!(salvo_testkit::front::build_ir("kt", &program).is_ok());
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

/// [ir-union-instance] The type of the first parameter of `name` in the IR a backend is handed.
fn param_ty(src: &str, name: &str) -> salvo_core::types::Ty {
    let program = salvo_testkit::front::clean_program("kt", &[("main.sv", src)]);
    let ir = salvo_testkit::front::build_ir("kt", &program).expect("ir");
    for m in &ir.modules {
        for d in &m.decls {
            if let salvo_core::ir::Decl::Fn(f) = d {
                if f.name == name {
                    return f.params[0].ty.clone();
                }
            }
        }
    }
    panic!("no fn {name}");
}

/// [ir-union-instance]
#[test]
fn a_declared_union_and_the_written_set_of_its_arms_are_one_instance() {
    let src = "export fn f(n: Number) -> Int { return 1 }\nexport fn g(n: Int | Long | Double | Float) -> Int { return 1 }\n";
    let (f, g) = (param_ty(src, "f"), param_ty(src, "g"));
    assert!(f.instance().is_some_and(|(k, a)| k.contains("Number") && a.is_empty()), "{f:?}");
    assert!(f.same_instance(&g), "{f:?} {g:?}");
}

/// [ir-union-instance]
#[test]
fn an_instance_is_its_positional_union_to_equality_and_printing() {
    let src = "type Num = Int | Long\nexport fn f(n: Num) -> Int { return 1 }\n";
    let f = param_ty(src, "f");
    let positional = f.expand_instances();
    assert!(positional.instance().is_none());
    assert_eq!(f, positional);
    assert_eq!(f.to_string(), positional.to_string());
    assert_eq!(positional.to_string(), "Int | Long");
}

/// [ir-union-instance]
#[test]
fn a_generic_instance_carries_its_erased_arguments() {
    let f = param_ty("export fn f(r: Result<Int, Str>) -> Int { return 1 }\n", "f");
    let (key, args) = f.instance().expect("instance");
    assert!(key.starts_with("Result"), "{key}");
    assert_eq!(args.iter().map(|a| a.to_string()).collect::<Vec<_>>(), ["Int", "Str"]);
}

/// [ir-union-instance]
#[test]
fn an_option_and_a_free_union_member_keep_their_forms() {
    let f = param_ty("export fn f(o: Int?) -> Int { return 1 }\n", "f");
    assert!(f.instance().is_none(), "{f:?}");
    let g = param_ty("struct A { x: Int }\nstruct B { y: Int }\nexport fn g(r: Result<Int, A | B>) -> Int { return 1 }\n", "g");
    let (_, args) = g.instance().expect("instance");
    assert!(args[1].instance().is_some_and(|(k, members)| k.is_empty() && members.len() == 2), "{args:?}");
}

/// [ir-union-instance] Expansion reaches an instance at any depth; an instance hashes and
/// compares as its view; a mapper over sets keeps the instance.
#[test]
fn expansion_reaches_nested_instances_and_hashing_is_the_views() {
    use salvo_core::types::Ty;
    use std::hash::{Hash, Hasher};
    let f = param_ty("export fn f(n: Number) -> Int { return 1 }\n", "f");
    let nested = Ty::Array(Box::new(Ty::Fn { params: vec![Ty::named_plain("List", vec![f.clone()])], ret: Box::new(f.clone()), contract: None, effects: Vec::new() }));
    let flat = nested.expand_instances();
    assert!(!format!("{flat:?}").contains("Inst"), "{flat:?}");
    assert_eq!(nested, flat);
    let hash = |t: &Ty| {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        t.hash(&mut h);
        h.finish()
    };
    assert_eq!(hash(&f), hash(&f.expand_instances()));
    let mapped = f.map_set(|a| a.clone()).expect("an instance maps like a set");
    assert!(mapped.same_instance(&f));
    let rebuilt = f.rebuild_set(|a| a.clone()).expect("an instance rebuilds like a set");
    assert!(rebuilt.same_instance(&f));
}

/// [ir-union-instance] A one-arm subset is its payload: when that payload is a named
/// union, the type is the payload's instance, not one wrapped in the outer union's.
#[test]
fn a_one_arm_subset_over_a_named_union_is_the_payloads_instance() {
    let src = "type AB = Int | Long\ntype Outer = Wrap AB | Str\nexport fn f(w: Outer.Wrap) -> Int { return 1 }\n";
    let f = param_ty(src, "f");
    let (key, _) = f.instance().expect("instance");
    assert!(key.starts_with("AB"), "{f:?}");
    let salvo_core::types::Ty::Inst { view, .. } = f.strip_quals() else { panic!("{f:?}") };
    assert!(view.instance().is_none(), "{f:?}");
}

/// [ir-union-instance] What a backend is handed after `expand_instances` holds no instance,
/// in its declarations or its tables.
#[test]
fn an_expanded_program_holds_no_instance() {
    let program = salvo_testkit::front::clean_program("kt", &[("main.sv", "type AB = Int | Long\ntype Outer = Wrap AB | Str\nexport fn f(o: Outer, r: Result<AB, Str>) -> Int { return 1 }\n")]);
    let mut ir = salvo_testkit::front::build_ir("kt", &program).expect("ir");
    salvo_core::ir::walk::expand_instances(&mut ir);
    let mut seen = Vec::new();
    for m in &mut ir.modules {
        for d in &mut m.decls {
            salvo_core::ir::walk::decl_tys_mut(d, &mut |t| seen.push(format!("{t:?}")));
        }
    }
    for u in &ir.unions.unions {
        seen.push(format!("{:?} {:?}", u.args, u.arms));
    }
    assert!(!seen.is_empty());
    assert!(seen.iter().all(|t| !t.contains("Inst {")), "{seen:?}");
}
