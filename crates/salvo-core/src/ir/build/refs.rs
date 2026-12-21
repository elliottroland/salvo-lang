//! [proj-handle] [ir-types] Which container a `ref` handle is a position in,
//! kept on the type: every `ref` qualifier in the IR carries the
//! **container's storage type** as its one argument (`Mut Player in
//! league` carries `League`). The checker's types drop the source (an `in c`'s `c` is a fact
//! about the value, carried by its fate links); the IR states it so a
//! backend that renders a handle as a path into its container can name the
//! path's type without chasing the mint. A garbage-collected backend ignores
//! it.
//!
//! The pass runs after the program is built: a handle's container is the
//! storage type of
//! - a mint's lent parameter, for a fn's result (`FnDecl::borrows`);
//! - the named container parameter, for an `in c` parameter
//!   (`ir::sig::ref_anchors`);
//! - the lent argument, for a call's result (the container it is a handle
//!   into, when it is one);
//! - the walked container, for a `for` element;
//! - the source, for a binding, a narrowing, a read or a `!`.

use std::collections::HashMap;

use crate::types::Ty;
use crate::types::UnionForm;

use crate::ir::*;

/// Whether `ty` carries a `ref` qualifier at its top or in a union arm.
pub fn has_ref(ty: &Ty) -> bool {
    match ty.walk_form() {
        UnionForm::One(Ty::Qualified { quals, base }) => quals.iter().any(|q| q.name == "ref") || has_ref(base),
        UnionForm::Arms(arms) => arms.iter().any(has_ref),
        UnionForm::One(Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. }) => false,
        _ => false,
    }
}

/// The container a handle type names (its `ref` qualifier's argument).
pub fn ref_container(ty: &Ty) -> Option<&Ty> {
    match ty.walk_form() {
        UnionForm::One(Ty::Qualified { quals, base }) => quals.iter().find(|q| q.name == "ref").and_then(|q| q.args.first()).or_else(|| ref_container(base)),
        UnionForm::Arms(arms) => arms.iter().find_map(ref_container),
        UnionForm::One(Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. }) => None,
        _ => None,
    }
}

/// What a value of `ty` is stored as: qualifiers and the `None` arm gone.
pub fn storage(ty: &Ty) -> Ty {
    let mut t = ty.strip_quals().clone();
    loop {
        let next = match t.union_form() {
            UnionForm::Arms(_) => t.without_none(),
            UnionForm::One(Ty::Qualified { .. }) => t.strip_quals().clone(),
            UnionForm::One(Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. }) => return t,
            _ => return t,
        };
        if crate::types::same_repr(&next, &t) {
            return t;
        }
        t = next;
    }
}

fn set_container(ty: &mut Ty, c: &Ty) {
    if let Some(o) = crate::ir::unions::map_optional(ty, |p| {
        let mut p = p.clone();
        set_container(&mut p, c);
        p
    }) {
        *ty = o;
        return;
    }
    if matches!(ty, Ty::Subset { .. } | Ty::Free { .. }) {
        *ty = ty.runtime_form().into_ty();
    }
    match ty {
        Ty::Qualified { quals, base } => {
            for q in quals.iter_mut().filter(|q| q.name == "ref") {
                q.args = vec![c.clone()];
            }
            set_container(base, c);
        }
        Ty::Inst { args, view, .. } => {
            args.iter_mut().for_each(|a| set_container(a, c));
            view.rewrite(|v| set_container(v, c));
        }
        Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => {}
        _ => {}
    }
}

fn is_scalar(t: &Ty) -> bool {
    crate::types::moves_for_free(t)
}

/// A fn type lending a handle answers one into its first non-scalar,
/// non-fn parameter (the locator convention [col-locate]); fixed throughout `ty`.
fn fix_fn_types(ty: &mut Ty) {
    if let Some(o) = crate::ir::unions::map_optional(ty, |p| {
        let mut p = p.clone();
        fix_fn_types(&mut p);
        p
    }) {
        *ty = o;
        return;
    }
    if matches!(ty, Ty::Subset { .. } | Ty::Free { .. }) {
        *ty = ty.runtime_form().into_ty();
    }
    match ty {
        Ty::Fn { params, ret, effects, .. } => {
            params.iter_mut().chain(effects.iter_mut()).for_each(fix_fn_types);
            fix_fn_types(ret);
            if has_ref(ret) {
                if let Some(p) = params.iter().find(|p| !is_scalar(p) && !matches!(p.strip_quals(), Ty::Fn { .. })) {
                    let c = storage(p);
                    set_container(ret, &c);
                }
            }
        }
        Ty::Qualified { base, quals } => {
            fix_fn_types(base);
            for q in quals.iter_mut() {
                q.args.iter_mut().chain(q.links.iter_mut()).for_each(fix_fn_types);
            }
        }
        Ty::Named { args, .. } | Ty::Tuple(args) => args.iter_mut().for_each(fix_fn_types),
        Ty::Inst { args, view, .. } => {
            args.iter_mut().for_each(fix_fn_types);
            view.rewrite(fix_fn_types);
        }
        Ty::Array(e) => fix_fn_types(e),
        Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => {}
        _ => {}
    }
}

/// Every fn's lend, by id: the parameter its result is lent from, and
/// whether the result is that parameter's own place (`pick`'s `-> T in ?r`
/// beside `a: T in ?r`).
type Lends = HashMap<DeclId, (Option<usize>, bool)>;

/// The slots a type's top projection names (`T in ?r`, `(T in ?r)?`).
fn top_slots(ty: &Ty) -> Vec<String> {
    match ty.walk_form() {
        UnionForm::One(Ty::Qualified { quals, .. }) => quals
            .iter()
            .filter(|q| crate::types::is_proj_name(&q.name))
            .flat_map(|q| q.links.iter())
            .flat_map(|l| match l {
                Ty::Link(rs) => rs.iter().filter_map(|r| if let Ty::RootSlot(s) = r { Some(s.clone()) } else { None }).collect(),
                _ => Vec::new(),
            })
            .collect(),
        UnionForm::Arms(arms) => arms.iter().flat_map(top_slots).collect(),
        _ => Vec::new(),
    }
}

/// Whether `f`'s result is its parameter `k`'s own place: both are a
/// projection in one slot at their top.
fn answers_own_place(f: &FnDecl, k: usize) -> bool {
    let ret = top_slots(&f.ret);
    !ret.is_empty() && top_slots(&f.params[k].ty).iter().any(|s| ret.contains(s)) && storage(&f.ret).same_with_links(&storage(&f.params[k].ty))
}

/// The parameter a fn's result is lent from, for its container.
fn lend_index(f: &FnDecl) -> Option<usize> {
    if let Some(i) = f.borrows.first() {
        return Some(*i);
    }
    f.params.iter().enumerate().skip(f.effect_params).find(|(_, p)| !is_scalar(&p.ty) && !matches!(p.ty.strip_quals(), Ty::Fn { .. })).map(|(i, _)| i)
}

pub fn annotate(program: &mut Program) {
    // Every fn's lend index, by id (a call's container is its lent argument).
    let mut lends: Lends = HashMap::new();
    for m in &program.modules {
        for d in &m.decls {
            if let Decl::Fn(f) = d {
                let k = lend_index(f);
                lends.insert(f.id.clone(), (k, k.is_some_and(|k| answers_own_place(f, k))));
            }
        }
    }
    for m in &mut program.modules {
        for d in &mut m.decls {
            match d {
                Decl::Fn(f) => fn_decl(f, &lends),
                Decl::Impl(h) => {
                    for f in h.members.iter_mut().chain(h.init.iter_mut()) {
                        fn_decl(f, &lends);
                    }
                }
                Decl::Interface(i) => {
                    for mem in &mut i.members {
                        mem.params.iter_mut().for_each(|p| fix_fn_types(&mut p.ty));
                        fix_fn_types(&mut mem.ret);
                        if has_ref(&mem.ret) {
                            if let Some(p) = mem.params.iter().find(|p| !is_scalar(&p.ty) && !matches!(p.ty.strip_quals(), Ty::Fn { .. })) {
                                let c = storage(&p.ty);
                                set_container(&mut mem.ret, &c);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

fn fn_decl(f: &mut FnDecl, lends: &Lends) {
    for p in &mut f.params {
        fix_fn_types(&mut p.ty);
    }
    fix_fn_types(&mut f.ret);
    if has_ref(&f.ret) {
        if let Some(k) = lend_index(f) {
            let c = storage(&f.params[k].ty);
            set_container(&mut f.ret, &c);
        }
    }
    for (a, c) in crate::ir::sig::ref_anchors(crate::ir::sig::Sig::of(f)) {
        let ct = storage(&f.params[c].ty);
        set_container(&mut f.params[a].ty, &ct);
    }
    let mut env: HashMap<String, Ty> = f.params.iter().map(|p| (p.local.0.clone(), p.ty.clone())).collect();
    if let Some(b) = &mut f.body {
        block(b, &mut env, lends);
    }
}

fn block(b: &mut Block, env: &mut HashMap<String, Ty>, lends: &Lends) {
    for s in &mut b.stmts {
        stmt(s, env, lends);
    }
    if let Some(v) = &mut b.value {
        expr(v, env, lends);
    }
}

fn copy_container(to: &mut Ty, from: &Ty) {
    if has_ref(to) {
        if let Some(c) = ref_container(from).cloned() {
            set_container(to, &c);
        }
    }
}

fn stmt(s: &mut Stmt, env: &mut HashMap<String, Ty>, lends: &Lends) {
    // [error-trace-store] The trace a narrowing binds is a local of its own.
    if let Stmt::Narrow { trace: Some(t), .. } = s {
        env.insert(t.0.clone(), Ty::Trace);
    }
    match s {
        Stmt::Loop { body, .. } => block(body, env, lends),
        Stmt::ForEach { local, ty, iterable, body, .. } => {
            expr(iterable, env, lends);
            fix_fn_types(ty);
            if has_ref(ty) {
                let c = storage(&iterable.ty);
                set_container(ty, &c);
            }
            env.insert(local.0.clone(), ty.clone());
            block(body, env, lends);
        }
        Stmt::Let { local, ty, value, .. } => {
            expr(value, env, lends);
            fix_fn_types(ty);
            copy_container(ty, &value.ty);
            env.insert(local.0.clone(), ty.clone());
        }
        Stmt::Alias { local, ty, place, .. } => {
            place_exprs(place, env, lends);
            fix_fn_types(ty);
            env.insert(local.0.clone(), ty.clone());
        }
        Stmt::Retype { local: None, from, .. } => place_exprs(from, env, lends),
        Stmt::Narrow { local, ty, from, from_ty, .. } | Stmt::Retype { local: Some(local), ty, from, from_ty, .. } => {
            place_exprs(from, env, lends);
            if from.steps.is_empty() {
                if let Some(src) = env.get(&from.root.0).cloned() {
                    copy_container(from_ty, &src);
                    copy_container(ty, &src);
                }
            }
            env.insert(local.0.clone(), ty.clone());
        }
        Stmt::Unpack { locals, from, .. } => {
            place_exprs(from, env, lends);
            for (l, t) in locals.iter_mut() {
                fix_fn_types(t);
                env.insert(l.0.clone(), t.clone());
            }
        }
        Stmt::Assign { place, value } => {
            place_exprs(place, env, lends);
            expr(value, env, lends);
        }
        Stmt::Expr(e) => expr(e, env, lends),
        Stmt::Return(Some(e), _) => expr(e, env, lends),
        Stmt::Return(None, _) | Stmt::Break | Stmt::Continue => {}
        Stmt::Obligation(o) => {
            for r in &mut o.refs {
                place_exprs(&mut r.place, env, lends);
            }
        }
    }
}

fn place_exprs(p: &mut Place, env: &mut HashMap<String, Ty>, lends: &Lends) {
    for st in &mut p.steps {
        if let Step::Index(e) = st {
            expr(e, env, lends);
        }
    }
}

fn expr(e: &mut Expr, env: &mut HashMap<String, Ty>, lends: &Lends) {
    // Children first: a container is read off what the value came from.
    match &mut e.kind {
        ExprKind::Read { place, .. } => place_exprs(place, env, lends),
        ExprKind::Call { args, .. } | ExprKind::MemberCall { args, .. } | ExprKind::Op { args, .. } => {
            args.iter_mut().for_each(|a| expr(a, env, lends));
        }
        ExprKind::Tuple(xs) | ExprKind::List(xs) | ExprKind::Array(xs) | ExprKind::Concat(xs) => xs.iter_mut().for_each(|a| expr(a, env, lends)),
        ExprKind::Construct { fields } => fields.iter_mut().for_each(|(_, a)| expr(a, env, lends)),
        ExprKind::MakeUnion { value, .. }
        | ExprKind::Rewrap { value, .. }
        | ExprKind::DropMut { value }
        | ExprKind::IntoMut { value } | ExprKind::UnwrapArm { value, .. } | ExprKind::WrapArm { value, .. } | ExprKind::Held { value, .. }
        | ExprKind::Present { value }
        | ExprKind::CarryTrace { value, .. } | ExprKind::Returned { value, .. }
        | ExprKind::BorrowAs { value, .. }
        | ExprKind::Widen { value }
        | ExprKind::Spread { value } => expr(value, env, lends),
        ExprKind::Branch { arms, otherwise, .. } => {
            for (c, b) in arms.iter_mut() {
                expr(c, env, lends);
                block(b, env, lends);
            }
            if let Some(o) = otherwise {
                block(o, env, lends);
            }
        }
        ExprKind::Switch { subject, arms, .. } => {
            expr(subject, env, lends);
            for a in arms.iter_mut() {
                block(&mut a.body, env, lends);
            }
        }
        ExprKind::Test { subject, .. } => expr(subject, env, lends),
        ExprKind::Lambda { params, ret, body, .. } => {
            for p in params.iter_mut() {
                fix_fn_types(&mut p.ty);
                env.insert(p.local.0.clone(), p.ty.clone());
            }
            fix_fn_types(ret);
            if has_ref(ret) {
                if let Some(p) = params.iter().find(|p| !is_scalar(&p.ty) && !matches!(p.ty.strip_quals(), Ty::Fn { .. })) {
                    let c = storage(&p.ty);
                    set_container(ret, &c);
                }
            }
            block(body, env, lends);
        }
        ExprKind::Try { body, .. } | ExprKind::WaitFor { body, .. } => block(body, env, lends),
        // [error-trace-cause] A trace source is an index-free place (its steps hold no
        // expression to fix), and a read of a `Result` or a trace records no borrow.
        ExprKind::Throw { message, .. } => expr(message, env, lends),
        ExprKind::Assert { cond, message, .. } => {
            expr(cond, env, lends);
            if let Some(m) = message {
                expr(m, env, lends);
            }
        }
        ExprKind::Unreachable { message: Some(m), .. } => expr(m, env, lends),
        ExprKind::Spawn { handler, deps, pool, join, .. } => {
            expr(handler, env, lends);
            deps.iter_mut().for_each(|a| expr(a, env, lends));
            if let Some(p) = pool {
                expr(p, env, lends);
            }
            if let Some(j) = join {
                expr(j, env, lends);
            }
        }
        ExprKind::Send { addr, args, .. } => {
            expr(addr, env, lends);
            args.iter_mut().for_each(|a| expr(a, env, lends));
        }
        ExprKind::ReplyTo { captures, pool, .. } => {
            captures.iter_mut().for_each(|a| expr(a, env, lends));
            if let Some(p) = pool {
                expr(p, env, lends);
            }
        }
        _ => {}
    }
    // [proj-opt-slot] A `BorrowAs`'s arms name the container their value's
    // handles are in, as the value's own type does.
    if let ExprKind::BorrowAs { value, arms } = &mut e.kind {
        for a in arms.iter_mut() {
            if let Some(f) = &mut a.from {
                copy_container(f, &value.ty);
            }
        }
    }
    fix_fn_types(&mut e.ty);
    if !has_ref(&e.ty) {
        return;
    }
    let c: Option<Ty> = match &e.through_arm().kind {
        ExprKind::Read { place, .. } if place.steps.is_empty() => env.get(&place.root.0).and_then(ref_container).cloned(),
        // A callee outside the built modules (a partial dump) lends from its
        // first non-scalar argument, the locator convention.
        // A callee answering its lent argument's own place (`pick(a, b, c)`
        // over two places in `squad`), given a handle there: the handle's
        // container, which the result is a place in too.
        ExprKind::Call { target: FnRef::Decl(id), args, .. } => match lends.get(id) {
            Some((k, own)) => k.and_then(|k| args.get(k)).map(|a| if *own { ref_container(&a.ty).cloned().unwrap_or_else(|| storage(&a.ty)) } else { storage(&a.ty) }),
            None => args.iter().find(|a| !is_scalar(&a.ty) && !matches!(a.ty.strip_quals(), Ty::Fn { .. })).map(|a| storage(&a.ty)),
        },
        ExprKind::Call { target: FnRef::Local(_), args, .. } | ExprKind::MemberCall { args, .. } => {
            args.iter().find(|a| !is_scalar(&a.ty) && !matches!(a.ty.strip_quals(), Ty::Fn { .. })).map(|a| storage(&a.ty))
        }
        ExprKind::Present { value } | ExprKind::Widen { value } | ExprKind::DropMut { value } | ExprKind::IntoMut { value } | ExprKind::UnwrapArm { value, .. } | ExprKind::WrapArm { value, .. } | ExprKind::Held { value, .. } | ExprKind::Rewrap { value, .. } => ref_container(&value.ty).cloned(),
        ExprKind::Branch { arms, otherwise, .. } => arms
            .iter()
            .filter_map(|(_, b)| b.value.as_ref())
            .chain(otherwise.iter().filter_map(|b| b.value.as_ref()))
            .find_map(|v| ref_container(&v.ty).cloned()),
        ExprKind::Switch { arms, .. } => arms.iter().filter_map(|a| a.body.value.as_ref()).find_map(|v| ref_container(&v.ty).cloned()),
        _ => None,
    };
    if let Some(c) = c {
        set_container(&mut e.ty, &c);
    }
}
