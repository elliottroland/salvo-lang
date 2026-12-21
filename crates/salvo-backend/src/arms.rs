//! [union-arm-reading] Spelling the arm readings (`UnwrapArm`, `WrapArm`) as the narrowings
//! and constructions a backend already spells, for a backend that reads a union's arm only by
//! matching on it.
//!
//! A value of one arm of a named union is that union at run time; the IR reads its payload
//! with an `UnwrapArm` and puts a payload into the arm with a `WrapArm`. [`arm_nodes_as_narrowings`]
//! is the opt-in reading the Rust backend takes: an `UnwrapArm` becomes a `Switch` whose one arm
//! narrows the value to its payload (the narrowing decides by value, by borrow or through a
//! box), and a `WrapArm` the `MakeUnion` that builds the arm.

use salvo_core::ir::*;
use salvo_core::types::Ty;

/// [union-arm-reading] An opt-in pass for a backend that reads one arm of a union as the
/// narrowing it already spells (Rust's `match`, by value, by `&` or through a `Box`): every
/// `UnwrapArm` becomes a `Switch` over the value whose one arm narrows it to the payload (the
/// other traps: the value's type says which arm it holds), the value bound first unless it is a
/// place, so it is read where it was; every `WrapArm` becomes the `MakeUnion` that builds the arm.
pub fn arm_nodes_as_narrowings(program: &mut Program) {
    // Node ids past any the builder hands out; local names of their own count.
    let mut next = u32::MAX / 2;
    let mut names = 0usize;
    salvo_core::ir::walk::exprs_mut(program, &mut |e| match &e.kind {
        ExprKind::WrapArm { .. } => {
            let ExprKind::WrapArm { value, arm, union } = std::mem::replace(&mut e.kind, ExprKind::Unit) else { unreachable!("matched above") };
            e.kind = ExprKind::MakeUnion { arm, value, union };
        }
        ExprKind::UnwrapArm { .. } => {
            let ExprKind::UnwrapArm { value, arm, .. } = std::mem::replace(&mut e.kind, ExprKind::Unit) else { unreachable!("matched above") };
            let mut fresh = || {
                next += 1;
                next
            };
            let (span, ty, from_ty) = (e.span, e.ty.clone(), value.ty.clone());
            let read = |place: Place, ty: &Ty, consume: bool, moved: bool| Expr { ty: ty.clone(), span, kind: ExprKind::Read { place, consume, moved } };
            let (prelude, place, consume, moved) = match value.kind {
                ExprKind::Read { place, consume, moved } => (None, place, consume, moved),
                _ => {
                    names += 1;
                    let held = Local(format!("__armv{names}"));
                    let id = NodeId(fresh());
                    (Some(Stmt::Let { id, local: held.clone(), ty: from_ty.clone(), value: *value }), Place { root: held, steps: Vec::new() }, true, false)
                }
            };
            let (sid, nid) = (NodeId(fresh()), NodeId(fresh()));
            names += 1;
            let payload = Local(format!("__arm{names}"));
            let narrow = Stmt::Narrow { trace: None, id: nid, local: payload.clone(), ty: ty.clone(), from: place.clone(), from_ty: from_ty.clone(), because: Justification::Arm { switch: sid, arm: 0 } };
            let hit = SwitchArm { test: ArmTest::Arm(arm), body: Block { stmts: vec![narrow], value: Some(Box::new(read(Place { root: payload, steps: Vec::new() }, &ty, consume, moved))), span } };
            let trap = Expr { ty: Ty::Never, span, kind: ExprKind::Unreachable { message: Some(Box::new(Expr { ty: Ty::named("Str"), span, kind: ExprKind::Str(DEAD_ELSE.into()) })), at: String::new() } };
            let miss = SwitchArm { test: ArmTest::Else, body: Block { stmts: vec![Stmt::Expr(trap)], value: None, span } };
            let switch = Expr { ty: ty.clone(), span, kind: ExprKind::Switch { id: sid, subject: Box::new(read(place, &from_ty, false, false)), arms: vec![hit, miss] } };
            *e = match prelude {
                None => switch,
                Some(bind) => {
                    let id = NodeId(fresh());
                    Expr { ty: ty.clone(), span, kind: ExprKind::Branch { id, arms: vec![(Expr { ty: Ty::named("Bool"), span, kind: ExprKind::Bool(true) }, Block { stmts: vec![bind], value: Some(Box::new(switch)), span })], otherwise: None } }
                }
            };
        }
        _ => {}
    });
}
