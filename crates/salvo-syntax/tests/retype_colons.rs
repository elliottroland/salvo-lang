//! [qual-retype] The re-typing is spelled `e :: List` and `place ::= List`:
//! where each form parses, what it binds against, and what still reads a
//! single `:` (pairs, `type!`, `proj!`, deduction clauses).

use salvo_syntax::ast::{BinaryOp, Expr, Item, RetypeKind, Stmt, StructLitFieldKind, Sugar};

fn parse(body: &str) -> (Vec<Stmt>, Vec<&'static str>) {
    let source = format!("fn f() {{\n{body}\n}}\n");
    let (module, diagnostics) = salvo_syntax::parse_module(&source);
    let errors = diagnostics.iter().filter(|d| d.is_error()).map(|d| d.id.unwrap_or("<no id>")).collect();
    let stmts = match module.items.into_iter().next() {
        Some(Item::Fn(f)) => f.body.map(|b| b.stmts).unwrap_or_default(),
        _ => Vec::new(),
    };
    (stmts, errors)
}

/// The ids of the errors `body` reports, as the statements of a fn.
fn errors(body: &str) -> Vec<&'static str> {
    parse(body).1
}

/// The fn body's only statement, parsed clean.
fn stmt(body: &str) -> Stmt {
    let (mut stmts, errors) = parse(body);
    assert!(errors.is_empty(), "{body}: {errors:?}");
    assert_eq!(stmts.len(), 1, "{body}: {stmts:?}");
    stmts.remove(0)
}

/// The value of the fn body's only statement, parsed clean.
fn value(body: &str) -> Expr {
    match stmt(body) {
        Stmt::Let { value, .. } => value,
        Stmt::Expr(e) => e,
        other => panic!("{body}: {other:?}"),
    }
}

fn dropped(e: &Expr) -> (&Expr, Vec<String>) {
    let Expr::Retype { subject, retype, .. } = e else { panic!("not a re-typing: {e:?}") };
    let RetypeKind::Drop(refs) = &retype.kind else { panic!("not a drop: {retype:?}") };
    (subject, refs.iter().map(|r| r.name.name.clone()).collect())
}

fn call_args(e: &Expr) -> &[Expr] {
    let Expr::Call { args, .. } = e else { panic!("not a call: {e:?}") };
    args
}

#[test]
fn the_postfix_and_the_statement_parse() {
    let e = value("    let a = x :: -Ok");
    let (subject, names) = dropped(&e);
    assert!(matches!(subject, Expr::Ident(i) if i.name == "x"));
    assert_eq!(names, ["Ok"]);
    let e = value("    let a = x :: NonEmpty List");
    let Expr::Retype { retype, .. } = &e else { panic!("{e:?}") };
    assert!(matches!(&retype.kind, RetypeKind::Keep(refs) if refs.len() == 2));
    let Stmt::Retype { target, retype, .. } = stmt("    x ::= -Ok -Mut") else { panic!() };
    assert!(matches!(target, Expr::Ident(i) if i.name == "x"));
    assert!(matches!(&retype.kind, RetypeKind::Drop(refs) if refs.len() == 2));
    let Stmt::Retype { target, .. } = stmt("    h.result ::= -Ok") else { panic!() };
    assert!(matches!(target, Expr::Field { .. }));
}

#[test]
fn place_equals_place_retyped_is_an_assignment() {
    // [qual-retype] Written out, it is the assignment it is: the checker,
    // not the parser, reads it as a re-typing of the place.
    let Stmt::Assign { target, value: Expr::Retype { subject, retype, .. }, .. } = stmt("    p = p :: -Q") else { panic!() };
    assert!(matches!(target, Expr::Ident(i) if i.name == "p"));
    assert!(matches!(&*subject, Expr::Ident(i) if i.name == "p"));
    assert!(matches!(&retype.kind, RetypeKind::Drop(_)));
    assert!(matches!(stmt("    p = q :: -Q"), Stmt::Assign { .. }));
}

#[test]
fn the_retyping_statement_is_lowered_to_the_assignment() {
    // [qual-retype] [syntax-lowered] `place ::= L` is `place = place :: L`,
    // its `Retype` spanning the statement, and prints back as written.
    let source = "fn f() {\n    h.result ::= -Ok\n    p ::=\n}\n";
    let (mut module, diagnostics) = salvo_syntax::parse_module(source);
    assert!(diagnostics.iter().all(|d| !d.is_error()), "{diagnostics:?}");
    salvo_syntax::desugar::lower_sugar(&mut module);
    assert!(salvo_syntax::desugar::written_sugar(&mut module).is_none());
    let Some(Item::Fn(f)) = module.items.first() else { panic!() };
    let stmts = &f.body.as_ref().unwrap().stmts;
    for (s, kind) in stmts.iter().zip(["drop", "bare"]) {
        let Stmt::Assign { target, value: Expr::Retype { subject, retype, span: rspan }, span } = s else { panic!("{s:?}") };
        assert_eq!(**subject, *target);
        assert_eq!(rspan, span);
        assert_eq!(matches!(retype.kind, RetypeKind::Expected), kind == "bare");
    }
    let printed = salvo_syntax::print::print_module(&module).text;
    assert!(printed.contains("// desugared from `h.result ::= -Ok`"), "{printed}");
    assert!(printed.contains("h.result = h.result :: -Ok"), "{printed}");
}

#[test]
fn a_retyped_argument_is_one_argument() {
    let e = value("    g(x :: -Ok)");
    let args = call_args(&e);
    assert_eq!(args.len(), 1);
    assert_eq!(dropped(&args[0]).1, ["Ok"]);
    let e = value("    g(x :: -Ok, y)");
    assert_eq!(call_args(&e).len(), 2);
}

#[test]
fn a_pair_value_may_be_a_retyping() {
    let e = value("    f(a: b :: -Q)");
    let args = call_args(&e);
    assert_eq!(args.len(), 1);
    let Expr::Sugar(sugar) = &args[0] else { panic!("{:?}", args[0]) };
    let Sugar::Pair { key, value: v, .. } = &**sugar else { panic!("{sugar:?}") };
    assert!(matches!(key, Expr::Ident(i) if i.name == "a"));
    assert_eq!(dropped(v).1, ["Q"]);
    // A single `:` at the top of an argument is still the pair's.
    let e = value("    f(a: b)");
    assert!(matches!(&call_args(&e)[0], Expr::Sugar(s) if matches!(**s, Sugar::Pair { .. })));
}

#[test]
fn a_struct_literal_field_may_be_a_retyping() {
    let e = value("    let a = P { a: x :: -Q }");
    let Expr::StructLit { fields, .. } = &e else { panic!("{e:?}") };
    let StructLitFieldKind::Named { value, .. } = &fields[0].kind else { panic!() };
    assert_eq!(dropped(value).1, ["Q"]);
}

#[test]
fn the_retyping_is_the_loosest_operator() {
    let e = value("    let a = a + b :: -Q");
    let (subject, _) = dropped(&e);
    assert!(matches!(subject, Expr::Binary { op: BinaryOp::Add, .. }));
    let e = value("    let a = x ?: y :: -Q");
    let (subject, _) = dropped(&e);
    assert!(matches!(subject, Expr::Elvis { .. }));
    let e = value("    let a = (x :: -Ok) is Int");
    assert!(matches!(e, Expr::Is { .. }));
}

#[test]
fn a_retyping_after_an_over_clause_is_refused() {
    assert_eq!(errors("    let a = f(u) over Int | Str :: -Ok"), ["call-over:trailing"]);
    assert_eq!(errors("    let a = g(f(u) over Int | Str :: -Ok)"), ["call-over:trailing"]);
    // `?::` after a part ending in `?`: the type's `?`, then a re-typing.
    assert_eq!(errors("    let a = f(u) over Str?:: -Ok"), ["call-over:trailing"]);
    assert_eq!(errors("    let a = f(u) over Str? :: -Ok"), ["call-over:trailing"]);
    // Inside `assert!` too.
    assert_eq!(errors("    assert!(f(u) over Bool | Str :: -Ok)"), ["call-over:trailing"]);
}

#[test]
fn picks_and_safe_links_are_unaffected() {
    assert!(matches!(value("    let a = x ?: y"), Expr::Elvis { .. }));
    assert!(matches!(value("    let a = x?.y"), Expr::SafeNav { .. }));
    assert!(matches!(value("    let a = x ?> f(_)"), Expr::SafePipe { .. }));
    // `?::` is no pick: a `?` and a `::`, which nothing here reads.
    assert_eq!(errors("    let a = x ?:: y"), ["syntax-expected:expression"]);
    assert_eq!(errors("    let a = x?::"), ["syntax-expected:expression"]);
}

#[test]
fn a_block_may_open_with_a_retyping() {
    // `ident:` opens a struct literal; `ident ::` does not.
    let Expr::Block { body, .. } = value("    let a = {\n        x :: -Q\n    }") else { panic!() };
    assert!(matches!(&body.stmts[..], [Stmt::Expr(Expr::Retype { .. })]));
}

#[test]
fn type_and_proj_keep_their_colon() {
    assert!(matches!(value("    type!(p: Int)"), Expr::TypeAssert { ty: Some(_), .. }));
    assert!(matches!(value("    proj!(p: a b)"), Expr::ProjAssert { roots: Some(_), .. }));
    // `assert!(x: T)` is no re-typing: a parse error that names `type!`.
    assert_eq!(errors("    assert!(x: Int)"), ["type-assert:in-assert"]);
    assert_eq!(errors("    assert!(f(u) over Bool | Str: -Ok)"), ["type-assert:in-assert"]);
    let Expr::Assert { cond, .. } = value("    assert!((x :: -Ok) is Int)") else { panic!() };
    assert!(matches!(*cond, Expr::Is { .. }));
}

#[test]
fn the_old_spellings_are_parse_errors() {
    // A lone `:` starts nothing in a statement or after an operand, and `:=`
    // is a `:` then an `=`.
    for (body, id) in [
        ("    let a = x: -Ok", "syntax-expected:expression"),
        ("    let a = x: NonEmpty", "syntax-expected:expression"),
        ("    g((x: -Ok))", "syntax-expected:token"),
        ("    x := -Ok", "syntax-expected:expression"),
        ("    p = p: -Q", "syntax-expected:expression"),
        ("    let a = (x: Int)", "syntax-expected:token"),
    ] {
        assert_eq!(errors(body), [id], "{body}");
    }
}

#[test]
fn deduction_clauses_and_refinements_keep_their_colon() {
    let source = "fn f(p: Mut P, xs: List<Int>) -> None => p: -Mut, xs: +NonEmpty {}\n\
                  platform type D<T> canbe Mut {\n    refn add_last(d: Mut D<T>, elem: T) => d: +NonEmpty\n}\n";
    let (_, diagnostics) = salvo_syntax::parse_module(source);
    assert!(diagnostics.iter().all(|d| !d.is_error()), "{diagnostics:?}");
}

fn retype_kind(e: &Expr) -> &RetypeKind {
    let Expr::Retype { retype, .. } = e else { panic!("not a re-typing: {e:?}") };
    &retype.kind
}

#[test]
fn the_bare_form_ends_where_no_list_starts() {
    // [qual-retype] Before `)`, `,`, an operator or the end of the line.
    let e = value("    f(x ::)");
    let args = call_args(&e);
    assert_eq!(args.len(), 1);
    assert!(matches!(retype_kind(&args[0]), RetypeKind::Expected));
    let e = value("    f(x ::, y)");
    let args = call_args(&e);
    assert_eq!(args.len(), 2);
    assert!(matches!(retype_kind(&args[0]), RetypeKind::Expected));
    assert!(matches!(retype_kind(&value("    let n: Int = read() ::")), RetypeKind::Expected));
    // At a line end it never reads the next line, inside brackets too.
    let (stmts, errs) = parse("    let n: Int = read() ::\n    Foo(1)");
    assert!(errs.is_empty(), "{errs:?}");
    assert_eq!(stmts.len(), 2);
    let (_, errs) = parse("    f(x ::\n        Foo(1))");
    assert_eq!(errs.first(), Some(&"syntax-expected:token"));
}

#[test]
fn a_minus_or_plus_starts_a_list_and_an_operator_does_not() {
    assert_eq!(dropped(&value("    let a = x :: -Ok")).1, ["Ok"]);
    assert_eq!(errors("    let a = x :: +Ok"), ["qual-retype:reapply"]);
    // An operator after `::` leaves the bare form, which ends the
    // expression: the loosest operator takes no operand to its right.
    let (stmts, errs) = parse("    let a = x :: == y");
    assert_eq!(errs, ["syntax-expected:expression"]);
    assert!(matches!(&stmts[..], [Stmt::Let { value, .. }, ..] if matches!(retype_kind(value), RetypeKind::Expected)));
    let (stmts, errs) = parse("    let a = x :: * 2");
    assert_eq!(errs, ["syntax-expected:expression"]);
    assert!(matches!(&stmts[..], [Stmt::Let { value, .. }, ..] if matches!(retype_kind(value), RetypeKind::Expected)));
}

#[test]
fn a_written_type_of_any_shape_follows_the_colons() {
    for (body, shown) in [
        ("    let a = x :: Ok Int | Err Str | Timeout", "x :: Ok Int | Err Str | Timeout"),
        ("    let a = x :: Int?", "x :: Int?"),
        ("    let a = x :: Ok (A | B)", "x :: Ok (A | B)"),
        ("    let a = x :: \"a\" | \"b\"", "x :: \"a\" | \"b\""),
        ("    let a = x :: -1 | 2", "x :: -1 | 2"),
        ("    let a = x :: (Int, Str)", "x :: (Int, Str)"),
        ("    let a = x :: None | Int", "x :: None | Int"),
    ] {
        let e = value(body);
        assert!(matches!(retype_kind(&e), RetypeKind::To(_)), "{body}: {e:?}");
        assert_eq!(salvo_syntax::print::expr_text(&e), shown);
    }
    // A run of names is a keep list, which the checker may read as a
    // written type.
    assert!(matches!(retype_kind(&value("    let a = x :: Positive Int")), RetypeKind::Keep(refs) if refs.len() == 2));
    // The union reads on: a pipeline after one needs brackets.
    let e = value("    let a = x :: Int | f");
    assert!(matches!(retype_kind(&e), RetypeKind::To(_)));
    assert_eq!(salvo_syntax::print::expr_text(&value("    f(x ::)")), "f(x ::)");
}

#[test]
fn a_conversion_assigned_back_stays_an_assignment() {
    assert!(matches!(stmt("    p = p :: A | B"), Stmt::Assign { .. }));
    assert!(matches!(stmt("    p = p ::"), Stmt::Assign { .. }));
    let Stmt::Retype { retype, .. } = stmt("    p ::=") else { panic!() };
    assert!(matches!(retype.kind, RetypeKind::Expected));
    let Stmt::Retype { retype, .. } = stmt("    p ::= A | B") else { panic!() };
    assert!(matches!(retype.kind, RetypeKind::To(_)));
}

#[test]
fn a_keep_list_ends_before_a_safe_operator() {
    // `?>` and `??` start an operator, not an optional type: the keep list
    // is `NonEmpty List`, as before `?:` and `?.`, and the operator after the
    // loosest one needs brackets.
    for body in ["    let a = x :: NonEmpty List ?> f(_)", "    let a = x :: NonEmpty List ?? y"] {
        let (stmts, errs) = parse(body);
        assert_eq!(errs, ["syntax-expected:expression"], "{body}");
        let Some(Stmt::Let { value, .. }) = stmts.first() else { panic!("{body}: {stmts:?}") };
        assert!(matches!(retype_kind(value), RetypeKind::Keep(refs) if refs.len() == 2), "{body}: {value:?}");
    }
    let e = value("    let a = (x :: NonEmpty List) ?> f(_)");
    assert!(matches!(e, Expr::SafePipe { .. }), "{e:?}");
}

#[test]
fn an_unwrap_form_is_a_parse_error() {
    // [union-arm-reading] A narrowed name is its written arm: `U.*` is no expression, so no `::`
    // list reads the arms of a union out of it. (`x :: -Tag` parses as a claim drop; the checker
    // refuses a tag there, `qual-retype:tag-not-claim`.)
    assert_eq!(errors("    let a = x :: -Expr.*"), ["syntax-expected:expression"]);
    assert_eq!(errors("    let a = x :: Expr.*"), ["syntax-expected:expression"]);
    assert_eq!(errors("    let a = Expr.*"), ["syntax-expected:identifier"]);
}
