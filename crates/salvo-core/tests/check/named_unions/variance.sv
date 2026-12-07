// [union-variance] A subset of a union is covariant where a type only reads it (a
// list, array, deque, set, sorted set, a map's or sorted map's value, a tuple,
// a struct whose fields only read it, a function's result) and invariant
// wherever it may be written: under a `Mut`, in a `Mut` field, in a map's
// key, in what the compiler cannot read. A function type's parameter is
// contravariant.

//--- list
fn sum(xs: List<Number>) [] -> Int { return 0 }
fn f(xs: List<Int | Long>) [] -> Int { return sum(xs) }

//--- list_under_mut_is_invariant
fn grow(xs: Mut List<Number>) [] -> None {}
fn f(xs: Mut List<Int | Long>) [] -> None {
    //~ error[call-resolve:no-overload]
    grow(xs)
}

//--- list_read_through_a_mut_binding
fn sum(xs: List<Number>) [] -> Int { return 0 }
fn f(xs: Mut List<Int | Long>) [] -> Int { return sum(xs) }

//--- list_narrower_is_not_wider
fn sum(xs: List<Int | Long>) [] -> Int { return 0 }
fn f(xs: List<Number>) [] -> Int {
    //~ error[call-resolve:no-overload]
    return sum(xs)
}

//--- array
fn sum(xs: Array<Number>) [] -> Int { return 0 }
fn f(xs: Array<Int | Long>) [] -> Int { return sum(xs) }

//--- array_under_mut_is_invariant
fn grow(xs: Mut Array<Number>) [] -> None {}
fn f(xs: Mut Array<Int | Long>) [] -> None {
    //~ error[call-resolve:no-overload]
    grow(xs)
}

//--- deque
fn sum(xs: Deque<Number>) [] -> Int { return 0 }
fn f(xs: Deque<Int | Long>) [] -> Int { return sum(xs) }

//--- deque_under_mut_is_invariant
fn grow(xs: Mut Deque<Number>) [] -> None {}
fn f(xs: Mut Deque<Int | Long>) [] -> None {
    //~ error[call-resolve:no-overload]
    grow(xs)
}

//--- set_keyed_by_the_ceiling
struct A { n: Int }
struct B { n: Int }
struct C { n: Int }
type Key = A | B | C {
    fn eq(x: Key, y: Key) -> Bool { return true }
    fn hash(x: Key) -> Long { return 1 }
    fn cmp(x: Key, y: Key) -> Int { return 0 }
}
fn count(xs: Set<Key>) [] -> Int { return 0 }
fn f(xs: Set<Key.A | B>) [] -> Int { return count(xs) }
fn sorted_count(xs: SortedSet<Key>) [] -> Int { return 0 }
fn g(xs: SortedSet<Key.A | B>) [] -> Int { return sorted_count(xs) }

//--- set_with_an_identity_of_its_own
struct A { n: Int }
struct B { n: Int }
struct C { n: Int }
type Key = A | B | C {
    fn eq(x: Key, y: Key) -> Bool { return true }
    fn hash(x: Key) -> Long { return 1 }
}
fn other_hash(x: Key) -> Long { return 2 }
fn count(xs: Set<Key>) [] -> Int { return 0 }
fn f(xs: Set<Key.A | B>(other_hash)) [] -> Int {
    //~ error[call-resolve:no-overload]
    return count(xs)
}

//--- set_under_mut_is_invariant
struct A { n: Int }
struct B { n: Int }
struct C { n: Int }
type Key = A | B | C {
    fn eq(x: Key, y: Key) -> Bool { return true }
    fn hash(x: Key) -> Long { return 1 }
}
fn grow(xs: Mut Set<Key>) [] -> None {}
fn f(xs: Mut Set<Key.A | B>) [] -> None {
    //~ error[call-resolve:no-overload]
    grow(xs)
}

//--- map_value
fn sum(xs: Map<Str, Number>) [] -> Int { return 0 }
fn f(xs: Map<Str, Int | Long>) [] -> Int { return sum(xs) }

//--- map_value_under_mut_is_invariant
fn grow(xs: Mut Map<Str, Number>) [] -> None {}
fn f(xs: Mut Map<Str, Int | Long>) [] -> None {
    //~ error[call-resolve:no-overload]
    grow(xs)
}

//--- map_key_is_invariant
struct A { n: Int }
struct B { n: Int }
struct C { n: Int }
type Key = A | B | C {
    fn eq(x: Key, y: Key) -> Bool { return true }
    fn hash(x: Key) -> Long { return 1 }
}
fn count(xs: Map<Key, Str>) [] -> Int { return 0 }
fn f(xs: Map<Key.A | B, Str>) [] -> Int {
    //~ error[call-resolve:no-overload]
    return count(xs)
}

//--- sorted_map_value
fn sum(xs: SortedMap<Str, Number>) [] -> Int { return 0 }
fn f(xs: SortedMap<Str, Int | Long>) [] -> Int { return sum(xs) }

//--- sorted_map_key_is_invariant
struct A { n: Int }
struct B { n: Int }
struct C { n: Int }
type Key = A | B | C {
    fn cmp(x: Key, y: Key) -> Int { return 0 }
}
fn count(xs: SortedMap<Key, Str>) [] -> Int { return 0 }
fn f(xs: SortedMap<Key.A | B, Str>) [] -> Int {
    //~ error[call-resolve:no-overload]
    return count(xs)
}

//--- option_until_it_is_a_subset_widens_with_a_conversion
fn sum(x: Number?) [] -> Int { return 0 }
fn f(x: (Int | Long)?) [] -> Int {
    //~ error[type-widen:explicit]
    return sum(x)
}

//--- tuple
fn sum(x: (Number, Str)) [] -> Int { return 0 }
fn f(x: (Int | Long, Str)) [] -> Int { return sum(x) }

//--- tuple_element_that_would_be_lifted_is_refused
fn sum(x: (Number, Str)) [] -> Int { return 0 }
fn f(x: (Int, Str)) [] -> Int {
    //~ error[call-resolve:no-overload]
    return sum(x)
}

//--- derived_struct
struct Box<T> { v: T }
fn sum(x: Box<Number>) [] -> Int { return 0 }
fn f(x: Box<Int | Long>) [] -> Int { return sum(x) }

//--- derived_struct_with_a_list
struct Bag<T> { items: List<T> }
fn sum(x: Bag<Number>) [] -> Int { return 0 }
fn f(x: Bag<Int | Long>) [] -> Int { return sum(x) }

//--- struct_with_a_mut_field_is_invariant
struct Cell<T> canbe Mut { v: Mut T }
fn sum(x: Cell<Number>) [] -> Int { return 0 }
fn f(x: Cell<Int | Long>) [] -> Int {
    //~ error[call-resolve:no-overload]
    return sum(x)
}

//--- struct_under_mut_is_invariant
struct Cell<T> canbe Mut { v: T }
fn grow(x: Mut Cell<Number>) [] -> None {}
fn f(x: Mut Cell<Int | Long>) [] -> None {
    //~ error[call-resolve:no-overload]
    grow(x)
}

//--- a_mut_inside_a_type_argument_is_invariant
struct Box<T> canbe Mut { v: T }
fn sum(x: List<Mut Box<Number>>) [] -> Int { return 0 }
fn f(x: List<Mut Box<Int | Long>>) [] -> Int {
    //~ error[call-resolve:no-overload]
    return sum(x)
}

//--- a_function_result_is_covariant
fn run(h: () -> Number) [] -> Int { return 0 }
fn narrow() [] -> Int | Long { return 1 }
fn f() [] -> Int { return run(narrow) }

//--- a_function_parameter_is_contravariant
fn run(h: (Int | Long) -> Int) [] -> Int { return 0 }
fn wide(n: Number) [] -> Int { return 0 }
fn f() [] -> Int { return run(wide) }

//--- a_function_parameter_is_not_covariant
fn run(h: (Number) -> Int) [] -> Int { return 0 }
fn narrow(n: Int | Long) [] -> Int { return 0 }
fn f() [] -> Int {
    //~ error[call-resolve:no-overload]
    return run(narrow)
}

//--- a_reply_is_invariant
fn answer(r: Reply<Number>) [] -> None {}
fn f(r: Reply<Int | Long>) [] -> None {
    //~ error[call-resolve:no-overload]
    answer(r)
}

//--- a_container_widened_is_never_written_through_a_new_binding
fn f(xs: List<Int | Long>) [] -> None {
    //~ error[var-let-infer:annotation-mismatch]
    let ys: Mut List<Number> = xs
    add(ys, 2.5 ::)
}

//--- a_mut_container_is_not_rebound_wider
fn f() [] -> None {
    let xs: Mut List<Int | Long> = Mut List()
    //~ error[var-let-infer:annotation-mismatch]
    let ys: Mut List<Number> = xs
    add(ys, 2.5 ::)
}

//--- a_container_of_one_arm_subsets_is_not_its_payloads
fn sum(xs: List<Int>) [] -> Int { return 0 }
fn f(xs: List<Number.Int>) [] -> Int {
    //~ error[call-resolve:no-overload]
    return sum(xs)
}

//--- a_container_of_one_arm_subsets_is_not_a_container_of_its_payloads_in_a_let
fn f(xs: List<Number.Int>) [] -> Int {
    //~ error[var-let-infer:annotation-mismatch]
    let ys: List<Int> = xs
    return size(ys)
}

//--- a_tuple_literal_with_an_optional_element
fn f() [] -> (Str?, Int) {
    let maybe: (Str?, Int) = ("here", 5)
    return maybe
}

//--- a_program_s_own_map_is_not_stds
struct Map<K, V> { f: (V) -> Int }
struct Bag<T> { items: Map<Str, T> }
fn call(b: Bag<Number>) [] -> Int { return 0 }
fn f(b: Bag<Int | Long>) [] -> Int {
    //~ error[call-resolve:no-overload]
    return call(b)
}

//--- a_parameter_no_field_mentions_is_invariant
struct Id<T> { raw: Int }
fn take(x: Id<Number>) [] -> Int { return 0 }
fn f(x: Id<Int | Long>) [] -> Int {
    //~ error[call-resolve:no-overload]
    return take(x)
}
