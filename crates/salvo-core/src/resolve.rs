//! Per-module name resolution.
//!
//! Each source file gets a [`ModuleScope`]: the names visible to code in
//! that file. Visibility rules per docs/language/ [mod-visibility]:
//!
//! * everything declared in the same module,
//! * everything in `std.core.*` (implicitly imported),
//! * everything named by an `import` (with optional `as` alias)
//!   [mod-import].
//!
//! Unresolved and ambiguous imports are reported as errors [mod-import].

use std::collections::{HashMap, HashSet};

use salvo_syntax::ast::{
    Obligation, FnsDecl, EffectAliasDecl, OverPartsDecl,
    EffectDecl, FnDecl, HandlerDecl, ImportDecl, Item, QualifierDecl, RefnDecl, RenameDecl,
    StructDecl, TypeDecl,
};

use crate::decl_id::DeclId;
use crate::diag::FileDiagnostic;
use crate::program::Program;
use crate::source::ModulePath;
use salvo_syntax::messages;
use salvo_syntax::Span;

/// A function together with its identity.
#[derive(Clone, Copy)]
pub struct FnEntry<'p> {
    pub key: DeclId,
    /// The file it is declared in.
    pub file: usize,
    pub decl: &'p FnDecl,
    /// [fn-overload-scope] Which rung of the visibility ladder brought this
    /// overload into scope. Overload selection prefers the *most specific*
    /// rung that has a candidate matching the arguments, so a module's own
    /// `map` wins over `std.core`'s without either being an error.
    pub rung: Rung,
    /// The module that declares it — what `f@core.list(...)` names
    /// [fn-overload-at], and what the scope-override warning points at.
    pub module: &'p ModulePath,
}

/// [fn-overload-scope] The visibility ladder, least specific first (user
/// decision 2026-09-07). The rungs above `Own` are not overload sets and so
/// are not listed here: a fn-typed local, parameter or implicit shadows a
/// name outright (it *is* the function the caller chose), an effect member
/// takes the name before any fn does, and a `rename` introduces a fresh
/// name [fn-rename].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rung {
    /// Implicitly visible `std.core.*`.
    Core,
    /// Swept in by a whole-module `import std.time` [mod-import-module]: less
    /// specific than naming the item, because nothing in the import
    /// mentions this declaration.
    ModuleImport,
    /// Named by an `import` in this file.
    Import,
    /// Declared by this file's own module.
    Own,
}

impl Rung {
    /// How the rung reads in a diagnostic.
    pub fn describe(self) -> &'static str {
        match self {
            Rung::Core => "the standard library",
            Rung::ModuleImport => "a whole-module import in this file",
            Rung::Import => "an import in this file",
            Rung::Own => "this module",
        }
    }
}

/// Where a declaration's *name* is written [lsp-definition]: the file it
/// lives in and the span of its identifier. Recorded for every visible
/// non-fn declaration (fns are identified precisely by [`DeclId`] through
/// the checker's `fn_refs` table) so tooling can jump to definitions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DefSite {
    /// Index into `Program::files`.
    pub file: usize,
    pub span: Span,
}

/// [ctor-fn] A constructor's owner and the qualifiers between the owner and
/// the base name, read from its head relative to the `namespace` block it is
/// written in: `List.Mut.new` has owner `List` and path `["Mut"]`, and
/// `Pool.new` inside `namespace Shapes` has owner `Shapes.Pool` and an empty
/// path. `None` for a head with no type in it (`constructor fn new`).
pub fn ctor_split(f: &FnDecl) -> Option<(String, Vec<&str>)> {
    let name = f.name.name.as_str();
    let written = if f.block.is_empty() { name } else { name.strip_prefix(f.block.as_str())?.strip_prefix('.')? };
    let mut segs: Vec<&str> = written.split('.').collect();
    segs.pop()?;
    let first = segs.first()?;
    let owner = if f.block.is_empty() { first.to_string() } else { format!("{}.{first}", f.block) };
    Some((owner, segs[1..].to_vec()))
}

/// [ctor-fn] Whether two paths are the same set of qualifiers.
pub fn same_set<A: AsRef<str>, B: AsRef<str>>(a: &[A], b: &[B]) -> bool {
    a.len() == b.len() && a.iter().all(|x| b.iter().any(|y| y.as_ref() == x.as_ref()))
}

/// The names visible to one source file.
#[derive(Default, Clone)]
pub struct ModuleScope<'p> {
    pub fns: HashMap<&'p str, Vec<FnEntry<'p>>>,
    pub structs: HashMap<&'p str, &'p StructDecl>,
    /// The file index each visible struct was declared in — what the
    /// same-file discharger rule keys on [linear-group].
    pub struct_files: HashMap<&'p str, usize>,
    pub effects: HashMap<&'p str, &'p EffectDecl>,
    /// The file index each visible effect was declared in — what the
    /// same-file discharger rule keys on for *members* [linear-group]: a
    /// consuming member joins a linear type's discharge set when its effect
    /// is declared in the type's own file.
    pub effect_files: HashMap<&'p str, usize>,
    /// `fns` groups visible here [implicit-group].
    pub fn_groups: HashMap<&'p str, &'p FnsDecl>,
    pub handlers: HashMap<&'p str, &'p HandlerDecl>,
    /// [qual-overload] Visible qualifiers, as **overload sets**: one name may
    /// be declared over several *subject types* (`NonEmpty for List<T>` and
    /// `NonEmpty for Set<T>`), and which one a use means is decided by the
    /// subject, the way a fn overload is decided by its arguments. Almost
    /// every name has exactly one, which is the fast path the checker takes.
    pub qualifiers: HashMap<&'p str, Vec<&'p QualifierDecl>>,
    /// Top-level refinements declared by this file's *own module*
    /// [qual-refn-scope]. Module-scoped and deliberately not importable:
    /// reconciling two qualifiers' conflicting refinements is the
    /// consumer's call, and a library shipping its own reconciliation
    /// would only move the conflict one level up. (A refinement declared
    /// *inside* a qualifier needs no entry here — it travels with the
    /// qualifier, so `qualifiers` already carries it.)
    pub refns: Vec<&'p RefnDecl>,
    /// [fn-rename] `rename fn` declarations of this file's *own module*,
    /// module-scoped and deliberately not importable: a rename removes an
    /// overload from a name, and a library shipping that decision would take
    /// it away from the consumer who has to live with it (the same reasoning
    /// as a top-level `refn`).
    pub renames: Vec<&'p RenameDecl>,
    pub type_aliases: HashMap<&'p str, &'p TypeDecl>,
    /// [effect-alias] `effects IO = […]` groups visible here, with the file
    /// each is declared in: an alias's members resolve where it is written,
    /// like a type alias's target.
    pub effect_aliases: HashMap<&'p str, (&'p EffectAliasDecl, usize)>,
    /// [call-over] `over Key = …` part lists visible here, with the file each
    /// is declared in: a list's types resolve where it is written.
    pub over_parts: HashMap<&'p str, (&'p OverPartsDecl, usize)>,
    /// `intrinsic type` declarations visible here.
    pub opaque_types: HashMap<&'p str, &'p TypeDecl>,
    /// The file index each visible opaque type was declared in — what the
    /// same-file discharger rule keys on for a `linear intrinsic type`
    /// [linear-group], exactly as `struct_files` does for a `linear struct`.
    pub opaque_type_files: HashMap<&'p str, usize>,
    /// Effect-member fn name -> (owning effect, member decl).
    /// [effect-member-overload] Effect members callable in this scope, by
    /// name. Several effects may declare the same member name (user
    /// decision 2026-09-14); a call disambiguates by which effect is
    /// available, or explicitly with `member@Effect(…)` [effect-at].
    pub effect_members: HashMap<&'p str, Vec<(&'p EffectDecl, &'p FnDecl)>>,
    /// Visible name -> modules that declare it (under this name; aliased
    /// imports record the alias). Drives module reachability
    /// [mod-used-only] and generated backend imports.
    pub name_origins: HashMap<&'p str, Vec<&'p ModulePath>>,
    /// [obligation-by] Every module this file can see: its own, `std.core.*`, a
    /// test annex's tested module and implicit ones, and each import's
    /// (whole or by item) — every module whose declarations the scope took
    /// in, whether or not any name of it survived. A `by` path names only
    /// these.
    pub modules: Vec<&'p ModulePath>,
    /// Visible name -> where its declaration's identifier is written
    /// [lsp-definition]. Non-fn declarations and effect members; fns are
    /// resolved through the checker's `fn_refs` (overload-precise).
    pub def_sites: HashMap<&'p str, DefSite>,
    /// [fn-reach] The namespaced fns of `fns` by every trailing part of
    /// their full name short of all of it (`A.B.get` under `B.get` and
    /// `get`), built on first use from `fns`, which is final by then.
    pub(crate) reach_tails: std::sync::OnceLock<HashMap<String, Vec<String>>>,
    /// [ctor-sugar] The constructors of `fns` by the type or qualifier whose
    /// namespace they are in (`List.Mut.new` under `List`): the flat names of
    /// every `constructor fn`, built on first use.
    pub(crate) ctor_owners: std::sync::OnceLock<HashMap<String, Vec<String>>>,
}

impl<'p> ModuleScope<'p> {
    /// [fn-reach] The fns a written name reaches: those declared under that
    /// full name, then the namespaced ones whose full name ends in it at a
    /// segment boundary (`get` reaches `Idx.get` and `List.get`; `Idx.get`
    /// reaches `IntBuffer.Idx.get`). One filter for a call, a dot call, an
    /// implicit and a by-name value. Candidates come in the order of their
    /// full names, so the order does not depend on hashing.
    pub fn reach(&self, name: &str) -> Vec<FnEntry<'p>> {
        let mut out: Vec<FnEntry<'p>> = self.fns.get(name).cloned().unwrap_or_default();
        if let Some(keys) = self.reach_tails().get(name) {
            for key in keys {
                out.extend(self.fns[key.as_str()].iter().copied());
            }
        }
        out
    }

    /// [ctor-sugar] The constructors the call `Q1 … Qn T(args)` chooses among:
    /// those in namespace `T` whose path, read as a set, is `{Q1 … Qn}`, in
    /// the order of their full names.
    pub fn constructors(&self, owner: &str, quals: &[&str]) -> Vec<FnEntry<'p>> {
        let mut out = Vec::new();
        for key in self.ctor_owners().get(owner).into_iter().flatten() {
            out.extend(self.fns[key.as_str()].iter().filter(|e| {
                e.decl.is_constructor && ctor_split(e.decl).is_some_and(|(o, path)| o == owner && same_set(&path, quals))
            }).copied());
        }
        out
    }

    /// [ctor-sugar] Whether `owner` has any constructor in scope.
    pub fn has_constructors(&self, owner: &str) -> bool {
        self.ctor_owners().contains_key(owner)
    }

    /// [ctor-sugar] The paths of `owner`'s constructors in scope, each once, as
    /// written (`["Mut"]` for `List.Mut.new`, empty for `List.new`).
    pub fn constructor_paths(&self, owner: &str) -> Vec<Vec<String>> {
        let mut out: Vec<Vec<String>> = Vec::new();
        for key in self.ctor_owners().get(owner).into_iter().flatten() {
            for e in self.fns[key.as_str()].iter().filter(|e| e.decl.is_constructor) {
                if let Some((o, path)) = ctor_split(e.decl) {
                    if o == owner && !out.iter().any(|p| same_set(p, &path)) {
                        out.push(path.iter().map(|q| q.to_string()).collect());
                    }
                }
            }
        }
        out
    }

    fn ctor_owners(&self) -> &HashMap<String, Vec<String>> {
        self.ctor_owners.get_or_init(|| {
            let mut owners: HashMap<String, Vec<String>> = HashMap::new();
            for (key, entries) in &self.fns {
                for e in entries.iter().filter(|e| e.decl.is_constructor) {
                    if let Some((owner, _)) = ctor_split(e.decl) {
                        let keys = owners.entry(owner).or_default();
                        if !keys.iter().any(|k| k == key) {
                            keys.push(key.to_string());
                        }
                    }
                }
            }
            for keys in owners.values_mut() {
                keys.sort_unstable();
            }
            owners
        })
    }

    /// [fn-reach] Whether `reach(name)` is empty.
    pub fn reaches(&self, name: &str) -> bool {
        self.fns.contains_key(name) || self.reach_tails().contains_key(name)
    }

    fn reach_tails(&self) -> &HashMap<String, Vec<String>> {
        self.reach_tails.get_or_init(|| {
            let mut tails: HashMap<String, Vec<String>> = HashMap::new();
            for key in self.fns.keys().copied() {
                let mut rest = key;
                while let Some(dot) = rest.find('.') {
                    rest = &rest[dot + 1..];
                    tails.entry(rest.to_string()).or_default().push(key.to_string());
                }
            }
            for keys in tails.values_mut() {
                keys.sort_unstable();
            }
            tails
        })
    }

    /// Whether `name` refers to a declared qualifier.
    pub fn is_qualifier(&self, name: &str) -> bool {
        self.qualifiers.contains_key(name)
    }

    /// [mod-export] Whether *anything* in this scope goes by `name` — a fn, a
    /// type, an effect and its members, a handler, a qualifier, a group.
    ///
    /// Used to decide whether an unresolved-name diagnostic has a visibility
    /// story to tell. A name that is here but of the wrong *kind* — a qualifier
    /// written where a type belongs — must not be told it is unexported, even
    /// when some other module happens to declare it privately.
    pub fn declares_name(&self, name: &str) -> bool {
        self.fns.contains_key(name)
            || self.structs.contains_key(name)
            || self.effects.contains_key(name)
            || self.effect_members.contains_key(name)
            || self.handlers.contains_key(name)
            || self.qualifiers.contains_key(name)
            || self.fn_groups.contains_key(name)
            || self.type_aliases.contains_key(name)
            || self.opaque_types.contains_key(name)
            || self.effect_aliases.contains_key(name)
            || self.over_parts.contains_key(name)
    }

}

pub struct Resolution<'p> {
    /// One scope per file, aligned with `program.files`.
    pub scopes: Vec<ModuleScope<'p>>,
    /// [decl-id] The same scopes by declaration id (empty for a scopes-only
    /// resolution): `scopes` is their view over this program.
    pub scope_ids: Vec<std::sync::Arc<crate::scope_ids::ScopeIds>>,
    /// [decl-id] What building each file's scope reported (handed in with
    /// a scope given by id).
    pub scope_errors: Vec<std::sync::Arc<Vec<FileDiagnostic>>>,
    /// [name-table] Every written type-position name, resolved where it is
    /// written: the file and scope of each reference, and what it means there.
    pub names: crate::names::Names<'p>,
    /// Whole-program declaration index: name -> (declaring module,
    /// importable item). For most declarations the item is the name
    /// itself; for effect members it is the owning *effect* (importing
    /// the effect brings its members). Drives import suggestions on
    /// unresolved-name diagnostics [diag-import-suggest].
    pub declared_in: HashMap<&'p str, Vec<(&'p ModulePath, &'p str)>>,
    /// [mod-export] The same index for declarations that are *not* exported:
    /// name -> the modules that declare it privately. Nothing resolves through
    /// it. It exists so an unresolved name can be told it exists and is
    /// private, instead of being told it does not exist and offered an import
    /// that could not work.
    pub private_in: HashMap<&'p str, Vec<&'p ModulePath>>,
    /// [fn-attached] Which type each function is **declared on**, for the
    /// functions that are: those written inside a struct body (the AST carries
    /// it, set when they were hoisted) and those that are their file's
    /// fulfilment of one of a struct's obligations. Computed here because the
    /// import rule needs it — a function declared on a type travels with the
    /// type — and imports are resolved before anything is checked.
    pub attached: HashMap<DeclId, String>,
    /// Resolution errors (unresolved/ambiguous imports) [diag-structured].
    pub errors: Vec<FileDiagnostic>,
    /// [decl-id] Every declaration's id and where it is.
    pub decls: std::sync::Arc<crate::decl_id::DeclIndex>,
    /// [comptime-hygiene] The scopes stamped bodies are checked in: the
    /// template file's types, effects, handlers and qualifiers (privates
    /// included) with the stamping file's filling the gaps, and the stamping
    /// file's fns — what a position the template writes no name for (an
    /// interpolation's `to_str`, an operator's `cmp`) takes. One per
    /// (stamping file, template file) pair. A fn name the template writes
    /// resolves by the name table instead ([`crate::names::Names`]).
    pub stamp_scopes: Vec<ModuleScope<'p>>,
    /// [comptime-hygiene] Which of `stamp_scopes` a stamped fn is checked
    /// in, by the fn declaration's address.
    pub fn_stamp_scope: HashMap<usize, usize>,
    /// [op-unique-shape] The declarations refused for their placement, by
    /// address: left out of every candidate set (ROADMAP 0ag).
    pub refused_shapes: HashSet<usize>,
    /// [op-unique-shape] The refused fns, by module and name: a
    /// `name@module` naming one is not "no `name` in `module`" (ROADMAP 0ar).
    pub refused_names: HashSet<(String, String)>,
}

impl<'p> Resolution<'p> {
    /// [comptime-hygiene] The scope a written reference resolves in.
    pub fn scope_at(&self, at: crate::names::At) -> &ModuleScope<'p> {
        let crate::names::At::File(f) = at;
        &self.scopes[f as usize]
    }

    /// [name-table] The file that wrote `r`, when resolution walked it.
    pub fn file_of(&self, r: &salvo_syntax::ast::TypeRef) -> Option<usize> {
        self.names.original(r).map(|w| w.file as usize)
    }
}

/// [comptime-hygiene] A stamped body's scope: what the template's file sees
/// of every kind but fns, the stamping file's filling the gaps (a type the
/// template names means the template's — user decision 2026-10-30, reversing
/// "the site wins" of 2026-10-20), and the stamping file's own fns and
/// effect members, which the positions a template writes no name for take.
fn stamp_scope<'p>(site: &ModuleScope<'p>, template: &ModuleScope<'p>) -> ModuleScope<'p> {
    let mut out = template.clone();
    out.fns = site.fns.clone();
    out.effect_members = site.effect_members.clone();
    out.refns = site.refns.clone();
    out.renames = site.renames.clone();
    out.modules = site.modules.clone();
    fn fill<K: std::hash::Hash + Eq + Copy, V: Clone>(out: &mut HashMap<K, V>, from: &HashMap<K, V>) {
        for (k, v) in from {
            out.entry(*k).or_insert_with(|| v.clone());
        }
    }
    fill(&mut out.structs, &site.structs);
    fill(&mut out.struct_files, &site.struct_files);
    fill(&mut out.effects, &site.effects);
    fill(&mut out.effect_files, &site.effect_files);
    fill(&mut out.fn_groups, &site.fn_groups);
    fill(&mut out.handlers, &site.handlers);
    fill(&mut out.qualifiers, &site.qualifiers);
    fill(&mut out.type_aliases, &site.type_aliases);
    fill(&mut out.effect_aliases, &site.effect_aliases);
    fill(&mut out.over_parts, &site.over_parts);
    fill(&mut out.opaque_types, &site.opaque_types);
    fill(&mut out.opaque_type_files, &site.opaque_type_files);
    fill(&mut out.name_origins, &site.name_origins);
    fill(&mut out.def_sites, &site.def_sites);
    out
}

/// [comptime-hygiene] The stamp scopes, which fn is checked in which, every
/// stamped fn's template file, and the template file of each type reference
/// of a stamped fn's copy of its template's text: one scope per (stamping
/// file, template file) pair of different files (a template of the
/// stamping file sees what the site does).
#[allow(clippy::type_complexity)]
fn stamp_scopes<'p>(
    program: Sources<'_, 'p>,
    scopes: &[ModuleScope<'p>],
) -> (Vec<ModuleScope<'p>>, HashMap<usize, usize>, HashMap<usize, usize>, HashMap<usize, usize>) {
    use salvo_syntax::visit::{self as v, Visitor};
    /// Each type reference whose expansion says which file wrote it: the
    /// template's text (`text`, the template's file `template`), or a
    /// splice (`ExpansionKind::Splice`, its own file).
    struct Refs<'m> {
        stamp: &'m salvo_syntax::ast::Stamp,
        text: &'m std::collections::HashSet<u32>,
        template: Option<usize>,
        out: &'m mut HashMap<usize, usize>,
    }
    impl Visitor for Refs<'_> {
        fn visit_type_ref(&mut self, t: &salvo_syntax::ast::TypeRef) {
            let expn = t.name.span.expn;
            if expn == 0 {
                return;
            }
            let addr = t as *const salvo_syntax::ast::TypeRef as usize;
            match self.stamp.expansion(expn).map(|e| &e.kind) {
                Some(salvo_syntax::ast::ExpansionKind::Splice { file }) => {
                    self.out.insert(addr, *file);
                }
                _ => {
                    if let (Some(t), true) = (self.template, self.text.contains(&expn)) {
                        self.out.insert(addr, t);
                    }
                }
            }
        }
    }
    let mut out: Vec<ModuleScope<'p>> = Vec::new();
    let mut by_pair: HashMap<(usize, usize), usize> = HashMap::new();
    let mut fns: HashMap<usize, usize> = HashMap::new();
    let mut templates: HashMap<usize, usize> = HashMap::new();
    let mut refs: HashMap<usize, usize> = HashMap::new();
    for (site, ast) in program.modules.iter().enumerate() {
        for item in &ast.items {
            let Item::Fn(f) = item else { continue };
            let Some(stamp) = &f.stamped else { continue };
            // [comptime-hygiene] A splice reads where it was written, in a
            // stamp or an expansion in place alike.
            let template = stamp.template_file.filter(|&t| t < scopes.len() && t != site);
            let text = crate::names::template_text(stamp);
            v::walk_fn(&mut Refs { stamp, text: &text, template, out: &mut refs }, f);
            let Some(t) = template else { continue };
            let addr = f as *const FnDecl as usize;
            templates.insert(addr, t);
            let idx = *by_pair.entry((site, t)).or_insert_with(|| {
                out.push(stamp_scope(&scopes[site], &scopes[t]));
                out.len() - 1
            });
            fns.insert(addr, idx);
        }
    }
    (out, fns, templates, refs)
}

impl Resolution<'_> {
    /// [mod-export] What to add to an unresolved-name diagnostic when the name
    /// does exist elsewhere in the program, unexported. `None` when the name is
    /// genuinely nowhere, which leaves that diagnostic exactly as it was.
    pub fn export_note(&self, name: &str) -> Option<String> {
        let modules = self.private_in.get(name)?;
        let mut names: Vec<String> = modules.iter().map(|m| m.to_string()).collect();
        names.sort();
        names.dedup();
        let first = names.first()?;
        Some(match names.len() {
            1 => format!(
                ": it is declared in module `{first}` but not exported — write `export` \
                 in front of that declaration to let it out of its own file"
            ),
            n => format!(
                ": it is declared privately in {n} modules (`{first}` among them) — \
                 write `export` in front of the declaration you mean"
            ),
        })
    }

    /// Import paths (`module.Item`) that would bring `name` into scope,
    /// sorted and deduplicated [diag-import-suggest]. Non-`std.core` modules
    /// only: `std.core.*` is implicitly visible, so an unknown name is never
    /// fixed by importing it from core.
    pub fn import_candidates(&self, name: &str) -> Vec<String> {
        let mut paths: Vec<String> = self
            .declared_in
            .get(name)
            .map(|entries| {
                entries
                    .iter()
                    .filter(|(module, _)| !module.is_std_core())
                    .map(|(module, item)| format!("{module}.{item}"))
                    .collect()
            })
            .unwrap_or_default();
        paths.sort();
        paths.dedup();
        paths
    }
}

/// One module's own declarations, prior to visibility merging. Non-fn
/// items carry their declaring file index so collision diagnostics
/// [mod-collision] can point at the right file.
#[derive(Default)]
struct ModuleItems<'p> {
    fns: Vec<(DeclId, usize, &'p FnDecl)>,
    structs: Vec<(usize, &'p StructDecl)>,
    effects: Vec<(usize, &'p EffectDecl)>,
    fn_groups: Vec<(usize, &'p FnsDecl)>,
    handlers: Vec<(usize, &'p HandlerDecl)>,
    qualifiers: Vec<(usize, &'p QualifierDecl)>,
    /// Top-level refinements [qual-refn-scope]: module-scoped, so they are
    /// collected per module and added to the scope of every file of that
    /// module — and to no other.
    refns: Vec<&'p RefnDecl>,
    /// [fn-rename] Module-scoped, like `refns`.
    renames: Vec<&'p RenameDecl>,
    type_aliases: Vec<(usize, &'p TypeDecl)>,
    opaque_types: Vec<(usize, &'p TypeDecl)>,
    /// [effect-alias] `effects X = […]` declarations.
    effect_aliases: Vec<(usize, &'p EffectAliasDecl)>,
    /// [call-over] `over Key = …` part lists.
    over_parts: Vec<(usize, &'p OverPartsDecl)>,
    /// [mod-namespace] The dotted namespace paths declared anywhere in this
    /// module's files (`AttributeValue`, `Outer`, `Outer.Inner`). A whole-
    /// namespace import (`import mod.X`) brings every member under one of
    /// these prefixes; a pure namespace has no declaration of its own, so
    /// this is how the import resolver knows the name is a namespace.
    namespaces: Vec<&'p str>,
    /// [name-kind] The paths of this module's `namespace` blocks, which a
    /// type, qualifier or effect of the same name must not repeat.
    blocks: Vec<&'p str>,
}

/// [fn-reach] Whether `full` is a namespaced fn name that `base` (one
/// lowercase segment) is the base name of: `Heap.peek` for `peek`.
fn is_namespaced_base(full: &str, base: &str) -> bool {
    base.starts_with(|c: char| c.is_lowercase())
        && !base.contains('.')
        && full.len() > base.len()
        && full.ends_with(base)
        && full.as_bytes()[full.len() - base.len() - 1] == b'.'
}

impl<'p> ModuleItems<'p> {
    fn has_name(&self, name: &str) -> bool {
        self.name_ref(name).is_some()
    }

    /// [mod-import] Whether this module declares `name`, or a namespaced fn
    /// whose base name is `name` ([fn-reach]).
    fn has_name_or_base(&self, name: &str) -> bool {
        self.has_name(name) || self.fns.iter().any(|(_, _, f)| is_namespaced_base(&f.name.name, name))
    }

    /// [mod-import] [mod-export] Whether this module exports `name`, or a
    /// namespaced fn whose base name is `name` ([fn-reach]).
    fn exports_name_or_base(&self, name: &str) -> bool {
        self.exports_name(name) || self.fns.iter().any(|(_, _, f)| f.exported && is_namespaced_base(&f.name.name, name))
    }

    /// [mod-export] Whether this module declares `name` **and** lets it out.
    /// An import names a declaration in someone else's module, so this — not
    /// `has_name` — is what an import may resolve to. Effect *members* count
    /// as their effect's: importing an effect brings its members, and a member
    /// has no visibility of its own.
    fn exports_name(&self, name: &str) -> bool {
        let hit = |n: &str, exported: bool| n == name && exported;
        self.fns.iter().any(|(_, _, f)| hit(&f.name.name, f.exported))
            || self.structs.iter().any(|(_, s)| hit(&s.name.name, s.exported))
            || self.effects.iter().any(|(_, e)| {
                hit(&e.name.name, e.exported)
                    || (e.exported && e.fns.iter().any(|f| f.name.name == name))
            })
            || self
                .fn_groups
                .iter()
                .any(|(_, g)| hit(&g.name.name, g.exported))
            || self.handlers.iter().any(|(_, h)| hit(&h.name.name, h.exported))
            || self
                .qualifiers
                .iter()
                .any(|(_, q)| hit(&q.name.name, q.exported))
            || self
                .type_aliases
                .iter()
                .any(|(_, t)| hit(&t.name.name, t.exported))
            || self
                .opaque_types
                .iter()
                .any(|(_, t)| hit(&t.name.name, t.exported))
            || self
                .effect_aliases
                .iter()
                .any(|(_, a)| hit(&a.name.name, a.exported))
            || self.over_parts.iter().any(|(_, o)| hit(&o.name.name, o.exported))
    }

    /// The declaration's own `&'p str` for `name`, so a synthesized
    /// lookup key (a dot-name assembled from import path segments
    /// [name-dot]) can be exchanged for one that lives as long as the
    /// program.
    fn name_ref(&self, name: &str) -> Option<&'p str> {
        let hit = |n: &'p str| (n == name).then_some(n);
        self.fns
            .iter()
            .find_map(|(_, _, f)| hit(f.name.name.as_str()))
            .or_else(|| self.structs.iter().find_map(|(_, s)| hit(s.name.name.as_str())))
            .or_else(|| self.effects.iter().find_map(|(_, e)| hit(e.name.name.as_str())))
            .or_else(|| {
                self.fn_groups
                    .iter()
                    .find_map(|(_, g)| hit(g.name.name.as_str()))
            })
            .or_else(|| self.handlers.iter().find_map(|(_, h)| hit(h.name.name.as_str())))
            .or_else(|| {
                self.qualifiers
                    .iter()
                    .find_map(|(_, q)| hit(q.name.name.as_str()))
            })
            .or_else(|| {
                self.type_aliases
                    .iter()
                    .find_map(|(_, t)| hit(t.name.name.as_str()))
            })
            .or_else(|| {
                self.opaque_types
                    .iter()
                    .find_map(|(_, t)| hit(t.name.name.as_str()))
            })
            .or_else(|| {
                self.effect_aliases
                    .iter()
                    .find_map(|(_, a)| hit(a.name.name.as_str()))
            })
            .or_else(|| self.over_parts.iter().find_map(|(_, o)| hit(o.name.name.as_str())))
    }

    /// `(kind, name, file, span)` of every non-fn item, for collision
    /// detection [mod-collision]. Fns are exempt: same-name fns form
    /// overload sets.
    /// [mod-collision] Non-fn declarations, with the *subject* that
    /// distinguishes same-named qualifiers [qual-overload]: `NonEmpty of
    /// List<T>` and `NonEmpty of Set<T>` are two declarations, not a
    /// duplicate, so the collision key carries the `for` type's base name.
    /// A generic `for` (`qualifier Ok<T> for T`) has no base name and so
    /// collides with everything of its name — which is the conservative
    /// answer, since it would accept the same subjects.
    fn non_fn_names(&self) -> Vec<(NameKind, &'p str, Option<String>, usize, Span)> {
        let mut out = Vec::new();
        for (f, s) in &self.structs {
            out.push((NameKind::Struct, s.name.name.as_str(), None, *f, s.name.span));
        }
        for (f, e) in &self.effects {
            out.push((NameKind::Effect, e.name.name.as_str(), None, *f, e.name.span));
        }
        for (f, g) in &self.fn_groups {
            out.push((NameKind::FnGroup, g.name.name.as_str(), None, *f, g.name.span));
        }
        for (f, h) in &self.handlers {
            out.push((NameKind::Handler, h.name.name.as_str(), None, *f, h.name.span));
        }
        for (f, q) in &self.qualifiers {
            out.push((
                NameKind::Qualifier,
                q.name.name.as_str(),
                crate::refine::of_base(&q.of, &q.generics),
                *f,
                q.name.span,
            ));
        }
        for (f, t) in &self.type_aliases {
            out.push((NameKind::TypeAlias, t.name.name.as_str(), None, *f, t.name.span));
        }
        for (f, t) in &self.opaque_types {
            out.push((NameKind::OpaqueType, t.name.name.as_str(), None, *f, t.name.span));
        }
        // [effect-alias] One namespace with the effects: an effect list names
        // either.
        for (f, a) in &self.effect_aliases {
            out.push((NameKind::Effect, a.name.name.as_str(), None, *f, a.name.span));
        }
        for (f, o) in &self.over_parts {
            out.push((NameKind::OverParts, o.name.name.as_str(), None, *f, o.name.span));
        }
        out
    }

    /// [call-over] The declaration of another kind that shares a part
    /// list's name in this module: a type or an effect (a part list shares
    /// their names), described for `mod-collision:part-list`.
    fn beside_part_list(&self, name: &str) -> Option<String> {
        let hit = |n: &str| n == name;
        if self.structs.iter().any(|(_, s)| hit(&s.name.name)) {
            Some("a struct".to_string())
        } else if self.type_aliases.iter().chain(&self.opaque_types).any(|(_, t)| hit(&t.name.name)) {
            Some("a type".to_string())
        } else if self.effects.iter().any(|(_, e)| hit(&e.name.name)) || self.effect_aliases.iter().any(|(_, a)| hit(&a.name.name)) {
            Some("an effect".to_string())
        } else {
            None
        }
    }

}

/// The namespace of a non-fn declaration, for collision detection
/// [mod-collision]: same-kind same-name declarations collide; different
/// kinds live in different lookup tables.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum NameKind {
    Struct,
    Effect,
    Handler,
    Qualifier,
    TypeAlias,
    OpaqueType,
    FnGroup,
    /// [call-over] A named part list.
    OverParts,
}

impl NameKind {
    fn describe(self) -> &'static str {
        match self {
            NameKind::Struct => "struct",
            NameKind::FnGroup => "fns group",
            NameKind::Effect => "effect",
            NameKind::Handler => "handler",
            NameKind::Qualifier => "qualifier",
            NameKind::TypeAlias => "type alias",
            NameKind::OpaqueType => "type",
            NameKind::OverParts => "part list",
        }
    }
}

/// Visibility precedence of a scope entry [mod-collision]: own-module
/// declarations override implicit `std.core.*` visibility, and explicit
/// imports override `std.core.*`; everything else is a collision. A
/// whole-module import [mod-import-module] sits between the two: it
/// overrides `std.core.*` and is overridden, silently, by anything more
/// specific.
#[derive(Clone, Copy, PartialEq)]
enum Level {
    Core,
    ModuleImport,
    Own,
    Import,
}

impl Level {
    /// [fn-overload-scope] The same distinction, as the ladder rung an
    /// overload entry records.
    fn rung(self) -> Rung {
        match self {
            Level::Core => Rung::Core,
            Level::ModuleImport => Rung::ModuleImport,
            Level::Own => Rung::Own,
            Level::Import => Rung::Import,
        }
    }
}

/// [test-implicit-import] The standard library's test module, `std.test`
/// (this is the segment after `std`). Implicitly available in
/// every test annex and nowhere else (user decision 2026-09-23), which is why
/// no test file ever writes an import for the assertions it uses.
pub const TEST_MODULE: &str = salvo_syntax::known::TEST_MODULE;

/// [test-implicit-import] [throw] The non-resumption module, `std.throw`. Also
/// implicitly available in a test annex, because the harness puts
/// `[Throw<Failure>]` on a test body [test-body] and an assertion throws: a
/// test file importing it would be importing something it never wrote
/// (2026-09-26, when `throw` left `std.core`).
pub const THROW_MODULE: &str = salvo_syntax::known::THROW_MODULE;

/// [test-implicit-import] [prop-gen] Property testing's generators,
/// `std.test.random` (the segment after `std.test`): implicitly available in
/// a test annex too, since a property's parameters need them (user decision
/// 2026-11-05).
pub const TEST_RANDOM_MODULE: &str = "random";

/// [test-implicit-import] [test-property] The property driver,
/// `std.test.property`: implicitly available in a test annex, since a
/// property test's generated code and `check` live there.
pub const TEST_PROPERTY_MODULE: &str = "property";

/// [test-kind] The test kinds std ships, `std.test.kinds`: implicitly available
/// in a test annex, which is how `test property …` finds `property`.
pub const TEST_KINDS_MODULE: &str = "kinds";

pub fn resolve(program: &Program) -> Resolution<'_> {
    resolve_given(program, &[])
}

/// [lsp-scope-cache] [`resolve`] with some files' scopes over the stamped
/// program `extra` (by id, as an earlier analysis built them): what the
/// interfaces do not give, these may.
pub fn resolve_given<'p>(program: &'p Program, extra: &[Option<GivenScope>]) -> Resolution<'p> {
    // [comptime-instantiate] [decl-id] An expanded program comes with the
    // interfaces comptime stamped against: every file's scope by id, built
    // once over the unstamped program. A scope that took in no module the
    // stamping changed (added a clause's members to, or took a template out
    // of) is the same over the stamped program, so it is viewed; the rest
    // are built (the pipeline record C4 B).
    if let Some(interfaces) = &program.interfaces {
        let given: Vec<Option<GivenScope>> = interfaces
            .scope_ids
            .iter()
            .zip(&interfaces.scope_errors)
            .map(|(ids, errors)| {
                let changed = ids.modules.iter().any(|m| interfaces.changed.contains(*m));
                (!changed).then(|| GivenScope { ids: ids.clone(), errors: errors.clone() })
            })
            .zip(extra.iter().cloned().chain(std::iter::repeat(None)))
            .zip(interfaces.stamped.iter().cloned().chain(std::iter::repeat(None)))
            .map(|((g, e), st)| g.or(e).or(st))
            .collect();
        if given.len() == program.files.len() {
            let r = resolve_impl(&program.files, &program.modules, &|_| true, false, &given);
            // [decl-id] What a resolution viewing the interfaces gives is what
            // building every scope over the stamped program gives.
            #[cfg(debug_assertions)]
            {
                let full = resolve_sources(&program.files, &program.modules);
                for (i, (a, b)) in r.scopes.iter().zip(&full.scopes).enumerate() {
                    if let Err(e) = crate::scope_ids::same(a, b) {
                        panic!("[decl-id] the scope of `{}` through the interfaces is not the scope built: {e}", program.files[i].name);
                    }
                }
                let shown = |r: &Resolution<'_>| r.errors.iter().map(|d| (d.file, d.span, d.message.clone())).collect::<Vec<_>>();
                assert_eq!(shown(&r), shown(&full), "[decl-id] resolution through the interfaces reports otherwise");
            }
            return r;
        }
    }
    if extra.len() == program.files.len() {
        return resolve_impl(&program.files, &program.modules, &|_| true, false, extra);
    }
    resolve_sources(&program.files, &program.modules)
}

/// [decl-id] A file's scope handed to resolution rather than built: by id,
/// with the diagnostics building it reported.
#[derive(Clone)]
pub struct GivenScope {
    pub ids: std::sync::Arc<crate::scope_ids::ScopeIds>,
    pub errors: std::sync::Arc<Vec<FileDiagnostic>>,
}

/// [comptime-instantiate] [decl-id] The interfaces of an unstamped program
/// (the pipeline record C4 B): every file's scope by id and what building it
/// reported, over the program's declarations as written. What comptime
/// looks names up in, and what the stamped program's resolution views
/// again; `changed` is the modules stamping changed the declarations of.
pub struct Interfaces {
    pub scope_ids: Vec<std::sync::Arc<crate::scope_ids::ScopeIds>>,
    pub scope_errors: Vec<std::sync::Arc<Vec<FileDiagnostic>>>,
    pub decls: std::sync::Arc<crate::decl_id::DeclIndex>,
    pub changed: HashSet<ModulePath>,
    /// [lsp-scope-cache] Scopes over the stamped program an earlier
    /// resolution built that still stand (a cache's), by file: what the
    /// stamped program's resolution takes where the interfaces do not.
    pub stamped: Vec<Option<GivenScope>>,
}

/// [comptime-instantiate] The interfaces of `modules` before stamping, with
/// the scopes `given` (an earlier analysis's).
impl<'p> Resolution<'p> {
    /// [qual-identity] The key a **written** qualifier reference means where
    /// it is written, picked among same-named ones by the written subject's
    /// base name (`base`; `names::pick_qual_key`): what everything outside
    /// the checker that reads a qualifier off the text uses (the contracts,
    /// the refinements, the IR). The name itself for a compiler qualifier.
    pub fn qual_key(&self, symbols: &crate::program::Symbols<'p>, q: &salvo_syntax::ast::TypeRef, base: Option<&str>) -> String {
        match self.names.written(q) {
            Some(w) => self.names.meaning(w).qual_key(symbols, base).map(str::to_string).unwrap_or_else(|| q.name.name.clone()),
            None => q.name.name.clone(),
        }
    }
}

pub fn interfaces<M: crate::decl_id::ModuleRef>(files: &[crate::source::SourceFile], modules: &[M], given: &[Option<GivenScope>]) -> Interfaces {
    let r = resolve_impl(files, modules, &|_| true, true, given);
    Interfaces { scope_ids: r.scope_ids, scope_errors: r.scope_errors, decls: r.decls, changed: HashSet::new(), stamped: Vec::new() }
}

/// The files and their ASTs, aligned: what resolution reads of a program.
#[derive(Clone, Copy)]
struct Sources<'s, 'p> {
    files: &'p [crate::source::SourceFile],
    modules: &'s [&'p salvo_syntax::ast::Module],
}

/// [comptime-instantiate] [type-identity] Resolution over files and ASTs not
/// (yet) a `Program`: the comptime expansion resolves the unstamped program
/// to look its names up through each file's scope.
pub fn resolve_sources<'p, M: crate::decl_id::ModuleRef>(
    files: &'p [crate::source::SourceFile],
    modules: &'p [M],
) -> Resolution<'p> {
    resolve_impl(files, modules, &|_| true, false, &[])
}

fn resolve_impl<'p, M: crate::decl_id::ModuleRef>(
    files: &'p [crate::source::SourceFile],
    modules: &'p [M],
    scoped: &dyn Fn(usize) -> bool,
    scopes_only: bool,
    given: &[Option<GivenScope>],
) -> Resolution<'p> {
    let modules_in = modules;
    let modules: Vec<&'p salvo_syntax::ast::Module> = modules.iter().map(|m| m.borrow()).collect();
    let program = Sources { files, modules: &modules };
    // [decl-id] Every declaration's id, before anything refers to one.
    let t = crate::timing::phase("    resolve: decl ids");
    let decls = std::sync::Arc::new(crate::decl_id::DeclIndex::build(files, modules_in));
    drop(t);
    // Pass 1: collect each module's own declarations (all files of the
    // module contribute).
    let mut by_module: HashMap<&ModulePath, ModuleItems<'_>> = HashMap::new();
    let mut unexpanded_iter_fns: Vec<FileDiagnostic> = Vec::new();
    // [std-root] Whether a file is the standard library's: std's own, or a
    // test annex of an on-disk std file of this tree (a `std = true` tree's
    // annexes are never `is_std` [test-file]).
    let std_owned = |file: &crate::source::SourceFile| {
        file.is_std
            // [doc-example] An example's module is named under the module it
            // documents, which may be std's; no program can import it.
            || file.doc_example.is_some()
            || (file.is_test && {
                let tested = &file.module.0[..file.module.0.len().saturating_sub(1)];
                program
                    .files
                    .iter()
                    .any(|f| f.is_shadow && f.dependency.is_none() && f.module.0 == tested)
            })
    };
    for (file_idx, (file, ast)) in program.files.iter().zip(program.modules).enumerate() {
        // [std-root] `std` is a reserved root: only the standard library —
        // the embedded copy, a `std = true` tree, a `std = true` dependency —
        // declares modules under it.
        if file.module.is_std_rooted() && !std_owned(file) {
            unexpanded_iter_fns.push(FileDiagnostic::error(
                file_idx,
                Span::new(0, 0),
                messages::std_root_reserved_module(&file.module, crate::STD_ROOT),
            ));
        }
        let items = by_module.entry(&file.module).or_default();
        for ns in &ast.namespaces {
            if !items.namespaces.contains(&ns.as_str()) {
                items.namespaces.push(ns.as_str());
            }
        }
        for b in &ast.blocks {
            if !items.blocks.contains(&b.as_str()) {
                items.blocks.push(b.as_str());
            }
        }
        for (item_idx, item) in ast.items.iter().enumerate() {
            match item {
                // [test-kind] A `test` block is expanded by comptime, which
                // removes it; the interfaces comptime reads are built before
                // that, so it is ignored here.
                Item::Test(_) => {}
                // [iter-fn] An `iter fn` must be expanded before resolution
                // (the per-file expansion, `desugar::lower_module`, does
                // it; `parse_module` leaves the tree as written). Checking
                // it as an ordinary fn would be silently different behavior,
                // so a survivor is a loud integration error, never checked.
                Item::Fn(f) if f.is_iter => {
                    unexpanded_iter_fns.push(FileDiagnostic::error(
                        file_idx,
                        f.name.span,
                        messages::iter_fn_unexpanded(),
                    ));
                }
                Item::Fn(f) => items.fns.push((decls.fn_at(file_idx, item_idx), file_idx, f)),
                Item::Struct(s) => items.structs.push((file_idx, s)),
                Item::Effect(e) => items.effects.push((file_idx, e)),
                Item::Fns(g) => items.fn_groups.push((file_idx, g)),
                Item::Handler(h) => items.handlers.push((file_idx, h)),
                Item::Qualifier(q) => items.qualifiers.push((file_idx, q)),
                // [qual-refn-scope] A top-level refinement belongs to its
                // module, not to a name: there is nothing to import.
                Item::Refn(r) => items.refns.push(r),
                // [fn-rename] Module-scoped too, and not importable.
                Item::Rename(r) => items.renames.push(r),
                // An `intrinsic type` is opaque (the backend maps it);
                // anything else is an alias, since a bodiless
                // non-intrinsic `type` is a parse error [decl-body].
                Item::Type(t) if t.intrinsic || t.alias.is_none() => {
                    items.opaque_types.push((file_idx, t))
                }
                Item::Type(t) => items.type_aliases.push((file_idx, t)),
                Item::EffectAlias(a) => items.effect_aliases.push((file_idx, a)),
                Item::OverParts(o) => items.over_parts.push((file_idx, o)),
                // Flattened before resolution [mod-namespace].
                Item::Namespace(_) | Item::Import(_) => {}
            }
        }
    }

    // [mod-visibility] [std-root] What every file sees implicitly: std's
    // modules under `std.core` — declared by std files, so a project module
    // misplaced under the reserved root (refused above) is not one, and std
    // sees only std.
    let std_files: std::collections::HashSet<&ModulePath> =
        program.files.iter().filter(|f| std_owned(f)).map(|f| &f.module).collect();
    let mut core_modules: Vec<&ModulePath> = by_module
        .keys()
        .filter(|m| m.is_std_core() && std_files.contains(*m))
        .copied()
        .collect();
    // Sorted for determinism: scope-entry and overload-candidate order
    // must not depend on hash-map iteration [mod-collision].
    core_modules.sort_by_key(|m| m.to_string());

    // Whole-program declaration index for import suggestions
    // [diag-import-suggest]. Effect members map to their owning effect:
    // importing the effect is what brings the member into scope.
    //
    // [mod-export] Only *exported* declarations go in: suggesting
    // `import std.time.earliest_due` for a private name would be a help line that
    // cannot work. The private ones go in `private_in` instead, which is what
    // turns "no such name" into "not exported".
    let mut declared_in: HashMap<&str, Vec<(&ModulePath, &str)>> = HashMap::new();
    let mut private_in: HashMap<&str, Vec<&ModulePath>> = HashMap::new();
    // [doc-example] An example's module is no place to import from.
    for (module, items) in by_module.iter().filter(|(m, _)| !m.is_doc_example()) {
        let mut record = |name, item, exported: bool| {
            if exported {
                declared_in.entry(name).or_default().push((*module, item));
            } else {
                private_in.entry(name).or_default().push(*module);
            }
        };
        for (_, _, f) in &items.fns {
            record(&f.name.name, &f.name.name, f.exported);
        }
        for (_, s) in &items.structs {
            record(&s.name.name, &s.name.name, s.exported);
        }
        for (_, e) in &items.effects {
            record(&e.name.name, &e.name.name, e.exported);
            for f in &e.fns {
                record(&f.name.name, &e.name.name, e.exported);
            }
        }
        for (_, h) in &items.handlers {
            record(&h.name.name, &h.name.name, h.exported);
        }
        for (_, q) in &items.qualifiers {
            record(&q.name.name, &q.name.name, q.exported);
        }
        for (_, t) in &items.type_aliases {
            record(&t.name.name, &t.name.name, t.exported);
        }
        for (_, t) in &items.opaque_types {
            record(&t.name.name, &t.name.name, t.exported);
        }
        for (_, a) in &items.effect_aliases {
            record(&a.name.name, &a.name.name, a.exported);
        }
        for (_, o) in &items.over_parts {
            record(&o.name.name, &o.name.name, o.exported);
        }
    }

    let mut errors = unexpanded_iter_fns;

    // [mod-collision] Declaration-level collisions are reported once,
    // globally: a same-kind same-name duplicate within one module, and a
    // same-kind same-name collision between two implicitly visible
    // `std.core.*` modules (which would otherwise resolve by hash-map
    // ordering). Fns are exempt — same-name fns form overload sets.
    if !scopes_only {
        let mut sorted_modules: Vec<&&ModulePath> = by_module.keys().collect();
        sorted_modules.sort_by_key(|m| m.to_string());
        // Keyed by kind, name **and subject** — see `non_fn_names`.
        let mut core_seen: HashMap<(NameKind, &str, Option<String>), (&ModulePath, usize, Span)> =
            HashMap::new();
        for module in sorted_modules {
            let items = &by_module[*module];
            let mut module_seen: HashMap<(NameKind, &str, Option<String>), Span> = HashMap::new();
            // [name-kind] One name, one declaration kind: each of a struct, a
            // union or type alias, an opaque type, an effect and a qualifier is
            // a namespace, so two of one name are one namespace. A name's block
            // is part of it (`Shapes.Pool`), so a module and a block are one rule.
            let mut kind_of: HashMap<&str, NameKind> = HashMap::new();
            let is_core = module.is_std_core();
            for (kind, name, subject, file, span) in items.non_fn_names() {
                if matches!(kind, NameKind::Struct | NameKind::Effect | NameKind::Qualifier | NameKind::TypeAlias | NameKind::OpaqueType) {
                    // [name-kind] A block of a type's name is a second namespace of it.
                    if items.blocks.contains(&name) {
                        let shown = name.rsplit('.').next().unwrap_or(name);
                        errors.push(FileDiagnostic::error(file, span, messages::name_kind_block(shown, &kind.describe(), module)));
                        continue;
                    }
                    match kind_of.get(name) {
                        Some(other) if *other != kind => {
                            errors.push(FileDiagnostic::error(file, span, messages::name_kind_collision(name, &kind.describe(), &other.describe(), module)));
                            continue;
                        }
                        Some(_) => {}
                        None => {
                            kind_of.insert(name, kind);
                        }
                    }
                }
                if let Some(_first) = module_seen.get(&(kind, name, subject.clone())) {
                    let mut message = messages::mod_collision_duplicate(&kind.describe(), name, module);
                    // [union-struct-arm] The flat name is the one a struct is written with, so the
                    // message keeps it, and says whose struct it is.
                    if let (NameKind::Struct, Some(arm)) = (kind, salvo_syntax::desugar::struct_arm_spelling(name)) {
                        message.text = format!(
                            "duplicate struct `{name}` in module `{module}`: the arm `{arm}` declares a struct of that name, so a struct of that name cannot be written beside it"
                        );
                    }
                    errors.push(FileDiagnostic::error(file, span, message));
                    continue;
                }
                module_seen.insert((kind, name, subject.clone()), span);
                // [call-over] A part list shares the names of types and
                // effects: one of each kind in a module is a collision.
                if kind == NameKind::OverParts {
                    // Its own module's, then `std.core`'s, which every file sees.
                    let beside = std::iter::once(*module)
                        .chain(core_modules.iter().copied().filter(|m| !is_core && *m != *module))
                        .find_map(|m| by_module.get(m).and_then(|i| i.beside_part_list(name)).map(|o| format!("{o} in module `{m}`")));
                    if let Some(other) = beside {
                        errors.push(FileDiagnostic::error(file, span, messages::mod_collision_part_list(name, &other)));
                    }
                }
                if is_core {
                    if let Some((other, _, _)) = core_seen.get(&(kind, name, subject.clone())) {
                        errors.push(FileDiagnostic::error(
                            file,
                            span,
                            messages::mod_collision_core_modules(&kind.describe(), name, other, module),
                        ));
                    } else {
                        core_seen.insert((kind, name, subject), (module, file, span));
                    }
                }
            }
        }
    }

    // [fn-overload-duplicate] Two fns of one module with the same name, the
    // same parameter types *and* the same return type are duplicates, not
    // overloads: nothing at a call site could tell them apart. Parameter
    // names take no part in selection; the return type does, among
    // candidates whose parameters are identical [fn-overload-return] (user
    // decision 2026-10-20, the CLI design record round 2). Reported at the second
    // declaration (user decision 2026-09-07).
    if !scopes_only {
        let mut sorted_modules: Vec<&&ModulePath> = by_module.keys().collect();
        sorted_modules.sort_by_key(|m| m.to_string());
        for module in sorted_modules {
            // [lsp-warm-std] A std module given resolved holds std's files
            // alone (`resolve_over`), so its duplicates are std's own,
            // reported when std was.
            if !given.is_empty() && module.is_std_rooted() {
                continue;
            }
            let items = &by_module[*module];
            // [ns-claim] A qualifier's body and a namespace of its name are one
            // namespace: a function of the body and one of the namespace under
            // one name is declared twice, whatever their parameters.
            for (_, q) in &items.qualifiers {
                for body_fn in &q.fns {
                    let full = format!("{}.{}", q.name.name, body_fn.name.name);
                    for (_, key_file, f) in items.fns.iter().filter(|(_, _, f)| f.name.name == full) {
                        errors.push(FileDiagnostic::error(*key_file, f.name.span, messages::ns_claim_body_and_namespace(&full, &q.name.name)));
                    }
                }
            }
            // The span it was first declared at, and whether that one was
            // *generated* [obligation-by].
            let mut seen: HashMap<(&str, Vec<String>, String), (Span, bool)> = HashMap::new();
            let mut erased_seen: HashMap<(&str, Vec<String>), Vec<String>> = HashMap::new();
            // [ctor-fn] A type-named head that a constructor of the same path
            // repeats: the same parameters, named here with both forms.
            for (_, key_file, f) in &items.fns {
                let Some(ty) = &f.type_name else { continue };
                let salvo_syntax::ast::Type::Named { qualifiers, base } = ty else { continue };
                let head_quals: Vec<&str> = qualifiers.iter().map(|q| q.name.name.as_str()).collect();
                let mut generics: Vec<&str> = f.generics.iter().map(|g| g.name.as_str()).collect();
                generics.dedup();
                let sig = crate::refine::param_type_signature(&f.params, &generics);
                for (_, _, c) in items.fns.iter().filter(|(_, _, c)| c.is_constructor) {
                    let Some((owner, path)) = ctor_split(c) else { continue };
                    if owner != base.name.name || !same_set(&path, &head_quals) {
                        continue;
                    }
                    let mut cgenerics: Vec<&str> = c.generics.iter().map(|g| g.name.as_str()).collect();
                    cgenerics.dedup();
                    if crate::refine::param_type_signature(&c.params, &cgenerics) == sig {
                        errors.push(FileDiagnostic::error(
                            *key_file,
                            c.name.span,
                            messages::ctor_fn_head_duplicate(&c.name.name, &sig.join(", "), &ty, module),
                        ));
                    }
                }
            }
            for (_, key_file, f) in &items.fns {
                let mut generics: Vec<&str> =
                    f.generics.iter().map(|g| g.name.as_str()).collect();
                for (g, _) in &f.generic_canbe {
                    if !generics.contains(&g.name.as_str()) {
                        generics.push(g.name.as_str());
                    }
                }
                let sig = crate::refine::param_type_signature(&f.params, &generics);
                let ret = crate::refine::return_type_signature(f.return_type.as_ref(), &generics);
                if let Some((_, other_stamped)) =
                    seen.get(&(f.name.name.as_str(), sig.clone(), ret.clone()))
                {
                    let shown = sig.join(", ");
                    // [obligation-by] One of the two is *stamped*: the remedy
                    // is the clause, not the fn. A `by` clause and a hand-written
                    // member of the same shape are the ordinary duplicate —
                    // nothing at a bare call site could tell them apart — with a
                    // message that names the half the author can delete.
                    let msg = if f.stamped.is_some() || *other_stamped {
                        messages::obligation_by_stamped_and_written(&f.name.name, &shown, module)
                    } else {
                        messages::fn_overload_return_duplicate_fn(&f.name.name, &shown, &ret, module)
                    };
                    errors.push(FileDiagnostic::error(
                        *key_file,
                        f.name.span,
                        msg,
                    ));
                    continue;
                }
                seen.insert((f.name.name.as_str(), sig.clone(), ret), (f.name.span, f.stamped.is_some()));
                // [type-literal] Two overloads apart only by literal types of
                // one base erase to the same host signature (a literal *is*
                // its base at run time), so neither backend could declare both.
                let erased: Vec<salvo_syntax::ast::Param> = f
                    .params
                    .iter()
                    .map(|p| salvo_syntax::ast::Param { ty: crate::literal::collapse_ast(&p.ty), ..p.clone() })
                    .collect();
                let erased_sig = crate::refine::param_type_signature(&erased, &generics);
                if erased_sig != sig {
                    if let Some(first) = erased_seen.get(&(f.name.name.as_str(), erased_sig.clone())) {
                        if *first != sig {
                            errors.push(FileDiagnostic::error(
                                *key_file,
                                f.name.span,
                                messages::type_literal_erased_overload(&f.name.name, &erased_sig.join(", ")),
                            ));
                        }
                    } else {
                        erased_seen.insert((f.name.name.as_str(), erased_sig), sig);
                    }
                }
            }
        }
    }

    // [fn-attached] The export rule for a function declared on a type. A
    // function written **inside** the body needs no rule — it carries the
    // struct's own visibility by construction, and writing `export` on one is a
    // parse error. A **detached** fulfilment is a separate declaration, so it
    // has to say so: an exported type whose capability is private would hide
    // that capability from every module that can use the type, and
    // [mod-export]'s "the public surface is exactly what the module writes
    // down" is what stops the compiler from silently widening it (user decision
    // 2026-09-26).
    //
    // Computed after the attachment table below, which is why the loop reads it.
    // [fn-attached] Attachment by **obligation fulfilment**: a struct that
    // declares `: Hashed<self>` names the capability it provides, and the
    // function in its own file that fulfils one of the group's members is
    // thereby declared on the type — so it travels with it, exactly as a
    // function written inside the body does. The two routes are one rule:
    // everything declared on a struct is imported with it.
    //
    // Matching is by member name and by a parameter naming the struct, not by
    // full signature: the *checker* judges whether the obligation is really
    // fulfilled (`check_obligations`, with the group's substituted member type)
    // and reports it where the obligation is written. Resolution only needs to
    // know which function the claim is about.
    let groups_by_name: HashMap<&str, &FnsDecl> = by_module
        .values()
        .flat_map(|items| items.fn_groups.iter())
        .map(|(_, g)| (g.name.name.as_str(), *g))
        .collect();
    let mut attached: HashMap<DeclId, String> = HashMap::new();
    for items in by_module.values() {
        // [group-obligation] A `type` declaration carries a clause too
        // (comptime round 2, R-1), so a named union's fulfilments attach the
        // same way a struct's do.
        let declaring: Vec<(usize, &str, &[Obligation])> = items
            .structs
            .iter()
            .map(|(f, st)| (*f, st.name.name.as_str(), st.obligations.as_slice()))
            .chain(
                items
                    .type_aliases
                    .iter()
                    .chain(items.opaque_types.iter())
                    .map(|(f, t)| (*f, t.name.name.as_str(), t.obligations.as_slice())),
            )
            .collect();
        for (file_idx, type_name, obligations) in declaring {
            for ob in obligations {
                let Some(group) = groups_by_name.get(ob.group.name.name.as_str()) else {
                    continue;
                };
                for member in &group.fns {
                    // [obligation-return] Which half of the member's signature
                    // the declaring type appears in: a member taking the
                    // group's `self` parameter (`eq(a: T, b: T)`) is
                    // fulfilled by a fn *taking* the type; only one that
                    // takes none (`from_args(…) -> Ok T | …`) by a fn
                    // returning it. Without the distinction `eq(Int, Int) ->
                    // Bool` in a file declaring both `Int` and `Bool` was
                    // attached to whichever was looked at last (found
                    // 2026-10-27 [op-unique-shape], when std's scalar `eq`s moved
                    // beside their types).
                    let self_param = ob
                        .group
                        .args
                        .iter()
                        .position(|a| {
                            matches!(a, salvo_syntax::ast::Type::Named { qualifiers, base }
                                if qualifiers.is_empty() && base.args.is_empty() && base.name.name == "self")
                        })
                        .and_then(|i| group.generics.get(i))
                        .map(|g| g.name.as_str());
                    let by_params = self_param
                        .is_none_or(|g| member.params.iter().any(|p| mentions_type(&p.ty, g)));
                    // [fn-attached] A fn in the type's own namespace (`fn
                    // Person.cmp`) fulfils the member as the bare one does.
                    let dotted = format!("{type_name}.{}", member.name.name);
                    for (key, key_file, f) in &items.fns {
                        if *key_file != file_idx
                            || (f.name.name != member.name.name && f.name.name != dotted)
                            || f.scoped_to.is_some()
                        {
                            continue;
                        }
                        let in_params = f.params.iter().any(|p| mentions_type(&p.ty, type_name));
                        let in_return =
                            f.return_type.as_ref().is_some_and(|r| mentions_type(r, type_name));
                        if (by_params && in_params) || (!by_params && in_return) {
                            attached.insert(*key, type_name.to_string());
                        }
                    }
                }
            }
        }
    }

    // [fn-attached] The detached-fulfilment export rule (see the note above).
    if !scopes_only {
        let mut sorted_modules: Vec<&&ModulePath> = by_module.keys().collect();
        sorted_modules.sort_by_key(|m| m.to_string());
        for module in sorted_modules {
            let items = &by_module[*module];
            for (key, key_file, f) in &items.fns {
                let Some(target) = attached.get(key) else {
                    continue;
                };
                let exported_type = items
                    .structs
                    .iter()
                    .any(|(_, st)| st.name.name == *target && st.exported)
                    || items
                        .type_aliases
                        .iter()
                        .chain(items.opaque_types.iter())
                        .any(|(_, t)| t.name.name == *target && t.exported);
                if exported_type && !f.exported {
                    errors.push(FileDiagnostic::error(
                        *key_file,
                        f.name.span,
                        messages::fn_attached_private_fulfilment(&f.name.name, target),
                    ));
                }
            }
        }
    }

    // Pass 2: build one scope per file.
    //
    // [mod-visibility] The `std.core.*` part of a scope depends only on which core
    // module (if any) the file is in: added at `Level::Core` into an empty
    // scope, with no diagnostic (core-core collisions were reported
    // globally). So it is built once per such module and cloned into each
    // file's scope (the pipeline record step 8: building it per file was most of
    // resolution). Should building it ever report something, every file
    // builds its own, so each diagnostic stays with its file.
    type CoreBase<'p> = (ModuleScope<'p>, HashMap<(NameKind, &'p str, Option<String>), (Level, &'p ModulePath)>);
    let mut core_bases: HashMap<Option<&ModulePath>, Option<CoreBase<'_>>> = HashMap::new();
    let mut scopes = Vec::with_capacity(program.files.len());
    // [decl-id] What building each file's scope reported, for a later
    // resolution handed the scope by id.
    let mut scope_errors: Vec<std::sync::Arc<Vec<FileDiagnostic>>> = Vec::with_capacity(program.files.len());
    let no_errors = std::sync::Arc::new(Vec::new());
    for (file_idx, (file, ast)) in program.files.iter().zip(program.modules).enumerate() {
        // [decl-id] A scope handed in by id is viewed below, once every
        // declaration has its id; what building it reported is reported here,
        // where building it would have.
        if let Some(Some(g)) = given.get(file_idx) {
            errors.extend(g.errors.iter().cloned());
            scope_errors.push(g.errors.clone());
            scopes.push(ModuleScope::default());
            continue;
        }
        if !scoped(file_idx) {
            scopes.push(ModuleScope::default());
            scope_errors.push(no_errors.clone());
            continue;
        }
        let errors_before = errors.len();
        // [doc-example] An example that sees its module whole stands where a
        // file of that module would: a core module's own example does not
        // also see it as core.
        let own_module = file.doc_example.as_ref().filter(|d| d.own).map_or(&file.module, |d| &d.documents);
        let own_core = core_modules.iter().copied().find(|m| *m == own_module);
        let base = core_bases.entry(own_core).or_insert_with(|| {
            let mut scope = ModuleScope::default();
            let mut provenance = HashMap::new();
            let mut base_errors: Vec<FileDiagnostic> = Vec::new();
            let mut ctx = AddCtx {
                file_idx,
                provenance: &mut provenance,
                errors: &mut base_errors,
                attached: &attached,
            };
            for m in &core_modules {
                if Some(*m) == own_core {
                    continue;
                }
                if let Some(items) = by_module.get(*m) {
                    add_items(&mut scope, items, m, None, Level::Core, None, &mut ctx);
                }
            }
            base_errors.is_empty().then_some((scope, provenance))
        });
        // Provenance of every non-fn scope entry [mod-collision]:
        // (level, module) per (kind, visible name), driving the
        // override-vs-collision decision below.
        // [qual-overload] Keyed by kind, name **and subject**: two core
        // modules may each declare a `NonEmpty` so long as their subjects
        // differ, so visibility has to be tracked per declaration rather than
        // per name (see `non_fn_names`).
        let shared = base.clone();
        let has_core = shared.is_some();
        let (mut scope, mut provenance) = shared.unwrap_or_default();
        let mut ctx = AddCtx {
            file_idx,
            provenance: &mut provenance,
            errors: &mut errors,
            attached: &attached,
        };
        // std.core.* is implicitly visible everywhere — except in a core module's
        // *own* files, which add themselves at `Level::Own` just below. Adding
        // both put every one of that module's fns into the overload set
        // **twice** (the same declaration at two rungs). Ordinary resolution
        // survived it, since the duplicates are identical and `Own` outranks
        // `Core` either way; the refinement matcher did not — it counts
        // matches, so a `refn` inside a core module reported "matches more
        // than one `add` in scope" and no std module could carry a refinement
        // at all [qual-refn-match].
        for m in core_modules.iter().filter(|_| !has_core) {
            if **m == file.module {
                continue;
            }
            if let Some(items) = by_module.get(*m) {
                add_items(&mut scope, items, m, None, Level::Core, None, &mut ctx);
            }
        }
        // The file's own module (overrides core on collision).
        if let Some((own, items)) = by_module.get_key_value(&file.module) {
            add_items(&mut scope, items, own, None, Level::Own, None, &mut ctx);
            // [qual-refn-scope] Top-level refinements are module-scoped and
            // not importable, so they are added here and nowhere else — not
            // from `std.core.*` (which is visible everywhere) and not through
            // an import.
            scope.refns.extend(items.refns.iter().copied());
            // [fn-rename] Module-scoped and order-independent, like every
            // other module-level declaration: a module-level rename is in
            // force for the whole module, in every file of it.
            scope.renames.extend(items.renames.iter().copied());
        }
        // [test-visibility] A test annex sees the module it tests **whole**,
        // private declarations included: that is what whitebox testing is,
        // and it is the reason the companion exists (user decision
        // 2026-09-23). The reverse never holds — the annex is its own module
        // (`heap.test`), nothing imports it, and a production build does not
        // even load it — so the visibility is one-way by construction rather
        // than by a rule someone has to check.
        //
        // Added at `Own`, so a call in a test resolves exactly as the same
        // call written in the module would: same rung, same overload ranking
        // [fn-overload-scope].
        if file.is_test {
            let mut tested = file.module.0.clone();
            tested.pop();
            let tested = ModulePath(tested);
            if let Some((module, items)) = by_module.get_key_value(&tested) {
                add_items(&mut scope, items, module, None, Level::Own, None, &mut ctx);
                scope.refns.extend(items.refns.iter().copied());
                scope.renames.extend(items.renames.iter().copied());
            }
            // [test-implicit-import] And it sees the standard test module
            // without importing it: every test file behaves as if it wrote
            // the whole-module import, which is why no test ever spells one
            // (user decision 2026-09-23). It enters at the bulk-import rung,
            // so a test file's own `expect` silently wins — as anything beats
            // a whole-module import [mod-import-module].
            //
            // `throw` rides along, for the same reason: the harness — not the
            // author — puts `[Throw<Failure>]` on a test body [test-body], and
            // an assertion is a function that throws, so a test file that had
            // to import `throw` would be importing something it never wrote
            // (2026-09-26, with `throw` leaving `std.core`).
            for implicit in [&[TEST_MODULE][..], &[THROW_MODULE][..], &[TEST_MODULE, TEST_RANDOM_MODULE][..], &[TEST_MODULE, TEST_PROPERTY_MODULE][..], &[TEST_MODULE, TEST_KINDS_MODULE][..]] {
                let path = ModulePath::std(implicit);
                if let Some((module, items)) = by_module.get_key_value(&path) {
                    add_items(
                        &mut scope,
                        items,
                        module,
                        None,
                        Level::ModuleImport,
                        None,
                        &mut ctx,
                    );
                }
            }
        }
        // [doc-example] An example sees the module it documents: whole, at
        // `Own`, on a non-exported declaration (it shows what the module's own
        // code can do); otherwise its exported names, the ones a reader can
        // use (already visible for a core module). It stays a
        // module of its own: what it declares never joins the documented one.
        if let Some(doc) = &file.doc_example {
            if let Some((module, items)) = by_module.get_key_value(&doc.documents) {
                if doc.own {
                    add_items(&mut scope, items, module, None, Level::Own, None, &mut ctx);
                    scope.refns.extend(items.refns.iter().copied());
                    scope.renames.extend(items.renames.iter().copied());
                } else if !core_modules.contains(module) {
                    // At the named-import rung, not the whole-module one: what
                    // the example declares collides with the module's names
                    // rather than silently replacing them.
                    add_items(&mut scope, items, module, None, Level::Import, None, &mut ctx);
                }
            }
        }
        // Explicit imports.
        for item in &ast.items {
            let Item::Import(import) = item else { continue };
            // [mod-std-internal] The runtime module is std's own: a program
            // cannot import it, whole or by name.
            // The test harness (`salvo test`'s synthesized module) imports a
            // test annex by path to run it, std's own included.
            let harness = file.is_harness;
            let segs: Vec<&str> = import.path.iter().map(|seg| seg.name.as_str()).collect();
            // [std-root] The bare spelling of a std module (`import std.time`,
            // `import std.core.list`) is refused with the corrected path named:
            // it applies when the first segment is no module's root and
            // `std.<first>` is std's. Not a fallback — the import resolves
            // nothing.
            let bare = segs.first().is_some_and(|first| {
                *first != crate::STD_ROOT
                    && !by_module.keys().any(|m| m.0.first().is_some_and(|s| s == first))
                    && by_module.keys().any(|m| m.is_std_rooted() && m.0.get(1).is_some_and(|s| s == first))
            });
            let internal = if bare {
                segs.first() == Some(&STD_INTERNAL)
            } else {
                segs.len() >= 2 && segs[0] == crate::STD_ROOT && segs[1] == STD_INTERNAL
            };
            if !file.is_std && !harness && internal {
                ctx.errors.push(FileDiagnostic::error(
                    file_idx,
                    import.span,
                    messages::mod_std_internal_import(crate::STD_ROOT, STD_INTERNAL),
                ));
                continue;
            }
            if bare {
                ctx.errors.push(FileDiagnostic::error(
                    file_idx,
                    import.span,
                    messages::std_root_bare_std_import(crate::STD_ROOT, &segs.join(".")),
                ));
                continue;
            }
            resolve_import(&mut scope, &by_module, import, file_idx, &file.module, &mut ctx);
        }
        // [name-dot] Dot-name rules, checked against everything visible
        // here (own module, core, imports).
        check_dot_names(&scope, ast, file, file_idx, &mut errors);
        check_dotted_heads(&scope, ast, file_idx, &mut errors);
        scopes.push(scope);
        scope_errors.push(std::sync::Arc::new(errors[errors_before..].to_vec()));
    }
    // [decl-id] The scopes handed in, viewed over this program (interfaces
    // alone are read by id: `interfaces`).
    let view_decls = crate::scope_ids::Decls::new(&decls, files, modules_in);
    let given_ids = |i: usize| given.get(i).and_then(|g| g.as_ref()).map(|g| &g.ids);
    if !scopes_only {
        for (i, scope) in scopes.iter_mut().enumerate() {
            if let Some(ids) = given_ids(i) {
                *scope = ids.view(&view_decls);
            }
        }
    }

    // [op-unique-shape] Each operator (unique function shape) on a type is
    // declared in the type's file: a per-declaration interface fact, checked
    // once the scopes say which declaration each written type names.
    //
    // [op-unique-shape] A refused declaration is a candidate nowhere (ROADMAP
    // 0ag): left out of every scope's fns here, and out of the effect members
    // a body reaches by `refused_shapes`, so its uses report nothing more
    // than its refusal — one mistake, one diagnostic.
    let mut refused_shapes: HashSet<usize> = HashSet::new();
    let mut refused_names: HashSet<(String, String)> = HashSet::new();
    if !scopes_only {
        refused_shapes = crate::unique_shape::check_program(files, &modules, &scopes, &decls, &mut errors);
        if !refused_shapes.is_empty() {
            let refused = |f: &FnDecl| refused_shapes.contains(&(f as *const FnDecl as usize));
            for (file, m) in files.iter().zip(modules.iter()) {
                for item in &m.items {
                    if let salvo_syntax::ast::Item::Fn(f) = item {
                        if refused(f) {
                            refused_names.insert((file.module.to_string(), f.name.name.clone()));
                        }
                    }
                }
            }
            for scope in scopes.iter_mut() {
                for entries in scope.fns.values_mut() {
                    entries.retain(|e| !refused(e.decl));
                }
                scope.fns.retain(|_, entries| !entries.is_empty());
                for members in scope.effect_members.values_mut() {
                    members.retain(|(_, f)| !refused(f));
                }
                scope.effect_members.retain(|_, members| !members.is_empty());
            }
        }
    }

    // [decl-id] The scopes by declaration id, and the pointer scopes as their
    // view over this program (the pipeline record C4): what outlives the program.
    let scope_ids: Vec<std::sync::Arc<crate::scope_ids::ScopeIds>>;
    {
        let t = crate::timing::phase("    resolve: scope ids");
        let addrs = crate::scope_ids::Addrs::of(&decls, &modules);
        scope_ids = scopes
            .iter()
            .enumerate()
            .map(|(i, scope)| {
                // A scope handed in is its ids, unless a refused shape was
                // taken out of its view.
                if let (Some(ids), true) = (given_ids(i), refused_shapes.is_empty()) {
                    return ids.clone();
                }
                // [qual-refn-scope] [fn-rename] [test-visibility] Whose
                // refinements and renames the scope took: its own module's,
                // and an annex's tested module's.
                let file = &program.files[i];
                let mut taken: Vec<&ModulePath> = Vec::new();
                if scoped(i) || given_ids(i).is_some() {
                    taken.push(&file.module);
                    if file.is_test {
                        let tested = ModulePath(file.module.0[..file.module.0.len().saturating_sub(1)].to_vec());
                        if let Some((m, _)) = by_module.get_key_value(&tested) {
                            taken.push(m);
                        }
                    }
                }
                std::sync::Arc::new(crate::scope_ids::ScopeIds::of(scope, &addrs, &taken, &taken))
            })
            .collect();
        // The built scopes become their views: the debug build checks that
        // nothing was lost on the way.
        for (i, scope) in scopes.iter_mut().enumerate() {
            if given_ids(i).is_some() || scopes_only {
                continue;
            }
            let view = scope_ids[i].view(&view_decls);
            #[cfg(debug_assertions)]
            if let Err(e) = crate::scope_ids::same(scope, &view) {
                panic!("[decl-id] the scope of `{}` by id is not the scope built: {e}", program.files[i].name);
            }
            *scope = view;
        }
        drop(t);
    }
    if scopes_only {
        return Resolution {
            scopes,
            scope_ids,
            scope_errors,
            names: crate::names::Names::default(),
            declared_in,
            private_in,
            attached,
            errors,
            decls,
            stamp_scopes: Vec::new(),
            fn_stamp_scope: HashMap::new(),
            refused_shapes,
            refused_names,
        };
    }
    crate::diag::drop_repeated(&mut errors);
    let (stamp_scopes, fn_stamp_scope, templates, template_refs) = stamp_scopes(program, &scopes);
    let t = crate::timing::phase("    resolve: names");
    let names = crate::names::Names::build(program.modules, &scopes, &templates, &template_refs);
    drop(t);
    Resolution {
        scopes,
        scope_ids,
        scope_errors,
        names,
        declared_in,
        private_in,
        attached,
        errors,
        decls,
        stamp_scopes,
        fn_stamp_scope,
        refused_shapes,
        refused_names,
    }
}

/// Per-file state threaded through scope building [mod-collision].
/// [mod-std-internal] The segment after `std` of std's internal modules:
/// `std.runtime` and anything under it (`lib/std/runtime.sv`,
/// `lib/std/runtime/**`).
pub const STD_INTERNAL: &str = salvo_syntax::known::STD_INTERNAL;

struct AddCtx<'e, 'p> {
    file_idx: usize,
    provenance: &'e mut HashMap<(NameKind, &'p str, Option<String>), (Level, &'p ModulePath)>,
    errors: &'e mut Vec<FileDiagnostic>,
    /// [fn-attached] Which type each attached fn is declared on.
    attached: &'e HashMap<DeclId, String>,
}

impl<'e, 'p> AddCtx<'e, 'p> {
    /// [type-name-shadow] A **type name** is one name whatever kind declares
    /// it: a struct, a type alias or an opaque type. So an own declaration
    /// or an import of `name` (any of the three) shadows an implicit `std.core`
    /// one of the *other* two kinds too, the way it already shadowed one of
    /// its own kind. Before 2026-10-20 a user `type Field = …` sat beside
    /// `std.core.comptime`'s `comptime struct Field`, and which one a use meant
    /// depended on which table the lookup consulted first (ROADMAP §2d item
    /// 4). Core is added first, so removing its entries here is enough.
    fn shadow_core_type(&mut self, scope: &mut ModuleScope<'p>, kind: NameKind, name: &'p str, level: Level) {
        if level == Level::Core {
            return;
        }
        for other in [NameKind::Struct, NameKind::TypeAlias, NameKind::OpaqueType] {
            if other == kind {
                continue;
            }
            if matches!(self.provenance.get(&(other, name, None)), Some((Level::Core, _))) {
                self.provenance.remove(&(other, name, None));
                match other {
                    NameKind::Struct => {
                        scope.structs.remove(name);
                        scope.struct_files.remove(name);
                    }
                    NameKind::TypeAlias => {
                        scope.type_aliases.remove(name);
                    }
                    _ => {
                        scope.opaque_types.remove(name);
                        scope.opaque_type_files.remove(name);
                    }
                }
            }
        }
    }

    /// [call-over] [mod-collision] Whether an imported entry may land beside
    /// what the scope holds of another module under its name: a part list
    /// shares the names of types and effects, so a list meeting one (or one
    /// meeting a list) is `mod-collision:part-list` at the import, and
    /// silently left out by a whole-module import, which never fights.
    /// Declarations of the file's own module are the global pass's.
    fn part_list_room(&mut self, kind: NameKind, name: &'p str, module: &'p ModulePath, level: Level, import_span: Option<Span>) -> bool {
        let Some(span) = import_span else { return true };
        let describe = |k: NameKind| match k {
            NameKind::Struct => "a struct",
            NameKind::Effect => "an effect",
            NameKind::OverParts => "a part list",
            _ => "a type",
        };
        let other = |k: NameKind| self.provenance.get(&(k, name, None)).filter(|(_, m)| **m != *module).map(|(_, m)| (k, *m));
        let clash = if kind == NameKind::OverParts {
            [NameKind::Struct, NameKind::TypeAlias, NameKind::OpaqueType, NameKind::Effect].into_iter().find_map(other).map(|(k, m)| format!("{} from `{m}`", describe(k)))
        } else if matches!(kind, NameKind::Struct | NameKind::TypeAlias | NameKind::OpaqueType | NameKind::Effect) {
            other(NameKind::OverParts).map(|_| format!("{} imported from `{module}`", describe(kind)))
        } else {
            None
        };
        let Some(clash) = clash else { return true };
        if level != Level::ModuleImport {
            self.errors.push(FileDiagnostic::error(self.file_idx, span, messages::mod_collision_part_list(name, &clash)));
        }
        false
    }

    /// Decides whether a non-fn entry may land in the scope
    /// [mod-collision]. Own-module declarations and explicit imports
    /// override implicit `std.core.*` visibility; an import colliding with an
    /// own-module declaration or another import is an error (declaration
    /// -level collisions were already reported globally).
    fn admit(
        &mut self,
        kind: NameKind,
        name: &'p str,
        module: &'p ModulePath,
        level: Level,
        import_span: Option<Span>,
    ) -> bool {
        self.admit_subject(kind, name, None, module, level, import_span)
    }

    /// [qual-overload] `admit` with the *subject* that distinguishes
    /// same-named qualifiers. Everything else passes `None`, which restores
    /// the by-name behavior exactly.
    fn admit_subject(
        &mut self,
        kind: NameKind,
        name: &'p str,
        subject: Option<String>,
        module: &'p ModulePath,
        level: Level,
        import_span: Option<Span>,
    ) -> bool {
        let key = (kind, name, subject);
        match self.provenance.get(&key) {
            None => {
                self.provenance.insert(key, (level, module));
                true
            }
            Some((_, existing)) if **existing == *module => {
                // Same module re-added (a core module that is also the
                // own module, or a redundant import): harmless.
                self.provenance.insert(key, (level, module));
                true
            }
            Some((Level::Core, _)) if level != Level::Core => {
                // Own declarations and imports deliberately shadow
                // implicit core visibility.
                self.provenance.insert(key, (level, module));
                true
            }
            Some((Level::Core, _)) => {
                // Core-core collisions were reported globally; keep the
                // first (deterministic: modules are added in sorted
                // order... core order is the collection order here, but
                // the global check already made this an error).
                false
            }
            // [mod-import-module] A whole-module import never *fights*
            // anything: it loses to an own declaration and to a named
            // import in silence (user decision 2026-09-18 — a bulk import
            // is a convenience, so a name it happens to carry must not
            // break a file that declares its own), and where two bulk
            // imports carry one type name the first wins with a warning.
            // Functions need neither: the ladder ranks them and `@module`
            // picks [fn-overload-scope].
            Some((Level::ModuleImport, existing_module)) if level == Level::ModuleImport => {
                let existing_module = *existing_module;
                let span = import_span.unwrap_or_default();
                self.errors.push(FileDiagnostic::warning(
                    self.file_idx,
                    span,
                    messages::mod_import_module_two_bulk_imports(&kind.describe(), name, existing_module, module),
                ));
                false
            }
            Some(_) if level == Level::ModuleImport => false,
            Some((Level::ModuleImport, _)) => {
                // A named import or an own declaration overrides a bulk
                // one, silently and deliberately.
                self.provenance.insert(key, (level, module));
                true
            }
            Some((existing_level, existing_module)) => {
                let existing_module = *existing_module;
                let existing: Option<&dyn std::fmt::Display> = match existing_level {
                    Level::Own => None,
                    _ => Some(&existing_module),
                };
                let span = import_span.unwrap_or_default();
                self.errors.push(FileDiagnostic::error(
                    self.file_idx,
                    span,
                    messages::mod_collision_import_conflict(&kind.describe(), name, module, existing),
                ));
                false
            }
        }
    }
}

/// Namespaced-name validation for one file [name-dot]:
///
/// * nothing visible here may carry the *concatenated* name of a namespaced
///   declaration, because the Rust backend flattens `Ns.Name` to `NsName`
///   and the same concatenation is what overload mangling embeds
///   [fn-emit-name]. Checked against the whole scope, so an imported
///   `NsName` counts. A dotted name only ever comes from a `namespace`
///   block [mod-namespace], so its prefix is always a namespace;
/// * module path segments must be lowercase, so an import path splits
///   into module prefix and item name unambiguously [name-casing].
fn check_dot_names(
    scope: &ModuleScope<'_>,
    ast: &salvo_syntax::ast::Module,
    file: &crate::source::SourceFile,
    file_idx: usize,
    errors: &mut Vec<FileDiagnostic>,
) {
    // Names visible here, excluding fns (which are lowercase, so they can
    // never spell a concatenated type name).
    let visible = |name: &str| {
        scope.structs.contains_key(name)
            || scope.qualifiers.contains_key(name)
            || scope.effects.contains_key(name)
            || scope.handlers.contains_key(name)
            || scope.type_aliases.contains_key(name)
            || scope.opaque_types.contains_key(name)
    };
    let mut dotted: Vec<(&str, Span)> = Vec::new();
    for item in &ast.items {
        let (name, span) = match item {
            Item::Struct(s) => (s.name.name.as_str(), s.name.span),
            Item::Qualifier(q) => (q.name.name.as_str(), q.name.span),
            Item::Type(t) => (t.name.name.as_str(), t.name.span),
            Item::Effect(e) => (e.name.name.as_str(), e.name.span),
            Item::Handler(h) => (h.name.name.as_str(), h.name.span),
            Item::Fn(f) => (f.name.name.as_str(), f.name.span),
            _ => continue,
        };
        if name.contains('.') {
            dotted.push((name, span));
        }
    }
    // The Rust backend joins the segments with `_` (`List.get` is `List_get`), so a
    // segment that holds an `_` can meet another name: `A_b.c` and `A.b_c` are both `A_b_c`.
    // The dotted names in scope are indexed by their joined spelling once, when a name needs it.
    let joined_index: std::cell::OnceCell<HashMap<String, Vec<&str>>> = std::cell::OnceCell::new();
    let same_flat = |name: &str, flat: &str| {
        let index = joined_index.get_or_init(|| {
            let mut index: HashMap<String, Vec<&str>> = HashMap::new();
            let keys = scope
                .fns
                .keys()
                .chain(scope.structs.keys())
                .chain(scope.qualifiers.keys())
                .chain(scope.effects.keys())
                .chain(scope.handlers.keys())
                .chain(scope.type_aliases.keys())
                .chain(scope.opaque_types.keys());
            for k in keys.filter(|k| k.contains('.')) {
                index.entry(k.replace('.', "_")).or_default().push(*k);
            }
            index
        });
        index.get(flat).is_some_and(|names| names.iter().any(|k| *k != name))
    };
    for (name, span) in dotted {
        let concatenated = name.replace('.', "");
        let joined = name.replace('.', "_");
        let clash = if visible(&concatenated) {
            Some(concatenated)
        } else if visible(&joined) || (name.contains('_') && same_flat(name, &joined)) {
            Some(joined)
        } else {
            None
        };
        if let Some(clash) = clash {
            errors.push(FileDiagnostic::error(file_idx, span, messages::name_dot_flattened_collision(name, &clash)));
        }
    }
    // [name-casing] Module paths come from file paths [mod-file], so this
    // is a constraint on file and directory names.
    if let Some(seg) = file
        .module
        .0
        .iter()
        .find(|seg| seg.starts_with(|c: char| c.is_uppercase()))
    {
        errors.push(FileDiagnostic::error(
            file_idx,
            Span::default(),
            messages::name_casing_module_segment(seg),
        ));
    }
    // [name-reserved] A trailing `_` is the compiler's, in a file name too
    // (the test harness's module is one).
    if let Some(seg) = file.module.0.iter().find(|seg| salvo_syntax::is_reserved_name(seg)) {
        if !file.is_harness {
            errors.push(FileDiagnostic::error(file_idx, Span::default(), messages::name_reserved_trailing_underscore(seg)));
        }
    }
}

/// [fn-dotted-head] The first segment of a dotted head names a type, a
/// qualifier or an effect, resolved where the head is written: in the module's
/// scope at the top of a module, in the `namespace` block alone inside one. A
/// name that is only a block is refused (a block defines its members inside
/// it), and so is one that names nothing, and one inside a block that names a
/// declaration outside it (written at the top level instead).
fn check_dotted_heads(
    scope: &ModuleScope<'_>,
    ast: &salvo_syntax::ast::Module,
    file_idx: usize,
    errors: &mut Vec<FileDiagnostic>,
) {
    let names_one = |key: &str| {
        scope.structs.contains_key(key)
            || scope.qualifiers.contains_key(key)
            || scope.effects.contains_key(key)
            || scope.type_aliases.contains_key(key)
            || scope.opaque_types.contains_key(key)
            || (!key.contains('.') && is_builtin_head(key))
    };
    for item in &ast.items {
        let Item::Fn(f) = item else { continue };
        // An old type-named head carries its flat key (`Mut_Shapes.Pool`) as its name.
        if f.type_name.is_some() {
            continue;
        }
        // [obligation-by] A clause's stamp is named for the declaration the
        // clause stands on, which is resolved: its head is not written.
        if f.stamped.as_ref().is_some_and(|s| s.site == f.span) {
            continue;
        }
        let name = f.name.name.as_str();
        let written = if f.block.is_empty() { Some(name) } else { name.strip_prefix(f.block.as_str()).and_then(|r| r.strip_prefix('.')) };
        let Some(written) = written else { continue };
        let Some((first, inside)) = written.split_once('.') else { continue };
        // The compiler's own dotted names (a test's body) are not written heads.
        if !first.starts_with(|c: char| c.is_uppercase()) {
            continue;
        }
        let here = if f.block.is_empty() { first.to_string() } else { format!("{}.{first}", f.block) };
        if names_one(&here) {
            continue;
        }
        // An outer declaration is the top-level form's.
        if !f.block.is_empty() && !f.is_constructor && names_one(first) {
            errors.push(FileDiagnostic::error(file_idx, f.name.span, messages::fn_dotted_head_outer(written, first, &f.block)));
            continue;
        }
        let block_path = if f.block.is_empty() { first.to_string() } else { format!("{}.{first}", f.block) };
        let message = if ast.blocks.iter().any(|b| *b == block_path) {
            let shown = block_path.rsplit('.').next().unwrap_or(first);
            if f.is_constructor {
                messages::ctor_fn_namespace_head(written, shown, inside)
            } else {
                messages::fn_dotted_head_namespace_block(written, shown, inside)
            }
        } else if f.is_constructor {
            // [ctor-fn] A constructor's owner is a type or qualifier its own
            // module declares: `ctor-fn:foreign-type` says so.
            continue;
        } else {
            messages::fn_dotted_head_unresolved(written, first)
        };
        errors.push(FileDiagnostic::error(file_idx, f.name.span, message));
    }
}

/// [fn-dotted-head] The names a head may start with that no declaration of a
/// program spells: the comptime kinds (`comptime fn Struct.count`) and the types
/// the language provides.
fn is_builtin_head(name: &str) -> bool {
    use salvo_syntax::known;
    [
        known::COMPTIME_STRUCT,
        known::COMPTIME_UNION,
        known::COMPTIME_TUPLE,
        known::COMPTIME_FN_TYPE,
        known::COMPTIME_BASIC,
        known::COMPTIME_GENERIC,
        known::COMPTIME_OPAQUE,
        known::COMPTIME_KIND,
        known::COMPTIME_TYPE,
    ]
    .contains(&name)
        // The types and the qualifier the language itself provides: an array, `Mut`, and the
        // tuple of n elements (`fn Tuple2.eq`, `fn Mut.slice`, `fn Array.slice`).
        || name == known::ARRAY_TYPE
        || name == "Mut"
        || name.strip_prefix("Tuple").is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// [test-run] The module `salvo test` synthesizes its harness into
/// (`salvo_test::HARNESS_MODULE`): a name the compiler makes [name-reserved],
/// so no file of a program is it.
pub const HARNESS_MODULE: &str = "__salvo_test_main_";

/// Adds a module's items to a scope, optionally under a single-name filter
/// with an alias (for imports). Every inserted name records `module` as an
/// origin (under its visible name) for reachability [mod-used-only].
fn add_items<'p>(
    scope: &mut ModuleScope<'p>,
    items: &ModuleItems<'p>,
    module: &'p ModulePath,
    filter: Option<(&str, &'p str)>,
    level: Level,
    import_span: Option<Span>,
    ctx: &mut AddCtx<'_, 'p>,
) {
    if !scope.modules.contains(&module) {
        scope.modules.push(module);
    }
    // An unaliased import of a name also brings the members of a namespace
    // of that name: `import a.b.Environment` makes `Environment.Id` visible
    // [name-dot-import] (the whole-namespace import, `add_namespace_items`,
    // normally gets there first). Aliased imports rename exactly one name,
    // so members do not ride along (there is no sensible partial rename).
    let want = |name: &str| {
        filter.is_none_or(|(n, alias)| {
            name == n || (alias == n && name.len() > n.len() && name.starts_with(n) && name.as_bytes()[n.len()] == b'.')
        })
    };
    let visible_as = |name: &'p str| match filter {
        Some((n, alias)) if name == n => alias,
        _ => name,
    };
    let origin = |name: &'p str, scope: &mut ModuleScope<'p>| {
        let origins = scope.name_origins.entry(name).or_default();
        if !origins.contains(&module) {
            origins.push(module);
        }
    };
    // Where the declaration's identifier is written [lsp-definition].
    let def_site = |name: &'p str, file: usize, span: Span, scope: &mut ModuleScope<'p>| {
        scope.def_sites.insert(name, DefSite { file, span });
    };
    // [mod-export] A declaration leaves its own module only if it says
    // `export`. `Level::Own` *is* the declaring module, which sees all of its
    // own names; every other level filters. A name that fails the filter is
    // remembered under `hidden`, so an unresolved use can be told it exists
    // and is private rather than being told it does not exist — the difference
    // between a rule and a mystery.
    let visible = |exported: bool| level == Level::Own || exported;
    for (key, file, f) in &items.fns {
        // [fn-attached] An `@`-scoped fn **travels with its type**: an import
        // that names `Person` brings every `fn …@Person` of that file along, so
        // the canonical is in scope wherever the type is usable. Without it
        // [implicit-resolve]'s per-call-site locality would be a hazard — a
        // module importing `Person` but not its file's `cmp` could resolve
        // `?cmp` to some *other* visible `cmp(Person, Person)`, or to nothing.
        // The fn keeps its own name: an `as` alias renames the type it was
        // written on, and there is no sensible partial rename of a capability.
        // [fn-attached] Either route attaches: written inside the body (the
        // AST says so) or the file's fulfilment of an obligation (resolution
        // worked it out).
        let target: Option<&str> = f
            .scoped_to
            .as_ref()
            .map(|t| t.name.as_str())
            .or_else(|| ctx.attached.get(key).map(|t| t.as_str()));
        // [fn-reach] An import of a base name brings every fn of it, the flat
        // ones and the namespaced ones (`peek` and `Heap.peek`) alike.
        let wanted = want(&f.name.name) || filter.is_some_and(|(n, _)| is_namespaced_base(&f.name.name, n));
        let via_type = target.is_some_and(|t| !wanted && want(t));
        if wanted || via_type {
            if !visible(f.exported) {
                continue;
            }
            let name = if via_type {
                f.name.name.as_str()
            } else if let Some((n, alias)) = filter.filter(|(n, _)| is_namespaced_base(&f.name.name, n)) {
                // The namespaced fn keeps its full name unless an alias names
                // the whole set, as it names the flat fn.
                if alias == n { f.name.name.as_str() } else { alias }
            } else {
                visible_as(&f.name.name)
            };
            scope
                .fns
                .entry(name)
                .or_default()
                .push(FnEntry {
                    key: *key,
                    file: *file,
                    decl: f,
                    rung: level.rung(),
                    module,
                });
            origin(name, scope);
        }
    }
    for (file, s) in &items.structs {
        if want(&s.name.name) {
            if !visible(s.exported) {
                continue;
            }
            let name = visible_as(&s.name.name);
            if ctx.part_list_room(NameKind::Struct, name, module, level, import_span) && ctx.admit(NameKind::Struct, name, module, level, import_span) {
                ctx.shadow_core_type(scope, NameKind::Struct, name, level);
                scope.structs.insert(name, s);
                scope.struct_files.insert(name, *file);
                origin(name, scope);
                def_site(name, *file, s.name.span, scope);
            }
        }
    }
    for (file, e) in &items.effects {
        if want(&e.name.name) {
            if !visible(e.exported) {
                continue;
            }
            let name = visible_as(&e.name.name);
            if ctx.part_list_room(NameKind::Effect, name, module, level, import_span) && ctx.admit(NameKind::Effect, name, module, level, import_span) {
                scope.effects.insert(name, e);
                scope.effect_files.insert(name, *file);
                origin(name, scope);
                def_site(name, *file, e.name.span, scope);
                // Effect members become callable wherever the effect is
                // visible — and *only* there. Inserting them regardless of
                // visibility let a user effect's member name reach modules
                // that never imported the effect, std's included: a program
                // declaring `effect Sink { fn keep(...) }` made std's
                // `filter(it, keep: (T) -> Bool)` resolve its own parameter
                // as an effect call, which the emitters then reported as
                // "no handler for effect `Sink`" from inside `core/seq.sv`
                // [mod-collision].
                for f in &e.fns {
                    scope
                        .effect_members
                        .entry(&f.name.name)
                        .or_default()
                        .push((e, f));
                    origin(&f.name.name, scope);
                    def_site(&f.name.name, *file, f.name.span, scope);
                }
            }
        }
    }
    // [implicit-group] A group is a *type-level* name, visible like an
    // effect. Its members are not brought into scope: they are resolved at
    // the call site by name and type [implicit-resolve], not called through
    // the group.
    for (file, g) in &items.fn_groups {
        if want(&g.name.name) {
            if !visible(g.exported) {
                continue;
            }
            let name = visible_as(&g.name.name);
            if ctx.admit(NameKind::FnGroup, name, module, level, import_span) {
                scope.fn_groups.insert(name, g);
                origin(name, scope);
                def_site(name, *file, g.name.span, scope);
            }
        }
    }
    for (file, h) in &items.handlers {
        if want(&h.name.name) {
            if !visible(h.exported) {
                continue;
            }
            let name = visible_as(&h.name.name);
            if ctx.admit(NameKind::Handler, name, module, level, import_span) {
                scope.handlers.insert(name, h);
                origin(name, scope);
                def_site(name, *file, h.name.span, scope);
            }
        }
    }
    for (file, q) in &items.qualifiers {
        if want(&q.name.name) {
            if !visible(q.exported) {
                continue;
            }
            let name = visible_as(&q.name.name);
            let subject = crate::refine::of_base(&q.of, &q.generics);
            if ctx.admit_subject(
                NameKind::Qualifier,
                name,
                subject.clone(),
                module,
                level,
                import_span,
            ) {
                // [qual-overload] Overloading is by **subject**: a
                // declaration joins the set only when its subject is new.
                // Same name *and* same subject is the old single-entry case,
                // where a later level replaces an earlier one — which is what
                // lets a module declare its own `NonEmpty for List<T>` and
                // shadow std's rather than becoming ambiguous with it.
                let entry = scope.qualifiers.entry(name).or_default();
                match entry
                    .iter()
                    .position(|d| crate::refine::of_base(&d.of, &d.generics) == subject)
                {
                    Some(i) => entry[i] = q,
                    None => entry.push(q),
                }
                origin(name, scope);
                def_site(name, *file, q.name.span, scope);
            }
        }
    }
    for (file, t) in &items.type_aliases {
        if want(&t.name.name) {
            if !visible(t.exported) {
                continue;
            }
            let name = visible_as(&t.name.name);
            if ctx.part_list_room(NameKind::TypeAlias, name, module, level, import_span) && ctx.admit(NameKind::TypeAlias, name, module, level, import_span) {
                ctx.shadow_core_type(scope, NameKind::TypeAlias, name, level);
                scope.type_aliases.insert(name, t);
                origin(name, scope);
                def_site(name, *file, t.name.span, scope);
            }
        }
    }
    for (file, t) in &items.opaque_types {
        if want(&t.name.name) {
            if !visible(t.exported) {
                continue;
            }
            let name = visible_as(&t.name.name);
            if ctx.part_list_room(NameKind::OpaqueType, name, module, level, import_span) && ctx.admit(NameKind::OpaqueType, name, module, level, import_span) {
                ctx.shadow_core_type(scope, NameKind::OpaqueType, name, level);
                scope.opaque_types.insert(name, t);
                scope.opaque_type_files.insert(name, *file);
                origin(name, scope);
                def_site(name, *file, t.name.span, scope);
            }
        }
    }
    // [effect-alias] Resolved like a type alias (the pipeline record R6): visible
    // by declaration, import and `std.core.*`, expanded where a list is lowered.
    for (file, a) in &items.effect_aliases {
        if want(&a.name.name) {
            if !visible(a.exported) {
                continue;
            }
            let name = visible_as(&a.name.name);
            if ctx.part_list_room(NameKind::Effect, name, module, level, import_span) && ctx.admit(NameKind::Effect, name, module, level, import_span) {
                scope.effect_aliases.insert(name, (a, *file));
                origin(name, scope);
                def_site(name, *file, a.name.span, scope);
            }
        }
    }
    // [call-over] A part list, resolved like an effect alias.
    for (file, o) in &items.over_parts {
        if want(&o.name.name) {
            if !visible(o.exported) {
                continue;
            }
            let name = visible_as(&o.name.name);
            if ctx.part_list_room(NameKind::OverParts, name, module, level, import_span) && ctx.admit(NameKind::OverParts, name, module, level, import_span) {
                scope.over_parts.insert(name, (o, *file));
                origin(name, scope);
                def_site(name, *file, o.name.span, scope);
            }
        }
    }
}

/// [path-slash] The test-only switch that turns the old unmarked whole-module
/// import into an error naming the `/` form. `SALVO_REFUSE_UNMARKED_MODULE_IMPORT`
/// set refuses it in a project's own modules (std's imports are rewritten with
/// std), `=all` in std's too; off in every other run until the old spelling goes.
pub fn refuse_unmarked_module_imports(own_module: &ModulePath) -> bool {
    static SWITCH: std::sync::OnceLock<Option<bool>> = std::sync::OnceLock::new();
    let everywhere = *SWITCH.get_or_init(|| std::env::var_os("SALVO_REFUSE_UNMARKED_MODULE_IMPORT").map(|v| v == "all"));
    match everywhere {
        None => false,
        Some(all) => all || !own_module.is_std_rooted(),
    }
}

fn resolve_import<'p>(
    scope: &mut ModuleScope<'p>,
    by_module: &HashMap<&'p ModulePath, ModuleItems<'p>>,
    import: &'p ImportDecl,
    file_idx: usize,
    own_module: &ModulePath,
    ctx: &mut AddCtx<'_, 'p>,
) {
    // [mod-import-module] `import std.time` — a whole *module*, every name in
    // it (user decision 2026-09-18). Tried first, and only when every
    // segment is lowercase, so it can never capture a name import: module
    // path segments are lowercase [name-casing] while a type is uppercase,
    // and a *fn* import is distinguished by its module prefix still
    // matching a module. The path names **one** module and not the tree
    // under it (user decision 2026-09-26): `import std.fs` brings `std.fs`,
    // and `std.fs.mem` takes a second line. Importing less is what an import
    // is for, and importing more is always one more statement.
    let all_lower = import
        .path
        .iter()
        .all(|seg| !seg.name.starts_with(|c: char| c.is_uppercase()));
    // [path-slash] An unmarked last segment is a member: `import shop/list` is
    // the function, type or namespace `list` of the module `shop` whenever
    // `shop` declares one, even beside a module `shop/list`; a module named on
    // its own ends with `/` (`import shop/list/`). An unmarked path that names
    // a module and no member is the old whole-module import, accepted until the
    // old spelling goes [path-slash].
    let member_wins = !import.module_mark && import.path.len() >= 2 && {
        let (last, parent) = import.path.split_last().map(|(l, p)| (l.name.as_str(), p)).unwrap_or(("", &[]));
        by_module.iter().any(|(path, items)| {
            path.0.len() == parent.len() && path.0.iter().zip(parent).all(|(a, b)| *a == b.name) && items.has_name_or_base(last)
        })
    };
    if import.module_mark && !all_lower {
        ctx.errors.push(FileDiagnostic::error(
            file_idx,
            import.span,
            salvo_syntax::messages::path_slash_import_mark_on_type(&import.path.iter().map(|i| i.name.as_str()).collect::<Vec<_>>().join("/")),
        ));
        return;
    }
    if all_lower && !member_wins {
        let prefix: Vec<&str> = import.path.iter().map(|i| i.name.as_str()).collect();
        // An import is **fully qualified** — it says where a name comes from,
        // so it writes the whole path; the suffix rule is for selectors
        // (`@`, `by`) only [mod-suffix] (user decision 2026-09-29).
        let named: Option<&&ModulePath> = by_module
            .keys()
            .find(|path| path.0.len() == prefix.len() && path.0.iter().eq(prefix.iter()));
        if let Some(module) = named {
            if !import.module_mark && refuse_unmarked_module_imports(own_module) {
                let written = prefix.join("/");
                ctx.errors.push(FileDiagnostic::error(
                    file_idx,
                    import.span,
                    messages::mod_import_module_unmarked(&written),
                ));
                return;
            }
            if let Some(alias) = &import.alias {
                ctx.errors.push(FileDiagnostic::error(
                    file_idx,
                    import.span,
                    messages::mod_import_module_alias(&alias.name),
                ));
                return;
            }
            // Already visible at another level: `std.core.*` is implicit
            // everywhere and the file's own module adds itself. Adding
            // them again would put every fn in the overload set twice —
            // the same declaration at two rungs, which the refinement
            // matcher counts [qual-refn-match].
            let is_core = module.is_std_core();
            if is_core || **module == *own_module {
                ctx.errors.push(FileDiagnostic::warning(
                    file_idx,
                    import.span,
                    messages::mod_visibility_redundant_import(&prefix.join("."), true),
                ));
            } else {
                let items = &by_module[*module];
                add_items(
                    scope,
                    items,
                    module,
                    None,
                    Level::ModuleImport,
                    Some(import.span),
                    ctx,
                );
            }
            return;
        }
        // [mod-import-module] A path that names no module but has modules
        // *under* it is the one mistake the exact reading introduces, so it
        // names them: `import std.fs` where only `std.fs.mem` exists.
        let mut under: Vec<String> = by_module
            .keys()
            .filter(|path| {
                path.0.len() > prefix.len() && path.0.iter().zip(&prefix).all(|(a, b)| a == b)
            })
            .map(|m| m.to_string())
            .collect();
        if !under.is_empty() {
            under.sort();
            under.dedup();
            // `import std.core` names no module of its own — `std.core.list`,
            // `std.core.string` and the rest are separate modules — but
            // everything under it is visible anyway, so the honest answer is
            // the redundancy warning rather than "no such module"
            // [mod-visibility].
            if prefix == [crate::STD_ROOT, crate::source::CORE] {
                ctx.errors.push(FileDiagnostic::warning(
                    file_idx,
                    import.span,
                    messages::mod_visibility_redundant_import(&prefix.join("."), false),
                ));
                return;
            }
            ctx.errors.push(FileDiagnostic::error(
                file_idx,
                import.span,
                messages::mod_import_module_path_prefix(&prefix.join("."), &under),
            ));
            return;
        }
        // [mod-import-module] A single-segment path can only ever have been
        // a module: there is no `module.item` split to fall back to, so say
        // what is wrong rather than reporting the shape.
        if import.path.len() == 1 || import.module_mark {
            let mut known: Vec<String> = by_module
                .keys()
                .filter(|m| !m.is_std_core())
                .map(|m| m.to_string())
                .collect();
            known.sort();
            known.dedup();
            ctx.errors.push(FileDiagnostic::error(
                file_idx,
                import.span,
                messages::mod_import_module_unknown_module(&prefix.join("."), &known),
            ));
            return;
        }
    }
    if import.path.len() < 2 {
        ctx.errors.push(FileDiagnostic::error(
            file_idx,
            import.span,
            messages::mod_import_path_shape(),
        ));
        return;
    }
    // Split the path into module prefix and item name. Module segments are
    // lowercase [name-casing], so *trailing* uppercase segments are the
    // item: a capitalized run (`Ns.Name`, a type or a namespace of any depth),
    // or from the first capitalized segment through a lowercase last one (a
    // function of a namespace) [name-dot]. A lowercase last segment after no
    // capitalized one is a value (a fn).
    let trailing_upper = import
        .path
        .iter()
        .rev()
        .take_while(|seg| seg.name.starts_with(|c: char| c.is_uppercase()))
        .count();
    // [fn-dotted-head] A function of a namespace is imported by its full name:
    // the item starts at the first capitalized segment and ends at the
    // lowercase function (`shop/Person.cmp`, `shop/IntBuffer.Idx.get`). A
    // namespace or type through namespaces of any depth (`shop/Outer.Inner.Deep`)
    // is the capitalized run itself.
    let first_upper = import.path.iter().position(|seg| seg.name.starts_with(|c: char| c.is_uppercase())).filter(|u| *u > 0);
    let member_of_namespace = first_upper
        .filter(|_| import.path.last().is_some_and(|l| !l.name.starts_with(|c: char| c.is_uppercase())));
    let name_segs = match member_of_namespace {
        Some(u) => import.path.len() - u,
        None => trailing_upper.max(1),
    };
    if name_segs >= import.path.len() {
        ctx.errors.push(FileDiagnostic::error(
            file_idx,
            import.span,
            messages::mod_import_path_shape(),
        ));
        return;
    }
    let split = import.path.len() - name_segs;
    let item_owned: String = import.path[split..]
        .iter()
        .map(|i| i.name.as_str())
        .collect::<Vec<_>>()
        .join(".");
    // Dot-names are stored as one dotted name, so the borrowed key is the
    // declaration's own `Ident` when there are two segments.
    let item_name: &str = if name_segs == 1 {
        &import.path[split].name
    } else {
        &item_owned
    };
    let prefix: Vec<&str> = import.path[..split]
        .iter()
        .map(|i| i.name.as_str())
        .collect();

    // [mod-namespace] A whole-namespace import: `import mod.X` where `X` is a
    // namespace of the target module (not a declared name of its own). It
    // brings every exported member under the `X.` prefix, keeping them
    // written `X.member` — not a flat dump like a whole-module import. An
    // alias rewrites the `X.` prefix to `Y.` (D5).
    {
        let ns_modules: Vec<&&'p ModulePath> = by_module
            .iter()
            .filter(|(path, items)| {
                let exact = path.0.len() == prefix.len()
                    && path.0.iter().zip(&prefix).all(|(a, b)| a == b);
                let prefixed = path.0.len() > prefix.len()
                    && path.0.iter().zip(&prefix).all(|(a, b)| a == b);
                (exact || prefixed) && items.namespaces.contains(&item_name)
            })
            .map(|(path, _)| by_module.get_key_value(path).unwrap().0)
            .collect();
        if !ns_modules.is_empty() {
            // Only one module should own a namespace path under a fully
            // qualified import; if several match, it is the same ambiguity a
            // name import would report.
            if ns_modules.len() > 1 {
                let mut names: Vec<String> = ns_modules.iter().map(|m| m.to_string()).collect();
                names.sort();
                ctx.errors.push(FileDiagnostic::error(
                    file_idx,
                    import.span,
                    messages::mod_namespace_ambiguous_import(item_name, &names.join(", ")),
                ));
                return;
            }
            let module = *ns_modules[0];
            let items = &by_module[module];
            add_namespace_items(
                scope,
                items,
                module,
                item_name,
                import.alias.as_ref().map(|a| a.name.as_str()),
                import.span,
                ctx,
            );
            return;
        }
    }

    // Candidate modules: path equals the prefix, or the prefix is a leading
    // path of the module (`import std.core.Str` finds `std.core.string`). Never a
    // suffix: an import is fully qualified [mod-suffix].
    let mut matches: Vec<&&ModulePath> = Vec::new();
    for (path, items) in by_module {
        let exact = path.0.len() == prefix.len()
            && path.0.iter().zip(&prefix).all(|(a, b)| a == b);
        let prefixed = path.0.len() > prefix.len()
            && path.0.iter().zip(&prefix).all(|(a, b)| a == b);
        if (exact || prefixed) && items.has_name_or_base(item_name) {
            matches.push(by_module.get_key_value(path).unwrap().0);
        }
    }
    // [mod-export] An import may only name a declaration its module *exports*.
    // Matching on "declares it" first and filtering here is deliberate: it lets
    // the diagnostic say the name exists and is private, where filtering during
    // the match would have produced "no module declares it" — true of no module
    // and helpful to nobody.
    let exported: Vec<&&'p ModulePath> = matches
        .iter()
        .copied()
        .filter(|m| by_module[*m].exports_name_or_base(item_name))
        .collect();
    if exported.is_empty() && !matches.is_empty() {
        let mut names: Vec<String> = matches.iter().map(|m| m.to_string()).collect();
        names.sort();
        names.dedup();
        ctx.errors.push(FileDiagnostic::error(
            file_idx,
            import.span,
            messages::mod_export_not_exported(&names.join("`, `"), item_name),
        ));
        return;
    }
    let matches = exported;
    match matches.len() {
        0 => {
            // Suggest modules that do declare the item, wherever they
            // live [diag-import-suggest]. Private declarations are not
            // suggested: importing one is the error just above.
            let mut suggestions: Vec<String> = by_module
                .iter()
                .filter(|(_, items)| items.exports_name_or_base(item_name))
                .map(|(path, _)| format!("{path}.{item_name}"))
                .collect();
            suggestions.sort();
            suggestions.dedup();
            ctx.errors.push(
                FileDiagnostic::error(
                    file_idx,
                    import.span,
                    messages::mod_import_unresolved(&prefix.join("."), item_name),
                )
                .with_imports(suggestions),
            );
        }
        1 => {
            let module = *matches[0];
            let items = &by_module[module];
            // Exchange the (possibly synthesized) dotted key for the
            // declaration's own long-lived name [name-dot].
            // [fn-reach] A base name no fn is declared under is still a name
            // here: the tail of a namespaced fn's own name.
            let item_name: &'p str = match items.name_ref(item_name).or_else(|| {
                items
                    .fns
                    .iter()
                    .find(|(_, _, f)| is_namespaced_base(&f.name.name, item_name))
                    .map(|(_, _, f)| &f.name.name[f.name.name.len() - item_name.len()..])
            }) {
                Some(n) => n,
                None => return,
            };
            let alias: &'p str = import
                .alias
                .as_ref()
                .map(|a| a.name.as_str())
                .unwrap_or(item_name);
            add_items(
                scope,
                items,
                module,
                Some((item_name, alias)),
                Level::Import,
                Some(import.span),
                ctx,
            );
        }
        _ => {
            let mut names: Vec<String> = matches.iter().map(|m| m.to_string()).collect();
            names.sort();
            ctx.errors.push(FileDiagnostic::error(
                file_idx,
                import.span,
                messages::mod_import_ambiguous(item_name, &names.join(", ")),
            ));
        }
    }
}

/// [mod-namespace] Brings a whole namespace's exported members into `scope`:
/// every exported declaration of `module` whose name is `ns` itself or starts
/// with `ns.` (`AttributeValue.S`, `Outer.Inner.Thing`). Without an alias the
/// members keep their names; with one, the `ns.` prefix is rewritten to
/// `alias.` (D5). A rewritten name is interned for the program's life (a
/// single compile), since it has no AST home.
fn add_namespace_items<'p>(
    scope: &mut ModuleScope<'p>,
    items: &ModuleItems<'p>,
    module: &'p ModulePath,
    ns: &str,
    alias: Option<&str>,
    import_span: Span,
    ctx: &mut AddCtx<'_, 'p>,
) {
    let dot_prefix = format!("{ns}.");
    // Every exported member name under the namespace, de-duplicated.
    let mut members: Vec<&'p str> = Vec::new();
    let consider = |name: &'p str, members: &mut Vec<&'p str>| {
        if (name == ns || name.starts_with(&dot_prefix))
            && items.exports_name(name)
            && !members.contains(&name)
        {
            members.push(name);
        }
    };
    for (_, s) in &items.structs {
        consider(s.name.name.as_str(), &mut members);
    }
    for (_, t) in &items.type_aliases {
        consider(t.name.name.as_str(), &mut members);
    }
    for (_, t) in &items.opaque_types {
        consider(t.name.name.as_str(), &mut members);
    }
    for (_, e) in &items.effects {
        consider(e.name.name.as_str(), &mut members);
    }
    for (_, h) in &items.handlers {
        consider(h.name.name.as_str(), &mut members);
    }
    for (_, q) in &items.qualifiers {
        consider(q.name.name.as_str(), &mut members);
    }
    for (_, _, f) in &items.fns {
        consider(f.name.name.as_str(), &mut members);
    }
    if members.is_empty() {
        ctx.errors.push(FileDiagnostic::warning(
            ctx.file_idx,
            import_span,
            messages::mod_namespace_exports_nothing(ns, module),
        ));
        return;
    }
    for name in members {
        // The name this member is visible as here: itself, or with the `ns.`
        // prefix rewritten to the alias.
        let visible: &'p str = match alias {
            Some(a) => {
                let rewritten = if name == ns {
                    a.to_string()
                } else {
                    format!("{a}.{}", &name[dot_prefix.len()..])
                };
                // Interned for the program's life (one compile) — a rewritten
                // name has no AST home to borrow from.
                &*Box::leak(rewritten.into_boxed_str())
            }
            None => name,
        };
        add_items(
            scope,
            items,
            module,
            Some((name, visible)),
            Level::Import,
            Some(import_span),
            ctx,
        );
    }
}

/// [fn-attached] Whether a written type mentions `name` at its top level or
/// inside a qualifier group, union arm or type argument — enough to tell that a
/// parameter is *about* the struct whose obligation is being fulfilled. The
/// signature itself is judged by the checker.
fn mentions_type(ty: &salvo_syntax::ast::Type, name: &str) -> bool {
    use salvo_syntax::ast::Type as T;
    match ty {
        T::Literal { .. } | T::QualifiedLiteral { .. } | T::StructArm { .. } => false,
        T::Named { base, .. } => {
            base.name.name == name || base.args.iter().any(|a| mentions_type(a, name))
        }
        T::QualifiedGroup { base, .. } => mentions_type(base, name),
        T::Union { arms, .. } => arms.iter().any(|a| mentions_type(a, name)),
        T::Nullable { inner, .. } => mentions_type(inner, name),
        T::Spread { inner, .. } | T::Marked { inner, .. } => mentions_type(inner, name),
        T::Tuple { elems, .. } => elems.iter().any(|e| mentions_type(e, name)),
        T::Array { elem, .. } => mentions_type(elem, name),
        T::Fn { params, ret, .. } => {
            params.iter().any(|p| mentions_type(p, name))
                || mentions_type(ret, name)
        }
    }
}

/// [type-identity] The key of the declaration a written name resolves to
/// in [scope] (through an import alias too), or `None` when it names no
/// declaration there.
pub fn key_in<'p>(symbols: &crate::program::Symbols<'p>, scope: &ModuleScope<'p>, name: &str) -> Option<&'p str> {
    let addr = scope
        .structs
        .get(name)
        .map(|d| *d as *const StructDecl as usize)
        .or_else(|| scope.effects.get(name).map(|d| *d as *const EffectDecl as usize))
        .or_else(|| scope.opaque_types.get(name).map(|d| *d as *const salvo_syntax::ast::TypeDecl as usize))
        .or_else(|| scope.type_aliases.get(name).map(|d| *d as *const salvo_syntax::ast::TypeDecl as usize))
        .or_else(|| scope.handlers.get(name).map(|d| *d as *const HandlerDecl as usize))?;
    symbols.decl_keys.get(&addr).copied()
}

/// [type-identity] [name-table] Every written type reference whose
/// declaration's key is not the name written — a clashing name, or an alias
/// — by its copy key [node-file]: what an emitter rendering a written type
/// reads, for the reference and every copy of it (an emitter clones types
/// freely). Where two references at one key resolve differently (a tree no
/// program tagged), the entry is dropped rather than guessed.
pub fn written_keys_by_span<'p>(
    program: &'p Program,
    resolution: &Resolution<'p>,
    symbols: &crate::program::Symbols<'p>,
) -> HashMap<CopyKey, String> {
    let mut raw = SpanKeys::new();
    span_keys_from(program, resolution, symbols, 0, &mut raw);
    span_keys_final(raw)
}

/// [name-table] What a copy of a written reference is found by: its file's
/// tag and its node [node-file] [node-id], its span and its written name.
pub type CopyKey = (u32, u32, Span, String);

/// [name-table] The copy key of `r`, when its node is numbered.
pub fn copy_key(r: &salvo_syntax::ast::TypeRef) -> Option<CopyKey> {
    ident_copy_key(&r.name)
}

/// [name-table] The copy key of a written name, when its node is numbered.
pub fn ident_copy_key(id: &salvo_syntax::ast::Ident) -> Option<CopyKey> {
    id.span.is_numbered().then(|| (id.span.file, id.span.node, id.span, id.name.clone()))
}

/// [lsp-warm-std] What [`written_keys_by_span`] gathers before it keeps
/// only the agreed entries that differ from the written name: every copy key
/// with the one key all its references resolve to, or `None` where two
/// disagree. Gathering is order-free (a disagreement anywhere is final), so
/// the files may be gathered in parts — std's once, a project's per analysis
/// — and merged (`check_once`).
pub type SpanKeys = HashMap<CopyKey, Option<String>>;

/// [lsp-warm-std] Gathers the references of the files from `first` on into
/// `out`.
pub fn span_keys_from<'p>(
    _program: &'p Program,
    resolution: &Resolution<'p>,
    symbols: &crate::program::Symbols<'p>,
    first: usize,
    out: &mut SpanKeys,
) {
    let names = &resolution.names;
    for w in names.refs().iter().filter(|w| w.file as usize >= first) {
        // [decl-id] A type parameter is the parameter, whatever type of its
        // name the file declares (ROADMAP 0ab).
        if !w.span.is_numbered() || w.generic {
            continue;
        }
        let name = names.name(w);
        let key = names.meaning(w).key(symbols).unwrap_or(name).to_string();
        span_keys_add(out, (w.span.file, w.span.node, w.span, name.to_string()), Some(key));
    }
}

fn span_keys_add(out: &mut SpanKeys, at: CopyKey, key: Option<String>) {
    match out.get(&at) {
        None => {
            out.insert(at, key);
        }
        Some(Some(k)) if Some(k) == key.as_ref() => {}
        Some(_) => {
            out.insert(at, None);
        }
    }
}

/// [qual-identity] The key of every written qualifier reference of
/// `program` from file `first` on whose key is not its written name, by its
/// copy key [node-file]: picked among same-named qualifiers by the written
/// subject's base, which the text shows — the base of the type it qualifies,
/// a deduction entry's parameter type (`Resolution::qual_key`). What
/// `Symbols::qual_ref_key` answers, for everything that reads a qualifier off
/// the text before or apart from the checker (the contracts, refinements,
/// the IR).
pub fn qual_ref_keys<'p>(
    program: &'p Program,
    resolution: &Resolution<'p>,
    symbols: &crate::program::Symbols<'p>,
    first: usize,
) -> HashMap<CopyKey, String> {
    use salvo_syntax::ast::{Deduction, FnDecl, Param, Type, TypeRef};
    use salvo_syntax::visit::Visitor;
    fn base_of(t: &Type) -> Option<&str> {
        match t {
            Type::Named { base, .. } => Some(base.name.name.as_str()),
            Type::QualifiedGroup { base, .. } | Type::Nullable { inner: base, .. } => base_of(base),
            _ => None,
        }
    }
    struct Keys<'a, 'p> {
        resolution: &'a Resolution<'p>,
        symbols: &'a crate::program::Symbols<'p>,
        out: HashMap<CopyKey, String>,
        seen: std::collections::HashSet<CopyKey>,
    }
    impl Keys<'_, '_> {
        fn record(&mut self, q: &TypeRef, base: Option<&str>) {
            let Some(at) = copy_key(q) else { return };
            if !self.seen.insert(at.clone()) {
                return;
            }
            let key = self.resolution.qual_key(self.symbols, q, base);
            if key != q.name.name {
                self.out.insert(at, key);
            }
        }
        fn deductions(&mut self, params: &[Param], deductions: &[Deduction]) {
            for d in deductions {
                let base = d.param_name().and_then(|n| params.iter().find(|p| p.name.name == n.name)).and_then(|p| base_of(&p.ty));
                match &d.kind {
                    salvo_syntax::ast::DeductionKind::Exhaustive { quals, reapplied } => {
                        for q in quals.iter().chain(reapplied) {
                            self.record(q, base);
                        }
                    }
                    salvo_syntax::ast::DeductionKind::Remove(qs) | salvo_syntax::ast::DeductionKind::Preserve(qs) => {
                        for q in qs {
                            self.record(q, base);
                        }
                    }
                    _ => {}
                }
            }
        }
        fn refn(&mut self, r: &salvo_syntax::ast::RefnDecl) {
            for d in &r.deductions {
                let base = r.params.iter().find(|p| p.name.name == d.param.name).and_then(|p| base_of(&p.ty));
                for q in d.add.iter().chain(&d.remove).chain(&d.preserve) {
                    self.record(q, base);
                }
            }
            if let Some(resp) = &r.response {
                for c in resp {
                    let base = r.params.iter().find(|p| p.name.name == c.subject.name).and_then(|p| base_of(&p.ty));
                    self.record(&c.qual, base);
                }
            }
        }
        fn fn_decl(&mut self, f: &FnDecl) {
            if let Some(ds) = &f.deductions {
                self.deductions(&f.params, ds);
            }
            if let Some(r) = &f.response {
                for c in r {
                    let base = f.params.iter().find(|p| p.name.name == c.subject.name).and_then(|p| base_of(&p.ty));
                    self.record(&c.qual, base);
                }
            }
            if let (Some(c), Some(rt)) = (&f.constructs, &f.return_type) {
                self.record(c, base_of(rt));
            }
        }
    }
    impl Visitor for Keys<'_, '_> {
        fn visit_type(&mut self, t: &Type) {
            match t {
                Type::Named { qualifiers, base } => {
                    for q in qualifiers {
                        self.record(q, Some(base.name.name.as_str()));
                    }
                }
                Type::QualifiedGroup { qualifiers, base, .. } => {
                    for q in qualifiers {
                        self.record(q, base_of(base));
                    }
                }
                _ => {}
            }
        }
        fn visit_type_ref(&mut self, q: &TypeRef) {
            // A qualifier reference no type or entry above placed: by name.
            if self.resolution.names.written(q).is_some_and(|w| !self.resolution.names.meaning(w).qualifiers.is_empty()) {
                self.record(q, None);
            }
        }
    }
    let mut keys = Keys { resolution, symbols, out: HashMap::new(), seen: std::collections::HashSet::new() };
    for module in program.modules.iter().skip(first) {
        for item in &module.items {
            match item {
                Item::Fn(f) => keys.fn_decl(f),
                Item::Struct(st) => st.fns.iter().for_each(|f| keys.fn_decl(f)),
                Item::Type(t) => t.fns.iter().for_each(|f| keys.fn_decl(f)),
                Item::Effect(e) => e.fns.iter().for_each(|f| keys.fn_decl(f)),
                Item::Handler(h) => h.fns.iter().for_each(|f| keys.fn_decl(f)),
                Item::Qualifier(q) => q.fns.iter().for_each(|f| keys.fn_decl(f)),
                Item::Fns(g) => g.fns.iter().for_each(|f| keys.fn_decl(f)),
                Item::Refn(r) => keys.refn(r),
                _ => {}
            }
            // A qualifier's or a type's refinements, written in its body.
            let refns: &[salvo_syntax::ast::RefnDecl] = match item {
                Item::Qualifier(q) => &q.refns,
                Item::Struct(st) => &st.refns,
                Item::Type(t) => &t.refns,
                _ => &[],
            };
            refns.iter().for_each(|r| keys.refn(r));
        }
        crate::check_cache::walk_module(&mut keys, module);
    }
    keys.out
}

/// [lsp-warm-std] The agreed entries that differ from the written name.
pub fn span_keys_final(raw: SpanKeys) -> HashMap<CopyKey, String> {
    raw.into_iter()
        .filter_map(|(at, k)| k.filter(|k| *k != at.3).map(|k| (at, k)))
        .collect()
}

/// [type-identity] [name-table] The key of the handler every value-position
/// name means where it is written, where it is not the name (a handler named
/// like another module's type or handler), by its copy key [node-file]
/// (`Checked::value_span_keys`). A name a binding answers is a local, never
/// a handler.
pub fn value_keys<'p>(
    resolution: &Resolution<'p>,
    symbols: &crate::program::Symbols<'p>,
) -> HashMap<CopyKey, String> {
    let names = &resolution.names;
    let mut copies = SpanKeys::new();
    for w in names.values() {
        if w.local.is_some() {
            continue;
        }
        let Some(h) = names.value_meaning(w).handler else { continue };
        let Some(key) = symbols.key_of(h) else { continue };
        let name = names.value_name(w);
        if w.span.is_numbered() {
            span_keys_add(&mut copies, (w.span.file, w.span.node, w.span, name.to_string()), Some(key.to_string()));
        }
    }
    span_keys_final(copies)
}
