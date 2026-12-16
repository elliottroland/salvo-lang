//! The names a backend gives the set of a structural union's members and its variants, shared so
//! every backend that spells a set as a type of its own (Rust's enum, Kotlin's sealed interface)
//! names it alike.

use salvo_core::ir::unions::{IrUnion, UnionTables};
use std::collections::HashMap;

use salvo_core::types::Ty;

/// The name a qualified member's variant takes: its first qualifier, where every qualifier is a
/// plain user one (no borrow, no `Mut`, no arguments or links).
pub fn tag_name(quals: &[salvo_core::types::Qual]) -> Option<&str> {
    let plain = |q: &salvo_core::types::Qual| q.args.is_empty() && q.links.is_empty() && !q.effect && !matches!(q.name.as_str(), "Mut" | "Linear" | "linear" | "once" | "lent") && !salvo_core::types::is_proj_name(&q.name);
    if quals.is_empty() || !quals.iter().all(plain) {
        return None;
    }
    Some(salvo_core::typekey::plain(&quals[0].name))
}

/// The type variables `ts` name, in order of first appearance.
pub fn vars_in(ts: &[Ty]) -> Vec<String> {
    fn walk(t: &Ty, out: &mut Vec<String>) {
        match &*t.flat_view() {
            Ty::Var(v) => {
                if !out.contains(v) {
                    out.push(v.clone());
                }
            }
            Ty::Named { args, .. } => args.iter().for_each(|a| walk(a, out)),
            Ty::Inst { args, .. } => args.iter().for_each(|a| walk(a, out)),
            Ty::Tuple(xs) => xs.iter().for_each(|a| walk(a, out)),
            t if t.union_arms().is_some() => t.union_arms().unwrap_or_default().iter().for_each(|a| walk(a, out)),
            Ty::Qualified { base, .. } => walk(base, out),
            Ty::Tagged { payload, .. } => walk(payload, out),
            Ty::Array(e) => walk(e, out),
            _ => {}
        }
    }
    let mut out = Vec::new();
    ts.iter().for_each(|t| walk(t, &mut out));
    out
}

/// The type variables `ts` name, as the arguments of a free enum generic over them.
pub fn vars_of(ts: &[Ty]) -> Vec<Ty> {
    vars_in(ts).into_iter().map(Ty::Var).collect()
}

/// The identifier a member contributes to a name, and whether it is the member's own name
/// (nothing mangled, no arguments).
pub fn member_label(t: &Ty) -> (String, bool) {
    fn mangle(s: &str) -> (String, bool) {
        let mut exact = true;
        let out: String = s
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '_' {
                    c
                } else {
                    exact = false;
                    '_'
                }
            })
            .collect();
        (out, exact)
    }
    let joined = |head: String, exact: bool, args: &[Ty]| {
        let mut name = head;
        let mut exact = exact && args.is_empty();
        for a in args {
            name.push('_');
            name.push_str(&member_label(a).0);
            exact = false;
        }
        (name, exact)
    };
    match t {
        Ty::Named { name, args, .. } => {
            let plain = salvo_core::typekey::plain(name);
            let (m, e) = mangle(plain);
            joined(m, e && plain == name, args)
        }
        Ty::Inst { key, args, .. } if !key.is_empty() && key != salvo_core::types::ANON_SET_KEY => {
            let plain = salvo_core::typekey::plain(key);
            let (m, e) = mangle(plain);
            joined(m, e && plain == key, args)
        }
        Ty::Tuple(xs) => joined("Tuple".to_string(), false, xs),
        Ty::Array(e) => joined("Array".to_string(), false, std::slice::from_ref(e)),
        t if t.union_arms().is_some() => joined("Union".to_string(), false, t.union_arms().unwrap_or_default()),
        Ty::Var(v) => mangle(v),
        Ty::Tagged { payload, .. } => (member_label(payload).0, false),
        Ty::Qualified { quals, .. } if tag_name(quals).is_some() => (mangle(tag_name(quals).unwrap_or_default()).0, false),
        _ => ("Member".to_string(), false),
    }
}

/// The name of the set of `members` and its variant names, one per member, named by the member
/// (a number on a clash; a hash when the name is not exactly the members').
pub fn set_labels(members: &[Ty], tables: &UnionTables) -> (String, Vec<String>) {
    let labels: Vec<(String, bool)> = members
        .iter()
        .map(|m| match salvo_core::ir::unions::member_decl(m, tables) {
            Some((key, args)) => member_label(&Ty::Named { name: key.to_string(), roots: Vec::new(), args: args.to_vec() }),
            None => member_label(m),
        })
        .collect();
    // A `_` inside a label would make the join ambiguous (`A_B` + `C` and `A` + `B_C`).
    let mut exact = labels.iter().all(|(l, e)| *e && !l.contains('_'));
    let mut variants: Vec<String> = Vec::new();
    for (l, _) in &labels {
        let mut v = l.clone();
        let mut n = 2;
        while variants.contains(&v) {
            v = format!("{l}_{n}");
            n += 1;
            exact = false;
        }
        variants.push(v);
    }
    let mut name = format!("Free_{}", labels.iter().map(|(l, _)| l.as_str()).collect::<Vec<_>>().join("_"));
    if name.len() > 80 {
        name.truncate(80);
        exact = false;
    }
    if !exact {
        // FNV-1a over the members as written, so two sets with one spelling stay two enums.
        let mut h: u32 = 0x811c_9dc5;
        for b in members.iter().map(|m| m.to_string()).collect::<Vec<_>>().join("|").bytes() {
            h = (h ^ u32::from(b)).wrapping_mul(0x0100_0193);
        }
        name.push_str(&format!("_{h:08x}"));
    }
    (name, variants)
}


/// Records every union instance `t` names, by its value arms: the
/// instance, or `None` where two instances share the arms.
pub fn collect_instances(t: &Ty, out: &mut HashMap<Vec<Ty>, Option<(String, Vec<Ty>)>>) {
    let rec = |x: &Ty, out: &mut HashMap<Vec<Ty>, Option<(String, Vec<Ty>)>>| collect_instances(x, out);
    match &*t.flat_view() {
        Ty::Inst { key, args, view } if key != salvo_core::types::ANON_SET_KEY => {
            if view.union_arms().is_some() {
                let arms: Vec<Ty> = view.value_arms().into_iter().cloned().collect();
                let this = (key.clone(), args.clone());
                match out.get(&arms) {
                    // A free instance is matched by its set; it never makes two named ones ambiguous.
                    _ if key.is_empty() => {}
                    Some(Some(prev)) if *prev != this => {
                        out.insert(arms, None);
                    }
                    Some(_) => {}
                    None => {
                        out.insert(arms, Some(this));
                    }
                }
            }
            args.iter().for_each(|a| rec(a, out));
            view.parts().iter().for_each(|a| rec(a, out));
        }
        Ty::Named { args, .. } => args.iter().for_each(|a| rec(a, out)),
        Ty::Tuple(xs) => xs.iter().for_each(|a| rec(a, out)),
        Ty::Inst { view, .. } => view.parts().iter().for_each(|a| rec(a, out)),
        Ty::Qualified { base, .. } => rec(base, out),
        Ty::Tagged { payload, .. } => rec(payload, out),
        Ty::Array(e) => rec(e, out),
        Ty::Fn { params, ret, effects, .. } => {
            params.iter().chain(effects).for_each(|a| rec(a, out));
            rec(ret, out);
        }
        _ => {}
    }
}


/// One variant of a union's enum: a run-time arm.
pub struct RuntimeArm {
    pub tag: String,
    pub payload: Ty,
    pub decl_payload: Ty,
    /// The arm is a base's literals.
    pub literal: bool,
}

/// [type-union-arm-identity] [lit-subset] The run-time arms of `u`, in order: its
/// arms, except that a base's literal arms are one arm, where the first of them is, holding the
/// base and named by it (`Str`). Such a name taken by another arm is numbered (`Str_2`).
pub fn runtime_arms(u: &IrUnion, ident: impl Fn(&str) -> String) -> Vec<RuntimeArm> {
    // The arms as the checker wrote them, for the one layout every phase shares: a tag that is its
    // payload's own name is no written tag.
    let written: Vec<Ty> = u
        .arms
        .iter()
        .map(|a| match &a.payload {
            // A literal arm holds its base; only the base takes part in the layout.
            Ty::Named { name, .. } if a.literal => match name.as_str() {
                "Str" => Ty::Lit(salvo_syntax::ast::TypeLit::Str(String::new())),
                "Int" => Ty::Lit(salvo_syntax::ast::TypeLit::Int(0)),
                "Long" => Ty::Lit(salvo_syntax::ast::TypeLit::Long(0)),
                "Bool" => Ty::Lit(salvo_syntax::ast::TypeLit::Bool(false)),
                _ => a.payload.clone(),
            },
            p if a.literal || (a.tag != salvo_syntax::known::OTHER_TAG && p.arm_tag() == Some(a.tag.as_str())) => p.clone(),
            p => Ty::tagged(a.tag.clone(), p.clone()),
        })
        .collect();
    let refs: Vec<&Ty> = written.iter().collect();
    let mut out: Vec<RuntimeArm> = Vec::new();
    for group in salvo_core::literal::runtime_groups(&refs) {
        let Some(&first) = group.first() else { continue };
        let literals: Vec<usize> = group.iter().copied().filter(|i| u.arms[*i].literal).collect();
        if literals.is_empty() {
            let decl_payload = u.decl_payloads.get(first).cloned().unwrap_or(Ty::Unknown);
            out.push(RuntimeArm { tag: u.arms[first].tag.clone(), payload: u.arms[first].payload.clone(), decl_payload, literal: false });
            continue;
        }
        // [literal-other] A non-literal arm over the literals' base joins their arm (`"us" | Other
        // Str`): the variant is that arm, named by its tag.
        match group.iter().copied().find(|i| !u.arms[*i].literal) {
            Some(joiner) => {
                let payload = salvo_core::literal::collapse_ty(&u.arms[joiner].payload);
                let decl_payload = u.decl_payloads.get(joiner).map(salvo_core::literal::collapse_ty).unwrap_or_else(|| payload.clone());
                out.push(RuntimeArm { tag: u.arms[joiner].tag.clone(), payload, decl_payload, literal: false });
            }
            None => {
                let base = salvo_core::literal::collapse_ty(&u.arms[literals[0]].payload);
                let tag = match &base {
                    Ty::Named { name, .. } => salvo_core::typekey::plain(name).to_string(),
                    _ => "Literal".to_string(),
                };
                out.push(RuntimeArm { tag, payload: base.clone(), decl_payload: base, literal: true });
            }
        }
    }
    for i in 0..out.len() {
        if !out[i].literal {
            continue;
        }
        let taken = |out: &[RuntimeArm], t: &str| out.iter().enumerate().any(|(j, x)| j != i && ident(&x.tag) == ident(t));
        let mut n = 2;
        let base = out[i].tag.clone();
        while taken(&out, &out[i].tag) {
            out[i].tag = format!("{base}_{n}");
            n += 1;
        }
    }
    out
}

