//! The IR node set [ir-nodes]: a minimal, decided form of a Salvo program
//! (IR record §3). Every reference is absolute, every expression carries its
//! type, every narrowing is a binding, and nothing is left for a backend to
//! infer. What a backend adds is representation and idiom (IR record §1).


pub use crate::param_mode::PassMode;
pub use crate::types::Ty;
pub use crate::check::RootBinding;
pub use crate::ModulePath;
pub use salvo_syntax::Span;

/// [decl-id] The identity of a declaration: the checker's, so a reference
/// is the declaration the checker resolved.
pub use crate::decl_id::DeclId;

/// A local variable, unique within its fn body.
///
/// [name-reserved] Its name is one the program wrote, or one the compiler
/// made: a fixed name ending in `_` ([`Local::generated`]: `__handler_`) or a
/// numbered one, `base~n` (the builder's `fresh`: `__first~1`, a narrowing
/// `v~2`), which a backend spells `base__n_` (`salvo_backend::names`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Local(pub String);

impl Local {
    /// [name-reserved] A fixed local the compiler makes from `base`: `base_`.
    pub fn generated(base: impl AsRef<str>) -> Local {
        Local(salvo_syntax::generated_name(base.as_ref()))
    }
}

/// [error-trace-element] The kind of one element of a trace.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HopKind {
    /// A `throw` that starts a trace.
    Thrown,
    /// A call of a function or fn value that may throw.
    Called,
    /// The `try` that catches a failure.
    Caught,
    /// A `throw` that continues the trace of a `Result` [error-trace-continue].
    Rethrown,
    /// A `return` or a final expression that hands a failing `Result` to its caller [error-trace-returned].
    Returned,
}

impl HopKind {
    /// The word the element is printed with.
    pub fn word(self) -> &'static str {
        match self {
            HopKind::Thrown => "thrown",
            HopKind::Called => "called",
            HopKind::Caught => "caught",
            HopKind::Rethrown => "rethrown",
            HopKind::Returned => "returned",
        }
    }
}

/// [error-trace-element] A place a failure is recorded at: the constant a backend
/// emits as the element's text. `at` is `module:line:col` as a trap's place is
/// [assert-trap]; `function` is the full name of the function holding the place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hop {
    pub kind: HopKind,
    pub at: String,
    pub function: String,
}

impl Hop {
    /// The element as one string, its three parts joined by U+001F.
    pub fn text(&self) -> String {
        format!("{}\u{1f}{}\u{1f}{}", self.kind.word(), self.at, self.function)
    }
}

/// [error-trace-cause] Where a `Throw` reads the trace of a `Result` from. Never holds an
/// expression: an indexed or computed `cause` is first bound to a compiler `Let`.
#[derive(Clone)]
pub enum TraceSource {
    /// A local: the `Ty::Trace` a `Narrow` bound when the `Err` arm of the `Result` was selected
    /// (the trace is read there, before the arm moves the payload out), or the compiler-made
    /// local owning the `Result` a computed `cause` evaluated to.
    Local(Local),
    /// An index-free place of a `Result` (`r`, `a.r`), read where the throw is.
    Place(Place),
}

impl TraceSource {
    /// The place read: a local is the place of no steps.
    pub fn place(&self) -> Place {
        match self {
            TraceSource::Local(l) => Place { root: l.clone(), steps: Vec::new() },
            TraceSource::Place(p) => p.clone(),
        }
    }

    /// The root local read.
    pub fn root(&self) -> &Local {
        match self {
            TraceSource::Local(l) => l,
            TraceSource::Place(p) => &p.root,
        }
    }

    /// The source as the non-consuming read of its place a walker over reads visits (a trace
    /// is read, never moved) [error-trace-cause].
    pub fn read(&self, ty: Ty, span: Span) -> Expr {
        Expr { ty, span, kind: ExprKind::Read { place: self.place(), consume: false, moved: false } }
    }
}

impl ExprKind {
    /// [error-trace-cause] The trace sources a node reads: a `Throw`'s continued origin, then its
    /// `cause`; a `CarryTrace`'s; none for any other node.
    pub fn trace_sources(&self) -> Vec<&TraceSource> {
        match self {
            ExprKind::CarryTrace { source, .. } => vec![source],
            ExprKind::Throw { origin, cause, .. } => {
                let mut out = Vec::new();
                if let ThrowOrigin::Continue(s) = origin {
                    out.push(s);
                }
                out.extend(cause.iter());
                out
            }
            _ => Vec::new(),
        }
    }

    /// [`ExprKind::trace_sources`], to rewrite.
    pub fn trace_sources_mut(&mut self) -> Vec<&mut TraceSource> {
        match self {
            ExprKind::CarryTrace { source, .. } => vec![source],
            ExprKind::Throw { origin, cause, .. } => {
                let mut out = Vec::new();
                if let ThrowOrigin::Continue(s) = origin {
                    out.push(s);
                }
                out.extend(cause.iter_mut());
                out
            }
            _ => Vec::new(),
        }
    }
}

/// [error-trace-continue] Whose trace a `Throw` extends.
#[derive(Clone)]
pub enum ThrowOrigin {
    /// A new trace: its first element is this throw.
    Fresh,
    /// `r ?: throw(_)`: the trace of `r`, with this throw added.
    Continue(TraceSource),
}

/// A node id, unique within a fn body; what a `Narrow` names as its reason.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NodeId(pub u32);

pub struct Program {
    pub modules: Vec<Module>,
    /// The dump name of every declaration, program-wide.
    pub names: std::collections::HashMap<DeclId, String>,
    /// [dump-spelling] The dump name of every effect member, by its effect
    /// and position: `greet@Greeter`, with its parameters when the effect
    /// overloads the name.
    pub member_names: std::collections::HashMap<(DeclId, usize), String>,
    /// [fate-move-mode] The flow pass's decision the bodies were built from.
    pub decision: Decision,
    /// [ir-union-tables] The named-union instances and free-union member sets the program's types name.
    pub unions: super::unions::UnionTables,
    /// [union-wire] What each `decode<T>` call admits beyond `T`'s codec, by the call's file and node.
    pub wire_decodes: std::collections::HashMap<(String, u32, u32, u32), crate::abi::Allow>,
}

impl Program {
    /// [union-wire] What the `decode<T>` call `e`, written in the file `file`, admits.
    pub fn decode_allow(&self, file: &str, e: &Expr) -> Option<&crate::abi::Allow> {
        self.wire_decodes.get(&(file.to_string(), e.span.node, e.span.expn, e.span.copy))
    }
}

pub struct Module {
    pub path: ModulePath,
    /// The file this module came from (diagnostics, trap locations).
    pub file_name: String,
    pub decls: Vec<Decl>,
    /// [mod-namespace] The dotted paths of every `namespace` declared in this
    /// file (`AttributeValue`, `Outer`, `Outer.Inner`), carried from the AST.
    /// A backend that nests namespaces (Kotlin) reads this to build the
    /// nesting tree, since a flattened dotted name alone cannot say whether a
    /// prefix is a `namespace`.
    pub namespaces: Vec<String>,
}

#[derive(Clone)]
pub enum Decl {
    Struct(StructDecl),
    Union(UnionDecl),
    Interface(InterfaceDecl),
    Impl(ImplDecl),
    Fn(FnDecl),
    PlatformType(PlatformTypeDecl),
    /// [mod-use] a module-level `use`: an instance every fn of the module
    /// reads as a local, constructed once (when, is the backend's).
    Static(StaticDecl),
    /// [actor-msg] A generated enum with named variants: an actor
    /// interface's messages, a handler's private messages or continuations.
    /// The builder writes it (IR record §6); the backend picks the layout.
    Enum(EnumDecl),
}

/// What an [`EnumDecl`] stands for.
#[derive(Clone, Debug, PartialEq)]
pub enum EnumKind {
    /// `__Msg_E`: one variant per `send` member of the actor interface.
    Message { interface: DeclId },
    /// `__Priv_H`: `Init`, and one variant per `send fn` no face declares.
    Private { handler: DeclId },
    /// `__Cont_H`: one variant per member that parks on a reply, holding
    /// what the member had captured when it parked.
    Continuation { handler: DeclId },
}

#[derive(Clone)]
pub struct EnumDecl {
    pub id: DeclId,
    pub name: String,
    pub kind: EnumKind,
    pub variants: Vec<Variant>,
    /// [actor-protocol-hash] the canonical hash of a message enum with a wire form.
    pub protocol_hash: Option<String>,
    pub span: Span,
}

#[derive(Clone)]
pub struct Variant {
    /// The variant's name (`Bump` for member `bump`; `Init` for the init).
    pub name: String,
    /// The member this variant carries: the emitted name for a message, the
    /// source name for a private or continuation variant; `None` for `Init`.
    pub member: Option<String>,
    /// The payload: the member's parameter names and types.
    pub fields: Vec<(String, Ty)>,
    /// [union-wire] What decoding each field admits (empty: nothing is restricted).
    pub allow: Vec<Option<crate::abi::Allow>>,
}

#[derive(Clone)]
pub struct StaticDecl {
    pub id: DeclId,
    pub local: Local,
    pub ty: Ty,
    /// The construction, and the instances it binds (one per face).
    pub stmts: Vec<Stmt>,
    pub span: Span,
}

impl Decl {
    pub fn id(&self) -> &DeclId {
        match self {
            Decl::Struct(d) => &d.id,
            Decl::Union(d) => &d.id,
            Decl::Interface(d) => &d.id,
            Decl::Impl(d) => &d.id,
            Decl::Fn(d) => &d.id,
            Decl::PlatformType(d) => &d.id,
            Decl::Static(d) => &d.id,
            Decl::Enum(d) => &d.id,
        }
    }
    pub fn name(&self) -> &str {
        match self {
            Decl::Struct(d) => &d.name,
            Decl::Union(d) => &d.name,
            Decl::Interface(d) => &d.name,
            Decl::Impl(d) => &d.name,
            Decl::Fn(d) => &d.name,
            Decl::PlatformType(d) => &d.name,
            Decl::Static(d) => &d.local.0,
            Decl::Enum(d) => &d.name,
        }
    }
}

#[derive(Clone)]
pub struct TypeParam {
    pub name: String,
    /// [canbe-linear] the parameter may be instantiated at a linear type.
    pub canbe_linear: bool,
    /// [effect-var] An effect variable (`[E]`): it stands for the pack of
    /// the effects a call binds it to, and `eff[E]` is that pack.
    pub effect: bool,
}

#[derive(Clone)]
pub struct StructDecl {
    pub id: DeclId,
    pub name: String,
    pub exported: bool,
    pub type_params: Vec<TypeParam>,
    /// [proj-root-slot] The struct's declared roots, in order
    /// (`ListIter<T>(l)`'s `l`): what its fields' links name.
    pub roots: Vec<String>,
    pub fields: Vec<Field>,
    pub linear: bool,
    pub opaque: bool,
    /// [type-canbe-mut] values of this struct may be `Mut`.
    pub canbe_mut: bool,
    /// [net-wire-format] every field has a wire form.
    pub has_wire_form: bool,
    pub span: Span,
}

#[derive(Clone)]
pub struct Field {
    pub name: String,
    pub ty: Ty,
    /// [union-wire] What decoding this field admits beyond its type's codec.
    pub allow: Option<crate::abi::Allow>,
    /// [struct-field-canbe-mut] `Mut` when the struct value is `Mut`.
    pub canbe_mut: bool,
    pub default: Option<Expr>,
}

/// A named union type (`type Either = A | B`). Arms in identity order
/// [type-union-arm-identity]; a `None` arm is recorded as `has_none`.
#[derive(Clone)]
pub struct UnionDecl {
    pub id: DeclId,
    pub name: String,
    pub exported: bool,
    pub type_params: Vec<TypeParam>,
    /// The declaration's body as it erases: its arms, or the one type it is.
    pub ty: crate::types::InstView,
    /// [platform-factory] the factories a host builds this union with, when
    /// a platform signature reaches it.
    pub factories: Option<crate::abi::Factories>,
    pub span: Span,
}

/// An effect: the interface its handlers implement.
#[derive(Clone)]
pub struct InterfaceDecl {
    pub id: DeclId,
    pub name: String,
    pub exported: bool,
    pub type_params: Vec<TypeParam>,
    /// [actor-effect-kind] members are messages.
    pub actor: bool,
    /// [actor-protocol-hash] the hash of an actor effect's canonical form, when
    /// every message has a wire form; what two nodes compare before talking.
    pub protocol_hash: Option<String>,
    /// [effect-prereq] effects every member needs in scope.
    pub prereqs: Vec<Ty>,
    pub members: Vec<Member>,
    pub span: Span,
}

/// An effect member's signature. The effect's prerequisites
/// [effect-prereq] are not parameters: a handler of the effect depends on
/// them.
#[derive(Clone)]
pub struct Member {
    pub name: String,
    /// The emitted name when the effect overloads the name
    /// [effect-member-overload]; equal to `name` otherwise.
    pub emitted_name: String,
    pub type_params: Vec<TypeParam>,
    /// The declared parameters, then the implicit ones [implicit-param].
    pub params: Vec<Param>,
    /// How many trailing `params` are implicits.
    pub implicit_params: usize,
    pub ret: Ty,
    /// [actor-send-fn] a message: asynchronous, answers nothing.
    pub send: bool,
    /// [iter-hands-out] The index of the written parameter whose view's
    /// roots the member's result hands out places in, as for a fn
    /// (`check::hands_out_places`).
    pub hands_out_places: Option<usize>,
    /// [platform-check] what a platform handler's answer is checked for.
    pub result_check: Option<crate::abi::BoundaryCheck>,
    /// [platform-factory] the factories of the result and of the `Reply<T>`
    /// payloads a host builds, when a platform handler implements the effect.
    pub factories: Vec<crate::abi::Factories>,
    /// [union-wire] What decoding each declared parameter of a message admits.
    pub wire_allows: Vec<Option<crate::abi::Allow>>,
    pub span: Span,
}

/// A handler: an implementation of one or more interfaces.
#[derive(Clone)]
pub struct ImplDecl {
    pub id: DeclId,
    pub name: String,
    pub exported: bool,
    pub type_params: Vec<TypeParam>,
    /// [effect-handler-multi] the interfaces implemented, declaration order.
    pub faces: Vec<Ty>,
    pub ctor_params: Vec<Param>,
    /// [effect-handler-deps] the instances a constructor is given, in
    /// declaration order, as trailing constructor parameters.
    pub deps: Vec<Ty>,
    pub state: Vec<Field>,
    /// [actor-mailbox] the mailbox capacity, when declared.
    pub mailbox: Option<Expr>,
    /// [handler-init] run once after construction.
    pub init: Option<FnDecl>,
    pub members: Vec<FnDecl>,
    /// [effect-handle] a shared instance is entered one member at a time.
    pub stateful: bool,
    pub platform: bool,
    pub threadsafe: bool,
    pub intrinsic: bool,
    /// [actor-dispatch] For an actor handler: the generated function that
    /// delivers each message enum it serves to the handler's members.
    pub dispatch: Vec<Dispatch>,
    /// [actor-use-addr] The generated `__Stub_E`: the effect implemented by
    /// sending each member to an address. Not an actor itself.
    pub stub: bool,
    pub span: Span,
}

/// [actor-dispatch] `func(handler, msg)` delivers a `message` to the handler.
#[derive(Clone)]
pub struct Dispatch {
    /// The [`EnumDecl`] it dispatches.
    pub message: DeclId,
    /// The generated [`FnDecl`], in the handler's module.
    pub func: DeclId,
}

#[derive(Clone)]
pub struct PlatformTypeDecl {
    pub id: DeclId,
    pub name: String,
    pub exported: bool,
    pub type_params: Vec<TypeParam>,
    pub linear: bool,
    pub canbe_mut: bool,
    /// [platform-type] the host defines it (an `intrinsic type` is the
    /// backend's own).
    pub platform: bool,
    /// [platform-type] `threadsafe`: shared across threads at once.
    pub threadsafe: bool,
    /// [platform-slots] it keeps fn values by identity (so it is no key).
    pub slots: bool,
    /// [platform-iterable] a `for` loops over it, yielding `iter_elem`.
    pub iterable: bool,
    pub iter_elem: Option<Ty>,
    pub span: Span,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FnKind {
    Plain,
    /// [platform-intrinsic-fn] no body; the backend lowers it from its own table.
    Intrinsic,
    /// [platform-fn] no body; the host implements it.
    Platform,
    /// A member body of an `Impl`: `faces` says which interface members it
    /// implements.
    Member { faces: usize },
    /// A `qualifies` fn of a predicate qualifier [qual-predicate].
    Qualifies,
}

/// [tag-ir] Whether a `Narrow` from `from_ty` to `ty` reads a local typed as one tagged arm (the
/// IR spells the tag as a qualifier of its payload, `Good (Int | Str)`) as that payload: the same
/// value, whatever test named the arm, since the arm was the storage's (borrowed with it, when the
/// storage is a borrow). `Mut` and projections are no tags.
pub fn narrows_to_own_payload(from_ty: &crate::types::Ty, ty: &crate::types::Ty) -> bool {
    use crate::types::{is_proj_name, Ty};
    let is_tag = |q: &crate::types::Qual| q.name != "Mut" && !is_proj_name(&q.name) && !q.effect;
    let Ty::Qualified { quals, base } = from_ty else { return false };
    if !quals.first().is_some_and(is_tag) || ty.quals().iter().any(is_tag) {
        return false;
    }
    let rest: Vec<crate::types::Qual> = quals.iter().filter(|q| !is_tag(q)).cloned().collect();
    let untagged = if rest.is_empty() { (**base).clone() } else { Ty::Qualified { quals: rest, base: base.clone() } };
    // A borrowed storage's arm is borrowed already: its payload's projection is the arm's.
    let unborrowed = |t: &Ty| t.clone().remove_quals(&crate::types::proj_names());
    crate::types::same_repr(&unborrowed(&untagged), &unborrowed(ty))
}

/// [effect-var] [platform-fn] The effect parameters a platform fn's callback
/// parameter `p` is called with: the fn's own, matched by type (an effect
/// variable's pack, mostly). `None` for a parameter that is no callback or
/// performs nothing. The host takes the callback pure, so the wrapper hands
/// it a closure over these.
pub fn platform_callback_effects(f: &FnDecl, p: &Param) -> Option<Vec<Local>> {
    let Ty::Fn { effects, .. } = p.ty.strip_quals() else { return None };
    let threaded = crate::threaded_effects(effects);
    if threaded.is_empty() {
        return None;
    }
    let own = &f.params[..f.effect_params];
    threaded.iter().map(|e| own.iter().find(|q| q.ty == *e).map(|q| q.local.clone())).collect()
}

#[derive(Clone)]
pub struct FnDecl {
    pub id: DeclId,
    pub name: String,
    pub exported: bool,
    pub kind: FnKind,
    /// [actor-send-fn] a `send fn`: a free one is a task, a handler's one a
    /// message (private when no face declares it [actor-private-send]).
    pub send: bool,
    pub type_params: Vec<TypeParam>,
    /// Effects first (as `Param`s of interface type), then the declared
    /// parameters, then the implicit ones [implicit-param].
    pub params: Vec<Param>,
    /// How many leading `params` are effect instances.
    pub effect_params: usize,
    /// How many trailing `params` are implicits.
    pub implicit_params: usize,
    pub ret: Ty,
    /// [proj-infer] indices into `params` the result holds a view of.
    pub borrows: Vec<usize>,
    /// [deduce-field] `p.f: in q`: after the call, parameter `.0` holds a
    /// view of parameter `.1` (indices into `params`).
    pub holds: Vec<(usize, usize)>,
    /// [iter-hands-out] The parameter (index into `params`) the fn hands
    /// out places through, by its signature: one it advances that the
    /// roots of an arm of the result lie in (`check::hands_out_places`).
    /// Whether a call answers a place is the checker's, by what it is
    /// called with; an effect member's call never does (its result holds
    /// its declared lends, no view).
    pub hands_out_places: Option<usize>,
    /// [throw] the message type this fn may throw, when it declares `[Throw<M>]`.
    pub throws: Option<Ty>,
    /// [platform-check] a platform fn's result check.
    pub result_check: Option<crate::abi::BoundaryCheck>,
    /// [platform-factory] a platform fn's result factories.
    pub factories: Option<crate::abi::Factories>,
    pub body: Option<Block>,
    pub span: Span,
    /// [fate-poison] Flow-only facts for `ir::flow`; no emitter reads them
    /// and the dump does not show them.
    pub fate: FateFacts,
    /// [struct-field-canbe-mut] The locals (parameters included) the body
    /// writes into: assigns below, or hands (or a place below them) to a
    /// parameter that writes, and every local one of those was bound from
    /// (`ir::mut_fields::written_locals`): which bindings a write in place
    /// reaches, which a backend that copies a binding must keep it on.
    pub writes: Vec<String>,
}

/// [fate-poison] What the IR flow pass needs to poison a derived value and
/// name a move-mode binding, beyond the nodes themselves — from the
/// checker's tables, keyed by what the IR carries. Flow-only.
#[derive(Clone, Default)]
pub struct FateFacts {
    /// [fate-mixed-arm] The struct types that are views, program-wide: an
    /// arm of one may hold a projection though its type spells none.
    pub view_structs: std::sync::Arc<std::collections::HashSet<String>>,
    /// A borrow-mode binding's fate links, by its statement's `NodeId` (a
    /// `Let`, an `Alias`, a `ForEach`): the roots it shares fate with, at
    /// the projection it came from [fate-link] [fate-field-disjoint].
    pub binds: std::collections::HashMap<u32, Vec<crate::check::FlowLink>>,
    /// The same for an assignment of a whole local, by the assigned value's
    /// span (an `Assign` has no id).
    pub assigns: std::collections::HashMap<Span, Vec<crate::check::FlowLink>>,
    /// [fate-held] The links locals gain where a call runs, by the call's
    /// span (`Checked::fate_gains`): a container or a `use`'s handler a
    /// stored value holding borrows went into.
    pub gains: std::collections::HashMap<Span, Vec<(String, Vec<crate::check::FlowLink>)>>,
    /// [fate-held] The locals a `use H(…)` bound (its instance and its
    /// handles): a use of one after a write it holds is a call through the
    /// handler (`fate-poison:handler`).
    pub handler_locals: std::collections::HashSet<String>,
    /// [fate-move-mode] A move-mode binding, by its statement's `NodeId`:
    /// its name, and the links it took ownership through — each root is
    /// consumed at the binding (named by it), what was derived from it is
    /// poisoned.
    pub bound: std::collections::HashMap<u32, (String, Vec<crate::check::FlowLink>)>,
    /// The same for a move-mode assignment, by the assigned value's span.
    pub assign_bound: std::collections::HashMap<Span, (String, Vec<crate::check::FlowLink>)>,
    /// Mutation events on a root, by the span of the IR expression they
    /// happen at (a call, an iterated subject): applied after it.
    pub mutations: std::collections::HashMap<Span, Vec<crate::check::FlowMutation>>,
    /// Mutation events of an assignment through a projection, by the
    /// assigned value's span: applied before the value (the checker's
    /// order — the target, then the value).
    pub assign_mutations: std::collections::HashMap<Span, Vec<crate::check::FlowMutation>>,
    /// [linear-obligation] Every written assignment of a whole local, by
    /// the assigned value's span: the statement's span (where "assigning
    /// drops the linear value" points). A builder-made assignment (a loop's
    /// result, a pick) has none.
    pub assign_spans: std::collections::HashMap<Span, Span>,
    /// [flow-use-after-move] An assignment through a projection, by the
    /// assigned value's span: the span of the target's root as written
    /// (`p` in `p.hp = 5`), where a write into a moved or poisoned value
    /// is reported.
    pub assign_targets: std::collections::HashMap<Span, Span>,
    /// [linear-obligation] A written loop's span, by its `Loop`/`ForEach`
    /// id: where a join over its exits points.
    pub loop_spans: std::collections::HashMap<u32, Span>,
    /// [fate-poison] A `for`'s pass as a view of what it walks, by the
    /// `Loop`/`ForEach` id: the links a change inside the loop poisons it
    /// through, for the loop's next step to find.
    pub pass_links: std::collections::HashMap<u32, Vec<crate::check::FlowLink>>,
    /// [linear-state] The fn's name, where "cannot end this member" points.
    pub name_span: Span,
    /// [linear-state] In a handler member: the state fields holding
    /// obligations, which the member must leave whole.
    pub linear_state: Vec<String>,
    /// [fn-variadic] The variadic parameters the fn **keeps**: passed as an
    /// owned array (every tail is, [fn-param-mode]) but lent in Salvo's
    /// terms — the caller's elements, which the fn owes nothing for and may
    /// not move out.
    pub kept_tails: Vec<String>,
    /// [linear-group] The linear types this fn **discharges** (keys
    /// [type-identity]): a consumed parameter of one is settled when the body
    /// ends, once its linear fields are moved out (`Checked::discharges`).
    pub discharges: Vec<String>,
    /// [union-arm-reading] The one arm a binding (by its statement's `NodeId`) or a parameter
    /// (by its local) holds, where its type is one arm held as its union: it owes only that
    /// arm's obligation.
    pub held_arms: std::collections::HashMap<u32, usize>,
    /// [linear-obligation] The runtime arms a narrowing (by its statement's `NodeId`) to a proper
    /// subset of a declared set holds: it owes only those arms' obligations.
    pub held_sets: std::collections::HashMap<u32, Vec<usize>>,
    pub held_params: std::collections::HashMap<String, usize>,
    /// [fate-move-mode] The bindings (by their stamp, the binding's node
    /// [node-id]) that may take ownership — the checker's judgment where the
    /// binding is (`Checked::bind_facts`): the flow pass decides which do.
    pub eligible: std::collections::HashSet<crate::check::Key>,
    /// [fate-move-mode] Per binding stamp, the `for` loops (by their
    /// iterables' nodes) whose binding is one of its roots: taking ownership
    /// makes them iterate by value.
    pub origins: std::collections::HashMap<crate::check::Key, Vec<crate::check::Key>>,
    /// [fate-move-mode] [fate-derived-readonly] Moves and mutations of a
    /// derived local, by the span of the IR expression they happen at: the
    /// local, the action, and the S1 error should its binding stay
    /// borrow-mode.
    pub uses: std::collections::HashMap<Span, Vec<DerivedUseAt>>,
    /// The same for a mutation by an assignment through a projection, by
    /// the assigned value's span.
    pub assign_uses: std::collections::HashMap<Span, Vec<DerivedUseAt>>,
    /// [fate-move-mode] The locals a `for` over a collection binds (its
    /// element, or the names its pattern destructures), each with the loop
    /// it belongs to, by the loop's iterable node: moving data out of one
    /// makes the loop iterate by value.
    pub for_bindings: std::collections::HashMap<String, crate::check::Key>,
    /// [fate-move-mode] The reads that move data out of a projection, by
    /// span, each with the root local of the place it projects.
    pub projection_moves: std::collections::HashMap<Span, String>,
    /// [fate-partial-move] The reads handing a copy of immutable data to a
    /// consuming position (`Checked::copied_moves`), by span: the place as
    /// written and the written copy the message names.
    pub copied_moves: std::collections::HashMap<Span, (String, String)>,
    /// [fate-move-mode] An `is` or `when` binding's own links (the
    /// checker's), by the statement binding it: its `Narrow`, or the `Let`
    /// dropping the narrowed value's `Mut`. The binding is the subject's
    /// storage in the IR, so they are not that storage's links (nothing is
    /// poisoned through them): only what a move of the binding is derived
    /// through. Empty when it holds none: a use of it is never one of the
    /// subject's.
    pub narrow_binds: std::collections::HashMap<u32, Vec<crate::check::FlowLink>>,
    /// [binder-projection] [fate-move-mode] An `is` or `when` binding the decision made move mode (it
    /// is moved on some path), by its `Narrow`: its name, the links it takes the payload through and
    /// its span. The payload leaves the subject at the binding, as a `let` of a place's does.
    pub narrow_bound: std::collections::HashMap<u32, (String, Vec<crate::check::FlowLink>, Span)>,
    /// [proj-anchor] An anchored parameter's links to its container (and
    /// the containers its anchor is in), by its local: what a change to
    /// the container poisons it by.
    pub params: std::collections::HashMap<String, Vec<crate::check::FlowLink>>,
}

/// [fate-move-mode] A move or mutation of a derived local (`FateFacts::uses`):
/// the event, as the checker saw it. The links it is derived through are the
/// flow pass's, as they stand on each path.
#[derive(Clone, Debug)]
pub struct DerivedUseAt {
    /// The local, as the IR names it.
    pub local: String,
    /// What the use does, for the S1 error.
    pub action: String,
    /// Where the checker placed the use: where the S1 error points.
    pub at: Span,
    /// [proj-local-holder] The move carries the borrows the local holds
    /// away with it (`DerivedUse::carries`).
    pub carries: bool,
}

/// [fate-move-mode] What the IR flow pass decided over a program's first
/// build (`flow::decide`), which the builder then builds from: the
/// bindings that take ownership (by stamp), the statements and loops the
/// builder lowers as moves (`modes`: those bindings, the loops they make
/// iterate by value, and the loops data was moved out of through their
/// binding), and the bindings rendered as virtual places [deduce-field].
/// Keyed as the checker's tables are [node-id].
#[derive(Clone, Default, Debug)]
pub struct Decision {
    pub decided: std::collections::HashSet<crate::check::Key>,
    pub modes: std::collections::HashSet<crate::check::Key>,
    pub virtual_binds: std::collections::HashMap<crate::check::Key, String>,
    /// [fate-position] The fns where a read stands only because an event on a
    /// root poisoned another position of the value read, or nothing in a
    /// value derived from another position: a backend that renders such a
    /// value as one borrow of every root refuses them.
    pub spared: std::collections::HashSet<DeclId>,
    /// [fate-position] Of those, the locals (by their storage) whose reads
    /// stood so: what such a backend renders as positions.
    pub spared_locals: std::collections::HashMap<DeclId, std::collections::BTreeSet<String>>,
    /// [fate-link] The bindings that may take ownership in a declaration
    /// the flow pass did not walk (it holds a parse error, its body has an
    /// error, or its build failed), by stamp: nothing decided their mode,
    /// so tooling presents none of their links (`ir::analyze`). Filled by
    /// the analyses, never read by the builder.
    pub undecided: std::collections::HashSet<crate::check::Key>,
}

#[derive(Clone)]
pub struct Param {
    pub local: Local,
    pub ty: Ty,
    pub mode: PassMode,
    /// [fn-variadic] the trailing list of the rest of the arguments.
    pub variadic: bool,
    /// [platform-check] for a `Reply<T>` of a platform-handled member: what
    /// the host's answer on it is checked for.
    pub check: Option<crate::abi::BoundaryCheck>,
    /// The parameter's source span (the AST parameter it lowers from, or the
    /// nearest source construct for a synthetic one). Not shown in the dump.
    pub span: Span,
}

#[derive(Clone)]
pub struct Block {
    pub stmts: Vec<Stmt>,
    /// The block's value, when it has one.
    pub value: Option<Box<Expr>>,
    /// The block's source span: where its scope ends for a "still owed at end
    /// of scope" error. A synthetic block takes the nearest source span.
    /// Not shown in the dump.
    pub span: Span,
}

/// [ir-loop] What a `Loop` was lowered from. Every kind is an ordinary
/// `Loop`, and reading it as one is always right; the kind is a promise
/// about its shape, for a backend that writes that shape natively.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoopKind {
    /// Any loop: a `while`, a `for` over an iterator.
    Plain,
    /// [loop-do] A `do { … } while c`, lowered with a first-pass flag: the
    /// `Let` of a `Bool` local `true` just before the loop, and the loop's
    /// body opening with `branch !(read flag) { …; branch !(c) { break } }`
    /// then `assign flag = false`, then the `do` body
    /// (`salvo_backend::do_while` reads it back).
    DoWhile,
}

#[derive(Clone)]
pub enum Stmt {
    /// [ir-loop] unconditional; left by `break`. `kind` says what the
    /// builder lowered it from, for a backend that has a loop of that shape.
    Loop { id: NodeId, kind: LoopKind, body: Block },
    /// [iter-for-native] iteration over an intrinsic container (a list, an
    /// array, a `Str`), which the backends iterate natively; the only loop
    /// form with a subject.
    ForEach { id: NodeId, local: Local, ty: Ty, iterable: Expr, body: Block },
    Let { id: NodeId, local: Local, ty: Ty, value: Expr },
    /// [ir-alias] [deduce-field] `local` names `place`: every read and write
    /// of it is one of the place (a field handle that survives a write to
    /// another field of its root).
    Alias { id: NodeId, local: Local, ty: Ty, place: Place },
    /// [ir-narrow] a new local of the narrowed type, justified by a test.
    ///
    /// [error-trace-store] `trace`: the local (of `Ty::Trace`) holding the hidden trace of the
    /// `Result` at the moment its `Err` arm was selected, bound here ahead of the move of the
    /// payload; set when a `Throw` in the narrowing's scope reads that trace.
    Narrow { id: NodeId, local: Local, ty: Ty, from: Place, from_ty: Ty, because: Justification, trace: Option<Local> },
    /// [ir-retype] [qual-retype] `place ::= L` (`place = place :: L` with a
    /// drop or keep list): the place `from`, of type `from_ty`, holds a `ty`
    /// from here on (its storage view, `Mut` left on) and reads as `reads`;
    /// `steps` are what a read takes from `ty` to `reads` (`DropMut`; none
    /// for a claim that erases). Nothing is written. `local` is the binding later reads go through
    /// where the place's type changes other than by `Mut` (a wrapper peeled
    /// off a narrowed field), bound from `from` as an arm narrowing is;
    /// `None` where reads go on reading the place, each converted as it
    /// needs. Each backend spells it (`salvo_backend::retype`).
    Retype { id: NodeId, local: Option<Local>, ty: Ty, reads: Ty, from: Place, from_ty: Ty, steps: Vec<crate::check::ConvertStep>, because: Justification },
    /// [actor-dispatch] The payload of a variant of an enum value, bound to
    /// locals (one per field, in order); valid in the arm that tested the
    /// variant.
    Unpack { id: NodeId, locals: Vec<(Local, Ty)>, from: Place, from_ty: Ty, variant: usize },
    Assign { place: Place, value: Expr },
    Expr(Expr),
    /// The value, and the `return`'s source span (where a flow diagnostic about
    /// leaving here points; not shown in the dump).
    Return(Option<Expr>, Span),
    Break,
    Continue,
    /// [ir-obligation] A directive recording a change to the set of linear
    /// obligations the enclosing fn currently owes. It emits no code — the
    /// backends skip it — but it is the ledger the IR-level linear check
    /// (`ir::check`) reads, and it is dumped so the IR dump shows the
    /// reasoning. See the IR-checker record §3 (D3).
    Obligation(Obligation),
}

impl Stmt {
    /// [ir-narrow] [ir-retype] The narrowed binding a statement makes of a
    /// place, as `(id, local, ty, from, from_ty, because)`: a `Narrow`, or a
    /// `Retype` that binds a new local (one that does not binds nothing).
    pub fn narrowing(&self) -> Option<(NodeId, &Local, &Ty, &Place, &Ty, &Justification)> {
        match self {
            Stmt::Narrow { id, local, ty, from, from_ty, because, .. } | Stmt::Retype { id, local: Some(local), ty, from, from_ty, because, .. } => Some((*id, local, ty, from, from_ty, because)),
            _ => None,
        }
    }
}

/// [ir-obligation] One line of the obligation ledger: the four points at
/// which a fn's outstanding-obligation set changes.
#[derive(Clone)]
pub struct Obligation {
    pub kind: ObligationKind,
    /// The obligations this transition gains, releases, or discharges.
    pub refs: Vec<ObligationRef>,
    pub span: Span,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObligationKind {
    /// At the top of a fn body: obligations entering from linear parameters
    /// (concrete linear, or a `canbe linear` generic parameter).
    GainParams,
    /// After a binding whose value (or named arms of it) is linear: the
    /// obligation enters the scope from the new value — including a value
    /// received from a call (its linear arms named).
    Gain,
    /// After a value is moved out: the obligations that are no longer ours.
    Release,
    /// An obligation settled in place, without moving the value (consumed
    /// where it lives, or narrowed to a non-linear arm on every path).
    Discharge,
}

/// [ir-obligation] One obligation named by a directive: the place that holds
/// (or held) the linear value, and — when it is a union — which of its
/// runtime arms [type-union-arm-identity] carry the obligation. `arms` is `None`
/// for a value that is linear as a whole (a linear leaf such as a `Checked`
/// or a struct), `Some(indices)` for a union some of whose arms are linear.
#[derive(Clone)]
pub struct ObligationRef {
    pub place: Place,
    pub arms: Option<Vec<usize>>,
    /// [linear-group] When the value is a linear struct with linear *fields*,
    /// their names: the container is settled by decomposition once every one
    /// has been moved out ([linear-container]). Empty for a linear leaf or a
    /// union.
    pub container_fields: Vec<String>,
    /// The name of the linear type (a leaf, or a union's first linear arm),
    /// for naming its dischargers in a leak diagnostic. `None` when no single
    /// name applies.
    pub ty_name: Option<String>,
    /// [linear-group] For a union, each linear arm's runtime index paired with
    /// its arm type's display name — so a leak names the arm (`the
    /// `Checked<FsError>` arm`) instead of a bare index. Parallel to `arms`;
    /// empty for a linear leaf.
    pub arm_names: Vec<(usize, String)>,
}

#[derive(Clone, Copy, Debug)]
pub enum Justification {
    /// `Test` node `test` held (in the arm it guards).
    Test { test: NodeId },
    /// Inside arm `arm` of `Switch` `switch`.
    Arm { switch: NodeId, arm: usize },
    /// [op-safe-nav] Inside the present arm of a `?.`'s `Switch` `switch`: the
    /// receiver tested non-`None`, so the link reads it narrowed. A distinct
    /// justification (rather than a plain `Arm`) is the hint a backend uses to
    /// reconstruct the chain as a native `a?.b` (Kotlin) or an
    /// `.and_then`/`.map` combinator chain (Rust).
    SafeNav { switch: NodeId },
    /// Inside arm `arm` of `Branch` `branch`, whose condition tested it.
    Cond { branch: NodeId, arm: usize },
    /// After `branch`'s arm `arm` left (returned, broke, threw): the test
    /// failed, so the subject is what remains.
    After { branch: NodeId, arm: usize },
    /// [ir-loop] `Loop` `loop_` ended with its value assigned on every path
    /// out (the checker's totality), so the result local is not `None`.
    LoopValue { loop_: NodeId },
    /// [qual-field-override] A qualifier the subject carries refines the
    /// field read: the claim is the proof.
    Claim,
    /// [loop-do] Inside the body of `Loop` `loop_`, a `do` loop: the loop's
    /// entry and its condition's test (the back edge) both proved it.
    DoBody { loop_: NodeId },
    /// [union-arm-reading] The value's type holds this one arm (its runtime position) of the
    /// union it is held as: no test is needed. `bound` where the narrowing binds a name the program
    /// wrote (`let Neg child = x`, a decided `is Neg child`): the binder takes the value's
    /// obligations, as a tested one does; otherwise it is a read of the payload for one use.
    Held { arm: usize, bound: bool },
}

/// A storage location: a local and the steps into it.
#[derive(Clone)]
pub struct Place {
    pub root: Local,
    pub steps: Vec<Step>,
}

#[derive(Clone)]
pub enum Step {
    Field(String),
    Tuple(usize),
    Index(Box<Expr>),
}

#[derive(Clone)]
pub struct Expr {
    pub ty: Ty,
    pub span: Span,
    pub kind: ExprKind,
}

impl Expr {
    /// [union-arm-reading] The expression under its arm readings (`UnwrapArm`, `WrapArm`): what a
    /// decision about a read (a move, a borrow, a leak, a place) looks at while a one-arm subset
    /// is its payload at run time.
    pub fn through_arm(&self) -> &Expr {
        let mut e = self;
        while let ExprKind::UnwrapArm { value, .. } | ExprKind::WrapArm { value, .. } = &e.kind {
            e = value;
        }
        e
    }

    /// [union-arm-reading] `through_arm`, for a site that rewrites the read it finds.
    pub fn through_arm_mut(&mut self) -> &mut Expr {
        let mut e = self;
        while matches!(e.kind, ExprKind::UnwrapArm { .. } | ExprKind::WrapArm { .. }) {
            e = match &mut e.kind {
                ExprKind::UnwrapArm { value, .. } | ExprKind::WrapArm { value, .. } => value,
                _ => unreachable!("matched above"),
            };
        }
        e
    }
}

#[derive(Clone)]
pub enum ExprKind {
    Int(i64),
    Long(i64),
    Float(f64),
    Double(f64),
    Bool(bool),
    Char(char),
    Str(String),
    /// The unit value: `None` where the slot's type is `None` [type-none-unit].
    Unit,
    /// The absent arm of an optional.
    MakeNone,
    /// [ir-read] a read of a place; `consume` ends the value's life here.
    /// [flow-use-after-move] `moved`: the checker consumed the place's root
    /// wholly here, which the flow pass takes as the move whatever
    /// `consume` says — a fn value handed to a consuming parameter (which
    /// `param_mode` lends), a projection whose move took its root. Flow-only:
    /// no emitter reads it.
    Read { place: Place, consume: bool, moved: bool },
    /// [flow-use-after-move] `moved`: the call consumes its `FnRef::Local`
    /// target (a `once` fn called [fn-once]) — flow-only, like `Read`'s.
    /// [proj-root-slot] `root_bindings`: what each of the callee's root
    /// slots was bound to at the call, and from which arguments
    /// (`Checked::root_bindings`, links naming the body's locals by their IR
    /// names); empty for a callee that writes no slot.
    ///
    /// [error-trace-element] `site`: the place a failure the callee throws is recorded at, set
    /// on a call of a callee that may throw (also on `MemberCall`, `OwnCall` and
    /// `HandlerCall`), and on none else.
    Call { target: FnRef, type_args: Vec<Ty>, root_bindings: Vec<RootBinding>, args: Vec<Expr>, moved: bool, site: Option<Hop> },
    /// A call of an interface member through an instance [effect-dispatch];
    /// `root_bindings` as for `Call`.
    MemberCall { instance: Box<Expr>, member: MemberRef, type_args: Vec<Ty>, root_bindings: Vec<RootBinding>, args: Vec<Expr>, site: Option<Hop> },
    /// [ir-op] the host's operator on basic types [type-basic]: arithmetic,
    /// logic, ordering and equality. An operator on any other type (`Str`
    /// included) is a `Call` of the `cmp`/`eq` it resolved to; an ordering
    /// is then the `Lt`… sign test of that call's `Int` against 0.
    Op { op: Op, args: Vec<Expr> },
    /// A struct or handler instance.
    Construct { fields: Vec<(String, Expr)> },
    /// A value placed into arm `arm` of the union `ty` [type-union-arm-identity].
    /// `union` names the arm in the program's union tables ([ir-union-tables])
    /// when `ty` is a named union.
    MakeUnion { arm: usize, value: Box<Expr>, union: Option<super::unions::ArmRef> },
    /// [type-rewrap] [ir-coerce] a value moved between two union
    /// representations: `arms[i]` is the arm of `ty` the value's runtime
    /// value arm `i` enters (`None`: no one arm takes it whole — a spread or
    /// a nested group arm, built from the shapes).
    /// [union-convert] `inner[i]` is the rebuild of arm `i`'s payload where it changes
    /// representation on the way (empty: no payload does).
    Rewrap { from: Ty, value: Box<Expr>, arms: Vec<Option<usize>>, inner: Vec<Option<Box<crate::union_convert::Rebuild>>> },
    /// [str-drop-mut] a `Mut` value used where the plain type is required.
    DropMut { value: Box<Expr> },
    /// [var-drop-assign] a plain value stored into `Mut` storage (`ty`, the
    /// storage's type): the reverse of `DropMut`.
    IntoMut { value: Box<Expr> },
    /// [proj-type] an owned value with an owner (a literal, a named value,
    /// [proj-mixed]) kept where a read-only projection `ty` is. A literal is
    /// a constant place; a named value is `lent`: the slot is a projection
    /// of the name, which is read, never moved, here. Nothing on Kotlin; on
    /// Rust a borrow of the value. `composite`: the slot is a list's element
    /// or a struct's field.
    Held { value: Box<Expr>, composite: bool, lent: bool },
    /// [union-arm-reading] a value typed as a one-arm subset read as its arm's payload
    /// (`ty`). Identity while a one-arm subset is its payload at run time.
    /// `arm` is the arm's position in the runtime union, `union` names it as `MakeUnion`'s does.
    UnwrapArm { value: Box<Expr>, arm: usize, union: Option<super::unions::ArmRef> },
    /// [union-arm-reading] a payload placed into a slot typed as a one-arm subset (`ty`): the
    /// reverse of `UnwrapArm`.
    WrapArm { value: Box<Expr>, arm: usize, union: Option<super::unions::ArmRef> },
    /// [error-trace-store] A `Result` rebuilt from a narrowed `Err` that is used whole (`if r is Err
    /// { return r }`): `value` is the rebuilt `Err`, and the result carries the trace `source`
    /// holds, the one the narrowing of the original bound, as the original does. The builder
    /// writes the narrowing's own local as the source; `bind_traces` replaces it with the
    /// narrowing's trace, or removes the node when no narrowing of an `Err` arm explains it.
    /// `ty` is `value`'s.
    CarryTrace { value: Box<Expr>, source: TraceSource },
    /// [error-trace-returned] The value a `return` or a lambda's final expression hands to its
    /// caller, in a function or lambda whose return type is std's `Result`: a failing `Result`
    /// leaves with `site` added to its trace (a trace started there for an `Err` written by hand);
    /// an `Ok` is the same value. `ty` is `value`'s.
    Returned { value: Box<Expr>, site: Hop },
    /// [ir-coerce] a value placed into an optional's present arm (`ty` is
    /// the optional): Rust's `Some`, nothing on Kotlin.
    Present { value: Box<Expr> },
    /// [proj-opt-slot] a union with borrowed arms read as the owned union
    /// `ty`, at a kept position: `arms` pairs each value arm of `ty`, in
    /// order, with the arm of the value that lands there (`None`: no arm
    /// does). The pair says what the arm does — a handle read as its element
    /// (`ref Mut A` → `Mut A`), a borrow read as the value (`Mut A in _` →
    /// `A`), an owned arm lent (`B` → `B`).
    BorrowAs { value: Box<Expr>, arms: Vec<BorrowArm> },
    /// [op-promote] a numeric operand widened within its class to `ty`
    /// (`Int` to `Long`, `Float` to `Double`).
    Widen { value: Box<Expr> },
    Tuple(Vec<Expr>),
    /// A list literal, `ty` says `List<T>` or `Mut List<T>`.
    List(Vec<Expr>),
    /// An array literal; an element may be a `Spread` of another array
    /// [fn-variadic].
    Array(Vec<Expr>),
    /// [fn-variadic] `...xs` among an array literal's elements: the array's
    /// elements, in place. Only inside `Array`.
    Spread { value: Box<Expr> },
    /// String concatenation; every part is a `Str` [interp-to-str].
    Concat(Vec<Expr>),
    /// [ir-branch] subjectless: ordered conditions.
    Branch { id: NodeId, arms: Vec<(Expr, Block)>, otherwise: Option<Block> },
    /// [ir-switch] on a subject: one arm per test.
    Switch { id: NodeId, subject: Box<Expr>, arms: Vec<SwitchArm> },
    /// [ir-test] `subject is …` as a condition: `Bool`. Narrowing inside the
    /// branch it guards is a `Narrow` justified by that branch's arm; a
    /// conjunct after a binding test reads the binding inside a `Branch` on
    /// the test [is-bind-once].
    Test { id: NodeId, subject: Box<Expr>, test: ArmTest },
    Lambda { params: Vec<Param>, ret: Ty, body: Block, captures: Vec<Capture> },
    /// A fn used as a value.
    FnValue(FnRef),
    /// [error-trace-element] `site`: where the `try` is, the `Caught` element.
    Try { body: Block, site: Option<Hop> },
    /// [error-trace-continue] [error-trace-cause] `origin`: whose trace this throw extends;
    /// `cause`: the trace it starts under; `site`: the throw's own element (`Throw`, or
    /// `Rethrow` when `origin` continues a trace).
    Throw { message: Box<Expr>, origin: ThrowOrigin, cause: Option<TraceSource>, site: Option<Hop> },
    /// A conjunction of predicate-qualifier checks on a subject
    /// [qual-predicate]: calls to `qualifies` fns.
    /// [assert-trap] `at` is the Salvo location (`module:line:col`) the
    /// trap names; a written `message` replaces the default text.
    Assert { cond: Box<Expr>, message: Option<Box<Expr>>, at: String },
    /// [assert-trap] A point the checker proved unreachable (`x!` on `None`,
    /// a `when` with no arm left): a trap naming `at`, with `message` as the
    /// text (`value is absent`).
    Unreachable { message: Option<Box<Expr>>, at: String },
    // ---- actors (IR record §6; host primitives until the actor phase) ----
    Spawn { handler: Box<Expr>, deps: Vec<Expr>, pool: Option<Box<Expr>>, join: Option<Box<Expr>>, effects: Vec<Ty> },
    /// A send to an actor through an addr.
    Send { addr: Box<Expr>, member: MemberRef, args: Vec<Expr> },
    /// [actor-replyto] a reply token that delivers to a member of the
    /// enclosing handler, or to a free `send fn` run as a task, with the
    /// captures as its leading arguments and the answer as its last.
    ReplyTo { target: ReplyTarget, captures: Vec<Expr>, gated: bool, pool: Option<Box<Expr>> },
    /// [actor-waitfor] bind a fresh reply token, run the body, wait.
    WaitFor { local: Local, token_ty: Ty, body: Block },
    /// The enclosing actor's own address.
    SelfAddr,
    /// [effect-handle] A handler instance bound as an effect's instance:
    /// the shared handle, entered one member at a time, which is how every
    /// `use` binds (Kotlin `__Mon_E`, Rust `__Handle_E`). `ty` is the face.
    Handle { instance: Box<Expr> },
    /// [actor-use-addr] The instance of the effect `ty` behind an address:
    /// every member a send. `use addr` and a `with addr` item.
    AddrInstance { addr: Box<Expr> },
    /// [actor-self-send] a message to the enclosing actor.
    SelfSend { member: String, args: Vec<Expr> },
    /// [handler-own-call] A call of one of the enclosing handler's own
    /// members, run inline in the current activation, by the name the
    /// handler's members are found by (as `SelfSend`'s).
    OwnCall { member: String, args: Vec<Expr>, site: Option<Hop> },
    /// [actor-dispatch] A call of a member of a handler *instance* (not
    /// through a handle): a face's member, or one of the handler's own
    /// (`init`, a private `send fn`).
    HandlerCall { instance: Box<Expr>, member: HandlerMember, args: Vec<Expr>, site: Option<Hop> },
    /// A construct the builder does not lower yet: never emitted silently.
    Unsupported(String),
    /// [proj-query] [proj-assert] A `proj?` or `proj!`: flow-neutral (not a
    /// read of its place), reported by the flow pass, and stripped before
    /// emission (`build_program`), so no backend sees it; its value is
    /// `None`.
    ProjProbe(Box<ProjProbe>),
}

/// [proj-query] [proj-assert] What a [`ExprKind::ProjProbe`] asks about: the
/// place as stored (never through a narrowing alias the builder would
/// place for a read), as written, and for `proj!` the live roots it
/// asserts (empty: none).
#[derive(Clone)]
pub struct ProjProbe {
    pub place: Place,
    pub shown: String,
    pub expect: Option<Vec<String>>,
    /// [proj-query] The roots the place's type names, by their IR names:
    /// the roots the probe reports. `None` where the type cannot say them
    /// (a projection of unsaid roots, a root slot of a generic body): the
    /// fate links' roots are reported then.
    pub roots: Option<Vec<String>>,
    /// [proj-mixed] The place's type is a projection owned on some path
    /// (`Str in (xs | None)`): `None` is one of its roots.
    pub owns: bool,
}

/// What a [`ExprKind::HandlerCall`] calls.
#[derive(Clone, Debug, PartialEq)]
pub enum HandlerMember {
    /// A member of an interface the handler implements.
    Face(MemberRef),
    /// A member of the handler no face declares, by name.
    Own(String),
}

#[derive(Clone)]
pub enum ReplyTarget {
    /// A `send` member of the enclosing handler, by name.
    Member(String),
    /// [task-mint] a free `send fn`, with the effect instances it inherits.
    Task { target: DeclId, effects: Vec<Expr> },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    And,
    Or,
    Not,
    Neg,
    Lt,
    Gt,
    LtEq,
    GtEq,
    Eq,
    NotEq,
}

/// [proj-opt-slot] One arm of a [`ExprKind::BorrowAs`]: what the value's arm
/// `from` is read as, `to`.
#[derive(Clone, Debug, PartialEq)]
pub struct BorrowArm {
    pub from: Option<Ty>,
    /// The position of `from` among the value's runtime value arms.
    pub from_arm: Option<usize>,
    pub to: Ty,
}

/// [ir-switch] The message of the `Else` arm the builder adds to a `Switch`
/// whose arms the checker proved cover every runtime arm (and to a
/// dispatch's): it traps as unreachable and never runs, which a reader of
/// paths (the recursion walk, [fn-recursion-always]) tells by this text.
pub const DEAD_ELSE: &str = "unhandled union arm";

#[derive(Clone)]
pub struct SwitchArm {
    pub test: ArmTest,
    pub body: Block,
}

#[derive(Clone, Debug)]
pub enum ArmTest {
    /// The subject is in union arm `arm` (runtime index).
    Arm(usize),
    /// The subject is one of several arms.
    Arms(Vec<usize>),
    /// The subject is `None`.
    None,
    /// [type-literal] The subject is in one of these arms, each possibly
    /// under a value condition (literals collapsed into a base's arm).
    Lit(Vec<LitArm>),
    /// [when-union-head] The subject is `None` or passes the wrapped test
    /// (an `Arm`, `Arms` or `Lit` test): a head that lists `None` with
    /// other arms, `is Str | None`.
    OrNone(Box<ArmTest>),
    Else,
}

/// One arm of a literal test: the runtime arm, and the values on it the
/// test accepts (`negate`: refuses); no values means the whole arm.
#[derive(Clone, Debug, PartialEq)]
pub struct LitArm {
    pub arm: usize,
    pub negate: bool,
    pub lits: Vec<Lit>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Lit {
    Str(String),
    Int(i64),
    Long(i64),
    Bool(bool),
}

#[derive(Clone)]
pub struct Capture {
    pub local: Local,
    pub consumed: bool,
    pub mutable: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum FnRef {
    /// Any top-level fn declaration, intrinsic or not.
    Decl(DeclId),
    /// A fn-typed local (a parameter, a let, an implicit).
    Local(Local),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct MemberRef {
    pub interface: DeclId,
    pub index: usize,
}

/// What the builder could not lower, per module.
#[derive(Default)]
pub struct Diagnostics {
    pub errors: Vec<String>,
}

