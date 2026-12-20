//! [call-resolve] What is left of the collection tests
//! once their diagnostics became test data, `tests/check/collections/`
//! (TESTS.md T1): a test of the checker's `local_calls` table, over the real
//! std, and one diagnostic test kept on its old prelude, which says why.

use std::path::Path;

use salvo_core::{check_program, resolve, Program, SourceSet, Symbols};

/// [call-resolve] A **local** holding a function outranks a same-named
/// effect member.
///
/// Reproduced 2026-09-13 as a latent defect: `Symbols::effect_of_fn` is a
/// program-wide name map with no notion of scope or locals, and both
/// emitters asked it first — so a program declaring
/// `effect Sink { fn keep(...) }` made std's
/// `filter(it, keep: (T) -> Bool)` emit an effect dispatch for its own
/// parameter, surfacing as "no handler for effect `Sink`" *from inside
/// `core/seq.sv`*. The checker always had the precedence right; the fix
/// records its decision (`Checked::local_calls`) so the emitters agree.
///
/// Checked here rather than in a backend crate because the record is the
/// checker's: an emitter test would only see the symptom.
#[test]
fn a_fn_typed_local_outranks_a_same_named_effect_member() {
    let src = "effect Sink {\n    fn keep(n: Int) -> None\n}\n\n\
               fn apply(keep: (Int) -> Bool, x: Int) -> Bool => keep, x {\n    \
               return keep(x)\n}\n";
    let out = salvo_testkit::front::check_main(src);
    let errors = out.errors();
    assert!(errors.is_empty(), "expected no errors, got: {errors:#?}");
    let user = out.program.files.iter().position(|f| !f.is_std).expect("main.sv");
    assert_eq!(
        out.checked.calls.iter().filter(|(k, c)| k.file() >= user && matches!(c.callee, salvo_core::Callee::Local { .. })).count(),
        1,
        "the call to the `keep` parameter should be recorded as a local call, \
         so the emitters do not dispatch it as an effect member"
    );
}

/// [linear-generics] Linear values can never be keys, and this costs no new
/// rule: the constructors declare no `<T canbe linear>`, so the existing
/// instantiation ban refuses them. Worth a test because the *reason* is
/// specific — a set would silently drop a duplicate, discharging an
/// obligation by data-dependent control flow the checker cannot see.
//
// Kept on the old prelude: over the real std, the one `Set(h)` also reports
// `implicit-resolve:no-fit` (no `hash` for `Handle`; its `eq` is not
// reported again since 2026-10-30) and the variadic refusal beside the two
// `linear-generics` errors: one mistake, several diagnostics (ROADMAP 0ar).
#[test]
fn a_linear_element_is_refused_by_the_instantiation_ban() {
    let ids = error_ids(
        "linear struct Handle {\n    id: Int\n}\n\n\
         fn close(h: Handle) -> None => !h {\n}\n\n\
         fn probe() -> Int {\n    let h = Handle { id: 1 }\n    let s = Set(h)\n    \
         return size(s)\n}\n",
    );
    assert!(ids.contains(&"linear-generics:not-opted"), "expected the linear instantiation ban, got: {ids:?}");
}

// ===== the old prelude, for `a_linear_element_is_refused_by_the_instantiation_ban` =====

/// [platform-intrinsic-std-only] The declarations these sources rely on, loaded as a
/// *std* file (only std may write `intrinsic`).
const STD_PRELUDE: &str = concat!(
    concat!(
    "export intrinsic type Int\n",
    "export intrinsic type Long\n",
    "export intrinsic type Bool\n",
    "export intrinsic type Char\n",
    "export intrinsic type Double\n",
    "export intrinsic type Str canbe Mut\n",
    "export intrinsic type List<T> canbe Mut\n",
    "export intrinsic type Set<T>(?hash: (T) -> Long, ?eq: (T, T) -> Bool) canbe Mut\n",
    // [cmp-groups] The capability functions the containers' slots default to.
    "export intrinsic fn hash(value: Int) [] -> Long => value\n",
    "export intrinsic fn Int.eq(a: Int, b: Int) [] -> Bool => a, b\n",
    "export intrinsic fn Int.cmp(a: Int, b: Int) [] -> Int => a, b\n",
    "export intrinsic type Map<K, V>(?hash: (K) -> Long, ?eq: (K, K) -> Bool) canbe Mut\n",
    "export intrinsic constructor fn Set.new<T>(...elems: Array<T>) [] -> Set<T>\n",
    "export intrinsic constructor fn Set.Mut.new<T>(...elems: Array<T>) [] -> Mut Set<T>\n",
    "export intrinsic constructor fn Map.new<K, V>(...entries: Array<(K, V)>) [] -> Map<K, V>\n",
    "export intrinsic fn add<T>(set: Mut Set<T>, elem: T) [] -> Bool => set: Mut, !elem\n",
    "export intrinsic fn Set.size<T>(set: Set<T>) [] -> Int => set\n",
    "export intrinsic fn Map.size<K, V>(map: Map<K, V>) [] -> Int => map\n",
    "export intrinsic fn put<K, V>(map: Mut Map<K, V>, key: K, value: V) [] -> None\n    => map: Mut, !key, !value\n",
),
    // [op-equality] [op-order] What the comparison operators call.
    "export intrinsic fn Long.eq(a: Long, b: Long) [] -> Bool => a, b\n",
    "export intrinsic fn Double.eq(a: Double, b: Double) [] -> Bool => a, b\n",
    "export intrinsic fn Bool.eq(a: Bool, b: Bool) [] -> Bool => a, b\n",
    "export intrinsic fn Char.eq(a: Char, b: Char) [] -> Bool => a, b\n",
    "export intrinsic fn Str.eq(a: Str, b: Str) [] -> Bool => a, b\n",
    "export intrinsic fn Long.cmp(a: Long, b: Long) [] -> Int => a, b\n",
    // [op-arith] [op-pow] What the arithmetic operators call.
    "export intrinsic fn Int.plus(a: Int, b: Int) [] -> Int => a, b\n",
    "export intrinsic fn Long.plus(a: Long, b: Long) [] -> Long => a, b\n",
    "export intrinsic fn Double.plus(a: Double, b: Double) [] -> Double => a, b\n",
    "export intrinsic fn Int.minus(a: Int, b: Int) [] -> Int => a, b\n",
    "export intrinsic fn Long.minus(a: Long, b: Long) [] -> Long => a, b\n",
    "export intrinsic fn Double.minus(a: Double, b: Double) [] -> Double => a, b\n",
    "export intrinsic fn Int.times(a: Int, b: Int) [] -> Int => a, b\n",
    "export intrinsic fn Long.times(a: Long, b: Long) [] -> Long => a, b\n",
    "export intrinsic fn Double.times(a: Double, b: Double) [] -> Double => a, b\n",
    "export intrinsic fn Int.divide(a: Int, b: Int) [] -> Int => a, b\n",
    "export intrinsic fn Long.divide(a: Long, b: Long) [] -> Long => a, b\n",
    "export intrinsic fn Double.divide(a: Double, b: Double) [] -> Double => a, b\n",
);

/// [obligation-by] The structural `comptime fn`s `by auto/` stamps, mirroring
/// `lib/std/core/auto.sv`'s struct half: the tests here are about what a `by`
/// clause does to a type, not about the bodies.
const AUTO_PRELUDE: &str = concat!(
    "export intrinsic fn mix_hash(seed: Long, value: Long) [] -> Long => seed, value\n",
    "export comptime fn cmp<T is Struct>(a: T, b: T) [] -> Int => a, b {\n",
    "    [for field in T.fields] {\n",
    "        let c = [site]/cmp(a.[field], b.[field])\n",
    "        if c != 0 {\n            return c\n        }\n",
    "    }\n    return 0\n}\n",
    "export comptime fn eq<T is Struct>(a: T, b: T) [] -> Bool => a, b {\n",
    "    [for field in T.fields] {\n",
    "        if ![site]/eq(a.[field], b.[field]) {\n            return false\n        }\n",
    "    }\n    return true\n}\n",
    "export comptime fn hash<T is Struct>(value: T) [] -> Long => value {\n",
    "    [if T.mutable] {\n",
    "        refuse!(\"a `Mut`-capable struct can change while a collection holds it, so it cannot be a key\")\n",
    "    }\n",
    "    let h = 17L\n",
    "    [for field in T.fields] {\n",
    "        h = auto/mix_hash(h, [site]/hash(value.[field]))\n",
    "    }\n    return h\n}\n",
);

fn checked(src: &str) -> salvo_core::Checked {
    let mut sources = SourceSet::default();
    sources.add(
        "std/core/prelude.sv",
        SourceSet::classify(Path::new("std/core/prelude.sv")).unwrap(),
        STD_PRELUDE.to_string(),
        true,
    );
    sources.add(
        "std/core/auto.sv",
        SourceSet::classify(Path::new("std/core/auto.sv")).unwrap(),
        AUTO_PRELUDE.to_string(),
        true,
    );
    sources.add(
        "main.sv",
        SourceSet::classify(Path::new("main.sv")).unwrap(),
        src.to_string(),
        false,
    );
    let mut modules = Vec::with_capacity(sources.files.len());
    for file in &sources.files {
        let (ast, diagnostics) = salvo_syntax::parse_module(&file.content);
        let parse_errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
        assert!(
            parse_errors.is_empty(),
            "parse errors in {}: {parse_errors:?}",
            file.name
        );
        modules.push(ast);
    }
    // [comptime-instantiate] The `by` sites stamp here, before resolution.
    let expansion = salvo_core::expand(&sources.files, &mut modules);
    let program = Program {
        files: sources.files,
        modules: Program::share(modules),
        companions: Vec::new(),
        interfaces: None,
    };
    let symbols = Symbols::collect(&program);
    let resolution = resolve(&program);
    let mut checked = check_program(&program, &resolution, &symbols);
    // A stamping refusal is an error of the program like any other.
    checked.errors.extend(expansion.diagnostics);
    checked
}

/// [diag-id] The id of every error `src` reports.
fn error_ids(src: &str) -> Vec<&'static str> {
    checked(src).errors.into_iter().filter(|d| d.is_error()).map(|d| d.id.unwrap_or("?")).collect()
}
