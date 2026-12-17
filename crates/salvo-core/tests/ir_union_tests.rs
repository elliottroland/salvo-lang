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

/// [union-recursive] [union-arm-reading] A field narrowed to an arm that holds its own union is
/// that arm, held as its union: read whole it is the arm's value, and `:: -Neg` reads its child
/// through an unwrap. A binding names the child too.
#[test]
fn a_narrowed_recursive_field_is_the_arm_and_its_child_an_unwrap() {
    let read = "type Expr = Lit Int | Neg Expr\nstruct Holder { e: Expr }\nexport fn f() -> Int {\n    let b = Holder { e: Neg(Lit(1)) }\n    if b.e is Neg {\n        let _w: Expr = b.e\n    }\n    return 0\n}\n";
    let text = dump(read);
    assert!(text.contains("let _w: Int | Expr@main = read b.e"), "{text}");
    let bound = "type Expr = Lit Int | Neg Expr\nstruct Holder { e: Expr }\nexport fn d(e: Expr) -> Int {\n    return when e {\n        is Lit { 0 }\n        is Neg child { 1 + d(child) }\n    }\n}\nexport fn f() -> Int {\n    let b = Holder { e: Neg(Lit(1)) }\n    return when e = b.e {\n        is Neg child { d(child) }\n        is Lit { 0 }\n    }\n}\n";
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

/// [union-set] [ir-union-tables] A written union of tagged arms that erase alike (a claim on each
/// payload) is a free set of its arms in the tables, with each tag kept as the mark of its arm.
#[test]
fn a_written_union_of_claimed_tagged_arms_is_a_free_set() {
    let src = "type Which = ByA Int | ByB Int\nstruct Cursor(r) {\n    str: Str in r\n    pos: Idx(str) Int\n}\nexport fn f(a: Cursor(?r), b: Cursor(?r2), x: ByA Idx(a.str) Int | ByB Idx(b.str) Int) [] -> Int => a, b, x {\n    return 1\n}\n";
    let text = dump(src);
    assert!(tables(&text).contains("set ByA Int | ByB Int"), "{text}");
}

/// [option-arms] [ir-union-instance] Several arms of an optional named instance, kept past `None`,
/// narrow to the instance in its ceiling's runtime form, which keeps its key (a bare `Bool | Null`
/// would lose the subset's union).
#[test]
fn a_kept_subset_of_an_optional_instance_keeps_its_key() {
    let src = "type Json = Array List<Json> | Str | Bool | Null\nexport fn f(o: Json.(Bool | Null)?) -> Str {\n    let v = o ?: return \"none\"\n    return when v {\n        is Bool { \"b\" }\n        is Null { \"n\" }\n    }\n}\n";
    let text = dump(src);
    assert!(!text.contains(": Bool | Null = o"), "{text}");
    // The narrowed local is the instance, which a union of the same two arms is converted from.
    let into_free = "type Json = Array List<Json> | Str | Bool | Null\nfn show(j: Json.(Bool | Null)) -> Str {\n    return when j {\n        is Bool { \"b\" }\n        is Null { \"n\" }\n    }\n}\nexport fn f(o: Json.(Bool | Null)?) -> Str {\n    let v = o ?: return \"none\"\n    return show(v)\n}\n";
    let text = dump(into_free);
    assert!(!text.contains(": Bool | Null = o"), "{text}");
    assert!(text.contains("call show@main("), "{text}");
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

/// [option-arms] An optional of no instance stays an `Option` in the IR: it reads as the flat
/// `X | None`, erasing it again gives it back, and `Int??` keeps its two levels.
#[test]
fn a_non_instance_optional_is_the_option_subset() {
    use salvo_core::types::{Ty, UnionForm};
    let o = param_ty("export fn f(o: Int?) -> Int { return 1 }\n", "f");
    assert!(o.is_bare_option() && o.instance().is_none(), "{o:?}");
    assert_eq!(o.union_arms().map(<[Ty]>::len), Some(2), "{o:?}");
    assert!(matches!(o.flat_union_form(), UnionForm::Arms(xs) if xs.len() == 2 && xs[1].is_none_ty()), "{o:?}");
    let t = param_ty("export fn f<T>(o: T?) -> Int { return 1 }\n", "f");
    assert!(t.is_bare_option() && matches!(t.option_payload(), Some(Ty::Var(_))), "{t:?}");
    let pair = param_ty("export fn f(o: (Str, Str)?) -> Int { return 1 }\n", "f");
    assert!(pair.is_bare_option() && matches!(pair.option_payload(), Some(Ty::Tuple(_))), "{pair:?}");
    let nested = Ty::optional(Ty::optional(Ty::named("Int")));
    assert!(nested.option_payload().is_some_and(Ty::is_bare_option), "{nested:?}");
    assert_eq!(nested.flat_view().union_arms().map(|a| a.iter().filter(|x| x.is_none_ty()).count()), Some(1), "{nested:?}");
    let rebuilt = salvo_core::ir::unions::map_optional(&nested, |p| p.clone()).expect("an optional");
    assert_eq!(rebuilt, nested);
}

/// [option-arms] The optionals the IR carries for fn signatures are `Option`s, never the flat `X |
/// None` union: the signature of a plain optional, a list of optionals and a tuple's optional.
#[test]
fn no_flat_optional_reaches_a_signature() {
    use salvo_core::types::Ty;
    fn flat(t: &Ty, out: &mut Vec<String>) {
        if t.set_arms().is_some_and(|xs| xs.iter().any(Ty::is_none_ty)) {
            out.push(format!("{t:?}"));
        }
        match t {
            Ty::Tuple(xs) => xs.iter().for_each(|x| flat(x, out)),
            Ty::Named { args, .. } => args.iter().for_each(|x| flat(x, out)),
            Ty::Qualified { base, .. } | Ty::Array(base) => flat(base, out),
            Ty::Inst { args, .. } => args.iter().for_each(|x| flat(x, out)),
            Ty::Subset { ceiling, .. } => ceiling.args.iter().for_each(|x| flat(x, out)),
            Ty::Fn { params, ret, .. } => {
                params.iter().for_each(|x| flat(x, out));
                flat(ret, out);
            }
            _ => {}
        }
    }
    let src = "struct S { o: Int? }\ntype Num = Int | Str\nexport fn f(a: Int?, b: List<Str?>, c: (Str, Str)?, d: Num?, s: S, g: (x: Int?) -> Str?) -> Int? { return None }\n";
    let program = salvo_testkit::front::clean_program("kt", &[("main.sv", src)]);
    let ir = salvo_testkit::front::build_ir("kt", &program).expect("ir");
    let mut found = Vec::new();
    for m in &ir.modules {
        for d in &m.decls {
            if let salvo_core::ir::Decl::Fn(f) = d {
                f.params.iter().for_each(|p| flat(&p.ty, &mut found));
                flat(&f.ret, &mut found);
            }
        }
    }
    assert!(found.is_empty(), "{found:?}");
}

/// [option-arms] The walkers over IR types keep an optional an `Option`: expansion reaches an instance in
/// its payload, and a payload that rebuilt into a union stays
/// one arm beside `None`.
#[test]
fn the_ir_walkers_rebuild_an_optional_as_an_option() {
    use salvo_core::types::Ty;
    let inst = Ty::inst("Shape", Vec::new(), Ty::anon_union(vec![Ty::named("Int"), Ty::named("Str")]));
    let list = Ty::Named { name: "List".into(), roots: Vec::new(), args: vec![inst.clone()] };
    let opt = Ty::optional(list.clone());
    let expanded = salvo_core::types::expand_instances(&opt);
    assert!(expanded.is_bare_option(), "{expanded:?}");
    assert!(matches!(expanded.option_payload(), Some(Ty::Named { args, .. }) if args[0].is_anon_set()), "{expanded:?}");
    let spanned = salvo_core::ir::unions::map_optional(&Ty::optional(Ty::Var("T".into())), |_| Ty::anon_union(vec![Ty::named("Int"), Ty::named("Str")])).expect("an optional");
    assert!(spanned.set_arms().is_some_and(|xs| xs.len() == 2 && xs[0].is_anon_set()), "{spanned:?}");
}

/// [option-arms] The IR optional erases to itself, and `map_optional` rebuilds it over its payload.
#[test]
fn erasing_an_erased_optional_is_idempotent() {
    use salvo_core::types::Ty;
    let o = param_ty("export fn f(o: Int?) -> Int { return 1 }\n", "f");
    assert_eq!(salvo_core::ir::build::erase(&o), o);
    let again = salvo_core::ir::unions::map_optional(&o, |p| Ty::named(if matches!(p, Ty::Named { name, .. } if name == "Int") { "Long" } else { "Int" })).expect("an optional");
    assert!(again.is_bare_option() && again.option_payload().is_some_and(|p| matches!(p, Ty::Named { name, .. } if name == "Long")), "{again:?}");
    assert!(salvo_core::ir::unions::map_optional(&Ty::named("Int"), |p| p.clone()).is_none());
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
    assert!(!names_instance(&flat), "{flat:?}");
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

/// [ir-union-instance] [union-arm-reading] A one-arm subset is its ceiling's instance, also when
/// the arm's payload is a named union: the payload's instance sits inside it as an arm.
#[test]
fn a_one_arm_subset_over_a_named_union_is_its_ceilings_instance() {
    let src = "type AB = Int | Long\ntype Outer = Wrap AB | Str\nexport fn f(w: Outer.Wrap) -> Int { return 1 }\n";
    let f = param_ty(src, "f");
    let (key, _) = f.instance().expect("instance");
    assert!(key.starts_with("Outer"), "{f:?}");
    let salvo_core::types::Ty::Inst { view, .. } = f.strip_quals() else { panic!("{f:?}") };
    let arms = view.union_arms().expect("a union");
    assert!(arms[0].instance().is_some_and(|(k, _)| k.starts_with("AB")), "{f:?}");
}

/// [ir-union-instance] What a backend is handed after `expand_instances` holds no instance,
/// in its declarations or its tables: only anonymous sets of arms.
#[test]
fn an_expanded_program_holds_no_instance() {
    let program = salvo_testkit::front::clean_program("kt", &[("main.sv", "type AB = Int | Long\ntype Outer = Wrap AB | Str\nexport fn f(o: Outer, r: Result<AB, Str>) -> Int { return 1 }\n")]);
    let mut ir = salvo_testkit::front::build_ir("kt", &program).expect("ir");
    salvo_core::ir::walk::expand_instances(&mut ir);
    let mut seen: Vec<salvo_core::types::Ty> = Vec::new();
    for m in &mut ir.modules {
        for d in &mut m.decls {
            salvo_core::ir::walk::decl_tys_mut(d, &mut |t| seen.push(t.clone()));
        }
    }
    for u in &ir.unions.unions {
        seen.extend(u.args.iter().cloned());
        seen.extend(u.arms.iter().map(|a| a.payload.clone()));
    }
    assert!(!seen.is_empty());
    // An anonymous set is no instance: it names no declaration.
    assert!(seen.iter().all(|t| !names_instance(t)), "{seen:?}");
}

/// The `main` module's IR lines holding `needle`.
fn lines_with<'a>(text: &'a str, needle: &str) -> Vec<&'a str> {
    text.lines().filter(|l| l.contains(needle)).map(str::trim).collect()
}

/// [union-arm-reading] A payload entering a parameter of one arm is wrapped.
#[test]
fn a_wrap_shows_in_the_dump() {
    let text = dump("type Number = Int | Long\nfn wants(n: Number.Int) -> Int { return 1 }\nexport fn f() -> Int { return wants(3) }\n");
    assert!(text.contains("call wants@main(wrap_arm(3))"), "{text}");
}


/// [ir-union-instance] An instance's view stores the arms of its positional union, and the type
/// the instance is when it has fewer than two: a one-arm member keeps its payload as the view.
#[test]
fn a_one_arm_member_keeps_its_payload_view() {
    use salvo_core::types::{InstView, Ty};
    let two = InstView::arms(vec![Ty::named("Int"), Ty::named("Long")]);
    assert_eq!(two.inst_arms().map(<[Ty]>::len), Some(2));
    assert_eq!(&*two.view_ty(), &Ty::anon_union(vec![Ty::named("Int"), Ty::named("Long")]));
    let one = InstView::from_ty(Ty::named("Int"));
    assert!(one.inst_arms().is_none());
    assert_eq!(&*one.view_ty(), &Ty::named("Int"));
    let member = Ty::inst("K", Vec::new(), Ty::named("Int"));
    let Ty::Inst { view, .. } = &member else { panic!("{member:?}") };
    assert!(view.inst_arms().is_none());
    assert_eq!(member, Ty::named("Int"));
    assert_eq!(member.to_string(), "Int");
    assert!(member.union_arms().is_none());
    assert!(member.same_instance(&member) && !member.same_instance(&Ty::named("Int")));
    // A rewrite builds a new view: the mapped arms, never a stale filled cell.
    let inst = Ty::inst("K", Vec::new(), two);
    let _ = inst.union_arms();
    let mapped = inst.map_set(|t| match t {
        Ty::Named { name, .. } if name == "Int" => Ty::named("Float"),
        other => other.clone(),
    }).expect("an instance maps");
    assert_eq!(mapped.to_string(), "Float | Long");
}

/// [union-recursive] A recursive position is the instance whose view is its own name: it reads as
/// its name, is a recursive reference, and holds no arms.
#[test]
fn a_recursive_position_is_its_name() {
    use salvo_core::types::Ty;
    let src = "type Tree = Leaf Int | Node List<Tree>\nexport fn f(t: Tree) -> Int { return 1 }\n";
    let f = param_ty(src, "f");
    let (key, args) = f.instance().expect("instance");
    let inner = Ty::inst(key, args.to_vec(), Ty::Named { name: key.to_string(), roots: Vec::new(), args: args.to_vec() });
    assert!(inner.is_recursive_ref(), "{inner:?}");
    let Ty::Inst { view, .. } = &inner else { panic!() };
    assert!(view.inst_arms().is_none());
    assert!(inner.inst_is_recursive());
    assert_eq!(inner, f, "one type whether it holds its view or its name");
}

/// [union-set] [ir-union-tables] A union holding a borrow beside an owned value (`Str in xs | Str`,
/// what a join of a view and a computed value is) is no declared union's subset: the tables hold it
/// as the free set of its arms.
#[test]
fn a_union_holding_a_borrow_is_a_free_set() {
    let src = "type Text(l) = View (Str in l) | Owned Str\nfn label(n: Int) [] -> Str {\n    return \"#${n}\"\n}\nfn say(v: Text(?root)) [Console] -> None {\n    when v {\n        is View x { println(\"view ${x}\") }\n        is Owned y { println(\"own ${y}\") }\n    }\n}\nfn main() [use] {\n    use StdConsole()\n    let xs = List(\"a\", \"b\")\n    let c = size(xs) > 1\n    let joined: Text(xs) = if c { Owned label(4) } else { View(get(xs, 0) ?: unreachable!()) }\n    say(joined)\n}\n";
    let text = dump(src);
    assert!(tables(&text).lines().any(|l| l.starts_with("set ") && l.contains(" in ")), "{text}");
}

/// [option-arms] Several arms of an optional named instance beside `None` (`is Str | None | Int`) are
/// the optional instance in its ceiling's runtime form, not a bare union of the arms.
#[test]
fn a_head_of_several_arms_and_none_keeps_the_optional_instance() {
    let src = "struct A { n: Int }\ntype Any3 = A | Str | Int\nexport fn kind(x: Any3?) -> Str {\n    return when x {\n        is Str | None | Int { \"sni\" }\n        is A { \"a\" }\n    }\n}\n";
    let text = dump(src);
    assert!(!text.contains(": Str | Int | None = x") && !text.contains(": Str | Int = x"), "{text}");
}

/// [ir-union-instance] Whether `t` holds, at any depth, an instance of a declaration (an
/// anonymous set is none).
fn names_instance(t: &salvo_core::types::Ty) -> bool {
    use salvo_core::types::Ty;
    match t {
        Ty::Inst { args, view, .. } => !t.is_anon_set() || args.iter().chain(view.parts()).any(names_instance),
        Ty::Named { args, .. } | Ty::Tuple(args) => args.iter().any(names_instance),
        Ty::Qualified { base, .. } | Ty::Array(base) => names_instance(base),
        Ty::Tagged { payload, .. } => names_instance(payload),
        Ty::Subset { ceiling, .. } => ceiling.args.iter().any(names_instance),
        Ty::Free { members, .. } => members.iter().any(names_instance),
        Ty::Fn { params, ret, .. } => params.iter().any(names_instance) || names_instance(ret),
        _ => false,
    }
}
