//! [union-lift] A value that is no union, passed where a union other than an
//! `Option` is expected at a call, a function or an operator alike, needs the
//! union's type already (or a subset of it), another argument that has it, or
//! `::`. Returns, annotated `let`s and fields lift as before; they are test data
//! (`check/named_unions/lifting.sv`).

fn ids(src: &str) -> Vec<&'static str> {
    salvo_testkit::front::check_main(src).ids().into_iter().filter(|id| !id.starts_with("var-unused")).collect()
}

const UNIONS: &str = "type IntOrStr = Int | Str
type Outcome = Done Int | Failed Str
struct A { n: Int }
struct B { s: Str }
type AOrB = A | B
fn take(u: IntOrStr) -> Int { return 1 }
fn maybe(x: Int?) -> Int { return 2 }
fn both(a: IntOrStr, b: IntOrStr) -> Int { return 3 }
";

fn program(body: &str) -> String {
    format!("{UNIONS}\nfn probe(u: IntOrStr, n: Int) -> Int {{\n{body}\n    return 0\n}}\n")
}

/// `f(3)` for `fn f(u: IntOrStr)` is refused, `f(3 ::)` and `f(u)` are not.
#[test]
fn a_call_takes_a_union_from_a_value_that_has_its_type_or_says_so() {
    assert_eq!(ids(&program("    let _a = take(3)")), ["union-lift:explicit"]);
    assert_eq!(ids(&program("    let _a = take(\"x\")")), ["union-lift:explicit"]);
    assert!(ids(&program("    let _a = take(3 ::)")).is_empty());
    assert!(ids(&program("    let _a = take(3 :: IntOrStr)")).is_empty());
    assert!(ids(&program("    let _a = take(u)")).is_empty());
}

/// Lifting into an `Option` stays implicit, at a call as anywhere.
#[test]
fn lifting_into_an_option_stays_implicit() {
    assert!(ids(&program("    let _a = maybe(3)\n    let _b = maybe(None)\n    let _c = maybe(n)")).is_empty());
}

/// A nullable is an `Option`: a value lifts into `A | B | None` and into `eff[Hold]?` implicitly,
/// where one lifts into the union itself only with `::`.
#[test]
fn a_nullable_is_an_option() {
    let src = format!(
        "{UNIONS}\neffect Hold {{ fn held() -> Int }}\nfn nullable(x: Int | Str | None) -> Int {{ return 1 }}\nfn handle(x: eff[Hold]?) -> Int {{ return 1 }}\n\
         fn probe(n: Int, h: eff[Hold]) -> Int {{\n    let _a = nullable(3)\n    let _b = nullable(None)\n    let _c = handle(h)\n    let _d = take(n)\n    return 0\n}}\n"
    );
    assert_eq!(ids(&src), ["union-lift:explicit"]);
}

/// Another argument that already has the union's type lets the other lift:
/// `(1 :: IntOrStr) == "x"` reads as `eq(IntOrStr, IntOrStr)`.
#[test]
fn another_argument_that_has_the_type_is_the_indication() {
    assert!(ids(&program("    let _a = both(u, 3)\n    let _b = both(\"x\", u)\n    let _c = both(1 ::, \"x\")")).is_empty());
    assert_eq!(ids(&program("    let _a = both(3, \"x\")")), ["union-lift:explicit", "union-lift:explicit"]);
}

/// A struct is lifted into the union holding it like any other value.
#[test]
fn a_struct_is_lifted_like_a_scalar() {
    let src = format!("{UNIONS}\nfn grab(v: AOrB) -> Int {{ return 1 }}\nfn probe(a: A, v: AOrB) -> Int {{\n    let _x = grab(a)\n    let _y = grab(v)\n    let _z = grab(a ::)\n    return 0\n}}\n");
    assert_eq!(ids(&src), ["union-lift:explicit"]);
}

/// A handler construction and a call through a function value are calls too.
#[test]
fn constructions_and_function_values_are_calls() {
    let src = format!(
        "{UNIONS}\neffect Hold {{ fn held() -> Int }}\nhandler Holding(v: IntOrStr) for Hold {{ fn held() -> Int {{ return 1 }} }}\n\
         fn probe(f: (IntOrStr) -> Int, u: IntOrStr) [use] -> Int {{\n    use Holding(3)\n    let _a = f(3)\n    let _b = f(u)\n    let _c = f(3 ::)\n    return 0\n}}\n"
    );
    assert_eq!(ids(&src), ["union-lift:explicit", "union-lift:explicit"]);
}

/// A tagged value is a value of its union already.
#[test]
fn a_tagged_value_names_its_arm() {
    let src = format!("{UNIONS}\nfn judge(o: Outcome) -> Int {{ return 1 }}\nfn probe() -> Int {{\n    let _a = judge(Done 1)\n    let _b = judge(Failed \"x\")\n    return 0\n}}\n");
    assert!(ids(&src).is_empty(), "{:?}", ids(&src));
}

/// An operator is its call: `1 == "x"` lifts both operands, `(1 :: IntOrStr) == "x"` one,
/// and `u == 3` none of the union.
#[test]
fn an_operator_is_held_to_the_same_rule() {
    let src = format!(
        "{UNIONS}\nfn eq(a: IntOrStr, b: IntOrStr) -> Bool {{ return true }}\n\
         fn probe(u: IntOrStr) -> Int {{\n    let _a = 1 == \"x\"\n    let _b = (1 :: IntOrStr) == \"x\"\n    let _c = u == 3\n    let _d = 3 == u\n    return 0\n}}\n"
    );
    assert_eq!(ids(&src), ["union-lift:explicit", "union-lift:explicit"]);
}

/// An implicit fill resolves the same way: a function that would lift the value its position
/// hands it into a union is no fit, and one over the arm itself is.
#[test]
fn an_implicit_fill_that_would_lift_is_no_fit() {
    let src = format!(
        "{UNIONS}\nfn same(a: IntOrStr, b: IntOrStr) -> Bool {{ return true }}\n\
         fn needs(a: Int, b: Int, ?same: (Int, Int) -> Bool) -> Bool {{ return same(a, b) }}\n\
         fn probe() -> Int {{\n    let _x = needs(1, 2)\n    return 0\n}}\n"
    );
    let found = ids(&src);
    assert_eq!(found.len(), 1, "{found:?}");
    let filled = format!("{src}\nfn same(a: Int, b: Int) -> Bool {{ return true }}\n");
    assert!(ids(&filled).is_empty(), "{:?}", ids(&filled));
}

/// A join passed straight to a call has no expected type to lift into (the arguments are typed
/// before the overload is chosen), so its branches need the tags, or the join a `::`.
#[test]
fn a_join_at_a_call_is_no_lift() {
    let src = "struct Done { n: Int }\nstruct Failed { why: Str }\ntype Outcome = Win Done | Loss Failed\n\
               fn judge(o: Outcome) -> Int { return 1 }\n\
               fn probe(c: Bool) -> Int {\n    let _a = judge(if c { Done { n: 1 } } else { Failed { why: \"x\" } })\n    \
               let _b = judge(if c { Win(Done { n: 1 }) } else { Loss(Failed { why: \"x\" }) })\n    return 0\n}\n";
    assert_eq!(ids(src), ["union-join:none", "call-resolve:no-overload"]);
}
