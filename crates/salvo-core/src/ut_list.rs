//! A transitional listing of the per-arm dispatches the checker performs,
//! written while the declared-tags work replaces them with `over`
//! (UNION_TAGS.md). With `SALVO_UT_LIST=<path>` set, the checker appends
//! one tab-separated record per site to `<path>`; unset, nothing is computed
//! and nothing changes.
//!
//! A record is `list  file:line:col  kind  operand  arms  outcome  detail
//! text`, the last the node's source line. `list` is `dispatch`, one
//! record per attempt, or `final`: a dispatch the program's checked tables
//! keep (outcome `kept`, written once at the
//! end of `check_program`), which tells a kept dispatch from one an
//! overload probe attempted and dropped. Records repeat when the checker
//! checks a node more than once (overload probes, dispatch copies); readers
//! deduplicate them.
//!
//! Removed when the dispatches it lists are gone: with the dispatch
//! machinery and the implicit fills.

use std::io::Write;
use std::path::PathBuf;
use std::sync::OnceLock;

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
