//! Structured diagnostics attributed to files of a [`Program`]
//! [diag-structured].
//!
//! The resolver, checker, and deduction pass report errors as
//! [`FileDiagnostic`]s — `(file, span, severity, message)` — instead of
//! pre-rendered strings, so consumers (the CLI `analyze` command, a future
//! language server) can map them to source locations. Human-readable
//! rendering happens at the boundary via [`FileDiagnostic::render`].
//!
//! [`Program`]: crate::Program

use salvo_syntax::diag::{Diagnostic, IntoMessage, Severity};
use salvo_syntax::Span;

use crate::source::SourceFile;

/// A diagnostic attributed to a source file by index into
/// `Program::files` / `SourceSet::files` [diag-structured].
#[derive(Clone, Debug)]
pub struct FileDiagnostic {
    /// Index into `Program::files`.
    pub file: usize,
    pub severity: Severity,
    pub message: String,
    pub span: Span,
    /// Import paths (`module.Item`) that would bring the unresolved name
    /// into scope [diag-import-suggest]. Rendered as `help:` lines and
    /// offered as LSP quickfixes; empty for most diagnostics.
    pub suggested_imports: Vec<String>,
    /// [node-origin] The declaration the diagnostic was raised in, when it was
    /// raised at a node an expansion copied: its span is then where the
    /// origin rendered it (a field, the `by` site), which is another
    /// declaration's text, so this is what attributes it (`ir::gate`).
    pub decl: Option<crate::DeclId>,
    /// [diag-id] What the diagnostic is, `label:name`; `None` only for one
    /// not yet given an id (TESTS.md T2).
    pub id: Option<&'static str>,
    /// [doc-example] Reported at a doc comment for the example it holds.
    pub doc_example: bool,
    /// [test-data] On a `type` report checked with [`TypeAnnotations`]: one
    /// verdict per annotation naming its line, in their order. Empty
    /// otherwise.
    pub type_verdicts: Vec<TypeVerdict>,
}

/// [test-data] [type-query] The checker data's `//~ type[T]` annotations,
/// handed to the checker (`CheckCache::check_annotated`) so each is judged
/// where its `type?` is: its names resolved in the scope there, and compared
/// with the place's type as `type!(place: T)` compares
/// ([`crate::types::same_type`], claims by rooted identity). Keyed by file
/// (an index into `Program::files`) and the 1-based line the annotation
/// names.
#[derive(Clone, Debug, Default)]
pub struct TypeAnnotations {
    pub at: std::collections::HashMap<(usize, usize), Vec<TypeAnnotation>>,
}

/// [test-data] One `//~ type[T]` annotation: the text of `T`, and where in
/// its file that text starts, so what the checker records about the
/// lowered type is placed inside the comment that wrote it.
#[derive(Clone, Debug)]
pub struct TypeAnnotation {
    pub text: String,
    pub offset: u32,
}

/// [test-data] What a [`TypeAnnotation`] says of the `type?` on its line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TypeVerdict {
    /// The place's type is the annotation's, as `type!` would judge it.
    Holds,
    /// It is not.
    Differs,
    /// The annotation does not mean a type there: why (a name that resolves
    /// to nothing at the `type?`, a type the checker refuses).
    Unresolved(String),
}

/// [type-unknown-lenient] One mistake, one diagnostic: a diagnostic that
/// repeats an earlier one exactly — the same file, place, id and text — is
/// dropped, the first kept. The checker's interface passes and its body pass
/// lower one written type up to three times, and what lowering refuses
/// (`[use]` or `any` on a fn type, ROADMAP 0ar) was reported each time;
/// resolution, which walks a type alias's arms from more than one place,
/// the same.
pub fn drop_repeated(errors: &mut Vec<FileDiagnostic>) {
    let mut seen: std::collections::HashSet<(usize, u32, u32, u32, Option<&'static str>, bool, String)> = std::collections::HashSet::new();
    errors.retain(|d| seen.insert((d.file, d.span.start, d.span.end, d.span.expn, d.id, d.is_error(), d.message.clone())));
}

impl FileDiagnostic {
    pub fn error(file: usize, span: Span, message: impl IntoMessage) -> Self {
        let (id, message) = message.into_message();
        FileDiagnostic {
            file,
            severity: Severity::Error,
            message: shown(message),
            span,
            suggested_imports: Vec::new(),
            decl: None,
            id,
            doc_example: false,
            type_verdicts: Vec::new(),
        }
    }

    /// A diagnostic that reports something the author probably did not
    /// intend without rejecting the program — used where a rule
    /// deliberately degrades instead of failing (a suppressed refinement
    /// conflict [qual-refn]).
    pub fn warning(file: usize, span: Span, message: impl IntoMessage) -> Self {
        Self::of(file, span, Severity::Warning, message)
    }

    /// [type-query] What a `type?(place)` reports: the place's type, a
    /// diagnostic of its own kind that never fails a build.
    pub fn type_report(file: usize, span: Span, message: impl IntoMessage) -> Self {
        Self::of(file, span, Severity::Type, message)
    }

    /// [proj-query] What a `proj?(place)` reports: the roots of the place's
    /// value, a diagnostic of its own kind that never fails a build.
    pub fn proj_report(file: usize, span: Span, message: impl IntoMessage) -> Self {
        Self::of(file, span, Severity::Proj, message)
    }

    fn of(file: usize, span: Span, severity: Severity, message: impl IntoMessage) -> Self {
        let (id, message) = message.into_message();
        FileDiagnostic {
            file,
            severity,
            message: shown(message),
            span,
            suggested_imports: Vec::new(),
            decl: None,
            id,
            doc_example: false,
            type_verdicts: Vec::new(),
        }
    }

    /// A parse (or per-file expansion) diagnostic, placed in file [file].
    pub fn from_parse(file: usize, d: Diagnostic) -> Self {
        FileDiagnostic {
            file,
            severity: d.severity,
            message: d.message,
            span: d.span,
            suggested_imports: Vec::new(),
            decl: None,
            id: d.id,
            doc_example: false,
            type_verdicts: Vec::new(),
        }
    }

    /// [test-data] Attaches a `type` report's annotation verdicts
    /// (`FileDiagnostic::type_verdicts`).
    pub fn with_type_verdicts(mut self, verdicts: Vec<TypeVerdict>) -> Self {
        self.type_verdicts = verdicts;
        self
    }

    /// [diag-id] Gives the diagnostic `id`: for a text built (or reworded)
    /// apart from the message it came from, which kept its id.
    pub fn with_id(mut self, id: Option<&'static str>) -> Self {
        self.id = id;
        self
    }

    /// [node-origin] Attributes the diagnostic to the declaration it was raised
    /// in (`FileDiagnostic::decl`).
    pub fn in_decl(mut self, decl: Option<crate::DeclId>) -> Self {
        self.decl = decl;
        self
    }

    /// Attaches import suggestions [diag-import-suggest].
    pub fn with_imports(mut self, imports: Vec<String>) -> Self {
        self.suggested_imports = imports;
        self
    }

    pub fn is_error(&self) -> bool {
        self.severity == Severity::Error
    }

    /// Renders against the file list this diagnostic was produced from,
    /// e.g. `error: unknown effect --> main.sv:3:7` with a caret line and
    /// a `help:` line per suggested import [diag-import-suggest].
    pub fn render(&self, files: &[SourceFile]) -> String {
        let f = &files[self.file];
        let mut out = Diagnostic {
            severity: self.severity,
            message: self.message.clone(),
            span: self.span,
            id: self.id,
        }
        .render(&f.name, &f.content);
        for import in &self.suggested_imports {
            out.push_str(&format!("\n  help: add `import {import}`"));
        }
        out
    }
}

/// [diag-std-hidden] Whether a diagnostic located in `file` is hidden: the
/// file is the embedded standard library. A `std = true` tree's files are
/// `is_shadow` (`mark_std_tree`), so the standard library being developed
/// still shows its own.
pub fn hidden_std_file(file: &SourceFile) -> bool {
    file.is_std && !file.is_shadow
}

/// [diag-generated-hidden] Whether `d` is a warning (or a report) located in
/// the test harness, which the compiler wrote: the program's author cannot
/// act on it. An error there is still shown, as a compiler bug.
pub fn hidden_generated_warning(d: &FileDiagnostic, files: &[SourceFile]) -> bool {
    !d.is_error() && files[d.file].is_harness
}

/// [diag-std-hidden] The one line shown in place of hidden errors, so a
/// program the embedded std does not check with never fails silently. It
/// names no std position: an error there is the compiler's, not the
/// program's.
pub fn std_errors_line(errors: usize) -> String {
    let m = salvo_syntax::messages::diag_std_hidden_std_errors(errors);
    format!("{}: {}", salvo_syntax::diag::severity_label(Severity::Error, Some(m.id)), m.text)
}

/// [diag-std-hidden] Drops from `diags` every diagnostic located in the
/// embedded std, and answers how many of the dropped were errors.
pub fn hide_std_diagnostics(diags: &mut Vec<FileDiagnostic>, files: &[SourceFile]) -> usize {
    let mut errors = 0;
    diags.retain(|d| {
        let hidden = hidden_std_file(&files[d.file]);
        if hidden && d.is_error() {
            errors += 1;
        }
        !hidden
    });
    errors
}

/// [diag-std-hidden] What is shown of `diags`, rendered: every diagnostic not
/// located in the embedded std, then, when errors were hidden, the line
/// saying so ([`std_errors_line`]).
pub fn render_shown<'d>(diags: impl IntoIterator<Item = &'d FileDiagnostic>, files: &[SourceFile]) -> Vec<String> {
    let mut out = Vec::new();
    let mut hidden = 0;
    for d in diags {
        if hidden_generated_warning(d, files) {
            continue;
        }
        if !hidden_std_file(&files[d.file]) {
            out.push(d.render(files));
        } else if d.is_error() {
            hidden += 1;
        }
    }
    if hidden > 0 {
        out.push(std_errors_line(hidden));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::ModulePath;

    fn file(name: &str, is_std: bool, is_shadow: bool) -> SourceFile {
        SourceFile {
            name: name.to_string(),
            module: ModulePath(vec!["m".to_string()]),
            content: "fn f() [] {\n}\n".to_string(),
            is_std,
            is_shadow,
            is_test: false,
            dependency: None,
            is_harness: false,
            doc_example: None,
        }
    }

    // [diag-std-hidden] The embedded std's diagnostics are dropped and its
    // errors counted; a `std = true` tree's (`is_shadow`) and the project's
    // stay, and the rendering ends with the one line naming no std position.
    #[test]
    fn std_diagnostics_are_hidden_unless_the_tree_is_std() {
        let files = vec![
            file("std/core/list.sv", true, false),
            file("core/list.sv", true, true),
            file("main.sv", false, false),
        ];
        let span = Span::new(0, 2);
        let diags = vec![
            FileDiagnostic::error(0, span, (None, "in the embedded std".to_string())),
            FileDiagnostic::warning(0, span, (None, "a warning in the embedded std".to_string())),
            FileDiagnostic::error(0, span, (None, "another in the embedded std".to_string())),
            FileDiagnostic::error(1, span, (None, "in a std tree".to_string())),
            FileDiagnostic::warning(2, span, (None, "in the project".to_string())),
        ];
        let rendered = render_shown(&diags, &files);
        assert_eq!(rendered.len(), 3, "{rendered:#?}");
        assert!(rendered[0].contains("in a std tree") && rendered[0].contains("core/list.sv:1:1"), "{rendered:#?}");
        assert!(rendered[1].contains("in the project"), "{rendered:#?}");
        assert_eq!(rendered[2], std_errors_line(2));
        assert_eq!(
            rendered[2],
            "error: the standard library does not check with this program (2 errors in std; this is a compiler bug)"
        );
        assert!(!rendered[2].contains("std/core"), "the line names no std position");
        assert!(rendered.iter().all(|r| !r.contains("embedded std")), "{rendered:#?}");

        let mut kept = diags.clone();
        assert_eq!(hide_std_diagnostics(&mut kept, &files), 2);
        let messages: Vec<&str> = kept.iter().map(|d| d.message.as_str()).collect();
        assert_eq!(messages, ["in a std tree", "in the project"]);
        // Only warnings hidden: nothing to say.
        let warnings = vec![FileDiagnostic::warning(0, span, (None, "a warning in the embedded std".to_string()))];
        assert!(render_shown(&warnings, &files).is_empty());
    }

    // [diag-generated-hidden] A warning in the generated test harness is
    // dropped; an error there (a compiler bug) is still shown.
    #[test]
    fn harness_warnings_are_hidden_and_its_errors_shown() {
        let mut harness = file("__salvo_test_main_.sv", false, false);
        harness.is_harness = true;
        let files = vec![harness, file("main.sv", false, false)];
        let span = Span::new(0, 2);
        let diags = vec![
            FileDiagnostic::warning(0, span, (None, "a warning in the harness".to_string())),
            FileDiagnostic::error(0, span, (None, "an error in the harness".to_string())),
            FileDiagnostic::warning(1, span, (None, "a warning in the project".to_string())),
        ];
        let rendered = render_shown(&diags, &files);
        assert_eq!(rendered.len(), 2, "{rendered:#?}");
        assert!(rendered[0].contains("an error in the harness"), "{rendered:#?}");
        assert!(rendered[1].contains("a warning in the project"), "{rendered:#?}");
    }
}

/// [decl-id] A message as the user reads it: a type key in it is shown as
/// its written name (`typekey::shown_text`), so a diagnostic built from a
/// key never prints its module separator.
fn shown(message: String) -> String {
    match crate::typekey::shown_text(&message) {
        std::borrow::Cow::Borrowed(_) => message,
        std::borrow::Cow::Owned(s) => s,
    }
}
