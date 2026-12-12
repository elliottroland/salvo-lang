//! [proj-root-slot] [proj-type-var] A signature's **root slots**, as
//! written.
//!
//! Every projection type names its roots: a parameter (`Mut
//! Player in squad`), a struct's root, or a signature's root slot `T in ?root`,
//! bound at each call from the arguments' types (an owned argument binds it
//! to `None`). `T in None` is `T`. A slot over a type variable
//! (`List<T in ?root>`) destructures one level; `It(?i)` slots a type
//! variable that binds a type with roots.
//!
//! The tree keeps the slots as written: the checker's types carry them.
//! This pass, per file, before [`crate::positions::lower`]:
//!
//! * refuses a projection type with no root (`proj-type:rootless`) in a
//!   signature, a struct's fields and obligations, a handler's state and a
//!   type assertion (`type!`; a body's other written types are the
//!   checker's, [proj-body-roots]), and a
//!   slot outside a signature (`proj-root-slot:outside-signature`);
//! * drops `in None` (`X in None` is `X`);
//! * records every fn's signature as written, with where each slot occurs
//!   ([`WrittenSig`]).
//!
//! Its helpers answer what a reader of a signature asks of the slots:
//! which type variables are written with one ([`slotted_vars`]), which
//! qualifiers are a variable's own slot ([`own_slot_quals`]), and which
//! parameters a slot's roots are ([`root_params`]).

use crate::ast::*;
use crate::diag::Diagnostic;
use crate::messages;
use crate::visit_mut::MutVisitor;
use std::collections::BTreeSet;

/// The prefix the parser gives a root slot's name (`?root`).
pub const SLOT_PREFIX: &str = "?";

/// [proj-root-const] The constant root as written: `Str in const`, a view
/// into a string literal's text. A keyword, so no local can be named so.
pub const CONST_ROOT: &str = "const";

/// [let-in-roots] The base a `let`/`const` annotation naming only roots
/// (`let who: in o = o.customer`) is parsed with: its type is the
/// initializer's, re-rooted. Not an identifier, so no program can write it.
pub const ROOTS_ONLY: &str = "<in>";

/// [let-in-roots] Whether `ty` is an annotation naming only roots: the
/// projection links over the [`ROOTS_ONLY`] base.
pub fn is_roots_only(ty: &Type) -> bool {
    matches!(ty, Type::Named { base, .. } if base.name.name == ROOTS_ONLY)
}

/// [proj-type] The roots after an `in` as written: one bare, several
/// bracketed, `a` or `(a | b)`.
pub fn in_roots_text(names: &[&str]) -> String {
    match names {
        [one] => one.to_string(),
        many => format!("({})", many.join(" | ")),
    }
}

/// [proj-root-path] The variable a written root is in: `t` for the path
/// `t.members`, the name itself for a whole variable.
pub fn root_head(name: &str) -> &str {
    name.split('.').next().unwrap_or(name)
}

/// [proj-root-path] The static steps of a written root below its variable
/// (`["members"]` for `t.members`, `["0", "items"]` for `p.0.items`).
pub fn root_steps(name: &str) -> Vec<&str> {
    name.split('.').skip(1).collect()
}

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

/// Checks every signature's projection types in `module` and records each
/// signature as written (see the module doc).
pub fn lower(module: &mut Module) -> Vec<Diagnostic> {
    let mut diags = Vec::new();
    report_writable_owned(module, &mut diags);
    let mut written = Vec::new();
    for item in &mut module.items {
        for f in fns_mut(item) {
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
    // A signature's slots are its own: `Rest` reads every other type (a
    // stamped declaration's signature too, which is the compiler's own).
    let mut aside: Vec<(Vec<Type>, Option<Type>, Vec<Vec<Type>>)> = Vec::new();
    for item in &mut module.items {
        for f in fns_mut(item).into_iter().filter(|f| f.stamped.is_none()) {
            let params = f.params.iter_mut().map(|p| std::mem::replace(&mut p.ty, Type::Tuple { elems: Vec::new(), span: p.span })).collect();
            let groups = f.implicit_groups.iter_mut().map(|g| std::mem::take(&mut g.args)).collect();
            aside.push((params, f.return_type.take(), groups));
        }
    }
    let mut rest = Rest { diags: &mut diags, refused: Vec::new() };
    crate::node_id::walk_module(&mut rest, module);
    let refused = std::mem::take(&mut rest.refused);
    // As with the signatures: a tree lowered again (its slots already
    // dropped) keeps what its first lowering refused.
    if module.refused_slots.0.is_empty() {
        module.refused_slots.0 = refused;
    }
    let mut aside = aside.into_iter();
    for item in &mut module.items {
        for f in fns_mut(item).into_iter().filter(|f| f.stamped.is_none()) {
            let (params, ret, groups) = aside.next().expect("one entry per fn");
            for (p, t) in f.params.iter_mut().zip(params) {
                p.ty = t;
            }
            f.return_type = ret;
            for (g, args) in f.implicit_groups.iter_mut().zip(groups) {
                g.args = args;
            }
        }
    }
    diags
}

/// The fns a signature is written on in `item`.
fn fns_mut(item: &mut Item) -> Vec<&mut FnDecl> {
    match item {
        Item::Fn(f) => vec![f],
        Item::Struct(s) => s.fns.iter_mut().collect(),
        Item::Type(t) => t.fns.iter_mut().collect(),
        Item::Effect(e) => e.fns.iter_mut().collect(),
        Item::Handler(h) => h.fns.iter_mut().chain(h.init.iter_mut()).collect(),
        Item::Qualifier(q) => q.fns.iter_mut().collect(),
        Item::Fns(g) => g.fns.iter_mut().collect(),
        _ => Vec::new(),
    }
}

/// [proj-type] Every projection type names its roots outside signatures
/// too: a struct's fields and obligations, and a handler's state. A type
/// written in a body without its roots (a local's annotation, a call's
/// type arguments, `Mut List<Str in _>()`) is refused by the checker once
/// the body is checked [proj-body-roots], where the message can show the
/// roots its value has. A type test (`is Str in _`) names
/// none: it asks about the type, not a value's place. A type assertion is
/// exact on roots, so it names them ([`Rest`]).
fn report_rootless_outside_signatures(module: &Module, diags: &mut Vec<Diagnostic>) {
    for item in &module.items {
        match item {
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
            }
            Item::Handler(h) => {
                for f in &h.state {
                    if let Some(t) = &f.ty {
                        report_rootless_as(t, Some(STATE_ROOT), diags);
                    }
                }
            }
            _ => {}
        }
    }
}

fn lower_fn(f: &mut FnDecl, diags: &mut Vec<Diagnostic>) {
    // A stamped or generated declaration is the compiler's own.
    if f.stamped.is_some() {
        return;
    }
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
    // One mistake, one diagnostic: a rootless `proj` reported is dropped;
    // `X in None` is `X`.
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
}

/// `f`'s own type variables, its effect variables left out.
fn type_vars(f: &FnDecl) -> BTreeSet<String> {
    f.generics.iter().filter(|g| !f.effect_generics.iter().any(|e| e.name == g.name)).map(|g| g.name.clone()).collect()
}

/// [proj-root-slot] The slots `f`'s parameters bind to a struct's root
/// (`ListIter<T>(?l)`, with their `?`): no type variable's own slot, even
/// where one is written over a variable (`(T in ?l)?`).
fn struct_root_slots(f: &FnDecl, vars: &BTreeSet<String>) -> BTreeSet<String> {
    let mut struct_slots: BTreeSet<String> = BTreeSet::new();
    struct StructRoots<'a>(&'a BTreeSet<String>, &'a mut BTreeSet<String>);
    impl crate::visit::Visitor for StructRoots<'_> {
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
    for p in &f.params {
        crate::visit::walk_type(&mut StructRoots(vars, &mut struct_slots), &p.ty);
    }
    struct_slots
}

/// [proj-root-slot] [proj-type-var] The type variables of `f` its
/// signature writes with a root slot: `V(?i)`, or `V in ?r` where the
/// slot is `V`'s own (the innermost projection, written with slots only,
/// none of them a struct parameter's root). What the checker's slotted
/// generics are derived from; the IR reads the same off its types
/// (`salvo_core::ir::sig::slot_over`).
pub fn slotted_vars(f: &FnDecl) -> BTreeSet<String> {
    let vars = type_vars(f);
    let struct_slots = struct_root_slots(f, &vars);
    struct Find<'a> {
        vars: &'a BTreeSet<String>,
        struct_slots: &'a BTreeSet<String>,
        out: BTreeSet<String>,
    }
    impl crate::visit::Visitor for Find<'_> {
        fn visit_type(&mut self, t: &Type) {
            let Type::Named { qualifiers, base } = t else { return };
            if !base.args.is_empty() || !base.from.is_empty() || !self.vars.contains(&base.name.name) {
                return;
            }
            let rooted = !base.value_args.is_empty()
                && base.value_args.iter().all(|a| matches!(a, Type::Named { qualifiers, base } if qualifiers.is_empty() && base.binder));
            if rooted {
                self.out.insert(base.name.name.clone());
                return;
            }
            if !base.value_args.is_empty() {
                return;
            }
            let Some(q) = qualifiers.iter().rev().find(|q| is_proj_qual(q)) else { return };
            let roots: Vec<&Ident> = q.from.iter().filter(|r| !is_none_root(r)).collect();
            if !roots.is_empty() && roots.iter().all(|r| is_slot(r) && !self.struct_slots.contains(&r.name)) {
                self.out.insert(base.name.name.clone());
            }
        }
    }
    let mut find = Find { vars: &vars, struct_slots: &struct_slots, out: BTreeSet::new() };
    for t in f.params.iter().map(|p| &p.ty).chain(f.return_type.iter()).chain(f.implicit_groups.iter().flat_map(|g| g.args.iter())) {
        crate::visit::walk_type(&mut find, t);
    }
    find.out
}

/// [proj-root-slot] [proj-type-var] The spans of `f`'s own-slot
/// qualifiers: the innermost `in …` over a type variable of
/// [`slotted_vars`], written with slots only (`T in ?r`). Such a slot
/// says what binds the variable; it is no projection the fn answers.
pub fn own_slot_quals(f: &FnDecl) -> Vec<crate::span::Span> {
    let slotted = slotted_vars(f);
    let struct_slots = struct_root_slots(f, &type_vars(f));
    struct Find<'a>(&'a BTreeSet<String>, &'a BTreeSet<String>, Vec<crate::span::Span>);
    impl crate::visit::Visitor for Find<'_> {
        fn visit_type(&mut self, t: &Type) {
            let Type::Named { qualifiers, base } = t else { return };
            if !base.args.is_empty() || !self.0.contains(&base.name.name) {
                return;
            }
            if let Some(q) = qualifiers.iter().rev().find(|q| crate::positions::is_projection(&q.name.name)) {
                if !q.from.is_empty() && q.from.iter().all(|r| is_slot(r) && !self.1.contains(&r.name)) {
                    self.2.push(q.span);
                }
            }
        }
    }
    let mut find = Find(&slotted, &struct_slots, Vec::new());
    for t in f.params.iter().map(|p| &p.ty).chain(f.return_type.iter()).chain(f.implicit_groups.iter().flat_map(|g| g.args.iter())) {
        crate::visit::walk_type(&mut find, t);
    }
    find.2
}

/// [proj-root-slot] The slots parameter `p` of `f` writes that name places
/// the fn may answer, with their `?`: written somewhere in the signature as
/// a struct's root (`ListIter<T>(?l)`, `Set<T>(?hash, ?eq)`) or in a
/// projection (`in …`, or the position `positions` renamed a writable
/// one to) that is no type variable's own slot ([`own_slot_quals`]). A slot
/// only ever written as a variable's own (`List<T in ?root>`, `It(?i)`)
/// names the elements' roots, which the binding of the variable carries,
/// not a place in `p`.
pub fn answered_slots(f: &FnDecl, p: &Param) -> Vec<String> {
    let own = own_slot_quals(f);
    let vars = type_vars(f);
    struct Find<'a>(&'a [crate::span::Span], &'a BTreeSet<String>, BTreeSet<String>);
    impl crate::visit::Visitor for Find<'_> {
        fn visit_type_ref(&mut self, r: &TypeRef) {
            if crate::positions::is_projection(&r.name.name) && !self.0.contains(&r.span) {
                self.2.extend(r.from.iter().filter(|f| is_slot(f)).map(|f| f.name.clone()));
            }
            if r.args.is_empty() && self.1.contains(&r.name.name) {
                return;
            }
            for a in &r.value_args {
                if let Type::Named { qualifiers, base } = a {
                    if qualifiers.is_empty() && base.binder {
                        self.2.insert(format!("{SLOT_PREFIX}{}", base.name.name));
                    }
                }
            }
        }
    }
    let mut find = Find(&own, &vars, BTreeSet::new());
    for t in f.params.iter().map(|p| &p.ty).chain(f.return_type.iter()).chain(f.implicit_groups.iter().flat_map(|g| g.args.iter())) {
        crate::visit::walk_type(&mut find, t);
    }
    find.2.into_iter().filter(|s| names_slot(&p.ty, s)).collect()
}

/// [proj-root-slot] `t` (one of `f`'s signature types) without its own-slot
/// qualifiers ([`own_slot_quals`]), for a reader asking which projections
/// the fn answers: `List<T in ?root>` reads `List<T>`.
pub fn without_own_slots(f: &FnDecl, t: &Type) -> Type {
    let own = own_slot_quals(f);
    struct Strip<'a>(&'a [crate::span::Span]);
    impl MutVisitor for Strip<'_> {
        fn visit_type(&mut self, t: &mut Type) {
            if let Type::Named { qualifiers, .. } = t {
                qualifiers.retain(|q| !self.0.contains(&q.span));
            }
        }
    }
    let mut t = t.clone();
    crate::visit_mut::walk_type(&mut Strip(&own), &mut t);
    t
}

/// [proj-root-slot] The parameters `roots` (written on one of `f`'s types)
/// name: a root as written, and for a slot every parameter whose type
/// writes it, in order, without repeats. `None` names nothing.
pub fn root_params(f: &FnDecl, roots: &[Ident]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for r in roots {
        if is_slot(r) {
            for p in f.params.iter().filter(|p| names_slot(&p.ty, &r.name)) {
                if !out.contains(&p.name.name) {
                    out.push(p.name.name.clone());
                }
            }
        } else if !is_none_root(r) && !out.iter().any(|o| o == root_head(&r.name)) {
            out.push(root_head(&r.name).to_string());
        }
    }
    out
}

/// [proj-root-slot] Whether `t` writes the slot `slot` (with its `?`): in a
/// `in …`, or as a type's binder root (`It(?i)`, `ListIter<T>(?l)`).
pub fn names_slot(t: &Type, slot: &str) -> bool {
    struct Find<'a>(&'a str, bool);
    impl crate::visit::Visitor for Find<'_> {
        fn visit_type_ref(&mut self, r: &TypeRef) {
            self.1 |= r.from.iter().any(|f| f.name == self.0)
                || r.value_args.iter().any(|a| {
                    matches!(a, Type::Named { qualifiers, base } if qualifiers.is_empty() && base.binder && self.0.strip_prefix(SLOT_PREFIX) == Some(base.name.name.as_str()))
                });
        }
    }
    let mut find = Find(slot, false);
    crate::visit::walk_type(&mut find, t);
    find.1
}

/// Whether `t` names `name` as a root: in an `in …`, or among a type's
/// value arguments (a struct's written roots, `Pair<T>(r, ys)`).
pub fn names_root(t: &Type, name: &str) -> bool {
    struct Find<'a>(&'a str, bool);
    impl crate::visit::Visitor for Find<'_> {
        fn visit_type_ref(&mut self, r: &TypeRef) {
            self.1 |= r.from.iter().any(|f| root_head(&f.name) == self.0)
                || r.value_args.iter().any(|a| matches!(a, Type::Named { qualifiers, base } if qualifiers.is_empty() && !base.binder && root_head(&base.name.name) == self.0));
        }
    }
    let mut find = Find(name, false);
    crate::visit::walk_type(&mut find, t);
    find.1
}

/// The slots a type's `in …` qualifiers name, with their `?`.
pub fn slots_in(t: &Type) -> Vec<String> {
    let mut out = Vec::new();
    proj_slots_in(t, &mut out);
    out
}

/// The slots a type's `in …` qualifiers name.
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

const SIG_ROOT: &str = "write `T in r` for a parameter `r` (or a struct root), a root slot `T in ?r` bound at each call, or a plain parameter type, which the call lends";
const FIELD_ROOT: &str = "a struct's field writes `T in r` for one of the struct's roots, declared after its type parameters (`struct Holder(r) { elem: Str in r }`)";
const ASSERT_ROOT: &str = "a type assertion is exact on roots: write the roots the value has (`type!(s: Str in xs)`)";
const STATE_ROOT: &str = "a handler's state field writes `T in x` for the value it projects";

/// [proj-mixed] A writable projection is a place: `None` among its roots
/// (`Mut Player in (squad | None)`) is refused, `proj-mixed:writable`.
fn report_writable_owned(module: &mut Module, diags: &mut Vec<Diagnostic>) {
    struct Find<'a>(&'a mut Vec<Diagnostic>);
    impl crate::visit::Visitor for Find<'_> {
        fn visit_type(&mut self, t: &Type) {
            if let Type::Named { qualifiers, .. } | Type::QualifiedGroup { qualifiers, .. } = t {
                let writable = qualifiers.iter().any(|q| q.name.name == "Mut");
                for q in qualifiers.iter().filter(|q| is_proj_qual(q)) {
                    if writable && q.from.iter().any(is_none_root) && !q.from.iter().all(is_none_root) {
                        self.0.push(Diagnostic::error(messages::proj_mixed_writable(), q.span));
                    }
                }
            }
        }
    }
    let mut find = Find(diags);
    for item in &mut module.items {
        match &*item {
            Item::Struct(s) => {
                for fd in &s.fields {
                    crate::visit::walk_field_decl(&mut find, fd);
                }
            }
            Item::Handler(h) => {
                for fd in &h.state {
                    crate::visit::walk_field_decl(&mut find, fd);
                }
            }
            Item::Type(t) => {
                if let Some(body) = &t.alias {
                    crate::visit::walk_type(&mut find, body);
                }
            }
            _ => {}
        }
        for f in fns_mut(item).into_iter().filter(|f| f.stamped.is_none()) {
            crate::visit::walk_fn(&mut find, f);
        }
    }
}

fn drop_rootless(t: &mut Type) {
    struct Drop;
    impl MutVisitor for Drop {
        fn visit_type(&mut self, t: &mut Type) {
            if let Type::Named { qualifiers, .. } | Type::QualifiedGroup { qualifiers, .. } = t {
                qualifiers.retain_mut(|q| {
                    if !is_proj_qual(q) {
                        return true;
                    }
                    // `in None` alone is no projection; beside a root it says the
                    // value may be owned [proj-mixed].
                    !q.from.iter().all(is_none_root)
                });
            }
        }
    }
    crate::visit_mut::walk_type(&mut Drop, t);
}

/// Outside signatures: `in None` dropped, a slot refused; a type
/// assertion's rootless projection refused ([type-assert], user
/// 2026-11-21), the assertion then left with no type (one mistake, one
/// diagnostic).
struct Rest<'a> {
    diags: &'a mut Vec<Diagnostic>,
    /// The projections whose slots were refused ([`RefusedSlots`]).
    refused: Vec<crate::span::Span>,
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
            // diagnostic); `in None` alone is no projection.
            let had_slot = q.from.iter().any(is_slot);
            if had_slot {
                self.refused.push(q.span);
            }
            // [proj-mixed] `None` beside a root stays: the value may be owned.
            let only_none = q.from.iter().filter(|f| !is_slot(f)).all(is_none_root);
            q.from.retain(|f| !is_slot(f) && !(only_none && is_none_root(f)));
            !q.from.is_empty() || had_slot
        });
    }
}

/// [proj-root-slot] The spans of the projections outside signatures whose
/// root slots [`lower`] refused (`proj-root-slot:outside-signature`), each
/// left a projection with no root: the checker, which refuses a body's
/// rootless types [proj-body-roots], does not refuse them again (one
/// mistake, one diagnostic). Layout of the side table, not tree, as
/// [`WrittenSigs`] is.
#[derive(Clone, Debug, Default)]
pub struct RefusedSlots(pub Vec<crate::span::Span>);

impl PartialEq for RefusedSlots {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

/// [proj-root-slot] Every fn's signature as written in a file (`WrittenSig`),
/// kept by [`lower`] beside the tree. Layout of the side table, not
/// tree: two modules compare equal whatever it holds, and the module's
/// debug form leaves it out.
#[derive(Clone, Debug, Default)]
pub struct WrittenSigs(pub Vec<WrittenSig>);

impl PartialEq for WrittenSigs {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

/// [proj-root-slot] A fn's signature as written: its types, and where each
/// slot occurs in them. Kept for the checker, which reads the slots from
/// here; the declaration is found by its name (`name`'s span).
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
    /// Each implicit group's arguments (`?Next<It, T in ?e>`).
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
    /// A type argument of the base (`List<T in ?r>`'s element).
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
    /// In an `in …`: `chain` is the qualifier's place among the type's
    /// projections, 0 for the outermost (`T in ?r & a` writes `?r`
    /// at 1).
    Proj { chain: usize },
    /// A type variable slotted for its roots, `It(?i)`.
    RootedVar,
    /// A struct root's position: the root's index among the struct type's
    /// written roots (`ListIter<T in ?root>(?l)`).
    StructRoot(usize),
}

impl WrittenSig {
    /// `f`'s signature as written, when [`lower`] records it: not a stamped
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

/// Collects a signature's slot occurrences: a
/// `in …`'s slot roots, a type variable's binder root (`It(?i)`), and a
/// struct type's binder root that some `in …` names (`ListIter<..>(?l)`;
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
                    // [proj-root-slot] A root that may be one of several
                    // places (`Two(t | s)`) is a root, and writes no slot.
                    if a.one_of_roots().is_some() {
                        root += 1;
                        continue;
                    }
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
            Type::Array { elem: inner, .. } | Type::Nullable { inner, .. } | Type::Spread { inner, .. } | Type::Marked { inner, .. } => {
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
            Type::Literal { .. } | Type::QualifiedLiteral { .. } => {}
        }
    }
}
