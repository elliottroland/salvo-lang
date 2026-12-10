//! [rs-view] A writable view on Rust is its **positions**: a struct holding
//! a `Mut X in d` field stores, for that field, the path from the view's
//! root to the field's place (`()` for the whole root, `(usize, usize)` for a
//! run of an array root), never a borrow. A fn taking a view receives its
//! root alongside, as a hidden parameter after the declared ones; a fn
//! answering a view answers positions in the parameter its result's root
//! names, so the caller's root is that argument. Every use of a view's
//! writable field resolves against the root: `w.deque.items[slot]` is
//! `__vr0_.items[slot]` inside a fn taking `w`, and `q.items[slot]` where the
//! caller's view looks into `q`.
//!
//! Kotlin needs none of it: a view there holds the object itself.

use std::collections::HashMap;

use salvo_core::ir::build::refs::storage;
use salvo_core::ir::sig;
use salvo_core::ir::{Expr, ExprKind, FnDecl, FnRef, Param, PassMode};
use salvo_core::types::Ty;

use super::body::{bare, Kind};
use super::paths::{Handle, PStep, PathTy, SStep};
use super::{ModuleEmitter, Shared};
use crate::messages;

/// Whether a field's type is a writable projection: a view's position.
pub fn writable_proj(t: &Ty) -> bool {
    t.is_proj() && t.quals().iter().any(|q| q.name == "Mut")
}

impl<'p> Shared<'p> {
    /// [rs-view] Whether the struct `name` is a writable view.
    pub fn is_view_struct(&self, name: &str) -> bool {
        self.view_structs.contains(name)
    }

    /// [rs-view] The view struct a type names, with its type arguments.
    pub fn view_of(&self, t: &Ty) -> Option<(String, Vec<Ty>)> {
        match t.strip_quals() {
            Ty::Named { name, args, .. } if self.is_view_struct(name) => Some((name.clone(), args.clone())),
            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => None,
            _ => None,
        }
    }

    /// [rs-view] The view a type holds: the view itself, an optional one, or
    /// a list's element. The outer value is a view of the same root, its
    /// positions plain data and the root alongside.
    pub fn view_in(&self, t: &Ty) -> Option<(String, Vec<Ty>)> {
        if let Some(v) = self.view_of(t) {
            return Some(v);
        }
        if t.has_none_arm() {
            if let [arm] = t.value_arms().as_slice() {
                return self.view_of(&storage(arm));
            }
        }
        let t = storage(t);
        match t.strip_quals() {
            Ty::Named { name, args, .. } if (name == "List" || name == "Array") && args.len() == 1 => self.view_of(&storage(&args[0])),
            Ty::Array(e) => self.view_of(&storage(e)),
            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => None,
            _ => None,
        }
    }

    /// [rs-view] [proj-root-slot] The root slots a field of the struct
    /// `name` looks into, in the order of the held struct's own slots (one
    /// for a writable field). A field naming no root of its struct looks
    /// into slot 0, every root of a view it holds included: a literal giving
    /// those roots different places is refused (`view_root_of`).
    pub fn field_slots(&self, name: &str, field: &str) -> Vec<usize> {
        let Some((d, f)) = self.struct_decl(name).and_then(|s| Some((s, s.fields.iter().find(|f| f.name == field)?))) else { return vec![0] };
        let root_slots = sig::field_root_slots(d, f);
        if !root_slots.is_empty() {
            return root_slots;
        }
        match self.view_in(&storage(&f.ty)) {
            Some((inner, _)) if !writable_proj(&f.ty) => vec![0; self.view_slot_count(&inner)],
            _ => vec![0],
        }
    }

    /// [rs-view] [proj-root-slot] How many roots a view struct looks into:
    /// one hidden root per root slot its writable fields (or held views)
    /// name.
    pub fn view_slot_count(&self, name: &str) -> usize {
        let Some(s) = self.struct_decl(name) else { return 1 };
        let n = s
            .fields
            .iter()
            .filter(|f| writable_proj(&f.ty) || self.view_in(&storage(&f.ty)).is_some())
            .flat_map(|f| self.field_slots(name, &f.name))
            .max()
            .map_or(1, |m| m + 1);
        n.max(1)
    }

    /// [rs-view] What keeps a view struct from rendering as positions, if
    /// anything: the struct's own shape, checked once at its declaration.
    pub fn view_shape_refusal(&self, name: &str) -> Option<&'static str> {
        let s = self.struct_decl(name)?;
        let n = self.view_slot_count(name);
        // Per root slot, the types its writable fields (and the roots of the
        // views held in its fields) give it.
        let mut roots: Vec<Vec<Ty>> = vec![Vec::new(); n];
        for f in s.fields.iter().filter(|f| writable_proj(&f.ty)) {
            let slots = self.field_slots(name, &f.name);
            let [k] = slots.as_slice() else {
                return Some("a view whose writable field looks into several roots");
            };
            roots[*k].push(storage(&f.ty));
        }
        for f in s.fields.iter().filter(|f| !writable_proj(&f.ty)) {
            let t = storage(&f.ty);
            if let Some((inner, _)) = self.view_in(&t) {
                if let Some(why) = self.view_shape_refusal(&inner) {
                    return Some(why);
                }
                let inner_roots = self.view_roots_at(&t)?;
                let slots = self.field_slots(name, &f.name);
                if slots.len() != inner_roots.len() {
                    return Some("a view holding a view whose roots its struct does not all name");
                }
                for (k, r) in slots.iter().zip(inner_roots) {
                    roots[*k].push(r);
                }
            }
        }
        if roots.iter().all(|r| r.is_empty()) {
            return None;
        }
        for slot in &roots {
            let Some(first) = slot.first() else {
                return Some("a view with a root slot that no writable field looks into");
            };
            if slot.iter().any(|r| r != first) {
                return Some("a view whose writable fields over one root have different types (one root seen two ways)");
            }
            if matches!(first, Ty::Var(_)) {
                return Some("a view whose writable field's type is a type parameter (its path from the root is not known)");
            }
        }
        if s.fields.iter().any(|f| !writable_proj(&f.ty) && self.view_in(&storage(&f.ty)).is_none() && self.holds_proj(&f.ty)) {
            return Some("a view holding a read-only projection beside its writable one");
        }
        None
    }

    /// [rs-view] The Salvo types of a view's roots at a use of the view
    /// type, one per root slot: its writable fields' type there, or the root
    /// of a view it holds, at the use's type arguments.
    pub fn view_roots_at(&self, t: &Ty) -> Option<Vec<Ty>> {
        let (name, args) = self.view_in(t)?;
        let s = self.struct_decl(&name)?;
        let subst: HashMap<String, Ty> = s.type_params.iter().map(|t| t.name.clone()).zip(args).collect();
        let mut out: Vec<Option<Ty>> = vec![None; self.view_slot_count(&name)];
        for f in &s.fields {
            let slots = self.field_slots(&name, &f.name);
            let ft = storage(&super::decls::subst_ty(&f.ty, &subst));
            if writable_proj(&f.ty) {
                if let Some(k) = slots.first() {
                    out[*k].get_or_insert(ft);
                }
            } else if self.view_in(&ft).is_some() {
                for (k, r) in slots.iter().zip(self.view_roots_at(&ft).unwrap_or_default()) {
                    out[*k].get_or_insert(r);
                }
            }
        }
        Some(out.into_iter().map(|t| t.unwrap_or(Ty::Unknown)).collect())
    }

    /// [rs-view] [proj-anchor] The (anchor type, root type) pair of each of
    /// the view parameter `i`'s anchored slots, in slot order, where the
    /// anchor is not of the slot's root type (`o: Mut Outer<T>` anchoring a
    /// `Window<T>(o)` over a deque in it): the path from the anchor to the
    /// root is then data the call passes. `None` for a slot whose anchor is
    /// the root itself.
    pub fn anchor_root_pairs(&self, f: &FnDecl, i: usize) -> Vec<Option<(Ty, Ty)>> {
        let anchors: Vec<usize> = sig::view_anchors(self.slotted.of_fn(f)).into_iter().filter(|(v, _)| *v == i).map(|(_, k)| k).collect();
        let roots = f.params.get(i).and_then(|p| self.view_roots_at(&p.ty)).unwrap_or_default();
        anchors
            .iter()
            .enumerate()
            .map(|(j, k)| {
                let a = storage(&f.params.get(*k)?.ty);
                let r = roots.get(j)?.clone();
                (a != r).then_some((a, r))
            })
            .collect()
    }

    /// [rs-view] Per root slot of a fn's view result, the (parameter type,
    /// root type) pair where the parameter the slot names is not a view and
    /// not of the root's type (`o: Mut Outer<T>` answering a `Window<T>(o)`
    /// over a deque in it): the result then carries the path from the
    /// parameter to its root (`__root{k}_`).
    pub fn ret_root_pairs(&self, f: &FnDecl) -> Vec<Option<(Ty, Ty)>> {
        let Some((name, _)) = self.view_of(&f.ret) else { return Vec::new() };
        let Some(ps) = ret_slot_params(self, f, &name) else { return Vec::new() };
        let roots = self.view_roots_at(&f.ret).unwrap_or_default();
        ps.iter()
            .enumerate()
            .map(|(k, p)| {
                let pty = &f.params.get(*p)?.ty;
                if self.view_in(pty).is_some() {
                    return None;
                }
                let (a, r) = (storage(pty), roots.get(k)?.clone());
                (a != r && r != Ty::Unknown).then_some((a, r))
            })
            .collect()
    }

    /// [rs-view] The parameter a fn type's view result looks into, whole:
    /// the one its contract lends (`(d: Mut Deque<T>) -> Window<T>(d)`), or
    /// its one borrowed parameter. `None` when the type answers no view or
    /// names no one parameter.
    pub fn fn_ty_view_result_param(&self, t: &Ty) -> Option<usize> {
        let t = self.unalias(t);
        let Ty::Fn { params, ret, contract, .. } = t.strip_quals() else { return None };
        self.view_in(ret)?;
        let lent: Vec<usize> = contract.iter().flatten().enumerate().filter(|(_, c)| c.lent).map(|(i, _)| i).collect();
        if let [k] = lent.as_slice() {
            return Some(*k);
        }
        let borrowed: Vec<usize> = params.iter().enumerate().filter(|(_, p)| !super::is_copy_ty(p)).map(|(i, _)| i).collect();
        match borrowed.as_slice() {
            [k] => Some(*k),
            _ => None,
        }
    }

    /// [rs-view] [fn-type-roots] The parameters a fn type's view result
    /// looks into, one per root slot: for a view over one root, the one
    /// `fn_ty_view_result_param` names; for a view over several, the
    /// parameter each root slot names (`(a: X, b: Y) -> Pair<T, U>(a, b)`
    /// is `[0, 1]`), each borrowed and none a view. `None` when the type
    /// answers no view or a slot names no such parameter.
    pub fn fn_ty_view_result_params(&self, t: &Ty) -> Option<Vec<usize>> {
        let t = self.unalias(t);
        let Ty::Fn { params, ret, .. } = t.strip_quals() else { return None };
        let (name, _) = self.view_in(ret)?;
        let slots = self.view_slot_count(&name);
        if slots <= 1 {
            return self.fn_ty_view_result_param(&t).map(|k| vec![k]);
        }
        let roots = salvo_core::ir::sig::fn_ty_ret_roots(ret);
        let named = roots.len() == slots && roots.iter().all(|k| params.get(*k).is_some_and(|p| !super::is_copy_ty(p) && self.view_in(p).is_none()));
        named.then_some(roots)
    }

    /// [rs-view] The (parameter type, root type) pair of each root slot of
    /// a fn type answering a view that carries its path
    /// (`view_root_structs`), where the parameter the slot looks into is
    /// not of the slot's root type; empty when the view carries none.
    pub fn fn_ty_root_pairs(&self, t: &Ty) -> Vec<Option<(Ty, Ty)>> {
        let Some(ks) = self.fn_ty_view_result_params(t) else { return Vec::new() };
        let t = self.unalias(t);
        let Ty::Fn { params, ret, .. } = t.strip_quals() else { return Vec::new() };
        let Some((name, _)) = self.view_of(ret) else { return Vec::new() };
        if !self.view_root_structs.contains(&name) {
            return Vec::new();
        }
        let roots = self.view_roots_at(ret).unwrap_or_default();
        ks.iter()
            .enumerate()
            .map(|(slot, k)| {
                let pty = params.get(*k)?;
                if self.view_in(pty).is_some() {
                    return None;
                }
                let (a, r) = (storage(pty), roots.get(slot)?.clone());
                (a != r && r != Ty::Unknown).then_some((a, r))
            })
            .collect()
    }

    /// [rs-view] The view struct a field of the view struct `name` holds,
    /// if it holds one: a view of the same root.
    pub fn view_field_struct(&self, name: &str, field: &str) -> Option<String> {
        let s = self.struct_decl(name)?;
        let f = s.fields.iter().find(|f| f.name == field && !writable_proj(&f.ty))?;
        self.view_in(&storage(&f.ty)).map(|(n, _)| n)
    }
}

impl<'a, 'p> ModuleEmitter<'a, 'p> {
    /// [rs-view] The writable fields of a view struct, each with its path
    /// type: from the view's root, taken to be of the field's own type (the
    /// whole root, or a run of an array root).
    pub fn view_fields(&mut self, name: &str) -> Vec<(String, PathTy)> {
        let Some(s) = self.s.struct_decl(name) else { return Vec::new() };
        let mut out = Vec::new();
        for f in s.fields.iter().filter(|f| writable_proj(&f.ty)) {
            let t = storage(&f.ty);
            if let Ok(pt) = self.s.path_ty(&t, &t) {
                out.push((f.name.clone(), pt));
            }
        }
        out
    }

    /// [rs-view] A view's hidden root parameters' Rust types, one per root
    /// slot: each root borrowed (an array root as the unsized `[T]`, so a
    /// run passes too).
    pub fn view_root_param_tys(&mut self, t: &Ty, mutable: bool) -> Vec<String> {
        let roots = self.s.view_roots_at(t).unwrap_or_else(|| vec![Ty::Unknown]);
        roots
            .iter()
            .map(|root| {
                let r = self.unsized_ty(root);
                if mutable { format!("&mut {r}") } else { format!("&{r}") }
            })
            .collect()
    }

    /// [rs-view] The parameter a fn type's view result looks into, whole:
    /// the one its contract lends (`(d: Mut Deque<T>) -> Window<T>(d)`), or
    /// its one borrowed parameter. `None` when the type answers no view or
    /// names no one parameter.
    pub fn fn_ty_view_result_param(&self, t: &Ty) -> Option<usize> {
        self.s.fn_ty_view_result_param(t)
    }

    /// [rs-view] [rs-path] The erased form of a path value `v` of type `pt`,
    /// as a view's `__root{k}_` holds it: an enum's variant and positions,
    /// or the positions themselves.
    pub fn encode_root(&mut self, pt: &PathTy, v: &str) -> String {
        if pt.enum_name.is_some() {
            return format!("({v}).__root()");
        }
        let shape = &pt.shapes[0];
        let dyns: Vec<&PStep> = shape.iter().filter(|s| matches!(s, PStep::Index | PStep::Slot | PStep::Key | PStep::Range)).collect();
        if dyns.is_empty() {
            return "crate::seq::Root::NONE".to_string();
        }
        let mut comps = Vec::new();
        for (j, d) in dyns.iter().enumerate() {
            let base = if dyns.len() == 1 { "__p".to_string() } else { format!("__p.{j}") };
            match d {
                PStep::Range => comps.extend([format!("{base}.0"), format!("{base}.1")]),
                _ => comps.push(base),
            }
        }
        format!("{{ let __p = {v}; crate::seq::Root::of(&[{}]) }}", comps.join(", "))
    }

    /// [rs-view] [rs-path] The steps the erased path `code` (a view's
    /// `__root{k}_`) stands for, of type `pt`.
    pub fn decode_root(&mut self, pt: &PathTy, code: &str) -> Vec<SStep> {
        if pt.enum_name.is_some() {
            let name = self.path_rust(pt);
            return vec![SStep::Opaque(pt.clone(), format!("{name}::__from_root({code})"))];
        }
        let mut at = 0;
        pt.shapes[0]
            .iter()
            .map(|s| match s {
                PStep::Field(f) => SStep::Field(f.clone()),
                PStep::Tuple(i) => SStep::Tuple(*i),
                PStep::Range => {
                    at += 2;
                    SStep::Dyn(PStep::Range, format!("({code}.at({}), {code}.at({}))", at - 2, at - 1))
                }
                d => {
                    at += 1;
                    SStep::Dyn(d.clone(), format!("{code}.at({})", at - 1))
                }
            })
            .collect()
    }

    /// [rs-view] The path type from a parameter of type `a` to a view root of
    /// type `r` it holds, for a view result's `__root{k}_`.
    pub fn root_path_ty(&mut self, a: &Ty, r: &Ty) -> Option<PathTy> {
        let pt = self.anchor_path_ty(a, r)?;
        // `crate::seq::Root` holds 8 positions, the variant first.
        let width = |sh: &Vec<PStep>| sh.iter().map(|s| match s { PStep::Range => 2, PStep::Index | PStep::Slot | PStep::Key => 1, _ => 0 }).sum::<usize>();
        let most = pt.shapes.iter().map(width).max().unwrap_or(0) + usize::from(pt.enum_name.is_some());
        if most > 8 {
            self.error(messages::rs_view_unsupported("a view whose path from its parameter holds more than 8 positions"));
            return None;
        }
        if let Some(n) = &pt.enum_name {
            if !self.s.root_enums.contains(n) {
                self.error(messages::rs_view_unsupported("a view carrying its path through a fn value whose type is not a parameter's"));
                return None;
            }
        }
        Some(pt)
    }

    /// [rs-view] The steps a call answering a view adds below its slot's
    /// argument when the result carries its path (`__root{k}_`, read off
    /// the call's value, written `VIEW_SELF` until the value is named).
    fn carried_steps(&mut self, pair: &Option<(Ty, Ty)>, k: usize) -> Option<Vec<SStep>> {
        let (a, r) = pair.as_ref()?;
        let pt = self.root_path_ty(a, r)?;
        Some(self.decode_root(&pt, &format!("{VIEW_SELF}.__root{k}_")))
    }

    /// [rs-view] The positions of `rest`, the steps below an anchor of the
    /// handle `r`, with each array subscript (`SalvoIx`) checked at its own
    /// line and answered bare, as a path value holds it.
    pub fn bare_positions(&mut self, r: &Handle, mut rest: Vec<SStep>) -> Vec<SStep> {
        let base = r.steps.len() - rest.len();
        for k in 0..rest.len() {
            if let SStep::Dyn(_, c) = &rest[k] {
                if c.starts_with("crate::index::SalvoIx(") {
                    let c = c.clone();
                    let at = self.render_path(&r.root, &r.steps[..base + k], false);
                    rest[k] = SStep::Dyn(PStep::Index, format!("{{ let __i_ = {c}; let _ = &{at}[__i_]; __i_.0 }}"));
                }
            }
        }
        rest
    }

    /// [rs-view] The hidden roots a fn type's view parameters take, after
    /// its declared parameters, as each one's declared index and the Rust
    /// types of its roots (one per root slot): `&mut` always, since a fn
    /// value may write through any view it is given (as locator closures
    /// take their anchor alongside, [rs-loc]).
    pub fn fn_ty_view_roots(&mut self, t: &Ty) -> Vec<(usize, Vec<String>)> {
        let t = self.s.unalias(t);
        let Ty::Fn { params, .. } = t.strip_quals() else { return Vec::new() };
        let views: Vec<(usize, Ty)> = params.iter().enumerate().filter(|(_, p)| self.s.view_in(p).is_some()).map(|(i, p)| (i, p.clone())).collect();
        views.into_iter().map(|(i, p)| (i, self.view_root_param_tys(&p, true))).collect()
    }

    /// [rs-view] The hidden roots of a callee's fn-typed slot, read at the
    /// call's instantiation (a closure written for `(v: Window<T>)` at `T =
    /// Cell` takes a `&mut Deque<Cell>`).
    pub fn slot_view_roots(&mut self, slot: &Ty) -> Vec<(usize, Vec<String>)> {
        let inst = super::decls::subst_ty(&self.s.unalias(slot), &self.f.call_subst);
        self.fn_ty_view_roots(&inst)
    }

    /// [rs-view] The roots a call of a fn value passes for its view
    /// parameters (`ptys`, the value's parameters, `args` the call's), each
    /// the argument view's root lent `&mut`.
    pub fn fn_value_root_args(&mut self, ptys: &[Ty], args: &[Expr], indent: usize, pre: &mut Vec<String>) -> Vec<String> {
        let mut out = Vec::new();
        let mut seen: Vec<(Handle, bool)> = Vec::new();
        for (p, a) in ptys.iter().zip(args) {
            if self.s.view_in(p).is_some() {
                out.extend(self.view_root_arg(a, true, &mut seen, indent, pre));
            }
        }
        self.check_root_captures(args, &seen);
        out
    }

    /// [rs-view] The roots a view argument passes alongside, one per root
    /// slot, borrowed `&mut` where `mutable`; refused where its roots are not
    /// known, or where an earlier root of the call (`seen`, another slot of
    /// the same view included) is the same root and either is written
    /// through.
    fn view_root_arg(&mut self, a: &Expr, mutable: bool, seen: &mut Vec<(Handle, bool)>, indent: usize, pre: &mut Vec<String>) -> Vec<String> {
        let a = a.through_arm();
        let before = self.s.errors.len();
        let Some(roots) = self.view_root_of(a, indent, pre) else {
            if self.s.errors.len() == before {
                self.error(messages::rs_view_unsupported("a view whose root is not known here"));
            }
            return vec!["panic!()".to_string()];
        };
        let mut out = Vec::new();
        let own = seen.len();
        for root in roots {
            let root = self.norm_handle(root);
            if steps_hold_self(&root.steps) {
                self.error(messages::rs_view_unsupported("a view over a field of its root that its fn's returns do not take the same way, given where it is answered (bind it first)"));
                return vec!["panic!()".to_string()];
            }
            // Two views of one root at one call where one can write it are
            // the checker's (`proj-independent:two-views`) unless anchored
            // together, and anchored views take their root once; the
            // `k < own` refusal is kept as a defensive one.
            if let Some(k) = seen.iter().position(|(h, m)| h.root == root.root && (*m || mutable)) {
                self.error(messages::rs_view_unsupported(if k >= own {
                    "a view whose two roots are one root, passed to a call that writes through it (each would need the root lent `&mut`)"
                } else {
                    "two views of one root passed to one call that writes through one of them (each would need the whole root lent `&mut`)"
                }));
            }
            seen.push((root.clone(), mutable));
            out.push(if root.steps.is_empty() {
                self.proj_root(&root.root, mutable)
            } else {
                let place = self.render_path(&root.root, &root.steps, mutable);
                if mutable { format!("&mut {place}") } else { format!("&{place}") }
            });
        }
        out
    }

    /// [rs-canbe-proj] The position `arg` names in the list root `root`, if
    /// it is a handle one index step below it: what an element taken beside
    /// a list of positions passes (`contains(hurt, p)`).
    pub fn position_in(&mut self, arg: &Expr, root: &Handle, indent: usize, pre: &mut Vec<String>) -> Option<String> {
        let arg = arg.through_arm();
        let h = self.anchor_handle(arg, indent, pre)?;
        let h = self.norm_handle(h);
        match self.strip_prefix(&h, root)?.as_slice() {
            [SStep::Dyn(PStep::Index, c)] => Some(c.clone()),
            _ => None,
        }
    }

    /// [rs-view] A path that starts at a view, as one at the view's root:
    /// a first step into a writable field is the field's position there.
    pub fn norm_view(&mut self, root: &str, steps: &[SStep]) -> (String, Vec<SStep>) {
        let Some(v) = self.f.views.get(root).cloned() else { return (root.to_string(), steps.to_vec()) };
        let Some(SStep::Field(f)) = steps.first() else { return (root.to_string(), steps.to_vec()) };
        let slots = self.s.field_slots(&v.name, f);
        // A view held in a field of a view: a view of the same roots, each
        // of its slots at the slot of the outer view it names.
        if let Some(inner) = self.s.view_field_struct(&v.name, f) {
            let text = format!("{root}.{}", super::rs_ident(f));
            let fields = self.view_fields(&inner);
            let Some(roots) = slots.iter().map(|k| v.roots.get(*k).cloned()).collect::<Option<Vec<Handle>>>() else {
                self.error(messages::rs_view_unsupported("a view whose roots are not known per slot here"));
                return (root.to_string(), steps.to_vec());
            };
            let saved = self.f.views.insert(text.clone(), ViewBinding { roots, fields, name: inner, deref: false });
            let out = self.norm_view(&text, &steps[1..]);
            match saved {
                Some(b) => self.f.views.insert(text, b),
                None => self.f.views.remove(&text),
            };
            return out;
        }
        let Some(pt) = v.fields.iter().find(|(n, _)| n == f).map(|(_, p)| p.clone()) else { return (root.to_string(), steps.to_vec()) };
        let Some(at_root) = slots.first().and_then(|k| v.roots.get(*k)).cloned() else {
            self.error(messages::rs_view_unsupported("a view whose roots are not known per slot here"));
            return (root.to_string(), steps.to_vec());
        };
        let mut all = at_root.steps.clone();
        let at = if v.deref { format!("(*{root}.{})", super::rs_ident(f)) } else { format!("{root}.{}", super::rs_ident(f)) };
        all.extend(self.steps_of_value(&pt, &at));
        all.extend(steps[1..].iter().cloned());
        self.norm_view(&at_root.root, &all)
    }

    /// [rs-view] A handle as one at its view's root, when it starts at a
    /// view: what two handles at one call compare.
    pub fn norm_handle(&mut self, h: Handle) -> Handle {
        let (root, steps) = self.norm_view(&h.root, &h.steps);
        Handle { root, steps }
    }

    /// [rs-view] The roots a view-valued expression looks into, one per
    /// root slot of its view struct: a view local's, the arguments a call
    /// answering a view is lent at its result's roots, or a literal's
    /// fields' roots. `None` (reported) for any other.
    pub fn view_root_of(&mut self, e: &Expr, indent: usize, pre: &mut Vec<String>) -> Option<Vec<Handle>> {
        let e = e.through_arm();
        match &e.through_arm().kind {
            ExprKind::DropMut { value } | ExprKind::Present { value } | ExprKind::BorrowAs { value, .. } => self.view_root_of(value, indent, pre),
            // A list of views: every element looks into the same roots.
            ExprKind::List(es) | ExprKind::Array(es) => self.common_view_root(es, indent, pre),
            // A list or optional answered from views (`List(a, b)`, `get(ws,
            // i)`): every view it is given looks into the same roots.
            // A constructor (no borrows) holds every view it is given; any
            // other call looks only into the parameters its result borrows.
            ExprKind::Call { target, args, .. } if self.s.view_of(&e.ty).is_none() && self.s.view_in(&e.ty).is_some() && !self.views_given(target, args).is_empty() => {
                let given = self.views_given(target, args);
                self.common_view_root(&given, indent, pre)
            }
            ExprKind::Read { place, .. } if place.steps.iter().all(|s| matches!(s, salvo_core::ir::Step::Field(_))) => {
                let text = self.place_text(&salvo_core::ir::Place { root: place.root.clone(), steps: Vec::new() }, indent).0;
                // A view held in a view's field looks into the roots its
                // slots name.
                let mut at = self.f.views.get(&text).map(|v| (v.name.clone(), v.roots.clone()));
                for s in &place.steps {
                    let salvo_core::ir::Step::Field(f) = s else { unreachable!() };
                    at = at.and_then(|(n, roots)| {
                        let inner = self.s.view_field_struct(&n, f)?;
                        let slots = self.s.field_slots(&n, f);
                        let roots: Option<Vec<Handle>> = slots.iter().map(|k| roots.get(*k).cloned()).collect();
                        Some((inner, roots?))
                    });
                }
                match at {
                    Some((_, roots)) => Some(roots),
                    None => {
                        self.error(messages::rs_view_unsupported("a view whose root is not known here (bound from something other than a call answering it or a literal)"));
                        None
                    }
                }
            }
            // A fn value answering a view: positions in the argument its
            // result looks into.
            ExprKind::Call { target: FnRef::Local(l), args, .. } => {
                let ty = self.f.tys.get(&l.0).cloned().unwrap_or(Ty::Unknown);
                let n = match self.s.unalias(&ty).strip_quals() {
                    Ty::Fn { params, .. } => params.len(),
                    Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => 0,
                    _ => 0,
                };
                let first = args.len().saturating_sub(n);
                // [fn-type-roots] A view over several roots: each root slot
                // looks into the argument at the parameter it names.
                if self.s.view_in(&e.ty).is_some_and(|(n, _)| self.s.view_slot_count(&n) > 1) {
                    let Some(ks) = self.s.fn_ty_view_result_params(&ty) else {
                        self.error(messages::rs_view_unsupported("a view over several roots answered by a fn value whose result does not name a parameter for each"));
                        return None;
                    };
                    let pairs = self.s.fn_ty_root_pairs(&ty);
                    let mut out = Vec::new();
                    for (slot, k) in ks.iter().enumerate() {
                        let Some(a) = args.get(first + k).cloned() else {
                            self.error(messages::rs_view_unsupported("a view answered by a fn value whose root argument is not found"));
                            return None;
                        };
                        let h = self.anchor_handle(&a, indent, pre);
                        if h.is_none() {
                            self.error(messages::rs_view_unsupported("a view answered by a fn value over an argument that is not a known place"));
                        }
                        let mut h = h?;
                        if let Some(pair) = pairs.get(slot).filter(|p| p.is_some()) {
                            h.steps.extend(self.carried_steps(pair, slot)?);
                        }
                        out.push(h);
                    }
                    return Some(out);
                }
                let Some(k) = self.fn_ty_view_result_param(&ty) else {
                    self.error(messages::rs_view_unsupported("a view answered by a fn value over no one parameter"));
                    return None;
                };
                let Some(a) = args.get(first + k).cloned() else {
                    self.error(messages::rs_view_unsupported("a view answered by a fn value whose root argument is not found"));
                    return None;
                };
                if self.s.view_in(&a.ty).is_some() {
                    return self.one_view_root(&a, indent, pre);
                }
                let h = self.anchor_handle(&a, indent, pre);
                if h.is_none() {
                    self.error(messages::rs_view_unsupported("a view answered by a fn value over an argument that is not a known place"));
                }
                let mut h = h?;
                // A view carrying its path from the argument (`via(o,
                // inner_window)`): read off the value.
                if let Some(pair) = self.s.fn_ty_root_pairs(&ty).first().filter(|p| p.is_some()) {
                    h.steps.extend(self.carried_steps(pair, 0)?);
                }
                Some(vec![h])
            }
            // [proj-copy-view] A copy of a view looks where the view looks:
            // a copy of a writable view is a second writer of its roots.
            ExprKind::Call { target: FnRef::Decl(id), args, .. }
                if args.len() == 1 && self.s.ast_fn(id).is_some_and(|f| f.intrinsic && f.name.name == "copy") && self.s.view_in(&args[0].ty).is_some() =>
            {
                self.view_root_of(&args[0], indent, pre)
            }
            ExprKind::Call { target: FnRef::Decl(id), args, .. } => {
                let f = self.s.fn_decl(id)?;
                let slots = self.s.view_in(&e.ty).map_or(1, |(n, _)| self.s.view_slot_count(&n));
                // [proj-root-slot] The result names a parameter per root
                // slot (`-> Pair<T, U>(xs, ys)`): each slot looks into its
                // argument, at the path the fn's returns give it.
                let ret_roots = sig::ret_roots(self.s.slotted.of_fn(f));
                if ret_roots.len() == slots && slots > 1 {
                    let steps = self.s.view_ret_steps.get(id).cloned().unwrap_or_default();
                    let pairs = self.s.ret_root_pairs(f);
                    let mut out = Vec::new();
                    for (k, p) in ret_roots.iter().enumerate() {
                        let a = args.get(*p)?.clone();
                        let mut h = self.slot_arg_root(&f.params[*p].ty, &a, indent, pre)?;
                        match steps.get(k).filter(|x| !x.is_empty()) {
                            Some(st) => h.steps.extend(st.iter().map(|n| SStep::Field(n.clone()))),
                            None => {
                                if let Some(pair) = pairs.get(k).filter(|p| p.is_some()) {
                                    h.steps.extend(self.carried_steps(pair, k)?);
                                }
                            }
                        }
                        out.push(h);
                    }
                    return Some(out);
                }
                if slots > 1 {
                    self.error(messages::rs_view_unsupported("a view over several roots answered by a fn whose result does not name a parameter for each"));
                    return None;
                }
                // Of the parameters the result looks into, the one holding
                // views (a pick from a list of views also reads its index).
                let viewish: Vec<usize> = f.borrows.iter().copied().filter(|k| args.get(*k).is_some_and(|a| self.s.view_in(&a.ty).is_some())).collect();
                let borrows = if viewish.len() == 1 { viewish } else { f.borrows.clone() };
                let [k] = borrows.as_slice() else {
                    self.error(messages::rs_view_unsupported("a view answered by a fn whose result looks into more than one parameter"));
                    return None;
                };
                let (k, pty) = (*k, f.params[*k].ty.clone());
                let a = args.get(k)?.clone();
                let mut h = self.slot_arg_root(&pty, &a, indent, pre)?;
                // [proj-root-slot] A view over a field of its root: the
                // path from the argument to the place the view looks into.
                if let Some((name, _)) = self.s.view_of(&e.ty) {
                    if ret_slot_params(self.s, &f, &name).as_deref() == Some(&[k]) {
                        let steps = self.s.view_ret_steps.get(id).and_then(|s| s.first().cloned()).unwrap_or_default();
                        // [rs-view] Returns that do not agree on one path of
                        // fields: the view carries its path (`__root0_`).
                        let pair = self.s.ret_root_pairs(f).into_iter().next().flatten();
                        if steps.is_empty() && pair.is_some() {
                            h.steps.extend(self.carried_steps(&pair, 0)?);
                        }
                        h.steps.extend(steps.into_iter().map(SStep::Field));
                    }
                }
                Some(vec![h])
            }
            ExprKind::Construct { fields } => {
                let (name, _) = self.s.view_of(&e.ty)?;
                let vf = self.view_fields(&name);
                let mut roots: Vec<Option<Handle>> = vec![None; self.s.view_slot_count(&name)];
                for (n, v) in fields {
                    let slots = self.s.field_slots(&name, n);
                    let rs: Vec<Handle> = match vf.iter().find(|(f, _)| f == n) {
                        Some((_, pt)) => {
                            let pt = pt.clone();
                            vec![self.view_field_pos(v, &pt, indent, pre)?.0]
                        }
                        // A view held in the field: a view of the roots its
                        // slots name.
                        None if self.s.view_field_struct(&name, n).is_some() => {
                            let rs = self.view_root_of(v, indent, pre)?;
                            rs.into_iter().map(|h| self.norm_handle(h)).collect()
                        }
                        None => continue,
                    };
                    for (k, r) in slots.iter().zip(rs) {
                        let Some(slot) = roots.get_mut(*k) else { continue };
                        match slot {
                            None => *slot = Some(r),
                            Some(prev) if prev.root == r.root && self.strip_prefix(prev, &r).is_some_and(|x| x.is_empty()) => {}
                            Some(_) => {
                                self.error(messages::rs_view_unsupported("a view literal whose writable fields over one root look into different places"));
                                return None;
                            }
                        }
                    }
                }
                roots.into_iter().collect()
            }
            // A join (a pick with a default, `get(ws, 0) ?: …`): every path
            // that answers a view looks into the same roots; a path that
            // never answers (`unreachable!()`) adds none.
            ExprKind::Branch { .. } | ExprKind::Switch { .. } => {
                let mut leaves = Vec::new();
                view_leaves(e, &mut HashMap::new(), &mut leaves);
                self.common_view_root(&leaves, indent, pre)
            }
            _ => {
                self.error(messages::rs_view_unsupported("a view computed here (bind it from a call answering it, or a literal)"));
                None
            }
        }
    }

    /// [rs-view] The root a fn's result slot looks into at the argument `a`
    /// given the parameter of type `pty`: a view of a view looks into the
    /// argument view's one root; any other argument is the root itself.
    fn slot_arg_root(&mut self, pty: &Ty, a: &Expr, indent: usize, pre: &mut Vec<String>) -> Option<Handle> {
        let a = a.through_arm();
        if self.s.view_in(pty).is_some() || self.s.view_in(&a.ty).is_some() {
            return self.one_view_root(a, indent, pre).and_then(|v| v.into_iter().next());
        }
        self.anchor_handle(a, indent, pre)
    }

    /// [rs-view] The roots of a view that looks into one root: a view of a
    /// view over several is refused (which of them it looks into is not
    /// known).
    fn one_view_root(&mut self, a: &Expr, indent: usize, pre: &mut Vec<String>) -> Option<Vec<Handle>> {
        let a = a.through_arm();
        let roots = self.view_root_of(a, indent, pre)?;
        if roots.len() != 1 {
            self.error(messages::rs_view_unsupported("a view of a view over several roots"));
            return None;
        }
        Some(roots)
    }

    /// [rs-view] The arguments holding views that a call answering a list or
    /// an optional of views looks into: those at the parameters its result
    /// borrows, or all of them for a constructor (which borrows none).
    fn views_given(&self, target: &FnRef, args: &[Expr]) -> Vec<Expr> {
        let borrows = match target {
            FnRef::Decl(id) => self.s.fn_decl(id).map(|f| f.borrows.clone()).unwrap_or_default(),
            _ => Vec::new(),
        };
        args.iter()
            .enumerate()
            .filter(|(i, a)| (borrows.is_empty() || borrows.contains(i)) && self.s.view_in(&a.ty).is_some())
            .map(|(_, a)| a.clone())
            .collect()
    }

    /// [rs-view] A view stored into a list or optional of views bound here
    /// (`add(ws, v)`, `ws[i] = v`) must look into the root the binding
    /// resolves against; refused otherwise.
    pub fn check_view_store(&mut self, container: &str, value: &Expr, indent: usize) {
        let value = value.through_arm();
        let Some(bound) = self.f.views.get(container).map(|v| v.roots.clone()) else { return };
        let mut pre = Vec::new();
        let Some(rs) = self.view_root_of(value, indent, &mut pre) else { return };
        if !self.same_roots(&bound, &rs) {
            self.error(messages::rs_view_unsupported("a view stored into a list of views that look into another place"));
        }
    }

    /// [rs-view] Whether two views' roots are the same places, slot by slot.
    pub fn same_roots(&mut self, a: &[Handle], b: &[Handle]) -> bool {
        a.len() == b.len()
            && a.iter().zip(b).all(|(x, y)| {
                let (x, y) = (self.norm_handle(x.clone()), self.norm_handle(y.clone()));
                x.root == y.root && self.strip_prefix(&x, &y).is_some_and(|r| r.is_empty())
            })
    }

    /// [rs-view] The roots a list's views all look into.
    fn common_view_root(&mut self, es: &[Expr], indent: usize, pre: &mut Vec<String>) -> Option<Vec<Handle>> {
        let mut root: Option<Vec<Handle>> = None;
        for x in es {
            // An empty variadic tail adds no view.
            if matches!(&x.kind, ExprKind::List(v) | ExprKind::Array(v) if v.is_empty()) {
                continue;
            }
            let r: Vec<Handle> = self.view_root_of(x, indent, pre)?.into_iter().map(|h| self.norm_handle(h)).collect();
            match &root {
                None => root = Some(r),
                Some(prev) if self.same_roots(&prev.clone(), &r) => {}
                Some(_) => {
                    self.error(messages::rs_view_unsupported("a list of views that look into different places"));
                    return None;
                }
            }
        }
        if root.is_none() {
            self.error(messages::rs_view_unsupported("an empty list of views (its root is not known here)"));
        }
        root
    }

    /// [rs-view] A writable field's value in a view literal, as its root and
    /// its position there: the handle's path, less the field's own shape at
    /// its end (a run of the root, or nothing for the whole root).
    pub fn view_field_pos(&mut self, v: &Expr, pt: &PathTy, indent: usize, pre: &mut Vec<String>) -> Option<(Handle, String)> {
        let v = v.through_arm();
        let h = match bare(v).and_then(|r| self.handle_of(&r.0)) {
            Some(super::paths::HandleBinding::Total(h)) => Some(h),
            _ => self.anchor_handle(v, indent, pre),
        };
        let Some(h) = h else {
            self.error(messages::rs_view_unsupported("a view literal's writable field that is not a place"));
            return None;
        };
        let h = self.norm_handle(h);
        // A run of a run (a view of a view over an array): one run of the root.
        let h = Handle { root: h.root, steps: super::paths::compose_ranges(&h.steps) };
        let range = matches!(pt.shapes.first().map(|s| s.as_slice()), Some([PStep::Range]));
        match h.steps.last() {
            Some(SStep::Dyn(PStep::Range, _)) if range => {
                let k = h.steps.len() - 1;
                let root = Handle { root: h.root.clone(), steps: h.steps[..k].to_vec() };
                let code = self.path_value(&h.steps[k..], pt)?;
                Some((root, code))
            }
            _ if range => {
                // The whole of an array root: the run of all of it.
                let len = self.render_path(&h.root, &h.steps, false);
                Some((h, format!("(0usize, {len}.len())")))
            }
            _ => Some((h, "()".to_string())),
        }
    }

    /// [rs-view] The hidden root arguments a call passes for the callee's
    /// view parameters, in order: each argument view's root, borrowed
    /// `&mut` where the callee writes through the view.
    pub fn view_root_args(&mut self, f: &FnDecl, ps: &[Param], args: &[Expr], loc: bool, indent: usize, pre: &mut Vec<String>) -> Vec<String> {
        let mut out = Vec::new();
        let mut seen: Vec<(Handle, bool)> = Vec::new();
        for (i, p) in ps.iter().enumerate() {
            if self.s.view_in(&p.ty).is_none() {
                continue;
            }
            if !loc && sig::view_anchors(self.s.slotted.of_fn(f)).iter().any(|(v, _)| *v == i) {
                out.extend(self.anchored_view_args(f, i, args, indent, pre));
                continue;
            }
            let Some(a) = args.get(i) else { continue };
            let mutable = !loc && self.s.view_writes.contains(&(f.id.clone(), i));
            out.extend(self.view_root_arg(a, mutable, &mut seen, indent, pre));
        }
        self.check_root_captures(args, &seen);
        out
    }

    /// [rs-view] [proj-anchor] A view given to a parameter anchored by its
    /// struct roots (`w: Window<T>(d)`) is read at the anchors' arguments
    /// themselves: each slot looks into its anchor whole, or, where the
    /// anchor holds the root (`bump_at(o, w)` with `w` over `o.inner`), at
    /// a path below it, passed as data (the callee's `__vp…_`). A view whose
    /// roots are not known here, or that looks outside its anchor, is
    /// refused. Answers the path arguments, in slot order.
    fn anchored_view_args(&mut self, f: &FnDecl, i: usize, args: &[Expr], indent: usize, pre: &mut Vec<String>) -> Vec<String> {
        let anchors: Vec<usize> = sig::view_anchors(self.s.slotted.of_fn(f)).into_iter().filter(|(v, _)| *v == i).map(|(_, k)| k).collect();
        let pairs = self.s.anchor_root_pairs(f, i);
        let Some(a) = args.get(i) else { return Vec::new() };
        // Read only: the view and its anchors are computed by the call's own
        // arguments, so what this hoists is not emitted, and a path that
        // would need it is refused.
        let (before, tmp) = (self.s.errors.len(), self.f.tmp);
        let mut scratch = Vec::new();
        let roots = self.view_root_of(a, indent, &mut scratch);
        let expected: Option<Vec<Handle>> = anchors.iter().map(|k| args.get(*k).and_then(|x| self.anchor_handle(x, indent, &mut scratch))).collect();
        self.s.errors.truncate(before);
        let hoisted = !scratch.is_empty();
        if hoisted {
            self.f.tmp = tmp;
        }
        let refuse = |me: &mut Self| {
            me.error(messages::rs_view_unsupported("a view given to a parameter anchored by its struct root that is not known to look into that argument"));
            Vec::new()
        };
        let (Some(roots), Some(expected)) = (roots, expected) else { return refuse(self) };
        if roots.len() != expected.len() {
            return refuse(self);
        }
        let mut out = Vec::new();
        for (j, (r, x)) in roots.iter().zip(&expected).enumerate() {
            let (r, x) = (self.norm_handle(r.clone()), self.norm_handle(x.clone()));
            let rest = if r.root == x.root { self.strip_prefix(&r, &x) } else { None };
            let Some(rest) = rest else { return refuse(self) };
            if steps_hold_self(&rest) {
                return refuse(self);
            }
            let rest = self.bare_positions(&r, rest);
            match pairs.get(j) {
                Some(Some((at, rt))) => {
                    let Some(pt) = self.anchor_path_ty(at, rt) else { return Vec::new() };
                    let Some(v) = self.path_value(&rest, &pt) else { return Vec::new() };
                    if self.path_rust(&pt) != "()" {
                        if hoisted {
                            return refuse(self);
                        }
                        // A checked subscript reads the anchor: computed
                        // ahead of the call, which lends it.
                        if v.contains('{') {
                            let t = self.fresh("vp");
                            pre.push(format!("let {t} = {v};"));
                            out.push(t);
                        } else {
                            out.push(v);
                        }
                    }
                }
                _ if rest.is_empty() => {}
                _ => return refuse(self),
            }
        }
        out
    }

    /// [rs-view] [proj-anchor] The path type from an anchor of type `a` to
    /// a view root of type `r` it holds; reported where there is none.
    pub fn anchor_path_ty(&mut self, a: &Ty, r: &Ty) -> Option<PathTy> {
        match self.s.path_ty(a, r) {
            Ok(pt) if pt.generic.is_none() => Some(pt),
            Ok(_) => {
                self.error(messages::rs_view_unsupported("a view anchored in a parameter of a type parameter's type that holds its root"));
                None
            }
            Err(m) => {
                self.error(m);
                None
            }
        }
    }

    /// [rs-view] A lambda argument that reaches a root the call also lends
    /// alongside `&mut` (the root itself, a view or a handle into it) would
    /// borrow it twice: refused, where Kotlin runs it.
    pub fn check_root_captures(&mut self, args: &[Expr], seen: &[(Handle, bool)]) {
        let written: Vec<String> = seen.iter().filter(|(_, m)| *m).map(|(h, _)| h.root.clone()).collect();
        if written.is_empty() {
            return;
        }
        let mut reached: Vec<String> = Vec::new();
        for a in args {
            let ExprKind::Lambda { body, .. } = &super::body::peel_wrappers(a).kind else { continue };
            super::body::walk_block(body, &mut |_| {}, &mut |e| {
                if let ExprKind::Read { place, .. } = &e.through_arm().kind {
                    reached.push(place.root.0.clone());
                }
            });
        }
        for l in reached {
            let text = super::body::rs_local(&l);
            let mut roots = vec![text.clone()];
            if let Some(v) = self.f.views.get(&text).cloned() {
                for r in v.roots {
                    roots.push(self.norm_handle(r).root);
                }
            }
            if let Some(super::paths::HandleBinding::Total(h)) = self.handle_of(&l) {
                roots.push(self.norm_handle(h).root);
            }
            if roots.iter().any(|r| written.contains(r)) {
                self.error(messages::rs_view_unsupported("a lambda reaching the root of a view the same call lends alongside (it would be borrowed twice)"));
                return;
            }
        }
    }

    /// [rs-view] Binds a fn's view parameters to their hidden roots: the
    /// parameter text each is read through, and the hidden parameters'
    /// declarations.
    pub fn bind_view_params(&mut self, params: &[Param], id: &salvo_core::ir::DeclId, loc: bool, anchors: &[(usize, usize)]) -> Vec<String> {
        let mut out = Vec::new();
        for (i, p) in params.iter().enumerate() {
            let Some((name, _)) = self.s.view_in(&p.ty) else { continue };
            let fields = self.view_fields(&name);
            let text = super::body::rs_local(&p.local.0);
            // [proj-anchor] A view anchored by its struct roots (`w:
            // Window<T>(d)`) looks into the parameters it names, which are
            // its roots: no hidden root comes alongside.
            let anchored: Vec<usize> = anchors.iter().filter(|(v, _)| *v == i).map(|(_, k)| *k).collect();
            if !anchored.is_empty() {
                let pairs = self.s.fn_decl(id).map(|f| self.s.anchor_root_pairs(f, i)).unwrap_or_default();
                let mut roots = Vec::new();
                for (j, k) in anchored.iter().enumerate() {
                    let mut h = Handle { root: super::rs_ident(&params[*k].local.0), steps: Vec::new() };
                    // [rs-view] [proj-anchor] An anchor holding the root
                    // (`o` for a window over `o.inner`): the path from it to
                    // the root comes as data, when the types allow more than
                    // one (`__vp1_0_`).
                    if let Some(Some((a, r))) = pairs.get(j) {
                        if let Some(pt) = self.anchor_path_ty(a, r) {
                            let ty = self.path_rust(&pt);
                            let name = format!("__vp{i}_{j}_");
                            if ty != "()" {
                                out.push(format!("{name}: {ty}"));
                            }
                            h.steps = self.steps_of_value(&pt, &name);
                        }
                    }
                    roots.push(h);
                }
                self.f.views.insert(text, ViewBinding { roots, fields, name: name.clone(), deref: false });
                continue;
            }
            let mutable = !loc && self.s.view_writes.contains(&(id.clone(), i));
            let mut roots = Vec::new();
            for (k, t) in self.view_root_param_tys(&p.ty, mutable).into_iter().enumerate() {
                let r = view_root_name(i, k);
                out.push(format!("{r}: {t}"));
                self.f.kinds.insert(r.clone(), if mutable { Kind::RefMut } else { Kind::Ref });
                roots.push(Handle { root: r, steps: Vec::new() });
            }
            self.f.views.insert(text, ViewBinding { roots, fields, name: name.clone(), deref: false });
        }
        out
    }

    /// [rs-view] The places a fn answering a view must return a view of,
    /// one per root slot: the parameter the result names for the slot (a
    /// view parameter's own root, for a view of a view), below it the field
    /// path its returns agree on (`view_ret_steps`). `None` where the fn
    /// answers no view.
    pub fn expected_ret_roots(&mut self, f: &FnDecl, params: &[Param]) -> Option<Vec<Handle>> {
        let (name, _) = self.s.view_in(&f.ret)?;
        let Some(ps) = ret_slot_params(self.s, f, &name) else {
            return Some(Vec::new());
        };
        let steps = if self.s.view_of(&f.ret).is_some() { self.s.view_ret_steps.get(&f.id).cloned().unwrap_or_default() } else { Vec::new() };
        let mut out = Vec::new();
        for (k, p) in ps.iter().enumerate() {
            let text = super::body::rs_local(&params.get(*p)?.local.0);
            let mut h = self.param_view_root(&text);
            h.steps.extend(steps.get(k).into_iter().flatten().map(|n| SStep::Field(n.clone())));
            out.push(h);
        }
        Some(out)
    }

    /// [rs-view] Per root slot of a fn answering a view that carries its
    /// path, the parameter the slot names and the path type from it to the
    /// root (`ret_root_pairs`). `None` where the result carries none.
    pub fn ret_root_paths(&mut self, f: &FnDecl, params: &[Param]) -> Option<Vec<Option<(Handle, PathTy)>>> {
        let (name, _) = self.s.view_of(&f.ret)?;
        if !self.s.view_root_structs.contains(&name) {
            return None;
        }
        let ps = ret_slot_params(self.s, f, &name)?;
        let pairs = self.s.ret_root_pairs(f);
        let mut out = Vec::new();
        for (k, p) in ps.iter().enumerate() {
            out.push(match pairs.get(k).cloned().flatten() {
                Some((a, r)) => {
                    let pt = self.root_path_ty(&a, &r)?;
                    Some((Handle { root: super::body::rs_local(&params.get(*p)?.local.0), steps: Vec::new() }, pt))
                }
                None => None,
            });
        }
        Some(out)
    }

    /// [rs-view] What a result slot naming the parameter `text` looks into:
    /// the parameter, or the root of a view parameter over one root.
    pub fn param_view_root(&mut self, text: &str) -> Handle {
        match self.f.views.get(text).map(|v| v.roots.clone()) {
            Some(roots) if roots.len() == 1 => self.norm_handle(roots[0].clone()),
            _ => Handle { root: text.to_string(), steps: Vec::new() },
        }
    }

    /// [rs-view] Records a view local's roots.
    pub fn bind_view(&mut self, text: &str, ty: &Ty, roots: Vec<Handle>) {
        let Some((name, _)) = self.s.view_in(ty) else { return };
        // A view carrying its path, read off the name it is bound to.
        let roots: Vec<Handle> = if self.s.view_of(ty).is_some() {
            roots.into_iter().map(|h| Handle { steps: name_self(&h.steps, text), root: h.root }).collect()
        } else if roots.iter().any(|h| steps_hold_self(&h.steps)) {
            self.error(messages::rs_view_unsupported("a list or optional of views over fields of their roots answered by calls"));
            return;
        } else {
            roots
        };
        let fields = self.view_fields(&name);
        self.f.views.insert(text.to_string(), ViewBinding { roots, fields, name, deref: false });
    }
}

/// [rs-view] Stands for the value of a call answering a view that carries
/// its path, in the steps read off it, until the value is named.
pub const VIEW_SELF: &str = "\u{1}view\u{1}";

/// [rs-view] Whether a handle's steps read a view's carried path off a call
/// whose value is not named yet.
pub fn steps_hold_self(steps: &[SStep]) -> bool {
    steps.iter().any(|s| match s {
        SStep::Dyn(_, c) | SStep::Opaque(_, c) | SStep::Proj(c) => c.contains(VIEW_SELF),
        _ => false,
    })
}

/// [rs-view] The steps with the carried path read off `text`.
pub fn name_self(steps: &[SStep], text: &str) -> Vec<SStep> {
    steps
        .iter()
        .map(|s| match s {
            SStep::Dyn(k, c) => SStep::Dyn(k.clone(), c.replace(VIEW_SELF, text)),
            SStep::Opaque(p, c) => SStep::Opaque(p.clone(), c.replace(VIEW_SELF, text)),
            SStep::Proj(c) => SStep::Proj(c.replace(VIEW_SELF, text)),
            x => x.clone(),
        })
        .collect()
}

/// [rs-view] The view structs some fn answers over a field of its root
/// (`ret_root_pairs`): they carry their path.
pub(crate) fn compute_view_root_structs(s: &Shared) -> std::collections::HashSet<String> {
    let mut out = std::collections::HashSet::new();
    for d in s.decls.values() {
        let salvo_core::ir::Decl::Fn(f) = d else { continue };
        if s.ret_root_pairs(f).iter().any(|p| p.is_some()) {
            if let Some((name, _)) = s.view_of(&f.ret) {
                out.insert(name);
            }
        }
    }
    out
}

/// [rs-view] The hidden root parameter of the `i`th parameter's root slot
/// `k`: `__vr{i}_` for the first slot, `__vr{i}_{k}_` after it.
pub fn view_root_name(i: usize, k: usize) -> String {
    if k == 0 { format!("__vr{i}_") } else { format!("__vr{i}_{k}_") }
}

/// [rs-view] A view local or parameter: the roots its writable fields'
/// positions resolve against, one per root slot, and those fields' path
/// types.
#[derive(Clone, Debug)]
pub struct ViewBinding {
    pub roots: Vec<Handle>,
    pub fields: Vec<(String, PathTy)>,
    /// The view struct's name, to find the views its fields hold.
    pub name: String,
    /// [rs-canbe-proj] The positions are held by reference (an
    /// `Enumerated` pair's `elem: &usize`), read as `*e.elem`.
    pub deref: bool,
}

/// [rs-view] The view parameters whose root comes alongside `&mut`: lent
/// mutably, written through in the body, or handed (themselves, a field,
/// an element) to a call that writes through the view it receives. A
/// fixpoint over calls, computed once before emission, since a view's type
/// arguments need not say whether its root is written (`Run<Int>` over a
/// `Mut Array<Int>`).
pub(crate) fn compute_view_writes(s: &Shared) -> std::collections::HashSet<(salvo_core::ir::DeclId, usize)> {
    use salvo_core::ir::{Decl, FnKind, Stmt};
    let fns: Vec<&FnDecl> = s
        .decls
        .values()
        .filter_map(|d| match d {
            Decl::Fn(f) if f.body.is_some() && f.kind == FnKind::Plain => Some(f),
            _ => None,
        })
        .collect();
    let mut out = std::collections::HashSet::new();
    // Per fn and view parameter: the locals that are it (the parameter, an
    // element of it, a narrowing or a field read of it).
    let mut aliases: HashMap<(salvo_core::ir::DeclId, usize), std::collections::HashSet<String>> = HashMap::new();
    for f in &fns {
        let assigned = super::body::assigned_roots(f.body.as_ref());
        for (i, p) in f.params.iter().enumerate() {
            if s.view_in(&p.ty).is_none() {
                continue;
            }
            let mut names: std::collections::HashSet<String> = std::collections::HashSet::from([p.local.0.clone()]);
            loop {
                let before = names.len();
                super::body::walk_block(f.body.as_ref().unwrap(), &mut |st| {
                    let (local, from) = match st {
                        Stmt::Let { local, value, .. } => (local, super::body::peel_wrappers(value)),
                        Stmt::ForEach { local, iterable, .. } => (local, super::body::peel_wrappers(iterable)),
                        Stmt::Narrow { local, from, .. } => {
                            if names.contains(&from.root.0) {
                                names.insert(local.0.clone());
                            }
                            return;
                        }
                        _ => return,
                    };
                    if reaches(from, &names) {
                        names.insert(local.0.clone());
                    }
                }, &mut |_| {});
                if names.len() == before {
                    break;
                }
            }
            if p.mode == PassMode::LentMut || names.iter().any(|n| assigned.contains(n)) {
                out.insert((f.id.clone(), i));
            }
            aliases.insert((f.id.clone(), i), names);
        }
    }
    loop {
        let mut grew = false;
        for f in &fns {
            for (i, _) in f.params.iter().enumerate() {
                let key = (f.id.clone(), i);
                if out.contains(&key) {
                    continue;
                }
                let Some(names) = aliases.get(&key) else { continue };
                let mut writes = false;
                super::body::walk_block(f.body.as_ref().unwrap(), &mut |_| {}, &mut |e| {
                    // A fn value may write through any view it is given:
                    // its root comes alongside `&mut`.
                    if let ExprKind::Call { target: FnRef::Local(_), args, .. } = &e.through_arm().kind {
                        if args.iter().any(|a| s.view_in(&a.ty).is_some() && reaches(a, names)) {
                            writes = true;
                        }
                        return;
                    }
                    let ExprKind::Call { target: FnRef::Decl(id), args, .. } = &e.through_arm().kind else { return };
                    let Some(callee) = s.fn_decl(id) else { return };
                    for (j, a) in args.iter().enumerate() {
                        if !reaches(a, names) {
                            continue;
                        }
                        let lends_mut = callee.params.get(j).is_some_and(|q| q.mode == PassMode::LentMut);
                        if lends_mut || out.contains(&(id.clone(), j)) {
                            writes = true;
                        }
                    }
                });
                if writes {
                    out.insert(key);
                    grew = true;
                }
            }
        }
        if !grew {
            break;
        }
    }
    out
}

/// [rs-view] The values a join may answer, each with the locals it reads
/// replaced by what they were bound to in the join (a pick's
/// `let __pick = get(ws, i)` and its narrowing): the views whose roots must
/// agree. A path whose value never answers (`unreachable!()`) adds none.
fn view_leaves(e: &Expr, env: &mut HashMap<String, Expr>, out: &mut Vec<Expr>) {
    let e = e.through_arm();
    use salvo_core::ir::{Block, Stmt};
    fn block(b: &Block, env: &mut HashMap<String, Expr>, out: &mut Vec<Expr>) {
        for s in &b.stmts {
            match s {
                Stmt::Let { local, value, .. } => {
                    env.insert(local.0.clone(), value.clone());
                }
                Stmt::Narrow { local, from, .. } if from.steps.is_empty() => {
                    if let Some(v) = env.get(&from.root.0).cloned() {
                        env.insert(local.0.clone(), v);
                    }
                }
                _ => {}
            }
        }
        if let Some(v) = &b.value {
            view_leaves(v, env, out);
        }
    }
    if matches!(e.ty, Ty::Never) {
        return;
    }
    match &e.through_arm().kind {
        ExprKind::Branch { arms, otherwise, .. } => {
            for (_, b) in arms {
                block(b, &mut env.clone(), out);
            }
            if let Some(b) = otherwise {
                block(b, &mut env.clone(), out);
            }
        }
        ExprKind::Switch { arms, .. } => {
            for a in arms {
                block(&a.body, &mut env.clone(), out);
            }
        }
        ExprKind::Read { place, .. } if place.steps.is_empty() && env.contains_key(&place.root.0) => {
            let v = env[&place.root.0].clone();
            view_leaves(&v, env, out);
        }
        _ => out.push(e.clone()),
    }
}

/// [rs-view] Whether a value may be (or hold) a view of one of `names`: a
/// read of one, a call given one (a view of a view, a pick), or a literal
/// holding one. Over-approximate: a root counted as written is only lent
/// `&mut` where `&` would do.
fn reaches(e: &Expr, names: &std::collections::HashSet<String>) -> bool {
    let e = e.through_arm();
    match &super::body::peel_wrappers(e).kind {
        ExprKind::Read { place, .. } => names.contains(&place.root.0),
        ExprKind::Call { args, .. } | ExprKind::List(args) | ExprKind::Array(args) | ExprKind::Tuple(args) => args.iter().any(|a| reaches(a, names)),
        ExprKind::Construct { fields } => fields.iter().any(|(_, v)| reaches(v, names)),
        _ => false,
    }
}

/// [rs-view] [proj-root-slot] Per fn answering a view, per root slot of the
/// view, the field path from the parameter the slot names (or from that
/// parameter's root, when it is a view) to the place the view looks into,
/// where every return agrees on one and it is not empty: `inner_window(o)`
/// returning `Window { deque: o.inner }` looks into `o.inner`, so its caller
/// passes `&mut o.inner` as the view's root. Read off the returns' literals
/// before emission, since a caller may be emitted first; the return check
/// (`check_view_return`) compares each return against it, so a return this
/// misreads is refused, never rendered.
pub(crate) fn compute_view_ret_steps(s: &Shared) -> HashMap<salvo_core::ir::DeclId, Vec<Vec<String>>> {
    use salvo_core::ir::{Decl, Stmt};
    let mut out: HashMap<salvo_core::ir::DeclId, Vec<Vec<String>>> = HashMap::new();
    // A fn returning another's view is read after it: a fixpoint, bounded
    // by the chain's length.
    for _ in 0..8 {
        let mut next = HashMap::new();
        for d in s.decls.values() {
            let Decl::Fn(f) = d else { continue };
            let Some(body) = &f.body else { continue };
            let Some((name, _)) = s.view_of(&f.ret) else { continue };
            let Some(params) = ret_slot_params(s, f, &name) else { continue };
            let mut rets: Vec<&Expr> = Vec::new();
            super::body::walk_block(body, &mut |st| {
                if let Stmt::Return(Some(e), _) = st {
                    rets.push(e);
                }
            }, &mut |_| {});
            rets.extend(body.value.as_deref());
            let mut steps: Vec<Vec<String>> = Vec::new();
            for (k, p) in params.iter().enumerate() {
                let Some(param) = f.params.get(*p) else { continue };
                let found: Vec<Option<Vec<String>>> = rets.iter().map(|e| ret_slot_steps(s, &out, e, &name, k, param)).collect();
                let agreed = match found.first() {
                    Some(Some(first)) if found.iter().all(|x| x.as_ref() == Some(first)) => first.clone(),
                    _ => Vec::new(),
                };
                steps.push(agreed);
            }
            if steps.iter().any(|x| !x.is_empty()) {
                next.insert(f.id.clone(), steps);
            }
        }
        if next == out {
            break;
        }
        out = next;
    }
    out
}

/// [rs-view] The parameter each root slot of a fn's view result names: the
/// result's written roots, or (one slot) the one parameter it borrows.
pub(crate) fn ret_slot_params(s: &Shared, f: &FnDecl, name: &str) -> Option<Vec<usize>> {
    let slots = s.view_slot_count(name);
    let ret_roots = sig::ret_roots(s.slotted.of_fn(f));
    if ret_roots.len() == slots {
        return Some(ret_roots);
    }
    match (f.borrows.as_slice(), slots) {
        ([p], 1) => Some(vec![*p]),
        _ => None,
    }
}

/// [rs-view] The field path below `param` a read of it by fields alone
/// names (`o.inner`), past a view parameter's writable field (its root).
fn param_field_steps(s: &Shared, e: &Expr, param: &Param) -> Option<Vec<String>> {
    let e = e.through_arm();
    let ExprKind::Read { place, .. } = &super::body::peel_wrappers(e).kind else { return None };
    if place.root != param.local {
        return None;
    }
    let mut names: Vec<String> = Vec::new();
    for st in &place.steps {
        let salvo_core::ir::Step::Field(x) = st else { return None };
        names.push(x.clone());
    }
    if let Some((vn, _)) = s.view_of(&param.ty) {
        let first = names.first()?;
        let vf = s.struct_decl(&vn)?.fields.iter().find(|f| f.name == *first)?;
        if !writable_proj(&vf.ty) || s.view_slot_count(&vn) != 1 {
            return None;
        }
        names.remove(0);
    }
    Some(names)
}

/// [rs-view] The field path a returned view's slot `k` looks into below
/// `param`: a literal's writable fields of that slot each read off `param`
/// by fields alone, at one path, or a call answering a view whose slot's
/// argument is such a read (the callee's own path, `steps`, after it).
/// `None` for anything else.
fn ret_slot_steps(s: &Shared, steps: &HashMap<salvo_core::ir::DeclId, Vec<Vec<String>>>, e: &Expr, name: &str, k: usize, param: &Param) -> Option<Vec<String>> {
    let e = e.through_arm();
    let e = super::body::peel_wrappers(e);
    if let ExprKind::Call { target: FnRef::Decl(id), args, .. } = &e.kind {
        let callee = s.fn_decl(id)?;
        let (cn, _) = s.view_of(&callee.ret)?;
        if cn != name {
            return None;
        }
        let p = *ret_slot_params(s, callee, &cn)?.get(k)?;
        let mut names = param_field_steps(s, args.get(p)?, param)?;
        if s.view_of(&callee.params.get(p)?.ty).is_some() {
            return None;
        }
        names.extend(steps.get(id).and_then(|x| x.get(k)).cloned().unwrap_or_default());
        return Some(names);
    }
    let ExprKind::Construct { fields } = &e.kind else { return None };
    let mut found: Option<Vec<String>> = None;
    for (n, v) in fields {
        let Some(f) = s.struct_decl(name).and_then(|d| d.fields.iter().find(|f| f.name == *n)) else { continue };
        if !writable_proj(&f.ty) || s.field_slots(name, n) != [k] {
            continue;
        }
        let names = param_field_steps(s, v, param)?;
        match &found {
            None => found = Some(names),
            Some(prev) if *prev == names => {}
            Some(_) => return None,
        }
    }
    found
}
