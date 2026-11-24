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
/// `Emitted T | Finished`.
pub fn is_step(t: &Ty) -> bool {
    let Ty::Fn { ret, .. } = t.strip_quals() else { return false };
    match ret.strip_quals() {
        Ty::Union(arms) => arms.iter().any(|a| matches!(a.strip_quals(), Ty::Named { name, .. } if name == "Finished")),
        Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => false,
        _ => false,
    }
}
