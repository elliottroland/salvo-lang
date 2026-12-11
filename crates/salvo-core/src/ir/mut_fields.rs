//! [struct-field-canbe-mut] A field declared `Mut` stays writable inside a
//! read-only value, as a `Mut` element does inside a read-only list: a write
//! into it changes the caller's value in place. So a kept parameter whose
//! type holds such a field, and which the fn writes into (directly, through
//! a local bound from it, or by handing it to a parameter lent mutably), is
//! lent mutably [fn-param-mode]: the callee changes it in place. The write
//! decides, not the type alone: a fn that only reads such a value (most of a
//! container's own fns, `struct ArrayList<T> { items: Mut Array<T>, … }`)
//! leaves it as it was, so it is lent.
//!
//! This runs over the built IR, after the checker recorded
//! `Checked::param_modes`, so the two disagree on these parameters (ROADMAP
//! §0ce, transitional: the checker should record the promoted mode).

use std::collections::{HashMap, HashSet};

use crate::ir::walk;
use crate::ir::*;
use crate::types::Ty;
use crate::types::UnionForm;

/// Whether a value of `ty` holds a field declared `Mut` that is the value's
/// own (not a view's projection field), at any depth through fields, type
/// arguments, optionals, unions, tuples and arrays. `fields` answers a
/// struct's declared field types, by the name a type spells it with.
pub fn holds_mut_field(ty: &Ty, fields: &dyn Fn(&str) -> Option<Vec<Ty>>) -> bool {
    holds(ty, fields, &mut Vec::new())
}

fn holds(ty: &Ty, structs: &dyn Fn(&str) -> Option<Vec<Ty>>, seen: &mut Vec<String>) -> bool {
    // [tag-claims] A tag holds its payload's claims.
    match ty.untag().walk_form() {
        UnionForm::One(Ty::Qualified { base, .. }) => holds(base, structs, seen),
        UnionForm::Arms(arms) | UnionForm::One(Ty::Tuple(arms)) => arms.iter().any(|a| holds(a, structs, seen)),
        UnionForm::One(Ty::Array(e)) => holds(e, structs, seen),
        UnionForm::One(Ty::Named { name, args, .. }) => {
            if args.iter().any(|a| holds(a, structs, seen)) {
                return true;
            }
            if seen.contains(name) {
                return false;
            }
            seen.push(name.clone());
            let Some(fs) = structs(name) else { return false };
            fs.iter().any(|f| !f.is_proj() && (carries_mut(f) || holds(f, structs, seen)))
        }
        _ => false,
    }
}

fn carries_mut(ty: &Ty) -> bool {
    ty.is_mut()
}

/// The parameter modes a body's calls are read against: the program's fns
/// by id, and the effects' members by (effect, index).
struct Modes {
    fns: HashMap<DeclId, Vec<PassMode>>,
    members: HashMap<(DeclId, usize), Vec<PassMode>>,
}

impl Modes {
    fn of(program: &Program) -> Modes {
        let mut fns = HashMap::new();
        let mut members = HashMap::new();
        for d in program.modules.iter().flat_map(|m| &m.decls) {
            match d {
                Decl::Fn(f) => {
                    fns.insert(f.id, f.params.iter().map(|p| p.mode).collect());
                }
                Decl::Interface(i) => {
                    for (k, m) in i.members.iter().enumerate() {
                        members.insert((i.id, k), m.params.iter().map(|p| p.mode).collect());
                    }
                }
                _ => {}
            }
        }
        Modes { fns, members }
    }
}

/// Lends mutably every kept parameter of a top-level fn whose type holds a
/// `Mut` field ([`holds_mut_field`]) and which the fn writes into, to a fixed
/// point over the calls between the program's fns; then records every fn's
/// [`FnDecl::writes`]. `key_of` names a struct declaration the way types
/// name it.
pub fn promote(program: &mut Program, key_of: &dyn Fn(&StructDecl) -> String) {
    let mut structs: HashMap<String, Vec<Ty>> = HashMap::new();
    for m in &program.modules {
        for d in &m.decls {
            if let Decl::Struct(s) = d {
                let fields: Vec<Ty> = s.fields.iter().map(|f| f.ty.clone()).collect();
                structs.entry(s.name.clone()).or_insert_with(|| fields.clone());
                structs.insert(key_of(s), fields);
            }
        }
    }
    let find = |n: &str| structs.get(n).cloned();
    // The candidates: (module, decl, param) of a lent parameter whose type
    // holds a `Mut` field.
    let mut candidates: Vec<(usize, usize, usize)> = Vec::new();
    for (mi, m) in program.modules.iter().enumerate() {
        for (di, d) in m.decls.iter().enumerate() {
            let Decl::Fn(f) = d else { continue };
            if f.body.is_none() {
                continue;
            }
            for (pi, p) in f.params.iter().enumerate() {
                if p.mode == PassMode::Lent && !matches!(p.ty.strip_quals(), Ty::Fn { .. }) && holds_mut_field(&p.ty, &find) {
                    candidates.push((mi, di, pi));
                }
            }
        }
    }
    while !candidates.is_empty() {
        let modes = Modes::of(program);
        let mut changed = false;
        for &(mi, di, pi) in &candidates {
            let Decl::Fn(f) = &mut program.modules[mi].decls[di] else { continue };
            if f.params[pi].mode != PassMode::Lent {
                continue;
            }
            let root = f.params[pi].local.0.clone();
            if written_locals(f, &modes).contains(&root) {
                f.params[pi].mode = PassMode::LentMut;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    let modes = Modes::of(program);
    for m in &mut program.modules {
        for d in &mut m.decls {
            match d {
                Decl::Fn(f) => record_writes(f, &modes),
                Decl::Impl(h) => {
                    for f in h.members.iter_mut().chain(h.init.iter_mut()) {
                        record_writes(f, &modes);
                    }
                }
                _ => {}
            }
        }
    }
}

fn record_writes(f: &mut FnDecl, modes: &Modes) {
    let mut w: Vec<String> = written_locals(f, modes).into_iter().collect();
    w.sort();
    f.writes = w;
}

/// The locals of `f` (parameters included) its body writes into: one
/// assigned below (a field can be assigned through a read-only value only
/// where it is `Mut`), or handed, or a place below it, to a parameter that
/// writes (a fn's or an effect member's lent mutably, a fn value's `Mut`
/// one); then, back along the bindings (`let`, `for`, an alias, a
/// narrowing, a local assigned whole), every local one of those was bound
/// from. Every lambda body counts, wherever the lambda is.
fn written_locals(f: &mut FnDecl, modes: &Modes) -> HashSet<String> {
    fn peel(mut e: &Expr) -> &Expr {
        while let ExprKind::DropMut { value } | ExprKind::Present { value } | ExprKind::Widen { value } | ExprKind::BorrowAs { value, .. } | ExprKind::IntoMut { value } | ExprKind::UnwrapArm { value, .. } | ExprKind::WrapArm { value, .. } | ExprKind::Held { value, .. } = &e.kind {
            e = value;
        }
        e
    }
    fn root_of(e: &Expr) -> Option<String> {
        match &peel(e).through_arm().kind {
            ExprKind::Read { place, .. } => Some(place.root.0.clone()),
            _ => None,
        }
    }
    let mut fn_tys: HashMap<String, Ty> = f.params.iter().map(|p| (p.local.0.clone(), p.ty.clone())).collect();
    let mut bound_from: Vec<(String, String)> = Vec::new();
    let mut written: HashSet<String> = HashSet::new();
    let mut scan = |stmts: &mut Vec<Stmt>| {
        for s in stmts.iter() {
            match s {
                Stmt::Let { local, ty, value, .. } => {
                    fn_tys.insert(local.0.clone(), ty.clone());
                    if let Some(r) = root_of(value) {
                        bound_from.push((local.0.clone(), r));
                    }
                }
                Stmt::ForEach { local, iterable, .. } => {
                    if let Some(r) = root_of(iterable) {
                        bound_from.push((local.0.clone(), r));
                    }
                }
                Stmt::Alias { local, place, .. } | Stmt::Narrow { local, from: place, .. } | Stmt::Retype { local: Some(local), from: place, .. } => bound_from.push((local.0.clone(), place.root.0.clone())),
                Stmt::Unpack { locals, from, .. } => bound_from.extend(locals.iter().map(|(l, _)| (l.0.clone(), from.root.0.clone()))),
                Stmt::Assign { place, .. } if !place.steps.is_empty() => {
                    written.insert(place.root.0.clone());
                }
                Stmt::Assign { place, value } => {
                    if let Some(r) = root_of(value) {
                        bound_from.push((place.root.0.clone(), r));
                    }
                }
                _ => {}
            }
        }
    };
    walk::fn_stmt_lists_mut(f, &mut scan);
    // A lambda's body, wherever the lambda is (an argument, a field of a
    // construction), which the statement lists above reach only at a
    // statement's top.
    walk::fn_exprs_mut(f, &mut |e| {
        if let ExprKind::Lambda { body, .. } = &mut e.kind {
            walk::block_stmt_lists_mut(body, &mut scan);
        }
    });
    walk::fn_exprs_mut(f, &mut |e| {
        if let ExprKind::Lambda { params, .. } = &e.kind {
            for p in params {
                fn_tys.insert(p.local.0.clone(), p.ty.clone());
            }
        }
    });
    walk::fn_exprs_mut(f, &mut |e| {
        let (ms, args): (Vec<bool>, &Vec<Expr>) = match &e.kind {
            ExprKind::Call { target: FnRef::Decl(id), args, .. } => match modes.fns.get(id) {
                Some(ms) => (ms.iter().map(|m| *m == PassMode::LentMut).collect(), args),
                None => return,
            },
            ExprKind::Call { target: FnRef::Local(l), args, .. } => match fn_tys.get(&l.0).map(|t| t.strip_quals()) {
                Some(Ty::Fn { params, .. }) => (params.iter().map(carries_mut).collect(), args),
                _ => return,
            },
            ExprKind::MemberCall { member, args, .. } | ExprKind::HandlerCall { member: HandlerMember::Face(member), args, .. } => match modes.members.get(&(member.interface, member.index)) {
                Some(ms) => (ms.iter().map(|m| *m == PassMode::LentMut).collect(), args),
                None => return,
            },
            _ => return,
        };
        for (w, a) in ms.iter().zip(args) {
            if *w {
                written.extend(root_of(a));
            }
        }
    });
    loop {
        let before = written.len();
        for (child, parent) in &bound_from {
            if written.contains(child) {
                written.insert(parent.clone());
            }
        }
        if written.len() == before {
            return written;
        }
    }
}
