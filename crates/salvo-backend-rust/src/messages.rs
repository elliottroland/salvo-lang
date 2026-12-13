//! [diag-id] The text of every diagnostic the Rust backend reports, one
//! function per diagnostic, named after its id — the backend's own
//! `messages!`, beside salvo-syntax's (TESTS.md T2). A backend owns its
//! texts: an id here is an `rs-…` label, or a core label the code
//! implements; a core crate never names an `rs-…` one [backend-core-layers].
//!
//! A refusal leaves the backend as a line of text, so a site turns its
//! message into one with `salvo_syntax::messages::rendered`, which leads it
//! with the id under `-v`.

salvo_syntax::messages! {
    // ===== emitter =====

    // [actor-monitor-handler]
    /// A plain-effect spawn of a handler with several faces.
    actor_monitor_handler_several_plain_faces = "actor-monitor-handler:several-plain-faces" (handler: &dyn std::fmt::Display) => format!(
        "handler `{handler}` implements several plain effects, and a shared instance behind several faces is not \
         supported yet"
    );

    // [backend-companion]
    /// A companion file at the path of the file a module generates.
    backend_companion_collides_with_module = "backend-companion:collides-with-module" (path: &dyn std::fmt::Display, module: &dyn std::fmt::Display) => format!(
        "companion file `{path}` collides with the generated file of module `{module}`: a companion cannot \
         replace a module Salvo emits"
    );

    // [effect-member-generics]
    /// An effect member with generic parameters of its own, which a trait object cannot dispatch.
    effect_member_generics_no_dynamic_dispatch = "effect-member-generics:no-dynamic-dispatch" (member: &dyn std::fmt::Display) => format!(
        "effect member `{member}` has its own generic parameters, which the rust backend cannot dispatch \
         dynamically yet"
    );

    // [platform-intrinsic-fn]
    /// An intrinsic fn with no Rust lowering.
    platform_intrinsic_fn_no_rust_lowering = "platform-intrinsic-fn:no-rust-lowering" (name: &dyn std::fmt::Display) => format!(
        "intrinsic fn `{name}` has no rust lowering"
    );

    // [proj-anchor]
    /// An `in c` argument that is not a handle into the argument passed as `c`.
    proj_anchor_not_into_anchor = "proj-anchor:not-into-anchor" () =>
        "an `in c` argument that is not a projection into the argument passed as `c`";

    // [rs-actor]
    /// The IR met an addr instance whose type is not a named one.
    rs_actor_addr_non_effect_type = "rs-actor:addr-non-effect-type" () =>
        "an addr instance of a non-effect type";
    /// An addr instance of a type that is not an effect.
    rs_actor_addr_not_an_effect = "rs-actor:addr-not-an-effect" (effect: &dyn std::fmt::Display) => format!(
        "`{effect}` is not an effect, so an addr is not an instance of it"
    );
    /// A generic actor effect, which has no protocol yet.
    rs_actor_generic_protocol = "rs-actor:generic-protocol" (effect: &dyn std::fmt::Display) => format!(
        "effect `{effect}` is generic, which the rust backend cannot make an actor protocol of yet"
    );
    /// A `spawn … in group` in a program without std `net`.
    rs_actor_group_needs_net = "rs-actor:group-needs-net" () =>
        "`spawn … in group` needs std `net`";
    /// std's `ActorGroup` without the `join` member a group spawn sends.
    rs_actor_group_no_join = "rs-actor:group-no-join" () =>
        "`ActorGroup` has no `join` member";
    /// A `replyto` naming a member its handler does not have.
    rs_actor_replyto_no_member = "rs-actor:replyto-no-member" (member: &dyn std::fmt::Display) => format!(
        "`replyto {member}`: no such member"
    );
    /// A `replyto` outside a handler.
    rs_actor_replyto_outside_handler = "rs-actor:replyto-outside-handler" () =>
        "`replyto` outside a handler";
    /// A `replyto` whose task the IR does not declare.
    rs_actor_replyto_unknown_task = "rs-actor:replyto-unknown-task" () =>
        "`replyto` of an unknown task";
    /// A `@self` send outside an actor.
    rs_actor_self_send_outside_actor = "rs-actor:self-send-outside-actor" () =>
        "`@self` send outside an actor";
    /// A send through an effect the IR does not declare.
    rs_actor_send_unknown_interface = "rs-actor:send-unknown-interface" () =>
        "a send to an unknown interface";
    /// A spawn of a generic handler.
    rs_actor_spawn_generic_handler = "rs-actor:spawn-generic-handler" (handler: &dyn std::fmt::Display) => format!(
        "spawning generic handler `{handler}` is not supported yet"
    );
    /// A `spawn` of something whose type is not a named one.
    rs_actor_spawn_non_handler = "rs-actor:spawn-non-handler" () =>
        "`spawn` of something that is not a handler";
    /// A `spawn` of a handler the IR does not declare.
    rs_actor_spawn_unknown_handler = "rs-actor:spawn-unknown-handler" (handler: &dyn std::fmt::Display) => format!(
        "`spawn` of an unknown handler `{handler}`"
    );
    /// A task target without the parameter its answer arrives in.
    rs_actor_task_no_answer_param = "rs-actor:task-no-answer-param" () =>
        "a task target has no answer parameter";
    /// A `waitfor` whose binding is not a `Reply<T>`.
    rs_actor_waitfor_not_reply = "rs-actor:waitfor-not-reply" () =>
        "`waitfor` binds a `Reply<T>`";

    // [rs-actor-ir]
    /// An actor handler without the dispatch function the IR builder generates for a face.
    rs_actor_ir_no_dispatcher = "rs-actor-ir:no-dispatcher" (handler: &dyn std::fmt::Display, effect: &dyn std::fmt::Display) => format!(
        "handler `{handler}` has no dispatcher for `{effect}`"
    );
    /// An unpack of a type that is not one of the enums the IR builder generates.
    rs_actor_ir_unpack_non_enum = "rs-actor-ir:unpack-non-enum" () =>
        "an unpack of something that is not a generated enum";

    // [rs-intrinsic-handler]
    /// An intrinsic handler with no Rust lowering.
    rs_intrinsic_handler_no_lowering = "rs-intrinsic-handler:no-lowering" (handler: &dyn std::fmt::Display) => format!(
        "intrinsic handler `{handler}` has no rust lowering"
    );

    // [rs-ir]
    /// A call to a fn the IR does not declare.
    rs_ir_call_no_declaration = "rs-ir:call-no-declaration" (name: &dyn std::fmt::Display) => format!(
        "a call to `{name}`, which has no declaration in the IR"
    );
    /// A construction whose type is not a named one.
    rs_ir_construct_non_named = "rs-ir:construct-non-named" () =>
        "a construct of a non-named type";
    /// A handler whose face the IR does not declare.
    rs_ir_face_not_found = "rs-ir:face-not-found" (handler: &dyn std::fmt::Display, face: &dyn std::fmt::Display) => format!(
        "handler `{handler}`: face `{face}` not found"
    );
    /// A fn value whose type is not a fn type.
    rs_ir_fn_value_non_fn = "rs-ir:fn-value-non-fn" () =>
        "a fn value of a non-fn type";
    /// A handler call on a type the IR declares no handler for.
    rs_ir_handler_call_not_handler = "rs-ir:handler-call-not-handler" (name: &dyn std::fmt::Display) => format!(
        "a handler call on `{name}`, which is not a handler"
    );
    /// A handler call on something whose type is not a named one.
    rs_ir_handler_call_non_handler = "rs-ir:handler-call-non-handler" () =>
        "a handler call on something that is not a handler";
    /// A handler call of a member the IR does not declare.
    rs_ir_handler_call_unknown_member = "rs-ir:handler-call-unknown-member" () =>
        "a handler call of an unknown member";
    /// A handler constructed without one of its constructor parameters.
    rs_ir_handler_missing_param = "rs-ir:handler-missing-param" (handler: &dyn std::fmt::Display, param: &dyn std::fmt::Display) => format!(
        "handler `{handler}` constructed without `{param}`"
    );
    /// A handler without a body for a member of its face.
    rs_ir_handler_no_member = "rs-ir:handler-no-member" (handler: &dyn std::fmt::Display, member: &dyn std::fmt::Display) => format!(
        "handler `{handler}` has no member `{member}`"
    );
    /// A member call of a member the IR does not declare.
    rs_ir_unknown_member = "rs-ir:unknown-member" () =>
        "a member call to an unknown member";
    /// A value of a type no Rust spelling exists for.
    rs_ir_unrenderable_type = "rs-ir:unrenderable-type" (ty: &dyn std::fmt::Display) => format!(
        "a value of type `{ty}` reached rust code generation"
    );
    /// An IR node the builder left unsupported.
    rs_ir_unsupported_node = "rs-ir:unsupported-node" (what: &dyn std::fmt::Display) => format!(
        "unsupported IR node: {what}"
    );

    // [rs-iter-pass]
    /// A `for` over a type with no Rust iteration.
    rs_iter_pass_no_iteration = "rs-iter-pass:no-iteration" (subject: &dyn std::fmt::Display) => format!(
        "`for` over `{subject}`, which has no rust iteration"
    );

    // [rs-proj-held]
    /// A writable projection owned on some path where a position is wanted.
    rs_proj_held_position = "rs-proj-held:position" () =>
        "a writable projection that may own its value (`Mut T in (c | None)`) is used where a \
         position in `c` is wanted (answered by a function that answers a place, or kept \
         where only positions are): on rust its owned case is no place in `c`. Hold it in a \
         local or answer it from a function declared `-> Mut T in (c | None)`";
    /// A writable projection owned on some path in a shape rust does not hold.
    rs_proj_held_shape = "rs-proj-held:shape" (what: &str) => format!(
        "a writable projection that may own its value (`Mut T in (c | None)`) {what}: rust \
         holds one only in a local, or answers it from a function"
    );

    // [rs-proj-mixed]
    /// A read-only projection naming a local of the fn's own, answered.
    rs_proj_mixed_named_local = "rs-proj-mixed:named-local" () =>
        "a read-only projection that names a local of this function among its roots (`T in \
         (xs | d)`, a join that gave `d`) is answered where the answer may own its value: on \
         rust the borrow does not say which root it is in, so `d` cannot be moved into the \
         answer. Return the join itself (`return get(xs, i) ?: d`), or `copy(…)` it";

    // [rs-loc]
    /// A locator answering a handle into something other than its anchor.
    rs_loc_handle_outside_anchor = "rs-loc:handle-outside-anchor" () =>
        "a locator answers a handle into something other than its anchor";
    /// A lending callback called on something that is not a place.
    rs_loc_lending_callback_not_place = "rs-loc:lending-callback-not-place" () =>
        "a lending callback called on something that is not a place";
    /// A locator returning something other than a handle of its anchor.
    rs_loc_returns_non_anchor_handle = "rs-loc:returns-non-anchor-handle" () =>
        "a locator returns something other than a handle of its anchor";
    /// A local holding a position assigned whole.
    rs_loc_handle_rebound = "rs-loc:handle-rebound" () =>
        "a local holding a position in its container (a `get`, a locator's answer) is \
         assigned whole: on Rust it is re-pointed only when it is the one name for its position, \
         is not captured, and the new value is another position in the same container (a \
         walk's element, a handle); bind a new name, or keep the index and `get` the element \
         at the end";

    // [rs-place]
    /// A locator the calls render over `Placed` whose declaration cannot
    /// take the bound (its path is not one index, or the variable is not
    /// among its type parameters).
    rs_place_declaration = "rs-place:declaration" (callee: &str) => format!(
        "internal error: the calls of `{callee}` pass a `Placed` marker, but its declaration cannot take the bound (its place is not one index into its parameter)"
    );

    // [rs-mixed]
    /// A spawn of a mixed handler that is not its construction.
    rs_mixed_spawn_no_construction = "rs-mixed:spawn-no-construction" () =>
        "`spawn` of a mixed handler needs its construction";
    /// A handler implementing actor and plain effects in a shape the mixed lowering does not cover.
    rs_mixed_unrendered = "rs-mixed:unrendered" (handler: &dyn std::fmt::Display) => format!(
        "handler `{handler}` mixes actor and plain effects, which the rust backend does not render"
    );

    // [rs-mod-use]
    /// A module-level `use` whose IR has no binding.
    rs_mod_use_no_binding = "rs-mod-use:no-binding" () =>
        "a module-level `use` with no binding";

    // [rs-mut-arg-hoist]
    /// A read of mutable data an argument after it mutates; `at` is where.
    rs_mut_arg_hoist_read_then_mutated = "rs-mut-arg-hoist:read-then-mutated" (place: &dyn std::fmt::Display, at: &dyn std::fmt::Display) => format!(
        "cannot lower this call: `{place}` is read here while a later argument mutates it, and it is mutable data \
         — a copy would be a snapshot on one backend and a live handle on the other, so the program has to \
         choose: `copy({place})` for the snapshot, or give the mutating call its own statement first (at {at})"
    );
    // [rs-callback-as-is]
    /// A callback writing a `Mut` element its slot `(x: T)` lends read-only.
    rs_callback_as_is_owned_element = "rs-callback-as-is:owned-element" () => format!(
        "cannot lower this callback on Rust: it writes through its argument, a `Mut` value the generic \
         function hands a callback written `(x: T)` and lends read-only (`&`): a `Mut` element of the list \
         it walks, or a value it was given, so no `&mut` reaches it (the Kotlin backend runs it). Walk the \
         list itself (`for p in squad {{ … }}`), pass a list of its positions (`filter(squad, …)`), whose \
         callback writes the place, or declare the callback `(x: Mut T)`"
    );
    // [rs-mut-field]
    /// A write into a `Mut` field through a local bound as a shared borrow.
    rs_mut_field_shared_borrow = "rs-mut-field:shared-borrow" (local: &dyn std::fmt::Display) => format!(
        "cannot lower this write on Rust: `{local}` is a read-only borrow (an element a lookup found, the \
         arm of an optional parameter, or a handler member's parameter), and the `Mut` field written \
         through it cannot be reached mutably from there; write through what it was bound from (a `for` \
         over the list, or the place itself)"
    );

    /// A union arm built from a place holding `Mut`, which would be a copy.
    rs_mut_field_copied_union = "rs-mut-field:copied-union" (place: &dyn std::fmt::Display) => format!(
        "cannot lower this union on Rust: its arm is built from `{place}`, which holds `Mut` (itself or its \
         elements), and on Rust the arm would be a copy of it: a write through the union would not reach \
         `{place}`, nor one through `{place}` the union. Build the arm's value in place, pass the union \
         straight to the parameter that takes it, or `copy(…)` the place for a value of its own"
    );

    /// A binding of a place holding a `Mut` field, which would be a copy.
    rs_mut_field_copied_binding = "rs-mut-field:copied-binding" (local: &dyn std::fmt::Display) => format!(
        "cannot lower this binding on Rust: `{local}` holds a `Mut` field, and here it cannot be bound as the \
         place it reads (it is captured, consumed or reassigned, or reads more than one place); a copy would \
         not see a write into the field through the place, nor the place one through `{local}`. Read the \
         place itself, or bind `copy(…)` for a value of its own"
    );

    /// A local bound as the place it reads, lent mutably, while the place is
    /// used again before the local's last use.
    rs_mut_field_aliased = "rs-mut-field:aliased" (local: &dyn std::fmt::Display, root: &dyn std::fmt::Display) => format!(
        "cannot lower this on Rust: `{local}` is `{root}` itself, lent mutably because a `Mut` field is written \
         through it, and `{root}` is used again while `{local}` is still in use; Rust cannot reach one value \
         through two names at once. Use one name for both, or finish with `{local}` first"
    );

    /// A read-only borrow of a place still in use while a `Mut` field of the
    /// place is written.
    rs_mut_field_borrow_live = "rs-mut-field:borrow-live" (local: &dyn std::fmt::Display, root: &dyn std::fmt::Display) => format!(
        "cannot lower this on Rust: `{local}` borrows from `{root}`, and a `Mut` field of `{root}` is written \
         while `{local}` is still in use; Rust cannot write a value it has lent. Read what you need from \
         `{local}` before the write, or bind `copy(…)` for a value of its own"
    );

    /// A fn that writes a `Mut` field of a parameter, taken as a value of a
    /// fn type whose parameter is read-only.
    rs_mut_field_fn_value = "rs-mut-field:fn-value" (name: &dyn std::fmt::Display) => format!(
        "cannot lower this fn value on Rust: `{name}` writes a `Mut` field of a parameter, so it takes that \
         parameter mutably, and the fn type it is given as takes it read-only; pass a lambda that calls \
         `{name}` on a value it can write, or give the fn type's parameter `Mut`"
    );

    /// A kept closure capturing a value holding a `Mut` field the fn writes
    /// into.
    rs_mut_field_kept_closure = "rs-mut-field:kept-closure" (local: &dyn std::fmt::Display) => format!(
        "cannot lower this closure on Rust: it is kept past this statement, so it holds a copy of `{local}`, \
         and a `Mut` field of `{local}` is written in place in this fn (in the closure or out of it), which \
         would change one of the two only. Write the field outside the closure and give the closure what it \
         reads, or run the closure where it is made"
    );

    /// One place lent mutably to two parameters of one call.
    rs_mut_arg_hoist_lent_mut_twice = "rs-mut-arg-hoist:lent-mut-twice" (place: &dyn std::fmt::Display) => format!(
        "cannot lower this call on Rust: `{place}` is given to two parameters that may write it, and Rust \
         cannot lend one place mutably twice; pass `copy({place})` to one of them, or make two calls"
    );

    // [rs-narrow-mut]
    /// A mutable use whose value is a temporary of its own expression.
    rs_narrow_mut_mutable_temporary = "rs-narrow-mut:mutable-temporary" () =>
        "cannot lower this mutable use: the value it would mutate is a temporary of its own expression";
    /// A mutation through the union arm of a read-only root.
    rs_narrow_mut_read_only_arm = "rs-narrow-mut:read-only-arm" (root: &dyn std::fmt::Display) => format!(
        "`{root}` is read-only here, so a `Mut` value cannot be mutated through its union arm: the arm's `Mut` \
         is a claim about the arm, not about `{root}`, so this frame received it borrowed. Take the payload as \
         its own parameter (`Mut List<T>`) and check the arm at the call site."
    );
    /// An `is` binding both reassigned and written through.
    rs_narrow_mut_reassigned_alias = "rs-narrow-mut:reassigned-alias" (name: &dyn std::fmt::Display) => format!(
        "cannot lower `{name}`: the binding is both reassigned and written through (a field assignment, or a \
         `Mut` use), and Rust holds it either as its own copy or as a borrow of the value it narrows, not both. \
         Bind a new name for the reassigned value."
    );
    /// A union narrowed to several of its arms, written through, that cannot
    /// be held as borrows of the storage.
    rs_narrow_mut_sub_union = "rs-narrow-mut:sub-union" (name: &dyn std::fmt::Display) => format!(
        "cannot lower `{name}` on Rust: it narrows a union to several of its arms and is written through, but \
         it cannot be held as a borrow of the value it narrows (an arm is a fn, a nested union or a type \
         variable, or a closure captures it), and a copy would leave the writes behind. Narrow to one arm at \
         a time."
    );

    // [rs-union-enum]
    /// A value that is not an enum with `Mut` arms, lent mutably as one whole.
    rs_union_enum_mut_copy = "rs-union-enum:mut-copy" (from: &dyn std::fmt::Display, to: &dyn std::fmt::Display) => format!(
        "cannot lend a `{from}` as a writable `{to}` on Rust: the enum is lent whole here, so the value would \
         be lent as a copy of it and the writes left behind. Pass the `{to}` itself, or narrow to one arm"
    );

    // [rs-union-recursive]
    /// An arm of a recursive enum, boxed, read or built where the emitter does not
    /// box or unbox it yet.
    rs_union_recursive_not_yet = "rs-union-recursive:not-yet" (union: &dyn std::fmt::Display, tag: &dyn std::fmt::Display) => format!(
        "cannot lower this use of the `{tag}` arm of the recursive union `{union}` on Rust yet: the arm holds its \
         payload boxed, and this conversion of a union does not unbox it. Narrow the value to the arm first"
    );

    // [rs-opt-borrow]
    /// A union of borrows with no arm map onto the target union.
    rs_opt_borrow_cannot_lend = "rs-opt-borrow:cannot-lend" (from: &dyn std::fmt::Display, to: &dyn std::fmt::Display) => format!(
        "cannot lend a `{from}` as a `{to}`"
    );
    /// A union of `&mut` borrows needed as the owned union it borrows from.
    rs_opt_borrow_mut_copy = "rs-opt-borrow:mut-copy" (name: &dyn std::fmt::Display) => format!(
        "cannot lower this use of `{name}` on Rust: `{name}` holds its `Mut` arms as borrows of the value it \
         came from (a kept parameter, or a union narrowed to several arms), and this position needs the owned \
         union, which would be a copy that writes do not reach. Pass it where a `Mut` union of the same arms is \
         kept, or narrow it to one arm."
    );

    // [rs-lent]
    /// A kept closure capturing a union holding lent arms beside a plain
    /// borrow: no `Own` makes the closure's own copy of it.
    rs_lent_kept_capture = "rs-lent:kept-capture" (name: &dyn std::fmt::Display) => format!(
        "cannot lower this closure on Rust: it is kept past the call, so it owns a copy of what it captures, \
         and `{name}` holds a generic value lent beside a plain borrow, which the backend cannot copy arm by \
         arm yet (the Kotlin backend runs it). Narrow `{name}` first, or capture a `copy` of it."
    );
    /// A call answering a lent result (`-> T in ?r`) at a binding that carries
    /// `Mut`, used where an owned value is wanted.
    rs_lent_mut_result = "rs-lent:mut-result" (callee: &dyn std::fmt::Display, ty: &dyn std::fmt::Display) => format!(
        "cannot lower this call on Rust: `{callee}` answers a value it was lent, here a `{ty}`, and it is \
         used where an owned value is wanted, so Rust would copy it, and a write through the copy or to the \
         value it came from would miss the other (the Kotlin backend shares it). Use the answer where it \
         is only read, or take a `copy` of it."
    );
    /// A local holding a lent result as a borrow of the call's arguments,
    /// one of which is written while the local is still read.
    rs_lent_written_source = "rs-lent:written-source" (local: &dyn std::fmt::Display, callee: &dyn std::fmt::Display, source: &dyn std::fmt::Display) => format!(
        "cannot lower this binding on Rust: `{local}` holds what `{callee}` answers, a value it was lent, \
         which Rust holds as a borrow of `{source}`, and `{source}` is written while `{local}` is still \
         read (the Kotlin backend shares the value, so the read sees the write). Read `{local}` before \
         writing `{source}`, or take a `copy` of the answer."
    );
    /// A call of a fn answering a lent result whose binding of the result's
    /// variable is not known.
    rs_lent_result_binding = "rs-lent:result-binding" (callee: &dyn std::fmt::Display) => format!(
        "cannot lower this call on Rust: `{callee}` answers a value it was lent, and the backend cannot tell \
         what this call binds its type to, so it cannot spell the answer (the Kotlin backend runs it). Name \
         the type arguments at the call."
    );
    /// A writable run of a list (`slice(xs, a, b)` of a `Mut` list) bound to
    /// a type variable the callee does not hold only lent.
    rs_lent_writable_run = "rs-lent:writable-run" (callee: &dyn std::fmt::Display, var: &dyn std::fmt::Display) => format!(
        "cannot lower this call on Rust: it binds `{var}` of `{callee}` to a writable run of a list, which \
         Rust lends as the run where it stands (`&mut [T]`), and `{callee}` holds a `{var}` other than lent \
         (takes or answers one by value, or holds it in another type), which would need an owned array \
         (the Kotlin backend runs it). Have `{callee}` take `{var}` only as a kept or `Mut` parameter, \
         itself or in a fn type's parameters."
    );

    // [rs-view]
    /// A writable view (a struct holding a `Mut … in d` field) in a
    /// shape or a use the backend does not render as positions.
    rs_view_unsupported = "rs-view:unsupported" (what: &str) => format!(
        "this is {what}, which the Rust backend cannot render as a writable view's positions yet (the Kotlin backend runs it)"
    );

    // [rs-iter-place]
    /// A writable element an iterator hands out, on Rust.
    /// A walk of writable places handed to a generic fn in a shape the
    /// wrapper cannot render.
    rs_iter_place_call = "rs-iter-place:call" (callee: &str, why: &str) => format!(
        "a walk of writable places is handed to `{callee}`, whose callback writes its elements, but `{callee}` {why}; the Rust backend cannot render that yet (the Kotlin backend runs it). Walk the list with `for` and write each element"
    );
    rs_iter_place_unsupported = "rs-iter-place:unsupported" () => format!(
        "this iterator hands out writable places, and the Rust backend's iterators hold a borrow of what they walk rather than positions in it, so it cannot write through them yet (the Kotlin backend runs it). Walk the list itself (`for p in squad`), or use `get(squad, i)` by index"
    );

    // [rs-row-grow]
    /// A grown row met inside a generic body, where its members cannot be told apart.
    rs_row_grow_open = "rs-row-grow:open" (ty: &str) => format!(
        "`{ty}` is a row that grows (`...E | Member`) inside a generic function, where `E` is not known; the Rust backend holds a grown row nested until a call with known members rebuilds it, so it cannot test or return it here yet (the Kotlin backend runs it). Call the growing function where the row's members are written"
    );

    /// A grown row below the top of a result type.
    rs_row_grow_nested = "rs-row-grow:nested" (ty: &str) => format!(
        "`{ty}` holds a row that grows (`...E | Member`) inside another type; the Rust backend rebuilds a grown row only where it is the call's own result (the Kotlin backend runs it). Return the grown union itself"
    );

    // [rs-root-bundle]
    /// A use of the root bundle the backend does not render.
    rs_root_bundle_unsupported = "rs-root-bundle:unsupported" (what: &str) => format!(
        "{what}; the Rust backend passes a generic fn's roots as hidden parameters and cannot render this use of them yet (the Kotlin backend runs it)"
    );

    // [rs-slot-root]
    /// A list of owned values given to a list parameter over projections
    /// of a concrete type (`xs: List<Fighter in ?r>`).
    rs_slot_root_concrete_element = "rs-slot-root:concrete-element" (callee: &str, param: &str) => format!(
        "this gives `{callee}`'s `{param}`, a list of projections of a concrete type (`List<Fighter in ?r>`), a list of owned values: the Rust backend renders that parameter as a list of borrows, which an owned list is not, and cannot render it yet (the Kotlin backend runs it). Make `{callee}` generic over the element (`List<T in ?r>`), or pass a list `filter` answered"
    );
    /// A bare `T` beside a top-level slot that needs the element.
    rs_slot_root_element = "rs-slot-root:element" (callee: &str, var: &str) => format!(
        "`{callee}` takes its `{var}` both under a root slot (`{var} in ?r`) and bare, and this call needs the bare one as an element of its own (consumed, answered or kept, or beside a place written through), while the Rust backend holds `{var}` as the projection the slot is given, a borrow or a position, so it cannot render it (the Kotlin backend runs it). `copy(…)` the projection, or take the bare value as a parameter of another type"
    );
    /// A position at a top-level slot the backend does not hold as one.
    rs_slot_root_position = "rs-slot-root:position" (callee: &str) => format!(
        "`{callee}` is handed places written through here (its result, or a `Mut` parameter or callback over its type parameter), which the Rust backend passes as positions in one container, but it cannot here: an argument is not held as a position (an element taken with `?:` and a default, say), the result is not bound by `let`, or a fn value over the type parameter is given (the Kotlin backend runs it). Take the element with `get(…)` and test it with `is` (or end its `?:` with `return`), and bind the result to a name"
    );
    /// One slot group of a call needs two different roots.
    rs_slot_root_two_roots = "rs-slot-root:two-roots" (callee: &str) => format!(
        "this call hands `{callee}` positions in two different containers under one group of its root slots, and the Rust backend passes one root per group, so it cannot render it (the Kotlin backend runs it). Pass lists whose places are in one container"
    );
    /// Two slot groups of a call need one root, one of them writably.
    rs_slot_root_shared = "rs-slot-root:shared" (callee: &str) => format!(
        "this call hands `{callee}` positions in one container under two of its root slots, and writes through one of them; the Rust backend passes each slot its own root, and two borrows of one container where one writes are refused by rustc, so it cannot render it (the Kotlin backend runs it). Pass one list of the places, or lists in different containers"
    );

    // [rs-mixed-arg]
    /// A slot bound arm by arm over a mixed union, at a call the backend
    /// cannot hold it in.
    rs_mixed_arg_arms = "rs-mixed-arg:arms" (callee: &str, var: &str, why: &str) => format!(
        "this call binds `{callee}`'s `{var}` arm by arm over a union of projections and owned values, and {why}; the Rust backend holds `{var}` as the union there, so it cannot render it (the Kotlin backend runs it). Pass a value of the union's type, or `copy(…)` it"
    );

    // [rs-proj-position]
    /// A read that stands only by per-position poisoning: the value holds
    /// borrows of several roots, and Rust renders them with one lifetime.
    rs_proj_position_unsupported = "rs-proj-position:unsupported" (name: &str) => format!(
        "fn `{name}` reads a value after a change to one of the roots it holds borrows of, at a position (or an arm) that root does not reach; the Rust backend holds such a value as positions only where it is a local made by a pick over a list or a tuple of such picks, so it cannot be read there yet (the Kotlin backend runs it). Read what you need out of the value before the change into a variable of its own with `copy(...)`, or make the change after the last read"
    );

    // [rs-loop-temp]
    /// A temporary a loop's value block borrows, in a loop that keeps a
    /// borrow in a local from outside it.
    rs_loop_temp_loop_owner = "rs-loop-temp:loop-owner" () =>
        "this borrows a temporary inside a loop that gives a local from outside the loop a projection; the Rust backend keeps such a temporary in one variable of the function, which the next turn replaces while the outer local may still borrow it (the Kotlin backend runs it). Bind the temporary with `let` before the loop, or copy what the outer local keeps";

    // [rs-proj-partial]
    /// A value held as positions used in a way the backend does not render.
    rs_proj_partial_unsupported = "rs-proj-partial:unsupported" (what: &str) => format!(
        "this is {what}, which the Rust backend cannot render yet for a value it holds as positions (the Kotlin backend runs it)"
    );

    // [rs-proj-generic]
    /// A projection rendered `&str` given to a generic `T in _` field at
    /// `T = Str`, which is a `&String`.
    rs_proj_generic_str_field = "rs-proj-generic:str-field" (field: &str) => format!(
        "this gives the field `{field}` (a `T in _` at `T = Str`) a string projection that is not a list's element, which the Rust backend cannot render yet (the Kotlin backend runs it); `copy` it into a struct whose field is `Str`, or bind the element with `for`"
    );

    /// A computed Copy scalar given to a generic `T in _` field, which is a
    /// `&T`.
    rs_proj_generic_scalar_field = "rs-proj-generic:scalar-field" (field: &str) => format!(
        "this gives the field `{field}` (a `T in _` at a scalar type) a computed value or a local of this body, which the Rust backend holds as a borrow the struct could outlive, so it cannot render it yet (the Kotlin backend runs it); give it a literal, a parameter's place or an element picked out of a list, or use a struct whose field is the scalar type"
    );

    // [rs-fn-field]
    /// A closure kept past the call (an `Arc<dyn Fn>`, owning clones of
    /// its captures) that assigns a local of the enclosing body.
    rs_fn_field_writes_capture = "rs-fn-field:writes-capture" (local: &str) => format!(
        "this lambda is kept past the call and assigns `{local}`, a local of the enclosing body: the Rust backend keeps such a closure as a shared `Fn` owning copies of what it captures, so the write could not reach `{local}`, and it cannot render it yet (the Kotlin backend runs it). Keep the state in a `Mut` struct the lambda is given, or pass the lambda where it is only called during the call"
    );

    /// A closure built in a fn generic over its callbacks, handed to a kept
    /// callback of a callee that calls that fn back.
    rs_fn_field_recursive_callback = "rs-fn-field:recursive-callback" (callee: &str, caller: &str) => format!(
        "this fn value is handed to `{callee}` as a closure built here; `{callee}` keeps its callbacks and calls `{caller}` back: the Rust backend takes kept callbacks as type parameters (`impl Fn`), and a closure built in `{caller}` has a type of `{caller}`'s own, so each round of the cycle instantiates the pair at a new closure type and rustc stops at its recursion limit. It cannot render it yet (the Kotlin backend runs it). Hand on a callback `{caller}` was given instead, or break the cycle"
    );

    // [rs-handle]
    /// A `use` of a handler instantiated at the enclosing fn's type
    /// variable.
    rs_handle_generic_use = "rs-handle:generic-use" (handler: &str, var: &str) => format!(
        "this `use` instantiates `{handler}` at `{var}`, a type variable of the enclosing fn: the Rust backend shares a handler across threads, so its type arguments must be `Send + Sync + 'static`, which `{var}` is not known to be (it may be a borrow of the caller's places), and it cannot render it yet (the Kotlin backend runs it). Use the handler in the caller, at a concrete type"
    );

    // [rs-pos-list]
    /// A list of positions used where the backend cannot resolve it.
    rs_pos_list_unsupported = "rs-pos-list:unsupported" (where_: &str) => format!(
        "a list of writable projections (`List<Mut X in xs>`) is {where_}, which the Rust backend cannot render yet: it renders one answered by `filter`, walked by a `for`, measured by `size`, read by `get`, and passed to a list-of-places parameter or a generic over `List<T in ?root>`; bind an element in the `for` to pass it on, or `copy` the elements for a list of your own"
    );

    // [rs-generic-proj]
    /// A type variable no slot is written over, bound to a projection or a
    /// type with roots, in a shape the Rust rendering of such a call (a
    /// position or the caller's borrow) does not cover: among them a callee
    /// that may keep a fn value over it or a closure over what it consumes
    /// past the call (a closure kept is `'static`).
    rs_generic_proj_shape = "rs-generic-proj:shape" (callee: &str, var: &str, ty: &str, why: &str) => format!(
        "`{callee}`'s `{var}` is bound to `{ty}`, which reaches the caller's places, and {why}: the Rust backend cannot render that yet (the Kotlin backend runs it). `copy(…)` the value, or write a slot over `{var}` in `{callee}`'s signature (`{var} in ?r`, `{var}(?r)` for a view)"
    );

    // [rs-host-abi]
    /// A host signature holding projections of a concrete type inside a
    /// parameter's type (`xs: List<Player in ?r>`).
    rs_host_abi_concrete_element = "rs-host-abi:concrete-element" (what: &str, param: &str) => format!(
        "{what} takes projections of a concrete type inside `{param}` (`List<Player in ?r>`), which the Rust backend cannot hand its host code yet: the elements would be borrows over an owned list and positions over places, two ABIs for one host fn (the Kotlin backend runs it). Make the fn generic over the element (`List<T>`) with a callback that reads it, take plain values, or write it in Salvo"
    );
    /// A type variable of std's runtime, bound `Send + 'static` for its
    /// host, bound to a borrow.
    rs_host_abi_static = "rs-host-abi:static" (callee: &str, var: &str, ty: &str) => format!(
        "`{callee}`'s `{var}` is bound to `{ty}`, a borrow of the caller's places, but std's runtime holds it across threads, so `{callee}`'s Rust host takes it `Send + 'static` and a borrow cannot cross (the Kotlin backend runs it): `copy(…)` the value first"
    );

    /// A type variable no slot is written over, held as positions by one
    /// argument (or written) and as a borrow by another.
    rs_generic_proj_two_reps = "rs-generic-proj:two-reps" (callee: &str, var: &str) => format!(
        "`{callee}`'s `{var}` is bound to a projection that this call holds as positions in one argument (or that `{callee}` writes) and as a borrow in another, and the Rust backend holds one `{var}` one way only (the Kotlin backend runs it): pass the borrowed value as a handle, or `copy(…)` it"
    );

    // [rs-canbe-proj]
    /// A list of positions handed to a generic whose type variable stands
    /// beside a root slot (`List<T in ?root>`), which would hold its
    /// elements where their root cannot follow.
    rs_canbe_proj_unsupported = "rs-canbe-proj:unsupported" (callee: &str, why: &str) => format!(
        "a list of writable projections is passed to `{callee}`, which {why}; the Rust backend cannot render that yet (the Kotlin backend runs it): walk the list with `for` and pass each element on"
    );
    /// An element of a read-only list of a type parameter handed to a writing position.
    rs_canbe_proj_elem_written = "rs-canbe-proj:elem-written" (list: &str) => format!(
        "an element of `{list}`, a list of a type parameter, is handed to a position that writes through it (a `Mut` callback parameter, say), and `{list}` is not `Mut`: the Rust backend lends such a list's elements `&mut`, which a read-only list cannot (the Kotlin backend runs it). Declare it `Mut List<T>`"
    );

    // [rs-path]
    /// A name bound to an element, written through and also rebound or captured.
    rs_path_element_rebound = "rs-path:element-rebound" (name: &dyn std::fmt::Display) => format!(
        "`{name}` names an element that is written through, and is also reassigned or captured by a lambda, which the Rust backend cannot render yet: bind the element in a separate name"
    );
    /// A handle into a generic container where another path type is expected.
    rs_path_generic_where_other_expected = "rs-path:generic-where-other-expected" () =>
        "a handle into a generic container where another path type is expected";
    /// A handle into a container that is a type parameter.
    rs_path_generic_container = "rs-path:generic-container" (container: &dyn std::fmt::Display) => format!(
        "a handle into the generic container `{container}` has no path on the Rust backend yet"
    );
    /// A handle type whose `ref` names no container.
    rs_path_handle_names_no_container = "rs-path:handle-names-no-container" (handle: &dyn std::fmt::Display) => format!(
        "internal: the handle type `{handle}` names no container"
    );
    /// A lending effect member called on something that is not a place.
    rs_path_lending_member_not_place = "rs-path:lending-member-not-place" () =>
        "a lending effect member called on something that is not a place";
    /// A locator rendered without its path type.
    rs_path_locator_no_path_type = "rs-path:locator-no-path-type" () =>
        "internal: a locator with no path type";
    /// Two live handles where one contains the other.
    rs_path_nested_live_handles = "rs-path:nested-live-handles" () =>
        "two live handles where one contains the other";
    /// No storage of a container holds the element type.
    rs_path_no_storage_holds = "rs-path:no-storage-holds" (container: &dyn std::fmt::Display, element: &dyn std::fmt::Display) => format!(
        "no storage of `{container}` holds a `{element}`"
    );
    /// A path type with several shapes not declared ahead of its use.
    rs_path_not_declared_ahead = "rs-path:not-declared-ahead" (container: &dyn std::fmt::Display, element: &dyn std::fmt::Display) => format!(
        "internal: the path type of `{container}` to `{element}` was not declared ahead"
    );
    /// A field of an optional handle read before the handle was tested.
    rs_path_optional_handle_untested = "rs-path:optional-handle-untested" () =>
        "a field of an optional handle read before it was tested";
    /// A locator answering a map's key place at its declaration, called
    /// where the instantiated map's value holds a place of the key's type:
    /// the caller would read the slot as the value's.
    rs_path_key_place = "rs-path:key-place" (callee: &str, container: &dyn std::fmt::Display, element: &dyn std::fmt::Display) => format!(
        "`{callee}` answers a key's place in its map, and here the map is `{container}`, whose values hold a `{element}` too, so the Rust backend would read the answer as a value's place (the Kotlin backend runs it): have the host answer the key itself (`-> K?`), or take a map whose values hold no `{element}`"
    );
    /// A handle whose path is not one its container's type allows.
    rs_path_path_not_allowed = "rs-path:path-not-allowed" () =>
        "a handle whose path is not one its container's type allows";
    /// Two handles whose paths differ in kind.
    rs_path_paths_differ_in_kind = "rs-path:paths-differ-in-kind" () =>
        "two handles whose paths differ in kind";
    /// A container holding more of itself, whose handles have unbounded paths.
    rs_path_recursive_container = "rs-path:recursive-container" (container: &dyn std::fmt::Display) => format!(
        "`{container}` contains itself, so its handles have no finite path yet"
    );

    // [rs-platform-check]
    /// A platform check naming a qualifier its module does not declare.
    rs_platform_check_qualifier_not_found = "rs-platform-check:qualifier-not-found" (qualifier: &dyn std::fmt::Display, module: &dyn std::fmt::Display) => format!(
        "internal: qualifier `{qualifier}` of module `{module}` not found"
    );

    // [rs-derived-names]
    /// A type named like a host trait of an effect of its module.
    rs_derived_names_platform_trait = "rs-derived-names:platform-trait" (ty: &dyn std::fmt::Display, effect: &dyn std::fmt::Display) => format!(
        "`{ty}` is the name of the trait Rust generates for the host to implement effect `{effect}`'s \
         platform handlers, in the same module: rename the type"
    );

    // [rs-platform-factory]
    /// A union's factories named like a type of its module.
    rs_platform_factory_named_like_type = "rs-platform-factory:named-like-type" (target: &dyn std::fmt::Display) => format!(
        "the factories of `{target}` would be named like the type `{target}`: rename one"
    );

    // [rs-platform-handler]
    /// A platform handler whose effect is not a declared one (the skeleton).
    rs_platform_handler_effect_not_declared = "rs-platform-handler:effect-not-declared" (handler: &dyn std::fmt::Display, effect: &dyn std::fmt::Display) => format!(
        "platform handler `{handler}` implements `{effect}`, which is not a declared effect"
    );

    // [rs-wire]
    /// A `protocol<E>` of an effect without a wire form.
    rs_wire_protocol_no_wire_form = "rs-wire:protocol-no-wire-form" () =>
        "`protocol<E>`: `E` has no wire form, so it cannot be a group's protocol";
    /// A positional union on the wire with a member that is a whole union of one arm.
    rs_wire_positional_member = "rs-wire:positional-member" (ty: &dyn std::fmt::Display, member: &dyn std::fmt::Display) => format!(
        "`{ty}` crosses the wire as a positional union, which names a member by its payload's type, so `{member}` would be \
         written as its payload and read back as whichever member shares it; the rust backend refuses it"
    );

    // [runtime-sched]
    /// A program using actors whose runtime module was not reached.
    runtime_sched_runtime_not_reached = "runtime-sched:runtime-not-reached" () =>
        "internal: this program uses actors but the runtime module (`std/runtime.sv`) was not reached";

    // [throw]
    /// A throw with neither a `try` nor a throwing fn to leave to.
    throw_outside_try = "throw:outside-try" () =>
        "a throw outside a `try` in a fn that does not throw";

    // ===== build =====

    // [rs-cargo]
    /// Crates declared, but the Cargo manifest was not written.
    rs_cargo_manifest_missing = "rs-cargo:manifest-missing" (path: &dyn std::fmt::Display) => format!(
        "crates are declared but `{path}` was not written"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// [diag-id] Every message's function is named after its id, and every id
    /// is well formed.
    #[test]
    fn every_message_is_named_after_its_id() {
        for (name, id) in ALL {
            assert!(salvo_syntax::messages::id_well_formed(id), "`{id}` is not `label:name`");
            assert!(salvo_syntax::messages::name_matches_id(name, id), "`{name}` is not named after `{id}`");
        }
    }
}
