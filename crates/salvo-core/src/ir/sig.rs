//! [proj-root-slot] [proj-anchor] What a signature says about roots, read off
//! the IR's types: which type variable a slot sits over, which parameter a
//! handle or a view is anchored in, and which parameters a result is lent
//! from. Each is a Salvo fact about one signature; how a backend groups
//! slots into hidden parameters is its own business.

use crate::types::{is_proj_name, link_roots, slots_over_vars, Ty};
use crate::types::UnionForm;

use super::nodes::{Field, FnDecl, Member, Param, StructDecl};

/// The parts of a signature these facts read: a fn's or an effect member's.
#[derive(Clone, Copy)]
pub struct Sig<'a> {
    /// Effect instances first, then the declared parameters, then the
    /// implicit ones.
    pub params: &'a [Param],
    pub effect_params: usize,
    pub implicit_params: usize,
    pub ret: &'a Ty,
}

impl<'a> Sig<'a> {
    pub fn of(f: &'a FnDecl) -> Self {
        Sig { params: &f.params, effect_params: f.effect_params, implicit_params: f.implicit_params, ret: &f.ret }
    }

    pub fn of_member(m: &'a Member) -> Self {
        Sig { params: &m.params, effect_params: 0, implicit_params: m.implicit_params, ret: &m.ret }
    }

    /// The declared parameters, by index into `params`.
    fn declared(&self) -> std::ops::Range<usize> {
        self.effect_params.min(self.params.len())..self.params.len().saturating_sub(self.implicit_params)
    }

    /// The index of the declared parameter called `name`.
    fn declared_named(&self, name: &str) -> Option<usize> {
        self.declared().find(|&i| self.params[i].local.0 == name)
    }

    fn tys(&self) -> Vec<&'a Ty> {
        self.params.iter().map(|p| &p.ty).chain(std::iter::once(self.ret)).collect()
    }
}

/// [proj-root-slot] Whether the signature writes a root slot over the type
/// variable `var`: `var in ?s`, the innermost projection over it written
/// with slots only, none of them a struct's root
/// ([`slots_over_vars`]); or `var(?i)`, a rooted variable.
pub fn slot_over(sig: Sig<'_>, var: &str) -> bool {
    let tys = sig.tys();
    slots_over_vars(&tys).iter().any(|(_, v)| v == var) || tys.iter().any(|t| has_rooted_var(t, var))
}

fn has_rooted_var(t: &Ty, var: &str) -> bool {
    match t.walk_form() {
        UnionForm::One(Ty::RootedVar { name, .. }) => name == var,
        UnionForm::One(Ty::Qualified { quals, base }) => has_rooted_var(base, var) || quals.iter().any(|q| q.args.iter().any(|a| has_rooted_var(a, var))),
        UnionForm::One(Ty::Named { args, .. }) | UnionForm::Arms(args) | UnionForm::One(Ty::Tuple(args)) => args.iter().any(|a| has_rooted_var(a, var)),
        UnionForm::One(Ty::Array(e)) => has_rooted_var(e, var),
        UnionForm::One(Ty::Fn { params, ret, .. }) => params.iter().any(|p| has_rooted_var(p, var)) || has_rooted_var(ret, var),
        _ => false,
    }
}

/// The one plain name a link names: a single place that is a whole
/// variable (no field path), not a slot.
fn bare_name(link: &Ty) -> Option<&str> {
    match link_roots(link) {
        [Ty::ValueRef { path, .. }] if !path.contains('.') => Some(path),
        _ => None,
    }
}

/// [proj-anchor] The handle parameters and the container parameter each
/// names: `a: Mut T in c` is `(a, c)` (indices into `params`). A slot
/// (`Mut T in ?r`) is the caller's root, no anchor.
pub fn ref_anchors(sig: Sig<'_>) -> Vec<(usize, usize)> {
    sig.declared()
        .filter_map(|i| {
            let c = ref_anchor(&sig.params[i].ty)?;
            Some((i, sig.declared_named(c)?))
        })
        .collect()
}

/// The container a handle type names: its `ref` qualifier's one root.
fn ref_anchor(t: &Ty) -> Option<&str> {
    let Ty::Qualified { quals, .. } = t else { return None };
    let q = quals.iter().find(|q| q.name == "ref")?;
    match q.links.as_slice() {
        [l] => bare_name(l),
        _ => None,
    }
}

/// [proj-anchor] The views anchored by a root written on their struct, and
/// the parameter each root names: `w: Window<T>(d)` is `(w, d)` (indices
/// into `params`). A handle is no view; a parameter naming itself, or a
/// root naming no declared parameter, anchors nothing.
pub fn view_anchors(sig: Sig<'_>) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for i in sig.declared() {
        let p = &sig.params[i];
        if ref_anchor(&p.ty).is_some() {
            continue;
        }
        let Ty::Named { roots, .. } = p.ty.strip_quals() else { continue };
        for l in roots {
            let Some(n) = bare_name(l).filter(|n| *n != p.local.0) else { continue };
            if let Some(k) = sig.declared_named(n) {
                out.push((i, k));
            }
        }
    }
    out
}

/// [proj-root-slot] [fn-type-roots] The parameters a result struct's
/// written roots name, one per root slot in order (`-> Pair<T, U>(xs, ys)`
/// is the indices of `xs` and `ys`; `-> List<Window<T>(d)>` reads through
/// type arguments); empty when the result is a projection, names none, or
/// names a root that is no parameter.
pub fn ret_roots(sig: Sig<'_>) -> Vec<usize> {
    let names: Vec<Option<&str>> = sig.params.iter().map(|p| Some(p.local.0.as_str())).collect();
    result_root_params(&crate::types::name_root_params(sig.ret, &names))
}

/// [fn-type-roots] The parameters a fn type's result struct's roots name,
/// one per root slot in order (`(a: X, b: Y) -> Pair<T, U>(a, b)` is `[0,
/// 1]`), as [`ret_roots`] reads a declared fn's; empty as there.
pub fn fn_ty_ret_roots(ret: &Ty) -> Vec<usize> {
    result_root_params(ret)
}

fn result_root_params(t: &Ty) -> Vec<usize> {
    fn walk(t: &Ty) -> Option<Vec<usize>> {
        match t.walk_form() {
            UnionForm::One(Ty::Qualified { quals, base }) => match quals.iter().find(|q| is_proj_name(&q.name)) {
                Some(q) => Some(q.links.first().and_then(params_of).unwrap_or_default()),
                None => walk(base),
            },
            UnionForm::One(Ty::Named { roots, args, .. }) if roots.is_empty() => args.iter().find_map(walk),
            UnionForm::One(Ty::Named { roots, .. }) => Some(roots.iter().map(params_of).collect::<Option<Vec<Vec<usize>>>>().map(|v| v.concat()).unwrap_or_default()),
            UnionForm::Arms(arms) if arms.len() == 2 && arms.iter().any(Ty::is_none_ty) => arms.iter().find(|a| !a.is_none_ty()).and_then(walk),
            UnionForm::One(Ty::Array(e)) => walk(e),
            _ => None,
        }
    }
    fn params_of(l: &Ty) -> Option<Vec<usize>> {
        link_roots(l)
            .iter()
            .map(|r| match r {
                Ty::RootParam(i) => Some(*i),
                _ => None,
            })
            .collect()
    }
    if t.quals().iter().any(|q| is_proj_name(&q.name)) {
        return Vec::new();
    }
    walk(t).unwrap_or_default()
}

/// [proj-root-slot] The struct's root slots `field` looks into, by index:
/// one for an `in a` field, and for a field holding a value of a struct
/// with roots (`Window<T>(a)`, `List<Pair<T, U>(a, b)>`) the slot each of
/// the held struct's roots names, in its order. Empty for a field that
/// names no root of its struct.
pub fn field_root_slots(s: &StructDecl, field: &Field) -> Vec<usize> {
    if s.roots.is_empty() {
        return Vec::new();
    }
    let mut names: Vec<&str> = Vec::new();
    field_root_names(&field.ty, &mut names);
    names.iter().filter_map(|n| s.roots.iter().position(|r| r == n)).collect()
}

/// The roots a field's type names, in its held struct's root order: its
/// outermost projection's, or a held struct's roots (each place of a root
/// that may be one of several), found through type arguments, optionals
/// and arrays (not through the arms of another union).
fn field_root_names<'t>(t: &'t Ty, out: &mut Vec<&'t str>) {
    let places = |l: &'t Ty, out: &mut Vec<&'t str>| {
        out.extend(link_roots(l).iter().filter_map(|r| match r {
            Ty::ValueRef { path, .. } => Some(path.as_str()),
            _ => None,
        }))
    };
    match t.walk_form() {
        UnionForm::One(Ty::Qualified { quals, base }) => match quals.iter().find(|q| is_proj_name(&q.name)) {
            Some(q) => {
                if let Some(l) = q.links.first() {
                    places(l, out);
                }
            }
            None => field_root_names(base, out),
        },
        UnionForm::One(Ty::Named { roots, args, .. }) => {
            let before = out.len();
            roots.iter().for_each(|l| places(l, out));
            if out.len() == before {
                args.iter().for_each(|a| field_root_names(a, out));
            }
        }
        UnionForm::Arms(arms) if arms.len() == 2 && arms.iter().any(Ty::is_none_ty) => arms.iter().for_each(|a| field_root_names(a, out)),
        UnionForm::One(Ty::Array(e)) => field_root_names(e, out),
        _ => {}
    }
}
