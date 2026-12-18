//! [ir-union-tables] The IR's tables of named-union instances and free-union
//! member sets. They record what the checker's `Ty::Subset` and `Ty::Free`
//! said before `erase` lowered them to positional unions: the arms with their
//! tags, payloads and marks, whether the union is recursive, and whether its
//! representation must stay positional (`positional_only`). A backend reads
//! them; the positional types still carry the values until N13a1/N14a.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use crate::types::{is_proj_name, InstView, Ty, UnionFormOwned};
use crate::union_model::Ceiling;

/// One arm of a named union instance.
#[derive(Clone, Debug, PartialEq)]
pub struct IrArm {
    pub tag: String,
    /// The payload under the instance's arguments, erased.
    pub payload: Ty,
    /// The arm carries the `?` mark.
    pub marked: bool,
    /// The payload is `None` (a tag with no value).
    pub unit: bool,
    /// [lit-subset] The arm is an untagged literal of the declaration (`"x"` in `Mixed = "x" | Fst
    /// Int`), tagged by its value: at run time it is its base's arm, shared with that base's other
    /// literals. A tag over a literal (`Good "a"`) is no such arm.
    pub literal: bool,
}

/// A named union instance: the declaration under its arguments. A subset
/// shares its ceiling's table (T4).
#[derive(Clone, Debug, PartialEq)]
pub struct IrUnion {
    /// The declaration's key.
    pub key: String,
    /// The instance, as written (`Result<Int, A | B>`).
    pub name: String,
    pub args: Vec<Ty>,
    pub arms: Vec<IrArm>,
    /// The declaration's type parameters, and each arm's payload over them
    /// (erased, in arm order, e.g. `T`, `E` for `Result`): what a backend that
    /// declares one generic type per union needs.
    pub params: Vec<String>,
    pub decl_payloads: Vec<Ty>,
    /// An arm's payload names the union itself.
    pub recursive: bool,
    /// The instance stays a positional `UnionN` on Rust (it reaches `Mut`, a
    /// lend or a host signature, directly or through a union that does).
    pub positional_only: bool,
    /// An arm holds its payload lent (`Mut P`, `proj P`): a mixed or projection-rooted union (not an `Option`).
    pub borrowed: bool,
    /// The union is std's `Option` (`UnionInfo::is_option`, keyed by its declaration): a backend spells it as
    /// its own optional, never as a declared union.
    pub option: bool,
    /// The declaration itself writes an arm lent (`View (Str in l)`, `Mut
    /// P`), whatever its arguments: `borrowed` for every instance.
    pub decl_borrowed: bool,
}

/// A free union: its members in canonical order.
#[derive(Clone, Debug, PartialEq)]
pub struct IrFreeUnion {
    pub members: Vec<Ty>,
    /// [union-set] A structural union of several arms the checker built (no `Ty::Free`): a named
    /// union with the same arms is what they mean.
    pub structural: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UnionTables {
    pub unions: Vec<IrUnion>,
    pub free: Vec<IrFreeUnion>,
}

impl UnionTables {
    pub fn is_empty(&self) -> bool {
        self.unions.is_empty() && self.free.is_empty()
    }

    /// The table of the instance of `key` whose written name is `name`.
    pub fn union_named(&self, name: &str) -> Option<&IrUnion> {
        self.unions.iter().find(|u| u.name == name)
    }

    /// The instances that must stay positional.
    pub fn positional_only(&self) -> impl Iterator<Item = &IrUnion> {
        self.unions.iter().filter(|u| u.positional_only)
    }
}

#[derive(Default)]
struct Collector {
    /// By [`instance_key`]: ceilings one but for their roots are one instance.
    index: HashMap<String, usize>,
    unions: Vec<IrUnion>,
    edges: Vec<(usize, usize)>,
    flagged: HashSet<usize>,
    free: Vec<IrFreeUnion>,
    free_seen: HashSet<Vec<String>>,
    parents: Vec<usize>,
    lent: u32,
}

thread_local! {
    static COLLECT: RefCell<Option<Collector>> = const { RefCell::new(None) };
}

/// Starts collecting the unions `erase` lowers on this thread.
pub fn begin() {
    COLLECT.with(|c| *c.borrow_mut() = Some(Collector::default()));
}

/// Stops collecting and answers the tables, with `positional_only` closed over
/// payloads: an arm's payload union of a positional union is positional too.
pub fn finish() -> UnionTables {
    let Some(mut c) = COLLECT.with(|c| c.borrow_mut().take()) else { return UnionTables::default() };
    let mut flagged = std::mem::take(&mut c.flagged);
    loop {
        let before = flagged.len();
        for &(parent, child) in &c.edges {
            if flagged.contains(&parent) {
                flagged.insert(child);
            }
        }
        if flagged.len() == before {
            break;
        }
    }
    // [union-recursive] A recursive union has no positional form (its view would not end):
    // it keeps its declaration's representation wherever it is lent.
    for i in flagged {
        c.unions[i].positional_only = !c.unions[i].recursive;
    }
    // Ceilings that differ only in what erasure drops (roots, claims) are one instance.
    let mut unions: Vec<IrUnion> = Vec::new();
    for u in c.unions {
        match unions.iter_mut().find(|x| x.name == u.name && x.key == u.key) {
            Some(x) => {
                x.positional_only |= u.positional_only;
                x.borrowed |= u.borrowed;
            }
            None => unions.push(u),
        }
    }
    // A set that is also a free union's is that free union's.
    let mut free: Vec<IrFreeUnion> = Vec::new();
    for f in c.free {
        match free.iter_mut().find(|x| x.members == f.members) {
            Some(x) => x.structural &= f.structural,
            None => free.push(f),
        }
    }
    UnionTables { unions, free }
}

/// Runs `f` with every union it erases counted as lent: under `Mut`, a
/// projection, or a host signature.
pub fn lent<R>(f: impl FnOnce() -> R) -> R {
    struct Guard;
    impl Drop for Guard {
        fn drop(&mut self) {
            COLLECT.with(|c| {
                if let Some(c) = c.borrow_mut().as_mut() {
                    c.lent -= 1;
                }
            });
        }
    }
    COLLECT.with(|c| {
        if let Some(c) = c.borrow_mut().as_mut() {
            c.lent += 1;
        }
    });
    let _guard = Guard;
    f()
}

/// Runs `f` with nothing recorded: erasing a type a second time, for its
/// shape only.
pub fn quiet<R>(f: impl FnOnce() -> R) -> R {
    let held = COLLECT.with(|c| c.borrow_mut().take());
    let r = f();
    COLLECT.with(|c| *c.borrow_mut() = held);
    r
}

/// [free-union] A free union's member that is a whole union of one arm (`type Code = Num Int`), as
/// the instance of its declaration over its erased payload: `Ty::Inst { key, args, view: payload }`.
fn one_arm_member(m: &Ty) -> Option<Ty> {
    let Ty::Subset { ceiling, arms, .. } = m.strip_quals() else { return None };
    if ceiling.info.arms.len() != 1 || arms.len() != 1 || ceiling.info.is_option() {
        return None;
    }
    let args = ceiling.args.iter().map(super::build::erased::erase).collect();
    Some(Ty::inst(ceiling.key.clone(), args, super::build::erased::erase(m)))
}

/// [free-union] [union-wire] The declaration a union's arm is a member by, and its type
/// arguments: the whole union of one arm (`Count§main` of `type Count = Num Int`) the erased arm
/// is marked with, its payload carrying no identity of its own. A claim's or a tag's mark names
/// no such union.
pub fn member_decl<'t>(arm: &'t Ty, tables: &UnionTables) -> Option<(&'t str, &'t [Ty])> {
    let Ty::Qualified { quals, .. } = arm else { return None };
    quals
        .iter()
        .find(|q| !q.effect && q.links.is_empty() && tables.unions.iter().any(|u| u.key == q.name && u.arms.len() == 1 && !u.option))
        .map(|q| (q.name.as_str(), q.args.as_slice()))
}

/// [ir-union-instance] The IR type for `ty`, a `Ty::Subset` or `Ty::Free`,
/// whose positional union is `view`: the instance with that view when `view`
/// is a union of arms, the view itself otherwise (an `Option`, a one-arm
/// subset, which is its payload).
pub fn instance(ty: &Ty, form: UnionFormOwned) -> Ty {
    // A one-arm subset is its payload, which names its own instance if it is one.
    let names_instance = matches!(&form, UnionFormOwned::One(Ty::Inst { .. }));
    let no_arms = match &form {
        UnionFormOwned::Arms(_) => false,
        UnionFormOwned::One(one) => one.union_arms().is_none(),
    };
    if (ty.is_one_arm_subset() && ty.tagged_arm().is_none()) || names_instance || no_arms {
        return form.into_ty();
    }
    // The type the arms are where no instance names them, and what an instance holds.
    let flat = form.clone().into_ty();
    let view = InstView::from(form);
    match ty {
        // [option-arms] An optional of a proper subset is held in its ceiling's runtime form (`Number?` for an
        // `(Int | Long)?`): the optional of the whole ceiling's instance.
        Ty::Subset { ceiling, .. } if ceiling.info.is_option() && ceiling.args.first().is_some_and(|p| p.held_in_its_ceiling()) => {
            let quals = ceiling.args[0].quals().to_vec();
            match ceiling.args[0].strip_quals() {
                Ty::Subset { ceiling: payload, .. } => {
                    let whole = Ty::subset(payload.clone(), crate::union_model::ArmSet::all(payload.info.arms.len()));
                    optional_of(&super::build::erased::erase(&whole.qualify(quals)))
                }
                _ => flat,
            }
        }
        // An optional named union (`Number?`) names its payload's instance: its view is that
        // instance's arms and `None`. The payload is erased where the optional is, not quietly:
        // the optional's flat view never names the payload union, so this records its instance,
        // under the optional's own lent state and parent.
        Ty::Subset { ceiling, .. } if ceiling.info.is_option() => match (ty.option_payload().map(super::build::erased::erase), view.union_arms()) {
            (Some(Ty::Inst { key, args, view: inner }), Some(arms))
                if key != crate::types::ANON_SET_KEY && !inner.has_none_arm() && arms.iter().any(Ty::is_none_ty) && inner.union_arms().is_some_and(|i| i.iter().eq(arms.iter().filter(|a| !a.is_none_ty()))) =>
            {
                Ty::inst(key, args, view)
            }
            // The optional of an erased payload that is no instance, kept as an `Option` where it reads as
            // the flat optional `view` (a payload under a qualifier that hides an instance's arms does not).
            (Some(payload), _) if !matches!(payload, Ty::Inst { .. }) || payload.is_anon_set() => {
                let opt = Ty::optional(payload);
                if opt.union_arms() == view.union_arms() { opt } else { flat }
            }
            _ => flat,
        },
        Ty::Subset { ceiling, .. } => {
            let args = quiet(|| ceiling.args.iter().map(super::build::erased::erase).collect());
            Ty::inst(ceiling.key.clone(), args, view)
        }
        // [free-union] A member that is a union of one arm is its payload at run time, so its
        // erasure names no declaration; its argument here keeps which union it is, for a
        // backend whose value is the member's own object.
        Ty::Free { members, .. } => {
            let members = quiet(|| members.iter().map(|m| one_arm_member(m).unwrap_or_else(|| super::build::erased::erase(m))).collect());
            Ty::inst("", members, view)
        }
        _ => flat,
    }
}

/// [ir-union-instance] The optional of the IR type `ty`: an instance stays
/// that instance, its view gaining the `None` arm (as `instance` writes an
/// optional named union), and one whose view already holds `None` is its own
/// optional; any other type is the flat optional.
pub fn optional_of(ty: &Ty) -> Ty {
    match ty {
        Ty::Inst { key, args, view } if !ty.is_anon_set() && !view.has_none_arm() && view.union_arms().is_some() => {
            let arms = view.union_arms().unwrap_or_default().iter().cloned().chain(std::iter::once(Ty::none())).collect();
            Ty::inst(key.clone(), args.clone(), crate::types::InstView::arms(arms))
        }
        // [option-arms] An instance already holding `None` (an `Option` of a
        // subset, held in its ceiling's runtime form) is its own optional:
        // `T?` and `None` are `T?`, never `T??`.
        Ty::Inst { view, .. } if view.has_none_arm() => ty.clone(),
        _ if ty.has_none_arm() => ty.clone(),
        _ => {
            Ty::optional(ty.clone())
        }
    }
}

/// [option-arms] `ty` rebuilt over `f` of its payload when it is the IR's optional (an `Option` of no
/// instance), `None` otherwise. A payload that is an instance keeps the instance with a `None` arm
/// ([`optional_of`]); any other payload is the `Option` of it, so `Int??` keeps its two levels, and a
/// payload that became a union is the nested `[payload, None]` it was.
pub fn map_optional(ty: &Ty, f: impl FnOnce(&Ty) -> Ty) -> Option<Ty> {
    if !matches!(ty, Ty::Subset { arms, .. } if arms.len() == 2) || !ty.is_bare_option() {
        return None;
    }
    let before = ty.option_payload()?;
    let payload = f(before);
    // A payload that rebuilt into a union (a type variable bound to `A | B`) stays one arm beside `None`,
    // as the flat optional it replaces held it.
    if !before.is_anon_set() && payload.is_anon_set() {
        return Some(Ty::anon_union(vec![payload, Ty::none()]));
    }
    if matches!(payload, Ty::Inst { .. }) {
        return Some(optional_of(&payload));
    }
    Some(Ty::optional(payload))
}

/// Whether a qualifier set makes what it holds lent.
pub fn lends(quals: &[crate::types::Qual]) -> bool {
    quals.iter().any(|q| q.name == "Mut" || is_proj_name(&q.name))
}

/// An arm of a named union instance, by the table's name and the arm's tag.
#[derive(Clone, Debug, PartialEq)]
pub struct ArmRef {
    pub union: String,
    pub tag: String,
}

/// The arm `arm` (a position in the runtime union) of `ty`, when `ty` is a
/// named union whose runtime arms are its ceiling's. Records the instance.
pub fn arm_ref(ty: &Ty, arm: usize) -> Option<ArmRef> {
    let Ty::Subset { ceiling, .. } = ty else { return None };
    if ty.is_lit_set() || ceiling.info.is_option() || ceiling.info.arms.len() != ty.runtime_union().union_arms().map_or(0, <[Ty]>::len) {
        return None;
    }
    // The runtime arm must be the ceiling's arm at that position, not merely as many arms.
    let runtime = ty.runtime_union();
    let at = runtime.union_arms()?.get(arm)?;
    if !crate::types::same_repr(&super::build::erased::erase(at), &super::build::erased::erase(&ceiling.arm_ty(arm))) {
        return None;
    }
    note(ty);
    let tag = ceiling.info.arms.get(arm)?.tag.clone();
    let args: Vec<String> = ceiling.args.iter().map(|a| super::build::erased::erase(a).to_string()).collect();
    let union = if args.is_empty() { ceiling.key.clone() } else { format!("{}<{}>", ceiling.key, args.join(", ")) };
    Some(ArmRef { union, tag })
}

/// Records `ty`, a `Ty::Subset` or `Ty::Free`, as `erase` lowers it.
pub fn note(ty: &Ty) {
    match ty {
        s @ Ty::Subset { .. } if s.is_lit_set() => {}
        Ty::Subset { ceiling, .. } => note_named(ceiling),
        Ty::Free { members, .. } => note_free(members),
        _ => {}
    }
}

/// [proj-type] A ceiling's identity as an instance: its key, parameters and
/// arguments with their roots set aside (equality reads a projection's roots;
/// an instance is one representation whatever roots its arguments name).
fn instance_key(ceiling: &Ceiling) -> String {
    let args: Vec<String> = ceiling.args.iter().map(Ty::key_display).collect();
    format!("{}<{}>({})", ceiling.key, ceiling.info.params.join(","), args.join(", "))
}

fn note_named(ceiling: &Ceiling) {
    let step = COLLECT.with(|c| {
        let mut guard = c.borrow_mut();
        let c = guard.as_mut()?;
        let key = instance_key(ceiling);
        if let Some(&i) = c.index.get(&key) {
            if let Some(&p) = c.parents.last() {
                c.edges.push((p, i));
            }
            if c.lent > 0 {
                c.flagged.insert(i);
            }
            return Some(None);
        }
        let i = c.unions.len();
        c.index.insert(key, i);
        c.unions.push(IrUnion { key: ceiling.key.clone(), name: String::new(), args: Vec::new(), arms: Vec::new(), params: Vec::new(), decl_payloads: Vec::new(), recursive: false, positional_only: false, borrowed: false, option: false, decl_borrowed: false });
        if let Some(&p) = c.parents.last() {
            c.edges.push((p, i));
        }
        if c.lent > 0 {
            c.flagged.insert(i);
        }
        c.parents.push(i);
        Some(Some(i))
    });
    let Some(Some(i)) = step else { return };
    let args: Vec<Ty> = ceiling.args.iter().map(super::build::erased::erase).collect();
    let arms: Vec<IrArm> = ceiling
        .info
        .arms
        .iter()
        .enumerate()
        .map(|(k, a)| {
            let payload = super::build::erased::erase(&ceiling.arm_ty(k));
            IrArm { tag: a.tag.clone(), unit: a.payload.is_none_ty() || payload.strip_quals().is_none_ty(), payload, marked: a.marked, literal: a.auto_tagged && matches!(ceiling.arm_ty(k).strip_quals(), Ty::Lit(_)) }
        })
        .collect();
    let params = ceiling.info.params.clone();
    let vars: Vec<Ty> = params.iter().map(|p| Ty::Var(p.clone())).collect();
    // Not quiet: an arm naming another union over the parameters (`Has Wrap<T>`) records that
    // instance, which a backend reads when it spells the payload.
    let decl_payloads: Vec<Ty> = (0..ceiling.info.arms.len()).map(|k| super::build::erased::erase(&crate::union_model::unfold_self(&ceiling.info.arm_ty(k, &vars), &ceiling.info))).collect();
    let lent_arm = (0..ceiling.info.arms.len()).any(|k| arm_lends(&ceiling.info.arm_ty(k, &ceiling.args)));
    let decl_lent = ceiling.info.arms.iter().any(|a| arm_lends(&a.payload));
    let is_option = ceiling.info.is_option();
    let recursive = ceiling.info.arms.iter().any(|a| mentions_key(&a.payload, &ceiling.key));
    let name = if args.is_empty() { ceiling.key.clone() } else { format!("{}<{}>", ceiling.key, args.iter().map(|a| a.to_string()).collect::<Vec<_>>().join(", ")) };
    COLLECT.with(|c| {
        if let Some(c) = c.borrow_mut().as_mut() {
            c.parents.pop();
            if lent_arm {
                c.flagged.insert(i);
            }
            let u = &mut c.unions[i];
            u.name = name;
            u.args = args;
            u.arms = arms;
            u.params = params;
            u.decl_payloads = decl_payloads;
            u.recursive = recursive;
            u.borrowed = lent_arm && !is_option;
            u.option = is_option;
            u.decl_borrowed = decl_lent && !is_option;
        }
    });
}

/// [union-set] Records a structural union of several arms, its arms erased, as a set.
pub fn note_tagged_set(erased: &[Ty]) {
    COLLECT.with(|c| {
        if let Some(c) = c.borrow_mut().as_mut() {
            if c.free_seen.insert(erased.iter().map(Ty::key_display).chain(["(structural)".to_string()]).collect()) {
                c.free.push(IrFreeUnion { members: erased.iter().filter(|a| !a.is_none_ty()).cloned().collect(), structural: true });
            }
        }
    });
}

fn note_free(members: &[Ty]) {
    // Erased every time: a member that is a named union takes the lent flag and the parent edge of this occurrence.
    // [free-union] As the union's view spells them: a one-arm member keeps its declaration there.
    let view = super::build::erased::erase_view(&Ty::anon_union(members.to_vec()));
    let erased: Vec<Ty> = match view.union_arms() {
        Some(arms) if arms.len() == members.len() => arms.to_vec(),
        _ => members.iter().map(super::build::erased::erase).collect(),
    };
    COLLECT.with(|c| {
        if let Some(c) = c.borrow_mut().as_mut() {
            if c.free_seen.insert(members.iter().map(Ty::key_display).collect()) {
                c.free.push(IrFreeUnion { members: erased, structural: false });
            }
        }
    });
}

/// The tables as the dump shows them, after the modules: one block per named
/// instance (arms with position, tag, payload and `?` mark) and one line per
/// free union. Empty when the program names none.
pub fn render(tables: &UnionTables) -> String {
    use std::fmt::Write;
    let mut blocks: Vec<String> = Vec::new();
    let mut unions: Vec<&IrUnion> = tables.unions.iter().collect();
    unions.sort_by(|a, b| a.name.cmp(&b.name));
    for u in unions {
        let mut b = format!("union {}", u.name);
        if u.recursive {
            b.push_str(" [recursive]");
        }
        if u.positional_only {
            b.push_str(" [positional-only]");
        }
        if u.borrowed {
            b.push_str(" [borrowed]");
        }
        for (i, a) in u.arms.iter().enumerate() {
            let _ = write!(b, "\n  {i} {}{} {}", if a.marked { "?" } else { "" }, a.tag, if a.unit { "()".to_string() } else { a.payload.to_string() });
        }
        blocks.push(b);
    }
    // [union-set] A structural set is shown as `set`, a free union's as `free`.
    let mut free: Vec<String> = tables.free.iter().map(|f| format!("{} {}", if f.structural { "set" } else { "free" }, f.members.iter().map(|m| m.to_string()).collect::<Vec<_>>().join(" | "))).collect();
    free.sort();
    blocks.extend(free);
    if blocks.is_empty() {
        return String::new();
    }
    format!("\n{}\n", blocks.join("\n\n"))
}

/// Whether an arm holds its payload lent (`Mut P`, `proj P`).
fn arm_lends(arm: &Ty) -> bool {
    match arm {
        Ty::Qualified { quals, base } => lends(quals) || arm_lends(base),
        Ty::Tagged { payload, .. } => arm_lends(payload),
        _ => false,
    }
}

/// Whether `ty` names the union `key` anywhere.
fn mentions_key(ty: &Ty, key: &str) -> bool {
    match ty {
        Ty::Subset { ceiling, .. } => ceiling.key == key || ceiling.args.iter().any(|a| mentions_key(a, key)),
        Ty::Named { name, args, .. } => name == key || crate::typekey::plain(name) == key || args.iter().any(|a| mentions_key(a, key)),
        Ty::Tuple(xs) => xs.iter().any(|a| mentions_key(a, key)),
        Ty::Inst { view, .. } => view.parts().iter().any(|a| mentions_key(a, key)),
        Ty::Free { members, .. } => members.iter().any(|a| mentions_key(a, key)),
        Ty::Qualified { base, .. } => mentions_key(base, key),
        Ty::Tagged { payload, .. } => mentions_key(payload, key),
        Ty::Array(e) => mentions_key(e, key),
        Ty::Fn { params, ret, .. } => params.iter().any(|a| mentions_key(a, key)) || mentions_key(ret, key),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collecting_off_records_nothing() {
        note(&Ty::none());
        assert!(finish().is_empty());
    }
}
