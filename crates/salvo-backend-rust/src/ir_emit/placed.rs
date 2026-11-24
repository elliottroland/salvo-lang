//! [rs-place] The places of a type variable collapse where a call binds it.
//!
//! A locator answering a place of its own `T` in one of its parameters
//! (`fn second<T>(xs: List<T>) -> proj(xs) T?`) is emitted once, generic
//! over how its element is held: it takes the runtime trait
//! `crate::seq::Placed<__M_>` on `T` and answers `T::Place<usize>`, each
//! path it computes wrapped `T::place_in(xs, path)`. The marker `__M_` is
//! spelled at every call: `Stored` for a Copy scalar (the place collapses
//! to the value the call answers), the calling locator's own `__M_` where
//! it forwards a place of its own `T` unchanged, `Owned` otherwise (the
//! place is the path, which the caller uses as any locator's).
//!
//! Only an unslotted `T` held as a list's or a deque's element takes the
//! bound. A projection binding keeps `Owned`, but for a list of positions,
//! whose call spells `Stored` and answers the stored position
//! (`ModuleEmitter::locator`, `FnState::placed_stored`). Any other locator
//! answers its path as before, which is the `Owned` reading of the same
//! place.

use salvo_core::ir::{FnDecl, FnKind};
use salvo_core::Ty;

use super::{is_copy_ty, Shared};

/// The marker type parameter a `Placed` locator takes.
pub(crate) const MARKER: &str = "__M_";

impl<'p> Shared<'p> {
    /// [rs-place] The type variable `f` answers places of through `Placed`:
    /// `f` is a locator with a Salvo body (or a program's platform locator) over a parameter `List<T>` or
    /// `Deque<T>` (a qualified one too, `Heap List<T>`) whose result is a
    /// place of that bare `T`, no slot is written over `T`, and nothing else
    /// in `f`'s rendering stops a call from spelling every type argument
    /// (an effect variable, a `once` parameter, a path type parameter, an
    /// erased fn).
    pub(crate) fn placed_var(&self, f: &FnDecl) -> Option<String> {
        // [rs-host-abi] A program's platform locator too: its host answers
        // the place as the Salvo body would. std's are the backend's own.
        let platform = f.kind == FnKind::Platform && !self.ast_fn(&f.id).is_some_and(|af| af.intrinsic) && !f.id.module().to_string().starts_with("std.");
        if !(f.kind == FnKind::Plain && f.body.is_some() || platform) || !self.is_locator(f) || f.id.kind() != salvo_core::DeclKind::Fn {
            return None;
        }
        if f.type_params.iter().any(|t| t.effect) || !super::ModuleEmitter::generic_path_pairs(f).is_empty() {
            return None;
        }
        if (0..f.params.len()).any(|i| self.once_param(f, i)) {
            return None;
        }
        let erased = self.ast_fn(&f.id).is_some_and(|af| {
            let fi = self.file_of(&f.id).unwrap_or(0);
            self.erased.fns.contains(&(fi, af.name.span))
        });
        if erased {
            return None;
        }
        let a = self.lend_param(f)?;
        let anchor = f.params.get(a)?;
        let elem = match salvo_core::ir::build::refs::storage(&anchor.ty) {
            Ty::Named { name, args, .. } if (name == "List" || name == "Deque") && args.len() == 1 => args[0].clone(),
            _ => return None,
        };
        let var = match &elem {
            Ty::Var(v) => v.clone(),
            Ty::Named { name, args, .. } if args.is_empty() && f.type_params.iter().any(|t| &t.name == name) => name.clone(),
            _ => return None,
        };
        let answered = match salvo_core::ir::build::refs::storage(&f.ret) {
            Ty::Var(v) => v == var,
            Ty::Named { name, args, .. } => args.is_empty() && name == var,
            _ => false,
        };
        if !answered || self.slotted_vars(f).contains(&var.as_str()) {
            return None;
        }
        Some(var)
    }

    /// [rs-place] The marker a call to the `Placed` locator `f` spells for
    /// its variable bound to `binding` (`None`: no binding is known, a fn
    /// value). `fwd` is the calling locator's own marker where the call
    /// forwards a place of its own `T` unchanged.
    pub(crate) fn placed_marker(&self, binding: Option<&Ty>, fwd: bool) -> String {
        if fwd {
            return MARKER.to_string();
        }
        match binding {
            Some(t) if is_copy_ty(t) && !self.holds_proj(t) => "crate::seq::Stored".to_string(),
            _ => "crate::seq::Owned".to_string(),
        }
    }

    /// [rs-place] The binding of `f`'s `Placed` variable at a call with
    /// these type arguments.
    pub(crate) fn placed_binding<'t>(&self, f: &FnDecl, var: &str, type_args: &'t [Ty]) -> Option<&'t Ty> {
        if type_args.len() != f.type_params.len() {
            return None;
        }
        f.type_params.iter().position(|t| t.name == var).and_then(|i| type_args.get(i))
    }

    /// [rs-place] Whether a call to `f` with these type arguments answers
    /// the element itself (`Stored` over a Copy scalar), so the caller takes
    /// its result as a value rather than as a locator's path.
    pub(crate) fn placed_stores(&self, f: &FnDecl, type_args: &[Ty]) -> bool {
        let Some(var) = self.placed_var(f) else { return false };
        self.placed_marker(self.placed_binding(f, &var, type_args), false) == "crate::seq::Stored"
    }
}
