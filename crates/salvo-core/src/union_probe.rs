//! [union-model] A measurement hook for the last structural unions: with
//! `SALVO_UNION_PROBE=<file>` set, every construction of a structural
//! [`Ty::Union`] that is not a view of a named or free union (the views are
//! what [`Ty::union_view`] builds for its readers) is recorded once per
//! process, with the phase that built it, a kind naming the site, the type and
//! the program. Unset, each site costs one read of a `OnceLock`. The hook goes
//! with the variant.

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

use crate::types::Ty;

fn target() -> Option<&'static PathBuf> {
    static TARGET: OnceLock<Option<PathBuf>> = OnceLock::new();
    TARGET.get_or_init(|| std::env::var_os("SALVO_UNION_PROBE").map(PathBuf::from)).as_ref()
}

/// Which phase is building types on this thread.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Other,
    Check,
    Ir,
}

thread_local! {
    static PHASE: Cell<Phase> = const { Cell::new(Phase::Other) };
    static VIEWS: Cell<usize> = const { Cell::new(0) };
    static PROGRAM: RefCell<String> = const { RefCell::new(String::new()) };
    static PENDING: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// Sets the phase (and the program records name) until the guard drops.
pub struct PhaseGuard {
    phase: Phase,
    program: Option<String>,
}

impl PhaseGuard {
    pub fn enter(phase: Phase, program: &crate::Program) -> PhaseGuard {
        let program = target().map(|path| {
            // The program's own files, kept beside the records under a hash of their text, so a
            // record names the program that made it.
            let user: String = program.files.iter().filter(|f| !f.is_std).map(|f| format!("// FILE: {}\n{}\n", f.name, f.content)).collect();
            let mut h = std::collections::hash_map::DefaultHasher::new();
            std::hash::Hash::hash(&user, &mut h);
            let id = format!("{:016x}", std::hash::Hasher::finish(&h));
            let dir = path.with_extension("src");
            let file = dir.join(format!("{id}.sv"));
            if !file.exists() {
                let _ = std::fs::create_dir_all(&dir);
                let _ = std::fs::write(&file, &user);
            }
            PROGRAM.with(|p| p.replace(id))
        });
        PhaseGuard { phase: PHASE.with(|p| p.replace(phase)), program }
    }
}

impl Drop for PhaseGuard {
    fn drop(&mut self) {
        PHASE.with(|p| p.set(self.phase));
        if let Some(program) = self.program.take() {
            PROGRAM.with(|p| *p.borrow_mut() = program);
        }
    }
}

struct ViewGuard;

impl Drop for ViewGuard {
    fn drop(&mut self) {
        VIEWS.with(|v| v.set(v.get() - 1));
    }
}

/// Runs `f` as the building of a view: nothing it constructs is recorded.
pub fn in_view<R>(f: impl FnOnce() -> R) -> R {
    if target().is_none() {
        return f();
    }
    VIEWS.with(|v| v.set(v.get() + 1));
    let _guard = ViewGuard;
    f()
}

/// Records the structural union `ty`, built at the site `kind`.
pub fn site(kind: &str, ty: &Ty) {
    let Some(path) = target() else { return };
    if VIEWS.with(|v| v.get()) > 0 {
        return;
    }
    let phase = match PHASE.with(|p| p.get()) {
        Phase::Other => "other",
        Phase::Check => "check",
        Phase::Ir => "ir",
    };
    let text = in_view(|| ty.to_string());
    if let Ok(want) = std::env::var("SALVO_PROBE_BT") {
        if kind.contains(&want) {
            eprintln!("PROBE-BT {kind} {text}\n{}", std::backtrace::Backtrace::force_capture());
        }
    }
    let program = PROGRAM.with(|p| p.borrow().clone());
    let line = format!("{phase}\t{kind}\t{text}\t{program}");
    // A check's records wait for its end, which says whether the program checked clean.
    if phase == "check" {
        PENDING.with(|p| p.borrow_mut().push(line));
        return;
    }
    write_line(path, format!("{line}\t-"));
}

/// Writes the records of the check that just ended, each marked `clean` or `errors`.
pub fn finish(clean: bool) {
    let Some(path) = target() else { return };
    let lines = PENDING.with(|p| std::mem::take(&mut *p.borrow_mut()));
    let mark = if clean { "clean" } else { "errors" };
    for line in lines {
        write_line(path, format!("{line}\t{mark}"));
    }
}

fn write_line(path: &PathBuf, line: String) {
    static SEEN: Mutex<Option<HashSet<String>>> = Mutex::new(None);
    if !SEEN.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashSet::new).insert(line.clone()) {
        return;
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{line}");
    }
}

/// [`site`], returning the type: `probe::built("join", Ty::Union(arms))`.
pub fn built(kind: &str, ty: Ty) -> Ty {
    site(kind, &ty);
    ty
}

/// [`built`], the kind being the source location of the caller of the union constructor.
pub fn built_at(at: &std::panic::Location<'_>, ty: Ty) -> Ty {
    if target().is_some() {
        site(&format!("{}:{}", at.file(), at.line()), &ty);
    }
    ty
}
