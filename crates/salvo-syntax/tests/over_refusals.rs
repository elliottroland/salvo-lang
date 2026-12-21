//! [call-over] What the parser refuses of an `over` clause, by diagnostic id,
//! and what it leaves alone: `over` as a name where no clause can begin. The
//! forms it accepts are the corpus's (`tests/corpus/over_*.sv`).

use salvo_syntax::ast::{Expr, Item, OverPart, Stmt};

/// The ids of the errors `body` reports, as the statements of a fn.
fn errors(body: &str) -> Vec<&'static str> {
    let source = format!("fn f() {{\n{body}\n}}\n");
    let (_, diagnostics) = salvo_syntax::parse_module(&source);
    diagnostics.iter().filter(|d| d.is_error()).map(|d| d.id.unwrap_or("<no id>")).collect()
}

/// The fn body's first statement's value, parsed clean.
fn first_value(body: &str) -> Expr {
    let source = format!("fn f() {{\n{body}\n}}\n");
    let (module, diagnostics) = salvo_syntax::parse_module(&source);
    let errs: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).map(|d| d.message.clone()).collect();
    assert!(errs.is_empty(), "{body}: {errs:?}");
    let Some(Item::Fn(f)) = module.items.into_iter().next() else { panic!("no fn") };
    match f.body.and_then(|b| b.stmts.into_iter().next()) {
        Some(Stmt::Let { value, .. }) => value,
        Some(Stmt::Expr(e)) => e,
        other => panic!("{body}: {other:?}"),
    }
}

#[test]
fn over_follows_a_call_that_names_its_function() {
    assert_eq!(errors("    let a = 1 over Int | Str"), ["call-over:fn-value-callee"]);
    assert_eq!(errors("    let a = (g())(u) over Int | Str"), ["call-over:callee"]);
    assert_eq!(errors("    let a = (u.f)(v) over Int | Str"), ["call-over:callee"]);
    assert_eq!(errors("    let a = r?.f(u) over Int | Str"), ["call-over:safe-nav"]);
}

/// An `over` clause ends the whole expression: not an operand, and nothing
/// continues it, each refused once.
#[test]
fn over_ends_the_whole_expression() {
    assert_eq!(errors("    let a = 1 + f(u) over Int | Str"), ["call-over:operand"]);
    assert_eq!(errors("    let a = !f(u) over Int | Str"), ["call-over:operand"]);
    assert_eq!(errors("    let a = f(u) over Int | Str == true"), ["call-over:trailing"]);
    assert_eq!(errors("    let a = f(u) over Int | Str.g()"), ["call-over:trailing"]);
    assert_eq!(errors("    let a = f(u) over Int | Str else { 1 }.g()"), ["call-over:trailing"]);
    assert_eq!(errors("    let a = f(u) over Int | Str |> g(_)"), ["call-over:trailing"]);
    assert_eq!(errors("    let a = f(u) over Int | Str\n        .g()"), ["call-over:trailing"]);
    assert_eq!(errors("    let a = f(u) over Int | Str\n        || b"), ["call-over:trailing"]);
    assert_eq!(errors("    let a = f(u) over Int | Str\n        |> g(_)"), ["call-over:trailing"]);
    assert_eq!(errors("    let a = f(u) over Int | Str ?: 0"), ["call-over:trailing"]);
    assert_eq!(errors("    let a = f(u) over Int | Str :: -Ok"), ["call-over:trailing"]);
    // [col-pairs] In a call of pairs a `:` is the pair's, but `?:` is still
    // the pick.
    assert_eq!(errors("    let m = Map(k(u) over Str ?: 0)"), ["call-over:trailing"]);
    assert_eq!(errors("    let m = Map(k(u) over Str: 0)"), Vec::<&str>::new());
    assert_eq!(errors("    let m = Map((k(u) over Str?): 0)"), Vec::<&str>::new());
    assert_eq!(errors("    let a = (f(u) over Int | Str).g()"), Vec::<&str>::new());
}

/// [expr-wrap] Outside brackets a clause stays on its line: a leading or
/// trailing `over`, `|` or `else` is refused, once, and read on.
#[test]
fn over_breaks_only_inside_parentheses() {
    assert_eq!(errors("    let a = f(u)\n        over Int | Str"), ["expr-wrap:tier3-leading"]);
    assert_eq!(errors("    let a = f(u) over Int\n        | Str"), ["expr-wrap:tier3-leading"]);
    assert_eq!(errors("    let a = f(u) over Int | Str\n        else { 1 }"), ["expr-wrap:tier3-leading"]);
    assert_eq!(errors("    let a = f(u) over\n        Int | Str"), ["expr-wrap:tier3-trailing"]);
    assert_eq!(errors("    let a = f(u) over Int |\n        Str"), ["expr-wrap:tier3-trailing"]);
    assert_eq!(errors("    let a = (f(u)\n        over Int\n           | Str\n        else { 1 })"), Vec::<&str>::new());
}

#[test]
fn over_parts_are_types_or_stars() {
    assert_eq!(errors("    let a = f(u) over (*)"), ["call-over:star-grouped"]);
    assert_eq!(errors("    let a = f(u) over , Int"), ["call-over:part"]);
    assert_eq!(errors("    let a = f(u, v) over (Int, )"), ["call-over:part"]);
    assert_eq!(errors("    let a = f(u) over Int | else { 1 }"), ["call-over:part"]);
    assert_eq!(errors("    let a = f(u) over Int else 1"), ["syntax-expected:token"]);
}

/// The parentheses of an alternative: a top-level comma gives a part per
/// position; without one they group a type, a tuple type in its own pair.
#[test]
fn a_comma_makes_a_part_per_position() {
    let Expr::Over { alts, else_block, .. } = first_value("    let a = f(u, v) over (Str | None, *) | (Int | Str) | ((Int, Int)) | *") else {
        panic!("not an over")
    };
    assert!(else_block.is_none());
    let shapes: Vec<(bool, Vec<&str>)> = alts
        .iter()
        .map(|a| {
            let parts = a.parts.iter().map(|p| match p {
                OverPart::Star(_) => "*",
                OverPart::Type(salvo_syntax::ast::Type::Union { .. }) => "union",
                OverPart::Type(salvo_syntax::ast::Type::Tuple { .. }) => "tuple",
                OverPart::Type(_) => "type",
            });
            (a.tuple, parts.collect())
        })
        .collect();
    assert_eq!(shapes, [(true, vec!["union", "*"]), (false, vec!["union"]), (false, vec!["tuple"]), (false, vec!["*"])]);
}

/// `over` is a word only where a clause can begin: as a field, a variable
/// or a function's name it is what it always was.
#[test]
fn over_as_a_name_is_untouched() {
    let ok = |body: &str| assert_eq!(errors(body), Vec::<&str>::new(), "{body}");
    ok("    let s = S { over: 1 }\n    let o = s.over");
    ok("    let over = 3\n    let p = over + 1");
    ok("    f(x)\n    over(y)");
    ok("    let n = Mut List()\n    n.over(1)");
    ok("    let over = 3\n    log(over)\n    over * 2");
    assert!(matches!(first_value("    let o = s.over"), Expr::Field { .. }));
    assert!(matches!(first_value("    over(y)"), Expr::Call { .. }));
}

/// The callees an `over` call may have, each with its clause.
#[test]
fn over_takes_every_named_callee() {
    for body in [
        "    let a = f(u) over *",
        "    let a = u.f() over *",
        "    let a = f<Int>(u) over *",
        "    let a = main/f(u) over *",
        "    let a = u.(core/list/f)() over *",
        "    let a = Fs.close(u) over *",
        "    let a = Geo.area(u) over *",
        "    let a = self.k(u) over *",
        // Named arguments parse: whether one may be written is the checker's.
        "    let a = f(u, k = 1) over *",
    ] {
        assert!(matches!(first_value(body), Expr::Over { .. }), "{body}");
    }
}

/// A clause in a condition ends at the block, and the `else` after the block
/// is the `if`'s.
#[test]
fn an_else_after_a_block_is_the_ifs() {
    let Expr::If { branches, else_block, .. } = first_value("    if f(u) over Int | Str { g() } else { h() }") else {
        panic!("not an if")
    };
    assert!(matches!(&branches[0].0, Expr::Over { else_block: None, .. }));
    assert!(else_block.is_some());
}

/// The ids of the errors a module's source reports.
fn module_errors(source: &str) -> Vec<&'static str> {
    let (_, diagnostics) = salvo_syntax::parse_module(source);
    diagnostics.iter().filter(|d| d.is_error()).map(|d| d.id.unwrap_or("<no id>")).collect()
}

/// [call-over] A named part list is `over` at item level before a
/// capitalized name and an `=`; `export` exports it, and an `else` is never
/// part of one.
#[test]
fn a_part_list_is_declared_at_item_level() {
    let (module, diagnostics) = salvo_syntax::parse_module("export over Key = Json | *\nover Cross = (Json, Str) | (Str, Json)\n");
    assert!(diagnostics.iter().all(|d| !d.is_error()), "{diagnostics:?}");
    let lists: Vec<(bool, &str, usize)> = module
        .items
        .iter()
        .filter_map(|i| match i {
            Item::OverParts(o) => Some((o.exported, o.name.name.as_str(), o.alts.len())),
            _ => None,
        })
        .collect();
    assert_eq!(lists, [(true, "Key", 2), (false, "Cross", 2)]);
    assert_eq!(module_errors("over Key = Str else { 1 }\n"), ["call-over:parts-else"]);
    // Contextual: before a lowercase name `over` is an identifier.
    assert!(module_errors("over key = Str\n").contains(&"syntax-expected:item"));
}

/// [diag-parse-scope] `over` among the declaration words: recovery from a
/// broken declaration stops at a list, and a type before `over` at the
/// start of a statement is still a refused clause, not a declaration;
/// `over` as a field or a variable's name still parses.
#[test]
fn over_as_a_declaration_word_leaves_expressions_alone() {
    let (module, diagnostics) = salvo_syntax::parse_module("struct S { x: }\nover Key = Json | *\n");
    assert!(diagnostics.iter().any(|d| d.is_error()));
    assert!(module.items.iter().any(|i| matches!(i, Item::OverParts(o) if o.name.name == "Key")), "{:?}", module.items);
    assert!(matches!(first_value("    let a = Json over A | B"), Expr::OverFn { .. }));
    assert!(matches!(first_value("    Json over A | B"), Expr::OverFn { .. }));
    assert_eq!(errors("    let s = S { over: 1 }\n    let over = s.over"), Vec::<&str>::new());
}

/// [over-fn-value] A function's name before `over` is the function-value
/// form, a call's argument or not (the place is the checker's to judge);
/// anything else before it that is not a call is refused.
#[test]
fn a_function_name_before_over_is_the_function_value_form() {
    for body in ["    let a = u over Int | Str", "    g(show over A | B)", "    g(x, eq = eq over A | B else { false })", "    g(m/f over A)", "    g(E.m over A)", "    g(Geo.area over A)", "    g(x.f over A)"] {
        let e = first_value(body);
        let arg = match &e {
            Expr::OverFn { arg, .. } => *arg,
            Expr::Call { args, named, .. } => match (args.last(), named.first()) {
                (_, Some(n)) => matches!(n.value, Expr::OverFn { arg: true, .. }),
                (Some(a), None) => matches!(a, Expr::OverFn { arg: true, .. }),
                _ => false,
            },
            _ => panic!("{body}: {e:?}"),
        };
        assert_eq!(arg, body.contains("g("), "{body}");
    }
    assert_eq!(errors("    g((show) over A | B)"), ["call-over:fn-value-callee"]);
    assert_eq!(errors("    g(xs[0] over A | B)"), ["call-over:fn-value-callee"]);
    assert_eq!(errors("    g(((x) -> show(x)) over A | B)"), ["call-over:fn-value-callee"]);
    assert_eq!(errors("    g(f(x).h over A | B)"), ["call-over:fn-value-callee"]);
    assert_eq!(errors("    g(show over A | B, u)"), Vec::<&str>::new());
}
