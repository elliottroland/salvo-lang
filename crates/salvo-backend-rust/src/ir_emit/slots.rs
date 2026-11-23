//! [proj-root-slot] [backend-core-layers] How the Rust backend reads the
//! root slots in the IR's types, until it renders one hidden root per slot
//! group (RUST_RENDERING.md §1, J3).
//!
//! The IR's types carry their slots (`proj(?r) T`, `It(?i)`, a struct root
//! `ListIter<T>(?l)`), and a type variable under a slot binds only the type
//! under it (`T = Mut Player` under `proj(?r) T`). This backend renders a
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

use salvo_core::ir::nodes::{Decl, FnDecl, Member, MemberRef, Param, Program, RootBinding};
use salvo_core::ir::sig::Sig;
use salvo_core::types::{Qual, Ty};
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
    /// (`proj(?r) T`, `salvo_core::types::slots_over_vars`), with the
    /// parameter's index.
    over: HashMap<DeclId, Vec<(String, usize)>>,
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

    /// The slots `f` writes right over one of its type variables.
    pub fn own_slots(&self, f: &DeclId) -> Vec<String> {
        self.over.get(f).map(|v| v.iter().map(|(s, _)| s.clone()).collect()).unwrap_or_default()
    }

    fn keep(&mut self, ir: &Program) {
        let fn_sig = |f: &FnDecl| Signature { params: f.params.clone(), effect_params: f.effect_params, implicit_params: f.implicit_params, ret: f.ret.clone() };
        let keep_fn = |this: &mut Self, fd: &FnDecl| {
            this.fns.insert(fd.id.clone(), fn_sig(fd));
            let tys: Vec<&Ty> = fd.params.iter().map(|p| &p.ty).chain(std::iter::once(&fd.ret)).collect();
            let found: Vec<(String, usize)> = salvo_core::types::slots_over_vars(&tys)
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
pub fn read_slots(ir: &mut Program) -> Slotted {
    let mut slotted = Slotted::default();
    slotted.keep(ir);
    for m in &mut ir.modules {
        for d in &mut m.decls {
            match d {
                Decl::Fn(fd) => {
                    let own = slotted.own_slots(&fd.id);
                    salvo_core::ir::walk::fn_tys(fd, &mut |t| *t = salvo_core::types::unslot(t, &own));
                }
                Decl::Impl(h) => {
                    for fd in h.members.iter_mut().chain(h.init.iter_mut()) {
                        let own = slotted.own_slots(&fd.id);
                        salvo_core::ir::walk::fn_tys(fd, &mut |t| *t = salvo_core::types::unslot(t, &own));
                    }
                }
                _ => {}
            }
            salvo_core::ir::walk::decl_tys_mut(d, &mut |t| *t = salvo_core::types::unslot(t, &[]));
        }
    }
    slotted
}

/// [rs-slot-root] A group of a signature's root slots: slots lying within
/// one another (a chain `proj(?a) proj(?b) T`, a struct's root over its
/// type arguments `S<proj(?b) T>(?a)`, a step over a rooted variable
/// `It(?i)` answering `Emitted proj(?e) T | Finished`) are one group, and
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
    match t {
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
    match t {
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
        match t {
            Ty::RootedVar { name, slot } => out.push((name.clone(), slot.clone())),
            Ty::Qualified { quals, base } => {
                quals.iter().flat_map(|q| q.args.iter()).for_each(|a| rooted_in(a, out));
                rooted_in(base, out);
            }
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

impl Shared<'_> {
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
        let finished = Ty::named("Finished");
        let step = |it: &str, e: Ty| Ty::Fn { params: vec![var(it)], ret: Box::new(Ty::Union(vec![e, finished.clone()])), contract: None, effects: Vec::new() };
        let param = |n: &str, ty: Ty| Param { local: salvo_core::ir::nodes::Local(n.into()), ty, mode: PassMode::Lent, variadic: false, check: None, span: salvo_syntax::Span::default() };
        let is_step = |t: &Ty| matches!(t, Ty::Fn { ret, .. } if matches!(ret.as_ref(), Ty::Union(a) if a.iter().any(|x| matches!(x, Ty::Named { name, .. } if name == "Finished"))));
        // `two<I, J, T, U>(a: I(?i), b: J(?j), ?Next<I, proj(?e) T>, ?Next<J, proj(?g) U>)`.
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
        // A chain, `proj(?l) proj(?root) T`, and a struct root over its
        // arguments, `ListIter<proj(?root) T>(?l)`.
        let iter = Ty::Named { name: "ListIter".into(), roots: vec![slot("l")], args: vec![proj(vec![slot("root")], var("T"))] };
        let ret = Ty::Union(vec![proj(vec![slot("l"), slot("root")], var("T")), finished.clone()]);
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
    left: proj(a) T
    right: proj(b) U
}

fn pick<T>(a: proj(?r) T, b: proj(?r) T, first: Bool) -> proj(?r) T {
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
        let slotted = super::read_slots(&mut ir);
        assert_eq!(field_slots(&ir), before);
        let fns: Vec<&salvo_core::ir::FnDecl> = ir
            .modules
            .iter()
            .flat_map(|m| &m.decls)
            .filter_map(|d| match d {
                Decl::Fn(f) if f.name == "pick" || (f.name == "filter" && f.params.get(f.effect_params).is_some_and(|p| p.ty.to_string().starts_with("List<"))) => Some(f),
                _ => None,
            })
            .collect();
        assert_eq!(fns.len(), 2);
        for f in fns {
            assert!(!sig::slot_over(Sig::of(f), "T"), "`{}`'s read types still hold its slot", f.name);
            assert!(sig::slot_over(slotted.of_fn(f), "T"), "`{}`'s slotted signature lost its slot", f.name);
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
