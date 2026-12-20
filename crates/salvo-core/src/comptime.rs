//! [comptime-instantiate] The comptime expansion: every `by` site stamps a
//! `compfn` at a concrete type, and every comptime construct in the copy is
//! unrolled, selected or refused, leaving an ordinary fn with an ordinary body
//! (user decisions 2026-09-28, the comptime rounds; COMPLETED.md's log).
//!
//! Runs between the interfaces and the bodies (the pipeline record C4 B), over
//! the whole source set, because a `by auto` in any file reads
//! `std.core.auto`'s compfns and the target type's declaration as written.
//! Heads are compile-time expressions, evaluated here [comptime-eval]. What it
//! leaves behind:
//!
//! - one stamped fn per (`by` site, group member), declared on the target type
//!   [fn-attached] and pushed into the target's module — the checker's
//!   [group-obligation] check finds it like a hand-written fulfilment;
//! - the body of every `fn … by X` declaration, in place;
//! - [comptime-call] one hidden fn per (template, type) a comptime call
//!   `[name(…)]` in a stamped body reached, in the stamping file;
//! - the body of every **concrete** compfn (no bound), expanded in place;
//! - no generic compfn at all: they are removed, since nothing downstream
//!   could type `T.fields`.
//!
//! Origins [node-origin]: every node of a stamped body keeps the span it has in the
//! template, and carries a fresh **expansion** id (`Span::expn`), one per
//! unrolled copy, so the checker's span-keyed side tables never see two copies
//! as one node. The `Stamp` on the fn records each expansion (what it is a copy
//! of, the field or arm it was for), and a diagnostic inside one renders through
//! that chain (`crate::origin::render`): at the field or arm the copy was for,
//! prefixed with what was being stamped.

use std::collections::HashMap;

use salvo_syntax::ast::*;
use salvo_syntax::visit_mut::{self, MutVisitor};
use salvo_syntax::diag::IntoMessage;
use salvo_syntax::known;
use salvo_syntax::messages;
use salvo_syntax::{Diagnostic, Span};

use crate::source::{ModulePath, SourceFile};

/// [comptime-fields] A hover the expansion recorded inside a `comptime fn`
/// body: the compile-time type of a comptime name at its written span. The
/// body itself is never checked (it has no meaning until stamped), so this is
/// the one source of hover text for `T`, a binder, or a projection.
#[derive(Clone, Debug)]
pub struct CompHover {
    pub file: usize,
    pub span: Span,
    /// Markdown: a code line with the name and its `std.core.comptime` type, then
    /// a sentence.
    pub text: String,
    /// [doc-module] The module a `by` site took its comptime fn from, when
    /// the hover is a `by` site: the language server appends that module's
    /// own documentation, since `by @auto` names the module as much as
    /// `size@list` does.
    pub module: Option<ModulePath>,
    /// The `std.core.comptime` struct and member whose declaration documents
    /// the name hovered (`("Field", "kind")`; an empty member is the struct
    /// itself): the language server shows that doc rather than `text`'s note,
    /// so the hover cannot drift from the declaration [lsp-comptime-help].
    pub doc_of: Option<(String, String)>,
}

/// [lsp-completion] [when-exhaustive] The arms a comptime `[when …]` has yet
/// to cover, at its written span: kind words for `[when x.type.kind]`, quoted names
/// for `[when f.name]`, the uncovered types for `[when f.type]` — what the
/// language server offers as the arms still to write. Empty when it covers
/// its range. Only where the range is known where the fn is written: an
/// expanded-in-place fn, and any `[when x.type.kind]`.
#[derive(Clone, Debug)]
pub struct CompWhenArms {
    pub file: usize,
    pub span: Span,
    /// What follows `is` in each missing arm.
    pub missing: Vec<String>,
    /// A `[when f.type]`: `is *` covers the rest, so it is offered too.
    pub types: bool,
    /// The written arms' bodies: a position inside one is not between arms.
    /// (The language server cannot read them off the program, whose comptime
    /// fns are expanded by then.)
    pub bodies: Vec<Span>,
}

pub struct ComptimeOutput {
    pub diagnostics: Vec<(usize, Diagnostic)>,
    pub hovers: Vec<CompHover>,
    pub when_arms: Vec<CompWhenArms>,
    /// [comptime-instantiate] [decl-id] The interfaces the stamping read
    /// (the pipeline record C4 B), with the modules it changed the declarations of:
    /// what the stamped program's resolution views again.
    pub interfaces: crate::resolve::Interfaces,
    /// [test-kind] The tests comptime expanded: file, run fn name, and the
    /// runtime its kind runs on.
    pub tests: Vec<(usize, String, String)>,
}

/// [comptime-instantiate] What the world keeps of its own: every comptime fn
/// as the files declared it, since stamping removes the generic ones, and
/// each template's site names. Everything else it looks up in the program's
/// interfaces (`resolve::Interfaces`), over the declarations as written.
#[derive(Default)]
struct Tables {
    compfns: Vec<CompFnDecl>,
    /// [test-kind] The test kinds: comptime fns whose first parameter is a
    /// `Test`.
    kinds: Vec<CompFnDecl>,
    /// [comptime-hygiene] Each template's site names (`Stamp::site_names`),
    /// by its file and its name's start.
    site_names: HashMap<(usize, u32), Vec<String>>,
}

/// [test-kind] Whether `f` is a **test kind**: a `comptime fn` whose first
/// parameter is a `Test`, stamped at a `test` block rather than at a type.
pub(crate) fn is_test_kind(f: &FnDecl) -> bool {
    f.compfn.as_ref().is_some_and(|c| c.bound.is_none())
        && f.params.first().is_some_and(|p| matches!(&p.ty, Type::Named { qualifiers, base } if qualifiers.is_empty() && base.name.name == "Test"))
}

/// [lsp-warm-std] Whether the per-file stamping has anything to do in a
/// module: a comptime fn, a `fn … by`, or a `by` clause. One that has none is
/// left exactly as it is, so it is not even made mutable (a shared module
/// stays shared).
pub(crate) fn stamps_anything(module: &Module) -> bool {
    module.items.iter().any(|item| match item {
        Item::Fn(f) => f.compfn.is_some() || f.by.is_some(),
        // [test-kind] A test block is stamped from its kind.
        Item::Test(_) => true,
        Item::Struct(s) => s.obligations.iter().any(|o| o.by.is_some()),
        Item::Type(t) => t.obligations.iter().any(|o| o.by.is_some()),
        _ => false,
    })
}

/// Runs the expansion. `modules` is aligned with `files`.
pub fn expand_comptime<M: crate::expand::ModuleSlot>(files: &[SourceFile], modules: &mut [M]) -> ComptimeOutput {
    run(files, modules, &[], &[]).0
}

/// [lsp-scope-cache] [`expand_comptime`] with the scopes of some files
/// `given` (by id, as an earlier analysis built them): those are not built.
pub fn expand_comptime_given<M: crate::expand::ModuleSlot>(files: &[SourceFile], modules: &mut [M], given: &[Option<crate::resolve::GivenScope>]) -> ComptimeOutput {
    run(files, modules, given, &[]).0
}

/// [lsp-expand-cache] [`expand_comptime_given`] keeping each stamped file's
/// result in `cache`: a file whose stamping can read nothing new since the
/// last expansion (`ExpandCache::plan`) takes its last stamped module and
/// what stamping it reported, and is not stamped again.
pub fn expand_comptime_cached(
    files: &[SourceFile],
    modules: &mut [std::sync::Arc<Module>],
    given: &[Option<crate::resolve::GivenScope>],
    cache: &mut crate::check_cache::ExpandCache,
    record: bool,
) -> ComptimeOutput {
    let reuse = cache.plan(files, modules);
    let pre: Vec<std::sync::Arc<Module>> = modules.to_vec();
    let (out, fresh) = run(files, modules, given, &reuse);
    if record {
        cache.record(files, &pre, modules, reuse, fresh, &out.interfaces.scope_ids);
    }
    out
}

/// [lsp-expand-cache] What stamping one file made and reported.
#[derive(Clone)]
pub struct StampedFile {
    pub module: std::sync::Arc<Module>,
    pub diagnostics: Vec<Diagnostic>,
    pub hovers: Vec<CompHover>,
    pub when_arms: Vec<CompWhenArms>,
    /// Whether stamping changed the module's declarations.
    pub changed: bool,
}

/// What `run` stamped of one file, but its module (set in place).
pub(crate) type FreshStamp = (usize, Vec<Diagnostic>, Vec<CompHover>, Vec<CompWhenArms>, bool);

fn run<M: crate::expand::ModuleSlot>(
    files: &[SourceFile],
    modules: &mut [M],
    given: &[Option<crate::resolve::GivenScope>],
    reuse: &[Option<StampedFile>],
) -> (ComptimeOutput, Vec<FreshStamp>) {
    let mut out = Vec::new();
    let mut hovers: Vec<CompHover> = Vec::new();
    let mut when_arms: Vec<CompWhenArms> = Vec::new();
    let mut tests_out: Vec<(usize, String, String)> = Vec::new();

    let mut tables = Tables::default();
    for idx in 0..files.len() {
        let (file, module) = (&files[idx], modules[idx].borrow());
        for item in &module.items {
            match item {
                Item::Fn(f) if f.compfn.as_ref().is_some_and(|c| c.bound.is_some()) => {
                    // [when-exhaustive] A subject `[when]` over the bound
                    // parameter's range is refused at the template; the
                    // template still answers its `by` sites, with a body that
                    // says nothing more, so the one mistake is one diagnostic.
                    let refused = unchecked_subject_whens(f);
                    let mut decl = f.clone();
                    if !refused.is_empty() {
                        out.extend(refused.into_iter().map(|d| (idx, d)));
                        let compfn = decl.compfn.take();
                        fallback_body(&mut decl);
                        decl.compfn = compfn;
                    }
                    tables.compfns.push(CompFnDecl {
                        module: file.module.clone(),
                        file: idx,
                        decl,
                    });
                }
                // [test-kind] A test kind.
                Item::Fn(f) if is_test_kind(f) => {
                    tables.kinds.push(CompFnDecl { module: file.module.clone(), file: idx, decl: f.clone() });
                }
                _ => {}
            }
        }
    }
    // [comptime-instantiate] [decl-id] The program's interfaces, over the
    // declarations as written: what every name the stamping reads means
    // (the pipeline record C4 B). The stamped program's resolution views them again.
    let t = crate::timing::phase("  expand: comptime interfaces");
    let mut interfaces = crate::resolve::interfaces(files, &*modules, given);
    drop(t);
    let pre: Vec<&Module> = modules.iter().map(|m| m.borrow()).collect();
    let decls = interfaces.decls.clone();
    // [comptime-hygiene] Each comptime fn's written names, once, where it is
    // written: a template says which place each fn name it can see means, and
    // the bare ones it cannot see are the site's — by template, its file and
    // its name's start.
    for idx in 0..files.len() {
        // What a file can call, for its templates: only a file holding one
        // needs it (building it for every file was most of an expansion).
        if !pre[idx].items.iter().any(|i| matches!(i, Item::Fn(f) if f.compfn.is_some())) {
            continue;
        }
        let names = callables(&interfaces.scope_ids[idx], &decls, &pre);
        for item in &pre[idx].items {
            if let Item::Fn(f) = item {
                if let Some(cf) = &f.compfn {
                    let (diags, site) = template_names(f, &names, cf.bound.is_some() || is_test_kind(f));
                    out.extend(diags.into_iter().map(|d| (idx, d)));
                    tables.site_names.insert((idx, f.name.span.start), site);
                }
            }
        }
    }

    let _stamp = crate::timing::phase("  expand: comptime stamps");
    let tag_files: HashMap<u32, usize> = pre
        .iter()
        .enumerate()
        .map(|(i, m)| (m.file_tag, i))
        .filter(|(tag, _)| *tag != salvo_syntax::span::NO_FILE)
        .collect();
    let world = World {
        scopes: &interfaces.scope_ids,
        decls: &decls,
        pre: &pre,
        tag_files,
        here: std::cell::Cell::new(0),
        tables,
        own: std::cell::RefCell::new(ModulePath(Vec::new())),
        module_paths: files.iter().map(|f| f.module.clone()).collect(),
        lines: files
            .iter()
            .map(|f| {
                let mut starts = vec![0u32];
                starts.extend(f.content.char_indices().filter(|&(_, c)| c == '\n').map(|(i, _)| i as u32 + 1));
                (f.name.clone(), starts)
            })
            .collect(),
        hidden: Default::default(),
    };

    // [decl-id] Each file is stamped into a copy of its module, which takes
    // the module's place once every file is stamped: until then the world
    // reads the declarations as written.
    let mut stamped: Vec<(usize, Module)> = Vec::new();
    let mut kept: Vec<(usize, std::sync::Arc<Module>)> = Vec::new();
    let mut fresh: Vec<FreshStamp> = Vec::new();
    for file_idx in 0..files.len() {
        if !stamps_anything(pre[file_idx]) {
            continue;
        }
        let file = &files[file_idx];
        // [lsp-expand-cache] What stamping this file made last time stands.
        if let Some(Some(r)) = reuse.get(file_idx) {
            out.extend(r.diagnostics.iter().cloned().map(|d| (file_idx, d)));
            hovers.extend(r.hovers.iter().cloned().map(|h| CompHover { file: file_idx, ..h }));
            when_arms.extend(r.when_arms.iter().cloned().map(|w| CompWhenArms { file: file_idx, ..w }));
            if r.changed {
                interfaces.changed.insert(file.module.clone());
            }
            kept.push((file_idx, r.module.clone()));
            continue;
        }
        let (hovers_before, arms_before) = (hovers.len(), when_arms.len());
        let mut copy: Module = pre[file_idx].clone();
        let module = &mut copy;
        *world.own.borrow_mut() = file.module.clone();
        world.here.set(file_idx);
        *world.hidden.borrow_mut() = HiddenFns::default();
        let mut diags: Vec<Diagnostic> = Vec::new();
        // [node-origin] The file's expansion ids: 0 is written code.
        let mut next_expn: u32 = 1;
        let mut generated: Vec<Item> = Vec::new();

        // [comptime-fields] Hovers over every comptime fn body, at the written
        // spans, before the bodies are consumed by stamping. The same walk
        // collects the type names an expanded-in-place fn names directly
        // [comptime-root-visible].
        let mut roots_by_fn: HashMap<u32, Vec<Ident>> = HashMap::new();
        for item in &module.items {
            let Item::Fn(f) = item else { continue };
            let Some(cf) = &f.compfn else { continue };
            // The declaration's own name: the checker never sees a generic
            // comptime fn, so this is its one hover.
            hovers.push(CompHover {
                file: file_idx,
                span: f.name.span,
                text: compfn_hover_text(f, &file.module, None),
                module: None,
                doc_of: None,
            });
            let mut rec = HoverRecorder {
                file: file_idx,
                bound: cf.bound.as_ref().map(|(k, id)| (id.name.clone(), *k)),
                binders: Vec::new(),
                roots: Vec::new(),
                out: &mut hovers,
                when_arms: &mut when_arms,
            };
            rec.fn_decl(f);
            if cf.bound.is_none() {
                roots_by_fn.insert(f.name.span.start, std::mem::take(&mut rec.roots));
            }
        }

        // [obligation-by] Clause sites: structs and type declarations.
        for item in &module.items {
            let (name, exported, obligations) = match item {
                Item::Struct(s) => (&s.name, s.exported, &s.obligations),
                Item::Type(t) => (&t.name, t.exported, &t.obligations),
                _ => continue,
            };
            for ob in obligations {
                let Some(by) = &ob.by else { continue };
                // [type-identity] The group the clause's file means.
                let Some(group) = world.group_named(ob.group.name.name.as_str(), ob.group.name.span) else {
                    // The checker reports the unknown group at the clause.
                    continue;
                };
                // [type-identity] The target is the declaration the clause is
                // written on, not whatever its name finds program-wide.
                let Some(target) = World::target_of_item(item) else { continue };
                // [union-derive] A union with a row holds a free union whose members only an
                // instance knows: its functions are stamped at an instance, `fn eq(a: U<Int, A |
                // B>, b: U<Int, A | B>) -> Bool by eq@auto`, never once for every instance.
                if let Item::Type(t) = item {
                    if let Some(row) = &t.row {
                        diags.push(Diagnostic::error(messages::union_derive_row_clause(&name.name, &row.name, &by.text()), by.span));
                        continue;
                    }
                }
                if !ob
                    .group
                    .args
                    .iter()
                    .all(|a| matches!(a, Type::Named { base, .. } if base.name.name == "self"))
                {
                    diags.push(Diagnostic::error(
                        messages::obligation_by_group_arg_not_self(&ob.group.name.name, &by.text()),
                        ob.group.span,
                    ));
                    continue;
                }
                let mut members: Vec<&FnDecl> = group.fns.iter().collect();
                // Two groups asking for the same member ask for one
                // declaration: `Eq<self> by auto` beside `Hashed<self> by
                // auto` is one `eq`.
                members.retain(|m| {
                    !generated.iter().any(|g| matches!(g, Item::Fn(f)
                        if f.name.name == format!("{}.{}", name.name, m.name.name)
                            && f.stamped.as_ref().is_some_and(|s| s.at_type == name.name)))
                });
                let mut site_hover: Vec<String> = Vec::new();
                let mut site_module: Option<ModulePath> = None;
                for member in members {
                    let Some((template, module, template_file)) =
                        world.pick_with_module(&member.name.name, by, target.kind, &mut diags)
                    else {
                        continue;
                    };
                    site_hover.push(compfn_hover_text(&template, &module, Some(&name.name)));
                    site_module = Some(module);
                    // [obligation-by] [fn-by] The clause is one `fn … by X` per
                    // member (user decision 2026-10-14): the member's
                    // signature with `self` substituted is the declaration,
                    // and the stamp fills its body exactly as it fills a
                    // written one.
                    let stamp = Stamper::new(&world, &target, &template, by, &mut next_expn).at(template_file);
                    let mut f = match stamp.member_decl(group, member) {
                        Ok(f) => f,
                        Err(errs) => {
                            diags.extend(errs);
                            continue;
                        }
                    };
                    f.exported = exported;
                    let stamp = Stamper::new(&world, &target, &template, by, &mut next_expn).at(template_file);
                    match stamp.stamp_into(&mut f, Declared::Member { group: &group.name.name }) {
                        Ok(()) => {
                            if let Some(s) = &mut f.stamped {
                                s.template_file = template_file;
                                s.site_names = world.site_names_of(template_file, &template);
                            }
                            f.name.name = format!("{}.{}", name.name, f.name.name);
                            generated.push(Item::Fn(f));
                        }
                        // One mistake, one diagnostic: the member is still
                        // declared, with a body that says nothing more, so
                        // the clause is not also reported unfulfilled
                        // [obligation-by] — as a written declaration keeps
                        // its signature.
                        Err(errs) => {
                            diags.extend(errs);
                            fallback_body(&mut f);
                            f.name.name = format!("{}.{}", name.name, f.name.name);
                            generated.push(Item::Fn(f));
                        }
                    }
                }
                if !site_hover.is_empty() {
                    hovers.push(CompHover {
                        file: file_idx,
                        span: by.span,
                        text: site_hover.join("\n\n---\n\n"),
                        module: site_module,
                        doc_of: None,
                    });
                }
            }
        }

        // [fn-by] Declaration sites, and expanded-in-place compfns.
        for item in &mut module.items {
            let Item::Fn(f) = item else { continue };
            if let Some(by) = f.by.clone() {
                // [fn-by] The type stamped at is where the template's bound
                // parameter stands in its signature, matched against the
                // declaration's (user decision 2026-11-05): `fn gen() ->
                // Gen<Point> by random` against `comptime fn gen<T is
                // Struct>() -> Gen<T>` stamps at `Point`. A template with
                // the parameter first gives the first parameter's type, the
                // rule until then; that rule stays the fallback.
                let unified: Option<Type> = [CompKind::Struct, CompKind::Union, CompKind::Tuple].into_iter().find_map(|kind| {
                    let mut scratch = Vec::new();
                    let (tmpl, _, _) = world.pick_with_module(&f.name.name, &by, kind, &mut scratch)?;
                    let bound = tmpl.compfn.as_ref()?.bound.as_ref()?.1.name.clone();
                    // [comptime-generic] The declaration's implicits are its
                    // own, not the template's: the match is over the rest.
                    let (tps, fps) = (explicit_params(&tmpl.params), explicit_params(&f.params));
                    if tps.len() != fps.len() {
                        return None;
                    }
                    let found = tps
                        .iter()
                        .zip(&fps)
                        .find_map(|(a, b)| bound_match(&a.ty, &b.ty, &bound))
                        .or_else(|| match (&tmpl.return_type, &f.return_type) {
                            (Some(a), Some(b)) => bound_match(a, b, &bound),
                            _ => None,
                        })?;
                    let t = world.target_of_type(&found)?;
                    (t.kind == kind).then_some(found)
                });
                let target_ty: Type = match (unified, f.params.iter().find(|p| !p.implicit)) {
                    (Some(t), _) => t,
                    (None, Some(first)) => first.ty.clone(),
                    (None, None) => {
                        diags.push(Diagnostic::error(
                            messages::fn_by_no_param(&f.name.name),
                            by.span,
                        ));
                        fallback_body(f);
                        continue;
                    }
                };
                let first = &target_ty;
                // [actor-message] `fn key(m: Message<Inventory>) … by shard`:
                // a protocol's messages are a union target.
                let message_target = world.message_arms(first).map(|_| Target {
                    name: first.to_string(),
                    kind: CompKind::Union,
                    ty: first.clone(),
                    generics: Vec::new(),
                    canbe: Vec::new(),
                });
                // [comptime-tuple] A written tuple type is a target by itself,
                // and so is a written union [comptime-union-anonymous].
                let Some(target_name) = named_base(first)
                    .or_else(|| matches!(first, Type::Tuple { .. } | Type::Union { .. } | Type::Nullable { .. }).then(|| first.to_string()))
                else {
                    diags.push(Diagnostic::error(
                        messages::fn_by_first_param_not_target(&f.name.name),
                        first.span(),
                    ));
                    fallback_body(f);
                    continue;
                };
                let Some(target) = message_target.or_else(|| world.target_of_type(first)) else {
                    diags.push(Diagnostic::error(
                        if world.opaque_here(&target_name, first.span()) {
                            messages::fn_by_opaque_target(&f.name.name, &target_name)
                        } else {
                            messages::fn_by_target_not_struct_or_union(&f.name.name, &target_name)
                        },
                        first.span(),
                    ));
                    fallback_body(f);
                    continue;
                };
                // [comptime-generic] A written declaration carries its own
                // generics (user decision 2026-11-09): at a written tuple
                // type (`fn f<A, B>(t: (A, B), ?f: (A) -> Str, ?f: (B) -> Str)
                // … by f`) or a struct applied to written arguments
                // (`Wrapper<A>`), the target is the type as written, its type
                // parameters are the declaration's that it mentions — opaque
                // in the copies, kind `Generic` — and what a copy calls at one
                // is the declaration's implicit, resolved as in any generic
                // fn. A generic `type` (a union, or an alias of a tuple) has
                // no instance its arms are read at, and stays refused below.
                let mut target = target;
                let carried = match first {
                    Type::Tuple { .. } => target.kind == CompKind::Tuple,
                    Type::Named { base, .. } => {
                        (target.kind == CompKind::Struct && !target.generics.is_empty() && base.args.len() == target.generics.len())
                            // [union-derive] A generic union at a written instance: its arms are read
                            // at the instance's arguments, a row arm split by member.
                            || (target.kind == CompKind::Union && !target.generics.is_empty() && !base.args.is_empty())
                    }
                    _ => false,
                };
                if carried {
                    let mut named = Vec::new();
                    collect_type_names(first, &mut named);
                    target.ty = first.clone();
                    target.generics = f.generics.iter().filter(|g| named.iter().any(|n| n.name == g.name)).map(|g| g.name.clone()).collect();
                }
                // [comptime-union-anonymous] A union written out over the
                // declaration's own type parameters: not yet.
                if target.anonymous() {
                    let mut named = Vec::new();
                    collect_type_names(first, &mut named);
                    if let Some(g) = f.generics.iter().find(|g| named.iter().any(|n| n.name == g.name)) {
                        diags.push(Diagnostic::error(messages::fn_by_generic_union(&f.name.name, &target.name, &g.name), first.span()));
                        fallback_body(f);
                        continue;
                    }
                }
                let Some((template, module, template_file)) = world.pick_with_module(&f.name.name, &by, target.kind, &mut diags) else {
                    fallback_body(f);
                    continue;
                };
                hovers.push(CompHover {
                    file: file_idx,
                    span: by.span,
                    text: compfn_hover_text(&template, &module, Some(&target.name)),
                    module: Some(module.clone()),
                    doc_of: None,
                });
                let stamper = Stamper::new(&world, &target, &template, &by, &mut next_expn).at(template_file);
                // [comptime-generic] A generic `type` target: not yet. (A
                // generic struct named without its arguments is refused as a
                // clause's member of no group is.)
                let refused = match (carried, target.kind) {
                    (true, _) => None,
                    (false, CompKind::Struct) => stamper.generic_refused(by.span),
                    (false, _) => (!target.generics.is_empty()).then(|| {
                        Diagnostic::error(messages::comptime_generic_generic_type_target(&target.name, &template.name.name), by.span)
                    }),
                };
                if let Some(d) = refused {
                    diags.push(d);
                    fallback_body(f);
                    continue;
                }
                match stamper.stamp_into(f, Declared::Written) {
                    Ok(()) => {
                        if let Some(s) = &mut f.stamped {
                            s.template_file = template_file;
                            s.site_names = world.site_names_of(template_file, &template);
                        }
                    }
                    Err(errs) => {
                        diags.extend(errs);
                        fallback_body(f);
                    }
                }
            } else if f.compfn.as_ref().is_some_and(|c| c.bound.is_none()) && !f.intrinsic && !is_test_kind(f) {
                // [comptime-bound] An expanded-in-place compfn is its own
                // instantiation: expanded once, here, and an ordinary
                // (callable) fn from then on. The roots it names are looked
                // up directly.
                let site = f.compfn.as_ref().map(|c| c.span).unwrap_or(f.span);
                let mut ex = Expander::new(&world, None, site, &mut next_expn);
                ex.params = f.params.clone();
                ex.in_place = true;
                ex.fn_name = Some(f.name.name.clone());
                ex.fn_generics = f.generics.iter().map(|g| g.name.clone()).collect();
                let mut body = f.body.take();
                if let Some(b) = &mut body {
                    ex.expand_block(b);
                }
                // [lsp-completion] One record per written `[when]`: the copies'
                // uncovered arms, merged in order.
                for (span, missing, types, bodies) in std::mem::take(&mut ex.when_arms) {
                    match when_arms.iter_mut().find(|w| w.file == file_idx && w.span == span) {
                        Some(w) => {
                            for m in missing {
                                if !w.missing.contains(&m) {
                                    w.missing.push(m);
                                }
                            }
                        }
                        None => when_arms.push(CompWhenArms { file: file_idx, span, missing, types, bodies }),
                    }
                }
                let (expansions, scopes, mut errs) = ex.finish();
                // Warnings ride along; only an error drops the expansion.
                diags.extend(errs.iter().filter(|d| !d.is_error()).cloned());
                errs.retain(|d| d.is_error());
                // [comptime-root-visible] Only names the expansion read as a
                // declared type are roots; the checker requires each visible.
                let roots: Vec<Ident> = roots_by_fn
                    .remove(&f.name.span.start)
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|r| world.declares_type(&r.name, r.span))
                    .collect();
                if errs.is_empty() {
                    f.body = body;
                    f.stamped = Some(Stamp {
                        compfn: f.name.name.clone(),
                        from: "this declaration".to_string(),
                        at_type: first_param_type_text(f),
                        site,
                        expansions,
                        roots,
                        template_file: None,
                        site_names: Vec::new(),
                        scopes,
                    });
                } else {
                    diags.extend(errs);
                    fallback_body(f);
                }
                f.compfn = None;
            }
        }

        // [test-kind] Test blocks: each becomes its body fn and its run fn,
        // stamped from its kind; the blocks leave the program below.
        let mangled = file.module.0.join("_");
        let mut test_n = 0usize;
        let blocks: Vec<TestDecl> = module.items.iter().filter_map(|i| if let Item::Test(t) = i { Some(t.clone()) } else { None }).collect();
        for t in blocks {
            let fn_name = salvo_syntax::desugar::test_fn_name(&mangled, test_n);
            test_n += 1;
            match stamp_test(&world, &t, &fn_name, &mut next_expn, file_idx, &file.module) {
                Ok((items, runtime)) => {
                    generated.extend(items);
                    tests_out.push((file_idx, fn_name, runtime));
                }
                Err(errs) => diags.extend(errs),
            }
        }

        // [comptime-call] The hidden fns the file's comptime calls stamped.
        generated.extend(std::mem::take(&mut world.hidden.borrow_mut().fns).into_iter().map(Item::Fn));

        // Generic compfns leave the program: nothing downstream could type
        // them, and every use of one has been stamped above. So do the
        // compile-time intrinsics [comptime-eval-fns]: heads, which call
        // them, are gone.
        let before = module.items.len();
        let leaves = |item: &Item| matches!(item, Item::Test(_)) || matches!(item, Item::Fn(f) if f.compfn.as_ref().is_some_and(|c| c.bound.is_some()) || (f.compfn.is_some() && f.intrinsic) || is_test_kind(f));
        // [fmt-comments] Their comments leave with them.
        let gone: Vec<salvo_syntax::Span> = module.items.iter().filter(|i| leaves(i)).map(Item::span).collect();
        for span in gone {
            module.trivia.forget_comments_in(span);
        }
        module.items.retain(|item| !leaves(item));
        // [decl-id] A module that gained or lost a declaration: a scope that
        // took it in is built again over the stamped program, the rest are
        // viewed (`resolve::resolve`).
        let changed = module.items.len() != before || !generated.is_empty();
        if changed {
            interfaces.changed.insert(file.module.clone());
        }
        // [obligation-by] A clause's stamps follow their type, where
        // `fn T.member` would be written; the rest go last.
        for item in generated {
            let owner = match &item {
                Item::Fn(f) if f.stamped.as_ref().is_some_and(|s| s.site == f.span) => {
                    f.stamped.as_ref().map(|s| s.at_type.clone())
                }
                _ => None,
            };
            let after = owner.and_then(|t| {
                let mut at = module.items.iter().position(|i| match i {
                    Item::Struct(s) => s.name.name == t,
                    Item::Type(d) => d.name.name == t,
                    _ => false,
                })?;
                while matches!(module.items.get(at + 1), Some(Item::Fn(g)) if g.stamped.as_ref().is_some_and(|s| s.site == g.span && s.at_type == t)) {
                    at += 1;
                }
                Some(at + 1)
            });
            match after {
                Some(at) => module.items.insert(at, item),
                None => module.items.push(item),
            }
        }
        // [node-id] The file's tree is final.
        salvo_syntax::node_id::number(module);
        fresh.push((file_idx, diags.clone(), hovers[hovers_before..].to_vec(), when_arms[arms_before..].to_vec(), changed));
        out.extend(diags.into_iter().map(|d| (file_idx, d)));
        stamped.push((file_idx, copy));
    }
    drop(world);
    drop(pre);
    for (file_idx, module) in stamped {
        modules[file_idx].set(module);
    }
    for (file_idx, module) in kept {
        modules[file_idx].set_shared(&module);
    }
    (
        ComptimeOutput {
            diagnostics: out,
            hovers,
            when_arms,
            interfaces,
            tests: tests_out,
        },
        fresh,
    )
}

/// [comptime-fields] Walks a comptime fn's written body and records, for
/// every comptime name, its type in `std.core.comptime`'s terms: the bound
/// parameter (`T is Struct`), an `[for …]`/`[when …]` binder (`field: Field`,
/// `arm: Arm`), and the projections (`field.name: Str`, `field.type: Type`,
/// `T.fields: List<Field>`, `T.name: Str`). Read-only over the original AST,
/// so the spans are the file's own and the language server can find them.
struct HoverRecorder<'w> {
    file: usize,
    bound: Option<(String, CompKind)>,
    /// Binders in scope: name → the `std.core.comptime` struct it is
    /// (`Field`, `Arm`, or [comptime-tuple] `Index`).
    binders: Vec<(String, &'static str)>,
    /// [comptime-root-visible] Type names written as comptime roots.
    roots: Vec<Ident>,
    out: &'w mut Vec<CompHover>,
    /// [lsp-completion] Each `[when x.type.kind]`'s missing kinds: known from its
    /// arms alone, so recorded from the written body.
    when_arms: &'w mut Vec<CompWhenArms>,
}

impl HoverRecorder<'_> {
    fn push(&mut self, span: Span, code: &str, note: &str) {
        self.out.push(CompHover {
            file: self.file,
            span,
            text: format!("```salvo\n{code}\n```\n\n{note}"),
            module: None,
            doc_of: None,
        });
    }

    /// `push`, with the declaration in `std.core.comptime` that documents the
    /// name [lsp-comptime-help].
    fn push_doc(&mut self, span: Span, code: &str, note: &str, owner: &str, member: &str) {
        self.push(span, code, note);
        if let Some(h) = self.out.last_mut() {
            h.doc_of = Some((owner.to_string(), member.to_string()));
        }
    }

    fn fn_decl(&mut self, f: &FnDecl) {
        if let Some(cf) = &f.compfn {
            if let Some((kind, id)) = &cf.bound {
                self.push(
                    id.span,
                    &format!("{} is {}", id.name, kind.word()),
                    &format!(
                        "The type this `comptime fn` is stamped at — a `{}` of \
                         `core.comptime`. In a type position it is the type itself; \
                         `{}.name` and `{}.{}` read its compile-time description.",
                        kind.word(),
                        id.name,
                        id.name,
                        match kind {
                            CompKind::Struct => "fields",
                            CompKind::Union => "arms",
                            CompKind::Tuple => "indices",
                        }
                    ),
                );
            }
        }
        if let Some(body) = &f.body {
            self.block(body);
        }
    }

    fn block(&mut self, b: &Block) {
        for s in &b.stmts {
            self.stmt(s);
        }
    }

    fn comp_ty(&mut self, ct: &CompTy) {
        if ct.via_type {
            if let Some(owner) = self.binder_kind(&ct.root.name) {
                self.push_doc(
                    ct.span,
                    &format!("{}.type", ct.root.name),
                    &format!(
                        "The `{owner}`'s type — usable wherever a type is written inside \
                         the body, and tested with `is <Type>`. Its kind (`core.comptime`'s \
                         `Kind`: `Struct | Union | Tuple | FnType | Opaque`) is \
                         `{}.type.kind`, tested with `is Struct` or dispatched with `[when {}.type.kind]`.",
                        ct.root.name, ct.root.name
                    ),
                    owner,
                    "type",
                );
            }
        } else if let Some((param, kind)) = &self.bound {
            if *param == ct.root.name {
                self.push_doc(
                    ct.span,
                    &format!("{} is {}", param, kind.word()),
                    "The bound type parameter, as its compile-time description.",
                    kind.word(),
                    "",
                );
            } else {
                self.roots.push(ct.root.clone());
            }
        } else {
            self.roots.push(ct.root.clone());
        }
        // [comptime-root-visible] The type names written in an instantiated
        // root's arguments (`Int` in `Arg<Int>.fields`) are written here too.
        for a in &ct.args {
            collect_type_names(a, &mut self.roots);
        }
    }

    /// The `std.core.comptime` struct a binder in scope is.
    fn binder_kind(&self, name: &str) -> Option<&'static str> {
        self.binders.iter().rev().find(|(n, _)| n == name).map(|(_, owner)| *owner)
    }

    fn binder(&mut self, id: &Ident, ty: &'static str) {
        let note = if ty == known::COMPTIME_INDEX {
            // [comptime-tuple]
            format!(
                "A `core.comptime` `{ty}`: `.index: Int`, `.type` (its kind is `.type.kind`), \
                 `.first: Bool`, `.last: Bool`. `v.[{}]` reads the element at this position.",
                id.name
            )
        } else {
            format!(
                "A `core.comptime` `{ty}`: `.name` (a literal of the names), `.type` (its kind \
                 is `.type.kind`), `.index: Int`, `.first: Bool`, `.last: Bool`. {}",
                if ty == known::COMPTIME_ARM {
                    "The value dispatched on reads as this arm inside the block."
                } else {
                    "`v.[field]` reads the field; `[field]: …` names it in a literal."
                }
            )
        };
        self.push_doc(id.span, &format!("{}: {ty}", id.name), &note, ty, "");
    }

    /// [comptime-eval] The comptime names in a head, at their written spans.
    fn cexpr(&mut self, e: &CompExpr) {
        match e {
            CompExpr::Name { id, args, span } => {
                if self.binder_kind(&id.name).is_none() && !id.name.starts_with(|c: char| c.is_lowercase()) || self.bound.as_ref().is_some_and(|(p, _)| *p == id.name) {
                    self.comp_ty(&CompTy { root: id.clone(), via_type: false, args: args.clone(), span: *span });
                }
            }
            CompExpr::Proj { base, field, span } => {
                // [comptime-kind] `field.type.kind`: the kind of the
                // binder's type, `Type.kind`.
                if field.name == "kind" {
                    if let CompExpr::Proj { base: inner, field: ty_field, .. } = &**base {
                        if let CompExpr::Name { id: b, .. } = &**inner {
                            if ty_field.name == "type" && self.binder_kind(&b.name).is_some() {
                                self.cexpr(base);
                                self.push_doc(
                                    *span,
                                    &format!("{}.type.kind: Kind", b.name),
                                    "The kind of the binder's type — an arm of `core.comptime`'s `Kind`: \
                                     `Struct | Union | Tuple | FnType | Opaque` [comptime-kind].",
                                    known::COMPTIME_TYPE,
                                    "kind",
                                );
                                return;
                            }
                        }
                    }
                }
                if let CompExpr::Name { id: b, .. } = &**base {
                    if let Some(elem) = self.binder_kind(&b.name) {
                        // [comptime-tuple] An `Index` has no name, docs or default.
                        let named = elem != known::COMPTIME_INDEX;
                        match field.name.as_str() {
                            "type" => self.comp_ty(&CompTy { root: b.clone(), via_type: true, args: Vec::new(), span: *span }),
                            "name" if named => self.push_doc(
                                *span,
                                &format!("{}.name", b.name),
                                "The declared name — a literal of the union of the struct's field \
                                 names (or the union's arm names), tested at compile time.",
                                elem,
                                "name",
                            ),
                            p @ ("first" | "last") => self.push_doc(*span, &format!("{}.{p}: Bool", b.name), "Whether this copy is for the first/last element.", elem, p),
                            "index" => self.push_doc(*span, &format!("{}.index: Int", b.name), "The position, from zero.", elem, "index"),
                            "tag" if elem == known::COMPTIME_ARM => self.push_doc(*span, &format!("{}.tag: Str", b.name), "The arm's tag in its union.", elem, "tag"),
                            "type_hash" if elem == known::COMPTIME_ARM => self.push_doc(
                                *span,
                                &format!("{}.type_hash: Long", b.name),
                                "A constant of the arm's type, the same wherever that type is an arm.",
                                elem,
                                "type_hash",
                            ),
                            "docs" if named => self.push_doc(*span, &format!("{}.docs", b.name), "Whether there is a doc comment: `is None` when there is not [comptime-docs].", elem, "docs"),
                            "default" if named => self.push_doc(*span, &format!("{}.default", b.name), "Whether the field declares a default: `is None` when it does not [comptime-default].", elem, "default"),
                            _ => {}
                        }
                        return;
                    }
                }
                match field.name.as_str() {
                    what @ ("fields" | "arms" | "literals" | "indices") => {
                        self.cexpr(base);
                        let elem = match what {
                            "literals" => known::COMPTIME_LITERAL,
                            "arms" => known::COMPTIME_ARM,
                            "indices" => known::COMPTIME_INDEX,
                            _ => known::COMPTIME_FIELD,
                        };
                        let owner = match what {
                            "literals" => "Type",
                            "arms" => "Union",
                            "indices" => known::COMPTIME_TUPLE,
                            _ => "Struct",
                        };
                        self.push_doc(
                            *span,
                            &format!("{}.{what}: List<{elem}>", comp_expr_text(base)),
                            &if what == "indices" {
                                format!("The element positions, in order; a `[for …]` over it is unrolled, one copy of the body per `{elem}`.")
                            } else {
                                format!(
                                    "The declared {what}, in declaration order; a `[for …]` over it is \
                                     unrolled, one copy of the body per `{elem}`."
                                )
                            },
                            owner,
                            what,
                        );
                    }
                    "mutable" => {
                        self.cexpr(base);
                        self.push_doc(
                            *span,
                            &format!("{}.mutable: Bool", comp_expr_text(base)),
                            "Whether the type declares `canbe Mut` (`Struct.mutable`).",
                            "Struct",
                            "mutable",
                        );
                    }
                    _ => self.cexpr(base),
                }
            }
            CompExpr::Is { subject, pattern, span, .. } => {
                if let (CompExpr::Name { id, .. }, CompPattern::Type(Type::Named { base, .. })) = (&**subject, pattern) {
                    if self.binder_kind(&id.name).is_some() {
                        self.push(
                            *span,
                            &format!("{} is {}", id.name, base.name.name),
                            "Whether the field carries this comptime qualifier, written before its name \
                             [comptime-qualifier].",
                        );
                        return;
                    }
                }
                self.cexpr(subject);
            }
            CompExpr::Call { args, .. } => {
                for a in args {
                    self.cexpr(a);
                }
            }
            CompExpr::Lambda { params, body, .. } => {
                // A lambda's parameter is an element of the list it is
                // passed with, as a walk's binder is.
                for p in params {
                    self.binders.push((p.name.clone(), known::COMPTIME_FIELD));
                }
                self.cexpr(body);
                for _ in params {
                    self.binders.pop();
                }
            }
            CompExpr::Not(inner, _) | CompExpr::Neg(inner, _) => self.cexpr(inner),
            CompExpr::Binary { lhs, rhs, .. } => {
                self.cexpr(lhs);
                self.cexpr(rhs);
            }
            CompExpr::Bool(..) | CompExpr::Int { .. } | CompExpr::Char(..) | CompExpr::Str(..) | CompExpr::None(_) => {}
        }
    }

    fn stmt(&mut self, s: &Stmt) {
        match s {
            Stmt::Comp(c) => match c {
                CompStmt::For {
                    binder,
                    seq,
                    body,
                    ..
                } => {
                    self.cexpr(seq);
                    let owner = seq_owner(seq);
                    self.binder(binder, owner);
                    self.binders.push((binder.name.clone(), owner));
                    self.block(body);
                    self.binders.pop();
                }
                CompStmt::Let { name, value, .. } => {
                    self.cexpr(value);
                    self.push(name.span, &format!("[let {}]", name.name), "A compile-time value for the rest of the block [comptime-eval].");
                }
                CompStmt::If {
                    cond, then, else_, ..
                } => {
                    self.cexpr(cond);
                    self.block(then);
                    if let Some(b) = else_ {
                        self.block(b);
                    }
                }
                CompStmt::WhenKind { ty, arms, span } => {
                    // [comptime-kind] `[when field.type.kind]`: the subject is
                    // the kind of the binder's type, `Type.kind`. (A binder
                    // itself, `[when field.kind]`, has none: the expansion
                    // reports it.)
                    match self.binder_kind(&ty.root.name) {
                        Some(_) if ty.via_type => self.push_doc(
                            ty.span,
                            &format!("{}.type.kind: Kind", ty.root.name),
                            "The kind of the binder's type: a `[when]` over it must handle every arm of `Kind`.",
                            known::COMPTIME_TYPE,
                            "kind",
                        ),
                        Some(_) => {}
                        None => self.comp_ty(ty),
                    }
                    self.when_arms.push(CompWhenArms {
                        file: self.file,
                        span: *span,
                        missing: kind_arms_missing(arms),
                        types: false,
                        bodies: arms.iter().map(|a| a.body.span).collect(),
                    });
                    for arm in arms {
                        self.block(&arm.body);
                    }
                }
                CompStmt::WhenType { ty, arms, .. } => {
                    self.comp_ty(ty);
                    for arm in arms {
                        self.block(&arm.body);
                    }
                }
                CompStmt::WhenName { binder, arms, .. } => {
                    if self.binder_kind(&binder.name).is_some() {
                        self.push(
                            binder.span,
                            &format!("{}.name", binder.name),
                            "A dispatch over the declared name — exhaustive over the struct's \
                             field names (or the union's arm names).",
                        );
                    }
                    for arm in arms {
                        self.block(&arm.body);
                    }
                }
                CompStmt::WhenArms {
                    value,
                    binder,
                    body,
                    ..
                } => {
                    self.expr(value);
                    self.binder(binder, known::COMPTIME_ARM);
                    self.binders.push((binder.name.clone(), known::COMPTIME_ARM));
                    self.block(body);
                    self.binders.pop();
                }
                CompStmt::Refuse { message, .. } => self.expr(message),
            },
            Stmt::Let { value, ty, .. } => {
                if let Some(t) = ty {
                    self.ty(t);
                }
                self.expr(value);
            }
            Stmt::Assign { target, value, .. } => {
                self.expr(target);
                self.expr(value);
            }
            Stmt::Retype { target, .. } => self.expr(target),
            Stmt::Use { handler, .. } => self.expr(handler),
            Stmt::Rename(_) => {}
            // [alias] Its places are reads where the uses are.
            Stmt::Alias(a) => {
                self.expr(&a.subject);
                for b in &a.bound {
                    self.expr(&b.place);
                }
            }
            Stmt::Expr(e) => self.expr(e),
            // [syntax-lowered] Lowered before the stamping.
            Stmt::CompoundAssign { .. } => {}
        }
    }

    fn ty(&mut self, t: &Type) {
        // `binder.type` in a type position is carried as a dotted name.
        if let Type::Named { base, .. } = t {
            if let Some(b) = base.name.name.strip_suffix(".type") {
                if let Some(owner) = self.binder_kind(b) {
                    self.push(
                        base.span,
                        &format!("{b}.type: Type"),
                        &format!("The `{owner}`'s type, spliced here as the type itself (`[{b}.type]`)."),
                    );
                }
            }
        }
    }

    fn expr(&mut self, e: &Expr) {
        // A small read-only walk: the comptime names an expression can hold
        // are a `Field` whose base is a binder or the bound parameter, and a
        // `v.[binder]` access; everything else recurses.
        match e {
            Expr::Field { base, field, span, .. } => {
                if let Some(b) = field.name.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
                    match self.binder_kind(b) {
                        // [comptime-tuple]
                        Some(known::COMPTIME_INDEX) => self.push_doc(
                            field.span,
                            &format!("[{b}]"),
                            &format!("The element `{b}` is at, in this copy: rewritten to `.0`, `.1`, … per element."),
                            known::COMPTIME_INDEX,
                            "",
                        ),
                        Some(_) => self.push(
                            field.span,
                            &format!("[{b}]"),
                            &format!("The field `{b}` is at, in this copy: rewritten to `.name` per field."),
                        ),
                        None => {}
                    }
                    self.expr(base);
                    return;
                }
                if let Expr::Ident(root) = &**base {
                    if let Some(owner) = self.binder_kind(&root.name) {
                        // [comptime-tuple] An `Index` has no name, docs, default or value.
                        let named = owner != known::COMPTIME_INDEX;
                        let (ty, note) = match field.name.as_str() {
                            "name" if named => ("Str", "The declared name, as a literal in each copy."),
                            "index" => ("Int", "The position, from zero."),
                            "type_hash" if owner == known::COMPTIME_ARM => ("Long", "A constant of the arm's type, the same wherever that type is an arm."),
                            "tag" if owner == known::COMPTIME_ARM => ("Str", "The arm's tag in its union."),
                            "first" => ("Bool", "Whether this copy is for the first element."),
                            "value" if named => (known::COMPTIME_VALUE, "The literal member itself, as a literal in each copy [comptime-literals]."),
                            "last" => ("Bool", "Whether this copy is for the last element."),
                            "type" => (known::COMPTIME_TYPE, "The declared type itself (`core.comptime`)."),
                            "docs" if named => ("Str?", "The doc comment above the declaration, as text, or `None` [comptime-docs]."),
                            "default" if named => ("Value?", "The declared default, evaluated where the struct is declared; `None` where the field has none [comptime-default]."),
                            _ => ("?", "Not a projection this binder has."),
                        };
                        self.push_doc(*span, &format!("{}.{}: {ty}", root.name, field.name), note, owner, &field.name);
                        return;
                    }
                    if let Some((param, kind)) = &self.bound {
                        if root.name == *param && field.name == "name" {
                            // [comptime-union-anonymous] A union written out has none.
                            if *kind == CompKind::Union {
                                self.push(*span, &format!("{param}.name: Str?"), "The stamped union's declared name, as a literal, or `None` for a union written out.");
                            } else {
                                self.push(*span, &format!("{param}.name: Str"), "The stamped type's declared name, as a literal.");
                            }
                            return;
                        }
                    }
                    // `Reading.name`, `Reading.docs`: a declared type named as a root.
                    if (field.name == "name" || field.name == "docs") && root.name.starts_with(|c: char| c.is_uppercase()) {
                        self.roots.push(root.clone());
                        return;
                    }
                }
                self.expr(base);
            }
            Expr::Str { parts, .. } => {
                for p in parts {
                    if let StrExprPart::Interp(inner) = p {
                        self.expr(inner);
                    }
                }
            }
            Expr::Call { callee, args, named, .. } => {
                self.expr(callee);
                for a in args {
                    self.expr(a);
                }
                for n in named {
                    self.expr(&n.value);
                }
            }
            Expr::Unary { operand, .. } | Expr::IncDec { operand, .. } | Expr::Spread { operand, .. } => self.expr(operand),
            Expr::Binary { lhs, rhs, .. } => {
                self.expr(lhs);
                self.expr(rhs);
            }
            Expr::Is { subject, .. } | Expr::Retype { subject, .. } | Expr::Tag { payload: subject, .. } => self.expr(subject),
            Expr::If { branches, else_block, .. } => {
                for (c, b) in branches {
                    self.expr(c);
                    self.block(b);
                }
                if let Some(b) = else_block {
                    self.block(b);
                }
            }
            Expr::When { subject, branches, .. } => {
                self.expr(subject);
                for br in branches {
                    self.block(&br.body);
                }
            }
            Expr::WhenCond { branches, else_block, .. } => {
                for (c, b) in branches {
                    self.expr(c);
                    self.block(b);
                }
                self.block(else_block);
            }
            // [call-over] The written call and the `else` block.
            Expr::Over { call, else_block, .. } => {
                self.expr(call);
                if let Some(b) = else_block {
                    self.block(b);
                }
            }
            // [over-fn-value] The function's name and the `else` block.
            Expr::OverFn { callee, else_block, .. } => {
                self.expr(callee);
                if let Some(b) = else_block {
                    self.block(b);
                }
            }
            Expr::While { cond, body, else_block, .. } => {
                self.expr(cond);
                self.block(body);
                if let Some(b) = else_block {
                    self.block(b);
                }
            }
            Expr::DoWhile { body, cond, .. } => {
                self.block(body);
                self.expr(cond);
            }
            Expr::For { iterable, body, else_block, .. } => {
                self.expr(iterable);
                self.block(body);
                if let Some(b) = else_block {
                    self.block(b);
                }
            }
            Expr::Return { value: Some(v), .. } | Expr::Break { value: Some(v), .. } => self.expr(v),
            Expr::StructLit { fields, .. } => {
                for f in fields {
                    match &f.kind {
                        StructLitFieldKind::Named { name, value } => {
                            if let Some(b) = name.name.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
                                if self.binder_kind(b).is_some() {
                                    self.push(name.span, &format!("[{b}]"), "The entry for the field this copy is for.");
                                }
                            }
                            self.expr(value);
                        }
                        StructLitFieldKind::Spread(e) => self.expr(e),
                        StructLitFieldKind::InlineFor { binder, seq, entries } => {
                            self.cexpr(seq);
                            let owner = seq_owner(seq);
                            self.binder(binder, owner);
                            self.binders.push((binder.name.clone(), owner));
                            for entry in entries {
                                if let StructLitFieldKind::Named { name, value } = &entry.kind {
                                    if let Some(b) = name.name.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
                                        if self.binder_kind(b).is_some() {
                                            self.push(name.span, &format!("[{b}]"), "The entry for the field this copy is for.");
                                        }
                                    }
                                    self.expr(value);
                                }
                            }
                            self.binders.pop();
                        }
                    }
                }
            }
            Expr::Elvis { subject, rhs, .. } => {
                self.expr(subject);
                self.expr(rhs);
            }
            Expr::Pipe { lhs, rhs, .. } | Expr::SafePipe { lhs, rhs, .. } => {
                self.expr(lhs);
                self.expr(rhs);
            }
            Expr::Try { body, .. } | Expr::Block { body, .. } => self.block(body),
            Expr::Lambda { body, .. } => match body {
                LambdaBody::Expr(e) => self.expr(e),
                LambdaBody::Block(b) => self.block(b),
                LambdaBody::Terminal => {}
            },
            Expr::Tuple { elems, .. } => {
                for e in elems {
                    self.expr(e);
                }
            }
            Expr::Index { base, index, .. } => {
                self.expr(base);
                self.expr(index);
            }
            _ => {}
        }
    }
}

/// [comptime-eval] How a hover names a head's type expression.
fn comp_expr_text(e: &CompExpr) -> String {
    match e {
        CompExpr::Name { id, .. } => id.name.clone(),
        CompExpr::Proj { base, field, .. } => format!("{}.{}", comp_expr_text(base), field.name),
        _ => "…".to_string(),
    }
}

/// [comptime-eval] The `std.core.comptime` struct a walk's elements are: an
/// `Arm` over arms or literals, an `Index` over a tuple's indices
/// [comptime-tuple], a `Field` otherwise (as written: a hover's guess, before
/// any evaluation).
fn seq_owner(e: &CompExpr) -> &'static str {
    match e {
        CompExpr::Proj { field, .. } => match field.name.as_str() {
            "arms" | "literals" => known::COMPTIME_ARM,
            "indices" => known::COMPTIME_INDEX,
            _ => known::COMPTIME_FIELD,
        },
        CompExpr::Call { args, .. } => args.first().map(seq_owner).unwrap_or(known::COMPTIME_FIELD),
        _ => known::COMPTIME_FIELD,
    }
}

/// The callees of a compile-time expression's calls, by span.
fn comp_callees(e: &CompExpr, out: &mut Vec<Span>) {
    match e {
        CompExpr::Call { callee, args, .. } => {
            out.push(callee.span);
            args.iter().for_each(|a| comp_callees(a, out));
        }
        CompExpr::Proj { base, .. } => comp_callees(base, out),
        CompExpr::Lambda { body, .. } => comp_callees(body, out),
        CompExpr::Not(inner, _) | CompExpr::Neg(inner, _) => comp_callees(inner, out),
        CompExpr::Binary { lhs, rhs, .. } => {
            comp_callees(lhs, out);
            comp_callees(rhs, out);
        }
        CompExpr::Is { subject, .. } => comp_callees(subject, out),
        _ => {}
    }
}

/// Every name a compile-time expression reads.
fn comp_names(e: &CompExpr, out: &mut Vec<String>) {
    match e {
        CompExpr::Name { id, .. } => out.push(id.name.clone()),
        CompExpr::Proj { base, .. } => comp_names(base, out),
        CompExpr::Call { args, .. } => args.iter().for_each(|a| comp_names(a, out)),
        CompExpr::Lambda { body, .. } => comp_names(body, out),
        CompExpr::Not(inner, _) | CompExpr::Neg(inner, _) => comp_names(inner, out),
        CompExpr::Binary { lhs, rhs, .. } => {
            comp_names(lhs, out);
            comp_names(rhs, out);
        }
        CompExpr::Is { subject, .. } => comp_names(subject, out),
        _ => {}
    }
}

/// Every pattern binder a compile-time expression declares, and every
/// lambda parameter.
fn comp_binders(e: &CompExpr, out: &mut Vec<String>) {
    match e {
        CompExpr::Is { subject, binders, .. } => {
            out.extend(binders.iter().map(|b| b.name.clone()));
            comp_binders(subject, out);
        }
        CompExpr::Lambda { params, body, .. } => {
            out.extend(params.iter().map(|p| p.name.clone()));
            comp_binders(body, out);
        }
        CompExpr::Proj { base, .. } => comp_binders(base, out),
        CompExpr::Call { args, .. } => args.iter().for_each(|a| comp_binders(a, out)),
        CompExpr::Not(inner, _) | CompExpr::Neg(inner, _) => comp_binders(inner, out),
        CompExpr::Binary { lhs, rhs, .. } => {
            comp_binders(lhs, out);
            comp_binders(rhs, out);
        }
        _ => {}
    }
}

/// The `is` tests of a compile-time expression whose subject reads one of
/// `names`, by the binders they declare.
fn comp_is_binders_over(e: &CompExpr, depends: &dyn Fn(&CompExpr) -> bool, out: &mut Vec<String>) {
    match e {
        CompExpr::Is { subject, binders, .. } if depends(subject) => out.extend(binders.iter().map(|b| b.name.clone())),
        CompExpr::Not(inner, _) => comp_is_binders_over(inner, depends, out),
        CompExpr::Binary { lhs, rhs, .. } => {
            comp_is_binders_over(lhs, depends, out);
            comp_is_binders_over(rhs, depends, out);
        }
        _ => {}
    }
}

/// [when-exhaustive] [comptime-pattern] [comptime-name] A `[when]` with a
/// subject is exhaustive the way an ordinary `when` is, with no `else`: the
/// arms must cover the subject's range — so the range has to be one the
/// declaration can see. In a **stamped** comptime fn (`<T is Struct>`) a
/// field's (or arm's) type and name range over the fields of whatever `T` is
/// stamped at, which nothing knows where the fn is declared: such a dispatch
/// is refused there (user decision 2026-10-20). `[when f.type.kind]` stays — its
/// range is `std.core.comptime`'s `Kind`, the same everywhere — and since its
/// coverage is known from the arms alone, it is checked here too.
fn unchecked_subject_whens(f: &FnDecl) -> Vec<Diagnostic> {
    use salvo_syntax::visit::{self as v, Visitor};
    struct RangeCheck {
        bound: String,
        fn_name: String,
        /// The comptime names whose range comes from the bound parameter:
        /// binders of a walk over it (or over one of these), pattern binders
        /// of a test on one of these, and a union value's arm binder.
        derived: std::collections::HashSet<String>,
        /// [comptime-template-check] The compile-time names declared so far
        /// in the template (binders, `[let]`s, pattern binders, lambda
        /// parameters), flat: a name read in a head must be one of these, the
        /// bound parameter, or a type.
        known: std::collections::HashSet<String>,
        /// The template's value parameters, for the hint on `t.fields`.
        params: Vec<String>,
        errors: Vec<Diagnostic>,
    }
    impl RangeCheck {
        /// [comptime-template-check] The lowercase names a head reads that
        /// nothing declared: a value of the bound type is not the type, so
        /// its `fields` are not read from it.
        fn undeclared(&mut self, e: &CompExpr) {
            let mut binders = Vec::new();
            comp_binders(e, &mut binders);
            self.known.extend(binders);
            let mut names = Vec::new();
            comp_name_idents(e, &mut names);
            for id in names {
                if id.name.starts_with(|c: char| c.is_lowercase()) && !self.known.contains(&id.name) && id.name != self.bound {
                    let hint = if self.params.contains(&id.name) {
                        format!(
                            " of a `[for …]` or `[when …]`; the fields of the bound type are read from the type itself, as `{}.fields`, not from a value of it",
                            self.bound
                        )
                    } else {
                        String::new()
                    };
                    self.errors.push(Diagnostic::error(messages::comptime_inline_not_a_binder(&id.name, &hint), id.span));
                }
            }
        }
        fn depends(&self, ty: &CompTy) -> bool {
            (!ty.via_type && ty.root.name == self.bound) || self.derived.contains(&ty.root.name)
        }
        fn depends_expr(&self, e: &CompExpr) -> bool {
            let mut names = Vec::new();
            comp_names(e, &mut names);
            names.iter().any(|n| *n == self.bound || self.derived.contains(n))
        }
    }
    impl Visitor for RangeCheck {
        fn visit_stmt(&mut self, s: &Stmt) {
            let Stmt::Comp(c) = s else { return };
            match c {
                CompStmt::For { binder, seq, .. } => {
                    self.undeclared(seq);
                    self.known.insert(binder.name.clone());
                    if self.depends_expr(seq) {
                        self.derived.insert(binder.name.clone());
                    }
                }
                CompStmt::Let { name, value, .. } => {
                    self.undeclared(value);
                    self.known.insert(name.name.clone());
                    if self.depends_expr(value) {
                        self.derived.insert(name.name.clone());
                    }
                }
                CompStmt::If { cond, .. } => {
                    self.undeclared(cond);
                    let mut out = Vec::new();
                    comp_is_binders_over(cond, &|e| self.depends_expr(e), &mut out);
                    self.derived.extend(out);
                }
                CompStmt::WhenArms { binder, .. } => {
                    self.known.insert(binder.name.clone());
                    self.derived.insert(binder.name.clone());
                }
                CompStmt::WhenKind { arms, span, .. } => {
                    self.errors.extend(kind_arms_incomplete(arms).map(|m| Diagnostic::error(m, *span)));
                }
                CompStmt::WhenType { ty, arms, span, .. } if self.depends(ty) => {
                    for arm in arms {
                        self.derived.extend(arm.binders.iter().map(|b| b.name.clone()));
                    }
                    let subject = if ty.via_type { format!("{}.type", ty.root.name) } else { ty.root.name.clone() };
                    self.errors.push(Diagnostic::error(
                        messages::comptime_pattern_when_over_derived_type(&subject, &self.bound, &self.fn_name, &ty.root.name),
                        *span,
                    ));
                }
                CompStmt::WhenName { binder, span, .. } if self.derived.contains(&binder.name) => {
                    self.errors.push(Diagnostic::error(
                        messages::comptime_name_when_over_derived_name(&binder.name, &self.bound, &self.fn_name),
                        *span,
                    ));
                }
                _ => {}
            }
        }
    }
    let Some((_, bound)) = f.compfn.as_ref().and_then(|c| c.bound.as_ref()) else {
        return Vec::new();
    };
    let mut check = RangeCheck {
        bound: bound.name.clone(),
        fn_name: f.name.name.clone(),
        derived: std::collections::HashSet::new(),
        known: std::collections::HashSet::new(),
        params: f.params.iter().map(|p| p.name.name.clone()).collect(),
        errors: Vec::new(),
    };
    v::walk_fn(&mut check, f);
    let mut errors = check.errors;
    // [comptime-template-check] [fn-must-return] A template answers a value
    // on every path, or says so where it is declared rather than at each
    // stamp: the copies a head makes (a `[for]`) may be none, so only what
    // always runs counts.
    if let (Some(ret), Some(body)) = (&f.return_type, &f.body) {
        let text = ret.to_string();
        if text != "None" && text != "Never" && !template_block_returns(body) {
            errors.push(Diagnostic::error(messages::fn_must_return_missing_return(&f.name.name, &text), f.name.span));
        }
    }
    errors
}

/// [comptime-template-check] The names (with their spans) a compile-time
/// expression reads as roots.
fn comp_name_idents(e: &CompExpr, out: &mut Vec<Ident>) {
    match e {
        CompExpr::Name { id, .. } => out.push(id.clone()),
        CompExpr::Proj { base, .. } => comp_name_idents(base, out),
        CompExpr::Call { args, .. } => args.iter().for_each(|a| comp_name_idents(a, out)),
        CompExpr::Lambda { body, .. } => comp_name_idents(body, out),
        CompExpr::Not(inner, _) | CompExpr::Neg(inner, _) => comp_name_idents(inner, out),
        CompExpr::Binary { lhs, rhs, .. } => {
            comp_name_idents(lhs, out);
            comp_name_idents(rhs, out);
        }
        CompExpr::Is { subject, .. } => comp_name_idents(subject, out),
        _ => {}
    }
}

/// [comptime-template-check] Whether a template block returns on every path
/// whatever it is stamped at: an ordinary `return` (or a path that diverges),
/// a `refuse!`, and the heads whose every branch does — a `[when]` over every
/// kind or arm, an `[if]` with an `[else]`, a `[for]` whose copies do.
fn template_block_returns(b: &Block) -> bool {
    b.stmts.iter().any(template_stmt_returns)
}

fn template_stmt_returns(s: &Stmt) -> bool {
    match s {
        Stmt::Expr(e) => template_expr_returns(e),
        Stmt::Comp(c) => match c {
            CompStmt::Refuse { .. } => true,
            CompStmt::If { then, else_, .. } => template_block_returns(then) && else_.as_ref().is_some_and(template_block_returns),
            CompStmt::WhenKind { arms, .. } => !arms.is_empty() && arms.iter().all(|a| template_block_returns(&a.body)),
            CompStmt::WhenType { arms, .. } => !arms.is_empty() && arms.iter().all(|a| template_block_returns(&a.body)),
            CompStmt::WhenName { arms, .. } => !arms.is_empty() && arms.iter().all(|a| template_block_returns(&a.body)),
            CompStmt::WhenArms { body, .. } => template_block_returns(body),
            // A `[for]` whose copies return is taken to unroll to some: that
            // it may not is a stamp's to say, at the stamp.
            CompStmt::For { body, .. } => template_block_returns(body),
            CompStmt::Let { .. } => false,
        },
        _ => false,
    }
}

fn template_expr_returns(e: &Expr) -> bool {
    match e {
        Expr::Return { .. } | Expr::Unreachable { .. } | Expr::Todo { .. } => true,
        Expr::If { branches, else_block, .. } => {
            else_block.as_ref().is_some_and(template_block_returns) && branches.iter().all(|(_, b)| template_block_returns(b))
        }
        Expr::When { branches, .. } => !branches.is_empty() && branches.iter().all(|b| template_block_returns(&b.body)),
        Expr::WhenCond { branches, else_block, .. } => {
            template_block_returns(else_block) && branches.iter().all(|(_, b)| template_block_returns(b))
        }
        // [expr-block] [comptime-value] A block runs whole, a comptime head
        // held as a value included.
        Expr::Block { body, .. } => template_block_returns(body),
        _ => false,
    }
}

/// [lsp-completion] The kind words a `[when X.kind]`'s arms leave out, as
/// arms would name them: `Opaque` for both its halves.
fn kind_arms_missing(arms: &[KindArm]) -> Vec<String> {
    let covered = |k: TypeKindWord| arms.iter().any(|a| kind_matches(a.kind, k));
    let opaque = !covered(TypeKindWord::Basic) && !covered(TypeKindWord::Generic);
    [
        TypeKindWord::Struct,
        TypeKindWord::Union,
        TypeKindWord::Tuple,
        TypeKindWord::FnType,
        TypeKindWord::Basic,
        TypeKindWord::Generic,
    ]
    .into_iter()
    .filter(|k| !covered(*k))
    .filter_map(|k| match k {
        TypeKindWord::Basic if opaque => Some(known::COMPTIME_OPAQUE.to_string()),
        TypeKindWord::Generic if opaque => None,
        k => Some(k.word().to_string()),
    })
    .collect()
}

/// [when-exhaustive] [comptime-kind] A `[when X.kind]` that leaves an arm of
/// `Kind` out — known from the arms alone, so a template is told where it is
/// declared rather than at every stamp.
fn kind_arms_incomplete(arms: &[KindArm]) -> Option<messages::Message> {
    let covered = |k: TypeKindWord| arms.iter().any(|a| kind_matches(a.kind, k));
    let missing: Vec<&str> = [
        TypeKindWord::Struct,
        TypeKindWord::Union,
        TypeKindWord::Tuple,
        TypeKindWord::FnType,
        TypeKindWord::Basic,
        TypeKindWord::Generic,
    ]
    .into_iter()
    .filter(|k| !covered(*k))
    .map(|k| k.word())
    .collect();
    if missing.is_empty() {
        return None;
    }
    Some(messages::when_exhaustive_kind_arms_missing(
        &missing.iter().map(|m| format!("`{m}`")).collect::<Vec<_>>().join(", "),
    ))
}

fn fallback_body(f: &mut FnDecl) {
    // Something the checker will accept without a second diagnostic about
    // the same site: `unreachable!()` is `Never`, so the return check passes.
    let span = f.span;
    f.body = Some(Block {
        stmts: vec![Stmt::Expr(Expr::Unreachable {
            message: None,
            span,
        })],
        span,
        terminal: false,
    });
    f.by = None;
    f.compfn = None;
}

fn first_param_type_text(f: &FnDecl) -> String {
    f.params
        .first()
        .map(|p| p.ty.to_string())
        .unwrap_or_default()
}

/// [test-kind] A kind argument's value, when it is a constant: a number, a
/// string without interpolation, a character, a boolean or `None`.
fn kind_const_arg(e: &Expr) -> Option<Expr> {
    match e {
        Expr::Int { .. } | Expr::Float { .. } | Expr::Bool { .. } | Expr::Char { .. } => Some(e.clone()),
        Expr::Str { parts, .. } if parts.iter().all(|p| matches!(p, StrExprPart::Text { .. })) => Some(e.clone()),
        Expr::Unary { op: UnaryOp::Neg, operand, .. } if matches!(**operand, Expr::Int { .. } | Expr::Float { .. }) => Some(e.clone()),
        Expr::Ident(id) if id.name == "None" => Some(e.clone()),
        _ => None,
    }
}

/// [test-kind] A written `Int` constant as the `Long` a `Long` or `Long?`
/// parameter wants.
fn widen_to(ty: &Type, value: Expr) -> Expr {
    let wants_long = match ty {
        Type::Named { base, .. } => base.name.name == "Long",
        Type::Nullable { inner, .. } => matches!(&**inner, Type::Named { base, .. } if base.name.name == "Long"),
        _ => false,
    };
    if !wants_long {
        return value;
    }
    match value {
        Expr::Int { value, span, .. } => Expr::Int { value, long: true, span, spelling: None },
        Expr::Unary { op, operand, span } => match *operand {
            Expr::Int { value, span: s2, .. } => Expr::Unary { op, operand: Box::new(Expr::Int { value, long: true, span: s2, spelling: None }), span },
            other => Expr::Unary { op, operand: Box::new(other), span },
        },
        other => other,
    }
}

/// [test-kind] Whether `block` reads the name `name`.
fn mentions_name(block: &Block, name: &str) -> bool {
    use salvo_syntax::visit::{self as v, Visitor};
    struct Finds<'a>(&'a str, bool);
    impl Visitor for Finds<'_> {
        fn visit_expr(&mut self, expr: &Expr) {
            if matches!(expr, Expr::Ident(id) if id.name == self.0) {
                self.1 = true;
            }
        }
    }
    let mut f = Finds(name, false);
    v::walk_block(&mut f, block);
    f.1
}

/// [test-kind] The fns a `test KIND(ARGS) "name"(PARAMS) { body }` block
/// becomes, stamped from the kind a `comptime fn KIND(test: Test, …)` declares:
/// - the **body fn** `<fn_name>_body(PARAMS)`, performing the kind's powers and
///   `Throw<Failure>`, with the block's body;
/// - the **run fn** `<fn_name>(salvo_config: TestConfig) -> Verdict`, the
///   kind's body with the kind's arguments let-bound at the top (a flag, then
///   the site's value, then the manifest's, then the default), which the
///   harness calls.
///
/// Also answers the runtime the kind names, which groups the programs the
/// runner writes.
fn stamp_test<'w>(
    world: &'w World<'w>,
    t: &TestDecl,
    fn_name: &str,
    next_expn: &'w mut u32,
    file_idx: usize,
    module: &ModulePath,
) -> Result<(Vec<Item>, String), Vec<Diagnostic>> {
    let site = t.name_span;
    let kind_name = t.kind.as_ref().map(|k| k.name.clone()).unwrap_or_else(|| "plain".to_string());
    let kind_span = t.kind.as_ref().map(|k| k.span).unwrap_or(site);
    let visible: Vec<&CompFnDecl> = world.tables.kinds.iter().filter(|c| c.decl.name.name == kind_name && world.sees_module(&c.module)).collect();
    let c = match visible.as_slice() {
        [c] => *c,
        [] => {
            let mut homes: Vec<String> = world.tables.kinds.iter().filter(|c| c.decl.name.name == kind_name).map(|c| c.module.to_string()).collect();
            homes.sort();
            homes.dedup();
            let hint = if homes.is_empty() {
                String::new()
            } else {
                format!("; `{}` is not imported here: add `import {}`", homes.join("`, `"), homes.join("` or `import "))
            };
            return Err(vec![Diagnostic::error(messages::test_kind_unknown(&kind_name, &hint), kind_span)]);
        }
        many => {
            let places: Vec<String> = many.iter().map(|c| format!("`{}`", c.module)).collect();
            return Err(vec![Diagnostic::error(messages::test_kind_ambiguous(&kind_name, &places.join(", ")), kind_span)]);
        }
    };
    let template = &c.decl;
    let kind_params: Vec<&Param> = template.params.iter().skip(1).collect();
    let mut errs: Vec<Diagnostic> = Vec::new();
    let known = if kind_params.is_empty() {
        "no arguments".to_string()
    } else {
        kind_params.iter().map(|p| format!("`{}`", p.name.name)).collect::<Vec<_>>().join(", ")
    };
    for (name, _) in &t.args {
        if !kind_params.iter().any(|p| p.name.name == name.name) {
            errs.push(Diagnostic::error(messages::test_kind_unknown_argument(&kind_name, &name.name, &known), name.span));
        }
    }
    // The kind's arguments, let-bound: a flag overrides a site's value; with
    // none written, a flag, then the manifest's, then the default.
    let config = "salvo_config".to_string();
    let mut lets: Vec<Stmt> = Vec::new();
    let mut runtime = "threaded".to_string();
    for p in &kind_params {
        let site_val = t.args.iter().find(|(n, _)| n.name == p.name.name).map(|(n, e)| (n.span, e));
        let (value, from_site) = match (site_val, &p.default) {
            (Some((at, e)), _) => match kind_const_arg(e) {
                Some(v) => (v, true),
                None => {
                    errs.push(Diagnostic::error(messages::test_kind_argument_not_constant(&p.name.name), at));
                    continue;
                }
            },
            (None, Some(d)) => match kind_const_arg(d) {
                Some(v) => (v, false),
                None => {
                    errs.push(Diagnostic::error(messages::test_kind_argument_not_constant(&p.name.name), kind_span));
                    continue;
                }
            },
            (None, None) => {
                errs.push(Diagnostic::error(messages::test_kind_missing_argument(&kind_name, &p.name.name), kind_span));
                continue;
            }
        };
        // A number written for a `Long` (or `Long?`) is a `Long`.
        let value = widen_to(&p.ty, value);
        if p.name.name == "runtime" {
            match &value {
                Expr::Str { parts, .. } if matches!(parts.as_slice(), [StrExprPart::Text { text: r, .. }] if r == "threaded" || r == "virtual") => {
                    if let [StrExprPart::Text { text: r, .. }] = parts.as_slice() {
                        runtime = r.clone();
                    }
                }
                _ => errs.push(Diagnostic::error(messages::test_kind_runtime(), kind_span)),
            }
        }
        // A parameter the template never reads (`runtime`, which only the
        // runner reads) is not bound: it would only warn as unused.
        if !template.body.as_ref().is_some_and(|b| mentions_name(b, &p.name.name)) {
            continue;
        }
        // The `Long?` overloads are `arg_or_opt` and `arg_or_manifest_opt`.
        let optional = matches!(&p.ty, Type::Nullable { .. });
        let callee_name = match (from_site, optional) {
            (true, false) => "arg_or",
            (true, true) => "arg_or_opt",
            (false, false) => "arg_or_manifest",
            (false, true) => "arg_or_manifest_opt",
        };
        let callee = Expr::Ident(Ident { name: callee_name.to_string(), span: site });
        let call = Expr::Call {
            callee: Box::new(callee),
            type_callee: None,
            type_args: Vec::new(),
            args: vec![
                Expr::Ident(Ident { name: config.clone(), span: site }),
                Expr::Str { parts: vec![StrExprPart::text(p.name.name.clone())], span: site },
                value,
            ],
            named: Vec::new(),
            span: site,
        };
        lets.push(Stmt::Let { constant: false, pattern: Pattern::Ident(p.name.clone()), ty: Some(p.ty.clone()), value: call, span: site });
    }
    if !errs.is_empty() {
        return Err(errs);
    }
    // The nodes the stamp makes up, as their own expansion.
    let made = {
        let mut made = Retag::fresh(next_expn);
        for l in &mut lets {
            visit_mut::walk_stmt(&mut made, l);
        }
        made.expn
    };
    let mut inst = template.clone();
    let mut whole = Retag::fresh(next_expn);
    let template_expn = whole.expn;
    visit_mut::walk_fn(&mut whole, &mut inst);
    let mut tested = module.0.clone();
    tested.pop();
    let id = format!("{} :: {}", ModulePath(tested), t.name);
    let body_name = salvo_syntax::generated_name(&format!("{}_body", fn_name.trim_end_matches('_')));
    let info = TestInfo {
        binder: template.params[0].name.name.clone(),
        body_fn: body_name.clone(),
        config: config.clone(),
        params: t.params.clone(),
        name: t.name.clone(),
        id,
    };
    let mut ex = Expander::new(world, None, site, next_expn);
    ex.current = template_expn;
    ex.test = Some(info);
    let mut body = inst.body.take().unwrap_or(Block { stmts: Vec::new(), span: site, terminal: false });
    ex.expand_block(&mut body);
    let (expansions, scopes, mut errs) = ex.finish();
    errs.retain(|d| d.is_error());
    if !errs.is_empty() {
        return Err(errs);
    }
    // The body fn: the kind's powers, plus the failure channel.
    let mut effects = template.effects.clone().unwrap_or_default();
    effects.push(salvo_syntax::desugar::throw_failure_effect(site));
    let body_fn = salvo_syntax::desugar::test_body_fn(t, body_name, effects);
    // The run fn.
    let mut stmts = lets;
    stmts.extend(body.stmts);
    let mut run = inst;
    run.docs = t.docs.clone();
    run.exported = true;
    run.compfn = None;
    run.name = Ident { name: fn_name.to_string(), span: site };
    run.span = t.span;
    run.params = vec![Param {
        annotations: Vec::new(),
        name: Ident { name: config, span: site },
        ty: World::simple_named("TestConfig", site),
        variadic: false,
        implicit: false,
        default: None,
        span: site,
    }];
    run.deductions = None;
    run.body = Some(Block { stmts, span: body.span, terminal: false });
    let mut all = vec![
        ExpansionRecord { id: made, parent: 0, kind: ExpansionKind::Made },
        ExpansionRecord { id: template_expn, parent: 0, kind: ExpansionKind::Template },
    ];
    all.extend(expansions);
    all.sort_by_key(|e| e.id);
    run.stamped = Some(Stamp {
        compfn: kind_name.clone(),
        from: format!("test kind `{kind_name}`"),
        at_type: t.name.clone(),
        site,
        expansions: all,
        roots: Vec::new(),
        template_file: Some(c.file),
        site_names: world.site_names_of(Some(c.file), template),
        scopes,
    });
    let _ = file_idx;
    Ok((vec![Item::Fn(body_fn), Item::Fn(run)], runtime))
}

fn named_base(ty: &Type) -> Option<String> {
    match ty {
        Type::Named { base, .. } => Some(base.name.name.clone()),
        Type::QualifiedGroup { base, .. } => named_base(base),
        _ => None,
    }
}

/// [fn-by] Where the template's bound parameter `name` stands in its
/// signature type `t`, the declaration's type at the same place in `d`: the
/// type the declaration stamps at. Matched structurally (same base, same
/// arity), qualifiers aside.
fn bound_match(t: &Type, d: &Type, name: &str) -> Option<Type> {
    match (t, d) {
        (Type::Named { base: tb, .. }, _) if tb.name.name == name && tb.args.is_empty() => Some(d.clone()),
        (Type::Named { base: tb, .. }, Type::Named { base: db, .. }) if tb.name.name == db.name.name && tb.args.len() == db.args.len() => {
            tb.args.iter().zip(&db.args).find_map(|(a, b)| bound_match(a, b, name))
        }
        (Type::Nullable { inner: a, .. }, Type::Nullable { inner: b, .. }) | (Type::Array { elem: a, .. }, Type::Array { elem: b, .. }) => bound_match(a, b, name),
        (Type::Tuple { elems: a, .. }, Type::Tuple { elems: b, .. }) if a.len() == b.len() => a.iter().zip(b).find_map(|(x, y)| bound_match(x, y, name)),
        _ => None,
    }
}

struct CompFnDecl {
    module: ModulePath,
    /// [comptime-hygiene] The template's file, recorded on every stamp.
    file: usize,
    decl: FnDecl,
}

/// [comptime-fields] The signature of a comptime fn as a hover code line —
/// `comptime fn cmp<T is Struct>(a: T, b: T) -> Int` — with its module, for
/// the `by` site and the declaration itself.
fn compfn_signature(decl: &FnDecl) -> String {
    let bound = decl
        .compfn
        .as_ref()
        .and_then(|c| c.bound.as_ref())
        .map(|(k, id)| format!("<{} is {}>", id.name, k.word()))
        .unwrap_or_default();
    let params: Vec<String> = decl
        .params
        .iter()
        .map(|p| format!("{}{}: {}", if p.implicit { "?" } else { "" }, p.name.name, p.ty))
        .collect();
    let ret = decl
        .return_type
        .as_ref()
        .map(|t| format!(" -> {t}"))
        .unwrap_or_default();
    format!("comptime fn {}{bound}({}){ret}", decl.name.name, params.join(", "))
}

fn compfn_hover_text(decl: &FnDecl, module: &ModulePath, at_type: Option<&str>) -> String {
    let mut text = format!("```salvo\n{}\n```\n\n", compfn_signature(decl));
    text.push_str(&format!("From `{module}`"));
    if let Some(t) = at_type {
        text.push_str(&format!(", stamped at `{t}`"));
    }
    text.push_str(". Instantiated by `by`, never called as itself [comptime-bound].");
    if !decl.docs.is_empty() {
        text.push_str("\n\n");
        text.push_str(&decl.docs.join("\n"));
    }
    text
}

/// What a `by` site stamps at.
#[derive(Clone)]
struct Target {
    name: String,
    kind: CompKind,
    ty: Type,
    generics: Vec<String>,
    canbe: Vec<String>,
}

impl Target {
    /// [comptime-hygiene] Where the target is declared: what its own name
    /// is looked up by.
    fn at(&self) -> Span {
        match &self.ty {
            Type::Named { base, .. } => base.name.span,
            other => other.span(),
        }
    }

    /// [comptime-union-anonymous] A union written out rather than named: its
    /// `T.name` is `None`.
    fn anonymous(&self) -> bool {
        self.kind == CompKind::Union && matches!(self.ty, Type::Union { .. } | Type::Nullable { .. })
    }
}

/// [comptime-hygiene] What the names a template's file sees as fns are: every
/// fn and effect member name, with the selectors that name each place it
/// comes from (`cmp@compare`, `println@Console`) — what a template written
/// there must choose between. A comptime fn is no place: it is stamped, not
/// called.
#[derive(Default)]
struct FileNames {
    callables: HashMap<String, Vec<String>>,
}

/// [comptime-hygiene] [decl-id] A file's [`FileNames`], read off its scope by
/// id over the program as written.
fn callables(ids: &crate::scope_ids::ScopeIds, decls: &crate::decl_id::DeclIndex, pre: &[&Module]) -> FileNames {
    let mut out: HashMap<String, Vec<String>> = HashMap::new();
    let is_compfn = |id: crate::decl_id::DeclId| {
        decls.fn_decl(pre, id).is_some_and(|f| f.compfn.is_some())
    };
    for (name, entries) in &ids.fns {
        let places = out.entry(name.to_string()).or_default();
        for e in entries.iter().filter(|e| !is_compfn(e.key)) {
            let place = format!("`{name}@{}`", e.module.0.last().map(String::as_str).unwrap_or(""));
            if !places.contains(&place) {
                places.push(place);
            }
        }
    }
    for (name, members) in &ids.effect_members {
        let places = out.entry(name.to_string()).or_default();
        for (e, _) in members {
            let place = format!("`{name}@{}`", e.name());
            if !places.contains(&place) {
                places.push(place);
            }
        }
    }
    FileNames { callables: out }
}

struct World<'a> {
    /// [type-identity] [decl-id] Per file, what its names mean: its scope by
    /// id in the program's interfaces; `here` is the file being expanded.
    scopes: &'a [std::sync::Arc<crate::scope_ids::ScopeIds>],
    /// [decl-id] The program's declarations as written, and where each is.
    decls: &'a crate::decl_id::DeclIndex,
    pre: &'a [&'a Module],
    /// [comptime-hygiene] Each file by its node tag [node-file]: a name is
    /// looked up in the file that wrote it, which a copy keeps until its
    /// file is numbered again after stamping.
    tag_files: HashMap<u32, usize>,
    here: std::cell::Cell<usize>,
    tables: Tables,
    /// [struct-opaque] The module being expanded: where the stamped code
    /// reads fields from.
    own: std::cell::RefCell<ModulePath>,
    module_paths: Vec<ModulePath>,
    /// [comptime-template-note] Each file's name and line starts, to say where
    /// in a template a diagnostic that lands at a stamp's site came from.
    lines: Vec<(String, Vec<u32>)>,
    /// [comptime-call] The hidden fns the file being expanded stamped for its
    /// comptime calls.
    hidden: std::cell::RefCell<HiddenFns>,
}

/// [comptime-call] What a file's comptime calls stamped: one hidden fn per
/// (template, type), by its name, or the errors stamping it reported (each
/// call meeting it reports them again, at its own site); and the fns, which
/// join the file's declarations once it is stamped.
#[derive(Default)]
struct HiddenFns {
    /// (template's file, template's name start, the type's text, the
    /// type's file tag) → the fn's name.
    memo: HashMap<(usize, u32, String, u32), Result<String, Vec<Diagnostic>>>,
    fns: Vec<FnDecl>,
}

impl<'a> World<'a> {
    /// [comptime-hygiene] The bare names a template writes that its own file
    /// does not see.
    fn site_names_of(&self, file: Option<usize>, template: &FnDecl) -> Vec<String> {
        let key = (file.unwrap_or(usize::MAX), template.name.span.start);
        self.tables
            .site_names
            .get(&key)
            .cloned()
            .unwrap_or_default()
    }

    /// [decl-id] The item `id` is, as written.
    fn item(&self, id: crate::decl_id::DeclId) -> Option<&'a Item> {
        let loc = self.decls.loc(id)?;
        let module: &'a Module = self.pre.get(loc.file)?;
        module.items.get(loc.item)
    }

    /// [comptime-root-visible] Whether the file that wrote `at` sees a struct
    /// or a `type` named `name`.
    fn declares_type(&self, name: &str, at: Span) -> bool {
        self.names_at(at).is_some_and(|h| h.structs.contains_key(name) || h.type_aliases.contains_key(name) || h.opaque_types.contains_key(name))
    }

    /// [diag-import-suggest] Every module declaring a struct or a `type` named
    /// `name`, wherever it is visible: what an unknown name suggests importing.
    fn homes_of(&self, name: &str) -> Vec<String> {
        let mut out = Vec::new();
        for (module, ast) in self.module_paths.iter().zip(self.pre) {
            let declares = ast.items.iter().any(|item| match item {
                Item::Struct(s) => s.name.name == name,
                Item::Type(t) => t.name.name == name,
                _ => false,
            });
            if declares {
                out.push(module.to_string());
            }
        }
        out
    }

    /// Every comptime fn.
    fn compfns(&self) -> impl Iterator<Item = &CompFnDecl> {
        self.tables.compfns.iter()
    }

    /// [obligation-by] Whether the file being expanded can see `module`: its
    /// own, an imported one, or one implicitly visible.
    fn sees_module(&self, module: &ModulePath) -> bool {
        self.sees_module_from(module, None)
    }

    /// [comptime-call] Whether the file that wrote `from` sees `module`; the
    /// file being expanded, without one.
    fn sees_module_from(&self, module: &ModulePath, from: Option<Span>) -> bool {
        let names = match from {
            Some(at) => self.names_at(at),
            None => self.names_here(),
        };
        names.is_some_and(|h| h.modules.iter().any(|m| *m == module))
    }

    /// [struct-opaque] Whether `name` is an opaque struct whose fields the
    /// module being expanded may not see: declared elsewhere, and this is not
    /// its `*.test.sv` annex (module `m.test`).
    fn opaque_here(&self, name: &str, at: Span) -> bool {
        let Some((module, decl)) = self.struct_decl(name, at) else {
            return false;
        };
        let own = self.own.borrow().clone();
        if !decl.opaque || *module == own {
            return false;
        }
        let annex = own.0.len() == module.0.len() + 1
            && own.0.last().is_some_and(|l| l == "test")
            && own.0[..module.0.len()] == module.0[..];
        !annex
    }

    /// [type-identity] The names of the file being expanded.
    fn names_here(&self) -> Option<&'a crate::scope_ids::ScopeIds> {
        self.scopes.get(self.here.get()).map(|s| &**s)
    }

    /// [comptime-hygiene] [type-identity] The names of the file that wrote
    /// `at` — a template's text, a field's type where its struct is declared
    /// — or, for a span no file tagged, of the file being expanded.
    fn names_at(&self, at: Span) -> Option<&'a crate::scope_ids::ScopeIds> {
        match self.tag_files.get(&at.file) {
            Some(&f) => self.scopes.get(f).map(|s| &**s),
            None => self.names_here(),
        }
    }

    /// The type a file sees by `name` — an alias or an opaque `type` — by id.
    fn type_id(here: &crate::scope_ids::ScopeIds, name: &str) -> Option<crate::decl_id::DeclId> {
        here.type_aliases.get(name).or_else(|| here.opaque_types.get(name)).copied()
    }

    /// A `type` the file sees outranks a struct of the same name, as in the
    /// checker, which expands an alias before it reads a nominal. A name's
    /// declaration is the one the file that wrote it resolves it to, through
    /// its scope (imports, renames, rungs) — nothing else (no program-wide
    /// fallback since 2026-10-30, C3.3a).
    fn struct_decl(&self, name: &str, at: Span) -> Option<(&'static ModulePath, &'a StructDecl)> {
        let here = self.names_at(at)?;
        if Self::type_id(here, name).is_some() {
            return None;
        }
        let id = *here.structs.get(name)?;
        match self.item(id)? {
            Item::Struct(s) => Some((id.module(), s)),
            _ => None,
        }
    }

    fn struct_named(&self, name: &str, at: Span) -> Option<&'a StructDecl> {
        self.struct_decl(name, at).map(|(_, d)| d)
    }

    fn type_decl(&self, name: &str, at: Span) -> Option<(&'static ModulePath, &'a TypeDecl)> {
        let id = Self::type_id(self.names_at(at)?, name)?;
        match self.item(id)? {
            Item::Type(t) => Some((id.module(), t)),
            _ => None,
        }
    }

    fn type_named(&self, name: &str, at: Span) -> Option<&'a TypeDecl> {
        self.type_decl(name, at).map(|(_, d)| d)
    }

    /// [type-identity] The `fns` group a clause names, in its file.
    fn group_named(&self, name: &str, at: Span) -> Option<&'a FnsDecl> {
        match self.item(*self.names_at(at)?.fn_groups.get(name)?)? {
            Item::Fns(g) => Some(g),
            _ => None,
        }
    }

    /// [comptime-qualifier] The comptime qualifier `name` means where `at`
    /// is written.
    fn comptime_qual(&self, name: &str, at: Span) -> Option<&'a QualifierDecl> {
        self.qual_named(name, at).filter(|q| q.comptime)
    }

    /// [comptime-eval-fns] Whether the file that wrote `at` sees a
    /// compile-time function `name`: a `comptime intrinsic fn`, which only
    /// `std.core.comptime` declares.
    fn comptime_intrinsic(&self, name: &str, at: Span) -> bool {
        self.names_at(at).and_then(|h| h.fns.get(name)).is_some_and(|entries| {
            entries.iter().any(|e| self.decls.fn_decl(self.pre, e.key).is_some_and(|f| f.compfn.is_some() && f.intrinsic))
        })
    }

    /// Whether the file that wrote `at` sees an ordinary fn `name`.
    fn runtime_fn(&self, name: &str, at: Span) -> bool {
        self.names_at(at).and_then(|h| h.fns.get(name)).is_some_and(|entries| {
            entries.iter().any(|e| self.decls.fn_decl(self.pre, e.key).is_some_and(|f| f.compfn.is_none()))
        })
    }

    /// The qualifier `name` means where `at` is written, comptime or not:
    /// the first of the name the file sees.
    fn qual_named(&self, name: &str, at: Span) -> Option<&'a QualifierDecl> {
        match self.item(*self.names_at(at)?.qualifiers.get(name)?.first()?)? {
            Item::Qualifier(q) => Some(q),
            _ => None,
        }
    }

    /// [comptime-pattern] The declaration a named type means where it is
    /// written — its module and name — for comparing two types by what they
    /// declare rather than how they are spelled.
    fn decl_of(&self, base: &TypeRef) -> Option<(ModulePath, String)> {
        let name = base.name.name.as_str();
        let here = self.names_at(base.name.span)?;
        let id = Self::type_id(here, name).or_else(|| here.structs.get(name).copied())?;
        Some((id.module().clone(), name.to_string()))
    }

    /// [comptime-docs] The doc comment of the declaration a type names — a
    /// struct, or a `type` declaration — as text.
    fn docs_of(&self, ty: &Type) -> Option<String> {
        let Type::Named { base, .. } = ty else { return None };
        let name = base.name.name.as_str();
        match self.struct_named(name, base.name.span) {
            Some(s) => doc_text(&s.docs),
            None => self.type_named(name, base.name.span).and_then(|t| doc_text(&t.docs)),
        }
    }

    fn simple_named(name: &str, span: Span) -> Type {
        Type::Named {
            qualifiers: vec![],
            base: TypeRef {
                name: Ident {
                    name: name.to_string(),
                    span,
                },
                args: vec![],
                value_args: vec![],
                from: vec![],
                at: None,
                binder: false,
                established: false,
                union_head: false,
                alias: None,
                span,
            },
        }
    }

    /// [union-struct-arm] The name a struct reads as in `T.name`: the declared one, but for the
    /// struct of a struct-like arm, which is the arm's tag (`Word`, not `Token_Word`).
    fn shown_name(&self, name: &str, at: Span) -> String {
        match self.struct_named(name, at) {
            Some(s) => match &s.union_arm {
                Some(union) => name.strip_prefix(&format!("{}_", union.name)).unwrap_or(name).to_string(),
                None => name.to_string(),
            },
            None => name.to_string(),
        }
    }

    /// [obligation-by] The target a clause is written on: the declaration in
    /// hand (its own module's, so never opaque to it).
    fn target_of_item(item: &Item) -> Option<Target> {
        match item {
            Item::Struct(s) => Some(Target {
                name: s.name.name.clone(),
                kind: CompKind::Struct,
                ty: Self::simple_named(&s.name.name, s.name.span),
                generics: s.generics.iter().map(|g| g.name.clone()).collect(),
                canbe: s.auto_qualifiers.iter().map(|q| q.name.name.clone()).collect(),
            }),
            Item::Type(t) => {
                let is_union = t.alias.as_ref().is_some_and(|a| matches!(a, Type::Union { .. } | Type::Nullable { .. }));
                // [comptime-tuple] A `type` naming a written tuple.
                let is_tuple = !t.intrinsic && matches!(t.alias, Some(Type::Tuple { .. }));
                (is_union || is_tuple).then(|| Target {
                    name: t.name.name.clone(),
                    kind: if is_union { CompKind::Union } else { CompKind::Tuple },
                    ty: Self::simple_named(&t.name.name, t.name.span),
                    generics: t.generics.iter().map(|g| g.name.clone()).collect(),
                    canbe: t.auto_qualifiers.iter().map(|q| q.name.name.clone()).collect(),
                })
            }
            _ => None,
        }
    }

    /// The target a type name denotes: a struct, or a `type` declaration
    /// whose alias is a union. Anything else is not a `by` target.
    fn target(&self, name: &str, at: Span) -> Option<Target> {
        // [struct-opaque] Kind `opaque` here: not a struct a comptime fn of kind
        // `Struct` may be stamped at.
        if self.opaque_here(name, at) {
            return None;
        }
        if let Some(s) = self.struct_named(name, at) {
            return Some(Target {
                name: name.to_string(),
                kind: CompKind::Struct,
                ty: Self::simple_named(name, s.name.span),
                generics: s.generics.iter().map(|g| g.name.clone()).collect(),
                canbe: s.auto_qualifiers.iter().map(|q| q.name.name.clone()).collect(),
            });
        }
        if let Some(t) = self.type_named(name, at) {
            // Only a declared *union* is a target: an intrinsic type has no
            // arms, and an alias of something else is not a kind a compfn is
            // bound to.
            let is_union = t.alias.as_ref().is_some_and(|a| matches!(a, Type::Union { .. } | Type::Nullable { .. }));
            // [comptime-tuple] A `type` naming a tuple is a tuple target.
            let is_tuple = !t.intrinsic && t.alias.as_ref().is_some_and(|a| self.tuple_elems(a, 0).is_some());
            if !is_union && !is_tuple {
                return None;
            }
            return Some(Target {
                name: name.to_string(),
                kind: if is_union { CompKind::Union } else { CompKind::Tuple },
                ty: Self::simple_named(name, t.name.span),
                generics: t.generics.iter().map(|g| g.name.clone()).collect(),
                canbe: t.auto_qualifiers.iter().map(|q| q.name.name.clone()).collect(),
            });
        }
        None
    }

    /// [comptime-tuple] The element types of a tuple type: written, under
    /// qualifiers, or behind an argument-less `type` alias of one. `None` for
    /// anything else.
    fn tuple_elems(&self, ty: &Type, depth: u32) -> Option<Vec<Type>> {
        match ty {
            Type::Tuple { elems, .. } => Some(elems.clone()),
            Type::QualifiedGroup { base, .. } => self.tuple_elems(base, depth),
            Type::Named { base, .. } if base.args.is_empty() && depth < 8 => {
                let t = self.type_named(base.name.name.as_str(), base.name.span)?;
                if t.intrinsic {
                    return None;
                }
                self.tuple_elems(t.alias.as_ref()?, depth + 1)
            }
            _ => None,
        }
    }

    /// [fn-by] [comptime-tuple] The target a declaration's type stamps at: a
    /// written tuple type is one by itself (it has no declaration to name);
    /// a named type is the struct or `type` it names [`World::target`].
    fn target_of_type(&self, ty: &Type) -> Option<Target> {
        if let Type::Tuple { .. } = ty {
            return Some(Target {
                name: ty.to_string(),
                kind: CompKind::Tuple,
                ty: ty.clone(),
                generics: Vec::new(),
                canbe: Vec::new(),
            });
        }
        // [comptime-union-anonymous] A union written out (`Json | Str`, `Point?`)
        // is a target by itself, with no name.
        if let Type::Union { .. } | Type::Nullable { .. } = ty {
            return Some(Target {
                name: ty.to_string(),
                kind: CompKind::Union,
                ty: ty.clone(),
                generics: Vec::new(),
                canbe: Vec::new(),
            });
        }
        let name = named_base(ty)?;
        self.target(&name, ty.span())
    }

    /// [actor-message] The arms of `Message<X>`, for an actor effect `X` the
    /// file that wrote the type sees: `X.Reserve`, … in send order — the
    /// structs declared beside `X` [actor-message], named where `X` is
    /// written. `None` for any other type.
    fn message_arms(&self, ty: &Type) -> Option<Vec<Type>> {
        let Type::Named { qualifiers, base } = ty else { return None };
        if !qualifiers.is_empty() || base.name.name != known::MESSAGE_TYPE || base.args.len() != 1 {
            return None;
        }
        let (module, _) = self.type_decl(known::MESSAGE_TYPE, base.name.span)?;
        if *module != ModulePath::std(&["core", "actor"]) {
            return None;
        }
        let Type::Named { qualifiers: q, base: arg } = &base.args[0] else { return None };
        if !q.is_empty() || !arg.args.is_empty() {
            return None;
        }
        let id = *self.names_at(arg.name.span)?.effects.get(arg.name.name.as_str())?;
        let Item::Effect(e) = self.item(id)? else { return None };
        if !e.is_actor || !e.generics.is_empty() {
            return None;
        }
        // The arms as the file names them: after the effect as written.
        let written = &arg.name.name;
        let arms: Vec<Type> = e
            .fns
            .iter()
            .enumerate()
            .filter(|(_, f)| f.is_send)
            .map(|(idx, _)| {
                let arm = crate::message::arm_name(e, idx);
                let tail = arm.split_once('.').map(|(_, t)| t.to_string()).unwrap_or(arm);
                Self::simple_named(&format!("{written}.{tail}"), arg.name.span)
            })
            .collect();
        (!arms.is_empty()).then_some(arms)
    }

    /// The declared arms of a union type, flattened through nullables and
    /// nested written unions (what a `T?` of a union means) but **not**
    /// through an alias, whose arms are positional over its own declaration
    /// [type-union-arm-identity].
    fn arms_of(&self, ty: &Type) -> Vec<Type> {
        match ty {
            Type::Union { arms, .. } => arms.iter().flat_map(|a| self.arms_of(a)).collect(),
            Type::Nullable { inner, span } => {
                let mut arms = self.arms_of(inner);
                arms.push(Self::simple_named("None", *span));
                arms
            }
            Type::QualifiedGroup { base, .. } => self.arms_of(base),
            other => vec![other.clone()],
        }
    }

    /// [comptime-union-flat] The arms a stamp sees: in the order they are
    /// spelled, a named union among them expanded in place in its own
    /// declared order (so `Json | Str` is `Num | Txt | Nul | Str`), each
    /// arm once, where it is first spelled.
    fn flat_arms(&self, ty: &Type) -> Vec<Type> {
        let mut out: Vec<Type> = Vec::new();
        self.push_flat_arms(ty, 0, false, &mut out);
        out
    }

    /// `in_set`: `ty` is an arm of a union written with `|`, where a named
    /// union is one arm [union-nominal]; at the top and under `?` it is
    /// spelled out (a set with `None` stays flat).
    fn push_flat_arms(&self, ty: &Type, depth: u32, in_set: bool, out: &mut Vec<Type>) {
        match ty {
            Type::Union { arms, .. } => {
                let keep = !arms.iter().any(Self::is_none_arm);
                for a in arms {
                    self.push_flat_arms(a, depth, keep, out);
                }
            }
            Type::Nullable { inner, span } => {
                self.push_flat_arms(inner, depth, false, out);
                self.push_flat_arms(&Self::simple_named("None", *span), depth, false, out);
            }
            Type::QualifiedGroup { base, .. } => self.push_flat_arms(base, depth, in_set, out),
            Type::Named { qualifiers, base } if qualifiers.is_empty() && base.args.is_empty() && depth < 8 => {
                let alias = self
                    .type_named(base.name.name.as_str(), base.name.span)
                    .filter(|t| !t.intrinsic)
                    .and_then(|t| t.alias.as_ref())
                    .filter(|a| matches!(a, Type::Union { .. } | Type::Nullable { .. }));
                match alias {
                    Some(alias) if in_set && self.is_nominal_body(alias) => self.push_arm_once(ty, out),
                    Some(alias) => self.push_flat_arms(alias, depth + 1, false, out),
                    None => self.push_arm_once(ty, out),
                }
            }
            other => self.push_arm_once(other, out),
        }
    }

    fn is_none_arm(arm: &Type) -> bool {
        matches!(arm, Type::Nullable { .. }) || matches!(arm, Type::Named { qualifiers, base } if qualifiers.is_empty() && base.args.is_empty() && base.name.name == "None")
    }

    /// [union-nominal] Whether a union's body declares a union that is a type of its own,
    /// one arm wherever it is an arm: one with no `None` arm (that one stays the flat
    /// structural union until optionals are named), no literal arm (a literal union has no
    /// ceiling yet) and no arm carrying a claim, `Mut` or projection (the checker keeps such a
    /// union structural, read by its arms, until claims on arms are built).
    fn is_nominal_body(&self, body: &Type) -> bool {
        let literal = |a: &Type| matches!(a, Type::Literal { .. } | Type::QualifiedLiteral { .. });
        matches!(body, Type::Union { arms, .. } if !arms.iter().any(|a| Self::is_none_arm(a) || literal(a) || self.arm_has_claim_below(a, false)))
    }

    /// [union-claim] [`Self::arm_has_claim`] at an arm's top, where `Mut` stays in the
    /// payload (`Mut InEntry`, `Got Mut A`) and so does a declared claim under a tag
    /// (`Full NonEmpty Str`, no value arguments): the checker's `plain_union_arm` agrees.
    fn arm_has_claim_below(&self, arm: &Type, tagged: bool) -> bool {
        let quals = match arm {
            Type::Named { qualifiers, .. } | Type::QualifiedGroup { qualifiers, .. } => qualifiers,
            _ => return false,
        };
        let language = |q: &TypeRef| matches!(q.name.name.as_str(), "Mut" | "proj" | "ref" | "once" | "Linear" | "linear");
        let declared = |q: &TypeRef| self.qual_named(&q.name.name, q.name.span).is_some();
        let tagged = tagged || quals.iter().any(|q| !language(q) && !declared(q));
        let kept = |q: &TypeRef| q.from.is_empty() && q.args.is_empty() && q.value_args.is_empty() && (q.name.name == "Mut" || (tagged && declared(q)));
        if quals.iter().any(|q| (language(q) || declared(q)) && !kept(q)) {
            return true;
        }
        match arm {
            Type::QualifiedGroup { base, .. } if !matches!(**base, Type::Union { .. }) => self.arm_has_claim_below(base, tagged),
            Type::QualifiedGroup { base, .. } => self.arm_has_claim(base),
            _ => false,
        }
    }

    /// Whether an arm carries a qualifier that is no tag: a declared qualifier (a claim or a
    /// provenance qualifier) or one of the language's (`Mut`, `proj`, `ref`, `once`).
    fn arm_has_claim(&self, arm: &Type) -> bool {
        let quals = match arm {
            Type::Named { qualifiers, .. } | Type::QualifiedGroup { qualifiers, .. } => qualifiers,
            _ => return false,
        };
        let inner = match arm {
            Type::QualifiedGroup { base, .. } => self.arm_has_claim(base),
            _ => false,
        };
        inner || quals.iter().any(|q| matches!(q.name.name.as_str(), "Mut" | "proj" | "ref" | "once" | "Linear" | "linear") || self.qual_named(&q.name.name, q.name.span).is_some())
    }

    /// Each arm once: a bare name by the declaration it names where it is
    /// written (so `Num` from another file's alias and a local `Num` stay
    /// two arms, and a renamed import is the type it renames), anything else
    /// by its text with aliases expanded. (A
    /// wrong merge or split is never silent: the stamped `when` misses an
    /// arm, or has a branch no arm reaches, and is refused.)
    fn push_arm_once(&self, arm: &Type, out: &mut Vec<Type>) {
        let key = self.arm_identity(arm);
        if !out.iter().any(|a| self.arm_identity(a) == key) {
            out.push(arm.clone());
        }
    }

    /// [union-nominal] An arm's tag: the tag written before it, else the name of
    /// its outermost named type (a named union's own name), as a union's
    /// declaration derives it.
    fn arm_tag(&self, arm: &Type) -> String {
        let last = |n: &str| n.rsplit('.').next().unwrap_or(n).to_string();
        match arm {
            Type::Named { qualifiers, .. } | Type::QualifiedGroup { qualifiers, .. }
                if qualifiers.first().is_some_and(|q| self.qual_named(&q.name.name, q.name.span).is_none() && !matches!(q.name.name.as_str(), "Mut" | "proj" | "ref" | "once")) =>
            {
                last(&qualifiers[0].name.name)
            }
            Type::QualifiedGroup { base, .. } => self.arm_tag(base),
            Type::Named { base, .. } => last(&base.name.name),
            Type::Nullable { .. } => "Option".to_string(),
            Type::Array { .. } => "Array".to_string(),
            Type::Literal { value, .. } | Type::QualifiedLiteral { value, .. } => value.to_string(),
            other => self.normalized(other),
        }
    }

    /// [comptime-union-flat] [comptime-union-identity] What tells two arms
    /// apart before resolution, and what `Arm.type_hash` hashes: a bare name
    /// as its declaring module and declared name, the same in every compile.
    fn arm_identity(&self, arm: &Type) -> String {
        self.arm_identity_at(arm, 0)
    }

    /// [union-derive] An arm a union declares with a tag of its own (`Circle Int`,
    /// `Gone`): the tag, and the payload type it wraps, `None` for a tag with no payload.
    /// A plain arm, which is its type's name as tag, is no such arm.
    fn tag_split(&self, arm: &Type) -> Option<(String, Option<Type>)> {
        self.tag_split_in(arm, &[])
    }

    /// [`Self::tag_split`] where `generics` are type parameters in scope: a bare one is a
    /// plain arm, never a tag with no payload.
    fn tag_split_in(&self, arm: &Type, generics: &[String]) -> Option<(String, Option<Type>)> {
        let language = |q: &str| matches!(q, "Mut" | "proj" | "ref" | "once" | "Linear" | "linear");
        match arm {
            Type::Marked { inner, .. } => self.tag_split_in(inner, generics),
            Type::Named { qualifiers, base } => match qualifiers.split_first() {
                Some((first, rest)) if !language(&first.name.name) && self.qual_named(&first.name.name, first.name.span).is_none() => {
                    let tag = first.name.name.rsplit('.').next().unwrap_or(&first.name.name).to_string();
                    Some((tag, Some(Type::Named { qualifiers: rest.to_vec(), base: base.clone() })))
                }
                Some(_) => None,
                None => {
                    let (name, at) = (base.name.name.as_str(), base.name.span);
                    let known = name == "None"
                        || generics.iter().any(|g| g == name)
                        || name.contains('.')
                        || !base.args.is_empty()
                        || self.struct_named(name, at).is_some()
                        || self.type_named(name, at).is_some()
                        || self.qual_named(name, at).is_some()
                        || name.starts_with(|c: char| !c.is_uppercase());
                    (!known).then(|| (name.to_string(), None))
                }
            },
            Type::QualifiedGroup { qualifiers, base, span } => match qualifiers.split_first() {
                Some((first, rest)) if !language(&first.name.name) && self.qual_named(&first.name.name, first.name.span).is_none() => {
                    let tag = first.name.name.rsplit('.').next().unwrap_or(&first.name.name).to_string();
                    let payload = if rest.is_empty() { (**base).clone() } else { Type::QualifiedGroup { qualifiers: rest.to_vec(), base: base.clone(), span: *span } };
                    Some((tag, Some(payload)))
                }
                _ => None,
            },
            _ => None,
        }
    }

    /// [union-derive] The type an arm's own function takes when the arm is told apart from its
    /// union's own function by more than its type: the payload of a declared tag, or a named
    /// union (`Json` in `Json | Str`), whose one-arm subset is also a subset of the union that
    /// holds it. `None` for an arm the narrowed subject already names.
    fn own_function_payload(&self, arm: &Type, generics: &[String]) -> Option<Type> {
        if let Some((_, payload)) = self.tag_split_in(arm, generics) {
            return payload;
        }
        let Type::Named { qualifiers, base } = arm else { return None };
        let named_union = qualifiers.is_empty()
            && base.args.is_empty()
            && self
                .type_named(base.name.name.as_str(), base.name.span)
                .filter(|t| !t.intrinsic)
                .and_then(|t| t.alias.as_ref())
                .is_some_and(|a| matches!(a, Type::Union { .. } | Type::Nullable { .. }));
        named_union.then(|| arm.clone())
    }

    fn arm_identity_at(&self, arm: &Type, depth: u32) -> String {
        // [union-derive] Two arms of one payload type are two arms by their tags.
        if let Some((tag, payload)) = self.tag_split(arm) {
            let inner = payload.map(|p| self.arm_identity_at(&p, depth)).unwrap_or_default();
            return format!("{tag}:{inner}");
        }
        if let Type::Named { qualifiers, base } = arm {
            let (name, at) = (base.name.name.as_str(), base.name.span);
            if qualifiers.is_empty() && base.args.is_empty() && name != "None" {
                if let Some((module, s)) = self.struct_decl(name, at) {
                    return format!("{module}.{}", s.name.name);
                }
                if let Some((module, t)) = self.type_decl(name, at) {
                    // [union-nominal] A named union is its own type, apart from another of the
                    // same arms.
                    if let (Some(alias), false, true) = (&t.alias, t.intrinsic, depth < 8) {
                        if !self.is_nominal_body(alias) {
                            return self.arm_identity_at(alias, depth + 1);
                        }
                    }
                    return format!("{module}.{}", t.name.name);
                }
                // [union-ceiling] `Source.Manual`, an arm named through its union, is the arm.
                if let Some(arm) = self.qualified_arm(name, at).filter(|_| depth < 8) {
                    return self.arm_identity_at(&arm, depth + 1);
                }
            }
        }
        self.normalized(arm)
    }

    /// [union-ceiling] The arm `name` (`Source.Manual`) names when it is a plain
    /// arm of the union alias its first part names where it is written.
    fn qualified_arm(&self, name: &str, at: Span) -> Option<Type> {
        let (union, tag) = name.rsplit_once('.')?;
        let (_, t) = self.type_decl(union, at)?;
        let Some(Type::Union { arms, .. }) = &t.alias else { return None };
        arms.iter()
            .find(|a| matches!(a, Type::Named { qualifiers, base } if qualifiers.is_empty() && base.args.is_empty() && base.name.name == tag))
            .cloned()
    }

    /// [obligation-by] [fn-by] Which compfn a `by` names for `member` at a
    /// type of `kind`: a module's compfn of that name and kind, or a compfn
    /// named directly (the function form).
    /// The module a picked comptime fn lives in, beside it.
    fn compfn_of(&self, decl: &FnDecl) -> Option<&CompFnDecl> {
        self.compfns()
            .find(|c| std::ptr::eq(&c.decl, decl) || (c.decl.name.span == decl.name.span && c.decl.name.name == decl.name.name))
    }

    /// The picked template, its module, and [comptime-hygiene] its file.
    fn pick_with_module(
        &self,
        member: &str,
        by: &ByRef,
        kind: CompKind,
        diags: &mut Vec<Diagnostic>,
    ) -> Option<(FnDecl, ModulePath, Option<usize>)> {
        let decl = self.pick_inner(member, by, kind, diags)?;
        let from = self.compfn_of(&decl);
        let module = from.map(|c| c.module.clone()).unwrap_or(ModulePath(vec![]));
        let file = from.map(|c| c.file);
        Some((decl, module, file))
    }

    fn pick_inner(
        &self,
        member: &str,
        by: &ByRef,
        kind: CompKind,
        diags: &mut Vec<Diagnostic>,
    ) -> Option<FnDecl> {
        let path: Vec<&str> = by.path.iter().map(|p| p.name.as_str()).collect();
        // The module reading: any unambiguous suffix of the path [mod-suffix],
        // so `by auto` reaches `std.core.auto` as `size@list` reaches `std.core.list`
        // — among the modules the stamping file can see [obligation-by]: its
        // own, what it imports, what is implicitly visible. A project module
        // `auto` is no second candidate for std's `by auto`, nor for a file
        // that does not import it.
        let modules: Vec<&ModulePath> = self
            .module_paths
            .iter()
            .filter(|m| m.matches_suffix(&path) && self.sees_module(m))
            .collect();
        let mut seen = std::collections::HashSet::new();
        let modules: Vec<&ModulePath> = modules.into_iter().filter(|m| seen.insert(m.to_string())).collect();
        // The function reading: a comptime fn of that name, of the target's
        // kind, in a module the file can see — or in the module the `@`
        // selector names.
        let fn_candidates: Vec<&CompFnDecl> = if path.len() == 1 {
            let sel: Option<Vec<&str>> = match &by.at {
                Some(ByAt::Fn(sel)) => Some(sel.iter().map(|p| p.name.as_str()).collect()),
                _ => None,
            };
            self.compfns_named(path[0], sel.as_deref(), kind, None)
        } else {
            Vec::new()
        };
        // [obligation-by] Both readings fit and nothing was written to choose:
        // refused, naming the two spellings, rather than defaulting to one
        // (user decision 2026-09-29).
        if by.at.is_none() && !modules.is_empty() && !fn_candidates.is_empty() {
            let module = modules[0];
            let fn_module = &fn_candidates[0].module;
            diags.push(Diagnostic::error(
                messages::obligation_by_ambiguous_by(&by.text(), module, fn_module),
                by.span,
            ));
            return None;
        }
        let want_module = match &by.at {
            Some(ByAt::Module(_)) => true,
            Some(ByAt::Fn(_)) => false,
            None => !modules.is_empty(),
        };
        if want_module {
            if modules.len() > 1 {
                let names: Vec<String> = modules.iter().map(|m| format!("`{m}`")).collect();
                diags.push(Diagnostic::error(
                    messages::obligation_by_several_modules(&by.text(), modules.len(), &names.join(", ")),
                    by.span,
                ));
                return None;
            }
            let Some(module) = modules.first() else {
                diags.push(Diagnostic::error(
                    messages::obligation_by_no_module(&by.text(), &self.unseen(&path)),
                    by.span,
                ));
                return None;
            };
            let mut candidates: Vec<&FnDecl> = self
                .compfns()
                .filter(|c| &c.module == *module && base_name(&c.decl.name.name) == member)
                .map(|c| &c.decl)
                .collect();
            if candidates.is_empty() {
                diags.push(Diagnostic::error(
                    messages::obligation_by_module_lacks_member(module, member, &by.text()),
                    by.span,
                ));
                return None;
            }
            candidates.retain(|c| c.compfn.as_ref().and_then(|c| c.bound.as_ref()).is_some_and(|(k, _)| *k == kind));
            return match candidates.len() {
                0 => {
                    diags.push(Diagnostic::error(
                        messages::comptime_bound_wrong_kind(module, member, kind.word()),
                        by.span,
                    ));
                    None
                }
                1 => Some(candidates[0].clone()),
                _ => {
                    diags.push(Diagnostic::error(
                        messages::comptime_bound_duplicate(module, member, kind.word()),
                        by.span,
                    ));
                    None
                }
            };
        }
        match fn_candidates.len() {
            1 => return Some(fn_candidates[0].decl.clone()),
            n if n > 1 => {
                let places: Vec<String> = fn_candidates.iter().map(|c| format!("`{}`", c.module)).collect();
                diags.push(Diagnostic::error(
                    messages::fn_by_ambiguous_compfn(&by.text(), n, kind.word(), &places.join(", ")),
                    by.span,
                ));
                return None;
            }
            _ => {}
        }
        diags.push(Diagnostic::error(
            messages::obligation_by_names_nothing(&by.text(), member, &self.unseen(&path)),
            by.span,
        ));
        None
    }

    /// [obligation-by] [comptime-call] The function reading of a template
    /// name: the comptime fns of that name and bound kind in a module the
    /// file can see, narrowed by an `@` selector when one is written.
    /// A comptime call's are the ones the file that wrote it sees (`from`:
    /// the template's text), a `by`'s the file being expanded.
    fn compfns_named(&self, name: &str, sel: Option<&[&str]>, kind: CompKind, from: Option<Span>) -> Vec<&CompFnDecl> {
        self.compfns()
            .filter(|c| base_name(&c.decl.name.name) == name && self.sees_module_from(&c.module, from))
            .filter(|c| c.decl.compfn.as_ref().and_then(|c| c.bound.as_ref()).is_some_and(|(k, _)| *k == kind))
            .filter(|c| sel.is_none_or(|sel| c.module.matches_suffix(sel)))
            .collect()
    }

    /// [comptime-call] The template a comptime call `[name@sel(…)]` names at
    /// a type of `kind`: the function reading of `by name@sel` (a call names
    /// a function, so there is no module reading), with its module and file.
    /// `Err(None)` when the name has no template of that kind.
    fn pick_call(&self, call: &str, name: &str, sel: Option<&[&str]>, kind: CompKind, from: Span) -> Result<(FnDecl, ModulePath, Option<usize>), Option<messages::Message>> {
        let found = self.compfns_named(name, sel, kind, Some(from));
        match found.as_slice() {
            [one] => Ok((one.decl.clone(), one.module.clone(), Some(one.file))),
            [] => Err(None),
            many => {
                let places: Vec<String> = many.iter().map(|c| format!("`{}`", c.module)).collect();
                Err(Some(messages::comptime_call_ambiguous(call, name, kind.word(), &places.join(", "))))
            }
        }
    }

    /// [comptime-call] Whether any template of `name` (narrowed by `sel`)
    /// is visible, of any kind: what tells "no template of this kind" from
    /// "no such template".
    fn has_template(&self, name: &str, sel: Option<&[&str]>, from: Span) -> bool {
        [CompKind::Struct, CompKind::Union, CompKind::Tuple].into_iter().any(|k| !self.compfns_named(name, sel, k, Some(from)).is_empty())
    }

    /// [obligation-by] For a `by` path that names nothing the file can see:
    /// the imports that would make it name something, as the end of the
    /// message (empty when there are none).
    fn unseen(&self, path: &[&str]) -> String {
        self.unseen_from(path, None)
    }

    /// [`World::unseen`] for the file that wrote `from`.
    fn unseen_from(&self, path: &[&str], from: Option<Span>) -> String {
        let mut found: Vec<String> = self
            .module_paths
            .iter()
            // A comptime call (`from`) names a function only.
            .filter(|m| from.is_none() && m.matches_suffix(path) && !self.sees_module(m))
            .map(|m| m.to_string())
            .collect();
        if let [only] = path {
            found.extend(
                self.compfns()
                    .filter(|c| base_name(&c.decl.name.name) == *only && !self.sees_module_from(&c.module, from))
                    .map(|c| c.module.to_string()),
            );
        }
        found.sort();
        found.dedup();
        if found.is_empty() {
            return String::new();
        }
        let imports: Vec<String> = found.iter().map(|m| format!("`import {m}`")).collect();
        format!("; `{}` is not imported here: add {}", found.join("`, `"), imports.join(" or "))
    }

    fn classify(&self, ty: &Type, generics: &[String], depth: u32) -> TypeKindWord {
        match ty {
            Type::Literal { .. } | Type::QualifiedLiteral { .. } | Type::StructArm { .. } => TypeKindWord::Basic,
            Type::Union { .. } | Type::Nullable { .. } => TypeKindWord::Union,
            Type::Spread { .. } => TypeKindWord::Union,
            Type::Marked { inner, .. } => self.classify(inner, generics, depth),
            Type::Tuple { .. } => TypeKindWord::Tuple,
            Type::Fn { .. } => TypeKindWord::FnType,
            Type::Array { .. } => TypeKindWord::Basic,
            Type::QualifiedGroup { base, .. } => self.classify(base, generics, depth),
            Type::Named { base, .. } => {
                let name = base.name.name.as_str();
                if generics.iter().any(|g| g == name) {
                    return TypeKindWord::Generic;
                }
                // [actor-message] `Message<X>` is the union of its arms.
                if self.message_arms(ty).is_some() {
                    return TypeKindWord::Union;
                }
                let at = base.name.span;
                if self.struct_named(name, at).is_some() {
                    // [struct-opaque] Outside its module an opaque struct is
                    // kind `opaque`: a comptime body there calls the type's
                    // own functions instead of walking fields it may not see.
                    if self.opaque_here(name, at) {
                        return TypeKindWord::Basic;
                    }
                    return TypeKindWord::Struct;
                }
                if let Some(t) = self.type_named(name, at) {
                    if t.intrinsic {
                        return TypeKindWord::Basic;
                    }
                    if let Some(alias) = &t.alias {
                        if depth < 8 {
                            return self.classify(alias, generics, depth + 1);
                        }
                    }
                }
                TypeKindWord::Basic
            }
        }
    }

    fn canbe(&self, ty: &Type, qual: &str) -> bool {
        match ty {
            Type::Named { base, .. } => {
                if let Some(s) = self.struct_named(base.name.name.as_str(), base.name.span) {
                    return s.auto_qualifiers.iter().any(|q| q.name.name == qual);
                }
                if let Some(t) = self.type_named(base.name.name.as_str(), base.name.span) {
                    return t.auto_qualifiers.iter().any(|q| q.name.name == qual);
                }
                false
            }
            Type::QualifiedGroup { base, .. } => self.canbe(base, qual),
            _ => false,
        }
    }

    /// A type's text with aliases expanded one level and qualifiers erased
    /// [qual-erasure], for the compile-time `is <Type>` test.
    fn normalized(&self, ty: &Type) -> String {
        self.normalized_in(ty, &mut Vec::new())
    }

    /// `seen` holds the aliases being read, so a union that names itself
    /// (`type Expr = Num Int | Add List<Expr>`) reads as its name inside
    /// itself instead of for ever.
    fn normalized_in(&self, ty: &Type, seen: &mut Vec<String>) -> String {
        match ty {
            Type::Literal { value, .. } | Type::QualifiedLiteral { value, .. } => value.to_string(),
            Type::StructArm { tag, .. } => tag.name.clone(),
            Type::Named { base, .. } => {
                if let Some(t) = self.type_named(base.name.name.as_str(), base.name.span) {
                    if let Some(alias) = &t.alias {
                        if base.args.is_empty() && !t.intrinsic {
                            if !seen.contains(&base.name.name) {
                                seen.push(base.name.name.clone());
                                let out = self.normalized_in(alias, seen);
                                seen.pop();
                                return out;
                            }
                        }
                    }
                }
                let mut stripped = base.clone();
                stripped.span = Span::new(0, 0);
                let mut out = stripped.name.name.clone();
                if !stripped.args.is_empty() {
                    let args: Vec<String> = stripped.args.iter().map(|a| self.normalized_in(a, seen)).collect();
                    out.push('<');
                    out.push_str(&args.join(", "));
                    out.push('>');
                }
                out
            }
            Type::QualifiedGroup { base, .. } => self.normalized_in(base, seen),
            Type::Union { arms, .. } => {
                let arms: Vec<String> = arms.iter().map(|a| self.normalized_in(a, seen)).collect();
                arms.join(" | ")
            }
            Type::Nullable { inner, .. } => format!("{} | None", self.normalized_in(inner, seen)),
            Type::Spread { inner, .. } => format!("...{}", self.normalized_in(inner, seen)),
            Type::Marked { inner, .. } => format!("?{}", self.normalized_in(inner, seen)),
            Type::Tuple { elems, .. } => {
                let elems: Vec<String> = elems.iter().map(|e| self.normalized_in(e, seen)).collect();
                format!("({})", elems.join(", "))
            }
            Type::Array { elem, .. } => format!("Array<{}>", self.normalized_in(elem, seen)),
            Type::Fn { .. } => ty.to_string(),
        }
    }
}

/// One `by` site's stamping of one compfn at one target.
struct Stamper<'w> {
    world: &'w World<'w>,
    target: &'w Target,
    template: &'w FnDecl,
    by: &'w ByRef,
    /// [node-origin] The file's next expansion id.
    next_expn: &'w mut u32,
    /// The file the template is written in, for the note on a diagnostic
    /// that lands at the stamp's site [comptime-template-note].
    template_file: Option<usize>,
}

impl<'w> Stamper<'w> {
    fn at(mut self, template_file: Option<usize>) -> Self {
        self.template_file = template_file;
        self
    }

    fn new(
        world: &'w World<'w>,
        target: &'w Target,
        template: &'w FnDecl,
        by: &'w ByRef,
        next_expn: &'w mut u32,
    ) -> Self {
        Stamper {
            world,
            target,
            template,
            by,
            next_expn,
            template_file: None,
        }
    }

    fn generic_refused(&self, site: Span) -> Option<Diagnostic> {
        if self.target.generics.is_empty() {
            return None;
        }
        Some(Diagnostic::error(
            messages::comptime_generic_generic_target(
                &self.target.name,
                &self.template.name.name,
                &self.target.generics[0],
                &group_for(&self.template.name.name),
            ),
            site,
        ))
    }

    /// [comptime-generic] What stamping at a **generic** target needs (ROADMAP
    /// §0j 6i, decided with §2c): the target's type parameters, their `canbe`
    /// opt-ins, and one implicit group per parameter a field (or arm) mentions
    /// — `?Ordered<T>` for `cmp`, `?Eq<T>` for `eq`, `?Hashed<T>` for `hash`,
    /// `?ToStr<T>` for `to_str`. A copy meeting an opaque `T` has nothing to
    /// call but what the caller hands in, so the need is the signature's —
    /// and so it follows the **member** being declared, not the template's
    /// name. `None` for a member whose capability has no group to ask for.
    fn generic_needs(&self, member: &str, site: Span) -> Option<(Vec<Ident>, (Vec<(Ident, TypeRef)>, Vec<(Ident, TypeRef)>), Vec<TypeRef>)> {
        let group = match member {
            "cmp" => known::ORDERED_GROUP,
            "eq" => known::EQ_GROUP,
            "hash" => known::HASHED_GROUP,
            "to_str" => known::TO_STR_GROUP,
            _ => return None,
        };
        let (generics, canbe, parts): (Vec<Ident>, (Vec<(Ident, TypeRef)>, Vec<(Ident, TypeRef)>), Vec<Type>) =
            if let Some(s) = self.world.struct_named(&self.target.name, self.target.at()) {
                (s.generics.clone(), (s.generic_canbe.clone(), s.generic_not_canbe.clone()), s.fields.iter().filter_map(|f| f.ty.clone()).collect())
            } else if let Some(t) = self.world.type_named(&self.target.name, self.target.at()) {
                let arms = t.alias.as_ref().map(|a| self.world.arms_of(a)).unwrap_or_default();
                (t.generics.clone(), (t.generic_canbe.clone(), t.generic_not_canbe.clone()), arms)
            } else {
                return None;
            };
        let needs = generics
            .iter()
            .filter(|g| parts.iter().any(|t| crate::check::type_mentions_generic(t, &g.name)))
            .map(|g| {
                let Type::Named { mut base, .. } = World::simple_named(group, site) else { unreachable!() };
                base.args = vec![World::simple_named(&g.name, site)];
                base
            })
            .collect();
        let generics = generics.into_iter().map(|g| Ident { name: g.name, span: site }).collect();
        Some((generics, canbe, needs))
    }

    /// [comptime-union-order] Whether a declaration's `declared` type, where
    /// the stamp takes `stamped`, is the union stamped at spelled the same
    /// way: the same arms, flattened, in the same order. `None` where the
    /// template's type there (`template`) is not its bound union itself,
    /// either type is not a union, or the stamp is not at one.
    fn union_spelling(world: &World, target: &Target, bound: Option<&str>, template: &Type, declared: &Type, stamped: &Type) -> Option<bool> {
        let binds = matches!(template, Type::Named { base, .. } if base.args.is_empty() && Some(base.name.name.as_str()) == bound);
        let is_union = |t: &Type| world.classify(t, &[], 0) == TypeKindWord::Union && world.message_arms(t).is_none();
        if !binds || target.kind != CompKind::Union || !is_union(declared) || !is_union(stamped) {
            return None;
        }
        let keys = |t: &Type| -> Vec<String> { world.flat_arms(t).iter().map(|a| world.arm_identity(a)).collect() };
        Some(keys(declared) == keys(stamped))
    }

    /// [obligation-by] [fn-by] The declaration a clause stamps for one member
    /// of its group: exactly the `fn … by X` it stands for (user decision
    /// 2026-10-14). Its signature is the **member's**, with the group's
    /// parameter — `self` at the clause — substituted by the target, and for
    /// a generic target the additions [comptime-generic] makes: the target's
    /// type parameters, their `canbe` opt-ins and the implicit groups its
    /// fields need. No body: [`Stamper::stamp_into`] supplies it, as for a
    /// written declaration. The member's nodes are made by the stamp [node-origin]
    /// (`ExpansionKind::Made`), so a diagnostic about the signature lands at
    /// the `by` site.
    fn member_decl(self, group: &FnsDecl, member: &FnDecl) -> Result<FnDecl, Vec<Diagnostic>> {
        let site = self.by.span;
        let generic = if self.target.generics.is_empty() {
            None
        } else {
            match self.generic_needs(&member.name.name, site) {
                Some(needs) => Some(needs),
                None => return Err(vec![self.generic_refused(site).expect("generic target")]),
            }
        };
        let mut f = member.clone();
        let mut made = Retag::fresh(self.next_expn);
        let mut expansions = vec![ExpansionRecord { id: made.expn, parent: 0, kind: ExpansionKind::Made }];
        visit_mut::walk_fn(&mut made, &mut f);
        // `self`: the group's parameters stand for the target (at a generic
        // one, applied to its own parameters). Each is renamed apart first,
        // so a target parameter of the same name (`Ordered<T>` at
        // `Wrapper<T>`) is never substituted again.
        let mut target = self.target.ty.clone();
        if generic.is_some() {
            if let Type::Named { base, .. } = &mut target {
                base.args = self.target.generics.iter().map(|g| World::simple_named(g, site)).collect();
            }
        }
        let mut names = Vec::new();
        // [effect-var] A `by` clause's arguments are all `self`, so a trailing
        // effect variable of the group is left out — `[]`: the declared
        // member performs nothing.
        if let Some(effs) = &mut f.effects {
            effs.retain(|e| !matches!(e, EffectRef::Effect(r) | EffectRef::Claimed { effect: r, .. } if group.effect_generics.iter().any(|g| g.name == r.name.name)));
        }
        for (i, g) in group.generics.iter().enumerate() {
            let fresh = format!("__Group{i}_");
            let mut rename = RenameIdent { from: g.name.clone(), to: fresh.clone() };
            visit_mut::walk_fn(&mut rename, &mut f);
            names.push(fresh);
        }
        let mut subst = SubstSelf { names: &names, target: &target };
        visit_mut::walk_fn(&mut subst, &mut f);
        // [comptime-generic] One `by` site stamps several members (`Hashed`'s
        // `hash` and `eq`), and a generic stamp's implicits are looked up by
        // its name's span: each gets an expansion of its own [node-origin], whose
        // diagnostics land at the site.
        let name_span = if generic.is_some() {
            let named = Retag::fresh(self.next_expn);
            expansions.push(ExpansionRecord {
                id: named.expn,
                parent: 0,
                kind: ExpansionKind::Member {
                    label: format!("`{}` stamped at `{}`", self.template.name.name, self.target.name),
                },
            });
            member.name.span.in_expansion(named.expn)
        } else {
            site
        };
        f.generics.clear();
        f.generic_canbe.clear();
        f.generic_not_canbe.clear();
        if let Some((generics, (canbe, not_canbe), needs)) = generic {
            f.generics = generics;
            f.generic_canbe = canbe;
            f.generic_not_canbe = not_canbe;
            f.implicit_groups.extend(needs);
        }
        f.compfn = None;
        f.body = None;
        f.by = Some(self.by.clone());
        f.docs = vec![format!(
            "The `{}` of [{}], stamped from `{}`'s `compfn` [obligation-by].",
            f.name.name, self.target.name, self.by.text()
        )];
        // Carries the name's region to the stamp `stamp_into` records.
        f.stamped = Some(Stamp {
            compfn: self.template.name.name.clone(),
            from: self.by.text(),
            at_type: self.target.name.clone(),
            site,
            expansions,
            roots: Vec::new(),
            template_file: None,
            site_names: Vec::new(),
            scopes: Vec::new(),
        });
        f.span = site;
        f.name.span = name_span;
        Ok(f)
    }

    /// [fn-by] [obligation-by] Stamps the body of a declaration — a written
    /// `fn … by X`, or the one a clause declares per member
    /// ([`Stamper::member_decl`]). **The declaration's signature is the
    /// stamped fn's** (user decision 2026-10-14): its types, return type,
    /// effect list and deduction clause (written or defaulted
    /// [deduce-default]). The template supplies only the body: it is
    /// instantiated at the target, and its parameter types and return type
    /// are checked against the declaration's, positionally (a clearer error
    /// than the body's type errors would be), and its parameter names too —
    /// the declaration names its parameters as the template does (user
    /// decision 2026-10-30), so the body is the template's as written. Its
    /// own effect list and deductions do not count: the checker holds the
    /// body to the declared contract, as it holds any body to its signature.
    fn stamp_into(self, f: &mut FnDecl, declared: Declared<'_>) -> Result<(), Vec<Diagnostic>> {
        let site = f.by.as_ref().map(|b| b.span).unwrap_or(f.span);
        let mut inst = self.template.clone();
        // [node-origin] The template copied whole: every node keeps its span in
        // the template, under this stamp's expansion.
        let mut whole = Retag::fresh(self.next_expn);
        let template_expn = whole.expn;
        visit_mut::walk_fn(&mut whole, &mut inst);
        let mut param = self.template.compfn.as_ref().and_then(|c| c.bound.as_ref()).map(|(_, id)| id.name.clone());
        let bound = param.clone();
        // [comptime-generic] At a generic target (a clause's, or a written
        // declaration's own type parameters) the template's own parameter is
        // renamed out of the way of the target's (`cmp<T is Struct>` stamped
        // at `Wrapper<T>`): the substitution `T` → `Wrapper<T>` would
        // otherwise meet its own `T`.
        let mut target = self.target.clone();
        // The substitution visits what it substitutes in, so a target whose
        // text names the template's own parameter (`(T, Int)` with a struct
        // `T` of the program's, `Wrapper<T>`) would be substituted into
        // itself without end: the parameter is renamed out of the way
        // whenever the target mentions it, not only when it is generic.
        if let Some(p) = &param {
            let mut named = Vec::new();
            collect_type_names(&target.ty, &mut named);
            if self.target.generics.contains(p) || named.iter().any(|n| n.name == *p) {
                let fresh = "__Self_".to_string();
                let mut rename = RenameIdent { from: p.clone(), to: fresh.clone() };
                visit_mut::walk_fn(&mut rename, &mut inst);
                param = Some(fresh);
            }
        }
        // A clause's generic target is applied to its own parameters; a
        // written declaration's is the type as written [comptime-generic].
        if !self.target.generics.is_empty() && matches!(declared, Declared::Member { .. }) {
            if let Type::Named { base, .. } = &mut target.ty {
                base.args = self.target.generics.iter().map(|g| World::simple_named(g, site)).collect();
            }
        }
        let mut ex = Expander::new(self.world, param.map(|p| (p, target)), site, self.next_expn);
        ex.current = template_expn;
        ex.template_info = self.template_file.map(|f| (f, self.template.name.name.clone(), template_expn));
        let mut sig = SigSubst { ex: &mut ex };
        if matches!(declared, Declared::Hidden) {
            // [comptime-call] A hidden fn's signature is the template's
            // instantiated whole — its effects and deductions too, as a
            // written `fn … by` copying the template's signature would say.
            let body = inst.body.take();
            visit_mut::walk_fn(&mut sig, &mut inst);
            inst.body = body;
            f.params = inst.params.clone();
            f.return_type = inst.return_type.clone();
            f.effects = inst.effects.clone();
            f.deductions = inst.deductions.clone();
            f.implicit_groups = inst.implicit_groups.clone();
        } else {
            for p in &mut inst.params {
                visit_mut::walk_type(&mut sig, &mut p.ty);
            }
            if let Some(r) = &mut inst.return_type {
                visit_mut::walk_type(&mut sig, r);
            }
        }
        // [comptime-call] What a bare parameter name passed to a comptime call
        // is: its instantiated type.
        ex.value_params = explicit_params(&inst.params).into_iter().map(|p| (p.name.name.clone(), p.ty.clone())).collect();
        // The declared signature has to be the instantiation's, positionally.
        // A written one is reported where it is written; a clause's member at
        // the clause.
        let (what, written) = match declared {
            Declared::Written => (format!("`fn {}`", f.name.name), true),
            Declared::Member { group } => (format!("`{group}<self>`'s `fn {}`", f.name.name), false),
            Declared::Hidden => (format!("`fn {}`", f.name.name), false),
        };
        let at = |s: Span| if written { s } else { site };
        let mut errs = Vec::new();
        // [comptime-generic] The declaration's implicits are its own: kept in
        // its signature, for the body's calls to resolve through, and not
        // matched against the template's parameters.
        let (inst_params, f_params) = (explicit_params(&inst.params), explicit_params(&f.params));
        if inst_params.len() != f_params.len() {
            errs.push(Diagnostic::error(
                messages::fn_by_param_count(
                    &what,
                    f_params.len(),
                    &self.by.text(),
                    &self.template.name.name,
                    &self.target.name,
                    inst_params.len(),
                ),
                site,
            ));
        } else {
            let tmpl_params = explicit_params(&self.template.params);
            for ((w, i), t) in f_params.iter().zip(&inst_params).zip(&tmpl_params) {
                if self.world.normalized(&w.ty) != self.world.normalized(&i.ty) {
                    match Self::union_spelling(self.world, self.target, bound.as_deref(), &t.ty, &w.ty, &i.ty) {
                        // [comptime-union-flat] One union, spelled out or named.
                        Some(true) => {}
                        Some(false) => errs.push(Diagnostic::error(
                            messages::fn_by_union_order(&what, &format!("`{}`", w.name.name), &w.ty.to_string(), &i.ty.to_string()),
                            at(w.ty.span()),
                        )),
                        None => errs.push(Diagnostic::error(
                            messages::fn_by_param_type(&what, &w.name.name, &w.ty, &self.template.name.name, &i.ty),
                            at(w.ty.span()),
                        )),
                    }
                }
            }
            // [fn-by] The parameters are the template's, so they carry its
            // names (user decision 2026-10-30): the body is copied as written,
            // nothing in it is renamed, and nothing a declared name could
            // capture. A clause's member is named once, at the clause.
            for (w, i) in f_params.iter().zip(&inst_params) {
                if w.name.name != i.name.name {
                    errs.push(Diagnostic::error(
                        messages::fn_by_param_name(&what, &w.name.name, &self.by.text(), &self.template.name.name, &i.name.name, !written),
                        at(w.name.span),
                    ));
                    if !written {
                        break;
                    }
                }
            }
        }
        let written_ret = f.return_type.as_ref().map(|t| self.world.normalized(t)).unwrap_or_else(|| "None".into());
        let inst_ret = inst.return_type.as_ref().map(|t| self.world.normalized(t)).unwrap_or_else(|| "None".into());
        let ret_spelling = match (&f.return_type, &inst.return_type) {
            (Some(w), Some(i)) if written_ret != inst_ret => match &self.template.return_type {
                Some(t) => Self::union_spelling(self.world, self.target, bound.as_deref(), t, w, i),
                None => None,
            },
            _ => None,
        };
        if let (Some(false), Some(w), Some(i)) = (ret_spelling, &f.return_type, &inst.return_type) {
            errs.push(Diagnostic::error(
                messages::fn_by_union_order(&what, "its return type", &w.to_string(), &i.to_string()),
                at(w.span()),
            ));
        } else if written_ret != inst_ret && ret_spelling.is_none() {
            errs.push(Diagnostic::error(
                messages::fn_by_return_type(
                    &what,
                    &f.return_type.as_ref().map(|t| t.to_string()).unwrap_or_else(|| "None".into()),
                    &self.template.name.name,
                    &inst.return_type.as_ref().map(|t| t.to_string()).unwrap_or_else(|| "None".into()),
                ),
                site,
            ));
        }
        if !errs.is_empty() {
            return Err(errs);
        }
        if let Some(b) = &mut inst.body {
            ex.expand_block(b);
        }
        let (expansions, scopes, mut errs) = ex.finish();
        // A stamp reports errors at its `by` site; a template's warnings are
        // its author's business, not every stamping site's.
        errs.retain(|d| d.is_error());
        if !errs.is_empty() {
            return Err(errs);
        }
        f.body = inst.body;
        f.by = None;
        let mut all = f.stamped.take().map(|s| s.expansions).unwrap_or_default();
        all.push(ExpansionRecord { id: template_expn, parent: 0, kind: ExpansionKind::Template });
        all.extend(expansions);
        all.sort_by_key(|e| e.id);
        f.stamped = Some(Stamp {
            compfn: self.template.name.name.clone(),
            from: self.by.text(),
            at_type: self.target.name.clone(),
            site,
            expansions: all,
            roots: Vec::new(),
            template_file: None,
            site_names: Vec::new(),
            scopes,
        });
        Ok(())
    }
}

fn group_for(member: &str) -> &'static str {
    match member {
        "cmp" => known::ORDERED_GROUP,
        "hash" | "eq" => known::HASHED_GROUP,
        "to_str" => known::TO_STR_GROUP,
        _ => "Group",
    }
}

/// [comptime-generic] Renames every identifier spelled `from` — a type
/// parameter's name, which no value, field or fn can share (casing).
struct RenameIdent {
    from: String,
    to: String,
}

impl MutVisitor for RenameIdent {
    fn visit_ident(&mut self, ident: &mut Ident) {
        if ident.name == self.from {
            ident.name = self.to.clone();
        }
    }
}

/// [fn-by] [obligation-by] Which declaration a stamp fills: one written `fn
/// … by X`, or the one an obligation clause declares for a member of its
/// group. They stamp alike; only where a signature mismatch is reported, and
/// how it is named, differ.
#[derive(Clone, Copy)]
enum Declared<'a> {
    Written,
    Member { group: &'a str },
    /// [comptime-call] The hidden fn a comptime call stamps: its signature
    /// is the template's, instantiated.
    Hidden,
}

/// [obligation-by] `self` in a group member's signature: each of the group's
/// (renamed-apart) parameters stands for the target type, its qualifiers
/// kept (`Mut T` is `Mut Point`).
struct SubstSelf<'a> {
    names: &'a [String],
    target: &'a Type,
}

impl MutVisitor for SubstSelf<'_> {
    fn visit_type(&mut self, ty: &mut Type) {
        let Type::Named { qualifiers, base } = ty else { return };
        if !base.args.is_empty() || !self.names.contains(&base.name.name) {
            return;
        }
        let mut new = self.target.clone();
        if !qualifiers.is_empty() {
            match &mut new {
                Type::Named { qualifiers: q2, .. } => {
                    let mut all = qualifiers.clone();
                    all.append(q2);
                    *q2 = all;
                }
                other => {
                    let span = other.span();
                    new = Type::QualifiedGroup {
                        qualifiers: qualifiers.clone(),
                        base: Box::new(other.clone()),
                        span,
                    };
                }
            }
        }
        *ty = new;
    }
}

/// [comptime-hygiene] A comptime fn's written fn names, against what its own
/// file sees (user decision 2026-10-30). In a **template** (`bound`), a bare
/// fn name the file can see is refused: the template has to say whether it
/// means that one (`name@module`) or the stamping site's (`name@[site]`); a
/// name the file cannot see is the site's. An expanded-in-place comptime fn
/// is stamped nowhere, so it follows the ordinary rules and may not write
/// `@[site]`. A name some binding of the body has is taken as that local
/// wherever it is written — Salvo does not shadow, so this misses an error
/// only where a body names a local and a function alike.
fn template_names(f: &FnDecl, names: &FileNames, bound: bool) -> (Vec<Diagnostic>, Vec<String>) {
    use salvo_syntax::visit::{self as v, Visitor};
    struct Bindings(std::collections::HashSet<String>);
    impl Bindings {
        fn pattern(&mut self, p: &Pattern) {
            match p {
                Pattern::Ident(id) => {
                    self.0.insert(id.name.clone());
                }
                Pattern::Tuple { elems, .. } => elems.iter().for_each(|e| self.pattern(e)),
                Pattern::Struct { fields, .. } => fields.iter().for_each(|f| self.pattern(&f.binding)),
                Pattern::Arm { binder, .. } => {
                    self.0.insert(binder.name.clone());
                }
            }
        }
        fn cexpr(&mut self, e: &CompExpr) {
            let mut out = Vec::new();
            comp_binders(e, &mut out);
            self.0.extend(out);
        }
    }
    impl Visitor for Bindings {
        fn visit_stmt(&mut self, stmt: &Stmt) {
            match stmt {
                Stmt::Let { pattern, .. } => self.pattern(pattern),
                Stmt::Comp(c) => match c {
                    CompStmt::For { binder, seq, .. } => {
                        self.0.insert(binder.name.clone());
                        self.cexpr(seq);
                    }
                    CompStmt::WhenArms { binder, .. } => {
                        self.0.insert(binder.name.clone());
                    }
                    CompStmt::Let { name, value, .. } => {
                        self.0.insert(name.name.clone());
                        self.cexpr(value);
                    }
                    CompStmt::If { cond, .. } => self.cexpr(cond),
                    CompStmt::WhenType { arms, .. } => {
                        for a in arms {
                            self.0.extend(a.binders.iter().map(|b| b.name.clone()));
                        }
                    }
                    _ => {}
                },
                _ => {}
            }
        }
        fn visit_expr(&mut self, expr: &Expr) {
            match expr {
                Expr::Is { binding: Some(b), .. } | Expr::WaitFor { binding: b, .. } => {
                    self.0.insert(b.name.clone());
                }
                Expr::For { pattern, .. } => self.pattern(pattern),
                Expr::Lambda { params, .. } => self.0.extend(params.iter().map(|p| p.name.name.clone())),
                Expr::When { binding, branches, .. } => {
                    self.0.extend(binding.iter().map(|b| b.name.clone()));
                    self.0.extend(branches.iter().filter_map(|b| b.binding.as_ref()).map(|b| b.name.clone()));
                }
                _ => {}
            }
        }
        fn visit_struct_lit_field(&mut self, field: &salvo_syntax::ast::StructLitField) {
            if let salvo_syntax::ast::StructLitFieldKind::InlineFor { binder, .. } = &field.kind {
                self.0.insert(binder.name.clone());
            }
        }
    }
    struct Names<'a> {
        names: &'a FileNames,
        locals: &'a std::collections::HashSet<String>,
        template: &'a str,
        bound: bool,
        out: Vec<Diagnostic>,
        site: Vec<String>,
        skip: &'a std::collections::HashSet<(u32, u32)>,
    }
    impl Names<'_> {
        fn written(&mut self, id: &Ident) {
            if self.skip.contains(&(id.span.start, id.span.end)) {
                return;
            }
            let plain = id.name.starts_with(|c: char| c.is_lowercase() || c == '_') && !id.name.contains(['.', '[']);
            if !plain || self.locals.contains(&id.name) {
                return;
            }
            let Some(places) = self.names.callables.get(&id.name).filter(|p| !p.is_empty()) else {
                if !self.site.contains(&id.name) {
                    self.site.push(id.name.clone());
                }
                return;
            };
            {
                // [dump-spelling] Three places, then how many more.
                let shown = match places.len() {
                    n if n > 3 => format!("{} or {} more", places[..3].join(", "), n - 3),
                    _ => places.join(" or "),
                };
                self.out.push(Diagnostic::error(
                    messages::comptime_hygiene_ambiguous_name(&id.name, self.template, &shown),
                    id.span,
                ));
            }
        }
    }
    impl Visitor for Names<'_> {
        fn visit_expr(&mut self, expr: &Expr) {
            match expr {
                // The dot form names a fn too: `xs.size()` is `size(xs)`.
                Expr::Call { callee, .. } if self.bound => {
                    if let Expr::Field { base, field, grouped: false, .. } = &**callee {
                        // `Console.print(..)` writes the full name: no bare name to hide.
                        let full_name = matches!(&**base, Expr::Ident(o) if o.name.starts_with(|c: char| c.is_uppercase()));
                        if !full_name {
                            self.written(field);
                        }
                    }
                }
                Expr::Ident(id) if self.bound => self.written(id),
                Expr::Scoped { name, module, .. } if !self.bound => {
                    if module.len() == 1 && salvo_syntax::parser::is_site_selector(&module[0].name) {
                        self.out.push(Diagnostic::error(messages::comptime_hygiene_site_in_place(&name.name), module[0].span));
                    }
                }
                _ => {}
            }
        }
    }
    let mut locals = Bindings(f.params.iter().map(|p| p.name.name.clone()).collect());
    if let Some(body) = &f.body {
        v::walk_block(&mut locals, body);
    }
    // [comptime-eval] A `refuse!` message's interpolations are compile-time
    // expressions: their calls are compile-time functions, no place's.
    struct RefuseNames(std::collections::HashSet<(u32, u32)>);
    impl Visitor for RefuseNames {
        fn visit_stmt(&mut self, stmt: &Stmt) {
            if let Stmt::Comp(CompStmt::Refuse { message: Expr::Str { parts, .. }, .. }) = stmt {
                for p in parts {
                    if let StrExprPart::Interp(inner) = p {
                        if let Some(ce) = comp_of_expr(inner) {
                            let mut calls = Vec::new();
                            comp_callees(&ce, &mut calls);
                            self.0.extend(calls.iter().map(|s| (s.start, s.end)));
                        }
                    }
                }
            }
        }
    }
    let mut refused = RefuseNames(Default::default());
    if let Some(body) = &f.body {
        v::walk_block(&mut refused, body);
    }
    let mut walk = Names { names, locals: &locals.0, template: &f.name.name, bound, out: Vec::new(), site: Vec::new(), skip: &refused.0 };
    if let Some(body) = &f.body {
        v::walk_block(&mut walk, body);
    }
    (walk.out, walk.site)
}

/// [node-origin] Tags every span of a tree with a fresh expansion id: the nodes
/// keep the ranges of the code they were copied from, and the id tells this
/// copy apart from every other.
struct Retag {
    expn: u32,
}

impl Retag {
    fn fresh(next_expn: &mut u32) -> Retag {
        let expn = *next_expn;
        *next_expn += 1;
        Retag { expn }
    }
}

impl MutVisitor for Retag {
    fn visit_span(&mut self, span: &mut Span) {
        span.expn = self.expn;
    }
}

/// A binder's element: one field or one arm.
#[derive(Clone)]
struct Binding {
    ty: Type,
    name: String,
    index: usize,
    first: bool,
    last: bool,
    /// Where a diagnostic about this copy lands.
    decl_span: Span,
    label: String,
    is_arm: bool,
    /// [comptime-name] Every name of the sequence this element is in — the
    /// literal union `binder.name` is a member of — and how to name the
    /// sequence in a diagnostic ("`P` has no field", "`Source` has no arm").
    siblings: Vec<String>,
    sibling_owner: String,
    /// [comptime-default] The struct a field binder walks (with an instance's
    /// type arguments), when the field declares a default; `None` for a field
    /// without one, and for an arm.
    default_of: Option<Type>,
    /// [comptime-docs] The element's doc comment as text, or `None`: a
    /// field's own, an arm's the declaration it names.
    docs: Option<String>,
    /// [comptime-qualifier] The comptime qualifiers written before a field's
    /// name; an arm has none.
    annotations: Vec<TypeRef>,
    /// [comptime-literals] The member a `[for lit in X.literals]` copy is
    /// for; `None` for a field or an arm.
    literal: Option<salvo_syntax::ast::TypeLit>,
    /// [test-kind] The slot a `[for s in p.type.slots]` copy is for: a
    /// constant, or a place naming an earlier parameter.
    slot: Option<SlotVal>,
    /// [comptime-tuple] An element position of a tuple (`[for index in
    /// T.indices]`, a `std.core.comptime` `Index`): `v.[index]` reads
    /// `v.<index>`, and it has no name.
    tuple: bool,
}

/// [test-kind] A qualifier's value slot as a comptime value.
#[derive(Clone)]
enum SlotVal {
    Const(crate::types::Const),
    Place(String),
}

/// [test-kind] The `sibling_owner` of the elements of `test.params`: their
/// copies are flat (open no scope), since the binders' names are the
/// program's and a later copy's types name an earlier one's local
/// (`Idx(xs)`).
const TEST_PARAMS: &str = "test.params";

/// [test-kind] What the `Test` a kind template is stamped at says.
#[derive(Clone)]
struct TestInfo {
    /// The template's first parameter: how it names the test.
    binder: String,
    /// The generated body fn, which `[test.body]` calls.
    body_fn: String,
    /// The generated config parameter `[test.config]` reads.
    config: String,
    params: Vec<Param>,
    name: String,
    id: String,
}

/// [comptime-docs] A doc block as a value: its prose lines joined, as hover
/// joins them, with `[symbol]` references left as written; `None` when
/// blank. The tags are not part of it [doc-tags].
fn doc_text(docs: &[String]) -> Option<String> {
    // [doc-tags] The prose only: a tag is for the reader of the declaration
    // (hover), not text a derive shows.
    let prose = salvo_syntax::doc::split(docs).prose;
    if prose.iter().all(|l| l.trim().is_empty()) {
        return None;
    }
    Some(prose.join("\n").trim_start_matches('\n').trim_end().to_string())
}

/// [comptime-eval] Which sequence of a type a projection names.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum SeqKind {
    Fields,
    Arms,
    Literals,
    /// [comptime-tuple] A tuple's element positions.
    Indices,
}

/// What `elements_of` reads of the sequence it walks.
struct SeqSpec {
    arms: bool,
    literals: bool,
    span: Span,
}

/// [comptime-eval] A compile-time value: what a head evaluates to. The
/// model's declarations (`std.core.comptime`) are what these are, so a head
/// has the types a reader can look up.
#[derive(Clone)]
enum CVal {
    Bool(bool),
    Int(i64),
    Long(i64),
    Char(char),
    Str(String),
    None,
    /// A field, arm or literal of a walk.
    Elem(Binding),
    /// An element's `.name`: a literal of its siblings' names
    /// [comptime-name].
    Name(Binding),
    /// A type. `root` is the bound parameter or the declared type a head
    /// named (`T`, `Reading`); a binder's `.type` has none, and `label` is
    /// how a diagnostic names it.
    Type { ty: Type, root: Option<Ident>, label: String },
    Kind(TypeKindWord),
    /// A field's declared default, which a head can only test for.
    Default,
    List(Vec<CVal>),
    Lambda(Vec<Ident>, Box<CompExpr>),
    /// [test-kind] The test a kind template is stamped at.
    Test,
}

impl CVal {
    fn describe(&self) -> &'static str {
        match self {
            CVal::Bool(_) => "a `Bool`",
            CVal::Int(_) => "an `Int`",
            CVal::Long(_) => "a `Long`",
            CVal::Char(_) => "a `Char`",
            CVal::Str(_) | CVal::Name(_) => "a `Str`",
            CVal::None => "`None`",
            CVal::Elem(b) if b.literal.is_some() => "a `Literal`",
            CVal::Elem(b) if b.is_arm => "an `Arm`",
            CVal::Elem(_) => "a `Field`",
            CVal::Type { .. } => "a `Type`",
            CVal::Kind(_) => "a `Kind`",
            CVal::Default => "a `Value`",
            CVal::List(_) => "a `List`",
            CVal::Lambda(..) => "a lambda",
            CVal::Test => "a `Test`",
        }
    }

    /// The text of a scalar, as an interpolation shows it.
    fn text(&self) -> Option<String> {
        Some(match self {
            CVal::Bool(b) => b.to_string(),
            CVal::Int(v) | CVal::Long(v) => v.to_string(),
            CVal::Char(c) => c.to_string(),
            CVal::Str(s) => s.clone(),
            CVal::Name(b) => b.name.clone(),
            CVal::None => "None".to_string(),
            _ => return None,
        })
    }
}

/// The body rewriter: unrolls, selects, refuses, and substitutes.
struct Expander<'w> {
    world: &'w World<'w>,
    /// The bound parameter and what it stands for, or `None` in a concrete
    /// compfn.
    bound: Option<(String, Target)>,
    env: Vec<(String, Binding)>,
    /// The fn's parameters, for an expanded-in-place compfn's `[when …]` over one.
    params: Vec<Param>,
    site: Span,
    /// [node-origin] The file's next expansion id.
    next_expn: &'w mut u32,
    /// [node-origin] The expansions made: the unrolled copies, and the nodes made
    /// up, in the order made (ascending ids).
    expansions: Vec<ExpansionRecord>,
    /// [node-origin] The expansion the code being expanded is in: the template's
    /// whole copy in a stamp, 0 (written) in an expanded-in-place fn, and the
    /// copy itself while a copy is expanded — the parent of a copy made now.
    current: u32,
    errors: Vec<Diagnostic>,
    /// [comptime-scope] The scopes spliced flat (`Stamp::scopes`), in the
    /// order they were opened: outermost first.
    scopes: Vec<(Span, Span)>,
    /// [comptime-inline] Whether this is an **expanded-in-place** fn, whose
    /// copies are of its own text: a diagnostic about a written construct
    /// lands where it is written (after following the copies back to it)
    /// rather than on the declaration. Not in a stamp, whose template lives
    /// in another declaration — there the `by` site is where the author can
    /// act.
    in_place: bool,
    /// [comptime-value] Set by a block holding a comptime head where a value
    /// goes, for that head's expansion only: a head that keeps no body there
    /// leaves the expression without a value.
    as_value: bool,
    /// [comptime-value] Set before a value head's kept body is expanded: a
    /// head that is that body's last line is the value too
    /// (`[if a] { x } else { [if b] { y } }`).
    value_tail: bool,
    /// The expanded-in-place fn's name, which a `refuse!` names in place of
    /// a stamped type [comptime-refuse].
    fn_name: Option<String>,
    /// [comptime-generic-fn] An expanded-in-place fn's own type parameters:
    /// opaque inside it (kind `Generic`), and names a type test may use.
    fn_generics: Vec<String>,
    /// [comptime-pattern] The pattern binders in scope (innermost last):
    /// name, the type it bound, its declaration's span, and how often this
    /// scope used it.
    type_binders: Vec<(String, Type, Span, usize)>,
    /// [comptime-qualifier] The constant binders in scope (`c` of `[if field
    /// is <c> Short(c)]`): name, the constant, its declaration's span, and
    /// how often this scope used it — the value twin of `type_binders`.
    value_binders: Vec<(String, crate::types::Const, Span, usize)>,
    /// [comptime-qualifier] What the condition being evaluated bound as
    /// constants, consumed by the `[if]` that keeps its branch.
    value_binds: Vec<(Ident, crate::types::Const)>,
    /// [comptime-pattern] Per binder declaration (keyed by its written span
    /// and name): whether *any* copy used it — an unused binder warns once,
    /// and only if no copy used it.
    binder_used: HashMap<((u32, u32), String), (Span, bool)>,
    /// [comptime-eval] The `[let]`s and lambda parameters in scope whose
    /// value is not a field, arm or literal (those are binders, in `env`):
    /// name and value, innermost last.
    comp_locals: Vec<(String, CVal)>,
    /// [lsp-completion] Per `[when f.name]` / `[when f.type]` copy, at its
    /// written span: what that copy found uncovered (expanded-in-place fns
    /// only, where the span is the author's own).
    when_arms: Vec<(Span, Vec<String>, bool, Vec<Span>)>,
    /// [test-kind] The test a kind template is stamped at.
    test: Option<TestInfo>,
    /// [comptime-template-note] A stamp's template: its file, its name, and
    /// the expansion its whole copy is.
    template_info: Option<(usize, String, u32)>,
    /// [comptime-call] The comptime fn's explicit parameters and their types
    /// in this expansion (instantiated in a stamp): what a bare parameter
    /// name passed to a comptime call is.
    value_params: Vec<(String, Type)>,
    /// [comptime-call] The values a `[when value]` arm being copied narrows
    /// (`value`, `t.[field]`, as written) to the arm's type, innermost last.
    narrowed: Vec<(String, Type)>,
    /// [comptime-call] The runtime `let`s seen so far that declare their
    /// type, with the type as expanded (`let x: [index.type] = …`).
    typed_locals: Vec<(String, Type)>,
}

impl<'w> Expander<'w> {
    fn new(world: &'w World<'w>, bound: Option<(String, Target)>, site: Span, next_expn: &'w mut u32) -> Self {
        Expander {
            world,
            bound,
            env: Vec::new(),
            params: Vec::new(),
            site,
            next_expn,
            expansions: Vec::new(),
            current: 0,
            errors: Vec::new(),
            scopes: Vec::new(),
            in_place: false,
            as_value: false,
            value_tail: false,
            fn_name: None,
            fn_generics: Vec::new(),
            type_binders: Vec::new(),
            value_binders: Vec::new(),
            value_binds: Vec::new(),
            binder_used: HashMap::new(),
            comp_locals: Vec::new(),
            when_arms: Vec::new(),
            test: None,
            template_info: None,
            value_params: Vec::new(),
            narrowed: Vec::new(),
            typed_locals: Vec::new(),
        }
    }

    /// [lsp-completion] Records a `[when]` copy's uncovered arms at the
    /// construct's written span — an expanded-in-place fn's own text only.
    fn record_when_arms(&mut self, span: Span, missing: Vec<String>, types: bool, bodies: Vec<Span>) {
        if self.in_place {
            let written = self.unmap(span);
            if written.is_written() && written.end > written.start {
                let bodies = bodies.into_iter().map(|b| self.unmap(b)).collect();
                self.when_arms.push((written, missing, types, bodies));
            }
        }
    }

    fn finish(mut self) -> (Vec<ExpansionRecord>, Vec<(Span, Span)>, Vec<Diagnostic>) {
        // One mistake, one diagnostic: a condition in an unrolled body is
        // evaluated once per copy, and so is reported once per copy.
        let mut errors: Vec<Diagnostic> = Vec::new();
        for e in self.errors {
            if !errors.iter().any(|d| d.message == e.message && d.span == e.span) {
                errors.push(e);
            }
        }
        // [comptime-pattern] A binder no copy used: `*` says the same thing.
        let mut unused: Vec<(Span, String)> = self
            .binder_used
            .iter()
            .filter(|(_, (_, used))| !*used)
            .map(|((_, name), (span, _))| (*span, name.clone()))
            .collect();
        unused.sort_by_key(|(s, _)| s.order_key());
        for (span, name) in unused {
            let at = if self.in_place && span.is_written() { span } else { self.site };
            errors.push(Diagnostic::warning(
                messages::comptime_pattern_unused_binder(&name),
                at,
            ));
        }
        self.expansions.sort_by_key(|e| e.id);
        // An empty body declares nothing, and has no statement to mark.
        let scopes = self.scopes.into_iter().filter(|(first, _)| *first != Span::default()).collect();
        (self.expansions, scopes, errors)
    }

    /// The span a span in a copy was copied from [node-origin]: copies nest, so
    /// follow each copy back to the code it copied — the fn's own text in an
    /// expanded-in-place fn, the template's whole copy in a stamp. What the
    /// expansion made up is no copy, and stays.
    fn unmap(&self, mut span: Span) -> Span {
        let mut guard = 0;
        while let Some(e) = self
            .expansions
            .iter()
            .rev()
            .find(|e| e.id == span.expn && matches!(e.kind, ExpansionKind::Copy { .. }))
        {
            span = span.in_expansion(e.parent);
            guard += 1;
            if guard > 64 {
                break;
            }
        }
        span
    }

    /// Where a diagnostic about the construct at `span` lands.
    fn report_span(&self, span: Span) -> Span {
        if self.in_place {
            let written = self.unmap(span);
            if written.is_written() && written.end > written.start {
                written
            } else {
                self.site
            }
        } else {
            self.site
        }
    }

    fn error(&mut self, span: Span, msg: impl IntoMessage) {
        // A diagnostic here is about the template or the site: in an
        // expanded-in-place fn the construct is the author's own text, so it
        // lands there; in a stamp, the site is where the author can act.
        let at = self.report_span(span);
        // [comptime-template-note] A diagnostic that lands at a stamp's site
        // says which line of the template raised it, so the author can tell
        // a mistake in the template from one at the site.
        let (id, mut text) = msg.into_message();
        if !self.in_place {
            if let Some((file, name, root)) = &self.template_info {
                let from = self.unmap(span);
                if from.expn == *root && from.end > from.start {
                    if let Some((file_name, starts)) = self.world.lines.get(*file) {
                        let line = starts.partition_point(|&s| s <= from.start);
                        let col = from.start - starts[line - 1] + 1;
                        text.push_str(&format!(" (from comptime fn `{name}`, {file_name}:{line}:{col})"));
                    }
                }
            }
        }
        self.errors.push(Diagnostic::error((id, text), at));
    }

    fn binding(&self, name: &str) -> Option<&Binding> {
        self.env.iter().rev().find(|(n, _)| n == name).map(|(_, b)| b)
    }

    fn generics(&self) -> Vec<String> {
        let mut out = self.bound.as_ref().map(|(_, t)| t.generics.clone()).unwrap_or_default();
        out.extend(self.fn_generics.iter().cloned());
        out
    }

    /// The type a `CompTy` denotes here.
    fn resolve_ty(&mut self, ct: &CompTy) -> Option<Type> {
        if ct.via_type {
            return match self.binding(&ct.root.name) {
                Some(b) => Some(b.ty.clone()),
                None => {
                    self.error(ct.span, messages::comptime_fields_not_a_binder(&ct.root.name));
                    None
                }
            };
        }
        if let Some((param, target)) = &self.bound {
            if *param == ct.root.name {
                return Some(target.ty.clone());
            }
        }
        // [comptime-pattern] A binder is the type it bound (`E.fields`).
        if ct.args.is_empty() {
            if let Some(i) = self.type_binders.iter().rposition(|(n, ..)| *n == ct.root.name) {
                self.type_binders[i].3 += 1;
                return Some(self.type_binders[i].1.clone());
            }
        }
        if self.world.declares_type(&ct.root.name, ct.root.span) {
            let mut t = World::simple_named(&ct.root.name, ct.span);
            if let Type::Named { base, .. } = &mut t {
                base.args = ct.args.clone();
            }
            return Some(t);
        }
        // [comptime-root-visible] A type the program declares where this file
        // cannot see it is an unknown type name here, as anywhere else.
        let mut homes: Vec<String> = self.world.homes_of(&ct.root.name);
        homes.sort();
        homes.dedup();
        if homes.is_empty() {
            self.error(ct.span, messages::comptime_fields_unknown_type(&ct.root.name));
        } else {
            let imports: Vec<String> = homes.iter().map(|m| format!("`import {m}.{}`", ct.root.name)).collect();
            let hint = format!(": add {}", imports.join(" or "));
            self.error(ct.root.span, messages::name_resolve_unknown_type(&"type", &ct.root.name, &hint));
        }
        None
    }

    /// The elements an `inline for` walks.
    /// [comptime-fields] [comptime-eval] The fields, arms or literals of
    /// `ty`, as the walk's elements.
    fn elements_of(&mut self, ty: Type, which: SeqKind, span: Span) -> Option<Vec<Binding>> {
        let seq = SeqSpec { arms: which == SeqKind::Arms, literals: which == SeqKind::Literals, span };
        let kind = self.world.classify(&ty, &self.generics(), 0);
        // [comptime-tuple] A tuple's elements, by position: an `Index` each.
        if which == SeqKind::Indices {
            let elems = match (kind, self.world.tuple_elems(&ty, 0)) {
                (TypeKindWord::Tuple, Some(elems)) => elems,
                _ => {
                    self.error(seq.span, messages::comptime_tuple_indices_of_non_tuple(&self.world.normalized(&ty), kind.word()));
                    return None;
                }
            };
            let n = elems.len();
            let owner = self.world.normalized(&ty);
            return Some(
                elems
                    .into_iter()
                    .enumerate()
                    .map(|(i, e)| Binding {
                        name: i.to_string(),
                        decl_span: e.span(),
                        label: format!("{owner} element {i}: {e}"),
                        ty: e,
                        index: i,
                        first: i == 0,
                        last: i + 1 == n,
                        is_arm: false,
                        siblings: Vec::new(),
                        sibling_owner: owner.clone(),
                        default_of: None,
                        docs: None,
                        annotations: Vec::new(),
                        literal: None,
                        slot: None,
                        tuple: true,
                    })
                    .collect(),
            );
        }
        // [comptime-literals] A literal union's members, in declaration order:
        // the literals the runtime collapses into one arm [type-literal].
        if seq.literals {
            let arms = match &ty {
                Type::Literal { .. } => vec![ty.clone()],
                _ => self.arms_of_type(&ty),
            };
            let lits: Vec<(Type, salvo_syntax::ast::TypeLit)> = arms
                .into_iter()
                .filter_map(|a| match &a {
                    Type::Literal { value, .. } => Some((a.clone(), value.clone())),
                    Type::QualifiedGroup { base, .. } => match &**base {
                        Type::Literal { value, .. } => Some((a.clone(), value.clone())),
                        _ => None,
                    },
                    _ => None,
                })
                .collect();
            if lits.is_empty() {
                self.error(seq.span, messages::comptime_literals_not_literal_union(&self.world.normalized(&ty)));
                return None;
            }
            let n = lits.len();
            let text = |l: &salvo_syntax::ast::TypeLit| match l {
                salvo_syntax::ast::TypeLit::Str(s) => s.clone(),
                other => other.to_string(),
            };
            let siblings: Vec<String> = lits.iter().map(|(_, l)| text(l)).collect();
            let owner = named_base(&ty).unwrap_or_else(|| self.world.normalized(&ty));
            return Some(
                lits.into_iter()
                    .enumerate()
                    .map(|(i, (t, l))| Binding {
                        name: text(&l),
                        decl_span: t.span(),
                        label: format!("{owner} literal {l}"),
                        ty: t,
                        index: i,
                        first: i == 0,
                        last: i + 1 == n,
                        is_arm: true,
                        siblings: siblings.clone(),
                        sibling_owner: owner.clone(),
                        default_of: None,
                        docs: None,
                        annotations: Vec::new(),
                        literal: Some(l),
                    slot: None,
                    tuple: false,
                })
                    .collect(),
            );
        }
        if seq.arms {
            if kind != TypeKindWord::Union {
                self.error(seq.span, messages::comptime_fields_arms_of_non_union(&self.world.normalized(&ty), kind.word()));
                return None;
            }
            let arms = self.arms_of_type(&ty);
            let n = arms.len();
            let siblings: Vec<String> = arms.iter().map(arm_name).collect();
            let sibling_owner = named_base(&ty).unwrap_or_else(|| self.world.normalized(&ty));
            return Some(
                arms.into_iter()
                    .enumerate()
                    .map(|(i, a)| Binding {
                        docs: self.world.docs_of(&a),
                        name: arm_name(&a),
                        decl_span: a.span(),
                        label: format!("{} arm `{}`", self.world.normalized(&ty), a),
                        ty: a,
                        index: i,
                        first: i == 0,
                        last: i + 1 == n,
                        is_arm: true,
                        siblings: siblings.clone(),
                        sibling_owner: sibling_owner.clone(),
                        default_of: None,
                        annotations: Vec::new(),
                        literal: None,
                    slot: None,
                    tuple: false,
                })
                    .collect(),
            );
        }
        if kind != TypeKindWord::Struct {
            self.error(seq.span, messages::comptime_fields_fields_of_non_struct(&self.world.normalized(&ty), kind.word()));
            return None;
        }
        let Some(name) = named_base(&ty) else { return None };
        let Some(s) = self.world.struct_named(&name, ty.span()) else { return None };
        // [comptime-generic-fn] A generic struct is walked at an instance:
        // its field types come out with the instance's arguments in place of
        // its parameters. A bare root has no arguments to put there.
        let given: Vec<Type> = match &ty {
            Type::Named { base, .. } => base.args.clone(),
            _ => Vec::new(),
        };
        let params: Vec<String> = s.generics.iter().map(|g| g.name.clone()).collect();
        if params.len() != given.len() {
            let what = if seq.arms { "arms" } else { "fields" };
            let wanted = params.join(", ");
            if given.is_empty() {
                self.error(
                    seq.span,
                    messages::comptime_generic_fn_uninstantiated(&name, what, &wanted),
                );
            } else {
                self.error(
                    seq.span,
                    messages::comptime_generic_fn_type_arg_count(&name, params.len(), given.len()),
                );
            }
            return None;
        }
        let map: HashMap<String, Type> = params.into_iter().zip(given).collect();
        let n = s.fields.len();
        let type_name = name.clone();
        let siblings: Vec<String> = s.fields.iter().map(|f| f.name.name.clone()).collect();
        Some(
            s.fields
                .iter()
                .enumerate()
                .map(|(i, f)| Binding {
                    // [handler-state-infer] An inferred field has no written type; a
                    // comptime walk never targets a generated iterator struct,
                    // so this fallback is unreachable in practice.
                    ty: f.ty.as_ref().map(|t| subst_generics(t, &map)).unwrap_or_else(|| Type::Named {
                        qualifiers: Vec::new(),
                        base: salvo_syntax::ast::TypeRef {
                            alias: None, at: None, binder: false, established: false, union_head: false,
                            value_args: Vec::new(), from: Vec::new(),
                            name: Ident { name: "Int".to_string(), span: f.span },
                            args: Vec::new(), span: f.span,
                        },
                    }),
                    name: f.name.name.clone(),
                    index: i,
                    first: i == 0,
                    last: i + 1 == n,
                    decl_span: f.span,
                    label: format!(
                        "{type_name}.{}: {}",
                        f.name.name,
                        f.ty.as_ref().map(|t| subst_generics(t, &map).to_string()).unwrap_or_else(|| "_".into())
                    ),
                    is_arm: false,
                    siblings: siblings.clone(),
                    sibling_owner: type_name.clone(),
                    default_of: f.default.as_ref().map(|_| ty.clone()),
                    docs: doc_text(&f.docs),
                    annotations: f.annotations.clone(),
                    literal: None,
                    slot: None,
                    tuple: false,
                })
                .collect(),
        )
    }

    fn arms_of_type(&self, ty: &Type) -> Vec<Type> {
        if let Some(arms) = self.world.message_arms(ty) {
            return arms;
        }
        match ty {
            Type::Named { base, .. } => match self.world.type_named(base.name.name.as_str(), base.name.span) {
                Some(t) if t.alias.is_some() && !base.args.is_empty() && base.args.len() + usize::from(t.row.is_some()) >= t.generics.len() => {
                    self.instance_arms(t, &base.args)
                }
                Some(t) => t.alias.as_ref().map(|a| self.world.flat_arms(a)).unwrap_or_default(),
                None => vec![],
            },
            other => self.world.flat_arms(other),
        }
    }

    /// [union-derive] [free-union] The arms of a generic union at the arguments a written instance
    /// gives it (`Outcome<Int, ParseError | HttpError>`), with its row arm split by member: one
    /// arm per member the row holds (`Fail ParseError`, `Fail HttpError`), none for a row of no
    /// types. A stamp at an instance sees what the instance holds, so two members are two arms.
    fn instance_arms(&self, decl: &TypeDecl, args: &[Type]) -> Vec<Type> {
        let mut map: HashMap<String, Type> = HashMap::new();
        let row = decl.row.as_ref().map(|r| r.name.as_str());
        let mut members: Vec<Type> = Vec::new();
        for (i, g) in decl.generics.iter().enumerate() {
            match (Some(g.name.as_str()) == row, args.get(i)) {
                (true, Some(Type::Union { arms, .. })) => members = arms.clone(),
                (true, Some(one)) => members = vec![one.clone()],
                (true, None) => {}
                (false, Some(a)) => {
                    map.insert(g.name.clone(), a.clone());
                }
                (false, None) => {}
            }
        }
        // A free union is its set of members, in the order of their qualified names.
        members.sort_by_key(|m| self.world.arm_identity(m));
        let Some(alias) = &decl.alias else { return Vec::new() };
        let mut out = Vec::new();
        for arm in self.world.flat_arms(alias) {
            let (marked, bare) = match &arm {
                Type::Marked { inner, .. } => (true, (**inner).clone()),
                other => (false, other.clone()),
            };
            let row_arm = match &bare {
                Type::QualifiedGroup { qualifiers, base, span } if matches!(&**base, Type::Spread { inner, .. } if matches!(&**inner, Type::Named { base: b, .. } if Some(b.name.name.as_str()) == row)) => {
                    Some((qualifiers.clone(), *span))
                }
                _ => None,
            };
            match row_arm {
                Some((tags, span)) => {
                    for m in &members {
                        let one = match m {
                            Type::Named { qualifiers, base } => {
                                let mut q = tags.clone();
                                q.extend(qualifiers.iter().cloned());
                                Type::Named { qualifiers: q, base: base.clone() }
                            }
                            other => Type::QualifiedGroup { qualifiers: tags.clone(), base: Box::new(other.clone()), span },
                        };
                        out.push(if marked { Type::Marked { inner: Box::new(one), span } } else { one });
                    }
                }
                None => out.push(subst_generics(&arm, &map)),
            }
        }
        out
    }

    /// [comptime-name] Whether every literal is a name of the binder's
    /// sequence — a member of the literal union `binder.name` is drawn from.
    /// Reports each one that is not, naming the sequence's owner.
    fn check_names(&mut self, b: &Binding, lits: &[String], span: Span) -> bool {
        let mut ok = true;
        for lit in lits {
            if !b.siblings.iter().any(|s| s == lit) {
                self.error(span, messages::comptime_name_unknown_name(&b.sibling_owner, b.is_arm, lit));
                ok = false;
            }
        }
        ok
    }

    /// [comptime-kind] A type a comptime test compares against must name
    /// types: a declared type (not one of `std.core.comptime`'s compile-time
    /// structs), `None`, or a type parameter in scope. A kind word that
    /// names no type is the old kind-test spelling, and says so.
    fn check_type_names(&mut self, ty: &Type, span: Span, allowed: &[String]) -> bool {
        match ty {
            Type::Named { base, .. } => {
                let name = base.name.name.as_str();
                let mut generics = self.generics();
                // [comptime-pattern] `*`, the pattern's own binders, and the
                // binders of enclosing patterns are names here too.
                generics.push("*".to_string());
                generics.extend(allowed.iter().cloned());
                generics.extend(self.type_binders.iter().map(|(n, ..)| n.clone()));
                // [comptime-hygiene] A name the file that wrote the pattern
                // sees.
                let at = base.name.span;
                let declared = self.world.struct_named(name, at).is_some_and(|s| !s.comptime)
                    || self.world.type_named(name, at).is_some_and(|t| !t.comptime);
                let mut ok = true;
                if !(declared || name == "None" || generics.iter().any(|g| g == name)) {
                    if TypeKindWord::parse(name).is_some() {
                        self.error(
                            span,
                            messages::comptime_kind_kind_as_type(&name),
                        );
                    } else {
                        self.error(span, messages::comptime_inline_unknown_type(&name));
                    }
                    ok = false;
                }
                for a in &base.args {
                    ok &= self.check_type_names(a, span, allowed);
                }
                ok
            }
            Type::Union { arms, .. } => arms.iter().fold(true, |ok, a| self.check_type_names(a, span, allowed) && ok),
            Type::Nullable { inner, .. } | Type::Spread { inner, .. } | Type::Marked { inner, .. } => self.check_type_names(inner, span, allowed),
            Type::QualifiedGroup { base, .. } => self.check_type_names(base, span, allowed),
            Type::Tuple { elems, .. } => elems.iter().fold(true, |ok, e| self.check_type_names(e, span, allowed) && ok),
            Type::Array { elem, .. } => self.check_type_names(elem, span, allowed),
            Type::Fn { params, ret, .. } => {
                params.iter().fold(true, |ok, p| self.check_type_names(p, span, allowed) && ok)
                    && self.check_type_names(ret, span, allowed)
            }
            Type::Literal { .. } | Type::QualifiedLiteral { .. } | Type::StructArm { .. } => true,
        }
    }

    /// [comptime-qualifier] Whether `annotations` (a field's or a struct's)
    /// carry the comptime qualifier `qual`: without arguments it asks only
    /// that; with them, each is a constant binder (bound to the written
    /// constant) or a constant (compared).
    fn match_annotation(&mut self, annotations: &[TypeRef], qual: &TypeRef, binders: &[Ident], subject: &str, span: Span, can_bind: bool) -> Option<bool> {
        let Some(decl) = self.world.comptime_qual(&qual.name.name, qual.name.span) else {
            self.error(span, messages::comptime_qualifier_not_comptime(&qual.name.name));
            return None;
        };
        let of = match &decl.of {
            Type::Named { base, .. } => base.name.name.clone(),
            _ => String::new(),
        };
        let slots = decl.value_slots.len();
        if of != subject {
            self.error(span, messages::comptime_qualifier_wrong_subject(&qual.name.name, &of, subject));
            return None;
        }
        if let Some(b) = binders.iter().find(|b| !b.name.starts_with(|c: char| c.is_lowercase())) {
            self.error(span, messages::comptime_qualifier_type_binder(&b.name));
            return None;
        }
        if !binders.is_empty() && !can_bind {
            self.error(span, messages::comptime_pattern_binder_under_or_not());
            return None;
        }
        if !qual.value_args.is_empty() && qual.value_args.len() != slots {
            self.error(span, messages::comptime_qualifier_constant_count(&qual.name.name, slots, qual.value_args.len()));
            return None;
        }
        let Some(found) = annotations.iter().find(|a| a.name.name == qual.name.name) else {
            return Some(false);
        };
        let mut bound = Vec::new();
        for (p, a) in qual.value_args.iter().zip(&found.value_args) {
            let Some(actual) = const_arg(a) else { return Some(false) };
            match self.match_const(p, binders, span)? {
                Some(id) => bound.push((id, actual)),
                None if Some(&actual) == const_arg(p).as_ref() => {}
                None => return Some(false),
            }
        }
        self.value_binds.extend(bound);
        Some(true)
    }

    /// [comptime-qualifier] A pattern argument: `Some(binder)` when it is one
    /// of `binders` (the caller binds it), `None` when it is a constant to
    /// compare, and an error for anything else.
    fn match_const(&mut self, pattern: &Type, binders: &[Ident], span: Span) -> Option<Option<Ident>> {
        if let Type::Named { qualifiers, base } = pattern {
            if qualifiers.is_empty() {
                if let Some(b) = binders.iter().find(|b| b.name == base.name.name) {
                    if self.value_binds.iter().any(|(v, _)| v.name == b.name) {
                        self.error(span, messages::comptime_pattern_duplicate_binder(&b.name));
                        return None;
                    }
                    return Some(Some(b.clone()));
                }
                if const_arg(pattern).is_some() {
                    return Some(None);
                }
            }
        }
        self.error(span, messages::comptime_qualifier_pattern_argument(&pattern));
        None
    }

    /// [comptime-qualifier] Whether the type `actual` carries every
    /// qualifier `pattern` writes, binding or comparing their constants
    /// (`<lo, hi> InRange(lo, hi) *`). An alias is looked through.
    fn match_type_quals(&mut self, pattern: &[TypeRef], actual: &Type, binders: &[Ident], span: Span) -> Option<bool> {
        let have = self.type_quals(actual, 0);
        let mut bound = Vec::new();
        for want in pattern {
            let Some(found) = have.iter().find(|h| h.name.name == want.name.name) else {
                return Some(false);
            };
            if !want.value_args.is_empty() && want.value_args.len() != found.value_args.len() {
                return Some(false);
            }
            for (p, a) in want.value_args.iter().zip(&found.value_args) {
                let Some(actual) = const_arg(a) else { return Some(false) };
                match self.match_const(p, binders, span)? {
                    Some(id) => bound.push((id, actual)),
                    None if Some(&actual) == const_arg(p).as_ref() => {}
                    None => return Some(false),
                }
            }
        }
        self.value_binds.extend(bound);
        Some(true)
    }

    /// The qualifiers written on a type, through an argument-less alias.
    fn type_quals(&self, ty: &Type, depth: u32) -> Vec<TypeRef> {
        match ty {
            Type::Named { qualifiers, base } => {
                let mut out = qualifiers.clone();
                if base.args.is_empty() && depth < 8 {
                    if let Some(t) = self.world.type_named(base.name.name.as_str(), base.name.span) {
                        if let (Some(alias), false) = (&t.alias, t.intrinsic) {
                            out.extend(self.type_quals(alias, depth + 1));
                        }
                    }
                }
                out
            }
            Type::QualifiedGroup { qualifiers, base, .. } => {
                let mut out = qualifiers.clone();
                out.extend(self.type_quals(base, depth + 1));
                out
            }
            _ => Vec::new(),
        }
    }

    /// [comptime-pattern] A pattern's binders and the names in it: a binder
    /// may not reuse the name of a type, a type parameter or an enclosing
    /// binder (it would hide it, as [var-no-shadow] refuses for a local), and
    /// every other name must name a type.
    fn check_pattern(&mut self, binders: &[Ident], pattern: &Type, span: Span) -> bool {
        let mut ok = true;
        for (i, b) in binders.iter().enumerate() {
            let name = b.name.as_str();
            let hides = self.world.declares_type(name, b.span)
                || self.generics().iter().any(|g| g == name)
                || self.type_binders.iter().any(|(n, ..)| n == name)
                || binders[..i].iter().any(|o| o.name == name);
            if hides {
                self.error(
                    span,
                    messages::comptime_pattern_binder_hides_name(&name),
                );
                ok = false;
            }
        }
        let names: Vec<String> = binders.iter().map(|b| b.name.clone()).collect();
        ok && self.check_type_names(pattern, span, &names)
    }

    /// [comptime-pattern] The shape a pattern matches against: qualifiers
    /// erased, an argument-less alias expanded, and a union (or `T?`)
    /// flattened to its arms with `None` last.
    fn peel(&self, ty: &Type, depth: u32) -> Type {
        match ty {
            Type::QualifiedGroup { base, .. } => self.peel(base, depth),
            Type::Named { base, .. } => {
                if base.args.is_empty() && depth < 8 {
                    if let Some(t) = self.world.type_named(base.name.name.as_str(), base.name.span) {
                        if let (Some(alias), false) = (&t.alias, t.intrinsic) {
                            return self.peel(alias, depth + 1);
                        }
                    }
                }
                Type::Named { qualifiers: Vec::new(), base: base.clone() }
            }
            Type::Union { span, .. } | Type::Nullable { span, .. } => Type::Union {
                arms: self.world.arms_of(ty),
                span: *span,
                qualifier: None,
            },
            other => other.clone(),
        }
    }

    /// [comptime-pattern] Whether `actual` matches `pattern`, binding each of
    /// `binders` to the part it stands at — as written, qualifiers kept. A
    /// binder met twice must meet the same type both times (`<K> Map<K, K>`).
    /// Unions match arm by arm, in order.
    fn match_pattern(&self, pattern: &Type, actual: &Type, binders: &[String], out: &mut Vec<(String, Type)>) -> bool {
        if let Type::Named { base, .. } = pattern {
            if base.args.is_empty() && base.name.name == "*" {
                return true;
            }
            if base.args.is_empty() && binders.iter().any(|b| *b == base.name.name) {
                if let Some((_, prev)) = out.iter().find(|(n, _)| *n == base.name.name) {
                    return self.world.normalized(prev) == self.world.normalized(actual);
                }
                out.push((base.name.name.clone(), actual.clone()));
                return true;
            }
        }
        // [comptime-pattern] `X?` matches any union with a `None` arm, `X` standing for the
        // rest: `*?` is every optional, and `<E> E?` binds `"a" | "b"` in
        // `("a" | "b")?` — whose arms are three, so arm-by-arm matching
        // against the pattern's two found none.
        if let Type::Nullable { inner, span } = pattern {
            let Type::Union { arms, .. } = self.peel(actual, 0) else { return false };
            let is_none = |t: &Type| matches!(t, Type::Named { qualifiers, base } if qualifiers.is_empty() && base.args.is_empty() && base.name.name == "None");
            let rest: Vec<Type> = arms.iter().filter(|a| !is_none(a)).cloned().collect();
            if rest.len() + 1 != arms.len() || rest.is_empty() {
                return false;
            }
            let rest = if rest.len() == 1 { rest.into_iter().next().unwrap() } else { Type::Union { arms: rest, span: *span, qualifier: None } };
            return self.match_pattern(inner, &rest, binders, out);
        }
        let p = self.peel(pattern, 0);
        let a = self.peel(actual, 0);
        let all = |this: &Self, ps: &[Type], as_: &[Type], out: &mut Vec<(String, Type)>| {
            ps.len() == as_.len() && ps.iter().zip(as_).all(|(p, a)| this.match_pattern(p, a, binders, out))
        };
        match (&p, &a) {
            // [comptime-pattern] [type-identity] Two named types match when
            // they name one declaration, each as its own file sees it (until
            // 2026-10-30 by spelling, so two modules' `Item` matched); a name
            // that declares nothing (`None`) by spelling.
            (Type::Named { base: pb, .. }, Type::Named { base: ab, .. }) => {
                let same = match (self.world.decl_of(pb), self.world.decl_of(ab)) {
                    (Some(p), Some(a)) => p == a,
                    _ => pb.name.name == ab.name.name,
                };
                same && all(self, &pb.args, &ab.args, out)
            }
            (Type::Union { arms: pa, .. }, Type::Union { arms: aa, .. }) => all(self, pa, aa, out),
            (Type::Tuple { elems: pe, .. }, Type::Tuple { elems: ae, .. }) => all(self, pe, ae, out),
            (Type::Array { elem: pe, .. }, Type::Array { elem: ae, .. }) => self.match_pattern(pe, ae, binders, out),
            (Type::Spread { inner: pi, .. }, Type::Spread { inner: ai, .. }) => self.match_pattern(pi, ai, binders, out),
            (Type::Fn { params: pp, ret: pr, .. }, Type::Fn { params: ap, ret: ar, .. }) => {
                all(self, pp, ap, out) && self.match_pattern(pr, ar, binders, out)
            }
            (Type::Literal { value: pv, .. }, Type::Literal { value: av, .. }) => pv.to_string() == av.to_string(),
            _ => false,
        }
    }

    /// [comptime-pattern] Expands `block` with `binds` in scope as types, and
    /// records for each binder whether this scope used it.
    fn expand_bound(&mut self, binds: Vec<(Ident, Type)>, mut block: Block, out: &mut Vec<Stmt>) {
        let base = self.type_binders.len();
        for (id, ty) in binds {
            self.type_binders.push((id.name.clone(), ty, id.span, 0));
        }
        // [comptime-scope] A kept body is a scope.
        let slot = self.open_scope();
        self.expand_block(&mut block);
        self.close_scope(slot, &block);
        let scope: Vec<(String, Type, Span, usize)> = self.type_binders.drain(base..).collect();
        for (name, _, span, uses) in scope {
            let written = self.unmap(span);
            let entry = self.binder_used.entry(((written.expn, written.start), name)).or_insert((written, false));
            entry.1 |= uses > 0;
        }
        out.extend(block.stmts);
    }

    /// [comptime-scope] Splices the body a comptime test kept (an `[if]`'s
    /// branch, a `[when]`'s arm) as a scope, as an ordinary `if` or `when`
    /// body is one: recorded by its first and last statement
    /// (`Stamp::scopes`), so nothing it declares is visible after it (user
    /// decision 2026-10-20; the body was spliced flat before, and a `let` in
    /// it leaked into the code that followed). A terminal `[if …] ...` takes
    /// the rest of the block, which holds every use, so it reads as before.
    fn expand_scoped(&mut self, mut block: Block, out: &mut Vec<Stmt>) {
        let slot = self.open_scope();
        self.expand_block(&mut block);
        self.close_scope(slot, &block);
        out.extend(block.stmts);
    }

    /// [comptime-scope] Opens a scope the expansion is about to splice flat;
    /// [`Self::close_scope`] marks it once its statements are final.
    fn open_scope(&mut self) -> usize {
        self.scopes.push((Span::default(), Span::default()));
        self.scopes.len() - 1
    }

    fn close_scope(&mut self, slot: usize, block: &Block) {
        if let (Some(first), Some(last)) = (block.stmts.first(), block.stmts.last()) {
            self.scopes[slot] = (first.span(), last.span());
        }
    }

    /// [comptime-eval] Evaluates a head's condition: a `Bool`. `binds`
    /// collects what its patterns bind, when `can_bind`: what a test proves
    /// holds only where the test did, so under `||`, `!` and a call nothing is
    /// bound [flow-or-not] [comptime-pattern]. `None` when it was refused,
    /// already reported.
    fn eval_bool(&mut self, e: &CompExpr, binds: &mut Vec<(Ident, Type)>, can_bind: bool) -> Option<bool> {
        match self.eval(e, binds, can_bind)? {
            CVal::Bool(b) => Some(b),
            other => {
                self.error(e.span(), messages::comptime_eval_type(&"a `Bool`", &other.describe()));
                None
            }
        }
    }

    /// [comptime-eval] Evaluates a compile-time expression over the model.
    /// Evaluation is dynamic: a value of the wrong kind is reported where the
    /// stamp evaluates it, as a template's body is checked where it is
    /// stamped. Every evaluation ends: a `[for]` walks a finite list, and a
    /// head has no loops and calls only std's intrinsics.
    fn eval(&mut self, e: &CompExpr, binds: &mut Vec<(Ident, Type)>, can_bind: bool) -> Option<CVal> {
        match e {
            CompExpr::Bool(b, _) => Some(CVal::Bool(*b)),
            CompExpr::Int { value, long: false, .. } => Some(CVal::Int(*value)),
            CompExpr::Int { value, long: true, .. } => Some(CVal::Long(*value)),
            CompExpr::Char(c, _) => Some(CVal::Char(*c)),
            CompExpr::Str(t, _) => Some(CVal::Str(t.clone())),
            CompExpr::None(_) => Some(CVal::None),
            CompExpr::Name { id, args, span } => self.eval_name(id, args, *span),
            CompExpr::Proj { base, field, span } => {
                let v = self.eval(base, binds, false)?;
                let named = match &**base {
                    CompExpr::Name { id, .. } => Some(id.name.clone()),
                    _ => None,
                };
                let mut r = self.project(v, field, *span, named.as_deref())?;
                // A binder's `.type` is named after the binder.
                if let (CVal::Type { label, .. }, CompExpr::Name { id, .. }) = (&mut r, &**base) {
                    if field.name == "type" {
                        *label = format!("{}.type", id.name);
                    }
                }
                Some(r)
            }
            CompExpr::Lambda { params, body, .. } => Some(CVal::Lambda(params.clone(), body.clone())),
            CompExpr::Call { callee, args, span } => self.eval_call(callee, args, *span),
            CompExpr::Not(inner, _) => {
                let b = self.eval_bool(inner, binds, false)?;
                Some(CVal::Bool(!b))
            }
            CompExpr::Neg(inner, span) => match self.eval(inner, binds, false)? {
                CVal::Int(v) => Some(CVal::Int(-v)),
                CVal::Long(v) => Some(CVal::Long(-v)),
                other => {
                    self.error(*span, messages::comptime_eval_type(&"a number", &other.describe()));
                    None
                }
            },
            // [comptime-logic] Both sides are always evaluated: a misspelled
            // name on the side that would short-circuit away is still a
            // mistake, and is still reported.
            // [comptime-pattern] What the left side bound is in scope on the
            // right: `field.type is <S> S? && S.kind is Struct`.
            CompExpr::Binary { op: BinaryOp::And, lhs, rhs, .. } => {
                let before = binds.len();
                let x = self.eval_bool(lhs, binds, can_bind);
                // A failed test bound nothing, so the right side cannot read
                // what it would have bound: decided here.
                if x == Some(false) && expr_binds(lhs) {
                    return Some(CVal::Bool(false));
                }
                let base = self.type_binders.len();
                if x == Some(true) {
                    for (id, ty) in &binds[before..] {
                        self.type_binders.push((id.name.clone(), ty.clone(), id.span, 0));
                    }
                }
                let y = self.eval_bool(rhs, binds, can_bind);
                let lent: Vec<(String, Type, Span, usize)> = self.type_binders.drain(base..).collect();
                for (name, _, span, uses) in lent {
                    if uses > 0 {
                        let written = self.unmap(span);
                        self.binder_used.entry(((written.expn, written.start), name)).or_insert((written, false)).1 = true;
                    }
                }
                Some(CVal::Bool(x? && y?))
            }
            CompExpr::Binary { op: BinaryOp::Or, lhs, rhs, .. } => {
                let x = self.eval_bool(lhs, binds, false);
                let y = self.eval_bool(rhs, binds, false);
                Some(CVal::Bool(x? || y?))
            }
            CompExpr::Binary { op, lhs, rhs, span } => {
                let x = self.eval(lhs, binds, false);
                let y = self.eval(rhs, binds, false);
                self.binary(*op, x?, y?, *span)
            }
            CompExpr::Is { subject, binders, pattern, span } => {
                let v = self.eval(subject, binds, false)?;
                let b = self.eval_is(v, subject, binders, pattern, binds, can_bind, *span)?;
                Some(CVal::Bool(b))
            }
        }
    }

    /// [comptime-eval] A name in a head: a lambda parameter or `[let]`, a
    /// walk's binder, a qualifier pattern's constant, or a type — the bound
    /// parameter, a pattern binder, or a declared type.
    fn eval_name(&mut self, id: &Ident, args: &[Type], span: Span) -> Option<CVal> {
        if args.is_empty() {
            if self.test.as_ref().is_some_and(|t| t.binder == id.name) {
                return Some(CVal::Test);
            }
            if let Some((_, v)) = self.comp_locals.iter().rev().find(|(n, _)| *n == id.name) {
                return Some(v.clone());
            }
            if let Some(b) = self.binding(&id.name) {
                return Some(CVal::Elem(b.clone()));
            }
            if let Some(i) = self.value_binders.iter().rposition(|(n, ..)| *n == id.name) {
                self.value_binders[i].3 += 1;
                return Some(match self.value_binders[i].1.clone() {
                    crate::types::Const::Int(v) => CVal::Int(v),
                    crate::types::Const::Char(c) => CVal::Char(c),
                    crate::types::Const::Str(t) => CVal::Str(t),
                });
            }
        }
        let is_type = id.name.starts_with(|c: char| c.is_uppercase())
            || self.bound.as_ref().is_some_and(|(p, _)| *p == id.name)
            || self.type_binders.iter().any(|(n, ..)| *n == id.name);
        if !is_type {
            // A lowercase name is read as a value of the bound type: the
            // fields are the type's, so say what to write.
            let hint = match &self.bound {
                Some((p, _)) if id.name.starts_with(|c: char| c.is_lowercase()) => format!(
                    " of a `[for …]` or `[when …]`; the fields of the bound type are read from the type itself, as `{p}.fields`, not from a value of it"
                ),
                _ => String::new(),
            };
            self.error(span, messages::comptime_inline_not_a_binder(&id.name, &hint));
            return None;
        }
        let ct = CompTy { root: id.clone(), via_type: false, args: args.to_vec(), span };
        let ty = self.resolve_ty(&ct)?;
        Some(CVal::Type { ty, root: Some(id.clone()), label: id.name.clone() })
    }

    /// [comptime-eval] `v.field`: a projection of the model.
    fn project(&mut self, v: CVal, field: &Ident, span: Span, named: Option<&str>) -> Option<CVal> {
        let name = field.name.as_str();
        match v {
            // [comptime-tuple] An `Index` has its position and its type, and
            // no name. [comptime-kind] No binder has a kind: its type does.
            CVal::Elem(b) if b.tuple && !matches!(name, "index" | "first" | "last" | "type") => {
                self.error(span, messages::comptime_tuple_unknown_property(&name));
                None
            }
            CVal::Elem(b) => Some(match name {
                "name" => CVal::Name(b),
                "index" => CVal::Int(b.index as i64),
                // [comptime-union-identity] An arm's type, as a hash.
                "type_hash" if b.is_arm => CVal::Long(arm_type_hash(&self.world.arm_identity(&b.ty))),
                // [union-nominal] The tag of the arm in its union.
                "tag" if b.is_arm => CVal::Str(self.world.arm_tag(&b.ty)),
                "first" => CVal::Bool(b.first),
                "last" => CVal::Bool(b.last),
                // [union-derive] A tagged arm's type is its payload's (`None` for a tag with no payload).
                "type" => {
                    let ty = match (b.is_arm, self.world.tag_split_in(&b.ty, &self.generics())) {
                        (true, Some((_, Some(payload)))) => payload,
                        (true, Some((_, None))) => World::simple_named("None", b.decl_span),
                        _ => b.ty.clone(),
                    };
                    CVal::Type { label: format!("{}.type", b.name), ty, root: None }
                }
                "docs" => match &b.docs {
                    Some(t) => CVal::Str(t.clone()),
                    None => CVal::None,
                },
                "default" if b.is_arm => {
                    self.error(span, messages::comptime_default_arm_default(&named.unwrap_or(&b.name)));
                    return None;
                }
                "default" => match b.default_of {
                    Some(_) => CVal::Default,
                    None => CVal::None,
                },
                // [comptime-literals] The member itself.
                "value" => match &b.literal {
                    Some(salvo_syntax::ast::TypeLit::Str(t)) => CVal::Str(t.clone()),
                    Some(salvo_syntax::ast::TypeLit::Int(v)) => CVal::Int(*v),
                    Some(salvo_syntax::ast::TypeLit::Long(v)) => CVal::Long(*v),
                    Some(salvo_syntax::ast::TypeLit::Bool(v)) => CVal::Bool(*v),
                    None => {
                        self.error(span, messages::comptime_literals_value_outside_literals(&named.unwrap_or(&b.name)));
                        return None;
                    }
                },
                other => {
                    self.error(span, messages::comptime_fields_unknown_property(&other));
                    return None;
                }
            }),
            CVal::Type { ty, root, label } => {
                let bound_root = root.as_ref().is_some_and(|r| self.bound.as_ref().is_some_and(|(p, _)| *p == r.name));
                Some(match name {
                    // [comptime-tuple] A tuple has no name, docs or opt-ins.
                    "name" | "docs" | "mutable" if bound_root && self.bound.as_ref().is_some_and(|(_, t)| t.kind == CompKind::Tuple) => {
                        self.error(span, messages::comptime_eval_no_property(&name, &"a `Tuple`"));
                        return None;
                    }
                    "fields" | "arms" | "literals" | "indices" => {
                        let which = match name {
                            "fields" => SeqKind::Fields,
                            "arms" => SeqKind::Arms,
                            "indices" => SeqKind::Indices,
                            _ => SeqKind::Literals,
                        };
                        let elems = self.elements_of(ty, which, span)?;
                        CVal::List(elems.into_iter().map(CVal::Elem).collect())
                    }
                    // [test-kind] The value slots of a parameter's qualifier.
                    "slots" => {
                        let slots = self.slots_of(&ty, span)?;
                        CVal::List(slots.into_iter().map(CVal::Elem).collect())
                    }
                    "kind" => CVal::Kind(self.world.classify(&ty, &self.generics(), 0)),
                    "mutable" if bound_root => {
                        let canbe = self.bound.as_ref().is_some_and(|(_, t)| t.canbe.iter().any(|q| q == "Mut"));
                        CVal::Bool(canbe)
                    }
                    "mutable" => CVal::Bool(self.world.canbe(&ty, "Mut")),
                    // [comptime-union-anonymous] A union written out has no name.
                    "name" if bound_root && self.bound.as_ref().is_some_and(|(_, t)| t.anonymous()) => CVal::None,
                    "name" if bound_root => CVal::Str(self.bound.as_ref().map(|(_, t)| self.world.shown_name(&t.name, t.at())).unwrap_or_default()),
                    "name" if root.is_some() => CVal::Str(label),
                    "docs" if root.is_some() => {
                        let docs = if bound_root {
                            self.bound.as_ref().and_then(|(_, t)| self.world.docs_of(&t.ty))
                        } else {
                            root.as_ref().and_then(|r| self.world.docs_of(&World::simple_named(&r.name, r.span)))
                        };
                        match docs {
                            Some(t) => CVal::Str(t),
                            None => CVal::None,
                        }
                    }
                    "docs" => {
                        self.error(span, messages::comptime_docs_not_binder_or_type(&label));
                        return None;
                    }
                    other => {
                        self.error(span, messages::comptime_eval_no_property(&other, &"a `Type`"));
                        return None;
                    }
                })
            }
            // [test-kind] The test: its parameters, name and id.
            CVal::Test => {
                let t = self.test.clone()?;
                Some(match name {
                    "params" => {
                        let names: Vec<String> = t.params.iter().map(|p| p.name.name.clone()).collect();
                        let n = t.params.len();
                        CVal::List(
                            t.params
                                .iter()
                                .enumerate()
                                .map(|(i, p)| {
                                    CVal::Elem(Binding {
                                        ty: p.ty.clone(),
                                        name: p.name.name.clone(),
                                        index: i,
                                        first: i == 0,
                                        last: i + 1 == n,
                                        decl_span: p.span,
                                        label: format!("parameter `{}`", p.name.name),
                                        is_arm: false,
                                        siblings: names.clone(),
                                        sibling_owner: TEST_PARAMS.to_string(),
                                        default_of: None,
                                        docs: None,
                                        annotations: p.annotations.clone(),
                                        literal: None,
                                        slot: None,
                                        tuple: false,
                                    })
                                })
                                .collect(),
                        )
                    }
                    "name" => CVal::Str(t.name),
                    "id" => CVal::Str(t.id),
                    other => {
                        self.error(span, messages::comptime_eval_no_property(&other, &"a `Test`"));
                        return None;
                    }
                })
            }
            other => {
                self.error(span, messages::comptime_eval_no_property(&name, &other.describe()));
                None
            }
        }
    }

    /// [test-kind] The value slots of the one qualifier of `ty` that has any:
    /// each a constant or a place naming an earlier parameter.
    fn slots_of(&mut self, ty: &Type, span: Span) -> Option<Vec<Binding>> {
        let quals: &[TypeRef] = match ty {
            Type::Named { qualifiers, .. } | Type::QualifiedGroup { qualifiers, .. } => qualifiers,
            _ => &[],
        };
        let slotted: Vec<&TypeRef> = quals.iter().filter(|q| q.value_args.iter().any(|a| matches!(a, Type::Named { base, .. } if !base.binder))).collect();
        if slotted.len() > 1 {
            self.error(span, messages::test_kind_slots_several(&ty));
            return None;
        }
        let Some(q) = slotted.first() else { return Some(Vec::new()) };
        let values: Vec<&Type> = q.value_args.iter().filter(|a| matches!(a, Type::Named { base, .. } if !base.binder)).collect();
        let n = values.len();
        Some(
            values
                .into_iter()
                .enumerate()
                .filter_map(|(i, a)| {
                    let Type::Named { base, .. } = a else { return None };
                    let text = base.name.name.clone();
                    let slot = match crate::types::Const::parse(&text) {
                        Some(c) => SlotVal::Const(c),
                        None => SlotVal::Place(text.clone()),
                    };
                    Some(Binding {
                        ty: a.clone(),
                        name: text,
                        index: i,
                        first: i == 0,
                        last: i + 1 == n,
                        decl_span: base.span,
                        label: format!("slot {i}"),
                        is_arm: false,
                        siblings: Vec::new(),
                        sibling_owner: "slots".to_string(),
                        default_of: None,
                        docs: None,
                        annotations: Vec::new(),
                        literal: None,
                        slot: Some(slot),
                        tuple: false,
                    })
                })
                .collect(),
        )
    }

    /// [comptime-eval] An operator other than `&&` and `||`.
    fn binary(&mut self, op: BinaryOp, x: CVal, y: CVal, span: Span) -> Option<CVal> {
        use std::cmp::Ordering;
        if matches!(op, BinaryOp::Eq | BinaryOp::NotEq) {
            let same = match (&x, &y) {
                // [comptime-name] A name compared with a literal: the literal
                // must be one of the names it could be.
                (CVal::Name(b), CVal::Str(t)) | (CVal::Str(t), CVal::Name(b)) => {
                    if !self.check_names(b, std::slice::from_ref(t), span) {
                        return None;
                    }
                    b.name == *t
                }
                (CVal::Name(a), CVal::Name(b)) => a.name == b.name,
                (CVal::Str(a), CVal::Str(b)) => a == b,
                (CVal::Bool(a), CVal::Bool(b)) => a == b,
                (CVal::Int(a), CVal::Int(b)) | (CVal::Long(a), CVal::Long(b)) => a == b,
                (CVal::Char(a), CVal::Char(b)) => a == b,
                (CVal::Kind(a), CVal::Kind(b)) => a == b,
                (CVal::None, CVal::None) => true,
                (CVal::None, _) | (_, CVal::None) => false,
                _ => {
                    self.error(span, messages::comptime_eval_compare(&x.describe(), &y.describe()));
                    return None;
                }
            };
            return Some(CVal::Bool(same == (op == BinaryOp::Eq)));
        }
        if matches!(op, BinaryOp::Lt | BinaryOp::Gt | BinaryOp::LtEq | BinaryOp::GtEq) {
            let ord: Ordering = match (&x, &y) {
                (CVal::Int(a), CVal::Int(b)) | (CVal::Long(a), CVal::Long(b)) => a.cmp(b),
                (CVal::Char(a), CVal::Char(b)) => a.cmp(b),
                (CVal::Str(a), CVal::Str(b)) => a.cmp(b),
                _ => {
                    self.error(span, messages::comptime_eval_compare(&x.describe(), &y.describe()));
                    return None;
                }
            };
            let r = match op {
                BinaryOp::Lt => ord == Ordering::Less,
                BinaryOp::Gt => ord == Ordering::Greater,
                BinaryOp::LtEq => ord != Ordering::Greater,
                _ => ord != Ordering::Less,
            };
            return Some(CVal::Bool(r));
        }
        let long = match (&x, &y) {
            (CVal::Int(_), CVal::Int(_)) => false,
            (CVal::Long(_), CVal::Long(_)) => true,
            (CVal::Str(a), CVal::Str(b)) if op == BinaryOp::Add => return Some(CVal::Str(format!("{a}{b}"))),
            _ => {
                self.error(span, messages::comptime_eval_arith(&x.describe(), &y.describe()));
                return None;
            }
        };
        let (CVal::Int(a) | CVal::Long(a), CVal::Int(b) | CVal::Long(b)) = (x, y) else { return None };
        let v = match op {
            BinaryOp::Add => a.checked_add(b),
            BinaryOp::Sub => a.checked_sub(b),
            BinaryOp::Mul => a.checked_mul(b),
            BinaryOp::Div => a.checked_div(b),
            BinaryOp::Rem => a.checked_rem(b),
            _ => {
                self.error(span, messages::comptime_eval_arith(&"a number", &"`**`"));
                return None;
            }
        };
        let Some(v) = v.filter(|v| long || i32::try_from(*v).is_ok()) else {
            self.error(span, messages::comptime_eval_overflow());
            return None;
        };
        Some(if long { CVal::Long(v) } else { CVal::Int(v) })
    }

    /// [comptime-eval] `v is pattern`: what the test means is what `v` is.
    #[allow(clippy::too_many_arguments)]
    fn eval_is(&mut self, v: CVal, subject: &CompExpr, binders: &[Ident], pattern: &CompPattern, binds: &mut Vec<(Ident, Type)>, can_bind: bool, span: Span) -> Option<bool> {
        let target = match pattern {
            CompPattern::Strs(lits) => {
                let lits: Vec<String> = lits.iter().map(|(l, _)| l.clone()).collect();
                return match &v {
                    // [comptime-name] `binder.name` is a literal of the union of
                    // its sequence's names: a literal outside it is a mistake at
                    // the template, caught at the first instantiation.
                    CVal::Name(b) => {
                        if !self.check_names(b, &lits, span) {
                            return None;
                        }
                        Some(lits.iter().any(|l| *l == b.name))
                    }
                    CVal::Str(t) => Some(lits.iter().any(|l| l == t)),
                    other => {
                        self.error(span, messages::comptime_eval_type(&"a `Str`", &other.describe()));
                        None
                    }
                };
            }
            CompPattern::Type(t) => t,
        };
        let none_pattern = matches!(target, Type::Named { qualifiers, base } if qualifiers.is_empty() && base.args.is_empty() && base.name.name == "None");
        match v {
            // [comptime-kind] A kind test, against an arm of `Kind`: a program
            // type named `Union` cannot interfere.
            CVal::Kind(actual) => {
                let word = match target {
                    Type::Named { qualifiers, base } if qualifiers.is_empty() => TypeKindWord::parse(&base.name.name),
                    _ => None,
                };
                let Some(word) = word else {
                    self.error(span, messages::comptime_inline_expected_kind_arm(&format!("`{target}`")));
                    return None;
                };
                Some(kind_matches(word, actual))
            }
            // [comptime-qualifier] `field is Short`, `field is <c> Short(c)`.
            CVal::Elem(b) => {
                let name = match subject {
                    CompExpr::Name { id, .. } => id.name.clone(),
                    _ => b.name.clone(),
                };
                if b.is_arm {
                    self.error(span, messages::comptime_qualifier_on_arm(&name));
                    return None;
                }
                if b.tuple {
                    self.error(span, messages::comptime_tuple_qualifier_on_index(&name));
                    return None;
                }
                let qual = match target {
                    Type::Named { qualifiers, base } if qualifiers.is_empty() => base,
                    _ => {
                        self.error(span, messages::comptime_qualifier_type_test(&name));
                        return None;
                    }
                };
                self.match_annotation(&b.annotations, qual, binders, known::COMPTIME_FIELD, span, can_bind)
            }
            CVal::Type { ty: t, root, label } => {
                // [comptime-qualifier] `T is Named`, `T is <n> Named(n)`: the
                // struct's own comptime qualifiers, not a type test.
                if let Type::Named { qualifiers, base } = target {
                    if qualifiers.is_empty() && self.world.comptime_qual(&base.name.name, base.name.span).is_some() {
                        let Some(root) = root else {
                            self.error(span, messages::comptime_qualifier_on_type(&base.name.name, &label.trim_end_matches(".type")));
                            return None;
                        };
                        let annotations = match &self.bound {
                            Some((param, target)) if *param == root.name => self.world.struct_named(&target.name, target.at()).map(|s| s.annotations.clone()),
                            _ => self.world.struct_named(&root.name, root.span).map(|s| s.annotations.clone()),
                        };
                        let Some(annotations) = annotations else {
                            self.error(span, messages::comptime_qualifier_not_a_struct(&root.name));
                            return None;
                        };
                        return self.match_annotation(&annotations, base, binders, known::COMPTIME_STRUCT, span, can_bind);
                    }
                }
                self.type_test(&t, binders, target, binds, can_bind, span)
            }
            // [comptime-default] [comptime-docs] `field.default is None`,
            // `field.docs is None`.
            CVal::None if none_pattern => Some(true),
            CVal::Default | CVal::Str(_) if none_pattern => Some(false),
            other => {
                self.error(span, messages::comptime_eval_bad_is(&other.describe()));
                None
            }
        }
    }

    /// [comptime-pattern] A type tested against a pattern: its qualifiers
    /// are tested and their constants bound (`<lo, hi> InRange(lo, hi) *`),
    /// then the base, binding the parts the binders stand at.
    fn type_test(&mut self, t: &Type, binders: &[Ident], target: &Type, binds: &mut Vec<(Ident, Type)>, can_bind: bool, span: Span) -> Option<bool> {
        let (target, quals_ok) = match target {
            Type::Named { qualifiers, base } if !qualifiers.is_empty() => {
                let values = binders.iter().any(|b| b.name.starts_with(|c: char| c.is_lowercase()));
                if values && !can_bind {
                    self.error(span, messages::comptime_pattern_binder_under_or_not());
                    return None;
                }
                let ok = self.match_type_quals(qualifiers, t, binders, span)?;
                (Type::Named { qualifiers: Vec::new(), base: base.clone() }, ok)
            }
            other => (other.clone(), true),
        };
        let target = &target;
        let type_binders: Vec<Ident> = binders.iter().filter(|b| !b.name.starts_with(|c: char| c.is_lowercase())).cloned().collect();
        let binders = &type_binders;
        if !self.check_pattern(binders, target, span) {
            return None;
        }
        if !quals_ok {
            return Some(false);
        }
        if !binders.is_empty() && !can_bind {
            self.error(span, messages::comptime_pattern_binder_under_or_not());
            return None;
        }
        let names: Vec<String> = binders.iter().map(|b| b.name.clone()).collect();
        let mut got: Vec<(String, Type)> = Vec::new();
        let matched = self.match_pattern(target, t, &names, &mut got);
        if matched {
            for (name, ty) in got {
                let Some(id) = binders.iter().find(|b| b.name == name) else { continue };
                if binds.iter().any(|(b, _)| b.name == name) {
                    self.error(span, messages::comptime_pattern_duplicate_binder(&name));
                    return None;
                }
                binds.push((id.clone(), ty));
            }
        }
        Some(matched)
    }

    /// [comptime-eval-fns] A call in a head: only a compile-time function,
    /// one `std.core.comptime` declares `comptime intrinsic`, is visible
    /// there (user decision 2026-11-05: heads start limited).
    fn eval_call(&mut self, callee: &Ident, args: &[CompExpr], span: Span) -> Option<CVal> {
        let name = callee.name.as_str();
        if !self.world.comptime_intrinsic(name, callee.span) {
            if self.world.runtime_fn(name, callee.span) {
                self.error(callee.span, messages::comptime_eval_runtime_fn(&name));
            } else {
                self.error(callee.span, messages::comptime_eval_unknown_fn(&name));
            }
            return None;
        }
        let arity = match name {
            "size" => 1,
            _ => 2,
        };
        if args.len() != arity {
            self.error(span, messages::comptime_eval_arity(&name, arity, args.len()));
            return None;
        }
        let mut none = Vec::new();
        let list = match self.eval(&args[0], &mut none, false)? {
            CVal::List(xs) => xs,
            other => {
                self.error(args[0].span(), messages::comptime_eval_type(&"a `List`", &other.describe()));
                return None;
            }
        };
        if name == "size" {
            return Some(CVal::Int(list.len() as i64));
        }
        if name == "get" {
            let i = match self.eval(&args[1], &mut none, false)? {
                CVal::Int(i) => i,
                other => {
                    self.error(args[1].span(), messages::comptime_eval_type(&"an `Int`", &other.describe()));
                    return None;
                }
            };
            return Some(usize::try_from(i).ok().and_then(|i| list.get(i).cloned()).unwrap_or(CVal::None));
        }
        let (params, body) = match self.eval(&args[1], &mut none, false)? {
            CVal::Lambda(params, body) => (params, body),
            other => {
                self.error(args[1].span(), messages::comptime_eval_type(&"a lambda", &other.describe()));
                return None;
            }
        };
        if params.len() != 1 {
            self.error(args[1].span(), messages::comptime_eval_lambda_arity(&name, params.len()));
            return None;
        }
        let n = list.len();
        let mut kept = Vec::new();
        for x in list {
            let keep = self.apply(&params[0], &body, x.clone())?;
            if keep {
                kept.push(x);
            }
        }
        let total = kept.len();
        Some(match name {
            "filter" => CVal::List(kept),
            "count" => CVal::Int(total as i64),
            "any" => CVal::Bool(total > 0),
            // `all`: every element kept.
            _ => CVal::Bool(total == n),
        })
    }

    /// [comptime-eval] A lambda's body, with its parameter bound to `x`: as a
    /// binder when `x` is a field, arm or literal, so the body reads it as
    /// one (`f is Key`, `f.name`).
    fn apply(&mut self, param: &Ident, body: &CompExpr, x: CVal) -> Option<bool> {
        let mut none = Vec::new();
        let r = match x {
            CVal::Elem(b) => {
                self.env.push((param.name.clone(), b));
                let r = self.eval_bool(body, &mut none, false);
                self.env.pop();
                r
            }
            other => {
                self.comp_locals.push((param.name.clone(), other));
                let r = self.eval_bool(body, &mut none, false);
                self.comp_locals.pop();
                r
            }
        };
        r
    }

    /// [comptime-eval] A `[for … in e]`'s or an `inline for`'s sequence:
    /// fields, arms or literals.
    fn eval_seq(&mut self, e: &CompExpr) -> Option<Vec<Binding>> {
        let mut none = Vec::new();
        match self.eval(e, &mut none, false)? {
            CVal::List(xs) => {
                let mut out = Vec::with_capacity(xs.len());
                for x in xs {
                    match x {
                        CVal::Elem(b) => out.push(b),
                        other => {
                            self.error(e.span(), messages::comptime_eval_not_walkable(&other.describe()));
                            return None;
                        }
                    }
                }
                Some(out)
            }
            other => {
                self.error(e.span(), messages::comptime_eval_not_walkable(&other.describe()));
                None
            }
        }
    }

    /// One unrolled copy of `template` with `binder` bound to `b`: fresh
    /// spans, each a scope (`Stamp::scopes`) so two copies in one block do
    /// not redeclare,
    /// then substituted and expanded.
    fn copy(&mut self, template: &Block, binder: &str, b: &Binding) -> Block {
        let mut block = template.clone();
        let mut copy = Retag::fresh(self.next_expn);
        let id = copy.expn;
        visit_mut::walk_block(&mut copy, &mut block);
        self.expansions.push(ExpansionRecord {
            id,
            parent: self.current,
            kind: ExpansionKind::Copy {
                target: b.decl_span,
                label: b.label.clone(),
                written: self.in_place.then(|| {
                    if b.is_arm {
                        format!("`{binder}` is `{}`", b.name)
                    } else {
                        format!("`{binder}` is `{}` (`{}`)", b.name, b.ty)
                    }
                }),
            },
        });
        // [comptime-scope] The copy is a scope: two copies' `let c` are two
        // bindings, and neither is visible after its copy. [test-kind] Except
        // a copy for a test's parameter, whose local keeps the parameter's
        // name for the copies after it.
        let slot = (b.sibling_owner != TEST_PARAMS).then(|| self.open_scope());
        self.env.push((binder.to_string(), b.clone()));
        let enclosing = std::mem::replace(&mut self.current, id);
        self.expand_block(&mut block);
        self.current = enclosing;
        self.env.pop();
        if let Some(slot) = slot {
            self.close_scope(slot, &block);
        }
        block
    }

    /// Expands the comptime statements of a block in place and substitutes
    /// the ordinary ones.
    fn expand_block(&mut self, block: &mut Block) {
        self.expand_comp_stmts(block, true);
    }

    /// The comptime statements only: what the `visit_block` hook runs on a
    /// nested block, whose ordinary statements the walk is about to visit
    /// anyway.
    fn expand_comp_stmts(&mut self, block: &mut Block, walk_plain: bool) {
        let stmts = std::mem::take(&mut block.stmts);
        let mut out: Vec<Stmt> = Vec::with_capacity(stmts.len());
        // [comptime-eval] A `[let]` holds for the rest of its block.
        let (env_len, locals_len) = (self.env.len(), self.comp_locals.len());
        let value_tail = std::mem::take(&mut self.value_tail);
        let last = stmts.len().saturating_sub(1);
        for (i, stmt) in stmts.into_iter().enumerate() {
            if value_tail && i == last && matches!(stmt, Stmt::Comp(_)) {
                self.as_value = true;
            }
            match stmt {
                Stmt::Comp(CompStmt::Let { span, .. }) if !walk_plain => {
                    // The block's plain statements are walked after this, by
                    // the visitor, where the `[let]` would no longer hold.
                    self.error(span, messages::comptime_eval_let_nested());
                }
                Stmt::Comp(c) => self.expand_comp(c, &mut out),
                mut other => {
                    // [test-kind] `let [p]: [p.type] = …` declares the local a
                    // binder's name stands for.
                    if let Stmt::Let { pattern: Pattern::Ident(id), .. } = &mut other {
                        if let Some(inner) = id.name.strip_prefix('[').and_then(|s| s.strip_suffix(']')).map(str::to_string) {
                            match self.binding(&inner).filter(|b| !b.is_arm && !b.tuple && b.slot.is_none()).map(|b| b.name.clone()) {
                                Some(name) => id.name = name,
                                None => {
                                    let span = id.span;
                                    self.error(span, messages::comptime_access_not_a_field_binder(&inner));
                                }
                            }
                        }
                    }
                    // [comptime-eval] No shadowing: a runtime `let` may not
                    // take a `[let]`'s name.
                    if let Stmt::Let { pattern: Pattern::Ident(id), .. } = &other {
                        if self.comp_locals[locals_len..].iter().any(|(n, _)| *n == id.name) || self.env[env_len..].iter().any(|(n, _)| *n == id.name) {
                            self.error(id.span, messages::comptime_eval_let_shadow(&id.name));
                        }
                    }
                    if walk_plain {
                        visit_mut::walk_stmt(self, &mut other);
                    }
                    out.push(other);
                }
            }
        }
        if walk_plain {
            self.env.truncate(env_len);
            self.comp_locals.truncate(locals_len);
        }
        block.stmts = out;
    }

    fn expand_comp(&mut self, c: CompStmt, out: &mut Vec<Stmt>) {
        let as_value = std::mem::take(&mut self.as_value);
        match c {
            CompStmt::Let { name, value, span } => {
                let taken = self.comp_locals.iter().any(|(n, _)| *n == name.name)
                    || self.binding(&name.name).is_some()
                    || self.params.iter().any(|p| p.name.name == name.name)
                    || self.bound.as_ref().is_some_and(|(p, _)| *p == name.name);
                if taken {
                    self.error(name.span, messages::comptime_eval_let_shadow(&name.name));
                    return;
                }
                let mut none = Vec::new();
                let Some(v) = self.eval(&value, &mut none, false) else { return };
                let _ = span;
                match v {
                    CVal::Elem(b) => self.env.push((name.name.clone(), b)),
                    other => self.comp_locals.push((name.name.clone(), other)),
                }
            }
            CompStmt::For { binder, seq, body, .. } => {
                let Some(elements) = self.eval_seq(&seq) else { return };
                for b in &elements {
                    let copy = self.copy(&body, &binder.name, b);
                    out.extend(copy.stmts);
                }
            }
            CompStmt::If { cond, then, else_, span } => {
                let mut binds = Vec::new();
                let saved_values = std::mem::take(&mut self.value_binds);
                let taken = self.eval_bool(&cond, &mut binds, true);
                let values = std::mem::replace(&mut self.value_binds, saved_values);
                let Some(taken) = taken else { return };
                if taken {
                    let base = self.value_binders.len();
                    for (id, c) in values {
                        self.value_binders.push((id.name.clone(), c, id.span, 0));
                    }
                    self.value_tail = as_value;
                    self.expand_bound(binds, then, out);
                    let scope: Vec<(String, crate::types::Const, Span, usize)> = self.value_binders.drain(base..).collect();
                    for (name, _, span, uses) in scope {
                        let written = self.unmap(span);
                        let entry = self.binder_used.entry(((written.expn, written.start), name)).or_insert((written, false));
                        entry.1 |= uses > 0;
                    }
                } else if let Some(chosen) = else_ {
                    self.value_tail = as_value;
                    self.expand_scoped(chosen, out);
                } else if as_value {
                    // [comptime-value] Nothing kept, so nothing to be the value.
                    let at = self.refused_at();
                    self.error(span, messages::comptime_value_no_branch(&at));
                }
            }
            CompStmt::WhenType { ty, arms, span } => {
                let Some(t) = self.resolve_ty(&ty) else { return };
                let bodies: Vec<Span> = arms.iter().map(|a| a.body.span).collect();
                let mut ok = true;
                for arm in &arms {
                    ok &= self.check_pattern(&arm.binders, &arm.pattern, arm.span);
                }
                if !ok {
                    return;
                }
                for arm in arms {
                    let names: Vec<String> = arm.binders.iter().map(|b| b.name.clone()).collect();
                    let mut got: Vec<(String, Type)> = Vec::new();
                    if self.match_pattern(&arm.pattern, &t, &names, &mut got) {
                        let binds = got
                            .into_iter()
                            .filter_map(|(n, ty)| arm.binders.iter().find(|b| b.name == n).map(|id| (id.clone(), ty)))
                            .collect();
                        self.record_when_arms(span, Vec::new(), true, bodies.clone());
                        self.value_tail = as_value;
                        self.expand_bound(binds, arm.body, out);
                        return;
                    }
                }
                self.record_when_arms(span, vec![t.to_string()], true, bodies);
                // [comptime-pattern] [when-exhaustive] The arms cover the type
                // this copy meets, as a `when` with a subject covers its arms.
                // Types are not a closed set, but the subject's range is: every
                // expansion knows the struct's fields (or the union's arms) it
                // walks, so each copy either finds its arm or is reported.
                let subject = if ty.via_type { format!("{}.type", ty.root.name) } else { ty.root.name.clone() };
                self.error(
                    span,
                    messages::comptime_pattern_no_arm_matches(&subject, &t),
                );
            }
            CompStmt::WhenKind { ty, arms, span } => {
                // [comptime-kind] `[when field.kind]`: a binder has no kind,
                // its type has (`field.type.kind`).
                if !ty.via_type {
                    if let Some(b) = self.binding(&ty.root.name) {
                        let m = if b.tuple {
                            messages::comptime_tuple_unknown_property("kind")
                        } else {
                            messages::comptime_fields_unknown_property("kind")
                        };
                        self.error(ty.span, m);
                        return;
                    }
                }
                let Some(t) = self.resolve_ty(&ty) else { return };
                let actual = self.world.classify(&t, &self.generics(), 0);
                // Exhaustive over the kinds (comptime round 3), with no `else`
                // [when-exhaustive]: a kind added to the language is an error in
                // every compfn that did not consider it.
                if let Some(m) = kind_arms_incomplete(&arms) {
                    // At the written construct, as every expansion error is
                    // (a copy's nodes are the template's [node-origin]).
                    self.error(span, m);
                    return;
                }
                let chosen = arms
                    .into_iter()
                    .find(|a| kind_matches(a.kind, actual))
                    .map(|a| a.body);
                let Some(chosen) = chosen else {
                    self.error(span, messages::comptime_inline_unhandled_kind(&self.world.normalized(&t), actual.word()));
                    return;
                };
                self.value_tail = as_value;
                self.expand_scoped(chosen, out);
            }
            CompStmt::WhenName { binder, arms, span } => {
                let Some(b) = self.binding(&binder.name).cloned() else {
                    self.error(span, messages::comptime_name_not_a_binder(&binder.name));
                    return;
                };
                if b.tuple {
                    self.error(span, messages::comptime_tuple_unknown_property(&"name"));
                    return;
                }
                // [comptime-name] Every literal names a member of the union,
                // and no name is covered twice: the second arm could never be
                // taken [when-exhaustive].
                let mut covered: Vec<String> = Vec::new();
                let mut ok = true;
                for arm in &arms {
                    for (lit, lspan) in &arm.lits {
                        if covered.contains(lit) {
                            self.error(*lspan, messages::comptime_name_covered_twice(&lit, &binder.name));
                            ok = false;
                        }
                        ok &= self.check_names(&b, std::slice::from_ref(lit), *lspan);
                        covered.push(lit.clone());
                    }
                }
                if !ok {
                    return;
                }
                {
                    let uncovered: Vec<String> =
                        b.siblings.iter().filter(|s| !covered.contains(s)).map(|s| format!("\"{s}\"")).collect();
                    let bodies = arms.iter().map(|a| a.body.span).collect();
                    self.record_when_arms(span, uncovered, false, bodies);
                    let missing: Vec<String> = b
                        .siblings
                        .iter()
                        .filter(|s| !covered.contains(s))
                        .map(|s| format!("`{s}`"))
                        .collect();
                    if !missing.is_empty() {
                        self.error(
                            span,
                            messages::comptime_name_missing_names(&binder.name, b.is_arm, &b.sibling_owner, &missing.join(", ")),
                        );
                        return;
                    }
                }
                let chosen = arms
                    .into_iter()
                    .find(|a| a.lits.iter().any(|(l, _)| *l == b.name))
                    .map(|a| a.body);
                if let Some(chosen) = chosen {
                    self.value_tail = as_value;
                    self.expand_scoped(chosen, out);
                }
            }
            CompStmt::WhenArms { mut value, binder, body, span } => {
                // The subject's arms come from what it reads: a `v.[field]`
                // (the field's type) or a parameter of the bound type.
                let subject_ty = match &value {
                    Expr::Field { field, .. } if field.name.starts_with('[') => {
                        let b = field.name.trim_start_matches('[').trim_end_matches(']').to_string();
                        self.binding(&b).map(|b| b.ty.clone())
                    }
                    Expr::Ident(id) => match &self.bound {
                        Some((_, t)) => Some(t.ty.clone()),
                        // An expanded-in-place compfn: the parameter's written type.
                        None => self.params.iter().find(|p| p.name.name == id.name).map(|p| p.ty.clone()),
                    },
                    _ => None,
                };
                let Some(subject_ty) = subject_ty else {
                    self.error(span, messages::comptime_inline_when_value_subject());
                    return;
                };
                if self.world.classify(&subject_ty, &self.generics(), 0) != TypeKindWord::Union {
                    self.error(span, messages::comptime_inline_when_value_not_union(&self.world.normalized(&subject_ty)));
                    return;
                }
                let narrow_key = subject_key(&value);
                visit_mut::walk_expr(self, &mut value);
                let arms = self.arms_of_type(&subject_ty);
                let n = arms.len();
                let siblings: Vec<String> = arms.iter().map(arm_name).collect();
                let sibling_owner = named_base(&subject_ty).unwrap_or_else(|| self.world.normalized(&subject_ty));
                let mut branches = Vec::new();
                for (i, arm) in arms.iter().enumerate() {
                    let Some(mut check) = arm_check(arm) else {
                        self.error(span, messages::comptime_inline_unnamed_arm(&arm, &self.world.normalized(&subject_ty)));
                        return;
                    };
                    let b = Binding {
                        ty: arm.clone(),
                        name: arm_name(arm),
                        index: i,
                        first: i == 0,
                        last: i + 1 == n,
                        decl_span: arm.span(),
                        label: format!("{} arm `{}`", self.world.normalized(&subject_ty), arm),
                        is_arm: true,
                        siblings: siblings.clone(),
                        sibling_owner: sibling_owner.clone(),
                        default_of: None,
                        docs: self.world.docs_of(arm),
                        annotations: Vec::new(),
                        literal: None,
                    slot: None,
                    tuple: false,
                };
                    // [comptime-call] In the arm's copy the subject is the
                    // arm's type, as the `when` it unrolls into narrows it.
                    if let Some(k) = &narrow_key {
                        self.narrowed.push((k.clone(), arm.clone()));
                    }
                    let mut body = self.copy(&body, &binder.name, &b);
                    if narrow_key.is_some() {
                        self.narrowed.pop();
                    }
                    // [union-derive] [pick-kept-binder] A tagged arm's own function is its payload's,
                    // and any arm with a value is taken both ways by the site's functions for the
                    // union and for the arm: the copy reads the payload, through a generated binder
                    // of the arm bound as a `let` binds (a copy or a move), one per `[when]` it
                    // unrolls. A protocol's message arm is its send's struct, read the same way; a
                    // protocol of one send is that struct, and its copy is the code (below).
                    let lone_message = n == 1 && self.world.message_arms(&subject_ty).is_some();
                    let own = !lone_message && (self.world.own_function_payload(arm, &self.generics()).is_some() || !is_none_type(arm));
                    let bspan = span.in_expansion(self.made().expn);
                    let mut binding = None;
                    if let (Some(k), true) = (&narrow_key, own) {
                        let name = salvo_syntax::generated_name(&format!("__stamped{}", self.narrowed.len()));
                        let binder = Ident { name, span: bspan };
                        let mut reads = ReadThroughBinder { key: k.clone(), binder: binder.clone(), read: false };
                        visit_mut::walk_block(&mut reads, &mut body);
                        if reads.read {
                            binding = Some(binder);
                        }
                    }
                    // The check's spans come from the union's declaration; two
                    // stamps at one union would key the checker's `is` tables on
                    // the same node, so each copy gets its own. It is read
                    // where the arm is written [comptime-hygiene]: a named
                    // union flattened in from another file names its arms in
                    // that file's scope [comptime-union-flat].
                    for c in &mut check {
                        self.splice_ref(c);
                    }
                    branches.push(WhenBranch {
                        check,
                        or: Vec::new(),
                        hole: None,
                        binding,
                        head: bspan.ungrouped(),
                        body,
                        span: bspan,
                    });
                }
                // [actor-message] A protocol of one send: its message *is*
                // the one arm, not a union of one, so the copy is the code.
                if n == 1 && self.world.message_arms(&subject_ty).is_some() {
                    if let Some(only) = branches.pop() {
                        out.extend(only.body.stmts);
                    }
                    return;
                }
                let when_span = span.in_expansion(self.made().expn);
                out.push(Stmt::Expr(Expr::When {
                    binding: None,
                    subject: Box::new(value),
                    branches,
                    origin: None,
                    span: when_span,
                }));
            }
            CompStmt::Refuse { mut message, span } => {
                // [comptime-eval] An interpolation of a compile-time
                // expression is its value: `${size(keys)}`, `${T.name}`.
                if let Expr::Str { parts, .. } = &mut message {
                    for part in parts.iter_mut() {
                        if let StrExprPart::Interp(inner) = part {
                            if let Some(ce) = comp_of_expr(inner) {
                                let mut none = Vec::new();
                                let Some(v) = self.eval(&ce, &mut none, false) else { return };
                                match v.text() {
                                    Some(t) => *part = StrExprPart::text(t),
                                    None => {
                                        self.error(ce.span(), messages::comptime_eval_type(&"a value with a text", &v.describe()));
                                        return;
                                    }
                                }
                            }
                        }
                    }
                    let folded: Vec<StrExprPart> = std::mem::take(parts);
                    for p in folded {
                        push_part(parts, p);
                    }
                }
                visit_mut::walk_expr(self, &mut message);
                let text = match literal_text(&message) {
                    Some(t) => t,
                    None => {
                        self.error(span, messages::comptime_refuse_non_literal_message());
                        return;
                    }
                };
                let at = self.refused_at();
                self.error(span, messages::comptime_refuse_refused(&at, &text));
            }
        }
    }

    /// [comptime-refuse] What a stamp's error names: the stamped type, or an
    /// expanded-in-place fn's name.
    fn refused_at(&self) -> String {
        self.bound.as_ref().map(|(_, t)| t.name.clone()).or_else(|| self.fn_name.clone()).unwrap_or_default()
    }

    /// [node-origin] A fresh expansion for nodes the expansion makes up (the
    /// `when` an `[when value]` unrolls into, its arms' tests): they keep the
    /// range of what they were made from, and their diagnostics land at the
    /// site.
    fn made(&mut self) -> Retag {
        let made = Retag::fresh(self.next_expn);
        self.expansions.push(ExpansionRecord { id: made.expn, parent: self.current, kind: ExpansionKind::Made });
        made
    }

    /// [comptime-hygiene] A type put in place of a splice, as its own
    /// expansion (`ExpansionKind::Splice`) that names the file it was written
    /// in: numbering the stamped file retags its nodes with that file's tag,
    /// and the expansion is how resolution still reads it where it was
    /// written (a field's type where its struct is declared).
    fn splice(&mut self, mut ty: Type) -> Type {
        let Some(&file) = self.world.tag_files.get(&ty.span().file) else { return ty };
        let mut tag = Retag::fresh(self.next_expn);
        self.expansions.push(ExpansionRecord { id: tag.expn, parent: self.current, kind: ExpansionKind::Splice { file } });
        visit_mut::walk_type(&mut tag, &mut ty);
        ty
    }

    /// [comptime-hygiene] A type reference put in the copy, read where it
    /// was written as [`Expander::splice`] reads a type; a made node where
    /// its file is not known.
    fn splice_ref(&mut self, r: &mut TypeRef) {
        match self.world.tag_files.get(&r.span.file).copied() {
            Some(file) => {
                let mut tag = Retag::fresh(self.next_expn);
                self.expansions.push(ExpansionRecord { id: tag.expn, parent: self.current, kind: ExpansionKind::Splice { file } });
                visit_mut::walk_type_ref(&mut tag, r);
            }
            None => {
                let mut made = self.made();
                visit_mut::walk_type_ref(&mut made, r);
            }
        }
    }

    fn str_lit(&self, text: &str, span: Span) -> Expr {
        Expr::Str {
            parts: vec![StrExprPart::text(text.to_string())],
            span,
        }
    }
}

/// Signature substitution only: `T` → the target, `b.type` → nothing (a
/// signature has no binders).
struct SigSubst<'a, 'w> {
    ex: &'a mut Expander<'w>,
}

impl MutVisitor for SigSubst<'_, '_> {
    fn visit_type(&mut self, ty: &mut Type) {
        self.ex.visit_type(ty);
    }
}

impl MutVisitor for Expander<'_> {
    fn visit_type(&mut self, ty: &mut Type) {
        let Type::Named { qualifiers, base } = ty else { return };
        // [comptime-pattern] A pattern binder stands for the type it bound.
        if base.args.is_empty() {
            if let Some(i) = self.type_binders.iter().rposition(|(n, ..)| *n == base.name.name) {
                self.type_binders[i].3 += 1;
                let bound = self.type_binders[i].1.clone();
                let mut new = self.splice(bound);
                if !qualifiers.is_empty() {
                    match &mut new {
                        Type::Named { qualifiers: q2, .. } => {
                            let mut all = qualifiers.clone();
                            all.extend(q2.drain(..));
                            *q2 = all;
                        }
                        other => {
                            let span = other.span();
                            new = Type::QualifiedGroup {
                                qualifiers: qualifiers.clone(),
                                base: Box::new(other.clone()),
                                span,
                            };
                        }
                    }
                }
                *ty = new;
                return;
            }
        }
        let replacement = if let Some(b) = base.name.name.strip_suffix(".type") {
            match self.binding(b) {
                Some(bd) => Some(bd.ty.clone()),
                None => {
                    let span = base.span;
                    self.error(span, messages::comptime_fields_not_a_binder(&b));
                    None
                }
            }
        } else if let Some((param, target)) = &self.bound {
            if base.name.name == *param && base.args.is_empty() {
                Some(target.ty.clone())
            } else {
                None
            }
        } else {
            None
        };
        let Some(new) = replacement else { return };
        let mut new = self.splice(new);
        if !qualifiers.is_empty() {
            match &mut new {
                Type::Named { qualifiers: q2, .. } => {
                    let mut all = qualifiers.clone();
                    all.extend(q2.drain(..));
                    *q2 = all;
                }
                other => {
                    let span = other.span();
                    new = Type::QualifiedGroup {
                        qualifiers: qualifiers.clone(),
                        base: Box::new(other.clone()),
                        span,
                    };
                }
            }
        }
        *ty = new;
    }

    fn visit_expr(&mut self, expr: &mut Expr) {
        // [comptime-value] A comptime head where a value goes: the walk
        // expands it as the block's one statement next (`visit_block`), into
        // the kept body, and the block is an ordinary block from then on.
        if let Expr::Block { comptime, .. } = expr {
            if std::mem::take(comptime) {
                self.as_value = true;
            }
        }
        // [comptime-call] `[to_json@demo(t.[field])]`: the template stamped
        // at the argument's type as a hidden fn, and an ordinary call of it.
        // The arguments are walked next, as written.
        if let Expr::Call { callee, args, span, .. } = expr {
            if let Expr::Ident(id) = &mut **callee {
                if let Some(inner) = self.unknown_splice_callee(&id.name) {
                    // `[f](…)` naming no binder: the old spelling of a
                    // comptime call, maybe — say the new one.
                    let hint = format!(": to expand a template, write the whole call in the brackets, `[{inner}(…)]`");
                    self.error(id.span, messages::comptime_access_not_a_binder(&inner, &hint));
                    *expr = Expr::Error { span: *span };
                    return;
                }
                if let Some(call) = self.comptime_call_name(&id.name) {
                    let span = *span;
                    let from = id.span;
                    if let Some(hidden) = self.comptime_call(&call, from, args, span) {
                        id.name = hidden;
                    } else {
                        // Reported: the call is left to nothing more.
                        *expr = Expr::Error { span };
                        return;
                    }
                }
            }
        }
        // [test-kind] `[test.body]`, `[test.config]`, `[p]`, `[s]`: a name the
        // expansion makes structure — a generated fn, a parameter's local,
        // or a slot (a constant as its literal, a place as a read).
        if let Expr::Ident(id) = expr {
            if let Some(inner) = id.name.strip_prefix('[').and_then(|s| s.strip_suffix(']')).map(str::to_string) {
                let span = id.span;
                if let Some(t) = self.test.clone() {
                    if inner == format!("{}.body", t.binder) {
                        id.name = t.body_fn;
                        return;
                    }
                    if inner == format!("{}.config", t.binder) {
                        id.name = t.config;
                        return;
                    }
                }
                match self.binding(&inner).cloned() {
                    Some(bd) => match bd.slot {
                        Some(SlotVal::Const(c)) => {
                            *expr = match c {
                                crate::types::Const::Int(value) => Expr::Int { value, long: false, span, spelling: None },
                                crate::types::Const::Char(value) => Expr::Char { value, spelling: None, span },
                                crate::types::Const::Str(text) => self.str_lit(&text, span),
                            }
                        }
                        Some(SlotVal::Place(path)) => {
                            if path.contains('.') {
                                self.error(span, messages::comptime_access_not_a_binder(&path, ""));
                            } else {
                                *expr = Expr::Ident(Ident { name: path, span });
                            }
                        }
                        None => id.name = bd.name,
                    },
                    None => self.error(span, messages::comptime_access_not_a_binder(&inner, "")),
                }
                return;
            }
        }
        // [test-kind] Heads in a call's argument list: one argument per copy.
        if let Expr::Call { args, .. } = expr {
            if args.iter().any(is_arg_head) {
                self.expand_arg_heads(args);
            }
        }
        // [comptime-eval] A `[let]` reads as its value: a scalar as its
        // literal; anything else exists only in heads.
        if let Expr::Ident(id) = expr {
            if let Some((_, v)) = self.comp_locals.iter().rev().find(|(n, _)| *n == id.name).cloned() {
                let span = id.span;
                *expr = match v {
                    CVal::Bool(value) => Expr::Bool { value, span },
                    CVal::Int(value) => Expr::Int { value, long: false, span, spelling: None },
                    CVal::Long(value) => Expr::Int { value, long: true, span, spelling: None },
                    CVal::Char(value) => Expr::Char { value, spelling: None, span },
                    CVal::Str(t) => self.str_lit(&t, span),
                    CVal::Name(b) => self.str_lit(&b.name, span),
                    CVal::None => Expr::Ident(Ident { name: "None".to_string(), span }),
                    other => {
                        let name = id.name.clone();
                        self.error(span, messages::comptime_eval_let_in_body(&name, &other.describe()));
                        return;
                    }
                };
                return;
            }
        }
        // [comptime-qualifier] A constant binder reads as its constant.
        if let Expr::Ident(id) = expr {
            if let Some(i) = self.value_binders.iter().rposition(|(n, ..)| *n == id.name) {
                self.value_binders[i].3 += 1;
                let span = id.span;
                *expr = match self.value_binders[i].1.clone() {
                    crate::types::Const::Int(value) => Expr::Int { value, long: false, span, spelling: None },
                    crate::types::Const::Char(value) => Expr::Char { value, spelling: None, span },
                    crate::types::Const::Str(text) => self.str_lit(&text, span),
                };
                return;
            }
        }
        // [comptime-arm] `[arm.type](value)`: the constructor of the arm's
        // type — its qualifiers' type-fn for a qualified arm (`Ok(value)` for
        // `Ok Str`, as one writes it), the base's for a plain one.
        if let Expr::Call { callee, type_args, type_callee, .. } = expr {
            if let Expr::Ident(id) = &mut **callee {
                if let Some(b) = id.name.strip_suffix(".type").map(str::to_string) {
                    let span = id.span;
                    match self.binding(&b).map(|bd| bd.ty.clone()) {
                        Some(Type::Named { base, .. }) if base.name.name == "None" => {
                            self.error(span, messages::comptime_arm_none_called());
                        }
                        Some(Type::Named { qualifiers, base }) => {
                            if qualifiers.is_empty() {
                                id.name = base.name.name.clone();
                            } else {
                                // The qualifiers' type-fn: the last qualifier is the callee's owner, the ones before it its qualifiers.
                                let names: Vec<Ident> = qualifiers.iter().map(|q| q.name.clone()).collect();
                                let (owner, quals) = names.split_last().expect("a qualified arm");
                                let written = TypeCallee { qualifiers: quals.to_vec(), owner: vec![owner.clone()], dot: false };
                                id.name = salvo_syntax::parser::flat_key(&written);
                                *type_callee = Some(written);
                                // A generic claim over its subject (`Ok<T> of
                                // T`) is told the subject: `Ok<Str>(value)`.
                                let generic = qualifiers.len() == 1
                                    && self.world.qual_named(&qualifiers[0].name.name, qualifiers[0].name.span).is_some_and(|q| {
                                        q.generics.len() == 1
                                            && matches!(&q.of, Type::Named { qualifiers, base: of } if qualifiers.is_empty() && of.args.is_empty() && of.name.name == q.generics[0].name)
                                    });
                                if generic && type_args.is_empty() {
                                    type_args.push(Type::Named { qualifiers: Vec::new(), base: base.clone() });
                                }
                            }
                        }
                        Some(other) => {
                            self.error(span, messages::comptime_arm_no_constructor(&other));
                        }
                        None => {
                            self.error(span, messages::comptime_fields_not_a_binder(&b));
                        }
                    }
                }
            }
        }
        // [comptime-is-splice] `v is [field.type]` tests what the type says:
        // its qualifiers, then its base, as an arm's `is` check is written.
        if let Expr::Is { check, .. } = expr {
            if let Some(b) = check.first().and_then(|r| r.name.name.strip_suffix(".type")).map(str::to_string) {
                let span = check[0].span;
                match self.binding(&b).map(|bd| bd.ty.clone()) {
                    Some(ty) => match arm_check(&ty) {
                        Some(refs) => {
                            let rest: Vec<TypeRef> = check.drain(1..).collect();
                            *check = refs.into_iter().map(|mut r| {
                                r.span = span;
                                r
                            }).chain(rest).collect();
                        }
                        None => self.error(span, messages::comptime_is_splice_untestable_type(&b, &ty)),
                    },
                    None => self.error(span, messages::comptime_fields_not_a_binder(&b)),
                }
            }
        }
        // [comptime-tuple] `t.[index]` is the element at that position, the
        // tuple-index expression `t.1` as if written; its base is walked next.
        if let Expr::Field { base, field, span, .. } = expr {
            let at = field
                .name
                .strip_prefix('[')
                .and_then(|s| s.strip_suffix(']'))
                .and_then(|b| self.binding(b))
                .filter(|bd| bd.tuple)
                .map(|bd| bd.index);
            if let Some(index) = at {
                let span = *span;
                let base = std::mem::replace(&mut **base, Expr::Placeholder { span });
                *expr = Expr::TupleIndex { base: Box::new(base), index, span };
                return;
            }
        }
        match expr {
            // `v.[field]` → `v.field`; `field.name` / `field.index` /
            // `field.first` / `field.last`; `T.name`.
            Expr::Field { base, field, span, .. } => {
                if let Some(b) = field.name.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
                    match self.binding(b) {
                        Some(bd) if !bd.is_arm => {
                            field.name = bd.name.clone();
                        }
                        Some(_) => {
                            let span = *span;
                            self.error(span, messages::comptime_access_arm_binder(&b));
                        }
                        None => {
                            let span = *span;
                            self.error(span, messages::comptime_access_not_a_binder(&b, ""));
                        }
                    }
                    return;
                }
                let Expr::Ident(root) = &**base else { return };
                let span = *span;
                // [test-kind] `test.name` and `test.id`, as literals.
                if let Some(t) = self.test.clone() {
                    if root.name == t.binder {
                        match field.name.as_str() {
                            "name" => *expr = self.str_lit(&t.name, span),
                            "id" => *expr = self.str_lit(&t.id, span),
                            other => self.error(span, messages::comptime_fields_unknown_property(&other)),
                        }
                        return;
                    }
                }
                if let Some(bd) = self.binding(&root.name).cloned() {
                    // [comptime-tuple] An `Index` has no name, docs, default or value.
                    if bd.tuple && matches!(field.name.as_str(), "name" | "docs" | "default" | "value" | "kind") {
                        self.error(span, messages::comptime_tuple_unknown_property(&field.name));
                        return;
                    }
                    match field.name.as_str() {
                        "name" => *expr = self.str_lit(&bd.name, span),
                        "index" => {
                            *expr = Expr::Int {
                                value: bd.index as i64,
                                long: false,
                                spelling: None,
                                span,
                            }
                        }
                        "first" => *expr = Expr::Bool { value: bd.first, span },
                        // [comptime-union-identity] A constant of the arm's
                        // type: alike for one arm however its union is spelled.
                        "tag" if bd.is_arm => *expr = self.str_lit(&self.world.arm_tag(&bd.ty), span),
                        "type_hash" if bd.is_arm => {
                            *expr = Expr::Int {
                                value: arm_type_hash(&self.world.arm_identity(&bd.ty)),
                                long: true,
                                spelling: None,
                                span,
                            }
                        }
                        // [comptime-literals] The member itself, as a literal.
                        "value" => match &bd.literal {
                            Some(salvo_syntax::ast::TypeLit::Str(s)) => *expr = self.str_lit(s, span),
                            Some(salvo_syntax::ast::TypeLit::Int(v)) => *expr = Expr::Int { value: *v, long: false, span, spelling: None },
                            Some(salvo_syntax::ast::TypeLit::Long(v)) => *expr = Expr::Int { value: *v, long: true, span, spelling: None },
                            Some(salvo_syntax::ast::TypeLit::Bool(v)) => *expr = Expr::Bool { value: *v, span },
                            None => self.error(span, messages::comptime_literals_value_outside_literals(&root.name)),
                        },
                        "last" => *expr = Expr::Bool { value: bd.last, span },
                        // [comptime-docs] The element's doc comment, as a
                        // `Str` literal, or `None`.
                        "docs" => {
                            *expr = match &bd.docs {
                                Some(text) => self.str_lit(text, span),
                                None => Expr::Ident(Ident { name: "None".to_string(), span }),
                            };
                        }
                        // [comptime-default] The field's declared default,
                        // evaluated where the struct is declared; `None`
                        // where it declares none, so a copy can pass it to a
                        // `T?` either way.
                        "default" if bd.is_arm => {
                            self.error(span, messages::comptime_default_arm_default(&root.name));
                        }
                        "default" => {
                            *expr = match bd.default_of.clone() {
                                Some(owner) => Expr::FieldDefault {
                                    owner: self.splice(owner),
                                    field: Ident { name: bd.name.clone(), span },
                                    ty: self.splice(bd.ty.clone()),
                                    span,
                                },
                                None => Expr::Ident(Ident { name: "None".to_string(), span }),
                            };
                        }
                        other => {
                            self.error(span, messages::comptime_fields_unknown_property(&other));
                        }
                    }
                    return;
                }
                if let Some((param, target)) = &self.bound {
                    if root.name == *param && target.kind == CompKind::Tuple && matches!(field.name.as_str(), "name" | "docs") {
                        // [comptime-tuple] A tuple has neither.
                        let name = field.name.clone();
                        self.error(span, messages::comptime_eval_no_property(&name, &"a `Tuple`"));
                    } else if root.name == *param && field.name == "kind" {
                        // [comptime-kind] A kind is tested in a head, never read.
                        let name = param.clone();
                        self.error(span, messages::comptime_kind_kind_as_value(&name));
                    } else if root.name == *param && field.name == "name" && target.anonymous() {
                        // [comptime-union-anonymous] `None` for a union written out.
                        *expr = Expr::Ident(Ident { name: "None".to_string(), span });
                    } else if root.name == *param && field.name == "name" {
                        let name = self.world.shown_name(&target.name, target.at());
                        *expr = self.str_lit(&name, span);
                    } else if root.name == *param && field.name == "docs" {
                        // [comptime-docs] The stamped type's doc comment.
                        let docs = self.world.docs_of(&target.ty);
                        *expr = match docs {
                            Some(text) => self.str_lit(&text, span),
                            None => Expr::Ident(Ident { name: "None".to_string(), span }),
                        };
                    }
                    return;
                }
                if root.name.starts_with(|c: char| c.is_uppercase())
                    && self.world.declares_type(&root.name, root.span)
                {
                    if field.name == "name" {
                        let name = root.name.clone();
                        *expr = self.str_lit(&name, span);
                    } else if field.name == "docs" {
                        // [comptime-docs] `Reading.docs`: a named root's.
                        let docs = self.world.docs_of(&World::simple_named(&root.name, root.span));
                        *expr = match docs {
                            Some(text) => self.str_lit(&text, span),
                            None => Expr::Ident(Ident { name: "None".to_string(), span }),
                        };
                    }
                }
            }
            // [comptime-inline] A struct literal's `inline for` entries unroll
            // before the walk sees the literal's fields.
            Expr::StructLit { fields, .. } => {
                if fields.iter().any(|f| matches!(f.kind, StructLitFieldKind::InlineFor { .. })) {
                    self.expand_struct_lit_entries(fields);
                }
            }
            // An interpolation of a literal folds into text, so a substituted
            // `${field.name}` reads as the name itself.
            Expr::Str { parts, .. } => {
                let mut folded: Vec<StrExprPart> = Vec::with_capacity(parts.len());
                for part in parts.drain(..) {
                    match part {
                        StrExprPart::Interp(mut inner) => {
                            visit_mut::walk_expr(self, &mut inner);
                            match *inner {
                                Expr::Str { parts: ref ps, .. } if ps.iter().all(|p| matches!(p, StrExprPart::Text { .. })) => {
                                    for p in ps {
                                        push_part(&mut folded, p.clone());
                                    }
                                }
                                // [comptime-qualifier] A constant binder's
                                // `Int` or `Char` reads as its text, as it
                                // would at run time.
                                Expr::Int { value, long: false, .. } => push_text(&mut folded, &value.to_string()),
                                Expr::Char { value, .. } => push_text(&mut folded, &value.to_string()),
                                other => folded.push(StrExprPart::Interp(Box::new(other))),
                            }
                        }
                        text @ StrExprPart::Text { .. } => push_part(&mut folded, text),
                    }
                }
                *parts = folded;
            }
            _ => {}
        }
    }

    fn visit_block(&mut self, block: &mut Block) {
        // A nested block (an `if` body, a `when` arm) may hold comptime
        // statements of its own; the walk visits the ordinary ones next.
        if block.stmts.iter().any(|s| matches!(s, Stmt::Comp(_))) {
            self.expand_comp_stmts(block, false);
        }
    }

    fn visit_stmt(&mut self, stmt: &mut Stmt) {
        // [comptime-call] `let x: [index.type] = t.[index]`: the local's type,
        // as this copy expands it, for a comptime call passed `x`.
        // [let-in-roots] One naming only roots writes no type to stamp at.
        if let Stmt::Let { pattern: Pattern::Ident(id), ty: Some(ty), .. } = stmt {
            if salvo_syntax::roots::is_roots_only(ty) {
                return;
            }
            let name = id.name.clone();
            let mut expanded = ty.clone();
            visit_mut::walk_type(self, &mut expanded);
            self.typed_locals.push((name, expanded));
        }
    }

    fn visit_struct_lit_field(&mut self, field: &mut StructLitField) {
        if let StructLitFieldKind::Named { name, .. } = &mut field.kind {
            if let Some(b) = name.name.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
                match self.binding(b) {
                    Some(bd) if !bd.is_arm && !bd.tuple => name.name = bd.name.clone(),
                    _ => {
                        let span = name.span;
                        self.error(span, messages::comptime_access_not_a_field_binder(&b));
                    }
                }
            }
        }
    }

}

/// [test-kind] A `[for …] { arg, … }` head in a call's argument list, as the
/// parser carries it: a struct literal of one `InlineFor` whose entries are
/// named `_arg`.
fn is_arg_head(e: &Expr) -> bool {
    matches!(e, Expr::StructLit { ty: None, fields, .. }
        if fields.len() == 1
            && matches!(&fields[0].kind, StructLitFieldKind::InlineFor { entries, .. }
                if !entries.is_empty() && entries.iter().all(|f| matches!(&f.kind, StructLitFieldKind::Named { name, .. } if name.name == "_arg"))))
}

impl Expander<'_> {
    /// [comptime-call] The template reference a call's callee spells, when it
    /// is a comptime call: the parser's `[to_json@demo()]` → `to_json@demo`
    /// (for `[to_json@demo(…)]`), `[to_json()]` → `to_json`.
    fn comptime_call_name(&self, callee: &str) -> Option<String> {
        Some(callee.strip_prefix('[')?.strip_suffix("()]")?.to_string())
    }

    /// [comptime-access] A splice call's bracketed name, `[f](…)`, when it is
    /// neither a binder nor a test's generated name (the error, with the
    /// comptime call's spelling as a hint).
    fn unknown_splice_callee(&self, callee: &str) -> Option<String> {
        let inner = callee.strip_prefix('[')?.strip_suffix(']')?;
        if inner.ends_with("()") || self.binding(inner).is_some() {
            return None;
        }
        if let Some(t) = &self.test {
            if inner == format!("{}.body", t.binder) || inner == format!("{}.config", t.binder) {
                return None;
            }
        }
        Some(inner.to_string())
    }

    /// [comptime-call] What the expansion knows of a comptime call's
    /// argument's type: a binder's read (`t.[field]`, `t.[index]`, and
    /// through a chain `a.[b].[c]`, the last binder's), a parameter of the
    /// comptime fn, or a local declared with its type — and inside a `[when
    /// value]` arm, the value the arm narrows, at the arm's type.
    fn call_arg_type(&self, arg: &Expr) -> Option<Type> {
        if let Some(key) = subject_key(arg) {
            if let Some((_, ty)) = self.narrowed.iter().rev().find(|(k, _)| *k == key) {
                return Some(ty.clone());
            }
        }
        match arg {
            Expr::Field { field, .. } => {
                let b = field.name.strip_prefix('[')?.strip_suffix(']')?;
                self.binding(b).filter(|bd| !bd.is_arm && bd.slot.is_none()).map(|bd| bd.ty.clone())
            }
            Expr::Ident(id) => self
                .typed_locals
                .iter()
                .rev()
                .find(|(n, _)| *n == id.name)
                .map(|(_, t)| t.clone())
                .or_else(|| self.value_params.iter().find(|(n, _)| *n == id.name).map(|(_, t)| t.clone()))
                .or_else(|| self.params.iter().find(|p| !p.implicit && p.name.name == id.name).map(|p| p.ty.clone())),
            _ => None,
        }
    }

    /// [comptime-call] `[call(args)]`: stamps the named template at the first
    /// argument's type as a hidden fn of the file being expanded — once per
    /// (template, type), named before its body is expanded so a type that
    /// reaches itself calls the fn being stamped — and returns its name.
    /// Errors land where this expansion's land (the outer stamp's site); a
    /// nested stamp's carry the note naming its own template's line.
    fn comptime_call(&mut self, call: &str, from: Span, args: &[Expr], span: Span) -> Option<String> {
        let (name, sel): (&str, Option<Vec<&str>>) = match call.split_once('@') {
            Some((n, m)) => (n, Some(m.split('.').collect())),
            None => (call, None),
        };
        if !self.world.has_template(name, sel.as_deref(), from) {
            let unseen = self.world.unseen_from(&[name], Some(from));
            self.error(span, messages::comptime_call_names_nothing(call, name, &unseen));
            return None;
        }
        let Some(arg) = args.first() else {
            self.error(span, messages::comptime_call_no_argument(call));
            return None;
        };
        let Some(ty) = self.call_arg_type(arg) else {
            self.error(span, messages::comptime_call_unknown_type(call));
            return None;
        };
        let generics = self.generics();
        let mut named = Vec::new();
        collect_type_names(&ty, &mut named);
        if let Some(g) = named.iter().find(|n| generics.contains(&n.name)) {
            let g = g.name.clone();
            self.error(span, messages::comptime_call_generic_type(call, name, &ty, &g));
            return None;
        }
        let kind = self.world.classify(&ty, &generics, 0);
        let target = match kind {
            TypeKindWord::Struct | TypeKindWord::Union | TypeKindWord::Tuple => self
                .world
                .message_arms(&ty)
                .map(|_| Target { name: ty.to_string(), kind: CompKind::Union, ty: ty.clone(), generics: Vec::new(), canbe: Vec::new() })
                .or_else(|| self.world.target_of_type(&ty)),
            _ => None,
        };
        let Some(mut target) = target else {
            self.error(span, messages::comptime_call_not_stampable(call, name, &ty, kind.word()));
            return None;
        };
        // [comptime-generic] A generic struct is stamped at an instance (its
        // arguments written), as a written declaration at `Wrapper<Int>` is;
        // a generic `type` has no instance its arms are read at.
        if !target.generics.is_empty() {
            let instance = matches!(&ty, Type::Named { base, .. } if target.kind == CompKind::Struct && base.args.len() == target.generics.len());
            if !instance {
                let g = target.generics[0].clone();
                self.error(span, messages::comptime_call_generic_type(call, name, &ty, &g));
                return None;
            }
            target.ty = ty.clone();
            target.generics.clear();
        }
        let (template, _, tfile) = match self.world.pick_call(call, name, sel.as_deref(), target.kind, from) {
            Ok(t) => t,
            Err(m) => {
                let m = m.unwrap_or_else(|| messages::comptime_call_no_template(call, name, &ty, target.kind.word()));
                self.error(span, m);
                return None;
            }
        };
        let key = (tfile.unwrap_or(usize::MAX), template.name.span.start, ty.to_string(), ty.span().file);
        let memo = self.world.hidden.borrow().memo.get(&key).cloned();
        match memo {
            Some(Ok(hidden)) => return Some(hidden),
            Some(Err(errs)) => {
                self.errors.extend(errs);
                return None;
            }
            None => {}
        }
        // A name no declaration writes (the compiler's `__salvo_` names), so
        // it joins no overload set, and unique in the file.
        let hidden = {
            let mut h = self.world.hidden.borrow_mut();
            let own = self.world.own.borrow().0.join("_");
            let hidden = salvo_syntax::generated_name(&format!("__salvo_comptime_{own}_{name}_{}", h.memo.len()));
            h.memo.insert(key.clone(), Ok(hidden.clone()));
            hidden
        };
        // The declaration a `fn <hidden>(…) by name@sel` would be, at the
        // outer stamp's site: its signature is the template's, instantiated
        // [`Declared::Hidden`].
        let site = self.site;
        let at = |n: &str| Ident { name: n.to_string(), span: site };
        let by = ByRef {
            path: vec![at(name)],
            at: sel.as_ref().map(|s| ByAt::Fn(s.iter().map(|p| at(p)).collect())),
            span: site,
        };
        let mut f = template.clone();
        f.compfn = None;
        f.intrinsic = false;
        f.body = None;
        f.exported = false;
        f.scoped_to = None;
        f.generics.clear();
        f.generic_canbe.clear();
        f.generic_not_canbe.clear();
        f.by = Some(by.clone());
        f.docs = Vec::new();
        let made = Retag::fresh(self.next_expn);
        f.name = Ident { name: hidden.clone(), span: site.in_expansion(made.expn) };
        f.span = f.name.span;
        f.stamped = Some(Stamp {
            compfn: template.name.name.clone(),
            from: by.text(),
            at_type: target.name.clone(),
            site,
            expansions: vec![ExpansionRecord { id: made.expn, parent: 0, kind: ExpansionKind::Made }],
            roots: Vec::new(),
            template_file: None,
            site_names: Vec::new(),
            scopes: Vec::new(),
        });
        let before = self.world.hidden.borrow().fns.len();
        let stamped = Stamper::new(self.world, &target, &template, &by, &mut *self.next_expn).at(tfile).stamp_into(&mut f, Declared::Hidden);
        match stamped {
            Ok(()) => {
                if let Some(s) = &mut f.stamped {
                    s.template_file = tfile;
                    s.site_names = self.world.site_names_of(tfile, &template);
                }
                self.world.hidden.borrow_mut().fns.push(f);
                Some(hidden)
            }
            Err(errs) => {
                // What the failed stamp stamped inside it may call it: it goes
                // too, and is stamped again if another call needs it.
                let mut h = self.world.hidden.borrow_mut();
                let dropped: Vec<String> = h.fns.drain(before..).map(|f| f.name.name).collect();
                h.memo.retain(|_, v| !matches!(v, Ok(n) if dropped.contains(n)));
                h.memo.insert(key, Err(errs.clone()));
                drop(h);
                self.errors.extend(errs);
                None
            }
        }
    }
}

/// [comptime-call] A `[when value]` subject or a comptime call's argument as
/// written, for matching one against the other: a name, or a binder's read
/// `base.[binder]` of one.
/// [union-derive] [pick-kept-binder] Rewrites each read of a `[when]` subject in an arm's copy to a
/// read of the arm's generated binder (its payload), and says whether there was one.
struct ReadThroughBinder {
    key: String,
    binder: Ident,
    read: bool,
}

impl MutVisitor for ReadThroughBinder {
    fn visit_expr(&mut self, expr: &mut Expr) {
        if subject_key(expr).as_deref() != Some(self.key.as_str()) {
            return;
        }
        self.read = true;
        *expr = Expr::Ident(Ident { name: self.binder.name.clone(), span: expr.span() });
    }
}

/// Whether an arm, as written, is `None`.
fn is_none_type(t: &Type) -> bool {
    matches!(t, Type::Named { qualifiers, base } if qualifiers.is_empty() && base.args.is_empty() && base.name.name == "None")
}

fn subject_key(e: &Expr) -> Option<String> {
    match e {
        Expr::Ident(id) => Some(id.name.clone()),
        Expr::Field { base, field, .. } if field.name.starts_with('[') => Some(format!("{}.{}", subject_key(base)?, field.name)),
        _ => None,
    }
}

impl Expander<'_> {
    /// [test-kind] Unrolls the heads of a call's arguments: each copy's values
    /// become arguments, in order. Commas are surface syntax only; the list is
    /// what is spliced.
    fn expand_arg_heads(&mut self, args: &mut Vec<Expr>) {
        let old = std::mem::take(args);
        for a in old {
            if is_arg_head(&a) {
                let Expr::StructLit { mut fields, .. } = a else { unreachable!() };
                self.expand_struct_lit_entries(&mut fields);
                for f in fields {
                    if let StructLitFieldKind::Named { value, .. } = f.kind {
                        args.push(value);
                    }
                }
            } else {
                args.push(a);
            }
        }
    }

    /// Struct literals need their `inline for` entries unrolled before the
    /// generic walk sees them; done in `walk_expr`'s hook order by rewriting
    /// the literal here when visited.
    fn expand_struct_lit_entries(&mut self, fields: &mut Vec<StructLitField>) {
        let entries = std::mem::take(fields);
        for entry in entries {
            match entry.kind {
                StructLitFieldKind::InlineFor { binder, seq, entries } => {
                    let Some(elements) = self.eval_seq(&seq) else { continue };
                    for b in &elements {
                        // Each entry is copied per element like a block copy.
                        let mut block = Block {
                            stmts: vec![Stmt::Expr(Expr::StructLit {
                                ty: None,
                                fields: entries.clone(),
                                span: entry.span,
                            })],
                            span: entry.span,
                            terminal: false,
                        };
                        let copy = self.copy(&block, &binder.name, b);
                        block = copy;
                        if let Some(Stmt::Expr(Expr::StructLit { fields: got, .. })) = block.stmts.into_iter().next() {
                            fields.extend(got);
                        }
                    }
                }
                other => fields.push(StructLitField {
                    kind: other,
                    span: entry.span,
                }),
            }
        }
    }
}

/// Every named type's name in `ty`, at its written span.
/// [fn-by] [comptime-generic] A signature's parameters less its implicits:
/// what a stamp matches positionally against the template's.
fn explicit_params(params: &[Param]) -> Vec<&Param> {
    params.iter().filter(|p| !p.implicit).collect()
}

fn collect_type_names(ty: &Type, out: &mut Vec<Ident>) {
    match ty {
        Type::Named { base, .. } => {
            out.push(base.name.clone());
            for a in &base.args {
                collect_type_names(a, out);
            }
        }
        Type::QualifiedGroup { base, .. } => collect_type_names(base, out),
        Type::Union { arms, .. } => arms.iter().for_each(|a| collect_type_names(a, out)),
        Type::Spread { inner, .. } | Type::Marked { inner, .. } | Type::Nullable { inner, .. } => collect_type_names(inner, out),
        Type::Array { elem, .. } => collect_type_names(elem, out),
        Type::Tuple { elems, .. } => elems.iter().for_each(|e| collect_type_names(e, out)),
        Type::Fn { params, ret, .. } => {
            params.iter().for_each(|p| collect_type_names(p, out));
            collect_type_names(ret, out);
        }
        Type::Literal { .. } | Type::QualifiedLiteral { .. } | Type::StructArm { .. } => {}
    }
}

/// [comptime-generic-fn] `ty` with each bare type parameter in `map` replaced
/// by its argument — a field type of a generic struct, at the instance a root
/// names (`default: T?` of `Arg<T>` walked as `Arg<Int>` is `Int?`). Written
/// out rather than as a visitor: a visitor walks into its own replacement,
/// which loops on `T` → `List<T>`. A replaced parameter keeps the qualifiers
/// written on it, in front of the argument's own.
fn subst_generics(ty: &Type, map: &HashMap<String, Type>) -> Type {
    match ty {
        Type::Named { qualifiers, base } => {
            if base.args.is_empty() {
                if let Some(arg) = map.get(&base.name.name) {
                    if qualifiers.is_empty() {
                        return arg.clone();
                    }
                    return match arg.clone() {
                        Type::Named { qualifiers: q2, base: b2 } => {
                            let mut all = qualifiers.clone();
                            all.extend(q2);
                            Type::Named { qualifiers: all, base: b2 }
                        }
                        other => {
                            let span = other.span();
                            Type::QualifiedGroup {
                                qualifiers: qualifiers.clone(),
                                base: Box::new(other),
                                span,
                            }
                        }
                    };
                }
            }
            let mut base = base.clone();
            base.args = base.args.iter().map(|a| subst_generics(a, map)).collect();
            Type::Named {
                qualifiers: qualifiers.clone(),
                base,
            }
        }
        Type::QualifiedGroup { qualifiers, base, span } => Type::QualifiedGroup {
            qualifiers: qualifiers.clone(),
            base: Box::new(subst_generics(base, map)),
            span: *span,
        },
        Type::Union { arms, span, qualifier } => Type::Union {
            qualifier: qualifier.clone(),
            arms: arms.iter().map(|a| subst_generics(a, map)).collect(),
            span: *span,
        },
        Type::Marked { inner, span } => Type::Marked {
            inner: Box::new(subst_generics(inner, map)),
            span: *span,
        },
        Type::Spread { inner, span } => Type::Spread {
            inner: Box::new(subst_generics(inner, map)),
            span: *span,
        },
        Type::Tuple { elems, span } => Type::Tuple {
            elems: elems.iter().map(|e| subst_generics(e, map)).collect(),
            span: *span,
        },
        Type::Array { elem, span } => Type::Array {
            elem: Box::new(subst_generics(elem, map)),
            span: *span,
        },
        Type::Nullable { inner, span } => Type::Nullable {
            inner: Box::new(subst_generics(inner, map)),
            span: *span,
        },
        Type::Fn {
            params,
            param_names,
            effects,
            deductions,
            ret,
            span,
        } => Type::Fn {
            params: params.iter().map(|p| subst_generics(p, map)).collect(),
            param_names: param_names.clone(),
            effects: effects.clone(),
            deductions: deductions.clone(),
            ret: Box::new(subst_generics(ret, map)),
            span: *span,
        },
        Type::Literal { .. } | Type::QualifiedLiteral { .. } | Type::StructArm { .. } => ty.clone(),
    }
}

/// Appends text to a string's parts, joining it to a run of text before it,
/// whose written spelling then no longer says what it holds [lit-spelling].
fn push_text(parts: &mut Vec<StrExprPart>, t: &str) {
    if let Some(StrExprPart::Text { text: last, spelling }) = parts.last_mut() {
        last.push_str(t);
        *spelling = None;
    } else {
        parts.push(StrExprPart::text(t.to_string()));
    }
}

/// [`push_text`] for a part: a run of text keeps its spelling unless it is
/// joined to the one before it.
fn push_part(parts: &mut Vec<StrExprPart>, part: StrExprPart) {
    match part {
        StrExprPart::Text { text, .. } if matches!(parts.last(), Some(StrExprPart::Text { .. })) => push_text(parts, &text),
        other => parts.push(other),
    }
}

fn literal_text(e: &Expr) -> Option<String> {
    let Expr::Str { parts, .. } = e else { return None };
    let mut out = String::new();
    for p in parts {
        match p {
            StrExprPart::Text { text: t, .. } => out.push_str(t),
            StrExprPart::Interp(inner) => out.push_str(&literal_text(inner)?),
        }
    }
    Some(out)
}

fn kind_matches(written: TypeKindWord, actual: TypeKindWord) -> bool {
    match written {
        TypeKindWord::Opaque => matches!(actual, TypeKindWord::Basic | TypeKindWord::Generic),
        w => w == actual,
    }
}

fn arm_name(arm: &Type) -> String {
    match arm {
        Type::Named { base, .. } => base.name.name.clone(),
        other => other.to_string(),
    }
}

/// [comptime-union-identity] `Arm.type_hash`: FNV-1a over an arm's identity,
/// kept non-negative so it is a plain `Long` literal on every backend.
fn arm_type_hash(text: &str) -> i64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.bytes() {
        h ^= u64::from(byte);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    (h & 0x7fff_ffff_ffff_ffff) as i64
}

/// [comptime-pattern] Whether a condition declares a pattern binder.
fn expr_binds(c: &CompExpr) -> bool {
    match c {
        CompExpr::Is { binders, .. } => binders.iter().any(|b| !b.name.starts_with(|c: char| c.is_lowercase())),
        CompExpr::Binary { op: BinaryOp::And, lhs, rhs, .. } => expr_binds(lhs) || expr_binds(rhs),
        _ => false,
    }
}

/// [comptime-eval] An ordinary expression as a compile-time one, where it
/// is one: what an interpolation in `refuse!` evaluates.
fn comp_of_expr(e: &Expr) -> Option<CompExpr> {
    Some(match e {
        Expr::Ident(id) => CompExpr::Name { id: id.clone(), args: Vec::new(), span: id.span },
        Expr::Int { value, long, span, .. } => CompExpr::Int { value: *value, long: *long, span: *span },
        Expr::Bool { value, span } => CompExpr::Bool(*value, *span),
        Expr::Char { value, span, .. } => CompExpr::Char(*value, *span),
        Expr::Field { base, field, span, .. } if !field.name.starts_with('[') => {
            CompExpr::Proj { base: Box::new(comp_of_expr(base)?), field: field.clone(), span: *span }
        }
        Expr::Call { callee, args, named, type_args, span, .. } if named.is_empty() && type_args.is_empty() => {
            let Expr::Ident(id) = &**callee else { return None };
            CompExpr::Call { callee: id.clone(), args: args.iter().map(comp_of_expr).collect::<Option<Vec<_>>>()?, span: *span }
        }
        Expr::Binary { op, lhs, rhs, span } => CompExpr::Binary { op: *op, lhs: Box::new(comp_of_expr(lhs)?), rhs: Box::new(comp_of_expr(rhs)?), span: *span },
        _ => return None,
    })
}

/// The `is` check that selects an arm: its qualifiers then its base.
fn arm_check(arm: &Type) -> Option<Vec<TypeRef>> {
    match arm {
        // [union-derive] A `?|`-marked arm is tested as the arm it marks.
        Type::Marked { inner, .. } => arm_check(inner),
        // A tag over a group (`Fail ...E`, `Bad (Str | Bool)`) names its arm by the tag.
        Type::QualifiedGroup { qualifiers, .. } if !qualifiers.is_empty() => Some(qualifiers.clone()),
        Type::Named { qualifiers, base } => {
            let mut out = qualifiers.clone();
            out.push(base.clone());
            Some(out)
        }
        // [comptime-is-splice] A literal arm tests the value: `v is "json"`.
        Type::Literal { value, span } => Some(vec![value.as_type_ref(*span)]),
        _ => None,
    }
}

/// [comptime-qualifier] The constant a written value argument holds.
fn const_arg(t: &Type) -> Option<crate::types::Const> {
    match t {
        Type::Named { qualifiers, base } if qualifiers.is_empty() && !base.binder => crate::types::Const::parse(&base.name.name),
        _ => None,
    }
}

/// [fn-dotted-head] The function a comptime fn's name names, without the
/// namespace of its head: `cmp` for `Struct.cmp`. A `by` and a comptime call
/// write the base name.
fn base_name(name: &str) -> &str {
    name.rsplit('.').next().unwrap_or(name)
}
