//! Fn bodies: statements, places, reads and the narrowing bindings
//! (IR record §3, §5). Expressions are in `exprs.rs`.

use std::collections::{HashMap, HashSet};

use crate::types::{same_repr, Ty};
use crate::types::UnionForm;
use crate::DeclId;
use salvo_syntax::ast::{self, Expr as AExpr, Pattern, Stmt as AStmt};
use salvo_syntax::messages::{self, Message};
use salvo_syntax::Span;

use super::{unsupported, Ctx};
use crate::ir::*;

mod exprs;

/// A name in scope: the local it reads as, and that local's type.
#[derive(Clone)]
pub(crate) struct Bound {
    pub local: Local,
    pub ty: Ty,
    /// The local owns its value (a `let`, a moved parameter): a read in a
    /// consuming position moves it. A lent parameter's read never does.
    pub owned: bool,
}

pub struct Lower<'a, 'p> {
    pub(crate) ctx: &'a Ctx<'p>,
    pub(crate) file_idx: usize,
    /// The declaration whose code this lowers (a fn, a qualifier's fn, a
    /// handler's member), when it is one: what its body's facts are keyed
    /// by [node-id].
    pub(crate) decl: Option<DeclId>,
    pub(crate) scopes: Vec<HashMap<String, Bound>>,
    /// Inside a handler member: the handler's constructor parameters and
    /// state fields, in scope as locals.
    pub self_fields: Vec<(String, Ty)>,
    /// The effect instances in scope, innermost last: effect parameters,
    /// `use` bindings, a handler's dependencies — each under the instance
    /// the checker names it by [effect-instance], its type erased.
    pub effect_env: Vec<(crate::check::Instance, Local)>,
    /// [implicit-param] the enclosing fn's implicits by resolution name.
    pub implicit_locals: HashMap<String, Local>,
    pub in_handler: Option<String>,
    next_id: u32,
    fresh: u32,
    errors: Vec<String>,
    /// Statements to put in front of the one being lowered (narrowing
    /// bindings justified by an earlier branch).
    pending: Vec<Stmt>,
    /// The last branch or switch at the current block level, which justifies
    /// a narrowing after it.
    last_branch: Option<NodeId>,
    /// The test node whose arm is being lowered, for `Cond` justifications.
    current_test: Option<Justification>,
    pub(crate) loops: usize,
    /// Per enclosing loop: the result local a `break value` assigns, when the
    /// loop's value is used.
    pub(crate) loop_results: Vec<Option<Local>>,
    /// [fate-held] The locals a `use H(…)` bound (its instance and its
    /// handles), by the checker's name for the handler's holder.
    pub(crate) use_locals: HashMap<String, Vec<String>>,
    /// Narrowing bindings a test introduced, for the arm it guards.
    pub(crate) pending_after_test: Vec<Stmt>,
    /// [expr-placeholder] the subject local `_` reads inside a `?:` right side.
    pub(crate) placeholder: Option<Local>,
    /// The storage local (and its declared type) behind each narrowing
    /// alias, for assignments through a narrowed name.
    pub(crate) storage: HashMap<Local, (Local, Ty)>,
    /// [union-arm-reading] A narrowing of one arm's payload read out of the union a narrowing
    /// reached first (`Builder::narrowed_local`): that union's local and type, read instead of
    /// a new union built around the payload.
    pub(crate) held_union: HashMap<Local, (Local, Ty)>,
    /// Inside a condition, where an `is` test narrows what follows.
    pub(crate) in_condition: bool,
    /// [ir-narrow] Projection places an enclosing safe call bound.
    pub(crate) place_aliases: Vec<(Place, Local, Ty)>,
    /// [ir-narrow] Projection places a re-typing narrowed (a dropped claim,
    /// `h.f ::= -Ok`): the binding, valid until the scope at that depth closes.
    pub(crate) scoped_aliases: Vec<(usize, Place, Local, Ty)>,
    /// [fate-poison] The flow-only facts of the fn being lowered (its
    /// `FnDecl::fate`).
    pub(crate) fate: FateFacts,
    /// [node-id] The declaration the last key was in (`DeclIndex::key`).
    key_hint: std::cell::Cell<usize>,
    /// [comptime-scope] The scopes the fn's comptime expansion spliced flat
    /// into its blocks.
    pub(crate) splice: crate::origin::SpliceScopes,
    /// [comptime-scope] Per block being lowered, the names bound in a
    /// spliced scope that has closed: a later copy's binding of one of them
    /// sits in the same emitted block, so it is a local of its own
    /// (`c~3`), as the copies' are two bindings.
    retired: Vec<HashSet<String>>,
    /// [error-trace-element] The full name of the function being lowered, as an element's `in`
    /// shows it (a lambda inside it appends `.<lambda>`).
    pub(crate) fn_label: String,
    /// [error-trace-element] The fn is the run fn of a `test` block, the kind's own code: its
    /// calls and `try` record no element.
    pub(crate) trace_off: bool,
    /// [error-trace-returned] The fn or lambda being lowered returns std's `Result`: what it
    /// returns records a `Returned` element.
    pub(crate) records_return: bool,
}

impl<'a, 'p> Lower<'a, 'p> {
    pub fn new(ctx: &'a Ctx<'p>, file_idx: usize, decl: Option<DeclId>) -> Self {
        Lower {
            ctx,
            file_idx,
            decl,
            scopes: vec![HashMap::new()],
            self_fields: Vec::new(),
            effect_env: Vec::new(),
            implicit_locals: HashMap::new(),
            in_handler: None,
            next_id: 0,
            fresh: 0,
            errors: Vec::new(),
            pending: Vec::new(),
            last_branch: None,
            current_test: None,
            loops: 0,
            loop_results: Vec::new(),
            use_locals: HashMap::new(),
            pending_after_test: Vec::new(),
            placeholder: None,
            storage: HashMap::new(),
            held_union: HashMap::new(),
            in_condition: false,
            place_aliases: Vec::new(),
            scoped_aliases: Vec::new(),
            fate: FateFacts { view_structs: ctx.view_structs.clone(), ..FateFacts::default() },
            key_hint: std::cell::Cell::new(0),
            splice: Default::default(),
            retired: Vec::new(),
            fn_label: ctx.program.files[file_idx].module.slashed(),
            trace_off: false,
            records_return: false,
        }
    }

    /// [error-trace-element] The element a failure that passes this place adds: `None` in the
    /// run fn of a test block, whose own calls and `try` are the harness's.
    pub(crate) fn site(&self, kind: HopKind, span: Span) -> Option<Hop> {
        if self.trace_off {
            return None;
        }
        Some(Hop { kind, at: self.location(span), function: self.fn_label.clone() })
    }

    /// [error-trace-element] The `Call` element of the call at `span`, when the checker found
    /// its callee may throw (`Checked::throw_calls`).
    pub(crate) fn call_site(&self, span: Span) -> Option<Hop> {
        let key = self.ctx.checked.try_key_at(self.file_idx, span)?;
        self.call_site_key(key, span)
    }

    /// [`Self::call_site`] for a call the checker keyed apart from its span (a `for`'s `next`
    /// and `iter`, an interpolated part's `to_str`).
    pub(crate) fn call_site_key(&self, key: crate::check::Key, span: Span) -> Option<Hop> {
        self.ctx.checked.throw_calls.contains_key(&key).then(|| self.site(HopKind::Called, span)).flatten()
    }

    /// [error-trace-returned] Whether what a fn or lambda returns (`ret`) records where it was returned.
    pub(crate) fn returns_result(&self, ret: &Ty) -> bool {
        !self.trace_off && crate::ir::trace::is_plain_result(ret)
    }

    /// [error-trace-returned] `value`, handed to the caller from `span`: a failing `Result` adds a
    /// `Returned` element there. Nothing for a value that is no `Result` or cannot be an `Err`.
    pub(crate) fn returned(&self, value: Expr, span: Span) -> Expr {
        let can_fail = match value.ty.strip_quals() {
            Ty::Subset { arms, .. } => arms.iter().collect::<Vec<usize>>() != [0],
            _ => true,
        };
        if !self.records_return || !can_fail || !crate::ir::trace::is_plain_result(&value.ty) {
            return value;
        }
        match self.site(HopKind::Returned, span) {
            Some(site) => Expr { ty: value.ty.clone(), span: value.span, kind: ExprKind::Returned { value: Box::new(value), site } },
            None => value,
        }
    }

    pub fn finish(self) -> Vec<String> {
        self.errors
    }

    /// [ir-build] What the builder could not lower. [diag-id] Its text, led
    /// by its id under `-v`: the builder's errors are strings, as the
    /// backends report them.
    pub(crate) fn error(&mut self, span: Span, msg: Message) {
        self.errors.push(format!("{}: {}", span.start, messages::rendered(&msg)));
    }

    pub(crate) fn id(&mut self) -> NodeId {
        self.next_id += 1;
        NodeId(self.next_id)
    }

    pub(crate) fn fresh(&mut self, base: &str) -> Local {
        self.fresh += 1;
        // [name-reserved] One number per name: a fresh copy of a numbered or
        // fixed local is numbered from the base it was made from.
        let base = base.split('~').next().unwrap_or(base);
        let base = base.strip_suffix('_').filter(|b| !b.is_empty()).unwrap_or(base);
        Local(format!("{base}~{}", self.fresh))
    }

    /// Binds an `is` or arm binding `name` at `ty`, as a narrowing alias of
    /// whatever the name was bound to [ir-narrow]; a `_` gets a fresh local
    /// and enters no scope, as [`Self::bind_owned`]'s does [var-discard].
    pub(crate) fn binding_local(&mut self, name: &str, ty: Ty) -> Local {
        if name == salvo_syntax::DISCARD {
            return self.fresh("__unused");
        }
        let local = Local(name.to_string());
        self.rebind(name, local.clone(), ty);
        local
    }

    pub fn bind(&mut self, name: &str, ty: Ty) -> Local {
        self.bind_owned(name, ty, true)
    }

    pub fn bind_owned(&mut self, name: &str, ty: Ty, owned: bool) -> Local {
        // `_` binds nothing a program can read: a fresh local of its own.
        if name == salvo_syntax::DISCARD {
            return self.fresh("__unused");
        }
        // [comptime-scope] A spliced copy's binding of a name an earlier copy
        // in this block bound: another local.
        let local = if self.retired.last().is_some_and(|r| r.contains(name)) { self.fresh(name) } else { Local(name.to_string()) };
        self.scopes.last_mut().unwrap().insert(name.to_string(), Bound { local: local.clone(), ty, owned });
        local
    }

    /// Rebinds `name` to a narrowing alias of what it was bound to: the
    /// storage behind the alias is remembered, so an assignment through the
    /// name writes the storage [ir-narrow].
    pub(crate) fn rebind(&mut self, name: &str, local: Local, ty: Ty) {
        let prev = self.lookup(name).cloned();
        let owned = prev.as_ref().map(|b| b.owned).unwrap_or(true);
        if let Some(b) = prev {
            if b.local != local {
                let root = self.storage.get(&b.local).cloned().unwrap_or((b.local.clone(), b.ty.clone()));
                self.storage.insert(local.clone(), root);
            }
        }
        self.scopes.last_mut().unwrap().insert(name.to_string(), Bound { local, ty, owned });
    }

    /// Marks a read as consuming when it is the whole of an owned local
    /// [deduce-consume]; a projection or a lent parameter is read, not moved.
    pub(crate) fn consume_if_owned(&self, e: &mut Expr) {
        // A coercion that reshapes a *moved* value forwards the move to the
        // value underneath, so the read inside it is the one that consumes:
        // dropping `Mut`, or moving the value between two union
        // representations (`Rewrap`). Both only re-tag what is already owned;
        // neither can turn a borrow into a move, so descending is safe.
        // (`Present`/`MakeUnion` are deliberately *not* here: an optional or
        // union-arm wrapper also sits over a *borrow* being returned as a
        // borrow — e.g. `return present(read f)` for an `in …` element — and
        // marking that read consuming would move a reference.)
        match &mut e.kind {
            // [proj-mixed] A named value lent to a projection slot is read.
            ExprKind::Held { lent: true, .. } => return,
            ExprKind::DropMut { value } | ExprKind::IntoMut { value } | ExprKind::UnwrapArm { value, .. } | ExprKind::WrapArm { value, .. } | ExprKind::Held { value, .. } | ExprKind::Rewrap { value, .. } => {
                return self.consume_if_owned(value);
            }
            _ => {}
        }
        let free = self.arm_copied(e.through_arm().span);
        if let ExprKind::Read { place, consume, .. } = &mut e.through_arm_mut().kind {
            if place.steps.is_empty() && !free {
                let owned = self.scopes.iter().rev().find_map(|s| s.values().find(|b| b.local == place.root)).map(|b| b.owned).unwrap_or(true);
                if owned {
                    *consume = true;
                }
            }
        }
    }

    /// [fate-move-mode] [fate-partial-move] A move-mode binding's value:
    /// the checker proved every ancestor owned, so the whole of a local or
    /// a field path out of one is moved.
    pub(crate) fn consume_bound(&self, e: &mut Expr) {
        let free = self.arm_copied(e.through_arm().span);
        if let ExprKind::Read { place, consume, .. } = &mut e.through_arm_mut().kind {
            if place.steps.iter().all(|s| matches!(s, Step::Field(_))) && !free {
                let owned = self.scopes.iter().rev().find_map(|s| s.values().find(|b| b.local == place.root)).map(|b| b.owned).unwrap_or(true);
                if owned {
                    *consume = true;
                }
            }
        }
    }

    /// [fate-poison] A binding's fate links, from the checker's facts
    /// (`Checked::bind_facts`, keyed by the bound name), onto the binding
    /// statement as the flow pass's decision has the binding
    /// (`Ctx::bind_links`): a borrow-mode binding's (`binds`), or
    /// [fate-move-mode] the ones a move-mode binding took ownership through
    /// (`bound`).
    pub(crate) fn note_bind(&mut self, id: NodeId, name: &salvo_syntax::ast::Ident) {
        if let Some(arm) = self.ctx.checked.ty_of(self.file_idx, name.span).and_then(|t| t.strip_quals().tagged_arm()) {
            self.fate.held_arms.insert(id.0, arm);
        }
        // [fate-move-mode] The checker's facts, as the decision has the
        // binding: borrow-mode links, or what it took ownership through.
        if let Some((decided, links)) = self.ctx.bind_links(self.file_idx, name.span) {
            if links.is_empty() {
            } else if decided {
                self.fate.bound.insert(id.0, (name.name.clone(), links));
            } else {
                self.fate.binds.insert(id.0, links);
            }
            let held = self.ctx.bind_held_kept(self.file_idx, name.span);
            if !held.is_empty() {
                self.fate.binds.insert(id.0, held);
            }
        }
    }

    /// [fate-move-mode] An `is` or `when` binding's own links, from the
    /// checker's facts, onto the statement that binds it
    /// (`FateFacts::narrow_binds`): its `Narrow`, or the `Let` dropping the
    /// narrowed value's `Mut`. None when it took ownership, or was bound
    /// from nothing it shares fate with.
    pub(crate) fn note_narrow_bind(&mut self, id: NodeId, name: &salvo_syntax::ast::Ident) {
        let links = match self.ctx.bind_links(self.file_idx, name.span) {
            Some((false, links)) => links,
            Some((true, links)) => {
                if !links.is_empty() {
                    self.fate.narrow_bound.insert(id.0, (name.name.clone(), links, name.span));
                }
                Vec::new()
            }
            _ => Vec::new(),
        };
        self.fate.narrow_binds.insert(id.0, links);
    }

    /// [fate-move-mode] What the flow pass's decision reads off a binding:
    /// whether it may take ownership, and the loops its roots are bound by.
    pub(crate) fn note_fact(&mut self, fact: &crate::check::BindFact) {
        let stamp = fact.stamp;
        if fact.eligible {
            self.fate.eligible.insert(stamp);
        }
        if !fact.origins.is_empty() {
            let have = self.fate.origins.entry(stamp).or_default();
            for o in &fact.origins {
                if !have.contains(o) {
                    have.push(*o);
                }
            }
        }
    }

    /// [fate-move-mode] The checker's derived uses at the AST span `span`,
    /// as the IR names the locals here, onto the IR expression at `at`.
    pub(crate) fn note_uses(&mut self, span: Span, at: Span, assign: bool) {
        if let Some(uses) = self.ctx.checked.derived_uses.get(&self.key(span)) {
            let lowered: Vec<DerivedUseAt> = uses
                .iter()
                .filter_map(|u| {
                    let local = self.lookup(&u.name)?.local.0.clone();
                    Some(DerivedUseAt { local, action: u.action.clone(), at: span, carries: u.carries })
                })
                .collect();
            let table = if assign { &mut self.fate.assign_uses } else { &mut self.fate.uses };
            table.entry(at).or_default().extend(lowered);
        }
    }

    pub(crate) fn lookup(&self, name: &str) -> Option<&Bound> {
        self.scopes.iter().rev().find_map(|s| s.get(name))
    }

    /// [node-id] The key of the node `span` holds, in this file: what the
    /// checker recorded its facts under (`Checker::key`).
    pub(crate) fn key(&self, span: Span) -> crate::check::Key {
        self.ctx.checked.decls.key(self.file_idx, span, &self.key_hint)
    }

    pub(crate) fn ty_of(&mut self, span: Span) -> Ty {
        // [option] A nested optional erases to one level of `None` on both backends.
        if let Some(nested) = self.ctx.checked.ty_of(self.file_idx, span).filter(|_| !self.ctx.gate.nested_options).and_then(|t| self.ctx.nested_in(t)) {
            let what = format!("a value of the nested optional `{nested}`");
            let msg = messages::option_nested_not_yet(&what);
            let line = format!("{}: {}", span.start, messages::rendered(&msg));
            if !self.errors.contains(&line) {
                self.errors.push(line);
            }
        }
        match self.ctx.ty_of(self.file_idx, span) {
            Some(t) => self.local_links(t),
            None => Ty::Unknown,
        }
    }

    /// [ir-types] [proj-root-subst] A type's links name the body's locals by
    /// their IR names, not by the source spelling (which a later binding of
    /// the name, or a comptime copy's, can shadow): each place resolved in
    /// the scope the type is read in, a narrowing alias to the storage it
    /// aliases (a root is one value, however it is narrowed).
    pub(crate) fn local_links(&self, t: Ty) -> Ty {
        if t.roots_of().is_empty() {
            return t;
        }
        let local = |path: &str| {
            let b = self.lookup(path)?;
            Some(self.storage.get(&b.local).map(|(root, _)| root.0.clone()).unwrap_or_else(|| b.local.0.clone()))
        };
        super::erased::rename_links(&t, &local)
    }

    pub(crate) fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    pub(crate) fn pop_scope(&mut self) {
        let depth = self.scopes.len();
        self.scoped_aliases.retain(|(d, ..)| *d < depth);
        self.scopes.pop();
    }

    // ------------------------------------------------------------ bodies --

    /// A fn body: the block, with a trailing expression that is the result
    /// where the fn returns a value and the block falls off its end.
    pub fn fn_body(&mut self, block: &ast::Block, ret: &Ty) -> Block {
        for (n, t) in self.self_fields.clone() {
            self.bind(&n, t);
        }
        let value = !ret.is_none_ty() && !ret.is_unknown();
        // [fate-move-mode] What the decision reads about every binding in the
        // body (an `is` binding has no statement of its own): the
        // declaration's rows [node-id], written and copied alike.
        if let Some(facts) = self.decl.and_then(|d| self.ctx.facts_by_decl.get(&d)) {
            for fact in facts {
                self.note_fact(fact);
            }
        }
        self.records_return = self.returns_result(ret);
        let mut body = self.block(block, value);
        self.reread_wrapped_arms(&mut body);
        // [error-trace-store] The traces the throws read, bound where the `Err` arm was selected.
        crate::ir::trace::bind_traces(&mut body);
        body
    }

    /// [union-arm-reading] A narrowing binding of one arm, read back as that arm without being
    /// moved, is the storage it narrows: the storage is read instead of a new union built
    /// around the payload (a copy on a backend that borrows the payload). Writes through the
    /// binding reach the storage, and an assignment to the storage ends the binding, so the
    /// two hold the same value wherever the binding is read.
    fn reread_wrapped_arms(&self, body: &mut Block) {
        crate::ir::walk::block_exprs_mut(body, &mut |e| {
            let ExprKind::WrapArm { value, .. } = &e.kind else { return };
            // [union-arm-reading] The payload of an arm read out of its union is that union read
            // back, moved as the payload is.
            if let ExprKind::Read { place, consume, moved } = &value.kind {
                if let Some((union, _)) = self.held_union.get(&place.root).filter(|(_, t)| place.steps.is_empty() && crate::types::same_repr(t, &e.ty)) {
                    e.kind = ExprKind::Read { place: Place { root: union.clone(), steps: Vec::new() }, consume: *consume, moved: *moved };
                    return;
                }
            }
            let ExprKind::Read { place, consume: false, moved: false } = &value.kind else { return };
            if !place.steps.is_empty() {
                return;
            }
            let Some((root, stored)) = self.storage.get(&place.root) else { return };
            if !crate::types::same_repr(stored, &e.ty) || value.ty.is_mut() {
                return;
            }
            e.kind = ExprKind::Read { place: Place { root: root.clone(), steps: Vec::new() }, consume: false, moved: false };
        });
    }

    /// `value`: the block's last expression statement is its value.
    pub(crate) fn block(&mut self, block: &ast::Block, value: bool) -> Block {
        self.push_scope();
        let saved_env = self.effect_env.len();
        let saved_last = self.last_branch.take();
        let saved_pending = std::mem::take(&mut self.pending);
        let mut stmts = Vec::new();
        let n = block.stmts.len();
        let mut tail: Option<Box<Expr>> = None;
        self.retired.push(HashSet::new());
        for (i, s) in block.stmts.iter().enumerate() {
            // [comptime-scope] An unrolled copy or a kept body spliced here
            // is a scope of its own, in this emitted block.
            for _ in 0..self.splice.opens(s.span()) {
                self.push_scope();
            }
            let is_tail = value && i + 1 == n;
            match s {
                AStmt::Expr(e) if is_tail && !super::stmt_is_divergent(e) && !is_statement_expr(e) => {
                    let lowered = self.expr(e);
                    stmts.append(&mut self.pending);
                    tail = Some(Box::new(lowered));
                }
                _ => {
                    let lowered = self.stmt(s);
                    stmts.append(&mut self.pending);
                    stmts.extend(lowered);
                }
            }
            for _ in 0..self.splice.closes(s.span()) {
                let names: Vec<String> = self.scopes.last().map(|f| f.keys().cloned().collect()).unwrap_or_default();
                self.pop_scope();
                if let Some(r) = self.retired.last_mut() {
                    r.extend(names);
                }
            }
        }
        self.retired.pop();
        self.pending = saved_pending;
        self.last_branch = saved_last;
        self.effect_env.truncate(saved_env);
        self.pop_scope();
        Block { stmts, value: tail, span: block.span }
    }

    pub(crate) fn stmt(&mut self, s: &AStmt) -> Vec<Stmt> {
        match s {
            AStmt::Let { pattern, ty, value, span, .. } => self.let_stmt(pattern, ty.as_ref(), value, *span),
            AStmt::Assign { target: target @ AExpr::Tuple { .. }, value, span } => self.tuple_assign(target, value, *span),
            // [qual-retype] An assignment the checker read as a re-typing of
            // its place writes nothing.
            AStmt::Assign { target, span, .. } if self.ctx.checked.retypes.contains_key(&self.key(*span)) => self.retype_stmt(target, *span),
            AStmt::Assign { target, value, span } => {
                let mut v = self.expr(value);
                // [fate-move-mode] an assignment that takes ownership.
                if self.ctx.mode(self.key(*span)) {
                    self.consume_bound(&mut v);
                }
                // [fate-poison] The new value's fate links (or what a
                // move-mode assignment took ownership through), and the
                // mutation an assignment through a projection is, for the
                // flow pass.
                let at = v.span;
                // [fate-move-mode] A mutation of a derived local through the
                // target (`m.n = 1`).
                self.note_uses(*span, v.span, true);
                // [flow-use-after-move] A write through a projection needs its
                // root whole: where the flow pass reports one that is not.
                let mut root = target;
                while let AExpr::Field { base, .. } | AExpr::TupleIndex { base, .. } | AExpr::Index { base, .. } = root {
                    root = &**base;
                }
                if let (AExpr::Ident(r), false) = (root, matches!(target, AExpr::Ident(_))) {
                    self.fate.assign_targets.insert(at, r.span);
                }
                if let AExpr::Ident(id) = target {
                    self.fate.assign_spans.insert(at, *span);
                    if let Some((decided, links)) = self.ctx.bind_links(self.file_idx, id.span) {
                        if links.is_empty() {
                        } else if decided {
                            self.fate.assign_bound.insert(at, (id.name.clone(), links));
                        } else {
                            self.fate.assigns.insert(at, links);
                        }
                    }
                    let held = self.ctx.bind_held_kept(self.file_idx, id.span);
                    if !held.is_empty() {
                        self.fate.assigns.insert(at, held);
                    }
                }
                if let Some(events) = self.ctx.checked.fate_mutations.get(&self.key(*span)) {
                    self.fate.assign_mutations.insert(at, events.clone());
                }
                match self.assign_place_of(target) {
                    Some(place) => vec![Stmt::Assign { place, value: v }],
                    None => {
                        let span = target.span();
                        self.error(span, messages::op_assign_lower_non_place());
                        vec![Stmt::Expr(unsupported(Ty::Unknown, span, "assign to non-place"))]
                    }
                }
            }
            AStmt::Use { handler, with_items, span, .. } => self.use_stmt(handler, with_items, *span),
            // [alias] Its uses hold their places: the statement does nothing.
            AStmt::Comp(_) | AStmt::Alias(_) => Vec::new(),
            // [syntax-lowered] Lowered before resolution; the checker
            // refused one that was not.
            AStmt::CompoundAssign { .. } | AStmt::Retype { .. } => Vec::new(),
            AStmt::Expr(e) => self.expr_stmt(e),
        }
    }

    /// [assign-tuple] `(p, q) = v`: the right side into a temporary first,
    /// then each place written from its element, in order — the shape a
    /// destructuring `let` has, with places where its bindings are, so no
    /// backend needs a destructuring assignment. Each write carries what a
    /// single assignment's does (its fate facts are keyed by the place's
    /// span, which no other node of the write has), and the mutations the
    /// checker recorded at the statement ride on the first.
    fn tuple_assign(&mut self, target: &AExpr, value: &AExpr, span: Span) -> Vec<Stmt> {
        let mut v = self.expr(value);
        // [fate-move-mode] A right side the assignment takes ownership of.
        if self.ctx.mode(self.key(span)) {
            self.consume_bound(&mut v);
        }
        // An element converted to its place's type (an `Int` into an `Int?`
        // place) makes the written-out tuple that type too.
        retype_tuple(&mut v);
        // [proj-field] A borrowing place's element is lent to it, not moved
        // into the tuple (the checker moved nothing): the temporary holds the
        // borrow, typed as the place is.
        let leaves = ast::assign_leaves(target);
        for (path, leaf) in &leaves {
            let place_ty = self.ty_of(leaf.span());
            if path.is_empty() || !crate::check::holds_top_borrow(&place_ty) {
                continue;
            }
            lend_slot(&mut v, path, &place_ty);
        }
        let tmp = self.fresh("__assigned");
        let ty = v.ty.clone();
        let id = self.id();
        let mut out = vec![Stmt::Let { id, local: tmp.clone(), ty: ty.clone(), value: v }];
        let mut first = true;
        for (path, leaf) in leaves {
            let mut ety = ty.clone();
            for &i in &path {
                ety = match ety.strip_quals() {
                    Ty::Tuple(es) => es.get(i).cloned().unwrap_or(Ty::Unknown),
                    Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => Ty::Unknown,
                    _ => Ty::Unknown,
                };
            }
            let at = leaf.span();
            let read = Expr { ty: ety.clone(), span: at, kind: ExprKind::Read { place: Place { root: tmp.clone(), steps: path.iter().map(|&i| Step::Tuple(i)).collect() }, consume: true, moved: false } };
            // [var-drop-assign] [ir-coerce] The element into its place's
            // representation: a plain value into `Mut` storage, a value into
            // a union or an optional place, as the checker recorded at the
            // place.
            let read = match self.ctx.checked.converts.get(&self.key(at)) {
                Some(c) if !c.steps.is_empty() => super::erased::apply_convert(c, read, at),
                _ => read,
            };
            // `_` writes nothing: the element is bound as a `let (_, b)`'s is.
            if let AExpr::Placeholder { .. } = leaf {
                let local = self.fresh("__unused");
                let id = self.id();
                out.push(Stmt::Let { id, local, ty: ety, value: read });
                continue;
            }
            if std::mem::take(&mut first) {
                self.note_uses(span, at, true);
                if let Some(events) = self.ctx.checked.fate_mutations.get(&self.key(span)) {
                    self.fate.assign_mutations.insert(at, events.clone());
                }
            }
            let mut root = leaf;
            while let AExpr::Field { base, .. } | AExpr::TupleIndex { base, .. } | AExpr::Index { base, .. } = root {
                root = &**base;
            }
            if let (AExpr::Ident(r), false) = (root, matches!(leaf, AExpr::Ident(_))) {
                self.fate.assign_targets.insert(at, r.span);
            }
            if let AExpr::Ident(id) = leaf {
                self.fate.assign_spans.insert(at, span);
                match self.ctx.bind_links(self.file_idx, id.span) {
                    Some((true, links)) if !links.is_empty() => {
                        self.fate.assign_bound.insert(at, (id.name.clone(), links));
                    }
                    Some((false, links)) if !links.is_empty() => {
                        self.fate.assigns.insert(at, links);
                    }
                    _ => {}
                }
                let held = self.ctx.bind_held_kept(self.file_idx, id.span);
                if !held.is_empty() {
                    self.fate.assigns.insert(at, held);
                }
            }
            match self.assign_place_of(leaf) {
                Some(place) => out.push(Stmt::Assign { place, value: read }),
                None => {
                    self.error(at, messages::op_assign_lower_non_place());
                    out.push(Stmt::Expr(unsupported(Ty::Unknown, at, "assign to non-place")));
                }
            }
        }
        out
    }

    fn expr_stmt(&mut self, e: &AExpr) -> Vec<Stmt> {
        match e {
            AExpr::Return { value, span } => {
                let v = value.as_ref().map(|v| {
                    let mut x = self.expr(v);
                    // A returned local is consumed [deduce-consume].
                    self.consume_if_owned(&mut x);
                    self.returned(x, *span)
                });
                vec![Stmt::Return(v, *span)]
            }
            AExpr::Break { value, .. } => {
                let mut out = Vec::new();
                if let Some(v) = value {
                    let x = self.expr(v);
                    match self.loop_results.last().cloned() {
                        Some(Some(result)) => out.push(Stmt::Assign { place: Place { root: result, steps: Vec::new() }, value: x }),
                        _ => out.push(Stmt::Expr(x)),
                    }
                }
                out.push(Stmt::Break);
                out
            }
            AExpr::Continue { .. } => vec![Stmt::Continue],
            // [type-query] [type-assert] As a statement: nothing at all.
            AExpr::TypeQuery { .. } | AExpr::TypeAssert { .. } => Vec::new(),
            // [proj-query] [proj-assert] A probe, for the flow pass.
            AExpr::ProjQuery { .. } | AExpr::ProjAssert { .. } => vec![Stmt::Expr(self.expr(e))],
            AExpr::While { cond, body, else_block, span } => {
                let mut stmts = self.while_stmt(cond, body, else_block.as_ref(), *span, None);
                // [loop-never] A non-escaping `while true` is `Never`: append
                // a trap so a backend whose infinite loop is not natively
                // `Never` (Kotlin's `while (true) {}` is `Unit`) still sees
                // the statement diverge. Dead at runtime; Rust's `loop {}` is
                // `!` on its own, so the trap is simply unreachable there.
                if matches!(self.ty_of(*span), Ty::Never) {
                    stmts.push(Stmt::Expr(Expr {
                        ty: Ty::Never,
                        span: *span,
                        kind: ExprKind::Unreachable { message: None, at: self.location(*span) },
                    }));
                }
                stmts
            }
            AExpr::For { pattern, iterable, body, else_block, span } => {
                self.for_stmt(pattern, iterable, body, else_block.as_ref(), *span, None)
            }
            AExpr::DoWhile { body, cond, span } => self.do_while_stmt(body, cond, *span),
            AExpr::If { branches, else_block, span } if else_block.is_none() || true => {
                let x = self.if_expr(branches, else_block.as_ref(), *span, false);
                vec![Stmt::Expr(x)]
            }
            AExpr::When { binding, subject, branches, span, origin } => {
                let x = self.when_expr(binding.as_ref(), subject, branches, *origin, *span, false);
                vec![Stmt::Expr(x)]
            }
            AExpr::WhenCond { branches, else_block, span } => {
                let x = self.when_cond_expr(branches, Some(else_block), *span, false);
                vec![Stmt::Expr(x)]
            }
            AExpr::Block { body, span, .. } => {
                let x = self.block_of(body, *span, false);
                vec![Stmt::Expr(x)]
            }
            // [call-over-cells] As a statement, the chain it expands to.
            AExpr::Over { span, .. } => {
                match self.ctx.checked.over_plans.get(&self.key(*span)).and_then(|p| p.when_of(e)) {
                    Some(when) => self.expr_stmt(&when),
                    None => vec![Stmt::Expr(self.expr(e))],
                }
            }
            other => {
                let x = self.expr(other);
                vec![Stmt::Expr(x)]
            }
        }
    }

    fn let_stmt(&mut self, pattern: &Pattern, written: Option<&ast::Type>, value: &AExpr, span: Span) -> Vec<Stmt> {
        // [let-arm] `let Neg child = x`: the binder `is Neg child` would bind, with no test.
        if let Pattern::Arm { binder, .. } = pattern {
            let mut out = Vec::new();
            let place = match self.stored_place_of(value) {
                Some(p) => p,
                None => {
                    let v = self.expr(value);
                    let tmp = self.fresh("__subject");
                    let id = self.id();
                    out.push(Stmt::Let { id, local: tmp.clone(), ty: v.ty.clone(), value: v });
                    Place { root: tmp, steps: Vec::new() }
                }
            };
            out.extend(self.bind_decided_arm(binder, value, place, span));
            return out;
        }
        // [union-arm-reading] The value meets the type the binding writes.
        if let Some(w) = written {
            self.require_arm_slot(value, w, "a `let`");
        }
        let v = self.expr(value);
        // The binding's type is the written one when there is one: `let x:
        // Int? = None` holds an `Int?`, whatever the initializer's type.
        let declared: Option<Ty> = written.map(|w| self.ctx.written_ty(self.file_idx, w)).filter(|t| !t.is_unknown());
        // [option] A written nested optional (`let g: Good (Int?) | None`) has no backend spelling yet.
        if let Some(nested) = written.filter(|_| !self.ctx.gate.nested_options).and_then(|w| self.ctx.written_ty_unerased(w)).and_then(|t| self.ctx.nested_in(&t)) {
            let what = format!("a local of the nested optional `{nested}`");
            self.error(written.map_or(span, ast::Type::span), messages::option_nested_not_yet(&what));
        }
        // [union-row] So has a local of a row that grows in a generic body.
        if let Some(open) = written.filter(|_| !self.ctx.gate.growing_rows).and_then(|w| self.ctx.written_ty_unerased(w)).as_ref().and_then(Ty::open_row_set) {
            let what = format!("a local of the growing row `{open}`");
            self.error(written.map_or(span, ast::Type::span), messages::union_row_grow_not_yet(&what));
        }
        let mut consumed_bind = self.ctx.mode(self.key(span));
        let mut v = v;
        if consumed_bind {
            self.consume_bound(&mut v);
            consumed_bind = false;
        }
        let _ = consumed_bind;
        match pattern {
            Pattern::Ident(name) => {
                let ty = declared.unwrap_or_else(|| v.ty.clone());
                let local = self.bind(&name.name, ty.clone());
                let id = self.id();
                self.note_bind(id, name);
                // [deduce-field] a binding the checker keeps as its place.
                if self.ctx.virtual_bind(self.key(span)) {
                    if let ExprKind::Read { place, .. } = &v.through_arm().kind {
                        return vec![Stmt::Alias { id, local, ty, place: place.clone() }];
                    }
                }
                vec![Stmt::Let { id, local, ty, value: v }]
            }
            other => {
                self.require_unwrap(value, "a destructuring");
                let ty = declared.unwrap_or_else(|| v.ty.clone());
                self.destructure_value(other, v, ty, "__destructured", span)
            }
        }
    }

    /// [var-let-destructure] `value` into a temporary of type `ty` named
    /// after `tmp`, then `pattern`'s bindings read off it: a destructuring
    /// `let`, and a loop's element.
    pub(crate) fn destructure_value(&mut self, pattern: &Pattern, value: Expr, ty: Ty, tmp: &str, span: Span) -> Vec<Stmt> {
        let tmp = self.fresh(tmp);
        let id = self.id();
        let mut out = vec![Stmt::Let { id, local: tmp.clone(), ty, value }];
        out.extend(self.destructure(pattern, tmp, span));
        out
    }

    /// [var-let-destructure] Binds a tuple or struct pattern's names from
    /// `root`, each at the type the checker gave its binding (and each
    /// nested pattern's temporary at the type it recorded at the pattern):
    /// a generic struct's field is its type argument, which only the checker
    /// substituted. `let` and `for` both come here.
    pub(crate) fn destructure(&mut self, pattern: &Pattern, root: Local, span: Span) -> Vec<Stmt> {
        let mut out = Vec::new();
        match pattern {
            Pattern::Ident(id) => {
                let ty = self.ty_of(id.span);
                let local = self.bind(&id.name, ty.clone());
                let nid = self.id();
                self.note_bind(nid, id);
                out.push(Stmt::Let { id: nid, local, ty: ty.clone(), value: Expr { ty, span, kind: ExprKind::Read { place: Place { root, steps: Vec::new() }, consume: true, moved: false } } });
            }
            Pattern::Tuple { elems, .. } => {
                for (i, p) in elems.iter().enumerate() {
                    let at = match p {
                        Pattern::Ident(id) => id.span,
                        _ => span,
                    };
                    self.destructure_part(p, &root, Step::Tuple(i), at, span, &mut out);
                }
            }
            Pattern::Struct { fields, .. } => {
                for f in fields {
                    self.destructure_part(&f.binding, &root, Step::Field(f.field.name.clone()), f.span, span, &mut out);
                }
            }
            // [let-arm] Only a `let`'s whole pattern (`let_stmt`), never destructured.
            Pattern::Arm { span, .. } => self.error(*span, messages::let_arm_not_the_arm(&"an arm", &"a part of a pattern")),
        }
        out
    }

    /// [var-let-destructure] One part of a pattern, read off `root` at
    /// `step` (a read spanning `at`): a name bound to it, or a nested
    /// pattern destructured from a temporary holding it.
    fn destructure_part(&mut self, part: &Pattern, root: &Local, step: Step, at: Span, span: Span, out: &mut Vec<Stmt>) {
        let ty = self.ty_of(part.span());
        let value = Expr { ty: ty.clone(), span: at, kind: ExprKind::Read { place: Place { root: root.clone(), steps: vec![step] }, consume: true, moved: false } };
        match part {
            Pattern::Ident(id) => {
                let local = self.bind(&id.name, ty.clone());
                let nid = self.id();
                self.note_bind(nid, id);
                out.push(Stmt::Let { id: nid, local, ty, value });
            }
            nested => {
                let tmp = self.fresh("__elem");
                let nid = self.id();
                out.push(Stmt::Let { id: nid, local: tmp.clone(), ty, value });
                out.extend(self.destructure(nested, tmp, span));
            }
        }
    }

    // ------------------------------------------------------------ places --

    /// The place an expression names, when it is one; a read of a narrowed
    /// place goes through its narrowing binding.
    pub(crate) fn place_of(&mut self, e: &AExpr) -> Option<Place> {
        match e {
            AExpr::Ident(id) => {
                let b = self.lookup(&id.name)?.clone();
                let local = self.narrowed_local(&id.name, &b, id.span);
                Some(Place { root: local, steps: Vec::new() })
            }
            AExpr::Field { base, field, .. } => {
                let mut p = self.place_of(base)?;
                p = self.held_payload_place(base, p);
                p.steps.push(Step::Field(field.name.clone()));
                Some(p)
            }
            AExpr::TupleIndex { base, index, .. } => {
                let mut p = self.place_of(base)?;
                p = self.held_payload_place(base, p);
                p.steps.push(Step::Tuple(*index));
                Some(p)
            }
            AExpr::Index { base, index, .. } => {
                let mut p = self.place_of(base)?;
                p = self.held_payload_place(base, p);
                let i = self.expr(index);
                p.steps.push(Step::Index(Box::new(i)));
                Some(p)
            }
            _ => None,
        }
    }

    /// [union-arm-reading] The place of `base`'s payload, `p` being `base`'s place, where `base`
    /// is one arm held as its union (`m.x` with `m: Shape.Pt`): a narrowing of it to the arm it
    /// holds, which its type proves. `p` itself where it holds the payload already (a narrowing
    /// binding of the arm).
    fn held_payload_place(&mut self, base: &AExpr, p: Place) -> Place {
        let Some(raw) = self.ctx.checked.expr_ty.get(&self.key(base.span())).cloned() else { return p };
        let mut raw = raw;
        let mut p = p;
        // An arm whose payload is itself one arm (`Verdict<Verdict<(Int, Str)>.Bad>.Good`) is
        // narrowed level by level, outermost first, to the payload a reader sees.
        loop {
            let next = level_payload(&raw).filter(|t| t.strip_quals().tagged_arm().is_some());
            p = self.held_level_place(&raw, p);
            match next {
                Some(inner) => raw = inner,
                None => return p,
            }
        }
    }

    /// One level of [`Self::held_payload_place`]: `p`, typed `raw`, narrowed to the arm it holds.
    fn held_level_place(&mut self, raw: &Ty, p: Place) -> Place {
        let raw = raw.clone();
        let Some(arm) = raw.strip_quals().tagged_arm() else { return p };
        let Some(payload) = level_payload(&raw).map(|t| super::erased::erase(&t)) else { return p };
        if p.steps.is_empty() && self.is_narrowing(&p.root) && self.bound_ty(&p.root).is_some_and(|t| crate::types::same_repr(&t, &payload)) {
            return p;
        }
        // One narrowing per place in a statement: a read and a write of `s.n` share it, so a
        // backend that borrows the payload borrows it once.
        let same = |a: &Place, b: &Place| {
            a.root == b.root
                && a.steps.len() == b.steps.len()
                && a.steps.iter().zip(&b.steps).all(|(x, y)| match (x, y) {
                    (Step::Field(x), Step::Field(y)) => x == y,
                    (Step::Tuple(x), Step::Tuple(y)) => x == y,
                    _ => false,
                })
        };
        if let Some(local) = self.pending.iter().find_map(|s| match s {
            Stmt::Narrow { local, from, because: Justification::Held { arm: a, bound: false }, .. } if *a == arm && same(from, &p) => Some(local.clone()),
            _ => None,
        }) {
            return Place { root: local, steps: Vec::new() };
        }
        let local = self.fresh("__held");
        let id = self.id();
        let from_ty = super::erased::erase(&raw);
        self.pending.push(Stmt::Narrow { trace: None, id, local: local.clone(), ty: payload, from: p, from_ty, because: Justification::Held { arm, bound: false } });
        Place { root: local, steps: Vec::new() }
    }

    /// The place an expression names, read *as stored*: the binding in scope,
    /// without a narrowing alias for this read. What a test's subject is
    /// narrowed from [ir-narrow].
    pub(crate) fn stored_place_of(&mut self, e: &AExpr) -> Option<Place> {
        match e {
            AExpr::Ident(id) => {
                let b = self.lookup(&id.name)?.clone();
                Some(Place { root: b.local, steps: Vec::new() })
            }
            AExpr::Field { base, field, .. } => {
                let mut p = self.stored_place_of(base)?;
                p.steps.push(Step::Field(field.name.clone()));
                Some(p)
            }
            AExpr::TupleIndex { base, index, .. } => {
                let mut p = self.stored_place_of(base)?;
                p.steps.push(Step::Tuple(*index));
                Some(p)
            }
            AExpr::Index { base, index, .. } => {
                let mut p = self.stored_place_of(base)?;
                let i = self.expr(index);
                p.steps.push(Step::Index(Box::new(i)));
                Some(p)
            }
            _ => None,
        }
    }

    /// The place an assignment writes: the *storage* behind a narrowed name,
    /// after which the name is the storage again (the narrowing no longer
    /// holds) [ir-narrow].
    pub(crate) fn assign_place_of(&mut self, e: &AExpr) -> Option<Place> {
        match e {
            AExpr::Ident(id) => {
                let b = self.lookup(&id.name)?.clone();
                match self.storage.get(&b.local).cloned() {
                    Some((root, ty)) => {
                        self.unnarrow(&id.name, &root, &ty);
                        Some(Place { root, steps: Vec::new() })
                    }
                    None => Some(Place { root: b.local, steps: Vec::new() }),
                }
            }
            // A projection writes into the value, which a narrowing alias
            // shares with its storage.
            other => self.place_of(other),
        }
    }

    /// [ir-narrow] After a write to `root`, the storage behind `name`: the
    /// name is the storage again in every scope out to its declaration, not
    /// only in this one. A narrowing an enclosing branch bound is a copy
    /// taken before the write, so a read after this scope closes (after an
    /// inner `if`, or after the narrowing branch itself joins) must narrow
    /// the storage afresh.
    fn unnarrow(&mut self, name: &str, root: &Local, root_ty: &Ty) {
        for scope in self.scopes.iter_mut().rev() {
            let Some(b) = scope.get_mut(name) else { continue };
            if &b.local == root || self.storage.get(&b.local).is_none_or(|(r, _)| r != root) {
                break;
            }
            b.local = root.clone();
            b.ty = root_ty.clone();
        }
    }

    /// [ir-narrow] After a step of the narrowing `keep` (which the step
    /// writes along with the storage `root`): `name` reads the storage again
    /// in each enclosing scope bound to another narrowing of `root`, a copy
    /// the step made stale. The scopes bound to `keep` stay so.
    pub(crate) fn unnarrow_outer(&mut self, name: &str, root: &Local, root_ty: &Ty, keep: &Local) {
        for scope in self.scopes.iter_mut().rev() {
            let Some(b) = scope.get_mut(name) else { continue };
            if &b.local == keep {
                continue;
            }
            if &b.local == root || self.storage.get(&b.local).is_none_or(|(r, _)| r != root) {
                break;
            }
            b.local = root.clone();
            b.ty = root_ty.clone();
        }
    }

    /// [ir-narrow] Before a loop: a name bound to a narrowing that the loop
    /// writes (an assignment or a step, anywhere in its condition or body)
    /// is bound to its storage for the loop and after it, so each read in
    /// the loop narrows afresh. A read ahead of the write runs again after
    /// it on the next turn, and the narrowing's copy would still hold the
    /// value from before the loop.
    pub(crate) fn unnarrow_written(&mut self, cond: Option<&AExpr>, body: &ast::Block) {
        struct Written<'a>(Vec<String>, &'a dyn Fn(Span) -> bool);
        impl salvo_syntax::visit::Visitor for Written<'_> {
            fn visit_stmt(&mut self, s: &AStmt) {
                // [qual-retype] A re-typing of its place writes nothing.
                if let AStmt::Assign { target, span, .. } = s {
                    if (self.1)(*span) {
                        return;
                    }
                    // [assign-tuple] Each variable a tuple of places writes.
                    for (_, leaf) in salvo_syntax::ast::assign_leaves(target) {
                        if let AExpr::Ident(id) = leaf {
                            self.0.push(id.name.clone());
                        }
                    }
                }
            }
            fn visit_expr(&mut self, e: &AExpr) {
                if let AExpr::IncDec { operand, .. } = e {
                    if let AExpr::Ident(id) = &**operand {
                        self.0.push(id.name.clone());
                    }
                }
            }
        }
        let names = {
            let retyped = |s: Span| self.ctx.checked.retypes.contains_key(&self.key(s));
            let mut written = Written(Vec::new(), &retyped);
            if let Some(c) = cond {
                salvo_syntax::visit::walk_expr(&mut written, c);
            }
            salvo_syntax::visit::walk_block(&mut written, body);
            written.0
        };
        for name in names {
            let Some(b) = self.lookup(&name).cloned() else { continue };
            if let Some((root, ty)) = self.storage.get(&b.local).cloned() {
                if root != b.local {
                    self.unnarrow(&name, &root, &ty);
                }
            }
        }
    }

    /// [ir-narrow] A read of a name the flow narrowed (a `narrowed_reads`
    /// entry) goes through a narrowing binding: the one an enclosing
    /// arm introduced, or a fresh one justified by the last branch, which the
    /// flow said left on the other arm.
    fn narrowed_local(&mut self, name: &str, bound: &Bound, span: Span) -> Local {
        let Some(declared) = self.ctx.checked.flow_stored(self.key(span)) else {
            return bound.local.clone();
        };
        // [union-arm-reading] A name narrowed to one arm held as its union reads the narrowing's
        // payload: the narrowing binds the payload, and the read wraps it back into the arm
        // where the arm is wanted (`Builder::payload_read`).
        let logical = self.arm_payload_ty(span).unwrap_or_else(|| self.ty_of(span));
        // [union-recursive] Under a narrowing the declared type can be the payload again (`Wrap
        // Expr?` narrowed past `None` is an `Expr`): it is the declared type only at the root.
        let at_root = self.storage.get(&bound.local).is_none_or(|(r, _)| *r == bound.local);
        if at_root && self.current_test.is_none() && !logical.is_unknown() && same_repr(&self.ctx.ir_ty(declared), &logical) {
            // An arm whose payload is the union itself, reached past an exit (`if e !is Neg {
            // return 0 }`): nothing at the read says which arm, and read in place it is the
            // whole value. The flow's arm fact says so.
            let arm = self.ctx.checked.narrowed_reads.get(&self.key(span)).and_then(|n| n.arm.as_ref());
            let raw = self.ctx.checked.ty_of(self.file_idx, span).map(|t| t.strip_quals().clone());
            if (arm.is_some() || raw.is_some_and(|t| t.is_one_arm_subset() || matches!(t, Ty::Tagged { .. }))) && declared.is_union_like() {
                self.error(span, messages::union_recursive_narrow_after(name));
                return bound.local.clone();
            }
        }
        if logical.is_unknown() || (at_root && same_repr(&self.ctx.ir_ty(declared), &logical)) || same_repr(&bound.ty, &logical) {
            return bound.local.clone();
        }
        // [qual-retype] [str-drop-mut] A builder read as the plain type (a
        // place re-typed `-Mut`) is no narrowing: the read is the builder, and
        // the checker's `Mut` drop at the read converts it [ir-coerce].
        if crate::types::drops_only_mut(&bound.ty, &logical) {
            return bound.local.clone();
        }
        // A narrowing binding for the whole declared type is in scope under
        // this name already when `bound.ty == logical`; otherwise make one.
        let local = self.fresh(name);
        let because = match (self.current_test, self.last_branch) {
            (Some(j), _) => j,
            (None, Some(b)) => Justification::After { branch: b, arm: 0 },
            (None, None) => Justification::After { branch: NodeId(0), arm: 0 },
        };
        // [union-nominal] A narrowing into an arm of a union that is itself an arm (`c !is
        // Timeout` then an exit, on `(Timeout | Late) | Other`) goes through that arm first: a
        // backend reads one level of a union at a time.
        let mut from = Place { root: bound.local.clone(), steps: Vec::new() };
        let mut from_ty = bound.ty.clone();
        // [union-arm-reading] One arm held as its union, read out of a value holding that union
        // as one of its own arms (the optional a `?:` narrows past `None`): the narrowing reaches
        // the union first, then reads the arm's payload out of it.
        let raw = self.ctx.checked.ty_of(self.file_idx, span).cloned();
        if let Some((raw, arm)) = raw.as_ref().and_then(|r| r.strip_quals().tagged_arm().map(|a| (r, a))) {
            let union = super::erased::erase(raw);
            let held: Vec<Ty> = bound.ty.strip_quals().value_arms().into_iter().cloned().collect();
            if !same_repr(&bound.ty, &union) && held.len() == 1 && same_repr(&held[0], &union) {
                let step = self.fresh("__arm");
                let id = self.id();
                self.pending.push(Stmt::Narrow { trace: None, id, local: step.clone(), ty: held[0].clone(), from, from_ty, because });
                let id = self.id();
                self.pending.push(Stmt::Narrow { trace: None, id, local: local.clone(), ty: logical.clone(), from: Place { root: step.clone(), steps: Vec::new() }, from_ty: held[0].clone(), because: Justification::Held { arm, bound: false } });
                self.held_union.insert(local.clone(), (step, held[0].clone()));
                self.rebind(name, local.clone(), logical);
                return local;
            }
        }
        // [union-narrow-arm] A narrowing to one tagged arm (`w` after `w = u`, `u` of `Count Int` in
        // `Int | Count Int`) goes through the arm itself: its payload's type alone can name another
        // arm.
        let tagged = self.ctx.checked.narrowed_reads.get(&self.key(span)).and_then(|n| n.arm.as_ref()).and_then(|arm| match arm.strip_quals() {
            Ty::Subset { ceiling, arms, .. } if arms.len() == 1 => arms.iter().next().map(|i| ceiling.arm_ty(i)).filter(|a| matches!(a, Ty::Tagged { .. })),
            t @ Ty::Tagged { .. } => Some(t.clone()),
            _ => None,
        });
        // The arm as the storage's type holds it, found by its tag; only where the payload's type
        // is not enough to name it (another arm reads as the same type).
        let held: Vec<Ty> = bound.ty.strip_quals().value_arms().into_iter().cloned().collect();
        let tagged = tagged.and_then(|a| match a {
            // The IR spells a tag as a qualifier of its payload [tag-ir].
            Ty::Tagged { tag, .. } => held.iter().find(|h| matches!(h.strip_quals(), Ty::Tagged { tag: t, .. } if *t == tag) || h.quals().first().is_some_and(|q| q.name == tag)).cloned(),
            _ => None,
        });
        let needed = |arm: &Ty| held.iter().any(|a| a != arm && same_repr(a, &logical));
        if let Some(arm) = tagged.filter(|a| *a != logical && needed(a)) {
            let held = self.fresh("__arm");
            let id = self.id();
            self.pending.push(Stmt::Narrow { trace: None, id, local: held.clone(), ty: arm.clone(), from, from_ty, because });
            from = Place { root: held, steps: Vec::new() };
            from_ty = arm;
        }
        // [option-arms] A name narrowed to `Option`'s `Some` of an optional (`b` of `IntOrStr??`
        // past `None`, then past `Int`) is stored at the outer optional: the narrowing reaches the
        // `Some`'s payload first, one level of optional at a time.
        if raw.as_ref().is_some_and(|r| r.strip_quals().is_option_some()) {
            if from_ty.strip_quals().has_none_arm() {
                let inner = from_ty.strip_quals().without_none();
                if inner.has_none_arm() && logical.has_none_arm() && !same_repr(&inner, &logical) && !same_repr(&from_ty, &logical) {
                    let held = self.fresh("__reach");
                    let id = self.id();
                    self.pending.push(Stmt::Narrow { trace: None, id, local: held.clone(), ty: inner.clone(), from, from_ty, because });
                    from = Place { root: held, steps: Vec::new() };
                    from_ty = inner;
                }
            }
        }
        for step in nested_arm_path(&bound.ty, &logical) {
            let held = self.fresh("__reach");
            let id = self.id();
            self.pending.push(Stmt::Narrow { trace: None, id, local: held.clone(), ty: step.clone(), from, from_ty, because });
            from = Place { root: held, steps: Vec::new() };
            from_ty = step;
        }
        let id = self.id();
        self.pending.push(Stmt::Narrow { trace: None,
            id,
            local: local.clone(),
            ty: logical.clone(),
            from,
            from_ty,
            because,
        });
        self.rebind(name, local.clone(), logical);
        local
    }

    /// [union-arm-reading] The payload's IR type a read at `span` names when the checker types it
    /// as one arm held as its union (`Ty::tagged_arm`).
    pub(crate) fn arm_payload_ty(&self, span: Span) -> Option<Ty> {
        let raw = self.ctx.checked.ty_of(self.file_idx, span)?;
        raw.strip_quals().tagged_arm()?;
        crate::check::arm_payload(&raw).map(|p| super::erased::erase(&p))
    }

    /// [union-arm-reading] Whether the value read at `span` is one arm held as its union whose
    /// payload moves for free (`Verdict.Good` of `Good Int`): it is copied where it is read, so
    /// the read leaves its storage as it was.
    pub(crate) fn arm_copied(&self, span: Span) -> bool {
        self.ctx.checked.ty_of(self.file_idx, span).is_some_and(|t| t.strip_quals().tagged_arm().is_some() && crate::types::moves_for_free(t))
    }

    /// The type `local` is bound at, while a name in scope is bound to it.
    pub(crate) fn bound_ty(&self, local: &Local) -> Option<Ty> {
        self.scopes.iter().rev().find_map(|s| s.values().find(|b| b.local == *local).map(|b| b.ty.clone()))
    }

    /// [union-arm-reading] Whether `local` is a narrowing binding (not the name's storage).
    pub(crate) fn is_narrowing(&self, local: &Local) -> bool {
        self.storage.get(local).is_some_and(|(root, _)| root != local)
    }

    /// [qual-retype] [str-drop-mut] The statements binding `local` (at `ty`)
    /// to the arm `arm_ty` of `from`: a narrowing, or — when the binding is
    /// the arm with its `Mut` dropped — a narrowing to the
    /// builder and the `Mut` drop that makes the binding's plain value
    /// [ir-coerce], since no narrowing changes a representation.
    pub(crate) fn bind_arm(&mut self, local: Local, ty: Ty, from: Place, from_ty: Ty, arm_ty: Option<Ty>, because: Justification, binding: &salvo_syntax::ast::Ident) -> Vec<Stmt> {
        let id = self.id();
        match arm_ty.filter(|a| crate::types::drops_only_mut(a, &ty)) {
            Some(arm) => {
                let held = self.fresh(&local.0);
                let lid = self.id();
                self.note_narrow_bind(lid, binding);
                let read = Expr { ty: arm.clone(), span: Span::default(), kind: ExprKind::Read { place: Place { root: held.clone(), steps: Vec::new() }, consume: false, moved: false } };
                let dropped = Expr { ty: ty.clone(), span: Span::default(), kind: ExprKind::DropMut { value: Box::new(read) } };
                vec![Stmt::Narrow { trace: None, id, local: held, ty: arm, from, from_ty, because }, Stmt::Let { id: lid, local, ty, value: dropped }]
            }
            None => {
                self.note_narrow_bind(id, binding);
                vec![Stmt::Narrow { trace: None, id, local, ty, from, from_ty, because }]
            }
        }
    }

    /// [ir-retype] [qual-retype] `place ::= L`: the re-typing node of the
    /// place, from what the checker recorded at the statement. The place's
    /// binding moves to a new local only where its type changes other than
    /// by `Mut` (a wrapper the re-typing peels off a narrowed field): `Mut`
    /// is a qualifier a backend may represent [ir-types], so whether its drop
    /// needs code is the backend's, read off `steps`, and every later read
    /// converts as it needs [str-drop-mut].
    fn retype_stmt(&mut self, target: &AExpr, span: Span) -> Vec<Stmt> {
        let Some(fact) = self.ctx.checked.retypes.get(&self.key(span)) else { return Vec::new() };
        // A refused re-typing (one of a place typed `Never` is refused without
        // a word) re-types nothing.
        if fact.view.is_unknown() {
            return Vec::new();
        }
        let view = self.ctx.ir_ty(&fact.view);
        let reads = self.ctx.ir_ty(&fact.ty);
        let steps: Vec<crate::check::ConvertStep> = fact
            .steps
            .iter()
            .map(|s| match s {
                crate::check::ConvertStep::DropMut { from } => crate::check::ConvertStep::DropMut { from: self.ctx.ir_ty(from) },
                other => other.clone(),
            })
            .collect();
        let because = match (self.current_test, self.last_branch) {
            (Some(j), _) => j,
            (None, Some(b)) => Justification::After { branch: b, arm: 0 },
            (None, None) => Justification::After { branch: NodeId(0), arm: 0 },
        };
        let mut_free = |t: &Ty| -> Ty {
            let m: std::collections::HashSet<String> = ["Mut".to_string()].into_iter().collect();
            match t.union_form() {
                UnionForm::Arms(_) => t.map_union_arms(|a| a.clone().remove_quals(&m)),
                UnionForm::One(other) => other.clone().remove_quals(&m),
            }
        };
        let rebinds = |from: &Ty| !from.is_unknown() && !same_repr(&mut_free(from), &mut_free(&view));
        match target {
            AExpr::Ident(id) => {
                let Some(bound) = self.lookup(&id.name).cloned() else { return Vec::new() };
                let from = Place { root: bound.local.clone(), steps: Vec::new() };
                let id_ = self.id();
                let local = rebinds(&bound.ty).then(|| {
                    let local = self.fresh(&id.name);
                    self.rebind(&id.name, local.clone(), view.clone());
                    local
                });
                vec![Stmt::Retype { id: id_, local, ty: view, reads, from, from_ty: bound.ty, steps, because }]
            }
            AExpr::Field { .. } | AExpr::TupleIndex { .. } => {
                let Some(place) = self.stored_place_of(target) else { return Vec::new() };
                let (from, from_ty) = match self.place_alias(&place) {
                    Some(Expr { ty, kind: ExprKind::Read { place: p, .. }, .. }) => (p, ty),
                    _ => {
                        let stored = self.ctx.checked.flow_stored(self.key(target.span())).cloned().unwrap_or_else(|| self.ctx.checked.expr_ty.get(&self.key(target.span())).cloned().unwrap_or(Ty::Unknown));
                        (place.clone(), self.ctx.ir_ty(&stored))
                    }
                };
                let local = rebinds(&from_ty).then(|| {
                    let local = self.fresh("__retyped");
                    self.scoped_aliases.push((self.scopes.len(), place, local.clone(), view.clone()));
                    local
                });
                let id = self.id();
                vec![Stmt::Retype { id, local, ty: view, reads, from, from_ty, steps, because }]
            }
            _ => Vec::new(),
        }
    }

    /// A narrowing binding at the top of an arm: `name` is the subject's
    /// name (or the `is` binding's), `ty` the arm's type.
    pub(crate) fn narrow_in_arm(&mut self, name: &str, from: Place, from_ty: Ty, ty: Ty, because: Justification) -> Stmt {
        debug_assert!(!ty.is_none_ty());
        let local = self.fresh(name);
        self.rebind(name, local.clone(), ty.clone());
        let id = self.id();
        Stmt::Narrow { trace: None, id, local, ty, from, from_ty, because }
    }

    pub(crate) fn set_last_branch(&mut self, id: NodeId) {
        self.last_branch = Some(id);
    }

    pub(crate) fn with_test<T>(&mut self, j: Option<Justification>, f: impl FnOnce(&mut Self) -> T) -> T {
        let saved = std::mem::replace(&mut self.current_test, j);
        let out = f(self);
        self.current_test = saved;
        out
    }
}

/// Expressions that are statements by shape: lowered through `expr_stmt`
/// even in tail position, since they produce no value of their own.
fn is_statement_expr(e: &AExpr) -> bool {
    matches!(e, AExpr::While { .. } | AExpr::For { .. }) && false
}

/// [assign-tuple] Types the element of the lowered tuple `v` that `path`
/// reaches (and the tuples along it) as `ty`, the borrowing place's type,
/// where the right side is written out.
fn lend_slot(v: &mut Expr, path: &[usize], ty: &Ty) {
    let Some((&i, rest)) = path.split_first() else { return };
    let ExprKind::Tuple(es) = &mut v.kind else { return };
    let Some(e) = es.get_mut(i) else { return };
    lend_slot(e, rest, ty);
    let elem_ty = if rest.is_empty() { ty.clone() } else { e.ty.clone() };
    if let Ty::Tuple(ts) = &mut v.ty {
        if let Some(t) = ts.get_mut(i) {
            *t = elem_ty;
        }
    }
}

/// [assign-tuple] A written-out tuple typed by its elements as lowered, so a
/// conversion of an element to its place's type is the temporary's type.
fn retype_tuple(v: &mut Expr) {
    let ExprKind::Tuple(es) = &mut v.kind else { return };
    for e in es.iter_mut() {
        retype_tuple(e);
    }
    v.ty = Ty::Tuple(es.iter().map(|e| e.ty.clone()).collect());
}

/// [union-nominal] The unions between `from` and `to` when `to` is no arm of `from` but an
/// arm of one of its arms (at any depth), outermost first; empty when `to` is an arm of
/// `from` itself, or reached no other way.
fn nested_arm_path(from: &Ty, to: &Ty) -> Vec<Ty> {
    fn walk(from: &Ty, to: &Ty, depth: usize) -> Option<Vec<Ty>> {
        let arms = from.strip_quals().value_arms();
        if arms.iter().any(|a| same_repr(a, to)) {
            return Some(Vec::new());
        }
        if depth > 4 {
            return None;
        }
        let mut hits = arms.iter().filter(|a| a.is_union_like()).filter_map(|a| walk(a, to, depth + 1).map(|mut rest| {
            rest.insert(0, (*a).clone());
            rest
        }));
        let first = hits.next()?;
        // Two arms that reach it: no one path is right, so none is taken.
        hits.next().is_none().then_some(first)
    }
    if !from.strip_quals().is_union_like() || to.is_union_like() {
        return Vec::new();
    }
    walk(from, to, 0).unwrap_or_default()
}

/// [union-arm-reading] The payload one arm `raw` holds, one level down: a payload that is itself one
/// arm held as its union is that arm, read out by a narrowing of its own.
fn level_payload(raw: &Ty) -> Option<Ty> {
    let full = crate::check::arm_payload(raw)?;
    Some(match raw.strip_quals() {
        Ty::Subset { ceiling, arms, .. } => match arms.iter().next() {
            Some(i) if ceiling.arm_payload(i).strip_quals().tagged_arm().is_some() => ceiling.arm_payload(i),
            _ => full,
        },
        _ => full,
    })
}
