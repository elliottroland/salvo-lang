//! [error-trace] The IR's facts about where a failure is recorded and whose trace a throw
//! extends: the elements' text, and the pass that binds the trace a narrowing reads.
//!
//! The builder writes what the program says: a `Throw` whose message is the removed arm of a
//! pick (`r ?: throw(_)`) *continues* the trace of that arm's `Result` and one with
//! `cause = r` starts a trace under `r`'s [error-trace-continue] [error-trace-cause]. Both name
//! a place or a local at first; [`bind_traces`] then resolves each to the narrowing that
//! selected the `Err` arm of the `Result` and gives that narrowing the local holding the
//! trace it carried at that moment [error-trace-store], so a throw after the arm moved the
//! payload out still reads a trace.

use std::collections::HashMap;

use super::nodes::*;

/// [error-trace-element] The full name of the function `f` of the module `module`, as an
/// element's `in` shows it: `module/path/name`. A test's body is `test "name"`.
pub fn fn_label(module: &crate::ModulePath, siblings: &[salvo_syntax::ast::Item], f: &salvo_syntax::ast::FnDecl) -> String {
    use salvo_syntax::ast::Item;
    if salvo_syntax::desugar::is_test_body_fn(f) {
        // The run fn is the body fn's name without its `body_`, and holds the test's name.
        let run = f.name.name.strip_suffix("body_").unwrap_or(&f.name.name);
        let named = siblings.iter().find_map(|i| match i {
            Item::Fn(g) if g.name.name == run => g.stamped.as_ref().map(|s| s.at_type.clone()),
            _ => None,
        });
        if let Some(name) = named {
            return format!("test \"{name}\"");
        }
    }
    format!("{}/{}", module.slashed(), f.name.name)
}

/// The key of the union a type is an instance of, when it is std's `Result`.
pub(crate) fn result_key(ty: &Ty) -> Option<String> {
    match ty.strip_quals() {
        Ty::Subset { ceiling, .. } if crate::typekey::plain(&ceiling.info.key) == salvo_syntax::known::RESULT_TYPE => Some(ceiling.info.key.clone()),
        Ty::Inst { key, .. } if crate::typekey::plain(key) == salvo_syntax::known::RESULT_TYPE => Some(key.clone()),
        _ => None,
    }
}

/// [error-trace-returned] Whether `ty` is std's `Result` itself: not an optional of one (a `Result`
/// type with a `None` arm of its own beside its arguments), a free union or a type variable.
pub(crate) fn is_plain_result(ty: &Ty) -> bool {
    match ty.strip_quals() {
        Ty::Subset { ceiling, .. } => crate::typekey::plain(&ceiling.info.key) == salvo_syntax::known::RESULT_TYPE,
        Ty::Inst { key, args, view } => crate::typekey::plain(key) == salvo_syntax::known::RESULT_TYPE && (!view.has_none_arm() || args.iter().any(Ty::is_none_ty)),
        _ => false,
    }
}

/// One narrowing in scope.
#[derive(Clone)]
struct Scoped {
    id: NodeId,
    local: Local,
    from: Place,
    from_ty: Ty,
    because: Justification,
    trace: Option<Local>,
    /// The place the narrowing was made from still holds what it selected: nothing assigned it
    /// since. A binder that read the trace already (`__restN_`) keeps meaning it either way.
    live: bool,
}

/// What the pass has seen of the tests the narrowings are justified by, and the traces it asks
/// the narrowings to bind.
#[derive(Default)]
struct State {
    env: Vec<Scoped>,
    /// Each `Test` expression met, by its node: the arm test.
    tests: HashMap<NodeId, ArmTest>,
    /// Each `Switch` met: the tests of its arms, in order.
    switches: HashMap<NodeId, Vec<ArmTest>>,
    /// Each `Branch` met: the tests (by node, with their subject) of each arm's condition.
    branches: HashMap<NodeId, Vec<Vec<NodeId>>>,
    /// The subject place of each `Test` met.
    subjects: HashMap<NodeId, Option<Place>>,
    wanted: HashMap<NodeId, Local>,
    /// The places the aliases in scope name: a write through an alias is a write of its place.
    aliases: HashMap<Local, Place>,
    /// The lambdas being walked, innermost last: where the narrowings in scope end when each began
    /// (`env.len()`), and the trace locals its body reads that a narrowing outside it bound.
    lambdas: Vec<(usize, Vec<Local>)>,
}

/// The arm of `Result` (`Ok` is 0, `Err` is 1) a test selects when it holds.
fn arm_of(t: &ArmTest) -> Option<usize> {
    match t {
        ArmTest::Arm(i) => Some(*i),
        ArmTest::Arms(v) if v.len() == 1 => Some(v[0]),
        _ => None,
    }
}

impl State {
    /// An assignment to `written`: the narrowings of that place, of a place inside it and of one
    /// it is inside no longer say what it holds.
    fn forget(&mut self, written: &Place) {
        let through;
        let written = match self.aliases.get(&written.root) {
            Some(place) => {
                through = Place { root: place.root.clone(), steps: place.steps.iter().cloned().chain(written.steps.iter().cloned()).collect() };
                &through
            }
            None => written,
        };
        let prefix = |a: &Place, b: &Place| a.root == b.root && a.steps.len() <= b.steps.len() && a.steps.iter().zip(&b.steps).all(|(x, y)| same_step(x, y));
        for n in &mut self.env {
            if prefix(written, &n.from) || prefix(&n.from, written) {
                n.live = false;
            }
        }
    }

    /// A throw reads the trace of the narrowing at `env[at]`: every lambda being walked that began
    /// after it reads a trace bound outside it.
    fn captured(&mut self, at: usize, t: &Local) {
        for (began, read) in &mut self.lambdas {
            if *began > at && !read.contains(t) {
                read.push(t.clone());
            }
        }
    }

    /// The runtime arm of the `Result` the narrowing `n` holds, as far as the tests that justify
    /// it say.
    fn arm_selected(&self, n: &Scoped) -> Option<usize> {
        match n.because {
            Justification::Held { arm, .. } => Some(arm),
            Justification::Test { test } => self.tests.get(&test).and_then(arm_of),
            Justification::Arm { switch, arm } => {
                let tests = self.switches.get(&switch)?;
                match tests.get(arm)? {
                    ArmTest::Else => {
                        // What the arms before it did not take: one arm left of two.
                        let taken: Vec<usize> = tests[..arm].iter().filter_map(arm_of).collect();
                        (taken.len() == 1).then(|| 1 - taken[0]).filter(|i| *i <= 1)
                    }
                    t => arm_of(t),
                }
            }
            Justification::Cond { branch, arm } => self.cond_test(&n.from, branch, arm).and_then(|t| arm_of(&t)),
            Justification::After { branch, arm } => self.cond_test(&n.from, branch, arm).and_then(|t| arm_of(&t)).map(|i| 1 - i).filter(|i| *i <= 1),
            _ => None,
        }
    }

    /// The test of the subject `from` in the condition of arm `arm` of `branch`.
    fn cond_test(&self, from: &Place, branch: NodeId, arm: usize) -> Option<ArmTest> {
        self.branches.get(&branch)?.get(arm)?.iter().find_map(|id| {
            let subject = self.subjects.get(id)?.as_ref()?;
            same_place(subject, from).then(|| self.tests.get(id).cloned()).flatten()
        })
    }

    /// Whether the narrowing `n` selected the `Err` arm of a `Result`.
    fn selects_err(&self, n: &Scoped) -> bool {
        result_key(&n.from_ty).is_some() && self.arm_selected(n) == Some(1)
    }
}

/// [error-trace-store] Resolves every provisional trace source of the throws in `body` and
/// binds the traces the narrowings read.
pub fn bind_traces(body: &mut Block) {
    let mut st = State::default();
    pass_block(body, &mut st);
    if !st.wanted.is_empty() {
        set_traces(body, &st.wanted);
    }
}

fn pass_block(b: &mut Block, st: &mut State) {
    let base = st.env.len();
    for s in &mut b.stmts {
        match s {
            Stmt::Narrow { id, local, from, from_ty, because, trace, .. } => {
                st.env.push(Scoped { id: *id, local: local.clone(), from: from.clone(), from_ty: from_ty.clone(), because: *because, trace: trace.clone(), live: true })
            }
            Stmt::Loop { body, .. } => pass_loop(body, st),
            Stmt::ForEach { iterable, body, .. } => {
                pass_expr(iterable, st);
                pass_loop(body, st);
            }
            Stmt::Let { value, .. } => pass_expr(value, st),
            Stmt::Assign { place, value } => {
                pass_place(place, st);
                pass_expr(value, st);
                // What the narrowing of the assigned place selected is no longer what it holds.
                st.forget(place);
            }
            Stmt::Expr(e) | Stmt::Return(Some(e), _) => pass_expr(e, st),
            Stmt::Alias { local, place, .. } => {
                pass_place(place, st);
                st.aliases.insert(local.clone(), place.clone());
            }
            Stmt::Retype { from: place, .. } | Stmt::Unpack { from: place, .. } => pass_place(place, st),
            Stmt::Return(None, _) | Stmt::Break | Stmt::Continue | Stmt::Obligation(_) => {}
        }
    }
    if let Some(v) = &mut b.value {
        pass_expr(v, st);
    }
    st.env.truncate(base);
}

/// A loop body runs again after it assigns: what it assigns anywhere in it is not what a
/// narrowing before the loop selected, from its first statement on.
fn pass_loop(body: &mut Block, st: &mut State) {
    let mut written: Vec<Place> = Vec::new();
    super::walk::block_stmt_lists_mut(body, &mut |stmts| {
        for s in stmts.iter() {
            if let Stmt::Assign { place, .. } = s {
                written.push(place.clone());
            }
        }
    });
    for p in &written {
        st.forget(p);
    }
    pass_block(body, st);
}

fn pass_place(p: &mut Place, st: &mut State) {
    for s in &mut p.steps {
        if let Step::Index(e) = s {
            pass_expr(e, st);
        }
    }
}

/// An argument of a call. One handed over writable (`Mut`) may be written by the callee: what a
/// narrowing selected of the place is not known after the call.
fn pass_arg(a: &mut Expr, st: &mut State) {
    pass_expr(a, st);
    if a.ty.is_mut() {
        if let ExprKind::Read { place, .. } = &a.through_arm().kind {
            let place = place.clone();
            st.forget(&place);
        }
    }
}

/// The nodes of the `Test`s a condition is made of (through `&&`).
fn cond_tests(c: &Expr, out: &mut Vec<NodeId>) {
    match &c.kind {
        ExprKind::Test { id, .. } => out.push(*id),
        ExprKind::Op { op: Op::And, args } => args.iter().for_each(|a| cond_tests(a, out)),
        _ => {}
    }
}

fn pass_expr(e: &mut Expr, st: &mut State) {
    // [error-trace-store] A `Result` rebuilt from a narrowed `Err` carries the trace the narrowing
    // bound; with no `Err` narrowing behind it, the rebuild is a plain value.
    if matches!(e.kind, ExprKind::CarryTrace { .. }) {
        let ExprKind::CarryTrace { mut value, source } = std::mem::replace(&mut e.kind, ExprKind::Unit) else { unreachable!("matched above") };
        pass_expr(&mut value, st);
        let bound = match &source {
            TraceSource::Local(l) => first_err_narrow(st, l).map(|(at, n)| {
                let t = trace_local(&n, &mut st.wanted);
                st.captured(at, &t);
                t
            }),
            TraceSource::Place(_) => None,
        };
        match bound {
            Some(t) => e.kind = ExprKind::CarryTrace { value, source: TraceSource::Local(t) },
            None => *e = *value,
        }
        return;
    }
    match &mut e.kind {
        ExprKind::Throw { origin, cause, site, message } => {
            pass_expr(message, st);
            // A continuation names the local the pick bound: the trace of the narrowing that
            // bound it, or, when that is no `Result`'s `Err` arm, a new trace.
            if let ThrowOrigin::Continue(TraceSource::Local(l)) = origin {
                match first_err_narrow(st, l) {
                    Some((at, n)) => {
                        let t = trace_local(&n, &mut st.wanted);
                        st.captured(at, &t);
                        *origin = ThrowOrigin::Continue(TraceSource::Local(t));
                        if let Some(h) = site {
                            h.kind = HopKind::Rethrown;
                        }
                    }
                    None => {
                        *origin = ThrowOrigin::Fresh;
                        if let Some(h) = site {
                            h.kind = HopKind::Thrown;
                        }
                    }
                }
            }
            // A `cause` in the arm that narrowed its place reads the narrowing's binding.
            if let Some(TraceSource::Place(p)) = cause {
                if let Some(at) = st.env.iter().rposition(|n| n.live && same_place(&n.from, p) && st.selects_err(n)) {
                    let t = trace_local(&st.env[at].clone(), &mut st.wanted);
                    st.captured(at, &t);
                    *cause = Some(TraceSource::Local(t));
                }
            }
            return;
        }
        ExprKind::Test { id, subject, test } => {
            st.tests.insert(*id, test.clone());
            let place = match &subject.through_arm().kind {
                ExprKind::Read { place, .. } => Some(place.clone()),
                _ => None,
            };
            st.subjects.insert(*id, place);
            pass_expr(subject, st);
            return;
        }
        ExprKind::Switch { id, subject, arms } => {
            st.switches.insert(*id, arms.iter().map(|a| a.test.clone()).collect());
            pass_expr(subject, st);
            for a in arms {
                pass_block(&mut a.body, st);
            }
            return;
        }
        ExprKind::Branch { id, arms, otherwise } => {
            let mut conds = Vec::new();
            for (c, b) in arms.iter_mut() {
                pass_expr(c, st);
                let mut ids = Vec::new();
                cond_tests(c, &mut ids);
                conds.push(ids);
                st.branches.insert(*id, conds.clone());
                pass_block(b, st);
            }
            if let Some(o) = otherwise {
                pass_block(o, st);
            }
            return;
        }
        _ => {}
    }
    match &mut e.kind {
        ExprKind::Read { place, .. } => pass_place(place, st),
        ExprKind::Call { args, .. } | ExprKind::SelfSend { args, .. } | ExprKind::OwnCall { args, .. } => args.iter_mut().for_each(|a| pass_arg(a, st)),
        ExprKind::Op { args, .. } => args.iter_mut().for_each(|a| pass_expr(a, st)),
        ExprKind::Tuple(xs) | ExprKind::List(xs) | ExprKind::Array(xs) | ExprKind::Concat(xs) => xs.iter_mut().for_each(|a| pass_expr(a, st)),
        ExprKind::MemberCall { instance, args, .. } | ExprKind::HandlerCall { instance, args, .. } => {
            pass_arg(instance, st);
            args.iter_mut().for_each(|a| pass_arg(a, st));
        }
        ExprKind::Send { addr, args, .. } => {
            pass_expr(addr, st);
            args.iter_mut().for_each(|a| pass_arg(a, st));
        }
        ExprKind::Construct { fields } => fields.iter_mut().for_each(|(_, v)| pass_expr(v, st)),
        ExprKind::MakeUnion { value, .. }
        | ExprKind::Rewrap { value, .. }
        | ExprKind::DropMut { value }
        | ExprKind::IntoMut { value }
        | ExprKind::UnwrapArm { value, .. }
        | ExprKind::WrapArm { value, .. }
        | ExprKind::Held { value, .. }
        | ExprKind::Present { value }
        | ExprKind::CarryTrace { value, .. } | ExprKind::Returned { value, .. }
        | ExprKind::BorrowAs { value, .. }
        | ExprKind::Widen { value }
        | ExprKind::Spread { value }
        | ExprKind::AddrInstance { addr: value }
        | ExprKind::Handle { instance: value } => pass_expr(value, st),
        ExprKind::Lambda { body, captures, .. } => {
            st.lambdas.push((st.env.len(), Vec::new()));
            pass_block(body, st);
            // A trace a narrowing outside the lambda bound is captured as any local it reads is.
            let (_, read) = st.lambdas.pop().unwrap_or_default();
            for t in read {
                if !captures.iter().any(|c| c.local == t) {
                    captures.push(Capture { local: t, consumed: false, mutable: false });
                }
            }
        }
        ExprKind::Try { body, .. } | ExprKind::WaitFor { body, .. } => pass_block(body, st),
        ExprKind::Assert { cond, message, .. } => {
            pass_expr(cond, st);
            if let Some(m) = message {
                pass_expr(m, st);
            }
        }
        ExprKind::Unreachable { message: Some(m), .. } => pass_expr(m, st),
        ExprKind::Spawn { handler, deps, pool, join, .. } => {
            pass_expr(handler, st);
            deps.iter_mut().for_each(|d| pass_expr(d, st));
            for x in pool.iter_mut().chain(join.iter_mut()) {
                pass_expr(x, st);
            }
        }
        ExprKind::ReplyTo { captures, pool, .. } => {
            captures.iter_mut().for_each(|c| pass_expr(c, st));
            if let Some(p) = pool {
                pass_expr(p, st);
            }
        }
        ExprKind::Branch { .. }
        | ExprKind::Switch { .. }
        | ExprKind::Test { .. }
        | ExprKind::Throw { .. }
        | ExprKind::Int(_)
        | ExprKind::Long(_)
        | ExprKind::Float(_)
        | ExprKind::Double(_)
        | ExprKind::Bool(_)
        | ExprKind::Char(_)
        | ExprKind::Str(_)
        | ExprKind::Unit
        | ExprKind::MakeNone
        | ExprKind::FnValue(_)
        | ExprKind::SelfAddr
        | ExprKind::Unsupported(_)
        | ExprKind::ProjProbe(_)
        | ExprKind::Unreachable { message: None, .. } => {}
    }
}

/// [error-trace-store] The narrowing of a `Result`'s `Err` arm that binds `local`, followed back
/// through the narrowings that bound the one it was read from (an arm held first, then
/// unwrapped) to the one made from the `Result` itself.
fn first_err_narrow(st: &State, local: &Local) -> Option<(usize, Scoped)> {
    let mut at = local.clone();
    for _ in 0..8 {
        let i = st.env.iter().rposition(|n| n.local == at)?;
        let n = &st.env[i];
        if result_key(&n.from_ty).is_some() {
            return st.selects_err(n).then(|| (i, n.clone()));
        }
        if !n.from.steps.is_empty() {
            return None;
        }
        at = n.from.root.clone();
    }
    None
}

/// The local the narrowing `n`'s trace is bound to, made once per narrowing.
fn trace_local(n: &Scoped, wanted: &mut HashMap<NodeId, Local>) -> Local {
    if let Some(t) = &n.trace {
        return t.clone();
    }
    wanted.entry(n.id).or_insert_with(|| Local(salvo_syntax::generated_name(&format!("__trace{}", n.id.0)))).clone()
}

/// Whether two steps are one step: the same field or tuple position, never an index (two
/// reads of `xs[i]` may differ).
fn same_step(a: &Step, b: &Step) -> bool {
    match (a, b) {
        (Step::Field(x), Step::Field(y)) => x == y,
        (Step::Tuple(x), Step::Tuple(y)) => x == y,
        _ => false,
    }
}

/// Whether two places are one place: the same root and the same steps, none an index.
fn same_place(a: &Place, b: &Place) -> bool {
    a.root == b.root && a.steps.len() == b.steps.len() && a.steps.iter().zip(&b.steps).all(|(x, y)| same_step(x, y))
}

fn set_traces(b: &mut Block, wanted: &HashMap<NodeId, Local>) {
    super::walk::block_stmt_lists_mut(b, &mut |stmts| {
        for s in stmts.iter_mut() {
            if let Stmt::Narrow { id, trace, .. } = s {
                if let Some(t) = wanted.get(id) {
                    *trace = Some(t.clone());
                }
            }
        }
    });
}
