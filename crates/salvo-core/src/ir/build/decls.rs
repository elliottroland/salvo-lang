//! Declarations: structs, unions, interfaces (effects), impls (handlers),
//! fns and platform types (IR record §3, §6).

use std::collections::{HashMap, HashSet};

use crate::param_mode::PassMode;
use crate::source::SourceFile;
use crate::check::{Binder, Instance};
use crate::types::{is_proj_name, Ty};
use crate::types::UnionForm;
use crate::decl_id::{DeclKind, DeclPath};
use crate::DeclId;
use salvo_syntax::ast::{self, Item};

use super::{body::Lower, AModule, Ctx};
use crate::ir::*;

/// [fate-move-mode] One module's build, with what each item made: its
/// declarations' range in `module.decls` and its errors, so the builder can
/// build one item again from the flow pass's decision (the pipeline record D3.6).
pub struct ModuleBuild {
    pub module: Module,
    /// [mod-use] The module-level instances every item is built over.
    statics: Vec<(Instance, Local)>,
    static_errors: Vec<String>,
    /// By item: its index, the declarations it made, its errors.
    items: Vec<(usize, std::ops::Range<usize>, Vec<String>)>,
}

impl ModuleBuild {
    /// Every error the build reported, the module-level `use`s' first.
    pub fn errors(&self) -> Vec<String> {
        self.static_errors.iter().chain(self.items.iter().flat_map(|(_, _, e)| e)).cloned().collect()
    }

    /// [ir-analyze] The items whose build reported an error (all of them
    /// when a module-level `use` did).
    pub fn failed(&self) -> Vec<usize> {
        let all = !self.static_errors.is_empty();
        self.items.iter().filter(|(_, _, e)| all || !e.is_empty()).map(|(i, _, _)| *i).collect()
    }

    /// The item the declaration at `decl` (an index into `module.decls`) was
    /// built from.
    pub fn item_of(&self, decl: usize) -> Option<usize> {
        self.items.iter().find(|(_, r, _)| r.contains(&decl)).map(|(i, _, _)| *i)
    }

    /// [fate-move-mode] Builds the item `item_idx` again (from the decision
    /// now in `ctx`), in place.
    pub fn rebuild_item(&mut self, ctx: &Ctx<'_>, file_idx: usize, module: &AModule, item_idx: usize) {
        let Some(at) = self.items.iter().position(|(i, _, _)| *i == item_idx) else { return };
        let mut errors = Vec::new();
        let decls = build_item(ctx, file_idx, item_idx, &module.items[item_idx], &self.statics, &mut errors);
        let range = self.items[at].1.clone();
        let (old, new) = (range.len(), decls.len());
        self.module.decls.splice(range.clone(), decls);
        self.items[at] = (item_idx, range.start..range.start + new, errors);
        // A different count shifts every later item's range.
        for (_, r, _) in self.items.iter_mut().skip(at + 1) {
            *r = (r.start + new - old)..(r.end + new - old);
        }
    }
}

/// Builds one module [ir-analyze].
pub fn build_module(ctx: &Ctx<'_>, file_idx: usize, file: &SourceFile, module: &AModule) -> ModuleBuild {
    let mut out = Module {
        path: file.module.clone(),
        file_name: file.name.clone(),
        decls: Vec::new(),
        namespaces: module.namespaces.clone(),
    };
    let mut errors = Vec::new();
    // [mod-use] Module-level instances, in scope for every fn below.
    let mut statics: Vec<(Instance, Local)> = Vec::new();
    for (i, u) in module.uses.iter().enumerate() {
        let mut lower = Lower::new(ctx, file_idx, None);
        let stmts = lower.use_stmt(&u.handler, &[], u.span);
        let bound: Vec<(Instance, Local)> = lower.effect_env.clone();
        errors.extend(lower.finish());
        // The instance is one static; each face's handle [effect-handle] is
        // another, over it (`use addr` binds no handle: the one `Let` is the
        // face's). Every local the `use` bound is renamed to its static's.
        let inst_local = Local(format!("__module_use{i}_"));
        let mut own: Vec<Stmt> = Vec::new();
        let mut inst_ty = Ty::Unknown;
        let mut orig_inst: Option<Local> = None;
        let mut faces: Vec<StaticDecl> = Vec::new();
        for s in stmts {
            match s {
                Stmt::Let { id, local, ty, value } if orig_inst.is_none() => {
                    // The first binding is the instance (or, for `use addr`,
                    // the one face binding).
                    orig_inst = Some(local.clone());
                    if let Some((t, _)) = bound.iter().find(|(_, l)| *l == local) {
                        statics.push((t.clone(), inst_local.clone()));
                    }
                    inst_ty = ty.clone();
                    own.push(Stmt::Let { id, local: inst_local.clone(), ty, value });
                }
                Stmt::Let { id, local, ty, value } => {
                    // A face binding over the instance: its own static, its
                    // read of the instance renamed to the instance's static.
                    let j = faces.len();
                    let sl = Local(format!("__module_use{i}_{j}_"));
                    let rename = |e: Expr| -> Expr {
                        match e.kind {
                            ExprKind::Read { place, consume, moved } if Some(&place.root) == orig_inst.as_ref() => Expr { ty: e.ty, span: e.span, kind: ExprKind::Read { place: Place { root: inst_local.clone(), steps: place.steps }, consume, moved } },
                            ExprKind::Handle { instance } => {
                                let inner = match instance.kind {
                                    ExprKind::Read { place, consume, moved } if Some(&place.root) == orig_inst.as_ref() => Expr { ty: instance.ty, span: instance.span, kind: ExprKind::Read { place: Place { root: inst_local.clone(), steps: place.steps }, consume, moved } },
                                    other => Expr { ty: instance.ty, span: instance.span, kind: other },
                                };
                                Expr { ty: e.ty, span: e.span, kind: ExprKind::Handle { instance: Box::new(inner) } }
                            }
                            other => Expr { ty: e.ty, span: e.span, kind: other },
                        }
                    };
                    let value = rename(value);
                    if let Some((t, _)) = bound.iter().find(|(_, l)| *l == local) {
                        statics.push((t.clone(), sl.clone()));
                    }
                    faces.push(StaticDecl { id: DeclId::static_use(&file.module, &sl.0), local: sl.clone(), ty: ty.clone(), stmts: vec![Stmt::Let { id, local: sl, ty, value }], span: u.span });
                }
                other => own.push(other),
            }
        }
        out.decls.push(Decl::Static(StaticDecl { id: DeclId::static_use(&file.module, &inst_local.0), local: inst_local, ty: inst_ty, stmts: own, span: u.span }));
        out.decls.extend(faces.into_iter().map(Decl::Static));
    }
    let mut items = Vec::new();
    for (item_idx, item) in module.items.iter().enumerate() {
        let mut item_errors = Vec::new();
        let start = out.decls.len();
        out.decls.extend(build_item(ctx, file_idx, item_idx, item, &statics, &mut item_errors));
        items.push((item_idx, start..out.decls.len(), item_errors));
    }
    ModuleBuild { module: out, statics, static_errors: errors, items }
}

/// The declarations one item makes (none for most items that are not
/// declarations of code or types).
fn build_item(ctx: &Ctx<'_>, file_idx: usize, item_idx: usize, item: &Item, statics: &[(Instance, Local)], errors: &mut Vec<String>) -> Vec<Decl> {
    let mut out: Vec<Decl> = Vec::new();
    let Some(id) = ctx.item_id(file_idx, item_idx) else { return out };
    {
        match item {
            Item::Struct(s) if s.comptime => {}
            Item::Struct(s) => out.push(Decl::Struct(struct_decl(ctx, file_idx, id, s, errors))),
            Item::Type(t) => {
                // [tag-unit] A payload-less tag a union declares is the empty struct
                // of its name; a tag with a payload is no declaration at run time.
                for name in ctx.symbols.unit_tags_of.get(&(t as *const ast::TypeDecl as usize)).into_iter().flatten() {
                    if let Some(s) = ctx.symbols.unit_tag_struct(name) {
                        let tag_id = DeclId::intern(DeclPath { module: ctx.program.files[file_idx].module.clone(), kind: DeclKind::Tag, path: vec![name.to_string()], sig: None, ordinal: 0 });
                        out.push(Decl::Struct(struct_decl(ctx, file_idx, tag_id, s, errors)));
                    }
                }
                if let Some(alias) = &t.alias {
                    if matches!(alias, ast::Type::Union { .. } | ast::Type::Nullable { .. } | ast::Type::Marked { .. }) {
                        out.push(Decl::Union(UnionDecl {
                            id,
                            name: t.name.name.clone(),
                            exported: t.exported,
                            type_params: type_params(&t.generics, &t.generic_canbe),
                            ty: crate::types::InstView::from_ty(ctx.written_ty(file_idx, alias)),
                            factories: ctx.checked.boundaries.get(&ctx.checked.key_at(file_idx, t.name.span)).and_then(|b| b.factories.clone()),
                            span: t.span,
                        }));
                    }
                } else if t.platform || t.intrinsic {
                    out.push(Decl::PlatformType(PlatformTypeDecl {
                        id,
                        name: t.name.name.clone(),
                        exported: t.exported,
                        type_params: type_params(&t.generics, &t.generic_canbe),
                        linear: t.linear,
                        canbe_mut: t.auto_qualifiers.iter().any(|q| q.name.name == "Mut"),
                        platform: t.platform,
                        threadsafe: t.threadsafe,
                        slots: !t.fn_slots.is_empty(),
                        iterable: t.iterable,
                        iter_elem: t
                            .obligations
                            .iter()
                            .find(|o| o.group.name.name == salvo_syntax::known::ITER_GROUP)
                            // `Iter<self, It, T>`: the element is the last argument,
                            // the type under the places it is in (`T in self`).
                            .and_then(|o| o.group.args.get(2))
                            .map(|a| ctx.written_ty(file_idx, a).strip_top_proj()),
                        span: t.span,
                    }));
                }
            }
            Item::Effect(e) if e.name.name == crate::THROW_EFFECT => {}
            Item::Effect(e) => out.push(Decl::Interface(interface_decl(ctx, file_idx, id, e))),
            Item::Handler(h) => out.push(Decl::Impl(impl_decl(ctx, file_idx, id, h, statics, errors))),
            // [option] A std function whose signature holds a nested optional (`flat`'s `T??`)
            // has no backend spelling yet; every call of it is refused where it is made
            // (`Lower::refuse_nested_instance`), so it is left out rather than refused here.
            Item::Fn(f) if ctx.program.files[file_idx].module.is_std_rooted() && !ctx.gate.nested_options && signature_nests(ctx, f) => {}
            Item::Fn(f) if f.body.is_some() || f.platform || f.intrinsic => {
                let key = id;
                let kind = if f.intrinsic {
                    FnKind::Intrinsic
                } else if f.platform {
                    FnKind::Platform
                } else {
                    FnKind::Plain
                };
                out.push(Decl::Fn(fn_decl(ctx, file_idx, id, Some(key), f, kind, None, statics, errors)));
            }
            Item::Fn(_) => {}
            Item::Qualifier(q) => {
                for (i, f) in q.qualifies.iter().enumerate() {
                    if f.body.is_none() {
                        continue;
                    }
                    let Some(qid) = ctx.resolution.decls.member(file_idx, item_idx, i + 1) else { continue };
                    out.push(Decl::Fn(fn_decl(ctx, file_idx, qid, None, f, FnKind::Qualifies, Some(q), statics, errors)));
                }
            }
            Item::Import(_) | Item::Fns(_) | Item::Refn(_) | Item::Test(_) => {}
            // [mod-namespace] Flattened away before the IR is built.
            Item::Namespace(_) => {}
            // [effect-alias] Expanded away before the IR is built.
            Item::EffectAlias(_) => {}
            // [call-over] Expanded where a clause names it, by the checker.
            Item::OverParts(_) => {}
        }
    }
    out
}

fn type_params(generics: &[ast::Ident], canbe: &[(ast::Ident, ast::TypeRef)]) -> Vec<TypeParam> {
    generics
        .iter()
        .map(|g| TypeParam {
            name: g.name.clone(),
            canbe_linear: canbe.iter().any(|(n, q)| n.name == g.name && q.name.name == "linear"),
            effect: false,
        })
        .collect()
}

/// `state` says the fields are a handler's state, whose initializers are
/// applied when the handler is constructed, so a predicate-qualified one is
/// tested there [default-predicate]. A struct's own field defaults are applied
/// by each literal instead (`struct_lit`), which tests them. `scope` is what
/// an initializer may read: a handler's constructor parameters (ROADMAP §2d
/// item 9d; nothing for a struct).
fn fields(
    ctx: &Ctx<'_>,
    file_idx: usize,
    decls: &[ast::FieldDecl],
    state: bool,
    scope: &[(String, Ty)],
    bodies: bool,
    errors: &mut Vec<String>,
) -> Vec<Field> {
    decls
        .iter()
        .map(|f| {
            // [handler-state-infer] An inferred state field (`name = value`, `ty` is
            // `None`) has no written type to lower; the checker recorded the
            // inferred type keyed by the field-name span, so read it back —
            // the same channel `waitfor` uses for its inferred token type.
            let ty = match &f.ty {
                Some(t) => ctx.written_ty(file_idx, t),
                None => ctx.ty_of(file_idx, f.name.span).unwrap_or(Ty::Unknown),
            };
            // [option] A field of a nested optional has no backend spelling yet.
            if let Some(nested) = f.ty.as_ref().filter(|_| !ctx.gate.nested_options).and_then(|t| ctx.written_ty_unerased(t)).and_then(|t| ctx.nested_in(&t)) {
                let what = format!("a field of the nested optional `{nested}`");
                let span = f.ty.as_ref().map_or(f.name.span, ast::Type::span);
                errors.push(format!("{}: {}", span.start, salvo_syntax::messages::rendered(&salvo_syntax::messages::option_nested_not_yet(&what))));
            }
            // [union-wire] What decoding the field admits, from its written type (the IR's erases a subset).
            let allow = f.ty.as_ref().and_then(|t| ctx.wire_allow_of(t));
            Field {
                name: f.name.name.clone(),
                allow,
                canbe_mut: f.canbe_mut,
                // [ir-analyze] A broken declaration's defaults are not built.
                default: f.default.as_ref().filter(|_| bodies).map(|d| {
                    let mut lower = Lower::new(ctx, file_idx, None);
                    for (n, t) in scope {
                        lower.bind(n, t.clone());
                    }
                    let e = if state {
                        let what = format!("state `{}`", f.name.name);
                        let slot = f.ty.as_ref().and_then(|t| ctx.written_ty_unerased(t));
                        lower.applied_default(d, slot.as_ref(), &what, d.span(), None)
                    } else {
                        lower.expr(d)
                    };
                    errors.extend(lower.finish());
                    e
                }),
                ty,
            }
        })
        .collect()
}

fn struct_decl(ctx: &Ctx<'_>, file_idx: usize, id: DeclId, s: &ast::StructDecl, errors: &mut Vec<String>) -> StructDecl {
    let bodies = !ctx.gate.body_broken(file_idx, ctx.item_of(id));
    StructDecl {
        id,
        name: s.name.name.clone(),
        exported: s.exported,
        type_params: type_params(&s.generics, &s.generic_canbe).into_iter().map(|mut t| {
            t.effect = s.effect_generics.iter().any(|e| e.name == t.name);
            t
        }).collect(),
        roots: crate::check::struct_roots(s).iter().map(|r| r.name.clone()).collect(),
        fields: fields(ctx, file_idx, &s.fields, false, &[], bodies, errors),
        // [actor-message] A message arm owes through its fields.
        linear: s.linear || (s.message_arm.is_some() && crate::linear::message_arm_linear(&ctx.decl_env(), ctx.symbols.key_or(s, &s.name.name))),
        opaque: s.opaque,
        canbe_mut: s.auto_qualifiers.iter().any(|q| q.name.name == "Mut"),
        has_wire_form: crate::struct_has_wire_form(&ctx.decl_env(), s),
        span: s.span,
    }
}

/// [ir-union-tables] Records the unions of `t`, a type a host signature
/// names, as host-crossing (they stay positional, as the host files spell
/// them): `t` itself, and the fields of every struct it reaches, since a
/// host reads and builds those too.
fn host_crossing(ctx: &Ctx<'_>, t: &Ty, seen: &mut HashSet<String>) {
    crate::ir::unions::lent(|| super::erased::erase(t));
    let mut named: Vec<String> = Vec::new();
    structs_named(t, &mut named);
    for name in named {
        if !seen.insert(name.clone()) {
            continue;
        }
        let Some(sd) = ctx.symbols.structs.get(name.as_str()) else { continue };
        for field in &sd.fields {
            if let Some(ft) = field.ty.as_ref().and_then(|ty| ctx.written_ty_unerased(ty)) {
                host_crossing(ctx, &ft, seen);
            }
        }
    }
}

/// The struct names `t` mentions, through unions, arguments, tuples, arrays and fn types.
/// A recursive union is walked once [union-recursive].
fn structs_named(t: &Ty, out: &mut Vec<String>) {
    structs_named_in(t, out, &mut Vec::new());
}

fn structs_named_in(t: &Ty, out: &mut Vec<String>, seen: &mut Vec<Ty>) {
    if let Ty::Subset { ceiling, .. } = t.strip_quals() {
        if ceiling.info.is_recursive() {
            if seen.contains(t.strip_quals()) {
                return;
            }
            seen.push(t.strip_quals().clone());
        }
    }
    match t.union_form() {
        UnionForm::One(Ty::Named { name, args, .. }) => {
            out.push(name.clone());
            args.iter().for_each(|a| structs_named_in(a, out, seen));
        }
        UnionForm::Arms(xs) | UnionForm::One(Ty::Tuple(xs)) => xs.iter().for_each(|a| structs_named_in(a, out, seen)),
        UnionForm::One(Ty::Qualified { base, .. }) => structs_named_in(base, out, seen),
        UnionForm::One(Ty::Tagged { payload, .. }) => structs_named_in(payload, out, seen),
        UnionForm::One(Ty::Array(e)) => structs_named_in(e, out, seen),
        UnionForm::One(Ty::Fn { params, ret, .. }) => {
            params.iter().for_each(|a| structs_named_in(a, out, seen));
            structs_named_in(ret, out, seen);
        }
        _ => {}
    }
}

fn interface_decl(ctx: &Ctx<'_>, file_idx: usize, id: DeclId, e: &ast::EffectDecl) -> InterfaceDecl {
    let item = ctx.item_of(id);
    // [effect-prereq] As the checker expanded them (aliases flattened).
    let prereqs: Vec<Ty> = ctx
        .checked
        .effect_prereqs
        .get(&ctx.checked.key_at(file_idx, e.name.span))
        .map(|l| ctx.ir_tys(l))
        .unwrap_or_default();
    // [platform-handler] Some platform or intrinsic handler implements the
    // effect: its members are host code.
    let effect_key = ctx.symbols.key_or(e, &e.name.name);
    let platform_handled = ctx.symbols.handlers.values().any(|h| (h.platform || h.intrinsic) && matches!(h.of.first(), Some(ast::Type::Named { base, .. }) if ctx.checked.written_key(base) == effect_key));
    let members: Vec<Member> = e
        .fns
        .iter()
        .enumerate()
        .map(|(i, m)| {
            // [effect-prereq] A prerequisite is a handler's dependency, not
            // a member's parameter: the members carry only what is written.
            let mut params: Vec<Param> = Vec::new();
            for p in m.params.iter().filter(|p| !p.implicit) {
                params.push(Param {
                    local: param_local(&m.params, p),
                    ty: ctx.written_ty(file_idx, &p.ty),
                    mode: mode_of(ctx, ctx.checked.decls.member(file_idx, item, i + 1), &m.params, p),
                    variadic: p.variadic,
                    // [platform-check] a `Reply<T>` the host answers on.
                    check: ctx.checked.boundaries.get(&ctx.checked.key_at(file_idx, p.name.span)).and_then(|b| b.check.clone()).map(|c| c.map_wire_ty(&super::erased::erase)),
                    span: p.span,
                });
            }
            // [implicit-param] a member's implicits are trailing parameters.
            let mut implicit_params = 0;
            if let Some(imps) = ctx.checked.implicit_params.get(&ctx.checked.key_at(file_idx, m.name.span)) {
                for ip in imps {
                    params.push(Param { local: Local(ip.local.clone()), ty: ctx.ir_ty(&ip.ty), mode: PassMode::Lent, variadic: false, check: None, span: ip.span });
                    implicit_params += 1;
                }
            }
            // [platform-check] [platform-factory] the host boundary of a
            // platform-handled member: its result check, and the factories of
            // its result and reply payloads.
            let result_check = ctx.checked.boundaries.get(&ctx.checked.key_at(file_idx, m.name.span)).and_then(|b| b.check.clone()).map(|c| c.map_wire_ty(&super::erased::erase));
            let mut factories: Vec<crate::abi::Factories> = Vec::new();
            factories.extend(ctx.checked.boundaries.get(&ctx.checked.key_at(file_idx, m.name.span)).and_then(|b| b.factories.clone()));
            // [ir-union-tables] A platform-handled member's signature is a host
            // signature: its unions stay positional, as the host files spell them.
            if platform_handled {
                let mut seen = HashSet::new();
                for t in m.params.iter().filter(|p| !p.implicit).map(|p| &p.ty).chain(m.return_type.iter()) {
                    if let Some(u) = ctx.written_ty_unerased(t) {
                        host_crossing(ctx, &u, &mut seen);
                    }
                }
            }
            for p in &m.params {
                factories.extend(ctx.checked.boundaries.get(&ctx.checked.key_at(file_idx, p.name.span)).and_then(|b| b.factories.clone()));
            }
            let wire_allows: Vec<Option<crate::abi::Allow>> = m
                .params
                .iter()
                .filter(|p| !p.implicit)
                .map(|p| ctx.wire_allow_of(&p.ty))
                .collect();
            Member {
                name: m.name.name.clone(),
                wire_allows,
                emitted_name: crate::effect_member_name(e, i),
                type_params: type_params(&m.generics, &m.generic_canbe),
                params,
                implicit_params,
                ret: m.return_type.as_ref().map(|t| ctx.written_ty(file_idx, t)).unwrap_or_else(Ty::none),
                send: m.is_send,
                hands_out_places: crate::check::hands_out_places(m),
                result_check,
                factories,
                span: m.span,
            }
        })
        .collect();
    // [actor-protocol-hash] every message payload has a wire form (the types are
    // the resolved ones, so a clashing name is told from its namesakes).
    let has_wire = members.iter().filter(|m| m.send).all(|m| m.params.iter().all(|p| crate::wire_blocker(&ctx.decl_env(), p.ty.strip_quals()).is_none()));
    let protocol_hash = if e.is_actor && has_wire {
        ctx.checked.protocol_hashes.get(ctx.symbols.key_or(e, &e.name.name)).cloned()
    } else {
        None
    };
    InterfaceDecl {
        id,
        name: e.name.name.clone(),
        exported: e.exported,
        type_params: type_params(&e.generics, &[]),
        actor: e.is_actor,
        protocol_hash,
        prereqs,
        members,
        span: e.span,
    }
}

fn impl_decl(ctx: &Ctx<'_>, file_idx: usize, id: DeclId, h: &ast::HandlerDecl, statics: &[(Instance, Local)], errors: &mut Vec<String>) -> ImplDecl {
    let faces: Vec<Ty> = h.of.iter().map(|t| ctx.written_ty(file_idx, t)).collect();
    // [effect-handler-deps] [effect-prereq] As the checker expanded them:
    // aliases flattened, the faces' prerequisites added.
    let deps: Vec<Ty> = ctx
        .checked
        .handler_deps
        .get(&ctx.checked.key_at(file_idx, h.name.span))
        .map(|l| l.iter().map(|(t, _)| ctx.ir_ty(t)).collect())
        .unwrap_or_default();
    let ctor_params: Vec<Param> = h
        .params
        .iter()
        .map(|p| Param {
            local: param_local(&h.params, p),
            ty: ctx.written_ty(file_idx, &p.ty),
            mode: mode_of(ctx, Some(id), &h.params, p),
            variadic: p.variadic,
            check: None,
            span: p.span,
        })
        .collect();
    let ctor_scope: Vec<(String, Ty)> = ctor_params.iter().map(|p| (p.local.0.clone(), p.ty.clone())).collect();
    // [ir-analyze] A broken handler is built without its code.
    let bodies = !ctx.gate.body_broken(file_idx, ctx.item_of(id));
    let state = fields(ctx, file_idx, &h.state, true, &ctor_scope, bodies, errors);
    // The handler's fields are in scope inside its members.
    let self_fields: Vec<(String, Ty)> = ctor_params
        .iter()
        .map(|p| (p.local.0.clone(), p.ty.clone()))
        .chain(state.iter().map(|f| (f.name.clone(), f.ty.clone())))
        .collect();
    // [effect-instance] A member reaches dependency *i* as `__dep{i}`.
    let dep_binder = Binder::Dep(ctx.checked.key_at(file_idx, h.name.span));
    let dep_locals: Vec<(Instance, Local)> =
        deps.iter().enumerate().map(|(i, t)| (Instance { ty: t.clone(), binder: dep_binder }, Local(format!("__dep{i}_")))).collect();
    let face_decls: Vec<&ast::EffectDecl> = h
        .of
        .iter()
        .filter_map(|t| match t {
            ast::Type::Named { base, .. } => Some(base),
            // As the checker's `handler_faces` reads a face.
            ast::Type::QualifiedGroup { base, .. } => match base.as_ref() {
                ast::Type::Named { base, .. } => Some(base),
                _ => None,
            },
            _ => None,
        })
        .filter_map(|base| ctx.symbols.effects.get(ctx.checked.written_key(base)).copied())
        .collect();
    // [linear-state] The state fields that hold obligations: a member must
    // leave each whole (`ir::flow`).
    let linear_state: Vec<String> = state
        .iter()
        .filter(|f| crate::linear::ty_own_linear(&ctx.decl_env(), &std::collections::HashSet::new(), &f.ty))
        .map(|f| f.name.clone())
        .collect();
    // [decl-id] A member is its own declaration: `sub` its position plus
    // one, `init` after the fns (`DeclIndex::member`).
    let item = ctx.item_of(id);
    let member_fn = |f: &ast::FnDecl, sub: usize, errors: &mut Vec<String>| {
        let faces_n = crate::effects::handler_member_faces(&face_decls, f).len();
        let member = ctx.checked.decls.member(file_idx, item, sub).unwrap_or(id);
        let mut d = fn_decl(ctx, file_idx, member, None, f, FnKind::Member { faces: faces_n }, None, &[], errors);
        // [handler-member-ns] A flat send method one face's member is its by
        // name goes by that member's qualified name, as a method written so does.
        d.name = crate::effects::handler_method_key(&h.fns, &face_decls, f);
        // A member's tables are not keyed by its DeclId (it has no fn
        // entry): build the body with the handler's scope.
        let mut fate = FateFacts::default();
        d.body = f.body.as_ref().filter(|_| bodies).map(|b| {
            let mut lower = Lower::new(ctx, file_idx, Some(member));
            lower.fn_label = format!("{}/{}.{}", ctx.program.files[file_idx].module.slashed(), h.name.name, f.name.name);
            lower.self_fields = self_fields.clone();
            lower.effect_env = statics.to_vec();
            lower.effect_env.extend(dep_locals.clone());
            lower.in_handler = Some(h.name.name.clone());
            let mut params: Vec<Param> = Vec::new();
            for p in f.params.iter().filter(|p| !p.implicit) {
                let mode = mode_of(ctx, Some(member), &f.params, p);
                params.push(Param { local: param_local(&f.params, p), ty: ctx.written_ty(file_idx, &p.ty), mode, variadic: p.variadic, check: None, span: p.span });
            }
            for p in &params {
                lower.bind_owned(&p.local.0, p.ty.clone(), p.mode == PassMode::Moved);
            }
            if let Some(imps) = ctx.checked.implicit_params.get(&ctx.checked.key_at(file_idx, f.name.span)) {
                for ip in imps {
                    lower.bind(&ip.local, ctx.ir_ty(&ip.ty));
                }
            }
            let ret = f.return_type.as_ref().map(|t| ctx.written_ty(file_idx, t)).unwrap_or_else(Ty::none);
            let block = lower.fn_body(b, &ret);
            fate = std::mem::take(&mut lower.fate);
            errors.extend(lower.finish());
            block
        });
        fate.name_span = f.name.span;
        fate.linear_state = linear_state.clone();
        param_links(ctx, file_idx, f, &mut fate);
        fate.discharges = ctx.checked.discharges.get(&ctx.checked.key_at(file_idx, f.name.span)).cloned().unwrap_or_default();
        d.fate = fate;
        d
    };
    let init = h.init.as_ref().map(|f| member_fn(f, h.fns.len() + 1, errors));
    let members: Vec<FnDecl> = h.fns.iter().enumerate().map(|(i, f)| member_fn(f, i + 1, errors)).collect();
    let mailbox = h.mailbox.as_ref().filter(|_| bodies).map(|m| {
        let mut lower = Lower::new(ctx, file_idx, None);
        for (n, t) in &self_fields {
            lower.bind(n, t.clone());
        }
        let e = lower.expr(m);
        errors.extend(lower.finish());
        e
    });
    let parks = ctx.checked.parking_handlers.contains(ctx.symbols.key_or(h, &h.name.name));
    ImplDecl {
        dispatch: Vec::new(),
        stub: false,
        id,
        name: h.name.name.clone(),
        exported: h.exported,
        type_params: type_params(&h.generics, &[]),
        faces,
        ctor_params,
        deps,
        state,
        mailbox,
        init,
        members,
        stateful: crate::handler_is_stateful(h, parks),
        platform: h.platform,
        threadsafe: h.threadsafe,
        intrinsic: h.intrinsic,
        span: h.span,
    }
}

/// [option] Whether a signature, as written, holds a nested optional (`T??`).
pub(crate) fn signature_nests(ctx: &Ctx<'_>, f: &ast::FnDecl) -> bool {
    f.params.iter().map(|p| &p.ty).chain(f.return_type.iter()).any(|t| ctx.written_ty_unerased(t).as_ref().and_then(Ty::nested_option).is_some())
}

#[allow(clippy::too_many_arguments)]
fn fn_decl(
    ctx: &Ctx<'_>,
    file_idx: usize,
    id: DeclId,
    key: Option<DeclId>,
    f: &ast::FnDecl,
    kind: FnKind,
    qualifier: Option<&ast::QualifierDecl>,
    statics: &[(Instance, Local)],
    errors: &mut Vec<String>,
) -> FnDecl {
    let mut lower = Lower::new(ctx, file_idx, Some(id));
    lower.fn_label = crate::ir::trace::fn_label(&ctx.program.files[file_idx].module, &ctx.program.modules[file_idx].items, f);
    lower.trace_off = f.stamped.as_ref().is_some_and(|s| s.is_test_run_fn());
    lower.effect_env.extend(statics.iter().cloned());
    lower.splice = crate::origin::SpliceScopes::of(f.stamped.as_ref());
    // The tables are keyed by the fn's key; a qualifier fn has one through
    // its name span, a member none.
    let table_key = key.or_else(|| ctx.checked.fn_refs.get(&ctx.checked.key_at(file_idx, f.name.span)).copied());
    // [effect-alias] [effect-prereq] [effect-fn-deps] Effects as values:
    // leading parameters, as the checker expanded them, at the fn's name
    // (every fn has one there, a member's and a qualifier's included).
    let taken: Vec<Ty> = ctx.checked.effects_taken_by(file_idx, f).cloned().unwrap_or_default();
    let mut params: Vec<Param> = Vec::new();
    let effects: Vec<Ty> = taken
        .iter()
        .filter(|t| !matches!(t, Ty::Named { name, .. } if name == crate::THROW_EFFECT))
        .map(|t| ctx.ir_ty(t))
        .collect();
    // [union-row] [throw-row] So has a `Throw` whose row grows (`[Throw<A | ...E>]`): the generic
    // body would throw a set the caller's row does not spell.
    if let Some(open) = taken.iter().filter(|t| crate::types::is_throw_effect(t)).find_map(Ty::open_row_set) {
        let what = format!("a throw of the growing row `{open}`");
        lower.error(f.name.span, salvo_syntax::messages::union_row_grow_not_yet(&what));
    }
    let throws: Option<Ty> = table_key.and_then(|_| {
        taken.iter().find_map(|t| match t {
            Ty::Named { name, args, .. } if name == crate::THROW_EFFECT => Some(args.first().map(|t| crate::ir::build::erased::erase_message(t)).unwrap_or(Ty::Unknown)),
            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => None,
            _ => None,
        })
    });
    // Each named after its effect (`console_`), a name the compiler makes
    // [name-reserved], so no written name meets it, and away from each other.
    let mut used: Vec<String> = Vec::new();
    for t in &effects {
        let base = effect_local_name(t);
        let mut name = salvo_syntax::generated_name(&base);
        let mut n = 1;
        while used.contains(&name) {
            name = salvo_syntax::generated_name(&format!("{base}_{n}"));
            n += 1;
        }
        used.push(name.clone());
        let local = Local(name);
        // [effect-instance] Effect parameter of the fn at its name.
        lower.effect_env.push((Instance { ty: t.clone(), binder: Binder::Fn(ctx.checked.key_at(file_idx, f.name.span)) }, local.clone()));
        params.push(Param { local, ty: t.clone(), mode: PassMode::Lent, variadic: false, check: None, span: f.span });
    }
    let effect_params = params.len();
    // [fn-variadic] A tail the fn keeps is the caller's, however it is passed.
    let kept_tails: Vec<String> = f
        .params
        .iter()
        .filter(|p| p.variadic)
        .filter(|p| {
            ctx.checked
                .deductions
                .get(&crate::check::Key::name_of(id))
                .and_then(|ds| ds.iter().find(|d| d.param == p.name.name))
                .is_none_or(|d| d.kept)
        })
        .map(|p| p.name.name.clone())
        .collect();
    // [option] A signature holding a nested optional has no backend spelling yet.
    for t in f.params.iter().map(|p| &p.ty).chain(f.return_type.iter()) {
        if let Some(nested) = Some(t).filter(|_| !ctx.gate.nested_options).and_then(|t| ctx.written_ty_unerased(t)).and_then(|t| ctx.nested_in(&t)) {
            let what = format!("a signature with the nested optional `{nested}`");
            lower.error(t.span(), salvo_syntax::messages::option_nested_not_yet(&what));
        }
    }
    // [union-row] A row that grows in a generic signature (`...E | Timeout`) has members
    // only per call, and no generic body spells them yet.
    for t in f.params.iter().map(|p| &p.ty).chain(f.return_type.iter()) {
        if let Some(open) = Some(t).filter(|_| !ctx.gate.growing_rows).and_then(|t| ctx.written_ty_unerased(t)).as_ref().and_then(Ty::open_row_set) {
            let what = format!("a signature with the growing row `{open}`");
            lower.error(t.span(), salvo_syntax::messages::union_row_grow_not_yet(&what));
        }
    }
    for p in f.params.iter().filter(|p| !p.implicit) {
        let mode = mode_of(ctx, Some(id), &f.params, p);
        let ty = ctx.written_ty(file_idx, &p.ty);
        let local = param_local(&f.params, p);
        lower.bind_owned(&local.0, ty.clone(), mode == PassMode::Moved && !kept_tails.contains(&p.name.name));
        params.push(Param { local, ty, mode, variadic: p.variadic, check: None, span: p.span });
    }
    let mut implicit_params = 0;
    // [implicit-param] At the fn's name, a member's and a qualifier fn's too.
    if let Some(imps) = ctx.checked.implicit_params.get(&ctx.checked.key_at(file_idx, f.name.span)) {
        for ip in imps {
            let ty = ctx.ir_ty(&ip.ty);
            lower.bind(&ip.local, ty.clone());
            lower.implicit_locals.insert(ip.name.clone(), Local(ip.local.clone()));
            params.push(Param { local: Local(ip.local.clone()), ty, mode: PassMode::Lent, variadic: false, check: None, span: ip.span });
            implicit_params += 1;
        }
    }
    let ret = f.return_type.as_ref().map(|t| ctx.written_ty(file_idx, t)).unwrap_or_else(Ty::none);
    let mut borrows: Vec<usize> = ctx
        .checked
        .fn_lends
        .get(&ctx.checked.key_at(file_idx, f.name.span))
        .map(|ls| ls.iter().map(|i| i + effect_params).collect())
        .unwrap_or_default();
    // [proj-anywhere] The sources a written `in …` names, in the result
    // type or a result entry of the clause.
    let index_of = |n: &str| params.iter().position(|p| p.local.0 == n);
    let mut sources: Vec<String> = Vec::new();
    if let Some(rt) = &f.return_type {
        // [proj-root-slot] A type variable's own slot is no projection of
        // the result's; any other slot's roots are the parameters writing it.
        let own = salvo_syntax::roots::own_slot_quals(f);
        let mut written = Vec::new();
        proj_from(rt, &own, &mut written);
        sources = salvo_syntax::roots::root_params(f, &written);
    }
    let mut holds: Vec<(usize, usize)> = Vec::new();
    for d in f.deductions.iter().flatten() {
        let Some(srcs) = d.proj_sources() else { continue };
        match &d.target {
            ast::DeductionTarget::Result { .. } | ast::DeductionTarget::Opaque => sources.extend(srcs.iter().map(|s| s.name.clone())),
            ast::DeductionTarget::Param { name, path } if !path.is_empty() => {
                for s in srcs {
                    if let (Some(a), Some(b)) = (index_of(&name.name), index_of(&s.name)) {
                        holds.push((a, b));
                    }
                }
            }
            _ => {}
        }
    }
    for s in sources {
        if let Some(i) = index_of(&s) {
            if !borrows.contains(&i) {
                borrows.push(i);
            }
        }
    }
    // [ir-union-tables] A union in a host signature stays positional: the
    // hand-written host files spell it.
    if f.platform || f.intrinsic {
        let mut seen = HashSet::new();
        for t in f.params.iter().map(|p| &p.ty).chain(f.return_type.iter()) {
            if let Some(u) = ctx.written_ty_unerased(t) {
                host_crossing(ctx, &u, &mut seen);
            }
        }
    }
    let body = if matches!(kind, FnKind::Member { .. }) {
        None // filled by the caller with the handler's scope
    } else if ctx.gate.body_broken(file_idx, ctx.item_of(id)) {
        None // [ir-analyze] a broken declaration's interface only
    } else {
        f.body.as_ref().map(|b| {
            let body = lower.fn_body(b, &ret);
            // [test-body-throw] A test body that throws more than `Failure` is run as a `try`.
            match ctx.checked.test_escapes.get(&ctx.checked.key_at(file_idx, f.name.span)) {
                Some(escape) => lower.test_escape(body, escape, b.span),
                None => body,
            }
        })
    };
    let mut fate = std::mem::take(&mut lower.fate);
    fate.name_span = f.name.span;
    param_links(ctx, file_idx, f, &mut fate);
    fate.kept_tails = kept_tails;
    fate.discharges = ctx.checked.discharges.get(&ctx.checked.key_at(file_idx, f.name.span)).cloned().unwrap_or_default();
    errors.extend(lower.finish());
    FnDecl {
        id,
        name: f.name.name.clone(),
        exported: f.exported,
        kind,
        send: f.is_send,
        type_params: {
            // A qualifier's fns are generic in the qualifier's parameters too.
            let mut tps = qualifier.map(|q| type_params(&q.generics, &q.generic_canbe)).unwrap_or_default();
            tps.extend(type_params(&f.generics, &f.generic_canbe).into_iter().map(|mut t| {
                t.effect = f.effect_generics.iter().any(|e| e.name == t.name);
                t
            }));
            tps
        },
        params,
        effect_params,
        implicit_params,
        ret,
        borrows,
        holds,
        // [iter-hands-out] The written parameter, past the effect pack.
        hands_out_places: crate::check::hands_out_places(f).map(|i| i + effect_params),
        throws,
        result_check: if f.platform { ctx.checked.boundaries.get(&ctx.checked.key_at(file_idx, f.name.span)).and_then(|b| b.check.clone()).map(|c| c.map_wire_ty(&super::erased::erase)) } else { None },
        factories: if f.platform { ctx.checked.boundaries.get(&ctx.checked.key_at(file_idx, f.name.span)).and_then(|b| b.factories.clone()) } else { None },
        body,
        span: f.span,
        fate,
        writes: Vec::new(),
    }
}


/// [proj-anchor] The checker's links of `f`'s anchored parameters, by local.
fn param_links(ctx: &Ctx, file_idx: usize, f: &ast::FnDecl, fate: &mut FateFacts) {
    // [union-arm-reading] A parameter of one arm held as its union owes that arm alone.
    for p in f.params.iter().filter(|p| !p.implicit) {
        if let Some(arm) = ctx.checked.written_types.get(&crate::check::written_type_key(&p.ty)).and_then(|t| t.strip_quals().tagged_arm()) {
            fate.held_params.insert(param_local(&f.params, p).0, arm);
        }
    }
    for p in f.params.iter().filter(|p| !p.implicit) {
        if let Some((_, links)) = ctx.bind_links(file_idx, p.name.span) {
            if !links.is_empty() {
                fate.params.insert(param_local(&f.params, p).0, links);
            }
        }
    }
}

pub(crate) fn _unused(_: &HashMap<String, Ty>) {}

/// The names every `in …` in a written type borrows from.
fn proj_from(t: &ast::Type, own: &[salvo_syntax::span::Span], out: &mut Vec<ast::Ident>) {
    let in_ref = |r: &ast::TypeRef, out: &mut Vec<ast::Ident>| {
        if is_proj_name(&r.name.name) && !own.contains(&r.span) {
            out.extend(r.from.iter().cloned());
        }
        for a in &r.args {
            proj_from(a, own, out);
        }
    };
    match t {
        ast::Type::Named { qualifiers, base } => {
            qualifiers.iter().for_each(|q| in_ref(q, out));
            in_ref(base, out);
        }
        ast::Type::QualifiedGroup { qualifiers, base, .. } => {
            qualifiers.iter().for_each(|q| in_ref(q, out));
            proj_from(base, own, out);
        }
        ast::Type::Union { arms, .. } | ast::Type::Tuple { elems: arms, .. } => arms.iter().for_each(|a| proj_from(a, own, out)),
        ast::Type::Array { elem, .. } | ast::Type::Nullable { inner: elem, .. } | ast::Type::Marked { inner: elem, .. } => proj_from(elem, own, out),
        _ => {}
    }
}

/// The base of the local an effect instance parameter is named by: the
/// effect's base name in snake case (`Console` → `console`, `Random<Int>` →
/// `random`); the parameter is that with the compiler's `_` [name-reserved].
pub(crate) fn effect_local_name(t: &Ty) -> String {
    let base = match t.strip_quals() {
        Ty::Named { name, .. } => crate::typekey::plain(name).to_string(),
        other @ (Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. }) => other.to_string(),
        other => other.to_string(),
    };
    let mut out = String::new();
    for c in base.chars() {
        if c.is_uppercase() {
            if out.chars().last().is_some_and(|p| p.is_lowercase() || p.is_ascii_digit()) {
                out.push('_');
            }
            out.push(c.to_ascii_lowercase());
        } else if c.is_alphanumeric() || c == '_' {
            out.push(c);
        }
    }
    let out = out.trim_end_matches('_');
    if out.is_empty() { "effect".to_string() } else { out.to_string() }
}

/// A parameter's local: its name, or for a `_` a name of its own, by
/// position, so two of them never collide [var-discard].
pub(super) fn param_local(params: &[ast::Param], p: &ast::Param) -> Local {
    if p.name.name != salvo_syntax::DISCARD {
        return Local(p.name.name.clone());
    }
    let at = params.iter().position(|x| std::ptr::eq(x, p)).unwrap_or(0);
    Local::generated(format!("__unused{at}"))
}

/// [fn-param-mode] How the declaration `id` takes its written parameter `p`
/// (one of `params`), as the checker recorded it (`Checked::param_modes`).
fn mode_of(ctx: &Ctx<'_>, id: Option<DeclId>, params: &[ast::Param], p: &ast::Param) -> PassMode {
    let at = params.iter().position(|x| std::ptr::eq(x, p));
    let mode = id.and_then(|id| ctx.checked.param_modes_of(id)).zip(at).and_then(|(ms, i)| ms.get(i).copied());
    debug_assert!(mode.is_some(), "[fn-param-mode] no mode recorded for `{}`", p.name.name);
    mode.unwrap_or(PassMode::Lent)
}
