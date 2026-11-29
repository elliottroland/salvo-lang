//! [loop-do] Reading a `do` loop back out of its IR lowering, for a backend
//! whose target has a loop that runs its body before its first test.
//!
//! The IR has no `do` loop: the builder lowers `do { body } while c` to a
//! `Loop` marked `LoopKind::DoWhile`, with a first-pass flag:
//!
//! ```text
//! bind#1 let __first~1: Bool = true
//! loop#2 do-while {
//!   branch#3 cond#0 !(read __first~1) {
//!     …test…
//!     branch#4 cond#0 !(c) {
//!       break
//!     }
//!   }
//!   assign __first~1 = false
//!   …body…
//! }
//! ```
//!
//! A backend that writes that loop as it is needs nothing from here. One
//! with a native `do { body } while (c)` (Kotlin, Java, C) calls [`do_while`]
//! at each statement, and where it answers, writes the loop natively and
//! skips the flag's `Let` and the `Loop`. The target's `continue` must
//! reach the condition, as Salvo's does. Opt-in: the shape is checked whole,
//! and anything else answers `None`, which leaves the flag loop, always
//! correct, to be written.

use salvo_core::ir::{Block, Expr, ExprKind, Local, LoopKind, Op, Place, Stmt};

/// A `do` loop read back out of its lowering.
pub struct DoWhile<'a> {
    /// The first-pass flag, which a native loop does not need.
    pub flag: &'a Local,
    /// What the test runs before the condition: a temporary, a narrowing
    /// a read in the condition needs. Usually empty. A backend whose loop
    /// condition is an expression writes these into it, or keeps the flag
    /// loop.
    pub test: &'a [Stmt],
    /// The condition, as the loop goes round while it holds.
    pub cond: &'a Expr,
    /// The body, without the flag's statements.
    pub body: &'a [Stmt],
}

impl DoWhile<'_> {
    /// The locals the body declares at its top level: in a target whose
    /// loop condition is in the body's scope (Kotlin's), these are the names
    /// the condition must not read, or it would read the body's local
    /// where the program reads one declared before the loop.
    pub fn declared(&self) -> impl Iterator<Item = &Local> {
        self.body.iter().flat_map(|s| -> Vec<&Local> {
            match s {
                Stmt::Let { local, .. } | Stmt::Alias { local, .. } | Stmt::Narrow { local, .. } => vec![local],
                Stmt::Unpack { locals, .. } => locals.iter().map(|(l, _)| l).collect(),
                _ => Vec::new(),
            }
        })
    }
}

/// `stmts[at]` and `stmts[at + 1]` as a `do` loop: the flag's `Let` and the
/// `Loop` marked `LoopKind::DoWhile`, in the shape the builder makes. Two
/// statements are consumed when it answers.
pub fn do_while(stmts: &[Stmt], at: usize) -> Option<DoWhile<'_>> {
    let Stmt::Let { local: flag, value, .. } = stmts.get(at)? else { return None };
    if !matches!(value.kind, ExprKind::Bool(true)) {
        return None;
    }
    let Stmt::Loop { kind: LoopKind::DoWhile, body, .. } = stmts.get(at + 1)? else { return None };
    let [Stmt::Expr(gate), Stmt::Assign { place, value: cleared }, rest @ ..] = body.stmts.as_slice() else { return None };
    if !is_flag(place, flag) || !matches!(cleared.kind, ExprKind::Bool(false)) {
        return None;
    }
    let ExprKind::Branch { arms, otherwise: None, .. } = &gate.kind else { return None };
    let [(later, Block { stmts: test, value: None, .. })] = arms.as_slice() else { return None };
    match negated(later) {
        Some(Expr { kind: ExprKind::Read { place, .. }, .. }) if is_flag(place, flag) => {}
        _ => return None,
    }
    let (Stmt::Expr(exit), test) = test.split_last()? else { return None };
    let ExprKind::Branch { arms, otherwise: None, .. } = &exit.kind else { return None };
    let [(failed, Block { stmts: leave, value: None, .. })] = arms.as_slice() else { return None };
    if !matches!(leave.as_slice(), [Stmt::Break]) {
        return None;
    }
    let cond = negated(failed)?;
    Some(DoWhile { flag, test, cond, body: rest })
}

fn is_flag(place: &Place, flag: &Local) -> bool {
    place.steps.is_empty() && place.root == *flag
}

/// `e`'s operand when `e` is `!operand`.
fn negated(e: &Expr) -> Option<&Expr> {
    match &e.kind {
        ExprKind::Op { op: Op::Not, args } => match args.as_slice() {
            [operand] => Some(operand),
            _ => None,
        },
        _ => None,
    }
}
