// [fn-unique] Two functions with one module, one namespace and one base name
// are an error, whatever their parameters and return types.

//--- same_name_two_parameter_lists
fn describe(n: Int) -> Int { return n }
//~ error[fn-unique:duplicate-name]
fn describe(s: Str) -> Int { return 0 }

//--- return_type_only_clash
fn make() -> Int { return 1 }
//~ error[fn-unique:duplicate-name]
fn make() -> Str { return "" }

//--- arity_only_clash
fn pair(n: Int) -> Int { return n }
//~ error[fn-unique:duplicate-name]
fn pair(n: Int, m: Int) -> Int { return n + m }

//--- a_namespace_tells_two_apart
namespace Ints {
    fn describe(n: Int) -> Int { return n }
}
namespace Strs {
    fn describe(s: Str) -> Int { return 0 }
}

//--- one_namespace_twice_is_an_error
namespace Shapes {
    fn area(n: Int) -> Int { return n }
    //~ error[fn-unique:duplicate-name]
    fn area(s: Str) -> Int { return 0 }
}

//--- dotted_heads_of_one_type_clash
struct A { n: Int }
fn A.size(a: A) -> Int { return a.n }
//~ error[fn-unique:duplicate-name]
fn A.size(a: A, extra: Int) -> Int { return a.n + extra }

//--- a_type_namespace_per_type_is_fine
struct A { n: Int }
struct B { n: Int }
fn A.size(a: A) -> Int { return a.n }
fn B.size(b: B) -> Int { return b.n }
fn go() -> Int { return size(A { n: 1 }) + size(B { n: 2 }) }

//--- an_exact_duplicate_keeps_the_older_error
fn same(n: Int) -> Int { return n }
//~ error[fn-overload-return:duplicate-fn]
fn same(m: Int) -> Int { return m }

//--- a_flat_name_beside_a_namespaced_one_is_two_names
fn size(n: Int) -> Int { return n }
namespace Box {
    fn size(n: Int) -> Int { return n }
}

//--- a_stamped_member_beside_a_written_one_of_other_parameters
struct A : Hashed<self> by auto/ {
    x: Int
}

//~ error[obligation-by:stamped-and-written]
fn A.hash(value: A, seed: Int) [] -> Long => value {
    return 0L
}

//--- a_constructor_pair_is_reported_once
struct Pool {
    size: Int
}

constructor fn Pool.new(n: Int) [] -> Pool {
    return Pool { size: n }
}

//~ error[ctor-fn:same-name]
constructor fn Pool.new(a: Int, b: Int) [] -> Pool {
    return Pool { size: a + b }
}

//--- an_exact_duplicate_then_a_third_differing_one
fn same(n: Int) -> Int { return n }
//~ error[fn-overload-return:duplicate-fn]
fn same(m: Int) -> Int { return m }
//~ error[fn-unique:duplicate-name]
fn same(s: Str) -> Int { return 0 }
