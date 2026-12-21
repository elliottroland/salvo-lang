//! [diag-id] The text of every diagnostic the Kotlin backend reports, one
//! function per diagnostic, named after its id — the backend's own
//! `messages!`, beside salvo-syntax's (TESTS.md T2). A backend owns its
//! texts: an id here is a `kt-…` label, or a core label the code implements;
//! a core crate never names a `kt-…` one [backend-core-layers].
//!
//! A refusal leaves the backend as a line of text, so a site turns its
//! message into one with `salvo_syntax::messages::rendered`, which leads it
//! with the id under `-v`.

salvo_syntax::messages! {
    // ===== emitter =====

    // [backend-companion]
    /// A companion file at the path of a file the backend generates.
    backend_companion_collides_with_generated = "backend-companion:collides-with-generated" (path: &dyn std::fmt::Display) => format!(
        "companion file `{path}` collides with a generated file"
    );

    // [kt-throw-generic]
    /// A call to a function that throws a type parameter, whose type arguments the IR does not hold.
    kt_throw_generic_unbound = "kt-throw-generic:unbound" (callee: &dyn std::fmt::Display) => format!(
        "`{callee}` throws a message of a type parameter, and this call's type arguments are not \
         known: its signal cannot be tagged with the type it throws"
    );

    /// A call to a function whose thrown message holds a type parameter without being it.
    kt_throw_generic_holds = "kt-throw-generic:holds" (callee: &dyn std::fmt::Display, message: &dyn std::fmt::Display) => format!(
        "`{callee}` throws `{message}`, a message that holds a type parameter: its signal cannot \
         be tagged with the type a call binds on Kotlin yet; throw the parameter itself"
    );
    /// A function that throws a type parameter, taken as a fn value.
    kt_throw_generic_value = "kt-throw-generic:value" (callee: &dyn std::fmt::Display) => format!(
        "`{callee}` throws a message of a type parameter, so it cannot be a fn value on Kotlin yet: \
         its signal is tagged with the parameter, which only a call re-tags; pass a lambda that calls it"
    );

    // [kt-actor]
    /// The IR met an addr instance whose type is not a named one.
    kt_actor_addr_non_effect_type = "kt-actor:addr-non-effect-type" () =>
        "an addr instance of a non-effect type";
    /// An addr instance of a type that is not an effect.
    kt_actor_addr_not_an_effect = "kt-actor:addr-not-an-effect" (effect: &dyn std::fmt::Display) => format!(
        "`{effect}` is not an effect, so an addr is not an instance of it"
    );
    /// An actor effect generic over values, which has no protocol yet.
    kt_actor_generic_protocol = "kt-actor:generic-protocol" (effect: &dyn std::fmt::Display) => format!(
        "actor effect `{effect}` is generic over values, which the IR emitter cannot make a protocol of yet"
    );
    /// A `spawn … in group` in a program without std `net`.
    kt_actor_group_needs_net = "kt-actor:group-needs-net" () =>
        "`spawn … in group` needs std `net`";
    /// std's `ActorGroup` without the `join` member a group spawn sends.
    kt_actor_group_no_join = "kt-actor:group-no-join" () =>
        "`ActorGroup` has no `join` member";
    /// A `replyto` outside a handler.
    kt_actor_replyto_outside_handler = "kt-actor:replyto-outside-handler" () =>
        "`replyto` outside a handler";
    /// A `replyto` whose task the IR does not declare.
    kt_actor_replyto_unknown_task = "kt-actor:replyto-unknown-task" () =>
        "`replyto` of an unknown task";
    /// A `self.` send outside an actor.
    kt_actor_self_send_outside_actor = "kt-actor:self-send-outside-actor" () =>
        "`self.` send outside an actor";
    /// A self-send whose enclosing handler the IR does not declare.
    kt_actor_self_send_no_impl = "kt-actor:self-send-no-impl" (handler: &dyn std::fmt::Display) => format!(
        "internal: no impl `{handler}` for a self-send"
    );
    /// A send through an effect the IR does not declare.
    kt_actor_send_unknown_interface = "kt-actor:send-unknown-interface" () =>
        "send to an unknown interface";
    /// A `spawn` of something whose type is not a named one.
    kt_actor_spawn_non_handler = "kt-actor:spawn-non-handler" () =>
        "`spawn` of something that is not a handler";
    /// A spawn of a handler with more faces than `Pair`/`Triple` hold.
    kt_actor_spawn_too_many_faces = "kt-actor:spawn-too-many-faces" (handler: &dyn std::fmt::Display, n: usize) => format!(
        "handler `{handler}` implements {n} effects, and the kotlin backend renders a spawn's addr tuple as \
         `Pair`/`Triple` — at most three faces"
    );
    /// A `spawn` of a handler the IR does not declare.
    kt_actor_spawn_unknown_handler = "kt-actor:spawn-unknown-handler" (handler: &dyn std::fmt::Display) => format!(
        "`spawn` of an unknown handler `{handler}`"
    );
    /// A task target without the parameter its answer arrives in.
    kt_actor_task_no_answer_param = "kt-actor:task-no-answer-param" () =>
        "a task target has no answer parameter";
    /// A `waitfor` whose binding is not a `Reply<T>`.
    kt_actor_waitfor_not_reply = "kt-actor:waitfor-not-reply" () =>
        "`waitfor` binds a `Reply<T>`";

    // [kt-actor-ir]
    /// An actor handler without the dispatch function the IR builder generates for a face.
    kt_actor_ir_no_dispatcher = "kt-actor-ir:no-dispatcher" (handler: &dyn std::fmt::Display, effect: &dyn std::fmt::Display) => format!(
        "handler `{handler}` has no dispatcher for `{effect}`"
    );

    // [kt-copy]
    /// A `copy` of a type core's copy plan has no plan for.
    kt_copy_no_plan = "kt-copy:no-plan" (ty: &dyn std::fmt::Display) => format!(
        "cannot `copy` a value of type `{ty}`"
    );

    // [kt-field-canbe-mut]
    /// A `canbe Mut` field whose type's `Mut` rendering is not a subtype of its plain one.
    kt_field_canbe_mut_mut_not_subtype = "kt-field-canbe-mut:mut-not-subtype" (field: &dyn std::fmt::Display) => format!(
        "the kotlin backend cannot store `canbe Mut` field `{field}` yet: its type's `Mut` form is not a subtype \
         of the plain one"
    );

    // [kt-intrinsic-handler]
    /// An intrinsic handler, which has no Kotlin lowering.
    kt_intrinsic_handler_unsupported = "kt-intrinsic-handler:unsupported" (handler: &dyn std::fmt::Display) => format!(
        "intrinsic handler `{handler}` is not supported by the kotlin backend"
    );

    // [kt-union-positional]
    /// A union no interface spells reached the emitter (an internal error: every union has one).
    kt_union_positional_no_set = "kt-union-positional:no-set" (what: &str) => format!(
        "internal error: {what} reached the Kotlin emitter without an interface of its own; every union is one (a declared union's, a structural union's set, a free union or a message set), so this is a compiler bug. Please report the program"
    );

    // [kt-ir]
    /// A value of a type no Kotlin spelling exists for.
    kt_ir_unrenderable_type = "kt-ir:unrenderable-type" (ty: &dyn std::fmt::Display) => format!(
        "a value of type `{ty}` reached kotlin code generation"
    );
    /// An IR node the builder left unsupported.
    kt_ir_unsupported_node = "kt-ir:unsupported-node" (what: &dyn std::fmt::Display) => format!(
        "unsupported IR node: {what}"
    );

    // [kt-free-union]
    /// A row a generic fn grows (or hands to one that does) bound to a member that is no class.
    kt_free_union_row = "kt-free-union:row" (callee: &str, member: &dyn std::fmt::Display) => format!(
        "`{callee}` adds members to its row, or hands it to a function that does, and a free union is its member's own object on Kotlin: `{member}`, which this call binds the row to, has no class of its own (a one-arm named union is its payload)"
    );
    /// An arm test or a codec over a row's member that only a call knows.
    kt_free_union_open = "kt-free-union:open" (what: &str) => format!(
        "{what} reads a member of a row this generic code does not know, which Kotlin could only test as `Any`"
    );
    /// A free union with a member that has no class of its own, or two members of one class.
    kt_free_union_member = "kt-free-union:member" (ty: &dyn std::fmt::Display) => format!(
        "the kotlin backend holds a free union as its member's own object, and a member of `{ty}` has no class `is` can tell from another member's"
    );
    /// A free union in a platform signature.
    kt_free_union_host = "kt-free-union:host" (what: &dyn std::fmt::Display) => format!(
        "the kotlin backend cannot pass a free union across the host boundary ({what}): the host would receive an `Any`, and the member set would be unchecked; declare a named union for the host"
    );

    // [kt-option-box]
    /// A nested optional in a position the Kotlin encoding does not reach yet.
    kt_option_box_unsupported = "kt-option-box:unsupported" (what: &dyn std::fmt::Display) => format!(
        "the kotlin backend cannot spell {what} yet: a nested optional's inner `None` would read as its outer one"
    );

    // [kt-mixed]
    /// A spawn of a mixed handler that is not its construction.
    kt_mixed_spawn_no_construction = "kt-mixed:spawn-no-construction" () =>
        "`spawn` of a mixed handler needs its construction";
    /// A handler implementing actor and plain effects in a shape the mixed lowering does not cover.
    kt_mixed_unrendered = "kt-mixed:unrendered" (handler: &dyn std::fmt::Display) => format!(
        "handler `{handler}` mixes actor and plain effects, which the IR emitter does not render yet"
    );

    // [kt-handler-faces]
    /// A handler with a method in an effect's namespace, over a face with type arguments.
    kt_handler_faces_generic_face = "kt-handler-faces:generic-face" (handler: &dyn std::fmt::Display, face: &dyn std::fmt::Display) => format!(
        "handler `{handler}` has methods in an effect's namespace, which the Kotlin emitter does not render \
         over the generic effect `{face}` yet"
    );
    /// A face of such a handler that no effect declaration was found for.
    kt_handler_faces_no_interface = "kt-handler-faces:no-interface" (handler: &dyn std::fmt::Display, face: &dyn std::fmt::Display) => format!(
        "handler `{handler}`: no declaration was found for its effect `{face}`"
    );
    /// A method of a split handler that no face's member takes.
    kt_handler_faces_unserved = "kt-handler-faces:unserved" (handler: &dyn std::fmt::Display, method: &dyn std::fmt::Display) => format!(
        "handler `{handler}`: the method `{method}` implements no member of the handler's effects"
    );
    /// A member of a face for which the handler has no method.
    kt_handler_faces_no_method = "kt-handler-faces:no-method" (handler: &dyn std::fmt::Display, face: &dyn std::fmt::Display, member: &dyn std::fmt::Display) => format!(
        "handler `{handler}` has no method for `{face}.{member}`"
    );

    // [kt-monitor]
    /// A plain-effect spawn of a handler with several faces.
    kt_monitor_several_plain_faces = "kt-monitor:several-plain-faces" (handler: &dyn std::fmt::Display) => format!(
        "handler `{handler}` implements several plain effects, and a shared instance behind several faces is not \
         supported yet"
    );

    // [kt-derived-names]
    /// A type named like the host interface of an effect of its module.
    kt_derived_names_platform_interface = "kt-derived-names:platform-interface" (ty: &dyn std::fmt::Display, effect: &dyn std::fmt::Display) => format!(
        "`{ty}` is the name of the interface Kotlin generates for the host to implement effect \
         `{effect}`'s platform handlers, in the same package: rename the type"
    );
    /// A type named like its file's facade class.
    kt_derived_names_file_facade = "kt-derived-names:file-facade" (ty: &dyn std::fmt::Display, file: &dyn std::fmt::Display) => format!(
        "`{ty}` is the name of the class Kotlin compiles `{file}`'s top-level functions into: rename the type"
    );

    // [kt-platform-factory]
    /// A union's factory object named like a type of its module.
    kt_platform_factory_named_like_type = "kt-platform-factory:named-like-type" (object: &dyn std::fmt::Display) => format!(
        "the factories of `{object}` would be named like the type `{object}`: rename one"
    );

    // [kt-platform-handler]
    /// A platform handler whose effect is not a declared one (the skeleton).
    kt_platform_handler_effect_not_declared = "kt-platform-handler:effect-not-declared" (handler: &dyn std::fmt::Display, effect: &dyn std::fmt::Display) => format!(
        "platform handler `{handler}` implements `{effect}`, which is not a declared effect"
    );
    /// A platform handler whose effect's declaration the emitter cannot find.
    kt_platform_handler_effect_not_located = "kt-platform-handler:effect-not-located" (handler: &dyn std::fmt::Display, effect: &dyn std::fmt::Display) => format!(
        "platform handler `{handler}` implements `{effect}`, whose declaration could not be located"
    );

    // [kt-wire]
    /// A type with no wire codec.
    kt_wire_no_codec = "kt-wire:no-codec" (name: &dyn std::fmt::Display) => format!(
        "no wire codec for `{name}`"
    );
    /// A union member named by a type variable: Kotlin erases it, so its wire name would not be
    /// the instantiation's, which is what Rust writes [union-wire].
    kt_wire_generic_member_name = "kt-wire:generic-member-name" (name: &dyn std::fmt::Display) => format!(
        "a union member that mentions the type variable `{name}` has no static wire name on Kotlin: write the member at a concrete type"
    );
    /// A tuple wider than the `Pair`/`Triple` codecs.
    kt_wire_no_tuple_codec = "kt-wire:no-tuple-codec" (n: usize) => format!(
        "no wire codec for a {n}-tuple"
    );
    /// A `protocol` call whose type argument is not an effect.
    kt_wire_protocol_not_effect = "kt-wire:protocol-not-effect" () =>
        "`protocol` needs an effect as its type argument";
    /// A `protocol<E>` of an effect without a wire form.
    kt_wire_protocol_no_wire_form = "kt-wire:protocol-no-wire-form" (effect: &dyn std::fmt::Display) => format!(
        "`protocol<{effect}>`: `{effect}` has no wire form, so it cannot be a group's protocol"
    );
    /// A `watch_control` without the handler whose `control` it feeds.
    kt_wire_watch_control_no_handler = "kt-wire:watch-control-no-handler" () =>
        "`watch_control` is called from a handler's `init`";
    /// A `watch_control` in a handler without a private `control(from, data)`.
    kt_wire_watch_control_no_control = "kt-wire:watch-control-no-control" (handler: &dyn std::fmt::Display) => format!(
        "`watch_control`: handler `{handler}` has no private `control(from, data)` member"
    );

    // [platform-intrinsic-fn]
    /// An intrinsic fn with no Kotlin lowering.
    platform_intrinsic_fn_unsupported_by_kotlin = "platform-intrinsic-fn:unsupported-by-kotlin" (name: &dyn std::fmt::Display) => format!(
        "intrinsic fn `{name}` is not supported by the kotlin backend"
    );

    // ===== build =====

    // [kt-build]
    /// No `kotlin-stdlib.jar` beside `kotlinc` for a persisted artifact's classpath.
    kt_build_no_kotlin_stdlib = "kt-build:no-kotlin-stdlib" () =>
        "could not find `kotlin-stdlib.jar` beside the `kotlinc` on PATH; it is needed on a persisted \
         artifact's classpath";

    // [kt-gradle]
    /// Artifacts declared, but the Gradle build file was not written.
    kt_gradle_build_file_missing = "kt-gradle:build-file-missing" (path: &dyn std::fmt::Display) => format!(
        "artifacts are declared but `{path}` was not written"
    );
    /// Gradle failed resolving the declared artifacts.
    kt_gradle_failed = "kt-gradle:failed" (code: &dyn std::fmt::Display) => format!(
        "Gradle failed with exit code {code} resolving `[kotlin] artifacts`"
    );
    /// Gradle ran, but its classpath file cannot be read.
    kt_gradle_no_classpath = "kt-gradle:no-classpath" (path: &dyn std::fmt::Display, error: &dyn std::fmt::Display) => format!(
        "Gradle ran but wrote no classpath to `{path}`: {error}"
    );

    // [kt-std-library]
    /// `kotlinc` failed compiling the standard library; `stderr` is its output.
    kt_std_library_kotlinc_failed = "kt-std-library:kotlinc-failed" (stderr: &dyn std::fmt::Display) => format!(
        "kotlinc failed compiling the standard library:\n{stderr}"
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
