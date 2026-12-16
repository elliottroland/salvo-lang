//! [kt-union-set] A structural union (`Int | Str`) is a `sealed interface` of its own on Kotlin,
//! as a free enum is on Rust: one class per arm, named by the arm's tag or its type's label
//! (`salvo_backend::set_names`), declared under `salvo.free`. Before any module is emitted the
//! IR's bare unions are respelled as instances of those interfaces, and each interface gets a
//! table beside the named unions', so the named-union code (`sealed`, `ctor`, `star`, `bridge`, the
//! codec) serves the sets without a case of its own. A named instance with the same arms is
//! what the arms are spelled as, unless its tags are not its payloads' own labels (`Result<AB,
//! C>`): then the set is, as the arms carry no tags.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use salvo_backend::set_names::{collect_instances, member_label, runtime_arms, set_labels, vars_in, vars_of};
use salvo_core::ir::unions::{IrArm, IrUnion, UnionTables};
use salvo_core::abi::{BoundaryCheck, Factories};
use salvo_core::ir::{walk, Decl, Program as IrProgram};
use salvo_core::types::Ty;

/// The package the sets' interfaces are declared in.
pub(super) const PACKAGE: &str = "salvo.free";

pub(super) struct Resolver {
    /// Named instances by their value arms (borrows off), where exactly one has them.
    named: HashMap<Vec<Ty>, (String, Vec<Ty>)>,
    tagged: HashSet<String>,
    /// The members (borrows off) of the free sets the checker wrote, which no structural union is.
    free_sets: HashSet<Vec<Ty>>,
    tables: UnionTables,
    /// The sets made, by their members, and by their key.
    by_members: RefCell<HashMap<Vec<Ty>, Option<String>>>,
    keys: RefCell<HashMap<String, Vec<Ty>>>,
    made: RefCell<Vec<IrUnion>>,
    /// The tables are in the IR: no set is made after.
    frozen: std::cell::Cell<bool>,
}

/// A member as the set holds it: the projection and the user's tag off, a `Mut` kept (Kotlin
/// holds a `Mut Str` as a builder, which no `Str` is).
fn held(t: &Ty) -> Ty {
    match t {
        Ty::Tagged { payload, .. } => held(payload),
        Ty::Qualified { quals, base } => {
            let kept: Vec<salvo_core::types::Qual> = quals.iter().filter(|q| q.name == "Mut").cloned().collect();
            let inner = held(base);
            if kept.is_empty() { inner } else { Ty::Qualified { quals: kept, base: Box::new(inner) } }
        }
        other => other.clone(),
    }
}

/// A member with its projection off, the tag kept: what two sets are told apart by.
fn member(t: &Ty) -> Ty {
    // A tag written as a `Tagged` and as a qualifier is one tag.
    match t.strip_top_proj() {
        Ty::Tagged { tag, payload } => Ty::Qualified { quals: vec![salvo_core::types::Qual { name: tag, args: Vec::new(), links: Vec::new(), effect: false }], base: payload },
        other => other,
    }
}

/// Whether the named instance of `key` is a sealed interface (the table's half of
/// `ModuleEmitter::is_sealed_decl`).
fn sealed_ok(ir: &UnionTables, key: &str) -> bool {
    !key.is_empty()
        && !salvo_core::typekey::plain(key).contains('.')
        && salvo_core::union_model::message_union_effect(key).is_none()
        && ir.unions.iter().filter(|u| u.key == key).all(|u| {
            !u.option
                && u.key != salvo_syntax::known::OPTION_TYPE
                && u.arms.len() >= 2
                && !u.decl_payloads.iter().any(salvo_core::literal::mentions_lit)
                && !u.arms.iter().any(|a| a.literal || salvo_core::literal::mentions_lit(&a.payload))
        })
}

impl Resolver {
    fn rec(&self, t: &Ty) -> Ty {
        self.canonical(t)
    }

    pub(super) fn canonical(&self, t: &Ty) -> Ty {
        match t {
            // An optional is a two-arm subset; any other subset (a boundary plan's checker type, which
            // may be recursive) is not unfolded.
            opt if matches!(opt, Ty::Subset { arms, .. } if arms.len() == 2) && opt.is_bare_option() => {
                salvo_core::ir::unions::map_optional(opt, |x| self.rec(x)).unwrap_or_else(|| opt.clone())
            }
            Ty::Subset { .. } | Ty::Free { .. } => t.clone(),
            Ty::Union(xs) => {
                let mut u = Ty::Union(xs.iter().map(|x| self.rec(x)).collect());
                // [lit-subset] A union of literals is held by its run-time arms: a base's literals are one.
                if salvo_core::literal::mentions_lit(&u) {
                    u = salvo_core::literal::collapse_ty(&u);
                }
                let arms: Vec<Ty> = u.value_arms().into_iter().map(member).collect();
                if arms.len() < 2 {
                    return u;
                }
                if let Some((key, args)) = self.named.get(&arms) {
                    // A free set the checker wrote (not a structural union) with these arms, beside a
                    // named instance whose tags are not its payloads' own, is the set.
                    if !(self.tagged.contains(key) && self.free_sets.contains(&arms)) {
                        return Ty::inst(key.clone(), args.clone(), u);
                    }
                }
                match self.set_of(&arms) {
                    Some(key) => Ty::inst(key, vars_of(&arms), u),
                    None => u,
                }
            }
            Ty::Inst { key, args, view } => {
                let view = match &*view.view_ty() {
                    Ty::Union(xs) => Ty::Union(xs.iter().map(|x| self.rec(x)).collect()),
                    other => self.rec(other),
                };
                Ty::inst(key.clone(), args.iter().map(|a| self.rec(a)).collect(), view)
            }
            Ty::Named { name, roots, args } => Ty::Named { name: name.clone(), roots: roots.clone(), args: args.iter().map(|a| self.rec(a)).collect() },
            Ty::Tuple(xs) => Ty::Tuple(xs.iter().map(|x| self.rec(x)).collect()),
            Ty::Array(e) => Ty::Array(Box::new(self.rec(e))),
            Ty::Tagged { tag, payload } => Ty::Tagged { tag: tag.clone(), payload: Box::new(self.rec(payload)) },
            Ty::Qualified { quals, base } => Ty::Qualified { quals: quals.clone(), base: Box::new(self.rec(base)) },
            Ty::Fn { params, ret, contract, effects } => Ty::Fn {
                params: params.iter().map(|x| self.rec(x)).collect(),
                ret: Box::new(self.rec(ret)),
                contract: contract.clone(),
                effects: effects.iter().map(|x| self.rec(x)).collect(),
            },
            other => other.clone(),
        }
    }

    /// The key of the set of `members`, made on first use; `None` where no interface can hold them.
    fn set_of(&self, members: &[Ty]) -> Option<String> {
        if let Some(k) = self.by_members.borrow().get(members) {
            return k.clone();
        }
        if self.frozen.get() {
            return None;
        }
        let key = self.make(members);
        self.by_members.borrow_mut().insert(members.to_vec(), key.clone());
        key
    }

    fn make(&self, members: &[Ty]) -> Option<String> {
        // A literal arm shares its base's class: not built here (a set of literals stays refused).
        // A type variable as a member has no class to test (the checker refuses an untagged one): no set,
        // which ends in the internal error rather than a guess.
        if members.iter().any(salvo_core::literal::mentions_lit) || members.iter().any(|m| matches!(m.strip_quals(), Ty::Unknown | Ty::FnName(_) | Ty::Never | Ty::Var(_) | Ty::RootedVar { .. })) {
            return None;
        }
        let (key, variants) = set_labels(members, &self.tables);
        if let Some(prev) = self.keys.borrow().get(&key) {
            // Two sets under one name (a case-insensitive file clash, or a truncated label): neither.
            if prev != members {
                return None;
            }
        }
        if self.keys.borrow().keys().any(|k| k.eq_ignore_ascii_case(&key) && *k != key) {
            return None;
        }
        self.keys.borrow_mut().insert(key.clone(), members.to_vec());
        let payloads: Vec<Ty> = members.iter().map(held).collect();
        let arms = members
            .iter()
            .zip(&variants)
            .zip(&payloads)
            .map(|((_, tag), p)| IrArm { tag: tag.clone(), payload: p.clone(), marked: false, unit: p.strip_quals().is_none_ty(), literal: false })
            .collect();
        self.made.borrow_mut().push(IrUnion {
            key: key.clone(),
            name: key.clone(),
            args: vars_of(members),
            arms,
            params: vars_in(members),
            decl_payloads: payloads,
            recursive: false,
            positional_only: false,
            borrowed: false,
            option: false,
            decl_borrowed: false,
        });
        Some(key)
    }
}

/// [kt-union-class] [lit-subset] A union that has a literal arm is held by its run-time arms (a base's
/// literals are one class, named by the base), so its table lists those: the declaration's own
/// arms stay in the IR where they are written.
fn normalize_literal_unions(ir: &mut IrProgram) {
    for u in &mut ir.unions.unions {
        if !(u.arms.iter().any(|a| a.literal) || u.decl_payloads.iter().any(salvo_core::literal::mentions_lit)) || u.option {
            continue;
        }
        let rt = runtime_arms(u, super::sealed::class_name);
        u.arms = rt.iter().map(|a| IrArm { tag: a.tag.clone(), payload: a.payload.clone(), marked: false, unit: a.payload.strip_quals().is_none_ty(), literal: false }).collect();
        u.decl_payloads = rt.into_iter().map(|a| a.decl_payload).collect();
    }
}

/// Whether `t` holds a checker union a boundary plan may keep unerased (a `Ty::Subset` other than an
/// optional, a `Ty::Free`), read structurally: reading its arms may unfold a recursive union without
/// end, so such a type is left as it is (its unions are the declaration's own, never a set).
fn holds_checker_union(t: &Ty) -> bool {
    match t {
        Ty::Subset { arms, .. } if arms.len() != 2 => true,
        Ty::Subset { ceiling, .. } => ceiling.args.iter().any(holds_checker_union),
        Ty::Free { .. } => true,
        Ty::Named { args, .. } | Ty::Inst { args, .. } | Ty::Union(args) | Ty::Tuple(args) => args.iter().any(holds_checker_union),
        Ty::Qualified { base, .. } | Ty::Array(base) => holds_checker_union(base),
        Ty::Tagged { payload, .. } => holds_checker_union(payload),
        Ty::Fn { params, ret, .. } => params.iter().any(holds_checker_union) || holds_checker_union(ret),
        _ => false,
    }
}

/// [platform-check] [platform-factory] The types a boundary plan names, respelled.
fn check_tys(c: &mut BoundaryCheck, f: &dyn Fn(&Ty) -> Ty) {
    use BoundaryCheck as C;
    match c {
        C::Qualifies { ty, inner, .. } => {
            *ty = f(ty);
            if let Some(i) = inner {
                check_tys(i, f);
            }
        }
        C::Elems(i) | C::Nullable(i) => check_tys(i, f),
        C::Entries(k, v) => {
            for i in [k, v].into_iter().flatten() {
                check_tys(i, f);
            }
        }
        C::Union { ty, arms, .. } => {
            *ty = f(ty);
            for (_, t, i) in arms {
                *t = f(t);
                check_tys(i, f);
            }
        }
        C::Struct { fields, .. } => fields.iter_mut().for_each(|(_, i)| check_tys(i, f)),
        C::Tuple { elems, .. } => elems.iter_mut().for_each(|(_, i)| check_tys(i, f)),
        C::Wire { ty, .. } => *ty = f(ty),
        C::OneOf(_) => {}
    }
}

fn factory_tys(x: &mut Factories, f: &dyn Fn(&Ty) -> Ty) {
    x.union = f(&x.union);
    for a in &mut x.arms {
        a.param = f(&a.param);
        if let Some(c) = &mut a.check {
            check_tys(c, f);
        }
    }
}

/// The boundary plans and factories of `d`, which the IR's type walk does not reach, respelled.
fn boundary_tys(d: &mut Decl, f: &dyn Fn(&Ty) -> Ty) {
    let params = |ps: &mut Vec<salvo_core::ir::Param>| ps.iter_mut().filter_map(|p| p.check.as_mut()).for_each(|c| check_tys(c, f));
    match d {
        Decl::Union(u) => {
            if let Some(x) = &mut u.factories {
                factory_tys(x, f);
            }
        }
        Decl::Interface(i) => {
            for m in &mut i.members {
                params(&mut m.params);
                if let Some(c) = &mut m.result_check {
                    check_tys(c, f);
                }
                m.factories.iter_mut().for_each(|x| factory_tys(x, f));
            }
        }
        Decl::Fn(g) => fn_boundary(g, f),
        Decl::Impl(h) => h.members.iter_mut().for_each(|g| fn_boundary(g, f)),
        _ => {}
    }
}

fn fn_boundary(g: &mut salvo_core::ir::FnDecl, f: &dyn Fn(&Ty) -> Ty) {
    g.params.iter_mut().filter_map(|p| p.check.as_mut()).for_each(|c| check_tys(c, f));
    if let Some(c) = &mut g.result_check {
        check_tys(c, f);
    }
    if let Some(x) = &mut g.factories {
        factory_tys(x, f);
    }
}

/// Respells every bare union of `ir` as its set's instance (or the named instance it is), and
/// adds the sets' tables. The keys of the sets made.
pub(super) fn respell(ir: &mut IrProgram) -> (HashSet<String>, Resolver) {
    normalize_literal_unions(ir);
    let mut seen: HashMap<Vec<Ty>, Option<(String, Vec<Ty>)>> = HashMap::new();
    {
        let mut note = |t: &Ty| collect_instances(t, &mut seen);
        for m in &mut ir.modules {
            for d in &mut m.decls {
                walk::decl_tys_mut(d, &mut |t| note(t));
            }
        }
        for u in &ir.unions.unions {
            u.args.iter().chain(u.arms.iter().map(|a| &a.payload)).chain(&u.decl_payloads).for_each(&mut note);
        }
    }
    let tables = ir.unions.clone();
    let tagged: HashSet<String> = tables
        .unions
        .iter()
        .filter(|u| u.arms.iter().any(|a| !a.literal && a.payload.arm_tag() != Some(a.tag.as_str()) && member_label(&a.payload).0 != a.tag))
        .map(|u| u.key.clone())
        .collect();
    let mut named: HashMap<Vec<Ty>, Option<(String, Vec<Ty>)>> = HashMap::new();
    for (arms, v) in seen {
        let Some((key, args)) = v else {
            named.insert(arms.iter().map(member).collect(), None);
            continue;
        };
        if !sealed_ok(&tables, &key) {
            continue;
        }
        let arms: Vec<Ty> = arms.iter().map(member).collect();
        // Two instances sharing arms are neither's.
        match named.get(&arms) {
            Some(_) => named.insert(arms, None),
            None => named.insert(arms, Some((key, args))),
        };
    }
    let named: HashMap<Vec<Ty>, (String, Vec<Ty>)> = named.into_iter().filter_map(|(k, v)| v.map(|v| (k, v))).collect();
    let free_sets: HashSet<Vec<Ty>> = tables.free.iter().filter(|f| !f.structural).map(|f| f.members.iter().map(member).collect()).collect();
    let pass = Resolver { named, tagged, free_sets, tables, by_members: RefCell::new(HashMap::new()), keys: RefCell::new(HashMap::new()), made: RefCell::new(Vec::new()), frozen: std::cell::Cell::new(false) };
    for m in &mut ir.modules {
        for d in &mut m.decls {
            walk::decl_tys_mut(d, &mut |t| *t = pass.rec(t));
            boundary_tys(d, &|t| if holds_checker_union(t) { t.clone() } else { pass.rec(t) });
        }
    }
    for u in &mut ir.unions.unions {
        u.args.iter_mut().for_each(|t| *t = pass.rec(t));
        u.arms.iter_mut().for_each(|a| a.payload = pass.rec(&a.payload));
        u.decl_payloads.iter_mut().for_each(|t| *t = pass.rec(t));
    }
    for f in &mut ir.unions.free {
        f.members.iter_mut().for_each(|t| *t = pass.rec(t));
    }
    let made = pass.made.take();
    let keys: HashSet<String> = made.iter().map(|u| u.key.clone()).collect();
    ir.unions.unions.extend(made);
    pass.frozen.set(true);
    (keys, pass)
}
