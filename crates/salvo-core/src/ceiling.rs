//! Named-union declarations, tag scope and the ceiling lookup of the
//! named-unions build.
//!
//! [`UnionTable::build`] reads every `type` declaration that declares a union
//! once per program: its arms (tag written or derived, `?` mark, payload
//! template), the problems a declaration has, whether it is recursive, and
//! whether it is **new-style** (it uses a tag, a `?` arm, a row parameter or a
//! unit arm) [union-decl]. The checker reports the problems of every declaration
//! at the declaration; new-style says whether a use of the union is built yet. A
//! provenance qualifier leading an arm is always a claim [union-claim-arm].
//!
//! [`UnionTable::resolve_tag`] says what a written tag names in a scope
//! [union-tag-scope]; [`UnionTable::ceilings`] says which declared unions
//! hold a written set [union-ceiling]. Neither changes a type: the checker
//! records the lookup's answer by span and the listing hook reads it.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use salvo_syntax::ast::{Item, Module, QualSubject, Type, TypeDecl, TypeRef};
use salvo_syntax::print::type_text;
use salvo_syntax::span::Span;

use crate::program::{Program, Symbols};
use crate::resolve::{ModuleScope, Resolution};
use crate::source::ModulePath;
use crate::types::Ty;
use crate::union_model::{ArmDecl, UnionInfo};

/// A problem a declaration has, reported by the checker at the arm
/// [union-decl].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Problem {
    /// An arm with no named type constructor (a tuple, a function type, a
    /// projection) and no written tag [union-decl-derive].
    Untagged { span: Span },
    /// An arm whose type is a type variable and has no written tag.
    UntaggedVariable { span: Span, name: String },
    /// Two arms with one tag, written or derived from colliding constructors.
    DuplicateTag { span: Span, tag: String },
    /// Two auto-tagged arms of one type once claims are erased.
    ClaimOnly { span: Span, tag: String },
    /// An arm that names another declared union which names this one back: a cycle of two or more
    /// declarations has no finite row [union-recursive].
    MutualRecursion { span: Span, name: String },
    /// A plain arm of the base type of the union's literals, beside the open arm `Other`: a value of
    /// the base could be either [literal-other].
    OverlappingBase { span: Span, base: String },
    /// An arm of a union of several arms whose tag is the union's own name [union-tag-own-name].
    OwnNameTag { span: Span, name: String },
    /// `Union.Tag` names the arm and also something else.
    AmbiguousQualified { span: Span, tag: String, written: String },
    /// A declared tag whose name is close to a type, qualifier or claim in
    /// scope (a warning): `near` is that name, `what` says which kind it is.
    TagLikeType { span: Span, tag: String, near: String, what: &'static str },
}

impl Problem {
    /// Whether the problem is reported as an error (every one but [`Problem::TagLikeType`]).
    pub fn is_error(&self) -> bool {
        !matches!(self, Problem::TagLikeType { .. })
    }
}

/// One arm of a declaration, as written.
#[derive(Clone, Debug)]
pub struct ArmSrc<'p> {
    /// The arm as written, `?` mark included.
    pub ty: &'p Type,
    pub tag: String,
    pub marked: bool,
    /// The tag is the type's name, not written.
    pub auto_tagged: bool,
    /// The arm is a bare name no type answers to: a payload-less tag.
    pub unit: bool,
    /// The tag is written self-qualified, `Stops.Cancelled` in the declaration of `Stops`
    /// [union-decl-self-qualified].
    pub self_qualified: bool,
    /// The tag is declared here as a tag of its own: a written tag no qualifier
    /// answers to, or a payload-less one. A provenance qualifier leading an arm
    /// of a new-style declaration is a tag of the table but no declared one.
    pub declared: bool,
    /// The payload's type text with claims erased (empty for a unit arm).
    pub erased: String,
    /// The payload as written, after a written tag (`None` for a unit arm).
    pub payload: Option<Type>,
    pub span: Span,
}

impl ArmSrc<'_> {
    /// Where the arm's own tag is written, for an arm that declares one: the leading name of
    /// `Cancelled Int`, the bare name of a payload-less arm.
    pub fn tag_span(&self) -> Option<Span> {
        if !self.declared {
            return None;
        }
        let (inner, _) = marked(self.ty);
        let id = match split_lead(inner).0 {
            Some(q) => &q.name,
            None => match inner {
                Type::Named { base, .. } => &base.name,
                _ => return None,
            },
        };
        Some(match id.name.rsplit_once('.') {
            Some((_, last)) if self.tag == last => Span::new(id.span.end.saturating_sub(last.len() as u32), id.span.end),
            _ => id.span,
        })
    }
}

/// A union a `type` declaration declares.
pub struct Declared<'p> {
    pub decl: &'p TypeDecl,
    pub key: &'p str,
    pub module: ModulePath,
    pub file: usize,
    pub info: Arc<UnionInfo>,
    pub arms: Vec<ArmSrc<'p>>,
    /// Uses a tag, a `?` arm, a row parameter or a unit arm. Every
    /// declaration's problems are reported; this says whether a provenance
    /// qualifier leading an arm is a tag (here) or a claim (elsewhere), and
    /// whether the arms' bare tags are names in scope.
    pub new_style: bool,
    /// A payload names the union itself, directly or through an argument.
    pub recursive: bool,
    pub problems: Vec<Problem>,
}

/// Every declared union of a program, built once.
#[derive(Default)]
pub struct UnionTable<'p> {
    by_decl: HashMap<usize, Declared<'p>>,
    /// The alias bodies of declared unions, by the node's address: a written
    /// set that is a declaration's body is no site [union-ceiling].
    bodies: HashSet<usize>,
    /// The written tags of declared arms (`Bool` in `Bool Bool`), by the
    /// qualifier node's address, and whether the arm has a payload.
    tag_quals: HashMap<usize, bool>,
}

/// Where a set or a tag is written: its module decides the scope's std
/// rule (a std module sees only std's unions: std is a fixed point) and the
/// prelude shadowing of a user's declaration [union-tag-scope].
pub struct Writer<'a> {
    pub module: &'a ModulePath,
}

/// The answer of the ceiling lookup for one written set [union-ceiling].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ceilings {
    /// One declared union holds every arm; its name.
    Unique(String),
    /// Several do.
    Several(Vec<String>),
    /// None does.
    None,
    /// Two arms are qualified with different unions.
    Mixed(Vec<String>),
}

/// What a written tag names [union-tag-scope].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TagLookup {
    /// The one union in scope that declares it, and the arm.
    Union { union: String, arm: usize, qualified: bool },
    /// Several do and nothing picks one; their names.
    Ambiguous(Vec<String>),
    /// The name is also a type in scope, and the expected type is not the
    /// union: the name is the type.
    Type,
    /// No union in scope declares it.
    Unknown,
}

const BUILTIN_QUALIFIERS: &[&str] = &["Mut", "Linear", "linear", "once", "proj", "ref"];

enum Lead {
    /// A qualifier with a meaning of its own (a claim, a Phase 1 tag, a
    /// builtin, one with arguments).
    Known,
    /// A std or user provenance qualifier: always a claim, never a tag
    /// [union-claim-arm].
    Provenance,
    /// A name no qualifier or tag answers to: a tag this declaration declares.
    Fresh,
}

/// [union-decl] Whether a declaration declares tags by what it writes: a row parameter or a
/// `?|`-marked arm.
pub fn declares_tags(t: &TypeDecl) -> bool {
    t.row.is_some() || matches!(&t.alias, Some(Type::Marked { .. })) || matches!(&t.alias, Some(Type::Union { arms, .. }) if arms.iter().any(|a| matches!(a, Type::Marked { .. })))
}

/// [union-decl-self-qualified] `Stops.Cancelled` written inside the declaration of `Stops`: the
/// tag `Cancelled` the declaration declares, whatever types of that name are in scope.
fn self_tag<'n>(name: &'n str, own: &str) -> Option<&'n str> {
    let (union, tag) = name.rsplit_once('.')?;
    (union == own && !tag.is_empty()).then_some(tag)
}

fn lead_of(q: &TypeRef, scope: &ModuleScope<'_>, own: &str) -> Lead {
    lead_by(q, own, &|n| type_in_scope(n, scope, &[]), |n| scope.qualifiers.get(n).map(|decls| decls.iter().all(|d| d.subject == QualSubject::Provenance)))
}

/// [`lead_of`] over any answer to "is `n` a qualifier, and a provenance-only one".
fn lead_by(q: &TypeRef, own: &str, member: &dyn Fn(&str) -> bool, qualifier: impl Fn(&str) -> Option<bool>) -> Lead {
    let n = q.name.name.as_str();
    // A name that is a member of the declaration's namespace is that type, not a tag
    // (`name-kind:block` refuses the declaration).
    if q.args.is_empty() && q.value_args.is_empty() && q.from.is_empty() && q.at.is_none() && !q.binder && self_tag(n, own).is_some() && !member(n) {
        return Lead::Fresh;
    }
    if !q.args.is_empty() || !q.value_args.is_empty() || !q.from.is_empty() || q.at.is_some() || q.binder || n.contains('.') {
        return Lead::Known;
    }
    if BUILTIN_QUALIFIERS.contains(&n) {
        return Lead::Known;
    }
    match qualifier(n) {
        Some(true) => Lead::Provenance,
        Some(false) => Lead::Known,
        None => Lead::Fresh,
    }
}

/// A tag a union declaration declares as its own [union-decl], read from the
/// program's names alone (no module scope): what the symbol tables hold.
pub struct TagSym<'p> {
    /// The tag as written, without the union a self-qualified spelling names.
    pub name: &'p str,
    pub span: Span,
    /// A payload-less tag: a unit struct at the IR boundary [tag-unit].
    pub unit: bool,
    pub decl: &'p TypeDecl,
    pub module: &'p ModulePath,
}

/// Every declared tag of every union declaration of `program`: a written tag
/// no qualifier of the program answers to, and a bare name no type of the
/// program answers to [union-decl].
pub fn declared_tags<'p>(program: &'p Program) -> Vec<TagSym<'p>> {
    let units: Vec<(&'p ModulePath, &'p Module)> = program.units().map(|u| (&u.file.module, u.ast)).collect();
    declared_tags_over(&units)
}

/// [`declared_tags`] over modules not yet gathered into a [`Program`]: the pre-checker passes
/// that must know which names are tags.
pub fn declared_tags_over<'p>(units: &[(&'p ModulePath, &'p Module)]) -> Vec<TagSym<'p>> {
    let mut types: HashSet<&str> = HashSet::new();
    let mut qualifiers: HashMap<&str, bool> = HashMap::new();
    for (_, ast) in units {
        for item in &ast.items {
            match item {
                Item::Struct(s) => {
                    types.insert(&s.name.name);
                }
                Item::Effect(e) => {
                    types.insert(&e.name.name);
                }
                Item::Handler(h) => {
                    types.insert(&h.name.name);
                }
                Item::Type(t) => {
                    types.insert(&t.name.name);
                }
                Item::Qualifier(q) => {
                    let only = qualifiers.entry(&q.name.name).or_insert(true);
                    *only &= q.subject == QualSubject::Provenance;
                }
                _ => {}
            }
        }
    }
    let mut out = Vec::new();
    for (module, ast) in units {
        for item in &ast.items {
            let Item::Type(t) = item else { continue };
            let Some(alias) = t.alias.as_ref() else { continue };
            let own = t.name.name.as_str();
            let lead = |q: &TypeRef| lead_by(q, own, &|n| types.contains(n), |n| qualifiers.get(n).copied());
            let single = |ty: &Type| matches!(split_lead(marked(ty).0).0, Some(q) if matches!(lead(q), Lead::Fresh));
            let nodes: Vec<&'p Type> = match alias {
                Type::Union { arms, .. } => arms.iter().collect(),
                Type::Marked { .. } => vec![alias],
                other if single(other) || t.row.is_some() && split_lead(other).0.is_some() => vec![alias],
                _ => continue,
            };
            let params: Vec<&str> = t.generics.iter().map(|g| g.name.as_str()).collect();
            for node in nodes {
                let (inner, _) = marked(node);
                let (lead_q, _) = split_lead(inner);
                match lead_q {
                    Some(q) if matches!(lead(q), Lead::Fresh) => {
                        let (name, span) = written_tag(&q.name, own);
                        out.push(TagSym { name, span, unit: false, decl: t, module })
                    }
                    Some(_) => {}
                    None => {
                        if let Type::Named { base, .. } = inner {
                            let n = base.name.name.as_str();
                            if base.args.is_empty() && base.value_args.is_empty() && base.from.is_empty() && self_tag(n, own).is_some() && !types.contains(n) {
                                let (name, span) = written_tag(&base.name, own);
                                out.push(TagSym { name, span, unit: true, decl: t, module });
                                continue;
                            }
                            let bare = base.args.is_empty() && base.value_args.is_empty() && base.from.is_empty() && !n.contains('.');
                            let is_type = matches!(n, "None" | "Never" | "Any" | "Eff") || crate::types::BASIC_TYPES.contains(&n) || params.contains(&n) || types.contains(n);
                            if bare && !is_type {
                                let (name, span) = written_tag(&base.name, own);
                                out.push(TagSym { name, span, unit: true, decl: t, module });
                            }
                        }
                    }
                }
            }
        }
    }
    out
}

/// The tag an identifier writes in the declaration `own`, and where: the last segment of a
/// self-qualified name [union-decl-self-qualified], the name itself otherwise.
fn written_tag<'p>(id: &'p salvo_syntax::ast::Ident, own: &str) -> (&'p str, Span) {
    match self_tag(&id.name, own) {
        Some(tag) => (tag, Span::new(id.span.end.saturating_sub(tag.len() as u32), id.span.end)),
        None => (&id.name, id.span),
    }
}

/// Whether `name` is a type where `scope` is.
fn type_in_scope(name: &str, scope: &ModuleScope<'_>, generics: &[String]) -> bool {
    matches!(name, "None" | "Never" | "Any" | "Eff")
        || crate::types::BASIC_TYPES.contains(&name)
        || generics.iter().any(|g| g == name)
        || scope.structs.contains_key(name)
        || scope.opaque_types.contains_key(name)
        || scope.type_aliases.contains_key(name)
        || scope.effects.contains_key(name)
        || scope.handlers.contains_key(name)
}

/// An arm's parts: the qualifiers before the type, the type's own node.
fn peel(arm: &Type) -> (&[TypeRef], &Type) {
    match arm {
        Type::QualifiedGroup { qualifiers, base, .. } => (qualifiers, base),
        Type::Named { qualifiers, .. } => (qualifiers, arm),
        other => (&[], other),
    }
}

/// [union-claim-arm] The text arms are matched by: `ty` without its qualifiers, led by the
/// provenance claims it carries (`Good Int`), so `Good Int` and `Int` are different arms.
fn claimed_text(ty: &Type, scope: &ModuleScope<'_>) -> String {
    let claims = claims_of(ty, scope);
    let bare = type_text(&bare(ty));
    if claims.is_empty() { bare } else { format!("{} {}", claims.join(" "), bare) }
}

/// The provenance claims `ty` carries, as written.
fn claims_of<'t>(ty: &'t Type, scope: &ModuleScope<'_>) -> Vec<&'t str> {
    peel(ty).0.iter().filter(|q| matches!(lead_of(q, scope, ""), Lead::Provenance)).map(|q| q.name.name.as_str()).collect()
}

/// `ty` without its qualifiers.
fn bare(ty: &Type) -> Type {
    match ty {
        Type::Named { base, .. } => Type::Named { qualifiers: Vec::new(), base: base.clone() },
        Type::QualifiedGroup { base, .. } => bare(base),
        other => other.clone(),
    }
}

fn marked(arm: &Type) -> (&Type, bool) {
    match arm {
        Type::Marked { inner, .. } => (inner, true),
        other => (other, false),
    }
}

/// [union-decl-derive] What an auto-tagged arm's tag is.
enum Derived {
    Tag(String),
    Variable(String),
    No,
}

fn last_segment(name: &str) -> &str {
    name.rsplit('.').next().unwrap_or(name)
}

/// [`derive`] for an arm as written: a projection qualifier on it (`proj List<Int>`)
/// leaves no constructor to name it by.
fn derive_arm(arm: &Type, scope: &ModuleScope<'_>, generics: &[String]) -> Derived {
    if peel(arm).0.iter().any(|q| crate::types::is_proj_name(&q.name.name)) {
        return Derived::No;
    }
    derive(&bare(arm), scope, generics, 0)
}

fn derive(ty: &Type, scope: &ModuleScope<'_>, generics: &[String], depth: u32) -> Derived {
    match ty {
        Type::Named { qualifiers, base } => {
            let name = base.name.name.as_str();
            if !base.from.is_empty() || qualifiers.iter().any(|q| crate::types::is_proj_name(&q.name.name)) {
                return Derived::No;
            }
            if base.args.is_empty() && generics.iter().any(|g| g == name) {
                return Derived::Variable(name.to_string());
            }
            // An alias is transparent; a named union used as an arm keeps its own name.
            if let Some(alias) = scope.type_aliases.get(name).filter(|_| depth < 8) {
                let declares_union = matches!(alias.alias, Some(Type::Union { .. } | Type::Marked { .. })) || is_declared_single_arm(alias, scope);
                if let (false, Some(body)) = (declares_union, alias.alias.as_ref()) {
                    // `type Id<T> = T` is its argument.
                    if let Type::Named { qualifiers: bq, base: bb } = body {
                        if let (true, Some(i)) = (bq.is_empty() && bb.args.is_empty(), alias.generics.iter().position(|g| g.name == bb.name.name)) {
                            return match base.args.get(i) {
                                Some(arg) => derive(arg, scope, generics, depth + 1),
                                None => Derived::No,
                            };
                        }
                    }
                    let own: Vec<String> = alias.generics.iter().map(|g| g.name.clone()).collect();
                    return derive(body, scope, &own, depth + 1);
                }
            }
            Derived::Tag(last_segment(name).to_string())
        }
        Type::QualifiedGroup { base, .. } => derive(base, scope, generics, depth),
        Type::Nullable { .. } => Derived::Tag("Option".to_string()),
        Type::Array { .. } => Derived::Tag("Array".to_string()),
        Type::Literal { value, .. } | Type::QualifiedLiteral { value, .. } => Derived::Tag(value.to_string()),
        Type::Spread { inner, .. } => match derive(inner, scope, generics, depth) {
            Derived::Tag(n) | Derived::Variable(n) => Derived::Variable(n),
            Derived::No => Derived::No,
        },
        Type::Marked { inner, .. } => derive(inner, scope, generics, depth),
        Type::Tuple { .. } | Type::Fn { .. } | Type::Union { .. } | Type::StructArm { .. } => Derived::No,
    }
}

/// Whether an alias is a one-arm declaration (`type Code = Code Int`): its
/// leading qualifier is a tag it declares.
fn is_declared_single_arm(decl: &TypeDecl, scope: &ModuleScope<'_>) -> bool {
    match decl.alias.as_ref().map(marked) {
        Some((_, true)) => true,
        Some((t, false)) => matches!(split_lead(t).0, Some(q) if matches!(lead_of(q, scope, &decl.name.name), Lead::Fresh)),
        None => false,
    }
}

/// Whether `ty` mentions a type named `name`.
fn mentions(ty: &Type, name: &str) -> bool {
    struct Find<'a>(&'a str, bool);
    impl salvo_syntax::visit::Visitor for Find<'_> {
        fn visit_type_ref(&mut self, r: &TypeRef) {
            // [union-subset-spelling] `Tree<T>.Node` names the union `Tree`.
            let name = if r.union_head { r.name.name.rsplit_once('.').map_or(r.name.name.as_str(), |(u, _)| u) } else { r.name.name.as_str() };
            if name == self.0 || last_segment(name) == last_segment(self.0) {
                self.1 = true;
            }
        }
    }
    let mut find = Find(name, false);
    salvo_syntax::visit::walk_type(&mut find, ty);
    find.1
}

struct Built<'p> {
    arms: Vec<ArmSrc<'p>>,
    payloads: Vec<Ty>,
    new_style: bool,
}

/// Reads one declaration. `None` when its alias declares no union.
fn analyze<'p>(
    t: &'p TypeDecl,
    file: usize,
    module: &ModulePath,
    scope: &ModuleScope<'_>,
    symbols: &Symbols<'p>,
) -> Option<Declared<'p>> {
    let alias = t.alias.as_ref()?;
    let arm_nodes: Vec<&'p Type> = match alias {
        Type::Union { arms, .. } => arms.iter().collect(),
        Type::Marked { .. } => vec![alias],
        other if is_declared_single_arm(t, scope) || t.row.is_some() && split_lead(other).0.is_some() => vec![alias],
        _ => return None,
    };
    let params: Vec<String> = t.generics.iter().map(|g| g.name.clone()).collect();
    let subst: HashMap<String, Ty> = params.iter().map(|p| (p.clone(), Ty::Var(p.clone()))).collect();
    let key = symbols.key_of(t).unwrap_or(&t.name.name);
    let built = build_arms(&arm_nodes, t, scope, &params, &subst, symbols);
    let mut problems = Vec::new();
    check_arms(&built.arms, t, scope, &mut problems);
    check_tag_names(&built.arms, scope, &params, &mut problems);
    let recursive = built.arms.iter().any(|a| a.payload.as_ref().is_some_and(|p| mentions(p, &t.name.name)));
    let info = UnionInfo {
        key: key.to_string(),
        params,
        arms: built
            .arms
            .iter()
            .zip(&built.payloads)
            .map(|(a, payload)| ArmDecl { tag: a.tag.clone(), payload: payload.clone(), marked: a.marked, auto_tagged: a.auto_tagged, home: module.to_string() })
            .collect(),
        none_arm: false,
        row: crate::check::row_position(t),
    };
    let mut info = info;
    if info.is_option() {
        // [option-arms] `Option`'s root parameter (`type Option<T>(s) = Some (T in s) ?| None`) is
        // folded into its argument: `Option<Str>(xs)` is the ceiling over `Str in xs`, `(Str in
        // xs)?`, and `Option<Int>` (the root `None`) the one over `Int`. So the arm's payload is
        // the parameter itself.
        if let Some(some) = info.arms.first_mut() {
            some.payload = some.payload.strip_top_proj();
        }
    }
    let info = Arc::new(info);
    if info.is_option() {
        crate::union_model::register_option(&info);
    }
    Some(Declared { decl: t, key, module: module.clone(), file, info, arms: built.arms, new_style: built.new_style, recursive, problems })
}

/// An arm's leading qualifier and the payload after it. A tag written before
/// an optional (`Wrap Expr?`) is over the optional payload (`Wrap (Expr?)`),
/// as in a recursive `Expr` union.
fn split_lead(inner: &Type) -> (Option<&TypeRef>, Type) {
    fn raw(ty: &Type) -> (Option<&TypeRef>, Type) {
        match ty {
            Type::Named { qualifiers, base } if !qualifiers.is_empty() => (Some(&qualifiers[0]), Type::Named { qualifiers: qualifiers[1..].to_vec(), base: base.clone() }),
            Type::QualifiedGroup { qualifiers, base, span } if !qualifiers.is_empty() => {
                let payload = if qualifiers.len() > 1 { Type::QualifiedGroup { qualifiers: qualifiers[1..].to_vec(), base: base.clone(), span: *span } } else { (**base).clone() };
                (Some(&qualifiers[0]), payload)
            }
            other => (None, other.clone()),
        }
    }
    // `(Wrap Expr)?` is an optional of the tag application, as bracketed; every `?` after an
    // unbracketed payload is the payload's (`Wrap Expr??` is `Wrap (Expr??)`).
    let mut levels: Vec<Span> = Vec::new();
    let mut cur = inner;
    while let Type::Nullable { inner: i, span } = cur {
        if i.parens() > 0 {
            break;
        }
        levels.push(*span);
        cur = i;
    }
    if !levels.is_empty() {
        let (lead, payload) = raw(cur);
        if lead.is_some() {
            return (lead, levels.into_iter().rev().fold(payload, |t, span| Type::Nullable { inner: Box::new(t), span }));
        }
    }
    raw(inner)
}

fn build_arms<'p>(
    nodes: &[&'p Type],
    t: &TypeDecl,
    scope: &ModuleScope<'_>,
    params: &[String],
    subst: &HashMap<String, Ty>,
    symbols: &Symbols<'p>,
) -> Built<'p> {
    struct Raw<'p> {
        ty: &'p Type,
        marked: bool,
        /// The written tag, when the leading qualifier is one.
        written: Option<String>,
        unit: bool,
        fresh: bool,
        payload: Type,
    }
    let mut raws: Vec<Raw<'p>> = Vec::new();
    for node in nodes {
        let (inner, is_marked) = marked(node);
        let (lead, payload) = split_lead(inner);
        let (written, fresh) = match lead {
            Some(q) => match lead_of(q, scope, &t.name.name) {
                Lead::Fresh => (Some(written_tag(&q.name, &t.name.name).0.to_string()), true),
                // [union-claim-arm] A provenance qualifier leading an arm is a claim on its type,
                // never a tag: the arm is the claimed bare type.
                Lead::Provenance | Lead::Known => (None, false),
            },
            None => (None, false),
        };
        let unit = lead.is_none()
            && matches!(inner, Type::Named { base, .. } if base.args.is_empty() && base.value_args.is_empty() && base.from.is_empty()
                && (self_tag(&base.name.name, &t.name.name).is_some() && !type_in_scope(&base.name.name, scope, params)
                    || !base.name.name.contains('.') && !type_in_scope(&base.name.name, scope, params)));
        let payload = if written.is_some() { payload } else { inner.clone() };
        raws.push(Raw { ty: node, marked: is_marked, written, unit, fresh, payload });
    }
    let new_style = t.row.is_some() || raws.iter().any(|r| r.marked || r.unit || r.fresh);
    let mut arms = Vec::new();
    let mut payloads = Vec::new();
    for r in raws {
        let (inner, _) = marked(r.ty);
        let (tag, auto) = match &r.written {
            Some(tag) => (tag.clone(), false),
            None if r.unit => (match inner {
                Type::Named { base, .. } => written_tag(&base.name, &t.name.name).0.to_string(),
                _ => type_text(&bare(inner)),
            }, false),
            None => match derive_arm(inner, scope, params) {
                Derived::Tag(tag) => (tag, true),
                Derived::Variable(name) => (name, true),
                Derived::No => (type_text(&bare(inner)), true),
            },
        };
        let payload_ty = if r.unit { Ty::unit_payload() } else { payload_approx(&r.payload, subst, symbols).unwrap_or(Ty::Unknown) };
        let erased = if r.unit { String::new() } else { claimed_text(&r.payload, scope) };
        let payload = (!r.unit).then(|| r.payload.clone());
        let self_qualified = match (&r.written, inner) {
            (Some(_), _) => split_lead(inner).0.is_some_and(|q| self_tag(&q.name.name, &t.name.name).is_some()),
            (None, Type::Named { base, .. }) => r.unit && self_tag(&base.name.name, &t.name.name).is_some(),
            _ => false,
        };
        arms.push(ArmSrc { ty: r.ty, tag, marked: r.marked, auto_tagged: auto, unit: r.unit, self_qualified, declared: r.unit || r.fresh, erased, payload, span: r.ty.span() });
        payloads.push(payload_ty);
    }
    Built { arms, payloads, new_style }
}

fn check_arms(arms: &[ArmSrc<'_>], t: &TypeDecl, scope: &ModuleScope<'_>, problems: &mut Vec<Problem>) {
    let params: Vec<String> = t.generics.iter().map(|g| g.name.clone()).collect();
    let mut seen: HashMap<&str, &ArmSrc<'_>> = HashMap::new();
    let own = t.name.name.rsplit('.').next().unwrap_or_default();
    // A `None` beside one other arm makes that arm's optional, not a union of several arms.
    let several = arms.iter().filter(|a| a.tag != "None").count() > 1;
    for a in arms {
        let (inner, _) = marked(a.ty);
        // [union-tag-own-name] Only a one-arm union spells its own name as its tag.
        if several && !a.auto_tagged && a.tag == own {
            problems.push(Problem::OwnNameTag { span: a.span, name: own.to_string() });
        }
        if a.auto_tagged {
            match derive_arm(inner, scope, &params) {
                Derived::Variable(name) => problems.push(Problem::UntaggedVariable { span: a.span, name }),
                Derived::No => problems.push(Problem::Untagged { span: a.span }),
                Derived::Tag(_) => {}
            }
        }
        // [union-claim-arm] Two auto-tagged arms of one bare type that differ only by their
        // claims (`Good Int | Bad Int`) need tags.
        if let Some(first) = seen.get(a.tag.as_str()) {
            let same_bare = type_text(&bare(first.payload.as_ref().unwrap_or(first.ty))) == type_text(&bare(a.payload.as_ref().unwrap_or(a.ty)));
            // A literal listed under two claim sets is `type-literal-qualified:listed-twice`'s.
            let literal = literal_arm(inner, scope, 0);
            let auto = a.auto_tagged && first.auto_tagged;
            if auto && literal && a.erased != first.erased {
                // reported by the literal rules
            } else if auto && (same_bare || a.erased == first.erased) {
                problems.push(Problem::ClaimOnly { span: a.span, tag: a.tag.clone() });
            } else {
                problems.push(Problem::DuplicateTag { span: a.span, tag: a.tag.clone() });
            }
        } else {
            seen.insert(&a.tag, a);
        }
        // [literal-other] The open arm takes the values of the literals' base that no literal
        // lists; a plain arm of that base beside it would take them as well.
        if a.auto_tagged && !a.unit {
            let text = type_text(&bare(inner));
            let lit_base = |x: &ArmSrc<'_>| match marked(x.ty).0 {
                Type::Literal { value, .. } => Some(value.base()),
                _ => None,
            };
            let open = arms.iter().any(|o| o.tag == "Other" && !o.auto_tagged && o.payload.as_ref().is_some_and(|p| type_text(p) == text));
            if open && arms.iter().any(|l| lit_base(l) == Some(text.as_str())) {
                problems.push(Problem::OverlappingBase { span: a.span, base: text });
            }
        }
        // `Union.Tag` is the arm: another thing of that name makes it ambiguous.
        let dotted = format!("{}.{}", t.name.name, a.tag);
        let own = matches!(peel(inner).1, Type::Named { base, .. } if base.name.name == dotted);
        if !own && !a.unit && type_in_scope(&dotted, scope, &[]) {
            problems.push(Problem::AmbiguousQualified { span: a.span, tag: a.tag.clone(), written: dotted });
        }
    }
}

/// Whether an arm's type is a literal, through aliases of one (`Short Port`, `type Port = "port"`).
fn literal_arm(ty: &Type, scope: &ModuleScope<'_>, depth: u32) -> bool {
    match ty {
        Type::Literal { .. } | Type::QualifiedLiteral { .. } | Type::StructArm { .. } => true,
        Type::QualifiedGroup { base, .. } => literal_arm(base, scope, depth),
        Type::Named { base, .. } if base.args.is_empty() && depth < 8 => scope
            .type_aliases
            .get(base.name.name.as_str())
            .filter(|a| a.generics.is_empty())
            .and_then(|a| a.alias.as_ref())
            .is_some_and(|body| literal_arm(body, scope, depth + 1)),
        _ => false,
    }
}

/// The edit distance of `a` and `b`, a swap of two neighbours counting one.
fn edit_distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut rows = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for (i, row) in rows.iter_mut().enumerate() {
        row[0] = i;
    }
    for j in 0..=b.len() {
        rows[0][j] = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            let mut d = (rows[i - 1][j] + 1).min(rows[i][j - 1] + 1).min(rows[i - 1][j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                d = d.min(rows[i - 2][j - 2] + 1);
            }
            rows[i][j] = d;
        }
    }
    rows[a.len()][b.len()]
}

/// Whether the tag `tag` reads as a misspelling of `name`. A typo keeps the first letter,
/// so the two share it; then `tag` is `name` with one letter added, dropped or two
/// neighbours swapped (`Mutt` for `Mut`; a changed letter, as in `Last` and `List`, is
/// more often a word of its own), or, for a tag of five letters or more that starts with
/// the same two, two letters added (`Strng` for `Str`). A plural (`Ints`) or a numbered name
/// (`Other2`) is a name of its own.
fn tag_is_close(tag: &str, name: &str) -> bool {
    let (tn, nn) = (tag.chars().count(), name.chars().count());
    if tag == name || tn < 4 || nn < 3 || tag.chars().next() != name.chars().next() {
        return false;
    }
    let plural = |long: &str, short: &str| long.strip_suffix('s') == Some(short);
    let numbered = |long: &str, short: &str| long.trim_end_matches(|c: char| c.is_ascii_digit()) == short;
    if plural(tag, name) || plural(name, tag) || numbered(tag, name) || numbered(name, tag) {
        return false;
    }
    match edit_distance(tag, name) {
        // Of one length, one edit is a changed letter or a swap: only the swap.
        1 => tn != nn || {
            let (a, b): (Vec<char>, Vec<char>) = (tag.chars().collect(), name.chars().collect());
            let diff: Vec<usize> = (0..tn).filter(|&i| a[i] != b[i]).collect();
            diff.len() == 2 && diff[1] == diff[0] + 1
        },
        // Two letters added, never changed or dropped (`Good` is no misspelt `GoodOf`).
        2 => tn == nn + 2 && tn >= 5 && tag.chars().take(2).eq(name.chars().take(2)),
        _ => false,
    }
}

/// [union-decl] A tag whose name is close to a type, qualifier or claim in scope is most
/// likely a misspelling of it: a bare name that names no type declares a tag.
fn check_tag_names(arms: &[ArmSrc<'_>], scope: &ModuleScope<'_>, generics: &[String], problems: &mut Vec<Problem>) {
    if !arms.iter().any(|a| a.declared) {
        return;
    }
    let mut names: Vec<(&str, &'static str)> = Vec::new();
    names.extend(["None", "Never", "Any"].map(|n| (n, "type")));
    names.extend(crate::types::BASIC_TYPES.iter().map(|n| (*n, "type")));
    names.extend(generics.iter().map(|n| (n.as_str(), "type")));
    names.extend(scope.structs.keys().map(|n| (*n, "type")));
    names.extend(scope.opaque_types.keys().map(|n| (*n, "type")));
    names.extend(scope.type_aliases.keys().map(|n| (*n, "type")));
    // An effect is no arm a union could hold, so a tag near one (`Thrown` beside the effect
    // `Throw`) is no misspelling of it.
    names.extend(scope.handlers.keys().map(|n| (*n, "type")));
    names.extend(BUILTIN_QUALIFIERS.iter().map(|n| (*n, "qualifier")));
    names.extend(scope.qualifiers.keys().map(|n| (*n, "qualifier")));
    names.sort();
    for a in arms.iter().filter(|a| a.declared) {
        if let Some((near, what)) = names.iter().find(|(n, _)| tag_is_close(&a.tag, n)) {
            problems.push(Problem::TagLikeType { span: a.span, tag: a.tag.clone(), near: near.to_string(), what });
        }
    }
}

/// A written arm of a set, read for the lookup.
struct WrittenArm {
    none: bool,
    /// The union the arm is qualified with (`Number` in `Number.Int`).
    qualifier: Option<String>,
    /// The tag the arm names: written, or the last segment of a qualified name.
    tag: Option<String>,
    /// A plain type (or a type under a tag): its text, claims erased.
    erased: String,
    /// The bare name of a plain arm, for a unit tag.
    name: Option<String>,
}

impl<'p> UnionTable<'p> {
    /// Collects every declared union of `program`. Needs the written keys and
    /// qualifier keys seeded on `symbols`.
    pub fn build(program: &'p Program, resolution: &Resolution<'p>, symbols: &Symbols<'p>) -> UnionTable<'p> {
        let mut table = UnionTable::default();
        let mut aliases: HashMap<(String, String), &'p Type> = HashMap::new();
        for (file, module) in program.modules.iter().enumerate() {
            let path = &program.files[file].module;
            let scope = &resolution.scopes[file];
            for item in &module.items {
                let Item::Type(t) = item else { continue };
                if let (Some(body), true) = (t.alias.as_ref(), t.generics.is_empty()) {
                    aliases.insert((path.to_string(), t.name.name.clone()), body);
                }
                if let Some(declared) = analyze(t, file, path, scope, symbols) {
                    if let Some(alias) = t.alias.as_ref() {
                        table.bodies.insert(alias as *const Type as usize);
                    }
                    // The union's own name is the type, but in a one-arm union [union-tag-scope].
                    let own = t.name.name.rsplit('.').next().unwrap_or_default();
                    for arm in declared.arms.iter().filter(|a| a.declared && !a.auto_tagged && a.tag != own) {
                        if let Some(q) = peel(marked(arm.ty).0).0.first() {
                            table.tag_quals.insert(q as *const TypeRef as usize, !arm.unit);
                        }
                    }
                    table.by_decl.insert(t as *const TypeDecl as usize, declared);
                }
            }
        }
        table.refuse_mutual_recursion(&aliases);
        table
    }

    /// [union-recursive] A declared union that reaches itself through another declared union's
    /// payload is refused where the arm that continues the cycle is written. Its references stay
    /// names, as a union's own are, so the declarations lower finitely and the refusal is all there is.
    fn refuse_mutual_recursion(&mut self, aliases: &HashMap<(String, String), &'p Type>) {
        let decls: Vec<usize> = self.by_decl.keys().copied().collect();
        let names: HashMap<usize, String> = decls.iter().map(|&d| (d, self.by_decl[&d].decl.name.name.clone())).collect();
        // A payload holds `name` when it writes it, or writes an alias of the same module that does.
        fn holds(ty: &Type, name: &str, module: &str, aliases: &HashMap<(String, String), &Type>, depth: usize) -> bool {
            mentions(ty, name)
                || depth < 8 && aliases.iter().any(|((m, alias), body)| m == module && mentions(ty, alias) && holds(body, name, module, aliases, depth + 1))
        }
        let edges = |from: usize| -> Vec<usize> {
            let d = &self.by_decl[&from];
            let module = d.module.to_string();
            decls
                .iter()
                .copied()
                .filter(|&to| to != from && self.by_decl[&to].module == d.module && d.arms.iter().any(|a| a.payload.as_ref().is_some_and(|p| holds(p, &names[&to], &module, aliases, 0))))
                .collect()
        };
        let reaches = |start: usize, goal: usize| -> bool {
            let mut seen = vec![start];
            let mut stack = vec![start];
            while let Some(at) = stack.pop() {
                for next in edges(at) {
                    if next == goal {
                        return true;
                    }
                    if !seen.contains(&next) {
                        seen.push(next);
                        stack.push(next);
                    }
                }
            }
            false
        };
        let mut found: Vec<(usize, Span, String)> = Vec::new();
        for &d in &decls {
            let next = edges(d).into_iter().find(|&n| reaches(n, d));
            let Some(n) = next else { continue };
            let decl = &self.by_decl[&d];
            let module = decl.module.to_string();
            if let Some(arm) = decl.arms.iter().find(|a| a.payload.as_ref().is_some_and(|p| holds(p, &names[&n], &module, aliases, 0))) {
                found.push((d, arm.span, names[&n].clone()));
            }
        }
        for (d, span, name) in found {
            if let Some(declared) = self.by_decl.get_mut(&d) {
                declared.recursive = true;
                declared.problems.push(Problem::MutualRecursion { span, name });
            }
        }
    }

    /// [union-tag-scope] Every declared tag of the table, with where each is written in the
    /// program. A use is a bare or qualified name, an application, an `is` head or a
    /// type, that the scope of its file reads as the tag (what a rename moves).
    pub fn tag_sites(&self, program: &'p Program, resolution: &Resolution<'p>, files: &[usize]) -> Vec<TagSiteSrc> {
        use salvo_syntax::ast::Expr;
        use salvo_syntax::visit::Visitor;
        struct Collect<'a, 'p> {
            table: &'a UnionTable<'p>,
            scope: &'a ModuleScope<'p>,
            writer: &'a Writer<'a>,
            hits: Vec<(usize, usize, Span)>,
        }
        impl Collect<'_, '_> {
            fn note(&mut self, name: &str, span: Span) {
                if let Looked::Hit(hit) = self.table.declared_tag(self.scope, self.writer, name, None, None) {
                    let last = name.rsplit('.').next().unwrap_or(name);
                    let span = if name.contains('.') { Span::new(span.end.saturating_sub(last.len() as u32), span.end) } else { span };
                    self.hits.push((hit.declared.decl as *const TypeDecl as usize, hit.arm, span));
                }
            }
        }
        impl Visitor for Collect<'_, '_> {
            fn visit_expr(&mut self, expr: &Expr) {
                match expr {
                    Expr::Ident(id) => self.note(&id.name, id.span),
                    Expr::Tag { tag, .. } => self.note(&tag.name, tag.span),
                    Expr::Field { base, field, .. } => {
                        if let Expr::Ident(u) = &**base {
                            self.note(&format!("{}.{}", u.name, field.name), field.span);
                        }
                    }
                    _ => {}
                }
            }
            fn visit_type_ref(&mut self, r: &TypeRef) {
                if r.args.is_empty() && r.value_args.is_empty() && r.at.is_none() {
                    self.note(&r.name.name, r.name.span);
                }
            }
            // [let-arm] The tag of `let Neg child = x`.
            fn visit_stmt(&mut self, stmt: &salvo_syntax::ast::Stmt) {
                if let salvo_syntax::ast::Stmt::Let { pattern: salvo_syntax::ast::Pattern::Arm { tag, .. }, .. } = stmt {
                    self.note(&tag.name, tag.span);
                }
            }
        }
        let mut by_arm: HashMap<(usize, usize), TagSiteSrc> = HashMap::new();
        for d in self.by_decl.values() {
            let own = d.decl.name.name.rsplit('.').next().unwrap_or_default();
            for (i, a) in d.arms.iter().enumerate() {
                // A one-arm union named as its tag (`type Code = Code Int`) is the type and the tag
                // at once: its name is not a tag's to rename.
                if d.arms.len() == 1 && a.tag == own {
                    continue;
                }
                if let Some(span) = a.tag_span() {
                    let taken = d.arms.iter().map(|o| o.tag.clone()).collect();
                    by_arm.insert((d.decl as *const TypeDecl as usize, i), TagSiteSrc { file: d.file, span, uses: Vec::new(), taken });
                }
            }
        }
        for &file in files {
            let (Some(module), Some(scope)) = (program.modules.get(file), resolution.scopes.get(file)) else { continue };
            let writer = Writer { module: &program.files[file].module };
            let mut c = Collect { table: self, scope, writer: &writer, hits: Vec::new() };
            for item in &module.items {
                crate::check_cache::walk_item(&mut c, item);
            }
            for (decl, arm, span) in c.hits {
                if let Some(site) = by_arm.get_mut(&(decl, arm)) {
                    if site.span != span || file != site.file {
                        site.uses.push((file, span));
                    }
                }
            }
        }
        let mut out: Vec<_> = by_arm.into_values().collect();
        out.sort_by_key(|t| (t.file, t.span.start));
        out
    }

    /// [union-tag-own-name] Whether a declared union of that name wrote it as an arm's tag in
    /// a union of several arms (refused at the arm).
    pub fn refuses_own_name(&self, name: &str) -> bool {
        self.by_decl.values().any(|d| d.problems.iter().any(|p| matches!(p, Problem::OwnNameTag { name: n, .. } if n == name)))
    }

    /// What `decl` declares, when it declares a union.
    pub fn declared(&self, decl: &TypeDecl) -> Option<&Declared<'p>> {
        self.by_decl.get(&(decl as *const TypeDecl as usize))
    }

    /// Every declared union of the table.
    pub fn iter(&self) -> impl Iterator<Item = &Declared<'p>> {
        self.by_decl.values()
    }

    /// Whether `decl` declares a union with a tag, a `?` arm, a row or a unit
    /// arm: one whose uses are not built yet.
    pub fn is_new_style(&self, decl: &TypeDecl) -> bool {
        self.declared(decl).is_some_and(|d| d.new_style)
    }

    /// Whether `ty` is the alias body of a declared union.
    pub fn is_body(&self, ty: &Type) -> bool {
        self.bodies.contains(&(ty as *const Type as usize))
    }

    /// [literal-other] The unions of literals in scope with the open arm `Other` that list `lit`,
    /// through a named arm too (`Kms | "X" | Other Str`): where `Other lit` would be the listed arm.
    pub fn open_unions_listing(&self, scope: &ModuleScope<'p>, writer: &Writer<'_>, lit: &salvo_syntax::ast::TypeLit) -> Vec<String> {
        let visible = self.visible(scope, writer);
        fn lists(d: &Declared<'_>, lit: &salvo_syntax::ast::TypeLit, visible: &[(String, &Declared<'_>)], depth: usize) -> bool {
            depth < 16
                && d.arms.iter().any(|a| match marked(a.ty).0 {
                    Type::Literal { value, .. } => value == lit,
                    Type::Named { qualifiers, base, .. } if qualifiers.is_empty() && base.args.is_empty() => {
                        visible.iter().any(|(n, o)| *n == base.name.name && lists(o, lit, visible, depth + 1))
                    }
                    _ => false,
                })
        }
        let open = |d: &Declared<'p>| d.arms.iter().any(|a| a.tag == salvo_syntax::known::OTHER_TAG) && d.arms.iter().any(|a| matches!(marked(a.ty).0, Type::Literal { .. }));
        visible.iter().filter(|(_, d)| open(d) && lists(d, lit, &visible, 0)).map(|(n, _)| n.clone()).collect()
    }

    /// The declared unions visible in `scope` to a writer in `writer`, each
    /// with the name it is visible under. A std writer sees std's unions only.
    pub fn visible<'a>(&'a self, scope: &ModuleScope<'p>, writer: &Writer<'_>) -> Vec<(String, &'a Declared<'p>)> {
        let mut out: Vec<(String, &Declared<'p>)> = Vec::new();
        for (name, decl) in &scope.type_aliases {
            let Some(d) = self.declared(decl) else { continue };
            if writer.module.is_std_rooted() && !d.module.is_std_rooted() {
                continue;
            }
            if !out.iter().any(|(_, o)| std::ptr::eq(*o, d)) {
                out.push((name.to_string(), d));
            }
        }
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out
    }

    /// What the tag `name` (`Ok`, or qualified `Result.Ok`) names in `scope`
    /// [union-tag-scope]. `expected` is the key of the union the position
    /// expects, which picks among several and wins over a type of the name.
    pub fn resolve_tag(&self, scope: &ModuleScope<'p>, writer: &Writer<'_>, name: &str, expected: Option<&str>) -> TagLookup {
        match self.lookup(scope, writer, name, expected, None, false) {
            Looked::Hit(hit) => TagLookup::Union { union: hit.visible, arm: hit.arm, qualified: hit.qualified },
            Looked::Ambiguous(names) => TagLookup::Ambiguous(names.into_iter().map(|(n, _)| n).collect()),
            Looked::Type | Looked::Both(_) => TagLookup::Type,
            Looked::Unknown => TagLookup::Unknown,
        }
    }

    /// The **declared** tag `name` names in `scope`: a tag a union declares as
    /// its own (a written tag no qualifier answers to, a payload-less one), the
    /// tags of Phase 1's `tag` item kept as the unions' [union-tag-apply].
    ///
    /// `expected` is the key of the union the position expects (`Result` for a return
    /// into `Result<Int, Str>`), which picks it among several unions that declare `name`;
    /// otherwise `fits` says whether a union holds the type the position expects: among
    /// several, the one it alone accepts is meant.
    /// [union-tag-scope] Whether `r` is the tag a declaration writes leading one of its own
    /// arms (`Bool` in `type V = … | Bool Bool`), and if so whether that arm has a payload:
    /// there the tag wins over a type of the same name.
    pub fn tag_written_at(&self, r: &TypeRef) -> Option<bool> {
        self.tag_quals.get(&(r as *const TypeRef as usize)).copied()
    }

    pub fn declared_tag<'a>(&'a self, scope: &ModuleScope<'p>, writer: &Writer<'_>, name: &str, expected: Option<&str>, fits: Option<&dyn Fn(&Declared<'p>) -> bool>) -> Looked<'a, 'p> {
        self.lookup(scope, writer, name, expected, fits, true)
    }

    /// Any arm of a union under the tag `name` (a declared one or not), qualified
    /// (`Number.Int`) or bare.
    pub fn any_tag<'a>(&'a self, scope: &ModuleScope<'p>, writer: &Writer<'_>, name: &str) -> Looked<'a, 'p> {
        self.lookup(scope, writer, name, None, None, false)
    }

    fn lookup<'a>(&'a self, scope: &ModuleScope<'p>, writer: &Writer<'_>, name: &str, expected: Option<&str>, fits: Option<&dyn Fn(&Declared<'p>) -> bool>, declared_only: bool) -> Looked<'a, 'p> {
        let mut visible = self.visible(scope, writer);
        // A bare name of an old-style declaration's arm is a claim until every
        // declaration is checked; qualified with its union it names the arm.
        if !name.contains('.') {
            visible.retain(|(_, d)| d.new_style);
        }
        let arm_of = |d: &Declared<'p>, tag: &str| d.arms.iter().position(|a| a.tag == tag && (!declared_only || a.declared));
        if let Some((union, tag)) = name.rsplit_once('.') {
            for (vis, d) in &visible {
                if vis == union {
                    if let Some(arm) = arm_of(d, tag) {
                        return Looked::Hit(TagHit { declared: d, arm, visible: vis.clone(), qualified: true });
                    }
                }
            }
            return Looked::Unknown;
        }
        let mut found: Vec<(&String, &'a Declared<'p>, usize)> =
            visible.iter().filter_map(|(vis, d)| arm_of(d, name).map(|arm| (vis, *d, arm))).collect();
        // [union-tag-scope] A user declaration of a prelude name shadows it in its module.
        if found.iter().any(|(_, d, _)| d.module == *writer.module) {
            found.retain(|(_, d, _)| d.module == *writer.module || !d.module.is_std_core());
        }
        if let Some(key) = expected {
            if let Some((vis, d, arm)) = found.iter().find(|(_, d, _)| crate::typekey::plain(d.key) == crate::typekey::plain(key)) {
                return Looked::Hit(TagHit { declared: d, arm: *arm, visible: (*vis).clone(), qualified: false });
            }
        }
        // [literal-other] The open arm of a union of literals is the same type in every union that
        // has it over one payload (a union of literals is a subset of its base, not a nominal
        // type), so several of them are no ambiguity: among all, or among those the expected type
        // fits.
        let open = |d: &Declared<'p>, arm: usize| d.arms[arm].tag == salvo_syntax::known::OTHER_TAG && d.arms.iter().any(|a| matches!(marked(a.ty).0, Type::Literal { .. }));
        let one_open = |among: &[&(&String, &'a Declared<'p>, usize)]| {
            among.len() > 1 && among.iter().all(|(_, d, arm)| open(d, *arm) && d.arms[*arm].erased == among[0].1.arms[among[0].2].erased)
        };
        if one_open(&found.iter().collect::<Vec<_>>()) {
            return Looked::Hit(TagHit { declared: found[0].1, arm: found[0].2, visible: found[0].0.clone(), qualified: false });
        }
        if let (Some(fits), true) = (fits, found.len() > 1) {
            let holders: Vec<_> = found.iter().filter(|(_, d, _)| fits(d)).collect();
            if let [(vis, d, arm)] = holders.as_slice() {
                return Looked::Hit(TagHit { declared: d, arm: *arm, visible: (*vis).clone(), qualified: false });
            }
            if one_open(&holders) {
                let (vis, d, arm) = holders[0];
                return Looked::Hit(TagHit { declared: d, arm: *arm, visible: (*vis).clone(), qualified: false });
            }
        }
        // [union-tag-scope] A one-arm union whose tag is its own name (`type Code = Code Int`) is the
        // type of that name and the tag it declares at once.
        let own_name = found.iter().any(|(vis, d, _)| vis.as_str() == name && d.arms.len() == 1);
        if !own_name && type_in_scope(name, scope, &[]) {
            if found.is_empty() {
                return Looked::Type;
            }
            return Looked::Both(found.iter().map(|(v, d, arm)| ((*v).clone(), d.arms[*arm].unit)).collect());
        }
        match found.len() {
            0 => Looked::Unknown,
            1 => Looked::Hit(TagHit { declared: found[0].1, arm: found[0].2, visible: found[0].0.clone(), qualified: false }),
            _ => Looked::Ambiguous(found.iter().map(|(v, d, arm)| ((*v).clone(), d.arms[*arm].unit)).collect()),
        }
    }

    /// The visible unions whose arms the written arms are, each with the declared arm every
    /// written arm is, in written order; only `qualifier`'s when the set names one.
    fn holders<'a>(visible: Vec<(String, &'a Declared<'p>)>, written: &[WrittenArm], qualifier: Option<&str>) -> Vec<(&'a Declared<'p>, Vec<usize>)> {
        let mut found = Vec::new();
        for (vis, d) in visible {
            if qualifier.is_some_and(|q| q != vis) {
                continue;
            }
            let mut used: Vec<usize> = Vec::new();
            let holds = written.iter().all(|w| match d.match_arm(w) {
                Some(i) if !used.contains(&i) => {
                    used.push(i);
                    true
                }
                _ => false,
            });
            if holds {
                found.push((d, used));
            }
        }
        found
    }

    /// [union-claim-arm] The text a claimed group of a written set is matched by: `Good (A |
    /// B)` is the claim on the set `A | B`, so it is `Good AB` where one union `AB` holds `A | B`.
    fn group_text(&self, inner: &Type, scope: &ModuleScope<'p>, visible: &[(String, &Declared<'p>)]) -> Option<String> {
        let Type::QualifiedGroup { base, .. } = inner else { return None };
        let Type::Union { arms, .. } = base.as_ref() else { return None };
        let claims = claims_of(inner, scope);
        if claims.is_empty() {
            return None;
        }
        let written: Vec<WrittenArm> = arms.iter().map(|a| self.written_arm(a, scope, visible)).filter(|w| !w.none).collect();
        let found = Self::holders(visible.to_vec(), &written, None);
        let [(d, _)] = found.as_slice() else { return None };
        let name = visible.iter().find(|(_, v)| std::ptr::eq(*v, *d)).map(|(n, _)| n.clone())?;
        Some(format!("{} {name}", claims.join(" ")))
    }

    fn written_arm(&self, arm: &Type, scope: &ModuleScope<'p>, visible: &[(String, &Declared<'p>)]) -> WrittenArm {
        let (inner, _) = marked(arm);
        let (quals, node) = peel(inner);
        let plain = matches!(inner, Type::Named { qualifiers, .. } if qualifiers.is_empty());
        let none = plain && matches!(inner, Type::Named { base, .. } if base.name.name == "None" && base.args.is_empty());
        let is_union = |u: &str| visible.iter().any(|(v, _)| v == u);
        // A written tag: the first qualifier when it is no claim.
        if let Some(q) = quals.first() {
            if let Some((u, t)) = q.name.name.rsplit_once('.').filter(|(u, _)| is_union(u)) {
                return WrittenArm { none: false, qualifier: Some(u.to_string()), tag: Some(t.to_string()), erased: type_text(&bare(&payload_of(inner))), name: None };
            }
            if matches!(lead_of(q, scope, ""), Lead::Fresh) {
                return WrittenArm { none: false, qualifier: None, tag: Some(q.name.name.clone()), erased: type_text(&bare(&payload_of(inner))), name: None };
            }
        }
        if let Type::Named { base, .. } = node {
            if let Some((u, t)) = base.name.name.rsplit_once('.').filter(|(u, _)| is_union(u)) {
                let namespaced = scope.structs.contains_key(base.name.name.as_str()) || scope.opaque_types.contains_key(base.name.name.as_str());
                let d = visible.iter().find(|(v, _)| v == u).map(|(_, d)| *d);
                if d.is_some_and(|d| d.arms.iter().any(|a| a.tag == t)) || !namespaced {
                    return WrittenArm { none: false, qualifier: Some(u.to_string()), tag: Some(t.to_string()), erased: type_text(&bare(node)), name: None };
                }
            }
        }
        let name = match node {
            Type::Named { base, .. } if quals.is_empty() && base.args.is_empty() => Some(base.name.name.clone()),
            _ => None,
        };
        let erased = self.group_text(inner, scope, visible).unwrap_or_else(|| claimed_text(inner, scope));
        WrittenArm { none, qualifier: None, tag: None, erased, name }
    }

    /// The declared unions in `scope` that hold the written set `arms`
    /// [union-ceiling]. `None` when the set is no set to look up: fewer than
    /// two arms besides `None`, and none qualified or tagged (a lone type
    /// never names a ceiling).
    pub fn ceilings(&self, scope: &ModuleScope<'p>, writer: &Writer<'_>, arms: &[&Type]) -> Option<Ceilings> {
        Some(match self.locate(scope, writer, arms)? {
            Held::Mixed(names) => Ceilings::Mixed(names),
            Held::By(mut found) => {
                let mut names: Vec<String> = found.drain(..).map(|(d, _)| crate::typekey::plain(d.key).to_string()).collect();
                names.sort();
                names.dedup();
                match names.len() {
                    0 => Ceilings::None,
                    1 => Ceilings::Unique(names.remove(0)),
                    _ => Ceilings::Several(names),
                }
            }
        })
    }

    /// [union-set] The union a written set qualifies some of its arms with and not the others
    /// (`Number.Int | Long`): qualifying one arm for the whole set is retired, the set is
    /// written through its union, `Number.(Int | Long)`.
    pub fn partly_qualified(&self, scope: &ModuleScope<'p>, writer: &Writer<'_>, arms: &[&Type]) -> Option<String> {
        let visible = self.visible(scope, writer);
        let written: Vec<WrittenArm> = arms.iter().map(|a| self.written_arm(a, scope, &visible)).filter(|w| !w.none).collect();
        let qualified = written.iter().filter(|w| w.qualifier.is_some()).count();
        if written.len() >= 2 && qualified > 0 && qualified < written.len() {
            return written.iter().find_map(|w| w.qualifier.clone());
        }
        None
    }

    /// The unions that hold the written set `arms`, each with the declared
    /// arm every written arm (`None` excluded) is, in written order
    /// [union-ceiling].
    pub fn locate<'a>(&'a self, scope: &ModuleScope<'p>, writer: &Writer<'_>, arms: &[&Type]) -> Option<Held<'a, 'p>> {
        let visible = self.visible(scope, writer);
        let written: Vec<WrittenArm> = arms.iter().map(|a| self.written_arm(a, scope, &visible)).filter(|w| !w.none).collect();
        let distinguished = written.iter().any(|w| w.tag.is_some());
        if written.is_empty() || written.len() < 2 && !distinguished {
            return None;
        }
        let mut qualifiers: Vec<&String> = written.iter().filter_map(|w| w.qualifier.as_ref()).collect();
        qualifiers.sort();
        qualifiers.dedup();
        if qualifiers.len() > 1 {
            return Some(Held::Mixed(qualifiers.into_iter().cloned().collect()));
        }
        Some(Held::By(Self::holders(visible, &written, qualifiers.first().map(|q| q.as_str()))))
    }
}

/// A tag found in a declared union.
pub struct TagHit<'a, 'p> {
    pub declared: &'a Declared<'p>,
    pub arm: usize,
    /// The name the union is visible under.
    pub visible: String,
    pub qualified: bool,
}

impl<'a, 'p> TagHit<'a, 'p> {
    pub fn arm(&self) -> &'a ArmSrc<'p> {
        &self.declared.arms[self.arm]
    }

    /// Whether the tag carries a payload.
    pub fn has_payload(&self) -> bool {
        !self.arm().unit
    }
}

/// The answer of a tag lookup that keeps the arm.
pub enum Looked<'a, 'p> {
    Hit(TagHit<'a, 'p>),
    /// Several unions declare it; each one's visible name, and whether its arm is payload-less.
    Ambiguous(Vec<(String, bool)>),
    /// The name is a type here, and no union declares a tag of that name.
    Type,
    /// The name is a type here and a declared tag of these unions (each one's visible name, and
    /// whether its arm is payload-less), and the expected type is none of the unions: a
    /// use site decides by what it expects, and is ambiguous when that decides nothing.
    Both(Vec<(String, bool)>),
    Unknown,
}

/// Which declared unions hold a written set.
pub enum Held<'a, 'p> {
    Mixed(Vec<String>),
    /// Each holder with the declared arm each written arm is, in written order.
    By(Vec<(&'a Declared<'p>, Vec<usize>)>),
}

/// The part of an arm after its leading tag.
fn payload_of(inner: &Type) -> Type {
    match inner {
        Type::Named { qualifiers, base } if !qualifiers.is_empty() => Type::Named { qualifiers: qualifiers[1..].to_vec(), base: base.clone() },
        Type::QualifiedGroup { qualifiers, base, span } if qualifiers.len() > 1 => {
            Type::QualifiedGroup { qualifiers: qualifiers[1..].to_vec(), base: base.clone(), span: *span }
        }
        Type::QualifiedGroup { base, .. } => (**base).clone(),
        other => other.clone(),
    }
}

impl Declared<'_> {
    fn match_arm(&self, w: &WrittenArm) -> Option<usize> {
        if let Some(tag) = &w.tag {
            return self.arms.iter().position(|a| &a.tag == tag);
        }
        self.arms
            .iter()
            .position(|a| a.auto_tagged && a.erased == w.erased)
            .or_else(|| w.name.as_ref().and_then(|n| self.arms.iter().position(|a| a.unit && &a.tag == n)))
    }
}

/// A declaration payload's written type, lowered structurally with generics from `subst`: the
/// table is built before any type is lowered, so a payload cannot read the checker's rows yet.
// Transitional: the table's payload types are the checker's lowering of the declaration body
// (the arm list of the declaration), and this goes with them.
fn payload_approx(t: &Type, subst: &HashMap<String, Ty>, symbols: &Symbols<'_>) -> Option<Ty> {
    match t {
        Type::Literal { value, .. } | Type::QualifiedLiteral { value, .. } => Some(Ty::Lit(value.clone())),
        // [union-struct-arm] Declared away before any type is read.
        Type::StructArm { .. } => None,
        Type::Named { qualifiers, base } => {
            // A parameter under projections only (`T in s`, `Option`'s arm) is the parameter,
            // projected; under another qualifier (`Good T`) it stays approximated by its name.
            if base.args.is_empty() && qualifiers.iter().all(|q| crate::types::is_proj_name(&q.name.name)) {
                if let Some(ty) = subst.get(&base.name.name) {
                    return Some(if qualifiers.is_empty() { ty.clone() } else { crate::types::qualify_written(symbols, ty.clone(), qualifiers) });
                }
            }
            let args: Option<Vec<Ty>> = base.args.iter().map(|a| payload_approx(a, subst, symbols)).collect();
            // [type-identity] The key of what the name means where it was
            // written: a field `token: Token` in `runtime` is runtime's
            // `Token`, whichever module holds the plain key (ROADMAP §2d
            // item 8: it was judged by `args.lex`'s, which can cross the
            // wire, and given a codec that asked for one runtime's lacks).
            let named = Ty::named_plain(symbols.ref_key(base).to_string(), args?);
            // [union-tag-type] A tag among the qualifiers wraps the payload.
            Some(crate::types::qualify_written(symbols, named, qualifiers))
        }
        Type::QualifiedGroup { qualifiers, base, .. } => {
            let inner = payload_approx(base, subst, symbols)?;
            Some(crate::types::qualify_written(symbols, inner, qualifiers))
        }
        // A written set needs the declaration it is a subset of, which only the checker's
        // lowering finds: the payload stays unknown here and the checker fills it
        // (`Checker::filled_infos`).
        Type::Union { .. } => None,
        Type::Tuple { elems, .. } => {
            let elems: Option<Vec<Ty>> = elems.iter().map(|e| payload_approx(e, subst, symbols)).collect();
            Some(Ty::Tuple(elems?))
        }
        Type::Array { elem, .. } => Some(Ty::Array(Box::new(payload_approx(elem, subst, symbols)?))),
        Type::Nullable { inner, .. } => Some(Ty::optional(payload_approx(inner, subst, symbols)?)),
        Type::Spread { inner, .. } => payload_approx(inner, subst, symbols),
        Type::Marked { inner, .. } => payload_approx(inner, subst, symbols),
        Type::Fn { .. } => Some(Ty::Fn {
            contract: None,
            effects: Vec::new(),
            params: Vec::new(),
            ret: Box::new(Ty::Unknown),
        }),
    }
}

/// A tag a declaration writes and where the program uses it ([`UnionTable::tag_sites`]).
pub struct TagSiteSrc {
    pub file: usize,
    /// The tag's name where the declaration writes it.
    pub span: Span,
    /// `(file, span)` of every use, the last segment of a qualified one.
    pub uses: Vec<(usize, Span)>,
    /// The tags of every arm of the same union: the names a rename may not take.
    pub taken: Vec<String>,
}
