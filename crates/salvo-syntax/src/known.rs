//! [doc-compilerknown] The std declarations the compiler names.
//!
//! A std declaration is **compiler-known** when renaming or reshaping it would
//! break something in the compiler, because the compiler refers to it by its
//! name: the throw effect, the iterator protocol's groups, the comptime type
//! model, the actor runtime's types. Each such name is a constant here, and
//! the compiler uses the constant rather than a string of its own; every
//! declaration listed in [`ALL`] carries `@compilerknown` in its doc comment,
//! and every `@compilerknown` in std is listed here
//! (`std_compiler_known_names_are_tagged` in `salvo-cli`'s docs tests).
//!
//! Not listed, by design:
//!
//! - `intrinsic` declarations: the keyword already says the compiler supplies
//!   them.
//! - What a rule depends on only by its *shape* — a qualifier with a
//!   `qualifies` (`Idx`, `NonEmpty`), a `Checked` field — which a rename does
//!   not break.
//! - Member names reached through a listed declaration (`Throw`'s `throw`,
//!   `ActorGroup`'s `join`): the declaration's tag covers them, and its note
//!   says which.

/// One compiler-known std declaration: the module that declares it and its
/// name. A `fn` entry covers every overload of the name in that module; a
/// type entry (a struct, type, effect, handler, qualifier or `fns` group)
/// or a tag entry the one declaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Known {
    pub module: &'static str,
    pub name: &'static str,
    pub kind: KnownKind,
}

/// Whether a [`Known`] entry names a function or a type-level declaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnownKind {
    Fn,
    Type,
}

// ===== std.throw =====

/// [throw] The throw effect; its `throw` member is the operation.
pub const THROW_EFFECT: &str = "Throw";
/// [throw-try] What a `try` hands back for a caught throw.
pub const THROWN_QUALIFIER: &str = "Thrown";

// ===== std.core.result =====

/// The success provenance qualifier.
pub const OK_QUALIFIER: &str = "Ok";

/// [result-type] std's union of a function that can fail, `Result<T, ...E> = Ok T | ?Err ...E`.
pub const RESULT_TYPE: &str = "Result";

/// [result-bridge] Whether `name` is a provenance qualifier that is also a tag of std's
/// `Result`: a value carrying the claim enters the arm of the same tag.
pub fn is_result_bridge_name(name: &str) -> bool {
    name == OK_QUALIFIER
}

/// [union-derive] The functions std derives for a declared type (`by auto`), which a union
/// instance holding a free union has only where its program declares them.
pub const DERIVED_FNS: &[&str] = &["eq", "hash", "cmp", "to_str"];

// ===== std.test =====

/// [test-run] A test's failure, which the harness builds.
pub const FAILURE_STRUCT: &str = "Failure";

// ===== std.core.iterator =====

/// [iter-protocol] The arm a `next` answers with an element in.
pub const EMITTED_QUALIFIER: &str = "Emitted";
/// [iter-protocol] The arm a `next` answers at the end.
pub const FINISHED_STRUCT: &str = "Finished";
/// [iter-protocol] The group a `for` drives (`next`).
pub const NEXT_GROUP: &str = "Next";
/// [iter-mint] The group a `for` mints an iterator through (`iter`).
pub const ITER_GROUP: &str = "Iter";

// ===== std.core.option =====

/// [option-arms] `T?`: the union `Some T | ?None` every optional type is.
pub const OPTION_TYPE: &str = "Option";
/// [option-arms] The arm that holds the value.
pub const SOME_TAG: &str = "Some";

// ===== std.core.compare and std.core.basic =====

/// [cmp-groups] The ordering group (`cmp`).
pub const ORDERED_GROUP: &str = "Ordered";
/// [cmp-groups] The equality group (`eq`).
pub const EQ_GROUP: &str = "Eq";
/// [cmp-groups] The hashing group (`hash`, `eq`).
pub const HASHED_GROUP: &str = "Hashed";
/// [interp-to-str] The rendering group (`to_str`).
pub const TO_STR_GROUP: &str = "ToStr";

// ===== std.core.comptime: the type model a `compfn` reads =====

pub const COMPTIME_STRUCT: &str = "Struct";
pub const COMPTIME_UNION: &str = "Union";
pub const COMPTIME_TUPLE: &str = "Tuple";
pub const COMPTIME_FN_TYPE: &str = "FnType";
pub const COMPTIME_BASIC: &str = "Basic";
pub const COMPTIME_GENERIC: &str = "Generic";
pub const COMPTIME_OPAQUE: &str = "Opaque";
pub const COMPTIME_KIND: &str = "Kind";
pub const COMPTIME_TYPE: &str = "Type";
pub const COMPTIME_LITERAL: &str = "Literal";
pub const COMPTIME_VALUE: &str = "Value";
pub const COMPTIME_FIELD: &str = "Field";
pub const COMPTIME_ARM: &str = "Arm";
/// [comptime-tuple] One element position of a tuple, as `[for index in T.indices]` binds it.
pub const COMPTIME_INDEX: &str = "Index";

/// [effect-claim] The subject a claim is declared for: `provenance qualifier
/// Ordered for Effect` qualifies an effect's binding, not a type of values.
/// Not a declared type: the name in that position is the marker.
pub const CLAIM_SUBJECT: &str = "Effect";

/// [type-array] The array type, `Array<T>`: primitive, so not a std
/// declaration; the parser reads the name as the array type wherever a type
/// is written, and a declaration may not take it.
pub const ARRAY_TYPE: &str = "Array";
/// [place] std's locator the range step `arr[a..b]` stands for
/// (`desugar::LowerSugar`): `std.core.array`'s `range_step`.
pub const RANGE_STEP_FN: &str = "range_step";
/// [col-slice] A list's slice locator, `std.core.list`'s `slice`.
pub const SLICE_FN: &str = "slice";

// ===== std.core.actor =====

/// [actor-mailbox] An actor's mailbox settings.
pub const MAILBOX_TYPE: &str = "Mailbox";
/// The qualifier giving an actor its own thread.
pub const DEDICATED_QUALIFIER: &str = "Dedicated";
/// [actor-pool-fault-sink] What a failed actor reports.
pub const FAULT_STRUCT: &str = "Fault";
/// [actor-pool-fault-sink] The effect faults are reported through.
pub const FAULTS_EFFECT: &str = "Faults";
/// The pool constructor.
pub const POOL_FN: &str = "pool";
/// [actor-message] One message of an actor effect, as a value.
pub const MESSAGE_TYPE: &str = "Message";
/// [actor-sent] Sends a message to an actor: the `send(to: eff[E], m:
/// Message<E>)` overload, beside the reply's `send(reply, value)`.
pub const MESSAGE_SEND_FN: &str = "send";
/// [actor-sent] The send member that takes every message of a face (a name
/// and a shape: `send fn sent(m: Message<F>)`).
pub const SENT_MEMBER: &str = "sent";

// ===== std.net =====

/// [actor-group] A group of actors; its `join` member is the compiler's too.
pub const ACTOR_GROUP_EFFECT: &str = "ActorGroup";
/// A protocol's description.
pub const PROTOCOL_STRUCT: &str = "Protocol";

// ===== std.args =====

/// [args-runtime] The command line's effect.
pub const ARGS_EFFECT: &str = "Args";
/// [args-runtime] Its host handler.
pub const HOST_ARGS_HANDLER: &str = "HostArgs";

// ===== the collections =====

/// [cmp-carry] The heap claim.
pub const HEAP_QUALIFIER: &str = "Heap";
/// [col-sorted-list] The sorted-list claim.
pub const SORTED_QUALIFIER: &str = "Sorted";
/// [proj-disjoint] The claim that two handles are different elements.
pub const DISJOINT_QUALIFIER: &str = "Disjoint";
/// [union-variance] The list and the double-ended queue, covariant in their element.
pub const LIST_TYPE: &str = "List";
pub const DEQUE_TYPE: &str = "Deque";
pub const SET_TYPE: &str = "Set";
pub const MAP_TYPE: &str = "Map";
pub const SORTED_SET_TYPE: &str = "SortedSet";
pub const SORTED_MAP_TYPE: &str = "SortedMap";

// ===== modules =====

/// [test-run] The test harness's module, by its last segment.
pub const TEST_MODULE: &str = "test";
/// [throw] The throw effect's module, by its last segment.
pub const THROW_MODULE: &str = "throw";
/// std's internal module, by its last segment.
pub const STD_INTERNAL: &str = "runtime";

/// The compiler-known modules, by full path: each one's leading doc comment
/// carries `@compilerknown`.
pub const MODULES: &[&str] = &["std.test", "std.throw", "std.runtime"];

const fn ty(module: &'static str, name: &'static str) -> Known {
    Known { module, name, kind: KnownKind::Type }
}

const fn func(module: &'static str, name: &'static str) -> Known {
    Known { module, name, kind: KnownKind::Fn }
}

/// Every compiler-known declaration.
pub const ALL: &[Known] = &[
    ty("std.throw", THROW_EFFECT),
    ty("std.throw", THROWN_QUALIFIER),
    ty("std.core.result", OK_QUALIFIER),
    ty("std.core.option", OPTION_TYPE),
    ty("std.test", FAILURE_STRUCT),
    ty("std.core.iterator", EMITTED_QUALIFIER),
    ty("std.core.iterator", FINISHED_STRUCT),
    ty("std.core.iterator", NEXT_GROUP),
    ty("std.core.iterator", ITER_GROUP),
    ty("std.core.compare", ORDERED_GROUP),
    ty("std.core.compare", EQ_GROUP),
    ty("std.core.compare", HASHED_GROUP),
    ty("std.core.basic", TO_STR_GROUP),
    ty("std.core.comptime", COMPTIME_STRUCT),
    ty("std.core.comptime", COMPTIME_UNION),
    ty("std.core.comptime", COMPTIME_TUPLE),
    ty("std.core.comptime", COMPTIME_FN_TYPE),
    ty("std.core.comptime", COMPTIME_BASIC),
    ty("std.core.comptime", COMPTIME_GENERIC),
    ty("std.core.comptime", COMPTIME_OPAQUE),
    ty("std.core.comptime", COMPTIME_KIND),
    ty("std.core.comptime", COMPTIME_TYPE),
    ty("std.core.comptime", COMPTIME_LITERAL),
    ty("std.core.comptime", COMPTIME_VALUE),
    ty("std.core.comptime", COMPTIME_FIELD),
    ty("std.core.comptime", COMPTIME_ARM),
    ty("std.core.comptime", COMPTIME_INDEX),
    ty("std.core.actor", MAILBOX_TYPE),
    ty("std.core.actor", DEDICATED_QUALIFIER),
    ty("std.core.actor", FAULT_STRUCT),
    ty("std.core.actor", FAULTS_EFFECT),
    func("std.core.actor", POOL_FN),
    ty("std.core.actor", MESSAGE_TYPE),
    func("std.core.actor", MESSAGE_SEND_FN),
    ty("std.net", ACTOR_GROUP_EFFECT),
    ty("std.net", PROTOCOL_STRUCT),
    ty("std.args", ARGS_EFFECT),
    ty("std.args", HOST_ARGS_HANDLER),
    ty("std.heap", HEAP_QUALIFIER),
    ty("std.core.list", SORTED_QUALIFIER),
    ty("std.core.ref", DISJOINT_QUALIFIER),
    ty("std.core.list", LIST_TYPE),
    ty("std.core.deque", DEQUE_TYPE),
    ty("std.core.set", SET_TYPE),
    ty("std.core.map", MAP_TYPE),
    ty("std.core.sorted", SORTED_SET_TYPE),
    ty("std.core.sorted", SORTED_MAP_TYPE),
];

/// [union-variance] A std type implemented by `intrinsic` or host code, whose use of
/// its type parameters the compiler cannot read off a declaration: it says which
/// of them are **covariant** (a subset of a union passes where a wider subset of
/// the same ceiling is wanted, read-only; never under a `Mut`). Every other
/// type parameter of such a type is invariant: the default for what is not
/// derivable (`Reply<T>`, `Eff<E>`, `Message<E>`, `Dyn`, `Parker`, `HostIn`,
/// `HostOut`, an actor's address). A struct or union written in Salvo derives
/// its variances from its fields instead and is not listed.
///
/// A keyed container's identity arguments (`?hash`, `?eq`, `?cmp`) follow the
/// type parameters, are not covariant, and keep the element covariant only
/// while the type states none of its own: a subset hashes and compares as its
/// ceiling, so the identity the type carries must be that one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Covariant {
    /// The declaration, as in [`ALL`] (it is listed there).
    pub name: &'static str,
    /// How many type parameters the type has before its identity arguments.
    pub arity: usize,
    /// The type parameters (by position) that are covariant.
    pub covariant: &'static [usize],
}

/// Every [`Covariant`] type: the element of a list, deque, set or sorted set,
/// and the value (never the key) of a map or sorted map.
pub const COVARIANT: &[Covariant] = &[
    Covariant { name: LIST_TYPE, arity: 1, covariant: &[0] },
    Covariant { name: DEQUE_TYPE, arity: 1, covariant: &[0] },
    Covariant { name: SET_TYPE, arity: 1, covariant: &[0] },
    Covariant { name: SORTED_SET_TYPE, arity: 1, covariant: &[0] },
    Covariant { name: MAP_TYPE, arity: 2, covariant: &[1] },
    Covariant { name: SORTED_MAP_TYPE, arity: 2, covariant: &[1] },
];
