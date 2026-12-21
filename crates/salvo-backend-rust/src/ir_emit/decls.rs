//! Declarations and types for the Rust IR emitter.

use std::collections::HashSet;

use salvo_core::types::{Ty, UnionForm};
use salvo_core::ir::{Decl, ExprKind, FnDecl, FnKind, ImplDecl, InterfaceDecl, Param, PassMode, Stmt, StructDecl, TypeParam};

use super::{is_copy_ty, is_mut, is_proj, ModuleEmitter};
use crate::messages;
use crate::emit::{
    host_mod_name, member_ident, platform_adapter_name, platform_trait_name, rs_ident, stateful_trait_name, stateless_trait_name,
};

/// Where a fn type is spelled: the shape of a callback differs by who holds it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum FnPos {
    /// A lent parameter of a top-level fn: `&mut impl FnMut(..)`.
    Param,
    /// A parameter of a trait member or an implicit: `&mut dyn FnMut(..)`.
    DynParam,
    /// Kept past the call (a struct field, an iterator fn's callback):
    /// `Arc<dyn Fn(..) + Send + Sync>` / `impl Fn + Send + Sync + 'static`.
    Stored,
    Owned,
    /// A local closure: annotated, borrowing what it captures.
    Local,
}

/// The mode a fn type's `i`th parameter is passed in [fn-contract].
pub(crate) fn fn_ty_param_mode(t: &Ty, i: usize) -> PassMode {
    let Ty::Fn { params, contract, .. } = t.strip_quals() else { return PassMode::Lent };
    let p = params.get(i);
    let (kept, mutable) = match contract.as_ref().and_then(|c| c.get(i)) {
        // A union with a `Mut` arm (`Mut A | Mut B`) is lent mutably, as a
        // fn's parameter of that type is.
        Some(c) => (c.kept, c.mutable || p.is_some_and(super::elem_mut)),
        None => (true, p.is_some_and(super::elem_mut)),
    };
    if kept && mutable {
        PassMode::LentMut
    } else if kept {
        PassMode::Lent
    } else {
        PassMode::Moved
    }
}

/// The names an `in …` qualifier says a type borrows from.
pub(crate) fn proj_sources(t: &Ty, out: &mut Vec<String>) {
    match &*t.flat_view() {
        Ty::Qualified { quals, base } => {
            for q in quals.iter().filter(|q| salvo_core::types::is_proj_name(&q.name)) {
                for a in &q.args {
                    if let Ty::ValueRef { path, .. } = a {
                        out.push(path.split('.').next().unwrap_or(path).to_string());
                    }
                }
            }
            proj_sources(base, out);
        }
        Ty::Named { args, .. } => args.iter().for_each(|a| proj_sources(a, out)),
        Ty::Inst { view, .. } => view.parts().iter().for_each(|a| proj_sources(a, out)),
        Ty::Tuple(arms) => arms.iter().for_each(|a| proj_sources(a, out)),
        Ty::Array(e) => proj_sources(e, out),
        Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => {}
        _ => {}
    }
}

/// Whether a set (a named or free union, as the checker writes it) is anywhere in `t`: a checker type, not an IR one.
fn holds_set(t: &Ty) -> bool {
    match t {
        Ty::Subset { .. } | Ty::Free { .. } => true,
        Ty::Named { args, .. } | Ty::Tuple(args) | Ty::Inst { args, .. } => args.iter().any(holds_set),
        Ty::Qualified { base, .. } | Ty::Array(base) => holds_set(base),
        Ty::Tagged { payload, .. } => holds_set(payload),
        _ => false,
    }
}

impl<'a, 'p> ModuleEmitter<'a, 'p> {
    // ------------------------------------------------------------- types --

    pub fn ty(&mut self, t: &Ty) -> String {
        // [union-model] The IR erases a named or free union to its positional
        // union before a backend sees a type; a literal arm of its ceiling is
        // collapsed there, so the set is lowered before the literal test.
        if matches!(t, Ty::Subset { .. } | Ty::Free { .. }) {
            let erased = salvo_core::ir::build::erase(t);
            // An optional of no instance erases to itself. An IR one (no set left in its payload) is spelled as
            // its flat form with its payload's instances kept, as the IR's `Union` arm does; a checker type at a
            // host boundary is positional.
            let checker = t.option_payload().is_some_and(holds_set);
            let erased = if checker || !erased.is_bare_option() { erased.expand_instances() } else { erased };
            return if erased.is_bare_option() { self.ty(&erased.flat_view()) } else { self.ty(&erased) };
        }
        if let Ty::Named { name, args, .. } = t {
            if args.is_empty() && self.f.render_subst.contains_key(name) {
                return self.ty(&Ty::Var(name.clone()));
            }
        }
        if !self.f.plain_vars.is_empty() {
            let s = super::strip_plain_proj(t, &self.f.plain_vars);
            if &s != t {
                let saved = std::mem::take(&mut self.f.plain_vars);
                let r = self.ty(&s);
                self.f.plain_vars = saved;
                return r;
            }
        }
        if salvo_core::literal::mentions_lit(t) {
            return self.ty(&salvo_core::literal::collapse_ty(t));
        }
        match t {
            Ty::Subset { .. } | Ty::Free { .. } => unreachable!("[union-model] lowered above"),
            // [rs-union-enum] An enum is its declaration under its arguments,
            // in an `Option` when the instance is optional.
            Ty::Inst { key, args, view } => match self.s.enums.of_ty(t) {
                Some(_) => {
                    let a: Vec<String> = args.iter().map(|x| self.ty(x)).collect();
                    let base = self.type_path(key);
                    let inner = if a.is_empty() { base } else { format!("{base}<{}>", a.join(", ")) };
                    if view.has_none_arm() { format!("Option<{inner}>") } else { inner }
                }
                None => match view.form() {
                    salvo_core::types::UnionForm::Arms(_) => self.union_ty(&view.view_ty()),
                    salvo_core::types::UnionForm::One(one) => self.ty(one),
                },
            },
            Ty::Lit(l) => self.ty(&Ty::named(l.base())),
            // [union-tag-type] The IR erases tags before a backend sees a type; a
            // lone tag is its payload.
            Ty::Tagged { payload, .. } => self.ty(payload),
            Ty::ValueRef { .. } | Ty::Const(_) => String::new(),
            Ty::Named { name, args, .. } => {
                let args: Vec<Ty> = args.iter().filter(|a| !matches!(a, Ty::FnName(_))).map(|a| super::strip_nested_var_proj_in(a, true, &self.f.generics, &self.f.held_vars)).collect();
                if name == "Eff" && args.len() == 1 {
                    // [effect-var] `eff[E]` is the pack `E` is bound to.
                    if matches!(args[0].strip_quals(), Ty::Var(v) if self.f.effect_vars.contains(v)) {
                        return self.ty(&args[0]);
                    }
                    // [actor-monitor-handler] a plain effect's addr is its handle.
                    if let Ty::Named { name: eff, .. } = args[0].strip_quals() {
                        if self.s.symbols.effects.get(eff.as_str()).is_some_and(|e| !e.is_actor) {
                            return self.ty(&args[0]);
                        }
                    }
                }
                // [rs-union-recursive] A recursive union's reference to itself, left unexpanded
                // in a view, is its enum.
                if self.s.symbols.type_aliases.contains_key(name.as_str()) && self.s.ir.unions.unions.iter().any(|u| u.key == *name && u.recursive) {
                    if self.s.enums.tags(name).is_some() {
                        let a: Vec<String> = args.iter().map(|x| self.ty(x)).collect();
                        let base = self.type_path(name);
                        return if a.is_empty() { base } else { format!("{base}<{}>", a.join(", ")) };
                    }
                }
                if let Some(alias) = self.s.symbols.type_aliases.get(name.as_str()) {
                    if let Some(target) = alias.alias.as_ref() {
                        let subst: std::collections::HashMap<String, Ty> = alias.generics.iter().map(|g| g.name.clone()).zip(args.iter().cloned()).collect();
                        if let Some(expanded) = self.s.env().lowered(target, &subst) {
                            return self.ty(&salvo_core::ir::build::erase_positional(&expanded));
                        }
                    }
                }
                // [rs-pos-list] A list of positions into a list: the indices.
                if super::body::is_pos_list(t) {
                    return "Vec<usize>".to_string();
                }
                if let Some(rs) = crate::intrinsics::type_name(name) {
                    if matches!(name.as_str(), "Eff" | "Pool" | "Reply" | "None" | "Never") || args.is_empty() {
                        return rs.to_string();
                    }
                    let a: Vec<String> = args.iter().map(|x| self.ty(x)).collect();
                    return format!("{rs}<{}>", a.join(", "));
                }
                let erased = self.s.erased.is_erased(salvo_core::typekey::plain(name));
                let mut a: Vec<String> = if erased { Vec::new() } else { args.iter().map(|x| self.ty(x)).collect() };
                if self.s.borrowing.contains(name) {
                    a.insert(0, self.f.lt.clone().unwrap_or_else(|| "'_".to_string()));
                }
                // [rs-root-bundle] A bundled struct names the bundle in scope.
                if !erased && self.bundled_struct(name) {
                    a.push(self.bundle_ty_here());
                }
                // [rs-lent] A struct whose fn field lends a variable mutably
                // bounds it `LentMut`, and so must the fn naming it.
                if !erased {
                    let bounds = self.struct_lent_bounds(name);
                    if let Some(sd) = self.s.struct_decl(name).filter(|_| bounds.values().any(|m| *m)) {
                        let tp: Vec<String> = sd.type_params.iter().map(|t| t.name.clone()).collect();
                        for (t, x) in tp.iter().zip(args.iter()) {
                            if bounds.get(t) == Some(&true) {
                                let mut vs = Vec::new();
                                super::lent::lent_needs(x, &mut vs);
                                self.f.lent_mut_vars.extend(vs);
                            }
                        }
                    }
                    // [rs-lent] So does an effect's handle (and its traits)
                    // whose member lends the variable mutably.
                    self.mark_effect_lent_mut(name, &args);
                }
                let base = if self.s.symbols.handlers.get(name.as_str()).is_some_and(|h| h.platform) {
                    let plain = salvo_core::typekey::plain(name);
                    match self.s.symbols.key_modules.get(name.as_str()) {
                        Some(m) => format!("{}{}", self.s.prefix(m), platform_adapter_name(&rs_ident(plain))),
                        None => platform_adapter_name(&rs_ident(plain)),
                    }
                } else {
                    self.type_path(name)
                };
                if a.is_empty() { base } else { format!("{base}<{}>", a.join(", ")) }
            }
            Ty::Qualified { quals, base } => {
                // [rs-lent] A kept type variable is held in its lent form.
                if quals.iter().any(|q| q.name == super::LENT) {
                    let lt = self.f.lt.clone().unwrap_or_else(|| "'_".to_string());
                    let saved = self.f.lt.take();
                    let inner = self.ty(base);
                    self.f.lt = saved;
                    let form = if quals.iter().any(|q| q.name == "Mut") { "Mut" } else { "Ref" };
                    if form == "Mut" {
                        if let Ty::Var(v) = base.strip_quals() {
                            self.f.lent_mut_vars.insert(v.clone());
                        }
                    }
                    return format!("crate::lent::{form}<{lt}, {inner}>");
                }
                // [proj-type] A plain read-only `proj` renders as a borrow
                // of its base, `Mut` riding along as part of the element
                // type (never `&mut`): `Mut T in _` is `&T`, not a handle.
                // [rs-proj-mixed] A projection owned on some path (`Str in (xs |
                // None)`) is a `Cow`: borrowed where it is a view, owned where
                // the path owned it, read as a `&T` either way.
                if quals.iter().any(|q| q.name == "proj") && !is_copy_ty(base) && super::body::mixed_proj(t) {
                    let lt = self.f.lt.clone().unwrap_or_else(|| "'_".to_string());
                    let saved = self.f.lt.take();
                    let inner = self.unsized_ty(base);
                    self.f.lt = saved;
                    return format!("std::borrow::Cow<{lt}, {inner}>");
                }
                if quals.iter().any(|q| q.name == "proj") && !is_copy_ty(base) {
                    let lt = self.f.lt.clone().map(|l| format!("{l} ")).unwrap_or_default();
                    let saved = self.f.lt.take();
                    let inner = self.unsized_ty(base);
                    self.f.lt = saved;
                    return format!("&{lt}{inner}");
                }
                // [proj-handle] A `ref` handle's *bound* use is a `usize`
                // position, re-materialized at every use [rs-elem-mut] —
                // never spelled here. This fallback only fires where no
                // locator site applies (e.g. a bare type annotation this
                // emitter has not routed through the locator path yet);
                // until the real-borrow machinery for generic/custom
                // containers lands (v2), it is rendered as the reference
                // its permission implies, so the type is at least not
                // silently wrong.
                if quals.iter().any(|q| q.name == "ref") && !is_copy_ty(base) {
                    let lt = self.f.lt.clone().map(|l| format!("{l} ")).unwrap_or_default();
                    let m = if quals.iter().any(|q| q.name == "Mut") { "mut " } else { "" };
                    let saved = self.f.lt.take();
                    // A `Mut Str` lent mutably may grow: a `&mut String`.
                    let inner = if !m.is_empty() && super::is_str_base(base) { self.ty(base) } else { self.unsized_ty(base) };
                    self.f.lt = saved;
                    return format!("&{lt}{m}{inner}");
                }
                self.ty(base)
            }
            Ty::Tuple(es) => {
                let a: Vec<String> = es.iter().map(|x| self.ty(x)).collect();
                if a.len() == 1 { format!("({},)", a[0]) } else { format!("({})", a.join(", ")) }
            }
            // [rs-array] An owned array is its own type; a borrowed one is a
            // slice (`unsized_ty`).
            Ty::Array(e) => format!("crate::lent::SalvoArray<{}>", self.ty(e)),
            Ty::Fn { .. } => self.fn_ty(t, FnPos::Stored),
            Ty::Var(v) => match self.f.render_subst.get(v).cloned() {
                Some(t) => {
                    let saved = std::mem::take(&mut self.f.render_subst);
                    let r = self.ty(&t);
                    self.f.render_subst = saved;
                    r
                }
                None => v.clone(),
            },
            Ty::Never => "()".to_string(),
            // [error-trace-store] [rs-trace-thrown] The trace a narrowing binds.
            Ty::Trace => {
                self.s.needs_trace = true;
                "crate::trace::Trace".to_string()
            }
            // [proj-type] A rooted variable renders as its variable.
            Ty::RootedVar { name, .. } => self.ty(&Ty::Var(name.clone())),
            // [proj-type] Root references live in links and struct roots,
            // never in a position a type is rendered from.
            Ty::FnName(_) | Ty::Any | Ty::Unknown | Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) => {
                self.error(messages::rs_ir_unrenderable_type(&t));
                "()".to_string()
            }
        }
    }

    /// [rs-union-enum] The Rust type of the union `t` (an anonymous set of arms): the enum its arms
    /// are, in an `Option` when it holds `None`.
    fn union_ty(&mut self, t: &Ty) -> String {
        let arms: Vec<Ty> = t.value_arms().into_iter().cloned().collect();
        let lent = self.s.enums.lent_of(t).map(str::to_string);
        let free_arms = self.s.enums.free_arms_of(t).map(|(k, a)| (k.to_string(), a));
        let inner = match arms.len() {
            0 => "()".to_string(),
            1 => self.ty(&arms[0]),
            // [rs-free-enum] A union of borrows is its set's enum, generic over the arms.
            _ if free_arms.is_some() => {
                let (key, arms) = free_arms.unwrap_or_default();
                let a: Vec<String> = arms.iter().map(|x| self.ty(x)).collect();
                format!("{}<{}>", self.type_path(&key), a.join(", "))
            }
            // [rs-union-enum] A `Mut`-armed enum's lent form.
            _ if lent.is_some() => {
                let a: Vec<String> = arms.iter().map(|x| self.ty(x)).collect();
                format!("{}<{}>", self.lent_enum_path(lent.as_deref().unwrap_or_default()), a.join(", "))
            }
            n => {
                // [rs-union-positional] Every union with several arms is an enum.
                let msg = messages::rs_union_positional_no_enum(&format!("the union `{t}` of {n} arms"));
                self.error(msg);
                "()".to_string()
            }
        };
        if t.has_none_arm() { format!("Option<{inner}>") } else { inner }
    }

    /// [col-slice] What a borrow of `t` points at: a slice `[T]` for an
    /// array, whose borrow then takes a whole `Vec` and a run of one alike;
    /// `t` itself otherwise.
    pub fn unsized_ty(&mut self, t: &Ty) -> String {
        match t.strip_quals() {
            Ty::Array(e) => format!("[{}]", self.ty(e)),
            // [rs-str-borrow] A read-only borrow of a string is `&str`, so
            // an owned `String` and a slice of one (`substr`) pass alike.
            // A `Mut Str` is lent as `&mut String`: it may grow.
            Ty::Named { name, args, .. } if name == "Str" && args.is_empty() && !ty_carries_mut(t) => "str".to_string(),
            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => self.ty(t),
            _ => self.ty(t),
        }
    }

    /// A value slot's type, borrowed per `mode`: what a parameter is spelled.
    pub fn param_ty(&mut self, p: &Param, pos: FnPos) -> String {
        if matches!(p.ty.strip_quals(), Ty::Fn { .. }) {
            let pos = if p.mode == PassMode::Moved && pos == FnPos::Param { FnPos::Owned } else { pos };
            return self.fn_ty(&p.ty, pos);
        }
        // [rs-lent] [rs-fn-lend] A lent form a callback's answer may borrow
        // names the lifetime the two share.
        if super::is_lent(&p.ty) && self.f.lt.is_none() {
            if let Some((_, l)) = self.f.tie.iter().find(|(t, _)| *t == super::body::strip_all_pub(&p.ty)).cloned() {
                self.f.lt = Some(l);
                let t = self.ty(&p.ty);
                self.f.lt = None;
                return t;
            }
        }
        let t = self.ty(&p.ty);
        if is_copy_ty(&p.ty) || is_proj(&p.ty) || p.variadic {
            return t;
        }
        // A borrowing struct carries the lifetime itself.
        let tie = self.f.tie.iter().find(|(t, _)| *t == super::body::strip_all_pub(&p.ty)).map(|(_, l)| l.clone());
        let lt = if self.s.holds_proj(&p.ty) { String::new() } else { tie.or_else(|| self.f.lt.clone()).map(|l| format!("{l} ")).unwrap_or_default() };
        match p.mode {
            PassMode::Moved => t,
            PassMode::Lent => format!("&{lt}{}", self.unsized_ty(&p.ty)),
            PassMode::LentMut => format!("&{lt}mut {}", self.unsized_ty(&p.ty)),
        }
    }

    /// A fn type at a position.
    pub fn fn_ty(&mut self, t: &Ty, pos: FnPos) -> String {
        let lends = self.s.fn_ty_lends_mut(t);
        let t = &self.s.unalias(t);
        let Ty::Fn { params, ret, effects, .. } = t.strip_quals() else { return self.ty(t) };
        // [rs-view] A fn value answering a view answers positions in the
        // parameter each of its result's root slots looks into; one taking
        // a view takes the view's root alongside (below).
        if self.s.view_in(ret).is_some() && self.s.fn_ty_view_result_params(t).is_none() {
            self.error(messages::rs_view_unsupported("a fn type answering a writable view over no one parameter per root (its result's roots are not known where it is called)"));
        }
        // [rs-view] `dyn FnMut(&A, &B) -> S<'_>` names no lifetime: a struct
        // holding projections answered over more than one borrowed parameter
        // is tied to all of them by one higher-ranked lifetime,
        // `dyn for<'__l> FnMut(&'__l A, &'__l B) -> S<'__l>`.
        let answers_borrowing = matches!(ret.strip_quals(), Ty::Named { name, .. } if self.s.borrowing.contains(name));
        let hrtb = answers_borrowing && params.iter().filter(|p| !is_copy_ty(p)).count() > 1;
        let saved = self.f.lt.take();
        let saved_tie = if hrtb { Some(std::mem::take(&mut self.f.tie)) } else { None };
        let mut ps: Vec<String> = Vec::new();
        // [throw] A throw is not threaded in: the value answers a
        // `ControlFlow` instead, as a named fn that may throw does
        // [rs-throw-controlflow].
        for e in salvo_core::threaded_effects(effects) {
            let h = self.ty(&e);
            ps.push(format!("&{h}"));
        }
        let throws = salvo_core::fn_type_throws(t);
        let handed = matches!(pos, FnPos::Stored | FnPos::Owned) && self.fn_ty_handed_roots(t);
        for (i, p) in params.iter().enumerate() {
            let mut mode = fn_ty_param_mode(t, i);
            if lends && mode == PassMode::LentMut {
                mode = PassMode::Lent;
            }
            let inner = if matches!(p.strip_quals(), Ty::Fn { .. }) { self.fn_ty(p, FnPos::DynParam) } else { self.ty(p) };
            // [rs-lent] [rs-opt-borrow] A kept parameter arrives in its kept
            // form at every position, as a fn's own kept parameter does: a
            // type variable lent (`Ref<'_, T>`), a union as its union of
            // borrows (`Free_AB<&A, Ref<'_, T>>`).
            let rooted_vars = self.f.rooted_vars.clone();
            if let Some(k) = self.fn_ty_kept(p, mode, lends || handed, &|v| rooted_vars.contains(v)) {
                let tie = if super::is_lent(&k) { self.f.tie.iter().find(|(t, _)| *t == super::body::strip_all_pub(p)).map(|(_, l)| l.clone()) } else { None };
                let lt = if hrtb { Some("'__l".to_string()) } else { tie };
                let saved_lt = std::mem::replace(&mut self.f.lt, lt);
                ps.push(self.ty(&k));
                self.f.lt = saved_lt;
                continue;
            }
            if is_copy_ty(p) || is_proj(p) || matches!(p.strip_quals(), Ty::Fn { .. }) {
                ps.push(inner);
                continue;
            }
            let tie = if hrtb { "'__l ".to_string() } else { self.f.tie.iter().find(|(t, _)| *t == super::body::strip_all_pub(p)).map(|(_, l)| format!("{l} ")).unwrap_or_default() };
            let inner = if (matches!(p.strip_quals(), Ty::Array(_)) || super::is_str(p)) && mode != PassMode::Moved { self.unsized_ty(p) } else { inner };
            ps.push(match mode {
                PassMode::Moved => inner,
                PassMode::Lent => format!("&{tie}{inner}"),
                PassMode::LentMut => format!("&{tie}mut {inner}"),
            });
        }
        let fn_t = Ty::Fn { params: params.clone(), ret: ret.clone(), contract: None, effects: Vec::new() };
        ps.extend(self.fn_ty_view_roots(&fn_t).into_iter().flat_map(|(_, r)| r));
        // [rs-root-bundle] A callback over a bundled declaration's type
        // parameters is handed its bundle, last.
        let vars = self.f.bundle_vars.clone();
        if self.fn_ty_takes_bundle(t, &vars) {
            ps.push(Self::bundle_param_ty(&self.bundle_ty_here(), self.fn_ty_bundle_mut(t, &vars)));
        }
        // [rs-slot-root] A declaration's further groups' roots, each to the
        // fn types mentioning its variables.
        if self.f.callee_bundle.is_none() {
            for r in self.f.extra_roots.clone() {
                if self.fn_ty_takes_bundle(t, &r.vars) {
                    ps.push(Self::bundle_param_ty(&r.ty, self.fn_ty_bundle_mut(t, &r.vars)));
                }
            }
        }
        let r = if lends {
            // [rs-path] A lending callback answers the path.
            let ret = ret.clone();
            let p = self.handle_path_ty(&ret).map(|pt| self.path_rust(&pt)).unwrap_or_else(|| "usize".to_string());
            if ret.strip_quals().has_none_arm() { format!(" -> Option<{p}>") } else { format!(" -> {p}") }
        } else if let Some(m) = &throws {
            let v = if ret.is_none_ty() { "()".to_string() } else { self.ty(ret) };
            self.s.needs_trace = true;
            format!(" -> std::ops::ControlFlow<crate::trace::Thrown<{}>, {v}>", self.ty(m))
        } else if ret.is_none_ty() {
            String::new()
        } else if hrtb {
            self.f.lt = Some("'__l".to_string());
            let r = self.ty(ret);
            format!(" -> {r}")
        } else {
            format!(" -> {}", self.ty(ret))
        };
        self.f.lt = saved;
        if let Some(t) = saved_tie {
            self.f.tie = t;
        }
        let sig = format!("({}){r}", ps.join(", "));
        let hr = if hrtb { "for<'__l> " } else { "" };
        match pos {
            FnPos::Param | FnPos::DynParam | FnPos::Local => format!("&mut dyn {hr}FnMut{sig}"),
            FnPos::Stored => format!("std::sync::Arc<dyn {hr}Fn{sig} + Send + Sync>"),
            FnPos::Owned => format!("impl {hr}Fn{sig} + Send + Sync + 'static"),
        }
    }

    /// [rs-lent] A fn's type parameters, each bounded by its lent form:
    /// `crate::lent::Own` (copied by `T::own`), or `crate::lent::Lent` for a
    /// `canbe linear` one, which is never copied.
    fn generics(&self, tps: &[TypeParam]) -> Vec<String> {
        tps.iter().map(|t| format!("{}: crate::lent::{}", t.name, if t.canbe_linear { "Lent" } else { "Own" })).collect()
    }

    // ------------------------------------------------------------- decls --

    pub fn decl(&mut self, d: &Decl) {
        // [rs-proj-position] A read the checker lets stand after a change to
        // one of a value's roots needs the value held as positions
        // [rs-proj-partial]: a fn's locals are checked where it is emitted;
        // a handler member or an `init` with one is refused.
        let bodies: Vec<&FnDecl> = match d {
            Decl::Impl(h) => h.init.iter().chain(h.members.iter()).collect(),
            _ => Vec::new(),
        };
        for f in bodies {
            if self.s.ir.decision.spared.contains(&f.id) {
                self.error(messages::rs_proj_position_unsupported(&f.name));
            }
        }
        match d {
            Decl::Struct(s) => self.struct_decl(s),
            Decl::Union(u) if self.s.enums.tags(&self.s.key_of(&u.id, &u.name)).is_some() => {
                self.enum_union_decl(u);
                // [platform-factory] [rs-platform-factory] An enum a host
                // builds takes its factories as an inherent impl beside its
                // variants (the checker makes them for a non-generic
                // declaration only; one admitting `None` gets none, as a
                // positional one).
                if let Some(f) = u.factories.clone() {
                    if f.nullable {
                        self.out.push_str(&format!("\n// No factories for `{}`: it admits `None`, and Rust has no inherent impl on an `Option` [platform-factory].\n", u.name));
                    } else if !u.type_params.is_empty() {
                        self.error(messages::rs_ir_unsupported_node(&format!("factories for the generic enum `{}`", u.name)));
                    } else {
                        let key = self.s.key_of(&u.id, &u.name);
                        let code = self.factory_impl(&rs_ident(&u.name), "Self", false, &[f], Some(&key), &[]);
                        self.out.push_str(&code);
                    }
                }
            }
            Decl::Union(u) => {
                // [platform-factory] a named union a host builds: the alias
                // the factories hang off.
                if let Some(f) = u.factories.clone() {
                    if f.nullable {
                        self.out.push_str(&format!("\n// No factories for `{}`: it admits `None`, and Rust has no inherent impl on an `Option` [platform-factory].\n", u.name));
                    } else {
                        let alias = rs_ident(&u.name);
                        let union = self.ty(&f.union);
                        self.out.push_str(&format!("\npub type {alias} = {union};\n"));
                        let code = self.factory_impl(&alias, "Self", false, &[f], None, &[]);
                        self.out.push_str(&code);
                    }
                }
            }
            Decl::Interface(i) => self.interface_decl(i),
            Decl::Impl(h) => self.impl_decl(h),
            Decl::Fn(f) => {
                let code = self.fn_decl(f, None, 0);
                self.out.push_str(&code);
                if let Some(x) = f.factories.clone() {
                    let sig: Vec<Ty> = f.params.iter().map(|p| p.ty.clone()).chain(std::iter::once(f.ret.clone())).collect();
                    let code = self.factory_impl(&salvo_core::abi::upper_camel(&f.name), "", true, &[x], None, &sig);
                    self.out.push_str(&code);
                }
            }
            Decl::PlatformType(t) => {
                if t.platform {
                    let code = self.platform_type(t);
                    self.out.push_str(&code);
                }
            }
            Decl::Static(st) => self.static_decl(st),
            Decl::Enum(e) => self.enum_decl(e),
        }
    }

    /// [rs-union-enum] A named union as its own enum: a variant per arm,
    /// named by the arm's tag and holding its payload (a payload-less tag
    /// holds its unit struct), generic over the declaration's parameters.
    /// Derives and its lent forms as a struct's: lent as a borrow of the
    /// whole, owned by `clone`.
    fn enum_union_decl(&mut self, u: &salvo_core::ir::UnionDecl) {
        let key = self.s.key_of(&u.id, &u.name);
        let tps: Vec<String> = u.type_params.iter().filter(|t| !t.effect).map(|t| t.name.clone()).collect();
        self.union_enum_named(&key, &u.name, &rs_ident(&u.name), tps);
    }

    /// [rs-union-enum] The enum of the union keyed `key` (written `shown`), named `name`, over
    /// the declaration's own type parameters `own_tps`.
    pub(super) fn union_enum_named(&mut self, key: &str, shown: &str, name: &str, own_tps: Vec<String>) {
        let key = key.to_string();
        let tags: Vec<String> = self.s.enums.tags(&key).map(<[String]>::to_vec).unwrap_or_default();
        // The declaration's arms over its own parameters, in arm order.
        let arms: Vec<Ty> = self.s.enums.declared(self.s.ir, &key).map(<[Ty]>::to_vec).unwrap_or_default();
        if arms.len() != tags.len() {
            self.error(messages::rs_ir_unsupported_node(&format!("the enum of union `{}`: its declaration has {} arms, its instances {}", shown, arms.len(), tags.len())));
            return;
        }
        // [rs-proj-held] An arm holding a writable projection owned on some
        // path: its root is the declaration's slot, whose container type is
        // not known here, so there is no position type.
        if arms.iter().any(|a| super::body::held_mixed(a) || super::body::holds_held_mixed(a)) {
            self.error(messages::rs_proj_held_shape("is held in a union's arm"));
            return;
        }
        let declared_ps: Vec<String> = self.s.enums.declared_params(self.s.ir, &key).map(<[String]>::to_vec).unwrap_or_default();
        // A root-generic union is generic over its arms' types.
        let arm_generic = declared_ps.iter().any(|p| p.starts_with('#'));
        let tps: Vec<String> = if arm_generic { declared_ps.iter().map(|p| p.replace('#', "A_")).collect() } else { own_tps };
        // The payloads must be over the declaration's own parameters, or the variants would name others.
        if !arm_generic && self.s.enums.declared_params(self.s.ir, &key).is_some_and(|ps| ps != tps.as_slice()) {
            self.error(messages::rs_ir_unsupported_node(&format!("the enum of union `{}`: its payloads are not over its declared type parameters", shown)));
            return;
        }
        let generics = if tps.is_empty() { String::new() } else { format!("<{}>", tps.join(", ")) };
        let (mut opaque, mut no_clone) = (false, false);
        let mut variants = String::new();
        let std_result = key == salvo_syntax::known::RESULT_TYPE;
        let traced = |tag: &str| std_result && tag == "Err";
        if std_result {
            self.s.needs_trace = true;
        }
        let arm_vars: std::collections::HashMap<String, Ty> = declared_ps.iter().filter(|p| p.starts_with('#')).map(|p| (p.clone(), Ty::Var(p.replace('#', "A_")))).collect();
        for (i, (tag, arm)) in tags.iter().zip(&arms).enumerate() {
            let renamed = subst_ty(arm, &arm_vars);
            let arm = &renamed;
            let (o, c) = self.host_limits(arm, 0);
            opaque |= o || matches!(arm.strip_quals(), Ty::Fn { .. });
            no_clone |= c;
            let payload = if matches!(arm.strip_quals(), Ty::Fn { .. }) { self.fn_ty(arm, FnPos::Stored) } else { self.ty(arm) };
            // [rs-union-recursive] An arm that holds the enum holds it boxed.
            let payload = if self.s.enums.boxed_key(&key, i) { format!("Box<{payload}>") } else { payload };
            // [rs-trace-hidden-field] std's `Result` keeps a caught failure's trace beside its `Err`.
            let payload = if traced(tag) { format!("{payload}, crate::trace::Trace") } else { payload };
            variants.push_str(&format!("    {}({payload}),\n", rs_ident(tag)));
        }
        let derives = if !opaque {
            "#[derive(Clone, Debug, PartialEq)]\n"
        } else if no_clone {
            ""
        } else {
            "#[derive(Clone)]\n"
        };
        self.out.push_str(&format!("\n{derives}pub enum {name}{generics} {{\n{variants}}}\n"));
        // [rs-trace-hidden-field] Reading the trace, and an `Err` written by hand (host files build one
        // with `Result::err`).
        if std_result && tags.iter().any(|t| t == "Err") {
            let err_ty = tags.iter().position(|t| t == "Err").and_then(|i| arms.get(i)).map(|a| self.ty(&subst_ty(a, &arm_vars))).unwrap_or_default();
            self.out.push_str(&format!(
                "\nimpl{generics} {name}{generics} {{\n    pub fn __trace_(&self) -> crate::trace::Trace {{\n        match self {{\n            {name}::Err(_, __t_) => __t_.clone(),\n            #[allow(unreachable_patterns)]\n            _ => crate::trace::Trace::none(),\n        }}\n    }}\n\n    pub fn err(e: {err_ty}) -> Self {{\n        {name}::Err(e, crate::trace::Trace::none())\n    }}\n\n    pub fn with_trace_(self, t: crate::trace::Trace) -> Self {{\n        match self {{\n            {name}::Err(e, _) => {name}::Err(e, t),\n            #[allow(unreachable_patterns)]\n            other => other,\n        }}\n    }}\n\n    pub fn returned_(self, element: &'static str) -> Self {{\n        match self {{\n            {name}::Err(e, t) => {name}::Err(e, t.push(element)),\n            #[allow(unreachable_patterns)]\n            other => other,\n        }}\n    }}\n}}\n"
            ));
        }
        let by = if no_clone { "lent_by_ref" } else { "lent_by_clone" };
        self.out.push_str(&format!("crate::lent::{by}!([{}] {name}{generics});\n", tps.join(", ")));
        // A `Mut`-armed enum is lent as an enum of its arms' borrows.
        if self.s.enums.mut_armed_key(&key) {
            let variants: Vec<String> = tags.iter().map(|t| rs_ident(t)).collect();
            self.out.push_str(&crate::emit::lent_enum_decl(&format!("{name}__Lent"), &variants));
        }
        // [net-wire-format] [rs-wire] The codec: one byte for the arm's
        // index, then its payload, as a positional union's; conditional on
        // the parameters, present when every arm's payload has one.
        if self.s.needs_wire && arms.iter().all(|a| self.wire_capable(a, 0)) {
            let g = if tps.is_empty() { String::new() } else { format!("<{}>", tps.iter().map(|t| format!("{t}: Clone + 'static + crate::wire::__Wire_")).collect::<Vec<_>>().join(", ")) };
            let mut enc = String::new();
            let mut dec = String::new();
            for (i, tag) in tags.iter().enumerate() {
                let v = rs_ident(tag);
                // [rs-union-recursive] A boxed arm encodes what its box holds.
                let (val, built) = if self.s.enums.boxed_key(&key, i) { ("&**v", "Box::new(crate::wire::__Wire_::__dec_(r)?)") } else { ("v", "crate::wire::__Wire_::__dec_(r)?") };
                // [error-trace-wire] The wire form carries no trace: a decoded `Err` has none.
                let (rest, none) = if traced(tag) { (", _", ", crate::trace::Trace::none()") } else { ("", "") };
                enc.push_str(&format!("            {name}::{v}(v{rest}) => {{\n                crate::wire::__enc_name_({tag:?}, out);\n                crate::wire::__Wire_::__enc_({val}, out);\n            }}\n"));
                dec.push_str(&format!("            {tag:?} => Some({name}::{v}({built}{none})),\n"));
            }
            let named = self.wire_name_expr(&key, &tps);
            let arms: String = tags.iter().map(|t| format!("            {name}::{}({}) => {t:?},\n", rs_ident(t), if traced(t) { ".." } else { "_" })).collect();
            self.out.push_str(&format!(
                "\nimpl{g} crate::wire::__Wire_ for {name}{generics} {{\n    fn __arm_(&self) -> Option<String> {{\n        Some(match self {{\n{arms}        }}.to_string())\n    }}\n    fn __name_() -> String {{\n        {named}\n    }}\n    fn __enc_(&self, out: &mut Vec<u8>) {{\n        match self {{\n{enc}        }}\n    }}\n    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {{\n        match r.name()?.as_str() {{\n{dec}            _ => None,\n        }}\n    }}\n}}\n"
            ));
        }
    }

    /// [rs-free-enum] The enum of a free union's member set: a variant per
    /// member, named by the member, in the shared module. Derives and lent
    /// forms as a named union's enum; the codec as a positional union's
    /// (the member's own name, then the member), so the bytes agree.
    pub(super) fn free_enum_decl(&mut self, key: &str) -> String {
        let (Some(members), Some(variants)) = (self.s.enums.free_members(key).map(<[Ty]>::to_vec), self.s.enums.tags(key).map(<[String]>::to_vec)) else { return String::new() };
        let (mut opaque, mut no_clone) = (false, false);
        let arm_generic = self.s.enums.free_arm_generic(key);
        let mut body = String::new();
        let mut tys: Vec<String> = Vec::new();
        for (v, m) in variants.iter().zip(&members) {
            let (o, c) = self.host_limits(m, 0);
            opaque |= o;
            no_clone |= c;
            // A set generic over its arms' types (it holds borrows) names each by its parameter.
            let ty = if arm_generic { format!("A_{}", tys.len()) } else { self.ty(m) };
            body.push_str(&format!("    {v}({ty}),\n"));
            tys.push(ty);
        }
        let derives = if !opaque {
            if !arm_generic && members.iter().all(is_copy_ty) { "#[derive(Clone, Copy, Debug, PartialEq)]\n" } else { "#[derive(Clone, Debug, PartialEq)]\n" }
        } else if no_clone {
            ""
        } else {
            "#[derive(Clone)]\n"
        };
        let tps: Vec<String> = self.s.enums.free_params(key).to_vec();
        let generics = if tps.is_empty() { String::new() } else { format!("<{}>", tps.join(", ")) };
        let mut out = format!("\n{derives}pub enum {key}{generics} {{\n{body}}}\n");
        let by = if no_clone { "lent_by_ref" } else { "lent_by_clone" };
        out.push_str(&format!("crate::lent::{by}!([{}] {key}{generics});\n", tps.join(", ")));
        if self.s.needs_wire && members.iter().all(|m| self.wire_capable(m, 0)) {
            let mut enc = String::new();
            let mut dec = String::new();
            let mut arms = String::new();
            // [union-wire] A member is named by its own name: a whole union of one arm by its
            // declaration (`Count§main`), never by the payload it shares with another.
            let names: Vec<String> = members.iter().zip(&tys).map(|(m, t)| self.member_wire_name(m, t)).collect();
            for (v, n) in variants.iter().zip(&names) {
                enc.push_str(&format!("            {key}::{v}(v) => {{\n                crate::wire::__enc_name_(&{n}, out);\n                crate::wire::__Wire_::__enc_(v, out);\n            }}\n"));
                dec.push_str(&format!("        if __n_ == {n} {{\n            return Some({key}::{v}(crate::wire::__Wire_::__dec_(r)?));\n        }}\n"));
                arms.push_str(&format!("            {key}::{v}(_) => {n},\n"));
            }
            out.push_str(&format!(
                "\nimpl{g} crate::wire::__Wire_ for {key}{generics} {{\n    \
                 fn __name_() -> String {{\n        format!(\"({{}})\", [{}].join(\"|\"))\n    }}\n    \
                 fn __enc_(&self, out: &mut Vec<u8>) {{\n        match self {{\n{enc}        }}\n    }}\n    \
                 fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {{\n        \
                 let __n_ = r.name()?;\n{dec}        None\n    }}\n    \
                 fn __arm_(&self) -> Option<String> {{\n        Some(match self {{\n{arms}        }})\n    }}\n}}\n",
                names.join(", "),
                g = if tps.is_empty() { String::new() } else { format!("<{}>", tps.iter().map(|t| format!("{t}: Clone + 'static + crate::wire::__Wire_")).collect::<Vec<_>>().join(", ")) },
            ));
        }
        out
    }

    /// [union-wire] The Rust expression of a free union's member's wire name: a whole union of one
    /// arm's declaration and arguments (`"Count§main"`), any other member its type's own name.
    fn member_wire_name(&mut self, m: &Ty, t: &str) -> String {
        match salvo_core::ir::unions::member_decl(m, &self.s.ir.unions) {
            Some((key, [])) => format!("{key:?}.to_string()"),
            Some((key, args)) => {
                let args: Vec<String> = args.iter().map(|a| format!("<{} as crate::wire::__Wire_>::__name_()", self.ty(a))).collect();
                format!("format!(\"{}<{{}}>\", [{}].join(\",\"))", key.replace('{', "{{").replace('}', "}}"), args.join(", "))
            }
            None => format!("<{t} as crate::wire::__Wire_>::__name_()"),
        }
    }

    /// [union-wire] The decode of one value of Rust type `fty`, failing the decode
    /// (`return None`) when it falls outside what `allow` admits.
    pub(super) fn rs_checked_dec(&mut self, fty: &str, allow: Option<&salvo_core::abi::Allow>) -> String {
        match allow {
            None => "crate::wire::__Wire_::__dec_(r)?".to_string(),
            Some(a) => {
                let check = self.rs_allow_check(a, "&__v_", 0);
                format!("{{ let __v_: {fty} = crate::wire::__Wire_::__dec_(r)?; if !({check}) {{ return None; }} __v_ }}")
            }
        }
    }

    /// [union-wire] A boolean expression: whether the value `v` (a reference) is what `a` admits.
    pub(super) fn rs_allow_check(&mut self, a: &salvo_core::abi::Allow, v: &str, d: usize) -> String {
        use salvo_core::abi::Allow as A;
        match a {
            A::Names(names) => {
                let pats: Vec<String> = names.iter().map(|n| format!("{n:?}")).collect();
                format!("crate::wire::__Wire_::__arm_({v}).is_some_and(|__n{d}_| matches!(__n{d}_.as_str(), {}))", pats.join(" | "))
            }
            A::Lits(lits) => {
                let pats: Vec<String> = lits.iter().map(rs_type_lit).collect();
                let subject = if lits.iter().any(|l| matches!(l, salvo_syntax::ast::TypeLit::Str(_))) { format!("({v}).as_str()") } else { format!("*({v})") };
                format!("matches!({subject}, {})", pats.join(" | "))
            }
            A::List(inner) => {
                let e = format!("__e{d}_");
                format!("{v}.iter().all(|{e}| {})", self.rs_allow_check(inner, &e, d + 1))
            }
            A::Opt(inner) => {
                let o = format!("__o{d}_");
                format!("{v}.as_ref().map_or(true, |{o}| {})", self.rs_allow_check(inner, &o, d + 1))
            }
            A::Tuple(items) => {
                let parts: Vec<String> = items.iter().map(|(i, inner)| self.rs_allow_check(inner, &format!("(&({v}).{i})"), d + 1)).collect();
                format!("({})", parts.join(" && "))
            }
            A::Struct { fields, .. } => {
                let parts: Vec<String> = fields.iter().map(|(f, inner)| self.rs_allow_check(inner, &format!("(&({v}).{})", rs_ident(f)), d + 1)).collect();
                if parts.is_empty() { "true".to_string() } else { format!("({})", parts.join(" && ")) }
            }
            A::Refuse => "false".to_string(),
        }
    }

    /// [union-wire] The expression of a declaration's member name: its key,
    /// then its type parameters' names in angle brackets.
    fn wire_name_expr(&self, key: &str, tps: &[String]) -> String {
        if tps.is_empty() {
            format!("{key:?}.to_string()")
        } else {
            let names: Vec<String> = tps.iter().map(|t| format!("<{t} as crate::wire::__Wire_>::__name_()")).collect();
            format!("format!(\"{key}<{{}}>\", [{}].join(\",\"))", names.join(", "))
        }
    }

    /// [rs-wire] Whether a value of the IR type `t` has a codec, a type
    /// variable counting as one (the impl is conditional on it).
    fn wire_capable(&self, t: &Ty, depth: usize) -> bool {
        if depth > 8 {
            return true;
        }
        if let Some((key, _, _)) = self.s.enums.of_ty(t).filter(|(k, _, _)| self.s.enums.is_free(k)) {
            return self.s.enums.free_members(key).is_some_and(|ms| ms.iter().all(|m| self.wire_capable(m, depth + 1)));
        }
        if let Some((key, args, _)) = self.s.enums.of_ty(t) {
            let declared = self.s.enums.declared(self.s.ir, key).unwrap_or_default();
            if salvo_core::union_model::message_union_effect(key).is_some() {
                return declared.iter().all(|a| self.wire_capable(a, depth + 1));
            }
            let Some(u) = self.s.union_decl(key) else { return false };
            return u.type_params.len() == args.len() && args.iter().all(|a| self.wire_capable(a, depth + 1)) && declared.iter().all(|a| self.wire_capable(a, depth + 1));
        }
        match t.walk_form() {
            UnionForm::One(Ty::Var(_)) => true,
            UnionForm::One(Ty::Fn { .. }) => false,
            UnionForm::One(Ty::Qualified { quals, base }) => !quals.iter().any(|q| salvo_core::types::is_proj_name(&q.name)) && self.wire_capable(base, depth + 1),
            UnionForm::One(Ty::Tagged { payload, .. }) => self.wire_capable(payload, depth + 1),
            UnionForm::Arms(xs) | UnionForm::One(Ty::Tuple(xs)) => xs.iter().all(|a| self.wire_capable(a, depth + 1)),
            UnionForm::One(Ty::Array(e)) => self.wire_capable(e, depth + 1),
            UnionForm::One(Ty::Named { name, args, .. }) => match self.s.struct_decl(name) {
                Some(sd) => sd.has_wire_form && args.iter().all(|a| self.wire_capable(a, depth + 1)),
                None if name == "List" => args.iter().all(|a| self.wire_capable(a, depth + 1)),
                None => salvo_core::wire::wire_blocker(&self.s.env(), t).is_none(),
            },
            _ => false,
        }
    }

    fn struct_decl(&mut self, s: &StructDecl) {
        let key = self.s.key_of(&s.id, &s.name);
        let borrowing = self.s.borrowing.contains(&key);
        let mut tps: Vec<String> = s.type_params.iter().map(|t| t.name.clone()).collect();
        if self.s.erased.is_erased(&s.name) {
            tps.clear();
        }
        let tp_names = tps.clone();
        if borrowing {
            tps.insert(0, "'s_".to_string());
        }
        // [rs-slot-root] A struct whose fn fields are handed its declared
        // roots takes one hidden root they are handed.
        let bundled = self.bundled_struct(&key);
        let saved_bundle = (std::mem::take(&mut self.f.bundle_vars), self.f.bundle.take(), self.f.bundle_mut);
        if bundled {
            tps.push("__R0_".to_string());
            self.f.bundle_vars = s.type_params.iter().filter(|t| !t.effect).map(|t| t.name.clone()).collect();
            self.f.bundle = Some("__R0_".to_string());
        }
        let generics = if tps.is_empty() { String::new() } else { format!("<{}>", tps.join(", ")) };
        // [rs-lent] A type parameter a fn field takes in its lent form is
        // bounded by it; a bundled struct's fn fields take plain borrows.
        let lent_bounds = self.struct_lent_bounds(&key);
        let bound_of = |t: &str| lent_bounds.get(t).map(|m| if *m { "crate::lent::LentMut" } else { "crate::lent::Lent" });
        let bounded_tps: Vec<String> = tps.iter().map(|t| match bound_of(t) { Some(b) => format!("{t}: {b}"), None => t.clone() }).collect();
        let def_generics = if tps.is_empty() { String::new() } else { format!("<{}>", bounded_tps.join(", ")) };
        // [tag-unit-name] A payload-less tag's struct is named by its union.
        let name = salvo_backend::names::unit_tag_struct(self.s.symbols, &key).unwrap_or_else(|| rs_ident(&s.name));
        let mut opaque_fields: Vec<String> = Vec::new();
        let mut no_clone = false;
        let mut fields = String::new();
        let saved = std::mem::replace(&mut self.f.lt, if borrowing { Some("'s_".to_string()) } else { None });
        // [rs-view] A writable view is its positions: each writable field
        // the path from the view's root to its place, no borrow inside.
        let view = self.s.is_view_struct(&key);
        if view {
            if let Some(why) = self.s.view_shape_refusal(&key) {
                self.error(messages::rs_view_unsupported(why));
            }
        }
        let view_fields = if view { self.view_fields(&key) } else { Vec::new() };
        // [rs-pos-list] A field holding a list of positions would need its
        // root beside it, which a struct does not carry yet (WP-S):
        // refused rather than a struct whose lifetime nothing uses.
        if s.fields.iter().any(|f| holds_pos_list(&f.ty)) {
            self.error_at(s.span, messages::rs_pos_list_unsupported("held in a struct field"));
        }
        // [rs-proj-held] A field's root is a slot of the struct, whose
        // container type the declaration does not know: no position type.
        if s.fields.iter().any(|f| f.ty.may_own() && super::is_mut(&f.ty) && super::is_proj(&f.ty)) {
            self.error_at(s.span, messages::rs_proj_held_shape("is held in a struct field"));
        }
        for f in &s.fields {
            if let Some((_, pt)) = view_fields.iter().find(|(n, _)| *n == f.name) {
                let pt = pt.clone();
                let fty = self.path_rust(&pt);
                fields.push_str(&format!("    pub {}: {fty},\n", rs_ident(&f.name)));
                continue;
            }
            let (opaque, uncloneable) = self.host_limits(&f.ty, 0);
            no_clone |= uncloneable;
            let fty = if matches!(f.ty.strip_quals(), Ty::Fn { .. }) {
                opaque_fields.push(f.name.clone());
                self.fn_ty(&f.ty, FnPos::Stored)
            } else {
                if opaque {
                    opaque_fields.push(f.name.clone());
                }
                self.ty(&f.ty)
            };
            fields.push_str(&format!("    pub {}: {fty},\n", rs_ident(&f.name)));
        }
        // [rs-view] The type parameters a view's positions do not mention.
        if view && !tp_names.is_empty() {
            fields.push_str(&format!("    pub __of_: std::marker::PhantomData<fn() -> ({},)>,\n", tp_names.join(", ")));
        }
        // [rs-view] The path from the parameter a fn's result names to each
        // root, where some fn answers it over a field of its root.
        if view && self.s.view_root_structs.contains(&key) {
            for k in 0..self.s.view_slot_count(&key) {
                fields.push_str(&format!("    pub __root{k}_: crate::seq::Root,\n"));
            }
        }
        self.f.lt = saved;
        (self.f.bundle_vars, self.f.bundle, self.f.bundle_mut) = saved_bundle;
        let derives = if opaque_fields.is_empty() {
            "#[derive(Clone, Debug, PartialEq)]\n"
        } else if no_clone {
            ""
        } else {
            "#[derive(Clone)]\n"
        };
        // [rs-recursive-struct] A struct that reaches itself through an optional field is a record
        // behind a `Box`: the alias is the type every use names.
        let boxed = self.s.boxed_struct(&key);
        let rec = if boxed { format!("{name}Rec_") } else { name.clone() };
        self.out.push_str(&format!("\n{derives}pub struct {rec}{def_generics} {{\n{fields}}}\n"));
        if boxed {
            self.out.push_str(&format!("pub type {name}{def_generics} = Box<{rec}{generics}>;\n"));
            self.recursive_drop(&rec, &def_generics, &generics, &key, s);
        }
        // [rs-lent] Lent as a borrow of the whole; owned by `clone` unless
        // it is linear or holds something that cannot be cloned.
        let by = if s.linear || no_clone { "lent_by_ref" } else { "lent_by_clone" };
        self.out.push_str(&format!("crate::lent::{by}!([{}] {name}{generics});\n", bounded_tps.join(", ")));
        if !opaque_fields.is_empty() {
            let bounded: Vec<String> = tps.iter().map(|t| if t.starts_with('\'') || t == "__R0_" { t.clone() } else { format!("{t}: std::fmt::Debug{}", bound_of(t).map(|b| format!(" + {b}")).unwrap_or_default()) }).collect();
            let g = if tps.is_empty() { String::new() } else { format!("<{}>", bounded.join(", ")) };
            let mut body = format!("\nimpl{g} std::fmt::Debug for {rec}{generics} {{\n    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {{\n        f.debug_struct(\"{}\")\n", s.name);
            for f in &s.fields {
                if opaque_fields.contains(&f.name) {
                    let shown = if matches!(f.ty.strip_quals(), Ty::Fn { .. }) { "<fn>" } else { "<opaque>" };
                    body.push_str(&format!("            .field(\"{}\", &\"{shown}\")\n", f.name));
                } else {
                    body.push_str(&format!("            .field(\"{}\", &self.{})\n", f.name, rs_ident(&f.name)));
                }
            }
            body.push_str("            .finish()\n    }\n}\n");
            self.out.push_str(&body);
        }
        // [net-wire-format] [rs-wire] The struct's codec.
        if s.has_wire_form && !borrowing {
            let args = if tp_names.is_empty() { String::new() } else { format!("<{}>", tp_names.join(", ")) };
            let g = if tp_names.is_empty() {
                String::new()
            } else {
                format!("<{}>", tp_names.iter().map(|t| format!("{t}: Clone + 'static + crate::wire::__Wire_{}", bound_of(t).map(|b| format!(" + {b}")).unwrap_or_default())).collect::<Vec<_>>().join(", "))
            };
            let mut enc = String::new();
            let mut dec = String::new();
            for f in &s.fields {
                let n = rs_ident(&f.name);
                enc.push_str(&format!("        crate::wire::__Wire_::__enc_(&self.{n}, out);\n"));
                let fty = self.ty(&f.ty);
                let read = self.rs_checked_dec(&fty, f.allow.as_ref());
                dec.push_str(&format!("            {n}: {read},\n"));
            }
            let named = self.wire_name_expr(&key, &tp_names);
            self.out.push_str(&format!(
                "\nimpl{g} crate::wire::__Wire_ for {rec}{args} {{\n    fn __name_() -> String {{\n        {named}\n    }}\n    fn __enc_(&self, out: &mut Vec<u8>) {{\n{enc}    }}\n    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {{\n        Some(Self {{\n{dec}        }})\n    }}\n}}\n"
            ));
            // [rs-recursive-struct] The alias's codec is its record's.
            if boxed {
                self.out.push_str(&format!(
                    "\nimpl{g} crate::wire::__Wire_ for Box<{rec}{args}> {{\n    fn __name_() -> String {{\n        <{rec}{args} as crate::wire::__Wire_>::__name_()\n    }}\n    fn __enc_(&self, out: &mut Vec<u8>) {{\n        crate::wire::__Wire_::__enc_(&**self, out)\n    }}\n    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {{\n        Some(Box::new(<{rec}{args} as crate::wire::__Wire_>::__dec_(r)?))\n    }}\n}}\n"
                ));
            }
        }
    }

    /// [rs-recursive-struct] An iterative `Drop` for a boxed record: each field that holds the
    /// struct again (`next: Link?`, `left`, `right`) is taken out and its record queued, so a
    /// chain of 10^5 (or a degenerate tree) drops in a loop and not one frame per node. A cycle
    /// through two or more structs still drops recursively, one level per struct.
    fn recursive_drop(&mut self, rec: &str, def_generics: &str, generics: &str, key: &str, s: &StructDecl) {
        let own: Vec<String> = s
            .fields
            .iter()
            .filter(|f| !f.ty.is_proj() && super::option_payload(&f.ty).is_some_and(|p| matches!(p.strip_quals(), Ty::Named { name, .. } if name == key || *name == s.name)))
            .map(|f| rs_ident(&f.name))
            .collect();
        if own.is_empty() {
            return;
        }
        let name = rec.trim_end_matches("Rec_");
        let take = |v: &str| own.iter().map(|f| format!("if let Some(c) = {v}.{f}.take() {{ stack.push(c); }}")).collect::<Vec<_>>().join(" ");
        self.out.push_str(&format!(
            "\nimpl{def_generics} Drop for {rec}{generics} {{\n    fn drop(&mut self) {{\n        let mut stack: Vec<{name}{generics}> = Vec::new();\n        {}\n        while let Some(mut n) = stack.pop() {{\n            {}\n        }}\n    }}\n}}\n",
            take("self"),
            take("n")
        ));
    }

    pub fn host_limits_pub(&self, t: &Ty) -> (bool, bool) {
        self.host_limits(t, 0)
    }

    /// [rs-host-fields] (no `Debug`/`PartialEq`, no `Clone`) of a field type.
    fn host_limits(&self, t: &Ty, depth: usize) -> (bool, bool) {
        if depth > 6 {
            return (false, false);
        }
        match &*t.strip_quals().flat_view() {
            Ty::Named { name, args, .. } => {
                let (mut o, mut u) = (false, false);
                if name == "Reply" {
                    o = true;
                    u = true;
                } else if let Some(d) = self.s.symbols.intrinsic_types.get(name.as_str()).filter(|d| d.platform) {
                    let value = !d.linear && d.auto_qualifiers.iter().any(|q| q.name.name == "Mut");
                    o = !value;
                    u = d.linear;
                } else if let Some(st) = self.s.struct_decl(name) {
                    for f in &st.fields {
                        let (a, b) = self.host_limits(&f.ty, depth + 1);
                        o |= a;
                        u |= b;
                    }
                }
                for a in args {
                    let (x, y) = self.host_limits(a, depth + 1);
                    o |= x;
                    u |= y;
                }
                (o, u)
            }
            Ty::Inst { view, .. } => view.parts().iter().fold((false, false), |(o, u), a| {
                let (x, y) = self.host_limits(a, depth + 1);
                (o || x, u || y)
            }),
            Ty::Tuple(arms) => arms.iter().fold((false, false), |(o, u), a| {
                let (x, y) = self.host_limits(a, depth + 1);
                (o || x, u || y)
            }),
            Ty::Array(e) => self.host_limits(e, depth + 1),
            Ty::Fn { .. } => (true, false),
            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => (false, false),
            _ => (false, false),
        }
    }

    /// An interface member's signature, `RECV` standing for the receiver.
    /// [rs-path] The signature of a lending member, which renders as its
    /// path face only: its anchor lent, the answer a path.
    pub(super) fn member_loc_sig(&mut self, m: &salvo_core::ir::Member) -> Option<String> {
        let a = self.s.member_lend_param(m)?;
        let mut params = self.s.unalias_params(&m.params);
        params[a].mode = PassMode::Lent;
        let loc = salvo_core::ir::Member {
            name: m.name.clone(),
            emitted_name: m.emitted_name.clone(),
            type_params: Vec::new(),
            params,
            implicit_params: m.implicit_params,
            ret: Ty::none(),
            send: false,
            hands_out_places: None,
            result_check: None,
            factories: Vec::new(),
            wire_allows: Vec::new(),
            span: m.span,
        };
        let sig = self.member_sig(&loc);
        let p = self.handle_path_ty(&m.ret).map(|pt| self.path_rust(&pt)).unwrap_or_else(|| "usize".to_string());
        let position = if m.ret.strip_quals().has_none_arm() { format!("Option<{p}>") } else { p };
        Some(format!("{sig} -> {position}"))
    }

    pub(super) fn member_sig(&mut self, m: &salvo_core::ir::Member) -> String {
        let mut ps: Vec<String> = Vec::new();
        let params = self.s.unalias_params(&m.params);
        let lt = self.ret_lifetime(&params, &m.ret, &[], true);
        for p in &params {
            let borrowed = lt.as_ref().is_some_and(|(_, b)| b.contains(&p.local.0));
            self.f.lt = if borrowed { lt.as_ref().map(|(l, _)| l.clone()) } else { None };
            let t = self.param_ty(p, FnPos::DynParam);
            ps.push(format!("{}: {t}", rs_ident(&p.local.0)));
        }
        self.f.lt = lt.as_ref().map(|(l, _)| l.clone());
        let ret = self.ret_ty(&m.ret);
        self.f.lt = None;
        let lg = if lt.is_some() { "<'a_>" } else { "" };
        let ps = if ps.is_empty() { String::new() } else { format!(", {}", ps.join(", ")) };
        format!("fn {}{lg}(&RECV{ps}){ret}", member_ident(&m.emitted_name))
    }

    pub fn ret_ty(&mut self, t: &Ty) -> String {
        if t.is_none_ty() || matches!(t, Ty::Never) {
            String::new()
        } else {
            format!(" -> {}", self.ty(t))
        }
    }

    /// [rs-proj-lends] The parameters whose types name another parameter as
    /// a read-only projection's root (`h: Mut List<Str in mine>`; a writable
    /// one is a position, [rs-path]), grouped with it:
    /// each group's members share one lifetime, named by the group's first
    /// index. A handle parameter (`anchors`), one a `p.f: in q` entry ties
    /// (`holds`), and one the result's lifetime already names (`borrowed`)
    /// keep theirs, and so does its group.
    fn params_rooted_in(&self, params: &[Param], anchors: &std::collections::HashMap<usize, usize>, holds: &[(usize, usize)], borrowed: &[String]) -> Vec<Option<usize>> {
        fn proj_roots(t: &Ty, out: &mut Vec<String>) {
            match &*t.flat_view() {
                // A writable projection is a position, which borrows nothing.
                Ty::Qualified { quals, base } => {
                    let writable = quals.iter().any(|q| q.name == "Mut");
                    for q in quals.iter().filter(|q| !writable && salvo_core::types::is_proj_name(&q.name)) {
                        for r in q.links.iter().flat_map(|l| l.roots_of()) {
                            if let Ty::ValueRef { path, .. } = r {
                                out.push(salvo_syntax::roots::root_head(&path).to_string());
                            }
                        }
                    }
                    proj_roots(base, out);
                }
                Ty::Inst { view, .. } => view.parts().iter().for_each(|a| proj_roots(a, out)),
                Ty::Named { args, .. } | Ty::Tuple(args) => args.iter().for_each(|a| proj_roots(a, out)),
                Ty::Array(e) => proj_roots(e, out),
                _ => {}
            }
        }
        let mut group: Vec<usize> = (0..params.len()).collect();
        fn find(g: &mut [usize], i: usize) -> usize {
            let mut r = i;
            while g[r] != r {
                r = g[r];
            }
            g[i] = r;
            r
        }
        let mut tied = vec![false; params.len()];
        for (i, p) in params.iter().enumerate() {
            if anchors.contains_key(&i) {
                continue;
            }
            let mut roots = Vec::new();
            proj_roots(&p.ty, &mut roots);
            for head in roots {
                let Some(k) = params.iter().position(|q| q.local.0 == head).filter(|&k| k != i) else { continue };
                let (a, b) = (find(&mut group, i), find(&mut group, k));
                group[a.max(b)] = a.min(b);
                tied[i] = true;
                tied[k] = true;
            }
        }
        let keeps = |i: usize| anchors.contains_key(&i) || holds.iter().any(|(a, b)| *a == i || *b == i) || borrowed.contains(&params[i].local.0);
        let mut out: Vec<Option<usize>> = (0..params.len()).map(|i| tied[i].then(|| find(&mut group, i))).collect();
        let kept: Vec<usize> = (0..params.len()).filter(|&i| tied[i] && keeps(i)).filter_map(|i| out[i]).collect();
        for o in out.iter_mut() {
            if o.is_some_and(|g| kept.contains(&g)) {
                *o = None;
            }
        }
        out
    }

    /// The lifetime a signature names when its result borrows, and the
    /// parameters it ties: `None` when elision says it (one reference in).
    fn ret_lifetime(&self, params: &[Param], ret: &Ty, borrows: &[usize], receiver: bool) -> Option<(String, Vec<String>)> {
        if !self.s.holds_proj(ret) {
            return None;
        }
        let refs: Vec<&Param> = params
            .iter()
            .filter(|p| !is_copy_ty(&p.ty) && (p.mode != PassMode::Moved || is_proj(&p.ty) || self.s.holds_proj(&p.ty)) && !matches!(p.ty.strip_quals(), Ty::Fn { .. }))
            .collect();
        let mut names: Vec<String> = borrows.iter().filter_map(|i| params.get(*i)).map(|p| p.local.0.clone()).collect();
        proj_sources(ret, &mut names);
        names.retain(|n| refs.iter().any(|p| &p.local.0 == n));
        if names.is_empty() {
            // No source named: the first borrowed parameter.
            names = refs.iter().take(1).map(|p| p.local.0.clone()).collect();
        }
        let sources = refs.iter().map(|p| if p.mode != PassMode::Moved && !is_proj(&p.ty) && self.s.holds_proj(&p.ty) { 2 } else { 1 }).sum::<usize>();
        if !receiver && sources == 1 && params.iter().all(|p| !matches!(p.ty.strip_quals(), Ty::Fn { .. }) || p.mode == PassMode::Moved) {
            return None;
        }
        Some(("'a_".to_string(), names))
    }

    // -------------------------------------------------------- interfaces --

    fn interface_decl(&mut self, i: &InterfaceDecl) {
        let erased = self.s.erased.is_erased(&i.name);
        let tps: Vec<String> = if erased { Vec::new() } else { i.type_params.iter().map(|t| t.name.clone()).collect() };
        let g = if tps.is_empty() { String::new() } else { format!("<{}>", tps.join(", ")) };
        // [rs-lent] A member may take a type parameter's lent form; one it
        // lends mutably is `LentMut`.
        let lent_bounds = if tps.is_empty() { std::collections::BTreeMap::new() } else { self.effect_lent_bounds(i) };
        let bound = |t: &String| if lent_bounds.get(t) == Some(&true) { "crate::lent::LentMut" } else { "crate::lent::Lent" };
        // The traits are `'static` as the handle is: a member's `&mut dyn
        // FnMut(Ref<'_, T>)` needs `T` to outlive the borrow.
        let gs = if tps.is_empty() { String::new() } else { format!("<{}>", tps.iter().map(|t| format!("{t}: 'static + {}", bound(t))).collect::<Vec<_>>().join(", ")) };
        let name = rs_ident(&i.name);
        for m in &i.members {
            if !m.type_params.is_empty() {
                self.error(messages::effect_member_generics_no_dynamic_dispatch(&m.name));
            }
        }
        // [rs-path] A lending member is its path face, under its own name.
        let mut sigs: Vec<String> = Vec::new();
        for m in &i.members {
            let sig = if self.s.member_lends_mut(i, m) { self.member_loc_sig(m) } else { None };
            let sig = match sig {
                Some(s) => s,
                None => self.member_sig(m),
            };
            sigs.push(sig);
        }
        let stateless = stateless_trait_name(&i.name);
        let stateful = stateful_trait_name(&i.name);
        let mut out = format!("\npub trait {stateless}{gs}: Send + Sync {{\n");
        for s in &sigs {
            out.push_str(&format!("    {};\n", s.replace("&RECV", "&self")));
        }
        out.push_str(&format!("}}\n\npub trait {stateful}{gs}: Send {{\n"));
        for s in &sigs {
            out.push_str(&format!("    {};\n", s.replace("&RECV", "&mut self")));
        }
        out.push_str("}\n");
        // [effect-handle] [rs-handle] The handle.
        let inner = format!("__Inner_{name}_");
        out.push_str(&format!(
            "\npub struct {name}{gs} {{\n    inner: {inner}{g},\n}}\n\n\
             pub enum {inner}{gs} {{\n    Shared(std::sync::Arc<dyn {stateless}{g}>),\n    Locked(std::sync::Arc<std::sync::Mutex<dyn {stateful}{g}>>),\n}}\n\n\
             impl{gs} Clone for {name}{g} {{\n    fn clone(&self) -> Self {{\n        Self {{ inner: match &self.inner {{\n            \
             {inner}::Shared(h) => {inner}::Shared(h.clone()),\n            {inner}::Locked(h) => {inner}::Locked(h.clone()),\n        }} }}\n    }}\n}}\n\n\
             impl{gs} {name}{g} {{\n    \
             pub fn shared<__H_: {stateless}{g} + 'static>(inner: __H_) -> Self {{\n        Self {{ inner: {inner}::Shared(std::sync::Arc::new(inner)) }}\n    }}\n    \
             pub fn share_shared(inner: std::sync::Arc<dyn {stateless}{g}>) -> Self {{\n        Self {{ inner: {inner}::Shared(inner) }}\n    }}\n    \
             pub fn locked<__H_: {stateful}{g} + 'static>(inner: __H_) -> Self {{\n        Self {{ inner: {inner}::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }}\n    }}\n    \
             pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn {stateful}{g}>>) -> Self {{\n        Self {{ inner: {inner}::Locked(inner) }}\n    }}\n"
        ));
        let forwarded: Vec<(&salvo_core::ir::Member, String, String)> = i
            .members
            .iter()
            .zip(&sigs)
            .map(|(m, sig)| (m, sig.clone(), member_ident(&m.emitted_name)))
            .collect();
        for (m, sig, mname) in forwarded {
            let args: Vec<String> = m.params.iter().map(|p| rs_ident(&p.local.0)).collect();
            let a = args.join(", ");
            out.push_str(&format!(
                "    pub {} {{\n        match &self.inner {{\n            {inner}::Shared(h) => h.{mname}({a}),\n            {inner}::Locked(h) => h.lock().unwrap().{mname}({a}),\n        }}\n    }}\n",
                sig.replace("&RECV", "&self")
            ));
        }
        out.push_str("}\n");
        // [rs-lent] A handle is lent as a borrow, owned by `clone`.
        let bounded: Vec<String> = tps.iter().map(|t| format!("{t}: 'static + {}", bound(t))).collect();
        out.push_str(&format!("crate::lent::lent_by_clone!([{}] {name}{g});\n", bounded.join(", ")));
        self.out.push_str(&out);
        if i.actor {
            self.actor_interface(i);
        }
        // [rs-host-abi] A platform handler's members: the same refusal as
        // a platform fn's.
        if self.s.platform_effects.contains_key(&self.s.key_of(&i.id, &i.name)) {
            let outer: Vec<String> = i.type_params.iter().map(|t| t.name.clone()).collect();
            for m in &i.members {
                let vars: Vec<String> = outer.iter().cloned().chain(m.type_params.iter().map(|t| t.name.clone())).collect();
                if let Some(p) = m.params.iter().find(|p| self.s.concrete_proj_inside(&p.ty, &vars, false)) {
                    self.error(messages::rs_host_abi_concrete_element(&format!("`{}` (served by a platform handler)", m.name), &p.local.0));
                }
            }
        }
        self.platform_interface(i, &sigs);
        // [platform-factory] [rs-platform-factory] a platform-handled member's
        // factories: the result's and the `Reply<T>` payloads' together.
        if self.s.platform_effects.contains_key(&self.s.key_of(&i.id, &i.name)) {
            for m in &i.members {
                if !m.factories.is_empty() {
                    let sig: Vec<Ty> = m.params.iter().map(|p| p.ty.clone()).chain(std::iter::once(m.ret.clone())).collect();
                    let code = self.factory_impl(&salvo_core::abi::upper_camel(&m.name), "", true, &m.factories, None, &sig);
                    self.out.push_str(&code);
                }
            }
        }
    }

    /// [platform-type] [rs-platform-type] A platform type is the host's struct
    /// of the same name, re-exported here, with a static assertion of the
    /// contract its kind promises — so a host type that is not `Send` (or
    /// `Clone`, or `Sync`) is the host compiler's error at this line.
    fn platform_type(&mut self, t: &salvo_core::ir::PlatformTypeDecl) -> String {
        let module = self.module.path.clone();
        self.s.platform_hosts.insert(module.clone());
        let name = rs_ident(&t.name);
        let sfx = salvo_core::naming::each_suffix(self.s.program, &module, &t.name);
        // [platform-generic] A generic one is asserted at a sample argument.
        let sample = if t.type_params.is_empty() {
            name.clone()
        } else {
            format!("{name}<{}>", t.type_params.iter().map(|_| "i32").collect::<Vec<_>>().join(", "))
        };
        let mut bounds = vec!["Send", "'static", "crate::lent::LentMut"];
        if !t.linear {
            bounds.extend(["Clone", "crate::lent::Own"]);
        }
        // [platform-value-type] A value type is printed, compared and hashed
        // as part of the structs holding it.
        if !t.linear && t.canbe_mut {
            bounds.extend(["std::fmt::Debug", "PartialEq", "Eq"]);
            if !t.slots {
                bounds.push("std::hash::Hash");
            }
        }
        if t.threadsafe {
            bounds.push("Sync");
        }
        let host = host_mod_name(&module);
        let mut out = format!(
            "\n/// [platform-type] The host's `{name}`.\npub use crate::{host}::{name};\n\
             const _: fn() = || {{ fn __contract_<T: {}>() {{}} __contract_::<{sample}>(); }};\n",
            bounds.join(" + ")
        );
        // [platform-iterable] The host's loop, asserted at the sample.
        if t.iterable {
            let subst: std::collections::HashMap<String, Ty> =
                t.type_params.iter().map(|g| (g.name.clone(), Ty::named_plain("Int", Vec::new()))).collect();
            let elem = match &t.iter_elem {
                Some(e) => {
                    let e = subst_ty(e, &subst);
                    self.ty(&e)
                }
                None => "()".to_string(),
            };
            out.push_str(&format!(
                "const _: fn() = || {{ fn __each_(x: &{sample}) -> impl Iterator<Item = {elem}> + '_ \
                 {{ crate::{host}::each{sfx}(x).map(|e| e.clone()) }} let _ = __each_; }};\n"
            ));
            if !t.type_params.is_empty() {
                out.push_str(&format!(
                    "const _: fn() = || {{ fn __each_ref_(x: &{sample}) -> impl Iterator<Item = &{elem}> + '_ \
                     {{ crate::{host}::each{sfx}(x) }} fn __each_mut_(x: &mut {sample}) -> impl Iterator<Item = &mut {elem}> + '_ \
                     {{ crate::{host}::each{sfx}_mut(x) }} fn __into_each_(x: {sample}) -> impl Iterator<Item = {elem}> \
                     {{ crate::{host}::into_each{sfx}(x) }} let _ = (__each_ref_, __each_mut_, __into_each_); }};\n"
                ));
            }
        }
        out
    }

    /// [platform-factory] [rs-platform-factory] `impl Target { pub fn arm(value) -> Ret }`,
    /// one per arm; `ret` empty means each set's own union type, `declare`
    /// declares the unit struct the factories hang off.
    fn factory_impl(&mut self, target: &str, ret: &str, declare: bool, sets: &[salvo_core::abi::Factories], enum_key: Option<&str>, sig: &[Ty]) -> String {
        let mut out = String::from("\n/// Factories for the host: one per arm of the union [platform-factory].\n");
        if declare {
            let taken = self.module.decls.iter().any(|d| match d {
                Decl::Struct(s) => rs_ident(&s.name) == target,
                Decl::Interface(i) => rs_ident(&i.name) == target,
                Decl::Union(u) => rs_ident(&u.name) == target,
                Decl::PlatformType(t) => rs_ident(&t.name) == target,
                _ => false,
            });
            if taken {
                self.error(messages::rs_platform_factory_named_like_type(&target));
                return String::new();
            }
            out.push_str(&format!("pub struct {target};\n\n"));
        }
        out.push_str(&format!("impl {target} {{\n"));
        let mut seen: Vec<String> = Vec::new();
        for set in sets {
            // [rs-union-enum] A signature's union that is an enum (named in
            // the signature's IR types, of the set's arms) is built and
            // returned as that enum.
            let sig_enum = if enum_key.is_none() { self.factory_enum(set, sig) } else { None };
            let ret = match (&sig_enum, ret.is_empty()) {
                (Some(t), true) => self.ty(t),
                (None, true) => self.ty(&set.union),
                (_, false) => ret.to_string(),
            };
            for name in &set.dropped {
                out.push_str(&format!("    // no `{}`: two arms would share the name; build them through the enum's variants\n", rs_ident(name)));
            }
            for f in &set.arms {
                if seen.contains(&f.name) {
                    continue;
                }
                seen.push(f.name.clone());
                // An enum's arm takes its payload as the instance's view spells it.
                let arm_ty = sig_enum.as_ref().and_then(|t| self.s.enums.of_ty(t)).and_then(|(_, _, view)| view.value_arms().get(f.arm).map(|a| (*a).clone()));
                // [rs-union-recursive] A recursive enum's arm takes its declared payload, whose
                // self-references name the enum (a checker type would spell them out).
                let recursive_decl = enum_key.and_then(|k| {
                    self.s.ir.unions.unions.iter().find(|u| u.key == k && u.recursive && u.params.is_empty())?;
                    self.s.enums.declared(self.s.ir, k).and_then(|d| d.get(f.arm)).cloned()
                });
                let param = match (&arm_ty, &recursive_decl) {
                    (Some(a), _) => self.ty(a),
                    (None, Some(d)) => self.ty(d),
                    (None, None) => self.ty(&f.param),
                };
                // [rs-union-enum] An enum's factory builds its variant.
                let path = match (enum_key, &sig_enum) {
                    (Some(k), _) => match self.s.enums.tags(k).and_then(|t| t.get(f.arm)).cloned() {
                        Some(tag) => format!("{}::{}", self.type_path(k), rs_ident(&tag)),
                        None => {
                            self.error(messages::rs_ir_unsupported_node(&format!("a factory of `{target}` for arm {} its enum does not have", f.arm)));
                            continue;
                        }
                    },
                    (None, Some(t)) => self.arm_path_raw(t, set.arity, f.arm),
                    (None, None) => self.s.positional_union(set.arity, f.arm),
                };
                // [rs-union-recursive] A boxed arm is built boxed.
                let boxed = enum_key.is_some_and(|k| self.s.enums.boxed_key(k, f.arm)) || sig_enum.as_ref().is_some_and(|t| self.s.enums.boxed(t, f.arm));
                // [rs-trace-hidden-field] A factory's `Err` is one written by hand: no trace.
                let traced = enum_key.is_some_and(|k| k == salvo_syntax::known::RESULT_TYPE && self.s.enums.tags(k).and_then(|t| t.get(f.arm)).is_some_and(|t| t == "Err"))
                    || (enum_key.is_none() && sig_enum.as_ref().is_some_and(|t| self.traced_arm(t, f.arm)));
                let trace = if traced { ", crate::trace::Trace::none()" } else { "" };
                let mut build = if boxed { format!("{path}(Box::new(value){trace})") } else { format!("{path}(value{trace})") };
                if set.nullable {
                    build = format!("Some({build})");
                }
                let checks = match &f.check {
                    Some(check) => {
                        let what = format!("`{target}::{}`'s argument", rs_ident(&f.name));
                        let body = self.boundary_check(check, "__c_", &what, 3);
                        format!("        {{\n            let __c_ = &value;\n{body}        }}\n")
                    }
                    None => String::new(),
                };
                out.push_str(&format!("    pub fn {}(value: {param}) -> {ret} {{\n{checks}        {build}\n    }}\n", rs_ident(&f.name)));
            }
        }
        out.push_str("}\n");
        out
    }

    /// [rs-union-enum] The enum instance among `sig` (a signature's IR types,
    /// `Reply<T>` payloads included) whose value arms are the factory set's,
    /// with its `None` as the set's.
    fn factory_enum(&self, set: &salvo_core::abi::Factories, sig: &[Ty]) -> Option<Ty> {
        fn walk(t: &Ty, out: &mut Vec<Ty>) {
            match &*t.strip_quals().flat_view() {
                inst @ Ty::Inst { key, .. } if key != salvo_core::types::ANON_SET_KEY => out.push(inst.clone()),
                Ty::Named { args, .. } => args.iter().for_each(|a| walk(a, out)),
                Ty::Tuple(xs) => xs.iter().for_each(|a| walk(a, out)),
                _ => {}
            }
        }
        let mut found = Vec::new();
        sig.iter().for_each(|t| walk(t, &mut found));
        found.into_iter().find(|t| {
            self.s.enums.of_ty(t).is_some_and(|(_, _, view)| view.has_none_arm() == set.nullable && view.value_arms().len() == set.arity && salvo_core::types::same_repr(&salvo_core::ir::build::erase_positional(&set.union), &view.view_ty()))
        })
    }

    /// [platform-abi] [rs-platform-handler] The host-facing traits and the
    /// `__Platform_E<T>` adapter of an effect some platform handler implements.
    fn platform_interface(&mut self, i: &InterfaceDecl, sigs: &[String]) {
        let Some(how) = self.s.platform_effects.get(&self.s.key_of(&i.id, &i.name)).cloned() else { return };
        let name = rs_ident(&i.name);
        let adapter = platform_adapter_name(&name);
        let mut out = format!("\n/// The adapter a `use` of a platform handler of `{}` constructs [platform-abi].\npub struct {adapter}<T>(pub T);\ncrate::lent::lent_by_ref!([T] {adapter}<T>);\n", i.name);
        let checking = !self.s.abi;
        let mut bodies: Vec<String> = Vec::new();
        for m in &i.members {
            let mut args: Vec<String> = Vec::new();
            for p in &m.params {
                let pname = rs_ident(&p.local.0);
                let payload = match p.ty.strip_quals() {
                    Ty::Named { name, args, .. } if name == "Reply" && args.len() == 1 => Some(args[0].clone()),
                    Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => None,
                    _ => None,
                };
                match (p.check.clone().filter(|_| checking), payload) {
                    (Some(plan), Some(payload)) => {
                        let ty = self.ty(&payload);
                        let what = format!("what the host sent on `{}.{}`", i.name, m.name);
                        let body = self.boundary_check(&plan, "__c_", &what, 4);
                        args.push(format!(
                            "{pname}.checked(std::sync::Arc::new(|__any_: &dyn std::any::Any| {{\n            if let Some(__c_) = __any_.downcast_ref::<{ty}>() {{\n{body}            }}\n        }}))"
                        ));
                    }
                    _ => args.push(pname),
                }
            }
            let call = format!("self.0.{}({})", member_ident(&m.emitted_name), args.join(", "));
            bodies.push(match m.result_check.clone().filter(|_| checking) {
                Some(plan) => {
                    let what = format!("`{}.{}`'s result", i.name, m.name);
                    let checks = self.boundary_check(&plan, "__c_", &what, 3);
                    format!("let __r_ = {call};\n        {{\n            let __c_ = &__r_;\n{checks}        }}\n        __r_")
                }
                None => call,
            });
        }
        let faces = [
            (how.serialized, platform_trait_name(&name, false), stateful_trait_name(&i.name), "&mut self", "Send"),
            (how.threadsafe, platform_trait_name(&name, true), stateless_trait_name(&i.name), "&self", "Send + Sync"),
        ];
        for (wanted, host_trait, own_trait, recv, bounds) in faces {
            if !wanted {
                continue;
            }
            out.push_str(&format!(
                "\n/// What a `{}platform handler` of `{}` implements [platform-abi].\npub trait {host_trait}: {bounds} {{\n",
                if recv == "&self" { "threadsafe " } else { "" },
                i.name
            ));
            for (m, sig) in i.members.iter().zip(sigs) {
                let s = sig.replace("&RECV", recv);
                // [platform-never] The host's member answering `Never` is `-> !`.
                let s = if matches!(m.ret, Ty::Never) { format!("{s} -> !") } else { s };
                out.push_str(&format!("    {s};\n"));
            }
            out.push_str(&format!("}}\n\nimpl<T: {host_trait}> {own_trait} for {adapter}<T> {{\n"));
            for (sig, body) in sigs.iter().zip(&bodies) {
                out.push_str(&format!("    {} {{\n        {body}\n    }}\n", sig.replace("&RECV", recv)));
            }
            out.push_str("}\n");
        }
        self.out.push_str(&out);
    }

    // ------------------------------------------------------------- impls --

    fn impl_decl(&mut self, h: &ImplDecl) {
        if h.intrinsic {
            self.error(messages::rs_intrinsic_handler_no_lowering(&h.name));
            return;
        }
        if h.platform {
            // [platform-handler] the host's struct behind the effect's adapter.
            let Some(Ty::Named { name: face, .. }) = h.faces.first().map(|f| f.strip_quals().clone()) else { return };
            if !self.s.abi && salvo_core::host_file(&self.s.program.companions, &self.module.path).is_none() {
                return;
            }
            self.s.platform_hosts.insert(self.module.path.clone());
            let host = format!("crate::{}::{}", host_mod_name(&self.module.path), rs_ident(&h.name));
            let alias = platform_adapter_name(&rs_ident(&h.name));
            let adapter = format!("{}{}", self.type_prefix(&face), platform_adapter_name(&rs_ident(salvo_core::typekey::plain(&face))));
            let mut ps = Vec::new();
            for p in &h.ctor_params {
                let t = self.ty(&p.ty);
                ps.push(format!("{}: {t}", rs_ident(&p.local.0)));
            }
            let args: Vec<String> = h.ctor_params.iter().map(|p| rs_ident(&p.local.0)).collect();
            self.out.push_str(&format!(
                "\npub type {alias} = {adapter}<{host}>;\n\nimpl {alias} {{\n    pub fn new({}) -> Self {{\n        {adapter}({host}::new({}))\n    }}\n}}\n",
                ps.join(", "),
                args.join(", ")
            ));
            return;
        }
        let actor_faces = self.actor_faces(h);
        let is_actor = !actor_faces.is_empty();
        if is_actor && actor_faces.len() != h.faces.len() {
            self.error(messages::rs_mixed_unrendered(&h.name));
            return;
        }
        // [actor-mixed-handler] [rs-mixed] The servant is an actor of its send
        // members; the faces are worn by the façade.
        let mixed = self.is_mixed(h);
        let is_actor = is_actor || mixed;
        let name = rs_ident(&h.name);
        let tps: Vec<String> = if self.s.erased.is_erased(&h.name) { Vec::new() } else { h.type_params.iter().map(|t| t.name.clone()).collect() };
        let g_args = if tps.is_empty() { String::new() } else { format!("<{}>", tps.join(", ")) };
        let mut fields: Vec<(String, String)> = Vec::new();
        // [rs-lent] A constructor fn parameter lending a variable mutably
        // (`(x: Mut T) -> None`, `Mut<'_, T>`) bounds it `LentMut`.
        let saved_lm = std::mem::take(&mut self.f.lent_mut_vars);
        let mut ctor: Vec<String> = Vec::new();
        let mut inits: Vec<String> = Vec::new();
        for p in &h.ctor_params {
            let n = rs_ident(&p.local.0);
            if matches!(p.ty.strip_quals(), Ty::Fn { .. }) {
                let t = self.fn_ty(&p.ty, FnPos::Owned);
                let dynt = t.trim_start_matches("impl ").trim_end_matches(" + 'static").to_string();
                fields.push((n.clone(), format!("std::boxed::Box<dyn {dynt}>")));
                ctor.push(format!("{n}: {t}"));
                inits.push(format!("{n}: std::boxed::Box::new({n})"));
            } else {
                let t = self.ty(&p.ty);
                fields.push((n.clone(), t.clone()));
                ctor.push(format!("{n}: {t}"));
                inits.push(n);
            }
        }
        // So does a dependency on (`[Poke<X>]`) or a face of (`for
        // Poke<X>`) an effect whose member lends its variable mutably.
        for (i, d) in h.deps.iter().enumerate() {
            let t = self.ty(d);
            fields.push((format!("__dep{i}_"), t.clone()));
            ctor.push(format!("__dep{i}_: {t}"));
            inits.push(format!("__dep{i}_"));
        }
        for face in &h.faces {
            if let Ty::Named { name: fname, args, .. } = face.strip_quals() {
                self.mark_effect_lent_mut(fname, args);
            }
        }
        let lent_mut = std::mem::replace(&mut self.f.lent_mut_vars, saved_lm);
        let bound_of = |t: &String| format!("{t}: crate::lent::Own{} + Send + Sync + 'static", if lent_mut.contains(t) { " + crate::lent::LentMut" } else { "" });
        let g_bounded = if tps.is_empty() { String::new() } else { format!("<{}>", tps.iter().map(bound_of).collect::<Vec<_>>().join(", ")) };
        // State initializers see the constructor parameters as locals.
        self.f = super::body::FnState::default();
        for p in &h.ctor_params {
            self.f.kinds.insert(p.local.0.clone(), super::body::Kind::Owned);
        }
        let mut state_inits = Vec::new();
        for f in &h.state {
            let t = self.ty(&f.ty);
            fields.push((rs_ident(&f.name), t));
            let init = match &f.default {
                Some(e) => self.value(e, 3),
                None => "Default::default()".to_string(),
            };
            state_inits.push(format!("{}: {init}", rs_ident(&f.name)));
        }
        let mut actor_inits = Vec::new();
        if is_actor {
            let (fs, is) = self.actor_fields(h, &actor_faces);
            fields.extend(fs);
            actor_inits = is;
        }
        let all: String = fields.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>().join(" ");
        let phantom: Vec<&String> = tps.iter().filter(|t| !mentions_word(&all, t)).collect();
        let shareable = !is_actor && h.state.is_empty() && !h.ctor_params.iter().any(|p| matches!(p.ty.strip_quals(), Ty::Fn { .. }));
        let mut out = format!("\n{}pub struct {name}{g_bounded} {{\n", if shareable { "#[derive(Clone)]\n" } else { "" });
        for (n, t) in &fields {
            out.push_str(&format!("    {n}: {t},\n"));
        }
        for t in &phantom {
            out.push_str(&format!("    __phantom_{t}_: std::marker::PhantomData<{t}>,\n"));
        }
        out.push_str("}\n");
        // [rs-lent] A handler value is lent as a borrow; one without state
        // is owned by `clone`.
        let bounds: Vec<String> = tps.iter().map(bound_of).collect();
        out.push_str(&format!("crate::lent::{}!([{}] {name}{g_args});\n", if shareable { "lent_by_clone" } else { "lent_by_ref" }, bounds.join(", ")));
        // The constructor: the parameters bound first, so state initializers
        // can read them.
        let mut new_body = String::new();
        let ctor_names: Vec<String> = h.ctor_params.iter().map(|p| rs_ident(&p.local.0)).collect();
        let mut field_inits: Vec<String> = Vec::new();
        for (i, init) in inits.iter().enumerate() {
            if i < ctor_names.len() && !h.state.is_empty() && !init.contains("Box::new") {
                field_inits.push(format!("{0}: {0}.clone()", ctor_names[i]));
            } else {
                field_inits.push(init.clone());
            }
        }
        field_inits.extend(state_inits);
        field_inits.extend(actor_inits);
        for t in &phantom {
            field_inits.push(format!("__phantom_{t}_: std::marker::PhantomData"));
        }
        let built = format!("Self {{\n            {}\n        }}", field_inits.join(",\n            "));
        // [handler-init] run once, right after construction.
        let mut init_fn = String::new();
        if let Some(init) = &h.init {
            // An actor's `init` is its first message [handler-init].
            if is_actor {
                new_body.push_str(&format!("        {built}\n"));
            } else {
                new_body.push_str(&format!("        let mut __s_ = {built};\n        __s_.init();\n        __s_\n"));
            }
            self.f = super::body::FnState::default();
            self.f.current_impl = Some(self.s.key_of(&h.id, &h.name));
            self.f.generics = h.type_params.iter().map(|t| t.name.clone()).collect();
            for p in &h.ctor_params {
                self.f.kinds.insert(p.local.0.clone(), super::body::Kind::SelfField);
                // [rs-lent] A fn field is called in the forms its type takes.
                if matches!(self.s.unalias(&p.ty).strip_quals(), Ty::Fn { .. }) {
                    self.f.tys.insert(p.local.0.clone(), p.ty.clone());
                }
            }
            for (i, _) in h.deps.iter().enumerate() {
                self.f.kinds.insert(format!("__dep{i}_"), super::body::Kind::SelfField);
            }
            for s in &h.state {
                self.f.kinds.insert(s.name.clone(), super::body::Kind::SelfField);
            }
            self.f.ret = Some(Ty::none());
            self.begin_writes(init);
            let body = match &init.body {
                Some(b) => self.fn_body(b, 2),
                None => String::new(),
            };
            init_fn = format!("    fn init(&mut self) {{\n{body}    }}\n");
        } else {
            new_body.push_str(&format!("        {built}\n"));
        }
        // [actor-private-send] Private send members are inherent methods.
        let mut privs = String::new();
        for m in Self::private_sends(h, &actor_faces) {
            self.f = super::body::FnState::default();
            self.f.current_impl = Some(self.s.key_of(&h.id, &h.name));
            self.f.generics = h.type_params.iter().map(|t| t.name.clone()).collect();
            self.f.own_slots = self.s.slotted.own_slots(&m.id);
            for p in &h.ctor_params {
                self.f.kinds.insert(p.local.0.clone(), super::body::Kind::SelfField);
                // [rs-lent] A fn field is called in the forms its type takes.
                if matches!(self.s.unalias(&p.ty).strip_quals(), Ty::Fn { .. }) {
                    self.f.tys.insert(p.local.0.clone(), p.ty.clone());
                }
            }
            for (i, _) in h.deps.iter().enumerate() {
                self.f.kinds.insert(format!("__dep{i}_"), super::body::Kind::SelfField);
            }
            for s in &h.state {
                self.f.kinds.insert(s.name.clone(), super::body::Kind::SelfField);
            }
            let mut ps = Vec::new();
            for p in m.params.iter().skip(m.effect_params) {
                // A message's payload is owned.
                let p = &Param { mode: PassMode::Moved, ..p.clone() };
                self.f.bind_param(&p.local.0, p);
                let t = self.param_ty(p, FnPos::DynParam);
                // A consumed `Mut` payload is written in place.
                let m = if is_mut(&p.ty) && !is_copy_ty(&p.ty) { "mut " } else { "" };
                ps.push(format!(", {m}{}: {t}", rs_ident(&p.local.0)));
            }
            self.f.ret = Some(m.ret.clone());
            self.f.sig_roots |= !m.ret.roots_of().is_empty();
            self.begin_writes(m);
            let body = match &m.body {
                Some(b) => self.fn_body(b, 2),
                None => String::new(),
            };
            privs.push_str(&format!("    fn {}(&mut self{}) {{\n{body}    }}\n", rs_ident(&m.name), ps.join("")));
        }
        out.push_str(&format!("\nimpl{g_bounded} {name}{g_args} {{\n    pub fn new({}) -> Self {{\n{new_body}    }}\n{init_fn}{privs}}}\n", ctor.join(", ")));
        let stateful = h.stateful;
        for face in &h.faces {
            if mixed {
                break;
            }
            let Ty::Named { name: fname, args, .. } = face.strip_quals() else { continue };
            let Some(iface) = self.s.interface(fname) else {
                self.error(messages::rs_ir_face_not_found(&h.name, &fname));
                continue;
            };
            let prefix = self.type_prefix(fname);
            let tr = if stateful { stateful_trait_name(&iface.name) } else { stateless_trait_name(&iface.name) };
            let ta: Vec<String> = if self.s.erased.is_erased(&iface.name) { Vec::new() } else { args.iter().map(|a| self.ty(a)).collect() };
            let ta = if ta.is_empty() { String::new() } else { format!("<{}>", ta.join(", ")) };
            out.push_str(&format!("\nimpl{g_bounded} {prefix}{tr}{ta} for {name}{g_args} {{\n"));
            for m in &iface.members {
                // [effect-member-overload] the body whose parameters match.
                let subst: std::collections::HashMap<String, Ty> = iface.type_params.iter().map(|t| t.name.clone()).zip(args.iter().cloned()).collect();
                // [rs-handler-faces] A method in an effect's namespace serves that effect's member only.
                let cands: Vec<&FnDecl> = h.members.iter().filter(|f| salvo_core::handler_method_serves(&f.name, &iface.name, &m.name) && self.member_matches(f, m)).collect();
                let pick = if cands.len() > 1 {
                    cands.iter().copied().find(|f| {
                        let own: Vec<&Param> = f.params.iter().skip(f.effect_params).collect();
                        own.iter().zip(&m.params).all(|(a, b)| super::body::strip_all_pub(&a.ty) == super::body::strip_all_pub(&subst_ty(&b.ty, &subst)))
                    })
                } else {
                    cands.first().copied()
                };
                let Some(body) = pick else {
                    self.error(messages::rs_ir_handler_no_member(&h.name, &m.name));
                    continue;
                };
                let code = self.member_fn(h, body, m, stateful, args, iface);
                out.push_str(&code);
            }
            out.push_str("}\n");
        }
        if is_actor {
            out.push_str(&self.actor_body(h, &actor_faces));
        }
        if mixed {
            out.push_str(&self.facade(h));
        }
        self.out.push_str(&out);
    }

    /// [actor-mixed-handler] [rs-mixed] `__Fac_H`: the servant's addr and the
    /// constructor parameters, wearing every face with the sync members.
    fn facade(&mut self, h: &ImplDecl) -> String {
        let hn = rs_ident(&h.name);
        let fac = format!("__Fac_{hn}_");
        let mut out = format!("\n#[derive(Clone)]\npub struct {fac} {{\n    pub __addr_: usize,\n");
        for p in &h.ctor_params {
            let t = self.ty(&p.ty);
            out.push_str(&format!("    pub {}: {t},\n", rs_ident(&p.local.0)));
        }
        out.push_str("}\n");
        for face in &h.faces {
            let Ty::Named { name: fname, args, .. } = face.strip_quals() else { continue };
            let Some(iface) = self.s.interface(fname) else { continue };
            let prefix = self.type_prefix(fname);
            let tr = stateless_trait_name(&iface.name);
            let ta: Vec<String> = if self.s.erased.is_erased(&iface.name) { Vec::new() } else { args.iter().map(|a| self.ty(a)).collect() };
            let ta = if ta.is_empty() { String::new() } else { format!("<{}>", ta.join(", ")) };
            out.push_str(&format!("\nimpl {prefix}{tr}{ta} for {fac} {{\n"));
            for m in &iface.members {
                let Some(body) = h.members.iter().find(|f| salvo_core::handler_method_serves(&f.name, &iface.name, &m.name) && !f.send && self.member_matches(f, m)) else { continue };
                self.f.in_facade = true;
                let code = self.member_fn(h, body, m, false, args, iface);
                out.push_str(&code);
            }
            out.push_str("}\n");
        }
        out
    }

    fn member_matches(&self, f: &FnDecl, m: &salvo_core::ir::Member) -> bool {
        let declared = f.params.len() - f.effect_params;
        declared == m.params.len() || f.params.len() == m.params.len()
    }

    /// The module prefix of a type key.
    pub fn type_prefix(&self, key: &str) -> String {
        match self.s.symbols.key_modules.get(key) {
            Some(m) => self.s.prefix(m),
            None => String::new(),
        }
    }

    /// A handler member implementing an interface member: the trait's
    /// signature (substituted with the face's arguments), the body's code.
    fn member_fn(&mut self, h: &ImplDecl, f: &FnDecl, m: &salvo_core::ir::Member, stateful: bool, face_args: &[Ty], iface: &InterfaceDecl) -> String {
        // [rs-path] A lending member answers only where its result is.
        let loc = self.s.member_lends_mut(iface, m);
        self.member_fn_mode(h, f, m, stateful, face_args, iface, loc)
    }

    fn member_fn_mode(&mut self, h: &ImplDecl, f: &FnDecl, m: &salvo_core::ir::Member, stateful: bool, face_args: &[Ty], iface: &InterfaceDecl, loc: bool) -> String {
        let subst: std::collections::HashMap<String, Ty> = iface.type_params.iter().map(|t| t.name.clone()).zip(face_args.iter().cloned()).collect();
        let sig_member = salvo_core::ir::Member {
            params: m.params.clone(),
            implicit_params: m.implicit_params,
            ret: m.ret.clone(),
            name: m.name.clone(),
            emitted_name: m.emitted_name.clone(),
            type_params: Vec::new(),
            send: m.send,
            hands_out_places: m.hands_out_places,
            result_check: None,
            factories: Vec::new(),
            wire_allows: Vec::new(),
            span: m.span,
        };
        self.f.render_subst = subst.clone();
        let anchor = if loc { self.s.member_lend_param(m) } else { None };
        let sig = if loc {
            self.member_loc_sig(&sig_member).unwrap_or_default()
        } else {
            self.member_sig(&sig_member)
        }
        .replace("&RECV", if stateful { "&mut self" } else { "&self" });
        let facade = self.f.in_facade;
        self.f = super::body::FnState::default();
        self.f.in_facade = facade;
        self.f.render_subst = subst.clone();
        self.f.current_impl = Some(self.s.key_of(&h.id, &h.name));
        self.f.generics = h.type_params.iter().chain(&f.type_params).map(|t| t.name.clone()).collect();
        self.f.fn_generics = f.type_params.iter().map(|t| t.name.clone()).collect();
        self.f.own_proj = self.s.slotted_vars(f).into_iter().map(str::to_string).collect();
        self.f.own_slots = self.s.slotted.own_slots(&f.id);
        for p in &h.ctor_params {
            self.f.kinds.insert(p.local.0.clone(), super::body::Kind::SelfField);
            // [rs-lent] A fn field is called in the forms its type takes.
            if matches!(self.s.unalias(&p.ty).strip_quals(), Ty::Fn { .. }) {
                self.f.tys.insert(p.local.0.clone(), p.ty.clone());
            }
        }
        for (i, _) in h.deps.iter().enumerate() {
            self.f.kinds.insert(format!("__dep{i}_"), super::body::Kind::SelfField);
        }
        for s in &h.state {
            self.f.kinds.insert(s.name.clone(), super::body::Kind::SelfField);
        }
        // The body's own parameters, under the trait's spelling.
        let own: Vec<&Param> = f.params.iter().skip(f.effect_params).collect();
        let mut tparams = self.s.unalias_params(&sig_member.params);
        if let Some(a) = anchor {
            // [rs-loc] The locator reads its anchor.
            tparams[a].mode = PassMode::Lent;
        }
        let mut owned: std::collections::HashSet<String> = std::collections::HashSet::new();
        for (p, tp) in own.iter().zip(&tparams) {
            let lent_mut = super::is_mut(&tp.ty) || (super::lent::holds_lent(&tp.ty) && super::param_lends_mut(tp));
            if self.f.bind_param(&p.local.0, tp) == super::body::Kind::Owned && lent_mut && !is_copy_ty(&tp.ty) {
                owned.insert(p.local.0.clone());
            }
        }
        if let Some(a) = anchor {
            if let Some(p) = own.get(a) {
                self.f.loc = Some((p.local.0.clone(), sig_member.ret.strip_quals().has_none_arm()));
                self.f.loc_pt = self.handle_path_ty(&sig_member.ret);
            }
        }
        self.f.ret = Some(sig_member.ret.clone());
        self.f.sig_roots |= !sig_member.ret.roots_of().is_empty();
        self.f.ret_lt = self.s.holds_proj(&sig_member.ret);
        self.begin_writes(f);
        let body = match &f.body {
            Some(b) => self.fn_body(b, 2),
            None => String::new(),
        };
        // A body parameter named differently from the trait's is rebound,
        // and a consumed `Mut` one is rebound `mut`: the trait's signature
        // binds it immutably, and the body writes it in place.
        let mut rebind = String::new();
        for (p, tp) in own.iter().zip(&sig_member.params) {
            let m = if owned.contains(&p.local.0) { "mut " } else { "" };
            if p.local.0 != tp.local.0 || !m.is_empty() {
                rebind.push_str(&format!("        let {m}{} = {};\n", rs_ident(&p.local.0), rs_ident(&tp.local.0)));
            }
        }
        format!("    {sig} {{\n{rebind}{body}    }}\n")
    }

    // --------------------------------------------------------------- fns --

    /// A fn declaration; `recv` is a member's receiver.
    pub fn fn_decl(&mut self, f: &FnDecl, recv: Option<&str>, indent: usize) -> String {
        // [rs-path] A locator renders as its path, under its own name: there is
        // no `&mut`-answering face beside it.
        if self.s.is_locator(f) && f.kind != FnKind::Intrinsic && (f.body.is_some() || f.kind == FnKind::Platform) {
            return self.fn_decl_mode(f, recv, indent, true);
        }
        self.fn_decl_mode(f, recv, indent, false)
    }

    fn fn_decl_mode(&mut self, f: &FnDecl, recv: Option<&str>, indent: usize, loc: bool) -> String {
        if f.kind == FnKind::Intrinsic {
            return String::new();
        }
        let pad = "    ".repeat(indent);
        self.f = super::body::FnState::default();
        self.f.fn_id = Some(f.id.clone());
        if let Some(b) = &f.body {
            self.f.pos_walks = self.positioned_walks(b);
            self.f.named = Some(super::body::named_locals(b));
        }
        self.f.spared = self.s.ir.decision.spared_locals.get(&f.id).cloned().unwrap_or_default();
        if !self.f.spared.is_empty() {
            self.f.binds = f.fate.binds.clone();
            if let Some(b) = &f.body {
                self.f.need_positions = super::body::need_positions(b, &self.f.spared, &self.f.binds);
            }
        }
        // [rs-fn-field] A fn whose result holds its callbacks takes them owned.
        let stores = self.stores_callbacks(f);
        let erased_fn = self.s.ast_fn(&f.id).is_some_and(|af| {
            let fi = self.s.file_of(&f.id).unwrap_or(0);
            self.s.erased.fns.contains(&(fi, af.name.span))
        });
        let mut tps = if erased_fn { Vec::new() } else { self.generics(&f.type_params) };
        // [rs-host-abi] A platform fn's type parameters are bound as a Salvo
        // fn's are (the host may clone a `T` it answers; a `canbe linear`
        // one it may only move), but for std's runtime's, whose values it
        // holds across threads (an erased payload, a `Slot<T>`'s element):
        // `Send + 'static`.
        if f.kind == FnKind::Platform && !erased_fn {
            for (t, tp) in tps.iter_mut().zip(&f.type_params) {
                if self.s.host_static(f, &tp.name) {
                    *t = format!("{}: Send + 'static", tp.name);
                }
            }
        }
        // [rs-fn-field-send] A closure kept past the call captures values of
        // these parameters' types.
        if let Some(send) = self.s.send_bounds.get(&f.id) {
            for (t, tp) in tps.iter_mut().zip(&f.type_params) {
                if send.contains(&tp.name) {
                    let sep = if t.contains(':') { " +" } else { ":" };
                    t.push_str(&format!("{sep} Send + Sync + 'static"));
                }
            }
        }
        self.f.generics = f.type_params.iter().map(|t| t.name.clone()).collect();
        self.f.fn_generics = self.f.generics.clone();
        self.f.own_proj = self.s.slotted_vars(f).into_iter().map(str::to_string).collect();
        self.f.own_slots = self.s.slotted.own_slots(&f.id);
        self.f.effect_vars = f.type_params.iter().filter(|t| t.effect).map(|t| t.name.clone()).collect();
        // [rs-root-bundle] A bundled fn's callbacks take its bundle.
        let roots = if recv.is_none() && !loc { self.hidden_roots(f) } else { Vec::new() };
        if let Some((first, rest)) = roots.split_first() {
            self.f.bundle_vars = first.vars.clone();
            self.f.bundle = Some(first.ty.clone());
            self.f.bundle_mut = first.mutable;
            self.f.bundle_val = first.val.clone();
            self.f.extra_roots = rest.to_vec();
        }
        // [rs-path] A handle into a container that is a type parameter is a
        // path type parameter of its own, resolved through `Proj`.
        for (k, (c, e)) in Self::generic_path_pairs(f).into_iter().enumerate() {
            let name = format!("__P{k}_");
            let (ct, et) = (self.ty(&salvo_core::ir::build::refs::storage(&c)), self.ty(&e));
            tps.push(format!("{name}: crate::seq::Path<{ct}, {et}>"));
            self.f.gen_paths.push((super::paths::path_key(&c, &e), name));
        }
        self.f.plain_vars = self.s.plain_proj_vars(&f.type_params, &f.params, &f.borrows);
        self.f.held_vars = f.type_params.iter().map(|t| t.name.clone()).filter(|v| !self.f.plain_vars.contains(v)).collect();
        let anchor = if loc { self.s.lend_param(f) } else { None };
        // [rs-canbe-proj] A root alongside is one more borrowed parameter,
        // so a borrowed result names its lifetime.
        let rooted = if recv.is_none() && !loc { self.rooted_vars(f) } else { Vec::new() };
        self.f.rooted_vars = self.plain_vars(f);
        let lt = if loc { None } else { self.ret_lifetime(&f.params, &f.ret, &f.borrows, recv.is_some() || !rooted.is_empty()) };
        // [rs-lent] A result lent from kept parameters answers their lent
        // form, at their lifetime.
        let lent_ret = if loc || recv.is_some() { None } else { self.lent_result(f) };
        let lt = match &lent_ret {
            Some((_, sources)) if lt.is_none() => Some(("'a_".to_string(), sources.clone())),
            _ => lt,
        };
        if lt.is_some() {
            tps.insert(0, "'a_".to_string());
        }
        let mut ps: Vec<String> = recv.map(|r| vec![r.to_string()]).unwrap_or_default();
        let is_main = f.name == "main" && recv.is_none() && f.id.kind() != salvo_core::DeclKind::QualifierFn;
        let mutated = super::body::assigned_roots(f.body.as_ref());
        let mut params = self.fn_params(f);
        // [rs-canbe-proj] A slotted type parameter a list holds takes its
        // root alongside, and its callbacks take the element.
        let orig_params = params.clone();
        if !rooted.is_empty() {
            for p in params.iter_mut() {
                if matches!(p.ty.strip_quals(), Ty::Fn { .. }) && rooted.iter().any(|r| super::rooted::mentions(&p.ty, &r.var)) {
                    p.ty = Self::over_elements(&p.ty, &rooted);
                }
            }
            for r in &rooted {
                let bound = if r.mutable { "ProjMut" } else { "Proj" };
                if let Some(t) = tps.iter_mut().find(|t| *t == &r.var || t.starts_with(&format!("{}:", r.var))) {
                    let sep = if t.contains(':') { " +" } else { ":" };
                    t.push_str(&format!("{sep} crate::seq::{bound}<__R{k}_, __E{k}_>", k = r.k));
                }
                tps.push(format!("__R{}_: ?Sized", r.k));
                tps.push(format!("__E{}_: ?Sized", r.k));
            }
        }
        // [rs-fn-lend] A callback handed a lent parameter's type, answering a
        // type variable, may answer a borrow of it: the two share a lifetime.
        if !loc {
            for p in params.iter().skip(f.effect_params) {
                let lent = super::is_lent(&p.ty) && !is_mut(&p.ty);
                if (p.mode != PassMode::Lent && !lent) || is_copy_ty(&p.ty) || matches!(p.ty.strip_quals(), Ty::Fn { .. }) {
                    continue;
                }
                let key = super::body::strip_all_pub(&p.ty);
                let tied = params.iter().any(|q| match q.ty.strip_quals() {
                    Ty::Fn { params: fps, ret, .. } => {
                        fps.iter().any(|x| super::body::strip_all_pub(x) == key) && !fps.iter().any(|x| super::body::strip_all_pub(x) == super::body::strip_all_pub(ret)) && (matches!(ret.strip_quals(), Ty::Var(_)) || matches!(ret.strip_quals(), Ty::Named { name, args, .. } if args.is_empty() && self.f.generics.contains(name)))
                    }
                    Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => false,
                    _ => false,
                });
                if tied && !self.f.tie.iter().any(|(t, _)| *t == key) {
                    let l = format!("'{}", rs_ident(&p.local.0));
                    self.f.tie.push((key, l.clone()));
                    tps.insert(0, l);
                }
            }
        }
        if let Some(a) = anchor {
            // [rs-loc] The locator reads its anchor, a borrow its places are
            // paths in (never a lent form).
            params[a].mode = PassMode::Lent;
            params[a].ty = self.s.unalias(&f.params[a].ty);
            let opt = f.ret.strip_quals().has_none_arm();
            self.f.loc = Some((params[a].local.0.clone(), opt));
            self.f.loc_pt = self.loc_path_ty(f, a);
        }
        // [rs-place] A locator answering places of its own `T` answers them
        // through `Placed`, its marker chosen at each call; the calls read
        // `placed_var` alone, so a declaration that cannot take the bound is
        // refused rather than left to rustc.
        if loc {
            if let Some(var) = self.s.placed_var(f) {
                let one_index = recv.is_none() && self.f.loc_pt.as_ref().is_some_and(|pt| self.path_rust(pt) == "usize");
                match tps.iter_mut().find(|t| *t == &var || t.starts_with(&format!("{var}:"))).filter(|_| one_index) {
                    Some(t) => {
                        let sep = if t.contains(':') { " +" } else { ":" };
                        t.push_str(&format!("{sep} crate::seq::Placed<{}>", super::placed::MARKER));
                        tps.push(super::placed::MARKER.to_string());
                        self.s.needs_seq = true;
                        self.f.placed = Some(var);
                    }
                    None => self.error(messages::rs_place_declaration(&f.name)),
                }
            }
        }
        // [proj-anchor] A handle parameter `a: Mut T in c` is a position in
        // its container parameter, which the callee already takes: the
        // container is passed once and every handle into it indexes it, so
        // two handles may coincide.
        let anchors: std::collections::HashMap<usize, usize> =
            if loc { std::collections::HashMap::new() } else { salvo_core::ir::sig::ref_anchors(self.s.slotted.of_fn(f)).into_iter().collect() };
        let rooted_in = if loc { vec![None; params.len()] } else { self.params_rooted_in(&params, &anchors, &f.holds, lt.as_ref().map(|(_, b)| b.as_slice()).unwrap_or(&[])) };
        let mut needs_i = false;
        let mut i_vars: Vec<String> = Vec::new();
        for (i, p) in params.iter().enumerate() {
            let n = rs_ident(&p.local.0);
            if let Some(&k) = anchors.get(&i) {
                // [rs-path] The handle is a path in its container parameter
                // (a host's [rs-host-abi] is handed it under its own name).
                let c = if f.kind == FnKind::Platform { n.clone() } else { format!("__c{i}_") };
                let Some(pt) = self.handle_path_ty(&p.ty) else { continue };
                let pt_text = self.path_rust(&pt);
                ps.push(format!("{c}: {pt_text}"));
                let steps = self.steps_of_value(&pt, &c);
                // [proj-anchor] An anchor that is itself a handle parameter
                // (`a: in al`, `al: in lib`): the handle is a path in
                // the anchor's own container, through the anchor's path.
                let handle = match self.handle_of(&params[k].local.0) {
                    Some(super::paths::HandleBinding::Total(h)) => {
                        let mut all = h.steps.clone();
                        all.extend(steps);
                        super::paths::Handle { root: h.root, steps: all }
                    }
                    _ => super::paths::Handle { root: rs_ident(&params[k].local.0), steps },
                };
                self.bind_handle(&p.local.0, super::paths::HandleBinding::Total(handle));
                self.f.tys.insert(p.local.0.clone(), p.ty.clone());
                continue;
            }
            if i < f.effect_params {
                let t = self.ty(&p.ty);
                ps.push(format!("{n}: &{t}"));
                self.f.kinds.insert(p.local.0.clone(), super::body::Kind::Ref);
                continue;
            }
            let implicit = i >= f.params.len() - f.implicit_params;
            let borrowed = lt.as_ref().is_some_and(|(_, b)| b.contains(&p.local.0));
            self.f.lt = if borrowed { lt.as_ref().map(|(l, _)| l.clone()) } else { None };
            // [deduce-field] a view stored into another parameter shares its lifetime.
            if !loc {
                if let Some(k) = f.holds.iter().position(|(a, b)| *a == i || *b == i) {
                    let l = format!("'h{k}_");
                    if !tps.contains(&l) {
                        tps.insert(0, l.clone());
                    }
                    self.f.lt = Some(l);
                }
            }
            // [rs-proj-lends] So does a parameter whose type names another as
            // a root (`h: Mut List<Str in mine>`), one lifetime per group.
            if let Some(g) = rooted_in[i] {
                let l = format!("'r{g}_");
                if !tps.contains(&l) {
                    tps.insert(0, l.clone());
                }
                self.f.lt = Some(l);
            }
            // [rs-lent] A union of lent arms is lent at one lifetime: a lent
            // form is invariant in it, and its arms may be regrouped into a
            // nested slot (`T | S` at `T = X | Y`), which takes them alike.
            // A trait member's implementation keeps the trait's signature.
            if self.f.lt.is_none() && recv.is_none() && matches!(p.ty.flat_union_form(), UnionForm::Arms(arms) if arms.iter().filter(|a| super::is_lent(a)).count() >= 2) {
                let l = format!("'u{i}_");
                tps.insert(0, l.clone());
                self.f.lt = Some(l);
            }
            let pos = if stores { FnPos::Owned } else if implicit || recv.is_some() { FnPos::DynParam } else { FnPos::Param };
            let mut t = self.param_ty(p, pos);
            if self.s.once_param(f, i) && self.s.kept_param(f, i).is_none() {
                let sig = self.fn_ty(&p.ty, FnPos::DynParam);
                // [runtime-kept-fn] A once body handed on to a parameter the
                // runtime's host keeps has to meet that box's bounds.
                let bound = if self.forwards_to_kept(f, &p.local.0) { " + Send + 'static" } else { "" };
                t = format!("impl FnOnce{}{bound}", sig.trim_start_matches("&mut dyn FnMut"));
            }
            if let Some((boxed, once)) = self.s.kept_param(f, i) {
                let sig = self.fn_ty(&p.ty, FnPos::DynParam);
                let sig = sig.trim_start_matches("&mut dyn FnMut").to_string();
                t = if boxed {
                    format!("std::boxed::Box<dyn {}{sig} + Send + 'static>", if once { "FnOnce" } else { "FnMut" })
                } else {
                    format!("fn{sig}")
                };
            }
            // [rs-lent] A borrowed `dyn` over a lent form names its borrow:
            // one lifetime for the fn's callbacks, which the variables they
            // mention outlive (rustc gives a projection no implied bound).
            if let Some(rest) = t.strip_prefix("&mut dyn ").filter(|_| t.contains("crate::lent::")) {
                t = format!("&'i_ mut dyn {rest}");
                for tp in &f.type_params {
                    if mentions_word(&t, &tp.name) && !i_vars.contains(&tp.name) {
                        i_vars.push(tp.name.clone());
                    }
                }
                needs_i = true;
            }
            self.f.lt = None;
            let mut kind = self.f.bind_param(&p.local.0, p);
            if pos == FnPos::Owned && matches!(p.ty.strip_quals(), Ty::Fn { .. }) {
                kind = super::body::Kind::Owned;
                self.f.kinds.insert(p.local.0.clone(), kind);
            }
            let _ = &mutated;
            let mut_kw = if kind == super::body::Kind::Owned && !matches!(p.ty.strip_quals(), Ty::Fn { .. }) { "mut " } else { "" };
            ps.push(format!("{mut_kw}{n}: {t}"));
        }
        let declared = ps.len();
        // [rs-lent] The callbacks' lifetime, and the bounds of what a
        // signature lends: a variable lent mutably is `LentMut`.
        if needs_i {
            tps.insert(0, "'i_".to_string());
        }
        for t in tps.iter_mut() {
            let name = t.split(':').next().unwrap_or_default().trim().to_string();
            let mut extra: Vec<&str> = Vec::new();
            if self.f.lent_mut_vars.contains(&name) {
                extra.push("crate::lent::LentMut");
            }
            if i_vars.contains(&name) {
                extra.push("'i_");
            }
            for x in extra {
                let sep = if t.contains(':') { " +" } else { ":" };
                t.push_str(&format!("{sep} {x}"));
            }
        }
        // [rs-view] A view parameter's root comes alongside, after the
        // declared parameters.
        let view_anchors = if loc { Vec::new() } else { salvo_core::ir::sig::view_anchors(self.s.slotted.of_fn(f)) };
        let hidden = self.bind_view_params(&params, &f.id, loc, &view_anchors);
        ps.extend(hidden);
        // [rs-pos-list] A list of places in the caller's root takes that
        // root alongside, lent `&mut`.
        if !loc {
            let hidden = self.bind_pos_list_params(&params);
            ps.extend(hidden);
        }
        // [rs-canbe-proj] Each rooted parameter's root, and the entry
        // rebinding of its callbacks over the representation.
        let mut rebinds = String::new();
        for r in &rooted {
            let m = if r.mutable { "&mut " } else { "&" };
            ps.push(format!("__r{k}_: {m}__R{k}_", k = r.k));
            self.f.kinds.insert(format!("__r{}_", r.k), if r.mutable { super::body::Kind::RefMut } else { super::body::Kind::Ref });
        }
        if !rooted.is_empty() {
            for (i, p) in orig_params.iter().enumerate().skip(f.effect_params) {
                if !matches!(p.ty.strip_quals(), Ty::Fn { .. }) || !rooted.iter().any(|r| super::rooted::mentions(&p.ty, &r.var)) {
                    continue;
                }
                let implicit = i >= f.params.len() - f.implicit_params;
                let t = self.param_ty(p, if implicit { FnPos::DynParam } else { FnPos::Param });
                rebinds.push_str(&self.rebind_callback(p, &t, &rooted, &format!("{pad}    ")));
            }
        }
        // [rs-root-bundle] The bundle comes last.
        for r in &roots {
            tps.push(r.ty.clone());
            ps.push(format!("{}: {}", r.val, Self::bundle_param_ty(&r.ty, r.mutable)));
            self.f.kinds.insert(r.val.clone(), if r.mutable { super::body::Kind::RefMut } else { super::body::Kind::Ref });
        }
        self.f.ret_view_roots = self.expected_ret_roots(f, &params);
        self.f.ret_root_paths = self.ret_root_paths(f, &params);
        let body_tie = std::mem::take(&mut self.f.tie);
        let _ = body_tie;
        self.f.lt = lt.as_ref().map(|(l, _)| l.clone());
        let loc_ret = self.f.loc_pt.clone().map(|pt| self.path_rust(&pt)).unwrap_or_else(|| "usize".to_string());
        let loc_ret = match &self.f.placed {
            Some(var) => format!("{var}::Place<{loc_ret}>"),
            None => loc_ret,
        };
        // [rs-proj-held] A locator that may answer a value of its own.
        let loc_ret = if super::body::held_mixed(&f.ret) {
            let elem = self.ty(&salvo_core::ir::build::refs::storage(&f.ret));
            format!("crate::seq::Held<{loc_ret}, {elem}>")
        } else {
            loc_ret
        };
        let ret = match &self.f.loc {
            Some((_, true)) => format!(" -> Option<{loc_ret}>"),
            Some((_, false)) => format!(" -> {loc_ret}"),
            None => match &f.throws {
                // [rs-throw-controlflow] The throw is the return.
                Some(m) => {
                    let mt = self.ty(m);
                    let vt = if f.ret.is_none_ty() { "()".to_string() } else { self.ty(&f.ret) };
                    self.s.needs_trace = true;
                    format!(" -> std::ops::ControlFlow<crate::trace::Thrown<{mt}>, {vt}>")
                }
                None if lent_ret.is_some() => {
                    let t = self.ty(&f.ret);
                    format!(" -> crate::lent::Ref<'a_, {t}>")
                }
                None => self.ret_ty(&f.ret),
            },
        };
        self.f.lent_ret = lent_ret.is_some();
        self.f.throws = if loc { None } else { f.throws.clone() };
        self.f.lt = None;
        self.f.ret = Some(f.ret.clone());
        self.f.sig_roots |= !f.ret.roots_of().is_empty();
        self.f.ret_lt = self.s.holds_proj(&f.ret);
        let name = if recv.is_some() { rs_ident(&f.name) } else { self.fn_rust_name(&f.id) };
        let g = if tps.is_empty() { String::new() } else { format!("<{}>", tps.join(", ")) };
        let vis = if recv.is_some() { "" } else { "pub " };
        let head = format!("{pad}{vis}fn {name}{g}({}){ret}", ps.join(", "));
        if f.kind == FnKind::Platform {
            let vars: Vec<String> = f.type_params.iter().map(|t| t.name.clone()).collect();
            if let Some(p) = f.params.iter().skip(f.effect_params).find(|p| self.s.concrete_proj_inside(&p.ty, &vars, false)) {
                self.error(messages::rs_host_abi_concrete_element(&format!("`platform fn {}`", f.name), &p.local.0));
            }
            // [rs-host-abi] The host takes the hidden parameters too, after
            // the declared ones and in their order.
            let hidden: Vec<String> = ps[declared.min(ps.len())..].iter().map(|p| p.split(':').next().unwrap_or_default().trim().trim_start_matches("mut ").to_string()).collect();
            let body = if loc { self.platform_loc_body(f, indent + 1) } else { self.platform_fn_body(f, &hidden, indent + 1) };
            return format!("\n{head} {{\n{body}{pad}}}\n");
        }
        let Some(b) = &f.body else { return String::new() };
        let _ = is_main;
        self.f.lent_rebound = self.lent_rebound_locals(b, &params);
        self.f.lent_written = self.lent_written_sources(b);
        self.begin_writes(f);
        let mut body = self.fn_body(b, indent + 1);
        // [rs-proj-position] Every local read after a change to one of its
        // roots is held as positions [rs-proj-partial], or the fn is refused.
        if self.s.ir.decision.spared.contains(&f.id) && (self.f.spared.is_empty() || !self.f.unpositioned.is_empty() || self.f.spared.iter().any(|l| !self.f.positioned.contains(l))) {
            self.error(messages::rs_proj_position_unsupported(&f.name));
        }
        body = format!("{rebinds}{body}");
        if is_main && indent == 0 && !loc {
            body = format!("{}{body}", self.protocol_prelude());
        }
        if self.f.throws.is_some() && f.ret.is_none_ty() {
            body.push_str(&format!("{pad}    return std::ops::ControlFlow::Continue(());\n"));
        }
        format!("\n{head} {{\n{body}{pad}}}\n")
    }

    /// [runtime-kept-fn] Whether `f`'s body passes its parameter `local` on
    /// to a parameter a platform callee keeps in the runtime (a `Box<dyn …
    /// + Send + 'static>`).
    fn forwards_to_kept(&self, f: &FnDecl, local: &str) -> bool {
        let mut body = f.clone();
        let mut found = false;
        salvo_core::ir::walk::fn_exprs_mut(&mut body, &mut |e| {
            if let ExprKind::Call { target: salvo_core::ir::FnRef::Decl(id), args, .. } = &e.kind {
                let Some(callee) = self.s.fn_decl(id) else { return };
                for (j, a) in args.iter().enumerate() {
                    let reads = matches!(&a.kind, ExprKind::Read { place, .. } if place.steps.is_empty() && place.root.0 == local);
                    if reads && self.s.kept_param(callee, j).is_some_and(|(runtime, _)| runtime) {
                        found = true;
                    }
                }
            }
        });
        found
    }

    pub fn stores_callbacks_only(&self, f: &FnDecl) -> bool {
        self.stores_callbacks(f)
    }

    pub fn stores_callbacks_pub(&self, f: &FnDecl) -> bool {
        self.stores_callbacks(f) || f.params.iter().any(|p| p.mode == PassMode::Moved && matches!(self.s.unalias(&p.ty).strip_quals(), Ty::Fn { .. }))
    }

    /// [rs-fn-field] Whether the fn hands back a fn value or a struct
    /// holding a fn field, or its body hands one of its fn parameters to
    /// something keeping it (`hands_on_a_fn_param`): its callbacks are kept
    /// past the call.
    fn stores_callbacks(&self, f: &FnDecl) -> bool {
        if !f.params.iter().any(|p| matches!(self.s.unalias(&p.ty).strip_quals(), Ty::Fn { .. })) {
            return false;
        }
        let by_result = match f.ret.strip_quals() {
            // A returned fn value may be one of them: a fn parameter a
            // `return` mentions (itself, or captured by a returned lambda).
            Ty::Fn { .. } => returns_a_fn_param(f),
            Ty::Named { name, .. } => self.s.struct_decl(name).is_some_and(|s| s.fields.iter().any(|x| matches!(x.ty.strip_quals(), Ty::Fn { .. }))),
            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => false,
            _ => false,
        };
        by_result || self.hands_on_a_fn_param(f)
    }

    /// [rs-fn-field] A closure (a lambda, or a named fn, which is passed as
    /// one) handed to a fn-typed parameter of `callee`, which keeps its
    /// callbacks (each an `impl Fn` type parameter), from a body generic
    /// over its own callbacks (kept or lent) or types, where `callee` calls
    /// this fn back: the closure's type is one of this fn's instantiation,
    /// so every round of the cycle instantiates both at a new closure type
    /// and rustc stops at its recursion limit. Refused at the call.
    pub(crate) fn refuse_recursive_callback(&mut self, callee: &FnDecl, args: &[salvo_core::ir::Expr]) {
        let Some(me) = self.f.fn_id.clone() else { return };
        let Some(caller) = self.s.fn_decl(&me) else { return };
        // Any fn parameter makes the caller generic: a kept one is an `impl
        // Fn`, a lent one an `&mut impl FnMut`.
        let generic = !caller.type_params.is_empty() || caller.params.iter().any(|p| matches!(self.s.unalias(&p.ty).strip_quals(), Ty::Fn { .. }));
        // A local is passed as it is; anything else at a fn-typed parameter
        // (a lambda, a named fn) is a closure built here.
        let lambda_at_fn = args.iter().enumerate().any(|(i, a)| {
            let a = super::body::peel_wrappers(a);
            super::body::bare(a).is_none()
                && !matches!(a.kind, ExprKind::FnValue(salvo_core::ir::FnRef::Local(_)))
                && callee.params.get(i).is_some_and(|p| matches!(self.s.unalias(&p.ty).strip_quals(), Ty::Fn { .. }))
        });
        if generic && lambda_at_fn && self.calls_reach(&callee.id, &me) {
            self.error(messages::rs_fn_field_recursive_callback(&callee.name, &caller.name));
        }
    }

    /// Whether `from`'s body calls `to`, directly or through other fns.
    fn calls_reach(&self, from: &salvo_core::ir::DeclId, to: &salvo_core::ir::DeclId) -> bool {
        let mut seen: HashSet<salvo_core::ir::DeclId> = HashSet::new();
        let mut todo = vec![from.clone()];
        while let Some(id) = todo.pop() {
            if &id == to {
                return true;
            }
            if !seen.insert(id.clone()) {
                continue;
            }
            let Some(body) = self.s.fn_decl(&id).and_then(|g| g.body.as_ref()) else { continue };
            super::body::walk_block(body, &mut |_| {}, &mut |e| match &e.kind {
                ExprKind::Call { target: salvo_core::ir::FnRef::Decl(t), .. } | ExprKind::FnValue(salvo_core::ir::FnRef::Decl(t)) => todo.push(t.clone()),
                _ => {}
            });
        }
        false
    }

    /// [rs-fn-field] Whether the body hands one of its fn parameters to
    /// something that keeps it past the call: a callee keeping its
    /// callbacks, a consumed parameter of a callee not typed as a fn (a
    /// bare `T`, which stores the value), or a `return` — directly, through
    /// a lambda capturing or calling it, or through a local bound to
    /// either. Such a parameter is kept, so the fn takes its callbacks
    /// owned, as one returning a fn value does.
    ///
    /// Whether one fn hands a parameter on depends on whether its callees
    /// keep theirs, so the answer is a fixpoint over every fn of the
    /// program: each starts out keeping nothing, and a fn found keeping
    /// one is asked again of its callers until nothing changes (an answer
    /// only turns from no to yes, so this ends, whatever the call cycles).
    fn hands_on_a_fn_param(&self, f: &FnDecl) -> bool {
        if let Some(known) = self.s.keeps_fn_params.borrow().as_ref() {
            return known.contains(&f.id);
        }
        *self.s.keeps_fn_params.borrow_mut() = Some(HashSet::new());
        let fns: Vec<&FnDecl> = self
            .s
            .decls
            .values()
            .filter_map(|d| match d {
                salvo_core::ir::Decl::Fn(g) if g.body.is_some() => Some(g),
                _ => None,
            })
            .collect();
        loop {
            let mut grew = false;
            for g in &fns {
                if self.s.keeps_fn_params.borrow().as_ref().is_some_and(|k| k.contains(&g.id)) {
                    continue;
                }
                if self.hands_on_a_fn_param_uncached(g) {
                    self.s.keeps_fn_params.borrow_mut().as_mut().unwrap().insert(g.id.clone());
                    grew = true;
                }
            }
            if !grew {
                break;
            }
        }
        self.s.keeps_fn_params.borrow().as_ref().is_some_and(|k| k.contains(&f.id))
    }

    fn hands_on_a_fn_param_uncached(&self, f: &FnDecl) -> bool {
        let fn_params: HashSet<&str> = f.params.iter().filter(|p| matches!(self.s.unalias(&p.ty).strip_quals(), Ty::Fn { .. })).map(|p| p.local.0.as_str()).collect();
        let Some(body) = &f.body else { return false };
        if fn_params.is_empty() {
            return false;
        }
        let ret_fn = matches!(f.ret.strip_quals(), Ty::Fn { .. });
        let mut seeds: Vec<&salvo_core::ir::Expr> = Vec::new();
        let mut returned: Vec<&salvo_core::ir::Expr> = Vec::new();
        let mut lets: Vec<(&str, &salvo_core::ir::Expr)> = Vec::new();
        super::body::walk_block(body, &mut |s| match s {
            Stmt::Return(Some(e), _) if ret_fn => returned.push(e),
            Stmt::Let { local, value, .. } => lets.push((local.0.as_str(), value)),
            _ => {}
        }, &mut |e| {
            let ExprKind::Call { target: salvo_core::ir::FnRef::Decl(id), args, .. } = &e.kind else { return };
            let Some(callee) = self.s.fn_decl(id) else { return };
            let keeps = callee.id != f.id && self.stores_callbacks(callee);
            for (j, a) in args.iter().enumerate() {
                let Some(p) = callee.params.get(j) else { continue };
                let fn_typed = matches!(self.s.unalias(&p.ty).strip_quals(), Ty::Fn { .. });
                if (keeps && fn_typed) || (!fn_typed && p.mode == PassMode::Moved && matches!(self.s.unalias(&a.ty).strip_quals(), Ty::Fn { .. })) {
                    seeds.push(a);
                }
            }
        });
        seeds.extend(returned);
        if ret_fn {
            if let Some(v) = &body.value {
                seeds.push(v);
            }
        }
        // Locals the seeds hold, to a fixpoint over the `let`s binding them
        // (a call of a local outside a lambda answers its result, not it).
        let mut kept: HashSet<String> = HashSet::new();
        let mut todo = seeds;
        while let Some(e) = todo.pop() {
            let mut named: Vec<String> = Vec::new();
            super::body::walk_expr(e, &mut |_| {}, &mut |x| match &x.kind {
                ExprKind::Read { place, .. } => named.push(place.root.0.clone()),
                ExprKind::FnValue(salvo_core::ir::FnRef::Local(l)) => named.push(l.0.clone()),
                ExprKind::Lambda { captures, body, .. } => {
                    named.extend(captures.iter().map(|c| c.local.0.clone()));
                    super::body::walk_block(body, &mut |_| {}, &mut |y| {
                        if let ExprKind::Call { target: salvo_core::ir::FnRef::Local(l), .. } = &y.kind {
                            named.push(l.0.clone());
                        }
                    });
                }
                _ => {}
            });
            for n in named {
                if kept.insert(n.clone()) {
                    todo.extend(lets.iter().filter(|(l, _)| *l == n).map(|(_, v)| *v));
                }
            }
        }
        fn_params.iter().any(|p| kept.contains(*p))
    }

    /// [platform-fn] A platform fn's wrapper: the host's fn, checked.
    fn platform_fn_body(&mut self, f: &FnDecl, hidden: &[String], indent: usize) -> String {
        let pad = "    ".repeat(indent);
        let module = f.id.module().clone();
        self.s.platform_hosts.insert(module.clone());
        // A lent callback is handed on as `&mut &mut dyn FnMut`, which fits
        // a host's `&mut impl FnMut` and coerces to its `&mut dyn FnMut`.
        // (rebound `mut` first: the parameter itself is not).
        let mut rebind = String::new();
        let args: Vec<String> = f
            .params
            .iter()
            .enumerate()
            .skip(f.effect_params)
            .map(|(i, p)| {
                let n = rs_ident(&p.local.0);
                // [effect-var] A callback over the fn's effects is handed to
                // the host as a closure that passes them.
                if let Some(fx) = salvo_core::ir::platform_callback_effects(f, p) {
                    let arity = match p.ty.strip_quals() {
                        Ty::Fn { params, .. } => params.len(),
                        Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => 0,
                        _ => 0,
                    };
                    let xs: Vec<String> = (0..arity).map(|k| format!("__x{k}_")).collect();
                    let mut call: Vec<String> = fx.iter().map(|l| rs_ident(&l.0)).collect();
                    call.extend(xs.iter().cloned());
                    return format!("&mut |{}| {n}({})", xs.join(", "), call.join(", "));
                }
                let lent_fn = matches!(self.s.unalias(&p.ty).strip_quals(), Ty::Fn { .. }) && p.mode != PassMode::Moved && self.s.kept_param(f, i).is_none() && !self.s.once_param(f, i);
                if lent_fn {
                    rebind.push_str(&format!("{pad}let mut {n} = {n};\n"));
                    format!("&mut {n}")
                } else {
                    n
                }
            })
            .collect();
        let args: Vec<String> = args.into_iter().chain(hidden.iter().cloned()).collect();
        let call = format!("crate::{}::{}({})", host_mod_name(&module), rs_ident(&f.name), args.join(", "));
        match f.result_check.clone().filter(|_| !self.s.abi) {
            Some(plan) => {
                let what = format!("`platform fn {}`'s result", f.name);
                let checks = self.boundary_check(&plan, "__c_", &what, indent + 1);
                format!("{rebind}{pad}let __r_ = {call};\n{pad}{{\n{pad}    let __c_ = &__r_;\n{checks}{pad}}}\n{pad}__r_\n")
            }
            None => format!("{rebind}{pad}{call}\n"),
        }
    }

    /// [rs-loc] [rs-host-abi] A platform fn's locator, std's or a
    /// program's: its host answers what the backend answers for a Salvo
    /// locator of its signature (a list index, a `Placed` place, a map's
    /// slot, a struct's path), handed on.
    fn platform_loc_body(&mut self, f: &FnDecl, indent: usize) -> String {
        let pad = "    ".repeat(indent);
        let module = f.id.module().clone();
        self.s.platform_hosts.insert(module.clone());
        let args: Vec<String> = f.params.iter().skip(f.effect_params).map(|p| rs_ident(&p.local.0)).collect();
        format!("{pad}crate::{}::{}({})\n", host_mod_name(&module), rs_ident(&f.name), args.join(", "))
    }

    /// [platform-check] Checks on the value behind the reference `v`.
    pub fn boundary_check(&mut self, plan: &salvo_core::abi::BoundaryCheck, v: &str, what: &str, indent: usize) -> String {
        use salvo_core::abi::BoundaryCheck as C;
        let pad = "    ".repeat(indent);
        let what_fmt = what.replace('{', "{{").replace('}', "}}");
        let d = indent;
        match plan {
            C::OneOf(lits) => {
                let pats: Vec<String> = lits.iter().map(rs_type_lit).collect();
                let subject = if lits.iter().any(|l| matches!(l, salvo_syntax::ast::TypeLit::Str(_))) { format!("{v}.as_str()") } else { format!("*{v}") };
                let listed = pats.join(", ").replace('{', "{{").replace('}', "}}").replace('"', "\\\"");
                format!("{pad}if !matches!({subject}, {}) {{\n{pad}    panic!(\"salvo: {what_fmt} was {{:?}}, which is not one of {listed} [platform-check]\", {v});\n{pad}}}\n", pats.join(" | "))
            }
            C::Qualifies { quals, ty, inner } => {
                let arg = if is_copy_ty(ty) { format!("*{v}") } else { v.to_string() };
                let mut out = String::new();
                for (q, m) in quals {
                    let decl = self.s.symbols.qualifiers.get(q.as_str()).and_then(|ds| ds.iter().copied().find(|d| self.s.symbols.qualifier_module(d) == Some(m)));
                    let Some(decl) = decl else {
                        self.error(messages::rs_platform_check_qualifier_not_found(&q, &m));
                        continue;
                    };
                    let base = match salvo_core::refine::of_base(&decl.of, &decl.generics) {
                        Some(subject) => format!("{}__{}", decl.name.name.replace('.', "_"), subject.replace('.', "_")),
                        None => decl.name.name.replace('.', "_"),
                    };
                    let prefix = self.s.prefix(m);
                    let q = salvo_core::typekey::plain(q);
                    out.push_str(&format!("{pad}if !{prefix}{base}_qualifies_({arg}) {{\n{pad}    panic!(\"salvo: {what_fmt} was {{:?}}, which is not `{q}` [platform-check]\", {v});\n{pad}}}\n"));
                }
                if let Some(inner) = inner {
                    out.push_str(&self.boundary_check(inner, v, what, indent));
                }
                out
            }
            C::Elems(inner) => {
                let e = format!("__e{d}_");
                let body = self.boundary_check(inner, &e, what, indent + 1);
                format!("{pad}for {e} in {v}.iter() {{\n{body}{pad}}}\n")
            }
            C::Entries(k, val) => {
                let (kn, vn) = (format!("__k{d}_"), format!("__v{d}_"));
                let mut body = String::new();
                if let Some(k) = k {
                    body.push_str(&self.boundary_check(k, &kn, what, indent + 1));
                }
                if let Some(val) = val {
                    body.push_str(&self.boundary_check(val, &vn, what, indent + 1));
                }
                format!("{pad}for ({kn}, {vn}) in {v}.iter() {{\n{body}{pad}}}\n")
            }
            C::Nullable(inner) => {
                let n = format!("__n{d}_");
                let body = self.boundary_check(inner, &n, what, indent + 1);
                format!("{pad}if let Some({n}) = {v} {{\n{body}{pad}}}\n")
            }
            C::Union { arity, ty, arms } => {
                let mut out = String::new();
                for (i, _, inner) in arms {
                    let a = format!("__a{d}_{i}_");
                    let body = self.boundary_check(inner, &a, what, indent + 1);
                    // [rs-union-enum] The arm of the union's enum.
                    let path = self.arm_path_raw(ty, *arity, *i);
                    let rest = if self.traced_arm(ty, *i) { ", .." } else { "" };
                    out.push_str(&format!("{pad}if let {path}({a}{rest}) = {v} {{\n{body}{pad}}}\n"));
                }
                out
            }
            C::Wire { allow, .. } => {
                let check = self.rs_allow_check(allow, v, d);
                format!("{pad}if !({check}) {{\n{pad}    panic!(\"salvo: {what_fmt} was outside its subset [platform-check]\");\n{pad}}}\n")
            }
            C::Struct { fields, .. } => {
                let mut out = String::new();
                for (field, inner) in fields {
                    let f = format!("__f{d}_{field}_");
                    out.push_str(&format!("{pad}let {f} = &{v}.{};\n", rs_ident(field)));
                    out.push_str(&self.boundary_check(inner, &f, what, indent));
                }
                out
            }
            C::Tuple { elems, .. } => {
                let mut out = String::new();
                for (i, inner) in elems {
                    let t = format!("__t{d}_{i}_");
                    out.push_str(&format!("{pad}let {t} = &{v}.{i};\n"));
                    out.push_str(&self.boundary_check(inner, &t, what, indent));
                }
                out
            }
        }
    }

    /// [mod-use] A module-level `use`: a lazily built `'static`, reached
    /// through an accessor fn. A handler instance is held shared (its faces'
    /// handles share it); a face is its handle.
    fn static_decl(&mut self, st: &salvo_core::ir::StaticDecl) {
        self.f = super::body::FnState::default();
        let name = super::body::rs_local(&st.local.0);
        let Some(Stmt::Let { value, .. }) = st.stmts.first() else {
            self.error(messages::rs_mod_use_no_binding());
            return;
        };
        let is_instance = matches!(st.ty.strip_quals(), Ty::Named { name, .. } if self.s.symbols.handlers.contains_key(name.as_str()));
        let (ty, init) = if is_instance {
            let h = self.ty(&st.ty);
            let stateful = match st.ty.strip_quals() {
                Ty::Named { name, .. } => match self.s.impl_decl(name) {
                    Some(h) if h.platform => !h.threadsafe,
                    Some(h) => h.stateful,
                    None => true,
                },
                Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => true,
                _ => true,
            };
            let v = self.value(value, 2);
            if stateful {
                (format!("std::sync::Arc<std::sync::Mutex<{h}>>"), format!("std::sync::Arc::new(std::sync::Mutex::new({v}))"))
            } else {
                (format!("std::sync::Arc<{h}>"), format!("std::sync::Arc::new({v})"))
            }
        } else {
            let face = match st.ty.strip_quals() {
                Ty::Named { name, .. } => self.type_path(name),
                Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => self.ty(&st.ty),
                _ => self.ty(&st.ty),
            };
            let t = self.ty(&st.ty);
            let inst = match &value.kind {
                ExprKind::Handle { instance } => instance.as_ref(),
                ExprKind::Read { .. } => value,
                _ => {
                    // The face itself (an addr's instance).
                    let v = self.value(value, 2);
                    self.out.push_str(&format!(
                        "\npub fn {name}() -> &'static {t} {{\n    static CELL: std::sync::OnceLock<{t}> = std::sync::OnceLock::new();\n    CELL.get_or_init(|| {v})\n}}\n"
                    ));
                    return;
                }
            };
            let (src, _) = match &inst.kind {
                ExprKind::Read { place, .. } => (format!("{}{}()", self.s.prefix(&self.module.path), super::body::rs_local(&place.root.0)), ()),
                _ => (self.value(inst, 2), ()),
            };
            let inst_ty = match &inst.kind {
                ExprKind::Read { place, .. } => self.module.decls.iter().find_map(|d| match d {
                    Decl::Static(s) if s.local == place.root => Some(s.ty.clone()),
                    _ => None,
                }),
                _ => None,
            }
            .unwrap_or_else(|| inst.ty.clone());
            let stateful = match inst_ty.strip_quals() {
                Ty::Named { name, .. } => match self.s.impl_decl(name) {
                    Some(h) if h.platform => !h.threadsafe,
                    Some(h) => h.stateful,
                    None => true,
                },
                Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => true,
                _ => true,
            };
            let mk = if stateful { "share_locked" } else { "share_shared" };
            (t, format!("{face}::{mk}({src}.clone())"))
        };
        self.out.push_str(&format!(
            "\npub fn {name}() -> &'static {ty} {{\n    static CELL: std::sync::OnceLock<{ty}> = std::sync::OnceLock::new();\n    CELL.get_or_init(|| {init})\n}}\n"
        ));
    }
}

/// A literal type's value as a Rust pattern.
fn rs_type_lit(l: &salvo_syntax::ast::TypeLit) -> String {
    use salvo_syntax::ast::TypeLit;
    match l {
        TypeLit::Str(s) => format!("{s:?}"),
        TypeLit::Int(i) => format!("{i}i32"),
        TypeLit::Long(i) => format!("{i}i64"),
        TypeLit::Bool(b) => b.to_string(),
    }
}

/// A type with type variables substituted.
/// Whether a type is, or holds, mutable data.
pub(crate) fn ty_carries_mut(ty: &Ty) -> bool {
    if ty.quals().iter().any(|q| q.name == "Mut") {
        return true;
    }
    match &*ty.strip_quals().flat_view() {
        Ty::Inst { view, .. } => view.parts().iter().any(|a| ty_carries_mut(a)),
        Ty::Named { args, .. } | Ty::Tuple(args) => args.iter().any(ty_carries_mut),
        Ty::Array(elem) => ty_carries_mut(elem),
        Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => false,
        _ => false,
    }
}

pub(crate) fn subst_ty(t: &Ty, s: &std::collections::HashMap<String, Ty>) -> Ty {
    if s.is_empty() {
        return t.clone();
    }
    match t {
        Ty::Var(v) => s.get(v).cloned().unwrap_or_else(|| t.clone()),
        // [proj-type] A rooted variable is substituted as a variable is.
        Ty::RootedVar { name, .. } => s.get(name).cloned().unwrap_or_else(|| t.clone()),
        Ty::Named { name, args, .. } if args.is_empty() && s.contains_key(name) => s[name].clone(),
        Ty::Named { .. } => t.map_named(|a| subst_ty(a, s)),
        // [rs-path] A `ref`'s container is a type too.
        Ty::Qualified { quals, base } => subst_ty(base, s).qualify(
            quals
                .iter()
                .map(|q| {
                    let mut q = q.clone();
                    if q.name == "ref" {
                        q.args = q.args.iter().map(|a| subst_ty(a, s)).collect();
                    }
                    q.links = q.links.iter().map(|a| subst_ty(a, s)).collect();
                    q
                })
                .collect(),
        ),
        inst @ Ty::Inst { .. } => inst.rebuild_set(|x| subst_ty(x, s)).unwrap_or_else(|| inst.clone()),
        opt if opt.is_bare_option() => salvo_core::ir::unions::map_optional(opt, |x| subst_ty(x, s)).unwrap_or_else(|| opt.clone()),
        Ty::Tuple(a) => Ty::Tuple(a.iter().map(|x| subst_ty(x, s)).collect()),
        Ty::Array(e) => Ty::Array(Box::new(subst_ty(e, s))),
        Ty::Fn { params, ret, contract, effects } => Ty::Fn {
            params: params.iter().map(|x| subst_ty(x, s)).collect(),
            ret: Box::new(subst_ty(ret, s)),
            contract: contract.clone(),
            effects: effects.iter().map(|x| subst_ty(x, s)).collect(),
        },
        Ty::Link(roots) => Ty::Link(roots.iter().map(|x| subst_ty(x, s)).collect()),
        Ty::RootSlot(_) | Ty::RootParam(_) => t.clone(),
        other => other.clone(),
    }
}

pub(crate) fn _unused(_: &HashSet<String>) {}

/// Whether `code` mentions `word` as a whole identifier.
fn mentions_word(code: &str, word: &str) -> bool {
    code.split(|c: char| !(c.is_alphanumeric() || c == '_')).any(|w| w == word)
}

/// [rs-pos-list] Whether a type holds a list of positions anywhere: itself,
/// an arm, a type argument, a tuple element, an array's element or a fn
/// type's parameter or result.
fn holds_pos_list(t: &Ty) -> bool {
    if super::body::is_pos_list(t) {
        return true;
    }
    match &*t.flat_view() {
        Ty::Inst { view, .. } => view.parts().iter().any(|a| holds_pos_list(a)),
        Ty::Named { args, .. } | Ty::Tuple(args) => args.iter().any(holds_pos_list),
        Ty::Qualified { base, .. } => holds_pos_list(base),
        Ty::Array(e) => holds_pos_list(e),
        Ty::Fn { params, ret, .. } => params.iter().any(holds_pos_list) || holds_pos_list(ret),
        _ => false,
    }
}

/// [rs-fn-field] Whether a `return` of `f` mentions one of its fn-typed
/// parameters (returns it, or a lambda capturing or calling it): those are kept past
/// the call, so the fn takes its callbacks owned. A fn parameter it only
/// calls stays lent.
pub(crate) fn returns_a_fn_param(f: &FnDecl) -> bool {
    let fn_params: HashSet<&str> = f.params.iter().filter(|p| matches!(p.ty.strip_quals(), Ty::Fn { .. })).map(|p| p.local.0.as_str()).collect();
    if fn_params.is_empty() {
        return false;
    }
    let Some(body) = &f.body else { return false };
    let mut found = false;
    let mut returned: Vec<&salvo_core::ir::Expr> = Vec::new();
    super::body::walk_block(body, &mut |s| {
        if let Stmt::Return(Some(e), _) = s {
            returned.push(e);
        }
    }, &mut |_| {});
    if let Some(v) = &body.value {
        returned.push(v);
    }
    for e in returned {
        super::body::walk_expr(e, &mut |_| {}, &mut |x| match &x.kind {
            ExprKind::Read { place, .. } if fn_params.contains(place.root.0.as_str()) => found = true,
            ExprKind::FnValue(salvo_core::ir::FnRef::Local(l)) if fn_params.contains(l.0.as_str()) => found = true,
            ExprKind::Lambda { captures, .. } if captures.iter().any(|c| fn_params.contains(c.local.0.as_str())) => found = true,
            // Called inside a returned lambda (an implicit is not listed as
            // a capture).
            ExprKind::Call { target: salvo_core::ir::FnRef::Local(l), .. } if fn_params.contains(l.0.as_str()) => found = true,
            _ => {}
        });
    }
    found
}
