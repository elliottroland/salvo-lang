//! [union-lift] [union-lift-needless] A value is wrapped into an arm, a subset or a free union
//! widens, and a `Str` is classified, implicitly in every position (a call, a function or an
//! operator alike). `::` is for re-wrapping the arms of one declared union as another's, and a
//! `::` that converts nothing is `union-lift:needless`. Returns, annotated `let`s and fields are
//! test data (`check/named_unions/lifting.sv`).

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

/// `f(3)` for `fn f(u: IntOrStr)` wraps the value into its arm; `3 ::` says nothing more.
#[test]
fn a_call_wraps_a_value_into_an_arm_implicitly() {
    assert!(ids(&program("    let _a = take(3)")).is_empty());
    assert!(ids(&program("    let _a = take(\"x\")")).is_empty());
    assert!(ids(&program("    let _a = take(u)")).is_empty());
    assert_eq!(ids(&program("    let _a = take(3 ::)")), ["union-lift:needless"]);
    assert!(ids(&program("    let _a = take(3 :: IntOrStr)")).is_empty());
}

/// Wrapping into an `Option` is implicit, at a call as anywhere.
#[test]
fn lifting_into_an_option_is_implicit() {
    assert!(ids(&program("    let _a = maybe(3)\n    let _b = maybe(None)\n    let _c = maybe(n)")).is_empty());
}

/// A nullable takes a value as an `Option` does.
#[test]
fn a_nullable_takes_a_value() {
    let src = format!(
        "{UNIONS}\neffect Hold {{ fn held() -> Int }}\nfn nullable(x: Int | Str | None) -> Int {{ return 1 }}\nfn handle(x: eff[Hold]?) -> Int {{ return 1 }}\n\
         fn probe(n: Int, h: eff[Hold]) -> Int {{\n    let _a = nullable(3)\n    let _b = nullable(None)\n    let _c = handle(h)\n    let _d = take(n)\n    return 0\n}}\n"
    );
    assert!(ids(&src).is_empty(), "{:?}", ids(&src));
}

/// Every argument wraps by itself, with or without another that has the union's type.
#[test]
fn every_argument_wraps_by_itself() {
    assert!(ids(&program("    let _a = both(u, 3)\n    let _b = both(\"x\", u)\n    let _c = both(3, \"x\")")).is_empty());
    assert_eq!(ids(&program("    let _c = both(1 ::, \"x\")")), ["union-lift:needless"]);
}

/// A struct is wrapped into the union holding it like any other value; `a ::` on the place copies
/// what the bare `a` would move, so it is no needless `::`.
#[test]
fn a_struct_is_wrapped_like_a_scalar() {
    let src = format!("{UNIONS}\nfn grab(v: AOrB) -> Int {{ return 1 }}\nfn probe(a: A, v: AOrB) -> Int {{\n    let _x = grab(a)\n    let _y = grab(v)\n    let _z = grab(a ::)\n    let _w = grab(A {{ n: 1 }} ::)\n    return 0\n}}\n");
    assert_eq!(ids(&src), ["union-lift:needless"]);
}

/// A handler construction and a call through a function value are calls too.
#[test]
fn constructions_and_function_values_wrap() {
    let src = format!(
        "{UNIONS}\neffect Hold {{ fn held() -> Int }}\nhandler Holding(v: IntOrStr) for Hold {{ fn held() -> Int {{ return 1 }} }}\n\
         fn probe(f: (IntOrStr) -> Int, u: IntOrStr) [use] -> Int {{\n    use Holding(3)\n    let _a = f(3)\n    let _b = f(u)\n    let _c = f(3 ::)\n    return 0\n}}\n"
    );
    assert_eq!(ids(&src), ["union-lift:needless"]);
}

/// A tagged value is a value of its union already.
#[test]
fn a_tagged_value_names_its_arm() {
    let src = format!("{UNIONS}\nfn judge(o: Outcome) -> Int {{ return 1 }}\nfn probe() -> Int {{\n    let _a = judge(Done 1)\n    let _b = judge(Failed \"x\")\n    return 0\n}}\n");
    assert!(ids(&src).is_empty(), "{:?}", ids(&src));
}

/// An operator is its call: the operands wrap as arguments do.
#[test]
fn an_operator_follows_the_same_rule() {
    let src = format!(
        "{UNIONS}\nfn eq(a: IntOrStr, b: IntOrStr) -> Bool {{ return true }}\n\
         fn probe(u: IntOrStr) -> Int {{\n    let _a = 1 == \"x\"\n    let _b = (1 :: IntOrStr) == \"x\"\n    let _c = u == 3\n    let _d = 3 == u\n    return 0\n}}\n"
    );
    assert!(ids(&src).is_empty(), "{:?}", ids(&src));
}

/// An implicit fill takes a function over the union, which wraps the value its position hands it.
#[test]
fn an_implicit_fill_may_wrap() {
    let src = format!(
        "{UNIONS}\nfn same(a: IntOrStr, b: IntOrStr) -> Bool {{ return true }}\n\
         fn needs(a: Int, b: Int, ?same: (Int, Int) -> Bool) -> Bool {{ return same(a, b) }}\n\
         fn probe() -> Int {{\n    let _x = needs(1, 2)\n    return 0\n}}\n"
    );
    assert!(ids(&src).is_empty(), "{:?}", ids(&src));
}

/// Re-wrapping the arms of one declared union as another's is the one conversion written `::`.
#[test]
fn a_rewrap_is_written() {
    let src = "type Integral = Int | Long\ntype Number = Int | Long | Float\nfn wide(n: Number) -> Int { return 1 }\n\
               fn probe(i: Integral) -> Int {\n    let _a = wide(i)\n    let _b = wide(i ::)\n    return 0\n}\n";
    assert_eq!(ids(src), ["call-resolve:no-overload"]);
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
