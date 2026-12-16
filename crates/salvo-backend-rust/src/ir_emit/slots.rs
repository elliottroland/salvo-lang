//! [proj-root-slot] [backend-core-layers] How the Rust backend reads the
//! root slots in the IR's types.
//!
//! [rs-slot-root] It groups a signature's slots ([`slot_groups`]), gives
//! each group that takes a parameter a hidden root (`bundle.rs`
//! `hidden_roots`), checks the roots a call hands them ([`root_conflict`]),
//! and renders a slot at a top-level lent parameter, which takes none, as
//! the borrow or the position (`top_slots`, `top_rep`, `top_slot_args`).
//! The emitted types are still read with the slots taken out, once:
//!
//! The IR's types carry their slots (`T in ?r`, `It(?i)`, a struct root
//! `ListIter<T>(?l)`), and a type variable under a slot binds only the type
//! under it (`T = Mut Player` under `T in ?r`). This backend renders a
//! slot as the shape it was written for before slots reached the types:
//! - in a fn's own types, a slot right over one of its type variables is
//!   that variable (the variable stands for what the slot binds), any other
//!   slot leaves its link (a projection left with no link is one of no
//!   known root), a struct whose roots named a slot is rootless, and a
//!   rooted variable (`It(?i)`) is its variable ([`read_slots`],
//!   `salvo_core::types::unslot`);
//! - at a call, a type argument whose variable sits right under one of the
//!   callee's slots is the projection the slot bound
//!   ([`Shared::slot_reps`], from the call's `RootBinding.held_roots`).
//!
//! The signatures as the IR builder gave them, slots in, are kept
//! ([`Slotted`]): `salvo_core::ir::sig` reads its facts off them.

use std::collections::HashMap;

use salvo_core::ir::nodes::{Decl, FnDecl, Member, MemberRef, Param, PassMode, Program, RootBinding, StructDecl};
use salvo_core::ir::sig::Sig;
use salvo_core::types::{Qual, Ty, UnionForm};
use salvo_core::DeclId;

use super::Shared;

/// [proj-root-slot] The fns' and effect members' signatures as the IR
/// builder gave them, before [`read_slots`] read their slots, and which
/// type parameter each fn's slots sit right over.
#[derive(Default)]
pub struct Slotted {
    fns: HashMap<DeclId, Signature>,
    members: HashMap<(DeclId, usize), Signature>,
    /// A fn's slots written right over one of its type parameters
    /// (`T in ?r`, `salvo_core::types::slots_over_vars`), with the
    /// parameter's index.
    over: HashMap<DeclId, Vec<(String, usize)>>,
    /// [rs-slot-root] Of those, the ones a fn writes as a struct's handed
    /// root ([`handed_roots`]).
    handed: HashMap<DeclId, Vec<String>>,
    /// [rs-slot-root] Each struct handing roots, by key ([`handed_roots`]).
    structs: HashMap<String, Handed>,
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
    /// `f`'s signature with its slots. Every fn of the program read is
    /// kept; one that is not was never read, and is read as it is.
    pub fn of_fn<'a>(&'a self, f: &'a FnDecl) -> Sig<'a> {
        debug_assert!(self.fns.is_empty() || self.fns.contains_key(&f.id), "[proj-root-slot] `{}` was read but not kept", f.name);
        self.fns.get(&f.id).map(Signature::sig).unwrap_or_else(|| Sig::of(f))
    }

    /// The signature of the effect member `at` (declared as `m`) with its
    /// slots, read as it is when it was never read.
    pub fn of_member<'a>(&'a self, at: &MemberRef, m: &'a Member) -> Sig<'a> {
        debug_assert!(self.members.is_empty() || self.members.contains_key(&(at.interface.clone(), at.index)), "[proj-root-slot] `{}` was read but not kept", m.name);
        self.members.get(&(at.interface.clone(), at.index)).map(Signature::sig).unwrap_or_else(|| Sig::of_member(m))
    }

    /// [rs-slot-root] Whether the struct of key `name` hands its fn fields
    /// one of its declared roots ([`handed_roots`]).
    pub fn hands_roots(&self, name: &str) -> bool {
        self.structs.contains_key(name)
    }

    /// [rs-slot-root] The struct of key `name`'s type parameters that sit
    /// right under one of its handed roots, as `(root, type parameter)`
    /// indices (`Mapping`'s `T` under `e` and `U` under `u`).
    pub fn handed_over(&self, name: &str) -> &[(usize, usize)] {
        self.structs.get(name).map(|h| h.over.as_slice()).unwrap_or_default()
    }

    /// [rs-slot-root] The type variables of `f` a struct's handed root
    /// written in its signature sits right over (`T` in `next(t: Mut
    /// Filtering<It, T>(?i, ?e)) -> (T in ?e)?`).
    pub fn handed_vars(&self, f: &FnDecl) -> Vec<String> {
        let Some(slots) = self.handed.get(&f.id) else { return Vec::new() };
        self.over.get(&f.id).map(|v| v.iter().filter(|(s, _)| slots.contains(s)).filter_map(|(_, i)| f.type_params.get(*i).map(|t| t.name.clone())).collect()).unwrap_or_default()
    }

    /// The slot `f` writes right over its type variable at index `ti`.
    pub fn slot_over_var(&self, f: &DeclId, ti: usize) -> Option<String> {
        self.over.get(f)?.iter().find(|(_, i)| *i == ti).map(|(s, _)| s.clone())
    }

    /// The slots `f` writes right over one of its type variables.
    pub fn own_slots(&self, f: &DeclId) -> Vec<String> {
        self.over.get(f).map(|v| v.iter().map(|(s, _)| s.clone()).collect()).unwrap_or_default()
    }

    fn keep(&mut self, ir: &Program, handed: &HashMap<String, Handed>) {
        let fn_sig = |f: &FnDecl| Signature { params: f.params.clone(), effect_params: f.effect_params, implicit_params: f.implicit_params, ret: f.ret.clone() };
        let keep_fn = |this: &mut Self, fd: &FnDecl| {
            this.fns.insert(fd.id.clone(), fn_sig(fd));
            let tys: Vec<&Ty> = fd.params.iter().map(|p| &p.ty).chain(std::iter::once(&fd.ret)).collect();
            let mut pairs = salvo_core::types::slots_over_vars(&tys);
            let handed_pairs = handed_slots_over_vars(&tys, handed);
            if !handed_pairs.is_empty() {
                this.handed.insert(fd.id.clone(), handed_pairs.iter().map(|(s, _)| s.clone()).collect());
            }
            for pair in handed_pairs {
                if !pairs.iter().any(|(s, _)| *s == pair.0) {
                    pairs.push(pair);
                }
            }
            let found: Vec<(String, usize)> = pairs
                .into_iter()
                .filter_map(|(s, v)| fd.type_params.iter().position(|p| p.name == v && !p.effect).map(|i| (s, i)))
                .collect();
            if !found.is_empty() {
                this.over.insert(fd.id.clone(), found);
            }
        };
        for m in &ir.modules {
            for d in &m.decls {
                match d {
                    Decl::Fn(fd) => keep_fn(self, fd),
                    Decl::Impl(h) => h.members.iter().chain(h.init.iter()).for_each(|fd| keep_fn(self, fd)),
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

/// Reads `ir`'s root slots the way this backend renders them (see the
/// module doc), answering the signatures as they were.
pub fn read_slots(ir: &mut Program, key: &dyn Fn(&StructDecl) -> String) -> Slotted {
    let mut slotted = Slotted::default();
    let handed = handed_roots(ir, key);
    slotted.keep(ir, &handed);
    slotted.structs = handed.clone();
    for m in &mut ir.modules {
        for d in &mut m.decls {
            match d {
                Decl::Fn(fd) => read_fn_slots(&slotted, fd, &handed),
                Decl::Impl(h) => {
                    for fd in h.members.iter_mut().chain(h.init.iter_mut()) {
                        read_fn_slots(&slotted, fd, &handed);
                    }
                }
                Decl::Struct(st) => {
                    // [rs-slot-root] A handed root's projection over a type
                    // variable is the variable: the call site spells what
                    // it binds, as for a fn's own slot.
                    let names: Vec<String> = handed.get(&key(st)).map(|h| h.roots.iter().filter(|(_, h)| *h).map(|(r, _)| r.clone()).collect()).unwrap_or_default();
                    if !names.is_empty() {
                        for f in &mut st.fields {
                            f.ty = without_handed_links(&f.ty, &names);
                        }
                    }
                }
                _ => {}
            }
            salvo_core::ir::walk::decl_tys_mut(d, &mut |t| *t = salvo_core::types::unslot(&with_handed_args(t, &handed), &[]));
        }
    }
    slotted
}

/// Reads one fn's slots: its own slots go from its types, and a result
/// projecting only into a struct's handed roots (`next(t: Mut
/// Filtering<It, T>(?i, ?e)) -> (T in ?e)?`) borrows no
/// parameter: what it answers is in the caller's root, which the struct
/// does not hold.
fn read_fn_slots(slotted: &Slotted, fd: &mut FnDecl, handed: &HashMap<String, Handed>) {
    let own = slotted.own_slots(&fd.id);
    if let Some(handed) = slotted.handed.get(&fd.id) {
        let mut links: Vec<Ty> = Vec::new();
        proj_links(&fd.ret, &mut links);
        if !links.is_empty() && links.iter().all(|l| !link_places(l).is_empty() && link_places(l).iter().all(|r| matches!(r, Ty::RootSlot(s) if handed.contains(s)))) {
            fd.borrows.clear();
        }
    }
    salvo_core::ir::walk::fn_tys(fd, &mut |t| *t = salvo_core::types::unslot(&with_handed_args(t, handed), &own));
}

/// The links of every projection in `t` outside fn types.
fn proj_links(t: &Ty, out: &mut Vec<Ty>) {
    match &*t.flat_view() {
        Ty::Qualified { quals, base } => {
            for q in quals.iter().filter(|q| salvo_core::types::is_proj_name(&q.name)) {
                out.extend(q.links.iter().cloned());
            }
            proj_links(base, out);
        }
        Ty::Inst { view, .. } => proj_links(&view.view_ty(), out),
        Ty::Named { args, .. } | Ty::Union(args) | Ty::Tuple(args) => args.iter().for_each(|a| proj_links(a, out)),
        Ty::Array(x) => proj_links(x, out),
        _ => {}
    }
}

/// [rs-slot-root] Each struct's **handed** roots, by the struct's key: the
/// declared roots no field holds as data (`field_root_slots` names none of
/// them), so they appear only in its fn-typed fields' types, or as an
/// `It(i)`'s own roots, and its member fns are handed them per call
/// (`Filtering<It, T>(i, e)`'s both; `ListIter<T>(l)` holds `l` in
/// `items`). Structs with none are left out.
fn handed_roots(ir: &Program, key: &dyn Fn(&StructDecl) -> String) -> HashMap<String, Handed> {
    let mut out = HashMap::new();
    for d in ir.modules.iter().flat_map(|m| &m.decls) {
        let Decl::Struct(s) = d else { continue };
        if s.roots.is_empty() {
            continue;
        }
        let held: Vec<usize> = s.fields.iter().flat_map(|f| salvo_core::ir::sig::field_root_slots(s, f)).collect();
        let flags: Vec<(String, bool)> = s.roots.iter().enumerate().map(|(i, r)| (r.clone(), !held.contains(&i))).collect();
        if !flags.iter().any(|(_, h)| *h) {
            continue;
        }
        let names: Vec<String> = flags.iter().filter(|(_, h)| *h).map(|(r, _)| r.clone()).collect();
        let mut over: Vec<(usize, usize)> = Vec::new();
        for f in &s.fields {
            proj_over_vars(&f.ty, &mut |links, v| {
                let Some(l) = links.last() else { return };
                let places = link_places(l);
                let [Ty::ValueRef { path, .. }] = places else { return };
                let (Some(ri), Some(vi)) = (s.roots.iter().position(|r| r == path), s.type_params.iter().position(|t| t.name == v)) else { return };
                if names.contains(path) && !over.contains(&(ri, vi)) {
                    over.push((ri, vi));
                }
            });
        }
        out.insert(key(s), Handed { roots: flags, over });
    }
    out
}

/// [rs-slot-root] A struct's handed roots: each declared root with whether
/// it is handed, and which of its type parameters sit right under a handed
/// root in its fields (`(root, type parameter)` indices: `Filtering`'s `T`
/// under `e`).
#[derive(Clone, Debug)]
pub struct Handed {
    roots: Vec<(String, bool)>,
    over: Vec<(usize, usize)>,
}

/// Calls `f` with each projection's links and the type variable it sits
/// right over, anywhere in `t`, fn types included.
fn proj_over_vars(t: &Ty, f: &mut dyn FnMut(&[Ty], &str)) {
    match &*t.flat_view() {
        Ty::Qualified { quals, base } => {
            if let Ty::Var(v) | Ty::RootedVar { name: v, .. } = base.as_ref() {
                for q in quals.iter().filter(|q| salvo_core::types::is_proj_name(&q.name)) {
                    f(&q.links, v);
                }
            }
            quals.iter().for_each(|q| q.args.iter().for_each(|a| proj_over_vars(a, f)));
            proj_over_vars(base, f);
        }
        Ty::Inst { view, .. } => proj_over_vars(&view.view_ty(), f),
        Ty::Named { args, .. } | Ty::Union(args) | Ty::Tuple(args) => args.iter().for_each(|a| proj_over_vars(a, f)),
        Ty::Array(x) => proj_over_vars(x, f),
        Ty::Fn { params, ret, .. } => {
            params.iter().for_each(|a| proj_over_vars(a, f));
            proj_over_vars(ret, f);
        }
        _ => {}
    }
}

/// [rs-slot-root] `t` with each handed-root struct's type arguments that
/// sit under a handed root bound to a place spelled as the projection the
/// root binds (`Filtering<It, Mut Player>(squad, squad)` holds elements
/// `Mut Player in squad`): its Rust type parameter stands for the
/// elements' representation, as a slotted fn's does.
fn with_handed_args(t: &Ty, handed: &HashMap<String, Handed>) -> Ty {
    let un = |t: &Ty| with_handed_args(t, handed);
    match t {
        Ty::Qualified { quals, base } => Ty::Qualified { quals: quals.iter().map(|q| q.map_tys(un)).collect(), base: Box::new(un(base)) },
        Ty::Named { name, roots, args } => {
            let mut args: Vec<Ty> = args.iter().map(un).collect();
            if let Some(h) = handed.get(name) {
                for (ri, vi) in &h.over {
                    let Some(a) = args.get_mut(*vi) else { continue };
                    // A value whose roots its type leaves unsaid (a
                    // temporary's walk) holds projections of no known root.
                    let links: Vec<Ty> = match roots.get(*ri) {
                        Some(l) if link_places(l).iter().any(|r| matches!(r, Ty::RootSlot(_))) => continue,
                        Some(l) if !link_places(l).is_empty() => vec![l.clone()],
                        _ => Vec::new(),
                    };
                    if a.is_proj() || a.is_unknown() || matches!(a.strip_quals(), Ty::Var(_)) {
                        continue;
                    }
                    *a = a.clone().qualify(vec![Qual { name: "proj".into(), args: Vec::new(), links, effect: false }]);
                }
            }
            Ty::Named { name: name.clone(), roots: roots.clone(), args }
        }
        inst @ Ty::Inst { .. } => inst.rebuild_set(un).unwrap_or_else(|| inst.clone()),
        opt if opt.is_bare_option() => salvo_core::ir::unions::map_optional(opt, un).unwrap_or_else(|| opt.clone()),
        Ty::Union(xs) => Ty::Union(xs.iter().map(un).collect()),
        Ty::Tuple(xs) => Ty::Tuple(xs.iter().map(un).collect()),
        Ty::Array(x) => Ty::Array(Box::new(un(x))),
        Ty::Fn { params, ret, contract, effects } => Ty::Fn { params: params.iter().map(un).collect(), ret: Box::new(un(ret)), contract: contract.clone(), effects: effects.clone() },
        other => other.clone(),
    }
}

fn link_places(l: &Ty) -> &[Ty] {
    match l {
        Ty::Link(rs) => rs,
        _ => &[],
    }
}

/// `t` with each projection right over a type variable whose innermost link
/// names only `names` (a struct's handed roots, as its fields write them)
/// losing that link: the variable stands for the projection.
fn without_handed_links(t: &Ty, names: &[String]) -> Ty {
    let un = |t: &Ty| without_handed_links(t, names);
    match t {
        Ty::Qualified { quals, base } => {
            let over_var = matches!(base.as_ref(), Ty::Var(_) | Ty::RootedVar { .. });
            let mut kept: Vec<Qual> = Vec::new();
            for q in quals {
                let mut q = q.map_tys(un);
                if over_var && salvo_core::types::is_proj_name(&q.name) {
                    let handed = |l: &Ty| !link_places(l).is_empty() && link_places(l).iter().all(|r| matches!(r, Ty::ValueRef { path, .. } if names.contains(path)));
                    if q.links.last().is_some_and(handed) {
                        q.links.pop();
                        if q.links.is_empty() {
                            continue;
                        }
                    }
                }
                kept.push(q);
            }
            let base = un(base);
            if kept.is_empty() { base } else { base.qualify(kept) }
        }
        Ty::Named { name, roots, args } => Ty::Named { name: name.clone(), roots: roots.clone(), args: args.iter().map(un).collect() },
        inst @ Ty::Inst { .. } => inst.rebuild_set(un).unwrap_or_else(|| inst.clone()),
        opt if opt.is_bare_option() => salvo_core::ir::unions::map_optional(opt, un).unwrap_or_else(|| opt.clone()),
        Ty::Union(xs) => Ty::Union(xs.iter().map(un).collect()),
        Ty::Tuple(xs) => Ty::Tuple(xs.iter().map(un).collect()),
        Ty::Array(x) => Ty::Array(Box::new(un(x))),
        Ty::Fn { params, ret, contract, effects } => Ty::Fn { params: params.iter().map(un).collect(), ret: Box::new(un(ret)), contract: contract.clone(), effects: effects.clone() },
        other => other.clone(),
    }
}

/// [rs-slot-root] The slots a signature writes as a struct's handed root
/// (`Filtering<It, T>(?i, ?e)`, `handed` from [`handed_roots`]) that sit
/// right over a type variable elsewhere in it (`(T in ?e)?`),
/// each with its variable: such a slot is the variable's own, as a fn's
/// `T in ?r` is, so the variable stands for what it binds.
fn handed_slots_over_vars(tys: &[&Ty], handed: &HashMap<String, Handed>) -> Vec<(String, String)> {
    fn walk(t: &Ty, f: &mut dyn FnMut(&Ty)) {
        f(t);
        match &*t.flat_view() {
            Ty::Qualified { quals, base } => {
                quals.iter().for_each(|q| q.args.iter().for_each(|a| walk(a, f)));
                walk(base, f);
            }
            Ty::Inst { view, .. } => walk(&view.view_ty(), f),
            Ty::Named { args, .. } | Ty::Union(args) | Ty::Tuple(args) => args.iter().for_each(|a| walk(a, f)),
            Ty::Array(x) => walk(x, f),
            Ty::Fn { params, ret, .. } => {
                params.iter().for_each(|a| walk(a, f));
                walk(ret, f);
            }
            _ => {}
        }
    }
    let mut slots: Vec<String> = Vec::new();
    for t in tys {
        walk(t, &mut |t| {
            let Ty::Named { name, roots, .. } = t else { return };
            let Some(h) = handed.get(name) else { return };
            for (l, (_, h)) in roots.iter().zip(&h.roots) {
                for r in link_places(l) {
                    if let Ty::RootSlot(s) = r {
                        if *h && !slots.contains(s) {
                            slots.push(s.clone());
                        }
                    }
                }
            }
        });
    }
    let mut found: Vec<(String, String)> = Vec::new();
    // A type argument under a handed root: `Mapping<It, T, U>(?i, ?e)`'s `T`.
    for t in tys {
        walk(t, &mut |t| {
            let Ty::Named { name, roots, args } = t else { return };
            let Some(h) = handed.get(name) else { return };
            for (ri, vi) in &h.over {
                let (Some(l), Some(Ty::Var(v))) = (roots.get(*ri), args.get(*vi).map(|a| a.strip_quals())) else { continue };
                if let [Ty::RootSlot(s)] = link_places(l) {
                    if !found.iter().any(|(x, _)| x == s) {
                        found.push((s.clone(), v.clone()));
                    }
                }
            }
        });
    }
    for t in tys {
        walk(t, &mut |t| {
            let Ty::Qualified { quals, base } = t else { return };
            let (Ty::Var(v) | Ty::RootedVar { name: v, .. }) = base.as_ref() else { return };
            for q in quals.iter().filter(|q| salvo_core::types::is_proj_name(&q.name)) {
                let Some(l) = q.links.last() else { continue };
                let rs = link_places(l);
                if rs.is_empty() || !rs.iter().all(|r| matches!(r, Ty::RootSlot(s) if slots.contains(s))) {
                    continue;
                }
                for r in rs {
                    if let Ty::RootSlot(s) = r {
                        if !found.iter().any(|(x, _)| x == s) {
                            found.push((s.clone(), v.clone()));
                        }
                    }
                }
            }
        });
    }
    found
}

/// [rs-slot-root] A group of a signature's root slots: slots lying within
/// one another (a chain `T in ?b & ?a`, a struct's root over its
/// type arguments `S<T in ?b>(?a)`, a step over a rooted variable
/// `It(?i)` answering `(T in ?e)?`) are one group, and
/// `vars` are the type variables a slot of the group sits over.
#[derive(Clone, Debug, PartialEq)]
pub struct SlotGroup {
    pub slots: Vec<String>,
    pub vars: Vec<String>,
}

/// Every slot `t` names, in order: a link's, a struct root's, a rooted
/// variable's.
fn slots_in(t: &Ty, out: &mut Vec<String>) {
    let mut add = |s: &str| {
        if !out.iter().any(|x| x == s) {
            out.push(s.to_string());
        }
    };
    match &*t.flat_view() {
        Ty::RootSlot(s) => add(s),
        Ty::RootedVar { slot, .. } => add(slot),
        Ty::Link(rs) => rs.iter().for_each(|r| slots_in(r, out)),
        Ty::Qualified { quals, base } => {
            for q in quals {
                q.links.iter().chain(q.args.iter()).for_each(|l| slots_in(l, out));
            }
            slots_in(base, out);
        }
        Ty::Named { roots, args, .. } => roots.iter().chain(args.iter()).for_each(|a| slots_in(a, out)),
        Ty::Inst { view, .. } => slots_in(&view.view_ty(), out),
        Ty::Union(xs) | Ty::Tuple(xs) => xs.iter().for_each(|a| slots_in(a, out)),
        Ty::Array(e) => slots_in(e, out),
        Ty::Fn { params, ret, .. } => {
            params.iter().for_each(|a| slots_in(a, out));
            slots_in(ret, out);
        }
        _ => {}
    }
}

fn slots_of(t: &Ty) -> Vec<String> {
    let mut out = Vec::new();
    slots_in(t, &mut out);
    out
}

/// The pairs of slots `t` says lie within one another by its shape: a
/// chain's links, and a struct's root slots with the slots of its type
/// arguments.
fn within_pairs(t: &Ty, out: &mut Vec<(String, String)>) {
    match &*t.flat_view() {
        Ty::Qualified { quals, base } => {
            for q in quals {
                let chain: Vec<String> = q.links.iter().flat_map(slots_of).collect();
                for w in chain.windows(2) {
                    out.push((w[0].clone(), w[1].clone()));
                }
                q.args.iter().for_each(|a| within_pairs(a, out));
            }
            within_pairs(base, out);
        }
        Ty::Named { roots, args, .. } => {
            let own: Vec<String> = roots.iter().flat_map(slots_of).collect();
            let inner: Vec<String> = args.iter().flat_map(slots_of).collect();
            for a in &own {
                for b in &inner {
                    out.push((a.clone(), b.clone()));
                }
            }
            args.iter().for_each(|a| within_pairs(a, out));
        }
        Ty::Inst { view, .. } => within_pairs(&view.view_ty(), out),
        Ty::Union(xs) | Ty::Tuple(xs) => xs.iter().for_each(|a| within_pairs(a, out)),
        Ty::Array(e) => within_pairs(e, out),
        Ty::Fn { params, ret, .. } => {
            params.iter().for_each(|a| within_pairs(a, out));
            within_pairs(ret, out);
        }
        _ => {}
    }
}

/// [rs-slot-root] The slot groups of a signature, in the order their first
/// slot occurs. `vars` are its type variables (effect variables aside);
/// `is_step` says which fn types are an iterator's step.
pub fn slot_groups(sig: Sig<'_>, vars: &[String], is_step: &dyn Fn(&Ty) -> bool) -> Vec<SlotGroup> {
    let tys: Vec<&Ty> = sig.params.iter().map(|p| &p.ty).chain(std::iter::once(sig.ret)).collect();
    let mut order: Vec<String> = Vec::new();
    for t in &tys {
        slots_in(t, &mut order);
    }
    let mut pairs: Vec<(String, String)> = Vec::new();
    for t in &tys {
        within_pairs(t, &mut pairs);
    }
    // A rooted variable's slot, by variable.
    let mut rooted: Vec<(String, String)> = Vec::new();
    fn rooted_in(t: &Ty, out: &mut Vec<(String, String)>) {
        match &*t.flat_view() {
            Ty::RootedVar { name, slot } => out.push((name.clone(), slot.clone())),
            Ty::Qualified { quals, base } => {
                quals.iter().flat_map(|q| q.args.iter()).for_each(|a| rooted_in(a, out));
                rooted_in(base, out);
            }
            Ty::Inst { view, .. } => rooted_in(&view.view_ty(), out),
            Ty::Named { args, .. } | Ty::Union(args) | Ty::Tuple(args) => args.iter().for_each(|a| rooted_in(a, out)),
            Ty::Array(e) => rooted_in(e, out),
            Ty::Fn { params, ret, .. } => {
                params.iter().for_each(|a| rooted_in(a, out));
                rooted_in(ret, out);
            }
            _ => {}
        }
    }
    for t in &tys {
        rooted_in(t, &mut rooted);
    }
    for t in tys.iter().filter(|t| is_step(t)) {
        let Ty::Fn { params, ret, .. } = t.strip_quals() else { continue };
        let answered = slots_of(ret);
        for (v, s) in &rooted {
            if params.iter().any(|p| super::rooted::mentions(p, v)) {
                for e in &answered {
                    pairs.push((s.clone(), e.clone()));
                }
            }
        }
    }
    // Union-find over the slots' indices in `order`.
    let mut parent: Vec<usize> = (0..order.len()).collect();
    fn find(parent: &mut Vec<usize>, i: usize) -> usize {
        let mut i = i;
        while parent[i] != i {
            parent[i] = parent[parent[i]];
            i = parent[i];
        }
        i
    }
    let ix = |s: &str| order.iter().position(|x| x == s);
    for (a, b) in &pairs {
        let (Some(a), Some(b)) = (ix(a), ix(b)) else { continue };
        let (ra, rb) = (find(&mut parent, a), find(&mut parent, b));
        if ra != rb {
            parent[ra.max(rb)] = ra.min(rb);
        }
    }
    let over: Vec<(String, String)> = salvo_core::types::slots_over_vars(&tys);
    let mut groups: Vec<(usize, SlotGroup)> = Vec::new();
    for (i, s) in order.iter().enumerate() {
        let r = find(&mut parent, i);
        let at = match groups.iter().position(|(g, _)| *g == r) {
            Some(at) => at,
            None => {
                groups.push((r, SlotGroup { slots: Vec::new(), vars: Vec::new() }));
                groups.len() - 1
            }
        };
        let g = &mut groups[at].1;
        g.slots.push(s.clone());
        let under = over.iter().filter(|(x, _)| x == s).map(|(_, v)| v).chain(rooted.iter().filter(|(_, x)| x == s).map(|(v, _)| v));
        for v in under {
            if vars.contains(v) && !g.vars.contains(v) {
                g.vars.push(v.clone());
            }
        }
    }
    groups.into_iter().map(|(_, g)| g).collect()
}

/// [rs-slot-root] Why a call cannot hand its callee's groups their roots.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RootConflict {
    /// One group's positions are in two different roots.
    TwoRoots,
    /// Two groups are handed one root, one of them `&mut`: two borrows of
    /// it at once, which rustc refuses.
    Shared,
}

/// [rs-slot-root] Whether the roots a call hands its callee's groups (per
/// group, each root by its place and whether it is lent `&mut`) can all be
/// passed: one root per group, and a root shared between groups only read.
pub fn root_conflict(groups: &[Vec<(String, bool)>]) -> Option<RootConflict> {
    for g in groups {
        if g.iter().any(|(r, _)| *r != g[0].0) {
            return Some(RootConflict::TwoRoots);
        }
    }
    for (i, a) in groups.iter().enumerate() {
        for b in &groups[i + 1..] {
            let (Some((ra, ma)), Some((rb, mb))) = (a.first(), b.first()) else { continue };
            if ra == rb && (*ma || *mb) {
                return Some(RootConflict::Shared);
            }
        }
    }
    None
}

/// [rs-slot-root] How a call holds a type variable under a top-level slot
/// of its callee (one that takes no root, the Rust rendering record §2.3), bound
/// to a projection.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TopRep {
    /// Every occurrence is read-only: the variable is the borrow `&X`.
    Borrow,
    /// One occurrence is writable: the variable is the position.
    Position,
}

/// [rs-slot-root] Why a call over a top-level slot is refused.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TopRefusal {
    /// A bare `T` beside a position, or consumed, answered or held.
    Element,
}

/// Whether `t` is the slot `s` right over the variable `v` at its top
/// (`T in ?s`, `Mut T in ?s`, `(T in ?s)?`).
pub(crate) fn top_slot_at(t: &Ty, s: &str, v: &str) -> bool {
    let flat = t.flat_view();
    let t = match &*flat {
        Ty::Union(arms) if arms.len() == 2 && arms.iter().any(|a| a.is_none_ty()) => arms.iter().find(|a| !a.is_none_ty()).unwrap_or(t),
        _ => t,
    };
    let Ty::Qualified { quals, base } = t else { return false };
    matches!(base.as_ref(), Ty::Var(x) if x == v) && quals.iter().any(|q| salvo_core::types::is_proj_name(&q.name) && q.links.iter().flat_map(slots_of).any(|x| x == s))
}

/// Whether `t` is a union with the slot `s` right over `v` for one arm and
/// the bare `v` for another (`T in ?s | T`).
pub(crate) fn slot_and_bare_arms(t: &Ty, s: &str, v: &str) -> bool {
    let t = match t.strip_quals() {
        Ty::Inst { view, .. } => view.view_ty(),
        other => std::borrow::Cow::Borrowed(other),
    };
    let UnionForm::Arms(arms) = t.strip_quals().flat_union_form() else { return false };
    arms.iter().any(|a| top_slot_at(a, s, v)) && arms.iter().any(|a| bare_at(a, v))
}

/// Whether `t` is the bare variable `v` (`T`, `Mut T`, `T?`), no slot over it.
pub(crate) fn bare_at(t: &Ty, v: &str) -> bool {
    let flat = t.flat_view();
    let t = match &*flat {
        Ty::Union(arms) if arms.len() == 2 && arms.iter().any(|a| a.is_none_ty()) => arms.iter().find(|a| !a.is_none_ty()).unwrap_or(t),
        _ => t,
    };
    matches!(t.strip_quals(), Ty::Var(x) if x == v) && !t.is_proj()
}

/// Whether `t` writes through `v`: `Mut T` at its top, or under a `Mut`
/// element (`List<Mut T>`).
fn writes_var(t: &Ty, v: &str) -> bool {
    match &*t.flat_view() {
        Ty::Qualified { quals, base } => (quals.iter().any(|q| q.name == "Mut") && matches!(base.as_ref(), Ty::Var(x) if x == v)) || writes_var(base, v),
        Ty::Inst { view, .. } => writes_var(&view.view_ty(), v),
        Ty::Named { args, .. } | Ty::Union(args) | Ty::Tuple(args) => args.iter().any(|a| writes_var(a, v)),
        Ty::Array(e) => writes_var(e, v),
        _ => false,
    }
}

/// [rs-slot-root] The type argument a top-level-slot variable is spelled
/// with: its projection read-only (`Player in squad`, rendered `&X`) for
/// the borrow, as a `ref` (its path type) for the position.
pub fn top_type_arg(arg: &Ty, rep: TopRep) -> Ty {
    let Ty::Qualified { quals, base } = arg else { return arg.clone() };
    let quals: Vec<Qual> = match rep {
        TopRep::Borrow => quals
            .iter()
            .filter(|q| q.name != "Mut")
            .map(|q| if q.name == "ref" { Qual { name: "proj".into(), ..q.clone() } } else { q.clone() })
            .collect(),
        TopRep::Position => {
            let mut qs: Vec<Qual> = quals.iter().map(|q| if q.name == "proj" { Qual { name: "ref".into(), ..q.clone() } } else { q.clone() }).collect();
            if !qs.iter().any(|q| q.name == "Mut") {
                qs.insert(0, Qual { name: "Mut".into(), args: Vec::new(), links: Vec::new(), effect: false });
            }
            qs
        }
    };
    if quals.is_empty() { base.as_ref().clone() } else { Ty::Qualified { quals, base: base.clone() } }
}

impl<'a, 'p> super::ModuleEmitter<'a, 'p> {
    /// [rs-slot-root] [rs-generic-proj] The position `arg` is, when it is
    /// a handle one list index into a container reached by fields: the
    /// container's handle and the index's code (a `usize`).
    pub fn index_handle(&self, arg: &salvo_core::ir::Expr) -> Option<(super::paths::Handle, String)> {
        let Some(super::paths::HandleBinding::Total(mut h)) = super::body::bare(arg).and_then(|r| self.handle_of(&r.0)) else { return None };
        let Some(super::paths::SStep::Dyn(super::paths::PStep::Index, code)) = h.steps.pop() else { return None };
        if h.steps.iter().any(|st| !matches!(st, super::paths::SStep::Field(_) | super::paths::SStep::Tuple(_))) {
            return None;
        }
        Some((h, code))
    }

    /// [rs-slot-root] The container a call's written top-level slot `s`
    /// over `v` holds its positions in: its first argument at the slot's.
    pub fn top_slot_root(&self, f: &FnDecl, args: &[salvo_core::ir::Expr], v: &str, s: &str) -> Option<(super::paths::Handle, Vec<usize>)> {
        let sig = self.s.slotted.of_fn(f);
        let at: Vec<usize> = sig.params.iter().take(args.len()).enumerate().filter(|(_, p)| top_slot_at(&self.s.unalias(&p.ty), s, v)).map(|(i, _)| i).collect();
        let h = at.first().and_then(|&i| self.index_handle(&args[i])).map(|(h, _)| h)?;
        Some((h, at))
    }

    /// [rs-slot-root] A call's arguments at its callee's top-level slots
    /// and the bare variables beside them, in the variable's
    /// representation: a borrow `&X` is lent as `&&X`; a position is passed
    /// as the position of the handle it is (`&h`), every one in one root,
    /// which the `let` binding the call's result takes (`f.top_pos_root`).
    pub fn top_slot_args(&mut self, f: &FnDecl, args: &[salvo_core::ir::Expr], reps: &[(String, String, TopRep)], a: &mut [String]) {
        let tys: Vec<Ty> = self.s.slotted.of_fn(f).params.iter().map(|p| p.ty.clone()).collect();
        let mut root: Option<super::paths::Handle> = None;
        // [rs-lent] A kept slot's variable is taken in its lent form: a borrow
        // as itself, a position by value.
        let lent: Vec<bool> = self.fn_params(f).iter().map(|p| super::lent::holds_lent(&p.ty)).collect();
        for (v, s, rep) in reps {
            for (i, t) in tys.iter().enumerate().take(args.len().min(a.len())) {
                let t = self.s.unalias(t);
                let optional = t.has_none_arm();
                let at_slot = top_slot_at(&t, s, v);
                match rep {
                    TopRep::Borrow => {
                        // A projection argument is held as the element's
                        // borrow (`&X`) and lent one deeper; an owned one
                        // is already lent as the representation.
                        if !optional && (at_slot || bare_at(&t, v)) && f.params[i].mode != PassMode::Moved && self.s.holds_proj(&args[i].ty) && !lent.get(i).copied().unwrap_or(false) {
                            let simple = a[i].starts_with('&') || a[i].chars().all(|c| c.is_alphanumeric() || c == '_');
                            a[i] = if simple { format!("&{}", a[i]) } else { format!("&({})", a[i]) };
                        }
                    }
                    TopRep::Position if at_slot && self.f.held_slot.as_ref().is_some_and(|(hv, _)| hv == v) => {
                        // [rs-proj-held] A position enters the `Held` as `At`, a named value as
                        // its `Name`: the callee holds both as the one `Copy` type.
                        let held = self.f.held_slot.clone().map(|(_, t)| t).unwrap_or(Ty::Unknown);
                        let code = self.value_into(&args[i], &held, 0);
                        a[i] = if f.params[i].mode == PassMode::LentMut { format!("&mut {{ {code} }}") } else if lent.get(i).copied().unwrap_or(false) { code } else { format!("&{code}") };
                    }
                    TopRep::Position if at_slot => {
                        let pos = if optional { None } else { super::body::bare(&args[i]).and_then(|r| self.handle_of(&r.0)) };
                        let Some(super::paths::HandleBinding::Total(mut h)) = pos else {
                            self.error(crate::messages::rs_slot_root_position(&f.name));
                            return;
                        };
                        // One list index into a container reached by
                        // fields: the position is a `usize`.
                        let Some(super::paths::SStep::Dyn(super::paths::PStep::Index, code)) = h.steps.pop() else {
                            self.error(crate::messages::rs_slot_root_position(&f.name));
                            return;
                        };
                        if h.steps.iter().any(|st| !matches!(st, super::paths::SStep::Field(_) | super::paths::SStep::Tuple(_))) {
                            self.error(crate::messages::rs_slot_root_position(&f.name));
                            return;
                        }
                        let key = self.render_path(&h.root, &h.steps, false);
                        if root.as_ref().is_some_and(|r| self.render_path(&r.root, &r.steps, false) != key) {
                            self.error(crate::messages::rs_slot_root_position(&f.name));
                            return;
                        }
                        // A body never writes a position it is lent: a
                        // `Mut` one is lent as a copy.
                        a[i] = if f.params[i].mode == PassMode::LentMut { format!("&mut {{ {code} }}") } else if lent.get(i).copied().unwrap_or(false) { code } else { format!("&{code}") };
                        root = Some(h);
                    }
                    TopRep::Position => {}
                }
            }
        }
        for (v, s, rep) in reps {
            if *rep != TopRep::Position {
                continue;
            }
            // The callbacks over a position are built at the call
            // (`ModuleEmitter::free_callbacks`).
            let answers = top_slot_at(self.s.slotted.of_fn(f).ret, s, v);
            if self.f.held_slot.as_ref().is_some_and(|(hv, _)| hv == v) {
                continue;
            }
            if root.is_none() || (answers && !self.f.top_pos_let) {
                self.error(crate::messages::rs_slot_root_position(&f.name));
                return;
            }
            if answers {
                self.f.top_pos_root = root.clone();
            }
        }
    }

    /// [rs-slot-root] A top-level slot's position as its call's turbofish
    /// spells it: its path type (`pick::<usize>`; a list index where the
    /// type names no container). Only these: other `ref` type arguments
    /// keep `ty`'s spelling.
    pub fn type_arg(&mut self, t: &Ty) -> String {
        // `top_slot_args` passes only a list index (one `Dyn(Index)` step
        // after fields): its path type.
        if super::body::held_mixed(t) {
            // [rs-proj-held] A join of one container's positions and named values: the
            // `Held` with no value of its own, which is `Copy`.
            if let Some(pt) = self.handle_path_ty(t) {
                let pt_text = self.path_rust(&pt);
                return format!("crate::seq::Held<{pt_text}, std::convert::Infallible>");
            }
        }
        if t.is_ref() {
            return "usize".to_string();
        }
        self.ty(t)
    }

    /// [rs-slot-root] Whether `value` is a call answering a position of a
    /// top-level slot (a writable result over places).
    pub fn top_position_call(&self, value: &salvo_core::ir::Expr) -> bool {
        let salvo_core::ir::ExprKind::Call { target: salvo_core::ir::FnRef::Decl(id), type_args, root_bindings, .. } = &value.kind else { return false };
        let Some(f) = self.s.fn_decl(id) else { return false };
        if self.s.ast_fn(id).is_some_and(|af| af.intrinsic) || type_args.len() != f.type_params.len() {
            return false;
        }
        let tas = self.s.slot_reps(id, type_args, root_bindings, &self.f.own_slots).unwrap_or_else(|| type_args.clone());
        self.top_slots(f).iter().any(|(ti, v, s)| tas.get(*ti).is_some_and(|a| self.s.holds_proj(a)) && self.top_rep(f, v, s, &value.ty) == Ok(TopRep::Position))
    }

    /// [rs-slot-root] The callee's type variables under a **top-level
    /// slot**: a slot written right over the variable that takes no root
    /// (no list group or iterator group holds the variable), every
    /// occurrence of which outside fn types is a parameter's or the
    /// result's top (`a: T in ?r`, `-> T in ?r`, `(T in ?r)?`). By
    /// type parameter index.
    pub fn top_slots(&self, f: &FnDecl) -> Vec<(usize, String, String)> {
        if !self.hidden_roots(f).is_empty() || self.s.is_locator(f) {
            return Vec::new();
        }
        let rooted: Vec<String> = self.rooted_vars(f).into_iter().map(|r| r.var).collect();
        let sig = self.s.slotted.of_fn(f);
        let Some(over) = self.s.slotted.over.get(&f.id) else { return Vec::new() };
        let mut out = Vec::new();
        for (slot, ti) in over {
            let Some(tp) = f.type_params.get(*ti) else { continue };
            if rooted.contains(&tp.name) {
                continue;
            }
            // A consumed parameter at the slot (`keep(value: T in ?root)
            // => !value`) hands the value on as it is.
            let lent = sig.params.iter().skip(sig.effect_params).all(|p| p.mode != PassMode::Moved || !top_slot_at(&p.ty, slot, &tp.name));
            let tys = sig.params.iter().skip(sig.effect_params).map(|p| &p.ty).chain(std::iter::once(sig.ret));
            // A union of the slot over the variable and the bare variable
            // (`-> T in ?s | T`) counts, so the call is judged (and refused:
            // the bare arm needs the element, `top_rep`) rather than
            // instantiated at the projection with both arms borrows.
            let top = tys.into_iter().all(|t| matches!(self.s.unalias(t).strip_quals(), Ty::Fn { .. }) || top_slot_at(t, slot, &tp.name) || slot_and_bare_arms(t, slot, &tp.name) || !slots_of(t).contains(slot));
            if top && lent && sig.params.iter().skip(sig.effect_params).any(|p| top_slot_at(&p.ty, slot, &tp.name)) {
                out.push((*ti, tp.name.clone(), slot.clone()));
            }
        }
        out
    }

    /// [rs-slot-root] How a call of `f` holds the top-level-slot variable
    /// `v` (slot `s`) bound to a projection, or why it is refused. `e_ty`
    /// is the call's type at the call (a writable result there makes `v`
    /// the position). A fn value over `v` is built at the call over the
    /// representation (`free_callbacks`; `h3(a, (p) -> p)`).
    pub fn top_rep(&self, f: &FnDecl, v: &str, s: &str, e_ty: &Ty) -> Result<TopRep, TopRefusal> {
        let sig = self.s.slotted.of_fn(f);
        let params: Vec<&Param> = sig.params.iter().skip(sig.effect_params).collect();
        let answers_slot = top_slot_at(sig.ret, s, v);
        // Writable: a `Mut` the signature writes over `v`, a fn type
        // writing through a bare `v`, or a result the caller writes.
        let writable = params.iter().any(|p| {
            let t = self.s.unalias(&p.ty);
            match t.strip_quals() {
                Ty::Fn { params: fps, .. } => fps.iter().enumerate().any(|(j, x)| super::rooted::is_bare_var(x, v) && super::decls::fn_ty_param_mode(t.strip_quals(), j) == PassMode::LentMut),
                _ => writes_var(&t, v),
            }
        }) || writes_var(sig.ret, v)
            || (answers_slot && salvo_core::ir::build::refs::has_ref(e_ty));
        // A bare `v` beside the slot: lent read-only it takes the borrow;
        // consumed, answered or held it needs the element.
        let mut bare = false;
        for p in &params {
            let t = self.s.unalias(&p.ty);
            if matches!(t.strip_quals(), Ty::Fn { .. }) || top_slot_at(&t, s, v) {
                continue;
            }
            if bare_at(&t, v) {
                if p.mode == PassMode::Moved {
                    return Err(TopRefusal::Element);
                }
                bare = true;
            } else if super::rooted::mentions(&t, v) {
                return Err(TopRefusal::Element);
            }
        }
        if !answers_slot && super::rooted::mentions(sig.ret, v) {
            return Err(TopRefusal::Element);
        }
        match (writable, bare) {
            (true, true) => Err(TopRefusal::Element),
            (true, false) => Ok(TopRep::Position),
            (false, _) => Ok(TopRep::Borrow),
        }
    }
}

impl Shared<'_> {
    /// [rs-root-bundle] The type arguments of a call of `f` where a
    /// variable under one of its handed struct's roots has no binding from
    /// the checker (`name_of(s: Swapping<It, T, U>(?i, ?e, ?u), x: T)`, whose
    /// result names no slot, so the call binds none): the struct's value
    /// holds the variable as the projection it was built over
    /// (`Swapping<…, Player in squad, …>`), so the call spells it so too,
    /// read off that argument's type. `None` when nothing changes.
    pub(crate) fn handed_reps(&self, f: &FnDecl, args: &[salvo_core::ir::Expr], type_args: &[Ty]) -> Option<Vec<Ty>> {
        let slots = self.slotted.handed.get(&f.id)?;
        let over = self.slotted.over.get(&f.id)?;
        let mut out = type_args.to_vec();
        let mut changed = false;
        for (_, ti) in over.iter().filter(|(s, _)| slots.contains(s)) {
            let Some(tp) = f.type_params.get(*ti) else { continue };
            if out.get(*ti).is_none_or(|t| t.is_proj() || t.is_unknown()) {
                continue;
            }
            let found = f.params.iter().zip(args).find_map(|(p, a)| {
                let (Ty::Named { name, args: pa, .. }, Ty::Named { name: an, args: aa, .. }) = (p.ty.strip_quals(), a.ty.strip_quals()) else { return None };
                if name != an || pa.len() != aa.len() || self.slotted.structs.get(name).is_none() {
                    return None;
                }
                let j = pa.iter().position(|x| matches!(x, Ty::Var(v) if *v == tp.name))?;
                aa[j].is_proj().then(|| aa[j].clone())
            });
            if let Some(rep) = found {
                out[*ti] = rep;
                changed = true;
            }
        }
        changed.then_some(out)
    }

    /// [rs-canbe-proj] The type arguments of a call
    /// of `callee` as this backend spells them: each whose variable sits
    /// right under one of the callee's slots is the projection the slot
    /// bound, from the binding's `held_roots` (`kind` its qualifier, `proj`
    /// by default). A slot bound arm by arm (a list of mixed values) gives
    /// the arms as bound. `own` is the calling fn's own slots: a root that
    /// is one of them over its own type variable is that variable's (nothing
    /// to show); a root in any other slot of the caller, or a binding of
    /// no root at all (a temporary's elements), shows as a projection with
    /// no root. `None` when no type argument changes.
    pub(crate) fn slot_reps(&self, callee: &DeclId, type_args: &[Ty], bindings: &[RootBinding], own: &[String]) -> Option<Vec<Ty>> {
        let slots = self.slotted.over.get(callee)?;
        let mut out = type_args.to_vec();
        let mut changed = false;
        for (slot, i) in slots {
            let Some(b) = bindings.iter().find(|b| b.slot[1..] == **slot) else { continue };
            let Some(arg) = out.get_mut(*i) else { continue };
            if let Some(rep) = slot_rep(b, arg, own) {
                *arg = rep;
                changed = true;
            }
        }
        changed.then_some(out)
    }
}

/// The Rust type argument for a variable right under the slot `b` binds,
/// given its type argument `arg` (see [`Shared::slot_reps`]); `None` when it
/// is `arg` itself.
fn slot_rep(b: &RootBinding, arg: &Ty, own: &[String]) -> Option<Ty> {
    if arg.is_proj() {
        return None;
    }
    if let Some(arms) = &b.arms {
        return Some(arms.clone());
    }
    let bound: &[Ty] = match &b.held_roots {
        Ty::Link(rs) => rs,
        _ => &[],
    };
    let roots: Vec<Ty> = bound.iter().filter(|r| !matches!(r, Ty::RootSlot(_))).cloned().collect();
    let rootless = roots.is_empty() && (b.kind.is_some() && bound.is_empty() || bound.iter().any(|r| matches!(r, Ty::RootSlot(s) if !own.contains(s))));
    if roots.is_empty() && !rootless {
        return None;
    }
    let links = if rootless { Vec::new() } else { vec![Ty::Link(roots)] };
    let name = b.kind.clone().unwrap_or_else(|| "proj".into());
    Some(arg.clone().qualify(vec![Qual { name, args: Vec::new(), links, effect: false }]))
}

#[cfg(test)]
mod tests {
    /// [rs-slot-root] A call hands each group one root, and shares a root
    /// between groups only when both read it.
    #[test]
    fn a_call_hands_each_group_one_root() {
        use super::{root_conflict, RootConflict};
        let r = |p: &str, m: bool| (p.to_string(), m);
        assert_eq!(root_conflict(&[]), None);
        assert_eq!(root_conflict(&[vec![r("squad", true)], vec![r("team", true)]]), None);
        assert_eq!(root_conflict(&[vec![r("squad", false)], vec![r("squad", false)]]), None);
        assert_eq!(root_conflict(&[vec![r("squad", true), r("squad", true)]]), None);
        assert_eq!(root_conflict(&[vec![r("squad", true), r("hurt", true)]]), Some(RootConflict::TwoRoots));
        assert_eq!(root_conflict(&[vec![r("squad", true)], vec![r("squad", false)]]), Some(RootConflict::Shared));
        assert_eq!(root_conflict(&[vec![], vec![r("squad", true)], vec![r("squad", true)]]), Some(RootConflict::Shared));
    }

    /// [rs-slot-root] Slots lying within one another are one group: a
    /// chain, a struct's root over its type arguments, a step over a rooted
    /// variable; the groups come in the order their first slot is written.
    #[test]
    fn slots_lying_within_one_another_are_one_group() {
        use salvo_core::ir::nodes::{Param, PassMode};
        use salvo_core::ir::sig::Sig;
        use salvo_core::types::{Qual, Ty};
        let slot = |s: &str| Ty::Link(vec![Ty::RootSlot(s.into())]);
        let proj = |links: Vec<Ty>, t: Ty| t.qualify(vec![Qual { name: "proj".into(), args: Vec::new(), links, effect: false }]);
        let var = |v: &str| Ty::Var(v.into());
        let rooted = |v: &str, s: &str| Ty::RootedVar { name: v.into(), slot: s.into() };
        let optional = Ty::optional;
        let step = |it: &str, e: Ty| Ty::Fn { params: vec![var(it).qualify(vec![Qual::plain("Mut", Vec::new())])], ret: Box::new(optional(e)), contract: None, effects: Vec::new() };
        let param = |n: &str, ty: Ty| Param { local: salvo_core::ir::nodes::Local(n.into()), ty, mode: PassMode::Lent, variadic: false, check: None, span: salvo_syntax::Span::default() };
        let is_step = |t: &Ty| super::super::bundle::is_step(t);
        // `two<I, J, T, U>(a: I(?i), b: J(?j), ?Next<I, T in ?e>, ?Next<J, U in ?g>)`.
        let ps = vec![
            param("a", rooted("I", "i")),
            param("b", rooted("J", "j")),
            param("next", step("I", proj(vec![slot("e")], var("T")))),
            param("next__1", step("J", proj(vec![slot("g")], var("U")))),
        ];
        let none = Ty::none();
        let sig = Sig { params: &ps, effect_params: 0, implicit_params: 2, ret: &none };
        let vars: Vec<String> = ["I", "J", "T", "U"].iter().map(|s| s.to_string()).collect();
        let gs = super::slot_groups(sig, &vars, &is_step);
        assert_eq!(gs.len(), 2, "{gs:?}");
        assert_eq!(gs[0].slots, ["i", "e"]);
        assert_eq!(gs[0].vars, ["I", "T"]);
        assert_eq!(gs[1].slots, ["j", "g"]);
        assert_eq!(gs[1].vars, ["J", "U"]);
        // A chain, `T in ?root & ?l`, and a struct root over its
        // arguments, `ListIter<T in ?root>(?l)`.
        let iter = Ty::Named { name: "ListIter".into(), roots: vec![slot("l")], args: vec![proj(vec![slot("root")], var("T"))] };
        let ret = optional(proj(vec![slot("l"), slot("root")], var("T")));
        let ps = vec![param("p", iter)];
        let sig = Sig { params: &ps, effect_params: 0, implicit_params: 0, ret: &ret };
        let gs = super::slot_groups(sig, &["T".to_string()], &is_step);
        assert_eq!(gs.len(), 1, "{gs:?}");
        assert_eq!(gs[0].slots, ["l", "root"]);
        assert_eq!(gs[0].vars, ["T"]);
        // Two list slots are two groups.
        let list = |s: &str, v: &str| Ty::named_plain("List", vec![proj(vec![slot(s)], var(v))]);
        let ps = vec![param("xs", list("a", "T")), param("ys", list("b", "U"))];
        let sig = Sig { params: &ps, effect_params: 0, implicit_params: 0, ret: &none };
        let gs = super::slot_groups(sig, &["T".to_string(), "U".to_string()], &is_step);
        assert_eq!(gs.iter().map(|g| g.vars.clone()).collect::<Vec<_>>(), [vec!["T".to_string()], vec!["U".to_string()]]);
    }

    /// [proj-root-slot] Reading the slots takes them out of the signatures
    /// this backend emits from, and answers them as they were: the signature
    /// facts (`ir::sig`) are read through what it answers, and a struct
    /// field's root slots are the same either side of it.
    #[test]
    fn reading_the_slots_answers_the_slotted_signatures() {
        use salvo_core::ir::sig::{self, Sig};
        use salvo_core::ir::Decl;
        let src = r#"
struct Pair<T, U>(a, b) {
    left: T in a
    right: U in b
}

fn pick<T>(a: T in ?r, b: T in ?r, first: Bool) -> T in ?r {
    return todo!()
}

fn main() -> None {
}
"#;
        let program = salvo_testkit::front::clean_program("rs", &[("main.sv", src)]);
        let symbols = salvo_core::Symbols::collect(&program);
        let resolution = salvo_core::resolve(&program);
        let checked = salvo_testkit::front::check_with("rs", &program, &resolution, &symbols);
        let (mut ir, errors) = salvo_core::ir::build_program(&program, &symbols, &resolution, &checked, None);
        assert!(errors.is_empty(), "{errors:?}");
        let field_slots = |ir: &salvo_core::ir::Program| -> Vec<(String, Vec<usize>)> {
            ir.modules
                .iter()
                .flat_map(|m| &m.decls)
                .filter_map(|d| match d {
                    Decl::Struct(s) => Some(s.fields.iter().map(|f| (format!("{}.{}", s.name, f.name), sig::field_root_slots(s, f))).collect::<Vec<_>>()),
                    _ => None,
                })
                .flatten()
                .collect()
        };
        let before = field_slots(&ir);
        assert!(before.iter().any(|(n, s)| n == "Pair.right" && *s == [1]), "{before:?}");
        assert!(before.iter().any(|(n, s)| n == "ListIter.items" && *s == [0]), "{before:?}");
        let slotted = super::read_slots(&mut ir, &|s| s.name.clone());
        assert_eq!(field_slots(&ir), before);
        let fns: Vec<&salvo_core::ir::FnDecl> = ir
            .modules
            .iter()
            .flat_map(|m| &m.decls)
            .filter_map(|d| match d {
                Decl::Fn(f) if f.name == "pick" || (f.name == "next" && f.params.get(f.effect_params).is_some_and(|p| p.ty.to_string().starts_with("Mut Mapping<"))) => Some(f),
                _ => None,
            })
            .collect();
        assert_eq!(fns.len(), 2);
        for f in fns {
            assert!(!sig::slot_over(Sig::of(f), "T"), "`{}`'s read types still hold its slot", f.name);
            // [rs-slot-root] `Mapping`'s `T` sits under its handed root `?e`
            // and `U` under `?u`, which its signature writes as the struct's.
            if f.name == "next" {
                assert_eq!(slotted.handed_vars(f), ["T".to_string(), "U".to_string()], "`next(Mapping)` lost its handed roots");
            } else {
                assert!(sig::slot_over(slotted.of_fn(f), "T"), "`{}`'s slotted signature lost its slot", f.name);
            }
        }
    }

    /// [proj-root-slot] [rs-canbe-proj] A variable under a slot is spelled as
    /// the projection the slot bound: in the roots it holds, of no root for
    /// a temporary's elements or a root in another of the caller's slots,
    /// as itself for one of the caller's own; arm by arm as bound; and
    /// spelling it twice changes nothing.
    #[test]
    fn a_slotted_variable_is_the_projection_its_slot_bound() {
        use salvo_core::ir::nodes::RootBinding;
        use salvo_core::types::{Qual, Ty};
        let place = |p: &str| Ty::ValueRef { path: p.into(), roots: Vec::new(), at: Vec::new() };
        let binding = |kind: Option<&str>, held: Vec<Ty>, arms: Option<Ty>| RootBinding {
            slot: "?r".into(),
            link: Ty::Link(held.clone()),
            args: vec![0],
            kind: kind.map(str::to_string),
            held_roots: Ty::Link(held),
            arms,
        };
        let player = Ty::named("Player");
        let proj = |kind: &str, links: Vec<Ty>| player.clone().qualify(vec![Qual { name: kind.into(), args: Vec::new(), links, effect: false }]);
        let rep = |b: &RootBinding, own: &[&str]| super::slot_rep(b, &player, &own.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        // In the roots it holds, under the binding's qualifier.
        let squad = rep(&binding(Some("ref"), vec![place("squad")], None), &[]).expect("a rooted binding");
        assert!(squad.same_with_links(&proj("ref", vec![Ty::Link(vec![place("squad")])])), "{squad}");
        assert!(super::slot_rep(&binding(Some("ref"), vec![place("squad")], None), &squad, &[]).is_none(), "spelled twice");
        // A temporary's elements: a projection of no root.
        let temp = rep(&binding(Some("proj"), Vec::new(), None), &[]).expect("a rootless binding");
        assert!(temp.same_with_links(&proj("proj", Vec::new())), "{temp}");
        // Owned arguments only: the variable is itself.
        assert!(rep(&binding(None, Vec::new(), None), &[]).is_none());
        // A root in one of the caller's own slots is its variable's; in
        // another of its slots, a projection of no root.
        let slotted = binding(None, vec![Ty::RootSlot("r".into())], None);
        assert!(rep(&slotted, &["r"]).is_none());
        let other = rep(&slotted, &[]).expect("a foreign slot");
        assert!(other.same_with_links(&proj("proj", Vec::new())), "{other}");
        // Bound arm by arm: the arms as bound, again the same.
        let arms = Ty::Union(vec![proj("proj", vec![Ty::Link(vec![place("xs")])]), Ty::named("Str")]);
        let mixed = binding(Some("proj"), vec![place("xs")], Some(arms.clone()));
        let once = rep(&mixed, &[]).expect("arms");
        assert!(once.same_with_links(&arms));
        assert!(super::slot_rep(&mixed, &once, &[]).is_none_or(|t| t.same_with_links(&arms)));
    }
}
