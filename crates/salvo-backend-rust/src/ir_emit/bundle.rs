//! [rs-root-bundle] The root bundle: a generic fn whose callbacks may be
//! handed positions takes one hidden parameter, `__r0_: &mut __R0_`, the roots
//! those positions are in, and hands it to every callback over its type
//! parameters (and to every bundled fn it calls), as it hands them its
//! effect bundle. A caller holding no positions passes `&mut ()`; one whose
//! arguments are positions into a list passes that list, and the closures it
//! writes for the callee (lambdas, `?Next` fills, wrapped fns) resolve the
//! positions there. No generic body resolves a position itself, so the
//! bundle needs no selectors: its layout is known where it is made.
//!
//! [rs-slot-root] The bundle is a fn's slot group root: `__R0_`/`__r0_`
//! in its declaration (one per group, [`ModuleEmitter::hidden_roots`]), in a
//! struct handing its declared roots and the fns over one, and `__b_` in the
//! closures a caller writes.

use salvo_core::ir::{FnDecl, FnKind, Ty};

use super::rooted::mentions;
use super::ModuleEmitter;

/// Whether `t` names the struct `name` anywhere.
fn names_struct(t: &Ty, pred: &dyn Fn(&str) -> bool) -> bool {
    match t {
        Ty::Named { name, args, .. } => pred(name) || args.iter().any(|a| names_struct(a, pred)),
        Ty::Inst { view, .. } => names_struct(view, pred),
        Ty::Union(xs) | Ty::Tuple(xs) => xs.iter().any(|a| names_struct(a, pred)),
        Ty::Qualified { base, .. } => names_struct(base, pred),
        Ty::Array(e) => names_struct(e, pred),
        Ty::Fn { params, ret, .. } => params.iter().any(|p| names_struct(p, pred)) || names_struct(ret, pred),
        Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => false,
        _ => false,
    }
}

impl<'a, 'p> ModuleEmitter<'a, 'p> {
    /// [rs-slot-root] Whether the struct `name` takes a hidden root as a
    /// type parameter: it declares roots it hands its fn fields rather than
    /// holding them ([`super::slots::Slotted::hands_roots`]), and keeps a fn
    /// value over one of its type parameters (std's adaptors,
    /// `Filtering<It, T, E, __R0_>`). One group: the roots lie within one
    /// another through the step.
    pub fn bundled_struct(&self, name: &str) -> bool {
        let Some(s) = self.s.struct_decl(name) else { return false };
        if self.s.erased.is_erased(&s.name) || !self.s.slotted.hands_roots(name) {
            return false;
        }
        let vars: Vec<&str> = s.type_params.iter().filter(|t| !t.effect).map(|t| t.name.as_str()).collect();
        !vars.is_empty() && s.fields.iter().any(|f| matches!(self.s.unalias(&f.ty).strip_quals(), Ty::Fn { .. }) && vars.iter().any(|v| mentions(&f.ty, v)))
    }

    /// [rs-root-bundle] Whether `t` names a bundled struct.
    pub fn names_bundled(&self, t: &Ty) -> bool {
        names_struct(t, &|n| self.bundled_struct(n))
    }

    /// [rs-root-bundle] Whether the fn `f` takes the bundle: a Salvo fn with
    /// a body, generic over a type parameter written with a root slot that
    /// one of its callbacks mentions, or taking or answering a bundled
    /// struct. A list-rooted fn takes its roots one per slot instead
    /// [rs-canbe-proj]; a locator answers a path.
    pub fn bundled_fn(&self, f: &FnDecl) -> bool {
        if f.kind != FnKind::Plain || f.body.is_none() || self.s.is_locator(f) {
            return false;
        }
        if self.s.ast_fn(&f.id).is_some_and(|af| af.platform || af.intrinsic) {
            return false;
        }
        let erased = self.s.ast_fn(&f.id).is_some_and(|af| {
            let fi = self.s.file_of(&f.id).unwrap_or(0);
            self.s.erased.fns.contains(&(fi, af.name.span))
        });
        if erased || !self.rooted_vars(f).is_empty() {
            return false;
        }
        let slotted: Vec<&str> = self.s.slotted_vars(f);
        let step = f.params.iter().skip(f.effect_params).any(|p| {
            let t = self.s.unalias(&p.ty);
            is_step(&t) && slotted.iter().any(|v| mentions(&t, v))
        });
        step || f.params.iter().any(|p| self.names_bundled(&p.ty)) || self.names_bundled(&f.ret)
    }

    /// [rs-root-bundle] Whether a fn type taking the bundle lends it
    /// writable: it writes through one of the bundled declaration's type
    /// parameters (`(x: Mut T)`). A step (`(s: Mut It) -> Emitted T |
    /// Finished`) advances its iterator and only reads the roots.
    pub fn fn_ty_bundle_mut(&self, t: &Ty, vars: &[String]) -> bool {
        let t = self.s.unalias(t);
        let Ty::Fn { params, .. } = t.strip_quals() else { return false };
        !is_step(&t)
            && params.iter().enumerate().any(|(i, x)| {
                super::decls::fn_ty_param_mode(t.strip_quals(), i) == salvo_core::ir::PassMode::LentMut && vars.iter().any(|v| super::rooted::is_bare_var(x, v))
            })
    }

    /// [rs-root-bundle] Whether a bundled fn lends its bundle writable: a
    /// callback of its writes through its type parameters.
    pub fn bundled_fn_mut(&self, f: &FnDecl) -> bool {
        let vars: Vec<String> = f.type_params.iter().filter(|t| !t.effect).map(|t| t.name.clone()).collect();
        f.params.iter().any(|p| self.fn_ty_bundle_mut(&p.ty, &vars))
    }

    /// [rs-root-bundle] The parameter of `f` that is the walk it steps: the
    /// first whose type is a bare type parameter one of its steps mentions
    /// (`it: It(?i)` beside `?Next<It, …>`).
    pub fn walk_param(&self, f: &FnDecl) -> Option<usize> {
        let steps: Vec<Ty> = f.params.iter().map(|p| self.s.unalias(&p.ty)).filter(is_step).collect();
        f.params.iter().enumerate().skip(f.effect_params).find_map(|(i, p)| {
            let v = f.type_params.iter().find(|t| !t.effect && super::rooted::is_bare_var(&p.ty, &t.name))?;
            steps.iter().any(|s| mentions(s, &v.name)).then_some(i)
        })
    }

    /// [rs-root-bundle] The type parameters of `f` whose fn types take the
    /// bundle, if `f` is bundled.
    pub fn bundle_vars_of(&self, f: &FnDecl) -> Option<Vec<String>> {
        self.bundled_fn(f).then(|| f.type_params.iter().filter(|t| !t.effect).map(|t| t.name.clone()).collect())
    }

    /// [rs-root-bundle] Whether a fn type takes the bundle where it is
    /// rendered: it mentions a type parameter of the bundled declaration
    /// being rendered, or (in a bundled callee's arguments) of the callee.
    pub fn fn_ty_takes_bundle(&self, t: &Ty, vars: &[String]) -> bool {
        matches!(t.strip_quals(), Ty::Fn { .. }) && vars.iter().any(|v| mentions(t, v))
    }

    /// [rs-root-bundle] The bundle type a bundled struct's type names here:
    /// the call's while a bundled callee's arguments render, the one in
    /// scope, or `()`.
    pub fn bundle_ty_here(&self) -> String {
        if let Some((_, b)) = &self.f.callee_bundle {
            return b.clone();
        }
        if let Some(t) = &self.f.call_tuple {
            return t.ty.clone();
        }
        self.f.bundle.clone().unwrap_or_else(|| "()".to_string())
    }

    /// [rs-root-bundle] The bundle a call to a bundled fn (or a callback
    /// taking one) is handed when no argument holds positions: the one in
    /// scope, reborrowed, or none. `None` when the callee writes through a
    /// bundle the code in scope holds read-only.
    pub fn bundle_arg_here(&self, need_mut: bool) -> Option<String> {
        match (&self.f.bundle, need_mut) {
            (Some(_), true) if !self.f.bundle_mut => None,
            (Some(_), m) => Some(self.bundle_reborrow(m)),
            (None, true) => Some("&mut ()".to_string()),
            (None, false) => Some("&()".to_string()),
        }
    }

    /// [rs-root-bundle] A closure's bundle parameter's annotation: a bundle
    /// of several roots is inferred from the callee's signature, since an
    /// annotation's elided lifetimes would be the closure's own.
    pub fn closure_bundle_ty(&self, bt: &str, mutable: bool) -> String {
        if self.f.call_tuple.as_ref().or(self.f.tuple_scope.as_ref()).is_some_and(|t| t.ty == bt) {
            return if mutable { "&mut _".to_string() } else { "&_".to_string() };
        }
        Self::bundle_param_ty(bt, mutable)
    }

    /// [rs-root-bundle] A closure parameter's annotation with the bundle of
    /// several roots in force left to inference (see
    /// [`Self::closure_bundle_ty`]).
    pub fn unspell_tuple(&self, t: &str) -> String {
        match self.f.call_tuple.as_ref().or(self.f.tuple_scope.as_ref()) {
            Some(b) => t.replace(&b.ty, "_"),
            None => t.to_string(),
        }
    }

    /// [rs-root-bundle] A bundle parameter's Rust type.
    pub fn bundle_param_ty(bt: &str, mutable: bool) -> String {
        if mutable { format!("&mut {bt}") } else { format!("&{bt}") }
    }

    /// [rs-slot-root] The hidden roots a bundled fn takes, one per slot
    /// group that takes a parameter, in group order: an iterator's group
    /// (a step over one of its variables). With one such group, every fn
    /// type mentioning a type variable of the fn takes its root, as the
    /// bundle did; with several, a fn type takes the root of each group
    /// whose variables it mentions. A fn taking or answering a struct
    /// handing its roots takes that struct's one root. Empty for any other
    /// fn.
    pub fn hidden_roots(&self, f: &FnDecl) -> Vec<HiddenRoot> {
        if !self.bundled_fn(f) {
            return Vec::new();
        }
        let all: Vec<String> = f.type_params.iter().filter(|t| !t.effect).map(|t| t.name.clone()).collect();
        let one = |ty: &str, val: &str| vec![HiddenRoot { vars: all.clone(), ty: ty.to_string(), val: val.to_string(), mutable: self.bundled_fn_mut(f) }];
        if f.params.iter().any(|p| self.names_bundled(&p.ty)) || self.names_bundled(&f.ret) {
            return one("__R0_", "__r0_");
        }
        let sig = self.s.slotted.of_fn(f);
        let steps: Vec<Ty> = sig.params.iter().skip(sig.effect_params).map(|p| self.s.unalias(&p.ty)).filter(is_step).collect();
        let taking: Vec<super::slots::SlotGroup> = super::slots::slot_groups(sig, &all, &is_step)
            .into_iter()
            .filter(|g| steps.iter().any(|s| g.vars.iter().any(|v| mentions(s, v))))
            .collect();
        if taking.len() <= 1 {
            return one("__R0_", "__r0_");
        }
        taking
            .into_iter()
            .enumerate()
            .map(|(k, g)| HiddenRoot {
                mutable: f.params.iter().any(|p| self.fn_ty_bundle_mut(&p.ty, &g.vars)),
                vars: g.vars,
                ty: format!("__R{k}_"),
                val: format!("__r{k}_"),
            })
            .collect()
    }
}

/// [rs-slot-root] A hidden root a fn takes: the type variables whose fn
/// types take it, its Rust type and value parameter names, and whether it
/// is lent `&mut`.
#[derive(Clone, Debug, PartialEq)]
pub struct HiddenRoot {
    pub vars: Vec<String>,
    pub ty: String,
    pub val: String,
    pub mutable: bool,
}

impl<'a, 'p> ModuleEmitter<'a, 'p> {
    /// [rs-slot-root] The hidden root in scope as its value (`__r0_` in a
    /// declaration, `__b_` in a closure handed one), reborrowed.
    pub fn bundle_reborrow(&self, mutable: bool) -> String {
        let v = &self.f.bundle_val;
        if mutable { format!("&mut *{v}") } else { format!("&*{v}") }
    }
}

/// [rs-root-bundle] Whether a fn type is an iterator's step: it answers
/// `Emitted T | Finished`, or advances its one `Mut` generic-view parameter and answers an
/// optional (`(s: Mut It(i)) -> (T in e)?`) [iter-option].
pub fn is_step(t: &Ty) -> bool {
    let Ty::Fn { params, ret, .. } = t.strip_quals() else { return false };
    match ret.strip_quals() {
        Ty::Union(arms) if arms.iter().any(|a| matches!(a.strip_quals(), Ty::Named { name, .. } if name == "Finished")) => true,
        _ => matches!(params.as_slice(), [p] if p.quals().iter().any(|q| q.name == "Mut") && matches!(p.strip_quals(), Ty::Var(_) | Ty::RootedVar { .. })) && super::option_payload(ret).is_some(),
    }
}

/// [iter-option] Whether a step's result is a step's shape: `Emitted T | Finished`, or an
/// optional.
pub fn is_step_result(ret: &Ty) -> bool {
    step_elem(ret).is_some()
}

/// [iter-option] The element a step's result carries: the `Emitted` arm of `Emitted T |
/// Finished` (its element), or an optional's payload.
pub fn step_elem(ret: &Ty) -> Option<Ty> {
    match ret.strip_quals() {
        Ty::Union(arms) if arms.iter().any(|a| matches!(a.strip_quals(), Ty::Named { name, .. } if name == "Finished")) => {
            arms.iter().find(|a| !matches!(a.strip_quals(), Ty::Named { name, .. } if name == "Finished")).map(|a| match a.strip_quals() {
                Ty::Named { name, args, .. } if name == "Emitted" => args.first().cloned().unwrap_or_else(|| a.clone()),
                x => x.clone(),
            })
        }
        _ => super::option_payload(ret).cloned(),
    }
}

/// [rs-root-bundle] The bundle of a call whose bundled structs hand their
/// fns places in several roots (`Mapping<…>(squad, squad, bench)`, a
/// mapping answering places of another list): the roots, sorted by name so
/// that every call over the struct's type makes the same one, each lent
/// `&`. Its Rust type is the tuple of the roots' borrows (`(&Vec<Player>,
/// &Vec<Player>)`), and its value the tuple of the roots (`&(&squad,
/// &bench)`); the closures the caller writes for the struct's fns unpack
/// it (`let bench = __b_.1;`), and the generic fns it passes through hand
/// it on as any bundle.
#[derive(Clone, Debug, PartialEq)]
pub struct TupleBundle {
    pub roots: Vec<String>,
    pub ty: String,
}

impl<'a, 'p> ModuleEmitter<'a, 'p> {
    /// [rs-root-bundle] The places the bundled structs `t` names hand their
    /// fns, added to `out`; `false` when one is not a local of this body
    /// (a fn's own slot, a path, a parameter of a fn type).
    pub fn handed_places(&self, t: &Ty, out: &mut Vec<String>) -> bool {
        self.handed_places_in(t, out, true)
    }

    /// [`Self::handed_places`], the places' locals checked to be in scope
    /// when `in_scope` (a body's pre-scan, before its locals are typed,
    /// does not).
    pub fn handed_places_in(&self, t: &Ty, out: &mut Vec<String>, in_scope: bool) -> bool {
        match t {
            Ty::Named { name, roots, args } => {
                if self.bundled_struct(name) {
                    for (ri, _) in self.s.slotted.handed_over(name) {
                        let Some(Ty::Link(rs)) = roots.get(*ri) else { continue };
                        for r in rs {
                            match r {
                                Ty::ValueRef { path, at, .. } if !path.contains('.') && at.iter().all(|a| a.is_empty()) && (!in_scope || self.f.tys.contains_key(path)) => {
                                    if !out.contains(path) {
                                        out.push(path.clone());
                                    }
                                }
                                _ => return false,
                            }
                        }
                    }
                }
                args.iter().all(|a| self.handed_places_in(a, out, in_scope))
            }
            Ty::Qualified { base, .. } => self.handed_places_in(base, out, in_scope),
            Ty::Inst { view, .. } => self.handed_places_in(view, out, in_scope),
            Ty::Union(xs) | Ty::Tuple(xs) => xs.iter().all(|a| self.handed_places_in(a, out, in_scope)),
            Ty::Array(e) => self.handed_places_in(e, out, in_scope),
            _ => true,
        }
    }

    /// [rs-root-bundle] The bundle of several roots the types `tys` need
    /// (`None` when their bundled structs hand their fns one root or none),
    /// or why it cannot be made here.
    pub fn tuple_bundle(&mut self, tys: &[&Ty]) -> Option<Result<TupleBundle, &'static str>> {
        let mut roots = Vec::new();
        let mut local = true;
        for t in tys {
            local &= self.handed_places(t, &mut roots);
        }
        // A struct handed a fn's own slot: the body holds its roots as its
        // own bundle.
        if !local {
            return None;
        }
        // A struct over the parameters of a fn whose signature names roots
        // may cross it (answered, or held by what it answers), where the
        // caller's names would order the bundle.
        if roots.len() > 1 && self.f.sig_roots && roots.iter().any(|r| self.f.param_names.contains(r)) {
            return Some(Err("one of its roots is a parameter of the calling fn"));
        }
        if roots.len() < 2 {
            return None;
        }
        roots.sort();
        let mut parts = Vec::new();
        for r in &roots {
            let t = self.f.tys.get(r).cloned().unwrap_or(Ty::Unknown);
            let t = salvo_core::ir::build::refs::storage(&t);
            if t.is_unknown() || self.s.holds_proj(&t) {
                return Some(Err("a root is not a value of its own"));
            }
            parts.push(format!("&{}", self.ty(&t)));
        }
        Some(Ok(TupleBundle { ty: format!("({})", parts.join(", ")), roots }))
    }

    /// [rs-root-bundle] A bundle of several roots as the value a call hands
    /// on: the tuple of the roots, each lent `&` (`&(&squad, &bench)`), or
    /// the bundle in scope when it is that one.
    pub fn tuple_bundle_arg(&mut self, b: &TupleBundle) -> String {
        if self.f.tuple_scope.as_ref() == Some(b) {
            return self.bundle_reborrow(false);
        }
        let parts: Vec<String> = b.roots.iter().map(|r| self.proj_root(&super::body::rs_local(r), false)).collect();
        format!("&({})", parts.join(", "))
    }
}

impl<'a, 'p> ModuleEmitter<'a, 'p> {
    /// [rs-root-bundle] The bundle of several roots a call of the bundled
    /// fn `f` makes or hands on: its own (over its arguments' and result's
    /// types), or the one of the call whose arguments it is among, which it
    /// must fit. An argument read from a local is checked against it: the
    /// local's closures were made for its own.
    pub fn call_tuple_bundle(&mut self, f: &FnDecl, args: &[salvo_core::ir::Expr], ret: &Ty) -> Result<Option<TupleBundle>, &'static str> {
        let tys: Vec<&Ty> = args.iter().map(|a| &a.ty).chain(std::iter::once(ret)).collect();
        let own = match self.tuple_bundle(&tys) {
            Some(Ok(b)) => Some(b),
            Some(Err(why)) => return Err(why),
            None => None,
        };
        let b = match (self.f.call_tuple.clone().or_else(|| self.f.tuple_scope.clone()), own) {
            (Some(outer), Some(b)) if b.roots.iter().all(|r| outer.roots.contains(r)) => Some(outer),
            (Some(_), Some(_)) => return Err("it is among the arguments of a call over other roots"),
            (Some(outer), None) => Some(outer),
            (None, b) => b,
        };
        let Some(b) = b else { return Ok(None) };
        if self.bundled_fn(f) && self.f.tuple_scope.as_ref() != Some(&b) {
            if self.f.bundle.is_some() {
                return Err("it is called where another bundle is in scope (a generic fn's, or a callback's of a call over iterators)");
            }
            if self.f.kept_closure {
                return Err("the call is in a kept closure, which would hold the roots");
            }
        }
        for a in args {
            if let salvo_core::ir::ExprKind::Read { place, .. } = &super::body::peel_wrappers(a).kind {
                if self.f.tuple_made.get(&place.root.0).is_some_and(|made| *made != b.roots) {
                    return Err("an argument was made over other roots");
                }
            }
        }
        Ok(Some(b))
    }
}
