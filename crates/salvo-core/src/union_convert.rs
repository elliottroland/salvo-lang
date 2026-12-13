//! [union-convert] Rebuilding a union value as another union: the arm each source arm
//! enters, found by tag.
//!
//! A conversion across two ceilings (`Plain` into `Key`, a `Result` into a `Result` of
//! other arguments) is a rebuild: each arm of the source maps to the arm of the target
//! with the same tag, or, for an auto-tagged arm with no arm of its tag, to the one arm
//! its value lifts into. Only the arms the source's own type holds count; an arm that
//! is itself a named union maps as one arm. Two arms of one tag over different payloads
//! convert their payloads with the same rule, recursively, or are an error.

use crate::types::{converts_into, no_rebuild, Ty};

/// How one union value is rebuilt as another, in runtime arms ([`Ty::runtime_view`]):
/// `arms[i]` is the target arm source arm `i` enters (`None` for an arm the source's
/// type does not hold), and `inner[i]` the payload's own rebuild where the payload
/// changes representation on the way (`Err ParseError` into `Err (ParseError | HttpError)`).
#[derive(Clone, Debug, PartialEq)]
pub struct Rebuild {
    pub from: Ty,
    pub to: Ty,
    pub arms: Vec<Option<usize>>,
    pub inner: Vec<Option<Box<Rebuild>>>,
}

impl Rebuild {
    /// The same rebuild over other types (the IR's erased ones), arm maps unchanged.
    pub fn map_types(&self, f: &impl Fn(&Ty) -> Ty) -> Rebuild {
        Rebuild {
            from: f(&self.from),
            to: f(&self.to),
            arms: self.arms.clone(),
            inner: self.inner.iter().map(|r| r.as_ref().map(|r| Box::new(r.map_types(f)))).collect(),
        }
    }

    /// Whether any arm's payload is rebuilt too.
    pub fn has_inner(&self) -> bool {
        self.inner.iter().any(Option::is_some)
    }
}

/// Why a union does not convert.
#[derive(Clone, Debug, PartialEq)]
pub enum Fault {
    /// An arm of the source has no arm of the target to enter.
    NoTarget { arm: Ty },
    /// An arm of the source enters several arms of the target, none the most specific.
    Several { arm: Ty, targets: Vec<Ty> },
    /// An arm enters the arm of its tag, whose payload its own payload does not convert to.
    Payload { arm: Ty, to: Ty },
    /// An arm would enter a named union that is one arm of the target, where it is no arm of
    /// its own or is told apart from another only by its tag.
    Nested { arm: Ty, held: Ty },
    /// Two arms that share one runtime arm of the source (literals and their base) enter
    /// different arms of the target.
    Split { a: Ty, b: Ty },
}

/// The runtime arms of a union type, each with whether the type holds it.
fn runtime_arms(t: &Ty) -> Vec<(Ty, bool)> {
    match t.strip_quals() {
        s @ Ty::Subset { ceiling, arms, .. } if arms.len() >= 2 && !s.is_option() => (0..ceiling.info.arms.len()).map(|i| (ceiling.arm_ty(i), arms.contains(i))).collect(),
        // [union-nominal] A one-arm union (`type Code = Code Int`) is one value of its own
        // type, never its tag: it enters the member it is.
        s @ Ty::Subset { ceiling, .. } if ceiling.info.arms.len() == 1 && !s.is_option() => vec![(s.clone(), true)],
        other => other.value_arms().into_iter().map(|a| (a.clone(), true)).collect(),
    }
}

/// The payload an arm carries: what its tag is over, or the arm's own type.
fn payload(arm: &Ty) -> &Ty {
    match arm.strip_quals() {
        Ty::Tagged { payload, .. } => payload,
        _ => arm,
    }
}

fn is_tagged(arm: &Ty) -> bool {
    matches!(arm.strip_quals(), Ty::Tagged { .. })
}

/// [union-arm-entry] For a rebuild of `from` into `to` that left `arm` with nowhere to go: the
/// arm to name instead, and the type to suggest. A tagged arm whose payload `to` takes (`Ok
/// Json.Number` into `Json`) is not the one in the way when another arm has neither a tag nor a
/// payload `to` takes (`Err E`); that arm is named, and where `from` is an instance of a
/// generic union whose argument is that payload, the instance over `to` is suggested
/// (`Result<Json, E>`).
pub fn homeless_arm(from: &Ty, to: &Ty, arm: &Ty) -> (Ty, Option<Ty>) {
    let fits = |a: &Ty| is_tagged(a) && converts_into(payload(a), to);
    if !fits(arm) {
        return (arm.clone(), None);
    }
    let fa = runtime_arms(from);
    let ta = runtime_arms(to);
    let homeless = fa.iter().filter(|(_, held)| *held).map(|(f, _)| f).find(|f| {
        let tag = f.arm_tag();
        let by_tag = tag.is_some() && ta.iter().any(|(g, h)| *h && g.arm_tag() == tag);
        !by_tag && !fits(f) && !ta.iter().any(|(g, h)| *h && converts_into(f, g))
    });
    let Some(named) = homeless else { return (arm.clone(), None) };
    let suggest = match from.strip_quals() {
        Ty::Subset { ceiling, .. } => {
            let have = payload(arm).strip_quals();
            let positions: Vec<usize> = ceiling.args.iter().enumerate().filter(|(_, a)| a.strip_quals() == have).map(|(i, _)| i).collect();
            match positions[..] {
                [i] => {
                    let mut args = ceiling.args.clone();
                    args[i] = to.clone();
                    Some(Ty::subset(crate::types::Ceiling::new(ceiling.info.clone(), args), crate::union_model::ArmSet::all(ceiling.info.arms.len())))
                }
                _ => None,
            }
        }
        _ => None,
    };
    let suggest = suggest.filter(|t| converts_into(from, t) || rebuild(from, t).is_ok());
    (named.clone(), suggest)
}

/// Whether two types are sets of different ceilings: the conversion this module owns.
pub fn across_ceilings(a: &Ty, b: &Ty) -> bool {
    if row_widening(a, b) {
        return true;
    }
    match (a.strip_quals(), b.strip_quals()) {
        // A value of a named union that is an arm of the target enters that arm whole: a lift,
        // not a rebuild.
        // [option-arms] An `Option` converts as the flat optional it erases to.
        // [lit-subset] A set of literals is no named union: it converts by its literals.
        (sa @ Ty::Subset { ceiling: x, arms: ha, .. }, sb @ Ty::Subset { ceiling: y, arms: hb, .. }) if !sa.is_option() && !sb.is_option() && !sa.is_lit_set() && !sb.is_lit_set() => {
            x.key != y.key && ha.len() >= 2 && hb.len() >= 2 && !b.value_arms().iter().any(|t| matches!(t.strip_quals(), Ty::Subset { ceiling: c, .. } if c.key == x.key))
        }
        _ => false,
    }
}

/// [free-widen] Whether `a` and `b` are two instances of one named union whose row argument
/// widens: the same arms, the row's members a subset of the other's (`Result<Int, A | B>` into
/// `Result<Int, A | B | C>`, or `Result<Int, A>` into `Result<Int, A | B>`), every other argument
/// agreeing. The instances are different types at run time (a free union is one type per member
/// set), so the value is rebuilt, as a conversion across two ceilings is. A value that holds one
/// arm only is not rebuilt as a whole: its arm's payload is (`Ty::Subset` of one arm lifts as a tag).
pub fn row_widening(a: &Ty, b: &Ty) -> bool {
    let (Ty::Subset { ceiling: x, arms: held, .. }, Ty::Subset { ceiling: y, .. }) = (a.strip_quals(), b.strip_quals()) else { return false };
    // [lit-subset] A set of literals has no row.
    if a.strip_quals().is_lit_set() || b.strip_quals().is_lit_set() {
        return false;
    }
    if x.key != y.key || x.args.len() != y.args.len() || held.len() < 2 || x == y || a.strip_quals().is_option() {
        return false;
    }
    let members = |t: &Ty| -> Vec<Ty> {
        match t {
            Ty::Free { members, .. } => members.clone(),
            other => vec![other.clone()],
        }
    };
    let mut widened = false;
    for (p, q) in x.args.iter().zip(&y.args) {
        if p == q {
            continue;
        }
        if crate::types::mentions_var(p) || crate::types::mentions_var(q) || !matches!(q, Ty::Free { .. }) || matches!(p, Ty::Never | Ty::Unknown) {
            return false;
        }
        let (have, want) = (members(p), members(q));
        if have.len() >= want.len() || !have.iter().all(|m| want.contains(m)) {
            return false;
        }
        widened = true;
    }
    widened
}

/// Whether every arm a union holds carries a payload that is copied for free (a scalar): a
/// rebuild of such a value takes nothing its source still owns. A literal arm is its base.
pub fn payloads_free(t: &Ty) -> bool {
    t.value_arms().iter().all(|a| crate::types::moves_for_free(a.untag()))
}

/// Whether a conversion of `a` into `b` is a rebuild that pairs arms by tag: across two
/// ceilings. A structural re-wrap pairs arms by identity (`Checker::rewrap_arms`).
pub fn rebuilds(a: &Ty, b: &Ty) -> bool {
    across_ceilings(a, b)
}

/// [union-convert] The rebuild of a value of union type `from` as union type `to`.
pub fn rebuild(from: &Ty, to: &Ty) -> Result<Rebuild, Fault> {
    let fa = runtime_arms(from);
    let ta = runtime_arms(to);
    let mut arms = Vec::with_capacity(fa.len());
    let mut inner_conv: Vec<Option<Box<Rebuild>>> = Vec::with_capacity(fa.len());
    for (f, held) in &fa {
        if !held {
            arms.push(None);
            inner_conv.push(None);
            continue;
        }
        let tag = f.arm_tag();
        let key = |t: &Ty| t.clone().remove_quals(&std::collections::HashSet::from(["Mut".to_string()]));
        let same: Vec<usize> = ta.iter().enumerate().filter(|(_, (g, h))| *h && tag.is_some() && g.arm_tag() == tag).map(|(j, _)| j).collect();
        // [union-nominal] A named union enters the arm that is that union, before any arm that
        // shares its tag (`Count` into `Count | Other`, both `Num Int`).
        let own: Vec<usize> = ta.iter().enumerate().filter(|(_, (g, h))| *h && g.strip_quals().is_set() && key(g) == key(f)).map(|(j, _)| j).collect();
        let same = if own.len() == 1 { own } else { same };
        let (j, have, want) = match same[..] {
            [j] => (j, payload(f), payload(&ta[j].0)),
            [_, _, ..] => return Err(Fault::Several { arm: f.clone(), targets: same.iter().map(|&j| ta[j].0.clone()).collect() }),
            [] if is_tagged(f) => return Err(Fault::NoTarget { arm: f.clone() }),
            [] => {
                // An arm whose type takes the value comes first, as a lift picks it; a tagged
                // arm by its payload only where none does.
                let direct: Vec<usize> = ta.iter().enumerate().filter(|(_, (g, h))| *h && !g.is_unknown() && !is_tagged(g) && converts_into(f, g)).map(|(j, _)| j).collect();
                let cands: Vec<usize> = if direct.is_empty() {
                    ta.iter()
                        .enumerate()
                        .filter(|(_, (g, h))| *h && !g.is_unknown() && (converts_into(f, g) || is_tagged(g) && converts_into(f, payload(g))))
                        .map(|(j, _)| j)
                        .collect()
                } else {
                    direct
                };
                let types: Vec<&Ty> = ta.iter().map(|(g, _)| g).collect();
                let picked = match cands[..] {
                    [] => return Err(Fault::NoTarget { arm: f.clone() }),
                    [j] => j,
                    _ => match crate::check::most_specific_arm(&types, &cands) {
                        Ok(j) => j,
                        Err(()) => return Err(Fault::Several { arm: f.clone(), targets: cands.iter().map(|&j| ta[j].0.clone()).collect() }),
                    },
                };
                // An arm that lifts into a named union held as one arm of the target enters
                // it wrapped in that union, which a backend builds from the shapes: only an
                // arm of that union itself, and one that nothing else there tells apart only
                // by its tag.
                let held = &ta[picked].0;
                // [union-claim-arm] A claimed arm entering an arm of the same claims over another
                // type rebuilds its payload, as a tagged arm does (`Good A` into `Good AnyABC`).
                let claims = |t: &Ty| {
                    let mut names: Vec<String> = key(t).quals().iter().map(|q| q.name.clone()).collect();
                    names.sort();
                    names
                };
                let claimed = |t: &Ty| !key(t).quals().is_empty() && !is_tagged(t.strip_quals());
                if claimed(f) && claimed(held) && claims(f) == claims(held) && key(held) != key(f) {
                    (picked, f.strip_quals(), held.strip_quals())
                } else if held.strip_quals().is_set() && key(held) != key(f) {
                    let inner: Vec<Ty> = held.strip_quals().value_arms().into_iter().cloned().collect();
                    let alike = |a: &Ty| !a.is_unit_tag() && !f.is_unit_tag() && a.untag() == f.untag();
                    if !inner.iter().any(|a| key(a) == key(f)) || inner.iter().filter(|a| alike(a)).count() > 1 {
                        return Err(Fault::Nested { arm: f.clone(), held: held.clone() });
                    }
                    arms.push(None);
                    inner_conv.push(None);
                    continue;
                } else {
                    (picked, payload(f), payload(&ta[picked].0))
                }
            }
        };
        let converted = if converts_into(have, want) && no_rebuild(have, want) {
            None
        } else if want.is_union_like() && (have.is_union_like() || converts_into(have, want)) {
            // [union-generic] A payload that is no union lifts into the union payload of the
            // same tag, as a lift does anywhere (`Good Int` into `Good (Int | Str)`).
            match rebuild(have, want) {
                Ok(r) => Some(Box::new(r)),
                Err(fault) => return Err(fault),
            }
        } else {
            return Err(Fault::Payload { arm: f.clone(), to: ta[j].0.clone() });
        };
        arms.push(Some(j));
        inner_conv.push(converted);
    }
    if from.strip_quals().has_none_arm() && !to.strip_quals().has_none_arm() {
        return Err(Fault::NoTarget { arm: Ty::none() });
    }
    // The map is over declared arms; a value is held in runtime arms, where literals of one
    // base share one arm (`literal::runtime_arm_map`), and so is each payload rebuild.
    let (fr, tr): (Vec<&Ty>, Vec<&Ty>) = (fa.iter().map(|(t, _)| t).collect(), ta.iter().map(|(t, _)| t).collect());
    let runtime = crate::literal::runtime_arm_map(&fr, &tr, &arms).map_err(|(a, b)| Fault::Split { a: fa[a].0.clone(), b: fa[b].0.clone() })?;
    let positions = crate::literal::runtime_positions(&fr);
    let mut inner_rt: Vec<Option<Box<Rebuild>>> = vec![None; runtime.len()];
    for (i, r) in inner_conv.into_iter().enumerate() {
        if let (Some(r), Some(&at)) = (r, positions.get(i)) {
            inner_rt[at].get_or_insert(r);
        }
    }
    Ok(Rebuild { from: from.clone(), to: to.clone(), arms: runtime, inner: inner_rt })
}

/// Whether a value of `from` converts to `to` by [`rebuild`].
pub fn converts(from: &Ty, to: &Ty) -> bool {
    rebuild(from, to).is_ok()
}
