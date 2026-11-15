//! [rs-derived-names] [backend-derived-names] The trait names Rust derives
//! from an effect some platform handler implements (`<Effect>Platform`,
//! `<Effect>PlatformSync`), against the program's types of the same
//! module: a type of either name is refused here, before rustc would report
//! the name defined twice in generated code.

use salvo_backend::derived_names::{decl_site, module_types, refusal, site_or_module};
use salvo_core::ir::nodes::{Decl, Program as IrProgram};

use super::Shared;
use crate::emit::{platform_trait_name, rs_ident};
use crate::messages;

pub(super) fn clashes(s: &Shared, ir: &IrProgram) -> Vec<String> {
    let mut out = Vec::new();
    for m in &ir.modules {
        // [name-dot] Rust flattens a namespace's members to the module's top
        // level (`Env.Clock` is `EnvClock`), so they are compared as spelled.
        let types: Vec<(String, salvo_core::DeclId)> = module_types(m, true).into_iter().map(|(n, id)| (rs_ident(n), id)).collect();
        for d in &m.decls {
            let Decl::Interface(i) = d else { continue };
            let Some(how) = s.platform_effects.get(&s.key_of(&i.id, &i.name)) else { continue };
            for (wanted, threadsafe) in [(how.serialized, false), (how.threadsafe, true)] {
                if !wanted {
                    continue;
                }
                let host_trait = platform_trait_name(&rs_ident(&i.name), threadsafe);
                for (ty, id) in &types {
                    if *ty != host_trait {
                        continue;
                    }
                    let Some(at) = site_or_module(s.program, s.decl_index, *id, &m.path) else { continue };
                    let note = decl_site(s.program, s.decl_index, i.id).map(|site| (site, salvo_syntax::messages::backend_derived_names_declared_here(&"effect", &i.name)));
                    out.push(refusal(s.program, at, messages::rs_derived_names_platform_trait(&host_trait, &i.name), note));
                }
            }
        }
    }
    out
}
