//! [proj-root-slot] What the checker records about a signature's root slots:
//! where each slot is written (`Module::written_sigs`, the signature kept as
//! written beside the lowered one) and, at each call, what each slot was
//! bound to and from which arguments (`Checked::root_bindings`). Nothing
//! reads either yet, so the tests read the tables.

use salvo_core::check::{Callee, RootBinding};
use salvo_core::types::Ty;
use salvo_syntax::roots::{SlotKind, SlotSite, SlotStep};

const SRC: &str = r#"
struct Player canbe Mut { name: Str, hp: Int }

fn pick<T>(a: proj(?r) T, b: proj(?r) T, first: Bool) -> proj(?r) T {
    return todo!()
}

effect Keep {
    fn keep<T>(x: proj(?k) T) -> Str => x
    fn both<T>(a: proj(?k) T, b: proj(?k) T) -> proj(?k) T => a, b
}

handler Keeper for Keep {
    fn keep<T>(x: proj(?k) T) -> Str => x {
        return "kept"
    }
    fn both<T>(a: proj(?k) T, b: proj(?k) T) -> proj(?k) T => a, b {
        return todo!()
    }
}

fn picks(squad: Mut List<Mut Player>, other: Mut List<Mut Player>, d: Mut Player, c: Bool) [Keep] -> None {
    let p = get(squad, 0) ?: return
    let q = get(other, 0) ?: return
    let w = pick(p, q, c)
    let x = pick(p, d, c)
    let o = pick(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 2 }, c)
    let it = iter(squad)
    let hps = map(it, (pl: Mut Player) -> pl.hp)
    let hurt = filter(squad, (pl: Mut Player) -> pl.hp < 5)
    let h = get(hurt, 0) ?: return
    let k = keep(p)
    let kb = both(p, d)
    let walk = iter(hurt)
    let step = next(walk)
    for pl in squad {
        let seen = pl.hp
    }
    let one = first_of(q, flag = c)
    let none = later(p, b = q)
    let both = List(p, q)
    let lens = map(iter(hurt), (pl: Mut Player) -> pl.hp)
}

fn first_of<T>(a: proj(?r) T, flag: Bool = true) -> proj(?r) T {
    return todo!()
}

fn later<T>(a: proj(?r) T, b: proj(?r) T? = None) -> None {
}
"#;

/// A binding as `?r := {a, b} from [0, 1]`, roots by their spelling.
fn show(b: &RootBinding) -> String {
    let Ty::Link(roots) = &b.link else { panic!("a binding's link is a link: {:?}", b.link) };
    let names: Vec<String> = roots
        .iter()
        .map(|r| match r {
            Ty::ValueRef { path, .. } => path.clone(),
            other => other.to_string(),
        })
        .collect();
    let link = if names.is_empty() { "None".to_string() } else { format!("{{{}}}", names.join(", ")) };
    format!("{} := {link} from {:?}", b.slot, b.args)
}

/// Every call in `picks` with root bindings, in source order: the callee's
/// name and its bindings.
fn bindings(src: &str) -> Vec<(String, Vec<String>)> {
    let built = salvo_testkit::front::check_main(src);
    assert!(built.errors().is_empty(), "{:?}", built.errors());
    let checked = &built.checked;
    let mut rows: Vec<(u32, String, Vec<String>)> = checked
        .root_bindings
        .iter()
        .filter(|(k, _)| k.decl.name() == "picks")
        .map(|(k, bs)| {
            let callee = match checked.calls.get(k).map(|c| &c.callee) {
                Some(Callee::Fn { decl, .. }) => decl.name().to_string(),
                Some(Callee::Member { effect, index, .. }) if effect.starts_with("Keep") && *index == 0 => "Member(keep)".to_string(),
                Some(Callee::Member { effect, index, .. }) if effect.starts_with("Keep") && *index == 1 => "Member(both)".to_string(),
                other => format!("{other:?}"),
            };
            (k.span.start, callee, bs.iter().map(show).collect())
        })
        .collect();
    rows.sort();
    rows.into_iter().map(|(_, c, b)| (c, b)).collect()
}

#[test]
fn a_call_records_what_each_slot_was_bound_to() {
    let got = bindings(SRC);
    let expect: Vec<(&str, Vec<&str>)> = vec![
        // `get`'s `?root` is written on `squad`'s elements, which are owned.
        ("get", vec!["?root := None from [0]"]),
        ("get", vec!["?root := None from [0]"]),
        // Used twice: the join of both arguments' roots, from both.
        ("pick", vec!["?r := {squad, other} from [0, 1]"]),
        // A place in `squad`, and a place that is owned: its own root.
        ("pick", vec!["?r := {squad, d} from [0, 1]"]),
        // Owned temporaries bind `None`.
        ("pick", vec!["?r := None from [0, 1]"]),
        ("iter", vec!["?root := None from [0]"]),
        // `It(?i)` binds the type's own roots (`it` is a view of
        // `squad`); `?u` is bound from the callback, whose result is owned;
        // `?e` (an implicit group's) from the `next` the group found, whose
        // elements are in `squad`.
        ("map", vec!["?i := {squad} from [0]", "?u := None from [1]", "?e := {squad} from []"]),
        ("filter", vec!["?root := None from [0]"]),
        // `hurt`'s elements are projections into `squad`.
        ("get", vec!["?root := {squad} from [0]"]),
        // An effect member's slot, as a fn's.
        ("Member(keep)", vec!["?k := {squad} from [0]"]),
        // Read from the call's slot entries, as a fn's: the join, with the
        // owned place standing for itself beside a projection.
        ("Member(both)", vec!["?k := {squad, d} from [0, 1]"]),
        ("iter", vec!["?root := {squad} from [0]"]),
        // A struct root (`ListIter<..>(?l)`: `walk` is a view of `hurt`) and
        // the elements' slot, both read off the iterator's type.
        ("next", vec!["?l := {hurt} from [0]", "?root := {squad} from [0]"]),
        // A `for` walked natively has no `iter`/`next` calls. A defaulted
        // parameter given by name that writes no slot leaves the rest read.
        ("first_of", vec!["?r := {other} from [0]"]),
        // `later(p, b = q)` names a defaulted parameter that writes `?r`:
        // no row.
        // A variadic's elements: each argument at the array's element.
        ("List", vec!["?root := {squad, other} from [0, 1]"]),
        // [proj-type-var] `It(?i)` binds the iterator's own root, `hurt`,
        // not the roots its elements are in (Q-G7).
        ("map", vec!["?i := {hurt} from [0]", "?u := None from [1]", "?e := {squad} from []"]),
        ("iter", vec!["?root := {squad} from [0]"]),
    ];
    let expect: Vec<(String, Vec<String>)> =
        expect.into_iter().map(|(c, b)| (c.to_string(), b.into_iter().map(str::to_string).collect())).collect();
    assert_eq!(got, expect);
}

#[test]
fn the_written_signature_records_where_each_slot_occurs() {
    let built = salvo_testkit::front::check_main(SRC);
    let main = built
        .program
        .files
        .iter()
        .position(|f| f.name == "main.sv")
        .expect("the test's file");
    let sigs = &built.program.modules[main].written_sigs;
    let pick = sigs.0.iter().find(|s| s.name.name == "pick").expect("pick's written signature");
    let r = pick.slot("?r").expect("`?r` occurs");
    let sites: Vec<(SlotSite, Vec<SlotStep>, SlotKind)> = r.at.iter().map(|o| (o.site, o.path.clone(), o.kind)).collect();
    assert_eq!(
        sites,
        vec![
            (SlotSite::Param(0), vec![], SlotKind::Proj { chain: 0 }),
            (SlotSite::Param(1), vec![], SlotKind::Proj { chain: 0 }),
            (SlotSite::Result, vec![], SlotKind::Proj { chain: 0 }),
        ]
    );
    // Kept as written: the lowered declaration's parameter has no `proj`.
    assert!(matches!(&pick.params[0], salvo_syntax::ast::Type::Named { qualifiers, .. } if qualifiers.len() == 1));

    // std's `next` over a list iterator: a struct root and a chain.
    let std_list = built.program.files.iter().position(|f| f.module.to_string() == "std.core.list").expect("std.core.list");
    let next = built.program.modules[std_list]
        .written_sigs
        .0
        .iter()
        .find(|s| s.name.name == "next" && s.slot("?l").is_some() && s.slot("?l").unwrap().at.len() == 2)
        .expect("ListIter's next");
    let l: Vec<(SlotSite, Vec<SlotStep>, SlotKind)> = next.slot("?l").unwrap().at.iter().map(|o| (o.site, o.path.clone(), o.kind)).collect();
    assert_eq!(l[0], (SlotSite::Param(0), vec![], SlotKind::StructRoot(0)));
    let root: Vec<SlotKind> = next.slot("?root").unwrap().at.iter().map(|o| o.kind).collect();
    assert_eq!(root, vec![SlotKind::Proj { chain: 0 }, SlotKind::Proj { chain: 1 }]);
}

#[test]
fn an_ir_call_carries_its_root_bindings_by_ir_names() {
    let built = salvo_testkit::front::program("kt", &[("main.sv", SRC)]);
    let program = salvo_testkit::front::expect_clean(built);
    let symbols = salvo_core::Symbols::collect(&program);
    let front = salvo_testkit::front::std("kt");
    let resolution = front.resolve(&program);
    let checked = front.check(&program, &resolution, &symbols);
    let main: std::collections::HashSet<&salvo_core::ModulePath> =
        program.files.iter().filter(|f| f.name == "main.sv").map(|f| &f.module).collect();
    let (mut ir, errors) = salvo_core::ir::build_program(&program, &symbols, &resolution, &checked, Some(&main));
    assert!(errors.is_empty(), "{errors:?}");
    let mut picks: Vec<String> = Vec::new();
    salvo_core::ir::walk::exprs_mut(&mut ir, &mut |e| {
        if let salvo_core::ir::nodes::ExprKind::Call { target: salvo_core::ir::nodes::FnRef::Decl(id), root_bindings, .. } = &e.kind {
            if id.name() == "pick" && !root_bindings.is_empty() {
                picks.push(root_bindings.iter().map(show).collect::<Vec<_>>().join("; "));
            }
        }
    });
    picks.sort();
    assert_eq!(picks, vec!["?r := None from [0, 1]", "?r := {squad, d} from [0, 1]", "?r := {squad, other} from [0, 1]"]);
}

#[test]
fn a_struct_root_counts_the_written_roots_before_it() {
    let src = "struct Pair<T>(a, b) { first: proj(a) T, second: proj(b) T }\n\
               fn second_of<T>(xs: List<T>, p: Pair<T>(xs, ?l)) -> proj(?l) T {\n    return todo!()\n}\n";
    let (mut module, diags) = salvo_syntax::parse_module(src);
    assert!(diags.is_empty(), "{diags:?}");
    salvo_syntax::desugar::lower_module(&mut module);
    let sig = module.written_sigs.0.iter().find(|s| s.name.name == "second_of").expect("second_of");
    let l: Vec<(SlotSite, SlotKind)> = sig.slot("?l").expect("`?l` occurs").at.iter().map(|o| (o.site, o.kind)).collect();
    assert_eq!(l, vec![(SlotSite::Param(1), SlotKind::StructRoot(1)), (SlotSite::Result, SlotKind::Proj { chain: 0 })]);
}
