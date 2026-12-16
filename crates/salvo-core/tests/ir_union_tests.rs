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

/// [union-recursive] [union-arm-reading] A field narrowed to an arm that holds its own union is
/// that arm, held as its union: read whole it is the arm's value, and `:: -Neg` reads its child
/// through an unwrap. A binding names the child too.
#[test]
fn a_narrowed_recursive_field_is_the_arm_and_its_child_an_unwrap() {
    let read = "type Expr = Lit Int | Neg Expr\nstruct Holder { e: Expr }\nexport fn f() -> Int {\n    let b = Holder { e: Neg(Lit(1)) }\n    if b.e is Neg {\n        let _w: Expr = b.e\n        let _c = b.e :: -Neg\n    }\n    return 0\n}\n";
    let text = dump(read);
    assert!(text.contains("let _w: Int | Expr@main = read b.e"), "{text}");
    assert!(text.contains("let _c: Int | Expr@main = unwrap_arm(read b.e)"), "{text}");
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

const ARM_READINGS: &str = r#"struct P { x: Int }
type Number = Int | Long
type Shape = Dot P | Line (Int, Int) | Many List<Int> | Cells (Array<Int>) | Fns ((Int) -> Int)
type Verdict = Good Bool | Bad Str
type Wide = Wrapped (Int | Str) | Empty
type Key = Int | Str
fn takes(n: Int) -> Int { return n }
fn wants(n: Number.Int) -> Int { return 1 }
fn keyed(k: Key) -> Int { return 0 }
fn maybe(n: Int?) -> Int { return 0 }
fn inc(n: Int) -> Int { return n + 1 }
fn sum(...xs: Array<Int>) -> Int => xs { return size(xs) }
fn show(n: Number.Int) -> Str {
    return "${n :: -Int}"
}
fn text(n: Number.Int) -> Str {
    return "${n}"
}
fn truth(v: Verdict.Good) -> Int {
    if v && !v {
        return 1
    }
    if v {
        return 2
    }
    return 0
}
fn own_text(n: Number.Int, ?to_str: (Int) -> Str) -> Str {
    return "${n}"
}
fn tested(w: Wide.Wrapped) -> Int {
    if w is Int {
        return 1
    }
    return 0
}
fn wide(w: Wide.Wrapped) -> Int {
    return when w {
        is Int { 1 }
        is Str { 2 }
    }
}
fn stepped(x: Number.Int) -> Int {
    let m: Number.Int = x
    m++
    return m :: -Int
}
export fn readers(n: Number.Int, s: Shape.Dot, l: Shape.Line, ms: Shape.Many, c: Shape.Cells, fs: Shape.Fns) -> Int => !s, !c {
    let total = 0
    total += takes(n)
    total += n + 1
    total += keyed(n) + maybe(n)
    let m: Int = n
    total += m + sum(1, n)
    total += s.x
    let q = P { ...s }
    total += q.x
    total += l.0
    let (a, b) = l
    total += a + b
    for i in ms {
        total += i
    }
    total += c[0]
    total += size(List(0, ...c))
    total += fs(3)
    return total + wants(3) + stepped(4)
}
"#;

/// The `main` module's IR lines holding `needle`.
fn lines_with<'a>(text: &'a str, needle: &str) -> Vec<&'a str> {
    text.lines().filter(|l| l.contains(needle)).map(str::trim).collect()
}

/// [union-arm-reading] A one-arm value handed to a parameter of its payload is read through an
/// unwrap, which the dump prints.
#[test]
fn an_unwrap_shows_in_the_dump_at_an_argument() {
    let text = dump(ARM_READINGS);
    assert!(lines_with(&text, "call takes@main(unwrap_arm(read n))").len() == 1, "{text}");
}

/// [union-arm-reading] An operator's operand of one arm is read as its payload.
#[test]
fn an_unwrap_shows_in_the_dump_at_an_operator_operand() {
    let text = dump(ARM_READINGS);
    assert!(text.contains("(unwrap_arm(read n) + 1)"), "{text}");
}

/// [union-arm-reading] A `for` over a value of one arm iterates its payload.
#[test]
fn an_unwrap_shows_in_the_dump_at_a_for_subject() {
    let text = dump(ARM_READINGS);
    assert_eq!(lines_with(&text, "in unwrap_arm(read ms)").len(), 1, "{text}");
}

/// [union-arm-reading] `x :: -Int` reads the arm's payload; its text is the payload's.
#[test]
fn an_unwrap_shows_in_the_dump_at_a_written_unwrap() {
    let text = dump(ARM_READINGS);
    assert!(text.contains("call to_str(Int)@std.core.basic(unwrap_arm(read n)"), "{text}");
}

/// [union-arm-reading] A condition, `&&` and `!` read a truth value of one arm as its payload.
#[test]
fn an_unwrap_shows_in_the_dump_at_a_condition() {
    let text = dump(ARM_READINGS);
    assert!(text.contains("(unwrap_arm(read v) && !(unwrap_arm(read v)))"), "{text}");
}

/// [union-arm-reading] A value of one arm entering an optional of its payload, or another union
/// whose arm is its payload's type, is unwrapped first.
#[test]
fn an_unwrap_shows_in_the_dump_into_an_optional_and_another_union() {
    let text = dump(ARM_READINGS);
    assert!(text.contains("call maybe@main(present(unwrap_arm(read n)"), "{text}");
    assert!(text.contains("=Key§main.Int(unwrap_arm(read n)"), "{text}");
}

/// [union-arm-reading] A destructuring, a spread (into a struct and into a variadic tail) and a
/// `when` over the payload's union read the payload.
#[test]
fn an_unwrap_shows_in_the_dump_at_a_destructuring_a_spread_and_a_when() {
    let text = dump(ARM_READINGS);
    assert!(text.contains("let __destructured~4: (Int, Int) = unwrap_arm(read l)"), "{text}");
    assert!(lines_with(&text, "let __spread~").iter().any(|l| l.contains("= unwrap_arm(")), "{text}");
    assert!(text.contains("@std.core.list<Int>(0, unwrap_arm("), "{text}");
    assert!(text.contains("let __payload~1: Int | Str = unwrap_arm(read w)") && text.contains("switch#1 read __payload~1 {"), "{text}");
}

/// [union-arm-reading] A part read by the fn's own implicit `to_str` of the payload's type is read
/// as the payload, and an `is` over the payload's union tests the payload.
#[test]
fn an_unwrap_shows_in_the_dump_at_an_own_implicit_and_a_payload_test() {
    let text = dump(ARM_READINGS);
    assert!(text.contains("call local to_str(unwrap_arm(read n)"), "{text}");
    assert!(text.contains("let __subject~1: Int | Str = unwrap_arm(read w)") && text.contains("(read __subject~1 is arm 0)"), "{text}");
}

/// [union-arm-reading] A `let` of the payload's type and a variadic tail's element read the payload.
#[test]
fn an_unwrap_shows_in_the_dump_at_a_let_and_a_variadic_element() {
    let text = dump(ARM_READINGS);
    assert!(text.contains("let m: Int = unwrap_arm(read n)"), "{text}");
    assert!(text.contains("call sum@main(array[Array<Int>](1, unwrap_arm(read n)"), "{text}");
}

/// [union-arm-reading] A fn value answering one arm, given where a fn type answers the payload,
/// is adapted: the adapter reads the answer as its payload.
#[test]
fn a_fn_value_answering_one_arm_is_adapted() {
    let src = "type IS = Int | Str\n\
type Wide = Wrapped IS | Empty\n\
fn g() -> Wide.Wrapped {\n    let v: IS = 3\n    return Wrapped(v)\n}\n\
export fn main() -> Int {\n    let k: () -> IS = g\n    let r = k()\n    if r is Int {\n        return r\n    }\n    return 0\n}\n";
    let text = dump(src);
    assert!(text.contains("let k: () -> Int | Str = lambda() -> Int | Str {"), "{text}");
    assert!(text.contains("value unwrap_arm(call g@main())"), "{text}");
}

/// [union-arm-reading] A payload entering a parameter of one arm is wrapped.
#[test]
fn a_wrap_shows_in_the_dump() {
    let text = dump(ARM_READINGS);
    assert!(text.contains("call wants@main(wrap_arm(3))"), "{text}");
}

/// [union-arm-reading] The backends' IR carries the arm readings the dump shows.
#[test]
fn the_backends_ir_carries_the_arm_readings() {
    let program = salvo_testkit::front::clean_program("kt", &[("main.sv", ARM_READINGS)]);
    let mut ir = salvo_testkit::front::build_ir("kt", &program).expect("builds");
    let mut found = 0;
    salvo_core::ir::walk::exprs_mut(&mut ir, &mut |e| {
        if matches!(e.kind, salvo_core::ir::nodes::ExprKind::UnwrapArm { .. } | salvo_core::ir::nodes::ExprKind::WrapArm { .. }) {
            found += 1;
        }
    });
    assert!(found > 0);
}

/// [union-arm-reading] A reader the checker recorded no unwrap for is a builder error, and so
/// is a wrap left out: each step is removed from the checker's record by hand.
#[test]
fn a_reader_without_its_unwrap_is_a_builder_error() {
    let program = salvo_testkit::front::clean_program("kt", &[("main.sv", ARM_READINGS)]);
    let symbols = salvo_core::Symbols::collect(&program);
    let front = salvo_testkit::front::std("kt");
    let resolution = front.resolve(&program);
    let checked = front.check(&program, &resolution, &symbols);
    let main: std::collections::HashSet<&salvo_core::ModulePath> = program.files.iter().filter(|f| f.name == "main.sv").map(|f| &f.module).collect();
    let (_, errors) = salvo_core::ir::build_program(&program, &symbols, &resolution, &checked, Some(&main));
    assert!(errors.is_empty(), "{errors:?}");
    let build_without = |unwrap: bool| {
        let mut stripped = checked.clone();
        for c in stripped.converts.values_mut() {
            c.steps.retain(|s| match s {
                salvo_core::check::ConvertStep::UnwrapArm { .. } => !unwrap,
                salvo_core::check::ConvertStep::WrapArm { .. } => unwrap,
                _ => true,
            });
        }
        salvo_core::ir::build_program(&program, &symbols, &resolution, &stripped, Some(&main)).1
    };
    let errors = build_without(true);
    for what in [
        "an argument",
        "an operator operand",
        "a condition",
        "a field read",
        "a tuple element read",
        "an index",
        "a `for` subject",
        "an interpolation",
        "a step",
        "a call of a fn value",
        "a destructuring",
        "a spread",
        "a `when` over the payload",
        "a test of the payload",
        "a `let`",
    ] {
        assert!(errors.iter().any(|e| e.contains(&format!("internal error: {what} reads a value typed"))), "{what}: {errors:?}");
    }
    let errors = build_without(false);
    assert!(errors.iter().any(|e| e.contains("internal error: a payload enters an argument typed `Number.Int`")), "{errors:?}");
    assert!(errors.iter().any(|e| e.contains("internal error: a payload enters a step's write-back typed `Number.Int`")), "{errors:?}");
}

const NARROWED_READS: &str = r#"type Number = Int | Long
type Expr = Neg Expr | Lit Int
fn takes(n: Int) -> Int { return n }
fn ev(e: Expr) -> Int {
    if e is Neg {
        return 0 - ev(e :: -Neg)
    }
    if e is Lit l { return l }
    return 0
}
fn ev2(e: Expr) -> Int {
    if e is Neg child {
        return ev2(child)
    }
    return 1
}
fn stepped(x: Number.Int) -> Int {
    let m: Number.Int = x
    m++
    return (m :: -Int) + takes(m++) + takes(--m)
}
export fn main() -> Int {
    let n: Number = 5
    let total = 0
    if n is Int {
        total += takes(n)
        n++
        total += n
        total += takes(n++)
        total += takes(--n)
    }
    if n is Int m {
        total += m + 1
    }
    return total + ev(Neg(Lit(1))) + ev2(Lit(2)) + stepped(4)
}
"#;

/// [union-arm-reading] A narrowed name's binding holds the arm's payload, as a binding (`is Int
/// m`, `is Neg child`) does: their reads unwrap nothing, and nothing is unwrapped twice.
#[test]
fn a_narrowed_name_reads_through_one_unwrap_and_a_binding_through_none() {
    let text = dump(NARROWED_READS);
    assert!(!text.contains("unwrap_arm(unwrap_arm("), "{text}");
    assert!(text.contains("call takes@main(read n~1)"), "{text}");
    assert!(text.contains("assign total = (read total + read n~1)"), "{text}");
    assert!(text.contains("call ev@main(read e~1)"), "{text}");
    // [binder-projection] `child` is a projection of `e`'s arm, read into the union's parameter as itself.
    assert!(text.contains("call ev2@main(borrow_as[Expr@main in e -> Expr@main, Int -> Int](read child))"), "{text}");
    assert!(text.contains("assign total = (read total + (read m + 1))"), "{text}");
    assert!(text.contains("return !read l") || text.contains("return read l"), "{text}");
    for line in text.lines().filter(|l| l.contains("read n~1") || l.contains("read e~1") || l.contains("read child") || l.contains("read m ") || l.contains("read l")) {
        assert!(!line.contains("unwrap_arm"), "{line}");
    }
}

/// [union-arm-reading] A step of a narrowed name writes the stepped payload to the binding and,
/// wrapped into the arm, to the storage; a step of a local held as one arm reads its payload and
/// writes the stepped payload back into the arm.
#[test]
fn a_step_unwraps_what_it_reads_and_wraps_what_it_writes_back() {
    let text = dump(NARROWED_READS);
    assert!(text.contains("let __old~2: Int = read n~1"), "{text}");
    assert!(text.contains("assign n~1 = (read __old~2 + 1)"), "{text}");
    assert!(text.contains("assign n = wrap_arm((read __old~2 + 1))"), "{text}");
    let stepped = text.split("fn stepped@main").nth(1).and_then(|t| t.split("\nfn ").next()).expect("stepped");
    assert!(stepped.contains("assign m = wrap_arm((unwrap_arm(read m) + 1))"), "{stepped}");
}

/// [union-arm-reading] A step used as a value is the arm, read through one unwrap by its consumer:
/// the narrowed path wraps its temporary, the plain path's value is the place's read.
#[test]
fn a_step_used_as_a_value_is_an_arm_unwrapped_once_by_its_consumer() {
    let text = dump(NARROWED_READS);
    assert!(!text.contains("unwrap_arm(unwrap_arm("), "{text}");
    assert!(text.contains("value wrap_arm(!read __old~"), "{text}");
    assert!(text.contains("value wrap_arm(read __new~") || text.contains("value wrap_arm(!read __new~"), "{text}");
    let takes = lines_with(&text, "call takes@main(unwrap_arm(");
    assert!(takes.len() >= 4, "{takes:?}");
    let stepped = text.split("fn stepped@main").nth(1).and_then(|t| t.split("\nfn ").next()).expect("stepped");
    assert!(stepped.contains("call takes@main(unwrap_arm("), "{stepped}");
}

/// [union-arm-reading] An unwrap node is typed as the payload it reads, a wrap node as the arm it
/// makes (its union at run time), and a step's temporary as the payload.
#[test]
fn arm_nodes_carry_the_type_of_their_side() {
    use salvo_core::ir::{walk, ExprKind};
    let program = salvo_testkit::front::clean_program("kt", &[("main.sv", NARROWED_READS)]);
    let mut ir = salvo_testkit::front::build_ir("kt", &program).expect("ir");
    let (mut unwraps, mut wraps) = (0, 0);
    walk::exprs_mut(&mut ir, &mut |e| match &e.kind {
        ExprKind::UnwrapArm { .. } if e.ty.strip_quals().to_string() == "Int" => unwraps += 1,
        ExprKind::WrapArm { value, .. } => {
            wraps += 1;
            assert_eq!(e.ty.strip_quals().to_string(), "Int | Long");
            assert_eq!(value.ty.strip_quals().to_string(), "Int");
        }
        _ => {}
    });
    assert!(unwraps >= 4 && wraps >= 3, "{unwraps} {wraps}");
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
    let src = "type Text(l) = View (Str in l) | Owned Str\nfn label(n: Int) [] -> Str {\n    return \"#${n}\"\n}\nfn say(v: Text(?root)) [Console] -> None {\n    when v {\n        is View { println(\"view ${v}\") }\n        is Owned { println(\"own ${v}\") }\n    }\n}\nfn main() [use] {\n    use StdConsole()\n    let xs = List(\"a\", \"b\")\n    let c = size(xs) > 1\n    let joined: Text(xs) = if c { Owned label(4) } else { View(get(xs, 0) ?: unreachable!()) }\n    say(joined)\n}\n";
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
