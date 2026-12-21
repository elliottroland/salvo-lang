//! Statements, expressions and ownership for the Rust IR emitter.
//!
//! The ownership rule [rs-ir]: a local is `Owned`, or holds a reference
//! (`Ref`, `RefMut`: a lent parameter, a `proj` value, a narrowing that
//! reads in place), or is a field of the handler (`SelfField`). A read
//! that needs its own value moves it when the IR marks it consumed and the
//! storage is owned, and clones it otherwise; a lent argument borrows.

use std::collections::{HashMap, HashSet};

use salvo_core::types::{Ty, UnionForm};
use salvo_core::ir::sig;
use salvo_core::ir::{ArmTest, Block, Expr, ExprKind, FnKind, FnRef, Justification, Lit, Local, Op, Param, PassMode, Place, Stmt, Step};

use super::decls::{fn_ty_param_mode, FnPos};
use super::{is_copy_ty, is_mut, is_mut_borrow, is_proj, is_ref, ModuleEmitter};
use crate::emit::{escape_char, escape_format_text, escape_string, member_ident, rs_ident, stateful_trait_name, stateless_trait_name};
use crate::intrinsics::Spread;
use crate::messages;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Kind {
    Owned,
    Ref,
    RefMut,
    SelfField,
    /// [rs-elem-mut] [deduce-field] A name for a place, re-rendered at every
    /// use: a field path, or an element of an anchor at a position.
    Elem,
}

/// [rs-proj-partial] A local held as positions: for each of its
/// projection positions (a union arm, a tuple element), the root it is read
/// in, as Rust text (`None`: a constant only).
#[derive(Clone, Debug, Default)]
pub(crate) struct Partial {
    pub arms: HashMap<usize, Option<String>>,
    pub elems: HashMap<usize, Option<String>>,
    /// A struct's projection fields, by name: the tuple element holding
    /// each, and its root.
    pub fields: HashMap<String, (usize, Option<String>)>,
    /// A list of tuples: each element's positions' roots.
    pub list: Option<HashMap<usize, Option<String>>>,
}

/// [rs-generic-proj] A call-site callback lambda over positions
/// (the Rust rendering record §3.1): its fn type's parameters over a position
/// variable (by index, effects not counted) and the container each
/// indexes, whether it answers a position, and the refusal's words
/// (callee, variable, binding) should its body be one not rendered.
#[derive(Clone, Debug)]
pub(crate) struct FreeLambda {
    pub params: Vec<(usize, super::paths::Handle)>,
    pub answers_pos: bool,
    pub why: (String, String, String),
}

/// Per-fn state.
#[derive(Default)]
pub(crate) struct FnState {
    /// [rs-union-enum] Set while an argument built as a named generic enum
    /// is rendered for a parameter whose type is generic: the arm's path
    /// spells the enum's type arguments (`arm_path_raw` takes it).
    pub spell_enum_args: bool,
    /// The fn whose body this is ([rs-fn-field]'s call cycles).
    pub fn_id: Option<salvo_core::ir::DeclId>,
    /// [rs-lent] How each parameter of the closure `closure_params_at` last
    /// typed arrives, where its slot is a kept type variable.
    pub arrivals: Vec<Option<super::lent::Arrival>>,
    /// [rs-lent] The type variables a signature lends mutably
    /// (`Mut<'a, T>`), which are bounded `crate::lent::LentMut`.
    pub lent_mut_vars: HashSet<String>,
    /// [rs-lent] While `closure_params` types a fn value of this scope (not
    /// a callee's slot): its bundle is this scope's.
    pub own_scope_fn: bool,
    /// [rs-lent] [rs-root-bundle] While `closure_params_at` types a fn kept
    /// past the call (`Arc<dyn Fn>`, `impl Fn + 'static`): handed a bundle of
    /// roots, it takes plain borrows, as the bundled struct's field does.
    pub slot_stored: bool,
    /// [rs-lent] [rs-canbe-proj] The fn's rooted type variables: its
    /// callbacks over them take the elements, plain borrows.
    pub rooted_vars: HashSet<String>,
    /// [rs-lent] While a rooted callee's arguments are rendered: its rooted
    /// type variables, whose callbacks take plain borrows.
    pub callee_rooted: HashSet<String>,
    pub kinds: HashMap<String, Kind>,
    /// [rs-pick-handle] While a locator's call is rendered
    /// (`with_bound_anchor`), its container argument when a nested locator
    /// answers it (`get(get(ts, i) ?: return, 0)`): the argument's address
    /// and the path bound in the call's `pre`, which it is lent as instead
    /// of being evaluated again.
    pub bound_anchors: HashMap<usize, super::paths::Handle>,
    /// [rs-iter-place] The locals holding an element an iterator handed out
    /// as a writable place: read-only borrows here, so a write is refused.
    pub iter_places: HashSet<String>,
    /// [rs-iter-place] The walks held as positions (`positioned_walks`),
    /// and once bound, each walk, step and element of them with its root.
    pub pos_walks: HashSet<String>,
    pub pos_iters: HashMap<String, super::paths::Handle>,
    pub pos_steps: HashMap<String, super::paths::Handle>,
    pub pos_elems: HashMap<String, super::paths::Handle>,
    /// Every local the fn's body names anywhere (read, captured, called,
    /// narrowed, aliased or assigned).
    pub named: Option<HashSet<String>>,
    /// [rs-iter-place] How each walk of positions (not an adaptor over one)
    /// is held: detached from the list it walks, or over a list of positions.
    pub pos_shapes: HashMap<String, super::rooted::WalkShape>,
    /// [rs-iter-place] The elements of such walks bound as views (an
    /// `Enumerated` pair over a list of positions).
    pub pos_views: HashSet<String>,
    /// [rs-iter-place] While a walk call's arguments render, the bodies of
    /// its callbacks over the elements (by address): each takes the element
    /// itself (`&mut Player`), not a borrow of a borrow, so its parameters
    /// are not peeled, and no bundle (its wrapper takes that).
    pub walk_elems: HashSet<usize>,
    /// [rs-generic-proj] While a call's arguments render, its call-site
    /// callbacks written as lambdas (by body address): each fn-type
    /// parameter over a position (by index) and the container it indexes,
    /// whether the lambda answers a position, and the refusal's words.
    pub free_cbs: HashMap<usize, FreeLambda>,
    /// [rs-iter-place] The same callbacks' arguments (by address), however
    /// written (a lambda, a named fn, a local).
    pub walk_cb_args: HashSet<usize>,
    /// [rs-iter-place] The walk arguments (by address) to render positioned:
    /// adaptors handed to a positioned call, a bound walk's value.
    pub force_pos: HashSet<usize>,
    /// [rs-iter-place] Positions bound for a positioned walk the caller
    /// holds, to go ahead of the statement.
    pub walk_binds: Vec<String>,
    /// [rs-iter-place] Set while a walk call's arguments render.
    pub walk_args: bool,
    /// [rs-iter-place] Set once a walk call was refused, so its callback is
    /// not refused again.
    pub walk_refused: bool,
    /// [rs-callback-as-is] Set while the arguments of a call whose callbacks
    /// over positions were refused render, so a writing callback there is
    /// not refused again.
    pub free_cb_refused: bool,
    /// [rs-root-bundle] The type parameters of the declaration being
    /// rendered whose fn types take the bundle (empty outside a bundled one).
    pub bundle_vars: Vec<String>,
    /// [rs-root-bundle] The bundle's type where the code being rendered has
    /// one in scope as `__b_` (a bundled fn's body, a closure taking one).
    pub bundle: Option<String>,
    /// [rs-root-bundle] Whether that `__b_` is lent writable (`&mut`).
    pub bundle_mut: bool,
    /// [rs-slot-root] The name the hidden root in scope has: `__r0_` in a
    /// declaration's body, `__b_` in a closure handed one or in a fn over
    /// a bundled struct.
    pub bundle_val: String,
    /// [rs-slot-root] A declaration's hidden roots after the first, when
    /// it has several groups that take a parameter.
    pub extra_roots: Vec<super::bundle::HiddenRoot>,
    /// [rs-slot-root] Set while a `let` binds a handle to a call: a call
    /// answering a position of a top-level slot may answer it there.
    pub top_pos_let: bool,
    /// [rs-proj-held] The type of a call answering a writable join of one
    /// container's positions and named values over a top-level slot
    /// (`pick(p, d, c)`), while it renders: its slot arguments enter a
    /// `crate::seq::Held`, as a `?:` join's paths do.
    pub held_call: Option<Ty>,
    /// [rs-proj-held] While such a call's slot arguments render: the slot's variable and the
    /// `Held`'s type (`top_slot_args`).
    pub held_slot: Option<(String, Ty)>,
    /// [rs-slot-root] The root such a call's position is in, for that
    /// `let` to bind.
    pub top_pos_root: Option<super::paths::Handle>,
    /// [rs-generic-proj] The root of the positions the last call rendered
    /// answers as a list of a free variable held as positions, for a `let`
    /// whose binding names none (`map(hurt, (p) -> p)`).
    pub free_ret_root: Option<super::paths::Handle>,
    /// [rs-generic-proj] Set while `locator` renders a call answering a
    /// bare free variable held as positions (`heaviest(hurt, f)`): the
    /// call may answer the position, and sets `free_pos_ret` to its root.
    pub pos_ret: bool,
    pub free_pos_ret: Option<super::paths::Handle>,
    /// [rs-root-bundle] While a bundled callee's arguments render: its type
    /// parameters (whose fn types take the bundle) and the call's bundle type.
    pub callee_bundle: Option<(Vec<String>, String)>,
    /// [rs-root-bundle] While a call whose bundled structs hand their fns
    /// places of several roots renders (its arguments and its type
    /// arguments): the bundle it makes of them.
    pub call_tuple: Option<super::bundle::TupleBundle>,
    /// [rs-root-bundle] Inside a closure handed such a bundle: its roots,
    /// each rebound from `__b_` where the closure reads it.
    pub tuple_scope: Option<super::bundle::TupleBundle>,
    /// [rs-root-bundle] The read-only projections a closure handed such a
    /// bundle captures: held as positions in their root, so the closure
    /// resolves them in the bundle.
    pub bundle_pos: HashMap<String, Vec<String>>,
    /// The fn's own parameters.
    pub param_names: HashSet<String>,
    /// [rs-root-bundle] Whether a type of the fn's signature names roots
    /// (set as its parameters are bound and its result is read).
    pub sig_roots: bool,
    /// [rs-root-bundle] The locals bound to a struct made over a bundle of
    /// several roots, with those roots.
    pub tuple_made: HashMap<String, Vec<String>>,
    /// [rs-root-bundle] Inside a kept closure handed no bundle of several
    /// roots: one made there would move the roots into it.
    pub kept_closure: bool,
    /// [rs-root-bundle] A call over a bundle of several roots was refused:
    /// the calls rendered under it report nothing more.
    pub tuple_refused: bool,
    /// [rs-proj-partial] The locals whose reads the flow pass let stand
    /// after a change to one of their roots (`Decision::spared_locals`):
    /// each is held as positions, or the fn is refused.
    pub spared: std::collections::BTreeSet<String>,
    /// [rs-proj-partial] The locals held as positions.
    pub partials: HashMap<String, Partial>,
    /// [rs-proj-partial] The fn's binding links (`FateFacts::binds`), where
    /// a local is held as positions: which root each position holds.
    pub binds: HashMap<u32, Vec<salvo_core::check::FlowLink>>,
    /// The `Let` being rendered, by its node.
    pub cur_let: Option<u32>,
    /// Rendering a value the fn returns.
    pub in_return: bool,
    /// [rs-lent] The fn answers a lent result (`Ref<'a_, T>`,
    /// `ModuleEmitter::lent_result`).
    pub lent_ret: bool,
    /// [rs-lent] The value being rendered is wanted in its lent form: a lent
    /// value is passed on as it is, not copied, and a call answering a lent
    /// result is not owned. Cleared below a call and a statement.
    pub take_lent: bool,
    /// [rs-lent] `take_lent` handed to the call being rendered.
    pub call_take_lent: bool,
    /// [rs-lent] Locals bound and assigned only lent values of a type
    /// variable (`ModuleEmitter::lent_rebound_locals`): held as the lent form.
    pub lent_rebound: HashSet<String>,
    /// [rs-lent] Locals bound to a lent result whose source is written
    /// while they are read (`ModuleEmitter::lent_written_sources`): the
    /// callee and the source, for the refusal.
    pub lent_written: HashMap<String, (String, String)>,
    /// [rs-lent] The call being rendered takes several lent parameters at
    /// one lifetime: a lent value handed to one is shortened
    /// (`Lent::shorten`).
    pub shorten_lent: bool,
    /// [rs-loop-temp] Inside a loop whose body assigns a projection local
    /// declared outside it.
    pub loop_keeps_outer: bool,
    /// [rs-proj-partial] The locals to hold as positions: the spared ones,
    /// and the locals they are read out of (a list of pairs a spared pair
    /// was picked from).
    pub need_positions: std::collections::BTreeSet<String>,
    /// [rs-proj-partial] Spared locals that are a single borrow read out of
    /// a position (`let name = first.0`): a borrow of that root alone.
    pub resolved: HashSet<String>,
    /// [rs-proj-partial] Spared locals some binding of which held positions
    /// (or a borrow read out of one), and ones some binding of which did not.
    pub positioned: HashSet<String>,
    pub unpositioned: HashSet<String>,
    pub tys: HashMap<String, Ty>,
    /// The lifetime a `proj` type renders with, while one is being spelled.
    pub lt: Option<String>,
    pub ret: Option<Ty>,
    pub ret_lt: bool,
    pub tmp: usize,
    pub test_arms: HashMap<(u32, usize), ArmTest>,
    /// Locals some read consumes.
    pub consumed: HashSet<String>,
    /// Locals passed where a `LentMut` parameter is.
    pub lent_mut: HashSet<String>,
    /// Handler-instance locals and how many handles they back.
    pub handles: HashMap<String, usize>,
    /// Handler-instance locals shared behind an `Arc` (several faces).
    pub shared_inst: HashSet<String>,
    /// [rs-loc] Rendering a locator variant: the anchor parameter, and
    /// whether the position is optional.
    pub loc: Option<(String, bool)>,
    /// [rs-loc] Loop locals bound to a position of the anchor: the handle
    /// the element is.
    pub loc_index: HashMap<String, super::paths::Handle>,
    /// [rs-loc] Position locals bound `let mut` because they are re-pointed
    /// later: the local, and the index variable it owns.
    pub repointable: HashMap<String, String>,
    /// [rs-loc] In a locator, the walks of a place of the anchor (a
    /// `for`'s pass over it): the handle of the place walked, and its type.
    pub loc_walks: HashMap<String, (super::paths::Handle, Ty)>,
    /// [rs-loc] In a locator, the steps of those walks: the walk each
    /// step's answer hands out a place in.
    pub loc_steps: HashMap<String, String>,
    /// [rs-path] The path type a locator answers.
    pub loc_pt: Option<super::paths::PathTy>,
    /// [rs-place] A locator answering places of its own `T` through
    /// `Placed<__M_>`: the variable (`ir_emit/placed.rs`).
    pub placed: Option<String>,
    /// [rs-place] The locator call being rendered is this fn's forward of a
    /// place of its own `T`, which passes its own marker.
    pub placed_fwd: bool,
    /// [rs-place] [rs-generic-proj] Set for the next `loc_call`: its
    /// variable is bound to positions the caller holds, so the place
    /// collapses to the stored position (`Stored`).
    pub placed_stored: bool,
    /// [rs-place] Set for the next `locator`: the caller borrows the place
    /// (a pick into a `T in _` field, a position held), so a `Placed`
    /// locator over a Copy scalar answers its path (`Owned`), not the value.
    pub placed_path: bool,
    /// [rs-path] Handle locals: the container's root and the path.
    pub ref_handles: HashMap<String, super::paths::HandleBinding>,
    /// [rs-binder-path] The subjects (as place text) a binder of a `Mut` arm is a path into: a later
    /// narrowing of one to a `Mut` arm is a path too, so no `&mut` of the subject outlives a write
    /// through the binder.
    pub arm_binder_roots: HashSet<String>,
    /// [rs-proj-held] The container a `Held` being built holds its positions
    /// in, once a borrowed path names it.
    pub held_prefix: Option<super::paths::Handle>,
    /// [rs-proj-held] The named values a `Held` being built may stand for,
    /// in the order its `Name` indices count: each its root's spelling in
    /// the type (`o`, `t.p`), the place's code, and whether it is a whole
    /// local the fn owns (one its answer may take as it leaves).
    pub held_names: Vec<(String, String, bool)>,
    /// [rs-proj-held] Set while a locator's answer is rendered: a held local
    /// read there is moved out, the fn leaving.
    pub held_answer: bool,
    /// [rs-pos-list] Lists of positions (`List<Mut X in xs>`, a
    /// `Vec<usize>`): the handle of the root each element resolves against.
    pub pos_lists: HashMap<String, super::paths::Handle>,
    /// [rs-pos-list] Rendering `size(xs)` over a list of positions, the
    /// one call such a list may be passed to.
    pub pos_list_size: bool,
    /// [rs-view] View locals and parameters, by their Rust text: the root
    /// their writable fields' positions resolve against.
    pub views: HashMap<String, super::views::ViewBinding>,
    /// [rs-view] A fn answering a view: the places its result's roots
    /// name, one per root slot, which every view it returns must look into
    /// (a parameter whole, or the one field path below it its returns give).
    pub ret_view_roots: Option<Vec<super::paths::Handle>>,
    /// [rs-view] A fn answering a view that carries its path: per root
    /// slot, the parameter the slot names and the path type from it to the
    /// root, which each return writes into the view's `__root{k}_`.
    pub ret_root_paths: Option<Vec<Option<(super::paths::Handle, super::paths::PathTy)>>>,
    /// [proj-disjoint] The location of the call whose arguments are being
    /// split: where two that are one place trap.
    pub split_at: Option<String>,
    /// [rs-path] A place being rendered for a write (an enum path is then
    /// walked `&mut`).
    pub place_mut: bool,
    /// [rs-str-borrow] Whether the union being lent may hold its string
    /// arms as `&str` already (a kept union parameter's, a projection's),
    /// though its type says owned.
    pub lend_str_borrowed: bool,
    /// [rs-union-convert] [proj-opt-slot] The pairing of the `BorrowAs` being
    /// lent, the core's (`BorrowArm.from_arm`, one per arm of its target):
    /// the next `lend_union` of a value of that shape lands each arm where it
    /// says instead of pairing the arms by type.
    /// The value's own arms come with it: a storage of another shape (a
    /// narrowed place's) pairs by type.
    pub borrow_pairs: Option<(Vec<Ty>, Vec<Option<usize>>)>,
    /// [rs-path] Rendering a lending callback's call for its path alone.
    pub want_path: bool,
    /// [rs-path] The fn's path type parameters: (container, element) key,
    /// and the Rust type parameter standing for it.
    pub gen_paths: Vec<((String, String), String)>,
    /// The type parameters in scope.
    pub generics: HashSet<String>,
    /// The fn's own type parameters, without an enclosing handler's (whose
    /// are `Send + Sync + 'static` already).
    pub fn_generics: HashSet<String>,
    /// [runtime-kept-fn] The lambda being rendered is a runtime-kept
    /// `Box<dyn FnMut>`, not a shared `Fn`.
    pub boxed_fnmut: bool,
    /// [rs-generic-proj] The enclosing fn's type parameters a slot is
    /// written over (`ir::sig::slot_over`): its body's `T` may be a
    /// projection.
    pub own_proj: HashSet<String>,
    /// [proj-root-slot] The enclosing fn's slots written right over one of
    /// its type variables (`slots::Slotted::own_slots`).
    pub own_slots: Vec<String>,
    /// [rs-elem-mut] Elem locals: the anchor (or place) text, and the
    /// position variable when it is an element.
    pub elem: HashMap<String, (String, Option<String>)>,
    /// [rs-proj-generic] Those whose `proj` renders as the variable.
    pub plain_vars: HashSet<String>,
    /// [rs-proj-generic] The fn's type parameters a source parameter holds:
    /// their `proj`, nested too, is the definition's borrow (`&'a T`).
    pub held_vars: HashSet<String>,
    /// [rs-repoint] The statements (by address) that start a fresh Rust
    /// variable for a re-pointed view local.
    pub repoint: HashMap<usize, super::repoint::Split>,
    /// [rs-throw-controlflow] The fn's message type, when it throws.
    pub throws: Option<Ty>,
    /// The enclosing `try`s: label, outcome type, and the `caught` element literal.
    pub tries: Vec<(String, Ty, Option<String>)>,
    /// The impl whose member is being rendered (its key).
    pub current_impl: Option<String>,
    /// The callee's type parameters as instantiated, while its arguments
    /// render: what a fn-typed slot means at this call.
    pub call_subst: HashMap<String, Ty>,
    /// [effect-var] The current fn's effect variables: `eff[E]` renders as `E`.
    pub effect_vars: HashSet<String>,
    /// [rs-mixed] Rendering a façade member: a self-send always enqueues.
    pub in_facade: bool,
    /// Type variables rendered as these types (a generic trait's member
    /// implemented at an instantiation: its conventions are the
    /// declaration's, its types the instance's).
    pub render_subst: HashMap<String, Ty>,
    /// [rs-fn-lend] Parameter types a callback's result may borrow from,
    /// with the named lifetime they share in the signature.
    pub tie: Vec<(Ty, String)>,
    /// [rs-loop-temp] The owners of temporaries a block expression's value
    /// borrows, one frame per body being rendered (a fn's, a lambda's):
    /// declared at the frame's top, so each lives as long as any local of
    /// the body that may borrow from it.
    pub owners: Vec<Vec<String>>,
    /// [rs-loop-temp] Inside a block expression's value: a temporary a
    /// binding there borrows is an owner of the body, since the block's
    /// value may outlive the block.
    pub value_blocks: usize,
    /// Locals some `Assign` writes.
    pub assigned: HashSet<String>,
    /// [rs-narrow-mut] Of those, the ones written as a whole (`k = …`), and
    /// the ones written through a projection (`p.n = …`).
    pub reassigned: HashSet<String>,
    pub written_through: HashSet<String>,
    /// [struct-field-canbe-mut] The fn's locals its body writes into,
    /// through any path (`FnDecl::writes`, core's).
    pub writes: HashSet<String>,
    /// A branch expression being rendered as a borrow: its arms' tails are
    /// borrowed (`Some(true)`: mutably) rather than owned.
    pub borrow_tail: Option<bool>,
    /// Set when a tail rendered under `borrow_tail` is owned by its own
    /// block, so the borrow would dangle: the branch is rendered again owned.
    pub borrow_tail_failed: bool,
    /// Block-local bindings of a place that a mutable borrow of their
    /// branch reaches through: bound `&mut`.
    pub mut_alias: HashSet<String>,
    /// [rs-opt-borrow] Locals bound as a union of borrows where the IR holds
    /// the owned union: a union narrowed to several arms, and other names
    /// for one. A read of one in an owned position copies it there.
    pub lent_narrows: HashSet<String>,
    /// [rs-narrow-mut] Locals some narrowing of which (directly, or through a
    /// chain of narrowings) is lent `Mut` or written through.
    pub narrowed_mut: HashSet<String>,
    /// [rs-binder-path] Locals a place below which (`c.xs`) is lent `Mut`.
    pub lent_inside: HashSet<String>,
    /// Locals a lambda or a `replyto` captures.
    pub captured: HashSet<String>,
    /// [rs-mut-field] How often the body uses each local: reads it, writes
    /// into it, or names it by an alias or a narrowing; a use inside a loop
    /// or a lambda counts twice, since it may run again.
    pub read_counts: HashMap<String, usize>,
    /// [rs-fn-field] Fn-typed locals bound to a stored fn value (a call's result, a
    /// field read): they hold an `Arc<dyn Fn>`, which is called through
    /// rather than coerced to a `&mut dyn FnMut`.
    pub arc_fns: HashSet<String>,
}

pub(crate) fn strip_all_pub(t: &Ty) -> Ty {
    strip_all(t)
}

/// [rs-iter-place] A closure parameter's type with every borrow held as a
/// type argument (`Filtering<ListIter<'_, String>, &str, ()>`'s `&str`)
/// left to inference: written, each would be a lifetime of its own, which
/// an adaptor's `next` answering that borrow could not satisfy.
fn infer_nested_borrows(t: &Ty) -> Ty {
    match t {
        Ty::Named { .. } => t.map_args(|a| if is_proj(a) && !is_copy_ty(a) { Ty::Var("_".to_string()) } else { infer_nested_borrows(a) }),
        Ty::Qualified { quals, base } => Ty::Qualified { quals: quals.clone(), base: Box::new(infer_nested_borrows(base)) },
        Ty::Tuple(es) => Ty::Tuple(es.iter().map(infer_nested_borrows).collect()),
        inst @ Ty::Inst { .. } => inst.rebuild_set(infer_nested_borrows).unwrap_or_else(|| inst.clone()),
        opt if opt.is_bare_option() => salvo_core::ir::unions::map_optional(opt, infer_nested_borrows).unwrap_or_else(|| opt.clone()),
        Ty::Array(e) => Ty::Array(Box::new(infer_nested_borrows(e))),
        other @ (Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. }) => other.clone(),
        other => other.clone(),
    }
}

/// The first type variable of `scope` that `t` mentions.
fn generic_var_in(t: &Ty, scope: &HashSet<String>) -> Option<String> {
    match &*t.flat_view() {
        Ty::Var(v) | Ty::RootedVar { name: v, .. } => scope.contains(v).then(|| v.clone()),
        Ty::Inst { view, .. } => view.parts().iter().find_map(|a| generic_var_in(a, scope)),
        Ty::Named { args, .. } | Ty::Tuple(args) => args.iter().find_map(|a| generic_var_in(a, scope)),
        Ty::Qualified { base, .. } => generic_var_in(base, scope),
        Ty::Array(e) => generic_var_in(e, scope),
        Ty::Fn { params, ret, effects, .. } => params.iter().chain(effects).find_map(|a| generic_var_in(a, scope)).or_else(|| generic_var_in(ret, scope)),
        _ => None,
    }
}

/// Whether `t` names a type variable outside `scope` (an annotation would
/// not resolve).
pub(crate) fn foreign_var(t: &Ty, scope: &HashSet<String>) -> bool {
    match &*t.flat_view() {
        Ty::Var(v) | Ty::RootedVar { name: v, .. } => !scope.contains(v),
        Ty::Inst { view, .. } => view.parts().iter().any(|a| foreign_var(a, scope)),
        Ty::Named { args, .. } | Ty::Tuple(args) => args.iter().any(|a| foreign_var(a, scope)),
        Ty::Qualified { base, .. } => foreign_var(base, scope),
        Ty::Array(e) => foreign_var(e, scope),
        Ty::Fn { params, ret, effects, .. } => params.iter().chain(effects).any(|a| foreign_var(a, scope)) || foreign_var(ret, scope),
        Ty::Unknown | Ty::Any => true,
        Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) => false,
        _ => false,
    }
}

impl FnState {
    pub fn bind_param(&mut self, name: &str, p: &Param) -> Kind {
        let k = if is_copy_ty(&p.ty) || p.variadic {
            Kind::Owned
        } else if is_proj(&p.ty) {
            if is_mut_borrow(&p.ty) { Kind::RefMut } else { Kind::Ref }
        } else {
            match p.mode {
                PassMode::Moved => Kind::Owned,
                PassMode::Lent if matches!(p.ty.strip_quals(), Ty::Fn { .. }) => Kind::RefMut,
                PassMode::Lent => Kind::Ref,
                PassMode::LentMut => Kind::RefMut,
            }
        };
        self.kinds.insert(name.to_string(), k);
        self.tys.insert(name.to_string(), p.ty.clone());
        self.param_names.insert(name.to_string());
        // [rs-root-bundle] A struct made over the fn's parameters may cross
        // its signature where a type in it names roots.
        self.sig_roots |= !p.ty.roots_of().is_empty();
        k
    }
}

/// Whether every arm of a branch ends in a read of a place that outlives
/// the arm (not a local the arm owns), or does not end at all.
fn tails_lendable(e: &Expr) -> bool {
    let blocks: Vec<&Block> = match &e.kind {
        ExprKind::Branch { arms, otherwise, .. } => arms.iter().map(|(_, b)| b).chain(otherwise.iter()).collect(),
        ExprKind::Switch { arms, .. } => arms.iter().map(|a| &a.body).collect(),
        _ => return false,
    };
    blocks.into_iter().all(|b| match b.value.as_deref() {
        None => true,
        Some(v) if diverges(v) => true,
        Some(v) => match &v.kind {
            ExprKind::Read { place, .. } => !b.stmts.iter().any(|s| matches!(s, Stmt::Let { local, ty, .. } if *local == place.root && !is_proj(ty))),
            ExprKind::Branch { .. } | ExprKind::Switch { .. } => tails_lendable(v),
            _ => false,
        },
    })
}

/// A read's place as the program wrote it (`h.items`), for a diagnostic.
fn read_place_text(e: &Expr) -> Option<String> {
    let ExprKind::Read { place, .. } = &e.kind else { return None };
    let mut out = place.root.0.split('~').next().unwrap_or("").to_string();
    for s in &place.steps {
        match s {
            Step::Field(f) => out.push_str(&format!(".{f}")),
            Step::Tuple(i) => out.push_str(&format!(".{i}")),
            _ => return None,
        }
    }
    Some(out)
}

pub(crate) fn rs_local(l: &str) -> String {
    // [name-reserved] A name the compiler made is spelled by the shared rule.
    if salvo_backend::names::is_generated_local(l) {
        return salvo_backend::names::ir_local(l).into_owned();
    }
    rs_ident(l)
}

/// [op-safe-nav] If `value` is a plain field read of the narrowed receiver `nav`
/// (`Read(nav.field)`, possibly wrapped in `Present`), the field name; `None`
/// for a call link or any other shape.
fn safe_nav_field<'a>(value: &'a Expr, nav: &Local) -> Option<&'a str> {
    let read = match &value.kind {
        ExprKind::Present { value } => value,
        _ => value,
    };
    match &read.kind {
        ExprKind::Read { place, .. } if place.root == *nav && place.steps.len() == 1 => match &place.steps[0] {
            Step::Field(f) => Some(f.as_str()),
            _ => None,
        },
        _ => None,
    }
}

/// The roots every `Assign` in the body writes.
pub(crate) fn assigned_roots(b: Option<&Block>) -> HashSet<String> {
    let mut out = HashSet::new();
    if let Some(b) = b {
        walk_block(b, &mut |s| {
            if let Stmt::Assign { place, .. } = s {
                out.insert(place.root.0.clone());
            }
        }, &mut |_| {});
    }
    out
}

/// [rs-proj-partial] The locals a body holds as positions: each spared local
/// (`Decision::spared_locals`), and each local one of them is linked to
/// (by its binding's fate links) whose own binding is in the body, to a
/// fixpoint.
pub(crate) fn need_positions(b: &Block, spared: &std::collections::BTreeSet<String>, binds: &HashMap<u32, Vec<salvo_core::check::FlowLink>>) -> std::collections::BTreeSet<String> {
    let mut bound: HashMap<String, Vec<u32>> = HashMap::new();
    walk_block(b, &mut |s| match s {
        Stmt::Let { id, local, .. } | Stmt::ForEach { id, local, .. } => bound.entry(local.0.clone()).or_default().push(id.0),
        _ => {}
    }, &mut |_| {});
    let mut need = spared.clone();
    loop {
        let before = need.len();
        let roots: Vec<String> = need
            .iter()
            .flat_map(|l| bound.get(l).into_iter().flatten())
            .flat_map(|id| binds.get(id).into_iter().flatten())
            .map(|l| l.root.clone())
            .filter(|r| bound.contains_key(r))
            .collect();
        need.extend(roots);
        if need.len() == before {
            return need;
        }
    }
}

/// [rs-loop-temp] Whether a loop body assigns a whole local declared outside
/// it whose type holds a borrow.
pub(crate) fn assigns_outer_proj(body: &Block, tys: &HashMap<String, Ty>) -> bool {
    let mut inner: HashSet<String> = HashSet::new();
    let mut assigned: Vec<String> = Vec::new();
    walk_block(body, &mut |s| match s {
        Stmt::Let { local, .. } | Stmt::ForEach { local, .. } | Stmt::Narrow { local, .. } | Stmt::Alias { local, .. } => {
            inner.insert(local.0.clone());
        }
        Stmt::Assign { place, .. } if place.steps.is_empty() => assigned.push(place.root.0.clone()),
        _ => {}
    }, &mut |_| {});
    assigned.iter().any(|l| !inner.contains(l) && tys.get(l).is_some_and(|t| is_proj(t) || t.value_arms().iter().any(|a| is_proj(a))))
}

/// [fn-callback-as-is] The fn type `t` with its parameters `at` lent
/// mutably: where the value passed for it writes through them.
fn grant_mut(t: &Ty, at: &[usize]) -> Ty {
    let Ty::Fn { params, ret, contract, effects } = t.strip_quals() else { return t.clone() };
    if at.is_empty() {
        return t.clone();
    }
    let mut c = contract.clone().unwrap_or_default();
    while c.len() < params.len() {
        c.push(salvo_core::types::FnParamContract { name: None, kept: true, effect: salvo_core::types::QualEffect::KeepAll, mutable: false, lent: false });
    }
    for &k in at {
        if let Some(e) = c.get_mut(k) {
            e.mutable = true;
        }
    }
    Ty::Fn { params: params.clone(), ret: ret.clone(), contract: Some(c), effects: effects.clone() }
}

/// [rs-mut-field] Whether `e` makes a value of its own rather than reading
/// one a place holds: a call, a construction, a literal, a move out of a
/// place, or a branch each of whose tails is one.
fn fresh_value(e: &Expr) -> bool {
    let tail = |b: &Block| b.value.as_ref().is_none_or(|v| fresh_value(v));
    match &peel_wrappers(e).kind {
        ExprKind::Read { consume, .. } => *consume,
        ExprKind::Branch { arms, otherwise, .. } => arms.iter().all(|(_, b)| tail(b)) && otherwise.as_ref().is_none_or(tail),
        ExprKind::Switch { arms, .. } => arms.iter().all(|a| tail(&a.body)),
        _ => true,
    }
}

/// [rs-mut-field] The places `e` reads as its value: a read's, or each
/// tail's of a branch.
fn read_places(e: &Expr) -> Vec<&Place> {
    fn tail(b: &Block) -> Vec<&Place> {
        b.value.as_ref().map(|v| read_places(v)).unwrap_or_default()
    }
    match &peel_wrappers(e).kind {
        ExprKind::Read { place, .. } => vec![place],
        ExprKind::Branch { arms, otherwise, .. } => arms.iter().flat_map(|(_, b)| tail(b)).chain(otherwise.iter().flat_map(tail)).collect(),
        ExprKind::Switch { arms, .. } => arms.iter().flat_map(|a| tail(&a.body)).collect(),
        _ => Vec::new(),
    }
}

/// [rs-path] The places `e` reads as its value, through a `held(…)` of one.
fn held_read_places(e: &Expr) -> Vec<&Place> {
    match &peel_wrappers(e).kind {
        ExprKind::Held { value, .. } => held_read_places(value),
        _ => read_places(e),
    }
}

/// [rs-mut-field] The locals the places `e` reads as its value are rooted
/// in.
fn read_roots(e: &Expr) -> Vec<String> {
    read_places(e).into_iter().map(|p| p.root.0.clone()).collect()
}

/// [rs-mut-field] Whether two step paths off one root may reach the same
/// storage: one leads into the other (different fields are apart; an index
/// may be any element).
fn steps_overlap(a: &[Step], b: &[Step]) -> bool {
    a.iter().zip(b).all(|(x, y)| match (x, y) {
        (Step::Field(f), Step::Field(g)) => f == g,
        (Step::Tuple(i), Step::Tuple(j)) => i == j,
        _ => true,
    })
}

/// An expression under the representation changes the checker recorded on it.
pub(crate) fn peel_wrappers(e: &Expr) -> &Expr {
    match &e.kind {
        ExprKind::MakeUnion { value, .. } | ExprKind::Rewrap { value, .. } | ExprKind::DropMut { value } | ExprKind::IntoMut { value } | ExprKind::UnwrapArm { value, .. } | ExprKind::WrapArm { value, .. } | ExprKind::Present { value } | ExprKind::BorrowAs { value, .. } | ExprKind::Widen { value } => peel_wrappers(value),
        _ => e,
    }
}

/// [`peel_wrappers`], for rewriting what it answers.
fn peel_wrappers_mut(e: &mut Expr) -> &mut Expr {
    match e.kind {
        ExprKind::MakeUnion { .. } | ExprKind::Rewrap { .. } | ExprKind::DropMut { .. } | ExprKind::IntoMut { .. } | ExprKind::UnwrapArm { .. } | ExprKind::WrapArm { .. } | ExprKind::Present { .. } | ExprKind::BorrowAs { .. } | ExprKind::Widen { .. } => match &mut e.kind {
            ExprKind::MakeUnion { value, .. } | ExprKind::Rewrap { value, .. } | ExprKind::DropMut { value } | ExprKind::IntoMut { value } | ExprKind::UnwrapArm { value, .. } | ExprKind::WrapArm { value, .. } | ExprKind::Present { value } | ExprKind::BorrowAs { value, .. } | ExprKind::Widen { value } => peel_wrappers_mut(value),
            _ => unreachable!(),
        },
        _ => e,
    }
}

/// [rs-iter-place] Whether `body` writes through the local `name`: a field
/// of it assigned, or it handed to a position that writes through it.
fn writes_param(body: &Block, name: &str, decls: &HashMap<salvo_core::ir::DeclId, &salvo_core::ir::Decl>, tys: &HashMap<String, Ty>) -> bool {
    let mut assigned = false;
    walk_block(body, &mut |s| {
        if let Stmt::Assign { place, .. } = s {
            if place.root.0 == name && !place.steps.is_empty() {
                assigned = true;
            }
        }
    }, &mut |_| {});
    assigned || hands_to_writer(body, name, decls, tys)
}

/// [rs-canbe-proj] Whether `body` hands the local `name` to a position that
/// writes through it: a parameter lent mutably, or a `Mut` parameter of a fn
/// value (`f: (x: Mut T)`), whose types `tys` holds.
fn hands_to_writer(body: &Block, name: &str, decls: &HashMap<salvo_core::ir::DeclId, &salvo_core::ir::Decl>, tys: &HashMap<String, Ty>) -> bool {
    let writes = std::cell::Cell::new(false);
    walk_block(body, &mut |_| {}, &mut |e| {
        if written_args(e, decls, tys).iter().any(|a| matches!(&a.kind, ExprKind::Read { place, .. } if place.root.0 == name && place.steps.is_empty())) {
            writes.set(true);
        }
    });
    writes.get()
}

/// The arguments of the call `e` (if it is one) at parameters that write:
/// a fn's lent mutably, a fn value's `Mut` one.
fn written_args<'e>(e: &'e Expr, decls: &HashMap<salvo_core::ir::DeclId, &salvo_core::ir::Decl>, tys: &HashMap<String, Ty>) -> Vec<&'e Expr> {
    let ExprKind::Call { target, args, .. } = &e.kind else { return Vec::new() };
    let written = |i: usize| match target {
        FnRef::Decl(id) => matches!(decls.get(id), Some(salvo_core::ir::Decl::Fn(f)) if f.params.get(i).is_some_and(|p| p.mode == PassMode::LentMut)),
        FnRef::Local(l) => matches!(tys.get(&l.0).map(|t| t.strip_quals()), Some(Ty::Fn { params, .. }) if params.get(i).is_some_and(is_mut)),
    };
    args.iter().enumerate().filter(|(i, _)| written(*i)).map(|(_, a)| a).collect()
}

/// [rs-mut-field] Whether `s` writes into the place `root.steps`: assigns
/// at or below it, or hands it, a place below it or one it is below, to a
/// parameter that writes.
fn stmt_writes(s: &Stmt, root: &str, steps: &[Step], decls: &HashMap<salvo_core::ir::DeclId, &salvo_core::ir::Decl>, tys: &HashMap<String, Ty>) -> bool {
    let hit = std::cell::Cell::new(false);
    walk_stmt(s, &mut |s| note_assign(s, root, steps, &hit), &mut |e| note_handed(e, root, steps, decls, tys, &hit));
    hit.get()
}

/// [rs-mut-field] `stmt_writes`, of an expression.
fn expr_writes(e: &Expr, root: &str, steps: &[Step], decls: &HashMap<salvo_core::ir::DeclId, &salvo_core::ir::Decl>, tys: &HashMap<String, Ty>) -> bool {
    let hit = std::cell::Cell::new(false);
    walk_expr(e, &mut |s| note_assign(s, root, steps, &hit), &mut |e| note_handed(e, root, steps, decls, tys, &hit));
    hit.get()
}

fn note_assign(s: &Stmt, root: &str, steps: &[Step], hit: &std::cell::Cell<bool>) {
    if matches!(s, Stmt::Assign { place, .. } if !place.steps.is_empty() && place.root.0 == root && steps_overlap(&place.steps, steps)) {
        hit.set(true);
    }
}

fn note_handed(e: &Expr, root: &str, steps: &[Step], decls: &HashMap<salvo_core::ir::DeclId, &salvo_core::ir::Decl>, tys: &HashMap<String, Ty>, hit: &std::cell::Cell<bool>) {
    if written_args(e, decls, tys).iter().any(|a| matches!(&peel_wrappers(a).kind, ExprKind::Read { place, .. } if place.root.0 == root && steps_overlap(&place.steps, steps))) {
        hit.set(true);
    }
}

/// Every local `b` names: read, captured, called, narrowed or aliased from,
/// or assigned.
pub(crate) fn named_locals(b: &Block) -> HashSet<String> {
    let mut out: HashSet<String> = b.stmts.iter().flat_map(stmt_names).collect();
    if let Some(v) = &b.value {
        out.extend(names_in(|mut fs, mut fe| walk_expr(v, &mut fs, &mut fe)));
    }
    out
}

/// Every local `s` names (`named_locals`, for one statement).
fn stmt_names(s: &Stmt) -> HashSet<String> {
    names_in(|mut fs, mut fe| walk_stmt(s, &mut fs, &mut fe))
}

fn names_in<'b>(walk: impl FnOnce(&mut dyn FnMut(&'b Stmt), &mut dyn FnMut(&'b Expr))) -> HashSet<String> {
    let mut out = HashSet::new();
    let mut fs_names: Vec<String> = Vec::new();
    walk(&mut |s| match s {
        Stmt::Narrow { from, .. } | Stmt::Alias { place: from, .. } => fs_names.push(from.root.0.clone()),
        Stmt::Assign { place, .. } => fs_names.push(place.root.0.clone()),
        _ => {}
    }, &mut |e| match &e.kind {
        ExprKind::Read { place, .. } => {
            out.insert(place.root.0.clone());
        }
        ExprKind::FnValue(FnRef::Local(l)) | ExprKind::Call { target: FnRef::Local(l), .. } => {
            out.insert(l.0.clone());
        }
        ExprKind::Lambda { captures, .. } => out.extend(captures.iter().map(|c| c.local.0.clone())),
        // [error-trace-cause] The locals a throw reads the traces of are named, though no trace is emitted yet.
        ExprKind::Throw { .. } | ExprKind::CarryTrace { .. } => out.extend(e.kind.trace_sources().into_iter().map(|s| s.root().0.clone())),
        _ => {}
    });
    out.extend(fs_names);
    out
}

pub(crate) fn walk_block<'b>(b: &'b Block, fs: &mut impl FnMut(&'b Stmt), fe: &mut impl FnMut(&'b Expr)) {
    for s in &b.stmts {
        walk_stmt(s, fs, fe);
    }
    if let Some(v) = &b.value {
        walk_expr(v, fs, fe);
    }
}

pub(crate) fn walk_stmt<'b>(s: &'b Stmt, fs: &mut impl FnMut(&'b Stmt), fe: &mut impl FnMut(&'b Expr)) {
    fs(s);
    match s {
        Stmt::Loop { body, .. } => walk_block(body, fs, fe),
        Stmt::ForEach { iterable, body, .. } => {
            walk_expr(iterable, fs, fe);
            walk_block(body, fs, fe);
        }
        Stmt::Let { value, .. } => walk_expr(value, fs, fe),
        Stmt::Narrow { from, .. } | Stmt::Alias { place: from, .. } => walk_place(from, fs, fe),
        Stmt::Assign { place, value } => {
            walk_place(place, fs, fe);
            walk_expr(value, fs, fe);
        }
        Stmt::Expr(e) | Stmt::Return(Some(e), _) => walk_expr(e, fs, fe),
        _ => {}
    }
}

fn walk_place<'b>(p: &'b Place, fs: &mut impl FnMut(&'b Stmt), fe: &mut impl FnMut(&'b Expr)) {
    for s in &p.steps {
        if let Step::Index(e) = s {
            walk_expr(e, fs, fe);
        }
    }
}

pub(crate) fn walk_expr<'b>(e: &'b Expr, fs: &mut impl FnMut(&'b Stmt), fe: &mut impl FnMut(&'b Expr)) {
    fe(e);
    let mut sub = |x: &'b Expr| walk_expr(x, fs, fe);
    match &e.kind {
        ExprKind::Read { place, .. } => {
            for s in &place.steps {
                if let Step::Index(i) = s {
                    sub(i);
                }
            }
        }
        ExprKind::Call { args, .. } | ExprKind::Op { args, .. } | ExprKind::Tuple(args) | ExprKind::List(args) | ExprKind::Array(args) | ExprKind::Concat(args) | ExprKind::SelfSend { args, .. } | ExprKind::OwnCall { args, .. } => {
            args.iter().for_each(&mut sub)
        }
        ExprKind::MemberCall { instance, args, .. } => {
            sub(instance);
            args.iter().for_each(&mut sub);
        }
        ExprKind::HandlerCall { instance, args, .. } => {
            sub(instance);
            args.iter().for_each(&mut sub);
        }
        ExprKind::Construct { fields } => fields.iter().for_each(|(_, v)| sub(v)),
        ExprKind::MakeUnion { value, .. } | ExprKind::Rewrap { value, .. } | ExprKind::DropMut { value } | ExprKind::IntoMut { value } | ExprKind::UnwrapArm { value, .. } | ExprKind::WrapArm { value, .. } | ExprKind::Held { value, .. } | ExprKind::Present { value } | ExprKind::CarryTrace { value, .. } | ExprKind::Returned { value, .. } | ExprKind::BorrowAs { value, .. } | ExprKind::Widen { value } | ExprKind::Spread { value } => sub(value),
        ExprKind::Handle { instance } => sub(instance),
        ExprKind::AddrInstance { addr } => sub(addr),
        // [error-trace-cause] The sources are places of locals, read through the `Throw` node `fe`
        // is called with: they hold no expression to walk.
        ExprKind::Throw { message, .. } => sub(message),
        ExprKind::Send { addr, args, .. } => {
            sub(addr);
            args.iter().for_each(&mut sub);
        }
        ExprKind::Assert { cond, message, .. } => {
            sub(cond);
            if let Some(m) = message {
                sub(m);
            }
        }
        ExprKind::Unreachable { message: Some(m), .. } => sub(m),
        ExprKind::Test { subject, .. } => sub(subject),
        ExprKind::Branch { arms, otherwise, .. } => {
            for (c, b) in arms {
                walk_expr(c, fs, fe);
                walk_block(b, fs, fe);
            }
            if let Some(o) = otherwise {
                walk_block(o, fs, fe);
            }
        }
        ExprKind::Switch { subject, arms, .. } => {
            walk_expr(subject, fs, fe);
            for a in arms {
                walk_block(&a.body, fs, fe);
            }
        }
        ExprKind::Lambda { body, .. } | ExprKind::Try { body, .. } | ExprKind::WaitFor { body, .. } => walk_block(body, fs, fe),
        ExprKind::Spawn { handler, deps, pool, join, .. } => {
            sub(handler);
            deps.iter().for_each(&mut sub);
            if let Some(p) = pool {
                walk_expr(p, fs, fe);
            }
            if let Some(j) = join {
                walk_expr(j, fs, fe);
            }
        }
        ExprKind::ReplyTo { captures, pool, .. } => {
            captures.iter().for_each(&mut sub);
            if let Some(p) = pool {
                walk_expr(p, fs, fe);
            }
        }
        _ => {}
    }
}

/// Whether an expression never yields (a block ending in a jump).
/// [rs-never-call] A call whose Salvo type is `Never`: a `-> Never` fn, an
/// effect member such as `Process.exit`. Rust sees most of them as `-> ()`
/// (the program's own fns and effect traits keep `()`), so in value position
/// the call needs an `unreachable!()` after it to have a value's type.
pub(crate) fn never_call(e: &Expr) -> bool {
    matches!(e.ty, Ty::Never) && matches!(e.kind, ExprKind::Call { .. } | ExprKind::MemberCall { .. } | ExprKind::HandlerCall { .. })
}

/// [rs-loop-temp] `e` (a block-valued `Branch` or `Switch`) with `wrap`
/// applied to the value of every arm that has one and does not diverge,
/// typed `ty`; `None` when an arm has no value to wrap.
fn copy_into_tails(e: &Expr, wrap: &dyn Fn(Expr) -> Expr, ty: &Ty) -> Option<Expr> {
    let block = |b: &Block| -> Option<Block> {
        let v = b.value.as_deref()?;
        let value = if diverges(v) || matches!(v.ty, Ty::Never) {
            v.clone()
        } else {
            match copy_into_tails(v, wrap, ty) {
                Some(inner) => inner,
                None => wrap(v.clone()),
            }
        };
        Some(Block { stmts: b.stmts.clone(), value: Some(Box::new(value)), span: b.span })
    };
    let kind = match &e.kind {
        ExprKind::Branch { id, arms, otherwise } => {
            let arms = arms.iter().map(|(c, b)| block(b).map(|b| (c.clone(), b))).collect::<Option<Vec<_>>>()?;
            let otherwise = match otherwise {
                Some(b) => Some(block(b)?),
                None => None,
            };
            ExprKind::Branch { id: *id, arms, otherwise }
        }
        ExprKind::Switch { id, subject, arms } => {
            let arms = arms
                .iter()
                .map(|a| block(&a.body).map(|body| salvo_core::ir::SwitchArm { test: a.test.clone(), body }))
                .collect::<Option<Vec<_>>>()?;
            ExprKind::Switch { id: *id, subject: subject.clone(), arms }
        }
        _ => return None,
    };
    Some(Expr { ty: ty.clone(), span: e.span, kind })
}

/// Whether a block ends in an escape: its value diverges, or it has none
/// and its last statement is a `return`, `break`, `continue` or a
/// diverging expression.
pub(crate) fn block_diverges(b: &Block) -> bool {
    b.value.as_ref().map(|v| diverges(v)).unwrap_or_else(|| matches!(b.stmts.last(), Some(Stmt::Return(..) | Stmt::Break | Stmt::Continue)) || matches!(b.stmts.last(), Some(Stmt::Expr(x)) if diverges(x)))
}

pub(crate) fn diverges(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Throw { .. } | ExprKind::Unreachable { .. } => true,
        // [rs-never-call] A call answering `Never`, which `value` spells as a
        // block Rust can see diverge.
        _ if never_call(e) => true,
        // Every arm of a choice ends in an escape (a `when` whose arms all
        // `return`).
        ExprKind::Switch { arms, .. } => {
            !arms.is_empty() && arms.iter().all(|a| block_diverges(&a.body))
        }
        ExprKind::Branch { arms, otherwise, .. } => {
            arms.iter().all(|(_, b)| block_diverges(b)) && otherwise.as_ref().map_or(arms.len() == 1 && matches!(arms[0].0.kind, ExprKind::Bool(true)), block_diverges)
        }
        _ => false,
    }
}

fn read_root(e: &Expr) -> Option<String> {
    match &e.kind {
        ExprKind::Read { place, .. } => Some(place.root.0.clone()),
        ExprKind::DropMut { value } => read_root(value),
        _ => None,
    }
}

/// [rs-generic-proj] Whether evaluating `e` has no effect: a literal, a
/// lambda, a fn value, or a place whose index steps are locals or literals
/// (an index computed by a call is evaluated with the other arguments).
fn effect_free(e: &Expr) -> bool {
    match &peel_wrappers(e).kind {
        ExprKind::Int(_) | ExprKind::Long(_) | ExprKind::Float(_) | ExprKind::Double(_) | ExprKind::Bool(_) | ExprKind::Char(_) | ExprKind::Str(_) | ExprKind::Unit | ExprKind::MakeNone | ExprKind::Lambda { .. } | ExprKind::FnValue(_) => true,
        ExprKind::Read { place, .. } => place.steps.iter().all(|s| match s {
            Step::Index(x) => matches!(peel_wrappers(x).kind, ExprKind::Int(_) | ExprKind::Long(_)) || bare(x).is_some(),
            Step::Field(_) | Step::Tuple(_) => true,
        }),
        _ => false,
    }
}

pub(crate) fn bare(e: &Expr) -> Option<&Local> {
    match &e.kind {
        ExprKind::Read { place, .. } if place.steps.is_empty() => Some(&place.root),
        ExprKind::DropMut { value } => bare(value),
        _ => None,
    }
}

/// [rs-opt-borrow] Whether a union of borrows holds a mutable one.
fn is_mut_borrow_union(t: &Ty) -> bool {
    t.value_arms().into_iter().any(is_mut_borrow)
}

/// Two types alike once their qualifiers go (a narrowing's arm by type).
pub(crate) fn alike(a: &Ty, b: &Ty) -> bool {
    strip_all(a) == strip_all(b)
}

fn strip_all(t: &Ty) -> Ty {
    match t {
        Ty::Qualified { base, .. } => strip_all(base),
        Ty::Named { .. } => t.map_named(strip_all),
        inst @ Ty::Inst { .. } => inst.rebuild_set(strip_all).unwrap_or_else(|| inst.clone()),
        opt if opt.is_bare_option() => salvo_core::ir::unions::map_optional(opt, strip_all).unwrap_or_else(|| opt.clone()),
        Ty::Tuple(a) => Ty::Tuple(a.iter().map(strip_all).collect()),
        Ty::Array(e) => Ty::Array(Box::new(strip_all(e))),
        other @ (Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. }) => other.clone(),
        other => other.clone(),
    }
}

/// The arm of `from` a narrowed type `to` is: exact first, then alike.
fn arm_of(from: &Ty, to: &Ty) -> Option<usize> {
    let arms: Vec<&Ty> = from.strip_quals().value_arms();
    if let Some(i) = arms.iter().position(|a| salvo_core::types::same_repr(a, to)) {
        return Some(i);
    }
    let same: Vec<usize> = arms.iter().enumerate().filter(|(_, a)| alike(a, to)).map(|(i, _)| i).collect();
    (same.len() == 1).then(|| same[0])
}

impl<'a, 'p> ModuleEmitter<'a, 'p> {
    fn pad(indent: usize) -> String {
        "    ".repeat(indent)
    }

    /// [proj-type] [proj-mixed] A value kept by a read-only projection slot
    /// (`ty`, a borrow here): a string literal is a `&'static str`, and a
    /// named value lent to the slot is borrowed where it is (the name is a
    /// root of the slot, so it outlives the slot) [rs-proj-named].
    fn held(&mut self, value: &Expr, ty: &Ty, indent: usize) -> String {
        // [rs-proj-mixed] An owned value entering a projection owned on some
        // path is the `Cow`'s owned case.
        if mixed_proj(ty) && !is_proj(&value.ty) {
            let v = self.cow_owned(value, indent);
            return format!("std::borrow::Cow::Owned({v})");
        }
        let str_slot = matches!(ty.strip_top_proj().strip_quals(), Ty::Named { name, .. } if name == "Str");
        if let (ExprKind::Str(s), true) = (&value.kind, str_slot) {
            return format!("{s:?}");
        }
        // A named mixed value lent to a slot of its projection arm: each arm
        // lent as that projection.
        let vt = salvo_core::types::spread_union_quals(&value.ty);
        let slot_arms = salvo_core::types::spread_union_quals(ty);
        if vt.value_arms().len() >= 2 && !vt.has_none_arm() && slot_arms.value_arms().len() == 1 && !slot_arms.has_none_arm() {
            let n = vt.value_arms().len();
            let code = self.borrow(value, indent);
            let arms: Vec<String> = vt
                .value_arms()
                .into_iter()
                .cloned()
                .collect::<Vec<Ty>>()
                .iter()
                .enumerate()
                .map(|(i, a)| {
                    let x = if is_proj(a) { "*__a_".to_string() } else if super::is_str(a) { "__a_.as_str()".to_string() } else { "__a_".to_string() };
                    format!("{} => {x}", self.arm_pat_skip(&value.ty, n, i, "__a_"))
                })
                .collect();
            return format!("(match {code} {{ {} }})", arms.join(", "));
        }
        // A named string is lent as a `&str`, the element type of a list of
        // string projections whatever else is stored in it.
        if str_slot && matches!(value.kind, ExprKind::Read { .. }) && super::is_str(&value.ty) && !is_proj(&value.ty) {
            let b = self.borrow(value, indent);
            return format!("&({b})[..]");
        }
        self.value_into(value, ty, indent)
    }

    /// [rs-proj-partial] A pick over a list locator whose projection arm is a
    /// mixed union's (`get(xs, i) ?: label(n)`), held as positions: the arm
    /// holds the element's index in its root, `crate::seq::At::Ix`, and the
    /// owned arm the value. The pick's text, the projection arm and the
    /// root's text.
    fn partial_pick(&mut self, value: &Expr, ty: &Ty, indent: usize) -> Option<(String, usize, String)> {
        let ExprKind::Branch { arms, otherwise: None, .. } = &value.kind else { return None };
        let [(cond, block)] = arms.as_slice() else { return None };
        if !matches!(cond.kind, ExprKind::Bool(true)) {
            return None;
        }
        let [Stmt::Let { local: pick, value: call, .. }] = block.stmts.as_slice() else { return None };
        let ExprKind::Switch { subject, arms: sarms, .. } = &block.value.as_ref()?.kind else { return None };
        if bare(subject).map(|l| &l.0) != Some(&pick.0) {
            return None;
        }
        let [hit, miss] = sarms.as_slice() else { return None };
        let ExprKind::MakeUnion { arm: k, value: hv, .. } = &hit.body.value.as_ref()?.kind else { return None };
        let [Stmt::Narrow { local: nar, .. }] = hit.body.stmts.as_slice() else { return None };
        if bare(hv).map(|l| &l.0) != Some(&nar.0) {
            return None;
        }
        let vt = salvo_core::types::spread_union_quals(ty);
        let arms_t: Vec<Ty> = vt.value_arms().into_iter().cloned().collect();
        if vt.has_none_arm() || arms_t.len() < 2 || !arms_t.get(*k).is_some_and(|a| is_proj(a) && !is_mut_borrow(a)) {
            return None;
        }
        let ExprKind::MakeUnion { arm: j, .. } = &miss.body.value.as_ref()?.kind else { return None };
        if arms_t.get(*j).is_some_and(is_proj) {
            return None;
        }
        let m = self.index_locator(call, indent)?;
        if m.pt.enum_name.is_some() || m.pt.generic.is_some() || m.pt.shapes.len() != 1 || m.pt.shapes[0].len() != 1 || !matches!(m.pt.shapes[0][0], super::paths::PStep::Index) || !m.opt {
            return None;
        }
        let root = self.render_path(&m.prefix.root, &m.prefix.steps, false);
        let n = arms_t.len();
        self.s.needs_seq = true;
        let miss_code = self.block(&miss.body, Some(ty), indent);
        let x = self.fresh("l");
        let pre: String = m.pre.iter().map(|l| format!("{l} ")).collect();
        let arm = self.arm_built_from(ty, n, *k, &format!("crate::seq::At::Ix({x})"), false);
        let code = format!("{{ {pre}match {} {{ Some({x}) => {arm}, None => {miss_code} }} }}", m.code);
        Some((code, *k, root))
    }

    /// [rs-proj-partial] The Rust type of a projection arm held as a
    /// position: `crate::seq::At<str>` for a string, `At<X>` otherwise.
    pub(crate) fn at_ty(&mut self, arm: &Ty) -> String {
        let base = arm.strip_top_proj();
        let b = if super::is_str(&base) { "str".to_string() } else { self.ty(base.strip_quals()) };
        format!("crate::seq::At<{b}>")
    }

    /// [copy-scalar-free] [rs-proj-generic] A Copy scalar picked out of a list
    /// (`get(xs, 0) ?: unreachable!()`), as a borrow of the element: what a
    /// generic `T in _` field (a `&T`) at a scalar holds.
    fn pick_borrow(&mut self, e: &Expr, indent: usize) -> Option<String> {
        let ExprKind::Branch { arms, otherwise: None, .. } = &e.kind else { return None };
        let [(cond, block)] = arms.as_slice() else { return None };
        if !matches!(cond.kind, ExprKind::Bool(true)) {
            return None;
        }
        let [Stmt::Let { local: pick, value: call, .. }] = block.stmts.as_slice() else { return None };
        let ExprKind::Switch { subject, arms: sarms, .. } = &block.value.as_ref()?.kind else { return None };
        if bare(subject).map(|l| &l.0) != Some(&pick.0) {
            return None;
        }
        let [hit, miss] = sarms.as_slice() else { return None };
        let [Stmt::Narrow { local: nar, .. }] = hit.body.stmts.as_slice() else { return None };
        if bare(hit.body.value.as_ref()?).map(|l| &l.0) != Some(&nar.0) || !miss.body.stmts.is_empty() {
            return None;
        }
        let dflt = miss.body.value.as_ref()?;
        let miss_code = match &dflt.kind {
            ExprKind::Int(_) | ExprKind::Bool(_) | ExprKind::Float(_) | ExprKind::Char(_) => format!("&{}", self.value(dflt, indent)),
            _ if diverges(dflt) => self.value(dflt, indent),
            _ => return None,
        };
        let m = self.index_locator(call, indent)?;
        if m.pt.enum_name.is_some() || m.pt.generic.is_some() || m.pt.shapes.len() != 1 || m.pt.shapes[0].len() != 1 || !matches!(m.pt.shapes[0][0], super::paths::PStep::Index) || !m.opt {
            return None;
        }
        let root = self.render_path(&m.prefix.root, &m.prefix.steps, false);
        let x = self.fresh("l");
        let pre: String = m.pre.iter().map(|l| format!("{l} ")).collect();
        Some(format!("{{ {pre}match {} {{ Some({x}) => &{root}[{x}], None => {miss_code} }} }}", m.code))
    }

    /// [rs-proj-partial] A read-only projection held as a position: a pick
    /// over a list locator (`get(xs, i) ?: unreachable!()`, a literal
    /// default a constant), or a string literal. Its `At` and its root (none
    /// for a constant).
    fn proj_position(&mut self, e: &Expr, indent: usize) -> Option<(String, Option<String>)> {
        let mut e = e;
        while let ExprKind::Held { value, .. } = &e.kind {
            e = value;
        }
        if let ExprKind::Str(s) = &e.kind {
            self.s.needs_seq = true;
            return Some((format!("crate::seq::At::Const({s:?})"), None));
        }
        let ExprKind::Branch { arms, otherwise: None, .. } = &e.kind else { return None };
        let [(cond, block)] = arms.as_slice() else { return None };
        if !matches!(cond.kind, ExprKind::Bool(true)) {
            return None;
        }
        let [Stmt::Let { local: pick, value: call, .. }] = block.stmts.as_slice() else { return None };
        let ExprKind::Switch { subject, arms: sarms, .. } = &block.value.as_ref()?.kind else { return None };
        if bare(subject).map(|l| &l.0) != Some(&pick.0) {
            return None;
        }
        let [hit, miss] = sarms.as_slice() else { return None };
        let [Stmt::Narrow { local: nar, .. }] = hit.body.stmts.as_slice() else { return None };
        if bare(hit.body.value.as_ref()?).map(|l| &l.0) != Some(&nar.0) || !miss.body.stmts.is_empty() {
            return None;
        }
        let mut dflt: &Expr = miss.body.value.as_ref()?;
        while let ExprKind::Held { value, .. } = &dflt.kind {
            dflt = value;
        }
        let miss_code = match &dflt.kind {
            ExprKind::Str(s) => format!("crate::seq::At::Const({s:?})"),
            _ if diverges(dflt) => self.value(dflt, indent),
            _ => return None,
        };
        let m = self.index_locator(call, indent)?;
        if m.pt.enum_name.is_some() || m.pt.generic.is_some() || m.pt.shapes.len() != 1 || m.pt.shapes[0].len() != 1 || !matches!(m.pt.shapes[0][0], super::paths::PStep::Index) || !m.opt {
            return None;
        }
        let root = self.render_path(&m.prefix.root, &m.prefix.steps, false);
        self.s.needs_seq = true;
        let x = self.fresh("l");
        let pre: String = m.pre.iter().map(|l| format!("{l} ")).collect();
        Some((format!("{{ {pre}match {} {{ Some({x}) => crate::seq::At::Ix({x}), None => {miss_code} }} }}", m.code), Some(root)))
    }

    /// [rs-proj-partial] The root a value's link holds at `at` (a position
    /// of the value), as Rust text: a local of the body or a parameter.
    fn link_root(&mut self, links: &[salvo_core::check::FlowLink], at: &[salvo_core::place::Step], indent: usize) -> Option<String> {
        let l = links.iter().find(|l| !l.apart && l.at.as_deref() == Some(at))?;
        let root = l.root.clone();
        let t = self.f.tys.get(&root).cloned()?;
        if !matches!(t.strip_quals(), Ty::Named { name, .. } if name == "List") {
            return None;
        }
        Some(self.place_text(&Place { root: Local(root), steps: Vec::new() }, indent).0)
    }

    /// [rs-proj-partial] A borrow `x` of an element of the list `root`, as
    /// the element's position.
    fn position_code(&mut self, root: &str, elem: &Ty, x: &str) -> String {
        self.s.needs_seq = true;
        let at = self.at_ty(elem).replacen("At<", "At::<", 1);
        if super::is_str(&elem.strip_top_proj()) {
            format!("{at}::Ix(crate::seq::index_of::<str, _>(&{root}, {x}))")
        } else {
            format!("{at}::Ix(crate::seq::index_in(&{root}, {x}))")
        }
    }

    /// [rs-proj-partial] A call answering a tuple of projections, a struct
    /// whose fields project several roots, or a list of such tuples, bound
    /// to a local held as positions: the borrows it answers become positions
    /// in the roots the binding's links name (by address, or identity for a
    /// string), each re-resolved at a read; the call's borrows end with the
    /// statement. The code, the positions and the local's Rust type.
    fn partial_call(&mut self, value: &Expr, ty: &Ty, links: &[salvo_core::check::FlowLink], indent: usize) -> Option<(String, Partial, String)> {
        use salvo_core::place::Step as PS;
        let call = peel_wrappers(value);
        if !matches!(call.kind, ExprKind::Call { .. }) {
            return None;
        }
        let read_only = |t: &Ty| is_proj(t) && !is_mut_borrow(t) && !t.has_none_arm() && t.value_arms().len() == 1;
        match ty.strip_quals() {
            Ty::Tuple(ts) if ts.iter().any(read_only) => {
                let mut part = Partial::default();
                let mut codes = Vec::new();
                let mut tys = Vec::new();
                for (i, t) in ts.iter().enumerate() {
                    if read_only(t) {
                        let root = self.link_root(links, &[PS::Index(i)], indent)?;
                        codes.push(self.position_code(&root, t, &format!("__r_.{i}")));
                        tys.push(self.at_ty(t));
                        part.elems.insert(i, Some(root));
                    } else if is_proj(t) || self.s.holds_proj(t) {
                        return None;
                    } else {
                        codes.push(format!("__r_.{i}"));
                        tys.push(self.ty(t));
                    }
                }
                let code = self.value(call, indent);
                Some((format!("{{ let __r_ = {code}; ({},) }}", codes.join(", ")), part, format!("({},)", tys.join(", "))))
            }
            Ty::Named { name, args, .. } if name == "List" && args.len() == 1 && matches!(args[0].strip_quals(), Ty::Tuple(ts) if ts.iter().any(read_only)) => {
                let Ty::Tuple(ts) = args[0].strip_quals().clone() else { return None };
                let mut roots = HashMap::new();
                let mut codes = Vec::new();
                let mut tys = Vec::new();
                for (i, t) in ts.iter().enumerate() {
                    if read_only(t) {
                        let root = self.link_root(links, &[PS::Element, PS::Index(i)], indent)?;
                        codes.push(self.position_code(&root, t, &format!("__r_.{i}")));
                        tys.push(self.at_ty(t));
                        roots.insert(i, Some(root));
                    } else if is_proj(t) || self.s.holds_proj(t) {
                        return None;
                    } else {
                        codes.push(format!("__r_.{i}"));
                        tys.push(self.ty(t));
                    }
                }
                let code = self.value(call, indent);
                let part = Partial { list: Some(roots), ..Partial::default() };
                Some((format!("({code}).into_iter().map(|__r_| ({},)).collect::<Vec<_>>()", codes.join(", ")), part, format!("Vec<({},)>", tys.join(", "))))
            }
            Ty::Named { name, .. } => {
                let decl = self.s.struct_decl(name)?;
                let fields: Vec<(String, Ty)> = decl.fields.iter().map(|f| (f.name.clone(), f.ty.clone())).collect();
                let targs: HashMap<String, Ty> = match ty.strip_quals() {
                    Ty::Named { args, .. } => decl.type_params.iter().map(|t| t.name.clone()).zip(args.iter().cloned()).collect(),
                    Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => HashMap::new(),
                    _ => HashMap::new(),
                };
                let mut part = Partial::default();
                let mut codes = Vec::new();
                let mut tys = Vec::new();
                for (f, ft) in &fields {
                    let ft = super::decls::subst_ty(ft, &targs);
                    if !read_only(&ft) {
                        return None;
                    }
                    let root = self.link_root(links, &[PS::Field(f.clone())], indent)?;
                    let k = codes.len();
                    codes.push(self.position_code(&root, &ft, &format!("__r_.{}", rs_ident(f))));
                    tys.push(self.at_ty(&ft));
                    part.fields.insert(f.clone(), (k, Some(root)));
                }
                if part.fields.len() < 2 {
                    return None;
                }
                let code = self.value(call, indent);
                Some((format!("{{ let __r_ = {code}; ({},) }}", codes.join(", ")), part, format!("({},)", tys.join(", "))))
            }
            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => None,
            _ => None,
        }
    }

    /// [rs-proj-partial] A `for` over a list held as positions, or over a
    /// call answering a list of tuples of projections (converted first):
    /// each element is a tuple of positions in the list's roots.
    fn partial_for(&mut self, local: &Local, ty: &Ty, iterable: &Expr, body: &Block, indent: usize) -> Option<String> {
        use salvo_core::place::Step as PS;
        let pad = Self::pad(indent);
        let n = rs_local(&local.0);
        let (subject, roots) = if let Some(l) = bare(peel_wrappers(iterable)).filter(|l| self.f.partials.get(&l.0).is_some_and(|p| p.list.is_some())) {
            let roots = self.f.partials.get(&l.0)?.list.clone()?;
            (format!("{}.iter().copied()", rs_local(&l.0)), roots)
        } else {
            // The element's links, at the element, are the list's at each
            // element.
            let links: Vec<salvo_core::check::FlowLink> = self
                .f
                .cur_let
                .and_then(|i| self.f.binds.get(&i))
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .map(|mut l| {
                    l.at = l.at.map(|a| std::iter::once(PS::Element).chain(a).collect());
                    l
                })
                .collect();
            let lt = Ty::named_plain("List", vec![ty.clone()]);
            let (code, part, _) = self.partial_call(iterable, &lt, &links, indent)?;
            (code, part.list?)
        };
        self.f.partials.insert(local.0.clone(), Partial { elems: roots, ..Partial::default() });
        self.f.kinds.insert(local.0.clone(), Kind::Owned);
        let b = self.stmts(&body.stmts, indent + 1);
        Some(format!("{pad}for mut {n} in {subject} {{\n{b}{pad}}}\n"))
    }

    /// [rs-proj-partial] A pick out of a list held as positions
    /// (`get(pairs, 1) ?: unreachable!()`): the element, a tuple of
    /// positions in the list's roots.
    fn partial_list_pick(&mut self, value: &Expr, indent: usize) -> Option<(String, Partial)> {
        let ExprKind::Branch { arms, otherwise: None, .. } = &value.kind else { return None };
        let [(cond, block)] = arms.as_slice() else { return None };
        if !matches!(cond.kind, ExprKind::Bool(true)) {
            return None;
        }
        let [Stmt::Let { local: pick, value: call, .. }] = block.stmts.as_slice() else { return None };
        let ExprKind::Switch { subject, arms: sarms, .. } = &block.value.as_ref()?.kind else { return None };
        if bare(subject).map(|l| &l.0) != Some(&pick.0) {
            return None;
        }
        let [hit, miss] = sarms.as_slice() else { return None };
        let [Stmt::Narrow { local: nar, .. }] = hit.body.stmts.as_slice() else { return None };
        if bare(hit.body.value.as_ref()?).map(|l| &l.0) != Some(&nar.0) || !miss.body.stmts.is_empty() {
            return None;
        }
        let dflt = miss.body.value.as_ref()?;
        if !diverges(dflt) {
            return None;
        }
        let ExprKind::Call { args, .. } = &call.kind else { return None };
        let list = bare(peel_wrappers(args.first()?))?.0.clone();
        let roots = self.f.partials.get(&list)?.list.clone()?;
        let m = self.index_locator(call, indent)?;
        if m.pt.enum_name.is_some() || m.pt.generic.is_some() || m.pt.shapes.len() != 1 || m.pt.shapes[0].len() != 1 || !matches!(m.pt.shapes[0][0], super::paths::PStep::Index) || !m.opt {
            return None;
        }
        let miss_code = self.value(dflt, indent);
        let x = self.fresh("l");
        let pre: String = m.pre.iter().map(|l| format!("{l} ")).collect();
        let l = rs_local(&list);
        let part = Partial { elems: roots, ..Partial::default() };
        Some((format!("{{ {pre}match {} {{ Some({x}) => {l}[{x}], None => {miss_code} }} }}", m.code), part))
    }

    /// [rs-proj-partial] A local the flow pass reads after a change to one of
    /// its roots, held as positions where its value's shape allows: a mixed
    /// pick over a list locator, or a tuple of projections that are
    /// positions. `None` leaves it to the ordinary rendering (and the fn is
    /// refused, [rs-proj-position]).
    fn partial_let(&mut self, local: &Local, ty: &Ty, value: &Expr, indent: usize) -> Option<String> {
        let name = rs_local(&local.0);
        let pad = Self::pad(indent);
        let links = self.f.cur_let.and_then(|i| self.f.binds.get(&i)).cloned().unwrap_or_default();
        if let Some((code, part, rty)) = self.partial_call(value, ty, &links, indent) {
            self.f.partials.insert(local.0.clone(), part);
            self.f.tys.insert(local.0.clone(), ty.clone());
            self.f.kinds.insert(local.0.clone(), Kind::Owned);
            return Some(format!("{pad}let mut {name}: {rty} = {code};\n"));
        }
        if let Some((code, part)) = self.partial_list_pick(value, indent) {
            self.f.partials.insert(local.0.clone(), part);
            self.f.tys.insert(local.0.clone(), ty.clone());
            self.f.kinds.insert(local.0.clone(), Kind::Owned);
            return Some(format!("{pad}let mut {name} = {code};\n"));
        }
        // A struct literal whose fields project several roots: the tuple of
        // its fields' positions, read by field name.
        if let ExprKind::Construct { fields } = &peel_wrappers(value).kind {
            let Ty::Named { name: sname, args, .. } = ty.strip_quals() else { return None };
            let decl = self.s.struct_decl(sname)?;
            let targs: HashMap<String, Ty> = decl.type_params.iter().map(|t| t.name.clone()).zip(args.iter().cloned()).collect();
            let decl_fields: Vec<(String, Ty)> = decl.fields.iter().map(|f| (f.name.clone(), super::decls::subst_ty(&f.ty, &targs))).collect();
            let mut part = Partial::default();
            let mut codes = Vec::new();
            let mut tys = Vec::new();
            for (f, ft) in &decl_fields {
                if !(is_proj(ft) && !is_mut_borrow(ft) && !ft.has_none_arm() && ft.value_arms().len() == 1) {
                    return None;
                }
                let v = fields.iter().find(|(n, _)| n == f).map(|(_, v)| v)?;
                let (code, root) = self.proj_position(v, indent)?;
                part.fields.insert(f.clone(), (codes.len(), root));
                codes.push(code);
                tys.push(self.at_ty(ft));
            }
            if part.fields.len() < 2 {
                return None;
            }
            self.f.partials.insert(local.0.clone(), part);
            self.f.tys.insert(local.0.clone(), ty.clone());
            self.f.kinds.insert(local.0.clone(), Kind::Owned);
            return Some(format!("{pad}let mut {name}: ({},) = ({},);\n", tys.join(", "), codes.join(", ")));
        }
        if let (ExprKind::Tuple(xs), Ty::Tuple(ts)) = (&peel_wrappers(value).kind, ty.strip_quals()) {
            if xs.len() != ts.len() {
                return None;
            }
            let mut p = Partial::default();
            let mut codes = Vec::new();
            let mut tys = Vec::new();
            for (i, (x, t)) in xs.iter().zip(ts).enumerate() {
                if is_proj(t) && !is_mut_borrow(t) && !t.has_none_arm() && t.value_arms().len() == 1 {
                    let (code, root) = self.proj_position(x, indent)?;
                    p.elems.insert(i, root);
                    codes.push(code);
                    tys.push(self.at_ty(t));
                } else {
                    let slot = t.clone();
                    codes.push(self.value_into(x, &slot, indent));
                    tys.push(self.ty(t));
                }
            }
            if p.elems.is_empty() {
                return None;
            }
            self.f.partials.insert(local.0.clone(), p);
            self.f.tys.insert(local.0.clone(), ty.clone());
            self.f.kinds.insert(local.0.clone(), Kind::Owned);
            let tt = if tys.len() == 1 { format!("({},)", tys[0]) } else { format!("({})", tys.join(", ")) };
            let tc = if codes.len() == 1 { format!("({},)", codes[0]) } else { format!("({})", codes.join(", ")) };
            return Some(format!("{pad}let mut {name}: {tt} = {tc};\n"));
        }
        let (code, k, root) = self.partial_pick(value, ty, indent)?;
        let vt = salvo_core::types::spread_union_quals(ty);
        let arms_t: Vec<Ty> = vt.value_arms().into_iter().cloned().collect();
        let n = arms_t.len();
        let rendered: Vec<String> = arms_t.iter().enumerate().map(|(i, a)| if i == k { self.at_ty(a) } else { self.ty(a) }).collect();
        let mut p = Partial::default();
        p.arms.insert(k, Some(root));
        self.f.partials.insert(local.0.clone(), p);
        self.f.tys.insert(local.0.clone(), ty.clone());
        self.f.kinds.insert(local.0.clone(), Kind::Owned);
        self.s.positional_union(n, 0);
        Some(format!("{pad}let mut {name}: crate::__positional_union_<{}> = {code};\n", rendered.join(", ")))
    }

    pub(crate) fn fresh(&mut self, base: &str) -> String {
        self.f.tmp += 1;
        salvo_backend::names::temp(base, self.f.tmp as u32)
    }

    /// [rs-index-trap] An array subscript's position: `SalvoIx`, which
    /// checks the range and traps with the Salvo location of the index.
    pub(crate) fn index_code(&mut self, e: &salvo_core::ir::Expr, indent: usize) -> String {
        let i = self.value(e, indent);
        let at = self.location(e.span);
        self.s.needs_index = true;
        format!("crate::index::SalvoIx((({i}) as usize), {at:?})")
    }

    /// `module:line:col` of a span in this module's source.
    pub fn location(&self, span: salvo_syntax::Span) -> String {
        match self.s.program.files.iter().position(|f| f.module == self.module.path) {
            // [node-origin] Copied code is named where it lands, in the file it
            // lands in.
            Some(i) => salvo_core::ir::trap_location(self.s.program, i, span),
            None => format!("{}", self.module.path),
        }
    }

    /// Pre-scans a body for what its bindings need to know.
    fn scan(&mut self, b: &Block) {
        let mut consumed = HashSet::new();
        let mut handles: HashMap<String, usize> = HashMap::new();
        let mut calls: Vec<Expr> = Vec::new();
        let mut assigned = HashSet::new();
        let mut reassigned = HashSet::new();
        let mut written_through = HashSet::new();
        let mut captured = HashSet::new();
        let mut mut_roots: HashSet<String> = HashSet::new();
        walk_block(b, &mut |s| {
            if let Stmt::Assign { place, .. } = s {
                assigned.insert(place.root.0.clone());
                if place.steps.is_empty() {
                    reassigned.insert(place.root.0.clone());
                } else {
                    written_through.insert(place.root.0.clone());
                }
            }
        }, &mut |e| match &e.kind {
            ExprKind::Read { place, consume: true, .. } => {
                consumed.insert(place.root.0.clone());
            }
            ExprKind::Lambda { captures, .. } => {
                captured.extend(captures.iter().map(|c| c.local.0.clone()));
            }
            ExprKind::ReplyTo { captures, .. } => {
                for c in captures {
                    if let Some(r) = bare(c) {
                        captured.insert(r.0.clone());
                    }
                }
            }
            ExprKind::Handle { instance } => {
                if let Some(r) = bare(instance) {
                    *handles.entry(r.0.clone()).or_default() += 1;
                }
            }
            ExprKind::Call { .. } | ExprKind::MemberCall { .. } => calls.push(e.clone()),
            _ => {}
        });
        // [rs-root-bundle] A read-only projection a closure captures at a
        // call whose bundle is of several roots is held as its position.
        for c in &calls {
            let ExprKind::Call { target: FnRef::Decl(id), args, .. } = &c.kind else { continue };
            let Some(f) = self.s.fn_decl(id) else { continue };
            if !self.bundled_fn(f) {
                continue;
            }
            let mut roots = Vec::new();
            let all = args.iter().map(|a| &a.ty).chain(std::iter::once(&c.ty)).all(|t| self.handed_places_in(t, &mut roots, false));
            if !all || roots.len() < 2 {
                continue;
            }
            for a in args {
                if let ExprKind::Lambda { captures, .. } = &peel_wrappers(a).kind {
                    for c in captures.iter().filter(|c| !c.mutable && !c.consumed) {
                        self.f.bundle_pos.entry(c.local.0.clone()).or_default().extend(roots.iter().cloned());
                    }
                }
            }
        }
        for c in &calls {
            let (params, args): (Vec<Param>, &Vec<Expr>) = match &c.kind {
                ExprKind::Call { target: FnRef::Decl(id), args, .. } => (self.s.fn_decl(id).map(|f| self.fn_params(f)).unwrap_or_default(), args),
                ExprKind::MemberCall { member, args, .. } => (self.member_decl(member).map(|m| self.s.unalias_params(&m.params)).unwrap_or_default(), args),
                _ => continue,
            };
            for (p, a) in params.iter().zip(args) {
                if p.mode == PassMode::LentMut || (super::is_lent(&p.ty) && is_mut(&p.ty)) {
                    if let Some(r) = bare(a) {
                        self.f.lent_mut.insert(r.0.clone());
                    }
                }
                // [rs-narrow-mut] [rs-opt-borrow] A local lent `Mut`, or given
                // to a mutated kept union (a union of `&mut` borrows taken by
                // value), re-wrapped on the way or not, is used mutably.
                let lends_mut = super::param_lends_mut(p);
                if lends_mut {
                    let mut x = a;
                    while let ExprKind::DropMut { value } | ExprKind::BorrowAs { value, .. } | ExprKind::Rewrap { value, .. } | ExprKind::UnwrapArm { value, .. } | ExprKind::WrapArm { value, .. } = &x.kind {
                        x = value;
                    }
                    if let Some(r) = bare(x) {
                        mut_roots.insert(r.0.clone());
                    } else if let ExprKind::Read { place, .. } = &x.kind {
                        self.f.lent_inside.insert(place.root.0.clone());
                    }
                }
            }
        }
        // [rs-narrow-mut] A narrowing is used mutably when a narrowing of it,
        // or another name for it, is: `when v { is A { add(v.xs, 9) } }` on a
        // narrowed `v`, `let w = v` then `grow(w)`.
        let mut narrows: Vec<(String, String)> = Vec::new();
        walk_block(b, &mut |s| match s {
            Stmt::Narrow { local, from, .. } | Stmt::Alias { local, place: from, .. } if from.steps.is_empty() => {
                narrows.push((local.0.clone(), from.root.0.clone()));
            }
            // Another name for it: `let w = u`.
            Stmt::Let { local, value, .. } => {
                if let Some(r) = bare(value) {
                    narrows.push((local.0.clone(), r.0.clone()));
                }
            }
            // [rs-binder-path] An element written through (`for p in v_good { p.n += 1 }`) uses the
            // list it walks mutably, and through it the arm binder the list is.
            Stmt::ForEach { local, ty, iterable, .. } if is_mut(ty) => {
                if let Some(r) = bare(iterable) {
                    narrows.push((local.0.clone(), r.0.clone()));
                }
            }
            _ => {}
        }, &mut |_| {});
        let mut used_mut: HashSet<String> = self.f.lent_mut.iter().chain(written_through.iter()).chain(mut_roots.iter()).cloned().collect();
        loop {
            let before = used_mut.len();
            for (l, from) in &narrows {
                if used_mut.contains(l) {
                    used_mut.insert(from.clone());
                }
            }
            if used_mut.len() == before {
                break;
            }
        }
        self.f.narrowed_mut.extend(used_mut);
        // [rs-narrow-chain] A narrowing consumed through a narrowing of it (`r~5` of `r~4` of the
        // set an arm of a free union holds) moves out of every level: each is read by value.
        let mut steps_of: Vec<(String, String)> = Vec::new();
        walk_block(b, &mut |s| {
            if let Stmt::Narrow { local, from, .. } = s {
                if from.steps.is_empty() {
                    steps_of.push((local.0.clone(), from.root.0.clone()));
                }
            }
        }, &mut |_| {});
        let narrowed: HashSet<String> = steps_of.iter().map(|(l, _)| l.clone()).collect();
        loop {
            let before = consumed.len();
            for (l, from) in &steps_of {
                if consumed.contains(l) && narrowed.contains(from) {
                    consumed.insert(from.clone());
                }
            }
            if consumed.len() == before {
                break;
            }
        }
        self.f.consumed.extend(consumed);
        self.f.assigned.extend(assigned);
        self.f.reassigned.extend(reassigned);
        self.f.written_through.extend(written_through);
        self.f.captured.extend(captured);
        let mut repeated: Vec<&Block> = Vec::new();
        let mut lambdas: Vec<&Block> = Vec::new();
        let mut named: Vec<String> = Vec::new();
        let mut read: Vec<String> = Vec::new();
        walk_block(b, &mut |s| match s {
            Stmt::Loop { body, .. } | Stmt::ForEach { body, .. } => repeated.push(body),
            Stmt::Alias { place, .. } | Stmt::Narrow { from: place, .. } | Stmt::Assign { place, .. } => named.push(place.root.0.clone()),
            _ => {}
        }, &mut |e| match &e.kind {
            ExprKind::Read { place, .. } => read.push(place.root.0.clone()),
            ExprKind::Lambda { body, .. } => lambdas.push(body),
            _ => {}
        });
        let mut counts: HashMap<String, usize> = HashMap::new();
        for r in named.into_iter().chain(read) {
            *counts.entry(r).or_default() += 1;
        }
        for body in repeated.into_iter().chain(lambdas) {
            let mut again: Vec<String> = Vec::new();
            let mut again_read: Vec<String> = Vec::new();
            walk_block(body, &mut |s| {
                if let Stmt::Assign { place, .. } | Stmt::Alias { place, .. } | Stmt::Narrow { from: place, .. } = s {
                    again.push(place.root.0.clone());
                }
            }, &mut |e| {
                if let ExprKind::Read { place, .. } = &e.kind {
                    again_read.push(place.root.0.clone());
                }
            });
            for r in again.into_iter().chain(again_read) {
                *counts.entry(r).or_default() += 1;
            }
        }
        for (k, v) in counts {
            *self.f.read_counts.entry(k).or_default() += v;
        }
        for (k, v) in handles {
            *self.f.handles.entry(k).or_default() += v;
        }
    }

    pub fn member_decl(&self, m: &salvo_core::ir::MemberRef) -> Option<&'p salvo_core::ir::Member> {
        match self.s.decls.get(&m.interface) {
            Some(salvo_core::ir::Decl::Interface(i)) => i.members.get(m.index),
            _ => None,
        }
    }

    /// A fn body at `indent`.
    pub fn fn_body(&mut self, b: &Block, indent: usize) -> String {
        self.scan(b);
        // [rs-repoint] A re-pointed view gets a variable per live range.
        let is_view = |t: &Ty| self.s.holds_proj(t) && !salvo_core::ir::build::refs::has_ref(t);
        let plan = super::repoint::plan(b, &is_view, &self.f.captured);
        self.f.repoint.extend(plan);
        self.f.owners.push(Vec::new());
        let mut out = self.stmts(&b.stmts, indent);
        let out = self.fn_body_tail(b, &mut out, indent);
        self.with_owners(out, indent)
    }

    /// [rs-loop-temp] `body` with the owners its frame collected declared
    /// at its top (the frame is popped).
    fn with_owners(&mut self, body: String, indent: usize) -> String {
        let owners = self.f.owners.pop().unwrap_or_default();
        let pad = Self::pad(indent);
        let decls: String = owners.iter().map(|o| format!("{pad}let mut {o};\n")).collect();
        format!("{decls}{body}")
    }

    fn fn_body_tail(&mut self, b: &Block, out: &mut String, indent: usize) -> String {
        let mut out = std::mem::take(out);
        if let (Some(v), Some((_, opt))) = (&b.value, self.f.loc.clone()) {
            // A tail that escapes in every arm answers through its returns.
            if diverges(v) {
                let code = self.value(v, indent);
                out.push_str(&format!("{}{code};\n", Self::pad(indent)));
                return out;
            }
            let code = self.loc_expr(v, opt, indent);
            out.push_str(&format!("{}return {code};\n", Self::pad(indent)));
        } else if let Some(v) = &b.value {
            let ret = self.f.ret.clone().unwrap_or(Ty::Unknown);
            // [rs-view] A tail answering a view is a return of it.
            let fix = self.check_view_return(v, &ret, indent);
            let saved = std::mem::replace(&mut self.f.in_return, true);
            let code = Self::with_view_path(self.value_into(v, &ret, indent), fix);
            self.f.in_return = saved;
            if self.f.throws.is_some() {
                out.push_str(&format!("{}return std::ops::ControlFlow::Continue({code});\n", Self::pad(indent)));
            } else {
                out.push_str(&format!("{}return {code};\n", Self::pad(indent)));
            }
        }
        out
    }

    pub fn block_stmts_pub(&mut self, b: &Block, indent: usize) -> String {
        self.f.owners.push(Vec::new());
        let out = self.stmts(&b.stmts, indent);
        self.with_owners(out, indent)
    }

    /// [struct-field-canbe-mut] Starts a fn body: the locals it writes into
    /// (`FnDecl::writes`, core's), and the bindings Rust cannot borrow
    /// beside a write in place, refused before anything is rendered
    /// (`mut_field_overlaps`).
    pub(crate) fn begin_writes(&mut self, f: &salvo_core::ir::FnDecl) {
        self.f.writes = f.writes.iter().cloned().collect();
        let Some(body) = &f.body else { return };
        if self.f.writes.is_empty() {
            return;
        }
        let tys: std::cell::RefCell<HashMap<String, Ty>> = std::cell::RefCell::new(f.params.iter().map(|p| (p.local.0.clone(), p.ty.clone())).collect());
        let blocks: std::cell::RefCell<Vec<&Block>> = std::cell::RefCell::new(vec![body]);
        walk_block(
            body,
            &mut |s| match s {
                Stmt::Let { local, ty, .. } | Stmt::Narrow { local, ty, .. } | Stmt::Alias { local, ty, .. } => {
                    tys.borrow_mut().insert(local.0.clone(), ty.clone());
                }
                Stmt::ForEach { local, ty, body, .. } => {
                    tys.borrow_mut().insert(local.0.clone(), ty.clone());
                    blocks.borrow_mut().push(body);
                }
                Stmt::Loop { body, .. } => blocks.borrow_mut().push(body),
                _ => {}
            },
            &mut |e| match &e.kind {
                ExprKind::Branch { arms, otherwise, .. } => blocks.borrow_mut().extend(arms.iter().map(|(_, b)| b).chain(otherwise.iter())),
                ExprKind::Switch { arms, .. } => blocks.borrow_mut().extend(arms.iter().map(|a| &a.body)),
                ExprKind::Lambda { params, body, .. } => {
                    tys.borrow_mut().extend(params.iter().map(|p| (p.local.0.clone(), p.ty.clone())));
                    blocks.borrow_mut().push(body);
                }
                ExprKind::Try { body, .. } | ExprKind::WaitFor { body, .. } => blocks.borrow_mut().push(body),
                _ => {}
            },
        );
        let tys = tys.into_inner();
        for b in blocks.into_inner() {
            if let Some(err) = self.mut_field_overlaps(&b.stmts, b.value.as_deref(), &tys) {
                self.error(err);
                return;
            }
        }
    }

    /// [rs-mut-field] In one block, a binding that reaches a place holding a
    /// `Mut` field while the place is used past it in a way Rust cannot
    /// borrow: the binding is the place lent mutably (it is written through)
    /// and the place is named again before the binding's last use
    /// (`rs-mut-field:aliased`), or the binding borrows the place read-only
    /// (it reads it, or its type is a projection of it) and a statement
    /// writes the place, or a place it overlaps, before the binding's last
    /// use (`rs-mut-field:borrow-live`). The block's value is its last use
    /// too.
    fn mut_field_overlaps(&self, stmts: &[Stmt], value: Option<&Expr>, tys: &HashMap<String, Ty>) -> Option<salvo_syntax::messages::Message> {
        enum Part<'b> {
            Stmt(&'b Stmt),
            Value(&'b Expr),
        }
        let parts: Vec<Part> = stmts.iter().map(Part::Stmt).chain(value.map(Part::Value)).collect();
        // A closure bound here keeps what it captures in use for as long as
        // it is used itself.
        let closures: HashMap<&str, Vec<String>> = stmts
            .iter()
            .filter_map(|s| match s {
                Stmt::Let { local, value, .. } => match &peel_wrappers(value).kind {
                    ExprKind::Lambda { captures, .. } => Some((local.0.as_str(), captures.iter().map(|c| c.local.0.clone()).collect())),
                    _ => None,
                },
                _ => None,
            })
            .collect();
        let named = |p: &Part| match p {
            Part::Stmt(s) => stmt_names(s),
            Part::Value(v) => names_in(|mut fs, mut fe| walk_expr(v, &mut fs, &mut fe)),
        };
        let names = |p: &Part| {
            let mut n = named(p);
            let held: Vec<String> = n.iter().filter_map(|c| closures.get(c.as_str())).flatten().cloned().collect();
            n.extend(held);
            n
        };
        let writes = |p: &Part, root: &str, steps: &[Step]| match p {
            Part::Stmt(s) => stmt_writes(s, root, steps, &self.s.decls, tys),
            Part::Value(v) => expr_writes(v, root, steps, &self.s.decls, tys),
        };
        for (i, s) in stmts.iter().enumerate() {
            let Stmt::Let { local, ty, value, .. } = s else { continue };
            if is_copy_ty(ty) {
                continue;
            }
            let l = &local.0;
            let Some(last) = (i + 1..parts.len()).rev().find(|&j| names(&parts[j]).contains(l)) else { continue };
            let window = &parts[i + 1..=last];
            let mut places: Vec<(String, Vec<Step>)> = Vec::new();
            // A place held as a view (`held(read t.cells)`) is lent as the
            // place it reads.
            let read = match &peel_wrappers(value).kind {
                ExprKind::Held { value, .. } => value,
                _ => value,
            };
            if !fresh_value(read) {
                places.extend(held_read_places(value).into_iter().map(|p| (p.root.0.clone(), p.steps.clone())));
            }
            // [rs-path] A handle a locator answered is a position, resolved
            // in its root at each use: it lends nothing of a root the value
            // does not read itself (a field it is bound to is a borrow of it).
            // A view bound to a place it reads (`let k: in t = t.cells`) is
            // a borrow of that place, which `places` holds already: the
            // type's wider root (`in t`) lends no more of it.
            if is_proj(ty) {
                let read: Vec<String> = held_read_places(value).iter().map(|p| p.root.0.clone()).collect();
                for r in ty.roots_of() {
                    if let Ty::ValueRef { path, at, .. } = r {
                        if is_ref(ty) && !read.contains(&path) {
                            continue;
                        }
                        if places.iter().any(|(root, _)| *root == path) {
                            continue;
                        }
                        places.push((path, at.into_iter().map(Step::Field).collect()));
                    }
                }
            }
            // A closure borrows its captures: mutably the ones it writes,
            // which nothing else may name while it is in use.
            if let ExprKind::Lambda { captures, .. } = &peel_wrappers(value).kind {
                for c in captures {
                    let r = &c.local.0;
                    if self.f.writes.contains(r) && expr_writes(value, r, &[], &self.s.decls, tys) && window.iter().any(|p| named(p).contains(r)) {
                        return Some(messages::rs_mut_field_aliased(&rs_local(l), &rs_local(r)));
                    }
                    places.push((r.clone(), Vec::new()));
                }
            }
            let alias = self.f.writes.contains(l) && self.s.holds_mut_field(ty);
            for (r, steps) in places.iter().filter(|(r, _)| r != l) {
                // A binding of an element (`a[i]`) is a position of its
                // own, not a borrow.
                if steps.iter().any(|s| matches!(s, Step::Index(_))) {
                    continue;
                }
                if alias && !is_proj(ty) {
                    if window.iter().any(|p| names(p).contains(r)) {
                        return Some(messages::rs_mut_field_aliased(&rs_local(l), &rs_local(r)));
                    }
                } else if !alias
                    && self.f.writes.contains(r)
                    && tys.get(r).or_else(|| self.f.tys.get(r)).is_some_and(|t| self.s.holds_mut_field(t))
                    && window.iter().any(|p| writes(p, r, steps))
                {
                    return Some(messages::rs_mut_field_borrow_live(&rs_local(l), &rs_local(r)));
                }
            }
        }
        None
    }

    fn stmts(&mut self, stmts: &[Stmt], indent: usize) -> String {
        let mut out = String::new();
        for (k, s) in stmts.iter().enumerate() {
            if self.f.loc.is_some() {
                let (pre, bound) = self.note_loc_walk(s, indent);
                if let Some(rep) = bound {
                    out.push_str(&pre);
                    out.push_str(&self.stmt(&rep, indent));
                    continue;
                }
            }
            match self.f.repoint.get(&super::repoint::key(s)).cloned() {
                // [rs-repoint] The value stored here is a new variable's.
                Some(super::repoint::Split::Shadow(_, ty)) => {
                    let Stmt::Assign { place, value } = s else { unreachable!() };
                    out.push_str(&self.let_stmt(&place.root, &ty, value, indent));
                }
                Some(super::repoint::Split::Declare(vs)) => {
                    for (name, ty) in vs {
                        let annot = if self.annotatable(&ty) && (!self.nested_proj(&ty) || self.concrete(&ty)) { format!(": {}", self.ty(&ty)) } else { String::new() };
                        out.push_str(&format!("{}let mut {}{annot};\n", Self::pad(indent), rs_local(&name)));
                    }
                    out.push_str(&self.stmt(s, indent));
                }
                None => out.push_str(&self.stmt(s, indent)),
            }
            if self.f.loc.is_some() {
                out.push_str(&self.bind_loc_step(s, indent));
            }
            // [rs-root-bundle] A `for` over an adaptor drops its pass as the
            // loop ends: the adaptor's stored callbacks have drop glue, which
            // would hold the walk's borrow of its source to the end of the
            // scope.
            // So does a bound adaptor nothing names again (rustc's E0502 at
            // a later write to its source).
            if let Stmt::Let { local, ty, .. } = s {
                if self.f.named.as_ref().is_some_and(|n| !n.contains(&local.0)) && self.names_bundled(ty) {
                    out.push_str(&format!("{}std::mem::drop({});\n", Self::pad(indent), rs_local(&local.0)));
                }
            }
            if let (Stmt::Loop { .. }, Some(Stmt::Let { local, ty, .. })) = (s, k.checked_sub(1).and_then(|j| stmts.get(j))) {
                if local.0.starts_with("__pass") && self.names_bundled(ty) {
                    out.push_str(&format!("{}std::mem::drop({});\n", Self::pad(indent), rs_local(&local.0)));
                }
            }
        }
        out
    }

    fn stmt(&mut self, s: &Stmt, indent: usize) -> String {
        // [rs-lent] A statement's values are its own: a lent form wanted
        // around it is not wanted inside.
        let take = std::mem::take(&mut self.f.take_lent);
        let out = self.stmt_inner(s, indent);
        self.f.take_lent = take;
        out
    }

    fn stmt_inner(&mut self, s: &Stmt, indent: usize) -> String {
        let pad = Self::pad(indent);
        match s {
            Stmt::Loop { body, .. } => {
                // [rs-loop-temp] An owner of the body assigned in this loop
                // is assigned again each turn: a borrow of the previous value
                // may not survive it, so no local from outside the loop may be
                // given one here.
                let saved = self.f.loop_keeps_outer;
                self.f.loop_keeps_outer |= assigns_outer_proj(body, &self.f.tys);
                let b = self.stmts(&body.stmts, indent + 1);
                self.f.loop_keeps_outer = saved;
                format!("{pad}loop {{\n{b}{pad}}}\n")
            }
            Stmt::ForEach { id, local, ty, iterable, body } => {
                self.f.cur_let = Some(id.0);
                self.forget_walk(&local.0);
                let saved = self.f.loop_keeps_outer;
                self.f.loop_keeps_outer |= assigns_outer_proj(body, &self.f.tys);
                let code = self.for_each(local, ty, iterable, body, indent);
                self.f.loop_keeps_outer = saved;
                code
            }
            Stmt::Let { id, local, ty, value } => {
                self.f.cur_let = Some(id.0);
                self.forget_walk(&local.0);
                if let Some(code) = self.positioned_let(local, ty, value, indent) {
                    return code;
                }
                // [rs-iter-place] A writable place an iterator hands out:
                // the iterator holds a borrow of its source, not positions in
                // it, so the element is read through that borrow and a write
                // through it is refused.
                if let ExprKind::Read { place, .. } = &peel_wrappers(value).kind {
                    if self.f.iter_places.contains(&place.root.0) && ref_mut_arm(ty) {
                        self.f.iter_places.insert(local.0.clone());
                        let read = demote_refs(ty);
                        return self.let_stmt(local, &read, value, indent);
                    }
                }
                // [rs-iter-place] [iter-hands-out] A place answered by a fn
                // or an effect member handing out places, whose walk is not
                // held as positions: read through the walk's borrow. A
                // member is called through its handler, which steps a walk
                // of elements, never positions.
                let handing_out: Option<(&Ty, bool)> = match &peel_wrappers(value).kind {
                    ExprKind::Call { target: FnRef::Decl(callee), .. } => self.s.fn_decl(callee).map(|f| (&f.ret, f.hands_out_places.is_some())),
                    ExprKind::MemberCall { member, .. } => self.member_decl(member).map(|m| (&m.ret, m.hands_out_places.is_some())),
                    _ => None,
                };
                if let Some((ret, true)) = handing_out {
                    let declared_ref = ref_mut_arm(ret) || ret.is_ref();
                    if ref_mut_arm(ty) && !declared_ref {
                        self.f.iter_places.insert(local.0.clone());
                        let read = demote_refs(ty);
                        return self.let_stmt(local, &read, value, indent);
                    }
                }
                self.let_stmt(local, ty, value, indent)
            }
            // [ir-retype] Spelled before emission (`salvo_backend::retype`).
            Stmt::Retype { .. } => unreachable!("a re-typing is spelled before emission"),
            Stmt::Narrow { local, ty, from, from_ty, because, trace, .. } => {
                // [error-trace-store] [rs-trace-hidden-field] The trace of the `Result` is read
                // before the narrowing, which may move the payload out.
                let read_trace = match trace {
                    Some(t) => {
                        let src = self.trace_of(&salvo_core::ir::TraceSource::Place(from.clone()), indent);
                        self.f.tys.insert(t.0.clone(), Ty::Trace);
                        self.f.kinds.insert(t.0.clone(), Kind::Owned);
                        format!("{}let {}: crate::trace::Trace = {src};\n", Self::pad(indent), rs_local(&t.0))
                    }
                    None => String::new(),
                };
                let code = self.narrow_stmt(local, ty, from, from_ty, because, indent);
                format!("{read_trace}{code}")
            }
            Stmt::Unpack { locals, from, from_ty, variant, .. } => {
                // [actor-dispatch] The payload of the variant just tested.
                let (text, _) = self.place_text(from, indent);
                let Some((e, m)) = (match from_ty.strip_quals() {
                    Ty::Named { name, .. } => self.s.generated_enum(name),
                    Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => None,
                    _ => None,
                }) else {
                    self.error(messages::rs_actor_ir_unpack_non_enum());
                    return String::new();
                };
                let v = &e.variants[*variant];
                let names: Vec<String> = locals.iter().map(|(l, _)| rs_local(&l.0)).collect();
                for (l, t) in locals {
                    self.f.tys.insert(l.0.clone(), t.clone());
                    self.f.kinds.insert(l.0.clone(), if is_proj(t) { Kind::Ref } else { Kind::Owned });
                }
                let pat = if names.is_empty() { String::new() } else { format!("({})", names.join(", ")) };
                // A one-variant enum's pattern is irrefutable, and rustc warns
                // at an `else` it can never take.
                let otherwise = if e.variants.len() == 1 { "" } else { " else { unreachable!() }" };
                format!("{pad}let {}{}::{}{pat} = {text}{otherwise};\n", self.s.prefix(&m), rs_ident(&e.name), v.name)
            }
            Stmt::Alias { local, ty, place, .. } => {
                // [deduce-field] No binding: the place, at every use.
                let (text, _) = self.place_text(place, indent);
                self.f.tys.insert(local.0.clone(), ty.clone());
                self.f.kinds.insert(local.0.clone(), Kind::Elem);
                self.f.elem.insert(local.0.clone(), (text, None));
                String::new()
            }
            Stmt::Assign { place, value } => {
                if !place.steps.is_empty() && self.f.iter_places.contains(&place.root.0) {
                    self.error(messages::rs_iter_place_unsupported());
                }
                // [rs-view] A view's root is fixed where it is bound.
                if place.steps.is_empty() && self.f.views.contains_key(&rs_local(&place.root.0)) {
                    self.error(messages::rs_view_unsupported("a view reassigned (its root is fixed where it is bound; bind a new name)"));
                }
                // [rs-loc] A local holding a position assigned whole
                // rebinds the local; it never writes through the position.
                // Its position is bound once, by a `let`, so rebinding it is
                // refused.
                if place.steps.is_empty() && self.handle_of(&place.root.0).is_some() {
                    if let Some(code) = self.repoint_position(&place.root.0, value, indent) {
                        return code;
                    }
                    self.error(messages::rs_loc_handle_rebound());
                    return String::new();
                }
                // [rs-mut-field] A local assigned whole from a place holding a
                // `Mut` field is a copy of it, which a write in place through
                // either would miss.
                if place.steps.is_empty()
                    && !fresh_value(value)
                    && self.s.holds_mut_field(&value.ty)
                    && (self.f.writes.contains(&place.root.0) || read_roots(value).iter().any(|r| self.f.writes.contains(r)))
                {
                    self.error(messages::rs_mut_field_copied_binding(&rs_local(&place.root.0)));
                    return String::new();
                }
                // [rs-mut-field] A write into a `Mut` field through a local
                // bound as a shared borrow (an element `get` lends read-only,
                // its struct holding the field): no `&mut` reaches it.
                if !place.steps.is_empty()
                    && self.handle_of(&place.root.0).is_none()
                    && matches!(self.f.kinds.get(&place.root.0), Some(Kind::Ref))
                    && self.f.tys.get(&place.root.0).is_some_and(|t| self.s.holds_mut_field(t))
                {
                    self.error(messages::rs_mut_field_shared_borrow(&rs_local(&place.root.0)));
                    return String::new();
                }
                // [rs-lent] A local holding a lent value takes another.
                if place.steps.is_empty() && self.f.lent_rebound.contains(&place.root.0) && self.f.tys.get(&place.root.0).is_some_and(super::is_lent) {
                    if let Some((code, _)) = self.lent_rebound_value(value, indent) {
                        return format!("{pad}{} = {code};\n", rs_local(&place.root.0));
                    }
                }
                // [rs-view] An element of a list of views written: its root.
                let text = rs_local(&place.root.0);
                if !place.steps.is_empty() && self.f.views.contains_key(&text) && self.s.view_in(&value.ty).is_some() {
                    self.check_view_store(&text, value, indent);
                }
                let v = match self.place_ty(place) {
                    Some(t) => self.value_into(value, &t, indent),
                    None => self.value(value, indent),
                };
                // [rs-index-hoist] An index that reads the place's own root
                // is computed before the place is borrowed `&mut`, since
                // `IndexMut` borrows the container ahead of its index (E0502).
                // The value is computed first, as Rust's assignment does.
                let (place, hoisted) = self.hoist_root_indices(place, indent);
                let p = self.lvalue(&place, indent);
                if hoisted.is_empty() {
                    return format!("{pad}{p} = {v};\n");
                }
                let lets: String = hoisted.iter().map(|(n, i)| format!("let {n} = {i}; ")).collect();
                let tmp = self.fresh("asg");
                format!("{pad}{{ let {tmp} = {v}; {lets}{p} = {tmp}; }}\n")
            }
            Stmt::Expr(e) => {
                let code = self.expr_stmt(e, indent);
                format!("{pad}{code};\n")
            }
            Stmt::Return(None, _) if self.f.throws.is_some() => format!("{pad}return std::ops::ControlFlow::Continue(());\n"),
            Stmt::Return(Some(e), _) if self.f.throws.is_some() => {
                let ret = self.f.ret.clone().unwrap_or(Ty::Unknown);
                if ret.is_none_ty() {
                    let code = self.expr_stmt(e, indent);
                    return format!("{pad}{code};\n{pad}return std::ops::ControlFlow::Continue(());\n");
                }
                let code = self.value_into(e, &ret, indent);
                format!("{pad}return std::ops::ControlFlow::Continue({code});\n")
            }
            Stmt::Return(None, _) => format!("{pad}return;\n"),
            Stmt::Return(Some(e), _) if self.f.loc.is_some() => {
                let opt = self.f.loc.as_ref().is_some_and(|(_, o)| *o);
                let code = self.loc_expr(e, opt, indent);
                format!("{pad}return {code};\n")
            }
            // [rs-lent] A lent result is answered as it was lent.
            Stmt::Return(Some(e), _) if self.f.lent_ret => {
                self.f.take_lent = true;
                let code = self.value(e, indent);
                self.f.take_lent = false;
                format!("{pad}return {code};\n")
            }
            Stmt::Return(Some(e), _) => {
                let ret = self.f.ret.clone().unwrap_or(Ty::Unknown);
                if ret.is_none_ty() || matches!(ret, Ty::Never) {
                    if matches!(e.kind, ExprKind::Unit | ExprKind::MakeNone) {
                        return format!("{pad}return;\n");
                    }
                    let code = self.expr_stmt(e, indent);
                    return format!("{pad}{code};\n{pad}return;\n");
                }
                // [rs-view] A view returned looks into the parameter the
                // result's root names, whole: the caller resolves it there.
                let fix = self.check_view_return(e, &ret, indent);
                // [rs-fn-field] A fn value returned is stored: the fn answers
                // an `Arc<dyn Fn>`.
                let code = if matches!(ret.strip_quals(), Ty::Fn { .. }) {
                    self.fn_arg(e, &ret, FnPos::Stored, indent)
                } else {
                    let saved = std::mem::replace(&mut self.f.in_return, true);
                    let code = self.value_into(e, &ret, indent);
                    self.f.in_return = saved;
                    Self::with_view_path(code, fix)
                };
                format!("{pad}return {code};\n")
            }
            Stmt::Break => format!("{pad}break;\n"),
            Stmt::Continue => format!("{pad}continue;\n"),
            // [ir-obligation] A ledger directive: metadata for the IR-level
            // linear check, no runtime effect.
            Stmt::Obligation(_) => String::new(),
        }
    }

    /// [rs-view] A view returned must look into the places the result's
    /// roots name (`ret_view_roots`): the caller resolves it there. Where
    /// the result carries its path (`ret_root_paths`), a slot looks
    /// anywhere below its parameter, and the answer is the statements that
    /// write that path into the returned value `__r`.
    fn check_view_return(&mut self, e: &Expr, ret: &Ty, indent: usize) -> Option<String> {
        if !self.s.view_in(ret).is_some_and(|(name, _)| self.s.view_shape_refusal(&name).is_none()) {
            return None;
        }
        let mut pre = Vec::new();
        let roots = self.view_root_of(e, indent, &mut pre)?;
        let expected = self.f.ret_view_roots.clone().unwrap_or_default();
        let paths = self.f.ret_root_paths.clone();
        let Some(paths) = paths.filter(|_| self.s.view_of(ret).is_some()) else {
            if !self.same_roots(&expected, &roots) {
                self.error(messages::rs_view_unsupported("a view returned that does not look into the places its result's roots name (each parameter whole, or one path of fields below it that every return takes)"));
            }
            return None;
        };
        let mut fix = String::new();
        for (k, r) in roots.iter().enumerate() {
            let r = self.norm_handle(r.clone());
            let r = super::paths::Handle { steps: super::views::name_self(&r.steps, "__r"), root: r.root };
            let Some(Some((param, pt))) = paths.get(k).cloned() else {
                if !expected.get(k).is_some_and(|x| self.same_roots(&[x.clone()], &[r.clone()])) {
                    self.error(messages::rs_view_unsupported("a view returned that does not look into the places its result's roots name (each parameter whole, or one path of fields below it that every return takes)"));
                    return None;
                }
                continue;
            };
            // A slot the returns agree on still matches that path.
            if expected.get(k).is_some_and(|x| !x.steps.is_empty()) && !self.same_roots(&[expected[k].clone()], &[r.clone()]) {
                self.error(messages::rs_view_unsupported("a view returned that does not look into the places its result's roots name (each parameter whole, or one path of fields below it that every return takes)"));
                return None;
            }
            let Some(rest) = self.strip_prefix(&r, &param) else {
                self.error(messages::rs_view_unsupported("a view returned that does not look into the parameter its result's root names"));
                return None;
            };
            let rest = self.bare_positions(&r, rest);
            let v = self.path_value(&rest, &pt)?;
            if v != "()" && !pre.is_empty() {
                self.error(messages::rs_view_unsupported("a view returned whose path from its parameter is computed in the return"));
                return None;
            }
            let code = self.encode_root(&pt, &v);
            // A literal is made with no positions in its path.
            if code == "crate::seq::Root::NONE" && matches!(peel_wrappers(e).kind, ExprKind::Construct { .. }) {
                continue;
            }
            fix.push_str(&format!("__r.__root{k}_ = {code}; "));
        }
        Some(fix)
    }

    /// The code returned: `code`, with the path a view carries written in
    /// (`check_view_return`'s statements).
    fn with_view_path(code: String, fix: Option<String>) -> String {
        match fix {
            Some(f) if !f.is_empty() => format!("{{ let mut __r = {code}; {f}__r }}"),
            _ => code,
        }
    }

    /// An expression in statement position (its value dropped).
    fn expr_stmt(&mut self, e: &Expr, indent: usize) -> String {
        match &e.kind {
            ExprKind::Branch { .. } | ExprKind::Switch { .. } => self.value(e, indent),
            // A statement needs no value, so a `Never` call stands bare.
            _ if never_call(e) => self.value_of(e, indent),
            _ => self.value(e, indent),
        }
    }

    fn let_stmt(&mut self, local: &Local, ty: &Ty, value: &Expr, indent: usize) -> String {
        // [rs-root-bundle] A struct made over a bundle of several roots is
        // stepped over that bundle only.
        let mut made = Vec::new();
        if self.handed_places_in(ty, &mut made, false) && made.len() > 1 {
            made.sort();
            self.f.tuple_made.insert(local.0.clone(), made);
        } else {
            self.f.tuple_made.remove(&local.0);
        }
        // [rs-path] A new binding of the name ends any handle it was.
        self.f.ref_handles.remove(&local.0);
        self.f.pos_lists.remove(&local.0);
        // [rs-pos-list] A list of positions is bound from the call that
        // answers it, rooted in that call's root argument; its elements are
        // resolved against the root at each use.
        if is_pos_list(ty) {
            return self.pos_list_let(local, ty, value, indent);
        }
        self.f.partials.remove(&local.0);
        // [rs-proj-partial] A local read after a change to one of its roots
        // is held as positions.
        self.f.resolved.remove(&local.0);
        if self.f.need_positions.contains(&local.0) {
            if let Some(code) = self.partial_let(local, ty, value, indent) {
                self.f.positioned.insert(local.0.clone());
                return code;
            }
            // A borrow read out of a position is a borrow of that root alone.
            if let ExprKind::Read { place, .. } = &peel_wrappers(value).kind {
                let at = match (self.f.partials.get(&place.root.0), place.steps.first()) {
                    (Some(part), Some(Step::Tuple(i))) => part.elems.contains_key(i),
                    (Some(part), Some(Step::Field(f))) => part.fields.contains_key(f),
                    _ => false,
                };
                if at {
                    self.f.resolved.insert(local.0.clone());
                    self.f.positioned.insert(local.0.clone());
                }
            }
            if self.f.spared.contains(&local.0) && !self.f.positioned.contains(&local.0) {
                self.f.unpositioned.insert(local.0.clone());
            }
        }
        let pad = Self::pad(indent);
        let n = rs_local(&local.0);
        self.f.views.remove(&n);
        // [rs-view] A writable field read off a view (a destructured
        // `Split`'s half) is a handle into the view's root.
        if let ExprKind::Read { place, .. } = &value.kind {
            if let [Step::Field(f)] = place.steps.as_slice() {
                let text = self.place_text(&Place { root: place.root.clone(), steps: Vec::new() }, indent).0;
                if self.f.views.get(&text).is_some_and(|v| v.fields.iter().any(|(x, _)| x == f)) {
                    let h = self.norm_handle(super::paths::Handle { root: text, steps: vec![super::paths::SStep::Field(f.clone())] });
                    self.bind_handle(&local.0, super::paths::HandleBinding::Total(h));
                    self.f.tys.insert(local.0.clone(), ty.clone());
                    return String::new();
                }
            }
        }
        self.f.tys.insert(local.0.clone(), ty.clone());
        // [rs-view] A view local (or an optional view, a list of views): the
        // root its positions resolve against.
        let mut view_pre = String::new();
        if self.s.view_in(ty).is_some() {
            let mut pre = Vec::new();
            if let Some(root) = self.view_root_of(value, indent, &mut pre) {
                self.bind_view(&n, ty, root);
            }
            view_pre = pre.iter().map(|l| format!("{pad}{l}\n")).collect();
        }
        if !view_pre.is_empty() {
            let rest = self.let_stmt_plain(local, ty, value, indent, &n);
            return format!("{view_pre}{rest}");
        }
        self.let_stmt_plain(local, ty, value, indent, &n)
    }

    fn let_stmt_plain(&mut self, local: &Local, ty: &Ty, value: &Expr, indent: usize, n: &str) -> String {
        let pad = Self::pad(indent);
        let n = n.to_string();
        // [rs-fn-field] A fn value a call answers, or a field holds, is an
        // `Arc<dyn Fn>`.
        let arc_fn = matches!(self.s.unalias(ty).strip_quals(), Ty::Fn { .. })
            && match &value.kind {
                ExprKind::Call { target: FnRef::Decl(id), .. } => !self.s.ast_fn(id).is_some_and(|f| f.intrinsic),
                ExprKind::Read { place, .. } => !place.steps.is_empty() || self.f.arc_fns.contains(&place.root.0),
                _ => false,
            };
        if arc_fn {
            self.f.arc_fns.insert(local.0.clone());
        } else {
            self.f.arc_fns.remove(&local.0);
        }
        // [effect-handle] A handle over a handler instance.
        let is_face = matches!(ty.strip_quals(), Ty::Named { name, .. } if self.s.symbols.effects.contains_key(name.as_str()));
        let handler_read = bare(value).filter(|r| {
            let t = self.f.tys.get(&r.0).cloned().unwrap_or_else(|| value.ty.clone());
            is_face && matches!(t.strip_quals(), Ty::Named { name, .. } if self.s.symbols.handlers.contains_key(name.as_str()))
        });
        if handler_read.is_some() || matches!(value.kind, ExprKind::Handle { .. }) {
            let code = self.handle(ty, value, indent);
            self.f.kinds.insert(local.0.clone(), Kind::Owned);
            return format!("{pad}let {n} = {code};\n");
        }
        // A handler instance several faces share sits behind an `Arc`.
        if self.f.handles.get(&local.0).copied().unwrap_or(0) > 1 {
            let code = self.value(value, indent);
            let stateful = self.handler_stateful(&value.ty);
            self.f.shared_inst.insert(local.0.clone());
            self.f.kinds.insert(local.0.clone(), Kind::Owned);
            return if stateful {
                format!("{pad}let {n} = std::sync::Arc::new(std::sync::Mutex::new({code}));\n")
            } else {
                format!("{pad}let {n} = std::sync::Arc::new({code});\n")
            };
        }
        // [rs-root-bundle] A read-only projection a closure handed a bundle
        // of several roots captures: its position, resolved in its root
        // there and here alike.
        let in_bundle = self.f.bundle_pos.get(&local.0).is_some_and(|rs| {
            let own = ty.roots_of();
            !own.is_empty() && own.iter().all(|r| matches!(r, Ty::ValueRef { path, at, .. } if rs.contains(path) && at.iter().all(|a| a.is_empty())))
        });
        if in_bundle && is_proj(ty) && !is_mut(ty) && !salvo_core::ir::build::refs::has_ref(ty) && !self.f.reassigned.contains(&local.0) {
            if let Some(m) = self.locator(value, indent).filter(|m| !m.opt) {
                let p = self.fresh("h");
                let pt_text = self.path_rust(&m.pt);
                let mut out: String = m.pre.iter().map(|l| format!("{pad}{l}\n")).collect();
                out.push_str(&format!("{pad}let {p}: {pt_text} = {};\n", m.code));
                let mut steps = m.prefix.steps.clone();
                steps.extend(self.steps_of_value(&m.pt, &p));
                self.bind_handle(&local.0, super::paths::HandleBinding::Total(super::paths::Handle { root: m.prefix.root, steps }));
                return out;
            }
        }
        // [rs-proj-held] A writable projection owned on some path: a position
        // or a value of its own, re-resolved at every use. Held inside
        // another value, it has no spelling.
        if holds_held_mixed(ty) || holds_held_mixed(&value.ty) {
            self.error(messages::rs_proj_held_shape("is held inside another value (a tag, a union's arm, a tuple or a container)"));
            return String::new();
        }
        if held_mixed(ty) {
            return self.held_let(local, ty, value, indent);
        }
        // [rs-elem-mut] A mutable handle on an element is its position, the
        // element re-rendered at every use [rs-loc].
        if salvo_core::ir::build::refs::has_ref(ty) {
            // [rs-slot-root] A call answering a position of a top-level
            // slot: the position, bound as a handle into its arguments' root.
            if self.top_position_call(value) {
                let saved = std::mem::replace(&mut self.f.top_pos_let, true);
                let code = self.value(value, indent);
                self.f.top_pos_let = saved;
                if let Some(root) = self.f.top_pos_root.take() {
                    let p = self.fresh("h");
                    let mut steps = root.steps.clone();
                    steps.push(super::paths::SStep::Dyn(super::paths::PStep::Index, p.clone()));
                    self.bind_handle(&local.0, super::paths::HandleBinding::Total(super::paths::Handle { root: root.root, steps }));
                    return format!("{pad}let {p}: usize = {code};\n");
                }
                // Refused where the call was rendered.
                return format!("{pad}let {n} = {code};\n");
            }
            // [rs-path] Another name for a handle: the same binding. A
            // position so shared is re-pointed by neither name: both would
            // move ([`Self::repoint_position`]).
            if let Some(r) = bare(value) {
                if let Some(b) = self.handle_of(&r.0) {
                    self.f.repointable.remove(&r.0);
                    self.bind_handle(&local.0, b);
                    return String::new();
                }
            }
            if let Some(m) = self.locator(value, indent) {
                let p = self.fresh("h");
                let pt_text = self.path_rust(&m.pt);
                let mut out: String = m.pre.iter().map(|l| format!("{pad}{l}\n")).collect();
                if m.opt {
                    out.push_str(&format!("{pad}let {p}: Option<{pt_text}> = {};\n", m.code));
                    self.bind_handle(&local.0, super::paths::HandleBinding::Optional { var: p, prefix: m.prefix, pt: m.pt });
                } else {
                    // [rs-loc] A position assigned whole later, read-only or
                    // writable, is re-pointed: its index moves
                    // ([`Self::repoint_position`]).
                    let repointed = self.f.reassigned.contains(&local.0) && !self.f.captured.contains(&local.0);
                    let m_ = if repointed { "mut " } else { "" };
                    out.push_str(&format!("{pad}let {m_}{p}: {pt_text} = {};\n", m.code));
                    if repointed {
                        self.f.repointable.insert(local.0.clone(), p.clone());
                    }
                    let mut steps = m.prefix.steps.clone();
                    steps.extend(self.steps_of_value(&m.pt, &p));
                    self.bind_handle(&local.0, super::paths::HandleBinding::Total(super::paths::Handle { root: m.prefix.root, steps }));
                }
                return out;
            }
        }
        // [place] [rs-elem-mut] A name bound to an element (`let h = a[i]`,
        // `let g = a[i].inner`) is that place: written through, it is its
        // position, each index evaluated (and checked) once, here.
        if let ExprKind::Read { place, consume, .. } = &value.kind {
            let l = &local.0;
            let writes = self.f.written_through.contains(l) || self.f.lent_mut.contains(l);
            let through_handle = matches!(self.handle_of(&place.root.0), Some(super::paths::HandleBinding::Total(_))) && !place.steps.is_empty();
            // A read under a handle never moves: the handle's storage is
            // another value's.
            let consume = *consume && !through_handle;
            if !consume && writes && (through_handle || place.steps.iter().any(|s| matches!(s, Step::Index(_)))) && !is_copy_ty(ty) {
                if self.f.reassigned.contains(l) || self.f.captured.contains(l) {
                    self.error(messages::rs_path_element_rebound(&n));
                } else if let Some(out) = self.bind_element(local, place, indent) {
                    return out;
                }
            }
        }
        // [rs-opt-borrow] Another name for a union of borrows: a copy of
        // it (`Option<&T>`, `Free_AB<&A, &B>` are `Copy`) — unless the name is
        // reassigned later, which stores an owned value of the IR type in it:
        // such a local owns its value from the start [rs-borrow-locals]
        // (ROADMAP §2d item 11: `let k = key` then `k = up(here)` was E0308).
        let reassigned = self.f.assigned.contains(&local.0);
        if bare(value).is_some() && !super::is_borrowed_union(ty) && reassigned {
            let st = self.storage_ty(value);
            if super::is_borrowed_union(&st) {
                // [rs-opt-borrow] A copy of `Mut` arms that is written
                // through would leave the writes behind.
                if self.f.narrowed_mut.contains(&local.0) && (is_mut_borrow_union(&st) || (bare(value).is_some_and(|r| self.f.lent_narrows.contains(&r.0)) && super::decls::ty_carries_mut(ty))) {
                    let src = bare(value).map(|r| rs_local(&r.0)).unwrap_or_default();
                    self.error(messages::rs_opt_borrow_mut_copy(&src));
                }
                let src = self.union_read(value, indent);
                let sarms: Vec<Ty> = st.value_arms().into_iter().cloned().collect();
                let code = self.own_borrowed_union(&src, &sarms, st.has_none_arm(), ty);
                self.f.kinds.insert(local.0.clone(), Kind::Owned);
                let annot = if self.annotatable(ty) { format!(": {}", self.ty(ty)) } else { String::new() };
                return format!("{pad}let mut {n}{annot} = {code};\n");
            }
        }
        if bare(value).is_some() && !super::is_borrowed_union(ty) && !reassigned {
            let st = self.storage_ty(value);
            if super::is_borrowed_union(&st) {
                let code = self.union_read(value, indent);
                if bare(value).is_some_and(|r| self.f.lent_narrows.contains(&r.0)) {
                    self.f.lent_narrows.insert(local.0.clone());
                }
                self.f.tys.insert(local.0.clone(), st);
                self.f.kinds.insert(local.0.clone(), Kind::Owned);
                return format!("{pad}let mut {n} = {code};\n");
            }
        }
        // [rs-borrow-locals] [proj-local] A local bound to a place it can
        // never own is a view of the place: a borrow of it, or, written
        // into (a writable view, or a view written through a `Mut` field
        // it holds), the place itself, rendered at each use [rs-loc], so a
        // read of the root between two writes borrows nothing.
        if let ExprKind::Held { value: inner, lent: true, composite: false } = &value.kind {
            if let ExprKind::Read { place, .. } = &inner.kind {
                if is_proj(ty) && !is_proj(&inner.ty) && !place.steps.is_empty() {
                    let l = &local.0;
                    let written = self.f.writes.contains(l) || self.f.lent_mut.contains(l) || self.f.written_through.contains(l);
                    if written && (is_mut_borrow(ty) || self.s.holds_mut_field(ty)) {
                        if self.f.reassigned.contains(l) || self.f.captured.contains(l) {
                            self.error(messages::rs_path_element_rebound(&n));
                        } else if let Some(out) = self.bind_element(local, place, indent) {
                            return out;
                        }
                    } else {
                        let code = self.borrow(inner, indent);
                        self.f.kinds.insert(local.0.clone(), Kind::Ref);
                        // A captured one is cloned into a kept closure:
                        // `&String`'s clone is the owned value.
                        let annot = if !is_mut_borrow(ty) && !self.f.captured.contains(l) && self.annotatable(ty) && !self.nested_proj(ty) { format!(": {}", self.ty(ty)) } else { String::new() };
                        return format!("{pad}let mut {n}{annot} = {code};\n");
                    }
                }
            }
        }
        // [rs-lent] A local assigned again holds a lent value as it is,
        // each value shortened to the local's lifetime.
        if self.f.lent_rebound.contains(&local.0) && !self.f.captured.contains(&local.0) && !is_mut(ty) {
            if let Some((code, lt)) = self.lent_rebound_value(value, indent) {
                self.f.tys.insert(local.0.clone(), lt);
                self.f.kinds.insert(local.0.clone(), Kind::Owned);
                return format!("{pad}let mut {n} = {code};\n");
            }
        }
        // [rs-lent] A call answering a lent result is held as it answers, as
        // a kept parameter of the type it lends is (`&A`, `Free_AB<&A, &B>`,
        // `&str`, a `Ref<'_, T>`): passed on as it is, copied where an owned
        // value is wanted.
        let call_value = match &value.kind {
            ExprKind::DropMut { value } => value.as_ref(),
            _ => value,
        };
        if let Some(inst) = self.lent_call_inst(call_value) {
            let l = &local.0;
            let written = self.f.lent_mut.contains(l) || self.f.writes.contains(l) || self.f.written_through.contains(l);
            let held = !is_proj(&inst) && !is_copy_ty(&inst) && !self.s.holds_proj(&inst) && !matches!(self.s.unalias(&inst).strip_quals(), Ty::Fn { .. });
            if held && !written && !self.f.assigned.contains(l) && !self.f.captured.contains(l) {
                if let Some((callee, source)) = self.f.lent_written.get(l).cloned() {
                    self.error(messages::rs_lent_written_source(&rs_local(l), &callee, &rs_local(&source)));
                }
                self.f.take_lent = true;
                let code = self.value(call_value, indent);
                self.f.take_lent = false;
                self.bind_kept_local(l, &inst);
                return format!("{pad}let mut {n} = {code};\n");
            }
        }
        // [rs-lent] Another name for a read-only lent value is the lent value
        // itself (`Ref` is `Copy`), held as it.
        if let Some(lt) = self.lent_storage(value).filter(|t| !is_mut(t)) {
            let l = &local.0;
            let written = self.f.lent_mut.contains(l) || self.f.writes.contains(l) || self.f.written_through.contains(l);
            if !is_mut(ty) && !written && !self.f.assigned.contains(l) && !self.f.captured.contains(l) {
                let inner = match &value.kind {
                    ExprKind::DropMut { value } | ExprKind::BorrowAs { value, .. } => value.as_ref(),
                    _ => value,
                };
                let code = self.raw(inner, indent);
                self.f.tys.insert(local.0.clone(), lt);
                self.f.kinds.insert(local.0.clone(), Kind::Owned);
                return format!("{pad}let mut {n} = {code};\n");
            }
        }
        // [rs-borrow-locals] A borrow-mode binding of a pure place, never
        // reassigned, mutated through, captured or consumed, is a borrow
        // of the place: the checker poisons it before any write the
        // borrow would outlive [fate-poison].
        if let Some(code) = self.borrow_local(local, ty, value, indent) {
            let k = if self.f.mut_alias.contains(&local.0) { Kind::RefMut } else { Kind::Ref };
            self.f.kinds.insert(local.0.clone(), k);
            return format!("{pad}let mut {n} = {code};\n");
        }
        // [rs-mut-field] A binding of a place holding a `Mut` field that
        // could not be bound as the place would be a copy of it: a write
        // into the field through either (the binding, the place, or a call
        // that writes it, which poisons nothing) would miss the other.
        if self.s.holds_mut_field(ty) && !is_proj(ty) && !fresh_value(value) && (self.f.writes.contains(&local.0) || read_roots(value).iter().any(|r| self.f.writes.contains(r))) {
            self.error(messages::rs_mut_field_copied_binding(&n));
        }
        let kind = if is_proj(ty) { if is_mut_borrow(ty) { Kind::RefMut } else { Kind::Ref } } else { Kind::Owned };
        // [rs-loop-temp] A borrow the binding keeps must not be of a
        // temporary: such an argument is bound first.
        let (pre, value) = self.hoist_borrowed_temps(value, indent);
        let value = &value;
        let code = self.value_into(value, ty, indent);
        if !pre.is_empty() {
            self.f.kinds.insert(local.0.clone(), kind);
            let annot = if self.annotatable(ty) { format!(": {}", self.ty(ty)) } else { String::new() };
            return format!("{pre}{pad}let mut {n}{annot} = {code};\n");
        }
        self.f.kinds.insert(local.0.clone(), kind);
        // [rs-repoint] A view split into several variables has no later
        // assignment left to infer its type from: said when it can be.
        let split = self.f.repoint.values().any(|x| x.names(&local.0));
        // [rs-str-borrow] An empty list of string projections says it is one,
        // so a `&String` stored in it (a `for` element, a named value) is
        // lent as the `&str` the list holds.
        // So does an empty list of borrows of a type variable, which a read
        // of its elements beside the type variable's own values would
        // otherwise make rustc infer as a list of the values (E0308).
        let empty_list_of = |elem: &dyn Fn(&Ty) -> bool| {
            matches!(&value.kind, ExprKind::Call { args, .. } if args.is_empty())
                && matches!(ty.strip_quals(), Ty::Named { name, args, .. } if name == "List" && args.len() == 1 && is_proj(&args[0]) && !is_mut_borrow(&args[0]) && elem(&args[0]) && args[0].value_arms().len() == 1 && !args[0].has_none_arm())
        };
        let empty_str_list = empty_list_of(&|e: &Ty| super::is_str(&e.strip_top_proj()));
        let empty_var_list = empty_list_of(&|e: &Ty| matches!(salvo_core::ir::build::refs::storage(e), Ty::Var(_)));
        let annot = if self.annotatable(ty) && (!self.nested_proj(ty) || (split && self.concrete(ty)) || empty_str_list || empty_var_list) { format!(": {}", self.ty(ty)) } else { String::new() };
        format!("{pad}let mut {n}{annot} = {code};\n")
    }

    /// [rs-loc] `local = value` where `local` holds a position a locator
    /// bound and owns alone (`let best = get(list, 0) ?: return None`,
    /// `repointable`), read-only or writable, and `value` is another
    /// position in the same sequence (a walk's element, `for x in list`, or
    /// a handle): the local is re-pointed, its index taking the other's
    /// (`__h3__ = __li4__;`); a narrowing of it (`best~2`, the same
    /// handle) follows, as the narrowing it is. `None` for any other shape
    /// (a captured local, one a `let` gave another name, a value of no
    /// known position), which is refused.
    fn repoint_position(&mut self, local: &str, value: &Expr, indent: usize) -> Option<String> {
        use super::paths::{HandleBinding, PStep, SStep};
        if !self.f.reassigned.contains(local) || self.f.captured.contains(local) {
            return None;
        }
        let Some(HandleBinding::Total(to)) = self.handle_of(local) else { return None };
        let (Some(SStep::Dyn(PStep::Index, var)), prefix) = (to.steps.last().cloned(), &to.steps[..to.steps.len().saturating_sub(1)]) else { return None };
        if self.f.repointable.get(local) != Some(&var) {
            return None;
        }
        let src = bare(peel_wrappers(value))?;
        let from = match (self.f.loc_index.get(&src.0).cloned(), self.handle_of(&src.0)) {
            (Some(h), _) | (None, Some(HandleBinding::Total(h))) => h,
            _ => return None,
        };
        let (Some(SStep::Dyn(PStep::Index, at)), from_prefix) = (from.steps.last().cloned(), &from.steps[..from.steps.len().saturating_sub(1)]) else { return None };
        if from.root != to.root || self.render_path(&from.root, from_prefix, false) != self.render_path(&to.root, prefix, false) {
            return None;
        }
        Some(format!("{}{var} = {at};\n", Self::pad(indent)))
    }

    /// [place] [rs-elem-mut] Binds `local` as the position of an element
    /// place: its root (or the handle its root is) and the steps, each index
    /// bound to a fresh `usize` and checked against its container here.
    fn bind_element(&mut self, local: &Local, place: &Place, indent: usize) -> Option<String> {
        let pad = Self::pad(indent);
        let mut h = match self.handle_of(&place.root.0) {
            Some(super::paths::HandleBinding::Total(h)) => h,
            Some(super::paths::HandleBinding::Optional { .. }) => return None,
            None => {
                let (root, _) = self.place_text(&Place { root: place.root.clone(), steps: Vec::new() }, indent);
                super::paths::Handle { root, steps: Vec::new() }
            }
        };
        let mut out = String::new();
        for st in &place.steps {
            match st {
                Step::Field(f) => h.steps.push(super::paths::SStep::Field(f.clone())),
                Step::Tuple(i) => h.steps.push(super::paths::SStep::Tuple(*i)),
                Step::Index(e) => {
                    let ix = self.index_code(e, indent);
                    let p = self.fresh("h");
                    let at = self.render_path(&h.root, &h.steps, false);
                    out.push_str(&format!("{pad}let {p}: usize = {{ let __i_ = {ix}; let _ = &{at}[__i_]; __i_.0 }};\n"));
                    h.steps.push(super::paths::SStep::Dyn(super::paths::PStep::Index, p));
                }
            }
        }
        self.bind_handle(&local.0, super::paths::HandleBinding::Total(h));
        Some(out)
    }

    /// Whether `t` names no type variable: its rendering is the value's.
    fn concrete(&self, t: &Ty) -> bool {
        !foreign_var(t, &HashSet::new()) && !self.f.generics.iter().any(|g| super::mentions_var(t, g))
    }

    fn borrow_local(&mut self, local: &Local, ty: &Ty, value: &Expr, indent: usize) -> Option<String> {
        // [rs-mut-field] A `Mut` struct bound as its plain type (`let
        // frozen: Bag = c`) is the same storage on Rust, so it can be the
        // place too, which a struct holding a `Mut` field needs.
        let value = match &value.kind {
            ExprKind::DropMut { value: inner } if self.s.holds_mut_field(ty) => inner.as_ref(),
            _ => value,
        };
        let ExprKind::Read { place, consume, .. } = &value.kind else { return None };
        // A consuming read of a borrowed root cannot move: it borrows too.
        if *consume && !matches!(self.f.kinds.get(&place.root.0), Some(Kind::Ref | Kind::RefMut)) {
            return None;
        }
        if is_proj(ty) || is_copy_ty(ty) || is_proj(&value.ty) || matches!(ty.strip_quals(), Ty::Fn { .. }) || self.s.holds_proj(ty) {
            return None;
        }
        let l = &local.0;
        // [struct-field-canbe-mut] A binding written into through a `Mut`
        // field it holds (`let u = t` then `u.p.hp = 1`, or `u` handed to a
        // writer) is the place, lent mutably: a copy would write a value of
        // its own.
        let writes_field = self.f.writes.contains(l) && self.s.holds_mut_field(ty);
        if writes_field {
            if self.f.reassigned.contains(l) || self.f.captured.contains(l) || self.f.consumed.contains(l) {
                return None;
            }
        } else if self.f.assigned.contains(l) || self.f.captured.contains(l) || self.f.consumed.contains(l) || self.f.lent_mut.contains(l) {
            return None;
        }
        if !place.steps.iter().all(|s| matches!(s, Step::Field(_) | Step::Tuple(_))) || self.f.loc.is_some() {
            return None;
        }
        match self.f.kinds.get(&place.root.0) {
            Some(Kind::Owned | Kind::RefMut | Kind::SelfField) => {}
            Some(Kind::Ref) if !writes_field => {}
            _ => return None,
        }
        if self.f.loc_index.contains_key(&place.root.0) {
            return None;
        }
        if writes_field {
            self.f.mut_alias.insert(l.clone());
        }
        if self.f.mut_alias.contains(l) {
            return Some(self.borrow_mut(value, indent));
        }
        Some(self.borrow(value, indent))
    }

    /// A container type over borrowed elements: its Rust type is the
    /// value's to say (a generic producer may hand back owned ones).
    fn nested_proj(&self, t: &Ty) -> bool {
        match t.strip_quals() {
            Ty::Named { args, .. } => args.iter().any(|a| self.s.holds_proj(a)),
            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => false,
            _ => false,
        }
    }

    /// The lent, non-place arguments of a call whose result keeps a borrow,
    /// as `let`s before it.
    fn hoist_borrowed_temps(&mut self, e: &Expr, indent: usize) -> (String, Expr) {
        let ExprKind::Call { target: FnRef::Decl(id), type_args, root_bindings, args, .. } = &e.kind else { return (String::new(), e.clone()) };
        if !self.s.holds_proj(&e.ty) {
            return (String::new(), e.clone());
        }
        let Some(f) = self.s.fn_decl(id) else { return (String::new(), e.clone()) };
        let mut pre = String::new();
        let mut new_args = Vec::new();
        for (i, a) in args.iter().enumerate() {
            let lent = f.params.get(i).is_some_and(|p| p.mode != PassMode::Moved && !is_copy_ty(&p.ty) && !matches!(p.ty.strip_quals(), Ty::Fn { .. }));
            let place = matches!(a.kind, ExprKind::Read { .. } | ExprKind::DropMut { .. } | ExprKind::FnValue(_) | ExprKind::Lambda { .. });
            // [rs-loop-temp] [iter-yield-proj] A view moved into the result
            // (an adaptor over `iter(List(…))`) keeps its own temporaries'
            // borrows: they are bound first too.
            let moved_view = !lent && f.params.get(i).is_some_and(|p| p.mode == PassMode::Moved) && matches!(a.kind, ExprKind::Call { .. }) && self.s.holds_proj(&a.ty);
            if moved_view {
                let (inner_pre, inner) = self.hoist_borrowed_temps(a, indent);
                pre.push_str(&inner_pre);
                new_args.push(inner);
                continue;
            }
            if lent && !place && !is_proj(&a.ty) {
                let t = self.fresh("tmp");
                let v = self.value(a, indent);
                // [rs-loop-temp] In a block expression's value the borrow may
                // outlive the block (`println(substr("hello", 1, 3) ?: "")`):
                // the temporary is an owner of the body, assigned here.
                if self.f.value_blocks > 0 && !self.f.owners.is_empty() {
                    if self.f.loop_keeps_outer {
                        self.error(messages::rs_loop_temp_loop_owner());
                    }
                    self.f.owners.last_mut().unwrap().push(t.clone());
                    pre.push_str(&format!("{}{t} = {v};\n", Self::pad(indent)));
                } else {
                    pre.push_str(&format!("{}let mut {t} = {v};\n", Self::pad(indent)));
                }
                self.f.kinds.insert(t.clone(), Kind::Owned);
                self.f.tys.insert(t.clone(), a.ty.clone());
                new_args.push(Expr { ty: a.ty.clone(), span: a.span, kind: ExprKind::Read { place: Place { root: Local(t), steps: Vec::new() }, consume: false, moved: false } });
            } else {
                new_args.push(a.clone());
            }
        }
        (pre, Expr { ty: e.ty.clone(), span: e.span, kind: ExprKind::Call { site: None, target: FnRef::Decl(id.clone()), type_args: type_args.clone(), root_bindings: root_bindings.clone(), args: new_args, moved: false } })
    }

    fn annotatable(&self, t: &Ty) -> bool {
        fn has_fn(t: &Ty) -> bool {
            match &*t.flat_view() {
                Ty::Fn { .. } => true,
                Ty::Qualified { base, .. } => has_fn(base),
                Ty::Inst { view, .. } => view.parts().iter().any(|a| has_fn(a)),
                Ty::Named { args, .. } | Ty::Tuple(args) => args.iter().any(has_fn),
                Ty::Array(e) => has_fn(e),
                Ty::Unknown | Ty::Any | Ty::Never => true,
                Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => false,
                _ => false,
            }
        }
        !has_fn(t)
    }

    fn handler_stateful(&self, t: &Ty) -> bool {
        match t.strip_quals() {
            Ty::Named { name, .. } => match self.s.impl_decl(name) {
                Some(h) if h.platform => !h.threadsafe,
                Some(h) => h.stateful,
                None => true,
            },
            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => true,
            _ => true,
        }
    }

    /// [effect-handle] [rs-handle] The face's handle over an instance.
    fn handle(&mut self, face: &Ty, value: &Expr, indent: usize) -> String {
        let inst = match &value.kind {
            ExprKind::Handle { instance } => instance.as_ref(),
            _ => value,
        };
        let face_path = match face.strip_quals() {
            Ty::Named { name, .. } => self.type_path(name),
            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => self.ty(face),
            _ => self.ty(face),
        };
        let inst_ty = bare(inst).and_then(|r| self.f.tys.get(&r.0).cloned()).unwrap_or_else(|| inst.ty.clone());
        let stateful = self.handler_stateful(&inst_ty);
        if let Some(r) = bare(inst) {
            if self.f.shared_inst.contains(&r.0) {
                let n = rs_local(&r.0);
                return if stateful { format!("{face_path}::share_locked({n}.clone())") } else { format!("{face_path}::share_shared({n}.clone())") };
            }
            let n = rs_local(&r.0);
            return if stateful { format!("{face_path}::locked({n})") } else { format!("{face_path}::shared({n})") };
        }
        let code = self.value(inst, indent);
        if stateful { format!("{face_path}::locked({code})") } else { format!("{face_path}::shared({code})") }
    }

    // ------------------------------------------------------------ places --

    /// The place's text and the kind of its root.
    pub(crate) fn place_text(&mut self, p: &Place, indent: usize) -> (String, Kind) {
        self.place_text_raw(p, indent)
    }

    fn place_text_raw(&mut self, p: &Place, indent: usize) -> (String, Kind) {
        // [rs-pos-list] A list of positions is walked by `for` or measured
        // by `size`; any other use is refused rather than left to rustc.
        if self.f.pos_lists.contains_key(&p.root.0) && !(self.f.pos_list_size && p.steps.is_empty()) {
            self.error(messages::rs_pos_list_unsupported("used here"));
        }
        // [rs-proj-partial] A tuple element or a struct's field held as a
        // position: read in its root (a constant reads as itself).
        let at_elem = match (self.f.partials.get(&p.root.0), p.steps.first()) {
            (Some(part), Some(Step::Tuple(i))) => part.elems.get(i).cloned().map(|r| (*i, r)),
            (Some(part), Some(Step::Field(f))) => part.fields.get(f).cloned(),
            _ => None,
        };
        if let Some((i, root)) = at_elem {
            {
                let mut out = match root {
                    Some(r) => format!("{}.{i}.of(&{r})", rs_local(&p.root.0)),
                    None => format!("{}.{i}.of(&[] as &[String])", rs_local(&p.root.0)),
                };
                for st in &p.steps[1..] {
                    match st {
                        Step::Field(f) => out = format!("{out}.{}", rs_ident(f)),
                        Step::Tuple(j) => out = format!("{out}.{j}"),
                        Step::Index(_) => self.error(messages::rs_proj_partial_unsupported("an element held as a position, indexed")),
                    }
                }
                return (out, if p.steps.len() == 1 { Kind::Ref } else { Kind::Elem });
            }
        }
        // [mod-use] A module's static, through its accessor.
        if !self.f.kinds.contains_key(&p.root.0) && self.s.statics.get(&self.module.path).is_some_and(|s| s.contains(&p.root.0)) {
            let mut out = format!("{}{}()", self.s.prefix(&self.module.path), rs_local(&p.root.0));
            for s in &p.steps {
                match s {
                    Step::Field(f) => {
                        out.push('.');
                        out.push_str(&rs_ident(f));
                    }
                    Step::Tuple(i) => out.push_str(&format!(".{i}")),
                    Step::Index(e) => {
                        let i = self.index_code(e, indent);
                        out.push_str(&format!("[{i}]"));
                    }
                }
            }
            return (out, Kind::Ref);
        }
        // [rs-path] A handle local: its container's root, walked along the path.
        if let Some(b) = self.f.ref_handles.get(&p.root.0).cloned() {
            match b {
                super::paths::HandleBinding::Total(h) => {
                    let mut steps = h.steps.clone();
                    for s in &p.steps {
                        steps.push(match s {
                            Step::Field(f) => super::paths::SStep::Field(f.clone()),
                            Step::Tuple(i) => super::paths::SStep::Tuple(*i),
                            Step::Index(e) => super::paths::SStep::Dyn(super::paths::PStep::Index, self.index_code(e, indent)),
                        });
                    }
                    let m = self.f.place_mut;
                    return (self.render_path(&h.root, &steps, m), Kind::Elem);
                }
                super::paths::HandleBinding::Optional { var, prefix, pt } => {
                    if !p.steps.is_empty() {
                        self.error(messages::rs_path_optional_handle_untested());
                    }
                    // [rs-path] Used as a value, an optional handle is the
                    // optional element: its path, walked if present.
                    let x = "__x_".to_string();
                    let mut steps = prefix.steps.clone();
                    steps.extend(self.steps_of_value(&pt, &x));
                    let m = self.f.place_mut;
                    let place = self.render_path(&prefix.root, &steps, m);
                    let r = if m { "&mut " } else { "&" };
                    return (format!("{var}.map(|{x}| {r}{place})"), Kind::Owned);
                }
            }
        }
        // [rs-view] A view's writable field: its position, at the root.
        if let Some(Step::Field(f)) = p.steps.first() {
            let text = rs_local(&p.root.0);
            // A view held in a view's field resolves through it.
            let through = |s: &Self, v: &super::views::ViewBinding| {
                let mut name = v.name.clone();
                for st in &p.steps {
                    let Step::Field(g) = st else { return false };
                    if s.s.struct_decl(&name).is_some_and(|d| d.fields.iter().any(|x| x.name == *g && super::views::writable_proj(&x.ty))) {
                        return true;
                    }
                    match s.s.view_field_struct(&name, g) {
                        Some(n) => name = n,
                        None => return false,
                    }
                }
                false
            };
            if self.f.views.get(&text).is_some_and(|v| v.fields.iter().any(|(x, _)| x == f) || through(self, v)) {
                let steps: Vec<super::paths::SStep> = p
                    .steps
                    .iter()
                    .map(|s| match s {
                        Step::Field(f) => super::paths::SStep::Field(f.clone()),
                        Step::Tuple(i) => super::paths::SStep::Tuple(*i),
                        Step::Index(e) => super::paths::SStep::Dyn(super::paths::PStep::Index, self.index_code(e, indent)),
                    })
                    .collect();
                let m = self.f.place_mut;
                return (self.render_path(&text, &steps, m), Kind::Elem);
            }
            // [rs-view] A view whose root this fn does not know (bound by a
            // `for`, a narrowing, a lambda's parameter): its positions have
            // nothing to resolve against.
            let unbound = self.f.tys.get(&p.root.0).and_then(|t| self.s.view_of(t)).is_some_and(|(name, _)| {
                self.s.struct_decl(&name).is_some_and(|d| d.fields.iter().any(|x| x.name == *f && super::views::writable_proj(&x.ty)))
            });
            if unbound {
                self.error(messages::rs_view_unsupported("a view's writable field read where the view's root is not known (a view bound by a `for`, a narrowing or a lambda)"));
            }
        }
        let kind = self.f.kinds.get(&p.root.0).copied().unwrap_or(Kind::Owned);
        let mut out = match kind {
            Kind::SelfField => format!("self.{}", rs_local(&p.root.0)),
            Kind::Elem => match self.f.elem.get(&p.root.0) {
                Some((a, Some(i))) => format!("{a}[{i}]"),
                Some((a, None)) => a.clone(),
                None => rs_local(&p.root.0),
            },
            _ => rs_local(&p.root.0),
        };
        for s in &p.steps {
            match s {
                Step::Field(f) => {
                    out.push('.');
                    out.push_str(&rs_ident(f));
                }
                Step::Tuple(i) => out.push_str(&format!(".{i}")),
                Step::Index(e) => {
                    let i = self.index_code(e, indent);
                    out.push_str(&format!("[{i}]"));
                }
            }
        }
        (out, kind)
    }

    /// The type stored at a place, when it can be told.
    fn place_ty(&self, p: &Place) -> Option<Ty> {
        let t = self.place_ty_raw(p)?;
        if super::body::foreign_var(&t, &self.f.generics) && !matches!(t, Ty::Var(_)) {
            return None;
        }
        Some(t)
    }

    /// The declared type at a place, type variables and all.
    fn place_ty_raw(&self, p: &Place) -> Option<Ty> {
        let mut t = self.f.tys.get(&p.root.0).cloned()?;
        for s in &p.steps {
            t = match (s, t.strip_quals()) {
                (Step::Field(f), Ty::Named { name, .. }) => self.s.struct_decl(name)?.fields.iter().find(|x| &x.name == f)?.ty.clone(),
                (Step::Tuple(i), Ty::Tuple(es)) => es.get(*i)?.clone(),
                (Step::Index(_), Ty::Named { args, .. }) => args.first()?.clone(),
                (Step::Index(_), Ty::Array(e)) => (**e).clone(),
                _ => return None,
            };
        }
        Some(t)
    }

    /// [rs-index-hoist] `place` with each index step that reads the place's
    /// root replaced by a read of a local, and the locals' values in order.
    fn hoist_root_indices(&mut self, place: &Place, indent: usize) -> (Place, Vec<(String, String)>) {
        let reads_root = |e: &Expr| {
            let mut hit = false;
            walk_expr(e, &mut |_| {}, &mut |x| {
                if let ExprKind::Read { place: p, .. } = &x.kind {
                    hit |= p.root == place.root;
                }
            });
            hit
        };
        if !place.steps.iter().any(|s| matches!(s, Step::Index(e) if reads_root(e))) {
            return (place.clone(), Vec::new());
        }
        // Up to the last index that reads the root: later ones keep their
        // place after the indexing before them.
        let last = place.steps.iter().rposition(|s| matches!(s, Step::Index(e) if reads_root(e))).unwrap_or(0);
        let mut hoisted = Vec::new();
        let mut steps = Vec::new();
        for (k, s) in place.steps.iter().enumerate() {
            match s {
                Step::Index(e) if k <= last => {
                    let n = self.fresh("ix");
                    let v = self.value(e, indent);
                    hoisted.push((rs_local(&n), v));
                    let read = ExprKind::Read { place: Place { root: Local(n), steps: Vec::new() }, consume: false, moved: false };
                    steps.push(Step::Index(Box::new(Expr { ty: e.ty.clone(), span: e.span, kind: read })));
                }
                other => steps.push(other.clone()),
            }
        }
        (Place { root: place.root.clone(), steps }, hoisted)
    }

    fn lvalue(&mut self, p: &Place, indent: usize) -> String {
        let saved = std::mem::replace(&mut self.f.place_mut, true);
        let (text, kind) = self.place_text(p, indent);
        self.f.place_mut = saved;
        // [proj-local] A read-only projection local assigned is re-pointed
        // (it holds a borrow or an owner's); only a writable one is a place
        // written through.
        if p.steps.is_empty() && kind == Kind::RefMut {
            return format!("*{text}");
        }
        if p.steps.is_empty() && kind == Kind::Ref && !self.f.tys.get(&p.root.0).is_some_and(|t| is_proj(t) && !is_mut_borrow(t)) {
            return format!("*{text}");
        }
        text
    }

    // ------------------------------------------------------- expressions --

    /// [rs-pick-handle] Whether a slot holds read-only projections only
    /// (`Mut P in xs`, `(Mut P in xs)?`), rendered `&T`: no handle, no
    /// mutable borrow.
    fn shared_proj_slot(&self, slot: &Ty) -> bool {
        let t = salvo_core::types::spread_union_quals(slot);
        let arms = t.value_arms();
        !arms.is_empty() && arms.iter().all(|a| is_proj(a) && !is_mut_borrow(a)) && !salvo_core::ir::build::refs::has_ref(slot)
    }

    /// [rs-pick-handle] A place (a handle local, a locator's answer) borrowed
    /// shared, or `None` where `e` is neither.
    fn place_shared(&mut self, e: &Expr, indent: usize) -> Option<String> {
        match &e.kind {
            ExprKind::DropMut { value } => self.place_shared(value, indent),
            ExprKind::Read { place, .. } if place.steps.is_empty() && !is_copy_ty(&e.ty) => match self.handle_of(&place.root.0) {
                Some(super::paths::HandleBinding::Total(h)) => Some(format!("&{}", self.render_path(&h.root, &h.steps, false))),
                _ => None,
            },
            ExprKind::Call { .. } | ExprKind::MemberCall { .. } | ExprKind::Branch { .. } => {
                let m = self.locator(e, indent)?;
                Some(self.materialize_as(m, &e.ty, false))
            }
            _ => None,
        }
    }

    /// The value of `e` for a slot of type `slot`: a borrow where the slot
    /// is a `proj` the value is not.
    pub fn value_into(&mut self, e: &Expr, slot: &Ty, indent: usize) -> String {
        // [option] A nested optional is spelled level by level (`Option<Option<T>>`): a `Some`
        // enters the slot's own payload, whatever the value's own type says (`Some None` is a
        // `None?` and fills an `Int??` as `Some(None)`), and the `None` value is the unit.
        if let (ExprKind::Present { value }, Some(p)) = (&e.kind, super::nested_payload(slot)) {
            let p = p.clone();
            let v = self.value_into(value, &p, indent);
            return format!("Some({v})");
        }
        if matches!(e.kind, ExprKind::MakeNone) && slot.strip_quals().is_none_ty() {
            return "()".to_string();
        }
        // What a read actually holds: the place's stored type.
        let ety = match &e.kind {
            ExprKind::Read { place, .. } => self.place_ty(place).filter(|t| !matches!(t, Ty::Var(_)) && !t.is_unknown()).map(|t| self.s.unalias(&t)).unwrap_or_else(|| e.ty.clone()),
            // A call answers its declaration's type, when that names no variable.
            ExprKind::Call { target: FnRef::Decl(id), .. } => match self.s.fn_decl(id) {
                Some(f) if !foreign_var(&f.ret, &HashSet::new()) && f.throws.is_none() => f.ret.clone(),
                _ => e.ty.clone(),
            },
            _ => e.ty.clone(),
        };
        // [rs-pick-handle] A place handed to a read-only projection's slot (a
        // pick whose default is another element, `get(xs, 5) ?: get(xs, 0)
        // ?: …`): borrowed shared, as the slot holds it, so reads of its
        // container beside it compile.
        if self.shared_proj_slot(slot) && salvo_core::ir::build::refs::has_ref(&e.ty) && slot.strip_quals().has_none_arm() == e.ty.strip_quals().has_none_arm() {
            if let Some(code) = self.place_shared(e, indent) {
                return code;
            }
        }
        // [type-none-unit] A `None`-typed expression into an *optional* slot
        // (`T?`, a union with both value arms and `None`): the value is
        // absent, but the expression may have an effect (`return ignore(_)`
        // for a `Str?`), so evaluate it, then yield the absent optional. Not
        // for a bare `None` slot (that is unit `()`, handled elsewhere), and
        // not for a plain `None`/`MakeNone`/`Unit` expression.
        if slot.strip_quals().has_none_arm()
            && !slot.strip_quals().value_arms().is_empty()
            && ety.is_none_ty()
            && !matches!(e.kind, ExprKind::MakeNone | ExprKind::Unit)
            && !matches!(e.ty, Ty::Never)
            && !diverges(e)
        {
            let v = self.expr_stmt(e, indent);
            return format!("{{ {v}; None }}");
        }
        // A present value into an optional slot.
        if slot.strip_quals().has_none_arm() && !ety.strip_quals().has_none_arm() && !e.ty.strip_quals().without_none().is_none_ty() && !matches!(ety, Ty::Never | Ty::Unknown) && !ety.is_none_ty() && !matches!(e.kind, ExprKind::MakeNone | ExprKind::Unreachable { .. }) && !diverges(e) {
            let inner = slot.strip_quals().without_none();
            let v = self.value_into(e, &inner, indent);
            return format!("Some({v})");
        }
        // [rs-proj-held] Into a writable projection owned on some path: a
        // position is the `Held`'s borrowed case, an owned value its own.
        // A call answering one: the `Held` it answers.
        if held_mixed(slot) && held_mixed(&e.ty) && matches!(e.kind, ExprKind::Call { .. }) {
            // A generic call joining one container's positions and named values at a
            // top-level slot: its arguments enter the `Held`, and so does its answer.
            if self.top_position_call(e) {
                // The callee is handed the `Held` as its variable: a fn value over the variable
                // would be handed it too, where its body reads a place.
                if let ExprKind::Call { target: FnRef::Decl(id), .. } = &e.kind {
                    let over_var = self.s.fn_decl(id).is_some_and(|f| {
                        f.params.iter().any(|p| {
                            let t = self.s.unalias(&p.ty);
                            matches!(t.strip_quals(), Ty::Fn { .. }) && f.type_params.iter().any(|tp| !tp.effect && super::rooted::mentions(&t, &tp.name))
                        })
                    });
                    if over_var {
                        self.error(messages::rs_proj_held_shape("is answered by a generic call that hands a fn value its places"));
                        return "unreachable!()".to_string();
                    }
                }
                let saved = self.f.held_call.replace(slot.clone());
                let code = self.value(e, indent);
                let unconsumed = self.f.held_call.is_some();
                self.f.held_call = saved;
                if unconsumed {
                    self.error(messages::rs_proj_held_shape("is answered by a generic call this backend makes at no `Held`"));
                    return "unreachable!()".to_string();
                }
                return format!("crate::seq::held_widen({code})");
            }
            let Some(m) = self.held_locator(e, indent) else {
                self.error(messages::rs_proj_held_shape("is answered by a call that names no container"));
                return "unreachable!()".to_string();
            };
            if !self.note_held_container(m.prefix.clone()) {
                self.error(messages::rs_proj_held_shape("is given a place of another container"));
            }
            return if m.pre.is_empty() { m.code } else { format!("{{ {} {} }}", m.pre.join(" "), m.code) };
        }
        // A held local moved on (`return p`): its `Held`, moved.
        if held_mixed(slot) && held_mixed(&e.ty) && matches!(e.kind, ExprKind::Read { .. }) {
            let held = bare(e).and_then(|r| self.handle_of(&r.0)).and_then(|b| match b {
                super::paths::HandleBinding::Total(h) => match h.steps.split_last() {
                    Some((super::paths::SStep::Held(_, var, names), rest)) => Some((super::paths::Handle { root: h.root.clone(), steps: rest.to_vec() }, var.clone(), names.clone())),
                    _ => None,
                },
                super::paths::HandleBinding::Optional { .. } => None,
            });
            let moved = self.f.held_answer || matches!(e.kind, ExprKind::Read { moved: true, .. });
            let Some((prefix, var, names)) = held.filter(|_| moved) else {
                self.error(messages::rs_proj_held_shape("is given to another holder while its name stays in use"));
                return "unreachable!()".to_string();
            };
            if !self.note_held_container(prefix) {
                self.error(messages::rs_proj_held_shape("is given a place of another container"));
            }
            if names.is_empty() {
                return var;
            }
            if !self.f.held_answer {
                self.error(messages::rs_proj_held_shape("is given to another holder while it names a value"));
                return "unreachable!()".to_string();
            }
            return self.held_names_owned(&var, &names);
        }
        if held_mixed(slot) && !held_mixed(&e.ty) && !matches!(e.kind, ExprKind::MakeNone) && !matches!(e.ty, Ty::Never) && !diverges(e) {
            if salvo_core::ir::build::refs::has_ref(&e.ty) || is_proj(&e.ty) {
                return match self.held_position(e, slot, indent) {
                    Some(code) => format!("crate::seq::Held::At({code})"),
                    None => {
                        self.error(messages::rs_proj_held_shape("is given a place of another container, or one no position names"));
                        "unreachable!()".to_string()
                    }
                };
            }
            // A named value the program goes on using: its index among the
            // names, the `Held` re-resolving it at each use (a copy would
            // leave a write behind).
            if let ExprKind::Read { consume: false, place, .. } = &e.kind {
                if !is_copy_ty(&e.ty) {
                    let Some(root) = held_name_root(slot, place) else {
                        self.error(messages::rs_proj_held_shape("is given a named value its type does not name"));
                        return "unreachable!()".to_string();
                    };
                    let (code, kind) = self.place_text(place, indent);
                    let lent = matches!(kind, Kind::Ref | Kind::RefMut);
                    let own = place.steps.is_empty() && !lent && !self.f.param_names.contains(&place.root.0);
                    let code = if place.steps.is_empty() && lent { format!("(*{code})") } else { code };
                    let k = match self.f.held_names.iter().position(|(r, _, _)| *r == root) {
                        Some(k) => k,
                        None => {
                            self.f.held_names.push((root, code, own));
                            self.f.held_names.len() - 1
                        }
                    };
                    return format!("crate::seq::Held::Name({k})");
                }
            }
            let v = self.value(e, indent);
            return format!("crate::seq::Held::Own({v})");
        }
        // [rs-proj-mixed] Into a projection owned on some path: a view is the
        // `Cow`'s borrowed case, an owned value its owned case.
        // [rs-proj-mixed] A `Cow` where a view is wanted: the `&T` it holds.
        if is_proj(slot) && !mixed_proj(slot) && !is_mut(slot) {
            if let Some(m) = mixed_source(e) {
                let v = self.value(m, indent);
                return format!("&*{v}");
            }
        }
        let inst_slot = super::decls::subst_ty(slot, &self.f.call_subst);
        // A call's own answer: what its declaration renders (a borrow where
        // its slot is bound to a value owned on some path).
        let decl_ret = match &e.kind {
            ExprKind::Call { target: FnRef::Decl(id), .. } => self.s.fn_decl(id).map(|f| f.ret.clone()).filter(|r| is_proj(r) && !mixed_proj(r) && !r.has_none_arm()),
            _ => None,
        };
        let answer = match &decl_ret {
            Some(r) => r,
            None if matches!(e.kind, ExprKind::Call { .. }) && !mixed_proj(&ety) => &ety,
            None => &e.ty,
        };
        if mixed_proj(&inst_slot) && !mixed_proj(answer) && !matches!(e.kind, ExprKind::MakeNone | ExprKind::Held { .. }) && !matches!(e.ty, Ty::Never) && !diverges(e) {
            // [rs-proj-mixed] A read-only projection naming a local of the
            // fn's own among its roots (`Str in (xs | d)`), answered: a
            // `&str` says not which root it borrows, so the local cannot be
            // moved into the answer.
            if is_proj(answer) && self.f.ret.as_ref().is_some_and(|r| r == slot) && self.names_own_local(answer) {
                // A join answered whole: each path enters the `Cow` as it
                // did when it was typed so, the named local its owned case.
                if matches!(e.kind, ExprKind::Branch { .. } | ExprKind::Switch { .. }) {
                    let retyped = retype_join(e, answer, slot);
                    return self.value(&retyped, indent);
                }
                self.error(messages::rs_proj_mixed_named_local());
                return "unreachable!()".to_string();
            }
            if is_proj(answer) {
                let v = self.value(e, indent);
                return format!("std::borrow::Cow::Borrowed({v})");
            }
            let v = self.cow_owned(e, indent);
            return format!("std::borrow::Cow::Owned({v})");
        }
        // [rs-proj-mixed] A named `Cow` the program goes on using, given to
        // another: the checker leaves the name where it is, so it is copied
        // (a borrowed case copies the reference).
        if mixed_proj(&inst_slot) && mixed_proj(answer) && matches!(e.kind, ExprKind::Read { moved: false, .. }) {
            let v = self.value(e, indent);
            if !v.ends_with(".clone()") {
                return format!("({v}).clone()");
            }
            return v;
        }
        if is_proj(slot) && !is_proj(&e.ty) && !matches!(e.kind, ExprKind::MakeNone) {
            return if is_mut(slot) { self.borrow_mut(e, indent) } else { self.borrow(e, indent) };
        }
        // [rs-proj-mixed] An owned optional or union named into a field of
        // borrowed arms (`Maybe { v: f }` for `v: (Str in a)?`) is lent arm
        // by arm: the field borrows the name.
        let lent = match &e.kind {
            ExprKind::Rewrap { value, .. } if matches!(value.kind, ExprKind::Read { .. }) => Some(value.as_ref()),
            ExprKind::Read { .. } => Some(e),
            _ => None,
        };
        if let Some(src) = lent {
            let sty = match &src.kind {
                ExprKind::Read { place, .. } => self.place_ty(place).filter(|t| !matches!(t, Ty::Var(_)) && !t.is_unknown()).map(|t| self.s.unalias(&t)).unwrap_or_else(|| src.ty.clone()),
                _ => src.ty.clone(),
            };
            if salvo_core::types::has_borrowed_arm(slot)
                && !salvo_core::types::has_borrowed_arm(&sty)
                && !is_proj(&sty)
                && !is_copy_ty(&sty)
                && matches!(sty.strip_quals().flat_union_form(), UnionForm::Arms(_))
                && !slot.strip_quals().value_arms().iter().any(|a| is_mut_borrow(a))
            {
                let code = self.borrow(src, indent);
                // [rs-union-convert] A re-wrap lends by the core's arm map,
                // turned round to one entry per arm of the slot.
                // Only a one-to-one map turns round: one source per arm.
                let saved = self.f.borrow_pairs.take();
                if let ExprKind::Rewrap { arms, from, .. } = &e.kind {
                    let to_arms = e.ty.strip_quals().value_arms().len();
                    let mut hit: Vec<usize> = arms.iter().flatten().copied().collect();
                    hit.sort_unstable();
                    hit.dedup();
                    let bijective = arms.len() == to_arms && hit.len() == to_arms && arms.iter().all(Option::is_some);
                    if bijective && to_arms == slot.strip_quals().value_arms().len() {
                        let pairs = (0..to_arms).map(|j| arms.iter().position(|a| *a == Some(j))).collect();
                        self.f.borrow_pairs = Some((salvo_core::types::read_value_arms(from), pairs));
                    }
                }
                let out = self.lend_union(&code, &sty, slot, false);
                self.f.borrow_pairs = saved;
                return out;
            }
        }
        self.value(e, indent)
    }

    /// [rs-proj-held] A local holding a writable projection owned on some
    /// path: `let mut __h_: crate::seq::Held<P, T> = …;`, bound as a handle
    /// whose last step is the `Held` (each use matches it, a position read
    /// in the container as it is then, or the value the local owns).
    fn held_let(&mut self, local: &Local, ty: &Ty, value: &Expr, indent: usize) -> String {
        let pad = Self::pad(indent);
        if self.f.reassigned.contains(&local.0) {
            self.error(messages::rs_proj_held_shape("is assigned whole"));
        } else if self.f.captured.contains(&local.0) {
            self.error(messages::rs_proj_held_shape("is captured by a lambda"));
        }
        // Another name for a held local: the same binding.
        if let Some(b) = bare(value).and_then(|r| self.handle_of(&r.0)) {
            self.bind_handle(&local.0, b);
            return String::new();
        }
        let Some(pt) = self.handle_path_ty(ty) else { return String::new() };
        let saved = self.f.held_prefix.take();
        let saved_names = std::mem::take(&mut self.f.held_names);
        let refused = self.s.errors.len();
        let code = self.value_into(value, ty, indent);
        let prefix = std::mem::replace(&mut self.f.held_prefix, saved);
        let names = std::mem::replace(&mut self.f.held_names, saved_names);
        if self.s.errors.len() > refused {
            return String::new();
        }
        let Some(prefix) = prefix.or_else(|| self.held_container(ty, &names, indent)) else {
            self.error(messages::rs_proj_held_shape("names no container"));
            return String::new();
        };
        let p = self.fresh("h");
        let pt_text = self.path_rust(&pt);
        let elem = self.ty(&salvo_core::ir::build::refs::storage(ty));
        let mut steps = prefix.steps.clone();
        steps.push(super::paths::SStep::Held(pt, p.clone(), names.into_iter().map(|(_, c, own)| (c, own)).collect()));
        self.bind_handle(&local.0, super::paths::HandleBinding::Total(super::paths::Handle { root: prefix.root, steps }));
        format!("{pad}let mut {p}: crate::seq::Held<{pt_text}, {elem}> = {code};\n")
    }

    /// [rs-proj-held] A writable projection owned on some path that no local
    /// holds, lent for this one use: `&mut (*match (Held…) { … })`, the
    /// `Held` a temporary of the statement.
    fn held_temp(&mut self, e: &Expr, mutable: bool, indent: usize) -> Option<String> {
        if !held_mixed(&e.ty) || bare(peel_wrappers(e)).is_some_and(|r| self.handle_of(&r.0).is_some()) {
            return None;
        }
        let pt = self.handle_path_ty(&e.ty)?;
        let saved = self.f.held_prefix.take();
        let saved_names = std::mem::take(&mut self.f.held_names);
        let code = self.value_into(e, &e.ty.clone(), indent);
        let prefix = std::mem::replace(&mut self.f.held_prefix, saved);
        let names = std::mem::replace(&mut self.f.held_names, saved_names);
        let Some(prefix) = prefix.or_else(|| self.held_container(&e.ty, &names, indent)) else {
            self.error(messages::rs_proj_held_shape("names no container"));
            return Some("unreachable!()".to_string());
        };
        let mut steps = prefix.steps.clone();
        steps.push(super::paths::SStep::Held(pt, format!("({code})"), names.into_iter().map(|(_, c, own)| (c, own)).collect()));
        let place = self.render_path(&prefix.root, &steps, mutable);
        Some(if mutable { format!("&mut {place}") } else { format!("&{place}") })
    }

    /// [rs-proj-held] A locator's answer `held`, a `Held` that may name
    /// values: each named local the fn owns is moved into it as it leaves
    /// (`Name(k)` becomes `Own` of it). Any other name (a parameter, a field
    /// path) outlives no answer as a value of its own: refused.
    fn held_names_owned(&mut self, held: &str, names: &[(String, bool)]) -> String {
        if names.iter().any(|(_, own)| !own) {
            self.error(messages::rs_proj_held_shape("is answered as a value the fn does not own"));
            return "unreachable!()".to_string();
        }
        let h = self.fresh("h");
        let arms: String = names.iter().enumerate().map(|(k, (code, _))| format!("crate::seq::Held::Name({k}) => crate::seq::Held::Own({code}), ")).collect();
        format!("match {held} {{ {arms}{h} => {h} }}")
    }

    /// [rs-proj-held] The container a writable projection owned on some path
    /// names, when no borrowed path of its value said (`let p: Mut P in
    /// (squad | None) = Mut P { … }`): its one place root that is none of
    /// the named values `names`.
    fn held_container(&mut self, ty: &Ty, names: &[(String, String, bool)], indent: usize) -> Option<super::paths::Handle> {
        let q = ty.claims().iter().find(|q| q.name == "ref").cloned()?;
        let [link] = q.links.as_slice() else { return None };
        let roots: Vec<&Ty> = salvo_core::types::link_roots(link).iter().filter(|r| !matches!(r, Ty::ValueRef { path, .. } if names.iter().any(|(n, _, _)| n == path || salvo_syntax::roots::root_head(n) == path))).collect();
        let [Ty::ValueRef { path, .. }] = roots.as_slice() else { return None };
        if path.contains('.') {
            return None;
        }
        let (root, _) = self.place_text(&Place { root: Local(path.clone()), steps: Vec::new() }, indent);
        Some(super::paths::Handle { root, steps: Vec::new() })
    }

    /// [rs-proj-held] A borrowed path's value entering a `Held`: its position
    /// in the container, which is recorded (every borrowed path of one value
    /// names the same).
    fn held_position(&mut self, e: &Expr, slot: &Ty, indent: usize) -> Option<String> {
        let pt = self.handle_path_ty(slot)?;
        let n = if pt.enum_name.is_some() || pt.generic.is_some() { 1 } else { pt.shapes[0].len() };
        let (prefix, code) = match bare(peel_wrappers(e)).and_then(|r| self.handle_of(&r.0)) {
            Some(super::paths::HandleBinding::Total(h)) if h.steps.len() >= n => {
                let k = h.steps.len() - n;
                let code = self.path_value(&h.steps[k..], &pt)?;
                (super::paths::Handle { root: h.root, steps: h.steps[..k].to_vec() }, code)
            }
            Some(_) => return None,
            // [rs-slot-root] A call answering a position of a top-level slot (`pick(p, q, c)`
            // given to another): the position, in its arguments' root.
            None if n == 1 && pt.enum_name.is_none() && pt.generic.is_none() && self.top_position_call(e) => {
                let saved = std::mem::replace(&mut self.f.top_pos_let, true);
                let saved_root = self.f.top_pos_root.take();
                let code = self.value(e, indent);
                self.f.top_pos_let = saved;
                let root = std::mem::replace(&mut self.f.top_pos_root, saved_root)?;
                let pos = self.path_value(&[super::paths::SStep::Dyn(super::paths::PStep::Index, code)], &pt)?;
                (root, pos)
            }
            None => {
                let m = self.locator(e, indent).filter(|m| !m.opt)?;
                if self.path_rust(&m.pt) != self.path_rust(&pt) {
                    return None;
                }
                let code = if m.pre.is_empty() { m.code } else { format!("{{ {} {} }}", m.pre.join(" "), m.code) };
                (m.prefix, code)
            }
        };
        self.note_held_container(prefix).then_some(code)
    }

    /// [rs-proj-held] Records the container a `Held` being built holds its
    /// positions in, or checks a later path names the same one (the same
    /// root, the same steps): positions of two containers never meet in one
    /// `Held`. Answers whether it is the same.
    fn note_held_container(&mut self, prefix: super::paths::Handle) -> bool {
        match self.f.held_prefix.clone() {
            Some(h) => h.root == prefix.root && h.steps.len() == prefix.steps.len() && self.strip_prefix(&h, &prefix).is_some_and(|rest| rest.is_empty()),
            None => {
                self.f.held_prefix = Some(prefix);
                true
            }
        }
    }

    /// [rs-proj-mixed] The owned value a `Cow::Owned` holds: a place the
    /// program goes on using (a named value, not moved) is copied, as the
    /// checker leaves it where it is.
    fn cow_owned(&mut self, e: &Expr, indent: usize) -> String {
        let v = self.value(e, indent);
        match &e.kind {
            ExprKind::Read { moved: false, .. } if !is_copy_ty(&e.ty) && !v.ends_with(".clone()") => format!("({v}).clone()"),
            _ => v,
        }
    }

    /// `&T` of `e`.
    pub fn borrow(&mut self, e: &Expr, indent: usize) -> String {
        if let ExprKind::DropMut { value } = &e.kind {
            return self.borrow(value, indent);
        }
        // [rs-proj-mixed] A `Cow` lent as the `&T` it holds.
        if let Some(m) = mixed_source(e) {
            let v = self.value(m, indent);
            return format!("&*{v}");
        }
        if !diverges(e) {
            if let Some(code) = self.held_temp(e, false, indent) {
                return code;
            }
        }
        if let Some(h) = self.f.bound_anchors.get(&(e as *const Expr as usize)).cloned() {
            return format!("&{}", self.render_path(&h.root, &h.steps, false));
        }
        if diverges(e) {
            return self.value(e, indent);
        }
        if let ExprKind::Read { place, .. } = &e.kind {
            if self.f.kinds.get(&place.root.0) == Some(&Kind::Elem) {
                let (text, _) = self.place_text(place, indent);
                return format!("&{text}");
            }
        }
        // [rs-pick-handle] An element picked out of a container and lent
        // for reading: a shared borrow, which other reads of the container
        // beside it (a second pick, a `size`) may share.
        if is_proj(&e.ty) && is_mut(&e.ty) && matches!(e.kind, ExprKind::Branch { .. }) {
            if let Some(m) = self.locator(e, indent) {
                return self.materialize_as(m, &e.ty, false);
            }
        }
        if is_proj(&e.ty) {
            let v = self.value(e, indent);
            // A borrowed local a kept closure captured is its clone there
            // (`Kind::Owned`): lent by reference.
            if let ExprKind::Read { place, .. } = &e.kind {
                if place.steps.is_empty() && !is_mut(&e.ty) && self.f.captured.contains(&place.root.0) && self.f.kinds.get(&place.root.0) == Some(&Kind::Owned) && self.f.tys.get(&place.root.0).is_some_and(|t| is_proj(t) && !is_mut(t)) {
                    return format!("&{v}");
                }
            }
            return if is_mut(&e.ty) { format!("&*{v}") } else { v };
        }
        // A branch's value borrowed: each arm's tail borrowed where it stands.
        if matches!(e.kind, ExprKind::Branch { .. } | ExprKind::Switch { .. }) && !is_copy_ty(&e.ty) && tails_lendable(e) {
            let (tmp, errs, failed) = (self.f.tmp, self.s.errors.len(), self.f.borrow_tail_failed);
            self.f.borrow_tail = Some(false);
            self.f.borrow_tail_failed = false;
            let v = self.value(e, indent);
            self.f.borrow_tail = None;
            if !std::mem::replace(&mut self.f.borrow_tail_failed, failed) {
                return v;
            }
            self.f.tmp = tmp;
            self.s.errors.truncate(errs);
            let v = self.value(e, indent);
            return format!("&{v}");
        }
        // [rs-opt-borrow] A union of borrows lent as the owned union its IR
        // type is (a generic slot, `&Free_AB<T, S>`): a copy of it, lent.
        if let (Some(st), Some(r)) = (self.stored_borrowed(e), bare(e)) {
            let text = rs_local(&r.0);
            let sarms: Vec<Ty> = st.value_arms().into_iter().cloned().collect();
            let v = self.own_borrowed_union(&text, &sarms, st.has_none_arm(), &e.ty);
            return format!("&{v}");
        }
        if let ExprKind::Read { place, .. } = &e.kind {
            let (text, kind) = self.place_text(place, indent);
            if place.steps.is_empty() {
                return match kind {
                    Kind::Ref => text,
                    Kind::RefMut => format!("&*{text}"),
                    _ => format!("&{text}"),
                };
            }
            return format!("&{text}");
        }
        let v = self.value(e, indent);
        format!("&{v}")
    }

    /// `&mut T` of `e`.
    pub fn borrow_mut(&mut self, e: &Expr, indent: usize) -> String {
        if let ExprKind::DropMut { value } = &e.kind {
            return self.borrow_mut(value, indent);
        }
        if diverges(e) {
            return self.value(e, indent);
        }
        if let Some(code) = self.held_temp(e, true, indent) {
            return code;
        }
        // [rs-union-enum] A borrow of an enum read as that enum is the borrow itself.
        if let ExprKind::BorrowAs { value, .. } = &e.kind {
            if self.same_enum_borrowed(&self.storage_ty(value), &e.ty) {
                return self.borrow_mut(value, indent);
            }
        }
        // [rs-opt-borrow] A union of borrows cannot be lent mutably as the
        // owned union its IR type is: a copy would leave the writes behind.
        if let Some(r) = self.stored_borrowed(e).and(bare(e)) {
            let n = rs_local(&r.0);
            self.error(messages::rs_opt_borrow_mut_copy(&n));
            return format!("&mut {n}");
        }
        // [rs-narrow-mut] A branch's value lent mutably (`add(xs!, 3)`): each
        // arm's tail is the storage reached `&mut`, never a clone of it.
        if matches!(e.kind, ExprKind::Branch { .. } | ExprKind::Switch { .. }) && !is_copy_ty(&e.ty) && tails_lendable(e) {
            let mut narrows: Vec<(String, String)> = Vec::new();
            walk_expr(e, &mut |st| {
                if let Stmt::Narrow { local, from, .. } = st {
                    narrows.push((local.0.clone(), from.root.0.clone()));
                }
            }, &mut |_| {});
            for (l, from) in narrows {
                self.f.lent_mut.insert(l);
                self.f.mut_alias.insert(from);
            }
            let (tmp, errs, failed) = (self.f.tmp, self.s.errors.len(), self.f.borrow_tail_failed);
            self.f.borrow_tail = Some(true);
            self.f.borrow_tail_failed = false;
            let v = self.value(e, indent);
            self.f.borrow_tail = None;
            if !std::mem::replace(&mut self.f.borrow_tail_failed, failed) {
                return v;
            }
            self.f.tmp = tmp;
            self.s.errors.truncate(errs);
            self.error(messages::rs_narrow_mut_mutable_temporary());
            return self.value(e, indent);
        }
        if let ExprKind::Read { place, .. } = &e.kind {
            // [rs-mut-field] A value holding a `Mut` field lent mutably (to a
            // fn that writes into the field) from a local bound as a shared
            // borrow: no `&mut` reaches it.
            if self.handle_of(&place.root.0).is_none() && matches!(self.f.kinds.get(&place.root.0), Some(Kind::Ref)) && self.s.holds_mut_field(&e.ty) {
                self.error(messages::rs_mut_field_shared_borrow(&rs_local(&place.root.0)));
            }
            let saved = std::mem::replace(&mut self.f.place_mut, true);
            let (text, kind) = self.place_text(place, indent);
            self.f.place_mut = saved;
            if place.steps.is_empty() {
                // [rs-canbe-proj] A handle into a read-only list parameter
                // lent mutably (an element handed to `f: (x: Mut T)`): the
                // list is a `&Vec`, so its element cannot be lent `&mut`.
                if let Some(super::paths::HandleBinding::Total(h) | super::paths::HandleBinding::Optional { prefix: h, .. }) = self.handle_of(&place.root.0) {
                    if self.f.kinds.get(&h.root) == Some(&Kind::Ref) && text.starts_with(&format!("{}[", rs_local(&h.root))) {
                        self.error(messages::rs_canbe_proj_elem_written(&h.root));
                    }
                }
                return match kind {
                    Kind::Ref | Kind::RefMut => format!("&mut *{text}"),
                    _ => format!("&mut {text}"),
                };
            }
            return format!("&mut {text}");
        }
        if is_proj(&e.ty) {
            return self.value(e, indent);
        }
        let v = self.value(e, indent);
        format!("&mut {v}")
    }

    /// `e` as written, for a method receiver or an intrinsic's argument
    /// that borrows natively.
    pub fn raw(&mut self, e: &Expr, indent: usize) -> String {
        if let ExprKind::DropMut { value } = &e.kind {
            return self.raw(value, indent);
        }
        if let Some(h) = self.f.bound_anchors.get(&(e as *const Expr as usize)).cloned() {
            return format!("&{}", self.render_path(&h.root, &h.steps, false));
        }
        if is_copy_ty(&e.ty) {
            return self.value(e, indent);
        }
        if let ExprKind::Read { place, .. } = &e.kind {
            return self.place_text(place, indent).0;
        }
        self.value(e, indent)
    }

    /// An owned value of `e`'s type (a reference, for a `proj` type).
    pub fn value(&mut self, e: &Expr, indent: usize) -> String {
        // [union-arm-reading] An arm reading is its value here (a one-arm value is its payload).
        // [rs-never-call] `{ exit(9); unreachable!() }` has every type, which
        // the bare call (`()` to Rust) does not.
        if never_call(e) {
            let call = self.value_of(e, indent);
            return format!("{{ {call}; unreachable!() }}");
        }
        self.value_of(e, indent)
    }

    /// `value` without the [rs-never-call] wrapping.
    fn value_of(&mut self, e: &Expr, indent: usize) -> String {
        match &e.kind {
            // [error-trace-store] [rs-trace-hidden-field] A rebuilt `Err` holds the trace of the `Result` it was cut from.
            ExprKind::CarryTrace { value, source } => {
                let built = self.value(value, indent);
                let trace = self.trace_of(source, indent);
                format!("({built}).with_trace_({trace})")
            }
            // [error-trace-returned] [rs-trace-returned] A failing `Result` leaves with the element added.
            ExprKind::Returned { value, site } => {
                self.s.needs_trace = true;
                let built = self.value(value, indent);
                format!("({built}).returned_({})", Self::element_lit(site))
            }
            ExprKind::Int(v) => match e.ty.strip_quals() {
                Ty::Named { name, .. } if name == "Long" => format!("{v}i64"),
                Ty::Named { name, .. } if name == "Byte" => format!("{v}u8"),
                Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => format!("{v}i32"),
                _ => format!("{v}i32"),
            },
            ExprKind::Long(v) => format!("{v}i64"),
            ExprKind::Float(v) => format!("{v:?}f32"),
            ExprKind::Double(v) => format!("{v:?}f64"),
            ExprKind::Bool(v) => v.to_string(),
            ExprKind::Char(c) => format!("'{}'", escape_char(*c)),
            ExprKind::Str(s) => format!("String::from(\"{}\")", escape_string(s)),
            ExprKind::Unit => "()".to_string(),
            ExprKind::MakeNone => "None".to_string(),
            ExprKind::Read { place, consume, .. } => {
                // [rs-proj-partial] A local held as positions is read by
                // narrowing it; whole, it would need its roots alongside.
                if place.steps.is_empty() && self.f.partials.contains_key(&place.root.0) {
                    self.error(messages::rs_proj_partial_unsupported("a value held as positions, used whole (it is read by narrowing it or by reading its elements)"));
                }
                let saved = std::mem::replace(&mut self.f.place_mut, is_proj(&e.ty) && is_mut_borrow(&e.ty));
                let (text, kind) = self.place_text(place, indent);
                self.f.place_mut = saved;
                let bare = place.steps.is_empty();
                if is_copy_ty(&e.ty) {
                    // A scalar stored as a borrow (a `T in _` field at `T = Int`).
                    let stored_ref = !bare && self.place_ty_raw(place).is_some_and(|t| is_proj(&t));
                    return if (bare && matches!(kind, Kind::Ref | Kind::RefMut)) || stored_ref { format!("*{text}") } else { text };
                }
                if is_proj(&e.ty) {
                    if kind == Kind::Elem {
                        return if is_mut_borrow(&e.ty) { format!("&mut {text}") } else { format!("&{text}") };
                    }
                    return if bare && kind == Kind::RefMut { format!("&mut *{text}") } else { text };
                }
                if matches!(self.s.unalias(&e.ty).strip_quals(), Ty::Fn { .. }) {
                    // An owned callback moves; a stored one is a shared `Arc`.
                    return if bare && kind == Kind::Owned { text } else if bare && kind == Kind::RefMut { text } else { format!("{text}.clone()") };
                }
                if let Some(lt) = self.lent_storage(e).filter(|_| bare) {
                    // [rs-lent] A lent value read where an owned one is
                    // wanted: its copy, as `copy` makes; where its lent form
                    // is, itself.
                    if self.f.take_lent && !is_mut(&lt) {
                        text
                    } else {
                        self.own_lent(&text, &lt, &place.root.0, false)
                    }
                } else if (*consume || self.uncloneable(&e.ty)) && kind == Kind::Owned && !self.through_ref(place) && !self.out_of_boxed_record(place) {
                    text
                } else if *consume && kind == Kind::SelfField && bare {
                    // [state-take] a state field handed over, refilled before use.
                    format!("std::mem::take(&mut {text})")
                } else if super::is_str(&e.ty) && ((bare && kind == Kind::Ref) || (!bare && self.place_ty_raw(place).is_some_and(|t| is_proj(&t)))) {
                    // [rs-str-borrow] A borrowed string is a `&str`.
                    format!("{text}.to_string()")
                } else if let Some(st) = self.stored_borrowed(e) {
                    // [rs-opt-borrow] A union of borrows read as the owned
                    // union its IR type is (a consuming position, a block's
                    // value): copied arm by arm. A copy of a `Mut` arm is
                    // refused: a write through it would not reach the
                    // original, which Kotlin's shares.
                    if super::decls::ty_carries_mut(&e.ty) {
                        self.error(messages::rs_opt_borrow_mut_copy(&rs_local(&place.root.0)));
                    }
                    let sarms: Vec<Ty> = st.value_arms().into_iter().cloned().collect();
                    // [rs-lent] A mixed value's lent form keeps its arms in
                    // place: each owned arm copied, each borrow passed on.
                    let ta: Vec<Ty> = e.ty.strip_quals().value_arms().into_iter().cloned().collect();
                    let in_place = ta.len() == sarms.len() && ta.iter().zip(&sarms).all(|(t, x)| alike(&Self::unlent(x), t));
                    if in_place && sarms.len() >= 2 && !st.has_none_arm() && !e.ty.has_none_arm() {
                        let n = sarms.len();
                        let mut arms: Vec<String> = Vec::new();
                        for (i, t) in ta.iter().enumerate() {
                            let val = if is_proj(t) || is_copy_ty(t) {
                                "__v_".to_string()
                            } else if super::is_lent(&sarms[i]) {
                                self.own_lent("__v_", &sarms[i], &place.root.0, false)
                            } else if super::is_str(t) {
                                "__v_.to_string()".to_string()
                            } else {
                                "(*__v_).clone()".to_string()
                            };
                            let u = self.arm_pat(&st, n, i, "__v_");
                            let w = self.arm_built_from(&e.ty, n, i, &val, self.traced_arm(&st, i));
                            arms.push(format!("{u} => {w}"));
                        }
                        return format!("match {text} {{ {} }}", arms.join(", "));
                    }
                    self.own_borrowed_union(&text, &sarms, st.has_none_arm(), &e.ty)
                } else {
                    format!("{text}.clone()")
                }
            }
            ExprKind::Call { target, type_args, args, .. } => {
                // [rs-iter-place] An iterator's element lent to a writer.
                if let FnRef::Decl(id) = target {
                    let writes = |i: usize| self.s.fn_decl(id).is_some_and(|f| f.params.get(i).is_some_and(|p| p.mode == PassMode::LentMut));
                    if args.iter().enumerate().any(|(i, a)| matches!(&peel_wrappers(a).kind, ExprKind::Read { place, .. } if self.f.iter_places.contains(&place.root.0)) && writes(i)) {
                        self.error(messages::rs_iter_place_unsupported());
                    }
                }
                // [rs-lent] The arguments are wanted as their slots say.
                let take = std::mem::take(&mut self.f.take_lent);
                self.f.call_take_lent = take;
                let code = self.call(e, target, type_args, args, indent);
                self.f.take_lent = take;
                self.grown_result(code, e, target, type_args, args)
            }
            ExprKind::MemberCall { instance, member, args, type_args, .. } => {
                let inst = self.raw(instance, indent);
                let Some(m) = self.member_decl(member) else {
                    self.error(messages::rs_ir_unknown_member());
                    return "()".to_string();
                };
                // [rs-generic-proj] As at a fn call, over the member's own
                // type parameters.
                let sig = super::generic_proj::CalleeSig { type_params: &m.type_params, params: &m.params, implicit_params: m.implicit_params, ret: &m.ret, slotted: self.s.slotted.of_member(member, m), handed: Vec::new() };
                // A member with type parameters of its own is refused at its
                // declaration (`effect-member-generics`); the call's own
                // refusal is §7's.
                if let Some((var, ty, why)) = self.s.keeps_fn_over_call(&sig, type_args, &self.f.own_proj) {
                    self.error(messages::rs_generic_proj_shape(&m.name, &var, &ty.to_string(), why));
                }
                // [rs-path] A lending member used as a value: its path, walked once.
                if self.s.interface_by_id(&member.interface).is_some_and(|i| self.s.member_lends_mut(i, m)) {
                    if let Some(loc) = self.locator(e, indent) {
                        return self.materialize(loc, &e.ty);
                    }
                    self.error(messages::rs_path_lending_member_not_place());
                }
                // [rs-host-abi] [rs-pos-list] A member's handler may be host
                // code, and no member takes a list of positions yet.
                if args.iter().any(|a| is_pos_list(&a.ty)) {
                    self.error(messages::rs_pos_list_unsupported("passed to an effect member"));
                }
                let ps = self.s.unalias_params(&m.params);
                // [rs-lent] A lent slot over the effect's variables is lent
                // at the instance's arguments (`Measure<A, B>`'s `T | S`
                // is `Free_AB<&A, &B>`), as a generic fn's is at its call.
                let saved_subst = std::mem::take(&mut self.f.call_subst);
                if let (Some(i), Ty::Named { args: targs, .. }) = (self.s.interface_by_id(&member.interface), instance.ty.strip_quals()) {
                    if i.type_params.len() == targs.len() {
                        self.f.call_subst = i.type_params.iter().map(|t| t.name.clone()).zip(targs.iter().cloned()).collect();
                    }
                }
                let a = self.args(&ps, args, FnPos::DynParam, indent);
                self.f.call_subst = saved_subst;
                format!("{inst}.{}({})", member_ident(&m.emitted_name), a.join(", "))
            }
            ExprKind::Op { op, args } => self.op(e, *op, args, indent),
            ExprKind::HandlerCall { instance, member, args, .. } => self.handler_call(instance, member, args, indent),
            ExprKind::Construct { fields } => self.construct(e, fields, indent),
            ExprKind::MakeUnion { arm, value, .. } => {
                let spell = std::mem::take(&mut self.f.spell_enum_args);
                let arms: Vec<Ty> = e.ty.strip_quals().value_arms().into_iter().cloned().collect();
                let at = arms.get(*arm).cloned().unwrap_or(Ty::Unknown);
                // [rs-proj-named] A value held by a read-only projection arm
                // is held as that arm: a named string lent as a `&str`.
                // [rs-mut-field] An owned arm built from a place holding `Mut`
                // (`Good ps` over `ps: Mut List<Mut P>`, `W a` over `a: Mut A`)
                // shares it on Kotlin; on Rust the arm would be a copy, and a
                // write through either would miss the other.
                // A local read only here, once, is no other name for the arm;
                // a parameter is the caller's.
                if !is_proj(&at) && !super::is_lent(&at) && super::decls::ty_carries_mut(&value.ty) && !fresh_value(value) {
                    let roots = read_roots(value);
                    if roots.iter().any(|r| self.f.param_names.contains(r) || self.f.read_counts.get(r).is_none_or(|n| *n > 1)) {
                        let place = roots.first().map(|r| rs_local(r)).unwrap_or_default();
                        self.error(messages::rs_mut_field_copied_union(&place));
                    }
                }
                let v = match &value.kind {
                    ExprKind::Held { value: inner, .. } if is_proj(&at) && !is_mut_borrow(&at) && !is_proj(&value.ty) => self.held(inner, &at, indent),
                    // [rs-proj-named] A read-only projection (an `is` binder of a kept parameter) built
                    // into an owned arm: the arm holds its own copy, as a lent parameter's does.
                    ExprKind::Read { .. }
                        if is_proj(&value.ty) && !is_mut_borrow(&value.ty) && !is_proj(&at) && !is_copy_ty(&at) && !super::decls::ty_carries_mut(&at) && value.ty.strip_quals() == at.strip_quals() && !self.uncloneable(&at) =>
                    {
                        let v = self.value(value, indent);
                        format!("({v}).clone()")
                    }
                    // [rs-fn-arm] A fn value held in an arm is the `Arc<dyn Fn>` the enum stores.
                    _ if matches!(self.s.unalias(at.untag()).strip_quals(), Ty::Fn { .. }) => {
                        let stored = self.fn_arg(value, at.untag(), FnPos::Stored, indent);
                        let slot = self.fn_ty(at.untag(), FnPos::Stored);
                        format!("({stored} as {slot})")
                    }
                    _ => self.value_into(value, &at, indent),
                };
                let wrapped = if arms.len() >= 2 {
                    self.f.spell_enum_args = spell;
                    self.arm_built(&e.ty, arms.len(), *arm, &v)
                } else {
                    v
                };
                if e.ty.strip_quals().has_none_arm() { format!("Some({wrapped})") } else { wrapped }
            }
            ExprKind::Rewrap { from, value, arms, inner } => {
                // [rs-union-convert] A `None` re-wrapped is the target's
                // `None`: the reshape's `match None { Some(__v) => … }`
                // leaves rustc nothing to infer the payload from (E0282).
                if matches!(value.kind, ExprKind::MakeNone) && e.ty.strip_quals().has_none_arm() {
                    return "None".to_string();
                }
                // [rs-union-enum] [rs-lent] An enum borrowed as itself is a borrow of it.
                let same_enum = is_proj(&e.ty)
                    && self.s.enums.of_ty(&e.ty).zip(self.s.enums.of_ty(from)).is_some_and(|((k, _, tv), (fk, _, fv))| k == fk && tv.has_none_arm() == fv.has_none_arm())
                    && arms.iter().enumerate().all(|(i, j)| *j == Some(i))
                    && inner.iter().all(Option::is_none);
                if same_enum {
                    let st = self.storage_ty(value);
                    return if is_proj(&st) { self.value(value, indent) } else { self.borrow(value, indent) };
                }
                let v = self.value(value, indent);
                self.convert_union_inner(&v, from, &e.ty, false, Some(arms), Some(inner))
            }
            // [col-slice] A writable view a call answers, given up for
            // reading (a slice handed to a read-only `It`): borrowed shared,
            // so the view's type and a closure reading its root beside it
            // agree with the call.
            ExprKind::DropMut { value } if matches!(value.kind, ExprKind::Call { .. }) && is_proj(&value.ty) && is_mut(&value.ty) && matches!(value.ty.strip_quals(), Ty::Array(_)) => match self.locator(value, indent) {
                Some(m) => self.materialize_as(m, &e.ty, false),
                None => self.value(value, indent),
            },
            ExprKind::DropMut { value } => self.value(value, indent),
            // [var-drop-assign] `Mut` erases on this backend.
            ExprKind::IntoMut { value } => self.value(value, indent),
            // [union-arm-reading] Rewritten into narrowings and constructions before emission
            // (`salvo_backend::arms::arm_nodes_as_narrowings`): one reaching here would be spelled
            // as the value under it, the wrong arm reading.
            ExprKind::UnwrapArm { .. } | ExprKind::WrapArm { .. } => unreachable!("an arm node reached the Rust emitter"),
            ExprKind::Held { value, .. } => self.held(value, &e.ty, indent),
            // [rs-opt-borrow] Outside an argument slot (which lends it, see
            // `lend_value`): the union of borrows of what it reads.
            ExprKind::BorrowAs { value, arms } => {
                let st = self.storage_ty(value);
                let to = super::borrowed_arms(&e.ty, false);
                if st == to || self.same_enum_borrowed(&st, &e.ty) {
                    return self.union_read(value, indent);
                }
                let v = self.union_read(value, indent);
                // Set once the value is rendered, so only this lend takes it.
                let saved = self.f.borrow_pairs.replace((salvo_core::types::read_value_arms(&value.ty), arms.iter().map(|a| a.from_arm).collect()));
                let out = self.lend_union(&format!("&({v})"), &st, &to, false);
                self.f.borrow_pairs = saved;
                out
            }
            ExprKind::Present { value } => {
                // [option] `Some None` of a `None?`: the payload is the unit.
                if super::unit_payload(&e.ty) {
                    let v = if matches!(value.kind, ExprKind::MakeNone) { "()".to_string() } else { self.value(value, indent) };
                    return format!("Some({v})");
                }
                let inner = e.ty.strip_quals().without_none();
                let v = self.value_into(value, &inner, indent);
                format!("Some({v})")
            }
            ExprKind::Widen { value } => {
                let v = self.value(value, indent);
                let t = self.ty(&e.ty);
                format!("(({v}) as {t})")
            }
            ExprKind::Tuple(es) => {
                let mut a = Vec::new();
                let elems: Vec<Ty> = match e.ty.strip_quals() {
                    Ty::Tuple(t) => t.clone(),
                    Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => Vec::new(),
                    _ => Vec::new(),
                };
                for (i, x) in es.iter().enumerate() {
                    let slot = elems.get(i).cloned().unwrap_or_else(|| x.ty.clone());
                    a.push(self.value_into(x, &slot, indent));
                }
                if a.len() == 1 { format!("({},)", a[0]) } else { format!("({})", a.join(", ")) }
            }
            ExprKind::List(es) | ExprKind::Array(es) => {
                // [rs-array] An array is its own type over the `Vec` built here.
                let array = matches!(e.kind, ExprKind::Array(_)) || matches!(e.ty.strip_quals(), Ty::Array(_));
                let wrap = |v: String| if array { format!("crate::lent::SalvoArray({v})") } else { v };
                if es.iter().any(|x| matches!(x.kind, ExprKind::Spread { .. })) {
                    let mut parts = String::from("{ let mut __v_ = Vec::new(); ");
                    for x in es {
                        match &x.kind {
                            // [fn-variadic] A spread the callee consumes moves its
                            // array in; one it keeps is copied, the caller's array
                            // staying usable.
                            ExprKind::Spread { value } if consumed_read(value) => {
                                let v = self.value(value, indent);
                                parts.push_str(&format!("__v_.extend({v}); "));
                            }
                            ExprKind::Spread { value } => {
                                let v = self.raw(value, indent);
                                parts.push_str(&format!("__v_.extend({v}.iter().cloned()); "));
                            }
                            _ => {
                                let v = self.value(x, indent);
                                parts.push_str(&format!("__v_.push({v}); "));
                            }
                        }
                    }
                    parts.push_str(if array { "crate::lent::SalvoArray(__v_) }" } else { "__v_ }" });
                    return parts;
                }
                let elem = match e.ty.strip_quals() {
                    Ty::Array(t) => (**t).clone(),
                    Ty::Named { args, .. } if !args.is_empty() => args[0].clone(),
                    Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => Ty::Unknown,
                    _ => Ty::Unknown,
                };
                let a: Vec<String> = es.iter().map(|x| self.value_into(x, &elem, indent)).collect();
                wrap(format!("vec![{}]", a.join(", ")))
            }
            ExprKind::Spread { value } => self.value(value, indent),
            ExprKind::Concat(parts) => self.concat(parts, indent),
            ExprKind::Branch { id, arms, otherwise } => {
                // [op-safe-nav] [rs-safe-nav] A `?.` whose links are all field
                // reads renders as an `.as_ref().and_then(..).map(..)`
                // combinator chain; anything else (a call link, or a shape the
                // chain cannot express) falls back to the generic branch,
                // which is correct if less idiomatic.
                if let Some(code) = self.safe_nav_chain(e, indent) {
                    code
                } else {
                    self.branch(e, *id, arms, otherwise.as_ref(), indent)
                }
            }
            ExprKind::Switch { id, subject, arms } => self.switch(e, *id, subject, arms, indent),
            ExprKind::Test { id, subject, test } => {
                self.f.test_arms.insert((id.0, usize::MAX), test.clone());
                let s = self.raw_subject(subject, indent);
                let st = self.tested_ty(subject);
                self.test_code(&s, &st, test)
            }
            ExprKind::Lambda { params, ret, body, .. } => self.lambda(params, ret, body, &e.ty, FnPos::Local, indent),
            ExprKind::FnValue(r) => self.fn_value(e, r, &e.ty, FnPos::Local, indent),
            ExprKind::Assert { cond, message, at } => {
                let c = self.value(cond, indent);
                match message {
                    Some(m) => {
                        let text = self.raw(m, indent);
                        format!("if !({c}) {{ panic!(\"salvo: {{}} at {at}\", {text}) }}")
                    }
                    None => format!("if !({c}) {{ panic!(\"salvo: assertion failed at {at}\") }}"),
                }
            }
            ExprKind::Unreachable { message, at } => match message {
                Some(m) => match &m.kind {
                    ExprKind::Str(s) => format!("panic!(\"salvo: {} at {at}\")", escape_format_text(s)),
                    _ => {
                        let text = self.raw(m, indent);
                        format!("panic!(\"salvo: {{}} at {at}\", {text})")
                    }
                },
                None => format!("panic!(\"salvo: unreachable at {at}\")"),
            },
            ExprKind::Handle { .. } => self.handle(&e.ty.clone(), e, indent),
            ExprKind::Spawn { handler, pool, join, .. } => self.spawn(handler, pool.as_deref(), join.as_deref(), indent),
            ExprKind::Send { addr, member, args } => self.send(addr, member, args, indent),
            ExprKind::ReplyTo { target, captures, gated, pool } => self.replyto(target, captures, *gated, pool.as_deref(), indent),
            ExprKind::WaitFor { local, token_ty, body } => self.waitfor(local, token_ty, body, indent),
            ExprKind::SelfAddr => "self.__addr_.expect(\"an actor's own addr\")".to_string(),
            ExprKind::SelfSend { member, args } => self.self_send(member, args, indent),
            ExprKind::OwnCall { member, args, .. } => self.own_call(member, args, indent),
            ExprKind::AddrInstance { addr } => self.addr_instance(e, addr, indent),
            // [rs-trace-thrown] [error-trace-element] A throw starts a trace at its element, continues
            // the trace of the `Result` it rethrows, or chains its `cause`'s.
            ExprKind::Throw { message, origin, cause, site } => {
                let mt = message.ty.clone();
                let m = self.value(message, indent);
                let el = site.as_ref().map(Self::element_lit);
                let thrown = match (origin, cause, &el) {
                    (salvo_core::ir::ThrowOrigin::Continue(src), _, Some(el)) => {
                        let t = self.trace_of(src, indent);
                        format!("crate::trace::Thrown::continued({m}, &{t}, {el})")
                    }
                    (salvo_core::ir::ThrowOrigin::Continue(src), _, None) => {
                        let t = self.trace_of(src, indent);
                        format!("crate::trace::Thrown {{ msg: {m}, trace: {t} }}")
                    }
                    (salvo_core::ir::ThrowOrigin::Fresh, Some(c), Some(el)) => {
                        let t = self.trace_of(c, indent);
                        format!("crate::trace::Thrown::start_with_cause({m}, {el}, &{t})")
                    }
                    (salvo_core::ir::ThrowOrigin::Fresh, _, Some(el)) => format!("crate::trace::Thrown::start({m}, {el})"),
                    (salvo_core::ir::ThrowOrigin::Fresh, _, None) => format!("crate::trace::Thrown {{ msg: {m}, trace: crate::trace::Trace::none() }}"),
                };
                self.propagate(&thrown, &mt)
            }
            ExprKind::Try { body, site } => {
                let label = format!("'try{}_", { self.f.tmp += 1; self.f.tmp });
                self.f.tries.push((label.clone(), e.ty.clone(), site.as_ref().map(Self::element_lit)));
                let arms: Vec<Ty> = e.ty.strip_quals().value_arms().into_iter().cloned().collect();
                let ok = arms.first().cloned().unwrap_or(Ty::none());
                let n = arms.len().max(2);
                let ok_arm = self.arm_path(&e.ty, n, 0);
                let saved = self.f.kinds.clone();
                let mut out = self.stmts(&body.stmts, indent + 1);
                let v = match &body.value {
                    Some(v) => self.value_into(v, &ok, indent + 1),
                    None => "()".to_string(),
                };
                self.f.kinds = saved;
                self.f.tries.pop();
                out.push_str(&format!("{}{ok_arm}({v})\n", Self::pad(indent + 1)));
                format!("({label}: {{\n{out}{}}})", Self::pad(indent))
            }
            ExprKind::Unsupported(what) => {
                self.error(messages::rs_ir_unsupported_node(&what));
                "()".to_string()
            }
            // [proj-query] `build_program` strips every probe: one here is a
            // builder bug, refused rather than emitted.
            ExprKind::ProjProbe(_) => {
                self.error(messages::rs_ir_unsupported_node(&"a `proj?`/`proj!` probe"));
                "()".to_string()
            }
        }
    }

    /// [rs-host-fields] A value with no `Clone` (a reply token, a linear
    /// host value): a read of it is a move.
    pub fn uncloneable(&self, t: &Ty) -> bool {
        // An opaque host object is moved, never cloned.
        let opaque_host = matches!(t.strip_quals(), Ty::Named { name, .. } if self.s.symbols.intrinsic_types.get(name.as_str()).is_some_and(|d| d.platform && (d.linear || !d.auto_qualifiers.iter().any(|q| q.name.name == "Mut"))));
        opaque_host || self.host_limits_pub(t).1
    }

    /// [rs-recursive-struct] Whether a read of `p` would move a field out of a recursive
    /// struct's record, which has a `Drop` and so cannot lose a field: the read copies instead
    /// (a spread of one, `{...link, value: 2}`, is the case).
    fn out_of_boxed_record(&self, p: &Place) -> bool {
        (0..p.steps.len()).any(|n| {
            let prefix = Place { root: p.root.clone(), steps: p.steps[..n].to_vec() };
            matches!(self.place_ty_raw(&prefix).as_ref().map(|t| t.strip_quals().clone()), Some(Ty::Named { name, .. }) if self.s.boxed_struct(&name))
        })
    }

    /// Whether a place's path passes through a reference (so a move out of
    /// it is impossible).
    fn through_ref(&self, p: &Place) -> bool {
        let kind = self.f.kinds.get(&p.root.0).copied().unwrap_or(Kind::Owned);
        if kind != Kind::Owned {
            return true;
        }
        // A field of a local holding a borrowing struct.
        self.f.tys.get(&p.root.0).is_some_and(|t| is_proj(t))
    }

    fn op(&mut self, e: &Expr, op: Op, args: &[Expr], indent: usize) -> String {
        let a: Vec<String> = args.iter().map(|x| self.value(x, indent)).collect();
        let int = match e.ty.strip_quals() {
            Ty::Named { name, .. } if name == "Int" => Some("i32"),
            Ty::Named { name, .. } if name == "Long" => Some("i64"),
            Ty::Named { name, .. } if name == "Byte" => Some("u8"),
            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => None,
            _ => None,
        };
        let wrap = |f: &str| -> Option<String> { int.map(|t| format!("{t}::{f}({}, {})", a[0], a[1])) };
        match op {
            Op::Add => wrap("wrapping_add").unwrap_or_else(|| format!("({} + {})", a[0], a[1])),
            Op::Sub => wrap("wrapping_sub").unwrap_or_else(|| format!("({} - {})", a[0], a[1])),
            Op::Mul => wrap("wrapping_mul").unwrap_or_else(|| format!("({} * {})", a[0], a[1])),
            Op::Div => wrap("wrapping_div").unwrap_or_else(|| format!("({} / {})", a[0], a[1])),
            Op::Rem => wrap("wrapping_rem").unwrap_or_else(|| format!("({} % {})", a[0], a[1])),
            Op::And => format!("({} && {})", a[0], a[1]),
            Op::Or => format!("({} || {})", a[0], a[1]),
            Op::Not => format!("!({})", a[0]),
            Op::Neg => match int {
                Some(t) => format!("{t}::wrapping_neg({})", a[0]),
                None => format!("(-{})", a[0]),
            },
            Op::Lt | Op::Gt | Op::LtEq | Op::GtEq | Op::Eq | Op::NotEq => format!("({} {} {})", a[0], sym(op), a[1]),
        }
    }

    fn concat(&mut self, parts: &[Expr], indent: usize) -> String {
        if parts.iter().all(|p| matches!(p.kind, ExprKind::Str(_))) {
            let text: String = parts.iter().map(|p| if let ExprKind::Str(s) = &p.kind { s.clone() } else { String::new() }).collect();
            return format!("String::from(\"{}\")", escape_string(&text));
        }
        // [rs-mut-arg-hoist] `format!` borrows every argument at once, so a
        // part that lends mutably evaluates the parts into temps, in order.
        let lends_mut = parts.iter().any(|p| {
            let mut hit = false;
            walk_expr(p, &mut |_| {}, &mut |e| {
                if let ExprKind::Call { target: FnRef::Decl(id), args, .. } = &e.kind {
                    if let Some(f) = self.s.fn_decl(id) {
                        hit |= f.params.iter().zip(args).any(|(p, _)| p.mode == PassMode::LentMut);
                    }
                }
            });
            hit
        });
        let mut fmt = String::new();
        let mut args = Vec::new();
        let mut lets = String::new();
        for p in parts {
            if lends_mut && !matches!(p.kind, ExprKind::Str(_)) {
                fmt.push_str("{}");
                let scalar = self.scalar_to_str_arg(p);
                let v = match scalar {
                    Some(x) => self.value(x, indent),
                    None => self.value(p, indent),
                };
                let t = self.fresh("part");
                lets.push_str(&format!("let {t} = {v}; "));
                args.push(t);
                continue;
            }
            match &p.kind {
                ExprKind::Str(s) => fmt.push_str(&escape_format_text(s)),
                _ => {
                    fmt.push_str("{}");
                    let scalar = self.scalar_to_str_arg(p);
                    args.push(match scalar {
                        Some(x) => self.value(x, indent),
                        None => self.raw(p, indent),
                    });
                }
            }
        }
        if !lets.is_empty() {
            return format!("{{ {lets}format!(\"{fmt}\", {}) }}", args.join(", "));
        }
        format!("format!(\"{fmt}\", {})", args.join(", "))
    }

    /// The scalar of a `to_str` call whose text is `Display`'s.
    fn scalar_to_str_arg<'e>(&self, e: &'e Expr) -> Option<&'e Expr> {
        let ExprKind::Call { target: FnRef::Decl(id), args, .. } = &e.kind else { return None };
        let [arg] = args.as_slice() else { return None };
        let is_to_str = self.s.ast_fn(id).is_some_and(|f| f.intrinsic && (f.name.name == "to_str" || f.name.name.ends_with(".to_str")));
        let scalar = matches!(arg.ty.strip_quals(), Ty::Named { name, .. } if matches!(name.as_str(), "Int" | "Long" | "Byte" | "Char" | "Bool" | "Str"));
        (is_to_str && scalar).then_some(arg)
    }

    fn construct(&mut self, e: &Expr, fields: &[(String, Expr)], indent: usize) -> String {
        // [rs-view] A view's literal: each writable field its position in
        // the root, the type parameters marked.
        if let Some((name, _)) = self.s.view_of(&e.ty) {
            let vf = self.view_fields(&name);
            let path = self.type_path(&name);
            let decl = self.s.struct_decl(&name);
            let mut pre = Vec::new();
            let mut fs = Vec::new();
            for (n, v) in fields {
                let code = match vf.iter().find(|(f, _)| f == n).map(|(_, p)| p.clone()) {
                    Some(pt) => self.view_field_pos(v, &pt, indent, &mut pre).map(|(_, c)| c).unwrap_or_else(|| "panic!()".to_string()),
                    None => {
                        let fty = decl.and_then(|d| d.fields.iter().find(|f| f.name == *n)).map(|f| f.ty.clone()).unwrap_or_else(|| v.ty.clone());
                        self.value_into(v, &fty, indent)
                    }
                };
                fs.push(format!("{}: {code}", rs_ident(n)));
            }
            if decl.is_some_and(|d| !d.type_params.is_empty()) {
                fs.push("__of_: std::marker::PhantomData".to_string());
            }
            if self.s.view_root_structs.contains(&name) {
                for k in 0..self.s.view_slot_count(&name) {
                    fs.push(format!("__root{k}_: crate::seq::Root::NONE"));
                }
            }
            let lit = format!("{path} {{ {} }}", fs.join(", "));
            return if pre.is_empty() { lit } else { format!("{{ {} {lit} }}", pre.join(" ")) };
        }
        let Ty::Named { name, args, .. } = e.ty.strip_quals().without_none().strip_quals().clone() else {
            self.error(messages::rs_ir_construct_non_named());
            return "()".to_string();
        };
        if let Some(h) = self.s.impl_decl(&name) {
            // [rs-handle] A handler's type arguments are `Send + Sync +
            // 'static`; the enclosing fn's type variable is not known to be.
            if let Some(v) = args.iter().find_map(|a| generic_var_in(a, &self.f.fn_generics)).filter(|_| !self.s.erased.handlers.contains(&h.name)) {
                self.error(messages::rs_handle_generic_use(&h.name, &v));
                return "()".to_string();
            }
            // A handler: `H::new(params…, deps…)`.
            let mut a = Vec::new();
            for p in &h.ctor_params {
                match fields.iter().find(|(n, _)| *n == p.local.0) {
                    Some((_, v)) if matches!(p.ty.strip_quals(), Ty::Fn { .. }) => {
                        let code = self.fn_arg(v, &p.ty, FnPos::Owned, indent);
                        a.push(code);
                    }
                    Some((_, v)) => a.push(self.value_into(v, &p.ty, indent)),
                    None => {
                        self.error(messages::rs_ir_handler_missing_param(&h.name, &p.local.0));
                    }
                }
            }
            for i in 0..h.deps.len() {
                if let Some((_, v)) = fields.iter().find(|(n, _)| *n == format!("__dep{i}_")) {
                    a.push(self.value(v, indent));
                }
            }
            let path = if h.platform {
                self.s.platform_hosts.insert(h.id.module().clone());
                format!("{}{}", self.s.prefix(h.id.module()), crate::emit::platform_adapter_name(&rs_ident(&h.name)))
            } else {
                self.type_path(&name)
            };
            return format!("{path}::new({})", a.join(", "));
        }
        let decl = self.s.struct_decl(&name);
        let path = self.type_path(&name);
        // [effect-var] A stored fn's effect parameters are the struct's
        // effect variables at the literal's arguments.
        let saved_subst = std::mem::take(&mut self.f.call_subst);
        if let Some(d) = decl.filter(|d| d.type_params.iter().any(|t| t.effect) && d.type_params.len() == args.len()) {
            self.f.call_subst = d.type_params.iter().map(|t| t.name.clone()).zip(args.iter().cloned()).collect();
        }
        let mut fs = Vec::new();
        for (n, v) in fields {
            let fty = decl.and_then(|d| d.fields.iter().find(|f| f.name == *n)).map(|f| f.ty.clone()).unwrap_or_else(|| v.ty.clone());
            // [rs-proj-generic] A generic `T in _` field at `T = Str` is a
            // `&String`; a projection rendered `&str` (a pick, a narrowed
            // local) cannot become one. An element a `for` binds is a
            // `&String` already.
            if let (Some(d), Ty::Var(var)) = (decl, fty.strip_quals()) {
                let at_str = d.type_params.iter().position(|t| &t.name == var).and_then(|i| args.get(i)).is_some_and(|a| matches!(a.strip_quals(), Ty::Named { name, .. } if name == "Str"));
                let read_only = |t: &Ty| t.is_proj() && !is_mut_borrow(t);
                let elem = |t: &Ty| t.quals().iter().any(|q| salvo_core::types::is_proj_name(&q.name) && !q.args.is_empty());
                if at_str && read_only(&fty) && read_only(&v.ty) && !elem(&v.ty) {
                    self.error(messages::rs_proj_generic_str_field(n));
                }
            }
            // [copy-scalar-free] [rs-proj-generic] A generic `T in _` field (a
            // `&T`) at a Copy scalar: a literal is a constant, a place other
            // than a local of the body is borrowed, and a pick out of a list
            // borrows the element. Any other scalar would be a borrow of a
            // temporary or of a local, which the struct may outlive.
            let generic_proj = fty.is_proj() && !is_mut_borrow(&fty) && matches!(fty.strip_top_proj().strip_quals(), Ty::Var(_));
            let scalar_borrow = if generic_proj && is_copy_ty(&v.ty) {
                let lit = matches!(peel_wrappers(v).kind, ExprKind::Int(_) | ExprKind::Long(_) | ExprKind::Float(_) | ExprKind::Double(_) | ExprKind::Bool(_) | ExprKind::Char(_));
                let place = matches!(&peel_wrappers(v).kind, ExprKind::Read { place, .. } if !self.f.in_return || !matches!(self.f.kinds.get(&place.root.0), Some(Kind::Owned) | None) || !place.steps.is_empty());
                if lit || place {
                    None
                } else if let Some(code) = self.pick_borrow(peel_wrappers(v), indent) {
                    Some(code)
                } else {
                    self.error(messages::rs_proj_generic_scalar_field(n));
                    None
                }
            } else {
                None
            };
            let code = if let Some(code) = scalar_borrow {
                code
            } else if matches!(fty.strip_quals(), Ty::Fn { .. }) {
                // [rs-root-bundle] A bundled struct's callback field takes
                // the bundle in scope.
                let vars: Option<Vec<String>> = decl.filter(|d| self.bundled_struct(&name) && !d.type_params.is_empty()).map(|d| d.type_params.iter().filter(|t| !t.effect).map(|t| t.name.clone()).collect());
                let bt = self.bundle_ty_here();
                let saved_cb = std::mem::replace(&mut self.f.callee_bundle, vars.map(|v| (v, bt)));
                let c = self.fn_arg(v, &fty, FnPos::Stored, indent);
                self.f.callee_bundle = saved_cb;
                c
            } else {
                self.value_into(v, &fty, indent)
            };
            fs.push(format!("{}: {code}", rs_ident(n)));
        }
        self.f.call_subst = saved_subst;
        let lit = if fs.is_empty() {
            format!("{path} {{}}")
        } else {
            format!("{path} {{ {} }}", fs.join(", "))
        };
        // [rs-recursive-struct] A recursive struct's record sits behind its `Box`.
        if self.s.boxed_struct(&name) {
            return format!("Box::new({})", lit.replacen(&path, &format!("{path}Rec_"), 1));
        }
        lit
    }

    /// A value moved between two union representations.
    /// [rs-union-convert] The one primitive that converts a value of union
    /// type `from` into union type `to`. Every reshape — a permutation
    /// (`Str | Bool` → `Bool | Str`), a widen or narrow of arms, dropping or
    /// keeping `None`, owning a borrowed arm, and the flat↔nested spread a
    /// union-spanning generic needs — is this one `match`, mapping each
    /// source arm to the target arm of the same **arm identity**
    /// [type-union-arm-identity].
    ///
    /// `own` clones a borrowed payload into an owned target slot (the former
    /// `own_borrowed_union`); without it a payload passes through unchanged
    /// (the former `rewrap`). Arm identity is matched by exact type, then by
    /// `alike` (qualifiers/borrow erased). Three arm shapes beyond a plain
    /// one-to-one map:
    ///   * a source arm that is itself a bare union the target *spreads*
    ///     (its inner arms appear directly in `to`): recurse, so the inner
    ///     value is re-wrapped into `to`;
    ///   * a target arm that is itself a bare union the source *collapses
    ///     into* (several source arms land in one `to` arm): wrap the payload
    ///     into that inner union first;
    ///   * no match: `unreachable!` (the runtime never produces it).
    fn convert_union(&mut self, code: &str, from: &Ty, to: &Ty, own: bool) -> String {
        self.convert_union_by(code, from, to, own, None)
    }

    /// [rs-union-convert] [`Self::convert_union`] with the core's arm map
    /// (an IR `Rewrap`'s `arms`): source arm `i` enters target arm
    /// `arms[i]`; an arm with no entry is a spread or a nested group, built
    /// from the shapes. Without a map (a conversion this backend builds
    /// itself), an arm enters the target arm of the same identity.
    fn convert_union_by(&mut self, code: &str, from: &Ty, to: &Ty, own: bool, arms: Option<&[Option<usize>]>) -> String {
        self.convert_union_inner(code, from, to, own, arms, None)
    }

    /// [union-convert] [`Self::convert_union_by`] where an arm's payload is rebuilt as
    /// well: `inner[i]` is the core's rebuild of source arm `i`'s payload, converted by
    /// the same `match` one level down.
    fn convert_union_inner(&mut self, code: &str, from: &Ty, to: &Ty, own: bool, arms: Option<&[Option<usize>]>, inner: Option<&[Option<Box<salvo_core::union_convert::Rebuild>>]>) -> String {
        let rebuilt = inner.is_some_and(|v| v.iter().any(Option::is_some));
        let fa: Vec<Ty> = from.strip_quals().value_arms().into_iter().cloned().collect();
        let ta: Vec<Ty> = to.strip_quals().value_arms().into_iter().cloned().collect();
        let (fo, to_opt) = (from.strip_quals().has_none_arm(), to.strip_quals().has_none_arm());
        debug_assert!(arms.is_none_or(|m| m.len() == fa.len() && m.iter().flatten().all(|j| *j < ta.len())), "the core's arm map {arms:?} does not fit `{from}` -> `{to}`");
        let map: Option<Vec<Option<usize>>> = arms.filter(|m| m.len() == fa.len()).map(|m| m.iter().map(|j| j.filter(|j| *j < ta.len())).collect());
        let identity = map.as_ref().is_none_or(|m| fa.len() == ta.len() && m.iter().enumerate().all(|(i, j)| *j == Some(i)));
        // [rs-union-convert] An identity reshape — same rendered type, same
        // `None`, the arms in place, and (when owning) no borrowed arm to
        // clone — is a no-op. (Flattening means a nested single-arm wrapper
        // renders identically to its inner union, so this also absorbs that
        // case.)
        if identity && !rebuilt && self.ty(from) == self.ty(to) && fo == to_opt && !(own && fa.iter().any(is_proj)) {
            return code.to_string();
        }
        // A source arm's pattern (`built: None`, binding a `Result` `Err`'s trace), or a target arm
        // built (`Some(carried)`: the trace bound by the source arm's pattern, if it bound one)
        // [rs-trace-hidden-field].
        let pat = |s: &mut Self, u: &Ty, n: usize, i: usize, opt: bool, inner: &str, built: Option<bool>| -> String {
            let p = match built {
                _ if n < 2 => inner.to_string(),
                None => s.arm_pat(u, n, i, inner),
                Some(carried) => s.arm_built_from(u, n, i, inner, carried),
            };
            if opt { format!("Some({p})") } else { p }
        };
        // The payload of source arm `a`, owned if asked and the arm is a
        // borrow.
        let own_payload = |a: &Ty, inner: &str| -> String {
            // [rs-lent] A lent arm's owned copy is its type's own.
            if own && super::is_lent(a) {
                return format!("crate::lent::Own::own({inner})");
            }
            if own && !is_copy_ty(a) && is_proj(a) {
                // [rs-str-borrow] A borrowed string's owned copy.
                if super::is_str(a) { format!("({inner}).to_string()") } else { format!("({inner}).clone()") }
            } else {
                inner.to_string()
            }
        };
        // Where source arm `a` lands in the target: exact arm, then unique
        // `alike` arm.
        let land = |ta: &[Ty], a: &Ty| -> Option<usize> {
            ta.iter().position(|b| salvo_core::types::same_repr(b, a)).or_else(|| {
                let same: Vec<usize> = ta.iter().enumerate().filter(|(_, b)| alike(b, a)).map(|(j, _)| j).collect();
                (same.len() == 1).then(|| same[0])
            })
        };
        let mut arms = Vec::new();
        for (i, a) in fa.iter().enumerate() {
            let lhs = pat(self, from, fa.len(), i, fo, "__v_", None);
            let carried = fa.len() >= 2 && self.traced_arm(from, i);
            let lands = match &map {
                Some(m) => m[i],
                None => land(&ta, a),
            };
            // [type-union-open-never] An arm whose payload is `Never` holds no value: its
            // rewrap is never run (Rust spells `Never` as `()`, which the target's arm refuses).
            if matches!(a.strip_quals().untag(), Ty::Never) {
                arms.push(format!("{lhs} => unreachable!(\"salvo: unreachable union arm\")"));
                continue;
            }
            match lands {
                Some(j) => {
                    let payload = own_payload(a, "__v_");
                    let payload = match inner.and_then(|v| v.get(i)).and_then(|r| r.as_deref()) {
                        Some(r) => self.convert_union_inner(&payload, &r.from, &r.to, own, Some(&r.arms), Some(&r.inner)),
                        None => payload,
                    };
                    let rhs = pat(self, to, ta.len(), j, to_opt, &payload, Some(carried));
                    arms.push(format!("{lhs} => {rhs}"));
                }
                None => {
                    // The source arm is itself a bare union the target
                    // spreads across its own arms: re-wrap the inner value
                    // into the target.
                    let inner_arms: Vec<Ty> = a.strip_quals().value_arms().into_iter().cloned().collect();
                    if inner_arms.len() >= 2 {
                        let inner = self.convert_union("__v_", a, to, own);
                        arms.push(format!("{lhs} => {inner}"));
                        continue;
                    }
                    // Or the target has one arm that is itself a bare union
                    // containing this source arm (`A` into `Ok (A | B)` /
                    // the nested span of a generic): wrap into the inner
                    // union, then into the outer arm.
                    if let Some((oj, inner_ty)) = ta.iter().enumerate().find_map(|(k, t)| {
                        let ia: Vec<&Ty> = t.strip_quals().value_arms();
                        (ia.len() >= 2 && land(&ia.iter().map(|x| (*x).clone()).collect::<Vec<_>>(), a).is_some()).then(|| (k, t.clone()))
                    }) {
                        let payload = own_payload(a, "__v_");
                        let inner = self.convert_union(&payload, a, &inner_ty, own);
                        let rhs = pat(self, to, ta.len(), oj, to_opt, &inner, Some(false));
                        arms.push(format!("{lhs} => {rhs}"));
                        continue;
                    }
                    arms.push(format!("{lhs} => unreachable!(\"salvo: unreachable union arm\")"));
                }
            }
        }
        if fo {
            arms.push(if to_opt { "None => None".to_string() } else { "None => unreachable!(\"salvo: unreachable union arm\")".to_string() });
        }
        if fa.len() < 2 && !fo {
            // A plain value placed into the target: its one arm, owned if
            // asked, into the arm it lands on.
            let payload = own_payload(fa.first().unwrap_or(&Ty::Unknown), code);
            let j = match &map {
                Some(m) => m.first().copied().flatten(),
                None => land(&ta, &from.strip_quals()).or_else(|| fa.first().and_then(|a| land(&ta, a))),
            }
            .unwrap_or(0);
            return pat(self, to, ta.len(), j, to_opt, &payload, Some(false));
        }
        arms.push("#[allow(unreachable_patterns)] _ => unreachable!(\"salvo: unreachable union arm\")".to_string());
        format!("(match {code} {{ {} }})", arms.join(", "))
    }

    /// [rs-row-grow] A call of a fn whose result row grows (`...E | Timeout`)
    /// returns the row nested (`Free_AB<E, Timeout>` at `E = Free_AB<A, B>`);
    /// the caller's type holds the flat set, so the result is rebuilt.
    fn grown_result(&mut self, code: String, e: &Expr, target: &FnRef, type_args: &[Ty], args: &[Expr]) -> String {
        let FnRef::Decl(id) = target else { return code };
        let Some(f) = self.s.fn_decl(id) else { return code };
        if !mentions_free(&f.ret) {
            if grows_below(&f.ret) {
                self.error(messages::rs_row_grow_nested(&f.ret.to_string()));
            }
            return code;
        }
        if mentions_free(&e.ty) || grows_below(&e.ty) {
            self.error(messages::rs_row_grow_open(&e.ty.to_string()));
            return code;
        }
        let subst = call_subst_of(f, type_args, args);
        let from = super::decls::subst_ty(&f.ret, &subst);
        if from.is_unknown() || e.ty.is_unknown() {
            return code;
        }
        if has_var(&from) {
            self.error(messages::rs_row_grow_open(&from.to_string()));
            return code;
        }
        if self.ty(&from) == self.ty(&e.ty) {
            return code;
        }
        self.convert_growth(&code, &from, &e.ty)
    }

    /// [rs-row-grow] `code` of the nested-row type `from` as the flat `to`: the
    /// same declared union is rebuilt arm by arm, a payload that differs by its
    /// own conversion; any other pair is an arm-by-arm reshape.
    fn convert_growth(&mut self, code: &str, from: &Ty, to: &Ty) -> String {
        if self.ty(from) == self.ty(to) {
            return code.to_string();
        }
        let (fs, ts) = (from.strip_quals(), to.strip_quals());
        if let (Ty::Inst { key: k1, .. }, Ty::Inst { key: k2, .. }) = (fs, ts) {
            let fa: Vec<Ty> = fs.value_arms().into_iter().cloned().collect();
            let ta: Vec<Ty> = ts.value_arms().into_iter().cloned().collect();
            if k1 == k2 && !k1.is_empty() && k1 != salvo_core::types::ANON_SET_KEY && fa.len() == ta.len() && fa.len() >= 2 && !fs.has_none_arm() && !ts.has_none_arm() {
                let mut arms = Vec::new();
                for i in 0..fa.len() {
                    let payload = self.convert_growth("__v_", &fa[i], &ta[i]);
                    let lp = self.arm_pat(fs, fa.len(), i, "__v_");
                    let carried = self.traced_arm(fs, i);
                    let rp = self.arm_built_from(ts, ta.len(), i, &payload, carried);
                    arms.push(format!("{lp} => {rp}"));
                }
                arms.push("#[allow(unreachable_patterns)] _ => unreachable!(\"salvo: unreachable union arm\")".to_string());
                return format!("(match {code} {{ {} }})", arms.join(", "));
            }
        }
        self.convert_union(code, from, to, false)
    }

    /// [rs-union-enum] An owned copy, as the enum `to`, of the union `code`
    /// holds as `from` (a union of borrows, a lent form, an optional of
    /// fewer arms): matched by reference, each arm copied into the variant
    /// its type lands on. `None` where an arm lands nowhere.
    fn own_into_enum(&mut self, code: &str, from: &Ty, to: &Ty) -> Option<String> {
        let fa: Vec<Ty> = from.strip_quals().value_arms().into_iter().cloned().collect();
        let ta: Vec<Ty> = to.strip_quals().value_arms().into_iter().cloned().collect();
        let (fo, topt) = (from.strip_quals().has_none_arm(), to.strip_quals().has_none_arm());
        if fa.is_empty() || (fo && !topt) {
            return None;
        }
        let mut arms = Vec::new();
        for (i, a) in fa.iter().enumerate() {
            let plain = Self::unlent(a);
            let j = ta.iter().position(|t| salvo_core::types::same_repr(t, &plain)).or_else(|| {
                let same: Vec<usize> = ta.iter().enumerate().filter(|(_, t)| alike(t, &plain)).map(|(j, _)| j).collect();
                (same.len() == 1).then(|| same[0])
            })?;
            let payload = if super::is_lent(a) {
                "crate::lent::Own::own(*__v_)".to_string()
            } else if is_copy_ty(a) {
                "*__v_".to_string()
            } else if is_proj(a) {
                if super::is_str(a) { "(**__v_).to_string()".to_string() } else { "(**__v_).clone()".to_string() }
            } else {
                "(*__v_).clone()".to_string()
            };
            let lhs = if fa.len() >= 2 { self.arm_pat(from, fa.len(), i, "__v_") } else { "__v_".to_string() };
            let carried = fa.len() >= 2 && self.traced_arm(from, i);
            let rhs = self.arm_built_from(to, ta.len(), j, &payload, carried);
            arms.push(if fo { format!("Some({lhs}) => Some({rhs})") } else if topt { format!("{lhs} => Some({rhs})") } else { format!("{lhs} => {rhs}") });
        }
        if fo {
            arms.push("None => None".to_string());
        }
        if fa.len() >= 2 {
            arms.push("#[allow(unreachable_patterns)] _ => unreachable!(\"salvo: unreachable union arm\")".to_string());
        }
        Some(format!("(match &({code}) {{ {} }})", arms.join(", ")))
    }

    /// The plain union reshape: payloads pass through unchanged
    /// [rs-union-convert].
    fn rewrap(&mut self, code: &str, from: &Ty, to: &Ty) -> String {
        self.convert_union(code, from, to, false)
    }

    /// [generic-union-span] The *nested* slot a declared union type becomes
    /// when a type parameter in it is bound to a span of ≥2 union arms, or
    /// `None` when no such nesting arises. The caller's value is physically
    /// flat (`union_of` never nests), so when a declared arm is a type
    /// variable the call bound to a multi-arm union, the callee's
    /// monomorphised slot nests (`Free_AB<Free_AB<A,B>, C>`) and the argument
    /// must be rewrapped. Only a *bare* type-variable arm counts — a tagged
    /// payload (`Ok T`) stays one arm whatever `T` is, so it never nests.
    fn span_nested_slot(&self, declared: &Ty) -> Option<Ty> {
        if self.f.call_subst.is_empty() {
            return None;
        }
        let d = declared.strip_quals();
        let UnionForm::Arms(arms) = d.flat_union_form() else { return None };
        // A bare type-variable arm bound to a multi-arm union is the trigger.
        let nests = arms.iter().any(|arm| {
            matches!(arm, Ty::Var(g) if self.f.call_subst.get(g).is_some_and(|b| b.strip_quals().value_arms().len() >= 2))
        });
        if !nests {
            return None;
        }
        Some(super::decls::subst_ty(d, &self.f.call_subst))
    }

    // ----------------------------------------------------- control flow --

    pub(crate) fn block(&mut self, b: &Block, slot: Option<&Ty>, indent: usize) -> String {
        let pad = Self::pad(indent);
        let saved = self.f.kinds.clone();
        let tail = self.f.borrow_tail.take();
        let mut out = self.stmts(&b.stmts, indent + 1);
        if tail.is_some() {
            if let Some(r) = b.value.as_deref().and_then(read_root) {
                let here = b.stmts.iter().any(|s| matches!(s, Stmt::Let { local, .. } | Stmt::Narrow { local, .. } | Stmt::Alias { local, .. } if local.0 == r));
                if here && matches!(self.f.kinds.get(&r), Some(Kind::Owned) | None) {
                    self.f.borrow_tail_failed = true;
                }
            }
        }
        if let Some(v) = &b.value {
            let code = match (tail, slot) {
                (Some(true), _) => self.borrow_mut(v, indent + 1),
                (Some(false), _) => self.borrow(v, indent + 1),
                (None, Some(t)) => self.value_into(v, t, indent + 1),
                (None, None) => self.value(v, indent + 1),
            };
            out.push_str(&format!("{}{code}\n", Self::pad(indent + 1)));
        }
        self.f.kinds = saved;
        format!("{{\n{out}{pad}}}")
    }

    /// [op-safe-nav] [rs-safe-nav] Render a `?.` lowering as an
    /// `.and_then(..)`/`.map(..)` combinator chain when every link is a field
    /// read. Returns `None` for a call link, a non-field link, or a non-`?.`
    /// branch, so the caller falls back to the generic (correct) block.
    ///
    /// Each link's body reuses `self.value` on the link's own `Read` node, so
    /// the per-field clone/copy decision is the emitter's own ([rs-read-mode])
    /// rather than re-derived here. The closure parameter *is* the link's
    /// `nav` local (a fresh name, so no collision), bound `Owned`: `.and_then`
    /// on an owned `Option<T>` gives `T`, and on an `Option<&T>` gives `&T` —
    /// a non-`consume` field read `.clone()`s / copies through either, so the
    /// body is valid for both.
    fn safe_nav_chain(&mut self, e: &Expr, indent: usize) -> Option<String> {
        use salvo_core::ir::safe_nav::match_safe_nav;
        // Collect the links, innermost receiver last.
        let mut links: Vec<(&Local, &Expr, bool)> = Vec::new(); // (nav, field-read value, already_opt)
        let mut cur = e;
        let receiver;
        loop {
            let nav = match_safe_nav(cur)?;
            // The link must be a plain field read of the narrowed receiver.
            if safe_nav_field(nav.value, nav.nav).is_none() {
                return None;
            }
            links.push((nav.nav, nav.value, nav.already_opt));
            // Recurse into a nested `?.` receiver; stop at the base.
            if match_safe_nav(nav.receiver).is_some() {
                cur = nav.receiver;
            } else {
                receiver = nav.receiver;
                break;
            }
        }
        links.reverse(); // base-first
        let mut code = self.value(receiver, indent);
        // [when-proj-subject] A borrow *of* an optional (`(T?) in _`, an
        // element of a `List<T?>`) is `&Option<T>`: walked as `Option<&T>`.
        if matches!(&receiver.ty, Ty::Qualified { quals, base } if quals.iter().any(|q| q.name == "proj") && base.has_none_arm())
            && !super::is_borrowed_union(&self.storage_ty(receiver))
        {
            code = format!("({code}).as_ref()");
        }
        for (nav, value, already_opt) in links {
            let p = rs_local(&nav.0);
            // The closure parameter is the link's own `nav`, bound owned; the
            // field read renders through `self.value`.
            let saved = self.f.kinds.insert(nav.0.clone(), Kind::Owned);
            let body = self.value(value, indent);
            match saved {
                Some(k) => {
                    self.f.kinds.insert(nav.0.clone(), k);
                }
                None => {
                    self.f.kinds.remove(&nav.0);
                }
            }
            // An already-optional link chains with `and_then` (its body is an
            // `Option`); a plain-value link with `map` (its body is the value,
            // which `map` lifts into the `Option`).
            let combinator = if already_opt { "and_then" } else { "map" };
            code = format!("{code}.{combinator}(|{p}| {body})");
        }
        Some(code)
    }

    fn branch(&mut self, e: &Expr, id: salvo_core::ir::NodeId, arms: &[(Expr, Block)], otherwise: Option<&Block>, indent: usize) -> String {
        let _ = id;
        let slot = (!e.ty.is_none_ty()).then(|| e.ty.clone());
        let tail = self.f.borrow_tail.take();
        // A block expression: one `true` arm.
        if arms.len() == 1 && otherwise.is_none() && matches!(arms[0].0.kind, ExprKind::Bool(true)) {
            self.f.borrow_tail = tail;
            self.f.value_blocks += slot.is_some() as usize;
            let code = self.block(&arms[0].1, slot.as_ref(), indent);
            self.f.value_blocks -= slot.is_some() as usize;
            return code;
        }
        let mut out = String::new();
        for (i, (c, b)) in arms.iter().enumerate() {
            let cond = self.value(c, indent);
            self.f.borrow_tail = tail;
            let body = self.block(b, slot.as_ref(), indent);
            if i > 0 {
                out.push_str(" else ");
            }
            out.push_str(&format!("if {cond} {body}"));
        }
        match otherwise {
            Some(o) => {
                self.f.borrow_tail = tail;
                let body = self.block(o, slot.as_ref(), indent);
                out.push_str(&format!(" else {body}"));
            }
            None if slot.is_some() => out.push_str(" else { unreachable!() }"),
            None => {}
        }
        out
    }

    /// [actor-dispatch] A member of a handler *instance*, called directly:
    /// a face's through its trait (the instance is the implementing struct),
    /// the handler's own as an inherent method.
    fn handler_call(&mut self, instance: &Expr, member: &salvo_core::ir::HandlerMember, args: &[Expr], indent: usize) -> String {
        let Ty::Named { name, .. } = instance.ty.strip_quals().clone() else {
            self.error(messages::rs_ir_handler_call_non_handler());
            return "()".to_string();
        };
        let Some(h) = self.s.impl_decl(&name) else {
            self.error(messages::rs_ir_handler_call_not_handler(&name));
            return "()".to_string();
        };
        match member {
            salvo_core::ir::HandlerMember::Face(m) => {
                let Some(mem) = self.member_decl(m) else {
                    self.error(messages::rs_ir_handler_call_unknown_member());
                    return "()".to_string();
                };
                let Some(iface) = self.s.interface_by_id(&m.interface) else { return "()".to_string() };
                let tr = if h.stateful { stateful_trait_name(&iface.name) } else { stateless_trait_name(&iface.name) };
                let path = self.path_in(m.interface.module(), &tr);
                let inst = self.borrow_mut(instance, indent);
                let mut ps = self.s.unalias_params(&mem.params);
                if mem.send {
                    // A message is delivered by value.
                    ps.iter_mut().for_each(|p| p.mode = PassMode::Moved);
                }
                let a = self.args(&ps, args, FnPos::DynParam, indent);
                let all: Vec<String> = std::iter::once(inst).chain(a).collect();
                format!("{path}::{}({})", member_ident(&mem.emitted_name), all.join(", "))
            }
            salvo_core::ir::HandlerMember::Own(n) => {
                let inst = self.raw(instance, indent);
                let own = h.members.iter().chain(h.init.as_ref()).find(|f| &f.name == n);
                let mut ps: Vec<Param> = own
                    .map(|f| self.fn_params(f).into_iter().skip(f.effect_params).take(f.params.len() - f.effect_params - f.implicit_params).collect())
                    .unwrap_or_default();
                if own.is_some_and(|f| f.send) {
                    // A message is delivered by value.
                    ps.iter_mut().for_each(|p| p.mode = PassMode::Moved);
                }
                let a = self.args(&ps, args, FnPos::Param, indent);
                format!("{inst}.{}({})", rs_ident(n), a.join(", "))
            }
        }
    }

    /// The text a test reads its subject through.
    fn raw_subject(&mut self, subject: &Expr, indent: usize) -> String {
        match &subject.kind {
            ExprKind::Read { place, .. } => self.place_text(place, indent).0,
            _ => {
                let v = self.value(subject, indent);
                format!("({v})")
            }
        }
    }

    fn switch(&mut self, e: &Expr, id: salvo_core::ir::NodeId, subject: &Expr, arms: &[salvo_core::ir::SwitchArm], indent: usize) -> String {
        let slot = (!e.ty.is_none_ty()).then(|| e.ty.clone());
        let tail = self.f.borrow_tail.take();
        let (subj, prelude) = match &subject.kind {
            ExprKind::Read { .. } => (self.raw_subject(subject, indent), None),
            _ => {
                let t = self.fresh("subj");
                let v = self.value(subject, indent);
                (t.clone(), Some(format!("let {t} = {v};")))
            }
        };
        let mut out = String::new();
        for (i, a) in arms.iter().enumerate() {
            self.f.test_arms.insert((id.0, i), a.test.clone());
            self.f.borrow_tail = tail;
            let body = self.block(&a.body, slot.as_ref(), indent);
            let last = i + 1 == arms.len();
            if i > 0 {
                out.push_str(" else ");
            }
            if last && i > 0 {
                out.push_str(&body);
            } else if last && matches!(a.test, ArmTest::Else) {
                out.push_str(&body);
            } else {
                let st = self.tested_ty(subject);
                let cond = self.test_code(&subj, &st, &a.test);
                out.push_str(&format!("if {cond} {body}"));
                if last {
                    out.push_str(if slot.is_some() { " else { unreachable!() }" } else { "" });
                }
            }
        }
        match prelude {
            Some(p) => format!("{{ {p} {out} }}"),
            None => out,
        }
    }

    /// [rs-union-enum] The type a test reads its subject as: the enum it
    /// is, unless the subject is held as its arms' borrows (a kept enum with
    /// `Mut` arms), which are tested by position.
    fn tested_ty(&self, subject: &Expr) -> Ty {
        let st = self.storage_ty(subject);
        if self.s.enums.mut_armed(&subject.ty) && super::is_borrowed_union(&st) {
            return st;
        }
        subject.ty.clone()
    }

    fn test_code(&mut self, subject: &str, st: &Ty, test: &ArmTest) -> String {
        // [actor-dispatch] A generated enum: its variant.
        if let (Ty::Named { name, .. }, ArmTest::Arm(i)) = (st.strip_quals(), test) {
            if let Some((e, m)) = self.s.generated_enum(name) {
                let v = &e.variants[*i];
                let rest = if v.fields.is_empty() { "" } else { "(..)" };
                return format!("matches!({subject}, {}{}::{}{rest})", self.s.prefix(&m), rs_ident(&e.name), v.name);
            }
        }
        let arms: Vec<Ty> = st.strip_quals().value_arms().into_iter().cloned().collect();
        let n = arms.len();
        let opt = st.strip_quals().has_none_arm();
        let pat = |s: &mut Self, i: usize, inner: &str| -> String {
            let p = if n >= 2 {
                let path = if inner == "_" { s.arm_path_raw(st, n, i) } else { s.arm_path(st, n, i) };
                // [rs-trace-hidden-field] A test never reads the trace.
                let rest = if s.traced_arm(st, i) { ", .." } else { "" };
                format!("{path}({inner}{rest})")
            } else {
                inner.to_string()
            };
            if opt { format!("Some({p})") } else { p }
        };
        match test {
            ArmTest::None => format!("{subject}.is_none()"),
            // [when-union-head] `None` or the arms it lists with it.
            ArmTest::OrNone(inner) => {
                let rest = self.test_code(subject, st, inner);
                format!("({subject}.is_none() || {rest})")
            }
            ArmTest::Else => "true".to_string(),
            ArmTest::Arm(i) => {
                if n < 2 {
                    if opt { format!("{subject}.is_some()") } else { "true".to_string() }
                } else {
                    let p = pat(self, *i, "_");
                    format!("matches!({subject}, {p})")
                }
            }
            ArmTest::Arms(is) => {
                let ps: Vec<String> = is.iter().map(|i| pat(self, *i, "_")).collect();
                format!("matches!({subject}, {})", ps.join(" | "))
            }
            ArmTest::Lit(lits) => {
                let mut parts = Vec::new();
                for la in lits {
                    let p = if n >= 2 || opt { pat(self, la.arm, "__v_") } else { "__v_".to_string() };
                    if la.lits.is_empty() {
                        let p = if n >= 2 || opt { pat(self, la.arm, "_") } else { "_".to_string() };
                        parts.push(format!("matches!({subject}, {p})"));
                        continue;
                    }
                    let op = if la.negate { "!=" } else { "==" };
                    let cmp: Vec<String> = la.lits.iter().map(|l| format!("__v_ {op} &{}", lit_code(l))).collect();
                    let joined = cmp.join(if la.negate { " && " } else { " || " });
                    parts.push(format!("(match &{subject} {{ {p} => {joined}, #[allow(unreachable_patterns)] _ => false }})"));
                }
                match parts.len() {
                    0 => "false".to_string(),
                    1 => parts.pop().unwrap(),
                    _ => format!("({})", parts.join(" || ")),
                }
            }
        }
    }

    /// [rs-opt-borrow] The union of borrows a bare read of `e` finds in its
    /// local where `e`'s IR type is the owned union (a kept parameter, a
    /// union narrowed to several arms): `None` otherwise.
    fn stored_borrowed(&self, e: &Expr) -> Option<Ty> {
        let r = bare(e)?;
        // [rs-lent] A mixed value (`Str in xs | Str`) held as its lent form,
        // every arm a borrow, read as the mixed union: copied arm by arm.
        if let Some(t) = self.f.tys.get(&r.0) {
            let all_lent = |u: &Ty| u.value_arms().iter().all(|x| is_proj(x) || is_copy_ty(x) || super::is_lent(x));
            if super::is_borrowed_union(t) && all_lent(t) && super::is_borrowed_union(&e.ty) && !all_lent(&e.ty) {
                return Some(t.clone());
            }
        }
        if !self.f.lent_narrows.contains(&r.0) {
            return None;
        }
        let t = self.f.tys.get(&r.0)?;
        (super::is_borrowed_union(t) && !super::is_borrowed_union(&e.ty) && matches!(e.ty.strip_quals().flat_union_form(), UnionForm::Arms(_))).then(|| t.clone())
    }

    /// [rs-opt-borrow] `e` as stored: a union of borrows read where it
    /// stands, anything else its value.
    fn union_read(&mut self, e: &Expr, indent: usize) -> String {
        let stored = bare(e).and_then(|r| self.f.tys.get(&r.0)).is_some_and(super::is_borrowed_union);
        if stored && !super::is_borrowed_union(&e.ty) { self.raw(e, indent) } else { self.value(e, indent) }
    }

    /// [rs-opt-borrow] Whether a narrowing to several arms is bound as the
    /// union of borrows of its arms: not when it is reassigned as a whole
    /// (an `is` binding then owns its value), captured (a kept closure owns
    /// its captures, which outlive the frame the borrows are of), or of
    /// arms no borrow can hold.
    fn lends_narrow(&self, local: &Local, from: &Place, ty: &Ty) -> bool {
        // A lambda's capture names the narrowed root (`captures [u]`).
        let captured = self.f.captured.contains(&local.0) || self.f.captured.contains(&from.root.0);
        !self.f.reassigned.contains(&local.0) && !captured && Self::borrowable_union(ty)
    }

    /// [rs-opt-borrow] Whether a union of `t`'s arms can be held as a union
    /// of borrows (the shape a kept parameter of it takes, `kept_union`):
    /// some arm is not `Copy`, and none is a fn, a nested union or a type
    /// variable.
    fn borrowable_union(t: &Ty) -> bool {
        let t = salvo_core::types::spread_union_quals(t);
        let UnionForm::Arms(arms) = t.flat_union_form() else { return false };
        let values: Vec<&Ty> = arms.iter().filter(|a| !a.is_none_ty()).collect();
        values.iter().any(|v| !is_copy_ty(v))
            && !values.iter().any(|v| matches!(v.strip_quals().flat_union_form(), UnionForm::One(Ty::Fn { .. }) | UnionForm::Arms(_)) || salvo_core::types::mentions_var(v))
    }

    /// [rs-opt-borrow] [rs-union-convert] `scrut`, a union whose value arms
    /// are `fa` (and `None` when `fo`), re-wrapped into the union of borrows
    /// `to` without copying an arm: each arm lands on the target arm of its
    /// identity in `ident` (the IR's target type, whose arms `to` borrows, in
    /// order): the same representation first, then the same type with borrow
    /// and `Mut` erased; a source arm with none is unreachable.
    ///
    /// `by_ref`: `scrut` is a reference to the union (`&u`, or `&mut u` when
    /// `Some(true)`), so each payload is reached through it — an owned arm is
    /// borrowed where it stands, a borrow is copied out or reborrowed
    /// (`&mut **__v_`). `None`: `scrut` is a union of shared borrows (or
    /// `Copy` values), matched by value and its payloads moved.
    fn borrow_rewrap(&mut self, scrut: &str, src: &Ty, fa: &[Ty], fo: bool, ident: &Ty, to: &Ty, by_ref: Option<bool>, arms: Option<(&[Ty], &[Option<usize>])>) -> String {
        let ta: Vec<Ty> = to.value_arms().into_iter().cloned().collect();
        let ia: Vec<Ty> = salvo_core::types::spread_union_quals(ident).value_arms().into_iter().cloned().collect();
        // [rs-union-convert] The core's arm map is from the value's arms to
        // `ident`'s: it decides where each arm lands when the storage has
        // the value's arms and the slot `ident`'s.
        let map = arms
            .filter(|(own, m)| {
                m.len() == fa.len()
                    && ia.len() == ta.len()
                    && own.len() == fa.len()
                    && own.iter().zip(fa).all(|(a, f)| salvo_core::types::same_repr(&Self::unlent(a), &Self::unlent(f)))
            })
            .map(|(_, m)| m);
        let ia = if ia.len() == ta.len() { ia } else { ta.clone() };
        let topt = to.has_none_arm();
        let mut drop = salvo_core::types::proj_names();
        drop.insert("Mut".to_string());
        let key = |t: &Ty| t.clone().remove_quals(&drop);
        // The source's arms are its own (an enum's variants); the target is a
        // union of borrows, positional.
        let pat = |s: &mut Self, source: bool, arms: &[Ty], i: usize, opt: bool, inner: &str| -> String {
            let p = if arms.len() >= 2 {
                if source {
                    let p = s.arm_pat_skip(src, arms.len(), i, inner);
                    return if opt { format!("Some({p})") } else { p };
                }
                let path = s.positional_arm(to, arms.len(), i);
                format!("{path}({inner})")
            } else {
                inner.to_string()
            };
            if opt { format!("Some({p})") } else { p }
        };
        let mut used = vec![false; ta.len()];
        let mut lands: Vec<Option<usize>> = vec![None; fa.len()];
        if let Some(m) = map {
            for (i, j) in m.iter().enumerate() {
                lands[i] = j.filter(|j| *j < ta.len());
                if let Some(j) = lands[i] {
                    used[j] = true;
                }
            }
        }
        for (i, f) in fa.iter().enumerate() {
            if lands[i].is_some() {
                continue;
            }
            if let Some(j) = (0..ia.len()).find(|&j| !used[j] && salvo_core::types::same_repr(&ia[j], f)) {
                used[j] = true;
                lands[i] = Some(j);
            }
        }
        for (i, f) in fa.iter().enumerate() {
            if lands[i].is_some() {
                continue;
            }
            let j = (0..ia.len()).find(|&j| !used[j] && key(&ia[j]) == key(f)).or_else(|| {
                let same: Vec<usize> = (0..ia.len()).filter(|&j| !used[j] && alike(&ia[j], f)).collect();
                (same.len() == 1).then(|| same[0])
            });
            if let Some(j) = j {
                used[j] = true;
                lands[i] = Some(j);
            }
        }
        let mut arms = Vec::new();
        for (i, f) in fa.iter().enumerate() {
            let lhs = pat(self, true, fa, i, fo, "__v_");
            let Some(j) = lands[i] else {
                arms.push(format!("{lhs} => unreachable!(\"salvo: unreachable union arm\")"));
                continue;
            };
            let t = &ta[j];
            // [rs-union-enum] A `Mut`-armed enum's lent form, reached through a
            // reference: reborrowed arm by arm.
            let nested;
            let val = if by_ref.is_some() && self.s.enums.lent_of(f).is_some() {
                nested = self.reborrow_lent("__v_", f);
                nested.as_str()
            } else if by_ref.is_none() {
                "__v_"
            } else if is_copy_ty(f) {
                "*__v_"
            } else if is_proj(f) {
                if is_mut_borrow(f) && is_mut_borrow(t) {
                    "&mut **__v_"
                } else if is_mut_borrow(f) {
                    "&**__v_"
                } else {
                    "*__v_"
                }
            } else if is_mut_borrow(t) {
                "__v_"
            } else if super::is_str_base(f) {
                // [rs-str-borrow] A lent string is a `&str`.
                "String::as_str(__v_)"
            } else if by_ref == Some(true) {
                "&*__v_"
            } else {
                "__v_"
            };
            let rhs = pat(self, false, &ta, j, topt, val);
            arms.push(format!("{lhs} => {rhs}"));
        }
        if fo {
            arms.push(if topt { "None => None".to_string() } else { "None => unreachable!(\"salvo: unreachable union arm\")".to_string() });
        }
        arms.push("#[allow(unreachable_patterns)] _ => unreachable!(\"salvo: unreachable union arm\")".to_string());
        format!("(match {scrut} {{ {} }})", arms.join(", "))
    }

    /// [rs-union-enum] `r`, a reference to the lent form `t` of a `Mut`-armed
    /// enum, as a lent form of its own: each borrow reborrowed (`&mut **`),
    /// so the storage stays usable.
    fn reborrow_lent(&mut self, r: &str, t: &Ty) -> String {
        let arms: Vec<Ty> = t.value_arms().into_iter().cloned().collect();
        let mut ms = Vec::new();
        for (k, a) in arms.iter().enumerate() {
            let p = self.positional_arm(t, arms.len(), k);
            let v = if is_copy_ty(a) {
                "*__u_".to_string()
            } else if self.s.enums.lent_of(a).is_some() {
                self.reborrow_lent("__u_", a)
            } else if is_mut_borrow(a) {
                "&mut **__u_".to_string()
            } else {
                "&**__u_".to_string()
            };
            ms.push(format!("{p}(__u_) => {p}({v})"));
        }
        format!("match {r} {{ {} }}", ms.join(", "))
    }

    /// [rs-opt-borrow] Own a stored union of borrows into the target union
    /// `to`, cloning each borrowed payload into its owned slot. A thin
    /// wrapper over [`Self::convert_union`] with `own = true`; `sarms`/`sopt`
    /// are the storage's value arms and whether it is `Option<…>`.
    fn own_borrowed_union(&mut self, src: &str, sarms: &[Ty], sopt: bool, to: &Ty) -> String {
        let mut from_arms: Vec<Ty> = sarms.to_vec();
        if sopt {
            from_arms.push(Ty::none());
        }
        let from = Ty::union_of(from_arms);
        self.convert_union(src, &from, to, true)
    }

    /// A `Stmt::Narrow`'s binding, by how its storage is held.
    fn narrow_stmt(&mut self, local: &Local, ty: &Ty, from: &Place, from_ty: &Ty, because: &Justification, indent: usize) -> String {
        self.forget_walk(&local.0);
        if let Some(root) = self.f.pos_steps.get(&from.root.0).cloned().filter(|_| from.steps.is_empty()) {
            // [rs-iter-place] A step of a walk held as positions:
            // the position, and the element a handle at it.
            let code = self.narrow(local, &demote_refs(ty), from, &demote_refs(from_ty), because, indent);
            if !self.bind_pos_elem(&local.0, root, ty) {
                self.error(messages::rs_iter_place_unsupported());
            }
            return code;
        }
        if self.f.iter_places.contains(&from.root.0) {
            self.f.iter_places.insert(local.0.clone());
            return self.narrow(local, &demote_refs(ty), from, &demote_refs(from_ty), because, indent);
        }
        self.narrow(local, ty, from, from_ty, because, indent)
    }

    fn narrow(&mut self, local: &Local, ty: &Ty, from: &Place, from_ty: &Ty, because: &Justification, indent: usize) -> String {
        let pad = Self::pad(indent);
        let n = rs_local(&local.0);
        self.f.tys.insert(local.0.clone(), ty.clone());
        self.f.ref_handles.remove(&local.0);
        // [rs-proj-partial] Narrowing a local held as positions: its
        // projection arm is read in its root, a borrow of that root alone;
        // any other arm is the value it holds.
        if from.steps.is_empty() {
            if let Some(p) = self.f.partials.get(&from.root.0).cloned() {
                let ft = salvo_core::types::spread_union_quals(from_ty);
                let arms = ft.value_arms().len();
                if arms >= 2 && !ft.has_none_arm() && ty.strip_quals().value_arms().len() == 1 && !ty.strip_quals().has_none_arm() {
                    let i = arm_of(&ft, ty).unwrap_or(0);
                    let src = rs_local(&from.root.0);
                    let u = self.s.positional_union(arms, i);
                    if let Some(Some(root)) = p.arms.get(&i) {
                        self.f.kinds.insert(local.0.clone(), Kind::Ref);
                        return format!("{pad}let mut {n} = match &{src} {{ {u}(__v_) => __v_.of(&{root}), _ => unreachable!() }};\n");
                    }
                    self.f.kinds.insert(local.0.clone(), Kind::Ref);
                    return format!("{pad}let mut {n} = match &{src} {{ {u}(__v_) => __v_, _ => unreachable!() }};\n");
                }
                self.error(messages::rs_proj_partial_unsupported("a value held as positions, narrowed to more than one arm"));
            }
        }
        // [rs-view] A narrowed view looks where the value it narrows does.
        if from.steps.is_empty() {
            if let Some(v) = self.f.views.get(&rs_local(&from.root.0)).cloned() {
                self.bind_view(&n, ty, v.roots);
            }
        }
        // [rs-path] Narrowing a handle: an optional one, once present, is
        // its path; any other narrowing (a claim) is the same handle.
        if from.steps.is_empty() {
            match self.handle_of(&from.root.0) {
                Some(super::paths::HandleBinding::Optional { var, prefix, pt }) if !ty.strip_quals().has_none_arm() => {
                    let p = self.fresh("h");
                    let mut steps = prefix.steps.clone();
                    steps.extend(self.steps_of_value(&pt, &p));
                    self.bind_handle(&local.0, super::paths::HandleBinding::Total(super::paths::Handle { root: prefix.root, steps }));
                    return format!("{pad}let {p} = {var}.expect(\"salvo: value is absent\");\n");
                }
                Some(super::paths::HandleBinding::Total(h))
                    if from_ty.strip_quals().value_arms().len() >= 2 && ty.strip_quals().value_arms().len() == 1 && !ty.strip_quals().has_none_arm() =>
                {
                    // [rs-path] Narrowing a handle to one arm of a union
                    // element: the place, matched to the arm it holds.
                    let arms = from_ty.strip_quals().value_arms().len();
                    let i = arm_of(from_ty, ty).unwrap_or(0);
                    // Read only: the checker refuses a write through it
                    // (`proj-handle:narrowed-union-write`).
                    let mutable = false;
                    let place = self.render_path(&h.root, &h.steps, mutable);
                    let u = self.arm_pat_skip(from_ty, arms, i, "__v_");
                    let r = if mutable { "&mut " } else { "&" };
                    self.f.kinds.insert(local.0.clone(), if mutable { Kind::RefMut } else { Kind::Ref });
                    return format!("{pad}let mut {n} = match {r}{place} {{ {u} => __v_, _ => unreachable!() }};\n");
                }
                Some(b) => {
                    self.bind_handle(&local.0, b);
                    return String::new();
                }
                None => {}
            }
        }
        // [rs-opt-borrow] Storage holding a union of borrows narrows to the
        // borrow its arm holds.
        let stored = if from.steps.is_empty() { self.f.tys.get(&from.root.0).filter(|t| super::is_borrowed_union(t) && !super::is_borrowed_union(from_ty)).cloned() } else { None };
        if let Some(st) = &stored {
            // [rs-union-enum] An enum with `Mut` arms held as its arms'
            // borrows narrows as that union of borrows does, by position.
            // [rs-union-enum] An enum that is one arm of the storage is that arm.
            let one_enum_arm = self.s.enums.of_ty(ty).is_some() && arm_of(from_ty, ty).is_some();
            let lent_view;
            let ty = match self.s.enums.of_ty(ty) {
                Some((_, _, view)) if !one_enum_arm && self.s.enums.mut_armed(ty) => {
                    lent_view = view.view_ty().into_owned();
                    &lent_view
                }
                _ => ty,
            };
            let (src, _) = self.place_text(from, indent);
            let sarms: Vec<Ty> = st.value_arms().into_iter().cloned().collect();
            let sopt = st.has_none_arm();
            let still_union = !one_enum_arm && (ty.strip_quals().has_none_arm() || ty.strip_quals().value_arms().len() >= 2);
            if still_union {
                // [rs-opt-borrow] The narrow keeps a union (≥2 arms, or one
                // arm plus `None`). A bare alias is right only when nothing
                // has to change: every stored arm is kept (same count), the
                // `None` arm stays (or the target has none to drop), and the
                // target keeps the arms as the stored borrows. Otherwise own
                // the storage into the target union — unwrap the optional
                // when the target drops `None`, map each kept arm, clone each
                // borrowed payload into its owned slot, and send dropped arms
                // to `unreachable!`.
                let drops_none = sopt && !ty.strip_quals().has_none_arm();
                let owns_arms = !is_proj(ty) && sarms.iter().any(is_proj);
                let drops_arms = ty.strip_quals().value_arms().len() != sarms.len();
                if !drops_none && !owns_arms && !drops_arms {
                    if self.f.lent_narrows.contains(&from.root.0) {
                        self.f.lent_narrows.insert(local.0.clone());
                    }
                    self.f.tys.insert(local.0.clone(), st.clone());
                    self.f.kinds.insert(local.0.clone(), Kind::Owned);
                    return format!("{pad}let mut {n} = {src};\n");
                }
                // [rs-opt-borrow] Several arms kept: the union of borrows of
                // the arms kept, the stored borrows moved into it (shared) or
                // reborrowed out of it (`&mut **__v_`, so writes reach the
                // original), as a kept parameter of that type holds them.
                let mutable = self.f.narrowed_mut.contains(&local.0);
                if self.lends_narrow(local, from, ty) {
                    let to = super::borrowed_arms(ty, mutable && sarms.iter().any(is_mut_borrow));
                    let any_mut = sarms.iter().any(is_mut_borrow);
                    let code = if any_mut {
                        let r = if mutable { "&mut " } else { "&" };
                        self.borrow_rewrap(&format!("{r}{src}"), st, &sarms, sopt, ty, &to, Some(mutable), None)
                    } else {
                        self.borrow_rewrap(&src, st, &sarms, sopt, ty, &to, None, None)
                    };
                    let k = if is_mut_borrow_union(&to) { Kind::RefMut } else { Kind::Owned };
                    self.f.lent_narrows.insert(local.0.clone());
                    self.f.tys.insert(local.0.clone(), to);
                    self.f.kinds.insert(local.0.clone(), k);
                    return format!("{pad}let mut {n} = {code};\n");
                }
                if mutable {
                    self.error(if self.f.reassigned.contains(&local.0) { messages::rs_narrow_mut_reassigned_alias(&n) } else { messages::rs_narrow_mut_sub_union(&n) });
                }
                let code = self.own_borrowed_union(&src, &sarms, sopt, ty);
                self.f.tys.insert(local.0.clone(), ty.clone());
                self.f.kinds.insert(local.0.clone(), Kind::Owned);
                return format!("{pad}let mut {n} = {code};\n");
            }
            if !still_union {
                let test = match because {
                    Justification::Test { test } => self.f.test_arms.get(&(test.0, usize::MAX)).cloned(),
                    Justification::Arm { switch, arm } => self.f.test_arms.get(&(switch.0, *arm)).cloned(),
                    Justification::Held { arm, .. } => Some(ArmTest::Arm(*arm)),
                    _ => None,
                };
                let i = match test {
                    Some(ArmTest::Arm(i)) if sarms.len() >= 2 => i,
                    _ if sarms.len() >= 2 => arm_of(from_ty, ty).unwrap_or(0),
                    _ => 0,
                };
                let arm = sarms.get(i).cloned().unwrap_or(Ty::Unknown);
                // [rs-union-enum] An arm that is a `Mut`-armed enum's lent
                // form: the narrowed name holds that lent form, its borrows
                // reborrowed so the storage stays usable.
                if sarms.len() >= 2 && !arm.has_none_arm() && self.s.enums.lent_of(&arm).is_some() {
                    let inner_pat = self.reborrow_lent("__w_", &arm);
                    let mut outer = format!("{}(__w_)", self.positional_arm(st, sarms.len(), i));
                    if sopt {
                        outer = format!("Some({outer})");
                    }
                    self.f.tys.insert(local.0.clone(), arm.clone());
                    self.f.kinds.insert(local.0.clone(), Kind::Owned);
                    return format!("{pad}let mut {n} = match &mut {src} {{ {outer} => {inner_pat}, _ => unreachable!() }};\n");
                }
                // [rs-lent] A lent arm: the narrowed name holds the lend, a
                // mutable one reborrowed so the union stays usable.
                if super::is_lent(&arm) {
                    self.f.tys.insert(local.0.clone(), arm.clone());
                    self.f.kinds.insert(local.0.clone(), Kind::Owned);
                    let var = self.ty(arm.strip_quals());
                    let lm = is_mut(&arm);
                    if sarms.len() < 2 {
                        let take = if lm { format!(".as_mut().map(|__m_| <{var} as crate::lent::LentMut>::reborrow(__m_))") } else { String::new() };
                        return format!("{pad}let mut {n} = {src}{take}.unwrap();\n");
                    }
                    let mut p = format!("{}(__v_)", self.positional_arm(st, sarms.len(), i));
                    if sopt {
                        p = format!("Some({p})");
                    }
                    let code = if lm {
                        format!("match &mut {src} {{ {p} => <{var} as crate::lent::LentMut>::reborrow(__v_), _ => unreachable!() }}")
                    } else {
                        format!("match {src} {{ {p} => __v_, _ => unreachable!() }}")
                    };
                    return format!("{pad}let mut {n} = {code};\n");
                }
                let mutable = is_mut_borrow(&arm);
                // [rs-binder-path] A binder of a `Mut` arm written through is a path into its subject,
                // the arm re-matched at each use, so the subject stays usable between the writes.
                let beside = self.f.arm_binder_roots.contains(&src) && !self.f.reassigned.contains(&local.0) && !self.f.consumed.contains(&local.0);
                if mutable && (sarms.len() >= 2 || sopt) && ((self.writes_arm_binder(&local.0, ty)) || beside) {
                    self.f.arm_binder_roots.insert(src.clone());
                    let root = if from.steps.is_empty() && self.f.kinds.get(&from.root.0) == Some(&Kind::RefMut) { format!("(*{src})") } else { src.clone() };
                    let (mut pat, by_ref, by_mut) = if sarms.len() >= 2 { (format!("{}(__v_)", self.positional_arm(st, sarms.len(), i)), "&**__v_", "&mut **__v_") } else { ("__v_".to_string(), "&*__v_", "&mut *__v_") };
                    if sopt {
                        pat = format!("Some({pat})");
                    }
                    let step = super::paths::SStep::Arm(pat, by_ref.to_string(), by_mut.to_string());
                    self.bind_handle(&local.0, super::paths::HandleBinding::Total(super::paths::Handle { root, steps: vec![step] }));
                    return String::new();
                }
                let k = if is_copy_ty(&arm) { Kind::Owned } else if mutable { Kind::RefMut } else { Kind::Ref };
                self.f.kinds.insert(local.0.clone(), k);
                if sarms.len() < 2 {
                    // A mutable borrow is not `Copy`: reborrowed, so the
                    // optional stays usable after the narrowing.
                    let take = if mutable { ".as_deref_mut()" } else { "" };
                    return format!("{pad}let mut {n} = {src}{take}.unwrap();\n");
                }
                let mut p = format!("{}(__v_)", self.positional_arm(st, sarms.len(), i));
                if sopt {
                    p = format!("Some({p})");
                }
                let code = if mutable {
                    format!("match &mut {src} {{ {p} => &mut **__v_, _ => unreachable!() }}")
                } else if is_copy_ty(&arm) || !is_proj(&arm) {
                    format!("match {src} {{ {p} => __v_, _ => unreachable!() }}")
                } else {
                    format!("match {src} {{ {p} => __v_, _ => unreachable!() }}")
                };
                return format!("{pad}let mut {n} = {code};\n");
            }
        }
        let (src, root_kind) = self.place_text(from, indent);
        let test = match because {
            Justification::Test { test } => self.f.test_arms.get(&(test.0, usize::MAX)).cloned(),
            Justification::Arm { switch, arm } => self.f.test_arms.get(&(switch.0, *arm)).cloned(),
                    Justification::Held { arm, .. } => Some(ArmTest::Arm(*arm)),
            _ => None,
        };
        let from_arms: Vec<Ty> = from_ty.strip_quals().value_arms().into_iter().cloned().collect();
        let nn = from_arms.len();
        let opt = from_ty.strip_quals().has_none_arm();
        if ty.is_none_ty() {
            self.f.kinds.insert(local.0.clone(), Kind::Owned);
            return format!("{pad}let mut {n} = ();\n");
        }
        // No narrowing at all (a value loop that may not assign): the
        // storage, read in place. [rs-union-recursive] Not an arm test's: the
        // payload of a recursive union's arm can be of the union's own type.
        // [tag-ir] A local typed as one tagged arm holds its payload: narrowed to the payload,
        // it is that value, whatever arm test named the arm (the storage's).
        let payload_of_arm = salvo_core::ir::narrows_to_own_payload(from_ty, ty);
        let arm_tested = nn >= 2 && matches!(test, Some(ArmTest::Arm(_))) && !payload_of_arm;
        if alike(ty, from_ty) && !arm_tested {
            if is_copy_ty(ty) {
                self.f.kinds.insert(local.0.clone(), Kind::Owned);
                return format!("{pad}let mut {n} = {src};\n");
            }
            if root_kind == Kind::Owned && from.steps.is_empty() && self.f.consumed.contains(&local.0) {
                self.f.kinds.insert(local.0.clone(), Kind::Owned);
                return format!("{pad}let mut {n} = {src};\n");
            }
            // [rs-binder-path] An alias of a mutable borrow written through (a narrowing of a `Mut`
            // arm of an arm binder's union payload) reborrows it mutably.
            if from.steps.is_empty() && root_kind == Kind::RefMut && is_mut(ty) && self.writes_arm_binder_inside(&local.0, ty) {
                self.f.kinds.insert(local.0.clone(), Kind::RefMut);
                return format!("{pad}let mut {n} = &mut *{src};\n");
            }
            self.f.kinds.insert(local.0.clone(), Kind::Ref);
            let r = if from.steps.is_empty() && matches!(root_kind, Kind::Ref | Kind::RefMut) { format!("&*{src}") } else { format!("&{src}") };
            return format!("{pad}let mut {n} = {r};\n");
        }
        let arm = match test {
            Some(ArmTest::Arm(i)) if nn >= 2 => Some(i),
            _ if nn >= 2 => arm_of(from_ty, ty),
            _ => None,
        };
        // [option-arms] A borrowed binder of the `Some` of an optional whose payload is a union (`is
        // Some u` on a lent `AB?`): the storage is `Option` of the payload's enum, so the binder
        // borrows the enum where it stands.
        if nn >= 2 && arm.is_none() && opt && is_proj(ty) {
            let base_ty = ty.strip_quals();
            let to_arms: Vec<Ty> = base_ty.value_arms().into_iter().cloned().collect();
            let whole = !base_ty.has_none_arm()
                && to_arms.len() == nn
                && to_arms.iter().zip(&from_arms).all(|(t, f)| salvo_core::types::same_repr(t, f))
                && self.s.enums.of_ty(base_ty).is_some();
            if whole && !self.f.consumed.contains(&local.0) && !self.f.captured.contains(&local.0) && !self.f.reassigned.contains(&local.0) {
                let mutable = self.f.narrowed_mut.contains(&local.0);
                if mutable && root_kind == Kind::Ref {
                    let r = rs_local(&from.root.0);
                    self.error(messages::rs_narrow_mut_read_only_arm(&r));
                }
                let r = if mutable { "&mut " } else { "&" };
                self.f.kinds.insert(local.0.clone(), if mutable { Kind::RefMut } else { Kind::Ref });
                return format!("{pad}let mut {n} = match {r}{src} {{ Some(__v_) => __v_, None => unreachable!(\"salvo: value is absent\") }};\n");
            }
        }
        // A sub-union of the storage: rewrapped, owned.
        if nn >= 2 && arm.is_none() {
            let moving = root_kind == Kind::Owned && from.steps.is_empty() && self.f.consumed.contains(&local.0);
            let mutable = self.f.narrowed_mut.contains(&local.0);
            // [rs-opt-borrow] Only lent or read: the union of borrows of the
            // arms kept, each borrowed where it stands in the storage
            // (`match &u { V1(__v_) => Free_AB::V1(__v_), … }`, `&mut u` for
            // a mutable use, so writes reach the storage). It is then held
            // as a kept parameter of that type is.
            if !moving && self.lends_narrow(local, from, ty) {
                if mutable && root_kind == Kind::Ref {
                    let r = rs_local(&from.root.0);
                    self.error(messages::rs_narrow_mut_read_only_arm(&r));
                }
                let to = super::borrowed_arms(ty, mutable);
                let r = if mutable { "&mut " } else { "&" };
                let code = self.borrow_rewrap(&format!("{r}{src}"), from_ty, &from_arms, opt, ty, &to, Some(mutable), None);
                let k = if mutable { Kind::RefMut } else { Kind::Owned };
                self.f.lent_narrows.insert(local.0.clone());
                self.f.tys.insert(local.0.clone(), to);
                self.f.kinds.insert(local.0.clone(), k);
                return format!("{pad}let mut {n} = {code};\n");
            }
            if mutable && !moving {
                self.error(if self.f.reassigned.contains(&local.0) { messages::rs_narrow_mut_reassigned_alias(&n) } else { messages::rs_narrow_mut_sub_union(&n) });
            }
            // [actor-sent] A storage union holding an arm with no `Clone` (a
            // message with a `Reply`) cannot be cloned whole: when the arms
            // kept can, each kept payload is cloned out of a borrow of it
            // instead (`m` narrowed to `.Charge | .Refund` of a protocol
            // whose `.Report` holds a reply).
            if !moving && self.uncloneable(from_ty) {
                let to_arms: Vec<Ty> = ty.strip_quals().value_arms().into_iter().cloned().collect();
                if to_arms.len() >= 2 && !to_arms.iter().any(|a| self.uncloneable(a)) {
                    let mut ms: Vec<String> = Vec::new();
                    for (k, a) in from_arms.iter().enumerate() {
                        let inner = self.arm_pat(from_ty, nn, k, "__v_");
                        let lhs = if opt { format!("Some({inner})") } else { inner };
                        let carried = self.traced_arm(from_ty, k);
                        match to_arms.iter().position(|b| alike(b, a)) {
                            Some(j) => ms.push(format!("{lhs} => {}", self.arm_built_from(ty, to_arms.len(), j, "__v_.clone()", carried))),
                            None => ms.push(format!("{lhs} => unreachable!(\"salvo: unreachable union arm\")")),
                        }
                    }
                    ms.push("#[allow(unreachable_patterns)] _ => unreachable!(\"salvo: unreachable union arm\")".to_string());
                    self.f.kinds.insert(local.0.clone(), Kind::Owned);
                    return format!("{pad}let mut {n} = (match &{src} {{ {} }});\n", ms.join(", "));
                }
            }
            let v = if moving { src.clone() } else { format!("{src}.clone()") };
            let code = self.rewrap(&v, from_ty, ty);
            self.f.kinds.insert(local.0.clone(), Kind::Owned);
            return format!("{pad}let mut {n} = {code};\n");
        }
        // Same representation: an alias of the storage.
        if nn < 2 && !opt {
            let kind = if is_copy_ty(ty) { Kind::Owned } else { root_kind };
            if is_copy_ty(ty) || kind == Kind::Owned {
                let code = if is_copy_ty(ty) { src } else { format!("&{src}") };
                self.f.kinds.insert(local.0.clone(), if is_copy_ty(ty) { Kind::Owned } else { Kind::Ref });
                return format!("{pad}let mut {n} = {code};\n");
            }
            self.f.kinds.insert(local.0.clone(), Kind::Ref);
            let r = if from.steps.is_empty() && matches!(root_kind, Kind::Ref | Kind::RefMut) { format!("&*{src}") } else { format!("&{src}") };
            return format!("{pad}let mut {n} = {r};\n");
        }
        let i = arm.unwrap_or(0);
        let arm_at = if nn >= 2 { self.arm_path_raw(from_ty, nn, i) } else { String::new() };
        // [rs-union-recursive] A boxed arm's binding is its box: the payload is read through it.
        let boxed = nn >= 2 && self.s.enums.boxed(from_ty, i);
        let (by_ref, by_mut, moved, copied, cloned) = if boxed { ("&**__v_", "&mut **__v_", "*__v_", "**__v_", "(**__v_).clone()") } else { ("__v_", "__v_", "__v_", "*__v_", "__v_.clone()") };
        // [rs-trace-hidden-field] The trace of a `Result`'s `Err` is not the binder's: a narrowing that
        // needs it reads it first (the `Stmt::Narrow` arm, through [`Self::trace_of`]).
        let rest = if nn >= 2 && self.traced_arm(from_ty, i) { ", .." } else { "" };
        let pat = |_: usize, inner: &str| -> String {
            let p = if arm_at.is_empty() { inner.to_string() } else { format!("{arm_at}({inner}{rest})") };
            if opt { format!("Some({p})") } else { p }
        };
        let copy_or_ref = is_copy_ty(ty) || is_proj(ty);
        let owned_root = root_kind == Kind::Owned && !self.through_ref(from);
        let enum_lent_mut = from.steps.is_empty() && root_kind == Kind::RefMut && self.s.enums.of_ty(from_ty).is_some();
        let moves = !copy_or_ref && owned_root && self.f.consumed.contains(&local.0);
        // Whether the storage's arm holds a borrow itself (an `Option<&T>`),
        // or the borrow comes from reading owned storage in place.
        let arm_holds_ref = from_arms.get(i).is_some_and(|a| is_proj(a));
        // [rs-binder-path] A binder of a `Mut` arm written through is a path into its subject, the arm
        // re-matched at each use, so the subject stays usable between the writes (no `&mut` is held).
        let beside = self.f.arm_binder_roots.contains(&src) && !self.f.reassigned.contains(&local.0) && !self.f.consumed.contains(&local.0);
        // A read-only binder whose payload holds a `Mut` field (or `Mut` arms) written through is one
        // too: the write reaches the subject through its `Mut` parts.
        // So is one whose arm holds `Mut` elements over storage it may write, which a walk writes in
        // place (`for p in g { p.n += 1 }`, a walk a `lent_mut` parameter lends mutably).
        let walked = nn >= 2 && !self.f.consumed.contains(&local.0) && !self.f.reassigned.contains(&local.0) && super::decls::ty_carries_mut(ty);
        let inside = !is_mut(ty) && is_proj(ty) && !is_copy_ty(ty) && matches!(root_kind, Kind::RefMut | Kind::Owned) && (self.writes_arm_binder_inside(&local.0, ty) || walked);
        if (nn >= 2 || opt) && (is_mut(ty) || inside) && !arm_holds_ref && (self.writes_arm_binder(&local.0, ty) || inside || beside) {
            self.f.arm_binder_roots.insert(src.clone());
            let root = if from.steps.is_empty() && root_kind == Kind::RefMut { format!("(*{src})") } else { src.clone() };
            let (by_ref, by_mut) = if nn >= 2 { (by_ref, by_mut) } else { ("&*__v_", "&mut *__v_") };
            let step = super::paths::SStep::Arm(pat(i, "__v_"), by_ref.to_string(), by_mut.to_string());
            self.bind_handle(&local.0, super::paths::HandleBinding::Total(super::paths::Handle { root, steps: vec![step] }));
            return String::new();
        }
        let (code, kind) = if is_proj(ty) && !arm_holds_ref && !is_copy_ty(ty) {
            if is_mut_borrow(ty) {
                let code = if nn >= 2 { format!("match &mut {src} {{ {} => {by_mut}, _ => unreachable!() }}", pat(i, "__v_")) } else { format!("{src}.as_mut().unwrap()") };
                (code, Kind::RefMut)
            } else {
                let code = if nn >= 2 { format!("match &{src} {{ {} => {by_ref}, _ => unreachable!() }}", pat(i, "__v_")) } else { format!("{src}.as_ref().unwrap()") };
                (code, Kind::Ref)
            }
        } else if copy_or_ref {
            let k = if is_copy_ty(ty) { Kind::Owned } else if is_mut_borrow(ty) { Kind::RefMut } else { Kind::Ref };
            let code = if nn >= 2 {
                if is_proj(ty) && is_mut(ty) && owned_root {
                    format!("match {src} {{ {} => {moved}, _ => unreachable!() }}", pat(i, "__v_"))
                } else {
                    format!("match &{src} {{ {} => {copied}, _ => unreachable!() }}", pat(i, "__v_"))
                }
            } else if is_proj(ty) && is_mut(ty) {
                if owned_root { format!("{src}.unwrap()") } else { format!("{src}.as_deref_mut().unwrap()") }
            } else if root_kind == Kind::Ref || root_kind == Kind::RefMut || !from.steps.is_empty() {
                format!("{src}.unwrap()")
            } else {
                format!("{src}.unwrap()")
            };
            (code, k)
        } else if moves {
            let code = if nn >= 2 { format!("match {src} {{ {} => {moved}, _ => unreachable!() }}", pat(i, "__v_")) } else { format!("{src}.unwrap()") };
            (code, Kind::Owned)
        } else if self.f.reassigned.contains(&local.0) {
            // [rs-narrow-mut] An `is` binding reassigned as a whole is its
            // own local: a clone of the arm, so the write leaves the subject
            // as it was (a narrowed *name*'s writes go to its storage
            // [ir-narrow] and never reach here). Written through as well, it
            // would have to be both that copy and a borrow of the subject.
            if self.f.lent_mut.contains(&local.0) || self.f.written_through.contains(&local.0) || (nn >= 2 && super::decls::ty_carries_mut(ty)) {
                self.error(messages::rs_narrow_mut_reassigned_alias(&n));
            }
            let code = if nn >= 2 { format!("match &{src} {{ {} => {cloned}, _ => unreachable!() }}", pat(i, "__v_")) } else { format!("{src}.as_ref().unwrap().clone()") };
            (code, Kind::Owned)
        } else if self.f.lent_mut.contains(&local.0) || self.f.written_through.contains(&local.0) || (enum_lent_mut && nn >= 2) || (nn >= 2 && root_kind != Kind::Ref && super::decls::ty_carries_mut(ty)) {
            // [rs-narrow-mut] A narrowing written through (`p.n = …` with `p`
            // narrowed from a `Mut Inner?`) borrows the storage `&mut`, as
            // one lent `Mut` does; so does every arm of an enum lent `&mut`
            // [rs-union-enum], whose arms are the caller's to write; so does
            // an arm holding `Mut` elements, which a walk writes in place.
            if root_kind == Kind::Ref {
                let r = rs_local(&from.root.0);
                self.error(messages::rs_narrow_mut_read_only_arm(&r));
            }
            let target = if from.steps.is_empty() && root_kind == Kind::RefMut { format!("*{src}") } else { src.clone() };
            let code = if nn >= 2 { format!("match &mut {target} {{ {} => {by_mut}, _ => unreachable!() }}", pat(i, "__v_")) } else { format!("{src}.as_mut().unwrap()") };
            (code, Kind::RefMut)
        } else {
            let code = if nn >= 2 { format!("match &{src} {{ {} => {by_ref}, _ => unreachable!() }}", pat(i, "__v_")) } else { format!("{src}.as_ref().unwrap()") };
            (code, Kind::Ref)
        };
        self.f.kinds.insert(local.0.clone(), kind);
        format!("{pad}let mut {n} = {code};\n")
    }

    /// [rs-union-enum] Whether `st`, a borrow of an enum (`Verdict<T> in v`, an arm binder's),
    /// is read as that same enum `to`: the reference itself, no arm-by-arm lend.
    fn same_enum_borrowed(&self, st: &Ty, to: &Ty) -> bool {
        is_proj(st)
            && !to.is_proj()
            && matches!((self.s.enums.of_ty(st), self.s.enums.of_ty(to)), (Some((a, _, _)), Some((b, _, _))) if a == b)
            && st.strip_top_proj().strip_quals() == to.strip_quals()
    }

    /// [rs-binder-path] Whether the read-only binder `local` is written through a `Mut` part of its
    /// payload (a `Mut` field, a `Mut` arm of a union payload).
    fn writes_arm_binder_inside(&self, local: &str, ty: &Ty) -> bool {
        (self.f.written_through.contains(local) || self.f.lent_mut.contains(local) || self.f.narrowed_mut.contains(local) || self.f.lent_inside.contains(local)) && !self.f.consumed.contains(local) && !self.f.reassigned.contains(local) && (self.s.holds_mut_field(ty) || salvo_core::ir::mut_fields::holds_mut_below_arm(ty) || ty.value_arms().iter().any(|a| is_mut(a)))
    }

    /// [rs-binder-path] Whether a binder of a `Mut` arm is written through (or lent `Mut`) without
    /// taking its payload out of the subject: a projection of it, or over an owned subject a binder
    /// the flow pass left borrowing (nothing moved it).
    fn writes_arm_binder(&self, local: &str, ty: &Ty) -> bool {
        is_mut(ty) && (self.f.written_through.contains(local) || self.f.lent_mut.contains(local)) && (is_proj(ty) || (!self.f.consumed.contains(local) && !self.f.reassigned.contains(local)))
    }

    fn for_each(&mut self, local: &Local, ty: &Ty, iterable: &Expr, body: &Block, indent: usize) -> String {
        let pad = Self::pad(indent);
        let n = rs_local(&local.0);
        self.f.tys.insert(local.0.clone(), ty.clone());
        self.f.ref_handles.remove(&local.0);
        self.f.partials.remove(&local.0);
        // [rs-proj-partial] An element read after a change to one of its
        // roots: the list walked is held as positions, each element a tuple
        // of positions in the list's roots.
        if self.f.need_positions.contains(&local.0) {
            if let Some(code) = self.partial_for(local, ty, iterable, body, indent) {
                self.f.positioned.insert(local.0.clone());
                return code;
            }
            if self.f.spared.contains(&local.0) {
                self.f.unpositioned.insert(local.0.clone());
            }
        }
        // [rs-view] Each element of a list of views looks into the list's root.
        self.f.views.remove(&n);
        if let ExprKind::Read { place, .. } = &iterable.kind {
            let text = rs_local(&place.root.0);
            if place.steps.is_empty() && self.s.view_in(ty).is_some() {
                if let Some(v) = self.f.views.get(&text).cloned() {
                    self.bind_view(&n, ty, v.roots);
                }
            } else if self.s.view_in(ty).is_some() && self.f.views.contains_key(&text) {
                // A list of views held in a view's field: the same root.
                let mut pre = Vec::new();
                match self.view_root_of(iterable, indent, &mut pre) {
                    Some(_) if !pre.is_empty() => self.error(messages::rs_view_unsupported("a list of views walked whose root is computed here")),
                    Some(root) => self.bind_view(&n, ty, root),
                    None => {}
                }
            }
        }
        // [rs-pos-list] Over a list of positions, each element is a handle
        // into the list's root: `squad[hurt[i]]`.
        if let ExprKind::Read { place, .. } = &iterable.kind {
            if place.steps.is_empty() {
                if let Some(root) = self.f.pos_lists.get(&place.root.0).cloned() {
                    let i = self.fresh("pi");
                    let list = rs_local(&place.root.0);
                    let mut steps = root.steps.clone();
                    steps.push(super::paths::SStep::Dyn(super::paths::PStep::Index, format!("{list}[{i}]")));
                    let saved = (self.f.kinds.clone(), self.f.ref_handles.clone());
                    self.bind_handle(&local.0, super::paths::HandleBinding::Total(super::paths::Handle { root: root.root.clone(), steps }));
                    let b = self.stmts(&body.stmts, indent + 1);
                    self.f.kinds = saved.0;
                    self.f.ref_handles = saved.1;
                    return format!("{pad}for {i} in 0..{list}.len() {{\n{b}{pad}}}\n");
                }
            }
        }
        if is_pos_list(&iterable.ty) {
            self.error(messages::rs_pos_list_unsupported("walked here"));
        }
        let over_list = matches!(iterable.ty.strip_quals(), Ty::Named { name, .. } if name == "List" || name == "Deque") || matches!(iterable.ty.strip_quals(), Ty::Array(_));
        // [rs-path] [proj-anchor] A writable element of a list the body also
        // names (reads it, lends it beside the element): an `iter_mut()`
        // would hold the list for the whole loop, so the loop goes by
        // position and the element is the path to it (`squad[__i]`), each
        // use borrowing the list only for itself.
        // [struct-field-canbe-mut] So does an element whose `Mut` field the
        // body writes, or one of a list the body writes in place (hands to
        // a writer).
        let list_written = match &iterable.kind {
            ExprKind::Read { place, .. } => self.s.holds_mut_field(&iterable.ty) && body.stmts.iter().any(|s| stmt_writes(s, &place.root.0, &place.steps, &self.s.decls, &self.f.tys)),
            _ => false,
        };
        let writes_mut_field = is_proj(ty) && !is_mut(ty) && self.s.holds_mut_field(ty) && (self.f.writes.contains(&local.0) || list_written);
        if over_list && is_proj(ty) && (is_mut(ty) || writes_mut_field) && !matches!(ty.strip_quals(), Ty::Var(_)) {
            if let ExprKind::Read { place, consume: false, .. } = &iterable.kind {
                let root = place.root.clone();
                let mut names_root = false;
                walk_block(body, &mut |_| {}, &mut |e| {
                    if let ExprKind::Read { place, .. } = &e.kind {
                        if place.root == root {
                            names_root = true;
                        }
                    }
                });
                let mut pre = Vec::new();
                let h = if names_root { self.anchor_handle(iterable, indent, &mut pre).filter(|_| pre.is_empty()) } else { None };
                if let Some(h) = h {
                    let i = self.fresh("li");
                    let a = self.render_path(&h.root, &h.steps, false);
                    let mut steps = h.steps.clone();
                    steps.push(super::paths::SStep::Dyn(super::paths::PStep::Index, i.clone()));
                    let saved = (self.f.kinds.clone(), self.f.ref_handles.clone());
                    self.bind_handle(&local.0, super::paths::HandleBinding::Total(super::paths::Handle { root: h.root.clone(), steps }));
                    let b = self.stmts(&body.stmts, indent + 1);
                    self.f.kinds = saved.0;
                    self.f.ref_handles = saved.1;
                    return format!("{pad}for {i} in 0..{a}.len() {{\n{b}{pad}}}\n");
                }
            }
        }
        // [rs-loc] [rs-path] Over a list in the anchor, a locator loops by
        // position: each element is the path to it.
        if self.f.loc.is_some() && is_proj(ty) && over_list {
            let mut pre = Vec::new();
            if let Some(h) = self.anchor_handle(iterable, indent, &mut pre).filter(|_| pre.is_empty()) {
                let i = self.fresh("li");
                let a = self.render_path(&h.root, &h.steps, false);
                let saved = self.f.kinds.clone();
                self.f.kinds.insert(local.0.clone(), Kind::Ref);
                let mut steps = h.steps.clone();
                steps.push(super::paths::SStep::Dyn(super::paths::PStep::Index, i.clone()));
                self.f.loc_index.insert(local.0.clone(), super::paths::Handle { root: h.root.clone(), steps });
                let b = self.stmts(&body.stmts, indent + 1);
                self.f.kinds = saved;
                return format!("{pad}for {i} in 0..{a}.len() {{\n{}let {n} = &{a}[{i}];\n{b}{pad}}}\n", Self::pad(indent + 1));
            }
        }
        let it_ty = iterable.ty.strip_quals().clone();
        let consumed = matches!(&iterable.kind, ExprKind::Read { consume: true, .. }) || !matches!(iterable.kind, ExprKind::Read { .. } | ExprKind::DropMut { .. });
        // [rs-canbe-proj] An element of a type parameter handed to a writing
        // position (`f: (x: Mut T)`): the list is walked mutably, so a `Mut`
        // element is `&mut` and a position resolves against its root
        // mutably.
        let mut writer = None;
        if over_list && is_proj(ty) && !is_mut(ty) && matches!(ty.strip_quals(), Ty::Var(_)) && hands_to_writer(body, &local.0, &self.s.decls, &self.f.tys) {
            if is_mut(&iterable.ty) {
                let b = self.borrow_mut(iterable, indent);
                writer = Some((format!("({b}).iter_mut()"), Kind::RefMut));
            } else {
                let shown = bare(peel_wrappers(iterable)).map(|l| l.0.clone()).unwrap_or_else(|| "the list".to_string());
                self.error(messages::rs_canbe_proj_elem_written(&shown));
            }
        }
        // [struct-field-canbe-mut] An element holding a `Mut` field the
        // body writes (`t.p.hp = 1`, or hands on to a writer): the list is
        // walked mutably, as a list of `Mut` elements is, and is lent
        // mutably for it (its parameter is, [fn-param-mode]).
        if writer.is_none() && over_list && is_proj(ty) && !is_mut(ty) && self.s.holds_mut_field(ty) && self.f.writes.contains(&local.0) {
            let b = self.borrow_mut(iterable, indent);
            writer = Some((format!("({b}).iter_mut()"), Kind::RefMut));
        }
        let (head, kind) = match &it_ty {
            _ if writer.is_some() => writer.take().unwrap(),
            Ty::Named { name, .. } if name == "Str" => {
                let r = self.raw(iterable, indent);
                (format!("{r}.chars()"), Kind::Owned)
            }
            Ty::Named { name, .. } if name == "List" || name == "Deque" => self.vec_iter(iterable, ty, consumed, indent),
            Ty::Array(_) => self.vec_iter(iterable, ty, consumed, indent),
            Ty::Named { name, .. } => {
                // [platform-iterable] a host type's own iteration.
                match self.s.symbols.key_modules.get(name.as_str()).map(|m| (*m).clone()) {
                    Some(m) => {
                        let suffix = salvo_core::naming::each_suffix(self.s.program, &m, name);
                        let host = format!("crate::{}", crate::emit::host_mod_name(&m));
                        if is_proj(ty) && is_mut(ty) {
                            let b = self.borrow_mut(iterable, indent);
                            (format!("{host}::each_mut{suffix}({b})"), Kind::RefMut)
                        } else if is_proj(ty) {
                            let b = self.borrow(iterable, indent);
                            (format!("{host}::each{suffix}({b})"), Kind::Ref)
                        } else if consumed {
                            let v = self.value(iterable, indent);
                            (format!("{host}::into_each{suffix}({v})"), Kind::Owned)
                        } else {
                            // The host's items may be borrows or values.
                            let b = self.borrow(iterable, indent);
                            (format!("{host}::each{suffix}({b}).map(|__x_| __x_.clone())"), Kind::Owned)
                        }
                    }
                    None => {
                        self.error(messages::rs_iter_pass_no_iteration(&name));
                        ("std::iter::empty()".to_string(), Kind::Owned)
                    }
                }
            }
            other @ (Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. }) => {
                self.error(messages::rs_iter_pass_no_iteration(&other));
                ("std::iter::empty()".to_string(), Kind::Owned)
            },
            other => {
                self.error(messages::rs_iter_pass_no_iteration(&other));
                ("std::iter::empty()".to_string(), Kind::Owned)
            }
        };
        let saved = self.f.kinds.clone();
        self.f.kinds.insert(local.0.clone(), kind);
        let b = self.stmts(&body.stmts, indent + 1);
        self.f.kinds = saved;
        format!("{pad}for mut {n} in {head} {{\n{b}{pad}}}\n")
    }

    /// [rs-loc] [rs-path] In a locator, a `for` over a place of the anchor
    /// goes through the walk's own maker and step: a pass made over the
    /// place by a fn whose result is a walk rooted at its one parameter
    /// (`iter(bucket)`, the program's or std's) is noted with the place's
    /// handle, and a step of it handing out places (`hands_out_places`)
    /// with its walk, for [`Self::bind_loc_step`]. The place is evaluated
    /// once: a name or a field path off one stands for its handle; a
    /// locator's call (`get(m.buckets, i) ?: unreachable!()`) is bound
    /// first, as `let bucket = …` would bind it, and the statement answered
    /// to render instead of `s` makes the walk over that bound handle (the
    /// binding's statements answered too). A list of positions is not walked
    /// as places: its steps answer positions.
    fn note_loc_walk(&mut self, s: &Stmt, indent: usize) -> (String, Option<Stmt>) {
        let none = (String::new(), None);
        let Stmt::Let { local, ty, value, .. } = s else { return none };
        if self.f.reassigned.contains(&local.0) {
            return none;
        }
        let ExprKind::Call { target: FnRef::Decl(id), args, .. } = &peel_wrappers(value).kind else { return none };
        let Some(g) = self.s.fn_decl(id) else { return none };
        // A step: its walk argument a noted pass.
        if let Some(e) = g.hands_out_places {
            if args.len() == e + 1 {
                if let Some(w) = bare(peel_wrappers(&args[e])).filter(|w| self.f.loc_walks.contains_key(&w.0)) {
                    self.f.loc_steps.insert(local.0.clone(), w.0.clone());
                }
            }
            return none;
        }
        // A maker: one parameter, its result a walk rooted at it, over
        // places (not positions).
        if g.effect_params != 0 || g.implicit_params != 0 || g.params.len() != 1 || args.len() != 1 {
            return none;
        }
        let Ty::Named { roots, args: targs, .. } = ty.strip_quals() else { return none };
        if roots.is_empty() || targs.first().is_none_or(|a| a.is_proj()) || sig::ret_roots(sig::Sig::of(g)) != [0] {
            return none;
        }
        let mut subject = &args[0];
        while let ExprKind::DropMut { value } | ExprKind::UnwrapArm { value, .. } | ExprKind::WrapArm { value, .. } = &subject.kind {
            subject = value;
        }
        if is_pos_list(&subject.ty) {
            return none;
        }
        let named = matches!(&subject.kind, ExprKind::Read { place, .. } if place.steps.iter().all(|st| matches!(st, Step::Field(_) | Step::Tuple(_))));
        let mut pre = Vec::new();
        let Some(h) = self.anchor_handle(subject, indent, &mut pre) else { return none };
        if pre.is_empty() && !named {
            return none;
        }
        self.f.loc_walks.insert(local.0.clone(), (h.clone(), subject.ty.clone()));
        if pre.is_empty() {
            return none;
        }
        let bound = self.fresh("ws");
        self.bind_handle(&bound, super::paths::HandleBinding::Total(h));
        self.f.tys.insert(bound.clone(), subject.ty.clone());
        let read = Expr { ty: subject.ty.clone(), span: subject.span, kind: ExprKind::Read { place: Place { root: Local(bound), steps: Vec::new() }, consume: false, moved: false } };
        let mut rep = s.clone();
        let Stmt::Let { value, .. } = &mut rep else { unreachable!() };
        let ExprKind::Call { args, .. } = &mut peel_wrappers_mut(value).kind else { unreachable!("peel_wrappers_mut peels what peel_wrappers does") };
        args[0] = read;
        (pre.iter().map(|l| format!("{}{l}\n", Self::pad(indent))).collect(), Some(rep))
    }

    /// [rs-loc] [rs-path] After `s`, in a locator: the narrow of a noted
    /// step to the place it hands out binds that place's position, the path
    /// the locator answers when it returns it. The step's borrow is recovered
    /// as an index into the sequence holding the walked place's elements
    /// (`crate::seq::index_in`, from the two addresses, O(1)), the one path
    /// the type definitions give from the place to an element of the walk's
    /// type, ending at its only index; any other shape binds nothing, and
    /// answering the element is refused. A name bound to the element is the
    /// same place, unless it is assigned again or captured.
    fn bind_loc_step(&mut self, s: &Stmt, indent: usize) -> String {
        use super::paths::{compose_ranges, PStep, SStep};
        match s {
            // A name assigned again or captured would answer the place it
            // was bound to, not the one it holds: it is no position.
            Stmt::Let { local, value, .. } if !self.f.reassigned.contains(&local.0) && !self.f.captured.contains(&local.0) => {
                if let Some(h) = bare(peel_wrappers(value)).and_then(|v| self.f.loc_index.get(&v.0)).cloned() {
                    self.f.loc_index.insert(local.0.clone(), h);
                }
                String::new()
            }
            Stmt::Narrow { local, ty, from, .. } if from.steps.is_empty() && is_proj(ty) => {
                let Some(walk) = self.f.loc_steps.get(&from.root.0).cloned() else { return String::new() };
                let Some((h, container)) = self.f.loc_walks.get(&walk).cloned() else { return String::new() };
                let shape = match self.s.path_ty(&container, &salvo_core::ir::build::refs::storage(ty)) {
                    Ok(pt) if pt.shapes.len() == 1 => pt.shapes[0].clone(),
                    _ => return String::new(),
                };
                let Some((PStep::Index, fields)) = shape.split_last().map(|(l, f)| (l.clone(), f.to_vec())) else { return String::new() };
                let mut steps = compose_ranges(&h.steps);
                for st in &fields {
                    steps.push(match st {
                        PStep::Field(f) => SStep::Field(f.clone()),
                        PStep::Tuple(i) => SStep::Tuple(*i),
                        _ => return String::new(),
                    });
                }
                let seq = self.render_path(&h.root, &steps, false);
                let i = self.fresh("li");
                // Over a run of a sequence (`list.items[0..list.len]`), the
                // index is the run's start on.
                match steps.last().cloned() {
                    Some(SStep::Dyn(PStep::Range, q)) => {
                        steps.pop();
                        steps.push(SStep::Dyn(PStep::Index, format!("({q}.0 + {i})")));
                    }
                    _ => steps.push(SStep::Dyn(PStep::Index, i.clone())),
                }
                self.f.loc_index.insert(local.0.clone(), super::paths::Handle { root: h.root, steps });
                format!("{}let {i} = crate::seq::index_in(&{seq}, {});\n", Self::pad(indent), rs_local(&local.0))
            }
            _ => String::new(),
        }
    }

    fn vec_iter(&mut self, iterable: &Expr, elem: &Ty, consumed: bool, indent: usize) -> (String, Kind) {
        if is_proj(elem) && is_mut(elem) {
            let b = self.borrow_mut(iterable, indent);
            return (format!("({b}).iter_mut()"), Kind::RefMut);
        }
        if is_proj(elem) {
            let r = self.raw(iterable, indent);
            return (format!("{r}.iter()"), Kind::Ref);
        }
        if is_copy_ty(elem) {
            let r = self.raw(iterable, indent);
            return (format!("{r}.iter().copied()"), Kind::Owned);
        }
        if consumed {
            let v = self.value(iterable, indent);
            return (format!("{v}.into_iter()"), Kind::Owned);
        }
        let r = self.raw(iterable, indent);
        (format!("{r}.iter().cloned()"), Kind::Owned)
    }

    // ------------------------------------------------------------- calls --

    /// The arguments of a call, by the callee's parameters.
    pub(crate) fn args(&mut self, params: &[Param], args: &[Expr], fn_pos: FnPos, indent: usize) -> Vec<String> {
        let mut out = Vec::new();
        for (i, a) in args.iter().enumerate() {
            let Some(p) = params.get(i) else {
                out.push(self.value(a, indent));
                continue;
            };
            out.push(self.arg(a, p, fn_pos, indent));
        }
        out
    }

    /// A call's arguments, with [rs-mut-arg-hoist]: a value read of a place
    /// a `LentMut` argument also borrows is evaluated first, into a temp.
    pub(crate) fn call_args(&mut self, params: &[Param], args: &[Expr], indent: usize) -> (Vec<String>, Vec<String>) {
        self.call_args_with(params, args, &[], indent)
    }

    /// [rs-generic-proj] A call binding free variables to positions
    /// (the Rust rendering record §2.1, §3): each handle argument passed as its
    /// position; with call-site callbacks, every other argument that is not
    /// effect-free evaluated first, in source order, into a temporary,
    /// so building the closures over the roots last keeps the order of
    /// effects; each callback that is not a lambda wrapped in a closure over
    /// the positions, resolving each in its container.
    fn free_args(&mut self, free: &super::generic_proj::FreePlan, ps: &[Param], args: &[Expr], lets: &mut Vec<String>, a: &mut [String], indent: usize) {
        use super::generic_proj::CbKind;
        for (i, code) in &free.handles {
            if *i < a.len() {
                // [rs-lent] A position at a kept type variable is its own
                // lent form (`usize`; `&mut usize` lent mutably).
                let lent = ps.get(*i).filter(|p| super::is_lent(&p.ty));
                a[*i] = if lent.is_some_and(|p| !is_mut(&p.ty)) {
                    code.clone()
                } else if ps.get(*i).is_some_and(|p| p.mode == PassMode::LentMut) || lent.is_some() {
                    format!("&mut {{ {code} }}")
                } else {
                    format!("&{code}")
                };
            }
        }
        // [rs-iter-place] A step fill over a walk of positions: the step,
        // its answered position copied out.
        for &j in &free.fills {
            if j >= a.len() {
                self.error(messages::rs_iter_place_unsupported());
                continue;
            }
            let t = self.s.unalias(&ps[j].ty);
            let step = self.fill_step(&t, &args[j], indent);
            let Some((nid, n, fxs)) = step else {
                self.error(messages::rs_iter_place_unsupported());
                continue;
            };
            let next = self.fn_path(&nid);
            let Some(g) = self.s.fn_decl(&nid).filter(|g| !self.bundled_fn(g)) else {
                self.error(messages::rs_iter_place_call(&self.s.ir.ref_name(&nid), "is a step taking a root bundle, over a walk of positions"));
                continue;
            };
            let ret = g.ret.clone();
            let effects = g.effect_params;
            let xs: Vec<String> = (0..n).map(|k| format!("__p{k}_")).collect();
            let fx: Vec<String> = fxs.iter().take(effects).map(|x| match x {
                Ok(k) => format!("__p{k}_"),
                Err(code) => code.clone(),
            }).collect();
            let held = format!("(*__p{}_)", n.saturating_sub(1));
            let call = self.step_through(&super::rooted::WalkShape::Stored, &ret, &held, "", |w| {
                let mut xa = fx.clone();
                xa.push(w.to_string());
                format!("{next}({})", xa.join(", "))
            });
            match call {
                Some(c) => a[j] = format!("&mut |{}| {c}", xs.join(", ")),
                None => self.error(messages::rs_iter_place_unsupported()),
            }
        }
        if free.cbs.is_empty() {
            return;
        }
        // [fn-callback-as-is] A fn value whose own parameter writes, at a
        // bare position variable of its slot (`each(hurt, bump)` with `bump(p:
        // Mut Player)`): it is handed the element `&mut`, as a writing
        // lambda is the position.
        let writes = |s: &Self, j: usize| -> Vec<usize> {
            let Ty::Fn { params: sp, .. } = s.s.unalias(&ps[j].ty).strip_quals().clone() else { return Vec::new() };
            (0..sp.len())
                .filter(|&k| free.pos.iter().any(|p| super::generic_proj::bare_plain(&sp[k], &p.var)) && s.value_writes_param(&args[j], k))
                .collect()
        };
        // A callback that is not a lambda, rendered over the elements.
        let over_elems = |s: &mut Self, j: usize| {
            let saved = s.f.call_subst.clone();
            for p in &free.pos {
                s.f.call_subst.insert(p.var.clone(), p.elem.clone());
            }
            let w = writes(s, j);
            let c = if w.is_empty() {
                s.arg(&args[j], &ps[j], FnPos::Param, indent)
            } else {
                let mut slot = ps[j].clone();
                slot.ty = grant_mut(&s.s.unalias(&ps[j].ty), &w);
                s.arg(&args[j], &slot, FnPos::Param, indent)
            };
            s.f.call_subst = saved;
            c
        };
        for j in 0..args.len().min(a.len()) {
            let cb = free.cbs.iter().find(|c| c.idx == j).map(|c| c.kind);
            if matches!(cb, Some(CbKind::Lambda | CbKind::Wrap)) || free.at_slots.contains(&j) || free.handles.iter().any(|(i, _)| *i == j) {
                continue;
            }
            if free.copied.contains(&j) {
                let v = self.value(&args[j], indent);
                let t = self.fresh("arg");
                lets.push(format!("let {t} = {v};"));
                a[j] = if a[j].starts_with('&') { format!("&{t}") } else { t };
                continue;
            }
            if cb == Some(CbKind::Computed) {
                a[j] = over_elems(self, j);
            } else if effect_free(&args[j]) || a[j].chars().all(|c| c.is_alphanumeric() || c == '_') {
                continue;
            }
            let t = self.fresh("arg");
            lets.push(format!("let {t} = {};", a[j]));
            a[j] = t;
        }
        for cb in &free.cbs {
            if cb.kind == CbKind::Lambda {
                continue;
            }
            let inner = if cb.kind == CbKind::Wrap { over_elems(self, cb.idx) } else { a[cb.idx].clone() };
            let t = grant_mut(&self.s.unalias(&ps[cb.idx].ty), &writes(self, cb.idx));
            let Ty::Fn { params, effects, .. } = t.strip_quals() else { continue };
            let mut xs = Vec::new();
            let mut call = Vec::new();
            for k in 0..salvo_core::threaded_effects(effects).len() {
                xs.push(format!("__f{k}_"));
                call.push(format!("__f{k}_"));
            }
            let declared = self.s.unalias(&ps[cb.idx].ty);
            for (j, x) in params.iter().enumerate() {
                let n = format!("__x{j}_");
                xs.push(n.clone());
                match free.pos.iter().find(|p| super::generic_proj::bare_plain(x, &p.var)) {
                    Some(p) => {
                        let m = fn_ty_param_mode(t.strip_quals(), j) == PassMode::LentMut;
                        let c = self.render_path(&p.root.root, &p.root.steps, m);
                        // [rs-lent] A position arrives in its lent form (the
                        // index itself, or `&mut usize`), and the element is
                        // handed on lent.
                        let slot_mode = fn_ty_param_mode(declared.strip_quals(), j);
                        if super::lends_var(x) && slot_mode != PassMode::Moved {
                            let at = if slot_mode == PassMode::LentMut { format!("*{n}") } else { n.clone() };
                            call.push(if m { format!("crate::lent::LentMutAt::lend_mut(&mut {c}[{at}])") } else { format!("crate::lent::LentAt::lend(&{c}[{at}])") });
                            continue;
                        }
                        call.push(format!("&{}{c}[*{n}]", if m { "mut " } else { "" }));
                    }
                    None => call.push(n),
                }
            }
            a[cb.idx] = format!("&mut |{}| ({inner})({})", xs.join(", "), call.join(", "));
        }
    }

    /// [fn-callback-as-is] Whether the fn value `e` writes through its
    /// parameter `k` (effects not counted): a declared fn's lent mutably,
    /// another value's by its type's contract.
    pub(crate) fn value_writes_param(&self, e: &Expr, k: usize) -> bool {
        let x = peel_wrappers(e);
        if let ExprKind::FnValue(FnRef::Decl(id)) = &x.kind {
            return self.s.fn_decl(id).is_some_and(|f| f.params.get(f.effect_params + k).is_some_and(|p| p.mode == PassMode::LentMut));
        }
        match self.s.unalias(&x.ty).strip_quals() {
            Ty::Fn { contract: Some(c), .. } => c.get(k).is_some_and(|c| c.kept && c.mutable),
            _ => false,
        }
    }

    fn call_args_with(&mut self, params: &[Param], args: &[Expr], extra: &[String], indent: usize) -> (Vec<String>, Vec<String>) {
        // [rs-elem-mut] [rs-path] Two mutable handles into one container,
        // proven apart: one split borrow, where their paths diverge.
        let lent: Vec<usize> = args
            .iter()
            .enumerate()
            .filter(|(i, _)| params.get(*i).is_some_and(|p| p.mode == PassMode::LentMut))
            .filter(|(_, a)| {
                bare(a).is_some_and(|r| matches!(self.handle_of(&r.0), Some(super::paths::HandleBinding::Total(_))))
                    || self.lends_loc(a)
                    // [rs-view] A view's writable field (`s.left`): a place
                    // at the view's root, as a destructured half is.
                    || matches!(&a.kind, ExprKind::Read { place, .. } if matches!(place.steps.first(), Some(salvo_core::ir::Step::Field(_))) && self.f.views.contains_key(&place.root.0))
                    || matches!(&a.kind, ExprKind::Branch { arms, .. } if arms.len() == 1 && arms[0].1.stmts.len() == 1 && matches!(&arms[0].1.stmts[0], Stmt::Let { value, .. } if self.lends_loc(value)))
            })
            .map(|(i, _)| i)
            .collect();
        if lent.len() == 2 {
            let saved_tmp = self.f.tmp;
            let mut pre = Vec::new();
            let mut hs = Vec::new();
            for &i in &lent {
                let h = match bare(&args[i]).and_then(|r| self.handle_of(&r.0)) {
                    Some(super::paths::HandleBinding::Total(h)) => Some(h),
                    _ => self.anchor_handle(&args[i], indent, &mut pre),
                };
                hs.push(h);
            }
            let hs: Vec<Option<super::paths::Handle>> = hs.into_iter().map(|h| h.map(|h| self.norm_handle(h))).collect();
            if let (Some(h0), Some(h1)) = (hs[0].clone(), hs[1].clone()) {
                if h0.root == h1.root {
                    let split = self.split_pair(&h0.root, &h0.steps, &h1.steps);
                    let (p0, p1) = (self.fresh("pm"), self.fresh("pm"));
                    let mut lets = pre;
                    lets.push(format!("let ({p0}, {p1}) = {split};"));
                    let mut out = Vec::new();
                    for (i, a) in args.iter().enumerate() {
                        if i == lent[0] {
                            out.push(p0.clone());
                        } else if i == lent[1] {
                            out.push(p1.clone());
                        } else {
                            match params.get(i) {
                                Some(p) => out.push(self.arg(a, p, FnPos::Param, indent)),
                                None => out.push(self.value(a, indent)),
                            }
                        }
                    }
                    return (lets, out);
                }
            }
            self.f.tmp = saved_tmp;
        }
        // [rs-mut-arg-hoist] One place lent mutably to two parameters of a
        // call (`both(t, t)` over two parameters holding a `Mut` field, or
        // two `List<Mut T>` ones, or two unions with a `Mut` arm lent as
        // unions of borrows): Rust cannot take two `&mut` of it, and
        // Kotlin hands one object to both.
        let lent_places: Vec<(&Place, &Expr)> = params
            .iter()
            .zip(args)
            .filter(|(p, _)| (super::lent_lends_mut(p) || super::param_lends_mut(p)) && !matches!(p.ty.strip_quals(), Ty::Fn { .. }) && !is_copy_ty(&p.ty))
            .filter_map(|(_, a)| match &peel_wrappers(a).kind {
                ExprKind::Read { place, .. } if place.steps.iter().all(|s| matches!(s, salvo_core::ir::Step::Field(_) | salvo_core::ir::Step::Tuple(_))) => Some((place, peel_wrappers(a))),
                _ => None,
            })
            .filter(|(p, _)| self.handle_of(&p.root.0).is_none() && !self.f.views.contains_key(&p.root.0))
            .collect();
        'pairs: for (i, (a, e)) in lent_places.iter().enumerate() {
            for (b, _) in &lent_places[i + 1..] {
                let n = a.steps.len().min(b.steps.len());
                let same = |x: &Step, y: &Step| match (x, y) {
                    (Step::Field(f), Step::Field(g)) => f == g,
                    (Step::Tuple(i), Step::Tuple(j)) => i == j,
                    _ => false,
                };
                if a.root == b.root && a.steps.iter().zip(&b.steps).take(n).all(|(x, y)| same(x, y)) {
                    let shown = read_place_text(e).unwrap_or_else(|| a.root.0.clone());
                    self.error(messages::rs_mut_arg_hoist_lent_mut_twice(&shown));
                    break 'pairs;
                }
            }
        }
        let mut mut_roots: Vec<String> = params.iter().zip(args).filter(|(p, _)| super::lent_lends_mut(p) && !matches!(p.ty.strip_quals(), Ty::Fn { .. })).filter_map(|(_, a)| read_root(a)).collect();
        mut_roots.extend(extra.iter().cloned());
        // A mutable lend nested in an argument counts too — not one in a
        // lambda's body, which lends the lambda's own parameters when it runs
        // (a `?Next` fill adapted to take the call's pack [effect-var]):
        // hoisted ahead of the call, a lambda loses the slot type rustc
        // infers its borrows' lifetimes from.
        for a in args {
            if matches!(a.kind, ExprKind::Lambda { .. }) {
                continue;
            }
            let mut found: Vec<String> = Vec::new();
            walk_expr(a, &mut |_| {}, &mut |e| {
                if let ExprKind::Call { target: FnRef::Decl(id), args: inner, .. } = &e.kind {
                    if let Some(f) = self.s.fn_decl(id) {
                        for (p, x) in f.params.iter().zip(inner) {
                            if p.mode == PassMode::LentMut && !matches!(p.ty.strip_quals(), Ty::Fn { .. }) {
                                found.extend(read_root(x));
                            }
                        }
                    }
                }
            });
            if read_root(a).is_none() || !found.is_empty() {
                mut_roots.extend(found);
            }
        }
        mut_roots.sort();
        mut_roots.dedup();
        if mut_roots.is_empty() {
            return (Vec::new(), self.args(params, args, FnPos::Param, indent));
        }
        let mut lets = Vec::new();
        let mut out: Vec<String> = Vec::new();
        let mut pending: Vec<(usize, &Expr, Option<&Param>)> = Vec::new();
        for (i, a) in args.iter().enumerate() {
            let p = params.get(i);
            let lent_mut = p.is_some_and(super::lent_lends_mut);
            // [struct-field-canbe-mut] A fresh value holding a `Mut` field
            // lent mutably beside its source (`both(t, copy(t))`): a
            // temporary of its own, bound first.
            let fresh_mut = lent_mut && !is_proj(&a.ty) && matches!(peel_wrappers(a).kind, ExprKind::Call { .. }) && !self.s.holds_proj(&a.ty) && self.s.holds_mut_field(&a.ty);
            let reads_root = (!lent_mut || fresh_mut) && {
                let mut hit = false;
                walk_expr(a, &mut |_| {}, &mut |e| {
                    match &e.kind {
                        ExprKind::Read { place, .. } if mut_roots.contains(&place.root.0) => hit = true,
                        ExprKind::FnValue(FnRef::Local(l)) if mut_roots.contains(&l.0) => hit = true,
                        ExprKind::Call { target: FnRef::Local(l), .. } if mut_roots.contains(&l.0) => hit = true,
                        _ => {}
                    }
                });
                hit
            };
            let code = match p {
                Some(p) => self.arg(a, p, FnPos::Param, indent),
                None => self.value(a, indent),
            };
            // A lent form (`Ref<'_, T>`, re-typed `Moved`) is a lend, not a value.
            let by_value = p.is_some_and(|p| (p.mode == PassMode::Moved && !super::lent::holds_lent(&p.ty)) || is_copy_ty(&p.ty)) || is_copy_ty(&a.ty);
            let hoisting = reads_root && (fresh_mut || by_value || p.is_some_and(|p| super::param_lends(p) && !is_proj(&p.ty) && !matches!(p.ty.strip_quals(), Ty::Fn { .. })));
            // An argument hoisted ahead of the call must not overtake an
            // earlier one with effects of its own: those are bound first,
            // in order [deduce-same-call].
            if hoisting {
                for (idx, b, bp) in std::mem::take(&mut pending) {
                    let by_value_b = bp.is_some_and(|q| q.mode == PassMode::Moved || is_copy_ty(&q.ty)) || is_copy_ty(&b.ty);
                    if let Some(q) = bp.filter(|q| q.mode == PassMode::Moved && super::is_borrowed_union(&q.ty)) {
                        let (l, u) = self.hoist_lend(b, &q.ty, &out[idx], indent);
                        lets.push(l);
                        out[idx] = u;
                        continue;
                    }
                    let t = self.fresh("arg");
                    if let Some(q) = bp.filter(|q| super::is_lent(&q.ty) && self.lent_storage(b).is_none()) {
                        // [rs-lent] An owned value bound first, lent from the binding.
                        let v = self.value(b, indent);
                        lets.push(format!("let mut {t} = {v};"));
                        out[idx] = if is_mut(&q.ty) { format!("crate::lent::LentMutAt::lend_mut(&mut {t})") } else { format!("crate::lent::LentAt::lend(&{t})") };
                    } else if by_value_b {
                        lets.push(format!("let {t} = {};", out[idx]));
                        out[idx] = t;
                    } else {
                        let v = self.value(b, indent);
                        lets.push(format!("let mut {t} = {v};"));
                        out[idx] = if bp.is_some_and(|q| q.mode == PassMode::LentMut) { format!("&mut {t}") } else { format!("&{t}") };
                    }
                }
            }
            if reads_root && fresh_mut {
                let v = self.value(a, indent);
                let t = self.fresh("arg");
                lets.push(format!("let mut {t} = {v};"));
                out.push(format!("&mut {t}"));
            } else if reads_root && by_value && p.is_some_and(|q| q.mode == PassMode::Moved && super::is_borrowed_union(&q.ty)) {
                let q = p.unwrap();
                let (l, u) = self.hoist_lend(a, &q.ty, &code, indent);
                lets.push(l);
                out.push(u);
            } else if reads_root && by_value {
                let t = self.fresh("arg");
                lets.push(format!("let {t} = {code};"));
                out.push(t);
            } else if reads_root && p.is_some_and(|p| super::param_lends(p) && !is_proj(&p.ty) && !matches!(p.ty.strip_quals(), Ty::Fn { .. })) {
                // A read before a mutable lend of its place sees the old
                // value: an owned copy, lent. Only of what copies
                // unobservably — a scalar or immutable data: a copy of
                // mutable data would be a snapshot here and a live handle
                // on Kotlin [backend-never-wrong].
                let root = read_root(a);
                let later = args.iter().enumerate().skip(i + 1).any(|(j, b)| {
                    let mut roots: Vec<String> = Vec::new();
                    if params.get(j).is_some_and(super::lent_lends_mut) {
                        roots.extend(read_root(b));
                    }
                    walk_expr(b, &mut |_| {}, &mut |e| {
                        if let ExprKind::Call { target: FnRef::Decl(id), args: inner, .. } = &e.kind {
                            if let Some(f) = self.s.fn_decl(id) {
                                for (p, x) in f.params.iter().zip(inner) {
                                    if p.mode == PassMode::LentMut {
                                        roots.extend(read_root(x));
                                    }
                                }
                            }
                        }
                    });
                    root.as_ref().is_some_and(|r| roots.contains(r))
                });
                let inner = match &a.kind { ExprKind::DropMut { value } => value.as_ref(), _ => a };
                if later && !is_copy_ty(&a.ty) && super::decls::ty_carries_mut(&inner.ty) {
                    if let Some(place) = read_place_text(inner) {
                        let at = self.location(a.span);
                        self.error(messages::rs_mut_arg_hoist_read_then_mutated(&place, &at));
                    }
                }
                let v = self.value(a, indent);
                let t = self.fresh("arg");
                lets.push(format!("let {t} = {v};"));
                out.push(if p.is_some_and(|q| super::lent::holds_lent(&q.ty)) { format!("crate::lent::LentAt::lend(&{t})") } else { format!("&{t}") });
            } else {
                let mut effects = false;
                walk_expr(a, &mut |_| {}, &mut |e| {
                    if matches!(e.kind, ExprKind::Call { .. } | ExprKind::MemberCall { .. } | ExprKind::Send { .. } | ExprKind::SelfSend { .. } | ExprKind::OwnCall { .. }) {
                        effects = true;
                    }
                });
                if effects {
                    pending.push((out.len(), a, p));
                }
                out.push(code);
            }
        }
        (lets, out)
    }

    /// [proj-anchor] [rs-loc] A call to a fn with handle parameters: each
    /// handle argument is a position in its container, computed first (a
    /// bound handle's own position, or the locator), so the container
    /// argument's `&mut` is the only borrow the call takes.
    fn anchored_args(&mut self, f: &salvo_core::ir::FnDecl, params: &[Param], args: &[Expr], indent: usize) -> (Vec<String>, Vec<String>) {
        // Call arguments align with the IR params (effects first).
        let anchored: HashMap<usize, usize> = sig::ref_anchors(self.s.slotted.of_fn(f)).into_iter().collect();
        let mut lets = Vec::new();
        let mut out = Vec::new();
        for (i, a) in args.iter().enumerate() {
            if let Some(&k) = anchored.get(&i) {
                let mut pre = Vec::new();
                let handle = match bare(a).and_then(|r| self.handle_of(&r.0)) {
                    Some(super::paths::HandleBinding::Total(h)) => Some(h),
                    _ => self.anchor_handle(a, indent, &mut pre),
                };
                let container = args.get(k).and_then(|c| self.anchor_handle(c, indent, &mut pre));
                // The callee's parameter at this call's type arguments: a
                // container that is the callee's type parameter is this
                // call's container.
                let pty = super::decls::subst_ty(&f.params[i].ty, &self.f.call_subst);
                let Some(pt) = self.handle_path_ty(&pty) else {
                    // Reported with the path type: one mistake, one diagnostic.
                    out.push("panic!()".to_string());
                    continue;
                };
                let value = match (handle, container, Some(pt)) {
                    (Some(h), Some(c), Some(pt)) => match self.strip_prefix(&h, &c) {
                        Some(rest) => self.path_value(&rest, &pt),
                        None => None,
                    },
                    _ => None,
                };
                let Some(value) = value else {
                    self.error_at(a.span, messages::proj_anchor_not_into_anchor());
                    out.push("panic!()".to_string());
                    continue;
                };
                lets.extend(pre);
                let t = self.fresh("c");
                lets.push(format!("let {t} = {value};"));
                out.push(t);
                continue;
            }
            match params.get(i) {
                Some(p) => out.push(self.arg(a, p, FnPos::Param, indent)),
                None => out.push(self.value(a, indent)),
            }
        }
        (lets, out)
    }

    pub(crate) fn arg(&mut self, a: &Expr, p: &Param, fn_pos: FnPos, indent: usize) -> String {
        let mut built = a;
        while let ExprKind::DropMut { value } | ExprKind::IntoMut { value } | ExprKind::UnwrapArm { value, .. } | ExprKind::WrapArm { value, .. } | ExprKind::BorrowAs { value, .. } = &built.kind {
            built = value;
        }
        let spell = salvo_core::types::mentions_var(&p.ty) && matches!(built.kind, ExprKind::MakeUnion { .. });
        let saved = std::mem::replace(&mut self.f.spell_enum_args, spell);
        let out = self.arg_rendered(a, p, fn_pos, indent);
        self.f.spell_enum_args = saved;
        out
    }

    fn arg_rendered(&mut self, a: &Expr, p: &Param, fn_pos: FnPos, indent: usize) -> String {
        // [rs-pick-handle] A container a nested locator answered, its path
        // already bound: lent as that path.
        {
            let mut inner = a;
            while let ExprKind::DropMut { value } | ExprKind::UnwrapArm { value, .. } | ExprKind::WrapArm { value, .. } = &inner.kind {
                inner = value;
            }
            if let Some(h) = self.f.bound_anchors.get(&(inner as *const Expr as usize)).cloned() {
                match p.mode {
                    PassMode::LentMut => return format!("&mut {}", self.render_path(&h.root, &h.steps, true)),
                    PassMode::Lent => return format!("&{}", self.render_path(&h.root, &h.steps, false)),
                    PassMode::Moved => {}
                }
            }
        }
        // [rs-lent] A union held in its lent form (a callback's argument a
        // kept slot hands as `Ref<'_, U>`, `lent_arrival`) at a plain borrow
        // of the union: owned again, and that lent.
        if p.mode == PassMode::Lent && !super::is_lent(&p.ty) {
            if let ExprKind::Read { place, .. } = &a.kind {
                if place.steps.is_empty() && self.f.tys.get(&place.root.0).is_some_and(|t| super::is_lent(t) && matches!(t.strip_quals().flat_union_form(), UnionForm::Arms(_))) {
                    // `value` owns a lent form it reads.
                    let v = self.value(a, indent);
                    return format!("&{v}");
                }
                // [rs-union-enum] An optional enum held in `Option`'s lent
                // form (`Option<&Enum>`, a kept `T?`), at a borrow of the
                // owned optional: owned again, and that lent.
                let held = self.f.tys.get(&place.root.0).cloned();
                let borrowed_enum = |t: &Ty| matches!(t.flat_union_form(), UnionForm::Arms(arms) if arms.len() == 2 && arms.iter().any(Ty::is_none_ty) && arms.iter().any(|x| is_proj(x) && self.s.enums.of_ty(x).is_some()));
                if place.steps.is_empty() && self.s.enums.of_ty(&p.ty).is_some_and(|(_, _, v)| v.has_none_arm()) && held.as_ref().is_some_and(borrowed_enum) {
                    let (name, _) = self.place_text(place, indent);
                    return format!("&crate::lent::Own::own({name})");
                }
            }
        }
        // [rs-lent] A kept type variable's slot: the argument's lent form.
        // A call answering a lent result of the slot's type is that already.
        // A plain `&T` over a variable (a rooted or bundled one) or a union
        // kept whole takes no lent form.
        // [rs-union-enum] A kept enum takes a borrow of an enum: a value held
        // otherwise (a union of borrows, a lent form, another union's arms)
        // is copied into one, owned, and that is lent.
        if p.mode == PassMode::Lent && !p.variadic {
            let slot = super::decls::subst_ty(&p.ty, &self.f.call_subst);
            if let Some((key, _, _)) = self.s.enums.of_ty(&slot) {
                // A borrow of a value as the slot's union is the value itself, re-wrapped.
                let (a, reborrowed) = match &a.kind {
                    ExprKind::BorrowAs { value, .. } => (value.as_ref(), true),
                    _ => (a, false),
                };
                let st = self.storage_ty(a);
                let same = self.s.enums.of_ty(&st).is_some_and(|(k, _, _)| k == key) && st.strip_quals().has_none_arm() == slot.strip_quals().has_none_arm();
                // A borrowed enum is lent as it is, arm borrows and all.
                if same && reborrowed {
                    return if is_proj(&st) { self.value(a, indent) } else { self.borrow(a, indent) };
                }
                if !same && !st.is_unknown() && (st.strip_quals().is_union_like() || st.strip_quals().has_none_arm() || super::is_borrowed_union(&st)) {
                    let v = self.value(a, indent);
                    if let Some(conv) = self.own_into_enum(&v, &st, &slot) {
                        return format!("&{conv}");
                    }
                }
            }
        }
        // [rs-union-enum] An enum with `Mut` arms lent whole (`&mut Enum`, its
        // arms' borrows could not be kept) takes only that enum itself: a
        // value that is not it would be lent as a copy, and the writes lost.
        if p.mode == PassMode::LentMut && !p.variadic {
            let slot = super::decls::subst_ty(&p.ty, &self.f.call_subst);
            if let Some((key, _, _)) = self.s.enums.of_ty(&slot).filter(|_| self.s.enums.mut_armed(&slot)) {
                let inner = match &a.kind {
                    ExprKind::BorrowAs { value, .. } => value.as_ref(),
                    _ => a,
                };
                let st = self.storage_ty(inner);
                let same = !super::is_borrowed_union(&st) && self.s.enums.of_ty(&st).is_some_and(|(k, _, _)| k == key) && st.strip_quals().has_none_arm() == slot.strip_quals().has_none_arm();
                if !same && !st.is_unknown() {
                    self.error(messages::rs_union_enum_mut_copy(&st, &slot));
                    return "panic!()".to_string();
                }
            }
        }
        let kept_plain = p.mode == PassMode::Lent && !super::has_type_var(&p.ty) && !matches!(salvo_core::types::spread_union_quals(&p.ty).flat_union_form(), UnionForm::Arms(_));
        if p.mode != PassMode::LentMut && (kept_plain || super::is_lent(&p.ty) || super::is_borrowed_union(&p.ty)) {
            let slot = super::decls::subst_ty(&Self::unlent(&p.ty), &self.f.call_subst);
            let slot = super::lent::unlent_arms(&slot);
            if let Some(code) = self.lent_call_arg(a, &slot, indent) {
                return code;
            }
        }
        if super::is_lent(&p.ty) {
            return self.lent_arg(a, p, fn_pos, indent);
        }
        // [generic-union-span] A type parameter bound to a *span* of ≥2
        // union arms makes the callee's slot nested (`Free_AB<Free_AB<A,B>,
        // C>`) where the argument is flat (`Free_AB<A,B,C>`): the arg is
        // rewrapped flat→nested here, and the result nested→flat in `call`.
        if let Some(nested) = self.span_nested_slot(&p.ty) {
            let flat = a.ty.strip_quals().clone();
            let v = self.value(a, indent);
            let conv = self.convert_union(&v, &flat, &nested, false);
            // A kept slot borrows the regrouped copy (a copy: the callee's
            // nested union owns its arms). One lent `Mut` stays refused by
            // rustc, since writes would not reach the argument.
            return if p.mode == PassMode::Lent { format!("&({conv})") } else { conv };
        }
        if matches!(p.ty.strip_quals(), Ty::Fn { .. }) {
            let pos = if p.mode == PassMode::Moved && fn_pos == FnPos::Param { FnPos::Owned } else { fn_pos };
            return self.fn_arg(a, &p.ty, pos, indent);
        }
        // [rs-fn-field] A fn value at a bare type variable is the stored
        // `Arc` the variable is instantiated at (`add(fs, () -> "x")`).
        if matches!(p.ty.strip_quals(), Ty::Var(_)) && matches!(a.ty.strip_quals(), Ty::Fn { .. }) && !p.variadic {
            let stored = self.fn_arg(a, &a.ty, FnPos::Stored, indent);
            return match p.mode {
                PassMode::Moved => stored,
                PassMode::Lent => format!("&{stored}"),
                PassMode::LentMut => format!("&mut {stored}"),
            };
        }
        // [rs-proj-held] A writable projection owned on some path no local
        // holds, at a slot the callee writes through (a root slot's): lent
        // for the call, as at a plain `Mut` slot.
        if p.mode == PassMode::LentMut && held_mixed(&a.ty) {
            if let Some(code) = self.held_temp(a, true, indent) {
                return code;
            }
        }
        if is_copy_ty(&p.ty) || p.variadic || is_proj(&p.ty) {
            return self.value_into(a, &p.ty, indent);
        }
        if p.mode == PassMode::Moved && super::is_borrowed_union(&p.ty) {
            return self.lend_value(a, &p.ty, indent);
        }
        if is_copy_ty(&a.ty) && p.mode != PassMode::LentMut && p.mode != PassMode::Lent {
            return self.value(a, indent);
        }
        // [rs-proj-arm] [fn-kept-borrow] An owned argument at a kept slot the
        // call instantiates as a borrow (`key: K` at `K = Str in _`, so
        // `&&String`): the borrow of a borrow of it.
        if p.mode == PassMode::Lent && !is_proj(&p.ty) && !is_copy_ty(&a.ty) && !is_proj(&self.storage_ty(a)) && !matches!(a.kind, ExprKind::BorrowAs { .. }) {
            let inst = super::decls::subst_ty(&p.ty, &self.f.call_subst);
            if is_proj(&inst) && !is_ref(&inst) {
                let b = self.borrow(a, indent);
                // [rs-str-borrow] `T = Str in _` is `&str`: a literal is one
                // already.
                if super::is_str(&inst) {
                    if let ExprKind::Str(lit) = &a.kind {
                        return format!("&\"{}\"", escape_string(lit));
                    }
                    return format!("&&({b})[..]");
                }
                return format!("&{b}");
            }
        }
        // [rs-str-borrow] A string slice at a kept slot the call instantiates
        // as one (`actual: T` at `T = Str in _`, so `&&str`): a borrow of it.
        if p.mode == PassMode::Lent && !is_proj(&p.ty) && is_proj(&self.storage_ty(a)) && super::is_str(&a.ty) {
            let inst = super::decls::subst_ty(&p.ty, &self.f.call_subst);
            if is_proj(&inst) && !is_ref(&inst) && super::is_str(&inst) {
                let v = self.value(a, indent);
                return format!("&{v}");
            }
        }
        // [rs-str-borrow] A `&str` at a kept slot of a variable the call
        // makes `String` (`key: K` at `K = Str`, a `&String`): Rust has no
        // `&String` for a slice, so the argument is copied.
        if p.mode == PassMode::Lent && !super::is_str(&p.ty) && self.renders_str_borrow(a) {
            let inst = super::decls::subst_ty(&p.ty, &self.f.call_subst);
            if super::is_str(&inst) && !is_proj(&inst) {
                let b = self.borrow(a, indent);
                return format!("&({b}).to_string()");
            }
        }
        match p.mode {
            PassMode::Moved => self.value_into(a, &p.ty, indent),
            PassMode::Lent => self.borrow(a, indent),
            PassMode::LentMut => self.borrow_mut(a, indent),
        }
    }

    /// [rs-str-borrow] Whether a string-typed value is a `&str` in Rust: a
    /// projection, a kept parameter or another binding held by reference,
    /// or a field holding a projection.
    fn renders_str_borrow(&self, a: &Expr) -> bool {
        // A qualifier test's operand may reach here untyped: its local's
        // type is the one bound.
        let ty = match (&a.ty, &a.kind) {
            (Ty::Unknown, ExprKind::Read { place, .. }) => self.place_ty(place).unwrap_or(Ty::Unknown),
            (t, _) => t.clone(),
        };
        if !super::is_str(&ty) {
            return false;
        }
        if is_proj(&ty) || is_proj(&self.storage_ty(a)) {
            return true;
        }
        let mut inner = a;
        while let ExprKind::DropMut { value } | ExprKind::UnwrapArm { value, .. } | ExprKind::WrapArm { value, .. } = &inner.kind {
            inner = value;
        }
        match &inner.kind {
            ExprKind::Read { place, .. } if place.steps.is_empty() => self.f.kinds.get(&place.root.0) == Some(&Kind::Ref),
            ExprKind::Read { place, .. } => self.place_ty_raw(place).is_some_and(|t| is_proj(&t)),
            _ => false,
        }
    }

    /// [rs-opt-borrow] What a value is stored as: a read of a local the
    /// IR types as an owned union that holds a union of borrows (a kept
    /// union parameter, or a binding of one) is the union of borrows.
    pub(crate) fn storage_ty(&self, e: &Expr) -> Ty {
        let mut inner = e;
        while let ExprKind::DropMut { value } | ExprKind::UnwrapArm { value, .. } | ExprKind::WrapArm { value, .. } = &inner.kind {
            inner = value;
        }
        if let ExprKind::Read { place, .. } = &inner.kind {
            if place.steps.is_empty() {
                if let Some(t) = self.f.tys.get(&place.root.0) {
                    if super::is_borrowed_union(t) && !super::is_borrowed_union(&e.ty) {
                        return t.clone();
                    }
                    // [rs-lent] A mixed value (`Str in xs | Str`) arrived as its
                    // lent form: every arm a borrow.
                    let all_lent = |u: &Ty| u.value_arms().iter().all(|x| is_proj(x) || is_copy_ty(x) || super::is_lent(x));
                    if super::is_borrowed_union(t) && all_lent(t) && !all_lent(&e.ty) && matches!(e.ty.strip_quals().flat_union_form(), UnionForm::Arms(_)) {
                        return t.clone();
                    }
                    // [rs-lent] A local held in its lent form.
                    if super::is_lent(t) {
                        return t.clone();
                    }
                }
            }
        }
        e.ty.clone()
    }

    /// [rs-opt-borrow] [proj-opt-slot] An argument for a union-of-borrows
    /// slot (`Option<&T>`, `Free_AB<&A, &mut B>`): each arm borrowed where
    /// it is owned, passed on where it is a borrow already — the IR's
    /// `BorrowAs` says which arm lands where.
    pub(crate) fn lend_value(&mut self, a: &Expr, slot: &Ty, indent: usize) -> String {
        // [rs-lent] A union of lent arms, at the type the call binds them.
        let inst_slot;
        let slot = if matches!(slot.flat_union_form(), UnionForm::Arms(arms) if arms.iter().any(super::is_lent)) && !self.f.call_subst.is_empty() {
            inst_slot = self.lent_union_slot(slot);
            if super::lent::copy_union(&inst_slot) {
                return self.value(a, indent);
            }
            // [rs-lent] [generic-union-span] An arm bound to a union (`T = A |
            // B` in `T | S`) makes the slot nested: lent flat, then regrouped
            // by moving each lent arm into its group.
            if let Some(v) = self.lend_nested(a, &inst_slot, indent) {
                return v;
            }
            &inst_slot
        } else {
            slot
        };
        let mutable = super::union_lends_mut(slot);
        match &a.kind {
            ExprKind::MakeNone => return "None".to_string(),
            ExprKind::DropMut { value } => return self.lend_value(value, slot, indent),
            // A place is lent where it stands, with nothing else rendered on
            // the way, so the pairing reaches its own lend only; a computed
            // value pairs by identity.
            ExprKind::BorrowAs { value, arms } if bare(value).is_some() => {
                let saved = self.f.borrow_pairs.replace((salvo_core::types::read_value_arms(&value.ty), arms.iter().map(|a| a.from_arm).collect()));
                let out = self.lend_value(value, slot, indent);
                self.f.borrow_pairs = saved;
                return out;
            }
            ExprKind::BorrowAs { value, .. } => {
                let saved = self.f.borrow_pairs.take();
                let out = self.lend_value(value, slot, indent);
                self.f.borrow_pairs = saved;
                return out;
            }
            // [rs-opt-borrow] [rs-union-convert] A union re-wrapped into a
            // wider kept slot: the slot's union of borrows built from the
            // value where it stands, each arm moved (a union of shared
            // borrows), reborrowed, or borrowed in place — never a copy of
            // the value re-wrapped and then lent.
            ExprKind::Rewrap { value, arms, from, .. } if matches!(value.kind, ExprKind::Read { .. } | ExprKind::DropMut { .. }) && Self::borrowable_union(&value.ty) && Self::borrowable_union(slot) => {
                let st = self.storage_ty(value);
                let own_arms = salvo_core::types::read_value_arms(from);
                let src_arms: Vec<Ty> = if super::is_borrowed_union(&st) { st.value_arms().into_iter().cloned().collect() } else { st.strip_quals().value_arms().into_iter().cloned().collect() };
                let fo = st.strip_quals().has_none_arm();
                let all_borrowed = super::is_borrowed_union(&st) && st.value_arms().into_iter().all(|x| is_proj(x) || is_copy_ty(x));
                if all_borrowed && !is_mut_borrow_union(&st) && !mutable {
                    let v = if bare(value).is_some() { self.raw(value, indent) } else { self.value(value, indent) };
                    return self.borrow_rewrap(&v, &st, &src_arms, fo, &a.ty, slot, None, Some((&own_arms, arms)));
                }
                let stored = bare(value).and_then(|r| self.f.tys.get(&r.0)).is_some_and(super::is_borrowed_union);
                let r = if stored {
                    let v = self.raw(value, indent);
                    format!("{}{v}", if mutable { "&mut " } else { "&" })
                } else if mutable {
                    self.borrow_mut(value, indent)
                } else {
                    self.borrow(value, indent)
                };
                return self.borrow_rewrap(&r, &st, &src_arms, fo, &a.ty, slot, Some(mutable), Some((&own_arms, arms)));
            }
            ExprKind::Present { value } if super::unit_payload(slot) && matches!(value.kind, ExprKind::MakeNone) => return "Some(())".to_string(),
            ExprKind::Present { value } if slot.has_none_arm() => {
                let inner = Ty::union_of(slot.value_arms().into_iter().cloned().collect());
                let v = if matches!(inner.flat_union_form(), UnionForm::Arms(_)) {
                    self.lend_value(value, &inner, indent)
                } else if super::is_lent(&inner) {
                    self.lend_to_var(value, &inner, indent)
                } else {
                    self.lend_one(value, mutable, indent)
                };
                return format!("Some({v})");
            }
            ExprKind::MakeUnion { arm, value, .. } => {
                let sa: Vec<Ty> = slot.value_arms().into_iter().cloned().collect();
                // The arm is the wrap's own (the slot's arms, all borrows,
                // may be alike); a wrap into a union of another shape finds
                // its arm by identity over the slot's.
                let own_arms: Vec<Ty> = a.ty.strip_quals().value_arms().into_iter().cloned().collect();
                let found = if own_arms.len() == sa.len() && own_arms.iter().zip(&sa).all(|(o, x)| alike(&Self::unlent(x), o)) {
                    Some(*arm)
                } else {
                    salvo_core::types::read_arm_map(&value.ty, &super::lent::unlent_arms(&Ty::anon_union(sa.clone()))).and_then(|m| m.iter().position(|(f, _)| f.is_some()))
                };
                if let Some(j) = found {
                    let v = if sa.get(j).is_some_and(super::is_lent) {
                        self.lend_to_var(value, &sa[j], indent)
                    } else if sa.get(j).is_some_and(|x| self.s.enums.lent_of(x).is_some()) {
                        // [rs-union-enum] A `Mut`-armed enum's lent form inside the slot's.
                        self.lend_value(value, &sa[j], indent)
                    } else {
                        self.lend_one(value, mutable, indent)
                    };
                    let c = format!("{}({v})", self.positional_arm(slot, sa.len(), j));
                    return if slot.has_none_arm() { format!("Some({c})") } else { c };
                }
            }
            _ => {}
        }
        let st = self.storage_ty(a);
        if !mutable && st == *slot && bare(a).is_some() {
            return self.union_read(a, indent);
        }
        let mut borrowed = false;
        walk_expr(a, &mut |_| {}, &mut |x| {
            if let ExprKind::Read { place, .. } = &x.kind {
                if let Some(t) = self.f.tys.get(&place.root.0) {
                    let by_ref = place.steps.is_empty() && self.f.kinds.get(&place.root.0) == Some(&Kind::Ref);
                    if t.strip_quals().value_arms().iter().any(|arm| super::is_str(arm) && (by_ref || is_proj(arm))) {
                        borrowed = true;
                    }
                }
            }
        });
        let saved_borrowed = std::mem::replace(&mut self.f.lend_str_borrowed, borrowed);
        let r = self.lend_value_of(a, &st, slot, mutable, indent);
        self.f.lend_str_borrowed = saved_borrowed;
        r
    }

    fn lend_value_of(&mut self, a: &Expr, st: &Ty, slot: &Ty, mutable: bool, indent: usize) -> String {
        let st = st.clone();
        // What the value is in Rust, and a place to match on.
        let saved = std::mem::replace(&mut self.f.place_mut, mutable);
        // A union whose every arm is a borrow (or `Copy`) is matched by
        // value: it owns nothing, so a temporary may go.
        let all_borrowed = super::is_borrowed_union(&st) && st.value_arms().into_iter().all(|x| is_proj(x) || is_copy_ty(x));
        // A binding read to mutate: its own place, reborrowed (a `&mut`
        // is not `Copy`), and an optional handle walked mutably.
        if mutable && super::is_borrowed_union(&st) {
            if let Some(r) = bare(a) {
                let place = Place { root: r.clone(), steps: Vec::new() };
                let (text, _) = self.place_text(&place, indent);
                self.f.place_mut = saved;
                if matches!(self.handle_of(&r.0), Some(super::paths::HandleBinding::Optional { .. })) {
                    return self.lend_union_by_value(&text, &st, slot, mutable);
                }
                return self.lend_union(&format!("&mut {text}"), &st, slot, mutable);
            }
        }
        if all_borrowed {
            let v = self.union_read(a, indent);
            self.f.place_mut = saved;
            return self.lend_union_by_value(&v, &st, slot, mutable);
        }
        let code = if super::is_borrowed_union(&st) || !matches!(a.kind, ExprKind::Read { .. }) {
            // A place is matched where it stands: no copy to lend.
            let held = bare(a).and_then(|r| self.f.tys.get(&r.0)).is_some_and(|t| super::is_borrowed_union(t) && t.value_arms().iter().all(|x| is_proj(x) || is_copy_ty(x) || super::is_lent(x)));
            let owned = bare(a).is_some_and(|r| self.f.kinds.get(&r.0) == Some(&Kind::Owned));
            let v = if owned && !held { self.raw(a, indent) } else { self.union_read(a, indent) };
            format!("{}({v})", if mutable { "&mut " } else { "&" })
        } else if mutable {
            self.borrow_mut(a, indent)
        } else {
            self.borrow(a, indent)
        };
        self.f.place_mut = saved;
        self.lend_union(&code, &st, slot, mutable)
    }

    /// [rs-opt-borrow] [rs-mut-arg-hoist] An argument for a union-of-borrows
    /// slot bound ahead of its call: what owns its arms is bound, and the
    /// call lends from the binding — a borrow of a temporary would not
    /// outlive the `let`. A union holding only borrows is bound as lent.
    fn hoist_lend(&mut self, a: &Expr, slot: &Ty, code: &str, indent: usize) -> (String, String) {
        let inst_slot;
        let slot = if matches!(slot.flat_union_form(), UnionForm::Arms(arms) if arms.iter().any(super::is_lent)) && !self.f.call_subst.is_empty() {
            inst_slot = self.lent_union_slot(slot);
            &inst_slot
        } else {
            slot
        };
        let mut src = a;
        loop {
            match &src.kind {
                ExprKind::DropMut { value } | ExprKind::BorrowAs { value, .. } => src = value,
                _ => break,
            }
        }
        let st = self.storage_ty(src);
        let t = self.fresh("arg");
        let owns = !(super::is_borrowed_union(&st) && st.value_arms().into_iter().all(|x| is_proj(x) || is_copy_ty(x)));
        if !owns || matches!(src.kind, ExprKind::MakeNone) {
            return (format!("let {t} = {code};"), t);
        }
        let mutable = super::union_lends_mut(slot);
        let v = self.union_read(src, indent);
        let r = if mutable { "&mut " } else { "&" };
        let u = self.lend_union(&format!("{r}{t}"), &st, slot, mutable);
        (format!("let mut {t} = {v};"), u)
    }

    /// [rs-opt-borrow] A union of borrows `v`, by value, as the union of
    /// borrows `to`: each borrow reborrowed (`&*`), shared where `to` reads.
    fn lend_union_by_value(&mut self, v: &str, from: &Ty, to: &Ty, mutable: bool) -> String {
        let fa: Vec<Ty> = from.value_arms().into_iter().cloned().collect();
        let ta: Vec<Ty> = to.value_arms().into_iter().cloned().collect();
        let same_shape = fa.len() == ta.len() && fa.iter().zip(&ta).all(|(f, t)| is_mut_borrow(f) == is_mut_borrow(t) && is_proj(f) == is_proj(t));
        if same_shape {
            return v.to_string();
        }
        // [rs-union-enum] A borrowed enum is the lent form of a type
        // variable bound to it (`Ref<'_, Enum>` is `&Enum`).
        if let ([f], [t]) = (fa.as_slice(), ta.as_slice()) {
            if is_proj(f) && self.s.enums.of_ty(f).is_some() && super::is_lent(t) && matches!(t.strip_quals(), Ty::Var(_)) && is_mut_borrow(f) == is_mut(t) {
                return v.to_string();
            }
        }
        let (fo, topt) = (from.has_none_arm(), to.has_none_arm());
        let Some(map) = self.lend_pairing(&fa, &ta, from, to) else {
            self.error(messages::rs_opt_borrow_cannot_lend(&from, &to));
            return "panic!()".to_string();
        };
        let mut out = Vec::new();
        for (j, i) in map.iter().enumerate() {
            let Some(i) = *i else { continue };
            let f = &Self::unlent(&fa[i]);
            // [rs-lent] A lent arm is moved on as it is.
            let val = if is_copy_ty(f) || super::is_lent(&fa[i]) { "__v_" } else if mutable { "&mut *__v_" } else { "&*__v_" };
            let wrap = |u: &Ty, arms: &[Ty], k: usize, opt: bool, inner: &str, s: &mut Self| {
                let p = if arms.len() >= 2 {
                    format!("{}({inner})", s.positional_arm(u, arms.len(), k))
                } else {
                    inner.to_string()
                };
                if opt { format!("Some({p})") } else { p }
            };
            let lhs = wrap(from, &fa, i, fo, "__v_", self);
            let rhs = wrap(to, &ta, j, topt, val, self);
            out.push(format!("{lhs} => {rhs}"));
        }
        if fo {
            out.push("None => None".to_string());
        }
        format!("match {v} {{ {} }}", out.join(", "))
    }

    /// [rs-opt-borrow] [rs-union-convert] For each value arm of `to`, the
    /// value arm of `from` (arms `fa`, `ta`) lent as it: the core's pairing
    /// of the `BorrowAs` being lent when its shape is this one, else the arms
    /// paired by identity (borrow and `Mut` dropped). `None` when an arm of
    /// `from` lands nowhere.
    fn lend_pairing(&mut self, fa: &[Ty], ta: &[Ty], from: &Ty, to: &Ty) -> Option<Vec<Option<usize>>> {
        if let Some((arms, pairs)) = self.f.borrow_pairs.take() {
            let same = arms.len() == fa.len() && arms.iter().zip(fa).all(|(a, f)| salvo_core::types::same_repr(&Self::unlent(a), &Self::unlent(f)));
            if same && pairs.len() == ta.len() && pairs.iter().flatten().all(|i| *i < fa.len()) {
                return Some(pairs);
            }
            self.f.borrow_pairs = Some((arms, pairs));
        }
        let map = salvo_core::types::read_arm_map(&super::lent::unlent_arms(from), &super::lent::unlent_arms(to))?;
        Some(map.iter().map(|(f, _)| f.as_ref().and_then(|f| fa.iter().position(|x| salvo_core::types::same_repr(&Self::unlent(x), f)))).collect())
    }

    /// One value for a borrowed arm: a borrow already is passed on, a
    /// `Copy` value by value, anything else borrowed.
    fn lend_one(&mut self, v: &Expr, mutable: bool, indent: usize) -> String {
        // [rs-lent] A value held lent is passed on (a mutable one reborrowed).
        if let Some(lt) = self.lent_storage(v) {
            return self.lend_to_var(v, &lt, indent);
        }
        let st = self.storage_ty(v);
        if is_copy_ty(&st) {
            return self.value(v, indent);
        }
        if is_proj(&st) {
            let saved = std::mem::replace(&mut self.f.place_mut, mutable);
            let c = self.value(v, indent);
            self.f.place_mut = saved;
            return c;
        }
        if mutable { self.borrow_mut(v, indent) } else { self.borrow(v, indent) }
    }

    /// [rs-opt-borrow] `code` — a reference to a value stored as `from` —
    /// as the union of borrows `to`, arm by arm.
    fn lend_union(&mut self, code: &str, from: &Ty, to: &Ty, mutable: bool) -> String {
        // [when-proj-subject] [rs-proj] A borrowed union (`(A | B) in _`) is
        // `&Free_…<A, B>`: `code` refers to the owned union itself, whose
        // arms are owned, so it lends as one (`as_ref`), not as a union of
        // borrows reborrowed (`&**__v` on an `&A`).
        let owned_base;
        let from = match from {
            Ty::Qualified { quals, base }
                if matches!(base.flat_union_form(), UnionForm::Arms(_) | UnionForm::One(Ty::Inst { .. })) && quals.iter().any(|q| q.name == "proj") && !quals.iter().any(|q| q.name == "ref") =>
            {
                let rest: Vec<_> = quals.iter().filter(|q| q.name != "proj").cloned().collect();
                owned_base = (**base).clone().qualify(rest);
                &owned_base
            }
            other @ (Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. }) => other,
            other => other,
        };
        let ta: Vec<Ty> = to.value_arms().into_iter().cloned().collect();
        let (fo, topt) = (from.has_none_arm(), to.has_none_arm());
        // [rs-union-enum] An enum lent as one arm of its own type is lent
        // whole (`&Enum`, `Option<&Enum>`), as a struct is.
        if let Some((key, _, _)) = self.s.enums.of_ty(from) {
            let whole = ta.len() == 1
                && (self.s.enums.of_ty(&Self::unlent(&ta[0]).strip_top_proj()).is_some_and(|(k, _, _)| k == key) || (super::is_lent(&ta[0]) && matches!(ta[0].strip_quals(), Ty::Var(_))));
            if whole && (topt || !fo) {
                let m = if mutable { "as_mut" } else { "as_ref" };
                return match (fo, topt) {
                    (true, _) => format!("({code}).{m}()"),
                    (false, true) => format!("Some({code})"),
                    (false, false) => code.to_string(),
                };
            }
        }
        let fa: Vec<Ty> = salvo_core::types::spread_union_quals(from).value_arms().into_iter().cloned().collect();
        let Some(map) = self.lend_pairing(&fa, &ta, from, to) else {
            self.error(messages::rs_opt_borrow_cannot_lend(&from, &to));
            return "panic!()".to_string();
        };
        // The source is the owned union (an enum's variants), the target its
        // lent form, positional.
        let from_ty = from.clone();
        let to_ty = to.clone();
        let pat = |s: &mut Self, source: bool, arms: &[Ty], i: usize, opt: bool, inner: &str| -> String {
            let p = if arms.len() >= 2 {
                if source {
                    let p = s.arm_pat_skip(&from_ty, arms.len(), i, inner);
                    return if opt { format!("Some({p})") } else { p };
                }
                let path = s.positional_arm(&to_ty, arms.len(), i);
                format!("{path}({inner})")
            } else {
                inner.to_string()
            };
            if opt { format!("Some({p})") } else { p }
        };
        // An owned optional of one arm: the standard library's own lend.
        let m = if mutable { "as_mut" } else { "as_ref" };
        // [rs-lent] An owned optional into a lent arm: each value lent.
        // [option] So is an owned nested optional (`Int??`): its payload, an optional itself, lends
        // as its own lent form.
        let nested_src = fa.len() == 1 && fa[0].strip_quals().has_none_arm() && super::nested_payload(from).is_some();
        if fa.len() == 1 && ta.len() == 1 && fo && topt && (super::is_lent(&ta[0]) || nested_src) && !super::is_lent(&fa[0]) && !is_proj(&fa[0]) {
            return if mutable { format!("({code}).as_mut().map(|__x_| crate::lent::LentMutAt::lend_mut(__x_))") } else { format!("({code}).as_ref().map(|__x_| crate::lent::LentAt::lend(__x_))") };
        }
        if fa.len() == 1 && ta.len() == 1 && fo && topt && !is_proj(&fa[0]) && !is_copy_ty(&fa[0]) && !super::is_lent(&fa[0]) {
            // [rs-str-borrow] A lent string is a `&str`.
            if !mutable && super::is_str_base(&fa[0]) && super::is_str(&ta[0]) {
                return format!("({code}).as_deref()");
            }
            return format!("({code}).{m}()");
        }
        // An owned union lent whole, arm for arm: the union's own lend (an
        // enum has none; it is matched arm by arm below).
        let whole = fa.len() >= 2
            && self.s.enums.of_ty(from).is_none()
            && fa.len() == ta.len()
            && fa.iter().all(|f| !is_proj(f) && !is_copy_ty(f) && (mutable || !super::is_str_base(f)))
            && map.iter().enumerate().all(|(j, i)| *i == Some(j))
            && ta.iter().all(|t| is_proj(t) && super::is_mut_borrow(t) == mutable)
            && (topt || !fo);
        if whole {
            return if fo {
                format!("({code}).{m}().map(|__u_| __u_.{m}())")
            } else if topt {
                format!("Some(({code}).{m}())")
            } else {
                format!("({code}).{m}()")
            };
        }
        let mut out = Vec::new();
        for (j, i) in map.iter().enumerate() {
            let Some(i) = *i else { continue };
            let f = &Self::unlent(&fa[i]);
            let lent_val;
            let val = if self.s.enums.lent_of(&fa[i]).is_some() {
                // [rs-union-enum] A `Mut`-armed enum's lent form, reborrowed.
                lent_val = self.reborrow_lent("__v_", &fa[i]);
                lent_val.as_str()
            } else if super::is_lent(&fa[i]) {
                // [rs-lent] A lent arm, through a reference to the union.
                let var = self.ty(fa[i].strip_quals());
                lent_val = if mutable { format!("<{var} as crate::lent::LentMut>::reborrow(__v_)") } else { "*__v_".to_string() };
                lent_val.as_str()
            } else if ta.get(j).is_some_and(super::is_lent) {
                // An owned arm lent into a lent one.
                if mutable { "crate::lent::LentMutAt::lend_mut(__v_)" } else { "crate::lent::LentAt::lend(__v_)" }
            } else if is_copy_ty(f) {
                "*__v_"
            } else if is_proj(f) {
                if mutable { "&mut **__v_" } else { "&**__v_" }
            } else if !mutable && super::is_str_base(f) {
                // [rs-str-borrow] An owned string lent as a `&str`; naming
                // `String` also settles an arm the source never builds. A
                // string arm the source holds borrowed is reborrowed.
                if self.f.lend_str_borrowed { "&**__v_" } else { "String::as_str(__v_)" }
            } else {
                "__v_"
            };
            let lhs = pat(self, true, &fa, i, fo, "__v_");
            let rhs = pat(self, false, &ta, j, topt, val);
            out.push(format!("{lhs} => {rhs}"));
        }
        if fo {
            out.push("None => None".to_string());
        }
        if fa.len() < 2 && !fo {
            // Not a union: the one value, lent.
            let val = out.pop().map(|a| a.split(" => ").nth(1).unwrap_or("__v_").to_string()).unwrap_or_default();
            return format!("{{ let __v_ = {code}; {val} }}");
        }
        if fa.len() >= 2 && out.len() < fa.len() + usize::from(fo) {
            out.push("_ => unreachable!(\"salvo: unreachable union arm\")".to_string());
        }
        format!("match {code} {{ {} }}", out.join(", "))
    }

    /// A fn value passed to a fn-typed slot at `pos`.
    pub fn fn_arg(&mut self, a: &Expr, slot: &Ty, pos: FnPos, indent: usize) -> String {
        // [rs-iter-place] A walk call's callback over the elements takes no
        // bundle: its wrapper does.
        if self.f.walk_cb_args.contains(&(a as *const Expr as usize)) {
            let saved = self.f.callee_bundle.take();
            let c = self.fn_arg_inner(a, slot, pos, indent);
            self.f.callee_bundle = saved;
            return c;
        }
        self.fn_arg_inner(a, slot, pos, indent)
    }

    fn fn_arg_inner(&mut self, a: &Expr, slot: &Ty, pos: FnPos, indent: usize) -> String {
        if let ExprKind::Call { target: FnRef::Decl(id), args, .. } = &a.kind {
            if args.len() == 1 && self.s.ast_fn(id).is_some_and(|f| f.intrinsic && f.name.name == "copy") && matches!(self.s.unalias(&args[0].ty).strip_quals(), Ty::Fn { .. }) {
                return self.fn_arg(&args[0], slot, pos, indent);
            }
        }
        if let ExprKind::FnValue(FnRef::Local(l)) = &a.kind {
            let read = Expr { ty: a.ty.clone(), span: a.span, kind: ExprKind::Read { place: Place { root: l.clone(), steps: Vec::new() }, consume: false, moved: false } };
            return self.fn_arg(&read, slot, pos, indent);
        }
        match &a.kind {
            // [effect-var] A pack adapter around a value evaluated first:
            // the value is bound, and the closure (rendered at the slot)
            // takes it with it.
            ExprKind::Branch { arms, otherwise: None, .. }
                if matches!(arms.as_slice(), [(c, b)] if matches!(c.kind, ExprKind::Bool(true)) && matches!(b.value.as_deref(), Some(Expr { kind: ExprKind::Lambda { .. }, .. }))) =>
            {
                let (_, b) = &arms[0];
                let Some(Expr { kind: ExprKind::Lambda { params, ret, body, .. }, .. }) = b.value.as_deref() else { unreachable!() };
                let pad = Self::pad(indent);
                let saved = self.f.kinds.clone();
                let stmts = self.stmts(&b.stmts, indent + 1);
                let c = self.lambda(params, ret, body, slot, pos, indent + 1);
                let c = if c.starts_with("move ") { c } else { format!("move {c}") };
                self.f.kinds = saved;
                let block = format!("{{\n{stmts}{}{c}\n{pad}}}", Self::pad(indent + 1));
                match pos {
                    FnPos::Param | FnPos::DynParam => format!("&mut {block}"),
                    FnPos::Stored => format!("std::sync::Arc::new({block})"),
                    FnPos::Owned | FnPos::Local => block,
                }
            }
            ExprKind::Lambda { params, ret, body, .. } => {
                let c = self.lambda(params, ret, body, slot, pos, indent);
                match pos {
                    FnPos::Param | FnPos::DynParam => format!("&mut {c}"),
                    FnPos::Stored => format!("std::sync::Arc::new({c})"),
                    FnPos::Owned | FnPos::Local => c,
                }
            }
            ExprKind::FnValue(r) => {
                let c = self.fn_value(a, r, slot, pos, indent);
                match pos {
                    FnPos::Param | FnPos::DynParam => format!("&mut {c}"),
                    FnPos::Stored => format!("std::sync::Arc::new({c})"),
                    FnPos::Owned | FnPos::Local => c,
                }
            }
            ExprKind::Read { place, .. } => {
                let (text, kind) = self.place_text(place, indent);
                // [rs-fn-param-convention] A callback whose own conventions
                // differ from the slot's is adapted; [rs-proj-arm] so is one
                // whose slot the call retagged to a borrow. A stored callback
                // (a field, an `Arc` binding) is always called through.
                if matches!(pos, FnPos::Param | FnPos::DynParam) && !self.s.fn_ty_lends_mut(slot) {
                    let direct = place.steps.is_empty() && matches!(kind, Kind::RefMut | Kind::Owned) && !self.f.arc_fns.contains(&place.root.0);
                    let own = if place.steps.is_empty() { self.f.tys.get(&place.root.0).cloned() } else { None }.unwrap_or_else(|| a.ty.clone());
                    let callee = if direct { text.clone() } else { format!("({text})") };
                    if let Some(c) = self.fn_adapter(&own, slot, &callee, !direct) {
                        return format!("&mut {c}");
                    }
                }
                // [rs-root-bundle] A kept callback whose type takes no bundle,
                // into a slot that takes one: called through, moved in.
                if matches!(pos, FnPos::Owned | FnPos::Stored) && place.steps.is_empty() {
                    let slot_b = self.f.callee_bundle.as_ref().is_some_and(|(vars, _)| self.fn_ty_takes_bundle(slot, vars));
                    let own = self.f.tys.get(&place.root.0).cloned().unwrap_or_else(|| a.ty.clone());
                    if slot_b != self.fn_ty_takes_bundle(&own, &self.f.bundle_vars.clone()) {
                        let held = if kind == Kind::Owned && !self.f.arc_fns.contains(&place.root.0) { None } else { Some(format!("let __fk_ = {text}.clone(); ")) };
                        let callee = if held.is_some() { "__fk_".to_string() } else { text.clone() };
                        if let Some(c) = self.fn_adapter(&own, slot, &callee, true) {
                            let c = format!("{{ {}move {c} }}", held.unwrap_or_default());
                            return if pos == FnPos::Stored { format!("std::sync::Arc::new({c})") } else { c };
                        }
                    }
                }
                match (pos, kind) {
                    (FnPos::Param | FnPos::DynParam, Kind::RefMut) if place.steps.is_empty() => format!("&mut *{text}"),
                    (FnPos::Param | FnPos::DynParam, Kind::Owned) if place.steps.is_empty() => format!("&mut {text}"),
                    (FnPos::Param | FnPos::DynParam, _) => {
                        // A stored callback into a lending slot, called through.
                        let (mut ps, _) = self.closure_params(slot);
                        for (i, rts) in self.slot_view_roots(slot) {
                            for (k, rt) in rts.into_iter().enumerate() {
                                ps.push((super::views::view_root_name(i, k), rt));
                            }
                        }
                        let mut names: Vec<String> = ps.iter().map(|(n, _)| n.clone()).collect();
                        let mut typed: Vec<String> = ps.iter().map(|(n, t)| format!("{n}: {t}")).collect();
                        // [rs-root-bundle]
                        if let Some((vars, bt)) = self.f.callee_bundle.clone().filter(|(vars, _)| self.fn_ty_takes_bundle(slot, vars)) {
                            typed.push(format!("__b_: {}", self.closure_bundle_ty(&bt, self.fn_ty_bundle_mut(slot, &vars))));
                            names.push("__b_".to_string());
                        }
                        format!("&mut |{}| ({text})({})", typed.join(", "), names.join(", "))
                    }
                    (FnPos::Stored, Kind::Owned) if place.steps.is_empty() && !self.f.arc_fns.contains(&place.root.0) => format!("std::sync::Arc::new({text})"),
                    (FnPos::Owned, Kind::Owned) if place.steps.is_empty() => text,
                    (_, _) => format!("{text}.clone()"),
                }
            }
            _ => {
                let v = self.value(a, indent);
                match pos {
                    // [rs-fn-field] A fn value a call answers (an `Arc<dyn Fn>`, as a fn
                    // returning one renders) is bound once and called through.
                    FnPos::Param | FnPos::DynParam if matches!(a.kind, ExprKind::Call { .. }) && !self.s.fn_ty_lends_mut(slot) => match self.fn_adapter(&a.ty, slot, "__f_", true) {
                        Some(c) => format!("&mut {{ let __f_ = {v}; move {c} }}"),
                        None => format!("&mut {v}"),
                    },
                    FnPos::Param | FnPos::DynParam => format!("&mut {v}"),
                    _ => v,
                }
            }
        }
    }

    /// [rs-fn-param-convention] [rs-proj-arm] A closure adapting a fn value
    /// of Salvo type `own`, called as `callee`, to the fn-typed `slot`: each
    /// argument is converted from the slot's pass mode to the value's own,
    /// and an argument the call retagged to a borrow (the instantiated slot
    /// has `proj` where the value's own parameter does not) arrives one
    /// reference deeper and is peeled first (`|__a0: &&String| keep(*__a0)`).
    /// `None` when the value fits the slot as it is, unless `always` (a
    /// stored callback, which is called through in any case).
    fn fn_adapter(&mut self, own: &Ty, slot: &Ty, callee: &str, always: bool) -> Option<String> {
        let own = self.s.unalias(own);
        let (_, lm) = self.closure_params(&own);
        let inst_slot = super::decls::subst_ty(slot, &self.f.call_subst);
        // [rs-lent] What the slot hands the value, at the call's types.
        let (sp, sm) = self.closure_params_at(slot, &inst_slot);
        let fn_params = |t: &Ty| -> Vec<Ty> {
            match t.strip_quals() {
                Ty::Fn { params, effects, .. } => salvo_core::threaded_effects(effects).iter().chain(params.iter()).cloned().collect(),
                Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => Vec::new(),
                _ => Vec::new(),
            }
        };
        let (inst_ps, own_ps) = (fn_params(&inst_slot), fn_params(&own));
        let fits = lm.len() == sm.len();
        let retag: Vec<bool> = (0..sm.len())
            .map(|i| fits && sm[i] != PassMode::Moved && inst_ps.get(i).is_some_and(is_proj) && !own_ps.get(i).is_some_and(is_proj))
            .collect();
        let retagged = retag.iter().any(|r| *r);
        // [rs-root-bundle] A value whose type takes no bundle into a slot
        // that does (or the other way) is called through, the bundle
        // dropped (or handed on from scope).
        let slot_b = self.f.callee_bundle.as_ref().filter(|(vars, _)| self.fn_ty_takes_bundle(slot, vars)).map(|(vars, b)| (b.clone(), self.fn_ty_bundle_mut(slot, vars)));
        let own_b = self.fn_ty_takes_bundle(&own, &self.f.bundle_vars.clone());
        let bundle_differs = slot_b.is_some() != own_b;
        if !always && !bundle_differs && !(fits && (lm != sm || retagged)) {
            return None;
        }
        let names: Vec<String> = sp.iter().map(|(n, _)| n.clone()).collect();
        let mut refused = false;
        let conv: Vec<String> = names
            .iter()
            .enumerate()
            .map(|(i, n)| {
                if !fits {
                    return n.clone();
                }
                let base = if retag[i] {
                    let m = if inst_ps.get(i).is_some_and(is_mut_borrow) { "&mut *" } else { "" };
                    format!("{m}*{n}")
                } else {
                    n.clone()
                };
                // [rs-callback-as-is] A fn value writing a `Mut` element the
                // slot lends read-only: no `&mut` reaches it.
                if (sm[i], lm[i]) == (PassMode::Lent, PassMode::LentMut) && !retag[i] && own_ps.get(i).is_some_and(|t| is_mut(t) && !is_proj(t)) {
                    refused = true;
                }
                match (sm[i], lm[i]) {
                    (PassMode::Moved, PassMode::Moved) | (PassMode::Lent, PassMode::Lent) | (PassMode::LentMut, PassMode::LentMut) => base,
                    (PassMode::Lent | PassMode::LentMut, PassMode::Moved) => format!("(*{base}).clone()"),
                    (PassMode::Moved, PassMode::Lent) => format!("&{base}"),
                    (PassMode::Moved, PassMode::LentMut) => format!("&mut {base}"),
                    (PassMode::LentMut, PassMode::Lent) => format!("&*{base}"),
                    (PassMode::Lent, PassMode::LentMut) => base,
                }
            })
            .collect();
        if refused && !self.f.free_cb_refused {
            self.error(messages::rs_callback_as_is_owned_element());
        }
        // Typed where the instantiated slot is concrete (a stored callback
        // or a retagged one says what arrives); otherwise the coercion to
        // the slot's `dyn FnMut` types the parameters.
        let concrete = !foreign_var(&inst_slot, &self.f.generics);
        let mut params: Vec<String> = if concrete && (always || retagged) {
            self.closure_params_at(slot, &inst_slot).0.iter().map(|(n, t)| format!("{n}: {t}")).collect()
        } else {
            names.clone()
        };
        // [rs-view] Views' roots pass straight through.
        let mut conv = conv;
        for (i, rts) in self.slot_view_roots(slot) {
            for (k, rt) in rts.into_iter().enumerate() {
                let r = super::views::view_root_name(i, k);
                params.push(if concrete && (always || retagged) { format!("{r}: {rt}") } else { r.clone() });
                conv.push(r);
            }
        }
        if let Some((bt, m)) = &slot_b {
            params.push(if concrete && (always || retagged) { format!("__b_: {}", self.closure_bundle_ty(bt, *m)) } else { "__b_".to_string() });
        }
        if own_b {
            // The closure's own root when the slot hands it one, else the
            // one in scope.
            let m = self.fn_ty_bundle_mut(&own, &self.f.bundle_vars.clone());
            conv.push(match (&slot_b, m) {
                (Some(_), true) => "&mut *__b_".to_string(),
                (Some(_), false) => "&*__b_".to_string(),
                (None, m) => self.bundle_reborrow(m),
            });
        }
        Some(format!("|{}| {callee}({})", params.join(", "), conv.join(", ")))
    }

    /// The parameter names and Rust types a closure of fn type `t` takes.
    /// It is rendered here: a callback handed this scope's bundle takes
    /// plain borrows ([rs-root-bundle]).
    fn closure_params(&mut self, t: &Ty) -> (Vec<(String, String)>, Vec<PassMode>) {
        let saved = std::mem::replace(&mut self.f.own_scope_fn, true);
        let r = self.closure_params_at(t, t);
        self.f.own_scope_fn = saved;
        r
    }

    /// The parameters of a closure for the fn-typed slot `slot` (whose
    /// declared types decide what arrives by reference), typed at `inst`.
    /// A mode is `Moved` for a by-value argument.
    fn closure_params_at(&mut self, slot: &Ty, inst: &Ty) -> (Vec<(String, String)>, Vec<PassMode>) {
        let Ty::Fn { params: sp, effects, .. } = slot.strip_quals() else { return (Vec::new(), Vec::new()) };
        let ip: Vec<Ty> = match inst.strip_quals() {
            Ty::Fn { params, .. } if params.len() == sp.len() => params.clone(),
            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => sp.clone(),
            _ => sp.clone(),
        };
        let mut out = Vec::new();
        let mut modes = Vec::new();
        // [throw] A throw is not threaded in [rs-throw-controlflow].
        for (i, e) in salvo_core::threaded_effects(effects).iter().enumerate() {
            // [effect-var] An effect variable is the pack the call binds it to.
            let h = self.ty(&super::decls::subst_ty(e, &self.f.call_subst));
            out.push((format!("__e{i}_"), format!("&{h}")));
            modes.push(PassMode::Lent);
        }
        let lends = self.s.fn_ty_lends_mut(slot);
        let handed = self.f.slot_stored && if self.f.own_scope_fn { self.fn_ty_handed_roots(&self.s.unalias(slot)) } else { self.slot_handed_roots(slot) };
        self.f.arrivals = vec![None; out.len()];
        for (i, p) in sp.iter().enumerate() {
            let mut mode = fn_ty_param_mode(slot, i);
            if lends && mode == PassMode::LentMut {
                mode = PassMode::Lent;
            }
            // [rs-lent] [rs-opt-borrow] A kept parameter arrives in the kept
            // form of the type the call binds it to, as `fn_ty` spells it.
            let rooted = |v: &str| self.f.callee_rooted.contains(v) || self.f.rooted_vars.contains(v);
            if self.fn_ty_kept(p, mode, lends || handed, &rooted).is_some() {
                let (rt, m, arrival) = self.lent_arrival(&ip[i], mode);
                out.push((format!("__a{i}_"), rt));
                modes.push(m);
                self.f.arrivals.push(Some(arrival));
                continue;
            }
            self.f.arrivals.push(None);
            // [rs-root-bundle] A plain slot's bare variable the call binds to
            // a projection (a handed struct's, `handed_reps`, or a slot's)
            // takes a borrow of it, whatever the closure's own type says.
            let at_slot = super::decls::subst_ty(p, &self.f.call_subst);
            let ipi = if is_proj(&at_slot) && !is_proj(&ip[i]) && !is_proj(p) && matches!(p.strip_quals(), Ty::Var(_)) { at_slot } else { ip[i].clone() };
            let inner = self.ty(&infer_nested_borrows(&ipi));
            let by_value = is_copy_ty(p) || is_proj(p) || matches!(p.strip_quals(), Ty::Fn { .. });
            // An array the slot lends is unsized, as `fn_ty` spells it.
            let inner = if !by_value && mode != PassMode::Moved && matches!(p.strip_quals(), Ty::Array(_)) { self.unsized_ty(&infer_nested_borrows(&ip[i])) } else { inner };
            let (rt, m) = if by_value {
                (inner, PassMode::Moved)
            } else {
                match mode {
                    PassMode::Moved => (inner, PassMode::Moved),
                    // [rs-str-borrow] A string the slot's own type lends is a `&str`.
                    PassMode::Lent if super::is_str(p) => ("&str".to_string(), PassMode::Lent),
                    PassMode::Lent => (format!("&{inner}"), PassMode::Lent),
                    PassMode::LentMut => (format!("&mut {inner}"), PassMode::LentMut),
                }
            };
            out.push((format!("__a{i}_"), rt));
            modes.push(m);
        }
        (out, modes)
    }

    fn lambda(&mut self, params: &[Param], ret: &Ty, body: &Block, slot: &Ty, pos: FnPos, indent: usize) -> String {
        let inst_slot = super::decls::subst_ty(slot, &self.f.call_subst);
        let inst_params: Vec<Ty> = match inst_slot.strip_quals() {
            Ty::Fn { params, effects, .. } => salvo_core::threaded_effects(effects).iter().chain(params.iter()).cloned().collect(),
            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => Vec::new(),
            _ => Vec::new(),
        };
        let saved_kinds = self.f.kinds.clone();
        // [rs-path] A parameter shadows a handle of the same name.
        let saved_handles = self.f.ref_handles.clone();
        for p in params {
            self.f.ref_handles.remove(&p.local.0);
        }
        let saved_ret = self.f.ret.replace(ret.clone());
        // [rs-lent] A lambda answers its own result, never the fn's lent one.
        let saved_lent_ret = (std::mem::take(&mut self.f.lent_ret), std::mem::take(&mut self.f.take_lent));
        // [rs-throw-controlflow] A closure throws only where its slot's fn
        // type says it may: it answers a `ControlFlow`, as a named fn that
        // may throw does, and a throw in it leaves it with `Break`.
        let lambda_throws = salvo_core::fn_type_throws(slot);
        let saved_throws = std::mem::replace(&mut self.f.throws, lambda_throws.clone());
        let saved_tries = std::mem::take(&mut self.f.tries);
        let saved_lt = self.f.ret_lt;
        self.f.ret_lt = false;
        let slot_effects = match slot.strip_quals() {
            Ty::Fn { effects, .. } => salvo_core::threaded_effects(effects).len(),
            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => 0,
            _ => 0,
        };
        let inst = Ty::Fn { params: params.iter().skip(slot_effects).map(|p| p.ty.clone()).collect(), ret: Box::new(ret.clone()), contract: None, effects: Vec::new() };
        let saved_stored = std::mem::replace(&mut self.f.slot_stored, matches!(pos, FnPos::Owned | FnPos::Stored));
        let (cps, modes) = self.closure_params_at(slot, &inst);
        let annotate = !matches!(pos, FnPos::Param | FnPos::DynParam);
        let walk_elem = self.f.walk_elems.contains(&(body as *const Block as usize));
        // [rs-generic-proj] A call-site callback over positions: each
        // parameter over a position is a handle into its container.
        let free = self.f.free_cbs.get(&(body as *const Block as usize)).cloned();
        // The call's lists of positions are its own arguments; inside the
        // callback a list of positions is checked as anywhere else.
        let saved_pls = if free.is_some() { Some(std::mem::replace(&mut self.f.pos_list_size, false)) } else { None };
        // [rs-iter-place] A wrapped callback is typed over the element its
        // wrapper resolves.
        let (cps, modes) = if walk_elem { self.closure_params_at(slot, &inst_slot) } else { (cps, modes) };
        let arrivals = std::mem::take(&mut self.f.arrivals);
        self.f.slot_stored = saved_stored;
        // A walk call's flags are for its own arguments, not a body inside one.
        let saved_wa = std::mem::replace(&mut self.f.walk_args, false);
        // [rs-iter-place] A lambda handed places it writes renders only as a
        // walk call's wrapped callback.
        if free.is_none() && !walk_elem && !self.f.walk_refused && params.iter().any(|p| is_proj(&p.ty) && is_mut(&p.ty) && !p.ty.is_ref() && writes_param(body, &p.local.0, &self.s.decls, &self.f.tys)) {
            self.error(messages::rs_iter_place_unsupported());
        }
        let mut ps = Vec::new();
        let mut peel = String::new();
        for (i, p) in params.iter().enumerate() {
            let n = rs_local(&p.local.0);
            let mode = modes.get(i).copied().unwrap_or(PassMode::Moved);
            // [rs-generic-proj] A position arrives lent (`&usize`, `&mut
            // usize`): the lambda holds a copy of it; reads and writes
            // through it resolve in the container.
            if let Some(h) = free.as_ref().and_then(|fl| fl.params.iter().find(|(j, _)| j + slot_effects == i)).map(|(_, h)| h.clone()) {
                // [rs-lent] Lent read-only, the position is its own lent form.
                let slot_mode = fn_ty_param_mode(slot, i.saturating_sub(slot_effects));
                let by_value = slot_mode == PassMode::Lent && arrivals.get(i).is_some_and(|a| a.is_some());
                peel.push_str(&format!("{}let {n}: usize = {}{n};\n", Self::pad(indent + 1), if by_value { "" } else { "*" }));
                self.f.tys.insert(p.local.0.clone(), p.ty.clone());
                let mut steps = h.steps.clone();
                steps.push(super::paths::SStep::Dyn(super::paths::PStep::Index, n.clone()));
                self.bind_handle(&p.local.0, super::paths::HandleBinding::Total(super::paths::Handle { root: h.root.clone(), steps }));
                let r = if by_value { "usize" } else if mode == PassMode::LentMut || slot_mode == PassMode::LentMut { "&mut usize" } else { "&usize" };
                ps.push(if annotate { format!("{n}: {r}") } else { n });
                continue;
            }
            let mut k = match mode {
                PassMode::Moved => Kind::Owned,
                PassMode::Lent => Kind::Ref,
                PassMode::LentMut => Kind::RefMut,
            };
            // [rs-lent] A kept type variable's parameter arrives as its lent
            // form: held as that, by value.
            let arrival = arrivals.get(i).cloned().flatten();
            if let Some(super::lent::Arrival::Held(t)) = &arrival {
                self.f.kinds.insert(p.local.0.clone(), Kind::Owned);
                self.f.tys.insert(p.local.0.clone(), t.clone());
                match cps.get(i) {
                    Some((_, t)) if annotate && !foreign_var(&p.ty, &self.f.generics) => ps.push(format!("mut {n}: {}", self.unspell_tuple(t))),
                    _ => ps.push(format!("mut {n}")),
                }
                continue;
            }
            // [rs-proj-generic] A borrowed element arriving by reference is
            // peeled to the borrow itself.
            // [rs-canbe-proj] A position arrives resolved: a callback over a
            // list of positions takes the element itself.
            let p_proj = (is_proj(&p.ty) || inst_params.get(i).is_some_and(is_proj)) && !p.ty.is_ref() && arrival.is_none();
            if p_proj && mode != PassMode::Moved && !walk_elem {
                // A lambda's written `Mut X` over a borrow it is lent
                // read-only (`(pl: Mut Player)` over a read-only walk) reads
                // it; a write through it has no place to go.
                let mut_peel = is_mut_borrow(&p.ty) && mode == PassMode::LentMut;
                if is_mut_borrow(&p.ty) && !mut_peel && writes_param(body, &p.local.0, &self.s.decls, &self.f.tys) {
                    self.error(messages::rs_iter_place_unsupported());
                }
                peel.push_str(&format!("{}let {n} = {}*{n};\n", Self::pad(indent + 1), if mut_peel { "&mut *" } else { "" }));
                k = if mut_peel { Kind::RefMut } else { Kind::Ref };
                self.f.tys.insert(p.local.0.clone(), inst_params.get(i).cloned().filter(is_proj).unwrap_or_else(|| p.ty.clone()));
            }
            // [rs-callback-as-is] A `Mut` element the slot lends read-only
            // (`f: (x: T)` at an owned `T := Mut Player`): the generic fn
            // walks its list `&`, so no `&mut` reaches the element.
            if mode == PassMode::Lent && !p_proj && !self.f.free_cb_refused && is_mut(&p.ty) && writes_param(body, &p.local.0, &self.s.decls, &self.f.tys) {
                self.error(messages::rs_callback_as_is_owned_element());
            }
            self.f.kinds.insert(p.local.0.clone(), k);
            self.f.tys.insert(p.local.0.clone(), p.ty.clone());
            match cps.get(i) {
                Some((_, t)) if annotate && !foreign_var(&p.ty, &self.f.generics) => ps.push(format!("mut {n}: {}", self.unspell_tuple(t))),
                _ => ps.push(format!("mut {n}")),
            }
        }
        // [rs-view] A view parameter's root comes after the declared ones;
        // the view resolves there in the body.
        let saved_views = self.f.views.clone();
        for p in params {
            self.f.views.remove(&rs_local(&p.local.0));
        }
        for (i, rts) in self.slot_view_roots(slot) {
            let Some(p) = params.get(i + slot_effects) else { continue };
            let mut roots = Vec::new();
            for rt in rts {
                let r = self.fresh("lvr");
                ps.push(if annotate { format!("{r}: {rt}") } else { r.clone() });
                self.f.kinds.insert(r.clone(), Kind::RefMut);
                roots.push(super::paths::Handle { root: r, steps: Vec::new() });
            }
            let ty = if self.s.view_in(&p.ty).is_some() { p.ty.clone() } else { inst_params.get(i + slot_effects).cloned().unwrap_or(Ty::Unknown) };
            self.bind_view(&rs_local(&p.local.0), &ty, roots);
        }
        // [rs-root-bundle] A closure at a bundled callee's callback over its
        // type parameters takes the call's bundle, last.
        let saved_cb = self.f.callee_bundle.take();
        let takes_bundle = saved_cb.as_ref().filter(|(vars, _)| !walk_elem && self.fn_ty_takes_bundle(slot, vars)).map(|(vars, b)| (b.clone(), self.fn_ty_bundle_mut(slot, vars)));
        let saved_bundle = (self.f.bundle.clone(), self.f.bundle_mut, self.f.bundle_val.clone());
        // [rs-root-bundle] A bundle of several roots: the closure's view of
        // them. A closure handed none sees none.
        let saved_tuple = (self.f.call_tuple.take(), self.f.tuple_scope.take());
        let saved_kept = self.f.kept_closure;
        if matches!(pos, FnPos::Owned | FnPos::Stored) {
            self.f.kept_closure = true;
        }
        if let Some((bt, m)) = &takes_bundle {
            self.f.tuple_scope = saved_tuple.0.clone().or_else(|| saved_tuple.1.clone()).filter(|t| &t.ty == bt);
            ps.push(if annotate { format!("__b_: {}", self.closure_bundle_ty(bt, *m)) } else { "__b_".to_string() });
            self.f.bundle = Some(bt.clone());
            self.f.bundle_mut = *m;
            self.f.bundle_val = "__b_".to_string();
            self.f.kinds.insert("__b_".to_string(), if *m { Kind::RefMut } else { Kind::Ref });
            if self.f.tuple_scope.is_some() {
                self.f.kept_closure = false;
            }
        }
        // [rs-root-bundle] Each root of the bundle the closure reads, itself
        // or through a position held in it, is rebound from the bundle;
        // neither it nor the position's name is captured.
        let mut unpack = String::new();
        let mut from_bundle: HashSet<String> = HashSet::new();
        if let Some(t) = self.f.tuple_scope.clone() {
            let mut reads: Vec<String> = Vec::new();
            walk_block(body, &mut |_| {}, &mut |e| {
                if let ExprKind::Read { place, .. } = &e.kind {
                    reads.push(place.root.0.clone());
                }
            });
            let own: HashSet<String> = params.iter().map(|p| p.local.0.clone()).collect();
            let mut used: Vec<usize> = Vec::new();
            for r in reads.iter().filter(|r| !own.contains(*r)) {
                let handle = matches!(self.handle_of(r), Some(super::paths::HandleBinding::Total(_)));
                let root = match self.handle_of(r) {
                    Some(super::paths::HandleBinding::Total(h)) => h.root,
                    _ => r.clone(),
                };
                if let Some(k) = t.roots.iter().position(|x| rs_local(x) == root || *x == root) {
                    if handle {
                        from_bundle.insert(r.clone());
                    }
                    from_bundle.insert(t.roots[k].clone());
                    if !used.contains(&k) {
                        used.push(k);
                    }
                }
            }
            used.sort();
            for k in used {
                let n = rs_local(&t.roots[k]);
                unpack.push_str(&format!("{}let {n} = __b_.{k};\n", Self::pad(indent + 1)));
                self.f.kinds.insert(t.roots[k].clone(), Kind::Ref);
            }
        }
        // A kept closure owns clones of what it captures, so inside it a
        // capture of a borrowed local is an owned value: passed on as `&x`,
        // not as the reference it was outside.
        let mv = if matches!(pos, FnPos::Owned | FnPos::Stored) { "move " } else { "" };
        // [rs-fn-field] A kept closure owns copies of its captures, so an
        // assignment to one would not reach the enclosing body's local.
        if !mv.is_empty() && !self.f.boxed_fnmut {
            let mut own: HashSet<String> = params.iter().map(|p| p.local.0.clone()).collect();
            let mut assigned: Vec<String> = Vec::new();
            let mut inner: Vec<String> = Vec::new();
            let mut read: Vec<String> = Vec::new();
            walk_block(body, &mut |s| match s {
                Stmt::Assign { place, .. } => assigned.push(place.root.0.clone()),
                Stmt::Let { local, .. } | Stmt::ForEach { local, .. } | Stmt::Narrow { local, .. } | Stmt::Alias { local, .. } => {
                    own.insert(local.0.clone());
                }
                _ => {}
            }, &mut |e| {
                if let ExprKind::Lambda { params, .. } = &e.kind {
                    inner.extend(params.iter().map(|p| p.local.0.clone()));
                }
                if let ExprKind::Read { place, .. } = &e.kind {
                    read.push(place.root.0.clone());
                }
            });
            own.extend(inner);
            let written = assigned.into_iter().find(|l| !own.contains(l) && saved_kinds.contains_key(l));
            if let Some(l) = &written {
                self.error(messages::rs_fn_field_writes_capture(l));
            }
            // [rs-mut-field] A capture holding a `Mut` field the fn writes
            // into (in the closure or out of it): the write is in place, so
            // the checker leaves the capture the caller's, and the closure's
            // copy and the caller's value would part.
            let shared = read.into_iter().filter(|_| written.is_none()).find(|l| !own.contains(l) && saved_kinds.contains_key(l) && self.f.writes.contains(l) && self.f.tys.get(l).is_some_and(|t| self.s.holds_mut_field(t)));
            if let Some(l) = shared {
                self.error(messages::rs_mut_field_kept_closure(&rs_local(&l)));
            }
        }
        let mut caps: Vec<String> = Vec::new();
        let mut lent_caps: Vec<(String, Ty)> = Vec::new();
        let mut handle_caps: HashMap<String, String> = HashMap::new();
        if !mv.is_empty() {
            walk_block(body, &mut |_| {}, &mut |e| {
                if let ExprKind::Read { place, .. } = &e.kind {
                    caps.push(place.root.0.clone());
                }
            });
            caps.sort();
            caps.dedup();
            let own: HashSet<String> = params.iter().map(|p| p.local.0.clone()).collect();
            caps.retain(|c| !own.contains(c) && saved_kinds.contains_key(c) && !from_bundle.contains(c));
            for c in &caps {
                // [rs-lent] A lent capture is the closure's own copy (below):
                // inside it, an owned value.
                if let Some(lt) = self.f.tys.get(c).filter(|t| super::lent::holds_lent(t)).cloned() {
                    let owned = match lt.flat_view().set_arms() {
                        Some(arms) => Ty::anon_union(arms.iter().map(Self::unlent).collect()),
                        None => Self::unlent(&lt.flat_view()),
                    };
                    self.f.tys.insert(c.clone(), owned);
                    lent_caps.push((c.clone(), lt));
                }
                if saved_kinds[c] == Kind::Ref {
                    self.f.kinds.insert(c.clone(), Kind::Owned);
                }
                // [rs-root-bundle] A projection held as its position for a
                // bundle of several roots, captured by a closure handed none:
                // a copy of what it is, as a borrowed capture is.
                if let (true, Some(super::paths::HandleBinding::Total(h))) = (self.f.bundle_pos.contains_key(c), self.handle_of(c)) {
                    let place = self.render_path(&h.root, &h.steps, false);
                    handle_caps.insert(c.clone(), format!("(&{place}).clone()"));
                    self.f.ref_handles.remove(c);
                    self.f.kinds.insert(c.clone(), Kind::Owned);
                }
            }
        }
        // [rs-loc] A lambda in a lending slot is a locator: it answers the
        // position in its anchor parameter.
        let lends = self.s.fn_ty_lends_mut(slot);
        let saved_loc = self.f.loc.take();
        let saved_li = (std::mem::take(&mut self.f.loc_index), std::mem::take(&mut self.f.loc_walks), std::mem::take(&mut self.f.loc_steps));
        let saved_pt = self.f.loc_pt.take();
        let saved_placed = self.f.placed.take();
        if lends {
            let anchor = params.iter().zip(&modes).find(|(p, m)| !is_copy_ty(&p.ty) && **m != PassMode::Moved).map(|(p, _)| p.local.0.clone()).unwrap_or_default();
            self.f.loc = Some((anchor, ret.strip_quals().has_none_arm()));
            self.f.loc_pt = self.handle_path_ty(ret);
        }
        let mut b = String::new();
        self.f.owners.push(Vec::new());
        // [rs-view] A lambda answering a view answers positions in the
        // parameter each root slot of its slot's result looks into.
        let view_ret: Option<Vec<String>> = self.s.fn_ty_view_result_params(slot).and_then(|ks| ks.iter().map(|k| params.get(k + slot_effects).map(|p| rs_local(&p.local.0))).collect());
        // A view of a view parameter looks into that view's root.
        let view_ret = view_ret.map(|rs| rs.iter().map(|r| self.param_view_root(r)).collect());
        let saved_vr = std::mem::replace(&mut self.f.ret_view_roots, view_ret);
        let saved_rp = self.f.ret_root_paths.take();
        b.push_str(&self.stmts(&body.stmts, indent + 1));
        if let Some(v) = &body.value {
            self.check_view_return(v, ret, indent + 1);
            // [rs-generic-proj] A callback answering a position answers
            // the one its parameter holds.
            let pos_answer = free.as_ref().filter(|fl| fl.answers_pos).map(|fl| {
                let own = match &peel_wrappers(v).kind {
                    ExprKind::Read { place, .. } if place.steps.is_empty() => params.iter().enumerate().any(|(i, p)| p.local == place.root && fl.params.iter().any(|(j, _)| j + slot_effects == i)).then(|| rs_local(&place.root.0)),
                    _ => None,
                };
                let mut returns = false;
                walk_block(body, &mut |s| returns |= matches!(s, Stmt::Return(..)), &mut |_| {});
                (own.filter(|_| !returns), fl.why.clone())
            });
            let code = if let Some((own, why)) = pos_answer {
                own.unwrap_or_else(|| {
                    self.error(messages::rs_generic_proj_shape(&why.0, &why.1, &why.2, "a callback over it answers something other than its own parameter, as its value"));
                    "0usize".to_string()
                })
            } else if lends {
                let opt = ret.strip_quals().has_none_arm();
                self.loc_expr(v, opt, indent + 1)
            } else {
                self.value_into(v, ret, indent + 1)
            };
            if lambda_throws.is_some() && !lends {
                b.push_str(&format!("{}std::ops::ControlFlow::Continue({code})\n", Self::pad(indent + 1)));
            } else {
                b.push_str(&format!("{}{code}\n", Self::pad(indent + 1)));
            }
        } else if lambda_throws.is_some() && ret.is_none_ty() {
            b.push_str(&format!("{}std::ops::ControlFlow::Continue(())\n", Self::pad(indent + 1)));
        }
        let b = format!("{unpack}{peel}{}", self.with_owners(b, indent + 1));
        self.f.loc = saved_loc;
        self.f.placed = saved_placed;
        (self.f.loc_index, self.f.loc_walks, self.f.loc_steps) = saved_li;
        self.f.ref_handles = saved_handles;
        if let Some(p) = saved_pls {
            self.f.pos_list_size = p;
        }
        self.f.views = saved_views;
        self.f.ret_view_roots = saved_vr;
        self.f.ret_root_paths = saved_rp;
        let lambda_pt = std::mem::replace(&mut self.f.loc_pt, saved_pt);
        self.f.kinds = saved_kinds;
        for (c, lt) in lent_caps {
            self.f.tys.insert(c, lt);
        }
        self.f.callee_bundle = saved_cb;
        (self.f.bundle, self.f.bundle_mut, self.f.bundle_val) = saved_bundle;
        (self.f.call_tuple, self.f.tuple_scope) = saved_tuple;
        self.f.kept_closure = saved_kept;
        self.f.walk_args = saved_wa;
        self.f.ret = saved_ret;
        (self.f.lent_ret, self.f.take_lent) = saved_lent_ret;
        self.f.ret_lt = saved_lt;
        self.f.throws = saved_throws;
        self.f.tries = saved_tries;
        let r = if free.as_ref().is_some_and(|fl| fl.answers_pos) {
            " -> usize".to_string()
        } else if lends {
            let p = lambda_pt.clone().map(|pt| self.path_rust(&pt)).unwrap_or_else(|| "usize".to_string());
            if ret.strip_quals().has_none_arm() { format!(" -> Option<{p}>") } else { format!(" -> {p}") }
        } else if lambda_throws.is_some() {
            // The slot's own type names it; inference does the rest.
            String::new()
        } else if ret.is_none_ty() || foreign_var(ret, &self.f.generics) {
            String::new()
        } else {
            format!(" -> {}", self.ty(ret))
        };
        let _ = &cps;
        let closure = format!("{mv}|{}|{r} {{\n{b}{}}}", ps.join(", "), Self::pad(indent));
        if mv.is_empty() {
            return closure;
        }
        let mut pre = String::new();
        for c in caps {
            let k = self.f.kinds[&c];
            let n = rs_local(&c);
            if let Some(v) = handle_caps.get(&c) {
                pre.push_str(&format!("let mut {n} = {v}; "));
                continue;
            }
            // [rs-lent] A lent capture is owned by the closure: its copy (a
            // union of lent arms arm by arm).
            if let Some(lt) = self.f.tys.get(&c).filter(|t| super::is_lent(t)).cloned() {
                let own = self.own_lent(&n, &lt, &c, false);
                pre.push_str(&format!("let mut {n} = {own}; "));
                continue;
            }
            if let Some(lt) = self.f.tys.get(&c).filter(|t| super::lent::holds_lent(t)).cloned() {
                match self.own_lent_union(&n, &lt, &c) {
                    Some((own, owned)) => {
                        let t = self.ty(&owned);
                        pre.push_str(&format!("let mut {n}: {t} = {own}; "));
                    }
                    None => self.error(messages::rs_lent_kept_capture(&n)),
                }
                continue;
            }
            match k {
                Kind::SelfField => pre.push_str(&format!("let mut {n} = self.{n}.clone(); ")),
                _ => pre.push_str(&format!("let mut {n} = {n}.clone(); ")),
            }
        }
        if pre.is_empty() { closure } else { format!("{{ {pre}{closure} }}") }
    }

    /// A fn declaration used as a value: a closure forwarding to it.
    fn fn_value(&mut self, e: &Expr, r: &FnRef, slot: &Ty, pos: FnPos, indent: usize) -> String {
        let FnRef::Decl(id) = r else {
            let FnRef::Local(l) = r else { unreachable!() };
            return rs_local(&l.0);
        };
        // [rs-view] A fn value's view result is read at its parameter whole
        // (`fn_ty_view_result_param`); a fn answering a view over a field of
        // its root would be resolved at the wrong place.
        // Since K3 such a view carries its path (`__root{k}_`), which the fn
        // value's caller reads.
        let carries = self.s.fn_decl(id).and_then(|f| self.s.view_of(&f.ret)).is_some_and(|(n, _)| self.s.view_root_structs.contains(&n));
        // [rs-mut-field] A fn that writes a `Mut` field of a parameter takes
        // it `&mut`; a fn type whose parameter is read-only takes `&`.
        if let (Some(f), Ty::Fn { params: slot_params, .. }) = (self.s.fn_decl(id), self.s.unalias(slot).strip_quals()) {
            let mismatch = f.params.iter().zip(slot_params).any(|(p, sp)| p.mode == PassMode::LentMut && !is_mut(sp) && !is_mut(&p.ty) && self.s.holds_mut_field(&p.ty));
            if mismatch {
                self.error(messages::rs_mut_field_fn_value(&id.name()));
                return String::new();
            }
        }
        // The fn writes the path of its own (parameter, root) pair and the
        // fn value's caller reads that of the slot's: the two must number
        // their shapes alike (a field of a type parameter is no shape of
        // the generic pair).
        if carries {
            let decl = self.s.fn_decl(id).map(|f| self.s.ret_root_pairs(f)).unwrap_or_default();
            let at = self.s.fn_ty_root_pairs(&super::decls::subst_ty(&self.s.unalias(slot), &self.f.call_subst));
            // One pair per root slot, compared slot by slot.
            let same = (0..decl.len().max(at.len())).all(|k| match (decl.get(k).cloned().flatten(), at.get(k).cloned().flatten()) {
                (None, None) => true,
                (Some((a, r)), Some((b, q))) => match (self.s.path_ty(&a, &r), self.s.path_ty(&b, &q)) {
                    (Ok(x), Ok(y)) => x.shapes == y.shapes,
                    _ => false,
                },
                _ => false,
            });
            if !same {
                self.error(messages::rs_view_unsupported("a fn answering a view over a field of its root, taken as a fn value whose type reaches the root another way"));
            }
        }
        if !carries && self.s.view_ret_steps.get(id).is_some_and(|steps| steps.iter().any(|x| !x.is_empty())) {
            self.error(messages::rs_view_unsupported("a fn answering a view over a field of its root, taken as a fn value"));
        }
        let saved_stored = std::mem::replace(&mut self.f.slot_stored, matches!(pos, FnPos::Owned | FnPos::Stored));
        let (ps, modes) = self.closure_params_at(slot, &e.ty);
        let arrivals = std::mem::take(&mut self.f.arrivals);
        self.f.slot_stored = saved_stored;
        let Ty::Fn { params, ret, effects, .. } = e.ty.strip_quals().clone() else {
            self.error(messages::rs_ir_fn_value_non_fn());
            return "()".to_string();
        };
        // [throw] A throw is not threaded in [rs-throw-controlflow].
        let effects = salvo_core::threaded_effects(&effects);
        let saved = self.f.kinds.clone();
        let inst_params: Vec<Ty> = match super::decls::subst_ty(slot, &self.f.call_subst).strip_quals() {
            Ty::Fn { params, effects, .. } => salvo_core::threaded_effects(effects).iter().chain(params.iter()).cloned().collect(),
            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => Vec::new(),
            _ => Vec::new(),
        };
        // [rs-callback-as-is] A fn writing through a parameter its slot lends
        // read-only (`each(squad, bump)` at `f: (x: T)`, `T := Mut Player`):
        // no `&mut` reaches the element. (Over positions the call wraps the
        // fn and hands it each element `&mut`, `free_args`.)
        if let Some(f) = self.s.fn_decl(id) {
            let lent_ro = f.params.iter().rev().zip(modes.iter().rev()).zip(inst_params.iter().rev()).any(|((p, m), at)| {
                p.mode == PassMode::LentMut && *m == PassMode::Lent && is_mut(&p.ty) && !is_proj(&p.ty) && !is_proj(at) && !at.is_ref()
            });
            if lent_ro && !self.f.free_cb_refused {
                self.f.kinds = saved;
                self.error(messages::rs_callback_as_is_owned_element());
                return String::new();
            }
        }
        let mut args = Vec::new();
        let mut peel = String::new();
        let slot_params: Vec<Ty> = match slot.strip_quals() {
            Ty::Fn { params, effects, .. } => salvo_core::threaded_effects(effects).iter().chain(params.iter()).cloned().collect(),
            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => Vec::new(),
            _ => Vec::new(),
        };
        for (i, ((n, _), m)) in ps.iter().zip(&modes).enumerate() {
            let mut t = if i < effects.len() { effects[i].clone() } else { params[i - effects.len()].clone() };
            let mut k = match m {
                PassMode::Moved => Kind::Owned,
                PassMode::Lent => Kind::Ref,
                PassMode::LentMut => Kind::RefMut,
            };
            // [rs-proj-generic] A borrowed element arrives one reference deeper.
            let mut consume = *m == PassMode::Moved;
            let arrival = arrivals.get(i).cloned().flatten();
            if let Some(super::lent::Arrival::Held(h)) = &arrival {
                // [rs-lent] Held as its lent form, as a kept parameter of
                // the fn's own type is.
                k = Kind::Owned;
                consume = false;
                self.f.kinds.insert(n.clone(), k);
                self.f.tys.insert(n.clone(), h.clone());
                args.push(Expr { ty: t, span: e.span, kind: ExprKind::Read { place: Place { root: Local(n.clone()), steps: Vec::new() }, consume, moved: false } });
                continue;
            }
            if let Some(it) = inst_params.get(i).filter(|t| is_proj(t) && arrival.is_none()) {
                if *m != PassMode::Moved && !is_proj(&t) {
                    peel.push_str(&format!("let {n} = *{n}; "));
                    t = it.clone();
                    k = Kind::Ref;
                } else if *m == PassMode::Moved && !is_proj(&t) && !is_copy_ty(&t) && slot_params.get(i).is_some_and(is_proj) {
                    // [fn-kept-borrow] A slot whose parameter is written
                    // `proj` passes the borrow itself (`&String`), which is
                    // what the value's kept parameter takes.
                    t = it.clone();
                    k = Kind::Ref;
                    consume = false;
                }
            }
            self.f.kinds.insert(n.clone(), k);
            self.f.tys.insert(n.clone(), t.clone());
            args.push(Expr { ty: t, span: e.span, kind: ExprKind::Read { place: Place { root: Local(n.clone()), steps: Vec::new() }, consume, moved: false } });
        }
        // [rs-view] The forwarded views resolve at the roots the closure
        // takes after its declared parameters.
        let saved_views = self.f.views.clone();
        let mut roots: Vec<(String, String)> = Vec::new();
        for (i, rts) in self.slot_view_roots(slot) {
            let k = i + effects.len();
            let (Some((n, _)), Some(a)) = (ps.get(k), args.get(k)) else { continue };
            let (n, ty) = (n.clone(), a.ty.clone());
            let mut hs = Vec::new();
            for (j, rt) in rts.into_iter().enumerate() {
                let r = super::views::view_root_name(i, j);
                self.f.kinds.insert(r.clone(), Kind::RefMut);
                hs.push(super::paths::Handle { root: r.clone(), steps: Vec::new() });
                roots.push((r, rt));
            }
            self.bind_view(&rs_local(&n), &ty, hs);
        }
        let want = match super::decls::subst_ty(slot, &self.f.call_subst).strip_quals() {
            Ty::Fn { ret: r, .. } if !super::body::foreign_var(r, &self.f.generics) || self.f.call_subst.is_empty() => (**r).clone(),
            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => (*ret).clone(),
            _ => (*ret).clone(),
        };
        let call = Expr { ty: want, span: e.span, kind: ExprKind::Call { site: None, target: FnRef::Decl(id.clone()), type_args: Vec::new(), root_bindings: Vec::new(), args, moved: false } };
        // [rs-throw-controlflow] Into a slot that may throw, the forwarding
        // closure answers the callee's `ControlFlow`: a throw leaves the
        // closure (not the enclosing fn), and a value is `Continue`.
        let slot_throws = salvo_core::fn_type_throws(slot);
        let saved_throws = std::mem::replace(&mut self.f.throws, slot_throws.clone());
        let saved_tries = std::mem::take(&mut self.f.tries);
        // [rs-root-bundle] At a bundled callee's callback the closure takes
        // the call's bundle, handed on to a bundled fn or dropped.
        let saved_cb = self.f.callee_bundle.take();
        let takes_bundle = saved_cb.as_ref().filter(|(vars, _)| self.fn_ty_takes_bundle(slot, vars)).map(|(vars, b)| (b.clone(), self.fn_ty_bundle_mut(slot, vars)));
        let saved_bundle = (self.f.bundle.clone(), self.f.bundle_mut, self.f.bundle_val.clone());
        if let Some((bt, m)) = &takes_bundle {
            self.f.bundle = Some(bt.clone());
            self.f.bundle_mut = *m;
            self.f.bundle_val = "__b_".to_string();
            self.f.kinds.insert("__b_".to_string(), if *m { Kind::RefMut } else { Kind::Ref });
            roots.push(("__b_".to_string(), self.closure_bundle_ty(bt, *m)));
        }
        let body = if self.s.fn_ty_lends_mut(slot) {
            // [rs-loc] The callee's locator.
            let ExprKind::Call { args, .. } = &call.kind else { unreachable!() };
            match self.s.fn_decl(id) {
                Some(f) => {
                    // [rs-path] A key's place is no value's at the slot's types.
                    if let Some((k, a)) = self.s.lend_param(f).and_then(|k| args.get(k).map(|a| (k, a))) {
                        if let Ok(inst) = self.s.path_ty(&a.ty, &salvo_core::ir::build::refs::storage(&call.ty)) {
                            self.key_place_shifted(f, k, &a.ty, &call.ty, &inst);
                        }
                    }
                    self.loc_call(id, f, &[], args, indent)
                }
                None => "0".to_string(),
            }
        } else if slot_throws.is_some() {
            let v = self.value(&call, indent);
            format!("std::ops::ControlFlow::Continue({v})")
        } else {
            self.value(&call, indent)
        };
        self.f.throws = saved_throws;
        self.f.tries = saved_tries;
        self.f.kinds = saved;
        self.f.views = saved_views;
        self.f.callee_bundle = saved_cb;
        (self.f.bundle, self.f.bundle_mut, self.f.bundle_val) = saved_bundle;
        // Annotated whenever the instantiated slot is concrete: inference
        // through `&mut *` needs the type.
        let inst_slot = super::decls::subst_ty(slot, &self.f.call_subst);
        let concrete = !foreign_var(&inst_slot, &self.f.generics);
        let annotate = !matches!(pos, FnPos::Param | FnPos::DynParam) || concrete;
        let mut ps: Vec<(String, String)> = if concrete && matches!(pos, FnPos::Param | FnPos::DynParam) { self.closure_params_at(slot, &inst_slot).0 } else { ps };
        self.f.arrivals.clear();
        ps.extend(roots);
        // [rs-opt-borrow] A union of `&mut` borrows arriving by value is
        // reborrowed arm by arm for the call, which needs it `mut`.
        let held_mut: HashSet<String> = ps.iter().zip(&arrivals).filter_map(|((n, _), a)| match a {
            Some(super::lent::Arrival::Held(h)) if super::param_lends_mut(&Param { local: Local(String::new()), ty: h.clone(), mode: PassMode::Moved, variadic: false, check: None, span: e.span }) => Some(n.clone()),
            _ => None,
        }).collect();
        let typed: Vec<String> = ps.iter().map(|(n, t)| {
            let m = if held_mut.contains(n) { "mut " } else { "" };
            if annotate { format!("{m}{n}: {t}") } else { format!("{m}{n}") }
        }).collect();
        let mv = if matches!(pos, FnPos::Owned | FnPos::Stored) { "move " } else { "" };
        if peel.is_empty() {
            format!("{mv}|{}| {body}", typed.join(", "))
        } else {
            format!("{mv}|{}| {{ {peel}{body} }}", typed.join(", "))
        }
    }

    /// [rs-proj-generic] A callee's result as its definition renders it:
    /// `proj` over a plain variable is the variable (the instantiation
    /// carries any borrow), and a nested `proj` over a variable a source
    /// parameter holds stays the callee's own borrow (`Vec<&'a T>`).
    fn callee_ret(&self, f: &salvo_core::ir::FnDecl) -> Ty {
        let vars = self.s.plain_proj_vars(&f.type_params, &f.params, &f.borrows);
        let tps: HashSet<String> = f.type_params.iter().map(|t| t.name.clone()).collect();
        let held: HashSet<String> = tps.difference(&vars).cloned().collect();
        super::strip_nested_var_proj_in(&super::strip_plain_proj(&f.ret, &vars), false, &tps, &held)
    }

    /// [copy-scalar-free] A borrow of a Copy scalar is the scalar: a call
    /// whose declared result is a `proj` the instantiation made a scalar
    /// reads it out.
    ///
    /// [rs-proj-flat] And a borrow of a borrow is the borrow: a declared
    /// `T in _` (rendered `&T`) instantiated at a `T` that is itself a
    /// borrow (`Str in _`, `&String`) answers `&&String`, where Salvo's type
    /// is `Str in _` (`Str in _ & _` is `Str in _`, [proj-type]); a shared
    /// reference is `Copy`, so the outer one is copied out (`*`,
    /// `.copied()`, `U1(*__v)`). `subst` is the call's instantiation.
    fn deref_scalar(&mut self, code: String, decl: &Ty, inst: &Ty, subst: &HashMap<String, Ty>) -> String {
        // A borrow the instantiation reads as a value.
        let owned = |d: &Ty, i: &Ty| is_proj(d) && !is_proj(i);
        // A borrow of a variable the instantiation made a borrow.
        let flat = |d: &Ty, i: &Ty| {
            let var = match d.strip_quals() {
                Ty::Var(v) | Ty::RootedVar { name: v, .. } => Some(v),
                Ty::Named { name, args, .. } if args.is_empty() => Some(name),
                Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) => None,
                _ => None,
            };
            is_proj(d) && is_proj(i) && var.is_some_and(|v| subst.get(v).is_some_and(|t| is_proj(t) && !is_ref(t)))
        };
        // [rs-str-borrow] A borrow of a variable the instantiation made a
        // string: the callee answers `&String` (its `&T`), and Salvo's
        // `Str in _` is a `&str`.
        let strv = |d: &Ty, i: &Ty| {
            let var = match d.strip_quals() {
                Ty::Var(v) | Ty::RootedVar { name: v, .. } => Some(v),
                Ty::Named { name, args, .. } if args.is_empty() => Some(name),
                Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) => None,
                _ => None,
            };
            is_proj(d) && is_proj(i) && super::is_str(i) && var.is_some_and(|v| subst.get(v).is_some_and(|t| !is_proj(t) && super::is_str(t)))
        };
        if owned(decl, inst) {
            return if is_copy_ty(inst) { format!("(*{code})") } else { format!("({code}).clone()") };
        }
        if flat(decl, inst) {
            return format!("(*{code})");
        }
        if strv(decl, inst) {
            return format!("String::as_str({code})");
        }
        let (da, ia) = (decl.strip_quals().value_arms(), inst.strip_quals().value_arms());
        if da.len() != ia.len() || !da.iter().zip(&ia).any(|(d, i)| owned(d, i) || flat(d, i) || strv(d, i)) {
            if let (Ty::Named { name: dn, args: dargs, .. }, Ty::Named { name: inn, args: iargs, .. }) = (decl.strip_quals(), inst.strip_quals()) {
                if dn == "List" && inn == "List" && dargs.len() == 1 && iargs.len() == 1 {
                    if owned(&dargs[0], &iargs[0]) {
                        let m = if is_copy_ty(&iargs[0]) { "copied" } else { "cloned" };
                        return format!("{code}.into_iter().{m}().collect::<Vec<_>>()");
                    }
                    if flat(&dargs[0], &iargs[0]) {
                        return format!("{code}.into_iter().copied().collect::<Vec<_>>()");
                    }
                    if strv(&dargs[0], &iargs[0]) {
                        return format!("{code}.into_iter().map(String::as_str).collect::<Vec<_>>()");
                    }
                }
            }
            return code;
        }
        let opt = decl.strip_quals().has_none_arm() && inst.strip_quals().has_none_arm();
        if da.len() == 1 {
            if flat(da[0], ia[0]) {
                return if opt { format!("{code}.copied()") } else { format!("(*{code})") };
            }
            if strv(da[0], ia[0]) {
                return if opt { format!("{code}.map(String::as_str)") } else { format!("String::as_str({code})") };
            }
            let m = if is_copy_ty(ia[0]) { "copied" } else { "cloned" };
            return if opt { format!("{code}.{m}()") } else if is_copy_ty(ia[0]) { format!("(*{code})") } else { format!("({code}).clone()") };
        }
        let n = da.len();
        let mut arms = Vec::new();
        for (i, (d, a)) in da.iter().zip(&ia).enumerate() {
            let p = self.arm_pat(decl, n, i, "__v_");
            let v = if flat(d, a) { "*__v_" } else if strv(d, a) { "String::as_str(__v_)" } else if is_proj(d) && !is_proj(a) { if is_copy_ty(a) { "*__v_" } else { "__v_.clone()" } } else { "__v_" };
            let carried = self.traced_arm(decl, i);
            let r = self.arm_built_from(inst, n, i, v, carried);
            if opt {
                arms.push(format!("Some({p}) => Some({r})"));
            } else {
                arms.push(format!("{p} => {r}"));
            }
        }
        if opt {
            arms.push("None => None".to_string());
        }
        format!("(match {code} {{ {} }})", arms.join(", "))
    }

    /// [rs-trace-thrown] An element's constant text, as a Rust string literal.
    pub(crate) fn element_lit(site: &salvo_core::ir::Hop) -> String {
        format!("\"{}\"", escape_string(&site.text()).replace('\u{1f}', "\\u{1f}"))
    }

    /// [error-trace-store] [rs-trace-hidden-field] The trace a `TraceSource` reads, as an owned
    /// `crate::trace::Trace`: a narrowing's trace local, or the `Result` of a compiler `Let` or a
    /// place, read through its hidden field (never moved).
    fn trace_of(&mut self, src: &salvo_core::ir::TraceSource, indent: usize) -> String {
        self.s.needs_trace = true;
        let place = src.place();
        let is_trace = place.steps.is_empty() && matches!(self.f.tys.get(&place.root.0), Some(Ty::Trace));
        let (text, _) = self.place_text(&place, indent);
        if is_trace {
            format!("{text}.clone()")
        } else {
            format!("({text}).__trace_()")
        }
    }

    /// [rs-trace-thrown] The site of a call that may throw, as an element literal.
    pub(crate) fn call_element(e: &Expr) -> Option<String> {
        match &e.kind {
            ExprKind::Call { site, .. } | ExprKind::MemberCall { site, .. } | ExprKind::HandlerCall { site, .. } | ExprKind::OwnCall { site, .. } => site.as_ref().map(Self::element_lit),
            _ => None,
        }
    }

    /// [rs-throw-controlflow] [rs-trace-thrown] A failure of message type `mt` leaving this point:
    /// to the innermost `try`, which builds its `Err` with the trace and its `caught` element, or out
    /// of the fn as the `Break` of its `ControlFlow`. `thrown` is a `crate::trace::Thrown<mt>`.
    fn propagate(&mut self, thrown: &str, mt: &Ty) -> String {
        self.s.needs_trace = true;
        if let Some((label, outcome, site)) = self.f.tries.last().cloned() {
            let arms: Vec<Ty> = outcome.strip_quals().value_arms().into_iter().cloned().collect();
            let msg = arms.get(1).cloned().unwrap_or(Ty::Unknown);
            let conv = self.into_union("__t_.msg", mt, &msg);
            let trace = match &site {
                Some(el) => format!("__t_.trace.push({el})"),
                None => "__t_.trace".to_string(),
            };
            let err = self.arm_path(&outcome, arms.len().max(2), 1);
            return format!("{{ let __t_ = {thrown}; break {label} {err}({conv}, {trace}) }}");
        }
        match self.f.throws.clone() {
            Some(t) => {
                let conv = self.into_union("__t_.msg", mt, &t);
                if conv == "__t_.msg" {
                    format!("return std::ops::ControlFlow::Break({thrown})")
                } else {
                    format!("{{ let __t_ = {thrown}; return std::ops::ControlFlow::Break(crate::trace::Thrown {{ msg: {conv}, trace: __t_.trace }}) }}")
                }
            }
            None => {
                self.error(messages::throw_outside_try());
                "unreachable!()".to_string()
            }
        }
    }

    /// [rs-trace-thrown] A call's failure `__m_` passed on: its element added (none for a site the
    /// compiler does not record, a forwarding closure's or a test harness's).
    fn pass_call(&mut self, e: &Expr, mt: &Ty) -> String {
        let thrown = match Self::call_element(e) {
            Some(el) => format!("crate::trace::Thrown {{ msg: __m_.msg, trace: __m_.trace.push({el}) }}"),
            None => "__m_".to_string(),
        };
        self.propagate(&thrown, mt)
    }

    /// A value of type `from` placed into `to`: an arm of a union, or
    /// itself.
    fn into_union(&mut self, code: &str, from: &Ty, to: &Ty) -> String {
        let ta: Vec<Ty> = to.strip_quals().value_arms().into_iter().cloned().collect();
        if ta.len() < 2 || alike(from, to) {
            return code.to_string();
        }
        if from.strip_quals().value_arms().len() >= 2 {
            return self.rewrap(code, from, to);
        }
        // [throw-row] A member marked with its declaration takes its own arm before an alike one.
        let tables = &self.s.ir.unions;
        let by_member = salvo_core::ir::unions::member_decl(from, tables).and_then(|m| ta.iter().position(|a| salvo_core::ir::unions::member_decl(a, tables) == Some(m)));
        match by_member.or_else(|| ta.iter().position(|a| alike(a, from))) {
            Some(i) => self.arm_built(to, ta.len(), i, code),
            None => code.to_string(),
        }
    }

    /// [rs-loc] [rs-path] A returned handle, as the path this locator
    /// answers: a path in its anchor parameter, of the locator's path type.
    fn loc_expr(&mut self, e: &Expr, opt: bool, indent: usize) -> String {
        // [rs-proj-held] A locator answering a writable projection owned on
        // some path answers the `Held`: a position in its anchor, or a value.
        if let Some(ret) = self.f.ret.clone().filter(held_mixed) {
            if self.f.placed.is_some() {
                self.error(messages::rs_proj_held_shape("is answered for a type parameter's places"));
                return "unreachable!()".to_string();
            }
            let anchor_root = match self.f.loc.clone() {
                Some((a, _)) => self.place_text(&Place { root: Local(a), steps: Vec::new() }, indent).0,
                None => String::new(),
            };
            let saved = self.f.held_prefix.replace(super::paths::Handle { root: anchor_root, steps: Vec::new() });
            let saved_names = std::mem::take(&mut self.f.held_names);
            let answer = std::mem::replace(&mut self.f.held_answer, true);
            let code = self.value_into(e, &ret, indent);
            self.f.held_answer = answer;
            self.f.held_prefix = saved;
            let names: Vec<(String, bool)> = std::mem::replace(&mut self.f.held_names, saved_names).into_iter().map(|(_, c, own)| (c, own)).collect();
            if names.is_empty() {
                return code;
            }
            return self.held_names_owned(&format!("({code})"), &names);
        }
        let wrap = |code: String, is_opt: bool| -> String {
            match (opt, is_opt) {
                (true, false) => format!("Some({code})"),
                (false, true) => format!("{code}.expect(\"salvo: value is absent\")"),
                _ => code,
            }
        };
        let Some(pt) = self.f.loc_pt.clone() else {
            self.error(messages::rs_path_locator_no_path_type());
            return "None".to_string();
        };
        let anchor_root = match self.f.loc.clone() {
            Some((a, _)) => self.place_text(&Place { root: Local(a), steps: Vec::new() }, indent).0,
            None => String::new(),
        };
        // A handle of the anchor, as this locator's path value; a `Placed`
        // locator's place of it.
        let placed = self.f.placed.clone();
        let anchor_arg = self.proj_root(&anchor_root, false);
        let place_of = move |v: String| -> String {
            match &placed {
                Some(var) => format!("{var}::place_in({anchor_arg}, {v})"),
                None => v,
            }
        };
        let value_of = |s: &mut Self, h: &super::paths::Handle| -> Option<String> {
            if h.root != anchor_root {
                s.error(messages::rs_loc_handle_outside_anchor());
                return None;
            }
            s.path_value(&h.steps, &pt).map(&place_of)
        };
        match &e.kind {
            ExprKind::MakeNone => "None".to_string(),
            ExprKind::Present { value } => {
                let c = self.loc_expr(value, false, indent);
                wrap(c, false)
            }
            ExprKind::Read { place, .. } if place.steps.is_empty() && self.f.loc_index.contains_key(&place.root.0) => {
                let h = self.f.loc_index[&place.root.0].clone();
                let v = value_of(self, &h).unwrap_or_else(|| "0".to_string());
                wrap(v, false)
            }
            ExprKind::Read { place, .. } if place.steps.is_empty() && self.handle_of(&place.root.0).is_some() => match self.handle_of(&place.root.0).unwrap() {
                super::paths::HandleBinding::Total(h) => {
                    let v = value_of(self, &h).unwrap_or_else(|| "0".to_string());
                    wrap(v, false)
                }
                super::paths::HandleBinding::Optional { var, prefix, pt: inner } => {
                    let x = self.fresh("x");
                    let mut steps = prefix.steps.clone();
                    steps.extend(self.steps_of_value(&inner, &x));
                    let h = super::paths::Handle { root: prefix.root, steps };
                    let v = value_of(self, &h).unwrap_or_else(|| "0".to_string());
                    wrap(format!("{var}.map(|{x}| {v})"), true)
                }
            },
            // [place] A field or index path off the anchor (or off a bound
            // handle of it): `list.items[i]`, its steps the path.
            ExprKind::Read { place, .. } if !place.steps.is_empty() && !matches!(self.handle_of(&place.root.0), Some(super::paths::HandleBinding::Optional { .. })) => {
                let mut pre = Vec::new();
                let Some(mut h) = self.anchor_handle(e, indent, &mut pre) else {
                    self.error(messages::rs_loc_returns_non_anchor_handle());
                    return "None".to_string();
                };
                // Each index checked here, at the locator's line, and
                // answered as the bare position.
                for k in 0..h.steps.len() {
                    if let super::paths::SStep::Dyn(_, c) = &h.steps[k] {
                        if c.starts_with("crate::index::SalvoIx(") {
                            let c = c.clone();
                            let at = self.render_path(&h.root, &h.steps[..k], false);
                            h.steps[k] = super::paths::SStep::Dyn(super::paths::PStep::Index, format!("{{ let __i_ = {c}; let _ = &{at}[__i_]; __i_.0 }}"));
                        }
                    }
                }
                let v = value_of(self, &h).unwrap_or_else(|| "0".to_string());
                if pre.is_empty() {
                    wrap(v, false)
                } else {
                    wrap(format!("{{ {} {v} }}", pre.join(" ")), false)
                }
            }
            _ => {
                // [rs-place] A place of this fn's own `T` forwarded unchanged
                // is already the caller's: the callee is passed this fn's
                // marker. Any other locator call answers its path.
                let fwd = self.f.placed.is_some() && self.forwards_own_place(e);
                self.f.placed_fwd = fwd;
                let m = self.locator(e, indent);
                self.f.placed_fwd = false;
                let Some(m) = m else {
                    self.error(messages::rs_loc_returns_non_anchor_handle());
                    return "None".to_string();
                };
                let q = self.fresh("q");
                let mut steps = m.prefix.steps.clone();
                steps.extend(self.steps_of_value(&m.pt, &q));
                let h = super::paths::Handle { root: m.prefix.root.clone(), steps };
                if fwd {
                    let raw = if h.root == anchor_root { self.path_value(&h.steps, &pt) } else { None };
                    if raw.as_deref() != Some(q.as_str()) || !m.pre.is_empty() {
                        self.error(messages::rs_loc_returns_non_anchor_handle());
                        return "None".to_string();
                    }
                    return match (m.opt, opt) {
                        (true, false) => format!("{}.expect(\"salvo: value is absent\")", m.code),
                        (false, true) => format!("Some({})", m.code),
                        _ => m.code,
                    };
                }
                let v = value_of(self, &h).unwrap_or_else(|| "0".to_string());
                // The callee's path is already this one: forward it as is.
                if v == q && m.pre.is_empty() {
                    return match (m.opt, opt) {
                        (true, false) => format!("{}.expect(\"salvo: value is absent\")", m.code),
                        (false, true) => format!("Some({})", m.code),
                        _ => m.code,
                    };
                }
                let pre = if m.pre.is_empty() { String::new() } else { format!("{} ", m.pre.join(" ")) };
                match (m.opt, opt) {
                    (true, true) => format!("{{ {pre}let {q} = {}?; Some({v}) }}", m.code),
                    (true, false) => format!("{{ {pre}let {q} = {}.expect(\"salvo: value is absent\"); {v} }}", m.code),
                    (false, true) => format!("{{ {pre}let {q} = {}; Some({v}) }}", m.code),
                    (false, false) => format!("{{ {pre}let {q} = {}; {v} }}", m.code),
                }
            }
        }
    }

    /// [rs-place] The locator call `call` as the place it answers, for a
    /// caller that borrows it: a `Placed` locator over a Copy scalar
    /// answers its path too (`Owned`), where read as a value it answers the
    /// element (`Stored`).
    fn index_locator(&mut self, call: &Expr, indent: usize) -> Option<super::paths::LocatorUse> {
        let saved = std::mem::replace(&mut self.f.placed_path, true);
        let m = self.locator(call, indent);
        self.f.placed_path = saved;
        m
    }

    /// [rs-path] Whether `e` is a call to a locator, which renders as a
    /// position (its path fn).
    pub(crate) fn lends_loc(&self, e: &Expr) -> bool {
        matches!(&e.kind, ExprKind::Call { target: FnRef::Decl(id), type_args, .. } if self.s.fn_decl(id).is_some_and(|f| self.s.is_locator(f) && !self.s.placed_stores(f, type_args)))
    }

    /// [rs-place] Whether `e` (a call, or `call ?: unreachable!()`) answers a
    /// place of this `Placed` locator's own `T` in its anchor unchanged: a
    /// `Placed` callee whose variable is bound to this fn's, given the anchor
    /// itself.
    fn forwards_own_place(&self, e: &Expr) -> bool {
        let mut e = e;
        if let ExprKind::Branch { arms, otherwise: None, .. } = &e.kind {
            if let [(c, b)] = arms.as_slice() {
                if let (ExprKind::Bool(true), [Stmt::Let { value, .. }]) = (&c.kind, b.stmts.as_slice()) {
                    e = value;
                }
            }
        }
        let ExprKind::Call { target: FnRef::Decl(id), type_args, args, .. } = &e.kind else { return false };
        let (Some(own), Some((anchor, _))) = (self.f.placed.as_ref(), self.f.loc.as_ref()) else { return false };
        let Some(callee) = self.s.fn_decl(id) else { return false };
        let Some(var) = self.s.placed_var(callee) else { return false };
        let bound_to_own = match self.s.placed_binding(callee, &var, type_args).map(|t| t.strip_quals()) {
            Some(Ty::Var(v)) => v == own,
            Some(Ty::Named { name, args, .. }) => args.is_empty() && name == own,
            _ => false,
        };
        let Some(k) = self.s.lend_param(callee) else { return false };
        let Some(mut a) = args.get(k) else { return false };
        while let ExprKind::DropMut { value } | ExprKind::BorrowAs { value, .. } | ExprKind::UnwrapArm { value, .. } | ExprKind::WrapArm { value, .. } = &a.kind {
            a = value;
        }
        bound_to_own && bare(a).is_some_and(|l| &l.0 == anchor)
    }

    /// A locator call as its path fn: the anchor argument read.
    pub(crate) fn loc_call(&mut self, id: &salvo_core::ir::DeclId, f: &salvo_core::ir::FnDecl, type_args: &[Ty], args: &[Expr], indent: usize) -> String {
        // [rs-place] A `Placed` callee's marker, spelled with `_` for every
        // type argument, which its arguments fill.
        let fwd = std::mem::take(&mut self.f.placed_fwd);
        let stored = std::mem::take(&mut self.f.placed_stored);
        let path = std::mem::take(&mut self.f.placed_path);
        let ta = match self.s.placed_var(f) {
            Some(var) => {
                let marker = if stored {
                    "crate::seq::Stored".to_string()
                } else if path && !fwd {
                    "crate::seq::Owned".to_string()
                } else {
                    self.s.placed_marker(self.s.placed_binding(f, &var, type_args), fwd)
                };
                let mut ts = vec!["_".to_string(); f.type_params.len()];
                ts.push(marker);
                format!("::<{}>", ts.join(", "))
            }
            None => String::new(),
        };
        let mut ps = self.fn_params(f);
        if let Some(a) = self.s.lend_param(f) {
            ps[a].mode = PassMode::Lent;
            ps[a].ty = self.s.unalias(&f.params[a].ty);
        }
        // The arguments at the call's instantiation, as a reader's are: a
        // key of a `Map<Str in _, V>` is lent twice.
        let saved_subst = std::mem::take(&mut self.f.call_subst);
        if type_args.len() == f.type_params.len() {
            self.f.call_subst = f.type_params.iter().map(|t| t.name.clone()).zip(type_args.iter().cloned()).collect();
        }
        let mut a = self.args(&ps, args, FnPos::Param, indent);
        // [rs-view] A view argument's root, alongside.
        let mut pre = Vec::new();
        a.extend(self.view_root_args(f, &ps, args, true, indent, &mut pre));
        self.f.call_subst = saved_subst;
        // [rs-path] A locator is its path fn, under its own name.
        if pre.is_empty() {
            format!("{}{ta}({})", self.fn_path(id), a.join(", "))
        } else {
            format!("{{ {} {}{ta}({}) }}", pre.join(" "), self.fn_path(id), a.join(", "))
        }
    }

    pub(crate) fn call(&mut self, e: &Expr, target: &FnRef, type_args: &[Ty], args: &[Expr], indent: usize) -> String {
        let take_lent = std::mem::take(&mut self.f.call_take_lent);
        // [rs-lent] A callee answering a result lent from several parameters
        // takes them at one lifetime: each lent value is shortened to it.
        let shared = matches!(target, FnRef::Decl(id) if self.s.fn_decl(id).and_then(|f| self.lent_result(f)).is_some_and(|(_, s)| s.len() > 1));
        let saved_shorten = std::mem::replace(&mut self.f.shorten_lent, shared);
        let code = self.call_inner(e, target, type_args, args, indent);
        self.f.shorten_lent = saved_shorten;
        // [rs-lent] A call answering a lent result (`Ref<'_, X>`) where an
        // owned `X` is wanted: its copy, the one the callee made before it
        // answered the lent form. A borrow or a scalar is its own copy.
        match self.lent_call_inst(e) {
            Some(inst) if !take_lent && !is_proj(&inst) && !is_copy_ty(&inst) => {
                // A copy of a writable value would part from it: Kotlin's
                // answer is the value itself.
                if super::decls::ty_carries_mut(&inst) {
                    let name = match target {
                        FnRef::Decl(id) => id.name().to_string(),
                        FnRef::Local(l) => l.0.clone(),
                    };
                    self.error(messages::rs_lent_mut_result(&name, &inst));
                }
                let t = self.ty(&inst);
                format!("<{t} as crate::lent::Own>::own({code})")
            }
            None if matches!(target, FnRef::Decl(id) if self.s.fn_decl(id).is_some_and(|f| self.lent_result(f).is_some())) => {
                if let FnRef::Decl(id) = target {
                    self.error(messages::rs_lent_result_binding(&id.name()));
                }
                code
            }
            _ => code,
        }
    }

    fn call_inner(&mut self, e: &Expr, target: &FnRef, type_args: &[Ty], args: &[Expr], indent: usize) -> String {
        let mut handed_deeper: Vec<usize> = Vec::new();
        // [proj-root-slot] A variable under one of the callee's slots is
        // bound to the projection the slot bound.
        let reps = match (&e.kind, target) {
            (ExprKind::Call { root_bindings, .. }, FnRef::Decl(id)) => {
                let reps = self.s.slot_reps(id, type_args, root_bindings, &self.f.own_slots);
                let base = reps.as_deref().unwrap_or(type_args);
                match self.s.fn_decl(id).and_then(|f| self.s.handed_reps(f, args, base).map(|r| (f, r))) {
                    Some((f, r)) => {
                        // A projection argument at a plain kept `T` the
                        // representation binds to the borrow is lent one deeper.
                        let lent: Vec<bool> = self.fn_params(f).iter().map(|p| super::lent::holds_lent(&p.ty)).collect();
                        for (i, p) in f.params.iter().enumerate() {
                            let Ty::Var(v) = p.ty.strip_quals() else { continue };
                            let Some(ti) = f.type_params.iter().position(|t| &t.name == v) else { continue };
                            if p.mode == PassMode::Lent && !lent.get(i).copied().unwrap_or(false) && r.get(ti).is_some_and(|t| t.is_proj()) && !base.get(ti).is_some_and(|t| t.is_proj()) && args.get(i).is_some_and(|a| is_proj(&peel_wrappers(a).ty) || matches!(&a.kind, ExprKind::BorrowAs { value, .. } if is_proj(&value.ty))) {
                                handed_deeper.push(i);
                            }
                        }
                        Some(r)
                    }
                    None => reps,
                }
            }
            _ => None,
        };
        let type_args: &[Ty] = reps.as_deref().unwrap_or(type_args);
        // [col-slice] [proj-disjoint] `b is Disjoint(a)` over arrays tests the
        // runs directly: the generic `qualifies` would take each slice as a
        // `&Vec`, which a run of one is not.
        if let FnRef::Decl(id) = target {
            let is_disjoint_test = id.name() == "qualifies"
                && id.path().first().is_some_and(|q| q == salvo_syntax::known::DISJOINT_QUALIFIER)
                && id.module().to_string() == "std.core.ref"
                && args.len() >= 2
                && matches!(salvo_core::ir::build::refs::storage(&args[0].ty), Ty::Array(_));
            if is_disjoint_test {
                self.s.needs_index = true;
                let b = self.borrow_shared(&args[0], indent);
                let a = self.borrow_shared(&args[1], indent);
                return format!("crate::index::salvo_disjoint({a}, {b})");
            }
            // [col-slice] A bound test over an array (`i is Idx(xs)`): the
            // qualifier's `qualifies` declares `index >= 0 && index <
            // measure(c)` ([`is_bound_test`]), so the test is that body over
            // the run, the measure handed in called directly: the generic
            // `qualifies` would take a borrowed array (`&[T]`) as a `&Vec`.
            if id.name() == "qualifies" && args.len() == 3 && type_args.first().is_some_and(|t| matches!(salvo_core::ir::build::refs::storage(t), Ty::Array(_))) {
                if let ExprKind::FnValue(m @ FnRef::Decl(_)) = &args[2].kind {
                    if self.s.ast_fn(id).is_some_and(is_bound_test) {
                        let ret = match args[2].ty.strip_quals() {
                            Ty::Fn { ret, .. } => ret.as_ref().clone(),
                            _ => Ty::Unknown,
                        };
                        let measure = Expr { ty: ret, span: e.span, kind: ExprKind::Call { site: None, target: m.clone(), type_args: Vec::new(), root_bindings: Vec::new(), args: vec![args[1].clone()], moved: false } };
                        let i = self.value(&args[0], indent);
                        let n = self.call(&measure, m, &[], &[args[1].clone()], indent);
                        return format!("{{ let __ix_: i32 = {i}; __ix_ >= 0 && __ix_ < {n} }}");
                    }
                }
            }
            // [rs-view] `b is Disjoint(a)` over views calls the views' own
            // test directly, so each view's root comes alongside.
            let is_view_disjoint = id.name() == "qualifies"
                && id.path().first().is_some_and(|q| q == salvo_syntax::known::DISJOINT_QUALIFIER)
                && id.module().to_string() == "std.core.ref"
                && args.len() == 3
                && self.s.view_of(&args[0].ty).is_some();
            if is_view_disjoint {
                if let ExprKind::FnValue(t @ FnRef::Decl(d)) = &args[2].kind {
                    if self.s.fn_decl(d).is_some_and(|f| f.params.iter().any(|p| self.s.view_of(&p.ty).is_some())) {
                        let inner = Expr { ty: e.ty.clone(), span: e.span, kind: ExprKind::Call { site: None, target: t.clone(), type_args: Vec::new(), root_bindings: Vec::new(), args: vec![args[1].clone(), args[0].clone()], moved: false } };
                        return self.call(&inner, t, &[], &[args[1].clone(), args[0].clone()], indent);
                    }
                }
            }
        }
        // [rs-path] A locator used as a value — a path fn: the path, walked once.
        if let FnRef::Decl(id) = target {
            // [rs-place] A `Placed` locator given a Copy scalar answers it.
            if let Some(f) = self.s.fn_decl(id).filter(|f| self.s.placed_stores(f, type_args)) {
                return self.loc_call(id, f, type_args, args, indent);
            }
        }
        if matches!(target, FnRef::Decl(id) if self.s.fn_decl(id).is_some_and(|f| self.s.is_locator(f))) || (!self.f.pos_ret && self.answers_free_position(e)) {
            if let Some(m) = self.locator(e, indent) {
                return self.materialize(m, &e.ty);
            }
        }
        match target {
            FnRef::Local(l) => {
                let ty = self.s.unalias(&self.f.tys.get(&l.0).cloned().unwrap_or(Ty::Unknown));
                let lends = self.s.fn_ty_lends_mut(&ty);
                // [rs-root-bundle] A fn kept past its call (a stored `Arc`, an
                // owned `impl Fn` parameter, a field) handed the bundle takes
                // plain borrows.
                let stored = self.f.arc_fns.contains(&l.0)
                    || matches!(self.f.kinds.get(&l.0), Some(Kind::SelfField))
                    || (self.f.param_names.contains(&l.0) && self.f.kinds.get(&l.0) == Some(&Kind::Owned));
                let saved_stored = std::mem::replace(&mut self.f.slot_stored, stored);
                let (_, mut modes) = self.closure_params(&ty);
                let arrivals = std::mem::take(&mut self.f.arrivals);
                self.f.slot_stored = saved_stored;
                if lends {
                    for m in modes.iter_mut() {
                        if *m == PassMode::LentMut {
                            *m = PassMode::Lent;
                        }
                    }
                }
                let ptys = match ty.strip_quals() {
                    Ty::Fn { params, effects, .. } => {
                        let mut v = effects.clone();
                        v.extend(params.iter().cloned());
                        v
                    }
                    Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => Vec::new(),
                    _ => Vec::new(),
                };
                let ps: Vec<Param> = args
                    .iter()
                    .enumerate()
                    .map(|(i, x)| {
                        let pt = ptys.get(i).cloned().unwrap_or_else(|| x.ty.clone());
                        let mode = modes.get(i).copied().unwrap_or(PassMode::Lent);
                        // [rs-lent] A kept type variable is handed its lent form.
                        if let Some(Some(super::lent::Arrival::Held(h))) = arrivals.get(i) {
                            return Param { local: Local(String::new()), ty: h.clone(), mode: PassMode::Moved, variadic: false, check: None, span: x.span };
                        }
                        // A by-value slot of a non-copy type moves.
                        Param { local: Local(String::new()), ty: pt, mode, variadic: false, check: None, span: x.span }
                    })
                    .collect();
                let saved_subst = std::mem::take(&mut self.f.call_subst);
                let (mut lets, mut a) = self.call_args_with(&ps, args, &[l.0.clone()], indent);
                self.f.call_subst = saved_subst;
                // [rs-view] A view argument's root comes alongside, `&mut`.
                let offset = ptys.len().saturating_sub(match ty.strip_quals() {
                    Ty::Fn { params, .. } => params.len(),
                    Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => 0,
                    _ => 0,
                });
                if !self.fn_ty_view_roots(&ty).is_empty() {
                    let mut pre = Vec::new();
                    let roots = self.fn_value_root_args(&ptys[offset..], &args[offset.min(args.len())..], indent, &mut pre);
                    lets.extend(pre);
                    a.extend(roots);
                }
                // [rs-root-bundle] A callback over the bundled fn's type
                // parameters is handed its bundle.
                let bvars = self.f.bundle_vars.clone();
                if self.f.bundle.is_some() && self.fn_ty_takes_bundle(&ty, &bvars) {
                    match self.bundle_arg_here(self.fn_ty_bundle_mut(&ty, &bvars)) {
                        Some(b) => a.push(b),
                        None => self.error(messages::rs_root_bundle_unsupported("a callback writing through the elements is called where the roots are held read-only")),
                    }
                }
                // [rs-slot-root] And each further group's root it takes.
                for r in self.f.extra_roots.clone() {
                    if self.fn_ty_takes_bundle(&ty, &r.vars) {
                        let m = self.fn_ty_bundle_mut(&ty, &r.vars);
                        if m && !r.mutable {
                            self.error(messages::rs_root_bundle_unsupported("a callback writing through the elements is called where the roots are held read-only"));
                        }
                        a.push(if m { format!("&mut *{}", r.val) } else { format!("&*{}", r.val) });
                    }
                }
                let kind = self.f.kinds.get(&l.0).copied().unwrap_or(Kind::Owned);
                let callee = match kind {
                    Kind::SelfField => format!("(self.{})", rs_local(&l.0)),
                    _ => rs_local(&l.0),
                };
                let code = if lets.is_empty() {
                    format!("{callee}({})", a.join(", "))
                } else {
                    format!("{{ {} {callee}({}) }}", lets.join(" "), a.join(", "))
                };
                // [rs-throw-controlflow] A fn value that may throw answers a
                // `ControlFlow`: a throw goes to the innermost `try`, or out
                // of the fn, as a named callee's does.
                let code = match salvo_core::fn_type_throws(&ty) {
                    Some(mt) => {
                        // [rs-trace-thrown] A local closure's `Break` type may be inferred only from
                        // this use, which reads its fields: the binding names it.
                        let prop = self.pass_call(e, &mt);
                        let thrown = self.ty(&mt);
                        format!("(match {code} {{ std::ops::ControlFlow::Continue(__v_) => __v_, std::ops::ControlFlow::Break(__m_) => {{ let __m_: crate::trace::Thrown<{thrown}> = __m_; {prop} }} }})")
                    }
                    None => code,
                };
                if !lends || self.f.want_path {
                    return code;
                }
                // [rs-loc] [rs-path] A locator callback: the element at the
                // path it answers.
                let mut pre = Vec::new();
                let anchor = ps.iter().zip(args).find(|(p, _)| !is_copy_ty(&p.ty)).and_then(|(_, a)| self.anchor_handle(a, indent, &mut pre));
                let (Some(anchor), Some(pt)) = (anchor, self.handle_path_ty(&e.ty)) else {
                    self.error(messages::rs_loc_lending_callback_not_place());
                    return code;
                };
                let m = super::paths::LocatorUse { pre, prefix: anchor, pt, code, opt: e.ty.strip_quals().has_none_arm() };
                self.materialize(m, &e.ty)
            }
            FnRef::Decl(id) => {
                let pos_ret = std::mem::take(&mut self.f.pos_ret);
                // [rs-generic-proj] [rs-host-abi] A type variable no slot is
                // written over, bound to a projection it holds or to a type
                // with roots: refused where the callee may keep a fn value
                // over it (§7 clauses 1 and 2), rendered by `free_plan`
                // otherwise, a platform fn's as a Salvo fn's.
                let mut flagged: Vec<(String, Ty)> = Vec::new();
                if let Some(f) = self.s.fn_decl(id) {
                    let send = matches!(id.name(), "send" | "Reply.send") && self.s.ast_fn(id).is_some_and(|af| af.intrinsic);
                    let sig = super::generic_proj::CalleeSig { type_params: &f.type_params, params: &f.params[f.effect_params.min(f.params.len())..], implicit_params: f.implicit_params, ret: &f.ret, slotted: self.s.slotted.of_fn(f), handed: self.s.slotted.handed_vars(f) };
                    let vars = if send { Vec::new() } else { self.s.generic_proj_vars(&sig, type_args, &self.f.own_proj) };
                    let intrinsic = self.s.ast_fn(id).is_some_and(|af| af.intrinsic);
                    let kept = if send || intrinsic { None } else { self.s.keeps_fn_over_call(&sig, type_args, &self.f.own_proj) };
                    // An owned place joined with a projection at a bare `T`
                    // (the checker's Q-G1: `same(q, d)` binds `Player in (squad |
                    // d)`) would be lent as a borrow of a borrow: not
                    // rendered yet.
                    let joined = f.type_params.iter().zip(type_args).filter(|(_, b)| b.is_proj()).find(|(tp, _)| {
                        f.params.iter().zip(args).skip(f.effect_params).any(|(p, a)| matches!(&p.ty, Ty::Var(g) if g == &tp.name) && matches!(&a.kind, ExprKind::Held { lent: true, composite: false, value } if !value.ty.is_proj()))
                    });
                    // [rs-host-abi] std's runtime takes its `T` `Send +
                    // 'static`: it cannot be handed a borrow.
                    let borrowed = f.type_params.iter().zip(type_args).find(|(tp, b)| self.s.host_static(f, &tp.name) && self.s.holds_proj(b));
                    if let Some((tp, b)) = borrowed {
                        self.error(messages::rs_host_abi_static(&f.name, &tp.name, &b.to_string()));
                        return "()".to_string();
                    }
                    if let Some((tp, b)) = joined {
                        self.error(messages::rs_generic_proj_shape(&f.name, &tp.name, &b.to_string(), "an owned place is joined with a projection at it"));
                        return "()".to_string();
                    }
                    if let Some((var, ty, why)) = kept {
                        // Refused whole: the call renders nothing more (one
                        // mistake, one diagnostic).
                        self.error(messages::rs_generic_proj_shape(&f.name, &var, &ty.to_string(), why));
                        return "()".to_string();
                    } else if !intrinsic {
                        // An intrinsic is lowered in place, over what the
                        // caller holds.
                        flagged = vars.clone();
                    }
                }
                if let Some(af) = self.s.ast_fn(id) {
                    if af.intrinsic {
                        return self.intrinsic_call(e, id, af, type_args, args, indent);
                    }
                }
                let Some(f) = self.s.fn_decl(id) else {
                    self.error(messages::rs_ir_call_no_declaration(&self.s.ir.ref_name(id)));
                    return "()".to_string();
                };
                let mut ps = self.fn_params(f);
                // [rs-fn-field] A callee keeping its callbacks takes them owned.
                if self.stores_callbacks_only(f) {
                    for p in ps.iter_mut() {
                        if matches!(p.ty.strip_quals(), Ty::Fn { .. }) {
                            p.mode = PassMode::Moved;
                        }
                    }
                }
                // [rs-slot-root] A type variable under a top-level slot of
                // the callee, bound to a projection: the borrow `&X` where
                // every occurrence is read-only, the position where one is
                // written (the Rust rendering record §2.3).
                // [rs-lent] A call the IR states no type arguments for (a
                // forwarding closure's) spells what its arguments bind: a
                // lent form, `Ref<'_, T>`, does not let rustc infer `T`.
                let inferred: Vec<Ty>;
                let type_args: &[Ty] = if type_args.is_empty() && !f.type_params.is_empty() && self.fn_params(f).iter().any(|p| super::lent::holds_lent(&p.ty)) {
                    let m = call_subst_of(f, &[], args);
                    inferred = f.type_params.iter().map(|t| m.get(&t.name).cloned().unwrap_or(Ty::Unknown)).collect();
                    if inferred.iter().all(|t| !t.is_unknown()) { &inferred } else { type_args }
                } else {
                    type_args
                };
                let mut top_args: Vec<Ty> = type_args.to_vec();
                let bound_args: Vec<Ty> = type_args.to_vec();
                let mut top_reps: Vec<(String, String, super::slots::TopRep)> = Vec::new();
                let mut top_pos_tis: Vec<usize> = Vec::new();
                // [rs-mixed-arg] One bound arm by arm over a mixed union:
                // the borrowed element where every occurrence is lent
                // read-only, the union otherwise (the Rust rendering record §6.2).
                let mut mixed_borrow: Vec<(String, String, Ty)> = Vec::new();
                // [rs-proj-held] The one top-level slot variable made at the `Held`, with the type.
                let mut held_slot: Option<(String, Ty)> = None;
                // An implicit's fill carries no type arguments: where every
                // variable of the callee is a slot's bound arm by arm, each
                // is the element the arms give (below).
                if type_args.is_empty() && !f.type_params.is_empty() {
                    let tops = self.top_slots(f);
                    let all = (0..f.type_params.len()).all(|ti| tops.iter().any(|(t, v, s)| *t == ti && self.mixed_borrow(e, f, args, v, s).is_some()));
                    if all {
                        top_args = vec![Ty::Unknown; f.type_params.len()];
                    }
                }
                if top_args.len() == f.type_params.len() {
                    // [rs-proj-held] What `value_into` asked of this call, taken so the calls among
                    // its arguments render as their own.
                    let held_req = self.f.held_call.take();
                    for (ti, v, s) in self.top_slots(f) {
                        if let Some((arms, el)) = self.mixed_borrow(e, f, args, &v, &s) {
                            top_args[ti] = el;
                            mixed_borrow.push((v, s, arms));
                            continue;
                        }
                        // Any other shape takes the union, as the binding
                        // spells it (`slot_reps`), where the backend renders
                        // it so.
                        // Refused: the call's arguments are not rendered,
                        // so the refusal is the call's one diagnostic.
                        if self.mixed_arms(e, f, &v, &s).is_some() && self.mixed_union_refused(e, f, args, &v, &s, &top_args[ti]) {
                            return "()".to_string();
                        }
                        let arg = top_args[ti].clone();
                        if !self.s.holds_proj(&arg) {
                            continue;
                        }
                        match self.top_rep(f, &v, &s, &e.ty) {
                            Ok(rep) => {
                                if rep == super::slots::TopRep::Position {
                                    top_pos_tis.push(ti);
                                }
                                top_args[ti] = super::slots::top_type_arg(&arg, rep);
                                // [rs-proj-held] A join of positions and named values is the
                                // answer's type, which names its container; only this call's own
                                // slot over it is made at the `Held`.
                                if held_mixed(&top_args[ti]) {
                                    match (held_req.clone(), &held_slot) {
                                        (Some(h), None) => {
                                            top_args[ti] = h.clone();
                                            held_slot = Some((v.clone(), h));
                                        }
                                        _ => {
                                            self.error(messages::rs_proj_held_shape("is answered by a generic call that joins places at a slot no local holds"));
                                            return "()".to_string();
                                        }
                                    }
                                }
                                top_reps.push((v, s, rep));
                            }
                            Err(super::slots::TopRefusal::Element) => self.error(messages::rs_slot_root_element(&f.name, &v)),
                        }
                    }
                    if held_req.is_some() && held_slot.is_none() {
                        self.error(messages::rs_proj_held_shape("is answered by a generic call this backend makes at no `Held`"));
                        return "()".to_string();
                    }
                }
                // [rs-mixed-arg] An unslotted variable held as the borrowed
                // element of its mixed arguments (`eq(u, w)` over `eq<T>(a: T?,
                // b: T?)`); a fill, which carries no type arguments, only
                // where every variable is one.
                let mut bare_mixed = self.bare_mixed(f, type_args, args);
                if type_args.is_empty() && bare_mixed.len() != f.type_params.len() {
                    bare_mixed.clear();
                }
                if !bare_mixed.is_empty() && top_args.len() != f.type_params.len() {
                    top_args = vec![Ty::Unknown; f.type_params.len()];
                }
                for (ti, _, el) in &bare_mixed {
                    top_args[*ti] = el.clone();
                }
                let type_args: &[Ty] = &top_args;
                let saved_subst = std::mem::take(&mut self.f.call_subst);
                if type_args.len() == f.type_params.len() {
                    self.f.call_subst = f.type_params.iter().map(|t| t.name.clone()).zip(type_args.iter().cloned()).collect();
                }
                // [generic-union-span] If the return type nests under the
                // span binding, the result comes back nested and is
                // flattened to `e.ty` after the call. Captured while the
                // substitution is live.
                let span_ret = self.span_nested_slot(&f.ret);
                let here = self.location(e.span);
                let saved_at = std::mem::replace(&mut self.f.split_at, Some(here));
                // [rs-canbe-proj] [rs-pos-list] A list of positions may be
                // passed where its root comes alongside: to a list-of-places
                // parameter, or as the list of a fn rooted over a slotted type
                // parameter.
                let rooted = self.rooted_vars(f);
                // [rs-lent] [rs-canbe-proj] A rooted callee's callbacks over
                // its rooted variables take the elements, plain borrows.
                let saved_callee_rooted = { let pv = self.plain_vars(f); std::mem::replace(&mut self.f.callee_rooted, pv) };
                // [rs-pos-list] `i is Idx(hurt)` measures the list alone
                // (through its `size`, the list's length), so it takes the
                // positions as they are.
                let measures = id.name() == "qualifies"
                    && id.module().to_string() == "std.core.index"
                    && id.path().first().is_some_and(|q| q == "Idx");
                let takes_pos_lists: Vec<usize> = (0..ps.len())
                    .filter(|&i| measures || is_pos_list(&ps[i].ty) || rooted.iter().any(|r| r.lists.contains(&i)))
                    .collect();
                let mut pos_args: Vec<Option<String>> = args.iter().map(|x| self.pos_list_arg(x).or_else(|| self.temp_pos_list(x, indent))).collect();
                // [rs-generic-proj] An owned list of `Mut` elements given to an
                // unslotted `List<T>` whose call answers a list of positions in
                // it (`filter(squad, keep)`): the list is passed as its own
                // positions, so `T` is the position, as over a list of
                // positions (the slotted form's `rooted_vars` rendering, read
                // off the call's type rather than a slot).
                let own_pos = if flagged.is_empty() && is_pos_list(&e.ty) { self.own_pos_lists(f, type_args, args, &mut pos_args, &e.ty, indent) } else { Vec::new() };
                for (_, _, v, b) in &own_pos {
                    flagged.push((v.clone(), b.clone()));
                }
                // [rs-generic-proj] The free variables held as positions,
                // and the call-site callbacks over them (the Rust rendering record
                // §2.1, §3); with a written top-level slot's (§2.3).
                let mut free = super::generic_proj::FreePlan::default();
                let mut free_refused = false;
                let saved_fcr = self.f.free_cb_refused;
                if !flagged.is_empty() {
                    match self.free_plan(f, &flagged, args, &pos_args, &e.ty, pos_ret) {
                        Ok(p) => {
                            if let Some((v, root)) = self.borrow_captures(f, &flagged, args, &p) {
                                let b = flagged.iter().find(|(x, _)| *x == v).map(|(_, t)| t.to_string()).unwrap_or_default();
                                self.error(messages::rs_generic_proj_shape(&f.name, &v, &b, &format!("the callee is given a fn value that captures `{root}` beside another use of it")));
                                return "()".to_string();
                            }
                            free = p
                        }
                        Err(r) => {
                            free_refused = true;
                            match r {
                                super::generic_proj::FreeRefusal::Shape(v, t, why) => self.error(messages::rs_generic_proj_shape(&f.name, &v, &t.to_string(), why)),
                                super::generic_proj::FreeRefusal::TwoReps(v) => self.error(messages::rs_generic_proj_two_reps(&f.name, &v)),
                                super::generic_proj::FreeRefusal::Held(callee) => self.error(messages::rs_canbe_proj_unsupported(&callee, "answers them held inside a value (an iterator over the list, say)")),
                            }
                        }
                    }
                }
                // Handed to `locator` once the call is rendered: a call among
                // its arguments must not clear it.
                let ret_pos = if pos_ret { free.ret_pos.clone() } else { None };
                let free_pos_tis: Vec<usize> = free.pos.iter().map(|p| p.ti).collect();
                // Set once the call is rendered: a call among its arguments
                // sets its own.
                let free_ret_root = free.pos.iter().find(|p| super::generic_proj::list_over(&f.ret, &p.var)).map(|p| p.root.clone());
                for p in &free.pos {
                    if let Some(b) = bound_args.get(p.ti) {
                        self.f.call_subst.insert(p.var.clone(), super::slots::top_type_arg(b, super::slots::TopRep::Position));
                    }
                }
                for (v, s, rep) in &top_reps {
                    if *rep != super::slots::TopRep::Position {
                        continue;
                    }
                    let (Some(ti), Some((root, at))) = (f.type_params.iter().position(|t| &t.name == v), self.top_slot_root(f, args, v, s)) else { continue };
                    let root = self.norm_handle(root);
                    free.at_slots.extend(at);
                    let elem = super::generic_proj::elem_of(&bound_args[ti]);
                    free.pos.push(super::generic_proj::FreePos { var: v.clone(), ti, root, elem });
                }
                if !free.pos.is_empty() {
                    if let Err((v, why)) = self.free_callbacks(f, args, &mut free) {
                        let b = free.pos.iter().find(|p| p.var == v).and_then(|p| bound_args.get(p.ti)).cloned().unwrap_or(Ty::Unknown);
                        match why {
                            super::generic_proj::CbRefusal::Captures(root) => self.error(messages::rs_generic_proj_shape(&f.name, &v, &b.to_string(), &format!("the callee is given a fn value that captures `{root}` beside another use of it"))),
                            super::generic_proj::CbRefusal::Shape(why) => self.error(messages::rs_generic_proj_shape(&f.name, &v, &b.to_string(), why)),
                        }
                        free.cbs.clear();
                        self.f.free_cb_refused = true;
                    }
                }
                // [rs-generic-proj] Each callback lambda over a position is
                // rendered over it (`lambda`).
                for cb in free.cbs.iter().filter(|c| c.kind == super::generic_proj::CbKind::Lambda) {
                    let ExprKind::Lambda { body, .. } = &peel_wrappers(&args[cb.idx]).kind else { continue };
                    let Ty::Fn { params: fps, ret: fret, .. } = self.s.unalias(&ps[cb.idx].ty).strip_quals().clone() else { continue };
                    let over: Vec<(usize, super::paths::Handle)> = fps.iter().enumerate().filter_map(|(j, fp)| free.pos.iter().find(|p| super::generic_proj::bare_plain(fp, &p.var)).map(|p| (j, p.root.clone()))).collect();
                    let answers_pos = free.pos.iter().any(|p| super::generic_proj::bare_plain(&fret, &p.var));
                    let p0 = &free.pos[0];
                    let why = (f.name.clone(), p0.var.clone(), bound_args.get(p0.ti).map(|t| t.to_string()).unwrap_or_default());
                    self.f.free_cbs.insert(body as *const Block as usize, FreeLambda { params: over, answers_pos, why });
                }
                for (i, l) in pos_args.iter().enumerate() {
                    if l.is_some() && !takes_pos_lists.contains(&i) && !free.lists.contains(&i) && !free_refused {
                        self.error(messages::rs_pos_list_unsupported("passed to a parameter that does not take its root alongside"));
                    }
                }
                // [rs-pos-list] A rooted fn's callback lent an element of the
                // positions and answering a borrow (`map(hurt, (p) -> p)`)
                // would hand back a reference the rebinding closure cannot
                // name a lifetime for.
                let lends_pos = rooted.iter().any(|r| r.lists.iter().any(|&li| pos_args.get(li).is_some_and(|l| l.is_some())));
                if lends_pos && args.iter().any(|a| matches!(a.ty.strip_quals(), Ty::Fn { ret, .. } if self.s.holds_proj(ret))) {
                    self.error(messages::rs_pos_list_unsupported("given to a callback that answers a projection of its element"));
                }
                let pl = self.f.pos_list_size || pos_args.iter().any(|l| l.is_some());
                let saved_pl = std::mem::replace(&mut self.f.pos_list_size, pl);
                // [rs-canbe-proj] A callback over a `T` given positions is
                // rendered over the element they resolve to: the rooted
                // callee rebinds it.
                for (var, li) in rooted.iter().map(|r| (&r.var, r.lists[0])) {
                    if pos_args.get(li).is_some_and(|l| l.is_some()) {
                        if let Some((_, el)) = super::rooted::pos_list_root(&args[li].ty) {
                            self.f.call_subst.insert(var.clone(), el);
                        }
                    }
                }
                // [rs-iter-place] [rs-root-bundle] A walk of writable places
                // whose elements a callback writes (or one the caller holds
                // as positions): the walk is over positions, its root the
                // call's bundle, the callbacks over the elements wrapped.
                // [rs-root-bundle] A struct handing its fns places of several
                // roots (`Mapping`'s `e` and `u` apart, a mapping answering
                // places of another list): the call's bundle is the tuple of
                // the roots. A call among the arguments of one making it
                // takes the same; another bundle in scope, or a walk of
                // positions beside it, is refused.
                let tuple = self.call_tuple_bundle(f, args, &e.ty);
                let tuple = match tuple {
                    Ok(t) => t,
                    Err(why) => {
                        if !std::mem::replace(&mut self.f.tuple_refused, true) {
                            self.error(messages::rs_root_bundle_unsupported(&format!("`{}` is handed a struct whose fns take places of several roots, and {why}", f.name)));
                        }
                        return "()".to_string();
                    }
                };
                if let (false, Ty::Named { name, roots, .. }) = (tuple.is_some(), e.ty.strip_quals()) {
                    let held: Vec<Vec<Ty>> = self.s.slotted.handed_over(name).iter().filter_map(|(ri, _)| match roots.get(*ri) {
                        Some(Ty::Link(rs)) if !rs.is_empty() => Some(rs.clone()),
                        _ => None,
                    }).collect();
                    if held.windows(2).any(|w| w[0] != w[1]) {
                        let named: Vec<String> = held.iter().map(|rs| rs.iter().map(|r| format!("`{r}`")).collect::<Vec<_>>().join(" | ")).collect();
                        self.error(messages::rs_root_bundle_unsupported(&format!("`{}` answers a `{}` whose elements are in {} and {}, two roots where its fns are handed one", f.name, salvo_core::typekey::plain(name), named[0], named[named.len() - 1])));
                        return "()".to_string();
                    }
                }
                let forced = self.f.force_pos.remove(&(e as *const Expr as usize));
                let errors_before = self.s.errors.len();
                let walk = if !rooted.is_empty() {
                    None
                } else {
                    match self.walk_call(f, &ps, args, &e.ty, forced, indent) {
                        Some(Ok(w)) => Some(w),
                        Some(Err(why)) => {
                            self.error(messages::rs_iter_place_call(&f.name, why));
                            self.f.walk_refused = true;
                            None
                        }
                        None if forced => {
                            self.error(messages::rs_iter_place_call(&f.name, "is not a fn the backend renders over positions"));
                            None
                        }
                        None => None,
                    }
                };
                if let Some(w) = &walk {
                    self.f.call_subst.insert(w.t_var.clone(), w.elem.clone());
                }
                let cb_bodies: HashSet<usize> = walk
                    .iter()
                    .flat_map(|w| w.callbacks.iter())
                    .filter_map(|&j| match &peel_wrappers(&args[j]).kind {
                        ExprKind::Lambda { body, .. } => Some(body as *const Block as usize),
                        _ => None,
                    })
                    .collect();
                let cb_args: HashSet<usize> = walk.iter().flat_map(|w| w.callbacks.iter()).flat_map(|&j| [&args[j] as *const Expr as usize, peel_wrappers(&args[j]) as *const Expr as usize]).collect();
                let saved_wca = std::mem::replace(&mut self.f.walk_cb_args, cb_args);
                let saved_we = std::mem::replace(&mut self.f.walk_elems, cb_bodies);
                // [rs-iter-place] A walk of positions a `?Next` fill steps
                // (`free.walks`) is copied out step by step, as a walk
                // call's argument is (and a refused call reports once).
                let saved_wa = std::mem::replace(&mut self.f.walk_args, walk.is_some() || !free.walks.is_empty() || free_refused);
                // [rs-root-bundle] A bundled callee's callbacks take the
                // call's bundle: the one in scope, the root of a walk of
                // positions, or none.
                let bundle_vars = self.bundle_vars_of(f);
                // [rs-slot-root] A callee with several groups that take a
                // root is rendered at its declaration only: its call would
                // hand each group its own root.
                if self.s.errors.len() == errors_before && bundle_vars.is_some() && self.hidden_roots(f).len() > 1 {
                    self.error(messages::rs_root_bundle_unsupported("a fn whose steps walk two iterators (one hidden root each) is called"));
                }
                // [rs-slot-root] A body with several groups hands one root on
                // to a bundled callee, which is not built.
                if self.s.errors.len() == errors_before && bundle_vars.is_some() && !self.f.extra_roots.is_empty() {
                    self.error(messages::rs_root_bundle_unsupported("a fn whose steps walk two iterators calls another fn over iterators"));
                }
                if tuple.is_some() && (walk.is_some() || !free.walks.is_empty()) && !std::mem::replace(&mut self.f.tuple_refused, true) {
                    self.error(messages::rs_root_bundle_unsupported(&format!("`{}` is handed a struct whose fns take places of several roots beside a walk of positions", f.name)));
                }
                let call_bundle_ty = match (&walk, &tuple) {
                    (Some(w), _) => format!("Vec<{}>", self.ty(&w.elem)),
                    (None, Some(t)) => t.ty.clone(),
                    (None, None) => self.f.bundle.clone().unwrap_or_else(|| "()".to_string()),
                };
                let saved_tuple = std::mem::replace(&mut self.f.call_tuple, tuple.clone());
                let saved_cb = std::mem::replace(&mut self.f.callee_bundle, bundle_vars.clone().map(|v| (v, call_bundle_ty.clone())));
                // [rs-mixed-arg] An argument at a slot lent as the element
                // is first lent as the union (a single arm wrapped into it),
                // then viewed as its arm's value (`mixed_args`).
                let mut arg_ps = ps.clone();
                for (v, s, arms) in &mixed_borrow {
                    self.mixed_params(f, args, v, s, arms, &mut arg_ps);
                }
                let (mut lets, mut a) = if sig::ref_anchors(self.s.slotted.of_fn(f)).is_empty() { self.call_args(&arg_ps, args, indent) } else { self.anchored_args(f, &arg_ps, args, indent) };
                // [rs-loop-temp] A string literal lent to a `Str` parameter the
                // result holds a borrow of is the `'static` literal itself, so
                // a borrow kept past the statement is of no temporary.
                let ret_roots = f.ret.roots_of();
                for (j, p) in arg_ps.iter().enumerate().take(args.len()) {
                    let held = ret_roots.iter().any(|r| matches!(r, Ty::ValueRef { path, at, .. } if *path == p.local.0 && at.is_empty()));
                    if held && j < a.len() && p.mode == PassMode::Lent && super::is_str(&p.ty) && !is_proj(&p.ty) {
                        if let ExprKind::Str(lit) = &peel_wrappers(&args[j]).kind {
                            a[j] = format!("\"{}\"", escape_string(lit));
                        }
                    }
                }
                if !top_reps.is_empty() {
                    let saved_held = std::mem::replace(&mut self.f.held_slot, held_slot.clone());
                    self.top_slot_args(f, args, &top_reps, &mut a);
                    self.f.held_slot = saved_held;
                }
                for (v, s, _) in &mixed_borrow {
                    self.mixed_args(f, args, &arg_ps, v, s, &mut a);
                }
                if !bare_mixed.is_empty() {
                    self.bare_mixed_args(f, args, &bare_mixed, &mut a);
                }
                for &i in free.deeper.iter().chain(&handed_deeper) {
                    if i < a.len() {
                        let simple = a[i].starts_with('&') || a[i].chars().all(|c| c.is_alphanumeric() || c == '_');
                        a[i] = if simple { format!("&{}", a[i]) } else { format!("&({})", a[i]) };
                    }
                }
                if !free.pos.is_empty() {
                    for (i, place, _, _) in &own_pos {
                        if *i < a.len() {
                            a[*i] = format!("&(0..{place}.len()).collect::<Vec<usize>>()");
                        }
                    }
                    self.free_args(&free, &ps, args, &mut lets, &mut a, indent);
                    for cb in &free.cbs {
                        if let ExprKind::Lambda { body, .. } = &peel_wrappers(&args[cb.idx]).kind {
                            self.f.free_cbs.remove(&(body as *const Block as usize));
                        }
                    }
                }
                self.f.callee_bundle = saved_cb;
                self.f.walk_elems = saved_we;
                self.f.walk_cb_args = saved_wca;
                self.f.walk_args = saved_wa;
                self.f.free_cb_refused = saved_fcr;
                if let Some(w) = &walk {
                    self.render_walk_call(w, &ps, &mut lets, &mut a);
                    if !w.forced {
                        let binds = std::mem::take(&mut self.f.walk_binds);
                        for (k, b) in binds.into_iter().enumerate() {
                            lets.insert(k, b);
                        }
                    }
                }
                self.f.pos_list_size = saved_pl;
                self.f.split_at = saved_at;
                // [rs-view] A view argument's root, alongside.
                // [rs-view] A view stored into a list or optional of views
                // the call lends mutably must look into that binding's root.
                for (i, x) in args.iter().enumerate() {
                    let ExprKind::Read { place, .. } = &peel_wrappers(x).kind else { continue };
                    let text = rs_local(&place.root.0);
                    let lends_mut = f.params.get(i).is_some_and(|p| p.mode == PassMode::LentMut);
                    if !place.steps.is_empty() || !lends_mut || !self.f.views.contains_key(&text) || self.s.view_of(&x.ty).is_some() {
                        continue;
                    }
                    for (j, v) in args.iter().enumerate() {
                        if j != i && self.s.view_in(&v.ty).is_some() {
                            self.check_view_store(&text, v, indent);
                        }
                    }
                }
                let roots = self.view_root_args(f, &ps, args, false, indent, &mut lets);
                // [proj-anchor] [rs-view] A view anchored in another
                // parameter is positions in that very argument: computed
                // first (and every argument before it, keeping the order),
                // so the root's own borrow is the only one the call takes.
                let view_anchors = sig::view_anchors(self.s.slotted.of_fn(f));
                if let Some(last) = view_anchors.iter().map(|(v, _)| *v).max() {
                    for j in 0..=last.min(a.len().saturating_sub(1)) {
                        let anchored = view_anchors.iter().any(|(v, _)| *v == j);
                        let pure = matches!(&args[j].kind, ExprKind::Read { .. } | ExprKind::Int(_) | ExprKind::Long(_) | ExprKind::Float(_) | ExprKind::Double(_) | ExprKind::Bool(_) | ExprKind::Char(_) | ExprKind::Str(_) | ExprKind::Unit | ExprKind::MakeNone);
                        if !pure && (anchored || !view_anchors.iter().any(|(_, k)| *k == j)) {
                            let t = self.fresh("va");
                            lets.push(format!("let {t} = {};", a[j]));
                            a[j] = t;
                        }
                    }
                }
                a.extend(roots);
                // [rs-slot-root] A list over projections of a concrete,
                // non-Copy type is a list of borrows; an owned list is not.
                for (i, p) in ps.iter().enumerate().take(args.len()).filter(|_| f.kind != salvo_core::ir::FnKind::Platform) {
                    let elem = |t: &Ty| match t.strip_quals() {
                        Ty::Named { name, args, .. } if name == "List" => args.first().cloned(),
                        _ => None,
                    };
                    let Some(pe) = elem(&self.s.unalias(&p.ty)) else { continue };
                    let concrete = is_proj(&pe) && !is_mut(&pe) && matches!(pe.strip_quals(), Ty::Named { .. }) && !is_copy_ty(&pe);
                    if concrete && elem(&args[i].ty).is_some_and(|ae| !is_proj(&ae)) {
                        let callee = self.s.ir.ref_name(id);
                        self.error(messages::rs_slot_root_concrete_element(callee.split('@').next().unwrap_or(&callee), &p.local.0));
                    }
                }
                // [rs-pos-list] A list-of-places parameter's root, lent `&mut`.
                for i in 0..ps.len() {
                    if !is_pos_list(&ps[i].ty) || super::rooted::pos_list_param_root(&ps, i).is_some() {
                        continue;
                    }
                    match pos_args.get(i).cloned().flatten().and_then(|l| self.f.pos_lists.get(&l).cloned()) {
                        Some(h) => {
                            let r = self.root_arg(&h, true);
                            a.push(r);
                        }
                        None => self.error(messages::rs_pos_list_unsupported("passed without a known root")),
                    }
                }
                // [rs-canbe-proj] Each rooted parameter's root and how its
                // elements are held: a list of positions resolves against its
                // root; a list of `Mut` elements whose places the result holds
                // is passed as its own positions; anything else holds its
                // elements itself, with the root `()`.
                let mut rooted_tf: Vec<(Option<usize>, String, String, String)> = Vec::new();
                // [rs-slot-root] The root each rooted parameter's group is
                // passed, by its place, and whether `&mut`.
                let mut group_roots: Vec<Vec<(String, bool)>> = Vec::new();
                for r in &rooted {
                    group_roots.push(Vec::new());
                    let ti = f.type_params.iter().position(|t| t.name == r.var);
                    let li = r.lists[0];
                    // [rs-canbe-proj] Positions travel in the fn's lists and
                    // its list results only: an element elsewhere (an
                    // iterator's, a parameter's own) would need its root.
                    let at_position = pos_args.get(li).is_some_and(|l| l.is_some());
                    if at_position {
                        let list_result = matches!(f.ret.strip_quals(), Ty::Named { name, args, .. } if name == "List" && args.first().is_some_and(|a| super::rooted::is_bare_var(a, &r.var)));
                        let held = super::rooted::mentions(&f.ret, &r.var) && !list_result;
                        // [rs-canbe-proj] An element taken beside the list
                        // (`contains(hurt, p)`) passes as its position in the
                        // list's root, read through the root as the list's are.
                        let list_root = pos_args.get(li).cloned().flatten().and_then(|l| self.f.pos_lists.get(&l).cloned()).map(|h| self.norm_handle(h));
                        let mut other = false;
                        for (i, p) in ps.iter().enumerate().skip(f.effect_params) {
                            if r.lists.contains(&i) || matches!(self.s.unalias(&p.ty).strip_quals(), Ty::Fn { .. }) || !super::rooted::mentions(&p.ty, &r.var) {
                                continue;
                            }
                            let pos = match (&list_root, super::rooted::is_bare_var(&p.ty, &r.var)) {
                                (Some(root), true) => self.position_in(&args[i], root, indent, &mut lets),
                                _ => None,
                            };
                            match pos {
                                Some(code) => a[i] = format!("&{code}"),
                                None => other = true,
                            }
                        }
                        if (held && !self.f.walk_args) || other {
                            let callee = f.name.clone();
                            let why = if held { "answers them held inside a value (an iterator over the list, say)" } else { "takes one of its elements in another parameter" };
                            self.error(messages::rs_canbe_proj_unsupported(&callee, why));
                        }
                    }
                    let bound = ti.and_then(|ti| type_args.get(ti)).cloned();
                    let own = bound.as_ref().is_some_and(|b| !b.is_ref() && !b.is_proj() && b.quals().iter().any(|q| q.name == "Mut") && !is_copy_ty(b)) && holds_position(&e.ty);
                    if let Some(h) = pos_args.get(li).cloned().flatten().and_then(|l| self.f.pos_lists.get(&l).cloned()) {
                        let (c, el) = super::rooted::pos_list_root(&args[li].ty).unwrap_or((Ty::Unknown, Ty::Unknown));
                        // Every list of the variable hands its positions'
                        // root: one group, one root.
                        for &lj in &r.lists {
                            if let Some(hj) = pos_args.get(lj).cloned().flatten().and_then(|l| self.f.pos_lists.get(&l).cloned()) {
                                let hj = self.norm_handle(hj);
                                let key = self.render_path(&hj.root, &hj.steps, false);
                                group_roots.last_mut().expect("pushed").push((key, r.mutable));
                            }
                        }
                        let root = self.root_arg(&h, r.mutable);
                        a.push(root);
                        let (ct, et) = (self.ty(&c), self.ty(&el));
                        rooted_tf.push((ti, "usize".to_string(), ct, et));
                    } else if own {
                        let mut pre = Vec::new();
                        let h = self.anchor_handle(&args[li], indent, &mut pre).filter(|_| pre.is_empty());
                        let Some(h) = h.map(|h| self.norm_handle(h)) else {
                            self.error(messages::rs_pos_list_unsupported("answered over a list that is not a place"));
                            continue;
                        };
                        let place = self.render_path(&h.root, &h.steps, false);
                        a[li] = format!("&(0..{place}.len()).collect::<Vec<usize>>()");
                        group_roots.last_mut().expect("pushed").push((place, r.mutable));
                        let root = self.root_arg(&h, r.mutable);
                        a.push(root);
                        let lt = salvo_core::ir::build::refs::storage(&args[li].ty);
                        let el = match lt.strip_quals() {
                            Ty::Named { args: xs, .. } => xs.first().map(salvo_core::ir::build::refs::storage).unwrap_or(Ty::Unknown),
                            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => Ty::Unknown,
                            _ => Ty::Unknown,
                        };
                        let (ct, et) = (self.ty(&lt), self.ty(&el));
                        rooted_tf.push((ti, "usize".to_string(), ct, et));
                    } else {
                        a.push(if r.mutable { "&mut ()".to_string() } else { "&()".to_string() });
                        rooted_tf.push((None, String::new(), "()".to_string(), "_".to_string()));
                    }
                }
                // [rs-root-bundle] The bundle, last.
                if let Some(w) = &walk {
                    let wr = self.norm_handle(w.root.clone());
                    let key = self.render_path(&wr.root, &wr.steps, false);
                    group_roots.push(vec![(key, w.mutable)]);
                    let r = self.root_arg(&w.root, w.mutable);
                    a.push(r);
                } else if let (Some(t), Some(_)) = (&tuple, &bundle_vars) {
                    if self.bundled_fn_mut(f) && !std::mem::replace(&mut self.f.tuple_refused, true) {
                        self.error(messages::rs_root_bundle_unsupported(&format!("`{}` writes through places of several roots", f.name)));
                    }
                    let b = self.tuple_bundle_arg(t);
                    a.push(b);
                } else if bundle_vars.is_some() {
                    match self.bundle_arg_here(self.bundled_fn_mut(f)) {
                        Some(b) => a.push(b),
                        None => self.error(messages::rs_root_bundle_unsupported("a fn writing through the elements is called where the roots are held read-only")),
                    }
                }
                match super::slots::root_conflict(&group_roots) {
                    Some(super::slots::RootConflict::TwoRoots) => self.error(messages::rs_slot_root_two_roots(&f.name)),
                    Some(super::slots::RootConflict::Shared) => self.error(messages::rs_slot_root_shared(&f.name)),
                    None => {}
                }
                // [runtime-kept-fn] A kept callback: boxed and owned, or a
                // plain fn.
                for i in 0..args.len() {
                    if let Some((boxed, _)) = self.s.kept_param(f, i) {
                        // [runtime-kept-fn] A boxed `FnMut` may write what it
                        // captures (its own copy, as the runtime's bodies do).
                        let saved = std::mem::replace(&mut self.f.boxed_fnmut, boxed);
                        let c = self.fn_arg(&args[i], &ps[i].ty, if boxed { FnPos::Owned } else { FnPos::Local }, indent);
                        self.f.boxed_fnmut = saved;
                        a[i] = if boxed { format!("std::boxed::Box::new({c})") } else { c };
                    }
                }
                self.f.call_subst = saved_subst;
                self.f.callee_rooted = saved_callee_rooted;
                let path = self.fn_path(id);
                let tps = f.type_params.len();
                let erased = self.s.ast_fn(id).is_some_and(|af| {
                    let fi = self.s.file_of(id).unwrap_or(0);
                    self.s.erased.fns.contains(&(fi, af.name.span))
                });
                let impl_params = self.stores_callbacks_pub(f);
                if impl_params {
                    self.refuse_recursive_callback(f, args);
                }
                let spell = |s: &mut Self, t: &Ty| s.ty(t);
                // [rs-lent] [rs-array] A variable bound to a writable run of
                // a list is spelled as the array whose `Mut` form the run is
                // (`Mut<'_, SalvoArray<i32>>` is `&mut [i32]`), where the
                // callee holds it only lent; elsewhere it would be owned.
                let mut runs: Vec<Option<Ty>> = vec![None; type_args.len()];
                for (i, (tp, t)) in f.type_params.iter().zip(type_args).enumerate() {
                    let Some(run) = super::lent::list_run(t) else { continue };
                    match self.var_lent_use(f, &tp.name) {
                        (true, true) => runs[i] = Some(run),
                        (true, false) => self.error(messages::rs_lent_writable_run(&f.name, &tp.name)),
                        _ => {}
                    }
                }
                // [rs-lent] A lent form does not let rustc infer the type it
                // lends: a walk holding positions is spelled over them.
                let lent_callee = ps.iter().any(|p| super::lent::holds_lent(&p.ty));
                let ta = if walk.is_some() {
                    String::new()
                } else if !rooted.is_empty() {
                    // [rs-canbe-proj] Spelled whole: each root's type and
                    // element, the representation where it is a position.
                    let known = type_args.len() == tps && type_args.iter().all(|t| !t.is_unknown() && !super::body::foreign_var(t, &self.f.generics));
                    let mut ts: Vec<String> = if known {
                        type_args.iter().map(|t| spell(self, t)).map(|t| if t.replace("'_", "").contains('\'') { "_".to_string() } else { t }).collect()
                    } else {
                        vec!["_".to_string(); tps]
                    };
                    ts.extend(std::iter::repeat_n("_".to_string(), Self::generic_path_pairs(f).len()));
                    for (ti, t, c, el) in &rooted_tf {
                        if let Some(ti) = ti {
                            if *ti < ts.len() {
                                ts[*ti] = t.clone();
                            }
                        }
                        ts.push(c.clone());
                        ts.push(el.clone());
                    }
                    format!("::<{}>", ts.join(", "))
                } else if !erased && tps > 0 && type_args.len() == tps && type_args.iter().all(|t| !t.is_unknown() && !super::body::foreign_var(t, &self.f.generics) && (f.kind != FnKind::Platform || !self.s.holds_proj(t))) && (!impl_params || lent_callee) {
                    // [rs-iter-place] A type holding the positions beside them
                    // (a walk of them, `ListIter<'_, usize>`) is inferred.
                    let mut ts: Vec<String> = type_args.iter().enumerate().map(|(i, t)| if let Some(run) = runs.get(i).cloned().flatten() { spell(self, &run) } else if free_pos_tis.contains(&i) { "usize".to_string() } else if top_pos_tis.contains(&i) { self.type_arg(t) } else if !free_pos_tis.is_empty() && super::generic_proj::holds_mut_proj(t) { if lent_callee { spell(self, &super::lent::positions_spelled(t)) } else { "_".to_string() } } else { spell(self, t) }).collect();
                    // [rs-path] The path type parameters are inferred.
                    ts.extend(std::iter::repeat_n("_".to_string(), Self::generic_path_pairs(f).len()));
                    // [rs-root-bundle] The bundle's type, last.
                    if bundle_vars.is_some() {
                        ts.push(call_bundle_ty.clone());
                    }
                    // A borrowed argument (to a Salvo fn: a host's answers
                    // owned) names no lifetime of its own here (`&Fighter`,
                    // `ListIter<'_, Fighter>`), or none is said.
                    if ts.iter().all(|t| !t.replace("'_", "").contains('\'')) {
                        format!("::<{}>", ts.join(", "))
                    } else {
                        String::new()
                    }
                } else {
                    String::new()
                };
                self.f.call_tuple = saved_tuple;
                // [rs-place] A `Placed` callee always spells its marker.
                let ta = match self.s.placed_var(f) {
                    Some(var) => {
                        let mut ts = vec!["_".to_string(); tps];
                        ts.push(self.s.placed_marker(self.s.placed_binding(f, &var, type_args), false));
                        format!("::<{}>", ts.join(", "))
                    }
                    None => ta,
                };
                let code = if lets.is_empty() {
                    format!("{path}{ta}({})", a.join(", "))
                } else if walk.is_some() {
                    // [rs-iter-place] A statement of its own, so the call's
                    // temporaries (an adaptor over the positions) are gone
                    // before the positions are.
                    format!("{{ {} let __wv_ = {path}{ta}({}); __wv_ }}", lets.join(" "), a.join(", "))
                } else {
                    format!("{{ {} {path}{ta}({}) }}", lets.join(" "), a.join(", "))
                };
                let code = match f.throws.clone() {
                    Some(mt) => {
                        // [throw-row] The message this call throws, the callee's row at this
                        // call's type arguments: what is rebuilt into the landing row.
                        let subst: std::collections::HashMap<String, Ty> = f.type_params.iter().map(|t| t.name.clone()).zip(type_args.iter().cloned()).collect();
                        let mt = if type_args.len() == f.type_params.len() {
                            super::decls::subst_ty(&mt, &subst)
                        } else {
                            if salvo_core::types::mentions_var(&mt) {
                                self.error(messages::rs_ir_unsupported_node(&"a call to a generic function that throws, whose type arguments are not known"));
                            }
                            mt
                        };
                        let prop = self.pass_call(e, &mt);
                        format!("(match {code} {{ std::ops::ControlFlow::Continue(__v_) => __v_, std::ops::ControlFlow::Break(__m_) => {prop} }})")
                    }
                    None => code,
                };
                // [rs-canbe-proj] A list of borrows of positions (`Vec<&usize>`)
                // is a list of the positions themselves, copied flat.
                let code = if (rooted_tf.iter().any(|(ti, ..)| ti.is_some()) || free.pos.iter().any(|p| super::generic_proj::list_over(&f.ret, &p.var))) && is_pos_list(&e.ty) && matches!(f.ret.strip_quals(), Ty::Named { name, args, .. } if name == "List" && args.first().is_some_and(|a| a.is_proj() && matches!(a.strip_quals(), Ty::Var(_)))) {
                    format!("{code}.into_iter().copied().collect::<Vec<usize>>()")
                } else {
                    code
                };
                // The outermost call finishes last, so a `let` reads its own.
                self.f.free_ret_root = free_ret_root;
                if pos_ret {
                    self.f.free_pos_ret = ret_pos;
                }
                let ret = self.callee_ret(f);
                // [generic-union-span] Flatten a nested span result back to
                // the call's own (flat) type before anything else uses it.
                let code = match span_ret {
                    Some(nested) => self.convert_union(&code, &nested, &e.ty, false),
                    None => code,
                };
                let subst = call_subst_of(f, type_args, args);
                self.deref_scalar(code, &ret, &e.ty, &subst)
            }
        }
    }

    fn intrinsic_call(&mut self, e: &Expr, id: &salvo_core::ir::DeclId, af: &salvo_syntax::ast::FnDecl, type_args: &[Ty], args: &[Expr], indent: usize) -> String {
        let name = af.name.name.as_str();
        let recv = af.params.first().and_then(|p| salvo_backend::emit_util::type_base_name(&p.ty));
        let _ = type_args;
        if name == "copy" {
            // [rs-loop-temp] `copy` of a block-valued expression — an `?:`,
            // an `if` value — is applied to each arm's value inside it: the
            // value may borrow a temporary the block binds
            // (`copy(get(make().items, 0) ?: …)` binds `make().items` there),
            // which dies at the block's end, before a clone outside could
            // reach it (E0597, ROADMAP §2d item 9). Not for a union: an arm's
            // value is then wrapped into it, and a copy of the wrap alone
            // leaves rustc nothing to name the union's other arms by.
            if matches!(args[0].kind, ExprKind::Branch { .. } | ExprKind::Switch { .. }) && !matches!(args[0].ty.flat_union_form(), UnionForm::Arms(_)) {
                let wrap = |v: Expr| Expr { ty: e.ty.clone(), span: v.span, kind: ExprKind::Call { site: None, target: FnRef::Decl(id.clone()), type_args: type_args.to_vec(), root_bindings: Vec::new(), args: vec![v], moved: false } };
                if let Some(pushed) = copy_into_tails(&args[0], &wrap, &e.ty) {
                    return self.raw(&pushed, indent);
                }
            }
            let v = self.raw(&args[0], indent);
            if is_copy_ty(&args[0].ty) {
                return v;
            }
            // [rs-lent] A lent value's copy is its type's own.
            if let Some(lt) = self.lent_storage(&args[0]) {
                let n = bare(peel_wrappers(&args[0])).map(|r| r.0.clone()).unwrap_or_default();
                return self.own_lent(&v, &lt, &n, true);
            }
            // [col-slice] [rs-array] An array may be borrowed as a slice
            // (`&[T]`), whose owned copy is an array of its elements' copies.
            if matches!(salvo_core::ir::build::refs::storage(&args[0].ty), Ty::Array(_)) {
                return format!("crate::lent::SalvoArray(({v}).to_vec())");
            }
            // [proj-opt-slot] A union of borrows copies into an owned one,
            // arm by arm.
            let st = self.storage_ty(&args[0]);
            if super::is_borrowed_union(&st) {
                let arms: Vec<Ty> = st.value_arms().into_iter().cloned().collect();
                if arms.len() < 2 {
                    let mutable = arms.first().is_some_and(super::is_mut_borrow);
                    // [rs-lent] A lent arm's copy is its type's own.
                    if let Some(a) = arms.first().filter(|a| super::is_lent(a)) {
                        let own = self.own_lent("__x_", a, "", true);
                        return format!("({v}).map(|__x_| {own})");
                    }
                    if !mutable && arms.first().is_some_and(super::is_str) {
                        return format!("({v}).map(|__s_| __s_.to_string())");
                    }
                    return if mutable { format!("({v}).as_deref().cloned()") } else { format!("({v}).cloned()") };
                }
                let opt = st.has_none_arm();
                // [proj-mixed] Arms alike but for a borrow are one arm of the
                // copy (`copy(Str in xs | Str)` is a `Str`): each lands in
                // the result's arm it is alike to.
                let res: Vec<Ty> = e.ty.strip_quals().value_arms().into_iter().cloned().collect();
                let collapsed = res.len() < arms.len();
                let mut out = Vec::new();
                for (i, a) in arms.iter().enumerate() {
                    let p = format!("{}(__v_)", self.positional_arm(&st, arms.len(), i));
                    let lent_val;
                    let val = if super::is_lent(a) {
                        lent_val = self.own_lent("*__v_", a, "", true);
                        lent_val.as_str()
                    } else if super::is_str(a) { "__v_.to_string()" } else if is_proj(a) { "(**__v_).clone()" } else { "(*__v_).clone()" };
                    let r = if !collapsed {
                        self.arm_built_from(&e.ty, arms.len(), i, val, false)
                    } else if res.len() < 2 {
                        val.to_string()
                    } else {
                        match res.iter().position(|r| alike(r, a)) {
                            Some(j) => self.arm_built_from(&e.ty, res.len(), j, val, false),
                            None => {
                                self.error(messages::rs_ir_unsupported_node(&"a copy into a union whose arms do not match the copied value's"));
                                val.to_string()
                            }
                        }
                    };
                    out.push(if opt { format!("Some({p}) => Some({r})") } else { format!("{p} => {r}") });
                }
                if opt {
                    out.push("None => None".to_string());
                }
                return format!("match &({v}) {{ {} }}", out.join(", "));
            }
            // [rs-str-borrow] A borrowed string is a `&str`, whose `clone`
            // is the reference: its owned copy is a `String`.
            if super::is_str(&args[0].ty) {
                return format!("({v}).to_string()");
            }
            return format!("({v}).clone()");
        }
        // [col-slice] Two slices are disjoint when their runs share no
        // element: compared by address range, both borrowed.
        if name == "disjoint" && recv == Some("[]") && args.len() == 2 {
            self.s.needs_index = true;
            let a = self.borrow_shared(&args[0], indent);
            let b = self.borrow_shared(&args[1], indent);
            return format!("crate::index::salvo_disjoint({a}, {b})");
        }
        // [proj-disjoint] Two elements are disjoint when they are two
        // objects: different addresses, both borrowed.
        if name == "disjoint" && args.len() == 2 {
            let a = self.borrow(&args[0], indent);
            let b = self.borrow(&args[1], indent);
            return format!("!std::ptr::eq({a}, {b})");
        }
        if let Some(code) = self.actor_intrinsic(e, name, recv, type_args, args, indent) {
            return code;
        }
        if matches!(name, "Double.to_str" | "Float.to_str") {
            self.s.needs_str = true;
        }
        let params: Vec<Param> = self.s.fn_decl(id).map(|f| f.params.clone()).unwrap_or_default();
        let variadic = af.params.iter().any(|p| p.variadic);
        let mut a: Vec<String> = Vec::new();
        let mut spread = Spread::None;
        for (i, x) in args.iter().enumerate() {
            let p = params.get(i);
            if variadic && p.is_some_and(|p| p.variadic) {
                match &x.kind {
                    ExprKind::Array(es) if !es.iter().any(|y| matches!(y.kind, ExprKind::Spread { .. })) => {
                        for el in es {
                            a.push(self.value(el, indent));
                        }
                    }
                    ExprKind::Array(es) if es.len() == 1 => {
                        if let ExprKind::Spread { value } = &es[0].kind {
                            // [fn-variadic] A consumed spread is the callee's.
                            if consumed_read(value) {
                                a.push(self.value(value, indent));
                                spread = Spread::Owned;
                            } else {
                                a.push(self.raw(value, indent));
                                spread = Spread::Borrowed;
                            }
                        }
                    }
                    _ => {
                        a.push(self.value(x, indent));
                        spread = Spread::Owned;
                    }
                }
                continue;
            }
            // [effect-var] A lambda at a slot over effects takes the pack
            // first: rendered at the declared slot, under the call's
            // bindings, so its parameters line up with what the template
            // passes it.
            if let Some(p) = p.filter(|p| {
                matches!(x.kind, ExprKind::Lambda { .. }) && matches!(p.ty.strip_quals(), Ty::Fn { effects, .. } if !salvo_core::threaded_effects(effects).is_empty())
            }) {
                let subst = self.s.fn_decl(id).map(|f| call_subst_of(&f, type_args, args)).unwrap_or_default();
                let saved = std::mem::replace(&mut self.f.call_subst, subst);
                let code = self.fn_arg(x, &p.ty, FnPos::Local, indent);
                self.f.call_subst = saved;
                a.push(code);
                continue;
            }
            let code = match p.map(|p| p.mode) {
                Some(PassMode::Moved) | None => self.value(x, indent),
                _ => self.raw(x, indent),
            };
            a.push(code);
        }
        if crate::intrinsics::takes_location(name, recv) {
            self.s.needs_index = true;
            a.push(format!("{:?}", self.location(e.span)));
        }
        match crate::intrinsics::fn_call(name, recv, &a, spread, false) {
            Some(code) => match self.s.fn_decl(id) {
                Some(f) => {
                    let ret = self.callee_ret(&f);
                    let subst = call_subst_of(&f, type_args, args);
                    self.deref_scalar(code, &ret, &e.ty, &subst)
                }
                None => code,
            },
            None => {
                self.error(messages::platform_intrinsic_fn_no_rust_lowering(&name));
                let _ = e;
                "()".to_string()
            }
        }
    }
}

/// [fn-variadic] A read that moves its value, under any dropped `Mut` (a
/// `Mut Array` spread into a tail of `Array<T>`).
fn consumed_read(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Read { consume, .. } => *consume,
        ExprKind::DropMut { value } => consumed_read(value),
        _ => false,
    }
}

fn sym(op: Op) -> &'static str {
    match op {
        Op::Lt => "<",
        Op::Gt => ">",
        Op::LtEq => "<=",
        Op::GtEq => ">=",
        Op::Eq => "==",
        Op::NotEq => "!=",
        _ => unreachable!("not a comparison"),
    }
}

fn lit_code(l: &Lit) -> String {
    match l {
        Lit::Str(s) => format!("\"{}\"", escape_string(s)),
        Lit::Int(i) => format!("{i}i32"),
        Lit::Long(i) => format!("{i}i64"),
        Lit::Bool(b) => b.to_string(),
    }
}

/// [rs-proj-flat] A call's instantiation: the callee's type parameters to
/// the call's type arguments, or, for a call the IR states none for (a
/// `for` loop's `next`, a forwarding closure's call), to what the
/// arguments' types bind them to, as rustc infers them: `Mut ListIter<T>`
/// at a `Mut ListIter<Str in _>` binds `T` to `Str in _`, and `T in _` at
/// a `Str in _` binds it to `Str` (the parameter's own qualifiers are not
/// the variable's).
pub(crate) fn call_subst_of(f: &salvo_core::ir::FnDecl, type_args: &[Ty], args: &[Expr]) -> HashMap<String, Ty> {
    if !type_args.is_empty() {
        if type_args.len() != f.type_params.len() {
            return HashMap::new();
        }
        return f.type_params.iter().map(|t| t.name.clone()).zip(type_args.iter().cloned()).collect();
    }
    let tps: HashSet<String> = f.type_params.iter().map(|t| t.name.clone()).collect();
    let mut map = HashMap::new();
    if !tps.is_empty() && args.len() == f.params.len() {
        for (p, a) in f.params.iter().zip(args) {
            bind_type_vars(&p.ty, &a.ty, &tps, &mut map);
        }
    }
    map
}

/// The variables of `tps` in `pat` bound to the parts of `conc` they stand
/// for, qualifiers included except the ones `pat` itself writes there.
fn bind_type_vars(pat: &Ty, conc: &Ty, tps: &HashSet<String>, map: &mut HashMap<String, Ty>) {
    if conc.is_unknown() {
        return;
    }
    let var = match pat.strip_quals() {
        Ty::Var(v) | Ty::RootedVar { name: v, .. } => Some(v),
        Ty::Named { name, args, .. } if args.is_empty() && tps.contains(name) => Some(name),
        Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) => None,
        _ => None,
    };
    if let Some(v) = var.filter(|v| tps.contains(*v)) {
        let own: HashSet<String> = pat.quals().iter().map(|q| q.name.clone()).collect();
        map.entry(v.clone()).or_insert_with(|| conc.clone().remove_quals(&own));
        return;
    }
    match (&*pat.strip_quals().flat_view(), &*conc.strip_quals().flat_view()) {
        // [rs-union-enum] An instance meets an instance of its declaration
        // by its arguments; `T?` meets an optional instance with `T` the
        // instance itself.
        (Ty::Inst { key: pk, args: pa, .. }, Ty::Inst { key: ck, args: ca, .. }) if pk == ck && pk != salvo_core::types::ANON_SET_KEY && pa.len() == ca.len() => {
            for (p, c) in pa.iter().zip(ca) {
                bind_type_vars(p, c, tps, map);
            }
        }
        (p, Ty::Inst { key, args, view }) if key != salvo_core::types::ANON_SET_KEY && p.set_arms().is_some_and(|ps| ps.len() == 2 && ps.iter().any(Ty::is_none_ty)) && view.has_none_arm() => {
            let ps = p.set_arms().unwrap_or_default();
            let whole = Ty::inst(key.clone(), args.clone(), salvo_core::types::InstView::arms(view.union_arms().unwrap_or_default().iter().filter(|a| !a.is_none_ty()).cloned().collect()));
            if let Some(p) = ps.iter().find(|p| !p.is_none_ty()) {
                bind_type_vars(p, &whole, tps, map);
            }
        }
        (Ty::Named { name: pn, args: pa, .. }, Ty::Named { name: cn, args: ca, .. }) if pn == cn && pa.len() == ca.len() => {
            for (p, c) in pa.iter().zip(ca) {
                bind_type_vars(p, c, tps, map);
            }
        }
        (Ty::Tuple(ps), Ty::Tuple(cs)) if ps.len() == cs.len() => {
            for (p, c) in ps.iter().zip(cs) {
                bind_type_vars(p, c, tps, map);
            }
        }
        // [union-generic] A union pattern's one bare variable arm takes
        // the arms its other arms leave (`T?` at `A | B | None` is `T = A |
        // B`), as the checker bound it; each other arm meets the argument
        // arm of its own name.
        (p, c) if p.set_arms().is_some() && c.set_arms().is_some() => {
            let (ps, cs) = (p.set_arms().unwrap_or_default(), c.set_arms().unwrap_or_default());
            let is_var = |p: &Ty| match p {
                Ty::Var(v) => tps.contains(v),
                Ty::Named { name, args, .. } => args.is_empty() && tps.contains(name),
                _ => false,
            };
            let [v] = ps.iter().filter(|p| is_var(p)).collect::<Vec<_>>()[..] else { return };
            let (Ty::Var(v) | Ty::Named { name: v, .. }) = v else { return };
            // An arm is met by its tags and its type's name; any other arm
            // (a tuple, a fn, a qualified variable) is not matched here.
            let key = |t: &Ty| match t.strip_quals() {
                Ty::Named { name, args, .. } if args.is_empty() && tps.contains(name) => None,
                Ty::Named { name, .. } => {
                    let mut tags: Vec<&str> = t.quals().iter().map(|q| q.name.as_str()).filter(|q| *q != "Mut" && !salvo_core::types::is_proj_name(q)).collect();
                    tags.sort();
                    Some((tags.join(" "), name.clone()))
                }
                _ => None,
            };
            let others: Vec<&Ty> = ps.iter().filter(|p| !is_var(p)).collect();
            if others.iter().any(|p| key(p).is_none()) {
                return;
            }
            let mut rest: Vec<Ty> = Vec::new();
            for c in cs {
                match others.iter().find(|p| key(c).is_some() && key(p) == key(c)) {
                    Some(p) => bind_type_vars(p, c, tps, map),
                    None => rest.push(c.clone()),
                }
            }
            // An arm the checker may have matched by subtyping (`Str` taking
            // a `NonEmpty Str`) is not guessed at: the call keeps no binding.
            let named = |t: &Ty| match t.strip_quals() {
                Ty::Named { name, .. } => Some(name.clone()),
                _ => None,
            };
            if rest.iter().any(|c| named(c).is_some() && others.iter().any(|p| named(p) == named(c))) {
                return;
            }
            if !rest.is_empty() {
                map.entry(v.clone()).or_insert_with(|| Ty::union_of(rest));
            }
        }
        (Ty::Array(p), Ty::Array(c)) => bind_type_vars(p, c, tps, map),
        _ => {}
    }
}

/// [rs-iter-place] The type with every writable `ref` read-only.
fn demote_refs(t: &Ty) -> Ty {
    match t {
        inst @ Ty::Inst { .. } => inst.rebuild_set(demote_refs).unwrap_or_else(|| inst.clone()),
        opt if opt.is_bare_option() => salvo_core::ir::unions::map_optional(opt, demote_refs).unwrap_or_else(|| opt.clone()),
        Ty::Qualified { quals, base } => Ty::Qualified {
            quals: quals
                .iter()
                .filter(|q| q.name != "Mut" || !t.is_ref())
                .map(|q| if q.name == "ref" { salvo_core::types::Qual { name: "proj".to_string(), ..q.clone() } } else { q.clone() })
                .collect(),
            base: Box::new(demote_refs(base)),
        },
        other @ (Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. }) => other.clone(),
        other => other.clone(),
    }
}

/// [rs-iter-place] Whether a type is a writable `ref`, or a union with one.
fn ref_mut_arm(t: &Ty) -> bool {
    match &*t.flat_view() {
        Ty::Inst { view, .. } => view.parts().iter().any(|a| ref_mut_arm(a)),
        Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => t.is_ref() && t.quals().iter().any(|q| q.name == "Mut"),
        _ => t.is_ref() && t.quals().iter().any(|q| q.name == "Mut"),
    }
}

/// [rs-canbe-proj] Whether a type holds a position anywhere.
fn holds_position(t: &Ty) -> bool {
    match &*t.flat_view() {
        Ty::Qualified { quals, base } => quals.iter().any(|q| q.name == "ref") || holds_position(base),
        Ty::Inst { view, .. } => view.parts().iter().any(|a| holds_position(a)),
        Ty::Named { args, .. } | Ty::Tuple(args) => args.iter().any(holds_position),
        Ty::Array(e) => holds_position(e),
        Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => false,
        _ => false,
    }
}

/// [rs-pos-list] Whether a type is a list of positions: a `List` whose
/// element is a writable projection held as a position (`List<Mut
/// X in xs>`), rendered `Vec<usize>`.
pub(crate) fn is_pos_list(t: &Ty) -> bool {
    // A position over a type parameter (a generic body's `List<T in list>`) is a borrow of whatever the list holds: the fn has one shape
    // [rs-canbe-proj].
    matches!(t.strip_quals(), Ty::Named { name, args, .. } if name == "List" && args.first().is_some_and(|a| a.is_ref() && !matches!(a.strip_quals(), Ty::Var(_))))
}

impl<'a, 'p> ModuleEmitter<'a, 'p> {
    /// [rs-pos-list] `let hurt = filter(squad, keep)`: the call answers the
    /// positions; the binding remembers the root they are in, the handle of
    /// the callee's root argument.
    fn pos_list_let(&mut self, local: &Local, ty: &Ty, value: &Expr, indent: usize) -> String {
        let pad = Self::pad(indent);
        let n = rs_local(&local.0);
        let root = self.call_pos_root(value, indent);
        self.f.free_ret_root = None;
        let code = self.value(value, indent);
        // Only a Salvo fn's call sets it as it finishes; anything else (an
        // intrinsic, a locator) could leave a call's among its arguments.
        let salvo_call = matches!(&peel_wrappers(value).kind, ExprKind::Call { target: FnRef::Decl(id), .. } if self.s.ast_fn(id).is_some_and(|af| !af.intrinsic) && self.s.fn_decl(id).is_some_and(|f| !self.s.is_locator(f)));
        let free_root = self.f.free_ret_root.take().filter(|_| salvo_call);
        let Some(root) = root.or(free_root) else {
            self.error(messages::rs_pos_list_unsupported("built here"));
            return String::new();
        };
        let t = self.ty(ty);
        self.f.kinds.insert(local.0.clone(), Kind::Owned);
        self.f.pos_lists.insert(local.0.clone(), root);
        format!("{pad}let mut {n}: {t} = {code};\n")
    }

    /// [rs-pos-list] The root of the positions a call answers: the root
    /// written on its result's nested position, through that parameter's
    /// argument (a list of positions, a call answering one, or a place).
    pub(crate) fn call_pos_root(&mut self, value: &Expr, indent: usize) -> Option<super::paths::Handle> {
        let mut value = value;
        while let ExprKind::DropMut { value: v } | ExprKind::BorrowAs { value: v, .. } | ExprKind::Rewrap { value: v, .. } | ExprKind::UnwrapArm { value: v, .. } | ExprKind::WrapArm { value: v, .. } = &value.kind {
            value = v;
        }
        let ExprKind::Call { target: FnRef::Decl(id), args, .. } = &value.kind else { return None };
        let name = self.s.ast_fn(id).and_then(pos_list_root_param);
        let k = name.and_then(|n| self.s.fn_decl(id)?.params.iter().position(|p| p.local.0 == n));
        let mut pre = Vec::new();
        let mut a = k.and_then(|k| args.get(k));
        while let Some(ExprKind::DropMut { value } | ExprKind::BorrowAs { value, .. } | ExprKind::Rewrap { value, .. }) = a.map(|a| &a.kind) {
            a = Some(value);
        }
        // [rs-host-abi] A host fn answering a list of its `T` over a list
        // of positions answers positions in that list's root; so does a
        // rooted fn answering a list of its `T` [rs-canbe-proj].
        // The argument is one given to a list of the type variable the
        // result is a list of, and every such argument must agree on the root.
        let answers_positions = self.s.ast_fn(id).is_some_and(|af| af.platform) || self.s.fn_decl(id).is_some_and(|f| !self.rooted_vars(f).is_empty());
        if a.is_none() && answers_positions {
            let f = self.s.fn_decl(id)?;
            let v = match f.ret.strip_quals() {
                Ty::Named { name, args: ra, .. } if name == "List" && ra.len() == 1 => f.type_params.iter().find(|t| super::rooted::is_bare_var(&ra[0], &t.name)).map(|t| t.name.clone()),
                Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => None,
                _ => None,
            }?;
            let ps = f.params.clone();
            let mut found: Option<(&Expr, super::paths::Handle)> = None;
            for (i, x) in args.iter().enumerate() {
                let over_v = ps.get(i).and_then(|p| super::rooted::list_elem(&p.ty)).is_some_and(|e| super::rooted::is_bare_var(e, &v));
                if !over_v || !is_pos_list(&x.ty) {
                    continue;
                }
                let h = match self.pos_list_arg(x) {
                    Some(l) => self.f.pos_lists.get(&l).cloned(),
                    None if matches!(peel_wrappers(x).kind, ExprKind::Call { .. }) => self.call_pos_root(x, indent),
                    None => None,
                }?;
                match &found {
                    Some((_, g)) if g.root != h.root || !g.steps.is_empty() || !h.steps.is_empty() => return None,
                    Some(_) => {}
                    None => found = Some((x, h)),
                }
            }
            return found.map(|(_, h)| h);
        }
        // [rs-generic-proj] A Salvo fn answering a list of its bare `T`
        // (`-> Mut List<T>`), `T` bound to a position in one local: in that
        // local, as the binding names it.
        if a.is_none() {
            let f = self.s.fn_decl(id)?;
            let ExprKind::Call { type_args, .. } = &value.kind else { return None };
            let ti = match f.ret.strip_quals() {
                Ty::Named { name, args: ra, .. } if name == "List" && ra.len() == 1 && !ra[0].is_proj() => f.type_params.iter().position(|t| super::rooted::is_bare_var(&ra[0], &t.name)),
                _ => None,
            }?;
            let b = type_args.get(ti)?;
            let link = b.quals().iter().find(|q| salvo_core::types::is_proj_name(&q.name)).and_then(|q| q.links.first().cloned());
            // Only an owned list the caller holds: a list of positions or a
            // handle named there is no root (left to the call's plan).
            return match link {
                Some(Ty::Link(rs)) => match rs.as_slice() {
                    [Ty::ValueRef { path, .. }] if !path.contains('.') && !self.f.pos_lists.contains_key(path) && self.handle_of(path).is_none() && !self.f.pos_iters.contains_key(path) => {
                        let h = super::paths::Handle { root: rs_local(path), steps: Vec::new() };
                        Some(self.norm_handle(h))
                    }
                    _ => None,
                },
                _ => None,
            };
        }
        let a = a?;
        // [rs-canbe-proj] Over a list of positions, the answer's positions
        // are in that list's root.
        if let Some(l) = self.pos_list_arg(a) {
            return self.f.pos_lists.get(&l).cloned();
        }
        if is_pos_list(&a.ty) && matches!(peel_wrappers(a).kind, ExprKind::Call { .. }) {
            return self.call_pos_root(a, indent);
        }
        self.anchor_handle(a, indent, &mut pre).filter(|_| pre.is_empty())
    }

    /// [rs-pos-list] A call argument answering a list of positions, named for
    /// the call's bookkeeping: the root of its positions is registered under
    /// a fresh name (never rendered; the argument renders as the call).
    fn temp_pos_list(&mut self, a: &Expr, indent: usize) -> Option<String> {
        if !is_pos_list(&a.ty) || !matches!(peel_wrappers(a).kind, ExprKind::Call { .. }) {
            return None;
        }
        let root = self.call_pos_root(a, indent)?;
        let n = self.fresh("tpl");
        self.f.pos_lists.insert(n.clone(), root);
        Some(n)
    }
}

/// [rs-pos-list] The parameter a fn's list of positions is rooted in: the
/// root written on the nested position of its result.
fn pos_list_root_param(f: &salvo_syntax::ast::FnDecl) -> Option<String> {
    use salvo_syntax::ast::Type;
    let rt = f.return_type.as_ref()?;
    let (_, base) = match rt {
        Type::Named { qualifiers, base } => (qualifiers, base),
        _ => return None,
    };
    let arg = base.args.first()?;
    let quals = match arg {
        Type::Named { qualifiers, .. } | Type::QualifiedGroup { qualifiers, .. } => qualifiers,
        _ => return None,
    };
    let root = quals.iter().find(|q| salvo_syntax::positions::is_projection(&q.name.name))?.from.first()?;
    Some(root.name.clone())
}

/// [col-slice] Whether a qualifier's `qualifies` is a bound test by its
/// declaration: `(index, c, ?measure)` whose body is `return index >= 0 &&
/// index < measure(c)`, the shape `Idx` declares.
fn is_bound_test(f: &salvo_syntax::ast::FnDecl) -> bool {
    use salvo_syntax::ast::{BinaryOp, Expr as A, Stmt as S};
    let [i, c, m] = f.params.as_slice() else { return false };
    if i.implicit || c.implicit || !m.implicit {
        return false;
    }
    let Some([S::Expr(A::Return { value: Some(v), .. })]) = f.body.as_ref().map(|b| b.stmts.as_slice()) else { return false };
    let named = |e: &A, p: &salvo_syntax::ast::Param| matches!(e, A::Ident(x) if x.name == p.name.name);
    let A::Binary { op: BinaryOp::And, lhs, rhs, .. } = v.as_ref() else { return false };
    let lower = matches!(lhs.as_ref(), A::Binary { op: BinaryOp::GtEq, lhs, rhs, .. } if named(lhs, i) && matches!(rhs.as_ref(), A::Int { value: 0, long: false, .. }));
    let upper = matches!(rhs.as_ref(), A::Binary { op: BinaryOp::Lt, lhs, rhs, .. } if named(lhs, i)
        && matches!(rhs.as_ref(), A::Call { callee, args, named: n, type_args, .. } if named(callee, m) && n.is_empty() && type_args.is_empty() && matches!(args.as_slice(), [a] if named(a, c))));
    lower && upper
}

/// [rs-row-grow] Whether `t` is a named union one of whose arguments is a set
/// holding a type variable (a row that may grow: `E | Timeout`).
fn mentions_free(t: &Ty) -> bool {
    match t {
        Ty::Inst { key, args, .. } if key != salvo_core::types::ANON_SET_KEY => args.iter().any(|a| match &*a.flat_view() {
            // A free enum generic over the row (`Free_E_Timeout<E>`), or an anonymous set of arms
            // one of which is a type variable (`E | Timeout`, `E?`).
            Ty::Inst { view, .. } => view.union_arms().is_some_and(|xs| xs.iter().any(|x| matches!(x, Ty::Var(_)))),
            _ => false,
        }),
        _ => false,
    }
}

/// [rs-row-grow] Whether a row that may grow sits below the top of `t` (in a list, a
/// tuple, a field type or an argument): the call's rebuild covers the result itself only.
fn grows_below(t: &Ty) -> bool {
    match &*t.flat_view() {
        Ty::Inst { args, view, .. } => args.iter().any(|a| mentions_free(a) || grows_below(a)) || view.parts().iter().any(grows_below),
        Ty::Named { args, .. } | Ty::Tuple(args) => args.iter().any(|a| mentions_free(a) || grows_below(a)),
        Ty::Qualified { base, .. } => mentions_free(base) || grows_below(base),
        Ty::Array(e) => mentions_free(e) || grows_below(e),
        _ => false,
    }
}

/// Whether `t` still names a type variable.
fn has_var(t: &Ty) -> bool {
    match &*t.flat_view() {
        Ty::Var(_) => true,
        Ty::Inst { args, view, .. } => args.iter().any(has_var) || view.parts().iter().any(has_var),
        Ty::Named { args, .. } | Ty::Tuple(args) => args.iter().any(has_var),
        Ty::Qualified { base, .. } => has_var(base),
        Ty::Array(e) => has_var(e),
        _ => false,
    }
}

/// [rs-proj-mixed] Whether `t` is a read-only projection owned on some path
/// (`Str in (xs | None)`), rendered `Cow`.
pub(crate) fn mixed_proj(t: &Ty) -> bool {
    t.may_own() && t.joins_owned() && !is_copy_ty(t.strip_quals()) && !held_mixed(t)
}

/// [rs-proj-held] Whether `t` is a writable projection into its container or
/// a value (`Mut P in (squad | None)`, `Mut P in (squad | o)`: a position
/// joins no other place), held as a `crate::seq::Held`: a position in its
/// container, a named value, or a value of its own.
pub(crate) fn held_mixed(t: &Ty) -> bool {
    matches!(t, Ty::Qualified { quals, .. } if quals.iter().any(|q| q.name == "ref" && q.links.iter().any(|l| salvo_core::types::link_owns(l) || salvo_core::types::link_roots(l).len() > 1))) && is_mut(t)
}

/// [rs-proj-mixed] `e`, a join typed `from`, typed `to` instead, with each
/// tail of that type (a branch's or a switch's, nested ones included) so.
fn retype_join(e: &Expr, from: &Ty, to: &Ty) -> Expr {
    let mut out = e.clone();
    fn walk(e: &mut Expr, from: &Ty, to: &Ty) {
        if e.ty != *from {
            return;
        }
        e.ty = to.clone();
        let blocks: Vec<&mut Block> = match &mut e.kind {
            ExprKind::Branch { arms, otherwise, .. } => arms.iter_mut().map(|(_, b)| b).chain(otherwise.iter_mut()).collect(),
            ExprKind::Switch { arms, .. } => arms.iter_mut().map(|a| &mut a.body).collect(),
            _ => Vec::new(),
        };
        for b in blocks {
            if let Some(v) = b.value.as_deref_mut() {
                walk(v, from, to);
            }
        }
    }
    walk(&mut out, from, to);
    out
}

impl ModuleEmitter<'_, '_> {
    /// [rs-proj-mixed] Whether `t`'s top projection names a whole local of
    /// the fn's own (not a parameter) among its roots.
    fn names_own_local(&self, t: &Ty) -> bool {
        t.claims().iter().filter(|q| salvo_core::types::is_proj_name(&q.name)).flat_map(|q| q.links.iter()).flat_map(|l| salvo_core::types::link_roots(l).to_vec()).any(|r| {
            matches!(&r, Ty::ValueRef { path, .. } if !path.contains('.') && !self.f.param_names.contains(path) && self.f.tys.get(path).is_some_and(|lt| !is_proj(lt)))
        })
    }
}

/// [rs-proj-held] The root `slot` names for the named value at `place` (its
/// spelling, `o` or `t.p`), when one of its roots is that value.
fn held_name_root(slot: &Ty, place: &Place) -> Option<String> {
    let mut path = place.root.0.clone();
    for st in &place.steps {
        match st {
            Step::Field(f) => {
                path.push('.');
                path.push_str(f);
            }
            _ => return None,
        }
    }
    let q = slot.claims().iter().find(|q| q.name == "ref").cloned()?;
    let named = |p: &str| p == path || (p == place.root.0 && !place.steps.is_empty());
    q.links.iter().flat_map(|l| salvo_core::types::link_roots(l).to_vec()).any(|r| matches!(&r, Ty::ValueRef { path: p, .. } if named(p))).then_some(path)
}

/// [rs-proj-held] Whether `t` holds a writable projection owned on some path
/// below its top (a tag's payload, a union's arm, a type argument, a tuple's
/// element): a shape no `Held` local spells.
pub(crate) fn holds_held_mixed(t: &Ty) -> bool {
    fn inner(t: &Ty) -> bool {
        if held_mixed(t) {
            return true;
        }
        match &*t.flat_view() {
            Ty::Qualified { base, .. } => inner(base),
            Ty::Tagged { payload, .. } => inner(payload),
            Ty::Named { args, .. } | Ty::Tuple(args) => args.iter().any(inner),
            Ty::Array(e) => inner(e),
            Ty::Subset { .. } | Ty::Free { .. } => t.view_ty().value_arms().iter().any(|a| inner(a)),
            _ => false,
        }
    }
    !held_mixed(t) && inner(t)
}

/// [rs-proj-mixed] The expression holding a `Cow` that `e` reads as a view:
/// `e` itself, or the value a `BorrowAs` or a `DropMut` lends.
fn mixed_source(e: &Expr) -> Option<&Expr> {
    match &e.kind {
        ExprKind::BorrowAs { value, .. } | ExprKind::DropMut { value } => mixed_source(value),
        _ if mixed_proj(&e.ty) => Some(e),
        _ => None,
    }
}

#[cfg(test)]
mod anon_set_tests {
    use super::{bind_type_vars, mentions_free};
    use salvo_core::types::{InstView, Ty};
    use std::collections::{HashMap, HashSet};

    /// [union-generic] Two anonymous sets meet by arm name, not position: `T | Str` against
    /// `Str | Int` binds `T` to `Int`.
    #[test]
    fn a_union_pattern_binds_its_variable_arm_by_name_not_position() {
        let tps: HashSet<String> = ["T".to_string()].into();
        let pat = Ty::anon_union(vec![Ty::Var("T".into()), Ty::named("Str")]);
        let conc = Ty::anon_union(vec![Ty::named("Str"), Ty::named("Int")]);
        let mut map = HashMap::new();
        bind_type_vars(&pat, &conc, &tps, &mut map);
        assert_eq!(map.get("T"), Some(&Ty::named("Int")), "{map:?}");
    }

    /// [rs-row-grow] An argument that is an anonymous set with a type variable arm is a row
    /// that may grow; an anonymous set itself is no named union.
    #[test]
    fn a_set_argument_with_a_variable_arm_may_grow() {
        let row = Ty::anon_union(vec![Ty::Var("E".into()), Ty::named("Timeout")]);
        let named = Ty::inst("Outcome", vec![Ty::named("Int"), row.clone()], InstView::arms(vec![Ty::named("Int"), row.clone()]));
        assert!(mentions_free(&named));
        assert!(!mentions_free(&Ty::anon_union(vec![Ty::named("Int"), row])));
    }
}
