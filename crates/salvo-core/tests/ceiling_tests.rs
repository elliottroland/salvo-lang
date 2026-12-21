//! [union-ceiling] [union-tag-scope] The ceiling lookup a checker records for
//! every written set, and the tag lookup of a scope, over small programs.
//! The check data cannot say what a table
//! holds; this file does. The answers change no type.

use salvo_core::ceiling::{Ceilings, TagLookup, UnionTable, Writer};
use salvo_core::{ModulePath, Symbols};
use salvo_testkit::front;

use Ceilings::{Mixed, None as NoCeiling, Several, Unique};

const SHAPES: &str = "
struct A { n: Int }
struct B { n: Int }
struct C { n: Int }
";

/// The sets the checker looked a ceiling up for in `main.sv`, in source
/// order, each as its written text and the answer.
fn recorded(src: &str) -> Vec<(String, Ceilings)> {
    recorded_reporting(src, None)
}

/// [`recorded`] for a program whose set is refused: every error is `id`'s.
fn recorded_reporting(src: &str, id: Option<&str>) -> Vec<(String, Ceilings)> {
    let checked = front::check(&[("main.sv", src)]);
    let errors = checked.errors();
    match id {
        None => assert!(errors.is_empty(), "the program must check clean: {errors:?}"),
        Some(id) => assert!(!errors.is_empty() && errors.iter().all(|e| e.contains(id)), "only `{id}` is reported: {errors:?}"),
    }
    let file = checked.program.files.iter().position(|f| f.name == "main.sv").expect("main.sv");
    let mut out: Vec<(u32, String, Ceilings)> = checked
        .checked
        .ceilings
        .iter()
        .filter(|(k, _)| k.file() == file)
        .map(|(k, v)| (k.span.start, src[k.span.start as usize..k.span.end as usize].to_string(), v.clone()))
        .collect();
    out.sort_by_key(|(start, _, _)| *start);
    out.into_iter().map(|(_, text, answer)| (text, answer)).collect()
}

fn names(xs: &[&str]) -> Vec<String> {
    xs.iter().map(|s| s.to_string()).collect()
}

fn one(src: &str) -> Ceilings {
    one_reporting(src, None)
}

fn one_reporting(src: &str, id: Option<&str>) -> Ceilings {
    let mut all = recorded_reporting(src, id);
    assert_eq!(all.len(), 1, "one set recorded: {all:?}");
    all.remove(0).1
}

#[test]
fn a_set_one_union_holds_is_unique() {
    let src = format!("{SHAPES}\ntype Work = A | B\nfn f(x: A | B) -> Int {{ return 1 }}");
    assert_eq!(one(&src), Unique("Work".into()));
}

#[test]
fn a_subset_of_a_larger_union_is_unique() {
    let src = format!("{SHAPES}\ntype Wide = A | B | C\nfn f(x: A | B) -> Int {{ return 1 }}");
    assert_eq!(one(&src), Unique("Wide".into()));
}

#[test]
fn two_unions_holding_the_set_are_several() {
    let src = format!("{SHAPES}\ntype Work = A | B\ntype Wide = A | B | C\nfn f(x: A | B) -> Int {{ return 1 }}");
    assert_eq!(one_reporting(&src, Some("several unions")), Several(names(&["Wide", "Work"])));
}

#[test]
fn a_set_no_union_holds_is_none() {
    let src = format!("{SHAPES}\ntype Work = A | B\nfn f(x: A | C) -> Int {{ return 1 }}");
    assert_eq!(one_reporting(&src, Some("no union in scope")), NoCeiling);
}

#[test]
fn a_lone_type_names_no_ceiling() {
    let src = format!("{SHAPES}\ntype Work = A | B\nfn f(x: A, y: A?) -> Int {{ return 1 }}");
    assert!(recorded(&src).is_empty());
}

#[test]
fn none_beside_the_arms_does_not_count() {
    let src = format!("{SHAPES}\ntype Work = A | B\nfn f(x: A | B | None) -> Int {{ return 1 }}");
    assert_eq!(one(&src), Unique("Work".into()));
}

#[test]
fn a_declaration_body_is_no_site() {
    let src = format!("{SHAPES}\ntype Work = A | B\ntype Wide = A | B | C\n");
    assert!(recorded(&src).is_empty());
}

#[test]
fn a_set_in_a_type_argument_or_a_local_is_looked_up() {
    let src = format!("{SHAPES}\ntype Work = A | B\nfn f(x: List<A | B>) -> Int {{\n    let _y: A | B | None = None\n    return 1\n}}");
    assert_eq!(recorded(&src), vec![("A | B".to_string(), Unique("Work".into())), ("A | B | None".to_string(), Unique("Work".into()))]);
}

#[test]
fn tagged_arms_find_a_generic_union_by_their_tags() {
    // `Err` is no qualifier, so a declaration writing it declares tags, and its `Ok` is a tag
    // too: the set is held by it and by std's `Result` [result-type] [union-tag-scope].
    let src = "type Either<T, E> = Ok T | Err E\nfn f(x: Ok Int | Err Str) -> Int { return 1 }";
    assert_eq!(one_reporting(src, Some("several unions")), Several(names(&["Either", "Result"])));
    let src = "type Either<T, E> = Good T | Bad E\nfn f(x: Good Int | Bad Str) -> Int { return 1 }";
    assert_eq!(one(src), Unique("Either".into()));
}

#[test]
fn a_declaration_of_ok_and_err_declares_tags() {
    // [result-type] The old provenance reading of `Ok T | Err E` in a declaration is gone: each
    // declaration holds the set as tags, beside std's `Result`.
    let src = "type Either<T, E> = Ok T | Err E\ntype Outcome = Ok Int | Err Str\nfn f(x: Ok Int | Err Str) -> Int { return 1 }";
    assert_eq!(one_reporting(src, Some("several unions")), Several(names(&["Either", "Outcome", "Result"])));
}

#[test]
fn a_namespaced_arm_is_qualified_by_its_unions_name() {
    let src = "
namespace Wire {
    struct S { text: Str }
    struct N { digits: Str }
}
type AttributeValue = Wire.S | Wire.N ?| Absent
fn f(x: Wire.S | Wire.N) -> Int { return 1 }";
    assert_eq!(one(src), Unique("AttributeValue".into()));
}

#[test]
fn std_unions_are_in_every_scope() {
    let src = "fn f(x: Int | Long) -> Int { return 1 }";
    assert_eq!(one(src), Unique("Number".into()));
}

#[test]
fn a_user_union_beside_a_std_one_makes_the_set_several() {
    let src = "type Mine = Int | Long\nfn f(x: Int | Long) -> Int { return 1 }";
    assert_eq!(one_reporting(src, Some("several unions")), Several(names(&["Mine", "Number"])));
}

/// `Pair | Odd` written in `main.sv`, which imports `imports` of `wide.sv`.
fn through_imports(imports: &[&str]) -> Vec<Ceilings> {
    let main = format!("{}\nfn f(x: Pair | Odd) -> Int {{ return 1 }}", imports.iter().map(|i| format!("import wide/{i}")).collect::<Vec<_>>().join("\n"));
    let checked = front::check(&[
        ("main.sv", &main),
        ("wide.sv", "export type Wide = Pair | Odd\nexport struct Pair { n: Int }\nexport struct Odd { n: Int }"),
    ]);
    let held = imports.contains(&"Wide");
    assert!(checked.errors().is_empty() == held, "{:?}", checked.errors());
    let file = checked.program.files.iter().position(|f| f.name == "main.sv").unwrap();
    checked.checked.ceilings.iter().filter(|(k, _)| k.file() == file).map(|(_, v)| v.clone()).collect()
}

#[test]
fn a_union_is_in_scope_when_imported() {
    assert_eq!(through_imports(&["Wide", "Pair", "Odd"]), vec![Unique("Wide".into())]);
}

#[test]
fn a_union_that_is_not_imported_is_not_in_scope() {
    assert_eq!(through_imports(&["Pair", "Odd"]), vec![NoCeiling]);
}

// ---------------------------------------------------------------- the table --

/// The tables over one program, for the lookups that need no checker.
struct World {
    built: front::Checked,
}

fn world(src: &str) -> World {
    World { built: front::check(&[("main.sv", src)]) }
}

impl World {
    fn with<T>(&self, f: impl FnOnce(&UnionTable<'_>, &salvo_core::ModuleScope<'_>, &ModulePath, &Symbols<'_>) -> T) -> T {
        let program = &self.built.program;
        let symbols = Symbols::collect_resolved(program);
        let resolution = salvo_core::resolve(program);
        let table = UnionTable::build(program, &resolution, &symbols);
        let file = program.files.iter().position(|f| f.name == "main.sv").unwrap();
        f(&table, &resolution.scopes[file], &program.files[file].module, &symbols)
    }
}

#[test]
fn a_tag_one_union_declares_is_found_bare_and_qualified() {
    let w = world("type Mine = Mark Int | Gone\nfn main() -> None {}");
    w.with(|t, scope, module, _| {
        let writer = Writer { module };
        assert_eq!(t.resolve_tag(scope, &writer, "Mark", None), TagLookup::Union { union: "Mine".into(), arm: 0, qualified: false });
        assert_eq!(t.resolve_tag(scope, &writer, "Gone", None), TagLookup::Union { union: "Mine".into(), arm: 1, qualified: false });
        assert_eq!(t.resolve_tag(scope, &writer, "Mine.Gone", None), TagLookup::Union { union: "Mine".into(), arm: 1, qualified: true });
        assert_eq!(t.resolve_tag(scope, &writer, "Mine.Nope", None), TagLookup::Unknown);
        assert_eq!(t.resolve_tag(scope, &writer, "Nope", None), TagLookup::Unknown);
    });
}

#[test]
fn a_tag_two_unions_share_is_ambiguous_unless_the_expected_union_picks() {
    let w = world("type FromNet = Timeout | Refused\ntype FromDisk = Timeout | Missing\nfn main() -> None {}");
    w.with(|t, scope, module, _| {
        let writer = Writer { module };
        assert_eq!(t.resolve_tag(scope, &writer, "Timeout", None), TagLookup::Ambiguous(names(&["FromDisk", "FromNet"])));
        assert_eq!(t.resolve_tag(scope, &writer, "Timeout", Some("FromNet")), TagLookup::Union { union: "FromNet".into(), arm: 0, qualified: false });
        assert_eq!(t.resolve_tag(scope, &writer, "FromDisk.Timeout", None), TagLookup::Union { union: "FromDisk".into(), arm: 0, qualified: true });
        assert_eq!(t.resolve_tag(scope, &writer, "Refused", None), TagLookup::Union { union: "FromNet".into(), arm: 1, qualified: false });
    });
}

#[test]
fn a_type_of_the_tags_name_wins_unless_the_expected_union_is_the_tags() {
    let w = world("struct Hold { n: Int }\ntype Parked = Hold Int | Gone\nfn main() -> None {}");
    w.with(|t, scope, module, _| {
        let writer = Writer { module };
        assert_eq!(t.resolve_tag(scope, &writer, "Hold", None), TagLookup::Type);
        assert_eq!(t.resolve_tag(scope, &writer, "Hold", Some("Parked")), TagLookup::Union { union: "Parked".into(), arm: 0, qualified: false });
        assert_eq!(t.resolve_tag(scope, &writer, "Gone", None), TagLookup::Union { union: "Parked".into(), arm: 1, qualified: false });
    });
}

#[test]
fn a_std_writer_sees_only_std_unions() {
    let w = world("type Mine = Int | Long | Str\nfn main() -> None {}");
    w.with(|t, scope, module, symbols| {
        let _ = symbols;
        let int = salvo_syntax::parse_type_at("Int | Long", 0).unwrap();
        let salvo_syntax::ast::Type::Union { arms, .. } = &int else { panic!("a union") };
        let arms: Vec<&salvo_syntax::ast::Type> = arms.iter().collect();
        let user = Writer { module };
        assert_eq!(t.ceilings(scope, &user, &arms), Some(Several(names(&["Mine", "Number"]))));
        let std_module = ModulePath::std(&["core", "listing"]);
        let std = Writer { module: &std_module };
        assert_eq!(t.ceilings(scope, &std, &arms), Some(Unique("Number".into())));
    });
}

/// The lookup over a set written as `text`, in `main.sv`'s scope.
fn ceilings_of(w: &World, text: &str) -> Option<Ceilings> {
    w.with(|t, scope, module, _| {
        let ty = salvo_syntax::parse_type_at(text, 0).expect("a type");
        let salvo_syntax::ast::Type::Union { arms, .. } = &ty else { panic!("a union") };
        let arms: Vec<&salvo_syntax::ast::Type> = arms.iter().collect();
        t.ceilings(scope, &Writer { module }, &arms)
    })
}

#[test]
fn qualifying_one_arm_names_the_ceiling() {
    // A qualified arm in a signature is N4a2's (the checker does not read it yet), so the lookup is asked directly.
    let w = world(&format!("{SHAPES}\ntype Work = A | B\ntype Wide = A | B | C\nfn main() -> None {{}}"));
    assert_eq!(ceilings_of(&w, "Work.A | B"), Some(Unique("Work".into())));
    assert_eq!(ceilings_of(&w, "A | Wide.B"), Some(Unique("Wide".into())));
    assert_eq!(ceilings_of(&w, "Work.A | C"), Some(NoCeiling));
    assert_eq!(ceilings_of(&w, "A | B"), Some(Several(names(&["Wide", "Work"]))));
}

#[test]
fn qualifying_two_arms_with_different_unions_is_mixed() {
    let w = world(&format!("{SHAPES}\ntype Work = A | B\ntype Wide = A | B | C\nfn main() -> None {{}}"));
    assert_eq!(ceilings_of(&w, "Work.A | Wide.B"), Some(Mixed(names(&["Wide", "Work"]))));
}

#[test]
fn declarations_record_their_arms() {
    let w = world("type Expr = Num Int | Add (Expr, Expr) ?| Done\ntype Plain = Int | Str\nfn main() -> None {}");
    w.with(|t, scope, _, _| {
        let decl = scope.type_aliases["Expr"];
        let d = t.declared(decl).expect("Expr is declared");
        assert!(d.new_style && d.recursive && d.problems.is_empty());
        let tags: Vec<(&str, bool, bool)> = d.arms.iter().map(|a| (a.tag.as_str(), a.marked, a.auto_tagged)).collect();
        assert_eq!(tags, vec![("Num", false, false), ("Add", false, false), ("Done", true, false)]);
        assert_eq!(d.info.arms.len(), 3);
        assert!(!d.arms.iter().any(|a| a.unit && !a.marked), "`Num` and `Add` carry payloads");
        let plain = t.declared(scope.type_aliases["Plain"]).expect("Plain is declared");
        assert!(!plain.new_style && !plain.recursive);
        let tags: Vec<(&str, bool)> = plain.arms.iter().map(|a| (a.tag.as_str(), a.auto_tagged)).collect();
        assert_eq!(tags, vec![("Int", true), ("Str", true)]);
    });
}

#[test]
fn a_tag_named_like_its_union_is_not_recursion() {
    let w = world("type Code = Code Int\ntype Wait = Timeout | Done\ntype Tree = Leaf Int | Node (Tree, Tree)\ntype Wrapped = Wrap Wrapped?\nfn main() -> None {}");
    w.with(|t, scope, _, _| {
        let recursive = |name: &str| t.declared(scope.type_aliases[name]).unwrap().recursive;
        assert!(!recursive("Code"));
        assert!(!recursive("Wait"));
        assert!(recursive("Tree"));
        assert!(recursive("Wrapped"));
    });
}

#[test]
fn a_name_the_checker_knows_is_not_a_unit_arm() {
    let w = world("type Gone = Never | Int\ntype Seen = Timeout | Int\nfn main() -> None {}");
    w.with(|t, scope, _, _| {
        let gone = t.declared(scope.type_aliases["Gone"]).unwrap();
        assert!(!gone.new_style && gone.arms.iter().all(|a| !a.unit));
        let seen = t.declared(scope.type_aliases["Seen"]).unwrap();
        assert!(seen.new_style && seen.arms[0].unit);
    });
}

/// [option-arms] The record a program without std uses for `T?` is the one std's declaration of
/// `Option` gives.
#[test]
fn option_record_is_the_declarations() {
    let checked = front::check(&[("main.sv", "fn f(x: Int?) -> Int { return x ?: 0 }")]);
    let declared = salvo_core::union_model::declared_option().expect("std's Option was read");
    assert!(checked.errors().is_empty(), "{:?}", checked.errors());
    assert_eq!(*declared, *salvo_core::union_model::option_without_std());
}
