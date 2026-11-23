//! [proj-root-slot] [backend-core-layers] The presentation pass: an opt-in
//! IR→IR helper both backends run on the program the IR builder hands them,
//! before they emit it.
//!
//! The checker's types carry root slots (`proj(?r) T`, `It(?i)`, a struct
//! root `ListIter<T>(?l)`), and a type variable binds only the type under a
//! slot (`T = Mut Player` under `proj(?r) T` for `hurt`'s elements). The
//! backends still emit the shape they were written for before slots reached
//! the types: a type variable standing for the projection, and no slot in a
//! signature. This pass keeps their input in that shape, from the slot
//! types alone:
//! - every slot is taken out of the types (`salvo_core::types::unslot`: a
//!   link loses it, a projection left with no link is one of no known
//!   root, a variable's own slot goes with its projection);
//! - a fn type's roots naming its own parameters by index
//!   (`Ty::RootParam`) are named again by the parameter names its contract
//!   keeps, unsaid where it keeps none (`salvo_core::types::fn_roots_named`),
//!   as fn types read before they named roots by index;
//! - at a call, a type argument whose variable sits right under a slot
//!   (`proj(?r) T`, `salvo_core::types::slots_over_vars`) is presented as
//!   the projection the slot bound (`T = proj(squad) Mut Player`), from the
//!   call's `root_bindings`.
//!
//! It answers the signatures as the builder gave them, slots in
//! ([`Slotted`]): what a backend reads `salvo_core::ir::sig`'s facts off.
//!
//! It retires when the Rust backend reads slots itself (WP-J).

use std::collections::HashMap;

use salvo_core::ir::nodes::{Decl, ExprKind, FnDecl, FnRef, Member, MemberRef, Param, Program};
use salvo_core::ir::sig::Sig;
use salvo_core::DeclId;
use salvo_core::{Qual, Ty};

/// [proj-root-slot] The fns' and effect members' signatures as the IR
/// builder gave them, before [`present_slots_as_opt_in`] took their slots
/// out: the types `salvo_core::ir::sig` reads its facts off.
#[derive(Default)]
pub struct Slotted {
    fns: HashMap<DeclId, Signature>,
    members: HashMap<(DeclId, usize), Signature>,
}

struct Signature {
    params: Vec<Param>,
    effect_params: usize,
    implicit_params: usize,
    ret: Ty,
}

impl Signature {
    fn sig(&self) -> Sig<'_> {
        Sig { params: &self.params, effect_params: self.effect_params, implicit_params: self.implicit_params, ret: &self.ret }
    }
}

impl Slotted {
    /// `f`'s signature with its slots. Every fn of the presented program is
    /// kept; one that is not was never presented, and is read as it is.
    pub fn of_fn<'a>(&'a self, f: &'a FnDecl) -> Sig<'a> {
        debug_assert!(self.fns.is_empty() || self.fns.contains_key(&f.id), "[proj-root-slot] `{}` was presented but not kept", f.name);
        self.fns.get(&f.id).map(Signature::sig).unwrap_or_else(|| Sig::of(f))
    }

    /// The signature of the effect member `at` (declared as `m`) with its
    /// slots, read as it is when it was never presented.
    pub fn of_member<'a>(&'a self, at: &MemberRef, m: &'a Member) -> Sig<'a> {
        debug_assert!(self.members.is_empty() || self.members.contains_key(&(at.interface.clone(), at.index)), "[proj-root-slot] `{}` was presented but not kept", m.name);
        self.members.get(&(at.interface.clone(), at.index)).map(Signature::sig).unwrap_or_else(|| Sig::of_member(m))
    }

    fn keep(&mut self, ir: &Program) {
        let fn_sig = |f: &FnDecl| Signature { params: f.params.clone(), effect_params: f.effect_params, implicit_params: f.implicit_params, ret: f.ret.clone() };
        for m in &ir.modules {
            for d in &m.decls {
                match d {
                    Decl::Fn(fd) => {
                        self.fns.insert(fd.id.clone(), fn_sig(fd));
                    }
                    Decl::Impl(h) => {
                        for fd in h.members.iter().chain(h.init.iter()) {
                            self.fns.insert(fd.id.clone(), fn_sig(fd));
                        }
                    }
                    Decl::Interface(i) => {
                        for (k, mem) in i.members.iter().enumerate() {
                            let s = Signature { params: mem.params.clone(), effect_params: 0, implicit_params: mem.implicit_params, ret: mem.ret.clone() };
                            self.members.insert((i.id.clone(), k), s);
                        }
                    }
                    _ => {}
                }
            }
        }
    }
}

/// Presents `ir`'s root slots to a backend as the opt-in shape it emits
/// (see the module doc), answering the signatures as they were.
pub fn present_slots_as_opt_in(ir: &mut Program) -> Slotted {
    let mut slotted = Slotted::default();
    slotted.keep(ir);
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
                    salvo_core::ir::walk::fn_tys(fd, &mut |t| *t = salvo_core::types::fn_roots_named(&salvo_core::types::unslot(t, &own)));
                }
                Decl::Impl(h) => {
                    for fd in h.members.iter_mut().chain(h.init.iter_mut()) {
                        let own = opt_ins(fd);
                        salvo_core::ir::walk::fn_tys(fd, &mut |t| *t = salvo_core::types::fn_roots_named(&salvo_core::types::unslot(t, &own)));
                    }
                }
                _ => {}
            }
            salvo_core::ir::walk::decl_tys_mut(d, &mut |t| *t = salvo_core::types::fn_roots_named(&salvo_core::types::unslot(t, &[])));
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
    slotted
}

/// At each call in `fd`'s body, a type argument whose variable sits right
/// under one of the callee's slots presents the projection the slot bound.
/// A root that is one of `fd`'s own slots: one directly over a type
/// variable of `fd` is that variable's own (nothing to show); any other (a
/// struct root's, `ListIter<T>(?l)`) shows as a projection with no root,
/// as `unslot` leaves it in `fd`'s own types.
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
            let bound = link_roots(&b.held_roots);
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
/// parameters (`proj(?r) T`), with the parameter's index: what its types
/// say (`salvo_core::types::slots_over_vars`).
fn note_slots(fd: &FnDecl, out: &mut HashMap<DeclId, Vec<(String, usize)>>) {
    let tys: Vec<&Ty> = fd.params.iter().map(|p| &p.ty).chain(std::iter::once(&fd.ret)).collect();
    let found: Vec<(String, usize)> = salvo_core::types::slots_over_vars(&tys)
        .into_iter()
        .filter_map(|(s, v)| fd.type_params.iter().position(|p| p.name == v && !p.effect).map(|i| (s, i)))
        .collect();
    if !found.is_empty() {
        out.insert(fd.id.clone(), found);
    }
}

fn link_roots(l: &Ty) -> &[Ty] {
    match l {
        Ty::Link(rs) => rs,
        _ => &[],
    }
}
