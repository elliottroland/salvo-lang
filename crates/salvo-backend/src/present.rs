//! [proj-root-slot] [backend-core-layers] The presentation pass: an opt-in
//! IR→IR helper both backends run on the program the IR builder hands them,
//! before they emit it.
//!
//! The checker's types carry root slots (`proj(?r) T`, `It(?i)`, a struct
//! root `ListIter<T>(?l)`), and a type variable binds only the type under a
//! slot (`T = Mut Player` under `proj(?r) T` for `hurt`'s elements). The
//! backends still emit the shape the lowering of the tree gave: a type
//! variable opted into binding a projection, and no slot in a signature.
//! This pass keeps their input in that shape, from what a type map can
//! restore:
//! - every slot is taken out of the types (a link it was in loses it, a
//!   projection left with no link goes), so a signature reads as the
//!   lowering wrote it;
//! - at a call, a type argument whose variable sits right under a slot
//!   (`proj(?r) T`) is presented as the projection the slot bound
//!   (`T = proj(squad) Mut Player`), from the call's `root_bindings`.
//!
//! It retires when the Rust backend reads slots itself (WP-J).

use std::collections::HashMap;

use salvo_core::ir::nodes::{Decl, ExprKind, FnDecl, FnRef, Program};
use salvo_core::DeclId;
use salvo_core::{Qual, Ty};

/// Presents `ir`'s root slots to a backend as the opt-in shape it emits
/// (see the module doc).
pub fn present_slots_as_opt_in(ir: &mut Program) {
    // Which type parameter (by index) each fn's slots sit directly over.
    let mut over: HashMap<DeclId, Vec<(String, usize)>> = HashMap::new();
    for m in &ir.modules {
        for d in &m.decls {
            match d {
                Decl::Fn(fd) => note_slots(fd, &mut over),
                Decl::Impl(h) => h.members.iter().chain(h.init.iter()).for_each(|fd| note_slots(fd, &mut over)),
                _ => {}
            }
        }
    }
    for m in &mut ir.modules {
        for d in &mut m.decls {
            let opt_ins = |fd: &FnDecl| -> Vec<String> { over.get(&fd.id).map(|v| v.iter().map(|(s, _)| s.clone()).collect()).unwrap_or_default() };
            match d {
                Decl::Fn(fd) => {
                    let own = opt_ins(fd);
                    salvo_core::ir::walk::fn_tys(fd, &mut |t| *t = unslot(t, &own));
                }
                Decl::Impl(h) => {
                    for fd in h.members.iter_mut().chain(h.init.iter_mut()) {
                        let own = opt_ins(fd);
                        salvo_core::ir::walk::fn_tys(fd, &mut |t| *t = unslot(t, &own));
                    }
                }
                _ => {}
            }
            salvo_core::ir::walk::decl_tys_mut(d, &mut |t| *t = unslot(t, &[]));
        }
    }
    for m in &mut ir.modules {
        for d in &mut m.decls {
            match d {
                Decl::Fn(fd) => present_calls(fd, &over),
                Decl::Impl(h) => h.members.iter_mut().chain(h.init.iter_mut()).for_each(|fd| present_calls(fd, &over)),
                _ => {}
            }
        }
    }
}

/// At each call in `fd`'s body, a type argument whose variable sits right
/// under one of the callee's slots presents the projection the slot bound.
/// A root that is one of `fd`'s own slots: one directly over a type
/// variable of `fd` is that variable's opt-in (nothing to show); any other
/// (a struct root's, `ListIter<T>(?l)`) shows as a projection with no root,
/// as the lowering wrote it.
fn present_calls(fd: &mut FnDecl, over: &HashMap<DeclId, Vec<(String, usize)>>) {
    let own: Vec<String> = over.get(&fd.id).map(|v| v.iter().map(|(s, _)| s.clone()).collect()).unwrap_or_default();
    salvo_core::ir::walk::fn_exprs_mut(fd, &mut |e| {
        let ExprKind::Call { target: FnRef::Decl(id), type_args, root_bindings, .. } = &mut e.kind else { return };
        let Some(slots) = over.get(id) else { return };
        for (slot, i) in slots {
            let Some(b) = root_bindings.iter().find(|b| b.slot[1..] == **slot) else { continue };
            // Bound arm by arm (a list of mixed values): the variable's type
            // argument is the arms as bound, as the opt-in had it.
            if let (Some(arms), Some(arg)) = (&b.arms, type_args.get_mut(*i)) {
                if !arg.is_proj() {
                    *arg = arms.clone();
                }
                continue;
            }
            let bound = link_roots(&b.shown);
            let roots: Vec<Ty> = bound.iter().filter(|r| !matches!(r, Ty::RootSlot(_))).cloned().collect();
            // A projection of no root (a temporary's elements), or one in a
            // root of the caller's own that is no opt-in of its variables.
            let rootless = roots.is_empty() && (b.kind.is_some() && bound.is_empty() || bound.iter().any(|r| matches!(r, Ty::RootSlot(s) if !own.contains(s))));
            if roots.is_empty() && !rootless {
                continue;
            }
            if let Some(arg) = type_args.get_mut(*i) {
                if !arg.is_proj() {
                    let links = if rootless { Vec::new() } else { vec![Ty::Link(roots)] };
                    let name = b.kind.clone().unwrap_or_else(|| "proj".into());
                    *arg = arg.clone().qualify(vec![Qual { name, args: Vec::new(), links, effect: false }]);
                }
            }
        }
    });
}

/// Records, for `fd`, each slot written directly over one of its type
/// parameters (`proj(?r) T`), with the parameter's index.
fn note_slots(fd: &FnDecl, out: &mut HashMap<DeclId, Vec<(String, usize)>>) {
    // A slot that is a struct's root (`DequeIter<T>(?l)`) is no opt-in, even
    // where it is also written over a variable (`Emitted (proj(?l) T)`).
    let mut roots: Vec<String> = Vec::new();
    let mut struct_roots = |t: &Ty| {
        walk(t, &mut |t| {
            if let Ty::Named { roots: rs, .. } = t {
                for l in rs {
                    for r in link_roots(l) {
                        if let Ty::RootSlot(s) = r {
                            roots.push(s.clone());
                        }
                    }
                }
            }
        })
    };
    for p in &fd.params {
        struct_roots(&p.ty);
    }
    struct_roots(&fd.ret);
    let mut found: Vec<(String, usize)> = Vec::new();
    let mut visit = |t: &Ty| {
        walk(t, &mut |t| {
            if let Ty::Qualified { quals, base } = t {
                if let Ty::Var(v) = base.as_ref() {
                    // Only a variable the lowering opted in binds the
                    // projection (`copy`'s top-level slot it kept as `proj T`).
                    let Some(i) = fd.type_params.iter().position(|p| &p.name == v && p.canbe_proj) else { return };
                    for q in quals.iter().filter(|q| q.name == "proj" || q.name == "ref") {
                        // The innermost link is the one directly over the variable.
                        if let Some(l) = q.links.last() {
                            for r in link_roots(l) {
                                if let Ty::RootSlot(s) = r {
                                    if !roots.contains(s) && !found.iter().any(|(x, _)| x == s) {
                                        found.push((s.clone(), i));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        })
    };
    for p in &fd.params {
        visit(&p.ty);
    }
    visit(&fd.ret);
    if !found.is_empty() {
        out.insert(fd.id.clone(), found);
    }
}

fn walk(t: &Ty, f: &mut impl FnMut(&Ty)) {
    f(t);
    match t {
        Ty::Qualified { quals, base } => {
            for q in quals {
                q.args.iter().for_each(|a| walk(a, f));
            }
            walk(base, f);
        }
        Ty::Named { args, .. } => args.iter().for_each(|a| walk(a, f)),
        Ty::Union(xs) | Ty::Tuple(xs) => xs.iter().for_each(|a| walk(a, f)),
        Ty::Array(x) => walk(x, f),
        Ty::Fn { params, ret, .. } => {
            params.iter().for_each(|a| walk(a, f));
            walk(ret, f);
        }
        _ => {}
    }
}

fn link_roots(l: &Ty) -> &[Ty] {
    match l {
        Ty::Link(rs) => rs,
        _ => &[],
    }
}

fn has_slot(l: &Ty) -> bool {
    link_roots(l).iter().any(|r| matches!(r, Ty::RootSlot(_)))
}

/// `t` with every root slot taken out: a link loses it, a projection left
/// with no link goes, a struct whose roots named a slot is rootless, and a
/// rooted variable (`It(?i)`) is its variable.
fn unslot(t: &Ty, opt_ins: &[String]) -> Ty {
    let un = |t: &Ty| unslot(t, opt_ins);
    match t {
        Ty::RootedVar { name, .. } => Ty::Var(name.clone()),
        Ty::Qualified { quals, base } => {
            let over_var = matches!(base.as_ref(), Ty::Var(_) | Ty::RootedVar { .. });
            let mut kept: Vec<Qual> = Vec::new();
            for q in quals {
                let mut q = q.map_tys(un);
                if (q.name == "proj" || q.name == "ref") && q.links.iter().any(has_slot) {
                    let mut links = q.links.clone();
                    // A slot right over a type variable is the opt-in: the
                    // variable stands for the projection, and the link goes.
                    // (A struct root's slot there is a projection of no
                    // known root, below.)
                    if over_var && links.last().is_some_and(|l| link_roots(l).iter().all(|r| matches!(r, Ty::RootSlot(s) if opt_ins.contains(s)))) {
                        links.pop();
                        if links.is_empty() {
                            continue;
                        }
                    }
                    // Any other slot leaves a projection with no root, as
                    // the lowering wrote one.
                    q.links = links
                        .iter()
                        .map(|l| Ty::Link(link_roots(l).iter().filter(|r| !matches!(r, Ty::RootSlot(_))).cloned().collect()))
                        .filter(|l| !link_roots(l).is_empty())
                        .collect();
                }
                kept.push(q);
            }
            let base = un(base);
            if kept.is_empty() {
                base
            } else {
                base.qualify(kept)
            }
        }
        Ty::Named { name, roots, args } => Ty::Named {
            name: name.clone(),
            roots: if roots.iter().any(has_slot) { Vec::new() } else { roots.clone() },
            args: args.iter().map(un).collect(),
        },
        Ty::Union(xs) => Ty::Union(xs.iter().map(un).collect()),
        Ty::Tuple(xs) => Ty::Tuple(xs.iter().map(un).collect()),
        Ty::Array(x) => Ty::Array(Box::new(un(x))),
        Ty::Fn { params, ret, contract, effects } => Ty::Fn {
            params: params.iter().map(un).collect(),
            ret: Box::new(un(ret)),
            contract: contract.clone(),
            effects: effects.clone(),
        },
        other => other.clone(),
    }
}
