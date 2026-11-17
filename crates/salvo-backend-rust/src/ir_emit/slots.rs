//! [rs-proj-slot] [rs-proj-owner] Where a read-only projection may hold an
//! owned value beyond the body that made it, computed once over the program
//! before emission.
//!
//! A list into which both kinds flow is a list of `Slot`s (the checker marks
//! its stores [proj-slot-store]); a parameter that reads a list of
//! projections and is given such a list takes either representation, generic
//! over the element. A fn whose read-only projection result may be an owned
//! value it computes answers a `Slot`. Both are fixpoints over calls: a slot
//! list passed on makes the next parameter one, and a fn that returns the
//! result of a fn answering a `Slot` answers one too.

use std::collections::{HashMap, HashSet};

use salvo_core::ir::{Block, Decl, DeclId, Expr, ExprKind, FnDecl, FnKind, FnRef, PassMode, Stmt};
use salvo_core::types::Ty;

use super::body::{bare, peel_wrappers, slot_store, walk_block};
use super::{is_mut_borrow, is_proj};

/// The program's fns with bodies, by id.
fn fns<'p>(decls: &HashMap<DeclId, &'p Decl>) -> Vec<&'p FnDecl> {
    let mut out: Vec<&'p FnDecl> = Vec::new();
    for d in decls.values() {
        match d {
            Decl::Fn(f) if f.body.is_some() && f.kind == FnKind::Plain => out.push(f),
            _ => {}
        }
    }
    out
}

/// [rs-proj-slot] A parameter that may take a list of `Slot`s: a read-only
/// `List<proj X>` of a concrete `X`.
pub(crate) fn slot_param_ty(t: &Ty) -> Option<Ty> {
    if t.quals().iter().any(|q| q.name == "Mut") {
        return None;
    }
    match t.strip_quals() {
        Ty::Named { name, args } if name == "List" && args.len() == 1 && is_proj(&args[0]) && !is_mut_borrow(&args[0]) && args[0].value_arms().len() == 1 && !args[0].has_none_arm() => {
            let base = args[0].strip_top_proj();
            (!mentions_var(&base)).then_some(base)
        }
        _ => None,
    }
}

pub(crate) fn mentions_var(t: &Ty) -> bool {
    match t {
        Ty::Var(_) => true,
        Ty::Qualified { base, .. } => mentions_var(base),
        Ty::Named { args, .. } | Ty::Tuple(args) | Ty::Union(args) => args.iter().any(mentions_var),
        Ty::Array(e) => mentions_var(e),
        _ => false,
    }
}

/// The locals of a body that are lists of `Slot`s: a store's container, or a
/// parameter given one.
pub(crate) fn body_slot_lists(f: &FnDecl, params: &HashSet<(DeclId, usize)>) -> HashSet<String> {
    let mut out: HashSet<String> = f.params.iter().enumerate().filter(|(i, _)| params.contains(&(f.id.clone(), *i))).map(|(_, p)| p.local.0.clone()).collect();
    if let Some(b) = &f.body {
        walk_block(b, &mut |_| {}, &mut |e| {
            if let ExprKind::Call { args, .. } | ExprKind::MemberCall { args, .. } = &e.kind {
                for a in args {
                    if let Some(st) = slot_store(a) {
                        if let Some(l) = args.get(st.container).and_then(|x| bare(peel_wrappers(x))) {
                            out.insert(l.0.clone());
                        }
                    }
                }
            }
        });
    }
    out
}

/// [rs-proj-slot] The parameters given a list of `Slot`s somewhere: each
/// renders generic over its element.
pub(crate) fn compute_params(decls: &HashMap<DeclId, &Decl>) -> HashSet<(DeclId, usize)> {
    let fs = fns(decls);
    let mut params: HashSet<(DeclId, usize)> = HashSet::new();
    loop {
        let before = params.len();
        for f in &fs {
            let lists = body_slot_lists(f, &params);
            if lists.is_empty() {
                continue;
            }
            let Some(b) = &f.body else { continue };
            walk_block(b, &mut |_| {}, &mut |e| {
                let ExprKind::Call { target: FnRef::Decl(id), args, .. } = &e.kind else { return };
                let Some(Decl::Fn(callee)) = decls.get(id) else { return };
                if callee.body.is_none() || callee.kind != FnKind::Plain {
                    return;
                }
                for (i, a) in args.iter().enumerate() {
                    let given = bare(peel_wrappers(a)).is_some_and(|l| lists.contains(&l.0));
                    if given && callee.params.get(i).is_some_and(|p| p.mode != PassMode::Moved && slot_param_ty(&p.ty).is_some()) {
                        params.insert((id.clone(), i));
                    }
                }
            });
        }
        if params.len() == before {
            return params;
        }
    }
}

/// [rs-proj-owner] Whether a fn's declared result is a plain read-only
/// projection (not optional, not a union) a `Slot` can stand for.
pub(crate) fn slot_result_ty(t: &Ty) -> bool {
    is_proj(t) && !is_mut_borrow(t) && !t.has_none_arm() && t.value_arms().len() == 1
}

/// The values a body returns (its `return`s and its tail), outside lambdas.
fn returned<'b>(b: &'b Block, out: &mut Vec<&'b Expr>) {
    for s in &b.stmts {
        stmt_returns(s, out);
    }
    if let Some(v) = &b.value {
        out.push(v);
    }
}

fn stmt_returns<'b>(s: &'b Stmt, out: &mut Vec<&'b Expr>) {
    match s {
        Stmt::Return(Some(e), _) => out.push(e),
        Stmt::Loop { body, .. } | Stmt::ForEach { body, .. } => {
            for s in &body.stmts {
                stmt_returns(s, out);
            }
        }
        Stmt::Expr(e) => expr_returns(e, out),
        _ => {}
    }
}

fn expr_returns<'b>(e: &'b Expr, out: &mut Vec<&'b Expr>) {
    let blocks: Vec<&Block> = match &e.kind {
        ExprKind::Branch { arms, otherwise, .. } => arms.iter().map(|(_, b)| b).chain(otherwise.iter()).collect(),
        ExprKind::Switch { arms, .. } => arms.iter().map(|a| &a.body).collect(),
        _ => Vec::new(),
    };
    for b in blocks {
        for s in &b.stmts {
            stmt_returns(s, out);
        }
    }
}

/// [rs-proj-owner] A returned value that may be an owned value the body
/// computed: one the checker marked held (a string literal is a `&'static
/// str`), or a call of a fn that answers a `Slot`.
pub(crate) fn may_return_owned(e: &Expr, answers: &HashSet<DeclId>) -> bool {
    match &peel_wrappers(e).kind {
        ExprKind::Held { value, slot: None, .. } => !matches!(value.kind, ExprKind::Str(_)),
        ExprKind::Call { target: FnRef::Decl(id), .. } => answers.contains(id),
        _ => false,
    }
}

/// [rs-proj-owner] The fns whose read-only projection result may be an
/// owned value they compute: each answers a `Slot`.
pub(crate) fn compute_answers(decls: &HashMap<DeclId, &Decl>) -> HashSet<DeclId> {
    let fs = fns(decls);
    let mut answers: HashSet<DeclId> = HashSet::new();
    loop {
        let before = answers.len();
        for f in &fs {
            if answers.contains(&f.id) || !slot_result_ty(&f.ret) || f.throws.is_some() || f.type_params.iter().any(|t| t.canbe_proj) {
                continue;
            }
            let Some(b) = &f.body else { continue };
            let mut rs = Vec::new();
            returned(b, &mut rs);
            if rs.iter().any(|e| may_return_owned(e, &answers)) {
                answers.insert(f.id.clone());
            }
        }
        if answers.len() == before {
            return answers;
        }
    }
}
