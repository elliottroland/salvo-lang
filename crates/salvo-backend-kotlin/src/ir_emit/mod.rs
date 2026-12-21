//! [kt-ir] The Kotlin emitter: renders `salvo_core::ir` modules (IR record). It
//! replaced the AST emitter on 2026-10-06.
//!
//! What it decides is representation and idiom only: how a union is laid out
//! (a `sealed interface` per declaration or set), how an optional is spelled (`T?`), how `Mut Str` is held
//! (`StringBuilder`), how a reference is reached (fully qualified, so no
//! imports are needed), and the Kotlin shape of each IR node.

use std::collections::{BTreeSet, HashMap, HashSet};

use salvo_core::types::{Ty, UnionForm};
use salvo_core::{ModulePath, Program};
use salvo_syntax::messages::Message;
use salvo_core::ir::{
    ArmTest, Block, Decl, DeclId, Expr, ExprKind, FnDecl, FnKind, FnRef, ImplDecl, InterfaceDecl, Lit,
    Local, Module as IrModule, Op, Place, Program as IrProgram, Stmt, Step, StructDecl,
};

use crate::emit::{escape_string, host_package, kotlin_package, kt_ident};
use crate::messages;
use crate::EmittedFile;

mod actors;
mod boundary;
mod free;
mod sealed;
mod sets;
mod derived_names;
pub mod skeletons;

pub fn emit_program_ir(program: &Program, abi: bool) -> Result<(Vec<EmittedFile>, Vec<String>), Vec<String>> {
    emit_program_ir_over(program, abi, None)
}

/// [lsp-warm-std] [`emit_program_ir`], with std's checked rows taken from `std`
/// when it applies (`salvo_backend::driver::check_for_emission_over`).
pub fn emit_program_ir_over(program: &Program, abi: bool, std: Option<&salvo_core::CheckCache>) -> Result<(Vec<EmittedFile>, Vec<String>), Vec<String>> {
    // The IR is built from the *checked* program itself (the checker's
    // `written_types` are keyed by AST node); effect-generic erasure
    // [effect-generic-decl] is applied where a type is rendered.
    let (_erased_program, erased, mut checked, warnings) = salvo_backend::driver::check_for_emission_over(program, std)?;
    let (symbols, resolution) = salvo_backend::driver::resolve_for_emission(program, &mut checked);
    let reach = salvo_backend::driver::reach(program, &resolution, &symbols, &checked, abi);
    let wanted: HashSet<&ModulePath> = reach.emitted.iter().copied().collect();
    let (mut ir, build_errors) = salvo_core::ir::build::build_program_spelling(program, &symbols, &resolution, &checked, Some(&wanted), true, true);
    if !build_errors.is_empty() {
        return Err(build_errors);
    }
    // [ir-union-instance] This backend emits unions positionally: every pass below reads them so.
    // salvo_core::ir::walk::expand_instances(&mut ir);
    // [ir-retype] A re-typing is spelled as the arm narrowing it binds, or
    // as nothing: every later read converts as it needs.
    salvo_backend::retype::spell_as_narrowings(&mut ir);
    // [proj-opt-slot] A borrow of one value is that value here.
    salvo_core::ir::walk::unwrap_single_borrows(&mut ir);
    // [kt-union-set] A structural union is its set's sealed interface.
    let (set_keys, resolver) = sets::respell(&mut ir);
    let fn_names = salvo_core::naming::FnNames::compute(program);
    // [cli-args] Whether the program uses the `Args` effect, decided
    // program-wide before emission so the `main` emitter can capture argv.
    let emit_args = {
        let mut f = salvo_core::features::RuntimeFeatures::default();
        for (file_idx, unit) in program.units().enumerate() {
            if wanted.contains(&unit.file.module) {
                let keep = if abi && !reach.abi_full.contains(&unit.file.module) { reach.closure.as_ref() } else { None };
                f.or(salvo_core::features::module_features(&symbols, &checked, file_idx, unit.ast, keep.is_some(), |i| salvo_backend::emit_util::abi_emits(&symbols, i, keep)));
            }
        }
        f.args && !abi
    };
    let mut shared = Shared {
        program,
        decl_index: &resolution.decls,
        symbols: &symbols,
        written: &checked.written_types,
        erased: &erased,
        abi,
        ir: &ir,
        fn_names: &fn_names,
        sets: set_keys,
        resolver,
        used_sets: Default::default(),
        tuple_sizes: BTreeSet::new(),
        needs_throw: std::cell::Cell::new(false),
        needs_compare: false,
        needs_index: false,
        needs_bytes: false,
        errors: Vec::new(),
        decl_modules: HashMap::new(),
        platform_impls: HashMap::new(),
        recursive_copies: BTreeSet::new(),
        emit_args,
        named_decls: HashMap::new(),
        named_codecs: std::collections::BTreeMap::new(),
        free_files: std::collections::BTreeMap::new(),
        row_growth: None,
    };
    for m in &ir.modules {
        for d in &m.decls {
            shared.decl_modules.insert(d.id().clone(), m.path.clone());
            if let Decl::Impl(h) = d {
                if h.platform {
                    for face in &h.faces {
                        if let Ty::Named { name, .. } = face.strip_quals() {
                            shared.platform_impls.entry(name.clone()).or_default().push(h.id.clone());
                        }
                    }
                }
            }
        }
    }
    // [kt-derived-names] Kotlin's derived class names against the program's
    // types, before any module is emitted.
    let clashes = derived_names::clashes(&shared, &ir);
    shared.errors.extend(clashes);
    // [platform-handler] [platform-fn] [platform-tree] A module whose
    // platform declarations are emitted needs its host implementation file.
    for m in &ir.modules {
        if abi {
            break;
        }
        let declares = m.decls.iter().any(|d| match d {
            Decl::Fn(f) => f.kind == FnKind::Platform,
            Decl::Impl(h) => h.platform,
            Decl::PlatformType(t) => t.platform,
            _ => false,
        });
        if declares && salvo_core::host_file(&program.companions, &m.path).is_none() {
            let what: String = program.units().filter(|u| u.file.module == m.path).map(|u| salvo_core::platform_declarations(u.ast)).collect::<Vec<_>>().join(", ");
            let rel = salvo_core::host_rel_path(&m.path, "kt");
            shared.errors.push(salvo_syntax::messages::rendered(&salvo_core::missing_handler_host_error(&what, &m.path, &rel)));
        }
    }
    let mut files = Vec::new();
    for m in &ir.modules {
        // [platform-abi] A host project's module carries the declarations the
        // platform surface reaches (and its platform items); the runtime and
        // the stream table's service travel whole.
        let keep: Option<&BTreeSet<String>> = if abi && !reach.abi_full.contains(&m.path) { reach.closure.as_ref() } else { None };
        let text = ModuleEmitter::new(&mut shared, m).module_with(keep);
        let mut rel_path = std::path::PathBuf::new();
        for part in &m.path.0 {
            rel_path.push(part);
        }
        // [platform-abi] a host project's declaration files are `<m>.sv.kt`.
        rel_path.set_extension(if abi { "sv.kt" } else { "kt" });
        files.push(EmittedFile { rel_path, content: text });
    }
    // Runtime files [kt-runtime].
    let features = {
        let mut f = salvo_core::features::RuntimeFeatures::default();
        for (file_idx, unit) in program.units().enumerate() {
            if wanted.contains(&unit.file.module) {
                let keep = if abi && !reach.abi_full.contains(&unit.file.module) { reach.closure.as_ref() } else { None };
                f.or(salvo_core::features::module_features(&symbols, &checked, file_idx, unit.ast, keep.is_some(), |i| salvo_backend::emit_util::abi_emits(&symbols, i, keep)));
            }
        }
        // [union-wire] A subset checked at the host boundary is checked by arm name, which the wire's codecs know.
        if checked.boundaries.values().any(|b| b.check.as_ref().is_some_and(|c| c.has_wire())) {
            f.wire = true;
        }
        f
    };
    for (stem, text) in &shared.named_codecs {
        files.push(EmittedFile {
            rel_path: std::path::PathBuf::from(format!("unions/{stem}.kt")),
            content: format!("// Generated by the Salvo compiler: the codec of a sealed union [kt-wire].\npackage salvo.unions\n\n{text}"),
        });
    }
    // [kt-union-set] The interface of each set the emitted text names, to a fixed point (an interface's
    // arms may name another set). Read off the text, so a type the emitter rendered and then dropped
    // ships no interface.
    if let Some(first) = ir.modules.first() {
        let names = |text: &str, key: &str| {
            let full = format!("{}.{key}", sets::PACKAGE);
            text.match_indices(&full).any(|(i, _)| !text[i + full.len()..].starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_'))
        };
        let mut corpus: Vec<String> = files.iter().map(|f| f.content.clone()).chain(shared.named_codecs.values().cloned()).chain(shared.free_files.values().cloned()).collect();
        let mut done: BTreeSet<String> = BTreeSet::new();
        loop {
            let todo: Vec<String> = shared.used_sets.borrow().iter().filter(|k| !done.contains(*k) && corpus.iter().any(|t| names(t, k))).cloned().collect();
            if todo.is_empty() {
                break;
            }
            for key in todo {
                done.insert(key.clone());
                let text = ModuleEmitter::new(&mut shared, first).sealed_decl(&key, &key);
                if let Some(text) = text {
                    corpus.push(text.clone());
                    shared.free_files.insert(
                        format!("free/{key}.kt"),
                        format!("// Generated by the Salvo compiler: the set `{key}` of a structural union [kt-union-set].\npackage {}\n{text}", sets::PACKAGE),
                    );
                }
            }
        }
    }
    for (path, text) in &shared.free_files {
        files.push(EmittedFile { rel_path: std::path::PathBuf::from(path), content: text.clone() });
    }
    for &n in &shared.tuple_sizes {
        files.push(EmittedFile {
            rel_path: std::path::PathBuf::from(format!("tuples/Tuple{n}.kt")),
            content: crate::emit::generate_tuples_file(&BTreeSet::from([n])),
        });
    }
    if shared.needs_throw.get() {
        files.push(EmittedFile { rel_path: "try.kt".into(), content: crate::emit::generate_throw_file() });
    }
    if shared.needs_index {
        files.push(EmittedFile { rel_path: "index.kt".into(), content: include_str!("../../runtime/index.kt").to_string() });
    }
    if shared.needs_compare {
        files.push(EmittedFile { rel_path: "compare.kt".into(), content: crate::emit::generate_compare_file() });
    }
    // [kt-option-box] Always: std's hosts build a generic `T?` with `some` too.
    files.push(EmittedFile { rel_path: "option.kt".into(), content: include_str!("../../runtime/option.kt").to_string() });
    if shared.needs_bytes || features.wire {
        files.push(EmittedFile { rel_path: "bytes.kt".into(), content: crate::emit::generate_bytes_file() });
    }
    if features.wire {
        files.push(EmittedFile { rel_path: "wire.kt".into(), content: include_str!("../../runtime/wire.kt").to_string() });
    }
    if features.scheduler {
        files.push(EmittedFile { rel_path: "scheduler.kt".into(), content: crate::emit::generate_scheduler_file() });
    }
    // [cli-args] The argv holder, shipped when the program reads the
    // command line and captured by the emitted `main`.
    if features.args {
        files.push(EmittedFile { rel_path: "hostargs.kt".into(), content: include_str!("../../runtime/hostargs.kt").to_string() });
    }
    if features.time() {
        files.push(EmittedFile { rel_path: "hosttime.kt".into(), content: crate::emit::generate_time_file() });
    }
    // [stream-table] Host code's entry points into the stream table ship
    // wherever the table (the Salvo service `runtime.streams`) does.
    if reach.emitted.iter().any(|m| **m == salvo_core::ModulePath::std(&["runtime", "streams"])) {
        files.push(EmittedFile { rel_path: "hoststreams.kt".into(), content: include_str!("../../runtime/hoststreams.kt").to_string() });
    }
    // Host companions travel with their module [backend-companion]. In ABI
    // mode only the platform companions a host project needs: the runtime's
    // and every other emitted module's that is not the project's own.
    for comp in &program.companions {
        if abi
            && !(comp.platform
                && (reach.abi_full.contains(&comp.module)
                    || (reach.emitted.contains(&comp.module) && !salvo_backend::emit_util::is_project_module(program, &comp.module))))
        {
            continue;
        }
        if !abi && !reach.reachable.contains(&comp.module) {
            continue;
        }
        if files.iter().any(|f| f.rel_path == comp.rel_path) {
            shared.errors.push(salvo_syntax::messages::rendered(&messages::backend_companion_collides_with_generated(&comp.rel_path.display())));
            continue;
        }
        files.push(EmittedFile { rel_path: comp.rel_path.clone(), content: comp.content.clone() });
    }
    // [backend-derived-names] A module emitted where a runtime file is
    // (module `wire`, `wire.kt`): refused rather than overwritten.
    if !abi {
        let clashes = salvo_backend::derived_names::module_file_clashes(program, &files, ir.modules.iter().map(|m| &m.path), "kt");
        shared.errors.extend(clashes);
    }
    if abi {
        // [platform-abi] The runtime lives under `salvo/` in the root, beside
        // the module declaration files, every file as `.sv.kt`.
        for f in &mut files {
            if !f.rel_path.to_string_lossy().ends_with(".sv.kt") {
                let mut rel = f.rel_path.clone();
                if let Ok(rest) = rel.strip_prefix(salvo_core::source::PLATFORM_DIR) {
                    rel = rest.to_path_buf();
                }
                rel.set_extension("sv.kt");
                f.rel_path = std::path::PathBuf::from("salvo").join(rel);
            }
        }
    }
    if !shared.errors.is_empty() {
        return Err(shared.errors);
    }
    // [backend-companion] Any other two files at one path, as on Rust.
    salvo_backend::emit_util::no_duplicate_paths(&files)?;
    Ok((files, warnings))
}

/// Program-wide state the module emitters share.
struct Shared<'p> {
    program: &'p Program,
    /// [decl-id] Where every declaration of `program` is.
    decl_index: &'p salvo_core::DeclIndex,
    symbols: &'p salvo_core::Symbols<'p>,
    /// [decl-env] The checker's lowering of every written type (`Checked::written_types`).
    written: &'p HashMap<usize, Ty>,
    /// [effect-generic-decl] the declarations rendered without generics.
    erased: &'p salvo_core::Erased,
    /// [platform-abi] writing a host project's declaration files.
    abi: bool,
    ir: &'p IrProgram,
    fn_names: &'p salvo_core::naming::FnNames,
    /// [kt-union-set] The keys of the sets the IR names, and those the text names (declared at the end).
    sets: HashSet<String>,
    /// [kt-union-set] Respells a bare union met outside the IR's walked types (a boundary's, a factory's).
    resolver: sets::Resolver,
    used_sets: std::cell::RefCell<BTreeSet<String>>,
    tuple_sizes: BTreeSet<usize>,
    needs_throw: std::cell::Cell<bool>,
    needs_compare: bool,
    /// [kt-index-trap] An array was subscripted: `index.kt` ships.
    needs_index: bool,
    needs_bytes: bool,
    errors: Vec<String>,
    decl_modules: HashMap<DeclId, ModulePath>,
    /// Per interface key: the platform impls of it [platform-abi].
    platform_impls: HashMap<String, Vec<DeclId>>,
    /// [kt-copy] structs that hold themselves, needing a generated copy fn.
    recursive_copies: BTreeSet<(String, bool)>,
    /// [cli-args] The program uses the `Args` effect, so the emitted `main`
    /// captures its argument array into `salvo.SalvoArgs`.
    emit_args: bool,
    /// [kt-union-class] Per union key: whether it is one sealed interface.
    named_decls: HashMap<String, bool>,
    /// [kt-union-class] The wire codecs of sealed unions, by file stem.
    named_codecs: std::collections::BTreeMap<String, String>,
    /// [kt-free-union] The files a free union needs (a one-arm member's box, the codec class), by path.
    free_files: std::collections::BTreeMap<String, String>,
    /// [kt-free-union] The rows each generic callee grows, computed at the first call checked.
    row_growth: Option<HashMap<free::RowCallee, (String, Vec<String>)>>,
}

/// [kt-union-positional] Records the internal error once per message and answers a path that does not compile.
fn note_positional_union(errors: &mut Vec<String>, n: usize) -> String {
    let msg = salvo_syntax::messages::rendered(&messages::kt_union_positional_no_set(&format!("a union of {n} arms")));
    if !errors.contains(&msg) {
        errors.push(msg);
    }
    "salvo.__positional_union_".to_string()
}

impl<'p> Shared<'p> {
    /// [decl-env] The symbols with the checker's lowering of every written type.
    fn env(&self) -> salvo_core::DeclEnv<'p, 'p> {
        salvo_core::DeclEnv::new(self.symbols, self.written)
    }

    /// [kt-union-positional] A union that is no interface (an internal error): records it and
    /// answers a path that does not compile, so the error is the program's only output.
    fn positional(&mut self, n: usize) -> String {
        note_positional_union(&mut self.errors, n)
    }
}

struct ModuleEmitter<'a, 'p> {
    s: &'a mut Shared<'p>,
    /// [union-wire] The arm names the next union codec admits (a subset), taken by it.
    pending_allow: Option<Vec<String>>,
    module: &'a IrModule,
    out: String,
    /// Narrowing bindings Kotlin smart-casts: the narrowed local reads as its
    /// source.
    aliases: HashMap<String, String>,
    in_fn_params: HashSet<String>,
    /// The switch arm being rendered: its subject's code, type and test.
    narrowing_subject: Option<(String, Ty, ArmTest)>,
    /// The enclosing fn returns `None` (Kotlin `Unit`).
    ret_is_unit: bool,
    /// [call-type-args] The arguments of a call that leaves a type argument unsettled are being
    /// rendered: a lambda among them may answer that unsettled type.
    in_unsettled_call: bool,
    /// The impl whose member is being rendered, for `replyto`.
    current_impl: Option<String>,
    /// [kt-monitor] the lock each handled instance's monitors share, per fn.
    handle_locks: HashMap<Local, String>,
    /// [kt-mixed] inside `__Fac_H`: a self-send goes to the servant's addr.
    in_facade: bool,
    /// The arm test behind each `Test` node (arm `usize::MAX`) and each
    /// `Switch` arm, by node id: what a `Narrow`'s justification names.
    test_arms: HashMap<(u32, usize), ArmTest>,
    /// The locals the current fn assigns after binding (`var`, not `val`).
    assigned: HashSet<Local>,
    /// [effect-var] The current fn's effect variables: `eff[E]` renders as `E`.
    effect_vars: HashSet<String>,
    /// [kt-union-class] The type each local was declared with: a read of it
    /// is typed by what it holds, which the IR may spell positionally.
    local_tys: HashMap<Local, Ty>,
    /// [kt-union-class] The sealed union the value being emitted is bound to
    /// (a `let`'s type), for the arms of a `when` or `if` value whose own IR
    /// type spells the union positionally. Taken by the first consumer.
    expect: Option<Ty>,
    /// The enclosing fn's result type, for a `return` that must be bridged.
    ret_ty: Option<Ty>,
    /// [kt-throw-return] The message type the enclosing fn or lambda throws: it returns a
    /// `salvo.Try` of its result and this.
    throws: Option<Ty>,
    /// [kt-throw-return] The `try`s open in the enclosing fn or lambda, innermost last: the label
    /// of the `run` a throw leaves and the outcome's type.
    tries: Vec<(String, Ty, Option<String>)>,
    /// Numbers the labels of `try`s.
    try_seq: usize,
    /// [kt-throw-return] The types of the locals every member of the handler being rendered sees.
    impl_locals: HashMap<Local, Ty>,
    /// [kt-throw-return] The fn type of the slot a lambda about to be rendered fills, when it
    /// throws: the lambda answers the slot's `Try`, whether or not its own body throws.
    lambda_slot: Option<Ty>,
    /// [kt-throw-return] The call being rendered is the whole of a `return`: a throwing callee
    /// whose result is the caller's own is returned as it is.
    forward_call: bool,
    /// [kt-throw-return] `call` answered the callee's own `Try`.
    forwarded: bool,
    /// [kt-union-class] Render every type by its full path: inside a sealed
    /// union an arm's class shadows the names its payload is written with.
    qualify: bool,
}

/// An `if`/`when` producing a value: its arms' values join into its type.
fn is_value_join(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Branch { .. } | ExprKind::Switch { .. } => true,
        ExprKind::Present { value } => is_value_join(value),
        _ => false,
    }
}

/// A Kotlin built-in type's full name, for the sealed unions' arm classes.
fn qualify_kt(kt: &str) -> String {
    match kt {
        "String" | "Int" | "Long" | "Float" | "Double" | "Boolean" | "Char" | "UByte" | "Any" | "Unit" | "Nothing" => format!("kotlin.{kt}"),
        "List" => "kotlin.collections.List".to_string(),
        _ => kt.to_string(),
    }
}

fn qualify_kt_if(on: bool, kt: &str) -> String {
    if on { qualify_kt(kt) } else { kt.to_string() }
}

fn kt_local(l: &Local) -> String {
    // [name-reserved] A name the compiler made is spelled by the shared rule
    // (in camel case as every name is: `std_console_` is `stdConsole_`, as
    // where it is spelled from its declaration; it is never a keyword).
    if salvo_backend::names::is_generated_local(&l.0) {
        return kt_ident(&salvo_backend::names::ir_local(&l.0));
    }
    // [kt-decl-call-qualified] A local named like a package root the emitted
    // code qualifies through (`salvo.<module>.f(…)`, `kotlin.run`,
    // `java.util…`) would capture the qualified name; it is renamed into the
    // compiler's own names.
    if matches!(l.0.as_str(), "salvo" | "kotlin" | "java") {
        return salvo_backend::names::generated(&format!("__l_{}", l.0));
    }
    kt_ident(&l.0)
}

impl<'a, 'p> ModuleEmitter<'a, 'p> {
    fn new(s: &'a mut Shared<'p>, module: &'a IrModule) -> Self {
        ModuleEmitter { s, pending_allow: None, module, out: String::new(), aliases: HashMap::new(), in_fn_params: HashSet::new(), effect_vars: HashSet::new(), narrowing_subject: None, ret_is_unit: false, in_unsettled_call: false, current_impl: None, handle_locks: HashMap::new(), in_facade: false, test_arms: HashMap::new(), assigned: HashSet::new(), qualify: false, ret_ty: None, throws: None, tries: Vec::new(), try_seq: 0, impl_locals: HashMap::new(), lambda_slot: None, forward_call: false, forwarded: false, local_tys: HashMap::new(), expect: None }
    }

    fn error(&mut self, msg: Message) {
        self.s.errors.push(format!("{}: {}", self.module.file_name, salvo_syntax::messages::rendered(&msg)));
    }

    /// The module's Kotlin; with `keep`, only the declarations named there
    /// and the platform items, as declarations [platform-abi].
    fn module_with(mut self, keep: Option<&BTreeSet<String>>) -> String {
        // [decl-id] The closure holds keys: a declaration is kept by its id's.
        let symbols = self.s.symbols;
        let has = |keep: &BTreeSet<String>, id: &salvo_core::DeclId, name: &str| -> bool { keep.contains(symbols.key_of_id(*id).unwrap_or(name)) };
        let kept = |d: &Decl| -> bool {
            let Some(keep) = keep else { return true };
            match d {
                // [mod-namespace] A dotted-name struct (a namespace arm) is kept
                // when the closure reaches it: the namespace it belongs to has
                // to be emitted as a whole for `Ns.Arm` to resolve, even in an
                // ABI file. The `emit_struct_namespace` path below emits the
                // tree once per root.
                Decl::Struct(x) => has(keep, &x.id, &x.name),
                Decl::Union(x) => has(keep, &x.id, &x.name),
                Decl::Interface(x) => has(keep, &x.id, &x.name),
                Decl::Impl(h) => h.platform,
                Decl::Fn(f) => f.kind == FnKind::Platform,
                Decl::PlatformType(t) => t.platform,
                Decl::Static(_) => false,
                Decl::Enum(e) => match &e.kind {
                    salvo_core::ir::EnumKind::Message { interface } => has(keep, interface, e.name.trim_start_matches("__Msg_")),
                    _ => false,
                },
            }
        };
        let mut body = String::new();
        // [kt-nested-dot-name] [mod-namespace] Namespaced structs nest in their
        // namespace, to any depth (`Outer.Inner.Thing`), each namespace an
        // `object`. The set of namespaces is authoritative from the AST
        // [mod-namespace].
        let all_structs: Vec<&StructDecl> = self.module.decls.iter().filter_map(|d| match d {
            Decl::Struct(s) => Some(s),
            _ => None,
        }).collect();
        // [kt-union-class] A union declared in a namespace nests, text and all, in the namespace's `object`.
        let mut ns_unions: Vec<(String, String)> = Vec::new();
        for d in &self.module.decls {
            if let Decl::Union(u) = d {
                if kept(d) {
                    if let Some(key) = self.s.symbols.key_of_id(u.id).map(str::to_string) {
                        if salvo_core::typekey::plain(&key).contains('.') {
                            if let Some(text) = self.sealed_decl(&key, &u.name) {
                                ns_unions.push((salvo_core::typekey::plain(&key).to_string(), text));
                            }
                        }
                    }
                }
            }
        }
        let mut roots_done: HashSet<String> = HashSet::new();
        for d in &self.module.decls {
            if !kept(d) {
                continue;
            }
            self.out.clear();
            match d {
                // A namespaced struct: emit the whole top-level namespace root
                // it belongs to, once. `Outer.Inner.Thing` → root `Outer`.
                Decl::Struct(s) if s.name.contains('.') => {
                    let root = s.name.split('.').next().unwrap().to_string();
                    // [kt-message-arms] An effect's message arms nest in its
                    // interface, which `interface_decl` emits.
                    let in_interface = self.module.decls.iter().any(|x| matches!(x, Decl::Interface(i) if i.name == root));
                    if !in_interface && roots_done.insert(root.clone()) {
                        self.emit_struct_namespace(&root, &all_structs, &ns_unions, 0, &mut body);
                    }
                }
                // A namespaced union: the namespace it belongs to is emitted once, with it nested.
                Decl::Union(u) if self.s.symbols.key_of_id(u.id).is_some_and(|k| ns_unions.iter().any(|(n, _)| n == salvo_core::typekey::plain(k))) => {
                    let key = self.s.symbols.key_of_id(u.id).map(str::to_string).unwrap_or_default();
                    let root = salvo_core::typekey::plain(&key).split('.').next().unwrap().to_string();
                    let in_interface = self.module.decls.iter().any(|x| matches!(x, Decl::Interface(i) if i.name == root));
                    if !in_interface && roots_done.insert(root.clone()) {
                        self.emit_struct_namespace(&root, &all_structs, &ns_unions, 0, &mut body);
                    }
                    // An effect's interface nests its namespace's direct members only: a deeper union has no place.
                    if in_interface && salvo_core::typekey::plain(&key).matches('.').count() > 1 {
                        self.error(messages::kt_ir_unrenderable_type(&salvo_core::typekey::plain(&key)));
                    }
                    self.out.clear();
                    self.union_factories(u, &key);
                }
                _ => self.decl(d),
            }
            if !self.out.is_empty() {
                body.push_str(&self.out);
                body.push('\n');
            }
        }
        // [kt-copy] The copy fn of each struct of this module that holds
        // itself; rendering one may ask for another.
        let mut done: BTreeSet<(String, bool)> = BTreeSet::new();
        loop {
            let next = self.s.recursive_copies.iter().find(|e| !done.contains(*e)).cloned();
            let Some((name, mutable)) = next else { break };
            done.insert((name.clone(), mutable));
            if self.s.symbols.key_modules.get(name.as_str()).is_some_and(|m| **m != self.module.path) {
                continue;
            }
            let mut ty = Ty::named(name.clone());
            if mutable {
                ty = ty.qualify(vec![salvo_core::types::Qual::plain("Mut", Vec::new())]);
            }
            let Some(plan) = salvo_core::copyplan::copy_plan(&self.s.env(), &ty) else { continue };
            let code = self.render_copy(&plan, "__v_");
            let kt = self.ty(&ty);
            let plain = salvo_core::typekey::plain(&name).replace('.', "_");
            body.push_str(&format!("\nfun __copy{}_{plain}_(__v_: {kt}): {kt} = {code}\n", if mutable { "Mut" } else { "" }));
        }
        // [kt-runtime-qualified] No `import salvo.*`: every runtime name is
        // written `salvo.X`, so a program's own `WireCodec` in this
        // package is a different name.
        let mut out = format!("package {}\n\n", kotlin_package(&self.module.path));
        out.push_str(&body);
        out
    }

    // ------------------------------------------------------------- names --

    /// A Kotlin name for a call to a declared fn: the emitted
    /// (overload-mangled) name, always qualified by its package —
    /// [kt-decl-call-qualified]: Kotlin resolves a bare call to a local or
    /// parameter of that name (a fn value), or to a member of the enclosing
    /// class, before the package's own fun, so a bare name could call
    /// something other than the declaration the checker chose.
    fn fn_name(&mut self, id: &DeclId) -> String {
        let local = self.fn_ident(id);
        format!("{}.{local}", kotlin_package(id.module()))
    }

    /// The unqualified Kotlin identifier of a declared fn, as its declaration
    /// spells it.
    ///
    /// [mod-namespace] A namespaced free fn has a dotted key (`Outer.Inner.make`).
    /// Kotlin nests *types* in objects so their dotted path is valid, but a
    /// function is flattened to an underscore-joined identifier
    /// (`Outer_Inner_make`) at both its declaration and every call — the
    /// namespace still keeps the name unique, and no `object` has to hold the
    /// fn. Mirrors the Rust backend, which flattens every dotted name.
    fn fn_ident(&mut self, id: &DeclId) -> String {
        let file_idx = self.s.decl_index.loc(*id).map(|l| l.file);
        let decl = file_idx.and_then(|fi| self.s.program.modules[fi].items.get(self.s.decl_index.loc(*id).map_or(usize::MAX, |l| l.item)));
        let name = match decl {
            Some(salvo_syntax::ast::Item::Fn(f)) => self.s.fn_names.get(f).unwrap_or(&f.name.name).to_string(),
            Some(salvo_syntax::ast::Item::Qualifier(q)) => {
                let f = q.qualifies.as_ref().map(|f| f.name.name.clone()).unwrap_or_default();
                salvo_backend::names::generated(&format!("{}_{}", q.name.name, f))
            }
            _ => self.s.ir.ref_name(id),
        };
        kt_ident(&name.replace('.', "_"))
    }

    /// A type's Kotlin path, by its symbol key.
    fn type_path(&self, key: &str) -> String {
        // [tag-unit-name] A payload-less tag's struct is named by its union.
        let unit = salvo_backend::names::unit_tag_struct(self.s.symbols, key);
        let plain = unit.as_deref().unwrap_or_else(|| salvo_core::typekey::plain(key));
        if self.s.sets.contains(key) {
            self.s.used_sets.borrow_mut().insert(key.to_string());
            return format!("{}.{plain}", sets::PACKAGE);
        }
        match self.s.symbols.key_modules.get(key) {
            Some(m) if **m != self.module.path || self.qualify => format!("{}.{plain}", kotlin_package(m)),
            Some(_) => plain.to_string(),
            // [actor-msg] A generated enum is keyed by its module.
            None => match self.generated_enum(key).map(|(_, m)| m).or_else(|| self.generated_impl_module(key)) {
                Some(m) if m != self.module.path => format!("{}.{plain}", kotlin_package(&m)),
                _ => plain.to_string(),
            },
        }
    }

    /// [actor-sent] The module of a handler the IR generated (an
    /// instantiation of one generic over its face), by its key, which names its module like a generated enum's.
    fn generated_impl_module(&self, key: &str) -> Option<salvo_core::ModulePath> {
        let module = salvo_core::typekey::module_of(key)?;
        self.s.ir.modules.iter().filter(|m| m.path.0.join(".") == module).flat_map(|m| &m.decls).find_map(|d| match d {
            Decl::Impl(h) if salvo_core::ir::enum_key(&h.name, h.id.module()) == key => Some(h.id.module().clone()),
            _ => None,
        })
    }

    /// [actor-msg] The generated enum a type key names, and its module.
    fn generated_enum(&self, key: &str) -> Option<(&'p salvo_core::ir::EnumDecl, salvo_core::ModulePath)> {
        let module = salvo_core::typekey::module_of(key)?;
        self.s.ir.modules.iter().filter(|m| m.path.0.join(".") == module).flat_map(|m| &m.decls).find_map(|d| match d {
            Decl::Enum(e) if salvo_core::ir::enum_key(&e.name, e.id.module()) == key => Some((e, e.id.module().clone())),
            _ => None,
        })
    }

    // ------------------------------------------------------------- types --

    fn ty(&mut self, t: &Ty) -> String {
        match t {
            // [union-model] The IR erases a named or free union to its
            // positional union before a backend sees a type.
            // A checker type (a host boundary's): its instance kept [kt-union-class].
            Ty::Subset { .. } | Ty::Free { .. } => {
                let erased = salvo_core::ir::build::erase(t);
                // An optional of no instance erases to itself: it is spelled as its flat form.
                if erased.is_bare_option() { self.ty(&erased.flat_view()) } else { self.ty(&erased) }
            }
            // [kt-union-set] A bare union met outside the walked IR is its set.
            Ty::Inst { .. } if t.is_anon_set() && self.resolved_set(t).is_some() => {
                let r = self.s.resolver.canonical(t);
                self.sealed(&r).map(|n| n.ty()).unwrap_or_default()
            }
            // [kt-option-box] An optional whose payload may itself be `None` holds a box: `Any?`
            // (a type variable's, `T?`, holds one too, and stays `T?`).
            Ty::Inst { .. } if t.is_anon_set() && boxes(t) && !var_payload(t) => qualify_kt_if(self.qualify, "Any?"),
            // [kt-union-nullable] A `None` arm is outer nullability; one other arm stays a plain `T?`.
            Ty::Inst { view, .. } if t.is_anon_set() => {
                let arms = view.parts();
                let nullable = arms.iter().any(|a| a.is_none_ty());
                let values: Vec<String> = arms.iter().filter(|a| !a.is_none_ty()).map(|a| self.ty(a)).collect();
                let suffix = if nullable { "?" } else { "" };
                match values.len() {
                    0 => "Unit?".to_string(),
                    1 => format!("{}{suffix}", values[0]),
                    n => self.s.positional(n),
                }
            }
            Ty::Inst { view, .. } => match self.sealed(t) {
                Some(n) => n.ty(),
                // [kt-free-union] A free union is its member's own object.
                None => match self.free(t) {
                    Some(f) => qualify_kt_if(self.qualify, if f.nullable { "Any?" } else { "Any" }),
                    // [kt-free-union] [backend-never-wrong] A free union whose members `is` cannot tell
                    // apart has no spelling: the positional wrapper would answer by position, not member.
                    None if free::is_free(t) => {
                        let msg = messages::kt_free_union_member(t);
                        self.error(msg);
                        "Any".to_string()
                    }
                    None => match view.form() {
                        salvo_core::types::UnionForm::Arms(_) => self.ty(&view.view_ty()),
                        salvo_core::types::UnionForm::One(one) => self.ty(one),
                    },
                },
            },
            Ty::Named { name, args, .. } => {
                // [cmp-carry] an identity a container carries is not a type argument.
                // [effect-generic-decl] an erased declaration's arguments are dropped.
                let erased = self.s.erased.is_erased(salvo_core::typekey::plain(name));
                let args: Vec<Ty> = if erased { Vec::new() } else { args.iter().filter(|a| !matches!(a, Ty::FnName(_))).cloned().collect() };
                let args = &args;
                if let Some(kt) = crate::intrinsics::type_name(name) {
                    let kt = if self.qualify { qualify_kt(kt) } else { kt.to_string() };
                    let kt = kt.as_str();
                    if name == "Bytes" {
                        self.s.needs_bytes = true;
                    }
                    if name == "Eff" && args.len() == 1 {
                        // [effect-var] `eff[E]` is the pack `E` is bound to.
                        if matches!(args[0].strip_quals(), Ty::Var(v) if self.effect_vars.contains(v)) {
                            return self.ty(&args[0]);
                        }
                        // [actor-monitor-handler] [kt-monitor] a plain effect's addr
                        // is the effect's handle, not a scheduler index.
                        if let Ty::Named { name: eff, .. } = args[0].strip_quals() {
                            if self.interface_by_key(eff).is_some_and(|i| !i.actor) {
                                return self.ty(&args[0]);
                            }
                        }
                    }
                    if matches!(name.as_str(), "Eff" | "Pool" | "Reply") {
                        return kt.to_string();
                    }
                    let a: Vec<String> = args.iter().map(|x| self.ty(x)).collect();
                    return if a.is_empty() { kt.to_string() } else { format!("{kt}<{}>", a.join(", ")) };
                }
                if self.s.symbols.intrinsic_types.get(name.as_str()).is_some_and(|t| t.platform) {
                    if let Some(m) = self.s.symbols.key_modules.get(name.as_str()) {
                        let a: Vec<String> = args.iter().map(|x| self.ty(x)).collect();
                        let base = format!("{}.{}", host_package(m), salvo_core::typekey::plain(name));
                        return if a.is_empty() { base } else { format!("{base}<{}>", a.join(", ")) };
                    }
                }
                let a: Vec<String> = args.iter().map(|x| self.ty(x)).collect();
                // A platform handler is its adapter class [platform-abi].
                let base = if self.s.symbols.handlers.get(name.as_str()).is_some_and(|h| h.platform) {
                    let plain = salvo_core::typekey::plain(name);
                    match self.s.symbols.key_modules.get(name.as_str()) {
                        Some(m) if **m != self.module.path => format!("{}.__Platform_{plain}_", kotlin_package(m)),
                        _ => format!("__Platform_{plain}_"),
                    }
                } else {
                    self.type_path(name)
                };
                if a.is_empty() { base } else { format!("{base}<{}>", a.join(", ")) }
            }
            Ty::Qualified { quals, base } => {
                if quals.iter().any(|q| q.name == "Mut") {
                    if let Ty::Named { name, args, .. } = base.as_ref() {
                        // [cmp-carry] an identity a container carries is not a type argument.
                        let args: Vec<Ty> = args.iter().filter(|a| !matches!(a, Ty::FnName(_))).cloned().collect();
                        let args = &args;
                        // [platform-value-type] The host names a value type's
                        // mutable kind `Mut<Name>` beside it.
                        let platform_mut = self.s.symbols.intrinsic_types.get(name.as_str()).is_some_and(|t| t.platform && !t.linear && t.auto_qualifiers.iter().any(|q| q.name.name == "Mut"));
                        if platform_mut {
                            if let Some(m) = self.s.symbols.key_modules.get(name.as_str()) {
                                let a: Vec<String> = args.iter().map(|x| self.ty(x)).collect();
                                let base_name = format!("{}.Mut{}", host_package(m), salvo_core::typekey::plain(name));
                                return if a.is_empty() { base_name } else { format!("{base_name}<{}>", a.join(", ")) };
                            }
                        }
                        if let Some(kt) = crate::intrinsics::mut_type_name(name) {
                            let a: Vec<String> = args.iter().map(|x| self.ty(x)).collect();
                            return if a.is_empty() { kt.to_string() } else { format!("{kt}<{}>", a.join(", ")) };
                        }
                    }
                }
                self.ty(base)
            }
            Ty::Tuple(es) => {
                let strs: Vec<String> = es.iter().map(|e| self.ty(e)).collect();
                match strs.len() {
                    // [effect-var] The empty pack, `eff[]`.
                    0 => "Unit".to_string(),
                    2 => format!("kotlin.Pair<{}, {}>", strs[0], strs[1]),
                    3 => format!("kotlin.Triple<{}, {}, {}>", strs[0], strs[1], strs[2]),
                    n => {
                        self.s.tuple_sizes.insert(n);
                        format!("salvo.Tuple{n}<{}>", strs.join(", "))
                    }
                }
            }
            // [kt-array] A `MutableList`: what a slice of one, or of a list,
            // is too (`salvo.SalvoSlice`), so one type takes both.
            Ty::Array(e) => format!("{}<{}>", if self.qualify { "kotlin.collections.MutableList" } else { "MutableList" }, self.ty(e)),
            Ty::Fn { params, ret, effects, .. } => {
                // [fn-effects] the effects a fn value performs are its leading
                // parameters — a throw excepted, which is what it returns
                // [kt-throw-return] [throw].
                let mut ps: Vec<String> = salvo_core::threaded_effects(effects).iter().map(|p| self.ty(p)).collect();
                ps.extend(params.iter().map(|p| self.ty(p)));
                let r = if ret.is_none_ty() { "Unit".to_string() } else { self.ty(ret) };
                let r = match salvo_core::fn_type_throws(t) {
                    Some(m) => format!("{}<{r}, {}>", self.try_class(), self.ty(&m)),
                    None => r,
                };
                format!("({}) -> {r}", ps.join(", "))
            }
            Ty::Var(v) | Ty::RootedVar { name: v, .. } => v.clone(),
            Ty::Never => qualify_kt_if(self.qualify, "Nothing"),
            // [error-trace-store] The trace a narrowing binds.
            Ty::Trace => "salvo.Trace?".to_string(),
            Ty::Lit(l) => self.ty(&Ty::named(l.base())),
            _ if t.is_none_ty() => qualify_kt_if(self.qualify, "Unit"),
            // [proj-type] Root references live in links and struct roots,
            // never in a position a type is rendered from.
            // [backend-never-wrong] A type the checker never settled is no `Any`: the rust emitter stops there too.
            Ty::Unknown | Ty::FnName(_) | Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) => {
                self.error(messages::kt_ir_unrenderable_type(t));
                "Any".to_string()
            }
            _ => "Any".to_string(),
        }
    }

    /// [kt-union-set] The set a bare union is, when its interface can be named.
    fn resolved_set(&mut self, t: &Ty) -> Option<Ty> {
        let r = self.s.resolver.canonical(t);
        (matches!(r, Ty::Inst { .. }) && !r.is_anon_set() && self.sealed(&r).is_some()).then_some(r)
    }

    /// [kt-union-class] The sealed union a value-producing `if`/`when`/block
    /// `e` must answer: its own type, or the `let`'s it is bound to.
    fn value_target(&mut self, e: &Expr) -> Option<Ty> {
        let expect = self.expect.take();
        if self.sealed(&e.ty).is_some() {
            return Some(e.ty.clone());
        }
        expect.filter(|t| sealed::flat_optional(t).value_arms().len() == sealed::flat_optional(&e.ty).value_arms().len())
    }

    /// [kt-union-class] The type `e`'s Kotlin value has: a local read whole is
    /// what the local was declared as, whatever the read's IR type says.
    fn src_ty(&self, e: &Expr) -> Ty {
        if let ExprKind::Read { place, .. } = &e.kind {
            if place.steps.is_empty() {
                if let Some(t) = self.local_tys.get(&place.root).map(sealed::flat_optional) {
                    if t.value_arms().len() == e.ty.value_arms().len() && t.has_none_arm() == e.ty.has_none_arm() {
                        return t.clone();
                    }
                }
            }
        }
        e.ty.clone()
    }

    /// The class that builds arm `arm` of union `ty`, and the union's arm count.
    fn union_arm(&mut self, ty: &Ty, arm: usize) -> Option<(String, usize)> {
        if let Some(n) = self.sealed(ty) {
            return Some((n.ctor(arm), n.tags.len()));
        }
        if let Some(f) = self.free(ty) {
            // The member is the arm's value already: nothing builds it.
            let n = f.arms.len();
            return self.free_ctor(ty, arm).map(|c| (c, n));
        }
        let values: Vec<&Ty> = ty.strip_quals().value_arms();
        let n = values.len();
        if n < 2 {
            return None;
        }
        let _ = arm;
        Some((self.s.positional(n), n))
    }

    // ------------------------------------------------------------- decls --

    /// A declaration's generic parameter list; empty for an erased one
    /// [effect-generic-decl].
    fn decl_type_params(&self, name: &str, tps: &[salvo_core::ir::TypeParam]) -> String {
        if self.s.erased.is_erased(name) {
            String::new()
        } else {
            self.type_params(tps)
        }
    }

    fn type_params(&self, tps: &[salvo_core::ir::TypeParam]) -> String {
        if tps.is_empty() {
            String::new()
        } else {
            format!("<{}>", tps.iter().map(|t| t.name.clone()).collect::<Vec<_>>().join(", "))
        }
    }

    fn decl(&mut self, d: &Decl) {
        match d {
            Decl::Struct(s) => self.struct_decl(s),
            Decl::Union(u) => {
                if let Some(key) = self.s.symbols.key_of_id(u.id).map(str::to_string) {
                    if let Some(text) = self.sealed_decl(&key, &u.name) {
                        self.out.push_str(&text);
                    }
                    self.union_factories(u, &key);
                } else {
                    self.union_factories(u, "");
                }
            }
            Decl::Interface(i) => self.interface_decl(i),
            Decl::Impl(h) => self.impl_decl(h),
            Decl::Fn(f) => self.fn_decl(f, 0, None, false),
            Decl::PlatformType(_) => {}
            Decl::Enum(e) => self.enum_decl(e),
            Decl::Static(st) => {
                // [mod-use] a lazy module-level instance.
                let ty = self.ty(&st.ty);
                let name = kt_local(&st.local);
                let _ = &name;
                self.out.push_str(&format!("val {name}: {ty} by kotlin.lazy {{\n"));
                self.assigned = assigned_locals(&Block { stmts: st.stmts.clone(), value: None, span: st.span });
                let saved = std::mem::take(&mut self.out);
                self.stmts(&st.stmts, 1);
                let body = std::mem::replace(&mut self.out, saved);
                self.out.push_str(&body);
                self.out.push_str(&format!("    {name}\n}}\n"));
            }
        }
    }

    /// [platform-factory] The factory object of a named union a host builds. A namespaced
    /// union's is flattened to an underscore-joined name, as a namespaced fn is.
    fn union_factories(&mut self, u: &salvo_core::ir::UnionDecl, key: &str) {
        let Some(mut fx) = u.factories.clone() else { return };
        // [kt-union-class] Its factories build its own classes.
        if !key.is_empty() && u.type_params.is_empty() && self.is_sealed_decl(key) {
            fx.union = Ty::inst(key.to_string(), Vec::new(), salvo_core::ir::build::erase(&fx.union).expand_instances());
        }
        self.factory_object(&format!("{}s", u.name.replace('.', "_")), &[fx]);
    }

    fn struct_decl(&mut self, s: &StructDecl) {
        self.struct_decl_with(s, &[]);
    }

    /// A struct, with the namespaced structs of its name nested in it
    /// [kt-nested-dot-name].
    fn struct_decl_with(&mut self, s: &StructDecl, members: &[&StructDecl]) {
        self.struct_class(s, 0);
        if !members.is_empty() {
            // Reopen the class with a body for the nested members.
            let trimmed = self.out.trim_end_matches('\n').to_string();
            self.out = format!("{trimmed} {{\n");
            for m in members {
                self.struct_class(m, 1);
            }
            self.out.push_str("}\n");
        }
        if s.has_wire_form {
            self.struct_codec(s);
        }
        for m in members {
            if m.has_wire_form {
                self.struct_codec(m);
            }
        }
    }

    /// [kt-nested-dot-name] [mod-namespace] Emits the namespace rooted at `path`
    /// (a dotted prefix) recursively into `body`: the class or object for
    /// `path`, with its direct child structs and child namespaces nested
    /// inside, to any depth. Codecs cannot nest, so every nested struct's
    /// codec is appended at top level after the tree.
    ///
    /// An `object` of the last segment of `path` is emitted, its line at
    /// `indent`: a namespace is never a struct of its own name.
    fn emit_struct_namespace<'b>(&mut self, path: &str, all: &[&'b StructDecl], unions: &[(String, String)], indent: usize, body: &mut String) {
        let mut codecs: Vec<&'b StructDecl> = Vec::new();
        let mut text = String::new();
        self.emit_struct_namespace_into(path, all, unions, indent, &mut text, &mut codecs);
        body.push_str(&text);
        // Codecs at top level, after the whole tree.
        for s in codecs {
            self.out.clear();
            self.struct_codec(s);
            body.push_str(&self.out);
        }
        self.out.clear();
    }

    /// Helper for [emit_struct_namespace] recursion: emits the class/object
    /// for `path` nested at `indent` into `nested_body`, collecting codecs
    /// into `codecs` for the caller to emit at top level. `unions` are the
    /// namespaced sealed unions of the module, by dotted name with their text
    /// [kt-union-class]: each nests in the object of its namespace.
    fn emit_struct_namespace_into<'b>(
        &mut self,
        path: &str,
        all: &[&'b StructDecl],
        unions: &[(String, String)],
        indent: usize,
        nested_body: &mut String,
        codecs: &mut Vec<&'b StructDecl>,
    ) {
        let prefix = format!("{path}.");
        let is_child = |name: &str| -> bool {
            name.strip_prefix(&prefix).is_some_and(|rest| !rest.contains('.'))
        };
        let child_namespaces: Vec<String> = {
            let mut seen: Vec<String> = Vec::new();
            let names = all.iter().map(|s| s.name.as_str()).chain(unions.iter().map(|(n, _)| n.as_str()));
            for name in names {
                if let Some(rest) = name.strip_prefix(&prefix) {
                    if let Some((head, _)) = rest.split_once('.') {
                        let np = format!("{path}.{head}");
                        if !seen.contains(&np) {
                            seen.push(np);
                        }
                    }
                }
            }
            seen
        };
        let last = path.rsplit('.').next().unwrap_or(path);
        let pad = "    ".repeat(indent);
        self.out.clear();
        self.out.push_str(&format!("{pad}object {last} {{\n"));
        for s in all.iter().copied() {
            if is_child(&s.name) && !child_namespaces.contains(&s.name) {
                self.struct_class(s, indent + 1);
                if s.has_wire_form {
                    codecs.push(s);
                }
            }
        }
        let inner = "    ".repeat(indent + 1);
        for (name, text) in unions {
            if is_child(name) {
                for line in text.lines() {
                    if line.is_empty() {
                        self.out.push('\n');
                    } else {
                        self.out.push_str(&format!("{inner}{line}\n"));
                    }
                }
            }
        }
        nested_body.push_str(&std::mem::take(&mut self.out));
        for np in &child_namespaces {
            self.emit_struct_namespace_into(np, all, unions, indent + 1, nested_body, codecs);
        }
        nested_body.push_str(&format!("{pad}}}\n"));
    }

    /// [tag-unit-name] A struct's class name: its last name segment, or for a payload-less tag's
    /// struct the name its union gives it.
    pub(super) fn struct_class_name(&self, s: &StructDecl) -> String {
        let key = self.s.symbols.key_of_id(s.id).unwrap_or(&s.name);
        salvo_backend::names::unit_tag_struct(self.s.symbols, key).unwrap_or_else(|| s.name.rsplit('.').next().unwrap_or(&s.name).to_string())
    }

    /// The class line(s) of a struct, by its last name segment.
    fn struct_class(&mut self, s: &StructDecl, indent: usize) {
        self.struct_class_of(s, indent, None);
    }

    /// A struct's class, implementing `sup` when it is given.
    fn struct_class_of(&mut self, s: &StructDecl, indent: usize, sup: Option<&str>) {
        let sup = sup.map(|m| format!(" : {m}")).unwrap_or_default();
        let pad = "    ".repeat(indent);
        let tps = self.decl_type_params(&s.name, &s.type_params);
        let name = self.struct_class_name(s);
        if s.fields.is_empty() {
            self.out.push_str(&format!("{pad}class {name}{tps}{sup}\n"));
        } else {
            self.out.push_str(&format!("{pad}data class {name}{tps}(\n"));
            for f in &s.fields {
                // [kt-field-canbe-mut] One property for both shapes, which
                // needs the `Mut` rendering to be a subtype of the plain one.
                if f.canbe_mut {
                    if let Ty::Named { name, .. } = f.ty.strip_quals() {
                        if crate::intrinsics::drop_mut_suffix(name).is_some() {
                            self.error(messages::kt_field_canbe_mut_mut_not_subtype(&f.name));
                        }
                    }
                }
                let ty = self.ty(&f.ty);
                let kw = if s.canbe_mut { "var" } else { "val" };
                // A field's default is the parameter's too, so a host can
                // leave it out [struct-defaults].
                let default = match &f.default {
                    Some(e) => format!(" = {}", self.expr(e, indent + 1)),
                    None => String::new(),
                };
                self.out.push_str(&format!("{pad}    {kw} {}: {ty}{default},\n", kt_ident(&f.name)));
            }
            self.out.push_str(&format!("{pad}){sup}\n"));
        }
    }

    fn params(&mut self, params: &[salvo_core::ir::Param]) -> String {
        let mut parts = Vec::new();
        for p in params {
            // [fn-variadic] the tail arrives as one array of the element type.
            let ty = self.ty(&p.ty);
            parts.push(format!("{}: {ty}", kt_local(&p.local)));
        }
        parts.join(", ")
    }

    fn interface_decl(&mut self, i: &InterfaceDecl) {
        let tps = self.decl_type_params(&i.name, &i.type_params);
        self.out.push_str(&format!("interface {}{tps} {{\n", i.name));
        for m in &i.members {
            let ps = self.params(&m.params);
            let ret = self.ret_ty(&m.ret);
            let mtps = self.type_params(&m.type_params);
            self.out.push_str(&format!("    fun{mtps} {}({ps}){ret}\n", kt_ident(&m.emitted_name)));
        }
        // [kt-message-arms] The effect's message arms (`Inventory.Reserve`),
        // nested in it: a namespace of the effect's name cannot be an
        // `object` beside the interface.
        let prefix = format!("{}.", i.name);
        let arms: Vec<&StructDecl> = self.module.decls.iter().filter_map(|d| match d {
            Decl::Struct(s) if s.name.strip_prefix(&prefix).is_some_and(|r| !r.contains('.')) => Some(s),
            _ => None,
        }).collect();
        // [kt-message-union] The structs implement the marker of the effect's `message[E]`,
        // which is how a set of messages is told from another at run time.
        let marker = if arms.is_empty() { None } else { self.s.symbols.key_of_id(i.id).and_then(|k| self.message_marker_name(k)) };
        let saved = std::mem::take(&mut self.out);
        if let Some(m) = &marker {
            self.out.push_str(&format!("    interface {m}\n"));
        }
        for a in &arms {
            self.struct_class_of(a, 1, marker.as_deref());
        }
        let nested = std::mem::replace(&mut self.out, saved);
        self.out.push_str(&nested);
        self.out.push_str("}\n");
        for a in &arms {
            if a.has_wire_form {
                let saved = std::mem::take(&mut self.out);
                self.struct_codec(a);
                let codec = std::mem::replace(&mut self.out, saved);
                self.out.push_str(&codec);
            }
        }
        self.monitor_stub(i);
        if i.actor {
            self.actor_interface(i);
        }
        // [platform-abi] The host-facing interface and adapter, when a
        // platform impl implements this interface.
        if let Some(impls) = self.s.platform_impls.get(self.s.symbols.key_of_id(i.id).unwrap_or(&i.name)).cloned() {
            let iface = crate::emit::platform_interface_name(&i.name);
            self.out.push_str(&format!("\ninterface {iface}{tps} {{\n"));
            for m in &i.members {
                let ps = self.params(&m.params);
                let ret = self.ret_ty(&m.ret);
                self.out.push_str(&format!("    fun {}({ps}){ret}\n", kt_ident(&m.emitted_name)));
            }
            self.out.push_str("}\n");
            self.out.push_str(&format!("\nopen class __Platform_{0}_{tps}(private val impl: {iface}{tps}) : {0}{tps} {{\n", i.name));
            for m in &i.members {
                // A generic platform effect's `T?` member is instantiated where the effect is used,
                // which the adapter does not see: refused whole, as a nested optional is.
                if i.type_params.is_empty() {
                    self.refuse_boxed_host_signature(&m.params, &m.ret, &m.name);
                } else if !self.module.path.is_std_rooted() && m.params.iter().map(|p| &p.ty).chain(std::iter::once(&m.ret)).any(mentions_any_box) {
                    let name = m.name.clone();
                    self.error(messages::kt_option_box_unsupported(&format!("the member `{name}` of a generic platform effect, which answers or takes an optional of a type variable,")));
                }
                let ps = self.params(&m.params);
                let ret = self.ret_ty(&m.ret);
                // [platform-check] what the host hands back is checked (D7):
                // the result, and what it sends on a `Reply<T>`. A host
                // project's adapter only has to type-check the implementation.
                let checking = !self.s.abi;
                let mut args: Vec<String> = Vec::new();
                for p in &m.params {
                    let name = kt_local(&p.local);
                    let payload = match p.ty.strip_quals() {
                        Ty::Named { name: n, args, .. } if n == "Reply" && args.len() == 1 => Some(args[0].clone()),
                        Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => None,
                        _ => None,
                    };
                    match (p.check.as_ref().filter(|_| checking), payload) {
                        (Some(plan), Some(payload)) => {
                            let ty = self.ty(&payload);
                            let what = format!("what the host sent on `{}.{}`", i.name, m.name);
                            let body = self.boundary_check(plan, "__c_", &what, 3);
                            args.push(format!("{name}.checked {{ __any_ ->\n            @Suppress(\"UNCHECKED_CAST\") val __c_ = __any_ as {ty}\n{body}            __c_\n        }}"));
                        }
                        _ => args.push(name),
                    }
                }
                let call = format!("impl.{}({})", kt_ident(&m.emitted_name), args.join(", "));
                match m.result_check.as_ref().filter(|_| checking) {
                    Some(plan) => {
                        let what = format!("`{}.{}`'s result", i.name, m.name);
                        let body = self.boundary_check(plan, "__r_", &what, 2);
                        self.out.push_str(&format!("    override fun {}({ps}){ret} {{\n        val __r_ = {call}\n{body}        return __r_\n    }}\n", kt_ident(&m.emitted_name)));
                    }
                    None => self.out.push_str(&format!("    override fun {}({ps}){ret} = {call}\n", kt_ident(&m.emitted_name))),
                }
            }
            self.out.push_str("}\n");
            // [platform-factory] the factories of each member's result and
            // reply payloads.
            for m in &i.members {
                if !m.factories.is_empty() {
                    let sets = m.factories.clone();
                    self.factory_object(&salvo_core::abi::upper_camel(&m.name), &sets);
                }
            }
            let _ = impls;
        }
    }

    /// [kt-host-abi] [kt-option-box] A program's host code is hand-written and does not know the
    /// box: a nested optional in a platform signature is refused (an optional of a type variable
    /// is refused at a call that binds it to a type that may be `None`, `call`). std's hosts build
    /// their `T?` with `salvo.some` (audited, and exempt).
    fn refuse_boxed_host_signature(&mut self, params: &[salvo_core::ir::Param], ret: &Ty, name: &str) {
        if self.module.path.is_std_rooted() {
            return;
        }
        if params.iter().map(|p| &p.ty).chain(std::iter::once(ret)).any(mentions_box) {
            self.error(messages::kt_option_box_unsupported(&format!("the platform signature of `{name}`, which holds a nested optional,")));
        }
        if params.iter().map(|p| &p.ty).chain(std::iter::once(ret)).any(mentions_free) {
            self.error(messages::kt_free_union_host(&format!("`{name}`")));
        }
    }

    fn ret_ty(&mut self, ret: &Ty) -> String {
        if ret.is_none_ty() {
            String::new()
        } else {
            format!(": {}", self.ty(ret))
        }
    }

    /// [kt-throw-return] The return type of a fn that throws `throws`: `salvo.Try<T, M>`.
    fn ret_ty_throws(&mut self, ret: &Ty, throws: &Option<Ty>) -> String {
        match throws {
            None => self.ret_ty(ret),
            Some(m) => {
                let t = if ret.is_none_ty() { "Unit".to_string() } else { self.ty(ret) };
                format!(": {}<{t}, {}>", self.try_class(), self.ty(m))
            }
        }
    }

    /// The runtime class of a throwing fn's answer, spelled as the rest of the runtime is.
    fn try_class(&self) -> &'static str {
        self.s.needs_throw.set(true);
        "salvo.Try"
    }

    fn impl_decl(&mut self, h: &ImplDecl) {
        if h.intrinsic {
            // [backend-intrinsic] [backend-never-wrong] no intrinsic handler
            // has a Kotlin lowering.
            self.error(messages::kt_intrinsic_handler_unsupported(&h.name));
            return;
        }
        if h.platform {
            // [platform-abi] [kt-platform-handler] A platform handler is its
            // effect's adapter with the handler's constructor: what a `use`
            // constructs, so the implementation is only reached through it.
            let Some(Ty::Named { name: face, .. }) = h.faces.first().map(|f| f.strip_quals().clone()) else { return };
            let plain = salvo_core::typekey::plain(&face).to_string();
            let Some(iface) = self.interface_by_key(&face) else {
                self.error(messages::kt_platform_handler_effect_not_located(&h.name, &plain));
                return;
            };
            let ps = self.params(&h.ctor_params);
            let args: Vec<String> = h.ctor_params.iter().map(|p| kt_local(&p.local)).collect();
            self.out.push_str(&format!(
                "\nclass __Platform_{}_({ps}) : {}__Platform_{}_({}.{}({}))\n",
                h.name,
                self.pkg_prefix(iface.id.module()),
                iface.name,
                host_package(h.id.module()),
                h.name,
                args.join(", ")
            ));
            return;
        }
        let tps = self.decl_type_params(&h.name, &h.type_params);
        let mut ctor: Vec<String> = Vec::new();
        for p in &h.ctor_params {
            let ty = self.ty(&p.ty);
            ctor.push(format!("private val {}: {ty}", kt_local(&p.local)));
        }
        for (i, d) in h.deps.iter().enumerate() {
            let ty = self.ty(d);
            ctor.push(format!("private val __dep{i}_: {ty}"));
        }
        let faces = self.actor_faces(h);
        let is_actor = !faces.is_empty();
        if is_actor && faces.len() != h.faces.len() {
            self.error(messages::kt_mixed_unrendered(&h.name));
        }
        // [actor-mixed-handler] [kt-mixed] plain faces with `send fn` members: the
        // class is the servant alone; the faces are worn by `__Fac_H`.
        let mixed = self.is_mixed(h);
        let face_tys: Vec<String> = h.faces.iter().map(|f| self.ty(f)).collect();
        // [kt-handler-faces] A method in an effect's namespace is a method of
        // one face: the class wears no face itself, each face is its own object.
        let split = Self::is_split(h);
        let supers = if mixed || split || face_tys.is_empty() { String::new() } else { format!(" : {}", face_tys.join(", ")) };
        let ctor_list = if ctor.is_empty() { String::new() } else { format!("({})", ctor.join(", ")) };
        self.out.push_str(&format!("class {}{tps}{ctor_list}{supers} {{\n", h.name));
        if is_actor || mixed {
            let fields = self.actor_fields(h);
            self.out.push_str(&fields);
        }
        self.current_impl = Some(h.name.clone());
        self.in_facade = false;
        // [kt-throw-return] What a member's body may call by name beyond its own locals: the
        // constructor's parameters and the state fields.
        self.impl_locals = h.ctor_params.iter().map(|p| (p.local.clone(), p.ty.clone())).chain(h.state.iter().map(|f| (Local(f.name.clone()), f.ty.clone()))).collect();
        self.local_tys = self.impl_locals.clone();
        // [kt-throw-return] State defaults and `init` throw nothing: no fn's answer is theirs.
        self.throws = None;
        self.tries.clear();
        self.ret_ty = None;
        for f in &h.state {
            let ty = self.ty(&f.ty);
            let init = match &f.default {
                Some(e) => self.slot_expr(e, Some(&f.ty), 1),
                None => "kotlin.TODO()".to_string(),
            };
            // A state field is read in the members as a local is, so it is
            // spelled as one (`salvo` is `__l_salvo_`, apart from the package).
            self.out.push_str(&format!("    var {}: {ty} = {init}\n", kt_local(&Local(f.name.clone()))));
        }
        if let Some(init) = &h.init {
            if is_actor || mixed {
                // [handler-init] an actor's `init` is its first activation,
                // sent by the spawn as `__Priv_H.Init`.
                self.in_fn_params.clear();
                self.aliases.clear();
                self.handle_locks.clear();
                self.ret_is_unit = true;
                self.out.push_str("    fun init() {\n");
            } else {
                self.out.push_str("    init {\n");
            }
            self.assigned = init.body.as_ref().map(assigned_locals).unwrap_or_default();
            if let Some(b) = &init.body {
                self.block_stmts(b, 2);
            }
            self.out.push_str("    }\n");
        }
        let privs: Vec<String> = Self::private_sends(h, &faces).iter().map(|m| m.name.clone()).collect();
        if split {
            self.face_objects(h);
        }
        for m in &h.members {
            let private = privs.contains(&m.name);
            // A split handler's face members are in its face objects.
            if (split && !private) || (mixed && !m.send) {
                continue;
            }
            let name = self.impl_member_name_of(h, &m.name, Some(m));
            self.fn_decl(m, 1, Some(name), !private);
        }
        self.out.push_str("}\n");
        if mixed {
            // The façade: the sync members, sending to the servant.
            let mut fac_ctor: Vec<String> = vec!["private val __addr_: Int".to_string()];
            for p in &h.ctor_params {
                let ty = self.ty(&p.ty);
                fac_ctor.push(format!("private val {}: {ty}", kt_local(&p.local)));
            }
            self.out.push_str(&format!("\nclass __Fac_{}_{tps}({}) : {} {{\n", h.name, fac_ctor.join(", "), face_tys.join(", ")));
            self.in_facade = true;
            for m in h.members.iter().filter(|m| !m.send) {
                let name = self.impl_member_name_of(h, &m.name, Some(m));
                self.fn_decl(m, 1, Some(name), true);
            }
            self.in_facade = false;
            self.out.push_str("}\n");
        }
        self.current_impl = None;
        self.impl_locals.clear();
        if is_actor || mixed {
            self.actor_body(h, &faces);
        }
    }

    /// [kt-handler-faces] Whether some method of the handler is written in an
    /// effect's namespace (`fn A.close`).
    pub(crate) fn is_split(h: &ImplDecl) -> bool {
        h.members.iter().any(|m| m.name.contains('.'))
    }

    /// [kt-handler-faces] A split handler's faces: `__face_E_`, an object
    /// implementing the effect `E` with the methods that serve it, whose
    /// bodies read and write the handler's state as the class's own members.
    /// Two effects may share a member name and parameters, which one class
    /// implementing both could not hold.
    fn face_objects(&mut self, h: &ImplDecl) {
        let mut served: Vec<&str> = Vec::new();
        let mut refused = false;
        for face in &h.faces {
            let Ty::Named { name, args, .. } = face.strip_quals() else { continue };
            let plain = salvo_core::typekey::plain(name).to_string();
            let Some(iface) = self.interface_by_key(name) else {
                self.error(messages::kt_handler_faces_no_interface(&h.name, &plain));
                refused = true;
                continue;
            };
            if !args.is_empty() {
                self.error(messages::kt_handler_faces_generic_face(&h.name, &plain));
                refused = true;
                continue;
            }
            let face_ty = self.ty(face);
            self.out.push_str(&format!("    val {}: {face_ty} = object : {face_ty} {{\n", Self::face_field(name)));
            for m in &iface.members {
                let Some(f) = Self::method_for(h, &iface.name, m) else {
                    self.error(messages::kt_handler_faces_no_method(&h.name, &plain, &m.name));
                    refused = true;
                    continue;
                };
                served.push(&f.name);
                self.fn_decl(f, 2, Some(kt_ident(&m.emitted_name)), true);
            }
            self.out.push_str("    }\n");
        }
        // A method no face's member takes would be dropped from the class.
        for f in h.members.iter().filter(|f| !f.send && !refused) {
            if !served.contains(&f.name.as_str()) {
                self.error(messages::kt_handler_faces_unserved(&h.name, &f.name));
            }
        }
    }

    /// [kt-handler-faces] `inst`, a value of the handler type `ty`, as the face
    /// the interface `interface` declares: the face object of a split handler.
    fn as_interface(&self, inst: String, ty: &Ty, interface: &salvo_core::ir::DeclId) -> String {
        let Ty::Named { name: hn, .. } = ty.strip_quals() else { return inst };
        let Some(h) = self.s.ir.modules.iter().flat_map(|m| &m.decls).find_map(|d| match d {
            Decl::Impl(h) if h.name == salvo_core::typekey::plain(hn) => Some(h),
            _ => None,
        }) else {
            return inst;
        };
        match self.face_field_of(h, interface) {
            Some(field) => format!("{inst}.{field}"),
            None => inst,
        }
    }

    /// [kt-handler-faces] The property holding the face object of the interface
    /// `interface` in the split handler `h`; `None` for a handler that is not split.
    pub(crate) fn face_field_of(&self, h: &ImplDecl, interface: &salvo_core::ir::DeclId) -> Option<String> {
        if !Self::is_split(h) {
            return None;
        }
        h.faces.iter().find_map(|f| match f.strip_quals() {
            Ty::Named { name, .. } if self.interface_by_key(name).is_some_and(|i| i.id == *interface) => Some(Self::face_field(name)),
            _ => None,
        })
    }

    /// [kt-handler-faces] `inst`, a value of the handler type `ty`, as its face `face`:
    /// the face object of a split handler, the instance itself otherwise.
    pub(crate) fn as_face(&self, inst: String, ty: &Ty, face: &Ty) -> String {
        let (Ty::Named { name: hn, .. }, Ty::Named { name: fname, .. }) = (ty.strip_quals(), face.strip_quals()) else { return inst };
        let split = self.s.ir.modules.iter().flat_map(|m| &m.decls).any(|d| matches!(d, Decl::Impl(h) if h.name == salvo_core::typekey::plain(hn) && Self::is_split(h)));
        if !split {
            return inst;
        }
        format!("{inst}.{}", Self::face_field(fname))
    }

    /// [kt-handler-faces] The property of a split handler that is the face of
    /// the effect keyed `key` (its key, so two effects of one name differ).
    pub(crate) fn face_field(key: &str) -> String {
        let key: String = key.chars().map(|c| if c.is_alphanumeric() || c == '_' { c } else { '_' }).collect();
        format!("__face_{key}_")
    }

    /// [kt-handler-faces] The method of `h` implementing the member `m` of the
    /// effect `effect`: those that serve the name, then the one whose parameters match.
    fn method_for<'h>(h: &'h ImplDecl, effect: &str, m: &salvo_core::ir::Member) -> Option<&'h FnDecl> {
        let served: Vec<&FnDecl> = h.members.iter().filter(|f| f.send == m.send && salvo_core::handler_method_serves(&f.name, effect, &m.name)).collect();
        let own = |f: &FnDecl| -> Vec<Ty> { f.params.iter().skip(f.effect_params).take(f.params.len() - f.effect_params - f.implicit_params).map(|p| p.ty.strip_quals().clone()).collect() };
        let want: Vec<Ty> = m.params.iter().map(|p| p.ty.strip_quals().clone()).collect();
        match served.as_slice() {
            [one] => Some(*one),
            many => many.iter().copied().find(|f| own(f) == want).or_else(|| many.iter().copied().find(|f| own(f).len() == want.len())),
        }
    }

    /// [actor-mixed-handler] Every face a plain effect, and a `send fn` member.
    pub(crate) fn is_mixed(&self, h: &ImplDecl) -> bool {
        !h.faces.is_empty() && h.members.iter().any(|m| m.send) && self.actor_faces(h).is_empty()
    }

    /// The value a body ends in, returned; a body that throws answers it in a `salvo.Try`, and a
    /// `None` one that has no value answers `Unit` [kt-throw-return].
    fn body_value(&mut self, body: &Block, indent: usize) {
        let pad = "    ".repeat(indent);
        match &body.value {
            Some(v) => {
                let code = if self.throws.is_some() {
                    self.returned(v, indent, false)
                } else {
                    let slot = self.ret_ty.clone();
                    self.slot_expr(v, slot.as_ref(), indent)
                };
                self.out.push_str(&format!("{pad}return {code}\n"));
            }
            None if self.throws.is_some() && self.ret_is_unit && !matches!(body.stmts.last(), Some(Stmt::Return(..))) => {
                self.out.push_str(&format!("{pad}return {}(Unit)\n", self.try_class()));
            }
            None => {}
        }
    }

    /// `v`, the value a throwing fn returns, as its answer: in a `salvo.Try`, or a throwing call
    /// that is the whole answer returned as the callee's own `Try` where the two agree
    /// [kt-throw-return]. `bridge` converts it to the fn's result type first, as a `return` does.
    fn returned(&mut self, v: &Expr, indent: usize, bridge: bool) -> String {
        if matches!(v.ty, Ty::Never) {
            return self.expr(v, indent);
        }
        self.forward_call = self.tries.is_empty() && matches!(&v.kind, ExprKind::Call { type_args, .. } if type_args.is_empty());
        self.forwarded = false;
        let slot = self.ret_ty.clone();
        let code = self.slot_expr(v, slot.as_ref(), indent);
        self.forward_call = false;
        if std::mem::take(&mut self.forwarded) {
            return code;
        }
        let code = match self.ret_ty.clone() {
            Some(r) if bridge => {
                let from = self.src_ty(v);
                self.bridge(&code, &from, &r)
            }
            _ => code,
        };
        format!("{}({code})", self.try_class())
    }

    fn fn_decl(&mut self, f: &FnDecl, indent: usize, member: Option<String>, overrides: bool) {
        if f.kind == FnKind::Intrinsic {
            return;
        }
        let pad = "    ".repeat(indent);
        // [effect-generic-decl] a fn generic only over effects is emitted without them.
        let file_idx = self.s.decl_index.loc(f.id).map(|l| l.file);
        let erased_fn = file_idx.is_some_and(|fi| match self.s.program.modules[fi].items.get(self.s.decl_index.loc(f.id).map_or(usize::MAX, |l| l.item)) {
            Some(salvo_syntax::ast::Item::Fn(af)) => self.s.erased.fns.contains(&(fi, af.name.span)),
            _ => false,
        });
        let tps = if erased_fn { String::new() } else { self.type_params(&f.type_params) };
        self.effect_vars = f.type_params.iter().filter(|t| t.effect).map(|t| t.name.clone()).collect();
        let mut ps = self.params(&f.params);
        let ret = self.ret_ty_throws(&f.ret, &f.throws);
        let is_member = member.is_some();
        // [cli-args] The emitted entry takes the JVM argument array when the
        // program reads argv; the Salvo `main` signature is unchanged.
        let is_main_entry = !is_member && f.name == "main" && indent == 0;
        if is_main_entry && self.s.emit_args {
            ps = "args: Array<String>".to_string();
        }
        let kw = if is_member && overrides { "override fun" } else { "fun" };
        let name = match member {
            Some(n) => n,
            None => self.fn_ident(&f.id),
        };
        self.in_fn_params = f.params.iter().map(|p| kt_local(&p.local)).collect();
        self.local_tys = self.impl_locals.clone();
        for p in &f.params {
            self.local_tys.insert(p.local.clone(), p.ty.clone());
        }
        self.assigned = f.body.as_ref().map(assigned_locals).unwrap_or_default();
        self.aliases.clear();
        self.handle_locks.clear();
        self.ret_is_unit = f.ret.is_none_ty();
        self.ret_ty = Some(f.ret.clone());
        self.throws = f.throws.clone();
        self.tries.clear();
        if f.kind == FnKind::Platform {
            self.refuse_boxed_host_signature(&f.params, &f.ret, &f.name);
            // [platform-fn] the host's fn, by its package.
            let args: Vec<String> = f
                .params
                .iter()
                .skip(f.effect_params)
                .map(|p| match salvo_core::ir::platform_callback_effects(f, p) {
                    // [effect-var] A callback over the fn's effects is handed
                    // to the host as a lambda that passes them.
                    Some(fx) => {
                        let arity = match p.ty.strip_quals() {
                            Ty::Fn { params, .. } => params.len(),
                            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => 0,
                            _ => 0,
                        };
                        let xs: Vec<String> = (0..arity).map(|k| format!("__x{k}_")).collect();
                        let mut call: Vec<String> = fx.iter().map(kt_local).collect();
                        call.extend(xs.iter().cloned());
                        format!("{{ {} -> {}({}) }}", xs.join(", "), kt_local(&p.local), call.join(", "))
                    }
                    None => kt_local(&p.local),
                })
                .collect();
            let call = format!("{}.{}({})", host_package(f.id.module()), kt_ident(&f.name.replace('.', "_")), args.join(", "));
            // [platform-check] the wrapper checks the result (D7); a host
            // project's wrappers carry no checks.
            match f.result_check.as_ref().filter(|_| !self.s.abi) {
                Some(plan) => {
                    let what = format!("`platform fn {}`'s result", f.name);
                    let body = self.boundary_check(plan, "__r_", &what, indent + 1);
                    let inner = "    ".repeat(indent + 1);
                    self.out.push_str(&format!("{pad}{kw}{tps} {name}({ps}){ret} {{\n{inner}val __r_ = {call}\n{body}{inner}return __r_\n{pad}}}\n"));
                }
                None => self.out.push_str(&format!("{pad}{kw}{tps} {name}({ps}){ret} = {call}\n")),
            }
            // [platform-factory] the result's factories, after the wrapper.
            if let Some(fx) = f.factories.clone() {
                self.factory_object(&salvo_core::abi::upper_camel(&f.name), &[fx]);
            }
            return;
        }
        let Some(body) = &f.body else {
            self.out.push_str(&format!("{pad}{kw}{tps} {name}({ps}){ret}\n"));
            return;
        };
        let saved = std::mem::take(&mut self.out);
        if is_main_entry {
            // [cli-args] Capture argv before anything can read it, beside the
            // protocol registration.
            if self.s.emit_args {
                self.out.push_str("    salvo.SalvoArgs.set(args)\n");
            }
            let prelude = self.protocol_prelude();
            self.out.push_str(&prelude);
        }
        self.block_stmts(body, indent + 1);
        self.body_value(body, indent + 1);
        let body_code = std::mem::replace(&mut self.out, saved);
        // [kt-suppress-cast] A body that casts (a union payload, a `canbe
        // Mut` field) is annotated: neither the unchecked nor the useless
        // cast warning is the author's to silence.
        if body_code.contains(" as ") {
            self.out.push_str(&format!("{pad}@Suppress(\"UNCHECKED_CAST\", \"USELESS_CAST\", \"UNNECESSARY_SAFE_CALL\")\n"));
        }
        self.out.push_str(&format!("{pad}{kw}{tps} {name}({ps}){ret} {{\n{body_code}{pad}}}\n"));
    }

    // -------------------------------------------------------- statements --

    fn block_stmts(&mut self, b: &Block, indent: usize) {
        self.stmts(&b.stmts, indent);
    }

    fn stmts(&mut self, stmts: &[Stmt], indent: usize) {
        let mut i = 0;
        while i < stmts.len() {
            // [loop-do] [kt-do-while] A `do` loop's lowering, written as
            // Kotlin's own `do { … } while (c)`.
            if let Some(dw) = salvo_backend::do_while::do_while(stmts, i) {
                if self.do_while(&dw, indent) {
                    i += 2;
                    continue;
                }
            }
            self.stmt(&stmts[i], indent);
            i += 1;
        }
    }

    /// [kt-do-while] Writes `dw` as a native `do { … } while (c)`, unless its
    /// test runs statements of its own or the condition names a local the
    /// body declares at its top level (Kotlin's condition is in the body's
    /// scope): then nothing is written and the flag loop is kept. Kotlin's
    /// `continue` reaches the condition, as Salvo's does.
    fn do_while(&mut self, dw: &salvo_backend::do_while::DoWhile<'_>, indent: usize) -> bool {
        if !dw.test.is_empty() {
            return false;
        }
        let saved = std::mem::take(&mut self.out);
        let cond = self.expr(dw.cond, indent);
        let cond_code = std::mem::replace(&mut self.out, saved);
        let declared: HashSet<String> = dw.declared().map(kt_local).collect();
        let captured = cond
            .split(|c: char| !(c.is_alphanumeric() || c == '_'))
            .any(|w| declared.contains(w));
        if captured || !cond_code.is_empty() {
            return false;
        }
        let pad = "    ".repeat(indent);
        self.out.push_str(&format!("{pad}do {{\n"));
        self.stmts(dw.body, indent + 1);
        self.out.push_str(&format!("{pad}}} while ({cond})\n"));
        true
    }

    fn stmt(&mut self, s: &Stmt, indent: usize) {
        let pad = "    ".repeat(indent);
        match s {
            Stmt::Unpack { locals, from, from_ty, variant, .. } => {
                // [actor-dispatch] The payload of the variant just tested.
                for (l, lty) in locals {
                    self.local_tys.insert(l.clone(), lty.clone());
                }
                let msg = kt_local(&from.root);
                if let Ty::Named { name, .. } = from_ty.strip_quals() {
                    if let Some((e, _)) = self.generated_enum(name) {
                        let path = self.type_path(name);
                        let v = &e.variants[*variant];
                        for ((l, _), (field, _)) in locals.iter().zip(&v.fields) {
                            self.out.push_str(&format!("{pad}val {} = ({msg} as {path}.{}).{}\n", kt_local(l), v.name, kt_local(&Local(field.clone()))));
                        }
                    }
                }
            }
            Stmt::Loop { body, .. } => {
                self.out.push_str(&format!("{pad}while (true) {{\n"));
                self.block_stmts(body, indent + 1);
                self.out.push_str(&format!("{pad}}}\n"));
            }
            Stmt::ForEach { local, ty, iterable, body, .. } => {
                self.local_tys.insert(local.clone(), ty.clone());
                let mut it = self.expr(iterable, indent);
                // [platform-iterable] an iterable platform type loops over its
                // host's `each`.
                if let Ty::Named { name, .. } = iterable.ty.strip_quals() {
                    let host_iterable = self.s.symbols.intrinsic_types.get(name.as_str()).is_some_and(|d| d.platform && d.iterable);
                    if host_iterable {
                        if let Some(m) = self.s.symbols.key_modules.get(name.as_str()).cloned() {
                            let each = salvo_core::case::camel(&format!("each{}", salvo_core::naming::each_suffix(self.s.program, &m, name)));
                            it = format!("{}.{each}({it})", host_package(&m));
                        }
                    }
                }
                self.out.push_str(&format!("{pad}for ({} in {it}) {{\n", kt_local(local)));
                self.block_stmts(body, indent + 1);
                self.out.push_str(&format!("{pad}}}\n"));
            }
            Stmt::Let { local, ty, value, .. } => {
                if let ExprKind::Handle { instance } = &value.kind {
                    if let ExprKind::Read { place, .. } = &instance.through_arm().kind {
                        if place.steps.is_empty() && !self.handle_locks.contains_key(&place.root) {
                            let lock = format!("__lock_{}_", kt_local(&place.root));
                            self.out.push_str(&format!("{pad}val {lock} = java.util.concurrent.locks.ReentrantLock()\n"));
                            self.handle_locks.insert(place.root.clone(), lock);
                        }
                    }
                }
                self.expect = if is_value_join(value) { self.sealed(ty).map(|_| ty.clone()) } else { None };
                let code = self.slot_expr(value, Some(ty), indent);
                self.expect = None;
                let src = self.src_ty(value);
                let code = self.bridge(&code, &src, ty);
                self.local_tys.insert(local.clone(), ty.clone());
                let t = self.ty(ty);
                // `val` unless the fn assigns the local somewhere.
                let kw = if self.assigned.contains(local) { "var" } else { "val" };
                self.out.push_str(&format!("{pad}{kw} {}: {t} = {code}\n", kt_local(local)));
            }
            Stmt::Alias { local, ty, place, .. } => {
                // [ir-alias] a reference to the place's object.
                self.local_tys.insert(local.clone(), ty.clone());
                let code = self.place(place, indent);
                let t = self.ty(ty);
                self.out.push_str(&format!("{pad}val {}: {t} = {code}\n", kt_local(local)));
            }
            // [ir-retype] Spelled before emission (`salvo_backend::retype`).
            Stmt::Retype { .. } => unreachable!("a re-typing is spelled before emission"),
            Stmt::Narrow { local, ty, from, from_ty, because, trace, .. } => {
                let src = self.place(from, indent);
                // [error-trace-store] [kt-trace-hidden-field] The trace of the `Result` whose `Err`
                // arm this selects, bound for the throws of the arm.
                if let Some(t) = trace {
                    self.local_tys.insert(t.clone(), Ty::Trace);
                    self.out.push_str(&format!("{pad}val {}: salvo.Trace? = salvo.traceOf({src})\n", kt_local(t)));
                }
                // [kt-union-class] A sealed optional narrowed past `None` (`j ?: …` over a
                // `Json?`) is that union: the IR may name its arms positionally.
                let sealed_ty = self.narrowed_sealed(from_ty, ty);
                let ty = sealed_ty.as_ref().unwrap_or(ty);
                // The arm the justification names tells same-typed arms
                // apart (`Result<Int, Int>`).
                let test = match because {
                    salvo_core::ir::Justification::Test { test } => self.test_arms.get(&(test.0, usize::MAX)).cloned(),
                    salvo_core::ir::Justification::Arm { switch, arm } => self.test_arms.get(&(switch.0, *arm)).cloned(),
                    salvo_core::ir::Justification::Held { arm, .. } => Some(ArmTest::Arm(*arm)),
                    _ => None,
                };
                // [tag-ir] A local typed as one tagged arm holds its payload: narrowed to the
                // payload, it is that value (the test that named the arm was the storage's).
                let payload_of_arm = salvo_core::ir::narrows_to_own_payload(from_ty, ty);
                let code = match test {
                    _ if payload_of_arm => src.clone(),
                    Some(ArmTest::Arm(i)) if from_ty.strip_quals().value_arms().len() >= 2 => {
                        let cls = self.arm_star(from_ty, i);
                        let t = self.ty(ty);
                        let value = self.arm_value(from_ty, i);
                        format!("(({src} as {cls}){value} as {t})")
                    }
                    _ => self.narrow_code(&src, from_ty, ty),
                };
                self.local_tys.insert(local.clone(), ty.clone());
                let t = self.ty(ty);
                // [kt-mutability] A narrowing is a fresh local: `var` when the
                // fn writes it (an `is T name` binding stepped or assigned, a
                // narrowing a step writes along with its storage [ir-narrow]).
                let kw = if self.assigned.contains(local) { "var" } else { "val" };
                self.out.push_str(&format!("{pad}{kw} {}: {t} = {code}\n", kt_local(local)));
            }
            Stmt::Assign { place, value } => {
                let v = self.expr(value, indent);
                let p = self.place(place, indent);
                self.out.push_str(&format!("{pad}{p} = {v}\n"));
            }
            Stmt::Expr(e) => {
                let code = self.expr(e, indent);
                self.out.push_str(&format!("{pad}{code}\n"));
            }
            Stmt::Return(None, _) if self.throws.is_some() => self.out.push_str(&format!("{pad}return {}(Unit)\n", self.try_class())),
            // [kt-throw-return] A fn that throws returns its value in a `salvo.Try`.
            Stmt::Return(Some(e), _) if self.throws.is_some() => {
                let unit = format!("return {}(Unit)", self.try_class());
                if self.ret_is_unit && matches!(e.kind, ExprKind::Unit) {
                    self.out.push_str(&format!("{pad}{unit}\n"));
                } else if self.ret_is_unit && !matches!(&e.kind, ExprKind::Call { type_args, .. } if type_args.is_empty()) {
                    let code = self.expr(e, indent);
                    self.out.push_str(&format!("{pad}{code}\n{pad}{unit}\n"));
                } else if !self.ret_is_unit && e.ty.is_none_ty() && !matches!(e.kind, ExprKind::MakeNone | ExprKind::Unit) && !matches!(e.ty, Ty::Never) {
                    let code = self.expr(e, indent);
                    self.out.push_str(&format!("{pad}{code}\n{pad}return {}(null)\n", self.try_class()));
                } else {
                    let code = self.returned(e, indent, true);
                    self.out.push_str(&format!("{pad}return {code}\n"));
                }
            }
            Stmt::Return(None, _) => self.out.push_str(&format!("{pad}return\n")),
            Stmt::Return(Some(e), _) => {
                let slot = self.ret_ty.clone();
                let code = self.slot_expr(e, slot.as_ref(), indent);
                let code = match self.ret_ty.clone() {
                    Some(r) => {
                        let from = self.src_ty(e);
                        self.bridge(&code, &from, &r)
                    }
                    None => code,
                };
                // [kt-none-unit] a `None`-returning fn returns bare.
                if self.ret_is_unit && !matches!(e.kind, ExprKind::Unit) {
                    self.out.push_str(&format!("{pad}{code}\n{pad}return\n"));
                } else if self.ret_is_unit {
                    self.out.push_str(&format!("{pad}return\n"));
                } else if e.ty.is_none_ty()
                    && !matches!(e.kind, ExprKind::MakeNone | ExprKind::Unit)
                    && !matches!(e.ty, Ty::Never)
                {
                    // [type-none-unit] A `None`-typed expression returned where
                    // an optional is expected: evaluate it (it may have an
                    // effect, `return ignore(_)`), then return the absent
                    // `null`.
                    self.out.push_str(&format!("{pad}{code}\n{pad}return null\n"));
                } else {
                    self.out.push_str(&format!("{pad}return {code}\n"));
                }
            }
            Stmt::Break => self.out.push_str(&format!("{pad}break\n")),
            Stmt::Continue => self.out.push_str(&format!("{pad}continue\n")),
            // [ir-obligation] A ledger directive: metadata for the IR-level
            // linear check, no runtime effect.
            Stmt::Obligation(_) => {}
        }
    }

    /// [ir-narrow] Reading a narrowed value out of its storage: the arm's
    /// payload of a wrapper union, the value of an optional, or the storage
    /// itself when Kotlin's own type suffices.
    fn narrow_code(&mut self, src: &str, from_ty: &Ty, ty: &Ty) -> String {
        let from_arms: Vec<Ty> = from_ty.strip_quals().value_arms().into_iter().cloned().collect();
        let n = from_arms.len();
        if ty.is_none_ty() {
            return "null".to_string();
        }
        // [kt-option-box] One level off an optional that may hold a box: its payload, read out
        // of the box when it is one. Seen as `Any?` first, so Kotlin casts nothing on the way.
        if boxes(from_ty) && option_levels(ty) < option_levels(from_ty) {
            let payload = option_payload(from_ty).cloned().unwrap_or_else(Ty::none);
            let t = self.ty(&payload);
            let one = if payload.is_none_ty() { "null".to_string() } else { format!("(salvo.unsome(({src} as Any?)!!) as {t})") };
            return if option_levels(ty) + 1 < option_levels(from_ty) { self.narrow_code(&one, &payload, ty) } else { one };
        }
        // [kt-union-class] A sealed union's optional to the union.
        if let (Some(f), Some(t)) = (self.sealed(from_ty), self.sealed(ty)) {
            if f.path == t.path && f.nullable && !t.nullable {
                return format!("{src}!!");
            }
        }
        if n >= 2 {
            // A wrapper union: one arm's payload (the arm may itself be a
            // union), or a sub-union rewrapped.
            // [proj-mixed] The arm itself first, then one of its runtime
            // type: `Str in xs | Str` keeps a projection arm beside the
            // owned arm of the same erased type, told apart by projectness.
            let at = from_arms
                .iter()
                .position(|a| salvo_core::types::same_repr(a, ty))
                .or_else(|| from_arms.iter().position(|a| erase_eq(a, ty) && a.is_proj() == ty.is_proj()))
                .or_else(|| from_arms.iter().position(|a| erase_eq(a, ty)));
            if let Some(i) = at {
                let cls = self.arm_star(from_ty, i);
                let t = self.ty(ty);
                let value = self.arm_value(from_ty, i);
                return format!("(({src} as {cls}){value} as {t})");
            }
            return self.rewrap(src, from_ty, ty);
        }
        if from_ty.strip_quals().has_none_arm() && !ty.strip_quals().has_none_arm() {
            return format!("{src}!!");
        }
        src.to_string()
    }

    /// The file of the module being emitted.
    fn module_file(&self) -> Option<usize> {
        self.s.program.files.iter().position(|f| f.module == self.module.path)
    }

    fn place(&mut self, p: &Place, indent: usize) -> String {
        let mut out = self.local_read(&p.root);
        for s in &p.steps {
            match s {
                Step::Field(f) => {
                    out.push('.');
                    out.push_str(&kt_ident(f));
                }
                Step::Tuple(i) => {
                    out.push('.');
                    out.push_str(&match i {
                        0 => "first".to_string(),
                        1 => "second".to_string(),
                        2 => "third".to_string(),
                        n => format!("v{n}"),
                    });
                }
                // [kt-index-trap] A subscript out of range traps with the
                // Salvo location of the index; the array is a place, so its
                // size is read without evaluating anything twice.
                Step::Index(e) => {
                    let i = self.expr(e, indent);
                    let at = self.module_file().map(|f| salvo_core::ir::trap_location(self.s.program, f, e.span)).unwrap_or_else(|| self.module.path.to_string());
                    self.s.needs_index = true;
                    out = format!("{out}[salvo.salvoIx({i}, {out}.size, {at:?})]");
                }
            }
        }
        out
    }

    fn local_read(&self, l: &Local) -> String {
        let name = kt_local(l);
        self.aliases.get(&name).cloned().unwrap_or(name)
    }

    // ------------------------------------------------------- expressions --

    /// [kt-throw-return] `x` where a value of the fn type `slot` is expected. A fn type that
    /// throws answers a `salvo.Try`, so a lambda written for it answers one whether or not its
    /// body throws, and a fn value that cannot throw is wrapped to answer one, as Rust's
    /// closures take their throw from their slot.
    fn slot_expr(&mut self, x: &Expr, slot: Option<&Ty>, indent: usize) -> String {
        let Some(slot) = slot.filter(|s| salvo_core::fn_type_throws(s).is_some()) else { return self.expr(x, indent) };
        match &x.kind {
            ExprKind::Lambda { .. } => {
                self.lambda_slot = Some(slot.clone());
                let code = self.expr(x, indent);
                self.lambda_slot = None;
                code
            }
            ExprKind::FnValue(r) if salvo_core::fn_type_throws(&x.ty).is_none() => {
                let code = self.expr(x, indent);
                let known = match r {
                    FnRef::Decl(id) => self.ir_fn(id).is_some_and(|f| f.throws.is_none()),
                    FnRef::Local(l) => self.local_tys.get(l).is_some_and(|t| salvo_core::fn_type_throws(t).is_none()),
                };
                match (known, x.ty.strip_quals()) {
                    (true, Ty::Fn { params, .. }) => {
                        let names: Vec<String> = (0..params.len()).map(|i| format!("__b{i}_")).collect();
                        let typed: Vec<String> = names.iter().zip(params).map(|(n, t)| format!("{n}: {}", self.ty(t))).collect();
                        format!("{{ {} -> {}(({code})({})) }}", typed.join(", "), self.try_class(), names.join(", "))
                    }
                    _ => code,
                }
            }
            _ => self.expr(x, indent),
        }
    }

    fn exprs(&mut self, es: &[Expr], indent: usize) -> Vec<String> {
        es.iter().map(|e| self.expr(e, indent)).collect()
    }

    fn block_value(&mut self, b: &Block, to: &Ty, indent: usize) -> String {
        // A block in value position: `run { … }` unless it is a bare value.
        if b.stmts.is_empty() {
            return match &b.value {
                Some(v) => {
                    let sealed = self.sealed(to).is_some();
                    self.expect = if sealed && is_value_join(v) { Some(to.clone()) } else { None };
                    let code = self.expr(v, indent);
                    self.expect = None;
                    if sealed && !is_value_join(v) { self.bridge(&code, &v.ty, to) } else { code }
                }
                None => "Unit".to_string(),
            };
        }
        let saved = std::mem::take(&mut self.out);
        self.block_stmts(b, indent + 1);
        if let Some(v) = &b.value {
            let sealed = self.sealed(to).is_some();
            self.expect = if sealed && is_value_join(v) { Some(to.clone()) } else { None };
            let code = self.expr(v, indent + 1);
            self.expect = None;
            let code = if sealed && !is_value_join(v) { self.bridge(&code, &v.ty, to) } else { code };
            self.out.push_str(&format!("{}{code}\n", "    ".repeat(indent + 1)));
        }
        let body = std::mem::replace(&mut self.out, saved);
        // [kt-stdlib-qualified] Qualified: a program's own `fn run` would
        // otherwise be the `run` this calls.
        format!("kotlin.run {{\n{body}{}}}", "    ".repeat(indent))
    }

    fn expr(&mut self, e: &Expr, indent: usize) -> String {
        let code = self.expr_kind(e, indent);
        // [kt-option-box] A generic call answering a nested optional: Kotlin types it as the
        // callee's `T?` at the inferred `T` and would cast a box to that `T`; seen as `Any?`
        // first, it casts nothing.
        // At a type argument that may be `None`, an argument that holds a box (an `Any?`) makes
        // Kotlin infer a wider `T` than the IR's: the result is cast back to the IR's type.
        let (type_args, args) = match &e.kind {
            ExprKind::Call { type_args, args, .. } | ExprKind::MemberCall { type_args, args, .. } => (type_args.as_slice(), args.as_slice()),
            _ => (&[][..], &[][..]),
        };
        match &e.kind {
            ExprKind::Call { target: FnRef::Decl(id), type_args, .. } => self.check_row_call(free::RowCallee::Fn(*id), type_args),
            ExprKind::MemberCall { member, type_args, .. } => self.check_row_call(free::RowCallee::Member(member.interface, member.index), type_args),
            _ => {}
        }
        // [kt-none-unit] A generic call answering `None` at a type variable bound to `None`
        // reads its `T` out of a `T?` as the inner `null`: the value is `Unit` whatever it held.
        if !type_args.is_empty() && e.ty.is_none_ty() && args.iter().any(|a| mentions_box(&a.ty)) {
            return format!("({code}).let {{ kotlin.Unit }}");
        }
        if !type_args.is_empty() && !e.ty.is_none_ty() && !matches!(e.ty, Ty::Never) {
            if boxes(&e.ty) && !var_payload(&e.ty) {
                return format!("({code} as Any?)");
            }
            if args.iter().any(|a| mentions_box(&a.ty)) && type_args.iter().any(|t| t.strip_quals().has_none_arm() || t.is_none_ty()) {
                let t = self.ty(&e.ty);
                return format!("({code} as {t})");
            }
        }
        code
    }

    fn expr_kind(&mut self, e: &Expr, indent: usize) -> String {
        let pad = "    ".repeat(indent);
        match &e.kind {
            ExprKind::Int(v) => v.to_string(),
            ExprKind::Long(v) => format!("{v}L"),
            ExprKind::Float(v) => format!("{v:?}f"),
            ExprKind::Double(v) => format!("{v:?}"),
            ExprKind::Bool(v) => v.to_string(),
            ExprKind::Char(c) => format!("'{}'", escape_string(&c.to_string())),
            ExprKind::Str(s) => format!("\"{}\"", escape_string(s)),
            ExprKind::Unit => "Unit".to_string(),
            ExprKind::MakeNone => "null".to_string(),
            ExprKind::Read { place, .. } => {
                let code = self.place(place, indent);
                // [kt-field-canbe-mut] a `canbe Mut` field is declared at the
                // plain type; a read the checker typed `Mut` casts back.
                if matches!(place.steps.last(), Some(Step::Field(_))) {
                    if let Ty::Qualified { quals, base } = &e.ty {
                        if quals.iter().any(|q| q.name == "Mut") {
                            let mut_ty = self.ty(&e.ty);
                            let plain_ty = self.ty(base);
                            if mut_ty != plain_ty {
                                return format!("({code} as {mut_ty})");
                            }
                        }
                    }
                }
                code
            }
            ExprKind::Call { target, type_args, args, .. } => self.call(e, target, type_args, args, indent),
            // [actor-dispatch] A member of a handler instance, called directly.
            ExprKind::HandlerCall { instance, member, args, .. } => {
                let mut inst = self.expr(instance, indent);
                let name = match member {
                    salvo_core::ir::HandlerMember::Face(m) => {
                        inst = self.as_interface(inst, &instance.ty, &m.interface);
                        self.member_name(m)
                    }
                    salvo_core::ir::HandlerMember::Own(n) => kt_ident(n),
                };
                let a = self.exprs(args, indent);
                format!("{inst}.{name}({})", a.join(", "))
            }
            ExprKind::MemberCall { instance, member, args, .. } => {
                let inst = self.expr(instance, indent);
                let name = self.member_name(member);
                let a = self.exprs(args, indent);
                format!("{inst}.{name}({})", a.join(", "))
            }
            ExprKind::Op { op, args } => {
                let a = self.exprs(args, indent);
                match op {
                    Op::Add => format!("({} + {})", a[0], a[1]),
                    Op::Sub => format!("({} - {})", a[0], a[1]),
                    Op::Mul => format!("({} * {})", a[0], a[1]),
                    Op::Div => format!("({} / {})", a[0], a[1]),
                    Op::Rem => format!("({} % {})", a[0], a[1]),
                    Op::And => format!("({} && {})", a[0], a[1]),
                    Op::Or => format!("({} || {})", a[0], a[1]),
                    Op::Not => format!("!({})", a[0]),
                    Op::Neg => format!("(-{})", a[0]),
                    Op::Lt => format!("({} < {})", a[0], a[1]),
                    Op::Gt => format!("({} > {})", a[0], a[1]),
                    Op::LtEq => format!("({} <= {})", a[0], a[1]),
                    Op::GtEq => format!("({} >= {})", a[0], a[1]),
                    Op::Eq => format!("({} == {})", a[0], a[1]),
                    Op::NotEq => format!("({} != {})", a[0], a[1]),
                }
            }
            ExprKind::Construct { fields } => {
                let ty = self.construct_ty(&e.ty);
                let fs: Vec<String> = fields
                    .iter()
                    .map(|(n, v)| {
                        let code = self.expr(v, indent);
                        let code = box_into_slot(code, &v.ty);
                        if salvo_syntax::is_reserved_name(n) { code } else { format!("{} = {code}", kt_ident(n)) }
                    })
                    .collect();
                format!("{ty}({})", fs.join(", "))
            }
            ExprKind::MakeUnion { arm, value, .. } => {
                let v = self.expr(value, indent);
                let v = box_into_slot(v, &value.ty);
                match self.union_arm(&e.ty, *arm) {
                    Some((ctor, _)) => format!("{ctor}({v})"),
                    None => v,
                }
            }
            ExprKind::Rewrap { from, value, arms, inner } => {
                let v = self.expr(value, indent);
                self.rewrap_inner(&v, from, &e.ty, Some(arms), Some(inner))
            }
            ExprKind::Spread { value } => {
                // [kt-variadic] Kotlin's spread of an array into a vararg.
                let v = self.expr(value, indent);
                format!("*({v})")
            }
            // [kt-option-box] `Some v` is `v`, unless the optional may hold a box.
            // [error-trace-store] [kt-trace-hidden-field] A rebuilt `Err` holds the trace of the `Result` it was cut from.
            // [error-trace-returned] [kt-trace-returned] A failing `Result` leaves with the element added.
            ExprKind::Returned { value, site } => {
                self.s.needs_throw.set(true);
                let built = self.expr(value, indent);
                let t = self.ty(&e.ty);
                format!("salvo.returnedAt<{t}>({built}, {})", Self::element_lit(site))
            }
            ExprKind::CarryTrace { value, source } => {
                let built = self.expr(value, indent);
                let trace = self.trace_of(source, indent);
                let t = self.ty(&e.ty);
                format!("salvo.carriedTrace<{t}>({built}, {trace})")
            }
            ExprKind::Present { value } if boxes(&e.ty) => {
                let v = self.expr(value, indent);
                let t = self.ty(&e.ty);
                if t.ends_with("Any?") { format!("salvo.some({v})") } else { format!("(salvo.some({v}) as {t})") }
            }
            ExprKind::Present { value } => self.expr(value, indent),
            ExprKind::Widen { value } => {
                // [kt-op-promote] the explicit conversion.
                let v = self.expr(value, indent);
                match e.ty.strip_quals() {
                    Ty::Named { name, .. } if name == "Long" => format!("({v}).toLong()"),
                    Ty::Named { name, .. } if name == "Double" => format!("({v}).toDouble()"),
                    Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => v,
                    _ => v,
                }
            }
            ExprKind::BorrowAs { value, arms } => {
                let v = self.expr(value, indent);
                self.borrow_as(&v, &value.ty, arms, &e.ty)
            }
            // [var-drop-assign] [kt-mut-str] A plain value into `Mut` storage:
            // the builder or mutable list is built from it (a copy, which no
            // one can observe: the variable reads without `Mut` until a `Mut`
            // value is stored into it again).
            // [union-arm-reading] One arm held as its union: read out of its arm's class, and
            // built as the arm's value.
            ExprKind::UnwrapArm { value, arm, .. } => {
                let v = self.expr(value, indent);
                let cls = self.arm_star(&value.ty, *arm);
                let t = self.ty(&e.ty);
                let payload = self.arm_value(&value.ty, *arm);
                format!("(({v} as {cls}){payload} as {t})")
            }
            ExprKind::WrapArm { value, arm, .. } => {
                let v = self.expr(value, indent);
                // [kt-union-class] A payload of another class than the arm holds (a declared
                // union's value into an arm over the written union) is converted first.
                let v = match e.ty.strip_quals().value_arms().get(*arm).map(|a| ir_arm_payload(a)) {
                    Some(payload) if self.sealed(&e.ty).is_some() => self.bridge(&v, &value.ty, &payload),
                    _ => v,
                };
                let v = box_into_slot(v, &value.ty);
                match self.union_arm(&e.ty, *arm) {
                    Some((ctor, _)) => format!("{ctor}({v})"),
                    // [backend-never-wrong] A union whose arm cannot be built is refused,
                    // never handed the bare payload; a type of one arm at run time is its payload.
                    None if self.sealed(&e.ty).is_some() || self.free(&e.ty).is_some() || e.ty.strip_quals().value_arms().len() >= 2 => {
                        self.error(messages::kt_ir_unsupported_node(&"a wrap into an arm this union cannot build"));
                        v
                    }
                    None => v,
                }
            }
            ExprKind::IntoMut { value } => {
                let v = self.expr(value, indent);
                match e.ty.strip_quals() {
                    Ty::Named { name, .. } if name == "Str" => format!("StringBuilder({v})"),
                    Ty::Named { name, .. } if name == "List" => format!("({v}).toMutableList()"),
                    Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => v,
                    _ => v,
                }
            }
            // [proj-type] An object reference is the projection already; a
            // named mixed value lent to a slot of its projection arm is the
            // value its arm holds, whichever arm.
            ExprKind::Held { value, .. } => {
                let v = self.expr(value, indent);
                let from = salvo_core::types::spread_union_quals(&value.ty);
                let to = salvo_core::types::spread_union_quals(&e.ty);
                if from.value_arms().len() >= 2 && !from.has_none_arm() && to.value_arms().len() == 1 && !to.has_none_arm() {
                    // [kt-free-union] A boxed member is no value of another arm's type.
                    if self.free(&value.ty).is_some_and(|f| f.arms.iter().any(|a| a.boxed.is_some())) {
                        self.error(messages::kt_ir_unsupported_node(&"a free union with a one-arm member lent as one arm"));
                        return v;
                    }
                    let at = self.ty(&e.ty);
                    let u = self.union_star(&value.ty);
                    let sfx = self.arm_value(&value.ty, 0);
                    format!("((({v}) as {u}){sfx} as {at})")
                } else {
                    v
                }
            }
            ExprKind::DropMut { value } => {
                let v = self.expr(value, indent);
                match value.ty.strip_quals().union_form() {
                    UnionForm::One(Ty::Named { name, .. }) => match crate::intrinsics::drop_mut_suffix(name) {
                        Some(suffix) => format!("{v}{suffix}"),
                        None => v,
                    },
                    // [proj-opt-slot] An optional drops `Mut` on its present arm.
                    UnionForm::Arms(arms) if arms.len() == 2 && arms.iter().any(|a| a.is_none_ty()) => {
                        let arm = arms.iter().find(|a| !a.is_none_ty()).map(|a| a.strip_quals());
                        match arm {
                            Some(Ty::Named { name, .. }) => match crate::intrinsics::drop_mut_suffix(name) {
                                Some(suffix) => format!("({v})?{suffix}"),
                                None => v,
                            },
                            _ => v,
                        }
                    }
                    UnionForm::One(Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. }) => v,
                    _ => v,
                }
            }
            ExprKind::Tuple(es) => {
                let a = self.exprs(es, indent);
                match a.len() {
                    // [effect-var] The empty pack, `eff[]`.
                    0 => "Unit".to_string(),
                    2 => format!("kotlin.Pair({}, {})", a[0], a[1]),
                    3 => format!("kotlin.Triple({}, {}, {})", a[0], a[1], a[2]),
                    n => {
                        self.s.tuple_sizes.insert(n);
                        format!("salvo.Tuple{n}({})", a.join(", "))
                    }
                }
            }
            ExprKind::List(es) => {
                let a = self.exprs(es, indent);
                let elem = match e.ty.strip_quals() {
                    Ty::Named { args, .. } if !args.is_empty() => self.ty(&args[0]),
                    Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => "Any".to_string(),
                    _ => "Any".to_string(),
                };
                let mutable = e.ty.quals().iter().any(|q| q.name == "Mut");
                let f = if mutable { "mutableListOf" } else { "listOf" };
                format!("{f}<{elem}>({})", a.join(", "))
            }
            ExprKind::Array(es) => {
                let elem_ty = match e.ty.strip_quals() {
                    Ty::Array(el) => (**el).clone(),
                    Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => Ty::Unknown,
                    _ => Ty::Unknown,
                };
                let elem = if elem_ty.is_unknown() { "Any".to_string() } else { self.ty(&elem_ty) };
                // [kt-array] A spread's elements join the others in order.
                if es.iter().any(|x| matches!(x.kind, ExprKind::Spread { .. })) {
                    let mut parts = Vec::new();
                    for x in es {
                        match &x.kind {
                            ExprKind::Spread { value } => parts.push(format!("addAll({})", self.expr(value, indent))),
                            _ => parts.push(format!("add({})", self.expr(x, indent))),
                        }
                    }
                    return format!("mutableListOf<{elem}>().apply {{ {} }}", parts.join("; "));
                }
                let a = self.exprs(es, indent);
                format!("mutableListOf<{elem}>({})", a.join(", "))
            }
            ExprKind::Concat(parts) => {
                // [interp-to-str] a Kotlin string template: literal text as
                // is, every other part as `${…}`.
                let mut out = String::from("\"");
                for p in parts {
                    match &p.kind {
                        ExprKind::Str(text) => out.push_str(&escape_string(text)),
                        _ => {
                            // A scalar's `to_str` is the template's own
                            // conversion [interp-float]: the scalar alone.
                            let scalar = self.scalar_to_str_arg(p);
                            let code = match scalar {
                                Some(arg) => self.expr(arg, indent),
                                None => self.expr(p, indent),
                            };
                            out.push_str(&format!("${{{code}}}"));
                        }
                    }
                }
                out.push('"');
                out
            }
            ExprKind::Branch { arms, otherwise, .. } => {
                // [op-safe-nav] A `?.` whose links are all field reads renders as
                // a native Kotlin optional chain (`a?.b?.c`); anything else
                // (a call link) falls back to the generic branch, which is
                // correct if less idiomatic.
                if let Some(chain) = self.safe_nav_chain(e, indent) {
                    chain
                } else {
                    self.branch(e, arms, otherwise.as_ref(), indent)
                }
            }
            ExprKind::Switch { subject, arms, .. } => self.switch(e, subject, arms, indent),
            ExprKind::Test { id, subject, test } => {
                self.test_arms.insert((id.0, usize::MAX), test.clone());
                let s = self.expr(subject, indent);
                self.test_code(&s, &subject.ty, test)
            }
            ExprKind::Lambda { params, ret, body, .. } => {
                let ps = self.params(params);
                for p in params {
                    self.local_tys.insert(p.local.clone(), p.ty.clone());
                }
                // [call-type-args] A block lambda answers an unsettled type only as the argument of a
                // call whose variable no result observes (`run<T>(f: (n: Int) -> T) -> Str`), which the
                // checker leaves unsettled on purpose; anywhere else it is refused.
                let unsettled_ok = std::mem::take(&mut self.in_unsettled_call);
                let r = if ret.is_unknown() && unsettled_ok { ": Any".to_string() } else { self.ret_ty(ret) };
                let saved_unit = std::mem::replace(&mut self.ret_is_unit, ret.is_none_ty());
                let saved_ret = std::mem::replace(&mut self.ret_ty, Some(ret.clone()));
                // [kt-throw-return] A lambda answers its own `Try`: a throw in its body leaves it,
                // never the `try` it sits in.
                let lambda_throws = match self.lambda_slot.take() {
                    Some(slot) => salvo_core::fn_type_throws(&slot),
                    None => salvo_core::fn_type_throws(&e.ty),
                };
                let saved_throws = std::mem::replace(&mut self.throws, lambda_throws.clone());
                let saved_tries = std::mem::take(&mut self.tries);
                let saved = std::mem::take(&mut self.out);
                self.block_stmts(body, indent + 1);
                self.body_value(body, indent + 1);
                let b = std::mem::replace(&mut self.out, saved);
                self.ret_is_unit = saved_unit;
                self.ret_ty = saved_ret;
                self.throws = saved_throws;
                self.tries = saved_tries;
                self.in_unsettled_call = unsettled_ok;
                let r = match &lambda_throws {
                    Some(m) if ret.is_unknown() && unsettled_ok => format!(": {}<Any, {}>", self.try_class(), self.ty(m)),
                    Some(_) => self.ret_ty_throws(ret, &lambda_throws),
                    None => r,
                };
                let lambda = format!("fun({ps}){r} {{\n{b}{pad}}}");
                // [kt-option-box] A lambda answering a nested optional is spelled `-> Any?`; the
                // slot it fills is typed at a type variable (`(It) -> T?` at `T = Int?`, which
                // Kotlin spells `-> Int?`), so it is cast to that spelling: erased, the box passes.
                match option_payload(ret) {
                    Some(payload) if boxes(ret) && !var_payload(ret) => {
                        let pts: Vec<String> = params.iter().map(|p| self.ty(&p.ty)).collect();
                        let inner = self.ty(payload);
                        let slot = if inner.ends_with('?') { inner } else { format!("{inner}?") };
                        format!("salvo.boxAs<({}) -> {slot}>({lambda})", pts.join(", "))
                    }
                    _ => lambda,
                }
            }
            ExprKind::FnValue(r) => match r {
                FnRef::Decl(id) => {
                    let (params, ret) = match e.ty.strip_quals() {
                        Ty::Fn { params, ret, .. } => (params.clone(), (**ret).clone()),
                        Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => (Vec::new(), Ty::Unknown),
                        _ => (Vec::new(), Ty::Unknown),
                    };
                    let names: Vec<String> = (0..params.len()).map(|i| format!("__a{i}_")).collect();
                    // An intrinsic has no Kotlin fn: a lambda around its lowering.
                    let file_idx = self.s.decl_index.loc(*id).map(|l| l.file);
                    let decl = file_idx.and_then(|fi| self.s.program.modules[fi].items.get(self.s.decl_index.loc(*id).map_or(usize::MAX, |l| l.item)));
                    if let Some(salvo_syntax::ast::Item::Fn(f)) = decl {
                        if f.intrinsic {
                            let args: Vec<Expr> = names
                                .iter()
                                .zip(&params)
                                .map(|(n, t)| Expr { ty: t.clone(), span: e.span, kind: ExprKind::Read { place: Place { root: Local(n.clone()), steps: Vec::new() }, consume: false, moved: false } })
                                .collect();
                            let call = Expr { ty: ret, span: e.span, kind: ExprKind::Call { site: None, target: FnRef::Decl(id.clone()), type_args: Vec::new(), root_bindings: Vec::new(), args, moved: false } };
                            let body = self.expr(&call, indent);
                            return format!("{{ {} -> {body} }}", names.join(", "));
                        }
                    }
                    // [kt-fn-value-adapt] A fn whose parameter is a union
                    // taken where the slot hands one of its arms, or the
                    // same arms in another order (`show(j: Json)` filling a
                    // `(v: Num) -> Str`): a lambda wrapping each argument
                    // into the fn's own parameter type. A callable reference
                    // would not fit the slot's Kotlin type.
                    if let Some(adapted) = self.fn_value_adapter(id, &e.ty) {
                        return adapted;
                    }
                    // A callable reference cannot name a package, so a foreign
                    // fn is a lambda forwarding to it. `::name` is the
                    // package's fun even beside a local of that name, but
                    // inside a class it is the class's member of that name
                    // [kt-decl-call-qualified], so a handler body forwards
                    // too.
                    if *id.module() == self.module.path && self.current_impl.is_none() {
                        return format!("::{}", self.fn_ident(id));
                    }
                    let n = self.fn_name(id);
                    format!("{{ {} -> {n}({}) }}", names.join(", "), names.join(", "))
                }
                FnRef::Local(l) => kt_local(l),
            },
            ExprKind::Try { body, site } => self.try_expr(e, body, site, indent),
            // [kt-throw-return] [kt-trace] To the innermost `try`, or out of the fn, with a trace that
            // starts at the throw, continues the `Result` rethrown or chains its `cause`.
            ExprKind::Throw { message, origin, cause, site } => {
                let m = self.expr(message, indent);
                let el = site.as_ref().map(Self::element_lit);
                let trace = match (origin, cause, &el) {
                    (salvo_core::ir::ThrowOrigin::Continue(src), _, Some(el)) => format!("salvo.traceContinued({}, {el})", self.trace_of(src, indent)),
                    (salvo_core::ir::ThrowOrigin::Continue(src), _, None) => self.trace_of(src, indent),
                    (salvo_core::ir::ThrowOrigin::Fresh, Some(c), Some(el)) => format!("salvo.traceCause({el}, {})", self.trace_of(c, indent)),
                    (salvo_core::ir::ThrowOrigin::Fresh, _, Some(el)) => format!("salvo.traceStart({el})"),
                    (salvo_core::ir::ThrowOrigin::Fresh, _, None) => "null".to_string(),
                };
                self.propagate(&m, &message.ty, &trace, None)
            }
            ExprKind::Assert { cond, message, at } => {
                // [assert-trap] [kt-assert-trap] Salvo's failure, naming the
                // Salvo location; the message is composed only on failure.
                let c = self.expr(cond, indent);
                let m = match message {
                    Some(m) => {
                        let text = self.expr(m, indent);
                        format!("(\"salvo: \" + ({text}) + \" at {at}\")")
                    }
                    None => format!("\"salvo: assertion failed at {at}\""),
                };
                format!("(if (!({c})) throw AssertionError({m}) else Unit)")
            }
            ExprKind::Unreachable { message, at } => {
                let m = match message {
                    Some(m) => {
                        let text = self.expr(m, indent);
                        format!("(\"salvo: \" + ({text}) + \" at {at}\")")
                    }
                    None => format!("\"salvo: unreachable at {at}\""),
                };
                format!("throw AssertionError({m})")
            }
            ExprKind::Spawn { handler, pool, join, .. } => self.spawn(e, handler, pool.as_deref(), join.as_deref(), indent),
            ExprKind::Send { addr, member, args } => self.send(addr, member, args, indent),
            ExprKind::ReplyTo { target, captures, gated, pool } => self.replyto(target, captures, *gated, pool.as_deref(), indent),
            ExprKind::WaitFor { local, token_ty, body } => self.waitfor(local, token_ty, body, indent),
            ExprKind::SelfAddr => "__addr_!!".to_string(),
            ExprKind::Handle { instance } => {
                // [effect-handle] [kt-monitor] the effect's monitor over the
                // instance; handles of one instance in one fn share a lock
                // [effect-handler-multi].
                let inst = self.expr(instance, indent);
                let inst = self.as_face(inst, &instance.ty, &e.ty);
                let face = self.ty(&e.ty);
                let mon = self.monitor_for(&face);
                let root = match &instance.through_arm().kind {
                    ExprKind::Read { place, .. } if place.steps.is_empty() => Some(place.root.clone()),
                    _ => None,
                };
                match root.and_then(|r| self.handle_locks.get(&r).cloned()) {
                    Some(lock) => format!("{mon}({inst}, {lock})"),
                    None => format!("{mon}({inst})"),
                }
            }
            ExprKind::AddrInstance { addr } => {
                // [actor-use-addr] the send stub of the effect.
                let a = self.expr(addr, indent);
                // [effect-var] `use h` over an `eff[E]`: the pack is the instances.
                if matches!(e.ty.strip_quals(), Ty::Var(v) if self.effect_vars.contains(v)) {
                    return a;
                }
                let Ty::Named { name, .. } = e.ty.strip_quals() else {
                    self.error(messages::kt_actor_addr_non_effect_type());
                    return a;
                };
                let plain = salvo_core::typekey::plain(name).to_string();
                match self.interface_by_key(name) {
                    Some(iface) if iface.actor => format!("{}__Stub_{plain}_({a})", self.pkg_prefix(iface.id.module())),
                    // [actor-monitor-handler] a plain effect's addr is its handle already.
                    Some(_) => a,
                    None => {
                        self.error(messages::kt_actor_addr_not_an_effect(&plain));
                        a
                    }
                }
            }
            ExprKind::SelfSend { member, args } => self.self_send(member, args, indent),
            ExprKind::OwnCall { member, args, .. } => self.own_call(member, args, indent),
            ExprKind::Unsupported(what) => {
                self.error(messages::kt_ir_unsupported_node(&what));
                "kotlin.TODO()".to_string()
            }
            // [proj-query] `build_program` strips every probe: one here is a
            // builder bug, refused rather than emitted.
            ExprKind::ProjProbe(_) => {
                self.error(messages::kt_ir_unsupported_node(&"a `proj?`/`proj!` probe"));
                "kotlin.TODO()".to_string()
            }
        }
    }

    /// [kt-throw-return] [kt-trace] A thrown message `m` of type `mt` with the trace `trace` (a
    /// `salvo.Trace?` expression): to the innermost `try`, as its outcome's `Err` holding the
    /// trace with the `try`'s `caught` element, or out of the fn in a `salvo.Try`. `thrown` names
    /// the callee's `Thrown` marker when `m` is its message and `trace` its trace, with the
    /// element a call added: the marker is returned as it is where no conversion lands it.
    fn propagate(&mut self, m: &str, mt: &Ty, trace: &str, thrown: Option<(&str, Option<&str>)>) -> String {
        self.s.needs_throw.set(true);
        if let Some((label, outcome, site)) = self.tries.last().cloned() {
            let arms: Vec<Ty> = outcome.strip_quals().value_arms().into_iter().cloned().collect();
            let msg = arms.get(1).cloned().unwrap_or(Ty::Unknown);
            let conv = self.into_row(m, mt, &msg);
            let trace = match &site {
                Some(el) => format!("salvo.tracePush({trace}, {el})"),
                None => trace.to_string(),
            };
            let err = match self.union_arm(&outcome, 1) {
                Some((ctor, _)) if self.traced_arm(&outcome, 1) => format!("salvo.withTrace({ctor}({conv}), {trace})"),
                Some((ctor, _)) => format!("{ctor}({conv})"),
                None => conv,
            };
            return format!("return@{label} {err}");
        }
        let class = self.try_class();
        match self.throws.clone() {
            Some(t) => {
                let conv = self.into_row(m, mt, &t);
                match thrown {
                    Some((var, None)) if conv == m => format!("return {class}({var})"),
                    Some((var, Some(el))) if conv == m => format!("return {class}(salvo.thrownPassed({var}, {el}))"),
                    _ => format!("return {class}(salvo.Thrown({conv}, {trace}))"),
                }
            }
            None => {
                self.error(messages::kt_ir_unsupported_node(&"a throw outside a `try` and a fn that throws"));
                "kotlin.TODO()".to_string()
            }
        }
    }

    /// [kt-trace] An element's constant text, as a Kotlin string literal.
    pub(crate) fn element_lit(site: &salvo_core::ir::Hop) -> String {
        format!("\"{}\"", crate::emit::escape_string(&site.text()).replace('\u{1f}', "\\u001F"))
    }

    /// [kt-trace] The site of a call that may throw, as an element literal.
    fn call_element(e: &Expr) -> Option<String> {
        match &e.kind {
            ExprKind::Call { site, .. } | ExprKind::MemberCall { site, .. } | ExprKind::HandlerCall { site, .. } | ExprKind::OwnCall { site, .. } => site.as_ref().map(Self::element_lit),
            _ => None,
        }
    }

    /// [kt-trace-hidden-field] Whether arm `arm` of `u` is the `Err` of std's `Result`, which holds
    /// the trace of a caught failure.
    pub(super) fn traced_arm(&mut self, u: &Ty, arm: usize) -> bool {
        let is_result = u.strip_quals().instance().is_some_and(|(key, _)| key == salvo_syntax::known::RESULT_TYPE);
        is_result && self.sealed(u).is_some_and(|n| n.tags.get(arm).is_some_and(|t| t == "Err"))
    }

    /// [error-trace-store] [kt-trace-hidden-field] The trace a `TraceSource` reads, as a
    /// `salvo.Trace?`: a narrowing's trace local, or the trace of the `Result` a compiler `Let` or a
    /// place holds (read, never moved).
    fn trace_of(&mut self, src: &salvo_core::ir::TraceSource, indent: usize) -> String {
        let place = src.place();
        let is_trace = place.steps.is_empty() && matches!(self.local_tys.get(&place.root), Some(Ty::Trace));
        let text = self.place(&place, indent);
        if is_trace { text } else { format!("salvo.traceOf({text})") }
    }

    /// [kt-throw-return] [throw-row] A message `code` of type `from` placed into the row `to`:
    /// an arm of a union, or itself.
    fn into_row(&mut self, code: &str, from: &Ty, to: &Ty) -> String {
        let ta: Vec<Ty> = to.strip_quals().value_arms().into_iter().cloned().collect();
        let alike = |a: &Ty, b: &Ty| erase_eq(a, b) || salvo_core::types::same_repr(a, b);
        if ta.len() < 2 || alike(from, to) {
            return code.to_string();
        }
        if from.strip_quals().value_arms().len() >= 2 {
            return self.rewrap(code, from, to);
        }
        // [throw-row] A member marked with its declaration takes its own arm before an alike one.
        let tables = &self.s.ir.unions;
        let by_member = salvo_core::ir::unions::member_decl(from, tables).and_then(|m| ta.iter().position(|a| salvo_core::ir::unions::member_decl(a, tables) == Some(m)));
        match by_member.or_else(|| ta.iter().position(|a| alike(a, from))).and_then(|i| self.union_arm(to, i)) {
            Some((ctor, _)) => format!("{ctor}({code})"),
            None => {
                // [backend-never-wrong] A `salvo.Try` erases its message type: a message that is no
                // member of the row would travel on and be told apart wrongly at the `try`.
                self.error(messages::kt_ir_unsupported_node(&"a thrown message that is no member of the row it lands in"));
                code.to_string()
            }
        }
    }

    /// [throw-try] [kt-throw-return] `try { … }`: a `run` labelled for the throws that leave it,
    /// whose value is the body's, in the `Ok` arm of the outcome, or a thrown message in the
    /// `Err` arm. `break`, `continue` and `return` in the body leave the enclosing loop or fn.
    fn try_expr(&mut self, e: &Expr, body: &Block, site: &Option<salvo_core::ir::Hop>, indent: usize) -> String {
        self.s.needs_throw.set(true);
        let pad = "    ".repeat(indent);
        let inner = "    ".repeat(indent + 1);
        let outcome = &e.ty;
        self.try_seq += 1;
        let label = format!("__try{}_", self.try_seq);
        self.tries.push((label.clone(), outcome.clone(), site.as_ref().map(Self::element_lit)));
        let saved = std::mem::take(&mut self.out);
        self.block_stmts(body, indent + 1);
        let value = match &body.value {
            Some(v) => {
                let code = self.expr(v, indent + 1);
                match self.union_arm(outcome, 0) {
                    Some((ctor, _)) => format!("{ctor}({code})"),
                    None => code,
                }
            }
            None => match self.union_arm(outcome, 0) {
                Some((ctor, _)) => format!("{ctor}(Unit)"),
                None => "Unit".to_string(),
            },
        };
        self.out.push_str(&format!("{inner}{value}\n"));
        let body_code = std::mem::replace(&mut self.out, saved);
        self.tries.pop();
        let ty = self.ty(outcome);
        format!("kotlin.run<{ty}> {label}@{{\n{body_code}{pad}}}")
    }

    fn construct_ty(&mut self, ty: &Ty) -> String {
        // The slot may be optional; the construction is of the value type.
        match ty.strip_quals().without_none().strip_quals() {
            Ty::Named { name, args, .. } => {
                // A platform handler constructs its adapter class.
                let is_platform_handler = self.s.symbols.handlers.get(name.as_str()).is_some_and(|h| h.platform);
                let base = if is_platform_handler {
                    let plain = salvo_core::typekey::plain(name);
                    match self.s.symbols.key_modules.get(name.as_str()) {
                        Some(m) if **m != self.module.path => format!("{}.__Platform_{plain}_", kotlin_package(m)),
                        _ => format!("__Platform_{plain}_"),
                    }
                } else {
                    self.type_path(name)
                };
                // [effect-generic-decl] an erased declaration takes no arguments.
                let a: Vec<String> = if self.s.erased.is_erased(salvo_core::typekey::plain(name)) { Vec::new() } else { args.iter().filter(|a| !matches!(a, Ty::FnName(_))).map(|x| self.ty(x)).collect() };
                if a.is_empty() { base } else { format!("{base}<{}>", a.join(", ")) }
            }
            other @ (Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. }) => self.ty(other),
            other => self.ty(other),
        }
    }

    /// The Kotlin name of an impl's member: the face member's emitted name
    /// when a face declares it [effect-member-overload], its own otherwise.
    pub(crate) fn impl_member_name(&self, h: &ImplDecl, member: &str) -> String {
        let decl = h.members.iter().find(|m| m.name == member);
        self.impl_member_name_of(h, member, decl)
    }

    /// The same for a known member declaration, which tells overloads apart.
    pub(crate) fn impl_member_name_of(&self, h: &ImplDecl, member: &str, decl: Option<&FnDecl>) -> String {
        let declared: Option<Vec<&Ty>> = decl.map(|m| m.params.iter().skip(m.effect_params).take(m.params.len() - m.effect_params - m.implicit_params).map(|p| &p.ty).collect());
        for f in &h.faces {
            if let Ty::Named { name, .. } = f.strip_quals() {
                if let Some(i) = self.interface_by_key(name) {
                    let same: Vec<&salvo_core::ir::Member> = i.members.iter().filter(|m| salvo_core::handler_method_serves(member, &i.name, &m.name)).collect();
                    // [effect-member-overload] several members of the name:
                    // the one whose parameters match.
                    let pick = match (same.as_slice(), &declared) {
                        ([one], _) => Some(*one),
                        // An exact-length match first: `put(a: Int)` is a
                        // prefix of `put(a: Int, b: Int)`, and the shorter
                        // must not take the longer's name.
                        (many, Some(d)) => many
                            .iter()
                            .copied()
                            .find(|m| m.params.len() == d.len() && d.iter().zip(&m.params).all(|(a, b)| erase_eq(a, &b.ty)))
                            .or_else(|| {
                                many.iter().copied().find(|m| {
                                    let ps: Vec<&Ty> = m.params.iter().map(|p| &p.ty).collect();
                                    ps.len() >= d.len() && d.iter().zip(&ps).all(|(a, b)| erase_eq(a, b))
                                })
                            }),
                        _ => None,
                    };
                    if let Some(m) = pick {
                        return kt_ident(&m.emitted_name);
                    }
                }
            }
        }
        kt_ident(member)
    }

    fn member_name(&self, m: &salvo_core::ir::MemberRef) -> String {
        let name = self
            .s
            .ir
            .modules
            .iter()
            .flat_map(|md| &md.decls)
            .find_map(|d| match d {
                Decl::Interface(i) if &i.id == &m.interface => i.members.get(m.index).map(|x| x.emitted_name.clone()),
                _ => None,
            })
            .unwrap_or_else(|| format!("member{}", m.index));
        kt_ident(&name)
    }

    fn call(&mut self, e: &Expr, target: &FnRef, type_args: &[Ty], args: &[Expr], indent: usize) -> String {
        let forward = std::mem::take(&mut self.forward_call);
        // [kt-host-abi] [kt-option-box] A program's generic host fn answers its `T?` raw, which is
        // right at every `T` but one that may itself be `None`: such a call is refused.
        if let FnRef::Decl(id) = target {
            if let Some(f) = self.ir_fn(id).filter(|f| f.kind == FnKind::Platform && !id.module().is_std_rooted()) {
                let holds = f.params.iter().map(|p| &p.ty).chain(std::iter::once(&f.ret)).any(mentions_any_box);
                // A type variable of the caller's may be bound to such a type in turn.
                let may_be_none = |t: &Ty| t.is_none_ty() || t.strip_quals().has_none_arm() || matches!(t.strip_quals(), Ty::Var(_) | Ty::RootedVar { .. });
                if holds && type_args.iter().any(may_be_none) {
                    let name = f.name.clone();
                    self.error(messages::kt_option_box_unsupported(&format!("a call of the platform fn `{name}` at a type that may be `None`, whose host answers a raw optional,")));
                }
            }
        }
        // [throw-row] A type argument the callee throws is marked with its member's declaration (a
        // whole union of one arm), which lands the message in the row; the call itself is
        // written without the mark.
        let plain: Vec<Ty> = type_args
            .iter()
            .map(|t| match (salvo_core::ir::unions::member_decl(t, &self.s.ir.unions), t) {
                (Some((key, _)), Ty::Qualified { quals, base }) => (**base).clone().qualify(quals.iter().filter(|q| q.name != key).cloned().collect()),
                _ => t.clone(),
            })
            .collect();
        let code = self.call_inner(e, target, &plain, args, indent);
        // [kt-throw-return] A callee that throws answers a `salvo.Try`: its value, or the
        // propagation of its message to the innermost `try` or out of the fn.
        let (thrown, callee_ret) = match target {
            FnRef::Decl(id) => match self.ir_fn(id) {
                Some(f) => (f.throws.clone().map(|mt| (mt, f.type_params.iter().map(|t| t.name.clone()).collect::<Vec<_>>())), Some(f.ret.clone())),
                None => (None, None),
            },
            FnRef::Local(l) => {
                let Some(ty) = self.local_tys.get(l).cloned() else {
                    // [backend-never-wrong] Whether the call throws is the local's type's to say.
                    self.error(messages::kt_ir_unsupported_node(&format!("a call of the fn-typed local `{}` whose type this emitter has not recorded", l.0)));
                    return code;
                };
                let ret = match ty.strip_quals() {
                    Ty::Fn { ret, .. } => Some((**ret).clone()),
                    _ => None,
                };
                (salvo_core::fn_type_throws(&ty).map(|mt| (mt, Vec::new())), ret)
            }
        };
        let Some((mt, tparams)) = thrown else { return code };
        // [throw-row] The message this call throws, the callee's row at this call's type arguments.
        let mt = if tparams.len() == type_args.len() {
            let subst: std::collections::HashMap<String, Ty> = tparams.iter().cloned().zip(type_args.iter().cloned()).collect();
            subst_ty_raw(&mt, &subst)
        } else {
            if salvo_core::types::mentions_var(&mt) {
                self.error(messages::kt_ir_unsupported_node(&"a call to a generic function that throws, whose type arguments are not known"));
            }
            mt
        };
        // [kt-throw-return] A call that is the whole of a `return`, whose callee answers what the
        // caller does, hands the callee's `Try` on as it is.
        if forward {
            if let (Some(caller_m), Some(caller_ret), Some(callee_ret)) = (self.throws.clone(), self.ret_ty.clone(), callee_ret) {
                if self.ty(&mt) == self.ty(&caller_m) && self.ty(&callee_ret) == self.ty(&caller_ret) && self.ty(&e.ty) == self.ty(&caller_ret) {
                    self.forwarded = true;
                    return match Self::call_element(e) {
                        Some(el) => format!("salvo.passTry({code}, {el})"),
                        None => code,
                    };
                }
            }
        }
        let prop = match Self::call_element(e) {
            Some(el) => self.propagate("__m_.message", &mt, &format!("salvo.tracePush(__m_.trace, {el})"), Some(("__m_", Some(&el)))),
            None => self.propagate("__m_.message", &mt, "__m_.trace", Some(("__m_", None))),
        };
        format!("salvo.orReturn({code}) {{ __m_ -> {prop} }}")
    }

    fn call_inner(&mut self, e: &Expr, target: &FnRef, type_args: &[Ty], args: &[Expr], indent: usize) -> String {
        let unsettled = matches!(target, FnRef::Decl(_)) && type_args.iter().any(Ty::is_unknown);
        let saved = std::mem::replace(&mut self.in_unsettled_call, unsettled);
        let code = self.call_inner_at(e, target, type_args, args, indent);
        self.in_unsettled_call = saved;
        code
    }

    fn call_inner_at(&mut self, e: &Expr, target: &FnRef, type_args: &[Ty], args: &[Expr], indent: usize) -> String {
        match target {
            FnRef::Local(l) => {
                let slots: Vec<Option<Ty>> = match self.local_tys.get(l).map(|t| t.strip_quals().clone()) {
                    Some(Ty::Fn { params, effects, .. }) => salvo_core::threaded_effects(&effects).into_iter().chain(params).map(Some).collect(),
                    _ => Vec::new(),
                };
                let a: Vec<String> = args.iter().enumerate().map(|(i, x)| self.slot_expr(x, slots.get(i).and_then(|s| s.as_ref()), indent)).collect();
                format!("{}({})", kt_local(l), a.join(", "))
            }
            FnRef::Decl(id) => {
                let file_idx = self.s.decl_index.loc(*id).map(|l| l.file);
                let decl = file_idx.and_then(|fi| self.s.program.modules[fi].items.get(self.s.decl_index.loc(*id).map_or(usize::MAX, |l| l.item)));
                if let Some(salvo_syntax::ast::Item::Fn(f)) = decl {
                    if f.intrinsic {
                        return self.intrinsic_call(e, f, type_args, args, indent);
                    }
                }
                let name = self.fn_name(id);
                // [call-type-args] An unsettled type argument is one no result observes (the checker
                // refuses the others): it is not written, and Kotlin infers it.
                let tas: Vec<String> = type_args.iter().map(|t| if t.is_unknown() { "Any".to_string() } else { self.ty(t) }).collect();
                let ta = if tas.is_empty() || tas.iter().any(|t| t == "Any") { String::new() } else { format!("<{}>", tas.join(", ")) };
                // [throw] Kotlin infers a call's type arguments from its
                // arguments, which cannot name one only a `Throw<X>` mentions
                // (a fn type renders no throw): those calls write them.
                let invisible = self.ir_fn(id).is_some_and(|f| {
                    f.type_params.iter().any(|t| !t.effect && !f.params.iter().any(|p| kt_mentions_var(&p.ty, &t.name)) && !kt_mentions_var(&f.ret, &t.name))
                });
                let name = if invisible && !ta.is_empty() { format!("{name}{ta}") } else { name };
                let mixed = self.mixed_elem_args(id, type_args, args);
                // [generic-union-span] A type parameter bound to a span of
                // ≥2 union arms makes the callee's slots nested where the
                // argument/result is flat: rewrap each argument flat→nested,
                // and the whole call nested→flat.
                if let Some(ir_fn) = self.ir_fn(id) {
                    if type_args.len() == ir_fn.type_params.len() && !type_args.is_empty() {
                        let subst: std::collections::HashMap<String, Ty> =
                            ir_fn.type_params.iter().map(|t| t.name.clone()).zip(type_args.iter().cloned()).collect();
                        let ptys: Vec<Ty> = ir_fn.params.iter().map(|p| p.ty.clone()).collect();
                        let ret = ir_fn.ret.clone();
                        let a: Vec<String> = args
                            .iter()
                            .enumerate()
                            .map(|(i, x)| {
                                let slot = ptys.get(i).map(|pt| subst_ty_raw(pt, &subst));
                                let code = self.slot_expr(x, slot.as_ref(), indent);
                                if let Some(el) = &mixed[i] {
                                    return self.mixed_value(&code, &x.ty, el);
                                }
                                match ptys.get(i).and_then(|pt| self.span_nested_slot(pt, &subst)) {
                                    Some(nested) => {
                                        let from = self.src_ty(x);
                                        self.rewrap(&code, &from.strip_quals().clone(), &nested)
                                    }
                                    None => match ptys.get(i) {
                                        Some(pt) => {
                                            // A type argument may name a sealed union's arms positionally
                                            // (inferred from a narrowing): only a sealed slot is bridged into.
                                            let pt = subst_ty_raw(pt, &subst);
                                            let from = self.src_ty(x);
                                            if self.sealed(&pt).is_some() { self.bridge(&code, &from, &pt) } else { code }
                                        }
                                        None => code,
                                    },
                                }
                            })
                            .collect();
                        let call = self.apart_call(e, id, args, &name, a);
                        return match self.span_nested_slot(&ret, &subst) {
                            Some(nested) => self.rewrap(&call, &nested, &e.ty),
                            None => call,
                        };
                    }
                }
                let slots: Vec<Ty> = self.ir_fn(id).map(|f| f.params.iter().map(|p| p.ty.clone()).collect()).unwrap_or_default();
                let mut a: Vec<String> = args.iter().enumerate().map(|(i, x)| self.slot_expr(x, slots.get(i), indent)).collect();
                for (i, el) in mixed.iter().enumerate() {
                    if let Some(el) = el {
                        a[i] = self.mixed_value(&a[i], &args[i].ty, el);
                    }
                }
                if let Some(ir_fn) = self.ir_fn(id) {
                    if ir_fn.type_params.is_empty() {
                        let ptys: Vec<Ty> = ir_fn.params.iter().map(|p| p.ty.clone()).collect();
                        for (i, pt) in ptys.iter().enumerate() {
                            if let (Some(x), Some(code)) = (args.get(i), a.get(i).cloned()) {
                                let from = self.src_ty(x);
                                a[i] = self.bridge(&code, &from, pt);
                            }
                        }
                    }
                }
                self.apart_call(e, id, args, &name, a)
            }
        }
    }

    /// [kt-mixed-arg] [proj-mixed-eq] For each argument of the call of `id`, the Kotlin
    /// type of its arms' value where the argument is a mixed union
    /// (`Str in xs | Str`: two or more arms Kotlin renders alike) given
    /// at a top-level occurrence of a type variable (`(T in ?r)?`, `T`)
    /// the call binds to the element (`eq<Str>(u, w)`), so it is passed as
    /// that value: Salvo compares and hands on a mixed value as the value
    /// its arm holds, where the wrappers would tell a view from an owned
    /// value. A variable bound to the union (`contains<Str | Str>`, `twin`
    /// over a lambda typed over the union) keeps the wrapper. An implicit's
    /// fill carries no type arguments: there the variable is the element
    /// unless the result or a fn value over it is over the union.
    fn mixed_elem_args(&mut self, id: &DeclId, type_args: &[Ty], args: &[Expr]) -> Vec<Option<String>> {
        let mut out: Vec<Option<String>> = vec![None; args.len()];
        let Some(f) = self.ir_fn(id) else { return out };
        if f.type_params.is_empty() {
            return out;
        }
        for (i, (p, a)) in f.params.iter().zip(args).enumerate() {
            let Some(v) = top_var(&p.ty) else { continue };
            let Some(el) = self.mixed_elem(&a.ty) else { continue };
            let element = match f.type_params.iter().position(|t| t.name == v) {
                Some(ti) if type_args.len() == f.type_params.len() => {
                    let ta = salvo_core::types::spread_union_quals(&type_args[ti]);
                    ta.value_arms().len() == 1 && !matches!(ta.value_arms()[0].strip_quals(), Ty::Unknown | Ty::Var(_) | Ty::RootedVar { .. })
                }
                Some(_) if type_args.is_empty() => !kt_mentions_var(&f.ret, &v),
                _ => false,
            };
            let over_union = f.params.iter().zip(args).any(|(q, b)| {
                matches!(q.ty.strip_quals(), Ty::Fn { .. })
                    && kt_mentions_var(&q.ty, &v)
                    && match b.ty.strip_quals() {
                        Ty::Fn { params, ret, .. } => params.iter().chain(std::iter::once(ret.as_ref())).any(|t| self.mixed_elem(t).is_some()),
                        _ => true,
                    }
            });
            if element && !over_union {
                out[i] = Some(el);
            }
        }
        out
    }

    /// [kt-mixed-arg] The Kotlin type of a mixed union's arms' value: `t`
    /// has two or more value arms alike but for a projection, which Kotlin
    /// renders alike (`Ok Str | Err Str` is not one).
    fn mixed_elem(&mut self, t: &Ty) -> Option<String> {
        let st = salvo_core::types::spread_union_quals(t);
        let vs = st.value_arms();
        if vs.len() < 2 || vs.iter().any(|a| a.strip_top_proj() != vs[0].strip_top_proj()) {
            return None;
        }
        let first = self.ty(vs[0]);
        for a in &vs[1..] {
            if self.ty(a) != first {
                return None;
            }
        }
        Some(first)
    }

    /// [kt-mixed-arg] `code`, a mixed union of type `t`, as its arm's
    /// value of Kotlin type `el` (`null` for a `None` arm).
    fn mixed_value(&mut self, code: &str, t: &Ty, el: &str) -> String {
        let st = salvo_core::types::spread_union_quals(t);
        let u = self.union_star(t);
        if st.has_none_arm() {
            format!("((({code}) as {u}?)?.value as {el}?)")
        } else {
            format!("((({code}) as {u}).value as {el})")
        }
    }

    /// [proj-disjoint] A call writing through two projections at once: the
    /// two must be different places, checked where the call is made, as
    /// Rust's split of them checks the two positions (the claim that let
    /// the checker accept the call is a test the program supplies, and a
    /// wrong one must stop here on both backends, not write one object
    /// twice). The arguments are evaluated in order first.
    fn apart_call(&mut self, e: &Expr, id: &DeclId, args: &[Expr], name: &str, a: Vec<String>) -> String {
        let projected = |x: &Expr| -> bool {
            let mut x = x;
            while let ExprKind::DropMut { value } | ExprKind::BorrowAs { value, .. } | ExprKind::UnwrapArm { value, .. } | ExprKind::WrapArm { value, .. } = &x.kind {
                x = value;
            }
            !salvo_core::types::is_copy_scalar(&x.ty) && (x.ty.is_proj() || salvo_core::ir::build::refs::has_ref(&x.ty))
        };
        let lent: Vec<usize> = match self.ir_fn(id) {
            Some(f) => args
                .iter()
                .enumerate()
                // [proj-anchor] Handles anchored at one container may be one
                // element: the container is passed once, nothing is split.
                .filter(|(i, x)| f.params.get(*i).is_some_and(|p| p.mode == salvo_core::ir::PassMode::LentMut && !matches!(p.ty.strip_quals(), Ty::Fn { .. })) && !salvo_core::ir::sig::ref_anchors(salvo_core::ir::sig::Sig::of(f)).iter().any(|(a, _)| a == i) && projected(x))
                .map(|(i, _)| i)
                .collect(),
            None => Vec::new(),
        };
        if lent.len() != 2 {
            return format!("{name}({})", a.join(", "));
        }
        let at = self.module_file().map(|f| salvo_core::ir::trap_location(self.s.program, f, e.span)).unwrap_or_else(|| self.module.path.to_string());
        self.s.needs_index = true;
        let vals: Vec<String> = (0..a.len()).map(|i| format!("__ap{i}_")).collect();
        let binds: Vec<String> = a.iter().zip(&vals).map(|(c, v)| format!("val {v} = {c}")).collect();
        format!(
            "run {{ {}; salvo.salvoApart({}, {}, {at:?}); {name}({}) }}",
            binds.join("; "),
            vals[lent[0]],
            vals[lent[1]],
            vals.join(", ")
        )
    }

    fn intrinsic_call(&mut self, e: &Expr, f: &salvo_syntax::ast::FnDecl, type_args: &[Ty], args: &[Expr], indent: usize) -> String {
        let name = f.name.name.as_str();
        let recv = f.params.first().and_then(|p| salvo_backend::emit_util::type_base_name(&p.ty));
        if name == "copy" {
            let v = self.expr(&args[0], indent);
            // [proj-opt-slot] A union copies arm by arm.
            if let UnionForm::Arms(arms) = args[0].ty.union_form() {
                let values: Vec<Ty> = arms.iter().filter(|a| !a.is_none_ty()).cloned().collect();
                if values.len() >= 2 {
                    let mut out = Vec::new();
                    let mut identity = true;
                    // [proj-mixed] Arms alike but for a borrow are one arm of
                    // the copy (`copy(Str in xs | Str)` is a `Str`): each
                    // lands in the result's arm it is alike to.
                    let res: Vec<Ty> = e.ty.strip_quals().value_arms().into_iter().cloned().collect();
                    let collapsed = res.len() < values.len();
                    for (i, a) in values.iter().enumerate() {
                        let Some(plan) = salvo_core::copyplan::copy_plan(&self.s.env(), a) else {
                            self.error(messages::kt_copy_no_plan(&args[0].ty));
                            return v;
                        };
                        if !matches!(plan, salvo_core::copyplan::CopyPlan::Identity) {
                            identity = false;
                        }
                        let at = self.ty(a);
                        let read = format!("it{}", self.arm_value(&args[0].ty, i));
                        let inner = self.render_copy(&plan, &format!("({read} as {at})"));
                        if collapsed {
                            identity = false;
                            let to = if res.len() < 2 {
                                Some(inner)
                            } else {
                                let stripped = a.strip_top_proj();
                                res.iter().position(|r| salvo_core::types::same_repr(&r.strip_top_proj(), &stripped)).and_then(|j| self.union_arm(&e.ty, j)).map(|(ctor, _)| format!("{ctor}({inner})"))
                            };
                            match to {
                                Some(v) => {
                                    let cls = self.arm_star(&args[0].ty, i);
                                    out.push(format!("is {cls} -> {v}"))
                                }
                                None => {
                                    self.error(messages::kt_copy_no_plan(&args[0].ty));
                                    return v;
                                }
                            }
                            continue;
                        }
                        match self.union_arm(&e.ty, i) {
                            Some((ctor, _)) => {
                                let cls = self.arm_star(&args[0].ty, i);
                                let built = format!("{ctor}({inner})");
                                // [kt-trace-hidden-field] A copy shares the trace.
                                let built = if self.traced_arm(&args[0].ty, i) && self.traced_arm(&e.ty, i) { format!("salvo.carryTrace(it, {built})") } else { built };
                                out.push(format!("is {cls} -> {built}"))
                            }
                            None => identity = true,
                        }
                    }
                    if identity {
                        return v;
                    }
                    if args[0].ty.has_none_arm() {
                        out.insert(0, "null -> null".to_string());
                    }
                    out.push("else -> throw IllegalStateException(\"salvo: unreachable union arm\")".to_string());
                    return format!("({v}).let {{ when (it) {{ {} }} }}", out.join("; "));
                }
            }
            if let UnionForm::Arms(arms) = args[0].ty.union_form() {
                if arms.len() == 2 && arms.iter().any(|a| a.is_none_ty()) {
                    let arm = arms.iter().find(|a| !a.is_none_ty()).cloned().unwrap_or(Ty::Unknown);
                    return match salvo_core::copyplan::copy_plan(&self.s.env(), &arm) {
                        Some(salvo_core::copyplan::CopyPlan::Identity) => v,
                        // [kt-option-box] The payload's copy would meet the box itself.
                        Some(_) if boxes(&args[0].ty) => {
                            self.error(messages::kt_option_box_unsupported(&format!("a `copy` of `{}`, whose payload is copied member by member,", args[0].ty)));
                            v
                        }
                        Some(plan) => {
                            let inner = self.render_copy(&plan, "__c_");
                            format!("({v})?.let {{ __c_ -> {inner} }}")
                        }
                        None => {
                            self.error(messages::kt_copy_no_plan(&args[0].ty));
                            v
                        }
                    };
                }
            }
            return match salvo_core::copyplan::copy_plan(&self.s.env(), &args[0].ty) {
                Some(plan) => self.render_copy(&plan, &v),
                None => {
                    self.error(messages::kt_copy_no_plan(&args[0].ty));
                    v
                }
            };
        }
        // [kt-actor] a reply's answer travels encoded.
        if name == "Reply.send" && recv == Some("Reply") && args.len() == 2 {
            if let Ty::Named { name: r, args: targs, .. } = args[0].ty.strip_quals() {
                if r == "Reply" && targs.len() == 1 && salvo_core::wire_blocker(&self.s.env(), targs[0].strip_quals()).is_none() {
                    let codec = self.codec(&targs[0]);
                    let a0 = self.expr(&args[0], indent);
                    let a1 = self.expr(&args[1], indent);
                    return format!("salvo.SalvoSched.replyWire({a0}, {a1}, {codec})");
                }
            }
        }
        if matches!(name, "encode" | "decode") && args.len() == 1 {
            // The target type: written, or what the call answers (`decode`
            // answers `T?`), or what is encoded.
            let target = if name == "encode" {
                type_args.first().cloned().unwrap_or_else(|| args[0].ty.clone())
            } else {
                type_args.first().cloned().unwrap_or_else(|| e.ty.strip_quals().without_none())
            };
            // [union-wire] A decoded subset is checked by its codec.
            let allow = if name == "decode" { self.s.ir.decode_allow(&self.module.file_name, e).cloned() } else { None };
            let codec = self.codec_allowed(&target, allow.as_ref());
            let v = self.expr(&args[0], indent);
            return if name == "encode" { format!("salvo.salvoEncode({v}, {codec})") } else { format!("salvo.salvoDecode({v}, {codec})") };
        }
        if name == "cmp" && recv == Some("Str") {
            self.s.needs_compare = true;
        }
        // [net-addr-routable] [kt-wire] The routing intrinsics of std `net`.
        if name == "watch_control" && args.len() == 2 {
            // [node-group] [actor-group] [actor-private-send] The control
            // frames of the channel arrive as the handler's private
            // `control(from, data)` message.
            self.s.needs_bytes = true;
            let channel = self.expr(&args[0], indent);
            let sink = self.expr(&args[1], indent);
            let Some(hname) = self.current_impl.clone() else {
                self.error(messages::kt_wire_watch_control_no_handler());
                return "kotlin.TODO()".to_string();
            };
            let control = self.s.ir.modules.iter().flat_map(|m| &m.decls).find_map(|d| match d {
                Decl::Impl(h) if h.name == hname => h.members.iter().find(|m| m.name == "control"),
                _ => None,
            });
            let Some(control) = control else {
                self.error(messages::kt_wire_watch_control_no_control(&hname));
                return "kotlin.TODO()".to_string();
            };
            let from_ty = control.params.get(control.effect_params).map(|p| p.ty.clone()).unwrap_or(Ty::Unknown);
            let nid = self.ty(&from_ty);
            return format!("salvo.SalvoSched.watchControl({channel}, {sink}) {{ __n_, __d_ -> __Priv_{hname}_.Control({nid}(__n_), salvo.SalvoBytes(__d_)) }}");
        }
        if name == "protocol" && args.is_empty() {
            // [actor-protocol-hash] [actor-group] the literal of the effect the
            // result type names — the written type argument or the implicit
            // position's type, both of which the call's type carries.
            let effect = match e.ty.strip_quals() {
                Ty::Named { name, args, .. } if name == salvo_syntax::known::PROTOCOL_STRUCT && args.len() == 1 => match args[0].strip_quals() {
                    Ty::Named { name, .. } => Some(name.to_string()),
                    Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => None,
                    _ => None,
                },
                Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => None,
                _ => None,
            };
            let Some(effect) = effect else {
                self.error(messages::kt_wire_protocol_not_effect());
                return "kotlin.TODO()".to_string();
            };
            let Some(iface) = self.interface_by_key(&effect).filter(|i| i.protocol_hash.is_some()) else {
                let effect = salvo_core::typekey::plain(&effect);
                self.error(messages::kt_wire_protocol_no_wire_form(&effect));
                return "kotlin.TODO()".to_string();
            };
            let st = self.ty(&e.ty);
            let st = st.split('<').next().unwrap_or(&st).to_string();
            return format!("{st}(\"{}\", {})", salvo_core::typekey::plain(&effect), self.proto_const(iface));
        }
        if name == "key_hash" && args.len() == 1 {
            let codec = self.codec(&args[0].ty);
            let k = self.expr(&args[0], indent);
            return format!("salvo.SalvoSched.keyHash(salvo.salvoEncode({k}, {codec}).toByteArray())");
        }
        let variadic = f.params.iter().any(|p| p.variadic);
        let mut a: Vec<String> = Vec::new();
        for x in args {
            // A variadic tail arrives as one array; the lowering wants it
            // spread — an array literal's elements as they are.
            match &x.kind {
                ExprKind::Array(es) if variadic && matches!(x.ty.strip_quals(), Ty::Array(_)) => {
                    for el in es {
                        a.push(self.expr(el, indent));
                    }
                }
                _ => {
                    let code = self.expr(x, indent);
                    if variadic && matches!(x.ty.strip_quals(), Ty::Array(_)) {
                        a.push(format!("*({code})"));
                    } else {
                        a.push(code);
                    }
                }
            }
        }
        // [col-index-trap] The intrinsics that trap at a bound out of range
        // take the call's location last.
        if crate::intrinsics::takes_location(name, recv) {
            let at = self.module_file().map(|f| salvo_core::ir::trap_location(self.s.program, f, e.span)).unwrap_or_else(|| self.module.path.to_string());
            a.push(format!("{at:?}"));
        }
        if matches!((name, recv), ("Array.range_step" | "Mut.range_step" | "swap" | "disjoint", Some("[]")) | ("List.slice" | "Mut.slice", Some("List"))) {
            self.s.needs_index = true;
        }
        // [kt-option-box] An element read as a `T?`: boxed when the element is itself `None`.
        if matches!((name, recv), ("get" | "first", Some("[]")) | ("snapshot_at", Some("List"))) {
            let t = self.ty(&e.ty);
            let read = if name == "first" { format!("salvo.someFirst({})", a[0]) } else { format!("salvo.someAt({}, {})", a[0], a[1]) };
            return format!("({read} as {t})");
        }
        let tas: Vec<String> = type_args.iter().map(|t| self.ty(t)).collect();
        match crate::intrinsics::fn_call(name, recv, &a, &tas) {
            Some(code) => code,
            None => {
                self.error(messages::platform_intrinsic_fn_unsupported_by_kotlin(&name));
                let _ = e;
                "kotlin.TODO()".to_string()
            }
        }
    }

    /// The argument of a `to_str` call on a scalar (whose Kotlin text is
    /// `toString()`'s), for an interpolation part.
    fn scalar_to_str_arg<'e>(&self, e: &'e Expr) -> Option<&'e Expr> {
        let ExprKind::Call { target: FnRef::Decl(id), args, .. } = &e.kind else { return None };
        let [arg] = args.as_slice() else { return None };
        let file_idx = self.s.decl_index.loc(*id).map(|l| l.file)?;
        let is_to_str = matches!(self.s.program.modules[file_idx].items.get(self.s.decl_index.loc(*id).map_or(usize::MAX, |l| l.item)), Some(salvo_syntax::ast::Item::Fn(f)) if f.intrinsic && (f.name.name == "to_str" || f.name.name.ends_with(".to_str")));
        let scalar = matches!(arg.ty.strip_quals(), Ty::Named { name, .. } if matches!(name.as_str(), "Int" | "Long" | "Byte" | "Char" | "Bool" | "Double" | "Float" | "Str"));
        (is_to_str && scalar).then_some(arg)
    }

    /// Whether `args` is `cmp(a, b)` on a primitive, against `0`: the shape
    /// a comparison operator lowered to.
    fn render_copy(&mut self, plan: &salvo_core::copyplan::CopyPlan, code: &str) -> String {
        use salvo_core::copyplan::CopyPlan;
        match plan {
            CopyPlan::Identity => code.to_string(),
            CopyPlan::StrBuilder => format!("StringBuilder({code})"),
            CopyPlan::Platform(name) => match self.s.symbols.key_modules.get(name.as_str()) {
                Some(m) => format!("{}.copy({code})", host_package(m)),
                None => code.to_string(),
            },
            CopyPlan::Elements { deque, mutable, elem } => {
                let inner = self.render_copy(elem, "__c_");
                let mapped = if inner == "__c_" { None } else { Some(format!("{code}.map {{ __c_ -> {inner} }}")) };
                match (*deque, mapped) {
                    (true, Some(m)) => format!("kotlin.collections.ArrayDeque({m})"),
                    (true, None) => format!("kotlin.collections.ArrayDeque({code})"),
                    (false, Some(m)) if *mutable => format!("{m}.toMutableList()"),
                    (false, Some(m)) => m,
                    (false, None) if *mutable => format!("{code}.toMutableList()"),
                    (false, None) => code.to_string(),
                }
            }
            CopyPlan::Struct { fields, .. } => {
                if fields.is_empty() {
                    return format!("{code}.copy()");
                }
                let parts: Vec<String> = fields
                    .iter()
                    .map(|(f, p)| {
                        let inner = self.render_copy(p, &format!("__s_.{}", kt_ident(f)));
                        format!("{} = {inner}", kt_ident(f))
                    })
                    .collect();
                format!("{code}.let {{ __s_ -> __s_.copy({}) }}", parts.join(", "))
            }
            // [kt-copy] A keyed collection is one class for both shapes: its
            // host `copy`, mapping the values when they copy too.
            CopyPlan::Keyed { value } => match self.render_copy(value, "__c_") {
                inner if inner == "__c_" => format!("{code}.copy()"),
                inner => format!("{code}.copy {{ __c_ -> {inner} }}"),
            },
            CopyPlan::Array => format!("{code}.toMutableList()"),
            CopyPlan::Recur { name, mutable } => {
                // [kt-copy] the struct's own copy fn, generated at module end.
                self.s.recursive_copies.insert((name.clone(), *mutable));
                let plain = salvo_core::typekey::plain(name).replace('.', "_");
                let fname = format!("__copy{}_{plain}_", if *mutable { "Mut" } else { "" });
                match self.s.symbols.key_modules.get(name.as_str()) {
                    Some(m) if **m != self.module.path => format!("{}.{fname}({code})", kotlin_package(m)),
                    _ => format!("{fname}({code})"),
                }
            }
        }
    }

    /// [kt-fn-value-adapt] The lambda adapting fn `id`, taken as a value of
    /// type `slot`, when an argument the slot hands is not of the Kotlin type
    /// the fn's own parameter is: a single arm of the fn's union parameter
    /// (wrapped into it), or a union of the same arms in another order or
    /// fewer of them (rewrapped). `None` when every argument fits as it is,
    /// or for a generic or effectful fn, which keep the plain reference.
    fn fn_value_adapter(&mut self, id: &DeclId, slot: &Ty) -> Option<String> {
        let Ty::Fn { params: sp, effects, .. } = slot.strip_quals() else { return None };
        let f = self.ir_fn(id)?;
        if !f.type_params.is_empty() || f.effect_params != 0 || !effects.is_empty() || f.params.len() != sp.len() {
            return None;
        }
        let own: Vec<Ty> = f.params.iter().map(|p| p.ty.clone()).collect();
        let mut adapted = false;
        let mut names = Vec::new();
        let mut args = Vec::new();
        for (i, (from, to)) in sp.iter().zip(&own).enumerate() {
            let n = format!("__a{i}_");
            let arg = self.into_param(&n, from, to);
            adapted |= arg.is_some();
            args.push(arg.unwrap_or_else(|| n.clone()));
            names.push(if salvo_core::types::mentions_var(from) { n } else { format!("{n}: {}", self.ty(from)) });
        }
        if !adapted {
            return None;
        }
        let callee = self.fn_name(id);
        Some(format!("{{ {} -> {callee}({}) }}", names.join(", "), args.join(", ")))
    }

    /// [kt-fn-value-adapt] `code`, a value of type `from`, as the fn
    /// parameter type `to` when the two differ in Kotlin: an arm wrapped into
    /// its union (`null` kept), or a union rewrapped. `None` when `code`
    /// already fits.
    fn into_param(&mut self, code: &str, from: &Ty, to: &Ty) -> Option<String> {
        if self.ty(from) == self.ty(to) {
            return None;
        }
        let to_arms: Vec<Ty> = to.strip_quals().value_arms().into_iter().cloned().collect();
        let from_arms: Vec<Ty> = from.strip_quals().value_arms().into_iter().cloned().collect();
        if to_arms.len() < 2 {
            return None;
        }
        if from_arms.len() >= 2 {
            // Only `None` differing is no conversion: a Kotlin parameter
            // takes its non-null type.
            let r = self.rewrap(code, from, to);
            return (r != code).then_some(r);
        }
        let [a] = from_arms.as_slice() else { return None };
        let i = to_arms
            .iter()
            .position(|b| salvo_core::types::same_repr(b, a))
            .or_else(|| {
                let same: Vec<usize> = to_arms.iter().enumerate().filter(|(_, b)| erase_eq(b, a)).map(|(j, _)| j).collect();
                (same.len() == 1).then(|| same[0])
            })?;
        let (ctor, _) = self.union_arm(to, i)?;
        Some(if from.strip_quals().has_none_arm() { format!("{code}?.let {{ {ctor}(it) }}") } else { format!("{ctor}({code})") })
    }

    /// The IR `FnDecl` a `DeclId` names, if it is a plain fn.
    fn ir_fn(&self, id: &DeclId) -> Option<&'p FnDecl> {
        self.s.ir.modules.iter().flat_map(|m| &m.decls).find_map(|d| match d {
            Decl::Fn(f) if f.id == *id => Some(f),
            _ => None,
        })
    }

    /// [generic-union-span] The nested slot a declared union type becomes
    /// when a type parameter in it is bound to a span of ≥2 union arms, or
    /// `None`. Mirrors the Rust backend: the caller's value is flat, so a
    /// bare type-variable arm bound to a multi-arm union makes the callee's
    /// slot nest, and the value must be rewrapped. Substitution keeps arms
    /// raw (never flattens), so the nested shape is preserved.
    fn span_nested_slot(&self, declared: &Ty, subst: &std::collections::HashMap<String, Ty>) -> Option<Ty> {
        let d = declared.strip_quals();
        let UnionForm::Arms(arms) = d.union_form() else { return None };
        let nests = arms.iter().any(|arm| {
            matches!(arm, Ty::Var(g) if subst.get(g).is_some_and(|b| b.strip_quals().value_arms().len() >= 2))
        });
        if !nests {
            return None;
        }
        Some(subst_ty_raw(d, subst))
    }

    /// [kt-free-union] Whether a payload rebuild changes no object: two free unions whose members land on the same classes.
    pub(super) fn noop_rebuild(&mut self, r: &salvo_core::union_convert::Rebuild) -> bool {
        self.free_same_objects(&r.from, &r.to, Some(&r.arms), Some(&r.inner))
    }

    fn rewrap(&mut self, code: &str, from: &Ty, to: &Ty) -> String {
        self.rewrap_by(code, from, to, None)
    }

    /// [kt-union-convert] The re-wrap of `code` from `from` into `to`, each
    /// source arm entering the arm the core's arm map `arms` names (an IR
    /// `Rewrap`'s); without one (a conversion this backend builds itself),
    /// the arm of the same identity.
    fn rewrap_by(&mut self, code: &str, from: &Ty, to: &Ty, arms: Option<&[Option<usize>]>) -> String {
        self.rewrap_inner(code, from, to, arms, None)
    }

    /// [union-convert] [`Self::rewrap_by`] where an arm's payload is rebuilt as well:
    /// `inner[i]` is the core's rebuild of source arm `i`'s payload.
    fn rewrap_inner(&mut self, code: &str, from: &Ty, to: &Ty, arms: Option<&[Option<usize>]>, inner: Option<&[Option<Box<salvo_core::union_convert::Rebuild>>]>) -> String {
        // [kt-free-union] A free union is its member's object: widening one into another rebuilds nothing
        // while every source member is a member of the target of the same class.
        if self.free(from).is_some() && self.free(to).is_some() && self.free_same_objects(from, to, arms, inner) {
            return if from.strip_quals().has_none_arm() && !to.strip_quals().has_none_arm() { format!("{code}!!") } else { code.to_string() };
        }
        let rebuilt = inner.is_some_and(|v| v.iter().flatten().any(|r| !self.noop_rebuild(r)));
        // Another declared union with the same arms is another class: its value is rebuilt, not passed on.
        let other_class = match (from.instance(), to.instance()) {
            (Some((f, _)), Some((t, _))) => f != t && f.contains('§') && t.contains('§'),
            _ => false,
        };
        let from_arms: Vec<Ty> = from.strip_quals().value_arms().into_iter().cloned().collect();
        let to_arms: Vec<Ty> = to.strip_quals().value_arms().into_iter().cloned().collect();
        debug_assert!(
            arms.is_none_or(|m| m.len() == from_arms.len() && m.iter().flatten().all(|j| *j < to_arms.len())),
            "the core's arm map {arms:?} does not fit `{from}` -> `{to}`"
        );
        let map: Option<Vec<Option<usize>>> =
            arms.filter(|m| m.len() == from_arms.len()).map(|m| m.iter().map(|j| j.filter(|j| *j < to_arms.len())).collect());
        let identity = map.as_ref().is_none_or(|m| from_arms.len() == to_arms.len() && m.iter().enumerate().all(|(i, j)| *j == Some(i)));
        // [generic-union-span] An identity reshape — the two sides render to
        // the same Kotlin type and agree on `None` — is a no-op. (Flattening
        // means `(A|B|C)` and a nested `((A|B|C))` both render identically,
        // so this also absorbs a single-arm wrapper around the same union.)
        // [proj-mixed] Unless it reorders arms Kotlin renders alike: `Str |
        // Str in _` into `Str in _ | Str` swaps the wrapper's tags.
        let permuted = from_arms.len() == to_arms.len()
            && from_arms.len() >= 2
            && from_arms.iter().any(|a| a.is_proj())
            && from_arms.iter().map(|a| a.is_proj()).ne(to_arms.iter().map(|a| a.is_proj()));
        if !permuted && !rebuilt && identity && self.ty(from) == self.ty(to) && from.strip_quals().has_none_arm() == to.strip_quals().has_none_arm() {
            return code.to_string();
        }
        // [kt-union-class] A sealed union into the same arms held through a projection
        // (`S (Str in item) | …`, a borrowed read the core re-lends): Kotlin holds no
        // projection, so the value is that union's object already.
        if !other_class && !permuted && !rebuilt && identity && from.strip_quals().has_none_arm() == to.strip_quals().has_none_arm() && self.same_sealed_arms(from, &from_arms, &to_arms) {
            return code.to_string();
        }
        // Where source arm `a` lands directly in the target.
        let land = |ta: &[Ty], a: &Ty| -> Option<usize> {
            ta.iter().position(|b| salvo_core::types::same_repr(b, a)).or_else(|| {
                let same: Vec<usize> = ta.iter().enumerate().filter(|(_, b)| erase_eq(b, a)).map(|(j, _)| j).collect();
                (same.len() == 1).then(|| same[0])
            })
        };
        // [kt-union-convert] [when-union-head] A wrapper union into one of
        // its arms with or without `None` (`Str | None | Int` narrowed to
        // `Str?`): that arm's payload, `null` kept. A cast of the wrapper
        // would fail at run time.
        if to_arms.len() == 1 && from_arms.len() >= 2 {
            // Every source arm the core's map sends there (two tags over one
            // payload may), or the one of the same identity.
            let entering: Vec<usize> = match &map {
                Some(m) => (0..m.len()).filter(|&i| m[i] == Some(0)).collect(),
                None => land(&from_arms, &to_arms[0]).into_iter().collect(),
            };
            if !entering.is_empty() {
                let t = self.ty(&to_arms[0]);
                let mut arms = Vec::new();
                if from.strip_quals().has_none_arm() && to.strip_quals().has_none_arm() {
                    arms.push("null -> null".to_string());
                }
                for i in entering {
                    let cls = self.arm_star(from, i);
                    let sfx = self.arm_value(from, i);
                    arms.push(format!("is {cls} -> (it{sfx} as {t})"));
                }
                arms.push("else -> throw IllegalStateException(\"salvo: unreachable union arm\")".to_string());
                return format!("{code}.let {{ when (it) {{ {} }} }}", arms.join("; "));
            }
        }
        if to_arms.len() < 2 {
            // [kt-union-class] A sealed union into a slot that names its arms
            // positionally (a type argument the checker inferred as the arms'
            // union): the value is that union already.
            if self.sealed(from).is_some() && self.sealed(to).is_none() {
                let flat: Vec<Ty> = to_arms.iter().flat_map(|a| a.strip_quals().value_arms().into_iter().cloned().collect::<Vec<_>>()).collect();
                if flat == from_arms || to_arms == from_arms {
                    return code.to_string();
                }
            }
            return format!("({code} as {})", self.ty(to));
        }
        if from_arms == to_arms && identity && !other_class {
            // The same wrapper: only the `None` arm may go.
            return if from.strip_quals().has_none_arm() && !to.strip_quals().has_none_arm() { format!("{code}!!") } else { code.to_string() };
        }
        let n = from_arms.len();
        // The pattern that selects source arm `i` and the expression that
        // reads its payload. With a single value arm there is no union
        // class: the value is the non-null case itself.
        let selects: Vec<String> = (0..n).map(|i| if n >= 2 { format!("is {}", self.arm_star(from, i)) } else { "else".to_string() }).collect();
        let reads: Vec<String> = (0..n).map(|i| if n >= 2 { format!("it{}", self.arm_value(from, i)) } else { "it".to_string() }).collect();
        let select = |i: usize| -> (String, String) {
            if n >= 2 {
                (selects[i].clone(), reads[i].clone())
            } else {
                ("else".to_string(), "it".to_string())
            }
        };
        let mut arms = Vec::new();
        // With a single value arm the match is on nullability, so the
        // `null` case must precede the catch-`else` value arm.
        if n < 2 && from.strip_quals().has_none_arm() && to.strip_quals().has_none_arm() {
            arms.push("null -> null".to_string());
        }
        for (i, a) in from_arms.iter().enumerate() {
            let (lhs, payload) = select(i);
            // The arm the core's map names; without a map, the same arm,
            // tag and all, else the arm of the same runtime type (a lift
            // drops the tag: `Ok Str` lands in `Str`).
            let lands = match &map {
                Some(m) => m[i],
                None => land(&to_arms, a),
            };
            match lands {
                Some(j) => {
                    if let Some((ctor, _)) = self.union_arm(to, j) {
                        let at = self.ty(a);
                        let value = match inner.and_then(|v| v.get(i)).and_then(|r| r.as_deref()) {
                            Some(r) => self.rewrap_inner(&format!("({payload} as {at})"), &r.from, &r.to, Some(&r.arms), Some(&r.inner)),
                            None => format!("{payload} as {at}"),
                        };
                        let built = format!("{ctor}({value})");
                        // [kt-trace-hidden-field] A `Result`'s `Err` keeps its trace across the conversion.
                        let built = if n >= 2 && self.traced_arm(from, i) && self.traced_arm(to, j) { format!("salvo.carryTrace(it, {built})") } else { built };
                        arms.push(format!("{lhs} -> {built}"));
                    }
                }
                None => {
                    // [generic-union-span] The source arm is itself a bare
                    // union the target spreads: re-wrap the inner value.
                    let inner_arms: Vec<&Ty> = a.strip_quals().value_arms();
                    if inner_arms.len() >= 2 {
                        let at = self.ty(a);
                        let inner = self.rewrap(&format!("({payload} as {at})"), a, to);
                        arms.push(format!("{lhs} -> {inner}"));
                        continue;
                    }
                    // Or a target arm is itself a bare union containing this
                    // source arm (`A` into `Ok (A | B)` / the nested span):
                    // wrap into the inner union, then the outer arm.
                    if let Some((oj, inner_ty)) = to_arms.iter().enumerate().find_map(|(k, t)| {
                        let ia: Vec<Ty> = t.strip_quals().value_arms().into_iter().cloned().collect();
                        (ia.len() >= 2 && land(&ia, a).is_some()).then(|| (k, t.clone()))
                    }) {
                        let at = self.ty(a);
                        let inner = self.rewrap(&format!("({payload} as {at})"), a, &inner_ty);
                        if let Some((ctor, _)) = self.union_arm(to, oj) {
                            arms.push(format!("{lhs} -> {ctor}({inner})"));
                        }
                    }
                }
            }
        }
        if n >= 2 && from.strip_quals().has_none_arm() && to.strip_quals().has_none_arm() {
            arms.push("null -> null".to_string());
        }
        // A single-arm `from` already supplied an `else` branch; only a
        // multi-arm match needs the catch-all.
        if n >= 2 {
            arms.push("else -> throw IllegalStateException(\"salvo: unreachable union arm\")".to_string());
        }
        format!("{code}.let {{ when (it) {{ {} }} }}", arms.join("; "))
    }

    /// [proj-opt-slot] A union with borrowed arms read as the owned one:
    /// objects alias, so only two things are left to do — an arm whose
    /// `Mut` drop is a conversion (`Mut Str`, a `StringBuilder`) converts,
    /// and an arm that sits at another position in the target moves there.
    fn borrow_as(&mut self, code: &str, from: &Ty, arms: &[salvo_core::ir::BorrowArm], to: &Ty) -> String {
        let suffix = |f: &Ty, t: &Ty| -> Option<&'static str> {
            let drops = f.quals().iter().any(|q| q.name == "Mut") && !t.quals().iter().any(|q| q.name == "Mut");
            match f.strip_quals() {
                Ty::Named { name, .. } if drops => crate::intrinsics::drop_mut_suffix(name),
                Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => None,
                _ => None,
            }
        };
        let from = salvo_core::types::spread_union_quals(from);
        let from_arms: Vec<Ty> = from.value_arms().into_iter().cloned().collect();
        if arms.len() < 2 {
            let opt = to.strip_quals().has_none_arm();
            return match arms.first().and_then(|a| a.from.as_ref().and_then(|f| suffix(f, &a.to))) {
                Some(sfx) if opt => format!("({code})?{sfx}"),
                Some(sfx) => format!("({code}){sfx}"),
                None => code.to_string(),
            };
        }
        let in_place = from_arms.len() == arms.len()
            && arms.iter().enumerate().all(|(j, a)| a.from.as_ref().is_some_and(|f| from_arms.get(j) == Some(f) && suffix(f, &a.to).is_none()));
        if in_place {
            return code.to_string();
        }
        let n = from_arms.len();
        let mut out = Vec::new();
        for (j, a) in arms.iter().enumerate() {
            // [kt-union-convert] The arm the core paired it with.
            let (Some(f), Some(i)) = (&a.from, a.from_arm.filter(|i| *i < from_arms.len())) else { continue };
            let Some((ctor, _)) = self.union_arm(to, j) else { continue };
            let at = self.ty(f);
            let sfx = suffix(f, &a.to).unwrap_or("");
            let pat = if n >= 2 { format!("is {}", self.arm_star(&from, i)) } else { "else".to_string() };
            let read = if n >= 2 { format!("it{}", self.arm_value(&from, i)) } else { "it".to_string() };
            let val = format!("({read} as {at}){sfx}");
            let built = format!("{ctor}({val})");
            let built = if n >= 2 && self.traced_arm(&from, i) && self.traced_arm(to, j) { format!("salvo.carryTrace(it, {built})") } else { built };
            out.push(format!("{pat} -> {built}"));
        }
        if from.has_none_arm() && to.strip_quals().has_none_arm() {
            out.insert(0, "null -> null".to_string());
        }
        if n >= 2 {
            out.push("else -> throw IllegalStateException(\"salvo: unreachable union arm\")".to_string());
        }
        format!("{code}.let {{ when (it) {{ {} }} }}", out.join("; "))
    }

    fn test_code(&mut self, subject: &str, subj_ty: &Ty, test: &ArmTest) -> String {
        // [actor-dispatch] A generated enum: its variant.
        if let (Ty::Named { name, .. }, ArmTest::Arm(i)) = (subj_ty.strip_quals(), test) {
            if let Some((e, _)) = self.generated_enum(name) {
                let path = self.type_path(name);
                return format!("({subject} is {path}.{})", e.variants[*i].name);
            }
        }
        let n = subj_ty.strip_quals().value_arms().len();
        match test {
            ArmTest::None => format!("({subject} == null)"),
            // [when-union-head] `None` or the arms it lists with it.
            ArmTest::OrNone(inner) => {
                let rest = self.test_code(subject, subj_ty, inner);
                format!("({subject} == null || {rest})")
            }
            ArmTest::Else => "true".to_string(),
            ArmTest::Arm(a) => {
                if n < 2 {
                    format!("({subject} != null)")
                } else {
                    let cls = self.arm_star(subj_ty, *a);
                    format!("({subject} is {cls})")
                }
            }
            ArmTest::Arms(arms) => {
                let parts: Vec<String> = arms.iter().map(|a| format!("{subject} is {}", self.arm_star(subj_ty, *a))).collect();
                format!("({})", parts.join(" || "))
            }
            ArmTest::Lit(arms) => {
                // [type-literal] the arm, then the value on it.
                let wrapped = n >= 2;
                let nullable = subj_ty.strip_quals().has_none_arm();
                let lit = |l: &Lit| match l {
                    Lit::Str(s) => format!("\"{}\"", escape_string(s)),
                    Lit::Int(i) => i.to_string(),
                    Lit::Long(i) => format!("{i}L"),
                    Lit::Bool(b) => b.to_string(),
                };
                let mut parts: Vec<String> = Vec::new();
                for a in arms {
                    let (is_arm, value) = if wrapped {
                        {
                            let cls = self.arm_star(subj_ty, a.arm);
                            (format!("{subject} is {cls}"), format!("({subject} as {cls}).value"))
                        }
                    } else if nullable {
                        (format!("{subject} != null"), subject.to_string())
                    } else {
                        ("true".to_string(), subject.to_string())
                    };
                    if a.lits.is_empty() {
                        parts.push(is_arm);
                        continue;
                    }
                    let op = if a.negate { "!=" } else { "==" };
                    let cmp: Vec<String> = a.lits.iter().map(|l| format!("{value} {op} {}", lit(l))).collect();
                    let joined = cmp.join(if a.negate { " && " } else { " || " });
                    parts.push(if is_arm == "true" { format!("({joined})") } else { format!("({is_arm} && ({joined}))") });
                }
                match parts.len() {
                    0 => "false".to_string(),
                    1 => parts.pop().unwrap(),
                    _ => format!("({})", parts.join(" || ")),
                }
            }
        }
    }

    fn branch(&mut self, e: &Expr, arms: &[(Expr, Block)], otherwise: Option<&Block>, indent: usize) -> String {
        let pad = "    ".repeat(indent);
        let target = self.value_target(e);
        let value = !e.ty.is_none_ty() && arms.iter().any(|(_, b)| b.value.is_some());
        // A block expression: one `true` arm.
        if arms.len() == 1 && matches!(arms[0].0.kind, ExprKind::Bool(true)) && otherwise.is_none() {
            return if value {
                let to = target.clone().unwrap_or_else(|| e.ty.clone());
                self.block_value(&arms[0].1, &to, indent)
            } else {
                // A `None`-typed block expression (e.g. a pipe used as a
                // statement whose right side returns `None`): the tail value
                // is not a result to bind, but it may still be a
                // side-effecting call that must run — emit it as a trailing
                // statement rather than dropping it.
                let saved = std::mem::take(&mut self.out);
                self.block_stmts(&arms[0].1, indent + 1);
                if let Some(v) = &arms[0].1.value {
                    let code = self.expr(v, indent + 1);
                    self.out.push_str(&format!("{}{code}\n", "    ".repeat(indent + 1)));
                }
                let b = std::mem::replace(&mut self.out, saved);
                format!("kotlin.run {{\n{b}{pad}}}")
            };
        }
        let mut out = String::new();
        for (i, (c, b)) in arms.iter().enumerate() {
            let cond = self.expr(c, indent);
            out.push_str(if i == 0 { "if (" } else { " else if (" });
            out.push_str(&cond);
            out.push_str(") {\n");
            let saved = std::mem::take(&mut self.out);
            self.block_stmts(b, indent + 1);
            if let Some(v) = &b.value {
                let code = self.expr(v, indent + 1);
                let code = match (&target, value) { (Some(t), true) => self.bridge(&code, &v.ty, t), _ => code };
                self.out.push_str(&format!("{}{code}\n", "    ".repeat(indent + 1)));
            }
            let body = std::mem::replace(&mut self.out, saved);
            out.push_str(&body);
            out.push_str(&pad);
            out.push('}');
        }
        match otherwise {
            Some(b) => {
                out.push_str(" else {\n");
                let saved = std::mem::take(&mut self.out);
                self.block_stmts(b, indent + 1);
                if let Some(v) = &b.value {
                    let code = self.expr(v, indent + 1);
                    let code = match (&target, value) { (Some(t), true) => self.bridge(&code, &v.ty, t), _ => code };
                    self.out.push_str(&format!("{}{code}\n", "    ".repeat(indent + 1)));
                }
                let body = std::mem::replace(&mut self.out, saved);
                out.push_str(&body);
                out.push_str(&pad);
                out.push('}');
            }
            None if value => out.push_str(" else null"),
            None => {}
        }
        if value { format!("({out})") } else { out }
    }

    /// [op-safe-nav] Render a `?.` lowering as a native Kotlin optional chain
    /// when every link is a field read: `receiver?.f?.g`. Returns `None` for a
    /// call link (resolved to a free function, which a native `?.` cannot
    /// spell) or a non-`?.` branch, so the caller falls back to the generic
    /// branch. The `None`/absent arm needs nothing: a Kotlin `?.` is already
    /// the whole short-circuit.
    fn safe_nav_chain(&mut self, e: &Expr, indent: usize) -> Option<String> {
        let nav = salvo_core::ir::safe_nav::match_safe_nav(e)?;
        // [kt-option-box] A receiver or a result that may hold a box is no native chain.
        if boxes(&nav.receiver.ty) || boxes(&e.ty) {
            return None;
        }
        // The link must be a field read of the narrowed receiver.
        let (field, _) = field_link(nav.value, nav.nav)?;
        // The receiver: a nested `?.` chain, or a plain expression.
        let recv = match self.safe_nav_chain(nav.receiver, indent) {
            Some(inner) => inner,
            None => self.expr(nav.receiver, indent),
        };
        Some(format!("{recv}?.{field}"))
    }

    fn switch(&mut self, e: &Expr, subject: &Expr, arms: &[salvo_core::ir::SwitchArm], indent: usize) -> String {
        let pad = "    ".repeat(indent);
        let target = self.value_target(e);
        let value = !e.ty.is_none_ty() && arms.iter().any(|a| a.body.value.is_some());
        let s = self.expr(subject, indent);
        let mut out = String::from("when {\n");
        // The arm an `else` is, when every other arm names its runtime arms and one is left: it
        // tells same-typed arms apart for a narrowing in the `else` (`Done Int | Fail Int`).
        let left_over = {
            let n = subject.ty.strip_quals().value_arms().len();
            let listed: Option<Vec<usize>> = arms
                .iter()
                .filter(|a| !matches!(a.test, ArmTest::Else))
                .map(|a| match &a.test {
                    ArmTest::Arm(i) => Some(vec![*i]),
                    ArmTest::Arms(v) => Some(v.clone()),
                    _ => None,
                })
                .collect::<Option<Vec<_>>>()
                .map(|v| v.into_iter().flatten().collect());
            listed.and_then(|l| {
                let rest: Vec<usize> = (0..n).filter(|i| !l.contains(i)).collect();
                (n >= 2 && rest.len() == 1 && !subject.ty.strip_quals().has_none_arm()).then(|| rest[0])
            })
        };
        for (i, arm) in arms.iter().enumerate() {
            let known = match (&arm.test, left_over) {
                (ArmTest::Else, Some(rest)) => ArmTest::Arm(rest),
                _ => arm.test.clone(),
            };
            self.test_arms.insert((e_id(e), i), known);
            let cond = self.test_code(&s, &subject.ty, &arm.test);
            let cond = if matches!(arm.test, ArmTest::Else) { "else".to_string() } else { cond };
            out.push_str(&format!("{}{cond} -> {{\n", "    ".repeat(indent + 1)));
            let saved = std::mem::take(&mut self.out);
            // Narrowing bindings from this subject read the arm's payload.
            self.narrowing_subject = Some((s.clone(), subject.ty.clone(), arm.test.clone()));
            self.block_stmts(&arm.body, indent + 2);
            if let Some(v) = &arm.body.value {
                let code = self.expr(v, indent + 2);
                let code = match (&target, value) { (Some(t), true) => self.bridge(&code, &v.ty, t), _ => code };
                self.out.push_str(&format!("{}{code}\n", "    ".repeat(indent + 2)));
            }
            self.narrowing_subject = None;
            let body = std::mem::replace(&mut self.out, saved);
            out.push_str(&body);
            out.push_str(&format!("{}}}\n", "    ".repeat(indent + 1)));
        }
        if !arms.iter().any(|a| matches!(a.test, ArmTest::Else)) {
            // The checker proved the arms total; Kotlin wants an `else` anyway
            // wherever the `when` is read as a value.
            out.push_str(&format!("{}else -> throw IllegalStateException(\"salvo: unreachable arm\")\n", "    ".repeat(indent + 1)));
        }
        let _ = value;
        out.push_str(&pad);
        out.push('}');
        out
    }
}

/// Two types equal up to qualifiers (the IR keeps only `Mut`).
/// [kt-option-box] The payload of an optional IR type: its one value arm, or `None` for an
/// optional of `None` (`None | None`).
pub(crate) fn option_payload(t: &Ty) -> Option<&Ty> {
    let UnionForm::Arms(arms) = t.strip_quals().flat_union_form() else { return None };
    if !arms.iter().any(Ty::is_none_ty) {
        return None;
    }
    let values: Vec<&Ty> = arms.iter().filter(|a| !a.is_none_ty()).collect();
    match values.as_slice() {
        [one] => Some(one),
        [] if arms.iter().filter(|a| a.is_none_ty()).count() >= 2 => arms.iter().find(|a| a.is_none_ty()),
        _ => None,
    }
}

/// [kt-option-box] Whether an optional may hold a `SomeBox`: its payload is a type variable,
/// or may be `None` itself (`Int??`, `None?`).
pub(crate) fn boxes(t: &Ty) -> bool {
    option_payload(t).is_some_and(|p| matches!(p.strip_quals(), Ty::Var(_) | Ty::RootedVar { .. }) || p.is_none_ty() || p.strip_quals().has_none_arm())
}

/// [kt-option-box] Whether an optional's payload is a type variable (`T?`, `(T in xs)?`): Kotlin
/// spells it `T?`, a box passing as a `T` by erasure.
pub(crate) fn var_payload(t: &Ty) -> bool {
    option_payload(t).is_some_and(|p| matches!(p.strip_quals(), Ty::Var(_) | Ty::RootedVar { .. }))
}

/// [kt-option-box] Whether a type holds, anywhere, an optional Kotlin spells `Any?` for its box.
fn mentions_box(t: &Ty) -> bool {
    if boxes(t) && !var_payload(t) {
        return true;
    }
    match &*t.strip_quals().flat_view() {
        Ty::Named { args, .. } => args.iter().any(mentions_box),
        Ty::Tuple(xs) => xs.iter().any(mentions_box),
        Ty::Array(e) => mentions_box(e),
        Ty::Fn { params, ret, .. } => params.iter().any(mentions_box) || mentions_box(ret),
        Ty::Inst { view, .. } => view.parts().iter().any(|a| mentions_box(a)),
        _ => false,
    }
}

/// [kt-free-union] Whether a type holds, anywhere, a free union.
fn mentions_free(t: &Ty) -> bool {
    if free::is_free(t) {
        return true;
    }
    match &*t.strip_quals().flat_view() {
        Ty::Named { args, .. } => args.iter().any(mentions_free),
        Ty::Tuple(xs) => xs.iter().any(mentions_free),
        Ty::Array(e) => mentions_free(e),
        Ty::Fn { params, ret, .. } => params.iter().any(mentions_free) || mentions_free(ret),
        Ty::Inst { args, view, .. } => args.iter().any(mentions_free) || view.parts().iter().any(mentions_free),
        Ty::Tagged { payload, .. } => mentions_free(payload),
        _ => false,
    }
}

/// [kt-option-box] Whether a type holds, anywhere, an optional that may hold a box (a type
/// variable's `T?` included).
fn mentions_any_box(t: &Ty) -> bool {
    if boxes(t) {
        return true;
    }
    match &*t.strip_quals().flat_view() {
        Ty::Named { args, .. } => args.iter().any(mentions_any_box),
        Ty::Tuple(xs) => xs.iter().any(mentions_any_box),
        Ty::Array(e) => mentions_any_box(e),
        Ty::Fn { params, ret, .. } => params.iter().any(mentions_any_box) || mentions_any_box(ret),
        Ty::Inst { view, .. } => view.parts().iter().any(|a| mentions_any_box(a)),
        _ => false,
    }
}

/// [kt-option-box] A value that may hold a box, passed into a field or an arm: Kotlin types the
/// slot as the declaration's `T?` at the instance's `T` (`Int?` for a `Slot<Int?>`), which a box
/// is not, so it passes through `salvo.boxAs`, whose result Kotlin infers to the slot's type.
fn box_into_slot(code: String, ty: &Ty) -> String {
    if boxes(ty) && !var_payload(ty) { format!("salvo.boxAs({code})") } else { code }
}

/// [kt-option-box] How many levels of `None` a value of an IR type holds: one per optional,
/// and the `None` type itself as one.
pub(crate) fn option_levels(t: &Ty) -> usize {
    if t.is_none_ty() {
        return 1;
    }
    match option_payload(t) {
        Some(p) => 1 + option_levels(p),
        None => 0,
    }
}

fn erase_eq(a: &Ty, b: &Ty) -> bool {
    a.strip_quals() == b.strip_quals()
}

/// [generic-union-span] Substitute type parameters into `t`, keeping union
/// arms *raw* (never flattening a substituted multi-arm union into the outer
/// union) so a span-bound parameter yields the nested slot the callee is
/// monomorphised over.
fn subst_ty_raw(t: &Ty, s: &std::collections::HashMap<String, Ty>) -> Ty {
    if s.is_empty() {
        return t.clone();
    }
    match t {
        Ty::Var(v) => s.get(v).cloned().unwrap_or_else(|| t.clone()),
        // [proj-type] A rooted variable is substituted as a variable is.
        Ty::RootedVar { name, .. } => s.get(name).cloned().unwrap_or_else(|| t.clone()),
        Ty::Named { name, args, .. } if args.is_empty() && s.contains_key(name) => s[name].clone(),
        Ty::Named { .. } => t.map_named(|a| subst_ty_raw(a, s)),
        Ty::Qualified { quals, base } => Ty::Qualified { quals: quals.clone(), base: Box::new(subst_ty_raw(base, s)) },
        // An optional stays an `Option` of its substituted payload.
        Ty::Subset { .. } if t.is_bare_option() => salvo_core::ir::unions::map_optional(t, |p| subst_ty_raw(p, s)).unwrap_or_else(|| t.clone()),
        Ty::Inst { key, args, view } => Ty::inst(key.clone(), args.iter().map(|x| subst_ty_raw(x, s)).collect(), view.map(|x| subst_ty_raw(x, s))),
        Ty::Tuple(a) => Ty::Tuple(a.iter().map(|x| subst_ty_raw(x, s)).collect()),
        Ty::Array(e) => Ty::Array(Box::new(subst_ty_raw(e, s))),
        Ty::Fn { params, ret, contract, effects } => Ty::Fn {
            params: params.iter().map(|x| subst_ty_raw(x, s)).collect(),
            ret: Box::new(subst_ty_raw(ret, s)),
            contract: contract.clone(),
            effects: effects.iter().map(|x| subst_ty_raw(x, s)).collect(),
        },
        Ty::Link(roots) => Ty::Link(roots.iter().map(|x| subst_ty_raw(x, s)).collect()),
        Ty::RootSlot(_) | Ty::RootParam(_) => t.clone(),
        other => other.clone(),
    }
}

/// [op-safe-nav] If `value` is a plain field read of the narrowed receiver
/// `nav` (`Read(nav.field)`), the field name and its type. `None` for a call
/// link or any read that is not exactly `nav.field`.
fn field_link<'a>(value: &'a Expr, nav: &Local) -> Option<(&'a str, &'a Ty)> {
    match &value.kind {
        ExprKind::Read { place, .. } if place.root == *nav && place.steps.len() == 1 => {
            match &place.steps[0] {
                Step::Field(f) => Some((f.as_str(), &value.ty)),
                _ => None,
            }
        }
        _ => None,
    }
}

/// The node id of a `Switch`/`Branch` expression.
fn e_id(e: &Expr) -> u32 {
    let e = e.through_arm();
    match &e.kind {
        ExprKind::Switch { id, .. } | ExprKind::Branch { id, .. } | ExprKind::Test { id, .. } => id.0,
        _ => 0,
    }
}

/// Every local a block assigns (as a whole or through a projection),
/// nested blocks and lambdas included.
fn assigned_locals(b: &Block) -> HashSet<Local> {
    fn block(b: &Block, out: &mut HashSet<Local>) {
        for s in &b.stmts {
            match s {
                Stmt::Assign { place, value } => {
                    out.insert(place.root.clone());
                    expr(value, out);
                }
                Stmt::Let { value, .. } | Stmt::Expr(value) | Stmt::Return(Some(value), _) => expr(value, out),
                Stmt::Loop { body, .. } => block(body, out),
                Stmt::ForEach { body, .. } => block(body, out),
                _ => {}
            }
        }
        if let Some(v) = &b.value {
            expr(v, out);
        }
    }
    fn expr(e: &Expr, out: &mut HashSet<Local>) {
        let e = e.through_arm();
        match &e.kind {
            ExprKind::Branch { arms, otherwise, .. } => {
                for (c, b) in arms {
                    expr(c, out);
                    block(b, out);
                }
                if let Some(o) = otherwise {
                    block(o, out);
                }
            }
            ExprKind::Switch { subject, arms, .. } => {
                expr(subject, out);
                for a in arms {
                    block(&a.body, out);
                }
            }
            ExprKind::Lambda { body, .. } | ExprKind::Try { body, .. } | ExprKind::WaitFor { body, .. } => block(body, out),
            ExprKind::Call { args, .. } | ExprKind::Op { args, .. } | ExprKind::Tuple(args) | ExprKind::List(args) | ExprKind::Array(args) | ExprKind::Concat(args) => {
                for a in args {
                    expr(a, out);
                }
            }
            ExprKind::MemberCall { instance, args, .. } | ExprKind::HandlerCall { instance, args, .. } => {
                expr(instance, out);
                for a in args {
                    expr(a, out);
                }
            }
            ExprKind::Construct { fields } => {
                for (_, v) in fields {
                    expr(v, out);
                }
            }
            ExprKind::MakeUnion { value, .. } | ExprKind::Rewrap { value, .. } | ExprKind::DropMut { value } | ExprKind::IntoMut { value } | ExprKind::UnwrapArm { value, .. } | ExprKind::WrapArm { value, .. } | ExprKind::Held { value, .. } | ExprKind::BorrowAs { value, .. } | ExprKind::Widen { value } | ExprKind::Present { value } | ExprKind::CarryTrace { value, .. } | ExprKind::Returned { value, .. } | ExprKind::Spread { value } => expr(value, out),
            _ => {}
        }
    }
    let mut out = HashSet::new();
    block(b, &mut out);
    out
}

/// [kt-mixed-arg] The type variable at `t`'s top level: `T`, `T in ?r`,
/// `(T in ?r)?`, any qualifiers stripped.
fn top_var(t: &Ty) -> Option<String> {
    let st = salvo_core::types::spread_union_quals(t);
    let vs = st.value_arms();
    if vs.len() != 1 {
        return None;
    }
    match vs[0].strip_quals() {
        Ty::Var(v) | Ty::RootedVar { name: v, .. } => Some(v.clone()),
        _ => None,
    }
}

/// [throw] Whether `t` names the type variable `v` where Kotlin sees it: a fn
/// type's throw is not rendered, so its effects do not count.
fn kt_mentions_var(t: &Ty, v: &str) -> bool {
    match &*t.flat_view() {
        Ty::Var(x) | Ty::RootedVar { name: x, .. } => x == v,
        Ty::Inst { view, .. } => view.parts().iter().any(|a| kt_mentions_var(a, v)),
        Ty::Named { args, .. } | Ty::Tuple(args) => args.iter().any(|a| kt_mentions_var(a, v)),
        Ty::Qualified { base, .. } | Ty::Array(base) => kt_mentions_var(base, v),
        Ty::Fn { params, ret, effects, .. } => {
            params.iter().any(|p| kt_mentions_var(p, v)) || kt_mentions_var(ret, v) || salvo_core::threaded_effects(effects).iter().any(|e| kt_mentions_var(e, v))
        }
        Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) => false,
        _ => false,
    }
}

/// [tag-ir] The payload an arm of an IR union holds: the arm with its tag (a qualifier of the
/// payload in the IR) taken off.
fn ir_arm_payload(arm: &Ty) -> Ty {
    let is_tag = |q: &salvo_core::types::Qual| q.name != "Mut" && !salvo_core::types::is_proj_name(&q.name) && !q.effect;
    match arm {
        Ty::Qualified { quals, base } if quals.first().is_some_and(is_tag) => {
            let rest: Vec<salvo_core::types::Qual> = quals.iter().filter(|q| !is_tag(q)).cloned().collect();
            if rest.is_empty() { (**base).clone() } else { Ty::Qualified { quals: rest, base: base.clone() } }
        }
        other => other.clone(),
    }
}

#[cfg(test)]
mod positional_tests {
    use super::note_positional_union;

    // [kt-union-positional]
    #[test]
    fn a_union_with_no_interface_is_an_internal_error_once() {
        let mut errors = Vec::new();
        assert_eq!(note_positional_union(&mut errors, 2), "salvo.__positional_union_");
        note_positional_union(&mut errors, 2);
        assert_eq!(errors.len(), 1);
        assert!(errors[0].starts_with("internal error: a union of 2 arms"), "{errors:?}");
        let mut other = vec!["main.sv: some other refusal".to_string()];
        note_positional_union(&mut other, 2);
        assert_eq!(other.len(), 2);
    }
}
