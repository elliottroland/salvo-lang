//! [union-variance] The variance of a generic struct's type parameters, derived from how
//! its fields use them.
//!
//! A parameter is **covariant** when every field that mentions it only reads
//! it by value (bare, in a tuple, an array, a union arm, a covariant
//! parameter of another type, a function's result), **contravariant** when it
//! only appears as a function's parameter, and **invariant** otherwise: under a
//! `Mut`, in a type whose variance is not known (a type alias, a struct
//! whose own derivation is still running, a std type the compiler cannot
//! read and does not list in [`salvo_syntax::known::COVARIANT`]), in an
//! identity slot, in a qualifier's argument, or in an effect row. The
//! default for what is not derivable is invariant.
//!
//! A subset of a union passes where a wider subset of its ceiling is wanted
//! through a covariant position and never through an invariant one
//! ([`crate::types::covariant_fits`]).

use std::collections::{HashMap, HashSet};

use salvo_syntax::ast::{SlotDecl, Type, TypeRef};
use salvo_syntax::known;

use crate::program::Symbols;
use crate::resolve::Resolution;
use crate::types::Variance;

/// Derives the variances of every generic struct of `structs`, by key.
pub fn derive<'p>(symbols: &Symbols<'p>, resolution: &Resolution<'p>) -> HashMap<String, Vec<Variance>> {
    let mut done: HashMap<String, Vec<Variance>> = HashMap::new();
    let mut busy: HashSet<String> = HashSet::new();
    let mut cx = Cx { symbols, resolution, done: &mut done, busy: &mut busy };
    for name in symbols.structs.keys() {
        derive_one(name, &mut cx);
    }
    done
}

/// What a use says about a parameter: `None` where it does not occur.
type Use = Option<Variance>;

struct Cx<'a, 'p> {
    symbols: &'a Symbols<'p>,
    resolution: &'a Resolution<'p>,
    done: &'a mut HashMap<String, Vec<Variance>>,
    busy: &'a mut HashSet<String>,
}

/// The variances of the struct keyed `name` (a declaration's key, so a program's own `Map` is
/// not std's). `None` while its own derivation is running.
fn derive_one(name: &str, cx: &mut Cx) -> Option<Vec<Variance>> {
    if let Some(v) = cx.done.get(name) {
        return Some(v.clone());
    }
    let decl = *cx.symbols.structs.get(name)?;
    if !cx.busy.insert(name.to_string()) {
        return None;
    }
    let variances: Vec<Variance> = decl
        .generics
        .iter()
        .map(|g| {
            if decl.effect_generics.iter().any(|e| e.name == g.name) {
                return Variance::Inv;
            }
            let mut used: Use = None;
            for slot in &decl.fn_slots {
                let mentioned = match slot {
                    SlotDecl::One(s) => mentions(&g.name, &s.ty),
                    SlotDecl::Group(t) => type_ref_mentions(&g.name, t),
                    SlotDecl::Root(_) => false,
                };
                if mentioned {
                    used = join(used, Some(Variance::Inv));
                }
            }
            for field in &decl.fields {
                if let Some(ty) = &field.ty {
                    used = join(used, occurs(&g.name, ty, cx));
                }
            }
            // A parameter no field mentions says nothing about what it stands for: invariant.
            used.unwrap_or(Variance::Inv)
        })
        .collect();
    cx.busy.remove(name);
    cx.done.insert(name.to_string(), variances.clone());
    Some(variances)
}

fn join(a: Use, b: Use) -> Use {
    match (a, b) {
        (None, x) | (x, None) => x,
        (Some(x), Some(y)) if x == y => Some(x),
        _ => Some(Variance::Inv),
    }
}

/// The use of a parameter inside a position of variance `outer`.
fn compose(outer: Variance, inner: Use) -> Use {
    let inner = inner?;
    Some(match (outer, inner) {
        (Variance::Inv, _) | (_, Variance::Inv) => Variance::Inv,
        (Variance::Co, v) => v,
        (Variance::Contra, Variance::Co) => Variance::Contra,
        (Variance::Contra, Variance::Contra) => Variance::Co,
    })
}

fn flip(u: Use) -> Use {
    compose(Variance::Contra, u)
}

fn invariant_if_mentioned(g: &str, ty: &Type) -> Use {
    mentions(g, ty).then_some(Variance::Inv)
}

fn type_ref_mentions(g: &str, t: &TypeRef) -> bool {
    t.name.name == g || t.args.iter().chain(&t.value_args).any(|a| mentions(g, a))
}

/// Whether the parameter is written anywhere in the type.
fn mentions(g: &str, ty: &Type) -> bool {
    match ty {
        Type::Named { qualifiers, base } => type_ref_mentions(g, base) || qualifiers.iter().any(|q| type_ref_mentions(g, q)),
        Type::QualifiedGroup { qualifiers, base, .. } => qualifiers.iter().any(|q| type_ref_mentions(g, q)) || mentions(g, base),
        Type::Union { arms, .. } => arms.iter().any(|a| mentions(g, a)),
        Type::Marked { inner, .. } | Type::Spread { inner, .. } | Type::Nullable { inner, .. } => mentions(g, inner),
        Type::Tuple { elems, .. } => elems.iter().any(|a| mentions(g, a)),
        Type::Array { elem, .. } => mentions(g, elem),
        Type::Fn { params, ret, effects, .. } => {
            params.iter().any(|a| mentions(g, a)) || mentions(g, ret) || effects.iter().flatten().any(|e| matches!(e, salvo_syntax::ast::EffectRef::Effect(t) if type_ref_mentions(g, t)))
        }
        Type::QualifiedLiteral { .. } | Type::Literal { .. } | Type::StructArm { .. } => false,
    }
}

/// How the type uses the parameter `g`.
fn occurs(g: &str, ty: &Type, cx: &mut Cx) -> Use {
    match ty {
        Type::Named { qualifiers, base } => {
            // A claim that names the parameter, or any `Mut` above it, may
            // write through it.
            if qualifiers.iter().any(|q| type_ref_mentions(g, q)) || (qualifiers.iter().any(|q| q.name.name == "Mut") && mentions(g, ty)) {
                return Some(Variance::Inv);
            }
            named_use(g, base, cx)
        }
        Type::QualifiedGroup { qualifiers, base, .. } => {
            if qualifiers.iter().any(|q| type_ref_mentions(g, q)) || (qualifiers.iter().any(|q| q.name.name == "Mut") && mentions(g, base)) {
                return Some(Variance::Inv);
            }
            occurs(g, base, cx)
        }
        Type::Union { arms, .. } => arms.iter().fold(None, |acc, a| join(acc, occurs(g, a, cx))),
        Type::Marked { inner, .. } | Type::Nullable { inner, .. } => occurs(g, inner, cx),
        Type::Spread { .. } => invariant_if_mentioned(g, ty),
        Type::Tuple { elems, .. } => elems.iter().fold(None, |acc, a| join(acc, occurs(g, a, cx))),
        Type::Array { elem, .. } => occurs(g, elem, cx),
        Type::Fn { params, ret, effects, .. } => {
            if effects.iter().flatten().any(|e| matches!(e, salvo_syntax::ast::EffectRef::Effect(t) if type_ref_mentions(g, t))) {
                return Some(Variance::Inv);
            }
            let from_params = params.iter().fold(None, |acc, p| join(acc, flip(occurs(g, p, cx))));
            join(from_params, occurs(g, ret, cx))
        }
        Type::QualifiedLiteral { .. } | Type::Literal { .. } | Type::StructArm { .. } => None,
    }
}

fn named_use(g: &str, base: &TypeRef, cx: &mut Cx) -> Use {
    if base.name.name == g && base.args.is_empty() {
        return Some(Variance::Co);
    }
    // The declaration the written name means, by key: a type the names do not resolve to a
    // declaration (an alias, an effect, an unknown name) is invariant.
    let key = cx
        .resolution
        .names
        .written(base)
        .and_then(|w| cx.resolution.names.meaning(w).key(cx.symbols))
        .map(str::to_string);
    if base.value_args.iter().any(|a| mentions(g, a)) {
        return Some(Variance::Inv);
    }
    let mut used: Use = None;
    for (i, arg) in base.args.iter().enumerate() {
        let inner = occurs(g, arg, cx);
        if inner.is_none() {
            continue;
        }
        let position = match &key {
            Some(key) => param_variance(key, i, cx),
            None => Variance::Inv,
        };
        used = join(used, compose(position, inner));
    }
    used
}

/// The variance of parameter `i` of the type a written name means: the std
/// allow-list, else the derivation of a struct of that name, else invariant.
fn param_variance(name: &str, i: usize, cx: &mut Cx) -> Variance {
    if let Some(c) = known::COVARIANT.iter().find(|c| c.name == name) {
        return if c.covariant.contains(&i) { Variance::Co } else { Variance::Inv };
    }
    match derive_one(name, cx) {
        Some(v) => v.get(i).copied().unwrap_or(Variance::Inv),
        None => Variance::Inv,
    }
}
