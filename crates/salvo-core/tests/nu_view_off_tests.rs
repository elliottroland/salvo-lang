//! The view listing hook is off unless `SALVO_NU_VIEW` names a file.

#[test]
fn a_default_run_writes_nothing() {
    assert!(std::env::var_os("SALVO_NU_VIEW").is_none());
    assert!(!salvo_core::nu_view::enabled());
    assert!(!salvo_core::nu_view::refuse());
    let checked = salvo_testkit::front::check(&[("main.sv", "fn f(r: Result<Int, Str>) [] -> Int {\n    if r is Ok {\n        return r + 1\n    }\n    return 0\n}\n")]);
    assert!(checked.errors().is_empty(), "{:?}", checked.errors());
}
