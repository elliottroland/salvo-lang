//! [fn-unique] The test-only measurement switch of the uniqueness rule: the
//! data under `tests/check_switched/fn_unique/` is checked with
//! `SALVO_FN_UNIQUE=1`. This binary holds the one test, so setting the
//! variable cannot reach another test.

use std::path::Path;

#[test]
fn two_functions_with_one_full_name_are_refused_under_the_switch() {
    std::env::set_var("SALVO_FN_UNIQUE", "1");
    salvo_testkit::data::check_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/check_switched/fn_unique"));
}
