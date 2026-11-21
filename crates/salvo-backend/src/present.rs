//! [proj-root-slot] [backend-core-layers] The presentation pass: an opt-in
//! IR→IR helper both backends run on the program the IR builder hands them,
//! before they emit it.
//!
//! The checker is moving root slots (`proj(?r) T`, `It(?i)`) from a lowering
//! of the tree into its types; the backends still emit the shape the
//! lowering gave (a type variable opted into binding a projection). This
//! pass is the one place that keeps their input in that shape while the
//! types change: it rewrites what a type map can restore from the slot types
//! and each call's `root_bindings`. Nothing has changed yet, so it changes
//! nothing; it retires when the Rust backend reads slots itself.

use salvo_core::ir::nodes::Program;

/// Presents `ir`'s root slots to a backend as the opt-in shape it emits
/// (see the module doc). Today: the identity.
pub fn present_slots_as_opt_in(ir: &mut Program) {
    let _ = ir;
}
