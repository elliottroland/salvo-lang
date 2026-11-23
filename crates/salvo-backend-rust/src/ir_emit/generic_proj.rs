//! [rs-generic-proj] The calls whose type variables bind a projection or a
//! type with roots where the callee writes no slot over them. The checker
//! accepts them (a type variable binds any type), and Kotlin runs them.
//! `Shared::generic_proj_vars` finds them; `ModuleEmitter::free_plan`
//! renders a Salvo fn's call where each such variable is the position or
//! the borrow the caller holds, with each fn value over a position built at
//! the call over it (`free_callbacks`, RUST_RENDERING.md §2.1, §3); every
//! other such call is refused.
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

use salvo_core::ir::{Expr, ExprKind, FnDecl, FnKind, PassMode};

use super::decls::fn_ty_param_mode;
use super::paths::Handle;
use super::{ModuleEmitter, Shared};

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
        self.generic_proj_vars(f, type_args, own_proj).into_iter().next()
    }

    /// [rs-generic-proj] Every one of the callee's type variables, with its
    /// binding, that `generic_proj_unsupported` reads (in order).
    pub(crate) fn generic_proj_vars(&self, f: &CalleeSig<'_>, type_args: &[Ty], own_proj: &HashSet<String>) -> Vec<(String, Ty)> {
        let mut out = Vec::new();
        if type_args.len() != f.type_params.len() {
            return out;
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
                out.push((tp.name.clone(), ty.clone()));
            }
        }
        out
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

/// [rs-generic-proj] A free variable a call holds as positions
/// (RUST_RENDERING.md §2.1): its type parameter, the container its
/// positions index, and the element they resolve to there.
#[derive(Clone, Debug)]
pub struct FreePos {
    pub var: String,
    pub ti: usize,
    pub root: Handle,
    pub elem: Ty,
}

/// [rs-generic-proj] How a call-site callback over a position is built
/// (RUST_RENDERING.md §3.1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CbKind {
    /// A lambda, rendered over the position: its parameter is a handle.
    Lambda,
    /// A fn by name, a local or an implicit fill, wrapped where it is.
    Wrap,
    /// A fn value computed by an expression: evaluated in its place in
    /// the argument order, and wrapped.
    Computed,
}

/// [rs-generic-proj] A fn value argument over a position variable.
#[derive(Clone, Debug)]
pub struct FreeCb {
    pub idx: usize,
    pub kind: CbKind,
}

/// [rs-generic-proj] How a call binding free variables to positions is
/// rendered: the variables, the arguments passed as the position of the
/// handle they are (`&h`), the lists of positions passed as they are, and
/// the callbacks.
#[derive(Clone, Debug, Default)]
pub struct FreePlan {
    pub pos: Vec<FreePos>,
    pub handles: Vec<(usize, String)>,
    pub lists: Vec<usize>,
    pub cbs: Vec<FreeCb>,
    /// Projection arguments at a bare lent variable held as a borrow
    /// (`&X`): lent one deeper, as the representation (`&&X`).
    pub deeper: Vec<usize>,
    /// Arguments at a written top-level slot, passed as their positions by
    /// `top_slot_args`.
    pub at_slots: Vec<usize>,
}

/// [rs-generic-proj] Why a call binding a free variable to a projection
/// is refused.
#[derive(Clone, Debug)]
pub enum FreeRefusal {
    /// What the backend does not render yet (the variable and its binding).
    Unsupported(String, Ty),
    /// A borrow beside positions (the variable).
    TwoReps(String),
}

/// A lent list parameter holding `v` as its element (`List<T>`,
/// `Mut List<Mut T>`).
fn list_of(t: &Ty, v: &str) -> bool {
    matches!(t.strip_quals(), Ty::Named { name, args, .. } if name == "List" && args.len() == 1 && !args[0].is_proj() && super::rooted::is_bare_var(&args[0], v))
}

/// The bare variable `v` (`T`, `Mut T`), no projection or option.
pub(crate) fn bare_plain(t: &Ty, v: &str) -> bool {
    !t.is_proj() && !t.has_none_arm() && super::rooted::is_bare_var(t, v)
}

/// Whether `t` writes through `v`: `Mut T`, `T` under a `Mut` element, or a
/// fn type's `(x: Mut T)`.
fn writes_var(t: &Ty, v: &str) -> bool {
    match t {
        Ty::Qualified { quals, base } => (quals.iter().any(|q| q.name == "Mut") && super::rooted::is_bare_var(base, v)) || writes_var(base, v),
        Ty::Named { args, .. } | Ty::Union(args) | Ty::Tuple(args) => args.iter().any(|a| writes_var(a, v)),
        Ty::Array(e) => writes_var(e, v),
        Ty::Fn { params, .. } => params.iter().any(|p| writes_var(p, v)),
        _ => false,
    }
}

/// Whether a fn type mentioning `v` occurs in `t` (a kept callback).
fn holds_fn_over(t: &Ty, v: &str) -> bool {
    match t {
        Ty::Fn { .. } => super::rooted::mentions(t, v),
        Ty::Qualified { base, .. } => holds_fn_over(base, v),
        Ty::Named { args, .. } | Ty::Union(args) | Ty::Tuple(args) => args.iter().any(|a| holds_fn_over(a, v)),
        Ty::Array(e) => holds_fn_over(e, v),
        _ => false,
    }
}

/// A binding the position rendering takes: a projection (`proj`/`ref`,
/// with or without `Mut`) of a struct or other non-scalar named type.
fn simple_proj(b: &Ty) -> bool {
    let Ty::Qualified { quals, base } = b else { return false };
    quals.iter().any(|q| salvo_core::types::is_proj_name(&q.name)) && quals.iter().all(|q| salvo_core::types::is_proj_name(&q.name) || q.name == "Mut") && matches!(base.as_ref(), Ty::Named { .. }) && !super::is_copy_ty(base)
}

/// The element a projection binding resolves to: the binding without its
/// projection qualifiers (`proj(squad) Mut Player` is `Mut Player`).
pub(crate) fn elem_of(b: &Ty) -> Ty {
    let Ty::Qualified { quals, base } = b else { return b.clone() };
    let qs: Vec<salvo_core::types::Qual> = quals.iter().filter(|q| !salvo_core::types::is_proj_name(&q.name)).cloned().collect();
    if qs.is_empty() { base.as_ref().clone() } else { Ty::Qualified { quals: qs, base: base.clone() } }
}

/// The locals (Rust names) the projection links in `t` name.
fn collect_link_roots(t: &Ty, out: &mut Vec<String>) {
    match t {
        Ty::Qualified { quals, base } => {
            for q in quals {
                for l in &q.links {
                    if let Ty::Link(rs) = l {
                        for r in rs {
                            if let Ty::ValueRef { path, .. } = r {
                                out.push(super::body::rs_local(path.split('.').next().unwrap_or(path)));
                            }
                        }
                    }
                }
            }
            collect_link_roots(base, out);
        }
        Ty::Named { args, .. } | Ty::Union(args) | Ty::Tuple(args) => args.iter().for_each(|a| collect_link_roots(a, out)),
        Ty::Array(e) => collect_link_roots(e, out),
        _ => {}
    }
}

/// Whether `e` mentions the local whose Rust name is `root`.
fn expr_mentions(e: &Expr, root: &str) -> bool {
    let mut hit = false;
    super::body::walk_expr(e, &mut |_| {}, &mut |x| match &x.kind {
        ExprKind::Read { place, .. } if super::body::rs_local(&place.root.0) == root => hit = true,
        ExprKind::FnValue(salvo_core::ir::FnRef::Local(l)) if super::body::rs_local(&l.0) == root => hit = true,
        _ => {}
    });
    hit
}

impl<'a, 'p> ModuleEmitter<'a, 'p> {
    /// [rs-generic-proj] How a call of `f` renders the free variables
    /// `flagged` binds to projections (RUST_RENDERING.md §2.1, §3): each is
    /// the position where an argument holds it as positions or the
    /// signature writes it, and otherwise rendered as the caller holds it.
    /// `pos_args` are the lists of positions among the arguments.
    pub(crate) fn free_plan(&mut self, f: &FnDecl, flagged: &[(String, Ty)], args: &[Expr], pos_args: &[Option<String>], e_ty: &Ty) -> Result<FreePlan, FreeRefusal> {
        let first = || FreeRefusal::Unsupported(flagged[0].0.clone(), flagged[0].1.clone());
        if f.kind != FnKind::Plain || f.body.is_none() || self.s.is_locator(f) || self.stores_callbacks_pub(f) || !self.rooted_vars(f).is_empty() || self.bundle_vars_of(f).is_some() || !self.hidden_roots(f).is_empty() {
            return Err(first());
        }
        let tys: Vec<Ty> = f.params.iter().map(|p| self.s.unalias(&p.ty)).collect();
        let mut plan = FreePlan::default();
        // Variables with no argument holding them, bound to a writable
        // projection: positions in the root their link names.
        let mut linked: Vec<(String, usize, Ty)> = Vec::new();
        for (v, b) in flagged {
            let unsupported = || FreeRefusal::Unsupported(v.clone(), b.clone());
            let Some(ti) = f.type_params.iter().position(|t| &t.name == v) else { return Err(unsupported()) };
            if self.s.declares_roots(b) || !simple_proj(b) {
                return Err(unsupported());
            }
            let mut root: Option<Handle> = None;
            let mut borrow = false;
            let mut position = false;
            let mut adapt: Vec<(usize, Handle, String)> = Vec::new();
            let mut lists = Vec::new();
            let mut deeper = Vec::new();
            for (i, (p, t)) in f.params.iter().zip(&tys).enumerate().skip(f.effect_params) {
                if matches!(t.strip_quals(), Ty::Fn { .. }) || !super::rooted::mentions(t, v) {
                    continue;
                }
                if p.variadic || i >= args.len() {
                    return Err(unsupported());
                }
                if list_of(t, v) && p.mode != PassMode::Moved {
                    match pos_args.get(i).cloned().flatten().and_then(|l| self.f.pos_lists.get(&l).cloned()) {
                        Some(h) => {
                            let h = self.norm_handle(h);
                            if !self.same_root(&mut root, h) {
                                return Err(unsupported());
                            }
                            position = true;
                            lists.push(i);
                        }
                        None if pos_args.get(i).is_some_and(|l| l.is_some()) => return Err(unsupported()),
                        None => borrow = true,
                    }
                } else if bare_plain(t, v) && p.mode != PassMode::Moved {
                    match self.index_handle(&args[i]) {
                        Some((h, code)) => adapt.push((i, h, code)),
                        None => {
                            borrow = true;
                            if self.s.holds_proj(&args[i].ty) {
                                deeper.push(i);
                            }
                        }
                    }
                } else {
                    return Err(unsupported());
                }
            }
            let writes = tys.iter().skip(f.effect_params).any(|t| writes_var(t, v));
            // The result: a list of the positions the caller holds as one,
            // or of what it holds as borrows.
            let mut ret_borrow = false;
            if super::rooted::mentions(&f.ret, v) {
                if !list_of(&f.ret, v) || holds_fn_over(&f.ret, v) {
                    return Err(unsupported());
                }
                if super::body::is_pos_list(e_ty) {
                    position = true;
                } else {
                    ret_borrow = true;
                }
            }
            if !(position || writes) {
                // Rendered as the caller holds it: a borrow, as before.
                if !adapt.is_empty() {
                    return Err(unsupported());
                }
                if !borrow && !ret_borrow && b.quals().iter().any(|q| q.name == "Mut") {
                    linked.push((v.clone(), ti, b.clone()));
                }
                plan.deeper.extend(deeper);
                continue;
            }
            if borrow || ret_borrow {
                return Err(FreeRefusal::TwoReps(v.clone()));
            }
            for (i, h, code) in adapt {
                let h = self.norm_handle(h);
                if !self.same_root(&mut root, h) {
                    return Err(unsupported());
                }
                plan.handles.push((i, code));
            }
            let Some(root) = root else {
                if b.quals().iter().any(|q| q.name == "Mut") || writes || position {
                    linked.push((v.clone(), ti, b.clone()));
                    continue;
                }
                return Err(unsupported());
            };
            plan.lists.extend(lists);
            plan.pos.push(FreePos { var: v.clone(), ti, root, elem: elem_of(b) });
        }
        // A variable met only in fn types and the result takes the root of
        // the position its link names.
        for (v, ti, b) in linked {
            let link = b.quals().iter().find(|q| salvo_core::types::is_proj_name(&q.name)).and_then(|q| q.links.first().cloned());
            let name = match link {
                Some(Ty::Link(rs)) => match rs.as_slice() {
                    [Ty::ValueRef { path, .. }] if !path.contains('.') => super::body::rs_local(path),
                    _ => return Err(FreeRefusal::Unsupported(v, b)),
                },
                _ => return Err(FreeRefusal::Unsupported(v, b)),
            };
            let Some(root) = plan.pos.iter().find(|p| p.root.steps.is_empty() && p.root.root == name).map(|p| p.root.clone()) else {
                return Err(FreeRefusal::Unsupported(v, b));
            };
            plan.pos.push(FreePos { var: v, ti, root, elem: elem_of(&b) });
        }
        Ok(plan)
    }

    /// Whether a value of type `t` may hold a borrow into the local
    /// `root`: a projection whose links name it, or one whose links name
    /// no local (conservatively).
    fn borrows_root(&self, t: &Ty, root: &str) -> bool {
        if !self.s.holds_proj(t) {
            return false;
        }
        let mut named = Vec::new();
        collect_link_roots(t, &mut named);
        named.is_empty() || named.iter().any(|n| n == root)
    }

    /// The root of the handle `local` is, if it is one.
    fn handle_root(&self, local: &str) -> Option<String> {
        match self.handle_of(local) {
            Some(super::paths::HandleBinding::Total(h)) => Some(h.root),
            Some(super::paths::HandleBinding::Optional { prefix, .. }) => Some(prefix.root),
            None => None,
        }
    }

    /// Whether `h` is the root positions so far are in (taking it when
    /// none is yet).
    fn same_root(&mut self, root: &mut Option<Handle>, h: Handle) -> bool {
        match root {
            Some(r) => {
                let (a, b) = (self.render_path(&r.root.clone(), &r.steps.clone(), false), self.render_path(&h.root, &h.steps, false));
                a == b
            }
            None => {
                *root = Some(h);
                true
            }
        }
    }

    /// [rs-generic-proj] The call's fn values over `plan`'s position
    /// variables (RUST_RENDERING.md §3.1), and whether the closures it
    /// builds over their roots meet another use of those roots (§7 clause
    /// 3, over-approximated): answers the variable a refusal names.
    pub(crate) fn free_callbacks(&mut self, f: &FnDecl, args: &[Expr], plan: &mut FreePlan) -> Result<(), String> {
        let vars: Vec<String> = plan.pos.iter().map(|p| p.var.clone()).collect();
        let over = |t: &Ty| vars.iter().find(|v| super::rooted::mentions(t, v)).cloned();
        if let Some(v) = vars.iter().find(|v| holds_fn_over(&f.ret, v)) {
            return Err(v.clone());
        }
        let mut writing: Vec<String> = Vec::new();
        for (i, p) in f.params.iter().enumerate().skip(f.effect_params) {
            let t = self.s.unalias(&p.ty);
            let Ty::Fn { params: fps, ret: fret, .. } = t.strip_quals() else { continue };
            let Some(v) = over(&t) else { continue };
            if p.mode != PassMode::Lent || p.variadic || i >= args.len() {
                return Err(v);
            }
            for (j, fp) in fps.iter().enumerate() {
                if over(fp).is_none() {
                    continue;
                }
                if !vars.iter().any(|v| bare_plain(fp, v)) {
                    return Err(v);
                }
                match fn_ty_param_mode(t.strip_quals(), j) {
                    PassMode::Moved => return Err(v),
                    PassMode::LentMut => writing.push(v.clone()),
                    PassMode::Lent => {}
                }
            }
            let x = super::body::peel_wrappers(&args[i]);
            let kind = match &x.kind {
                ExprKind::Lambda { .. } => CbKind::Lambda,
                ExprKind::FnValue(_) => CbKind::Wrap,
                ExprKind::Read { place, .. } if place.steps.is_empty() => CbKind::Wrap,
                _ => CbKind::Computed,
            };
            if over(fret).is_some() && !(kind == CbKind::Lambda && vars.iter().any(|v| bare_plain(fret, v))) {
                return Err(v);
            }
            plan.cbs.push(FreeCb { idx: i, kind });
        }
        // [rs-generic-proj] Captures (§7 clause 3): a callback over a
        // position captures its root, writably when it writes the element.
        // Positions hold no borrow; an owned argument is evaluated before
        // the callbacks are built.
        let mut roots: Vec<(String, Vec<String>)> = Vec::new();
        for p in &plan.pos {
            match roots.iter_mut().find(|(r, _)| *r == p.root.root) {
                Some((_, vs)) => vs.push(p.var.clone()),
                None => roots.push((p.root.root.clone(), vec![p.var.clone()])),
            }
        }
        for (root, vs) in roots {
            let cbs: Vec<usize> = plan
                .cbs
                .iter()
                .filter(|c| {
                    let t = self.s.unalias(&f.params[c.idx].ty);
                    vs.iter().any(|v| super::rooted::mentions(&t, v))
                })
                .map(|c| c.idx)
                .collect();
            if cbs.is_empty() {
                continue;
            }
            // A callback lambda's by-name captures: one written that is the
            // root or a handle into it writes the root; one whose value
            // borrows it reaches it from inside the closure.
            let mut writes = vs.iter().any(|v| writing.contains(v));
            let mut inner_reach = false;
            for &j in &cbs {
                // A local fn value's captures are not seen here: it may
                // hold a borrow of the root.
                let x = super::body::peel_wrappers(&args[j]);
                if matches!(&x.kind, ExprKind::FnValue(salvo_core::ir::FnRef::Local(_))) || matches!(&x.kind, ExprKind::Read { .. }) {
                    inner_reach = true;
                }
                let ExprKind::Lambda { captures, .. } = &x.kind else { continue };
                for c in captures {
                    let name = super::body::rs_local(&c.local.0);
                    let handle = self.handle_root(&c.local.0);
                    let into_root = name == root || handle.as_deref() == Some(root.as_str()) || self.f.pos_lists.get(&c.local.0).is_some_and(|h| h.root == root);
                    if c.mutable && into_root {
                        writes = true;
                    }
                    if handle.is_none() && name != root && self.f.tys.get(&c.local.0).is_some_and(|t| self.borrows_root(t, &root)) {
                        inner_reach = true;
                    }
                }
            }
            if writes && (cbs.len() > 1 || inner_reach) {
                return Err(vs[0].clone());
            }
            for (j, x) in args.iter().enumerate() {
                if cbs.contains(&j) || plan.lists.contains(&j) || plan.at_slots.contains(&j) || plan.handles.iter().any(|(i, _)| *i == j) {
                    continue;
                }
                let mode = f.params.get(j).map(|p| p.mode).unwrap_or(PassMode::Lent);
                let x = super::body::peel_wrappers(x);
                let (reaches, takes) = match &x.kind {
                    ExprKind::Read { place, .. } => {
                        let at = super::body::rs_local(&place.root.0) == root;
                        let through = self.handle_root(&place.root.0).as_deref() == Some(root.as_str());
                        (at || through || self.borrows_root(&x.ty, &root), (at || through) && mode != PassMode::Lent)
                    }
                    ExprKind::Lambda { captures, .. } => {
                        let at = expr_mentions(x, &root) || captures.iter().any(|c| self.handle_root(&c.local.0).as_deref() == Some(root.as_str()) || self.f.tys.get(&c.local.0).is_some_and(|t| self.borrows_root(t, &root)));
                        (at, at)
                    }
                    _ => (self.borrows_root(&x.ty, &root), false),
                };
                if (writes && reaches) || takes {
                    return Err(vs[0].clone());
                }
            }
        }
        Ok(())
    }
}
