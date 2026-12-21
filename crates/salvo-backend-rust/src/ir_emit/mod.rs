//! [rs-ir] The Rust emitter: it reads the IR (IR record) and nothing of the AST
//! but the intrinsic tables keyed off a declaration.
//!
//! What it decides is representation and ownership idiom: a free-set enum enums and
//! `Option` for unions, references for `proj` values and lent parameters,
//! clones where a non-consuming read needs its own value, the handle struct
//! of an effect, and fully qualified paths (`crate::std_core_list::get`), so it
//! writes no `use` items.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use salvo_core::types::{Ty, UnionForm};
use salvo_core::{ModulePath, Program};
use salvo_core::ir::{Decl, DeclId, FnDecl, ImplDecl, InterfaceDecl, Module as IrModule, Program as IrProgram, StructDecl};

use crate::emit::{
    generate_lent_file, generate_scheduler_file, generate_seq_file, generate_strings_file, generate_time_file,
    host_mod_name, member_ident, module_mod_names, relative_path, rs_ident, CRATE_ATTRS,
};
use crate::EmittedFile;
use crate::messages;
use salvo_syntax::messages::Message;

mod actors;
mod body;
mod bundle;
mod decls;
mod derived_names;
mod enums;
mod generic_proj;
mod lent;
mod mixed;
mod paths;
mod placed;
mod repoint;
mod rooted;
mod send;
mod skeleton;
mod slots;
mod views;



pub fn emit_program_ir(
    program: &Program,
    entry: Option<&ModulePath>,
    abi: bool,
) -> Result<(Vec<EmittedFile>, Vec<String>), Vec<String>> {
    run(program, entry, abi, false, None)
}

/// [lsp-warm-std] [`emit_program_ir`], with std's checked rows taken from `std`
/// when it applies (`salvo_backend::driver::check_for_emission_over`).
pub fn emit_program_ir_over(
    program: &Program,
    entry: Option<&ModulePath>,
    std: Option<&salvo_core::CheckCache>,
) -> Result<(Vec<EmittedFile>, Vec<String>), Vec<String>> {
    run(program, entry, false, false, std)
}

/// [platform-tree] The host implementation skeletons of the project's own
/// modules (a dependency's host files are the dependency's to ship).
pub fn platform_skeletons_ir(program: &Program, entry: Option<&ModulePath>) -> Result<Vec<EmittedFile>, Vec<String>> {
    run(program, entry, true, true, None).map(|(files, _)| files)
}

fn run(
    program: &Program,
    entry: Option<&ModulePath>,
    abi: bool,
    skeletons: bool,
    std: Option<&salvo_core::CheckCache>,
) -> Result<(Vec<EmittedFile>, Vec<String>), Vec<String>> {
    let (_erased_program, erased, mut checked, warnings) = salvo_backend::driver::check_for_emission_over(program, std)?;
    let (symbols, resolution) = salvo_backend::driver::resolve_for_emission(program, &mut checked);
    let mut reach = salvo_backend::driver::reach(program, &resolution, &symbols, &checked, abi);
    // [rs-union-enum] Every union the program holds is its declaration's
    // enum, so the module declaring one is emitted with the program even
    // where nothing else reaches it (`try` makes a `Result`); in ABI mode,
    // where the declaration is in the host closure.
    let mut ir = loop {
        let wanted: HashSet<&ModulePath> = reach.emitted.iter().copied().collect();
        let (ir, build_errors) = salvo_core::ir::build::build_program_spelling(program, &symbols, &resolution, &checked, Some(&wanted), true, true);
        if !build_errors.is_empty() {
            return Err(build_errors);
        }
        let missing: Vec<&ModulePath> = ir
            .unions
            .unions
            .iter()
            .filter(|u| !u.option && reach.closure.as_ref().is_none_or(|c| c.contains(&u.key)))
            .filter_map(|u| symbols.key_modules.get(u.key.as_str()).copied())
            .filter(|m| !reach.emitted.contains(m))
            .collect();
        if missing.is_empty() {
            break ir;
        }
        reach.emitted.extend(missing);
    };
    // [rs-union-enum] The unions that are enums keep their instances; every
    // other union is positional for every pass below.
    // An actor effect's message set has no declaration: it is an enum where the
    // effect's message enum is emitted (its interface non-generic, and kept in ABI mode; the
    // message enum lives in its interface's module).
    let interfaces: HashMap<salvo_core::DeclId, &salvo_core::ir::InterfaceDecl> = ir.modules.iter().flat_map(|m| &m.decls).filter_map(|d| match d {
        Decl::Interface(i) => Some((i.id, i)),
        _ => None,
    }).collect();
    let declared: HashSet<String> = ir.modules.iter().flat_map(|m| m.decls.iter().map(move |d| (m, d))).filter_map(|(m, d)| match d {
        Decl::Union(u) => Some(symbols.key_of_id(u.id).unwrap_or(&u.name).to_string()),
        Decl::Enum(e) => {
            let salvo_core::ir::EnumKind::Message { interface } = &e.kind else { return None };
            let i = interfaces.get(interface).filter(|i| i.type_params.is_empty())?;
            let key = symbols.key_of_id(i.id).unwrap_or(&i.name);
            let keep = if abi && !reach.abi_full.contains(&m.path) { reach.closure.as_ref() } else { None };
            keep.is_none_or(|k| k.contains(key)).then(|| format!("{key}{}", salvo_core::union_model::MESSAGE_UNION_SUFFIX))
        }
        _ => None,
    }).collect();
    let enums = enums::Enums::of(&ir, &declared);
    enums.expand_others(&mut ir);
    // [ir-retype] A re-typing is spelled as the arm narrowing it binds, or
    // as nothing: every later read converts as it needs.
    salvo_backend::retype::spell_as_narrowings(&mut ir);
    // [union-arm-reading] An arm's payload is read by matching, and put into it by building it.
    salvo_backend::arms::arm_nodes_as_narrowings(&mut ir);
    let slotted = slots::read_slots(&mut ir, &|s| symbols.key_of_id(s.id).unwrap_or(&s.name).to_string());
    // [proj-opt-slot] A borrow of one value is that value here.
    salvo_core::ir::walk::unwrap_single_borrows(&mut ir);
    PLAIN_EFFECTS.with(|p| *p.borrow_mut() = symbols.effects.iter().filter(|(_, e)| !e.is_actor).map(|(k, _)| k.to_string()).collect());
    let (mod_names, mut used) = module_mod_names(&reach.emitted);
    // [rs-crate] The crate root: the module declaring `fn main` with a body,
    // the driver's choice winning.
    let declares_main = |m: &IrModule| m.decls.iter().any(|d| matches!(d, Decl::Fn(f) if f.name == "main" && f.body.is_some()));
    let root_module: Option<ModulePath> = ir
        .modules
        .iter()
        .find(|m| declares_main(m) && entry.is_some_and(|e| *e == m.path))
        .or_else(|| ir.modules.iter().find(|m| declares_main(m)))
        .map(|m| m.path.clone());
    let mut prefixes: HashMap<ModulePath, String> = HashMap::new();
    for (m, name) in &mod_names {
        let p = if Some(m) == root_module.as_ref() { "crate::".to_string() } else { format!("crate::{}::", rs_ident(name)) };
        prefixes.insert(m.clone(), p);
    }
    let features = {
        let mut f = salvo_core::features::RuntimeFeatures::default();
        for (file_idx, unit) in program.units().enumerate() {
            if reach.emitted.contains(&unit.file.module) {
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
    let (needs_scheduler, needs_wire) = (features.scheduler, features.wire);
    let fn_names = salvo_core::naming::FnNames::compute(program);
    let mut shared = Shared {
        program,
        decl_index: &resolution.decls,
        symbols: &symbols,
        written: &checked.written_types,
        erased: &erased,
        abi,
        ir: &ir,
        slotted: &slotted,
        fn_names: &fn_names,
        prefixes,
        needs_str: false,
        needs_seq: false,
        needs_index: false,
        needs_trace: false,
        errors: fn_names.errors.iter().map(salvo_syntax::messages::rendered).collect(),
        decls: HashMap::new(),
        platform_effects: reach.platform_effects.clone(),
        platform_hosts: BTreeSet::new(),
        borrowing: HashSet::new(),
        statics: HashMap::new(),
        paths: HashMap::new(),
        path_enums: Vec::new(),
        path_pairs: Vec::new(),
        needs_proj: false,
        send_bounds: HashMap::new(),
        keeps_fn_params: std::cell::RefCell::new(None),
        plain_kept: HashSet::new(),
        struct_lent: HashMap::new(),
        lent_results: std::cell::RefCell::new(HashMap::new()),
        boxed_structs: std::cell::RefCell::new(None),
        struct_lent_done: false,
        effect_lent: HashMap::new(),
        view_writes: HashSet::new(),
        view_ret_steps: HashMap::new(),
        view_structs: HashSet::new(),
        view_root_structs: HashSet::new(),
        root_enums: HashSet::new(),
        enums: &enums,
        needs_wire,
    };
    for m in &ir.modules {
        for d in &m.decls {
            shared.decls.insert(d.id().clone(), d);
            if let Decl::Static(st) = d {
                shared.statics.entry(m.path.clone()).or_default().insert(st.local.0.clone());
            }
        }
    }
    // [rs-derived-names] The host traits' names against the program's
    // types; emission only, as on Kotlin (a skeleton names no type).
    if !skeletons {
        let clashes = derived_names::clashes(&shared, &ir);
        shared.errors.extend(clashes);
    }
    // [rs-proj-struct] A struct holding a `proj` field (or a struct that
    // does) carries its source's lifetime.
    loop {
        let mut grew = false;
        for m in &ir.modules {
            for d in &m.decls {
                if let Decl::Struct(s) = d {
                    let key = shared.key_of(&s.id, &s.name);
                    if shared.borrowing.contains(&key) {
                        continue;
                    }
                    // [rs-view] A writable view's fields are positions, no borrow.
                    if s.fields.iter().any(|f| !views::writable_proj(&f.ty) && shared.holds_proj(&f.ty)) {
                        shared.borrowing.insert(key);
                        grew = true;
                    }
                }
            }
        }
        if !grew {
            break;
        }
    }
    // [rs-view] The writable views: structs holding a `Mut … in d` field,
    // and structs holding a view (a view of the same root).
    loop {
        let mut grew = false;
        for m in &ir.modules {
            for d in &m.decls {
                if let Decl::Struct(s) = d {
                    let key = shared.key_of(&s.id, &s.name);
                    if shared.view_structs.contains(&key) {
                        continue;
                    }
                    if s.fields.iter().any(|f| views::writable_proj(&f.ty) || shared.view_in(&salvo_core::ir::build::refs::storage(&f.ty)).is_some()) {
                        shared.view_structs.insert(key);
                        shared.view_structs.insert(s.name.clone());
                        grew = true;
                    }
                }
            }
        }
        if !grew {
            break;
        }
    }
    shared.send_bounds = send::compute(&shared.decls);
    shared.plain_kept = lent::plain_kept_params(&shared.decls);
    shared.view_writes = views::compute_view_writes(&shared);
    shared.view_ret_steps = views::compute_view_ret_steps(&shared);
    shared.view_root_structs = views::compute_view_root_structs(&shared);
    if !shared.view_root_structs.is_empty() {
        shared.needs_seq = true;
    }
    shared.compute_paths();
    if skeletons {
        let mut files = Vec::new();
        for m in &ir.modules {
            let Some(file) = program.files.iter().find(|f| f.module == m.path) else { continue };
            if file.is_std || file.dependency.is_some() {
                continue;
            }
            let own_path = shared.prefix(&m.path).trim_end_matches("::").to_string();
            let mut em = ModuleEmitter::new(&mut shared, m);
            let Some((body, paths)) = em.skeleton(&own_path) else { continue };
            // [rs-platform-host] The host file is a module of the same crate:
            // the names its signatures mention are in scope through these.
            let mut uses: BTreeSet<String> = BTreeSet::new();
            uses.insert(format!("use {own_path}::*;"));
            for path in &paths {
                uses.insert(format!("use {path}::*;"));
            }
            if !shared.enums.used_free().is_empty() {
                uses.insert("use crate::free_unions::*;".to_string());
            }
            let preamble = format!("\n{}\n", uses.into_iter().collect::<Vec<_>>().join("\n"));
            let module = &m.path;
            files.push(EmittedFile {
                rel_path: salvo_core::host_rel_path(module, "rs"),
                content: format!(
                    "// Host implementation of the platform declarations of Salvo module `{module}`.\n//\n\
                     // Generated once by `salvo platform generate`; the compiler never writes\n\
                     // this file again — it is yours. Nothing here is checked by Salvo: rustc\n\
                     // checks it, against the traits the backend generates from the\n\
                     // `platform handler` declarations.\n{preamble}{body}"
                ),
            });
        }
        let errors = std::mem::take(&mut shared.errors);
        return if errors.is_empty() { Ok((files, Vec::new())) } else { Err(errors) };
    }
    let mut files = Vec::new();
    for m in &ir.modules {
        let keep: Option<&BTreeSet<String>> = if abi && !reach.abi_full.contains(&m.path) { reach.closure.as_ref() } else { None };
        let text = ModuleEmitter::new(&mut shared, m).module_with(keep);
        let mut rel_path = std::path::PathBuf::new();
        for part in &m.path.0 {
            rel_path.push(part);
        }
        rel_path.set_extension(if abi { "sv.rs" } else { "rs" });
        files.push(EmittedFile { rel_path, content: text });
    }
    // [rs-free-enum] The enums of the free member sets the text names; spelling a member can name another.
    let mut free_text = String::new();
    {
        let mut done: BTreeSet<String> = BTreeSet::new();
        if let Some(m) = ir.modules.first() {
            loop {
                let pending: Vec<String> = enums.used_free().difference(&done).cloned().collect();
                if pending.is_empty() {
                    break;
                }
                for key in pending {
                    free_text.push_str(&ModuleEmitter::new(&mut shared, m).free_enum_decl(&key));
                    done.insert(key);
                }
            }
        }
    }
    if !free_text.is_empty() {
        files.push(EmittedFile { rel_path: "free_unions.rs".into(), content: format!("// Generated by the Salvo compiler: one enum per free union's member set.\n{free_text}") });
    }
    if needs_wire {
        files.push(EmittedFile { rel_path: "wire.rs".into(), content: include_str!("../../runtime/wire.rs").to_string() });
    }
    let streams = salvo_core::ModulePath::std(&["runtime", "streams"]);
    let needs_hoststreams = reach.emitted.iter().any(|m| **m == streams)
        && (!abi || reach.abi_full.iter().any(|m| **m == streams));
    let needs_time = features.time();
    let mut errors = std::mem::take(&mut shared.errors);
    // A construct rendered twice (a retried borrow, a hoist) reports once.
    let mut seen_errors = HashSet::new();
    errors.retain(|e| seen_errors.insert(e.clone()));
    if needs_scheduler && !salvo_core::runtime_module(program).is_some_and(|m| reach.emitted.contains(m)) {
        errors.push(salvo_syntax::messages::rendered(&messages::runtime_sched_runtime_not_reached()));
    }
    let (needs_str, needs_seq, needs_index) = (shared.needs_str, shared.needs_seq, shared.needs_index);
    if needs_index {
        files.push(EmittedFile { rel_path: "index.rs".into(), content: include_str!("../../runtime/index.rs").to_string() });
    }
    let needs_trace = shared.needs_trace;
    if needs_trace {
        files.push(EmittedFile { rel_path: "trace.rs".into(), content: include_str!("../../runtime/trace.rs").to_string() });
    }
    if needs_str {
        files.push(EmittedFile { rel_path: "strings.rs".into(), content: generate_strings_file() });
    }
    if needs_seq {
        files.push(EmittedFile { rel_path: "seq.rs".into(), content: generate_seq_file() });
    }
    if needs_scheduler {
        files.push(EmittedFile { rel_path: "scheduler.rs".into(), content: generate_scheduler_file() });
    }
    if needs_hoststreams {
        files.push(EmittedFile { rel_path: "hoststreams.rs".into(), content: include_str!("../../runtime/hoststreams.rs").to_string() });
    }
    if needs_time {
        files.push(EmittedFile { rel_path: "hosttime.rs".into(), content: generate_time_file() });
    }
    // [rs-lent] Every program's types implement the lent form (a program
    // that emits no file gets none; the crate root below mounts it).
    if !files.is_empty() {
        files.push(EmittedFile { rel_path: "lent.rs".into(), content: generate_lent_file() });
    }
    // [backend-companion] Companions, copied verbatim and mounted.
    let mut companion_mods: Vec<(String, std::path::PathBuf)> = Vec::new();
    for comp in &program.companions {
        if abi
            && !(comp.platform
                && (reach.abi_full.contains(&comp.module)
                    || (reach.abi_modules.contains(&comp.module) && !salvo_backend::emit_util::is_project_module(program, &comp.module))))
        {
            continue;
        }
        if !abi && !reach.reachable.contains(&comp.module) {
            continue;
        }
        if !abi && files.iter().any(|f| f.rel_path == comp.rel_path) {
            errors.push(salvo_syntax::messages::rendered(&messages::backend_companion_collides_with_module(
                &comp.rel_path.display(),
                &comp.module,
            )));
            continue;
        }
        let mut name = if comp.platform { host_mod_name(&comp.module) } else { comp.module.0.join("_") };
        while !used.insert(name.clone()) {
            name.push('_');
        }
        let rel_path = if abi {
            let mut p = std::path::PathBuf::from("salvo").join(&comp.rel_path);
            p.set_extension("sv.rs");
            p
        } else {
            comp.rel_path.clone()
        };
        companion_mods.push((name, rel_path.clone()));
        files.push(EmittedFile { rel_path, content: comp.content.clone() });
    }
    if abi {
        for unit in program.units() {
            let module = &unit.file.module;
            if !salvo_backend::emit_util::is_project_module(program, module) || salvo_core::platform_declarations(unit.ast).is_empty() {
                continue;
            }
            let mut name = host_mod_name(module);
            while !used.insert(name.clone()) {
                name.push('_');
            }
            let rel = salvo_core::host_rel_path(module, "rs");
            let rel = rel.strip_prefix(salvo_core::PLATFORM_DIR).unwrap_or(&rel).to_path_buf();
            companion_mods.push((name, rel));
        }
    }
    for module in &shared.platform_hosts {
        if abi || salvo_core::host_file(&program.companions, module).is_some() {
            continue;
        }
        let what: String = program.units().filter(|u| u.file.module == *module).map(|u| salvo_core::platform_declarations(u.ast)).collect::<Vec<_>>().join(", ");
        errors.push(salvo_syntax::messages::rendered(&salvo_core::missing_handler_host_error(&what, module, &salvo_core::host_rel_path(module, "rs"))));
    }
    // Crate-root assembly [rs-crate].
    if !files.is_empty() {
        let root_rel: std::path::PathBuf = match &root_module {
            _ if abi => "lib.sv.rs".into(),
            Some(module) => {
                let mut p = std::path::PathBuf::new();
                for part in &module.0 {
                    p.push(part);
                }
                p.set_extension("rs");
                p
            }
            None => "lib.rs".into(),
        };
        let root_dir = root_rel.parent().map(|p| p.to_path_buf()).unwrap_or_default();
        let mut header = CRATE_ATTRS.to_string();
        let mut mounts: Vec<(String, std::path::PathBuf)> = Vec::new();
        let abi_root_body = if abi {
            root_module
                .as_ref()
                .and_then(|m| {
                    let mut p = std::path::PathBuf::new();
                    for part in &m.0 {
                        p.push(part);
                    }
                    p.set_extension("sv.rs");
                    let i = files.iter().position(|f| f.rel_path == p)?;
                    Some(files.remove(i).content)
                })
                .unwrap_or_default()
        } else {
            String::new()
        };
        let runtime = |name: &str| -> std::path::PathBuf {
            if abi {
                format!("salvo/{name}.sv.rs").into()
            } else {
                format!("{name}.rs").into()
            }
        };
        if !free_text.is_empty() {
            mounts.push(("free_unions".into(), runtime("free_unions")));
        }
        mounts.push(("lent".into(), runtime("lent")));
        if needs_str {
            mounts.push(("strings".into(), runtime("strings")));
        }
        if needs_seq {
            mounts.push(("seq".into(), runtime("seq")));
        }
        if needs_index {
            mounts.push(("index".into(), runtime("index")));
        }
        if needs_trace {
            mounts.push(("trace".into(), runtime("trace")));
        }
        if needs_scheduler {
            mounts.push(("scheduler".into(), runtime("scheduler")));
        }
        if needs_hoststreams {
            mounts.push(("hoststreams".into(), runtime("hoststreams")));
        }
        if needs_time {
            mounts.push(("hosttime".into(), runtime("hosttime")));
        }
        if needs_wire {
            mounts.push(("wire".into(), runtime("wire")));
        }
        for (module, name) in &mod_names {
            if Some(module) == root_module.as_ref() {
                continue;
            }
            let mut p = std::path::PathBuf::new();
            for part in &module.0 {
                p.push(part);
            }
            p.set_extension(if abi { "sv.rs" } else { "rs" });
            mounts.push((name.clone(), p));
        }
        mounts.extend(companion_mods);
        for (name, path) in mounts {
            let rel = relative_path(&root_dir, &path);
            header.push_str(&format!("#[path = \"{rel}\"]\npub mod {};\n", rs_ident(&name)));
        }
        header.push('\n');
        if abi {
            files.push(EmittedFile { rel_path: root_rel, content: format!("{header}{abi_root_body}") });
            for f in &mut files {
                let name = f.rel_path.to_string_lossy().to_string();
                if !name.ends_with(".sv.rs") {
                    let stem = f.rel_path.file_stem().unwrap_or_default().to_string_lossy().to_string();
                    f.rel_path = runtime(&stem);
                }
            }
            return if errors.is_empty() { Ok((files, warnings)) } else { Err(errors) };
        }
        match files.iter_mut().find(|f| f.rel_path == root_rel) {
            Some(root_file) => root_file.content = format!("{header}{}", root_file.content),
            None => files.push(EmittedFile { rel_path: root_rel, content: header }),
        }
    }
    if errors.is_empty() {
        // [backend-derived-names] A module emitted where a runtime file is
        // names the module; any other clash is the compiler's own.
        let clashes = salvo_backend::derived_names::module_file_clashes(program, &files, ir.modules.iter().map(|m| &m.path), "rs");
        if !clashes.is_empty() {
            return Err(clashes);
        }
        salvo_backend::emit_util::no_duplicate_paths(&files)?;
        Ok((files, warnings))
    } else {
        Err(errors)
    }
}

/// Program-wide state the module emitters share.
pub(crate) struct Shared<'p> {
    pub program: &'p Program,
    /// [rs-union-enum] The named unions represented as enums.
    pub enums: &'p enums::Enums,
    /// [rs-wire] The wire runtime is mounted: the program's types carry codecs.
    pub needs_wire: bool,
    /// [decl-id] Where every declaration of `program` is.
    pub decl_index: &'p salvo_core::DeclIndex,
    pub symbols: &'p salvo_core::Symbols<'p>,
    /// [decl-env] The checker's lowering of every written type (`Checked::written_types`).
    pub written: &'p HashMap<usize, Ty>,
    pub erased: &'p salvo_core::Erased,
    pub abi: bool,
    pub ir: &'p IrProgram,
    /// [proj-root-slot] The signatures with their slots, which `ir::sig`
    /// reads (`slots::read_slots` read them out of `ir`'s).
    pub slotted: &'p slots::Slotted,
    pub fn_names: &'p salvo_core::naming::FnNames,
    /// Per module: the path prefix of its items (`crate::std_core_list::`).
    pub prefixes: HashMap<ModulePath, String>,
    /// [rs-lent] Per struct: the type parameters its fn fields take in their
    /// lent forms, bounded `crate::lent::Lent` (`true`: `LentMut`).
    pub struct_lent: HashMap<String, BTreeMap<String, bool>>,
    /// [rs-lent] Per fn: the variable its result is lent from and the
    /// parameters it borrows (`ModuleEmitter::lent_result`), `None` for a fn
    /// answering no lent result (and while one is being decided).
    pub lent_results: std::cell::RefCell<HashMap<DeclId, Option<(String, Vec<String>)>>>,
    /// [rs-recursive-struct] The keys of the structs that reach themselves through an
    /// optional field, computed at the first question: each is declared as a
    /// `Box` of its record (`Link = Box<LinkRec_>`), so every use of it, and
    /// the optional that closes the cycle, is one pointer.
    pub boxed_structs: std::cell::RefCell<Option<HashSet<String>>>,
    /// Whether `struct_lent` holds every struct's bounds yet.
    pub struct_lent_done: bool,
    /// [rs-lent] Per named type (by key): each type parameter of the effect
    /// it is, in order, and whether its members take it in its lent form
    /// (`Some(true)`: `LentMut`); empty for a type that is no effect.
    pub effect_lent: HashMap<String, Vec<(String, Option<bool>)>>,
    pub needs_str: bool,
    pub needs_seq: bool,
    /// [rs-index-trap] An array was subscripted: `index.rs` is mounted.
    pub needs_index: bool,
    /// [rs-trace-thrown] A failure or a `Result` is emitted: `trace.rs` is mounted.
    pub needs_trace: bool,
    pub errors: Vec<String>,
    pub decls: HashMap<DeclId, &'p Decl>,
    pub platform_effects: BTreeMap<String, salvo_core::PlatformEffect>,
    pub platform_hosts: BTreeSet<ModulePath>,
    /// [rs-proj-struct] struct keys carrying a lifetime.
    pub borrowing: HashSet<String>,
    /// [rs-view] The writable view structs, by key and by name.
    pub view_structs: HashSet<String>,
    /// [mod-use] Per module, its statics' locals.
    pub statics: HashMap<ModulePath, HashSet<String>>,
    /// [rs-path] Path types by (container, element).
    pub paths: HashMap<(String, String), Result<paths::PathTy, Message>>,
    /// [rs-path] The generated path enums, declared with their home module.
    pub path_enums: Vec<paths::PathTy>,
    /// [rs-path] The concrete (container, element) pairs, for `Proj` impls.
    pub path_pairs: Vec<(Ty, Ty, paths::PathTy)>,
    /// [rs-path] Whether some fn is generic over a handle's container.
    pub needs_proj: bool,
    /// [rs-fn-field-send] Per generic fn, the type parameters a closure it
    /// keeps (or one a callee keeps) needs `Send + Sync + 'static`.
    pub send_bounds: HashMap<DeclId, HashSet<String>>,
    /// [rs-fn-field] The fns whose body hands one of their fn parameters
    /// to something keeping it past the call: a whole-program fixpoint,
    /// computed at the first question (`decls::hands_on_a_fn_param`).
    pub keeps_fn_params: std::cell::RefCell<Option<HashSet<DeclId>>>,
    /// [rs-lent] The kept type-variable parameters a fn hands to a fn value
    /// it holds (a field's, a stored one's), which takes them as `&T`: they
    /// stay plain borrows.
    pub plain_kept: HashSet<(DeclId, usize)>,
    /// [rs-view] The view parameters whose root comes alongside `&mut`.
    pub view_writes: HashSet<(DeclId, usize)>,
    /// [rs-view] Per fn answering a view over a field of its root, per root
    /// slot, the field path from the parameter to that place.
    pub view_ret_steps: HashMap<DeclId, Vec<Vec<String>>>,
    /// [rs-view] The view structs some fn answers over a field of its root:
    /// each carries, per root slot, the path from the parameter its result
    /// names to the root (`__root{k}_`, a `crate::seq::Root`).
    pub view_root_structs: HashSet<String>,
    /// [rs-view] The path enums a view's carried path is erased from.
    pub root_enums: HashSet<String>,
}

/// [rs-union-positional] Records the internal error once and answers the path that does not
/// compile.
fn note_positional_union(errors: &mut Vec<String>, n: usize, arm: usize) -> String {
    let msg = salvo_syntax::messages::rendered(&messages::rs_union_positional_no_enum(&format!("a union of {n} arms")));
    if !errors.contains(&msg) {
        errors.push(msg);
    }
    format!("crate::__positional_union_::U{}", arm + 1)
}

impl<'p> Shared<'p> {
    /// [decl-env] The symbols with the checker's lowering of every written type.
    pub fn env(&self) -> salvo_core::DeclEnv<'p, 'p> {
        salvo_core::DeclEnv::new(self.symbols, self.written)
    }

    /// The symbol key of a declaration: the key the checker's types use.
    pub fn key_of(&self, id: &DeclId, name: &str) -> String {
        self.symbols.key_of_id(*id).unwrap_or(name).to_string()
    }

    /// [struct-field-canbe-mut] Whether a value of this type holds a field
    /// declared `Mut` (not a view's projection field), at any depth through
    /// fields, type arguments, optionals, unions, tuples and arrays: what a
    /// write through a read-only value of it may reach, so it is borrowed
    /// mutably. So does a declared union whose arm holds `Mut` elements
    /// below its tag.
    pub fn holds_mut_field(&self, t: &Ty) -> bool {
        salvo_core::ir::mut_fields::holds_mut_field(t, &|n| self.struct_decl(n).map(|s| s.fields.iter().map(|f| f.ty.clone()).collect()))
            || salvo_core::ir::mut_fields::holds_mut_below_arm(t)
    }

    /// Whether a value of this type holds a borrow (`proj`/`ref` anywhere
    /// but under a fn type, or a borrowing struct).
    pub fn holds_proj(&self, t: &Ty) -> bool {
        match &*t.flat_view() {
            Ty::Qualified { quals, base } => (quals.iter().any(|q| salvo_core::types::is_proj_name(&q.name)) && !is_copy_ty(base)) || self.holds_proj(base),
            Ty::Named { name, args, .. } => self.borrowing.contains(name) || args.iter().any(|a| self.holds_proj(a)),
            Ty::Inst { view, .. } => view.parts().iter().any(|a| self.holds_proj(a)),
            Ty::Tuple(arms) => arms.iter().any(|a| self.holds_proj(a)),
            Ty::Array(e) => self.holds_proj(e),
            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => false,
            _ => false,
        }
    }

    pub fn interface(&self, key: &str) -> Option<&'p InterfaceDecl> {
        let all = || self.ir.modules.iter().flat_map(|m| &m.decls);
        // [type-identity] By key only: a plain-name fallback could answer
        // another module's interface of the same name.
        all().find_map(|d| match d {
            Decl::Interface(i) if self.key_of(&i.id, &i.name) == key => Some(i),
            _ => None,
        })
    }

    /// [actor-sent] A handler the IR generated (an instantiation of one
    /// generic over its face), by its key, which
    /// names its module like a generated enum's.
    pub fn generated_impl(&self, key: &str) -> Option<(&'p ImplDecl, ModulePath)> {
        let module = salvo_core::typekey::module_of(key)?;
        self.ir.modules.iter().filter(|m| m.path.0.join(".") == module).flat_map(|m| &m.decls).find_map(|d| match d {
            Decl::Impl(h) if salvo_core::ir::enum_key(&h.name, h.id.module()) == key => Some((h, h.id.module().clone())),
            _ => None,
        })
    }

    /// [rs-union-positional] A union that is no enum (an internal error): records it and answers
    /// a path that does not compile, so the error is the program's only output.
    pub fn positional_union(&mut self, n: usize, arm: usize) -> String {
        note_positional_union(&mut self.errors, n, arm)
    }

    /// [actor-msg] The generated enum a type key names, and its module.
    pub fn generated_enum(&self, key: &str) -> Option<(&'p salvo_core::ir::EnumDecl, ModulePath)> {
        let module = salvo_core::typekey::module_of(key)?;
        self.ir.modules.iter().filter(|m| m.path.0.join(".") == module).flat_map(|m| &m.decls).find_map(|d| match d {
            Decl::Enum(e) if salvo_core::ir::enum_key(&e.name, e.id.module()) == key => Some((e, e.id.module().clone())),
            _ => None,
        })
    }

    pub fn interface_by_id(&self, id: &DeclId) -> Option<&'p InterfaceDecl> {
        match self.decls.get(id) {
            Some(Decl::Interface(i)) => Some(i),
            _ => None,
        }
    }

    pub fn impl_decl(&self, key: &str) -> Option<&'p ImplDecl> {
        if !self.symbols.handlers.contains_key(key) {
            return self.generated_impl(key).map(|(h, _)| h);
        }
        let all = || self.ir.modules.iter().flat_map(|m| &m.decls);
        all().find_map(|d| match d {
            Decl::Impl(h) if self.key_of(&h.id, &h.name) == key => Some(h),
            _ => None,
        })
    }

    pub fn fn_decl(&self, id: &DeclId) -> Option<&'p FnDecl> {
        match self.decls.get(id) {
            Some(Decl::Fn(f)) => Some(f),
            _ => None,
        }
    }

    /// [rs-union-enum] The union declaration of key `key`.
    pub fn union_decl(&self, key: &str) -> Option<&'p salvo_core::ir::UnionDecl> {
        self.ir.modules.iter().flat_map(|m| &m.decls).find_map(|d| match d {
            Decl::Union(u) if self.key_of(&u.id, &u.name) == key => Some(u),
            _ => None,
        })
    }

    /// [rs-recursive-struct] Whether the struct of `key` reaches itself through an optional field:
    /// a field `T?` whose payload lays out a value of the struct inline again (through struct
    /// fields, tuples, union arms and type arguments; a `List`, array or fn type indirects already).
    pub fn boxed_struct(&self, key: &str) -> bool {
        if self.boxed_structs.borrow().is_none() {
            let structs: Vec<&StructDecl> = self.ir.modules.iter().flat_map(|m| &m.decls).filter_map(|d| match d { Decl::Struct(s) => Some(s), _ => None }).collect();
            let by_key: HashMap<String, &StructDecl> = structs.iter().flat_map(|s| [(self.key_of(&s.id, &s.name), *s), (s.name.clone(), *s)]).collect();
            fn reaches(by_key: &HashMap<String, &StructDecl>, t: &Ty, target: &str, seen: &mut Vec<String>, depth: usize) -> bool {
                if depth > 48 {
                    return false;
                }
                let t = t.strip_quals();
                if let UnionForm::Arms(arms) = t.flat_union_form() {
                    return arms.iter().any(|a| reaches(by_key, a, target, seen, depth + 1));
                }
                match t {
                    Ty::Named { name, args, .. } => {
                        if name == target {
                            return true;
                        }
                        let Some(d) = by_key.get(name) else { return false };
                        if args.iter().any(|a| reaches(by_key, a, target, seen, depth + 1)) {
                            return true;
                        }
                        if seen.contains(name) {
                            return false;
                        }
                        seen.push(name.clone());
                        d.fields.iter().any(|f| reaches(by_key, &f.ty, target, seen, depth + 1))
                    }
                    Ty::Tuple(arms) => arms.iter().any(|a| reaches(by_key, a, target, seen, depth + 1)),
                    _ => false,
                }
            }
            let mut boxed = HashSet::new();
            for s in &structs {
                let key = self.key_of(&s.id, &s.name);
                let closes = s.fields.iter().any(|f| {
                    option_payload(&f.ty).is_some_and(|p| reaches(&by_key, p, &key, &mut Vec::new(), 0) || reaches(&by_key, p, &s.name, &mut Vec::new(), 0))
                });
                if closes {
                    boxed.insert(key);
                    boxed.insert(s.name.clone());
                }
            }
            *self.boxed_structs.borrow_mut() = Some(boxed);
        }
        self.boxed_structs.borrow().as_ref().is_some_and(|b| b.contains(key))
    }

    pub fn struct_decl(&self, key: &str) -> Option<&'p StructDecl> {
        self.ir.modules.iter().flat_map(|m| &m.decls).find_map(|d| match d {
            Decl::Struct(s) if self.key_of(&s.id, &s.name) == key || s.name == key => Some(s),
            _ => None,
        })
    }

    /// The AST of a fn reference (intrinsic lowering keys off it).
    pub fn ast_fn(&self, id: &DeclId) -> Option<&'p salvo_syntax::ast::FnDecl> {
        self.decl_index.fn_or_qualifier_fn(&self.program.modules, *id)
    }

    /// [decl-id] The file `id` is declared in.
    pub fn file_of(&self, id: &DeclId) -> Option<usize> {
        self.decl_index.loc(*id).map(|l| l.file)
    }

    /// A type with a top-level alias expanded (a fn-type alias decides how
    /// a parameter is passed).
    pub fn unalias(&self, t: &Ty) -> Ty {
        let (quals, base) = match t {
            Ty::Qualified { quals, base } => (quals.clone(), (**base).clone()),
            other @ (Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. }) => (Vec::new(), other.clone()),
            other => (Vec::new(), other.clone()),
        };
        if let Ty::Named { name, args, .. } = &base {
            if let Some(alias) = self.symbols.type_aliases.get(name.as_str()) {
                if let Some(target) = alias.alias.as_ref() {
                    let subst: HashMap<String, Ty> = alias.generics.iter().map(|g| g.name.clone()).zip(args.iter().cloned()).collect();
                    if let Some(expanded) = self.env().lowered(target, &subst) {
                        return self.unalias(&salvo_core::ir::build::erase_positional(&expanded)).qualify(quals);
                    }
                }
            }
        }
        t.clone()
    }

    /// [rs-lent] A fn's parameters as `unalias_params` holds them, but for
    /// the kept ones `plain_kept` keeps plain borrows.
    pub fn fn_params_plain(&self, f: &FnDecl, slotted: &[String]) -> Vec<salvo_core::ir::Param> {
        let mut ps = self.unalias_params(&f.params);
        // [rs-loc] A variable a locating callback takes is the container its
        // paths are in: a plain borrow.
        let located: Vec<&salvo_core::ir::Param> = f.params.iter().filter(|p| self.fn_ty_lends_mut(&p.ty)).collect();
        // [rs-path] So is a container a handle parameter is a path in.
        let containers: Vec<Ty> = ModuleEmitter::generic_path_pairs(f).into_iter().map(|(c, _)| c).collect();
        for (i, p) in ps.iter_mut().enumerate() {
            let held_lent = is_lent(&p.ty) || matches!(p.ty.flat_union_form(), UnionForm::Arms(arms) if arms.iter().any(is_lent));
            let slotted_var = slotted.iter().any(|v| mentions_var(&f.params[i].ty, v.as_str()))
                || f.type_params.iter().any(|t| mentions_var(&f.params[i].ty, &t.name) && (located.iter().any(|q| mentions_var(&q.ty, &t.name)) || containers.iter().any(|c| mentions_var(c, &t.name))));
            if self.plain_kept.contains(&(f.id.clone(), i)) || (slotted_var && held_lent) {
                *p = salvo_core::ir::Param { ty: self.unalias(&f.params[i].ty), ..f.params[i].clone() };
            }
        }
        ps
    }

    pub fn unalias_params(&self, ps: &[salvo_core::ir::Param]) -> Vec<salvo_core::ir::Param> {
        ps.iter()
            .map(|p| {
                let ty = self.unalias(&p.ty);
                // [rs-lent] An effect parameter (compiler-named, `console_`)
                // is the handle pack its effect variable is bound to, lent
                // as a plain borrow.
                if lends_var(&ty) && p.local.0.ends_with('_') {
                    return salvo_core::ir::Param { ty, ..p.clone() };
                }
                // [rs-opt-borrow] A kept union (an optional included) is
                // read, never moved: it is the union *of borrows*,
                // `Free_AB<&A, &B>` / `Option<&T>`, taken by value — what a
                // `get` answers, and what an owned union lends arm by arm.
                // A mutated one borrows each arm mutably.
                if let Some(t) = self.kept_as(&ty, p.mode, p.variadic) {
                    return salvo_core::ir::Param { ty: t, mode: salvo_core::ir::PassMode::Moved, ..p.clone() };
                }
                // [rs-view] A view is its positions, which writing through
                // it does not change: lent mutably, only its root (alongside)
                // is borrowed `&mut`, and the view itself is read.
                if p.mode == salvo_core::ir::PassMode::LentMut && self.view_in(&ty).is_some() && !ty.quals().iter().any(|q| q.name == "Mut") {
                    return salvo_core::ir::Param { ty, mode: salvo_core::ir::PassMode::Lent, ..p.clone() };
                }
                salvo_core::ir::Param { ty, ..p.clone() }
            })
            .collect()
    }

    /// [rs-opt-borrow] [rs-lent] A kept or mutated parameter of `ty` as it is
    /// held, taken by value: a union as its union of borrows, a bare type
    /// variable as its lent form (`Ref<'a, T>`, `Mut<'a, T>`). `None`: the
    /// parameter is a plain borrow (or by value) as it was.
    pub fn kept_as(&self, ty: &Ty, mode: salvo_core::ir::PassMode, variadic: bool) -> Option<Ty> {
        if mode == salvo_core::ir::PassMode::Moved || variadic {
            return None;
        }
        if lends_var(ty) {
            return Some(lent_of(ty, mode == salvo_core::ir::PassMode::LentMut));
        }
        self.kept_union(ty, mode)
    }

    /// [rs-opt-borrow] A kept or mutated parameter of a union type (`T?`
    /// among them) as the union of borrows it is rendered as: each
    /// non-`Copy` value arm borrowed (`proj`, or `ref` for a mutated one),
    /// `Copy` arms by value. A type variable's arm, a fn arm, or an arm
    /// that holds a borrow itself leaves the parameter as it was.
    fn kept_union(&self, ty: &Ty, mode: salvo_core::ir::PassMode) -> Option<Ty> {
        let mutable = mode == salvo_core::ir::PassMode::LentMut;
        // [rs-union-enum] An enum is lent whole, as a struct is (`&Enum`,
        // `&Option<Enum>`); one with `Mut` arms as the union of its arms'
        // borrows, which an arm's borrow can be lent as.
        let view;
        let ty = match self.enums.of_ty(ty) {
            Some(_) if !self.enums.mut_armed(ty) => return None,
            Some((_, _, v)) => {
                view = v.view_ty().into_owned();
                &view
            }
            None => ty,
        };
        let ty = salvo_core::types::spread_union_quals(ty);
        let UnionForm::Arms(arms) = ty.flat_union_form() else { return None };
        let values: Vec<&Ty> = arms.iter().filter(|a| !a.is_none_ty()).collect();
        if values.is_empty() || !values.iter().any(|v| !is_copy_ty(v)) {
            return None;
        }
        // An arm holding `Mut` elements is read through a mutable borrow, as a plain parameter of it is.
        let upgraded = !mutable && values.iter().any(|v| !is_proj(v) && decls::ty_carries_mut(v));
        let mutable = mutable || upgraded;
        // [rs-lent] A type variable's arm is its lent form; an arm holding
        // a variable keeps the union whole, as it was.
        if values.iter().any(|v| matches!(v.strip_quals().flat_union_form(), UnionForm::One(Ty::Fn { .. }) | UnionForm::Arms(_)) || (salvo_core::types::mentions_var(v) && !lends_var(v)) || (!is_proj(v) && self.holds_proj(v))) {
            return None;
        }
        if values.iter().any(|v| is_proj(v) && (mutable != is_mut_borrow(v))) {
            return None;
        }
        let out = borrowed_arms(&ty, mutable);
        let Some(out_arms) = out.set_arms().map(<[Ty]>::to_vec) else { return Some(out) };
        let arms = out_arms
            .into_iter()
            .zip(arms)
            .map(|(a, own)| {
                // [rs-union-enum] An arm that is a `Mut`-armed enum is lent
                // as that enum's lent form, so its arms are the caller's.
                if self.enums.mut_armed(own) {
                    if let Some(inner) = self.kept_union(own, salvo_core::ir::PassMode::LentMut) {
                        return inner;
                    }
                }
                if upgraded && is_proj(&a) && !is_mut(&a) && decls::ty_carries_mut(&a) { a.qualify(vec![salvo_core::types::Qual::plain("Mut", Vec::new())]) } else { a }
            })
            .collect();
        Some(Ty::anon_union(arms))
    }

    /// [rs-loc] Whether a fn type answers a mutable lend (a callback that
    /// lends mutably is passed as its locator).
    pub fn fn_ty_lends_mut(&self, t: &Ty) -> bool {
        match self.unalias(t).strip_quals() {
            Ty::Fn { ret, .. } => salvo_core::ir::build::refs::has_ref(ret),
            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => false,
            _ => false,
        }
    }

    /// [rs-path] Whether a fn is a locator: its result has a position arm,
    /// `Mut` or not (a handle's permission follows its element's kind).
    pub fn is_locator(&self, f: &FnDecl) -> bool {
        salvo_core::ir::build::refs::has_ref(&f.ret)
    }

    /// [rs-proj-generic] The type variables whose `proj` is the variable
    /// itself: no parameter the result can borrow from holds one, so the
    /// borrow is the instantiation's (`filter` over a pass yields `T`s).
    pub fn plain_proj_vars(&self, tps: &[salvo_core::ir::TypeParam], params: &[salvo_core::ir::Param], borrows: &[usize]) -> HashSet<String> {
        let sources: Vec<&salvo_core::ir::Param> = if borrows.is_empty() {
            params.iter().filter(|p| p.mode != salvo_core::ir::PassMode::Moved && !matches!(self.unalias(&p.ty).strip_quals(), Ty::Fn { .. })).collect()
        } else {
            borrows.iter().filter_map(|i| params.get(*i)).collect()
        };
        tps.iter().map(|t| t.name.clone()).filter(|v| !sources.iter().any(|p| mentions_var(&p.ty, v))).collect()
    }

    /// [runtime-kept-fn] [platform-fn-value] A fn-typed parameter of a
    /// platform fn that the host keeps: `Some(boxed, once)` — boxed and
    /// `Send + 'static` in the runtime, a plain `fn` pointer elsewhere.
    pub fn kept_param(&self, f: &FnDecl, i: usize) -> Option<(bool, bool)> {
        if f.kind != salvo_core::ir::FnKind::Platform || i < f.effect_params {
            return None;
        }
        let af = self.ast_fn(&f.id)?;
        let ap = af.params.iter().filter(|p| !p.implicit).nth(i - f.effect_params)?;
        let once = matches!(&ap.ty, salvo_syntax::ast::Type::QualifiedGroup { qualifiers, base, .. } if qualifiers.iter().any(|q| q.name.name == "once") && matches!(base.as_ref(), salvo_syntax::ast::Type::Fn { .. }));
        if !(matches!(ap.ty, salvo_syntax::ast::Type::Fn { .. }) || once) || !salvo_core::check::platform_keeps_param(af, ap) {
            return None;
        }
        let file = self.program.files.iter().find(|x| x.module == *f.id.module())?;
        let runtime = file.is_std && file.module.is_std_internal();
        if !runtime && !matches!(ap.ty, salvo_syntax::ast::Type::Fn { .. }) {
            return None;
        }
        Some((runtime, once))
    }

    /// [rs-host-abi] Whether the platform fn `f`'s type parameter `v` is
    /// bound `Send + 'static` for its host rather than as a Salvo fn's: one
    /// of std's runtime's, whose values it holds across threads. Any other
    /// host's `T canbe linear` is a Salvo fn's (no bound at all).
    pub fn host_static(&self, f: &FnDecl, v: &str) -> bool {
        if f.kind != salvo_core::ir::FnKind::Platform || f.type_params.iter().all(|t| t.name != v || t.effect) {
            return false;
        }
        let Some(file) = self.program.files.iter().find(|x| x.module == *f.id.module()) else { return false };
        file.is_std && file.module.is_std_internal()
    }

    /// [rs-host-abi] Whether `t` holds a projection of a concrete type
    /// below its top level (`List<Player in ?r>`, a tuple's element): a
    /// projection over one of `vars` is an opaque element, and a top-level
    /// projection parameter is materialized at the call.
    pub fn concrete_proj_inside(&self, t: &Ty, vars: &[String], inside: bool) -> bool {
        let t = self.unalias(t);
        if inside && t.is_proj() {
            let over_var = match salvo_core::ir::build::refs::storage(&t) {
                Ty::Var(v) => vars.contains(&v),
                Ty::Named { name, args, .. } => args.is_empty() && vars.contains(&name),
                _ => false,
            };
            if !over_var {
                return true;
            }
        }
        match &*t.strip_quals().flat_view() {
            Ty::Named { args, .. } => args.iter().any(|a| self.concrete_proj_inside(a, vars, true)),
            Ty::Array(e) => self.concrete_proj_inside(e, vars, true),
            Ty::Tuple(xs) => xs.iter().any(|a| self.concrete_proj_inside(a, vars, true)),
            Ty::Inst { view, .. } => view.parts().iter().any(|a| self.concrete_proj_inside(a, vars, inside)),
            _ => false,
        }
    }

    /// [fn-once] Whether a fn's `i`th parameter is a `once` fn.
    pub fn once_param(&self, f: &FnDecl, i: usize) -> bool {
        if i < f.effect_params {
            return false;
        }
        let Some(af) = self.ast_fn(&f.id) else { return false };
        let Some(ap) = af.params.iter().filter(|p| !p.implicit).nth(i - f.effect_params) else { return false };
        matches!(&ap.ty, salvo_syntax::ast::Type::QualifiedGroup { qualifiers, base, .. } if qualifiers.iter().any(|q| q.name.name == "once") && matches!(base.as_ref(), salvo_syntax::ast::Type::Fn { .. }))
    }

    /// [proj-root-slot] `f`'s type parameters its signature writes a slot
    /// over (`T in ?r`, `It(?i)`; `ir::sig::slot_over`), effect
    /// variables aside, in declaration order.
    /// [proj-root-slot] [rs-slot-root] Whether a slot of `f`'s is written
    /// right over its type variable `var`: a `T in ?r`, an `It(?i)`, or a
    /// struct's handed root over it.
    pub fn slot_over_var(&self, f: &FnDecl, var: &str) -> bool {
        salvo_core::ir::sig::slot_over(self.slotted.of_fn(f), var) || self.slotted.handed_vars(f).iter().any(|v| v == var)
    }

    pub fn slotted_vars<'a>(&'a self, f: &'a FnDecl) -> Vec<&'a str> {
        let sig = self.slotted.of_fn(f);
        let handed = self.slotted.handed_vars(f);
        f.type_params.iter().filter(|t| !t.effect && (salvo_core::ir::sig::slot_over(sig, &t.name) || handed.contains(&t.name))).map(|t| t.name.as_str()).collect()
    }

    /// The parameter a fn's result borrows from.
    pub fn lend_param(&self, f: &FnDecl) -> Option<usize> {
        if let Some(i) = f.borrows.first() {
            return Some(*i);
        }
        let mut names = Vec::new();
        decls::proj_sources(&f.ret, &mut names);
        if let Some(i) = names.first().and_then(|n| f.params.iter().position(|p| &p.local.0 == n)) {
            return Some(i);
        }
        // No source named: the first borrowed parameter.
        f.params.iter().enumerate().skip(f.effect_params).find(|(_, p)| p.mode != salvo_core::ir::PassMode::Moved && !is_copy_ty(&p.ty)).map(|(i, _)| i)
    }

    /// [rs-loc] An effect member whose result lends mutably from a
    /// parameter, on an interface rendered as a plain trait: it renders as
    /// its path face only, under its own name [rs-path].
    pub fn member_lends_mut(&self, iface: &InterfaceDecl, m: &salvo_core::ir::Member) -> bool {
        if iface.actor || self.platform_effects.contains_key(&self.key_of(&iface.id, &iface.name)) || m.send {
            return false;
        }
        salvo_core::ir::build::refs::has_ref(&m.ret) && self.member_lend_param(m).is_some()
    }

    /// The parameter (an index into the member's own) a lending member's
    /// result borrows from: the one `in …` names, else the first borrowed.
    pub fn member_lend_param(&self, m: &salvo_core::ir::Member) -> Option<usize> {
        let mut names = Vec::new();
        decls::proj_sources(&m.ret, &mut names);
        if let Some(i) = names.first().and_then(|n| m.params.iter().position(|p| &p.local.0 == n)) {
            return Some(i);
        }
        m.params.iter().position(|p| p.mode != salvo_core::ir::PassMode::Moved && !is_copy_ty(&p.ty) && !matches!(self.unalias(&p.ty).strip_quals(), Ty::Fn { .. }))
    }

    pub fn prefix(&self, m: &ModulePath) -> String {
        self.prefixes.get(m).cloned().unwrap_or_else(|| "crate::".to_string())
    }
}

/// One `use` per foreign item a module's text names, unambiguous and not
/// declared here.
fn host_imports(body: &str) -> String {
    let mut found: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let bytes = body.as_bytes();
    let mut i = 0;
    while let Some(at) = body[i..].find("crate::") {
        let start = i + at;
        i = start + 7;
        if start > 0 && (bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'_' || bytes[start - 1] == b':') {
            continue;
        }
        let rest = &body[i..];
        let end = rest.find(|c: char| !(c.is_alphanumeric() || c == '_' || c == ':')).unwrap_or(rest.len());
        let path = rest[..end].trim_end_matches(':');
        let parts: Vec<&str> = path.split("::").collect();
        if parts.len() != 2 {
            continue;
        }
        let (m, name) = (parts[0], parts[1]);
        if name.is_empty() || name.starts_with("__") || m.starts_with("__") || m.starts_with("platform_") || matches!(m, "free_unions" | "lent" | "scheduler" | "wire" | "seq" | "strings" | "index" | "trace" | "hosttime" | "hoststreams") {
            continue;
        }
        if !name.chars().next().is_some_and(|c| c.is_alphabetic()) {
            continue;
        }
        // [rs-union-enum] An enum's variant (`crate::Shape::Circle`) is no
        // item to import, and a name Rust's prelude holds (std's `Result`)
        // would shadow it in the host file that imports it.
        if m.starts_with(|c: char| c.is_uppercase()) || matches!(name, "Result" | "Option") {
            continue;
        }
        found.entry(name.to_string()).or_default().insert(m.to_string());
    }
    let declared = |n: &str| -> bool {
        ["fn", "struct", "trait", "enum", "type", "const"].iter().any(|k| body.contains(&format!("pub {k} {n}<")) || body.contains(&format!("pub {k} {n}(")) || body.contains(&format!("pub {k} {n} ")) || body.contains(&format!("pub {k} {n}:")))
            || body.contains(&format!("::{n};\n")) && body.contains(&format!("pub use crate::"))
    };
    let mut out = String::new();
    for (name, mods) in found {
        if mods.len() != 1 || declared(&name) {
            continue;
        }
        let m = mods.into_iter().next().unwrap();
        out.push_str(&format!("use crate::{m}::{name};\n"));
    }
    if !out.is_empty() {
        out.push('\n');
    }
    out
}

pub(crate) fn mentions_var(t: &Ty, v: &str) -> bool {
    match &*t.flat_view() {
        Ty::Var(x) | Ty::RootedVar { name: x, .. } => x == v,
        Ty::Named { name, args, .. } => (args.is_empty() && name == v) || args.iter().any(|a| mentions_var(a, v)),
        Ty::Qualified { base, .. } => mentions_var(base, v),
        Ty::Inst { view, .. } => view.parts().iter().any(|a| mentions_var(a, v)),
        Ty::Tuple(a) => a.iter().any(|x| mentions_var(x, v)),
        Ty::Array(e) => mentions_var(e, v),
        Ty::Fn { params, ret, .. } => params.iter().any(|x| mentions_var(x, v)) || mentions_var(ret, v),
        Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) => false,
        _ => false,
    }
}

/// [rs-proj-generic] `T in _`/`ref T` over a type variable, as a
/// container's element, is `T`: the instantiation carries the borrow —
/// except over a variable in `held`, which a source parameter of the fn
/// being rendered holds, so the borrow is the definition's.
pub(crate) fn strip_nested_var_proj_in(t: &Ty, nested: bool, generics: &HashSet<String>, held: &HashSet<String>) -> Ty {
    let strip_nested_var_proj = |t: &Ty, n: bool| strip_nested_var_proj_in(t, n, generics, held);
    match t {
        Ty::Qualified { quals, base } => {
            let b = strip_nested_var_proj(base, nested);
            let var = matches!(&b, Ty::Var(v) if !held.contains(v)) || matches!(&b, Ty::Named { name, args, .. } if args.is_empty() && generics.contains(name) && !held.contains(name));
            let q: Vec<salvo_core::types::Qual> = quals.iter().filter(|q| !(nested && var && salvo_core::types::is_proj_name(&q.name))).cloned().collect();
            b.qualify(q)
        }
        Ty::Named { .. } => t.map_args(|a| strip_nested_var_proj(a, true)),
        inst @ Ty::Inst { .. } => inst.rebuild_set(|x| strip_nested_var_proj(x, nested)).unwrap_or_else(|| inst.clone()),
        opt if opt.is_bare_option() => salvo_core::ir::unions::map_optional(opt, |x| strip_nested_var_proj(x, nested)).unwrap_or_else(|| opt.clone()),
        Ty::Tuple(a) => Ty::Tuple(a.iter().map(|x| strip_nested_var_proj(x, true)).collect()),
        Ty::Array(e) => Ty::Array(Box::new(strip_nested_var_proj(e, true))),
        other @ (Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. }) => other.clone(),
        other => other.clone(),
    }
}

/// `t` with `proj`/`ref` dropped over the variables in `vars`.
pub(crate) fn strip_plain_proj(t: &Ty, vars: &HashSet<String>) -> Ty {
    match t {
        Ty::Qualified { quals, base } => {
            let b = strip_plain_proj(base, vars);
            let plain = match &b {
                Ty::Var(v) | Ty::RootedVar { name: v, .. } => vars.contains(v),
                Ty::Named { name, args, .. } => args.is_empty() && vars.contains(name),
                Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) => false,
                _ => false,
            };
            let q: Vec<salvo_core::types::Qual> = quals.iter().filter(|q| !(plain && salvo_core::types::is_proj_name(&q.name))).cloned().collect();
            b.qualify(q)
        }
        Ty::Named { .. } => t.map_args(|a| strip_plain_proj(a, vars)),
        inst @ Ty::Inst { .. } => inst.rebuild_set(|x| strip_plain_proj(x, vars)).unwrap_or_else(|| inst.clone()),
        opt if opt.is_bare_option() => salvo_core::ir::unions::map_optional(opt, |x| strip_plain_proj(x, vars)).unwrap_or_else(|| opt.clone()),
        Ty::Tuple(a) => Ty::Tuple(a.iter().map(|x| strip_plain_proj(x, vars)).collect()),
        Ty::Array(e) => Ty::Array(Box::new(strip_plain_proj(e, vars))),
        other @ (Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. }) => other.clone(),
        other => other.clone(),
    }
}

thread_local! {
    /// [actor-monitor-handler] The plain effects of the program being emitted: an
    /// `Eff` of one is its handle, not a scheduler index.
    static PLAIN_EFFECTS: std::cell::RefCell<HashSet<String>> = std::cell::RefCell::new(HashSet::new());
}

/// [rs-str-borrow] Whether `t` is a read-only string, owned or borrowed:
/// one a borrow renders `&str`, so its owned copy is `.to_string()`, not
/// `.clone()` (which copies the reference).
pub(crate) fn is_str(t: &Ty) -> bool {
    matches!(t.strip_quals(), Ty::Named { name, args, .. } if name == "Str" && args.is_empty()) && !decls::ty_carries_mut(t)
}

/// Whether `t` is a string, `Mut` or not: a `String` when owned.
pub(crate) fn is_str_base(t: &Ty) -> bool {
    matches!(t.strip_quals(), Ty::Named { name, args, .. } if name == "Str" && args.is_empty())
}

pub(crate) fn is_copy_ty(t: &Ty) -> bool {
    match t.strip_quals() {
        // [copy-scalar-free] The Copy scalars, and a pool's index.
        Ty::Named { name, args, .. } if args.is_empty() => salvo_syntax::is_copy_scalar_name(name) || name == "Pool",
        // [runtime-handles] an actor's addr is a scheduler index.
        Ty::Named { name, args, .. } if name == "Eff" => !matches!(args.first().map(|a| a.strip_quals()), Some(Ty::Named { name: e, .. }) if PLAIN_EFFECTS.with(|p| p.borrow().contains(e))),
        Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => false,
        _ => false,
    }
}

/// Whether `t` carries a projection qualifier at its top level — either
/// flavour, `proj` or `ref` [proj-type] [proj-handle]. Most call sites ask
/// only "is this a borrow of a source?", for which both answer yes; the
/// handle-specific sites use [`is_ref`] instead.
pub(crate) fn is_proj(t: &Ty) -> bool {
    t.quals().iter().any(|q| salvo_core::types::is_proj_name(&q.name)) && !is_copy_ty(t)
}

/// Whether `t` is a **`ref` handle** at its top level — the container-named
/// projection that may be a mutable element handle when it also carries
/// `Mut` [proj-handle]. A plain `proj` is a read-only view's borrow and
/// never a handle; only `ref` is.
pub(crate) fn is_ref(t: &Ty) -> bool {
    t.quals().iter().any(|q| q.name == "ref") && !is_copy_ty(t)
}

/// [rs-opt-borrow] Whether `t` is a union of borrows: some value arm a
/// borrow (`Option<&T>`, `Free_AB<&A, B>`, `Option<&mut T>`).
pub(crate) fn is_borrowed_union(t: &Ty) -> bool {
    matches!(t.flat_union_form(), UnionForm::Arms(arms) if arms.iter().any(|a| is_proj(a) || is_lent(a)))
}

/// [rs-opt-borrow] A union with each non-`Copy`, owned value arm borrowed —
/// `proj` to read, `ref` (with the arm's `Mut`) to mutate.
pub(crate) fn borrowed_arms(t: &Ty, mutable: bool) -> Ty {
    let t = salvo_core::types::spread_union_quals(t);
    let UnionForm::Arms(arms) = t.flat_union_form() else { return t };
    let q = if mutable { "ref" } else { "proj" };
    Ty::anon_union(
        arms.iter()
            .map(|a| {
                if a.is_none_ty() || is_copy_ty(a) || is_proj(a) || is_lent(a) {
                    a.clone()
                } else if lends_var(a) {
                    // [rs-lent] A type variable's arm is its lent form.
                    lent_of(a, mutable)
                } else {
                    a.clone().qualify(vec![salvo_core::types::Qual::plain(q, Vec::new())])
                }
            })
            .collect(),
    )
}

/// [rs-lent] The backend's own qualifier on a kept parameter's type
/// variable: the value is held in its lent form, `crate::lent::Ref<'a, T>`
/// (`Mut<'a, T>` beside `Mut`), by value. Only this emitter writes it, on
/// the types it re-types parameters to (`Shared::kept_as`).
pub(crate) const LENT: &str = "lent";

/// [rs-lent] Whether `t` mentions a type variable (no concrete lent form).
pub(crate) fn has_type_var(t: &Ty) -> bool {
    salvo_core::types::mentions_var(t)
}

/// [rs-lent] Whether `t` is held in its lent form (`Ref<'a, T>`, `Mut<'a, T>`).
pub(crate) fn is_lent(t: &Ty) -> bool {
    t.quals().iter().any(|q| q.name == LENT)
}

/// [rs-lent] `t` (a bare type variable) held in its lent form, lent
/// mutably (`Mut<'a, T>`) when `mutable`.
pub(crate) fn lent_of(t: &Ty, mutable: bool) -> Ty {
    let mut q = vec![salvo_core::types::Qual::plain(LENT, Vec::new())];
    if mutable && !is_mut(t) {
        q.push(salvo_core::types::Qual::plain("Mut", Vec::new()));
    }
    t.clone().qualify(q)
}

/// [rs-lent] [rs-mut-arg-hoist] Whether a parameter (as `fn_params` types
/// it) lends its argument mutably: its mode says so, or it is re-typed to a
/// value of a mutable lent form (`Mut<'_, T>`, a union with one such arm or
/// a `&mut` arm), which `kept_as` passes `Moved`.
pub(crate) fn param_lends_mut(p: &salvo_core::ir::Param) -> bool {
    p.mode == salvo_core::ir::PassMode::LentMut
        || (is_lent(&p.ty) && is_mut(&p.ty))
        || (p.mode == salvo_core::ir::PassMode::Moved && is_borrowed_union(&p.ty) && p.ty.value_arms().into_iter().any(|x| is_mut_borrow(x) || (is_lent(x) && is_mut(x))))
}

/// [rs-opt-borrow] [rs-lent] Whether a union-of-borrows slot lends its
/// argument mutably: an arm is a `&mut` borrow or a lent form lent mutably
/// (`Mut<'_, T>`).
pub(crate) fn union_lends_mut(slot: &Ty) -> bool {
    matches!(slot.flat_union_form(), UnionForm::Arms(arms) if arms.iter().any(|x| (is_proj(x) && is_mut_borrow(x)) || (is_lent(x) && is_mut(x))))
}

/// [rs-lent] [rs-mut-arg-hoist] `param_lends_mut` where the parameter's
/// mode or its lent form says so: a concrete union of `&mut` borrows (which
/// the hoist has never counted) is left out.
pub(crate) fn lent_lends_mut(p: &salvo_core::ir::Param) -> bool {
    p.mode == salvo_core::ir::PassMode::LentMut || (lent::holds_lent(&p.ty) && param_lends_mut(p))
}

/// [rs-lent] Whether a parameter lends its argument read-only: its mode, or
/// a read-only lent form (a union of lent arms among them).
pub(crate) fn param_lends(p: &salvo_core::ir::Param) -> bool {
    p.mode == salvo_core::ir::PassMode::Lent || (lent::holds_lent(&p.ty) && !param_lends_mut(p))
}

/// [rs-lent] Whether a kept slot of type `t` takes the lent form: a bare
/// type variable (`Mut` allowed), nothing else written on it.
/// A compiler-made variable (`__E0_`, a rooted element) is a plain borrow.
pub(crate) fn lends_var(t: &Ty) -> bool {
    matches!(t.strip_quals(), Ty::Var(v) if !v.ends_with('_')) && t.quals().iter().all(|q| q.name == "Mut")
}

pub(crate) fn is_mut(t: &Ty) -> bool {
    t.quals().iter().any(|q| q.name == "Mut")
}

/// [rs-elem-mut] Whether a projection's element carries `Mut`, on the value
/// itself or on a value arm of an optional one: what may be written through.
pub(crate) fn elem_mut(t: &Ty) -> bool {
    is_mut(t) || salvo_core::types::spread_union_quals(t).value_arms().iter().any(|a| is_mut(a))
}

/// [proj-handle] Whether a borrow of `t` is a **mutable** borrow: `t`
/// carries `Mut` and is not a plain read-only `proj` (where the `Mut` only
/// rides along as part of the element type, rendered `&T`). A `ref` carrying
/// `Mut` is the mutable handle.
pub(crate) fn is_mut_borrow(t: &Ty) -> bool {
    is_mut(t) && (!is_proj(t) || is_ref(t))
}

/// One module's emitter.
pub(crate) struct ModuleEmitter<'a, 'p> {
    pub s: &'a mut Shared<'p>,
    pub module: &'a IrModule,
    pub out: String,
    pub f: body::FnState,
}

impl<'a, 'p> ModuleEmitter<'a, 'p> {
    fn new(s: &'a mut Shared<'p>, module: &'a IrModule) -> Self {
        ModuleEmitter { s, module, out: String::new(), f: body::FnState::default() }
    }

    pub fn error(&mut self, msg: Message) {
        self.s.errors.push(format!("{}: {}", self.module.file_name, salvo_syntax::messages::rendered(&msg)));
    }

    /// [backend-never-wrong] A refusal at the node it is about: `file:line:col`.
    pub fn error_at(&mut self, span: salvo_syntax::Span, msg: Message) {
        let at = match self.s.program.files.iter().position(|f| f.module == self.module.path) {
            Some(i) => {
                let (at, span) = salvo_core::origin::landing(&self.s.program.modules, i, span);
                let (line, col) = salvo_syntax::span::span_line_col(&self.s.program.files[at].content, span);
                format!("{}:{line}:{col}", self.module.file_name)
            }
            None => self.module.file_name.clone(),
        };
        self.s.errors.push(format!("{at}: {}", salvo_syntax::messages::rendered(&msg)));
    }

    fn module_with(mut self, keep: Option<&BTreeSet<String>>) -> String {
        // [decl-id] The closure holds keys: a declaration is kept by its id's.
        let symbols = self.s.symbols;
        let has = |keep: &BTreeSet<String>, id: &salvo_core::DeclId, name: &str| -> bool { keep.contains(symbols.key_of_id(*id).unwrap_or(name)) };
        let kept = |d: &Decl| -> bool {
            let Some(keep) = keep else { return true };
            match d {
                Decl::Struct(x) => has(keep, &x.id, &x.name),
                Decl::Union(x) => has(keep, &x.id, &x.name),
                Decl::Interface(x) => has(keep, &x.id, &x.name),
                Decl::Impl(h) => h.platform,
                Decl::Fn(_) | Decl::Static(_) | Decl::PlatformType(_) => false,
                // A message enum travels with its interface.
                Decl::Enum(e) => match &e.kind {
                    salvo_core::ir::EnumKind::Message { interface } => has(keep, interface, e.name.trim_start_matches("__Msg_")),
                    _ => false,
                },
            }
        };
        let mut body = String::new();
        for d in &self.module.decls {
            if !kept(d) {
                continue;
            }
            self.out.clear();
            self.decl(d);
            if !self.out.is_empty() {
                body.push_str(&self.out);
            }
        }
        // [rs-imports] The generated code names everything in full; these
        // `use`s are for the host files, which `use crate::<module>::*` and
        // name what the module's declarations mention unqualified.
        // [rs-path] The path enums of the handles into this module's types.
        if keep.is_none() {
            body.push_str(&self.path_enums());
            body.push_str(&self.proj_impls());
        }
        format!("{}{body}", host_imports(&body))
    }

    // ------------------------------------------------------------- names --

    /// The Rust path of a fn declaration.
    pub fn fn_path(&mut self, id: &DeclId) -> String {
        let name = self.fn_rust_name(id);
        format!("{}{name}", self.s.prefix(id.module()))
    }

    pub fn fn_rust_name(&self, id: &DeclId) -> String {
        match self.s.ast_fn(id) {
            Some(f) if id.kind() != salvo_core::DeclKind::QualifierFn => rs_ident(self.s.fn_names.get(f).unwrap_or(&f.name.name)),
            Some(f) => {
                let q = match self.s.decl_index.item_ast(&self.s.program.modules, *id) {
                    Some(salvo_syntax::ast::Item::Qualifier(q)) => match salvo_core::refine::of_base(&q.of, &q.generics) {
                        Some(subject) => format!("{}__{}", q.name.name.replace('.', "_"), subject.replace('.', "_")),
                        None => q.name.name.replace('.', "_"),
                    },
                    _ => String::new(),
                };
                rs_ident(&salvo_backend::names::generated(&format!("{q}_{}", f.name.name)))
            }
            None => rs_ident(&self.s.ir.ref_name(id)),
        }
    }

    /// [rs-union-enum] The path of arm `arm` (0-based) of the union `u`, of
    /// `n` runtime arms: its enum's variant when `u` is one (or a `Mut`-armed
    /// enum's lent form), the internal error otherwise.
    pub fn arm_path(&mut self, u: &Ty, n: usize, arm: usize) -> String {
        // [rs-union-recursive] A boxed arm is built and read only where its box is handled.
        if self.s.enums.boxed(u, arm) {
            let tag = self.s.enums.of_ty(u).and_then(|(key, _, _)| self.s.enums.tags(key).and_then(|t| t.get(arm)).map(|t| (key.to_string(), t.clone())));
            if let Some((key, tag)) = tag {
                self.error(messages::rs_union_recursive_not_yet(&salvo_core::typekey::plain(&key), &tag));
            }
        }
        self.arm_path_raw(u, n, arm)
    }

    /// [rs-union-recursive] [`Self::arm_path`] for a site that boxes and unboxes the arm's
    /// payload itself ([`Self::boxed_arm`]), or does not read it (`P(_)`).
    pub fn arm_path_raw(&mut self, u: &Ty, n: usize, arm: usize) -> String {
        if let Some((key, _, _)) = self.s.enums.of_ty(u) {
            if let Some(tag) = self.s.enums.tags(key).and_then(|t| t.get(arm)) {
                let (key, tag) = (key.to_string(), tag.clone());
                let path = self.type_path(&key);
                // [rs-union-enum] A generic enum handed to a generic
                // parameter (`Result::Ok(a)` into `to_str<T, E>`) has nothing
                // to infer its other arguments from: they are spelled.
                if std::mem::take(&mut self.f.spell_enum_args) {
                    let full = self.ty(u);
                    if let Some(args) = full.strip_prefix(&path).filter(|a| a.starts_with('<')) {
                        return format!("{path}::{args}::{}", rs_ident(&tag));
                    }
                }
                return format!("{path}::{}", rs_ident(&tag));
            }
        }
        self.positional_arm(u, n, arm)
    }

    /// [rs-union-recursive] Arm `arm` of `u` built from `inner`: boxed where the enum holds it so.
    /// [rs-trace-hidden-field] The `Err` of std's `Result` built here carries no trace.
    pub fn arm_built(&mut self, u: &Ty, n: usize, arm: usize, inner: &str) -> String {
        self.arm_built_from(u, n, arm, inner, false)
    }

    /// [rs-trace-hidden-field] Whether arm `arm` of `u` is the `Err` of std's `Result`, which holds
    /// the trace of a caught failure as its second field.
    pub fn traced_arm(&self, u: &Ty, arm: usize) -> bool {
        self.s.enums.of_ty(u).is_some_and(|(key, _, _)| key == salvo_syntax::known::RESULT_TYPE && self.s.enums.tags(key).and_then(|t| t.get(arm)).is_some_and(|t| t == "Err"))
    }

    /// [rs-trace-hidden-field] The pattern of arm `arm` of `u` over `inner`: a traced arm binds its
    /// trace as `__tr_` (`Err(__v_, __tr_)`), which [`Self::arm_built_from`] carries.
    pub fn arm_pat(&mut self, u: &Ty, n: usize, arm: usize, inner: &str) -> String {
        let path = self.arm_path(u, n, arm);
        if self.traced_arm(u, arm) { format!("{path}({inner}, __tr_)") } else { format!("{path}({inner})") }
    }

    /// [`Self::arm_pat`] with the trace not read (`Err(__v_, ..)`), for a test or a read of the payload.
    pub fn arm_pat_skip(&mut self, u: &Ty, n: usize, arm: usize, inner: &str) -> String {
        let path = self.arm_path(u, n, arm);
        if self.traced_arm(u, arm) { format!("{path}({inner}, ..)") } else { format!("{path}({inner})") }
    }

    /// [rs-trace-hidden-field] Arm `arm` of `u` built from `inner`; a traced arm carries `__tr_` when
    /// the pattern it was read with bound one (`carried`), and no trace otherwise.
    pub fn arm_built_from(&mut self, u: &Ty, n: usize, arm: usize, inner: &str, carried: bool) -> String {
        let path = self.arm_path_raw(u, n, arm);
        let inner = if self.s.enums.boxed(u, arm) { format!("Box::new({inner})") } else { inner.to_string() };
        if self.traced_arm(u, arm) {
            self.s.needs_trace = true;
            let trace = if carried { "__tr_.clone()" } else { "crate::trace::Trace::none()" };
            format!("{path}({inner}, {trace})")
        } else {
            format!("{path}({inner})")
        }
    }

    /// [rs-union-enum] The path of arm `arm` of a union that is positional by
    /// construction (a union of borrows, the lent form of a union): the
    /// variant of the lent enum of the `Mut`-armed enum it lends, or
    /// `a free-set enum::Uk`.
    pub fn positional_arm(&mut self, u: &Ty, n: usize, arm: usize) -> String {
        if let Some(key) = self.s.enums.lent_of(u).map(str::to_string) {
            if let Some(tag) = self.s.enums.tags(&key).filter(|t| t.len() == n).and_then(|t| t.get(arm)) {
                return format!("{}::{}", self.lent_enum_path(&key), rs_ident(tag));
            }
        }
        // [rs-free-enum] A union of borrows is its set's enum, generic over the arms.
        if let Some(key) = self.s.enums.free_arms_of(u).map(|(k, _)| k.to_string()) {
            if let Some(tag) = self.s.enums.tags(&key).filter(|t| t.len() == n).and_then(|t| t.get(arm)) {
                return format!("{}::{}", self.type_path(&key), rs_ident(tag));
            }
        }
        self.s.positional_union(n, arm)
    }

    /// [rs-union-enum] The path of the lent enum of `Mut`-armed enum `key`.
    pub fn lent_enum_path(&self, key: &str) -> String {
        format!("{}__Lent", self.type_path(key))
    }

    /// A type's Rust path by its symbol key.
    pub fn type_path(&self, key: &str) -> String {
        // [rs-free-enum] A free union's enum is declared in the shared module.
        if self.s.enums.is_free(key) {
            self.s.enums.use_free(key);
            return format!("crate::free_unions::{key}");
        }
        // [rs-union-enum] [rs-message-union] A message set's enum is its effect's, beside it.
        if let Some(effect) = salvo_core::union_model::message_union_effect(key) {
            return format!("{}__Message", self.type_path(effect));
        }
        let plain = salvo_core::typekey::plain(key);
        // [tag-unit-name] A payload-less tag's struct is named by its union.
        if let (Some(m), Some(name)) = (self.s.symbols.key_modules.get(key), salvo_backend::names::unit_tag_struct(self.s.symbols, key)) {
            return format!("{}{name}", self.s.prefix(m));
        }
        match self.s.symbols.key_modules.get(key) {
            Some(m) => format!("{}{}", self.s.prefix(m), rs_ident(plain)),
            // [actor-msg] A generated enum is keyed by its module.
            None => match self.s.generated_enum(key).map(|(_, m)| m).or_else(|| self.s.generated_impl(key).map(|(_, m)| m)) {
                Some(m) => format!("{}{}", self.s.prefix(&m), rs_ident(plain)),
                None => rs_ident(plain),
            },
        }
    }
}

/// [option] Whether `t` is an optional whose payload is the `None` value itself (`None?`, the IR's
/// `None | None`): Rust spells it `Option<()>`, and its `Some None` is `Some(())`.
pub(crate) fn unit_payload(t: &Ty) -> bool {
    matches!(t.strip_quals().flat_union_form(), UnionForm::Arms(arms) if arms.len() >= 2 && arms.iter().all(Ty::is_none_ty))
}

/// [option] An optional's payload, in the IR's shapes: the one value arm beside `None`, or the
/// `None` value itself for a `None?` (`None | None`).
pub(crate) fn option_payload(t: &Ty) -> Option<&Ty> {
    let UnionForm::Arms(arms) = t.strip_quals().flat_union_form() else { return None };
    if !arms.iter().any(Ty::is_none_ty) {
        return None;
    }
    let values: Vec<&Ty> = arms.iter().filter(|a| !a.is_none_ty()).collect();
    match values.as_slice() {
        [one] => Some(one),
        [] if arms.len() >= 2 => arms.iter().find(|a| a.is_none_ty()),
        _ => None,
    }
}

/// [option] [rs-option-nested] The payload of a nested optional (`Int??`, `None?`): one that may be `None` itself.
pub(crate) fn nested_payload(t: &Ty) -> Option<&Ty> {
    option_payload(t).filter(|p| p.is_none_ty() || option_payload(p).is_some())
}

#[cfg(test)]
mod positional_union_tests {
    use super::*;

    /// [rs-union-positional] A union with no enum is recorded once as the internal error and
    /// spelled as a path that cannot compile, so the program yields no output.
    #[test]
    fn a_union_with_no_enum_is_an_internal_error_once() {
        let mut errors = Vec::new();
        assert_eq!(note_positional_union(&mut errors, 2, 0), "crate::__positional_union_::U1");
        assert_eq!(note_positional_union(&mut errors, 2, 1), "crate::__positional_union_::U2");
        assert_eq!(errors.len(), 1);
        assert!(errors[0].contains("without an enum of its own"), "{}", errors[0]);
        note_positional_union(&mut errors, 3, 0);
        assert_eq!(errors.len(), 2);
    }
}
