//! The pre-resolution expansions.
//!
//! Per file ([`expand_file`]): the namespace flattening, the sugar lowering
//! [syntax-lowered], the struct-body hoist, the `iter fn`
//! expansion [iter-fn] and the `test` expansion [test-decl], which needs to
//! know whether a file is a test annex [test-file]. Per program
//! ([`expand_program`]): comptime stamping. Effect aliases and
//! prerequisites are resolved, not expanded (the pipeline record R6), and routes are
//! derived in the IR (R7). Every driver needs both, so [`expand`] is the one call
//! that does both, and a driver caching parses calls the halves.

use std::sync::Arc;

use salvo_syntax::ast::{Item, Module};
use salvo_syntax::messages;

use crate::diag::FileDiagnostic;
use crate::source::{ModulePath, SourceFile};

/// [test-run] One test the source set declares.
#[derive(Clone, Debug, PartialEq)]
pub struct TestCase {
    /// Index into the source set's files: the annex declaring it.
    pub file: usize,
    /// The module **under test** — the annex's module without its trailing
    /// `test` segment, which is what the report calls the test and what a
    /// program would `import` [test-report].
    pub tested: ModulePath,
    /// The name as written in the `test "…"` declaration.
    pub name: String,
    /// The synthesized fn the harness calls [test-run].
    pub fn_name: String,
    /// [test-kind] The runtime the test's kind runs it on (`"threaded"` or
    /// `"virtual"`), which groups the programs the runner writes; known once
    /// comptime has expanded the test.
    pub runtime: String,
}

impl TestCase {
    /// [test-report] The test's full identity: `heap :: pushes come back in
    /// order`. What the report prints, what `--list` lists, and what a
    /// filter matches against.
    pub fn id(&self) -> String {
        format!("{} :: {}", self.tested, self.name)
    }
}

/// What [`expand`] found.
#[derive(Default)]
pub struct Expansion {
    /// Every test, in file then declaration order.
    pub tests: Vec<TestCase>,
    pub diagnostics: Vec<FileDiagnostic>,
    /// [comptime-fields] Hover text for the comptime names inside `comptime
    /// fn` bodies, which the checker never sees.
    pub comptime_hovers: Vec<crate::comptime::CompHover>,
    /// [lsp-completion] The arms each comptime `[when …]` has yet to cover.
    pub comptime_when_arms: Vec<crate::comptime::CompWhenArms>,
    /// [comptime-instantiate] [decl-id] The interfaces the stamping read,
    /// for the program's resolution (`Program::interfaces`).
    pub interfaces: Option<Arc<crate::resolve::Interfaces>>,
}

/// [test-run] A test as one file's expansion finds it: a [`TestCase`]
/// before the file has a place in a source set.
#[derive(Clone, Debug, PartialEq)]
pub struct FileTest {
    pub tested: ModulePath,
    pub name: String,
    pub fn_name: String,
}

/// [body-member] The test-only switch that turns the refusal of body
/// members on (`SALVO_REFUSE_BODY_MEMBERS` set): read by `expand_file`, so a
/// test run or a `salvo analyze` that sets it proves no member is left; off in
/// every other run until the old spelling goes.
pub fn refuse_body_members() -> bool {
    std::env::var_os("SALVO_REFUSE_BODY_MEMBERS").is_some()
}

/// The expansions one file needs and nothing else (the pipeline record step 6): the
/// namespaces flattened [mod-namespace], the sugar the parser kept as
/// written [syntax-lowered], the struct-body hoist [fn-attached], every `iter fn` [iter-fn], and the `test`
/// blocks [test-decl] — expanded in a test annex, refused and dropped in a
/// production file [test-file]. A function of the file's text, its module path
/// and whether it is an annex, so a driver may cache its result with the parse.
pub fn expand_file(file: &SourceFile, module: &mut Module) -> (Vec<FileTest>, Vec<salvo_syntax::Diagnostic>) {
    // [syntax-lowered] The tree as written, lowered: namespaces flattened
    // [mod-namespace], sugar, `iter fn`s [iter-fn] and `?:` [when-lowered].
    // Ahead of the test blocks' listing (or dropping) and the message arms,
    // which neither read nor write an expression.
    // [body-member] Read as parsed, before the lowering moves the members
    // out of their bodies; off outside the tests until the old spelling goes.
    let mut diags = if refuse_body_members() { salvo_syntax::desugar::body_member_refusals(module) } else { Vec::new() };
    diags.extend(salvo_syntax::desugar::lower_module(module));
    // [proj-root] Which projections are positions, read off the declared
    // types once the `iter fn`s have written theirs.
    diags.extend(salvo_syntax::positions::lower(module, &file.module.0.join(".")));
    let mut found = Vec::new();
    if file.is_test {
        let mangled = file.module.0.join("_");
        let (tests, test_diags) = salvo_syntax::desugar::list_tests(module, &mangled);
        diags.extend(test_diags);
        let mut tested = file.module.0.clone();
        tested.pop();
        let tested = ModulePath(tested);
        found.extend(tests.into_iter().map(|t| FileTest {
            tested: tested.clone(),
            name: t.name,
            fn_name: t.fn_name,
        }));
    } else {
        // [test-file] A `test` block in a production file: refused here,
        // and dropped, so no driver has to decide what to do with one and
        // nothing downstream ever sees the form outside an annex. The
        // diagnostic names the file that would hold it, which is the fix.
        let annex = file
            .name
            .strip_suffix(".sv")
            .map(|stem| format!("{stem}.test.sv"))
            .unwrap_or_else(|| format!("{}.test.sv", file.module));
        let mut kept = Vec::with_capacity(module.items.len());
        for item in std::mem::take(&mut module.items) {
            match item {
                Item::Test(t) => diags.push(salvo_syntax::Diagnostic::error(
                    messages::test_file_test_in_production(&annex),
                    t.name_span,
                )),
                other => kept.push(other),
            }
        }
        module.items = kept;
    }
    // [actor-message] An actor effect's message arms, beside it.
    crate::message::declare_arms(module);
    // [node-id] The file's tree is final until comptime stamps into it.
    // [node-file] Its nodes carry the file's tag from here on.
    module.file_tag = crate::source::file_tag(file);
    salvo_syntax::node_id::number(module);
    // [syntax-lowered] What the phases after this one may assume.
    debug_assert!(salvo_syntax::desugar::written_sugar(module).is_none(), "sugar left after the per-file expansion");
    (found, diags)
}

/// [lsp-warm-std] A module an expansion may rewrite: an owned one, or one a
/// `Program` holds, which is rewritten in place when the program owns it
/// alone and copied first when it is shared (a language server's parse
/// cache keeps the parsed module; `Arc::make_mut`).
pub trait ModuleSlot: crate::decl_id::ModuleRef {
    fn module_mut(&mut self) -> &mut Module;
    /// Puts `module` in the slot's place.
    fn set(&mut self, module: Module);
    /// Puts a shared module in the slot's place: the very `Arc` where the
    /// slot holds one [lsp-expand-cache].
    fn set_shared(&mut self, module: &Arc<Module>);
}

impl ModuleSlot for Module {
    fn module_mut(&mut self) -> &mut Module {
        self
    }
    fn set(&mut self, module: Module) {
        *self = module;
    }
    fn set_shared(&mut self, module: &Arc<Module>) {
        *self = (**module).clone();
    }
}

impl ModuleSlot for Arc<Module> {
    fn module_mut(&mut self) -> &mut Module {
        Arc::make_mut(self)
    }
    fn set(&mut self, module: Module) {
        *self = Arc::new(module);
    }
    fn set_shared(&mut self, module: &Arc<Module>) {
        *self = module.clone();
    }
}

/// Expands every file ([`expand_file`]) and then the program
/// ([`expand_program`]); `modules` must be aligned with `files`.
pub fn expand<M: ModuleSlot>(files: &[SourceFile], modules: &mut [M]) -> Expansion {
    let mut per_file = Vec::with_capacity(files.len());
    let mut diagnostics = Vec::new();
    for (file_idx, (file, module)) in files.iter().zip(modules.iter_mut()).enumerate() {
        let (tests, diags) = expand_file(file, module.module_mut());
        diagnostics.extend(diags.into_iter().map(|d| FileDiagnostic::from_parse(file_idx, d)));
        per_file.push(tests);
    }
    let mut out = expand_program(files, modules, per_file);
    diagnostics.append(&mut out.diagnostics);
    out.diagnostics = diagnostics;
    out
}

/// The expansions that read more than one file, over modules each already
/// through [`expand_file`] (whose tests come in [per_file], aligned with
/// `files`): comptime stamping.
pub fn expand_program<M: ModuleSlot>(files: &[SourceFile], modules: &mut [M], per_file: Vec<Vec<FileTest>>) -> Expansion {
    // [comptime-instantiate] After the per-module expansions (the struct-body
    // hoist has put every `by` declaration at module level): every `by` site
    // stamps its compfn, and no compfn survives.
    let comptime = crate::comptime::expand_comptime(files, modules);
    crate::tag_payload::apply(files, modules);
    program_expansion(per_file, comptime)
}

/// [lsp-scope-cache] [`expand_program`] with the scopes of some files
/// `given`, as an earlier analysis built them.
pub fn expand_program_given(files: &[SourceFile], modules: &mut [Arc<Module>], per_file: Vec<Vec<FileTest>>, given: &[Option<crate::resolve::GivenScope>]) -> Expansion {
    let comptime = crate::comptime::expand_comptime_given(files, modules, given);
    crate::tag_payload::apply(files, modules);
    program_expansion(per_file, comptime)
}

/// [lsp-expand-cache] [`expand_program_given`] keeping each stamped file's
/// result in `cache` for the next expansion.
pub fn expand_program_cached(
    files: &[SourceFile],
    modules: &mut [Arc<Module>],
    per_file: Vec<Vec<FileTest>>,
    given: &[Option<crate::resolve::GivenScope>],
    cache: &mut crate::check_cache::ExpandCache,
    record: bool,
) -> Expansion {
    let comptime = crate::comptime::expand_comptime_cached(files, modules, given, cache, record);
    crate::tag_payload::apply(files, modules);
    program_expansion(per_file, comptime)
}

/// The program expansion's report: the tests of every file, aligned with the
/// files, and the comptime expansion's output.
pub fn program_expansion(per_file: Vec<Vec<FileTest>>, comptime: crate::comptime::ComptimeOutput) -> Expansion {
    let mut out = Expansion::default();
    for (file_idx, tests) in per_file.into_iter().enumerate() {
        out.tests.extend(tests.into_iter().map(|t| {
            // [test-kind] The runtime comptime found for the test's kind;
            // a test whose expansion failed has none, and reports its
            // diagnostics instead of running.
            let runtime = comptime
                .tests
                .iter()
                .find(|(f, name, _)| *f == file_idx && *name == t.fn_name)
                .map(|(_, _, r)| r.clone())
                .unwrap_or_else(|| "threaded".to_string());
            TestCase { file: file_idx, tested: t.tested, name: t.name, fn_name: t.fn_name, runtime }
        }));
    }
    for (file_idx, d) in comptime.diagnostics {
        out.diagnostics.push(FileDiagnostic::from_parse(file_idx, d));
    }
    out.comptime_hovers = comptime.hovers;
    out.comptime_when_arms = comptime.when_arms;
    out.interfaces = Some(Arc::new(comptime.interfaces));
    // [effect-alias] [effect-prereq] Aliases and prerequisites are not
    // expansions: aliases resolve in scope and both are expanded where an
    // effect list is lowered (the pipeline record R6).
    out
}

/// Whether a module declares a `main` with a body: an entry-point candidate.
pub fn declares_main(module: &Module) -> bool {
    module.items.iter().any(|item| {
        matches!(item, Item::Fn(f) if f.name.name == "main" && f.body.is_some())
    })
}
