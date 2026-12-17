//! Deduction inference and validation [deduce-syntax] [deduce-infer].
//!
//! A function's deduction list (`-> [list: Mut] T`) states what a call
//! does to each parameter: a listed parameter is given back to the caller
//! (borrowed) with the stated qualifiers still known; a parameter omitted
//! from a *written* list is moved.
//!
//! Each entry has a polarity [deduce-syntax]: plain qualifier names are
//! *exhaustive* (only those survive — including qualifiers the callee
//! never declared), `-Q` is a *delta* (drop `Q`, keep the rest), a bare
//! entry keeps everything, and `Never` means moved. The removal set is
//! computed at the call site against the qualifiers the *argument*
//! carries, which is what makes the exhaustive form sound: a function
//! that mutates a value can invalidate claims about its contents that its
//! signature never mentions, so such a parameter may not keep
//! "everything else" — the bare and delta forms are rejected there. A
//! bodyless fn has no inference at all: it must declare its effects,
//! deductions, and return type [decl-explicit], so there is nothing to
//! approximate.
//!
//! An unwritten list is inferred as the strictest deduction over all uses
//! of each parameter in the body (including moves), iterated to a
//! fixpoint over the call graph: inference starts optimistic (keep-all)
//! and facts only shrink along `KeepAll` → `Remove` (growing) →
//! `Exhaustive` (shrinking), so the iteration terminates. Exhaustiveness
//! is contagious: handing a parameter to an exhaustive callee makes the
//! caller's own entry exhaustive. Written lists are validated against the
//! same body facts: promising a parameter back that the body moves, or a
//! qualifier the body may remove, is an error.
//!
//! The Kotlin backend ignores deductions; they are the Rust backend's
//! ownership/borrow contract, computed and stored here so the typed IR
//! carries them.
//!
//! Lenient like the rest of the checker: uses that cannot be resolved
//! (backend interop, effect-member calls, non-`fn` callees) are treated
//! as plain borrows that preserve all qualifiers. Value flow of a bare
//! parameter out of a branch/loop tail is not tracked as a move yet.

use std::collections::{HashMap, HashSet};

use salvo_syntax::ast::{
    DeductionTarget, Ident,
    Block, Deduction, DeductionKind, EffectDecl, Expr, FnDecl, Item, LambdaBody, Param,
    QualSubject, SafeAccess, Stmt, StrExprPart, StructLitFieldKind, Type,
};
use salvo_syntax::messages;
use salvo_syntax::Span;

use crate::check::{Checked, Key};
use crate::types::{QualEffect, Ty};
use crate::diag::FileDiagnostic;
use crate::program::Program;
use crate::decl_id::DeclId;

/// The deduction facts for one parameter [deduce-syntax].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParamDeduction {
    pub param: String,
    /// False when a call moves the parameter (omitted from a written
    /// deduction list, written as `[p: Never]`, or inferred as moved).
    pub kept: bool,
    /// What a call does to the *argument's* known qualifiers. Only
    /// meaningful when `kept`.
    pub effect: QualEffect,
    /// [proj-infer] An `in p` entry names this parameter: the
    /// result holds a borrow of it. Only ever `true` from a written clause.
    pub lent: bool,
    /// [deduce-syntax] The entry was *written* (`=> p …`), as opposed to
    /// inferred from the body or defaulted: written entries are fixed points
    /// of inference and are validated against the body; the rest follow it.
    pub written: bool,
}

/// One function participating in inference.
struct FnInfo<'p> {
    key: DeclId,
    /// The file it is declared in.
    file: usize,
    decl: &'p FnDecl,
}

/// [deduce-default] Every top-level `fn`'s contract, from its signature
/// alone: the written entries over the per-parameter defaults. Known before
/// any body is walked, which is what lets the first checking walk be a real
/// one (the pipeline record step 2).
/// Shape errors in written lists are reported by [`infer`], not here.
pub(crate) fn contracts(
    program: &Program,
    decls: &crate::decl_id::DeclIndex,
) -> HashMap<DeclId, Vec<ParamDeduction>> {
    let no_mutations: HashSet<String> = HashSet::new();
    let mut states: HashMap<DeclId, Vec<ParamDeduction>> = HashMap::new();
    for (file_idx, ast) in program.modules.iter().enumerate() {
        for (item_idx, item) in ast.items.iter().enumerate() {
            let Item::Fn(f) = item else { continue };
            let state = match &f.deductions {
                Some(list) => from_written(f, list, &no_mutations, |_, _| {}),
                None => defaults(f),
            };
            states.insert(decls.fn_at(file_idx, item_idx), state);
        }
    }
    states
}

/// What validating one file's deductions reported, in the pass's three
/// steps (written lists, fn bodies, handler members) [lsp-check-cache].
pub(crate) type FileDeductions = [Vec<FileDiagnostic>; 3];

/// Validates the deduction list of every top-level `fn` against its body and
/// stores the contracts in `checked.deductions` [deduce-default].
/// [lsp-check-cache] A file `settled` answers for (one the check did not
/// walk) is not validated again: what it reported is. Answers what each file
/// reported.
pub(crate) fn infer<'p>(
    program: &'p Program,
    symbols: &crate::Symbols<'p>,
    checked: &mut Checked,
    settled: &dyn Fn(usize) -> Option<FileDeductions>,
) -> HashMap<usize, FileDeductions> {
    let no_mutations: HashSet<String> = HashSet::new();
    let no_state: HashSet<String> = HashSet::new();
    let decls_arc = checked.decls.clone();
    let decls: &crate::decl_id::DeclIndex = &decls_arc;
    // [qual-subject] Provenance qualifiers survive every call, so an
    // inferred entry must not claim to remove one. Collected program-wide,
    // by key [qual-identity].
    let provenance: HashSet<String> = program
        .modules
        .iter()
        .flat_map(|ast| ast.items.iter())
        .filter_map(|item| match item {
            Item::Qualifier(q) if q.subject == QualSubject::Provenance => {
                Some(symbols.qual_key(q).to_string())
            }
            _ => None,
        })
        .collect();
    let mut fns: Vec<FnInfo<'_>> = Vec::new();
    for (file_idx, ast) in program.modules.iter().enumerate() {
        for (item_idx, item) in ast.items.iter().enumerate() {
            if let Item::Fn(f) = item {
                fns.push(FnInfo { key: checked.decls.fn_at(file_idx, item_idx), file: file_idx, decl: f });
            }
        }
    }
    // `fn_decls` covers every fn: a callee's declaration is found by key.
    let fn_decls: HashMap<DeclId, &FnDecl> = program
        .modules
        .iter()
        .enumerate()
        .flat_map(|(file_idx, ast)| {
            ast.items.iter().enumerate().filter_map(move |(item_idx, item)| match item {
                Item::Fn(f) => Some((decls.fn_at(file_idx, item_idx), f)),
                _ => None,
            })
        })
        .collect();
    // [call-resolve] Effect members are not keyed by their `DeclId` — the handler is picked
    // at run time — but they *declare* their deductions ([decl-explicit]),
    // and the checker recorded which effect instance each member call
    // dispatches through. Together those give the callee contract, so a
    // member that takes ownership is seen as moving its argument here too
    // (it already does at the call site, in `check_effect_call`).
    // [type-identity] By symbol key, which is what `effects_passed` records for a receiver:
    // two modules may each declare an effect of one name.
    let effects: HashMap<String, &EffectDecl> =
        symbols.effects.iter().map(|(k, e)| (k.to_string(), *e)).collect();
    let effect_calls = &checked.effects_passed;
    // [proj-field] Which struct fields are borrows: storing into one
    // lends the value, so the parameter it came from stays kept. By symbol
    // key [type-identity], which is what the literal's checked type names.
    let proj_fields: HashMap<String, HashSet<String>> = symbols
        .structs
        .iter()
        .filter_map(|(k, sd)| {
            let names: HashSet<String> = sd
                .fields
                .iter()
                .filter(|f| f.ty.as_ref().is_some_and(|t| type_has_proj(t) || names_rooted_union(t, &symbols.type_aliases)))
                .map(|f| f.name.name.clone())
                .collect();
            (!names.is_empty()).then(|| (k.to_string(), names))
        })
        .collect();
    let expr_ty = &checked.expr_ty;
    let over_plans = &checked.over_plans;
    let over_fn_arity = &checked.over_fn_arity;

    // [deduce-default] The contract of every fn is a function of its
    // signature alone (user decision 2026-10-11): the per-parameter default
    // (a `send fn` consumes, a plain `fn` keeps, a `Mut` parameter keeps only
    // `Mut`), with any written entry overriding its parameter. No body
    // inference, so no fixpoint over the call graph (`contracts` computes the
    // same before any walk).
    let mut by_file: HashMap<usize, FileDeductions> = HashMap::new();
    let mut kept: HashMap<usize, FileDeductions> = HashMap::new();
    for f in fns.iter().map(|f| f.file).chain(0..program.modules.len()) {
        if !kept.contains_key(&f) {
            if let Some(d) = settled(f) {
                kept.insert(f, d);
            }
        }
    }
    let mut states: HashMap<DeclId, Vec<ParamDeduction>> = HashMap::new();
    for f in &fns {
        let errors = &mut by_file.entry(f.file).or_default()[0];
        let before = errors.len();
        let state = match &f.decl.deductions {
            Some(list) => from_written(f.decl, list, &no_mutations, |span, msg| {
                errors.push(FileDiagnostic::error(f.file, span, msg));
            }),
            None => defaults(f.decl),
        };
        redirect_stamped(f.decl, &f.key, decls, &mut errors[before..]);
        states.insert(f.key, state);
    }

    // [deduce-default] Validate every bodied fn's contract — defaults and
    // written entries alike — against the body: the contract may be *stricter*
    // than the body (dropping qualifiers, or moving a parameter the body gives
    // back) but never looser, so a kept parameter the body moves is an error
    // naming the `!p` remedy. (Before 2026-10-11 an unwritten parameter was
    // inferred from the body and so could never fail this; now the default
    // keep is checked like a written one.)
    for f in &fns {
        let Some(body) = &f.decl.body else { continue };
        if kept.contains_key(&f.file) {
            continue;
        }
        let inferred = infer_body(
            f,
            body,
            &checked.calls,
            &fn_decls,
            &states,
            &provenance,
            &effects,
            effect_calls,
            &no_state,
            &checked.refinements,
            &proj_fields,
            expr_ty,
            over_plans,
            over_fn_arity,
            &checked.converts,
            &checked.lent_tags,
            decls,
        );
        let contract = &states[&f.key];
        let errors = &mut by_file.entry(f.file).or_default()[1];
        let before = errors.len();
        validate_contract(f.file, f.decl, contract, &inferred, errors);
        redirect_stamped(f.decl, &f.key, decls, &mut errors[before..]);
    }

    // [effect-handler] Handler members are declarations with bodies too, and
    // their contract is applied at call sites like a named call's
    // ([decl-explicit], [call-resolve]) — so a contract that promises more
    // than the body delivers is the same bug there. They are not keyed by their `DeclId`
    // (not top-level items), so they are validated here.
    for (file_idx, ast) in program.modules.iter().enumerate() {
        if kept.contains_key(&file_idx) {
            continue;
        }
        for (item_idx, item) in ast.items.iter().enumerate() {
            let Item::Handler(h) = item else { continue };
            for (mi, m) in h.fns.iter().enumerate() {
                let Some(body) = &m.body else { continue };
                let Some(key) = checked.decls.member(file_idx, item_idx, mi + 1) else { continue };
                let info = FnInfo { key, file: file_idx, decl: m };
                let contract = match &m.deductions {
                    Some(list) => from_written(m, list, &no_mutations, |_, _| {}),
                    None => defaults(m),
                };
                let state_names: HashSet<String> =
                    h.state.iter().map(|s| s.name.name.clone()).collect();
                let inferred = infer_body(
                    &info,
                    body,
                    &checked.calls,
                    &fn_decls,
                    &states,
                    &provenance,
                    &effects,
                    effect_calls,
                    &state_names,
                    &checked.refinements,
                    &proj_fields,
                    expr_ty,
                    over_plans,
                    over_fn_arity,
                    &checked.converts,
                    &checked.lent_tags,
                    decls,
                );
                validate_contract(file_idx, m, &contract, &inferred, &mut by_file.entry(file_idx).or_default()[2]);
            }
        }
    }

    // A kept file's report is what it was; the order is the pass's own:
    // every file's written lists, then bodies, then handler members.
    for (f, d) in kept {
        by_file.insert(f, d);
    }
    let mut files: Vec<usize> = by_file.keys().copied().collect();
    files.sort_unstable();
    for step in 0..3 {
        for f in &files {
            checked.errors.extend(by_file[f][step].iter().cloned());
        }
    }
    // [node-id] At each fn's name (`Key::name_of`).
    checked.deductions = states.into_iter().map(|(k, d)| (crate::check::Key::name_of(k), d)).collect();
    by_file
}

thread_local! {
    /// [qual-identity] The written qualifier keys of the program being
    /// checked (`resolve::qual_ref_keys`), while a check runs: what the
    /// contract machinery, which reads qualifiers off the text, names a
    /// written qualifier by (`qual_name`).
    static QUAL_KEYS: std::cell::RefCell<Option<std::sync::Arc<HashMap<crate::resolve::CopyKey, String>>>> = const { std::cell::RefCell::new(None) };
}

/// [qual-identity] Puts `keys` in force for this thread until the guard drops.
pub(crate) fn with_qual_keys(keys: std::sync::Arc<HashMap<crate::resolve::CopyKey, String>>) -> QualKeysGuard {
    QualKeysGuard(QUAL_KEYS.with(|k| k.replace(Some(keys))))
}

pub(crate) struct QualKeysGuard(Option<std::sync::Arc<HashMap<crate::resolve::CopyKey, String>>>);

impl Drop for QualKeysGuard {
    fn drop(&mut self) {
        let previous = self.0.take();
        QUAL_KEYS.with(|k| *k.borrow_mut() = previous);
    }
}

/// [qual-identity] The key a written qualifier reference names: its
/// declaration's (`Name§module` for one not std's), or its name.
pub fn qual_name(q: &salvo_syntax::ast::TypeRef) -> String {
    QUAL_KEYS
        .with(|k| k.borrow().as_ref().and_then(|keys| crate::resolve::copy_key(q).and_then(|at| keys.get(&at).cloned())))
        .unwrap_or_else(|| q.name.name.clone())
}

/// The qualifier keys written on the outside of a parameter type, in
/// declaration order (`Mut NonEmpty List<T>` -> `["Mut", "NonEmpty"]`).
pub fn declared_quals(ty: &Type) -> Vec<String> {
    match ty {
        Type::Named { qualifiers, .. } => {
            qualifiers.iter().map(qual_name).collect()
        }
        // [tag-claims] A group (`Good (Mut List<T>)`) says the claims of both
        // its own qualifiers and the type's: a tag holds its payload's claims.
        Type::QualifiedGroup { qualifiers, base, .. } => {
            let mut names: Vec<String> = qualifiers.iter().map(qual_name).collect();
            names.extend(declared_quals(base));
            names
        }
        Type::Nullable { inner, .. } => declared_quals(inner),
        Type::Spread { inner, .. } | Type::Marked { inner, .. } => declared_quals(inner),
        _ => Vec::new(),
    }
}

/// Everything kept with nothing stripped: the optimistic starting point of
/// inference. Bodyless fns never reach it — they must declare their lists
/// [decl-explicit].
pub(crate) fn optimistic(decl: &FnDecl) -> Vec<ParamDeduction> {
    decl.params
        .iter()
        .map(|p| ParamDeduction {
            param: p.name.name.clone(),
            kept: true,
            effect: QualEffect::KeepAll,
            lent: false,
            written: false,
        })
        .collect()
}

/// A written deduction list, validated for shape: entries must name a
/// parameter (once), exhaustive entries may only keep qualifiers declared
/// on that parameter, and `Never` is the only type form [deduce-syntax].
/// `mutated` names the parameters the body invalidates; for those, only
/// the exhaustive form is sound (see the soundness rule under D1).
pub(crate) fn from_written(
    decl: &FnDecl,
    list: &[Deduction],
    mutated: &HashSet<String>,
    mut error: impl FnMut(Span, messages::Message),
) -> Vec<ParamDeduction> {
    for (i, d) in list.iter().enumerate() {
        // Every parameter an entry names — plainly, as a field path's root,
        // or as a projection source — must exist.
        let mut named: Vec<&Ident> = Vec::new();
        if let DeductionTarget::Param { name, .. } = &d.target {
            named.push(name);
        }
        if let Some(sources) = d.proj_sources() {
            named.extend(sources.iter());
        }
        for n in named {
            if n.name == salvo_syntax::DISCARD {
                // [var-discard]
                error(n.span, messages::var_discard_deduction());
            } else if !decl.params.iter().any(|p| p.name.name == n.name) {
                error(n.span, messages::deduce_syntax_unknown_param(&n.name));
            }
        }
        if let Some(pn) = d.param_name() {
            // [qual-preserve] A `preserve` entry accompanies the parameter's
            // ordinary one — it speaks about *other* values' claims — so it
            // is exempt from the once-rule on both sides.
            let is_preserve = |x: &Deduction| matches!(x.kind, DeductionKind::Preserve(_));
            if !is_preserve(d)
                && list[..i].iter().any(|prev| {
                    !is_preserve(prev)
                        && prev.param_name().is_some_and(|q| q.name == pn.name)
                })
            {
                error(d.span, messages::deduce_syntax_duplicate_param(&pn.name));
            }
        }
    }
    // [proj-infer] The parameters some `in …` entry names.
    let lent_names: HashSet<&str> = list
        .iter()
        .filter_map(|d| d.proj_sources())
        .flatten()
        .map(|i| i.name.as_str())
        .collect();
    decl.params
        .iter()
        .map(|p| {
            let declared = declared_quals(&p.ty);
            let name = p.name.name.clone();
            let lent = lent_names.contains(name.as_str());
            let Some(d) = list.iter().find(|d| {
                // [qual-preserve] Not an ownership entry.
                !matches!(d.kind, DeductionKind::Preserve(_)) && d.param_name().is_some_and(|n| n.name == name)
            }) else {
                // [deduce-default] Unmentioned by the clause: the parameter
                // takes its default (a written clause is partial — the entries
                // it omits are not inferred, they default like a clauseless
                // fn's, per-parameter). The `lent` flag still comes from any
                // `in …` entry naming this parameter.
                let mut d = default_param(decl, p);
                d.lent = lent;
                return d;
            };
            let invalidates = mutated.contains(&name);
            let effect = match &d.kind {
                // [implicit-with] The fill-together relation is a statement
                // about which *implicits* travel together, read where a
                // call fills them.
                DeductionKind::With { .. } => {
                    return ParamDeduction {
                        param: name,
                        kept: true,
                        effect: QualEffect::KeepAll,
                        lent: false,
                        written: false,
                    };
                }
                // [linear-defer] Consumed either way: a deferred
                // obligation leaves the caller's hands exactly as a moved
                // one does — what differs is only what the *body* may do
                // with it, which is the checker's business, not the
                // contract-shape's.
                DeductionKind::Moved | DeductionKind::Deferred => {
                    return ParamDeduction {
                        param: name,
                        kept: false,
                        effect: QualEffect::Exhaustive(Vec::new()),
                        lent: false,
                        written: true,
                    };
                }
                // A projection kind never reaches here (`param_name` is
                // `None` for it); the exhaustive default is unreachable.
                DeductionKind::Proj(_) => QualEffect::KeepAll,
                // [qual-preserve] Not an ownership fact: the entry speaks
                // about *other* values' claims, and the parameter's own
                // entry (or its absence) decides keptness as ever.
                DeductionKind::Preserve(_) => QualEffect::KeepAll,
                DeductionKind::KeepAll => {
                    if invalidates {
                        error(d.span, messages::deduce_syntax_mutated_keep_all(&name, &declared.join(" ")));
                    }
                    QualEffect::KeepAll
                }
                DeductionKind::Remove(items) => {
                    if invalidates {
                        error(d.span, messages::deduce_syntax_mutated_remove(&name, &declared.join(" ")));
                    }
                    let mut drop = Vec::new();
                    for q in items {
                        if !q.args.is_empty() {
                            error(q.span, messages::deduce_syntax_type_narrowing());
                            continue;
                        }
                        drop.push(qual_name(q));
                    }
                    QualEffect::Remove(drop)
                }
                DeductionKind::Exhaustive { quals, reapplied } => {
                    let mut keep = Vec::new();
                    // [deduce-reapply] A re-applied entry may carry the
                    // qualifier's arguments (`+Heap<T>(?cmp)`), which is the
                    // point of the spelling: it names the claim it establishes.
                    // A plain entry may not — there the identity travels with
                    // the type and restating it would be a second source of
                    // truth [cmp-binder]. The checker validates the arguments
                    // and the same-file rule, where the lowered types are.
                    for (q, is_reapplied) in quals
                        .iter()
                        .map(|q| (q, false))
                        .chain(reapplied.iter().map(|q| (q, true)))
                    {
                        if !q.args.is_empty() && !is_reapplied {
                            error(q.span, messages::deduce_syntax_type_narrowing());
                            continue;
                        }
                        // [deduce-gained] A plain entry naming a qualifier the
                        // parameter does not declare is legal when the *body*
                        // establishes it — through a refinement, so the claim's
                        // owner said so [qual-refn] — and that is only knowable
                        // once the body has been walked. With a body the
                        // judgement is `validate_written`'s; without one (an
                        // `intrinsic fn`, an effect member) there is nothing to
                        // check against, so it is refused here.
                        let key = qual_name(q);
                        if !declared.contains(&key)
                            && !is_reapplied
                            && decl.body.is_none()
                        {
                            error(q.span, messages::deduce_gained_bodiless(&q.name.name, &name));
                        } else {
                            keep.push(key);
                        }
                    }
                    QualEffect::Exhaustive(keep)
                }
            };
            ParamDeduction {
                param: name,
                kept: true,
                effect,
                lent,
                written: true,
            }
        })
        .collect()
}

/// [deduce-default] [comptime-instantiate] [node-origin] A stamped fn's contract
/// errors at a copied node — a clause member's parameter [obligation-by] —
/// land where its origin says, as its body's errors do, attributed to the
/// fn — in the file a copy's field or arm is declared in, by the span's tag.
fn redirect_stamped(decl: &FnDecl, id: &DeclId, decls: &crate::decl_id::DeclIndex, errors: &mut [FileDiagnostic]) {
    let Some(stamp) = &decl.stamped else { return };
    for e in errors {
        if e.span.is_written() {
            continue;
        }
        let (span, message) = crate::origin::render(stamp, e.span, std::mem::take(&mut e.message));
        e.file = decls.file_of(span).unwrap_or(e.file);
        e.span = span;
        e.message = message;
        e.decl = Some(*id);
    }
}

/// [deduce-default] The **default** deduction for one parameter, used where no
/// written entry overrides it (user decision 2026-10-11, replacing
/// body-inference): a `send fn` consumes every parameter (the message owns its
/// payload); a plain `fn` keeps every parameter, and a parameter whose declared
/// type carries `Mut` keeps only `Mut` (the exhaustive form, since a mutable
/// parameter the body may change cannot promise other qualifiers back).
pub(crate) fn default_param(decl: &FnDecl, p: &Param) -> ParamDeduction {
    if decl.is_send {
        return ParamDeduction {
            param: p.name.name.clone(),
            kept: false,
            effect: QualEffect::Exhaustive(Vec::new()),
            lent: false,
            written: false,
        };
    }
    let declared = declared_quals(&p.ty);
    let effect = if declared.iter().any(|q| q == "Mut") {
        QualEffect::Exhaustive(vec!["Mut".to_string()])
    } else {
        QualEffect::KeepAll
    };
    ParamDeduction {
        param: p.name.name.clone(),
        kept: true,
        effect,
        lent: false,
        written: false,
    }
}

/// [deduce-default] Every parameter at its default: the contract of a fn with
/// no written clause.
pub(crate) fn defaults(decl: &FnDecl) -> Vec<ParamDeduction> {
    decl.params.iter().map(|p| default_param(decl, p)).collect()
}

/// Re-derives one fn's deduction facts from its body, given the current
/// state of every other fn [deduce-infer].
#[allow(clippy::too_many_arguments)]
fn infer_body<'a, 'p>(
    f: &FnInfo<'p>,
    body: &'p Block,
    calls: &'a crate::check::KeyMap<crate::check::Call>,
    fn_decls: &'a HashMap<DeclId, &'p FnDecl>,
    states: &'a HashMap<DeclId, Vec<ParamDeduction>>,
    provenance: &'a HashSet<String>,
    effects: &'a HashMap<String, &'p EffectDecl>,
    effect_calls: &'a crate::check::KeyMap<crate::check::EffectsPassed>,
    state_names: &'a HashSet<String>,
    refinements: &'a crate::refine::Refinements,
    proj_fields: &'a HashMap<String, HashSet<String>>,
    expr_ty: &'a crate::check::KeyMap<Ty>,
    over_plans: &'a crate::check::KeyMap<crate::check::OverPlan>,
    over_fn_arity: &'a crate::check::KeyMap<u8>,
    converts: &'a crate::check::KeyMap<crate::check::Convert>,
    lent_tags: &'a crate::check::KeyMap<()>,
    decls: &'a crate::decl_id::DeclIndex,
) -> Vec<ParamDeduction> {
    let mut walk = Walk {
        file: f.file,
        decls,
        key_hint: std::cell::Cell::new(0),
        calls,
        fn_decls,
        states,
        params: optimistic(f.decl),
        decl: f.decl,
        provenance,
        effects,
        effect_calls,
        state_names,
        refinements,
        cond_depth: 0,
        proj_fields,
        expr_ty,
        over_plans,
        over_fn_arity,
        converts,
        lent_tags,
    };
    walk.block(body);
    walk.params
}

/// [deduce-default] Whether a parameter type is a **Copy scalar** by its
/// written name (`Int`, `Long`, …): such a value is duplicated for free on
/// both backends, so its deduction is nothing to decide — moving one is not a
/// move the caller can observe. Name-based (deduction runs without the symbol
/// table); an alias to a scalar is not caught, which only risks a spurious
/// move error on an alias and never unsound output.
fn is_copy_scalar_param(ty: &Type) -> bool {
    match ty {
        Type::Nullable { inner, .. } | Type::Spread { inner, .. } | Type::Marked { inner, .. } => is_copy_scalar_param(inner),
        _ => salvo_syntax::is_copy_scalar_type(ty),
    }
}

/// [deduce-default] Validates a fn's **contract** (defaults, written entries,
/// or a mix) against the facts the body produces: the contract may be stricter
/// than the body (drop qualifiers, move a parameter the body gives back) but
/// never looser. A kept parameter the body moves, or a kept qualifier the body
/// may remove, is an error. Unlike the old `validate_written`, this checks
/// every parameter — a default `keep` is checked exactly as a written `=> p`
/// is, so a clauseless fn that moves a parameter is caught (the remedy is to
/// write `=> !p`).
fn validate_contract(
    file: usize,
    decl: &FnDecl,
    contract: &[ParamDeduction],
    inferred: &[ParamDeduction],
    errors: &mut Vec<FileDiagnostic>,
) {
    // The written clause entry for a parameter, if any — used for the error
    // span and to read a `+Q` reapplied set. Absent for a defaulted parameter.
    let entry_for = |name: &str| -> Option<&Deduction> {
        decl.deductions.as_ref().and_then(|list| {
            list.iter().find(|d| {
                !matches!(d.kind, DeductionKind::Preserve(_))
                    && d.param_name().is_some_and(|n| n.name == name)
            })
        })
    };
    for ((w, i), p) in contract.iter().zip(inferred).zip(&decl.params) {
        // [deduce-default] A Copy scalar's fate is nothing to deduce — it is
        // duplicated for free — so a default-keep is never contradicted by the
        // body "moving" one.
        if is_copy_scalar_param(&p.ty) {
            continue;
        }
        let entry = entry_for(&w.param);
        // Where to point the diagnostic: a written entry's span, else the
        // parameter's own.
        let span = entry.map(|e| e.span).unwrap_or(p.name.span);
        if w.kept && !i.kept {
            let remedy = if entry.is_some() {
                messages::deduce_default_promised_back_moved(&w.param)
            } else {
                messages::deduce_default_kept_by_default_moved(&w.param)
            };
            errors.push(FileDiagnostic::error(file, span, remedy));
            continue;
        }
        let declared = declared_quals(&p.ty);
        let promised = w.effect.kept_quals(&declared);
        let survives = i.effect.kept_quals(&declared);
        // [deduce-reapply] A claim written `+Q` is **established by this
        // function**, so the body is not asked whether it survived.
        let reapplied_keys: Vec<String> = match entry.map(|e| &e.kind) {
            Some(DeductionKind::Exhaustive { reapplied, .. }) => reapplied.iter().map(qual_name).collect(),
            _ => Vec::new(),
        };
        let reapplied: Vec<&str> = reapplied_keys.iter().map(String::as_str).collect();
        for q in &promised {
            if !w.kept || survives.contains(q) || reapplied.contains(&q.as_str()) {
                continue;
            }
            // [deduce-gained] Two different mistakes, and the difference is
            // what the reader needs: a qualifier the parameter *has* that the
            // body may drop, versus one it never had and the body does not
            // establish either.
            let message = if declared.contains(q) {
                messages::deduce_gained_qualifier_removed(q, &w.param)
            } else {
                messages::deduce_gained_qualifier_not_established(q, &w.param)
            };
            errors.push(FileDiagnostic::error(file, span, message));
        }
    }
}

/// The body walker applying use-constraints to the parameter facts.
struct Walk<'a, 'p> {
    file: usize,
    /// [node-id] What the walk's keys are made with (`Walk::key`).
    decls: &'a crate::decl_id::DeclIndex,
    key_hint: std::cell::Cell<usize>,
    calls: &'a crate::check::KeyMap<crate::check::Call>,
    fn_decls: &'a HashMap<DeclId, &'p FnDecl>,
    states: &'a HashMap<DeclId, Vec<ParamDeduction>>,
    params: Vec<ParamDeduction>,
    /// The declaration being walked (for its fn-typed parameters'
    /// written contracts [fn-contract]).
    decl: &'p FnDecl,
    /// Provenance qualifier names [qual-subject]: never removed.
    provenance: &'a HashSet<String>,
    /// Effect declarations by name, for effect-member call contracts
    /// [call-resolve].
    effects: &'a HashMap<String, &'p EffectDecl>,
    /// Which effect instance each member call dispatches through (checker
    /// receivers in `effects_passed`), keyed by call span.
    effect_calls: &'a crate::check::KeyMap<crate::check::EffectsPassed>,
    /// Handler *state* field names when walking a handler member
    /// [effect-state-store]: assigning into one is a store (the handler
    /// takes ownership), not a binding. Empty for ordinary fns.
    state_names: &'a HashSet<String>,
    /// [qual-refn] Refinements visible where this body is written: a
    /// refined call re-establishes what the callee's own list had to drop.
    refinements: &'a crate::refine::Refinements,
    /// How many conditional or repeated blocks enclose the statement being
    /// walked (`if`/`when` branches, loop bodies, lambda
    /// bodies). A refinement's *addition* is honored only at depth 0
    /// [qual-refn-infer]: this walk is a meet over all uses rather than a
    /// flow analysis, so a call that may not run cannot establish a fact
    /// the signature then promises. Removals are unaffected — applying one
    /// unconditionally is the conservative direction.
    cond_depth: usize,
    /// [proj-field] Struct name → its `proj` field names. Storing into
    /// such a field *lends* the value rather than moving it.
    proj_fields: &'a HashMap<String, HashSet<String>>,
    /// Checker expression types by span, for a bare `{…}` literal whose
    /// struct is not written.
    expr_ty: &'a crate::check::KeyMap<Ty>,
    /// [call-over-cells] The `over` calls: the chain each expands to is
    /// what runs.
    over_plans: &'a crate::check::KeyMap<crate::check::OverPlan>,
    /// [over-fn-value] The arity each `f over P` was checked at: the lambda
    /// it stands for is what runs.
    over_fn_arity: &'a crate::check::KeyMap<u8>,
    /// [proj-mixed] The checker's conversions: a named value lent to a
    /// projection slot a callee stores is kept, not moved.
    converts: &'a crate::check::KeyMap<crate::check::Convert>,
    /// [union-root] The checker's `lent_tags`.
    lent_tags: &'a crate::check::KeyMap<()>,
}

/// The parameter an argument passes *itself* (spreads forward the value
/// whole). Shadowing is rejected by the checker, so a name match is the
/// parameter.
fn bare_ident(e: &Expr) -> Option<&str> {
    match e {
        Expr::Ident(id) => Some(&id.name),
        Expr::Spread { operand, .. } => bare_ident(operand),
        _ => None,
    }
}

/// The callee parameter an argument position binds to (trailing arguments
/// bind the variadic parameter) [fn-variadic].
fn param_for_arg(params: &[Param], i: usize) -> Option<usize> {
    if i < params.len() {
        return Some(i);
    }
    match params.last() {
        Some(p) if p.variadic => Some(params.len() - 1),
        _ => None,
    }
}

impl<'p> Walk<'_, 'p> {
    /// [node-id] The key the checker recorded the node `span` holds under.
    fn key(&self, span: Span) -> Key {
        self.decls.key(self.file, span, &self.key_hint)
    }

    fn mark_moved(&mut self, name: &str) {
        if let Some(p) = self.params.iter_mut().find(|p| p.param == name) {
            p.kept = false;
            p.effect = QualEffect::Exhaustive(Vec::new());
        }
    }

    /// A use that drops specific qualifiers: the parameter's effect keeps
    /// its polarity and grows the removal set [deduce-syntax].
    fn remove_quals(&mut self, name: &str, removed: &[String]) {
        // [qual-subject] Provenance survives; only state claims drop.
        let removed: Vec<String> = removed
            .iter()
            .filter(|q| !self.provenance.contains(*q))
            .cloned()
            .collect();
        let removed = removed.as_slice();
        if let Some(p) = self.params.iter_mut().find(|p| p.param == name) {
            p.effect = match &p.effect {
                QualEffect::KeepAll => QualEffect::Remove(removed.to_vec()),
                QualEffect::Remove(have) => {
                    let mut have = have.clone();
                    for q in removed {
                        if !have.contains(q) {
                            have.push(q.clone());
                        }
                    }
                    QualEffect::Remove(have)
                }
                QualEffect::Exhaustive(keep) => QualEffect::Exhaustive(
                    keep.iter().filter(|q| !removed.contains(q)).cloned().collect(),
                ),
            };
        }
    }

    /// A use that leaves *only* `allowed` known (the callee's list is
    /// exhaustive): exhaustiveness is contagious through the call graph —
    /// a fn that hands its parameter to an exhaustive callee can no longer
    /// promise qualifiers of its own caller either [deduce-syntax].
    fn restrict_to(&mut self, name: &str, allowed: &[String]) {
        // [qual-subject] An exhaustive callee still cannot invalidate a
        // provenance claim, so the parameter's own provenance qualifiers
        // stay in the allowed set.
        let mut allowed = allowed.to_vec();
        for q in self
            .decl
            .params
            .iter()
            .find(|p| p.name.name == name)
            .map(|p| declared_quals(&p.ty))
            .unwrap_or_default()
        {
            if self.provenance.contains(&q) && !allowed.contains(&q) {
                allowed.push(q);
            }
        }
        let allowed = allowed.as_slice();
        if let Some(p) = self.params.iter_mut().find(|p| p.param == name) {
            let keep: Vec<String> = match &p.effect {
                QualEffect::KeepAll => allowed.to_vec(),
                QualEffect::Exhaustive(keep) => keep
                    .iter()
                    .filter(|q| allowed.contains(q))
                    .cloned()
                    .collect(),
                QualEffect::Remove(dropped) => allowed
                    .iter()
                    .filter(|q| !dropped.contains(q))
                    .cloned()
                    .collect(),
            };
            p.effect = QualEffect::Exhaustive(keep);
        }
    }

    fn block(&mut self, block: &Block) {
        for stmt in &block.stmts {
            self.stmt(stmt);
        }
    }

    /// A block that may not run, or may run more than once: additions from
    /// refinements inside it do not reach the inferred contract
    /// [qual-refn-infer].
    fn cond_block(&mut self, block: &Block) {
        self.cond_depth += 1;
        self.block(block);
        self.cond_depth -= 1;
    }

    fn cond_expr(&mut self, e: &Expr) {
        self.cond_depth += 1;
        self.expr(e);
        self.cond_depth -= 1;
    }

    /// A use that *establishes* qualifiers [qual-refn]: a refined call puts
    /// back what the callee's own exhaustive list had to drop.
    ///
    /// Restricted to qualifiers the parameter itself declares. An inferred
    /// list still only ever preserves or drops what the signature names —
    /// promising a caller a qualifier the parameter never declared is
    /// `+Q` in a *function's* own deduction list, which is D2 and
    /// deliberately not in the language. So a refinement can cancel a
    /// removal, never invent a claim.
    /// The qualifiers a parameter carries at this point in the walk: its
    /// declared set as the uses seen so far have changed it [deduce-infer]
    /// [deduce-gained].
    fn current_quals(&self, name: &str) -> Vec<String> {
        let declared = self
            .decl
            .params
            .iter()
            .find(|p| p.name.name == name)
            .map(|p| declared_quals(&p.ty))
            .unwrap_or_default();
        self.params
            .iter()
            .find(|p| p.param == name)
            .map(|p| p.effect.kept_quals(&declared))
            .unwrap_or(declared)
    }

    /// [qual-refn-narrow] `add_quals` for a claim a call **keeps** rather than
    /// establishes: legal inside a branch, because the claim was there before
    /// the call either way.
    fn keep_quals(&mut self, name: &str, added: &[String]) {
        let saved = std::mem::replace(&mut self.cond_depth, 0);
        self.add_quals(name, added);
        self.cond_depth = saved;
    }

    /// A use that puts a qualifier back [qual-refn]. Ignored inside a
    /// conditional: a call that may not have happened cannot have established
    /// anything.
    fn add_quals(&mut self, name: &str, added: &[String]) {
        if self.cond_depth > 0 {
            return;
        }
        // [deduce-gained] A qualifier the parameter does not declare is
        // recorded too: everything reaching here came from a **refinement**
        // written by the claim's owner [qual-refn], so the body really does
        // leave the value with it — `add(list, x)` makes a plain `Mut List<T>`
        // non-empty. Until 2026-09-23 the gain was filtered away, so a function
        // could not report a claim its body established unless its own
        // parameter already carried it (found by the user on `std.heap`'s
        // `push`).
        let added: Vec<String> = added.to_vec();
        if added.is_empty() {
            return;
        }
        if let Some(p) = self.params.iter_mut().find(|p| p.param == name) {
            p.effect = match &p.effect {
                // Nothing was dropped, so there is nothing to put back.
                QualEffect::KeepAll => QualEffect::KeepAll,
                QualEffect::Remove(dropped) => QualEffect::Remove(
                    dropped.iter().filter(|q| !added.contains(q)).cloned().collect(),
                ),
                QualEffect::Exhaustive(keep) => {
                    let mut keep = keep.clone();
                    for q in &added {
                        if !keep.contains(q) {
                            keep.push(q.clone());
                        }
                    }
                    QualEffect::Exhaustive(keep)
                }
            };
        }
    }

    fn stmt(&mut self, stmt: &Stmt) {
        match stmt {
            // Binding a bare parameter (or a projection of one) to a
            // variable *links* the two — shared fate [fate-link] — it
            // does not move the parameter. Sound because a derived
            // variable is read-only [fate-derived-readonly]: every way
            // its value could escape the function is a checker error
            // until `copy` makes it independent.
            Stmt::Let { value, .. } => {
                // [union-convert] A local bound to a rebuild holds the rebuilt value, not the name.
                if bare_ident(value).is_none() || self.rebuilds_at(value.span()) {
                    self.expr(value);
                }
            }
            Stmt::Assign { target, value, .. } => {
                self.expr(target);
                // [effect-state-store] Assigning into a handler state field
                // stores the value for the handler's lifetime: that is a
                // move, where an ordinary local would only link
                // [fate-link].
                // [assign-tuple] Any place of a tuple of them.
                let into_state = salvo_syntax::ast::assign_leaves(target)
                    .into_iter()
                    .any(|(_, leaf)| bare_ident(leaf).is_some_and(|name| self.state_names.contains(name)));
                // [assign-tuple] A written-out right side of a tuple of
                // places: each element as a tuple's, but a borrowing place's
                // is lent (the checker typed each place where it is written).
                let borrows = |leaf: &Expr| self.expr_ty.get(&self.key(leaf.span())).is_some_and(crate::check::holds_top_borrow);
                if let (Expr::Tuple { .. }, Expr::Tuple { .. }) = (target, value) {
                    let leaves = salvo_syntax::ast::assign_leaves(target);
                    let lent: Vec<Span> = leaves
                        .iter()
                        .filter(|(path, leaf)| !path.is_empty() && borrows(leaf))
                        .filter_map(|(path, _)| salvo_syntax::ast::tuple_elem(value, path).map(Expr::span))
                        .collect();
                    self.tuple_value(value, &lent);
                } else if into_state {
                    self.moving_expr(value);
                } else if bare_ident(value).is_none() || self.rebuilds_at(value.span()) {
                    self.expr(value);
                }
            }
            Stmt::Use { handler, .. } => {
                // Handler constructor arguments are stored in the handler.
                if let Expr::Call { args, .. } = handler {
                    for a in args {
                        self.moving_expr(a);
                    }
                } else {
                    self.expr(handler);
                }
            }
            Stmt::Expr(e) => self.expr(e),
            // calls contribute to the enclosing fn's inferred contract
            // exactly as if written there. Where they run relative to the
            // rest is not modelled here, so a refinement's addition inside
            // one does not reach the contract [qual-refn-infer].
            _ => {}
        }
    }

    /// Whether `e`, returned, is a projection the signature declares: its
    /// provenance root is a `from` source of a wholesale `proj` in the
    /// return type [proj-readonly-return].
    fn returns_projection_of(&self, e: &Expr) -> bool {
        let Some(rt) = &self.decl.return_type else { return false };
        // [proj-root-slot] A slot's roots are the parameters writing it: a
        // parameter `a: T in ?r` returned as `-> T in ?r` answers its
        // place (`pick`), as `a: T in c` returned as `-> T in c` does.
        let sources: Vec<String> = salvo_syntax::roots::root_params(self.decl, &proj_sources_of(rt));
        if sources.is_empty() {
            return false;
        }
        fn root(e: &Expr) -> Option<&str> {
            match e {
                Expr::Ident(id) => Some(&id.name),
                Expr::Field { base, .. } | Expr::TupleIndex { base, .. } | Expr::Index { base, .. } => {
                    root(base)
                }
                e if e.presence_unwrapped().is_some() => root(e.presence_unwrapped().unwrap()),
                // A constructor around the borrow (`good(e)`): its argument.
                Expr::Call { args, .. } if args.len() == 1 => root(&args[0]),
                _ => None,
            }
        }
        root(e).is_some_and(|r| sources.iter().any(|s| s == r))
    }

    /// [assign-tuple] A tuple assignment's written-out right side: its
    /// elements move into the tuple, but those in `lent`, which a borrowing
    /// place takes.
    fn tuple_value(&mut self, value: &Expr, lent: &[Span]) {
        match value {
            Expr::Tuple { elems, .. } => {
                for el in elems {
                    if lent.contains(&el.span()) {
                        self.expr(el);
                    } else if let Expr::Tuple { .. } = el {
                        self.tuple_value(el, lent);
                    } else {
                        self.moving_expr(el);
                    }
                }
            }
            other => self.expr(other),
        }
    }

    /// [union-convert] Whether the checker recorded a rebuild of a union as another across
    /// two ceilings at `span`: a value rebuilt is consumed.
    fn rebuilds_at(&self, span: Span) -> bool {
        self.converts.get(&self.key(span)).is_some_and(|c| c.steps.iter().any(|s| matches!(s, crate::check::ConvertStep::Rewrap { from, to, .. } if crate::union_convert::rebuilds(from, to) && !crate::union_convert::payloads_free(from))))
    }

    /// An expression whose value flows somewhere the caller keeps:
    /// passing a bare parameter here moves it.
    fn moving_expr(&mut self, e: &Expr) {
        match bare_ident(e) {
            Some(name) => {
                let name = name.to_string();
                self.mark_moved(&name);
            }
            None => self.expr(e),
        }
    }

    fn expr(&mut self, e: &Expr) {
        // [union-convert] A value rebuilt as another named union is consumed wherever the
        // rebuild is made (a return, a `let`, a field, an argument).
        if self.rebuilds_at(e.span()) {
            if let Some(name) = bare_ident(e) {
                let name = name.to_string();
                self.mark_moved(&name);
                return;
            }
            // A join is rebuilt from whichever of its values runs: each is consumed.
            if let Some(tails) = crate::check::join_tails(e) {
                for t in tails {
                    if let Some(name) = bare_ident(t) {
                        let name = name.to_string();
                        self.mark_moved(&name);
                    }
                }
            }
        }
        if let Expr::Over { span, .. } = e {
            if let Some(when) = self.over_plans.get(&self.key(*span)).and_then(|p| p.when_of(e)) {
                return self.expr(&when);
            }
        }
        if let Expr::OverFn { span, .. } = e {
            if let Some(lambda) = self.over_fn_arity.get(&self.key(*span)).and_then(|n| salvo_syntax::desugar::over_fn_lambda(e, *n as usize)) {
                return self.expr(&lambda);
            }
        }
        match e {
            Expr::Assert { cond, message, .. } => {
                self.expr(cond);
                if let Some(m) = message {
                    self.expr(m);
                }
            }
            Expr::Unreachable { message, .. } | Expr::Todo { message, .. } => {
                if let Some(m) = message {
                    self.expr(m);
                }
            }
            Expr::WhyNot { test, .. } => self.expr(test),
            // [type-query] [type-assert] Flow-neutral: the place is not used.
            Expr::TypeQuery { .. } | Expr::TypeAssert { .. } | Expr::ProjQuery { .. } | Expr::ProjAssert { .. } => {}
            // [op-elvis] The picked value leaves through the expression, so the
            // subject is used the way a returned value is; the right side is
            // an ordinary expression.
            Expr::Elvis { subject, rhs, .. } => {
                self.expr(subject);
                self.expr(rhs);
            }
            Expr::Pipe { lhs, rhs, .. } | Expr::SafePipe { lhs, rhs, .. } => {
                self.expr(lhs);
                self.expr(rhs);
            }
            Expr::Placeholder { .. } => {}
            // [op-safe-nav] The receiver is read (navigated), and any call
            // arguments are evaluated; mirror a dot read/call's effects.
            Expr::SafeNav { base, access, .. } => {
                self.expr(base);
                if let SafeAccess::Call { args, named, .. } = access {
                    for a in args {
                        self.expr(a);
                    }
                    for n in named {
                        self.expr(&n.value);
                    }
                }
            }
            Expr::Call {
                callee, args, span, ..
            } => self.call(callee, args, *span),
            // [fn-overload-at] A scope-selected callee only appears inside a
            // `Call` (or as a fn value, which moves nothing); the receiver of
            // its dot form is an ordinary read.
            Expr::Scoped { base, .. } | Expr::EffectScoped { base, .. } => {
                if let Some(base) = base {
                    self.expr(base);
                }
            }
            // Struct/array/tuple construction stores the value.
            Expr::StructLit { ty, fields, span } => {
                // [proj-field] A `proj` field lends: the value is read,
                // not stored, so its parameter stays kept.
                // [type-identity] The literal's checked type names the
                // struct by key; the written name is only a fallback.
                let struct_name: Option<String> = self
                    .expr_ty
                    .get(&self.key(*span))
                    .and_then(|t| match t.strip_quals() {
                        Ty::Named { name, .. } => Some(name.clone()),
                        Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => None,
                        _ => None,
                    })
                    .or_else(|| match ty {
                        Some(Type::Named { base, .. }) => Some(base.name.name.clone()),
                        _ => None,
                    });
                let lent = struct_name
                    .as_deref()
                    .and_then(|n| self.proj_fields.get(n));
                for f in fields {
                    match &f.kind {
                        StructLitFieldKind::Named { name, value }
                            if lent.is_some_and(|set| set.contains(&name.name)) =>
                        {
                            self.expr(value)
                        }
                        StructLitFieldKind::Named { value, .. } => self.moving_expr(value),
                        StructLitFieldKind::Spread(v) => self.moving_expr(v),
                        // [comptime-inline] Gone before this runs.
                        StructLitFieldKind::InlineFor { .. } => {}
                    }
                }
            }
            Expr::Tuple { elems, .. } => {
                for el in elems {
                    self.moving_expr(el);
                }
            }
            Expr::Str { parts, .. } => {
                for p in parts {
                    if let StrExprPart::Interp(i) = p {
                        self.expr(i);
                    }
                }
            }
            Expr::Field { base, .. } | Expr::TupleIndex { base, .. } => self.expr(base),
            Expr::Index { base, index, .. } => {
                self.expr(base);
                self.expr(index);
            }
            Expr::Unary { operand, .. }
            | Expr::IncDec { operand, .. }
            | Expr::Spread { operand, .. } => self.expr(operand),
            Expr::Binary { lhs, rhs, .. } => {
                self.expr(lhs);
                self.expr(rhs);
            }
            Expr::Is { subject, .. } => self.expr(subject),
            Expr::If {
                branches,
                else_block,
                ..
            } => {
                for (c, b) in branches {
                    self.expr(c);
                    self.cond_block(b);
                }
                if let Some(b) = else_block {
                    self.cond_block(b);
                }
            }
            Expr::When {
                subject, branches, ..
            } => {
                self.expr(subject);
                for b in branches {
                    self.cond_block(&b.body);
                }
            }
            // [when-condition]
            Expr::WhenCond {
                branches,
                else_block,
                ..
            } => {
                for (c, b) in branches {
                    self.expr(c);
                    self.cond_block(b);
                }
                self.cond_block(else_block);
            }
            // [call-over] A refused call has no plan, and nothing to deduce.
            Expr::Over { .. } | Expr::OverFn { .. } => {}
            // [loop-do] The body may run more than once, and the condition
            // not at all (the body may leave the loop).
            Expr::DoWhile { body, cond, .. } => {
                self.cond_block(body);
                self.cond_expr(cond);
            }
            Expr::While {
                cond,
                body,
                else_block,
                ..
            } => {
                self.expr(cond);
                self.cond_block(body);
                if let Some(b) = else_block {
                    self.cond_block(b);
                }
            }
            Expr::For {
                iterable,
                body,
                else_block,
                ..
            } => {
                self.expr(iterable);
                self.cond_block(body);
                if let Some(b) = else_block {
                    self.cond_block(b);
                }
            }
            // Uses inside a lambda body count like any other use (the
            // lambda may run any number of times).
            Expr::Lambda { body, .. } => match body {
                LambdaBody::Expr(e) => self.cond_expr(e),
                LambdaBody::Block(b) => self.cond_block(b),
                LambdaBody::Terminal => {}
            },
            // [qual-retype] A re-typing reads its subject. [union-convert] A rebuild
            // across two ceilings consumes it.
            Expr::Retype { subject, span, .. } => {
                if self.rebuilds_at(*span) || self.rebuilds_at(subject.span()) {
                    self.moving_expr(subject)
                } else {
                    self.expr(subject)
                }
            }
            // [union-tag-apply] The payload is stored in the tagged value,
            // as a call argument is moved into the call.
            // [union-root] Unless the tag holds it borrowed (`View s`).
            Expr::Tag { payload, .. } if self.lent_tags.contains_key(&self.key(payload.span())) => self.expr(payload),
            Expr::Tag { payload, .. } => self.moving_expr(payload),
            // [throw-try] The delimiter's body is ordinary code: the calls in it
            // contribute to the enclosing fn's inferred contract. A throw
            // can leave it early, so an addition inside one does not reach
            // the contract [qual-refn-infer].
            Expr::Try { body, .. } => self.cond_block(body),
            // [expr-block] A block always runs, whole: its statements are the
            // enclosing code's.
            Expr::Block { body, .. } => self.block(body),
            // [expr-escape] Returning or breaking with a value **moves** it
            // (2026-09-21: the same rule, now reached as an expression).
            Expr::Return { value: Some(v), .. } => {
                // [proj-readonly-return] A fn returning `T in (p | …)` hands
                // its result out *borrowed*: returning a source (or a
                // projection of one) keeps it. Everything else returned is
                // moved.
                if self.returns_projection_of(v) {
                    self.expr(v);
                } else {
                    self.moving_expr(v);
                }
            }
            Expr::Break { value: Some(v), .. } => self.moving_expr(v),
            Expr::Return { value: None, .. } | Expr::Break { value: None, .. }
            | Expr::Continue { .. } => {}
            // [actor-spawn-expr] A spawn's arguments cross the seam, so a
            // value passed to a child is *consumed* — walked as ordinary
            // reads here (the send-as-move accounting arrives with the
            // checker slice, which is what types these forms at all).
            Expr::Spawn {
                handler,
                with_items,
                pool,
                ..
            } => {
                self.expr(handler);
                for handler in with_items {
                    self.expr(handler);
                }
                if let Some(pool) = pool {
                    self.expr(pool);
                }
            }
            Expr::Use { handler, with_items, .. } => {
                self.expr(handler);
                for handler in with_items {
                    self.expr(handler);
                }
            }
            Expr::Project { base, .. } => self.expr(base),
            Expr::Merge { items, .. } => {
                for i in items {
                    self.expr(i);
                }
            }
            // [actor-self-send] A leaf: nothing to walk into.
            Expr::SelfScoped { .. } | Expr::SelfAddr { .. } => {}
            // [actor-replyto] The captures are reads.
            Expr::ReplyTo { captures, .. } => {
                for capture in captures {
                    self.expr(capture);
                }
            }
            // [actor-waitfor] Its block runs once, like a `try` body.
            Expr::WaitFor { body, .. } => self.cond_block(body),
            // Leaves: nothing to walk into. Listed rather than defaulted so
            // a new expression form cannot hide a consuming call from the
            // inference [deduce-syntax].
            Expr::Ident(_)
            | Expr::Int { .. }
            | Expr::Float { .. }
            | Expr::Bool { .. }
            | Expr::Char { .. }
            | Expr::QualifiedLiteral { .. }
            | Expr::FieldDefault { .. } | Expr::Error { .. } => {}
            // [syntax-lowered] Lowered before resolution.
            Expr::Sugar(_) => {}
        }
    }

    /// A call site: bare-parameter arguments take the callee's deduction —
    /// moved when the callee moves them, otherwise stripped of exactly the
    /// callee's removal set (declared − kept) [deduce-syntax]. Effect
    /// members resolve through their declared list [call-resolve]; a call
    /// through a fn-typed parameter uses its written contract
    /// [fn-contract]; anything still unresolved borrows and preserves
    /// everything.
    fn call(&mut self, callee: &Expr, args: &[Expr], span: Span) {
        // A uniform call: the receiver is argument 0 [fn-uniform]. A member
        // call [fn-member-call] reads the same way here: its receiver is read.
        let mut arg_exprs: Vec<&Expr> = Vec::new();
        match callee {
            Expr::Field { base, .. } => arg_exprs.push(base),
            Expr::Ident(_) => {}
            other => self.expr(other),
        }
        arg_exprs.extend(args.iter());

        let resolved = self
            .calls
            .get(&self.key(span))
            .and_then(crate::check::Call::decl)
            .and_then(|key| Some((key, self.fn_decls.get(&key)?, self.states.get(&key)?)));
        let Some((callee_key, callee_decl, callee_state)) = resolved else {
            // [call-resolve] An effect-member call: not keyed by its `DeclId`, but the
            // member's declared list is the contract the call site already
            // enforces, so apply it here too.
            if let Some((member, facts)) = self.effect_member_contract(callee, span) {
                self.apply_callee(&member.params, &facts, arg_exprs, None);
                return;
            }
            // [fn-contract] A call through a fn-typed *parameter* of the
            // walking fn applies that parameter's written fn-type
            // contract: consumed positions move bare-parameter
            // arguments. Default (no written list): keeps everything.
            if let Expr::Ident(callee_id) = callee {
                let fn_param_ty = self
                    .decl
                    .params
                    .iter()
                    .find(|p| p.name.name == callee_id.name)
                    .map(|p| &p.ty);
                if let Some(Type::Fn {
                    param_names,
                    deductions: Some(list),
                    ..
                }) = fn_param_ty
                {
                    for (i, a) in arg_exprs.into_iter().enumerate() {
                        let Some(name) = bare_ident(a) else {
                            self.expr(a);
                            continue;
                        };
                        // [deduce-syntax] A fn type's unmentioned parameter is
                        // kept (the default); only `!x` / `x: Never` moves.
                        let kept = param_names
                            .get(i)
                            .and_then(|n| n.as_ref())
                            .map(|n| {
                                !list.iter().any(|d| {
                                    d.param_name().is_some_and(|q| q.name == n.name)
                                        && matches!(d.kind, DeductionKind::Moved | DeductionKind::Deferred)
                                })
                            })
                            .unwrap_or(true);
                        if !kept {
                            let name = name.to_string();
                            self.mark_moved(&name);
                        }
                    }
                    return;
                }
            }
            for a in arg_exprs {
                self.expr(a);
            }
            return;
        };
        self.apply_callee(&callee_decl.params, callee_state, arg_exprs, Some(callee_key));
    }

    /// Applies a resolved callee's per-parameter facts to the arguments:
    /// a moved parameter moves a bare-identifier argument, a kept one
    /// applies its qualifier effect [deduce-infer]. `callee` is the
    /// resolved overload when there is one, which is what refinements key
    /// on [qual-refn] — effect members and fn-value calls pass `None`
    /// (a member is not keyed by its `DeclId`, and refining one is deferred).
    fn apply_callee(
        &mut self,
        params: &[Param],
        state: &[ParamDeduction],
        arg_exprs: Vec<&Expr>,
        callee: Option<DeclId>,
    ) {
        for (i, a) in arg_exprs.into_iter().enumerate() {
            let Some(name) = bare_ident(a) else {
                self.expr(a);
                continue;
            };
            let name = name.to_string();
            let Some(pidx) = param_for_arg(params, i) else {
                continue;
            };
            let Some(ded) = state.get(pidx) else { continue };
            let lent = self.converts.get(&self.key(a.span())).is_some_and(|c| c.steps.iter().any(|s| matches!(s, crate::check::ConvertStep::Held { lent: true, .. })));
            if !ded.kept && !lent {
                self.mark_moved(&name);
                continue;
            }
            // [qual-refn-narrow] What the value carries *here*, before this
            // call's own effect is applied: a conditional refinement is about
            // the claim the argument arrives with, and that is the declared set
            // as this walk has changed it so far — `add` earlier in the body
            // may have established something the parameter never declared
            // [deduce-gained].
            let had = self.current_quals(&name);
            match ded.effect.clone() {
                QualEffect::KeepAll => {}
                QualEffect::Remove(dropped) => self.remove_quals(&name, &dropped),
                QualEffect::Exhaustive(keep) => self.restrict_to(&name, &keep),
            }
            // [qual-refn] The refinements in scope here have the last word,
            // exactly as at the call site: `add`'s exhaustive list drops
            // `NonEmpty`, and `NonEmpty`'s own refinement puts it back — so
            // a fn whose parameter declares it can promise it onward.
            let Some(callee) = callee else { continue };
            // [qual-refn-narrow] A refinement that wrote a *narrower* parameter
            // applies only where the claim is already there. Here "already
            // there" means the enclosing fn's parameter declares it: that is
            // what this pass reasons about, and what the promise being checked
            // is made of.
            let groups: Vec<(Vec<String>, Vec<String>, bool)> = self
                .refinements
                .for_param_all(self.file, callee, &params[pidx].name.name)
                .into_iter()
                .filter(|g| g.requires.iter().all(|q| had.contains(q)))
                .map(|g| (g.add.clone(), g.remove.clone(), !g.requires.is_empty()))
                .collect();
            for (add, remove, keeps) in groups {
                if !remove.is_empty() {
                    self.remove_quals(&name, &remove);
                }
                if add.is_empty() {
                    continue;
                }
                if keeps {
                    // The claim is **kept**, not established: whether the call
                    // happened or not, what the caller had it still has — so
                    // this one survives a conditional, where an establishing
                    // refinement must not (a call that may not have run cannot
                    // have made a list non-empty).
                    self.keep_quals(&name, &add);
                } else {
                    self.add_quals(&name, &add);
                }
            }
        }
    }

    /// The effect member a call dispatches to, with its declared deduction
    /// facts [call-resolve]. `None` when the call is not an effect-member
    /// call, when the checker recorded no instance for it, or when the
    /// member declares no list (then the old lenient borrow stands).
    fn effect_member_contract(
        &self,
        callee: &Expr,
        span: Span,
    ) -> Option<(&'p FnDecl, Vec<ParamDeduction>)> {
        let name = match callee {
            Expr::Ident(id) => id.name.as_str(),
            Expr::Field { field, .. } => field.name.as_str(),
            _ => return None,
        };
        let instance = self.effect_calls.get(&self.key(span))?.receiver()?;
        let Ty::Named { name: effect, .. } = instance.ty.strip_quals() else {
            return None;
        };
        let decl = self.effects.get(effect.as_str())?;
        let member = decl.fns.iter().find(|f| f.name.name == name)?;
        let list = member.deductions.as_ref()?;
        let facts = from_written(member, list, &HashSet::new(), |_, _| {});
        Some((member, facts))
    }
}

/// [proj-field] Whether a written type carries a `proj` qualifier
/// anywhere.
/// [proj-anywhere] The `from` sources of every wholesale `proj` in a type.
fn proj_sources_of(ty: &Type) -> Vec<salvo_syntax::ast::Ident> {
    fn in_ref(r: &salvo_syntax::ast::TypeRef, out: &mut Vec<salvo_syntax::ast::Ident>) {
        if crate::types::is_proj_name(&r.name.name) {
            out.extend(r.from.iter().cloned());
        }
        for a in &r.args {
            walk(a, out);
        }
    }
    fn walk(ty: &Type, out: &mut Vec<salvo_syntax::ast::Ident>) {
        match ty {
            Type::Literal { .. } | Type::QualifiedLiteral { .. } | Type::StructArm { .. } => {}
            Type::Named { qualifiers, base } => {
                for q in qualifiers {
                    in_ref(q, out);
                }
                in_ref(base, out);
            }
            Type::QualifiedGroup { qualifiers, base, .. } => {
                for q in qualifiers {
                    in_ref(q, out);
                }
                walk(base, out);
            }
            Type::Union { arms, .. } | Type::Tuple { elems: arms, .. } => {
                for a in arms {
                    walk(a, out);
                }
            }
            Type::Array { elem, .. } | Type::Nullable { inner: elem, .. } | Type::Spread { inner: elem, .. } | Type::Marked { inner: elem, .. } => walk(elem, out),
            Type::Fn { .. } => {}
        }
    }
    let mut out = Vec::new();
    walk(ty, &mut out);
    out
}

/// [union-root] Whether a written type names a union generic over a root,
/// with the root written (`Text(r)`): its arms project, as a written `in` does.
fn names_rooted_union(ty: &Type, aliases: &HashMap<&str, &salvo_syntax::ast::TypeDecl>) -> bool {
    struct Find<'a, 'b>(&'a HashMap<&'b str, &'b salvo_syntax::ast::TypeDecl>, bool);
    impl salvo_syntax::visit::Visitor for Find<'_, '_> {
        fn visit_type_ref(&mut self, r: &salvo_syntax::ast::TypeRef) {
            // [union-subset-spelling] `Text(xs).Plain` names the union `Text`.
            let union = if r.union_head { r.name.name.rsplit_once('.').map_or(r.name.name.as_str(), |(u, _)| u) } else { r.name.name.as_str() };
            if !r.value_args.is_empty() && self.0.values().any(|t| t.name.name == union && t.fn_slots.iter().any(|s| matches!(s, salvo_syntax::ast::SlotDecl::Root(_)))) {
                self.1 = true;
            }
        }
    }
    let mut f = Find(aliases, false);
    salvo_syntax::visit::walk_type(&mut f, ty);
    f.1
}

fn type_has_proj(ty: &Type) -> bool {
    fn in_ref(r: &salvo_syntax::ast::TypeRef) -> bool {
        crate::types::is_proj_name(&r.name.name) || r.args.iter().any(type_has_proj)
    }
    match ty {
        Type::Named { qualifiers, base } => qualifiers.iter().any(in_ref) || in_ref(base),
        Type::QualifiedGroup {
            qualifiers, base, ..
        } => qualifiers.iter().any(in_ref) || type_has_proj(base),
        Type::Nullable { inner, .. } | Type::Array { elem: inner, .. } | Type::Spread { inner, .. } | Type::Marked { inner, .. } => type_has_proj(inner),
        Type::Union { arms, .. } | Type::Tuple { elems: arms, .. } => arms.iter().any(type_has_proj),
        _ => false,
    }
}
