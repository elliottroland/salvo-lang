//! [rs-union-enum] A named union is a Rust `enum` of its own, one variant
//! per arm named by its tag (a root-generic one generic over its arms'
//! types), and one with `Mut` arms is lent as its lent enum
//! (`Abc__Lent<&mut A, &mut B, &mut C>`); a recursive one boxes the arms that
//! hold it; a free union's member set is an enum of its own ([rs-free-enum]), and a
//! union no enum spells is an internal error ([rs-union-positional]).
//!
//! The choice is per declaration, never per program, so every build and the
//! host project's ABI files agree: a generic union is one generic enum for
//! every instance, and a subset is its ceiling's enum.

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap, HashSet};

use salvo_core::ir::unions::{IrUnion, UnionTables};
use salvo_core::ir::{walk, Program as IrProgram};
use salvo_core::types::{Ty, UnionForm};

/// The keys of the named unions represented as enums, with their tags in
/// arm order.
#[derive(Default)]
pub(crate) struct Enums {
    tags: HashMap<String, Vec<String>>,
    /// [rs-union-enum] Each enum's declared payloads (over its parameters), one per variant:
    /// per run-time arm, a base's literal arms being one ([`runtime_arms`]).
    payloads: HashMap<String, Vec<Ty>>,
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
    /// [rs-free-enum] The free-union member sets represented as enums, by the
    /// enum's name: their members in canonical order. Each is also in `tags`
    /// (its variant names), so the named-enum readers see it as an enum.
    free: HashMap<String, Vec<Ty>>,
    /// [rs-free-enum] The type variables a free enum is generic over (those its members name, in
    /// order of first appearance): a row that grows in a generic fn (`E | Timeout`).
    free_params: HashMap<String, Vec<String>>,
    /// [rs-free-enum] The free enums generic over their arms' types, by the set's members with
    /// their borrows taken off (the instance's arguments are the arms as spelled): a union of
    /// borrows (`Mut List<Int> in _ | Str in _`) or a borrow beside an owned value (`Str in xs | Str`).
    free_arms: HashMap<Vec<Ty>, String>,
    /// The keys of `free_arms`' enums.
    free_arm_keys: HashSet<String>,
    /// [union-set] The free enums of structural sets only (no `Ty::Free` has the members): a
    /// named union with the same arms is what they are spelled as.
    structural: HashSet<String>,
    /// [rs-free-enum] The free enums the emitted text names, for the shared
    /// module to declare.
    used: RefCell<BTreeSet<String>>,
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
            let rt = runtime_arms(u);
            let tags: Vec<String> = rt.iter().map(|a| a.tag.clone()).collect();
            match out.tags.get(&u.key) {
                Some(t) if *t != tags => {
                    refused.insert(&u.key);
                }
                _ => {
                    out.tags.insert(u.key.clone(), tags);
                    let decl: Vec<Ty> = rt.iter().map(|a| a.decl_payload.clone()).collect();
                    for (i, p) in decl.iter().enumerate() {
                        if u.recursive && mentions_key(p, &u.key) {
                            out.boxed.insert((u.key.clone(), i));
                        }
                    }
                    if u.decl_borrowed {
                        out.mut_armed.insert(u.key.clone());
                    }
                    out.payloads.insert(u.key.clone(), decl);
                }
            }
        }
        out.tags.retain(|k, _| !refused.contains(k.as_str()));
        out.boxed.retain(|(k, _)| out.tags.contains_key(k));
        out.mut_armed.retain(|k| out.tags.contains_key(k));
        out.payloads.retain(|k, _| out.tags.contains_key(k));
        for u in &tables.unions {
            if !out.mut_armed.contains(&u.key) {
                continue;
            }
            let rt = runtime_arms(u);
            let inst: Vec<Ty> = rt.iter().map(|a| bare(&a.payload)).collect();
            let decl: Vec<Ty> = rt.iter().map(|a| bare(&a.decl_payload)).collect();
            for (shape, params) in [(inst, Vec::new()), (decl, u.params.clone())] {
                if !out.lent_shapes.iter().any(|(k, s, _)| *k == u.key && *s == shape) {
                    out.lent_shapes.push((u.key.clone(), shape, params));
                }
            }
        }
        // [rs-free-enum] A free union's member set is an enum of its own.
        let bad = bad_structs(ir);
        let no_bad = HashSet::new();
        for f in &tables.free {
            let bare_members: Vec<Ty> = f.members.iter().map(bare_borrow).collect();
            let generic = bare_members != f.members;
            // A set generic over its arms' types never spells a member, so a struct with a
            // lifetime or a bundle may be one.
            let Some((mut key, variants)) = free_names(&bare_members, if generic { &no_bad } else { &bad }, tables) else { continue };
            if generic {
                key.push_str("_B");
            }
            if out.tags.contains_key(&key) && out.free.get(&key) != Some(&bare_members) {
                continue;
            }
            if out.free.contains_key(&key) {
                if !f.structural {
                    out.structural.remove(&key);
                }
                continue;
            }
            if f.structural {
                out.structural.insert(key.clone());
            }
            out.free.insert(key.clone(), bare_members.clone());
            if generic {
                out.free_params.insert(key.clone(), (0..bare_members.len()).map(|i| format!("A_{i}")).collect());
                out.free_arm_keys.insert(key.clone());
                out.free_arms.insert(bare_members, key.clone());
            } else {
                out.free_params.insert(key.clone(), vars_in(&f.members));
            }
            out.tags.insert(key, variants);
        }
        out
    }

    /// [rs-free-enum] The members of free enum `key`.
    pub fn free_members(&self, key: &str) -> Option<&[Ty]> {
        self.free.get(key).map(Vec::as_slice)
    }

    /// [rs-free-enum] The type variables free enum `key` is generic over.
    pub fn free_params(&self, key: &str) -> &[String] {
        self.free_params.get(key).map_or(&[], Vec::as_slice)
    }

    /// [rs-free-enum] The free enum generic over its arms' types that the union of borrows `t`
    /// is (its arms as the instance's arguments), where no `Mut`-armed enum is lent as it.
    pub fn free_arms_of(&self, t: &Ty) -> Option<(&str, Vec<Ty>)> {
        if self.lent_of(t).is_some() {
            return None;
        }
        let arms: Vec<Ty> = t.strip_quals().value_arms().into_iter().cloned().collect();
        if arms.len() < 2 {
            return None;
        }
        let key = self.free_arms.get(&arms.iter().map(bare_borrow).collect::<Vec<_>>())?;
        Some((key.as_str(), arms))
    }

    /// [rs-free-enum] Whether free enum `key` is generic over its arms' types (it holds borrows).
    pub fn free_arm_generic(&self, key: &str) -> bool {
        self.free_arm_keys.contains(key)
    }

    /// [rs-free-enum] Whether `key` names a free enum.
    pub fn is_free(&self, key: &str) -> bool {
        self.free.contains_key(key)
    }

    /// [rs-free-enum] Records that the text names free enum `key`.
    pub fn use_free(&self, key: &str) {
        self.used.borrow_mut().insert(key.to_string());
    }

    /// [rs-free-enum] The free enums the text names.
    pub fn used_free(&self) -> BTreeSet<String> {
        self.used.borrow().clone()
    }

    /// [rs-union-enum] The `Mut`-armed enum whose lent form `t` is: a union
    /// of borrows (every arm that is not `Copy` a borrow) whose arms are the
    /// enum's, read through their qualifiers. Spelled as that enum's lent
    /// enum (`Abc__Lent<&mut A, &mut B, &mut C>`) rather than a positional
    /// a free-set enum. `None` where no `Mut`-armed enum, or more than one, has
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
    pub fn declared<'t>(&'t self, _ir: &'t IrProgram, key: &str) -> Option<&'t [Ty]> {
        self.payloads.get(key).map(Vec::as_slice)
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
            Ty::Inst { key, args, view } if self.fits(key, args, view) => Some((key, args, view)),
            _ => None,
        }
    }

    /// Whether the instance `key` with positional `view` is an enum: its
    /// view has the declaration's arms (and possibly `None`, an optional of
    /// it).
    fn fits(&self, key: &str, args: &[Ty], view: &Ty) -> bool {
        // [rs-union-recursive] A reference inside the union's own payloads names the union by
        // key, its view left unexpanded.
        if matches!(view, Ty::Named { name, .. } if name == key) {
            return self.tags.contains_key(key);
        }
        // [rs-free-enum] A free enum's view has exactly its members, in order.
        if let Some(members) = self.free.get(key) {
            // [rs-free-enum] A union of borrows is its set's enum under the arms as spelled.
            if self.free_arm_generic(key) {
                let arms: Vec<&Ty> = view.union_arms().unwrap_or_default().iter().filter(|a| !a.is_none_ty()).collect();
                return arms.len() == members.len() && arms.iter().zip(members).all(|(a, m)| bare_borrow(a) == *m) && args.iter().eq(arms.iter().copied());
            }
            // Its members over its variables, the variables bound to the instance's arguments.
            let bound: HashMap<String, Ty> = self.free_params(key).iter().cloned().zip(args.iter().cloned()).collect();
            return view.union_arms().is_some_and(|arms| arms.iter().filter(|a| !a.is_none_ty()).eq(members.iter().map(|m| super::decls::subst_ty(m, &bound)).collect::<Vec<_>>().iter()));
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
        let expand = |t: &Ty| !matches!(t, Ty::Inst { key, args, view } if self.fits(key, args, view));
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
        // [rs-free-enum] A free set is its enum where no named instance has
        // its arms (the two are one type to the checker, and the named one
        // is what the arms are spelled as), or where several do.
        let tagged: HashSet<String> = ir.unions.unions.iter().filter(|u| u.arms.iter().any(|a| !a.literal && a.payload.arm_tag() != Some(a.tag.as_str()) && member_label(&a.payload).0 != a.tag)).map(|u| u.key.clone()).collect();
        let free_by: HashMap<Vec<Ty>, String> = self
            .free
            .iter()
            .filter(|(fkey, members)| match seen.get(*members) {
                None => true,
                Some(Some((key, _))) => tagged.contains(key) && !self.structural.contains(*fkey),
                // Two named instances share the arms: neither is what they are spelled as.
                Some(None) => true,
            })
            .map(|(key, members)| (members.clone(), key.clone()))
            .collect();
        let by_arms: HashMap<Vec<Ty>, (String, Vec<Ty>)> = seen
            .into_iter()
            .filter_map(|(arms, v)| v.filter(|(key, _)| self.tags.get(key).is_some_and(|t| t.len() == arms.len())).map(|v| (arms, v)))
            .collect();
        let respell = |t: &Ty| salvo_core::types::expand_instances_where(&canonical(t, &by_arms, &free_by, self, &tagged), &expand);
        let no_named = HashMap::new();
        let respell_host = |t: &Ty| salvo_core::types::expand_instances_where(&canonical(t, &no_named, &free_by, self, &tagged), &expand);
        for m in &mut ir.modules {
            for d in &mut m.decls {
                let host = matches!(d, salvo_core::ir::Decl::Fn(f) if f.body.is_none());
                walk::decl_tys_mut(d, &mut |t| *t = if host { respell_host(t) } else { respell(t) });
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
    match t.flat_view() {
        Ty::Inst { key, args, view } => {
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
fn canonical(t: &Ty, by_arms: &HashMap<Vec<Ty>, (String, Vec<Ty>)>, free: &HashMap<Vec<Ty>, String>, en: &Enums, tagged: &HashSet<String>) -> Ty {
    let rec = |x: &Ty| canonical(x, by_arms, free, en, tagged);
    match t {
        opt if opt.is_bare_option() => salvo_core::ir::unions::map_optional(opt, rec).unwrap_or_else(|| opt.clone()),
        Ty::Union(xs) => {
            let u = Ty::Union(xs.iter().map(rec).collect());
            let arms: Vec<Ty> = u.value_arms().into_iter().cloned().collect();
            match (by_arms.get(&arms), free.get(&arms)) {
                // A structural union has no tags: where a named instance with other tags than its
                // payloads' own (`Result<AB, C>`) and a free set share its arms, it is the free set.
                (Some((key, args)), free_key) if arms.len() >= 2 => match free_key {
                    Some(fk) if tagged.contains(key) => Ty::inst(fk.clone(), vars_of(&arms), u),
                    _ => Ty::inst(key.clone(), args.clone(), u),
                },
                (None, Some(key)) if arms.len() >= 2 => Ty::inst(key.clone(), vars_of(&arms), u),
                _ => match lent_enum(&arms, by_arms, &en.mut_armed) {
                    Some(lent) => lent,
                    // [rs-free-enum] A union of borrows no named enum lends (a `Mut`-armed enum's lent
                    // form stays its lent enum) is its set's enum, generic over the arms.
                    None if arms.len() >= 2 && en.lent_of(&u).is_none() => match en.free_arms.get(&arms.iter().map(bare_borrow).collect::<Vec<_>>()) {
                        Some(fk) => Ty::inst(fk.clone(), arms.clone(), u),
                        None => u,
                    },
                    None => u,
                },
            }
        }
        // [rs-free-enum] A free union instance (no key) with an enum's members is that enum.
        Ty::Inst { key, args, view } if key.is_empty() => {
            let view = match &**view {
                Ty::Union(xs) => Ty::Union(xs.iter().map(rec).collect()),
                other => rec(other),
            };
            let arms: Vec<Ty> = view.value_arms().into_iter().cloned().collect();
            match free.get(&arms) {
                Some(fk) if arms.len() >= 2 => Ty::inst(fk.clone(), vars_of(&arms), view),
                _ => Ty::inst(key.clone(), args.iter().map(rec).collect(), view),
            }
        }
        Ty::Inst { key, args, view } => {
            let view = match &**view {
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

/// Whether `a` and `b` are one type, an instance's view (a recursive union's payload unrolled
/// once where another spells it by name) not read.
fn same_mod_views(a: &Ty, b: &Ty) -> bool {
    let all = |xs: &[Ty], ys: &[Ty]| xs.len() == ys.len() && xs.iter().zip(ys).all(|(x, y)| same_mod_views(x, y));
    match (a, b) {
        (Ty::Inst { key: k1, args: a1, .. }, Ty::Inst { key: k2, args: a2, .. }) => k1 == k2 && all(a1, a2),
        (Ty::Named { name: n1, args: a1, .. }, Ty::Named { name: n2, args: a2, .. }) => n1 == n2 && all(a1, a2),
        (Ty::Qualified { quals: q1, base: b1 }, Ty::Qualified { quals: q2, base: b2 }) => q1.len() == q2.len() && q1.iter().zip(q2).all(|(x, y)| x.name == y.name) && same_mod_views(b1, b2),
        (Ty::Tuple(x), Ty::Tuple(y)) => all(x, y),
        (Ty::Array(x), Ty::Array(y)) => same_mod_views(x, y),
        _ => a == b,
    }
}

/// [rs-union-enum] [rs-lent] A union of borrows whose arms are one enum's, each read through one
/// projection of one root (`Num Int | Word (Str in src)`), is that enum borrowed (`Cell in src`),
/// spelled `&Cell`. An enum with `Mut` arms is lent as its lent enum instead.
fn lent_enum(arms: &[Ty], by_arms: &HashMap<Vec<Ty>, (String, Vec<Ty>)>, mut_armed: &HashSet<String>) -> Option<Ty> {
    let mut link: Option<Vec<Ty>> = None;
    let mut owned: Vec<Ty> = Vec::new();
    for a in arms {
        match a {
            Ty::Qualified { quals, base } if quals.iter().any(|q| salvo_core::types::is_proj_name(&q.name)) => {
                let (proj, rest): (Vec<_>, Vec<_>) = quals.iter().cloned().partition(|q| salvo_core::types::is_proj_name(&q.name));
                if proj.len() != 1 {
                    return None;
                }
                match &link {
                    Some(l) if format!("{l:?}") != format!("{:?}", proj[0].links) => return None,
                    _ => link = Some(proj[0].links.clone()),
                }
                owned.push(if rest.is_empty() { (**base).clone() } else { Ty::Qualified { quals: rest, base: base.clone() } });
            }
            other => owned.push(other.clone()),
        }
    }
    let links = link?;
    let mut found = by_arms.iter().filter(|(k, _)| k.len() == owned.len() && k.iter().zip(&owned).all(|(a, b)| same_mod_views(a, b)));
    let (_, (key, args)) = found.next().filter(|_| found.next().is_none())?;
    if mut_armed.contains(key) {
        return None;
    }
    let proj = salvo_core::types::Qual { name: "proj".to_string(), args: Vec::new(), links, effect: false };
    Some(Ty::Qualified { quals: vec![proj], base: Box::new(Ty::inst(key.clone(), args.clone(), Ty::Union(owned))) })
}

/// [rs-free-enum] The names of the structs a free enum cannot hold: one with a
/// fn, a lent or a projected field, or one holding such a struct. They carry a
/// lifetime or a bundle parameter, which an enum in the shared module has no
/// scope for.
fn bad_structs(ir: &IrProgram) -> HashSet<String> {
    let structs: Vec<(&str, &[salvo_core::ir::Field])> = ir
        .modules
        .iter()
        .flat_map(|m| &m.decls)
        .filter_map(|d| match d {
            salvo_core::ir::Decl::Struct(s) => Some((s.name.as_str(), s.fields.as_slice())),
            _ => None,
        })
        .collect();
    let mut bad: HashSet<String> = HashSet::new();
    loop {
        let before = bad.len();
        for (name, fields) in &structs {
            if !bad.contains(*name) && fields.iter().any(|f| !free_member_ok(&f.ty, &bad, true)) {
                bad.insert((*name).to_string());
            }
        }
        if bad.len() == before {
            return bad;
        }
    }
}

/// [rs-free-enum] Whether `t` can be a member of a free enum in the shared
/// module: concrete, owned, and spelled with no lifetime. `vars` lets a type variable pass (a
/// generic struct's field).
fn free_member_ok(t: &Ty, bad: &HashSet<String>, vars: bool) -> bool {
    if salvo_core::literal::mentions_lit(t) {
        return false;
    }
    match t {
        Ty::Named { name, args, .. } => {
            let plain = salvo_core::typekey::plain(name);
            !matches!(plain, "Eff") && !bad.contains(plain) && args.iter().all(|a| free_member_ok(a, bad, vars))
        }
        Ty::Inst { args, view, .. } => args.iter().all(|a| free_member_ok(a, bad, vars)) && free_member_ok(view, bad, vars),
        Ty::Tuple(xs) => xs.iter().all(|a| free_member_ok(a, bad, vars)),
        t if t.union_arms().is_some() => t.union_arms().is_some_and(|xs| xs.iter().all(|a| free_member_ok(a, bad, vars))),
        Ty::Array(e) => free_member_ok(e, bad, vars),
        Ty::Tagged { payload, .. } => free_member_ok(payload, bad, vars),
        // [free-union] A member that is an arm of a named union keeps its tag (`Good Int`); a
        // user qualifier is erased, so the tag is what names its variant.
        Ty::Qualified { quals, base } => tag_name(quals).is_some() && free_member_ok(base, bad, vars),
        // A generic struct's own type parameter: its arguments are checked where it is used.
        Ty::Var(_) => vars,
        _ => false,
    }
}

/// The name a qualified member's variant takes: its first qualifier, where every qualifier is a
/// plain user one (no borrow, no `Mut`, no arguments or links).
fn tag_name(quals: &[salvo_core::types::Qual]) -> Option<&str> {
    let plain = |q: &salvo_core::types::Qual| q.args.is_empty() && q.links.is_empty() && !q.effect && !matches!(q.name.as_str(), "Mut" | "Linear" | "linear" | "once" | "lent") && !salvo_core::types::is_proj_name(&q.name);
    if quals.is_empty() || !quals.iter().all(plain) {
        return None;
    }
    Some(salvo_core::typekey::plain(&quals[0].name))
}

/// [rs-free-enum] The type variables `ts` name, in order of first appearance.
fn vars_in(ts: &[Ty]) -> Vec<String> {
    fn walk(t: &Ty, out: &mut Vec<String>) {
        match t.flat_view() {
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
fn vars_of(ts: &[Ty]) -> Vec<Ty> {
    vars_in(ts).into_iter().map(Ty::Var).collect()
}

/// The identifier a member contributes to a name, and whether it is the member's own name
/// (nothing mangled, no arguments).
fn member_label(t: &Ty) -> (String, bool) {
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
        Ty::Inst { key, args, .. } if !key.is_empty() => {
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

/// [rs-free-enum] The name of the enum of the free member set `members` and
/// its variant names (one per member, named by the member), or `None` when the
/// set cannot be an enum.
fn free_names(members: &[Ty], bad: &HashSet<String>, tables: &UnionTables) -> Option<(String, Vec<String>)> {
    // [free-union] A member that is a whole union of one arm is its payload, marked with its
    // declaration: it may be one when the payload may, and is named by the declaration.
    let payload = |m: &Ty| match salvo_core::ir::unions::member_decl(m, tables) {
        Some(_) => m.strip_quals().clone(),
        None => m.clone(),
    };
    if members.len() < 2 || !members.iter().all(|m| free_member_ok(&payload(m), bad, true)) {
        return None;
    }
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
    Some((name, variants))
}

/// Whether a declaration may be an enum, decided on the declaration alone
/// so every program (and the host project's ABI files) agrees: not
/// `Option`, two or more arms, tags that name distinct
/// variants, no literal arm, and no `Mut`-armed declaration with an arm it
/// writes as a projection. A root-generic union (`Text(l)`) is an enum
/// generic over its arms. An instance's arguments never decide: a `Mut`
/// argument is a variant holding a borrow (`Result<&'a mut Chunks, E>`).
fn representable(u: &IrUnion) -> bool {
    let rt = runtime_arms(u);
    let mut seen = HashSet::new();
    !u.option
        && rt.len() >= 2
        && u.decl_payloads.len() == u.arms.len()
        && rt.iter().all(|a| !a.tag.is_empty() && seen.insert(crate::emit::rs_ident(&a.tag)))
        && rt.iter().all(|a| !salvo_core::literal::mentions_lit(&a.decl_payload))
        // A declaration with `Mut` arms holds them owned and is lent as its
        // lent enum of its arms' borrows (`Enums::mut_armed`), which needs
        // every arm to have a borrow of its own: an arm the declaration
        // itself writes as a projection has none.
        && !(u.decl_borrowed && u.decl_payloads.iter().any(lends_proj))
}

/// [rs-union-enum] One variant of a union's enum: a run-time arm.
struct RuntimeArm {
    tag: String,
    payload: Ty,
    decl_payload: Ty,
    /// The arm is a base's literals.
    literal: bool,
}

/// [rs-union-enum] [type-union-arm-identity] [lit-subset] The run-time arms of `u`, in order: its
/// arms, except that a base's literal arms are one arm, where the first of them is, holding the
/// base and named by it (`Str`). Such a name taken by another arm is numbered (`Str_2`).
fn runtime_arms(u: &IrUnion) -> Vec<RuntimeArm> {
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
        let taken = |out: &[RuntimeArm], t: &str| out.iter().enumerate().any(|(j, x)| j != i && crate::emit::rs_ident(&x.tag) == crate::emit::rs_ident(t));
        let mut n = 2;
        let base = out[i].tag.clone();
        while taken(&out, &out[i].tag) {
            out[i].tag = format!("{base}_{n}");
            n += 1;
        }
    }
    out
}

/// [rs-union-recursive] Whether `t` holds a value of the union `key` inline: directly, in a
/// tuple, an optional or a struct's arguments; not behind a container's or a function's
/// indirection, which already has a size.
fn mentions_key(t: &Ty, key: &str) -> bool {
    match t.union_form() {
        UnionForm::One(Ty::Inst { key: k, args, view }) => k == key || args.iter().any(|a| mentions_key(a, key)) || (view.union_arms().is_some() && mentions_key(view, key)),
        UnionForm::One(Ty::Named { name, args, .. }) => {
            let container = matches!(salvo_core::typekey::plain(name), "List" | "Map" | "Set" | "Deque" | "SortedSet" | "SortedMap" | "Heap" | "Pool");
            name == key || (!container && args.iter().any(|a| mentions_key(a, key)))
        }
        UnionForm::Arms(xs) | UnionForm::One(Ty::Tuple(xs)) => xs.iter().any(|a| mentions_key(a, key)),
        UnionForm::One(Ty::Qualified { base, .. }) => mentions_key(base, key),
        UnionForm::One(Ty::Tagged { payload, .. }) => mentions_key(payload, key),
        _ => false,
    }
}

/// [rs-free-enum] A free member with its borrows taken off (`Mut`, projection, `ref`), the plain
/// tags it carries kept.
fn bare_borrow(t: &Ty) -> Ty {
    match t {
        Ty::Qualified { quals, base } => {
            let kept: Vec<salvo_core::types::Qual> = quals.iter().filter(|q| !(q.name == "Mut" || q.name == "ref" || q.name == super::LENT || salvo_core::types::is_proj_name(&q.name))).cloned().collect();
            let inner = bare_borrow(base);
            if kept.is_empty() { inner } else { Ty::Qualified { quals: kept, base: Box::new(inner) } }
        }
        other => other.clone(),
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
        Enums { tags: HashMap::from([("Number".to_string(), vec!["Int".to_string(), "Long".to_string()])]), mut_armed: HashSet::new(), lent_shapes: Vec::new(), boxed: HashSet::new(), ..Enums::default() }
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
    /// [rs-union-enum] [lit-subset] A base's literals are one variant, where the first of them
    /// is, named by the base; a tag spelled like the base numbers it.
    #[test]
    fn a_literal_arm_before_and_after_a_tag_maps_to_its_runtime_variant() {
        use salvo_core::ir::unions::IrArm;
        let lit = |v: &str| IrArm { tag: format!("{v:?}"), payload: Ty::Lit(salvo_syntax::ast::TypeLit::Str(v.to_string())), marked: false, unit: false, literal: true };
        let arm = |t: &str, p: &str| IrArm { tag: t.to_string(), payload: Ty::named(p), marked: false, unit: false, literal: false };
        let union = |arms: Vec<IrArm>| {
            let decl_payloads = arms.iter().map(|a| a.payload.clone()).collect();
            IrUnion { key: "U".to_string(), name: "U".to_string(), args: Vec::new(), arms, params: Vec::new(), decl_payloads, recursive: false, positional_only: false, borrowed: false, option: false, decl_borrowed: false }
        };
        let tags = |u: &IrUnion| runtime_arms(u).into_iter().map(|a| (a.tag, a.payload.to_string())).collect::<Vec<_>>();
        let u = union(vec![lit("x"), arm("Fst", "Int"), lit("y"), arm("Snd", "Int")]);
        assert_eq!(tags(&u), [("Str".to_string(), "Str".to_string()), ("Fst".to_string(), "Int".to_string()), ("Snd".to_string(), "Int".to_string())]);
        assert!(representable(&u));
        let u = union(vec![arm("Snd", "Int"), arm("Str", "Bool"), lit("x")]);
        assert_eq!(tags(&u)[2].0, "Str_2");
        // [literal-other] An arm over the literals' base joins their run-time arm (`Other Str`):
        // its variant is that arm; with two such arms none joins.
        let u = union(vec![lit("a"), arm("Other", "Str"), arm("Fst", "Int")]);
        assert_eq!(tags(&u), [("Other".to_string(), "Str".to_string()), ("Fst".to_string(), "Int".to_string())]);
        let u = union(vec![lit("a"), arm("Str", "Str"), arm("Fst", "Int")]);
        assert_eq!(tags(&u), [("Str".to_string(), "Str".to_string()), ("Fst".to_string(), "Int".to_string())]);
        let u = union(vec![lit("a"), arm("Ok", "Str"), arm("Err", "Str")]);
        assert_eq!(tags(&u).len(), 3);
        // The joiner written before its literals is their variant, at its own place.
        let u = union(vec![arm("Other", "Str"), lit("a"), lit("b"), arm("Fst", "Int")]);
        assert_eq!(tags(&u), [("Other".to_string(), "Str".to_string()), ("Fst".to_string(), "Int".to_string())]);
        // Two untagged arms over the base: neither joins, the literals are a variant of their own.
        let u = union(vec![lit("a"), arm("Str", "Str"), arm("Str", "Str")]);
        assert_eq!(tags(&u).len(), 3);
    }

    /// [rs-free-enum] [free-union] Members that are tagged arms of a named union (`Good Int | Bad
    /// Int`) are variants named by their tags, where two share a payload type.
    #[test]
    fn tagged_members_take_their_tags_as_variant_names() {
        let tagged = |t: &str| Ty::Qualified { quals: vec![salvo_core::types::Qual { name: t.to_string(), args: Vec::new(), links: Vec::new(), effect: false }], base: Box::new(Ty::named("Int")) };
        let tables = UnionTables::default();
        let (_, variants) = free_names(&[Ty::named("Timeout"), tagged("Good"), tagged("Bad")], &HashSet::new(), &tables).expect("a free enum");
        assert_eq!(variants, ["Timeout", "Good", "Bad"]);
        let borrowed = Ty::Qualified { quals: vec![salvo_core::types::Qual { name: "proj".to_string(), args: Vec::new(), links: Vec::new(), effect: false }], base: Box::new(Ty::named("Str")) };
        assert!(free_names(&[Ty::named("Timeout"), borrowed], &HashSet::new(), &tables).is_none());
        let lent = Ty::Qualified { quals: vec![salvo_core::types::Qual { name: "lent".to_string(), args: Vec::new(), links: Vec::new(), effect: false }], base: Box::new(Ty::named("Str")) };
        assert!(free_names(&[Ty::named("Timeout"), lent], &HashSet::new(), &tables).is_none());
    }

    /// [rs-free-enum] A generic struct's own type parameter in a field does not make the struct
    /// one a free enum cannot hold (its arguments are checked where it is a member); a variable
    /// as a member itself does.
    #[test]
    fn a_type_parameter_is_a_fine_field_but_no_member() {
        let bad = HashSet::new();
        assert!(free_member_ok(&Ty::Var("T".to_string()), &bad, true));
        assert!(!free_member_ok(&Ty::Var("T".to_string()), &bad, false));
        assert!(!free_member_ok(&Ty::named_plain("List", vec![Ty::Var("T".to_string())]), &bad, false));
    }

    /// [rs-free-enum] A row that grows in a generic fn (`E | Timeout`) is an enum generic over its
    /// variables, in the order the members name them.
    #[test]
    fn a_member_set_naming_a_variable_is_a_generic_enum() {
        let members = [Ty::Var("E".to_string()), Ty::named("Timeout")];
        let (name, variants) = free_names(&members, &HashSet::new(), &UnionTables::default()).expect("a free enum");
        assert_eq!((name.as_str(), variants.as_slice()), ("Free_E_Timeout", ["E".to_string(), "Timeout".to_string()].as_slice()));
        assert_eq!(vars_in(&[Ty::named_plain("List", vec![Ty::Var("B".to_string())]), Ty::Var("A".to_string()), Ty::Var("B".to_string())]), ["B", "A"]);
    }

    /// [rs-free-enum] Two different member sets never share an enum name: a `_` inside a member's
    /// name, or a tag, makes the name carry the hash of the members as written.
    #[test]
    fn two_different_sets_have_two_names() {
        let bad = HashSet::new();
        let tables = UnionTables::default();
        let name = |ms: &[Ty]| free_names(ms, &bad, &tables).map(|(n, _)| n).unwrap_or_default();
        let (ab, c, a, bc) = (Ty::named("A_B"), Ty::named("C"), Ty::named("A"), Ty::named("B_C"));
        assert_ne!(name(&[ab.clone(), c.clone()]), name(&[a.clone(), bc]));
        assert_eq!(name(&[a.clone(), c.clone()]), "Free_A_C");
        let tagged = Ty::Tagged { tag: "T".to_string(), payload: Box::new(a.clone()) };
        assert_ne!(name(&[tagged, c.clone()]), name(&[a, c]));
    }
}
