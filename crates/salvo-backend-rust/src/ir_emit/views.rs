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

    /// [rs-view] What keeps a view struct from rendering as positions, if
    /// anything: the struct's own shape, checked once at its declaration.
    pub fn view_shape_refusal(&self, name: &str) -> Option<&'static str> {
        let s = self.struct_decl(name)?;
        let writable: Vec<&salvo_core::ir::Field> = s.fields.iter().filter(|f| writable_proj(&f.ty)).collect();
        let first = storage(&writable.first()?.ty);
        if writable.iter().any(|f| storage(&f.ty) != first) {
            return Some("a view whose writable fields have different types (so different roots, or one root seen two ways)");
        }
        if matches!(first, Ty::Var(_)) {
            return Some("a view whose writable field's type is a type parameter (its path from the root is not known)");
        }
        if s.fields.iter().any(|f| !writable_proj(&f.ty) && self.view_of(&storage(&f.ty)).is_some()) {
            return Some("a struct holding a writable view");
        }
        if s.fields.iter().any(|f| !writable_proj(&f.ty) && self.holds_proj(&f.ty)) {
            return Some("a view holding a read-only projection beside its writable one");
        }
        None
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
        let (name, args) = self.s.view_of(t)?;
        let s = self.s.struct_decl(&name)?;
        let f = s.fields.iter().find(|f| writable_proj(&f.ty))?;
        let subst: HashMap<String, Ty> = s.type_params.iter().map(|t| t.name.clone()).zip(args).collect();
        Some(storage(&super::decls::subst_ty(&f.ty, &subst)))
    }

    /// [rs-view] A view's hidden root parameter's Rust type: the root
    /// borrowed (an array root as the unsized `[T]`, so a run passes too).
    pub fn view_root_param_ty(&mut self, t: &Ty, mutable: bool) -> String {
        let root = self.view_root_ty(t).unwrap_or(Ty::Unknown);
        let r = self.unsized_ty(&root);
        if mutable { format!("&mut {r}") } else { format!("&{r}") }
    }

    /// [rs-view] A path that starts at a view, as one at the view's root:
    /// a first step into a writable field is the field's position there.
    pub fn norm_view(&mut self, root: &str, steps: &[SStep]) -> (String, Vec<SStep>) {
        let Some(v) = self.f.views.get(root).cloned() else { return (root.to_string(), steps.to_vec()) };
        let Some(SStep::Field(f)) = steps.first() else { return (root.to_string(), steps.to_vec()) };
        let Some(pt) = v.fields.iter().find(|(n, _)| n == f).map(|(_, p)| p.clone()) else { return (root.to_string(), steps.to_vec()) };
        let mut all = v.root.steps.clone();
        all.extend(self.steps_of_value(&pt, &format!("{root}.{}", super::rs_ident(f))));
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
            ExprKind::DropMut { value } => self.view_root_of(value, indent, pre),
            ExprKind::Read { place, .. } if place.steps.is_empty() => {
                let text = self.place_text(&salvo_core::ir::Place { root: place.root.clone(), steps: Vec::new() }, indent).0;
                match self.f.views.get(&text) {
                    Some(v) => Some(v.root.clone()),
                    None => {
                        self.error(messages::rs_view_unsupported("a view whose root is not known here (bound from something other than a call answering it or a literal)"));
                        None
                    }
                }
            }
            ExprKind::Call { target: FnRef::Decl(id), args, .. } => {
                let f = self.s.fn_decl(id)?;
                let [k] = f.borrows.as_slice() else {
                    self.error(messages::rs_view_unsupported("a view answered by a fn whose result looks into more than one parameter"));
                    return None;
                };
                let a = args.get(*k)?;
                if self.s.view_of(&f.params[*k].ty).is_some() {
                    self.error(messages::rs_view_unsupported("a view answered over another view (a view of a view)"));
                    return None;
                }
                self.anchor_handle(a, indent, pre)
            }
            ExprKind::Construct { fields } => {
                let (name, _) = self.s.view_of(&e.ty)?;
                let vf = self.view_fields(&name);
                let mut root: Option<Handle> = None;
                for (n, v) in fields {
                    let Some((_, pt)) = vf.iter().find(|(f, _)| f == n) else { continue };
                    let pt = pt.clone();
                    let (r, _) = self.view_field_pos(v, &pt, indent, pre)?;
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
            _ => {
                self.error(messages::rs_view_unsupported("a view computed here (bind it from a call answering it, or a literal)"));
                None
            }
        }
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
            if self.s.view_of(&p.ty).is_none() {
                continue;
            }
            let _ = f;
            let Some(a) = args.get(i) else { continue };
            let Some(root) = self.view_root_of(a, indent, pre) else {
                out.push("panic!()".to_string());
                continue;
            };
            let root = self.norm_handle(root);
            let mutable = !loc && p.mode == PassMode::LentMut;
            if seen.iter().any(|(h, m)| h.root == root.root && (*m || mutable)) {
                self.error(messages::rs_view_unsupported("two views of one root passed to one call that writes through one of them"));
            }
            seen.push((root.clone(), mutable));
            let code = if root.steps.is_empty() {
                self.proj_root(&root.root, mutable)
            } else {
                let place = self.render_path(&root.root, &root.steps, mutable);
                if mutable { format!("&mut {place}") } else { format!("&{place}") }
            };
            out.push(code);
        }
        out
    }

    /// [rs-view] Binds a fn's view parameters to their hidden roots: the
    /// parameter text each is read through, and the hidden parameters'
    /// declarations.
    pub fn bind_view_params(&mut self, params: &[Param], loc: bool) -> Vec<String> {
        let mut out = Vec::new();
        for (i, p) in params.iter().enumerate() {
            let Some((name, _)) = self.s.view_of(&p.ty) else { continue };
            let mutable = !loc && p.mode == PassMode::LentMut;
            let r = format!("__vr{i}_");
            let t = self.view_root_param_ty(&p.ty, mutable);
            out.push(format!("{r}: {t}"));
            self.f.kinds.insert(r.clone(), if mutable { Kind::RefMut } else { Kind::Ref });
            let fields = self.view_fields(&name);
            let text = super::body::rs_local(&p.local.0);
            self.f.views.insert(text, ViewBinding { root: Handle { root: r, steps: Vec::new() }, fields });
        }
        out
    }

    /// [rs-view] Records a view local's root.
    pub fn bind_view(&mut self, text: &str, ty: &Ty, root: Handle) {
        let Some((name, _)) = self.s.view_of(ty) else { return };
        let fields = self.view_fields(&name);
        self.f.views.insert(text.to_string(), ViewBinding { root, fields });
    }
}

/// [rs-view] A view local or parameter: the root its writable fields'
/// positions resolve against, and those fields' path types.
#[derive(Clone, Debug)]
pub struct ViewBinding {
    pub root: Handle,
    pub fields: Vec<(String, PathTy)>,
}
