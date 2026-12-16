//! The view listing hook of the named-unions build (NAMED_UNIONS_BUILD.md,
//! N23b slice b1; removed in N23c): with `SALVO_NU_VIEW=<file>` set, the
//! checker appends one tab-separated line per read, write, move, re-type and
//! test that the view reading of a narrowed one-arm name decides, and
//! `tools/nu_view_report.py` turns the lines into `notes/NU-N23-sites-*.txt`.
//! With the variable unset (the default) nothing here runs.
//!
//! A line is `kind ctx file:line:col hash name arm detail`:
//!
//! - `P` a read of a narrowed one-arm name that takes its payload; `detail`
//!   is `check.rs:<line>`, the `record_unwrap_arm` call that took it, which
//!   the report names by its enclosing function (the site kind: operand,
//!   argument, field read, dot call, ...).
//! - `PX` the same for a one-arm value that is no narrowed name (a written
//!   `Verdict.Good` parameter): reported, not part of the sweep.
//! - `B` a call whose candidates take the narrowed name as its payload and
//!   as the union or arm; `B!` where the old pick differs from the pick of
//!   the same site read as the written arm; `U` a narrowed name passed as the
//!   union because no candidate takes its payload.
//! - `W` a write through a view (a move out of one is a `P`), `L` a `let` of one,
//!   `R` a re-type (`:: -Tag`, `:: U.Tag`, ...), `PU` a test on a one-arm
//!   subset whose payload is a union, `Q` a prefix-chain test, `K` a `?:`,
//!   `?.` or `?>` whose kept side is a view, `O` an `over` leaf.
//!
//! `SALVO_NU_VIEW_REFUSE=1` (on its own, no listing file needed) turns every
//! `P` into a diagnostic (`union-narrow-view:payload-read`).

use std::collections::HashSet;
use std::io::Write;
use std::sync::{Mutex, OnceLock};

use salvo_syntax::span::Span;

use crate::nu_list::Cx;

fn target() -> Option<&'static std::path::PathBuf> {
    static TARGET: OnceLock<Option<std::path::PathBuf>> = OnceLock::new();
    TARGET.get_or_init(|| std::env::var_os("SALVO_NU_VIEW").filter(|v| !v.is_empty()).map(Into::into)).as_ref()
}

/// Whether the listing hook is on.
pub fn enabled() -> bool {
    target().is_some()
}

/// Whether every payload read of a narrowed name is a diagnostic (`SALVO_NU_VIEW_REFUSE`, a switch of its own).
pub fn refuse() -> bool {
    static REFUSE: OnceLock<bool> = OnceLock::new();
    *REFUSE.get_or_init(|| std::env::var_os("SALVO_NU_VIEW_REFUSE").is_some_and(|v| !v.is_empty() && v != "0"))
}

fn write_line(line: String) {
    static OUT: Mutex<Option<(std::fs::File, HashSet<String>)>> = Mutex::new(None);
    let Some(path) = target() else { return };
    let mut guard = OUT.lock().unwrap_or_else(|e| e.into_inner());
    if guard.is_none() {
        let file = std::fs::OpenOptions::new().create(true).append(true).open(path).expect("SALVO_NU_VIEW: cannot open the listing file");
        *guard = Some((file, HashSet::new()));
    }
    let (file, seen) = guard.as_mut().unwrap();
    if seen.insert(line.clone()) {
        let _ = file.write_all(format!("{line}\n").as_bytes());
    }
}

/// Appends one record.
pub fn record(cx: &Cx, kind: &str, span: Span, name: &str, arm: &str, detail: &str) {
    if !enabled() {
        return;
    }
    let clean = |s: &str| s.replace(['\t', '\n'], " ");
    write_line(format!(
        "{kind}\t{}\t{}\t{}\t{}\t{}\t{}",
        crate::nu_list::ctx_of(cx),
        crate::nu_list::place(cx, span),
        crate::nu_list::content_hash(cx),
        clean(name),
        clean(arm),
        clean(detail)
    ));
}
