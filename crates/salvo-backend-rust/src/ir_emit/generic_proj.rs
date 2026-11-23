//! [rs-generic-proj] The calls whose type variables bind a projection or a
//! type with roots where the callee writes no slot over them. The checker
//! accepts them (a type variable binds any type), and Kotlin runs them; the
//! Rust backend has no rendering for a generic body holding a projection it
//! was not handed the root of yet, so it refuses exactly these calls until
//! call-site callbacks are rendered.
//!
//! Computed from the IR alone: the call's type arguments, the callee's
//! parameter types, implicit parameters and result, the slots the callee's
//! signature writes over its variables (`ir::sig::slot_over`) and the
//! enclosing fn's (a slotted body's own `T` may be a projection), and the
//! structs' roots.

use std::collections::HashSet;

use salvo_core::ir::sig::{self, Sig};
use salvo_core::ir::{Param, TypeParam};
use salvo_core::Ty;

use super::Shared;

/// What a callee shows the predicate: its type parameters, its parameters
/// (effect instances dropped), how many trailing ones are implicit, its
/// result, and its signature with its slots.
pub(crate) struct CalleeSig<'a> {
    pub type_params: &'a [TypeParam],
    pub params: &'a [Param],
    pub implicit_params: usize,
    pub ret: &'a Ty,
    pub slotted: Sig<'a>,
}

impl<'p> Shared<'p> {
    /// [rs-generic-proj] The first of the callee's type variables, with its
    /// binding, that this call binds to what the Rust backend cannot render
    /// in a generic body: a projection (or a value holding one) the callee
    /// holds, or a type with roots at a variable no slot is written over.
    /// `own_proj` is the enclosing fn's slotted type variables.
    pub(crate) fn generic_proj_unsupported(&self, f: &CalleeSig<'_>, type_args: &[Ty], own_proj: &HashSet<String>) -> Option<(String, Ty)> {
        if type_args.len() != f.type_params.len() {
            return None;
        }
        let implicit_from = f.params.len().saturating_sub(f.implicit_params);
        let bare = |t: &Ty, v: &str| matches!(t.strip_quals(), Ty::Var(n) if n == v);
        // As the checker read the written signature: a value parameter and
        // the result mention `T` outside fn types, an implicit inside its
        // own fn type too; the variadic tail mentions nothing.
        let held = |v: &str| {
            let lent = f.params[..implicit_from].iter().any(|p| !p.variadic && bare(&p.ty, v));
            f.params.iter().enumerate().filter(|(_, p)| !p.variadic).any(|(i, p)| {
                if i >= implicit_from { !lent && implicit_mentions(&p.ty, v) } else { !bare(&p.ty, v) && mentions(&p.ty, v) }
            }) || mentions(f.ret, v)
        };
        for (tp, ty) in f.type_params.iter().zip(type_args) {
            if tp.effect || ty.is_unknown() || sig::slot_over(f.slotted, &tp.name) {
                continue;
            }
            let refused = if held(&tp.name) { self.is_or_holds_projection(ty, own_proj) } else { self.declares_roots(ty) };
            if refused {
                return Some((tp.name.clone(), ty.clone()));
            }
        }
        None
    }

    /// Whether `ty` is a struct type declaring roots.
    fn declares_roots(&self, ty: &Ty) -> bool {
        let Ty::Named { name, roots, .. } = ty.strip_quals() else { return false };
        !roots.is_empty() || self.struct_decl(name).is_some_and(|d| d.fields.iter().any(|f| !sig::field_root_slots(d, f).is_empty()))
    }

    /// Whether `ty` is, or holds, a projection: a `proj`/`ref` qualifier
    /// anywhere outside a fn type (a fn value holds none by its type here), a view struct (one declaring roots, or
    /// with a field holding a projection, however deep), or a slotted type
    /// variable of the enclosing fn.
    fn is_or_holds_projection(&self, ty: &Ty, own_proj: &HashSet<String>) -> bool {
        self.holds_projection_in(ty, own_proj, &mut Vec::new())
    }

    fn holds_projection_in(&self, ty: &Ty, own_proj: &HashSet<String>, seen: &mut Vec<String>) -> bool {
        match ty {
            Ty::Var(v) | Ty::RootedVar { name: v, .. } => own_proj.contains(v),
            Ty::Qualified { quals, base } => quals.iter().any(|q| salvo_core::types::is_proj_name(&q.name)) || self.holds_projection_in(base, own_proj, seen),
            Ty::Named { name, roots, args } => {
                if !roots.is_empty() || args.iter().any(|a| self.holds_projection_in(a, own_proj, seen)) {
                    return true;
                }
                if args.is_empty() && own_proj.contains(name) {
                    return true;
                }
                if seen.contains(name) {
                    return false;
                }
                seen.push(name.clone());
                let Some(d) = self.struct_decl(name) else { return false };
                d.fields.iter().any(|f| !sig::field_root_slots(d, f).is_empty() || self.holds_projection_in(&f.ty, &HashSet::new(), seen))
            }
            Ty::Union(arms) | Ty::Tuple(arms) => arms.iter().any(|a| self.holds_projection_in(a, own_proj, seen)),
            Ty::Array(e) => self.holds_projection_in(e, own_proj, seen),
            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) => false,
            _ => false,
        }
    }
}

/// Whether `t` mentions the type variable `v` outside fn types.
fn mentions(t: &Ty, v: &str) -> bool {
    match t {
        Ty::Var(n) | Ty::RootedVar { name: n, .. } => n == v,
        Ty::Named { name, args, .. } => (name == v && args.is_empty()) || args.iter().any(|a| mentions(a, v)),
        Ty::Qualified { quals, base } => mentions(base, v) || quals.iter().any(|q| q.args.iter().any(|a| mentions(a, v))),
        Ty::Union(xs) | Ty::Tuple(xs) => xs.iter().any(|x| mentions(x, v)),
        Ty::Array(e) => mentions(e, v),
        _ => false,
    }
}

/// An implicit's type mentions `v` in its own fn type's parameters and
/// result too (`?to_str: (x: T) -> Str`, a group's `?Next<It, T>`).
fn implicit_mentions(t: &Ty, v: &str) -> bool {
    match t.strip_quals() {
        Ty::Fn { params, ret, .. } => params.iter().any(|p| implicit_mentions(p, v)) || implicit_mentions(ret, v),
        _ => mentions(t, v),
    }
}
