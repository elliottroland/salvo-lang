//! [proj-root] [proj-handle] Which projections are **positions**.
//!
//! A projection `proj(c) T` is spelled one way, and the checker tells two
//! kinds apart: a *position* (a place in `c` that may be written through
//! when its element is `Mut`, which a locator answers) and a plain *borrow*
//! (readable only). Which one a declaration means is decided by its declared
//! type alone, never by a call site (user decisions 2026-11-15, Q2):
//!
//! * a fn result `proj(c) Mut X`, or `proj(c) T` over a type parameter `T`
//!   (which a call may instantiate at a `Mut` type), on the result itself or
//!   on the present arm of an optional, makes the fn a **locator**: its
//!   result is a position, and its body must answer a place;
//! * any other projection in a result is a borrow (a concrete read-only
//!   `proj(c) X`, or one wrapped in another arm such as an iterator's
//!   `Emitted (proj(p) T) | Finished`);
//! * a parameter `a: proj(c) …` naming another parameter is a position
//!   anchored in `c` [proj-anchor], and `p: proj Mut X` is a position the
//!   caller materializes (the same as a kept `p: Mut X`);
//! * a local annotated `proj … Mut X` is a position;
//! * an `intrinsic` fn's result, and a std `platform` fn's, is a borrow,
//!   except std's own platform locators, whose position the backends write
//!   ([`is_platform_locator`]); a program's `platform` fn is read as a Salvo
//!   fn of its signature is: its host is trusted to answer the position the
//!   backend asks for.
//!
//! The pass marks a position by renaming its `proj` qualifier to
//! [`POSITION`], a name no program can write (`ref` is a reserved word with
//! no grammar), which every later phase reads as "a position". A result
//! names its roots or it has none [proj-root]: a writable one naming
//! several is an error here, and one naming none is [proj-infer]'s to
//! report.

use crate::ast::*;
use crate::diag::Diagnostic;
use crate::messages;
use crate::visit_mut::{self, MutVisitor};

/// The internal name of a position's qualifier: a `proj` the checker may
/// write through. Printed as `proj` everywhere a type is shown.
pub const POSITION: &str = "ref";

/// Whether a qualifier name is a projection, either kind.
pub fn is_projection(name: &str) -> bool {
    name == "proj" || name == POSITION
}

/// [rs-loc] std's platform locators: host primitives whose position each
/// backend writes itself (the index under a bounds test, a map entry's
/// slot), so their results are positions though host code answers them.
pub fn is_platform_locator(module: &str, name: &str) -> bool {
    use crate::known::{GET_AT_FN, GET_FN, GET_PRESENT_FN};
    match module {
        "std.core.list" => name == GET_FN || name == GET_AT_FN || name == crate::known::SLICE_FN,
        "std.core.deque" => name == GET_FN || name == GET_AT_FN,
        "std.core.map" => name == GET_FN || name == GET_PRESENT_FN,
        // [col-slice] The range step and a list's slice: a run of the
        // root's elements, which each backend writes as its own range.
        "std.core.array" => name == crate::known::RANGE_STEP_FN,
        _ => false,
    }
}

/// Marks every position in `module` (the file of module `path`) and fills
/// in the roots its results leave unwritten.
pub fn lower(module: &mut Module, path: &str) -> Vec<Diagnostic> {
    let mut diags = Vec::new();
    let struct_generics: Vec<(String, Vec<String>)> = module
        .items
        .iter()
        .filter_map(|it| match it {
            Item::Struct(s) => Some((s.name.name.clone(), names(&s.generics))),
            Item::Type(t) => Some((t.name.name.clone(), Vec::new())),
            _ => None,
        })
        .collect();
    for item in &mut module.items {
        match item {
            Item::Fn(f) => {
                let mut generics = names(&f.generics);
                if let Some(owner) = &f.scoped_to {
                    if let Some((_, gs)) = struct_generics.iter().find(|(n, _)| *n == owner.name) {
                        generics.extend(gs.iter().cloned());
                    }
                }
                // [platform-proj] A program's host answers positions as a
                // Salvo fn's body does; std's are readers but for its own
                // locators.
                let std = path == "std" || path.starts_with("std.");
                let host = (f.intrinsic || (f.platform && std)) && !is_platform_locator(path, &f.name.name);
                lower_fn(f, &generics, host, &mut diags);
            }
            Item::Effect(e) => {
                let outer = names(&e.generics);
                for m in &mut e.fns {
                    let mut generics = outer.clone();
                    generics.extend(names(&m.generics));
                    lower_fn(m, &generics, false, &mut diags);
                }
            }
            Item::Handler(h) => {
                let outer = names(&h.generics);
                for m in &mut h.fns {
                    let mut generics = outer.clone();
                    generics.extend(names(&m.generics));
                    lower_fn(m, &generics, false, &mut diags);
                }
            }
            Item::Fns(g) => {
                let outer = names(&g.generics);
                for m in &mut g.fns {
                    let mut generics = outer.clone();
                    generics.extend(names(&m.generics));
                    lower_fn(m, &generics, false, &mut diags);
                }
            }
            Item::Qualifier(q) => {
                let outer = names(&q.generics);
                for m in &mut q.fns {
                    let mut generics = outer.clone();
                    generics.extend(names(&m.generics));
                    lower_fn(m, &generics, false, &mut diags);
                }
            }
            // [proj-type-arg] A struct field's held writable projections
            // are positions, as a parameter's are (`items: Mut List<proj(e)
            // Mut Player>` holds what `filter` answers).
            Item::Struct(s) => {
                for field in &mut s.fields {
                    if let Some(t) = &mut field.ty {
                        mark_held_places(t);
                    }
                }
            }
            _ => {}
        }
    }
    diags
}

fn names(ids: &[Ident]) -> Vec<String> {
    ids.iter().map(|i| i.name.clone()).collect()
}

fn lower_fn(f: &mut FnDecl, generics: &[String], host: bool, diags: &mut Vec<Diagnostic>) {
    // [proj-root-slot] A type variable's own slot (`proj(?r) T`) says what
    // binds the variable, not that the fn answers a place: the rules below
    // do not see it.
    let slotted = crate::roots::slotted_vars(f);
    let own = crate::roots::own_slot_quals(f);
    set_own_slots(f, &own, OWN_SLOT);
    lower_fn_marked(f, generics, host, &slotted, diags);
    set_own_slots(f, &own, "proj");
}

/// The name an own slot's qualifier has while the pass runs.
const OWN_SLOT: &str = "\u{1}proj";

/// Renames every own-slot qualifier of `f`'s signature
/// (`roots::own_slot_quals`, by span) to `to`.
fn set_own_slots(f: &mut FnDecl, own: &[crate::span::Span], to: &str) {
    struct Own<'a>(&'a [crate::span::Span], &'a str);
    impl MutVisitor for Own<'_> {
        fn visit_type(&mut self, t: &mut Type) {
            if let Type::Named { qualifiers, .. } = t {
                for q in qualifiers.iter_mut().filter(|q| self.0.contains(&q.span)) {
                    q.name.name = self.1.to_string();
                }
            }
        }
    }
    let mut v = Own(own, to);
    for p in &mut f.params {
        visit_mut::walk_type(&mut v, &mut p.ty);
    }
    if let Some(t) = &mut f.return_type {
        visit_mut::walk_type(&mut v, t);
    }
    for g in &mut f.implicit_groups {
        for a in &mut g.args {
            visit_mut::walk_type(&mut v, a);
        }
    }
}

/// How many roots a projection names for the rules below: its named roots,
/// or one for slots alone (bound at each call to the caller's roots).
fn root_count(q: &TypeRef) -> usize {
    match q.from.iter().filter(|r| !crate::roots::is_slot(r)).count() {
        0 if !q.from.is_empty() => 1,
        n => n,
    }
}

fn lower_fn_marked(f: &mut FnDecl, generics: &[String], host: bool, slotted: &std::collections::BTreeSet<String>, diags: &mut Vec<Diagnostic>) {
    for p in &mut f.params {
        lower_param(&mut p.ty);
        // [proj-type-arg-param] A writable projection held in a parameter's type
        // (`ps: List<proj Mut Player>`) is a list of places in the caller's
        // values; its root, when unwritten, is the caller's to know.
        mark_held_positions(&mut p.ty, false, diags);
        lower_fn_types(&mut p.ty, generics);
    }
    // [proj-type-arg] [proj-type-var] The parameters that hold a type
    // parameter as their element (`list: List<T>`, slotted or not): a
    // `proj(list) T` held in the result is a position at a `Mut`
    // instantiation, a place in `list` as a top-level `proj(list) T` is.
    let elem_roots: Vec<(String, String)> = f
        .params
        .iter()
        .filter_map(|p| match &p.ty {
            Type::Named { base, .. } => base.args.iter().find_map(|a| match a {
                Type::Named { qualifiers, base: b } if b.args.is_empty() && (slotted.contains(&b.name.name) || generics.contains(&b.name.name)) && qualifiers.iter().all(|q| q.name.name != "proj") => Some((p.name.name.clone(), b.name.name.clone())),
                _ => None,
            }),
            _ => None,
        })
        .collect();
    if let Some(rt) = &mut f.return_type {
        if !host {
            mark_generic_held(rt, false, &elem_roots);
        }
        let fill = lower_result(rt, generics, host, diags);
        if f.derived_return.is_none() {
            f.derived_return = fill.or_else(|| crate::parser::first_proj_source(rt));
        }
        // [proj-infer] [proj-root-slot] What the result derives from names a
        // parameter: a slot's is the first parameter writing it (a type
        // variable's own slot is no projection of the result's).
        if f.derived_return.as_ref().is_some_and(crate::roots::is_slot) {
            f.derived_return = crate::parser::first_proj_source(rt).and_then(|d| {
                if !crate::roots::is_slot(&d) {
                    return Some(d);
                }
                let p = f.params.iter().find(|p| crate::roots::names_slot(&p.ty, &d.name))?;
                Some(Ident { name: p.name.name.clone(), span: d.span })
            });
        }
        lower_fn_types(rt, generics);
    }
    if let Some(body) = &mut f.body {
        let mut v = Locals { generics, elem_roots: &elem_roots };
        visit_mut::walk_block(&mut v, body);
    }
}

/// A parameter's own projection: anchored (`proj(c) …` naming another
/// parameter) or writable (`proj Mut X`) is a position.
fn lower_param(ty: &mut Type) {
    let Some((quals, _)) = top_quals(ty) else { return };
    let Some(i) = quals.iter().position(|q| q.name.name == "proj") else { return };
    // An anchor naming no other parameter is the checker's to report; a
    // slot is the caller's root, no anchor.
    let anchored = quals[i].from.iter().any(|r| !crate::roots::is_slot(r));
    let writable = quals.iter().any(|q| q.name.name == "Mut");
    if anchored || writable {
        quals[i].name.name = POSITION.to_string();
    }
}

/// The qualifiers on a type's top level, and its base when it is a named
/// type.
fn top_quals(ty: &mut Type) -> Option<(&mut Vec<TypeRef>, Option<&TypeRef>)> {
    match ty {
        Type::Named { qualifiers, base } => Some((qualifiers, Some(&*base))),
        Type::QualifiedGroup { qualifiers, .. } => Some((qualifiers, None)),
        _ => None,
    }
}

/// [proj-root] A result's projections: the position arm, if the result is
/// a locator's. A result names its roots or it has none: a projection with
/// no root is the checker's to report [proj-infer]. Answers the position's
/// root, for the derived-return summary.
fn lower_result(rt: &mut Type, generics: &[String], host: bool, diags: &mut Vec<Diagnostic>) -> Option<Ident> {
    let mut filled = None;
    if let Some(arm) = position_arm(rt) {
        if !host && writable(arm, generics) {
            let (quals, _) = top_quals(arm).expect("a position arm is qualified");
            let q = quals.iter_mut().find(|q| q.name.name == "proj").expect("a position arm has a proj");
            if root_count(q) > 1 {
                diags.push(Diagnostic::error(messages::proj_root_several(), q.span));
            }
            q.name.name = POSITION.to_string();
            filled = q.from.iter().find(|r| !crate::roots::is_slot(r)).cloned();
        }
    }
    // [proj-type-arg] A writable projection held in a list (`-> Mut
    // List<proj(list) Mut T>`) is a list of positions: each element is a
    // place in its one root, as a writable result is. A host fn declaring
    // one answers the positions itself.
    mark_held_positions(rt, false, diags);
    filled
}

/// [proj-type-arg] Marks every projection inside a type argument whose
/// element is written `Mut` (`List<proj(xs) Mut X>`) as a position (one
/// root: several are an error).
/// A projection over a bare type parameter stays a borrow: a list of
/// `proj(xs) T` holds positions only where its type says `Mut`.
fn mark_held_positions(ty: &mut Type, inside_arg: bool, diags: &mut Vec<Diagnostic>) {
    mark_held(ty, inside_arg, &mut |q| mark_position(q, diags));
}

/// [proj-type-arg] [proj-local] A written annotation's held writable
/// projections (a local's, a lambda parameter's, a struct field's: `Mut
/// List<proj(squad) Mut Player>`) are positions, as a parameter's are, so
/// the annotation is the type `filter` answers. One written over several
/// roots stays a borrow, as at a local's top level: a position is in one
/// container.
fn mark_held_places(ty: &mut Type) {
    mark_held(ty, false, &mut |q| {
        if q.from.len() <= 1 {
            q.name.name = POSITION.to_string();
        }
    });
}

fn mark_held(ty: &mut Type, inside_arg: bool, mark: &mut dyn FnMut(&mut TypeRef)) {
    match ty {
        Type::Named { qualifiers, base } => {
            if inside_arg && qualifiers.iter().any(|q| q.name.name == "Mut") {
                if let Some(q) = qualifiers.iter_mut().find(|q| q.name.name == "proj") {
                    mark(q);
                }
            }
            for a in &mut base.args {
                mark_held(a, true, mark);
            }
        }
        Type::QualifiedGroup { qualifiers, base, .. } => {
            if inside_arg && qualifiers.iter().any(|q| q.name.name == "Mut") {
                if let Some(q) = qualifiers.iter_mut().find(|q| q.name.name == "proj") {
                    mark(q);
                }
            }
            mark_held(base, inside_arg, mark);
        }
        Type::Nullable { inner, .. } | Type::Array { elem: inner, .. } | Type::Spread { inner, .. } => mark_held(inner, inside_arg, mark),
        Type::Union { arms, .. } | Type::Tuple { elems: arms, .. } => {
            for a in arms {
                mark_held(a, inside_arg, mark);
            }
        }
        Type::Fn { params, ret, .. } => {
            // A fn type's parameters and result are written types too
            // (`f: (h: Mut List<proj(squad) Mut Player>) -> Int` takes what
            // a lambda written so takes).
            for p in params {
                mark_held(p, false, mark);
            }
            mark_held(ret, false, mark);
        }
        Type::Literal { .. } => {}
    }
}

/// [proj-type-arg] [proj-type-var] Marks a `proj(list) T` held inside a
/// result's type argument as a position when `list` holds `T` as its
/// element (`filter`'s `Mut List<proj(list) T>`): at `T = Mut X` each is a
/// place in `list`, as a top-level `proj(list) T` is; at a read-only `T` it
/// is a read-only projection.
fn mark_generic_held(ty: &mut Type, inside_arg: bool, elem_roots: &[(String, String)]) {
    match ty {
        Type::Named { qualifiers, base } => {
            if inside_arg && base.args.is_empty() {
                if let Some(q) = qualifiers.iter_mut().find(|q| q.name.name == "proj") {
                    if let [root] = q.from.as_slice() {
                        if elem_roots.iter().any(|(p, t)| *p == root.name && *t == base.name.name) {
                            q.name.name = POSITION.to_string();
                        }
                    }
                }
            }
            for a in &mut base.args {
                mark_generic_held(a, true, elem_roots);
            }
        }
        Type::QualifiedGroup { base, .. } | Type::Nullable { inner: base, .. } | Type::Array { elem: base, .. } | Type::Spread { inner: base, .. } => mark_generic_held(base, inside_arg, elem_roots),
        Type::Union { arms, .. } | Type::Tuple { elems: arms, .. } => {
            for a in arms {
                mark_generic_held(a, inside_arg, elem_roots);
            }
        }
        Type::Literal { .. } | Type::Fn { .. } => {}
    }
}

fn mark_position(q: &mut TypeRef, diags: &mut Vec<Diagnostic>) {
    if root_count(q) > 1 {
        diags.push(Diagnostic::error(messages::proj_root_several(), q.span));
    }
    q.name.name = POSITION.to_string();
}

/// The type a result's position would sit on: the result itself, or the
/// present arm of an optional (`proj(c) T?`, `(proj(c) T)?`).
fn position_arm(rt: &mut Type) -> Option<&mut Type> {
    fn is_proj_top(t: &Type) -> bool {
        match t {
            Type::Named { qualifiers, .. } | Type::QualifiedGroup { qualifiers, .. } => qualifiers.iter().any(|q| q.name.name == "proj"),
            _ => false,
        }
    }
    fn is_none(t: &Type) -> bool {
        matches!(t, Type::Named { qualifiers, base } if qualifiers.is_empty() && base.name.name == "None" && base.args.is_empty())
    }
    if is_proj_top(rt) {
        return Some(rt);
    }
    match rt {
        Type::Nullable { inner, .. } if is_proj_top(inner) => Some(inner),
        Type::Union { arms, .. } if arms.iter().filter(|a| !is_none(a)).count() == 1 && arms.iter().any(is_none) => {
            arms.iter_mut().find(|a| !is_none(a)).filter(|a| is_proj_top(a))
        }
        _ => None,
    }
}

/// Whether a projected arm may be written through: its element carries
/// `Mut`, or is a bare type parameter (a call may instantiate it at a `Mut`
/// type). A nullable inside the arm (`proj(c) T?`) is looked through.
fn writable(arm: &Type, generics: &[String]) -> bool {
    match arm {
        Type::Named { qualifiers, base } => {
            qualifiers.iter().any(|q| q.name.name == "Mut")
                || (base.args.is_empty() && generics.contains(&base.name.name) && !qualifiers.iter().any(|q| !is_projection(&q.name.name) && q.name.name != OWN_SLOT))
        }
        Type::QualifiedGroup { qualifiers, base, .. } => {
            qualifiers.iter().any(|q| q.name.name == "Mut") || writable_inner(base, generics)
        }
        _ => false,
    }
}

fn writable_inner(t: &Type, generics: &[String]) -> bool {
    match t {
        Type::Nullable { inner, .. } => writable_inner(inner, generics),
        Type::Named { qualifiers, base } => {
            qualifiers.iter().any(|q| q.name.name == "Mut")
                || (qualifiers.iter().all(|q| q.name.name == OWN_SLOT) && base.args.is_empty() && generics.contains(&base.name.name))
        }
        _ => false,
    }
}

/// [proj-handle] A fn type whose result is a writable projection is a
/// locator's type: its value answers a position (a locator closure).
fn lower_fn_types(ty: &mut Type, generics: &[String]) {
    let mut v = FnTypes { generics };
    visit_mut::walk_type(&mut v, ty);
}

struct FnTypes<'g> {
    generics: &'g [String],
}

impl MutVisitor for FnTypes<'_> {
    fn visit_type(&mut self, ty: &mut Type) {
        if let Type::Fn { ret, .. } = ty {
            if let Some(arm) = position_arm(ret) {
                if writable(arm, self.generics) {
                    if let Some((quals, _)) = top_quals(arm) {
                        if let Some(q) = quals.iter_mut().find(|q| q.name.name == "proj") {
                            q.name.name = POSITION.to_string();
                        }
                    }
                }
            }
        }
    }
}

/// A local annotated with a writable projection is a position: `let h:
/// proj Mut Counter = get(xs, 0) ?: return`.
struct Locals<'g> {
    generics: &'g [String],
    elem_roots: &'g [(String, String)],
}

impl MutVisitor for Locals<'_> {
    fn visit_stmt(&mut self, stmt: &mut Stmt) {
        if let Stmt::Let { ty: Some(t), .. } = stmt {
            lower_local_annotation(t);
            mark_generic_held(t, false, self.elem_roots);
            mark_held_places(t);
            lower_fn_types(t, self.generics);
        }
    }

    // [type-assert] `type!(place: T)` spells a position as a local's
    // annotation does.
    fn visit_expr(&mut self, expr: &mut Expr) {
        if let Expr::TypeAssert { ty: Some(t), .. } = expr {
            lower_annotation(t);
        }
        // [proj-type-arg] A lambda parameter's written type is an
        // annotation too.
        if let Expr::Lambda { params, .. } = expr {
            for p in params {
                if let Some(t) = &mut p.ty {
                    mark_held_places(t);
                }
            }
        }
    }
}

fn lower_local_annotation(t: &mut Type) {
    if let Some(arm) = position_arm(t) {
        let explicit_mut = match arm {
            Type::Named { qualifiers, .. } | Type::QualifiedGroup { qualifiers, .. } => qualifiers.iter().any(|q| q.name.name == "Mut"),
            _ => false,
        };
        if explicit_mut {
            if let Some((quals, _)) = top_quals(arm) {
                // [proj-root-slot] A position is in one container: a
                // projection written over several roots (`proj(squad | other)
                // Mut Player`, what a slot's join answers) is a borrow.
                if let Some(q) = quals.iter_mut().find(|q| q.name.name == "proj" && q.from.len() <= 1) {
                    q.name.name = POSITION.to_string();
                }
            }
        }
    }
}

/// [type-assert] [test-data] A type that asserts a place's type (`type!(x:
/// T)`, a checker data annotation's `//~ type[T]`) spells a position as a
/// local's annotation does: a writable projection is one, at the top
/// (`proj(xs) Mut Array<Int>`) or held inside (`List<proj(xs) Mut X>`).
pub fn lower_annotation(t: &mut Type) {
    lower_local_annotation(t);
    mark_held_positions(t, false, &mut Vec::new());
}
