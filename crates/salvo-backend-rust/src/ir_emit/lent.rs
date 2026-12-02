//! [rs-lent] Kept generic values in their lent form: a kept type variable
//! is held as `crate::lent::Ref<'a, T>` (`Mut<'a, T>` lent mutably), lent
//! from an owned value or a borrow with `LentAt::lend`, passed on as it is,
//! reborrowed for each mutable use, and copied with `Own::own`.

use std::collections::{HashMap, HashSet};

use salvo_core::ir::{Decl, DeclId, Expr, ExprKind, FnRef, Param, PassMode, Stmt};
use salvo_core::types::Ty;

use super::body::bare;
use super::decls::FnPos;
use super::{is_copy_ty, is_lent, is_mut, is_proj, ModuleEmitter};

/// [rs-lent] The kept type-variable parameters (by fn and index) that stay
/// plain borrows (`&T`): a fn hands one, as it is, to a fn value it holds
/// rather than was handed (a field's, a let's), whose type takes `&T`
/// (a kept fn value is no lent form, [rs-fn-field]), or to a callee's
/// parameter that is plain itself. A fixpoint over every fn's body.
pub(crate) fn plain_kept_params(decls: &HashMap<DeclId, &Decl>) -> HashSet<(DeclId, usize)> {
    let fns: Vec<&salvo_core::ir::FnDecl> = decls.values().filter_map(|d| if let Decl::Fn(f) = d { Some(f) } else { None }).filter(|f| f.body.is_some()).collect();
    let mut plain: HashSet<(DeclId, usize)> = HashSet::new();
    loop {
        let mut changed = false;
        for f in &fns {
            let Some(body) = &f.body else { continue };
            let kept: HashMap<&str, usize> = f
                .params
                .iter()
                .enumerate()
                .filter(|(i, p)| p.mode != PassMode::Moved && !p.variadic && super::lends_var(&p.ty) && !p.local.0.ends_with('_') && !plain.contains(&(f.id.clone(), *i)))
                .map(|(i, p)| (p.local.0.as_str(), i))
                .collect();
            if kept.is_empty() {
                continue;
            }
            let params: HashSet<&str> = f.params.iter().map(|p| p.local.0.as_str()).collect();
            let mut lambdas: HashSet<String> = HashSet::new();
            super::body::walk_block(
                body,
                &mut |st| {
                    if let Stmt::Let { local, value, .. } = st {
                        if matches!(super::body::peel_wrappers(value).kind, ExprKind::Lambda { .. }) {
                            lambdas.insert(local.0.clone());
                        }
                    }
                },
                &mut |_| {},
            );
            let mut hits: Vec<usize> = Vec::new();
            super::body::walk_block(body, &mut |_| {}, &mut |e| {
                let ExprKind::Call { target, args, .. } = &e.kind else { return };
                for (j, a) in args.iter().enumerate() {
                    let Some(&i) = bare(super::body::peel_wrappers(a)).and_then(|r| kept.get(r.0.as_str())) else { continue };
                    let held = match target {
                        FnRef::Local(l) => !params.contains(l.0.as_str()) && !lambdas.contains(&l.0),
                        FnRef::Decl(id) => plain.contains(&(id.clone(), j)),
                    };
                    if held {
                        hits.push(i);
                    }
                }
            });
            for i in hits {
                changed |= plain.insert((f.id.clone(), i));
            }
        }
        if !changed {
            return plain;
        }
    }
}

/// [rs-lent] How a closure's parameter over a kept type variable arrives.
#[derive(Clone, Debug)]
pub(crate) enum Arrival {
    /// Held as this type, by value: a union of borrows, or a lent form of
    /// the caller's own variable.
    Held(Ty),
    /// A plain borrow of the bound type (`&A`, `&str`, `&mut A`), or a
    /// scalar or projection by value: as a kept parameter of that type.
    Plain,
}

/// [rs-lent] A union with its lent arms' marker taken off (arm identity is
/// the bound type's).
pub(crate) fn unlent_arms(t: &Ty) -> Ty {
    match t {
        Ty::Union(arms) if arms.iter().any(is_lent) => Ty::Union(arms.iter().map(ModuleEmitter::unlent).collect()),
        other => other.clone(),
    }
}

/// [rs-lent] Whether a parameter's type is a lent form or a union holding one.
pub(crate) fn holds_lent(t: &Ty) -> bool {
    is_lent(t) || matches!(t, Ty::Union(arms) if arms.iter().any(is_lent))
}

/// [rs-lent] A union every value arm of which is `Copy` (`Int?`): lent as
/// itself, by value (`Ref<'a, Option<i32>>` is `Option<i32>`).
pub(crate) fn copy_union(t: &Ty) -> bool {
    let t = salvo_core::types::spread_union_quals(t);
    matches!(t, Ty::Union(_)) && !t.value_arms().is_empty() && t.value_arms().iter().all(|a| is_copy_ty(a))
}

/// [rs-lent] [rs-generic-proj] `t` with each writable projection it holds
/// as the position it is rendered as (`Pool` renders `usize`): what a type
/// argument over the caller's places is spelled.
pub(crate) fn positions_spelled(t: &Ty) -> Ty {
    match t {
        Ty::Qualified { quals, .. } if quals.iter().any(|q| salvo_core::types::is_proj_name(&q.name)) && quals.iter().any(|q| q.name == "Mut") => Ty::named("Pool"),
        Ty::Qualified { quals, base } => Ty::Qualified { quals: quals.clone(), base: Box::new(positions_spelled(base)) },
        Ty::Named { name, args, roots } => Ty::Named { name: name.clone(), args: args.iter().map(positions_spelled).collect(), roots: roots.clone() },
        Ty::Union(a) => Ty::Union(a.iter().map(positions_spelled).collect()),
        Ty::Tuple(a) => Ty::Tuple(a.iter().map(positions_spelled).collect()),
        Ty::Array(e) => Ty::Array(Box::new(positions_spelled(e))),
        other => other.clone(),
    }
}

impl<'a, 'p> ModuleEmitter<'a, 'p> {
    /// [rs-lent] A closure's parameter for a kept type variable's slot at
    /// `inst`: its Rust type, the mode it arrives in, and how it is held.
    pub(crate) fn lent_arrival(&mut self, inst: &Ty, mode: PassMode) -> (String, PassMode, Arrival) {
        if let Some(t) = self.s.kept_as(inst, mode, false) {
            let saved = self.f.lt.take();
            let r = self.ty(&t);
            self.f.lt = saved;
            return (r, PassMode::Moved, Arrival::Held(t));
        }
        if matches!(inst.strip_quals(), Ty::Fn { .. }) {
            let f = self.fn_ty(inst, FnPos::Stored);
            return (format!("&{f}"), PassMode::Lent, Arrival::Plain);
        }
        let t = self.ty(inst);
        if mode == PassMode::Lent && copy_union(inst) {
            return (t, PassMode::Moved, Arrival::Plain);
        }
        if mode == PassMode::LentMut && !is_proj(inst) {
            return (format!("&mut {t}"), PassMode::LentMut, Arrival::Plain);
        }
        if is_copy_ty(inst) || is_proj(inst) {
            return (t, PassMode::Moved, Arrival::Plain);
        }
        if super::is_str(inst) {
            return ("&str".to_string(), PassMode::Lent, Arrival::Plain);
        }
        (format!("&{t}"), PassMode::Lent, Arrival::Plain)
    }

    /// [rs-lent] A fn's parameters as its signature, body and calls hold
    /// them (`Shared::fn_params_plain`): a bundled fn's slotted variables are
    /// its bundle's elements ([rs-root-bundle]), plain borrows.
    pub(crate) fn fn_params(&self, f: &salvo_core::ir::FnDecl) -> Vec<Param> {
        let plain: Vec<String> = if self.bundled_fn(f) { self.s.slotted_vars(f).into_iter().map(str::to_string).collect() } else { Vec::new() };
        self.s.fn_params_plain(f, &plain)
    }

    /// The variables of `f` whose fn types stay plain borrows: rooted, or a
    /// bundled fn's slotted ones.
    pub(crate) fn plain_vars(&self, f: &salvo_core::ir::FnDecl) -> HashSet<String> {
        let mut out: HashSet<String> = self.rooted_vars(f).iter().map(|r| r.var.clone()).collect();
        if self.bundled_fn(f) {
            out.extend(self.s.slotted_vars(f).into_iter().map(str::to_string));
        }
        out
    }

    /// [rs-lent] What `e` is held as when that is a lent form: a read of a
    /// local the emitter stores lent (a kept type-variable parameter, a
    /// binding of one, a closure parameter arriving lent).
    pub(crate) fn lent_storage(&self, e: &Expr) -> Option<Ty> {
        let mut inner = e;
        while let ExprKind::DropMut { value } | ExprKind::BorrowAs { value, .. } = &inner.kind {
            inner = value;
        }
        let r = bare(inner)?;
        // Inside a kept closure a lent capture is the closure's own copy.
        if self.f.kept_closure {
            return None;
        }
        self.f.tys.get(&r.0).filter(|t| is_lent(t)).cloned()
    }

    /// [rs-lent] The type `t` names without its lent marker.
    pub(crate) fn unlent(t: &Ty) -> Ty {
        match t {
            Ty::Qualified { quals, base } => {
                let rest: Vec<_> = quals.iter().filter(|q| q.name != super::LENT).cloned().collect();
                (**base).clone().qualify(rest)
            }
            other => other.clone(),
        }
    }

    /// [rs-lent] An argument for a kept type variable's slot, at the type
    /// the call binds the variable to: a concrete type takes what a kept
    /// parameter of that type takes (`&A`, `&str`, the scalar, a union of
    /// borrows), another variable of the caller takes its lent form.
    pub(crate) fn lent_arg(&mut self, a: &Expr, p: &Param, fn_pos: FnPos, indent: usize) -> String {
        let decl = Self::unlent(&p.ty);
        let mutable = is_mut(&decl);
        let inst = super::decls::subst_ty(&decl, &self.f.call_subst);
        let mode = if mutable { PassMode::LentMut } else { PassMode::Lent };
        // [rs-fn-field] A fn value is the stored `Arc` the variable is bound
        // to, lent as a borrow of it.
        if matches!(inst.strip_quals(), Ty::Fn { .. }) || matches!(a.ty.strip_quals(), Ty::Fn { .. }) {
            let stored = self.fn_arg(a, &a.ty, FnPos::Stored, indent);
            return if mutable { format!("&mut {stored}") } else { format!("&{stored}") };
        }
        // The slot is the call's instantiation now: its variables are the
        // caller's, which the call's substitution does not name.
        let saved = std::mem::take(&mut self.f.call_subst);
        let r = self.lent_arg_at(a, p, &inst, mode, fn_pos, indent);
        self.f.call_subst = saved;
        r
    }

    fn lent_arg_at(&mut self, a: &Expr, p: &Param, inst: &Ty, mode: PassMode, fn_pos: FnPos, indent: usize) -> String {
        let inst = inst.clone();
        // A variable bound to a read-only borrow (`T = Str in _`): its lent
        // form is the borrow itself, `&str` for a string (a literal is one).
        if mode == PassMode::Lent && is_proj(&inst) && !inst.is_ref() && self.lent_storage(a).is_none() {
            if is_proj(&a.ty) || is_proj(&self.storage_ty(a)) {
                return self.value_into(a, &inst, indent);
            }
            if super::is_str(&inst) {
                if let ExprKind::Str(lit) = &super::body::peel_wrappers(a).kind {
                    return format!("\"{}\"", crate::emit::escape_string(lit));
                }
                let b = self.borrow(a, indent);
                return format!("&({b})[..]");
            }
            return self.borrow(a, indent);
        }
        match self.s.kept_as(&inst, mode, false) {
            Some(t) if is_lent(&t) => self.lend_to_var(a, &t, indent),
            Some(t) => self.arg(a, &Param { ty: t, mode: PassMode::Moved, ..p.clone() }, fn_pos, indent),
            // A union of `Copy` arms is lent as itself.
            None if mode == PassMode::Lent && copy_union(&inst) => self.value(a, indent),
            // A union no union of borrows spells (a nested union's arm, a fn
            // arm): its lent form, which the bound type names.
            None if mode == PassMode::Lent && matches!(salvo_core::types::spread_union_quals(&inst), Ty::Union(_)) && !super::has_type_var(&inst) => {
                let code = self.borrow(a, indent);
                format!("crate::lent::LentAt::lend(&*{code})")
            }
            None => self.arg(a, &Param { ty: inst, mode, ..p.clone() }, fn_pos, indent),
        }
    }

    /// [rs-lent] `a` lent as the caller's own type variable `t` (a lent
    /// form): passed on when it is held lent already (a mutable one
    /// reborrowed, since `Mut<'a, T>` is not `Copy`), lent from the value or
    /// the borrow it is otherwise.
    pub(crate) fn lend_to_var(&mut self, a: &Expr, t: &Ty, indent: usize) -> String {
        let mutable = is_mut(t);
        let var = self.ty(t.strip_quals());
        if self.lent_storage(a).is_some() {
            let mut inner = a;
            while let ExprKind::DropMut { value } | ExprKind::BorrowAs { value, .. } = &inner.kind {
                inner = value;
            }
            let x = self.raw(inner, indent);
            return if mutable { format!("<{var} as crate::lent::LentMut>::reborrow(&mut {x})") } else { x };
        }
        if is_copy_ty(&a.ty) && !mutable {
            let v = self.value(a, indent);
            return format!("crate::lent::LentAt::lend(&{v})");
        }
        // A borrow already (`T in xs`, an element of a list of borrows):
        // lent from the reference itself.
        if !mutable && (is_proj(&a.ty) || is_proj(&self.storage_ty(a))) {
            let v = self.value(a, indent);
            return format!("crate::lent::LentAt::lend(crate::lent::Peel::<'_, {var}>::peel({v}))");
        }
        if mutable {
            let code = self.borrow_mut(a, indent);
            format!("crate::lent::LentMutAt::lend_mut(&mut *{code})")
        } else {
            let code = self.borrow(a, indent);
            format!("crate::lent::LentAt::lend(&*{code})")
        }
    }

    /// [rs-lent] An owned copy of the lent value `code` held as `lt`:
    /// `Own::own`. A mutable lend is copied only by an explicit `copy`
    /// (`explicit`), which asks for the snapshot: an implicit copy would
    /// take a write through it away from the original.
    pub(crate) fn own_lent(&mut self, code: &str, lt: &Ty, name: &str, explicit: bool) -> String {
        if is_mut(lt) && !explicit {
            self.error(crate::messages::rs_opt_borrow_mut_copy(&super::body::rs_local(name)));
        }
        let var = self.ty(lt.strip_quals());
        if is_mut(lt) {
            return format!("<{var} as crate::lent::Own>::own(<{var} as crate::lent::LentMut>::read(&{code}))");
        }
        format!("<{var} as crate::lent::Own>::own({code})")
    }

    /// [rs-lent] A kept union's slot holding lent arms (`Option<Ref<'_, T>>`),
    /// at the call's instantiation: the union of borrows a kept parameter
    /// of the bound type takes.
    pub(crate) fn lent_union_slot(&self, slot: &Ty) -> Ty {
        let Ty::Union(arms) = slot else { return slot.clone() };
        let mutable = arms.iter().any(|x| super::is_mut_borrow(x) || (is_lent(x) && is_mut(x)));
        let decl = Ty::Union(arms.iter().map(|x| if is_lent(x) { Self::unlent(x) } else { x.strip_top_proj() }).collect());
        let inst = super::decls::subst_ty(&decl, &self.f.call_subst);
        let inst = salvo_core::types::spread_union_quals(&inst);
        let mode = if mutable { PassMode::LentMut } else { PassMode::Lent };
        self.s.kept_as(&inst, mode, false).unwrap_or(inst)
    }

    /// [rs-lent] [generic-union-span] `a` lent at the nested union of borrows
    /// `slot` (an arm bound to a union: `T | S` at `T = A | B` is
    /// `Union2<Union2<&A, &B>, &C>`): lent as the flat union first, then each
    /// lent arm moved into its group. `None` where `slot` is not nested.
    pub(crate) fn lend_nested(&mut self, a: &Expr, slot: &Ty, indent: usize) -> Option<String> {
        let Ty::Union(arms) = slot else { return None };
        if slot.has_none_arm() || !arms.iter().any(|x| matches!(x.strip_quals(), Ty::Union(_))) {
            return None;
        }
        let groups: Vec<Vec<Ty>> = arms.iter().map(|x| match x.strip_quals() {
            Ty::Union(inner) => inner.clone(),
            _ => vec![x.clone()],
        }).collect();
        if groups.iter().flatten().any(|x| matches!(x.strip_quals(), Ty::Union(_)) || x.is_none_ty()) {
            return None;
        }
        let flat = Ty::Union(groups.concat());
        // The flat union's kept form: the union of borrows a kept
        // parameter of it takes (a nested union has none of its own).
        let mode = if groups.iter().flatten().any(|x| is_mut(x) || super::is_mut_borrow(x)) { PassMode::LentMut } else { PassMode::Lent };
        let Some(flat) = self.s.kept_as(&flat, mode, false).filter(|t| t.value_arms().len() == flat.value_arms().len()) else {
            return None;
        };
        // `slot` is the call's instantiation: its variables are the
        // caller's, which the call's substitution must not rename again.
        let saved = std::mem::take(&mut self.f.call_subst);
        let v = self.lend_value(a, &flat, indent);
        self.f.call_subst = saved;
        let n = groups.iter().map(Vec::len).sum::<usize>();
        self.s.union_sizes.insert(n);
        self.s.union_sizes.insert(groups.len());
        let mut out = Vec::new();
        let mut k = 0;
        for (g, inner) in groups.iter().enumerate() {
            for j in 0..inner.len() {
                k += 1;
                let leaf = if inner.len() >= 2 {
                    self.s.union_sizes.insert(inner.len());
                    format!("crate::unions::Union{}::U{}(__v_)", inner.len(), j + 1)
                } else {
                    "__v_".to_string()
                };
                out.push(format!("crate::unions::Union{n}::U{k}(__v_) => crate::unions::Union{}::U{}({leaf})", groups.len(), g + 1));
            }
        }
        Some(format!("match {v} {{ {} }}", out.join(", ")))
    }
}
