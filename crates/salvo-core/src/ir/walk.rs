//! A mutable walk over every expression of a program, children before
//! parents: what a backend's pre-pass rewrites with (a node it reads as
//! another, say), so no backend keeps a walker of its own in step with
//! [`ExprKind`].

use crate::ir::*;

/// Calls `f` on every expression of the program, each after its children.
pub fn exprs_mut(program: &mut Program, f: &mut impl FnMut(&mut Expr)) {
    for m in &mut program.modules {
        for d in &mut m.decls {
            decl_exprs_mut(d, f);
        }
    }
}

/// Calls `f` on every expression of one declaration, each after its children.
pub fn decl_exprs_mut(d: &mut Decl, f: &mut impl FnMut(&mut Expr)) {
    match d {
        Decl::Fn(fd) => fn_decl(fd, f),
        Decl::Impl(h) => {
            for s in &mut h.state {
                if let Some(e) = &mut s.default {
                    expr(e, f);
                }
            }
            if let Some(e) = &mut h.mailbox {
                expr(e, f);
            }
            for fd in h.members.iter_mut().chain(h.init.iter_mut()) {
                fn_decl(fd, f);
            }
        }
        Decl::Struct(s) => {
            for fl in &mut s.fields {
                if let Some(e) = &mut fl.default {
                    expr(e, f);
                }
            }
        }
        Decl::Static(s) => {
            for st in &mut s.stmts {
                stmt(st, f);
            }
        }
        _ => {}
    }
}

/// Every expression of a fn's body, nested ones included.
pub fn fn_exprs_mut(fd: &mut FnDecl, f: &mut impl FnMut(&mut Expr)) {
    fn_decl(fd, f);
}

/// Calls `f` on every expression inside `b`, each after its children.
pub fn block_exprs_mut(b: &mut Block, f: &mut impl FnMut(&mut Expr)) {
    block(b, f);
}

fn fn_decl(fd: &mut FnDecl, f: &mut impl FnMut(&mut Expr)) {
    if let Some(b) = &mut fd.body {
        block(b, f);
    }
}

fn block(b: &mut Block, f: &mut impl FnMut(&mut Expr)) {
    for s in &mut b.stmts {
        stmt(s, f);
    }
    if let Some(v) = &mut b.value {
        expr(v, f);
    }
}

fn place(p: &mut Place, f: &mut impl FnMut(&mut Expr)) {
    for s in &mut p.steps {
        if let Step::Index(e) = s {
            expr(e, f);
        }
    }
}

fn stmt(s: &mut Stmt, f: &mut impl FnMut(&mut Expr)) {
    match s {
        Stmt::Loop { body, .. } => block(body, f),
        Stmt::ForEach { iterable, body, .. } => {
            expr(iterable, f);
            block(body, f);
        }
        Stmt::Let { value, .. } => expr(value, f),
        Stmt::Alias { place: p, .. } | Stmt::Narrow { from: p, .. } | Stmt::Retype { from: p, .. } | Stmt::Unpack { from: p, .. } => place(p, f),
        Stmt::Assign { place: p, value } => {
            place(p, f);
            expr(value, f);
        }
        Stmt::Expr(e) | Stmt::Return(Some(e), _) => expr(e, f),
        Stmt::Return(None, _) | Stmt::Break | Stmt::Continue => {}
        Stmt::Obligation(o) => {
            for r in &mut o.refs {
                place(&mut r.place, f);
            }
        }
    }
}

/// [error-trace-cause] The places a `Throw` reads a trace from, as places (a local is one with
/// no steps and is not listed).
fn source_places<'a>(origin: &'a mut ThrowOrigin, cause: &'a mut Option<TraceSource>) -> Vec<&'a mut Place> {
    let mut out = Vec::new();
    if let ThrowOrigin::Continue(TraceSource::Place(p)) = origin {
        out.push(p);
    }
    if let Some(TraceSource::Place(p)) = cause {
        out.push(p);
    }
    out
}

fn all(xs: &mut [Expr], f: &mut impl FnMut(&mut Expr)) {
    for x in xs {
        expr(x, f);
    }
}

/// Calls `f` on every expression inside `e`, `e` included, each after its
/// children (so in evaluation order).
pub fn expr_mut(e: &mut Expr, f: &mut impl FnMut(&mut Expr)) {
    expr(e, f);
}

fn expr(e: &mut Expr, f: &mut impl FnMut(&mut Expr)) {
    match &mut e.kind {
        ExprKind::Int(_)
        | ExprKind::Long(_)
        | ExprKind::Float(_)
        | ExprKind::Double(_)
        | ExprKind::Bool(_)
        | ExprKind::Char(_)
        | ExprKind::Str(_)
        | ExprKind::Unit
        | ExprKind::MakeNone
        | ExprKind::FnValue(_)
        | ExprKind::SelfAddr
        | ExprKind::Unsupported(_)
        | ExprKind::ProjProbe(_) => {}
        ExprKind::Read { place: p, .. } => place(p, f),
        ExprKind::Call { args, .. } | ExprKind::Op { args, .. } | ExprKind::SelfSend { args, .. } | ExprKind::OwnCall { args, .. } => all(args, f),
        ExprKind::MemberCall { instance, args, .. } | ExprKind::HandlerCall { instance, args, .. } => {
            expr(instance, f);
            all(args, f);
        }
        ExprKind::Construct { fields } => {
            for (_, v) in fields {
                expr(v, f);
            }
        }
        ExprKind::MakeUnion { value, .. }
        | ExprKind::Rewrap { value, .. }
        | ExprKind::DropMut { value }
        | ExprKind::IntoMut { value } | ExprKind::UnwrapArm { value, .. } | ExprKind::WrapArm { value, .. } | ExprKind::Held { value, .. }
        | ExprKind::Present { value }
        | ExprKind::CarryTrace { value, .. } | ExprKind::Returned { value, .. }
        | ExprKind::BorrowAs { value, .. }
        | ExprKind::Widen { value }
        | ExprKind::Spread { value } => expr(value, f),
        ExprKind::Tuple(xs) | ExprKind::List(xs) | ExprKind::Array(xs) | ExprKind::Concat(xs) => all(xs, f),
        ExprKind::Branch { arms, otherwise, .. } => {
            for (c, b) in arms {
                expr(c, f);
                block(b, f);
            }
            if let Some(o) = otherwise {
                block(o, f);
            }
        }
        ExprKind::Switch { subject, arms, .. } => {
            expr(subject, f);
            for a in arms {
                block(&mut a.body, f);
            }
        }
        ExprKind::Test { subject, .. } => expr(subject, f),
        ExprKind::Lambda { body, .. } | ExprKind::Try { body, .. } | ExprKind::WaitFor { body, .. } => block(body, f),
        // [error-trace-cause] The places the throw reads the traces of: index-free, so no
        // expression sits in one, but each is visited as every place is.
        ExprKind::Throw { message, origin, cause, .. } => {
            expr(message, f);
            for s in source_places(origin, cause) {
                place(s, f);
            }
        }
        ExprKind::Assert { cond, message, .. } => {
            expr(cond, f);
            if let Some(m) = message {
                expr(m, f);
            }
        }
        ExprKind::Unreachable { message, .. } => {
            if let Some(m) = message {
                expr(m, f);
            }
        }
        ExprKind::Spawn { handler, deps, pool, join, .. } => {
            expr(handler, f);
            all(deps, f);
            if let Some(p) = pool {
                expr(p, f);
            }
            if let Some(j) = join {
                expr(j, f);
            }
        }
        ExprKind::Send { addr, args, .. } => {
            expr(addr, f);
            all(args, f);
        }
        ExprKind::ReplyTo { target, captures, pool, .. } => {
            if let ReplyTarget::Task { effects, .. } = target {
                all(effects, f);
            }
            all(captures, f);
            if let Some(p) = pool {
                expr(p, f);
            }
        }
        ExprKind::Handle { instance } => expr(instance, f),
        ExprKind::AddrInstance { addr } => expr(addr, f),
    }
    f(e);
}

/// [proj-query] [proj-assert] Removes every `proj?`/`proj!` probe, which only
/// the flow pass reads: a probe statement goes, and a probe in a value's
/// position is the `None` it evaluates to. What `build_program` hands the
/// backends holds none.
pub fn strip_probes(program: &mut Program) {
    fn is_probe(s: &Stmt) -> bool {
        matches!(s, Stmt::Expr(Expr { kind: ExprKind::ProjProbe(_), .. }))
    }
    // A block's probe statements, and those of the loops among its
    // statements (blocks no expression owns).
    fn strip(b: &mut Block) {
        b.stmts.retain(|s| !is_probe(s));
        for s in &mut b.stmts {
            if let Stmt::Loop { body, .. } | Stmt::ForEach { body, .. } = s {
                strip(body);
            }
        }
    }
    for m in &mut program.modules {
        for d in &mut m.decls {
            match d {
                Decl::Fn(fd) => fd.body.iter_mut().for_each(strip),
                Decl::Impl(h) => h.members.iter_mut().chain(h.init.iter_mut()).for_each(|fd| fd.body.iter_mut().for_each(strip)),
                _ => {}
            }
        }
    }
    // The blocks expressions own, before any probe becomes a value.
    exprs_mut(program, &mut |e| match &mut e.kind {
        ExprKind::Branch { arms, otherwise, .. } => {
            arms.iter_mut().for_each(|(_, b)| strip(b));
            otherwise.iter_mut().for_each(strip);
        }
        ExprKind::Switch { arms, .. } => arms.iter_mut().for_each(|a| strip(&mut a.body)),
        ExprKind::Lambda { body, .. } | ExprKind::Try { body, .. } | ExprKind::WaitFor { body, .. } => strip(body),
        _ => {}
    });
    exprs_mut(program, &mut |e| {
        if matches!(e.kind, ExprKind::ProjProbe(_)) {
            e.kind = ExprKind::Unit;
        }
    });
}

/// [proj-opt-slot] An opt-in pass for a backend whose borrow of a single
/// value *is* the borrowed value's own rendering (both backends, today): a
/// [`ExprKind::BorrowAs`] over one arm (`X in _` → `X`, `ref Mut X` → `Mut
/// X`) becomes its value — kept as a [`ExprKind::DropMut`] when the reading
/// drops a `Mut`, which a backend may still render as a conversion. Unions
/// are left for the backend to lower.
pub fn unwrap_single_borrows(program: &mut Program) {
    exprs_mut(program, &mut |e| {
        let ExprKind::BorrowAs { value, arms } = &mut e.kind else { return };
        if arms.len() != 1 || e.ty.is_union_like() || value.ty.is_union_like() {
            return;
        }
        let drops = arms[0].from.as_ref().is_some_and(|f| f.quals().iter().any(|q| q.name == "Mut"))
            && !arms[0].to.quals().iter().any(|q| q.name == "Mut");
        let inner = std::mem::replace(value.as_mut(), Expr { ty: Ty::none(), span: e.span, kind: ExprKind::Unit });
        *e = if drops {
            Expr { ty: e.ty.clone(), span: e.span, kind: ExprKind::DropMut { value: Box::new(inner) } }
        } else {
            inner
        };
    });
}

/// [ir-union-instance] Rewrites every union instance type of the program,
/// the tables' payloads and arguments included, as its positional union:
/// what a backend that does not read the instances emits from.
pub fn expand_instances(program: &mut Program) {
    for m in &mut program.modules {
        for d in &mut m.decls {
            decl_tys_mut(d, &mut |t| *t = t.expand_instances());
        }
    }
    for u in &mut program.unions.unions {
        u.args.iter_mut().for_each(|t| *t = t.expand_instances());
        u.arms.iter_mut().for_each(|a| a.payload = a.payload.expand_instances());
        u.decl_payloads.iter_mut().for_each(|t| *t = t.expand_instances());
    }
    for f in &mut program.unions.free {
        f.members.iter_mut().for_each(|t| *t = t.expand_instances());
    }
}

/// [actor-sent] Calls `f` on every type a declaration holds: its
/// signature's, its statements' and every expression's, at any depth. What
/// an instantiation of a generic declaration rewrites with.
pub fn decl_tys_mut(d: &mut Decl, f: &mut impl FnMut(&mut Ty)) {
    match d {
        Decl::Fn(fd) => fn_tys(fd, f),
        Decl::Impl(h) => impl_tys(h, f),
        Decl::Struct(s) => {
            for fl in &mut s.fields {
                field_tys(fl, f);
            }
        }
        Decl::Union(u) => u.ty.rewrite(|t| f(t)),
        Decl::Interface(i) => {
            for m in &mut i.members {
                for p in &mut m.params {
                    f(&mut p.ty);
                }
                f(&mut m.ret);
            }
            for p in &mut i.prereqs {
                f(p);
            }
        }
        Decl::Static(st) => {
            f(&mut st.ty);
            for s in &mut st.stmts {
                stmt_tys(s, f);
            }
        }
        Decl::Enum(e) => {
            for v in &mut e.variants {
                for (_, t) in &mut v.fields {
                    f(t);
                }
            }
        }
        Decl::PlatformType(_) => {}
    }
}

/// [actor-sent] Every type an impl holds.
pub fn impl_tys(h: &mut ImplDecl, f: &mut impl FnMut(&mut Ty)) {
    for t in &mut h.faces {
        f(t);
    }
    for p in &mut h.ctor_params {
        f(&mut p.ty);
    }
    for t in &mut h.deps {
        f(t);
    }
    for fl in &mut h.state {
        field_tys(fl, f);
    }
    if let Some(e) = &mut h.mailbox {
        expr_tys(e, f);
    }
    for fd in h.members.iter_mut().chain(h.init.iter_mut()) {
        fn_tys(fd, f);
    }
}

fn field_tys(fl: &mut Field, f: &mut impl FnMut(&mut Ty)) {
    f(&mut fl.ty);
    if let Some(e) = &mut fl.default {
        expr_tys(e, f);
    }
}

/// [actor-sent] Every type a fn holds.
pub fn fn_tys(fd: &mut FnDecl, f: &mut impl FnMut(&mut Ty)) {
    for p in &mut fd.params {
        f(&mut p.ty);
    }
    f(&mut fd.ret);
    if let Some(t) = &mut fd.throws {
        f(t);
    }
    if let Some(b) = &mut fd.body {
        block_tys(b, f);
    }
}

fn block_tys(b: &mut Block, f: &mut impl FnMut(&mut Ty)) {
    for s in &mut b.stmts {
        stmt_tys(s, f);
    }
    if let Some(v) = &mut b.value {
        expr_tys(v, f);
    }
}

fn place_tys(p: &mut Place, f: &mut impl FnMut(&mut Ty)) {
    for s in &mut p.steps {
        if let Step::Index(e) = s {
            expr_tys(e, f);
        }
    }
}

fn stmt_tys(s: &mut Stmt, f: &mut impl FnMut(&mut Ty)) {
    match s {
        Stmt::Loop { body, .. } => block_tys(body, f),
        Stmt::ForEach { ty, iterable, body, .. } => {
            f(ty);
            expr_tys(iterable, f);
            block_tys(body, f);
        }
        Stmt::Let { ty, value, .. } => {
            f(ty);
            expr_tys(value, f);
        }
        Stmt::Alias { ty, place, .. } => {
            f(ty);
            place_tys(place, f);
        }
        Stmt::Narrow { ty, from, from_ty, .. } => {
            f(ty);
            f(from_ty);
            place_tys(from, f);
        }
        Stmt::Retype { ty, reads, from, from_ty, steps, .. } => {
            f(ty);
            f(reads);
            f(from_ty);
            place_tys(from, f);
            for s in steps {
                if let crate::check::ConvertStep::DropMut { from } = s {
                    f(from);
                }
            }
        }
        Stmt::Unpack { locals, from, from_ty, .. } => {
            for (_, t) in locals {
                f(t);
            }
            f(from_ty);
            place_tys(from, f);
        }
        Stmt::Assign { place, value } => {
            place_tys(place, f);
            expr_tys(value, f);
        }
        Stmt::Expr(e) | Stmt::Return(Some(e), _) => expr_tys(e, f),
        Stmt::Return(None, _) | Stmt::Break | Stmt::Continue | Stmt::Obligation(_) => {}
    }
}

/// [union-convert] The types of a payload rebuild.
fn rebuild_tys(r: &mut crate::union_convert::Rebuild, f: &mut impl FnMut(&mut Ty)) {
    f(&mut r.from);
    f(&mut r.to);
    for r in r.inner.iter_mut().flatten() {
        rebuild_tys(r, f);
    }
}

fn exprs_tys(xs: &mut [Expr], f: &mut impl FnMut(&mut Ty)) {
    for x in xs {
        expr_tys(x, f);
    }
}

fn expr_tys(e: &mut Expr, f: &mut impl FnMut(&mut Ty)) {
    f(&mut e.ty);
    match &mut e.kind {
        ExprKind::Int(_)
        | ExprKind::Long(_)
        | ExprKind::Float(_)
        | ExprKind::Double(_)
        | ExprKind::Bool(_)
        | ExprKind::Char(_)
        | ExprKind::Str(_)
        | ExprKind::Unit
        | ExprKind::MakeNone
        | ExprKind::FnValue(_)
        | ExprKind::SelfAddr
        | ExprKind::Unsupported(_)
        | ExprKind::ProjProbe(_) => {}
        ExprKind::Read { place, .. } => place_tys(place, f),
        ExprKind::Call { type_args, args, .. } => {
            for t in type_args {
                f(t);
            }
            exprs_tys(args, f);
        }
        ExprKind::Op { args, .. } | ExprKind::SelfSend { args, .. } | ExprKind::OwnCall { args, .. } => exprs_tys(args, f),
        ExprKind::MemberCall { instance, type_args, args, .. } => {
            expr_tys(instance, f);
            for t in type_args {
                f(t);
            }
            exprs_tys(args, f);
        }
        ExprKind::HandlerCall { instance, args, .. } => {
            expr_tys(instance, f);
            exprs_tys(args, f);
        }
        ExprKind::Construct { fields } => {
            for (_, v) in fields {
                expr_tys(v, f);
            }
        }
        ExprKind::Rewrap { from, value, inner, .. } => {
            f(from);
            for r in inner.iter_mut().flatten() {
                rebuild_tys(r, f);
            }
            expr_tys(value, f);
        }
        ExprKind::BorrowAs { value, arms } => {
            for a in arms {
                if let Some(t) = &mut a.from {
                    f(t);
                }
                f(&mut a.to);
            }
            expr_tys(value, f);
        }
        ExprKind::MakeUnion { value, .. }
        | ExprKind::DropMut { value }
        | ExprKind::IntoMut { value } | ExprKind::UnwrapArm { value, .. } | ExprKind::WrapArm { value, .. } | ExprKind::Held { value, .. }
        | ExprKind::Present { value }
        | ExprKind::CarryTrace { value, .. } | ExprKind::Returned { value, .. }
        | ExprKind::Widen { value }
        | ExprKind::Spread { value } => expr_tys(value, f),
        ExprKind::Tuple(xs) | ExprKind::List(xs) | ExprKind::Array(xs) | ExprKind::Concat(xs) => exprs_tys(xs, f),
        ExprKind::Branch { arms, otherwise, .. } => {
            for (c, b) in arms {
                expr_tys(c, f);
                block_tys(b, f);
            }
            if let Some(o) = otherwise {
                block_tys(o, f);
            }
        }
        ExprKind::Switch { subject, arms, .. } => {
            expr_tys(subject, f);
            for a in arms {
                block_tys(&mut a.body, f);
            }
        }
        ExprKind::Test { subject, .. } => expr_tys(subject, f),
        ExprKind::Lambda { params, ret, body, .. } => {
            for p in params {
                f(&mut p.ty);
            }
            f(ret);
            block_tys(body, f);
        }
        ExprKind::Try { body, .. } => block_tys(body, f),
        ExprKind::WaitFor { token_ty, body, .. } => {
            f(token_ty);
            block_tys(body, f);
        }
        ExprKind::Throw { message, origin, cause, .. } => {
            expr_tys(message, f);
            for s in source_places(origin, cause) {
                place_tys(s, f);
            }
        }
        ExprKind::Assert { cond, message, .. } => {
            expr_tys(cond, f);
            if let Some(m) = message {
                expr_tys(m, f);
            }
        }
        ExprKind::Unreachable { message, .. } => {
            if let Some(m) = message {
                expr_tys(m, f);
            }
        }
        ExprKind::Spawn { handler, deps, pool, join, effects } => {
            expr_tys(handler, f);
            exprs_tys(deps, f);
            if let Some(p) = pool {
                expr_tys(p, f);
            }
            if let Some(j) = join {
                expr_tys(j, f);
            }
            for t in effects {
                f(t);
            }
        }
        ExprKind::Send { addr, args, .. } => {
            expr_tys(addr, f);
            exprs_tys(args, f);
        }
        ExprKind::ReplyTo { target, captures, pool, .. } => {
            if let ReplyTarget::Task { effects, .. } = target {
                exprs_tys(effects, f);
            }
            exprs_tys(captures, f);
            if let Some(p) = pool {
                expr_tys(p, f);
            }
        }
        ExprKind::Handle { instance } => expr_tys(instance, f),
        ExprKind::AddrInstance { addr } => expr_tys(addr, f),
    }
}

/// [ir-retype] Calls `f` on every statement list of the program: each fn's
/// and member's body, a static's statements, and every block an expression
/// owns, nested ones included (a lambda inside a call's argument too). What
/// a backend's rewrite of one statement kind walks.
pub fn program_stmt_lists_mut(program: &mut Program, f: &mut impl FnMut(&mut Vec<Stmt>)) {
    fn block(b: &mut Block, f: &mut impl FnMut(&mut Vec<Stmt>)) {
        list(&mut b.stmts, f);
    }
    fn list(stmts: &mut Vec<Stmt>, f: &mut impl FnMut(&mut Vec<Stmt>)) {
        for s in stmts.iter_mut() {
            if let Stmt::Loop { body, .. } | Stmt::ForEach { body, .. } = s {
                block(body, f);
            }
        }
        f(stmts);
    }
    for m in &mut program.modules {
        for d in &mut m.decls {
            match d {
                Decl::Fn(fd) => fd.body.iter_mut().for_each(|b| block(b, f)),
                Decl::Impl(h) => h.members.iter_mut().chain(h.init.iter_mut()).for_each(|fd| fd.body.iter_mut().for_each(|b| block(b, f))),
                Decl::Static(st) => list(&mut st.stmts, f),
                _ => {}
            }
        }
    }
    // The blocks expressions own.
    exprs_mut(program, &mut |e| match &mut e.kind {
        ExprKind::Branch { arms, otherwise, .. } => {
            arms.iter_mut().for_each(|(_, b)| block(b, f));
            otherwise.iter_mut().for_each(|b| block(b, f));
        }
        ExprKind::Switch { arms, .. } => arms.iter_mut().for_each(|a| block(&mut a.body, f)),
        ExprKind::Lambda { body, .. } | ExprKind::Try { body, .. } | ExprKind::WaitFor { body, .. } => block(body, f),
        _ => {}
    });
}

/// [actor-sent] Calls `f` on every statement list of a fn, innermost
/// first: what a rewrite that replaces one statement by several walks.
pub fn fn_stmt_lists_mut(fd: &mut FnDecl, f: &mut impl FnMut(&mut Vec<Stmt>)) {
    if let Some(b) = &mut fd.body {
        block_lists(b, f);
    }
}

/// `fn_stmt_lists_mut`, over one block.
pub fn block_stmt_lists_mut(b: &mut Block, f: &mut impl FnMut(&mut Vec<Stmt>)) {
    block_lists(b, f);
}

fn block_lists(b: &mut Block, f: &mut impl FnMut(&mut Vec<Stmt>)) {
    for s in &mut b.stmts {
        stmt_lists(s, f);
    }
    if let Some(v) = &mut b.value {
        expr_lists(v, f);
    }
    f(&mut b.stmts);
}

fn stmt_lists(s: &mut Stmt, f: &mut impl FnMut(&mut Vec<Stmt>)) {
    match s {
        Stmt::Loop { body, .. } => block_lists(body, f),
        Stmt::ForEach { iterable, body, .. } => {
            expr_lists(iterable, f);
            block_lists(body, f);
        }
        Stmt::Let { value, .. } | Stmt::Assign { value, .. } => expr_lists(value, f),
        Stmt::Expr(e) | Stmt::Return(Some(e), _) => expr_lists(e, f),
        _ => {}
    }
}

fn expr_lists(e: &mut Expr, f: &mut impl FnMut(&mut Vec<Stmt>)) {
    match &mut e.kind {
        ExprKind::Branch { arms, otherwise, .. } => {
            for (_, b) in arms {
                block_lists(b, f);
            }
            if let Some(o) = otherwise {
                block_lists(o, f);
            }
        }
        ExprKind::Switch { arms, .. } => {
            for a in arms {
                block_lists(&mut a.body, f);
            }
        }
        ExprKind::Lambda { body, .. } | ExprKind::Try { body, .. } | ExprKind::WaitFor { body, .. } => block_lists(body, f),
        // [error-trace-returned] A returned value that is a `when` or an `if`.
        ExprKind::Returned { value, .. } => expr_lists(value, f),
        _ => {}
    }
}
