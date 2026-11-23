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
