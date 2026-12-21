//! [kt-free-union] A free union is no class of its own on Kotlin: its value is
//! its member's own object, typed `Any`, and an arm test is `is Member`. Members
//! are named types a backend can tell apart at run time, so the test proves which
//! member a value is. A member that is a union of one arm is its payload at run
//! time, so it is boxed in a class of its declaration (`__Member_Count_`), which
//! the IR names in the free instance's arguments. A member with no class is
//! refused, `kt-free-union:member`: a free union is never a set's sealed
//! interface ([kt-union-set]).

use salvo_core::types::{Ty, UnionForm};

use std::collections::HashMap;

use super::ModuleEmitter;
use crate::messages;

/// A generic callee whose rows [`ModuleEmitter::check_row_call`] checks at a call.
#[derive(Clone, PartialEq, Eq, Hash)]
pub(super) enum RowCallee {
    Fn(salvo_core::ir::DeclId),
    /// An effect's member, by its interface and index.
    Member(salvo_core::ir::DeclId, usize),
}

/// The row variables `t` grows: each type variable that is a member of a free union in it.
fn grown_rows(t: &Ty, out: &mut Vec<String>) {
    match &*t.strip_quals().flat_view() {
        Ty::Inst { key, args, view } if key.is_empty() => {
            out.extend(args.iter().filter_map(|a| if let Ty::Var(v) = a.strip_quals() { Some(v.clone()) } else { None }));
            view.parts().iter().for_each(|a| grown_rows(a, out));
        }
        Ty::Inst { key, view, .. } if key == salvo_core::types::ANON_SET_KEY => view.parts().iter().for_each(|a| grown_rows(a, out)),
        Ty::Inst { args, view, .. } => {
            args.iter().for_each(|a| grown_rows(a, out));
            view.parts().iter().for_each(|a| grown_rows(a, out));
        }
        Ty::Named { args, .. } => args.iter().for_each(|a| grown_rows(a, out)),
        Ty::Tuple(xs) => xs.iter().for_each(|a| grown_rows(a, out)),
        Ty::Array(e) => grown_rows(e, out),
        Ty::Fn { params, ret, .. } => {
            params.iter().for_each(|a| grown_rows(a, out));
            grown_rows(ret, out);
        }
        _ => {}
    }
}

/// The type variables a type argument binds a row's members to: the argument itself, or the
/// members of the free union it is.
fn member_vars(t: &Ty) -> Vec<String> {
    let t = t.strip_quals();
    match t {
        Ty::Var(v) => vec![v.clone()],
        Ty::Free { .. } => member_vars(&salvo_core::ir::build::erase(t)),
        _ if is_free(t) => t.value_arms().into_iter().flat_map(member_vars).collect(),
        _ => Vec::new(),
    }
}

/// Whether the instance argument `m` is the view arm `a`: equal, or a one-arm member whose payload
/// is the arm (which `erase` tags with the member's key where two members clash).
fn same_member(m: &Ty, a: &Ty) -> bool {
    m == a || matches!(m, Ty::Inst { key, view, .. } if !key.is_empty() && view.union_arms().is_none() && view.view_ty().strip_quals() == a.strip_quals())
}

/// One member of a free union, as Kotlin tests and holds it.
#[derive(Clone)]
pub(super) struct FreeArm {
    /// The pattern of `is` and `as`: the member's class with its arguments starred.
    pub star: String,
    /// The member is a row's type variable: Kotlin knows it only as an `E` that may be null.
    pub open: bool,
    /// The member is a one-arm named union, which the IR types as its payload: the class that
    /// boxes the payload, so `is` tells it from another member of the same payload type.
    pub boxed: Option<String>,
}

/// A free union type as the IR names it (`Ty::Inst` with no declaration key).
#[derive(Clone)]
pub(super) struct FreeUnion {
    pub arms: Vec<FreeArm>,
    /// The type is the union or `None` (`Any?`).
    pub nullable: bool,
}

/// Whether `ty` is the IR's name of a free union, before any member is looked at.
pub(super) fn is_free(ty: &Ty) -> bool {
    match &*ty.strip_quals().flat_view() {
        Ty::Free { .. } => true,
        Ty::Inst { key, view, .. } if key == salvo_core::types::ANON_SET_KEY => matches!(view.parts(), [Ty::Inst { key, .. }, n] | [n, Ty::Inst { key, .. }] if key.is_empty() && n.is_none_ty()),
        Ty::Inst { key, view, .. } => (key.is_empty() || salvo_core::union_model::message_union_effect(key).is_some()) && view.value_arms().len() >= 2,
        _ => false,
    }
}

impl<'a, 'p> ModuleEmitter<'a, 'p> {
    /// The free union `ty` is, if it is one: its arms are its view's, in order.
    pub(super) fn free(&mut self, ty: &Ty) -> Option<FreeUnion> {
        if !is_free(ty) {
            return None;
        }
        let t = ty.strip_quals();
        if let Ty::Free { .. } = t {
            return self.free(&salvo_core::ir::build::erase(t));
        }
        if let UnionForm::Arms(arms) = t.flat_union_form() {
            let inner = arms.iter().find(|a| !a.is_none_ty())?;
            let mut f = self.free(inner)?;
            f.nullable = true;
            return Some(f);
        }
        let nullable = t.has_none_arm();
        let arms: Vec<Ty> = t.value_arms().into_iter().cloned().collect();
        // The instance's arguments are its members, in the view's order: a member that is a union of
        // one arm is its payload in the view, and its argument names its declaration.
        // Paired only where every argument is its arm (an `Inst`'s equality is its view's), so a box
        // never lands on another member's arm.
        let members: &[Ty] = match t {
            Ty::Inst { args, .. } if args.len() == arms.len() && args.iter().zip(&arms).all(|(m, a)| same_member(m, a)) => args,
            _ => &[],
        };
        let mut out = Vec::new();
        for (i, a) in arms.iter().enumerate() {
            let one_arm = match members.get(i).map(Ty::strip_quals) {
                Some(Ty::Inst { key, view, .. }) if !key.is_empty() && view.union_arms().is_none() && salvo_core::union_model::message_union_effect(key).is_none() => Some(key.clone()),
                _ => None,
            };
            match one_arm {
                // [kt-free-union] A union of one arm is its payload and has no class: as a
                // member it is the box of its declaration, so `is` tells it from any other.
                Some(key) => {
                    let cls = self.member_box(&key);
                    out.push(FreeArm { star: cls.clone(), open: false, boxed: Some(cls) });
                }
                None => out.push(self.free_member(a)?),
            }
        }
        // Two arms `is` cannot tell apart (the checker refuses such a set, `free-union:erasure`) are refused, `kt-free-union:member`.
        let mut stars: Vec<&str> = out.iter().filter(|a| !a.open).map(|a| a.star.as_str()).collect();
        stars.sort_unstable();
        if stars.windows(2).any(|w| w[0] == w[1]) {
            return None;
        }
        Some(FreeUnion { arms: out, nullable })
    }

    /// Whether widening the free union `from` into the free union `to` keeps every value as it is:
    /// each source member lands in a target member of the same class, with no payload rebuilt.
    /// Otherwise a member is wrapped (a named union that has the source member as an arm) and the
    /// value must be rebuilt.
    pub(super) fn free_same_objects(
        &mut self,
        from: &Ty,
        to: &Ty,
        arms: Option<&[Option<usize>]>,
        inner: Option<&[Option<Box<salvo_core::union_convert::Rebuild>>]>,
    ) -> bool {
        let (Some(f), Some(t)) = (self.free(from), self.free(to)) else { return false };
        if inner.is_some_and(|v| v.iter().flatten().any(|r| !self.noop_rebuild(r))) {
            return false;
        }
        match arms.filter(|m| m.len() == f.arms.len()) {
            Some(m) => m.iter().zip(&f.arms).all(|(j, a)| j.and_then(|j| t.arms.get(j)).is_some_and(|b| b.star == a.star)),
            None => f.arms.iter().all(|a| t.arms.iter().any(|b| b.star == a.star)),
        }
    }

    /// [kt-message-union] The marker interface of the message union keyed `key`, nested in the
    /// effect's interface beside its structs, which implement it.
    pub(super) fn message_marker(&mut self, key: &str) -> Option<String> {
        let effect = salvo_core::union_model::message_union_effect(key)?;
        let name = self.message_marker_name(effect)?;
        Some(format!("{}.{name}", self.type_path(effect)))
    }

    /// The marker's own name: `Message`, unless a struct of the effect is named so.
    pub(super) fn message_marker_name(&self, effect: &str) -> Option<String> {
        let arms = self.s.symbols.message_arms.get(effect)?;
        let taken = |n: &str| arms.iter().any(|a| salvo_core::typekey::plain(a).rsplit('.').next() == Some(n));
        let mut name = "Message".to_string();
        while taken(&name) {
            name.push('_');
        }
        Some(name)
    }

    /// The member `a` as a class, or `None` when it has none the IR names.
    fn free_member(&mut self, a: &Ty) -> Option<FreeArm> {
        let a = a.strip_quals();
        match a {
            // [kt-message-union] A message set is tested by the marker its structs implement.
            Ty::Inst { key, .. } if salvo_core::union_model::message_union_effect(key).is_some() => {
                let star = self.message_marker(key)?;
                Some(FreeArm { star, open: false, boxed: None })
            }
            Ty::Inst { key, .. } if !key.is_empty() && key != salvo_core::types::ANON_SET_KEY => self.sealed(a).map(|n| FreeArm { star: n.star_ty(), open: false, boxed: None }),
            Ty::Named { name, args, .. } if self.s.symbols.structs.contains_key(name.as_str()) => {
                let erased = self.s.erased.is_erased(salvo_core::typekey::plain(name));
                let n = if erased { 0 } else { args.iter().filter(|x| !matches!(x, Ty::FnName(_))).count() };
                let mut bare = a.clone();
                if let Ty::Named { args, .. } = &mut bare {
                    args.clear();
                }
                let path = self.ty(&bare);
                let star = if n == 0 { path } else { format!("{path}<{}>", vec!["*"; n].join(", ")) };
                Some(FreeArm { star, open: false, boxed: None })
            }
            // The members of a row a generic body grows are known per call: each is an object.
            Ty::Var(_) | Ty::RootedVar { .. } => Some(FreeArm { star: "Any".to_string(), open: true, boxed: None }),
            _ => None,
        }
    }

    /// [kt-free-union] A call of a generic fn that adds members to a row (`...E | Timeout`), or
    /// that hands its row to one that does: the grown row treats every member as an object, so
    /// the call must bind the row to members that are.
    pub(super) fn check_row_call(&mut self, callee: RowCallee, type_args: &[Ty]) {
        if self.s.row_growth.is_none() {
            let g = self.row_growth();
            self.s.row_growth = Some(g);
        }
        let Some((name, open)) = self.s.row_growth.as_ref().and_then(|g| g.get(&callee)).cloned() else { return };
        let params: Vec<String> = match &callee {
            RowCallee::Fn(id) => self.ir_fn(id).map(|d| d.type_params.iter().map(|p| p.name.clone()).collect()).unwrap_or_default(),
            RowCallee::Member(i, k) => self.ir_interface(i).and_then(|i| i.members.get(*k)).map(|m| m.type_params.iter().map(|p| p.name.clone()).collect()).unwrap_or_default(),
        };
        for (_, arg) in params.into_iter().zip(type_args.iter().cloned()).filter(|(n, _)| open.contains(n)) {
            let ok = match arg.strip_quals() {
                // A type variable of the calling generic body: the analysis made that body grow it,
                // so its own callers are checked.
                Ty::Never | Ty::Var(_) | Ty::RootedVar { .. } => true,
                Ty::Named { name, .. } => self.s.symbols.structs.contains_key(name.as_str()),
                t if is_free(t) => self.free(t).is_some(),
                Ty::Inst { key, .. } if !key.is_empty() && key != salvo_core::types::ANON_SET_KEY => self.sealed(&arg).is_some(),
                _ => false,
            };
            if !ok {
                let msg = messages::kt_free_union_row(&name, &arg);
                self.error(msg);
            }
        }
    }

    fn ir_interface(&self, id: &salvo_core::ir::DeclId) -> Option<&'p salvo_core::ir::InterfaceDecl> {
        self.s.ir.modules.iter().flat_map(|m| &m.decls).find_map(|d| match d {
            salvo_core::ir::Decl::Interface(i) if i.id == *id => Some(i),
            _ => None,
        })
    }

    /// Per generic callee: the row variables it grows, by name, with the callee's name. A row is
    /// grown by the signature (`...E | Timeout` in a parameter or the result) or by a call in the
    /// body that binds a grown row of its callee to it (`g(r)` with `E` bound to the caller's `E`,
    /// or to a free union with it as a member), to a fixed point. An effect member grows what its
    /// signature grows and what any handler's member of that name grows.
    fn row_growth(&self) -> HashMap<RowCallee, (String, Vec<String>)> {
        use salvo_core::ir::{walk, Decl, ExprKind, FnDecl};
        let mut growth: HashMap<RowCallee, (String, Vec<String>)> = HashMap::new();
        let mut seed = |key: RowCallee, name: &str, tys: Vec<&Ty>| {
            let mut open = Vec::new();
            for t in tys {
                grown_rows(t, &mut open);
            }
            growth.insert(key, (name.to_string(), open));
        };
        // Each body with the callees it grows for, each with its type parameters' names: a handler's
        // member may name its type variables otherwise than its effect does, so a grown variable is
        // carried over by position.
        let mut bodies: Vec<(Vec<(RowCallee, Vec<String>)>, &'p FnDecl)> = Vec::new();
        for d in self.s.ir.modules.iter().flat_map(|m| &m.decls) {
            match d {
                Decl::Fn(f) if !f.type_params.is_empty() => {
                    seed(RowCallee::Fn(f.id), &f.name, f.params.iter().map(|p| &p.ty).chain(std::iter::once(&f.ret)).collect());
                    bodies.push((vec![(RowCallee::Fn(f.id), f.type_params.iter().map(|p| p.name.clone()).collect())], f));
                }
                Decl::Interface(i) => {
                    for (k, m) in i.members.iter().enumerate().filter(|(_, m)| !m.type_params.is_empty()) {
                        seed(RowCallee::Member(i.id, k), &m.name, m.params.iter().map(|p| &p.ty).chain(std::iter::once(&m.ret)).collect());
                    }
                }
                _ => {}
            }
        }
        if growth.values().all(|(_, open)| open.is_empty()) {
            return HashMap::new();
        }
        for d in self.s.ir.modules.iter().flat_map(|m| &m.decls) {
            let Decl::Impl(h) = d else { continue };
            let faces: Vec<&salvo_core::ir::InterfaceDecl> = h
                .faces
                .iter()
                .filter_map(|f| match f.strip_quals() {
                    Ty::Named { name, .. } => self.interface_by_key(name),
                    _ => None,
                })
                .collect();
            for m in h.members.iter().filter(|m| !m.type_params.is_empty()) {
                // Every face member it may implement: an overload over-approximates, which can only refuse more.
                let owners: Vec<(RowCallee, Vec<String>)> = faces
                    .iter()
                    .flat_map(|i| {
                        i.members
                            .iter()
                            .enumerate()
                            .filter(|(_, fm)| salvo_core::handler_method_serves(&m.name, &i.name, &fm.name) || fm.emitted_name == m.name)
                            .map(|(k, fm)| (RowCallee::Member(i.id, k), fm.type_params.iter().map(|p| p.name.clone()).collect()))
                    })
                    .collect();
                if !owners.is_empty() {
                    bodies.push((owners, m));
                }
            }
        }
        // The calls each body makes with a type argument naming one of its own type variables.
        let mut edges: Vec<(Vec<(RowCallee, Vec<String>)>, Vec<String>, RowCallee, Vec<Ty>)> = Vec::new();
        for (owners, f) in &bodies {
            let own: Vec<String> = f.type_params.iter().map(|p| p.name.clone()).collect();
            let mut body = (*f).clone();
            walk::fn_exprs_mut(&mut body, &mut |e| {
                let (callee, type_args) = match &e.kind {
                    ExprKind::Call { target: salvo_core::ir::FnRef::Decl(id), type_args, .. } => (RowCallee::Fn(*id), type_args),
                    ExprKind::MemberCall { member, type_args, .. } => (RowCallee::Member(member.interface, member.index), type_args),
                    _ => return,
                };
                if type_args.iter().any(|t| member_vars(t).iter().any(|v| own.contains(v))) {
                    edges.push((owners.clone(), own.clone(), callee, type_args.clone()));
                }
            });
        }
        let params = |c: &RowCallee| -> Vec<String> {
            match c {
                RowCallee::Fn(id) => self.ir_fn(id).map(|d| d.type_params.iter().map(|p| p.name.clone()).collect()).unwrap_or_default(),
                RowCallee::Member(i, k) => self.ir_interface(i).and_then(|i| i.members.get(*k)).map(|m| m.type_params.iter().map(|p| p.name.clone()).collect()).unwrap_or_default(),
            }
        };
        loop {
            let mut changed = false;
            for (owners, own, callee, type_args) in &edges {
                let Some((_, open)) = growth.get(callee) else { continue };
                let mut grown: Vec<String> = Vec::new();
                for (p, t) in params(callee).iter().zip(type_args) {
                    if open.contains(p) {
                        grown.extend(member_vars(t).into_iter().filter(|v| own.contains(v)));
                    }
                }
                for (o, names) in owners {
                    let Some((_, mine)) = growth.get_mut(o) else { continue };
                    for v in &grown {
                        // The owner's name for the body's variable `v`, by its position.
                        let Some(v) = own.iter().position(|n| n == v).and_then(|i| names.get(i)) else { continue };
                        if !mine.contains(v) {
                            mine.push(v.clone());
                            changed = true;
                        }
                    }
                }
            }
            if !changed {
                break;
            }
        }
        growth.retain(|_, (_, open)| !open.is_empty());
        growth
    }

    /// What builds arm `arm` of the free union `ty` from its payload: nothing for a member that
    /// is its own object; `salvo.member` for a row's type variable, which Kotlin has as `E`.
    pub(super) fn free_ctor(&mut self, ty: &Ty, arm: usize) -> Option<String> {
        let f = self.free(ty)?;
        let a = f.arms.get(arm)?;
        if let Some(cls) = &a.boxed {
            return Some(cls.clone());
        }
        let open = a.open;
        if open {
            self.s.free_files.entry("unions/Member.kt".to_string()).or_insert_with(|| include_str!("../../runtime/member.kt").to_string());
        }
        Some(if open { "salvo.member".to_string() } else { String::new() })
    }

    /// The pattern that tests arm `arm` of the free union `ty`: refused for a row's type variable.
    pub(super) fn free_star(&mut self, ty: &Ty, arm: usize) -> Option<String> {
        let a = self.free(ty)?.arms.get(arm)?.clone();
        if a.open {
            self.error(messages::kt_free_union_open("a test or a read of an arm"));
        }
        Some(a.star)
    }

    /// The suffix that reads arm `arm`'s payload off the value, already tested as `arm_star`:
    /// a free union's member is the payload itself.
    pub(super) fn arm_value(&mut self, ty: &Ty, arm: usize) -> &'static str {
        match self.free(ty) {
            Some(f) if f.arms.get(arm).is_some_and(|a| a.boxed.is_some()) => ".value",
            Some(_) => "",
            None => ".value",
        }
    }

    /// The class boxing the payload of the one-arm union `key`, declared in its module and shipped with the program.
    fn member_box(&mut self, key: &str) -> String {
        let plain = salvo_core::typekey::plain(key).replace('.', "_");
        let pkg = match self.s.symbols.key_modules.get(key) {
            Some(m) => crate::emit::kotlin_package(m),
            None => "salvo".to_string(),
        };
        let cls = format!("__Member_{plain}_");
        // Named by the class's qualified name, which no two declarations share.
        self.s.free_files.entry(format!("unions/{pkg}.{cls}.kt")).or_insert_with(|| {
            format!("// Generated by the Salvo compiler: `{plain}` as a member of a free union [kt-free-union].\npackage {pkg}\n\ndata class {cls}(val value: Any?)\n")
        });
        format!("{pkg}.{cls}")
    }

    /// [kt-wire] The codec of a free union: the member's qualified name, then the member.
    pub(super) fn free_codec(&mut self, ty: &Ty, allow: Option<Vec<String>>) -> Option<String> {
        let f = self.free(ty)?;
        if f.arms.iter().any(|a| a.open) {
            self.error(messages::kt_free_union_open("the wire codec of a free union"));
        }
        let t = ty.strip_quals();
        let view = match t {
            Ty::Free { .. } => salvo_core::ir::build::erase(t),
            other => other.clone(),
        };
        let arms: Vec<Ty> = view.value_arms().into_iter().cloned().collect();
        self.s.free_files.entry("unions/FreeCodec.kt".to_string()).or_insert_with(|| include_str!("../../runtime/freecodec.kt").to_string());
        let mut parts = Vec::new();
        for (a, m) in arms.iter().zip(&f.arms) {
            let mut c = self.codec(a);
            if let Some(cls) = &m.boxed {
                self.s.free_files.entry("unions/BoxCodec.kt".to_string()).or_insert_with(|| include_str!("../../runtime/boxcodec.kt").to_string());
                c = format!("salvo.BoxCodec({c}, {{ {cls}(it) }}, {{ (it as {cls}).value }})");
            }
            parts.push(format!("salvo.FreeArm({:?}, {{ it is {} }}, {c})", self.wire_name(a), m.star));
        }
        let allowed = allow.map(|a| format!(", setOf({})", a.iter().map(|n| format!("{n:?}")).collect::<Vec<_>>().join(", "))).unwrap_or_default();
        let c = format!("salvo.FreeCodec(listOf({}){allowed})", parts.join(", "));
        Some(if f.nullable { format!("salvo.OptCodec({c})") } else { c })
    }
}
