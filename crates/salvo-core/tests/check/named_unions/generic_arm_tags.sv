// [union-generic-arm-tag] A bare generic arm is named by its generated tag, with no type arguments.

//--- is_names_a_generic_arm_by_its_tag
type U = List<Int> | Map<Str, Int> | Str

fn first(u: U) -> Int {
    if u is List xs {
        return size(xs)
    }
    if u is Map m {
        return size(m)
    }
    return 0
}

//--- the_type_test_still_works
type U = List<Int> | Map<Str, Int> | Str

fn count(u: U) -> Int {
    if u is List<Int> xs {
        return size(xs)
    }
    return 0
}

//--- when_heads_name_generic_arms
type U = List<Int> | Map<Str, Int> | Str

fn measure(u: U) -> Int {
    when u {
        is List xs {
            return size(xs)
        }
        is Map m {
            return size(m)
        }
        is Str _ {
            return 0
        }
    }
}

//--- let_binds_a_generic_arm_narrowed_or_declared
type U = List<Int> | Map<Str, Int> | Str

fn declared(u: U.List) -> Int {
    let List xs = u
    return size(xs)
}
fn narrowed(u: U) -> Int {
    if u is List {
        let List xs = u
        return size(xs)
    }
    return 0
}

//--- let_refuses_a_generic_arm_on_the_whole_union
type U = List<Int> | Map<Str, Int> | Str

fn whole(u: U) -> Int {
    //~ error[let-arm:not-the-arm]
    let List xs = u
    return size(xs)
}
fn other(u: U.Map) -> Int {
    //~ error[let-arm:not-the-arm]
    let List xs = u
    return size(xs)
}

//--- a_chain_reaches_a_generic_arm_in_a_payload
type Inner = List<Int> | Str
type R = Ok Inner | Err Str

fn deep(r: R) -> Int {
    if r is Ok List xs {
        return size(xs)
    }
    return 0
}

//--- a_bare_generic_name_off_a_union_still_needs_its_arguments
type U = List<Int> | Str

fn plain(xs: List<Int>) -> Int {
    //~ error[qual-value-arg:type-arg-count]
    if xs is List {
        return 1
    }
    return 0
}

//--- a_name_no_arm_is_refused
type U = List<Int> | Str

fn missing(u: U) -> Int {
    //~ error[is-union:no-arm-matches]
    //~ error[qual-value-arg:type-arg-count]
    if u is Map {
        return 1
    }
    return 0
}
