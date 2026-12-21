//! [rs-lent] Kept generic values in their lent form: a kept type variable
//! is held as `crate::lent::Ref<'a, T>` (`Mut<'a, T>` lent mutably), lent
//! from an owned value or a borrow with `LentAt::lend`, passed on as it is,
//! reborrowed for each mutable use, and copied with `Own::own`.

use std::collections::{BTreeMap, HashMap, HashSet};

use salvo_core::ir::{Decl, DeclId, Expr, ExprKind, FnRef, Param, PassMode, Stmt};
use salvo_core::types::{Ty, UnionForm};

use super::body::bare;
use super::decls::FnPos;
use super::{is_copy_ty, is_lent, is_mut, is_proj, ModuleEmitter};

/// [rs-lent] The kept type-variable parameters (by fn and index) that stay
/// plain borrows (`&T`): a fn hands one, as it is, to a fn value it reads
/// out of a struct with roots (a bundled struct's field, whose type keeps
/// plain borrows, [rs-root-bundle]), or to a callee's parameter that is
/// plain itself. Every other held fn value's type takes the lent forms
/// ([rs-lent] "Fn types"), so a parameter handed to one stays lent. A
/// fixpoint over every fn's body.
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
            let mut types: HashMap<&str, &Ty> = f.params.iter().map(|p| (p.local.0.as_str(), &p.ty)).collect();
            let mut lambdas: HashSet<String> = HashSet::new();
            let mut fields: HashMap<String, String> = HashMap::new();
            super::body::walk_block(
                body,
                &mut |st| {
                    if let Stmt::Let { local, value, ty, .. } = st {
                        types.insert(local.0.as_str(), ty);
                        match &super::body::peel_wrappers(value).kind {
                            ExprKind::Lambda { .. } => {
                                lambdas.insert(local.0.clone());
                            }
                            ExprKind::Read { place, .. } if !place.steps.is_empty() => {
                                fields.insert(local.0.clone(), place.root.0.clone());
                            }
                            _ => {}
                        }
                    }
                },
                &mut |_| {},
            );
            // A fn value read out of a struct with roots: a bundled
            // struct's field, whose type keeps plain borrows
            // ([rs-root-bundle]). Every other held fn value's type lends.
            let bundled_field = |l: &str| fields.get(l).and_then(|root| types.get(root.as_str())).is_some_and(|t| matches!(t.strip_quals(), Ty::Named { roots, .. } if !roots.is_empty()));
            let mut hits: Vec<usize> = Vec::new();
            super::body::walk_block(body, &mut |_| {}, &mut |e| {
                let ExprKind::Call { target, args, .. } = &e.kind else { return };
                for (j, a) in args.iter().enumerate() {
                    let Some(&i) = bare(super::body::peel_wrappers(a)).and_then(|r| kept.get(r.0.as_str())) else { continue };
                    let held = match target {
                        FnRef::Local(l) => !params.contains(l.0.as_str()) && !lambdas.contains(&l.0) && bundled_field(&l.0),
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
    let flat = t.flat_view();
    match flat.set_arms() {
        Some(arms) if arms.iter().any(is_lent) => Ty::anon_union(arms.iter().map(ModuleEmitter::unlent).collect()),
        _ => (*flat).clone(),
    }
}

/// [rs-lent] Whether a parameter's type is a lent form or a union holding one.
pub(crate) fn holds_lent(t: &Ty) -> bool {
    is_lent(t) || matches!(t.flat_union_form(), UnionForm::Arms(arms) if arms.iter().any(is_lent))
}

/// [rs-lent] A union every value arm of which is `Copy` (`Int?`): lent as
/// itself, by value (`Ref<'a, Option<i32>>` is `Option<i32>`).
pub(crate) fn copy_union(t: &Ty) -> bool {
    let t = salvo_core::types::spread_union_quals(t);
    matches!(t.flat_union_form(), UnionForm::Arms(_)) && !t.value_arms().is_empty() && t.value_arms().iter().all(|a| is_copy_ty(a))
}

/// [rs-lent] [rs-generic-proj] `t` with each writable projection it holds
/// as the position it is rendered as (`Pool` renders `usize`): what a type
/// argument over the caller's places is spelled.
pub(crate) fn positions_spelled(t: &Ty) -> Ty {
    match t {
        Ty::Qualified { quals, .. } if quals.iter().any(|q| salvo_core::types::is_proj_name(&q.name)) && quals.iter().any(|q| q.name == "Mut") => Ty::named("Pool"),
        Ty::Qualified { quals, base } => Ty::Qualified { quals: quals.clone(), base: Box::new(positions_spelled(base)) },
        Ty::Named { name, args, roots } => Ty::Named { name: name.clone(), args: args.iter().map(positions_spelled).collect(), roots: roots.clone() },
        inst @ Ty::Inst { .. } => inst.rebuild_set(positions_spelled).unwrap_or_else(|| inst.clone()),
        opt if opt.is_bare_option() => salvo_core::ir::unions::map_optional(opt, positions_spelled).unwrap_or_else(|| opt.clone()),
        Ty::Tuple(a) => Ty::Tuple(a.iter().map(positions_spelled).collect()),
        Ty::Array(e) => Ty::Array(Box::new(positions_spelled(e))),
        other => other.clone(),
    }
}

/// The type variables a kept form can lend: `p` itself, or a union's arms.
fn mentioned_vars(p: &Ty) -> Vec<String> {
    let p = salvo_core::types::spread_union_quals(p);
    let flat = p.flat_view();
    let arms: Vec<&Ty> = match flat.set_arms() {
        Some(arms) => arms.iter().collect(),
        None => vec![&*flat],
    };
    arms.into_iter().filter_map(|a| if let Ty::Var(v) = a.strip_quals() { Some(v.clone()) } else { None }).collect()
}

/// [rs-lent] [rs-array] The array a type argument that is a run of a list
/// (`Array<X> in xs`, what `slice` of a list answers) names.
pub(crate) fn list_run(t: &Ty) -> Option<Ty> {
    if !is_proj(t) || is_mut(t) {
        return None;
    }
    matches!(t.strip_top_proj().strip_quals(), Ty::Array(_)).then(|| t.strip_top_proj().strip_quals().clone())
}

/// [rs-lent] The type variables whose lent form `t`'s lent form needs: `t`
/// itself, or a union's (an optional's) arms, which lend arm by arm. A
/// struct, a list or a tuple is lent whole, whatever its arguments.
pub(crate) fn lent_needs(t: &Ty, out: &mut Vec<String>) {
    match &*t.strip_quals().flat_view() {
        Ty::Var(v) => out.push(v.clone()),
        Ty::Inst { view, .. } => view.parts().iter().for_each(|a| lent_needs(a, out)),
        _ => {}
    }
}

/// [generic-union-span] An optional whose one other arm is a union (`T?`
/// instantiated at `T = A | B`), flat: in Rust both are `Option<Free_…<…>>`.
pub(crate) fn opt_group_flat(t: &Ty) -> Option<Ty> {
    let arms = t.set_arms()?;
    let (some, none): (Vec<&Ty>, Vec<&Ty>) = arms.iter().partition(|a| !a.is_none_ty());
    match (some.as_slice(), none.is_empty()) {
        ([one], false) => {
            let inner = one.set_arms()?;
            inner.iter().all(|a| a.set_arms().is_none() && !a.is_none_ty()).then(|| Ty::anon_union(inner.iter().cloned().chain(std::iter::once(Ty::none())).collect()))
        }
        _ => None,
    }
}

impl<'a, 'p> ModuleEmitter<'a, 'p> {
    /// [rs-lent] [rs-opt-borrow] The form a fn type's parameter `p`, passed
    /// in `mode`, arrives in when it is kept: its lent form (a type
    /// variable's, a union's of borrows), what a fn's own kept parameter of
    /// that type is taken as, so a fn fits a fn type of its own signature.
    /// `None` where it is a plain borrow or by value: moved, a fn, in a fn
    /// type that takes plain borrows (`plain`: a lending (locator)
    /// callback's, one handed a bundle of roots, [rs-root-bundle]), or over
    /// a variable held rooted (`rooted`, [rs-canbe-proj]), whose walks take
    /// plain borrows.
    pub(crate) fn fn_ty_kept(&self, p: &Ty, mode: PassMode, plain: bool, rooted: &dyn Fn(&str) -> bool) -> Option<Ty> {
        if mode == PassMode::Moved || plain || matches!(p.strip_quals(), Ty::Fn { .. }) {
            return None;
        }
        if mentioned_vars(p).iter().any(|v| rooted(v)) {
            return None;
        }
        self.s.kept_as(p, mode, false)
    }

    /// [rs-root-bundle] [rs-slot-root] Whether the fn type `t`, rendered
    /// here, is handed a bundle of roots (the declaration's being rendered,
    /// or a further group's): such a callback takes plain borrows, as the
    /// walks it serves hand them.
    pub(crate) fn fn_ty_handed_roots(&self, t: &Ty) -> bool {
        self.fn_ty_takes_bundle(t, &self.f.bundle_vars) || (self.f.callee_bundle.is_none() && self.f.extra_roots.iter().any(|r| self.fn_ty_takes_bundle(t, &r.vars)))
    }

    /// [rs-root-bundle] Whether a closure for the callee's fn-typed `slot`
    /// is handed the callee's bundle (and so takes plain borrows).
    pub(crate) fn slot_handed_roots(&self, slot: &Ty) -> bool {
        self.f.callee_bundle.as_ref().is_some_and(|(vars, _)| self.fn_ty_takes_bundle(slot, vars))
    }

    /// [rs-lent] The type parameters of the struct `key` its fn fields take
    /// in their lent forms (`Arc<dyn Fn(Ref<'_, T>)>`), directly or through
    /// another struct's field: the struct bounds each `crate::lent::Lent`
    /// (`true`: `LentMut`, for a `Mut<'_, T>`), since the lent form of a
    /// variable is a projection of its impl. A bundled struct's fn fields
    /// take plain borrows ([rs-root-bundle]), as the fns over its bundle do.
    pub(crate) fn struct_lent_bounds(&mut self, key: &str) -> BTreeMap<String, bool> {
        if !self.s.struct_lent_done {
            self.compute_struct_lent();
        }
        self.s.struct_lent.get(key).cloned().unwrap_or_default()
    }

    /// Every struct's bounds, to a fixpoint: a struct's field naming
    /// another struct takes that struct's bounds as they stand, and the
    /// walk repeats until none grows (structs may name one another).
    fn compute_struct_lent(&mut self) {
        let structs: Vec<(String, &'p salvo_core::ir::StructDecl)> = self
            .s
            .ir
            .modules
            .iter()
            .flat_map(|m| &m.decls)
            .filter_map(|d| match d {
                Decl::Struct(s) => Some((self.s.key_of(&s.id, &s.name), s)),
                _ => None,
            })
            .collect();
        loop {
            let mut changed = false;
            for (key, s) in &structs {
                if self.s.erased.is_erased(&s.name) || s.type_params.is_empty() {
                    continue;
                }
                let bundled = self.bundled_struct(key);
                let mut out = BTreeMap::new();
                for f in &s.fields {
                    self.lent_vars_in(&f.ty, bundled, &mut out);
                }
                out.retain(|v, _| s.type_params.iter().any(|t| &t.name == v));
                for k in [key.clone(), s.name.clone()] {
                    if self.s.struct_lent.get(&k) != Some(&out) {
                        self.s.struct_lent.insert(k, out.clone());
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
        }
        self.s.struct_lent_done = true;
    }

    /// [rs-lent] [rs-effects] The type parameters of the effect `i` its
    /// members take in their lent forms (`x: Mut<'_, T>`, a fn-typed
    /// parameter's `FnMut(Ref<'_, T>)`): its traits and its handle bound
    /// each `crate::lent::Lent`, `true` for `LentMut`, as a struct does for
    /// its fn fields.
    pub(crate) fn effect_lent_bounds(&mut self, i: &salvo_core::ir::InterfaceDecl) -> BTreeMap<String, bool> {
        let key = self.s.key_of(&i.id, &i.name);
        let flags = match self.s.effect_lent.get(&key) {
            Some(f) => f.clone(),
            None => self.compute_effect_lent(&key, i),
        };
        flags.into_iter().filter_map(|(v, m)| m.map(|m| (v, m))).collect()
    }

    /// Per type parameter of `i`, in order: whether a member lends it
    /// (`Some(true)`: mutably). Cached by the effect's key.
    fn compute_effect_lent(&mut self, key: &str, i: &salvo_core::ir::InterfaceDecl) -> Vec<(String, Option<bool>)> {
        if !self.s.struct_lent_done {
            self.compute_struct_lent();
        }
        let mut out = BTreeMap::new();
        for m in i.members.iter().filter(|_| !i.type_params.is_empty()) {
            for p in self.s.unalias_params(&m.params) {
                let spread = salvo_core::types::spread_union_quals(&p.ty);
                let flat = spread.flat_view();
                let arms: Vec<Ty> = match flat.set_arms() {
                    Some(arms) => arms.to_vec(),
                    None => vec![(*flat).clone()],
                };
                let mut lent = false;
                for a in arms.iter().filter(|a| is_lent(a)) {
                    if let Ty::Var(v) = a.strip_quals() {
                        lent = true;
                        *out.entry(v.clone()).or_insert(false) |= is_mut(a);
                    }
                }
                if !lent {
                    self.lent_vars_in(&p.ty, false, &mut out);
                }
            }
            self.lent_vars_in(&m.ret, false, &mut out);
        }
        let flags: Vec<(String, Option<bool>)> = i.type_params.iter().map(|t| (t.name.clone(), out.get(&t.name).copied())).collect();
        self.s.effect_lent.insert(key.to_string(), flags.clone());
        flags
    }

    /// [rs-lent] The variables `args` (an instance of the type named `key`)
    /// needs `LentMut` for, added to the ones the fn being rendered bounds:
    /// those a member of the effect `key` names lends mutably. Every named
    /// type asks, so the answer is cached for one that is no effect too.
    pub(crate) fn mark_effect_lent_mut(&mut self, key: &str, args: &[Ty]) {
        if args.is_empty() {
            return;
        }
        let flags = match self.s.effect_lent.get(key) {
            Some(f) => f.clone(),
            None => match self.s.interface(key) {
                Some(i) => self.compute_effect_lent(key, i),
                None => {
                    self.s.effect_lent.insert(key.to_string(), Vec::new());
                    Vec::new()
                }
            },
        };
        for ((_, m), x) in flags.iter().zip(args) {
            if *m == Some(true) {
                let mut vs = Vec::new();
                lent_needs(x, &mut vs);
                self.f.lent_mut_vars.extend(vs);
            }
        }
    }

    fn lent_vars_in(&self, t: &Ty, plain: bool, out: &mut BTreeMap<String, bool>) {
        let t = self.s.unalias(t);
        match &*t.strip_quals().flat_view() {
            Ty::Fn { params, ret, .. } => {
                let lends = self.s.fn_ty_lends_mut(&t);
                for (i, p) in params.iter().enumerate() {
                    let mut mode = super::decls::fn_ty_param_mode(&t, i);
                    if lends && mode == PassMode::LentMut {
                        mode = PassMode::Lent;
                    }
                    match self.fn_ty_kept(p, mode, lends || plain, &|_| false) {
                        Some(k) => {
                            let flat = k.flat_view();
                            let arms: Vec<Ty> = match flat.set_arms() {
                                Some(arms) => arms.to_vec(),
                                None => vec![(*flat).clone()],
                            };
                            for a in arms.iter().filter(|a| is_lent(a)) {
                                if let Ty::Var(v) = a.strip_quals() {
                                    *out.entry(v.clone()).or_insert(false) |= is_mut(a);
                                }
                            }
                        }
                        None => self.lent_vars_in(p, plain, out),
                    }
                }
                self.lent_vars_in(ret, plain, out);
            }
            Ty::Named { name, args, .. } => {
                if let (Some(s), Some(inner)) = (self.s.struct_decl(name), self.s.struct_lent.get(name.as_str())) {
                    for (tp, a) in s.type_params.iter().zip(args.iter()) {
                        if let Some(m) = inner.get(&tp.name) {
                            let mut vs = Vec::new();
                            lent_needs(a, &mut vs);
                            for v in vs {
                                *out.entry(v).or_insert(false) |= *m;
                            }
                        }
                    }
                }
                for a in args {
                    self.lent_vars_in(a, plain, out);
                }
            }
            Ty::Inst { view, .. } => view.parts().iter().for_each(|a| self.lent_vars_in(a, plain, out)),
            Ty::Tuple(args) => args.iter().for_each(|a| self.lent_vars_in(a, plain, out)),
            Ty::Array(e) => self.lent_vars_in(e, plain, out),
            _ => {}
        }
    }

    /// [rs-lent] [rs-array] How the fn `f` holds its type variable `var`:
    /// `(lends_mut, only_lent)`. `lends_mut`: some parameter (an implicit,
    /// a fn type's parameter) takes it lent mutably, `Mut<'_, T>`.
    /// `only_lent`: every parameter mentioning it is a lent form of it (a
    /// union's lent arms among them), or a fn type whose parameters
    /// mentioning it are, and neither the result nor a fn type's does.
    pub(crate) fn var_lent_use(&self, f: &salvo_core::ir::FnDecl, var: &str) -> (bool, bool) {
        // Whether every arm of the kept form `t` mentioning `var` is its
        // lent form, and whether one is lent mutably.
        fn lent_of_var(t: &Ty, var: &str, lends_mut: &mut bool) -> bool {
            let t = salvo_core::types::spread_union_quals(t);
            let flat = t.flat_view();
            let arms: Vec<&Ty> = match flat.set_arms() {
                Some(arms) => arms.iter().collect(),
                None => vec![&*flat],
            };
            // Every arm is visited: a `Mut T` after a `List<T>` still lends.
            let lent: Vec<bool> = arms
                .into_iter()
                .filter(|a| super::mentions_var(a, var))
                .map(|a| {
                    let lent = is_lent(a) && matches!(a.strip_quals(), Ty::Var(v) if v == var);
                    *lends_mut |= lent && is_mut(a);
                    lent
                })
                .collect();
            lent.into_iter().all(|l| l)
        }
        let mut lends_mut = false;
        let mut only = !super::mentions_var(&f.ret, var);
        for p in self.fn_params(f).iter().filter(|p| super::mentions_var(&p.ty, var)) {
            let t = self.s.unalias(&p.ty);
            only &= match t.strip_quals() {
                Ty::Fn { params, ret, .. } => {
                    let plain = self.s.fn_ty_lends_mut(&t);
                    let mut ok = !super::mentions_var(ret, var);
                    for (i, x) in params.iter().enumerate().filter(|(_, x)| super::mentions_var(x, var)) {
                        let mode = super::decls::fn_ty_param_mode(&t, i);
                        ok &= self.fn_ty_kept(x, mode, plain, &|_| false).is_some_and(|k| lent_of_var(&k, var, &mut lends_mut));
                    }
                    ok
                }
                _ => p.mode == PassMode::Moved && lent_of_var(&p.ty, var, &mut lends_mut),
            };
        }
        (lends_mut, only)
    }

    /// [rs-lent] A closure's parameter for a kept type variable's slot at
    /// `inst`: its Rust type, the mode it arrives in, and how it is held.
    pub(crate) fn lent_arrival(&mut self, inst: &Ty, mode: PassMode) -> (String, PassMode, Arrival) {
        // [generic-union-span] `T?` at `T = A | B` is `Option<Free_AB<&A,
        // &B>>`, the flat `A | B | None`'s kept form.
        let flat;
        let inst = match opt_group_flat(inst) {
            Some(t) => {
                flat = t;
                &flat
            }
            None => inst,
        };
        // [rs-union-enum] An optional enum at a kept `T?` arrives in
        // `Option`'s lent form, an optional borrow of the enum.
        if mode == PassMode::Lent {
            if let Some((key, args, view)) = self.s.enums.of_ty(inst).filter(|(_, _, v)| v.has_none_arm()) {
                let arms: Vec<Ty> = view.union_arms().unwrap_or_default().iter().filter(|a| !a.is_none_ty()).cloned().collect();
                let whole = Ty::inst(key.to_string(), args.to_vec(), salvo_core::types::InstView::arms(arms)).qualify(vec![salvo_core::types::Qual::plain("proj", Vec::new())]);
                let t = Ty::anon_union(vec![whole, Ty::none()]);
                let saved = self.f.lt.take();
                let r = self.ty(&t);
                self.f.lt = saved;
                return (r, PassMode::Moved, Arrival::Held(t));
            }
        }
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
        // [rs-lent] A union with a nested union arm has no kept form of its
        // own; a kept slot hands it in the union's lent form, `Ref<'_, U>`.
        if mode == PassMode::Lent && matches!(inst.flat_union_form(), UnionForm::Arms(arms) if arms.iter().any(|a| matches!(a.flat_union_form(), UnionForm::Arms(_))) && !copy_union(inst)) {
            let t = super::lent_of(inst, false);
            let saved = self.f.lt.take();
            let r = self.ty(&t);
            self.f.lt = saved;
            return (r, PassMode::Moved, Arrival::Held(t));
        }
        let t = self.ty(inst);
        if mode == PassMode::Lent && copy_union(inst) {
            return (t, PassMode::Moved, Arrival::Plain);
        }
        // [rs-array] An array arrives as the slice a kept array is.
        let bound = match inst.strip_quals() {
            Ty::Var(v) => self.f.render_subst.get(v).or_else(|| self.f.call_subst.get(v)).cloned().unwrap_or_else(|| inst.clone()),
            _ => inst.clone(),
        };
        if matches!(bound.strip_quals(), Ty::Array(_)) && !is_proj(&bound) && !is_proj(inst) && mode != PassMode::Moved {
            let u = self.unsized_ty(&bound);
            return if mode == PassMode::LentMut { (format!("&mut {u}"), PassMode::LentMut, Arrival::Plain) } else { (format!("&{u}"), PassMode::Lent, Arrival::Plain) };
        }
        if mode == PassMode::LentMut && !is_proj(inst) {
            return (format!("&mut {t}"), PassMode::LentMut, Arrival::Plain);
        }
        // [rs-proj-mixed] A `Cow` arrives as the `&T` it holds.
        if super::body::mixed_proj(inst) {
            let saved = self.f.lt.take();
            let u = self.unsized_ty(inst.strip_top_proj().strip_quals());
            self.f.lt = saved;
            return (format!("&{u}"), PassMode::Lent, Arrival::Plain);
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

    /// [rs-lent] A fn answering a kept `T` it was lent, no locator (`fn
    /// pick<T>(a: T in ?r, b: T in ?r) -> T in ?r`): the variable and the
    /// lent parameters the result's slots borrow. It answers
    /// `crate::lent::Ref<'a_, T>`, those parameters at `'a_`. Only where
    /// every answer is spelled so: a lent parameter of `T`, a binding of
    /// one, or a call of such a fn at `T`; a fn answering anything else
    /// (a fn value's result, a computed value) keeps an owned `T`.
    pub(crate) fn lent_result(&self, f: &salvo_core::ir::FnDecl) -> Option<(String, Vec<String>)> {
        if let Some(r) = self.s.lent_results.borrow().get(&f.id) {
            return r.clone();
        }
        // A fn answering its own call decides on `None` first.
        self.s.lent_results.borrow_mut().insert(f.id.clone(), None);
        let r = self.lent_result_of(f);
        self.s.lent_results.borrow_mut().insert(f.id.clone(), r.clone());
        r
    }

    fn lent_result_of(&self, f: &salvo_core::ir::FnDecl) -> Option<(String, Vec<String>)> {
        if f.kind != salvo_core::ir::FnKind::Plain || f.throws.is_some() || self.s.is_locator(f) || self.s.ast_fn(&f.id).is_none_or(|af| af.intrinsic) {
            return None;
        }
        let body = f.body.as_ref()?;
        let Ty::Var(v) = &f.ret else { return None };
        if !f.type_params.iter().any(|t| &t.name == v && !t.effect) {
            return None;
        }
        let sig = self.s.slotted.of_fn(f);
        let Ty::Qualified { quals, .. } = sig.ret else { return None };
        if is_mut(sig.ret) || !quals.iter().any(|q| q.name == "proj") {
            return None;
        }
        let slots: Vec<Ty> = sig.ret.roots_of().into_iter().filter(|r| matches!(r, Ty::RootSlot(_))).collect();
        if slots.is_empty() {
            return None;
        }
        let ps = self.fn_params(f);
        let declared = f.effect_params..f.params.len().saturating_sub(f.implicit_params);
        let lent_var = |p: &Param| is_lent(&p.ty) && !is_mut(&p.ty) && matches!(p.ty.strip_quals(), Ty::Var(x) if x == v);
        let sources: Vec<String> = declared
            .filter(|&i| ps.get(i).is_some_and(lent_var) && sig.params.get(i).is_some_and(|sp| sp.ty.roots_of().iter().any(|r| slots.contains(r))))
            .map(|i| ps[i].local.0.clone())
            .collect();
        if sources.is_empty() {
            return None;
        }
        // Every answer is a lent value of `T`: a lent parameter, a binding
        // of a lent value, or a call answering one at `T`.
        // A lambda's own `return`s answer the lambda; a local a lambda
        // captures, or one that is assigned or writable, is held owned.
        let mut lent: HashSet<String> = ps.iter().filter(|p| lent_var(p)).map(|p| p.local.0.clone()).collect();
        let mut held_owned: HashSet<String> = HashSet::new();
        let mut lets: Vec<(String, Expr)> = Vec::new();
        let mut answers: Vec<&Expr> = Vec::new();
        let mut lambda_answers: HashSet<usize> = HashSet::new();
        let mut captured: HashSet<String> = HashSet::new();
        super::body::walk_block(
            body,
            &mut |s| match s {
                Stmt::Let { local, value, ty, .. } => {
                    if is_mut(ty) {
                        held_owned.insert(local.0.clone());
                    }
                    lets.push((local.0.clone(), value.clone()));
                }
                Stmt::Assign { place, .. } => {
                    held_owned.insert(place.root.0.clone());
                }
                Stmt::Return(Some(e), _) => answers.push(e),
                _ => {}
            },
            &mut |e| {
                if let ExprKind::Lambda { body, captures, .. } = &e.kind {
                    captured.extend(captures.iter().map(|c| c.local.0.clone()));
                    super::body::walk_block(
                        body,
                        &mut |s| {
                            if let Stmt::Return(Some(r), _) = s {
                                lambda_answers.insert(r as *const Expr as usize);
                            }
                        },
                        &mut |_| {},
                    );
                }
            },
        );
        answers.retain(|e| !lambda_answers.contains(&(*e as *const Expr as usize)));
        held_owned.extend(captured);
        let own_slots = self.s.slotted.own_slots(&f.id);
        let answers_lent = |me: &Self, e: &Expr, lent: &HashSet<String>| -> bool {
            let e = super::body::peel_wrappers(e);
            match &e.kind {
                ExprKind::Read { place, .. } => place.steps.is_empty() && lent.contains(&place.root.0),
                ExprKind::Call { .. } => me.lent_call_inst_in(e, &own_slots).is_some_and(|t| matches!(&t, Ty::Var(x) if x == v)),
                _ => false,
            }
        };
        loop {
            let before = lent.len();
            for (l, value) in &lets {
                if !held_owned.contains(l) && !lent.contains(l) && answers_lent(self, value, &lent) {
                    lent.insert(l.clone());
                }
            }
            if lent.len() == before {
                break;
            }
        }
        if answers.is_empty() || !answers.iter().all(|e| answers_lent(self, e, &lent)) {
            return None;
        }
        Some((v.clone(), sources))
    }

    /// [rs-lent] A call answering a lent result handed to a slot keeping a
    /// value of the type it lends (`show(pick(k, l, c))`): the lent form as
    /// it is, which is what a kept parameter of that type takes.
    pub(crate) fn lent_call_arg(&mut self, a: &Expr, slot: &Ty, indent: usize) -> Option<String> {
        let mut inner = a;
        while let ExprKind::DropMut { value } | ExprKind::UnwrapArm { value, .. } | ExprKind::WrapArm { value, .. } = &inner.kind {
            inner = value;
        }
        let inst = self.lent_call_inst(inner)?;
        if is_proj(&inst) || is_copy_ty(&inst) || self.s.holds_proj(&inst) || is_mut(slot) || matches!(self.s.unalias(&inst).strip_quals(), Ty::Fn { .. }) || !super::body::alike(slot, &inst) {
            return None;
        }
        // The slot may share its lifetime with another (a callee's lent
        // result of several sources): a lent form of the caller's own
        // variables is shortened to it, as a held one is.
        let shorten = self.f.shorten_lent && super::has_type_var(&inst);
        self.f.take_lent = true;
        let code = self.value(inner, indent);
        self.f.take_lent = false;
        if shorten {
            let t = self.ty(&inst);
            return Some(format!("<{t} as crate::lent::Lent>::shorten({code})"));
        }
        Some(code)
    }

    /// [rs-lent] The type a call of a fn answering a lent `T`
    /// ([`Self::lent_result`]) binds `T` to (a projection a slot bound
    /// included): the call answers `Ref<'_, that>`.
    pub(crate) fn lent_call_inst(&self, e: &Expr) -> Option<Ty> {
        self.lent_call_inst_in(e, &self.f.own_slots)
    }

    /// [`Self::lent_call_inst`] in a fn whose own slots are `own_slots`. A
    /// call the IR gives no type arguments (a fn value's forwarding call)
    /// binds them from its arguments, as `call_inner` does.
    fn lent_call_inst_in(&self, e: &Expr, own_slots: &[String]) -> Option<Ty> {
        let ExprKind::Call { target: FnRef::Decl(id), type_args, root_bindings, args, .. } = &e.kind else { return None };
        let f = self.s.fn_decl(id)?;
        let (v, _) = self.lent_result(f)?;
        if type_args.is_empty() {
            return super::body::call_subst_of(f, &[], args).get(&v).cloned();
        }
        let reps = self.s.slot_reps(id, type_args, root_bindings, own_slots);
        let type_args: &[Ty] = reps.as_deref().unwrap_or(type_args);
        let k = f.type_params.iter().position(|t| t.name == v)?;
        type_args.get(k).cloned()
    }

    /// [rs-lent] Binds the local `name` to a lent value of `inst`, as a kept
    /// parameter of that type is bound: a variable's lent form, a union of
    /// borrows, or a borrow of the value.
    pub(crate) fn bind_kept_local(&mut self, name: &str, inst: &Ty) {
        let (ty, kind) = match self.s.kept_as(inst, PassMode::Lent, false) {
            Some(t) => (t, super::body::Kind::Owned),
            None if is_copy_ty(inst) => (inst.clone(), super::body::Kind::Owned),
            None => (inst.clone(), super::body::Kind::Ref),
        };
        self.f.kinds.insert(name.to_string(), kind);
        self.f.tys.insert(name.to_string(), ty);
    }

    /// [rs-lent] The locals of `body` bound to a call answering a lent
    /// result (`let q = pick(x, y, c)`) where a local the call lends at one of
    /// the result's sources is written while the local is still read (`x.n =
    /// 2`, then `q.n`): held as a borrow of `x` on Rust, which the write
    /// cannot outlive. Read over the rest of the let's block
    /// ([`Self::written_while_read`]): a write in one statement and a read
    /// of the local in a later one, or in a loop that reads it.
    pub(crate) fn lent_written_sources(&self, body: &salvo_core::ir::Block) -> HashMap<String, (String, String)> {
        let blocks: std::cell::RefCell<Vec<&salvo_core::ir::Block>> = std::cell::RefCell::new(vec![body]);
        super::body::walk_block(
            body,
            &mut |s| match s {
                Stmt::Loop { body, .. } | Stmt::ForEach { body, .. } => blocks.borrow_mut().push(body),
                _ => {}
            },
            &mut |e| match &e.kind {
                ExprKind::Branch { arms, otherwise, .. } => {
                    blocks.borrow_mut().extend(arms.iter().map(|(_, b)| b));
                    blocks.borrow_mut().extend(otherwise.iter());
                }
                ExprKind::Switch { arms, .. } => blocks.borrow_mut().extend(arms.iter().map(|a| &a.body)),
                ExprKind::Lambda { body, .. } | ExprKind::Try { body, .. } | ExprKind::WaitFor { body, .. } => blocks.borrow_mut().push(body),
                _ => {}
            },
        );
        let mut out = HashMap::new();
        for b in blocks.into_inner() {
            for (i, s) in b.stmts.iter().enumerate() {
                let Stmt::Let { local, value, .. } = s else { continue };
                let mut call = value;
                while let ExprKind::DropMut { value } | ExprKind::UnwrapArm { value, .. } | ExprKind::WrapArm { value, .. } = &call.kind {
                    call = value;
                }
                let ExprKind::Call { target: FnRef::Decl(id), args, .. } = &call.kind else { continue };
                let Some(f) = self.s.fn_decl(id) else { continue };
                let Some((_, sources)) = self.lent_result(f) else { continue };
                let roots: Vec<String> = sources
                    .iter()
                    .filter_map(|src| f.params.iter().position(|p| &p.local.0 == src))
                    .filter_map(|k| args.get(k))
                    .filter_map(|a| match &super::body::peel_wrappers(a).kind {
                        ExprKind::Read { place, .. } => Some(place.root.0.clone()),
                        _ => None,
                    })
                    .collect();
                let rest = &b.stmts[i + 1..];
                if let Some(root) = roots.iter().find(|root| self.written_while_read(rest, b.value.as_deref(), b.span, root, &local.0, false)) {
                    out.insert(local.0.clone(), (f.name.clone(), root.clone()));
                }
            }
        }
        out
    }

    /// Whether, over `stmts` then `value` (a block's rest), `root` is written
    /// at a point after which `local` is read; `live` says it is read after
    /// them. Scanned backwards: a statement writing `root` while `local` is
    /// read after it conflicts; a loop also when its own body reads `local`
    /// (the back edge reads it after the write); a branch or a switch by its
    /// conditions or subject (before every arm) and then arm by arm, each with
    /// what follows the statement unless the arm leaves. A read and a write
    /// in one other statement are left to rustc (the read may come first).
    fn written_while_read(&self, stmts: &[Stmt], value: Option<&Expr>, span: salvo_syntax::Span, root: &str, local: &str, live: bool) -> bool {
        let block = |stmts: Vec<Stmt>, value: Option<Box<Expr>>| salvo_core::ir::Block { stmts, value, span };
        let mut live = live || value.is_some_and(|v| super::generic_proj::block_uses(&block(Vec::new(), Some(Box::new(v.clone()))), local));
        for st in stmts.iter().rev() {
            let one = block(vec![st.clone()], None);
            // A branch's conditions or a switch's subject, then its arms.
            let arms: Option<(Vec<&Expr>, Vec<&salvo_core::ir::Block>)> = match st {
                Stmt::Expr(e) => match &e.kind {
                    ExprKind::Branch { arms, otherwise, .. } => Some((arms.iter().map(|(c, _)| c).collect(), arms.iter().map(|(_, b)| b).chain(otherwise.iter()).collect())),
                    ExprKind::Switch { subject, arms, .. } => Some((vec![subject.as_ref()], arms.iter().map(|a| &a.body).collect())),
                    _ => None,
                },
                _ => None,
            };
            let reads = super::generic_proj::block_uses(&one, local);
            match (st, arms) {
                (Stmt::Loop { .. } | Stmt::ForEach { .. }, _) => {
                    if (live || reads) && self.block_writes(&one, root) {
                        return true;
                    }
                }
                (_, Some((heads, arms))) => {
                    let arms_read = arms.iter().any(|a| super::generic_proj::block_uses(a, local));
                    if (live || arms_read) && heads.iter().any(|h| self.block_writes(&block(Vec::new(), Some(Box::new((*h).clone()))), root)) {
                        return true;
                    }
                    // An arm that leaves (`return`, `break`, `continue`) does
                    // not reach what follows the statement.
                    let leaves = |a: &salvo_core::ir::Block| a.value.is_none() && matches!(a.stmts.last(), Some(Stmt::Return(..) | Stmt::Break | Stmt::Continue));
                    if arms.iter().any(|a| self.written_while_read(&a.stmts, a.value.as_deref(), a.span, root, local, live && !leaves(a))) {
                        return true;
                    }
                }
                _ => {
                    if live && self.block_writes(&one, root) {
                        return true;
                    }
                }
            }
            live |= reads;
        }
        false
    }

    /// [rs-lent] The locals of `body` holding a lent value of a type
    /// variable they are assigned again (`let best = a`, then `best = b`):
    /// bound and assigned only lent values of that variable (a lent
    /// parameter, another such local, a call answering a lent result at the
    /// variable), never written through. Each is held as the lent form,
    /// every value shortened to the local's lifetime (a lent form is
    /// invariant in its own), so no value is copied.
    pub(crate) fn lent_rebound_locals(&self, body: &salvo_core::ir::Block, params: &[Param]) -> HashSet<String> {
        let mut lent: HashMap<String, String> = params
            .iter()
            .filter(|p| is_lent(&p.ty) && !is_mut(&p.ty))
            .filter_map(|p| if let Ty::Var(v) = p.ty.strip_quals() { Some((p.local.0.clone(), v.clone())) } else { None })
            .collect();
        let mut lets: Vec<(String, Expr)> = Vec::new();
        let mut assigns: HashMap<String, Vec<Expr>> = HashMap::new();
        let mut written: HashSet<String> = HashSet::new();
        let mut captured: HashSet<String> = HashSet::new();
        super::body::walk_block(
            body,
            &mut |s| match s {
                Stmt::Let { local, ty, .. } if is_mut(ty) => {
                    written.insert(local.0.clone());
                }
                Stmt::Let { local, value, .. } => lets.push((local.0.clone(), value.clone())),
                Stmt::Assign { place, value } if place.steps.is_empty() => assigns.entry(place.root.0.clone()).or_default().push(value.clone()),
                Stmt::Assign { place, .. } => {
                    written.insert(place.root.0.clone());
                }
                _ => {}
            },
            &mut |e| {
                if let ExprKind::Lambda { captures, .. } = &e.kind {
                    captured.extend(captures.iter().map(|c| c.local.0.clone()));
                }
            },
        );
        written.extend(captured);
        // Peeled as `lent_rebound_value` peels it.
        let var_of = |me: &Self, e: &Expr, lent: &HashMap<String, String>| -> Option<String> {
            let mut e = e;
            while let ExprKind::DropMut { value } | ExprKind::BorrowAs { value, .. } | ExprKind::UnwrapArm { value, .. } | ExprKind::WrapArm { value, .. } = &e.kind {
                e = value;
            }
            match &e.kind {
                ExprKind::Read { place, .. } if place.steps.is_empty() => lent.get(&place.root.0).cloned(),
                ExprKind::Call { .. } => match me.lent_call_inst(e) {
                    Some(Ty::Var(v)) => Some(v),
                    _ => None,
                },
                _ => None,
            }
        };
        let mut out: HashSet<String> = HashSet::new();
        loop {
            let mut changed = false;
            for (l, value) in &lets {
                if lent.contains_key(l) || written.contains(l) {
                    continue;
                }
                let Some(v) = var_of(self, value, &lent) else { continue };
                if assigns.get(l).is_some_and(|vs| vs.iter().all(|x| var_of(self, x, &lent).as_ref() == Some(&v))) {
                    lent.insert(l.clone(), v);
                    out.insert(l.clone());
                    changed = true;
                }
            }
            if !changed {
                return out;
            }
        }
    }

    /// [rs-lent] A lent value of a type variable for a local of
    /// [`Self::lent_rebound_locals`]: a lent value shortened to the local's
    /// lifetime, or a call answering one (whose lifetime is inferred).
    /// Answers the code and the lent form the local holds.
    pub(crate) fn lent_rebound_value(&mut self, value: &Expr, indent: usize) -> Option<(String, Ty)> {
        let mut inner = value;
        while let ExprKind::DropMut { value } | ExprKind::BorrowAs { value, .. } | ExprKind::UnwrapArm { value, .. } | ExprKind::WrapArm { value, .. } = &inner.kind {
            inner = value;
        }
        if let Some(lt) = self.lent_storage(inner).filter(|t| !is_mut(t)) {
            let var = self.ty(lt.strip_quals());
            let x = self.raw(inner, indent);
            return Some((format!("<{var} as crate::lent::Lent>::shorten({x})"), lt));
        }
        let Some(t @ Ty::Var(_)) = self.lent_call_inst(inner) else { return None };
        self.f.take_lent = true;
        let code = self.value(inner, indent);
        self.f.take_lent = false;
        let var = self.ty(&t);
        Some((format!("<{var} as crate::lent::Lent>::shorten({code})"), super::lent_of(&t, false)))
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
        while let ExprKind::DropMut { value } | ExprKind::BorrowAs { value, .. } | ExprKind::UnwrapArm { value, .. } | ExprKind::WrapArm { value, .. } = &inner.kind {
            inner = value;
        }
        let r = bare(inner)?;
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
        // [rs-proj-mixed] An optional `Cow` is lent as the optional `&T` it holds.
        if mode == PassMode::Lent && inst.strip_quals().has_none_arm() && inst.strip_quals().value_arms().len() == 1 && super::body::mixed_proj(inst.strip_quals().value_arms()[0]) && super::body::mixed_proj(&a.ty.strip_quals().without_none()) {
            let b = self.borrow(a, indent);
            return format!("({b}).as_deref()");
        }
        // [rs-proj-mixed] A variable bound to a `Cow` is lent the `&T` it
        // holds; a view or an owned value at it, as that.
        if mode == PassMode::Lent && super::body::mixed_proj(&inst) && self.lent_storage(a).is_none() {
            if super::is_str(&inst) {
                if let ExprKind::Str(lit) = &super::body::peel_wrappers(a).kind {
                    return format!("\"{}\"", crate::emit::escape_string(lit));
                }
            }
            return self.borrow(a, indent);
        }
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
            // [rs-union-enum] An optional enum is lent in `Option`'s lent
            // form, an optional borrow of the enum.
            None if mode == PassMode::Lent && self.s.enums.of_ty(&inst).is_some_and(|(_, _, v)| v.has_none_arm()) => {
                let code = self.borrow(a, indent);
                format!("crate::lent::LentAt::lend(&*{code})")
            }
            // A union no union of borrows spells (a nested union's arm, a fn
            // arm): its lent form, which the bound type names.
            None if mode == PassMode::Lent && matches!(salvo_core::types::spread_union_quals(&inst).flat_union_form(), UnionForm::Arms(_)) && !super::has_type_var(&inst) => {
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
            while let ExprKind::DropMut { value } | ExprKind::BorrowAs { value, .. } | ExprKind::UnwrapArm { value, .. } | ExprKind::WrapArm { value, .. } = &inner.kind {
                inner = value;
            }
            let x = self.raw(inner, indent);
            // A lent value is invariant in its lifetime: one handed to a
            // slot sharing its lifetime with another is shortened to it.
            if !mutable && self.f.shorten_lent {
                return format!("<{var} as crate::lent::Lent>::shorten({x})");
            }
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

    /// [rs-lent] A union of lent arms (`Free_AB<Ref<'_, T>, Ref<'_, S>>`,
    /// `Option<Ref<'_, T>>`) owned arm by arm, `Own::own` each lent arm, a
    /// `Copy` arm as it is: the owned union it lends, and that union's type.
    /// `None` where an arm is neither (a plain borrow, which no `Own`
    /// covers).
    pub(crate) fn own_lent_union(&mut self, code: &str, t: &Ty, name: &str) -> Option<(String, Ty)> {
        let UnionForm::Arms(arms) = t.flat_union_form() else { return None };
        let values: Vec<&Ty> = arms.iter().filter(|a| !a.is_none_ty()).collect();
        if values.is_empty() || !values.iter().all(|a| is_lent(a) || is_copy_ty(a)) || !values.iter().any(|a| is_lent(a)) {
            return None;
        }
        let owned = Ty::anon_union(arms.iter().map(Self::unlent).collect());
        let own_arm = |me: &mut Self, a: &Ty| if is_lent(a) { me.own_lent("__v_", a, name, false) } else { "__v_".to_string() };
        if values.len() == 1 {
            let o = own_arm(self, values[0]);
            return Some((format!("({code}).map(|__v_| {o})"), owned));
        }
        let n = values.len();
        let mut out = Vec::new();
        for (k, a) in values.iter().enumerate() {
            let o = own_arm(self, a);
            let u = self.s.positional_union(n, k);
            out.push(if t.has_none_arm() { format!("Some({u}(__v_)) => Some({u}({o}))") } else { format!("{u}(__v_) => {u}({o})") });
        }
        if t.has_none_arm() {
            out.push("None => None".to_string());
        }
        Some((format!("match {code} {{ {} }}", out.join(", ")), owned))
    }

    /// [rs-lent] A kept union's slot holding lent arms (`Option<Ref<'_, T>>`),
    /// at the call's instantiation: the union of borrows a kept parameter
    /// of the bound type takes.
    pub(crate) fn lent_union_slot(&self, slot: &Ty) -> Ty {
        let UnionForm::Arms(arms) = slot.flat_union_form() else { return slot.clone() };
        // Wider than `union_lends_mut`: a declared `Mut A` arm, not yet a
        // borrow, lends mutably too.
        let mutable = arms.iter().any(|x| super::is_mut_borrow(x) || (is_lent(x) && is_mut(x)));
        let decl = Ty::anon_union(arms.iter().map(|x| if is_lent(x) { Self::unlent(x) } else { x.strip_top_proj() }).collect());
        let inst = super::decls::subst_ty(&decl, &self.f.call_subst);
        let inst = salvo_core::types::spread_union_quals(&inst);
        let mode = if mutable { PassMode::LentMut } else { PassMode::Lent };
        self.s.kept_as(&inst, mode, false).unwrap_or(inst)
    }

    /// [rs-lent] [generic-union-span] `a` lent at the nested union of borrows
    /// `slot` (an arm bound to a union: `T | S` at `T = A | B` is
    /// `Free_AB<Free_AB<&A, &B>, &C>`, and `T?` at `T = A | B` is
    /// `Option<Free_AB<&A, &B>>`): lent as the flat union first, then each
    /// lent arm moved into its group. `None` where `slot` is not nested.
    pub(crate) fn lend_nested(&mut self, a: &Expr, slot: &Ty, indent: usize) -> Option<String> {
        let UnionForm::Arms(arms) = slot.flat_union_form() else { return None };
        let opt = slot.has_none_arm();
        let arms: Vec<&Ty> = arms.iter().filter(|x| !x.is_none_ty()).collect();
        if !arms.iter().any(|x| matches!(x.strip_quals().flat_union_form(), UnionForm::Arms(_))) {
            return None;
        }
        let groups: Vec<Vec<Ty>> = arms.iter().map(|x| match x.strip_quals().flat_view().set_arms() {
            Some(inner) => inner.to_vec(),
            None => vec![(*x).clone()],
        }).collect();
        if groups.iter().flatten().any(|x| matches!(x.strip_quals().flat_union_form(), UnionForm::Arms(_)) || x.is_none_ty()) {
            return None;
        }
        let mut flat = groups.concat();
        if opt {
            flat.push(Ty::none());
        }
        let flat = Ty::anon_union(flat);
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
        // One group beside `None`: `Option<Free_…<…>>` both ways.
        if groups.len() == 1 {
            return Some(v);
        }
        let n = groups.iter().map(Vec::len).sum::<usize>();
        let some = |p: String| if opt { format!("Some({p})") } else { p };
        let mut out = Vec::new();
        let mut k = 0;
        for (g, inner) in groups.iter().enumerate() {
            for j in 0..inner.len() {
                k += 1;
                let leaf = if inner.len() >= 2 { format!("{}(__v_)", self.s.positional_union(inner.len(), j)) } else { "__v_".to_string() };
                let (from, to) = (self.s.positional_union(n, k - 1), self.s.positional_union(groups.len(), g));
                out.push(format!("{} => {}", some(format!("{from}(__v_)")), some(format!("{to}({leaf})"))));
            }
        }
        if opt {
            out.push("None => None".to_string());
        }
        Some(format!("match {v} {{ {} }}", out.join(", ")))
    }
}
