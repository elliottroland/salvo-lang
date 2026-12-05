//! [backend-derived-names] Names and paths a backend derives from a Salvo
//! name, and the refusal when one meets another name of the program.
//!
//! What is derived is each backend's (a Kotlin file facade, a host
//! interface `<Effect>Platform`, a module's file path): the backend decides
//! which names it makes and calls these helpers to find the declarations
//! they would meet and to report a meeting as a Salvo diagnostic, located at
//! the declaration to rename with a note at the one the name was derived
//! from. Backend-neutral by rule: nothing here cites a backend-prefixed
//! label.

use std::path::{Path, PathBuf};

use salvo_core::ir::nodes::{Decl, Module as IrModule};
use salvo_core::{DeclId, DeclIndex, FileDiagnostic, ModulePath, Program};
use salvo_syntax::ast::Item;
use salvo_syntax::messages::Message;
use salvo_syntax::Span;

use crate::emit_util::EmittedFile;

/// The type declarations of `module` a backend emits at the module's top
/// level: structs, unions, effects, handlers and platform types, as `(name,
/// id)`. A namespace's members (`Env.Clock`) are among them only with
/// `dotted`, for a backend that flattens them rather than nesting them.
pub fn module_types(module: &IrModule, dotted: bool) -> Vec<(&str, DeclId)> {
    module
        .decls
        .iter()
        .filter_map(|d| match d {
            Decl::Struct(s) => Some((s.name.as_str(), s.id)),
            Decl::Union(u) => Some((u.name.as_str(), u.id)),
            Decl::Interface(i) => Some((i.name.as_str(), i.id)),
            Decl::Impl(h) => Some((h.name.as_str(), h.id)),
            Decl::PlatformType(t) => Some((t.name.as_str(), t.id)),
            _ => None,
        })
        .filter(|(name, _)| dotted || !name.contains('.'))
        .collect()
}

/// Where the declaration `id` writes its name: its file and the name's span.
/// `None` for a declaration no item of the program wrote.
pub fn decl_site(program: &Program, decls: &DeclIndex, id: DeclId) -> Option<(usize, Span)> {
    let loc = decls.loc(id)?;
    if loc.sub != 0 {
        return None;
    }
    let name = match decls.item_ast(&program.modules, id)? {
        Item::Struct(s) => &s.name,
        Item::Type(t) => &t.name,
        Item::Effect(e) => &e.name,
        Item::Handler(h) => &h.name,
        Item::Qualifier(q) => &q.name,
        Item::Tag(t) => &t.name,
        Item::Fn(f) => &f.name,
        _ => return None,
    };
    Some((loc.file, name.span))
}

/// Where to report a meeting at `id`: its name ([`decl_site`]), or, for a
/// declaration no item wrote, the start of `module`'s file, so a meeting is
/// never dropped for want of a place. `None` only when neither exists.
pub fn site_or_module(program: &Program, decls: &DeclIndex, id: DeclId, module: &ModulePath) -> Option<(usize, Span)> {
    decl_site(program, decls, id).or_else(|| module_file(program, module).map(|file| (file, Span::default())))
}

/// The file of `module` (an annex's included: its module is `<m>.test`).
pub fn module_file(program: &Program, module: &ModulePath) -> Option<usize> {
    program.files.iter().position(|f| &f.module == module)
}

/// A refusal rendered as the driver prints every diagnostic: `message` at
/// `at`, then, when `note` is given, its text at the declaration it names.
pub fn refusal(program: &Program, at: (usize, Span), message: Message, note: Option<((usize, Span), Message)>) -> String {
    let mut out = FileDiagnostic::error(at.0, at.1, message).render(&program.files);
    if let Some(((file, span), text)) = note {
        let rendered = FileDiagnostic::error(file, span, (None, text.text)).render(&program.files);
        let body = rendered.split_once(": ").map_or(rendered.as_str(), |(_, rest)| rest);
        out.push_str(&format!("\n  note: {body}"));
    }
    out
}

/// [backend-derived-names] Every module whose emitted file (its path's
/// segments as directories, then `.ext`) lands at the path of another
/// emitted file, a runtime file the backend ships: one refusal per module,
/// at the start of its file. The one that would overwrite the other is the
/// program's module, so that is what to rename. Paths are compared without
/// case, since the file systems the outputs land on may ignore it
/// (`unions/union2.kt` is the runtime's `unions/Union2.kt` on macOS).
pub fn module_file_clashes<'m>(program: &Program, files: &[EmittedFile], modules: impl IntoIterator<Item = &'m ModulePath>, ext: &str) -> Vec<String> {
    let modules: Vec<(&ModulePath, String)> = modules
        .into_iter()
        .map(|module| {
            let mut rel = PathBuf::new();
            for part in &module.0 {
                rel.push(part);
            }
            rel.set_extension(ext);
            (module, display(&rel))
        })
        .collect();
    let folded = |p: &str| p.to_lowercase();
    let mut out = Vec::new();
    for (module, rel) in &modules {
        // What else lands there that is not a module's file: a runtime file.
        let files_there = files.iter().filter(|f| folded(&display(&f.rel_path)) == folded(rel)).count();
        let modules_there = modules.iter().filter(|(_, r)| folded(r) == folded(rel)).count();
        if files_there <= modules_there {
            continue;
        }
        let Some(file) = module_file(program, module) else {
            continue;
        };
        let message = salvo_syntax::messages::backend_derived_names_runtime_file(module, rel);
        out.push(refusal(program, (file, Span::default()), message, None));
    }
    out
}

fn display(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}
