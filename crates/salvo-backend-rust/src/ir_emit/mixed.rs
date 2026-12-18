//! [rs-mixed-arg] A root slot bound arm by arm over a mixed union
//! (`Str in xs | Str`, `RootBinding.arms`): where every occurrence of
//! the slot's type variable is a top-level lent parameter, the variable is
//! the borrowed element and each argument is lent as a borrow of its arm's
//! value; otherwise the variable is the union for the whole callee.

use salvo_core::ir::{Expr, ExprKind, FnDecl, Param, PassMode};
use salvo_core::types::Qual;
use salvo_core::Ty;

use super::body::alike;
use super::slots::{bare_at, top_slot_at, TopRep};
use super::{is_copy_ty, is_proj, is_str, ModuleEmitter};

/// Whether `t` is a mixed union: two or more value arms alike to one
/// element (a projection's and an owned value's), no `Mut` arm.
fn is_mixed(t: &Ty) -> bool {
    let st = salvo_core::types::spread_union_quals(t);
    let vs = st.value_arms();
    vs.len() >= 2 && vs.iter().all(|a| alike(a, vs[0])) && !vs.iter().any(|a| super::is_mut_borrow(a))
}

impl<'a, 'p> ModuleEmitter<'a, 'p> {
    /// [rs-mixed-arg] The arms the call `e` of `f` bound its slot `slot`
    /// (over `var`) to, when it bound it arm by arm. Where the binding
    /// records none (a top-level slot binds `T` to the element and the
    /// slot to the projection arm's roots: `eq(u, w)` is `T := Str`), or
    /// there is none (a fill the IR builds for an implicit, `?eq` filled
    /// with std's `eq`, carries no bindings), an argument at the slot that
    /// is a mixed union gives the arms, its `None` arm dropped where the
    /// parameter is optional too.
    pub(crate) fn mixed_arms(&self, e: &Expr, f: &FnDecl, var: &str, slot: &str) -> Option<Ty> {
        let ExprKind::Call { root_bindings, args, .. } = &e.kind else { return None };
        if let Some(arms) = root_bindings.iter().find(|b| b.slot.get(1..) == Some(slot)).and_then(|b| b.arms.clone()) {
            return Some(arms);
        }
        let tys: Vec<Ty> = self.s.slotted.of_fn(f).params.iter().map(|p| self.s.unalias(&p.ty)).collect();
        tys.iter().zip(args).find_map(|(t, a)| {
            if !top_slot_at(t, slot, var) || !is_mixed(&a.ty) {
                return None;
            }
            let st = salvo_core::types::spread_union_quals(&a.ty);
            if st.has_none_arm() && !t.has_none_arm() {
                return None;
            }
            Some(Ty::anon_union(st.value_arms().into_iter().cloned().collect()))
        })
    }

    /// [rs-mixed-arg] Where the call `e` of `f` holds its top-level slot
    /// `slot` over `var`, bound arm by arm, as the borrowed element (rule
    /// 2 of the Rust rendering record §6.2): the arms and the element's type
    /// argument (`Str in _`, `&str`). Only where every occurrence of `var`
    /// is a top-level lent read-only parameter (`T in ?r`, `(T in ?r)?`) or a fn type whose argument is not over the union (a lambda
    /// the checker typed over the arms keeps the union): no bare `T`
    /// beside it, `T` nowhere in the result.
    pub(crate) fn mixed_borrow(&self, e: &Expr, f: &FnDecl, args: &[Expr], var: &str, slot: &str) -> Option<(Ty, Ty)> {
        let arms = self.mixed_arms(e, f, var, slot)?;
        if !matches!(self.top_rep(f, var, slot, &e.ty), Ok(TopRep::Borrow)) {
            return None;
        }
        let sig = self.s.slotted.of_fn(f);
        if super::rooted::mentions(sig.ret, var) {
            return None;
        }
        for (i, p) in sig.params.iter().enumerate().skip(sig.effect_params) {
            let t = self.s.unalias(&p.ty);
            if bare_at(&t, var) {
                return None;
            }
            if let Ty::Fn { .. } = t.strip_quals() {
                if !super::rooted::mentions(&t, var) {
                    continue;
                }
                let over_union = args.get(i).is_some_and(|a| match a.ty.strip_quals() {
                    Ty::Fn { params, ret, .. } => params.iter().chain(std::iter::once(ret.as_ref())).any(is_mixed),
                    _ => true,
                });
                if over_union {
                    return None;
                }
            }
        }
        let el = Self::mixed_elem(&arms)?;
        Some((arms, el))
    }

    /// [rs-mixed-arg] The borrowed element a variable bound arm by arm to
    /// `arms` is rendered as at a call holding it read-only: the element
    /// the arms are alike to, as a projection of no root (`&str` for `Str in xs | Str`). `None` when the arms are not one element's.
    fn mixed_elem(arms: &Ty) -> Option<Ty> {
        let st = salvo_core::types::spread_union_quals(arms);
        if st.has_none_arm() || !is_mixed(&st) {
            return None;
        }
        let base = st.value_arms()[0].strip_top_proj();
        Some(base.qualify(vec![Qual { name: "proj".into(), args: Vec::new(), links: Vec::new(), effect: false }]))
    }

    /// [rs-mixed-arg] The parameters at `f`'s slot `slot` over `var` given
    /// a mixed value, in `ps`, typed as the union `arms` (optional where
    /// the argument is), so the argument is lent as the union before
    /// `mixed_args` views it. A single arm's value keeps the parameter,
    /// lent as the element as any argument at `T := &B` is.
    pub(crate) fn mixed_params(&self, f: &FnDecl, args: &[Expr], var: &str, slot: &str, arms: &Ty, ps: &mut [Param]) {
        let tys: Vec<Ty> = self.s.slotted.of_fn(f).params.iter().map(|p| self.s.unalias(&p.ty)).collect();
        for (i, t) in tys.iter().enumerate() {
            if !top_slot_at(t, slot, var) || i >= ps.len() || i >= args.len() || !is_mixed(&args[i].ty) {
                continue;
            }
            let mut u = salvo_core::types::spread_union_quals(arms);
            if t.has_none_arm() && args[i].ty.has_none_arm() {
                if let Some(a) = u.set_arms() {
                    u = Ty::anon_union(a.iter().cloned().chain(std::iter::once(Ty::none())).collect());
                }
            }
            ps[i].ty = u;
        }
    }

    /// [rs-mixed-arg] `code`, a borrow of a mixed value of type `src` (`&Free_AB<&str,
    /// String>`), as a borrow of its arm's value (`&str`): a projection arm
    /// is already one, an owned arm is borrowed where it is. Optional
    /// (`Some(…)`) where `opt`; a source with a `None` arm stays `None`.
    /// `None` when `src` is not a mixed union.
    fn mixed_view(&mut self, code: &str, src: &Ty, opt: bool) -> Option<String> {
        self.mixed_view_held(code, src, opt, false)
    }

    /// `mixed_view`, of a value `held` as its union of borrows ([rs-lent]: a
    /// closure's parameter arriving in its lent form), whose every arm is
    /// already the borrow.
    fn mixed_view_held(&mut self, code: &str, src: &Ty, opt: bool, held: bool) -> Option<String> {
        self.mixed_view_at(code, src, opt, held, false)
    }

    /// `mixed_view_held`, `code` the union of borrows itself (matched by
    /// value) where `by_value`.
    fn mixed_view_at(&mut self, code: &str, src: &Ty, opt: bool, held: bool, by_value: bool) -> Option<String> {
        let st = salvo_core::types::spread_union_quals(src);
        if !is_mixed(&st) {
            return None;
        }
        let vs: Vec<Ty> = st.value_arms().into_iter().cloned().collect();
        let src_opt = st.has_none_arm();
        if src_opt && !opt {
            return None;
        }
        let n = vs.len();
        // A fill's parameters are erased (`Str | Str`): which arm is the
        // borrow is not written, so each arm is borrowed in a form that
        // takes either.
        let erased = !vs.iter().any(is_proj);
        let elem = if erased && !is_str(&vs[0]) && !is_copy_ty(&vs[0]) {
            let el = Self::mixed_elem(&st)?;
            Some(self.ty(&el))
        } else {
            None
        };
        let paths: Vec<String> = (0..n).map(|i| self.s.positional_union(n, i)).collect();
        let mut arms: Vec<String> = vs
            .iter()
            .enumerate()
            .map(|(i, a)| {
                let x = if held && by_value {
                    "__a_".to_string()
                } else if held || is_copy_ty(a) || (!erased && is_proj(a)) {
                    "*__a_".to_string()
                } else if erased && is_str(a) {
                    "&__a_[..]".to_string()
                } else if let Some(el) = &elem {
                    format!("{{ let __r_: {el} = __a_; __r_ }}")
                } else if is_str(a) {
                    "__a_.as_str()".to_string()
                } else {
                    "__a_".to_string()
                };
                let pat = format!("{}(__a_)", paths[i]);
                if src_opt { format!("Some({pat}) => Some({x})") } else { format!("{pat} => {x}") }
            })
            .collect();
        if src_opt {
            arms.push("None => None".to_string());
        }
        let m = format!("(match {code} {{ {} }})", arms.join(", "));
        Some(if opt && !src_opt { format!("Some{m}") } else { m })
    }

    /// [rs-mixed-arg] Each mixed argument of `f` at its top-level slot
    /// `slot` over `var`, lent as a borrow of its arm's value: `a[i]`, the
    /// argument's rendering at `ps[i]` (`mixed_params`' union), is a
    /// borrow of the union.
    pub(crate) fn mixed_args(&mut self, f: &FnDecl, args: &[Expr], ps: &[Param], var: &str, slot: &str, a: &mut [String]) {
        let tys: Vec<Ty> = self.s.slotted.of_fn(f).params.iter().map(|p| self.s.unalias(&p.ty)).collect();
        for (i, t) in tys.iter().enumerate().take(ps.len().min(a.len()).min(args.len())) {
            if !top_slot_at(t, slot, var) || f.params[i].mode == PassMode::Moved || !is_mixed(&args[i].ty) {
                continue;
            }
            let code = a[i].clone();
            match self.mixed_view(&code, &ps[i].ty, t.has_none_arm()) {
                Some(v) => a[i] = format!("&{v}"),
                None => self.error(crate::messages::rs_mixed_arg_arms(&f.name, var, "an argument at it is not one of its arms")),
            }
        }
    }

    /// [rs-mixed-arg] Whether the call `e` of `f`, which binds its
    /// top-level slot `slot` over `var` arm by arm but does not hold it as
    /// the element (`mixed_borrow`), is refused: the union is what renders
    /// it (`type_arg`, `slot_reps`' arms), so a type argument that is not
    /// the union (the binding records the element, `T := Str`), a bare
    /// `T` lent beside the slot (`hp_or(u, w, f)`: no rendering lends the
    /// union and its arms' element together), a mixed value at an
    /// optional occurrence (`(T in ?r)?` would need the union copied into
    /// an option), and a writable occurrence given a single arm's value (a
    /// write through the arm wrapped into a union would reach a temporary,
    /// not the place) are refused. A consumed bare `T` stays
    /// `rs-slot-root:element`'s.
    pub(crate) fn mixed_union_refused(&mut self, e: &Expr, f: &FnDecl, args: &[Expr], var: &str, slot: &str, type_arg: &Ty) -> bool {
        let rep = self.top_rep(f, var, slot, &e.ty);
        if rep.is_err() {
            return false;
        }
        let refuse = |me: &mut Self, why: &str| {
            me.error(crate::messages::rs_mixed_arg_arms(&f.name, var, why));
            true
        };
        if !is_mixed(type_arg) {
            return refuse(self, "the call binds it to the element while an argument is the union");
        }
        let sig = self.s.slotted.of_fn(f);
        let tys: Vec<Ty> = sig.params.iter().map(|p| self.s.unalias(&p.ty)).collect();
        let effect_params = sig.effect_params;
        if tys.iter().skip(effect_params).any(|t| bare_at(t, var)) {
            return refuse(self, "it also takes the variable bare");
        }
        if tys.iter().zip(args).any(|(t, a)| top_slot_at(t, slot, var) && t.has_none_arm() && is_mixed(&a.ty)) {
            return refuse(self, "a mixed value is given where it takes the variable optional");
        }
        if matches!(rep, Ok(TopRep::Position)) {
            for (i, t) in tys.iter().enumerate().take(args.len()) {
                if top_slot_at(t, slot, var) && f.params[i].mode == PassMode::LentMut && !is_mixed(&args[i].ty) {
                    return refuse(self, "a single arm's value is given where it writes through the union");
                }
            }
        }
        false
    }

    /// [rs-mixed-arg] The unslotted variables of `f` a call holds as the
    /// borrowed element of a mixed argument (`eq(u, w)` over `eq<T>(a: T?,
    /// b: T?)`, `T := Str in xs`, `u: Str in xs | Str`), as a top-level
    /// slot bound arm by arm is held (`mixed_borrow`): every value parameter
    /// over the variable a lent read-only `T` or `T?`, the variable nowhere
    /// in the result, no fn value over the union, and the binding the
    /// element (or none, a fill's). Answers each variable's index, name and
    /// the element's type argument.
    pub(crate) fn bare_mixed(&self, f: &FnDecl, type_args: &[Ty], args: &[Expr]) -> Vec<(usize, String, Ty)> {
        let mut out = Vec::new();
        for (ti, tp) in f.type_params.iter().enumerate() {
            if tp.effect || super::rooted::mentions(&f.ret, &tp.name) || self.s.slot_over_var(f, &tp.name) {
                continue;
            }
            if let Some(b) = type_args.get(ti) {
                if is_mixed(b) || !b.is_proj() || super::is_mut_borrow(b) {
                    continue;
                }
            } else if !type_args.is_empty() {
                continue;
            }
            let mut arms: Option<Ty> = None;
            let mut ok = true;
            for (i, p) in f.params.iter().enumerate().skip(f.effect_params) {
                let t = self.s.unalias(&p.ty);
                if !super::rooted::mentions(&t, &tp.name) {
                    continue;
                }
                if let Ty::Fn { .. } = t.strip_quals() {
                    let over_union = args.get(i).is_some_and(|a| match a.ty.strip_quals() {
                        Ty::Fn { params, ret, .. } => params.iter().chain(std::iter::once(ret.as_ref())).any(is_mixed),
                        _ => true,
                    });
                    ok &= !over_union;
                    continue;
                }
                if !bare_at(&t, &tp.name) || p.mode != PassMode::Lent || i >= args.len() {
                    ok = false;
                    continue;
                }
                if is_mixed(&args[i].ty) && arms.is_none() {
                    let st = salvo_core::types::spread_union_quals(&args[i].ty);
                    if st.has_none_arm() && !t.has_none_arm() {
                        ok = false;
                        continue;
                    }
                    arms = Some(Ty::anon_union(st.value_arms().into_iter().cloned().collect()));
                }
            }
            let Some(arms) = arms.filter(|_| ok) else { continue };
            let Some(el) = Self::mixed_elem(&arms) else { continue };
            out.push((ti, tp.name.clone(), el));
        }
        out
    }

    /// [rs-mixed-arg] Each mixed argument at a variable `bare_mixed` found,
    /// lent as a borrow of its arm's value, as `mixed_args` does at a slot.
    pub(crate) fn bare_mixed_args(&mut self, f: &FnDecl, args: &[Expr], vars: &[(usize, String, Ty)], a: &mut [String]) {
        for (i, p) in f.params.iter().enumerate().skip(f.effect_params).take(a.len().min(args.len())) {
            let t = self.s.unalias(&p.ty);
            if !vars.iter().any(|(_, v, _)| bare_at(&t, v)) || !is_mixed(&args[i].ty) {
                continue;
            }
            let code = a[i].clone();
            let inner = super::body::peel_wrappers(&args[i]).clone();
            let st = super::body::bare(&inner).and_then(|r| self.f.tys.get(&r.0)).cloned().unwrap_or_else(|| self.storage_ty(&inner));
            let held = super::is_borrowed_union(&st) && st.value_arms().iter().all(|x| is_proj(x) || is_copy_ty(x));
            // [rs-lent] A lent slot takes the element by value: viewed from
            // the argument itself, not from its rendering at the union.
            let fp = self.fn_params(f);
            let lent = fp.get(i).is_some_and(|p| super::is_lent(&p.ty) || (super::is_borrowed_union(&p.ty) && p.ty.value_arms().iter().any(|x| super::is_lent(x))));
            if lent {
                let code = if held { self.raw(&inner, 0) } else { self.borrow(&inner, 0) };
                match self.mixed_view_at(&code, &inner.ty, t.has_none_arm(), held, held) {
                    Some(v) => a[i] = v,
                    None => self.error(crate::messages::rs_mixed_arg_arms(&f.name, &vars[0].1, "an argument at it is not one of its arms")),
                }
                continue;
            }
            match self.mixed_view_held(&code, &args[i].ty, t.has_none_arm(), held) {
                Some(v) => a[i] = format!("&{v}"),
                None => self.error(crate::messages::rs_mixed_arg_arms(&f.name, &vars[0].1, "an argument at it is not one of its arms")),
            }
        }
    }
}
