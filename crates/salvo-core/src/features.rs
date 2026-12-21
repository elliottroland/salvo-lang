//! Runtime features [runtime-features]: which backend-neutral runtime
//! services a program's emitted modules need, decided from the declarations
//! and the checker's tables rather than from what an emitter happened to
//! synthesize.
//!
//! The features are an over-approximation by design: a feature too many
//! ships a runtime file nothing calls (wasteful), one too few leaves an
//! emitted call with nothing to bind to (broken).

use std::collections::HashSet;
use crate::types::UnionForm;

use salvo_syntax::ast::{Item, Module};
use salvo_syntax::known;

use crate::check::Checked;
use crate::program::Symbols;

/// The neutral runtime services, by what they are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RuntimeFeatures {
    /// The actor scheduler: an actor effect, a handler of one, or a
    /// spawn, send, reply or wait.
    pub scheduler: bool,
    /// The wire codecs: a message protocol or a struct with a wire form.
    pub wire: bool,
    /// [cli-args] The process's command-line arguments: a `use` of the
    /// `HostArgs` handler, or a reference to the `Args` effect. On the JVM
    /// this decides whether the emitted `main` captures its argument array.
    pub args: bool,
}

impl RuntimeFeatures {
    /// [time-timer] The scheduler's deadline thread and the wire's reply
    /// codecs read the clock, so time travels with either.
    pub fn time(&self) -> bool {
        self.scheduler || self.wire
    }

    pub fn or(&mut self, other: RuntimeFeatures) {
        self.scheduler |= other.scheduler;
        self.wire |= other.wire;
        self.args |= other.args;
    }
}

/// What one module needs. `emitted` says whether the backend emits an item:
/// a platform-ABI build keeps only the declarations the host needs
/// [platform-abi], and then no fn body is emitted either (`abi`).
pub fn module_features(
    symbols: &Symbols<'_>,
    checked: &Checked,
    file_idx: usize,
    ast: &Module,
    abi: bool,
    emitted: impl Fn(&Item) -> bool,
) -> RuntimeFeatures {
    let mut f = RuntimeFeatures::default();
    let env = crate::wire::DeclEnv::new(symbols, &checked.written_types);
    for item in ast.items.iter().filter(|i| emitted(i)) {
        match item {
            Item::Effect(e) if e.fns.iter().any(|m| m.is_send) => {
                f.scheduler = true;
                if crate::effect_has_wire_form(&env, e) {
                    f.wire = true;
                }
            }
            Item::Handler(h) => {
                let mut names: HashSet<&str> = HashSet::new();
                for of in &h.of {
                    crate::reach::type_names(of, &mut names);
                }
                if names
                    .iter()
                    .any(|n| symbols.effects.get(n).is_some_and(|e| e.fns.iter().any(|m| m.is_send)))
                {
                    f.scheduler = true;
                }
            }
            Item::Struct(s) if crate::struct_has_wire_form(&env, s) => f.wire = true,
            _ => {}
        }
    }
    if abi {
        return f;
    }
    // The scheduler's own handle types and constructors: an
    // `Eff`, `Pool` or `Reply` named anywhere in the module, or a `pool` /
    // `thread` intrinsic. A `Reply` also carries the wire.
    let refs = crate::reach::used_names(ast);
    let mut tys: HashSet<String> = HashSet::new();
    for (k, t) in checked.expr_ty.iter() {
        if k.file() == file_idx {
            ty_root_names(t, &mut tys);
        }
    }
    let named = |n: &str| refs.contains(n) || tys.contains(n);
    // [effect-eff-handle] An `Eff` (the internal handle type) needs the scheduler
    // only when it wraps an **actor** effect — an actor address is a scheduler
    // index. A plain-effect handle (`eff[Clock]`, a monitor) is just an
    // `Arc<Mutex>` and needs no scheduler, so a program that only hands plain
    // handles around is not forced onto the runtime.
    let mut addr_of_actor = false;
    for (k, t) in checked.expr_ty.iter() {
        if k.file() == file_idx && ty_has_actor_addr(t, symbols) {
            addr_of_actor = true;
            break;
        }
    }
    if addr_of_actor || named("Pool") || named("Reply") || refs.contains(known::POOL_FN) || refs.contains(known::POOL_WITH_SINK_FN) || refs.contains("thread") {
        f.scheduler = true;
    }
    if named("Reply") {
        f.wire = true;
    }
    // [cli-args] argv travels with a `use` of the host handler or any mention
    // of the effect — an over-approximation, so a program that names `Args`
    // without calling `args()` still captures the arguments on the JVM.
    if named(known::HOST_ARGS_HANDLER) || named(known::ARGS_EFFECT) {
        f.args = true;
    }
    let mine = |k: &&crate::check::Key| k.file() == file_idx;
    if spawns_or_binds_addr(checked, file_idx, ast)
        || checked.calls.iter().any(|(k, c)| mine(&k) && matches!(c.callee, crate::check::Callee::Send { .. } | crate::check::Callee::OwnSend { .. }))
        || checked.replyto_targets.iter().any(|(k, t)| mine(&k) && match t {
            crate::check::ReplyTarget::Member(_) => true,
            crate::check::ReplyTarget::Task(_) => checked.effects_passed.contains_key(k),
        })
        || checked.actor_gates.iter().any(|(_, k)| k.file() == file_idx)
        || checked.waitfor_sites.iter().any(|(_, k)| k.file() == file_idx)
        || checked.actor_sends.iter().any(|(_, _, k)| k.file() == file_idx)
        || checked.task_sends.iter().any(|(_, _, k)| k.file() == file_idx)
        || checked.handler_constructs.iter().any(|(_, _, k)| k.file() == file_idx)
    {
        f.scheduler = true;
    }
    f
}

/// [actor-spawn] [actor-use-addr] Whether the module spawns, or binds an
/// existing handle with `use addr` — a `use` that puts handles in scope
/// without constructing anything, over a single handle rather than a tuple
/// of them. Either is a scheduler operation.
fn spawns_or_binds_addr(checked: &Checked, file_idx: usize, ast: &Module) -> bool {
    use salvo_syntax::ast::{Expr, Stmt};
    use salvo_syntax::span::Span;
    struct Find<'c> {
        checked: &'c Checked,
        file: usize,
        found: bool,
    }
    impl Find<'_> {
        fn bind(&mut self, handler: &Expr, span: Span) {
            let key = self.checked.key_at(self.file, span);
            if self.checked.handles.contains_key(&key)
                && !self.checked.constructions.contains_key(&key)
                && !matches!(
                    self.checked.expr_ty.get(&self.checked.key_at(self.file, handler.span())).map(Ty::strip_quals),
                    Some(Ty::Tuple(_))
                )
            {
                self.found = true;
            }
        }
    }
    use crate::types::Ty;
    impl salvo_syntax::visit::Visitor for Find<'_> {
        fn visit_expr(&mut self, e: &Expr) {
            match e {
                Expr::Spawn { .. } => self.found = true,
                Expr::Use { handler, span, .. } => self.bind(handler, *span),
                _ => {}
            }
        }
        fn visit_stmt(&mut self, s: &Stmt) {
            if let Stmt::Use { handler, span, .. } = s {
                self.bind(handler, *span);
            }
        }
    }
    let mut v = Find { checked, file: file_idx, found: false };
    for u in &ast.uses {
        v.bind(&u.handler, u.span);
    }
    crate::check_cache::walk_module(&mut v, ast);
    v.found
}

/// [effect-eff-handle] Whether a type contains an `Eff<E>` handle whose effect `E`
/// is an **actor** effect — the handle that is a scheduler index and needs the
/// runtime. A plain-effect handle (a monitor) does not.
fn ty_has_actor_addr(t: &crate::types::Ty, symbols: &crate::Symbols) -> bool {
    use crate::types::Ty;
    match t.walk_form() {
        UnionForm::One(Ty::Named { name, args, .. }) => {
            if crate::typekey::plain(name) == "Eff" {
                if let Some(arg) = args.first() {
                    if let Ty::Named { name: e, .. } = arg.strip_quals() {
                        if symbols.effects.get(e.as_str()).is_some_and(|d| d.is_actor) {
                            return true;
                        }
                    }
                }
            }
            args.iter().any(|a| ty_has_actor_addr(a, symbols))
        }
        UnionForm::One(Ty::Qualified { base, .. }) => ty_has_actor_addr(base, symbols),
        UnionForm::Arms(v) | UnionForm::One(Ty::Tuple(v)) => v.iter().any(|a| ty_has_actor_addr(a, symbols)),
        UnionForm::One(Ty::Array(b)) => ty_has_actor_addr(b, symbols),
        UnionForm::One(Ty::Fn { params, ret, .. }) => {
            params.iter().any(|a| ty_has_actor_addr(a, symbols)) || ty_has_actor_addr(ret, symbols)
        }
        UnionForm::One(Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. }) => false,
        _ => false,
    }
}

fn ty_root_names(t: &crate::types::Ty, out: &mut HashSet<String>) {
    use crate::types::Ty;
    match t.walk_form() {
        UnionForm::One(Ty::Named { name, args, .. }) => {
            out.insert(crate::typekey::plain(name).to_string());
            args.iter().for_each(|a| ty_root_names(a, out));
        }
        UnionForm::One(Ty::Qualified { base, .. }) => ty_root_names(base, out),
        UnionForm::Arms(v) | UnionForm::One(Ty::Tuple(v)) => v.iter().for_each(|a| ty_root_names(a, out)),
        UnionForm::One(Ty::Array(b)) => ty_root_names(b, out),
        UnionForm::One(Ty::Fn { params, ret, .. }) => {
            params.iter().for_each(|a| ty_root_names(a, out));
            ty_root_names(ret, out);
        }
        UnionForm::One(Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. }) => {}
        _ => {}
    }
}

/// Temporary verification: append a mismatch to the file named by
/// `SALVO_FEATURE_DIFF`.
pub fn report(msg: &str) {
    use std::io::Write;
    if let Ok(path) = std::env::var("SALVO_FEATURE_DIFF") {
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            let _ = writeln!(f, "{msg}");
        }
    }
}
