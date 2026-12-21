//! [ir-types] The typed form's one way into the IR (the pipeline record D3.4, option
//! (a), user decision 2026-10-30): every type the builder takes from the
//! checker — an expression's, a written one's, the types a fact carries —
//! passes erasure here, and every conversion the checker recorded becomes
//! its IR nodes here (union wrapping, optional presence, rewraps, widening).
//! Nothing else in the builder calls `erase`; it asks `Ctx` for the IR type
//! of what it read.

use std::collections::HashMap;

use crate::check::{Convert, ConvertStep};
use crate::types::{is_proj_name, Qual, Ty};
use salvo_syntax::ast;
use salvo_syntax::Span;

use super::Ctx;
use crate::ir::*;

impl<'p> Ctx<'p> {
    /// [ir-types] A type a checker fact carries, as the IR holds it.
    pub(crate) fn ir_ty(&self, ty: &Ty) -> Ty {
        erase(ty)
    }

    /// [ir-types] A list of them, in order.
    pub(crate) fn ir_tys(&self, tys: &[Ty]) -> Vec<Ty> {
        tys.iter().map(erase).collect()
    }

    /// [effect-handle] The effects of the handles a node binds or yields
    /// (`Checked::handles`).
    pub(crate) fn handles_at(&self, key: crate::check::Key) -> Vec<Ty> {
        self.checked.handles.get(&key).map(|v| self.ir_tys(v)).unwrap_or_default()
    }

    pub fn written_ty(&self, file_idx: usize, ty: &ast::Type) -> Ty {
        let _ = file_idx;
        if let Some(t) = self.checked.written_types.get(&crate::check::written_type_key(ty)) {
            return erase(t);
        }
        // A node the checker recorded no row for is one it reported as an error: unknown here.
        Ty::Unknown
    }

    /// [default-predicate] A written type as the checker lowered it, **before
    /// erasure**: its qualifiers intact, for the one place the IR acts on
    /// them, a default tested where it is applied. `None` when the checker
    /// never lowered it (then there is nothing it let through to test).
    pub fn written_ty_unerased(&self, ty: &ast::Type) -> Option<Ty> {
        self.checked.written_types.get(&crate::check::written_type_key(ty)).cloned()
    }

    /// [union-wire] What decoding a value of the written type `ty` admits beyond its codec
    /// (`abi::wire_allow`); a subset no decoder can place a check on is `Allow::Refuse`, so the
    /// decode fails closed where the checker did not refuse the position.
    pub fn wire_allow_of(&self, ty: &ast::Type) -> Option<crate::abi::Allow> {
        let t = self.written_ty_unerased(ty)?;
        crate::abi::wire_allow(&t, &mut |name, args| self.struct_fields_at(name, args)).unwrap_or(Some(crate::abi::Allow::Refuse))
    }

    /// [decl-env] The symbols and the checker's lowering of every written type.
    pub(crate) fn decl_env(&self) -> crate::wire::DeclEnv<'_, '_> {
        crate::wire::DeclEnv::new(self.symbols, &self.checked.written_types)
    }

    /// The fields of the struct `name` at `args`, typed at them: the checker's lowering of each
    /// field's written type with the struct's generics replaced.
    pub fn struct_fields_at(&self, name: &str, args: &[Ty]) -> Option<Vec<(String, Ty)>> {
        let decl = *self.symbols.structs.get(name)?;
        let subst: HashMap<String, Ty> = decl.generics.iter().map(|g| g.name.clone()).zip(args.iter().cloned()).collect();
        let env = self.decl_env();
        decl.fields.iter().filter_map(|f| f.ty.as_ref().map(|t| (f.name.name.clone(), t))).map(|(n, t)| env.lowered(t, &subst).map(|t| (n, t))).collect()
    }

    pub fn ty_of(&self, file_idx: usize, span: Span) -> Option<Ty> {
        self.checked.ty_of(file_idx, span).map(erase)
    }
}

/// [ir-union-instance] `erase`, with every union instance written as its
/// positional union: a backend that does not read instances types from it.
pub fn erase_positional(ty: &Ty) -> Ty {
    erase(ty).expand_instances()
}

/// [ir-union-tables] `erase` of a union's own view, the positional union of an instance's arms
/// or a free set's members: that union is no written set of tagged arms, so it is not noted as one.
pub fn erase_view(ty: &Ty) -> Ty {
    let before = VIEW_UNION.with(|v| v.replace(true));
    let out = erase(ty);
    VIEW_UNION.with(|v| v.set(before));
    out
}

/// [ir-types] Qualifiers are erased from every type the IR carries, except
/// `Mut`, the one a backend may represent as a different type.
pub fn erase(ty: &Ty) -> Ty {
    // Only the type `erase_view` was given is a union's own view, not what it holds.
    let is_view = VIEW_UNION.with(|v| v.replace(false));
    // [union-model] A named or a free union is the positional union of its
    // ceiling's arms (or its members) at this boundary, whatever its own arms
    // are: lowered first, since a literal arm of the ceiling collapses there.
    // [lit-subset] A set of literals is no union instance: it collapses into its bases below.
    // [union-narrow-payload] A narrowed arm payload is a claim of the checker: the run-time union is the declared one.
    if let Ty::Subset { ceiling, arms, .. } = ty {
        if !ceiling.narrowed.is_empty() {
            return erase(&Ty::subset(ceiling.plain(), arms.clone()));
        }
    }
    if matches!(ty, Ty::Subset { .. } | Ty::Free { .. }) && !ty.is_lit_set() {
        // [union-recursive] A union whose payload names it: inside its own erasure the
        // reference is the instance with its name for a view (finite), which equality and
        // hashing read as the instance whole (`Ty::is_recursive_ref`).
        let recursive = match ty {
            Ty::Subset { ceiling, .. } if !ceiling.info.is_option() && ceiling.info.is_recursive() => Some(ceiling.clone()),
            _ => None,
        };
        if let Some(c) = &recursive {
            if ERASING.with(|e| e.borrow().contains(c)) {
                let args: Vec<Ty> = crate::ir::unions::quiet(|| c.args.iter().map(erase).collect());
                return Ty::inst(c.key.clone(), args.clone(), Ty::Named { name: c.key.clone(), roots: Vec::new(), args });
            }
            ERASING.with(|e| e.borrow_mut().push(c.clone()));
        }
        crate::ir::unions::note(ty);
        // [option-arms] [option] A declaration of one value arm and a `None` arm whose payload is
        // an optional (`Good2 (Int?) | None`) is the nested optional of that payload: the arm
        // holding `None` is not the declaration's own `None`.
        if let Some(nested) = nested_none_arm(ty) {
            if recursive.is_some() {
                ERASING.with(|e| e.borrow_mut().pop());
            }
            return nested;
        }
        let out = crate::ir::unions::instance(ty, erase_view(&ty.runtime_form().into_ty()).into_union_form());
        if recursive.is_some() {
            ERASING.with(|e| e.borrow_mut().pop());
        }
        return out;
    }
    // [type-literal] literals collapse into their base first, so a union of
    // literals of one base is that base.
    if crate::literal::mentions_lit(ty) {
        let collapsed = crate::literal::collapse_ty(ty);
        return if is_view { erase_view(&collapsed) } else { erase(&collapsed) };
    }
    match ty {
        s @ Ty::Subset { .. } if s.is_lit_set() => erase(&s.view_ty()),
        Ty::Subset { .. } | Ty::Free { .. } => unreachable!("[union-model] lowered above"),
        // [ir-union-instance] Erased already.
        Ty::Inst { .. } if !ty.is_anon_set() => ty.clone(),
        // [union-tag-type] Claims live inside a tag, so a claim written over one is
        // erased there.
        Ty::Qualified { quals, base } if matches!(**base, Ty::Tagged { .. }) => erase(&(**base).clone().qualify(quals.clone())),
        Ty::Qualified { quals, base } => {
            // [type-none-unit] A *tagged* `None` (`Ok None`) is a value arm —
            // the unit — not the absent arm, so its tag survives erasure as
            // the mark of that.
            if base.is_none_ty() && !quals.is_empty() {
                return Ty::Qualified { quals: vec![Qual::plain(&quals[0].name, Vec::new())], base: Box::new(Ty::none()) };
            }
            let base = if crate::ir::unions::lends(quals) { crate::ir::unions::lent(|| erase(base)) } else { erase(base) };
            // [ir-types] Two qualifiers survive: `Mut`, which a backend may
            // represent differently, and the projection flavour [proj-type]
            // [proj-handle] — `proj` or `ref` — which a backend with
            // ownership renders as a borrow (its source list kept).
            let mut kept = Vec::new();
            if quals.iter().any(|q| q.name == "Mut") {
                kept.push(Qual::plain("Mut", Vec::new()));
            }
            if let Some(p) = quals.iter().find(|q| is_proj_name(&q.name)) {
                // [proj-root-temp] A link left empty held only temporaries.
                let links = p.links.iter().map(erase).filter(|l| !matches!(l, Ty::Link(rs) if rs.is_empty())).collect();
                kept.push(Qual { links, ..p.clone() });
            }
            base.qualify(kept)
        }
        // [tag-erasure] A tag is its payload at run time, and a payload-less
        // tag is the empty struct of its name (`Symbols::unit_tag_struct`).
        Ty::Tagged { .. } if ty.is_unit_tag() => Ty::named(ty_tag(ty)),
        Ty::Tagged { tag, payload } => {
            let inner = erase(payload);
            // [type-none-unit] A tagged `None` is the unit, not the absent
            // arm: its tag stays as the mark of that.
            if inner.strip_quals().is_none_ty() {
                return Ty::Qualified { quals: vec![Qual::plain(tag, Vec::new())], base: Box::new(Ty::none()) };
            }
            inner
        }
        // [throw-row] A `Throw`'s message is typed as a throw types it.
        Ty::Named { name, args, roots } if name == crate::THROW_EFFECT => Ty::Named { name: name.clone(), roots: roots.clone(), args: args.iter().map(erase_message).collect() },
        // [effect-var] A struct's effect argument is the pack it holds.
        Ty::Named { name, args, .. } if name == crate::types::EFFECT_ROW => {
            crate::types::effect_pack_ty(&crate::threaded_effects(args).iter().map(erase).collect::<Vec<_>>())
        }
        Ty::Named { .. } => match ty.map_named(erase) {
            // [proj-root-temp] A struct one of whose roots held only
            // temporaries is rootless.
            Ty::Named { name, roots, args } if roots.iter().any(|l| matches!(l, Ty::Link(rs) if rs.is_empty())) => Ty::Named { name, roots: Vec::new(), args },
            other => other,
        },
        // [type-union-arm-identity] Arms are positional over the runtime union:
        // two arms that erase alike (`Err Str | Other Str`) keep their tag,
        // so a rewrap or a narrowing can still tell them apart.
        // [union-model] An anonymous set is its arms, erased.
        Ty::Inst { view, .. } if ty.is_anon_set() => erase_arms(view.union_arms().unwrap_or_default(), is_view),
        Ty::Tuple(es) => Ty::Tuple(es.iter().map(erase).collect()),
        Ty::Array(e) => Ty::Array(Box::new(erase(e))),
        Ty::Fn { params, ret, contract, effects } => Ty::Fn {
            params: params.iter().map(erase).collect(),
            ret: Box::new(erase(ret)),
            contract: contract.clone(),
            effects: effects.iter().map(erase).collect(),
        },
        // A literal type is its base at run time [type-literal].
        Ty::Lit(l) => Ty::named(l.base()),
        // [proj-type] A link names its roots by place, slot or parameter; the
        // flow pass's root ids are the checker's, and nothing in the IR or a
        // backend is per binding. [proj-root-temp] A temporary's root goes:
        // the IR and the backends see a borrow of a temporary as a
        // projection of no known root.
        Ty::Link(roots) => Ty::Link(dedup_roots(
            roots
                .iter()
                .filter(|r| !crate::types::is_temp_root(r))
                .map(|r| match r {
                    // [proj-root-path] A backend's root is a variable: a
                    // path below one (`t.members`) is in the variable, the
                    // checker and the flow pass having spared what the path
                    // spares.
                    Ty::ValueRef { path, .. } => Ty::ValueRef { path: salvo_syntax::roots::root_head(path).to_string(), roots: Vec::new(), at: Vec::new() },
                    other => other.clone(),
                })
                .collect(),
        )),
        other @ (Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. }) => other.clone(),
        other => other.clone(),
    }
}

/// [option-arms] The `Option` of an erased single arm's payload when the declaration is that
/// arm and `None` and the payload is an optional itself: `Int??`, whose levels the backends keep
/// apart. `None` for any other type.
fn nested_none_arm(ty: &Ty) -> Option<Ty> {
    let Ty::Subset { ceiling, arms: outer, .. } = ty else { return None };
    if !ceiling.info.is_option() || outer.len() != 2 {
        return None;
    }
    let payload = ceiling.args.first()?;
    let Ty::Subset { ceiling: inner, arms, .. } = payload.strip_quals() else { return None };
    if !inner.info.none_arm || inner.info.arms.len() != 1 || arms.len() != 1 || !ceiling.args[0].quals().is_empty() {
        return None;
    }
    let held = crate::ir::unions::quiet(|| erase(payload));
    if !held.has_none_arm() {
        return None;
    }
    // The nested optional of the arm's payload, erased as `Int??` written out is.
    Some(erase(&Ty::optional(inner.arm_payload(0))))
}

/// [type-union-arm-identity] [tag-erasure] The arms of a union no declaration holds, erased: two arms
/// that erase alike (`Err Str | Other Str`) keep their tag, so a rewrap or a narrowing can still tell
/// them apart. `is_view` when the arms are a union's own view (not noted as a set).
fn erase_arms(arms: &[Ty], is_view: bool) -> Ty {
    let out = erase_arm_list(arms, is_view);
    Ty::anon_union(out)
}

/// [type-union-arm-identity] [tag-erasure] [`erase_arms`] as the arm list.
pub fn erase_arm_list(arms: &[Ty], is_view: bool) -> Vec<Ty> {
    // [union-tag-type] A claim written over a tag is inside it, so the
    // clash rule below sees the tag outermost.
    let arms: Vec<Ty> = arms
        .iter()
        .map(|a| match a {
            Ty::Qualified { quals, base } if matches!(**base, Ty::Tagged { .. }) => (**base).clone().qualify(quals.clone()),
            other => other.clone(),
        })
        .collect();
    let erased: Vec<Ty> = arms.iter().map(erase).collect();
    let values = arms.iter().filter(|a| !a.is_none_ty()).count();
    let out: Vec<Ty> =
        arms.iter()
            .zip(&erased)
            .map(|(orig, e)| {
                let clash = erased.iter().filter(|x| crate::types::same_repr(x, e)).count() > 1;
                match orig {
                    // [free-union] [union-wire] A whole union of one arm (`type Count = Num Int`) among
                    // other arms keeps its declaration, clash or not: it is the member's identity on
                    // the wire and in a throw, which its payload alone would not say.
                    Ty::Subset { ceiling, arms: held, .. } if values >= 2 && is_whole_one_arm(ceiling, held) => {
                        let args = crate::ir::unions::quiet(|| ceiling.args.iter().map(erase).collect());
                        e.clone().qualify(vec![Qual::plain(&ceiling.key, args)])
                    }
                    // [tag-erasure] Two arms that erase alike keep the
                    // outermost tag only, as a claim on the payload,
                    // so a `Mut` or `proj` payload stays flat
                    // inside it.
                    Ty::Tagged { tag, .. } if clash => e.clone().qualify(vec![Qual::plain(tag, Vec::new())]),
                    // [union-nominal] Two one-arm unions of one tag and payload
                    // (`Count | Other`, both `Num Int`) keep their declaration.
                    Ty::Subset { ceiling, arms: held, .. } if clash && ceiling.info.arms.len() == 1 => {
                        let tag = held.iter().next().map(|i| ceiling.info.arms[i].tag.clone()).unwrap_or_default();
                        // Marked by its tag unless an arm it clashes with has that tag too.
                        let shared = arms.iter().zip(&erased).filter(|(o, x)| crate::types::same_repr(x, e) && match o {
                            Ty::Subset { ceiling: c, arms: h, .. } if c.info.arms.len() == 1 => h.iter().next().is_some_and(|i| c.info.arms[i].tag == tag),
                            Ty::Tagged { tag: t, .. } => *t == tag,
                            _ => false,
                        }).count() > 1;
                        e.clone().qualify(vec![Qual::plain(if shared { &ceiling.key } else { &tag }, Vec::new())])
                    }
                    Ty::Qualified { quals, base } if clash && !quals.is_empty() => {
                        Ty::Qualified { quals: vec![Qual::plain(&quals[0].name, Vec::new())], base: Box::new(erase(base)) }
                    }
                    Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => e.clone(),
                    _ => e.clone(),
                }
            })
            .collect();
    // [union-set] [ir-union-tables] A union the checker built of several arms that is not
    // the view of a declared union or a free set (a thrown row of a struct and a `Str`, a
    // union holding a borrow, `ByA Idx(a.str) Int | ByB Idx(b.str) Int` whose tags stay as
    // the marks of its arms) is held in the tables as a structural set of its arms: a
    // backend's only sight of it. A declared union with those arms is still what they mean.
    if !is_view && values >= 2 && out.len() >= 2 {
        crate::ir::unions::note_tagged_set(&out);
    }
    out
}

/// [throw-row] [free-union] A thrown message of type `ty` as the IR types it: `erase`, except that a
/// whole union of one arm (`Throw<Other>`, `type Other = Num Int`) keeps its declaration's mark even
/// alone, as it has among a row's members, so a wider row it is passed on into takes it by member.
pub fn erase_message(ty: &Ty) -> Ty {
    let erased = erase(ty);
    match ty.strip_quals() {
        Ty::Subset { ceiling, arms: held, .. } if is_whole_one_arm(ceiling, held) && !ty.is_option() && erased.union_arms().is_none() => {
            let args = crate::ir::unions::quiet(|| ceiling.args.iter().map(erase).collect());
            erased.qualify(vec![Qual::plain(&ceiling.key, args)])
        }
        _ => erased,
    }
}

/// [free-union] Whether a union arm is a whole named union of one arm, not transparent.
fn is_whole_one_arm(ceiling: &crate::union_model::Ceiling, held: &crate::union_model::ArmSet) -> bool {
    ceiling.info.arms.len() == 1 && held.len() == 1 && !ceiling.info.is_option()
}

/// [tag-erasure] The written name of a payload-less tag type.
fn ty_tag(ty: &Ty) -> &str {
    match ty {
        Ty::Tagged { tag, .. } => tag,
        _ => "",
    }
}

/// [proj-root-path] A link's roots once each, as the variables they are in
/// (two paths below `t` are `t`).
fn dedup_roots(roots: Vec<Ty>) -> Vec<Ty> {
    let mut out: Vec<Ty> = Vec::new();
    for r in roots {
        if !out.iter().any(|x| crate::types::same_root(x, &r)) {
            out.push(r);
        }
    }
    out
}

/// [ir-types] [proj-root-subst] `ty` with each place a link names spelled
/// as `local` says (the IR's unique local for the source name in scope);
/// a place it does not know is left as it is.
pub fn rename_links(ty: &Ty, local: &dyn Fn(&str) -> Option<String>) -> Ty {
    let link = |l: &Ty| -> Ty {
        match l {
            Ty::Link(roots) => Ty::Link(dedup_roots(
                roots
                    .iter()
                    .map(|r| match r {
                        // [proj-root-path] A path below a variable is in the
                        // variable, for the IR and the backends: the whole
                        // of it (`""` per root), since the path's own
                        // projection is gone with the path.
                        Ty::ValueRef { path, roots, at } => {
                            let head = salvo_syntax::roots::root_head(path);
                            Ty::ValueRef { path: local(head).unwrap_or_else(|| head.to_string()), roots: roots.clone(), at: if head.len() < path.len() { vec![String::new(); at.len()] } else { at.clone() } }
                        }
                        other => other.clone(),
                    })
                    .collect(),
            )),
            other => other.clone(),
        }
    };
    let rec = |t: &Ty| rename_links(t, local);
    match ty {
        opt if opt.is_bare_option() => crate::ir::unions::map_optional(opt, rec).unwrap_or_else(|| opt.clone()),
        Ty::Subset { .. } | Ty::Free { .. } => rec(&ty.runtime_union()),
        Ty::Inst { key, args, view } => Ty::Inst { key: key.clone(), args: args.iter().map(rec).collect(), view: view.map(|v| rec(v)) },
        Ty::Qualified { quals, base } => Ty::Qualified {
            quals: quals.iter().map(|q| Qual { args: q.args.iter().map(rec).collect(), links: q.links.iter().map(link).collect(), ..q.clone() }).collect(),
            base: Box::new(rec(base)),
        },
        Ty::Named { name, roots, args } => Ty::Named { name: name.clone(), roots: roots.iter().map(link).collect(), args: args.iter().map(rec).collect() },
        Ty::Tagged { tag, payload } => Ty::Tagged { tag: tag.clone(), payload: Box::new(rec(payload)) },
        Ty::Tuple(xs) => Ty::Tuple(xs.iter().map(rec).collect()),
        Ty::Array(e) => Ty::Array(Box::new(rec(e))),
        Ty::Fn { params, ret, contract, effects } => Ty::Fn { params: params.iter().map(rec).collect(), ret: Box::new(rec(ret)), contract: contract.clone(), effects: effects.clone() },
        Ty::Link(_) => link(ty),
        Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => ty.clone(),
        Ty::FnName(_) | Ty::ValueRef { .. } | Ty::Const(_) | Ty::Lit(_) | Ty::Var(_) | Ty::Any | Ty::Never | Ty::Unknown | Ty::Trace => ty.clone(),
    }
}

/// [ir-coerce] The conversion the checker recorded at an expression,
/// applied as IR nodes around it, step by step.
///
/// [union-arm-reading] An arm reading builds its node (`UnwrapArm`, `WrapArm`); while a one-arm
/// value is its payload at run time the node converts nothing, and every decision about a read
/// looks through it (`Expr::through_arm`). The unwrap sits on the value it reads, under the
/// conversions around it (a dropped `Mut` reads the payload's), so a reader of those finds them
/// where they were.
pub fn apply_convert(c: &Convert, value: Expr, span: Span) -> Expr {
    let unwrap = |s: &&ConvertStep| matches!(s, ConvertStep::UnwrapArm { .. });
    let value = c.steps.iter().filter(unwrap).fold(value, |value, step| apply_step(step, value, span));
    c.steps.iter().filter(|s| !unwrap(s)).fold(value, |value, step| apply_step(step, value, span))
}

/// [union-arm-reading] `value`, a payload, entering the arm a value of `to` (one arm of a named
/// union) holds: a `WrapArm` where that subset is its ceiling's union at run time, `value`
/// itself where it is its payload.
pub fn wrap_arm(to: &Ty, value: Expr, span: Span) -> Expr {
    let Some(arm) = to.strip_quals().tagged_arm() else { return value };
    // A payload borrowed from where it stands is the borrowed value's own (the union is a borrow of
    // it) unless the arm holds the borrow itself (`Bad (StrOrBool in ?r)`): the union is a new value
    // then, holding the borrow.
    let holds_borrow = crate::check::arm_payload(to).is_some_and(|p| p.is_proj());
    let quals: Vec<_> = value.ty.quals().iter().filter(|q| !(holds_borrow && crate::types::is_proj_name(&q.name))).cloned().collect();
    let ty = erase(to).qualify(quals);
    let union = crate::ir::unions::arm_ref(to.strip_quals(), arm);
    Expr { ty, span, kind: ExprKind::WrapArm { value: Box::new(value), arm, union } }
}

fn apply_step(step: &ConvertStep, value: Expr, span: Span) -> Expr {
    match step {
        ConvertStep::WrapUnion { target, arm } => {
            Expr { ty: erase(target), span, kind: ExprKind::MakeUnion { arm: *arm, value: Box::new(value), union: if crate::literal::mentions_lit(target) { None } else { crate::ir::unions::arm_ref(target, *arm) } } }
        }
        // [ir-coerce] The arm map is the checker's, in runtime arms.
        ConvertStep::Rewrap { from, to, arms, inner } => {
            let inner = inner.iter().map(|r| r.as_ref().map(|r| Box::new(r.map_types(&erase)))).collect();
            Expr { ty: erase(to), span, kind: ExprKind::Rewrap { from: erase(from), value: Box::new(value), arms: arms.clone(), inner } }
        }
        ConvertStep::WrapOption { target } => {
            // The absent arm is `MakeNone`; a present value is itself, typed
            // at the optional.
            Expr { ty: erase(target), span, kind: ExprKind::Present { value: Box::new(value) } }
        }
        ConvertStep::NoneUnit => Expr { ty: Ty::none(), span, kind: ExprKind::Unit },
        // [union-arm-reading] An arm read as its payload, and a payload entering an arm's slot:
        // built where the one-arm subset is its ceiling's union at run time (`Ty::tagged_arm`),
        // nothing where it is its payload. An unwrap of a value just wrapped into the same arm
        // is that value (a narrowing binding holds the payload already).
        ConvertStep::UnwrapArm { from } => {
            let Some(arm) = from.strip_quals().tagged_arm() else { return value };
            if let ExprKind::WrapArm { arm: a, .. } = &value.kind {
                if *a == arm {
                    let ExprKind::WrapArm { value: inner, .. } = value.kind else { unreachable!("matched above") };
                    return *inner;
                }
            }
            // One level: a payload that is itself one arm held as its union is that union here,
            // read out by an unwrap of its own.
            let payload = crate::check::arm_payload(from).map(|full| match from.strip_quals() {
                Ty::Subset { ceiling, .. } if ceiling.arm_payload(arm).strip_quals().tagged_arm().is_some() => ceiling.arm_payload(arm),
                _ => full,
            });
            let ty = match payload {
                Some(payload) => erase(&payload).qualify(value.ty.quals().to_vec()),
                None => value.ty.clone(),
            };
            // A value the IR holds as the payload already (storage of the payload's type the
            // flow narrowed to the arm, `c = good(3)` into an `Int` local): read as it is.
            if crate::types::same_repr(value.ty.strip_quals(), ty.strip_quals()) && !crate::types::same_repr(value.ty.strip_quals(), erase(from).strip_quals()) {
                return value;
            }
            let union = crate::ir::unions::arm_ref(from.strip_quals(), arm);
            Expr { ty, span, kind: ExprKind::UnwrapArm { value: Box::new(value), arm, union } }
        }
        ConvertStep::WrapArm { to } => wrap_arm(to, value, span),
        // [proj-opt-slot] [ir-coerce] The pairing is the checker's, over its
        // own types (where a tag the erased ones drop still tells two arms
        // apart); the erased arms are what each side is read as.
        ConvertStep::BorrowAs { from, to, arms } => {
            let (fv, tv) = (crate::types::read_value_arms(&erase(from)), crate::types::read_value_arms(&erase(to)));
            debug_assert!(
                arms.len() == tv.len() && arms.iter().flatten().all(|i| *i < fv.len()),
                "the checker's pairing {arms:?} does not fit `{from}` -> `{to}`"
            );
            let arms = tv
                .into_iter()
                .zip(arms)
                .map(|(to, at)| {
                    let at = at.filter(|i| *i < fv.len());
                    crate::ir::BorrowArm { from: at.map(|i| fv[i].clone()), from_arm: at, to }
                })
                .collect();
            Expr { ty: erase(to), span, kind: ExprKind::BorrowAs { value: Box::new(value), arms } }
        }
        // [var-drop-assign] A plain value into `Mut` storage.
        ConvertStep::IntoMut { to } => Expr { ty: erase(to), span, kind: ExprKind::IntoMut { value: Box::new(value) } },
        // [proj-type] An owned value kept by a read-only projection slot.
        ConvertStep::Held { to, composite, lent } => Expr { ty: erase(to), span, kind: ExprKind::Held { value: Box::new(value), composite: *composite, lent: *lent } },
        // An optional drops `Mut` on its present arm [proj-opt-slot].
        ConvertStep::DropMut { from } => {
            // [union-arm-reading] Over an arm already read as its payload: the payload's `Mut` drops.
            let ty = if from.strip_quals().tagged_arm().is_some() { crate::types::drop_mut_ty(&value.ty) } else { crate::types::drop_mut_ty(&erase(from)) };
            Expr { ty, span, kind: ExprKind::DropMut { value: Box::new(value) } }
        }
        // [op-promote] A literal is retyped; anything else widened.
        ConvertStep::Promote { to } => {
            let target = erase(to);
            let span = value.span;
            match (&value.kind, target.strip_quals()) {
                (ExprKind::Int(v), Ty::Named { name, .. }) if name == "Long" => Expr { ty: target, span, kind: ExprKind::Long(*v) },
                (ExprKind::Float(v), Ty::Named { name, .. }) if name == "Double" => Expr { ty: target, span, kind: ExprKind::Double(*v) },
                (_, Ty::Named { .. }) => Expr { ty: target, span, kind: ExprKind::Widen { value: Box::new(value) } },
                _ => value,
            }
        }
    }
}

thread_local! {
    /// The next union `erase` meets is a union's own view (`erase_view`).
    static VIEW_UNION: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// [union-recursive] The recursive unions being erased.
    static ERASING: std::cell::RefCell<Vec<crate::types::Ceiling>> = const { std::cell::RefCell::new(Vec::new()) };
}
