//! [platform-abi] What the host project of a platform root needs to see: the
//! declarations reached from the project's platform signatures (user decision
//! 2026-10-01, ABI D4 (a)).
//!
//! An implementation file compiles in the host project against generated
//! declaration files — the same definitions the build emits, with nothing
//! else of the program. This module computes *which* declarations: starting
//! from every `platform handler` (the effect it implements, its constructor
//! parameters) and every `platform fn` (its parameters and result) of the
//! project's own modules, it follows types — struct fields, type aliases,
//! union arms, effect members' signatures — to a fixed point. Each backend
//! emits exactly these, plus the runtime files they need.

use std::collections::BTreeSet;
use crate::types::UnionForm;

use salvo_syntax::ast::{EffectRef, FnDecl, Item, Type};

use crate::program::{Program, Symbols};

/// The keys of the structs, type aliases and effects the platform surface
/// reaches [type-identity] [decl-id]: each written name is followed through
/// the scope of the file that wrote it. Empty when the project declares
/// nothing platform.
pub fn platform_closure(program: &Program, symbols: &Symbols<'_>) -> BTreeSet<String> {
    closure(program, symbols, false)
}

/// [platform-factory] The same over **every** module's platform declarations,
/// std's and dependencies' included: the build emits factories for all of
/// them, since every implementation file it compiles may call one.
pub fn platform_closure_all(program: &Program, symbols: &Symbols<'_>) -> BTreeSet<String> {
    closure(program, symbols, true)
}

fn closure(program: &Program, symbols: &Symbols<'_>, all: bool) -> BTreeSet<String> {
    closure_where(program, symbols, &|unit: &crate::program::Unit<'_>| {
        // The project's own modules — std's too when the tree being built is
        // std (its files shadow the embedded copy [std-shadow]).
        all || !((unit.file.is_std && !unit.file.is_shadow) || unit.file.dependency.is_some())
    })
}

/// Whether a unit belongs to `owner`: the project (`None`) or a dependency.
fn owned_by(unit: &crate::program::Unit<'_>, owner: Option<&str>) -> bool {
    match owner {
        None => !((unit.file.is_std && !unit.file.is_shadow) || unit.file.dependency.is_some()),
        Some(dep) => unit.file.dependency.as_deref() == Some(dep),
    }
}

fn closure_where(
    program: &Program,
    symbols: &Symbols<'_>,
    include: &dyn Fn(&crate::program::Unit<'_>) -> bool,
) -> BTreeSet<String> {
    let mut walk = Walk { symbols, seen: BTreeSet::new(), queue: Vec::new() };
    for unit in program.units() {
        if !include(&unit) {
            continue;
        }
        for item in &unit.ast.items {
            match item {
                Item::Handler(h) if h.platform => {
                    for t in &h.of {
                        walk.ty(t);
                    }
                    for p in &h.params {
                        walk.ty(&p.ty);
                    }
                }
                Item::Fn(f) if f.platform => walk.signature(f),
                _ => {}
            }
        }
    }
    while let Some(name) = walk.queue.pop() {
        if let Some(s) = symbols.structs.get(name.as_str()) {
            for field in &s.fields {
                if let Some(t) = &field.ty { walk.ty(t); }
            }
            // [name-dot] A struct carries the members of the namespace of its
            // name: Kotlin nests them in its class.
            let prefix = format!("{name}.");
            for other in symbols.structs.keys().filter(|k| k.starts_with(&prefix)) {
                walk.name(other);
            }
        } else if let Some(t) = symbols.type_aliases.get(name.as_str()) {
            if let Some(alias) = &t.alias {
                walk.ty(alias);
            }
            let prefix = format!("{name}.");
            for other in symbols.structs.keys().filter(|k| k.starts_with(&prefix)) {
                walk.name(other);
            }
        } else if let Some(e) = symbols.effects.get(name.as_str()) {
            for f in &e.fns {
                walk.signature(f);
            }
            for p in &e.prereqs {
                walk.effect_ref(p);
            }
        }
    }
    walk.seen
}

struct Walk<'s, 'p> {
    symbols: &'s Symbols<'p>,
    seen: BTreeSet<String>,
    queue: Vec<String>,
}

impl Walk<'_, '_> {
    fn name(&mut self, name: &str) {
        let known = self.symbols.structs.contains_key(name)
            || self.symbols.type_aliases.contains_key(name)
            || self.symbols.effects.contains_key(name);
        if known && self.seen.insert(name.to_string()) {
            self.queue.push(name.to_string());
        }
    }

    fn signature(&mut self, f: &FnDecl) {
        for p in &f.params {
            self.ty(&p.ty);
        }
        if let Some(r) = &f.return_type {
            self.ty(r);
        }
    }

    fn effect_ref(&mut self, e: &EffectRef) {
        if let EffectRef::Effect(r) | EffectRef::Claimed { effect: r, .. } = e {
            let key = self.symbols.ref_key(r).to_string();
            self.name(&key);
            for a in &r.args {
                self.ty(a);
            }
        }
    }

    fn ty(&mut self, t: &Type) {
        match t {
            Type::Named { qualifiers, base } => {
                for q in qualifiers {
                    for a in &q.args {
                        self.ty(a);
                    }
                }
                let key = self.symbols.ref_key(base).to_string();
                self.name(&key);
                for a in &base.args {
                    self.ty(a);
                }
            }
            Type::QualifiedGroup { base, .. } => self.ty(base),
            Type::Union { arms, .. } | Type::Tuple { elems: arms, .. } => {
                for a in arms {
                    self.ty(a);
                }
            }
            Type::Array { elem, .. } | Type::Nullable { inner: elem, .. } | Type::Spread { inner: elem, .. } | Type::Marked { inner: elem, .. } => self.ty(elem),
            Type::Fn { params, ret, .. } => {
                for p in params {
                    self.ty(p);
                }
                self.ty(ret);
            }
            Type::Literal { .. } | Type::QualifiedLiteral { .. } | Type::StructArm { .. } => {}
        }
    }
}

/// [platform-abi] [platform-check] What an adapter or a platform fn's wrapper
/// checks of one value crossing from host to Salvo (user decisions
/// 2026-10-01, ABI D7, D10 C3): exactly what the Salvo type promises and
/// the host type cannot say. Computed by the checker over the *runtime*
/// shape ([type-union-arm-identity]: a base's literals are one arm), so both
/// backends render the same plan; a value that needs no check has no plan.
/// [platform-check] [platform-factory] The host boundary at one node
/// (`Checked::boundaries`): the check of what the host hands over, and the
/// factories of the union it builds — either may be absent.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Boundary {
    pub check: Option<BoundaryCheck>,
    pub factories: Option<Factories>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum BoundaryCheck {
    /// A closed literal arm: the value is one of these.
    OneOf(Vec<salvo_syntax::ast::TypeLit>),
    /// State qualifiers, each checked by running its `qualifies`: the
    /// qualifier's name and declaring module, then the check of the value
    /// under them, if any.
    /// `ty` is the value's runtime type, for a backend that must cast to it.
    Qualifies {
        quals: Vec<(String, crate::source::ModulePath)>,
        ty: crate::types::Ty,
        inner: Option<Box<BoundaryCheck>>,
    },
    /// Every element of a `List`, `Set` or array.
    Elems(Box<BoundaryCheck>),
    /// Every entry of a `Map`: keys, values.
    Entries(Option<Box<BoundaryCheck>>, Option<Box<BoundaryCheck>>),
    /// A value that may be `None`: the check applies otherwise.
    Nullable(Box<BoundaryCheck>),
    /// A runtime union of `arity` value arms: the check of each arm that has
    /// one, with the arm's runtime type. `ty` is the union's type, for a
    /// backend that names an arm by its union.
    Union { arity: usize, ty: crate::types::Ty, arms: Vec<(usize, crate::types::Ty, BoundaryCheck)> },
    /// A struct's fields that need checking.
    Struct { name: String, fields: Vec<(String, BoundaryCheck)> },
    /// A tuple's elements that need checking, by position.
    Tuple { arity: usize, elems: Vec<(usize, BoundaryCheck)> },
    /// [union-wire] A value of a subset of a named union, or of a type that holds one: it must be
    /// what `allow` admits (arms by name, as the wire names them). `ty` is the value's type, for a
    /// backend that checks by its codec.
    Wire { allow: Allow, ty: crate::types::Ty },
}

impl Allow {
    /// Whether the check walks a collection.
    pub fn walks(&self) -> bool {
        match self {
            Allow::List(_) => true,
            Allow::Opt(a) => a.walks(),
            Allow::Tuple(items) => items.iter().any(|(_, a)| a.walks()),
            Allow::Struct { fields, .. } => fields.iter().any(|(_, a)| a.walks()),
            Allow::Names(_) | Allow::Lits(_) | Allow::Refuse => false,
        }
    }
}

impl BoundaryCheck {
    /// The check with the type of every [`BoundaryCheck::Wire`] in it mapped (the IR carries its
    /// own, erased, types).
    pub fn map_wire_ty(self, f: &dyn Fn(&crate::types::Ty) -> crate::types::Ty) -> BoundaryCheck {
        use BoundaryCheck as C;
        match self {
            C::Wire { allow, ty } => C::Wire { allow, ty: f(&ty) },
            C::Qualifies { quals, ty, inner } => C::Qualifies { quals, ty, inner: inner.map(|c| Box::new(c.map_wire_ty(f))) },
            C::Elems(c) => C::Elems(Box::new(c.map_wire_ty(f))),
            C::Entries(k, v) => C::Entries(k.map(|c| Box::new(c.map_wire_ty(f))), v.map(|c| Box::new(c.map_wire_ty(f)))),
            C::Nullable(c) => C::Nullable(Box::new(c.map_wire_ty(f))),
            C::Union { arity, ty, arms } => C::Union { arity, ty: f(&ty), arms: arms.into_iter().map(|(i, t, c)| (i, t, c.map_wire_ty(f))).collect() },
            C::Struct { name, fields } => C::Struct { name, fields: fields.into_iter().map(|(n, c)| (n, c.map_wire_ty(f))).collect() },
            C::Tuple { arity, elems } => C::Tuple { arity, elems: elems.into_iter().map(|(i, c)| (i, c.map_wire_ty(f))).collect() },
            other => other,
        }
    }

    /// Whether a [`BoundaryCheck::Wire`] is in the check.
    pub fn has_wire(&self) -> bool {
        use BoundaryCheck as C;
        match self {
            C::Wire { .. } => true,
            C::OneOf(_) => false,
            C::Qualifies { inner, .. } => inner.as_ref().is_some_and(|c| c.has_wire()),
            C::Elems(c) | C::Nullable(c) => c.has_wire(),
            C::Entries(k, v) => k.as_ref().is_some_and(|c| c.has_wire()) || v.as_ref().is_some_and(|c| c.has_wire()),
            C::Union { arms, .. } => arms.iter().any(|(_, _, c)| c.has_wire()),
            C::Struct { fields, .. } => fields.iter().any(|(_, c)| c.has_wire()),
            C::Tuple { elems, .. } => elems.iter().any(|(_, c)| c.has_wire()),
        }
    }

    /// Whether the check walks a collection, whose cost grows with what the
    /// host returned — what the declaration's warning names (D10 C3).
    pub fn walks(&self) -> bool {
        match self {
            BoundaryCheck::Elems(_) | BoundaryCheck::Entries(..) => true,
            BoundaryCheck::OneOf(_) => false,
            BoundaryCheck::Wire { allow, .. } => allow.walks(),
            BoundaryCheck::Qualifies { inner, .. } => inner.as_ref().is_some_and(|c| c.walks()),
            BoundaryCheck::Nullable(c) => c.walks(),
            BoundaryCheck::Union { arms, .. } => arms.iter().any(|(_, _, c)| c.walks()),
            BoundaryCheck::Struct { fields, .. } => fields.iter().any(|(_, c)| c.walks()),
            BoundaryCheck::Tuple { elems, .. } => elems.iter().any(|(_, c)| c.walks()),
        }
    }
}

/// [union-wire] What a decoder admits at one wire position beyond its type's
/// codec: a subset of a named union admits only its arms, and a union of
/// literals only its literals. Arms are named as the wire names them (a tag, or a
/// member's qualified name). Built from the **checker's** type, since the IR
/// erases a subset to its ceiling.
#[derive(Clone, Debug, PartialEq)]
pub enum Allow {
    /// Only these arm names.
    Names(Vec<String>),
    /// Only these literals of the base type.
    Lits(Vec<salvo_syntax::ast::TypeLit>),
    /// Every element of a `List`.
    List(Box<Allow>),
    /// The payload of an optional, when present.
    Opt(Box<Allow>),
    /// A tuple's elements that are restricted, by position.
    Tuple(Vec<(usize, Allow)>),
    /// An instance of a generic struct whose type arguments hold a restriction: what each
    /// argument admits (a codec built over its arguments takes these) and, at the instance's own
    /// types, what each restricted field admits (a check of the decoded value walks these).
    Struct { args: Vec<Option<Allow>>, fields: Vec<(String, Allow)> },
    /// A subset no decoder can place a check on (`wire_allow` said `Err`): the decode fails, so a
    /// position the checker did not refuse still never admits a value outside its subset.
    Refuse,
}

/// The fields of the struct `name` at `args`, with their types at those arguments (what
/// `wire_allow` walks through a generic struct); `None` when the struct is not one a decoder
/// can look into.
pub type StructFields<'a> = &'a mut dyn FnMut(&str, &[crate::types::Ty]) -> Option<Vec<(String, crate::types::Ty)>>;

/// [union-wire] The restriction a decoder places on a value of `ty`, `None` when its codec
/// already says everything. `Err` names a subset the decoder cannot place a check on (as
/// a type argument of a struct or a union, an array element, or inside an arm's payload),
/// which is refused rather than decoded unchecked [backend-never-wrong].
pub fn wire_allow(ty: &crate::types::Ty, fields: StructFields<'_>) -> Result<Option<Allow>, crate::types::Ty> {
    wire_allow_in(ty, 0, fields)
}

fn holds_subset(ty: &crate::types::Ty, depth: usize) -> Option<crate::types::Ty> {
    use crate::types::Ty;
    // Past the limit nothing is known, which is refused rather than decoded unchecked.
    if depth > 8 {
        return Some(ty.clone());
    }
    if let Ty::Subset { ceiling, arms, .. } = ty.strip_quals() {
        if arms.len() < ceiling.info.arms.len() || ceiling.info.is_option() && ceiling.args.first().is_some_and(|p| holds_subset(p, depth + 1).is_some()) {
            return Some(ty.strip_quals().clone());
        }
        // A closed literal union is a restriction of its base too.
        if (0..ceiling.info.arms.len()).all(|k| crate::literal::arm_lit(&ceiling.arm_ty(k)).is_some()) {
            return Some(ty.strip_quals().clone());
        }
        return ceiling.args.iter().find_map(|a| holds_subset(a, depth + 1));
    }
    match ty.union_form() {
        UnionForm::Arms(xs) | UnionForm::One(Ty::Tuple(xs)) => xs.iter().find_map(|x| holds_subset(x, depth + 1)),
        UnionForm::One(Ty::Qualified { base, .. }) => holds_subset(base, depth + 1),
        UnionForm::One(Ty::Tagged { payload, .. }) => holds_subset(payload, depth + 1),
        UnionForm::One(Ty::Array(x)) => holds_subset(x, depth + 1),
        UnionForm::One(Ty::Named { args, .. }) => args.iter().find_map(|a| holds_subset(a, depth + 1)),
        _ => None,
    }
}

/// [type-literal] Whether `arms` mix literal arms with arms that are not (an open arm, `Other Str`,
/// admits any string and is no restriction): a union whose literals collapse into a base that
/// another arm shares, which no test of the value covers.
fn mixes_literals(arms: &[&crate::types::Ty]) -> bool {
    let lits = arms.iter().filter(|a| crate::literal::arm_lit(a).is_some()).count();
    lits > 0 && lits < arms.len() && !arms.iter().any(|a| crate::literal::open_payload(a).is_some())
}

fn wire_allow_in(ty: &crate::types::Ty, depth: usize, fields: StructFields<'_>) -> Result<Option<Allow>, crate::types::Ty> {
    use crate::types::Ty;
    if depth > 8 {
        return Err(ty.clone());
    }
    let base = ty.strip_quals();
    if let Ty::Subset { ceiling, arms, .. } = base {
        // [option] An optional restricts what it holds.
        if let Some(payload) = base.option_payload() {
            return Ok(wire_allow_in(payload, depth + 1, fields)?.map(|a| Allow::Opt(Box::new(a))));
        }
        let held: Vec<Ty> = arms.iter().map(|i| ceiling.arm_ty(i)).collect();
        // [type-literal] A union of literals: the value is one of them.
        let lits: Vec<salvo_syntax::ast::TypeLit> = held.iter().filter_map(|a| crate::literal::arm_lit(a).cloned()).collect();
        if !held.is_empty() && lits.len() == held.len() {
            // Literals of two bases are a union of two values at run time, which no one test covers.
            if lits.iter().any(|l| l.base() != lits[0].base()) {
                return Err(base.clone());
            }
            return Ok(Some(Allow::Lits(lits)));
        }
        if mixes_literals(&held.iter().collect::<Vec<_>>()) {
            return Err(base.clone());
        }
        // A payload that is itself restricted is not placed by name.
        if held.iter().any(|a| holds_subset(a.untag(), depth + 1).is_some()) || ceiling.args.iter().any(|a| holds_subset(a, depth + 1).is_some()) {
            return Err(base.clone());
        }
        if arms.len() < ceiling.info.arms.len() {
            // [union-unwrap] A one-arm subset that is held as its payload (`tagged_arm` says which are not) is no union at run time.
            if arms.len() == 1 && base.tagged_arm().is_none() {
                return Ok(None);
            }
            // A literal arm is a base value at run time, named by its base, not by itself.
            if held.iter().any(|a| crate::literal::arm_lit(a).is_some()) {
                return Err(base.clone());
            }
            let names = arms
                .iter()
                .map(|i| match &ceiling.info.arms[i] {
                    _ if ceiling.info.is_option() => crate::wire::member_name(&ceiling.arm_ty(i)),
                    decl => decl.tag.clone(),
                })
                .collect();
            return Ok(Some(Allow::Names(names)));
        }
        return Ok(None);
    }
    match base.union_form() {
        UnionForm::Arms(xs) => {
            let values: Vec<&Ty> = xs.iter().filter(|a| !a.is_none_ty()).collect();
            // [type-literal] A union of literals (closed): the value is one of them.
            let lits: Vec<salvo_syntax::ast::TypeLit> = values.iter().filter_map(|a| crate::literal::arm_lit(a).cloned()).collect();
            if !values.is_empty() && lits.len() == values.len() {
                if lits.iter().any(|l| l.base() != lits[0].base()) {
                    return Err(base.clone());
                }
                let admits = Allow::Lits(lits);
                return Ok(Some(if values.len() < xs.len() { Allow::Opt(Box::new(admits)) } else { admits }));
            }
            if mixes_literals(&values) {
                return Err(base.clone());
            }
            // A structural optional of one restricted value arm.
            if values.len() == 1 && values.len() < xs.len() {
                return Ok(wire_allow_in(values[0], depth + 1, fields)?.map(|a| Allow::Opt(Box::new(a))));
            }
            match xs.iter().find_map(|x| holds_subset(x, depth + 1)) {
                Some(found) => Err(found),
                None => Ok(None),
            }
        }
        UnionForm::One(Ty::Tuple(xs)) => {
            let mut out = Vec::new();
            for (i, x) in xs.iter().enumerate() {
                if let Some(a) = wire_allow_in(x, depth + 1, fields)? {
                    out.push((i, a));
                }
            }
            Ok(if out.is_empty() { None } else { Some(Allow::Tuple(out)) })
        }
        UnionForm::One(Ty::Tagged { payload, .. }) => wire_allow_in(payload, depth + 1, fields),
        UnionForm::One(Ty::Lit(l)) => Ok(Some(Allow::Lits(vec![l.clone()]))),
        UnionForm::One(Ty::Named { name, args, .. }) if name == "List" && args.len() == 1 => Ok(wire_allow_in(&args[0], depth + 1, fields)?.map(|a| Allow::List(Box::new(a)))),
        UnionForm::One(Ty::Array(x)) => Ok(wire_allow_in(x, depth + 1, fields)?.map(|a| Allow::List(Box::new(a)))),
        UnionForm::One(Ty::Named { name, args, .. }) => {
            let Some(found) = args.iter().find_map(|a| holds_subset(a, depth + 1)) else { return Ok(None) };
            // A struct is looked into at its arguments; anything else holding a subset is not placed.
            let Some(own) = fields(name, args) else { return Err(found) };
            let mut arg_allows = Vec::new();
            for a in args {
                arg_allows.push(wire_allow_in(a, depth + 1, fields)?);
            }
            let mut field_allows = Vec::new();
            for (field, fty) in &own {
                if let Some(a) = wire_allow_in(fty, depth + 1, fields)? {
                    field_allows.push((field.clone(), a));
                }
            }
            Ok(if arg_allows.iter().all(Option::is_none) && field_allows.is_empty() { None } else { Some(Allow::Struct { args: arg_allows, fields: field_allows }) })
        }
        _ => Ok(None),
    }
}

/// [platform-factory] One factory of a union at the boundary (user decisions
/// 2026-10-01, ABI D5): builds runtime arm `arm` from a `param`.
#[derive(Clone, Debug, PartialEq)]
pub struct Factory {
    /// Snake case; each backend spells it in its own case.
    pub name: String,
    /// The runtime arm, 0-based.
    pub arm: usize,
    /// The arm's runtime type: what the factory takes.
    pub param: crate::types::Ty,
    /// A literal arm's factory checks its argument (one `str(value)`, D5).
    pub check: Option<BoundaryCheck>,
}

/// [platform-factory] The factories of one union: a named one's (`FsErrors`
/// on Kotlin, `impl FsError` on Rust) or a signature's anonymous one (an
/// object named after the fn or member, `ReadToStr`).
#[derive(Clone, Debug, PartialEq)]
pub struct Factories {
    /// The runtime value arms.
    pub arity: usize,
    /// The union admits `None`.
    pub nullable: bool,
    /// The runtime type the factories return.
    pub union: crate::types::Ty,
    pub arms: Vec<Factory>,
    /// Names two or more arms would share, which get no factory (D5).
    pub dropped: Vec<String>,
}

/// [platform-factory] The snake-case name of a factory for a runtime arm of
/// type `ty`: a qualified arm by its qualifier (`Ok Int` → `ok`), a tagged arm by its
/// tag, a struct or
/// a named union by its name (`NotFound` → `not_found`), a base type by its
/// own (`Str` → `str`, `List<T>` → `list`). `None` for an arm with no name.
pub fn factory_name(ty: &crate::types::Ty) -> Option<String> {
    use crate::types::Ty;
    match ty {
        Ty::Qualified { quals, base } => quals
            .iter()
            .find(|q| !q.effect && q.name != "Mut")
            .map(|q| snake(&q.name))
            .or_else(|| factory_name(base)),
        Ty::Named { name, .. } => {
            // [decl-id] By the written name: a key's module is not part of it.
            let name = crate::typekey::plain(name);
            Some(snake(name.rsplit('.').next().unwrap_or(name)))
        }
        // [union-tag-type] A tagged arm by its tag (`Err Problem` of a `Result` → `err`).
        Ty::Tagged { tag, .. } => Some(snake(tag)),
        Ty::Tuple(_) => Some("tuple".to_string()),
        Ty::Array(_) => Some("array".to_string()),
        Ty::Lit(l) => Some(snake(l.base())),
        Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => None,
        _ => None,
    }
}

/// `NotFound` → `not_found`, `Str` → `str`, `ok` → `ok`.
pub fn snake(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_uppercase() {
            if i > 0 && !out.ends_with('_') {
                out.push('_');
            }
            out.extend(c.to_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

/// `read_to_str` → `ReadToStr`: the object of a signature's factories.
pub fn upper_camel(name: &str) -> String {
    name.split('_')
        .filter(|p| !p.is_empty())
        .map(|p| {
            let mut c = p.chars();
            match c.next() {
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                None => String::new(),
            }
        })
        .collect()
}

/// [platform-stamp] The ABI revision: what the generated files of a platform
/// root may rely on about this compiler's emission. Bumped by hand when a
/// change to the generated declarations, interfaces, adapters or factories
/// would break implementation files written against the old ones (ABI D9).
pub const ABI_REVISION: u32 = 2;

/// [platform-stamp] The stamp every generated file of a platform root carries
/// (ABI D9 (b)): `salvo-abi <revision> <signature hash>`, the hash over the
/// owner's platform signatures and everything they reach, in a canonical
/// rendering (source spacing and positions do not count). `owner` is the
/// project (`None`) or a dependency by name. `None` when the owner declares
/// nothing platform.
pub fn abi_stamp(program: &Program, symbols: &Symbols<'_>, owner: Option<&str>) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    for unit in program.units() {
        if !owned_by(&unit, owner) {
            continue;
        }
        let text = &unit.file.content;
        for item in &unit.ast.items {
            match item {
                Item::Handler(h) if h.platform => {
                    let params: Vec<String> = h.params.iter().map(|p| format!("{}: {}", p.name.name, p.ty)).collect();
                    let of: Vec<String> = h.of.iter().map(|t| t.to_string()).collect();
                    parts.push(format!(
                        "{}platform handler {}({}) for {}",
                        if h.threadsafe { "threadsafe " } else { "" },
                        h.name.name,
                        params.join(", "),
                        of.join(", ")
                    ));
                }
                Item::Fn(f) if f.platform => parts.push(format!("platform {}", canonical_fn(f, text))),
                _ => {}
            }
        }
    }
    if parts.is_empty() {
        return None;
    }
    let reached = closure_where(program, symbols, &|u| owned_by(u, owner));
    for key in &reached {
        // [decl-id] The closure holds keys; the stamp spells the written name.
        let name = crate::typekey::plain(key);
        if let Some(st) = symbols.structs.get(key.as_str()) {
            let fields: Vec<String> = st.fields.iter().map(|f| format!("{}: {}", f.name.name, f.ty.as_ref().map(|t| t.to_string()).unwrap_or_else(|| "_".into()))).collect();
            let generics: Vec<&str> = st.generics.iter().map(|g| g.name.as_str()).collect();
            parts.push(format!("struct {name}<{}> {{ {} }}", generics.join(", "), fields.join(", ")));
        } else if let Some(t) = symbols.type_aliases.get(key.as_str()) {
            if let Some(alias) = &t.alias {
                parts.push(format!("type {name} = {alias}"));
            }
        } else if let Some(e) = symbols.effects.get(key.as_str()) {
            let text = program
                .units()
                .find(|u| u.ast.items.iter().any(|i| matches!(i, Item::Effect(x) if std::ptr::eq(x, *e))))
                .map(|u| u.file.content.as_str())
                .unwrap_or("");
            let members: Vec<String> = e.fns.iter().map(|f| canonical_fn(f, text)).collect();
            parts.push(format!(
                "{}effect {name} {{ {} }}",
                if e.is_actor { "actor " } else { "" },
                members.join("; ")
            ));
        }
    }
    parts.sort();
    Some(format!("salvo-abi {ABI_REVISION} {}", crate::wire::protocol_hash(&parts.join("\n"))))
}

/// A signature in a canonical rendering: types through their `Display`, the
/// deduction clause as written with its spacing collapsed.
fn canonical_fn(f: &FnDecl, text: &str) -> String {
    let params: Vec<String> = f.params.iter().map(|p| format!("{}: {}", p.name.name, p.ty)).collect();
    let ret = f.return_type.as_ref().map(|r| format!(" -> {r}")).unwrap_or_default();
    let deductions: Vec<String> = f
        .deductions
        .iter()
        .flatten()
        .map(|d| {
            let (a, b) = (d.span.start as usize, d.span.end as usize);
            text.get(a..b).unwrap_or("").split_whitespace().collect::<Vec<_>>().join(" ")
        })
        .collect();
    format!(
        "{}fn {}({}){ret} => {}",
        if f.is_send { "send " } else { "" },
        f.name.name,
        params.join(", "),
        deductions.join(", ")
    )
}
