//! [rs-union-enum] A named union is a Rust `enum` of its own, one variant
//! per arm named by its tag (a root-generic one generic over its arms'
//! types), and one with `Mut` arms is lent as its lent enum
//! (`Abc__Lent<&mut A, &mut B, &mut C>`); a recursive one boxes the arms that
//! hold it; free and literal unions stay positional `UnionN`s.
//!
//! The choice is per declaration, never per program, so every build and the
//! host project's ABI files agree: a generic union is one generic enum for
//! every instance, and a subset is its ceiling's enum.

use std::collections::{HashMap, HashSet};

use salvo_core::ir::unions::{IrUnion, UnionTables};
use salvo_core::ir::{walk, Program as IrProgram};
use salvo_core::types::Ty;

/// The keys of the named unions represented as enums, with their tags in
/// arm order.
#[derive(Default)]
pub(crate) struct Enums {
    tags: HashMap<String, Vec<String>>,
    /// The enums whose declaration writes an arm `Mut`: lent as the union
    /// of their arms' borrows, not as a borrow of the whole (an arm's borrow
    /// can be lent as one, and a `&mut A` is no `&mut Enum`).
    mut_armed: HashSet<String>,
    /// The `Mut`-armed enums' arms, qualifiers and tags off, for finding the
    /// lent form a union of borrows is (`lent_of`): each instance's, and the
    /// declaration's over its parameters (a body generic over them).
    lent_shapes: Vec<(String, Vec<Ty>, Vec<String>)>,
    /// [rs-union-recursive] The arms of a recursive enum whose payload holds the enum: their
    /// variant holds the payload boxed (`Neg(Box<Expr>)`), so the enum has a size.
    boxed: HashSet<(String, usize)>,
}

impl Enums {
    /// The declarations of `ir` that become enums: each declared by a union
    /// declaration the program emits, `representable`, and with the same tags
    /// in every instance. ABI mode decides alike, so the host files meet the
    /// enums the build emits.
    pub fn of(ir: &IrProgram, declared: &HashSet<String>) -> Enums {
        let mut out = Enums::default();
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
                    for (i, p) in u.decl_payloads.iter().enumerate() {
                        if u.recursive && mentions_key(p, &u.key) {
                            out.boxed.insert((u.key.clone(), i));
                        }
                    }
                    if u.decl_borrowed {
                        out.mut_armed.insert(u.key.clone());
                    }
                }
            }
        }
        out.tags.retain(|k, _| !refused.contains(k.as_str()));
        out.boxed.retain(|(k, _)| out.tags.contains_key(k));
        out.mut_armed.retain(|k| out.tags.contains_key(k));
        for u in &tables.unions {
            if !out.mut_armed.contains(&u.key) {
                continue;
            }
            let inst: Vec<Ty> = u.arms.iter().map(|a| bare(&a.payload)).collect();
            let decl: Vec<Ty> = u.decl_payloads.iter().map(bare).collect();
            for (shape, params) in [(inst, Vec::new()), (decl, u.params.clone())] {
                if !out.lent_shapes.iter().any(|(k, s, _)| *k == u.key && *s == shape) {
                    out.lent_shapes.push((u.key.clone(), shape, params));
                }
            }
        }
        out
    }

    /// [rs-union-enum] The `Mut`-armed enum whose lent form `t` is: a union
    /// of borrows (every arm that is not `Copy` a borrow) whose arms are the
    /// enum's, read through their qualifiers. Spelled as that enum's lent
    /// enum (`Abc__Lent<&mut A, &mut B, &mut C>`) rather than a positional
    /// `UnionN`. `None` where no `Mut`-armed enum, or more than one, has
    /// those arms.
    pub fn lent_of(&self, t: &Ty) -> Option<&str> {
        let arms = t.strip_quals().union_arms()?;
        let values: Vec<&Ty> = arms.iter().filter(|a| !a.is_none_ty()).collect();
        let lent_arm = |a: &Ty| super::is_proj(a) || super::is_lent(a) || self.lent_of(a).is_some();
        if values.len() < 2 || !values.iter().all(|a| super::is_copy_ty(a) || lent_arm(a)) || !values.iter().any(|a| lent_arm(a)) {
            return None;
        }
        let mut found: Option<&str> = None;
        for (key, pat, params) in &self.lent_shapes {
            if pat.len() == values.len() && pat.iter().zip(&values).all(|(p, a)| self.fits_shape(p, a, params)) {
                match found {
                    Some(k) if k != key => return None,
                    _ => found = Some(key),
                }
            }
        }
        found
    }

    /// Whether the arm `a` of a union of borrows is the declared arm `p`
    /// (qualifiers and tags off): a parameter of the declaration matches a
    /// type variable, and a `Mut`-armed enum's lent form matches the enum.
    fn fits_shape(&self, p: &Ty, a: &Ty, params: &[String]) -> bool {
        if a.strip_quals().is_union_like() {
            return matches!(p, Ty::Inst { key, .. } if self.lent_of(a) == Some(key.as_str()));
        }
        match p {
            Ty::Var(v) if params.contains(v) => matches!(bare(a), Ty::Var(_)),
            _ => *p == bare(a),
        }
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

    /// [rs-union-recursive] Whether arm `arm` of the enum `t` (looking through qualifiers)
    /// holds its payload boxed.
    pub fn boxed(&self, t: &Ty, arm: usize) -> bool {
        self.of_ty(t).is_some_and(|(key, _, _)| self.boxed.contains(&(key.to_string(), arm)))
    }

    /// [rs-union-recursive] Whether arm `arm` of enum `key` holds its payload boxed.
    pub fn boxed_key(&self, key: &str, arm: usize) -> bool {
        self.boxed.contains(&(key.to_string(), arm))
    }

    /// Whether `t` is an enum whose declaration writes an arm `Mut`.
    pub fn mut_armed(&self, t: &Ty) -> bool {
        self.of_ty(t).is_some_and(|(key, _, _)| self.mut_armed.contains(key))
    }

    /// Whether enum `key`'s declaration writes an arm `Mut`.
    pub fn mut_armed_key(&self, key: &str) -> bool {
        self.mut_armed.contains(key)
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
        // [rs-union-recursive] A reference inside the union's own payloads names the union by
        // key, its view left unexpanded.
        if matches!(view, Ty::Named { name, .. } if name == key) {
            return self.tags.contains_key(key);
        }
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

/// Whether a declaration may be an enum, decided on the declaration alone
/// so every program (and the host project's ABI files) agrees: not
/// `Option`, two or more arms, tags that name distinct
/// variants, no literal arm, and no `Mut`-armed declaration with an arm it
/// writes as a projection. A root-generic union (`Text(l)`) is an enum
/// generic over its arms. An instance's arguments never decide: a `Mut`
/// argument is a variant holding a borrow (`Result<&'a mut Chunks, E>`).
fn representable(u: &IrUnion) -> bool {
    let mut seen = HashSet::new();
    !u.option
        && u.arms.len() >= 2
        && u.arms.iter().all(|a| !a.tag.is_empty() && seen.insert(crate::emit::rs_ident(&a.tag)))
        && u.decl_payloads.len() == u.arms.len()
        && u.decl_payloads.iter().all(|p| !salvo_core::literal::mentions_lit(p))
        // A declaration with `Mut` arms holds them owned and is lent as its
        // lent enum of its arms' borrows (`Enums::mut_armed`), which needs
        // every arm to have a borrow of its own: an arm the declaration
        // itself writes as a projection has none.
        && !(u.decl_borrowed && u.decl_payloads.iter().any(lends_proj))
}

/// [rs-union-recursive] Whether `t` holds a value of the union `key` inline: directly, in a
/// tuple, an optional or a struct's arguments; not behind a container's or a function's
/// indirection, which already has a size.
fn mentions_key(t: &Ty, key: &str) -> bool {
    match t.union_view() {
        Ty::Inst { key: k, args, view } => k == key || args.iter().any(|a| mentions_key(a, key)) || (view.union_arms().is_some() && mentions_key(view, key)),
        Ty::Named { name, args, .. } => {
            let container = matches!(salvo_core::typekey::plain(name), "List" | "Map" | "Set" | "Deque" | "SortedSet" | "SortedMap" | "Heap" | "Pool");
            name == key || (!container && args.iter().any(|a| mentions_key(a, key)))
        }
        Ty::Union(xs) | Ty::Tuple(xs) => xs.iter().any(|a| mentions_key(a, key)),
        Ty::Qualified { base, .. } => mentions_key(base, key),
        Ty::Tagged { payload, .. } => mentions_key(payload, key),
        _ => false,
    }
}

/// An arm with its qualifiers and tag taken off, at every level of its top.
fn bare(t: &Ty) -> Ty {
    match t {
        Ty::Qualified { base, .. } => bare(base),
        Ty::Tagged { payload, .. } => bare(payload),
        other => other.clone(),
    }
}

/// Whether a declared payload holds its value as a projection (`Str in l`).
fn lends_proj(t: &Ty) -> bool {
    match t {
        Ty::Qualified { quals, base } => quals.iter().any(|q| salvo_core::types::is_proj_name(&q.name)) || lends_proj(base),
        Ty::Tagged { payload, .. } => lends_proj(payload),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn number() -> Ty {
        let view = Ty::Union(vec![Ty::named("Int"), Ty::named("Long")]);
        Ty::inst("Number", Vec::new(), view)
    }

    fn enums() -> Enums {
        Enums { tags: HashMap::from([("Number".to_string(), vec!["Int".to_string(), "Long".to_string()])]), mut_armed: HashSet::new(), lent_shapes: Vec::new(), boxed: HashSet::new() }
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
