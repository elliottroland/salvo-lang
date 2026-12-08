//! [rs-union-enum] A named union whose declaration no `Mut`, lend or host
//! path reaches is a Rust `enum` of its own, one variant per arm named by
//! its tag; every other union stays a positional `UnionN`.
//!
//! The choice is per declaration: a generic union is one generic enum for
//! every instance, so one flagged instance keeps them all positional, and a
//! subset is its ceiling's enum.

use std::collections::{HashMap, HashSet};

use salvo_core::ir::unions::{IrUnion, UnionTables};
use salvo_core::ir::{walk, Program as IrProgram};
use salvo_core::types::Ty;

/// The keys of the named unions represented as enums, with their tags in
/// arm order.
#[derive(Default)]
pub(crate) struct Enums {
    tags: HashMap<String, Vec<String>>,
}

impl Enums {
    /// The declarations of `ir` that become enums: every instance unflagged
    /// (not `positional_only`, not borrowed, not recursive), of two or more
    /// arms, declared by a union declaration the program emits, with tags
    /// that are distinct Rust names. None in ABI mode, whose host files
    /// spell unions positionally.
    pub fn of(ir: &IrProgram, declared: &HashSet<String>, abi: bool) -> Enums {
        let mut out = Enums::default();
        if abi {
            return out;
        }
        let tables: &UnionTables = &ir.unions;
        let mut refused: HashSet<&str> = HashSet::new();
        for u in &tables.unions {
            if !representable(u) {
                refused.insert(&u.key);
            }
        }
        for u in &tables.unions {
            if u.key.is_empty() || refused.contains(u.key.as_str()) || !declared.contains(&u.key) {
                continue;
            }
            let tags: Vec<String> = u.arms.iter().map(|a| a.tag.clone()).collect();
            match out.tags.get(&u.key) {
                Some(t) if *t != tags => {
                    refused.insert(&u.key);
                }
                _ => {
                    out.tags.insert(u.key.clone(), tags);
                }
            }
        }
        out.tags.retain(|k, _| !refused.contains(k.as_str()));
        out
    }

    /// The declared payloads of enum `key` (over its type parameters), in
    /// arm order.
    pub fn declared<'t>(&self, ir: &'t IrProgram, key: &str) -> Option<&'t [Ty]> {
        self.tags.get(key)?;
        ir.unions.unions.iter().find(|u| u.key == key).map(|u| u.decl_payloads.as_slice())
    }

    /// The type parameters `declared`'s payloads are over.
    pub fn declared_params<'t>(&self, ir: &'t IrProgram, key: &str) -> Option<&'t [String]> {
        self.tags.get(key)?;
        ir.unions.unions.iter().find(|u| u.key == key).map(|u| u.params.as_slice())
    }

    /// The tags of enum `key`, in arm order.
    pub fn tags(&self, key: &str) -> Option<&[String]> {
        self.tags.get(key).map(Vec::as_slice)
    }

    /// The enum `t` is (looking through qualifiers): its key, its type
    /// arguments and its positional view, when `t` is an instance this
    /// backend represents as an enum.
    pub fn of_ty<'t>(&self, t: &'t Ty) -> Option<(&'t str, &'t [Ty], &'t Ty)> {
        match t.strip_quals() {
            Ty::Inst { key, args, view } if self.fits(key, view) => Some((key, args, view)),
            _ => None,
        }
    }

    /// Whether the instance `key` with positional `view` is an enum: its
    /// view has the declaration's arms (and possibly `None`, an optional of
    /// it).
    fn fits(&self, key: &str, view: &Ty) -> bool {
        self.tags.get(key).is_some_and(|tags| view.union_arms().is_some_and(|arms| arms.iter().filter(|a| !a.is_none_ty()).count() == tags.len()))
    }

    /// Writes every instance that is not an enum as its positional union,
    /// across the program and its tables, and every structural union with
    /// an enum's arms (in its order) as that enum: the checker reads a
    /// structural union and a named one of the same arms as one type, so
    /// they meet with no conversion between them, and are spelled as one.
    /// Arms that any other instance also has (an enum's or a positional
    /// one's) are no enum's, and a host's bodiless fn keeps its spelling.
    pub fn expand_others(&self, ir: &mut IrProgram) {
        let expand = |t: &Ty| !matches!(t, Ty::Inst { key, view, .. } if self.fits(key, view));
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
        let by_arms: HashMap<Vec<Ty>, (String, Vec<Ty>)> = seen
            .into_iter()
            .filter_map(|(arms, v)| v.filter(|(key, _)| self.tags.get(key).is_some_and(|t| t.len() == arms.len())).map(|v| (arms, v)))
            .collect();
        let respell = |t: &Ty| salvo_core::types::expand_instances_where(&canonical(t, &by_arms), &expand);
        let expand_only = |t: &Ty| salvo_core::types::expand_instances_where(t, &expand);
        for m in &mut ir.modules {
            for d in &mut m.decls {
                let host = matches!(d, salvo_core::ir::Decl::Fn(f) if f.body.is_none());
                walk::decl_tys_mut(d, &mut |t| *t = if host { expand_only(t) } else { respell(t) });
            }
        }
        for u in &mut ir.unions.unions {
            u.args.iter_mut().for_each(|t| *t = respell(t));
            u.arms.iter_mut().for_each(|a| a.payload = respell(&a.payload));
            u.decl_payloads.iter_mut().for_each(|t| *t = respell(t));
        }
        for f in &mut ir.unions.free {
            f.members.iter_mut().for_each(|t| *t = respell(t));
        }
    }
}

impl Enums {
    /// [rs-union-enum] Every place the IR puts an enum under `Mut`, as the
    /// enum and the qualifier: what the emitter refuses
    /// before emitting anything (the tables keep such a union positional, so
    /// an answer is a bug upstream of the emitter).
    pub fn lent_enums(&self, ir: &mut IrProgram) -> Vec<(String, String)> {
        let mut out: Vec<(String, String)> = Vec::new();
        for m in &mut ir.modules {
            for d in &mut m.decls {
                walk::decl_tys_mut(d, &mut |t| lent_enums_in(t, self, &mut out));
            }
        }
        out.sort();
        out.dedup();
        out
    }
}

/// The enums `t` puts under `Mut`, at any depth.
fn lent_enums_in(t: &Ty, enums: &Enums, out: &mut Vec<(String, String)>) {
    if let Some(hit) = lent_enum(t, enums) {
        out.push(hit);
    }
    match t {
        Ty::Inst { args, view, .. } => {
            args.iter().for_each(|a| lent_enums_in(a, enums, out));
            lent_enums_in(view, enums, out);
        }
        Ty::Named { args, .. } => args.iter().for_each(|a| lent_enums_in(a, enums, out)),
        Ty::Union(xs) | Ty::Tuple(xs) => xs.iter().for_each(|a| lent_enums_in(a, enums, out)),
        Ty::Qualified { base, .. } => lent_enums_in(base, enums, out),
        Ty::Tagged { payload, .. } => lent_enums_in(payload, enums, out),
        Ty::Array(e) => lent_enums_in(e, enums, out),
        Ty::Fn { params, ret, .. } => {
            params.iter().for_each(|a| lent_enums_in(a, enums, out));
            lent_enums_in(ret, enums, out);
        }
        _ => {}
    }
}

/// Records every union instance `t` names, by its value arms: the
/// instance, or `None` where two instances share the arms.
fn collect_instances(t: &Ty, out: &mut HashMap<Vec<Ty>, Option<(String, Vec<Ty>)>>) {
    let rec = |x: &Ty, out: &mut HashMap<Vec<Ty>, Option<(String, Vec<Ty>)>>| collect_instances(x, out);
    match t {
        Ty::Inst { key, args, view } => {
            if view.union_arms().is_some() {
                let arms: Vec<Ty> = view.value_arms().into_iter().cloned().collect();
                let this = (key.clone(), args.clone());
                match out.get(&arms) {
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
            rec(view, out);
        }
        Ty::Named { args, .. } => args.iter().for_each(|a| rec(a, out)),
        Ty::Union(xs) | Ty::Tuple(xs) => xs.iter().for_each(|a| rec(a, out)),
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

/// `t` with every structural union whose value arms are one enum
/// instance's (and no other instance's) written as that instance. An
/// instance's own view is left as it is: a positional instance stays the
/// union it expands to.
fn canonical(t: &Ty, by_arms: &HashMap<Vec<Ty>, (String, Vec<Ty>)>) -> Ty {
    let rec = |x: &Ty| canonical(x, by_arms);
    match t {
        Ty::Union(xs) => {
            let u = Ty::Union(xs.iter().map(rec).collect());
            let arms: Vec<Ty> = u.value_arms().into_iter().cloned().collect();
            match by_arms.get(&arms) {
                Some((key, args)) if arms.len() >= 2 => Ty::inst(key.clone(), args.clone(), u),
                _ => u,
            }
        }
        Ty::Inst { key, args, view } => {
            let view = match view.as_ref() {
                Ty::Union(xs) => Ty::Union(xs.iter().map(rec).collect()),
                other => rec(other),
            };
            Ty::inst(key.clone(), args.iter().map(rec).collect(), view)
        }
        Ty::Named { name, roots, args } => Ty::Named { name: name.clone(), roots: roots.clone(), args: args.iter().map(rec).collect() },
        Ty::Tuple(xs) => Ty::Tuple(xs.iter().map(rec).collect()),
        Ty::Array(e) => Ty::Array(Box::new(rec(e))),
        Ty::Tagged { tag, payload } => Ty::Tagged { tag: tag.clone(), payload: Box::new(rec(payload)) },
        Ty::Qualified { quals, base } => Ty::Qualified { quals: quals.clone(), base: Box::new(rec(base)) },
        Ty::Fn { params, ret, contract, effects } => Ty::Fn { params: params.iter().map(rec).collect(), ret: Box::new(rec(ret)), contract: contract.clone(), effects: effects.iter().map(rec).collect() },
        other => other.clone(),
    }
}

/// [rs-union-enum] What `t` is when it puts an enum under `Mut` (a
/// mutable lend only a positional union is built for), as the enum's key and
/// the qualifier; `None` otherwise. A read-only projection of an enum is a
/// borrow of it, as a struct's is. The union tables flag every union under
/// `Mut` positional, so an answer here is a bug upstream of the emitter.
pub(crate) fn lent_enum(t: &Ty, enums: &Enums) -> Option<(String, String)> {
    let Ty::Qualified { quals, base } = t else { return None };
    let q = quals.iter().find(|q| q.name == "Mut")?;
    let (key, _, _) = enums.of_ty(base)?;
    Some((key.to_string(), q.name.clone()))
}

/// Whether an instance may be an enum: unflagged, two or more arms, and
/// tags that name distinct variants.
fn representable(u: &IrUnion) -> bool {
    let mut seen = HashSet::new();
    !u.positional_only
        && !u.borrowed
        && !u.recursive
        && u.arms.len() >= 2
        && u.arms.iter().all(|a| !a.tag.is_empty() && seen.insert(crate::emit::rs_ident(&a.tag)) && !salvo_core::literal::mentions_lit(&a.payload))
}

#[cfg(test)]
mod tests {
    use super::*;
    use salvo_core::types::Qual;

    fn number() -> Ty {
        let view = Ty::Union(vec![Ty::named("Int"), Ty::named("Long")]);
        Ty::inst("Number", Vec::new(), view)
    }

    fn enums() -> Enums {
        Enums { tags: HashMap::from([("Number".to_string(), vec!["Int".to_string(), "Long".to_string()])]) }
    }

    /// [rs-union-enum] An enum under `Mut` is the emitter's internal error;
    /// owned, read-only projected, or a positional union under `Mut`, is not.
    #[test]
    fn an_enum_under_mut_or_a_projection_is_refused() {
        let e = enums();
        let under = |q: &str, t: Ty| Ty::Qualified { quals: vec![Qual::plain(q, Vec::new())], base: Box::new(t) };
        assert_eq!(lent_enum(&under("Mut", number()), &e), Some(("Number".to_string(), "Mut".to_string())));
        assert_eq!(lent_enum(&under("proj", number()), &e), None);
        assert_eq!(lent_enum(&number(), &e), None);
        let positional = number().expand_instances();
        assert_eq!(lent_enum(&under("Mut", positional), &e), None);
    }

    /// [rs-union-enum] An optional enum is the enum with `None`; a view of
    /// other arms is no instance of it.
    #[test]
    fn an_instance_is_an_enum_only_with_its_declarations_arms() {
        let e = enums();
        assert!(e.of_ty(&number()).is_some());
        assert!(e.of_ty(&salvo_core::ir::unions::optional_of(&number())).is_some());
        let other = Ty::inst("Number", Vec::new(), Ty::Union(vec![Ty::named("Int"), Ty::named("Long"), Ty::named("Double")]));
        assert!(e.of_ty(&other).is_none());
    }
}
