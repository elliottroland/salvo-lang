//! [type-literal] [type-union-arm-identity] The runtime representation of literal
//! types (user decisions 2026-09-30).
//!
//! A literal type *is* its base type at run time. In a union, the literals of
//! one base collapse into one arm of that base, and the arms keep the order of
//! their first appearance:
//!
//! * `"A" | "B"` is a `Str`; `"A" | "B" | None` is a `Str?`.
//! * `"A" | "B" | Other Str` is still a `Str`: a non-literal arm whose base is
//!   the literals' base joins their arm — when it is the only such arm, since
//!   two of them (`Ok Str | Err Str | "A"`) are told apart by the wrapper's
//!   tag, and a literal cannot say which of them it would belong to.
//! * `"name" | 3 | "other" | Person` is `Str | Int | Person`.
//!
//! The checker reasons over the *declared* union — the literals are what
//! narrowing and exhaustiveness are about — and every table it hands a backend
//! is rewritten into these runtime arms at the end of checking
//! ([`runtime_arm`]), so a backend only ever sees collapsed types. One
//! definition, so the checker and both emitters cannot disagree.

use salvo_syntax::ast::{self, TypeLit};

use crate::types::Ty;
use crate::types::UnionForm;

/// How one declared value arm (non-`None`) maps into the runtime union.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Layout {
    /// For each declared value arm: its runtime arm index.
    to_runtime: Vec<usize>,
    /// The runtime value arms, in order.
    runtime: Vec<Ty>,
}

/// The base name a type erases to when it is a plain named type with no
/// arguments (qualifiers stripped): `Other Str` → `Str`.
fn plain_base(ty: &Ty) -> Option<&str> {
    match open_payload(ty).unwrap_or(ty).strip_quals() {
        Ty::Named { name, args, .. } if args.is_empty() => Some(name.as_str()),
        Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => None,
        _ => None,
    }
}

/// [literal-other] The payload of the open arm `Other Str` of a union of literals: the tag is
/// static, and the arm is its payload at run time.
pub fn open_payload(ty: &Ty) -> Option<&Ty> {
    match ty.strip_quals() {
        Ty::Tagged { tag, payload } if tag == salvo_syntax::known::OTHER_TAG => Some(payload),
        _ => None,
    }
}

/// [literal-other] The open arm among a union's arms, `Other Str` beside literals of `Str`:
/// its payload. `None` when no arm is `Other` over a base the union lists literals of.
pub fn open_arm<'a>(arms: &[&'a Ty]) -> Option<&'a Ty> {
    arms.iter().find_map(|a| {
        let payload = open_payload(a)?;
        let base = plain_base(payload)?;
        arms.iter().any(|b| arm_lit(b).is_some_and(|l| l.base() == base)).then_some(payload)
    })
}

/// [type-literal-qualified] The literal an arm holds, qualified or not:
/// `"port"` and `Short "port"` both hold `"port"`. A qualifier on a literal
/// erases like every qualifier [qual-erasure], so the value alone says which
/// arm it is, and a qualified literal collapses into its base exactly as a
/// bare one does (user decision 2026-10-20, the CLI design record round 2 Q1).
pub fn arm_lit(ty: &Ty) -> Option<&TypeLit> {
    match ty.strip_quals() {
        Ty::Lit(l) => Some(l),
        // [tag-erasure] A tag arm is told apart by its tag: `Good "a" |
        // Bad "b"` is two arms, where `Ok "a" | Err "b"` read as the one
        // `Str` it erased to.
        Ty::Tagged { .. } => None,
        Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => None,
        _ => None,
    }
}

/// [type-literal-qualified] A literal a union lists twice under different
/// qualifiers (`Short "port" | "port"`): the value cannot tell the two arms
/// apart, so the union is refused. The literal and the two arms, in order.
pub fn literal_conflict(value_arms: &[&Ty]) -> Option<(TypeLit, Ty, Ty)> {
    for (i, a) in value_arms.iter().enumerate() {
        let Some(la) = arm_lit(a) else { continue };
        for b in &value_arms[i + 1..] {
            if arm_lit(b) == Some(la) && a.quals() != b.quals() {
                return Some((la.clone(), (*a).clone(), (*b).clone()));
            }
        }
    }
    None
}

fn layout(value_arms: &[&Ty]) -> Layout {
    // The bases that have literals, and how many non-literal arms share each.
    let lit_bases: Vec<&str> = value_arms.iter().filter_map(|a| arm_lit(a).map(|l| l.base())).collect();
    let joiners = |base: &str| {
        value_arms
            .iter()
            .filter(|a| arm_lit(a).is_none() && plain_base(a) == Some(base))
            .count()
    };
    let mut runtime: Vec<Ty> = Vec::new();
    // Runtime arm index per collapsed base.
    let mut base_slot: Vec<(&str, usize)> = Vec::new();
    let mut to_runtime = Vec::with_capacity(value_arms.len());
    for arm in value_arms {
        let base = match arm_lit(arm) {
            Some(l) => Some(l.base()),
            None => plain_base(arm).filter(|b| lit_bases.contains(b) && joiners(b) == 1),
        };
        match base {
            Some(b) => {
                if let Some((_, slot)) = base_slot.iter().find(|(n, _)| *n == b) {
                    to_runtime.push(*slot);
                    // A joining non-literal arm keeps its own spelling (and
                    // qualifiers, which erase) in the runtime union.
                    if arm_lit(arm).is_none() {
                        runtime[*slot] = collapse_ty(open_payload(arm).unwrap_or(arm));
                    }
                } else {
                    // A literal, qualified or not, is its plain base.
                    let ty = if arm_lit(arm).is_some() { Ty::named(b) } else { collapse_ty(open_payload(arm).unwrap_or(arm)) };
                    runtime.push(ty);
                    base_slot.push((b, runtime.len() - 1));
                    to_runtime.push(runtime.len() - 1);
                }
            }
            None => {
                runtime.push(collapse_ty(arm));
                to_runtime.push(runtime.len() - 1);
            }
        }
    }
    Layout { to_runtime, runtime }
}

/// Whether a type mentions a literal anywhere (the cheap test that lets
/// every other type through [`collapse_ty`] untouched).
pub fn mentions_lit(ty: &Ty) -> bool {
    match ty.walk_form() {
        UnionForm::One(Ty::Lit(_)) => true,
        UnionForm::Arms(arms) | UnionForm::One(Ty::Tuple(arms)) => arms.iter().any(mentions_lit),
        UnionForm::One(Ty::Named { args, .. }) => args.iter().any(mentions_lit),
        UnionForm::One(Ty::Qualified { base, .. }) => mentions_lit(base),
        UnionForm::One(Ty::Tagged { payload, .. }) => mentions_lit(payload),
        UnionForm::One(Ty::Array(e)) => mentions_lit(e),
        UnionForm::One(Ty::Fn { params, ret, .. }) => params.iter().any(mentions_lit) || mentions_lit(ret),
        UnionForm::One(Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. }) => false,
        _ => false,
    }
}

/// [type-literal] Whether a type mentions a literal written outside any declared union: a declared
/// union (`Cmd = "go" | Move Int`) is a type of its own wherever it is an argument, so its literal
/// arms are not mentioned here, where [`mentions_lit`] reads through it.
pub fn mentions_bare_lit(ty: &Ty) -> bool {
    if ty.strip_quals().is_set() {
        return false;
    }
    match ty.walk_form() {
        UnionForm::One(Ty::Lit(_)) => true,
        UnionForm::Arms(arms) | UnionForm::One(Ty::Tuple(arms)) => arms.iter().any(mentions_bare_lit),
        UnionForm::One(Ty::Named { args, .. }) => args.iter().any(mentions_bare_lit),
        UnionForm::One(Ty::Qualified { base, .. }) => mentions_bare_lit(base),
        UnionForm::One(Ty::Tagged { payload, .. }) => mentions_bare_lit(payload),
        UnionForm::One(Ty::Array(e)) => mentions_bare_lit(e),
        UnionForm::One(Ty::Fn { params, ret, .. }) => params.iter().any(mentions_bare_lit) || mentions_bare_lit(ret),
        _ => false,
    }
}

/// The runtime representation of a type: every literal becomes its base, and
/// every union collapses its literals as the module documentation says.
pub fn collapse_ty(ty: &Ty) -> Ty {
    // [union-model] The runtime representation of a subset is its ceiling's,
    // whose literal arms may be ones the subset does not hold.
    if matches!(ty, Ty::Subset { .. }) {
        let whole = ty.runtime_union();
        // The collapsed arms are the ceiling's runtime view, not a union built of new arms.
        return if mentions_lit(&whole) { collapse_ty(&whole) } else { ty.clone() };
    }
    if !mentions_lit(ty) {
        return ty.clone();
    }
    match ty.union_form() {
        UnionForm::One(Ty::Lit(l)) => Ty::named(l.base()),
        UnionForm::Arms(arms) => {
            let values: Vec<&Ty> = arms.iter().filter(|a| !a.is_none_ty()).collect();
            let has_none = values.len() < arms.len();
            let lay = layout(&values);
            let mut out = lay.runtime;
            if has_none {
                out.push(Ty::none());
            }
            Ty::union_of(out)
        }
        UnionForm::One(Ty::Named { .. }) => ty.map_named(collapse_ty),
        UnionForm::One(Ty::Qualified { quals, base }) => Ty::Qualified { quals: quals.clone(), base: Box::new(collapse_ty(base)) },
        // [tag-erasure] The payload's literals collapse inside the tag.
        UnionForm::One(Ty::Tagged { tag, payload }) => Ty::tagged(tag.clone(), collapse_ty(payload)),
        UnionForm::One(Ty::Tuple(elems)) => Ty::Tuple(elems.iter().map(collapse_ty).collect()),
        UnionForm::One(Ty::Array(e)) => Ty::Array(Box::new(collapse_ty(e))),
        UnionForm::One(Ty::Fn { params, ret, contract, effects }) => Ty::Fn {
            params: params.iter().map(collapse_ty).collect(),
            ret: Box::new(collapse_ty(ret)),
            contract: contract.clone(),
            effects: effects.clone(),
        },
        UnionForm::One(other @ (Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. })) => other.clone(),
        UnionForm::One(other) => other.clone(),
    }
}

/// [type-literal] The *widened* reading of a type with literals, for where
/// its base is expected: like [`collapse_ty`], but an arm that holds literals
/// is its plain base — the open arm's tag included, so `"A" | "B" |
/// Other Str` widens to `Str`. The widening rule is exactly this: a value of a
/// literal union is its runtime shape.
pub fn widen(ty: &Ty) -> Ty {
    if !mentions_lit(ty) {
        return ty.clone();
    }
    // A set of a ceiling widens to a view of the ceiling's runtime arms, not a union built of new ones.
    if matches!(ty, Ty::Subset { .. } | Ty::Free { .. }) {
        return widen_arms(ty);
    }
    widen_arms(ty)
}

/// [type-literal] [`widen`] for a type that is an argument of another: a declared union inside it
/// (`List<Cmd>`) stays itself, as it is no literal the argument wrote.
pub fn widen_written(ty: &Ty) -> Ty {
    if ty.strip_quals().is_set() || mentions_bare_lit(ty) {
        widen(ty)
    } else {
        ty.clone()
    }
}

fn widen_arms(ty: &Ty) -> Ty {
    match ty.union_form() {
        UnionForm::One(Ty::Lit(l)) => Ty::named(l.base()),
        UnionForm::Arms(arms) => {
            let values: Vec<&Ty> = arms.iter().filter(|a| !a.is_none_ty()).collect();
            let has_none = values.len() < arms.len();
            let lay = layout(&values);
            let mut out: Vec<Ty> = lay
                .runtime
                .iter()
                .enumerate()
                .map(|(r, t)| {
                    let has_lit = values
                        .iter()
                        .zip(&lay.to_runtime)
                        .any(|(a, at)| *at == r && arm_lit(a).is_some());
                    if has_lit {
                        t.strip_quals().clone()
                    } else {
                        t.clone()
                    }
                })
                .collect();
            if has_none {
                out.push(Ty::none());
            }
            Ty::union_of(out)
        }
        UnionForm::One(other @ (Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. })) => collapse_ty(other),
        UnionForm::One(other) => collapse_ty(other),
    }
}

/// [`collapse_ty`] for a type built without the checker's alias expansion (a
/// struct field approximated from its written type): union arms naming a
/// type alias are expanded through [alias] first, so an alias of literals
/// collapses with its neighbours.
pub fn collapse_ty_with(ty: &Ty, alias: &dyn Fn(&str) -> Option<Ty>) -> Ty {
    fn expand(ty: &Ty, alias: &dyn Fn(&str) -> Option<Ty>, depth: usize) -> Ty {
        match ty.union_form() {
            UnionForm::Arms(arms) if depth < 16 => Ty::union_of(
                arms.iter()
                    .map(|a| match a {
                        Ty::Named { name, args, .. } if args.is_empty() => match alias(name) {
                            Some(def) => expand(&def, alias, depth + 1),
                            None => a.clone(),
                        },
                        other @ (Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. }) => expand(other, alias, depth + 1),
                        other => expand(other, alias, depth + 1),
                    })
                    .collect(),
            ),
            UnionForm::One(other @ (Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. })) => other.clone(),
            UnionForm::Arms(_) => ty.view_ty().into_owned(),
            UnionForm::One(other) => other.clone(),
        }
    }
    let top = match ty {
        Ty::Named { name, args, .. } if args.is_empty() => alias(name).unwrap_or_else(|| ty.clone()),
        other @ (Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. }) => other.clone(),
        other => other.clone(),
    };
    let expanded = expand(&top, alias, 0);
    if mentions_lit(&expanded) {
        collapse_ty(&expanded)
    } else {
        ty.clone()
    }
}

/// Where declared value arm [arm] of [union] lives at run time: the index
/// among the runtime union's value arms, or `None` when the runtime type is
/// not a union at all (every value arm collapsed into one base).
pub fn runtime_arm(union: &Ty, arm: usize) -> Option<usize> {
    let union = union.runtime_view();
    let values = union.value_arms();
    let lay = layout(&values);
    if lay.runtime.len() < 2 {
        return None;
    }
    lay.to_runtime.get(arm).copied()
}

/// [platform-check] The declared value arms (indices into `value_arms`) that
/// make up each runtime value arm, in runtime order.
pub fn runtime_groups(value_arms: &[&Ty]) -> Vec<Vec<usize>> {
    let lay = layout(value_arms);
    let mut out = vec![Vec::new(); lay.runtime.len()];
    for (declared, runtime) in lay.to_runtime.iter().enumerate() {
        out[*runtime].push(declared);
    }
    out
}

/// [type-union-arm-identity] For each declared value arm, the index of the
/// runtime value arm it lives in (literals of one base share one).
pub fn runtime_positions(value_arms: &[&Ty]) -> Vec<usize> {
    layout(value_arms).to_runtime
}

/// [ir-coerce] An arm map over declared value arms (`map[i]`: the declared
/// target arm source arm `i` enters) moved to runtime arms on both sides:
/// one entry per runtime source arm. `Err((a, b))` when declared arms `a`
/// and `b` share a runtime arm of the source but enter different runtime
/// arms of the target (`"a" | Other Str` into `"a" | Other Str | Ok Str`,
/// where `Other Str` joins the literals' arm in the source only): a value
/// of that runtime arm does not say which it is.
pub fn runtime_arm_map(from_arms: &[&Ty], to_arms: &[&Ty], map: &[Option<usize>]) -> Result<Vec<Option<usize>>, (usize, usize)> {
    let (from_lay, to_pos) = (layout(from_arms), runtime_positions(to_arms));
    let mut out: Vec<Option<(usize, Option<usize>)>> = vec![None; from_lay.runtime.len()];
    for (i, r) in from_lay.to_runtime.iter().enumerate() {
        let to = map.get(i).copied().flatten().and_then(|j| to_pos.get(j).copied());
        // An arm with no entry (one the value cannot hold) agrees with any.
        match out[*r] {
            None | Some((_, None)) => out[*r] = Some((i, to)),
            Some((first, Some(seen))) if to.is_some_and(|t| t != seen) => return Err((first, i)),
            Some(_) => {}
        }
    }
    Ok(out.into_iter().map(|e| e.and_then(|(_, to)| to)).collect())
}

/// [proj-opt-slot] [ir-coerce] The pairing of a `BorrowAs` in runtime arms:
/// for each runtime value arm of `to`, the runtime value arm of `from` read
/// as it ([`crate::types::read_arm_positions`] over the checker's types, so a
/// tag the erased types would drop still tells two arms apart).
pub fn borrow_arm_map(from: &Ty, to: &Ty) -> Option<Vec<Option<usize>>> {
    let at = crate::types::read_arm_positions(from, to)?;
    let (fv, tv) = (crate::types::read_value_arms(from), crate::types::read_value_arms(to));
    runtime_arm_map(&tv.iter().collect::<Vec<_>>(), &fv.iter().collect::<Vec<_>>(), &at).ok()
}

/// How many value arms the runtime union has (1 when it is not a union).
pub fn runtime_size(union: &Ty) -> usize {
    let union = union.runtime_view();
    layout(&union.value_arms()).runtime.len()
}

/// [type-literal] [`collapse_ast`] after expanding, inside a union, every arm
/// that names a non-generic type alias — `Kms | "QueueDoesNotExist" | Other
/// Str` must see `Kms`'s literals to collapse them. [alias] answers an alias's
/// definition by name.
pub fn collapse_ast_with<'a>(ty: &ast::Type, alias: &dyn Fn(&str) -> Option<&'a ast::Type>) -> ast::Type {
    fn expand<'a>(ty: &ast::Type, alias: &dyn Fn(&str) -> Option<&'a ast::Type>, depth: usize) -> ast::Type {
        match ty {
            ast::Type::Union { arms, span, .. } if depth < 16 => {
                let mut out = Vec::new();
                for arm in arms {
                    let arm = match arm {
                        ast::Type::Named { qualifiers, base } if qualifiers.is_empty() && base.args.is_empty() => {
                            match alias(&base.name.name) {
                                Some(def) => expand(def, alias, depth + 1),
                                None => arm.clone(),
                            }
                        }
                        // [type-literal-qualified] `Short Port` where `Port` is
                        // a literal: the qualified literal it stands for, so it
                        // collapses with its neighbours.
                        ast::Type::Named { qualifiers, base } if base.args.is_empty() => {
                            match alias(&base.name.name) {
                                Some(def @ ast::Type::Literal { .. }) => ast::Type::QualifiedGroup {
                                    qualifiers: qualifiers.clone(),
                                    base: Box::new(def.clone()),
                                    span: base.span,
                                },
                                _ => arm.clone(),
                            }
                        }
                        other => expand(other, alias, depth + 1),
                    };
                    match arm {
                        ast::Type::Union { arms: inner, .. } => out.extend(inner),
                        other => out.push(other),
                    }
                }
                ast::Type::Union { arms: out, span: *span, qualifier: None }
            }
            ast::Type::Nullable { inner, span } => {
                ast::Type::Nullable { inner: Box::new(expand(inner, alias, depth + 1)), span: *span }
            }
            ast::Type::Spread { inner, span } => {
                ast::Type::Spread { inner: Box::new(expand(inner, alias, depth + 1)), span: *span }
            }
            ast::Type::Marked { inner, span } => {
                ast::Type::Marked { inner: Box::new(expand(inner, alias, depth + 1)), span: *span }
            }
            other => other.clone(),
        }
    }
    let expanded = expand(ty, alias, 0);
    let collapsed = collapse_ast(&expanded);
    // Nothing had literals: keep the written type, aliases and all.
    if collapsed == expanded {
        ty.clone()
    } else {
        collapsed
    }
}

/// [type-literal] The written-type counterpart of [`collapse_ty`], for the
/// backends' renderings of declared (AST) types.
pub fn collapse_ast(ty: &ast::Type) -> ast::Type {
    fn mentions(ty: &ast::Type) -> bool {
        match ty {
            ast::Type::Literal { .. } | ast::Type::QualifiedLiteral { .. } | ast::Type::StructArm { .. } => true,
            ast::Type::Union { arms, .. } | ast::Type::Tuple { elems: arms, .. } => arms.iter().any(mentions),
            ast::Type::Nullable { inner, .. } | ast::Type::Array { elem: inner, .. } => mentions(inner),
            ast::Type::Spread { inner, .. } | ast::Type::Marked { inner, .. } => mentions(inner),
            ast::Type::QualifiedGroup { base, .. } => mentions(base),
            ast::Type::Named { base, .. } => base.args.iter().any(mentions),
            ast::Type::Fn { params, ret, .. } => params.iter().any(mentions) || mentions(ret),
        }
    }
    if !mentions(ty) {
        return ty.clone();
    }
    fn plain(ty: &ast::Type) -> Option<&str> {
        match ty {
            ast::Type::Named { base, .. } if base.args.is_empty() => Some(base.name.name.as_str()),
            _ => None,
        }
    }
    // [type-literal-qualified] A literal arm, qualified (`Short "port"`) or
    // not: the qualifier erases, so both are the literal's base at run time.
    fn lit_of(ty: &ast::Type) -> Option<(&TypeLit, salvo_syntax::span::Span)> {
        match ty {
            ast::Type::Literal { value, span } | ast::Type::QualifiedLiteral { value, span, .. } => Some((value, *span)),
            ast::Type::QualifiedGroup { base, .. } | ast::Type::Marked { inner: base, .. } => lit_of(base),
            _ => None,
        }
    }
    if let Some((value, span)) = lit_of(ty) {
        return value.base_type(span);
    }
    match ty {
        ast::Type::Union { arms, span, .. } => {
            let lits: Vec<&TypeLit> = arms.iter().filter_map(|a| lit_of(a).map(|(v, _)| v)).collect();
            let joiners = |b: &str| arms.iter().filter(|a| plain(a) == Some(b)).count();
            let mut out: Vec<ast::Type> = Vec::new();
            let mut seen: Vec<(&str, usize)> = Vec::new();
            for arm in arms {
                let base = match lit_of(arm) {
                    Some((value, _)) => Some(value.base()),
                    None => plain(arm).filter(|b| lits.iter().any(|l| l.base() == *b) && joiners(b) == 1),
                };
                match base {
                    Some(b) => match seen.iter().find(|(n, _)| *n == b) {
                        Some((_, at)) => {
                            if lit_of(arm).is_none() {
                                out[*at] = arm.clone();
                            }
                        }
                        None => {
                            out.push(match lit_of(arm) {
                                Some((value, span)) => value.base_type(span),
                                None => arm.clone(),
                            });
                            seen.push((b, out.len() - 1));
                        }
                    },
                    None => out.push(collapse_ast(arm)),
                }
            }
            if out.len() == 1 {
                out.pop().unwrap()
            } else {
                ast::Type::Union { arms: out, span: *span, qualifier: None }
            }
        }
        ast::Type::Nullable { inner, span } => ast::Type::Nullable { inner: Box::new(collapse_ast(inner)), span: *span },
        ast::Type::Array { elem, span } => ast::Type::Array { elem: Box::new(collapse_ast(elem)), span: *span },
        ast::Type::Tuple { elems, span } => ast::Type::Tuple { elems: elems.iter().map(collapse_ast).collect(), span: *span },
        other => other.clone(),
    }
}

/// The type a wrap builds a value of, at run time: the collapsed union, except that a declared
/// union (or an optional of one) stays its own set, so a value is built as its declaration's
/// instance and not as the bare union of its run-time arms, which another declaration may share.
fn runtime_target(target: &Ty) -> Ty {
    let declared = |t: &Ty| matches!(t, Ty::Subset { .. }) && !t.is_lit_set() && !t.is_option();
    let held = target.option_payload().map_or_else(|| declared(target), |p| declared(p.strip_quals()));
    if held { target.clone() } else { collapse_ty(target) }
}

/// [type-union-arm-identity] Rewrites the checker's coercions into the runtime
/// arms, once, after the last round: an arm index into a declared union with
/// literals becomes its runtime arm, a wrap into a union that collapsed to its
/// base is no wrap at all (or an optional wrap, where `None` remains), and a
/// rewrap between two unions with the same runtime shape is nothing. The `is`
/// tests are already lowered where they are recorded.
pub fn lower_tables(out: &mut crate::check::Checked) {
    use crate::check::{ConvertStep, NarrowBy};
    fn lower(c: &ConvertStep) -> Option<ConvertStep> {
        match c {
            ConvertStep::WrapUnion { target, arm } if mentions_lit(target) => {
                // A backend renders the target arm by arm, so it gets the
                // runtime union itself.
                match runtime_arm(target, *arm) {
                    Some(r) => Some(ConvertStep::WrapUnion { target: runtime_target(target), arm: r }),
                    None if target.has_none_arm() => Some(ConvertStep::WrapOption { target: runtime_target(target) }),
                    None => None,
                }
            }
            ConvertStep::WrapOption { target } if mentions_lit(target) => {
                Some(ConvertStep::WrapOption { target: runtime_target(target) })
            }
            ConvertStep::Rewrap { from, to, arms, inner } if (mentions_lit(from) || mentions_lit(to)) => {
                // The arm map is in runtime arms already.
                let (f, t) = (collapse_ty(from), collapse_ty(to));
                if f == t && arms.iter().enumerate().all(|(i, j)| *j == Some(i)) {
                    None
                } else {
                    Some(ConvertStep::Rewrap { from: f, to: t, arms: arms.clone(), inner: inner.clone() })
                }
            }
            ConvertStep::UnwrapArm { from } if mentions_lit(from) => Some(ConvertStep::UnwrapArm { from: collapse_ty(from) }),
            ConvertStep::WrapArm { to } if mentions_lit(to) => Some(ConvertStep::WrapArm { to: collapse_ty(to) }),
            ConvertStep::BorrowAs { from, to, arms } if (mentions_lit(from) || mentions_lit(to)) => {
                Some(ConvertStep::BorrowAs { from: collapse_ty(from), to: collapse_ty(to), arms: arms.clone() })
            }
            other => Some(other.clone()),
        }
    }
    // The declared type of a narrowed identifier decides whether a backend
    // unwraps it (`.value`), so it must be the runtime shape too.
    for n in out.narrowed_reads.values_mut() {
        if n.by == NarrowBy::Flow && mentions_lit(&n.stored) {
            n.stored = collapse_ty(&n.stored);
        }
    }
    out.converts.retain(|_, c| {
        c.steps = c.steps.iter().filter_map(lower).collect();
        !c.steps.is_empty()
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &str) -> Ty {
        Ty::Lit(TypeLit::Str(v.to_string()))
    }

    #[test]
    fn one_base_is_that_base() {
        assert_eq!(collapse_ty(&Ty::union_of(vec![s("A"), s("B")])), Ty::named("Str"));
        assert_eq!(
            collapse_ty(&Ty::union_of(vec![s("A"), s("B"), Ty::none()])),
            Ty::union_of(vec![Ty::named("Str"), Ty::none()])
        );
        let u = Ty::union_of(vec![s("A"), s("B")]);
        assert_eq!(runtime_arm(&u, 1), None);
    }

    /// [type-literal-qualified] A qualified literal collapses into its base
    /// like a bare one: `Short "port" | Short "verbose" | "host"` is one `Str`
    /// at run time, every arm on it. Before 2026-10-20 each qualified literal
    /// took a runtime arm of its own while the union deduplicated them, so a
    /// backend emitted two arms and constructed a third.
    #[test]
    fn a_qualified_literal_collapses_like_a_bare_one() {
        let short = |v: &str| s(v).qualify(vec![crate::types::Qual::plain("Short", Vec::new())]);
        let u = Ty::union_of(vec![short("port"), short("verbose"), s("host")]);
        assert_eq!(collapse_ty(&u), Ty::named("Str"));
        assert_eq!(runtime_size(&u), 1);
        assert_eq!(runtime_arm(&u, 2), None);
        assert_eq!(arm_lit(&short("port")), Some(&TypeLit::Str("port".into())));
        assert!(literal_conflict(&[&short("port"), &s("host")]).is_none());
        let conflict = literal_conflict(&[&short("port"), &s("port")]).expect("a conflict");
        assert_eq!(conflict.0, TypeLit::Str("port".into()));
    }

    #[test]
    fn mixed_arms_keep_first_appearance() {
        let u = Ty::union_of(vec![s("name"), Ty::Lit(TypeLit::Int(3)), s("other"), Ty::named("Person")]);
        assert_eq!(
            collapse_ty(&u),
            Ty::union_of(vec![Ty::named("Str"), Ty::named("Int"), Ty::named("Person")])
        );
        assert_eq!(runtime_arm(&u, 0), Some(0));
        assert_eq!(runtime_arm(&u, 1), Some(1));
        assert_eq!(runtime_arm(&u, 2), Some(0));
        assert_eq!(runtime_arm(&u, 3), Some(2));
    }
}
