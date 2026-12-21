//! [decl-rows] The checker's rows, partitioned by the declaration that owns
//! them (the pipeline record §II.9 A4).
//!
//! Every row of `Checked` belongs to one declaration: a node-keyed row to
//! its key's declaration (`Key::decl` [node-id]), a declaration-keyed row
//! (`fn_lends`, `implicit_params`, `deductions`, …) to that declaration, a
//! row keyed by a handler's or an effect's symbol key to that handler or
//! effect, a row placed by its node's span (a local, a body's effects, a
//! diagnostic, a written type's lowering) to the declaration that node is
//! in, and a file's own rows (its carried identities, its scope's keys) to
//! the file's `DeclKind::File` id. The program-wide indexes resolution
//! builds (`type_ref_span_keys`, `value_span_keys`, ``,
//! `refinements`) belong to
//! no declaration.
//!
//! One router does the partitioning, an exhaustive destructure of `Checked`
//! (a new table is a compile error here until it says where its rows go),
//! into a [`Sink`]: by declaration (`Checked::split_decls`, what `salvo
//! facts` prints and the typed form will be built from) or by the file a
//! declaration is in (`Checked::split_files`, the check cache's per-file
//! rows [lsp-check-cache]). `Checked::insert_rows` puts a part back.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use salvo_syntax::ast::{self, Item, Module};
use salvo_syntax::visit::Visitor;
use salvo_syntax::Span;

use crate::check::Checked;
use crate::decl_id::{DeclId, DeclIndex};
use crate::diag::FileDiagnostic;
use crate::program::{Program, Symbols};

/// [decl-rows] Which rows a partition takes.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Scope {
    /// The keyed rows the check cache stores per file: everything but what it
    /// keeps per walk step (diagnostics, the tables kept in order,
    /// `written_types`) and what every check recomputes (the deductions, the
    /// walk's `param_mutations`, the program-wide indexes, the parking set,
    /// the protocol hashes).
    Keyed,
    /// Every row.
    All,
}

/// [decl-rows] Where the router puts a declaration's rows.
pub(crate) trait Sink {
    /// The part declaration `decl`'s rows go to; `None` drops them.
    fn part(&mut self, decl: DeclId) -> Option<&mut Checked>;
    /// The part the rows of no declaration go to (`Scope::All` only).
    fn rest(&mut self) -> Option<&mut Checked>;
    /// Whether any declaration of file `file` has a part: a table placed by
    /// file and span skips the files that answer no.
    fn wants_file(&self, _file: usize) -> bool {
        true
    }
}

/// [decl-rows] What places the rows not keyed by a declaration or a node:
/// the program's declarations, its handlers' and effects' symbol keys, and
/// (for `Scope::All`) which declaration each `ast::Type` node is in.
pub(crate) struct Owners {
    decls: Arc<DeclIndex>,
    named: HashMap<String, DeclId>,
    types: HashMap<usize, DeclId>,
}

impl Owners {
    /// The owners in `files` of `program`: with `types`, also where each of
    /// their written types is (what `written_types` rows are placed by).
    pub(crate) fn new(program: &Program, symbols: &Symbols<'_>, decls: &Arc<DeclIndex>, files: &[usize], types: bool) -> Owners {
        let mut named = HashMap::new();
        for &f in files {
            for (i, item) in program.modules[f].items.iter().enumerate() {
                let key = match item {
                    Item::Handler(h) => symbols.key_or(h, &h.name.name),
                    Item::Effect(e) => symbols.key_or(e, &e.name.name),
                    _ => continue,
                };
                if let Some(id) = decls.item(f, i) {
                    named.insert(key.to_string(), id);
                }
            }
        }
        let mut owners = Owners { decls: decls.clone(), named, types: HashMap::new() };
        if types {
            for &f in files {
                owners.collect_types(f, &program.modules[f]);
            }
        }
        owners
    }

    fn collect_types(&mut self, file: usize, module: &Module) {
        struct Collect<'o> {
            file: usize,
            decls: &'o DeclIndex,
            hint: std::cell::Cell<usize>,
            out: &'o mut HashMap<usize, DeclId>,
        }
        impl Visitor for Collect<'_> {
            fn visit_type(&mut self, t: &ast::Type) {
                // A qualified type's span covers its qualifiers too, which is
                // no node's: its base's is.
                let span = match t {
                    ast::Type::Named { base, .. } => base.span,
                    _ => t.span(),
                };
                let decl = self
                    .decls
                    .node_key(self.file, span, &self.hint)
                    .map(|(d, _)| d)
                    .or_else(|| self.decls.file_id(self.file));
                if let Some(d) = decl {
                    self.out.insert(crate::check::written_type_key(t), d);
                }
            }
        }
        let mut c = Collect { file, decls: &self.decls, hint: std::cell::Cell::new(0), out: &mut self.types };
        crate::check_cache::walk_module(&mut c, module);
    }

    /// The declaration the node at `span` in `file` is in; a span no
    /// numbered node holds (a covering one) is the file's own.
    fn at(&self, file: usize, span: Span, hint: &std::cell::Cell<usize>) -> Option<DeclId> {
        self.decls.node_key(file, span, hint).map(|(d, _)| d).or_else(|| self.decls.file_id(file))
    }

    /// The declaration a diagnostic was raised in: the stamped fn it names,
    /// or the one its span is in.
    fn diag(&self, d: &FileDiagnostic, hint: &std::cell::Cell<usize>) -> Option<DeclId> {
        d.decl.or_else(|| self.at(d.file, d.span, hint))
    }
}

/// [decl-rows] Parts by the file each declaration is in, for the files
/// given. Each declaration's file is looked up in the index once.
struct ByFile<'d> {
    decls: &'d DeclIndex,
    parts: Vec<Option<Checked>>,
    files: HashMap<DeclId, Option<usize>, std::hash::BuildHasherDefault<PtrHasher>>,
}

impl Sink for ByFile<'_> {
    fn part(&mut self, decl: DeclId) -> Option<&mut Checked> {
        let decls = self.decls;
        let f = (*self.files.entry(decl).or_insert_with(|| decls.loc(decl).map(|l| l.file)))?;
        self.parts.get_mut(f).and_then(Option::as_mut)
    }
    fn rest(&mut self) -> Option<&mut Checked> {
        None
    }
    fn wants_file(&self, file: usize) -> bool {
        self.parts.get(file).is_some_and(Option::is_some)
    }
}

/// A hasher for a `DeclId`, which hashes as its pointer: one multiply.
#[derive(Default)]
struct PtrHasher(u64);

impl std::hash::Hasher for PtrHasher {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.0 = (self.0 ^ *b as u64).wrapping_mul(0x100000001b3);
        }
    }
    fn write_usize(&mut self, n: usize) {
        self.0 = (n as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(29);
    }
}

/// [decl-rows] Parts by declaration.
#[derive(Default)]
struct ByDecl {
    parts: BTreeMap<DeclId, Checked>,
    rest: Checked,
}

impl Sink for ByDecl {
    fn part(&mut self, decl: DeclId) -> Option<&mut Checked> {
        Some(self.parts.entry(decl).or_default())
    }
    fn rest(&mut self) -> Option<&mut Checked> {
        Some(&mut self.rest)
    }
}

/// [decl-rows] A `Checked` split by declaration (`Checked::split_decls`).
pub struct DeclRows {
    /// Each declaration's rows, in id order.
    pub parts: BTreeMap<DeclId, Checked>,
    /// The program-wide indexes, which belong to no declaration.
    pub rest: Checked,
}

impl Checked {
    /// [decl-rows] Clones every row into a `Checked` of its own per
    /// declaration (`DeclRows`), the program-wide indexes into `rest`.
    /// `program` and `symbols` are what the rows were checked from.
    pub fn split_decls(&self, program: &Program, symbols: &Symbols<'_>) -> DeclRows {
        let files: Vec<usize> = (0..program.files.len()).collect();
        let owners = Owners::new(program, symbols, &self.decls, &files, true);
        let mut sink = ByDecl::default();
        self.route(&owners, Scope::All, &mut sink);
        for part in sink.parts.values_mut() {
            part.decls = self.decls.clone();
        }
        sink.rest.decls = self.decls.clone();
        DeclRows { parts: sink.parts, rest: sink.rest }
    }

    /// [lsp-check-cache] [decl-rows] Clones the keyed rows of the
    /// declarations in [files] into a `Checked` of its own per file: a
    /// declaration's rows go to the file the index places it in (`DeclIndex::
    /// loc`), not the file a key's origin names.
    pub(crate) fn split_files(&self, n_files: usize, files: &[usize], owners: &Owners) -> Vec<Option<Checked>> {
        let mut sink = ByFile { decls: &self.decls, parts: (0..n_files).map(|_| None).collect(), files: HashMap::default() };
        for &f in files {
            sink.parts[f] = Some(Checked::default());
        }
        self.route(owners, Scope::Keyed, &mut sink);
        sink.parts
    }

    /// [decl-rows] Routes every row `scope` takes to its declaration's part
    /// of `sink`. Exhaustive by construction: a new table is a compile error
    /// here until it says where its rows go.
    pub(crate) fn route(&self, owners: &Owners, scope: Scope, sink: &mut dyn Sink) {
        let all = scope == Scope::All;
        let hint = std::cell::Cell::new(0);
        let Checked { decls: _, wire_effects: _, expr_ty, const_names, arm_compares, narrowed_reads, converts, step_writes, retypes, ceilings, tests, when_missing, hole_arms, own_whens, over_plans, over_fn_arity, test_escapes, calls, root_bindings, for_drivers, refinements, handles, constructions, parking_handlers, protocol_hashes, replyto_targets, waitfor_sites, handler_constructs, moves, copied_moves, fate_mutations, bind_facts, fate_gains, derived_uses, lent_tags, actor_gates, actor_sends, task_sends, task_mints, written_types, effects_taken, effects_passed, effect_packs, effect_slots, effect_adapted, handler_deps, handler_shapes, effect_prereqs, deductions, param_modes, primitives, fn_refs, refs, local_decls, type_ref_span_keys, value_span_keys, fate_reads, borrows, fn_lends, param_mutations, boundaries, decode_allows, lambda_captures, implicit_params, established_quals, carried_identities, implicit_args, fn_values, errors, discharges, self_calls, throw_calls } = self;
        // A node-keyed map, by its key's declaration.
        macro_rules! by_key {
            ($($t:ident),* $(,)?) => {$(
                for (k, v) in $t {
                    if let Some(p) = sink.part(k.decl) {
                        p.$t.insert(*k, v.clone());
                    }
                }
            )*};
        }
        // A map keyed by a handler's or an effect's symbol key.
        macro_rules! by_name {
            ($($t:ident),* $(,)?) => {$(
                for (k, v) in $t {
                    if let Some(p) = owners.named.get(k.as_str()).and_then(|d| sink.part(*d)) {
                        p.$t.insert(k.clone(), v.clone());
                    }
                }
            )*};
        }
        // A table kept in order, by the key at its end.
        macro_rules! in_order {
            ($($t:ident),* $(,)?) => {$(
                if all {
                    for row in $t {
                        if let Some(p) = sink.part(row_key(row).decl) {
                            p.$t.push(row.clone());
                        }
                    }
                }
            )*};
        }
        // A program-wide index: no declaration's.
        macro_rules! program_wide {
            ($($t:ident),* $(,)?) => {$(
                if all {
                    if let Some(p) = sink.rest() {
                        p.$t = $t.clone();
                    }
                }
            )*};
        }
        by_key!(
            expr_ty, const_names, arm_compares, narrowed_reads, converts, step_writes, retypes, ceilings, tests, when_missing, hole_arms, own_whens, over_plans, over_fn_arity, test_escapes,
            calls, root_bindings, for_drivers, handles, constructions,
            replyto_targets, 
            fate_mutations, bind_facts, fate_gains, derived_uses, lent_tags,
            effects_taken, effects_passed, effect_packs, effect_slots, effect_adapted,
            fn_refs,
            refs, fate_reads, borrows,
            boundaries, decode_allows, lambda_captures, 
            implicit_args, fn_values, moves, copied_moves,
        );
        by_key!(fn_lends, implicit_params, established_quals, handler_deps, handler_shapes, effect_prereqs, discharges, self_calls, throw_calls);
        // [decl-rows] A local, by the node it is declared at.
        for (f, locals) in local_decls {
            if !sink.wants_file(*f) {
                continue;
            }
            for l in locals {
                if let Some(p) = owners.at(*f, l.span, &hint).and_then(|d| sink.part(d)) {
                    p.local_decls.entry(*f).or_default().push(l.clone());
                }
            }
        }
        // [cmp-carry] A file's carried identities (the first writer in the
        // file's scope): the file's own.
        for (k, v) in carried_identities {
            if !sink.wants_file(k.0) {
                continue;
            }
            if let Some(p) = owners.decls.file_id(k.0).and_then(|d| sink.part(d)) {
                p.carried_identities.insert(k.clone(), v.clone());
            }
        }
        in_order!(waitfor_sites, handler_constructs, actor_gates, actor_sends, task_sends, task_mints);
        if all {
            by_key!(deductions, param_mutations, param_modes, primitives);
            by_name!(protocol_hashes);
            for h in parking_handlers {
                let p = match owners.named.get(h.as_str()) {
                    Some(d) => sink.part(*d),
                    None => sink.rest(),
                };
                if let Some(p) = p {
                    p.parking_handlers.insert(h.clone());
                }
            }
            for (at, ty) in written_types {
                // A row at no module's node (one the checker built and
                // dropped) has nothing to belong to.
                if let Some(p) = owners.types.get(at).and_then(|d| sink.part(*d)) {
                    p.written_types.insert(*at, ty.clone());
                }
            }
            for d in errors {
                if let Some(p) = owners.diag(d, &hint).and_then(|id| sink.part(id)) {
                    p.errors.push(d.clone());
                }
            }
        }
        program_wide!(refinements, type_ref_span_keys, value_span_keys);
    }

    /// [lsp-check-cache] [decl-rows] Inserts one part's rows (a file's,
    /// `split_files`, or a declaration's, `split_decls`): the keyed tables;
    /// what `Scope::Keyed` leaves out is the caller's.
    pub(crate) fn insert_rows(&mut self, rows: &Checked) {
        let Checked { decls: _, wire_effects: _, expr_ty, const_names, arm_compares, narrowed_reads, converts, step_writes, retypes, ceilings, tests, when_missing, hole_arms, own_whens, over_plans, over_fn_arity, test_escapes, calls, root_bindings, for_drivers, refinements, handles, constructions, parking_handlers, protocol_hashes, replyto_targets, waitfor_sites, handler_constructs, moves, copied_moves, fate_mutations, bind_facts, fate_gains, derived_uses, lent_tags, actor_gates, actor_sends, task_sends, task_mints, written_types, effects_taken, effects_passed, effect_packs, effect_slots, effect_adapted, handler_deps, handler_shapes, effect_prereqs, deductions, param_modes, primitives, fn_refs, refs, local_decls, type_ref_span_keys, value_span_keys, fate_reads, borrows, fn_lends, param_mutations, boundaries, decode_allows, lambda_captures, implicit_params, established_quals, carried_identities, implicit_args, fn_values, errors, discharges, self_calls, throw_calls } = rows;
        macro_rules! map {
            ($($t:ident),* $(,)?) => {$(
                self.$t.extend($t.iter().map(|(k, v)| (k.clone(), v.clone())));
            )*};
        }
        macro_rules! not_keyed {
            ($($t:ident),* $(,)?) => {$(
                let _ = $t;
            )*};
        }
        map!(
            expr_ty, const_names, arm_compares, narrowed_reads, converts, step_writes, retypes, ceilings, tests, when_missing, hole_arms, own_whens, over_plans, over_fn_arity, test_escapes,
            calls, root_bindings, for_drivers, handles, constructions,
            replyto_targets, 
            fate_mutations, bind_facts, fate_gains, derived_uses, lent_tags,
            effects_taken, effects_passed, effect_packs, effect_slots, effect_adapted,
            handler_deps, handler_shapes, effect_prereqs, 
            fn_refs, refs, fate_reads,
            borrows, fn_lends, boundaries, decode_allows, lambda_captures,
            implicit_params, established_quals,
            carried_identities, implicit_args, fn_values, moves, copied_moves, discharges, self_calls, throw_calls,
        );
        for (f, locals) in local_decls {
            self.local_decls.entry(*f).or_default().extend(locals.iter().cloned());
        }
        // Per walk step (`StepRows`), recomputed every check, or the walk's
        // own map (`param_mutations`, by the caller).
        not_keyed!(
            refinements, parking_handlers, protocol_hashes, waitfor_sites, handler_constructs, actor_gates, actor_sends, task_sends,
            task_mints, written_types, deductions, param_modes, primitives, type_ref_span_keys,
            value_span_keys, param_mutations, errors,
        );
    }
}

impl Checked {
    /// [lsp-check-cache] The keyed rows alone (what `insert_rows` inserts): a
    /// check cache's base, which a check starts from instead of inserting
    /// every cached file's rows one by one.
    pub(crate) fn keyed_clone(&self) -> Checked {
        let mut out = Checked::default();
        macro_rules! copy {
            ($($t:ident),* $(,)?) => {$( out.$t = self.$t.clone(); )*};
        }
        copy!(
            expr_ty, const_names, arm_compares, narrowed_reads, converts, step_writes, retypes, ceilings, tests, when_missing, hole_arms, own_whens, over_plans, over_fn_arity, test_escapes,
            calls, root_bindings, for_drivers, handles, constructions,
            replyto_targets, fate_mutations, bind_facts, fate_gains, derived_uses, lent_tags,
            effects_taken, effects_passed, effect_packs, effect_slots, effect_adapted,
            handler_deps, handler_shapes, effect_prereqs,
            fn_refs, refs, fate_reads, borrows, fn_lends, boundaries, decode_allows, lambda_captures,
            implicit_params, established_quals, carried_identities, implicit_args, fn_values, moves, copied_moves, discharges, self_calls, throw_calls,
            local_decls,
        );
        out
    }

    /// [lsp-check-cache] Takes `keyed`'s keyed rows as this check's (whose own
    /// keyed tables are still empty).
    pub(crate) fn adopt_keyed(&mut self, keyed: Checked) {
        macro_rules! take {
            ($($t:ident),* $(,)?) => {$( self.$t = keyed.$t; )*};
        }
        take!(
            expr_ty, const_names, arm_compares, narrowed_reads, converts, step_writes, retypes, ceilings, tests, when_missing, hole_arms, own_whens, over_plans, over_fn_arity, test_escapes,
            calls, root_bindings, for_drivers, handles, constructions,
            replyto_targets, fate_mutations, bind_facts, fate_gains, derived_uses, lent_tags,
            effects_taken, effects_passed, effect_packs, effect_slots, effect_adapted,
            handler_deps, handler_shapes, effect_prereqs,
            fn_refs, refs, fate_reads, borrows, fn_lends, boundaries, decode_allows, lambda_captures,
            implicit_params, established_quals, carried_identities, implicit_args, fn_values, moves, copied_moves, discharges, self_calls, throw_calls,
            local_decls,
        );
    }

    /// [lsp-check-cache] Takes out one part's keyed rows (`rows`, as
    /// `insert_rows` put them in).
    pub(crate) fn remove_rows(&mut self, rows: &Checked) {
        macro_rules! remove {
            ($($t:ident),* $(,)?) => {$( for k in rows.$t.keys() { self.$t.remove(k); } )*};
        }
        remove!(
            expr_ty, const_names, arm_compares, narrowed_reads, converts, step_writes, retypes, ceilings, tests, when_missing, hole_arms, own_whens, over_plans, over_fn_arity, test_escapes,
            calls, root_bindings, for_drivers, handles, constructions,
            replyto_targets, fate_mutations, bind_facts, fate_gains, derived_uses, lent_tags,
            effects_taken, effects_passed, effect_packs, effect_slots, effect_adapted,
            handler_deps, handler_shapes, effect_prereqs,
            fn_refs, refs, fate_reads, borrows, fn_lends, boundaries, decode_allows, lambda_captures,
            implicit_params, established_quals, carried_identities, implicit_args, fn_values, moves, copied_moves, discharges, self_calls, throw_calls,
        );
        for (f, locals) in &rows.local_decls {
            if let Some(mine) = self.local_decls.get_mut(f) {
                mine.retain(|l| !locals.contains(l));
            }
        }
    }

    /// [flow-join] Forgets every row at a node of declaration `decl` whose
    /// ordinal in file tag `file` is in `lo..=hi`, a synthetic key at such
    /// a node's included (its origin is the node's): what a loop body's walk
    /// recorded, before the next walk records it again from a wider head
    /// (`Checker::begin_rewalk`), so that no row a walk wrote and the last
    /// did not survives it. Left: the rows of what a walk finds through
    /// fate links (the moves, the mutations and derived uses of linked
    /// values, the links at reads and bindings), which every walk adds to — a later walk starts from the back edge's
    /// links alone, so the first turn's are only the first walk's
    /// [fate-link] — and the rows placed by no node (the written types, a
    /// file's carried identities, the program-wide indexes, the parking
    /// set, the protocol hashes), the walk's `param_mutations`, and the
    /// diagnostics, which the walks keep their own way. Exhaustive by
    /// construction, like `route`.
    pub(crate) fn forget_nodes(&mut self, decl: DeclId, file: u32, lo: u32, hi: u32) {
        self.forget_nodes_in(decl, file, lo, hi, &|_| true);
    }

    /// [call-over-cells] Forgets what `forget_nodes` does, but only at the
    /// per-arm copies made under copy `base` (`Span::copy`): before an
    /// `over` checks its leaves' copies, what an earlier one inside the call
    /// made goes, since a copy of the call numbers that inner call's copies
    /// alike. The node's own rows, and every sibling copy's, stay.
    pub(crate) fn forget_copies(&mut self, decl: DeclId, file: u32, lo: u32, hi: u32, base: u32) {
        let under = move |copy: u32| {
            let mut c = copy;
            while c > base {
                c /= Span::COPY_ARMS + 1;
                if c == base {
                    return true;
                }
            }
            false
        };
        self.forget_nodes_in(decl, file, lo, hi, &under);
    }

    /// [call-over] Forgets what was recorded of nodes `lo..=hi` of `decl` in
    /// `file`, in copy `base` itself and in every copy under it: an `over`
    /// call's probe of an operand that is checked again in its leaves.
    pub(crate) fn forget_checked(&mut self, decl: DeclId, file: u32, lo: u32, hi: u32, base: u32) {
        let under = move |copy: u32| {
            let mut c = copy;
            loop {
                if c == base {
                    return true;
                }
                if c < base || c == 0 {
                    return false;
                }
                c /= Span::COPY_ARMS + 1;
            }
        };
        self.forget_nodes_in(decl, file, lo, hi, &under);
    }

    fn forget_nodes_in(&mut self, decl: DeclId, file: u32, lo: u32, hi: u32, copy: &dyn Fn(u32) -> bool) {
        let Checked { decls: _, wire_effects: _, expr_ty, const_names, arm_compares, narrowed_reads, converts, step_writes, retypes, ceilings, tests, when_missing, hole_arms, own_whens, over_plans, over_fn_arity, test_escapes, calls, root_bindings, for_drivers, refinements: _, handles, constructions, parking_handlers: _, protocol_hashes: _, replyto_targets, waitfor_sites, handler_constructs, moves: _, copied_moves: _, fate_mutations: _, bind_facts: _, fate_gains: _, derived_uses: _, lent_tags: _, actor_gates, actor_sends, task_sends, task_mints, written_types: _, effects_taken, effects_passed, effect_packs, effect_slots, effect_adapted, handler_deps, handler_shapes, effect_prereqs, deductions, param_modes, primitives, fn_refs, refs, local_decls, type_ref_span_keys: _, value_span_keys: _, fate_reads: _, borrows, fn_lends, param_mutations: _, boundaries, decode_allows, lambda_captures, implicit_params, established_quals, carried_identities: _, implicit_args, fn_values, errors: _, discharges, self_calls, throw_calls } = self;
        let inside = |span: &Span| span.is_numbered() && span.file == file && (lo..=hi).contains(&span.node) && copy(span.copy);
        let at = |k: &crate::check::Key| k.decl == decl && inside(&k.span);
        macro_rules! keyed {
            ($($t:ident),* $(,)?) => {$(
                $t.retain(|k, _| !at(k));
            )*};
        }
        keyed!(
            expr_ty, const_names, arm_compares, narrowed_reads, converts, step_writes, retypes, ceilings, tests, when_missing, hole_arms, own_whens, over_plans, over_fn_arity, test_escapes, calls, root_bindings, for_drivers, handles, constructions,
            replyto_targets, effects_taken, effects_passed, effect_packs,
            effect_slots, effect_adapted, handler_deps, handler_shapes, effect_prereqs, deductions, param_modes, primitives,
            fn_refs, refs, borrows, fn_lends, boundaries, decode_allows, lambda_captures,
            implicit_params, established_quals, implicit_args, fn_values, discharges, self_calls, throw_calls,
        );
        macro_rules! in_order {
            ($($t:ident),* $(,)?) => {$(
                $t.retain(|row| !at(row_key(row)));
            )*};
        }
        in_order!(waitfor_sites, handler_constructs, actor_gates, actor_sends, task_sends, task_mints);
        for locals in local_decls.values_mut() {
            locals.retain(|l| !inside(&l.span));
        }
    }

    /// [lsp-check-cache] Moves every row to the files' new places, `map`
    /// answering a file's new index (`None`: the file is gone): the keys'
    /// origins, the definition sites, the locals and carried identities by
    /// file, the diagnostics. False when a row is placed in a file that is
    /// gone. Exhaustive by construction, like `route`.
    pub(crate) fn remap_files(&mut self, map: &dyn Fn(usize) -> Option<usize>) -> bool {
        let Checked { decls: _, wire_effects: _, expr_ty, const_names, arm_compares, narrowed_reads, converts, step_writes, retypes, ceilings, tests, when_missing, hole_arms, own_whens, over_plans, over_fn_arity, test_escapes, calls, root_bindings, for_drivers, refinements: _, handles, constructions, parking_handlers: _, protocol_hashes: _, replyto_targets, waitfor_sites, handler_constructs, moves, copied_moves, fate_mutations, bind_facts, fate_gains, derived_uses, lent_tags, actor_gates, actor_sends, task_sends, task_mints, written_types: _, effects_taken, effects_passed, effect_packs, effect_slots, effect_adapted, handler_deps, handler_shapes, effect_prereqs, deductions, param_modes, primitives, fn_refs, refs, local_decls, type_ref_span_keys: _, value_span_keys: _, fate_reads, borrows, fn_lends, param_mutations, boundaries, decode_allows, lambda_captures, implicit_params, established_quals, carried_identities, implicit_args, fn_values, errors, discharges, self_calls, throw_calls } = self;
        let mut ok = true;
        let mut at = |f: usize| -> usize {
            match map(f) {
                Some(n) => n,
                None => {
                    ok = false;
                    f
                }
            }
        };
        macro_rules! keyed {
            ($($t:ident),* $(,)?) => {$(
                *$t = std::mem::take($t).into_iter().map(|(k, v)| (k.with_file(at(k.file())), v)).collect();
            )*};
        }
        keyed!(
            expr_ty, const_names, arm_compares, narrowed_reads, converts, step_writes, retypes, ceilings, tests, when_missing, hole_arms, own_whens, over_plans, over_fn_arity, test_escapes, calls, root_bindings, for_drivers, handles, constructions,
            replyto_targets, moves, copied_moves, fate_mutations, bind_facts, fate_gains, derived_uses, lent_tags, effects_taken, effects_passed, effect_packs,
            effect_slots, effect_adapted, handler_deps, handler_shapes, effect_prereqs, deductions, param_modes, primitives,
            fn_refs, refs, fate_reads, borrows, fn_lends, param_mutations, boundaries, decode_allows, lambda_captures,
            implicit_params, established_quals, implicit_args, fn_values, discharges, self_calls, throw_calls,
        );
        for r in refs.values_mut() {
            if let Some(site) = r.site_mut() {
                site.file = at(site.file);
            }
        }
        // The keys rows hold of other nodes.
        let mut key = |k: &mut crate::check::Key| *k = k.with_file(at(k.file()));
        for reads in fate_reads.values_mut() {
            reads.iter_mut().for_each(|r| key(&mut r.bind));
        }
        for gains in fate_gains.values_mut() {
            gains.iter_mut().for_each(|(_, ls)| ls.iter_mut().for_each(|l| key(&mut l.stamp)));
        }
        for fact in bind_facts.values_mut() {
            key(&mut fact.stamp);
            fact.links.iter_mut().for_each(|l| key(&mut l.stamp));
            fact.origins.iter_mut().for_each(&mut key);
        }
        for test in tests.values_mut() {
            if let crate::check::Test::Holds(checks) = test {
                checks.iter_mut().filter_map(|c| c.implicits_at.as_mut()).for_each(&mut key);
            }
        }
        *local_decls = std::mem::take(local_decls).into_iter().map(|(f, v)| (at(f), v)).collect();
        *carried_identities = std::mem::take(carried_identities).into_iter().map(|((f, id, ty), v)| ((at(f), id, ty), v)).collect();
        for (_, k) in waitfor_sites.iter_mut().chain(actor_gates.iter_mut()) {
            *k = k.with_file(at(k.file()));
        }
        for (_, _, k) in handler_constructs.iter_mut().chain(task_mints.iter_mut()) {
            *k = k.with_file(at(k.file()));
        }
        for (_, _, k) in actor_sends.iter_mut().chain(task_sends.iter_mut()) {
            *k = k.with_file(at(k.file()));
        }
        for d in errors.iter_mut() {
            d.file = at(d.file);
        }
        ok
    }
}

/// The key a row kept in order ends with.
trait RowKey {
    fn key(&self) -> &crate::check::Key;
}
impl<A> RowKey for (A, crate::check::Key) {
    fn key(&self) -> &crate::check::Key {
        &self.1
    }
}
impl<A, B> RowKey for (A, B, crate::check::Key) {
    fn key(&self) -> &crate::check::Key {
        &self.2
    }
}
fn row_key<R: RowKey>(row: &R) -> &crate::check::Key {
    row.key()
}
