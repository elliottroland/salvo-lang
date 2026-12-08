//! [kt-free-union] A free union whose members are all classes is no class of
//! its own on Kotlin: its value is its member's own object, typed `Any`, and an
//! arm test is `is Member`. Members are named types a backend can tell apart at
//! run time, so the test proves which member a value is. A free union with a
//! member that has no class of its own in the IR (a one-arm named union, which
//! the IR types as its payload, `Int`) stays the positional `salvo.UnionN`:
//! `is` could not tell two such members from each other, nor from a payload.

use salvo_core::types::Ty;

use super::ModuleEmitter;
use crate::messages;

/// One member of a free union, as Kotlin tests and holds it.
#[derive(Clone)]
pub(super) struct FreeArm {
    /// The pattern of `is` and `as`: the member's class with its arguments starred.
    pub star: String,
    /// The member is a row's type variable: Kotlin knows it only as an `E` that may be null.
    pub open: bool,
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
    match ty.strip_quals() {
        Ty::Free { .. } => true,
        Ty::Inst { key, view, .. } => key.is_empty() && view.value_arms().len() >= 2,
        Ty::Union(arms) => matches!(arms.as_slice(), [Ty::Inst { key, .. }, n] | [n, Ty::Inst { key, .. }] if key.is_empty() && n.is_none_ty()),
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
        if let Ty::Union(arms) = t {
            let inner = arms.iter().find(|a| !a.is_none_ty())?;
            let mut f = self.free(inner)?;
            f.nullable = true;
            return Some(f);
        }
        let nullable = t.has_none_arm();
        let arms: Vec<Ty> = t.value_arms().into_iter().cloned().collect();
        let mut out = Vec::new();
        for a in &arms {
            out.push(self.free_member(a)?);
        }
        // Two arms `is` cannot tell apart (the checker refuses such a set, `free-union:erasure`) keep the wrapper.
        let mut stars: Vec<&str> = out.iter().filter(|a| !a.open).map(|a| a.star.as_str()).collect();
        stars.sort_unstable();
        if stars.windows(2).any(|w| w[0] == w[1]) {
            return None;
        }
        Some(FreeUnion { arms: out, nullable })
    }

    /// The member `a` as a class, or `None` when it has none the IR names.
    fn free_member(&mut self, a: &Ty) -> Option<FreeArm> {
        let a = a.strip_quals();
        match a {
            Ty::Inst { key, .. } if !key.is_empty() => self.sealed(a).map(|n| FreeArm { star: n.star_ty(), open: false }),
            Ty::Named { name, args, .. } if self.s.symbols.structs.contains_key(name.as_str()) => {
                let erased = self.s.erased.is_erased(salvo_core::typekey::plain(name));
                let n = if erased { 0 } else { args.iter().filter(|x| !matches!(x, Ty::FnName(_))).count() };
                let mut bare = a.clone();
                if let Ty::Named { args, .. } = &mut bare {
                    args.clear();
                }
                let path = self.ty(&bare);
                let star = if n == 0 { path } else { format!("{path}<{}>", vec!["*"; n].join(", ")) };
                Some(FreeArm { star, open: false })
            }
            // The members of a row a generic body grows are known per call: each is an object.
            Ty::Var(_) | Ty::RootedVar { .. } => Some(FreeArm { star: "Any".to_string(), open: true }),
            _ => None,
        }
    }

    /// [kt-free-union] A call of a generic fn that adds members to a row (`...E | Timeout`):
    /// its body treats every member of the row as an object, so the call must bind the row to
    /// members that are.
    pub(super) fn check_row_call(&mut self, target: &salvo_core::ir::FnRef, type_args: &[Ty]) {
        let salvo_core::ir::FnRef::Decl(id) = target else { return };
        let Some(decl) = self.ir_fn(id) else { return };
        fn rows(t: &Ty, out: &mut Vec<String>) {
            match t.strip_quals() {
                Ty::Inst { key, args, view } if key.is_empty() => {
                    out.extend(args.iter().filter_map(|a| if let Ty::Var(v) = a.strip_quals() { Some(v.clone()) } else { None }));
                    rows(view, out);
                }
                Ty::Inst { args, view, .. } => {
                    args.iter().for_each(|a| rows(a, out));
                    rows(view, out);
                }
                Ty::Named { args, .. } => args.iter().for_each(|a| rows(a, out)),
                Ty::Union(xs) | Ty::Tuple(xs) => xs.iter().for_each(|a| rows(a, out)),
                Ty::Array(e) => rows(e, out),
                Ty::Fn { params, ret, .. } => {
                    params.iter().for_each(|a| rows(a, out));
                    rows(ret, out);
                }
                _ => {}
            }
        }
        let mut open = Vec::new();
        for t in decl.params.iter().map(|p| &p.ty).chain(std::iter::once(&decl.ret)) {
            rows(t, &mut open);
        }
        if open.is_empty() {
            return;
        }
        let name = decl.name.clone();
        let bound: Vec<(String, Ty)> = decl.type_params.iter().map(|p| p.name.clone()).zip(type_args.iter().cloned()).filter(|(n, _)| open.contains(n)).collect();
        for (_, arg) in bound {
            let ok = match arg.strip_quals() {
                Ty::Never | Ty::Var(_) | Ty::RootedVar { .. } => true,
                Ty::Named { name, .. } => self.s.symbols.structs.contains_key(name.as_str()),
                t if is_free(t) => self.free(t).is_some(),
                Ty::Inst { key, .. } if !key.is_empty() => self.sealed(&arg).is_some(),
                _ => false,
            };
            if !ok {
                let msg = messages::kt_free_union_row(&name, &arg);
                self.error(msg);
            }
        }
    }

    /// What builds arm `arm` of the free union `ty` from its payload: nothing for a member that
    /// is its own object; `salvo.member` for a row's type variable, which Kotlin has as `E`.
    pub(super) fn free_ctor(&mut self, ty: &Ty, arm: usize) -> Option<String> {
        let f = self.free(ty)?;
        let open = f.arms.get(arm)?.open;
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
    pub(super) fn arm_value(&mut self, ty: &Ty, _arm: usize) -> &'static str {
        if self.free(ty).is_some() { "" } else { ".value" }
    }

    /// [kt-wire] The codec of a free union: the member's index in the arm order, then the member.
    pub(super) fn free_codec(&mut self, ty: &Ty) -> Option<String> {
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
            let c = self.codec(a);
            parts.push(format!("salvo.FreeArm({{ it is {} }}, {c})", m.star));
        }
        let c = format!("salvo.FreeCodec(listOf({}))", parts.join(", "));
        Some(if f.nullable { format!("salvo.OptCodec({c})") } else { c })
    }
}
