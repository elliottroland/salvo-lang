//! A transitional listing of the union conversions and per-arm dispatches
//! the checker performs, written while the declared-tags work replaces them
//! with explicit conversion and `over` (UNION_TAGS.md). With
//! `SALVO_UT_LIST=<path>` set, the checker appends one tab-separated record
//! per site to `<path>`; unset, nothing is computed and nothing changes.
//!
//! A record is `list  file:line:col  kind  operand  arms  outcome  detail
//! text`, the last the node's source line. `list` is `widening`,
//! `collapse` or `dispatch`, one record per attempt, or `final`: a dispatch
//! the program's checked tables keep (outcome `kept`, written once at the
//! end of `check_program`), which tells a kept dispatch from one an
//! overload probe attempted and dropped. Records repeat when the checker
//! checks a node more than once (overload probes, dispatch copies); readers
//! deduplicate them.
//!
//! Removed when the conversions and dispatches it lists are gone: the
//! widening and collapse records with explicit union conversion, the
//! dispatch records with the dispatch machinery and the implicit fills.

use std::io::Write;
use std::path::PathBuf;
use std::sync::OnceLock;

use crate::types::{is_subtype, Ty};

fn target() -> Option<&'static PathBuf> {
    static TARGET: OnceLock<Option<PathBuf>> = OnceLock::new();
    TARGET.get_or_init(|| std::env::var_os("SALVO_UT_LIST").filter(|v| !v.is_empty()).map(PathBuf::from)).as_ref()
}

/// Whether the listing is on.
pub(crate) fn enabled() -> bool {
    target().is_some()
}

/// Where a record is about: the file's display name and the 1-based line
/// and column of the node's start, and whether the node is a per-arm copy
/// or a comptime copy (whose range is its template's).
#[derive(Clone, Debug)]
pub(crate) struct At {
    pub file: String,
    pub line: u32,
    pub col: u32,
    pub copy: bool,
    pub stamped: bool,
    /// The source line the node starts on, trimmed: what a reader matches
    /// to find a record of a program a test wrote under a generic name.
    pub text: String,
}

/// Appends one record. Each record is one `write` to a file opened for
/// appending, so concurrent test processes do not interleave lines.
pub(crate) fn record(list: &str, at: &At, kind: &str, operand: usize, arms: usize, outcome: &str, detail: &str) {
    let Some(path) = target() else { return };
    let marks = match (at.copy, at.stamped) {
        (true, true) => " [copy] [stamped]",
        (true, false) => " [copy]",
        (false, true) => " [stamped]",
        (false, false) => "",
    };
    let detail = detail.replace(['\t', '\n'], " ");
    let line = format!("{list}\t{}:{}:{}{marks}\t{kind}\t{operand}\t{arms}\t{outcome}\t{detail}\t{}\n", at.file, at.line, at.col, at.text);
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = f.write_all(line.as_bytes());
    }
}

/// The arms of a union a value has at run time, its qualifiers and literal
/// arms set aside: `None` for a type that is not a union of two or more.
fn union_arms(ty: &Ty) -> Option<Vec<Ty>> {
    match crate::literal::collapse_ty(ty.strip_quals()) {
        Ty::Union(arms) if arms.len() > 1 => Some(arms),
        _ => None,
    }
}

/// How many arms a union has at run time (1 for a type that is no union).
pub(crate) fn arm_count(ty: &Ty) -> usize {
    union_arms(ty).map_or(1, |arms| arms.len())
}

fn opaque(ty: &Ty) -> bool {
    matches!(ty.strip_quals(), Ty::Any | Ty::Unknown | Ty::Never | Ty::Var(_))
}

/// A union that fits a parameter that is not one only arm by arm: each arm
/// fits it, the union is not the parameter. A literal union into its base,
/// `Any`, `Unknown`, `Never` and a type variable are whole fits.
pub(crate) fn arm_wise_only(arg: &Ty, param: &Ty) -> bool {
    if opaque(arg) || opaque(param) || union_arms(param).is_some() || matches!(param.strip_quals(), Ty::Union(_)) {
        return false;
    }
    union_arms(arg).is_some() && is_subtype(arg.strip_quals(), param.strip_quals())
}

/// A union widened into a larger union: `Some("add-none")` when the only arm
/// added is `None` (`Json` into `Json?`), `Some("widen")` otherwise.
pub(crate) fn widening(arg: &Ty, param: &Ty) -> Option<&'static str> {
    if opaque(arg) || opaque(param) {
        return None;
    }
    let from = union_arms(arg)?;
    let to = match crate::literal::collapse_ty(param.strip_quals()) {
        Ty::Union(arms) => arms,
        _ => return None,
    };
    // A qualified group (`Err (A | B)`) that is one of the target's arms is
    // one value entering that arm.
    if to.contains(arg) || to.contains(&crate::literal::collapse_ty(arg)) {
        return None;
    }
    if to.len() <= from.len() || !is_subtype(arg, param) {
        return None;
    }
    let added: Vec<&Ty> = to.iter().filter(|t| !from.contains(t)).collect();
    Some(if !added.is_empty() && added.iter().all(|t| t.is_none_ty()) && to.len() == from.len() + 1 { "add-none" } else { "widen" })
}
