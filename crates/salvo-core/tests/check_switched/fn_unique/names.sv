// [fn-unique] Run with SALVO_FN_UNIQUE=1 (fn_unique_switch.rs).

//--- same_name_two_parameter_lists
fn describe(n: Int) -> Int { return n }
//~ error[fn-unique:duplicate-name]
fn describe(s: Str) -> Int { return 0 }

//--- a_namespace_tells_two_apart
namespace Ints {
    fn describe(n: Int) -> Int { return n }
}
namespace Strs {
    fn describe(s: Str) -> Int { return 0 }
}

//--- an_exact_duplicate_is_the_older_error
fn same(n: Int) -> Int { return n }
//~ error[fn-overload-return:duplicate-fn]
fn same(m: Int) -> Int { return m }

//--- return_type_only_overloads_clash
fn make() -> Int { return 1 }
//~ error[fn-unique:duplicate-name]
fn make() -> Str { return "" }

//--- a_flat_name_beside_a_namespaced_one_is_two_names
fn size(n: Int) -> Int { return n }
namespace Box {
    fn size(n: Int) -> Int { return n }
}
