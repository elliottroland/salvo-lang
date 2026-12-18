//! The type model of named unions and free unions, beside the legacy
//! structural union (an instance of no declaration) [union-model]. A [`Ty::Subset`] is a named
//! union or a subset of one, a [`Ty::Free`] a free union. Both read as a
//! legacy union through [`Ty::union_form`] until a package gives a reader
//! their own meaning, and both erase to a positional legacy union at the IR
//! boundary.

use std::fmt;
use std::sync::{Arc, OnceLock};

use crate::types::{Ty, UnionForm, UnionFormOwned};

/// One declared arm of a named union.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ArmDecl {
    /// The arm's tag: the written one, or the last segment of an
    /// auto-tagged arm's type name.
    pub tag: String,
    /// The payload type as declared, over the union's type parameters.
    pub payload: Ty,
    /// The arm carries the `?` mark.
    pub marked: bool,
    /// The arm has no written tag: its tag is its type's name.
    pub auto_tagged: bool,
    /// The module that declares the arm.
    pub home: String,
}

/// What a named union declares, built once where the union is collected.
/// A payload that names the union itself (a recursive union) holds the
/// union's key and arguments, never a copy of this record, so the record is
/// finite and a payload is computed on demand ([`UnionInfo::arm_ty`]).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct UnionInfo {
    pub key: String,
    pub params: Vec<String>,
    pub arms: Vec<ArmDecl>,
    /// The declaration also has a `None` arm, which is not among `arms`: a use is the optional of the ceiling.
    pub none_arm: bool,
}

impl UnionInfo {
    /// [option-arms] Whether this is the declaration of `std.core.option.Option`: its arms read as
    /// `T` and `None` (the arm keyed here reads as its bare payload), so a subset of it reads as
    /// the optional `T | None` and erases to it.
    pub fn is_option(&self) -> bool {
        self.key == salvo_syntax::known::OPTION_TYPE && self.arms.first().is_some_and(|a| a.home == "std.core.option")
    }

    /// Arm `i` as a type, its payload under `args` (one per type parameter):
    /// the payload itself for an auto-tagged arm, the tag over it otherwise.
    pub fn arm_ty(&self, i: usize, args: &[Ty]) -> Ty {
        let decl = &self.arms[i];
        let payload = subst_params(&decl.payload, &self.params, args);
        if decl.auto_tagged || self.is_option() {
            payload
        } else {
            Ty::tagged(decl.tag.clone(), payload)
        }
    }
}

/// [actor-message] The suffix of the key of the named union that is `message[E]`.
pub const MESSAGE_UNION_SUFFIX: &str = "@message";

/// [actor-message] The effect key whose messages the union keyed `key` is, when it is a `message[E]`.
pub fn message_union_effect(key: &str) -> Option<&str> {
    key.strip_suffix(MESSAGE_UNION_SUFFIX)
}

static OPTION_INFO: std::sync::RwLock<Option<Arc<UnionInfo>>> = std::sync::RwLock::new(None);

/// [option-arms] Records the declaration of `std.core.option.Option` as the ceiling every `T?`
/// built from here on is over. The last std read wins, so an edit of `option.sv` in a long-lived
/// process (the LSP) is seen; a type built earlier keeps the record it was built with.
pub fn register_option(info: &Arc<UnionInfo>) {
    let mut cell = OPTION_INFO.write().unwrap_or_else(|e| e.into_inner());
    if cell.as_ref().is_none_or(|old| **old != **info) {
        *cell = Some(info.clone());
    }
}

/// [option-arms] The declaration of `std.core.option.Option`, as the union table read it: the one
/// ceiling every `T?` is over. A program checked without std (a unit test of the type model) gets
/// [`option_without_std`], the record the declaration gives (`option_record_is_the_declarations`
/// holds the two together).
pub fn option_info() -> Arc<UnionInfo> {
    match &*OPTION_INFO.read().unwrap_or_else(|e| e.into_inner()) {
        Some(info) => info.clone(),
        None => option_without_std(),
    }
}

/// [option-arms] The declaration of `std.core.option.Option`, when a program with std was read.
pub fn declared_option() -> Option<Arc<UnionInfo>> {
    OPTION_INFO.read().unwrap_or_else(|e| e.into_inner()).clone()
}

/// [option-arms] The record `type Option<T> = Some T ?| None` in `std.core.option` gives, for a
/// program that has no std to read it from.
pub fn option_without_std() -> Arc<UnionInfo> {
    static INFO: OnceLock<Arc<UnionInfo>> = OnceLock::new();
    INFO.get_or_init(|| {
        let home = "std.core.option".to_string();
        Arc::new(UnionInfo {
            key: salvo_syntax::known::OPTION_TYPE.to_string(),
            params: vec!["T".to_string()],
            arms: vec![
                ArmDecl { tag: salvo_syntax::known::SOME_TAG.to_string(), payload: Ty::Var("T".to_string()), marked: false, auto_tagged: false, home: home.clone() },
                ArmDecl { tag: "None".to_string(), payload: Ty::none(), marked: true, auto_tagged: true, home },
            ],
            none_arm: false,
        })
    })
    .clone()
}

/// [lit-subset] The record of the ceiling `key` made for a set of `n` literals: arm `i` is its
/// parameter `#arm<i>`, the `i`th literal its argument, so the arguments say which literals the
/// ceiling has. One record per key and size, shared.
pub fn literal_info(key: String, n: usize) -> Arc<UnionInfo> {
    static INFOS: OnceLock<std::sync::Mutex<std::collections::HashMap<(String, usize), Arc<UnionInfo>>>> = OnceLock::new();
    let mut infos = INFOS.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner());
    infos
        .entry((key.clone(), n))
        .or_insert_with(|| {
            let params: Vec<String> = (0..n).map(|i| format!("{}{i}", crate::types::REWRITTEN_PARAM)).collect();
            let arms = params
                .iter()
                .map(|p| ArmDecl { tag: String::new(), payload: Ty::Var(p.clone()), marked: false, auto_tagged: true, home: String::new() })
                .collect();
            Arc::new(UnionInfo { key, params, arms, none_arm: false })
        })
        .clone()
}

/// A named union with its arguments: the ceiling every subset of it keeps.
/// Equal by key, parameters and arguments, never by the record's address, so
/// a type held across an edit (the LSP's `CheckCache`) still compares. The
/// parameters tell a declared instantiation from a ceiling `Ty::rebuild_set`
/// made, whose arguments are its arms' payloads.
#[derive(Clone, Debug)]
pub struct Ceiling {
    pub key: String,
    pub args: Vec<Ty>,
    pub info: Arc<UnionInfo>,
    /// [union-narrow-payload] Arms whose payload is written narrower than declared
    /// (`Json.Number Int` over `Number Number`): the arm index and the payload read there, sorted
    /// by index. Part of the ceiling's equality and hash; erased with the ceiling, since the run-time
    /// form of the arm is the declared one.
    pub narrowed: Vec<(usize, Ty)>,
}

impl Ceiling {
    pub fn new(info: Arc<UnionInfo>, args: Vec<Ty>) -> Ceiling {
        Ceiling { key: info.key.clone(), args, info, narrowed: Vec::new() }
    }

    /// [union-narrow-payload] This ceiling with arm `i`'s payload read as `payload`.
    pub fn with_narrowed(&self, i: usize, payload: Ty) -> Ceiling {
        let mut narrowed: Vec<(usize, Ty)> = self.narrowed.iter().filter(|(j, _)| *j != i).cloned().collect();
        narrowed.push((i, payload));
        narrowed.sort_by_key(|(j, _)| *j);
        Ceiling { narrowed, ..self.clone() }
    }

    /// The ceiling as declared, with no arm narrowed: what a backend and the run-time form see.
    pub fn plain(&self) -> Ceiling {
        Ceiling { narrowed: Vec::new(), ..self.clone() }
    }

    /// Arm `i`'s payload as this ceiling reads it: the payload under its tag, or the arm itself
    /// for an auto-tagged one.
    pub fn arm_payload(&self, i: usize) -> Ty {
        match self.arm_ty(i) {
            Ty::Tagged { payload, .. } => *payload,
            other => other,
        }
    }

    /// This ceiling with `f` applied to each argument and each narrowed payload.
    pub fn map_args(&self, mut f: impl FnMut(&Ty) -> Ty) -> Ceiling {
        Ceiling {
            key: self.key.clone(),
            args: self.args.iter().map(&mut f).collect(),
            info: self.info.clone(),
            narrowed: self.narrowed.iter().map(|(i, p)| (*i, f(p))).collect(),
        }
    }

    /// This ceiling's arguments replaced, keeping its narrowed payloads.
    pub fn with_args(&self, args: Vec<Ty>) -> Ceiling {
        Ceiling { args, ..self.clone() }
    }

    /// Arm `i` as a type under this ceiling's arguments. A recursive
    /// position (the union's own name in its payload) reads as the whole
    /// union at the arguments written there [union-recursive].
    pub fn arm_ty(&self, i: usize) -> Ty {
        if let Some((_, payload)) = self.narrowed.iter().find(|(j, _)| *j == i) {
            let decl = &self.info.arms[i];
            return if decl.auto_tagged || self.info.is_option() { payload.clone() } else { Ty::tagged(decl.tag.clone(), payload.clone()) };
        }
        unfold_self(&self.info.arm_ty(i, &self.args), &self.info)
    }
}

impl PartialEq for Ceiling {
    fn eq(&self, other: &Ceiling) -> bool {
        self.key == other.key && self.info.params == other.info.params && self.args == other.args && self.narrowed == other.narrowed
    }
}

impl Eq for Ceiling {}

impl std::hash::Hash for Ceiling {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.key.hash(state);
        self.info.params.hash(state);
        self.args.hash(state);
        self.narrowed.hash(state);
    }
}

/// The arms of a ceiling a subset holds, as sorted indices into
/// [`UnionInfo::arms`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ArmSet(Vec<usize>);

impl ArmSet {
    /// Every arm of a union of `n` arms: the whole ceiling.
    pub fn all(n: usize) -> ArmSet {
        ArmSet((0..n).collect())
    }

    /// The given arms, sorted and without repeats.
    pub fn of(mut arms: Vec<usize>) -> ArmSet {
        arms.sort_unstable();
        arms.dedup();
        ArmSet(arms)
    }

    pub fn contains(&self, arm: usize) -> bool {
        self.0.binary_search(&arm).is_ok()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = usize> + '_ {
        self.0.iter().copied()
    }
}

/// What a [`Ty::Subset`], [`Ty::Free`] or instance reads as: the arms of its union, or the one type
/// it is (a one-arm set reads as its arm).
#[derive(Clone, Debug)]
pub enum View {
    Arms(Vec<Ty>),
    One(Ty),
}

impl View {
    pub fn form(&self) -> UnionForm<'_> {
        match self {
            View::Arms(arms) => UnionForm::Arms(arms),
            View::One(t) => UnionForm::One(t),
        }
    }
}

impl From<View> for UnionFormOwned {
    fn from(v: View) -> UnionFormOwned {
        match v {
            View::Arms(arms) => UnionFormOwned::Arms(arms),
            View::One(t) => UnionFormOwned::One(t),
        }
    }
}

impl From<UnionFormOwned> for View {
    fn from(f: UnionFormOwned) -> View {
        match f {
            UnionFormOwned::Arms(arms) => View::Arms(arms),
            UnionFormOwned::One(t) => View::One(t),
        }
    }
}

/// The legacy union a [`Ty::Subset`] or [`Ty::Free`] reads as, computed on
/// first use and shared by its clones. It is a function of the type's other
/// fields, so it takes no part in equality or hashing.
#[derive(Clone, Default)]
pub struct ViewCell(Arc<(OnceLock<View>, OnceLock<Option<View>>, OnceLock<Ty>, OnceLock<Option<Ty>>)>);

impl ViewCell {
    /// The view as a type (the anonymous set of its arms), a reader's cache, built once.
    pub fn ty_or_init(&self, f: impl FnOnce() -> Ty) -> &Ty {
        self.0 .2.get_or_init(f)
    }

    /// [union-unwrap] The one arm a one-arm set holds, when its view is that arm's own arms (the
    /// arm is a named union): built once, for a reader that steps into the arm.
    pub fn arm_or_init(&self, f: impl FnOnce() -> Option<Ty>) -> Option<&Ty> {
        self.0 .3.get_or_init(f).as_ref()
    }

    pub fn get_or_init(&self, f: impl FnOnce() -> View) -> &View {
        self.0 .0.get_or_init(f)
    }

    /// [union-recursive] The view a walker reads ([`Ty::walk_form`]), when it is not the
    /// reader's: `None` for a union that does not name itself.
    pub fn walk_or_init(&self, f: impl FnOnce() -> Option<View>) -> Option<&View> {
        self.0 .1.get_or_init(f).as_ref()
    }
}

impl fmt::Debug for ViewCell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("..")
    }
}

impl PartialEq for ViewCell {
    fn eq(&self, _: &ViewCell) -> bool {
        true
    }
}

impl Eq for ViewCell {}

impl std::hash::Hash for ViewCell {
    fn hash<H: std::hash::Hasher>(&self, _: &mut H) {}
}

/// `ty` with each type parameter in `params` replaced by the argument at the
/// same position; a parameter without an argument stays.
fn subst_params(ty: &Ty, params: &[String], args: &[Ty]) -> Ty {
    if params.is_empty() {
        return ty.clone();
    }
    let rec = |t: &Ty| subst_params(t, params, args);
    match ty {
        Ty::Var(name) | Ty::RootedVar { name, .. } => match params.iter().position(|p| p == name).and_then(|i| args.get(i)) {
            Some(arg) => arg.clone(),
            None => ty.clone(),
        },
        Ty::Named { name, roots, args: xs } => Ty::Named { name: name.clone(), roots: roots.clone(), args: xs.iter().map(rec).collect() },
        Ty::Qualified { quals, base } => Ty::Qualified { quals: quals.clone(), base: Box::new(rec(base)) },
        Ty::Tagged { tag, payload } => Ty::tagged(tag.clone(), rec(payload)),
        Ty::Inst { .. } if ty.is_anon_set() => ty.map_union_arms(rec),
        Ty::Tuple(xs) => Ty::Tuple(xs.iter().map(rec).collect()),
        Ty::Array(x) => Ty::Array(Box::new(rec(x))),
        Ty::Fn { params: ps, ret, contract, effects } => Ty::Fn {
            params: ps.iter().map(rec).collect(),
            ret: Box::new(rec(ret)),
            contract: contract.clone(),
            effects: effects.iter().map(rec).collect(),
        },
        Ty::Subset { ceiling, arms, .. } => Ty::subset(ceiling.map_args(rec), arms.clone()),
        Ty::Free { members, .. } => Ty::free_of(members.iter().map(rec).collect()),
        _ => ty.clone(),
    }
}

impl UnionInfo {
    /// [union-recursive] Whether a payload names the union itself.
    pub fn is_recursive(&self) -> bool {
        fn names(t: &Ty, key: &str) -> bool {
            match t {
                Ty::Named { name, args, .. } => name == key || args.iter().any(|a| names(a, key)),
                Ty::Qualified { base, .. } => names(base, key),
                Ty::Tagged { payload, .. } => names(payload, key),
                Ty::Tuple(xs) => xs.iter().any(|x| names(x, key)),
                Ty::Inst { view, .. } => view.parts().iter().any(|x| names(x, key)),
                Ty::Array(x) => names(x, key),
                Ty::Fn { params, ret, .. } => params.iter().any(|p| names(p, key)) || names(ret, key),
                Ty::Subset { ceiling, .. } => ceiling.args.iter().any(|a| names(a, key)),
                Ty::Free { members, .. } => members.iter().any(|m| names(m, key)),
                _ => false,
            }
        }
        self.arms.iter().any(|a| names(&a.payload, &self.key))
    }
}

/// [union-recursive] `ty` with every reference to the union `info` declares
/// (a `Ty::Named` of its key, as the declaration's own payloads hold it) read
/// as the whole union at that reference's arguments: one level, so the
/// record stays finite and each further level unfolds on demand.
pub fn unfold_self(ty: &Ty, info: &Arc<UnionInfo>) -> Ty {
    let rec = |t: &Ty| unfold_self(t, info);
    match ty {
        Ty::Named { name, roots, args } if *name == info.key && roots.is_empty() && args.len() == info.params.len() => {
            Ty::subset(Ceiling::new(info.clone(), args.iter().map(rec).collect()), ArmSet::all(info.arms.len()))
        }
        Ty::Named { name, roots, args } => Ty::Named { name: name.clone(), roots: roots.clone(), args: args.iter().map(rec).collect() },
        Ty::Qualified { quals, base } => Ty::Qualified { quals: quals.clone(), base: Box::new(rec(base)) },
        Ty::Tagged { tag, payload } => Ty::tagged(tag.clone(), rec(payload)),
        Ty::Inst { .. } if ty.is_anon_set() => ty.map_union_arms(rec),
        Ty::Tuple(xs) => Ty::Tuple(xs.iter().map(rec).collect()),
        Ty::Array(x) => Ty::Array(Box::new(rec(x))),
        Ty::Fn { params, ret, contract, effects } => Ty::Fn { params: params.iter().map(rec).collect(), ret: Box::new(rec(ret)), contract: contract.clone(), effects: effects.iter().map(rec).collect() },
        Ty::Subset { ceiling, arms, .. } => Ty::subset(ceiling.map_args(rec), arms.clone()),
        Ty::Free { members, .. } => Ty::free_of(members.iter().map(rec).collect()),
        _ => ty.clone(),
    }
}

/// The sort key of a free union's member: its qualified name as written
/// (the named-unions design record 6.3).
pub fn member_key(ty: &Ty) -> String {
    match ty {
        // Two types of one written name (declared in two modules) keep one order.
        Ty::Named { name, .. } => format!("{ty}\0{name}"),
        Ty::Subset { ceiling, .. } => format!("{ty}\0{}", ceiling.key),
        other => other.to_string(),
    }
}

/// Matches `template` (an arm over the union's type parameters `params`)
/// against the `actual` arm, binding each parameter it meets in `bound`.
/// `false` when the arm is not an instance of the template or a parameter
/// is bound two ways.
pub fn bind_params(template: &Ty, actual: &Ty, params: &[String], bound: &mut [Option<Ty>]) -> bool {
    let each = |xs: &[Ty], ys: &[Ty], bound: &mut [Option<Ty>]| xs.len() == ys.len() && xs.iter().zip(ys).all(|(x, y)| bind_params(x, y, params, bound));
    match (template, actual) {
        (Ty::Var(name), _) => match params.iter().position(|p| p == name) {
            Some(i) => match &bound[i] {
                Some(prior) => prior == actual,
                None => {
                    bound[i] = Some(actual.clone());
                    true
                }
            },
            None => template == actual,
        },
        (Ty::Named { name: a, roots: ra, args: xs }, Ty::Named { name: b, roots: rb, args: ys }) => a == b && ra == rb && each(xs, ys, bound),
        (Ty::Tagged { tag: a, payload: x }, Ty::Tagged { tag: b, payload: y }) => a == b && bind_params(x, y, params, bound),
        // [union-set] A claimed arm and an arm whose payload is a union instance bind through
        // their claims and the instance's arguments (`Good Both<T, S>` from `Good Both<Int, Str>`).
        (Ty::Qualified { quals: qa, base: x }, Ty::Qualified { quals: qb, base: y }) => qa == qb && bind_params(x, y, params, bound),
        (Ty::Subset { ceiling: a, arms: sa, .. }, Ty::Subset { ceiling: b, arms: sb, .. }) => a.key == b.key && sa == sb && each(&a.args, &b.args, bound),
        (Ty::Tuple(xs), Ty::Tuple(ys)) => each(xs, ys, bound),
        (Ty::Array(x), Ty::Array(y)) => bind_params(x, y, params, bound),
        (Ty::Fn { params: ps, ret: r, .. }, Ty::Fn { params: qs, ret: s, .. }) => each(ps, qs, bound) && bind_params(r, s, params, bound),
        _ => template == actual,
    }
}

/// [union-join] A declared union visible where values are joined: its name there, its ceiling, and
/// whether it has a row (found only by an expected type, which says what the row holds).
#[derive(Debug, Clone)]
pub struct JoinCeiling {
    pub name: String,
    pub info: Arc<UnionInfo>,
    pub row: bool,
}

/// [union-join] The subsets of the declared unions among `ceilings` that hold every value of
/// `arms`, one per union: each value takes one arm (an arm that is a bare type variable last), and
/// every type parameter is bound. `expected` is the key of the union written for the value, the one
/// a row union is found by, and the one where several values may enter one arm that is a named union
/// (`Int` and `Long` into the `Number` of `Text Str | Number | Null`).
pub fn ceilings_holding(arms: &[Ty], ceilings: &[JoinCeiling], expected: Option<&str>) -> Vec<(String, Ty)> {
    let mut found: Vec<(String, Ty)> = Vec::new();
    for c in ceilings {
        let info = &c.info;
        let expects_it = expected == Some(info.key.as_str());
        if c.row && !expects_it {
            continue;
        }
        let vars: Vec<Ty> = info.params.iter().map(|p| Ty::Var(p.clone())).collect();
        let mut bound: Vec<Option<Ty>> = vec![None; info.params.len()];
        let mut used: Vec<usize> = Vec::new();
        let arm_ty = |i: usize| unfold_self(&info.arm_ty(i, &vars), info);
        let mut order: Vec<usize> = (0..info.arms.len()).collect();
        order.sort_by_key(|&i| matches!(info.arm_ty(i, &vars).untag(), Ty::Var(_)));
        let holds = arms.iter().all(|a| {
            order.iter().copied().any(|i| {
                let mut trial = bound.clone();
                let nested = |arm: &Ty| expects_it && arm.is_set() && !crate::types::mentions_var(arm) && crate::types::converts_into(a, arm);
                let fits = (!used.contains(&i) || (expects_it && arm_ty(i).is_set())) && (bind_params(&arm_ty(i), a, &info.params, &mut trial) || nested(&arm_ty(i)));
                if fits {
                    bound = trial;
                    if !used.contains(&i) {
                        used.push(i);
                    }
                }
                fits
            })
        });
        if !holds || bound.iter().any(Option::is_none) {
            continue;
        }
        let args: Vec<Ty> = bound.into_iter().flatten().collect();
        found.push((c.name.clone(), Ty::subset(Ceiling::new(info.clone(), args), ArmSet::of(used))));
    }
    found
}

thread_local! {
    /// [type-union-join] The unions visible where the checker is unifying a call's arguments, so a
    /// type variable bound by two values no union holds yet (`Good 1` and `Bad "x"`) joins to the
    /// one that holds them, as an `if` over them does.
    static JOIN_CEILINGS: std::cell::RefCell<Option<std::rc::Rc<Vec<JoinCeiling>>>> = const { std::cell::RefCell::new(None) };
}

/// [type-union-join] Runs `f` with `ceilings` as the unions [`join_in_visible`] looks in.
pub fn with_join_ceilings<R>(ceilings: std::rc::Rc<Vec<JoinCeiling>>, f: impl FnOnce() -> R) -> R {
    let saved = JOIN_CEILINGS.with(|c| c.replace(Some(ceilings)));
    struct Restore(Option<std::rc::Rc<Vec<JoinCeiling>>>);
    impl Drop for Restore {
        fn drop(&mut self) {
            let saved = self.0.take();
            JOIN_CEILINGS.with(|c| *c.borrow_mut() = saved);
        }
    }
    let _restore = Restore(saved);
    f()
}

/// [type-union-join] The one union of the visible ones ([`with_join_ceilings`]) that holds both
/// values, or `None` (none, several, or none set).
pub fn join_in_visible(a: &Ty, b: &Ty) -> Option<Ty> {
    let ceilings = JOIN_CEILINGS.with(|c| c.borrow().clone())?;
    let mut found = ceilings_holding(&[a.clone(), b.clone()], &ceilings, None);
    (found.len() == 1).then(|| found.remove(0).1)
}
