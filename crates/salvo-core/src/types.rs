//! Semantic type representation for the Salvo checker.
//!
//! `Ty` is the checker's view of a type: aliases expanded, `T?` desugared to
//! `T | None`, unions flattened and deduplicated, qualifiers attached as a
//! sorted set. Structural equality (`PartialEq`/`Hash`) is meaningful and is
//! used for union arm identity.

use std::collections::HashSet;
use std::fmt;
use std::sync::Arc;

use crate::union_model::View;

/// [union-model] The parameter names of a ceiling [`Ty::rebuild_set`] made:
/// no written name starts so.
pub(crate) const REWRITTEN_PARAM: &str = "#arm";

/// [lit-subset] The key every ceiling made for a set of literals starts with, followed by the
/// set's base types (`#literals<Str>`): no written name starts so.
pub(crate) const LITERAL_CEILING: &str = "#literals";

pub use crate::union_model::{ArmDecl, ArmSet, Ceiling, UnionInfo, ViewCell};

/// [type-basic] The basic types: the scalar `intrinsic type`s of
/// `std.core.basic`. `Str` is not one — it is a platform type of `std.core.string`.
pub const BASIC_TYPES: [&str; 7] = ["Byte", "Int", "Long", "Float", "Double", "Char", "Bool"];

/// [proj-handle] The two projection qualifier names: `proj` (a read-only
/// borrow of a view's source) and `ref` (a container-named handle, mutable
/// when it carries `Mut`). Both are borrows of a source and share the
/// provenance half of the machinery (fate-sharing, erasure, non-move);
/// they differ only in that `ref` may be a mutable handle and `proj` may
/// not. Code asking "is this a borrow?" consults both; the handle-specific
/// sites test `ref` alone.
pub fn is_proj_name(name: &str) -> bool {
    name == "proj" || name == "ref"
}

/// [proj-handle] The projection qualifier names as a set, for `remove_quals`.
pub fn proj_names() -> HashSet<String> {
    let mut s = HashSet::new();
    s.insert("proj".to_string());
    s.insert("ref".to_string());
    s
}

/// A qualifier applied to a type, e.g. `Ok` in `Ok Int` or `Mut` in
/// `Mut List<T>`. Generic qualifier arguments are rarely written explicitly
/// (`Ok Str` implies `Ok<Str>`), so `args` is usually empty.
///
/// [proj-type] Equality and hashing do not read `links` (see [`Ty`]'s).
#[derive(Clone, Debug)]
pub struct Qual {
    pub name: String,
    pub args: Vec<Ty>,
    /// [proj-type] A projection qualifier's (`proj`/`ref`) **links**, the
    /// chain of roots it is a projection into, outermost first; each a
    /// [`Ty::Link`]. Empty on every other qualifier. Kept apart from `args`
    /// because `ref`'s `args` carry the IR's container type and a dependent
    /// qualifier's carry value references.
    pub links: Vec<Ty>,
    /// [fn-effects] This "qualifier" names an **effect**, not a qualifier
    /// declaration. The spelling was how a producer *type* declared the
    /// effects its driving performs (user decision 2026-09-07, when a
    /// producer was an `Iter<T>` value); with the reduction to `next` a
    /// producer is a struct whose `next` is an ordinary fn, so writing an
    /// effect in qualifier position is now *refused* at declarations,
    /// naming the replacement — the `next`'s own effect list. The flag
    /// stays because the refused type still lowers (one mistake, one
    /// diagnostic) and the re-typing diagnostic still explains why such
    /// a claim could not drop.
    ///
    /// It rides in `Qual` because the spelling, the display and the erasure
    /// are a qualifier's, and it carries a flag because the *rules* are not:
    /// the variance is inverted (fewer effects fits where more are
    /// expected), it never drops, and nothing tests it at run time. A name
    /// alone could not tell the two apart here — a qualifier's name is
    /// arbitrary and so is an effect's.
    pub effect: bool,
}

impl PartialEq for Qual {
    fn eq(&self, other: &Qual) -> bool {
        self.name == other.name && self.args == other.args && (eq_links_blind() || links_eq(&self.links, &other.links)) && self.effect == other.effect
    }
}

/// [proj-type] Two chains of links one link by link, each link's roots as a
/// set (`in (a | b)` is `in (b | a)`).
fn links_eq(a: &[Ty], b: &[Ty]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(x, y)| match (x, y) {
            (Ty::Link(xs), Ty::Link(ys)) => xs.len() == ys.len() && xs.iter().all(|r| ys.contains(r)) && ys.iter().all(|r| xs.contains(r)),
            _ => x == y,
        })
}

thread_local! {
    /// [proj-type] Set while [`same_but_links`] compares: `==` on a
    /// qualifier then sets its links aside. `Hash` still reads them, so
    /// nothing may hash a type or look one up in a hashed container while
    /// it is set: [`same_but_links`] only compares.
    static EQ_LINKS_BLIND: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn eq_links_blind() -> bool {
    EQ_LINKS_BLIND.with(|b| b.get())
}

/// [proj-type] Whether two types are one but for their projections' links
/// (`Str in a` and `Str in (a | None)`): `==` with every qualifier's links set
/// aside. Equality and hashing include the links; a relation that reads the
/// links by variance ([`chain_fits`]) compares the rest this way first.
pub fn same_but_links(a: &Ty, b: &Ty) -> bool {
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            EQ_LINKS_BLIND.with(|c| c.set(self.0));
        }
    }
    let _restore = Restore(EQ_LINKS_BLIND.with(|c| c.replace(true)));
    a == b
}

impl Eq for Qual {}

impl std::hash::Hash for Qual {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.name.hash(state);
        self.args.hash(state);
        // [proj-type] Each link's roots as a set, as `links_eq` compares them.
        for l in &self.links {
            match l {
                Ty::Link(rs) => {
                    use std::hash::Hasher;
                    let sum = rs.iter().fold(0u64, |acc, r| {
                        let mut h = std::collections::hash_map::DefaultHasher::new();
                        r.hash(&mut h);
                        acc.wrapping_add(h.finish())
                    });
                    (rs.len(), sum).hash(state);
                }
                other => other.hash(state),
            }
        }
        self.effect.hash(state);
    }
}

impl Qual {
    /// [proj-type] Whether two qualifiers are one but for their links: what a
    /// relation compares before it reads the links by variance
    /// ([`chain_fits`]). `==` includes the links.
    pub fn same_but_links(&self, other: &Qual) -> bool {
        self.name == other.name && self.effect == other.effect && self.args == other.args
    }

    pub fn plain(name: impl Into<String>, args: Vec<Ty>) -> Self {
        Qual {
            name: name.into(),
            args,
            links: Vec::new(),
            effect: false,
        }
    }

    /// An effect claim in qualifier position [fn-effects].
    pub fn effect(name: impl Into<String>, args: Vec<Ty>) -> Self {
        Qual {
            name: name.into(),
            args,
            links: Vec::new(),
            effect: true,
        }
    }

    /// [proj-type] This qualifier with its arguments and its links mapped by
    /// `f`: what a substitution or a map over a type does to a qualifier.
    pub fn map_tys(&self, mut f: impl FnMut(&Ty) -> Ty) -> Qual {
        Qual {
            name: self.name.clone(),
            args: self.args.iter().map(&mut f).collect(),
            links: self.links.iter().map(&mut f).collect(),
            effect: self.effect,
        }
    }

    /// Why this qualifier may not be dropped from a type, if it may not.
    pub fn drop_block(&self) -> Option<&'static str> {
        if self.effect {
            // [fn-effects] Dropping the claim would let a producer that
            // performs effects into a position that supplies none.
            return Some(
                "an effect on a producer restricts rather than refines: dropping it \
                 would let a producer that performs effects be driven where none can \
                 be supplied",
            );
        }
        qual_drop_block(&self.name)
    }
}

/// What a call does to an argument's known qualifiers [deduce-syntax].
/// All three reduce to a removal set at the call site, computed against
/// the qualifiers the *argument* actually carries — which is what makes
/// the exhaustive form sound: it drops qualifiers the callee never
/// declared and therefore cannot have preserved.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum QualEffect {
    /// Bare `[p]`: nothing is stripped. Only sound for a parameter the
    /// body cannot invalidate — i.e. does not mutate.
    KeepAll,
    /// `[p: A B]` / `[p:]`: afterwards *exactly* these apply.
    Exhaustive(Vec<String>),
    /// `[p: -A -B]`: these are dropped, everything else survives.
    Remove(Vec<String>),
}

impl QualEffect {
    /// The qualifiers to strip from an argument that currently carries
    /// `have`.
    /// `is_provenance` exempts provenance qualifiers [qual-subject]: the
    /// stripping rule is sound only for claims about *contents*, so a
    /// claim about where the handle came from survives any call. Callers
    /// pass a predicate because only the checker knows the declarations.
    pub fn removal_set(
        &self,
        have: &[String],
        is_provenance: impl Fn(&str) -> bool,
    ) -> HashSet<String> {
        let removed: HashSet<String> = match self {
            QualEffect::KeepAll => HashSet::new(),
            QualEffect::Exhaustive(keep) => have
                .iter()
                .filter(|q| !keep.contains(q))
                .cloned()
                .collect(),
            QualEffect::Remove(drop) => {
                drop.iter().filter(|q| have.contains(q)).cloned().collect()
            }
        };
        removed
            .into_iter()
            .filter(|q| !is_provenance(q))
            .collect()
    }

    /// The qualifiers a caller may still assume, given a parameter's
    /// declared set — for signature rendering and body validation.
    pub fn kept_quals(&self, declared: &[String]) -> Vec<String> {
        match self {
            QualEffect::KeepAll => declared.to_vec(),
            QualEffect::Exhaustive(keep) => keep.clone(),
            QualEffect::Remove(drop) => declared
                .iter()
                .filter(|q| !drop.contains(q))
                .cloned()
                .collect(),
        }
    }
}

/// One parameter of a fn type's *contract* [fn-contract]: whether a call
/// through the fn value keeps the argument, which qualifier names stay
/// known, and whether the declared parameter type grants mutation
/// (`Mut`). An fn type without a written contract keeps everything (the
/// default).
///
/// [fn-type-roots] Two contracts differing only in their parameters' names
/// are one: a fn type's roots name its parameters by index, so its
/// parameter names are spelling.
#[derive(Clone, Debug)]
pub struct FnParamContract {
    pub name: Option<String>,
    pub kept: bool,
    /// What a call through this fn value does to the argument's
    /// qualifiers [deduce-syntax].
    pub effect: QualEffect,
    pub mutable: bool,
    /// [proj-infer] `[p: proj]` written on the fn type: a call's result
    /// holds a borrow of this argument.
    pub lent: bool,
}

impl PartialEq for FnParamContract {
    fn eq(&self, other: &Self) -> bool {
        self.kept == other.kept && self.effect == other.effect && self.mutable == other.mutable && self.lent == other.lent
    }
}

impl Eq for FnParamContract {}

impl std::hash::Hash for FnParamContract {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.kept.hash(state);
        self.effect.hash(state);
        self.mutable.hash(state);
        self.lent.hash(state);
    }
}

/// [cmp-carry] A **function identity** carried by a type: the `cmp` in
/// `Heap(cmp@Person)`, the `?cmp` in `Heap(?cmp) Mut List<T>`.
///
/// Not a function *value*. A fn bound into a type must have **static
/// identity** — named, top-level, capture-free (user decision 2026-09-21,
/// the ordering round's decision 12) — which is exactly what makes it something a
/// type can print, compare and substitute: `Heap(min_by_age)` and
/// `Heap(max_by_age)` are different types that refuse to mix, and no
/// closure, capture or value representation is implied anywhere.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum FnId {
    /// A named fn: a module fn (`min_by_age`), an `@`-scoped canonical
    /// (`cmp@Person`) or an intrinsic.
    ///
    /// [cmp-carry] An identity is a **declaration**, not a spelling: `module`
    /// is the declaring module (`None` only for an identity nothing
    /// resolved), so two modules' `my_hash` are two identities, and a binder
    /// filled from one calls that declaration wherever the value is read
    /// (found 2026-10-20: they compared equal by name, and the reading
    /// module's `my_hash` was the one called). `qualify` says whether it
    /// prints as `name@module`: only when the name is declared by more than
    /// one module of the program, so the usual case reads as written.
    Named { name: String, at: Option<String>, module: Option<String>, qualify: bool },
    /// [cmp-binder] `?cmp` — the **binder**: one binding per signature, in the identity
    /// domain what `Ty::Var` is in the type domain. Filled at the call site
    /// by the resolved implicit, or captured from an argument's type
    /// (the ordering round's decision 11).
    Binder(String),
}

impl FnId {
    pub fn named(name: impl Into<String>) -> FnId {
        FnId::Named {
            name: name.into(),
            at: None,
            module: None,
            qualify: false,
        }
    }

    /// The name a binding is keyed by in a substitution map. Binders share
    /// the map type variables use, and `?` is not an identifier character,
    /// so the two namespaces cannot collide.
    pub fn subst_key(name: &str) -> String {
        format!("?{name}")
    }

    /// The fn's own name — what a call of it resolves, selector aside.
    pub fn base_name(&self) -> &str {
        match self {
            FnId::Named { name, .. } | FnId::Binder(name) => name,
        }
    }
}

impl fmt::Display for FnId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FnId::Named { name, at: Some(at), .. } => write!(f, "{name}@{at}"),
            FnId::Named { name, module: Some(m), qualify: true, .. } => write!(f, "{name}@{m}"),
            FnId::Named { name, .. } => write!(f, "{name}"),
            FnId::Binder(name) => write!(f, "?{name}"),
        }
    }
}

/// [qual-const] A constant filling a qualifier's value slot.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Const {
    Int(i64),
    Char(char),
    Str(String),
}

impl Const {
    /// [qual-const] The constant a value-argument's text encodes, as the
    /// parser writes it: digits, `'c'`, or `"text"` (the text raw, between
    /// the outer quotes). `None` for anything else (a place).
    pub fn parse(text: &str) -> Option<Const> {
        if let Ok(n) = text.parse::<i64>() {
            return Some(Const::Int(n));
        }
        if let Some(inner) = text.strip_prefix('\'').and_then(|t| t.strip_suffix('\'')) {
            let mut cs = inner.chars();
            if let (Some(c), None) = (cs.next(), cs.next()) {
                return Some(Const::Char(c));
            }
            return None;
        }
        if text.len() >= 2 && text.starts_with('"') && text.ends_with('"') {
            return Some(Const::Str(text[1..text.len() - 1].to_string()));
        }
        None
    }

    /// The text `parse` reads back: what a predicate's argument path holds.
    pub fn encode(&self) -> String {
        match self {
            Const::Int(n) => n.to_string(),
            Const::Char(c) => format!("'{c}'"),
            Const::Str(s) => format!("\"{s}\""),
        }
    }

    /// The type of the value: `Int`, `Char` or `Str`.
    pub fn base(&self) -> &'static str {
        match self {
            Const::Int(_) => "Int",
            Const::Char(_) => "Char",
            Const::Str(_) => "Str",
        }
    }
}

impl fmt::Display for Const {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Const::Int(n) => write!(f, "{n}"),
            Const::Char(c) => write!(f, "{c:?}"),
            Const::Str(s) => write!(f, "{s:?}"),
        }
    }
}

/// [proj-type] **Equality and hashing are link-blind**: `==` and `Hash` read
/// neither a projection qualifier's `links` nor a struct's `roots`, so two
/// types that differ only in their roots are one type to every comparison,
/// map and set. A link names a callee's parameters until a call substitutes
/// them, and a temporary's has none, so a comparison reading them would
/// refuse calls the fate links accept; until those are in place the types
/// carry roots for reading (`Display`, [`Ty::roots_of`], the join of a
/// union's arms) and fate links decide every root check. Each comparison is
/// either a type relation (subtyping, unification, overload fit) or a
/// representation decision (IR builder, flow, backends, the latter spelled
/// [`same_repr`]); [`Ty::same_with_links`] is the exact comparison.
#[derive(Clone, Debug)]
pub enum Ty {
    /// A nominal type: `Str`, `List<Int>`, a struct, an effect, ...
    /// [proj-type] `roots` are a rooted struct's roots (`Window<T>(d)`), one
    /// [`Ty::Link`] per declared root in declaration order; empty for a type
    /// with none. A field of their own, so a site reading `args` by position
    /// never reads a root instead.
    Named { name: String, roots: Vec<Ty>, args: Vec<Ty> },
    /// [proj-type] A **link**: a set of root references, "one of"
    /// (`in (a | b)` is one link of two roots). Its elements are a place
    /// ([`Ty::ValueRef`]), a [`Ty::RootSlot`] or a [`Ty::RootParam`];
    /// [proj-mixed] `None` (no place: the value is owned on some path,
    /// [`none_root`]) is stored only beside a place, and last
    /// ([`link_owns`]), which [`link_roots`] leaves out. Only inside a
    /// projection qualifier's `links` or a `Named`'s `roots`.
    Link(Vec<Ty>),
    /// [proj-type] A root slot `?r` of a signature, by name.
    RootSlot(String),
    /// [proj-type] A fn type's own parameter as a root, by index, so fn
    /// types compare whatever their parameters are called.
    RootParam(usize),
    /// [proj-type] A type variable with a root slot, `It(?i)`: it binds a
    /// type, and its slot binds that type's roots.
    RootedVar { name: String, slot: String },
    /// [cmp-carry] A function identity in a type-argument position — the
    /// ordering a structure *holds*. Never the type of a value: it inhabits
    /// a declaration's **fn slot** (`qualifier Heap<T>(?cmp: (T, T) -> Int)`)
    /// and nothing else.
    FnName(FnId),
    /// [qual-depend] A **place** in a qualifier's value-argument block —
    /// which map a `KeyOf(m)` is about. `path` is the source spelling
    /// (`m`, `state.cache`); `roots` the fate roots the claim is bound to
    /// [fate-link] — filled where the claim attaches to a value in flow,
    /// empty in a signature or annotation template. `at` runs parallel to
    /// `roots` [qual-depend-field]: the projection of each root the claim
    /// is about, dotted (`""` the whole root, `"str"` its field, `"?"` a
    /// derivation the analysis cannot spell as a path), so `Idx(p.a)` and
    /// `Idx(p.b)` are different facts. Two claims are the same fact only
    /// when their roots and projections agree ([`same_identity`]).
    ValueRef { path: String, roots: Vec<u32>, at: Vec<String> },
    /// [qual-const] A **constant** in a qualifier's value-argument block —
    /// the third slot kind: `InRange(0, 65535) Int`. Compile-time known,
    /// so it needs no flow tracking and no invalidation; two claims agree
    /// exactly when their constants do. An `Int`, a `Char` (`Short('p')`)
    /// or a `Str` (`Prefix("arn:")`).
    Const(Const),
    /// A qualified type: `Ok Int`, `Mut NonEmpty List<T>`. Invariants:
    /// `quals` is non-empty and sorted by name; `base` is never `Qualified`.
    Qualified { quals: Vec<Qual>, base: Box<Ty> },
    /// [union-tag-type] A **tagged** type: `Good Int`, `Bad (Str | Bool)`, a union
    /// arm told apart by its declared tag. Its own variant, so a claim
    /// qualifier list ([`Ty::Qualified`]) never holds a tag: `Good (Good
    /// Int)` is a tag over a tag, not one tag. Claims live **inside** the
    /// payload ([`Ty::qualify`] puts them there); a payload-less tag carries
    /// [`Ty::unit_payload`]. Transparent where a plain payload is wanted
    /// ([`Ty::untag`]).
    Tagged { tag: String, payload: Box<Ty> },
    /// [type-literal] A literal type — the type whose one value is the
    /// literal. A subtype of its base (`"A"` of `Str`); at run time it *is*
    /// the base, and a union collapses a base's literals into one arm
    /// [type-union-arm-identity].
    Lit(salvo_syntax::ast::TypeLit),
    /// [union-model] A named union or a subset of one: `arms` are the arms of
    /// `ceiling` the type holds, the whole ceiling when it holds them all. A
    /// one-arm subset is allowed. Build one with [`Ty::subset`]; read it as a
    /// legacy union with [`Ty::union_form`]. Nothing builds one in a normal
    /// run yet.
    Subset { ceiling: Ceiling, arms: ArmSet, view: ViewCell },
    /// [union-model] A free union: its members sorted by qualified name, so
    /// one set is one type whatever order it was written in. Build one with
    /// [`Ty::free_of`].
    Free { members: Vec<Ty>, view: ViewCell },
    /// [ir-union-instance] IR types only: a named-union instance or a free
    /// union as `erase` lowers it. `view` is the positional union a backend
    /// that does not read the instance sees (what `erase` built before this
    /// variant); `key` and `args` say which instance it is (`key` is empty for
    /// a free union, whose `args` are its members). Equality, hashing and
    /// printing are the view's, so every comparison that read the positional
    /// union reads this identically; [`Ty::same_instance`] is the one that
    /// also reads the instance.
    Inst { key: String, args: Vec<Ty>, view: InstView },
    Tuple(Vec<Ty>),
    Array(Box<Ty>),
    /// A function/lambda type; `contract` carries the written per-param
    /// deduction facts [fn-contract] (`None` = keeps everything).
    Fn {
        params: Vec<Ty>,
        ret: Box<Ty>,
        contract: Option<Vec<FnParamContract>>,
        /// The effects a *call* of this fn value performs [fn-effects]:
        /// declared on the type (`(s: Str) [Logger] -> Str`) or inferred
        /// from a lambda's body. The value carries no capability — the
        /// caller supplies these at each call — so a fn value may be
        /// stored and passed freely; only *calling* it needs them in
        /// scope.
        effects: Vec<Ty>,
    },
    /// A generic type parameter in scope, e.g. `T`.
    Var(String),
    Any,
    /// The type of `return`/`break`/`continue`; subtype of everything
    /// [type-any-never].
    Never,
    /// An unknown/unchecked type. Compatible with everything; produced when
    /// the checker cannot determine a type. Never an error by itself
    /// [type-unknown-lenient].
    Unknown,
}

impl PartialEq for Ty {
    fn eq(&self, other: &Ty) -> bool {
        // [option-arms] An `Option` is the flat optional it reads as, to equality and hashing:
        // a walker that rebuilds a type through its view (`T | None`) gives back the same type.
        if self.is_bare_option() || other.is_bare_option() {
            return self.union_form() == other.union_form();
        }
        // [union-recursive] A recursive union's instance is one type whether it holds its view
        // or, at a recursive position, its name.
        if let (Ty::Inst { key: ka, args: aa, .. }, Ty::Inst { key: kb, args: ab, .. }) = (self, other) {
            if !ka.is_empty() && ka == kb && (self.is_recursive_ref() || other.is_recursive_ref()) {
                return aa == ab;
            }
        }
        // [ir-union-instance] An instance is its positional view to equality, beside any type
        // but a named or free union's set: a set is positioned in its ceiling, which an instance
        // of the same arms (the anonymous set, an erased type) is not.
        if matches!(self, Ty::Inst { .. }) || matches!(other, Ty::Inst { .. }) {
            if matches!(self, Ty::Subset { .. } | Ty::Free { .. }) || matches!(other, Ty::Subset { .. } | Ty::Free { .. }) {
                return false;
            }
            return self.union_form() == other.union_form();
        }
        match (self, other) {
            (Ty::Named { name: na, args: aa, .. }, Ty::Named { name: nb, args: ab, .. }) => na == nb && aa == ab,
            (Ty::Link(a), Ty::Link(b)) | (Ty::Tuple(a), Ty::Tuple(b)) => a == b,
            (Ty::RootSlot(a), Ty::RootSlot(b)) => a == b,
            // [proj-type-var] A rooted variable is its variable: its slot is
            // a root, which equality does not read.
            (Ty::Var(a) | Ty::RootedVar { name: a, .. }, Ty::Var(b) | Ty::RootedVar { name: b, .. }) => a == b,
            (Ty::RootParam(a), Ty::RootParam(b)) => a == b,
            (Ty::FnName(a), Ty::FnName(b)) => a == b,
            (Ty::ValueRef { path: pa, roots: ra, at: aa }, Ty::ValueRef { path: pb, roots: rb, at: ab }) => pa == pb && ra == rb && aa == ab,
            (Ty::Const(a), Ty::Const(b)) => a == b,
            (Ty::Qualified { quals: qa, base: ba }, Ty::Qualified { quals: qb, base: bb }) => qa == qb && ba == bb,
            (Ty::Tagged { tag: ta, payload: pa }, Ty::Tagged { tag: tb, payload: pb }) => ta == tb && pa == pb,
            (Ty::Lit(a), Ty::Lit(b)) => a == b,
            (Ty::Subset { ceiling: ca, arms: aa, .. }, Ty::Subset { ceiling: cb, arms: ab, .. }) => ca == cb && aa == ab,
            (Ty::Free { members: a, .. }, Ty::Free { members: b, .. }) => a == b,
            (Ty::Array(a), Ty::Array(b)) => a == b,
            (
                Ty::Fn { params: pa, ret: ra, contract: ca, effects: ea },
                Ty::Fn { params: pb, ret: rb, contract: cb, effects: eb },
            ) => pa == pb && ra == rb && fn_contracts_same(pa, ra, ca, pb, rb, cb) && ea == eb,
            (Ty::Any, Ty::Any) | (Ty::Never, Ty::Never) | (Ty::Unknown, Ty::Unknown) => true,
            _ => false,
        }
    }
}

impl Eq for Ty {}

/// [fn-type-roots] Whether two fn types' contracts are one: their entries
/// alike, and their parameters' names too where a claim in either type names
/// a parameter by name (`(xs: List<Int>, i: Idx(xs) Int)`: a claim's place
/// is not by index, so there the names are not spelling).
fn fn_contracts_same(pa: &[Ty], ra: &Ty, ca: &Option<Vec<FnParamContract>>, pb: &[Ty], rb: &Ty, cb: &Option<Vec<FnParamContract>>) -> bool {
    if ca != cb {
        return false;
    }
    let names = |c: &Option<Vec<FnParamContract>>| -> Vec<Option<String>> { c.iter().flatten().map(|e| e.name.clone()).collect() };
    let (na, nb) = (names(ca), names(cb));
    na == nb || !(claims_name(pa, ra, &na) || claims_name(pb, rb, &nb))
}

/// [fn-type-roots] Whether a claim (a qualifier's place argument) in a fn
/// type's parameters or result names one of `names`.
fn claims_name(params: &[Ty], ret: &Ty, names: &[Option<String>]) -> bool {
    fn walk(t: &Ty, names: &[Option<String>]) -> bool {
        match t.walk_form() {
            UnionForm::One(Ty::ValueRef { path, .. }) => {
                let head = path.split('.').next().unwrap_or(path);
                names.iter().flatten().any(|n| n == head)
            }
            UnionForm::One(Ty::Qualified { quals, base }) => quals.iter().any(|q| q.args.iter().any(|a| walk(a, names))) || walk(base, names),
            UnionForm::One(Ty::Named { args: xs, .. }) | UnionForm::Arms(xs) | UnionForm::One(Ty::Tuple(xs)) => xs.iter().any(|x| walk(x, names)),
            UnionForm::One(Ty::Array(x)) => walk(x, names),
            UnionForm::One(Ty::Tagged { payload, .. }) => walk(payload, names),
            // A nested fn type's claims may name an outer parameter too.
            UnionForm::One(Ty::Fn { params, ret, .. }) => params.iter().chain(std::iter::once(&**ret)).any(|x| walk(x, names)),
            _ => false,
        }
    }
    params.iter().chain(std::iter::once(ret)).any(|t| walk(t, names))
}

impl std::hash::Hash for Ty {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        // [proj-type-var] A rooted variable hashes as its variable.
        if let Ty::RootedVar { name, .. } = self {
            return Ty::Var(name.clone()).hash(state);
        }
        // [union-recursive] A recursive union's instance as its name and arguments, as
        // equality reads it.
        if let Ty::Inst { key, args, .. } = self {
            if !key.is_empty() && self.inst_is_recursive() {
                key.hash(state);
                return args.hash(state);
            }
        }
        // [option-arms] As its flat optional, as equality reads it.
        if self.is_bare_option() || matches!(self, Ty::Inst { .. }) {
            return self.union_form().hash(state);
        }
        std::mem::discriminant(self).hash(state);
        match self {
            Ty::Named { name, args, .. } => {
                name.hash(state);
                args.hash(state);
            }
            Ty::Link(xs) | Ty::Tuple(xs) => xs.hash(state),
            Ty::RootSlot(s) | Ty::Var(s) => s.hash(state),
            Ty::RootParam(i) => i.hash(state),
            Ty::RootedVar { .. } => {}
            Ty::FnName(id) => id.hash(state),
            Ty::ValueRef { path, roots, at } => {
                path.hash(state);
                roots.hash(state);
                at.hash(state);
            }
            Ty::Const(c) => c.hash(state),
            Ty::Qualified { quals, base } => {
                quals.hash(state);
                base.hash(state);
            }
            Ty::Tagged { tag, payload } => {
                tag.hash(state);
                payload.hash(state);
            }
            Ty::Lit(l) => l.hash(state),
            Ty::Subset { ceiling, arms, .. } => {
                ceiling.hash(state);
                arms.hash(state);
            }
            Ty::Free { members, .. } => members.hash(state),
            Ty::Inst { .. } => unreachable!("[ir-union-instance] hashed as its view above"),
            Ty::Array(e) => e.hash(state),
            Ty::Fn { params, ret, contract, effects } => {
                params.hash(state);
                ret.hash(state);
                contract.hash(state);
                effects.hash(state);
            }
            Ty::Any | Ty::Never | Ty::Unknown => {}
        }
    }
}

/// [proj-type] Whether two types are **one representation**: the link-blind
/// equality ([`Ty`]'s `==`) under the name a representation decision reads
/// by — the IR builder, flow, obligations and the backends choose how a
/// value is stored, passed or rendered, and a type's roots do not change
/// that yet.
pub fn same_repr(a: &Ty, b: &Ty) -> bool {
    same_but_links(a, b)
}

/// [proj-type] Whether two lists of types are one representation, element
/// by element ([`same_repr`]).
pub fn same_repr_tys(a: &[Ty], b: &[Ty]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| same_repr(x, y))
}

/// [union-tag-type] `ty` under a written qualifier run, as the approximation of a
/// declaration payload (`ceiling::payload_approx`) reads it: a name
/// that is a declared tag wraps the payload, outermost first, and every other
/// name is a claim on it, moved inside the tags as the checker's lowering
/// does (`NonEmpty Good List` is `Good NonEmpty List`). A tag is told by its
/// written name, which `Symbols::union_tags` holds.
pub fn qualify_written(symbols: &crate::program::Symbols<'_>, ty: Ty, qualifiers: &[salvo_syntax::ast::TypeRef]) -> Ty {
    let mut tags: Vec<&str> = Vec::new();
    let mut claims: Vec<Qual> = Vec::new();
    for q in qualifiers {
        if q.args.is_empty() && symbols.union_tags.contains(q.name.name.as_str()) {
            tags.push(&q.name.name);
        } else {
            claims.push(Qual { effect: false, name: symbols.qual_ref_key(q).to_string(), args: Vec::new(), links: Vec::new() });
        }
    }
    tags.iter().rev().fold(ty.qualify(claims), |payload, tag| Ty::tagged(*tag, payload))
}

/// [effect-var] What an effect variable is bound to at a call: the effects it
/// stands for, `Ty::Named { name: EFFECT_ROW, args: effects }`. Lives only in
/// a call's substitution — substituting it splices the effects into an effect
/// list and turns `eff[E]` into the handle over them — and never reaches a
/// backend. Unwritable.
pub const EFFECT_ROW: &str = "[effects]";

/// [effect-var] An effect variable nothing has bound yet, as it stands in a
/// substituted fn type's effect list: the list is **open**, and a value with
/// any effects fits it (they are what binds the variable). Unwritable.
pub const OPEN_EFFECTS: &str = "[..]";

/// [union-model] A type as a reader that tells a union from any other type sees it
/// ([`Ty::union_form`]): the arms of a union of two or more arms, or the one type otherwise.
#[derive(Clone, Copy, Debug)]
pub enum UnionForm<'a> {
    Arms(&'a Vec<Ty>),
    One(&'a Ty),
}

impl PartialEq for UnionForm<'_> {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (UnionForm::Arms(a), UnionForm::Arms(b)) => a == b,
            (UnionForm::One(a), UnionForm::One(b)) => a == b,
            // [option-arms] A bare option is its flat arms to equality.
            (UnionForm::One(t), arms @ UnionForm::Arms(_)) | (arms @ UnionForm::Arms(_), UnionForm::One(t)) if t.is_bare_option() => t.union_form() == *arms,
            _ => false,
        }
    }
}

impl std::hash::Hash for UnionForm<'_> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        match self {
            // One hash for every type that reads as these arms, so equal types hash alike.
            UnionForm::Arms(arms) => {
                0xA5u8.hash(state);
                arms.hash(state);
            }
            UnionForm::One(t) => t.hash(state),
        }
    }
}

/// [`UnionForm`] of a type the reader owns ([`Ty::into_union_form`]).
#[derive(Clone, Debug)]
pub enum UnionFormOwned {
    Arms(Vec<Ty>),
    One(Ty),
}

impl UnionFormOwned {
    /// The form as a type: the anonymous set of its arms ([`Ty::anon_union`]) when it has arms,
    /// the one type otherwise.
    pub fn into_ty(self) -> Ty {
        match self {
            UnionFormOwned::Arms(arms) => Ty::anon_union(arms),
            UnionFormOwned::One(one) => one,
        }
    }

    /// The arms the form holds, or the one type as the only arm.
    pub fn into_arms(self) -> Vec<Ty> {
        match self {
            UnionFormOwned::Arms(arms) => arms,
            UnionFormOwned::One(one) => vec![one],
        }
    }
}

impl UnionForm<'_> {
    /// The form by value.
    pub fn owned(&self) -> UnionFormOwned {
        match self {
            UnionForm::Arms(arms) => UnionFormOwned::Arms((*arms).clone()),
            UnionForm::One(one) => UnionFormOwned::One((*one).clone()),
        }
    }
}

/// [ir-union-instance] What an instance erased to: the arms of its positional union, or the one
/// type it is (a one-arm member, an optional the union model reads, a recursive position's own
/// name). The arms are what is stored ([`InstView::form`]); a rewrite builds a new view.
#[derive(Clone, Debug)]
pub struct InstView(InstViewRepr);

#[derive(Clone, Debug)]
enum InstViewRepr {
    Arms(Vec<Ty>),
    One(Box<Ty>),
}

impl InstView {
    /// The positional union of `arms`. Fewer than two are no union: none is `Never`, one is that
    /// arm, kept as written.
    pub fn arms(mut arms: Vec<Ty>) -> InstView {
        if arms.len() < 2 {
            return InstView::one(arms.pop().unwrap_or(Ty::Never));
        }
        InstView(InstViewRepr::Arms(arms))
    }

    /// The one type `t` as a view, kept as written.
    pub fn one(t: Ty) -> InstView {
        InstView(InstViewRepr::One(Box::new(t)))
    }

    /// `t` as a view: an anonymous set, or an erased `Option` (the IR's optional of a payload that
    /// is no instance, whose arms are the payload's and `None`), is its arms; any other type is one type, kept as
    /// it is.
    pub fn from_ty(t: Ty) -> InstView {
        match t {
            t if (t.is_bare_option() || t.is_anon_set()) && t.union_arms().is_some() => InstView::arms(t.union_arms().unwrap_or_default().to_vec()),
            other => InstView::one(other),
        }
    }

    /// The arms when the view is a positional union; `None` for one type (an optional the union
    /// model reads still answers [`Ty::union_arms`] through the view).
    pub fn inst_arms(&self) -> Option<&[Ty]> {
        match &self.0 {
            InstViewRepr::Arms(arms) => Some(arms),
            InstViewRepr::One(_) => None,
        }
    }

    /// The view with `f` applied to each of its arms (to the one type, for a view of one).
    pub fn map(&self, mut f: impl FnMut(&Ty) -> Ty) -> InstView {
        match &self.0 {
            InstViewRepr::Arms(arms) => InstView::arms(arms.iter().map(&mut f).collect()),
            InstViewRepr::One(t) => InstView::from_ty(f(t)),
        }
    }

    /// The arms of the view as a slice: its arms, or the one type it is.
    pub fn parts(&self) -> &[Ty] {
        match &self.0 {
            InstViewRepr::Arms(arms) => arms,
            InstViewRepr::One(t) => std::slice::from_ref(&**t),
        }
    }

    /// The view rewritten in place by `f` over each of its arms (over the one type it is).
    pub fn rewrite(&mut self, mut f: impl FnMut(&mut Ty)) {
        match &mut self.0 {
            InstViewRepr::Arms(arms) => arms.iter_mut().for_each(f),
            InstViewRepr::One(t) => {
                let mut one = (**t).clone();
                f(&mut one);
                *self = InstView::from_ty(one);
            }
        }
    }
}

impl InstView {
    /// Whether the view holds a `None` arm.
    pub fn has_none_arm(&self) -> bool {
        match self.form() {
            UnionForm::Arms(xs) => xs.iter().any(Ty::is_none_ty),
            UnionForm::One(t) => t.has_none_arm(),
        }
    }

    /// The arms of the view that are not `None`.
    pub fn value_arms(&self) -> Vec<&Ty> {
        match self.form() {
            UnionForm::Arms(xs) => xs.iter().filter(|a| !a.is_none_ty()).collect(),
            UnionForm::One(t) => t.value_arms(),
        }
    }

    /// The arms of the view, when it has several.
    pub fn union_arms(&self) -> Option<&[Ty]> {
        match self.form() {
            UnionForm::Arms(xs) => Some(xs),
            UnionForm::One(_) => None,
        }
    }

    /// The view as a type: the anonymous set of its arms ([`Ty::anon_union`]) when it has several,
    /// the one type it is otherwise.
    pub fn view_ty(&self) -> std::borrow::Cow<'_, Ty> {
        match &self.0 {
            InstViewRepr::Arms(arms) => std::borrow::Cow::Owned(Ty::anon_union(arms.clone())),
            InstViewRepr::One(t) => std::borrow::Cow::Borrowed(t),
        }
    }

    /// The arms of the instance, or the one type it is.
    pub fn form(&self) -> UnionForm<'_> {
        match &self.0 {
            InstViewRepr::Arms(arms) => UnionForm::Arms(arms),
            InstViewRepr::One(t) => UnionForm::One(t),
        }
    }
}

impl fmt::Display for InstView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.form() {
            UnionForm::Arms(arms) => write_arms(f, arms),
            UnionForm::One(t) => write!(f, "{t}"),
        }
    }
}

impl From<UnionFormOwned> for InstView {
    fn from(f: UnionFormOwned) -> InstView {
        match f {
            UnionFormOwned::Arms(arms) => InstView::arms(arms),
            UnionFormOwned::One(one) => InstView::from_ty(one),
        }
    }
}

impl From<Ty> for InstView {
    fn from(t: Ty) -> InstView {
        InstView::from_ty(t)
    }
}

/// [union-join] What [`Ty::join_arms`] makes of a join's values: the arms still to be placed in a
/// ceiling, their optional, or the one type they are. Nothing is a structural union until
/// [`JoinArms::into_ty`] says the arms stay one.
#[derive(Clone, Debug)]
pub enum JoinArms {
    One(Ty),
    Arms(Vec<Ty>),
    Option(Vec<Ty>),
}

impl JoinArms {
    /// The join as a type: the structural union of arms no ceiling holds.
    #[track_caller]
    pub fn into_ty(self) -> Ty {
        match self {
            JoinArms::One(t) => t,
            JoinArms::Arms(flat) => Ty::anon_union(flat),
            JoinArms::Option(flat) => Ty::optional(Ty::anon_union(flat)),
        }
    }
}

thread_local! {
    static RECOVERED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// [union-model] What a walker that pairs a named or free union's arms with something
/// ([`Ty::zip_union_arms`]) answers when it changes them: no ceiling holds the new arms, so they
/// are the anonymous set of them, counted. Only a program the checker refuses reaches one; a
/// program with no diagnostic that did is reported as an internal error ([`take_recovered`]). The
/// count is read by the checker for its own walk (on its thread); the IR builder and the backends
/// rebuild erased types, whose sets are instances, and never reach it.
pub fn recovered_union(arms: Vec<Ty>) -> Ty {
    RECOVERED.with(|c| c.set(c.get() + 1));
    Ty::anon_union(arms)
}

/// The count of [`recovered_union`] answers on this thread since the last call, reset to zero.
pub fn take_recovered() -> usize {
    RECOVERED.with(|c| c.replace(0))
}

/// [union-model] The key of an anonymous set ([`Ty::anon_union`]): arms no declared or free union
/// holds. The checker builds it over its types, `erase` over the erased arms; the IR and the
/// backends read it by its arms.
pub const ANON_SET_KEY: &str = "§set";

impl Ty {
    /// [union-model] The checker's anonymous set of `arms`: a union no declared or free union
    /// holds (a join the model has no ceiling for, a written set whose arm names a place), as an
    /// instance of no declaration whose view is the arms in order, each with its own qualifiers.
    /// It compares, hashes and prints as those arms. Fewer than two arms are that arm (no arm:
    /// `Never`).
    #[track_caller]
    pub fn anon_union(arms: Vec<Ty>) -> Ty {
        Ty::anon_keyed(ANON_SET_KEY, arms)
    }

    fn anon_keyed(key: &str, mut arms: Vec<Ty>) -> Ty {
        match arms.len() {
            0 => Ty::Never,
            1 => arms.pop().unwrap_or(Ty::Never),
            _ => Ty::inst(key, arms.clone(), InstView::arms(arms)),
        }
    }

    /// [union-model] Whether this is the checker's anonymous set ([`Ty::anon_union`]).
    pub fn is_anon_set(&self) -> bool {
        matches!(self, Ty::Inst { key, .. } if key == ANON_SET_KEY)
    }

    /// [union-model] The arms of an anonymous set ([`Ty::anon_union`]), when this is one.
    pub fn set_arms(&self) -> Option<&[Ty]> {
        match self {
            Ty::Inst { key, view, .. } if key == ANON_SET_KEY => view.union_arms(),
            _ => None,
        }
    }

    /// [union-model] The arms of a union no declaration holds: the anonymous set's
    /// ([`Ty::anon_union`]). A free union's instance (key `""`) names its members' union and is
    /// not one.
    pub fn anon_arms(&self) -> Option<&[Ty]> {
        self.set_arms()
    }

    /// [union-model] This type with `f` applied to each arm of its union view, for a walker that
    /// rebuilds a type it reads as a union of several arms (`f` a function of the arm alone). An
    /// instance or a set whose arms `f` leaves as they are is itself; a named union keeps its
    /// ceiling ([`Ty::rebuild_set`]: its name, tags and positions, its arms rewritten); a free
    /// union is its rewritten members; an `Option` is the optional of `f` of its payload; an
    /// instance whose arms `f` changes is the anonymous set of the new arms.
    pub fn map_union_arms(&self, mut f: impl FnMut(&Ty) -> Ty) -> Ty {
        match self {
            // [option-arms] `Option`'s `Some` stays its arm: mapping its payload adds no `None`.
            Ty::Subset { .. } if self.is_option_some() => match self.option_payload() {
                Some(p) => Ty::option_some(f(p)),
                None => self.clone(),
            },
            Ty::Subset { .. } if self.is_bare_option() => match self.option_payload() {
                Some(p) => Ty::optional(f(p)),
                None => self.clone(),
            },
            Ty::Subset { .. } | Ty::Free { .. } => match self.union_form() {
                UnionForm::Arms(_) => self.rebuild_set(&mut f).unwrap_or_else(|| unreachable!("[union-model] a set always rebuilds")),
                UnionForm::One(one) => f(one),
            },
            _ => self.zip_union_arms(|a, _| f(a)),
        }
    }

    /// [union-model] [`Ty::map_union_arms`] for a walker that pairs each arm with something at its
    /// position (another type's arm): `f` is called once per arm of the view, in order, with the
    /// arm's index. A named or free union whose arms `f` changes has no ceiling to keep them in:
    /// it is [`recovered_union`] of the new arms.
    pub fn zip_union_arms(&self, mut f: impl FnMut(&Ty, usize) -> Ty) -> Ty {
        let arms = match self.union_form() {
            UnionForm::Arms(arms) => arms,
            UnionForm::One(one) => return f(one, 0),
        };
        let mapped: Vec<Ty> = arms.iter().enumerate().map(|(i, a)| f(a, i)).collect();
        if arms.iter().zip(&mapped).all(|(a, m)| a.same_with_links(m)) {
            return self.clone();
        }
        match self {
            // An instance whose arms change is the anonymous set of the new arms, as the
            // positional union of them it was read as.
            Ty::Inst { key, .. } if key == ANON_SET_KEY => Ty::anon_union(mapped),
            Ty::Inst { .. } => Ty::anon_union(mapped),
            // [option-arms] An optional's flat arms rewritten are the optional of the rest.
            _ if self.is_bare_option() => Ty::union_of(mapped),
            _ => recovered_union(mapped),
        }
    }
}

impl Ty {
    /// [union-join] [`Ty::union_of`] without building the union: what the values join to, their
    /// arms flattened, deduplicated and `None` read as `Option` as `union_of` does.
    pub fn join_arms(arms: Vec<Ty>) -> JoinArms {
        let one = |t: Ty| JoinArms::One(t);
        let from_flat = |flat: UnionFormOwned| match flat {
            UnionFormOwned::Arms(a) => JoinArms::Arms(a),
            UnionFormOwned::One(t) => JoinArms::One(t),
        };
        if !Ty::has_none_part(&arms) {
            return from_flat(Ty::flat_form(arms, false));
        }
        let optional = |a: &Ty| matches!(a, Ty::Subset { .. }) && a.is_option();
        let mut rest: Vec<Ty> = Vec::new();
        for a in arms {
            match a {
                a if a.is_none_ty() => {}
                a if optional(&a) => rest.extend(a.option_payload().cloned()),
                a if a.anon_arms().is_some() => rest.extend(a.anon_arms().unwrap_or_default().iter().filter(|x| !x.is_none_ty()).cloned()),
                other => rest.push(other),
            }
        }
        match rest.len() {
            0 => one(Ty::none()),
            1 => one(match rest.pop().unwrap() {
                Ty::Never => Ty::none(),
                p => Ty::optional(p),
            }),
            _ => match Ty::flat_form(rest, false) {
                UnionFormOwned::Arms(a) => JoinArms::Option(a),
                UnionFormOwned::One(Ty::Never) => one(Ty::none()),
                UnionFormOwned::One(p) => one(Ty::optional(p)),
            },
        }
    }

    /// [effect-var] An effect variable's binding. Its effects are kept in
    /// one canonical order (by their spelling), since the pack they make is
    /// positional: `[Console, Tally]` found in either order is one pack type.
    pub fn effect_row(mut effects: Vec<Ty>) -> Ty {
        effects.sort_by_key(|e| e.to_string());
        effects.dedup();
        Ty::named_plain(EFFECT_ROW.to_string(), effects)
    }

    /// [effect-var] The effects a binding stands for, if this is one.
    pub fn as_effect_row(&self) -> Option<&[Ty]> {
        match self {
            Ty::Named { name, args, .. } if name == EFFECT_ROW => Some(args),
            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => None,
            _ => None,
        }
    }

    /// [effect-var] The open-list marker.
    pub fn open_effects() -> Ty {
        Ty::named_plain(OPEN_EFFECTS.to_string(), Vec::new())
    }

    pub fn is_open_effects(&self) -> bool {
        matches!(self, Ty::Named { name, .. } if name == OPEN_EFFECTS)
    }
}

/// [effect-var] The handle over a set of effects, `eff[…]`: a tuple of single
/// handles, the one handle for one effect, and `eff[]` — the empty tuple —
/// for none.
pub fn handle_over(effects: &[Ty]) -> Ty {
    let single = |e: &Ty| Ty::named_plain("Eff".to_string(), vec![e.clone()]);
    match effects {
        [one] => single(one),
        _ => Ty::Tuple(effects.iter().map(single).collect()),
    }
}

/// [effect-var] What a callee taking effect variable `E` is handed for it: the
/// **pack** of the instances, one value — the empty tuple for none, the
/// instance itself for one, a tuple of them for several. The type a backend
/// renders `E` as at that call.
pub fn effect_pack_ty(effects: &[Ty]) -> Ty {
    match effects {
        [one] => one.clone(),
        _ => Ty::Tuple(effects.to_vec()),
    }
}

/// [effect-var] Whether an expected fn type's effect list fits a value
/// performing `have`: every effect is expected, or the list is open.
pub fn effects_fit(have: &[Ty], want: &[Ty]) -> bool {
    want.iter().any(Ty::is_open_effects) || have.iter().all(|e| want.contains(e))
}

impl Ty {
    pub fn named(name: impl Into<String>) -> Ty {
        Ty::named_plain(name, Vec::new())
    }

    /// [proj-type] A nominal type with type arguments and **no roots**: for a
    /// type known to have none (a builtin, an effect, a fresh instance of a
    /// rootless declaration). A rebuild of a matched `Named` uses
    /// [`Ty::map_args`], which keeps its roots.
    pub fn named_plain(name: impl Into<String>, args: Vec<Ty>) -> Ty {
        Ty::Named {
            name: name.into(),
            roots: Vec::new(),
            args,
        }
    }

    /// [proj-type] A `Named` with its type arguments mapped by `f` and its
    /// name and roots kept; any other type is itself.
    pub fn map_args(&self, f: impl FnMut(&Ty) -> Ty) -> Ty {
        match self {
            Ty::Named { name, roots, args } => Ty::Named {
                name: name.clone(),
                roots: roots.clone(),
                args: args.iter().map(f).collect(),
            },
            other @ (Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. }) => other.clone(),
            other => other.clone(),
        }
    }

    /// [proj-type] A `Named` with its roots and its type arguments mapped by
    /// `f`, the name kept: what a substitution or a map over a type does to a
    /// nominal type. Any other type is itself.
    pub fn map_named(&self, mut f: impl FnMut(&Ty) -> Ty) -> Ty {
        match self {
            Ty::Named { name, roots, args } => Ty::Named {
                name: name.clone(),
                roots: roots.iter().map(&mut f).collect(),
                args: args.iter().map(&mut f).collect(),
            },
            other @ (Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. }) => other.clone(),
            other => other.clone(),
        }
    }

    pub fn none() -> Ty {
        Ty::named("None")
    }

    pub fn is_none_ty(&self) -> bool {
        matches!(self, Ty::Named { name, args, .. } if name == "None" && args.is_empty())
    }

    /// [type-basic] Whether this is a basic type — one of the scalar
    /// `intrinsic type`s `std.core.basic` declares — qualifiers ignored. Every
    /// operator on a basic type is the host's own; on anything else (`Str`
    /// included) an operator is a call to the function it resolved to.
    pub fn is_basic(&self) -> bool {
        matches!(self.read_as_value(), Ty::Named { name, args, .. } if args.is_empty() && BASIC_TYPES.contains(&name.as_str()))
    }

    /// [union-unwrap] The type a *value* use reads: qualifiers stripped, and a one-arm
    /// subset as its arm. A tag stays a tag here (`Good Bool` is no condition, as before).
    fn read_as_value(&self) -> &Ty {
        match self.strip_quals() {
            s @ Ty::Subset { .. } if s.is_one_arm_subset() => s.one_arm_step().unwrap_or(s).strip_quals(),
            other => other,
        }
    }

    /// Whether this is `Bool` — qualifiers ignored, since a claim about a
    /// boolean is still a boolean [expr-cond-bool].
    pub fn is_bool(&self) -> bool {
        matches!(self.read_as_value(), Ty::Named { name, args, .. } if name == "Bool" && args.is_empty())
    }

    pub fn is_unknown(&self) -> bool {
        matches!(self, Ty::Unknown)
    }

    /// [cmp-carry] The function identity this type *is*, if it is one.
    pub fn fn_id(&self) -> Option<&FnId> {
        match self {
            Ty::FnName(id) => Some(id),
            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => None,
            _ => None,
        }
    }

    /// [cmp-carry] Every binder name appearing anywhere in this type — the
    /// occurrences one signature's single binding is shared between
    /// (the ordering round's decision 11).
    pub fn binders(&self) -> Vec<String> {
        let mut out = Vec::new();
        self.collect_binders(&mut out);
        out
    }

    fn collect_binders(&self, out: &mut Vec<String>) {
        match self {
            Ty::Subset { .. } | Ty::Free { .. } | Ty::Inst { .. } => match self.walk_form() {
                UnionForm::Arms(arms) => arms.iter().for_each(|a| a.collect_binders(out)),
                UnionForm::One(one) => one.collect_binders(out),
            },
            Ty::Lit(_) => {}
            Ty::ValueRef { .. } | Ty::Const(_) => {}
            Ty::FnName(FnId::Binder(name)) => {
                if !out.iter().any(|n| n == name) {
                    out.push(name.clone());
                }
            }
            Ty::FnName(_) | Ty::Var(_) | Ty::Any | Ty::Never | Ty::Unknown => {}
            // [proj-type] Roots name places, slots and parameters, never a binder.
            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => {}
            Ty::Named { args, .. } => args.iter().for_each(|a| a.collect_binders(out)),
            Ty::Qualified { quals, base } => {
                for q in quals {
                    q.args.iter().for_each(|a| a.collect_binders(out));
                }
                base.collect_binders(out);
            }
            Ty::Tagged { payload, .. } => payload.collect_binders(out),
            Ty::Tuple(elems) => elems.iter().for_each(|e| e.collect_binders(out)),
            Ty::Array(elem) => elem.collect_binders(out),
            Ty::Fn { params, ret, .. } => {
                params.iter().for_each(|p| p.collect_binders(out));
                ret.collect_binders(out);
            }
        }
    }

    /// The type without its qualifiers.
    pub fn strip_quals(&self) -> &Ty {
        match self {
            Ty::Qualified { base, .. } => base,
            other @ (Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. }) => other,
            other => other,
        }
    }

    /// [union-tag-type] A tagged type: `tag` over `payload`.
    pub fn tagged(tag: impl Into<String>, payload: Ty) -> Ty {
        Ty::Tagged { tag: tag.into(), payload: Box::new(payload) }
    }

    /// [union-tag-type] The payload of a payload-less tag (`tag Timeout`): the
    /// empty tuple, a type no other value has.
    pub fn unit_payload() -> Ty {
        Ty::Tuple(Vec::new())
    }

    /// [union-tag-type] Whether this is a tag with no payload.
    pub fn is_unit_tag(&self) -> bool {
        matches!(self, Ty::Tagged { payload, .. } if **payload == Ty::unit_payload())
    }

    /// [union-tag-type] The type with **all** its top-level tags stripped, what a
    /// position that wants a plain payload reads (`Good (Bad Int)` is read
    /// as `Int`). Claims inside the payload stay. Tags nested in a union's
    /// arms, a type argument or a tuple are the position's own business.
    /// The payload one tag holds, as written: a tag or a one-arm subset of a named
    /// union inside it is kept (`Err Empty` holds the tag `Empty`).
    pub fn untag_tags(&self) -> &Ty {
        match self {
            Ty::Tagged { payload, .. } => payload,
            other => other,
        }
    }

    pub fn untag(&self) -> &Ty {
        let mut t = self;
        loop {
            match t {
                Ty::Tagged { payload, .. } => t = payload,
                // [union-unwrap] A one-arm subset reads as its arm's payload.
                Ty::Subset { arms, .. } if arms.len() == 1 => match t.one_arm_step() {
                    Some(arm) => t = arm,
                    None => return t,
                },
                _ => return t,
            }
        }
    }

    /// [union-unwrap] The arm a one-arm subset reads as: its one type, or the named union it holds
    /// (whose arms the subset reads as); `None` for any other type.
    pub fn one_arm_step(&self) -> Option<&Ty> {
        match (self, self.union_form()) {
            (_, UnionForm::One(t)) => Some(t),
            // [union-nominal] The arm is a named union, read as its arms: the step is to the arm.
            (Ty::Subset { ceiling, arms, view }, UnionForm::Arms(_)) if arms.len() == 1 => view.arm_or_init(|| arms.iter().next().map(|i| ceiling.arm_ty(i))),
            _ => None,
        }
    }

    /// [union-unwrap] [`Ty::one_arm_step`], or the anonymous set of the arms of the named
    /// union the one arm holds.
    pub fn one_arm_view(&self) -> std::borrow::Cow<'_, Ty> {
        match self.union_form() {
            UnionForm::One(t) => std::borrow::Cow::Borrowed(t),
            UnionForm::Arms(arms) => std::borrow::Cow::Owned(Ty::anon_union(arms.clone())),
        }
    }

    /// [union-tag-type] The type's **shape**: `untag()` followed by `strip_quals()`,
    /// what every reader of a value's shape (a field read, a dot call,
    /// indexing, `for`, a `Named` or `Fn` match) asks. Tags and claims are
    /// stripped alternately, so a claim written outside a tag cannot hide
    /// the shape.
    pub fn shape(&self) -> &Ty {
        let mut t = self;
        loop {
            match t {
                Ty::Tagged { payload, .. } => t = payload,
                Ty::Qualified { base, .. } => t = base,
                // [union-unwrap] A one-arm subset reads as its arm's payload.
                Ty::Subset { arms, .. } if arms.len() == 1 => match t.one_arm_step() {
                    Some(arm) => t = arm,
                    None => return t,
                },
                _ => return t,
            }
        }
    }

    /// [union-tag-type] The claim qualifiers the value carries, seen through its
    /// tags: `Good NonEmpty List` and `NonEmpty List` carry `NonEmpty`
    /// (`quals()` stays top-level, and a tag has none).
    pub fn claims(&self) -> &[Qual] {
        match self {
            Ty::Tagged { payload, .. } => payload.claims(),
            // [union-unwrap] A one-arm subset holds the claims of its arm.
            Ty::Subset { arms, .. } if arms.len() == 1 => self.one_arm_step().map_or(&[], Ty::claims),
            other => {
                // A qualified type is never over a tag (`qualify` writes the
                // claims inside it): were it built so, its claims would
                // not be found beyond the first layer.
                debug_assert!(!matches!(other, Ty::Qualified { base, .. } if matches!(**base, Ty::Tagged { .. })), "[union-tag-type] a qualified type's base is never a tag: {other:?}");
                other.quals()
            }
        }
    }

    /// [union-tag-type] The type without its claim qualifiers, seen through its
    /// tags (the tags are rebuilt, hence an owned type).
    pub fn strip_claims(&self) -> Ty {
        match self {
            Ty::Tagged { tag, payload } => Ty::tagged(tag.clone(), payload.strip_claims()),
            other => other.strip_quals().clone(),
        }
    }

    /// [union-tag-type] The type with `quals` applied inside its tags
    /// ([`Ty::qualify`]).
    pub fn with_claims(self, quals: Vec<Qual>) -> Ty {
        self.qualify(quals)
    }

    /// [tag-claims] Whether the value is `Mut`, seen through its tags: `Good
    /// Mut List` is as writable as `Mut List`.
    pub fn is_mut(&self) -> bool {
        self.has_claim("Mut")
    }

    /// [tag-claims] Whether the value carries the claim `name`, seen through
    /// its tags.
    pub fn has_claim(&self, name: &str) -> bool {
        self.claims().iter().any(|q| q.name == name)
    }

    /// [proj-type] [proj-handle] The with a *top-level* projection qualifier
    /// removed (nested ones — inside a union arm or a type argument — stay):
    /// what a kept, non-`Mut` position reads through a projection. Both
    /// projection flavours are stripped — read-only `proj` and the
    /// container-named handle `ref` — since both are borrows of a source.
    pub fn strip_top_proj(&self) -> Ty {
        self.clone().remove_quals(&proj_names())
    }

    /// [proj-mixed] Whether this is a projection that may hold an owned value:
    /// a root set of its top projection holds `None` (`Str in (xs | None)`).
    /// Seen through tags, as [`Ty::is_proj`].
    pub fn may_own(&self) -> bool {
        self.claims().iter().any(|q| is_proj_name(&q.name) && q.links.iter().any(link_owns))
    }

    /// [proj-mixed] This read-only projection, owned on some path too: `None`
    /// added to each of its top projection's links (`Str in xs` is `Str in
    /// (xs | None)`). A type with no such projection is itself.
    pub fn with_owned_path(&self) -> Ty {
        match self {
            Ty::Qualified { quals, base } => Ty::Qualified {
                quals: quals
                    .iter()
                    .map(|q| {
                        if !is_proj_name(&q.name) || q.links.is_empty() {
                            return q.clone();
                        }
                        let links = q.links.iter().map(|l| {
                            let mut rs = link_roots(l).to_vec();
                            rs.push(none_root());
                            Ty::Link(rs)
                        });
                        Qual { links: links.collect(), ..q.clone() }
                    })
                    .collect(),
                base: base.clone(),
            },
            other => other.clone(),
        }
    }

    /// [proj-mixed] Whether this is a projection a value owned on another
    /// path joins: a read-only `proj` with roots and no `Mut`, or a writable
    /// position (`Mut T in c`, a `ref`), which becomes `Mut T in (c | None)`.
    /// A read-only borrow of a `Mut` element (a `for` element) joins none.
    pub fn joins_owned(&self) -> bool {
        matches!(self, Ty::Qualified { quals, .. } if quals.iter().any(|q| is_proj_name(&q.name) && !q.links.is_empty())
            && (quals.iter().any(|q| q.name == "ref") || !quals.iter().any(|q| q.name == "Mut")))
    }

    /// [proj-type] [proj-handle] Whether the type is a projection at its top
    /// level — either flavour: read-only `proj`, or the container-named
    /// mutable handle `ref`. Most of the compiler asks only "is this a
    /// borrow of a source?", for which both answer yes (fate-sharing,
    /// erasure, non-moveability); the handle-specific sites use
    /// [`Ty::is_ref`] instead. [tag-claims] Seen through tags: a tag
    /// holds the claims of its payload, so `Good (X in xs)` is a projection.
    pub fn is_proj(&self) -> bool {
        self.claims().iter().any(|q| is_proj_name(&q.name))
    }

    /// [proj-handle] Whether the type is a **`ref` handle** at its top level
    /// — the container-named projection that may carry `Mut` and be a
    /// mutable element handle. A plain `proj` is a read-only view's borrow
    /// and never a handle; only `ref` is. (The category split that
    /// [proj-handle] draws: `proj` = read-only borrow, `in c` = handle into
    /// `c`.) [tag-claims] Seen through tags, as [`Ty::is_proj`].
    pub fn is_ref(&self) -> bool {
        self.claims().iter().any(|q| q.name == "ref")
    }

    /// The qualifiers at the type's own top level. A tag has none: a reader of
    /// what a *value* claims asks [`Ty::claims`], which sees through tags.
    pub fn quals(&self) -> &[Qual] {
        match self {
            Ty::Qualified { quals, .. } => quals,
            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => &[],
            _ => &[],
        }
    }

    /// [fn-effects] The effect claims this producer type carries, as
    /// effect types, in the **canonical order**: sorted, because the
    /// generated trait is per effect *set* and `qualify` normalizes
    /// qualifier order anyway, so two producers written the two ways must
    /// agree on their machine's parameter order. [tag-claims] Seen through
    /// tags, as [`Ty::claims`].
    pub fn effect_claims(&self) -> Vec<Ty> {
        let mut out: Vec<Ty> = self
            .claims()
            .iter()
            .filter(|q| q.effect)
            .map(|q| Ty::named_plain(q.name.clone(), q.args.clone()))
            .collect();
        out.sort_by_key(|t| t.to_string());
        out
    }

    /// Applies additional qualifiers to a type (merging and re-sorting).
    pub fn qualify(self, mut new_quals: Vec<Qual>) -> Ty {
        if new_quals.is_empty() {
            return self;
        }
        // [union-tag-type] Claims live inside a tag.
        if let Ty::Tagged { tag, payload } = self {
            return Ty::Tagged { tag, payload: Box::new(payload.qualify(new_quals)) };
        }
        let (mut quals, base) = match self {
            Ty::Qualified { quals, base } => (quals, *base),
            other @ (Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. }) => (Vec::new(), other),
            other => (Vec::new(), other),
        };
        // [proj-type] The newly applied qualifiers are the outer ones: their
        // links come first in a merged chain.
        let outer_from = quals.len();
        quals.append(&mut new_quals);
        // [copy-scalar-free] `Int in _` is `Int`: a borrowed Copy scalar is
        // the value itself on both backends, so the qualifier is erased
        // rather than carried, its links with it.
        if is_copy_scalar(&base) {
            quals.retain(|q| !is_proj_name(&q.name));
        }
        let mut quals = merge_proj_quals(quals, outer_from);
        quals.sort_by(|a, b| a.name.cmp(&b.name));
        // [qual-depend-field] One claim per fact: a dependent claim rooted to
        // the same identity under another spelling is the same claim.
        let mut unique: Vec<Qual> = Vec::with_capacity(quals.len());
        for q in quals {
            if !unique.iter().any(|u| same_claim(u, &q)) {
                unique.push(q);
            }
        }
        let quals = unique;
        debug_assert!(quals.iter().filter(|q| is_proj_name(&q.name)).count() <= 1, "[proj-type] one projection qualifier per type");
        if quals.is_empty() {
            return base;
        }
        Ty::Qualified {
            quals,
            base: Box::new(base),
        }
    }

    /// [proj-type] [fate-link] Whether this type's **rendering leads with a
    /// `proj`**, which is what a hover has to know before prefixing one of its
    /// own: `get` answers `(T in list)?`, so the borrow is already on
    /// the type line and a second `proj` would be the same claim written twice
    /// (the `((T in _) in _)?` the heap demo reported).
    ///
    /// Display-shaped on purpose, because that is the question: a `proj` leads
    /// when it is a qualifier of this type, or when this is an optional printed
    /// as `X?` whose `X` leads with one. Anywhere deeper it appears inside the
    /// rendering rather than in front of it, and a prefix is still informative.
    pub fn presents_proj(&self) -> bool {
        match self.walk_form() {
            UnionForm::One(Ty::Qualified { quals, .. }) => quals.iter().any(|q| is_proj_name(&q.name)),
            UnionForm::Arms(arms) => {
                let value: Vec<&Ty> = arms.iter().filter(|a| !a.is_none_ty()).collect();
                value.len() == 1 && arms.len() == 2 && value[0].presents_proj()
            }
            UnionForm::One(Ty::Link(_)) | UnionForm::One(Ty::RootSlot(_)) | UnionForm::One(Ty::RootParam(_)) | UnionForm::One(Ty::RootedVar { .. }) => false,
            _ => false,
        }
    }

    /// The type with the named qualifiers removed (a no-op when none
    /// match); collapses to the base type when no qualifiers remain
    /// [deduce-consume].
    pub fn remove_quals(self, names: &HashSet<String>) -> Ty {
        match self {
            // [union-tag-type] Claims live inside a tag.
            Ty::Tagged { tag, payload } => Ty::Tagged { tag, payload: Box::new(payload.remove_quals(names)) },
            Ty::Qualified { quals, base } => {
                let quals: Vec<Qual> = quals
                    .into_iter()
                    .filter(|q| !names.contains(&q.name))
                    .collect();
                if quals.is_empty() {
                    *base
                } else {
                    Ty::Qualified { quals, base }
                }
            }
            // [tag-claims] The claims of a one-arm subset are its arm's narrowed payload's: they come
            // out of it, and a payload that is the declared one again is no narrowing.
            Ty::Subset { ceiling, arms, .. } if arms.len() == 1 && !ceiling.narrowed.is_empty() => {
                let mut out = ceiling.plain();
                for (i, payload) in &ceiling.narrowed {
                    let stripped = payload.clone().remove_quals(names);
                    if stripped != out.arm_payload(*i) {
                        out = out.with_narrowed(*i, stripped);
                    }
                }
                Ty::subset(out, arms)
            }
            other @ (Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. }) => other,
            other => other,
        }
    }

    /// Builds a normalized union: flattens nested unions, drops `Never`
    /// arms, deduplicates (keeping first occurrence). Returns the single arm
    /// directly when only one remains. [qual-depend-field] Two arms are one
    /// when they are one type spelled two ways (`same_but_spelling`): a
    /// claim spelled `Idx(str) Int` and `Idx(a.str) Int` about one value is
    /// one arm.
    #[track_caller]
    pub fn union_of(arms: Vec<Ty>) -> Ty {
        Ty::union_of_in(arms, false)
    }

    /// [union-nominal] The arms of a named union as one union: a subset arm
    /// (a named union used as an arm of another) stays the one arm it is, where
    /// [`Ty::union_of`] reads it as the arms it holds. A declaration's body and
    /// a ceiling's view are built so.
    #[track_caller]
    pub fn union_of_arms(arms: Vec<Ty>) -> Ty {
        Ty::union_of_in(arms, true)
    }

    #[track_caller]
    fn union_of_in(arms: Vec<Ty>, keep_named: bool) -> Ty {
        // [option-arms] `Option`'s `Some` alone is itself, whose flat view is its payload.
        if let [one] = arms.as_slice() {
            if matches!(one, Ty::Subset { .. }) && one.is_option_some() {
                return one.clone();
            }
        }
        // [option-arms] [union-join] A union with `None` among its arms is `Option` of the rest:
        // an `Option` arm gives its payload and its `None`, so `Int?` and `None` are `Int?`
        // (never `Int??`) and `Double?` and `Int?` are `(Double | Int)?`.
        if Ty::has_none_part(&arms) {
            let mut rest = Ty::option_rest(arms);
            let payload = match rest.len() {
                1 => rest.pop().unwrap(),
                _ => Ty::union_of_in(rest, keep_named),
            };
            return match payload {
                Ty::Never => Ty::none(),
                p => Ty::optional(p),
            };
        }
        Ty::union_of_flat(arms, keep_named)
    }

    /// [union-generic] The part of this union (a set of a ceiling, its optional, or a free union)
    /// that holds exactly `arms`, two or more of its arms in its order: the subset of the ceiling
    /// at their positions, or the free union of those members. `None` when `arms` are not its
    /// arms read in order, or for any other type.
    pub fn part_holding(&self, arms: &[Ty]) -> Option<Ty> {
        self.part_holding_by(arms, false)
    }

    /// [union-narrow] [`Ty::part_holding`] where an arm narrowed to a literal is the part's arm
    /// of its base (`Int | "s"` is the part `Int | Str` of an `IntOrStr`).
    pub fn part_covering(&self, arms: &[Ty]) -> Option<Ty> {
        self.part_holding_by(arms, true)
    }

    fn part_holding_by(&self, arms: &[Ty], literals: bool) -> Option<Ty> {
        if arms.len() < 2 {
            return None;
        }
        let base = if self.is_bare_option() { self.option_payload()? } else { self };
        let part = match base {
            Ty::Subset { ceiling, arms: held, .. } if !base.is_lit_set() && !base.is_option() => {
                let held: Vec<usize> = held.iter().collect();
                let view = base.union_arms()?;
                if view.len() != held.len() {
                    // [union-nominal] A named-union arm reads as its own arms: the arms are a part of it.
                    return held.iter().map(|&i| ceiling.arm_ty(i)).filter(|a| matches!(a, Ty::Subset { .. }) && !a.is_option()).find_map(|a| if a.union_arms() == Some(arms) { Some(a) } else { a.part_holding_by(arms, literals) });
                }
                let mut at = Vec::new();
                let mut out = ceiling.clone();
                let mut from = 0;
                for a in arms {
                    let i = (from..view.len()).find(|&i| view[i] == *a || (literals && matches!(a, Ty::Lit(l) if matches!(&view[i], Ty::Named { name, args, .. } if args.is_empty() && name == l.base()))))?;
                    // [union-narrow-payload] A literal keeps its arm narrowed to it.
                    if view[i] != *a {
                        out = out.with_narrowed(held[i], a.clone());
                    }
                    at.push(held[i]);
                    from = i + 1;
                }
                Ty::subset(out, ArmSet::of(at))
            }
            Ty::Free { members, .. } if arms.iter().all(|a| members.contains(a)) => Ty::free_of(arms.to_vec()),
            _ => return None,
        };
        (part.union_arms() == Some(arms)).then_some(part)
    }

    /// [option-arms] Whether a union of `arms` is an `Option`: a `None` among them, an `Option`, or a
    /// legacy union holding a `None`.
    fn has_none_part(arms: &[Ty]) -> bool {
        let legacy = |a: &Ty| a.anon_arms().is_some_and(|xs| xs.iter().any(Ty::is_none_ty));
        arms.iter().any(|a| a.is_none_ty() || (matches!(a, Ty::Subset { .. }) && a.is_option() && !a.is_option_some()) || legacy(a))
    }

    /// [option-arms] [`Ty::union_of`] without reading `None` as `Option`'s: the flat union of the
    /// arms, an `Option` arm among them kept as one arm.
    #[track_caller]
    pub fn union_of_plain(arms: Vec<Ty>) -> Ty {
        Ty::union_of_flat(arms, false)
    }

    #[track_caller]
    fn union_of_flat(arms: Vec<Ty>, keep_named: bool) -> Ty {
        match Ty::flat_form(arms, keep_named) {
            UnionFormOwned::Arms(flat) => Ty::anon_union(flat),
            UnionFormOwned::One(one) => one,
        }
    }

    /// [option-arms] The arms of a union with `None` among them that make its `Option`'s payload:
    /// `None` dropped, an `Option` arm giving its payload.
    fn option_rest(arms: Vec<Ty>) -> Vec<Ty> {
        let optional = |a: &Ty| matches!(a, Ty::Subset { .. }) && a.is_option();
        let mut rest: Vec<Ty> = Vec::new();
        for a in arms {
            match a {
                a if a.is_none_ty() => {}
                a if optional(&a) => rest.extend(a.option_payload().cloned()),
                a if a.anon_arms().is_some() => rest.extend(a.anon_arms().unwrap_or_default().iter().filter(|x| !x.is_none_ty()).cloned()),
                other => rest.push(other),
            }
        }
        rest
    }

    /// [union-nominal] [option-arms] A declared union's body with `None` among its arms read as a
    /// type: [`Ty::union_of_arms`]'s `Option` of the rest, whose row is the declaration's body row
    /// (the transitional form the IR reads as the declaration's, as a body without `None` is).
    pub fn body_row_with_none(arms: Vec<Ty>) -> Ty {
        let mut rest = Ty::option_rest(arms);
        let payload = match rest.len() {
            1 => rest.pop().unwrap(),
            _ if Ty::has_none_part(&rest) => Ty::union_of_arms(rest),
            _ => match Ty::flat_form(rest, true) {
                UnionFormOwned::Arms(flat) => Ty::anon_union(flat),
                UnionFormOwned::One(one) => one,
            },
        };
        match payload {
            Ty::Never => Ty::none(),
            p => Ty::optional(p),
        }
    }

    /// [union-nominal] What [`Ty::union_of_arms`] makes of a declaration's arms, without building a
    /// union of them: the arm list it would hold, or the one type it is (one arm left, a set of
    /// literals, an optional, a set of one ceiling). A declared union's body is read so: its arms
    /// are the ceiling's, not a type.
    pub fn arms_form(arms: Vec<Ty>) -> UnionFormOwned {
        if Ty::has_none_part(&arms) {
            return UnionFormOwned::One(Ty::union_of_arms(arms));
        }
        Ty::flat_form(arms, true)
    }

    fn flat_form(arms: Vec<Ty>, keep_named: bool) -> UnionFormOwned {
        let one = UnionFormOwned::One;
        let mut flat: Vec<Ty> = Vec::new();
        let push = |ty: Ty, flat: &mut Vec<Ty>| {
            if ty == Ty::Never {
                return;
            }
            // [proj-type] Arms one but for their links are one arm, their
            // links joined: `Str in a | Str in b` is `Str in (a | b)`.
            if let Some(f) = flat.iter_mut().find(|f| same_but_spelling(f, &ty)) {
                *f = join_links(f, &ty);
                return;
            }
            // [proj-mixed] A read-only projection and an owned value of its
            // type are one projection whose roots hold `None`: `Str in xs`
            // joined with a `Str` is `Str in (xs | None)`.
            // An optional's `None` is no value of the projection's type.
            if let Some(f) = flat.iter_mut().find(|f| f.joins_owned() && !ty.is_proj() && !ty.is_none_ty() && same_but_spelling(&f.strip_top_proj(), &ty)) {
                *f = f.with_owned_path();
                return;
            }
            if ty.joins_owned() && !ty.strip_top_proj().is_none_ty() {
                if let Some(i) = flat.iter().position(|f| !f.is_proj() && !f.is_none_ty() && same_but_spelling(&ty.strip_top_proj(), f)) {
                    flat[i] = ty.with_owned_path();
                    return;
                }
            }
            flat.push(ty);
        };
        // [union-ceiling] Sets of one ceiling (and nothing else but `Never`) are one set
        // of it, holding every arm any of them holds: a set is positioned in its
        // ceiling, so read as its arms it would lose those positions.
        let live: Vec<&Ty> = arms.iter().filter(|a| !matches!(a, Ty::Never)).collect();
        if let Some(Ty::Subset { ceiling, .. }) = live.first() {
            if live.iter().all(|a| matches!(a, Ty::Subset { ceiling: c, .. } if c.plain() == ceiling.plain())) {
                let held: Vec<usize> = live.iter().flat_map(|a| match a {
                    Ty::Subset { arms, .. } => arms.iter().collect::<Vec<_>>(),
                    _ => Vec::new(),
                }).collect();
                // [union-narrow-payload] An arm stays narrowed where every set holding it
                // narrows it alike; otherwise it is the arm as declared.
                let mut joined = ceiling.plain();
                for (i, p) in &ceiling.narrowed {
                    let alike = live.iter().all(|a| match a {
                        Ty::Subset { ceiling: c, arms, .. } => !arms.contains(*i) || c.narrowed.iter().any(|(j, q)| j == i && q == p),
                        _ => true,
                    });
                    if alike {
                        joined = joined.with_narrowed(*i, p.clone());
                    }
                }
                return one(Ty::subset(joined, ArmSet::of(held)));
            }
        }
        for arm in arms {
            match arm {
                // [union-model] A subset or a free union joins as the arms it
                // holds: a set with `None` in it is a legacy union.
                // [lit-subset] A set of literals is its literals among other arms, as the
                // structural union it replaces was.
                s @ Ty::Subset { .. } if s.is_lit_set() => {
                    for a in s.view_ty().union_arms().unwrap_or_default().to_vec() {
                        push(a, &mut flat);
                    }
                }
                Ty::Subset { .. } if keep_named => push(arm, &mut flat),
                // [union-nominal] Spelled out wholly, a named union among its arms too: a
                // join, or a set with `None` in it, is a flat legacy union (T3).
                Ty::Subset { .. } | Ty::Free { .. } => {
                    for a in arm.spelled_arms() {
                        push(a, &mut flat);
                    }
                }
                a if a.anon_arms().is_some() => {
                    for a in a.anon_arms().unwrap_or_default().to_vec() {
                        push(a, &mut flat);
                    }
                }
                other @ (Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. }) => push(other, &mut flat),
                other => push(other, &mut flat),
            }
        }
        match flat.len() {
            0 => one(Ty::Never),
            1 => one(flat.pop().unwrap()),
            // [lit-subset] A set of only literals is a subset of the ceiling made for its bases.
            _ if Ty::is_literal_list(&flat) => one(Ty::lit_set(flat)),
            _ => UnionFormOwned::Arms(flat),
        }
    }

    /// [lit-subset] Whether a union's arms (two or more, `None` taken out) are a set of only
    /// literals: each arm a literal, qualified or not, except at most one open arm (`Other Str`
    /// beside literals of `Str`) [literal-other].
    pub fn is_literal_list(arms: &[Ty]) -> bool {
        if arms.len() < 2 {
            return false;
        }
        let others: Vec<&Ty> = arms.iter().filter(|a| crate::literal::arm_lit(a).is_none()).collect();
        match others.as_slice() {
            [] => true,
            [open] => crate::literal::open_payload(open).is_some() && crate::literal::open_arm(&arms.iter().collect::<Vec<_>>()).is_some(),
            _ => false,
        }
    }

    /// [lit-subset] The set of literals `arms` (as [`Ty::is_literal_list`] has it): the whole of a
    /// ceiling made for its base types, whose arm `i` is the literal written `i`th, so the set
    /// keeps its arms in the order they were written, compares by them, and reads as them
    /// ([`Ty::union_form`]). Two literal sets are related by their arms, as any two unions are.
    pub fn lit_set(arms: Vec<Ty>) -> Ty {
        debug_assert!(Ty::is_literal_list(&arms));
        let key = literal_key(&arms);
        let info = crate::union_model::literal_info(key, arms.len());
        let n = arms.len();
        Ty::Subset { ceiling: Ceiling::new(info, arms), arms: ArmSet::all(n), view: ViewCell::default() }
    }

    /// [lit-subset] Whether this is a set of only literals ([`Ty::lit_set`]).
    pub fn is_lit_set(&self) -> bool {
        matches!(self, Ty::Subset { ceiling, .. } if ceiling.key.starts_with(LITERAL_CEILING))
    }

    /// [union-nominal] The arms of this type with every named union among them spelled
    /// out, at any depth: what a flat legacy union of it holds (`Key = Json | Str` is
    /// `Num | Txt | Str`). A type that is no union is its one arm.
    pub fn spelled_arms(&self) -> Vec<Ty> {
        fn spell(t: &Ty, out: &mut Vec<Ty>) {
            match t.union_form() {
                UnionForm::Arms(inner) => inner.iter().for_each(|a| if a.is_set() { spell(a, out) } else { out.push(a.clone()) }),
                UnionForm::One(one) => out.push(one.clone()),
            }
        }
        let mut out = Vec::new();
        spell(self, &mut out);
        out
    }

    /// [union-model] A named union (or a subset of one) over `ceiling`
    /// holding `arms`.
    pub fn subset(ceiling: Ceiling, arms: ArmSet) -> Ty {
        // [lit-subset] A set of literals is always the whole of its ceiling: fewer arms, or arms
        // a walker made into something else, are the union of what is left.
        if ceiling.key.starts_with(LITERAL_CEILING) && (arms.len() != ceiling.args.len() || !Ty::is_literal_list(&ceiling.args) || literal_key(&ceiling.args) != ceiling.key) {
            return Ty::union_of(arms.iter().filter_map(|i| ceiling.args.get(i).cloned()).collect());
        }
        Ty::Subset { ceiling, arms, view: ViewCell::default() }
    }

    /// [option-arms] `Option<inner>`, the type `inner?`: the ceiling of `std.core.option.Option`
    /// over `inner`, both arms held. It reads as `inner | None` ([`Ty::union_form`]) and erases to it.
    pub fn optional(inner: Ty) -> Ty {
        Ty::subset(Ceiling::new(crate::union_model::option_info(), vec![inner]), ArmSet::all(2))
    }

    /// [option-arms] Whether this is a subset of `Option` (the whole of it, or the arm `Some` or
    /// `None` of it).
    pub fn is_option(&self) -> bool {
        matches!(self.strip_quals(), Ty::Subset { ceiling, .. } if ceiling.info.is_option())
    }

    /// [option-arms] The arm `Some` of `Option<inner>`: a value that holds the arm. Its payload
    /// is reached by a binder, never by a read of the name.
    pub fn option_some(inner: Ty) -> Ty {
        Ty::subset(Ceiling::new(crate::union_model::option_info(), vec![inner]), ArmSet::of(vec![0]))
    }

    /// [option-arms] Whether this is the arm `Some` of an `Option`: a value that holds the arm,
    /// whose payload a binder reaches.
    pub fn is_option_some(&self) -> bool {
        matches!(self.strip_quals(), Ty::Subset { ceiling, arms, .. } if ceiling.info.is_option() && arms.len() == 1 && arms.contains(0))
    }

    /// [option-arms] Whether this is an `Option` with no claim over it.
    pub fn is_bare_option(&self) -> bool {
        matches!(self, Ty::Subset { .. }) && self.is_option()
    }

    /// [option-arms] This type as an IR walker reads it: an `Option` with no claim over it is its
    /// flat `T | None` list, anything else is itself. A reader of the grouping (`Int??` is an
    /// optional of an optional) reads [`Ty::option_payload`] instead.
    pub fn flat_union_form(&self) -> UnionForm<'_> {
        if self.is_bare_option() || self.is_anon_set() { self.union_form() } else { UnionForm::One(self) }
    }

    /// [option-arms] [`Ty::flat_union_form`] as a type, for an IR walker that matches on types: an
    /// `Option` with no claim over it is the anonymous set of its flat `T | None` arms, anything
    /// else is itself.
    pub fn flat_view(&self) -> std::borrow::Cow<'_, Ty> {
        match (self.is_bare_option(), self.union_form()) {
            (true, UnionForm::Arms(arms)) => std::borrow::Cow::Owned(Ty::anon_union(arms.clone())),
            _ => std::borrow::Cow::Borrowed(self),
        }
    }

    /// [union-model] This type as a walker reads it ([`Ty::walk_form`]), as a type: the anonymous
    /// set of its arms ([`Ty::anon_union`]) when it has several, the one type it is otherwise.
    pub fn walk_ty(&self) -> std::borrow::Cow<'_, Ty> {
        if !matches!(self, Ty::Subset { ceiling, .. } if ceiling.info.is_recursive() && !ceiling.info.is_option()) {
            return self.view_ty();
        }
        match self.walk_form() {
            UnionForm::Arms(arms) => std::borrow::Cow::Owned(Ty::anon_union(arms.clone())),
            UnionForm::One(t) => std::borrow::Cow::Borrowed(t),
        }
    }

    /// [union-model] This type's view as a type, for a relation that recurses on it: the anonymous
    /// set of its arms ([`Ty::anon_union`], which compares, hashes and prints as them) when it has
    /// several, the one type it is otherwise. A set's is built once.
    pub fn view_ty(&self) -> std::borrow::Cow<'_, Ty> {
        match (self, self.union_form()) {
            (Ty::Subset { view, .. } | Ty::Free { view, .. }, UnionForm::Arms(arms)) => std::borrow::Cow::Borrowed(view.ty_or_init(|| Ty::anon_union(arms.clone()))),
            (_, UnionForm::Arms(arms)) => std::borrow::Cow::Owned(Ty::anon_union(arms.clone())),
            (_, UnionForm::One(t)) => std::borrow::Cow::Borrowed(t),
        }
    }

    /// [option-arms] The payload `T` of an `Option<T>` subset (whichever of its arms it holds).
    pub fn option_payload(&self) -> Option<&Ty> {
        match self.strip_quals() {
            Ty::Subset { ceiling, .. } if self.is_option() => ceiling.args.first(),
            _ => None,
        }
    }

    /// [option] Whether a value of this type may be `None` at run time: it has a `None` arm,
    /// or is a tag over a payload that may be (a tag is its payload at run time, so `Good
    /// (Int?)` is as absent-capable as `Int?`). An `Option` of it is a nested optional.
    pub fn may_be_none(&self) -> bool {
        match &*self.strip_quals().view_ty() {
            // `Good None` holds the unit, not an absent value.
            Ty::Tagged { payload, .. } => !payload.strip_quals().is_none_ty() && payload.may_be_none(),
            other => other.has_none_arm(),
        }
    }

    /// [option-arms] A nested optional anywhere in this type (`Int??`, `List<Str??>`): an
    /// `Option` whose payload may itself be `None`. Its first such `Option`, for a message.
    pub fn nested_option(&self) -> Option<&Ty> {
        match self {
            Ty::Subset { ceiling, .. } if self.is_option() => {
                if ceiling.args.first().is_some_and(Ty::may_be_none) {
                    return Some(self);
                }
                ceiling.args.iter().find_map(Ty::nested_option)
            }
            Ty::Subset { ceiling, .. } => ceiling.args.iter().find_map(Ty::nested_option),
            // A flat union with `None` beside an arm that may be `None` itself is one too (what
            // an `Option` of a tag over an optional payload erases to: `Int? | None`).
            Ty::Inst { view, .. } if view.has_none_arm() && view.value_arms().iter().any(|m| m.may_be_none()) => Some(self),
            Ty::Free { members, .. } | Ty::Tuple(members) => members.iter().find_map(Ty::nested_option),
            Ty::Inst { view, .. } => view.parts().iter().find_map(Ty::nested_option),
            Ty::Named { args, .. } => args.iter().find_map(Ty::nested_option),
            Ty::Qualified { base, .. } | Ty::Array(base) => base.nested_option(),
            Ty::Tagged { payload, .. } => payload.nested_option(),
            Ty::Fn { params, ret, .. } => params.iter().find_map(Ty::nested_option).or_else(|| ret.nested_option()),
            _ => None,
        }
    }

    /// [union-derive] Whether this is a union instance with a free union anywhere in it: in a
    /// row argument (`Result<Int, A | B>`), or in an arm's payload at any depth (a union holding a
    /// `Result<Int, A | B>`). Such an instance has no implicit `eq`, `hash`, `cmp` or `to_str`.
    pub fn holds_free_union(&self) -> bool {
        self.free_union_within(0)
    }

    fn free_union_within(&self, depth: u8) -> bool {
        if depth > 8 {
            return false;
        }
        match self {
            Ty::Free { .. } => true,
            Ty::Subset { ceiling, .. } => {
                ceiling.args.iter().any(|a| a.free_union_within(depth + 1))
                    || (0..ceiling.info.arms.len()).any(|i| ceiling.arm_ty(i).free_union_within(depth + 1))
            }
            Ty::Tuple(members) => members.iter().any(|m| m.free_union_within(depth + 1)),
            Ty::Inst { view, .. } if self.is_anon_set() => view.parts().iter().any(|m| m.free_union_within(depth + 1)),
            Ty::Qualified { base, .. } => base.free_union_within(depth),
            Ty::Tagged { payload, .. } => payload.free_union_within(depth + 1),
            _ => false,
        }
    }

    /// [union-row] A free union in this type that a row variable fills in beside other
    /// members (`...E | Timeout` in a generic signature): its members are known only per
    /// call, so it has no one representation in a generic body.
    pub fn open_row_set(&self) -> Option<&Ty> {
        match self {
            Ty::Free { members, .. } if members.iter().any(|m| matches!(m, Ty::Var(_))) => Some(self),
            Ty::Free { members, .. } | Ty::Tuple(members) => members.iter().find_map(Ty::open_row_set),
            Ty::Inst { view, .. } if self.is_anon_set() => view.parts().iter().find_map(Ty::open_row_set),
            Ty::Subset { ceiling, .. } => ceiling.args.iter().find_map(Ty::open_row_set),
            Ty::Named { args, .. } => args.iter().find_map(Ty::open_row_set),
            Ty::Qualified { base, .. } | Ty::Array(base) => base.open_row_set(),
            Ty::Tagged { payload, .. } => payload.open_row_set(),
            Ty::Fn { params, ret, effects, .. } => params.iter().find_map(Ty::open_row_set).or_else(|| ret.open_row_set()).or_else(|| effects.iter().find_map(Ty::open_row_set)),
            _ => None,
        }
    }

    /// [union-model] A free union of `members`: flattened, deduplicated and
    /// sorted by qualified name. One member is that member. A row that stands
    /// for no type (`Never`) adds none [union-row], so `...E | Timeout` is
    /// `Timeout` when `E` is empty.
    pub fn free_of(members: Vec<Ty>) -> Ty {
        let mut flat: Vec<Ty> = Vec::new();
        for m in members {
            match m {
                Ty::Free { members: inner, .. } => flat.extend(inner),
                Ty::Never => {}
                other => flat.push(other),
            }
        }
        flat.sort_by_key(crate::union_model::member_key);
        flat.dedup();
        match flat.len() {
            0 => Ty::Never,
            1 => flat.pop().unwrap(),
            _ => Ty::Free { members: flat, view: ViewCell::default() },
        }
    }

    /// [union-recursive] Whether this IR type is a recursive position: an instance
    /// whose view is its own name (`erase` inside the union's own erasure).
    pub fn is_recursive_ref(&self) -> bool {
        matches!(self, Ty::Inst { key, view, .. } if matches!(view.form(), UnionForm::One(Ty::Named { name, .. }) if name == key))
    }

    /// [union-recursive] Whether this IR instance is of a union that names itself:
    /// a recursive position, or a view holding one of its own instance.
    pub fn inst_is_recursive(&self) -> bool {
        fn holds_view(v: &InstView, key: &str) -> bool {
            match v.form() {
                UnionForm::Arms(xs) => xs.iter().any(|x| holds(x, key)),
                UnionForm::One(t) => holds(t, key),
            }
        }
        fn holds(t: &Ty, key: &str) -> bool {
            // An IR type: erased, so its view is itself.
            match t.union_form() {
                UnionForm::One(Ty::Inst { key: k, view, .. }) => (k == key && t.is_recursive_ref()) || holds_view(view, key),
                UnionForm::One(Ty::Named { args, .. }) => args.iter().any(|a| holds(a, key)),
                UnionForm::One(Ty::Qualified { base, .. }) => holds(base, key),
                UnionForm::One(Ty::Tagged { payload, .. }) => holds(payload, key),
                UnionForm::Arms(xs) | UnionForm::One(Ty::Tuple(xs)) => xs.iter().any(|x| holds(x, key)),
                UnionForm::One(Ty::Array(x)) => holds(x, key),
                UnionForm::One(Ty::Fn { params, ret, .. }) => params.iter().any(|p| holds(p, key)) || holds(ret, key),
                _ => false,
            }
        }
        match self {
            Ty::Inst { key, view, .. } => self.is_recursive_ref() || holds_view(view, key),
            _ => false,
        }
    }

    /// [union-model] This type as the legacy structural reader sees it: a
    /// [`Ty::Subset`] or [`Ty::Free`] as the arms it holds, in declared (subset) or canonical
    /// (free) order, one arm as that arm; any other type is itself. A reader that wants to know
    /// "is this a union" asks this form, so a set that has a ceiling is read as a union too.
    fn view_form(&self, walk: bool) -> UnionForm<'_> {
        match self {
            // [union-recursive] A union whose payload names itself holds that reference as the
            // union's name (`Ty::Named` of its key, as its declaration does), so a walk that
            // descends into every arm ends.
            Ty::Subset { ceiling, arms, view } if walk && !ceiling.info.is_option() => {
                match view.walk_or_init(|| ceiling.info.is_recursive().then(|| View::from(Ty::arms_form(arms.iter().map(|i| ceiling.info.arm_ty(i, &ceiling.args)).collect())))) {
                    Some(v) => v.form(),
                    None => self.view_form(false),
                }
            }
            // [option-arms] An `Option` reads as the legacy optional it replaces, flat: `Number?`
            // as `Int | Long | Double | None`, which is also what it erases to.
            Ty::Subset { ceiling, arms, view } if ceiling.info.is_option() => view.get_or_init(|| option_view(ceiling, arms)).form(),
            // [lit-subset] A set of literals reads as its literals, in the order written.
            Ty::Subset { ceiling, view, .. } if ceiling.key.starts_with(LITERAL_CEILING) => view.get_or_init(|| View::Arms(ceiling.args.clone())).form(),
            Ty::Subset { ceiling, arms, view } => view
                .get_or_init(|| match Ty::arms_form(arms.iter().map(|i| ceiling.arm_ty(i)).collect()) {
                    // [union-nominal] A one-arm set holding a named union reads as that union's arms.
                    UnionFormOwned::One(one @ Ty::Subset { .. }) => View::from(one.into_union_form()),
                    other => View::from(other),
                })
                .form(),
            // [free-union] A member that is a named union stays one arm, so two members that share an arm stay two.
            Ty::Free { members, view } => view.get_or_init(|| View::from(Ty::arms_form(members.clone()))).form(),
            // [ir-union-instance] The arms the instance erased to.
            Ty::Inst { view, .. } => view.form(),
            other => UnionForm::One(other),
        }
    }

    /// [ir-union-instance] An IR type naming a union instance: `view` is its
    /// positional union, `key` the declaration (empty for a free union) and
    /// `args` the erased type arguments (the members, for a free union).
    pub fn inst(key: impl Into<String>, args: Vec<Ty>, view: impl Into<InstView>) -> Ty {
        Ty::Inst { key: key.into(), args, view: view.into() }
    }

    /// [ir-union-instance] The instance this type names, as its key and
    /// arguments, when it is one (an anonymous set names none).
    pub fn instance(&self) -> Option<(&str, &[Ty])> {
        match self.strip_quals() {
            Ty::Inst { key, args, .. } if key != ANON_SET_KEY => Some((key, args)),
            _ => None,
        }
    }

    /// [ir-union-instance] Whether two types are one instance: `==` and
    /// whether both name the same instance (or neither does).
    pub fn same_instance(&self, other: &Ty) -> bool {
        self == other && self.instance() == other.instance()
    }

    /// [ir-union-instance] This type with every instance written as its
    /// positional union, at any depth: what a backend that does not read
    /// instances emits from.
    pub fn expand_instances(&self) -> Ty {
        expand_instances(self)
    }

    /// [union-model] A subset with `f` applied to its type arguments, or a
    /// free union with `f` applied to its members, the set kept; `None` for any
    /// other type. What a substitution does to a type that has a ceiling.
    pub fn map_set(&self, mut f: impl FnMut(&Ty) -> Ty) -> Option<Ty> {
        match self {
            Ty::Subset { ceiling, arms, .. } => Some(Ty::subset(ceiling.map_args(&mut f), arms.clone())),
            Ty::Free { members, .. } => Some(Ty::free_of(members.iter().map(&mut f).collect())),
            Ty::Inst { key, args, view } => Some(Ty::Inst { key: key.clone(), args: args.iter().map(&mut f).collect(), view: view.map(&mut f) }),
            _ => None,
        }
    }

    /// [union-model] A set with `f` applied to every arm of its ceiling, for a
    /// walker that rewrites the arms (it strips claims, fills roots, takes a
    /// link out): the same set when no arm changed, so a named union stays
    /// itself under a walker that has nothing to say about it; otherwise a
    /// set over a ceiling of the rewritten arms, which keeps the union's name,
    /// its tags and which arms the set holds, so its positions are still the
    /// ceiling's. A free union is its rewritten members. `None` for any other
    /// type. (A walker that substitutes type variables maps the arguments with
    /// [`Ty::map_set`] instead.)
    pub fn rebuild_set(&self, mut f: impl FnMut(&Ty) -> Ty) -> Option<Ty> {
        match self {
            // [union-narrow-payload] A narrowed ceiling is rebuilt as declared, its narrowed payloads
            // rewritten by the walker and kept over the result.
            Ty::Subset { ceiling, arms, .. } if !ceiling.narrowed.is_empty() => {
                let rebuilt = Ty::subset(ceiling.plain(), arms.clone()).rebuild_set(&mut f as &mut dyn FnMut(&Ty) -> Ty)?;
                let Ty::Subset { ceiling: mut out, arms: held, .. } = rebuilt else { return Some(rebuilt) };
                for (i, _) in &ceiling.narrowed {
                    let payload = match f(&ceiling.arm_ty(*i)) {
                        Ty::Tagged { payload, .. } => *payload,
                        other => other,
                    };
                    out = out.with_narrowed(*i, payload);
                }
                Some(Ty::subset(out, held))
            }
            Ty::Subset { ceiling, arms, .. } => {
                let info = &ceiling.info;
                // [union-recursive] A recursive position met while its own union's arms are
                // being rewritten is that union again: the walker reaches its arguments.
                if REBUILDING.with(|r| r.borrow().iter().any(|c| c == ceiling)) {
                    return self.map_set(&mut f);
                }
                let before: Vec<Ty> = (0..info.arms.len()).map(|i| ceiling.arm_ty(i)).collect();
                let recursive = before.iter().any(|b| mentions_ceiling(b, ceiling));
                if recursive {
                    REBUILDING.with(|r| r.borrow_mut().push(ceiling.clone()));
                }
                let after: Vec<Ty> = before.iter().map(&mut f).collect();
                if recursive {
                    REBUILDING.with(|r| r.borrow_mut().pop());
                }
                // [union-root] Links take part: equality is blind to them, and a
                // walker over links (a root filled, a link taken out) changes
                // nothing else.
                if before.iter().zip(&after).all(|(b, a)| b.same_with_links(a)) {
                    return Some(self.clone());
                }
                // Arms that are the declaration's under other arguments are that
                // instantiation (`Verdict<Mut Int>` without its `Mut` is
                // `Verdict<Int>`).
                if let Some(same) = self.map_set(&mut f).filter(|t| matches!(t, Ty::Subset { ceiling: c, .. } if (0..info.arms.len()).all(|i| c.arm_ty(i) == after[i]))) {
                    return Some(same);
                }
                // The rewritten payloads are the arguments of a ceiling whose arm
                // `i` is its parameter `#i`: equality compares them, and a later
                // substitution ([`Ty::map_set`]) reaches them.
                let mut params = Vec::new();
                let mut args = Vec::new();
                let decls = info
                    .arms
                    .iter()
                    .zip(after)
                    .enumerate()
                    .map(|(i, (decl, arm))| {
                        let param = format!("{REWRITTEN_PARAM}{i}");
                        let (tag, auto_tagged, payload) = match (decl.auto_tagged || info.is_option(), arm) {
                            (_, arm) if info.is_option() => (decl.tag.clone(), decl.auto_tagged, arm),
                            (false, Ty::Tagged { tag, payload }) => (tag, false, *payload),
                            (auto, arm) => {
                                debug_assert!(auto, "a walker took the tag off the arm `{}`", decl.tag);
                                (decl.tag.clone(), true, arm)
                            }
                        };
                        params.push(param.clone());
                        args.push(payload);
                        ArmDecl { tag, auto_tagged, payload: Ty::Var(param), ..decl.clone() }
                    })
                    .collect();
                let rewritten = Arc::new(UnionInfo { key: info.key.clone(), params, arms: decls, none_arm: info.none_arm, row: None });
                Some(Ty::subset(Ceiling::new(rewritten, args), arms.clone()))
            }
            Ty::Free { members, .. } => Some(Ty::free_of(members.iter().map(f).collect())),
            Ty::Inst { key, args, view } => Some(Ty::Inst { key: key.clone(), args: args.iter().map(&mut f).collect(), view: view.map(&mut f) }),
            _ => None,
        }
    }

    /// [union-model] This type as the positional union the IR boundary gives
    /// it: a [`Ty::Subset`] is the union of **all** its ceiling's arms in
    /// declared order, never of its own arms, so narrowing and widening within
    /// a ceiling change no representation; a [`Ty::Free`] is its members in
    /// canonical order; any other type is itself. As a type: the anonymous set of the arms
    /// ([`Ty::anon_union`]) when there are several, for a checker-side reader.
    pub fn runtime_union(&self) -> Ty {
        self.runtime_form().into_ty()
    }

    /// [`Ty::runtime_union`] as a type (the anonymous set of the arms), borrowed for a type that
    /// reads as one.
    pub fn runtime_view(&self) -> std::borrow::Cow<'_, Ty> {
        match self {
            Ty::Subset { .. } | Ty::Free { .. } => std::borrow::Cow::Owned(self.runtime_union()),
            other => other.view_ty(),
        }
    }

    /// [union-model] [`Ty::runtime_union`] as the arm list it is, or the one type it reads as:
    /// what a reader that computes positions in the runtime union reads.
    pub fn runtime_form(&self) -> UnionFormOwned {
        match self {
            // [union-unwrap] A one-arm subset is its ceiling's union at run time (the generic
            // case below), except where `tagged_arm` says it is its payload (`Option`'s `Some`,
            // a payload-less arm, a row arm, a union of one arm).
            Ty::Subset { arms, .. } if arms.len() == 1 && self.tagged_arm().is_none() => self.union_form().owned(),
            // [lit-subset] A set of literals is its literals at run time, collapsed by `literal`.
            s @ Ty::Subset { .. } if s.is_lit_set() => self.union_form().owned(),
            // [option-arms] An `Option` erases to the flat legacy optional.
            // A payload that is a proper subset of a wider union is held in that union's runtime
            // form (`Number` for an `(Int | Long)?`), as a value of the subset is: one arm.
            Ty::Subset { ceiling, .. } if ceiling.info.is_option() && ceiling.args.first().is_some_and(|p| p.held_in_its_ceiling()) => {
                let quals = ceiling.args[0].quals().to_vec();
                let payload = ceiling.args[0].strip_quals().runtime_form();
                if !quals.is_empty() {
                    return UnionFormOwned::Arms(vec![payload.into_ty().qualify(quals), Ty::none()]);
                }
                let mut arms: Vec<Ty> = match payload {
                    UnionFormOwned::Arms(arms) => arms,
                    UnionFormOwned::One(one) => vec![one],
                };
                arms.push(Ty::none());
                UnionFormOwned::Arms(arms)
            }
            // The flat optional an `Option` erases to.
            Ty::Subset { ceiling, .. } if ceiling.info.is_option() => option_view(ceiling, &ArmSet::all(ceiling.info.arms.len())).into(),
            // [union-narrow-payload] A narrowed payload is the declared one at run time.
            Ty::Subset { ceiling, arms, .. } if !ceiling.narrowed.is_empty() => Ty::subset(ceiling.plain(), arms.clone()).runtime_form(),
            Ty::Subset { ceiling, .. } => Ty::arms_form((0..ceiling.info.arms.len()).map(|i| ceiling.arm_ty(i)).collect()),
            other => other.union_form().owned(),
        }
    }

    /// [option-arms] Whether this is a subset of two or more of a wider union's arms (`Number.Int |
    /// Long`, not `Option`): a value of it is held in the wider union's runtime form.
    pub fn is_proper_multi_subset(&self) -> bool {
        matches!(self.strip_quals(), Ty::Subset { ceiling, arms, .. } if arms.len() >= 2 && arms.len() < ceiling.info.arms.len() && !ceiling.info.is_option())
    }

    /// [option-arms] Whether an `Option`'s payload of this type is held in its ceiling's runtime
    /// form: a proper subset of two or more arms, or one arm held as its union (`Json?` of a
    /// `JsonOrInt.Json` is a `JsonOrInt?`).
    pub fn held_in_its_ceiling(&self) -> bool {
        self.is_proper_multi_subset() || self.strip_quals().tagged_arm().is_some()
    }

    /// [option-arms] Value arm `i` of an `Option` as it reads (its payload's arms, flat) as a
    /// position in the runtime union: the payload's ceiling positions when the payload is a
    /// proper subset of a wider union (`(Int | Long)?` is held as `Number?`), `i` otherwise.
    pub fn option_runtime_arm(&self, i: usize) -> usize {
        match self.strip_quals() {
            Ty::Subset { ceiling, .. } if ceiling.info.is_option() => match ceiling.args.first().map(Ty::strip_quals) {
                Some(Ty::Subset { arms, .. }) if ceiling.args[0].held_in_its_ceiling() => arms.iter().nth(i).unwrap_or(i),
                _ => i,
            },
            _ => i,
        }
    }

    /// [union-unwrap] Whether this is a subset holding one arm (`Number.Int`,
    /// `Result.Ok Int`): a value that is its arm's payload,
    /// reads as it by value and through `Mut`, and is that payload at run time.
    /// [union-unwrap] The one arm (its ceiling position) of a subset holding one arm that is
    /// held as its ceiling's union at run time: a proper one-arm subset of a named union whose
    /// arm has a payload of its own. `None` for `Option`'s `Some` (its payload), a union of one
    /// arm whole, a payload-less arm and a row arm handed on whole: each is its payload.
    pub fn tagged_arm(&self) -> Option<usize> {
        let Ty::Subset { ceiling, arms, .. } = self else { return None };
        if arms.len() != 1 || arms.len() == ceiling.info.arms.len() || ceiling.info.is_option() {
            return None;
        }
        // A union with a literal arm collapses its literals into one base arm at run time, so a
        // declared position is no runtime position: such a subset stays its payload.
        if (0..ceiling.info.arms.len()).any(|k| crate::literal::arm_lit(&ceiling.arm_ty(k)).is_some()) {
            return None;
        }
        let i = arms.iter().next()?;
        if ceiling.arm_ty(i).is_unit_tag() {
            return None;
        }
        // A row arm (`Fail ...E`) is held whole; an empty one is no arm at run time.
        let row = |k: usize| match &ceiling.info.arms[k].payload {
            Ty::Var(v) => ceiling.info.params.iter().position(|p| p == v).and_then(|a| ceiling.args.get(a)).and_then(|a| match a.strip_quals() {
                Ty::Free { members, .. } => Some(members.is_empty()),
                Ty::Never => Some(true),
                _ => None,
            }),
            _ => None,
        };
        if row(i).is_some() {
            return None;
        }
        // A union with one arm at run time (the others empty rows) is that arm.
        if (0..ceiling.info.arms.len()).filter(|&k| k != i).all(|k| row(k) == Some(true)) {
            return None;
        }
        Some(i)
    }

    pub fn is_one_arm_subset(&self) -> bool {
        matches!(self, Ty::Subset { arms, .. } if arms.len() == 1)
    }

    /// [union-narrow-arm] The set one arm of a named union holds as its payload (`Number` for
    /// `Json.Number`), as the set it is rather than as the arms it reads as. `None` for anything else.
    pub fn one_arm_payload_set(&self) -> Option<Ty> {
        let t = self.strip_quals();
        let Ty::Subset { ceiling, arms, .. } = t else { return None };
        if !t.is_one_arm_subset() || t.is_option() || t.is_lit_set() {
            return None;
        }
        let payload = ceiling.arm_ty(arms.iter().next()?);
        let payload = payload.untag_tags();
        (payload.is_set() && payload.quals().is_empty()).then(|| payload.clone())
    }

    /// [union-unwrap] The union a one-arm subset holds as its payload (`Wide.Good` over `Good
    /// IntOrStr`): what a `when` over it matches, by value.
    pub fn payload_union(&self) -> Option<Ty> {
        if !self.is_one_arm_subset() {
            return None;
        }
        self.one_arm_step().map(Ty::untag).filter(|p| p.is_union_like()).cloned()
    }

    /// [union-model] Whether this is a named union or a subset of one, or a free union.
    ///
    /// [option-arms] An `Option` is not one here: it is read, converted and erased as the flat
    /// optional (`T | None`) it replaces, and only its own readers ([`Ty::is_option`]) give it
    /// the meaning of a named union.
    pub fn is_set(&self) -> bool {
        matches!(self, Ty::Subset { .. } | Ty::Free { .. }) && !self.is_option() && !self.is_lit_set()
    }

    /// [union-ceiling] A set (under its qualifiers) as the whole of its ceiling, with the same
    /// qualifiers: the type whose arms are its run-time positions. `None` for anything else.
    pub fn at_ceiling(&self) -> Option<Ty> {
        match self {
            Ty::Qualified { quals, base } => base.at_ceiling().map(|t| t.qualify(quals.clone())),
            Ty::Subset { ceiling, .. } if self.is_set() => Some(Ty::subset(ceiling.clone(), ArmSet::all(ceiling.info.arms.len()))),
            _ => None,
        }
    }

    /// [union-model] This type as a reader that tells a union from any other type sees it:
    /// the arm list of a union of two or more arms, else the one type it reads as.
    pub fn union_form(&self) -> UnionForm<'_> {
        self.view_form(false)
    }

    /// [union-recursive] [`Ty::union_form`] as a walker reads it: a union whose payload names
    /// itself holds that reference as its name.
    pub fn walk_form(&self) -> UnionForm<'_> {
        self.view_form(true)
    }

    /// [union-model] [`Ty::union_form`] by value, for a reader that owns the type.
    pub fn into_union_form(self) -> UnionFormOwned {
        match self {
            Ty::Subset { .. } | Ty::Free { .. } => match self.union_form() {
                UnionForm::Arms(arms) => UnionFormOwned::Arms(arms.clone()),
                UnionForm::One(one) => UnionFormOwned::One(one.clone()),
            },
            Ty::Inst { .. } if self.is_anon_set() => match self.union_form() {
                UnionForm::Arms(arms) => UnionFormOwned::Arms(arms.clone()),
                UnionForm::One(one) => UnionFormOwned::One(one.clone()),
            },
            other => UnionFormOwned::One(other),
        }
    }

    /// [union-model] What [`Ty::union_form`] reads when this is not a union of two or more
    /// arms (a one-arm subset reads as its arm), else the type itself.
    pub fn one_view(&self) -> &Ty {
        match self.union_form() {
            UnionForm::Arms(_) => self,
            UnionForm::One(other) => other,
        }
    }

    /// [union-model] The arms when this is a union of two or more, whatever
    /// its representation.
    pub fn union_arms(&self) -> Option<&[Ty]> {
        match self.union_form() {
            UnionForm::Arms(arms) => Some(arms),
            _ => None,
        }
    }

    /// [union-model] Whether this is a union of two or more arms, whatever
    /// its representation. A one-arm subset is its arm's payload, not a union.
    pub fn is_union_like(&self) -> bool {
        self.union_arms().is_some()
    }

    /// [union-recursive] [`Ty::union_arms`] as a walker reads them ([`Ty::walk_form`]).
    pub fn walk_arms(&self) -> Option<&[Ty]> {
        match self.walk_form() {
            UnionForm::Arms(arms) => Some(arms),
            _ => None,
        }
    }

    /// [union-model] The tag of an arm type: a written tag, or the last
    /// segment of an auto-tagged arm's type name.
    pub fn arm_tag(&self) -> Option<&str> {
        match self {
            Ty::Tagged { tag, .. } => Some(tag),
            Ty::Named { name, .. } => Some(crate::typekey::plain(name).rsplit('.').next().unwrap_or(name)),
            Ty::Qualified { base, .. } => base.arm_tag(),
            // [union-nominal] A named union used as an arm is tagged with its name.
            Ty::Subset { ceiling, .. } if !ceiling.key.starts_with(LITERAL_CEILING) => Some(crate::typekey::plain(&ceiling.key).rsplit('.').next().unwrap_or(&ceiling.key)),
            _ => None,
        }
    }

    /// The arms of this type viewed as a union (a non-union type is a
    /// single-arm union).
    pub fn arms(&self) -> &[Ty] {
        match self.union_form() {
            UnionForm::Arms(arms) => arms,
            UnionForm::One(other @ (Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. })) => std::slice::from_ref(other),
            UnionForm::One(other) => std::slice::from_ref(other),
        }
    }

    /// The non-`None` arms of this type viewed as a union.
    pub fn value_arms(&self) -> Vec<&Ty> {
        self.arms().iter().filter(|a| !a.is_none_ty()).collect()
    }

    /// Whether the union includes a `None` arm (i.e. is nullable).
    pub fn has_none_arm(&self) -> bool {
        self.arms().iter().any(|a| a.is_none_ty())
    }

    /// Whether this type is represented as a sealed union wrapper in the
    /// backend: two or more non-`None` arms.
    pub fn is_wrapper_union(&self) -> bool {
        self.is_union_like() && self.value_arms().len() >= 2
    }

    /// Removes `None` arms (the type of `x!`).
    pub fn without_none(&self) -> Ty {
        // [option-arms] An `Option` without its `None` is its payload.
        if let (Ty::Subset { .. }, Some(p)) = (self, self.option_payload()) {
            return p.clone();
        }
        // [union-ceiling] A set has no `None` arm.
        if self.is_set() {
            return self.clone();
        }
        // [ir-union-instance] An optional instance without its `None` is the instance.
        if let Ty::Inst { key, args, view } = self {
            let value_arms = |arms: &[Ty]| -> Vec<Ty> { arms.iter().filter(|a| !a.is_none_ty()).cloned().collect() };
            return match view.form() {
                UnionForm::Arms(arms) if !self.is_anon_set() && value_arms(arms).len() >= 2 => Ty::inst(key.clone(), args.clone(), InstView::arms(value_arms(arms))),
                UnionForm::Arms(arms) => Ty::union_of(value_arms(arms)),
                UnionForm::One(one) => one.without_none(),
            };
        }
        match self.union_form() {
            UnionForm::Arms(arms) => {
                Ty::union_of(arms.iter().filter(|a| !a.is_none_ty()).cloned().collect())
            }
            UnionForm::One(other @ (Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. })) => other.clone(),
            UnionForm::One(other) => other.clone(),
        }
    }
}

/// [option-arms] The flat optional an `Option` reads as: its payload's arms and `None`. A
/// payload that may itself be `None` (a nested optional) stays one arm, so the two `None`s
/// stay two values.
fn option_view(ceiling: &Ceiling, arms: &ArmSet) -> View {
    let held: Vec<Ty> = arms.iter().map(|i| ceiling.arm_ty(i)).collect();
    if ceiling.args.first().is_some_and(Ty::has_none_arm) && held.len() == 2 {
        return View::Arms(held);
    }
    // The payload's own arms as it reads them: a named union held as one arm of the payload
    // (`Json` in `Key = Json | Str`) stays one arm, as the payload's runtime union keeps it.
    // A payload that is one arm of a named union, itself a named union (`JsonOrInt.Json`, what
    // `u is Int` leaves of a `(Json | Int)?`), stays that one arm too: it is the arm the wider
    // optional held, which a narrowing takes out of `Some` whole.
    let mut flat: Vec<Ty> = Vec::new();
    for a in held {
        // [union-recursive] A union that names itself stays one arm: its arms would hold this
        // optional again.
        if matches!(&a, Ty::Subset { ceiling: c, .. } if c.info.is_recursive()) {
            flat.push(a);
            continue;
        }
        if let Ty::Subset { ceiling: c, arms: one, .. } = &a {
            if one.len() == 1 {
                let arm = c.arm_ty(one.iter().next().unwrap_or(0));
                if matches!(arm.strip_quals(), Ty::Subset { .. }) && !arm.is_option() {
                    flat.push(arm);
                    continue;
                }
            }
        }
        match a.union_form() {
            UnionForm::Arms(xs) => flat.extend(xs.iter().cloned()),
            UnionForm::One(one) => flat.push(one.clone()),
        }
    }
    View::from(Ty::flat_form(flat, true))
}

/// [proj-type] [proj-mixed] Whether a root reference is `None`, "no place":
/// a link holding only `None` disappears (`T in None` is no projection);
/// beside other roots it stays, the value owned on some path (`Str in (xs |
/// None)`).
pub fn is_none_root(r: &Ty) -> bool {
    matches!(r, Ty::ValueRef { path, .. } if path == "None")
}

/// [proj-mixed] The `None` root: no place, what a value owned on some path is in.
pub fn none_root() -> Ty {
    Ty::ValueRef { path: "None".to_string(), roots: Vec::new(), at: Vec::new() }
}

/// [proj-root-temp] The first binding id a temporary's root takes: a
/// temporary is a place of its own, distinct from every local (whose ids
/// count up from 0 per declaration), and named by its spelling
/// (`Str in names()`).
pub const TEMP_ROOT_BASE: u32 = 1 << 31;

/// [proj-root-temp] The root reference naming the temporary spelled `text`,
/// bound as `id` (at least [`TEMP_ROOT_BASE`]).
pub fn temp_root(text: String, id: u32) -> Ty {
    debug_assert!(id >= TEMP_ROOT_BASE);
    Ty::ValueRef { path: text, roots: vec![id], at: vec![String::new()] }
}

/// [proj-root-const] The id of the constant root: the place a string
/// literal's text lives in, for the whole program (Rust's `'static`). It is
/// a temporary's in all but lifetime: no binding links to it, and nothing
/// writes it.
pub const CONST_ROOT_ID: u32 = u32::MAX;

/// [proj-root-const] The constant root, spelled `const`: a keyword, so no
/// name a program declares can be spelled so.
pub fn const_root() -> Ty {
    Ty::ValueRef { path: salvo_syntax::roots::CONST_ROOT.to_string(), roots: vec![CONST_ROOT_ID], at: vec![String::new()] }
}

/// [proj-root-const] Whether a root reference is the constant root.
pub fn is_const_root(r: &Ty) -> bool {
    matches!(r, Ty::ValueRef { roots, .. } if roots.as_slice() == [CONST_ROOT_ID])
}

/// [proj-root-temp] Whether a root reference names a temporary.
pub fn is_temp_root(r: &Ty) -> bool {
    matches!(r, Ty::ValueRef { roots, .. } if roots.len() == 1 && roots[0] >= TEMP_ROOT_BASE)
}

/// [proj-type] Whether two root references name one root: two rooted
/// places by identity ([`same_identity`]); [proj-root-subst] a place written
/// in an annotation (rooted by name only) and one a call rooted, by name;
/// anything else by `==`.
pub fn same_root(a: &Ty, b: &Ty) -> bool {
    match (a, b) {
        (Ty::ValueRef { roots: ra, at: aa, .. }, Ty::ValueRef { roots: rb, at: ab, .. }) if !ra.is_empty() && !rb.is_empty() => {
            same_identity(ra, aa, rb, ab)
        }
        (Ty::ValueRef { path: pa, .. }, Ty::ValueRef { path: pb, .. }) => pa == pb,
        _ => a == b,
    }
}

/// [proj-root-path] Whether the root reference `have` is `want` or a place
/// below it: `t.members` is within `t` (a narrower root fits where a wider
/// one is asked, design §3.9), never the reverse, and `t.members` is not
/// within `t.bench`. Two rooted places compare by identity, each (root,
/// projection) pair of `have` lying at or below one of `want`'s; a place
/// written in an annotation (rooted by name only) by its spelling.
pub fn root_within(have: &Ty, want: &Ty) -> bool {
    match (have, want) {
        (Ty::ValueRef { roots: ra, at: aa, .. }, Ty::ValueRef { roots: rb, at: ab, .. }) if !ra.is_empty() && !rb.is_empty() => {
            let at = |a: &[String], i: usize| a.get(i).cloned().unwrap_or_else(|| "?".to_string());
            ra.iter().enumerate().all(|(i, r)| rb.iter().enumerate().any(|(j, w)| r == w && path_within(&at(aa, i), &at(ab, j))))
        }
        (Ty::ValueRef { path: pa, .. }, Ty::ValueRef { path: pb, .. }) => path_within(pa, pb),
        _ => same_root(have, want),
    }
}

/// [proj-root-path] Whether the dotted path `have` is `want` or extends it
/// by whole steps (`a.b` within `a` and within `""`, not `a.bc` within
/// `a.b`). An unknown step (`?`) is within nothing but a path ending before it.
pub fn path_within(have: &str, want: &str) -> bool {
    want.is_empty() || have == want || (have.len() > want.len() && have.starts_with(want) && have.as_bytes()[want.len()] == b'.')
}

/// [proj-root-path] The root reference `r` extended by the static steps
/// `steps` (`["members"]`): a place spelled `t` becomes `t.members`, its
/// identity's projection with it. Anything but a place is itself.
pub fn root_below(r: &Ty, steps: &[String]) -> Ty {
    if steps.is_empty() {
        return r.clone();
    }
    match r {
        Ty::ValueRef { path, roots, at } => {
            let tail = steps.join(".");
            let below = |p: &str| if p.is_empty() { tail.clone() } else { format!("{p}.{tail}") };
            Ty::ValueRef { path: format!("{path}.{tail}"), roots: roots.clone(), at: at.iter().map(|a| if a == "?" || a.ends_with(".?") { a.clone() } else { below(a) }).collect() }
        }
        other => other.clone(),
    }
}

/// [proj-root-path] How many variables a link's roots are in: paths below
/// one variable (`t.members | t.bench`) count once, a place of a single
/// container.
pub fn link_variables(link: &Ty) -> usize {
    let mut seen: Vec<String> = Vec::new();
    for r in link_roots(link) {
        let key = match r {
            Ty::ValueRef { roots, .. } if !roots.is_empty() => format!("{roots:?}"),
            Ty::ValueRef { path, .. } => salvo_syntax::roots::root_head(path).to_string(),
            other => other.to_string(),
        };
        if !seen.contains(&key) {
            seen.push(key);
        }
    }
    seen.len()
}

/// [proj-type] A link's roots, "one of", as places: [proj-mixed] a link's `None` root
/// (stored last, the value owned on some path, [`link_owns`]) is no place
/// and is left out.
pub fn link_roots(link: &Ty) -> &[Ty] {
    match link {
        Ty::Link(roots) if roots.last().is_some_and(is_none_root) => &roots[..roots.len() - 1],
        Ty::Link(roots) => roots,
        other => std::slice::from_ref(other),
    }
}

/// [proj-mixed] Whether a link's root set holds `None`: the value is owned on
/// some path (`Str in (xs | None)`).
pub fn link_owns(link: &Ty) -> bool {
    matches!(link, Ty::Link(roots) if roots.last().is_some_and(is_none_root))
}

/// [proj-mixed] A link's roots with its `None` root, if it has one (last).
pub fn link_roots_with_none(link: &Ty) -> Vec<Ty> {
    match link {
        Ty::Link(roots) => roots.clone(),
        other => vec![other.clone()],
    }
}

/// [proj-mixed] A link's roots that are places ([`link_roots`]), owned.
pub fn place_roots(link: &Ty) -> Vec<Ty> {
    link_roots(link).to_vec()
}

thread_local! {
    /// [proj-type] Set while [`is_subtype_but_links`] runs: the link
    /// comparisons ([`chain_fits`], [`links_fit`], struct roots) all agree.
    static LINKS_BLIND: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn links_blind() -> bool {
    LINKS_BLIND.with(|b| b.get())
}

/// [proj-type] Whether `a <: b` once links are set aside: [`is_subtype`]
/// with every link comparison agreeing. What tells a mismatch only in roots
/// (`Str in xs` where `Str in ys` is expected) from one in the type.
pub fn is_subtype_but_links(a: &Ty, b: &Ty) -> bool {
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            LINKS_BLIND.with(|c| c.set(self.0));
        }
    }
    let _restore = Restore(LINKS_BLIND.with(|c| c.replace(true)));
    is_subtype(a, b)
}

/// [proj-type] Whether the link `have` fits where `want` is expected: each
/// of its roots one of `want`'s ([`same_root`]: places by identity, a slot or
/// a fn type's parameter by name). `X in a <: X in (a | b)`, and nothing
/// else (design §3.9).
pub fn link_fits(have: &Ty, want: &Ty) -> bool {
    // [type-unknown-lenient] A root not yet inferred (a struct literal's,
    // while its fields are checked) passes, as an unknown type does.
    if link_roots(have).iter().chain(link_roots(want)).any(|r| r.is_unknown()) {
        return true;
    }
    // [proj-mixed] A value owned on some path is no place: it fits where
    // `None` is among the roots, and nowhere else.
    if link_owns(have) && !link_owns(want) {
        return false;
    }
    // [proj-root-const] The constant root lives as long as any root, so a
    // view into it fits wherever a root is asked.
    link_roots(have).iter().all(|r| is_const_root(r) || link_roots(want).iter().any(|w| root_within(r, w)))
}

/// [proj-type] Whether a projection's chain of links `have` (outermost
/// first) fits where the chain `want` is expected: link by link, lined up at
/// the inner end ([`link_fits`]). [proj-open] A chain that names no root
/// is an *open* position: an `is` test's type, which asks nothing of
/// roots, or a type a body wrote without them, refused once the body is
/// checked [proj-body-roots]; any chain fits it. A rootless chain fits
/// nowhere a root is asked (no value's type is rootless: the entry-gate
/// assertion). Chains of different
/// lengths, which only a generic body's own slot keeps from collapsing
/// (`T in root & list` beside `T in root`, or beside a local's
/// `T in list`), compare on the links they share, lined up at either
/// end.
pub fn chain_fits(have: &[Ty], want: &[Ty]) -> bool {
    if want.is_empty() || links_blind() {
        return true;
    }
    if have.is_empty() {
        return false;
    }
    let n = have.len().min(want.len());
    let inner = have[have.len() - n..].iter().zip(&want[want.len() - n..]).all(|(h, w)| link_fits(h, w));
    inner || (have.len() != want.len() && have[..n].iter().zip(&want[..n]).all(|(h, w)| link_fits(h, w)))
}

/// [proj-type] Whether two chains name the same roots ([`chain_fits`] both
/// ways): what an invariant position asks.
pub fn chain_same(a: &[Ty], b: &[Ty]) -> bool {
    chain_fits(a, b) && chain_fits(b, a)
}

/// [proj-type] Whether a struct's roots `have` fit its roots `want`, link by
/// link ([`link_fits`]). [proj-open] Unsaid roots wanted are an open
/// position, which any fit; unsaid roots had fit nowhere roots are asked.
pub(crate) fn struct_roots_fit(have: &[Ty], want: &[Ty]) -> bool {
    links_blind() || want.is_empty() || (have.len() == want.len() && have.iter().zip(want).all(|(h, w)| link_fits(h, w)))
}

/// [proj-type] For two types equal but for their links (`==`): whether
/// `have`'s links fit `want`'s, by design §3.9's variance. A projection's
/// chain and a struct's roots widen where the type sits covariantly (`X in
/// a <: X in (a | b)`, a read-only or a writable projection alike: the value
/// is in one of the roots either way); a type argument, an array's element,
/// a qualifier's argument and a fn's parameter are invariant, as their
/// types are (a fn's parameter is invariant in `is_subtype` too,
/// [fn-erased-variance]); a fn's result is covariant.
pub fn links_fit(have: &Ty, want: &Ty) -> bool {
    if links_blind() {
        return true;
    }
    // [proj-open] An invariant position asks the links both ways; a type
    // that leaves its roots unsaid is open (a struct literal's before its
    // roots are known, a callback's parameter the position leaves rootless)
    // and takes what it meets, so the direction from it is not asked.
    fn same(a: &Ty, b: &Ty) -> bool {
        links_same(a, b)
    }
    // A fn type inside an invariant position stays invariant in its links.
    fn all_same(a: &[Ty], b: &[Ty]) -> bool {
        a.len() == b.len() && a.iter().zip(b).all(|(x, y)| same(x, y))
    }
    match (have.walk_form(), want.walk_form()) {
        (UnionForm::One(Ty::Qualified { quals: qa, base: ba }), UnionForm::One(Ty::Qualified { quals: qb, base: bb })) => {
            qa.len() == qb.len()
                && qa.iter().zip(qb).all(|(x, y)| (!is_proj_name(&x.name) || chain_fits(&x.links, &y.links)) && all_same(&x.args, &y.args))
                && links_fit(ba, bb)
        }
        (UnionForm::One(Ty::Named { roots: ra, args: aa, .. }), UnionForm::One(Ty::Named { roots: rb, args: ab, .. })) => struct_roots_fit(ra, rb) && all_same(aa, ab),
        (UnionForm::Arms(xa), UnionForm::Arms(xb)) | (UnionForm::One(Ty::Tuple(xa)), UnionForm::One(Ty::Tuple(xb))) => xa.len() == xb.len() && xa.iter().zip(xb).all(|(x, y)| links_fit(x, y)),
        (UnionForm::One(Ty::Array(x)), UnionForm::One(Ty::Array(y))) => same(x, y),
        (UnionForm::One(Ty::Tagged { tag: ta, payload: x }), UnionForm::One(Ty::Tagged { tag: tb, payload: y })) => ta == tb && links_fit(x, y),
        // A fn's parameters take what the expected type's are given
        // (contravariant in their links: a value taking any root, `(w: Str in
        // _) -> …`, fits where a `Str in words` is passed).
        (UnionForm::One(Ty::Fn { params: pa, ret: ra, effects: ea, .. }), UnionForm::One(Ty::Fn { params: pb, ret: rb, effects: eb, .. })) => {
            let ra = fn_result_as_expected(ra, rb, pb);
            pa.len() == pb.len() && pb.iter().zip(pa).all(|(w, h)| links_fit(w, h)) && links_fit(&ra, rb) && result_roots_known(&ra, rb) && all_same(ea, eb)
        }
        _ => true,
    }
}

/// [fn-type-roots] Whether a fn value's result `have` says its roots where
/// the fn type's result `want` names any by parameter: then a call through
/// the fn type borrows only the arguments it names, so a value whose result
/// holds a rootless projection, or a struct `want` roots by parameter with
/// its roots unsaid, does not fit (its roots are not known). Where `want`
/// names none by parameter, the link relations decide ([`links_fit`]).
pub fn result_roots_known(have: &Ty, want: &Ty) -> bool {
    if !has_root_params(want) {
        return true;
    }
    fn rooted_structs(t: &Ty, out: &mut Vec<String>) {
        match t.walk_form() {
            UnionForm::One(Ty::Named { name, roots, args }) => {
                if roots.iter().any(has_root_params) {
                    out.push(name.clone());
                }
                args.iter().for_each(|a| rooted_structs(a, out));
            }
            UnionForm::One(Ty::Qualified { quals, base }) => {
                quals.iter().flat_map(|q| q.args.iter()).for_each(|a| rooted_structs(a, out));
                rooted_structs(base, out);
            }
            UnionForm::Arms(xs) | UnionForm::One(Ty::Tuple(xs)) => xs.iter().for_each(|x| rooted_structs(x, out)),
            UnionForm::One(Ty::Array(x)) => rooted_structs(x, out),
            UnionForm::One(Ty::Tagged { payload, .. }) => rooted_structs(payload, out),
            _ => {}
        }
    }
    fn unknown(t: &Ty, structs: &[String]) -> bool {
        match t.walk_form() {
            UnionForm::One(Ty::Qualified { quals, base }) => {
                quals.iter().any(|q| (is_proj_name(&q.name) && q.links.is_empty()) || q.args.iter().any(|a| unknown(a, structs))) || unknown(base, structs)
            }
            UnionForm::One(Ty::Named { name, roots, args }) => (roots.is_empty() && structs.contains(name)) || args.iter().any(|a| unknown(a, structs)),
            UnionForm::Arms(xs) | UnionForm::One(Ty::Tuple(xs)) => xs.iter().any(|x| unknown(x, structs)),
            UnionForm::One(Ty::Array(x)) => unknown(x, structs),
            UnionForm::One(Ty::Tagged { payload, .. }) => unknown(payload, structs),
            _ => false,
        }
    }
    let mut structs = Vec::new();
    rooted_structs(want, &mut structs);
    !unknown(have, &structs)
}

/// [fn-type-roots] Whether `t` holds a projection naming no root, outside
/// any fn type.
pub fn has_rootless_proj(t: &Ty) -> bool {
    match t.walk_form() {
        UnionForm::One(Ty::Qualified { quals, base }) => quals.iter().any(|q| (is_proj_name(&q.name) && q.links.is_empty()) || q.args.iter().any(has_rootless_proj)) || has_rootless_proj(base),
        UnionForm::One(Ty::Named { args: xs, .. }) | UnionForm::Arms(xs) | UnionForm::One(Ty::Tuple(xs)) => xs.iter().any(has_rootless_proj),
        UnionForm::One(Ty::Array(x)) => has_rootless_proj(x),
        UnionForm::One(Ty::Tagged { payload, .. }) => has_rootless_proj(payload),
        _ => false,
    }
}

/// [proj-type] Whether the qualifier `have` is the qualifier `want`, its
/// links fitting ([`chain_fits`]) where it is a projection's.
fn qual_fits(have: &Qual, want: &Qual) -> bool {
    have.same_but_links(want) && (!is_proj_name(&want.name) || chain_fits(&have.links, &want.links))
}

/// [proj-type] The union of two links' roots (`in a` and `in b` join to
/// `in (a | b)`), the first's order kept.
fn union_link(a: &Ty, b: &Ty) -> Ty {
    let mut roots: Vec<Ty> = Vec::new();
    for r in link_roots(a).iter().chain(link_roots(b)) {
        if !roots.iter().any(|x| same_root(x, r)) {
            roots.push(r.clone());
        }
    }
    // [proj-mixed] Owned on some path of either, owned on some path of the join.
    if link_owns(a) || link_owns(b) {
        roots.push(none_root());
    }
    Ty::Link(roots)
}

/// [proj-type] A chain of links (outermost first) normalized: `None` roots
/// and links left empty are dropped, a link's repeated roots are one, and
/// the chain **collapses** — when a link holds only places (no slot, no fn
/// type parameter), every link outside it is dropped, so `X in squad & hurt` is `X in squad`.
pub fn normalize_chain(links: Vec<Ty>) -> Vec<Ty> {
    let mut out: Vec<Ty> = Vec::new();
    for link in links {
        let mut roots: Vec<Ty> = Vec::new();
        for r in link_roots(&link) {
            if !is_none_root(r) && !roots.iter().any(|x| same_root(x, r)) {
                roots.push(r.clone());
            }
        }
        // [proj-mixed] `None` beside a place stays, last: the value is owned
        // on some path.
        if !roots.is_empty() && (link_owns(&link) || matches!(&link, Ty::Link(rs) if rs.iter().any(is_none_root))) {
            roots.push(none_root());
        }
        if !roots.is_empty() {
            out.push(Ty::Link(roots));
        }
    }
    let real = |l: &Ty| link_roots(l).iter().all(|r| matches!(r, Ty::ValueRef { .. }));
    if let Some(i) = (1..out.len()).rev().find(|&i| real(&out[i])) {
        out.drain(..i);
    }
    out
}

/// [proj-type] At most one projection qualifier per type: the `proj`/`ref`
/// qualifiers of `quals` (its first `outer_from` the inner ones, the rest
/// newly applied) merged into one — named `ref` if either was, since a value
/// read through a slot that holds a position is a position; its links the
/// outer ones first, normalized ([`normalize_chain`]); `ref`'s container
/// argument the inner one's. A projection whose links all normalize away
/// (`T in None`) is no projection; one merged with a rootless projection
/// is rootless.
fn merge_proj_quals(quals: Vec<Qual>, outer_from: usize) -> Vec<Qual> {
    if quals.iter().filter(|q| is_proj_name(&q.name)).count() < 2 && quals.iter().all(|q| !is_proj_name(&q.name) || q.links.is_empty()) {
        return quals;
    }
    let (mut inner, mut outer): (Vec<Qual>, Vec<Qual>) = (Vec::new(), Vec::new());
    let mut rest: Vec<Qual> = Vec::new();
    for (i, q) in quals.into_iter().enumerate() {
        if !is_proj_name(&q.name) {
            rest.push(q);
        } else if i < outer_from {
            inner.push(q);
        } else {
            outer.push(q);
        }
    }
    let projs: Vec<&Qual> = inner.iter().chain(&outer).collect();
    let name = if projs.iter().any(|q| q.name == "ref") { "ref" } else { "proj" };
    let args = projs.iter().find(|q| q.name == name).map(|q| q.args.clone()).unwrap_or_default();
    // [proj-open] A rootless projection is open, so the merge is too, as a
    // join with one is.
    let rootless = projs.iter().any(|q| q.links.is_empty());
    let links = if rootless { Vec::new() } else { normalize_chain(outer.iter().chain(&inner).flat_map(|q| q.links.iter().cloned()).collect()) };
    // [proj-handle] A position is in one container: a handle merged with a
    // projection of several roots (`T in d` at `T := … in (squad |
    // bench)`) is a read-only projection of them.
    let name = if name == "ref" && projs.len() > 1 && projs.iter().any(|q| q.name == "proj" && q.links.first().is_some_and(|l| link_variables(l) > 1)) { "proj" } else { name };
    if rootless || !links.is_empty() {
        rest.push(Qual { name: name.to_string(), args, links, effect: false });
    }
    rest
}

/// [proj-type] Two types one but for their links ([`same_but_spelling`]),
/// joined: each projection qualifier's chain and each struct root merged link
/// by link (`Str in a` and `Str in b` are `Str in (a | b)`). Chains
/// of different lengths line up at their inner end, the longer one's outer
/// links kept; a rootless projection (a temporary's) joined with any
/// stays rootless.
pub fn join_links(a: &Ty, b: &Ty) -> Ty {
    fn chains(a: &[Ty], b: &[Ty]) -> Vec<Ty> {
        if a.is_empty() || b.is_empty() {
            return Vec::new();
        }
        let (long, short) = if a.len() >= b.len() { (a, b) } else { (b, a) };
        let skip = long.len() - short.len();
        let mut out: Vec<Ty> = long[..skip].to_vec();
        out.extend(long[skip..].iter().zip(short).map(|(x, y)| if a.len() >= b.len() { union_link(x, y) } else { union_link(y, x) }));
        normalize_chain(out)
    }
    let all = |xs: &[Ty], ys: &[Ty]| -> Vec<Ty> { xs.iter().zip(ys).map(|(x, y)| join_links(x, y)).collect() };
    // [union-ceiling] A set's arms hold no link: rebuilt from its arms it would lose
    // its ceiling's positions.
    // [option-arms] Nor does `Option`'s `Some`, which its flat view reads as its payload.
    if a.is_set() || a.is_option_some() {
        return a.clone();
    }
    match (a.walk_form(), b.walk_form()) {
        (UnionForm::One(Ty::Qualified { quals: qa, base: ba }), UnionForm::One(Ty::Qualified { quals: qb, base: bb })) if qa.len() == qb.len() => Ty::Qualified {
            quals: qa
                .iter()
                .zip(qb)
                .map(|(x, y)| Qual { links: if is_proj_name(&x.name) { chains(&x.links, &y.links) } else { x.links.clone() }, args: all(&x.args, &y.args), ..x.clone() })
                .collect(),
            base: Box::new(join_links(ba, bb)),
        },
        (UnionForm::One(Ty::Named { name, roots: ra, args: aa }), UnionForm::One(Ty::Named { roots: rb, args: ab, .. })) if aa.len() == ab.len() => Ty::Named {
            name: name.clone(),
            roots: if ra.len() == rb.len() { ra.iter().zip(rb).map(|(x, y)| union_link(x, y)).collect() } else { Vec::new() },
            args: all(aa, ab),
        },
        (UnionForm::Arms(xa), UnionForm::Arms(xb)) if xa.len() == xb.len() => {
            a.zip_union_arms(|x, i| join_links(x, &xb[i]))
        }
        (UnionForm::One(Ty::Tuple(xa)), UnionForm::One(Ty::Tuple(xb))) if xa.len() == xb.len() => Ty::Tuple(all(xa, xb)),
        (UnionForm::One(Ty::Array(x)), UnionForm::One(Ty::Array(y))) => Ty::Array(Box::new(join_links(x, y))),
        (UnionForm::One(Ty::Tagged { tag: ta, payload: x }), UnionForm::One(Ty::Tagged { tag: tb, payload: y })) if ta == tb => Ty::tagged(ta.clone(), join_links(x, y)),
        (UnionForm::One(Ty::Fn { params: pa, ret: ra, contract, effects }), UnionForm::One(Ty::Fn { params: pb, ret: rb, .. })) if pa.len() == pb.len() => Ty::Fn {
            params: all(pa, pb),
            ret: Box::new(join_links(ra, rb)),
            contract: contract.clone(),
            effects: effects.clone(),
        },
        _ => a.clone(),
    }
}

impl Ty {
    /// [type-assert] Whether two types that are one type ([`same_type`])
    /// also name the same links: each projection's chain link by link and
    /// each struct's roots, a link compared as the set of the places it
    /// names (by spelling: a written type's roots are named, a value's
    /// rooted too). What `type!` adds to `same_type` (user, 2026-11-21).
    pub fn links_agree(&self, other: &Ty) -> bool {
        fn names(l: &Ty) -> Vec<String> {
            let mut out: Vec<String> = link_roots(l).iter().map(|r| with_links_hidden(|| r.to_string())).collect();
            out.sort();
            out.dedup();
            out
        }
        fn chain(links: &[Ty]) -> Vec<Vec<String>> {
            links.iter().map(names).collect()
        }
        fn all(a: &[Ty], b: &[Ty]) -> bool {
            a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.links_agree(y))
        }
        match (self.walk_form(), other.walk_form()) {
            (UnionForm::One(Ty::Qualified { quals: qa, base: ba }), UnionForm::One(Ty::Qualified { quals: qb, base: bb })) => {
                let pa = qa.iter().find(|q| is_proj_name(&q.name));
                let pb = qb.iter().find(|q| is_proj_name(&q.name));
                let projs = match (pa, pb) {
                    (Some(x), Some(y)) => chain(&x.links) == chain(&y.links),
                    (None, None) => true,
                    _ => false,
                };
                projs && qa.iter().all(|x| qb.iter().find(|y| y.name == x.name).is_none_or(|y| all(&x.args, &y.args))) && ba.links_agree(bb)
            }
            (UnionForm::One(Ty::Named { roots: ra, args: aa, .. }), UnionForm::One(Ty::Named { roots: rb, args: ab, .. })) => {
                ra.len() == rb.len() && ra.iter().zip(rb).all(|(x, y)| names(x) == names(y)) && all(aa, ab)
            }
            (UnionForm::Arms(xa), UnionForm::Arms(xb)) => xa.len() == xb.len() && xa.iter().all(|x| xb.iter().any(|y| same_type(x, y) && x.links_agree(y))),
            (UnionForm::One(Ty::Tuple(xa)), UnionForm::One(Ty::Tuple(xb))) => all(xa, xb),
            (UnionForm::One(Ty::Array(x)), UnionForm::One(Ty::Array(y))) => x.links_agree(y),
            (UnionForm::One(Ty::Tagged { payload: x, .. }), UnionForm::One(Ty::Tagged { payload: y, .. })) => x.links_agree(y),
            (UnionForm::One(Ty::Fn { params: pa, ret: ra, .. }), UnionForm::One(Ty::Fn { params: pb, ret: rb, .. })) => all(pa, pb) && ra.links_agree(rb),
            _ => true,
        }
    }

    /// [proj-type-var] The roots this type itself lives in, which a rooted
    /// type variable `It(?i)` binds: a projection's outermost link, else a
    /// struct's declared roots; a union's arms' together. What the type holds
    /// deeper (a list's projected elements) is not its own: `None` (empty).
    pub fn own_roots(&self) -> Vec<Ty> {
        let mut out: Vec<Ty> = Vec::new();
        let add = |rs: &[Ty], out: &mut Vec<Ty>| {
            for r in rs {
                if !out.iter().any(|x| same_root(x, r)) {
                    out.push(r.clone());
                }
            }
        };
        match self.walk_form() {
            // [tag-claims] A tag lives in its payload's roots.
            UnionForm::One(Ty::Tagged { payload, .. }) => return payload.own_roots(),
            UnionForm::One(Ty::Qualified { quals, base }) => match quals.iter().find(|q| is_proj_name(&q.name)) {
                Some(q) => {
                    if let Some(l) = q.links.first() {
                        add(&place_roots(l), &mut out);
                    }
                }
                None => return base.own_roots(),
            },
            UnionForm::One(Ty::Named { roots, .. }) => {
                for l in roots {
                    add(&place_roots(l), &mut out);
                }
            }
            UnionForm::Arms(arms) => {
                for a in arms {
                    add(&a.own_roots(), &mut out);
                }
            }
            _ => {}
        }
        out
    }

    /// [proj-type] Every root reference in this type: its projection
    /// qualifiers' links and its structs' roots, recursively (type and
    /// qualifier arguments, union arms, tuple elements, arrays, fn types),
    /// each once, in order of appearance.
    pub fn roots_of(&self) -> Vec<Ty> {
        fn walk(t: &Ty, out: &mut Vec<Ty>) {
            let add = |links: &[Ty], out: &mut Vec<Ty>| {
                for r in links.iter().flat_map(|l| link_roots(l).to_vec()) {
                    if !out.iter().any(|x| same_root(x, &r)) {
                        out.push(r);
                    }
                }
            };
            match t {
                Ty::Subset { .. } | Ty::Free { .. } | Ty::Inst { .. } => match t.walk_form() {
                    UnionForm::Arms(xs) => xs.iter().for_each(|x| walk(x, out)),
                    UnionForm::One(one) if !std::ptr::eq(one, t) => walk(one, out),
                    UnionForm::One(_) => {}
                },
                Ty::Named { roots, args, .. } => {
                    add(roots, out);
                    args.iter().for_each(|a| walk(a, out));
                }
                Ty::Qualified { quals, base } => {
                    for q in quals {
                        add(&q.links, out);
                        q.args.iter().for_each(|a| walk(a, out));
                    }
                    walk(base, out);
                }
                Ty::Tagged { payload, .. } => walk(payload, out),
                Ty::Tuple(xs) => xs.iter().for_each(|x| walk(x, out)),
                Ty::Array(e) => walk(e, out),
                Ty::Fn { params, ret, .. } => {
                    params.iter().for_each(|p| walk(p, out));
                    walk(ret, out);
                }
                Ty::Link(_) => add(std::slice::from_ref(t), out),
                Ty::RootSlot(_) | Ty::RootParam(_) => add(std::slice::from_ref(t), out),
                Ty::RootedVar { slot, .. } => add(&[Ty::RootSlot(slot.clone())], out),
                Ty::FnName(_) | Ty::ValueRef { .. } | Ty::Const(_) | Ty::Lit(_) | Ty::Var(_) | Ty::Any | Ty::Never | Ty::Unknown => {}
            }
        }
        let mut out = Vec::new();
        walk(self, &mut out);
        out
    }

    /// [proj-type] Whether two types are equal **with** their links and
    /// struct roots, which `==` does not read.
    pub fn same_with_links(&self, other: &Ty) -> bool {
        fn all(a: &[Ty], b: &[Ty]) -> bool {
            a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.same_with_links(y))
        }
        // [union-root] A set compares through its view, whose arms carry its roots.
        match (self.walk_form(), other.walk_form()) {
            (UnionForm::One(Ty::Named { name: na, roots: ra, args: aa }), UnionForm::One(Ty::Named { name: nb, roots: rb, args: ab })) => na == nb && all(ra, rb) && all(aa, ab),
            (UnionForm::One(Ty::Qualified { quals: qa, base: ba }), UnionForm::One(Ty::Qualified { quals: qb, base: bb })) => {
                qa.len() == qb.len() && qa.iter().zip(qb).all(|(x, y)| x == y && all(&x.args, &y.args) && all(&x.links, &y.links)) && ba.same_with_links(bb)
            }
            (UnionForm::One(Ty::Link(a)), UnionForm::One(Ty::Link(b))) | (UnionForm::Arms(a), UnionForm::Arms(b)) | (UnionForm::One(Ty::Tuple(a)), UnionForm::One(Ty::Tuple(b))) => all(a, b),
            (UnionForm::One(Ty::Array(a)), UnionForm::One(Ty::Array(b))) => a.same_with_links(b),
            (UnionForm::One(Ty::Tagged { tag: ta, payload: a }), UnionForm::One(Ty::Tagged { tag: tb, payload: b })) => ta == tb && a.same_with_links(b),
            (UnionForm::One(Ty::Fn { params: pa, ret: ra, contract: ca, effects: ea }), UnionForm::One(Ty::Fn { params: pb, ret: rb, contract: cb, effects: eb })) => {
                all(pa, pb) && ra.same_with_links(rb) && fn_contracts_same(pa, ra, ca, pb, rb, cb) && all(ea, eb)
            }
            (UnionForm::One(Ty::RootedVar { name: na, slot: sa }), UnionForm::One(Ty::RootedVar { name: nb, slot: sb })) => na == nb && sa == sb,
            (UnionForm::One(Ty::RootedVar { .. }), UnionForm::One(Ty::Var(_))) | (UnionForm::One(Ty::Var(_)), UnionForm::One(Ty::RootedVar { .. })) => false,
            _ => self == other,
        }
    }

    /// [proj-type] This type's spelling without its roots: what a key, a
    /// generated name or any other text a representation is chosen by reads,
    /// so a type's roots never change one.
    pub fn key_display(&self) -> String {
        with_links_hidden(|| self.to_string())
    }

    /// [proj-type] Whether this type holds at most one projection qualifier
    /// at every level: the invariant `qualify` keeps.
    pub fn one_proj_qual(&self) -> bool {
        match self {
            Ty::Subset { .. } | Ty::Free { .. } | Ty::Inst { .. } => match self.walk_form() {
                UnionForm::Arms(xs) => xs.iter().all(Ty::one_proj_qual),
                UnionForm::One(one) => std::ptr::eq(one, self) || one.one_proj_qual(),
            },
            Ty::Qualified { quals, base } => {
                quals.iter().filter(|q| is_proj_name(&q.name)).count() <= 1
                    && quals.iter().all(|q| q.args.iter().all(Ty::one_proj_qual))
                    && base.one_proj_qual()
            }
            Ty::Named { args, .. } | Ty::Tuple(args) => args.iter().all(Ty::one_proj_qual),
            Ty::Tagged { payload, .. } => payload.one_proj_qual(),
            Ty::Array(e) => e.one_proj_qual(),
            Ty::Fn { params, ret, .. } => params.iter().all(Ty::one_proj_qual) && ret.one_proj_qual(),
            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => true,
            Ty::FnName(_) | Ty::ValueRef { .. } | Ty::Const(_) | Ty::Lit(_) | Ty::Var(_) | Ty::Any | Ty::Never | Ty::Unknown => true,
        }
    }
}

/// [proj-root-slot] The slots of a signature's types (`tys`) written
/// directly over a type variable, `T in ?r`, each with its variable: the
/// innermost link over the variable, every root of it a slot, and none of
/// them a struct's root (`DequeIter<T>(?l)` is no slot of `T`'s even where
/// `(T in ?l)?` writes it over `T`). In order of first
/// occurrence.
pub fn slots_over_vars(tys: &[&Ty]) -> Vec<(String, String)> {
    fn walk(t: &Ty, f: &mut impl FnMut(&Ty)) {
        f(t);
        match t.walk_form() {
            UnionForm::One(Ty::Qualified { quals, base }) => {
                for q in quals {
                    q.args.iter().for_each(|a| walk(a, f));
                }
                walk(base, f);
            }
            UnionForm::One(Ty::Named { args, .. }) | UnionForm::Arms(args) | UnionForm::One(Ty::Tuple(args)) => args.iter().for_each(|a| walk(a, f)),
            UnionForm::One(Ty::Tagged { payload, .. }) => walk(payload, f),
            UnionForm::One(Ty::Array(x)) => walk(x, f),
            UnionForm::One(Ty::Fn { params, ret, .. }) => {
                params.iter().for_each(|a| walk(a, f));
                walk(ret, f);
            }
            _ => {}
        }
    }
    let mut struct_roots: Vec<String> = Vec::new();
    for t in tys {
        walk(t, &mut |t| {
            if let Ty::Named { roots, .. } = t {
                for l in roots {
                    for r in link_roots(l) {
                        if let Ty::RootSlot(s) = r {
                            struct_roots.push(s.clone());
                        }
                    }
                }
            }
        });
    }
    let mut found: Vec<(String, String)> = Vec::new();
    for t in tys {
        walk(t, &mut |t| {
            let Ty::Qualified { quals, base } = t else { return };
            let (Ty::Var(v) | Ty::RootedVar { name: v, .. }) = base.as_ref() else { return };
            for q in quals.iter().filter(|q| is_proj_name(&q.name)) {
                let Some(l) = q.links.last() else { continue };
                let roots = link_roots(l);
                if roots.is_empty() || !roots.iter().all(|r| matches!(r, Ty::RootSlot(s) if !struct_roots.contains(s))) {
                    continue;
                }
                for r in roots {
                    if let Ty::RootSlot(s) = r {
                        if !found.iter().any(|(x, _)| x == s) {
                            found.push((s.clone(), v.clone()));
                        }
                    }
                }
            }
        });
    }
    found
}

/// [proj-root-slot] `t` with every root slot taken out, the shape a fn
/// value's type has until fn types carry slots: a
/// slot in `over_vars` (see [`slots_over_vars`]) right over its type
/// variable goes with its link (the variable stands for what it binds), any
/// other slot leaves its link (a projection left with no link is a
/// projection of no known root), a struct whose roots named a slot is
/// rootless, and a rooted variable (`It(?i)`) is its variable.
pub fn unslot(t: &Ty, over_vars: &[String]) -> Ty {
    if let Some(set) = t.rebuild_set(|a| unslot(a, over_vars)) {
        return set;
    }
    fn has_slot(l: &Ty) -> bool {
        link_roots(l).iter().any(|r| matches!(r, Ty::RootSlot(_)))
    }
    let un = |t: &Ty| unslot(t, over_vars);
    match t.union_form() {
        UnionForm::One(Ty::RootedVar { name, .. }) => Ty::Var(name.clone()),
        UnionForm::One(Ty::Qualified { quals, base }) => {
            let over_var = matches!(base.as_ref(), Ty::Var(_) | Ty::RootedVar { .. });
            let mut kept: Vec<Qual> = Vec::new();
            for q in quals {
                let mut q = q.map_tys(un);
                if is_proj_name(&q.name) && q.links.iter().any(has_slot) {
                    let mut links = q.links.clone();
                    if over_var && links.last().is_some_and(|l| link_roots(l).iter().all(|r| matches!(r, Ty::RootSlot(s) if over_vars.contains(s)))) {
                        links.pop();
                        if links.is_empty() {
                            continue;
                        }
                    }
                    q.links = links
                        .iter()
                        .map(|l| Ty::Link(link_roots(l).iter().filter(|r| !matches!(r, Ty::RootSlot(_))).cloned().collect()))
                        .filter(|l| !link_roots(l).is_empty())
                        .collect();
                }
                kept.push(q);
            }
            let base = un(base);
            if kept.is_empty() {
                base
            } else {
                base.qualify(kept)
            }
        }
        UnionForm::One(Ty::Named { name, roots, args }) => Ty::Named {
            name: name.clone(),
            roots: if roots.iter().any(has_slot) { Vec::new() } else { roots.clone() },
            args: args.iter().map(un).collect(),
        },
        UnionForm::Arms(_) => t.map_union_arms(un),
        UnionForm::One(Ty::Tuple(xs)) => Ty::Tuple(xs.iter().map(un).collect()),
        UnionForm::One(Ty::Array(x)) => Ty::Array(Box::new(un(x))),
        UnionForm::One(Ty::Tagged { tag, payload }) => Ty::tagged(tag.clone(), un(payload)),
        UnionForm::One(Ty::Fn { params, ret, contract, effects }) => Ty::Fn {
            params: params.iter().map(un).collect(),
            ret: Box::new(un(ret)),
            contract: contract.clone(),
            effects: effects.clone(),
        },
        UnionForm::One(other) => other.clone(),
    }
}

/// [ir-union-instance] `t` with every [`Ty::Inst`] replaced by its positional
/// view, at any depth.
pub fn expand_instances(t: &Ty) -> Ty {
    expand_instances_where(t, &|_| true)
}

/// [ir-union-instance] `t` with each [`Ty::Inst`] that `expand` answers true
/// for replaced by its positional view, at any depth; the others kept, their
/// arguments and views expanded the same way.
pub fn expand_instances_where(t: &Ty, expand: &dyn Fn(&Ty) -> bool) -> Ty {
    let rec = |x: &Ty| expand_instances_where(x, expand);
    match t {
        Ty::Inst { view, .. } if expand(t) => match view.form() {
            UnionForm::Arms(arms) => Ty::anon_union(arms.iter().map(&rec).collect()),
            UnionForm::One(one) => rec(one),
        },
        Ty::Inst { key, args, view } => Ty::Inst { key: key.clone(), args: args.iter().map(&rec).collect(), view: view.map(&rec) },
        Ty::Named { name, roots, args } => Ty::Named { name: name.clone(), roots: roots.clone(), args: args.iter().map(&rec).collect() },
        opt if opt.is_bare_option() => crate::ir::unions::map_optional(opt, rec).unwrap_or_else(|| opt.clone()),
        Ty::Tuple(xs) => Ty::Tuple(xs.iter().map(&rec).collect()),
        Ty::Array(x) => Ty::Array(Box::new(rec(x))),
        Ty::Tagged { tag, payload } => Ty::Tagged { tag: tag.clone(), payload: Box::new(rec(payload)) },
        Ty::Qualified { quals, base } => Ty::Qualified { quals: quals.iter().map(|q| q.map_tys(rec)).collect(), base: Box::new(rec(base)) },
        Ty::Fn { params, ret, contract, effects } => Ty::Fn {
            params: params.iter().map(&rec).collect(),
            ret: Box::new(rec(ret)),
            contract: contract.clone(),
            effects: effects.iter().map(&rec).collect(),
        },
        other => other.clone(),
    }
}

/// [fn-type-roots] `t` with each root of its links that `f` answers replaced
/// by what it answers (nothing: the root is dropped, and a projection left
/// with no link is rootless, a struct with an empty root link rootless), at
/// every depth but inside a fn type, whose root references are its own.
pub fn map_roots_outside_fns(t: &Ty, f: &mut dyn FnMut(&Ty) -> Option<Vec<Ty>>) -> Ty {
    if let Some(set) = t.rebuild_set(|a| map_roots_outside_fns(a, f)) {
        return set;
    }
    fn link(l: &Ty, f: &mut dyn FnMut(&Ty) -> Option<Vec<Ty>>) -> Ty {
        let mut out: Vec<Ty> = Vec::new();
        for r in link_roots(l) {
            match f(r) {
                Some(rs) => out.extend(rs),
                None => out.push(r.clone()),
            }
        }
        Ty::Link(out)
    }
    match t.union_form() {
        UnionForm::One(Ty::Qualified { quals, base }) => Ty::Qualified {
            quals: quals
                .iter()
                .map(|q| {
                    let args = q.args.iter().map(|a| map_roots_outside_fns(a, f)).collect();
                    let links = if is_proj_name(&q.name) && !q.links.is_empty() { normalize_chain(q.links.iter().map(|l| link(l, f)).collect()) } else { q.links.clone() };
                    Qual { args, links, ..q.clone() }
                })
                .collect(),
            base: Box::new(map_roots_outside_fns(base, f)),
        },
        UnionForm::One(Ty::Named { name, roots, args }) => {
            let mapped: Vec<Ty> = roots.iter().map(|l| link(l, f)).collect();
            let rootless = mapped.iter().any(|l| link_roots(l).is_empty());
            Ty::Named { name: name.clone(), roots: if rootless { Vec::new() } else { mapped }, args: args.iter().map(|a| map_roots_outside_fns(a, f)).collect() }
        }
        UnionForm::Arms(_) => t.map_union_arms(|x| map_roots_outside_fns(x, f)),
        UnionForm::One(Ty::Tuple(xs)) => Ty::Tuple(xs.iter().map(|x| map_roots_outside_fns(x, f)).collect()),
        UnionForm::One(Ty::Array(x)) => Ty::Array(Box::new(map_roots_outside_fns(x, f))),
        UnionForm::One(Ty::Tagged { tag, payload }) => Ty::tagged(tag.clone(), map_roots_outside_fns(payload, f)),
        UnionForm::One(Ty::Link(_)) => link(t, f),
        UnionForm::One(other) => other.clone(),
    }
}

/// [fn-type-roots] A fn type's parameter or result type with each root
/// naming one of the fn type's own parameters (`names`, by position; a
/// field path below one is the parameter) as that parameter's index,
/// `Ty::RootParam(i)`: `(xs: Mut Array<Int>, ys: Mut Array<Int>) ->
/// Pair<Int, Int>(xs, ys)` is rooted in `#0` and `#1`. A nested fn type
/// keeps its own.
pub fn name_root_params(t: &Ty, names: &[Option<&str>]) -> Ty {
    if names.iter().all(Option::is_none) {
        return t.clone();
    }
    map_roots_outside_fns(t, &mut |r| {
        let Ty::ValueRef { path, .. } = r else { return None };
        let head = path.split('.').next().unwrap_or(path);
        names.iter().position(|n| *n == Some(head)).map(|i| vec![Ty::RootParam(i)])
    })
}

/// [fn-type-roots] A fn type (under its qualifiers) whose parameters' and
/// result's roots naming its own parameters are by index
/// ([`name_root_params`]); anything else is itself.
pub fn fn_roots_by_param(t: &Ty, names: &[Option<&str>]) -> Ty {
    match t {
        Ty::Qualified { quals, base } if matches!(**base, Ty::Fn { .. }) => Ty::Qualified { quals: quals.clone(), base: Box::new(fn_roots_by_param(base, names)) },
        Ty::Tagged { tag, payload } => Ty::tagged(tag.clone(), fn_roots_by_param(payload, names)),
        Ty::Fn { params, ret, contract, effects } => Ty::Fn {
            params: params.iter().map(|p| name_root_params(p, names)).collect(),
            ret: Box::new(name_root_params(ret, names)),
            contract: contract.clone(),
            effects: effects.clone(),
        },
        other => other.clone(),
    }
}

/// [fn-type-roots] The places a fn type's parameter `p` is a view of: the
/// roots its outermost projection names, when every one is a place or a
/// slot (an enclosing signature's, `in ?r`), no root by parameter.
/// `None` otherwise.
pub fn param_view_places(p: &Ty) -> Option<Vec<Ty>> {
    let mut t = p;
    loop {
        match t {
            Ty::Qualified { quals, base } => match quals.iter().find(|q| is_proj_name(&q.name)) {
                Some(q) => {
                    let roots = q.links.first().map(|l| link_roots(l).to_vec()).unwrap_or_default();
                    let places = !roots.is_empty() && roots.iter().all(|r| matches!(r, Ty::ValueRef { .. } | Ty::RootSlot(_)));
                    return places.then_some(roots);
                }
                None => t = base,
            },
            // [tag-claims] The projection a tag's payload carries.
            Ty::Tagged { payload, .. } => t = payload,
            _ => return None,
        }
    }
}

/// [fn-type-roots] A fn value's result `ret` read where it is expected
/// with parameters `params`: a root naming the value's parameter `#i` is
/// the places `params[i]` is a view of ([`param_view_places`]), since every
/// call through the expected type passes them; any other `#i` stays.
pub fn fn_result_in_param_places(ret: &Ty, params: &[Ty]) -> Ty {
    subst_root_params(ret, &mut |i| params.get(i).and_then(param_view_places).unwrap_or_else(|| vec![Ty::RootParam(i)]))
}

/// [fn-type-roots] A fn value's result `have` as a fit against an expected
/// result `want` with parameters `params` reads it: in the places those
/// parameters view ([`fn_result_in_param_places`]) where `want` names no
/// parameter, as it is where `want` does (then the value must name the same
/// parameters, whatever places they view).
pub fn fn_result_as_expected<'t>(have: &'t Ty, want: &Ty, params: &[Ty]) -> std::borrow::Cow<'t, Ty> {
    if has_root_params(have) && !has_root_params(want) {
        std::borrow::Cow::Owned(fn_result_in_param_places(have, params))
    } else {
        std::borrow::Cow::Borrowed(have)
    }
}

/// [fn-type-roots] `t` (a fn type's parameter or result type) with each of
/// the fn type's own parameter roots, `Ty::RootParam(i)`, replaced by
/// `f(i)`: a call's argument places, or nothing (the root unsaid). A nested
/// fn type's are its own and stay.
pub fn subst_root_params(t: &Ty, f: &mut dyn FnMut(usize) -> Vec<Ty>) -> Ty {
    if !has_root_params(t) {
        return t.clone();
    }
    map_roots_outside_fns(t, &mut |r| match r {
        Ty::RootParam(i) => Some(f(*i)),
        _ => None,
    })
}

/// [fn-type-roots] The first of `names` (a fn type's own parameters) that
/// a fn type nested in `t`'s parameters or result names as a root.
pub fn nested_fn_names(t: &Ty, names: &[Option<&str>]) -> Option<String> {
    // [union-recursive] A walker: a union naming itself is read with that reference as its name.
    fn nested(t: &Ty, out: &mut Vec<Ty>) {
        match t.walk_form() {
            UnionForm::One(Ty::Fn { params, ret, .. }) => {
                for p in params.iter().chain(std::iter::once(&**ret)) {
                    out.extend(p.roots_of());
                }
            }
            UnionForm::One(Ty::Qualified { quals, base }) => {
                quals.iter().flat_map(|q| q.args.iter()).for_each(|a| nested(a, out));
                nested(base, out);
            }
            UnionForm::One(Ty::Named { args: xs, .. }) | UnionForm::Arms(xs) | UnionForm::One(Ty::Tuple(xs)) => xs.iter().for_each(|x| nested(x, out)),
            UnionForm::One(Ty::Array(x)) => nested(x, out),
            UnionForm::One(Ty::Tagged { payload, .. }) => nested(payload, out),
            _ => {}
        }
    }
    let Ty::Fn { params, ret, .. } = t.shape() else { return None };
    let mut found = Vec::new();
    for p in params.iter().chain(std::iter::once(&**ret)) {
        nested(p, &mut found);
    }
    found.iter().find_map(|r| match r {
        Ty::ValueRef { path, roots, .. } if roots.is_empty() => {
            let head = path.split('.').next().unwrap_or(path);
            names.iter().flatten().find(|n| **n == head).map(|n| n.to_string())
        }
        _ => None,
    })
}

/// [fn-type-roots] A fn type (under its qualifiers) with its roots by
/// parameter unsaid; anything else is itself.
pub fn unsay_fn_root_params(t: &Ty) -> Ty {
    match t {
        Ty::Qualified { quals, base } if matches!(**base, Ty::Fn { .. }) => Ty::Qualified { quals: quals.clone(), base: Box::new(unsay_fn_root_params(base)) },
        Ty::Tagged { tag, payload } => Ty::tagged(tag.clone(), unsay_fn_root_params(payload)),
        Ty::Fn { params, ret, contract, effects } => Ty::Fn {
            params: params.iter().map(|p| subst_root_params(p, &mut |_| Vec::new())).collect(),
            ret: Box::new(subst_root_params(ret, &mut |_| Vec::new())),
            contract: contract.clone(),
            effects: effects.clone(),
        },
        other => other.clone(),
    }
}

/// [fn-type-roots] Whether `t` names a fn type's own parameter outside any
/// nested fn type.
pub fn has_root_params(t: &Ty) -> bool {
    match t.walk_form() {
        UnionForm::One(Ty::Qualified { quals, base }) => {
            quals.iter().any(|q| q.links.iter().any(has_root_params) || q.args.iter().any(has_root_params)) || has_root_params(base)
        }
        UnionForm::One(Ty::Named { roots, args, .. }) => roots.iter().any(has_root_params) || args.iter().any(has_root_params),
        UnionForm::Arms(xs) | UnionForm::One(Ty::Tuple(xs)) => xs.iter().any(has_root_params),
        UnionForm::One(Ty::Array(x)) => has_root_params(x),
        UnionForm::One(Ty::Tagged { payload, .. }) => has_root_params(payload),
        UnionForm::One(Ty::Link(rs)) => rs.iter().any(|r| matches!(r, Ty::RootParam(_))),
        UnionForm::One(Ty::RootParam(_)) => true,
        _ => false,
    }
}

/// [fn-type-roots] Whether `t` holds a fn type naming its result's or
/// parameters' roots by index anywhere.
pub fn mentions_root_params(t: &Ty) -> bool {
    match t.walk_form() {
        UnionForm::One(Ty::Fn { params, ret, effects, .. }) => params.iter().chain(effects).chain(std::iter::once(&**ret)).any(|x| has_root_params(x) || mentions_root_params(x)),
        UnionForm::One(Ty::Qualified { quals, base }) => quals.iter().any(|q| q.args.iter().any(mentions_root_params)) || mentions_root_params(base),
        UnionForm::One(Ty::Named { args, .. }) | UnionForm::Arms(args) | UnionForm::One(Ty::Tuple(args)) => args.iter().any(mentions_root_params),
        UnionForm::One(Ty::Array(x)) => mentions_root_params(x),
        UnionForm::One(Ty::Tagged { payload, .. }) => mentions_root_params(payload),
        _ => false,
    }
}

/// [proj-opt-slot] A union with its top-level qualifiers moved onto its value
/// arms: `Mut (A | B)` is `Mut A | Mut B`, which is how an arm-wise reading
/// sees it. Anything else is itself.
pub fn spread_union_quals(t: &Ty) -> Ty {
    match t {
        // [tag-claims] A tag holds its payload's claims.
        Ty::Tagged { tag, payload } => Ty::Tagged { tag: tag.clone(), payload: Box::new(spread_union_quals(payload)) },
        // [union-ceiling] Over a set, its ceiling's arms take the qualifiers, so the
        // positions stay the ceiling's.
        Ty::Qualified { quals, base } if base.is_set() => {
            base.rebuild_set(|a| if a.is_none_ty() { a.clone() } else { a.clone().qualify(quals.clone()) }).unwrap_or_else(|| t.clone())
        }
        Ty::Qualified { quals, base } if (**base).is_union_like() => {
            base.map_union_arms(|a| if a.is_none_ty() { a.clone() } else { a.clone().qualify(quals.clone()) })
        }
        other @ (Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. }) => other.clone(),
        other => other.clone(),
    }
}

/// [type-union] [union-tag-type] The first tag a union's arms hold over two
/// payload types, as (tag, the first arm's payload, the later arm's), in
/// written order. A union holds one payload type per tag.
pub fn tag_payload_conflict(arms: &[Ty]) -> Option<(String, Ty, Ty)> {
    for (i, a) in arms.iter().enumerate() {
        let Ty::Tagged { tag, payload } = a else { continue };
        for b in &arms[i + 1..] {
            if let Ty::Tagged { tag: tb, payload: pb } = b {
                if tb == tag && !same_but_spelling(payload, pb) {
                    return Some((tag.clone(), (**payload).clone(), (**pb).clone()));
                }
            }
        }
    }
    None
}

/// Whether a type variable occurs anywhere in `t`.
pub fn mentions_var(t: &Ty) -> bool {
    match t.walk_form() {
        UnionForm::One(Ty::Var(_)) | UnionForm::One(Ty::RootedVar { .. }) => true,
        UnionForm::One(Ty::Named { args, .. }) | UnionForm::Arms(args) | UnionForm::One(Ty::Tuple(args)) => args.iter().any(mentions_var),
        UnionForm::One(Ty::Qualified { base, .. }) => mentions_var(base),
        UnionForm::One(Ty::Tagged { payload, .. }) => mentions_var(payload),
        UnionForm::One(Ty::Array(e)) => mentions_var(e),
        UnionForm::One(Ty::Fn { params, ret, effects, .. }) => params.iter().chain(effects).any(mentions_var) || mentions_var(ret),
        // [proj-type] A root reference names a place, slot or parameter, never a type variable.
        UnionForm::One(Ty::Link(_)) | UnionForm::One(Ty::RootSlot(_)) | UnionForm::One(Ty::RootParam(_)) => false,
        _ => false,
    }
}

/// [proj-opt-slot] Whether a union has a borrowed (`proj`/`ref`) value arm.
pub fn has_borrowed_arm(t: &Ty) -> bool {
    spread_union_quals(t).union_arms().is_some_and(|arms| arms.iter().any(|a| a.is_proj()))
}

/// [proj-opt-slot] How a value with borrowed arms is borrowed as an owned
/// one (a value that is not a union being its one arm):
/// for each value arm of `to`, in order, the arm of `from` that lands there
/// (`None` when no arm of `from` does). An arm lands where its type, with
/// `proj`/`ref` and `Mut` dropped, is the target arm's with `Mut` dropped —
/// the arm identity of [type-union-arm-identity], which erases qualifiers, except
/// that a wrapper tag (`Ok`, `Err`) is kept, since it is what tells two arms
/// of one base apart. `None` when some value arm of `from` lands nowhere.
pub fn read_arm_map(from: &Ty, to: &Ty) -> Option<Vec<(Option<Ty>, Ty)>> {
    let (fv, tv) = (read_value_arms(from), read_value_arms(to));
    let at = read_arm_positions(from, to)?;
    Some(tv.into_iter().zip(at).map(|(t, i)| (i.map(|i| fv[i].clone()), t)).collect())
}

/// The value arms [`read_arm_map`] pairs: a value that is not a union is its
/// one arm, and a qualified union's qualifiers are spread over its arms.
pub fn read_value_arms(t: &Ty) -> Vec<Ty> {
    match spread_union_quals(t).union_form() {
        UnionForm::Arms(arms) => arms.iter().filter(|a| !a.is_none_ty()).cloned().collect(),
        UnionForm::One(other @ (Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. })) => vec![other.clone()],
        UnionForm::One(other) if other.is_none_ty() => Vec::new(),
        UnionForm::One(other) => vec![other.clone()],
    }
}

/// [`read_arm_map`] as positions: for each value arm of `to`
/// ([`read_value_arms`]), the index of the value arm of `from` that lands
/// there.
pub fn read_arm_positions(from: &Ty, to: &Ty) -> Option<Vec<Option<usize>>> {
    let (fv, tv) = (read_value_arms(from), read_value_arms(to));
    // One arm to one arm: it lands there, whatever claims it carries.
    let single = |t: &Ty, v: &[Ty]| v.len() == 1 && !spread_union_quals(t).has_none_arm();
    if single(from, &fv) && single(to, &tv) {
        return Some(vec![Some(0)]);
    }
    let mut drop: HashSet<String> = proj_names();
    drop.insert("Mut".to_string());
    let key = |t: &Ty| t.clone().remove_quals(&drop);
    if fv.iter().any(|f| !tv.iter().any(|t| key(t) == key(f))) {
        return None;
    }
    // [proj-mixed] Arms of one key land in order: the projection and the
    // owned arm of `Str in xs | Str` are two arms, each its own.
    let mut used: Vec<bool> = vec![false; fv.len()];
    Some(
        tv.iter()
            .map(|t| {
                let at = fv.iter().enumerate().position(|(i, f)| !used[i] && key(f) == key(t)).or_else(|| fv.iter().position(|f| key(f) == key(t)));
                if let Some(i) = at {
                    used[i] = true;
                }
                at
            })
            .collect(),
    )
}

/// [qual-depend] [qual-depend-field] Whether two rooted place identities
/// (a `ValueRef`'s `roots` with their parallel `at` projections) name the
/// same value: the same set of (root, projection) pairs. An empty side is
/// no identity and agrees with nothing.
pub fn same_identity(ra: &[u32], aa: &[String], rb: &[u32], ab: &[String]) -> bool {
    fn pairs(r: &[u32], a: &[String]) -> Vec<(u32, String)> {
        debug_assert_eq!(r.len(), a.len(), "a claim identity's roots and projections run parallel");
        let mut out: Vec<(u32, String)> = r
            .iter()
            .enumerate()
            // A missing projection is unknown, never the whole root.
            .map(|(i, id)| (*id, a.get(i).cloned().unwrap_or_else(|| "?".to_string())))
            .collect();
        out.sort();
        out.dedup();
        out
    }
    !ra.is_empty() && pairs(ra, aa) == pairs(rb, ab)
}

/// [qual-depend-field] Whether two qualifiers state the same fact: the same
/// name and arguments, where two *rooted* place arguments agree by identity
/// whatever their spelling — the `Idx(str)` a destructured local reads and the
/// `Idx(parsing.str)` a field read gives are one claim, not two.
pub fn same_claim(a: &Qual, b: &Qual) -> bool {
    a.name == b.name
        && a.effect == b.effect
        && a.args.len() == b.args.len()
        && a.args.iter().zip(&b.args).all(|(x, y)| match (x, y) {
            (Ty::ValueRef { roots: ra, at: aa, .. }, Ty::ValueRef { roots: rb, at: ab, .. })
                if !ra.is_empty() && !rb.is_empty() =>
            {
                same_identity(ra, aa, rb, ab)
            }
            _ => x == y,
        })
}

/// [qual-depend-field] [type-union] Whether two types are **one type spelled
/// two ways**: equal (`==`) everywhere, except that two *rooted* place
/// arguments agree by identity ([`same_identity`]) whatever their spelling.
/// What a union's arms dedup by: unlike [`same_type`], nothing else is
/// compared as a set, so `List<A | B>` and `List<B | A>` stay two arms (a
/// nested union's arm order is its runtime identity
/// [type-union-arm-identity]).
pub fn same_but_spelling(a: &Ty, b: &Ty) -> bool {
    fn all(a: &[Ty], b: &[Ty]) -> bool {
        a.len() == b.len() && a.iter().zip(b).all(|(x, y)| same_but_spelling(x, y))
    }
    if a.is_lit_set() || b.is_lit_set() {
        return same_but_spelling(&lit_view(a), &lit_view(b));
    }
    // [union-nominal] Two named unions are one only when they are one union: never by
    // their arms.
    match (a, b) {
        // [option-arms] An `Option` is spelled as the flat optional it reads as.
        (x, y) if x.is_bare_option() || y.is_bare_option() => return same_but_spelling(&x.walk_ty(), &y.walk_ty()),
        (Ty::Subset { ceiling: ca, arms: xa, .. }, Ty::Subset { ceiling: cb, arms: xb, .. }) => {
            // [union-narrow-payload] A narrowed arm is another type than the arm as declared.
            let narrowed = ca.narrowed.len() == cb.narrowed.len() && ca.narrowed.iter().zip(&cb.narrowed).all(|((i, x), (j, y))| i == j && same_but_spelling(x, y));
            return ca.key == cb.key && xa == xb && all(&ca.args, &cb.args) && narrowed;
        }
        (s @ Ty::Subset { .. }, _) | (_, s @ Ty::Subset { .. }) if !s.is_one_arm_subset() => return false,
        _ => {}
    }
    match (a.walk_form(), b.walk_form()) {
        (UnionForm::One(Ty::ValueRef { roots: ra, at: aa, .. }), UnionForm::One(Ty::ValueRef { roots: rb, at: ab, .. })) if !ra.is_empty() && !rb.is_empty() => {
            same_identity(ra, aa, rb, ab)
        }
        (UnionForm::One(Ty::Qualified { quals: qa, base: ba }), UnionForm::One(Ty::Qualified { quals: qb, base: bb })) => {
            qa.len() == qb.len()
                && qa.iter().zip(qb).all(|(x, y)| x.name == y.name && x.effect == y.effect && all(&x.args, &y.args))
                && same_but_spelling(ba, bb)
        }
        (UnionForm::One(Ty::Named { name: na, args: aa, .. }), UnionForm::One(Ty::Named { name: nb, args: ab, .. })) => na == nb && all(aa, ab),
        (UnionForm::One(Ty::Tagged { tag: ta, payload: pa }), UnionForm::One(Ty::Tagged { tag: tb, payload: pb })) => ta == tb && same_but_spelling(pa, pb),
        (UnionForm::Arms(xa), UnionForm::Arms(xb)) | (UnionForm::One(Ty::Tuple(xa)), UnionForm::One(Ty::Tuple(xb))) => all(xa, xb),
        (UnionForm::One(Ty::Array(x)), UnionForm::One(Ty::Array(y))) => same_but_spelling(x, y),
        (
            UnionForm::One(Ty::Fn { params: pa, ret: ra, contract: ca, effects: ea }),
            UnionForm::One(Ty::Fn { params: pb, ret: rb, contract: cb, effects: eb }),
        ) => all(pa, pb) && same_but_spelling(ra, rb) && ca == cb && all(ea, eb),
        _ => a == b,
    }
}

/// [lit-subset] The key of the ceiling made for the literals `arms`: their base types, in the
/// order their first literal was written (`#literals<Str, Int>`).
fn literal_key(arms: &[Ty]) -> String {
    let mut bases: Vec<&str> = Vec::new();
    for a in arms {
        let base = match crate::literal::arm_lit(a) {
            Some(l) => l.base(),
            None => crate::literal::open_payload(a)
                .and_then(|p| match p.strip_quals() {
                    Ty::Named { name, .. } => Some(name.as_str()),
                    _ => None,
                })
                .unwrap_or(""),
        };
        if !bases.contains(&base) {
            bases.push(base);
        }
    }
    format!("{LITERAL_CEILING}<{}>", bases.join(", "))
}

/// [lit-subset] A set of literals as the union of its literals, which every relation reads it
/// as; any other type is itself.
fn lit_view(t: &Ty) -> std::borrow::Cow<'_, Ty> {
    if t.is_lit_set() {
        t.view_ty()
    } else {
        std::borrow::Cow::Borrowed(t)
    }
}

/// [union-recursive] Runs `walk` over two different sets, one of them of a recursive ceiling,
/// unless the same walker (`which`) is already relating that exact pair (ceilings, arguments and
/// arms) further up: then the answer is `on_cycle`. Two named unions are two types
/// ([union-nominal]), and two instances of one are related by their arguments, so a walk that
/// relates one's arms to the other's (`Array List<Json>` against `Array List<J2>`, `Node
/// List<Tree<Int>>` against `Node List<Tree<Long>>`) would otherwise meet the pair again inside
/// the arms, without end. The answer is the least one: the pair does not relate through itself.
/// Recursion is regular [union-recursive], so a walk meets the same pair again, never a growing
/// one.
pub fn across_recursive_unions<R>(which: &'static str, a: &Ty, b: &Ty, on_cycle: R, walk: impl FnOnce() -> R) -> R {
    thread_local! {
        static RELATING: std::cell::RefCell<Vec<(&'static str, Ty, Ty)>> = const { std::cell::RefCell::new(Vec::new()) };
    }
    let (sa @ Ty::Subset { ceiling: ca, .. }, sb @ Ty::Subset { ceiling: cb, .. }) = (a.strip_quals(), b.strip_quals()) else { return walk() };
    if sa == sb || !(ca.info.is_recursive() || cb.info.is_recursive()) {
        return walk();
    }
    let pair = (which, sa.clone(), sb.clone());
    if RELATING.with(|r| r.borrow().contains(&pair)) {
        return on_cycle;
    }
    RELATING.with(|r| r.borrow_mut().push(pair));
    struct Pop;
    impl Drop for Pop {
        fn drop(&mut self) {
            RELATING.with(|r| r.borrow_mut().pop());
        }
    }
    let _pop = Pop;
    walk()
}

/// [type-assert] Whether two types are **the same type exactly**: the same
/// base and the same set of qualifiers, in whatever order, down through type
/// arguments, qualifier arguments, union arms (in any order), tuple
/// elements and fn types. Two rooted place arguments agree by identity, as
/// [`same_claim`] has it (`Idx(str)` of a destructured `str` is
/// `Idx(parsing.str)`); a root-free one agrees only with a root-free one of
/// the same spelling. Nothing is a subtype here: `NonEmpty List<Int>` is
/// not `List<Int>`.
///
/// [proj-type] Links count: two projections are one type when their chains
/// name the same roots ([`chain_same`]; [proj-open] a rootless chain, an
/// open type's, agrees only with a rootless one), and two structs when
/// their roots do.
/// [`same_shape`] is the same comparison without links.
pub fn same_type(a: &Ty, b: &Ty) -> bool {
    same_type_with(a, b, true)
}

/// [proj-type] [`same_type`] without links: whether two types are one type
/// but for the roots they name — what a site asks that looks for *where* an
/// element type sits rather than relating two values' types.
pub fn same_shape(a: &Ty, b: &Ty) -> bool {
    same_type_with(a, b, false)
}

fn same_type_with(a: &Ty, b: &Ty, links: bool) -> bool {
    across_recursive_unions(if links { "same_type" } else { "same_shape" }, a, b, false, || same_type_with_inner(a, b, links))
}

fn same_type_with_inner(a: &Ty, b: &Ty, links: bool) -> bool {
    let all = |a: &[Ty], b: &[Ty]| a.len() == b.len() && a.iter().zip(b).all(|(x, y)| same_type_with(x, y, links));
    fn same_set<T>(a: &[T], b: &[T], same: impl Fn(&T, &T) -> bool) -> bool {
        a.len() == b.len() && a.iter().all(|x| b.iter().any(|y| same(x, y))) && b.iter().all(|y| a.iter().any(|x| same(x, y)))
    }
    let same_qual = |a: &Qual, b: &Qual| {
        a.name == b.name && a.effect == b.effect && all(&a.args, &b.args) && (!links || !is_proj_name(&a.name) || chain_same(&a.links, &b.links))
    };
    // [option-arms] `Option`'s `Some` is its arm, never its payload, which its flat view reads it as.
    let some = |t: &Ty| matches!(t, Ty::Subset { .. }) && t.is_option_some();
    if some(a) || some(b) {
        return some(a) && some(b) && matches!((a.option_payload(), b.option_payload()), (Some(x), Some(y)) if same_type_with(x, y, links));
    }
    // [union-recursive] A walker: a union naming itself is compared with that reference as its
    // name, so two uses of one recursive union end.
    match (a.walk_form(), b.walk_form()) {
        (UnionForm::One(Ty::Qualified { quals: qa, base: ba }), UnionForm::One(Ty::Qualified { quals: qb, base: bb })) => same_set(qa, qb, same_qual) && same_type_with(ba, bb, links),
        (UnionForm::One(Ty::Named { name: na, args: aa, roots: ra }), UnionForm::One(Ty::Named { name: nb, args: ab, roots: rb })) => {
            na == nb && all(aa, ab) && (!links || (struct_roots_fit(ra, rb) && struct_roots_fit(rb, ra)))
        }
        (UnionForm::One(Ty::Tagged { tag: ta, payload: pa }), UnionForm::One(Ty::Tagged { tag: tb, payload: pb })) => ta == tb && same_type_with(pa, pb, links),
        (UnionForm::Arms(xa), UnionForm::Arms(xb)) => same_set(xa, xb, |x, y| same_type_with(x, y, links)),
        (UnionForm::One(Ty::Tuple(xa)), UnionForm::One(Ty::Tuple(xb))) => all(xa, xb),
        (UnionForm::One(Ty::Array(x)), UnionForm::One(Ty::Array(y))) => same_type_with(x, y, links),
        (
            UnionForm::One(Ty::Fn { params: pa, ret: ra, contract: ca, effects: ea }),
            UnionForm::One(Ty::Fn { params: pb, ret: rb, contract: cb, effects: eb }),
        ) => all(pa, pb) && same_type_with(ra, rb, links) && ca == cb && same_set(ea, eb, |x, y| same_type_with(x, y, links)),
        (UnionForm::One(Ty::ValueRef { path: pa, roots: ra, at: aa }), UnionForm::One(Ty::ValueRef { path: pb, roots: rb, at: ab })) => {
            if ra.is_empty() || rb.is_empty() {
                ra.is_empty() && rb.is_empty() && pa == pb
            } else {
                same_identity(ra, aa, rb, ab)
            }
        }
        _ => a == b,
    }
}

/// The subtype relation. `Unknown` is compatible in both directions so that
/// unchecked code never produces cascading errors.
///
/// [proj-type] Links count (design §3.9): `X in a <: X in (a | b)` and
/// nothing else, a writable target invariant in its element, a type
/// argument invariant ([`links_fit`], [`chain_fits`]); [proj-open] a
/// rootless projection (an open type's) is fitted by any links and fits
/// none, but in an invariant position takes the roots it meets
/// ([`links_same`]).
/// [union-nominal] Whether a value of `a` converts to `b` arm by arm, as a written `::`
/// asks: it fits, or it is a union each of whose arms fits `b` (a set of one named
/// union into another, rebuilt by its arms' types).
pub fn converts_by_arms(a: &Ty, b: &Ty) -> bool {
    // [union-convert] A union of several arms does not give its payload to a type that is no
    // union: `::` converts across unions, never into one value's type.
    if a.is_wrapper_union() && !b.is_union_like() {
        return matches!(b.strip_quals(), Ty::Any | Ty::Unknown | Ty::Never) && is_subtype(a, b);
    }
    // [union-convert] Two named unions of different ceilings rebuild arm by arm; the arm that
    // has no home, or whose payload does not convert, is reported where the rebuild is made.
    if crate::union_convert::across_ceilings(a, b) {
        return true;
    }
    converts_into(a, b) || (a.is_union_like() && a.value_arms().iter().all(|x| converts_into(x, b)) && (!a.has_none_arm() || b.has_none_arm()))
}

thread_local! {
    /// [union-subtype-arms] Set while [`converts_into`] asks the question: a bare value may then
    /// enter an arm of a named union (the implicit wrap), at any depth the relation reaches.
    static ENTERS_ARMS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// [type-union-join] Whether `a`, one arm of a union that is its payload at run time
/// (`Result<Never, Empty>.Err`), fits the same arm of another instance (`Result<Never, E>.Err`) by
/// its payload: the conversion is the payload's (`Checker::coerce_repr`, `payload_held_pair`).
fn payload_held_fits(a: &Ty, b: &Ty) -> bool {
    let held = |t: &Ty| t.is_one_arm_subset() && t.tagged_arm().is_none() && !t.is_option() && !t.is_lit_set();
    match (a, b) {
        (Ty::Subset { ceiling: x, arms: p, .. }, Ty::Subset { ceiling: y, arms: q, .. }) if x.key == y.key && p == q && held(a) && held(b) => {
            p.iter().next().is_some_and(|i| converts_into(&x.arm_payload(i), &y.arm_payload(i)))
        }
        _ => false,
    }
}

/// [union-join-rows] The join of two rows: either when one holds the other; arms of one union by
/// [`join_types`] (two subsets of it, or tag applications, which `resolve` finds the one union in
/// scope of: `Err(Empty)` with `Err(Bad { pos: 1 })` is `Result<Never, E>.Err`); else the free union
/// of both's members (flattened and ordered by `Ty::free_of`, so it does not depend on their order).
/// Two declared types are two members, never the union some declaration of both would be.
fn join_row(a: &Ty, b: &Ty, resolve: &mut dyn FnMut(&Ty, &Ty) -> Option<Ty>) -> Option<Ty> {
    if a == b || matches!(b, Ty::Never) {
        return Some(a.clone());
    }
    if matches!(a, Ty::Never) {
        return Some(b.clone());
    }
    if a.is_unknown() || b.is_unknown() || mentions_var(a) || mentions_var(b) {
        return None;
    }
    if is_subtype(a, b) {
        return Some(b.clone());
    }
    if is_subtype(b, a) {
        return Some(a.clone());
    }
    let key = |t: &Ty| match t {
        Ty::Subset { ceiling, .. } if t.is_set() => Some(Some(ceiling.key.clone())),
        Ty::Tagged { .. } => Some(None),
        _ => None,
    };
    let one_union = match (key(a), key(b)) {
        (Some(Some(x)), Some(Some(y))) => x == y,
        (Some(_), Some(_)) => true,
        _ => false,
    };
    if one_union {
        if let Some(joined) = join_types(a, b, resolve) {
            return Some(joined);
        }
    }
    Some(Ty::free_of(vec![a.clone(), b.clone()]))
}

/// [type-union-join] The **join** of two values' types by the subtype order, the one machinery every
/// place values meet one type uses (a type variable bound by several arguments, the branches of an
/// `if`, a `when` or a `?:`, a list's elements, an inferred return type):
/// * the same type, or `Never` (the bottom) and the other, is the other;
/// * one that converts into the other joins to the larger (`Empty` and `E`: `E`);
/// * subsets of one union join to the smallest subset holding both, each type argument the join of
///   the two (`Result<Int, Never>.Ok` and `Result<Never, Str>.Err`: `Result<Int, Str>`); a subset
///   and a value of one of its arms (an auto-tagged arm's payload, or the tag itself) add that arm;
/// * for the declaration's row argument (`UnionInfo::row`, its position among the arguments), two rows join to
///   the free union of their members [union-join-rows];
/// * two values no union holds yet (`E.Empty` and `E.Bad` written as their tags) are what `resolve`
///   finds: the checker's lookup of the one declared union in scope holding them [union-join].
///
/// `None` when no common supertype exists (`Int` and `Str` under one tag): no free union is formed.
pub fn join_types(a: &Ty, b: &Ty, resolve: &mut dyn FnMut(&Ty, &Ty) -> Option<Ty>) -> Option<Ty> {
    if a == b || matches!(b, Ty::Never) {
        return Some(a.clone());
    }
    if matches!(a, Ty::Never) {
        return Some(b.clone());
    }
    if a.is_unknown() || b.is_unknown() || mentions_var(a) || mentions_var(b) {
        return None;
    }
    if converts_into(a, b) {
        return Some(b.clone());
    }
    if converts_into(b, a) {
        return Some(a.clone());
    }
    let (set, rest) = match (a, b) {
        (Ty::Subset { .. }, _) => (a, b),
        (_, Ty::Subset { .. }) => (b, a),
        _ => return resolve(a, b),
    };
    let Ty::Subset { ceiling, arms, .. } = set else { return None };
    if ceiling.info.is_option() || set.is_lit_set() {
        return None;
    }
    let mut held: Vec<usize> = arms.iter().collect();
    let mut ceiling = ceiling.clone();
    let row = ceiling.info.row;
    match rest {
        Ty::Subset { ceiling: c, arms: more, .. } => {
            if c.key != ceiling.key || c.args.len() != ceiling.args.len() || !c.narrowed.is_empty() || !ceiling.narrowed.is_empty() || rest.is_lit_set() {
                return None;
            }
            let mut args = Vec::with_capacity(c.args.len());
            for (i, (x, y)) in ceiling.args.iter().zip(&c.args).enumerate() {
                args.push(if row == Some(i) { join_row(x, y, resolve)? } else { join_types(x, y, resolve)? });
            }
            ceiling = ceiling.with_args(args);
            held.extend(more.iter());
        }
        Ty::Tagged { tag, payload } => {
            let i = (0..ceiling.info.arms.len()).find(|&i| !ceiling.info.arms[i].auto_tagged && ceiling.info.arms[i].tag == *tag)?;
            // A tag over a type parameter's payload joins that argument with the payload
            // (`Err Empty` beside `Result<Never, E>.Err`: `E`).
            let param = match &ceiling.info.arms[i].payload {
                Ty::Var(v) => ceiling.info.params.iter().position(|p| p == v),
                _ => None,
            };
            match param {
                Some(k) if ceiling.narrowed.is_empty() => {
                    let joined = if row == Some(k) { join_row(&ceiling.args[k], payload, resolve)? } else { join_types(&ceiling.args[k], payload, resolve)? };
                    let mut args = ceiling.args.clone();
                    args[k] = joined;
                    ceiling = ceiling.with_args(args);
                }
                _ if converts_into(rest, &ceiling.arm_ty(i)) => {}
                _ => return None,
            }
            held.push(i);
        }
        plain if !matches!(plain, Ty::Qualified { .. } | Ty::Free { .. }) && !plain.is_union_like() => {
            held.push((0..ceiling.info.arms.len()).find(|&i| ceiling.info.arms[i].auto_tagged && ceiling.arm_ty(i) == *plain)?);
        }
        _ => return None,
    }
    // The join is an upper bound in the subtype order, or none: a union's variance (an argument
    // under `Mut`, [union-variance]) refuses what reads as a join argument by argument.
    // A row widens by a rebuild, not by subtyping [free-widen]: it is compared as the join's.
    let joined = Ty::subset(ceiling, crate::union_model::ArmSet::of(held));
    let fits = |t: &Ty| {
        let t = match (t, row, &joined) {
            (Ty::Subset { ceiling: c, arms, .. }, Some(k), Ty::Subset { ceiling: j, .. }) if c.key == j.key && k < c.args.len() => {
                let mut args = c.args.clone();
                args[k] = j.args[k].clone();
                Ty::subset(c.with_args(args), arms.clone())
            }
            _ => t.clone(),
        };
        converts_into(&t, &joined) || payload_held_fits(&t, &joined)
    };
    (fits(a) && fits(b)).then_some(joined)
}

/// [union-subtype-arms] [union-lift] Whether a value of `a` is taken where `b` is wanted, by
/// subtyping or by the implicit conversion that wraps a bare value into an arm of a named union
/// (`"x"` into `Text.Plain`, `1` into `Number`, `Map<Str, Json>` into `Json`). A bare payload is
/// never a subtype of the union ([`is_subtype`]); the sites that convert (a store, an argument,
/// a return, a tag's payload, `::`) ask this, and record the wrap.
///
/// The question is the relation [`is_subtype`] answered before the two were told apart, at every
/// depth it reaches (a fn value's parameters and result included; a type argument and a tuple's
/// element still refuse a wrap, [`no_rebuild`]). The cycle guard of [`across_recursive_unions`]
/// is not keyed by the mode: sound because no strict walk runs inside a lenient one.
pub fn converts_into(a: &Ty, b: &Ty) -> bool {
    if is_subtype(a, b) {
        return true;
    }
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            ENTERS_ARMS.with(|c| c.set(self.0));
        }
    }
    let _restore = Restore(ENTERS_ARMS.with(|c| c.replace(true)));
    is_subtype(a, b)
}

/// [union-subtype-arms] Whether a bare value (no union, set, tag or variable) of `a` would fit
/// the named union `b` only by entering one of its arms: the wrap [`converts_into`] allows.
fn enters_named_arm(a: &Ty, b: &Ty) -> bool {
    let (a, b) = (a.strip_quals(), b.strip_quals());
    matches!(b, Ty::Subset { .. }) && !b.is_option() && !b.is_lit_set() && !a.is_set() && !a.is_union_like() && !matches!(a, Ty::Tagged { .. } | Ty::Var(_))
}

/// [union-unwrap] Runs `f` with the entry of a bare value into a named union's arm off: a tag's payload
/// read where the union is wanted (`C1 Int` as the `Int` it holds) is the payload as it is, never a bare
/// value that wraps into some other union's arm (`C1 Int` is no `A1 Int`, nor a member of `A | B`).
fn without_entering_arms<R>(f: impl FnOnce() -> R) -> R {
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            ENTERS_ARMS.with(|c| c.set(self.0));
        }
    }
    let _restore = Restore(ENTERS_ARMS.with(|c| c.replace(false)));
    f()
}

pub fn is_subtype(a: &Ty, b: &Ty) -> bool {
    across_recursive_unions("is_subtype", a, b, false, || is_subtype_inner(a, b))
}

fn is_subtype_inner(a: &Ty, b: &Ty) -> bool {
    if a.is_unknown() || b.is_unknown() {
        return true;
    }
    // [option-arms] [union-nominal] Two `Option`s compare by their payloads: equality reads them as
    // the flat optional they erase to, so `P1?` and `P2?` of two unions with the same arms are equal
    // there, and a `P1` is no `P2`.
    if let (Some(pa), Some(pb)) = (a.option_payload(), b.option_payload()) {
        // [option-arms] `Option`'s `Some` fits an `Option` (or its `Some`) whose payload its own fits.
        if a.is_option_some() && matches!(a, Ty::Subset { .. }) && matches!(b, Ty::Subset { .. }) {
            return is_subtype(pa, pb) || (b.is_bare_option() && !b.is_option_some() && is_subtype(pa, b));
        }
        // [free-widen] An optional of an instance is no optional of the instance with a wider row:
        // the rebuild is of the value, which the optional hides (narrow it first).
        if crate::union_convert::row_widening(pa, pb) {
            return false;
        }
        if !same_but_links(pa, pb) && same_but_links(a, b) {
            return is_subtype(pa, pb);
        }
        // [option] With a nested optional on either side the flat view would lose a level
        // (`Int??` reads as `Int? | None`, every arm of which fits `Int?`): an `Option` fits
        // another by its payload, or as a value of the other's payload (`Int?` into `Int??` is
        // `Some` of it). `Int??` into `Int?` takes `flat`.
        if a.is_bare_option() && b.is_bare_option() && (pa.may_be_none() || pb.may_be_none()) {
            return is_subtype(pa, pb) || is_subtype(a, pb);
        }
    }
    if same_but_links(a, b) {
        return links_fit(a, b);
    }
    // [proj-mixed] An owned value fits a projection whose roots hold `None`:
    // it is the value on the path that owns it, a writable position's
    // (`Mut T in (c | None)`) too. A read-only borrow of a `Mut` element
    // takes none (`joins_owned`).
    if b.may_own() && b.joins_owned() && !a.is_proj() && !matches!(a, Ty::Never) && !a.is_union_like() {
        return is_subtype(a, &b.strip_top_proj());
    }
    // [lit-subset] A set of literals is related by its literals, as any union of them; a part of a
    // declared union that holds only its literals (`Mixed."x"`) is those literals to it.
    // The part is its literals' values to anything but a named union: they widen to their base.
    let literals = matches!(a, Ty::Subset { ceiling, arms, .. } if !a.is_lit_set() && arms.iter().all(|i| matches!(ceiling.arm_ty(i), Ty::Lit(_))));
    if literals && !(matches!(b, Ty::Subset { .. }) && !b.is_lit_set()) {
        return is_subtype(&a.view_ty(), &lit_view(b));
    }
    if a.is_lit_set() || b.is_lit_set() {
        return is_subtype(&lit_view(a), &lit_view(b));
    }
    // [union-nominal] Two named unions are two types whatever their arms: a set fits a set of
    // another union only as a value of one of its arms, or as the payload a one-arm set is.
    if let (Ty::Subset { ceiling: ca, arms: held, .. }, Ty::Subset { ceiling: cb, arms: want, .. }) = (a, b) {
        if ca.key != cb.key {
            if let Some(i) = held.iter().next().filter(|_| held.len() == 1) {
                // [union-nominal] Two one-arm unions are two types though both are their
                // payload at run time: a `Count` is no `Other`.
                if ca.info.arms.len() == 1 && cb.info.arms.len() == 1 {
                    return false;
                }
                // [union-nominal] A payload-less arm is its union's alone: it has no payload
                // another union could hold, so `Json.Null` is no `J2` that also lists `Null`. It
                // enters another union only inside an arm that holds its own (`Json | Int`).
                let arm = ca.arm_ty(i);
                if arm.is_unit_tag() {
                    return want.iter().any(|j| {
                        let held = cb.arm_ty(j);
                        matches!(held, Ty::Subset { .. }) && is_subtype(a, &held)
                    });
                }
                return is_subtype(&arm, b);
            }
            return want.iter().any(|i| is_subtype(a, &cb.arm_ty(i)));
        }
        // [free-widen] Two instances whose free-union rows differ are two types at run time: a value
        // moves between them by a rebuild (`::` at a call argument), never as a subtype.
        if crate::union_convert::row_widening(a, b) {
            return false;
        }
        // [union-subtype-arms] A set of a union's arms is a subtype of every wider set of the same
        // union: arm by arm, each arm of `a` fitting the same arm of `b` (`Json.Null <: Json`).
        if !a.is_lit_set() && !b.is_lit_set() && !a.is_option() && held.iter().all(|i| want.contains(i)) && ca.args.len() == cb.args.len() {
            if held.iter().all(|i| is_subtype(&ca.arm_ty(i), &cb.arm_ty(i))) && (!a.has_none_arm() || b.has_none_arm()) {
                return true;
            }
        }
    }
    // [union-lift-one-arm] A tag works as an alias that wraps the value in its arm: a value that
    // fits the payload of a one-arm subset converts into it (`"x"` into a `Text.Plain`), never as a
    // subtype. The payload is the run-time value, so nothing is rebuilt; a type argument, a tuple's
    // element or a fn type's parameter keeps the two apart ([`no_rebuild`]).
    if let Ty::Subset { ceiling, arms, .. } = b {
        if let (1, Some(i), true) = (arms.len(), arms.iter().next(), ENTERS_ARMS.with(|c| c.get())) {
            let bare = a.strip_quals();
            if !bare.is_set() && !bare.is_union_like() && !matches!(bare, Ty::Tagged { .. }) {
                if let Ty::Tagged { payload, .. } = ceiling.arm_ty(i) {
                    if !payload.is_union_like() && !payload.is_set() {
                        return is_subtype(a, &payload);
                    }
                }
            }
        }
    }
    match (a.union_form(), b.union_form()) {
        (UnionForm::One(Ty::Never), _) => true,
        (_, UnionForm::One(Ty::Any)) => true,
        // [qual-depend] Place identities inside qualifier arguments: rooted
        // against rooted requires agreement; a root-free side is a template
        // and stays lenient (an annotation cannot resolve roots).
        (UnionForm::One(Ty::ValueRef { roots: ra, at: aa, .. }), UnionForm::One(Ty::ValueRef { roots: rb, at: ab, .. })) => {
            ra.is_empty() || rb.is_empty() || same_identity(ra, aa, rb, ab)
        }
        // [qual-const] Constants agree exactly or not at all; range
        // containment would need the qualifier's own semantics, which is
        // the recorded remainder of the constants step (ROADMAP.md).
        (UnionForm::One(Ty::Const(x)), UnionForm::One(Ty::Const(y))) => x == y,
        // [type-literal] A literal widens to its base: a `"A"` is a `Str`.
        (UnionForm::One(Ty::Lit(l)), UnionForm::One(Ty::Named { name, args, .. })) if args.is_empty() && name == l.base() => true,
        // [type-literal] A union with literals widens to its runtime shape
        // (`"A" | "B" | Other Str` is a `Str` where one is expected).
        (UnionForm::Arms(_), _) if crate::literal::mentions_lit(a) && {
            let w = crate::literal::widen(a);
            w != *a && is_subtype(&w, b)
        } => true,
        // A union is a subtype when every arm is.
        (UnionForm::Arms(arms), _) => arms.iter().all(|arm| is_subtype(arm, b)),
        // A qualified union group (`Ok (A | B)`) matches an identical union
        // arm, or may drop its group qualifiers (checked before the any-arm
        // rule below, which would compare the whole group against arms)
        // [qual-group].
        (UnionForm::One(one @ Ty::Qualified { quals, base }), _) if (**base).is_union_like() => {
            // [option-arms] `Option`'s `Some` is read here as its payload, its one form.
            if !std::ptr::eq(one, a) && matches!(a, Ty::Subset { .. }) && a.is_option_some() {
                return is_subtype(one, b);
            }
            if let Some(arms) = b.union_arms() {
                if arms.iter().any(|arm| same_but_links(a, arm) && links_fit(a, arm)) {
                    return true;
                }
                // [when-proj-subject] A borrow of a union is a borrow of
                // whichever arm it holds: `(A | B) in _ <: (A in _) |
                // (B in _)`. Never the reverse, and never into a borrowed
                // union (a borrow of a wider union is a different value).
                if quals.iter().all(|q| q.name == "proj") && is_subtype(&spread_union_quals(a), b) {
                    return true;
                }
            }
            // [proj-type] The group may drop its qualifiers only if none is a
            // never-drop one: `(A | B) in _` is a borrow of the union, not
            // the union.
            if quals.iter().any(|q| q.drop_block().is_some()) {
                // …unless the target is the same group minus droppable
                // extras, handled by the qualified/qualified arm below.
                if let Ty::Qualified { .. } = b {
                    // fall through to the general arm
                } else {
                    return false;
                }
            } else {
                return is_subtype(base, b);
            }
            match b {
                Ty::Qualified { quals: qb, base: bb } => {
                    is_subtype(base, bb)
                        && qb.iter().all(|q| quals.iter().any(|x| qual_fits(x, q)))
                        && quals
                            .iter()
                            .filter(|q| q.drop_block().is_some())
                            .all(|q| qb.iter().any(|x| x.same_but_links(q)))
                }
                Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => false,
                _ => false,
            }
        }
        // [union-unwrap] A tagged value fits the union of an arm it fits
        // as it is, or else as its payload (`Good (Int | Str)` is an `Int |
        // Str`, every tag dropped).
        (UnionForm::One(Ty::Tagged { payload, .. }), UnionForm::Arms(arms)) => arms.iter().any(|arm| is_subtype(a, arm)) || without_entering_arms(|| is_subtype(payload.untag(), b)),
        // A non-union is a subtype of a union when it fits some arm.
        // [literal-other] A value of the literals' base is in the open arm `Other` of a union of
        // literals, which tells it from the listed literals by value. (A written literal the union
        // does not list is refused where it is written, `literal_refusal`.)
        (_, UnionForm::Arms(arms)) => {
            // [union-subtype-arms] A bare payload is no subtype of a named union: it enters an arm
            // by a conversion, which only [`converts_into`] allows.
            if enters_named_arm(a, b) && !ENTERS_ARMS.with(|c| c.get()) {
                return false;
            }
            arms.iter().any(|arm| is_subtype(a, arm))
                || crate::literal::open_arm(&arms.iter().collect::<Vec<_>>()).is_some_and(|p| is_subtype(a, p))
        }
        // [union-tag-type] A tag is its own type: it fits the same tag over a
        // payload that fits, and no other tag.
        (UnionForm::One(Ty::Tagged { tag: ta, payload: pa }), UnionForm::One(Ty::Tagged { tag: tb, payload: pb })) => ta == tb && payload_fits(pa, pb),
        // [union-unwrap] A tagged value drops every tag where a plain
        // payload is wanted (`Good (Bad 3)` is an `Int` argument). Never the
        // reverse: a plain value is no tagged one.
        (UnionForm::One(Ty::Tagged { payload, .. }), _) => is_subtype(payload, b),
        // [proj-type] `X <: X in _`: an owned value fits a projected position
        // (the borrow of an owned value is a borrow), never the reverse; in
        // storage only through an owner, which the checker asks for at the
        // store [proj-mixed]. The
        // value's own top-level `proj`, if any, is matched by the
        // qualified/qualified arm; here `a` has none.
        (_, UnionForm::One(Ty::Qualified { quals, .. }))
            if quals.iter().any(|q| is_proj_name(&q.name))
                && !a.quals().iter().any(|q| is_proj_name(&q.name)) =>
        {
            is_subtype(a, &b.clone().remove_quals(&proj_names()))
        }
        // [proj-type-var] A position over a bare type parameter is a
        // borrow of it until a call instantiates the parameter: `List<T in
        // xs>` read as a body's borrows and as a generic fn's result's
        // positions is one type.
        (UnionForm::One(Ty::Qualified { quals: qa, base: ba }), UnionForm::One(Ty::Qualified { quals: qb, base: bb }))
            if matches!(**ba, Ty::Var(_))
                && same_but_links(ba, bb)
                && qa.iter().any(|q| q.name == "proj")
                && !qa.iter().any(|q| q.name == "ref")
                && qb.iter().any(|q| q.name == "ref")
                && !qa.iter().chain(qb.iter()).any(|q| q.name == "Mut") =>
        {
            let renamed: Vec<Qual> = qb
                .iter()
                .map(|q| if q.name == "ref" { Qual { links: q.links.clone(), ..Qual::plain("proj", Vec::new()) } } else { q.clone() })
                .collect();
            is_subtype(a, &Ty::Qualified { quals: renamed, base: bb.clone() })
        }
        // [proj-handle] `T in c <: T in _`: a handle read where a borrow is
        // expected forgets which container it is a position in — reading
        // through it is reading a borrow.
        (UnionForm::One(Ty::Qualified { quals: qa, base: ba }), UnionForm::One(Ty::Qualified { quals: qb, .. }))
            if qa.iter().any(|q| q.name == "ref")
                && qb.iter().any(|q| q.name == "proj")
                && !qb.iter().any(|q| q.name == "ref") =>
        {
            let renamed: Vec<Qual> = qa
                .iter()
                .map(|q| if q.name == "ref" { Qual { links: q.links.clone(), ..Qual::plain("proj", Vec::new()) } } else { q.clone() })
                .collect();
            is_subtype(&Ty::Qualified { quals: renamed, base: ba.clone() }, b)
        }
        (
            UnionForm::One(Ty::Qualified { quals: qa, base: ba }),
            UnionForm::One(Ty::Qualified { quals: qb, base: bb }),
        ) => {
            // [proj-type] A writable projection is invariant: `Mut X in r
            // <: Mut Y in r` only when `X` is `Y`, since a write through
            // the supertype could store a value the place's own type forbids
            // (a provenance qualifier survives a write). A read-only target
            // is covariant, below. The links widen either way
            // ([`qual_present`]).
            let projects = |qs: &[Qual]| qs.iter().any(|q| is_proj_name(&q.name));
            // [union-variance] What may be written through is invariant in every type
            // argument below it.
            let _invariant = qb.iter().any(|q| q.name == "Mut").then(NoCovariance::enter);
            if projects(qa) && projects(qb) && qb.iter().any(|q| q.name == "Mut") {
                let mut drop = proj_names();
                drop.insert("Mut".to_string());
                let under = |qs: &[Qual], base: &Ty| Ty::Qualified { quals: qs.to_vec(), base: Box::new(base.clone()) }.remove_quals(&drop);
                if !compatible(&under(qa, ba), &under(qb, bb)) {
                    return false;
                }
            }
            // `Q (A | B)` against a value whose qualifier list *flattened*
            // [qual-group]: applying `Q` to an already-qualified value
            // (`valid(ok("x"))`) appends to one flat list, so
            // `Q (A | B)` and `Q A` are indistinguishable by shape.
            // Split the group's own qualifiers off the value's list and let
            // the remainder try the union — which is what the value really
            // is once `Q` is accounted for.
            (is_subtype(ba, bb) || nested_group_remainder(qa, qb, ba, bb).is_some())
                && qb
                    .iter()
                    .all(|q| q.name == "once" || q.effect || qual_present(qa, q))
                // [proj-type] A never-drop qualifier the value carries
                // (`proj`, `Linear`) must be expected too: `Good (proj
                // Str)` is not a `Good Str` — the borrow is inside.
                // `proj` on a Copy scalar is free [copy-scalar-free].
                && qa
                    .iter()
                    .filter(|q| !q.effect && q.drop_block().is_some() && q.name != "once")
                    .filter(|q| !(is_proj_name(&q.name) && is_copy_scalar(ba)))
                    .all(|q| qb.iter().any(|x| x.same_but_links(q)))
                // [fn-effects] An effect claim runs the *other* way, like
                // [fn-effects] on a fn type: every effect the supplied
                // producer performs must be one the position expects, and a
                // producer performing fewer fits a position expecting more.
                && qa
                    .iter()
                    .filter(|q| q.effect)
                    .all(|q| qb.iter().any(|x| x.same_but_links(q)))
        }
        // [fn-once] INVERTED subtyping, flagged for future review
        // (user decision 2026-09-02): `once` *restricts* (usable at
        // most once) instead of refining, so a plain value may be used
        // where a `once` one is expected — the opposite direction of
        // every other qualifier. Generalized 2026-09-07 from fn types to
        // any base: an un-driven value of a `canbe once` type fits where
        // a `once` one is wanted (the `Iter<T>` factory this was built
        // for went with the reduction to `next`), since promising to use
        // something at most once demands less than being able to use it
        // repeatedly. Never the reverse — `once` never drops [qual-retype].
        //
        // Deliberately unconditional on the base, unlike the *position*
        // rule: whether `once` may be **written** on a type needs the
        // declaration (`canbe once`), which lives in the checker's scope
        // and not here. An `once` on a base that never opted in has
        // already been reported, so accepting it in this direction costs
        // nothing and keeps one mistake to one diagnostic.
        // [fn-effects] The same shape, for the same reason: a producer that
        // performs *no* effects fits a position that expects some.
        (_, UnionForm::One(Ty::Qualified { quals, base }))
            if quals.iter().all(|q| q.name == "once" || q.effect)
                && quals.iter().any(|q| q.name == "once" || q.effect) =>
        {
            is_subtype(a, base)
        }
        // `Qual T <: T` — except the qualifiers that may never be dropped
        // ([qual-retype]'s single exclusion list: `once`, `Linear`,
        // `proj`). [copy-scalar-free] `proj` on a Copy scalar is the one
        // exception: a borrowed `Int` is the number itself on both
        // backends, so `Int in _ <: Int`.
        (UnionForm::One(Ty::Qualified { quals, base }), _) => {
            quals
                .iter()
                .all(|q| {
                    q.drop_block().is_none()
                        || (is_proj_name(&q.name) && is_copy_scalar(base))
                        // [fn-once] D6 (user decision 2026-09-12): on a
                        // *data* type, `once T <: T` — a plain-typed holder
                        // can consume at most once anyway (a move is a
                        // move), so the bound survives the drop. On a fn
                        // type it never drops: a plain fn value is callable
                        // repeatedly, which is exactly what `once` forbids.
                        || (q.name == "once" && !matches!(**base, Ty::Fn { .. }))
                })
                && is_subtype(base, b)
        }
        (UnionForm::One(Ty::Named { name: na, args: aa, roots: ra }), UnionForm::One(Ty::Named { name: nb, args: ab, roots: rb })) => {
            na == nb && named_args_fit_variant(na, aa, ab) && struct_roots_fit(ra, rb)
        }
        // [union-variance] An array is covariant by value and in read-only positions.
        (UnionForm::One(Ty::Array(x)), UnionForm::One(Ty::Array(y))) => compatible(x, y) || covariant_fits(x, y),
        // [union-variance] A tuple's element lifts or rebuilds nowhere: `(Int, Str)` is no
        // `(Number, Str)`, since the element would have to be wrapped.
        (UnionForm::One(Ty::Tuple(xs)), UnionForm::One(Ty::Tuple(ys))) => {
            xs.len() == ys.len() && xs.iter().zip(ys).all(|(x, y)| is_subtype(x, y) && repr_agrees(x, y) && no_rebuild(x, y))
        }
        (
            UnionForm::One(Ty::Fn {
                params: pa,
                ret: ra,
                contract: ca,
                effects: ea,
            }),
            UnionForm::One(Ty::Fn {
                params: pb,
                ret: rb,
                contract: cb,
                effects: eb,
            }),
        ) => {
            // [fn-type-roots] A result rooted in a parameter the expected
            // type gives a view of named places (`(Str in words) ->
            // Str in words`) is in those places: every call passes them.
            let ra = fn_result_as_expected(ra, rb, pb);
            let ra = &*ra;
            pa.len() == pb.len()
                && pa.iter().zip(pb).enumerate().all(|(i, (x, y))| (fn_param_fits(x, y) || (fn_param_reads_borrow(x, y) && fn_contract_keeps(ca.as_deref(), i)) || (fn_param_writes_place(x, y) && ca.as_deref().and_then(|l| l.get(i)).is_none_or(|e| e.kept))) && repr_agrees(x, y))
                && is_subtype(ra, rb)
                && repr_agrees(ra, rb)
                && result_roots_known(ra, rb)
                && contract_fits(ca.as_deref(), cb.as_deref(), pa.len())
                // [fn-effects] A fn value that performs *fewer* effects fits
                // where more are expected — the caller supplies what it
                // declared and the value simply does not use all of it. The
                // reverse would let a value perform an effect its call site
                // cannot provide. [effect-var] An open list fits any.
                && effects_fit(ea, eb)
        }
        _ => false,
    }
}

/// [union-tag-type] Whether a payload fits a payload of the same tag. A tag inside
/// the payload is part of its type here, never dropped: `Good (Good Int)` is
/// no `Good Int`, though it passes where an `Int` is wanted.
fn payload_fits(have: &Ty, want: &Ty) -> bool {
    match (have.union_form(), want.union_form()) {
        (UnionForm::Arms(arms), _) => arms.iter().all(|a| payload_fits(a, want)),
        (UnionForm::One(Ty::Tagged { .. }), UnionForm::Arms(arms)) => arms.iter().any(|a| payload_fits(have, a)),
        (UnionForm::One(Ty::Tagged { .. }), UnionForm::One(Ty::Tagged { .. } | Ty::Var(_) | Ty::Any | Ty::Unknown)) => is_subtype(have, want),
        (UnionForm::One(Ty::Tagged { .. }), _) => want.is_unknown(),
        _ => is_subtype(have, want),
    }
}

/// [cmp-carry] Whether two argument lists of the same nominal type fit.
///
/// Invariant, as generic arguments have always been — with one addition: a type
/// may **omit a keyed container's trailing identity arguments**, because an
/// unstated identity is an unconstrained one, exactly as an unwritten slot is.
/// So `SortedSet<Str>` and `SortedSet<Str>(cmp)` compare on their common prefix,
/// which is what lets `size(set: SortedSet<T>)` accept a set however it is
/// ordered while `f(s: SortedSet<Str>(by_age))` still demands that ordering.
/// Only identities may be dropped this way: a missing *type* argument is an
/// arity mistake and stays one.
fn named_args_fit(a: &[Ty], b: &[Ty]) -> bool {
    let common = a.len().min(b.len());
    let droppable = |t: &Ty| matches!(t, Ty::FnName(_) | Ty::Unknown);
    if !a[common..].iter().all(droppable) || !b[common..].iter().all(droppable) {
        return false;
    }
    a[..common]
        .iter()
        .zip(&b[..common])
        .all(|(x, y)| compatible(x, y) || claims_drop(x, y) || (compatible_but_links(x, y) && aligned(x, y) && links_same(x, y)))
}

/// [union-variance] How a type's use of one of its type parameters lets a subset of a
/// union change into a wider subset of the same ceiling: `Co` where the type
/// only reads the parameter, `Contra` where it only takes one (a function's
/// parameter), `Inv` where it may write one or the use is not known. The
/// default is `Inv`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variance {
    Co,
    Contra,
    Inv,
}

thread_local! {
    /// [union-variance] The variances `crate::variance::derive` found for the structs of
    /// the program being checked, by type key.
    static DERIVED_VARIANCES: std::cell::RefCell<std::collections::HashMap<String, Vec<Variance>>> = std::cell::RefCell::new(std::collections::HashMap::new());
    /// How many enclosing positions may be written through: no type argument is
    /// covariant while it is above zero.
    static NO_COVARIANCE: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// [union-variance] Replaces the derived variances, once per checked program.
pub fn install_derived_variances(table: std::collections::HashMap<String, Vec<Variance>>) {
    DERIVED_VARIANCES.with(|t| *t.borrow_mut() = table);
}

/// [union-variance] A region in which a type argument is invariant: the type under a
/// `Mut`.
struct NoCovariance;

impl NoCovariance {
    fn enter() -> NoCovariance {
        NO_COVARIANCE.with(|c| c.set(c.get() + 1));
        NoCovariance
    }
}

impl Drop for NoCovariance {
    fn drop(&mut self) {
        NO_COVARIANCE.with(|c| c.set(c.get() - 1));
    }
}

fn covariance_off() -> bool {
    NO_COVARIANCE.with(|c| c.get() > 0)
}

/// [union-variance] The variance of each type parameter of the named type, and how many
/// of its arguments are type parameters (the rest are identities): the allow-list
/// of std types the compiler cannot read ([`salvo_syntax::known::COVARIANT`]),
/// else what [`crate::variance`] derived, else none (every parameter invariant).
fn type_variances(name: &str) -> Option<Vec<Variance>> {
    if let Some(c) = salvo_syntax::known::COVARIANT.iter().find(|c| c.name == name) {
        return Some((0..c.arity).map(|i| if c.covariant.contains(&i) { Variance::Co } else { Variance::Inv }).collect());
    }
    DERIVED_VARIANCES.with(|t| t.borrow().get(name).cloned())
}

/// [union-variance] [`named_args_fit`], or else the arguments that differ each by their
/// parameter's variance (`List<Int | Long>` is a `List<Number>`, read-only). A
/// type that states an identity of its own (`Set<A | B>(my_hash)`) keeps its
/// element invariant: a subset hashes and compares as its ceiling.
fn named_args_fit_variant(name: &str, a: &[Ty], b: &[Ty]) -> bool {
    if named_args_fit(a, b) {
        return true;
    }
    if covariance_off() {
        return false;
    }
    let Some(variances) = type_variances(name) else { return false };
    if a.len() != variances.len() || b.len() != variances.len() {
        return false;
    }
    a.iter().zip(b).zip(&variances).all(|((x, y), v)| {
        compatible(x, y)
            || claims_drop(x, y)
            || match v {
                Variance::Co => covariant_fits(x, y),
                Variance::Contra => covariant_fits(y, x),
                Variance::Inv => false,
            }
    })
}

/// [union-variance] Whether a value of `x` may be used as a `y` where nothing writes
/// through it: a subtype that is the same run-time value ([`no_rebuild`]) and no
/// `Mut` anywhere in either (a position that may be written is invariant).
pub fn covariant_fits(x: &Ty, y: &Ty) -> bool {
    !covariance_off() && !mentions_mut(x) && !mentions_mut(y) && widening_only(x, y) && is_subtype(x, y) && no_rebuild(x, y)
}

/// [union-variance] Whether `x` and `y` differ only where a subset is a narrower subset of
/// `y`'s ceiling (and, below a covariant parameter, in the same way): a
/// covariant position changes the union an element is, never its claims or
/// its type.
fn widening_only(x: &Ty, y: &Ty) -> bool {
    if same_but_links(x, y) {
        return true;
    }
    if x.is_lit_set() || y.is_lit_set() {
        return widening_only(&lit_view(x), &lit_view(y));
    }
    match (x, y) {
        (Ty::Subset { .. }, Ty::Subset { .. }) => true,
        (Ty::Qualified { quals: qa, base: ba }, Ty::Qualified { quals: qb, base: bb }) => qa.len() == qb.len() && qa.iter().zip(qb).all(|(p, q)| p.same_but_links(q)) && widening_only(ba, bb),
        (Ty::Named { name: na, args: aa, .. }, Ty::Named { name: nb, args: ab, .. }) => {
            na == nb && aa.len() == ab.len() && aa.iter().zip(ab).all(|(p, q)| p == q || widening_only(p, q))
        }
        (Ty::Tuple(xs), Ty::Tuple(ys)) => xs.len() == ys.len() && xs.iter().zip(ys).all(|(p, q)| widening_only(p, q)),
        (Ty::Array(p), Ty::Array(q)) => widening_only(p, q),
        _ => false,
    }
}

/// [union-variance] Whether the type has a `Mut` claim anywhere inside it, a union's
/// declared `Mut` arms included.
fn mentions_mut(t: &Ty) -> bool {
    match t.walk_form() {
        UnionForm::One(Ty::Qualified { quals, base }) => quals.iter().any(|q| q.name == "Mut") || mentions_mut(base),
        UnionForm::One(Ty::Named { args, .. }) | UnionForm::Arms(args) | UnionForm::One(Ty::Tuple(args)) => args.iter().any(mentions_mut),
        UnionForm::One(Ty::Tagged { payload, .. }) => mentions_mut(payload),
        UnionForm::One(Ty::Array(e)) => mentions_mut(e),
        UnionForm::One(Ty::Fn { params, ret, .. }) => params.iter().any(mentions_mut) || mentions_mut(ret),
        _ => false,
    }
}

/// [union-variance] Whether `y` is the very run-time value of a subtype `x`, so that using
/// one as the other rebuilds nothing. A value that lifts into a union (`Int`
/// as a `Number`), a one-arm subset (its payload at run time) as the union
/// holding it, a subset as a legacy union or of another ceiling, and legacy
/// unions of different arms are each another value: a position no conversion
/// reaches (a type argument, a tuple's element, a function type's parameter or
/// result) refuses them. Within one ceiling a subset of two or more arms is
/// the ceiling's own run-time union and changes for free.
pub fn no_rebuild(x: &Ty, y: &Ty) -> bool {
    if same_but_links(x, y) {
        return true;
    }
    fn all(xs: &[Ty], ys: &[Ty]) -> bool {
        xs.len() == ys.len() && xs.iter().zip(ys).all(|(x, y)| no_rebuild(x, y))
    }
    // [option-arms] An `Option` is the flat optional it erases to.
    if x.strip_quals().is_bare_option() || y.strip_quals().is_bare_option() {
        return no_rebuild(&x.strip_quals().view_ty(), &y.strip_quals().view_ty());
    }
    if x.strip_quals().is_lit_set() || y.strip_quals().is_lit_set() {
        return no_rebuild(&lit_view(x.strip_quals()), &lit_view(y.strip_quals()));
    }
    match (x.strip_quals(), y.strip_quals()) {
        (Ty::Unknown | Ty::Never, _) | (_, Ty::Unknown | Ty::Never) => true,
        (Ty::Subset { ceiling: ca, arms: held, .. }, Ty::Subset { ceiling: cb, .. }) => ca.plain() == cb.plain() && held.len() > 1,
        (Ty::Subset { .. } | Ty::Free { .. }, _) | (_, Ty::Subset { .. } | Ty::Free { .. }) => false,
        (Ty::Named { name: na, args: aa, .. }, Ty::Named { name: nb, args: ab, .. }) => {
            if na != nb || aa.len() != ab.len() {
                return false;
            }
            let variances = type_variances(na);
            aa.iter().zip(ab).enumerate().all(|(i, (p, q))| {
                p == q
                    || match variances.as_ref().and_then(|v| v.get(i)) {
                        Some(Variance::Co) => no_rebuild(p, q),
                        Some(Variance::Contra) => no_rebuild(q, p),
                        _ => true,
                    }
            })
        }
        (Ty::Tuple(xs), Ty::Tuple(ys)) => all(xs, ys),
        (Ty::Array(p), Ty::Array(q)) => no_rebuild(p, q),
        (Ty::Tagged { payload: p, .. }, Ty::Tagged { payload: q, .. }) => no_rebuild(p, q),
        (Ty::Fn { params: pa, ret: ra, .. }, Ty::Fn { params: pb, ret: rb, .. }) => {
            pa.len() == pb.len() && pa.iter().zip(pb).all(|(p, q)| no_rebuild(p, q) || no_rebuild(q, p)) && no_rebuild(ra, rb)
        }
        _ => true,
    }
}

/// [proj-open] Whether two types line up position by position, links aside
/// (`==`, union arms and qualifiers in their order), a type not yet
/// inferred lining up with any: what [`links_same`] needs to compare each
/// position with its counterpart.
pub fn aligned(a: &Ty, b: &Ty) -> bool {
    fn all(x: &[Ty], y: &[Ty]) -> bool {
        x.len() == y.len() && x.iter().zip(y).all(|(p, q)| aligned(p, q))
    }
    match (a.walk_form(), b.walk_form()) {
        (UnionForm::One(Ty::Unknown), _) | (_, UnionForm::One(Ty::Unknown)) => true,
        (UnionForm::One(Ty::Qualified { quals: qa, base: ba }), UnionForm::One(Ty::Qualified { quals: qb, base: bb })) => {
            qa.len() == qb.len() && qa.iter().zip(qb).all(|(x, y)| x.name == y.name && x.effect == y.effect && all(&x.args, &y.args)) && aligned(ba, bb)
        }
        (UnionForm::One(Ty::Named { name: na, args: aa, .. }), UnionForm::One(Ty::Named { name: nb, args: ab, .. })) => na == nb && all(aa, ab),
        (UnionForm::Arms(xa), UnionForm::Arms(xb)) | (UnionForm::One(Ty::Tuple(xa)), UnionForm::One(Ty::Tuple(xb))) => all(xa, xb),
        (UnionForm::One(Ty::Array(x)), UnionForm::One(Ty::Array(y))) => aligned(x, y),
        (UnionForm::One(Ty::Tagged { tag: ta, payload: x }), UnionForm::One(Ty::Tagged { tag: tb, payload: y })) => ta == tb && aligned(x, y),
        (UnionForm::One(Ty::Fn { params: pa, ret: ra, .. }), UnionForm::One(Ty::Fn { params: pb, ret: rb, .. })) => all(pa, pb) && aligned(ra, rb),
        _ => a == b,
    }
}

/// [proj-open] Two types' links alike both ways, position by position (an
/// invariant position): a projection's chain, or a struct's roots, that one
/// side leaves unsaid takes the other's there (an open type, `Bag { ws:
/// List(window(q, 0)) }` checked against `List<Window<T>>` before the
/// literal's root is known); every position both sides root is compared
/// both ways. A fn type compares as [`links_fit`] does, both ways.
pub fn links_same(a: &Ty, b: &Ty) -> bool {
    if links_blind() {
        return true;
    }
    fn chains(x: &[Ty], y: &[Ty]) -> bool {
        x.is_empty() || y.is_empty() || (chain_fits(x, y) && chain_fits(y, x))
    }
    fn roots(x: &[Ty], y: &[Ty]) -> bool {
        x.is_empty() || y.is_empty() || (struct_roots_fit(x, y) && struct_roots_fit(y, x))
    }
    fn all(x: &[Ty], y: &[Ty]) -> bool {
        x.len() == y.len() && x.iter().zip(y).all(|(p, q)| links_same(p, q))
    }
    match (a.walk_form(), b.walk_form()) {
        (UnionForm::One(Ty::Qualified { quals: qa, base: ba }), UnionForm::One(Ty::Qualified { quals: qb, base: bb })) => {
            qa.len() == qb.len() && qa.iter().zip(qb).all(|(x, y)| (!is_proj_name(&x.name) || chains(&x.links, &y.links)) && all(&x.args, &y.args)) && links_same(ba, bb)
        }
        (UnionForm::One(Ty::Named { roots: ra, args: aa, .. }), UnionForm::One(Ty::Named { roots: rb, args: ab, .. })) => roots(ra, rb) && all(aa, ab),
        (UnionForm::Arms(xa), UnionForm::Arms(xb)) | (UnionForm::One(Ty::Tuple(xa)), UnionForm::One(Ty::Tuple(xb))) => all(xa, xb),
        (UnionForm::One(Ty::Array(x)), UnionForm::One(Ty::Array(y))) => links_same(x, y),
        (UnionForm::One(Ty::Tagged { payload: x, .. }), UnionForm::One(Ty::Tagged { payload: y, .. })) => links_same(x, y),
        (UnionForm::One(Ty::Fn { .. }), UnionForm::One(Ty::Fn { .. })) => links_fit(a, b) && links_fit(b, a),
        _ => true,
    }
}

/// [effect-claim] A handle with more claims fits where one with fewer is
/// wanted inside a type argument too (`List<eff[Ordered R]>` for
/// `List<eff[R]>`): the claims are the one qualifier of an `Eff`, erased,
/// and only ever dropped this way, never added.
fn claims_drop(x: &Ty, y: &Ty) -> bool {
    let addr = |t: &Ty| matches!(t.strip_quals(), Ty::Named { name, args, .. } if name == "Eff" && args.len() == 1);
    addr(x) && addr(y) && x.strip_quals() == y.strip_quals() && is_subtype(x, y)
}

/// Whether a value carrying `have` satisfies an expected qualifier `want`.
///
/// Arguments are compared only when the *expectation* writes them: a
/// qualifier's generic arguments are rarely written (`Ok Str` implies
/// `Ok<Str>`), and [cmp-carry] makes that load-bearing — a bare `Heap`
/// parameter accepts a `Heap(cmp@Person)` value, which is how a body that
/// never needs the identity stays free of it, while a `Heap(f)` parameter
/// demands exactly `f`.
fn qual_present(have: &[Qual], want: &Qual) -> bool {
    have.iter().any(|q| {
        q.name == want.name
            && q.effect == want.effect
            // [proj-type] A projection's links widen (`X in a <: X in (a
            // | b)`), design §3.9.
            && (!is_proj_name(&want.name) || chain_fits(&q.links, &want.links))
            && (want.args.is_empty()
                || (q.args.len() == want.args.len()
                    && q.args
                        .iter()
                        .zip(&want.args)
                        .all(|(x, w)| compatible(x, w))))
    })
}

/// [qual-group] The *inner* arm a flattened nested group fits, if any.
///
/// `Ty::Qualified` holds a flat, sorted qualifier list and its base is never
/// itself `Qualified`, so applying a qualifier to an already-qualified value
/// appends: `valid(ok("x"))` is `Qualified { quals: [Valid, Ok], base:
/// Str }`, which is shape-identical to "two qualifiers on a `Str`" and not
/// `Valid` applied to `Ok Str`. When the *expected* type is a qualified
/// union group `Q (A | B)`, this reads the value the other way round: take
/// the group's qualifiers off the value's list and ask whether what is left
/// fits one arm of the union. Exactly one arm must fit — an ambiguity is not
/// resolvable from a flat list, so it is left to the caller to report.
///
/// Returns the matching arm's index. The value is physically a bare `A` at
/// that point, so the caller must wrap it into the inner union before the
/// outer one; `nested_group_arm` is the entry point emitters' coercions go
/// through.
fn nested_group_remainder(qa: &[Qual], qb: &[Qual], ba: &Ty, bb: &Ty) -> Option<usize> {
    if !bb.is_wrapper_union() || ba.is_union_like() {
        // A wrapper union is the case that has a physical inner arm to wrap
        // into. Restricting to it keeps this rule and the coercion
        // `nested_group_arm` records in exact agreement — a shape the
        // emitters could not wrap is an error rather than wrong output
        // [backend-never-wrong].
        return None;
    }
    // Match by *name*: a qualifier's generic arguments are rarely written
    // (`Ok Str` implies `Ok<Str>`), so the group's `Q` and the value's `Q`
    // need not carry identical args to be the same claim.
    let rest: Vec<Qual> = qa
        .iter()
        .filter(|q| !qb.iter().any(|g| g.name == q.name))
        .cloned()
        .collect();
    if rest.len() == qa.len() {
        // None of the group's qualifiers is on the value — nothing was
        // flattened, so this is not the nested reading.
        return None;
    }
    let remainder = ba.clone().qualify(rest);
    let arms = bb.value_arms();
    let mut found = None;
    for (i, arm) in arms.iter().enumerate() {
        if is_subtype(&remainder, arm) {
            if found.is_some() {
                return None;
            }
            found = Some(i);
        }
    }
    found
}

/// [qual-group] The inner union and arm index a value must be wrapped into
/// before it is wrapped into a qualified group arm `Q (A | B)`, when the
/// value's qualifier list flattened (`valid(ok("x"))` for an expected
/// `Valid (Ok Str | Err Str)`). `None` when no inner wrap is needed —
/// including when the value is already typed as the inner union or as the
/// group itself.
pub fn nested_group_arm(value: &Ty, group: &Ty) -> Option<(Ty, usize)> {
    let Ty::Qualified { quals: qb, base: bb } = group else {
        return None;
    };
    if !bb.is_wrapper_union() {
        return None;
    }
    let Ty::Qualified { quals: qa, base: ba } = value else {
        return None;
    };
    let arm = nested_group_remainder(qa, qb, ba, bb)?;
    Some(((**bb).clone(), arm))
}

/// Whether a fn value with contract `a` may be used where contract `b`
/// is expected [fn-contract]. INVERTED direction like `once` [fn-once]:
/// a fn that *keeps* its argument fits where a *consuming* one is
/// expected (the caller merely over-estimates the damage), never the
/// reverse. `None` = keeps everything.
pub fn contract_fits(
    a: Option<&[FnParamContract]>,
    b: Option<&[FnParamContract]>,
    arity: usize,
) -> bool {
    let keeps_all = |c: Option<&[FnParamContract]>, i: usize| -> (bool, bool) {
        // (kept, mutable) per position; default keeps, not mutable-add.
        match c {
            None => (true, false),
            Some(list) => list
                .get(i)
                .map(|e| (e.kept, e.mutable))
                .unwrap_or((true, false)),
        }
    };
    (0..arity).all(|i| {
        let (a_kept, _a_mut) = keeps_all(a, i);
        let (b_kept, b_mut) = keeps_all(b, i);
        // Expected kept => supplied must keep. Expected consuming =>
        // anything fits. Expected mutable grants permission; a supplied
        // fn that mutates needs the expectation to grant it.
        let (_, a_mut) = keeps_all(a, i);
        (!b_kept || a_kept) && (!a_mut || b_mut || !b_kept)
    })
}

/// [qual-retype]. The single exclusion list: `is_subtype`'s `Qual T <: T`
/// rule and the re-typing both read it, so the two cannot drift as
/// intrinsic qualifiers are added (user decision 2026-09-05).
///
/// Everything else is droppable: dropping a *claim* only loses knowledge
/// (`NonEmpty`, `Ok`, provenance), and dropping a *permission* only loses
/// permission (`Mut`, and `Cell` when it arrives).
pub fn qual_drop_block(name: &str) -> Option<&'static str> {
    match name {
        // [fn-once] A once-callable fn is not a many-callable fn.
        "once" => Some(
            "`once` restricts rather than refines: dropping it would make a \
             once-callable value callable again",
        ),
        // [linear-obligation] Declared on the type, never written at a use
        // site, so there is nothing to remove — and removing it would drop
        // a use obligation.
        "Linear" | "linear" => Some(
            "linearity is declared on the type, not applied at a use site, \
             and it carries a use obligation that cannot be dropped",
        ),
        // [proj-readonly-return] [proj-handle] The value is borrowed from
        // somewhere else — `proj` a read-only view, `ref` a handle into a
        // named container. Either way, dropping it would claim ownership
        // the value does not have.
        "proj" => Some(
            "`proj` marks a value derived from another: dropping it would \
             claim ownership the value does not have",
        ),
        "ref" => Some(
            "`ref` marks a handle into a container: dropping it would \
             claim ownership the handle does not have",
        ),
        _ => None,
    }
}

/// Invariant compatibility (used for generic arguments).
/// [copy-scalar-free] A bare native scalar, whose copy is free and whose
/// projection is therefore the value itself.
pub fn is_copy_scalar(ty: &Ty) -> bool {
    matches!(ty, Ty::Named { name, args, .. } if args.is_empty() && salvo_syntax::is_copy_scalar_name(name))
}

/// [copy-scalar-free] Whether a **value** of this type moves for free: a Copy
/// scalar under any qualifiers (`InRange(1, 10) Int`, `Int in _`). The
/// question a consuming position asks of its argument — of the argument's
/// own type, not the parameter's, so a generic `T` bound to `Int` is free
/// too.
pub fn moves_for_free(ty: &Ty) -> bool {
    let shape = ty.shape();
    // [option-arms] `Option`'s `Some` of a Copy scalar is that scalar at run time.
    if matches!(shape, Ty::Subset { .. }) && shape.is_option_some() {
        return shape.option_payload().is_some_and(moves_for_free);
    }
    is_copy_scalar(shape)
}

pub fn compatible(a: &Ty, b: &Ty) -> bool {
    across_recursive_unions("compatible", a, b, false, || compatible_inner(a, b))
}

fn compatible_inner(a: &Ty, b: &Ty) -> bool {
    // [effect-var] Two effect rows (a struct's effect argument) are one when
    // they hold the same effects, in whatever order they were found.
    if let (Some(x), Some(y)) = (a.as_effect_row(), b.as_effect_row()) {
        return x.len() == y.len() && x.iter().all(|e| y.contains(e));
    }
    is_subtype(a, b) && is_subtype(b, a) && repr_agrees(a, b)
}

/// [union-ceiling] Whether two types that fit each other are one value at run time
/// wherever a set of a named union meets a union: a set is positioned in its
/// ceiling's runtime union, so `A | B` as a subset of `A | B | C` and the
/// structural `A | B` are two representations. A position no conversion reaches
/// (a type argument, a fn type's parameter or result, a tuple's element) needs
/// them to agree; the top of a value is converted ([`crate::check`]'s re-wraps).
pub fn repr_agrees(a: &Ty, b: &Ty) -> bool {
    fn all(xs: &[Ty], ys: &[Ty]) -> bool {
        xs.len() != ys.len() || xs.iter().zip(ys).all(|(x, y)| repr_agrees(x, y))
    }
    // [union-recursive] One type is one representation; a recursive union's view
    // unfolds a level per step, so comparing it with itself would not end.
    if same_but_links(a, b) {
        return true;
    }
    // [union-unwrap] A one-arm subset is its payload at run time, but only at the top of a
    // value: inside a type argument, a tuple or a function type it is another
    // type (decision 5: no container of one-arm subsets is a container of their payloads).
    let one_arm = |t: &Ty| matches!(t.strip_quals(), Ty::Subset { arms, .. } if arms.len() == 1);
    let open = |t: &Ty| matches!(t.strip_quals(), Ty::Unknown | Ty::Never | Ty::Var(_));
    if ((one_arm(a) && !b.strip_quals().is_set()) || (one_arm(b) && !a.strip_quals().is_set())) && !open(a) && !open(b) {
        return false;
    }
    // [option-arms] Two `Option`s are one value at run time when their payloads are.
    if let (Some(pa), Some(pb)) = (a.option_payload(), b.option_payload()) {
        return repr_agrees(pa, pb);
    }
    if (a.is_set() || b.is_set()) && a.is_union_like() && b.is_union_like() {
        let key = |t: &Ty| -> Vec<Ty> { t.runtime_view().value_arms().into_iter().map(|a| a.strip_quals().clone()).collect() };
        if key(a) != key(b) {
            return false;
        }
    }
    match (a.union_form(), b.union_form()) {
        (UnionForm::One(Ty::Named { args: xa, .. }), UnionForm::One(Ty::Named { args: xb, .. })) => all(xa, xb),
        (UnionForm::Arms(xa), UnionForm::Arms(xb)) | (UnionForm::One(Ty::Tuple(xa)), UnionForm::One(Ty::Tuple(xb))) => all(xa, xb),
        (UnionForm::One(Ty::Array(x)), UnionForm::One(Ty::Array(y))) => repr_agrees(x, y),
        (UnionForm::One(Ty::Qualified { base: x, .. }), _) => repr_agrees(x, b),
        (_, UnionForm::One(Ty::Qualified { base: y, .. })) => repr_agrees(a, y),
        (UnionForm::One(Ty::Tagged { payload: x, .. }), UnionForm::One(Ty::Tagged { payload: y, .. })) => repr_agrees(x, y),
        (UnionForm::One(Ty::Fn { params: pa, ret: ra, .. }), UnionForm::One(Ty::Fn { params: pb, ret: rb, .. })) => all(pa, pb) && repr_agrees(ra, rb),
        _ => true,
    }
}

/// [fn-erased-variance] Whether a fn **value** whose parameter is `have` fits
/// a fn type whose parameter is `want` (user decision 2026-10-14, ROADMAP 0x
/// option (b)). Invariant — a backend renders a parameter's convention from
/// its declared type, so two conventions are two target types — **except in
/// erased qualifiers** [qual-erasure]: where the two differ only by
/// qualifiers no backend renders, a value whose parameter is the *less*
/// qualified type fits (`(List<Int>) -> Str` where `(NonEmpty List<Int>) ->
/// Str` is wanted), since both spell the same target type and the value
/// simply assumes less of its argument. No adapter is needed.
///
/// What counts as erased is [`is_erased_qual`]; the relaxation is at the
/// parameter's top level, on a non-union base: inside type arguments
/// variance is a separate question (ROADMAP §7), and a union's qualifiers can
/// be the wrapper tags its runtime arms are told apart by [type-union-arm-identity].
///
/// [fn-type-roots] Links are contravariant here: a value whose parameter
/// takes any root (`(w: Str in _) -> …`, a slot taken out) or more roots
/// fits where the type passes fewer (`(Str in words) -> …`), the types
/// otherwise as above.
///
/// [proj-open] A parameter the expected type leaves rootless is a callback
/// position whose roots the call binds after choosing its callee (a slot
/// or a source the scoring does not bind as the lead did): the value's
/// parameter, typed by the lead that knew them, stands there, every
/// position both name roots compared ([`links_same`]) (transitional;
/// ROADMAP §0ce).
pub fn fn_param_fits(have: &Ty, want: &Ty) -> bool {
    compatible(have, want)
        // [union-variance] A function type's parameter is contravariant: a value taking the
        // wider subset of a ceiling serves where a narrower one is passed.
        || covariant_fits(want, have)
        || (is_subtype(want, have) && compatible(&strip_erased_quals(want), &strip_erased_quals(have)))
        || (is_subtype(want, have) && compatible_but_links(want, have))
        || (has_rootless_proj(want) && compatible_but_links(want, have) && aligned(want, have) && links_same(want, have))
}

/// [proj-type] [`compatible`] with every link comparison agreeing, as
/// [`is_subtype_but_links`] is [`is_subtype`].
pub fn compatible_but_links(a: &Ty, b: &Ty) -> bool {
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            LINKS_BLIND.with(|c| c.set(self.0));
        }
    }
    let _restore = Restore(LINKS_BLIND.with(|c| c.replace(true)));
    compatible(a, b)
}

/// [fn-callback-as-is] Whether a fn value's owned `Mut` parameter `have`
/// takes the writable place `want` (`(p: Mut Player)` where the fn type
/// passes a `Mut Player in squad` position): the value writes the place, as
/// a writing lambda given the position does. The value must also keep the
/// parameter (a consuming one would move out of the container).
pub fn fn_param_writes_place(have: &Ty, want: &Ty) -> bool {
    let mutable = |t: &Ty| t.claims().iter().any(|q| q.name == "Mut");
    want.is_ref() && want.own_roots().len() <= 1 && mutable(want) && mutable(have) && !have.is_proj() && is_subtype(&want.clone().remove_quals(&proj_names()), have)
}

/// [fn-kept-borrow] Whether a fn **value** whose parameter is the owned
/// `have` may read the borrow `want` (user decision 2026-10-14, ROADMAP §7
/// option (b)): `want` is `X in _` at its top level, on a non-union base, and
/// `have` is the same `X` but for the `proj` (and, as [fn-erased-variance]
/// allows, fewer erased qualifiers), with no qualifier on either a backend
/// renders — no `Mut`, `ref`, `once`, `linear` or effect claim. Only half the
/// rule: the value must also **keep** the parameter and not mutate it
/// ([`fn_contract_keeps`]), since a consuming parameter would move out of a
/// borrow. A backend adapts the convention where a borrow is passed
/// differently from the owned value.
pub fn fn_param_reads_borrow(have: &Ty, want: &Ty) -> bool {
    let Ty::Qualified { quals, base } = want else { return false };
    if (**base).is_union_like() || !quals.iter().any(|q| is_proj_name(&q.name)) {
        return false;
    }
    if have.is_proj() || have.strip_quals().is_union_like() {
        return false;
    }
    let owned = read_of_borrow(want);
    let plain = |t: &Ty| strip_erased_quals(t).claims().is_empty();
    plain(have) && plain(&owned) && fn_param_fits(have, &owned)
}

/// [fn-kept-borrow] [platform-proj] The value a fn value's owned parameter
/// reads through the borrow `want`: `want` without its `proj`, and, for a
/// place (a writable projection held as a position, `ref`), without the
/// `Mut` beside it, since a plain parameter is a read-only look at a place
/// (`cmp(a: Rank, b: Rank)` fills `?cmp: (Mut Rank in _, Mut Rank in _) ->
/// Int` over places; the backend resolves each place for it). A `Mut`
/// borrow stays invariant [fn-erased-variance].
pub fn read_of_borrow(want: &Ty) -> Ty {
    let mut names = proj_names();
    if want.is_ref() {
        names.insert("Mut".to_string());
    }
    want.clone().remove_quals(&names)
}

/// [fn-kept-borrow] Whether a fn value with contract `c` keeps its parameter
/// `i` without mutating it (an absent contract, or entry, keeps
/// [deduce-default]).
pub fn fn_contract_keeps(c: Option<&[FnParamContract]>, i: usize) -> bool {
    c.and_then(|l| l.get(i)).is_none_or(|e| e.kept && !e.mutable)
}

/// [fn-erased-variance] [qual-erasure] A qualifier no backend renders: every
/// declared qualifier — a claim (`NonEmpty`, `Sorted(cmp)`, `Idx(c)`) or a
/// provenance qualifier (`Ok`, `Other`) — and none of the compiler's own,
/// which choose a representation or a convention: `Mut`, `proj` and `ref`
/// (borrows), `once`, `linear`, and an effect claim.
pub fn is_erased_qual(q: &Qual) -> bool {
    !q.effect && !matches!(q.name.as_str(), "Mut" | "proj" | "ref" | "once" | "linear" | "Linear")
}

/// [fn-erased-variance] `t` without its top-level erased qualifiers, on a
/// non-union base; anything else as it is.
pub fn strip_erased_quals(t: &Ty) -> Ty {
    match t {
        // [tag-claims] The erased claims are the payload's; the tag stays.
        Ty::Tagged { tag, payload } => Ty::tagged(tag.clone(), strip_erased_quals(payload)),
        Ty::Qualified { quals, base } if !(**base).is_union_like() => {
            let kept: Vec<Qual> = quals.iter().filter(|q| !is_erased_qual(q)).cloned().collect();
            if kept.is_empty() {
                (**base).clone()
            } else {
                Ty::Qualified { quals: kept, base: base.clone() }
            }
        }
        other @ (Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. }) => other.clone(),
        other => other.clone(),
    }
}

/// [fn-overload-rank] How two parameter *patterns* (the un-substituted
/// declared parameter types of two overload candidates) compare in
/// **specificity**: `Greater` means `a` is more specific — it says more
/// about the value it accepts.
///
/// The whole ladder, and no more (user decisions 2026-09-06/07):
///
/// 1. **A type variable knows nothing**, so it is the least specific thing
///    a parameter can say — structurally, so `List<Int>` beats `List<T>`.
/// 2. **Broader accepts less specifically**: a union's arms compare as
///    *sets*, so `Int` (one arm) beats `Int | Str` beats `Int | Str | Bool`,
///    and `Int` beats `Int?`. `Any` is the broadest type there is, so it is
///    always the least specific.
/// 3. **A qualifier says more**: qualifier *sets* compare by inclusion, so
///    `Mut NonEmpty List<T>` beats `Mut List<T>` beats `List<T>`. The
///    *kind* of qualifier deliberately does not matter — ranking `Mut`
///    against `NonEmpty` would ask the caller to know more than what is in
///    front of them — so `Mut List<T>` and `NonEmpty List<T>` are
///    unrankable.
///
/// `None` is "these two cannot be ranked", which is what makes this a
/// partial order: an un-rankable best set is an *error* naming the remedies
/// rather than a coin flip [fn-overload-ambiguous]. Two criteria pulling in
/// opposite directions is unrankable too (a more specific base with a
/// smaller qualifier set), for the same reason.
pub fn spec_cmp(a: &Ty, b: &Ty) -> Option<std::cmp::Ordering> {
    across_recursive_unions("spec_cmp", a, b, None, || spec_cmp_inner(a, b))
}

fn spec_cmp_inner(a: &Ty, b: &Ty) -> Option<std::cmp::Ordering> {
    use std::cmp::Ordering::*;
    if a == b {
        return Some(Equal);
    }
    // [union-generic] A one-arm subset (the arm itself) outranks its payload: a function taking
    // `Result.Ok Int` is more specific than one taking `Int`.
    if a.is_one_arm_subset() && !b.is_set() && a.view_ty().untag() == b {
        return Some(Greater);
    }
    if b.is_one_arm_subset() && !a.is_set() && b.view_ty().untag() == a {
        return Some(Less);
    }
    // [proj-type-var] A rooted variable (`It(?i)`) ranks as its variable.
    let var = |t: &Ty| matches!(t, Ty::Var(_) | Ty::RootedVar { .. });
    match (a.union_form(), b.union_form()) {
        // 1. A type variable knows nothing; anything else knows something.
        _ if var(a) && var(b) => Some(Equal),
        _ if var(a) => Some(Less),
        _ if var(b) => Some(Greater),
        // 2. `Any` accepts everything, so nothing is broader.
        (UnionForm::One(Ty::Any), UnionForm::One(Ty::Any)) => Some(Equal),
        (UnionForm::One(Ty::Any), _) => Some(Less),
        (_, UnionForm::One(Ty::Any)) => Some(Greater),
        // 3. Qualifier sets by inclusion, together with the bases. The
        // *larger* qualifier set says more, so the sets go in swapped:
        // `set_cmp` ranks the smaller set higher. Except `proj`, which
        // inverts [proj-type]: `X <: X in _`, so a `proj` position accepts
        // owned values *too* — it accepts more, so it says less, the way a
        // union says less than one of its arms. It is compared as its own
        // dimension, so `Mut Str in _` vs `Str` (more qualifiers, less
        // ownership) is unrankable rather than a guess.
        (UnionForm::One(Ty::Qualified { .. }), _) | (_, UnionForm::One(Ty::Qualified { .. })) => {
            // [fn-overload-rank] Rule 1 first: a type variable says least
            // whatever its qualifiers, so `Set<T>` beats `Mut It` for a `Mut
            // Set<Str>` (user decision 2026-10-04) — a qualifier on a type
            // variable is a permission it asks for, not knowledge of the type.
            match (var(a.strip_quals()), var(b.strip_quals())) {
                (true, false) => return Some(Less),
                (false, true) => return Some(Greater),
                _ => {}
            }
            let (mut qa, mut qb) = (qual_names(a), qual_names(b));
            let pa = qa.iter().position(|q| is_proj_name(q)).map(|i| qa.remove(i)).is_some();
            let pb = qb.iter().position(|q| is_proj_name(q)).map(|i| qb.remove(i)).is_some();
            let proj_dim = match (pa, pb) {
                (false, true) => Greater,
                (true, false) => Less,
                _ => Equal,
            };
            combine(
                [
                    Some(proj_dim),
                    set_cmp(&qb, &qa),
                    spec_cmp(a.strip_quals(), b.strip_quals()),
                ]
                .into_iter(),
            )
        }
        // 4. Unions by arm inclusion — including the single-arm case, which
        // is how an arm beats the union it belongs to.
        (UnionForm::Arms(_), _) | (_, UnionForm::Arms(_)) => {
            let (aa, ba) = (a.arms(), b.arms());
            arms_cmp(aa, ba)
        }
        (UnionForm::One(Ty::Named { name: na, args: aa, .. }), UnionForm::One(Ty::Named { name: nb, args: ab, .. }))
            if na == nb && aa.len() == ab.len() =>
        {
            combine(aa.iter().zip(ab).map(|(x, y)| spec_cmp(x, y)))
        }
        (UnionForm::One(Ty::Array(x)), UnionForm::One(Ty::Array(y))) => spec_cmp(x, y),
        (UnionForm::One(Ty::Tagged { tag: ta, payload: x }), UnionForm::One(Ty::Tagged { tag: tb, payload: y })) if ta == tb => spec_cmp(x, y),
        (UnionForm::One(Ty::Tuple(xs)), UnionForm::One(Ty::Tuple(ys))) if xs.len() == ys.len() => {
            combine(xs.iter().zip(ys).map(|(x, y)| spec_cmp(x, y)))
        }
        (
            UnionForm::One(Ty::Fn {
                params: pa,
                ret: ra,
                ..
            }),
            UnionForm::One(Ty::Fn {
                params: pb,
                ret: rb,
                ..
            }),
        ) if pa.len() == pb.len() => combine(
            pa.iter()
                .zip(pb)
                .map(|(x, y)| spec_cmp(x, y))
                .chain(std::iter::once(spec_cmp(ra, rb))),
        ),
        _ => None,
    }
}

/// The qualifier names of a type, sorted (`Ty::Qualified` keeps them
/// sorted, so this is just a projection).
fn qual_names(ty: &Ty) -> Vec<&str> {
    ty.quals().iter().map(|q| q.name.as_str()).collect()
}

/// [fn-overload-rank] Union arms as a specificity comparison: like
/// [`set_cmp`], but an arm is *covered* by a less specific arm as well as by
/// itself, so a type variable among the arms stands for what it could be.
/// `Str` is inside `T | None` (the variable covers it) and `T | None` is not
/// inside `Str`, which makes `Str` the more specific parameter.
fn arms_cmp(a: &[Ty], b: &[Ty]) -> Option<std::cmp::Ordering> {
    use std::cmp::Ordering::*;
    let covered = |x: &Ty, ys: &[Ty]| {
        ys.iter().any(|y| x == y || matches!(spec_cmp(x, y), Some(Greater) | Some(Equal)))
    };
    let a_in_b = a.iter().all(|x| covered(x, b));
    let b_in_a = b.iter().all(|y| covered(y, a));
    match (a_in_b, b_in_a) {
        (true, true) => Some(Equal),
        (true, false) => Some(Greater),
        (false, true) => Some(Less),
        (false, false) => None,
    }
}

/// [fn-overload-rank] Set inclusion as a specificity comparison: the
/// **smaller** set is the more specific statement — fewer arms accepted,
/// or more qualifiers demanded, depending on which side calls this. Both
/// callers pass the set whose *shrinking* means "says more" first, so
/// `Greater` always means "a is more specific".
///
/// Sets that neither contain the other are unrankable, which is what makes
/// `Int | Str` and `Int | Bool` an ambiguity rather than a guess.
fn set_cmp<T: PartialEq>(a: &[T], b: &[T]) -> Option<std::cmp::Ordering> {
    use std::cmp::Ordering::*;
    let a_in_b = a.iter().all(|x| b.contains(x));
    let b_in_a = b.iter().all(|x| a.contains(x));
    match (a_in_b, b_in_a) {
        (true, true) => Some(Equal),
        // `a` is a subset: it accepts fewer things, so it says more.
        (true, false) => Some(Greater),
        (false, true) => Some(Less),
        (false, false) => None,
    }
}

/// Folds child comparisons into one: all `Equal` is `Equal`, a consistent
/// direction wins, and a disagreement (or any unrankable child) is `None`.
fn combine(items: impl Iterator<Item = Option<std::cmp::Ordering>>) -> Option<std::cmp::Ordering> {
    use std::cmp::Ordering::*;
    let mut acc = Equal;
    for item in items {
        match item? {
            Equal => {}
            dir if acc == Equal => acc = dir,
            dir if dir == acc => {}
            _ => return None,
        }
    }
    Some(acc)
}

/// [fn-overload-rank] One overload candidate as the ranking sees it: its
/// declared parameter patterns, one per *argument slot*, and whether the
/// slots came from a variadic parameter.
#[derive(Clone, Debug)]
pub struct RankedCandidate {
    pub patterns: Vec<Ty>,
    /// True when the candidate collects some of these slots with `...xs`.
    pub variadic: bool,
}

/// [fn-overload-rank] How two candidates compare: per **argument slot**,
/// and a candidate wins only by being at least as specific everywhere and
/// strictly more specific somewhere. A sum of per-slot scores was the old
/// rule and is deliberately gone: it let one argument's gain pay for
/// another's loss, which is the definition of a guess.
///
/// The last word is arity shape: with the slots otherwise equal, a
/// **fixed** parameter list beats a variadic one — `List()` picks the
/// no-argument overload over `List(...elems)`, which is what lets an
/// "empty" case be an overload rather than a special form.
pub fn rank_cmp(a: &RankedCandidate, b: &RankedCandidate) -> Option<std::cmp::Ordering> {
    use std::cmp::Ordering::*;
    if a.patterns.len() != b.patterns.len() {
        return None;
    }
    let slots = combine(
        a.patterns
            .iter()
            .zip(&b.patterns)
            .map(|(x, y)| spec_cmp(x, y)),
    )?;
    if slots != Equal {
        return Some(slots);
    }
    match (a.variadic, b.variadic) {
        (false, true) => Some(Greater),
        (true, false) => Some(Less),
        _ => Some(Equal),
    }
}

/// [fn-overload-rank] Whether `a` is strictly more specific than `b`.
pub fn spec_dominates(a: &RankedCandidate, b: &RankedCandidate) -> bool {
    rank_cmp(a, b) == Some(std::cmp::Ordering::Greater)
}

/// [fn-overload-rank] [proj-root-slot] A candidate's parameter patterns as
/// ranking reads them: no overload ranks on roots, so a pattern's slots are
/// taken out ([`unslot`]), a variable's own slot with its projection
/// (`List<T in ?root>` ranks as `List<T>`).
pub fn rank_patterns(patterns: &[Ty]) -> Vec<Ty> {
    let over: Vec<String> = slots_over_vars(&patterns.iter().collect::<Vec<_>>()).into_iter().map(|(s, _)| s).collect();
    patterns.iter().map(|p| unslot(p, &over)).collect()
}

/// [fn-overload-rank] The index of the unique candidate that dominates
/// every other, if there is one. `None` means the set has no single most
/// specific member — which is an ambiguity, never a pick
/// [fn-overload-ambiguous]. Patterns are compared as [`rank_patterns`]
/// reads them.
pub fn most_specific(candidates: &[RankedCandidate]) -> Option<usize> {
    if candidates.len() == 1 {
        return Some(0);
    }
    let ranked: Vec<RankedCandidate> = candidates.iter().map(|c| RankedCandidate { patterns: rank_patterns(&c.patterns), variadic: c.variadic }).collect();
    (0..ranked.len()).find(|&i| {
        (0..ranked.len())
            .all(|j| i == j || spec_dominates(&ranked[i], &ranked[j]))
    })
}

impl fmt::Display for Qual {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // [proj-type] A projection qualifier alone reads as its `in` clause,
        // the chain innermost first: `in squad`, `in (a | b)`, `in ?r &
        // list`. (A type prints it after the type it qualifies.)
        if is_proj_name(&self.name) && !self.links.is_empty() && !LINKS_HIDDEN.with(|s| s.get()) {
            write!(f, "in ")?;
            for (i, l) in self.links.iter().rev().enumerate() {
                if i > 0 {
                    write!(f, " & ")?;
                }
                match l {
                    Ty::Link(roots) if roots.len() > 1 => write!(f, "({l})")?,
                    _ => write!(f, "{l}")?,
                }
            }
            return fmt_args(f, &self.args);
        }
        // [proj-type] A position is a `proj` the checker may write through:
        // spelled `proj`, as it was written.
        if self.name == salvo_syntax::positions::POSITION {
            write!(f, "proj")?;
            return fmt_args(f, &self.args);
        }
        // [qual-identity] A key is shown as the name it was written as; in a
        // dump, with its module [dump-spelling].
        match crate::typekey::module_of(&self.name) {
            Some(module) if SHOW_KEYS.with(|s| s.get()) == KEYS_AS_DUMP => write!(f, "{}@{module}", crate::typekey::plain(&self.name))?,
            Some(module) if SHOW_KEYS.with(|s| s.get()) == KEYS_AS_SOURCE => write!(f, "{}/{}", module.replace('.', "/"), crate::typekey::plain(&self.name))?,
            _ => write!(f, "{}", crate::typekey::plain(&self.name))?,
        }
        fmt_args(f, &self.args)
    }
}

thread_local! {
    /// [dump-spelling] Whether `Ty`'s `Display` spells a keyed type with its
    /// module (`Point@app.shapes`): a dump's reading, never a diagnostic's.
    static SHOW_KEYS: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
    /// [proj-type] Whether `Ty`'s `Display` leaves out roots: a key's
    /// reading ([`Ty::key_display`]), never a diagnostic's.
    static LINKS_HIDDEN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// [proj-type] Runs `f` with every type a `Ty` prints spelled without its
/// roots, as a key or a generated name reads it ([`Ty::key_display`]).
pub fn with_links_hidden<R>(f: impl FnOnce() -> R) -> R {
    let was = LINKS_HIDDEN.with(|s| s.replace(true));
    let out = f();
    LINKS_HIDDEN.with(|s| s.set(was));
    out
}

const KEYS_AS_DUMP: u8 = 1;
const KEYS_AS_SOURCE: u8 = 2;

/// [dump-spelling] Runs `f` with every keyed type a `Ty` prints spelled
/// `Name@module`, as the dumps spell a declaration (the pipeline record §II.10 P22).
/// A plain key — std's first declaration of a name — stays bare.
pub fn with_keys_shown<R>(f: impl FnOnce() -> R) -> R {
    let was = SHOW_KEYS.with(|s| s.replace(KEYS_AS_DUMP));
    let out = f();
    SHOW_KEYS.with(|s| s.set(was));
    out
}

/// [round-trip] Runs `f` with every keyed type a `Ty` prints spelled
/// `module/Name`, as source writes a type through its module: the round trip's
/// reading, which is Salvo.
pub fn with_keys_as_source<R>(f: impl FnOnce() -> R) -> R {
    let was = SHOW_KEYS.with(|s| s.replace(KEYS_AS_SOURCE));
    let out = f();
    SHOW_KEYS.with(|s| s.set(was));
    out
}

/// [union-subset-spelling] Whether a union type prints as one unbracketed unit: a named union, or a set
/// of several arms written through it (`Number.(Int | Long)`).
fn write_arms(f: &mut fmt::Formatter<'_>, arms: &[Ty]) -> fmt::Result {
    write!(f, "{}", Arms(arms))
}

/// A union form as it reads: its arms as a union, or the one type.
fn write_form(f: &mut fmt::Formatter<'_>, form: UnionForm<'_>) -> fmt::Result {
    match form {
        UnionForm::Arms(arms) => write_arms(f, arms),
        UnionForm::One(t) => write!(f, "{t}"),
    }
}

fn prints_as_atom(t: &Ty) -> bool {
    matches!(t, Ty::Subset { ceiling, arms, .. } if (arms.len() == ceiling.info.arms.len() || arms.len() >= 2) && !ceiling.info.params.iter().any(|p| p.starts_with(REWRITTEN_PARAM)))
}

/// A list of union arms printed as the union of them reads (`Int | Str`,
/// `T?` for `T | None`, `(A | B)?` for `A | B | None`), without a type
/// holding them: what a message prints for arms it gathered.
pub struct Arms<'a>(pub &'a [Ty]);

impl fmt::Display for Arms<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let arms = self.0;
        // `T | None` prints as `T?`.
        let value: Vec<&Ty> = arms.iter().filter(|a| !a.is_none_ty()).collect();
        if value.len() == 1 && arms.len() == 2 {
            // [proj-type] An optional projection is bracketed: `(T in list)?`.
            if value[0].is_proj() && !LINKS_HIDDEN.with(|s| s.get()) {
                return write!(f, "({})?", value[0]);
            }
            // [option-arms] A union arm (an erased named union) is bracketed too.
            if value[0].anon_arms().is_some() {
                return write!(f, "({})?", value[0]);
            }
            return write!(f, "{}?", value[0]);
        }
        // [option-arms] A union with `None` is the `Option` of the rest: `(A | B)?`.
        if value.len() > 1 && value.len() + 1 == arms.len() {
            let rest: Vec<Ty> = value.into_iter().cloned().collect();
            return write!(f, "({})?", Arms(&rest));
        }
        for (i, arm) in arms.iter().enumerate() {
            if i > 0 {
                write!(f, " | ")?;
            }
            // [union-nominal] A named union that is one arm, erased, keeps its bracket.
            if arm.is_union_like() && !arm.is_set() {
                write!(f, "({arm})")?;
            } else {
                write!(f, "{arm}")?;
            }
        }
        Ok(())
    }
}

impl fmt::Display for Ty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // [union-model] A named union reads as its name and arguments, a
        // proper subset as its arms with the ceiling named on the first
        // (`Number.Int | Long`), a free union as its members.
        // [option-arms] `Option<T>` reads as `T?`, bracketed where `T` is a union, a fn type or
        // a projection: `(Int | Long)?`, `(Str in xs)?`.
        // [option-arms] The arm `Some` alone reads as the arm: `Option.Some Int`.
        if let (true, Some(payload)) = (matches!(self, Ty::Subset { .. }) && self.is_option_some(), self.option_payload()) {
            let tagged = matches!(payload.strip_quals(), Ty::Tagged { .. }) && !payload.strip_quals().is_unit_tag();
            let bracket = (payload.is_union_like() && (payload.is_option() || !prints_as_atom(payload))) || tagged || matches!(payload, Ty::Fn { .. }) || (payload.is_proj() && !LINKS_HIDDEN.with(|s| s.get()));
            return if bracket { write!(f, "Option.Some ({payload})") } else { write!(f, "Option.Some {payload}") };
        }
        if let (Ty::Subset { .. }, Some(payload)) = (self, self.option_payload()) {
            // A declaration with a `None` arm reads by its name when it holds every arm.
            if let Ty::Subset { ceiling, arms, .. } = payload {
                if ceiling.info.none_arm && arms.len() == ceiling.info.arms.len() {
                    let name = Ty::Named { name: ceiling.key.clone(), roots: Vec::new(), args: ceiling.args.clone() };
                    return write!(f, "{name}");
                }
            }
            let named = payload.is_option() || prints_as_atom(payload);
            // [tag-optional-payload] A tag application too: `Good Int?` is the tag over `Int?`.
            let tagged = matches!(payload.strip_quals(), Ty::Tagged { .. }) && !payload.strip_quals().is_unit_tag();
            let bracket = (payload.is_union_like() && !named) || tagged || matches!(payload, Ty::Fn { .. }) || (payload.is_proj() && !LINKS_HIDDEN.with(|s| s.get()));
            return if bracket { write!(f, "({payload})?") } else { write!(f, "{payload}?") };
        }
        if let Ty::Subset { ceiling, arms, .. } = self {
            // [actor-message] `message[E]` reads as written, a part of it as its arms.
            if let Some(effect) = crate::union_model::message_union_effect(&ceiling.key) {
                if arms.len() == ceiling.info.arms.len() {
                    return write!(f, "message[{}]", crate::typekey::plain(effect));
                }
                return write_form(f, self.union_form());
            }
            let name = Ty::Named { name: ceiling.key.clone(), roots: Vec::new(), args: ceiling.args.clone() };
            // A set a walker rewrote ([`Ty::rebuild_set`]) reads as its arms.
            if ceiling.info.params.iter().any(|p| p.starts_with(REWRITTEN_PARAM)) {
                return write_form(f, self.union_form());
            }
            if arms.len() == ceiling.info.arms.len() && (ceiling.narrowed.is_empty() || arms.len() != 1) {
                return write!(f, "{name}");
            }
            // [union-subset-spelling] `Number.(Int | Long)`, one arm as `Number.Int`.
            // [union-struct-arm] A struct-like arm is its tag: its struct is the arm's own.
            let spelled = |i: usize| -> String {
                let decl = &ceiling.info.arms[i];
                let own = format!("{}_{}", crate::typekey::plain(&ceiling.key), decl.tag);
                match decl.payload.untag().strip_quals() {
                    Ty::Named { name, .. } if !decl.auto_tagged && crate::typekey::plain(name) == own => decl.tag.clone(),
                    _ => ceiling.arm_ty(i).to_string(),
                }
            };
            if arms.len() == 1 {
                let i = arms.iter().next().unwrap();
                return write!(f, "{}.{}", crate::typekey::plain(&ceiling.key), spelled(i));
            }
            if arms.len() >= 2 {
                write!(f, "{}.(", crate::typekey::plain(&ceiling.key))?;
                for (n, i) in arms.iter().enumerate() {
                    if n > 0 {
                        write!(f, " | ")?;
                    }
                    write!(f, "{}", spelled(i))?;
                }
                return write!(f, ")");
            }
        }
        match self.union_form() {
            UnionForm::One(one @ (Ty::Subset { .. } | Ty::Free { .. } | Ty::Inst { .. })) => write!(f, "{one}"),
            UnionForm::One(Ty::Lit(lit)) => write!(f, "{lit}"),
            // [qual-depend] A place argument reads as it is written:
            // `KeyOf(m)`, `ValidFor(state.data)`.
            UnionForm::One(Ty::ValueRef { path, .. }) => write!(f, "{path}"),
            // [qual-const] A constant reads as it is written: `InRange(0, 65535)`.
            UnionForm::One(Ty::Const(c)) => write!(f, "{c}"),
            // [effect-eff-handle] The internal handle type `Eff` reads as its
            // surface spelling `eff[A, B, …]` — a flat effect set in square
            // brackets, never the old `Eff<…>`.
            UnionForm::One(Ty::Named { name, args, .. }) if name == "Eff" && !args.is_empty() => {
                write!(f, "eff[")?;
                for (i, a) in args.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{a}")?;
                }
                write!(f, "]")
            }
            // [actor-message] The internal `Message<E>` (a protocol only a type
            // parameter names) reads as written, `message[E]`.
            UnionForm::One(Ty::Named { name, args, .. }) if name == "Message" && args.len() == 1 => write!(f, "message[{}]", args[0]),
            // [effect-var] A row reads as the effect list it was written as.
            UnionForm::One(Ty::Named { name, args, .. }) if name == EFFECT_ROW => {
                let parts: Vec<String> = args.iter().map(|a| a.to_string()).collect();
                write!(f, "[{}]", parts.join(", "))
            }
            UnionForm::One(Ty::Named { name, roots, args }) => {
                // [type-identity] A key is shown as the name it was written as;
                // [dump-spelling] in a dump, with its module.
                // [union-struct-arm] A struct-like arm's struct reads as the arm.
                let shown = salvo_syntax::desugar::struct_arm_spelling(crate::typekey::plain(name)).unwrap_or_else(|| crate::typekey::plain(name).to_string());
                match crate::typekey::module_of(name) {
                    Some(module) if SHOW_KEYS.with(|s| s.get()) == KEYS_AS_DUMP => write!(f, "{shown}@{module}")?,
                    Some(module) if SHOW_KEYS.with(|s| s.get()) == KEYS_AS_SOURCE => write!(f, "{}/{shown}", module.replace('.', "/"))?,
                    _ => write!(f, "{shown}")?,
                }
                // [proj-type] A struct's roots lead its value block, as
                // written: `ListIter<Mut Player in squad>(hurt)`.
                if roots.is_empty() || LINKS_HIDDEN.with(|s| s.get()) {
                    fmt_args(f, args)
                } else {
                    let mut all: Vec<Ty> = args.iter().filter(|a| !matches!(a, Ty::FnName(_) | Ty::ValueRef { .. } | Ty::Const(_))).cloned().collect();
                    let types = all.len();
                    all.extend(roots.iter().cloned());
                    all.extend(args.iter().filter(|a| matches!(a, Ty::FnName(_) | Ty::ValueRef { .. } | Ty::Const(_))).cloned());
                    fmt_args_split(f, &all[..types], &all[types..])
                }
            }
            // [effect-claim] A handle's claims read inside its brackets, as
            // they are written: `eff[Ordered Counter]`.
            UnionForm::One(Ty::Qualified { quals, base }) if matches!(&**base, Ty::Named { name, args, .. } if name == "Eff" && args.len() == 1) => {
                let Ty::Named { args, .. } = &**base else { unreachable!() };
                write!(f, "eff[")?;
                for q in quals {
                    write!(f, "{q} ")?;
                }
                write!(f, "{}]", args[0])
            }
            // [proj-type] A projection reads after its type, as written:
            // `Mut Player in squad`, its links innermost first (`Player in
            // squad & list`), a link of several roots bracketed (`Str in (a
            // | b)`), one with none `_`.
            UnionForm::One(Ty::Qualified { quals, base }) if !LINKS_HIDDEN.with(|s| s.get()) && quals.iter().any(|q| is_proj_name(&q.name)) => {
                // A qualified value's projection is bracketed, as it is
                // written: `Good (Mut Player in squad)`. `Mut` says what
                // the projection is, so it stays inside; every other
                // qualifier is about the value, and reads before the bracket.
                let outer: Vec<&Qual> = quals.iter().filter(|q| !is_proj_name(&q.name) && q.name != "Mut").collect();
                if !outer.is_empty() {
                    for q in &outer {
                        write!(f, "{q} ")?;
                    }
                    let inner: Vec<Qual> = quals.iter().filter(|q| is_proj_name(&q.name) || q.name == "Mut").cloned().collect();
                    return write!(f, "({})", Ty::Qualified { quals: inner, base: base.clone() });
                }
                let rest: Vec<Qual> = quals.iter().filter(|q| !is_proj_name(&q.name)).cloned().collect();
                let inner = if rest.is_empty() { (**base).clone() } else { Ty::Qualified { quals: rest, base: base.clone() } };
                // Bracketed where `in` would take a part of it: a union's
                // last arm (an optional reads `T?` and needs none), a fn
                // type's result.
                let paren = match inner.union_form() {
                    UnionForm::Arms(arms) => !(arms.len() == 2 && arms.iter().any(Ty::is_none_ty)),
                    UnionForm::One(Ty::Fn { .. }) => true,
                    UnionForm::One(Ty::Qualified { base, .. }) => matches!(**base, Ty::Fn { .. }),
                    _ => false,
                };
                if paren {
                    write!(f, "({inner}) in ")?;
                } else {
                    write!(f, "{inner} in ")?;
                }
                let projs: Vec<&Qual> = quals.iter().filter(|q| is_proj_name(&q.name)).collect();
                let links: Vec<&Ty> = projs.iter().flat_map(|q| q.links.iter()).collect();
                if links.is_empty() {
                    write!(f, "_")?;
                }
                for (i, l) in links.iter().rev().enumerate() {
                    if i > 0 {
                        write!(f, " & ")?;
                    }
                    match l {
                        Ty::Link(roots) if roots.len() > 1 => write!(f, "({l})")?,
                        _ => write!(f, "{l}")?,
                    }
                }
                // A position's container type, which a dump shows: `Mut A in
                // xs<List<Mut A>>`.
                for q in projs {
                    fmt_args(f, &q.args)?;
                }
                Ok(())
            }
            UnionForm::One(Ty::Qualified { quals, base }) => {
                // [proj-type] [proj-handle] a projection (`proj`/`ref`) reads
                // first in a key: it says what the value *is* (a borrow / a
                // handle); the rest say what is known about it.
                for q in quals.iter().filter(|q| is_proj_name(&q.name)) {
                    write!(f, "{q} ")?;
                }
                for q in quals.iter().filter(|q| !is_proj_name(&q.name)) {
                    write!(f, "{q} ")?;
                }
                if (**base).is_union_like() && !prints_as_atom(base) {
                    write!(f, "({base})")
                } else {
                    write!(f, "{base}")
                }
            }
            // [union-tag-type] A tag reads before its payload, as written: `Good
            // Int`; a payload that is itself a tag or a union is bracketed
            // (`Good (Bad Int)`, `Bad (Str | Bool)`); a payload-less tag is
            // its name.
            UnionForm::One(Ty::Tagged { tag, payload }) => {
                if self.is_unit_tag() {
                    return write!(f, "{tag}");
                }
                // [union-struct-arm] A struct-like arm reads as its own name: `JsonParseError.InvalidValue`.
                if let Ty::Named { name, .. } = payload.strip_quals() {
                    if salvo_syntax::desugar::struct_arm_spelling(crate::typekey::plain(name)).is_some() {
                        return write!(f, "{payload}");
                    }
                }
                // A named union reads as its name, which needs no brackets.
                let named = !payload.is_option() && prints_as_atom(payload);
                let bracket = !named && match (**payload).union_form() {
                    UnionForm::One(Ty::Tagged { .. }) | UnionForm::Arms(_) => true,
                    UnionForm::One(Ty::Qualified { base, .. }) => (**base).is_union_like(),
                    _ => false,
                };
                if bracket {
                    write!(f, "{tag} ({payload})")
                } else {
                    write!(f, "{tag} {payload}")
                }
            }
            UnionForm::Arms(arms) => write!(f, "{}", Arms(arms)),
            UnionForm::One(Ty::Tuple(elems)) => {
                write!(f, "(")?;
                for (i, e) in elems.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{e}")?;
                }
                write!(f, ")")
            }
            UnionForm::One(Ty::Array(elem)) => write!(f, "Array<{elem}>"),
            UnionForm::One(Ty::Fn {
                params,
                ret,
                effects,
                contract,
            }) => {
                // [fn-type-roots] A fn type naming roots by its own
                // parameters reads as written: each parameter by its name
                // (`#i` where the type keeps none), the roots by theirs.
                let named = !LINKS_HIDDEN.with(|s| s.get()) && (has_root_params(ret) || params.iter().any(has_root_params));
                let names: Vec<String> = if named {
                    (0..params.len())
                        .map(|i| contract.as_ref().and_then(|c| c.get(i)).and_then(|c| c.name.clone()).unwrap_or_else(|| format!("#{i}")))
                        .collect()
                } else {
                    Vec::new()
                };
                let shown = |t: &Ty| -> Ty {
                    if !named {
                        return t.clone();
                    }
                    subst_root_params(t, &mut |i| vec![Ty::ValueRef { path: names.get(i).cloned().unwrap_or_else(|| format!("#{i}")), roots: Vec::new(), at: Vec::new() }])
                };
                write!(f, "(")?;
                for (i, p) in params.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    match names.get(i) {
                        Some(n) => write!(f, "{n}: {}", shown(p))?,
                        None => write!(f, "{p}")?,
                    }
                }
                write!(f, ")")?;
                // [fn-effects] Part of the type, so it is part of how the
                // type reads in a diagnostic.
                if !effects.is_empty() {
                    let names: Vec<String> = effects.iter().map(|e| e.to_string()).collect();
                    write!(f, " [{}]", names.join(", "))?;
                }
                write!(f, " -> {}", shown(ret))
            }
            UnionForm::One(Ty::Var(name)) => write!(f, "{name}"),
            // [proj-type] Root references read as written: a link's roots,
            // the places it may be one of, joined (`a | b`), a slot `?r`, a
            // fn type's own parameter by its index (`#0`), a rooted variable
            // `It(?i)`.
            // [proj-root-slot] A struct root naming nothing reads as written,
            // `None`.
            UnionForm::One(Ty::Link(roots)) if roots.is_empty() => write!(f, "None"),
            UnionForm::One(Ty::Link(roots)) => {
                let parts: Vec<String> = roots.iter().map(|r| r.to_string()).collect();
                write!(f, "{}", parts.join(" | "))
            }
            UnionForm::One(Ty::RootSlot(name)) => write!(f, "?{name}"),
            UnionForm::One(Ty::RootParam(i)) => write!(f, "#{i}"),
            UnionForm::One(Ty::RootedVar { name, slot }) => write!(f, "{name}(?{slot})"),
            // [cmp-carry] A type prints the identity it carries by name,
            // which is the property that makes the identity carryable:
            // `Heap(cmp@Person)` reads in a diagnostic exactly as it is
            // written in a signature.
            UnionForm::One(Ty::FnName(id)) => write!(f, "{id}"),
            UnionForm::One(Ty::Any) => write!(f, "Any"),
            UnionForm::One(Ty::Never) => write!(f, "Never"),
            UnionForm::One(Ty::Unknown) => write!(f, "?"),
        }
    }
}

fn fmt_args(f: &mut fmt::Formatter<'_>, args: &[Ty]) -> fmt::Result {
    if args.is_empty() {
        return Ok(());
    }
    // [qual-value-arg] Identities render in the round-bracket value block,
    // after the type generics — the way the source spells them (user
    // decision 2026-09-23): `Heap<Person>(by_name)`, `SortedSet<Str>(by_len)`.
    let (types, values): (Vec<&Ty>, Vec<&Ty>) =
        args.iter().partition(|a| !matches!(a, Ty::FnName(_) | Ty::ValueRef { .. } | Ty::Const(_)));
    let types: Vec<Ty> = types.into_iter().cloned().collect();
    let values: Vec<Ty> = values.into_iter().cloned().collect();
    fmt_args_split(f, &types, &values)
}

/// The type generics in angle brackets, then the value block.
fn fmt_args_split(f: &mut fmt::Formatter<'_>, types: &[Ty], values: &[Ty]) -> fmt::Result {
    if !types.is_empty() && !(types.iter().all(|t| t.is_unknown()) && !values.is_empty()) {
        write!(f, "<")?;
        for (i, a) in types.iter().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{a}")?;
        }
        write!(f, ">")?;
    }
    if !values.is_empty() {
        write!(f, "(")?;
        for (i, a) in values.iter().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{a}")?;
        }
        write!(f, ")")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(base: Ty) -> Ty {
        base.qualify(vec![Qual {
            effect: false,
            name: "Ok".into(),
            args: vec![],
            links: Vec::new(),
        }])
    }

    fn err(base: Ty) -> Ty {
        base.qualify(vec![Qual {
            effect: false,
            name: "Err".into(),
            args: vec![],
            links: Vec::new(),
        }])
    }

    #[test]
    fn union_normalization() {
        let u = Ty::union_of(vec![
            Ty::named("Str"),
            Ty::union_of(vec![Ty::named("Str"), Ty::named("Int")]),
            Ty::Never,
        ]);
        assert_eq!(u, Ty::anon_union(vec![Ty::named("Str"), Ty::named("Int")]));
        assert_eq!(Ty::union_of(vec![Ty::named("Str"), Ty::named("Str")]), Ty::named("Str"));
    }

    #[test]
    fn subtyping_rules() {
        let ok_int = ok(Ty::named("Int"));
        let err_str = err(Ty::named("Str"));
        let result = Ty::union_of(vec![ok_int.clone(), err_str.clone()]);
        // Qual T <: T
        assert!(is_subtype(&ok_int, &Ty::named("Int")));
        assert!(!is_subtype(&Ty::named("Int"), &ok_int));
        // arm <: union
        assert!(is_subtype(&ok_int, &result));
        assert!(is_subtype(&result, &result));
        // Never <: T <: Any
        assert!(is_subtype(&Ty::Never, &ok_int));
        assert!(is_subtype(&result, &Ty::Any));
        // subset union <: union
        let sub = Ty::union_of(vec![err_str.clone(), ok_int.clone()]);
        assert!(is_subtype(&sub, &result));
    }

    #[test]
    fn display_forms() {
        let opt = Ty::union_of(vec![Ty::named("Str"), Ty::none()]);
        assert_eq!(opt.to_string(), "Str?");
        let res = Ty::union_of(vec![ok(Ty::named("Int")), err(Ty::named("Str"))]);
        assert_eq!(res.to_string(), "Ok Int | Err Str");
    }

    /// [proj-type] [fate-link] What a hover asks before adding a `proj` of its
    /// own: does the *rendering* already lead with one? A `get` result
    /// (`(Str in _)?`) does, through the optional; an unprojected type does
    /// not; and a `proj` buried in a multi-arm union is not in front of
    /// anything, so a prefix there still tells the reader something.
    #[test]
    fn a_projection_is_visible_in_the_type_line() {
        let proj = |ty: Ty| {
            ty.qualify(vec![Qual {
                effect: false,
                name: "proj".into(),
                args: vec![],
                links: Vec::new(),
            }])
        };
        let projected = proj(Ty::named("Str"));
        assert_eq!(projected.to_string(), "Str in _");
        assert!(projected.presents_proj());
        let optional = Ty::union_of(vec![projected.clone(), Ty::none()]);
        assert_eq!(optional.to_string(), "(Str in _)?");
        assert!(optional.presents_proj());
        assert!(!Ty::named("Str").presents_proj());
        assert!(!Ty::union_of(vec![Ty::named("Str"), Ty::none()]).presents_proj());
        let two_arms = Ty::union_of(vec![projected, Ty::named("Int"), Ty::none()]);
        assert!(!two_arms.presents_proj());
    }

    fn tag(name: &str, payload: Ty) -> Ty {
        Ty::tagged(name, payload)
    }

    fn mut_of(base: Ty) -> Ty {
        base.qualify(vec![Qual::plain("Mut", Vec::new())])
    }

    /// [union-tag-type] Two tags over one payload type are two arms; one tag over
    /// one payload is one.
    #[test]
    fn tags_tell_arms_apart() {
        let int = Ty::named("Int");
        let u = Ty::union_of(vec![tag("Good", int.clone()), tag("Bad", int.clone()), tag("Good", int.clone())]);
        assert_eq!(u, Ty::anon_union(vec![tag("Good", int.clone()), tag("Bad", int.clone())]));
        assert_ne!(tag("Good", tag("Good", int.clone())), tag("Good", int.clone()));
        assert_ne!(tag("Good", tag("Bad", int.clone())), tag("Bad", tag("Good", int.clone())));
        assert!(tag_payload_conflict(&[tag("Good", int.clone()), tag("Bad", int.clone())]).is_none());
        let clash = [tag("Good", int.clone()), tag("Bad", int.clone()), tag("Good", Ty::named("Str"))];
        assert_eq!(tag_payload_conflict(&clash), Some(("Good".to_string(), int.clone(), Ty::named("Str"))));
    }

    /// [union-unwrap] A tagged value drops every tag where a plain payload
    /// is wanted; a plain value is no tagged one; nested tags differ.
    #[test]
    fn tags_are_transparent_but_distinct() {
        let (int, long) = (Ty::named("Int"), Ty::named("Long"));
        let good = tag("Good", int.clone());
        let nested = tag("Good", tag("Good", int.clone()));
        assert!(is_subtype(&good, &int));
        // [fn-erased-variance] A tag is no erased claim.
        assert_eq!(strip_erased_quals(&good), good);
        assert!(is_subtype(&nested, &int));
        assert!(!is_subtype(&int, &good));
        assert!(!is_subtype(&nested, &good));
        assert!(!is_subtype(&good, &nested));
        assert!(!is_subtype(&good, &tag("Bad", int.clone())));
        assert!(!is_subtype(&good, &tag("Good", long.clone())));
        assert!(is_subtype(&tag("Good", tag("Bad", int.clone())), &tag("Good", Ty::union_of(vec![tag("Bad", int.clone()), long.clone()]))));
        assert!(!is_subtype(&tag("Good", tag("Bad", int.clone())), &tag("Good", Ty::union_of(vec![int.clone(), long]))));
        // A container of tagged values is no container of plain ones.
        let list = |t: Ty| Ty::named_plain("List", vec![t]);
        assert!(!is_subtype(&list(good.clone()), &list(int.clone())));
        assert!(!is_subtype(&list(int), &list(good)));
    }

    /// [union-tag-type] A tag reads before its payload; a payload that is a tag or
    /// a union is bracketed; a payload-less tag is its name.
    #[test]
    fn tags_display_as_written() {
        let (int, s) = (Ty::named("Int"), Ty::named("Str"));
        assert_eq!(tag("Good", int.clone()).to_string(), "Good Int");
        assert_eq!(tag("Good", tag("Bad", int.clone())).to_string(), "Good (Bad Int)");
        assert_eq!(tag("Bad", Ty::union_of(vec![s, Ty::named("Bool")])).to_string(), "Bad (Str | Bool)");
        assert_eq!(tag("Timeout", Ty::unit_payload()).to_string(), "Timeout");
        assert!(tag("Timeout", Ty::unit_payload()).is_unit_tag());
        assert!(!tag("Good", int).is_unit_tag());
    }

    /// [union-tag-type] A claim written outside a tag goes inside it, and the
    /// helpers read through a tag.
    #[test]
    fn claims_live_inside_a_tag() {
        let list = Ty::named_plain("List", vec![Ty::named("Int")]);
        let inside = tag("Good", mut_of(list.clone()));
        assert_eq!(tag("Good", list.clone()).qualify(vec![Qual::plain("Mut", Vec::new())]), inside);
        assert_eq!(inside.claims().len(), 1);
        assert!(inside.quals().is_empty());
        assert_eq!(inside.strip_claims(), tag("Good", list.clone()));
        assert_eq!(inside.untag(), &mut_of(list.clone()));
        assert_eq!(inside.shape(), &list);
        assert_eq!(tag("Good", tag("Bad", inside.clone())).shape(), &list);
        assert_eq!(tag("Good", list.clone()).with_claims(vec![Qual::plain("Mut", Vec::new())]), inside);
    }

    /// [tag-claims] The claim predicates on `Ty` see through tags: a tag holds
    /// the claims of its payload, so a tagged projection is a projection.
    #[test]
    fn claim_predicates_see_through_tags() {
        let list = Ty::named_plain("List", vec![Ty::named("Int")]);
        let q = |t: &Ty, qual: Qual| t.clone().qualify(vec![qual]);
        let proj = |t: &Ty| q(t, Qual::plain("proj", Vec::new()));
        let handle = |t: &Ty| q(t, Qual::plain("ref", Vec::new()));
        let effect = |t: &Ty| q(t, Qual::effect("Ordered", vec![Ty::named("R")]));

        // `is_proj`: `proj` and `ref` both, through any number of tags.
        assert!(proj(&list).is_proj());
        assert!(tag("Good", proj(&list)).is_proj());
        assert!(tag("Good", tag("Bad", proj(&list))).is_proj());
        assert!(tag("Good", handle(&list)).is_proj());
        assert!(!tag("Good", list.clone()).is_proj());
        assert!(!tag("Good", mut_of(list.clone())).is_proj());
        // A projection inside a type argument is not the value's own.
        assert!(!tag("Good", Ty::named_plain("List", vec![proj(&Ty::named("Int"))])).is_proj());

        // `is_ref`: only the handle.
        assert!(tag("Good", handle(&list)).is_ref());
        assert!(!tag("Good", proj(&list)).is_ref());
        assert!(!tag("Good", list.clone()).is_ref());

        // `effect_claims`: the payload's, in the canonical order.
        let effected = tag("Good", effect(&Ty::named("Eff")));
        assert_eq!(effected.effect_claims(), effect(&Ty::named("Eff")).effect_claims());
        assert_eq!(effected.effect_claims().len(), 1);
        assert!(tag("Good", list.clone()).effect_claims().is_empty());

        // `strip_top_proj` and `remove_quals` keep the tags and drop the
        // claim inside them; the claims they do not name stay.
        assert_eq!(tag("Good", proj(&list)).strip_top_proj(), tag("Good", list.clone()));
        let mut_proj = tag("Good", proj(&mut_of(list.clone())));
        assert_eq!(mut_proj.strip_top_proj(), tag("Good", mut_of(list.clone())));
        assert_eq!(tag("Good", tag("Bad", proj(&list))).strip_top_proj(), tag("Good", tag("Bad", list.clone())));
        let mut names = HashSet::new();
        names.insert("Mut".to_string());
        assert_eq!(mut_proj.remove_quals(&names), tag("Good", proj(&list)));

        // The tag stays a tag: `quals()` is still the value's own top level.
        assert!(tag("Good", proj(&list)).quals().is_empty());
    }

    /// [union-tag-type] A qualified type built over a tag (by hand, not by `qualify`)
    /// is the shape a claim reader would read wrongly; a debug build says so.
    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "never a tag")]
    fn a_qualified_type_over_a_tag_is_caught() {
        let list = Ty::named_plain("List", vec![Ty::named("Int")]);
        let built = Ty::Qualified { quals: vec![Qual::plain("Mut", Vec::new())], base: Box::new(tag("Good", list)) };
        let _ = built.is_mut();
    }

    /// [tag-claims] `is_mut` and `has_claim` read the payload's claims: a
    /// `Mut` list in a tag is as writable as one without.
    #[test]
    fn mut_and_named_claims_are_seen_through_tags() {
        let list = Ty::named_plain("List", vec![Ty::named("Int")]);
        assert!(mut_of(list.clone()).is_mut());
        assert!(tag("Good", mut_of(list.clone())).is_mut());
        assert!(tag("Good", tag("Bad", mut_of(list.clone()))).is_mut());
        assert!(!tag("Good", list.clone()).is_mut());
        // A `Mut` written outside a tag lowers to one inside it.
        assert!(tag("Good", list.clone()).qualify(vec![Qual::plain("Mut", Vec::new())]).is_mut());
        // Claims below the value's own level are not its claims.
        assert!(!tag("Good", Ty::named_plain("List", vec![mut_of(Ty::named("Int"))])).is_mut());
        let once = tag("Good", list.clone().qualify(vec![Qual::plain("once", Vec::new())]));
        assert!(once.has_claim("once"));
        assert!(!once.has_claim("Mut"));
    }

    /// [tag-claims] The helpers that rebuild a type or read its places go
    /// through a tag to the payload's claims and roots.
    #[test]
    fn claim_helpers_go_through_tags() {
        let list = Ty::named_plain("List", vec![Ty::named("Int")]);
        let ne = |t: Ty| t.qualify(vec![Qual::plain("NonEmpty", Vec::new())]);
        // Erased claims leave from inside the tag; the tag stays.
        assert_eq!(strip_erased_quals(&tag("Good", ne(list.clone()))), tag("Good", list.clone()));
        assert_eq!(strip_erased_quals(&tag("Good", tag("Bad", ne(mut_of(list.clone()))))), tag("Good", tag("Bad", mut_of(list.clone()))));
        // A fn value fits contravariantly in the erased claims inside a tag,
        // as it does on a plain parameter ([fn-erased-variance]): never across
        // the tag, `Mut` or a type argument.
        let fn_of = |p: Ty| Ty::Fn { params: vec![p], ret: Box::new(Ty::named("Str")), contract: None, effects: vec![] };
        let fits = |have: Ty, want: Ty| fn_param_fits(&have, &want);
        let (good, claimed) = (tag("Good", list.clone()), tag("Good", ne(list.clone())));
        assert!(fits(good.clone(), claimed.clone()), "a value asking less fits");
        assert!(!fits(claimed.clone(), good.clone()), "a value asking more does not");
        assert!(!fits(tag("Bad", list.clone()), claimed.clone()), "another tag");
        assert!(!fits(tag("Good", mut_of(list.clone())), good.clone()), "`Mut` is rendered");
        assert!(!fits(good.clone(), tag("Good", mut_of(ne(list.clone())))), "`Mut` is still required inside the tag");
        assert!(is_subtype(&fn_of(good.clone()), &fn_of(claimed.clone())));
        assert!(!is_subtype(&fn_of(claimed.clone()), &fn_of(good.clone())));
        assert!(!is_subtype(&fn_of(tag("Bad", list.clone())), &fn_of(claimed.clone())));
        let nested = |t: Ty| Ty::named_plain("List", vec![t]);
        assert!(!fits(nested(good.clone()), nested(claimed)), "not inside a type argument");

        // A tag lives in its payload's roots.
        let viewed = proj_over(list.clone(), "proj", &["xs"]);
        assert_eq!(viewed.own_roots(), vec![place("xs")]);
        assert_eq!(tag("Good", viewed.clone()).own_roots(), vec![place("xs")]);
        assert_eq!(tag("Good", tag("Bad", viewed.clone())).own_roots(), vec![place("xs")]);
        assert!(tag("Good", list.clone()).own_roots().is_empty());
        assert_eq!(param_view_places(&viewed), Some(vec![place("xs")]));
        assert_eq!(param_view_places(&tag("Good", viewed.clone())), Some(vec![place("xs")]));
        assert_eq!(param_view_places(&tag("Good", list.clone())), None);

        // A writable place taken by a fn value's `Mut` parameter, tagged.
        let place_ty = |t: Ty| tag("Good", proj_over(mut_of(t), "ref", &["squad"]));
        let player = Ty::named("Player");
        assert!(fn_param_writes_place(&tag("Good", mut_of(player.clone())), &place_ty(player.clone())));
        assert!(!fn_param_writes_place(&tag("Good", player.clone()), &place_ty(player.clone())));
        // `read_of_borrow` drops `proj`, and `Mut` beside a `ref`, inside the tag.
        assert_eq!(read_of_borrow(&place_ty(player.clone())), tag("Good", player.clone()));

        // A fn type under a tag is named by parameter like any other.
        let arr = Ty::named("Array");
        let pair = |a: Ty| Ty::Named { name: "Pair".into(), roots: vec![Ty::Link(vec![a])], args: vec![] };
        let fn_of = |ret: Ty| Ty::Fn { params: vec![arr.clone()], ret: Box::new(ret), contract: None, effects: vec![] };
        let by_name = fn_of(pair(place("xs")));
        let by_index = fn_of(pair(Ty::RootParam(0)));
        assert_eq!(fn_roots_by_param(&tag("Good", by_name.clone()), &[Some("xs")]), tag("Good", by_index.clone()));
        assert_eq!(unsay_fn_root_params(&tag("Good", by_index)), tag("Good", fn_of(Ty::named_plain("Pair", Vec::new()))));
        let outer = Ty::Fn { params: vec![by_name], ret: Box::new(Ty::named("Int")), contract: None, effects: vec![] };
        let named = nested_fn_names(&outer, &[Some("xs")]);
        assert_eq!(named.as_deref(), Some("xs"));
        assert_eq!(nested_fn_names(&tag("Good", outer), &[Some("xs")]), named);
    }

    /// [tag-claims] `moves_for_free` reads the payload's base: a lone tagged
    /// value is its payload at run time. `is_basic` and `is_bool` stay on the
    /// qualifier-stripped type, since seeing through a tag there would accept
    /// programs (`if g` on a `Good Bool`, `g == u` over a union of tags) that
    /// are refused today.
    #[test]
    fn a_tagged_scalar_moves_for_free() {
        let int = Ty::named("Int");
        assert!(moves_for_free(&tag("Good", tag("Bad", int.clone()))));
        assert!(moves_for_free(&tag("Good", mut_of(int.clone()))));
        assert!(!moves_for_free(&tag("Good", Ty::named("Str"))));
        assert!(!tag("Good", int.clone()).is_basic());
        assert!(!tag("Good", Ty::named("Bool")).is_bool());
    }

    /// [tag-claims] A claim written outside a tag and the same claim written
    /// inside it are one type, and a second claim joins the first.
    #[test]
    fn a_claim_outside_a_tag_is_the_claim_inside() {
        let list = Ty::named_plain("List", vec![Ty::named("Int")]);
        let ne = |t: Ty| t.qualify(vec![Qual::plain("NonEmpty", Vec::new())]);
        let inside = tag("Good", ne(list.clone()));
        assert_eq!(ne(tag("Good", list.clone())), inside);
        assert_eq!(tag("Good", list.clone()).qualify(vec![Qual::plain("NonEmpty", Vec::new())]), inside);
        // Through nested tags the claim goes to the payload, tag order kept.
        assert_eq!(ne(tag("Good", tag("Bad", list.clone()))), tag("Good", tag("Bad", ne(list.clone()))));
        // Added to a claim already inside, the set stays sorted and unique.
        assert_eq!(mut_of(inside.clone()), tag("Good", mut_of(ne(list.clone()))));
        assert_eq!(ne(inside.clone()), inside);
        // Two tags are two types whatever the claims.
        assert_ne!(ne(tag("Good", list.clone())), ne(tag("Bad", list.clone())));
        assert_ne!(tag("Good", tag("Bad", ne(list.clone()))), tag("Bad", tag("Good", ne(list))));
    }

    /// [union-tag-type] An arm map pairs tagged arms by tag, not by payload.
    #[test]
    fn the_arm_map_tells_two_tags_over_one_payload_apart() {
        let int = Ty::named("Int");
        let from = Ty::union_of(vec![tag("Good", int.clone()), tag("Bad", int.clone())]);
        let to = Ty::union_of(vec![tag("Bad", int.clone()), tag("Good", int.clone()), Ty::named("Str")]);
        assert_eq!(read_arm_positions(&from, &to), Some(vec![Some(1), Some(0), None]));
        let lost = Ty::union_of(vec![tag("Good", int.clone()), Ty::named("Str")]);
        assert_eq!(read_arm_positions(&from, &lost), None);
    }

    #[test]
    fn wrapper_union_detection() {
        let opt = Ty::union_of(vec![Ty::named("Str"), Ty::none()]);
        assert!(!opt.is_wrapper_union());
        let res = Ty::union_of(vec![Ty::named("Str"), Ty::named("Int"), Ty::none()]);
        assert!(res.is_wrapper_union());
        assert!(res.has_none_arm());
        assert_eq!(res.value_arms().len(), 2);
    }

    /// [fn-overload-rank] The specificity ladder, rung by rung: a type
    /// variable is the least specific thing a parameter can say, `Any` is the
    /// broadest type, a narrower union says more, and more qualifiers say
    /// more.
    #[test]
    fn specificity_ladder() {
        use std::cmp::Ordering::*;
        let var = Ty::Var("T".into());
        let int = Ty::named("Int");
        let str_ = Ty::named("Str");
        // 1. A type variable knows nothing.
        assert_eq!(spec_cmp(&int, &var), Some(Greater));
        assert_eq!(spec_cmp(&var, &int), Some(Less));
        assert_eq!(spec_cmp(&var, &Ty::Var("U".into())), Some(Equal));
        let list_ty = |arg: Ty| Ty::named_plain("List", vec![arg]);
        assert_eq!(spec_cmp(&list_ty(int.clone()), &list_ty(var.clone())), Some(Greater));
        // 2. `Any` accepts everything, so nothing is broader.
        assert_eq!(spec_cmp(&int, &Ty::Any), Some(Greater));
        assert_eq!(spec_cmp(&Ty::Any, &var), Some(Greater), "a variable is vaguer still");
        // 3. Unions by arm inclusion: an arm beats its union beats a broader
        // one, and `T` beats `T?`.
        let both = Ty::union_of(vec![int.clone(), str_.clone()]);
        let three = Ty::union_of(vec![int.clone(), str_.clone(), Ty::named("Bool")]);
        assert_eq!(spec_cmp(&int, &both), Some(Greater));
        assert_eq!(spec_cmp(&both, &three), Some(Greater));
        assert_eq!(spec_cmp(&three, &int), Some(Less));
        let opt = Ty::union_of(vec![int.clone(), Ty::none()]);
        assert_eq!(spec_cmp(&int, &opt), Some(Greater));
        // Same size, neither a subset: unrankable.
        let other = Ty::union_of(vec![int.clone(), Ty::named("Bool")]);
        assert_eq!(spec_cmp(&both, &other), None);
        // 4. Qualifier sets by inclusion, kind ignored.
        let mut_list = list_ty(int.clone()).qualify(vec![Qual {
            effect: false,
            name: "Mut".into(),
            args: vec![],
            links: Vec::new(),
        }]);
        let mut_ne_list = mut_list.clone().qualify(vec![Qual {
            effect: false,
            name: "NonEmpty".into(),
            args: vec![],
            links: Vec::new(),
        }]);
        let ne_list = list_ty(int.clone()).qualify(vec![Qual {
            effect: false,
            name: "NonEmpty".into(),
            args: vec![],
            links: Vec::new(),
        }]);
        assert_eq!(spec_cmp(&mut_list, &list_ty(int.clone())), Some(Greater));
        assert_eq!(spec_cmp(&mut_ne_list, &mut_list), Some(Greater));
        // Different single qualifiers: the *kind* does not rank, so this is
        // an ambiguity for the caller to settle with a rename.
        assert_eq!(spec_cmp(&mut_list, &ne_list), None);
        // Criteria pulling opposite ways are unrankable: more qualifiers but
        // a vaguer base.
        let ne_generic = list_ty(var.clone()).qualify(vec![Qual {
            effect: false,
            name: "NonEmpty".into(),
            args: vec![],
            links: Vec::new(),
        }]);
        assert_eq!(spec_cmp(&ne_generic, &list_ty(int.clone())), None);
        // Agreeing criteria compose, though.
        assert_eq!(spec_cmp(&ne_list, &list_ty(var.clone())), Some(Greater));
        // 5. [proj-type] `proj` inverts: `X <: X in _`, so a `proj`
        // position accepts owned values too — an owned position says more.
        let proj = |ty: Ty| {
            ty.qualify(vec![Qual {
                effect: false,
                name: "proj".into(),
                args: vec![],
                links: Vec::new(),
            }])
        };
        assert_eq!(spec_cmp(&str_, &proj(str_.clone())), Some(Greater));
        assert_eq!(spec_cmp(&proj(str_.clone()), &str_), Some(Less));
        // Structurally too: `List<Str>` beats `List<Str in _>`.
        assert_eq!(
            spec_cmp(&list_ty(str_.clone()), &list_ty(proj(str_.clone()))),
            Some(Greater)
        );
        // Its own dimension: more qualifiers but less ownership is
        // unrankable, not a guess.
        let proj_mut_str = proj(str_.clone()).qualify(vec![Qual {
            effect: false,
            name: "Mut".into(),
            args: vec![],
            links: Vec::new(),
        }]);
        assert_eq!(spec_cmp(&proj_mut_str, &str_), None);
        // Agreeing dimensions compose: `Mut Str` beats `Mut Str in _`.
        let mut_str = str_.clone().qualify(vec![Qual {
            effect: false,
            name: "Mut".into(),
            args: vec![],
            links: Vec::new(),
        }]);
        assert_eq!(spec_cmp(&mut_str, &proj_mut_str), Some(Greater));
    }

    /// [cmp-carry] An identity in a type is a *name*, so it prints as one,
    /// compares by it, and two structures carrying different orderings are
    /// different types that refuse to mix.
    #[test]
    fn identities_in_types() {
        let heap = |id: FnId| {
            Ty::named_plain("List", vec![Ty::named("Person")])
            .qualify(vec![Qual::plain("Heap", vec![Ty::FnName(id)])])
        };
        let canonical = FnId::Named {
            name: "cmp".into(),
            at: Some("Person".into()),
            module: None,
            qualify: false,
        };
        assert_eq!(heap(canonical.clone()).to_string(), "Heap(cmp@Person) List<Person>");
        assert_eq!(
            heap(FnId::named("max_by_age")).to_string(),
            "Heap(max_by_age) List<Person>"
        );
        assert_eq!(
            heap(FnId::Binder("cmp".into())).to_string(),
            "Heap(?cmp) List<Person>"
        );
        // Different orderings are different types, in both directions —
        // which is the whole point of putting the identity in the type.
        let min = heap(FnId::named("min_by_age"));
        let max = heap(FnId::named("max_by_age"));
        assert_ne!(min, max);
        assert!(!is_subtype(&min, &max) && !is_subtype(&max, &min));
        assert!(is_subtype(&min, &min));
        // Dropping the qualifier is what a plain list is, and it never comes
        // back by subtyping [qual-constructive] — losing access, not
        // correctness.
        let plain = Ty::named_plain("List", vec![Ty::named("Person")]);
        assert!(is_subtype(&min, &plain) && !is_subtype(&plain, &min));
        // The binders a signature shares one binding between.
        assert_eq!(heap(FnId::Binder("cmp".into())).binders(), vec!["cmp"]);
        assert!(heap(canonical).binders().is_empty());
    }

    fn ranked(patterns: Vec<Ty>) -> RankedCandidate {
        RankedCandidate {
            patterns,
            variadic: false,
        }
    }

    /// [fn-overload-rank] Candidates compare **per argument slot**, and a
    /// winner has to be at least as specific everywhere: one argument's gain
    /// never pays for another's loss.
    #[test]
    fn ranking_is_per_slot() {
        let var = Ty::Var("T".into());
        let int = Ty::named("Int");
        let concrete = ranked(vec![int.clone(), int.clone()]);
        let half = ranked(vec![var.clone(), int.clone()]);
        assert!(spec_dominates(&concrete, &half));
        assert!(!spec_dominates(&half, &concrete));
        // Mutually unrankable: each is more specific in one slot.
        let a = ranked(vec![int.clone(), var.clone()]);
        let b = ranked(vec![var.clone(), int.clone()]);
        assert!(!spec_dominates(&a, &b) && !spec_dominates(&b, &a));
        assert_eq!(most_specific(&[a, b]), None, "no winner is an ambiguity");
        assert_eq!(most_specific(&[concrete.clone(), half]), Some(0));
        assert_eq!(most_specific(&[concrete]), Some(0));
    }

    /// [fn-overload-rank] With the slots equal, a **fixed** parameter list
    /// beats a variadic one — which is what lets `List()` pick the
    /// no-argument overload over `List(...elems)`.
    #[test]
    fn fixed_beats_variadic() {
        let empty_fixed = RankedCandidate {
            patterns: vec![],
            variadic: false,
        };
        let empty_variadic = RankedCandidate {
            patterns: vec![],
            variadic: true,
        };
        assert!(spec_dominates(&empty_fixed, &empty_variadic));
        assert!(!spec_dominates(&empty_variadic, &empty_fixed));
        assert_eq!(most_specific(&[empty_variadic, empty_fixed]), Some(1));
    }
    /// [fn-effects] The two rules an effect claim does *not* share with an
    /// ordinary qualifier: it is never dropped, and its variance is inverted —
    /// a producer performing fewer effects fits where more are expected.
    #[test]
    fn an_effect_claim_never_drops_and_inverts() {
        let iter = Ty::named_plain("Iter".to_string(), vec![Ty::named_plain("Int".to_string(), vec![])]);
        let claimed = iter.clone().qualify(vec![Qual::effect("Logger", vec![])]);
        assert!(is_subtype(&iter, &claimed), "pure fits a claiming position");
        assert!(!is_subtype(&claimed, &iter), "a claim does not drop");
    }

    /// [fn-erased-variance] A fn value's parameter may lack an erased
    /// qualifier the fn type's has, at the top level of a non-union base, and
    /// nowhere else: not `Mut`, not the reverse direction, not inside a type
    /// argument, not across a union — and `compatible` stays exact.
    #[test]
    fn a_fn_value_fits_contravariantly_in_erased_qualifiers_only() {
        let fn_of = |p: Ty| Ty::Fn {
            params: vec![p],
            ret: Box::new(Ty::named("Str")),
            contract: None,
            effects: vec![],
        };
        let list = Ty::named_plain("List".to_string(), vec![Ty::named("Int")]);
        let ne = |t: &Ty| t.clone().qualify(vec![Qual::plain("NonEmpty", vec![])]);
        let mutq = |t: &Ty| t.clone().qualify(vec![Qual::plain("Mut", vec![])]);
        let (plain, claimed) = (fn_of(list.clone()), fn_of(ne(&list)));
        assert!(is_subtype(&plain, &claimed), "a value asking less fits");
        assert!(!is_subtype(&claimed, &plain), "a value asking more does not");
        assert!(!compatible(&plain, &claimed), "type arguments stay invariant");
        assert!(!is_subtype(&plain, &fn_of(mutq(&list))), "`Mut` is rendered");
        assert!(is_subtype(&fn_of(mutq(&list)), &fn_of(ne(&mutq(&list)))), "`Mut` kept, claim dropped");
        assert!(!is_subtype(&plain, &fn_of(ne(&mutq(&list)))), "`Mut` still required");
        let nested = |t: Ty| Ty::named_plain("List".to_string(), vec![t]);
        assert!(!is_subtype(&fn_of(nested(list.clone())), &fn_of(nested(ne(&list)))), "not inside a type argument");
        let opt = Ty::anon_union(vec![list.clone(), Ty::none()]);
        assert!(!is_subtype(&fn_of(opt), &plain), "an optional is rendered differently");
    }

    /// [fn-kept-borrow] A fn value's owned parameter reads a `proj` one when
    /// the value keeps it, composing with [fn-erased-variance]; not when it
    /// consumes or mutates it, not across `Mut` or `ref`, not the reverse
    /// direction, and `compatible` stays exact.
    #[test]
    fn a_kept_fn_parameter_reads_a_borrow() {
        let contract = |kept: bool, mutable: bool| {
            Some(vec![FnParamContract { name: Some("s".to_string()), kept, effect: QualEffect::KeepAll, mutable, lent: false }])
        };
        let fn_of = |p: Ty, c: Option<Vec<FnParamContract>>| Ty::Fn { params: vec![p], ret: Box::new(Ty::named("Bool")), contract: c, effects: vec![] };
        let q = |t: &Ty, n: &str| t.clone().qualify(vec![Qual::plain(n, vec![])]);
        let s = Ty::named("Str");
        let view = q(&s, "proj");
        let (owned, borrowed) = (fn_of(s.clone(), None), fn_of(view.clone(), None));
        assert!(is_subtype(&owned, &borrowed), "a kept parameter reads a borrow");
        assert!(is_subtype(&fn_of(s.clone(), contract(true, false)), &borrowed), "kept, written");
        assert!(!is_subtype(&fn_of(s.clone(), contract(false, false)), &borrowed), "a consumed one does not");
        assert!(!is_subtype(&borrowed, &owned), "nor the reverse");
        assert!(!compatible(&owned, &borrowed), "compatible stays exact");
        let list = Ty::named_plain("List".to_string(), vec![s.clone()]);
        assert!(is_subtype(&fn_of(list.clone(), None), &fn_of(q(&q(&list, "NonEmpty"), "proj"), None)), "with an erased claim dropped");
        assert!(!is_subtype(&fn_of(list.clone(), None), &fn_of(q(&q(&list, "Mut"), "proj"), None)), "`Mut` stays invariant");
        assert!(!is_subtype(&fn_of(q(&list, "Mut"), None), &fn_of(q(&q(&list, "Mut"), "proj"), None)), "a `Mut` parameter does not read a view");
        // [platform-proj] A place (a `ref` handle) is read as its value, its
        // `Mut` dropped: a plain parameter is a read-only look at it.
        assert!(is_subtype(&owned, &fn_of(q(&s, "ref"), None)), "a `ref` handle is read");
        assert!(is_subtype(&fn_of(list.clone(), None), &fn_of(q(&q(&list, "Mut"), "ref"), None)), "a writable place, read-only");
        let nested = |t: Ty| Ty::named_plain("List".to_string(), vec![t]);
        assert!(!is_subtype(&fn_of(nested(s.clone()), None), &fn_of(nested(view.clone()), None)), "not inside a type argument");
    }

    fn place(path: &str) -> Ty {
        Ty::ValueRef { path: path.into(), roots: Vec::new(), at: Vec::new() }
    }

    /// `Window<T>(d)`: a rooted struct over `T`, its one root a link to `d`.
    fn window(arg: Ty) -> Ty {
        Ty::Named { name: "Window".into(), roots: vec![Ty::Link(vec![place("d")])], args: vec![arg] }
    }

    /// [proj-type] A rebuild of a nominal type keeps its roots: `map_args`
    /// maps the type arguments only, `map_named` the roots too, and
    /// `named_plain` builds a type with none.
    #[test]
    fn named_rebuilds_carry_roots() {
        let int = Ty::named("Int");
        let to_int = |a: &Ty| if *a == Ty::Var("T".into()) { int.clone() } else { a.clone() };
        let w = window(Ty::Var("T".into()));
        assert_eq!(w.map_args(to_int), window(int.clone()));
        let Ty::Named { roots, .. } = w.map_args(|a| a.clone()) else { unreachable!() };
        assert_eq!(roots, vec![Ty::Link(vec![place("d")])], "map_args keeps the roots");
        let respell = |a: &Ty| match a {
            Ty::Link(rs) => Ty::Link(rs.iter().map(|_| place("e")).collect()),
            other => other.clone(),
        };
        let Ty::Named { roots, args, .. } = w.map_named(respell) else { unreachable!() };
        assert_eq!(roots, vec![Ty::Link(vec![place("e")])], "map_named maps the roots");
        assert_eq!(args, vec![Ty::Var("T".into())]);
        assert_eq!(Ty::named_plain("List", vec![int.clone()]), Ty::Named { name: "List".into(), roots: Vec::new(), args: vec![int] });
        // A struct's roots lead its value block; a key leaves them out.
        assert_eq!(window(Ty::Var("T".into())).to_string(), "Window<T>(d)");
        assert_eq!(window(Ty::Var("T".into())).key_display(), "Window<T>");
    }

    /// [proj-type] A qualifier's links are mapped with its arguments, and the
    /// type-level walkers reach into links, roots and `Ty::Link`.
    #[test]
    fn walkers_reach_links_and_roots() {
        let link = |p: &str| Ty::Link(vec![place(p)]);
        let q = Qual { links: vec![link("xs")], ..Qual::plain("proj", Vec::new()) };
        let mapped = q.map_tys(|a| match a {
            Ty::Link(_) => link("ys"),
            other => other.clone(),
        });
        assert_eq!(mapped.links, vec![link("ys")]);
        assert_eq!(mapped.name, "proj");
        // A rooted variable is a type variable; a root reference is not one.
        assert!(mentions_var(&Ty::RootedVar { name: "It".into(), slot: "i".into() }));
        assert!(!mentions_var(&Ty::RootSlot("r".into())));
        assert!(!mentions_var(&Ty::Link(vec![Ty::RootParam(0)])));
        assert_eq!(Ty::RootedVar { name: "It".into(), slot: "i".into() }.to_string(), "It(?i)");
        assert_eq!(Ty::Link(vec![place("a"), Ty::RootSlot("r".into())]).to_string(), "a | ?r");
    }

    // [fn-type-roots] A fn type's roots naming its own parameters are theirs
    // by index; a call substitutes them, and the type prints them by name.
    #[test]
    fn a_fn_type_names_its_result_s_roots_by_parameter() {
        let pair = |a: Ty, b: Ty| Ty::Named { name: "Pair".into(), roots: vec![Ty::Link(vec![a]), Ty::Link(vec![b])], args: vec![] };
        let arr = Ty::named("Array");
        let contract = |n: &str| FnParamContract { name: Some(n.into()), kept: true, effect: QualEffect::KeepAll, mutable: false, lent: false };
        let written = Ty::Fn { params: vec![arr.clone(), arr.clone()], ret: Box::new(pair(place("xs"), place("ys"))), contract: Some(vec![contract("xs"), contract("ys")]), effects: vec![] };
        let by_index = fn_roots_by_param(&written, &[Some("xs"), Some("ys")]);
        let Ty::Fn { ret, .. } = &by_index else { unreachable!() };
        assert!(ret.same_with_links(&pair(Ty::RootParam(0), Ty::RootParam(1))));
        // Names are spelling: the same type under other names is one.
        let renamed = Ty::Fn { params: vec![arr.clone(), arr.clone()], ret: Box::new(pair(Ty::RootParam(0), Ty::RootParam(1))), contract: Some(vec![contract("a"), contract("b")]), effects: vec![] };
        assert_eq!(by_index, renamed);
        assert!(by_index.same_with_links(&renamed));
        assert_eq!(renamed.to_string(), "(a: Array, b: Array) -> Pair(a, b)");
        // A call substitutes the arguments' places by index.
        let called = subst_root_params(ret, &mut |i| vec![place(["ys", "xs"][i])]);
        assert!(called.same_with_links(&pair(place("ys"), place("xs"))));
        // Unsaid, the struct is rootless.
        let Ty::Named { roots, .. } = subst_root_params(ret, &mut |_| Vec::new()) else { unreachable!() };
        assert!(roots.is_empty());
        // A nested fn type keeps its own parameters.
        let inner = Ty::Fn { params: vec![arr.clone()], ret: Box::new(pair(place("xs"), place("xs"))), contract: Some(vec![contract("xs")]), effects: vec![] };
        let outer = Ty::Fn { params: vec![arr.clone(), arr], ret: Box::new(inner), contract: None, effects: vec![] };
        let Ty::Fn { ret: kept, .. } = fn_roots_by_param(&outer, &[Some("ys"), Some("xs")]) else { unreachable!() };
        let Ty::Fn { ret: nested, .. } = *kept else { unreachable!() };
        assert!(nested.same_with_links(&pair(place("xs"), place("xs"))));
        // A claim names its parameter by name: there the names are the type.
        let idx = |of: &str| Ty::named("Int").qualify(vec![Qual::plain("Idx", vec![place(of)])]);
        let claimed = |p: &str, of: &str| Ty::Fn { params: vec![Ty::named("List"), idx(of)], ret: Box::new(Ty::named("Int")), contract: Some(vec![contract(p), contract("i")]), effects: vec![] };
        assert_ne!(claimed("xs", "xs"), claimed("ys", "xs"));
        // A value whose result's roots are unknown fits no fn type naming
        // them by parameter, inside a type argument too (where `==`, blind
        // to links, sends the relation to `links_fit`).
        let rooted = |links: Vec<Ty>| Ty::Fn { params: vec![Ty::named("Array")], ret: Box::new(Ty::named("Str").qualify(vec![Qual { name: "proj".into(), args: vec![], links, effect: false }])), contract: Some(vec![contract("x")]), effects: vec![] };
        let (known, unknown) = (rooted(vec![Ty::Link(vec![Ty::RootParam(0)])]), rooted(Vec::new()));
        let list = |f: Ty| Ty::named_plain("List", vec![f]);
        assert!(is_subtype(&known, &known));
        assert!(!is_subtype(&unknown, &known));
        assert!(is_subtype(&list(known.clone()), &list(known.clone())));
        assert!(!is_subtype(&list(unknown.clone()), &list(known.clone())));
        // Invariant there, both ways.
        assert!(!is_subtype(&list(known), &list(unknown)));
    }

    fn proj_over(base: Ty, name: &str, roots: &[&str]) -> Ty {
        let links = if roots.is_empty() { Vec::new() } else { vec![Ty::Link(roots.iter().map(|r| place(r)).collect())] };
        base.qualify(vec![Qual { links, ..Qual::plain(name, Vec::new()) }])
    }

    fn links_of(t: &Ty) -> Vec<Ty> {
        t.quals().iter().find(|q| is_proj_name(&q.name)).map(|q| q.links.clone()).unwrap_or_default()
    }

    /// [proj-type] `==` and `Hash` read a projection's links
    /// (`Str in a` is not `Str in b`, nor `Str in (a | None)`);
    /// [`same_but_links`] sets them aside.
    #[test]
    fn equality_reads_a_projections_links() {
        use std::collections::HashSet;
        let a = proj_over(Ty::named("Str"), "proj", &["a"]);
        let b = proj_over(Ty::named("Str"), "proj", &["b"]);
        assert_ne!(a, b);
        assert!(same_but_links(&a, &b));
        assert!(!a.same_with_links(&b));
        assert!(a.same_with_links(&a.clone()));
        let set: HashSet<Ty> = [a.clone(), b.clone(), a.clone()].into_iter().collect();
        assert_eq!(set.len(), 2);
        assert_eq!(window(Ty::named("Int")), Ty::named_plain("Window", vec![Ty::named("Int")]));
        assert!(same_repr(&a, &b));
    }

    /// [proj-type] One projection qualifier per type: two merge, the outer
    /// links first, named `ref` if either was; the chain collapses onto an
    /// inner real root; `None` roots drop, and a projection of only `None`
    /// is none; a Copy scalar drops the projection with its links.
    #[test]
    fn qualify_merges_and_normalizes_projections() {
        let inner = proj_over(Ty::named("Player"), "ref", &["squad"]);
        let outer = proj_over(inner, "proj", &["hurt"]);
        let projs: Vec<&Qual> = outer.quals().iter().filter(|q| is_proj_name(&q.name)).collect();
        assert_eq!(projs.len(), 1);
        assert_eq!(projs[0].name, "ref");
        assert_eq!(links_of(&outer), vec![Ty::Link(vec![place("squad")])], "collapsed onto the inner root");
        assert_eq!(outer.to_string(), "Player in squad");
        // Over a slot the chain stays two links, outermost first.
        let slotted = Ty::named("T").qualify(vec![Qual { links: vec![Ty::Link(vec![Ty::RootSlot("r".into())])], ..Qual::plain("proj", Vec::new()) }]);
        let chain = proj_over(slotted, "proj", &["list"]);
        assert_eq!(chain.to_string(), "T in ?r & list");
        assert!(chain.one_proj_qual());
        // `None` is no place: a projection of `None` alone is no projection;
        // beside a place it stays, last, the value owned on some path
        // [proj-mixed], and no reader of the link's places sees it.
        assert_eq!(proj_over(Ty::named("Str"), "proj", &["None"]), Ty::named("Str"));
        let mixed = proj_over(Ty::named("Str"), "proj", &["None", "xs", "xs"]);
        assert_eq!(links_of(&mixed), vec![Ty::Link(vec![place("xs"), none_root()])]);
        assert_eq!(link_roots(&links_of(&mixed)[0]), &[place("xs")]);
        assert!(mixed.may_own() && mixed.to_string() == "Str in (xs | None)");
        // A rootless projection stays one, and a merge with one is rootless.
        assert!(proj_over(Ty::named("Str"), "proj", &[]).is_proj());
        let over_rootless = proj_over(proj_over(Ty::named("Str"), "proj", &[]), "proj", &["list"]);
        assert!(over_rootless.is_proj() && links_of(&over_rootless).is_empty());
        assert_eq!(proj_over(Ty::named("Int"), "proj", &["xs"]), Ty::named("Int"));
    }

    /// [proj-type] A union's arms one but for their links are one arm, its
    /// links joined; a mixed projection and owned value stay two arms.
    #[test]
    fn union_arms_join_their_links() {
        let a = proj_over(Ty::named("Str"), "proj", &["a"]);
        let b = proj_over(Ty::named("Str"), "proj", &["b"]);
        let joined = Ty::union_of(vec![a.clone(), b.clone()]);
        assert_eq!(joined.to_string(), "Str in (a | b)");
        let optional = Ty::union_of(vec![a.clone(), Ty::none(), b]);
        assert_eq!(optional.to_string(), "(Str in (a | b))?");
        // [proj-mixed] A projection joined with an owned value of its type is
        // one projection whose roots hold `None`, either order.
        let mixed = Ty::union_of(vec![a.clone(), Ty::named("Str")]);
        assert_eq!(mixed.to_string(), "Str in (a | None)");
        assert_eq!(Ty::union_of(vec![Ty::named("Str"), a.clone()]), mixed);
        assert!(is_subtype(&Ty::named("Str"), &mixed) && is_subtype(&a, &mixed));
        assert!(!is_subtype(&mixed, &a) && !is_subtype(&mixed, &Ty::named("Str")));
        assert_eq!(Ty::union_of(vec![mixed.clone(), proj_over(Ty::named("Str"), "proj", &["b"])]).to_string(), "Str in (a | b | None)");
        // Nested, in a type argument and a struct's roots.
        let la = Ty::named_plain("List", vec![a]);
        let lb = Ty::named_plain("List", vec![proj_over(Ty::named("Str"), "proj", &["c"])]);
        assert_eq!(Ty::union_of(vec![la, lb]).to_string(), "List<Str in (a | c)>");
        let we = Ty::Named { name: "Window".into(), roots: vec![Ty::Link(vec![place("e")])], args: vec![Ty::named("Int")] };
        assert_eq!(Ty::union_of(vec![window(Ty::named("Int")), we]).to_string(), "Window<Int>(d | e)");
        // A rootless arm keeps the join rootless.
        let rootless = proj_over(Ty::named("Str"), "proj", &[]);
        assert!(links_of(&Ty::union_of(vec![rootless, proj_over(Ty::named("Str"), "proj", &["a"])])).is_empty());
    }

    /// [proj-type] A qualified value's projection prints bracketed, as it
    /// is written and parses back: `Good (Mut Player in squad)`, `Mut`
    /// inside the bracket, every other qualifier before it.
    #[test]
    fn a_qualified_projection_prints_bracketed() {
        let mut_player = Ty::named("Player").qualify(vec![Qual::plain("Mut", Vec::new())]);
        let placed = proj_over(mut_player, "proj", &["squad"]);
        assert_eq!(placed.to_string(), "Mut Player in squad");
        let emitted = placed.clone().qualify(vec![Qual::plain("Good", Vec::new())]);
        assert_eq!(emitted.to_string(), "Good (Mut Player in squad)");
        let step = Ty::union_of(vec![emitted, Ty::named("Done")]);
        assert_eq!(step.to_string(), "Good (Mut Player in squad) | Done");
        let plain = proj_over(Ty::named("Str"), "proj", &["e"]).qualify(vec![Qual::plain("Good", Vec::new())]);
        assert_eq!(plain.to_string(), "Good (Str in e)");
    }

    /// [proj-type] The roots of a type are every root reference in it, once.
    #[test]
    fn roots_of_reads_links_and_struct_roots() {
        let t = Ty::named_plain("List", vec![proj_over(window(Ty::named("Int")), "proj", &["xs", "d"])]);
        assert_eq!(t.roots_of(), vec![place("xs"), place("d")]);
        assert!(Ty::named("Str").roots_of().is_empty());
        assert_eq!(Ty::RootedVar { name: "It".into(), slot: "i".into() }.roots_of(), vec![Ty::RootSlot("i".into())]);
        assert_eq!(t.key_display(), "List<proj Window<Int>>");
    }

    /// [proj-type] A writable projection is invariant, a read-only one
    /// covariant; links widen (`X in a <: X in (a | b)`) and nothing else.
    #[test]
    fn writable_projections_are_invariant() {
        let ok = |t: Ty| t.qualify(vec![Qual::plain("Ok", Vec::new())]);
        let mutable = |t: Ty| t.qualify(vec![Qual::plain("Mut", Vec::new())]);
        let w_ok = proj_over(mutable(ok(Ty::named("Str"))), "proj", &["b"]);
        let w = proj_over(mutable(Ty::named("Str")), "proj", &["b"]);
        assert!(!is_subtype(&w_ok, &w), "a write through `Mut Str in _` could store a non-`Ok` value");
        assert!(is_subtype(&w, &w.clone()));
        let r_ok = proj_over(ok(Ty::named("Str")), "proj", &["b"]);
        let r = proj_over(Ty::named("Str"), "proj", &["b"]);
        assert!(is_subtype(&r_ok, &r));
        assert!(is_subtype(&w, &r), "a writable place is read where a read-only one is wanted");
    }

    /// [proj-type] Links count in the relations (design §3.9): a link widens
    /// to one naming more roots, never the reverse, never to other roots; a
    /// type argument is invariant; a rootless projection is open: fitted by
    /// any links, fitting none; `same_type` reads links and `same_shape` does not; overloads
    /// do not rank on links.
    #[test]
    fn relations_read_links() {
        let s = || Ty::named("Str");
        let a = proj_over(s(), "proj", &["a"]);
        let ab = proj_over(s(), "proj", &["a", "b"]);
        let b = proj_over(s(), "proj", &["b"]);
        let rootless = s().qualify(vec![Qual::plain("proj", Vec::new())]);
        assert!(is_subtype(&a, &ab));
        assert!(!is_subtype(&ab, &a));
        assert!(!is_subtype(&a, &b));
        assert!(is_subtype_but_links(&a, &b));
        // [proj-open] A rootless projection is an open position: any fits
        // it, and it fits nowhere a root is asked.
        assert!(!is_subtype(&rootless, &a) && is_subtype(&a, &rootless));
        let list = |t: Ty| Ty::Named { name: "List".into(), roots: Vec::new(), args: vec![t] };
        assert!(!is_subtype(&list(a.clone()), &list(ab.clone())), "a type argument is invariant");
        assert!(is_subtype(&list(a.clone()), &list(a.clone())));
        assert!(!same_type(&a, &b) && same_shape(&a, &b));
        assert!(same_type(&a, &a.clone()) && !same_type(&a, &rootless));
        assert!(is_subtype(&list(a.clone()), &list(rootless.clone())), "an open type argument takes the roots it meets");
        // [proj-open] Position by position: an open element takes the
        // other's, a rooted one is still compared both ways.
        let c = proj_over(s(), "proj", &["c"]);
        let x = Ty::Tuple(vec![rootless.clone(), ab.clone()]);
        let y = Ty::Tuple(vec![c.clone(), a.clone()]);
        assert!(!links_same(&x, &y) && !is_subtype(&list(y.clone()), &list(x.clone())));
        assert!(links_same(&Ty::Tuple(vec![rootless.clone(), a.clone()]), &y));
        // Arms out of order are not lined up as if they were.
        let int = || Ty::named("Int");
        let u1 = Ty::anon_union(vec![a.clone(), int()]);
        let u2 = Ty::anon_union(vec![int(), b.clone()]);
        assert!(!aligned(&u1, &u2) && !is_subtype(&list(u1.clone()), &list(u2.clone())));
        assert_eq!(spec_cmp(&a, &b), Some(std::cmp::Ordering::Equal), "no overload ranks on links");
        assert_eq!(spec_cmp(&a, &ab), Some(std::cmp::Ordering::Equal));
    }
}

/// [throw] [fn-effects] Whether an entry of a fn type's effect list is
/// `Throw<M>`. It is not a handler the caller threads into the value: a call
/// that may throw needs a delimiter, so a throwing fn value's call is an exit
/// to the innermost `try` (or out of a fn that declares `[Throw<M>]`), as a
/// named callee's is. Every place that turns a fn type's effects into
/// parameters skips it.
pub fn is_throw_effect(t: &Ty) -> bool {
    matches!(t.strip_quals(), Ty::Named { name, .. } if name == crate::THROW_EFFECT)
}

/// [throw] The message type a fn *type* may throw with: `M` for `(n: Int)
/// [Throw<M>] -> T`, `None` for one that cannot throw.
pub fn fn_type_throws(t: &Ty) -> Option<Ty> {
    match t.strip_quals() {
        Ty::Fn { effects, .. } => effects.iter().find(|e| is_throw_effect(e)).map(|e| match e.strip_quals() {
            Ty::Named { args, .. } => args.first().cloned().unwrap_or(Ty::Unknown),
            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => Ty::Unknown,
            _ => Ty::Unknown,
        }),
        Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => None,
        _ => None,
    }
}

/// [throw] [fn-effects] A fn type's effects that are threaded in as leading
/// parameters: every one but `Throw<M>`.
pub fn threaded_effects(effects: &[Ty]) -> Vec<Ty> {
    effects.iter().filter(|e| !is_throw_effect(e)).cloned().collect()
}

/// [str-drop-mut] The type a `Mut` drop leaves: an optional (or any union)
/// drops `Mut` on its arms [proj-opt-slot]; anything else is its base.
pub fn drop_mut_ty(from: &Ty) -> Ty {
    if let Some(set) = from.rebuild_set(|a| a.clone().remove_quals(&["Mut".to_string()].into_iter().collect())) {
        return set;
    }
    match from.union_form() {
        UnionForm::Arms(_) => {
            let m: HashSet<String> = ["Mut".to_string()].into_iter().collect();
            from.map_union_arms(|a| a.clone().remove_quals(&m))
        }
        UnionForm::One(t @ (Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. })) => t.strip_quals().clone(),
        UnionForm::One(t) => t.strip_quals().clone(),
    }
}

/// [qual-retype] [str-drop-mut] Whether `to` is `from` with only its `Mut`
/// dropped (on the type, or on a union's arms): the one qualifier removal
/// that is a conversion rather than a narrowing [ir-coerce].
pub fn drops_only_mut(from: &Ty, to: &Ty) -> bool {
    let m: HashSet<String> = ["Mut".to_string()].into_iter().collect();
    let has_mut = |t: &Ty| t.quals().iter().any(|q| q.name == "Mut") || t.union_arms().is_some_and(|arms| arms.iter().any(|a| a.quals().iter().any(|q| q.name == "Mut")));
    if from == to || !has_mut(from) {
        return false;
    }
    let dropped = match from.union_form() {
        _ if matches!(from, Ty::Subset { .. } | Ty::Free { .. }) => from.rebuild_set(|a| a.clone().remove_quals(&m)).unwrap_or_else(|| from.clone()),
        UnionForm::Arms(_) => from.map_union_arms(|a| a.clone().remove_quals(&m)),
        UnionForm::One(t @ (Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. })) => t.clone().remove_quals(&m),
        UnionForm::One(t) => t.clone().remove_quals(&m),
    };
    &dropped == to
}

/// [union-nominal] [free-union] Whether a value stored as `stored` and read as `logical` was
/// narrowed through an arm into the union its payload holds (a free union's member, a named
/// union arm of the stored one): the IR keeps that payload as a copy of its own type, so the
/// checker's tests and the IR's reads are over `logical`. One rule for both
/// (`Checker::repr_of`, the IR's `expr_subject`).
pub fn narrowed_into_payload(stored: &Ty, logical: &Ty) -> bool {
    let ceiling = |t: &Ty| match t.strip_quals() {
        Ty::Subset { ceiling, .. } => Some(ceiling.clone()),
        _ => None,
    };
    !stored.is_option()
        && ceiling(stored).is_some()
        && match logical.strip_quals() {
            Ty::Free { .. } => true,
            l @ Ty::Subset { .. } => !l.is_option() && ceiling(l) != ceiling(stored),
            _ => false,
        }
}

thread_local! {
    /// [union-recursive] The ceilings whose arms [`Ty::rebuild_set`] is rewriting.
    static REBUILDING: std::cell::RefCell<Vec<Ceiling>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// [union-recursive] Whether `t` holds the union `c` itself (a recursive
/// position), looking through every type that is not a set of its own.
pub fn mentions_ceiling(t: &Ty, c: &Ceiling) -> bool {
    match t {
        Ty::Subset { ceiling, .. } if ceiling == c => true,
        Ty::Subset { ceiling, .. } => ceiling.args.iter().any(|a| mentions_ceiling(a, c)),
        Ty::Free { members, .. } => members.iter().any(|m| mentions_ceiling(m, c)),
        Ty::Named { args, .. } => args.iter().any(|a| mentions_ceiling(a, c)),
        Ty::Qualified { base, .. } => mentions_ceiling(base, c),
        Ty::Tagged { payload, .. } => mentions_ceiling(payload, c),
        Ty::Tuple(xs) => xs.iter().any(|x| mentions_ceiling(x, c)),
        Ty::Inst { view, .. } => view.parts().iter().any(|x| mentions_ceiling(x, c)),
        Ty::Array(x) => mentions_ceiling(x, c),
        Ty::Fn { params, ret, .. } => params.iter().any(|p| mentions_ceiling(p, c)) || mentions_ceiling(ret, c),
        _ => false,
    }
}
