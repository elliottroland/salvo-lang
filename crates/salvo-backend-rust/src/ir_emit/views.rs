//! [rs-view] A writable view on Rust is its **positions**: a struct holding
//! a `proj(d) Mut X` field stores, for that field, the path from the view's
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
            Ty::Named { name, args } if self.is_view_struct(name) => Some((name.clone(), args.clone())),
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
            Ty::Named { name, args } if (name == "List" || name == "Array") && args.len() == 1 => self.view_of(&storage(&args[0])),
            Ty::Array(e) => self.view_of(&storage(e)),
            _ => None,
        }
    }

    /// [rs-view] What keeps a view struct from rendering as positions, if
    /// anything: the struct's own shape, checked once at its declaration.
    pub fn view_shape_refusal(&self, name: &str) -> Option<&'static str> {
        let s = self.struct_decl(name)?;
        let writable: Vec<&salvo_core::ir::Field> = s.fields.iter().filter(|f| writable_proj(&f.ty)).collect();
        // A view field (a struct holding a view) looks into the same root.
        let mut roots: Vec<Ty> = writable.iter().map(|f| storage(&f.ty)).collect();
        for f in s.fields.iter().filter(|f| !writable_proj(&f.ty)) {
            let t = storage(&f.ty);
            if let Some((inner, _)) = self.view_in(&t) {
                if let Some(why) = self.view_shape_refusal(&inner) {
                    return Some(why);
                }
                roots.push(self.view_root_at(&t)?);
            }
        }
        let first = roots.first()?.clone();
        if roots.iter().any(|r| *r != first) {
            return Some("a view whose writable fields have different types (so different roots, or one root seen two ways)");
        }
        if matches!(first, Ty::Var(_)) {
            return Some("a view whose writable field's type is a type parameter (its path from the root is not known)");
        }
        if s.fields.iter().any(|f| !writable_proj(&f.ty) && self.view_in(&storage(&f.ty)).is_none() && self.holds_proj(&f.ty)) {
            return Some("a view holding a read-only projection beside its writable one");
        }
        None
    }

    /// [rs-view] The Salvo type of a view's root at a use of the view type:
    /// its writable fields' type, or the root of a view it holds, at the
    /// use's type arguments.
    pub fn view_root_at(&self, t: &Ty) -> Option<Ty> {
        let (name, args) = self.view_in(t)?;
        let s = self.struct_decl(&name)?;
        let subst: HashMap<String, Ty> = s.type_params.iter().map(|t| t.name.clone()).zip(args).collect();
        if let Some(f) = s.fields.iter().find(|f| writable_proj(&f.ty)) {
            return Some(storage(&super::decls::subst_ty(&f.ty, &subst)));
        }
        let f = s.fields.iter().find(|f| self.view_in(&storage(&f.ty)).is_some())?;
        self.view_root_at(&storage(&super::decls::subst_ty(&f.ty, &subst)))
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

    /// [rs-view] The Salvo type of a view's root at a use of the view type:
    /// its writable fields' type, at the use's type arguments.
    pub fn view_root_ty(&self, t: &Ty) -> Option<Ty> {
        self.s.view_root_at(t)
    }

    /// [rs-view] A view's hidden root parameter's Rust type: the root
    /// borrowed (an array root as the unsized `[T]`, so a run passes too).
    pub fn view_root_param_ty(&mut self, t: &Ty, mutable: bool) -> String {
        let root = self.view_root_ty(t).unwrap_or(Ty::Unknown);
        let r = self.unsized_ty(&root);
        if mutable { format!("&mut {r}") } else { format!("&{r}") }
    }

    /// [rs-view] The parameter a fn type's view result looks into, whole:
    /// the one its contract lends (`(d: Mut Deque<T>) -> Window<T>(d)`), or
    /// its one borrowed parameter. `None` when the type answers no view or
    /// names no one parameter.
    pub fn fn_ty_view_result_param(&self, t: &Ty) -> Option<usize> {
        let t = self.s.unalias(t);
        let Ty::Fn { params, ret, contract, .. } = t.strip_quals() else { return None };
        self.s.view_in(ret)?;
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

    /// [rs-view] The hidden roots a fn type's view parameters take, after
    /// its declared parameters, as each one's declared index and Rust type:
    /// `&mut` always, since a fn value may write through any view it is
    /// given (as locator closures take their anchor alongside, [rs-loc]).
    pub fn fn_ty_view_roots(&mut self, t: &Ty) -> Vec<(usize, String)> {
        let t = self.s.unalias(t);
        let Ty::Fn { params, .. } = t.strip_quals() else { return Vec::new() };
        let views: Vec<(usize, Ty)> = params.iter().enumerate().filter(|(_, p)| self.s.view_in(p).is_some()).map(|(i, p)| (i, p.clone())).collect();
        views.into_iter().map(|(i, p)| (i, self.view_root_param_ty(&p, true))).collect()
    }

    /// [rs-view] The hidden roots of a callee's fn-typed slot, read at the
    /// call's instantiation (a closure written for `(v: Window<T>)` at `T =
    /// Cell` takes a `&mut Deque<Cell>`).
    pub fn slot_view_roots(&mut self, slot: &Ty) -> Vec<(usize, String)> {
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
                out.push(self.view_root_arg(a, true, &mut seen, indent, pre));
            }
        }
        self.check_root_captures(args, &seen);
        out
    }

    /// [rs-view] The root a view argument passes alongside, borrowed `&mut`
    /// where `mutable`; refused where its root is not known, or where an
    /// earlier argument of the call (`seen`) is a view of the same root and
    /// either is written through.
    fn view_root_arg(&mut self, a: &Expr, mutable: bool, seen: &mut Vec<(Handle, bool)>, indent: usize, pre: &mut Vec<String>) -> String {
        let before = self.s.errors.len();
        let Some(root) = self.view_root_of(a, indent, pre) else {
            if self.s.errors.len() == before {
                self.error(messages::rs_view_unsupported("a view whose root is not known here"));
            }
            return "panic!()".to_string();
        };
        let root = self.norm_handle(root);
        if seen.iter().any(|(h, m)| h.root == root.root && (*m || mutable)) {
            self.error(messages::rs_view_unsupported("two views of one root passed to one call that writes through one of them (each would need the whole root lent `&mut`)"));
        }
        seen.push((root.clone(), mutable));
        if root.steps.is_empty() {
            self.proj_root(&root.root, mutable)
        } else {
            let place = self.render_path(&root.root, &root.steps, mutable);
            if mutable { format!("&mut {place}") } else { format!("&{place}") }
        }
    }

    /// [rs-canbe-proj] The position `arg` names in the list root `root`, if
    /// it is a handle one index step below it: what an element taken beside
    /// a list of positions passes (`contains(hurt, p)`).
    pub fn position_in(&mut self, arg: &Expr, root: &Handle, indent: usize, pre: &mut Vec<String>) -> Option<String> {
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
        // A view held in a field of a view: a view of the same root.
        if let Some(inner) = self.s.view_field_struct(&v.name, f) {
            let text = format!("{root}.{}", super::rs_ident(f));
            let fields = self.view_fields(&inner);
            let saved = self.f.views.insert(text.clone(), ViewBinding { root: v.root.clone(), fields, name: inner, deref: false });
            let out = self.norm_view(&text, &steps[1..]);
            match saved {
                Some(b) => self.f.views.insert(text, b),
                None => self.f.views.remove(&text),
            };
            return out;
        }
        let Some(pt) = v.fields.iter().find(|(n, _)| n == f).map(|(_, p)| p.clone()) else { return (root.to_string(), steps.to_vec()) };
        let mut all = v.root.steps.clone();
        let at = if v.deref { format!("(*{root}.{})", super::rs_ident(f)) } else { format!("{root}.{}", super::rs_ident(f)) };
        all.extend(self.steps_of_value(&pt, &at));
        all.extend(steps[1..].iter().cloned());
        self.norm_view(&v.root.root, &all)
    }

    /// [rs-view] A handle as one at its view's root, when it starts at a
    /// view: what two handles at one call compare.
    pub fn norm_handle(&mut self, h: Handle) -> Handle {
        let (root, steps) = self.norm_view(&h.root, &h.steps);
        Handle { root, steps }
    }

    /// [rs-view] The root a view-valued expression looks into: a view
    /// local's, the argument a call answering a view is lent at its result's
    /// root, or a literal's fields' common root. `None` (reported) for any
    /// other.
    pub fn view_root_of(&mut self, e: &Expr, indent: usize, pre: &mut Vec<String>) -> Option<Handle> {
        match &e.kind {
            ExprKind::DropMut { value } | ExprKind::Present { value } | ExprKind::BorrowAs { value, .. } => self.view_root_of(value, indent, pre),
            // A list of views: every element looks into one root.
            ExprKind::List(es) | ExprKind::Array(es) => self.common_view_root(es, indent, pre),
            // A list or optional answered from views (`List(a, b)`, `get(ws,
            // i)`): every view it is given looks into one root.
            // A constructor (no borrows) holds every view it is given; any
            // other call looks only into the parameters its result borrows.
            ExprKind::Call { target, args, .. } if self.s.view_of(&e.ty).is_none() && self.s.view_in(&e.ty).is_some() && !self.views_given(target, args).is_empty() => {
                let given = self.views_given(target, args);
                self.common_view_root(&given, indent, pre)
            }
            ExprKind::Read { place, .. } if place.steps.iter().all(|s| matches!(s, salvo_core::ir::Step::Field(_))) => {
                let text = self.place_text(&salvo_core::ir::Place { root: place.root.clone(), steps: Vec::new() }, indent).0;
                // A view held in a view's field looks into the same root.
                let mut name = self.f.views.get(&text).map(|v| v.name.clone());
                for s in &place.steps {
                    let salvo_core::ir::Step::Field(f) = s else { unreachable!() };
                    name = name.and_then(|n| self.s.view_field_struct(&n, f));
                }
                match self.f.views.get(&text).filter(|_| name.is_some()) {
                    Some(v) => Some(v.root.clone()),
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
                let Some(k) = self.fn_ty_view_result_param(&ty) else {
                    self.error(messages::rs_view_unsupported("a view answered by a fn value over no one parameter"));
                    return None;
                };
                let n = match self.s.unalias(&ty).strip_quals() {
                    Ty::Fn { params, .. } => params.len(),
                    _ => 0,
                };
                let Some(a) = args.get(args.len().saturating_sub(n) + k).cloned() else {
                    self.error(messages::rs_view_unsupported("a view answered by a fn value whose root argument is not found"));
                    return None;
                };
                if self.s.view_in(&a.ty).is_some() {
                    return self.view_root_of(&a, indent, pre);
                }
                let h = self.anchor_handle(&a, indent, pre);
                if h.is_none() {
                    self.error(messages::rs_view_unsupported("a view answered by a fn value over an argument that is not a known place"));
                }
                h
            }
            ExprKind::Call { target: FnRef::Decl(id), args, .. } => {
                let f = self.s.fn_decl(id)?;
                // Of the parameters the result looks into, the one holding
                // views (a pick from a list of views also reads its index).
                let viewish: Vec<usize> = f.borrows.iter().copied().filter(|k| args.get(*k).is_some_and(|a| self.s.view_in(&a.ty).is_some())).collect();
                let borrows = if viewish.len() == 1 { viewish } else { f.borrows.clone() };
                let [k] = borrows.as_slice() else {
                    self.error(messages::rs_view_unsupported("a view answered by a fn whose result looks into more than one parameter"));
                    return None;
                };
                let a = args.get(*k)?;
                // A view of a view: positions in the argument view's root.
                if self.s.view_in(&f.params[*k].ty).is_some() || self.s.view_in(&a.ty).is_some() {
                    return self.view_root_of(a, indent, pre);
                }
                self.anchor_handle(a, indent, pre)
            }
            ExprKind::Construct { fields } => {
                let (name, _) = self.s.view_of(&e.ty)?;
                let vf = self.view_fields(&name);
                let mut root: Option<Handle> = None;
                for (n, v) in fields {
                    let r = match vf.iter().find(|(f, _)| f == n) {
                        Some((_, pt)) => {
                            let pt = pt.clone();
                            self.view_field_pos(v, &pt, indent, pre)?.0
                        }
                        // A view held in the field: a view of the same root.
                        None if self.s.view_field_struct(&name, n).is_some() => self.view_root_of(v, indent, pre).map(|h| self.norm_handle(h))?,
                        None => continue,
                    };
                    match &root {
                        None => root = Some(r),
                        Some(prev) if prev.root == r.root && self.strip_prefix(prev, &r).is_some_and(|x| x.is_empty()) => {}
                        Some(_) => {
                            self.error(messages::rs_view_unsupported("a view literal whose writable fields look into different places"));
                            return None;
                        }
                    }
                }
                root
            }
            // A join (a pick with a default, `get(ws, 0) ?: …`): every path
            // that answers a view looks into one root; a path that never
            // answers (`unreachable!()`) adds none.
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
        let Some(bound) = self.f.views.get(container).map(|v| v.root.clone()) else { return };
        let mut pre = Vec::new();
        let Some(r) = self.view_root_of(value, indent, &mut pre).map(|h| self.norm_handle(h)) else { return };
        let bound = self.norm_handle(bound);
        let same = bound.root == r.root && self.strip_prefix(&bound, &r).is_some_and(|x| x.is_empty());
        if !same {
            self.error(messages::rs_view_unsupported("a view stored into a list of views that look into another place"));
        }
    }

    /// [rs-view] The one root a list's views look into.
    fn common_view_root(&mut self, es: &[Expr], indent: usize, pre: &mut Vec<String>) -> Option<Handle> {
        let mut root: Option<Handle> = None;
        for x in es {
            // An empty variadic tail adds no view.
            if matches!(&x.kind, ExprKind::List(v) | ExprKind::Array(v) if v.is_empty()) {
                continue;
            }
            let r = self.view_root_of(x, indent, pre).map(|h| self.norm_handle(h))?;
            match &root {
                None => root = Some(r),
                Some(prev) if prev.root == r.root && self.strip_prefix(prev, &r).is_some_and(|x| x.is_empty()) => {}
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
            if self.s.view_in(&p.ty).is_none() || (!loc && f.view_anchors.iter().any(|(v, _)| *v == i)) {
                continue;
            }
            let Some(a) = args.get(i) else { continue };
            let mutable = !loc && self.s.view_writes.contains(&(f.id.clone(), i));
            out.push(self.view_root_arg(a, mutable, &mut seen, indent, pre));
        }
        self.check_root_captures(args, &seen);
        out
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
                if let ExprKind::Read { place, .. } = &e.kind {
                    reached.push(place.root.0.clone());
                }
            });
        }
        for l in reached {
            let text = super::body::rs_local(&l);
            let mut roots = vec![text.clone()];
            if let Some(v) = self.f.views.get(&text).cloned() {
                roots.push(self.norm_handle(v.root).root);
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
            // [proj-anchor] A view anchored by its struct root (`w:
            // Window<T>(d)`) looks into the parameter `d` itself, which is
            // its root: no hidden root comes alongside.
            if let Some(&(_, k)) = anchors.iter().find(|(v, _)| *v == i) {
                let fields = self.view_fields(&name);
                let text = super::body::rs_local(&p.local.0);
                let root = super::rs_ident(&params[k].local.0);
                self.f.views.insert(text, ViewBinding { root: Handle { root, steps: Vec::new() }, fields, name: name.clone(), deref: false });
                continue;
            }
            let mutable = !loc && self.s.view_writes.contains(&(id.clone(), i));
            let r = format!("__vr{i}_");
            let t = self.view_root_param_ty(&p.ty, mutable);
            out.push(format!("{r}: {t}"));
            self.f.kinds.insert(r.clone(), if mutable { Kind::RefMut } else { Kind::Ref });
            let fields = self.view_fields(&name);
            let text = super::body::rs_local(&p.local.0);
            self.f.views.insert(text, ViewBinding { root: Handle { root: r, steps: Vec::new() }, fields, name: name.clone(), deref: false });
        }
        out
    }

    /// [rs-view] Records a view local's root.
    pub fn bind_view(&mut self, text: &str, ty: &Ty, root: Handle) {
        let Some((name, _)) = self.s.view_in(ty) else { return };
        let fields = self.view_fields(&name);
        self.f.views.insert(text.to_string(), ViewBinding { root, fields, name, deref: false });
    }
}

/// [rs-view] A view local or parameter: the root its writable fields'
/// positions resolve against, and those fields' path types.
#[derive(Clone, Debug)]
pub struct ViewBinding {
    pub root: Handle,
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
                    if let ExprKind::Call { target: FnRef::Local(_), args, .. } = &e.kind {
                        if args.iter().any(|a| s.view_in(&a.ty).is_some() && reaches(a, names)) {
                            writes = true;
                        }
                        return;
                    }
                    let ExprKind::Call { target: FnRef::Decl(id), args, .. } = &e.kind else { return };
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
    match &e.kind {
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
    match &super::body::peel_wrappers(e).kind {
        ExprKind::Read { place, .. } => names.contains(&place.root.0),
        ExprKind::Call { args, .. } | ExprKind::List(args) | ExprKind::Array(args) | ExprKind::Tuple(args) => args.iter().any(|a| reaches(a, names)),
        ExprKind::Construct { fields } => fields.iter().any(|(_, v)| reaches(v, names)),
        _ => false,
    }
}
