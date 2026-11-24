//! [proj-root-slot] [proj-anchor] `ir::sig`: the facts a signature states
//! about roots, read off the IR's types, over named std signatures and a
//! few user ones.

use salvo_core::ir::sig::{self, Sig};
use salvo_core::ir::{Decl, FnDecl, InterfaceDecl, Program, StructDecl};

const SRC: &str = r#"
struct Player canbe Mut { name: Str, hp: Int }

struct Window<T>(d) {
    items: proj(d) List<T>
}

struct Pair<T, U>(a, b) {
    left: proj(a) T
    right: proj(b) U
    count: Int
}

fn pick<T>(a: proj(?r) T, b: proj(?r) T, first: Bool) -> proj(?r) T {
    return todo!()
}

fn window<T>(d: List<T>) -> Window<T>(d) {
    return Window { items: d }
}

fn pair<T, U>(xs: List<T>, ys: List<U>) -> Pair<List<T>, List<U>>(xs, ys) {
    return Pair { left: xs, right: ys, count: 0 }
}

fn peek<T>(w: Window<T>(d), d: List<T>) -> Int {
    return 0
}

fn heal(squad: Mut List<Mut Player>, p: proj(squad) Mut Player) -> None {
    p.hp = 10
}

fn fmt(n: Int) -> Str => n {
    return ""
}

effect Keep {
    fn keep<T>(x: proj(?k) T) -> Str => x
    fn show(v: Int, ?fmt: (Int) -> Str) -> Str => v
}

fn main() -> None {
}
"#;

fn ir() -> Program {
    let program = salvo_testkit::front::clean_program("kt", &[("main.sv", SRC)]);
    let symbols = salvo_core::Symbols::collect(&program);
    let resolution = salvo_core::resolve(&program);
    let checked = salvo_testkit::front::check_with("kt", &program, &resolution, &symbols);
    assert!(!checked.errors.iter().any(|d| d.is_error()), "{:?}", checked.errors.iter().map(|d| &d.message).collect::<Vec<_>>());
    let (ir, errors) = salvo_core::ir::build_program(&program, &symbols, &resolution, &checked, None);
    assert!(errors.is_empty(), "{errors:?}");
    ir
}

/// The fn `name` of `module` whose first parameter's type starts with
/// `first` and that has a body.
fn fn_named<'a>(ir: &'a Program, module: &str, name: &str, first: &str) -> &'a FnDecl {
    ir.modules
        .iter()
        .filter(|m| m.path.to_string() == module)
        .flat_map(|m| &m.decls)
        .find_map(|d| match d {
            Decl::Fn(f) if f.name == name && f.body.is_some() && f.params.get(f.effect_params).is_some_and(|p| p.ty.to_string().starts_with(first)) => Some(f),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no `{name}` in `{module}` over `{first}`"))
}

fn struct_named<'a>(ir: &'a Program, name: &str) -> &'a StructDecl {
    ir.modules.iter().flat_map(|m| &m.decls).find_map(|d| match d {
        Decl::Struct(s) if s.name == name => Some(s),
        _ => None,
    }).unwrap_or_else(|| panic!("no struct `{name}`"))
}

fn interface_named<'a>(ir: &'a Program, name: &str) -> &'a InterfaceDecl {
    ir.modules.iter().flat_map(|m| &m.decls).find_map(|d| match d {
        Decl::Interface(i) if i.name == name => Some(i),
        _ => None,
    }).unwrap_or_else(|| panic!("no effect `{name}`"))
}

fn slotted(f: &FnDecl) -> Vec<&str> {
    f.type_params.iter().filter(|t| !t.effect && sig::slot_over(Sig::of(f), &t.name)).map(|t| t.name.as_str()).collect()
}

/// The parameters' names at `ixs`.
fn names(f: &FnDecl, ixs: &[usize]) -> Vec<String> {
    ixs.iter().map(|i| f.params[*i].local.0.clone()).collect()
}

fn pairs(f: &FnDecl, ixs: &[(usize, usize)]) -> Vec<(String, String)> {
    ixs.iter().map(|(a, b)| (f.params[*a].local.0.clone(), f.params[*b].local.0.clone())).collect()
}

#[test]
fn slot_over_reads_the_slot_written_over_a_variable() {
    let ir = ir();
    // [proj-struct-rooted-field] An adaptor's `next(m: Mut Mapping<It, T,
    // U, [E]>(?i, ?e))`: its slots are the struct's roots, none over a
    // variable (the Rust backend reads `T` as under the handed `?e`).
    assert!(slotted(fn_named(&ir, "std.core.seq", "next", "Mut Mapping<")).is_empty());
    // `pick(a: proj(?r) T, b: proj(?r) T, first: Bool) -> proj(?r) T`.
    assert_eq!(slotted(fn_named(&ir, "main", "pick", "")), ["T"]);
    // `next(p: Mut ListIter<T>(?l))`: `?l` is the struct's root, no slot
    // over `T`; nor over `filter`'s `List<T>` or `get`'s.
    assert!(slotted(fn_named(&ir, "std.core.list", "next", "Mut ListIter<")).is_empty());
    assert!(slotted(fn_named(&ir, "std.core.seq", "filter", "List<")).is_empty());
    assert!(slotted(fn_named(&ir, "std.core.list", "get", "List<")).is_empty());
    // `each_mut(it: Mut It(?i), …)`: a rooted variable.
    assert!(slotted(fn_named(&ir, "std.core.seq", "each_mut", "Mut It")).contains(&"It"));
    // No slot: `window(d: List<T>)`.
    assert!(slotted(fn_named(&ir, "main", "window", "")).is_empty());
    // An effect member's own variable.
    let keep = interface_named(&ir, "Keep");
    assert!(sig::slot_over(Sig::of_member(&keep.members[0]), "T"));
}

#[test]
fn ref_anchors_name_each_handle_s_container() {
    let ir = ir();
    let heal = fn_named(&ir, "main", "heal", "");
    assert_eq!(pairs(heal, &sig::ref_anchors(Sig::of(heal))), [("p".to_string(), "squad".to_string())]);
    // A slot is the caller's root: `pick`'s `proj(?r) T` anchors nothing.
    let pick = fn_named(&ir, "main", "pick", "");
    assert!(sig::ref_anchors(Sig::of(pick)).is_empty());
    let get = fn_named(&ir, "std.core.list", "get", "List<");
    assert!(sig::ref_anchors(Sig::of(get)).is_empty());
}

#[test]
fn view_anchors_name_the_parameter_a_view_s_root_is() {
    let ir = ir();
    let peek = fn_named(&ir, "main", "peek", "");
    assert_eq!(pairs(peek, &sig::view_anchors(Sig::of(peek))), [("w".to_string(), "d".to_string())]);
    // A slot root (`ListIter<…>(?l)`) names no parameter.
    let next = fn_named(&ir, "std.core.list", "next", "Mut ListIter<");
    assert!(sig::view_anchors(Sig::of(next)).is_empty());
    let window = fn_named(&ir, "main", "window", "");
    assert!(sig::view_anchors(Sig::of(window)).is_empty());
}

#[test]
fn ret_roots_name_the_parameters_a_result_struct_s_roots_are() {
    let ir = ir();
    let window = fn_named(&ir, "main", "window", "");
    assert_eq!(names(window, &sig::ret_roots(Sig::of(window))), ["d"]);
    let pair = fn_named(&ir, "main", "pair", "");
    assert_eq!(names(pair, &sig::ret_roots(Sig::of(pair))), ["xs", "ys"]);
    // `iter(list) -> Mut ListIter<proj(?root) T>(list)`.
    let iter = fn_named(&ir, "std.core.list", "iter", "List<");
    assert_eq!(names(iter, &sig::ret_roots(Sig::of(iter))), ["list"]);
    // A projection result names no struct root: `get`'s `proj(list) …`.
    let get = fn_named(&ir, "std.core.list", "get", "List<");
    assert!(sig::ret_roots(Sig::of(get)).is_empty());
    // A slot root is no parameter: `next`'s `Emitted (proj(?l) …) | Finished`.
    let next = fn_named(&ir, "std.core.list", "next", "Mut ListIter<");
    assert!(sig::ret_roots(Sig::of(next)).is_empty());
}

#[test]
fn field_root_slots_index_the_struct_s_declared_roots() {
    let ir = ir();
    let root_slots = |s: &str, f: &str| {
        let d = struct_named(&ir, s);
        sig::field_root_slots(d, d.fields.iter().find(|x| x.name == f).unwrap())
    };
    assert_eq!(root_slots("ListIter", "items"), [0]);
    assert_eq!(root_slots("ListIter", "at"), Vec::<usize>::new());
    assert_eq!(root_slots("Window", "items"), [0]);
    assert_eq!(root_slots("Pair", "left"), [0]);
    assert_eq!(root_slots("Pair", "right"), [1]);
    assert_eq!(root_slots("Pair", "count"), Vec::<usize>::new());
    assert_eq!(root_slots("Player", "hp"), Vec::<usize>::new());
}

/// [proj-root-slot] A struct root written as a slot in two places, and
/// named by no projection, reaches the IR as a slot in both: std's sorted
/// map step answers entries rooted where its iterator is.
#[test]
fn a_struct_root_slot_named_twice_keeps_its_links() {
    let ir = ir();
    let next = fn_named(&ir, "std.core.sorted", "next", "Mut SortedMapEntriesIter<");
    assert_eq!(next.params[next.effect_params].ty.to_string(), "Mut SortedMapEntriesIter<K, V>(?m)");
    assert_eq!(next.ret.to_string(), "MapEntry<K, V>(?m) | Finished");
}

/// [implicit-param] An effect member counts its trailing implicits, as a
/// fn does.
#[test]
fn a_member_counts_its_implicit_parameters() {
    let ir = ir();
    let keep = interface_named(&ir, "Keep");
    assert_eq!(keep.members[0].implicit_params, 0);
    assert_eq!(keep.members[1].implicit_params, 1);
    assert_eq!(keep.members[1].params.len(), 2);
}
