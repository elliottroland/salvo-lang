//! [flow-use-after-move] The IR's use-after-move pass (03-generate-02-flow,
//! the pipeline record R8): per path, the set of wholly moved locals, and the places
//! moved *out of* each local [fate-partial-move]; a later read of either is
//! the error. It is the only use-after-move diagnostic (since piece 3a the
//! checker reports no consumed read, since piece 3b no partial-move use,
//! and since piece 3c no poisoned read [fate-poison]): `ir::analyze` runs
//! it per declaration, and `tests/flow_tests.rs` pins it.
//!
//! [fate-partial-move] A `Read { consume: true }` of a projection (not
//! `moved`) moves that place out of its root's storage — composed through
//! narrowings of projections, and for the move through any binding of one —
//! and leaves the root usable. A read of the whole local is a use of it; a
//! read of a projection is a use when its place overlaps a moved one (is
//! under it or contains it — a sibling is not, at any depth;
//! [`crate::place::Place::overlaps`]). Assigning a projection puts back
//! what it covers once its value is read (a read of the moved place in the
//! value is a use, `p.tags = f(p.tags)`); assigning the whole local puts
//! back everything; joins union the places.
//!
//! What moves a local: a `Read { consume: true }` of the whole local (no
//! steps) whose value does not move for free
//! ([`crate::types::moves_for_free`] of the read's own type, or of the
//! declared type: a Copy scalar, a union narrowed to one included, is
//! copied [copy-scalar-free]); a `Read { moved: true }` — a move the
//! checker made that emission does not (a fn value given to a consuming
//! parameter, a projection taking its root) —
//! of the place's root, whatever its type (but a whole read whose own type
//! is a Copy scalar: the checker marks a narrowed union by its declared
//! type); a `Call { target:
//! FnRef::Local(l), moved: true }` of `l` (a `once` fn called), after its
//! arguments; and a lambda `Capture { consumed: true }`, at the lambda. What
//! uses one: any read of a place rooted at it, consumed or not, at any depth
//! of steps, and a call of it. What revives one: an assignment of the whole
//! local, and a fresh `Let` of it.
//!
//! The joins and the loops are **dataflow over paths** (R8 piece 5, ROADMAP
//! 0o): until then they mirrored the checker's rules, unsound corners
//! included, so its diagnostics could be switched off; the pass's rules
//! are now its own, and the checker's joins only keep its narrowing and its
//! fate links.
//!
//! [fate-poison] [fate-move-mode] **Poisoned reads** (R8 piece 3c). Per path
//! the pass also keeps the fate links of every borrow-mode binding — the
//! checker's (`FnDecl::fate`, from `Checked::bind_facts` as the decision has
//! the binding [fate-move-mode]: by the binding's statement, or an
//! assignment's value), flattened to the roots, each at
//! the projection of its root the value came from. An event on a root
//! poisons every other local linked to it at an overlapping path
//! [fate-field-disjoint]: a move (whole, at `[]`; a projection moved out,
//! at its path, on the place's storage and on every root the locals on the
//! way are linked to — the checker's `projection_move`), a reassignment of
//! the whole local (after its value), and a mutation, which the IR cannot
//! see and the checker records (`Checked::fate_mutations`: a call's `Mut`
//! argument, applied after the call; an assignment through a projection,
//! before its value), with what it spares — the acting handle, a handle to
//! the mutated thing itself under a contents mutation [deduce-field], the
//! handles a live `Disjoint` claim proves apart [fate-elem-distinct]. A poisoned
//! local is gone like a moved one (it replaces a move as the reason; a
//! join keeps the first path's poison over a plain move); a read of it
//! names the root and the event. A move-mode binding (`FateFacts::bound`:
//! the links it took ownership through — the IR does not always read its
//! root as a move, `let m = o ?: unreachable!()`) takes ownership at the
//! binding: what was derived from each root it took is poisoned, and a
//! later read of a root it took whole names the binding. Links are by
//! variable: a fresh binding of a name turns the links to its earlier
//! binding into links to no local (`GONE`, the checker's links are by id),
//! which poison nothing but still name the binding that made them. A fresh
//! binding or a reassignment revives, and sets the local's new links; a
//! loop re-walks when the links changed, as when the moves did.
//!
//! * The walk is sequential over every statement of a block, including the
//!   dead ones after a `return`/`break`/`continue` (the checker walks them
//!   too). A block *leaves* when any of its statements does.
//! * A `Branch`/`Switch` forks the state per arm; the arms that fall through
//!   are joined by union (moved on any path is moved); when every arm leaves
//!   the set is the one before the arms. An assignment revives its local on
//!   the path it runs on, so an arm that assigns and then moves leaves it
//!   moved, and an arm that assigns and leaves revives nothing after it.
//! * A loop's top-of-iteration state is the entry state joined with every
//!   back edge — the body's end state when the body falls through (a body
//!   that always leaves has none), and every `continue`'s — and the body is
//!   walked again until that state stops changing. The state after a
//!   `Loop` is its `break`s' joined (none: it never falls through, only
//!   `return`s leave it); after a `ForEach`, the top state's joined with
//!   them, since it also leaves at the top.
//! * A narrowing binding of a whole local (`Narrow`, `Alias`) is the same
//!   storage: moving it moves the local. A narrowing justified by a test *of
//!   that local* where it is made (a `Test`, an arm whose condition tests
//!   it, a switch on it) starts alive even when the local was moved — the
//!   checker re-narrows the variable at the test, which is where it reports
//!   the use; any other (`After` a branch, an enclosing arm that tested
//!   something else, a loop value, a claim) inherits the local's state.
//! * A lambda body is walked from the enclosing set (a read of a moved
//!   capture is a use), as its own loop context; what it moves stays inside.
//!
//! [fate-move-mode] **The bindings' modes** (R8 piece 8; the checker's walk
//! decided them until then). `decide` walks a declaration built with every
//! binding borrow-mode: at each move or mutation of a derived local
//! (`FateFacts::uses`, the checker's record of where one is), every binding
//! behind it — the local's own, then its roots' back along the chain as the
//! links stand on that path — that may take ownership (`FateFacts::eligible`,
//! the checker's judgment at the binding) does. The builder then builds the
//! declaration again from that `Decision`: a move-mode binding's value is read as
//! a move, the loops whose binding it takes iterate by value, and its links
//! are what it took ownership through (`FateFacts::bound`). `decide` also
//! keeps the virtual places [deduce-field]: a candidate at a mutation event
//! whose binding has not taken ownership on that path, and, for a
//! fields-declaring call's survivor, whose local is still live there. The
//! check walk reports a move or mutation of a derived local none of whose
//! own bindings may take ownership as the S1 error [fate-derived-readonly],
//! and does not make that move.
//!
//! [flow-use-after-move] An assignment through a projection writes into its
//! root, so a root moved or poisoned there is a use, as is a place strictly
//! inside one moved out (R8 piece 8).
//!
//! [linear-state] In a handler member (or `init`) the pass also checks that
//! an activation leaves its state whole (R8 piece 7, the checker's
//! `check_state_whole` until then): at a `return` (after its value) and at
//! the end of a body that falls off it, a state field holding obligations
//! (`FateFacts::linear_state`) moved out of on the path, wholly or in part,
//! is the error. An assignment over such a field while it is not moved out
//! drops the obligations it holds, the ledger's "assigning drops" error for a
//! field the ledger does not track.

use std::collections::{BTreeMap, HashMap, HashSet};
use crate::types::UnionForm;

use salvo_syntax::messages::{self, Message};

use super::nodes::*;
use crate::check::{FlowLink, FlowMutation};

/// One use of a moved local: where it was read, its name as written, and
/// where it was moved.
pub struct FlowDiagnostic {
    pub span: Span,
    pub message: String,
    /// [diag-id] The message's id: `render` keeps it.
    pub id: &'static str,
    /// The local as written (`x`, not the builder's `x~2`).
    pub local: String,
    /// The move this read comes after.
    pub moved_at: Span,
    /// [fate-partial-move] A read of a value something was moved *out of*,
    /// rather than of a value moved wholly.
    pub part: Option<PartUse>,
    /// [fate-poison] A read of a value poisoned by an event on a root it
    /// shares fate with, or of a root a move-mode binding took
    /// [fate-move-mode]; `moved_at` is then the event, or the binding.
    pub poison: Option<PoisonUse>,
    /// [linear-state] Not a use: an exit from a handler member (`what` it
    /// does, "return" or "end this member") that leaves the state field
    /// `local` with a hole — moved out of, wholly or in part, on this path.
    pub hole: Option<&'static str>,
    /// [fate-derived-readonly] Not a use of something gone: a move or
    /// mutation of a derived value whose binding stays borrow-mode (no
    /// binding behind it may take ownership) — the S1 error, as the
    /// checker words it.
    pub readonly: bool,
    /// [proj-query] [proj-assert] Not a use: what a `proj?` or `proj!`
    /// found of its place's roots there.
    pub probe: Option<Probe>,
}

/// [proj-query] [proj-assert] What a probe found: the place as written, each
/// root of its value, and — when the value itself was moved or taken — that
/// instead; `expect` is a `proj!`'s roots.
#[derive(Clone, Debug)]
pub struct Probe {
    pub shown: String,
    pub roots: Vec<ProbeRoot>,
    pub gone: Option<(String, Span)>,
    pub expect: Option<Vec<String>>,
    /// [proj-mixed] The value is owned on some path: `None` is one of its roots.
    pub owns: bool,
}

/// [proj-query] One root of a probed value: its name as written, where the
/// value sits in it (` at [?]`, ` at .name`, or nothing for the whole root;
/// ` at ?` unknown), where it sits in the value (` in .1`), and the event
/// that poisoned it there, if one did. `out_of_scope`: a link to an earlier
/// binding of the name, which no local is any more.
#[derive(Clone, Debug)]
pub struct ProbeRoot {
    pub root: String,
    pub place: String,
    /// [proj-root-path] The link's path out of the root, where known: what
    /// a `proj!` root written as a path (`t.members`) is matched against.
    pub steps: Option<Vec<crate::place::Step>>,
    pub event: Option<ProbeEvent>,
    pub out_of_scope: bool,
}

/// [proj-query] What poisoned a root: `word` is the event (`mutated`,
/// `written`, `moved`, `reassigned`), `root` the root it happened to, `at`
/// where (its line), `text` the source the message quotes for a mutation (a
/// call, or the handle a write went through), and `arms` whether only the value's
/// projection arms were poisoned [fate-mixed-arm].
#[derive(Clone, Debug, PartialEq)]
pub struct ProbeEvent {
    pub word: &'static str,
    pub root: String,
    pub at: Span,
    pub text: Option<Span>,
    pub arms: bool,
}

impl ProbeRoot {
    /// Live: no event poisoned it, and it is a local in scope.
    pub fn live(&self) -> bool {
        self.event.is_none() && !self.out_of_scope
    }
}

impl Probe {
    /// The roots the value has live, by written name, each once, sorted.
    pub fn live(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        if self.gone.is_some() {
            return out;
        }
        for r in self.roots.iter().filter(|r| r.live()) {
            if !out.contains(&r.root) {
                out.push(r.root.clone());
            }
        }
        out.sort();
        out
    }

    /// The report: each root and its state, `None` for none. `at` answers a
    /// span's line, and its source as the message quotes it.
    pub fn report(&self, at: &dyn Fn(Span) -> (u32, String)) -> String {
        if let Some((what, span)) = &self.gone {
            return format!("{what} at line {}", at(*span).0);
        }
        if self.roots.is_empty() {
            return "None".to_string();
        }
        let shown: Vec<String> = self
            .roots
            .iter()
            .map(|r| {
                let head = format!("{}{}", r.root, r.place);
                if r.out_of_scope {
                    return format!("{head} out of scope");
                }
                let Some(e) = &r.event else { return format!("{head} live") };
                let on = if e.arms { " on its projection arms" } else { "" };
                let line = at(e.at).0;
                let by = match (e.word, e.text) {
                    ("mutated", Some(t)) => format!("`{}`", at(t).1),
                    ("written", Some(t)) => format!("writing through `{}`", at(t).1),
                    ("moved", _) => format!("moving `{}`", written_name(&e.root)),
                    ("reassigned", _) => format!("reassigning `{}`", written_name(&e.root)),
                    (word, _) => format!("`{}` {word}", written_name(&e.root)),
                };
                format!("{head} poisoned{on} by {by} at line {line}")
            })
            .collect();
        shown.join(", ")
    }

    /// [proj-assert] A `proj!` whose roots are not the live ones, or whose
    /// value is gone (moved, taken, moved out of): its refusal, else `None`.
    /// A `proj?` never fails.
    pub fn mismatch(&self, at: &dyn Fn(Span) -> (u32, String)) -> Option<Message> {
        let expect = self.expect.as_ref()?;
        // A value that is gone has no roots to assert, not none.
        if self.gone.is_some() {
            return Some(messages::proj_assert_gone(&self.shown, &self.report(at)));
        }
        let mut want: Vec<String> = expect.clone();
        want.sort();
        want.dedup();
        let mut live = self.live();
        // [proj-mixed] A value owned on some path has `None` among its roots.
        if self.owns && !live.is_empty() {
            live.push("None".to_string());
            live.sort();
        }
        if live == want {
            return None;
        }
        // [proj-root-path] A root written as a path holds of a live root in
        // that variable whose path runs through it, and covers it.
        let within = |r: &ProbeRoot, w: &str| {
            let steps = salvo_syntax::roots::root_steps(w);
            r.root == salvo_syntax::roots::root_head(w)
                && r.steps.as_ref().is_some_and(|p| p.len() >= steps.len() && p.iter().zip(&steps).all(|(s, w)| matches!(s, crate::place::Step::Field(f) if f == w) || matches!(s, crate::place::Step::Index(i) if i.to_string() == *w)))
        };
        let live_roots: Vec<&ProbeRoot> = if self.gone.is_some() { Vec::new() } else { self.roots.iter().filter(|r| r.live()).collect() };
        if want.iter().any(|w| w.contains('.')) && want.iter().all(|w| live_roots.iter().any(|r| within(r, w))) && live_roots.iter().all(|r| want.iter().any(|w| within(r, w))) {
            return None;
        }
        let list = |xs: &[String]| if xs.is_empty() { "None".to_string() } else { xs.iter().map(|x| format!("`{x}`")).collect::<Vec<_>>().join(" ") };
        Some(messages::proj_assert_mismatch(&self.shown, &list(&live), &list(&want), &self.report(at)))
    }
}

/// [proj-query] The source a probe report quotes for an event: its text
/// with its whitespace collapsed, a call's arguments after the first
/// shortened to `…`, and anything long cut.
pub fn event_text(source: &str) -> String {
    let text: String = source.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut out = text.clone();
    if let (Some(open), true) = (text.find('('), text.ends_with(')')) {
        let mut depth = 0usize;
        for (i, c) in text.char_indices().skip(open + 1) {
            match c {
                '(' | '[' | '{' => depth += 1,
                ')' | ']' | '}' if depth > 0 => depth -= 1,
                ',' if depth == 0 => {
                    out = format!("{}, …)", &text[..i]);
                    break;
                }
                _ => {}
            }
        }
    }
    if out.chars().count() > 40 {
        out = format!("{}…", out.chars().take(39).collect::<String>());
    }
    out
}

/// [fate-partial-move] What still reads a place copied away
/// (`PoisonUse::Copied`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CopiedSubject {
    /// The local reporting it.
    Local,
    /// A `for`'s pass over the place.
    Loop,
    /// A handler a `use` bound over it.
    Handler,
}

/// [fate-poison] Why a read of a value that is not moved itself is a use of
/// a value that is gone.
#[derive(Clone, Debug, PartialEq)]
pub enum PoisonUse {
    /// The value was bound from `root` (borrow-mode) and `root` was then
    /// `event` (`moved`, `mutated`, `reassigned`), through the handle `by` when it names one.
    Shared { root: String, event: &'static str, by: Option<String> },
    /// [fate-move-mode] The value is the root `binding` was bound from, and
    /// the binding took ownership.
    BoundAway { binding: String },
    /// A `for`'s next step, after `root`, which the loop walks, was `event`
    /// inside it: the pass is a view of `root`.
    LoopSource { root: String, event: &'static str },
    /// [fate-held] A call through a handler a `use` bound, after `root`,
    /// which the handler holds, was `event`.
    Handler { root: String, event: &'static str },
    /// [fate-partial-move] The value views `place`, whose immutable data
    /// was then handed to a consuming position as a copy; `remedy` is the
    /// copy written out. `subject` says what still reads it: a local, a
    /// loop's pass, a handler.
    Copied { subject: CopiedSubject, place: String, remedy: String },
}

/// [fate-partial-move] What a use of a partially moved value read, and
/// what had left: `place` is the place read (`p` for the whole value,
/// `p.tags` for an overlapping one), `moved` the place moved out (`p.tags`),
/// both as written.
pub struct PartUse {
    pub place: String,
    pub moved: String,
    /// Whether the read is of the whole value (the place is the root).
    pub whole: bool,
    /// [flow-use-after-move] Not a read: an assignment into `place`, which
    /// lies inside the moved place.
    pub write: bool,
}

impl FlowDiagnostic {
    /// The message a gate shows, naming where the move was: `content` is
    /// the source of the file the diagnostic is in (a move is always in the
    /// same declaration as its use). [diag-id] Its id is the diagnostic's.
    pub fn render(&self, content: &str) -> Message {
        if self.hole.is_some() || self.readonly {
            return Message { id: self.id, text: self.message.clone() };
        }
        let (line, _) = salvo_syntax::span::span_line_col(content, self.moved_at);
        if let Some(p) = &self.poison {
            return poison_message(&self.local, p, &format!(" at line {line}"));
        }
        match &self.part {
            None => messages::flow_use_after_move_consumed(&self.local, Some(&line)),
            Some(p) => part_message(&self.local, p, &format!(" at line {line}")),
        }
    }

    /// A diagnostic at `span` saying `message`, about `local`, after the
    /// move at `moved_at`; nothing else set.
    fn new(span: Span, message: Message, local: String, moved_at: Span) -> Self {
        FlowDiagnostic { span, message: message.text, id: message.id, local, moved_at, part: None, poison: None, hole: None, readonly: false, probe: None }
    }
}

/// [fate-partial-move] The two shapes of a partial-move use: the whole
/// value (move the rest individually, or `copy` at the move) and a place
/// overlapping the moved one. `at` names the move (" at line 3"), or is
/// empty.
fn part_message(root: &str, p: &PartUse, at: &str) -> Message {
    if p.write {
        messages::flow_use_after_move_write_into_moved(&p.place, &p.moved, &root, &at)
    } else if p.whole {
        messages::fate_partial_move_whole_use(&root, &p.moved, &at)
    } else {
        messages::fate_partial_move_overlapping_use(&p.place, &p.moved, &root, &at)
    }
}

/// [fate-poison] [fate-move-mode] The two shapes of a poisoned read: a
/// derived value whose root an event ended, and a root a move-mode binding
/// took. `at` names the event or the binding (" at line 3"), or is empty.
fn poison_message(x: &str, p: &PoisonUse, at: &str) -> Message {
    match p {
        PoisonUse::BoundAway { binding } => messages::fate_move_mode_bound_away(&x, binding, &at),
        // [binder-projection] A write through another handle of the place names that handle.
        PoisonUse::Shared { root, event, by: Some(by) } => messages::fate_poison_shared_root(&x, root, &format!("{event} through `{}`", written_name(by)), &at),
        PoisonUse::Shared { root, event, by: None } => messages::fate_poison_shared_root(&x, root, event, &at),
        PoisonUse::LoopSource { root, event } => messages::fate_poison_loop_source(&written_name(root), event, &at),
        PoisonUse::Handler { root, event } => messages::fate_poison_handler(&written_name(root), event, &at),
        PoisonUse::Copied { subject, place, remedy } => {
            let subject = match subject {
                CopiedSubject::Local => format!("`{x}` cannot be used here: it views"),
                CopiedSubject::Loop => "this loop cannot take its next step: its pass views".to_string(),
                CopiedSubject::Handler => "this call cannot reach its handler: the handler holds a view of".to_string(),
            };
            messages::fate_partial_move_viewed_copy(&subject, place, &at, remedy)
        }
    }
}

/// Check every fn body of `program` (handler members and `init`s included).
pub fn check(program: &Program) -> Vec<FlowDiagnostic> {
    let mut out = Vec::new();
    for module in &program.modules {
        for decl in &module.decls {
            out.extend(check_one(decl));
        }
    }
    out
}

/// Check one declaration: a fn, or a handler's members.
pub fn check_one(decl: &Decl) -> Vec<FlowDiagnostic> {
    let mut out = Vec::new();
    match decl {
        Decl::Fn(f) => check_fn(f, &mut out),
        Decl::Impl(h) => {
            for f in h.init.iter().chain(h.members.iter()) {
                check_fn(f, &mut out);
            }
        }
        _ => {}
    }
    out
}

fn check_fn(f: &FnDecl, out: &mut Vec<FlowDiagnostic>) {
    let Some(body) = &f.body else { return };
    let mut w = Walker { fate: Some(&f.fate), ..Walker::default() };
    for p in &f.params {
        w.decl_ty.insert(p.local.0.clone(), p.ty.clone());
    }
    let mut moved = Moved::default();
    for (local, links) in &f.fate.params {
        moved.set_links(local, Some(links));
    }
    if w.walk_block(body, &mut moved) == Flow::FallsThrough {
        // [linear-state] Falling off the end of a member ends the activation.
        w.check_state_whole(f.fate.name_span, "end this member", &moved);
    }
    out.append(&mut w.out);
    // [proj-query] Each probe as the walk's last visit found it: a loop's
    // settled state.
    let mut probes: Vec<(Span, Probe)> = w.probes.into_iter().collect();
    probes.sort_by_key(|(s, _)| (s.expn, s.start));
    for (span, probe) in probes {
        let message = Message { id: "proj-query:roots", text: String::new() };
        out.push(FlowDiagnostic { probe: Some(probe), ..FlowDiagnostic::new(span, message, String::new(), span) });
    }
}

/// [fate-move-mode] Decides, over a declaration built with every binding
/// borrow-mode, which bindings take ownership: at every move or mutation of
/// a derived local (`FateFacts::uses`), each binding behind it — its own,
/// and its roots' back along the chain, as the links stand on that path —
/// that may take ownership does. Also [deduce-field] which bindings stay
/// virtual places: a candidate at a mutation event whose binding has not
/// taken ownership on that path (a binding decided at a later use is still
/// borrow-mode there), and, for a fields-declaring call's survivor, whose
/// local is still live. Adds to `out` (the bindings by their stamps, nodes
/// [node-id]); answers whether it decided anything, so the builder knows to
/// build the declaration again (the pipeline record D3.6).
pub fn decide(decl: &Decl, out: &mut Decision) -> bool {
    let mut any = false;
    let mut one = |f: &FnDecl| {
        let Some(body) = &f.body else { return };
        let mut w = Walker { fate: Some(&f.fate), deciding: true, ..Walker::default() };
        for p in &f.params {
            w.decl_ty.insert(p.local.0.clone(), p.ty.clone());
        }
        let mut moved = Moved::default();
        for (local, links) in &f.fate.params {
            moved.set_links(local, Some(links));
        }
        w.walk_block(body, &mut moved);
        if w.spared_read {
            out.spared.insert(f.id.clone());
            out.spared_locals.entry(f.id.clone()).or_default().extend(w.spared_locals.iter().cloned());
        }
        for stamp in &w.decided {
            any = true;
            out.decided.insert(*stamp);
            out.modes.insert(*stamp);
            for o in f.fate.origins.get(stamp).into_iter().flatten() {
                out.modes.insert(*o);
            }
        }
        for (stamp, place) in w.virtual_binds {
            any = true;
            out.virtual_binds.insert(stamp, place);
        }
        // The loops data was moved out of through their binding iterate by
        // value: the build reads a loop's mode by its iterable's node.
        for k in w.by_value {
            if out.modes.insert(k) {
                any = true;
            }
        }
    };
    match decl {
        Decl::Fn(f) => one(f),
        Decl::Impl(h) => {
            for f in h.init.iter().chain(h.members.iter()) {
                one(f);
            }
        }
        _ => {}
    }
    any
}

/// A projection path out of a local, in the checker's terms
/// ([`crate::place::Step`]: a field, a tuple position, an element at an
/// unknown index), so overlap is [`crate::place::Place::overlaps`].
type Path = Vec<crate::place::Step>;

/// The flow state on one path: the wholly moved locals, each with the span
/// of its move (or [fate-poison] the event that poisoned it); [fate-partial-move]
/// the places moved *out of* each local (keyed by its storage), in the
/// order they left, each with the span of its move; and [fate-link] the
/// fate links of each borrow-mode binding (by storage), as the checker
/// holds them.
#[derive(Clone, Default, PartialEq)]
struct Moved {
    whole: BTreeMap<String, Gone>,
    parts: BTreeMap<String, Vec<(Path, Span)>>,
    links: BTreeMap<String, Vec<FlowLink>>,
    /// [fate-move-mode] Deciding: the bindings a use on this path has made
    /// take ownership (by stamp) — from there on they hold no links, so no
    /// mutation can leave them a virtual place [deduce-field].
    decided_here: std::collections::BTreeSet<crate::check::Key>,
    /// [fate-move-mode] The `is` and `when` bindings in scope on this path,
    /// with their own links (`FateFacts::narrow_binds`): a use of one is
    /// derived through these, not through its subject's storage.
    own_links: BTreeMap<String, Vec<FlowLink>>,
    /// [fate-position] The positions of a local an event on a root it holds
    /// a borrow of only there poisoned (`zip`'s `.1`s after a change to
    /// `ys`): a read overlapping one is a poisoned use, any other stands.
    poisoned_at: BTreeMap<String, Vec<(Path, Gone)>>,
    /// [fate-position] The locals such an event spared: poisoned at a
    /// position, or derived from a value holding the root elsewhere (an
    /// `apart` link). A read of one stands only through this precision.
    spared: std::collections::BTreeSet<String>,
    /// [fate-mixed-arm] The locals of a mixed type (`Str in xs | Str`)
    /// an event poisoned on the arms that might be projections only: the
    /// tag test stays legal, and a read of the value narrowed to an owned
    /// arm stands.
    arm_poisoned: BTreeMap<String, Gone>,
    /// [fate-poison] Each tested local's storage as it stood at its latest
    /// `is` test or `when` on this path (`None` alive): a narrowing made by
    /// that test starts alive, but the builder places it at the narrowed
    /// local's first use, so an event between the test and that use
    /// (`if h !is None { remove_front(xs, 1); h.hp = 5 }`) still reaches it.
    at_test: BTreeMap<String, Option<Gone>>,
    /// [proj-query] Per local, each root an event poisoned it on, with where
    /// in the value the root sat and the event (the latest): what a probe
    /// reports per root. Nothing else reads it.
    root_events: BTreeMap<String, Vec<(Path, ProbeEvent)>>,
}

/// Why a local is unusable, and where it happened: moved, poisoned
/// [fate-poison], or taken by a move-mode binding [fate-move-mode].
#[derive(Clone, PartialEq)]
struct Gone {
    span: Span,
    why: Why,
}

#[derive(Clone, PartialEq)]
enum Why {
    /// Consumed (moved) itself.
    Moved,
    /// [fate-poison] Bound from `root`, which was then `event`; `by`, the handle the event was
    /// written through (another binder of the same arm), when it was one.
    Poisoned { root: String, event: &'static str, by: Option<String> },
    /// [fate-move-mode] A move-mode binding, `binding`, took it.
    BoundAway { binding: String },
}

impl Gone {
    fn moved(span: Span) -> Gone {
        Gone { span, why: Why::Moved }
    }
}

/// [fate-field-disjoint] Whether an event on `event` reaches a link at
/// `link`: either unknown overlaps everything.
fn overlaps_opt(link: Option<&[crate::place::Step]>, event: Option<&[crate::place::Step]>) -> bool {
    match (link, event) {
        (Some(a), Some(b)) => overlaps(a, b),
        _ => true,
    }
}

/// A link's path extended by `more` (`None` either way is unknown).
fn compose(base: Option<&[crate::place::Step]>, more: Option<&[crate::place::Step]>) -> Option<Path> {
    let (base, more) = (base?, more?);
    let mut out = base.to_vec();
    out.extend(more.iter().cloned());
    Some(out)
}

impl Moved {
    /// [fate-partial-move] `path` moved out of `root` at `span`; a place
    /// already moved keeps its first move.
    fn add_part(&mut self, root: &str, path: Path, span: Span) {
        let list = self.parts.entry(root.to_string()).or_default();
        if !list.iter().any(|(p, _)| *p == path) {
            list.push((path, span));
        }
    }

    /// A fresh binding of `local`: nothing moved, wholly or in part, and
    /// no fate links.
    fn forget(&mut self, local: &str) {
        self.whole.remove(local);
        self.parts.remove(local);
        self.links.remove(local);
        self.own_links.remove(local);
        self.poisoned_at.remove(local);
        self.spared.remove(local);
        self.arm_poisoned.remove(local);
        self.at_test.remove(local);
        self.root_events.remove(local);
        for es in self.root_events.values_mut() {
            for (_, e) in es.iter_mut() {
                if e.root == local {
                    e.root = format!("{local}{GONE}");
                }
            }
        }
        // A link names the variable it was made to: the checker's links are
        // by variable, so one to an earlier binding of this name (an earlier
        // iteration's `let`) is not to this one. It stays as a link to no
        // local (its name, `GONE`-suffixed), poisoning nothing, for the
        // binding that made it [fate-move-mode]: a use of the descendant
        // decides it too.
        for ls in self.links.values_mut() {
            for l in ls.iter_mut() {
                if l.root == local {
                    l.root = format!("{local}{GONE}");
                }
            }
            dedupe_links(ls);
        }
    }

    /// [fate-link] `local`'s links from now on: the checker's, or none.
    fn set_links(&mut self, local: &str, links: Option<&Vec<FlowLink>>) {
        match links {
            Some(ls) if !ls.is_empty() => {
                self.links.insert(local.to_string(), ls.clone());
            }
            _ => {
                self.links.remove(local);
            }
        }
    }
}

/// An IR projection step in the checker's place terms.
fn place_step(s: &Step) -> crate::place::Step {
    match s {
        Step::Field(f) => crate::place::Step::Field(f.clone()),
        Step::Tuple(i) => crate::place::Step::Index(*i),
        Step::Index(_) => crate::place::Step::Element,
    }
}

/// Whether `a` is a (may-alias) prefix of `b` — [`crate::place::Place::is_prefix_of`].
fn is_prefix(a: &[crate::place::Step], b: &[crate::place::Step]) -> bool {
    let place = |p: &[crate::place::Step]| crate::place::Place { root: String::new(), path: p.to_vec() };
    place(a).is_prefix_of(&place(b))
}

/// Whether two paths out of one root may name the same storage.
fn overlaps(a: &[crate::place::Step], b: &[crate::place::Step]) -> bool {
    is_prefix(a, b) || is_prefix(b, a)
}

/// A place as written: `p`, `p.tags`, `xs[?]`.
fn show_place(root: &str, path: &[crate::place::Step]) -> String {
    let mut out = root.to_string();
    for s in path {
        out.push_str(&s.to_string());
    }
    out
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Flow {
    FallsThrough,
    Leaves,
}

/// A binding of a projection: the local it is part of, and the path.
#[derive(Clone)]
struct PartOf {
    root: String,
    path: Path,
    /// A narrowing (`Narrow`): to the checker, a read through it reads the
    /// place itself. An `Alias` is a variable of its own there.
    view: bool,
}

/// The states a loop body leaves by: each `break`'s (the loop's exits) and
/// each `continue`'s (its back edge, with the body's end).
#[derive(Default)]
struct LoopExits {
    breaks: Vec<Moved>,
    continues: Vec<Moved>,
}

/// A cap on a loop's fixpoint: the state only grows (a join is a union),
/// so it settles long before; the cap only bounds a bug.
const MAX_LOOP_WALKS: usize = 32;

#[derive(Default)]
struct Walker<'f> {
    /// [fate-poison] The fn's flow-only facts.
    fate: Option<&'f FateFacts>,
    out: Vec<FlowDiagnostic>,
    /// Reported use spans: a read reached by several loop walks reports once.
    reported: HashSet<Span>,
    /// [fate-poison] The pass of the loop about to be walked (`start_pass`),
    /// and each pass's loop span, where its refusal points.
    next_pass: Option<String>,
    pass_spans: HashMap<String, Span>,
    /// Each local's declared type: a narrowing binding has its local's.
    decl_ty: HashMap<String, Ty>,
    /// A narrowing binding or alias of a whole local → that local.
    alias_of: HashMap<String, String>,
    /// A narrowing binding or alias of a *projection* → the projection's
    /// root: reading it reads the root. With the projection's path, and
    /// whether it is a narrowing (`Narrow`, the checker's same place) rather
    /// than a binding the checker keeps as a variable of its own (`Alias`).
    part_of: HashMap<String, PartOf>,
    /// Per enclosing loop (innermost last): the sets at its `break`s and
    /// its `continue`s, on the walk in progress.
    loops: Vec<LoopExits>,
    /// What each test node, each branch arm's condition and each switch
    /// tests: the storage of the whole locals it reads as its subject — so a
    /// narrowing can tell a test of *its* local from an enclosing arm's.
    tests: HashMap<u32, String>,
    conds: HashMap<(u32, usize), Vec<String>>,
    switches: HashMap<u32, String>,
    /// Inside a lambda body: its `return` ends the lambda, not the member.
    lambdas: usize,
    /// [fate-held] What holders gained inside the lambda bodies being
    /// walked: a body's state is thrown away, so its stores land where the
    /// lambda is made.
    lambda_gains: Vec<(String, Vec<crate::check::FlowLink>)>,
    /// [linear-state] The holes reported, by exit and field: a loop's walks
    /// reach an exit more than once.
    holes: HashSet<(Span, String)>,
    /// [fate-move-mode] Deciding (`decide`) rather than checking: the walk
    /// reports nothing, and collects the bindings that take ownership and
    /// the virtual places.
    deciding: bool,
    decided: HashSet<crate::check::Key>,
    virtual_binds: HashMap<crate::check::Key, String>,
    /// [fate-move-mode] Deciding: the `for` loops data was moved out of
    /// through their binding.
    by_value: HashSet<crate::check::Key>,
    /// [fate-derived-readonly] Checking: the spans of the uses refused as
    /// S1 errors, whose move is then not made (one mistake, one
    /// diagnostic).
    refused: HashSet<Span>,
    /// [fate-position] A read stood only because an event poisoned another
    /// position of the value, or a value holding the root elsewhere.
    spared_read: bool,
    /// [fate-position] The locals (by their storage) whose reads stood so.
    spared_locals: std::collections::BTreeSet<String>,
    /// [fate-mixed-arm] Each narrowing binding's narrowed type.
    narrow_ty: HashMap<String, Ty>,
    /// [fate-mixed-arm] Walking the subject of an `is` test or a `when`:
    /// a read of the tag, which a change to a root leaves standing.
    tag_read: bool,
    /// [proj-query] [proj-assert] Each probe, by its span, as the latest walk
    /// to reach it found it.
    probes: HashMap<Span, Probe>,
    /// [fate-partial-move] Poisoning for a copy of immutable data handed to
    /// a consuming position: only what views the place itself, or a place
    /// inside it, is ended (the place and its owner stay readable).
    below_only: bool,
}

impl<'f> Walker<'f> {
    /// [fate-mixed-arm] The program's view structs.
    fn views(&self) -> &'f HashSet<String> {
        static NONE: std::sync::OnceLock<HashSet<String>> = std::sync::OnceLock::new();
        match self.fate {
            Some(f) => &f.view_structs,
            None => NONE.get_or_init(HashSet::new),
        }
    }

    /// The storage a local names: itself, or the local a chain of whole
    /// narrowings and aliases leads to.
    fn storage<'a>(&'a self, local: &'a str) -> &'a str {
        let mut at = local;
        let mut steps = 0;
        while let Some(next) = self.alias_of.get(at) {
            at = next;
            steps += 1;
            if steps > 64 {
                break;
            }
        }
        at
    }

    /// The moved local that a read of `local` uses, if any, and its move.
    fn moved_use(&self, local: &str, moved: &Moved) -> Option<(String, Gone)> {
        let mut at = local;
        for _ in 0..64 {
            if let Some(gone) = moved.whole.get(at) {
                return Some((at.to_string(), gone.clone()));
            }
            match self.part_of.get(at) {
                Some(p) => at = &p.root,
                None => return None,
            }
        }
        None
    }

    /// Reports a use of a wholly moved local; whether it did.
    fn report_use(&mut self, local: &str, span: Span, moved: &Moved) -> bool {
        let Some((name, gone)) = self.moved_use(local, moved) else { return false };
        let written = written_name(self.storage(&name)).to_string();
        // [fate-held] A `use`'s instance or handle: a call through the
        // handler after a write to what it holds.
        if self.fate.is_some_and(|f| f.handler_locals.contains(self.storage(&name))) {
            let Why::Poisoned { root, event, .. } = gone.why else { return false };
            if !self.reported.insert(span) {
                return true;
            }
            let poison = self.copied_poison(CopiedSubject::Handler, event, gone.span).unwrap_or(PoisonUse::Handler { root, event });
            let message = poison_message(&written, &poison, "");
            self.out.push(FlowDiagnostic { poison: Some(poison), ..FlowDiagnostic::new(span, message, written, gone.span) });
            return true;
        }
        if written.starts_with("__") {
            return false;
        }
        if !self.reported.insert(span) {
            return true;
        }
        // [fate-poison] [fate-move-mode] A poisoned value, or a root a
        // move-mode binding took: the checker's two-site messages.
        let poison = match gone.why {
            Why::Moved => None,
            Why::Poisoned { root, event, by } => Some(self.shared_poison(root, event, by, gone.span)),
            Why::BoundAway { binding } => Some(PoisonUse::BoundAway { binding }),
        };
        let message = match &poison {
            Some(p) => poison_message(&written, p, ""),
            None => messages::flow_use_after_move_consumed(&written, None),
        };
        self.out.push(FlowDiagnostic { poison, ..FlowDiagnostic::new(span, message, written, gone.span) });
        true
    }

    /// [fate-partial-move] The storage a place rooted at `local` is part of,
    /// and the whole path out of it: through whole narrowings and aliases,
    /// and through narrowings of projections — and, when `moves`, through
    /// every binding of a projection (the checker's move follows the fate
    /// link to its root; a read of such a binding reads a variable of its
    /// own, which nothing moves out of).
    fn place_of(&self, local: &str, steps: &[Step], moves: bool) -> Option<(String, Path)> {
        let mut at = self.storage(local).to_string();
        let mut path: Path = steps.iter().map(place_step).collect();
        for _ in 0..64 {
            match self.part_of.get(&at) {
                Some(p) if p.view || moves => {
                    let mut full = p.path.clone();
                    full.extend(path);
                    path = full;
                    at = self.storage(&p.root).to_string();
                }
                Some(_) => return None,
                None => break,
            }
        }
        Some((at, path))
    }

    /// [fate-partial-move] A read of `steps` out of `local` where something
    /// was moved out of its storage: a use when the place read overlaps a
    /// moved one — it is under it, or contains it (the whole value
    /// included). A sibling of a moved place is not a use, at any depth
    /// (`n.a.name` after `n.a.tags`). A wholly moved local is the other
    /// diagnostic's (`report_use`).
    fn report_part_use(&mut self, local: &str, steps: &[Step], span: Span, moved: &Moved) {
        let Some((root, path)) = self.place_of(local, steps, false) else { return };
        let Some(parts) = moved.parts.get(&root) else { return };
        let written = written_name(&root).to_string();
        if written.starts_with("__") {
            return;
        }
        let Some((gone, moved_at)) = parts.iter().find(|(p, _)| overlaps(p, &path)).cloned() else { return };
        if !self.reported.insert(span) {
            return;
        }
        let part = PartUse { place: show_place(&written, &path), moved: show_place(&written, &gone), whole: path.is_empty(), write: false };
        let message = part_message(&written, &part, "");
        self.out.push(FlowDiagnostic { part: Some(part), ..FlowDiagnostic::new(span, message, written, moved_at) });
    }

    /// [flow-use-after-move] An assignment into `steps` of `local` (a
    /// projection) writes into its root, which must be there: a wholly
    /// moved or poisoned root is a use (`eat(p); p.hp = 5`, rustc's E0382),
    /// and so is a place strictly inside one moved out (`p.tags.n = 1`
    /// after moving `p.tags`). Assigning the moved place itself, or one
    /// covering it, puts it back (`revive_parts`), and a sibling is not
    /// affected. Reported at the target's root as written.
    fn report_write_into(&mut self, local: &str, steps: &[Step], span: Span, moved: &Moved) {
        // [fate-mixed-arm] A write through a value narrowed to an arm that
        // holds a projection is a use of that arm, as a read is.
        if self.report_use(local, span, moved) || self.report_arm_use(local, &Ty::Unknown, false, span, moved) || self.report_position_use(local, steps, span, moved) {
            return;
        }
        let Some((root, path)) = self.place_of(local, steps, false) else { return };
        let Some(parts) = moved.parts.get(&root) else { return };
        let written = written_name(&root).to_string();
        if written.starts_with("__") {
            return;
        }
        let Some((gone, moved_at)) = parts.iter().find(|(p, _)| p.len() < path.len() && is_prefix(p, &path)).cloned() else { return };
        if !self.reported.insert(span) {
            return;
        }
        let part = PartUse { place: show_place(&written, &path), moved: show_place(&written, &gone), whole: false, write: true };
        let message = part_message(&written, &part, "");
        self.out.push(FlowDiagnostic { part: Some(part), ..FlowDiagnostic::new(span, message, written, moved_at) });
    }

    /// [fate-partial-move] A consuming read of a projection moves that
    /// place out of its root's storage; the root stays usable.
    fn mark_part_moved(&mut self, local: &str, steps: &[Step], span: Span, moved: &mut Moved) {
        if let Some((root, path)) = self.place_of(local, steps, true) {
            if path.is_empty() {
                return;
            }
            // [fate-poison] Moving data out poisons what was derived from
            // it — on every root the place is linked to, at the place's
            // path out of each (the checker's `projection_move`).
            for (r, p) in self.event_roots(local, steps, moved) {
                self.poison(&r, p.as_deref(), "moved", span, None, moved);
            }
            moved.add_part(&root, path, span);
        }
    }

    /// [fate-poison] The roots an event on a place rooted at `local`
    /// lands on, each with the place's path out of it: the storage the
    /// place is part of (through narrowings and bindings of projections),
    /// and every root the locals on the way are fate-linked to, their link
    /// paths extended by the rest of the place.
    fn event_roots(&self, local: &str, steps: &[Step], moved: &Moved) -> Vec<(String, Option<Path>)> {
        let mut out: Vec<(String, Option<Path>)> = Vec::new();
        let mut at = self.storage(local).to_string();
        let mut path: Option<Path> = Some(steps.iter().map(place_step).collect());
        for _ in 0..64 {
            out.push((at.clone(), path.clone()));
            for l in moved.links.get(&at).into_iter().flatten() {
                if !out.iter().any(|(r, _)| *r == l.root) {
                    out.push((l.root.clone(), compose(l.path.as_deref(), path.as_deref())));
                }
            }
            match self.part_of.get(&at) {
                Some(p) => {
                    path = compose(Some(&p.path), path.as_deref());
                    at = self.storage(&p.root).to_string();
                }
                None => break,
            }
        }
        out
    }

    /// [fate-poison] An event on `root` at `path`: every other local linked
    /// to it at an overlapping path [fate-field-disjoint] is poisoned. A
    /// mutation (the checker's `record_mutation`) names what it spares: the
    /// acting handle and the handles proven apart [fate-elem-distinct]. A
    /// contents mutation through the owner ends a view of the mutated thing
    /// itself, as any write does [deduce-field].
    fn poison(&self, root: &str, path: Option<&[crate::place::Step]>, event: &'static str, span: Span, m: Option<&FlowMutation>, moved: &mut Moved) {
        // Each victim with the links the event reaches.
        // [binder-projection] A binder narrows its subject's storage: a write through it is a write
        // through the subject, which is the acting handle too.
        // Every local the acting name was written for is the actor, as the filter below spares them all.
        let exempt_storage: Vec<String> = m
            .and_then(|m| m.exempt.as_deref())
            .map(|e| self.alias_of.keys().chain(moved.links.keys()).filter(|k| k.as_str() == e || written_name(k) == e).map(|k| self.storage(k).to_string()).collect())
            .unwrap_or_default();
        let victims: Vec<(String, Vec<FlowLink>)> = moved
            .links
            .iter()
            .filter(|(v, _)| v.as_str() != root)
            .filter(|(v, _)| !m.is_some_and(|m| m.exempt.as_deref().is_some_and(|e| e == v.as_str() || e == written_name(v))))
            .filter(|(v, _)| !exempt_storage.iter().any(|s| self.storage(v) == s))
            .map(|(v, ls)| {
                // [fate-held] A spared value is still poisoned through a fn
                // value it holds the root by.
                let spared = m.is_some_and(|m| m.spared.iter().any(|s| s == v));
                let hit: Vec<FlowLink> = ls
                    .iter()
                    .filter(|l| {
                        if l.root != root || !overlaps_opt(l.path.as_deref(), path) {
                            return false;
                        }
                        if self.below_only && !matches!((path, l.path.as_deref()), (Some(ev), Some(link)) if is_prefix(ev, link)) {
                            return false;
                        }
                        if l.fn_held {
                            return true;
                        }
                        if spared {
                            return false;
                        }
                        // A write through a handle leaves the shape of what
                        // holds the element it lands in: a pass walking that
                        // place, or one above it, stands.
                        if v.starts_with(PASS) && m.is_some_and(|m| m.shape_kept) {
                            if let (Some(link), Some(ev)) = (l.path.as_deref(), path) {
                                if is_prefix(link, ev) {
                                    return false;
                                }
                            }
                        }
                        true
                    })
                    .cloned()
                    .collect();
                (v.clone(), hit)
            })
            .filter(|(_, hit)| !hit.is_empty())
            .collect();
        let by = m.and_then(|m| m.exempt.clone()).filter(|b| event == "mutated" && written_name(b) != written_name(root));
        for (v, hit) in victims {
            let gone = Gone { span, why: Why::Poisoned { root: root.to_string(), event, by: by.clone() } };
            // [fate-position] A link that holds the root at one position of
            // the value poisons that position; one that holds it nowhere
            // poisons nothing, but the reads it spares are noted.
            let whole = hit.iter().any(|l| !l.apart && l.at.as_ref().is_none_or(|p| p.is_empty()));
            // [fate-mixed-arm] A value of a mixed type is poisoned on the
            // arms that might be projections only.
            // A held link (a view the value holds, a lending call's result)
            // may sit in an arm whose type spells no projection: wholly.
            let mixed = hit.iter().all(|l| !l.held) && self.decl_ty.get(self.storage(&v)).is_some_and(|t| is_mixed(t, self.views()));
            // [proj-query] What a probe says of each root this reached.
            let event = self.probe_event(root, event, span, whole && mixed);
            for g in self.group(&v) {
                let list = moved.root_events.entry(g.clone()).or_default();
                for l in hit.iter().filter(|l| !l.apart) {
                    let at: Path = l.at.clone().unwrap_or_default();
                    match list.iter_mut().find(|(p, e)| *p == at && e.root == l.root) {
                        Some(have) => have.1 = event.clone(),
                        None => list.push((at, event.clone())),
                    }
                }
            }
            for g in self.group(&v) {
                if whole && mixed {
                    if !moved.whole.contains_key(&g) {
                        moved.arm_poisoned.insert(g, gone.clone());
                    }
                    continue;
                }
                if whole {
                    moved.whole.insert(g, gone.clone());
                    continue;
                }
                for l in hit.iter().filter(|l| !l.apart) {
                    let at: Path = l.at.clone().unwrap_or_default();
                    let list = moved.poisoned_at.entry(g.clone()).or_default();
                    // The latest event is the one named, as for a whole
                    // poisoning.
                    match list.iter_mut().find(|(p, _)| *p == at) {
                        Some(e) => e.1 = gone.clone(),
                        None => list.push((at, gone.clone())),
                    }
                }
                moved.spared.insert(g);
            }
        }
    }

    /// [proj-query] The event a probe names for a poisoning of `root` by
    /// `event` at `span`: a mutation quotes its call, or the target an
    /// assignment wrote through.
    fn probe_event(&self, root: &str, event: &'static str, span: Span, arms: bool) -> ProbeEvent {
        let mut out = ProbeEvent { word: event, root: root.to_string(), at: span, text: None, arms };
        if event == "mutated" {
            match self.fate.and_then(|f| f.assign_targets.get(&span)) {
                Some(&target) if self.fate.is_some_and(|f| f.assign_mutations.contains_key(&span)) => {
                    out.word = "written";
                    out.text = Some(target);
                    out.at = target;
                }
                _ => out.text = Some(span),
            }
        }
        out
    }

    /// [proj-query] [proj-assert] What a probe of `p.place` finds on this
    /// path: the roots its type names (`p.roots`; its fate links' where the
    /// type names none [fate-link]), each with its link at the place's path
    /// out of its storage (a root held only at another position of the
    /// value is not this place's), where the value sits in each, and the
    /// event, if any, that poisoned it there; or that the value itself was
    /// moved or taken.
    fn probe(&self, p: &ProjProbe, moved: &Moved) -> Probe {
        let local = p.place.root.0.as_str();
        let mut out = Probe { shown: p.shown.clone(), roots: Vec::new(), gone: None, expect: p.expect.clone(), owns: p.owns };
        if let Some((_, gone)) = self.moved_use(local, moved) {
            match &gone.why {
                Why::Moved => out.gone = Some(("moved".to_string(), gone.span)),
                Why::BoundAway { binding } => out.gone = Some((format!("taken by `{}`", written_name(binding)), gone.span)),
                Why::Poisoned { .. } => {}
            }
            if out.gone.is_some() {
                return out;
            }
        }
        let (store, path) = match self.place_of(local, &p.place.steps, false) {
            Some(found) => found,
            None => (self.storage(local).to_string(), p.place.steps.iter().map(place_step).collect()),
        };
        // [fate-partial-move] A place moved out of its storage, or holding
        // one moved out, is gone as a value.
        if let Some((part, span)) = moved.parts.get(&store).and_then(|ps| ps.iter().find(|(q, _)| overlaps(q, &path))) {
            let what = if is_prefix(part, &path) { "moved".to_string() } else { format!("`{}` moved out", show_place(written_name(&store), part)) };
            out.gone = Some((what, *span));
            return out;
        }
        let links: Vec<FlowLink> = if p.place.steps.is_empty() { self.use_links(local, moved) } else { moved.links.get(&store).cloned().unwrap_or_default() };
        let events = moved.root_events.get(&store).or_else(|| moved.root_events.get(local));
        // [proj-query] The roots are the type's: a link to another root (a
        // binding the value was derived through, a container it is no longer
        // in) is not reported, and a root the type names that no link
        // reaches is live (nothing can poison it there).
        let named = |root: &str| p.roots.as_ref().is_none_or(|names| names.iter().any(|n| n == root || n == written_name(root)));
        for l in links.iter().filter(|l| !l.apart && named(&l.root)) {
            if let Some(at) = &l.at {
                if !overlaps(at, &path) {
                    continue;
                }
            }
            let at: Path = l.at.clone().unwrap_or_default();
            // A projection a call handed back sits at a position below the
            // link's path the call chose (`get(xs, 0)` is `xs at [?]`): told
            // only of a root the type names, whose value is a projection
            // into it (a value the type says nothing about is reported by
            // its links' paths, as they compose).
            let below = if p.roots.is_some() && l.borrowed && l.crosses && !l.held && !matches!(l.path.as_deref().and_then(|s| s.last()), Some(crate::place::Step::Element)) { "[?]" } else { "" };
            let place = match &l.path {
                None => " at ?".to_string(),
                Some(steps) if steps.is_empty() && below.is_empty() => String::new(),
                Some(steps) => format!(" at {}{below}", show_place("", steps)),
            };
            // Where the root sits in the probed value: below the probed place
            // in the storage, or nowhere in particular (it covers it).
            let inside = match at.get(path.len()..) {
                Some(rest) if !rest.is_empty() && is_prefix(&path, &at) => format!(" in {}", show_place("", rest)),
                _ => String::new(),
            };
            let event = events.and_then(|es| {
                es.iter().find(|(q, e)| *q == at && e.root == l.root).or_else(|| es.iter().find(|(q, e)| e.root == l.root && overlaps(q, &at))).map(|(_, e)| e.clone())
            });
            let root = ProbeRoot { root: written_name(&l.root).to_string(), place: format!("{place}{inside}"), steps: l.path.clone(), event, out_of_scope: l.root.ends_with(GONE) };
            if !out.roots.iter().any(|r| r.root == root.root && r.place == root.place) {
                out.roots.push(root);
            }
        }
        for n in p.roots.iter().flatten() {
            if !links.iter().any(|l| written_name(&l.root) == written_name(n)) {
                out.roots.push(ProbeRoot { root: written_name(n).to_string(), place: String::new(), steps: Some(Vec::new()), event: None, out_of_scope: false });
            }
        }
        out.roots.sort_by(|a, b| (&a.root, &a.place).cmp(&(&b.root, &b.place)));
        out
    }

    /// [fate-position] A read of `local` that stands only by per-position or
    /// per-arm precision (`Decision::spared`).
    fn note_spared(&mut self, local: &str) {
        self.spared_read = true;
        let s = self.storage(local).to_string();
        self.spared_locals.insert(s);
    }

    /// [fate-mixed-arm] A read of `local`, a value of a mixed type a change
    /// to a root poisoned on its projection arms: it stands when it reads
    /// the tag (an `is` test, a `when`'s subject), or when the local is
    /// narrowed to arms that hold no projection (the read's own type says
    /// so, for a whole read); otherwise it is the poisoned use. Whether it
    /// reported.
    fn report_arm_use(&mut self, local: &str, read_ty: &Ty, whole: bool, span: Span, moved: &Moved) -> bool {
        let Some(gone) = moved.arm_poisoned.get(local).or_else(|| moved.arm_poisoned.get(self.storage(local))).cloned() else {
            return false;
        };
        // A read that stands only by this precision is noted, as a spared
        // position's is: a backend whose projections are borrows cannot keep
        // the value across the change ([fate-position], `Decision::spared`).
        if self.tag_read && whole {
            self.note_spared(local);
            return false;
        }
        let narrowed = self.narrow_ty.get(local).or_else(|| self.decl_ty.get(local));
        let views = self.views();
        if narrowed.is_some_and(|t| !holds_proj(t, views)) || (whole && !holds_proj(read_ty, views)) {
            self.note_spared(local);
            return false;
        }
        let written = written_name(self.storage(local)).to_string();
        if written.starts_with("__") {
            return false;
        }
        if !self.reported.insert(span) {
            return true;
        }
        let poison = match gone.why {
            Why::Poisoned { root, event, by } => Some(self.shared_poison(root, event, by, gone.span)),
            _ => None,
        };
        let message = match &poison {
            Some(p) => poison_message(&written, p, ""),
            None => messages::flow_use_after_move_consumed(&written, None),
        };
        self.out.push(FlowDiagnostic { poison, ..FlowDiagnostic::new(span, message, written, gone.span) });
        true
    }

    /// [fate-position] A read of `steps` out of `local` that a position an
    /// event poisoned overlaps: reported as the poisoned use it is; whether
    /// it was. A read that overlaps none, of a local an event spared, is
    /// noted when deciding (`Decision::spared`).
    fn report_position_use(&mut self, local: &str, steps: &[Step], span: Span, moved: &Moved) -> bool {
        // A binding of a projection that is a variable of its own (an
        // `Alias`) is poisoned by its own links, at its own positions.
        let (root, path) = self
            .place_of(local, steps, false)
            .unwrap_or_else(|| (self.storage(local).to_string(), steps.iter().map(place_step).collect()));
        let hit = moved.poisoned_at.get(&root).and_then(|ps| ps.iter().find(|(p, _)| overlaps(p, &path)).map(|(_, g)| g.clone()));
        let Some(gone) = hit else {
            if moved.spared.contains(&root) || moved.spared.contains(self.storage(local)) {
                let at = if moved.spared.contains(&root) { root.clone() } else { self.storage(local).to_string() };
                self.note_spared(&at);
            }
            return false;
        };
        let written = written_name(self.storage(&root)).to_string();
        if written.starts_with("__") {
            return false;
        }
        if !self.reported.insert(span) {
            return true;
        }
        let poison = match gone.why {
            Why::Poisoned { root, event, by } => Some(self.shared_poison(root, event, by, gone.span)),
            _ => None,
        };
        let message = match &poison {
            Some(p) => poison_message(&written, p, ""),
            None => messages::flow_use_after_move_consumed(&written, None),
        };
        self.out.push(FlowDiagnostic { poison, ..FlowDiagnostic::new(span, message, written, gone.span) });
        true
    }

    /// [fate-poison] [fate-partial-move] What a poisoned read reports: the
    /// root's event, or a copy of immutable data the read's view was handed
    /// over as (`event` "copied", at `at`).
    fn shared_poison(&self, root: String, event: &'static str, by: Option<String>, at: Span) -> PoisonUse {
        self.copied_poison(CopiedSubject::Local, event, at).unwrap_or(PoisonUse::Shared { root, event, by })
    }

    /// [fate-partial-move] A poisoned read whose event is a copy of
    /// immutable data (`event` "copied", at `at`), as `subject` reads it.
    fn copied_poison(&self, subject: CopiedSubject, event: &'static str, at: Span) -> Option<PoisonUse> {
        let (place, remedy) = self.fate.and_then(|f| f.copied_moves.get(&at)).filter(|_| event == "copied")?;
        Some(PoisonUse::Copied { subject, place: place.clone(), remedy: remedy.clone() })
    }

    /// [fate-poison] The mutation events the checker placed at `span`.
    fn mutations_at(&self, span: Span, assign: bool) -> Vec<FlowMutation> {
        let Some(fate) = self.fate else { return Vec::new() };
        let table = if assign { &fate.assign_mutations } else { &fate.mutations };
        table.get(&span).cloned().unwrap_or_default()
    }

    fn apply_mutations(&self, events: &[FlowMutation], span: Span, moved: &mut Moved) {
        for ev in events {
            self.poison(&ev.root, ev.path.as_deref(), "mutated", span, Some(ev), moved);
        }
    }

    /// [fate-move-mode] The bindings behind a use of `local`, by stamp: the
    /// ones its links were made by, and its roots' back along the chain,
    /// as the links stand on this path (the checker's
    /// `record_move_candidates` until R8 piece 8).
    fn chain(&self, local: &str, moved: &Moved) -> Vec<crate::check::Key> {
        let mut out: Vec<crate::check::Key> = Vec::new();
        let mut stack = vec![self.storage(local).to_string()];
        let mut seen: HashSet<String> = HashSet::new();
        while let Some(v) = stack.pop() {
            if !seen.insert(v.clone()) {
                continue;
            }
            // [proj-local-holder] A held borrow's root is no binding the
            // value could take ownership through.
            for l in moved.links.get(&v).into_iter().flatten().filter(|l| !l.holds_borrow()) {
                if !out.contains(&l.stamp) {
                    out.push(l.stamp);
                }
                stack.push(self.storage(&l.root).to_string());
            }
        }
        out
    }

    /// [fate-move-mode] A move of data out of `local`: each `for` binding
    /// it is, or is derived from (back along its links on this path), makes
    /// that loop iterate by value.
    fn note_by_value(&mut self, local: &str, moved: &Moved) {
        let Some(fate) = self.fate else { return };
        if fate.for_bindings.is_empty() {
            return;
        }
        let mut stack = vec![self.root_of(local)];
        let mut seen: HashSet<String> = HashSet::new();
        while let Some(v) = stack.pop() {
            if !seen.insert(v.clone()) {
                continue;
            }
            if let Some(k) = fate.for_bindings.get(&v) {
                self.by_value.insert(*k);
            }
            for l in moved.links.get(&v).into_iter().flatten() {
                stack.push(self.root_of(&l.root));
            }
        }
    }

    /// [fate-move-mode] [fate-derived-readonly] Moves and mutations of
    /// derived locals at `span`, each derived through the links that stand
    /// for it on this path (`use_links`) — not derived at all where none
    /// do. Deciding: every binding behind each — the ones those links were
    /// made by, then back along the chain — that may take ownership does.
    /// Checking: a local none of whose own bindings may take ownership stays
    /// borrow-mode, and the use is the S1 error; its move is then not made.
    /// Answers the refused locals.
    fn derived_uses(&mut self, uses: &[DerivedUseAt], span: Span, moved: &mut Moved) -> Vec<String> {
        let mut refused = Vec::new();
        for u in uses {
            let Some(fate) = self.fate else { continue };
            let eligible = |s: &crate::check::Key| fate.eligible.contains(s);
            // [proj-local-holder] A link holding a borrow is one the local's
            // value holds: no binding behind it takes ownership, and a write
            // to the local is no use of the root (the checker records none
            // for a local all of whose links hold). Moving the local carries
            // the borrow away, which stays the S1 error, unless the move
            // takes it into a call that keeps it nowhere but its result
            // (`DerivedUseAt::carries`).
            let standing = self.use_links(&u.local, moved);
            let holds = standing.iter().any(FlowLink::holds_borrow);
            // A move that carries the borrows away (into a call that keeps
            // them nowhere but its result) takes them along.
            let keeps_holds = holds && u.action == "move" && !u.carries;
            let links: Vec<FlowLink> = standing.iter().filter(|l| !l.holds_borrow()).cloned().collect();
            if links.is_empty() && !(keeps_holds && !self.deciding) {
                continue;
            }
            let mut own: Vec<crate::check::Key> = Vec::new();
            for l in &links {
                if !own.contains(&l.stamp) {
                    own.push(l.stamp);
                }
            }
            if self.deciding {
                let mut chain = own;
                for s in self.chain(&u.local, moved) {
                    if !chain.contains(&s) {
                        chain.push(s);
                    }
                }
                for stamp in chain {
                    if eligible(&stamp) {
                        self.decided.insert(stamp);
                        moved.decided_here.insert(stamp);
                    }
                }
                continue;
            }
            // Its own binding took ownership when one of them may: every
            // binding behind a use that may, does.
            if own.iter().any(eligible) && !keeps_holds {
                continue;
            }
            refused.push(u.local.clone());
            self.refused.insert(span);
            if self.reported.insert(u.at) {
                let local = written_name(&u.local).to_string();
                let message = derived_message(&u.action, &local, &standing);
                self.out.push(FlowDiagnostic { readonly: true, ..FlowDiagnostic::new(u.at, message, local, u.at) });
            }
        }
        refused
    }

    /// [fate-move-mode] An `is` or `when` binding's own links, from here on
    /// this path (`FateFacts::narrow_binds`).
    fn note_own_links(&self, id: NodeId, local: &str, moved: &mut Moved) {
        if let Some(links) = self.fate.and_then(|f| f.narrow_binds.get(&id.0)) {
            moved.own_links.insert(local.to_string(), links.clone());
        }
    }

    /// [fate-move-mode] [fate-derived-readonly] The links a use of `local`
    /// is derived through on this path: an `is` or `when` binding's own, or
    /// its storage's.
    fn use_links(&self, local: &str, moved: &Moved) -> Vec<FlowLink> {
        if let Some(own) = moved.own_links.get(local) {
            return own.clone();
        }
        moved.links.get(self.storage(local)).cloned().unwrap_or_default()
    }

    /// [deduce-field] Deciding: the virtual-place candidates of a mutation
    /// event at `span` (after it), kept unless their binding took ownership
    /// on this path, or — a fields-declaring call's survivor — their local
    /// is gone.
    fn virtual_here(&mut self, span: Span, moved: &Moved) {
        for (stamp, place, local) in self.virtual_candidates(span, moved) {
            if moved.decided_here.contains(&stamp) {
                continue;
            }
            if let Some(l) = &local {
                if self.moved_use(l, moved).is_some() {
                    continue;
                }
            }
            self.virtual_binds.insert(stamp, place);
        }
    }

    /// [deduce-field] The bindings the mutation events at `span` may leave
    /// as virtual places, by stamp, with the place and — a fields-declaring
    /// call's survivor — the local that must still be live: at a call that
    /// declared which fields it mutates, every link to its root at a field
    /// path. In Rust it cannot be a live borrow across the event (the whole
    /// value is lent `&mut`), and re-reading an unreplaced field yields the
    /// object Kotlin's binding holds [backend-parity].
    fn virtual_candidates(&self, span: Span, moved: &Moved) -> Vec<(crate::check::Key, String, Option<String>)> {
        let mut out: Vec<(crate::check::Key, String, Option<String>)> = Vec::new();
        for ev in self.mutations_at(span, false) {
            for (v, ls) in &moved.links {
                if *v == ev.root || ev.exempt.as_deref() == Some(v.as_str()) {
                    continue;
                }
                for l in ls.iter().filter(|l| l.root == ev.root) {
                    let Some(path) = l.path.as_deref() else { continue };
                    let place = || {
                        let mut place = written_name(&l.root).to_string();
                        for step in path {
                            place.push_str(&step.to_string());
                        }
                        place
                    };
                    if ev.fields && !path.is_empty() && path.iter().all(|s| matches!(s, crate::place::Step::Field(_))) {
                        let c = (l.stamp, place(), Some(v.clone()));
                        if !out.contains(&c) {
                            out.push(c);
                        }
                    }
                }
            }
        }
        out
    }

    fn uses_at(&self, span: Span, assign: bool) -> Vec<DerivedUseAt> {
        let Some(fate) = self.fate else { return Vec::new() };
        let table = if assign { &fate.assign_uses } else { &fate.uses };
        table.get(&span).cloned().unwrap_or_default()
    }

    /// [fate-link] The links the checker gave a binding statement.
    fn bind_links(&self, id: NodeId) -> Option<&'f Vec<FlowLink>> {
        self.fate?.binds.get(&id.0)
    }

    /// [fate-partial-move] Assigning a place puts back every moved place
    /// it covers (as the checker's former `revive_moved_places` did):
    /// itself and anything under it; the whole local covers everything.
    fn revive_parts(&self, local: &str, steps: &[Step], moved: &mut Moved) {
        let Some((root, path)) = self.place_of(local, steps, true) else { return };
        if let Some(list) = moved.parts.get_mut(&root) {
            list.retain(|(p, _)| !is_prefix(&path, p));
            if list.is_empty() {
                moved.parts.remove(&root);
            }
        }
    }

    /// Every local naming the same storage as `local`.
    fn group(&self, local: &str) -> Vec<String> {
        let root = self.storage(local).to_string();
        let mut out: Vec<String> = self.alias_of.keys().filter(|l| self.storage(l) == root).cloned().collect();
        out.push(root);
        if !out.iter().any(|l| l == local) {
            out.push(local.to_string());
        }
        out
    }

    /// `local` is moved at `span` by a consuming read, unless the value
    /// moves for free [copy-scalar-free] — judged by the read's own type,
    /// so a union narrowed to a Copy scalar is copied (and by the local's
    /// declared type, which a narrowing shares).
    fn mark_moved(&mut self, local: &str, read_ty: &Ty, span: Span, moved: &mut Moved) {
        let declared = self.decl_ty.get(self.storage(local));
        if crate::types::moves_for_free(read_ty) || declared.is_some_and(crate::types::moves_for_free) {
            return;
        }
        self.mark_moved_whole(local, span, moved);
    }

    /// `local` is moved at `span`, whatever its type: a consumed capture, or
    /// a move the checker made (`moved` on a read or a call).
    fn mark_moved_whole(&mut self, local: &str, span: Span, moved: &mut Moved) {
        // [fate-poison] Moving a root poisons what was derived from it.
        let root = self.storage(local).to_string();
        self.poison(&root, Some(&[]), "moved", span, None, moved);
        for l in self.group(local) {
            moved.whole.entry(l).or_insert(Gone::moved(span));
        }
    }

    /// [fate-move-mode] A move-mode binding, `binding`, takes ownership
    /// through `links` (`FateFacts::bound`): what was
    /// derived from each root at the link's projection is poisoned, and a
    /// root taken whole is gone, named by the binding (which replaces
    /// whatever it held); one taken at a projection keeps the rest, the
    /// part being the consuming read's [fate-partial-move].
    fn bind_away(&mut self, bound: Option<&(String, Vec<FlowLink>)>, span: Span, moved: &mut Moved) {
        let Some((binding, links)) = bound else { return };
        for l in links {
            self.poison(&l.root, l.path.as_deref(), "moved", span, None, moved);
            if l.path.as_deref().is_some_and(|p| !p.is_empty()) {
                continue;
            }
            for g in self.group(&l.root) {
                moved.whole.insert(g, Gone { span, why: Why::BoundAway { binding: binding.clone() } });
            }
        }
    }

    /// The local a place rooted at `local` is part of: through narrowings,
    /// aliases and bindings of projections, to the whole local underneath.
    fn root_of(&self, local: &str) -> String {
        let mut at = self.storage(local);
        for _ in 0..64 {
            match self.part_of.get(at) {
                Some(p) => at = self.storage(&p.root),
                None => break,
            }
        }
        at.to_string()
    }

    /// Revives a wholly moved local (its partial moves are the caller's:
    /// `revive_parts`).
    fn revive(&self, local: &str, moved: &mut Moved) {
        for l in self.group(local) {
            moved.whole.remove(&l);
            moved.poisoned_at.remove(&l);
            moved.spared.remove(&l);
            moved.arm_poisoned.remove(&l);
            moved.root_events.remove(&l);
        }
    }

    fn walk_block(&mut self, block: &Block, moved: &mut Moved) -> Flow {
        let mut flow = Flow::FallsThrough;
        for s in &block.stmts {
            if self.walk_stmt(s, moved) == Flow::Leaves {
                flow = Flow::Leaves;
            }
        }
        if let Some(v) = &block.value {
            if self.walk_expr(v, moved) == Flow::Leaves {
                flow = Flow::Leaves;
            }
        }
        flow
    }

    fn walk_stmt(&mut self, s: &Stmt, moved: &mut Moved) -> Flow {
        match s {
            Stmt::Loop { id, body, .. } => {
                let pass = self.start_pass(*id, moved);
                let flow = self.walk_loop(body, None, false, moved);
                self.end_pass(pass, moved);
                flow
            }
            Stmt::ForEach { id, local, ty, iterable, body } => {
                let flow = self.walk_expr(iterable, moved);
                self.decl_ty.insert(local.0.clone(), ty.clone());
                let links = self.bind_links(*id);
                let pass = self.start_pass(*id, moved);
                self.walk_loop(body, Some((&local.0, links)), true, moved);
                self.end_pass(pass, moved);
                flow
            }
            Stmt::Let { id, local, ty, value } => {
                let flow = self.walk_expr(value, moved);
                let bound = self.fate.and_then(|f| f.bound.get(&id.0));
                self.bind_away(bound, value.span, moved);
                self.decl_ty.insert(local.0.clone(), ty.clone());
                self.alias_of.remove(&local.0);
                self.part_of.remove(&local.0);
                moved.forget(&local.0);
                // [fate-link] A borrow-mode binding shares fate with its roots.
                moved.set_links(&local.0, self.bind_links(*id));
                self.note_own_links(*id, &local.0, moved);
                flow
            }
            Stmt::Alias { id, local, ty, place } => {
                self.walk_steps(place, moved);
                self.bind_view(&local.0, ty, place, false, false, moved);
                // [fate-link] A binding the checker keeps as its place is a
                // variable of its own there, linked to the place's root.
                if !place.steps.is_empty() {
                    moved.set_links(&local.0, self.bind_links(*id));
                }
                Flow::FallsThrough
            }
            Stmt::Retype { local: None, .. } => Flow::FallsThrough,
            Stmt::Narrow { id, local, ty, from, because, .. } | Stmt::Retype { id, local: Some(local), ty, from, because, .. } => {
                self.walk_steps(from, moved);
                // [binder-projection] A binder moved on some path takes the payload out of the
                // subject at the binding, as a `let` of a place does: the arm is moved out of the
                // subject there, and the binder is a value of its own.
                let bound = self.fate.and_then(|f| f.narrow_bound.get(&id.0)).cloned();
                let taken = bound.as_ref().and_then(|(_, links, _)| {
                    links.iter().find_map(|l| match l.path.as_ref().and_then(|p| p.last()) {
                        Some(crate::place::Step::Arm(tag)) => Some(tag.clone()),
                        _ => None,
                    })
                });
                // A binder with no arm link (a generic payload's) keeps today's move at its use.
                let taken = taken.and_then(|tag| self.place_of(&from.root.0, &from.steps, true).map(|(root, path)| (tag, root, path)));
                if let (Some((name, links, span)), Some((tag, root, path))) = (&bound, &taken) {
                    self.bind_away(Some(&(name.clone(), links.clone())), *span, moved);
                    let mut path = path.clone();
                    path.push(crate::place::Step::Arm(tag.clone()));
                    moved.add_part(root, path, *span);
                }
                self.narrow_ty.insert(local.0.clone(), ty.clone());
                let fresh = from.steps.is_empty() && self.tested_here(because, &from.root.0);
                self.bind_view(&local.0, ty, from, fresh, true, moved);
                self.note_own_links(*id, &local.0, moved);
                // [binder-projection] A binder that is a projection of its subject's arm is poisoned
                // by what changes the arm: its links stand as a `let` of a place's do.
                let own = self.fate.and_then(|f| f.narrow_binds.get(&id.0));
                let arm = own.and_then(|ls| {
                    ls.iter().find_map(|l| match l.path.as_ref().and_then(|p| p.last()) {
                        Some(crate::place::Step::Arm(tag)) => Some(tag.clone()),
                        _ => None,
                    })
                });
                if let (Some(tag), Some(links)) = (arm, own) {
                    // The binder is the arm's payload in the subject's place, not the subject's
                    // storage: a move of it is a partial move of the subject, and what changes the
                    // arm (a write of the subject, a call lending it whole) poisons it.
                    self.alias_of.remove(&local.0);
                    let mut path: Path = from.steps.iter().map(place_step).collect();
                    path.push(crate::place::Step::Arm(tag));
                    self.part_of.insert(local.0.clone(), PartOf { root: from.root.0.clone(), path, view: true });
                    moved.set_links(&local.0, Some(links));
                }
                if taken.is_some() {
                    self.alias_of.remove(&local.0);
                    self.part_of.remove(&local.0);
                }
                Flow::FallsThrough
            }
            Stmt::Unpack { locals, from, .. } => {
                self.walk_steps(from, moved);
                for (l, t) in locals {
                    self.decl_ty.insert(l.0.clone(), t.clone());
                    moved.forget(&l.0);
                }
                Flow::FallsThrough
            }
            Stmt::Assign { place, value } => {
                self.walk_steps(place, moved);
                // [flow-use-after-move] Writing through a projection needs
                // the root there (the checker read the target's base before
                // R8 piece 2, so this was its consumed read).
                if !place.steps.is_empty() {
                    if let Some(&target) = self.fate.and_then(|f| f.assign_targets.get(&value.span)) {
                        self.report_write_into(&place.root.0, &place.steps, target, moved);
                    }
                }
                // [fate-poison] An assignment through a projection mutates
                // its roots, before the value is read (the checker checks
                // the target first) — unless it is a derived local's
                // mutation refused as an S1 error [fate-derived-readonly].
                let uses = self.uses_at(value.span, true);
                let refused = if uses.is_empty() { Vec::new() } else { self.derived_uses(&uses, value.span, moved) };
                let mut events = self.mutations_at(value.span, true);
                events.retain(|ev| !refused.iter().any(|l| written_name(l) == ev.root));
                self.apply_mutations(&events, value.span, moved);
                let flow = self.walk_expr(value, moved);
                // [fate-partial-move] A projection is put back once its new
                // value is in: the value's read of the moved place is a use
                // (`p.tags = f(p.tags)`), and whatever the value moved out of
                // the place is replaced.
                if !place.steps.is_empty() {
                    self.revive_parts(&place.root.0, &place.steps, moved);
                }
                if place.steps.is_empty() {
                    // [linear-state] [linear-obligation] Assigning over a
                    // state field that still holds its obligations drops
                    // them (the ledger owns every other local's case).
                    self.check_state_drop(&place.root.0, value.span, moved);
                    // [fate-move-mode] A move-mode assignment takes its
                    // value's roots first.
                    let bound = self.fate.and_then(|f| f.assign_bound.get(&value.span));
                    self.bind_away(bound, value.span, moved);
                    // [fate-poison] The old value is gone: what was derived
                    // from it is poisoned, and the local takes the new
                    // value's links [fate-link].
                    let root = self.storage(&place.root.0).to_string();
                    self.poison(&root, Some(&[]), "reassigned", value.span, None, moved);
                    self.revive(&place.root.0, moved);
                    self.revive_parts(&place.root.0, &[], moved);
                    let links = self.fate.and_then(|f| f.assigns.get(&value.span));
                    moved.set_links(&root, links);
                }
                flow
            }
            Stmt::Expr(e) => self.walk_expr(e, moved),
            Stmt::Return(value, span) => {
                if let Some(e) = value {
                    self.walk_expr(e, moved);
                }
                // [linear-state] A `return` ends the activation (the value
                // is moved first: `return waiting` leaves the hole too).
                if self.lambdas == 0 {
                    self.check_state_whole(*span, "return", moved);
                }
                Flow::Leaves
            }
            Stmt::Break => {
                if let Some(frame) = self.loops.last_mut() {
                    frame.breaks.push(moved.clone());
                }
                Flow::Leaves
            }
            // A `continue` takes its state to the top of the next
            // iteration: the loop's back edge.
            Stmt::Continue => {
                if let Some(frame) = self.loops.last_mut() {
                    frame.continues.push(moved.clone());
                }
                Flow::Leaves
            }
            Stmt::Obligation(_) => Flow::FallsThrough,
        }
    }

    /// [linear-state] An exit from a handler member at `span`: every state
    /// field holding obligations must be whole on this path — not moved
    /// out of, wholly or in part (the checker's former
    /// `check_state_whole`). Reported once per exit and field.
    fn check_state_whole(&mut self, span: Span, what: &'static str, moved: &Moved) {
        let Some(fate) = self.fate else { return };
        for name in &fate.linear_state {
            if !moved.whole.contains_key(name) && !moved.parts.contains_key(name) {
                continue;
            }
            if !self.holes.insert((span, name.clone())) {
                continue;
            }
            let message = messages::linear_state_hole(&what, name);
            self.out.push(FlowDiagnostic { hole: Some(what), ..FlowDiagnostic::new(span, message, name.clone(), span) });
        }
    }

    /// [linear-state] A written assignment of the state field `local` (by
    /// its value's span) while the field is not moved out on this path.
    fn check_state_drop(&mut self, local: &str, value: Span, moved: &Moved) {
        let Some(fate) = self.fate else { return };
        if !fate.linear_state.iter().any(|n| n == local) || moved.whole.contains_key(local) {
            return;
        }
        let Some(&span) = fate.assign_spans.get(&value) else { return };
        if !self.holes.insert((span, local.to_string())) {
            return;
        }
        let message = messages::linear_obligation_assign_drops(&local);
        self.out.push(FlowDiagnostic { hole: Some("assign"), ..FlowDiagnostic::new(span, message, local.to_string(), span) });
    }

    /// Whether `because` is a test of `local` itself, made where the
    /// narrowing is: the checker re-narrows the variable there, so the
    /// narrowing starts alive. A narrowing that persists from an earlier
    /// fact — `After` a branch, or an enclosing arm whose test was of
    /// something else — is the variable as it stands.
    fn tested_here(&self, because: &Justification, local: &str) -> bool {
        let storage = self.storage(local);
        match because {
            Justification::Test { test } => self.tests.get(&test.0).is_some_and(|t| t == storage),
            Justification::Cond { branch, arm } => self.conds.get(&(branch.0, *arm)).is_some_and(|ts| ts.iter().any(|t| t == storage)),
            Justification::Arm { switch, .. } | Justification::SafeNav { switch } => self.switches.get(&switch.0).is_some_and(|t| t == storage),
            Justification::After { .. } | Justification::LoopValue { .. } | Justification::Claim | Justification::DoBody { .. } | Justification::Held { .. } => false,
        }
    }

    /// The storage of the whole local `e` reads, if it is such a read.
    fn subject_of(&self, e: &Expr) -> Option<String> {
        match &e.through_arm().kind {
            ExprKind::Read { place, .. } if place.steps.is_empty() => Some(self.storage(&place.root.0).to_string()),
            _ => None,
        }
    }

    /// The locals a condition tests (`x is …`, at any depth of `&&`, `!`).
    fn tested_in(&self, cond: &Expr, out: &mut Vec<String>) {
        if let ExprKind::Test { subject, .. } = &cond.kind {
            out.extend(self.subject_of(subject));
        }
        each_operand(cond, &mut |sub| self.tested_in(sub, out));
    }

    /// A narrowing binding or alias `local` of `place`.
    fn bind_view(&mut self, local: &str, ty: &Ty, place: &Place, fresh: bool, view: bool, moved: &mut Moved) {
        moved.forget(local);
        if place.steps.is_empty() {
            let root = place.root.0.clone();
            let declared = self.decl_ty.get(self.storage(&root)).cloned().unwrap_or_else(|| ty.clone());
            self.decl_ty.insert(local.to_string(), declared);
            self.part_of.remove(local);
            let now = moved.whole.get(self.storage(&root)).cloned();
            let since_test = fresh && moved.at_test.get(self.storage(&root)).is_some_and(|then| *then != now);
            if !fresh || since_test {
                if let Some(gone) = now {
                    moved.whole.insert(local.to_string(), gone);
                }
            }
            if let Some(gone) = moved.arm_poisoned.get(self.storage(&root)).cloned() {
                moved.arm_poisoned.insert(local.to_string(), gone);
            }
            self.alias_of.insert(local.to_string(), root);
        } else {
            self.decl_ty.insert(local.to_string(), ty.clone());
            self.alias_of.remove(local);
            let path = place.steps.iter().map(place_step).collect();
            self.part_of.insert(local.to_string(), PartOf { root: place.root.0.clone(), path, view });
        }
    }

    /// The index expressions of a place, in order.
    fn walk_steps(&mut self, place: &Place, moved: &mut Moved) {
        for s in &place.steps {
            if let Step::Index(e) = s {
                self.walk_expr(e, moved);
            }
        }
    }

    /// A loop body, as dataflow: the state at the top of an iteration is
    /// the entry state joined with every back edge — the body's end when it
    /// falls through, and every `continue`'s — walked again until it stops
    /// changing. A body that always leaves has no back edge from its end.
    /// After the loop: the `break`s joined, and for a `for` (which also
    /// leaves at the top, when the iterable runs out) the top state first;
    /// an unconditional `Loop` with no `break` never falls through.
    /// `binding` is a `for` binding, fresh on every iteration.
    fn walk_loop(&mut self, body: &Block, binding: Option<(&str, Option<&Vec<FlowLink>>)>, exits_at_top: bool, moved: &mut Moved) -> Flow {
        let pass = self.next_pass.take();
        let mut head = moved.clone();
        let mut breaks = Vec::new();
        for _ in 0..MAX_LOOP_WALKS {
            let mut path = head.clone();
            if let Some((b, links)) = binding {
                path.forget(b);
                path.set_links(b, links);
            }
            self.loops.push(LoopExits::default());
            let flow = self.walk_block(body, &mut path);
            let exits = self.loops.pop().unwrap_or_default();
            breaks = exits.breaks;
            // [fate-poison] The next step reads the pass.
            if let Some(pass) = &pass {
                if flow == Flow::FallsThrough {
                    self.report_pass(pass, &path);
                }
                for c in &exits.continues {
                    self.report_pass(pass, c);
                }
            }
            let mut next = head.clone();
            if flow == Flow::FallsThrough {
                join_into(&mut next, path);
            }
            for c in exits.continues {
                join_into(&mut next, c);
            }
            if next == head {
                break;
            }
            head = next;
        }
        let mut out: Vec<Moved> = Vec::new();
        if exits_at_top {
            out.push(head.clone());
        }
        out.extend(breaks);
        if out.is_empty() {
            // Only a `return` (or a throw) leaves: nothing follows the loop.
            *moved = head;
            return Flow::Leaves;
        }
        self.join(out, moved);
        if let Some((b, _)) = binding {
            moved.forget(b);
        }
        Flow::FallsThrough
    }

    /// [fate-poison] A `for`'s pass over what it walks, as a local of the
    /// loop's linked to it (`FateFacts::pass_links`): a change to what it
    /// walks poisons it as it would a binding, and the loop's next step
    /// reads it (`report_pass`): the loop's own back edges, not a nested
    /// loop's (`next_pass`, taken by the `walk_loop` that follows).
    fn start_pass(&mut self, id: NodeId, moved: &mut Moved) -> Option<String> {
        let links = self.fate.and_then(|f| f.pass_links.get(&id.0))?;
        let span = self.fate.and_then(|f| f.loop_spans.get(&id.0)).copied().unwrap_or_default();
        let pass = format!("{PASS}{}", id.0);
        moved.forget(&pass);
        moved.set_links(&pass, Some(links));
        self.pass_spans.insert(pass.clone(), span);
        self.next_pass = Some(pass.clone());
        Some(pass)
    }

    fn end_pass(&mut self, pass: Option<String>, moved: &mut Moved) {
        if let Some(p) = pass {
            moved.forget(&p);
        }
    }

    /// [fate-poison] A back edge of the loop whose pass is `pass`: the next
    /// step reads it, so a change since that poisoned it is refused, at the
    /// loop.
    fn report_pass(&mut self, pass: &str, state: &Moved) {
        let Some(gone) = state.whole.get(pass) else { return };
        let Why::Poisoned { root, event, .. } = &gone.why else { return };
        // The place the pass walks, as written (`t.items`): through the
        // root nearest the loop, one derived from another the pass reaches
        // (the handle `t`, not the list `teams` it is in).
        let links = state.links.get(pass).cloned().unwrap_or_default();
        let derived = |l: &&FlowLink| state.links.get(self.storage(&l.root)).is_some_and(|ls| ls.iter().any(|d| links.iter().any(|o| o.root == d.root)));
        let named = links.iter().find(derived).or_else(|| links.iter().find(|l| l.root == *root));
        let mut written = written_name(named.map_or(root.as_str(), |l| l.root.as_str())).to_string();
        if written.starts_with("__") {
            return;
        }
        if let Some(path) = named.and_then(|l| l.path.as_ref()) {
            for step in path {
                written.push_str(&step.to_string());
            }
        }
        let span = self.pass_spans.get(pass).copied().unwrap_or(gone.span);
        if !self.reported.insert(span) {
            return;
        }
        let event = *event;
        let poison = self.copied_poison(CopiedSubject::Loop, event, gone.span).unwrap_or(PoisonUse::LoopSource { root: written.clone(), event });
        let message = poison_message(&written, &poison, "");
        self.out.push(FlowDiagnostic { poison: Some(poison), ..FlowDiagnostic::new(span, message, written, gone.span) });
    }

    fn walk_expr(&mut self, e: &Expr, moved: &mut Moved) -> Flow {
        // [fate-move-mode] A move or mutation of a derived local here.
        let uses = self.uses_at(e.span, false);
        let refused = if uses.is_empty() { Vec::new() } else { self.derived_uses(&uses, e.span, moved) };
        let flow = self.walk_expr_kind(e, moved);
        // [fate-held] A holder this call stored into holds what it stored.
        if let Some(gains) = self.fate.and_then(|f| f.gains.get(&e.span)) {
            for (local, links) in gains {
                let ls = moved.links.entry(self.storage(local).to_string()).or_default();
                ls.extend(links.iter().cloned());
                dedupe_links(ls);
                if self.lambdas > 0 {
                    self.lambda_gains.push((local.clone(), links.clone()));
                }
            }
        }
        // [fate-poison] A mutation the checker placed here (a call's `Mut`
        // argument, an iterated subject) lands after the expression — but
        // not one refused as an S1 error [fate-derived-readonly].
        let mut events = self.mutations_at(e.span, false);
        events.retain(|ev| !refused.iter().any(|l| written_name(l) == ev.root));
        self.apply_mutations(&events, e.span, moved);
        if self.deciding {
            self.virtual_here(e.span, moved);
        }
        flow
    }

    fn walk_expr_kind(&mut self, e: &Expr, moved: &mut Moved) -> Flow {
        match &e.kind {
            ExprKind::Read { place, consume, moved: checker_moved } => {
                self.walk_steps(place, moved);
                // [fate-move-mode] Data moved out of a projection of a `for`
                // binding, or of a value derived from one, makes its loop
                // iterate by value.
                if self.deciding && *consume {
                    if let Some(root) = self.fate.and_then(|f| f.projection_moves.get(&e.span)) {
                        let root = root.clone();
                        self.note_by_value(&root, moved);
                    }
                }
                if !self.report_use(&place.root.0, e.span, moved)
                    && !self.report_arm_use(&place.root.0, &e.ty, place.steps.is_empty(), e.span, moved)
                    && !self.report_position_use(&place.root.0, &place.steps, e.span, moved)
                {
                    self.report_part_use(&place.root.0, &place.steps, e.span, moved);
                }
                if self.refused.contains(&e.span) {
                    // [fate-derived-readonly] Refused: the move is not made.
                } else if *checker_moved && !(place.steps.is_empty() && crate::types::moves_for_free(&e.ty)) {
                    // The checker consumed the root here: a fn value, or a
                    // projection whose move took its root wholly. (It also
                    // marks a narrowed Copy scalar, judging by the declared
                    // union; the value's own type says it is a copy
                    // [copy-scalar-free].)
                    let root = self.root_of(&place.root.0);
                    self.mark_moved_whole(&root, e.span, moved);
                } else if *consume && place.steps.is_empty() {
                    self.mark_moved(&place.root.0, &e.ty, e.span, moved);
                } else if *consume {
                    // [fate-partial-move] A projection moved out of its root:
                    // the checker records the place, not the variable.
                    self.mark_part_moved(&place.root.0, &place.steps, e.span, moved);
                } else if self.fate.is_some_and(|f| f.copied_moves.contains_key(&e.span)) {
                    // [fate-partial-move] A copy of immutable data handed to a
                    // consuming position ends what views the place: a later
                    // read of such a view is refused, naming `copy(…)`.
                    self.below_only = true;
                    for (r, p) in self.event_roots(&place.root.0, &place.steps, moved) {
                        self.poison(&r, p.as_deref(), "copied", e.span, None, moved);
                    }
                    self.below_only = false;
                }
                Flow::FallsThrough
            }
            // [fn-once] A call of a local is a use of it; a call the checker
            // recorded as consuming it (a `once` fn) is its move, after the
            // arguments.
            ExprKind::Call { target: FnRef::Local(l), args, moved: consumes, .. } => {
                if !self.report_use(&l.0, e.span, moved) {
                    self.report_position_use(&l.0, &[], e.span, moved);
                }
                let mut flow = Flow::FallsThrough;
                for a in args {
                    if self.walk_expr(a, moved) == Flow::Leaves {
                        flow = Flow::Leaves;
                    }
                }
                if *consumes && !self.refused.contains(&e.span) {
                    self.mark_moved_whole(&l.0, e.span, moved);
                }
                if e.ty == Ty::Never {
                    flow = Flow::Leaves;
                }
                flow
            }
            ExprKind::FnValue(FnRef::Local(l)) => {
                if !self.report_use(&l.0, e.span, moved) {
                    self.report_position_use(&l.0, &[], e.span, moved);
                }
                Flow::FallsThrough
            }
            ExprKind::Branch { id, arms, otherwise } => {
                for (i, (cond, _)) in arms.iter().enumerate() {
                    let mut tested = Vec::new();
                    self.tested_in(cond, &mut tested);
                    self.conds.insert((id.0, i), tested);
                }
                // A block expression (one always-true arm, the builder's,
                // spanning the whole branch): the statements run in
                // sequence, nothing forks. A written `if true { … }` is a
                // branch like any other (its condition has its own span).
                if arms.len() == 1 && otherwise.is_none() && matches!(arms[0].0.kind, ExprKind::Bool(true)) && arms[0].0.span == e.span {
                    return self.walk_block(&arms[0].1, moved);
                }
                let mut falls: Vec<Moved> = Vec::new();
                for (cond, body) in arms {
                    self.walk_expr(cond, moved);
                    let mut path = moved.clone();
                    if self.walk_block(body, &mut path) == Flow::FallsThrough {
                        falls.push(path);
                    }
                }
                match otherwise {
                    Some(body) => {
                        let mut path = moved.clone();
                        if self.walk_block(body, &mut path) == Flow::FallsThrough {
                            falls.push(path);
                        }
                    }
                    None => {
                        if !arms.iter().any(|(c, _)| matches!(c.kind, ExprKind::Bool(true))) {
                            falls.push(moved.clone());
                        }
                    }
                }
                let flow = if falls.is_empty() { Flow::Leaves } else { Flow::FallsThrough };
                // An assignment in an arm revived its local on that path
                // only: the join says the rest.
                self.join(falls, moved);
                flow
            }
            ExprKind::Switch { id, subject, arms } => {
                let tag = self.subject_of(subject);
                if let Some(t) = tag.clone() {
                    self.switches.insert(id.0, t);
                }
                // [fate-mixed-arm] A `when` over a whole local reads its tag.
                let was = std::mem::replace(&mut self.tag_read, tag.is_some());
                self.walk_expr(subject, moved);
                self.tag_read = was;
                if let Some(t) = tag {
                    let now = moved.whole.get(&t).cloned();
                    moved.at_test.insert(t, now);
                }
                let mut falls: Vec<Moved> = Vec::new();
                for arm in arms {
                    let mut path = moved.clone();
                    if self.walk_block(&arm.body, &mut path) == Flow::FallsThrough {
                        falls.push(path);
                    }
                }
                let flow = if falls.is_empty() { Flow::Leaves } else { Flow::FallsThrough };
                self.join(falls, moved);
                flow
            }
            ExprKind::Lambda { params, body, captures, .. } => {
                let mut inner = moved.clone();
                for p in params {
                    self.decl_ty.insert(p.local.0.clone(), p.ty.clone());
                    inner.forget(&p.local.0);
                }
                let loops = std::mem::take(&mut self.loops);
                let gains = std::mem::take(&mut self.lambda_gains);
                self.lambdas += 1;
                self.walk_block(body, &mut inner);
                self.lambdas -= 1;
                self.loops = loops;
                // [fate-held] A holder the body stored into holds what it
                // stored from where the lambda is made.
                let gained = std::mem::replace(&mut self.lambda_gains, gains);
                for (local, links) in &gained {
                    let ls = moved.links.entry(self.storage(local).to_string()).or_default();
                    ls.extend(links.iter().cloned());
                    dedupe_links(ls);
                }
                if self.lambdas > 0 {
                    self.lambda_gains.extend(gained);
                }
                for c in captures {
                    if c.consumed {
                        self.mark_moved_whole(&c.local.0, e.span, moved);
                    }
                }
                Flow::FallsThrough
            }
            // [proj-query] [proj-assert] Flow-neutral: nothing is read,
            // moved or changed; the state is noted.
            ExprKind::ProjProbe(p) => {
                if !self.deciding {
                    let found = self.probe(p, moved);
                    self.probes.insert(e.span, found);
                }
                Flow::FallsThrough
            }
            ExprKind::Try { body, .. } => self.walk_block(body, moved),
            ExprKind::WaitFor { local, token_ty, body } => {
                self.decl_ty.insert(local.0.clone(), token_ty.clone());
                moved.forget(&local.0);
                self.walk_block(body, moved);
                Flow::FallsThrough
            }
            _ => {
                let mut tag = false;
                let tested = match &e.kind {
                    ExprKind::Test { id, subject, .. } => self.subject_of(subject).map(|t| (id.0, t)),
                    _ => None,
                };
                if let Some((id, t)) = &tested {
                    self.tests.insert(*id, t.clone());
                    tag = true;
                }
                // [fate-mixed-arm] An `is` test of a whole local reads its tag.
                let was = std::mem::replace(&mut self.tag_read, tag);
                let mut flow = Flow::FallsThrough;
                each_operand(e, &mut |sub| {
                    if self.walk_expr(sub, moved) == Flow::Leaves {
                        flow = Flow::Leaves;
                    }
                });
                self.tag_read = was;
                if let Some((_, t)) = tested {
                    let now = moved.whole.get(&t).cloned();
                    moved.at_test.insert(t, now);
                }
                if matches!(e.kind, ExprKind::Throw { .. } | ExprKind::Unreachable { .. }) || e.ty == Ty::Never {
                    flow = Flow::Leaves;
                }
                flow
            }
        }
    }

    /// The set after a fork: the union of the arms that fall through, or the
    /// set before the arms when every arm leaves.
    fn join(&self, falls: Vec<Moved>, moved: &mut Moved) {
        let mut it = falls.into_iter();
        let Some(mut acc) = it.next() else { return };
        for other in it {
            join_into(&mut acc, other);
        }
        *moved = acc;
    }
}

/// Moved on either path is moved; so is a place moved out on either
/// [fate-partial-move] (union, the earlier path's move first, as the
/// checker's `merge_fallthrough` joined its `moved_places`).
fn join_into(acc: &mut Moved, other: Moved) {
    for (k, v) in other.whole {
        match acc.whole.get_mut(&k) {
            // [fate-poison] The reason kept is the first path's poison, if
            // any path has one (the checker's `merge_fallthrough`).
            Some(have) => {
                if have.why == Why::Moved && v.why != Why::Moved {
                    *have = v;
                }
            }
            None => {
                acc.whole.insert(k, v);
            }
        }
    }
    // [fate-link] Links union: may-be-linked is linked.
    for (k, ls) in other.links {
        let have = acc.links.entry(k).or_default();
        for l in ls {
            match have.iter_mut().find(|e| same_link_root(e, &l)) {
                // [fate-position] Reached elsewhere on the other path: the
                // positions' common prefix.
                Some(e) => {
                    e.fn_held |= l.fn_held;
                    merge_reach(e, &l)
                }
                None => have.push(l),
            }
        }
    }
    // [fate-position] Poisoned at a position, or spared, on either path.
    for (k, list) in other.poisoned_at {
        let have = acc.poisoned_at.entry(k).or_default();
        for (p, g) in list {
            if !have.iter().any(|(q, _)| *q == p) {
                have.push((p, g));
            }
        }
    }
    acc.spared.extend(other.spared);
    // [fate-poison] Alive at the test on either path counts as alive there:
    // an event since then reaches the narrowing.
    for (k, then) in other.at_test {
        match acc.at_test.get_mut(&k) {
            Some(have) => {
                if then.is_none() {
                    *have = None;
                }
            }
            None => {
                acc.at_test.insert(k, then);
            }
        }
    }
    // [proj-query] Poisoned on a root on either path: the first path's event.
    for (k, list) in other.root_events {
        let have = acc.root_events.entry(k).or_default();
        for (p, e) in list {
            if !have.iter().any(|(q, f)| *q == p && f.root == e.root) {
                have.push((p, e));
            }
        }
    }
    // [fate-mixed-arm] Poisoned on its projection arms on either path.
    for (k, g) in other.arm_poisoned {
        if !acc.whole.contains_key(&k) {
            acc.arm_poisoned.entry(k).or_insert(g);
        }
    }
    for (root, list) in other.parts {
        for (path, span) in list {
            acc.add_part(&root, path, span);
        }
    }
    // [fate-move-mode] Taken ownership on any path is taken (the checker's
    // `take_ownership_on_paths` did it at the join until R8 piece 8).
    acc.decided_here.extend(other.decided_here);
}

/// [fate-move-mode] The suffix of a link's root naming a binding no longer
/// in scope (an earlier binding of the name): no local is named so, so it
/// poisons nothing, but its stamp still names the binding that made it,
/// and its written name what it was bound from (the S1 error says so).
const GONE: &str = "~gone";

/// [fate-poison] The prefix of a `for` pass's local (`start_pass`): no
/// written name has it.
const PASS: &str = "__for~pass";

/// Two links to the same root, as the checker's links are by variable: a
/// link to a binding gone from scope is its own, by the binding that made it.
fn same_link_root(a: &FlowLink, b: &FlowLink) -> bool {
    a.root == b.root && (!a.root.ends_with(GONE) || a.stamp == b.stamp)
}

/// [fate-position] `b`'s reach of the root joined into `a`'s: the common
/// prefix of the positions; one that reaches nowhere adds nothing.
fn merge_reach(a: &mut FlowLink, b: &FlowLink) {
    if b.apart {
        return;
    }
    if a.apart {
        a.apart = false;
        a.at = b.at.clone();
        return;
    }
    a.at = match (&a.at, &b.at) {
        (Some(x), Some(y)) => {
            let common: Path = x.iter().zip(y).take_while(|(p, q)| p == q).map(|(p, _)| p.clone()).collect();
            if common.is_empty() { None } else { Some(common) }
        }
        _ => None,
    };
}

fn dedupe_links(ls: &mut Vec<FlowLink>) {
    let mut out: Vec<FlowLink> = Vec::new();
    for l in ls.drain(..) {
        match out.iter_mut().find(|e| same_link_root(e, &l)) {
            Some(e) => e.fn_held |= l.fn_held,
            None => out.push(l),
        }
    }
    *ls = out;
}

/// A local's name as written: the builder suffixes a rebinding (`x~2`).
/// [fate-derived-readonly] [proj-readonly] The S1 error for a use (`action`)
/// of the derived local written `name`, derived through `links` (not
/// empty): a wholesale projection is the root's own data seen through
/// `proj`, read-only whatever its `Mut` says, and `copy` is the way to a
/// value of one's own.
fn derived_message(action: &str, name: &str, links: &[FlowLink]) -> Message {
    let root = written_name(&links[0].root);
    if links.iter().any(|l| l.borrowed && !l.held) {
        // [proj-consume] Giving a projection away is its own error; a write
        // through a read-only one is [proj-readonly]'s.
        if action != "mutate" {
            return messages::proj_consume_moved(&format!("cannot {action} `{name}`, a projection of `{root}`"));
        }
        return messages::proj_readonly_projection_use(action, &name, &root);
    }
    messages::fate_derived_readonly_shares_fate(&action, &name, &root)
}

fn written_name(local: &str) -> &str {
    match local.find('~') {
        Some(i) => &local[..i],
        None => local,
    }
}

/// The operand expressions of `e` in evaluation order — everything but the
/// forms `walk_expr` handles itself (branches, switches, lambdas, `try`,
/// `wait for`). A read's index steps are its operands.
fn each_operand(e: &Expr, f: &mut impl FnMut(&Expr)) {
    match &e.kind {
        ExprKind::Read { place, .. } => {
            for s in &place.steps {
                if let Step::Index(i) = s {
                    f(i);
                }
            }
        }
        ExprKind::Call { args, .. }
        | ExprKind::Op { args, .. }
        | ExprKind::Tuple(args)
        | ExprKind::List(args)
        | ExprKind::Array(args)
        | ExprKind::Concat(args)
        | ExprKind::SelfSend { args, .. } | ExprKind::OwnCall { args, .. } => {
            for a in args {
                f(a);
            }
        }
        ExprKind::MemberCall { instance, args, .. } | ExprKind::HandlerCall { instance, args, .. } => {
            f(instance);
            for a in args {
                f(a);
            }
        }
        ExprKind::Construct { fields } => {
            for (_, v) in fields {
                f(v);
            }
        }
        ExprKind::Send { addr, args, .. } => {
            f(addr);
            for a in args {
                f(a);
            }
        }
        ExprKind::ReplyTo { target, captures, pool, .. } => {
            if let ReplyTarget::Task { effects, .. } = target {
                for x in effects {
                    f(x);
                }
            }
            for c in captures {
                f(c);
            }
            if let Some(p) = pool {
                f(p);
            }
        }
        ExprKind::Spawn { handler, deps, pool, join, .. } => {
            f(handler);
            for d in deps {
                f(d);
            }
            if let Some(p) = pool {
                f(p);
            }
            if let Some(j) = join {
                f(j);
            }
        }
        ExprKind::Test { subject, .. } => f(subject),
        ExprKind::Assert { cond, message, .. } => {
            f(cond);
            if let Some(m) = message {
                f(m);
            }
        }
        ExprKind::Unreachable { message, .. } => {
            if let Some(m) = message {
                f(m);
            }
        }
        ExprKind::MakeUnion { value, .. }
        | ExprKind::Rewrap { value, .. }
        | ExprKind::DropMut { value }
        | ExprKind::IntoMut { value } | ExprKind::UnwrapArm { value, .. } | ExprKind::WrapArm { value, .. } | ExprKind::Held { value, .. }
        | ExprKind::Present { value }
        | ExprKind::BorrowAs { value, .. }
        | ExprKind::Widen { value }
        | ExprKind::Spread { value }
        | ExprKind::AddrInstance { addr: value }
        | ExprKind::Handle { instance: value } => f(value),
        // [error-trace-cause] The message, then the traces it reads: each a read of its place,
        // never a move.
        ExprKind::Throw { message: value, .. } | ExprKind::CarryTrace { value, .. } | ExprKind::Returned { value, .. } => {
            f(value);
            for s in e.kind.trace_sources() {
                f(&s.read(Ty::Trace, e.span));
            }
        }
        ExprKind::Int(_)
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
        | ExprKind::Branch { .. }
        | ExprKind::Switch { .. }
        | ExprKind::Lambda { .. }
        | ExprKind::Try { .. }
        | ExprKind::WaitFor { .. } => {}
    }
}

/// [fate-mixed-arm] Whether a type may hold a projection: a `proj` (or
/// position) qualifier on it or inside it, a view struct (`views`, which
/// holds one in a field), or a type variable, which may be one.
fn holds_proj(t: &Ty, views: &HashSet<String>) -> bool {
    // [tag-claims] A tag holds its payload's claims.
    match t.untag().walk_form() {
        UnionForm::One(Ty::Qualified { quals, base }) => quals.iter().any(|q| crate::types::is_proj_name(&q.name)) || holds_proj(base, views),
        UnionForm::Arms(arms) | UnionForm::One(Ty::Tuple(arms)) => arms.iter().any(|a| holds_proj(a, views)),
        UnionForm::One(Ty::Named { name, args, .. }) => views.contains(name) || args.iter().any(|a| holds_proj(a, views)),
        UnionForm::One(Ty::Array(e)) => holds_proj(e, views),
        UnionForm::One(Ty::Var(_) | Ty::RootedVar { .. } | Ty::Unknown) => true,
        UnionForm::One(Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_)) => false,
        _ => false,
    }
}

/// [fate-mixed-arm] A mixed type: a union with an arm that might be a
/// projection beside a value arm that holds none (`Str in xs | Str`).
fn is_mixed(t: &Ty, views: &HashSet<String>) -> bool {
    match t.union_form() {
        UnionForm::Arms(arms) => arms.iter().any(|a| holds_proj(a, views)) && arms.iter().any(|a| !a.is_none_ty() && !holds_proj(a, views)),
        UnionForm::One(Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. }) => false,
        _ => false,
    }
}

// ================= [fn-recursion-always] =================

/// [fn-recursion-always] How the paths through a node can end, from its
/// start, when they do not call the fn itself first: each flag is one way;
/// none set is every path calling it.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
struct Ends {
    /// Reaching the node's end: the next one runs.
    falls: bool,
    /// Leaving the fn: a `return`, a `throw` no `try` here catches, a
    /// `Never` that is not the call, a call that may throw.
    leaves: bool,
    /// A `break` or `continue`: the enclosing loop goes on.
    jumps: bool,
    /// A throw the enclosing `try` catches.
    caught: bool,
}

impl Ends {
    const FALLS: Ends = Ends { falls: true, leaves: false, jumps: false, caught: false };
    const LEAVES: Ends = Ends { falls: false, leaves: true, jumps: false, caught: false };

    /// Either path.
    fn or(self, o: Ends) -> Ends {
        Ends { falls: self.falls || o.falls, leaves: self.leaves || o.leaves, jumps: self.jumps || o.jumps, caught: self.caught || o.caught }
    }

    /// This, then `next` on the paths that reach the end.
    fn then(self, next: impl FnOnce() -> Ends) -> Ends {
        if !self.falls {
            return self;
        }
        Ends { falls: false, ..self }.or(next())
    }
}

/// [fn-recursion-always] The must-walk: from the fn's entry, does every path
/// call the fn itself before it can end? Calls by `FnRef::Decl`, whatever
/// their arguments; a loop may not run; a lambda's body is not on the path.
struct Always<'a> {
    id: crate::DeclId,
    throws: &'a HashMap<crate::DeclId, bool>,
    /// The fn may throw: a call through a fn value or a member may.
    own_throws: bool,
    in_try: usize,
    /// The calls of the fn itself the walk reached.
    calls: Vec<Span>,
}

impl Always<'_> {
    fn exits(&self) -> Ends {
        if self.in_try > 0 {
            Ends { caught: true, ..Ends::default() }
        } else {
            Ends::LEAVES
        }
    }

    fn all(&mut self, es: &[Expr]) -> Ends {
        let mut out = Ends::FALLS;
        for e in es {
            out = out.then(|| self.expr(e));
        }
        out
    }

    fn block(&mut self, b: &Block) -> Ends {
        let mut out = Ends::FALLS;
        for s in &b.stmts {
            out = out.then(|| self.stmt(s));
        }
        match &b.value {
            Some(v) => out.then(|| self.expr(v)),
            None => out,
        }
    }

    /// A loop: its body may not run, and its breaks and continues are its own.
    fn looped(body: Ends) -> Ends {
        Ends { falls: true, jumps: false, ..body }
    }

    fn stmt(&mut self, s: &Stmt) -> Ends {
        match s {
            Stmt::Loop { body, .. } => Self::looped(self.block(body)),
            Stmt::ForEach { iterable, body, .. } => {
                let first = self.expr(iterable);
                first.then(|| Self::looped(self.block(body)))
            }
            Stmt::Let { value, .. } | Stmt::Expr(value) => self.expr(value),
            Stmt::Assign { place, value } => self.place(place).then(|| self.expr(value)),
            Stmt::Return(value, _) => {
                let before = match value {
                    Some(v) => self.expr(v),
                    None => Ends::FALLS,
                };
                before.then(|| Ends::LEAVES)
            }
            Stmt::Break | Stmt::Continue => Ends { jumps: true, ..Ends::default() },
            Stmt::Alias { .. } | Stmt::Narrow { .. } | Stmt::Retype { .. } | Stmt::Unpack { .. } | Stmt::Obligation(_) => Ends::FALLS,
        }
    }

    fn place(&mut self, p: &Place) -> Ends {
        let mut out = Ends::FALLS;
        for step in &p.steps {
            if let Step::Index(i) = step {
                out = out.then(|| self.expr(i));
            }
        }
        out
    }

    /// After a call's operands: a call that may throw may leave, and one
    /// typed `Never` does.
    fn called(&self, may_throw: bool, ty: &Ty) -> Ends {
        if matches!(ty, Ty::Never) {
            return Ends::LEAVES;
        }
        if may_throw {
            return Ends::FALLS.or(self.exits());
        }
        Ends::FALLS
    }

    fn expr(&mut self, e: &Expr) -> Ends {
        match &e.kind {
            ExprKind::Int(_)
            | ExprKind::Long(_)
            | ExprKind::Float(_)
            | ExprKind::Double(_)
            | ExprKind::Bool(_)
            | ExprKind::Char(_)
            | ExprKind::Str(_)
            | ExprKind::Unit
            | ExprKind::MakeNone
            | ExprKind::SelfAddr
            | ExprKind::FnValue(_)
            | ExprKind::Lambda { .. }
            | ExprKind::ProjProbe(_) => Ends::FALLS,
            ExprKind::Read { place, .. } => self.place(place),
            ExprKind::Call { target, args, .. } => {
                let before = self.all(args);
                before.then(|| match target {
                    FnRef::Decl(d) if *d == self.id => {
                        self.calls.push(e.span);
                        Ends::default()
                    }
                    FnRef::Decl(d) => self.called(self.throws.get(d).copied().unwrap_or(true), &e.ty),
                    FnRef::Local(_) => self.called(self.own_throws, &e.ty),
                })
            }
            ExprKind::MemberCall { instance, args, .. } | ExprKind::HandlerCall { instance, args, .. } => {
                let before = self.expr(instance).then(|| self.all(args));
                before.then(|| self.called(self.own_throws, &e.ty))
            }
            ExprKind::Op { op: Op::And | Op::Or, args } => match args.split_first() {
                Some((first, rest)) => self.expr(first).then(|| {
                    let maybe = self.all(rest);
                    maybe.or(Ends::FALLS)
                }),
                None => Ends::FALLS,
            },
            ExprKind::Op { args, .. }
            | ExprKind::Tuple(args)
            | ExprKind::List(args)
            | ExprKind::Array(args)
            | ExprKind::Concat(args)
            | ExprKind::SelfSend { args, .. } | ExprKind::OwnCall { args, .. } => self.all(args),
            ExprKind::Construct { fields } => {
                let mut out = Ends::FALLS;
                for (_, v) in fields {
                    out = out.then(|| self.expr(v));
                }
                out
            }
            ExprKind::MakeUnion { value, .. }
            | ExprKind::Rewrap { value, .. }
            | ExprKind::DropMut { value }
            | ExprKind::IntoMut { value } | ExprKind::UnwrapArm { value, .. } | ExprKind::WrapArm { value, .. }
            | ExprKind::Held { value, .. }
            | ExprKind::Present { value }
            | ExprKind::BorrowAs { value, .. }
            | ExprKind::Widen { value }
            | ExprKind::Spread { value }
            | ExprKind::Handle { instance: value }
            | ExprKind::AddrInstance { addr: value } => self.expr(value),
            ExprKind::Test { subject, .. } => self.expr(subject),
            ExprKind::Branch { arms, otherwise, .. } => {
                // Each arm's path runs the conditions before it and its own;
                // the last path runs them all, then `otherwise`.
                let mut paths = Ends::default();
                let mut conds = Ends::FALLS;
                for (cond, body) in arms {
                    conds = conds.then(|| self.expr(cond));
                    if !conds.falls {
                        return paths.or(conds);
                    }
                    let arm = Ends { falls: false, ..conds }.or(self.block(body));
                    paths = paths.or(arm);
                }
                let last = conds.then(|| match otherwise {
                    Some(b) => self.block(b),
                    None => Ends::FALLS,
                });
                paths.or(last)
            }
            ExprKind::Switch { subject, arms, .. } => self.expr(subject).then(|| {
                let mut out = Ends::default();
                for arm in arms.iter().filter(|a| !dead_else(a)) {
                    out = out.or(self.block(&arm.body));
                }
                if arms.is_empty() {
                    out = Ends::FALLS;
                }
                out
            }),
            ExprKind::Try { body, .. } => {
                self.in_try += 1;
                let inside = self.block(body);
                self.in_try -= 1;
                // A caught throw goes on after the `try`.
                Ends { caught: false, falls: inside.falls || inside.caught, ..inside }
            }
            // [error-trace-cause] The traces a throw reads are read where it is, after its message.
            ExprKind::Throw { message, .. } => {
                let reads: Vec<Expr> = e.kind.trace_sources().into_iter().map(|s| s.read(Ty::Trace, e.span)).collect();
                self.expr(message).then(|| self.all(&reads)).then(|| self.exits())
            }
            // [error-trace-store] The trace a rebuilt `Err` carries is read after it is built.
            ExprKind::CarryTrace { value, .. } | ExprKind::Returned { value, .. } => {
                let reads: Vec<Expr> = e.kind.trace_sources().into_iter().map(|s| s.read(Ty::Trace, e.span)).collect();
                self.expr(value).then(|| self.all(&reads))
            }
            // A failed assertion traps: that path ends the program.
            ExprKind::Assert { cond, .. } => self.expr(cond).then(|| Ends::FALLS.or(Ends::LEAVES)),
            ExprKind::Unreachable { .. } | ExprKind::Unsupported(_) => Ends::LEAVES,
            ExprKind::Spawn { handler, deps, pool, join, .. } => {
                let mut out = self.expr(handler).then(|| self.all(deps));
                for x in pool.iter().chain(join.iter()) {
                    out = out.then(|| self.expr(x));
                }
                out
            }
            ExprKind::Send { addr, args, .. } => self.expr(addr).then(|| self.all(args)),
            ExprKind::ReplyTo { captures, pool, .. } => {
                let out = self.all(captures);
                match pool {
                    Some(p) => out.then(|| self.expr(p)),
                    None => out,
                }
            }
            ExprKind::WaitFor { body, .. } => self.block(body),
        }
    }
}

/// [ir-switch] The `Else` arm the builder adds where the arms cover every
/// runtime arm: never taken, so not a path.
fn dead_else(arm: &SwitchArm) -> bool {
    matches!(arm.test, ArmTest::Else)
        && arm.body.value.is_none()
        && matches!(arm.body.stmts.as_slice(), [Stmt::Expr(Expr { kind: ExprKind::Unreachable { message: Some(m), .. }, .. })]
            if matches!(&m.kind, ExprKind::Str(t) if t == DEAD_ELSE))
}

/// [fn-recursion-always] When every path through `f` calls `f` itself before
/// it can return or throw (Rust's `unconditional_recursion`): the calls,
/// for the warning to name. `None` for a fn with a path that ends without
/// it. Plain fns only (not a handler's members, not a `send fn`).
pub fn always_recurses(f: &FnDecl, throws: &HashMap<crate::DeclId, bool>) -> Option<Vec<Span>> {
    if f.kind != FnKind::Plain || f.send {
        return None;
    }
    let body = f.body.as_ref()?;
    let mut w = Always { id: f.id, throws, own_throws: f.throws.is_some(), in_try: 0, calls: Vec::new() };
    if w.block(body) != Ends::default() || w.calls.is_empty() {
        return None;
    }
    w.calls.sort_by_key(|s| s.order_key());
    w.calls.dedup_by_key(|s| s.order_key());
    Some(w.calls)
}
