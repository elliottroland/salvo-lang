//! [ir-retype] Spelling a re-typing of a place (`place ::= L`) the way an
//! arm narrowing is spelled, for a backend that represents nothing more.
//!
//! The IR states what a re-typing does (`Stmt::Retype`): the place's type
//! before and after, the steps a read takes to the type it reads as, and the
//! local later reads go through where the place's type changed other than by
//! `Mut`. Whether that needs code is the backend's call ([backend-core-layers]):
//! dropping `Mut` from a `Mut Str` is nothing on Rust, and a `StringBuilder`
//! read as a `String` on Kotlin, which every later read already converts.
//!
//! [`spell_as_narrowings`] is the opt-in reading both backends take: a
//! re-typing that binds a local becomes the `Narrow` it is, and one that does
//! not is dropped, its reads converting one by one. A backend that wants a
//! fresh binding for a `Mut` drop (a Kotlin `val s2 = s.toString()`) spells
//! the node itself instead.

use salvo_core::ir::{Program, Stmt};

/// Rewrites every `Stmt::Retype` of `program`: one with a local becomes a
/// `Stmt::Narrow` of it, one without is removed.
pub fn spell_as_narrowings(program: &mut Program) {
    salvo_core::ir::walk::program_stmt_lists_mut(program, &mut |list| {
        list.retain(|s| !matches!(s, Stmt::Retype { local: None, .. }));
        for s in list.iter_mut() {
            if let Stmt::Retype { id, local: Some(local), ty, from, from_ty, because, .. } = s {
                *s = Stmt::Narrow { trace: None, id: *id, local: local.clone(), ty: ty.clone(), from: from.clone(), from_ty: from_ty.clone(), because: *because };
            }
        }
    });
}
