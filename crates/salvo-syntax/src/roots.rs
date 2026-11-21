//! [proj-root-slot] [proj-type-var] Lowering a signature's **root slots**.
//!
//! Every projection type names its roots: a parameter (`proj(squad) Mut
//! Player`), a struct's root, or a signature's root slot `proj(?root) T`,
//! bound at each call from the arguments' types (an owned argument binds it
//! to `None`). `proj(None) T` is `T`. A function's type variable never binds
//! a projection type; a signature writes where it may stand beside one,
//! `List<proj(?root) T>`, or slots a type variable that binds a type with
//! roots, `It(?i)`.
//!
//! The checker keeps no roots in its types (a projection's roots are fate
//! links), so this pass maps the slots onto what the checker already
//! knows, per file, before [`crate::positions::lower`]:
//!
//! * `proj(?r) V` over one of the fn's own type variables `V`, and `V(?r)`,
//!   are `V`, the fn opting `V` into binding a projection (the
//!   `generic_canbe` entry `proj`, which no program can write any more);
//! * `proj(?r) X` over anything else is the rootless `proj X` a parameter
//!   takes (a position the caller materializes, or a read-only borrow); in
//!   the result it is rooted at the first parameter whose type names the
//!   slot;
//! * `proj(a) proj(?r) T` is the chain `proj(a) T`, which collapses at the
//!   caller when `T` binds a projection;
//! * `proj(None) X` is `X`, anywhere.
//!
//! It also refuses a projection type with no root (`proj-type:rootless`)
//! in a signature, a struct's fields and obligations, a written local type,
//! a call's written type arguments and a type assertion (`type!`), and a
//! slot outside a signature (`proj-root-slot:outside-signature`). The tree
//! as written
//! (`salvo fmt`, the docs) keeps the slots.

use crate::ast::*;
use crate::diag::Diagnostic;
use crate::messages;
use crate::visit_mut::MutVisitor;
use std::collections::BTreeSet;

/// The prefix the parser gives a root slot's name (`?root`).
pub const SLOT_PREFIX: &str = "?";

/// Whether a written root is a slot.
pub fn is_slot(root: &Ident) -> bool {
    root.name.starts_with(SLOT_PREFIX)
}

/// Whether a written root is `None`.
fn is_none_root(root: &Ident) -> bool {
    root.name == "None"
}

fn is_proj_qual(q: &TypeRef) -> bool {
    q.name.name == "proj"
}

/// Lowers every signature's root slots and `proj(None)` in `module`, and
/// reports rootless projection types (see the module doc).
pub fn lower(module: &mut Module) -> Vec<Diagnostic> {
    let mut diags = Vec::new();
    let mut written = Vec::new();
    for item in &mut module.items {
        let fns: Vec<&mut FnDecl> = match item {
            Item::Fn(f) => vec![f],
            Item::Struct(s) => s.fns.iter_mut().collect(),
            Item::Type(t) => t.fns.iter_mut().collect(),
            Item::Effect(e) => e.fns.iter_mut().collect(),
            Item::Handler(h) => h.fns.iter_mut().chain(h.init.iter_mut()).collect(),
            Item::Qualifier(q) => q.fns.iter_mut().collect(),
            Item::Fns(g) => g.fns.iter_mut().collect(),
            _ => Vec::new(),
        };
        for f in fns {
            if let Some(sig) = WrittenSig::of(f) {
                written.push(sig);
            }
            lower_fn(f, &mut diags);
        }
    }
    // A tree lowered again keeps what it was written as.
    if module.written_sigs.0.is_empty() {
        module.written_sigs.0 = written;
    }
    // Before `Rest`, which leaves a refused slot's projection rootless.
    report_rootless_outside_signatures(module, &mut diags);
    let mut rest = Rest { diags: &mut diags };
    crate::node_id::walk_module(&mut rest, module);
    diags
}

/// [proj-type] Every projection type names its roots outside signatures
/// too: a struct's fields and obligations, a written local type, a call's
/// written type arguments (`Mut List<proj(xs) Str>()`). A type test (`is
/// proj Str`) names none: it asks about the type, not a value's place. A
/// type assertion is exact on roots, so it names them ([`Rest`]).
fn report_rootless_outside_signatures(module: &Module, diags: &mut Vec<Diagnostic>) {
    struct Bodies<'a>(&'a mut Vec<Diagnostic>);
    impl crate::visit::Visitor for Bodies<'_> {
        fn visit_stmt(&mut self, s: &Stmt) {
            if let Stmt::Let { ty: Some(t), .. } = s {
                report_rootless_as(t, Some(LOCAL_ROOT), self.0);
            }
        }
        fn visit_expr(&mut self, e: &Expr) {
            let written: Vec<&Type> = match e {
                Expr::Call { type_args, .. } | Expr::SafeNav { access: SafeAccess::Call { type_args, .. }, .. } => type_args.iter().collect(),
                Expr::StructLit { ty: Some(t), .. } => vec![t],
                _ => Vec::new(),
            };
            for t in written {
                report_rootless_as(t, Some(LOCAL_ROOT), self.0);
            }
        }
    }
    for item in &module.items {
        let fns: Vec<&FnDecl> = match item {
            Item::Fn(f) => vec![f],
            Item::Struct(s) => {
                for f in &s.fields {
                    if let Some(t) = &f.ty {
                        report_rootless_as(t, Some(FIELD_ROOT), diags);
                    }
                }
                for o in &s.obligations {
                    for a in &o.group.args {
                        report_rootless_as(a, Some(FIELD_ROOT), diags);
                    }
                }
                s.fns.iter().collect()
            }
            Item::Type(t) => t.fns.iter().collect(),
            Item::Effect(e) => e.fns.iter().collect(),
            Item::Handler(h) => {
                for f in &h.state {
                    if let Some(t) = &f.ty {
                        report_rootless_as(t, Some(LOCAL_ROOT), diags);
                    }
                }
                h.fns.iter().chain(h.init.iter()).collect()
            }
            Item::Qualifier(q) => q.fns.iter().collect(),
            Item::Fns(g) => g.fns.iter().collect(),
            _ => Vec::new(),
        };
        for f in fns {
            if f.stamped.is_some() {
                continue;
            }
            if let Some(b) = &f.body {
                crate::visit::walk_block(&mut Bodies(diags), b);
            }
        }
        if let Item::Test(t) = item {
            crate::visit::walk_block(&mut Bodies(diags), &t.body);
        }
    }
}

fn lower_fn(f: &mut FnDecl, diags: &mut Vec<Diagnostic>) {
    // A stamped or generated declaration is the compiler's own.
    if f.stamped.is_some() {
        return;
    }
    let vars: BTreeSet<String> = f
        .generics
        .iter()
        .filter(|g| !f.effect_generics.iter().any(|e| e.name == g.name))
        .map(|g| g.name.clone())
        .collect();
    for p in &f.params {
        report_rootless(&p.ty, diags);
    }
    if let Some(t) = &f.return_type {
        report_rootless(t, diags);
    }
    for g in &f.implicit_groups {
        for a in &g.args {
            report_rootless(a, diags);
        }
    }
    // One mistake, one diagnostic: a rootless `proj` reported is dropped.
    for p in &mut f.params {
        drop_rootless(&mut p.ty);
    }
    if let Some(t) = &mut f.return_type {
        drop_rootless(t);
    }
    for g in &mut f.implicit_groups {
        for a in &mut g.args {
            drop_rootless(a);
        }
    }
    // The parameter that first names each slot, for a result's slot over a
    // concrete type.
    let mut first_param: Vec<(String, Ident)> = Vec::new();
    for p in &f.params {
        let mut slots = Vec::new();
        slots_in(&p.ty, &mut slots);
        for s in slots {
            if !first_param.iter().any(|(n, _)| *n == s) {
                first_param.push((s, p.name.clone()));
            }
        }
    }
    // [proj-root-slot] The slots some `proj(..)` names: on a struct type
    // (`ListIter<proj(?root) T>(?l)`) such a slot binds the struct's root.
    let mut proj_slots: BTreeSet<String> = BTreeSet::new();
    {
        let mut all = Vec::new();
        for p in &f.params {
            proj_slots_in(&p.ty, &mut all);
        }
        if let Some(t) = &f.return_type {
            proj_slots_in(t, &mut all);
        }
        for g in &f.implicit_groups {
            for a in &g.args {
                proj_slots_in(a, &mut all);
            }
        }
        proj_slots.extend(all);
    }
    // The slots bound to a struct's root (`ListIter<T>(?l)`): a projection
    // over one is rooted at that parameter, whatever its base.
    let mut struct_slots: BTreeSet<String> = BTreeSet::new();
    for p in &f.params {
        struct_root_slots_in(&p.ty, &vars, &mut struct_slots);
    }
    let mut opted: BTreeSet<String> = BTreeSet::new();
    let mut lw = Lower { vars: &vars, opted: &mut opted, result_roots: None, keep_top: false, proj_slots: &proj_slots, struct_slots: &struct_slots };
    for p in &mut f.params {
        // Transitional (WIP.md): an intrinsic's top-level slot over a type
        // variable stays the rootless `proj T` it was (`copy`), until a
        // kept bare `T` lends a union of projections (`(proj Str)?`).
        lw.keep_top = f.intrinsic;
        lw.ty(&mut p.ty);
        lw.keep_top = false;
    }
    for g in &mut f.implicit_groups {
        for a in &mut g.args {
            lw.ty(a);
        }
    }
    lw.result_roots = Some(&first_param);
    if let Some(t) = &mut f.return_type {
        lw.ty(t);
    }
    if f.derived_return.is_some() {
        f.derived_return = f.return_type.as_ref().and_then(crate::parser::first_proj_source);
    }
    for v in opted {
        if f.generic_canbe.iter().any(|(g, q)| g.name == v && is_proj_qual(q)) {
            continue;
        }
        let id = f.generics.iter().find(|g| g.name == v).cloned().expect("an opted variable is a generic");
        let span = id.span;
        f.generic_canbe.push((
            id,
            TypeRef {
                name: Ident { name: "proj".into(), span },
                args: Vec::new(),
                value_args: Vec::new(),
                from: Vec::new(),
                at: None,
                binder: false,
                established: false,
                alias: None,
                span,
            },
        ));
    }
}

/// The slots a type names, in order.
fn slots_in(t: &Type, out: &mut Vec<String>) {
    struct Find<'a>(&'a mut Vec<String>);
    impl crate::visit::Visitor for Find<'_> {
        fn visit_type_ref(&mut self, r: &TypeRef) {
            for f in &r.from {
                if is_slot(f) && !self.0.contains(&f.name) {
                    self.0.push(f.name.clone());
                }
            }
            for a in &r.value_args {
                if let Type::Named { qualifiers, base } = a {
                    if qualifiers.is_empty() && base.binder {
                        let n = format!("{SLOT_PREFIX}{}", base.name.name);
                        if !self.0.contains(&n) {
                            self.0.push(n);
                        }
                    }
                }
            }
        }
    }
    crate::visit::walk_type(&mut Find(out), t);
}

/// The slots a type's `proj(..)` qualifiers name.
fn proj_slots_in(t: &Type, out: &mut Vec<String>) {
    struct Find<'a>(&'a mut Vec<String>);
    impl crate::visit::Visitor for Find<'_> {
        fn visit_type_ref(&mut self, r: &TypeRef) {
            if is_proj_qual(r) {
                for f in r.from.iter().filter(|f| is_slot(f)) {
                    self.0.push(f.name.clone());
                }
            }
        }
    }
    crate::visit::walk_type(&mut Find(out), t);
}

/// The binder value arguments of struct types (not type variables) in `t`.
fn struct_root_slots_in(t: &Type, vars: &BTreeSet<String>, out: &mut BTreeSet<String>) {
    struct Find<'a>(&'a BTreeSet<String>, &'a mut BTreeSet<String>);
    impl crate::visit::Visitor for Find<'_> {
        fn visit_type_ref(&mut self, r: &TypeRef) {
            if r.args.is_empty() && self.0.contains(&r.name.name) {
                return;
            }
            for a in &r.value_args {
                if let Type::Named { qualifiers, base } = a {
                    if qualifiers.is_empty() && base.binder {
                        self.1.insert(format!("{SLOT_PREFIX}{}", base.name.name));
                    }
                }
            }
        }
    }
    crate::visit::walk_type(&mut Find(vars, out), t);
}

/// Reports every `proj` with no root in a signature's type.
fn report_rootless(t: &Type, diags: &mut Vec<Diagnostic>) {
    report_rootless_as(t, None, diags);
}

/// Reports every `proj` with no root in `t`; `place` says what may be
/// named there, outside a signature.
fn report_rootless_as(t: &Type, place: Option<&str>, diags: &mut Vec<Diagnostic>) {
    struct Find<'a>(&'a mut Vec<Diagnostic>, Option<&'a str>);
    impl crate::visit::Visitor for Find<'_> {
        fn visit_type_ref(&mut self, r: &TypeRef) {
            if is_proj_qual(r) && r.from.is_empty() {
                let msg = messages::proj_type_rootless(self.1.unwrap_or(SIG_ROOT));
                self.0.push(Diagnostic::error(msg, r.span));
            }
        }
    }
    crate::visit::walk_type(&mut Find(diags, place), t);
}

const SIG_ROOT: &str = "write `proj(r) T` for a parameter `r` (or a struct root), a root slot `proj(?r) T` bound at each call, or a plain parameter type, which the call lends";
const FIELD_ROOT: &str = "a struct's field writes `proj(r) T` for one of the struct's roots, declared after its type parameters (`struct Holder(r) { elem: proj(r) Str }`)";
const ASSERT_ROOT: &str = "a type assertion is exact on roots: write the roots the value has (`type!(s: proj(xs) Str)`)";
const LOCAL_ROOT: &str = "a local's type writes `proj(x) T` for the value in scope it projects (`let vs: Mut List<proj(xs) Str> = Mut List()`), or leaves the type to be inferred";

fn drop_rootless(t: &mut Type) {
    struct Drop;
    impl MutVisitor for Drop {
        fn visit_type(&mut self, t: &mut Type) {
            if let Type::Named { qualifiers, .. } | Type::QualifiedGroup { qualifiers, .. } = t {
                qualifiers.retain(|q| !(is_proj_qual(q) && q.from.is_empty()));
            }
        }
    }
    crate::visit_mut::walk_type(&mut Drop, t);
}

struct Lower<'a> {
    vars: &'a BTreeSet<String>,
    opted: &'a mut BTreeSet<String>,
    /// In the result: the parameter each slot is rooted at.
    result_roots: Option<&'a [(String, Ident)]>,
    /// The next type is a parameter's own, and keeps a top-level slot's
    /// `proj`.
    keep_top: bool,
    /// The slots some `proj(..)` in the signature names.
    proj_slots: &'a BTreeSet<String>,
    /// The slots bound to a struct parameter's root.
    struct_slots: &'a BTreeSet<String>,
}

impl Lower<'_> {
    fn is_var(&self, base: &TypeRef) -> bool {
        base.args.is_empty() && base.value_args.is_empty() && base.from.is_empty() && self.vars.contains(&base.name.name)
    }

    /// `V(?i)`: a type variable slotted for its roots.
    fn slotted_var(&mut self, base: &mut TypeRef) {
        if base.args.is_empty()
            && base.from.is_empty()
            && !base.value_args.is_empty()
            && self.vars.contains(&base.name.name)
            && base.value_args.iter().all(|a| matches!(a, Type::Named { qualifiers, base } if qualifiers.is_empty() && base.binder))
        {
            base.value_args.clear();
            self.opted.insert(base.name.name.clone());
        }
    }

    fn quals(&mut self, qualifiers: &mut Vec<TypeRef>, base_is_var: Option<&str>) {
        let mut i = 0;
        while i < qualifiers.len() {
            let q = &mut qualifiers[i];
            if !is_proj_qual(q) || !q.from.iter().any(|f| is_slot(f) || is_none_root(f)) {
                i += 1;
                continue;
            }
            q.from.retain(|f| !is_none_root(f));
            let slots: Vec<Ident> = q.from.iter().filter(|f| is_slot(f)).cloned().collect();
            let named = q.from.iter().any(|f| !is_slot(f));
            if slots.is_empty() && !named {
                // `proj(None) X` is `X`.
                qualifiers.remove(i);
                continue;
            }
            if slots.is_empty() {
                i += 1;
                continue;
            }
            if named {
                // `proj(a, ?r)`: the named roots stand; the slot is the
                // caller's (`None` or a root it already sees).
                q.from.retain(|f| !is_slot(f));
                i += 1;
                continue;
            }
            // Only slots.
            let innermost = qualifiers[i + 1..].iter().all(|q| !is_proj_qual(q));
            let struct_root = slots.iter().any(|s| self.struct_slots.contains(&s.name));
            if let (Some(v), true, false) = (base_is_var, innermost, struct_root) {
                self.opted.insert(v.to_string());
                if std::mem::take(&mut self.keep_top) {
                    qualifiers[i].from.clear();
                    i += 1;
                } else {
                    qualifiers.remove(i);
                }
                continue;
            }
            let outer = qualifiers[..i].iter().any(is_proj_qual);
            if outer {
                // A chain's inner link: the outer root reaches it.
                qualifiers.remove(i);
                continue;
            }
            let q = &mut qualifiers[i];
            q.from = match self.result_roots {
                Some(roots) => slots
                    .iter()
                    .filter_map(|s| roots.iter().find(|(n, _)| *n == s.name).map(|(_, p)| Ident { name: p.name.clone(), span: s.span }))
                    .take(1)
                    .collect(),
                None => Vec::new(),
            };
            i += 1;
        }
    }

    fn ty(&mut self, t: &mut Type) {
        let top = std::mem::take(&mut self.keep_top);
        match t {
            Type::Named { qualifiers, base } => {
                self.slotted_var(base);
                // [proj-root-slot] A struct's root bound to a slot
                // (`ListIter<T>(?l)`) is the struct's view of whatever the
                // argument looks into: the struct type itself.
                if !self.is_var(base) && !base.value_args.is_empty() {
                    base.value_args.retain(|a| {
                        !matches!(a, Type::Named { qualifiers, base } if qualifiers.is_empty() && base.binder
                            && self.proj_slots.contains(&format!("{SLOT_PREFIX}{}", base.name.name)))
                    });
                }
                let var = self.is_var(base).then(|| base.name.name.clone());
                self.keep_top = top;
                self.quals(qualifiers, var.as_deref());
                self.keep_top = false;
                for q in qualifiers.iter_mut() {
                    for a in q.args.iter_mut().chain(q.value_args.iter_mut()) {
                        self.ty(a);
                    }
                }
                for a in base.args.iter_mut().chain(base.value_args.iter_mut()) {
                    self.ty(a);
                }
            }
            Type::QualifiedGroup { qualifiers, base, .. } => {
                self.quals(qualifiers, None);
                for q in qualifiers.iter_mut() {
                    for a in q.args.iter_mut().chain(q.value_args.iter_mut()) {
                        self.ty(a);
                    }
                }
                self.ty(base);
            }
            Type::Union { arms, .. } => arms.iter_mut().for_each(|a| self.ty(a)),
            Type::Tuple { elems, .. } => elems.iter_mut().for_each(|a| self.ty(a)),
            Type::Array { elem: inner, .. } | Type::Nullable { inner, .. } | Type::Spread { inner, .. } => self.ty(inner),
            Type::Fn { params, ret, .. } => {
                let saved = self.result_roots.take();
                params.iter_mut().for_each(|a| self.ty(a));
                self.ty(ret);
                self.result_roots = saved;
            }
            Type::Literal { .. } => {}
        }
    }
}

/// Outside signatures: `proj(None)` dropped, a slot refused; a type
/// assertion's rootless projection refused ([type-assert], user
/// 2026-11-21), the assertion then left with no type (one mistake, one
/// diagnostic).
struct Rest<'a> {
    diags: &'a mut Vec<Diagnostic>,
}

impl MutVisitor for Rest<'_> {
    fn visit_expr(&mut self, e: &mut Expr) {
        if let Expr::TypeAssert { ty, .. } = e {
            if let Some(t) = ty {
                let before = self.diags.len();
                report_rootless_as(t, Some(ASSERT_ROOT), self.diags);
                // A slot is refused as anywhere outside a signature, which
                // leaves the projection rootless: no type is left either way.
                // (The walk's own descent then finds `None`, or a type this
                // walk already cleaned, which it leaves as it is.)
                if self.diags.len() == before {
                    crate::visit_mut::walk_type(self, t);
                }
                if self.diags.len() > before {
                    *ty = None;
                }
            }
        }
    }

    fn visit_type(&mut self, t: &mut Type) {
        let quals = match t {
            Type::Named { qualifiers, .. } | Type::QualifiedGroup { qualifiers, .. } => qualifiers,
            _ => return,
        };
        quals.retain_mut(|q| {
            if !is_proj_qual(q) || q.from.is_empty() {
                return true;
            }
            for s in q.from.iter().filter(|f| is_slot(f)) {
                self.diags.push(Diagnostic::error(
                    messages::proj_root_slot_outside_signature(&s.name[SLOT_PREFIX.len()..]),
                    s.span,
                ));
            }
            // A refused slot leaves the projection it was (one mistake, one
            // diagnostic); `proj(None)` alone is no projection.
            let had_slot = q.from.iter().any(is_slot);
            q.from.retain(|f| !is_slot(f) && !is_none_root(f));
            !q.from.is_empty() || had_slot
        });
    }
}

/// [proj-root-slot] Every fn's signature as written in a file (`WrittenSig`),
/// kept by [`lower`] beside the lowered tree. Layout of the side table, not
/// tree: two modules compare equal whatever it holds, and the module's
/// debug form leaves it out.
#[derive(Clone, Debug, Default)]
pub struct WrittenSigs(pub Vec<WrittenSig>);

impl PartialEq for WrittenSigs {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

/// [proj-root-slot] A fn's signature before [`lower`] lowered its root
/// slots: the types as written, and where each slot occurs in them. Kept
/// for the checker, which reads the lowered declaration's types and the
/// slots from here; the declaration is found by its name (`name`'s span).
#[derive(Clone, Debug, PartialEq)]
pub struct WrittenSig {
    /// The fn's name as declared: the key.
    pub name: Ident,
    /// The fn's own type parameters, effect variables included.
    pub generics: Vec<Ident>,
    /// Every parameter's type, implicit ones included, in declaration order.
    pub params: Vec<Type>,
    /// The result type, when one is written.
    pub result: Option<Type>,
    /// Each implicit group's arguments (`?Next<It, proj(?e) T>`).
    pub groups: Vec<Vec<Type>>,
    /// Where each slot occurs, slots in order of first occurrence.
    pub slots: Vec<SlotOccurrences>,
}

/// [proj-root-slot] One root slot of a signature and every place it is
/// written.
#[derive(Clone, Debug, PartialEq)]
pub struct SlotOccurrences {
    /// The slot's name as written, with its `?` (`?root`).
    pub slot: String,
    pub at: Vec<SlotOccurrence>,
}

/// [proj-root-slot] One place a slot is written: which type of the
/// signature, the path to the type that writes it, and how it is written.
#[derive(Clone, Debug, PartialEq)]
pub struct SlotOccurrence {
    pub site: SlotSite,
    pub path: Vec<SlotStep>,
    pub kind: SlotKind,
}

/// [proj-root-slot] Which of a signature's types a slot occurrence is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotSite {
    /// The parameter at this index of the declaration's parameters
    /// (implicit ones counted).
    Param(usize),
    Result,
    /// An implicit group's argument: the group's index, then the argument's.
    Group(usize, usize),
}

/// [proj-root-slot] One step from a type to the type inside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotStep {
    /// A type argument of the base (`List<proj(?r) T>`'s element).
    TypeArg(usize),
    /// A type argument of the qualifier at this index.
    QualArg(usize, usize),
    /// A union's arm.
    Arm(usize),
    /// A tuple's element.
    Elem(usize),
    /// What an array, a nullable or a spread holds.
    Inner,
    /// A fn type's parameter.
    FnParam(usize),
    /// A fn type's result.
    FnResult,
}

/// [proj-root-slot] How a slot is written where it occurs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotKind {
    /// In a `proj(..)`: `chain` is the qualifier's place among the type's
    /// projections, 0 for the outermost (`proj(a) proj(?r) T` writes `?r`
    /// at 1).
    Proj { chain: usize },
    /// A type variable slotted for its roots, `It(?i)`.
    RootedVar,
    /// A struct root's position: the root's index among the struct type's
    /// written roots (`ListIter<proj(?root) T>(?l)`).
    StructRoot(usize),
}

impl WrittenSig {
    /// `f`'s signature as written, when [`lower`] lowers it: not a stamped
    /// declaration (the compiler's own), nor an `iter fn` (whose expansion
    /// copies its name onto declarations of other signatures).
    fn of(f: &FnDecl) -> Option<WrittenSig> {
        if f.stamped.is_some() || f.is_iter {
            return None;
        }
        let vars: BTreeSet<String> = f
            .generics
            .iter()
            .filter(|g| !f.effect_generics.iter().any(|e| e.name == g.name))
            .map(|g| g.name.clone())
            .collect();
        let mut proj_slots = Vec::new();
        for t in f.params.iter().map(|p| &p.ty).chain(f.return_type.iter()).chain(f.implicit_groups.iter().flat_map(|g| g.args.iter())) {
            proj_slots_in(t, &mut proj_slots);
        }
        let mut find = Occurrences { vars: &vars, proj_slots: &proj_slots, out: Vec::new() };
        for (i, p) in f.params.iter().enumerate() {
            find.ty(&p.ty, SlotSite::Param(i), &mut Vec::new());
        }
        if let Some(t) = &f.return_type {
            find.ty(t, SlotSite::Result, &mut Vec::new());
        }
        for (g, group) in f.implicit_groups.iter().enumerate() {
            for (a, t) in group.args.iter().enumerate() {
                find.ty(t, SlotSite::Group(g, a), &mut Vec::new());
            }
        }
        Some(WrittenSig {
            name: f.name.clone(),
            generics: f.generics.clone(),
            params: f.params.iter().map(|p| p.ty.clone()).collect(),
            result: f.return_type.clone(),
            groups: f.implicit_groups.iter().map(|g| g.args.clone()).collect(),
            slots: find.out,
        })
    }

    /// Where `slot` occurs, if the signature writes it.
    pub fn slot(&self, slot: &str) -> Option<&SlotOccurrences> {
        self.slots.iter().find(|s| s.slot == slot)
    }
}

/// Collects a signature's slot occurrences, as [`lower`] reads slots: a
/// `proj(..)`'s slot roots, a type variable's binder root (`It(?i)`), and a
/// struct type's binder root that some `proj(..)` names (`ListIter<..>(?l)`;
/// any other binder root, `Set<T>(?hash, ?eq)`, is an identity binder).
struct Occurrences<'a> {
    vars: &'a BTreeSet<String>,
    proj_slots: &'a [String],
    out: Vec<SlotOccurrences>,
}

impl Occurrences<'_> {
    fn add(&mut self, slot: &str, at: SlotOccurrence) {
        match self.out.iter_mut().find(|s| s.slot == slot) {
            Some(s) => s.at.push(at),
            None => self.out.push(SlotOccurrences { slot: slot.to_string(), at: vec![at] }),
        }
    }

    fn quals(&mut self, qualifiers: &[TypeRef], site: SlotSite, path: &mut Vec<SlotStep>) {
        let mut chain = 0;
        for (qi, q) in qualifiers.iter().enumerate() {
            if is_proj_qual(q) {
                for f in q.from.iter().filter(|f| is_slot(f)) {
                    self.add(&f.name, SlotOccurrence { site, path: path.clone(), kind: SlotKind::Proj { chain } });
                }
                chain += 1;
            }
            for (ai, a) in q.args.iter().enumerate() {
                path.push(SlotStep::QualArg(qi, ai));
                self.ty(a, site, path);
                path.pop();
            }
        }
    }

    fn ty(&mut self, t: &Type, site: SlotSite, path: &mut Vec<SlotStep>) {
        match t {
            Type::Named { qualifiers, base } => {
                self.quals(qualifiers, site, path);
                let var = base.args.is_empty() && base.from.is_empty() && self.vars.contains(&base.name.name);
                let mut root = 0;
                // Roots lead a struct type's value arguments, named roots and
                // slots alike (`Pair<T>(xs, ?l)` writes `?l` at root 1).
                for a in &base.value_args {
                    let Type::Named { qualifiers, base: b } = a else { break };
                    if !qualifiers.is_empty() || !b.args.is_empty() || !b.value_args.is_empty() {
                        break;
                    }
                    if b.binder {
                        let slot = format!("{SLOT_PREFIX}{}", b.name.name);
                        if var {
                            self.add(&slot, SlotOccurrence { site, path: path.clone(), kind: SlotKind::RootedVar });
                        } else if self.proj_slots.contains(&slot) {
                            self.add(&slot, SlotOccurrence { site, path: path.clone(), kind: SlotKind::StructRoot(root) });
                        }
                    }
                    root += 1;
                }
                for (i, a) in base.args.iter().enumerate() {
                    path.push(SlotStep::TypeArg(i));
                    self.ty(a, site, path);
                    path.pop();
                }
            }
            Type::QualifiedGroup { qualifiers, base, .. } => {
                self.quals(qualifiers, site, path);
                self.ty(base, site, path);
            }
            Type::Union { arms, .. } => {
                for (i, a) in arms.iter().enumerate() {
                    path.push(SlotStep::Arm(i));
                    self.ty(a, site, path);
                    path.pop();
                }
            }
            Type::Tuple { elems, .. } => {
                for (i, a) in elems.iter().enumerate() {
                    path.push(SlotStep::Elem(i));
                    self.ty(a, site, path);
                    path.pop();
                }
            }
            Type::Array { elem: inner, .. } | Type::Nullable { inner, .. } | Type::Spread { inner, .. } => {
                path.push(SlotStep::Inner);
                self.ty(inner, site, path);
                path.pop();
            }
            Type::Fn { params, ret, .. } => {
                for (i, a) in params.iter().enumerate() {
                    path.push(SlotStep::FnParam(i));
                    self.ty(a, site, path);
                    path.pop();
                }
                path.push(SlotStep::FnResult);
                self.ty(ret, site, path);
                path.pop();
            }
            Type::Literal { .. } => {}
        }
    }
}
