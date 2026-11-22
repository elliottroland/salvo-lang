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
//! * host code answers borrows, never positions: a `platform` or
//!   `intrinsic` fn's result is a borrow, except std's own platform
//!   locators, whose position the backends write ([`is_platform_locator`]).
//!
//! The pass marks a position by renaming its `proj` qualifier to
//! [`POSITION`], a name no program can write (`ref` is a reserved word with
//! no grammar), which every later phase reads as "a position". It also
//! fills in the root a result leaves unwritten [proj-root]: every kept
//! non-scalar parameter for a read-only projection, the one candidate for a
//! writable one, and an error where a writable result's root is ambiguous or
//! several (a result with no root at all is [proj-infer]'s to report).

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
                let host = (f.platform || f.intrinsic) && !is_platform_locator(path, &f.name.name);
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
        mark_held_positions(&mut p.ty, false, &[], diags);
        lower_fn_types(&mut p.ty, generics);
    }
    let moved: Vec<String> = f
        .deductions
        .iter()
        .flatten()
        .filter(|d| matches!(d.kind, DeductionKind::Moved | DeductionKind::Deferred))
        .filter_map(|d| d.param_name().map(|n| n.name.clone()))
        .collect();
    // [proj-root] The parameters a result may be rooted in when it names
    // none: every kept one that is not a Copy scalar (a scalar is copied in,
    // never borrowed [copy-scalar-free]) and not an implicit.
    let candidates: Vec<Ident> = f
        .params
        .iter()
        .filter(|p| !p.implicit && !moved.contains(&p.name.name) && !crate::is_copy_scalar_type(&p.ty) && !scalar_under_quals(&p.ty))
        .map(|p| p.name.clone())
        .collect();
    // [proj-type-arg] [proj-type-var] The parameters that hold a `canbe
    // proj` type parameter as their element (`list: List<T>`): a
    // `proj(list) T` held in the result is a position at a `Mut`
    // instantiation. (Over a parameter without the opt-in it stays a
    // borrow: such a body cannot hold places.)
    let opted: Vec<String> = slotted.iter().cloned().collect();
    let elem_roots: Vec<(String, String)> = f
        .params
        .iter()
        .filter_map(|p| match &p.ty {
            Type::Named { base, .. } => base.args.iter().find_map(|a| match a {
                Type::Named { qualifiers, base: b } if b.args.is_empty() && opted.contains(&b.name.name) && qualifiers.iter().all(|q| q.name.name != "proj") => Some((p.name.name.clone(), b.name.name.clone())),
                _ => None,
            }),
            _ => None,
        })
        .collect();
    if let Some(rt) = &mut f.return_type {
        if !host {
            mark_generic_held(rt, false, &elem_roots);
        }
        let fill = lower_result(rt, generics, host, &candidates, diags);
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

/// A scalar under value qualifiers (`Idx(xs) Int`, `Pos Int`) is still a
/// scalar for the root rule.
fn scalar_under_quals(ty: &Type) -> bool {
    match ty {
        Type::Named { qualifiers, base } => {
            base.args.is_empty()
                && crate::is_copy_scalar_name(&base.name.name)
                && qualifiers.iter().all(|q| !is_projection(&q.name.name) && q.name.name != "Mut")
        }
        _ => false,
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

/// [proj-root] A result's projections: the position arm (if the result is
/// a locator's) and the roots left unwritten. Answers the root it filled in
/// first, for the derived-return summary.
fn lower_result(rt: &mut Type, generics: &[String], host: bool, candidates: &[Ident], diags: &mut Vec<Diagnostic>) -> Option<Ident> {
    let mut filled = None;
    if let Some(arm) = position_arm(rt) {
        if !host && writable(arm, generics) {
            let (quals, _) = top_quals(arm).expect("a position arm is qualified");
            let q = quals.iter_mut().find(|q| q.name.name == "proj").expect("a position arm has a proj");
            match root_count(q) {
                0 => match candidates {
                    [one] => q.from = vec![Ident { name: one.name.clone(), span: q.span }],
                    // No root at all is the checker's to report [proj-infer].
                    [] => {}
                    many => diags.push(Diagnostic::error(
                        messages::proj_root_ambiguous(&many.iter().map(|c| format!("`{}`", c.name)).collect::<Vec<_>>().join(", ")),
                        q.span,
                    )),
                },
                1 => {}
                _ => diags.push(Diagnostic::error(messages::proj_root_several(), q.span)),
            }
            q.name.name = POSITION.to_string();
            filled = q.from.iter().find(|r| !crate::roots::is_slot(r)).cloned();
        }
    }
    // [proj-root] A read-only projection with no root borrows from every
    // kept non-scalar parameter.
    if !candidates.is_empty() {
        fill_roots(rt, candidates, &mut filled);
    }
    // [proj-type-arg] A writable projection held in a list (`-> Mut
    // List<proj(list) Mut T>`) is a list of positions: each element is a
    // place in its one root, as a writable result is. A host fn declaring
    // one answers the positions itself.
    mark_held_positions(rt, false, candidates, diags);
    filled
}

/// [proj-type-arg] Marks every projection inside a type argument whose
/// element is written `Mut` (`List<proj(xs) Mut X>`) as a position, filling
/// its root by the writable rule (the one candidate, an error for several).
/// A projection over a bare type parameter stays a borrow: a list of
/// `proj(xs) T` holds positions only where its type says `Mut`.
fn mark_held_positions(ty: &mut Type, inside_arg: bool, candidates: &[Ident], diags: &mut Vec<Diagnostic>) {
    match ty {
        Type::Named { qualifiers, base } => {
            if inside_arg && qualifiers.iter().any(|q| q.name.name == "Mut") {
                if let Some(q) = qualifiers.iter_mut().find(|q| q.name.name == "proj") {
                    mark_position(q, candidates, diags);
                }
            }
            for a in &mut base.args {
                mark_held_positions(a, true, candidates, diags);
            }
        }
        Type::QualifiedGroup { qualifiers, base, .. } => {
            if inside_arg && qualifiers.iter().any(|q| q.name.name == "Mut") {
                if let Some(q) = qualifiers.iter_mut().find(|q| q.name.name == "proj") {
                    mark_position(q, candidates, diags);
                }
            }
            mark_held_positions(base, inside_arg, candidates, diags);
        }
        Type::Nullable { inner, .. } | Type::Array { elem: inner, .. } | Type::Spread { inner, .. } => mark_held_positions(inner, inside_arg, candidates, diags),
        Type::Union { arms, .. } | Type::Tuple { elems: arms, .. } => {
            for a in arms {
                mark_held_positions(a, inside_arg, candidates, diags);
            }
        }
        Type::Literal { .. } | Type::Fn { .. } => {}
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

fn mark_position(q: &mut TypeRef, candidates: &[Ident], diags: &mut Vec<Diagnostic>) {
    match root_count(q) {
        0 => match candidates {
            [one] => q.from = vec![Ident { name: one.name.clone(), span: q.span }],
            [] => {}
            many => diags.push(Diagnostic::error(
                messages::proj_root_ambiguous(&many.iter().map(|c| format!("`{}`", c.name)).collect::<Vec<_>>().join(", ")),
                q.span,
            )),
        },
        1 => {}
        _ => diags.push(Diagnostic::error(messages::proj_root_several(), q.span)),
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

/// Fills `from` on every wholesale projection of `ty` that names no root.
fn fill_roots(ty: &mut Type, candidates: &[Ident], first: &mut Option<Ident>) {
    let mut fill = |q: &mut TypeRef| {
        if is_projection(&q.name.name) && q.from.is_empty() {
            q.from = candidates.iter().map(|c| Ident { name: c.name.clone(), span: q.span }).collect();
            if first.is_none() {
                *first = q.from.first().cloned();
            }
        }
    };
    match ty {
        Type::Named { qualifiers, .. } => qualifiers.iter_mut().for_each(&mut fill),
        Type::QualifiedGroup { qualifiers, base, .. } => {
            qualifiers.iter_mut().for_each(&mut fill);
            fill_roots(base, candidates, first);
        }
        Type::Nullable { inner, .. } => fill_roots(inner, candidates, first),
        Type::Union { arms, .. } | Type::Tuple { elems: arms, .. } => {
            for a in arms {
                fill_roots(a, candidates, first);
            }
        }
        _ => {}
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
            lower_fn_types(t, self.generics);
        }
    }

    // [type-assert] `type!(place: T)` spells a position as a local's
    // annotation does.
    fn visit_expr(&mut self, expr: &mut Expr) {
        if let Expr::TypeAssert { ty: Some(t), .. } = expr {
            lower_annotation(t);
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
    mark_held_positions(t, false, &[], &mut Vec::new());
}
