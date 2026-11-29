//! [kt-derived-names] [backend-derived-names] The class names Kotlin derives
//! from a Salvo name, against the program's types of the same package:
//! the interface `<Effect>Platform` a host implements, emitted beside an
//! effect some platform handler implements, and the facade class `<File>Kt`
//! a file's top-level functions compile into. A type of either name is
//! refused here, before kotlinc would report a redeclaration (or a
//! duplicate JVM class) in generated code.

use salvo_backend::derived_names::{decl_site, module_file, module_types, refusal, site_or_module};
use salvo_core::ir::nodes::{Decl, Module as IrModule, Program as IrProgram};
use salvo_core::DeclId;
use salvo_syntax::messages::Message;

use super::Shared;
use crate::messages;

pub(super) fn clashes(s: &Shared, ir: &IrProgram) -> Vec<String> {
    let mut out = Vec::new();
    for m in &ir.modules {
        if let Some(file) = module_file(s.program, &m.path) {
            let facade = crate::facade_class(&m.path);
            let message = messages::kt_derived_names_file_facade(&facade, &s.program.files[file].name);
            refuse(s, m, &facade, message, None, &mut out);
        }
        for d in &m.decls {
            let Decl::Interface(i) = d else { continue };
            let key = s.symbols.key_of_id(i.id).unwrap_or(&i.name);
            if !s.platform_impls.contains_key(key) {
                continue;
            }
            let iface = crate::emit::platform_interface_name(&i.name);
            let note = salvo_syntax::messages::backend_derived_names_declared_here(&"effect", &i.name);
            let message = messages::kt_derived_names_platform_interface(&iface, &i.name);
            refuse(s, m, &iface, message, Some((i.id, note)), &mut out);
        }
    }
    out
}

/// One refusal per type of `m` named `derived`, at the type, with `note` at
/// the declaration the name was derived from.
fn refuse(s: &Shared, m: &IrModule, derived: &str, message: Message, note: Option<(DeclId, Message)>, out: &mut Vec<String>) {
    for (ty, id) in module_types(m, false) {
        if ty != derived {
            continue;
        }
        let Some(at) = site_or_module(s.program, s.decl_index, id, &m.path) else { continue };
        let note = note.clone().and_then(|(from, text)| decl_site(s.program, s.decl_index, from).map(|site| (site, text)));
        out.push(refusal(s.program, at, message.clone(), note));
    }
}
