//! Expressions (IR record §2): every construct lowered to the node set, every
//! resolution copied from the checker.

use crate::check::{Binder, Callee as CalleeKind, Constructed, EffectSlot, EffectsPassed, FnValue, ImplicitArg, Instance, Move, NarrowBy, UnionTest};
use crate::param_mode::PassMode;
use crate::types::Ty;
use crate::types::UnionForm;
use salvo_syntax::ast::{self, BinaryOp, Expr as AExpr, LambdaBody, Pattern, StrExprPart, UnaryOp};
use salvo_syntax::messages;
use salvo_syntax::Span;

use super::super::decls::param_local;
use super::Lower;
use crate::ir::build::{apply_convert, unsupported};
use crate::ir::*;

/// [op-inc-dec] The `1` a step adds or takes away, at the stepped type.
fn step_one(ty: &Ty, span: Span) -> Expr {
    let long = matches!(ty.strip_quals(), Ty::Named { name, .. } if name == "Long");
    Expr { ty: ty.clone(), span, kind: if long { ExprKind::Long(1) } else { ExprKind::Int(1) } }
}

/// [flow-use-after-move] [fate-partial-move] A projection whose move took
/// its root wholly (`Move::takes_root`, keyed by the projection — an
/// unwrap the analysis could not place, say): mark the first read of the
/// root inside the lowered expression `moved`, so the flow pass sees the
/// root consumed there. A place read already carries the flag (`read`).
fn mark_root_move(e: &AExpr, built: &mut Expr) {
    if matches!(built.through_arm().kind, ExprKind::Read { moved: true, .. }) {
        return;
    }
    let mut at = e;
    let root = loop {
        match at {
            AExpr::Ident(id) => break id.name.clone(),
            AExpr::Field { base, .. } | AExpr::TupleIndex { base, .. } | AExpr::Index { base, .. } => at = base,
            other => match other.presence_unwrapped() {
                Some(inner) => at = inner,
                None => return,
            },
        }
    };
    let mut done = false;
    crate::ir::walk::expr_mut(built, &mut |x| {
        if done {
            return;
        }
        if let ExprKind::Read { place, moved, .. } = &mut x.kind {
            let name = place.root.0.split('~').next().unwrap_or_default();
            if name == root {
                *moved = true;
                done = true;
            }
        }
    });
}

/// [fn-param-default] Every name a default expression's `Ident`s mention —
/// the earlier parameters it may read. Used to decide, once per call, which
/// filled parameters are worth binding to a local before lowering the
/// defaults after them (`args_for`): binding every parameter unconditionally
/// would wrap an ordinary call with needless `Let`s, so only a name a
/// default actually names earns one.
fn mentioned_idents(expr: &AExpr) -> std::collections::HashSet<String> {
    struct Collect {
        found: std::collections::HashSet<String>,
    }
    impl salvo_syntax::visit::Visitor for Collect {
        fn visit_expr(&mut self, expr: &AExpr) {
            if let AExpr::Ident(id) = expr {
                self.found.insert(id.name.clone());
            }
        }
    }
    let mut v = Collect { found: std::collections::HashSet::new() };
    salvo_syntax::visit::walk_expr(&mut v, expr);
    v.found
}

impl<'a, 'p> Lower<'a, 'p> {
    /// An expression, with the slot's coercion applied [ir-coerce].
    pub fn expr(&mut self, e: &AExpr) -> Expr {
        let mut raw = self.expr_raw(e);
        // [fate-poison] A mutation event the checker placed at this
        // expression (a call's `Mut` argument, an iterated subject), for the
        // flow pass.
        if let Some(events) = self.ctx.checked.fate_mutations.get(&self.key(e.span())) {
            let span = e.span();
            self.fate.mutations.insert(span, events.clone());
        }
        // [fate-held] What a holder gains where this call runs, onto the
        // locals that are the holder here.
        if let Some(gains) = self.ctx.checked.fate_gains.get(&self.key(e.span())) {
            let mut out: Vec<(String, Vec<crate::check::FlowLink>)> = Vec::new();
            for (name, links) in gains {
                let locals: Vec<String> = if name.starts_with(crate::check::USE_HOLDER) {
                    self.use_locals.get(name).cloned().unwrap_or_default()
                } else {
                    self.scopes.iter().rev().find_map(|s| s.get(name)).map(|b| vec![b.local.0.clone()]).unwrap_or_default()
                };
                out.extend(locals.into_iter().map(|l| (l, links.clone())));
            }
            if !out.is_empty() {
                self.fate.gains.insert(e.span(), out);
            }
        }
        // [fate-move-mode] A move or mutation of a derived local here (a
        // `once` call of one is the callee's), and the bindings a mutation
        // here may leave as virtual places [deduce-field].
        self.note_uses(e.span(), e.span(), false);
        if let AExpr::Call { callee, .. } = e {
            if let AExpr::Ident(id) = callee.as_ref() {
                self.note_uses(id.span, e.span(), false);
            }
        }
        if !matches!(e, AExpr::Ident(_)) && self.ctx.checked.move_at(self.key(e.span())).takes_root {
            mark_root_move(e, &mut raw);
        }
        let carries = self.narrowed_err_read(e, &raw);
        let raw = match self.ctx.checked.converts.get(&self.key(e.span())) {
            Some(c) => {
                // [union-convert] A value rebuilt as another named union is consumed.
                let mut raw = raw;
                if c.steps.iter().any(|s| matches!(s, crate::check::ConvertStep::Rewrap { from, to, .. } if crate::union_convert::rebuilds(from, to) && !crate::union_convert::payloads_free(from))) {
                    self.consume_if_owned(&mut raw);
                }
                // [union-arm-reading] A spread's operand reads its payload itself (the spread
                // and its slot record the same reading): it is applied once, under the spread.
                let under = matches!(e, AExpr::Spread { operand, .. } if self.ctx.checked.converts.get(&self.key(operand.span())).is_some_and(|c| c.steps.iter().any(|s| matches!(s, crate::check::ConvertStep::UnwrapArm { .. }))));
                if under {
                    let mut c = c.clone();
                    c.steps.retain(|s| !matches!(s, crate::check::ConvertStep::UnwrapArm { .. }));
                    apply_convert(&c, raw, e.span())
                } else {
                    apply_convert(c, raw, e.span())
                }
            }
            None => raw,
        };
        // [error-trace-store] A narrowed `Err` used whole as a `Result` is rebuilt from its payload;
        // the rebuild carries the trace of the `Result` it was cut from.
        let raw = match carries {
            Some(local) if crate::ir::trace::result_key(&raw.ty).is_some() => Expr { ty: raw.ty.clone(), span: e.span(), kind: ExprKind::CarryTrace { value: Box::new(raw), source: TraceSource::Local(local) } },
            _ => raw,
        };
        // [effect-var] A fn value the callee calls with an effect variable's
        // pack, which it does not take as it is: adapted. A lambda takes the
        // slots itself.
        if !matches!(e, AExpr::Lambda { .. } | AExpr::OverFn { .. }) {
            let key = self.key(e.span());
            if let (Some(slots), Some(at)) = (self.ctx.checked.effect_slots.get(&key).cloned(), self.ctx.checked.effect_adapted.get(&key).cloned()) {
                return self.pack_adapter(raw, &slots, &at, e.span());
            }
        }
        raw
    }

    /// [error-trace-store] The narrowing local an identifier reads whole when the checker typed it
    /// as a `Result` narrowed to its `Err` arm: the local `bind_traces` finds the narrowing by.
    fn narrowed_err_read(&self, e: &AExpr, raw: &Expr) -> Option<Local> {
        if !matches!(e, AExpr::Ident(_)) {
            return None;
        }
        let is_err = match self.ctx.checked.ty_of(self.file_idx, e.span())?.strip_quals() {
            Ty::Subset { arms, ceiling, .. } => crate::typekey::plain(&ceiling.info.key) == salvo_syntax::known::RESULT_TYPE && arms.iter().collect::<Vec<usize>>() == [1],
            _ => false,
        };
        match &raw.through_arm().kind {
            ExprKind::Read { place, .. } if is_err && place.steps.is_empty() => Some(place.root.clone()),
            _ => None,
        }
    }

    /// [effect-var] The effect parameters of a fn value called with `slots`,
    /// one per slot, named `{prefix}{i}_`: a named effect's instance, or an
    /// effect variable's pack, whose members are bound out of it by the
    /// statements returned. Also answers each effect with the local it is
    /// reached through, in the slots' order.
    fn slot_params(&mut self, slots: &[EffectSlot], prefix: &str, span: Span) -> (Vec<Param>, Vec<Stmt>, Vec<(Ty, Local)>) {
        let (mut params, mut stmts, mut bound) = (Vec::new(), Vec::new(), Vec::new());
        for (i, slot) in slots.iter().enumerate() {
            let local = Local::generated(format!("{prefix}{i}"));
            let effects: Vec<Ty> = slot.effects().iter().map(|t| self.ctx.ir_ty(t)).collect();
            if let (EffectSlot::One(_), [t]) | (EffectSlot::Pack(_), [t]) = (slot, effects.as_slice()) {
                params.push(Param { local: local.clone(), ty: t.clone(), mode: PassMode::Lent, variadic: false, check: None, span });
                bound.push((t.clone(), local));
                continue;
            }
            params.push(Param { local: local.clone(), ty: crate::types::effect_pack_ty(&effects), mode: PassMode::Lent, variadic: false, check: None, span });
            for (j, t) in effects.into_iter().enumerate() {
                let member = self.fresh("__pk");
                let id = self.id();
                let read = Expr { ty: t.clone(), span, kind: ExprKind::Read { place: Place { root: local.clone(), steps: vec![Step::Tuple(j)] }, consume: false, moved: false } };
                stmts.push(Stmt::Let { id, local: member.clone(), ty: t.clone(), value: read });
                bound.push((t, member));
            }
        }
        (params, stmts, bound)
    }

    /// [effect-var] `value` as a fn taking `slots`' effect parameters, which
    /// hands it the effects its own type performs: a lambda calling it, with
    /// the parameters a lambda at the position `at` would have. A value that
    /// is a read (or a lambda capturing nothing) is read where it is called;
    /// any other is evaluated once, first, and the adapter takes it.
    fn pack_adapter(&mut self, value: Expr, slots: &[EffectSlot], at: &Ty, span: Span) -> Expr {
        let Ty::Fn { effects, .. } = value.ty.strip_quals().clone() else {
            return value;
        };
        let Ty::Fn { params, ret, contract, .. } = self.ctx.ir_ty(at).strip_quals().clone() else {
            return value;
        };
        let own: Vec<Ty> = self.ctx.ir_tys(&crate::threaded_effects(&effects));
        let (mut ps, mut stmts, bound) = self.slot_params(slots, "__fx", span);
        let mut captures: Vec<Capture> = Vec::new();
        let mut outer: Vec<Stmt> = Vec::new();
        let value_ty = value.ty.clone();
        let target = match &value.through_arm().kind {
            ExprKind::FnValue(r @ FnRef::Decl(_)) => r.clone(),
            ExprKind::FnValue(FnRef::Local(l)) => {
                captures.push(Capture { local: l.clone(), consumed: false, mutable: false });
                FnRef::Local(l.clone())
            }
            ExprKind::Read { place, .. } if place.steps.is_empty() => {
                captures.push(Capture { local: place.root.clone(), consumed: false, mutable: false });
                FnRef::Local(place.root.clone())
            }
            ExprKind::Read { place, .. } => {
                captures.push(Capture { local: place.root.clone(), consumed: false, mutable: false });
                let l = self.fresh("__adapted");
                let id = self.id();
                stmts.push(Stmt::Let { id, local: l.clone(), ty: value_ty.clone(), value: value.clone() });
                FnRef::Local(l)
            }
            ExprKind::Lambda { captures: inner, .. } if inner.is_empty() => {
                let l = self.fresh("__adapted");
                let id = self.id();
                stmts.push(Stmt::Let { id, local: l.clone(), ty: value_ty.clone(), value: value.clone() });
                FnRef::Local(l)
            }
            _ => {
                let l = self.fresh("__adapted");
                let id = self.id();
                outer.push(Stmt::Let { id, local: l.clone(), ty: value_ty.clone(), value: value.clone() });
                captures.push(Capture { local: l.clone(), consumed: true, mutable: false });
                FnRef::Local(l)
            }
        };
        let mut args: Vec<Expr> = Vec::new();
        for t in &own {
            let Some((_, l)) = bound.iter().find(|(b, _)| b == t) else {
                self.error(span, messages::fn_effects_lower_adapter_effect(t));
                return unsupported(value_ty, span, "effect pack adapter");
            };
            args.push(Expr { ty: t.clone(), span, kind: ExprKind::Read { place: Place { root: l.clone(), steps: Vec::new() }, consume: false, moved: false } });
        }
        // A named fn with effect variables of its own takes them as packs.
        let key = self.key(span);
        let mut args = if matches!(target, FnRef::Decl(_)) { self.group_packs(args, key, span) } else { args };
        for (i, t) in params.iter().enumerate() {
            let l = Local(format!("__a{i}_"));
            let mode = match contract.as_ref().and_then(|c| c.get(i)) {
                Some(c) if !c.kept => PassMode::Moved,
                Some(c) if c.mutable => PassMode::LentMut,
                _ => PassMode::Lent,
            };
            ps.push(Param { local: l.clone(), ty: t.clone(), mode, variadic: false, check: None, span });
            args.push(Expr { ty: t.clone(), span, kind: ExprKind::Read { place: Place { root: l, steps: Vec::new() }, consume: mode == PassMode::Moved, moved: false } });
        }
        let call = Expr { ty: (*ret).clone(), span, kind: ExprKind::Call { site: self.call_site(span), target, type_args: Vec::new(), root_bindings: Vec::new(), args, moved: false } };
        let flat: Vec<Ty> = slots.iter().flat_map(|s| s.effects().to_vec()).collect();
        let ty = Ty::Fn { params, ret: ret.clone(), contract, effects: self.ctx.ir_tys(&flat) };
        let lambda = Expr { ty, span, kind: ExprKind::Lambda { params: ps, ret: *ret, body: Block { stmts, value: Some(Box::new(call)), span }, captures } };
        if outer.is_empty() {
            lambda
        } else {
            self.block_expr(outer, lambda, span)
        }
    }

    /// [effect-var] Each argument at a parameter written `eff[E]`, `E` an
    /// effect variable of `decl`: made `E`'s pack ([`Self::effect_pack_of`]).
    fn reorder_effect_handles(&mut self, decl: &ast::FnDecl, args: Vec<Expr>, span: Span) -> Vec<Expr> {
        let fixed: Vec<&ast::Param> = decl.params.iter().filter(|p| !p.implicit).collect();
        args.into_iter()
            .enumerate()
            .map(|(i, a)| match fixed.get(i) {
                Some(p) if is_effect_var_handle(&p.ty, &decl.effect_generics) => self.effect_pack_of(a, span),
                _ => a,
            })
            .collect()
    }

    /// [effect-var] A handle value as the pack of an effect variable it is
    /// bound to: its instances, in the row's canonical order
    /// (`Ty::effect_row`'s), an actor's address made its instance. A handle
    /// over plain effects already in that order is its pack as it is.
    pub(crate) fn effect_pack_of(&mut self, a: Expr, span: Span) -> Expr {
        let Some(leaves) = crate::check::handle_leaves(&a.ty) else { return a };
        if leaves.iter().any(|(path, _)| path.len() > 1) {
            return a;
        }
        let actor = |t: &Ty| matches!(t.strip_quals(), Ty::Named { name, .. } if self.ctx.symbols.effects.get(name.as_str()).is_some_and(|e| e.is_actor));
        let mut order: Vec<usize> = (0..leaves.len()).collect();
        order.sort_by_key(|&k| leaves[k].1.to_string());
        let in_order = order.iter().enumerate().all(|(n, k)| n == *k);
        if in_order && !leaves.iter().any(|(_, e)| actor(e)) {
            return a;
        }
        let single = !matches!(a.ty.strip_quals(), Ty::Tuple(_));
        let tmp = self.fresh("__handle");
        let id = self.id();
        let tty = a.ty.clone();
        let elems: Vec<Ty> = match tty.strip_quals() {
            Ty::Tuple(es) => es.clone(),
            other @ (Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. }) => vec![other.clone()],
            other => vec![other.clone()],
        };
        let members: Vec<Expr> = order
            .iter()
            .map(|&k| {
                let steps = if single { Vec::new() } else { vec![Step::Tuple(k)] };
                let read = Expr { ty: elems.get(k).cloned().unwrap_or(Ty::Unknown), span, kind: ExprKind::Read { place: Place { root: tmp.clone(), steps }, consume: false, moved: false } };
                let effect = self.ctx.ir_ty(&leaves[k].1);
                Expr { ty: effect, span, kind: ExprKind::AddrInstance { addr: Box::new(read) } }
            })
            .collect();
        let value = if single {
            members.into_iter().next().unwrap_or_else(|| unsupported(Ty::Unknown, span, "effect pack"))
        } else {
            let ty = crate::types::effect_pack_ty(&members.iter().map(|m| m.ty.clone()).collect::<Vec<_>>());
            Expr { ty, span, kind: ExprKind::Tuple(members) }
        };
        self.block_expr(vec![Stmt::Let { id, local: tmp, ty: tty, value: a }], value, span)
    }

    /// [effect-var] The leading arguments of the call at `span`: the
    /// instances, a callee's effect variable's grouped into its pack.
    fn group_packs(&mut self, reads: Vec<Expr>, key: crate::check::Key, span: Span) -> Vec<Expr> {
        let Some(packs) = self.ctx.checked.effect_packs.get(&key).cloned() else { return reads };
        let mut it = reads.into_iter();
        let mut out = Vec::new();
        for n in packs {
            let items: Vec<Expr> = it.by_ref().take(n).collect();
            if n == 1 && items.len() == 1 {
                out.extend(items);
                continue;
            }
            let ty = crate::types::effect_pack_ty(&items.iter().map(|e| e.ty.clone()).collect::<Vec<_>>());
            out.push(Expr { ty, span, kind: ExprKind::Tuple(items) });
        }
        out.extend(it);
        out
    }

    fn lit(&mut self, span: Span, kind: ExprKind) -> Expr {
        Expr { ty: self.ty_of(span), span, kind }
    }

    /// A fn or an effect's member named as a value, at `name`'s span: a closure
    /// over the instance for a member (R10 D3), else the fn the checker
    /// resolved the name to.
    fn named_value(&mut self, name: &salvo_syntax::ast::Ident, span: Span) -> Expr {
        // [effect-member-overload] An effect's member as a value (R10 D3).
        if let Some(FnValue::Member(ImplicitArg::Member { interface, index, instance, nested, want, .. })) = self.ctx.checked.fn_values.get(&self.key(name.span)).cloned() {
            return self.member_value(interface, index, &instance, &nested, &want, span);
        }
        // A fn named through a selector, as a value.
        match self.ctx.checked.fn_refs.get(&self.key(name.span)).copied() {
            Some(k) => self.fn_value(k, name.span, span),
            None => {
                self.error(span, messages::fn_value_lower_scoped_reference());
                unsupported(self.ty_of(span), span, "scoped reference")
            }
        }
    }

    fn expr_raw(&mut self, e: &AExpr) -> Expr {
        let span = e.span();
        // [call-over-cells] An `over` call is the condition chain its plan
        // expands to: a `when` of hole tests, one leaf call each.
        if let AExpr::Over { .. } = e {
            let Some(when) = self.ctx.checked.over_plans.get(&self.key(span)).and_then(|p| p.when_of(e)) else {
                self.error(span, messages::call_over_no_plan());
                return unsupported(self.ty_of(span), span, "over call");
            };
            return self.expr_raw(&when);
        }
        // [over-fn-value] `f over P` is the lambda it was checked as.
        if let AExpr::OverFn { .. } = e {
            let Some(lambda) = self.ctx.checked.over_fn_arity.get(&self.key(span)).and_then(|n| salvo_syntax::desugar::over_fn_lambda(e, *n as usize)) else {
                self.error(span, messages::call_over_no_plan());
                return unsupported(self.ty_of(span), span, "over fn value");
            };
            return self.expr_raw(&lambda);
        }
        match e {
            AExpr::Int { value, long, .. } => {
                // [type-lit-numeric] an `Int` literal the checker typed as `Long`
                // (against a `Long` operand) is a `Long` value in the IR.
                let ty = self.ty_of(span);
                let base = match ty.strip_quals() {
                    Ty::Named { name, .. } => name.as_str(),
                    Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => "",
                    _ => "",
                };
                let kind = match base {
                    _ if *long => ExprKind::Long(*value),
                    "Long" => ExprKind::Long(*value),
                    "Double" => ExprKind::Double(*value as f64),
                    "Float" => ExprKind::Float(*value as f64),
                    _ => ExprKind::Int(*value),
                };
                Expr { ty, span, kind }
            }
            AExpr::Float { value, single, .. } => {
                // [type-lit-adopt] a literal the checker typed `Float` is one.
                let ty = self.ty_of(span);
                let is_float = *single || matches!(ty.strip_quals(), Ty::Named { name, .. } if name == "Float");
                let kind = if is_float { ExprKind::Float(*value) } else { ExprKind::Double(*value) };
                Expr { ty, span, kind }
            }
            AExpr::Bool { value, .. } => self.lit(span, ExprKind::Bool(*value)),
            AExpr::Char { value, .. } => self.lit(span, ExprKind::Char(*value)),
            AExpr::Str { parts, .. } => self.string(parts, span),
            AExpr::Ident(id) => self.ident(id),
            // [tag-ir] `Json.Null`: a payload-less tag written with its union.
            AExpr::Field { base, field, .. }
                if matches!(&**base, AExpr::Ident(u) if self.lookup(&u.name).is_none())
                    && self.ctx.symbols.unit_tag_structs.contains_key(field.name.as_str())
                    && self.ctx.checked.ty_of(self.file_idx, span).is_some_and(|t| t.is_unit_tag()) =>
            {
                Expr { ty: self.ty_of(span), span, kind: ExprKind::Construct { fields: Vec::new() } }
            }
            // [fn-reach] A namespaced fn or an effect's member written in full
            // (`Idx.get`, `Net.close`) as a value: the checker recorded what it
            // names at the member's span, as it does for a selector's name.
            AExpr::Field { field, .. }
                if self.ctx.checked.fn_refs.contains_key(&self.key(field.span)) || self.ctx.checked.fn_values.contains_key(&self.key(field.span)) =>
            {
                self.named_value(field, span)
            }
            AExpr::Field { .. } | AExpr::TupleIndex { .. } | AExpr::Index { .. } => self.read(e),
            AExpr::Scoped { name, .. } => self.named_value(name, span),
            AExpr::Call { callee, type_args: _, args, named, .. } => self.call(callee, args, named, span),
            AExpr::Tuple { elems, .. } => {
                let mut es: Vec<Expr> = elems.iter().map(|x| self.expr(x)).collect();
                let mut ty = self.ty_of(span);
                if ty.is_unknown() {
                    ty = Ty::Tuple(es.iter().map(|x| x.ty.clone()).collect());
                }
                let refs: Vec<&AExpr> = elems.iter().collect();
                let mut stmts = Vec::new();
                self.hoist_past_stores(&refs, &mut es, &mut stmts);
                let tuple = Expr { ty, span, kind: ExprKind::Tuple(es) };
                if stmts.is_empty() {
                    tuple
                } else {
                    self.block_expr(stmts, tuple, span)
                }
            }
            AExpr::StructLit { ty, fields, .. } => self.struct_lit(ty.as_ref(), fields, span),
            AExpr::Unary { op: UnaryOp::Neg, operand, .. }
                if matches!(
                    self.ctx.checked.call(self.key(span)).map(|c| &c.callee),
                    Some(CalleeKind::Local { .. } | CalleeKind::Member { .. })
                ) || matches!(self.ctx.checked.call(self.key(span)).map(|c| &c.callee), Some(CalleeKind::Fn { decl, .. }) if !self.ctx.is_primitive_operator(*decl)) =>
            {
                // [op-arith] `-a` is `neg(a)` (user decision 2026-10-30): a
                // call, unless it resolved to std's intrinsic at a number,
                // which is the IR's own negation below.
                let ty = self.ty_of(span);
                match self.call_named(vec![operand.as_ref()], &[], span, ty.clone()) {
                    Some(call) => call,
                    None => {
                        self.error(span, messages::op_arith_lower_no_member(&"-", &"neg"));
                        unsupported(ty, span, "negation")
                    }
                }
            }
            AExpr::Unary { op, operand, .. } => {
                // [ir-narrow] A test under `!` proves its opposite where it
                // holds: nothing it narrows outlives the operand.
                let negated = matches!(op, UnaryOp::Not);
                self.require_unwrap(operand, "an operator operand");
                let mark = self.pending_after_test.len();
                if negated {
                    self.push_scope();
                }
                let x = self.expr(operand);
                if negated {
                    self.pop_scope();
                    self.pending_after_test.truncate(mark);
                }
                let op = match op {
                    UnaryOp::Neg => Op::Neg,
                    UnaryOp::Not => Op::Not,
                };
                Expr { ty: self.ty_of(span), span, kind: ExprKind::Op { op, args: vec![x] } }
            }
            AExpr::Binary { op, lhs, rhs, .. } => self.binary(*op, lhs, rhs, span),
            AExpr::Is { subject, binding, .. } => self.is_test(subject, binding.as_ref(), span),
            // [qual-retype] The subject's value, at the re-typed type: nothing
            // happens at run time but the `Mut` drop the checker recorded here,
            // which `expr` applies around this node [ir-coerce]. A written
            // type's conversion is the subject's, applied by `expr` before
            // this node reads as the written type; the bare form is typed as
            // its subject, and its conversion is recorded here, at its own
            // span, against the type the position expects.
            AExpr::Retype { subject, .. } => {
                let mut v = self.expr(subject);
                // [union-convert] A rebuild across two ceilings consumes its source.
                let rebuilds = |at: Span| self.ctx.checked.converts.get(&self.key(at)).is_some_and(|c| c.steps.iter().any(|s| matches!(s, crate::check::ConvertStep::Rewrap { from, to, .. } if crate::union_convert::rebuilds(from, to) && !crate::union_convert::payloads_free(from))));
                if rebuilds(span) || rebuilds(subject.span()) {
                    self.consume_if_owned(&mut v);
                }
                // [union-arm-reading] A re-typing that leaves no arm of the union (`m :: -Mut` of a
                // `Mut Str` arm is a `Str`) reads the payload.
                let subject_arm = self.ctx.checked.expr_ty.get(&self.key(subject.span())).filter(|t| t.strip_quals().tagged_arm().is_some()).cloned();
                // A slot of the arm's own union keeps the arm.
                let leaves_arm = self.ctx.checked.ty_of(self.file_idx, span).is_some_and(|t| {
                    t.strip_quals().tagged_arm().is_none() && !subject_arm.as_ref().is_some_and(|from| crate::check::slot_takes_arm(from, t))
                });
                if let (Some(from), true) = (subject_arm, leaves_arm) {
                    if !matches!(v.kind, ExprKind::UnwrapArm { .. }) && self.arm_payload_ty(subject.span()).is_some_and(|p| !crate::types::same_repr(v.ty.strip_quals(), p.strip_quals())) {
                        v = apply_convert(&crate::check::Convert { steps: vec![crate::check::ConvertStep::UnwrapArm { from: from.strip_quals().clone() }] }, v, span);
                    } else if let ExprKind::WrapArm { .. } = v.kind {
                        let ExprKind::WrapArm { value, .. } = v.kind else { unreachable!("matched above") };
                        v = *value;
                    }
                }
                let drops_mut = self.ctx.checked.converts.get(&self.key(span)).is_some_and(|c| matches!(c.steps.first(), Some(crate::check::ConvertStep::DropMut { .. })));
                if !drops_mut {
                    let target = self.ty_of(span);
                    // [union-arm-reading] A payload re-typed as the arm it was read out of is put
                    // back into it.
                    let payload = self.arm_payload_ty(subject.span()).is_some_and(|p| crate::types::same_repr(v.ty.strip_quals(), p.strip_quals()));
                    match self.ctx.checked.ty_of(self.file_idx, span).filter(|t| t.strip_quals().tagged_arm().is_some()).cloned() {
                        Some(arm) if payload && !crate::types::same_repr(v.ty.strip_quals(), target.strip_quals()) => v = crate::ir::build::erased::wrap_arm(&arm, v, span),
                        _ => v.ty = target,
                    }
                }
                v
            }
            // [when-lowered] Lowered to a `when` before checking.
            AExpr::SafeNav { .. } => unsupported(self.ty_of(span), span, "unlowered `?.`"),
            // [literal-qualified] The literal itself; the checker's conversion into the union
            // that lists it is applied around this node.
            AExpr::QualifiedLiteral { value, .. } => {
                let (ty, kind) = match value {
                    ast::TypeLit::Str(s) => (Ty::named("Str"), ExprKind::Str(s.clone())),
                    ast::TypeLit::Int(n) => (Ty::named("Int"), ExprKind::Int(*n)),
                    ast::TypeLit::Long(n) => (Ty::named("Long"), ExprKind::Long(*n)),
                    ast::TypeLit::Bool(b) => (Ty::named("Bool"), ExprKind::Bool(*b)),
                };
                Expr { ty, span, kind }
            }
            // [tag-ir] A tagged value is its payload at run time; the
            // conversion into a union that holds the tag's arm is the
            // checker's, applied around this node.
            AExpr::Tag { tag, payload, .. } => self.tagged(&tag.name, payload, span),
            AExpr::Assert { cond, message, .. } => {
                let c = self.expr(cond);
                let mut m = message.as_ref().map(|m| Box::new(self.expr(m)));
                // [qual-whynot] `assert!(x is Q(…))` with no message of its
                // own fails with what `whynot?(x is Q(…))` would say.
                if m.is_none() {
                    m = self.assert_whynot(cond).map(Box::new);
                }
                Expr { ty: Ty::none(), span, kind: ExprKind::Assert { cond: Box::new(c), message: m, at: self.location(span) } }
            }
            AExpr::WhyNot { test, .. } => self.why_not(test, span),
            // [type-query] [type-assert] The checker's business only: the
            // value is `None` and nothing is evaluated, so no backend sees
            // the place [backend-never-wrong].
            AExpr::TypeQuery { .. } | AExpr::TypeAssert { .. } => Expr { ty: Ty::none(), span, kind: ExprKind::Unit },
            // [proj-query] [proj-assert] The flow pass's business: a probe it
            // reports from, stripped before emission.
            AExpr::ProjQuery { place, .. } => self.proj_probe(place, None, span),
            AExpr::ProjAssert { place, roots, .. } => {
                let expect = Some(roots.iter().flatten().map(|r| r.name.clone()).collect());
                self.proj_probe(place, expect, span)
            }
            AExpr::Unreachable { message, .. } => {
                let m = message.as_ref().map(|m| Box::new(self.expr(m)));
                Expr { ty: self.ty_of(span), span, kind: ExprKind::Unreachable { message: m, at: self.location(span) } }
            }
            // [assert-fn] `todo!()` lowers to the same trap as `unreachable!()`
            // — the warning is the checker's doing, so the IR and both
            // backends need not distinguish them.
            AExpr::Todo { message, .. } => {
                let m = message.as_ref().map(|m| Box::new(self.expr(m)));
                Expr { ty: self.ty_of(span), span, kind: ExprKind::Unreachable { message: m, at: self.location(span) } }
            }
            AExpr::IncDec { operand, down, prefix, .. } => {
                // `x++`: `x = x + 1`; as a value, the new (prefix) or old
                // (postfix) value.
                self.require_unwrap(operand, "a step");
                if self.ctx.checked.expr_ty.get(&self.key(operand.span())).is_some_and(crate::check::arm_value) {
                    let back = self.key(span).synthetic(crate::check::Key::STEP_BACK);
                    if !self.ctx.checked.converts.get(&back).is_some_and(|c| c.steps.iter().any(|s| matches!(s, crate::check::ConvertStep::WrapArm { .. }))) {
                        let ty = self.ctx.checked.expr_ty[&self.key(operand.span())].strip_quals().to_string();
                        self.error(span, messages::union_arm_reading_unrecorded_wrap("a step's write-back", &ty));
                    }
                }
                let ty = self.ty_of(operand.span());
                // [union-arm-reading] What the step computes and holds is the payload; the place holds the arm.
                let pty = match self.ctx.checked.expr_ty.get(&self.key(operand.span())).and_then(crate::check::arm_payload) {
                    Some(payload) => self.ctx.ir_ty(&payload),
                    None => ty.clone(),
                };
                // [op-inc-dec] [ir-narrow] A place that reads narrowed is
                // stepped through its storage, as an assignment is, and the
                // narrowing the name reads is stepped with it: a read later
                // in the same statement (`"${o++} ${o}"`, the right side of
                // `++o is Q && o < n`) has no statement boundary to narrow
                // afresh at, so the narrowing must stay current. Any other
                // narrowing of the name, in an enclosing scope, is a copy the
                // step made stale: those scopes read the storage again. The
                // new value goes into the storage at its representation, by
                // the checker's row (none when it needs no conversion).
                // A name the flow reads narrowed is bound to its narrowing by
                // the place lookup, made here if this is its first read.
                let narrowed = match &**operand {
                    AExpr::Ident(id) => {
                        let _ = self.place_of(operand);
                        self.lookup(&id.name).is_some_and(|b| self.storage.get(&b.local).is_some_and(|(root, _)| root != &b.local))
                    }
                    _ => false,
                };
                let write = self.ctx.checked.step_writes.get(&self.key(span)).cloned();
                if narrowed || write.is_some() {
                    let read = self.read(operand);
                    let read = self.arm_reading(operand.span(), read);
                    let current = match &**operand {
                        AExpr::Ident(id) => self.lookup(&id.name).map(|b| (id.name.clone(), b.local.clone())),
                        _ => None,
                    };
                    let mut stmts = Vec::new();
                    let one = step_one(&pty, span);
                    let op = if *down { Op::Sub } else { Op::Add };
                    let tmp = self.fresh(if *prefix { "__new_" } else { "__old_" });
                    let tmp_read = |consume| Expr { ty: pty.clone(), span, kind: ExprKind::Read { place: Place { root: tmp.clone(), steps: Vec::new() }, consume, moved: false } };
                    let (bound, written) = if *prefix {
                        (Expr { ty: pty.clone(), span, kind: ExprKind::Op { op, args: vec![read, one] } }, tmp_read(false))
                    } else {
                        (read, Expr { ty: pty.clone(), span, kind: ExprKind::Op { op, args: vec![tmp_read(false), one] } })
                    };
                    let id = self.id();
                    stmts.push(Stmt::Let { id, local: tmp.clone(), ty: pty.clone(), value: bound });
                    let target = match &current {
                        Some((name, local)) => match self.storage.get(local).cloned() {
                            Some((root, root_ty)) if &root != local => {
                                // [union-arm-reading] A narrowing binding of one arm holds its payload.
                                let holds_payload = self.bound_ty(local).is_some_and(|t| crate::types::same_repr(&t, &pty)) && self.arm_payload_ty(operand.span()).is_some();
                                let back = if holds_payload { written.clone() } else { self.step_back(span, written.clone()) };
                                stmts.push(Stmt::Assign { place: Place { root: local.clone(), steps: Vec::new() }, value: back });
                                self.unnarrow_outer(name, &root, &root_ty, local);
                                Some(Place { root, steps: Vec::new() })
                            }
                            _ => self.assign_place_of(operand),
                        },
                        None => self.assign_place_of(operand),
                    };
                    let Some(target) = target else {
                        return unsupported(ty, span, "inc/dec of a non-place");
                    };
                    let value = match &write {
                        Some(w) => apply_convert(w, written, span),
                        None => self.step_back(span, written),
                    };
                    stmts.push(Stmt::Assign { place: target, value });
                    // The temporary holds the payload; the step's own value is the arm, as the plain
                    // path's is.
                    let result = self.step_back(span, tmp_read(true));
                    return self.block_expr(stmts, result, span);
                }
                let Some(place) = self.place_of(operand) else {
                    return unsupported(ty, span, "inc/dec of a non-place");
                };
                let read = Expr { ty: ty.clone(), span, kind: ExprKind::Read { place: place.clone(), consume: false, moved: false } };
                let one = step_one(&pty, span);
                let unwrapped = self.arm_reading(operand.span(), read.clone());
                let value = Expr { ty: pty.clone(), span, kind: ExprKind::Op { op: if *down { Op::Sub } else { Op::Add }, args: vec![unwrapped, one] } };
                let value = self.step_back(span, value);
                let assign = Stmt::Assign { place: place.clone(), value };
                if *prefix {
                    self.block_expr(vec![assign], read, span)
                } else {
                    let old = self.fresh("__old");
                    let id = self.id();
                    let bind = Stmt::Let { id, local: old.clone(), ty: ty.clone(), value: read };
                    let out = Expr { ty, span, kind: ExprKind::Read { place: Place { root: old, steps: Vec::new() }, consume: true, moved: false } };
                    self.block_expr(vec![bind, assign], out, span)
                }
            }
            AExpr::If { branches, else_block, .. } => self.if_expr(branches, else_block.as_ref(), span, true),
            AExpr::When { binding, subject, branches, origin, .. } => self.when_expr(binding.as_ref(), subject, branches, *origin, span, true),
            AExpr::WhenCond { branches, else_block, .. } => self.when_cond_expr(branches, Some(else_block), span, true),
            AExpr::Over { .. } => unreachable!("an over call is lowered through its plan"),
            AExpr::OverFn { .. } => unreachable!("an `f over P` is lowered as its lambda"),
            AExpr::While { cond, body, else_block, .. } => {
                let ty = self.ty_of(span);
                // [loop-never] A `while true` with no `break` is typed
                // `Never` by the checker: it produces no value, so build it
                // as a diverging statement block (no loop-value slot), the
                // same shape as an escape in value position.
                if matches!(ty, Ty::Never) {
                    let mut stmts = self.while_stmt(cond, body, else_block.as_ref(), span, None);
                    // The loop never terminates, so control never reaches
                    // here — but a trap gives the block a `Never` tail the
                    // backends can see (Rust reads `loop {}` as `!` on its
                    // own; Kotlin's `while (true) {}` is `Unit`, so the trap
                    // is what makes the fn type-check). Dead at runtime.
                    stmts.push(Stmt::Expr(Expr {
                        ty: Ty::Never,
                        span,
                        kind: ExprKind::Unreachable { message: None, at: self.location(span) },
                    }));
                    return Expr {
                        ty: Ty::Never,
                        span,
                        kind: ExprKind::Branch {
                            id: NodeId(0),
                            arms: vec![(Expr { ty: Ty::named("Bool"), span, kind: ExprKind::Bool(true) }, Block { stmts, value: None, span })],
                            otherwise: None,
                        },
                    };
                }
                let result = self.fresh("__loop");
                let stmts = self.while_stmt(cond, body, else_block.as_ref(), span, Some((result.clone(), ty.clone())));
                self.loop_value(stmts, result, ty, span)
            }
            // [loop-do] A statement, with no value: where a block's last
            // line is one, the block's value is `None`.
            AExpr::DoWhile { body, cond, .. } => {
                let stmts = self.do_while_stmt(body, cond, span);
                let unit = Expr { ty: Ty::none(), span, kind: ExprKind::Unit };
                self.block_expr(stmts, unit, span)
            }
            AExpr::For { pattern, iterable, body, else_block, .. } => {
                let result = self.fresh("__loop");
                let ty = self.ty_of(span);
                let stmts = self.for_stmt(pattern, iterable, body, else_block.as_ref(), span, Some((result.clone(), ty.clone())));
                self.loop_value(stmts, result, ty, span)
            }
            AExpr::Lambda { params, body, .. } => self.lambda(params, body, span),
            AExpr::Try { body, .. } => {
                let b = self.block(body, true);
                Expr { ty: self.ty_of(span), span, kind: ExprKind::Try { site: self.site(HopKind::Caught, span), body: b } }
            }
            AExpr::Block { body, .. } => self.block_of(body, span, true),
            // [when-lowered] Lowered to a `when` before checking.
            AExpr::Elvis { .. } => unsupported(self.ty_of(span), span, "unlowered `?:`"),
            AExpr::Pipe { lhs, rhs, .. } => self.pipe(lhs, rhs, span),
            AExpr::SafePipe { .. } => unsupported(self.ty_of(span), span, "unlowered `?>`"),
            AExpr::Placeholder { .. } => match self.placeholder.clone() {
                Some(local) => {
                    let ty = self.ty_of(span);
                    Expr { ty, span, kind: ExprKind::Read { place: Place { root: local, steps: Vec::new() }, consume: false, moved: false } }
                }
                None => unsupported(self.ty_of(span), span, "placeholder outside `?:`"),
            },
            AExpr::Return { .. } | AExpr::Break { .. } | AExpr::Continue { .. } => {
                // [expr-escape] an escape in value position: a block whose
                // only statement is the escape.
                let stmts = self.stmt(&ast::Stmt::Expr(e.clone()));
                Expr {
                    ty: Ty::Never,
                    span,
                    kind: ExprKind::Branch {
                        id: NodeId(0),
                        arms: vec![(Expr { ty: Ty::named("Bool"), span, kind: ExprKind::Bool(true) }, Block { stmts, value: None, span })],
                        otherwise: None,
                    },
                }
            }
            AExpr::Spread { operand, .. } => self.expr(operand),
            AExpr::SelfScoped { name, .. } => {
                self.error(span, messages::actor_self_send_lower_value(&name.name));
                unsupported(self.ty_of(span), span, "self-scoped value")
            }
            // [handler-init] `self` under several actor faces is one address
            // per face: a tuple of the same address, each typed by its face.
            AExpr::SelfAddr { .. } => {
                let ty = self.ty_of(span);
                match ty.strip_quals() {
                    Ty::Tuple(faces) => {
                        let items = faces.iter().map(|f| Expr { ty: f.clone(), span, kind: ExprKind::SelfAddr }).collect();
                        Expr { ty, span, kind: ExprKind::Tuple(items) }
                    }
                    _ => Expr { ty, span, kind: ExprKind::SelfAddr },
                }
            }
            AExpr::Use { handler, with_items, span, .. } => self.use_expr(handler, with_items, *span),
            AExpr::Project { base, span, .. } => self.project_expr(base, *span),
            AExpr::Merge { items, all, span } => self.merge_expr(items, *all, *span),
            AExpr::Spawn { handler, with_items, pool, join, .. } => {
                let key = self.key(span);
                let deps: Vec<Instance> = self.ctx.checked.constructions.get(&key).map(|c| c.deps.clone()).unwrap_or_default();
                let h = match self.construct_handler(handler, &deps, with_items, span) {
                    Some(h) => h,
                    None => self.expr(handler),
                };
                let pool = pool.as_ref().map(|p| Box::new(self.expr(p)));
                let join = join.as_ref().map(|j| Box::new(self.expr(j)));
                let effects: Vec<Ty> = self.ctx.handles_at(key);
                Expr { ty: self.ty_of(span), span, kind: ExprKind::Spawn { handler: Box::new(h), deps: Vec::new(), pool, join, effects } }
            }
            AExpr::ReplyTo { member, captures, gated, pool, .. } => {
                let key = self.key(span);
                let found = self.ctx.checked.replyto_targets.get(&key).cloned();
                let task_effects: Vec<Instance> = self.ctx.checked.effects_passed.get(&key).and_then(EffectsPassed::leading).cloned().unwrap_or_default();
                let caps: Vec<Expr> = captures.iter().map(|x| self.expr(x)).collect();
                let pool = pool.as_ref().map(|p| Box::new(self.expr(p)));
                let target = match found {
                    Some(crate::check::ReplyTarget::Task(k)) => {
                        let effects: Vec<Expr> = task_effects.iter().map(|t| self.effect_instance(t, span)).collect();
                        ReplyTarget::Task { target: k, effects }
                    }
                    Some(crate::check::ReplyTarget::Member(m)) => ReplyTarget::Member(m),
                    None => ReplyTarget::Member(member.name.clone()),
                };
                Expr { ty: self.ty_of(span), span, kind: ExprKind::ReplyTo { target, captures: caps, gated: *gated, pool } }
            }
            AExpr::WaitFor { binding, body, .. } => {
                let ty = self.ty_of(span);
                self.push_scope();
                let token_ty = self.ty_of(binding.span);
                let local = self.bind(&binding.name, token_ty.clone());
                let b = self.block(body, false);
                self.pop_scope();
                Expr { ty, span, kind: ExprKind::WaitFor { local, token_ty, body: b } }
            }
            AExpr::FieldDefault { owner, field, .. } => self.field_default(owner, field, span),
            AExpr::Error { .. } => unsupported(Ty::Unknown, span, "parse error"),
            // [syntax-lowered] Lowered before resolution.
            AExpr::Sugar(_) => unsupported(Ty::Unknown, span, "unlowered syntax"),
        }
    }

    // ------------------------------------------------------------- reads --

    /// [fn-effects] A named fn as a value. Where the fn type it is passed as
    /// threads other effects than the fn declares (a pure fn where effects
    /// are threaded — the variance rule), an adapter lambda takes the
    /// type's effects and passes on the ones the fn needs. [fn-value] Where
    /// the fn has implicits of its own, the same lambda fills them, as an
    /// implicit filled by the fn does [implicit-recursive]. `name_span` is
    /// where the checker keyed the name, `span` the whole value.
    fn fn_value(&mut self, k: crate::DeclId, name_span: Span, span: Span) -> Expr {
        let ty = self.ty_of(span);
        let id = k;
        // [option] A generic fn as a value instantiates it as a call does: refused where a type
        // variable its code holds under `?` binds a type that may be `None`.
        if let Some(decl) = self.ctx.fn_by_key(k).filter(|d| !d.generics.is_empty() && !self.ctx.gate.nested_options) {
            let checked = self.ctx.checked.ty_of(self.file_idx, span).cloned().unwrap_or_else(|| ty.clone());
            if let Some(what) = self.ctx.nested_fn_value(k, decl, &checked) {
                self.error(span, messages::option_nested_not_yet(&what));
            }
        }
        // [throw] Neither side threads a throw [`crate::is_throw_effect`].
        // [unify-checker] One lookup for the value's facts.
        let key = self.key(name_span);
        let taken: Vec<Ty> = self.ctx.checked.effects_taken.get(&key).map(|v| self.ctx.ir_tys(&crate::threaded_effects(v))).unwrap_or_default();
        // [fn-effects] [fn-value] The checker's answer: an adapter where the
        // position threads other effects than the fn takes, or its own
        // implicits to fill; else the fn itself.
        let (nested, adapter, ret_convert): (Vec<ImplicitArg>, Option<Vec<usize>>, Option<(Ty, crate::check::Convert)>) = match self.ctx.checked.fn_values.get(&key) {
            Some(FnValue::Decl { nested, adapter, ret }) => (nested.clone(), adapter.clone(), ret.clone()),
            _ => (Vec::new(), None, None),
        };
        if adapter.is_none() && nested.is_empty() && ret_convert.is_none() {
            return Expr { ty, span, kind: ExprKind::FnValue(FnRef::Decl(id)) };
        }
        let (params, ret) = match ty.strip_quals() {
            Ty::Fn { params, ret, .. } => (params.clone(), (**ret).clone()),
            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => (Vec::new(), Ty::Unknown),
            _ => (Vec::new(), Ty::Unknown),
        };
        let mut ps: Vec<Param> = Vec::new();
        for (i, t) in taken.iter().enumerate() {
            ps.push(Param { local: Local(format!("__fx{i}_")), ty: t.clone(), mode: PassMode::Lent, variadic: false, check: None, span });
        }
        // Each effect the fn takes, from the position's: all of them, in
        // order, where no adapter is needed.
        let order: Vec<usize> = adapter.unwrap_or_else(|| (0..taken.len()).collect());
        let mut args: Vec<Expr> = Vec::new();
        for i in order {
            let Some(t) = taken.get(i) else {
                self.error(span, messages::fn_effects_lower_adapter_effect(&Ty::Unknown));
                return unsupported(ty, span, "fn value adapter");
            };
            args.push(Expr { ty: t.clone(), span, kind: ExprKind::Read { place: Place { root: Local(format!("__fx{i}_")), steps: Vec::new() }, consume: false, moved: false } });
        }
        // [effect-var] The fn's own effect variables take their effects as packs.
        let mut args = self.group_packs(args, key, span);
        for (i, t) in params.iter().enumerate() {
            let l = Local(format!("__a{i}_"));
            ps.push(Param { local: l.clone(), ty: t.clone(), mode: PassMode::Lent, variadic: false, check: None, span });
            args.push(Expr { ty: t.clone(), span, kind: ExprKind::Read { place: Place { root: l, steps: Vec::new() }, consume: false, moved: false } });
        }
        args.extend(self.implicit_list(&nested, &[], span));
        // [fn-value] The fn's answer converted into the position's union:
        // the call answers what the checker says it does (an element, owned,
        // for `copy` at a projection), then the conversion.
        let answers = match &ret_convert {
            Some((own, _)) => self.ctx.ir_ty(own),
            None => ret.clone(),
        };
        let call = Expr { ty: answers, span, kind: ExprKind::Call { site: self.call_site(span), target: FnRef::Decl(id), type_args: Vec::new(), root_bindings: Vec::new(), args, moved: false } };
        let (call, ret, ty) = match &ret_convert {
            Some((_, c)) => {
                let wrapped = apply_convert(c, call, span);
                let ret = wrapped.ty.clone();
                let ty = match ty.strip_quals() {
                    Ty::Fn { params, contract, effects, .. } => Ty::Fn { params: params.clone(), ret: Box::new(ret.clone()), contract: contract.clone(), effects: effects.clone() },
                    _ => ty,
                };
                (wrapped, ret, ty)
            }
            None => (call, ret, ty),
        };
        Expr { ty, span, kind: ExprKind::Lambda { params: ps, ret, body: Block { stmts: Vec::new(), value: Some(Box::new(call)), span }, captures: Vec::new() } }
    }

    /// [tag-ir] The value of `payload` read as the tagged value written at
    /// `span`: the payload's own value, typed as the tagged type erases.
    fn tagged(&mut self, tag: &str, payload: &AExpr, span: Span) -> Expr {
        let mut v = self.expr(payload);
        // [tag-claims] A tag application moves what it holds: when the
        // checker moved the application (a linear payload handed to a
        // consuming parameter), the payload's read is the move.
        if self.ctx.checked.move_at(self.key(span)).consume {
            self.consume_if_owned(&mut v);
        }
        // [option] `Some` of a payload that may be `None`, typed as the whole nested optional
        // (`Some None` is a `None?`): the payload enters the `Some` level, which a flat reading
        // of the payload's own value would lose.
        let nested = self.ctx.checked.ty_of(self.file_idx, span).is_some_and(|t| tag == salvo_syntax::known::SOME_TAG && t.is_bare_option() && t.option_payload().is_some_and(Ty::may_be_none));
        if nested {
            return Expr { ty: self.ty_of(span), span, kind: ExprKind::Present { value: Box::new(v) } };
        }
        // [union-arm-reading] A value of one arm held as its union is built by wrapping the payload.
        if let Some(payload) = self.arm_payload_ty(span) {
            v.ty = payload;
            let raw = self.ctx.checked.ty_of(self.file_idx, span).cloned().unwrap_or(Ty::Unknown);
            return crate::ir::build::erased::wrap_arm(&raw, v, span);
        }
        v.ty = self.ty_of(span);
        v
    }

    fn ident(&mut self, id: &ast::Ident) -> Expr {
        let span = id.span;
        if id.name == "None" {
            let ty = self.ty_of(span);
            return Expr { ty, span, kind: ExprKind::MakeNone };
        }
        if self.lookup(&id.name).is_some() {
            return self.read(&AExpr::Ident(id.clone()));
        }
        // [tag-ir] A payload-less tag is the value of the empty struct of its
        // name.
        if self.ctx.symbols.unit_tag_structs.contains_key(id.name.as_str()) && self.ctx.checked.ty_of(self.file_idx, span).is_some_and(|t| t.is_unit_tag()) {
            return Expr { ty: self.ty_of(span), span, kind: ExprKind::Construct { fields: Vec::new() } };
        }
        if let Some(k) = self.ctx.checked.fn_refs.get(&self.key(span)).copied() {
            return self.fn_value(k, span, span);
        }
        // [effect-member-overload] An effect's member passed by name (R10 D3).
        if let Some(FnValue::Member(ImplicitArg::Member { interface, index, instance, nested, want, .. })) = self.ctx.checked.fn_values.get(&self.key(span)).cloned() {
            return self.member_value(interface, index, &instance, &nested, &want, span);
        }
        if let Some(local) = self.implicit_locals.get(&id.name).cloned() {
            return Expr { ty: self.ty_of(span), span, kind: ExprKind::FnValue(FnRef::Local(local)) };
        }
        self.error(span, messages::ir_build_unresolved_identifier(&id.name));
        unsupported(self.ty_of(span), span, format!("ident {}", id.name))
    }

    /// [union-arm-reading] A reader of `subject`'s payload (`what`: a field read, an index, a
    /// `for`, an interpolation): a subject typed as one arm of a union must have the checker's
    /// unwrap recorded, or the read would miscompile once a one-arm subset is a tagged value.
    pub(crate) fn require_unwrap(&mut self, subject: &AExpr, what: &str) {
        let key = self.key(subject.span());
        let Some(ty) = self.ctx.checked.expr_ty.get(&key) else { return };
        if !crate::check::arm_value(ty) {
            return;
        }
        let ty = ty.strip_quals().to_string();
        self.require_arm_step(subject.span(), what, &ty, false);
    }

    /// [union-arm-reading] The checker's step at `span`: an unwrap (or, `wrap`, a wrap) must
    /// be recorded there, or the builder reports the reader the checker missed.
    fn require_arm_step(&mut self, span: Span, what: &str, ty: &str, wrap: bool) {
        let recorded = self.ctx.checked.converts.get(&self.key(span)).is_some_and(|c| {
            c.steps.iter().any(|s| if wrap { matches!(s, crate::check::ConvertStep::WrapArm { .. }) } else { matches!(s, crate::check::ConvertStep::UnwrapArm { .. }) })
        });
        if !recorded {
            let msg = if wrap { messages::union_arm_reading_unrecorded_wrap(what, ty) } else { messages::union_arm_reading_unrecorded_read(what, ty) };
            self.error(span, msg);
        }
    }

    /// [union-arm-reading] An argument `a` for a parameter written `written`: a value of one arm
    /// into a parameter that takes the payload is read as the payload, and a payload into a
    /// parameter of one arm is wrapped; the parameter's type is the checker's, as written.
    pub(crate) fn require_arm_slot(&mut self, a: &AExpr, written: &ast::Type, what: &str) {
        self.require_arm_slot_in(a, written, false, what);
    }

    /// `require_arm_slot`, where the slot is the element of the array `written` names when
    /// `element` (a variadic tail's).
    fn require_arm_slot_in(&mut self, a: &AExpr, written: &ast::Type, element: bool, what: &str) {
        let Some(param) = self.ctx.checked.written_types.get(&crate::check::written_type_key(written)) else { return };
        let param = match (element, param.strip_quals()) {
            (false, _) => param,
            (true, Ty::Array(elem)) => elem.as_ref(),
            (true, _) => return,
        };
        let Some(arg) = self.ctx.checked.expr_ty.get(&self.key(a.span())) else { return };
        if crate::check::arm_value(arg) && !crate::check::slot_takes_arm(arg, param) {
            let ty = arg.strip_quals().to_string();
            self.require_arm_step(a.span(), what, &ty, false);
        } else if crate::check::arm_value(param) && !crate::check::arm_slot_holds(arg, param) {
            let ty = param.strip_quals().to_string();
            self.require_arm_step(a.span(), what, &ty, true);
        }
    }

    pub(crate) fn read(&mut self, e: &AExpr) -> Expr {
        match e {
            AExpr::Field { base, .. } => self.require_unwrap(base, "a field read"),
            AExpr::TupleIndex { base, .. } => self.require_unwrap(base, "a tuple element read"),
            AExpr::Index { base, .. } => self.require_unwrap(base, "an index"),
            _ => {}
        }
        let span = e.span();
        let ty = self.ty_of(span);
        // [ir-narrow] A local narrowed to `None` reads as the `None` it
        // holds: a binding at `None` is a type no backend declares (the rest
        // arm of a lowered `?.` on a `T?` [when-lowered], or on a borrowed
        // `(T?) in _` [when-proj-subject]).
        if let AExpr::Ident(id) = e {
            if ty.is_none_ty() && self.lookup(&id.name).is_some_and(|b| !b.ty.is_none_ty() && crate::types::spread_union_quals(&b.ty).has_none_arm()) {
                return Expr { ty, span, kind: ExprKind::MakeNone };
            }
        }
        let Some(place) = self.place_of(e) else {
            // A projection of a non-place (`f().x`): read through a temp.
            return match e {
                AExpr::Field { base, field, .. } => {
                    let b = self.expr(base);
                    let tmp = self.fresh("__proj");
                    let id = self.id();
                    let bt = b.ty.clone();
                    let stmts = vec![Stmt::Let { id, local: tmp.clone(), ty: bt, value: b }];
                    let read = Expr { ty: ty.clone(), span, kind: ExprKind::Read { place: Place { root: tmp, steps: vec![Step::Field(field.name.clone())] }, consume: true, moved: false } };
                    self.block_expr(stmts, read, span)
                }
                AExpr::TupleIndex { base, index, .. } => {
                    let b = self.expr(base);
                    let tmp = self.fresh("__proj");
                    let id = self.id();
                    let bt = b.ty.clone();
                    let stmts = vec![Stmt::Let { id, local: tmp.clone(), ty: bt, value: b }];
                    let read = Expr { ty: ty.clone(), span, kind: ExprKind::Read { place: Place { root: tmp, steps: vec![Step::Tuple(*index)] }, consume: true, moved: false } };
                    self.block_expr(stmts, read, span)
                }
                AExpr::Index { base, index, .. } => {
                    let b = self.expr(base);
                    let i = self.expr(index);
                    let tmp = self.fresh("__proj");
                    let id = self.id();
                    let bt = b.ty.clone();
                    let stmts = vec![Stmt::Let { id, local: tmp.clone(), ty: bt, value: b }];
                    let read = Expr { ty: ty.clone(), span, kind: ExprKind::Read { place: Place { root: tmp, steps: vec![Step::Index(Box::new(i))] }, consume: true, moved: false } };
                    self.block_expr(stmts, read, span)
                }
                _ => unsupported(ty, span, "read of a non-place"),
            };
        };
        // [qual-retype] [str-drop-mut] A builder read as the plain type is read
        // as the builder; the checker's `Mut` drop converts it [ir-coerce].
        let ty = match (e, place.steps.is_empty()) {
            (AExpr::Ident(id), true) => match self.lookup(&id.name) {
                Some(b) if b.local == place.root && crate::types::drops_only_mut(&b.ty, &ty) => b.ty.clone(),
                _ => ty,
            },
            _ => ty,
        };
        let key = self.key(span);
        // A projection whose prefix an enclosing safe call bound reads
        // through that binding.
        let projected = !place.steps.is_empty();
        let aliased = projected.then(|| self.place_alias(&place).map(|a| a.ty)).flatten();
        let place = self.through_alias(place);
        // [flow-use-after-move] `moved`: a move the checker made that this
        // read does not make for emission (a fn value consumed by a call's
        // contract, a projection taking its root): flow-only.
        let Move { consume, takes_root: moved, .. } = self.ctx.checked.move_at(key);
        // [union-arm-reading] A value of one arm whose payload moves for free (`Verdict.Good` of
        // `Good Int`) is copied where it is read, though it is held as its union: the read
        // leaves its storage as it was.
        let consume = consume && !self.arm_copied(span);
        // [fate-move-mode] A projection moved out of its place: the flow
        // pass makes a loop iterate by value when the place's root is (or
        // derives from) its binding. Keyed by this read's span, since the
        // read may go through a narrowing binding below.
        if consume && projected {
            self.fate.projection_moves.insert(span, place.root.0.clone());
        }
        if let Some(copied) = self.ctx.checked.copied_moves.get(&key) {
            self.fate.copied_moves.insert(span, copied.clone());
        }
        let narrowed = self.ctx.checked.narrowed_reads.get(&key).map(|n| (self.ctx.ir_ty(&n.stored), n.by));
        // [qual-field-override] A field a qualifier of the subject refines
        // is read through a narrowing binding justified by the claim.
        if let (AExpr::Field { .. }, Some((stored, NarrowBy::Claim))) = (e, &narrowed) {
            let local = self.fresh("__claimed");
            let id = self.id();
            self.pending.push(Stmt::Narrow { trace: None, id, local: local.clone(), ty: ty.clone(), from: place, from_ty: stored.clone(), because: Justification::Claim });
            return Expr { ty, span, kind: ExprKind::Read { place: Place { root: local, steps: Vec::new() }, consume, moved } };
        }
        let repr = narrowed.filter(|(_, by)| *by == NarrowBy::Flow).map(|(t, _)| t);
        // [ir-narrow] A projection the flow narrowed (`p.inner` after a test
        // on it) is read through a narrowing binding, like a local.
        if projected {
            // A place read through a lifted view is narrowed from the view.
            if let Some(declared) = aliased.clone().or_else(|| repr.clone()) {
                // [union-recursive] [union-narrow-arm] A place narrowed to an arm whose payload is
                // its own union (`b.e` at `Neg Expr` in `Expr`) has no binding to say which arm:
                // read in place it would be the whole value, so the read is refused (a binding,
                // `is Neg x`, names the arm's payload).
                // [union-arm-reading] A place narrowed to one arm held as its union is read whole: the
                // reader's recorded unwrap reads the payload.
                if self.arm_payload_ty(span).is_some() && crate::types::same_repr(&declared, &ty) {
                    return Expr { ty, span, kind: ExprKind::Read { place, consume, moved } };
                }
                let self_payload = !ty.is_unknown()
                    && crate::types::same_repr(&declared, &ty)
                    && declared.is_union_like()
                    && self.ctx.checked.narrowed_reads.get(&key).is_some_and(|n| n.arm.is_some());
                if self_payload {
                    self.error(span, messages::union_recursive_narrow_place(&ast_place_text(e)));
                    return Expr { ty, span, kind: ExprKind::Read { place, consume, moved } };
                }
                if !ty.is_unknown() && !crate::types::same_repr(&declared, &ty) {
                    let local = self.fresh("__narrowed");
                    let because = match (self.current_test, self.last_branch) {
                        (Some(j), _) => j,
                        (None, Some(b)) => Justification::After { branch: b, arm: 0 },
                        (None, None) => Justification::After { branch: NodeId(0), arm: 0 },
                    };
                    let id = self.id();
                    self.pending.push(Stmt::Narrow { trace: None, id, local: local.clone(), ty: ty.clone(), from: place, from_ty: declared, because });
                    return Expr { ty, span, kind: ExprKind::Read { place: Place { root: local, steps: Vec::new() }, consume, moved } };
                }
            }
        }
        // [union-arm-reading] A narrowing binding of one arm holds its payload: read as the arm,
        // it is wrapped back into it (an unwrap the reader records undoes the wrap).
        if let (AExpr::Ident(_), true, Some(payload)) = (e, place.steps.is_empty(), self.arm_payload_ty(span)) {
            // Storage of the payload's own type the flow narrowed to the arm (`c = good(3)` into an
            // `Int`) holds the payload too.
            let payload_storage = self.ctx.checked.flow_stored(key).is_some_and(|d| d.strip_quals().tagged_arm().is_none());
            if (self.is_narrowing(&place.root) || payload_storage) && self.bound_ty(&place.root).is_some_and(|t| crate::types::same_repr(&t, &payload)) {
                let raw = self.ctx.checked.ty_of(self.file_idx, span).cloned().unwrap_or(Ty::Unknown);
                let read = Expr { ty: payload.qualify(ty.quals().to_vec()), span, kind: ExprKind::Read { place, consume, moved } };
                return crate::ir::build::erased::wrap_arm(&raw, read, span);
            }
        }
        Expr { ty, span, kind: ExprKind::Read { place, consume, moved } }
    }

    /// [expr-block] A written block expression, lowered to the IR's block
    /// shape (`block_expr`'s): one always-true arm spanning the whole
    /// branch, which the flow pass walks as straight-line code. As a
    /// statement (`value` false) its last line is a statement too.
    pub(crate) fn block_of(&mut self, body: &ast::Block, span: Span, value: bool) -> Expr {
        let ty = if value { self.ty_of(span) } else { Ty::none() };
        let id = self.id();
        let b = self.block(body, value);
        Expr {
            ty,
            span,
            kind: ExprKind::Branch { id, arms: vec![(Expr { ty: Ty::named("Bool"), span, kind: ExprKind::Bool(true) }, b)], otherwise: None },
        }
    }

    /// Statements followed by a value, as a `Branch` with one always-true arm
    /// (the IR has no block expression of its own).
    pub(crate) fn block_expr(&mut self, stmts: Vec<Stmt>, value: Expr, span: Span) -> Expr {
        let ty = value.ty.clone();
        let id = self.id();
        Expr {
            ty,
            span,
            kind: ExprKind::Branch {
                id,
                arms: vec![(Expr { ty: Ty::named("Bool"), span, kind: ExprKind::Bool(true) }, Block { stmts, value: Some(Box::new(value)), span })],
                otherwise: None,
            },
        }
    }

    /// [ir-loop] A loop's value: the result local holds `T?` while it runs
    /// (`None` until a `break value` or the `else`), and is read narrowed
    /// afterwards, justified by the loop's totality.
    fn loop_value(&mut self, stmts: Vec<Stmt>, result: Local, ty: Ty, span: Span) -> Expr {
        let loop_id = stmts.iter().find_map(|s| match s { Stmt::Loop { id, .. } => Some(*id), _ => None }).unwrap_or(NodeId(0));
        let opt = crate::ir::unions::optional_of(&ty);
        let mut stmts: Vec<Stmt> = stmts
            .into_iter()
            .map(|s| match s {
                Stmt::Let { id, local, ty: t, value } if local == result && crate::types::same_repr(&t, &ty) => Stmt::Let { id, local, ty: opt.clone(), value },
                other => other,
            })
            .collect();
        let narrowed = self.fresh("__loop_value");
        let id = self.id();
        stmts.push(Stmt::Narrow { trace: None, id, local: narrowed.clone(), ty: ty.clone(), from: Place { root: result, steps: Vec::new() }, from_ty: opt, because: Justification::LoopValue { loop_: loop_id } });
        self.block_value(stmts, narrowed, ty, span)
    }

    pub(crate) fn block_value(&mut self, stmts: Vec<Stmt>, result: Local, ty: Ty, span: Span) -> Expr {
        let read = Expr { ty: ty.clone(), span, kind: ExprKind::Read { place: Place { root: result, steps: Vec::new() }, consume: true, moved: false } };
        self.block_expr(stmts, read, span)
    }

    // ----------------------------------------------------------- strings --

    fn string(&mut self, parts: &[StrExprPart], span: Span) -> Expr {
        let ty = Ty::named("Str");
        if parts.iter().all(|p| matches!(p, StrExprPart::Text { .. })) {
            let text: String = parts.iter().map(|p| match p { StrExprPart::Text { text: t, .. } => t.as_str(), _ => "" }).collect();
            return Expr { ty, span, kind: ExprKind::Str(text) };
        }
        let mut out = Vec::new();
        for p in parts {
            match p {
                StrExprPart::Text { text: t, .. } => out.push(Expr { ty: ty.clone(), span, kind: ExprKind::Str(t.clone()) }),
                StrExprPart::Interp(e) => out.push(self.interp(e)),
            }
        }
        Expr { ty, span, kind: ExprKind::Concat(out) }
    }

    /// [interp-to-str] An interpolated part: the resolved `to_str` call, or
    /// the value itself when it is already a `Str`.
    fn interp(&mut self, e: &AExpr) -> Expr {
        let span = e.span();
        self.require_interp_unwrap(e);
        let value = self.expr(e);
        let ty = value.ty.clone();
        match self.text_of(value, span) {
            Some(text) => text,
            None => {
                self.error(span, messages::interp_to_str_lower_no_to_str(&ty));
                unsupported(Ty::named("Str"), span, "interpolation")
            }
        }
    }

    /// [union-arm-reading] A part of one arm whose text is its payload's (the `to_str` it
    /// calls takes the payload, or the target renders it natively) is read as the payload.
    fn require_interp_unwrap(&mut self, e: &AExpr) {
        let span = e.span();
        let Some(ty) = self.ctx.checked.expr_ty.get(&self.key(span)) else { return };
        if !crate::check::arm_value(ty) {
            return;
        }
        let key = self.key(span).synthetic(crate::check::Key::INTERP_TEXT);
        if self.ctx.checked.call(key).is_none() && self.ctx.checked.implicit_args.contains_key(&key) {
            return;
        }
        // The fn's own implicit `to_str`: its parameter type is not the builder's to read (its
        // local is erased); the checker records the reading.
        if matches!(self.ctx.checked.call(key).map(|c| &c.callee), Some(CalleeKind::Local { .. })) {
            return;
        }
        let param = self.ctx.checked.call_decl(key).and_then(|k| self.ctx.fn_by_key(k)).and_then(|d| d.params.iter().find(|p| !p.implicit)).and_then(|p| self.ctx.checked.written_types.get(&crate::check::written_type_key(&p.ty)));
        if param.is_some_and(|p| crate::check::slot_takes_arm(ty, p)) {
            return;
        }
        let ty = ty.strip_quals().to_string();
        self.require_arm_step(span, "an interpolation", &ty, false);
    }

    /// [interp-to-str] The text of `value`: the call `to_str(value)` the
    /// checker resolved at the part's `Key::INTERP_TEXT` (the pipeline record B3.2),
    /// or a union's per-arm dispatch; else natively. `None` when it has none.
    fn text_of(&mut self, value: Expr, span: Span) -> Option<Expr> {
        let str_ty = Ty::named("Str");
        let key = self.key(span).synthetic(crate::check::Key::INTERP_TEXT);
        // [interp-union] A union no `to_str` takes whole: the call,
        // dispatched over its arms (no call is recorded: the fill is the
        // part's text).
        let dispatched = self.ctx.checked.call(key).is_none().then(|| self.ctx.checked.implicit_args.get(&key)).flatten();
        if let Some([ImplicitArg::Arms { arms, .. }]) = dispatched.map(|v| v.as_slice()) {
            let arms = arms.clone();
            return Some(self.arm_switch(value, &arms, str_ty, span));
        }
        let callee = self.ctx.checked.call(key).map(|c| c.callee.clone());
        if matches!(callee, Some(CalleeKind::Local { .. } | CalleeKind::Fn { .. } | CalleeKind::Member { .. })) {
            // std's identity `to_str(Str)` is the value itself.
            if self.ctx.checked.call_decl(key).is_some_and(|k| self.native_to_str(&Ty::named("Str")) == Some(k)) {
                return Some(value);
            }
            // [type-rewrap] A union to a `to_str` over its arms in another order.
            let value = match self.ctx.checked.converts.get(&key) {
                Some(c) => apply_convert(c, value, span),
                None => value,
            };
            return Some(self.for_call(key, vec![value], str_ty, span));
        }
        self.native_text(value, span)
    }

    /// The text of a `Str` (itself) or a scalar the target renders natively
    /// (the std `to_str` for it).
    fn native_text(&mut self, value: Expr, span: Span) -> Option<Expr> {
        if matches!(value.ty.strip_quals(), Ty::Named { name, .. } if name == "Str") {
            return Some(value);
        }
        let id = self.native_to_str(&value.ty)?;
        Some(Expr { ty: Ty::named("Str"), span, kind: ExprKind::Call { site: self.call_site(span), target: FnRef::Decl(id), type_args: Vec::new(), root_bindings: Vec::new(), args: vec![value], moved: false } })
    }

    /// [interp-union] `value`, a union, handed to the fill of the arm it
    /// holds: the switch `when value { is A { f_A(value) } … }` a dispatched
    /// fill stands for, each arm's fill called on the value narrowed to it.
    /// `arms` are the checker's, the collapsed union's in runtime order
    /// [type-literal] (`None` among them when it is optional).
    pub(crate) fn arm_switch(&mut self, value: Expr, arms: &[(Ty, ImplicitArg)], ret: Ty, span: Span) -> Expr {
        let tys: Vec<Ty> = arms.iter().map(|(t, _)| t.clone()).collect();
        let answer = ret.clone();
        self.arms_dispatch(value, &tys, ret, span, &mut |me, j, arg, stmts| me.call_fill(&arms[j].1, arg, &answer, stmts, span))
    }

    /// [interp-union] [test-body-throw] `arm_switch` over the arms' types alone: `answer` makes
    /// the value of the arm `arms[j]` from the value narrowed to it, statements it needs going
    /// to `stmts`.
    pub(crate) fn arms_dispatch(&mut self, value: Expr, arms: &[Ty], ret: Ty, span: Span, answer: &mut dyn FnMut(&mut Self, usize, Expr, &mut Vec<Stmt>) -> Expr) -> Expr {
        let uty = value.ty.clone();
        let runtime: Vec<Ty> = uty.strip_quals().value_arms().into_iter().cloned().collect();
        let fills: Vec<usize> = arms.iter().enumerate().filter(|(_, a)| !a.is_none_ty()).map(|(j, _)| j).collect();
        let checked: Vec<Ty> = arms.iter().filter(|a| !a.is_none_ty()).map(|a| self.ctx.ir_ty(&crate::literal::collapse_ty(a))).collect();
        let same = |a: &Ty, b: &Ty| crate::types::same_type(a.strip_quals(), b.strip_quals());
        // [union-set] A subset's runtime union is its ceiling's: each fill goes to the runtime arm of
        // its type, and an arm the subset does not hold falls to the trap.
        let exact = runtime.len() == fills.len() && checked.iter().zip(&runtime).all(|(a, b)| same(a, b));
        let fill_of: Vec<Option<usize>> = if exact {
            (0..runtime.len()).map(Some).collect()
        } else {
            runtime.iter().map(|r| checked.iter().position(|c| same(c, r))).collect()
        };
        let every_fill_once = (0..fills.len()).all(|j| fill_of.iter().filter(|f| **f == Some(j)).count() == 1)
            && checked.iter().enumerate().all(|(j, c)| !checked[..j].iter().any(|d| same(c, d)));
        if !exact && !every_fill_once {
            self.error(span, messages::interp_union_lower_arm_mismatch(&uty));
            return unsupported(ret, span, "dispatched fill");
        }
        // A place is switched on where it is; anything else once, bound.
        let mut prelude = Vec::new();
        let place = match &value.through_arm().kind {
            ExprKind::Read { place, .. } if place.steps.is_empty() => place.clone(),
            _ => {
                let local = self.fresh("__arms");
                let id = self.id();
                prelude.push(Stmt::Let { id, local: local.clone(), ty: uty.clone(), value });
                Place { root: local, steps: Vec::new() }
            }
        };
        let read = |place: &Place, ty: &Ty| Expr { ty: ty.clone(), span, kind: ExprKind::Read { place: place.clone(), consume: false, moved: false } };
        let sid = self.id();
        let mut out = Vec::new();
        for (i, arm_ty) in runtime.iter().enumerate() {
            let Some(fill) = fill_of[i] else { continue };
            let local = self.fresh("__arm");
            let nid = self.id();
            let k = out.len();
            let mut stmts = vec![Stmt::Narrow { trace: None, id: nid, local: local.clone(), ty: arm_ty.clone(), from: place.clone(), from_ty: uty.clone(), because: Justification::Arm { switch: sid, arm: k } }];
            let arg = read(&Place { root: local, steps: Vec::new() }, arm_ty);
            let v = answer(self, fills[fill], arg, &mut stmts);
            out.push(SwitchArm { test: ArmTest::Arm(i), body: Block { stmts, value: Some(Box::new(v)), span } });
        }
        if let Some(j) = arms.iter().position(|a| a.is_none_ty()) {
            let mut stmts = Vec::new();
            let arg = Expr { ty: Ty::none(), span, kind: ExprKind::Unit };
            let v = answer(self, j, arg, &mut stmts);
            out.push(SwitchArm { test: ArmTest::None, body: Block { stmts, value: Some(Box::new(v)), span } });
        }
        let trap = Expr { ty: Ty::Never, span, kind: ExprKind::Unreachable { message: Some(Box::new(Expr { ty: Ty::named("Str"), span, kind: ExprKind::Str(crate::ir::nodes::DEAD_ELSE.into()) })), at: self.location(span) } };
        out.push(SwitchArm { test: ArmTest::Else, body: Block { stmts: vec![Stmt::Expr(trap)], value: None, span } });
        let switch = Expr { ty: ret, span, kind: ExprKind::Switch { id: sid, subject: Box::new(read(&place, &uty)), arms: out } };
        if prelude.is_empty() {
            switch
        } else {
            self.block_expr(prelude, switch, span)
        }
    }

    /// [test-body-throw] A test body fn's body, run as a `try` whose `Err` row is what the body
    /// throws besides `Failure`, and each member of the row made the `Failure` the test fails
    /// with: `Failure` as it is, anything else with its `to_str` (or its declared name) as the
    /// message.
    pub(crate) fn test_escape(&mut self, body: Block, escape: &crate::check::TestEscape, span: Span) -> Block {
        use crate::check::EscapeText;
        let outcome = self.ctx.ir_ty(&escape.outcome);
        let row = self.ctx.ir_ty(&escape.row);
        let failure = self.ctx.ir_ty(&escape.failure);
        let str_ty = Ty::named("Str");
        let mut inner = body;
        if let Some(tail) = inner.value.take() {
            inner.stmts.push(Stmt::Expr(*tail));
        }
        let result = self.fresh("__outcome");
        let let_id = self.id();
        let attempt = Expr { ty: outcome.clone(), span, kind: ExprKind::Try { site: None, body: inner } };
        let read = |local: &Local, ty: &Ty| Expr { ty: ty.clone(), span, kind: ExprKind::Read { place: Place { root: local.clone(), steps: Vec::new() }, consume: false, moved: false } };
        let sid = self.id();
        let runtime: Vec<Ty> = outcome.strip_quals().value_arms().into_iter().cloned().collect();
        let err_ty = runtime.get(1).cloned().unwrap_or_else(|| row.clone());
        let err = self.fresh("__escaped");
        // [error-trace-continue] The compiler's own rethrow: whatever text it gives, the trace of
        // the outcome's failure goes on, and the harness adds no element of its own.
        let escaped_trace = Local::generated("__escaped_trace");
        let nid = self.id();
        let mut err_stmts = vec![Stmt::Narrow { trace: Some(escaped_trace.clone()), id: nid, local: err.clone(), ty: err_ty.clone(), from: Place { root: result.clone(), steps: Vec::new() }, from_ty: outcome.clone(), because: Justification::Arm { switch: sid, arm: 1 } }];
        let arms: Vec<(Ty, EscapeText)> = escape.arms.clone();
        let tys: Vec<Ty> = arms.iter().map(|(t, _)| t.clone()).collect();
        let mut answer = |me: &mut Self, j: usize, arg: Expr, stmts: &mut Vec<Stmt>| -> Expr {
            let message = match &arms[j].1 {
                EscapeText::Rethrow => arg,
                EscapeText::Fill(fill) => {
                    let text = me.call_fill(fill, arg, &str_ty, stmts, span);
                    Expr { ty: failure.clone(), span, kind: ExprKind::Construct { fields: vec![("message".to_string(), text)] } }
                }
                EscapeText::Name(name) => {
                    let text = Expr { ty: str_ty.clone(), span, kind: ExprKind::Str(name.clone()) };
                    Expr { ty: failure.clone(), span, kind: ExprKind::Construct { fields: vec![("message".to_string(), text)] } }
                }
            };
            Expr { ty: Ty::Never, span, kind: ExprKind::Throw { cause: None, origin: crate::ir::ThrowOrigin::Continue(crate::ir::TraceSource::Local(escaped_trace.clone())), site: None, message: Box::new(message) } }
        };
        let thrown = if tys.len() > 1 {
            let value = read(&err, &err_ty);
            self.arms_dispatch(value, &tys, Ty::Never, span, &mut answer)
        } else {
            let value = read(&err, &err_ty);
            answer(self, 0, value, &mut err_stmts)
        };
        let ok = SwitchArm { test: ArmTest::Arm(0), body: Block { stmts: Vec::new(), value: Some(Box::new(Expr { ty: Ty::none(), span, kind: ExprKind::Unit })), span } };
        let fail = SwitchArm { test: ArmTest::Arm(1), body: Block { stmts: err_stmts, value: Some(Box::new(thrown)), span } };
        let trap = Expr { ty: Ty::Never, span, kind: ExprKind::Unreachable { message: Some(Box::new(Expr { ty: Ty::named("Str"), span, kind: ExprKind::Str(crate::ir::nodes::DEAD_ELSE.into()) })), at: self.location(span) } };
        let other = SwitchArm { test: ArmTest::Else, body: Block { stmts: vec![Stmt::Expr(trap)], value: None, span } };
        let switch = Expr { ty: Ty::none(), span, kind: ExprKind::Switch { id: sid, subject: Box::new(read(&result, &outcome)), arms: vec![ok, fail, other] } };
        Block { stmts: vec![Stmt::Let { id: let_id, local: result, ty: outcome, value: attempt }, Stmt::Expr(switch)], value: None, span }
    }

    /// [interp-union] The call of one arm's fill on `arg`: a declared fn
    /// called directly (std's identity `to_str(Str)` is the value itself), a
    /// fn value bound first; statements it needs go to `stmts`. A projection
    /// arm is called on, not answered as itself: the switch answers an owned
    /// `Str` on every arm.
    fn call_fill(&mut self, fill: &ImplicitArg, arg: Expr, ret: &Ty, stmts: &mut Vec<Stmt>, span: Span) -> Expr {
        if let ImplicitArg::Resolved { key, nested, adapt: None, .. } = fill {
            if nested.is_empty() && arg.ty.quals().is_empty() && self.native_to_str(&Ty::named("Str")) == Some(*key) {
                return arg;
            }
        }
        let f = self.implicit_list(std::slice::from_ref(fill), &[], span).pop().unwrap_or_else(|| unsupported(Ty::Unknown, span, "dispatched fill"));
        let target = match f.kind {
            ExprKind::FnValue(r) => r,
            _ => {
                let local = self.fresh("__fill");
                let id = self.id();
                stmts.push(Stmt::Let { id, local: local.clone(), ty: f.ty.clone(), value: f });
                FnRef::Local(local)
            }
        };
        Expr { ty: ret.clone(), span, kind: ExprKind::Call { site: self.call_site(span), target, type_args: Vec::new(), root_bindings: Vec::new(), args: vec![arg], moved: false } }
    }

    /// [iter-for] The call a `for` names (`next(it)`, `iter(c)`), lowered from
    /// the call facts the checker recorded at `key` (`Key::FOR_NEXT` /
    /// `Key::FOR_ITER` of the subject's node) with its argument in hand: to an
    /// effect's member, through the fn's own implicit, or to a declaration
    /// with its effects and implicits. No type arguments are written: the
    /// driving call is the backends' own spelling of the loop, and they infer
    /// them from the argument.
    fn for_call(&mut self, key: crate::check::Key, args: Vec<Expr>, ty: Ty, span: Span) -> Expr {
        let checked = self.ctx.checked;
        let callee = checked.call(key).map(|c| c.callee.clone());
        let implicits = checked.implicit_args.get(&key).cloned().unwrap_or_default();
        let passed = checked.effects_passed.get(&key);
        let (receiver, leading) = (passed.and_then(EffectsPassed::receiver).cloned(), passed.and_then(EffectsPassed::leading).cloned());
        let k = match callee {
            // [effect-dispatch]
            Some(CalleeKind::Member { effect, interface, index, type_args }) => {
                let Some(receiver) = receiver else {
                    self.error(span, messages::effect_available_lower_no_instance(&Ty::named(effect.clone())));
                    return unsupported(ty, span, "member call");
                };
                let instance = self.effect_instance(&receiver, span);
                let mut lowered = args;
                lowered.extend(self.implicit_list(&implicits, &[], span));
                let type_args = self.call_type_args(&type_args);
                let root_bindings = self.root_bindings_at(key);
                return Expr { ty, span, kind: ExprKind::MemberCall { site: self.call_site_key(key, span), instance: Box::new(instance), member: MemberRef { interface, index }, type_args, root_bindings, args: lowered } };
            }
            // [implicit-resolve-body] Through the fn's own implicit.
            Some(CalleeKind::Local { local, .. }) => {
                let Some(local) = self.local_callee(&local, span) else {
                    return unsupported(ty, span, "local call");
                };
                let mut a: Vec<Expr> = match leading {
                    Some(effs) => self.leading_instances_at(key, &effs, span),
                    None => Vec::new(),
                };
                a.extend(args);
                return Expr { ty, span, kind: ExprKind::Call { site: self.call_site_key(key, span), target: FnRef::Local(local), type_args: Vec::new(), root_bindings: Vec::new(), args: a, moved: false } };
            }
            Some(CalleeKind::Fn { decl, .. }) => decl,
            _ => {
                self.error(span, messages::iter_for_lower_no_call());
                return unsupported(ty, span, "for");
            }
        };
        // Effects as values: the instances a callee declaring effects takes,
        // as the checker resolved them [effect-instance]. A callee taking
        // one with none recorded is refused rather than called short.
        let mut lowered: Vec<Expr> = match leading {
            Some(effs) => self.leading_instances_at(key, &effs, span),
            None => {
                if let Some(t) = self.fn_taken(k).unwrap_or_default().into_iter().find(|t| !crate::types::is_throw_effect(t)) {
                    self.error(span, messages::effect_available_lower_no_instance(&self.ctx.ir_ty(&t)));
                }
                Vec::new()
            }
        };
        lowered.extend(args);
        lowered.extend(self.implicit_list(&implicits, &[], span));
        let root_bindings = self.root_bindings_at(key);
        Expr { ty, span, kind: ExprKind::Call { site: self.call_site_key(key, span), target: FnRef::Decl(k), type_args: Vec::new(), root_bindings, args: lowered, moved: false } }
    }

    /// [interp-to-str] std's native `to_str` of a value of type `ty`, as the
    /// checker recorded it (`Checked::primitives`).
    pub(crate) fn native_to_str(&self, ty: &Ty) -> Option<DeclId> {
        let Ty::Named { name, args, .. } = self.ctx.ir_ty(ty).strip_quals().clone() else { return None };
        if !args.is_empty() {
            return None;
        }
        self.ctx.checked.primitives.iter().find_map(|(k, p)| match p {
            crate::check::Primitive::Text(t) if *t == name => Some(k.decl),
            _ => None,
        })
    }

    // --------------------------------------------------------- operators --

    fn binary(&mut self, op: BinaryOp, lhs: &AExpr, rhs: &AExpr, span: Span) -> Expr {
        let ty = self.ty_of(span);
        match op {
            BinaryOp::And | BinaryOp::Or => {
                // [ir-narrow] What a test proves holds where the test did:
                // after `a && b`, not after `a || b`. A narrowing (or a
                // binding) made inside an `||` does not outlive it.
                self.require_unwrap(lhs, "an operator operand");
                self.require_unwrap(rhs, "an operator operand");
                let (mark, scoped) = (self.pending_after_test.len(), op == BinaryOp::Or);
                if scoped {
                    self.push_scope();
                }
                let l = self.expr(lhs);
                if scoped {
                    self.pop_scope();
                    self.pending_after_test.truncate(mark);
                }
                // [ir-narrow] The right operand runs only when the left
                // decided nothing, so what it reads may be narrowed by the
                // left: a binding test's name (`&&`), or the failure of a
                // `None` test (`||`). Such narrowings are scoped to it: the
                // operand becomes a branch on the left.
                let after_left: Vec<Stmt> = self.pending_after_test.clone();
                let saved = std::mem::take(&mut self.pending);
                if scoped {
                    self.push_scope();
                }
                let names_before = (!scoped).then(|| self.scopes.last().cloned().unwrap_or_default());
                let r = self.expr(rhs);
                if scoped {
                    self.pop_scope();
                    self.pending_after_test.truncate(mark);
                }
                let right_pending = std::mem::replace(&mut self.pending, saved);
                // [ir-narrow] A binding the right operand's statements make
                // (a read the flow narrowed, `narrowed_local`) is declared in
                // the branch built below, so its name goes back to what it
                // was: a read after the `&&` makes its own. What the right
                // operand's tests narrow (`pending_after_test`) stays.
                if let Some(before) = names_before.filter(|_| !right_pending.is_empty()) {
                    let declared: std::collections::HashSet<&Local> = right_pending
                        .iter()
                        .filter_map(|s| match s {
                            Stmt::Narrow { local, .. } | Stmt::Let { local, .. } => Some(local),
                            _ => None,
                        })
                        .collect();
                    let scope = self.scopes.last_mut().unwrap();
                    let leaked: Vec<String> = scope.iter().filter(|(_, b)| declared.contains(&b.local)).map(|(n, _)| n.clone()).collect();
                    for name in leaked {
                        match before.get(&name) {
                            Some(b) => scope.insert(name, b.clone()),
                            None => scope.remove(&name),
                        };
                    }
                }
                let bool_ty = Ty::named("Bool");
                let needs_scope = !right_pending.is_empty() || (op == BinaryOp::And && !after_left.is_empty() && reads_any(&r, &after_left));
                if !needs_scope {
                    return Expr { ty, span, kind: ExprKind::Op { op: if op == BinaryOp::And { Op::And } else { Op::Or }, args: vec![l, r] } };
                }
                let mut stmts = Vec::new();
                if op == BinaryOp::And {
                    stmts.extend(after_left);
                }
                stmts.extend(right_pending);
                let right = Block { stmts, value: Some(Box::new(r)), span };
                let id = self.id();
                let lit = |v: bool| Expr { ty: bool_ty.clone(), span, kind: ExprKind::Bool(v) };
                let (arms, otherwise) = if op == BinaryOp::And {
                    (vec![(l, right)], Some(Block { stmts: Vec::new(), value: Some(Box::new(lit(false))), span }))
                } else {
                    (vec![(l, Block { stmts: Vec::new(), value: Some(Box::new(lit(true))), span })], Some(right))
                };
                Expr { ty, span, kind: ExprKind::Branch { id, arms, otherwise } }
            }
            BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div | BinaryOp::Rem | BinaryOp::Pow => {
                // [op-arith] [op-pow] The operator is the call it names (O1):
                // `plus(a, b)` …, `rem(a, b)`, `pow(a, b)`, lowered as that call
                // is. std's intrinsic `plus`/`minus`/`times`/`divide`/`rem` at a
                // basic type is the primitive operation, so a call resolved to
                // it is the IR's own operator [backend-core-layers]; with
                // nothing recorded (a lenient operand) the operator stays the
                // host's.
                let key = self.key(span);
                let primitive = match self.ctx.checked.call(key).map(|c| &c.callee) {
                    Some(CalleeKind::Fn { decl, .. }) => self.ctx.is_primitive_operator(*decl),
                    Some(CalleeKind::Local { .. } | CalleeKind::Member { .. }) => false,
                    _ => op != BinaryOp::Pow,
                };
                if primitive {
                    self.require_unwrap(lhs, "an operator operand");
                    self.require_unwrap(rhs, "an operator operand");
                    let l = self.expr(lhs);
                    let r = self.expr(rhs);
                    let o = match op {
                        BinaryOp::Add => Op::Add,
                        BinaryOp::Sub => Op::Sub,
                        BinaryOp::Mul => Op::Mul,
                        BinaryOp::Div => Op::Div,
                        _ => Op::Rem,
                    };
                    return Expr { ty, span, kind: ExprKind::Op { op: o, args: vec![l, r] } };
                }
                let member = match op {
                    BinaryOp::Add => "plus",
                    BinaryOp::Sub => "minus",
                    BinaryOp::Mul => "times",
                    BinaryOp::Div => "divide",
                    BinaryOp::Rem => "rem",
                    _ => "pow",
                };
                match self.call_named(vec![lhs, rhs], &[], span, ty.clone()) {
                    Some(call) => call,
                    None => {
                        self.error(span, messages::op_arith_lower_no_member(&op, &member));
                        unsupported(ty, span, "arithmetic")
                    }
                }
            }
            BinaryOp::Eq | BinaryOp::NotEq | BinaryOp::Lt | BinaryOp::Gt | BinaryOp::LtEq | BinaryOp::GtEq => {
                // [op-arm-eq] `union == value` reduced by the checker to an arm
                // test plus a comparison of that arm: lower it to
                // `subject is arm && arm == value`.
                let key = self.key(span);
                if let (Some(ac), Some(test)) = (self.ctx.checked.arm_compares.get(&key).cloned(), self.ctx.checked.tests.get(&key).and_then(|t| t.arms()).cloned()) {
                    return self.arm_compare(op, &ac, &test, lhs, rhs, span);
                }
                let equality = matches!(op, BinaryOp::Eq | BinaryOp::NotEq);
                // `x == None` is a `None` test of the other side.
                let (lt, rt) = (self.ty_of(lhs.span()), self.ty_of(rhs.span()));
                if equality && (lt.is_none_ty() || rt.is_none_ty()) {
                    let l = self.expr(lhs);
                    let r = self.expr(rhs);
                    let subject = if r.ty.is_none_ty() { l } else { r };
                    let id = self.id();
                    let test = Expr { ty: Ty::named("Bool"), span, kind: ExprKind::Test { id, subject: Box::new(subject), test: ArmTest::None } };
                    return if op == BinaryOp::Eq { test } else { Expr { ty, span, kind: ExprKind::Op { op: Op::Not, args: vec![test] } } };
                }
                // [op-equality] [op-order] The operator is the call it names
                // (O1): `eq(a, b)`, `!eq(a, b)`, `cmp(a, b) < 0`, lowered as
                // that call is — the callee, an implicit taking it, or an
                // effect's member. [backend-core-layers] std's intrinsic `eq`/`cmp` at
                // a basic type *is* the primitive comparison, so a call
                // resolved to it is the IR's own operator, which every backend
                // spells natively; nothing about the operand types decides it
                // (R10 D1: an enclosing `?eq` on an `Int` is a call). With
                // nothing recorded the checker left the operator to the host
                // (float ordering with no `cmp` in reach, [op-order]).
                let key = self.key(span);
                let primitive = match self.ctx.checked.call(key).map(|c| &c.callee) {
                    Some(CalleeKind::Fn { decl, .. }) => self.ctx.is_primitive_operator(*decl),
                    Some(CalleeKind::Local { .. } | CalleeKind::Member { .. }) => false,
                    _ => true,
                };
                let o = match op {
                    BinaryOp::Eq => Op::Eq,
                    BinaryOp::NotEq => Op::NotEq,
                    BinaryOp::Lt => Op::Lt,
                    BinaryOp::Gt => Op::Gt,
                    BinaryOp::LtEq => Op::LtEq,
                    _ => Op::GtEq,
                };
                if primitive {
                    self.require_unwrap(lhs, "an operator operand");
                    self.require_unwrap(rhs, "an operator operand");
                    let l = self.expr(lhs);
                    let r = self.expr(rhs);
                    return Expr { ty, span, kind: ExprKind::Op { op: o, args: vec![l, r] } };
                }
                let (member, call_ty) = if equality { ("eq", Ty::named("Bool")) } else { ("cmp", Ty::named("Int")) };
                let Some(call) = self.call_named(vec![lhs, rhs], &[], span, call_ty) else {
                    self.error(span, messages::op_equality_lower_no_member(&op, &member));
                    return unsupported(ty, span, "comparison");
                };
                match op {
                    BinaryOp::Eq => call,
                    BinaryOp::NotEq => Expr { ty, span, kind: ExprKind::Op { op: Op::Not, args: vec![call] } },
                    // `a < b` is `cmp(a, b) < 0`: the sign test of the ordering.
                    _ => {
                        let zero = Expr { ty: Ty::named("Int"), span, kind: ExprKind::Int(0) };
                        Expr { ty, span, kind: ExprKind::Op { op: o, args: vec![call, zero] } }
                    }
                }
            }
        }
    }

    /// [op-arm-eq] Lower `union == value` (checker-recorded) to
    /// `subject is arm && (subject narrowed to arm) == value`. Both operands
    /// are evaluated first, in written order (user decision 2026-10-30,
    /// ROADMAP 0ay): the subject into a temporary the test and the
    /// comparison read, the value into one too unless it is a literal,
    /// which evaluates to itself. `!=` negates the whole thing.
    fn arm_compare(&mut self, op: BinaryOp, ac: &crate::check::ArmCompare, test: &UnionTest, lhs: &AExpr, rhs: &AExpr, span: Span) -> Expr {
        let ty = self.ty_of(span);
        let bool_ty = Ty::named("Bool");
        let (subject_ast, value_ast) = if ac.subject_is_lhs { (lhs, rhs) } else { (rhs, lhs) };
        // The value operand, when it comes first, is evaluated first.
        let mut binds = Vec::new();
        let mut value_first = None;
        // A subject that is a place reads without effects, so a value that
        // is a read too may stay where the comparison reads it.
        let subject_reads = is_ast_place(subject_ast);
        if !ac.subject_is_lhs {
            value_first = Some(self.compared_value(value_ast, subject_reads, &mut binds));
        }
        let s = self.expr_subject(subject_ast);
        let subj_ty = s.ty.clone();
        let arm_ty = self.narrowed_ty_of_test(&subj_ty, test).unwrap_or(Ty::Unknown);
        // Bind the subject once.
        let tmp = self.fresh("__cmp");
        let lid = self.id();
        binds.push(Stmt::Let { id: lid, local: tmp.clone(), ty: subj_ty.clone(), value: s });
        let value = match value_first {
            Some(v) => v,
            None => self.compared_value(value_ast, subject_reads, &mut binds),
        };
        // `subject is arm`.
        let tid = self.id();
        let test = Expr {
            ty: bool_ty.clone(),
            span,
            kind: ExprKind::Test { id: tid, subject: Box::new(Expr { ty: subj_ty.clone(), span, kind: ExprKind::Read { place: Place { root: tmp.clone(), steps: Vec::new() }, consume: false, moved: false } }), test: arm_test(test) },
        };
        // The present arm: narrow the subject to the arm and compare with the
        // value by the host's `==` (the arm is a basic type).
        let nar = self.fresh("__arm");
        let nid = self.id();
        let narrow = Stmt::Narrow { trace: None,
            id: nid,
            local: nar.clone(),
            ty: arm_ty.clone(),
            from: Place { root: tmp.clone(), steps: Vec::new() },
            from_ty: subj_ty.clone(),
            because: Justification::Cond { branch: tid, arm: 0 },
        };
        let read_arm = Expr { ty: arm_ty, span, kind: ExprKind::Read { place: Place { root: nar, steps: Vec::new() }, consume: false, moved: false } };
        let cmp = Expr { ty: bool_ty.clone(), span, kind: ExprKind::Op { op: Op::Eq, args: vec![read_arm, value] } };
        let present = Block { stmts: vec![narrow], value: Some(Box::new(cmp)), span };
        // `test && present`, as a branch (the narrow holds only in the arm).
        let bid = self.id();
        let eq = Expr {
            ty: bool_ty.clone(),
            span,
            kind: ExprKind::Branch {
                id: bid,
                arms: vec![(test, present)],
                otherwise: Some(Block { stmts: Vec::new(), value: Some(Box::new(Expr { ty: bool_ty.clone(), span, kind: ExprKind::Bool(false) })), span }),
            },
        };
        let result = match op {
            BinaryOp::NotEq => Expr { ty: ty.clone(), span, kind: ExprKind::Op { op: Op::Not, args: vec![eq] } },
            _ => eq,
        };
        self.block_expr(binds, result, span)
    }

    /// [op-arm-eq] The value side of an arm comparison, evaluated where it
    /// is written: a literal is its own value, and so is a read when the
    /// subject is a read too (neither side has an effect the order could
    /// show); anything else is bound to a temporary in `binds`, so it runs
    /// in written order and whether or not the arm matches.
    fn compared_value(&mut self, value_ast: &AExpr, subject_reads: bool, binds: &mut Vec<Stmt>) -> Expr {
        let value = self.expr(value_ast);
        let literal = |e: &Expr| matches!(e.kind, ExprKind::Int(_) | ExprKind::Long(_) | ExprKind::Float(_) | ExprKind::Double(_) | ExprKind::Bool(_) | ExprKind::Char(_) | ExprKind::Str(_));
        let constant = literal(&value) || matches!(&value.kind, ExprKind::Op { op: Op::Neg, args } if args.len() == 1 && literal(&args[0]));
        if constant || (subject_reads && is_ast_place(value_ast)) {
            return value;
        }
        let local = self.fresh("__cmpv");
        let id = self.id();
        let ty = value.ty.clone();
        binds.push(Stmt::Let { id, local: local.clone(), ty: ty.clone(), value });
        Expr { ty, span: value_ast.span(), kind: ExprKind::Read { place: Place { root: local, steps: Vec::new() }, consume: false, moved: false } }
    }

    // ------------------------------------------------------------- calls --

    pub(crate) fn type_args_of(&mut self, span: Span) -> Vec<Ty> {
        match self.ctx.checked.call(self.key(span)).map(|c| &c.callee) {
            Some(CalleeKind::Fn { decl, type_args }) => {
                // [throw-row] A parameter the callee throws is bound as a throw types its message, so a
                // whole union of one arm it is bound to keeps its declaration where it is passed on.
                let thrown = self.thrown_params(*decl);
                let mut out = self.call_type_args(type_args);
                for (i, t) in type_args.iter().enumerate() {
                    if thrown.get(i).copied().unwrap_or(false) {
                        out[i] = self.local_links(crate::ir::build::erased::erase_message(t));
                    }
                }
                out
            }
            Some(CalleeKind::Member { type_args, .. }) => self.call_type_args(type_args),
            _ => Vec::new(),
        }
    }

    /// [throw-row] Which of a top-level fn's type parameters, in order, its `Throw` names.
    fn thrown_params(&self, decl: DeclId) -> Vec<bool> {
        let Some(l) = self.ctx.resolution.decls.loc(decl) else { return Vec::new() };
        let Some(ast::Item::Fn(f)) = self.ctx.program.modules[l.file].items.get(l.item) else { return Vec::new() };
        let Some(message) = self.ctx.checked.effects_taken_by(l.file, f).and_then(|es| es.iter().find(|e| crate::types::is_throw_effect(e))).and_then(|e| match e.strip_quals() {
            Ty::Named { args, .. } => args.first(),
            _ => None,
        }) else {
            return Vec::new();
        };
        let named: Vec<String> = match message {
            Ty::Var(v) => vec![v.clone()],
            Ty::Free { members, .. } => members.iter().filter_map(|m| if let Ty::Var(v) = m { Some(v.clone()) } else { None }).collect(),
            _ => Vec::new(),
        };
        f.generics.iter().map(|g| named.contains(&g.name)).collect()
    }

    /// [option] A call that instantiates a `T?` of its callee's signature at an optional
    /// `T`: the callee's `T?` is a nested optional there, which a backend's one level of
    /// `None` would flatten.
    fn refuse_nested_instance(&mut self, decl: &ast::FnDecl, key: crate::check::Key, span: Span) {
        if self.ctx.gate.nested_options {
            return;
        }
        let Some(CalleeKind::Fn { type_args, decl: callee }) = self.ctx.checked.call(key).map(|c| &c.callee) else { return };
        // A std callee whose own signature nests (`flat<T>(t: T??)`) makes one at every `T`, and
        // is left out of the output (a program's own is refused at its signature).
        if callee.module().is_std_rooted() && crate::ir::build::decls::signature_nests(self.ctx, decl) {
            let what = format!("calling `{}`, whose signature holds a nested optional,", decl.name.name);
            self.error(span, messages::option_nested_not_yet(&what));
            return;
        }
        // Every type variable the callee's code holds under `?`: its signature's, its body's and
        // its generic callees' (`let y: T? = x` inside it makes one at an optional `T`).
        let optional_over = self.ctx.option_vars(*callee);
        let hit = decl.generics.iter().zip(type_args).find(|(g, t)| optional_over.contains(&g.name) && t.may_be_none());
        if let Some((g, t)) = hit {
            let what = format!("calling `{}` with `{}` = `{t}`, which makes the `{}?` its code holds a nested optional,", decl.name.name, g.name, g.name);
            self.error(span, messages::option_nested_not_yet(&what));
        }
    }

    /// [call-type-args] A call's type arguments as the IR carries them:
    /// erased, their links naming the body's locals by their IR names.
    pub(crate) fn call_type_args(&self, tys: &[Ty]) -> Vec<Ty> {
        self.ctx.ir_tys(tys).into_iter().map(|t| self.local_links(t)).collect()
    }

    /// [proj-root-slot] What the call at `key` bound each of its callee's
    /// root slots to (`Checked::root_bindings`), the links naming the body's
    /// locals by their IR names.
    pub(crate) fn root_bindings_at(&self, key: crate::check::Key) -> Vec<crate::check::RootBinding> {
        let Some(bs) = self.ctx.checked.root_bindings.get(&key) else { return Vec::new() };
        bs.iter()
            .map(|b| crate::check::RootBinding {
                link: self.local_links(super::super::erased::erase(&b.link)),
                held_roots: self.local_links(super::super::erased::erase(&b.held_roots)),
                arms: b.arms.as_ref().map(|a| self.local_links(super::super::erased::erase(a))),
                ..b.clone()
            })
            .collect()
    }

    /// [implicit-resolve] The arguments filling a callee's implicit
    /// positions, by the key the checker recorded them at.
    pub(crate) fn implicit_args_keyed(&mut self, key: crate::check::Key, at: Span) -> Vec<Expr> {
        let Some(filled) = self.ctx.checked.implicit_args.get(&key).cloned() else { return Vec::new() };
        self.implicit_list(&filled, &[], at)
    }

    fn implicit_list(&mut self, filled: &[ImplicitArg], named: &[ast::NamedArg], at: Span) -> Vec<Expr> {
        let mut out = Vec::new();
        for arg in filled {
            match arg {
                ImplicitArg::Given { name, .. } => match named.iter().find(|a| a.name.name == *name) {
                    Some(a) => out.push(self.expr(&a.value)),
                    None => out.push(unsupported(Ty::Unknown, at, format!("given implicit `{name}` without a value"))),
                },
                // [implicit-forward] The enclosing fn's implicit, by its local.
                ImplicitArg::Forwarded { name, adapt } => match self.lookup(name).map(|b| (b.local.clone(), b.ty.clone())) {
                    Some((l, ty)) => {
                        let value = Expr { ty, span: at, kind: ExprKind::FnValue(FnRef::Local(l)) };
                        // [effect-var] Called with the callee's packs.
                        match adapt {
                            Some(a) => out.push(self.pack_adapter(value, &a.slots, &a.at, at)),
                            None => out.push(value),
                        }
                    }
                    None => {
                        self.error(at, messages::implicit_forward_lower_not_in_scope(name));
                        out.push(unsupported(Ty::Unknown, at, "forwarded implicit"));
                    }
                },
                ImplicitArg::Resolved { key, nested, adapt: Some(adapt), .. } => {
                    let e = self.implicit_adapter(*key, nested, adapt, at);
                    out.push(e);
                }
                ImplicitArg::Resolved { key, nested, want, .. } => {
                    let id = *key;
                    // [union-arm-reading] A fill whose parameter takes the payload, at a position
                    // that hands it one arm held as its union: called through a lambda that reads
                    // the payload out.
                    let unwraps: Vec<Option<Ty>> = match (want.strip_quals(), self.ctx.fn_by_key(id)) {
                        (Ty::Fn { params, .. }, Some(d)) => {
                            let declared: Vec<&ast::Param> = d.params.iter().filter(|p| !p.implicit).collect();
                            params
                                .iter()
                                .enumerate()
                                .map(|(i, p)| {
                                    p.strip_quals().tagged_arm()?;
                                    let t = declared.get(i).and_then(|dp| self.ctx.checked.written_types.get(&crate::check::written_type_key(&dp.ty)))?;
                                    (!crate::check::slot_takes_arm(p, t)).then(|| p.clone())
                                })
                                .collect()
                        }
                        _ => Vec::new(),
                    };
                    let want = self.ctx.ir_ty(want);
                    if unwraps.iter().any(Option::is_some) {
                        let (params, ret) = match want.strip_quals() {
                            Ty::Fn { params, ret, .. } => (params.clone(), (**ret).clone()),
                            _ => (Vec::new(), Ty::Unknown),
                        };
                        let ps: Vec<Param> = params.iter().enumerate().map(|(i, t)| Param { local: Local(format!("__i{i}_")), ty: t.clone(), mode: PassMode::Lent, variadic: false, check: None, span: at }).collect();
                        let mut args: Vec<Expr> = ps
                            .iter()
                            .zip(&unwraps)
                            .map(|(p, u)| {
                                let read = Expr { ty: p.ty.clone(), span: at, kind: ExprKind::Read { place: Place { root: p.local.clone(), steps: Vec::new() }, consume: false, moved: false } };
                                match u {
                                    Some(from) => apply_convert(&crate::check::Convert { steps: vec![crate::check::ConvertStep::UnwrapArm { from: from.clone() }] }, read, at),
                                    None => read,
                                }
                            })
                            .collect();
                        args.extend(self.implicit_list(nested, &[], at));
                        let call = Expr { ty: ret.clone(), span: at, kind: ExprKind::Call { site: self.call_site(at), target: FnRef::Decl(id), type_args: Vec::new(), root_bindings: Vec::new(), args, moved: false } };
                        out.push(Expr { ty: want, span: at, kind: ExprKind::Lambda { params: ps, ret, body: Block { stmts: Vec::new(), value: Some(Box::new(call)), span: at }, captures: Vec::new() } });
                        continue;
                    }
                    // [effect-var] A fn whose effect variables nothing binds
                    // here (the position performs nothing) is handed an
                    // empty pack for each; one the position calls with the
                    // instances it takes, one by one, is passed as it is.
                    let own_vars = self.ctx.fn_by_key(id).is_some_and(|d| !d.effect_generics.is_empty());
                    let packs = if own_vars { self.fn_taken(id).map(|t| crate::threaded_effects(&t).len()).unwrap_or(0) } else { 0 };
                    if nested.is_empty() && packs == 0 {
                        out.push(Expr { ty: want, span: at, kind: ExprKind::FnValue(FnRef::Decl(id)) });
                    } else {
                        // [implicit-recursive] a fn with implicits of its own
                        // is passed as a lambda that fills them.
                        let (params, ret) = match want.strip_quals() {
                            Ty::Fn { params, ret, .. } => (params.clone(), (**ret).clone()),
                            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => (Vec::new(), Ty::Unknown),
                            _ => (Vec::new(), Ty::Unknown),
                        };
                        let ps: Vec<Param> = params.iter().enumerate().map(|(i, t)| Param { local: Local(format!("__i{i}_")), ty: t.clone(), mode: PassMode::Lent, variadic: false, check: None, span: at }).collect();
                        let mut args: Vec<Expr> = (0..packs).map(|_| Expr { ty: Ty::Tuple(Vec::new()), span: at, kind: ExprKind::Tuple(Vec::new()) }).collect();
                        args.extend(ps.iter().map(|p| Expr { ty: p.ty.clone(), span: at, kind: ExprKind::Read { place: Place { root: p.local.clone(), steps: Vec::new() }, consume: false, moved: false } }));
                        args.extend(self.implicit_list(nested, &[], at));
                        let call = Expr { ty: ret.clone(), span: at, kind: ExprKind::Call { site: self.call_site(at), target: FnRef::Decl(id), type_args: Vec::new(), root_bindings: Vec::new(), args, moved: false } };
                        out.push(Expr { ty: want, span: at, kind: ExprKind::Lambda { params: ps, ret, body: Block { stmts: Vec::new(), value: Some(Box::new(call)), span: at }, captures: Vec::new() } });
                    }
                }
                ImplicitArg::OriginNext { next_fn, .. } => {
                    let id = *next_fn;
                    out.push(Expr { ty: Ty::Unknown, span: at, kind: ExprKind::FnValue(FnRef::Decl(id)) });
                }
                ImplicitArg::Member { interface, index, instance, nested, want, .. } => {
                    out.push(self.member_value(*interface, *index, instance, nested, want, at));
                }
                // [interp-union] The lambda over the union whose body is
                // the call dispatched over its arms.
                ImplicitArg::Arms { arms, want, .. } => {
                    let want = self.ctx.ir_ty(want);
                    let Ty::Fn { params, ret, .. } = want.strip_quals().clone() else {
                        out.push(unsupported(want, at, "dispatched fill"));
                        continue;
                    };
                    let p = Param { local: self.fresh("__u"), ty: params[0].clone(), mode: PassMode::Lent, variadic: false, check: None, span: at };
                    let read = Expr { ty: p.ty.clone(), span: at, kind: ExprKind::Read { place: Place { root: p.local.clone(), steps: Vec::new() }, consume: false, moved: false } };
                    let body = self.arm_switch(read, arms, (*ret).clone(), at);
                    out.push(Expr { ty: want, span: at, kind: ExprKind::Lambda { params: vec![p], ret: *ret, body: Block { stmts: Vec::new(), value: Some(Box::new(body)), span: at }, captures: Vec::new() } });
                }
            }
        }
        out
    }

    /// [effect-var] [implicit-group] A declared fn filling an implicit the
    /// callee calls with its effect variables' packs (`?Next<It, T, [E]>`):
    /// a lambda taking the slots and the position's parameters, which hands
    /// the fn the effects it performs — grouped into its own packs, where it
    /// has effect variables of its own — then the arguments, then its own
    /// implicits [implicit-recursive].
    fn implicit_adapter(&mut self, id: crate::DeclId, nested: &[ImplicitArg], adapt: &crate::check::ImplicitAdapt, span: Span) -> Expr {
        let Ty::Fn { params, ret, contract, .. } = self.ctx.ir_ty(&adapt.at).strip_quals().clone() else {
            return unsupported(Ty::Unknown, span, "implicit adapter");
        };
        let (mut ps, stmts, bound) = self.slot_params(&adapt.slots, "__fx", span);
        let mut effects: Vec<Expr> = Vec::new();
        for t in self.ctx.ir_tys(&adapt.own) {
            let Some((_, l)) = bound.iter().find(|(b, _)| *b == t) else {
                self.error(span, messages::fn_effects_lower_adapter_effect(&t));
                return unsupported(Ty::Unknown, span, "implicit adapter");
            };
            effects.push(Expr { ty: t.clone(), span, kind: ExprKind::Read { place: Place { root: l.clone(), steps: Vec::new() }, consume: false, moved: false } });
        }
        let mut args: Vec<Expr> = if adapt.packs.is_empty() {
            effects
        } else {
            let mut it = effects.into_iter();
            let mut grouped = Vec::new();
            for &n in &adapt.packs {
                let items: Vec<Expr> = it.by_ref().take(n).collect();
                if n == 1 && items.len() == 1 {
                    grouped.extend(items);
                    continue;
                }
                let ty = crate::types::effect_pack_ty(&items.iter().map(|e| e.ty.clone()).collect::<Vec<_>>());
                grouped.push(Expr { ty, span, kind: ExprKind::Tuple(items) });
            }
            grouped
        };
        for (i, t) in params.iter().enumerate() {
            let l = Local(format!("__a{i}_"));
            let mode = match contract.as_ref().and_then(|c| c.get(i)) {
                Some(c) if !c.kept => PassMode::Moved,
                Some(c) if c.mutable => PassMode::LentMut,
                _ => PassMode::Lent,
            };
            ps.push(Param { local: l.clone(), ty: t.clone(), mode, variadic: false, check: None, span });
            args.push(Expr { ty: t.clone(), span, kind: ExprKind::Read { place: Place { root: l, steps: Vec::new() }, consume: mode == PassMode::Moved, moved: false } });
        }
        args.extend(self.implicit_list(nested, &[], span));
        let call = Expr { ty: (*ret).clone(), span, kind: ExprKind::Call { site: self.call_site(span), target: FnRef::Decl(id), type_args: Vec::new(), root_bindings: Vec::new(), args, moved: false } };
        let flat: Vec<Ty> = adapt.slots.iter().flat_map(|s| s.effects().to_vec()).collect();
        let ty = Ty::Fn { params, ret: ret.clone(), contract, effects: self.ctx.ir_tys(&flat) };
        Expr { ty, span, kind: ExprKind::Lambda { params: ps, ret: *ret, body: Block { stmts, value: Some(Box::new(call)), span }, captures: Vec::new() } }
    }

    /// [effect-member-overload] [fn-value] An effect's member as a value (R10
    /// D3): a closure over the instance in scope that calls the member through
    /// it — so it carries its handler, and its type is the position's, with no
    /// effects of its own. Its own implicits follow the arguments, as at a
    /// member call [implicit-recursive].
    pub(crate) fn member_value(&mut self, interface: DeclId, index: usize, instance: &Instance, nested: &[ImplicitArg], want: &Ty, at: Span) -> Expr {
        let want = self.ctx.ir_ty(want);
        let (params, ret, contract) = match want.strip_quals() {
            Ty::Fn { params, ret, contract, .. } => (params.clone(), (**ret).clone(), contract.clone()),
            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => (Vec::new(), Ty::Unknown, None),
            _ => (Vec::new(), Ty::Unknown, None),
        };
        let instance = self.effect_instance(instance, at);
        let captures: Vec<Capture> = match &instance.through_arm().kind {
            ExprKind::Read { place, .. } => vec![Capture { local: place.root.clone(), consumed: false, mutable: false }],
            _ => Vec::new(),
        };
        let ps: Vec<Param> = params
            .iter()
            .enumerate()
            .map(|(i, t)| {
                let mode = match contract.as_ref().and_then(|c| c.get(i)) {
                    Some(c) if !c.kept => PassMode::Moved,
                    Some(c) if c.mutable => PassMode::LentMut,
                    _ => PassMode::Lent,
                };
                Param { local: Local(format!("__m{i}_")), ty: t.clone(), mode, variadic: false, check: None, span: at }
            })
            .collect();
        let mut args: Vec<Expr> = ps
            .iter()
            .map(|p| Expr { ty: p.ty.clone(), span: at, kind: ExprKind::Read { place: Place { root: p.local.clone(), steps: Vec::new() }, consume: matches!(p.mode, PassMode::Moved), moved: false } })
            .collect();
        args.extend(self.implicit_list(nested, &[], at));
        let call = Expr { ty: ret.clone(), span: at, kind: ExprKind::MemberCall { site: self.call_site(at), instance: Box::new(instance), member: MemberRef { interface, index }, type_args: Vec::new(), root_bindings: Vec::new(), args } };
        Expr { ty: want, span: at, kind: ExprKind::Lambda { params: ps, ret, body: Block { stmts: Vec::new(), value: Some(Box::new(call)), span: at }, captures } }
    }

    /// [fn-effects] The effects the fn declaration `k` takes, at its name.
    fn fn_taken(&self, k: crate::DeclId) -> Option<Vec<Ty>> {
        let file = self.ctx.resolution.decls.loc(k)?.file;
        let decl = self.ctx.fn_by_key(k)?;
        self.ctx.checked.effects_taken_by(file, decl).cloned()
    }

    /// [effect-instance] The local the instance the checker named is
    /// reached through: its binding's, by binder and type — the innermost,
    /// where an inferred lambda's parameter stands for it.
    pub(crate) fn effect_instance(&mut self, want: &Instance, span: Span) -> Expr {
        let ty = self.ctx.ir_ty(&want.ty);
        let found = self.effect_env.iter().rev().find(|(i, _)| i.binder == want.binder && i.ty == ty).map(|(_, l)| l.clone());
        match found {
            Some(l) => Expr { ty, span, kind: ExprKind::Read { place: Place { root: l, steps: Vec::new() }, consume: false, moved: false } },
            None => {
                self.error(span, messages::effect_available_lower_no_instance(&ty));
                unsupported(ty, span, "effect instance")
            }
        }
    }

    /// [call-resolve] [implicit-same-name] The local a call through a fn
    /// value goes through, by the name the checker recorded (an implicit's
    /// own local where several share a name); refused when nothing in scope
    /// has it.
    fn local_callee(&mut self, local: &str, span: Span) -> Option<Local> {
        match self.lookup(local) {
            Some(b) => Some(b.local.clone()),
            None => {
                self.error(span, messages::call_resolve_lower_unknown_local(&local));
                None
            }
        }
    }

    /// [effect-instance] The instances a call passes ahead of its arguments,
    /// the throw effect left out [throw].
    fn leading_instances(&mut self, passed: &[Instance], span: Span) -> Vec<Expr> {
        let key = self.key(span);
        self.leading_instances_at(key, passed, span)
    }

    /// [effect-var] As [`Self::leading_instances`], for the call the checker
    /// keyed at `key` (a `for`'s synthetic one).
    fn leading_instances_at(&mut self, key: crate::check::Key, passed: &[Instance], span: Span) -> Vec<Expr> {
        let reads: Vec<Expr> = passed.iter().filter(|i| !crate::types::is_throw_effect(&i.ty)).map(|i| self.effect_instance(i, span)).collect();
        self.group_packs(reads, key, span)
    }

    /// [actor-sent] `send(to, m)`: the send of the member `m` is a
    /// message of, with `m`'s fields as its arguments (`forward_stmts`).
    /// Inside a handler generic over its face the effect is not known yet:
    /// the call stays, and the instantiation lowers it
    /// (`actors::lower_forwards`).
    fn message_send(&mut self, decl: DeclId, type_args: Vec<Ty>, to: &AExpr, m: &AExpr, ty: Ty, span: Span) -> Expr {
        let to = self.expr(to);
        // [actor-message] The message's own type, before erasure: narrowed to part of its protocol it
        // holds some of the arms.
        let held = match self.ctx.checked.ty_of(self.file_idx, m.span()) {
            Some(Ty::Subset { arms, ceiling, .. }) if arms.len() < ceiling.info.arms.len() => Some(arms.iter().collect::<Vec<usize>>()),
            _ => None,
        };
        let m = self.expr(m);
        if crate::ir::build::actors::addr_effect_key(&to.ty).is_none() {
            return Expr { ty, span, kind: ExprKind::Call { site: self.call_site(span), target: FnRef::Decl(decl), type_args, root_bindings: Vec::new(), args: vec![to, m], moved: false } };
        }
        // Named after the call's own position, so two sends in one body bind
        // locals of their own (Kotlin refuses a redeclared `val`).
        let at = span.start;
        let mut n = 0u32;
        let mut fresh = |base: &str| {
            n += 1;
            Local(format!("{base}~f{at}_{n}"))
        };
        let mut ids: Vec<NodeId> = (0..64).map(|_| self.id()).collect();
        let mut id = || ids.pop().unwrap_or(NodeId(u32::MAX - 2));
        match crate::ir::build::actors::forward_stmts(self.ctx, self.file_idx, to, m, span, held, &mut fresh, &mut id) {
            Ok(stmts) => {
                // Statements ahead of the one the call is in, as every
                // lowering that needs them makes them.
                self.pending.extend(stmts);
                Expr { ty, span, kind: ExprKind::Unit }
            }
            Err(what) => unsupported(ty, span, what),
        }
    }

    /// [throw] `throw(m)` and `throw(m, cause = r)`.
    ///
    /// [error-trace-continue] A message that is exactly the removed arm of a pick (`r ?: throw(_)`)
    /// continues the trace of that arm's `Result`; any other message starts one. The arm's
    /// local is named here and resolved to the trace its narrowing binds by `ir::trace::bind_traces`.
    ///
    /// [error-trace-cause] A `cause` that is a place of locals and fields is read where it is; any
    /// other (a call, a `try`, an indexed element) is evaluated once into a compiler local, after
    /// the message, and that local is read.
    fn throw_call(&mut self, args: &[AExpr], named: &[ast::NamedArg], span: Span) -> Expr {
        let ty = self.ty_of(span);
        let Some(a) = args.first() else {
            return unsupported(ty, span, "throw without a message");
        };
        let mut m = self.expr(a);
        // [throw-row] A whole union of one arm is thrown as that member, marked as a row's member is
        // (`erase_message`), though its value is its payload.
        if let Some(t) = self.ctx.checked.ty_of(self.file_idx, a.span()) {
            let marked = crate::ir::build::erased::erase_message(t);
            if marked != m.ty && crate::types::same_repr(marked.strip_quals(), m.ty.strip_quals()) {
                m.ty = marked.qualify(m.ty.quals().to_vec());
            }
        }
        let origin = match (a, &m.through_arm().kind) {
            (AExpr::Ident(id), ExprKind::Read { place, .. }) if salvo_syntax::desugar::is_pick_rest(&id.name) && place.steps.is_empty() => {
                crate::ir::ThrowOrigin::Continue(crate::ir::TraceSource::Local(place.root.clone()))
            }
            _ => crate::ir::ThrowOrigin::Fresh,
        };
        let mut prelude: Vec<Stmt> = Vec::new();
        let cause = named.iter().find(|n| n.name.name == "cause").map(|n| match self.index_free_place(&n.value) {
            Some(p) => crate::ir::TraceSource::Place(p),
            None => {
                // The message first, then the cause, as written: both bound before the throw reads them.
                let held = self.fresh("__thrown");
                let hid = self.id();
                let mty = m.ty.clone();
                let read = Expr { ty: mty.clone(), span, kind: ExprKind::Read { place: Place { root: held.clone(), steps: Vec::new() }, consume: false, moved: false } };
                let moved = std::mem::replace(&mut m, read);
                prelude.push(Stmt::Let { id: hid, local: held, ty: mty, value: moved });
                self.consume_if_owned(&mut m);
                let value = self.expr(&n.value);
                let local = self.fresh("__cause");
                let cid = self.id();
                prelude.push(Stmt::Let { id: cid, local: local.clone(), ty: value.ty.clone(), value });
                crate::ir::TraceSource::Local(local)
            }
        });
        let site = self.site(if matches!(origin, crate::ir::ThrowOrigin::Fresh) { HopKind::Thrown } else { HopKind::Rethrown }, span);
        let throw = Expr { ty: Ty::Never, span, kind: ExprKind::Throw { message: Box::new(m), origin, cause, site } };
        if prelude.is_empty() {
            throw
        } else {
            self.block_expr(prelude, throw, span)
        }
    }

    /// [error-trace-cause] The place `e` names when it is one of locals and fields only, read as
    /// stored: `r`, `a.r`. An indexed element and any computed value name none.
    fn index_free_place(&mut self, e: &AExpr) -> Option<Place> {
        fn plain(e: &AExpr) -> bool {
            match e {
                AExpr::Ident(_) => true,
                AExpr::Field { base, .. } | AExpr::TupleIndex { base, .. } => plain(base),
                _ => false,
            }
        }
        if !plain(e) {
            return None;
        }
        let mut p = self.stored_place_of(e)?;
        // A narrowing alias reads its storage: the place a narrowing was made from.
        if let Some((root, _)) = self.storage.get(&p.root) {
            p.root = root.clone();
        }
        Some(p)
    }

    fn call(&mut self, callee: &AExpr, args: &[AExpr], named: &[ast::NamedArg], span: Span) -> Expr {
        let ty = self.ty_of(span);
        let key = self.key(span);
        let checked = self.ctx.checked;
        let (callee_kind, dot) = match checked.call(key) {
            Some(c) => (Some(c.callee.clone()), c.dot),
            None => (None, false),
        };
        let leading: Option<Vec<Instance>> = checked.effects_passed.get(&key).and_then(EffectsPassed::leading).cloned();
        // [qual-whynot] `InRange.qualifies(n, 1, 65535)`: a qualifier's own fn.
        if let Some(CalleeKind::QualMember { qualifier: q, member, of }) = callee_kind.clone() {
            let subject = match &of {
                Some(base) => Ty::named(base.clone()),
                None => Ty::Unknown,
            };
            let mut a: Vec<Expr> = match &leading {
                // [effect-instance] its effects lead, as at any call.
                Some(effs) => self.leading_instances(effs, span),
                None => Vec::new(),
            };
            a.extend(args.iter().map(|x| self.expr(x)));
            return match self.qual_fn_ref(&q, &subject, &member) {
                Some(target) => Expr { ty, span, kind: ExprKind::Call { site: self.call_site(span), target: FnRef::Decl(target), type_args: Vec::new(), root_bindings: Vec::new(), args: a, moved: false } },
                None => unsupported(ty, span, format!("`{q}.{member}`")),
            };
        }
        // [tag-ir] `Good(x)` is `Good x`.
        if let (Some(CalleeKind::Tag), [payload]) = (&callee_kind, args) {
            let tag = match callee {
                AExpr::Ident(id) => id.name.clone(),
                _ => String::new(),
            };
            return self.tagged(&tag, payload, span);
        }
        // [throw] `throw(m)`.
        if let Some(CalleeKind::Throw) = callee_kind {
            return self.throw_call(args, named, span);
        }
        // [actor-use-addr] a send to an actor through an addr.
        if let Some(CalleeKind::Fn { decl, type_args }) = &callee_kind {
            // [actor-sent] `send(to, m)`: the message's own send.
            if crate::ir::build::actors::is_forward(decl) && args.len() == 2 {
                let type_args = self.call_type_args(type_args);
                return self.message_send(*decl, type_args, &args[0], &args[1], ty, span);
            }
        }
        if let Some(CalleeKind::Send { interface, index, .. }) = callee_kind.clone() {
            if let AExpr::Field { base, .. } = callee {
                let addr = self.expr(base);
                let a: Vec<Expr> = args.iter().map(|x| self.expr(x)).collect();
                return Expr { ty, span, kind: ExprKind::Send { addr: Box::new(addr), member: MemberRef { interface, index }, args: a } };
            }
        }
        // [handler-own-call] A bare call of the handler's own member: inline.
        if let Some(CalleeKind::OwnCall { member, decl }) = callee_kind.clone() {
            let all_args: Vec<&AExpr> = args.iter().collect();
            let own = self.ctx.fn_by_key(decl);
            let (mut lowered, prelude) = self.args_for(own.map(|d| Callee::Fn(decl, d)), &all_args, named, span);
            lowered.extend(self.implicit_list(&checked.implicit_args.get(&key).cloned().unwrap_or_default(), named, span));
            let call = Expr { ty, span, kind: ExprKind::OwnCall { site: self.call_site(span), member, args: lowered } };
            return if prelude.is_empty() { call } else { self.block_expr(prelude, call, span) };
        }
        if let Some(CalleeKind::OwnSend { member }) = callee_kind.clone() {
            // [fn-uniform] `x.k(a)` reaching a servant send is `k(x, a)`.
            let mut a: Vec<Expr> = Vec::with_capacity(args.len() + 1);
            if let (true, AExpr::Field { base, .. }) = (dot, callee) {
                a.push(self.expr(base));
            }
            a.extend(args.iter().map(|x| self.expr(x)));
            return Expr { ty, span, kind: ExprKind::SelfSend { member, args: a } };
        }
        // [fn-uniform] A uniform call: the receiver is the first argument.
        // A member call through a field [fn-member-call] is the computed
        // callee `(x.f)(args)` below.
        let mut all_args: Vec<&AExpr> = Vec::with_capacity(args.len() + 1);
        if dot {
            if let AExpr::Field { base, .. } = callee {
                all_args.push(base);
            }
        }
        // [fn-overload-at] [effect-at] the dot form of a scoped name: the
        // receiver is the first argument.
        if let AExpr::Scoped { base: Some(base), .. } = callee {
            all_args.push(base);
        }
        all_args.extend(args.iter());
        // [union-arm-reading] A fn value held as one arm of its union is called through its
        // unwrap: a computed callee.
        let mut held_fn = false;
        if let (AExpr::Ident(_), Some(CalleeKind::Local { .. })) = (callee, &callee_kind) {
            self.require_unwrap(callee, "a call of a fn value");
            held_fn = self.ctx.checked.expr_ty.get(&self.key(callee.span())).is_some_and(|t| t.strip_quals().tagged_arm().is_some());
        }
        if !matches!(callee_kind, Some(CalleeKind::Field { .. })) && !held_fn {
            if let Some(call) = self.call_named(all_args.clone(), named, span, ty.clone()) {
                return call;
            }
        }
        // A computed callee: a lambda or fn value expression, or a fn-typed
        // field [fn-member-call].
        self.require_unwrap(callee, "a call of a fn value");
        let mut target = self.expr(callee);
        // [fn-once] [union-arm-reading] A `once` fn held as an arm is called through its
        // unwrap, and the call is the move of the local it is read from.
        if held_fn && self.ctx.checked.move_at(key).takes_root {
            self.consume_if_owned(&mut target);
        }
        let tmp = self.fresh("__callee");
        let id = self.id();
        // [effect-var] A struct's fn field over its effect variable takes the
        // variable's pack: the local holding it is typed so.
        let tt = match self.ctx.checked.effect_packs.get(&key) {
            Some(packs) if matches!(callee_kind, Some(CalleeKind::Field { .. })) => pack_fn_ty(&target.ty, packs),
            _ => target.ty.clone(),
        };
        // [fn-effects] As through a local: the effects the value performs are
        // its leading arguments (found beside B1 census D19, 2026-10-27 — a
        // computed callee with effects had none passed, and both target
        // compilers refused the call).
        let mut a: Vec<Expr> = match leading {
            Some(effs) => self.leading_instances(&effs, span),
            None => Vec::new(),
        };
        let rest: Vec<Expr> = all_args.iter().map(|x| self.expr(x)).collect();
        // [fn-contract] The checker applied the value's contract here too
        // (B1 census D19): a consumed position consumes its place.
        a.extend(self.mark_consumed_by_contract(rest, &key));
        let call = Expr { ty: ty.clone(), span, kind: ExprKind::Call { site: self.call_site(span), target: FnRef::Local(tmp.clone()), type_args: Vec::new(), root_bindings: Vec::new(), args: a, moved: false } };
        self.block_expr(vec![Stmt::Let { id, local: tmp, ty: tt, value: target }], call, span)
    }

    /// A call by name with its arguments in hand: to an effect's member, through
    /// a fn-typed local or the fn's own implicit, or to a declaration — as the
    /// checker resolved the node at `span`. `None` when it recorded none of
    /// them (a computed callee). [op-equality] [op-order] A comparison
    /// operator is lowered through here as the call it names.
    fn call_named(&mut self, all_args: Vec<&AExpr>, named: &[ast::NamedArg], span: Span, ty: Ty) -> Option<Expr> {
        let key = self.key(span);
        let checked = self.ctx.checked;
        let callee = checked.call(key).map(|c| c.callee.clone());
        let implicits = checked.implicit_args.get(&key).cloned().unwrap_or_default();
        let passed = checked.effects_passed.get(&key);
        let (receiver, leading) = (passed.and_then(EffectsPassed::receiver).cloned(), passed.and_then(EffectsPassed::leading).cloned());
        // [effect-dispatch]
        if let Some(CalleeKind::Member { effect, interface, index, type_args }) = &callee {
            let interface = *interface;
            let Some(receiver) = receiver else {
                self.error(span, messages::effect_available_lower_no_instance(&Ty::named(effect.clone())));
                return Some(unsupported(ty, span, "member call"));
            };
            let instance = self.effect_instance(&receiver, span);
            let decl = self.ctx.symbols.effects.get(effect.as_str()).copied();
            let member_decl = decl.and_then(|d| d.fns.get(*index));
            let (args_lowered, prelude) = self.args_for(member_decl.map(Callee::Member), &all_args, named, span);
            let mut lowered = args_lowered;
            lowered.extend(self.implicit_list(&implicits, named, span));
            let type_args = self.call_type_args(type_args);
            let root_bindings = self.root_bindings_at(key);
            let call = Expr { ty: ty.clone(), span, kind: ExprKind::MemberCall { site: self.call_site(span), instance: Box::new(instance), member: MemberRef { interface, index: *index }, type_args, root_bindings, args: lowered } };
            return Some(if prelude.is_empty() { call } else { self.block_expr(prelude, call, span) });
        }
        // A fn-typed local, or the fn's own implicit [call-resolve].
        if let Some(CalleeKind::Local { local, .. }) = &callee {
            let Some(local) = self.local_callee(local, span) else {
                return Some(unsupported(ty, span, "local call"));
            };
            // [fn-effects] the effects the fn value performs are its leading
            // arguments; the contract says how each position is taken.
            let mut a: Vec<Expr> = match leading {
                // [fn-effects] The instances the checker resolved for the call.
                Some(effs) => self.leading_instances(&effs, span),
                None => Vec::new(),
            };
            let rest: Vec<Expr> = all_args.iter().map(|x| self.expr(x)).collect();
            let rest = self.mark_consumed_by_contract(rest, &key);
            a.extend(rest);
            // [fn-once] [flow-use-after-move] A `once` local's call is its move.
            let moved = self.ctx.checked.move_at(key).takes_root;
            return Some(Expr { ty, span, kind: ExprKind::Call { site: self.call_site(span), target: FnRef::Local(local), type_args: Vec::new(), root_bindings: Vec::new(), args: a, moved } });
        }
        if let Some(CalleeKind::Fn { decl: k, .. }) = callee {
            let decl = self.ctx.fn_by_key(k);
            if let Some(d) = decl {
                self.refuse_nested_instance(d, key, span);
            }
            // Effects as values: the instances a callee declaring effects takes.
            let mut lowered: Vec<Expr> = match leading {
                Some(effs) => self.leading_instances(&effs, span),
                None => Vec::new(),
            };
            let (args_lowered, prelude) = self.args_for(decl.map(|d| Callee::Fn(k, d)), &all_args, named, span);
            // [effect-var] A handle passed as `eff[E]` is reordered into `E`'s
            // pack, whose effects keep one canonical order.
            let args_lowered = match decl {
                Some(d) if !d.effect_generics.is_empty() => self.reorder_effect_handles(d, args_lowered, span),
                _ => args_lowered,
            };
            lowered.extend(args_lowered);
            lowered.extend(self.implicit_list(&implicits, named, span));
            let type_args = self.type_args_of(span);
            let root_bindings = self.root_bindings_at(key);
            // [union-wire] What the call decodes admits beyond its type's codec.
            if let Some(allow) = self.ctx.checked.decode_allows.get(&key) {
                let file = self.ctx.program.files[self.file_idx].name.clone();
                let at = (file.clone(), span.node, span.expn, span.copy);
                let mut seen = self.ctx.wire_decode_seen.borrow_mut();
                seen.0.insert(key);
                let mut table = self.ctx.wire_decodes.borrow_mut();
                if table.get(&at).is_some_and(|have| have != allow) {
                    seen.1.push(format!("{file}: two `decode` calls at {} admit different subsets", span.start));
                }
                table.insert(at, allow.clone());
            }
            let call = Expr { ty: ty.clone(), span, kind: ExprKind::Call { site: self.call_site(span), target: FnRef::Decl(k), type_args, root_bindings, args: lowered, moved: false } };
            return Some(if prelude.is_empty() { call } else { self.block_expr(prelude, call, span) });
        }
        None
    }

    fn mark_consumed_by_contract(&mut self, mut args: Vec<Expr>, key: &crate::check::Key) -> Vec<Expr> {
        if let Some(contract) = self.ctx.checked.call(*key).and_then(|c| c.contract()) {
            for (a, c) in args.iter_mut().zip(contract) {
                if !c.kept {
                    self.consume_if_owned(a);
                }
            }
        }
        args
    }

    /// The arguments of a call against the callee's declared parameters: a
    /// place handed to a `Moved` parameter is consumed; a variadic tail is
    /// The arguments of a call against the callee's declared parameters,
    /// plus any `Stmt`s that must run before them (empty unless a default
    /// value reads an earlier parameter): a place handed to a `Moved`
    /// parameter is consumed; a variadic tail is one list argument.
    fn args_for(&mut self, callee: Option<Callee<'p>>, args: &[&AExpr], named: &[ast::NamedArg], span: Span) -> (Vec<Expr>, Vec<Stmt>) {
        let params: Option<&[ast::Param]> = callee.as_ref().map(|c| match c { Callee::Fn(_, d) => d.params.as_slice(), Callee::Member(m) => m.params.as_slice() });
        let fixed: Vec<&ast::Param> = params.map(|ps| ps.iter().filter(|p| !p.implicit).collect()).unwrap_or_default();
        let variadic_at = fixed.iter().position(|p| p.variadic);
        // [default-scope] A default is lowered in the file that declares it.
        let default_file = match &callee {
            Some(Callee::Fn(k, _)) => self.ctx.resolution.decls.loc(*k).map(|l| l.file),
            Some(Callee::Member(m)) => self.member_file(m),
            None => None,
        };
        // [fn-param-mode] The callee's modes, as the checker recorded them.
        let callee_id: Option<DeclId> = match &callee {
            Some(Callee::Fn(k, _)) => Some(*k),
            Some(Callee::Member(m)) => self.member_file(m).map(|f| self.ctx.checked.key_at(f, m.name.span).decl),
            None => None,
        };
        let modes: Option<&[PassMode]> = callee_id.and_then(|id| self.ctx.checked.param_modes_of(id));
        let mode_of = |p: &ast::Param| {
            let at = params.and_then(|ps| ps.iter().position(|x| std::ptr::eq(x, p)));
            let mode = modes.zip(at).and_then(|(ms, i)| ms.get(i).copied());
            debug_assert!(mode.is_some(), "[fn-param-mode] no mode recorded for `{}`", p.name.name);
            mode.unwrap_or(PassMode::Lent)
        };
        let mut out = Vec::new();
        let mut tail: Vec<Expr> = Vec::new();
        for (i, a) in args.iter().enumerate() {
            let is_tail = variadic_at.is_some_and(|v| i >= v);
            // [op-promote] An operator's operand, widened as the checker
            // recorded (only an operator's operands are ever promoted).
            let mut x = self.expr(a);
            let param = if is_tail { fixed.get(variadic_at.unwrap()) } else { fixed.get(i) };
            // [union-arm-reading] A variadic tail's element meets the element type of the array the
            // parameter writes.
            if let Some(p) = param.filter(|_| !matches!(a, AExpr::Spread { .. })) {
                self.require_arm_slot_in(a, &p.ty, is_tail, "an argument");
            }
            if let Some(p) = param {
                let mode = mode_of(p);
                // A variadic tail moves its elements only when the callee's
                // deduction consumes the parameter [fn-variadic].
                let tail_moves = is_tail
                    && match &callee {
                        Some(Callee::Fn(k, _)) => self.ctx.checked.deductions.get(&crate::check::Key::name_of(*k)).and_then(|ds| ds.iter().find(|d| d.param == p.name.name)).is_some_and(|d| !d.kept),
                        Some(Callee::Member(m)) => m.deductions.iter().flatten().any(|d| d.param_name().is_some_and(|n| n.name == p.name.name) && matches!(d.kind, ast::DeductionKind::Moved | ast::DeductionKind::Deferred)),
                        None => false,
                    };
                if (mode == PassMode::Moved && !is_tail) || tail_moves {
                    self.consume_if_owned(&mut x);
                }
            }
            if is_tail {
                if let AExpr::Spread { operand, .. } = a {
                    self.require_unwrap(operand, "a spread");
                }
                if matches!(a, AExpr::Spread { .. }) {
                    // `...xs` alone passes the array itself; among other
                    // elements it spreads into the tail.
                    let lone = args.len() == variadic_at.unwrap() + 1;
                    if lone {
                        out.push(x);
                        return (out, Vec::new());
                    }
                    let xt = x.ty.clone();
                    let xs = x.span;
                    tail.push(Expr { ty: xt, span: xs, kind: ExprKind::Spread { value: Box::new(x) } });
                } else {
                    tail.push(x);
                }
            } else {
                out.push(x);
            }
        }
        // [fn-param-default] Parameters the positional arguments did not
        // reach: fill each from a `name = value` argument if the call gave
        // one, else from the parameter's own default — lowered fresh here,
        // exactly as `struct_lit` lowers a field default at the construction
        // site. Only without a variadic (a variadic absorbs the tail, so no
        // fixed parameter is left unfilled).
        //
        // A default may read an **earlier** parameter. Re-lowering that
        // parameter's own argument expression a second time would be unsound
        // for anything with a side effect or an identity, so instead every
        // parameter up to the last one any default in this call mentions is
        // bound **once**, to a fresh local found by the parameter's name in a
        // pushed scope, before the defaults are lowered: an `Ident` inside a
        // default then resolves through the ordinary `lookup` path to a
        // `Read` of the bound local, exactly as it would inside the callee's
        // own body. The named values are lowered before the scope is pushed.
        // The resulting `Let`s are returned as a prelude the caller runs
        // ahead of the call (`Lower::block_expr`) — empty, and no scope
        // even pushed, when no default reads an earlier parameter, which is
        // the overwhelmingly common case.
        let mut prelude: Vec<Stmt> = Vec::new();
        if variadic_at.is_none() {
            let referenced: std::collections::HashSet<String> =
                fixed.iter().filter_map(|p| p.default.as_ref()).flat_map(mentioned_idents).collect();
            if !referenced.is_empty() {
                // The named values first, in the call's own scope: a name
                // they mention is the program's, never a parameter bound
                // below for a default to read (ROADMAP 0n: `f(1, c = a)`
                // read the parameter `a`).
                let mut by_name: Vec<Option<Expr>> = Vec::with_capacity(fixed.len());
                for (i, p) in fixed.iter().enumerate() {
                    let named_value = if i < args.len() { None } else { named.iter().find(|a| a.name.name == p.name.name) };
                    by_name.push(named_value.map(|a| self.expr(&a.value)));
                }
                // [deduce-same-call] Arguments are evaluated left to right, so
                // every one up to the last a default reads is bound, in
                // order, not only the ones read.
                let last = fixed.iter().rposition(|p| referenced.contains(p.name.name.as_str()));
                self.push_scope();
                for (i, p) in fixed.iter().enumerate() {
                    let mode = mode_of(p);
                    let at = if i < args.len() {
                        i // already lowered into `out[i]` above
                    } else {
                        let mut x = match (by_name[i].take(), &p.default) {
                            (Some(v), _) => v,
                            (None, Some(d)) => self.param_default(p, d, span, default_file),
                            (None, None) => continue, // a required gap — a checker error already
                        };
                        if mode == PassMode::Moved {
                            self.consume_if_owned(&mut x);
                        }
                        out.push(x);
                        out.len() - 1
                    };
                    if last.is_some_and(|l| i <= l) {
                        // A fresh local, not the parameter's own name: the
                        // binding runs ahead of the call, in the program's
                        // scope, where a variable of that name may live.
                        let ty = out[at].ty.clone();
                        let id = self.id();
                        let local = self.fresh(&format!("__{}", p.name.name));
                        self.scopes.last_mut().unwrap().insert(p.name.name.clone(), super::Bound { local: local.clone(), ty: ty.clone(), owned: mode != PassMode::Lent });
                        let read = Expr { ty: ty.clone(), span, kind: ExprKind::Read { place: Place { root: local.clone(), steps: Vec::new() }, consume: false, moved: false } };
                        let value = std::mem::replace(&mut out[at], read);
                        prelude.push(Stmt::Let { id, local, ty, value });
                    }
                }
                self.pop_scope();
            } else {
                for (i, p) in fixed.iter().enumerate() {
                    if i < args.len() {
                        continue;
                    }
                    let named_value: Option<&AExpr> = named.iter().find(|a| a.name.name == p.name.name).map(|a| &a.value);
                    let lowered = match (named_value, &p.default) {
                        (Some(v), _) => Some(self.expr(v)),
                        (None, Some(d)) => Some(self.param_default(p, d, span, default_file)),
                        (None, None) => None, // a required gap — a checker error already
                    };
                    if let Some(mut x) = lowered {
                        if mode_of(p) == PassMode::Moved {
                            self.consume_if_owned(&mut x);
                        }
                        out.push(x);
                    }
                }
            }
        }
        if let Some(v) = variadic_at {
            // [fn-variadic] the tail is one array of the declared element type,
            // with the call's type arguments substituted.
            let declared = self.ctx.written_ty(self.file_idx, &fixed[v].ty);
            let generics: Vec<String> = match &callee {
                Some(Callee::Fn(_, d)) => d.generics.iter().map(|g| g.name.clone()).collect(),
                Some(Callee::Member(m)) => m.generics.iter().map(|g| g.name.clone()).collect(),
                None => Vec::new(),
            };
            let type_args = self.type_args_of(span);
            let arr_ty = subst_vars(&declared, &generics, &type_args);
            // [proj-root-slot] The tail's slots are what the call bound them to.
            let arr_ty = bind_slots(&arr_ty, &self.root_bindings_at(self.key(span)));
            let arr_ty = match arr_ty.strip_quals() {
                Ty::Array(_) => arr_ty,
                other @ (Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. }) => Ty::Array(Box::new(other.clone())),
                other => Ty::Array(Box::new(other.clone())),
            };
            out.push(Expr { ty: arr_ty, span, kind: ExprKind::Array(tail) });
        }
        (out, prelude)
    }

    // ------------------------------------------------------------ structs --

    /// [flow-use-after-move] A store-like construct (a literal) moves the
    /// bare locals it stores only after reading every component — the
    /// checker's order, `fate_move` after the components' checks — so
    /// `(w, size(w))` and `Spec { ...base, name: base.name }` read before
    /// they move. When some component reads a local another component
    /// stores (a consuming read), every component that is not such a move is
    /// evaluated first, in order, into a temporary in `stmts`: reading a
    /// local has no effects, so only the moves change places. `asts` are the
    /// components as written, `comps` as built, one for one. Answers whether
    /// anything was hoisted.
    fn hoist_past_stores(&mut self, asts: &[&AExpr], comps: &mut [Expr], stmts: &mut Vec<Stmt>) -> bool {
        let stored = |b: &Self, a: &AExpr| -> Option<String> {
            let inner = match a {
                AExpr::Spread { operand, .. } => operand.as_ref(),
                other => other,
            };
            match inner {
                AExpr::Ident(id) if b.ctx.checked.move_at(b.key(id.span)).consume => Some(id.name.clone()),
                _ => None,
            }
        };
        let moves: Vec<Option<String>> = asts.iter().map(|a| stored(self, a)).collect();
        let conflict = moves.iter().enumerate().any(|(i, m)| {
            m.as_ref().is_some_and(|name| asts.iter().enumerate().any(|(j, a)| j != i && crate::check::expr_mentions(a, name)))
        });
        if !conflict {
            return false;
        }
        for (c, m) in comps.iter_mut().zip(&moves) {
            if m.is_some() {
                continue;
            }
            let tmp = self.fresh("__part");
            let id = self.id();
            let (ty, at) = (c.ty.clone(), c.span);
            let value = std::mem::replace(c, Expr { ty: ty.clone(), span: at, kind: ExprKind::Read { place: Place { root: tmp.clone(), steps: Vec::new() }, consume: true, moved: false } });
            stmts.push(Stmt::Let { id, local: tmp, ty, value });
        }
        true
    }

    fn struct_lit(&mut self, written_ty: Option<&ast::Type>, fields: &[ast::StructLitField], span: Span) -> Expr {
        let mut ty = self.ty_of(span);
        // A literal the checker typed nowhere this file could see (a field
        // default, read at a use in another module) is of its written type.
        if ty.is_unknown() {
            if let Some(w) = written_ty {
                ty = self.ctx.written_ty(self.file_idx, w);
            }
        }
        let decl = match ty.strip_quals() {
            Ty::Named { name, .. } => self.ctx.symbols.structs.get(name.as_str()).copied(),
            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => None,
            _ => None,
        };
        let mut written: Vec<(String, Expr)> = Vec::new();
        let mut spreads: Vec<Expr> = Vec::new();
        let mut written_ast: Vec<&AExpr> = Vec::new();
        let mut spread_ast: Vec<&AExpr> = Vec::new();
        for f in fields {
            match &f.kind {
                ast::StructLitFieldKind::Named { name, value } => {
                    let v = self.expr(value);
                    // [effect-var] A handle stored as `eff[E]` is `E`'s pack.
                    let at_var = decl.is_some_and(|d| {
                        d.fields.iter().any(|df| df.name.name == name.name && df.ty.as_ref().is_some_and(|t| is_effect_var_handle(t, &d.effect_generics)))
                    });
                    let v = if at_var { self.effect_pack_of(v, value.span()) } else { v };
                    written.push((name.name.clone(), v));
                    written_ast.push(value);
                }
                ast::StructLitFieldKind::Spread(e) => {
                    self.require_unwrap(e, "a spread");
                    spreads.push(self.expr(e));
                    spread_ast.push(e);
                }
                ast::StructLitFieldKind::InlineFor { .. } => {
                    self.error(f.span, messages::comptime_inline_lower_unexpanded());
                }
            }
        }
        // [flow-use-after-move] The literal moves what it stores after
        // reading every component: written values that read a stored local
        // run first (the spreads are bound below, ahead of the construct).
        let mut stmts = Vec::new();
        {
            let refs: Vec<&AExpr> = written_ast.iter().chain(spread_ast.iter()).copied().collect();
            let mut comps: Vec<Expr> = written.iter().map(|(_, v)| v.clone()).chain(spreads.iter().cloned()).collect();
            if self.hoist_past_stores(&refs, &mut comps, &mut stmts) {
                for ((_, v), c) in written.iter_mut().zip(comps) {
                    *v = c;
                }
            }
        }
        // Every field in declaration order: written, from a spread, or the default.
        let Some(decl) = decl else {
            // A handler literal, or a struct the symbols do not name: as written.
            let construct = Expr { ty, span, kind: ExprKind::Construct { fields: written } };
            return if stmts.is_empty() { construct } else { self.block_expr(stmts, construct, span) };
        };
        let spread_locals: Vec<Local> = spreads
            .into_iter()
            .map(|s| {
                let tmp = self.fresh("__spread");
                let id = self.id();
                stmts.push(Stmt::Let { id, local: tmp.clone(), ty: s.ty.clone(), value: s });
                tmp
            })
            .collect();
        let mut all = Vec::new();
        for fd in &decl.fields {
            let name = &fd.name.name;
            if let Some(pos) = written.iter().position(|(n, _)| n == name) {
                all.push(written.remove(pos));
            } else if let Some(src) = spread_locals.last() {
                let fty = match &fd.ty { Some(t) => self.ctx.written_ty(self.file_idx, t), None => self.ctx.ty_of(self.file_idx, fd.name.span).unwrap_or(Ty::Unknown) };
                all.push((name.clone(), Expr { ty: fty, span, kind: ExprKind::Read { place: Place { root: src.clone(), steps: vec![Step::Field(name.clone())] }, consume: true, moved: false } }));
            } else if let Some(d) = &fd.default {
                // [default-predicate] tested where it is applied.
                let slot = fd.ty.as_ref().and_then(|t| self.ctx.written_ty_unerased(t));
                let what = format!("field `{name}`");
                let file = self.struct_file(decl);
                all.push((name.clone(), self.applied_default(d, slot.as_ref(), &what, span, file)));
            }
        }
        all.extend(written);
        let construct = Expr { ty, span, kind: ExprKind::Construct { fields: all } };
        if stmts.is_empty() {
            construct
        } else {
            self.block_expr(stmts, construct, span)
        }
    }

    // ----------------------------------------------------------- lambdas --

    fn lambda(&mut self, params: &[ast::LambdaParam], body: &LambdaBody, span: Span) -> Expr {
        let ty = self.ty_of(span);
        let (ptys, ret, contract) = match ty.strip_quals() {
            Ty::Fn { params, ret, contract, .. } => (params.clone(), (**ret).clone(), contract.clone()),
            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => (Vec::new(), Ty::Unknown, None),
            _ => (Vec::new(), Ty::Unknown, None),
        };
        self.push_scope();
        let saved_loops = std::mem::take(&mut self.loop_results);
        let saved_env_len = self.effect_env.len();
        // [error-trace-element] A failure through the body is in the lambda, `<function>.<lambda>`.
        let saved_label = self.fn_label.clone();
        self.fn_label.push_str(".<lambda>");
        let mut ps = Vec::new();
        // [unify-checker] One lookup for the lambda's facts, owned before the
        // walk borrows `self` mutably.
        let (lambda_effects, lambda_captures) = {
            let info = self.ctx.checked.lambda_info(self.key(span));
            (info.effects.cloned(), info.captures.cloned())
        };
        // [effect-var] Called with a callee's effect variable's pack: the
        // lambda takes the slots, binding each effect out of its pack.
        let slots = self.ctx.checked.effect_slots.get(&self.key(span)).cloned();
        let mut pack_stmts: Vec<Stmt> = Vec::new();
        if let Some(slots) = slots {
            let key = self.key(span);
            let stands: Vec<Instance> = self.ctx.checked.effects_passed.get(&key).and_then(EffectsPassed::inferred).cloned().unwrap_or_default();
            let (sps, stmts, bound) = self.slot_params(&slots, "__leff", span);
            for (j, (t, local)) in bound.into_iter().enumerate() {
                self.effect_env.push((Instance { ty: t.clone(), binder: Binder::Lambda(key) }, local.clone()));
                if let Some(outer) = stands.get(j).filter(|o| o.binder != Binder::Missing) {
                    self.effect_env.push((Instance { ty: self.ctx.ir_ty(&outer.ty), binder: outer.binder }, local));
                }
            }
            ps.extend(sps);
            pack_stmts = stmts;
        } else if let Some(effs) = lambda_effects {
            let key = self.key(span);
            // [effect-instance] An inferred parameter stands for the instance
            // in scope here that the body's facts name.
            let stands: Vec<Instance> = self.ctx.checked.effects_passed.get(&key).and_then(EffectsPassed::inferred).cloned().unwrap_or_default();
            // [throw] A throw is not threaded in [`crate::is_throw_effect`].
            let threaded = effs.iter().enumerate().filter(|(_, t)| !crate::types::is_throw_effect(t));
            for (i, (j, t)) in threaded.enumerate() {
                let local = Local(format!("__leff{i}_"));
                let t = self.ctx.ir_ty(t);
                self.effect_env.push((Instance { ty: t.clone(), binder: Binder::Lambda(key) }, local.clone()));
                if let Some(outer) = stands.get(j).filter(|o| o.binder != Binder::Missing) {
                    self.effect_env.push((Instance { ty: self.ctx.ir_ty(&outer.ty), binder: outer.binder }, local.clone()));
                }
                ps.push(Param { local, ty: t, mode: PassMode::Lent, variadic: false, check: None, span });
            }
        }
        for (i, p) in params.iter().enumerate() {
            let pty = ptys.get(i).cloned().or_else(|| p.ty.as_ref().map(|t| self.ctx.written_ty(self.file_idx, t))).unwrap_or(Ty::Unknown);
            let mode = match contract.as_ref().and_then(|c| c.get(i)) {
                Some(c) if !c.kept => PassMode::Moved,
                Some(c) if c.mutable => PassMode::LentMut,
                _ => PassMode::Lent,
            };
            let local = self.bind(&p.name.name, pty.clone());
            ps.push(Param { local, ty: pty, mode, variadic: false, check: None, span: p.span });
        }
        // [error-trace-returned] What the lambda returns records where, as a fn's does.
        let records = self.returns_result(&ret);
        let saved_records = std::mem::replace(&mut self.records_return, records);
        let block = match body {
            LambdaBody::Expr(e) => {
                let v = self.expr(e);
                let v = self.returned(v, e.span());
                Block { stmts: Vec::new(), value: Some(Box::new(v)), span: e.span() }
            }
            LambdaBody::Block(b) => {
                let mut block = self.block(b, !ret.is_none_ty() && !ret.is_unknown());
                if let Some(tail) = block.value.take() {
                    let at = b.stmts.last().map_or(tail.span, |s| s.span());
                    block.value = Some(Box::new(self.returned(*tail, at)));
                }
                block
            }
            // [expr-terminal-lambda] Filled by the parser before lowering.
            LambdaBody::Terminal => Block { stmts: Vec::new(), value: None, span },
        };
        let block = if pack_stmts.is_empty() {
            block
        } else {
            pack_stmts.extend(block.stmts);
            Block { stmts: pack_stmts, ..block }
        };
        self.records_return = saved_records;
        self.effect_env.truncate(saved_env_len);
        self.fn_label = saved_label;
        self.loop_results = saved_loops;
        self.pop_scope();
        let captures = lambda_captures
            .as_ref()
            .map(|cs| {
                cs.iter()
                    .map(|c| Capture { local: self.lookup(&c.name).map(|b| b.local.clone()).unwrap_or(Local(c.name.clone())), consumed: c.consumed, mutable: c.mutable })
                    .collect()
            })
            .unwrap_or_default();
        // [fn-lambda] The return type is the checker's: written, the expected
        // fn type's, or `None`.
        Expr { ty, span, kind: ExprKind::Lambda { params: ps, ret, body: block, captures } }
    }

    // --------------------------------------------------------- narrowing --

    /// `x is T [name]` as a condition.
    fn is_test(&mut self, subject: &AExpr, binding: Option<&ast::Ident>, span: Span) -> Expr {
        let bool_ty = Ty::named("Bool");
        let (predicate, union) = match self.ctx.checked.tests.get(&self.key(span)) {
            Some(crate::check::Test::Holds(c)) => (Some(c.clone()), None),
            Some(crate::check::Test::Arms(t)) => (None, Some(t.clone())),
            None => (None, None),
        };
        if let Some(checks) = predicate {
            // [is-bind-once] A binding on a subject that is no place (`f() is
            // Q v`, `36 as? Q`): the subject is evaluated once, into a
            // temporary the tests and the binding read.
            let mut once: Option<(Local, Ty)> = None;
            if binding.is_some() && self.stored_place_of(subject).is_none() {
                let value = self.expr(subject);
                let tmp = self.fresh("__subject");
                let lid = self.id();
                let sty = value.ty.clone();
                self.pending.push(Stmt::Let { id: lid, local: tmp.clone(), ty: sty.clone(), value });
                once = Some((tmp, sty));
            }
            // [qual-predicate] a conjunction of `qualifies` calls.
            let mut acc: Option<Expr> = None;
            for check in checks {
                let subj = match &once {
                    Some((tmp, sty)) => Expr {
                        ty: sty.clone(),
                        span: subject.span(),
                        kind: ExprKind::Read { place: Place { root: tmp.clone(), steps: Vec::new() }, consume: false, moved: false },
                    },
                    None => self.expr(subject),
                };
                let call = self.qualifies_call(&check, subj, span);
                acc = Some(match acc {
                    None => call,
                    Some(prev) => Expr { ty: bool_ty.clone(), span, kind: ExprKind::Op { op: Op::And, args: vec![prev, call] } },
                });
            }
            let bind_place = match &once {
                Some((tmp, _)) => Some(Place { root: tmp.clone(), steps: Vec::new() }),
                None => self.stored_place_of(subject),
            };
            if let (Some(b), Some(place)) = (binding, bind_place) {
                // The binding is the subject under a claim: an alias.
                let ty = self.ty_of(b.span);
                let local = self.bind(&b.name, ty.clone());
                let id = self.id();
                self.note_bind(id, b);
                self.pending_after_test.push(Stmt::Let { id, local, ty: ty.clone(), value: Expr { ty, span, kind: ExprKind::Read { place, consume: false, moved: false } } });
            }
            return acc.unwrap_or(Expr { ty: bool_ty, span, kind: ExprKind::Bool(true) });
        }
        let Some(test) = union else {
            // [is-narrowing] A test the checker decided statically is `true`,
            // but its subject is still evaluated — a call in it still runs —
            // and its binding still binds: the subject itself, at the type
            // the checker gave the binding (ROADMAP 0p).
            match (binding, self.stored_place_of(subject)) {
                (Some(b), Some(place)) if self.in_condition => {
                    let bind = self.bind_decided_arm(b, subject, place, span);
                    self.pending_after_test.extend(bind);
                }
                // The branch the test guards always runs, so the subject is
                // evaluated where the branch starts, in the condition's order.
                (Some(b), None) if self.in_condition => {
                    let value = self.expr(subject);
                    let ty = self.ty_of(b.span);
                    let local = self.bind(&b.name, ty.clone());
                    let id = self.id();
                    self.note_bind(id, b);
                    self.pending_after_test.push(Stmt::Let { id, local, ty, value });
                }
                (_, None) => {
                    let value = self.expr(subject);
                    let truth = Expr { ty: bool_ty, span, kind: ExprKind::Bool(true) };
                    return self.block_expr(vec![Stmt::Expr(value)], truth, span);
                }
                _ => {}
            }
            return Expr { ty: bool_ty, span, kind: ExprKind::Bool(true) };
        };
        if let Some(inner) = test.reach.clone() {
            return self.reach_test(subject, binding, span, UnionTest { reach: None, ..test }, *inner);
        }
        // [union-unwrap] A test inside one arm's payload union reads the subject through
        // its narrowing: the payload is the value it tests.
        if test.inner {
            self.require_unwrap(subject, "a test of the payload");
        }
        let mut s = if test.inner { self.expr(subject) } else { self.expr_subject(subject) };
        let id = self.id();
        // [option-arms] One tagged arm and `None` stays its union's optional (`held_optional_arm`).
        let arm_ty = if test.inner { None } else { self.held_optional_arm(subject, &test) }.or_else(|| self.narrowed_ty_of_test(&s.ty, &test));
        let mut place = match (&s.kind, test.inner) {
            (ExprKind::Read { place, .. }, true) if place.steps.is_empty() => Some(place.clone()),
            // [union-arm-reading] The payload of one arm held as its union: read out once.
            (ExprKind::UnwrapArm { .. }, true) => None,
            _ => self.stored_place_of(subject),
        };
        if place.is_none() && (binding.is_some() || matches!(s.kind, ExprKind::UnwrapArm { .. })) {
            // [is-bind-once] a non-place subject is evaluated once, into a
            // temporary both the test and the binding read.
            let tmp = self.fresh("__subject");
            let lid = self.id();
            let sty = s.ty.clone();
            self.pending.push(Stmt::Let { id: lid, local: tmp.clone(), ty: sty.clone(), value: s });
            s = Expr { ty: sty, span: subject.span(), kind: ExprKind::Read { place: Place { root: tmp.clone(), steps: Vec::new() }, consume: false, moved: false } };
            place = Some(Place { root: tmp, steps: Vec::new() });
        }
        if !self.in_condition {
            // A test read as a value (`expect(x is T, …)`) narrows nothing
            // afterwards: the flow does not branch on it.
        } else if let Some(b) = binding {
            let from = place.clone().unwrap_or(Place { root: Local("<subject>".into()), steps: Vec::new() });
            let ty = self.ty_of(b.span).or_unknown(arm_ty.clone()).unwrap_or(Ty::Unknown);
            let local = self.binding_local(&b.name, ty.clone());
            let nid = self.id();
            self.note_narrow_bind(nid, b);
            let from_ty = s.ty.clone();
            self.pending_after_test.push(Stmt::Narrow { trace: None, id: nid, local, ty, from, from_ty, because: Justification::Test { test: id } });
        } else if let (Some(place), AExpr::Ident(name)) = (place, subject) {
            // A narrowing to `None` binds nothing worth reading.
            if let Some(t) = arm_ty.filter(|t| !t.is_none_ty()) {
                let from_ty = s.ty.clone();
                let narrow = self.narrow_in_arm(&name.name, place, from_ty, t, Justification::Test { test: id });
                self.pending_after_test.push(narrow);
            }
        }
        Expr { ty: bool_ty, span, kind: ExprKind::Test { id, subject: Box::new(s), test: arm_test(&test) } }
    }

    /// [is-narrowing] [binder-projection] The binder of a test the checker decided (`is Good g` on a
    /// `v: Verdict.Good`), and of `let Good g = v`: the subject itself at the binder's type, or, where
    /// the subject is one arm held as its union, its narrowing to that arm (no test: the value's type
    /// holds it), so a backend reads the payload out of the union and a write through it lands there.
    pub(crate) fn bind_decided_arm(&mut self, b: &ast::Ident, subject: &AExpr, place: Place, span: Span) -> Vec<Stmt> {
        let ty = self.ty_of(b.span);
        let subject_ty = self.ctx.checked.ty_of(self.file_idx, subject.span()).cloned();
        let held = subject_ty.as_ref().and_then(|t| t.strip_quals().tagged_arm());
        if let Some(arm) = held {
            // [let-arm] A name a flow narrowed to the arm is bound to its payload already: the
            // binder narrows the storage behind it, as it would a value written as the arm.
            let mut place = match self.storage.get(&place.root) {
                Some((root, _)) if place.steps.is_empty() && self.is_narrowing(&place.root) => Place { root: root.clone(), steps: Vec::new() },
                _ => place,
            };
            let stored = self.ctx.checked.flow_stored(self.key(subject.span())).cloned().or_else(|| subject_ty.clone()).unwrap_or(Ty::Unknown);
            let mut out = Vec::new();
            let mut from_ty = self.ctx.ir_ty(&stored);
            // [union-nominal] A name narrowed through an arm into the union that arm holds (`c is
            // Timeout`, `Timeout` in `Inner`, `Inner` in `Code`) is stored at the outer union: its
            // arm is the inner union's, so the storage is narrowed level by level to the union the
            // binder's arm belongs to.
            if let Some(path) = subject_ty.as_ref().and_then(|t| arm_path_to(&stored, t)) {
                for (k, level) in path {
                    let local = self.fresh("__reach");
                    let id = self.id();
                    let level_ty = self.ctx.ir_ty(&level);
                    out.push(Stmt::Narrow { trace: None, id, local: local.clone(), ty: level_ty.clone(), from: place, from_ty, because: Justification::Held { arm: k, bound: true } });
                    place = Place { root: local, steps: Vec::new() };
                    from_ty = level_ty;
                }
            }
            let local = self.binding_local(&b.name, ty.clone());
            let id = self.id();
            self.note_narrow_bind(id, b);
            out.push(Stmt::Narrow { trace: None, id, local, ty, from: place, from_ty, because: Justification::Held { arm, bound: true } });
            return out;
        }
        // [option-arms] A name the flow narrowed to `Option`'s `Some` is stored as the optional: the
        // binder narrows that storage to the payload, taking its obligations as a test's binder does.
        if subject_ty.as_ref().is_some_and(|t| t.strip_quals().is_option_some()) {
            let stored = self.ctx.checked.flow_stored(self.key(subject.span())).cloned().or_else(|| subject_ty.clone()).unwrap_or(Ty::Unknown);
            if stored.strip_quals().has_none_arm() {
                let place = match self.storage.get(&place.root) {
                    Some((root, _)) if place.steps.is_empty() && self.is_narrowing(&place.root) => Place { root: root.clone(), steps: Vec::new() },
                    _ => place,
                };
                let from_ty = self.ctx.ir_ty(&stored);
                // A payload that is itself a union is several runtime arms beside `None`: no one
                // arm index names it, so the narrowing is justified as a read of the narrowed name.
                let because = if from_ty.strip_quals().value_arms().len() >= 2 {
                    match (self.current_test, self.last_branch) {
                        (Some(j), _) => j,
                        (None, Some(b)) => Justification::After { branch: b, arm: 0 },
                        (None, None) => Justification::After { branch: NodeId(0), arm: 0 },
                    }
                } else {
                    Justification::Held { arm: 0, bound: true }
                };
                let local = self.binding_local(&b.name, ty.clone());
                let id = self.id();
                self.note_narrow_bind(id, b);
                return vec![Stmt::Narrow { trace: None, id, local, ty, from: place, from_ty, because }];
            }
        }
        let local = self.bind(&b.name, ty.clone());
        let id = self.id();
        self.note_bind(id, b);
        vec![Stmt::Let { id, local, ty: ty.clone(), value: Expr { ty, span, kind: ExprKind::Read { place, consume: false, moved: false } } }]
    }

    /// [union-nominal] `c is UnexpectedEnd` reaching through the arm `outer` picks (a
    /// named union) to its payload, tested by `inner`: the arm's test, then, inside a
    /// branch on it, the payload's test over the arm read out. Where it narrows, the
    /// subject is narrowed to the arm and the arm to what `inner` picks, in turn.
    fn reach_test(&mut self, subject: &AExpr, binding: Option<&ast::Ident>, span: Span, outer: UnionTest, inner: UnionTest) -> Expr {
        let mut s = self.expr_subject(subject);
        let mut place = self.stored_place_of(subject);
        if place.is_none() {
            // [is-bind-once] A subject that is no place is evaluated once.
            let tmp = self.fresh("__subject");
            let lid = self.id();
            let sty = s.ty.clone();
            self.pending.push(Stmt::Let { id: lid, local: tmp.clone(), ty: sty.clone(), value: s });
            s = Expr { ty: sty, span: subject.span(), kind: ExprKind::Read { place: Place { root: tmp.clone(), steps: Vec::new() }, consume: false, moved: false } };
            place = Some(Place { root: tmp, steps: Vec::new() });
        }
        let place = place.unwrap_or(Place { root: Local("<subject>".into()), steps: Vec::new() });
        let name = match (binding, subject) {
            (Some(b), _) => Some(b.name.clone()),
            (None, AExpr::Ident(n)) => Some(n.name.clone()),
            _ => None,
        };
        let name = name.filter(|_| self.in_condition);
        let (value, narrows) = self.reach_chain(s, place, UnionTest { reach: Some(Box::new(inner)), ..outer }, name.as_deref(), binding, span);
        self.pending_after_test.extend(narrows);
        value
    }

    /// [union-nominal] [free-union] The test `test` that reaches through arms (its `reach`
    /// chain: the arm, then its payload, and for a tag of a free union's member, that member's
    /// arm), over the subject `s` stored at `place`: each level tested inside a branch on the
    /// one before, over what it read out. With `name`, also the narrowings of that name level
    /// by level, the last bound to `binding` when there is one.
    pub(crate) fn reach_chain(&mut self, s: Expr, place: Place, test: UnionTest, name: Option<&str>, binding: Option<&ast::Ident>, span: Span) -> (Expr, Vec<Stmt>) {
        let bool_ty = Ty::named("Bool");
        let mut tests = Vec::new();
        let mut next = Some(test);
        while let Some(mut t) = next {
            next = t.reach.take().map(|b| *b);
            tests.push(t);
        }
        let mut tys = vec![s.ty.clone()];
        for t in &tests[..tests.len() - 1] {
            let Some(ty) = self.narrowed_ty_of_test(tys.last().unwrap(), t) else {
                return (unsupported(bool_ty, span, "a test that reaches through a named union".to_string()), Vec::new());
            };
            tys.push(ty);
        }
        let ids: Vec<NodeId> = tests.iter().map(|_| self.id()).collect();
        let held: Vec<Local> = (0..tests.len() - 1).map(|_| self.fresh("__reach")).collect();
        // Innermost first: the last test over the value the one before it read out.
        let read = |l: &Local, ty: &Ty| Expr { ty: ty.clone(), span, kind: ExprKind::Read { place: Place { root: l.clone(), steps: Vec::new() }, consume: false, moved: false } };
        let last = tests.len() - 1;
        let mut value = match last {
            0 => Expr { ty: bool_ty.clone(), span, kind: ExprKind::Test { id: ids[0], subject: Box::new(s.clone()), test: arm_test(&tests[0]) } },
            _ => Expr { ty: bool_ty.clone(), span, kind: ExprKind::Test { id: ids[last], subject: Box::new(read(&held[last - 1], &tys[last])), test: arm_test(&tests[last]) } },
        };
        for k in (0..last).rev() {
            let (from, from_ty) = if k == 0 { (place.clone(), tys[0].clone()) } else { (Place { root: held[k - 1].clone(), steps: Vec::new() }, tys[k].clone()) };
            let subject_k = if k == 0 { s.clone() } else { read(&held[k - 1], &tys[k]) };
            let nid = self.id();
            let read_arm = Stmt::Narrow { trace: None, id: nid, local: held[k].clone(), ty: tys[k + 1].clone(), from, from_ty, because: Justification::Test { test: ids[k] } };
            let test_k = Expr { ty: bool_ty.clone(), span, kind: ExprKind::Test { id: ids[k], subject: Box::new(subject_k), test: arm_test(&tests[k]) } };
            let bid = self.id();
            value = Expr {
                ty: bool_ty.clone(),
                span,
                kind: ExprKind::Branch {
                    id: bid,
                    arms: vec![(test_k, Block { stmts: vec![read_arm], value: Some(Box::new(value)), span })],
                    otherwise: Some(Block { stmts: Vec::new(), value: Some(Box::new(Expr { ty: bool_ty.clone(), span, kind: ExprKind::Bool(false) })), span }),
                },
            };
        }
        let mut narrows = Vec::new();
        if let Some(name) = name {
            let (mut from, mut from_ty) = (place, tys[0].clone());
            let mut last_narrow = None;
            // [pick-chain-arm] With no binder, a chain of tags (`r is Good Bad`) leaves the name its
            // outer arm, as the checker types it: only the first level narrows it.
            let levels = if binding.is_none() && tests.get(1).is_some_and(|t| t.inner) { 1 } else { tests.len() };
            for k in 0..levels {
                let to = if k + 1 < tys.len() { Some(tys[k + 1].clone()) } else { self.narrowed_ty_of_test(&from_ty, &tests[k]).filter(|t| !t.is_none_ty()) };
                let Some(mut to) = to else { break };
                if k == last {
                    if let Some(b) = binding {
                        to = self.ty_of(b.span).or_unknown(Some(to.clone())).unwrap_or(to);
                    }
                }
                let narrow = self.narrow_in_arm(name, from, from_ty, to.clone(), Justification::Test { test: ids[k] });
                // [linear-obligation] A name narrowed to the set the last test reads and tested
                // for some of its arms (`m is Shop.Add | Shop.Clear`, `m` a free union's member
                // set) holds only those arms: the IR type is the whole set, so the arms are
                // recorded for the obligation pass.
                if (k + 1 == last || k == last) && last > 0 && crate::types::same_repr(&to, &tys[last]) {
                    if let Stmt::Narrow { id, .. } = &narrow {
                        match arm_test(&tests[last]) {
                            ArmTest::Arms(held) => {
                                self.fate.held_sets.insert(id.0, held);
                            }
                            ArmTest::Arm(held) => {
                                self.fate.held_sets.insert(id.0, vec![held]);
                            }
                            _ => {}
                        }
                    }
                }
                let local = match &narrow {
                    Stmt::Narrow { local, id, .. } => {
                        // Only the last level's narrowing is the payload a binding names.
                        last_narrow = (k == last).then_some(*id);
                        local.clone()
                    }
                    _ => unreachable!("narrow_in_arm makes a narrowing"),
                };
                narrows.push(narrow);
                from = Place { root: local, steps: Vec::new() };
                from_ty = to;
            }
            // A binding names the payload the check picks, never the arm.
            if let (Some(b), Some(id)) = (binding, last_narrow) {
                self.note_narrow_bind(id, b);
            }
        }
        (value, narrows)
    }

    /// The subject of a test, read as stored (not through its narrowing).
    fn expr_subject(&mut self, subject: &AExpr) -> Expr {
        let span = subject.span();
        if let AExpr::Ident(id) = subject {
            if let Some(b) = self.lookup(&id.name).cloned() {
                // [union-nominal] [free-union] A name narrowed through an arm into its payload's union
                // is bound to that payload: it is stored as the union it is now, as the checker reads it.
                let stored = self.ctx.checked.flow_stored(self.key(span));
                let reached = match (stored, self.ctx.checked.expr_ty.get(&self.key(span))) {
                    // [union-unwrap] A name narrowed to one arm of a wider subset of its own ceiling,
                    // that arm holding a union (`Ok` of `Result<Result<Int, Str>, Str>`), is bound
                    // to the payload: a `when` over it matches the payload's arms.
                    (Some(s), Some(l)) => crate::types::narrowed_into_payload(s, l) || (!s.strip_quals().is_one_arm_subset() && l.strip_quals().payload_union().is_some()),
                    _ => false,
                };
                let ty = match stored {
                    Some(_) if reached => b.ty.clone(),
                    Some(t) => self.ctx.ir_ty(t),
                    None => b.ty.clone(),
                };
                // [union-arm-reading] A narrowing binding of one arm holds its payload: wrapped
                // back into the arm, which the recorded unwrap undoes.
                if let Some(payload) = self.arm_payload_ty(span).filter(|p| self.is_narrowing(&b.local) && crate::types::same_repr(&b.ty, p)) {
                    let raw = self.ctx.checked.ty_of(self.file_idx, span).cloned().unwrap_or(Ty::Unknown);
                    let read = Expr { ty: payload, span, kind: ExprKind::Read { place: Place { root: b.local, steps: Vec::new() }, consume: false, moved: false } };
                    let wrapped = crate::ir::build::erased::wrap_arm(&raw, read, span);
                    return self.arm_reading(span, wrapped);
                }
                let read = Expr { ty, span, kind: ExprKind::Read { place: Place { root: b.local, steps: Vec::new() }, consume: false, moved: false } };
                return self.arm_reading(span, read);
            }
        }
        // A projection, read as stored too (its declared type), unless an
        // enclosing safe call already bound it.
        if matches!(subject, AExpr::Field { .. } | AExpr::TupleIndex { .. }) {
            if let Some(place) = self.stored_place_of(subject) {
                if let Some(alias) = self.place_alias(&place) {
                    return alias;
                }
                if let Some(declared) = self.ctx.checked.flow_stored(self.key(span)).map(|t| self.ctx.ir_ty(t)) {
                    let read = Expr { ty: declared, span, kind: ExprKind::Read { place, consume: false, moved: false } };
                    return self.arm_reading(span, read);
                }
            }
        }
        self.expr(subject)
    }

    /// [union-arm-reading] The stepped payload `value` of the step at `span`, entering the arm
    /// its place holds: the wrap the checker recorded for the write-back.
    fn step_back(&self, span: Span, value: Expr) -> Expr {
        match self.ctx.checked.converts.get(&self.key(span).synthetic(crate::check::Key::STEP_BACK)) {
            Some(c) => apply_convert(c, value, span),
            None => value,
        }
    }

    /// [union-arm-reading] `value`, read at `span` as stored, with the arm reading the checker
    /// recorded there (its other conversions are the stored read's to skip).
    fn arm_reading(&self, span: Span, value: Expr) -> Expr {
        match self.ctx.checked.converts.get(&self.key(span)) {
            Some(c) if c.steps.iter().any(|s| matches!(s, crate::check::ConvertStep::UnwrapArm { .. })) => {
                let only = crate::check::Convert { steps: c.steps.iter().filter(|s| matches!(s, crate::check::ConvertStep::UnwrapArm { .. })).cloned().collect() };
                apply_convert(&only, value, span)
            }
            _ => value,
        }
    }

    /// `place` with its longest prefix an enclosing safe call bound replaced
    /// by that binding.
    fn through_alias(&self, place: Place) -> Place {
        for n in (1..=place.steps.len()).rev() {
            let prefix = Place { root: place.root.clone(), steps: place.steps[..n].to_vec() };
            if let Some(Expr { kind: ExprKind::Read { place: alias, .. }, .. }) = self.place_alias(&prefix) {
                return Place { root: alias.root, steps: place.steps[n..].to_vec() };
            }
        }
        place
    }

    /// [ir-narrow] The narrowing binding an enclosing safe call made for a
    /// projection place (`a.b?.c` binds `a.b`), as a read.
    pub(crate) fn place_alias(&self, place: &Place) -> Option<Expr> {
        let scoped = self.scoped_aliases.iter().rev().map(|(_, p, l, t)| (p, l, t));
        scoped.chain(self.place_aliases.iter().rev().map(|(p, l, t)| (p, l, t))).find_map(|(p, l, t)| {
            let same = p.root == place.root && p.steps.len() == place.steps.len() && p.steps.iter().zip(&place.steps).all(|(a, b)| match (a, b) {
                (Step::Field(x), Step::Field(y)) => x == y,
                (Step::Tuple(x), Step::Tuple(y)) => x == y,
                _ => false,
            });
            same.then(|| Expr { ty: t.clone(), span: Span::default(), kind: ExprKind::Read { place: Place { root: l.clone(), steps: Vec::new() }, consume: false, moved: false } })
        })
    }

    /// The type a successful test narrows the subject to.
    /// [option-arms] [union-arm-reading] The type a `when` arm testing one arm and `None` of an
    /// optional named union narrows to, when the checker holds it as the union's optional
    /// (`JsonOrStr.Str?` is a `JsonOrStr?` at run time): that erased optional; else `None`.
    fn held_optional_arm(&mut self, subject: &AExpr, test: &UnionTest) -> Option<Ty> {
        if !test.match_none || test.arms.len() != 1 || !test.values.is_empty() {
            return None;
        }
        let sty = self.ctx.checked.ty_of(self.file_idx, subject.span())?.strip_quals().clone();
        let Ty::Subset { ceiling, .. } = sty.option_payload()?.strip_quals().clone() else { return None };
        // The test's arm is a position in the runtime union, which is the ceiling's arms in order
        // only when no literal collapses them (`tagged_arm` refuses those anyway).
        let n = ceiling.info.arms.len();
        if self.ty_of(subject.span()).strip_quals().value_arms().len() != n {
            return None;
        }
        let one = Ty::subset(ceiling, crate::union_model::ArmSet::of(vec![test.arms[0]]));
        one.tagged_arm()?;
        Some(crate::ir::build::erased::erase(&Ty::optional(one)))
    }

    /// [union-arm-reading] The arm (its ceiling position) of the one arm held as its union that the
    /// optional `subject` holds as its one runtime arm, `arm_ty` (`Verdict<StrOrBool>.Bad in vs`
    /// of a `get` over a `List<Bad (Str | Bool)>`): a binding of it reads that union out first.
    fn held_optional_payload(&self, subject: &AExpr, arm_ty: &Ty) -> Option<usize> {
        let sty = self.ctx.checked.ty_of(self.file_idx, subject.span())?;
        let payload = sty.strip_quals().option_payload()?;
        let arm = payload.strip_quals().tagged_arm()?;
        crate::types::same_repr(&crate::ir::build::erased::erase(payload), arm_ty).then_some(arm)
    }

    pub(crate) fn narrowed_ty_of_test(&self, subject: &Ty, test: &UnionTest) -> Option<Ty> {
        self.narrowed_ty_of_arms(subject, test, true)
    }

    /// `narrowed_ty_of_test`; `whole` where the test is the whole head, not the arms a head with
    /// `None` is read from.
    fn narrowed_ty_of_arms(&self, subject: &Ty, test: &UnionTest, whole: bool) -> Option<Ty> {
        if test.match_none && test.arms.is_empty() && test.values.is_empty() {
            return Some(Ty::none());
        }
        // [when-union-head] `None` with other arms: their union with `None`,
        // in the subject's order.
        if test.match_none {
            let rest = UnionTest { match_none: false, ..test.clone() };
            let arms = self.narrowed_ty_of_arms(subject, &rest, false)?;
            let picked = match arms.union_form() {
                UnionForm::Arms(v) => v.clone(),
                UnionForm::One(one) => vec![one.clone()],
            };
            let ordered: Vec<Ty> = match subject.strip_quals().union_form() {
                UnionForm::Arms(all) => all.iter().filter(|a| a.is_none_ty() || picked.contains(a)).cloned().collect(),
                _ => Vec::new(),
            };
            // [option-arms] Several arms of an optional named instance beside `None` are a subset of
            // its union: the instance in its ceiling's runtime form, which keeps its key.
            if picked.len() >= 2 && matches!(subject.strip_quals(), Ty::Inst { key, .. } if !key.is_empty() && key != crate::types::ANON_SET_KEY) && subject.has_none_arm() {
                return Some(subject.strip_quals().clone());
            }
            let parts = if ordered.iter().filter(|a| !a.is_none_ty()).count() == picked.len() && ordered.iter().any(|a| a.is_none_ty()) {
                ordered
            } else {
                picked.into_iter().chain(std::iter::once(Ty::none())).collect()
            };
            return Some(Ty::anon_union(parts));
        }
        let arms: Vec<&Ty> = subject.strip_quals().value_arms();
        if test.size <= 1 && !subject.strip_quals().is_wrapper_union() {
            return subject.strip_quals().value_arms().first().map(|t| (*t).clone());
        }
        let picked: Vec<Ty> = test.arms.iter().filter_map(|i| arms.get(*i).map(|t| (*t).clone())).collect();
        match picked.len() {
            0 => None,
            1 => Some(picked[0].clone()),
            // [union-narrow] A subset of a ceiling is the ceiling's runtime union: the subject
            // narrows to several of its arms without a new value.
            _ if test.set => None,
            // [option-arms] Several arms of an optional named instance (`Json.(Bool | Null)?` kept
            // past `None`) are a subset of its union: the instance in its ceiling's runtime form,
            // which keeps its key.
            _ if whole && matches!(subject.strip_quals(), Ty::Inst { key, .. } if !key.is_empty() && key != crate::types::ANON_SET_KEY) && subject.has_none_arm() => Some(subject.strip_quals().without_none()),
            _ => Some(Ty::anon_union(picked)),
        }
    }

    fn qualifies_call(&mut self, check: &crate::check::PredicateCheck, subject: Expr, span: Span) -> Expr {
        self.qual_fn_call(check, subject, span, "qualifies", Ty::named("Bool"))
    }

    /// [qual-whynot] A call to one of a predicate qualifier's own fns —
    /// `qualifies` — with the subject and the check's slot values.
    fn qual_fn_call(&mut self, check: &crate::check::PredicateCheck, subject: Expr, span: Span, member: &str, ret: Ty) -> Expr {
        let bool_ty = ret;
        let Some(target) = self.qual_fn_ref(&check.name, &subject.ty, member) else {
            self.error(span, messages::qual_whynot_lower_no_member(&check.name, &member));
            return unsupported(bool_ty, span, member.to_string());
        };
        // [is-qualifies-effects] [effect-instance] the effects a `qualifies`
        // performs lead, the instances the checker gave the test; one it gave
        // none (a default's check the lowering adds) is refused.
        let mut args: Vec<Expr> = self.leading_instances(&check.effects, span);
        let effects: Vec<Ty> = self
            .ctx
            .resolution
            .decls
            .loc(target)
            .and_then(|l| match self.ctx.program.modules[l.file].items.get(l.item) {
                // [effect-alias] [effect-prereq] As the checker expanded it.
                Some(ast::Item::Qualifier(q)) => q.qualifies.as_ref().filter(|_| l.sub == 1).map(|f| {
                    self.ctx.checked.effects_taken_by(l.file, f).map(|l| self.ctx.ir_tys(l)).unwrap_or_default()
                }),
                _ => None,
            })
            .unwrap_or_default();
        if let Some(t) = effects.iter().filter(|t| !crate::types::is_throw_effect(t)).nth(args.len()) {
            self.error(span, messages::effect_available_lower_no_instance(&t));
        }
        // [str-drop-mut] `qualifies` reads its subject at the plain type
        // (`NonEmpty<T> for T` binds `T` to `Str` for a `Mut Str`): a `Mut`
        // subject is dropped to it, which is a real conversion on a backend
        // that renders `Mut` as a type of its own.
        let subject = if subject.ty.quals().iter().any(|q| q.name == "Mut") {
            let ty = crate::types::drop_mut_ty(&subject.ty);
            Expr { ty, span: subject.span, kind: ExprKind::DropMut { value: Box::new(subject) } }
        } else {
            subject
        };
        args.push(subject);
        for a in &check.args {
            args.push(self.slot_arg(a, Ty::Unknown, span));
        }
        if let Some(at) = check.implicits_at {
            args.extend(self.implicit_args_keyed(at, at.span));
        }
        // [call-type-args] Only when every one is known: a backend infers the
        // rest from the arguments, as it did before they were recorded.
        let type_args = if !check.type_args.is_empty() && check.type_args.iter().all(|t| !t.is_unknown()) {
            self.call_type_args(&check.type_args)
        } else {
            Vec::new()
        };
        Expr { ty: bool_ty, span, kind: ExprKind::Call { site: self.call_site(span), target: FnRef::Decl(target), type_args, root_bindings: Vec::new(), args, moved: false } }
    }

    /// [qual-depend] A predicate check's slot value: the place it names,
    /// read (typed `ty`), or the literal it is.
    fn slot_arg(&mut self, a: &crate::check::PredicateArg, ty: Ty, span: Span) -> Expr {
        let parts: Vec<&str> = a.path.split('.').collect();
        match self.lookup(parts[0]).cloned() {
            Some(b) => {
                let steps = parts[1..].iter().map(|s| Step::Field(s.to_string())).collect();
                Expr { ty, span, kind: ExprKind::Read { place: Place { root: b.local, steps }, consume: false, moved: false } }
            }
            // [qual-value-args] a literal argument, as spelled.
            None => match literal_arg(&a.path) {
                Some(e) => Expr { span, ..e },
                None => unsupported(Ty::Unknown, span, format!("qualifier argument `{}`", a.path)),
            },
        }
    }

    /// [default-predicate] A default applied to the slot it fills: lowered
    /// fresh, as every default is, and — when the slot carries a predicate
    /// qualifier the default's own type lacks — bound once and tested there,
    /// trapping when the test fails, as `x!` traps on `None`. The checker let
    /// such a default through only for predicate qualifiers with constant
    /// arguments, no implicits and no effects ([default-fits]), which is what
    /// makes the test buildable at any construction or call site.
    /// [default-predicate] A parameter's default, applied at a call.
    fn param_default(&mut self, p: &ast::Param, d: &AExpr, span: Span, file: Option<usize>) -> Expr {
        let what = format!("parameter `{}`", p.name.name);
        self.applied_default(d, self.ctx.written_ty_unerased(&p.ty).as_ref(), &what, span, file)
    }

    /// [comptime-default] `field.default` as the expansion placed it: the
    /// field's declared default, applied like any other — lowered in the
    /// declaring file, and tested there against a predicate qualifier.
    fn field_default(&mut self, owner: &ast::Type, field: &ast::Ident, span: Span) -> Expr {
        let ty = self.ty_of(span);
        let decl = match self.ctx.written_ty(self.file_idx, owner).strip_quals() {
            Ty::Named { name, .. } => self.ctx.symbols.structs.get(name.as_str()).copied(),
            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => None,
            _ => None,
        };
        let Some(fd) = decl.and_then(|d| d.fields.iter().find(|f| f.name.name == field.name)) else {
            return unsupported(ty, span, format!("the default of field `{}`: its struct is not known here", field.name));
        };
        let Some(d) = &fd.default else {
            return unsupported(ty, span, format!("field `{}` declares no default", field.name));
        };
        let slot = fd.ty.as_ref().and_then(|t| self.ctx.written_ty_unerased(t));
        let file = decl.and_then(|d| self.struct_file(d));
        self.applied_default(d, slot.as_ref(), &format!("field `{}`", field.name), span, file)
    }

    /// [default-scope] The file that declares `decl`.
    fn struct_file(&self, decl: &ast::StructDecl) -> Option<usize> {
        self.ctx
            .program
            .modules
            .iter()
            .position(|m| m.items.iter().any(|i| matches!(i, ast::Item::Struct(s) if std::ptr::eq(s, decl))))
    }

    /// [default-scope] The file that declares the handler `decl`.
    fn handler_file(&self, decl: &ast::HandlerDecl) -> Option<usize> {
        self.ctx
            .program
            .modules
            .iter()
            .position(|m| m.items.iter().any(|i| matches!(i, ast::Item::Handler(h) if std::ptr::eq(h, decl))))
    }

    /// [default-scope] The file that declares the effect member `m`.
    fn member_file(&self, m: &ast::FnDecl) -> Option<usize> {
        self.ctx.program.modules.iter().position(|module| {
            module.items.iter().any(|i| matches!(i, ast::Item::Effect(e) if e.fns.iter().any(|f| std::ptr::eq(f, m))))
        })
    }

    ///
    /// `slot` is the slot's type **before erasure** (IR types keep only `Mut`
    /// and tags), so a default's own claims are not visible here: every
    /// predicate qualifier of the slot is tested, which is redundant (never
    /// wrong) for a default that already carried the claim.
    ///
    /// [default-scope] `file` is the file that declares the default: it was
    /// checked there, so the checker's facts about it are keyed by that
    /// file's index, and it is lowered under that index — a default that
    /// calls a private fn of its module, applied in another module, found
    /// nothing under the using file's (2026-10-20: "unresolved identifier").
    /// Only the value is lowered there; the test around it is the site's.
    pub(crate) fn applied_default(&mut self, default: &AExpr, slot: Option<&Ty>, what: &str, span: Span, file: Option<usize>) -> Expr {
        let saved = self.file_idx;
        if let Some(f) = file {
            self.file_idx = f;
        }
        let value = self.expr(default);
        self.file_idx = saved;
        let Some(slot) = slot else { return value };
        let checks: Vec<crate::types::Qual> = slot
            .quals()
            .iter()
            .filter(|q| q.args.iter().all(|a| matches!(a, Ty::Const(_))))
            .filter(|q| self.qualifies_ref(&q.name, slot).is_some())
            .cloned()
            .collect();
        if checks.is_empty() {
            return value;
        }
        let vty = value.ty.clone();
        let tmp = self.fresh("__default");
        let id = self.id();
        let mut stmts = vec![Stmt::Let { id, local: tmp.clone(), ty: vty.clone(), value }];
        let read = |consume: bool| Expr {
            ty: vty.clone(),
            span,
            kind: ExprKind::Read { place: Place { root: tmp.clone(), steps: Vec::new() }, consume, moved: false },
        };
        for q in &checks {
            let args = q
                .args
                .iter()
                .map(|a| match a {
                    Ty::Const(c) => crate::check::PredicateArg { path: c.encode(), copy: true },
                    other @ (Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. }) => crate::check::PredicateArg { path: other.to_string(), copy: true },
                    other => crate::check::PredicateArg { path: other.to_string(), copy: true },
                })
                .collect();
            let check = crate::check::PredicateCheck { name: q.name.clone(), args, implicits_at: None, type_args: Vec::new(), effects: Vec::new() };
            let cond = self.qualifies_call(&check, read(false), span);
            let shown = Ty::Qualified { quals: vec![q.clone()], base: Box::new(slot.strip_quals().clone()) };
            let message = Expr {
                ty: Ty::named("Str"),
                span,
                kind: ExprKind::Str(format!("the default for {what} is not `{}`", shown.key_display())),
            };
            stmts.push(Stmt::Expr(Expr {
                ty: Ty::none(),
                span,
                kind: ExprKind::Assert { cond: Box::new(cond), message: Some(Box::new(message)), at: self.location(span) },
            }));
        }
        let value = read(true);
        self.block_expr(stmts, value, span)
    }

    fn qualifies_ref(&self, name: &str, subject: &Ty) -> Option<DeclId> {
        self.qual_fn_ref(name, subject, "qualifies")
    }

    /// [qual-whynot] The fn `member` of the qualifier `name` (the declaration
    /// for `subject` when the name is overloaded).
    fn qual_fn_ref(&self, name: &str, subject: &Ty, member: &str) -> Option<DeclId> {
        let candidates = self.ctx.symbols.qualifiers.get(name)?;
        let decl: &ast::QualifierDecl = match candidates.as_slice() {
            [] => return None,
            [one] => one,
            many => {
                let base = match subject.strip_quals() {
                    Ty::Named { name, .. } => name.clone(),
                    Ty::Array(_) => "[]".to_string(),
                    Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => return None,
                    _ => return None,
                };
                // The declaration about this base, else a generic one (`for
                // T`) — the checker's `qualifier_for` order.
                many.iter()
                    .copied()
                    .find(|d| crate::refine::of_base(&d.of, &d.generics).is_some_and(|of| of == base))
                    .or_else(|| many.iter().copied().find(|d| crate::refine::of_base(&d.of, &d.generics).is_none()))
                    .or_else(|| candidates.first().copied())?
            }
        };
        let fi = decl.qualifies.iter().position(|f| f.name.name == member)?;
        for (file_idx, m) in self.ctx.program.modules.iter().enumerate() {
            if let Some(item) = m.items.iter().position(|i| matches!(i, ast::Item::Qualifier(q) if std::ptr::eq(q, decl))) {
                return self.ctx.resolution.decls.member(file_idx, item, fi + 1);
            }
        }
        None
    }

    /// [proj-query] [proj-assert] A probe of `place` as stored, for the flow
    /// pass: no narrowing alias is placed for it, as no read is made. A
    /// place the checker refused is no probe (its body is not checked).
    fn proj_probe(&mut self, place: &AExpr, expect: Option<Vec<String>>, span: Span) -> Expr {
        fn shown(e: &AExpr) -> Option<String> {
            match e {
                AExpr::Ident(id) => Some(id.name.clone()),
                AExpr::Field { base, field, .. } => Some(format!("{}.{}", shown(base)?, field.name)),
                AExpr::TupleIndex { base, index, .. } => Some(format!("{}.{index}", shown(base)?)),
                _ => None,
            }
        }
        let unit = Expr { ty: Ty::none(), span, kind: ExprKind::Unit };
        let Some(text) = shown(place) else { return unit };
        let Some(p) = self.stored_place_of(place) else { return unit };
        // [proj-query] The roots come from the place's type, where it names
        // them and every one of them.
        let owns = self.ctx.ty_of(self.file_idx, place.span()).is_some_and(|t| t.may_own());
        let roots = self.ctx.ty_of(self.file_idx, place.span()).filter(|t| !crate::types::has_rootless_proj(t)).and_then(|t| {
            let t = self.local_links(t);
            let mut names: Vec<String> = Vec::new();
            for r in t.roots_of() {
                match r {
                    Ty::ValueRef { path, .. } => {
                        let n = path.split('.').next().unwrap_or(&path).to_string();
                        if !names.contains(&n) {
                            names.push(n);
                        }
                    }
                    _ => return None,
                }
            }
            // A type naming no root says nothing either: a field read off a
            // projection is typed by its field.
            (!names.is_empty()).then_some(names)
        });
        Expr { ty: Ty::none(), span, kind: ExprKind::ProjProbe(Box::new(ProjProbe { place: p, shown: text, expect, roots, owns })) }
    }

    /// [qual-whynot] `whynot?(x is Q(…))`: `None` when the value qualifies,
    /// else the message of the first check it fails, in the order written.
    /// The subject is read per check when it is a place, and evaluated once
    /// into a temporary otherwise; a test with no predicate to call (decided
    /// statically) is `None`.
    fn why_not(&mut self, test: &AExpr, span: Span) -> Expr {
        let opt = Ty::union_of(vec![Ty::named("Str"), Ty::none()]);
        let AExpr::Is { subject, span: is_span, .. } = test else {
            return unsupported(opt, span, "`whynot?` of a non-`is` test");
        };
        let none = Expr { ty: opt.clone(), span, kind: ExprKind::MakeNone };
        let Some(checks) = self.ctx.checked.tests.get(&self.key(*is_span)).and_then(|t| t.holds()).cloned() else {
            return none;
        };
        if checks.is_empty() {
            return none;
        }
        let mut bind = Vec::new();
        let tmp = if self.stored_place_of(subject).is_some() {
            None
        } else {
            let value = self.expr(subject);
            let local = self.fresh("__subject");
            let id = self.id();
            let ty = value.ty.clone();
            bind.push(Stmt::Let { id, local: local.clone(), ty: ty.clone(), value });
            Some((local, ty))
        };
        let mut arms = Vec::new();
        for check in &checks {
            let read = |this: &mut Self| match &tmp {
                Some((local, ty)) => Expr { ty: ty.clone(), span, kind: ExprKind::Read { place: Place { root: local.clone(), steps: Vec::new() }, consume: false, moved: false } },
                None => this.expr(subject),
            };
            let subj = read(self);
            let call = self.qualifies_call(check, subj, *is_span);
            let failed = Expr { ty: Ty::named("Bool"), span, kind: ExprKind::Op { op: Op::Not, args: vec![call] } };
            let subj = read(self);
            let message = self.whynot_message(check, subj, subject.span(), span);
            let present = Expr { ty: opt.clone(), span, kind: ExprKind::Present { value: Box::new(message) } };
            arms.push((failed, Block { stmts: Vec::new(), value: Some(Box::new(present)), span }));
        }
        let id = self.id();
        let br = Expr { ty: opt, span, kind: ExprKind::Branch { id, arms, otherwise: Some(Block { stmts: Vec::new(), value: Some(Box::new(none)), span }) } };
        if bind.is_empty() {
            br
        } else {
            self.block_expr(bind, br, span)
        }
    }

    /// [qual-whynot] The message a failed `assert!(x is Q(…))` gives when it
    /// writes none: the failed check's, for a test over a place (read again,
    /// only on failure). With several checks, the first that fails says it.
    fn assert_whynot(&mut self, cond: &AExpr) -> Option<Expr> {
        let AExpr::Is { subject, span, .. } = cond else { return None };
        let checks = self.ctx.checked.tests.get(&self.key(*span)).and_then(|t| t.holds()).cloned()?;
        self.stored_place_of(subject)?;
        let (last, rest) = checks.split_last()?;
        let mut arms = Vec::new();
        for check in rest {
            let subj = self.expr(subject);
            let call = self.qualifies_call(check, subj, *span);
            let failed = Expr { ty: Ty::named("Bool"), span: *span, kind: ExprKind::Op { op: Op::Not, args: vec![call] } };
            let subj = self.expr(subject);
            let message = self.whynot_message(check, subj, subject.span(), *span);
            arms.push((failed, Block { stmts: Vec::new(), value: Some(Box::new(message)), span: *span }));
        }
        let subj = self.expr(subject);
        let last = self.whynot_message(last, subj, subject.span(), *span);
        if arms.is_empty() {
            return Some(last);
        }
        let id = self.id();
        Some(Expr { ty: Ty::named("Str"), span: *span, kind: ExprKind::Branch { id, arms, otherwise: Some(Block { stmts: Vec::new(), value: Some(Box::new(last)), span: *span }) } })
    }

    /// [qual-whynot] What a value that failed `check` is told: the
    /// qualifier's `@whynot` template, its `[name]`s filled with the subject
    /// (by the text form the checker recorded at `subject_span`, else "the
    /// value") and the check's slot values; with no `@whynot`, "`<subject>`
    /// is not Q(args)".
    fn whynot_message(&mut self, check: &crate::check::PredicateCheck, subject: Expr, subject_span: Span, span: Span) -> Expr {
        use salvo_syntax::doc::{self, TemplatePart};
        let str_ty = Ty::named("Str");
        let text = |s: String| Expr { ty: Ty::named("Str"), span, kind: ExprKind::Str(s) };
        // [qual-identity] The check names a key; the message, the name.
        let name = crate::typekey::plain(&check.name).to_string();
        let Some(target) = self.qual_fn_ref(&check.name, &subject.ty, "qualifies") else {
            return text(format!("the value is not {name}"));
        };
        let Some((fi, qf)) = self.decl_fn(&target) else {
            return text(format!("the value is not {name}"));
        };
        let params: Vec<(String, ast::Type)> = qf.params.iter().filter(|p| !p.implicit).map(|p| (p.name.name.clone(), p.ty.clone())).collect();
        let template = doc::split(&qf.docs).tag("whynot").map(|t| doc::template(&t.text));
        let subject_text = self.text_of(subject, subject_span).unwrap_or_else(|| text("the value".to_string()));
        let parts = match template {
            Some(parts) => parts,
            None => {
                let shown = if check.args.is_empty() {
                    name.clone()
                } else {
                    format!("{}({})", name, check.args.iter().map(|a| a.path.clone()).collect::<Vec<_>>().join(", "))
                };
                return Expr { ty: str_ty, span, kind: ExprKind::Concat(vec![subject_text, text(format!(" is not {shown}"))]) };
            }
        };
        let mut out: Vec<Expr> = Vec::new();
        for part in parts {
            match part {
                TemplatePart::Text(t) => out.push(text(t)),
                TemplatePart::Param(name) => match params.iter().position(|(n, _)| *n == name) {
                    Some(0) => out.push(subject_text.clone()),
                    Some(i) if i - 1 < check.args.len() => {
                        let a = &check.args[i - 1];
                        // A constant is shown as it reads; `Str` without its quotes.
                        let shown = match literal_arg(&a.path).map(|e| e.kind) {
                            Some(ExprKind::Str(s)) => Some(s),
                            Some(ExprKind::Int(v)) | Some(ExprKind::Long(v)) => Some(v.to_string()),
                            Some(ExprKind::Bool(b)) => Some(b.to_string()),
                            Some(ExprKind::Char(c)) => Some(c.to_string()),
                            _ => None,
                        };
                        match shown {
                            Some(s) => out.push(text(s)),
                            None => {
                                let ty = self.ctx.written_ty(fi, &params[i].1);
                                let value = self.slot_arg(a, ty, span);
                                match self.native_text(value, span) {
                                    Some(t) => out.push(t),
                                    None => out.push(text(a.path.clone())),
                                }
                            }
                        }
                    }
                    _ => out.push(text(format!("[{name}]"))),
                },
            }
        }
        // Adjacent text is one literal: `" is not in 1..65535"`.
        let mut merged: Vec<Expr> = Vec::new();
        for e in out {
            match (merged.last_mut().map(|l| &mut l.kind), &e.kind) {
                (Some(ExprKind::Str(prev)), ExprKind::Str(next)) => prev.push_str(next),
                _ => merged.push(e),
            }
        }
        match merged.len() {
            1 if matches!(merged[0].ty.strip_quals(), Ty::Named { name, .. } if name == "Str") => merged.pop().unwrap(),
            _ => Expr { ty: str_ty, span, kind: ExprKind::Concat(merged) },
        }
    }

    /// The file index and fn declaration a qualifier member's id names.
    fn decl_fn(&self, target: &DeclId) -> Option<(usize, ast::FnDecl)> {
        let l = self.ctx.resolution.decls.loc(*target)?;
        match self.ctx.program.modules[l.file].items.get(l.item) {
            Some(ast::Item::Qualifier(q)) => q.qualifies.as_ref().filter(|_| l.sub == 1).map(|f| (l.file, f.clone())),
            _ => None,
        }
    }

    /// [expr-pipe] `lhs |> rhs`: bind the left side to a temporary, make it the
    /// placeholder `_`, lower the right side (which reads `_`), and return the
    /// right side's value with the binding in front — a block, like the elvis.
    /// The temp owns the piped value; `_` reads it non-consuming, so the
    /// ownership rules treat it exactly as a reused local (the right side may
    /// read it more than once only when a plain local could).
    fn pipe(&mut self, lhs: &AExpr, rhs: &AExpr, span: Span) -> Expr {
        let l = self.expr(lhs);
        let piped_ty = l.ty.clone();
        let tmp = self.fresh("__piped");
        let lid = self.id();
        let bind = Stmt::Let { id: lid, local: tmp.clone(), ty: piped_ty, value: l };
        let saved = self.placeholder.replace(tmp);
        let r = self.expr(rhs);
        self.placeholder = saved;
        self.block_expr(vec![bind], r, span)
    }

    // --------------------------------------------------------- branching --

    pub(crate) fn if_expr(&mut self, branches: &[(AExpr, ast::Block)], else_block: Option<&ast::Block>, span: Span, value: bool) -> Expr {
        let ty = if value { self.ty_of(span) } else { Ty::none() };
        let id = self.id();
        let mut arms = Vec::new();
        let mut otherwise: Option<Block> = None;
        for (i, (cond, block)) in branches.iter().enumerate() {
            self.push_scope();
            // [ir-narrow] A later arm's condition may read what the earlier
            // arms' failure narrowed; such a narrowing holds only there, so
            // the rest of the chain nests in this one's `else`, after it.
            let saved = std::mem::take(&mut self.pending);
            let c = self.condition(cond);
            let cond_pending = std::mem::replace(&mut self.pending, saved);
            if i > 0 && !cond_pending.is_empty() {
                // The arm's scope stays open for the nested chain's first arm.
                let rest = self.if_chain_nested(&branches[i..], else_block, span, value, cond_pending, c);
                otherwise = Some(match (value, rest) {
                    (true, (stmts, e)) => Block { stmts, value: Some(Box::new(e)), span },
                    (false, (mut stmts, e)) => {
                        stmts.push(Stmt::Expr(e));
                        Block { stmts, value: None, span }
                    }
                });
                break;
            }
            self.pending.extend(cond_pending);
            // Bindings the test introduced are in scope for the arm.
            let narrows = std::mem::take(&mut self.pending_after_test);
            let mut b = self.with_test(Some(Justification::Cond { branch: id, arm: i }), |me| me.block(block, value));
            let mut stmts = narrows;
            stmts.append(&mut b.stmts);
            b.stmts = stmts;
            self.pop_scope();
            arms.push((c, b));
            if i + 1 == branches.len() {
                otherwise = else_block.map(|b| self.else_block(id, b, value));
            }
        }
        self.set_last_branch(id);
        Expr { ty, span, kind: ExprKind::Branch { id, arms, otherwise } }
    }

    /// [assert-trap] The Salvo location a trap names: `module:line:col` —
    /// the module path, not the file name, which depends on the loader.
    /// [node-origin] A node a stamp copied names the place a diagnostic about it
    /// would (`origin::landing`).
    pub(crate) fn location(&self, span: Span) -> String {
        crate::ir::trap_location(self.ctx.program, self.file_idx, span)
    }

    /// A condition: an expression whose `is` tests narrow what follows
    /// [ir-narrow].
    pub(crate) fn condition(&mut self, cond: &AExpr) -> Expr {
        self.require_unwrap(cond, "a condition");
        let saved = std::mem::replace(&mut self.in_condition, true);
        let c = self.expr(cond);
        self.in_condition = saved;
        c
    }

    /// The tail of an `if` chain whose first condition `c` needed the
    /// statements `pending` (narrowings) before it: those statements, then
    /// the chain from that arm on.
    fn if_chain_nested(&mut self, branches: &[(AExpr, ast::Block)], else_block: Option<&ast::Block>, span: Span, value: bool, pending: Vec<Stmt>, c: Expr) -> (Vec<Stmt>, Expr) {
        let ty = if value { self.ty_of(span) } else { Ty::none() };
        let id = self.id();
        let mut arms = Vec::new();
        let otherwise: Option<Block>;
        // The first arm's condition is already lowered, in a scope still open.
        let narrows = std::mem::take(&mut self.pending_after_test);
        let mut b = self.with_test(Some(Justification::Cond { branch: id, arm: 0 }), |me| me.block(&branches[0].1, value));
        let mut stmts = narrows;
        stmts.append(&mut b.stmts);
        b.stmts = stmts;
        self.pop_scope();
        arms.push((c, b));
        if branches.len() == 1 {
            otherwise = else_block.map(|b| self.else_block(id, b, value));
        } else {
            let e = self.if_expr(&branches[1..], else_block, span, value);
            otherwise = Some(if value { Block { stmts: Vec::new(), value: Some(Box::new(e)), span } } else { Block { stmts: vec![Stmt::Expr(e)], value: None, span } });
        }
        self.set_last_branch(id);
        (pending, Expr { ty, span, kind: ExprKind::Branch { id, arms, otherwise } })
    }

    /// [ir-narrow] An `else` is where `branch`'s tests failed, so a name they
    /// narrowed reads as what remains — justified by the branch, not by an
    /// enclosing arm's test. Lowered under the enclosing justification, the
    /// `else` of `if one is A` inside a `when`'s `is Failed` arm read `one`
    /// as that arm's index: a `ClassCastException` on Kotlin, a type error
    /// on Rust.
    fn else_block(&mut self, branch: NodeId, b: &ast::Block, value: bool) -> Block {
        let saved = self.last_branch.replace(branch);
        let out = self.with_test(None, |me| me.block(b, value));
        self.last_branch = saved;
        out
    }

    pub(crate) fn when_cond_expr(&mut self, branches: &[(AExpr, ast::Block)], else_block: Option<&ast::Block>, span: Span, value: bool) -> Expr {
        self.if_expr(branches, else_block, span, value)
    }

    pub(crate) fn when_expr(&mut self, binding: Option<&ast::Ident>, subject: &AExpr, branches: &[ast::WhenBranch], origin: Option<ast::WhenOrigin>, span: Span, value: bool) -> Expr {
        let ty = if value { self.ty_of(span) } else { Ty::none() };
        if self.ctx.checked.expr_ty.get(&self.key(subject.span())).is_some_and(|t| t.payload_union().is_some()) {
            self.require_unwrap(subject, "a `when` over the payload");
        }
        let s = self.expr_subject(subject);
        // [when-own-arm] A `when` over a name that holds one arm tests the arm's payload and leaves
        // the name the arm (the checker keys the arm by the `when`).
        let own_arm = self.ctx.checked.own_whens.contains_key(&self.key(span));
        // [union-unwrap] A one-arm subset whose payload is a union is that union by value.
        let mut subj_ty = s.ty.payload_union().unwrap_or_else(|| s.ty.clone());
        let id = self.id();
        // [when-bind] `when name = subject { … }`: bind the subject once into
        // the named local and switch on it; the arms narrow from that place.
        // The plain form switches on the subject's own stored place.
        let (prelude, subject_read, place) = match binding {
            // [when-own-arm] [when-bind] The binding is the subject, the arm it holds; the `when`
            // switches on the arm's payload, read out of the binding once.
            Some(name) if own_arm => {
                let value = match s.kind {
                    ExprKind::UnwrapArm { value, .. } => *value,
                    _ => s,
                };
                let some = self.checked_ty(subject).is_some_and(|t| t.strip_quals().is_option_some());
                let vty = value.ty.clone();
                let mut prelude = Vec::new();
                // A named union's arm is its union at run time, so the binding holds it; the `Some`
                // of an optional is its payload, so the binding is bound to the payload read out of
                // the subject's storage, as `let y = o` is.
                let at = match (&value.kind, some) {
                    (ExprKind::Read { place, .. }, true) => place.clone(),
                    _ => {
                        let local = if some { self.fresh("__subject") } else { self.bind(&name.name, vty.clone()) };
                        let lid = self.id();
                        if !some {
                            self.note_bind(lid, name);
                        }
                        prelude.push(Stmt::Let { id: lid, local: local.clone(), ty: vty.clone(), value });
                        Place { root: local, steps: Vec::new() }
                    }
                };
                match self.own_payload_of(subject, at, vty) {
                    Some((bind, payload_ty, payload)) => {
                        prelude.push(bind);
                        subj_ty = payload_ty.clone();
                        let read = Expr { ty: payload_ty.clone(), span, kind: ExprKind::Read { place: Place { root: payload.clone(), steps: Vec::new() }, consume: false, moved: false } };
                        if some {
                            let local = self.bind(&name.name, payload_ty.clone());
                            let lid = self.id();
                            self.note_bind(lid, name);
                            prelude.push(Stmt::Let { id: lid, local, ty: payload_ty, value: read.clone() });
                        }
                        (prelude, read, Some(Place { root: payload, steps: Vec::new() }))
                    }
                    None => {
                        self.error(span, messages::union_arm_reading_unrecorded_read("a `when` over the arm a binding holds", &subj_ty.to_string()));
                        let read = Expr { ty: subj_ty.clone(), span, kind: ExprKind::MakeNone };
                        (prelude, read, None)
                    }
                }
            }
            Some(name) => {
                let local = self.bind(&name.name, subj_ty.clone());
                let lid = self.id();
                self.note_bind(lid, name);
                let bind = Stmt::Let { id: lid, local: local.clone(), ty: subj_ty.clone(), value: s };
                let read = Expr { ty: subj_ty.clone(), span, kind: ExprKind::Read { place: Place { root: local.clone(), steps: Vec::new() }, consume: false, moved: false } };
                (vec![bind], read, Some(Place { root: local, steps: Vec::new() }))
            }
            // [when-own-arm] The `Some` a name was narrowed to, holding an optional, is stored as the
            // nested optional: its payload is that storage narrowed one level, read out once.
            None if own_arm && self.checked_ty(subject).is_some_and(|t| t.strip_quals().is_option_some()) => {
                let stored = self.stored_place_of(subject).map(|place| match self.storage.get(&place.root) {
                    Some((root, _)) if place.steps.is_empty() && self.is_narrowing(&place.root) => Place { root: root.clone(), steps: Vec::new() },
                    _ => place,
                });
                let from_ty = self.ctx.checked.flow_stored(self.key(subject.span())).map(|t| self.ctx.ir_ty(t)).unwrap_or_else(|| s.ty.clone());
                match stored.and_then(|at| self.own_payload_of(subject, at, from_ty)) {
                    Some((bind, payload_ty, local)) => {
                        subj_ty = payload_ty.clone();
                        let read = Expr { ty: payload_ty, span, kind: ExprKind::Read { place: Place { root: local.clone(), steps: Vec::new() }, consume: false, moved: false } };
                        (vec![bind], read, Some(Place { root: local, steps: Vec::new() }))
                    }
                    // [backend-never-wrong] No storage to read the payload out of: refused, never
                    // tested at the wrong level.
                    None => {
                        self.error(span, messages::union_arm_reading_unrecorded_read("a `when` over the `Some` a name holds", &subj_ty.to_string()));
                        (Vec::new(), s, None)
                    }
                }
            }
            // [union-arm-reading] The payload of one arm held as its union is read out once, and
            // the arms narrow from it.
            None if matches!(s.kind, ExprKind::UnwrapArm { .. }) => {
                let local = self.fresh("__payload");
                let lid = self.id();
                let bind = Stmt::Let { id: lid, local: local.clone(), ty: subj_ty.clone(), value: s };
                let read = Expr { ty: subj_ty.clone(), span, kind: ExprKind::Read { place: Place { root: local.clone(), steps: Vec::new() }, consume: false, moved: false } };
                (vec![bind], read, Some(Place { root: local, steps: Vec::new() }))
            }
            None => {
                let place = self.stored_place_of(subject);
                (Vec::new(), s, place)
            }
        };
        // [free-union] A head that reaches through a row arm (a member, a member's tag) is no
        // arm of one switch: the `when` is a chain of tests, in order.
        let reaches = branches.iter().any(|br| self.ctx.checked.tests.get(&self.key(br.span)).and_then(|t| t.arms()).is_some_and(|t| t.reach.is_some()));
        if let (true, Some(place)) = (reaches, place.clone()) {
            let chain = self.when_chain(binding, subject, branches, subject_read, place, ty, span, value, own_arm);
            return if prelude.is_empty() { chain } else { self.block_expr(prelude, chain, span) };
        }
        let mut arms = Vec::new();
        for br in branches {
            let (body, test_at) = (&br.body, br.span);
            let i = arms.len();
            let test = self.ctx.checked.tests.get(&self.key(test_at)).and_then(|t| t.arms()).cloned();
            // [when-lowered] A lowered form's `#{last}` arm is whatever the
            // kept arms left, so it is the switch's `else`.
            let arm_test = match &test {
                _ if br.hole == Some(ast::ArmHole::Last) => ArmTest::Else,
                Some(t) => arm_test(t),
                None => ArmTest::Else,
            };
            self.push_scope();
            let mut stmts = Vec::new();
            // [when-bind-one-arm] A subject that is one arm (a one-arm subset) has nothing for a head to
            // test: the head's binder is bound as the binder of a decided `is` test is [is-narrowing].
            let decided_binder = match (&br.binding, &place) {
                (Some(b), Some(place)) if br.hole.is_none() && !own_arm && !is_generated_binder(&b.name) && self.checked_ty(subject).is_some_and(|t| { let t = t.strip_quals(); t.is_one_arm_subset() && !t.is_option() && t.one_arm_payload_set().is_none() }) => Some((b.clone(), place.clone())),
                _ => None,
            };
            if let Some((b, place)) = decided_binder {
                stmts.extend(self.bind_decided_arm(&b, subject, place, br.span));
            } else if let (Some(t), Some(place)) = (&test, place.clone()) {
                if let Some(arm_ty) = self.narrowed_ty_of_test(&subj_ty, t).filter(|t| !t.is_none_ty()) {
                    // [option-arms] An arm of one tagged arm and `None` is held as its union's
                    // optional, as the checker reads it: the narrowing keeps the subject's form.
                    let arm_ty = self.held_optional_arm(subject, t).unwrap_or(arm_ty);
                    let name = br.binding.as_ref().map(|b| b.name.clone()).or_else(|| match subject {
                        // The binding form narrows its binding, not the expression it was bound from.
                        AExpr::Ident(n) if binding.is_none() && !own_arm => Some(n.name.clone()),
                        _ => None,
                    });
                    if let Some(name) = name {
                        if br.binding.is_some() {
                            let bty = self.ty_of(br.binding.as_ref().unwrap().span).or_unknown(Some(arm_ty.clone())).unwrap_or(arm_ty.clone());
                            let local = self.binding_local(&name, bty.clone());
                            let b = br.binding.as_ref().unwrap();
                            // [op-safe-nav] [pick-kept-binder] The kept arm of a lowered `?.` binds its
                            // generated binder under the hint a backend reads to write a native chain.
                            let because = match (origin, br.hole) {
                                (Some(ast::WhenOrigin::SafeNav), Some(ast::ArmHole::Kept)) => Justification::SafeNav { switch: id },
                                _ => Justification::Arm { switch: id, arm: i },
                            };
                            // [union-arm-reading] One arm held as its union, the optional's one runtime
                            // arm (`is Bad b` over `get(vs, 0)` of a `List<Bad (Str | Bool)>`): the
                            // binding reads the union out first, then the arm's payload.
                            if let Some(held) = self.held_optional_payload(subject, &arm_ty).filter(|_| !crate::types::same_repr(&bty, &arm_ty)) {
                                let step = self.fresh("__arm");
                                let nid = self.id();
                                stmts.push(Stmt::Narrow { trace: None, id: nid, local: step.clone(), ty: arm_ty.clone(), from: place, from_ty: subj_ty.clone(), because });
                                let bid = self.id();
                                self.note_narrow_bind(bid, b);
                                stmts.push(Stmt::Narrow { trace: None, id: bid, local: local.clone(), ty: bty, from: Place { root: step.clone(), steps: Vec::new() }, from_ty: arm_ty.clone(), because: Justification::Held { arm: held, bound: true } });
                                self.held_union.insert(local, (step, arm_ty.clone()));
                            } else {
                                stmts.extend(self.bind_arm(local, bty, place, subj_ty.clone(), Some(arm_ty.clone()), because, b));
                            }
                        } else {
                            stmts.push(self.narrow_in_arm(&name, place, subj_ty.clone(), arm_ty, Justification::Arm { switch: id, arm: i }));
                        }
                    }
                } else if let Some(b) = br.binding.as_ref().filter(|_| br.hole.is_some()) {
                    // [pick-kept-binder] [union-narrow] A pick that keeps several arms of a set binds
                    // the subset, which is its ceiling's own runtime union: the binder is the subject.
                    let local = self.binding_local(&b.name, subj_ty.clone());
                    stmts.extend(self.bind_arm(local, subj_ty.clone(), place, subj_ty.clone(), None, Justification::Arm { switch: id, arm: i }, b));
                }
            }
            if let Some(b) = br.binding.as_ref().filter(|b| (is_generated_binder(&b.name) || own_arm) && !binds_local(&stmts, &b.name)) {
                self.bind_whole_subject(b, place.clone(), &subj_ty, Justification::Arm { switch: id, arm: i }, &mut stmts);
            }
            // [op-safe-nav] The kept arm of a lowered `?.` narrows its
            // receiver for the link: the hint a backend reads to write a
            // native optional chain.
            let just = match (origin, br.hole) {
                (Some(ast::WhenOrigin::SafeNav), Some(ast::ArmHole::Kept)) => Justification::SafeNav { switch: id },
                _ => Justification::Arm { switch: id, arm: i },
            };
            let mut b = self.with_test(Some(just), |me| me.block(&body, value));
            // [when-lowered] [op-elvis] The value a `?:` picks moves out of
            // the temporary it was evaluated into: nothing else can read it.
            if origin == Some(ast::WhenOrigin::Pick) && binding.is_some() && br.hole == Some(ast::ArmHole::Kept) {
                if let Some(v) = b.value.as_mut() {
                    consume_under_coercions(v);
                }
            }
            stmts.append(&mut b.stmts);
            b.stmts = stmts;
            self.pop_scope();
            arms.push(SwitchArm { test: arm_test, body: b });
        }
        // [when-exhaustive] [ir-switch] When the checker proved the arms cover every
        // runtime arm and no branch wrote an `else`, the fallthrough is
        // dead. Record that in the IR as an explicit `Else` arm trapping as
        // unreachable, so the backends emit it rather than each synthesizing
        // its own fallthrough. (A written `else` already produced an `Else`
        // arm above; `non_null`, pass-loops and actor dispatch supply their
        // own, so this is the one else-less `Switch` shape.)
        if self.ctx.checked.when_missing.get(&self.key(span)).is_some_and(|m| m.is_empty()) && !arms.iter().any(|a| matches!(a.test, ArmTest::Else)) {
            let msg = crate::ir::nodes::DEAD_ELSE.to_string();
            let trap = Expr { ty: Ty::Never, span, kind: ExprKind::Unreachable { message: Some(Box::new(Expr { ty: Ty::named("Str"), span, kind: ExprKind::Str(msg) })), at: self.location(span) } };
            arms.push(SwitchArm { test: ArmTest::Else, body: Block { stmts: vec![Stmt::Expr(trap)], value: None, span } });
        }
        self.set_last_branch(id);
        let switch = Expr { ty: ty.clone(), span, kind: ExprKind::Switch { id, subject: Box::new(subject_read), arms } };
        if prelude.is_empty() {
            switch
        } else {
            self.block_expr(prelude, switch, span)
        }
    }

    /// [when-own-arm] The type the checker gave `subject`.
    fn checked_ty(&self, subject: &AExpr) -> Option<Ty> {
        self.ctx.checked.ty_of(self.file_idx, subject.span()).cloned()
    }

    /// [when-own-arm] The arm's payload a `when` over a name narrowed to one arm tests, read out of
    /// `at` (where the subject's value is stored, at `from_ty`) once: the narrowing of an optional's
    /// storage one level for the `Some` of a nested optional, as `let Some inner = o` makes one,
    /// and the arm's unwrap for a named union's. `None` when the subject holds no such arm.
    fn own_payload_of(&mut self, subject: &AExpr, at: Place, from_ty: Ty) -> Option<(Stmt, Ty, Local)> {
        let subject_ty = self.checked_ty(subject)?;
        let eff = crate::check::own_arm_when(&subject_ty)?.eff;
        let ty = self.ctx.ir_ty(&eff);
        let local = self.fresh("__payload");
        let id = self.id();
        if !subject_ty.strip_quals().is_option_some() {
            let span = subject.span();
            let read = Expr { ty: from_ty, span, kind: ExprKind::Read { place: at, consume: false, moved: false } };
            let unwrap = crate::check::Convert { steps: vec![crate::check::ConvertStep::UnwrapArm { from: subject_ty.strip_quals().clone() }] };
            let value = apply_convert(&unwrap, read, span);
            return Some((Stmt::Let { id, local: local.clone(), ty: ty.clone(), value }, ty, local));
        }
        // A payload of several runtime arms is no one arm index: the narrowing is justified as a
        // read of the narrowed name.
        let because = if from_ty.strip_quals().value_arms().len() >= 2 {
            match (self.current_test, self.last_branch) {
                (Some(j), _) => j,
                (None, Some(b)) => Justification::After { branch: b, arm: 0 },
                (None, None) => return None,
            }
        } else {
            Justification::Held { arm: 0, bound: true }
        };
        Some((Stmt::Narrow { trace: None, id, local: local.clone(), ty: ty.clone(), from: at, from_ty, because }, ty, local))
    }

    /// [pick-kept-binder] Binds a branch's binder that no arm narrowing bound (a head the checker
    /// decided, a set the subject already is) to the subject whole; with no stored subject to bind
    /// it from, refuses, rather than emit a read of nothing.
    fn bind_whole_subject(&mut self, b: &ast::Ident, place: Option<Place>, subj_ty: &Ty, because: Justification, stmts: &mut Vec<Stmt>) {
        let Some(place) = place else {
            self.error(b.span, messages::pick_kept_binder_unbound(&b.name));
            return;
        };
        let local = self.binding_local(&b.name, subj_ty.clone());
        stmts.extend(self.bind_arm(local, subj_ty.clone(), place, subj_ty.clone(), None, because, b));
    }

    /// [free-union] A `when` some of whose heads reach through a row arm, as a chain of
    /// tests over the subject stored at `place`, each branch narrowing it as its head does;
    /// an exhaustive one ends in an unreachable trap.
    #[allow(clippy::too_many_arguments)]
    fn when_chain(&mut self, binding: Option<&ast::Ident>, subject: &AExpr, branches: &[ast::WhenBranch], subject_read: Expr, place: Place, ty: Ty, span: Span, value: bool, own_arm: bool) -> Expr {
        let id = self.id();
        let mut arms = Vec::new();
        let mut otherwise = None;
        for br in branches {
            let test = self.ctx.checked.tests.get(&self.key(br.span)).and_then(|t| t.arms()).cloned();
            let Some(test) = test.filter(|_| br.hole != Some(ast::ArmHole::Last)) else {
                // An `else` (a head the checker decided): what the chain has not taken.
                self.push_scope();
                let mut stmts = Vec::new();
                if let Some(b) = br.binding.as_ref().filter(|b| is_generated_binder(&b.name)) {
                    let subj_ty = subject_read.ty.clone();
                    self.bind_whole_subject(b, Some(place.clone()), &subj_ty, Justification::Arm { switch: id, arm: arms.len() }, &mut stmts);
                }
                let mut b = self.block(&br.body, value);
                stmts.append(&mut b.stmts);
                b.stmts = stmts;
                self.pop_scope();
                otherwise = Some(b);
                break;
            };
            let name = br.binding.as_ref().map(|b| b.name.clone()).or_else(|| match subject {
                AExpr::Ident(n) if binding.is_none() && !own_arm => Some(n.name.clone()),
                // [when-bind] The binding form narrows its binding, level by level, unless the
                // binding holds an arm whose payload the `when` tests [when-own-arm].
                _ => binding.filter(|_| !own_arm).map(|b| b.name.clone()),
            });
            self.push_scope();
            let (cond, mut stmts) = self.reach_chain(subject_read.clone(), place.clone(), test, name.as_deref(), br.binding.as_ref(), br.span);
            let mut b = self.with_test(Some(Justification::Arm { switch: id, arm: arms.len() }), |me| me.block(&br.body, value));
            self.pop_scope();
            stmts.append(&mut b.stmts);
            b.stmts = stmts;
            arms.push((cond, b));
        }
        if otherwise.is_none() && self.ctx.checked.when_missing.get(&self.key(span)).is_some_and(|m| m.is_empty()) {
            let msg = crate::ir::nodes::DEAD_ELSE.to_string();
            let trap = Expr { ty: Ty::Never, span, kind: ExprKind::Unreachable { message: Some(Box::new(Expr { ty: Ty::named("Str"), span, kind: ExprKind::Str(msg) })), at: self.location(span) } };
            otherwise = Some(Block { stmts: vec![Stmt::Expr(trap)], value: None, span });
        }
        self.set_last_branch(id);
        Expr { ty, span, kind: ExprKind::Branch { id, arms, otherwise } }
    }

    // ------------------------------------------------------------- loops --

    /// `while c { body } else { e }`, as a statement; with `result`, the
    /// loop's value goes to that local.
    pub(crate) fn while_stmt(&mut self, cond: &AExpr, body: &ast::Block, else_block: Option<&ast::Block>, span: Span, result: Option<(Local, Ty)>) -> Vec<Stmt> {
        let mut out = Vec::new();
        let ran = else_block.map(|_| self.fresh("__ran"));
        if let Some((r, t)) = &result {
            let id = self.id();
            out.push(Stmt::Let { id, local: r.clone(), ty: t.clone(), value: Expr { ty: t.clone(), span, kind: ExprKind::MakeNone } });
        }
        if let Some(r) = &ran {
            let id = self.id();
            out.push(Stmt::Let { id, local: r.clone(), ty: Ty::named("Bool"), value: Expr { ty: Ty::named("Bool"), span, kind: ExprKind::Bool(false) } });
        }
        let loop_id = self.id();
        self.fate.loop_spans.insert(loop_id.0, span);
        self.unnarrow_written(Some(cond), body);
        self.push_scope();
        self.loops += 1;
        self.loop_results.push(result.as_ref().map(|(r, _)| r.clone()));
        let mut stmts = Vec::new();
        // [loop-never] A literal-`true` condition needs no exit test: emit a
        // bare infinite loop, so the host's own never-typing applies (rustc
        // reads `loop {}` as `!`; a `loop { if !true { break } }` as `()`).
        // The `while true` idiom therefore lowers to a true infinite loop on
        // both backends, which is what makes a non-escaping one diverge.
        let always = matches!(cond, AExpr::Bool { value: true, .. });
        let body_just = if !always {
            let saved_pending = std::mem::take(&mut self.pending);
            let c = self.condition(cond);
            stmts.append(&mut self.pending);
            self.pending = saved_pending;
            let narrows = std::mem::take(&mut self.pending_after_test);
            let not = Expr { ty: Ty::named("Bool"), span, kind: ExprKind::Op { op: Op::Not, args: vec![c] } };
            let bid = self.id();
            stmts.push(Stmt::Expr(Expr { ty: Ty::none(), span, kind: ExprKind::Branch { id: bid, arms: vec![(not, Block { stmts: vec![Stmt::Break], value: None, span })], otherwise: None } }));
            stmts.extend(narrows);
            Some(Justification::Cond { branch: bid, arm: 0 })
        } else {
            None
        };
        if let Some(r) = &ran {
            stmts.push(Stmt::Assign { place: Place { root: r.clone(), steps: Vec::new() }, value: Expr { ty: Ty::named("Bool"), span, kind: ExprKind::Bool(true) } });
        }
        let b = self.with_test(body_just, |me| me.block(body, result.is_some()));
        stmts.extend(b.stmts);
        match (b.value, &result) {
            (Some(v), Some((r, _))) if loop_body_value(&v) => stmts.push(Stmt::Assign { place: Place { root: r.clone(), steps: Vec::new() }, value: *v }),
            (Some(v), _) => stmts.push(Stmt::Expr(*v)),
            _ => {}
        }
        self.loop_results.pop();
        self.loops -= 1;
        self.pop_scope();
        out.push(Stmt::Loop { id: loop_id, kind: LoopKind::Plain, body: Block { stmts, value: None, span: body.span } });
        if let (Some(r), Some(eb)) = (ran, else_block) {
            let b = self.block(eb, result.is_some());
            let mut arm = b;
            if let (Some(v), Some((res, _))) = (arm.value.take(), &result) {
                arm.stmts.push(Stmt::Assign { place: Place { root: res.clone(), steps: Vec::new() }, value: *v });
            }
            let not_ran = Expr { ty: Ty::named("Bool"), span, kind: ExprKind::Op { op: Op::Not, args: vec![Expr { ty: Ty::named("Bool"), span, kind: ExprKind::Read { place: Place { root: r, steps: Vec::new() }, consume: false, moved: false } }] } };
            let id = self.id();
            out.push(Stmt::Expr(Expr { ty: Ty::none(), span, kind: ExprKind::Branch { id, arms: vec![(not_ran, arm)], otherwise: None } }));
        }
        out
    }

    /// [loop-do] `do { body } while cond`: a `loop` whose first pass skips
    /// the test, by a flag set before it and cleared after it, so a
    /// `continue` reaches the test as it does in a `while`:
    ///
    /// ```text
    /// bind#1 let __first~1: Bool = true
    /// loop#2 {
    ///   branch#3 cond#0 !(read __first~1) {
    ///     branch#4 cond#0 !(c) {
    ///       break
    ///     }
    ///   }
    ///   assign __first~1 = false
    ///   …body…
    /// }
    /// ```
    ///
    /// The loop is marked `LoopKind::DoWhile`, for a backend with a loop of
    /// this shape. The test is lowered in a scope of its own: what it
    /// narrows holds on the back edge only, so the body reads a narrowed
    /// name through what the checker found at each read (the join of the
    /// entry and the back edge), justified by `Justification::DoBody`.
    pub(crate) fn do_while_stmt(&mut self, body: &ast::Block, cond: &AExpr, span: Span) -> Vec<Stmt> {
        let bool_ty = Ty::named("Bool");
        let flag = self.fresh("__first");
        let read_flag = Expr { ty: bool_ty.clone(), span, kind: ExprKind::Read { place: Place { root: flag.clone(), steps: Vec::new() }, consume: false, moved: false } };
        let id = self.id();
        let mut out = vec![Stmt::Let { id, local: flag.clone(), ty: bool_ty.clone(), value: Expr { ty: bool_ty.clone(), span, kind: ExprKind::Bool(true) } }];
        let loop_id = self.id();
        self.fate.loop_spans.insert(loop_id.0, span);
        self.unnarrow_written(Some(cond), body);
        self.push_scope();
        self.loops += 1;
        self.loop_results.push(None);
        let fid = self.id();
        self.push_scope();
        let saved_pending = std::mem::take(&mut self.pending);
        let saved_after = std::mem::take(&mut self.pending_after_test);
        let c = self.condition(cond);
        let mut test = std::mem::replace(&mut self.pending, saved_pending);
        self.pending_after_test = saved_after;
        self.pop_scope();
        let not = Expr { ty: bool_ty.clone(), span, kind: ExprKind::Op { op: Op::Not, args: vec![c] } };
        let bid = self.id();
        test.push(Stmt::Expr(Expr { ty: Ty::none(), span, kind: ExprKind::Branch { id: bid, arms: vec![(not, Block { stmts: vec![Stmt::Break], value: None, span })], otherwise: None } }));
        let later = Expr { ty: bool_ty.clone(), span, kind: ExprKind::Op { op: Op::Not, args: vec![read_flag] } };
        let mut stmts = vec![
            Stmt::Expr(Expr { ty: Ty::none(), span, kind: ExprKind::Branch { id: fid, arms: vec![(later, Block { stmts: test, value: None, span })], otherwise: None } }),
            Stmt::Assign { place: Place { root: flag, steps: Vec::new() }, value: Expr { ty: bool_ty, span, kind: ExprKind::Bool(false) } },
        ];
        let b = self.with_test(Some(Justification::DoBody { loop_: loop_id }), |me| me.block(body, false));
        stmts.extend(b.stmts);
        if let Some(v) = b.value {
            stmts.push(Stmt::Expr(*v));
        }
        self.loop_results.pop();
        self.loops -= 1;
        self.pop_scope();
        out.push(Stmt::Loop { id: loop_id, kind: LoopKind::DoWhile, body: Block { stmts, value: None, span: body.span } });
        out
    }

    pub(crate) fn for_stmt(&mut self, pattern: &Pattern, iterable: &AExpr, body: &ast::Block, else_block: Option<&ast::Block>, span: Span, result: Option<(Local, Ty)>) -> Vec<Stmt> {
        self.require_unwrap(iterable, "a `for` subject");
        let mut out = Vec::new();
        let ran = else_block.map(|_| self.fresh("__ran"));
        if let Some((r, t)) = &result {
            let id = self.id();
            out.push(Stmt::Let { id, local: r.clone(), ty: t.clone(), value: Expr { ty: t.clone(), span, kind: ExprKind::MakeNone } });
        }
        if let Some(r) = &ran {
            let id = self.id();
            out.push(Stmt::Let { id, local: r.clone(), ty: Ty::named("Bool"), value: Expr { ty: Ty::named("Bool"), span, kind: ExprKind::Bool(false) } });
        }
        let driver = self.ctx.checked.for_drivers.get(&self.key(iterable.span())).cloned();
        // [iter-step-call] a step call is re-invoked each turn, so it is
        // lowered inside the loop; every other subject is evaluated once.
        let step_call = driver.as_ref().is_some_and(|d| d.step_call);
        let mut subject = if step_call { Expr { ty: Ty::Unknown, span, kind: ExprKind::Unit } } else { self.expr(iterable) };
        let mut elem_ty = match pattern {
            Pattern::Ident(id) => self.ty_of(id.span),
            other => self.ty_of(other.span()),
        };
        // [fate-move-mode] a body that consumes the loop variable makes the
        // loop iterate by value: the subject is consumed, each element owned.
        if driver.is_none() && self.ctx.mode(self.key(iterable.span())) {
            self.consume_if_owned(&mut subject);
            if matches!(subject.through_arm().kind, ExprKind::Read { consume: true, .. }) {
                elem_ty = elem_ty.remove_quals(&crate::types::proj_names());
            }
        }
        self.unnarrow_written(step_call.then_some(iterable), body);
        self.push_scope();
        self.loops += 1;
        self.loop_results.push(result.as_ref().map(|(r, _)| r.clone()));
        let loop_id = self.id();
        self.fate.loop_spans.insert(loop_id.0, span);
        // [fate-poison] A loop that walks by value owns what it walks: its
        // pass is a view of nothing.
        let by_value = driver.is_none() && matches!(subject.through_arm().kind, ExprKind::Read { consume: true, .. });
        let pass_links = if by_value { Vec::new() } else { self.ctx.pass_links(self.key(iterable.span())) };
        if !pass_links.is_empty() {
            self.fate.pass_links.insert(loop_id.0, pass_links);
        }
        let mut stmts = Vec::new();
        let bind_pattern = |me: &mut Self, value: Expr, stmts: &mut Vec<Stmt>| match pattern {
            Pattern::Ident(id) => {
                let local = me.bind(&id.name, value.ty.clone());
                let nid = me.id();
                me.note_bind(nid, id);
                stmts.push(Stmt::Let { id: nid, local, ty: value.ty.clone(), value });
            }
            other => {
                let ty = value.ty.clone();
                stmts.extend(me.destructure_value(other, value, ty, "__elem", span));
            }
        };
        let mut pass_tys: Vec<(Local, Ty)> = Vec::new();
        match driver {
            Some(d) => {
                // The pass: minted, or the subject itself.
                let pass = self.fresh("__pass");
                let node = self.key(iterable.span());
                let minted = match &d.mint {
                    // [iter-mint] `next(iter(c))`: the `iter`, once.
                    Some(pass_ty) => {
                        self.for_call(node.synthetic(crate::check::Key::FOR_ITER), vec![subject], self.ctx.ir_ty(pass_ty), span)
                    }
                    None => subject,
                };
                // [iter-drive-in-place] A named pass is driven where it
                // lives: the place itself, with no local of the loop's.
                let in_place = match &minted.through_arm().kind {
                    ExprKind::Read { place, .. } if place.steps.is_empty() && !step_call => Some(place.root.clone()),
                    _ => None,
                };
                // [union-arm-reading] A pass held as one arm of its union is driven through
                // the unwrap its read carries, each turn.
                let mut pass_read: Option<Expr> = None;
                let pass = match in_place {
                    Some(root) => {
                        let ty = minted.ty.clone();
                        pass_tys.push((root.clone(), ty));
                        if matches!(minted.kind, ExprKind::UnwrapArm { .. }) {
                            let mut read = minted.clone();
                            if let ExprKind::Read { consume, moved, .. } = &mut read.through_arm_mut().kind {
                                *consume = false;
                                *moved = false;
                            }
                            pass_read = Some(read);
                        }
                        root
                    }
                    None => {
                        if !step_call {
                            let mid = self.id();
                            pass_tys.push((pass.clone(), minted.ty.clone()));
                            out.push(Stmt::Let { id: mid, local: pass.clone(), ty: minted.ty.clone(), value: minted });
                        }
                        pass
                    }
                };
                let step = self.fresh("__step");
                let step_ty = self.ctx.ir_ty(&Ty::optional(elem_ty.clone()));
                let sid = self.id();
                let step_value = if step_call {
                    self.expr(iterable)
                } else {
                    let pass_ty = pass_tys.iter().find(|(l, _)| *l == pass).map(|(_, t)| t.clone()).unwrap_or(Ty::Unknown);
                    let it = pass_read.unwrap_or_else(|| Expr { ty: pass_ty, span, kind: ExprKind::Read { place: Place { root: pass.clone(), steps: Vec::new() }, consume: false, moved: false } });
                    self.for_call(node.synthetic(crate::check::Key::FOR_NEXT), vec![it], step_ty.clone(), span)
                };
                stmts.push(Stmt::Let { id: sid, local: step.clone(), ty: step_ty.clone(), value: step_value });
                // [iter-option] The element is every arm of the step but its `None`: an element
                // that is a union (`Result<Str, Str>?`) is held as its arms beside the `None`.
                let element_test = match step_ty.runtime_view().arms().iter().filter(|a| !a.is_none_ty()).count() {
                    0 | 1 => ArmTest::Arm(0),
                    n => ArmTest::Arms((0..n).collect()),
                };
                let swid = self.id();
                let nar = self.fresh("__emitted");
                let nid = self.id();
                let narrow = Stmt::Narrow { trace: None, id: nid, local: nar.clone(), ty: elem_ty.clone(), from: Place { root: step.clone(), steps: Vec::new() }, from_ty: step_ty.clone(), because: Justification::Arm { switch: swid, arm: 0 } };
                let mut arm_stmts = vec![narrow];
                bind_pattern(self, Expr { ty: elem_ty.clone(), span, kind: ExprKind::Read { place: Place { root: nar, steps: Vec::new() }, consume: true, moved: false } }, &mut arm_stmts);
                if let Some(r) = &ran {
                    arm_stmts.push(Stmt::Assign { place: Place { root: r.clone(), steps: Vec::new() }, value: Expr { ty: Ty::named("Bool"), span, kind: ExprKind::Bool(true) } });
                }
                let b = self.block(body, result.is_some());
                arm_stmts.extend(b.stmts);
                match (b.value, &result) {
                    (Some(v), Some((r, _))) if loop_body_value(&v) => arm_stmts.push(Stmt::Assign { place: Place { root: r.clone(), steps: Vec::new() }, value: *v }),
                    (Some(v), _) => arm_stmts.push(Stmt::Expr(*v)),
                    _ => {}
                }
                stmts.push(Stmt::Expr(Expr {
                    ty: Ty::none(),
                    span,
                    kind: ExprKind::Switch {
                        id: swid,
                        subject: Box::new(Expr { ty: step_ty, span, kind: ExprKind::Read { place: Place { root: step, steps: Vec::new() }, consume: false, moved: false } }),
                        arms: vec![
                            SwitchArm { test: element_test, body: Block { stmts: arm_stmts, value: None, span: body.span } },
                            SwitchArm { test: ArmTest::Else, body: Block { stmts: vec![Stmt::Break], value: None, span } },
                        ],
                    },
                }));
                self.loop_results.pop();
                self.loops -= 1;
                self.pop_scope();
                out.push(Stmt::Loop { id: loop_id, kind: LoopKind::Plain, body: Block { stmts, value: None, span: body.span } });
            }
            None => {
                // [iter-for-native] an intrinsic container.
                let local = match pattern {
                    Pattern::Ident(id) => {
                        let local = self.bind(&id.name, elem_ty.clone());
                        self.note_bind(loop_id, id);
                        local
                    }
                    other => {
                        let tmp = self.fresh("__elem");
                        stmts.extend(self.destructure(other, tmp.clone(), span));
                        tmp
                    }
                };
                // [fate-move-mode] What the loop binds, for the flow pass to
                // find a move out of it: the element, or every name the
                // pattern destructures (all in the loop's scope so far).
                let loop_key = self.key(iterable.span());
                let bound: Vec<String> = self.scopes.last().map(|s| s.values().map(|b| b.local.0.clone()).collect()).unwrap_or_default();
                self.fate.for_bindings.insert(local.0.clone(), loop_key);
                for b in bound {
                    self.fate.for_bindings.insert(b, loop_key);
                }
                if let Some(r) = &ran {
                    stmts.push(Stmt::Assign { place: Place { root: r.clone(), steps: Vec::new() }, value: Expr { ty: Ty::named("Bool"), span, kind: ExprKind::Bool(true) } });
                }
                let b = self.block(body, result.is_some());
                stmts.extend(b.stmts);
                match (b.value, &result) {
                    (Some(v), Some((r, _))) if loop_body_value(&v) => stmts.push(Stmt::Assign { place: Place { root: r.clone(), steps: Vec::new() }, value: *v }),
                    (Some(v), _) => stmts.push(Stmt::Expr(*v)),
                    _ => {}
                }
                self.loop_results.pop();
                self.loops -= 1;
                self.pop_scope();
                out.push(Stmt::ForEach { id: loop_id, local, ty: elem_ty, iterable: subject, body: Block { stmts, value: None, span: body.span } });
            }
        }
        if let (Some(r), Some(eb)) = (ran, else_block) {
            let mut arm = self.block(eb, result.is_some());
            if let (Some(v), Some((res, _))) = (arm.value.take(), &result) {
                arm.stmts.push(Stmt::Assign { place: Place { root: res.clone(), steps: Vec::new() }, value: *v });
            }
            let not_ran = Expr { ty: Ty::named("Bool"), span, kind: ExprKind::Op { op: Op::Not, args: vec![Expr { ty: Ty::named("Bool"), span, kind: ExprKind::Read { place: Place { root: r, steps: Vec::new() }, consume: false, moved: false } }] } };
            let id = self.id();
            out.push(Stmt::Expr(Expr { ty: Ty::none(), span, kind: ExprKind::Branch { id, arms: vec![(not_ran, arm)], otherwise: None } }));
        }
        out
    }

    // --------------------------------------------------------------- use --

    /// [effect-eff-handle] `eff[a, b]` / `eff[*]` merge: a handle (single or tuple)
    /// carrying the result effects, one handle each. For `eff[*]` each comes
    /// from the scope's bound handle (`effect_instance`); for explicit items,
    /// from the merged handle values, matched by effect.
    pub(crate) fn merge_expr(&mut self, items: &[AExpr], all: bool, span: Span) -> Expr {
        let ty = self.ty_of(span);
        let effects: Vec<Ty> = self.ctx.handles_at(self.key(span));
        if all {
            // Each result effect is read from its handle bound in scope, as
            // the checker named it [effect-instance].
            let read: Vec<Instance> = self.ctx.checked.effects_passed.get(&self.key(span)).and_then(EffectsPassed::leading).cloned().unwrap_or_default();
            let reads: Vec<Expr> = read.iter().map(|i| self.effect_instance(i, span)).collect();
            let value = match reads.len() {
                // [effect-var] `eff[]`, the empty handle.
                0 => Expr { ty, span, kind: ExprKind::Tuple(Vec::new()) },
                1 => reads.into_iter().next().unwrap(),
                _ => Expr { ty, span, kind: ExprKind::Tuple(reads) },
            };
            return value;
        }
        // Explicit items: bind each once, gather its per-effect handles, then
        // assemble the result in `effects` order.
        let mut stmts: Vec<Stmt> = Vec::new();
        let mut carried: Vec<(Ty, Expr)> = Vec::new();
        for item in items {
            let v = self.expr(item);
            let vty = v.ty.clone();
            let tmp = self.fresh("__merge");
            let id = self.id();
            stmts.push(Stmt::Let { id, local: tmp.clone(), ty: vty.clone(), value: v });
            match vty.strip_quals() {
                Ty::Tuple(elems) => {
                    for (i, et) in elems.iter().enumerate() {
                        if let Some(eff) = handle_effect(et) {
                            let read = Expr { ty: et.clone(), span, kind: ExprKind::Read { place: Place { root: tmp.clone(), steps: vec![Step::Tuple(i)] }, consume: false, moved: false } };
                            carried.push((eff, read));
                        }
                    }
                }
                other @ (Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } | _) => {
                    if let Some(eff) = handle_effect(other) {
                        let read = Expr { ty: vty.clone(), span, kind: ExprKind::Read { place: Place { root: tmp.clone(), steps: Vec::new() }, consume: false, moved: false } };
                        carried.push((eff, read));
                    }
                }
            }
        }
        let reads: Vec<Expr> = effects
            .iter()
            .map(|e| {
                carried
                    .iter()
                    .find(|(ce, _)| ce == e)
                    .map(|(_, ex)| ex.clone())
                    .unwrap_or_else(|| unsupported(Ty::named_plain("Eff", vec![e.clone()]), span, "merge: effect not among items"))
            })
            .collect();
        let value = match reads.len() {
            // [effect-var] `eff[]`, the empty handle.
            0 => Expr { ty, span, kind: ExprKind::Tuple(Vec::new()) },
            1 => reads.into_iter().next().unwrap(),
            _ => Expr { ty, span, kind: ExprKind::Tuple(reads) },
        };
        self.block_expr(stmts, value, span)
    }

    /// [effect-eff-handle] `e[A, B]` projection: a non-consuming copy of the handles
    /// carrying the requested effects, picked out of the base (a single handle
    /// or a tuple of handles). Yields the one handle (single) or a tuple of
    /// them (several), reading the base's elements by position — the base is
    /// bound once so a computed base is not re-evaluated.
    pub(crate) fn project_expr(&mut self, base: &AExpr, span: Span) -> Expr {
        let ty = self.ty_of(span);
        let want: Vec<Ty> = self.ctx.handles_at(self.key(span));
        let b = self.expr(base);
        let base_ty = b.ty.clone();
        let single = !matches!(base_ty.strip_quals(), Ty::Tuple(_));
        // The base's carried handles, by position.
        let have: Vec<Ty> = match base_ty.strip_quals() {
            Ty::Tuple(elems) => elems.to_vec(),
            other @ (Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. }) => vec![other.clone()],
            other => vec![other.clone()],
        };
        let tmp = self.fresh("__proj");
        let id = self.id();
        let bind = Stmt::Let { id, local: tmp.clone(), ty: base_ty.clone(), value: b };
        // The handle carrying effect `w`: the whole base when it is a single
        // handle, else the matching tuple element (read non-consuming — a
        // projection is a copy).
        let pick = |w: &Ty| -> Expr {
            if single {
                return Expr { ty: base_ty.clone(), span, kind: ExprKind::Read { place: Place { root: tmp.clone(), steps: Vec::new() }, consume: false, moved: false } };
            }
            let idx = have.iter().position(|h| handle_carries(h, w)).unwrap_or(0);
            let et = have.get(idx).cloned().unwrap_or_else(|| Ty::named_plain("Eff", vec![w.clone()]));
            Expr { ty: et, span, kind: ExprKind::Read { place: Place { root: tmp.clone(), steps: vec![Step::Tuple(idx)] }, consume: false, moved: false } }
        };
        let reads: Vec<Expr> = want.iter().map(&pick).collect();
        let value = match reads.len() {
            0 => unsupported(ty.clone(), span, "projection with no effect"),
            1 => reads.into_iter().next().unwrap(),
            _ => Expr { ty, span, kind: ExprKind::Tuple(reads) },
        };
        self.block_expr(vec![bind], value, span)
    }

    /// Lowers a `use` to the handle bindings it introduces. Returns the
    /// statements **and** the `(face, handle-local)` pairs it bound and pushed
    /// onto `effect_env` — the statement form discards the pairs; the
    /// expression form ([effect-eff-handle]) reads them back as its value.
    pub(crate) fn use_stmt_bound(&mut self, handler: &AExpr, with_items: &[AExpr], span: Span) -> (Vec<Stmt>, Vec<(Ty, Local)>) {
        let key = self.key(span);
        let faces: Vec<Ty> = self.ctx.handles_at(key);
        let construction = self.ctx.checked.constructions.get(&key);
        // A `use` that constructs nothing binds handles it is given: a tuple
        // of them, or one.
        let operand = self.ty_of(handler.span());
        let binds_tuple = construction.is_none() && !faces.is_empty() && matches!(operand.strip_quals(), Ty::Tuple(_));
        let binds_one = construction.is_none() && !faces.is_empty() && !binds_tuple;
        // [effect-eff-handle] `use <tuple>`: bind one effect per single handle
        // the tuple holds, in order, each read at its path — `use e.0; use
        // e.1`, a nested tuple's `e.0.1` too (`check::handle_leaves`, the
        // checker's own flattening).
        if binds_tuple {
            let Some(leaves) = crate::check::handle_leaves(&operand).filter(|l| l.len() == faces.len()) else {
                self.error(span, messages::effect_use_lower_not_construction());
                return (vec![Stmt::Expr(unsupported(Ty::Unknown, span, "use"))], Vec::new());
            };
            let tup = self.expr(handler);
            let tup_ty = tup.ty.clone();
            let base = self.fresh("__use");
            let bid = self.id();
            let mut out = vec![Stmt::Let { id: bid, local: base.clone(), ty: tup_ty.clone(), value: tup }];
            let mut bound: Vec<(Ty, Local)> = Vec::new();
            for ((path, _), effect) in leaves.into_iter().zip(faces) {
                let elem = Expr {
                    ty: Ty::named_plain("Eff", vec![effect.clone()]),
                    span,
                    kind: ExprKind::Read { place: Place { root: base.clone(), steps: path.into_iter().map(Step::Tuple).collect() }, consume: false, moved: false },
                };
                let inst = Expr { ty: effect.clone(), span, kind: ExprKind::AddrInstance { addr: Box::new(elem) } };
                let local = self.fresh("__use");
                let id = self.id();
                out.push(Stmt::Let { id, local: local.clone(), ty: effect.clone(), value: inst });
                self.effect_env.push((Instance { ty: effect.clone(), binder: Binder::Use(key) }, local.clone()));
                bound.push((effect, local));
            }
            return (out, bound);
        }
        // `use addr`: the addr is the instance.
        if binds_one {
            let effect = faces[0].clone();
            let a = self.expr(handler);
            let local = self.fresh("__use");
            let id = self.id();
            self.effect_env.push((Instance { ty: effect.clone(), binder: Binder::Use(key) }, local.clone()));
            let inst = Expr { ty: effect.clone(), span, kind: ExprKind::AddrInstance { addr: Box::new(a) } };
            return (
                vec![Stmt::Let { id, local: local.clone(), ty: effect.clone(), value: inst }],
                vec![(effect, local)],
            );
        }
        // `use H(args)`: a construct, then one instance per face.
        let deps: Vec<Instance> = construction.map(|c| c.deps.clone()).unwrap_or_default();
        let Some(construct) = self.construct_handler(handler, &deps, with_items, span) else {
            self.error(span, messages::effect_use_lower_not_construction());
            return (vec![Stmt::Expr(unsupported(Ty::Unknown, span, "use"))], Vec::new());
        };
        let handler_ty = construct.ty.clone();
        let inst = self.fresh("__use");
        let id = self.id();
        // [fate-held] The handler holds what its construction and the
        // members it consumed hold (`Checker::declare_use_holder`): so do
        // its instance and every handle over it.
        let held: Vec<crate::check::FlowLink> = self.ctx.bind_links(self.file_idx, span).map(|(_, links)| links).unwrap_or_default();
        if !held.is_empty() {
            self.fate.binds.insert(id.0, held.clone());
        }
        let mut out = vec![Stmt::Let { id, local: inst.clone(), ty: handler_ty.clone(), value: construct }];
        // [effect-handle] one handle per face, over the one instance — the
        // instance itself for a `threadsafe platform handler`, which promises
        // its own synchronization [platform-threadsafe].
        let threadsafe = self.handler_threadsafe(&handler_ty);
        let mut bound: Vec<(Ty, Local)> = Vec::new();
        let mut holder_locals = vec![inst.0.clone()];
        for f in faces {
            let h = self.fresh("__handle");
            holder_locals.push(h.0.clone());
            let hid = self.id();
            let read = Expr { ty: handler_ty.clone(), span, kind: ExprKind::Read { place: Place { root: inst.clone(), steps: Vec::new() }, consume: false, moved: false } };
            let value = if threadsafe { Expr { ty: f.clone(), ..read } } else { Expr { ty: f.clone(), span, kind: ExprKind::Handle { instance: Box::new(read) } } };
            out.push(Stmt::Let { id: hid, local: h.clone(), ty: f.clone(), value });
            if !held.is_empty() {
                self.fate.binds.insert(hid.0, held.clone());
            }
            self.effect_env.push((Instance { ty: f.clone(), binder: Binder::Use(key) }, h.clone()));
            bound.push((f, h));
        }
        self.fate.handler_locals.extend(holder_locals.iter().cloned());
        self.use_locals.insert(crate::check::use_holder_name(span), holder_locals);
        (out, bound)
    }

    pub(crate) fn use_stmt(&mut self, handler: &AExpr, with_items: &[AExpr], span: Span) -> Vec<Stmt> {
        self.use_stmt_bound(handler, with_items, span).0
    }

    /// [effect-eff-handle] `use H()` as a value: the bindings, then the handle it
    /// yields — the one bound handle for a single face, a tuple of them for
    /// several (mirroring how a multi-face `spawn` yields a tuple of addrs).
    pub(crate) fn use_expr(&mut self, handler: &AExpr, with_items: &[AExpr], span: Span) -> Expr {
        let ty = self.ty_of(span);
        let (stmts, bound) = self.use_stmt_bound(handler, with_items, span);
        // [effect-eff-handle] Hoist the handle bindings to the enclosing statement
        // level (via `pending`) rather than nesting them in a block-expr: the
        // handle locals must stay in scope for the rest of the body (a later
        // `now()` or `eff[*]` reads them), and the IR `effect_env` entries this
        // pushed point at them.
        self.pending.extend(stmts);
        let reads: Vec<Expr> = bound
            .iter()
            .map(|(f, l)| Expr { ty: f.clone(), span, kind: ExprKind::Read { place: Place { root: l.clone(), steps: Vec::new() }, consume: false, moved: false } })
            .collect();
        match reads.len() {
            0 => unsupported(ty, span, "use expression with no handle"),
            1 => reads.into_iter().next().unwrap(),
            _ => Expr { ty, span, kind: ExprKind::Tuple(reads) },
        }
    }

    /// `H(args) [with …]` as a `Construct` of the handler: written arguments,
    /// resolved implicits, then one field per dependency [effect-handler-deps].
    pub(crate) fn construct_handler(&mut self, handler: &AExpr, deps: &[Instance], with_items: &[AExpr], span: Span) -> Option<Expr> {
        // The written arguments; which handler it builds is the checker's.
        let (args, named): (Vec<&AExpr>, Vec<ast::NamedArg>) = match handler {
            AExpr::Call { callee, args, named, .. } if matches!(callee.as_ref(), AExpr::Ident(_)) => (args.iter().collect(), named.clone()),
            AExpr::Ident(_) => (Vec::new(), Vec::new()),
            _ => return None,
        };
        let key = self.key(span);
        // [effect-handler-deps] The handler the checker resolved the
        // construction to, by key.
        let construction = self.ctx.checked.constructions.get(&key)?;
        let Constructed::Handler(hkey) = &construction.handler;
        let hkey = hkey.clone();
        let decl = self.ctx.symbols.handlers.get(hkey.as_str()).copied()?;
        let call_span = handler.span();
        let handler_ty = Ty::named_plain(hkey.clone(), self.ctx.ir_tys(&construction.type_args));
        let mut fields: Vec<(String, Expr)> = Vec::new();
        let value_params: Vec<&ast::Param> = decl.params.iter().filter(|p| !p.implicit).collect();
        for (i, a) in args.iter().enumerate() {
            let v = self.expr(a);
            let pname = value_params.get(i).map(|p| param_local(&decl.params, p).0).unwrap_or(format!("__arg{i}_"));
            fields.push((pname, v));
        }
        // [fn-param-default] The value parameters the positional arguments
        // did not reach, in declaration order (Kotlin passes a handler's
        // fields in order, so a filled default sits at its parameter's
        // position): each from a `name = value` argument if the construction
        // gave one, else from the parameter's own default, lowered fresh
        // here in the declaring file — `args_for`'s rule for a call. A
        // parameter a default reads is bound once, as there; the bindings
        // run ahead of the enclosing statement (`pending`), since `use` and
        // `spawn` read the construction as a bare `Construct`.
        if !value_params.iter().any(|p| p.variadic) {
            let default_file = self.handler_file(decl);
            // The named values first, in the construction's own scope: a
            // name they mention is the program's, never a parameter bound
            // below for a default to read.
            let mut by_name: Vec<Option<Expr>> = Vec::with_capacity(value_params.len());
            for (i, p) in value_params.iter().enumerate() {
                let named_value = if i < fields.len() { None } else { named.iter().find(|a| a.name.name == p.name.name) };
                by_name.push(named_value.map(|a| self.expr(&a.value)));
            }
            let referenced: std::collections::HashSet<String> =
                value_params.iter().filter_map(|p| p.default.as_ref()).flat_map(mentioned_idents).collect();
            let scoped = !referenced.is_empty();
            // [deduce-same-call] Every argument up to the last a default
            // reads is bound, in order, so they run left to right.
            let last = value_params.iter().rposition(|p| referenced.contains(p.name.name.as_str()));
            if scoped {
                self.push_scope();
            }
            for (i, p) in value_params.iter().enumerate() {
                let at = if i < args.len() {
                    i
                } else {
                    let v = match (by_name[i].take(), &p.default) {
                        (Some(v), _) => v,
                        (None, Some(d)) => self.param_default(p, d, span, default_file),
                        (None, None) => continue, // a required gap — a checker error already
                    };
                    fields.push((param_local(&decl.params, p).0, v));
                    fields.len() - 1
                };
                if last.is_some_and(|l| i <= l) {
                    // A fresh local, not the parameter's own name: the
                    // binding is hoisted into the program's scope, where a
                    // variable of that name may live.
                    let ty = fields[at].1.ty.clone();
                    let id = self.id();
                    let local = self.fresh(&format!("__{}", p.name.name));
                    self.scopes.last_mut().unwrap().insert(p.name.name.clone(), super::Bound { local: local.clone(), ty: ty.clone(), owned: true });
                    let read = Expr { ty: ty.clone(), span, kind: ExprKind::Read { place: Place { root: local.clone(), steps: Vec::new() }, consume: false, moved: false } };
                    let moved = std::mem::replace(&mut fields[at].1, read);
                    self.pending.push(Stmt::Let { id, local, ty, value: moved });
                }
            }
            if scoped {
                self.pop_scope();
            }
        }
        let filled = self.ctx.checked.implicit_args.get(&key).or_else(|| self.ctx.checked.implicit_args.get(&self.key(call_span))).cloned().unwrap_or_default();
        let implicits = self.implicit_list(&filled, &named, span);
        for (i, v) in implicits.into_iter().enumerate() {
            let pname = decl.params.iter().filter(|p| p.implicit).nth(i).map(|p| p.name.name.clone()).unwrap_or(format!("__imp{i}_"));
            fields.push((pname, v));
        }
        // The dependencies, as the checker resolved them (a `with` item has
        // none: the checker refuses one that would).
        for (i, dep) in deps.iter().enumerate() {
            let d = self.ctx.ir_ty(&dep.ty);
            let v = match dep.binder {
                Binder::Clause(w) => match with_items.get(w) {
                    Some(item) => self.with_item(item, &d),
                    None => {
                        self.error(span, messages::effect_available_lower_no_instance(&d));
                        unsupported(d.clone(), span, "with item")
                    }
                },
                _ => self.effect_instance(dep, span),
            };
            fields.push((format!("__dep{i}_"), v));
        }
        Some(Expr { ty: handler_ty, span, kind: ExprKind::Construct { fields } })
    }

    /// [effect-with-clause] A `with` item, supplying the dependency `d`: a
    /// private handler constructed for this binding alone (the checker
    /// recorded its construction at the item), bound behind its handle like
    /// any `use` — the instance itself for a `threadsafe` one — or else an
    /// addr, an instance another actor serves [actor-use-addr].
    fn with_item(&mut self, item: &AExpr, d: &Ty) -> Expr {
        let span = item.span();
        if let Some(c) = self.construct_handler(item, &[], &[], span) {
            if self.handler_threadsafe(&c.ty) {
                return c;
            }
            return Expr { ty: d.clone(), span, kind: ExprKind::Handle { instance: Box::new(c) } };
        }
        let addr = self.expr(item);
        Expr { ty: d.clone(), span, kind: ExprKind::AddrInstance { addr: Box::new(addr) } }
    }

    /// [platform-threadsafe] Whether the handler a construction builds
    /// promises its own synchronization, so its instance is its own handle.
    fn handler_threadsafe(&self, handler_ty: &Ty) -> bool {
        match handler_ty.strip_quals() {
            Ty::Named { name, .. } => self.ctx.symbols.handlers.get(name.as_str()).is_some_and(|h| h.threadsafe),
            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => false,
            _ => false,
        }
    }
}

/// What a call resolved to, for argument modes.
pub(crate) enum Callee<'p> {
    Fn(crate::DeclId, &'p ast::FnDecl),
    Member(&'p ast::FnDecl),
}

/// The checker's union test, as an IR arm test.
pub(crate) fn arm_test(t: &UnionTest) -> ArmTest {
    // A `None` test, whatever declared arm the checker counted it under
    // (`is Ok` on `Ok None | Err E` is one).
    if t.match_none && t.arms.is_empty() && t.values.is_empty() {
        return ArmTest::None;
    }
    // [when-union-head] `None` with other arms (`is Str | None`): both.
    if t.match_none {
        let rest = UnionTest { match_none: false, ..t.clone() };
        return ArmTest::OrNone(Box::new(arm_test(&rest)));
    }
    if !t.values.is_empty() {
        let lit = |l: &ast::TypeLit| match l {
            ast::TypeLit::Str(s) => Lit::Str(s.clone()),
            ast::TypeLit::Int(i) => Lit::Int(*i),
            ast::TypeLit::Long(i) => Lit::Long(*i),
            ast::TypeLit::Bool(b) => Lit::Bool(*b),
        };
        let arms: Vec<LitArm> = t
            .arms
            .iter()
            .map(|a| match t.values.iter().find(|(arm, _, _)| arm == a) {
                Some((_, negate, ls)) => LitArm { arm: *a, negate: *negate, lits: ls.iter().map(lit).collect() },
                None => LitArm { arm: *a, negate: false, lits: Vec::new() },
            })
            .collect();
        return ArmTest::Lit(arms);
    }
    match t.arms.as_slice() {
        [one] => ArmTest::Arm(*one),
        many => ArmTest::Arms(many.to_vec()),
    }
}

trait OrUnknown {
    fn or_unknown(self, other: Option<Ty>) -> Option<Ty>;
}
impl OrUnknown for Ty {
    fn or_unknown(self, other: Option<Ty>) -> Option<Ty> {
        if self.is_unknown() { other } else { Some(self) }
    }
}

/// A declared type with the callee's generic parameters replaced by the
/// call's type arguments.
pub(crate) fn subst_vars(t: &Ty, generics: &[String], args: &[Ty]) -> Ty {
    if let Some(set) = t.map_set(|a| subst_vars(a, generics, args)) {
        return set;
    }
    match t.union_form() {
        UnionForm::One(Ty::Var(v) | Ty::RootedVar { name: v, .. } | Ty::Named { name: v, .. }) if generics.iter().position(|g| g == v).is_some_and(|i| i < args.len()) => {
            args[generics.iter().position(|g| g == v).unwrap()].clone()
        }
        UnionForm::One(Ty::Named { .. }) => t.map_named(|x| subst_vars(x, generics, args)),
        UnionForm::One(Ty::Qualified { quals, base }) => Ty::Qualified { quals: quals.clone(), base: Box::new(subst_vars(base, generics, args)) },
        UnionForm::Arms(_) => t.map_union_arms(|x| subst_vars(x, generics, args)),
        UnionForm::One(Ty::Tuple(v)) => Ty::Tuple(v.iter().map(|x| subst_vars(x, generics, args)).collect()),
        UnionForm::One(Ty::Array(e)) => Ty::Array(Box::new(subst_vars(e, generics, args))),
        UnionForm::One(Ty::Link(roots)) => Ty::Link(roots.iter().map(|x| subst_vars(x, generics, args)).collect()),
        UnionForm::One(Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. }) => t.clone(),
        UnionForm::One(other) => other.clone(),
    }
}

/// Whether `e` reads any local the statements `binds` bind (a narrowing
/// binding a condition's later operand depends on).
/// [effect-eff-handle] The effect a single-effect handle type carries, if it is one.
fn handle_effect(handle: &Ty) -> Option<Ty> {
    match handle.strip_quals() {
        Ty::Named { name, args, .. } if name == "Eff" && args.len() == 1 => Some(args[0].clone()),
        Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => None,
        _ => None,
    }
}

/// [effect-eff-handle] Whether a single-effect handle type `eff[E]` (`Named{Eff,[E]}`)
/// carries effect `w` — its one arg equals `w`.
fn handle_carries(handle: &Ty, w: &Ty) -> bool {
    matches!(handle.strip_quals(), Ty::Named { name, args, .. } if name == "Eff" && args.len() == 1 && &args[0] == w)
}

fn reads_any(e: &Expr, binds: &[Stmt]) -> bool {
    let locals: Vec<&Local> = binds
        .iter()
        .filter_map(|s| match s {
            Stmt::Narrow { local, .. } | Stmt::Let { local, .. } => Some(local),
            _ => None,
        })
        .collect();
    if locals.is_empty() {
        return false;
    }
    let mut found = false;
    visit_reads(e, &mut |l| {
        if locals.contains(&l) {
            found = true;
        }
    });
    found
}

/// Every local a (statement-free) expression reads, shallowly through its
/// sub-expressions; blocks inside are visited too.
fn visit_reads(e: &Expr, f: &mut dyn FnMut(&Local)) {
    fn block(b: &Block, f: &mut dyn FnMut(&Local)) {
        for s in &b.stmts {
            match s {
                Stmt::Let { value, .. } => visit_reads(value, f),
                Stmt::Narrow { from, .. } | Stmt::Retype { local: Some(_), from, .. } => f(&from.root),
                Stmt::Assign { place, value } => {
                    f(&place.root);
                    visit_reads(value, f);
                }
                Stmt::Expr(e) | Stmt::Return(Some(e), _) => visit_reads(e, f),
                Stmt::Loop { body, .. } => block(body, f),
                _ => {}
            }
        }
        if let Some(v) = &b.value {
            visit_reads(v, f);
        }
    }
    match &e.kind {
        ExprKind::Read { place, .. } => {
            f(&place.root);
            for st in &place.steps {
                if let Step::Index(i) = st {
                    visit_reads(i, f);
                }
            }
        }
        ExprKind::Call { args, .. } | ExprKind::Op { args, .. } | ExprKind::Tuple(args) | ExprKind::List(args) | ExprKind::Array(args) | ExprKind::Concat(args) => {
            for a in args {
                visit_reads(a, f);
            }
        }
        ExprKind::MemberCall { instance, args, .. } => {
            visit_reads(instance, f);
            for a in args {
                visit_reads(a, f);
            }
        }
        ExprKind::Construct { fields } => {
            for (_, v) in fields {
                visit_reads(v, f);
            }
        }
        ExprKind::MakeUnion { value, .. } | ExprKind::Rewrap { value, .. } | ExprKind::DropMut { value } | ExprKind::IntoMut { value } | ExprKind::UnwrapArm { value, .. } | ExprKind::WrapArm { value, .. } | ExprKind::Held { value, .. } | ExprKind::BorrowAs { value, .. } | ExprKind::Widen { value } | ExprKind::Present { value } | ExprKind::Spread { value } => visit_reads(value, f),
        ExprKind::Branch { arms, otherwise, .. } => {
            for (c, b) in arms {
                visit_reads(c, f);
                block(b, f);
            }
            if let Some(o) = otherwise {
                block(o, f);
            }
        }
        ExprKind::Switch { subject, arms, .. } => {
            visit_reads(subject, f);
            for a in arms {
                block(&a.body, f);
            }
        }
        ExprKind::Test { subject, .. } => visit_reads(subject, f),
        ExprKind::Lambda { body, .. } | ExprKind::Try { body, .. } => block(body, f),
        // [error-trace-cause] The message, then the locals the throw reads the traces of.
        ExprKind::Throw { message: value, .. } | ExprKind::CarryTrace { value, .. } | ExprKind::Returned { value, .. } => {
            visit_reads(value, f);
            for s in e.kind.trace_sources() {
                f(s.root());
            }
        }
        ExprKind::Assert { cond, message, .. } => {
            visit_reads(cond, f);
            if let Some(m) = message {
                visit_reads(m, f);
            }
        }
        ExprKind::FnValue(FnRef::Local(l)) => f(l),
        ExprKind::Handle { instance } => visit_reads(instance, f),
        ExprKind::AddrInstance { addr } => visit_reads(addr, f),
        ExprKind::Send { addr, args, .. } => {
            visit_reads(addr, f);
            for a in args {
                visit_reads(a, f);
            }
        }
        ExprKind::SelfSend { args, .. } | ExprKind::OwnCall { args, .. } => {
            for a in args {
                visit_reads(a, f);
            }
        }
        ExprKind::ReplyTo { captures, .. } => {
            for a in captures {
                visit_reads(a, f);
            }
        }
        ExprKind::WaitFor { body, .. } => block(body, f),
        ExprKind::Spawn { handler, .. } => visit_reads(handler, f),
        _ => {}
    }
}

/// A qualifier's value argument spelled as a literal (`0`, `65535L`,
/// `"name"`, `true`), as the expression it is.
fn literal_arg(text: &str) -> Option<Expr> {
    let span = Span::default();
    let mk = |ty: &str, kind: ExprKind| Some(Expr { ty: Ty::named(ty), span, kind });
    if text == "true" || text == "false" {
        return mk("Bool", ExprKind::Bool(text == "true"));
    }
    if let Some(inner) = text.strip_prefix('"').and_then(|t| t.strip_suffix('"')) {
        return mk("Str", ExprKind::Str(inner.to_string()));
    }
    // [qual-const] A `Char` constant, `'p'`.
    if let Some(crate::types::Const::Char(c)) = crate::types::Const::parse(text) {
        return mk("Char", ExprKind::Char(c));
    }
    if let Some(n) = text.strip_suffix('L') {
        return n.replace('_', "").parse::<i64>().ok().and_then(|v| mk("Long", ExprKind::Long(v)));
    }
    if let Ok(v) = text.replace('_', "").parse::<i64>() {
        return mk("Int", ExprKind::Int(v));
    }
    if let Some(n) = text.strip_suffix('f') {
        return n.parse::<f64>().ok().and_then(|v| mk("Float", ExprKind::Float(v)));
    }
    text.parse::<f64>().ok().and_then(|v| mk("Double", ExprKind::Double(v)))
}

/// [loop-while-value] Whether a loop body's trailing expression is a value for
/// the loop's result: an `if` with no `else` is a statement (its arms may
/// only `break`), and so is anything of type `None`.
fn loop_body_value(v: &Expr) -> bool {
    !v.ty.is_none_ty() && !matches!(&v.kind, ExprKind::Branch { otherwise: None, arms, .. } if !(arms.len() == 1 && matches!(arms[0].0.kind, ExprKind::Bool(true))))
}

/// [when-lowered] Marks the read under a value's coercions consuming: a `?:`
/// pick moves its value out of the temporary the subject was bound to, so
/// the wrappers the checker put round it (an optional or union arm, a
/// rewrap, a widen, a dropped `Mut`) forward that move to the read. Unlike
/// `consume_if_owned`, this descends `Present`/`MakeUnion`: the temporary
/// is the expression's own, so the read is never a borrow being returned.
fn consume_under_coercions(e: &mut Expr) {
    match &mut e.kind {
        ExprKind::MakeUnion { value, .. } | ExprKind::Rewrap { value, .. } | ExprKind::DropMut { value } | ExprKind::IntoMut { value } | ExprKind::UnwrapArm { value, .. } | ExprKind::WrapArm { value, .. } | ExprKind::Held { value, .. } | ExprKind::Present { value } | ExprKind::Widen { value } | ExprKind::CarryTrace { value, .. } | ExprKind::Returned { value, .. } => consume_under_coercions(value),
        ExprKind::Read { place, consume, .. } if place.steps.is_empty() => *consume = true,
        _ => {}
    }
}

/// A place expression as written (`b.e`, `p.0`), for a message.
fn ast_place_text(e: &AExpr) -> String {
    match e {
        AExpr::Ident(id) => id.name.clone(),
        AExpr::Field { base, field, .. } => format!("{}.{}", ast_place_text(base), field.name),
        AExpr::TupleIndex { base, index, .. } => format!("{}.{index}", ast_place_text(base)),
        _ => "…".to_string(),
    }
}

/// [op-arm-eq] An expression that only reads a place: a variable, or a
/// field or element chain out of one.
fn is_ast_place(e: &AExpr) -> bool {
    match e {
        AExpr::Ident(id) => id.name != "None",
        AExpr::Field { base, .. } | AExpr::TupleIndex { base, .. } => is_ast_place(base),
        _ => false,
    }
}

/// [effect-var] Whether a written type is `eff[E]`, `E` one of `vars`.
fn is_effect_var_handle(ty: &ast::Type, vars: &[ast::Ident]) -> bool {
    matches!(ty, ast::Type::Named { qualifiers, base }
        if qualifiers.is_empty() && base.name.name == crate::check::EFF_TYPE
            && matches!(base.args.as_slice(), [ast::Type::Named { base: v, .. }] if vars.iter().any(|g| g.name == v.name.name)))
}

/// [effect-var] The fn type `t` with its effects grouped as `packs` says (one
/// count per effect parameter): a count other than one is the pack of those
/// effects, an empty one included.
fn pack_fn_ty(t: &Ty, packs: &[usize]) -> Ty {
    let Ty::Fn { params, ret, contract, effects } = t.strip_quals() else { return t.clone() };
    let threaded = crate::threaded_effects(effects);
    let mut it = threaded.into_iter();
    let mut grouped: Vec<Ty> = Vec::new();
    for &n in packs {
        let items: Vec<Ty> = it.by_ref().take(n).collect();
        if n == 1 && items.len() == 1 {
            grouped.extend(items);
        } else {
            grouped.push(crate::types::effect_pack_ty(&items));
        }
    }
    grouped.extend(it);
    Ty::Fn { params: params.clone(), ret: ret.clone(), contract: contract.clone(), effects: grouped }
}


/// [proj-root-slot] `ty` (a callee's signature type) with its root slots
/// replaced by the roots a call bound them to (`bindings`): a slot bound to
/// `None`, or to nothing, adds no root, and a projection left with no link
/// is no projection.
fn bind_slots(ty: &Ty, bindings: &[crate::check::RootBinding]) -> Ty {
    if let Some(set) = ty.rebuild_set(|a| bind_slots(a, bindings)) {
        return set;
    }
    let roots_of = |l: &Ty| -> Vec<Ty> {
        let Ty::Link(rs) = l else { return Vec::new() };
        rs.iter()
            .flat_map(|r| match r {
                Ty::RootSlot(s) => match bindings.iter().find(|b| b.slot.get(1..) == Some(s.as_str())) {
                    Some(b) => match &b.link {
                        Ty::Link(bs) => bs.clone(),
                        _ => Vec::new(),
                    },
                    None => Vec::new(),
                },
                other => vec![other.clone()],
            })
            .collect()
    };
    let has_slot = |l: &Ty| matches!(l, Ty::Link(rs) if rs.iter().any(|r| matches!(r, Ty::RootSlot(_))));
    match ty.union_form() {
        UnionForm::One(Ty::Qualified { quals, base }) => {
            let mut kept = Vec::new();
            for q in quals {
                let mut q = q.map_tys(|a| bind_slots(a, bindings));
                if q.links.iter().any(has_slot) {
                    q.links = q.links.iter().map(|l| Ty::Link(roots_of(l))).filter(|l| matches!(l, Ty::Link(rs) if !rs.is_empty())).collect();
                    if q.links.is_empty() {
                        continue;
                    }
                }
                kept.push(q);
            }
            let base = bind_slots(base, bindings);
            if kept.is_empty() {
                base
            } else {
                base.qualify(kept)
            }
        }
        UnionForm::One(Ty::Named { name, roots, args }) => Ty::Named {
            name: name.clone(),
            roots: if roots.iter().any(has_slot) {
                let rs: Vec<Ty> = roots.iter().map(|l| Ty::Link(roots_of(l))).collect();
                if rs.iter().any(|l| matches!(l, Ty::Link(x) if x.is_empty())) { Vec::new() } else { rs }
            } else {
                roots.clone()
            },
            args: args.iter().map(|a| bind_slots(a, bindings)).collect(),
        },
        UnionForm::Arms(_) => ty.map_union_arms(|a| bind_slots(a, bindings)),
        UnionForm::One(Ty::Tuple(xs)) => Ty::Tuple(xs.iter().map(|a| bind_slots(a, bindings)).collect()),
        UnionForm::One(Ty::Array(x)) => Ty::Array(Box::new(bind_slots(x, bindings))),
        UnionForm::One(other) => other.clone(),
    }
}

/// [pick-kept-binder] Whether `stmts` bind the local `name` (a narrowing or a `let` of it).
fn binds_local(stmts: &[Stmt], name: &str) -> bool {
    stmts.iter().any(|s| matches!(s, Stmt::Narrow { local, .. } | Stmt::Let { local, .. } if local.0 == name))
}

/// [pick-kept-binder] Whether a branch's binder is one a lowering or a stamp made, which no
/// program wrote.
fn is_generated_binder(name: &str) -> bool {
    name.starts_with("__") && name.ends_with('_')
}

/// The arms from the union `from` is stored as down to the union `target` is a subset of, each with
/// the type of the union it reaches: empty when `from` is already that union, `None` when no chain of
/// arms holding unions leads there.
fn arm_path_to(from: &Ty, target: &Ty) -> Option<Vec<(usize, Ty)>> {
    let (Ty::Subset { ceiling: want, .. }, Ty::Subset { ceiling: have, .. }) = (target.strip_quals(), from.strip_quals()) else { return None };
    if have == want {
        return Some(Vec::new());
    }
    for k in 0..have.info.arms.len() {
        let payload = have.arm_payload(k);
        if let Some(mut rest) = arm_path_to(&payload, target) {
            rest.insert(0, (k, payload));
            return Some(rest);
        }
    }
    None
}
