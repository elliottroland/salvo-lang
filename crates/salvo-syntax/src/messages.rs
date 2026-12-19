//! [diag-id] The text of every diagnostic the parser and the core passes
//! report, one function per diagnostic, named after its id (TESTS.md T2;
//! user decisions 2026-10-28): `op-unique-shape:bare-type-param` is
//! `op_unique_shape_bare_type_param(…)`, so one grep
//! (`op.unique.shape.bare.type.param`) finds the rule, the message and the
//! tests together, and a rewording touches this file only.
//!
//! An id is `<rule label>:<diagnostic name>`: the label a spec defines
//! (LANGUAGE_SPEC.md; backend diagnostics live in their own crate's
//! `messages.rs`, under their own prefix [core-layers]), then a name for
//! this one way the rule can fail. A diagnostic with several shapes takes an
//! argument rather than a second function, so function and id stay one to
//! one. Tests assert ids, never the text.

/// A diagnostic's id and its text, as a `messages!` function makes them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    pub id: &'static str,
    pub text: String,
}

/// Defines one function per diagnostic, and `ALL`, every `(function name,
/// id)` defined, for the test that holds names and ids together.
///
/// ```text
/// messages! {
///     /// What the diagnostic says.
///     op_unique_shape_bare_type_param = "op-unique-shape:bare-type-param" (name: &str) => format!("…{name}…");
/// }
/// ```
#[macro_export]
macro_rules! messages {
    ($( $(#[$meta:meta])* $name:ident = $id:literal ( $($arg:ident : $ty:ty),* $(,)? ) => $text:expr ; )*) => {
        $(
            $(#[$meta])*
            #[allow(clippy::too_many_arguments)]
            pub fn $name($($arg: $ty),*) -> $crate::messages::Message {
                $crate::messages::Message { id: $id, text: $crate::desugar::respell_struct_arms(($text).into()) }
            }
        )*
        /// Every message this file defines, as `(function name, id)`.
        pub const ALL: &[(&str, &str)] = &[$((stringify!($name), $id)),*];
    };
}

/// [op-safe-nav] What a refusal to resolve a `?.` link
/// adds when the link was applied to several kept arms: it is resolved on
/// their union as one value, and no function takes it; the refusal keeps its
/// own id [diag-id].
pub fn op_safe_nav_several_arms(kept: &dyn std::fmt::Display, base_ty: &dyn std::fmt::Display) -> String {
    format!(
        "`?.` applies its link to every arm it keeps, here `{kept}`, all of `{base_ty}` \
         but its last arm, as one value, and no function takes `{kept}`"
    )
}

/// [generic-canbe-mut] What `generic-canbe-mut:binds-mut` says of a type
/// carrying `Mut` at its top, or holding a writable place.
pub fn generic_canbe_mut_top() -> String {
    "which carries `Mut`: such a parameter is kept where a write must not reach it, as a \
     keyed container's key, whose value it hashes or orders. Use `copy(…)` of the value, or \
     an index"
        .to_string()
}

/// [generic-canbe-mut] What `generic-canbe-mut:binds-mut` says of a type
/// holding `Mut` inside it (`List<Mut Person>`), with the type to write.
pub fn generic_canbe_mut_nested(ty: &dyn std::fmt::Display, without: &dyn std::fmt::Display) -> String {
    format!(
        "which holds `Mut` values: such a parameter is kept where a write must not reach it, \
         as a keyed container's key, whose value it hashes or orders, and a read-only `{ty}` \
         still hands out its `Mut` parts to be written. Write `{without}` instead"
    )
}

/// [generic-canbe-mut] What `generic-canbe-mut:binds-mut` says of a type
/// holding a struct whose field holds `Mut` inside its type (`players:
/// List<Mut Player>`), with the field type to write.
pub fn generic_canbe_mut_field_nested(strukt: &dyn std::fmt::Display, field: &dyn std::fmt::Display, fty: &dyn std::fmt::Display, without: &dyn std::fmt::Display) -> String {
    format!(
        "and `{strukt}`'s field `{field}` is `{fty}`, which holds `Mut` values, writable in \
         every `{strukt}`: such a parameter is kept where a write must not reach it, as a keyed \
         container's key, whose value it hashes or orders. Declare the field `{without}`, or \
         key by another type"
    )
}

/// [generic-canbe-mut] What `generic-canbe-mut:binds-mut` says of a type
/// holding a struct that declares a field `Mut` (`p: Mut Player`), writable
/// in any value of the struct.
pub fn generic_canbe_mut_field(strukt: &dyn std::fmt::Display, field: &dyn std::fmt::Display, fty: &dyn std::fmt::Display) -> String {
    format!(
        "and `{strukt}`'s field `{field}` is `{fty}`, writable in every `{strukt}`: such a \
         parameter is kept where a write must not reach it, as a keyed container's key, whose \
         value it hashes or orders. Declare the field `canbe Mut` in place of `Mut`, so that it \
         is writable only in a `Mut {strukt}`, or key by another type"
    )
}

/// [op-optional-operand] What an operator's refused call adds when an
/// operand can be `None` (`none` when an operand *is* `None`), in place of
/// the remedy that names a missing function; the refusal keeps its own id
/// [diag-id].
pub fn op_optional_operand_hint(none: bool) -> String {
    if none {
        " — an operand is `None`: test for it with `is None`".to_string()
    } else {
        " — an operand may be `None`: narrow it first (`is` / `when`), or default it \
         with `?:`"
            .to_string()
    }
}

/// [proj-write-own-state] The reason a call refuses an argument a write left
/// without a state qualifier the parameter needs: `what` says which write;
/// `predicate` whether an `is` test can give it back. The refusal keeps the
/// call's id (`call-resolve:no-overload-why`) [diag-id].
pub fn proj_write_own_state_hint(name: &dyn std::fmt::Display, q: &dyn std::fmt::Display, what: &dyn std::fmt::Display, predicate: bool) -> String {
    let again = if predicate {
        format!("test it again (`if {name} is {q} {{ … }}`) to use it here")
    } else {
        format!("only a function answering `{q}` can give it back")
    };
    format!("`{name}` lost `{q}` at {what}: a change to a value drops its state qualifiers; {again}")
}

/// [comptime-site-self] The hint of a `name@[site]` call that no overload fits once the
/// function being stamped is left out.
pub fn comptime_site_self_hint(name: &str) -> String {
    format!(
        ": `{name}@[site]` never calls the function being stamped, and no other `{name}` takes \
         these arguments; give the type its own `{name}`, or write `{name}@[site canbe self]` if \
         the call is meant to reach the stamp"
    )
}

/// [union-refusal] What a refused operator, field read, `?.`/`?>` link or
/// computed call adds when an operand is a union: none of them is applied to
/// a union's arms one by one, so the union is narrowed first. A link cannot
/// carry `over` or `::`, so it names neither. The refusal keeps its own id
/// [diag-id].
pub fn narrow_only(kind: &str) -> String {
    match kind {
        "operator" => " — an operator is not applied to a union's arms one by one: narrow the union first (`is` / `when`)".to_string(),
        "field" => " — a field is not read through a union's arms one by one: narrow the union first (`is` / `when`)".to_string(),
        "link" => " — a `?.` or `?>` link is not applied to the arms it keeps one by one: narrow first (`is` / `when`), or \
                    write a function that takes the remaining union whole"
            .to_string(),
        _ => " — a call is not applied to a union's arms one by one: narrow the union first (`is` / `when`)".to_string(),
    }
}

/// [union-refusal] What a refused implicit fill adds when the position is a
/// function over a union that each arm has a function for: a call carves the
/// union with `over` (`callee(…) over *`, one call per arm, each filling its
/// own); a union nested inside the position's type (`List<Str | Int>`) cannot
/// be carved, so the union's own function is declared [union-derive]. The
/// refusal keeps its own id [diag-id].
pub fn implicit_fill_carve(callee: &str, nested: bool) -> String {
    if nested {
        " — a union inside another type cannot be carved with `over`: declare a function for the union \
         whole, in its body or at the top level of its module (`: ToStr<self> by auto` in the body writes \
         its `to_str`)"
            .to_string()
    } else {
        format!(" — a union's arms are filled one by one only where the call is carved with `over`: `{callee}(…) over *`")
    }
}

/// [union-derive] What a refused implicit fill adds when the position is a function on a union
/// instance holding a free union: the program declares it for the instance. The refusal keeps
/// its own id [diag-id].
pub fn union_derive_free_union_hint(name: &str, ty: &dyn std::fmt::Display, example: &str) -> String {
    format!(" — `{ty}` holds a free union, so no `{name}` is derived or filled in for it: call `{name}` per member with `over` (`{example}`)")
}

/// [free-widen] [union-convert] What a refused call adds when an argument is a union a
/// parameter takes only as a rebuild (another ceiling, or a wider row): `::` at the argument.
pub fn call_widen_by_retype(name: &str, position: usize) -> String {
    format!(" — argument {position} is rebuilt as the parameter's union only where the call says so: write `::` after it (`{name}(x ::)`)")
}

/// [call-over] What a refused call adds when it has union operands: a
/// call runs once per arm only where `over` says so. The refusal keeps its
/// own id [diag-id].
pub fn call_over_only(name: &str, unions: usize) -> String {
    let carve = if unions > 1 {
        let stars = vec!["*"; unions].join(", ");
        format!("`{name}(…) over ({stars})` for every combination of arms (a `*` for each union argument), or a written part list")
    } else {
        format!("`{name}(…) over *` for one call per arm, or `over A | B` for parts")
    };
    format!(" — a call over a union's arms is written with `over`: {carve}; or narrow the union first (`is` / `when`)")
}

/// [call-over] What a refused call adds when its union operand stands
/// where `over` cannot read it first: `over` evaluates the operand before the
/// operands written ahead of it, which it may only do when those are names or
/// literals. The refusal keeps its own id [diag-id].
pub fn call_over_needs_names_first(position: usize) -> String {
    format!(
        " — operand {position} is a union, but `over` reads it before the operands ahead of it, \
         so it must be the first operand, or a variable (or a field of one) after variables, \
         fields and number, `Bool` or `Char` literals: bind it, and the operands before it, to \
         names first, then write `over`"
    )
}

/// [doc-example] The text of a diagnostic an example in a doc comment
/// reported, as it is shown at the comment: the diagnostic keeps its own id.
pub fn in_doc_example(text: &str) -> String {
    format!("in a doc example: {text}")
}

/// Whether `name` is the function name `id` gives: `-` and `:` become `_`.
pub fn name_matches_id(name: &str, id: &str) -> bool {
    id.replace(['-', ':'], "_") == name
}

/// Whether `id` is well formed: a label (lowercase words joined by `-`), a
/// `:`, and a name of the same shape.
pub fn id_well_formed(id: &str) -> bool {
    let word = |w: &str| !w.is_empty() && w.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
    let part = |p: &str| p.split('-').all(word);
    matches!(id.split_once(':'), Some((label, name)) if part(label) && part(name))
}

/// [diag-id] What a message says when it leaves the compiler as a bare line
/// of text (a codegen refusal, an IR build error): its text, led by `[id]`
/// when ids are shown (`salvo -v`).
pub fn rendered(m: &Message) -> String {
    if crate::diag::ids_shown() {
        format!("[{}] {}", m.id, m.text)
    } else {
        m.text.clone()
    }
}

/// The label of `id`: what comes before the `:`.
pub fn label_of(id: &str) -> &str {
    id.split_once(':').map_or(id, |(label, _)| label)
}

/// [comptime-kind] What an unknown-property message adds for `.kind`, which
/// a binder had until 2026-11-09: a kind is its type's.
fn kind_is_the_types(other: &str) -> &'static str {
    if other == "kind" {
        ": a kind is its type's, `.type.kind`"
    } else {
        ""
    }
}

messages! {
    // ===== lexer =====

    // [syntax-expected]
    /// A character no token starts with.
    syntax_expected_unexpected_character = "syntax-expected:unexpected-character" (c: char) => format!(
        "unexpected character `{c}`"
    );

    // [type-basic]
    /// A `'…'` that is not exactly one character or escape.
    type_basic_invalid_char_literal = "type-basic:invalid-char-literal" () =>
        "invalid character literal";

    // [type-lit-numeric]
    /// A numeric literal runs on into identifier characters (`10x`, `1.2fx`).
    type_lit_numeric_invalid_literal = "type-lit-numeric:invalid-literal" (source: &str) => format!(
        "invalid numeric literal `{source}`"
    );
    /// An `f` suffix on a literal without a decimal point.
    type_lit_numeric_float_suffix_without_point = "type-lit-numeric:float-suffix-without-point" (text: &str) => format!(
        "float suffix `f` requires a decimal point (write `{text}.0f`)"
    );
    /// An `L` suffix on a literal with a decimal point.
    type_lit_numeric_long_suffix_on_float = "type-lit-numeric:long-suffix-on-float" (text: &str) => format!(
        "long suffix `L` is not valid on the float literal `{text}`"
    );
    /// A float literal that does not parse as a float.
    type_lit_numeric_invalid_float = "type-lit-numeric:invalid-float" (text: &str) => format!(
        "invalid float literal `{text}`"
    );
    /// An integer literal that does not fit its type.
    type_lit_numeric_invalid_integer = "type-lit-numeric:invalid-integer" (text: &str) => format!(
        "invalid integer literal `{text}`"
    );

    // [type-str]
    /// A string literal that the end of the line or file cuts off.
    type_str_unterminated_string = "type-str:unterminated-string" () =>
        "unterminated string literal";
    /// A `${` whose `}` is missing.
    type_str_unterminated_interpolation = "type-str:unterminated-interpolation" () =>
        "unterminated `${...}` interpolation";
    /// A `\` followed by a character no escape starts with.
    type_str_unknown_escape = "type-str:unknown-escape" (c: char) => format!(
        "unknown escape sequence `\\{c}`"
    );

    // ===== parser =====

    // [actor-effect-kind]
    /// The spelling `async effect` for an actor effect.
    actor_effect_kind_async_effect = "actor-effect-kind:async-effect" () =>
        "an asynchronous protocol is declared `actor effect`, not `async effect`: what \
         runs one is an **actor** — and there is no `async` anywhere in Salvo, since \
         nothing is coloured";

    // [actor-mailbox]
    /// A handler with a second `mailbox` slot.
    actor_mailbox_duplicate = "actor-mailbox:duplicate" () =>
        "a handler declares one `mailbox` slot";

    // [actor-replyto]
    /// A trailing `replyto` that follows no call.
    actor_replyto_not_after_call = "actor-replyto:not-after-call" () =>
        "a trailing `replyto` fills the final `Reply<T>` argument of the call before it \
         (`send(x) replyto k(…)`), so it must follow a call";
    /// A `replyto` without a member call.
    actor_replyto_missing_member = "actor-replyto:missing-member" () =>
        "`replyto` names a member and its captures: `replyto k()`";
    /// A `replyto` with named captures.
    actor_replyto_named_captures = "actor-replyto:named-captures" () =>
        "a `replyto` takes the continuation's captures positionally";

    // [actor-self-send]
    /// `@self` not after a plain member name.
    actor_self_send_misplaced_selector = "actor-self-send:misplaced-selector" () =>
        "`@self` selects a member of the enclosing handler, so it follows a plain member \
         name (`k@self(…)`)";
    /// `self.k(…)` written for a self-send.
    actor_self_send_self_dot_call = "actor-self-send:self-dot-call" () =>
        "`self.k(…)` is not the self-send form: write `k@self(…)`, the selector that \
         names the enclosing handler";

    // [actor-waitfor]
    /// A `waitfor` without a binder and a block.
    actor_waitfor_shape = "actor-waitfor:shape" () =>
        "`waitfor` takes a binder and a block that sends the token somewhere: `waitfor \
         out { p.total(out) }`, or `waitfor out: Reply<Int> { … }` to write the type out";

    // [assign-tuple]
    /// A short form `p.(a, b)` anywhere but an assignment's left side.
    assign_tuple_short_not_target = "assign-tuple:short-not-target" () =>
        "`p.(a, b)` is a tuple of places, so it can only be written to: it stands on the \
         left of `=` (or inside a tuple there). To read the fields, write `(p.a, p.b)`";
    /// A path inside a short form.
    assign_tuple_short_path = "assign-tuple:short-path" (field: &str) => format!(
        "the short form names fields of its base, not paths below them: write the long \
         form, `(p.{field}…, …) = …`"
    );
    /// A short form naming a single field.
    assign_tuple_short_one = "assign-tuple:short-one" (field: &str) => format!(
        "`.({field})` names one field: write `.{field}`"
    );
    /// A short form whose base is not a place, or has a subscript that is not a name
    /// or a literal.
    assign_tuple_short_base = "assign-tuple:short-base" () =>
        "the base of `….(a, b)` is written once per field, so it must be a place whose \
         subscripts are names or literals: bind the index (or the value) to a name first, \
         or write the long form";
    /// A compound assignment to a tuple of places.
    assign_tuple_compound = "assign-tuple:compound" () =>
        "a compound assignment (`+=`, `-=`, …) writes one place: write each place's own \
         `+=`, or `(a, b) = (a + x, b + y)`";

    // [assert-op]
    /// A postfix `!`.
    assert_op_postfix_bang = "assert-op:postfix-bang" () =>
        "a postfix `!` asserts nothing in Salvo: write `x ?: unreachable!(\"why\")` for \
         the value, or `assert!(x !is None)` to narrow a variable";

    // [cmp-carry]
    /// A function slot declared on a function.
    cmp_carry_fn_slot_on_function = "cmp-carry:fn-slot-on-function" (name: &str) => format!(
        "`?{name}` declares a function slot, which only a qualifier or an `intrinsic \
         type` may have: on a function, write the implicit parameter (`?{name}: …`) in \
         the parameter list, and use `?{name}` in the types it applies to"
    );
    /// A function slot on a declaration that cannot carry one.
    cmp_carry_fn_slot_misplaced = "cmp-carry:fn-slot-misplaced" (name: &str) => format!(
        "`?{name}` declares a function slot, which only a qualifier, a struct or an \
         `intrinsic type` may have"
    );
    /// A type parameter after a function slot.
    cmp_carry_type_param_after_slot = "cmp-carry:type-param-after-slot" () =>
        "a type parameter cannot follow a function slot: slots come last, so the types \
         they are written over are already in scope";
    /// A function slot whose type is not a function type.
    cmp_carry_slot_not_fn_type = "cmp-carry:slot-not-fn-type" (ty: &dyn std::fmt::Display, name: &str) => format!(
        "a function slot must have a function type, but `{ty}` is not one: write \
         `?{name}: (T, T) -> Int`"
    );

    // [col-pairs]
    /// A `k: v` pair argument after positional or named ones.
    col_pairs_pair_after_other = "col-pairs:pair-after-other" () =>
        "a `k: v` pair argument cannot be mixed with positional or named arguments: a \
         call uses pairs for every argument or none";
    /// A positional argument after `k: v` pair arguments.
    col_pairs_positional_after_pair = "col-pairs:positional-after-pair" () =>
        "a positional argument cannot be mixed with `k: v` pair arguments: a call uses \
         pairs for every argument or none";

    // [comptime-bound]
    /// `comptime` followed by something it cannot modify.
    comptime_bound_after_comptime = "comptime-bound:after-comptime" (found: &str) => format!(
        "expected `fn`, `struct`, `type` or `qualifier` after `comptime`, found {found}"
    );
    /// A `comptime fn` type parameter without a kind bound.
    comptime_bound_unbounded_param = "comptime-bound:unbounded-param" (found: &str) => format!(
        "a `comptime fn`'s type parameter is bound to a kind: write `<T is Struct>`, \
         `<T is Union>` or `<T is Tuple>` (found {found})"
    );
    /// A `comptime fn` without exactly one bounded type parameter.
    comptime_bound_param_count = "comptime-bound:param-count" () =>
        "a `comptime fn` takes exactly one bounded type parameter: the type it is stamped \
         at";
    /// A `comptime fn` without a body.
    comptime_bound_missing_body = "comptime-bound:missing-body" (name: &str) => format!(
        "`comptime fn {name}` has no body: it is the code that is stamped, so it always \
         has one"
    );
    /// A `comptime fn` that says `by` itself.
    comptime_bound_says_by = "comptime-bound:says-by" (name: &str) => format!(
        "`comptime fn {name}` cannot itself say `by`: it is what `by` stamps from"
    );

    // [comptime-default]
    /// `x.default` compared with something other than `None`.
    comptime_default_unset_test = "comptime-default:unset-test" (binder: &str) => format!(
        "a default is tested for being there: `{binder}.default is None` or `!is None`"
    );

    // [comptime-docs]
    /// `x.docs` compared with something other than `None`.
    comptime_docs_unset_test = "comptime-docs:unset-test" (binder: &str) => format!(
        "a docs is tested for being there: `{binder}.docs is None` or `!is None`"
    );

    // [comptime-fields]

    // [comptime-hygiene]
    /// A written name in the compiler's `_` namespace.
    comptime_hygiene_generated_name = "comptime-hygiene:generated-name" (name: &str) => format!(
        "`{name}` is a compiler-generated name and cannot be written"
    );

    // [comptime-inline]
    /// A binder's `.type` in a type position without brackets.
    comptime_inline_unbracketed_binder_type = "comptime-inline:unbracketed-binder-type" (binder: &str) => format!(
        "a binder's type is spliced into a type position in brackets: write \
         `[{binder}.type]`, not `{binder}.type`"
    );
    /// Comptime syntax outside a `comptime fn`.
    comptime_inline_outside_compfn = "comptime-inline:outside-compfn" (what: &str) => format!(
        "{what} is comptime syntax and belongs inside a `comptime fn`: an ordinary fn has \
         no fields to walk or instantiations to refuse"
    );
    /// [comptime-hygiene] `name@[…]` naming a place other than `site`.
    comptime_hygiene_unknown_place = "comptime-hygiene:unknown-place" (word: &str) => format!(
        "`@[{word}]` names no place: the one comptime place is `@[site]`, the code a template is \
         stamped into"
    );
    /// [comptime-hygiene] `name@[site canbe …]` naming something other than `self`.
    comptime_hygiene_site_canbe = "comptime-hygiene:site-canbe" (word: &str) => format!(
        "`@[site canbe {word}]` is not a selector: the one thing `canbe` can name there is `self`, \
         the function being stamped (`name@[site canbe self]`)"
    );
    /// [comptime-hygiene] A template's bare fn name its own file can see.
    comptime_hygiene_ambiguous_name = "comptime-hygiene:ambiguous-name" (name: &str, template: &str, modules: &str) => format!(
        "`{name}` is visible where `{template}` is written, so a template has to say which \
         `{name}` it means: {modules} for the one it sees, or `{name}@[site]` for the one the \
         stamping site sees"
    );
    /// [comptime-hygiene] `@[site]` in a comptime fn that is not a template.
    comptime_hygiene_site_in_place = "comptime-hygiene:site-in-place" (name: &str) => format!(
        "`{name}@[site]` names the site a template is stamped at, and an expanded-in-place \
         `comptime fn` is not stamped anywhere: write `{name}` or `{name}@module`"
    );

    // [comptime-call]
    /// `[name(…)]` naming no comptime fn the file can see.
    comptime_call_names_nothing = "comptime-call:names-nothing" (call: &str, name: &str, unseen: &str) => format!(
        "`[{call}(…)]` names no comptime fn the file can see{unseen}: a comptime \
         call expands a template, a `comptime fn {name}<T is …>`"
    );
    /// `[name(…)]` at a type no template stamps: a basic, opaque or fn type.
    comptime_call_not_stampable = "comptime-call:not-stampable" (call: &str, name: &str, ty: &dyn std::fmt::Display, kind: &str) => format!(
        "`[{call}(…)]` is at `{ty}`, of kind `{kind}`, and only a struct, a union or a tuple is \
         stamped: write an ordinary call `{name}@[site](…)` for it"
    );
    /// `[name(…)]` whose name has no template of the argument's kind.
    comptime_call_no_template = "comptime-call:no-template" (call: &str, name: &str, ty: &dyn std::fmt::Display, kind: &str) => format!(
        "`[{call}(…)]` is at `{ty}`, and no `comptime fn {name}<T is {kind}>` the file can see \
         stamps it: declare one, or write an ordinary call `{name}@[site](…)`"
    );
    /// `[name(…)]` whose name has several templates of the argument's kind.
    comptime_call_ambiguous = "comptime-call:ambiguous" (call: &str, name: &str, kind: &str, places: &str) => format!(
        "`[{call}(…)]` could be the `comptime fn {name}<T is {kind}>` of {places}: write \
         `[{name}@module(…)]` to say which"
    );
    /// `[name()]` with no argument to stamp at.
    comptime_call_no_argument = "comptime-call:no-argument" (call: &str) => format!(
        "`[{call}(…)]` stamps its template at the type of its first argument, and it has none"
    );
    /// `[name(e)]` where the expansion cannot tell `e`'s type.
    comptime_call_unknown_type = "comptime-call:unknown-type" (call: &str) => format!(
        "the type of the first argument of `[{call}(…)]` is not known when the template is \
         expanded: pass a binder's read (`t.[field]`), a parameter of the comptime fn, or a local \
         declared with its type (`let x: [field.type] = …`)"
    );
    /// `[name(e)]` at a type that mentions a type parameter.
    comptime_call_generic_type = "comptime-call:generic-type" (call: &str, name: &str, ty: &dyn std::fmt::Display, param: &str) => format!(
        "`[{call}(…)]` is at `{ty}`, which mentions the type parameter `{param}`, and a template \
         is stamped only at a type it knows: write an ordinary call `{name}@[site](…)`, filled by \
         an implicit of the declaration"
    );
    /// A `[when value]` over a union without exactly one written arm.
    comptime_inline_union_when_arms = "comptime-inline:union-when-arms" () =>
        "a `[when value]` over a union has exactly one written arm, `[arm] { … }`, \
         stamped once per declared arm";
    /// A `[when]` arm that is not an arm of `Kind`.
    comptime_inline_expected_kind_arm = "comptime-inline:expected-kind-arm" (found: &str) => format!(
        "expected an arm of `Kind` — `Struct`, `Union`, `Tuple`, `FnType`, `Opaque` (or \
         its halves `Basic`, `Generic`) — found {found}"
    );
    /// A comptime condition that tests `canbe`.
    comptime_inline_canbe_test = "comptime-inline:canbe-test" () =>
        "a type's mutability is read as `T.mutable` in a comptime condition \
         (`core.comptime`'s `Struct.mutable`), not with `canbe`";
    /// A type splice in an expression that heads no struct literal or call.
    comptime_inline_splice_not_head = "comptime-inline:splice-not-head" () =>
        "a type splice in an expression is the head of a struct literal or a constructor \
         call: `[arm.type] { … }`, `[arm.type](value)`";

    // [comptime-eval]
    /// A head that does not start an expression.
    comptime_eval_expected_expr = "comptime-eval:expected-expr" (found: &str) => format!(
        "expected a compile-time expression, found {found}"
    );
    /// A value of the wrong kind where a head needs another.
    comptime_eval_type = "comptime-eval:type" (want: &str, found: &str) => format!(
        "expected {want} here, found {found}"
    );
    /// A projection on a value that has none.
    comptime_eval_no_property = "comptime-eval:no-property" (name: &str, of: &str) => format!(
        "{of} has no `.{name}`"
    );
    /// Two values compared that cannot be.
    comptime_eval_compare = "comptime-eval:compare" (a: &str, b: &str) => format!(
        "{a} cannot be compared with {b}"
    );
    /// Arithmetic over values that are not two numbers of one type.
    comptime_eval_arith = "comptime-eval:arith" (a: &str, b: &str) => format!(
        "arithmetic is between two `Int`s or two `Long`s (and `+` between two `Str`s), \
         not {a} and {b}"
    );
    /// Arithmetic that overflows, or divides by zero.
    comptime_eval_overflow = "comptime-eval:overflow" () =>
        "this compile-time arithmetic overflows or divides by zero";
    /// An `is` on a value no pattern tests.
    comptime_eval_bad_is = "comptime-eval:bad-is" (found: &str) => format!(
        "`is` tests a type, a kind, a field's comptime qualifier, a name or a string, or \
         whether a value is `None`; not {found}"
    );
    /// A runtime fn called in a head.
    comptime_eval_runtime_fn = "comptime-eval:runtime-fn" (name: &str) => format!(
        "`{name}` is not a compile-time function: a head calls only what \
         `std.core.comptime` declares `comptime intrinsic` (`size`, `get`, `filter`, \
         `count`, `any`, `all`)"
    );
    /// A call to a name no compile-time function has.
    comptime_eval_unknown_fn = "comptime-eval:unknown-fn" (name: &str) => format!(
        "no compile-time function `{name}`: a head calls `size`, `get`, `filter`, \
         `count`, `any` or `all`"
    );
    /// A compile-time function called with the wrong number of arguments.
    comptime_eval_arity = "comptime-eval:arity" (name: &str, want: usize, got: usize) => format!(
        "`{name}` takes {want} argument{}, given {got}",
        if want == 1 { "" } else { "s" }
    );
    /// A lambda with other than one parameter, passed to a test of elements.
    comptime_eval_lambda_arity = "comptime-eval:lambda-arity" (name: &str, got: usize) => format!(
        "`{name}`'s lambda takes one parameter, the element; this one takes {got}"
    );
    /// A `[for]` over something other than fields, arms or literals.
    comptime_eval_not_walkable = "comptime-eval:not-walkable" (found: &str) => format!(
        "a `[for …]` walks a list of fields, arms or literals, not {found}"
    );
    /// A `[let]` name already in use.
    comptime_eval_let_shadow = "comptime-eval:let-shadow" (name: &str) => format!(
        "`{name}` is already a name here: a `[let]` takes a name of its own"
    );
    /// A `[let]` inside an ordinary block.
    comptime_eval_let_nested = "comptime-eval:let-nested" () =>
        "a `[let …]` is written in a comptime fn's body or a comptime construct's (a \
         `[for]` copy, an `[if]` branch), not inside an ordinary block";
    /// A `[let]` value that is no value code can read.
    comptime_eval_let_in_body = "comptime-eval:let-in-body" (name: &str, what: &str) => format!(
        "`{name}` is {what}, which exists only at compile time: read it in a head \
         (`[if …]`, `[for … in {name}]`), not in code"
    );

    // [comptime-eval-fns]
    /// A `comptime intrinsic fn` with a body or a kind bound.
    comptime_eval_fns_intrinsic_shape = "comptime-eval-fns:intrinsic-shape" (name: &str) => format!(
        "`comptime intrinsic fn {name}` is implemented by the compiler: it has no body \
         and no kind bound"
    );

    // [actor-sent]
    /// A handler serving one of its type parameters without `sent`.
    actor_sent_generic_face = "actor-sent:generic-face" (handler: &str, param: &str) => format!(
        "handler `{handler}` serves its type parameter `{param}`, a protocol it cannot \
         name the members of: answer it with `send fn sent(m: message[{param}])`"
    );
    // [actor-message]
    /// Two send members of one actor effect under one name.
    actor_message_overloaded_send = "actor-message:overloaded-send" (effect: &dyn std::fmt::Display, member: &dyn std::fmt::Display) => format!(
        "`{effect}` declares the send member `{member}` twice: an actor effect's send members \
         are not overloaded, because that will cause a collision in the generated \
         `message[{effect}]` structs (one per send member, named after it): give this one \
         a name of its own"
    );
    /// Two send members whose message structs would share a name.
    actor_message_arm_collision = "actor-message:arm-collision" (effect: &dyn std::fmt::Display, member: &dyn std::fmt::Display, other: &dyn std::fmt::Display, arm: &dyn std::fmt::Display) => format!(
        "`{member}` and `{other}` in `{effect}` will cause a collision in the generated \
         `message[{effect}]` structs: both are named `{arm}`. Rename one of them"
    );
    /// A `sent` taking the messages of an effect the handler does not serve.
    actor_sent_not_a_face = "actor-sent:not-a-face" (handler: &str, effect: &dyn std::fmt::Display) => format!(
        "`{handler}`'s `sent` takes the messages of `{effect}`, which is not one of its \
         actor faces: a handler takes the messages it is sent, so add `{effect}` to its \
         `for` clause or drop it from the parameter"
    );
    /// A face taken by two `sent`s.
    actor_sent_face_twice = "actor-sent:face-twice" (handler: &str, effect: &dyn std::fmt::Display) => format!(
        "`{handler}` takes the messages of `{effect}` in two `sent`s: each face is taken by \
         one, which takes all of its messages"
    );
    /// A send, servant send or mint naming the handler's `sent`.
    actor_sent_called = "actor-sent:called" (handler: &str) => format!(
        "`sent` is how `{handler}` takes its messages, not a member a send can reach: \
         to send this handler a message, write `send(self@E, m)` with the face `E` \
         it is a message of"
    );
    /// A handler answering a face's messages with `sent` and one member too.
    actor_sent_both = "actor-sent:both" (handler: &str, effect: &str, member: &str) => format!(
        "handler `{handler}` answers every message of `{effect}` with `sent`, so it \
         writes none of `{effect}`'s send members: drop `{member}`, or answer `{effect}` \
         member by member without `sent`"
    );

    // [comptime-name]
    /// A binder's name compared to something other than a string literal.
    comptime_name_expected_string = "comptime-name:expected-string" (found: &str) => format!(
        "expected a string literal naming a field or arm, found {found}"
    );
    /// A binder's name compared to an interpolated string.
    comptime_name_interpolated = "comptime-name:interpolated" () =>
        "the name a binder is compared to is a plain literal, with no interpolation";

    // [comptime-qualifier]
    /// A comptime qualifier before a declaration that is not a `struct`.
    comptime_qualifier_not_before_struct = "comptime-qualifier:not-before-struct" () =>
        "a comptime qualifier before a declaration describes a struct: only a `struct` \
         may follow it";
    /// A comptime qualifier before a parameter that is not an actor effect's `send fn`'s.
    comptime_qualifier_on_param = "comptime-qualifier:on-param" (qual: &str, param: &str) => format!(
        "`{qual}` before `{param}` describes a field of a message: a comptime qualifier \
         may stand before the parameter of an actor effect's `send fn`, which is a field \
         of its message arm, and before no other parameter"
    );
    /// A comptime qualifier on a `state` field.
    comptime_qualifier_on_state_field = "comptime-qualifier:on-state-field" () =>
        "a comptime qualifier describes a struct's field; a `state` field is never walked \
         by comptime code";
    /// A comptime qualifier on a qualifier's field override.
    comptime_qualifier_on_field_override = "comptime-qualifier:on-field-override" () =>
        "a qualifier's field override is a claim about the field's value; a comptime \
         qualifier belongs on the struct's own field";
    /// A comptime `is` test on a binder that should be on `.type`.
    comptime_qualifier_type_test = "comptime-qualifier:type-test" (subject: &str) => format!(
        "`{subject} is …` tests a comptime qualifier (`{subject} is Short`); a type is \
         tested on `.type` (`{subject}.type is Int`)"
    );

    // [decl-body]
    /// A `type` with neither an alias nor `intrinsic`.
    decl_body_type_without_definition = "decl-body:type-without-definition" (name: &str) => format!(
        "`type {name}` declares nothing: give it a definition (`type {name} = ...`)"
    );

    // [deduce-field]
    /// A result path entry that states something other than a projection.
    deduce_field_result_path_not_projection = "deduce-field:result-path-not-projection" () =>
        "a result path (`.field`) can only state a projection: `.field: in p`";
    /// A parameter field path entry of a shape it cannot take.
    deduce_field_param_path_shape = "deduce-field:param-path-shape" () =>
        "a parameter's field path can state a projection (`v.field: \
         in p`), a field-granular mutation (`v.field: Mut`) or a \
         replacement (`!v.field`)";

    // [deduce-syntax]
    /// A `=>` with no deduction entry after it.
    deduce_syntax_missing_entry = "deduce-syntax:missing-entry" () =>
        "expected a deduction entry after `=>`";
    /// Deductions written in brackets after `->`.
    deduce_syntax_bracketed_deductions = "deduce-syntax:bracketed-deductions" () =>
        "deductions are written after the return type, behind `=>` (`-> Int => list: \
         Mut`), not in brackets after `->`";
    /// A projection deduction entry with no sources (`=> .items: in`).
    deduce_syntax_projection_without_sources = "deduce-syntax:projection-without-sources" () =>
        "a projection entry needs its sources: `=> .items: in c`";
    /// A `:` in a deduction entry with no qualifiers after it.
    deduce_syntax_missing_qualifiers = "deduce-syntax:missing-qualifiers" () =>
        "expected qualifiers after `:` — `None` to strip every qualifier, `Never` to \
         consume the value";
    /// A deduction entry that mixes plain or `+` qualifiers with `-` ones.
    deduce_syntax_exhaustive_and_delta = "deduce-syntax:exhaustive-and-delta" () =>
        "a deduction entry is either exhaustive (plain qualifier names, `+Qual` for one \
         this function re-establishes) or a delta (`-Qual`), not both: an exhaustive list \
         already drops everything it does not name";

    // [effect-at]
    /// An effect `@` selector not after a member name.
    effect_at_misplaced = "effect-at:misplaced" () =>
        "`@` selects which effect's member a *name* means, so it follows a member name \
         (`close@Fs(s)`) or a dot-notation call (`s.close@Fs()`)";

    // [effect-eff-handle]
    /// `Eff<…>` written as a type.
    // [actor-message]
    /// `Message<E>`, the internal spelling.
    actor_message_old_spelling = "actor-message:old-spelling" () =>
        "`Message<…>` is not a type you write: a protocol's messages are spelled \
         `message[E]` (several protocols': `message[A, B]`)";
    /// A claim inside `message[…]`.
    actor_message_claim = "actor-message:claim" (claim: &dyn std::fmt::Display) => format!(
        "`{claim}` has no meaning in `message[…]`: a claim is about a binding, and a \
         message is a value; write the effect alone"
    );
    /// `message[]`.
    actor_message_empty = "actor-message:empty" () =>
        "`message[]` names no protocol: write the effects whose messages it is, \
         `message[E]`";
    effect_eff_handle_addr_type = "effect-eff-handle:addr-type" () =>
        "`Eff<…>` is not a type you write: a first-class effect handle is spelled \
         `eff[E]` (several effects: `eff[A, B]`)";

    // [effect-var]
    /// `[E]` in the generics of something other than a function, a struct or
    /// a `fns` group.
    effect_var_misplaced = "effect-var:misplaced" () =>
        "an effect variable `[E]` may only be declared on a function, a struct or a `fns` group";
    /// A plain type parameter written in an effect list.
    effect_var_not_declared = "effect-var:not-declared" (name: &dyn std::fmt::Display) => format!(
        "`{name}` is a type parameter, not an effect: declare it `[{name}]` to range over effects"
    );
    /// An effect variable written where a type is expected.
    effect_var_as_type = "effect-var:as-type" (name: &dyn std::fmt::Display) => format!(
        "`{name}` is an effect variable: it ranges over effects and is not a type of values \
         (its handle is `eff[{name}]`)"
    );
    /// A claim on an effect variable.
    effect_var_claim = "effect-var:claim" (name: &dyn std::fmt::Display) => format!(
        "`{name}` is an effect variable: each effect it is bound to keeps its own claims, \
         so a claim cannot be written on it"
    );
    /// Two effect variables in one fn type's list.
    effect_var_two_in_fn_type = "effect-var:two-in-fn-type" (a: &dyn std::fmt::Display, b: &dyn std::fmt::Display) => format!(
        "a function type's effect list holds at most one effect variable (`{a}`, `{b}`): \
         a call could not tell which of the value's effects each one stands for"
    );
    /// An effect variable no parameter mentions.
    effect_var_undetermined = "effect-var:undetermined" (name: &dyn std::fmt::Display) => format!(
        "effect variable `{name}` is not determined by any parameter: name it in a parameter's \
         function type (`(x: T) [{name}] -> None`) or handle type (`eff[{name}]`)"
    );
    /// A throwing value bound to an effect variable.
    effect_var_throw = "effect-var:throw" (name: &dyn std::fmt::Display, msg: &dyn std::fmt::Display) => format!(
        "this function value may throw `{msg}`, and effect variable `{name}` cannot carry `Throw`: \
         a throw is control flow, not a handle. Catch it inside the value with `try`, or have the \
         parameter's type list `Throw<…>` itself"
    );
    /// An effect row written where no effect variable takes it.
    effect_var_row_misplaced = "effect-var:row-misplaced" (owner: &dyn std::fmt::Display) => format!(
        "an effect list here is not a type: it fills an effect variable of a struct or a \
         `fns` group, and this position of `{owner}` is not one"
    );
    /// A struct's effect variable given a type.
    effect_var_row_expected = "effect-var:row-expected" (owner: &dyn std::fmt::Display) => format!(
        "this argument of `{owner}` is an effect variable: write the effects it stands for \
         as a list (`[Console]`, `[]`, `[E]`)"
    );
    /// A plain type parameter bound to several effects through a handle.
    effect_var_row_for_type = "effect-var:row-for-type" (name: &dyn std::fmt::Display, callee: &dyn std::fmt::Display) => format!(
        "`{name}` of `{callee}` stands for one effect, and this argument carries a set of them: \
         a parameter ranging over a set of effects is declared `[{name}]`"
    );
    /// An actor effect reaching an effect variable through an `eff[E]` handle.
    effect_var_actor_handle = "effect-var:actor-handle" (name: &dyn std::fmt::Display, actor: &dyn std::fmt::Display) => format!(
        "effect variable `{name}` is bound to the actor effect `{actor}`, and the callee takes \
         its handle as `eff[{name}]`, which does not support actor effects yet"
    );

    // [expr-terminal-lambda]
    /// A terminal `(…) -> ...` lambda in a nested or stored position.
    expr_terminal_lambda_nested = "expr-terminal-lambda:nested" () =>
        "a `(…) -> ...` lambda body is a terminal scope — the rest of the enclosing block \
         becomes it — so it is only the last argument of a statement's call, never a \
         nested or stored expression: write a `{ … }` body here";
    /// A second terminal lambda in one statement.
    expr_terminal_lambda_two_per_statement = "expr-terminal-lambda:two-per-statement" () =>
        "only one `(…) -> ...` terminal lambda per statement: the rest of the block \
         cannot be two bodies — write `{ … }` on all but one";

    // [alias]
    /// An `alias` of something that is not a place.
    alias_not_a_place = "alias:not-a-place" () =>
        "an `alias` names a place (a local, a parameter, or a field path off one), and \
         this is not one: bind the value first with `let`, then name its fields";
    /// An `alias` of a place reached by an index or a key.
    alias_dynamic_step = "alias:dynamic-step" () =>
        "an `alias` names a place by static steps only (fields and constant tuple \
         indices): this one is reached by an index or a key, whose value would have to \
         be fixed somewhere. Bind the element with `let`, or keep its locator in a \
         local and index with it";
    /// An `alias` naming a place by one of its own names.
    alias_names_itself = "alias:names-itself" (name: &dyn std::fmt::Display) => format!(
        "`{name}` names a place reached through `{name}` itself: the alias would hide \
         the variable it is a path off. Choose another name (`{{ field: other }}`)"
    );
    /// `x.f(a)` where `f` is an alias of a fn-typed place.
    alias_member_call = "alias:member-call" (name: &dyn std::fmt::Display) => format!(
        "`{name}` is an alias of a function-typed place here, and `x.{name}(…)` is the \
         call `{name}(x, …)` of a function named `{name}`, not of the place: write \
         `{name}(x, …)` to call the place"
    );
    /// An alias name nothing reads or writes.
    alias_unused = "alias:unused" (name: &dyn std::fmt::Display) => format!(
        "the alias `{name}` is never used: nothing after it names `{name}`. Remove it"
    );

    // [expr-terminal-scope]
    /// A terminal `...` body where a value or nested expression is required.
    expr_terminal_scope_nested_body = "expr-terminal-scope:nested-body" (what: &str) => format!(
        "`...` is a terminal scope — the rest of the enclosing block becomes {what}'s \
         body — so it is only a statement, never a value or a nested expression: write a \
         `{{ … }}` block here"
    );
    /// A terminal `[if …] ...` in a nested position.
    expr_terminal_scope_nested_comptime_if = "expr-terminal-scope:nested-comptime-if" () =>
        "`...` is a terminal scope — the rest of the enclosing block becomes the `[if \
         …]`'s body — so it is only a statement: write a `{ … }` block";
    /// `else ...` on a terminal `[if …]`.
    expr_terminal_scope_terminal_comptime_if_else = "expr-terminal-scope:terminal-comptime-if-else" () =>
        "`else ...` is not allowed on a terminal `[if …]`: only the `[if]` branch is the \
         terminal scope, and its `else` is an ordinary `{ … }` block";
    /// A terminal `if … ...` in a nested position.
    expr_terminal_scope_nested_if = "expr-terminal-scope:nested-if" () =>
        "`...` is a terminal scope — the rest of the enclosing block becomes the `if`'s \
         then-body — so it is only a statement, never a value or a nested expression: \
         write a `{ … }` block";
    /// `elif` after a terminal `if … ...`.
    expr_terminal_scope_terminal_if_elif = "expr-terminal-scope:terminal-if-elif" () =>
        "a terminal `if … ...` cannot have `elif`: the `...` body is the rest of the \
         block, so there is nowhere for an `elif` to go — write the braced `if { … } elif \
         { … }` form";
    /// `else ...` on a terminal `if`.
    expr_terminal_scope_terminal_if_else = "expr-terminal-scope:terminal-if-else" () =>
        "`else ...` is not allowed on a terminal `if`: only the `if` branch is the \
         terminal scope, and its `else` is an ordinary `{ … }` block";

    // [expr-tuple-index]
    /// A tuple index with an `L` suffix.
    expr_tuple_index_long_suffix = "expr-tuple-index:long-suffix" () =>
        "a tuple index has no `L` suffix";
    /// A tuple index that does not fit a `usize`.
    expr_tuple_index_invalid = "expr-tuple-index:invalid" (value: i64) => format!(
        "`{value}` is not a valid tuple index"
    );

    // [fn-attached]
    /// `export` on a function declared inside a struct's or a named union's body.
    fn_attached_export_inside_body = "fn-attached:export-inside-body" () =>
        "a function declared inside a type's body takes the type's own visibility: drop \
         the `export` (export the type instead)";
    /// A declaration written with a `@` selector.
    fn_attached_at_selector = "fn-attached:at-selector" (target: &str) => format!(
        "a declaration does not take a `@` selector: write the function inside \
         `{target}`'s body to declare it on the type, or let it fulfil one of \
         `{target}`'s obligations (`: Hashed<self>`) in this file"
    );

    // [fn-dotted-head]
    /// A dotted head in a body that is not a namespace's.
    fn_dotted_head_in_body = "fn-dotted-head:in-body" (name: &str) => format!(
        "`fn {name}` names a namespace, which a type, qualifier, effect or `fns` \
         body is not: write the head at the top of the module or inside a `namespace` block"
    );

    // [fn-dotted-head]
    /// A dotted head whose first segment names a `namespace` block.
    fn_dotted_head_namespace_block = "fn-dotted-head:namespace-block" (name: &str, block: &str, inside: &str) => format!(
        "`fn {name}` names the namespace block `{block}`, which a dotted head does not: a \
         head's first segment is a type, qualifier or effect, and a block defines its \
         members inside it, so write `namespace {block} {{ fn {inside} }}`"
    );
    /// A dotted head in a `namespace` block whose first segment names an outer declaration.
    fn_dotted_head_outer = "fn-dotted-head:outer" (name: &str, first: &str, block: &str) => format!(
        "`{first}` is declared outside `{block}`: a dotted head inside a namespace block \
         names a type, qualifier or effect declared in that block, so write `fn {name}` at \
         the top level"
    );
    /// A dotted head whose first segment names nothing.
    fn_dotted_head_unresolved = "fn-dotted-head:unresolved" (name: &str, first: &str) => format!(
        "`fn {name}` is declared in the namespace of `{first}`, which is no type, \
         qualifier or effect visible here: a dotted head's first segment names one \
         (`fn Person.cmp` for `struct Person`)"
    );

    // [ctor-fn]
    /// A constructor of a type in a `namespace` block, written outside it.
    ctor_fn_namespace_head = "ctor-fn:namespace-head" (name: &str, block: &str, inside: &str) => format!(
        "`constructor fn {name}` names the namespace block `{block}`: a block defines its \
         members inside it, so write `namespace {block} {{ constructor fn {inside} }}`"
    );
    /// `constructor comptime fn`.
    ctor_fn_comptime = "ctor-fn:comptime" () =>
        "a `comptime fn` is not a constructor: a constructor is an ordinary function \
         the type-call sugar calls, so drop `constructor`";
    /// A constructor written in a body.
    ctor_fn_in_body = "ctor-fn:in-body" () =>
        "a constructor lives in the namespace of its type, which a type, qualifier, \
         effect, handler or `fns` body is not: write it at the top of the module as \
         `constructor fn T.new(…)`, or inside `namespace T { … }`";

    // [ctor-fn]
    /// A constructor whose head is not `T.name`.
    ctor_fn_head = "ctor-fn:head" (name: &dyn std::fmt::Display) => format!(
        "`constructor fn {name}` has no type in its head: a constructor is written \
         `constructor fn T.new(…)`, in the namespace of the type or qualifier it \
         constructs"
    );
    /// A constructor of a type another module declares.
    ctor_fn_foreign_type = "ctor-fn:foreign-type" (name: &dyn std::fmt::Display, owner: &dyn std::fmt::Display) => format!(
        "`{name}` is a constructor of `{owner}`, which is no type or qualifier this module \
         declares: constructors live in the module that declares the type"
    );
    /// A segment of a constructor's path that is not a qualifier.
    ctor_fn_path = "ctor-fn:path" (name: &dyn std::fmt::Display, seg: &dyn std::fmt::Display) => format!(
        "`{seg}` in the head of `{name}` is not a qualifier: the path between the type \
         and the function's name is the qualifiers the call writes (`Mut List(…)` is \
         `List.Mut.new`)"
    );
    /// A qualifier twice in one path.
    ctor_fn_repeated = "ctor-fn:repeated" (name: &dyn std::fmt::Display, seg: &dyn std::fmt::Display) => format!(
        "`{seg}` is written twice in the head of `{name}`"
    );
    /// Two constructors whose paths are one set in two orders.
    ctor_fn_permutation = "ctor-fn:permutation" (first: &dyn std::fmt::Display, second: &dyn std::fmt::Display) => format!(
        "`{second}` is in the same namespace as `{first}`: the qualifiers of a path are a \
         set, so `Mut NonEmpty List(…)` and `NonEmpty Mut List(…)` call the same \
         constructors. Write both with one order"
    );
    /// A return type without the type, or without a qualifier of the path.
    ctor_fn_return = "ctor-fn:return" (name: &dyn std::fmt::Display, want: &dyn std::fmt::Display, ret: &dyn std::fmt::Display) => format!(
        "`{name}` constructs {want}, so its return type must be that, with any more \
         qualifiers: found `{ret}`"
    );
    /// A constructor with no return type.
    ctor_fn_no_return = "ctor-fn:no-return" (name: &dyn std::fmt::Display) => format!(
        "`{name}` is a constructor, so it declares the type it returns"
    );
    /// Two constructors of one name in one path.
    ctor_fn_same_name = "ctor-fn:same-name" (name: &dyn std::fmt::Display, other: &dyn std::fmt::Display) => format!(
        "`{name}` is declared twice in one namespace (also `{other}`): the constructors \
         of a path have one name each, and the call chooses between them by its \
         arguments. Give each form a name (`new`, `new_empty`, `from_array`)"
    );
    /// A pair of constructors a call could fit with no single most specific.
    ctor_fn_ambiguous = "ctor-fn:ambiguous" (first: &dyn std::fmt::Display, second: &dyn std::fmt::Display, witness: &dyn std::fmt::Display) => format!(
        "`{first}` and `{second}` can both be called by `{witness}`, and neither is more \
         specific: a call of the path would be ambiguous. Narrow one parameter, or give the \
         forms different arities"
    );
    /// A constructor and a type-named head with the same parameters.
    ctor_fn_head_duplicate = "ctor-fn:head-duplicate" (name: &dyn std::fmt::Display, params: &dyn std::fmt::Display, head: &dyn std::fmt::Display, module: &dyn std::fmt::Display) => format!(
        "`{name}({params})` is declared as a type-named head (`fn {head}`) and as a \
         constructor in module `{module}`: nothing at a call could tell them apart"
    );

    // [ctor-sugar]
    /// A constructor call whose written qualifiers name no namespace of the type.
    ctor_sugar_no_path = "ctor-sugar:no-path" (written: &dyn std::fmt::Display, path: &dyn std::fmt::Display, owner: &dyn std::fmt::Display, paths: &dyn std::fmt::Display) => format!(
        "`{written}(…)` calls a constructor in the namespace `{path}`, and `{owner}` has none: \
         its constructors are in {paths}"
    );
    /// A constructor call no constructor of the path fits.
    ctor_sugar_no_fit = "ctor-sugar:no-fit" (written: &dyn std::fmt::Display, args: &dyn std::fmt::Display, forms: &dyn std::fmt::Display, why: &dyn std::fmt::Display) => format!(
        "no constructor fits `{written}({args})`: the forms are {forms}{sep}{why}",
        sep = if why.to_string().is_empty() { "" } else { ". " }
    );

    // [fn-by]
    /// A function that says `by` and has a body.
    fn_by_body = "fn-by:body" (name: &str) => format!(
        "`fn {name}` says `by`, so its body is stamped: drop the body, or drop the `by` \
         to write it yourself"
    );

    // [fn-contract]
    /// A `=>[name]` group naming no parameter.
    fn_contract_group_unknown_param = "fn-contract:group-unknown-param" (name: &str) => format!(
        "`=>[{name}]` names no parameter of this function"
    );
    /// A `=>[name]` group naming a parameter that is not fn-typed.
    fn_contract_group_not_fn_param = "fn-contract:group-not-fn-param" (name: &str) => format!(
        "`=>[{name}]` scopes deductions to a fn-typed parameter, but `{name}` is not one"
    );
    /// A fn type's deductions written in brackets after its `->`.
    fn_contract_bracketed_deductions = "fn-contract:bracketed-deductions" () =>
        "a fn type's deductions are written on the enclosing declaration as a group, \
         `=>[name] …`, not in brackets after its `->`";
    /// Named parameters in a parenthesized type that is not a function type.
    fn_contract_named_params_outside_fn_type = "fn-contract:named-params-outside-fn-type" () =>
        "named parameters are only meaningful in function types (expected `->` after `)`)";

    // [fn-overload-at]
    /// A module `@` selector not after a function name.
    fn_overload_at_misplaced = "fn-overload-at:misplaced" () =>
        "`@` selects which module's overload a *name* means, so it follows a function \
         name (`add@core.list(x)`) or a dot-notation call (`xs.add@core.list(x)`)";

    // [fn-param-default]
    /// A default value on a variadic parameter.
    fn_param_default_variadic_default = "fn-param-default:variadic-default" () =>
        "a variadic parameter cannot have a default value";
    /// A default value on an implicit parameter.
    fn_param_default_implicit_default = "fn-param-default:implicit-default" () =>
        "an implicit parameter cannot have a default value: it is resolved automatically, \
         or overridden with `name = value`";

    // [fn-rename]
    /// A `rename fn` signature that names a `?Group`.
    fn_rename_implicit_group = "fn-rename:implicit-group" (name: &str) => format!(
        "`rename fn {name}` names an overload by its ordinary parameters: implicit \
         parameters take no part in choosing one, so `?Group` does not belong here"
    );
    /// A `rename fn` signature with an effect or deduction clause.
    fn_rename_effects_or_deductions = "fn-rename:effects-or-deductions" (name: &str) => format!(
        "`rename fn {name}` names an overload by its parameters, so it takes no effect or \
         deduction clause: neither takes part in choosing an overload"
    );
    /// A `rename fn` signature with a return type.
    fn_rename_return_type = "fn-rename:return-type" (name: &str) => format!(
        "`rename fn {name}` names an overload by its parameters, so it takes no return \
         type: overloads are never chosen by what they return"
    );

    // [handler-init]
    /// A handler with a second `init` block.
    handler_init_duplicate = "handler-init:duplicate" () =>
        "a handler declares one `init` block";

    // [handler-state]
    /// A handler's state field without an initializer.
    handler_state_missing_initializer = "handler-state:missing-initializer" (field: &str) => format!(
        "state field `{field}` needs an initializer: a handler's state is built once, at \
         construction"
    );

    // [handler-state-name]
    /// A handler with a second `state` block.
    handler_state_name_duplicate_block = "handler-state-name:duplicate-block" () =>
        "a handler declares one `state` block";
    /// A bare field in a handler's body, outside its `state` block.
    handler_state_name_bare_field = "handler-state-name:bare-field" () =>
        "a handler's state goes in a `state { … }` block, not as a bare field in the \
         body: wrap it (`state { count: Int = 0 }`, or `state { count = 0 }` to infer the \
         type)";

    // [implicit-group]
    /// A fns group's clause with a body or parameters.
    implicit_group_clause_shape = "implicit-group:clause-shape" () =>
        "a fns group's clause states only which of its members are filled together (`=> \
         eq with hash`): it has no body and no parameters of its own";

    // [implicit-override]
    /// A named argument where only an implicit parameter can be named.
    implicit_override_named_ordinary_param = "implicit-override:named-ordinary-param" () =>
        "only an implicit parameter can be given by name here: write `name = value`";
    /// A positional argument after a named one.
    implicit_override_positional_after_named = "implicit-override:positional-after-named" () =>
        "a positional argument cannot follow a named one";

    // [implicit-param]
    /// A variadic implicit parameter.
    implicit_param_variadic = "implicit-param:variadic" () =>
        "a variadic parameter cannot be implicit";
    /// An ordinary parameter after an implicit one.
    implicit_param_not_last = "implicit-param:not-last" () =>
        "implicit parameters must come last: a parameter after one could not be passed \
         positionally";

    // [implicit-with]
    /// A `with` entry whose subject is a result path.
    implicit_with_result_path = "implicit-with:result-path" () =>
        "a `with` entry names implicit parameters, not a result path";
    /// A `with` entry whose subject is a field path.
    implicit_with_field_path = "implicit-with:field-path" () =>
        "a `with` entry's subject is a parameter, not a field path";

    // [is-not]
    /// A binding on a `!is` test.
    is_not_binding = "is-not:binding" () =>
        "`!is` binds nothing: the value is only known on the branch the test *fails*, so \
         there is nothing to name — drop the binding, or write the positive test with an \
         `else`";

    // [is-union]
    /// A binding on an `is` over several tests.
    /// [when-union-head] Two alternatives of a `when` head test values on
    /// one arm in opposite directions.
    when_union_head_mixed_values = "when-union-head:mixed-values" () =>
        "these alternatives test values of one arm both ways, which no single arm test can say: \
         give each its own branch";
    is_union_binding = "is-union:binding" () =>
        "an `is` over several tests binds nothing: bind the narrowed value with `let` \
         after the test";
    /// An `is` over several tests whose subject is not a variable or field.
    is_union_subject_not_place = "is-union:subject-not-place" () =>
        "an `is` over several tests reads its subject once per test, so the subject is a \
         variable or a field: bind the value first (`let v = …`)";

    // [call-over]
    /// [over-fn-value] `over` after an expression that is neither a call nor a
    /// function's name.
    call_over_fn_value_callee = "call-over:fn-value-callee" () =>
        "`over` follows a call, `f(u) over A | B`, or, as a call's argument, a function's name \
         (`f`, `f@module`, `m@Effect`, `Ns.f`), which stands for a lambda calling it: for \
         anything else write the lambda, `(x) -> g(x) over A | B`";
    /// `over` after a call whose callee is not a function's name.
    call_over_callee = "call-over:callee" () =>
        "the call before `over` names its function: `f(x)`, `f@module(x)`, `m@Effect(x)`, \
         `x.f()` or `Ns.f(x)`; call a function value through a local named for it, or write \
         the `when` over the arguments by hand";
    /// `over` after an operator expression, or as an operand.
    call_over_operand = "call-over:operand" () =>
        "an `over` clause ends the whole expression, so the call it carves cannot be an \
         operand: put the call and its clause in parentheses, `a + (f(x) over A | B)`, or call \
         the operator's function, `eq(a, b) over A | B`";
    /// `over` after a `?.` call.
    call_over_safe_nav = "call-over:safe-nav" () =>
        "`over` cannot carve a call made through `?.`: narrow the receiver first (`if r is \
         T { … }`), or call the function with the receiver as its first argument";
    /// An operator, `.`, `?.` or `[` after an `over` clause.
    call_over_trailing = "call-over:trailing" () =>
        "an `over` clause ends the expression: to go on, put the call and its clause in \
         parentheses, `(f(x) over A | B).g()`";
    /// Something that is neither `*` nor a type where a part goes.
    call_over_part = "call-over:part" (found: &str) => format!(
        "expected a type or `*` here in the `over` clause, found {found}"
    );
    /// `(*)`: a `*` grouped alone.
    call_over_star_grouped = "call-over:star-grouped" () =>
        "a `*` alone is written without parentheses (every arm the positions share, `over *`); \
         parentheses with a comma give a part per position, `(*, *)`";
    /// An `over` expansion's test where only a `when` head may be: the
    /// compiler's mistake.
    call_over_hole_in_when = "call-over:hole-in-when" () =>
        "internal: an `over` call's arm test reached a `when` head, where nothing selects its arms";
    /// An `over` call reaching the IR builder with no plan: the compiler's
    /// mistake (the checker records one for every `over` it accepts).
    call_over_no_plan = "call-over:no-plan" () =>
        "internal: an `over` call reached code generation without the checker's expansion";
    /// A named argument (an implicit's override included) at an `over` call.
    call_over_argument = "call-over:argument" () =>
        "an `over` call takes its arguments by position: a named or implicit argument is not \
         carved, so pass it in a call of its own (`f(x, n = 2)` inside a `when`), or leave it out";
    /// An `over` leaf that would hand its part back to a function taking the whole union.
    call_over_whole_union = "call-over:whole-union" (name: &str, union: &str) => format!(
        "a leaf of this `over` would call a `{name}` that takes all of `{union}`: a leaf \
         calls a function for the arm (or a smaller set of `{union}`'s arms) or for the arm's \
         payload; declare one, or write the `when` out to call it with the union"
    );
    /// An `over` call that resolves as a message send.
    call_over_send = "call-over:send" () =>
        "a message send cannot be carved with `over`: write the `when` over the arguments by \
         hand, one send per branch";
    /// An `over` call none of whose operands is a union.
    call_over_no_subjects = "call-over:no-subjects" () =>
        "no argument of this call is a union, an optional, `Any` or a type variable, so `over` \
         has nothing to carve: remove it";
    /// An `over` operand that is the arm of a union holding a union.
    call_over_narrowed_arm = "call-over:narrowed-arm" (ty: &str) => format!(
        "this operand is `{ty}`, one arm of its union, which holds a union of its own: `over` would carve the arm, \
         not the union inside it. Bind the payload first (`is Arm payload`) and write `over` on the binder"
    );
    /// An `over` nested too deep in copies.
    call_over_too_deep = "call-over:too-deep" () =>
        "this `over` call is nested too deeply inside other `over` calls or calls dispatched over \
         a union's arms (at most three levels): bind the inner result to a name first";
    /// More tested positions than the copy numbering holds.
    call_over_too_many_subjects = "call-over:too-many-subjects" (count: &usize) => format!(
        "this `over` call tests {count} arguments, and at most 32 can be tested"
    );
    /// More leaves than the copy numbering holds.
    call_over_too_many_cells = "call-over:too-many-cells" (count: &usize, room: &usize) => format!(
        "this `over` call makes {count} calls, and {room} fit here: name larger parts (`Json` \
         rather than `*`), or split it"
    );
    /// A grid with more cells than are enumerated.
    call_over_too_many_combinations = "call-over:too-many-combinations" (count: &usize) => format!(
        "the union arguments of this `over` call have more than {count} combinations of arms: \
         carve fewer arguments at once"
    );
    /// A parenthesized alternative with the wrong number of parts; `list`
    /// names the part list it came from, when a list wrote it.
    call_over_arity = "call-over:arity" (parts: &usize, positions: &usize, which: &str, list: Option<&str>) => format!(
        "{} has {parts} part(s), and the call has {positions} union position(s) \
         ({which}): write one part per position, or one part without parentheses for every position",
        match list {
            Some(l) => format!("an alternative of the part list `{l}`"),
            None => "this alternative".to_string(),
        }
    );
    /// An `else` written in a named part list.
    call_over_parts_else = "call-over:parts-else" () =>
        "an `else` is not part of a part list: write it at the call, `f(a, b) over Key else { … }`";
    /// A part list that names itself, directly or through others.
    call_over_cyclic_parts = "call-over:cyclic-parts" (list: &str, chain: &str) => format!(
        "the part list `{list}` names itself ({chain}), so it never ends: remove one of the names"
    );
    /// A type variable in a named part list.
    call_over_parts_generic = "call-over:parts-generic" (name: &str) => format!(
        "`{name}` is not a type here: a part list's types are concrete, resolved where the list \
         is declared, so it cannot have type variables; write the part at the call"
    );
    /// A part list named inside a part, where a type goes.
    call_over_parts_in_part = "call-over:parts-in-part" (name: &str) => format!(
        "`{name}` is a part list, which stands for alternatives: write it as an alternative of \
         its own (`over {name} | (Str, Json)`), not inside a part"
    );
    /// A listed type that selects no arm at a position.
    call_over_no_such_arm = "call-over:no-such-arm" (part: &dyn std::fmt::Display, position: &str, ty: &dyn std::fmt::Display) => format!(
        "`{part}` selects no arm of {position}, whose type is `{ty}`"
    );
    /// A cell claimed by two explicit alternatives.
    call_over_overlap = "call-over:overlap" (cell: &str) => format!(
        "this alternative claims {cell}, which an earlier one already claims: each cell is \
         claimed by one alternative written without `*`"
    );
    /// `*` alone with an opaque position.
    call_over_no_diagonal = "call-over:no-diagonal" () =>
        "a `*` alone takes every arm the positions share, and a value of a type variable or \
         `Any` shares none: write a part per position, `(*, T)`";
    /// An alternative with `*` none of whose leaves is left.
    call_over_dead_alternative = "call-over:dead-alternative" () =>
        "the alternatives before this one already claim every cell it would: remove it";
    /// Cells no alternative claims, and no `else`.
    call_over_unclaimed = "call-over:unclaimed" (cells: &str) => format!(
        "no alternative claims {cells}: add an alternative, or an `else {{ … }}` for the rest"
    );
    /// An `else` with no cell left for it.
    call_over_dead_else = "call-over:dead-else" () =>
        "the alternatives claim every cell, so this `else` can never run: remove it";
    /// An evaluation-order rule an `over` call breaks.
    call_over_order = "call-over:order" (what: &str) => format!(
        "an `over` call tests its union arguments before the call runs, which would evaluate \
         {what} out of the order it is written in: bind it to a name first (`let v = …`)"
    );
    /// The same place at two positions.
    call_over_same_subject = "call-over:same-subject" (place: &str) => format!(
        "`{place}` is at two union positions of this `over` call, and the second test would see \
         the first one's narrowing: bind a copy to a name first"
    );
    /// [over-fn-value] `f over P` anywhere but as a call's argument.
    call_over_fn_value_place = "call-over:fn-value-place" () =>
        "`f over P` stands for a lambda, and only as a call's argument, where the parameter it is \
         passed to types it: elsewhere write the lambda, `(x) -> f(x) over A | B`";
    /// [over-fn-value] `f over P` at a parameter whose function type is not
    /// known when the argument is checked; `why` says what is missing.
    call_over_fn_value_untyped = "call-over:fn-value-untyped" (why: &dyn std::fmt::Display) => format!(
        "cannot tell how many parameters `f over P` takes, or their types: {why}; pass the \
         argument that binds the types before it, or write the lambda with its parameter types, \
         `(x: A | B) -> f(x) over A | B`"
    );
    /// [over-fn-value] `f over P` whose call consumes an argument the slot's
    /// function type keeps.
    call_over_fn_value_consumes = "call-over:fn-value-consumes" (index: &usize) => format!(
        "the function this `f over P` calls consumes its argument {index}, and the parameter it \
         is passed to keeps its arguments (the caller retains them): write the lambda, passing \
         a `copy(…)` of it, or take a function type that consumes it (`(v: T) => !v -> R`)"
    );
    /// [over-fn-value] `f over P` at a position that carries a function's
    /// identity.
    call_over_fn_value_identity = "call-over:fn-value-identity" () =>
        "this position carries the function's identity in a type, and `f over P` is a lambda, \
         which has none: declare a function whose body is the `over` call (`fn key_eq(a: Json | \
         Str, b: Json | Str) -> Bool { return eq(a, b) over Key else { false } }`) and pass it by \
         name";
    /// A part per position at a variadic call.
    call_over_variadic = "call-over:variadic" () =>
        "this call is variadic, so its union positions are as many as its arguments: write one \
         part for them all, without parentheses (`over Json | Str`)";
    /// A leaf's call that resolves no function.
    call_over_no_call = "call-over:no-call" (name: &str, cell: &str) => format!(
        "no `{name}` takes {cell}, which this `over` call carves out: declare one, or name a \
         part that one takes"
    );

    // [iter-fn]
    /// An `iter fn` whose body does not begin with its `state` block.
    iter_fn_missing_state = "iter-fn:missing-state" () =>
        "an `iter fn` names its iterator struct: begin the body with `state Name { … }`";
    /// An `iter fn`'s `state` block without the iterator struct's name.
    iter_fn_unnamed_state = "iter-fn:unnamed-state" () =>
        "an `iter fn`'s `state` block names the iterator struct: `state Name { … }`";
    /// An `iter fn`'s state field without an initializer.
    iter_fn_state_missing_initializer = "iter-fn:state-missing-initializer" (field: &str) => format!(
        "`state` field `{field}` needs an initializer: it is evaluated once, when the \
         pass is minted"
    );

    // [linear-generics]
    /// `canbe` on a type parameter of a declaration that cannot take one.
    linear_generics_canbe_type_param_unsupported = "linear-generics:canbe-type-param-unsupported" () =>
        "`canbe` on a type parameter is only supported on functions, structs and qualifiers";

    // [generic-canbe-mut]
    /// `!canbe` followed by something other than `Mut`.
    generic_canbe_mut_not_mut = "generic-canbe-mut:not-mut" (name: &str) => format!(
        "only `Mut` may follow `!canbe` on a type parameter, found `{name}`"
    );

    // [linear-opaque]
    /// `linear intrinsic` not followed by `type`.
    linear_opaque_linear_intrinsic_not_type = "linear-opaque:linear-intrinsic-not-type" (found: &str) => format!(
        "`linear` before `intrinsic` declares an opaque linear type, so `type` must \
         follow: `linear intrinsic type Reply<T>` (found {found})"
    );

    // [mod-export]
    /// `export` before an `import`.
    mod_export_export_import = "mod-export:export-import" () =>
        "`export` cannot precede an `import`: a module states what *it* declares, and \
         there is no re-export — import the original name where you need it";
    /// `export` before a `refn`.
    mod_export_export_refn = "mod-export:export-refn" () =>
        "`export` cannot precede a `refn`: a refinement travels with the qualifier whose \
         claim it is about, so it is visible wherever that qualifier is";
    /// `export` before a `rename`.
    mod_export_export_rename = "mod-export:export-rename" () =>
        "`export` cannot precede a `rename`: a rename is a name for this file's own use, \
         not a declaration — export the function it names instead";

    // [mod-namespace]
    /// A namespace name followed by neither `{` nor `...`.
    mod_namespace_expected_body = "mod-namespace:expected-body" (name: &str, found: &str) => format!(
        "expected `{{` or `...` after the namespace name `{name}`, found {found}"
    );
    /// A `namespace` block whose `}` is missing.
    mod_namespace_unterminated = "mod-namespace:unterminated" (name: &str) => format!(
        "unterminated `namespace {name}`: expected `}}`"
    );

    // [name-casing]
    /// A type's name that starts lowercase.
    name_casing_type_name_lowercase = "name-casing:type-name-lowercase" (what: &str) => format!(
        "{what} names must start with an uppercase letter"
    );
    /// A value's name that starts uppercase.
    name_casing_value_name_uppercase = "name-casing:value-name-uppercase" (what: &str) => format!(
        "{what} names must not start with an uppercase letter"
    );

    // [name-reserved]
    /// An identifier written in source that ends in `_` (and is not `_`).
    name_reserved_trailing_underscore = "name-reserved:trailing-underscore" (name: &str) => {
        let trimmed = name.trim_end_matches('_');
        let fix = if trimmed.is_empty() { "the placeholder `_`".to_string() } else { format!("`{trimmed}`") };
        format!(
            "`{name}` ends in `_`, which Salvo reserves for the names the compiler makes; \
             drop the trailing `_` (write {fix}) or choose another name"
        )
    };

    // [net-noremote]
    /// `noremote` before a declaration that is not a type.
    net_noremote_not_before_type = "net-noremote:not-before-type" () =>
        "`noremote` keeps a *type* off the wire, so it precedes a `struct` or `type` \
         declaration — a function, handler or effect has no wire form to refuse";

    // [obligation-by]
    /// `by @x@y`, which says both readings of `by`.
    obligation_by_double_at = "obligation-by:double-at" () =>
        "`by @x@y` says both readings: `by @x` is the module `x`, `by x@y` the comptime \
         fn `x` of module `y`";

    // [platform-fn]
    /// A top-level `fn` without a body.
    platform_fn_missing_body = "platform-fn:missing-body" (name: &str) => format!(
        "`fn {name}` has no body: write one, or declare it `platform fn {name}` for the \
         host to implement"
    );
    /// A `platform fn` with a body.
    platform_fn_has_body = "platform-fn:has-body" (name: &str) => format!(
        "`platform fn {name}` has a body: a platform fn is implemented by the host, so it \
         is a signature only"
    );

    // [platform-iterable]
    /// `iterable platform` not followed by `type`.
    platform_iterable_not_before_type = "platform-iterable:not-before-type" (found: &str) => format!(
        "expected `type` after `iterable platform`, found {found}: native iteration is a \
         claim about a host type, so it belongs on a `platform type`"
    );

    // [platform-threadsafe]
    /// `threadsafe platform` followed by neither `handler` nor `type`.
    platform_threadsafe_not_before_handler_or_type = "platform-threadsafe:not-before-handler-or-type" (found: &str) => format!(
        "expected `handler` or `type` after `threadsafe platform`, found {found}: the \
         thread-safety contract is a claim about a host class, so it belongs on a \
         `platform handler` or a `platform type`"
    );

    // [platform-type]
    /// `linear platform` not followed by `type`.
    platform_type_linear_platform_not_type = "platform-type:linear-platform-not-type" (found: &str) => format!(
        "`linear platform` declares a linear host handle, so `type` must follow: `linear \
         platform type HostIn` (found {found})"
    );
    /// A `platform type` written as an alias.
    platform_type_alias = "platform-type:alias" (name: &str) => format!(
        "`platform type {name}` cannot be an alias: a platform type is an opaque handle \
         to the host class of the same name"
    );

    // [qual-const]
    /// A qualifier constant that interpolates.
    qual_const_interpolated = "qual-const:interpolated" () =>
        "a constant in a qualifier cannot interpolate";

    // [qual-depend]
    /// A value slot on a declaration that is not a qualifier.
    qual_depend_value_slot_outside_qualifier = "qual-depend:value-slot-outside-qualifier" () =>
        "a value slot belongs to a qualifier, not a type: only a claim can depend on \
         another value";

    // [qual-refn]
    /// A `refn` that declares effects.
    qual_refn_effects = "qual-refn:effects" (name: &str) => format!(
        "a refinement cannot declare effects: `refn {name}` only states what is known \
         about the arguments afterwards, so write `=> param: +Qual` here"
    );
    /// A `refn` that declares a return type.
    qual_refn_return_type = "qual-refn:return-type" (name: &str, param: &str) => format!(
        "a refinement cannot declare a return type: `refn {name}` refines an existing \
         function's deductions, and the function decides what it returns; write `=> \
         {param}: +Qual` (or `-> {param} is Qual` for a Bool predicate)"
    );
    /// A `refn` without a deduction clause.
    qual_refn_missing_deductions = "qual-refn:missing-deductions" (name: &str, param: &str) => format!(
        "expected a deduction clause in `refn {name}`, e.g. `=> {param}: +Qual`: a \
         refinement exists to state one"
    );
    /// A `refn` entry that names no qualifier.
    qual_refn_empty_entry = "qual-refn:empty-entry" (param: &str) => format!(
        "`{param}` states nothing: a refinement entry adds or removes qualifiers, e.g. \
         `[{param}: +Qual]`"
    );
    /// A `refn` qualifier written without `+` or `-`.
    qual_refn_unsigned_qualifier = "qual-refn:unsigned-qualifier" (name: &str) => format!(
        "a refinement's qualifiers need a sign: write `+{name}` if the call establishes \
         it or `-{name}` if it invalidates it (a plain name would mean \"only this \
         survives\", which is the function's own deduction to make)"
    );

    // [qual-refn-narrow]
    /// A narrower parameter the refinement says nothing about.
    qual_refn_narrow_other_param = "qual-refn-narrow:other-param" (refn: &str, param: &str) => format!(
        "`refn {refn}` writes a narrower type for `{param}` than the function it refines, \
         but states nothing about `{param}`: a precondition is read on the parameter it \
         is stated about, so write it there, or drop the extra qualifier"
    );

    // [qual-refn-scope]
    /// A `refn` outside the qualifier it refines.
    qual_refn_scope_top_level_refn = "qual-refn-scope:top-level-refn" (name: &str) => format!(
        "a top-level `refn` is written in the file that declares what it states: the type of the \
         parameter it refines, or the qualifier whose claim it names, and this file declares \
         neither for `refn {name}`: write it beside that declaration"
    );

    // [qual-refn-type]
    /// A type's refinement stating about a parameter of another type.
    qual_refn_type_other_subject = "qual-refn-type:other-subject" (ty: &str, param: &str, written: &dyn std::fmt::Display) => format!(
        "a refinement in `{ty}`'s body states what a call does to a `{ty}`, but `{param}` \
         is a `{written}`: move it to the body of the type it is about"
    );
    /// A type's refinement naming a qualifier its author is not trusted with.
    qual_refn_type_foreign_qualifier = "qual-refn-type:foreign-qualifier" (ty: &str, verb: &str, q: &str) => format!(
        "`{ty}`'s body cannot {verb} `{q}`: a type may refine a generic claim (`for T`) \
         or one declared in its own file, and `{q}` is about one particular type \
         declared elsewhere; state it in `{q}`'s body instead"
    );
    /// Something other than a `refn` in an opaque type's body.
    qual_refn_type_only_refns = "qual-refn-type:only-refns" (found: &str) => format!(
        "expected `refn` or `}}` in a type's body, found {found}: an opaque type's body \
         holds refinements only"
    );

    // [type-union-body]
    /// A body on an alias that does not name a union.
    type_union_body_not_a_union = "type-union-body:not-a-union" (name: &str) => format!(
        "`{name}` is another name for one type, and an alias like that has no body: a \
         body is for a named union (`type {name} = A | B {{ … }}`), an opaque type or a \
         struct. Declare the functions at top level"
    );
    /// Something other than a `fn` or a `refn` in a named union's body.
    type_union_body_only_fns = "type-union-body:only-fns" (found: &str) => format!(
        "expected `fn`, `refn` or `}}` in a named union's body, found {found}: the body \
         holds the union's functions and refinements, and its data is in its arms"
    );

    // [qual-value-arg]
    /// A slot declared in the `<…>` list instead of a `(…)` block.
    qual_value_arg_slot_in_generics = "qual-value-arg:slot-in-generics" () =>
        "a slot is declared in a `(…)` block after the type generics — `Sorted<T>(?cmp: \
         (T, T) -> Int)` — not in the `<…>` list";
    /// A `?` value argument in the `<…>` list instead of a `(…)` block.
    qual_value_arg_value_arg_in_generics = "qual-value-arg:value-arg-in-generics" () =>
        "`?` names a value argument, which lives in a `(…)` block after the type \
         generics: `Sorted(?cmp)`, `Heap<Person>(?cmp)`";

    // [qual-whynot]
    /// A `whynot?` whose argument is not an `is` test.
    qual_whynot_not_is_test = "qual-whynot:not-is-test" () =>
        "`whynot?` explains an `is` test — `whynot?(port is InRange(1, 65535))`";

    // [type-query]
    /// The `type` diagnostic a `type?(place)` reports: the place's current
    /// type.
    type_query_type = "type-query:type" (place: &dyn std::fmt::Display, ty: &dyn std::fmt::Display) => format!(
        "type of `{place}`: {ty}"
    );
    /// A `type?` whose argument is not a place.
    type_query_not_a_place = "type-query:not-a-place" () =>
        "`type?` reports the type of a place — a local, a field path such as \
         `parsing.pos`, or a destructured binding: bind this value to a local first";

    // [type-assert]
    /// A type assertion whose type is not the place's.
    type_assert_mismatch = "type-assert:mismatch" (place: &dyn std::fmt::Display, actual: &dyn std::fmt::Display, expected: &dyn std::fmt::Display, note: &dyn std::fmt::Display) => format!(
        "`{place}` is `{actual}`, not `{expected}`{note}"
    );
    /// A type assertion whose list adds or drops a qualifier.
    type_assert_signed = "type-assert:signed" () =>
        "`type!(x: T)` checks the whole type `x` has and changes nothing: write the \
         type itself, without `-` or `+` (a drop is `x ::= -Q`, a test `x is Q`)";
    /// A type assertion on something that is not a place.
    type_assert_not_a_place = "type-assert:not-a-place" () =>
        "`type!(x: T)` checks the type of a place — a local, a field path such as \
         `parsing.pos`, or a destructured binding: bind this value to a local first";
    /// A `:` after the condition of `assert!`.
    type_assert_in_assert = "type-assert:in-assert" () =>
        "`assert!` takes a condition and a message, and `x: T` is no condition: to check the \
         type of a place at compile time, write `type!(x: T)`";
    /// A type assertion with a message.
    type_assert_message = "type-assert:message" () =>
        "`type!(x: T)` is checked when compiling and never fails at run time, so it \
         takes no message";

    // [proj-type]
    /// A comma between a projection's roots (`T in (t, s)`): a projection
    /// that may be in one of several places names them with `|`.
    proj_type_roots_comma = "proj-type:roots-comma" () =>
        "a projection that may be in one of several places names them with `|`: \
         `T in (t | s)`";
    /// Something other than a root after a projection's `in`.
    proj_type_expected_root = "proj-type:expected-root" (found: &str) => format!(
        "expected a root after `in`, found {found}: a projection names the local or \
         parameter it is in (`T in list`), several bracketed (`T in (a | b)`), a slot \
         (`T in ?root`) or the constant root (`Str in const`)"
    );
    /// [proj-root-path] A subscript in a root's path (`T in t.members[0]`).
    proj_root_path_dynamic_step = "proj-root-path:dynamic-step" (path: &str) => format!(
        "a root's path names fields and tuple positions only (`T in {path}`): a subscript \
         is a different place at each use, so the root is the place it subscripts"
    );
    /// [proj-root-path] A path root on a platform or intrinsic fn.
    proj_root_path_platform = "proj-root-path:platform" (path: &str) => format!(
        "a platform fn's projection names a whole parameter: its host answers a place in \
         it, so write the parameter `{}` rather than `{path}`",
        path.split('.').next().unwrap_or(path)
    );
    /// [proj-mixed] An `is` test of a projection's roots on a value that is no
    /// union (`v is Str in xs` with `v: Str in (xs | None)`).
    proj_mixed_is_path = "proj-mixed:is-path" (ty: &dyn std::fmt::Display) => format!(
        "this value is a `{ty}`, one value whatever path it came by, so which of its roots it \
         is in is not known at run time and cannot be tested: to branch on it, declare a \
         union over the root with an arm for each case (`type Text(l) = View (Str in l) | \
         Owned Str`) and give the value that type"
    );
    /// [proj-mixed] An `is` test of the type a value owned on some path has
    /// on either path (`v is Str` with `v: Str in (xs | None)`).
    proj_mixed_always_true = "proj-mixed:always-true" (ty: &dyn std::fmt::Display, base: &dyn std::fmt::Display) => format!(
        "this test is always true: a `{ty}` is a `{base}` whether it was borrowed or owned, so the \
         test says nothing of which path it took. To branch on that, declare a union over the \
         root with an arm for each case (`type Text(l) = View (Str in l) | Owned Str`) and give the \
         value that type"
    );
    /// [proj-mixed] An `is` test naming a root that is no local in scope.
    proj_mixed_unknown_root = "proj-mixed:unknown-root" (name: &str) => format!(
        "`{name}` names no local here, so it cannot be a root: `is T in {name}` tests \
         for a projection into a local or parameter in scope (`is T in _` for any root)"
    );
    /// A projection written over a projection (`(T in a) in b`).
    proj_type_nested_in = "proj-type:nested-in" () =>
        "a projection of a projection is a chain, its links joined by `&` innermost \
         first: write `T in a & b`";
    /// A `?` right after a projection's roots (`T in list?`).
    proj_type_optional_unbracketed = "proj-type:optional-unbracketed" (ty: &str) => format!(
        "an optional projection is bracketed: `({ty})?`; a `?` after a root reads as \
         if it applied to the root"
    );

    // [proj-root-slot]
    /// A struct root written as one of several places (`Two(t | s)`) with
    /// something other than a place among them (`?r`, `None`, a type).
    proj_root_slot_one_of_not_a_place = "proj-root-slot:one-of-not-a-place" () =>
        "a struct root that may be one of several places names each by a local or \
         parameter: `Two(t | s)`";
    /// Places written one-of (`t | s`) where no struct root stands: a
    /// qualifier's or a fn slot's value argument.
    proj_root_slot_one_of_not_a_root = "proj-root-slot:one-of-not-a-root" () =>
        "`t | s` says a struct root may be one of several places, so it is written only \
         where a struct's roots are, first in its round brackets: `Two(t | s)`";

    // [proj-query]
    /// The `proj` diagnostic a `proj?(place)` reports: each root of the
    /// value, where it sits and whether it is live or poisoned (`roots`), or
    /// `None`.
    proj_query_roots = "proj-query:roots" (place: &dyn std::fmt::Display, roots: &dyn std::fmt::Display) => format!(
        "proj of `{place}`: {roots}"
    );
    /// A `proj?` whose argument is not a place.
    proj_query_not_a_place = "proj-query:not-a-place" () =>
        "`proj?` reports the roots of a place — a local, a field path such as \
         `parsing.pos`, or a destructured binding: bind this value to a local first";

    // [proj-root-subst]
    /// An internal error, checked in debug builds only: a root a binding's
    /// type names is not among the roots its fate links reach.
    proj_root_subst_uncovered = "proj-root-subst:uncovered" (name: &dyn std::fmt::Display, root: &dyn std::fmt::Display, ty: &dyn std::fmt::Display) => format!(
        "internal error: the type of `{name}` ({ty}) names the root `{root}`, which its \
         fate links do not reach"
    );
    /// [proj-entry-gate] An expression typed with a projection that names no
    /// root, in a body that checked (debug builds).
    proj_root_subst_rootless = "proj-root-subst:rootless" (ty: &dyn std::fmt::Display) => format!(
        "internal error: this expression's type ({ty}) holds a projection that names no \
         root: a type says where its values are"
    );

    // [proj-assert]
    /// A root assertion whose roots are not the value's live roots.
    proj_assert_mismatch = "proj-assert:mismatch" (place: &dyn std::fmt::Display, actual: &dyn std::fmt::Display, expected: &dyn std::fmt::Display, report: &dyn std::fmt::Display) => format!(
        "the live roots of `{place}` are {actual}, not {expected} ({report})"
    );
    /// A root assertion on something that is not a place.
    proj_assert_not_a_place = "proj-assert:not-a-place" () =>
        "`proj!(x: roots)` checks the roots of a place — a local, a field path such as \
         `parsing.pos`, or a destructured binding: bind this value to a local first";
    /// A root assertion naming a root that is no local in scope.
    proj_assert_unknown_root = "proj-assert:unknown-root" (name: &str) => format!(
        "`{name}` names no local here, so it cannot be a root: `proj!(x: roots)` lists \
         the locals the value is a projection of"
    );
    /// A root assertion on a value that is gone (moved, taken, moved out of).
    proj_assert_gone = "proj-assert:gone" (place: &dyn std::fmt::Display, report: &dyn std::fmt::Display) => format!(
        "`{place}` is gone here ({report}), so it has no roots to assert: `proj?({place})` shows \
         what happened to it"
    );
    /// A root assertion whose roots are separated by commas.
    proj_assert_comma = "proj-assert:comma" () =>
        "the roots in `proj!(x: roots)` are separated by spaces, as qualifiers are: `proj!(x: a b)`";
    /// A root assertion with a message.
    proj_assert_message = "proj-assert:message" () =>
        "`proj!(x: roots)` is checked when compiling and never fails at run time, so it \
         takes no message";

    // [struct-field-canbe-mut]
    /// `canbe` on a field type followed by something other than `Mut`.
    struct_field_canbe_mut_not_mut = "struct-field-canbe-mut:not-mut" (name: &str) => format!(
        "only `Mut` may follow `canbe` on a field type, found `{name}`"
    );

    // [expr-wrap]
    /// A line that begins with a binary operator directly after a `}`, where
    /// it does not continue the expression above.
    expr_wrap_after_brace = "expr-wrap:after-brace" (op: &str) => format!(
        "a line that begins with `{op}` continues the expression above it, but not past a `}}`: \
         write `{op}` at the end of the line above, or put the expression it continues in \
         parentheses"
    );
    /// An equality, comparison, arithmetic, `is`, `as!`/`as?` or union `|`
    /// operator at the end of a line, outside brackets: it does not continue
    /// onto the next.
    expr_wrap_tier3_trailing = "expr-wrap:tier3-trailing" (op: &str) => format!(
        "`{op}` cannot end a line: outside parentheses only `|>`, `?>`, `?:`, `||` and `&&` \
         continue an expression onto the next line; keep the expression on one line, or put \
         it in parentheses, inside which it may break anywhere"
    );
    /// A line that begins with an equality, comparison, arithmetic, `is`,
    /// `as!`/`as?` or union `|` operator after an expression, outside
    /// brackets: it does not continue the line above.
    expr_wrap_tier3_leading = "expr-wrap:tier3-leading" (op: &str) => format!(
        "a line cannot begin with `{op}`: outside parentheses only `|>`, `?>`, `?:`, `||` and \
         `&&` continue the line above; keep the expression on one line, or put it in \
         parentheses, inside which it may break anywhere"
    );
    /// A union type's `|` at the end of a line, or beginning one, outside
    /// brackets.
    expr_wrap_union_type_line = "expr-wrap:union-type-line" (leading: bool) => format!(
        "a union type's `|` cannot {} a line outside parentheses: keep the union on one line, \
         or put it in parentheses, `(` before its first arm and `)` after its last, inside \
         which it may break before each `|`",
        if leading { "begin" } else { "end" }
    );

    // [stmt-line]
    /// A statement, or a top-level declaration, that begins on the line of
    /// the one before it.
    stmt_line_same_line = "stmt-line:same-line" (what: &str) => format!(
        "a {what} starts on its own line: put this one on a new line (Salvo has no {what} \
         separator)"
    );
    /// A `;`, which Salvo does not have.
    stmt_line_semicolon = "stmt-line:semicolon" () =>
        "Salvo has no `;`: a statement ends at the end of its line, so put the next one on a new \
         line";
    // [flow-join]
    /// A loop body whose walks did not settle within the cap (a compiler bug).
    flow_join_loop_unsettled = "flow-join:loop-unsettled" (cap: usize) => format!(
        "internal: what this loop's body knows at its head was still changing after {cap} \
         walks, so the checker cannot tell what the body may assume on every turn: please \
         report this program"
    );
    // [union-model]
    /// A union that no declared or free union holds, built in a program with no diagnostic (a
    /// compiler bug).
    union_model_recovered = "union-model:recovered" () =>
        "internal: the checker built a union that no declared or free union holds in a program \
         it accepts: please report this program";
    // [loop-do]
    /// A `do` whose body is not followed, on its line, by `while cond`.
    loop_do_missing_while = "loop-do:missing-while" () =>
        "a `do` loop is written `do { … } while cond` or `do ... while cond`: its `while` and \
         condition follow the body's `}` (or the `...`) on the same line";
    /// An `else` after a `do` loop.
    loop_do_else = "loop-do:else" () =>
        "a `do` loop has no `else`: its body always runs at least once";
    /// A `do` loop where a value is expected.
    loop_do_value = "loop-do:value" () =>
        "a `do` loop is a statement and has no value: write it on a line of its own, and \
         compute the value in a variable it assigns";
    /// An `is` binding in a `do` loop's condition.
    loop_do_binding = "loop-do:binding" () =>
        "a `do` loop's condition is tested after its body, so a name it binds would be read by \
         nothing: drop the name (`x is T`), or test with a `while` whose body reads it";

    /// A terminal `...` body's first statement written on its head's line:
    /// the head ends that line's statement. `fix` is the statement with its
    /// body in braces, where it can be shown.
    stmt_line_after_terminal = "stmt-line:after-terminal" (fix: Option<&str>) => match fix {
        Some(fix) => format!(
            "a terminal `...` ends its line's statement, and the body it takes starts on the next \
             line: to keep the body on this line, write `{fix}`"
        ),
        None => "a terminal `...` ends its line's statement, and the body it takes starts on the \
                 next line: to keep the body on this line, write it in braces, `{ … }`, in place \
                 of the `...`"
            .to_string(),
    };

    // [struct-opaque]
    /// `opaque` before a declaration that is not a `struct`.
    struct_opaque_not_before_struct = "struct-opaque:not-before-struct" () =>
        "`opaque` hides a struct's fields outside its module, so it precedes a `struct` \
         declaration";

    // [syntax-expected]
    /// A token other than the one the grammar requires here.
    syntax_expected_token = "syntax-expected:token" (expected: &str, found: &str) => format!(
        "expected {expected}, found {found}"
    );
    /// A space or a line break between a name and the `(` of its argument
    /// list: a call's, a declaration's parameters, a qualifier's or a type's
    /// value arguments.
    syntax_space_before_args = "syntax-space:before-args" (name: &str) => format!(
        "no space or line break may come between a name and the `(` of its arguments or \
         parameters: write `{name}(`"
    );
    /// A space or a line break between a name and the `<` of its type
    /// arguments or type parameters.
    syntax_space_before_type_args = "syntax-space:before-type-args" (name: &str) => format!(
        "no space or line break may come between a name and the `<` of its type arguments or \
         type parameters: write `{name}<`"
    );
    /// A space or a line break between a compiler-known name and the `!` or
    /// `?` that ends it (`assert !(x)`, `type ?(x)`, `replyto ! k(…)`).
    syntax_space_inside_name = "syntax-space:inside-name" (name: &str) => format!(
        "`{name}` is one name: no space or line break may come inside it, write `{name}`"
    );
    /// A space or a line break between the tokens of an operator the parser
    /// reads from two (`a ? : 0`, `p ? .f`, `x ? > f(_)`, `b ! is Q`, `x as !
    /// Q`, `Int[ ]`).
    syntax_space_inside_operator = "syntax-space:inside-operator" (op: &str) => format!(
        "`{op}` is one operator: no space or line break may come inside it, write `{op}`"
    );
    /// A qualifier written against what it qualifies: a `(` touching its
    /// name that holds a type rather than its arguments (`Mut(Str)`), or the
    /// type touching its arguments' `)` (`InRange(0, 9)Int`): then `qual` is
    /// the fix, `InRange(0, 9) Int`.
    syntax_space_qualifier_touching = "syntax-space:qualifier-touching" (qual: &str, paren: bool) => if paren {
        format!(
            "`{qual}(` reads as `{qual}`'s arguments, but a type follows: a space separates a \
             qualifier from the type it qualifies, `{qual} (…)`"
        )
    } else {
        format!("a space separates a qualifier from the type it qualifies: write `{qual}`")
    };
    /// An identifier was required.
    syntax_expected_identifier = "syntax-expected:identifier" (found: &str) => format!(
        "expected identifier, found {found}"
    );
    /// `intrinsic` followed by something it cannot modify.
    syntax_expected_after_intrinsic = "syntax-expected:after-intrinsic" (found: &str) => format!(
        "expected `type`, `fn`, `qualifier`, or `handler` after `intrinsic`, found {found}"
    );
    /// `provenance` not followed by `qualifier`.
    syntax_expected_after_provenance = "syntax-expected:after-provenance" (found: &str) => format!(
        "expected `qualifier` after `provenance`, found {found}"
    );
    /// A token that starts no top-level declaration.
    syntax_expected_item = "syntax-expected:item" (found: &str) => format!(
        "expected item, found {found}"
    );
    /// A contextual keyword was required.
    syntax_expected_word = "syntax-expected:word" (word: &str, found: &str) => format!(
        "expected `{word}`, found {found}"
    );
    /// `platform` followed by something it cannot modify.
    syntax_expected_after_platform = "syntax-expected:after-platform" (found: &str) => format!(
        "expected `handler`, `fn` or `type` after `platform`, found {found}: a platform \
         declaration is a host implementation of a Salvo effect (`platform handler`), of \
         one function (`platform fn`), or a host object's handle (`platform type`)"
    );
    /// A function type's effect list not followed by `->`.
    syntax_expected_fn_type_arrow = "syntax-expected:fn-type-arrow" () =>
        "expected `->` after effect list in function type";
    /// An `is` not followed by a type.
    syntax_expected_type_after_is = "syntax-expected:type-after-is" (found: &str) => format!(
        "expected type after `is`, found {found}"
    );
    /// A token that starts no expression.
    syntax_expected_expression = "syntax-expected:expression" (found: &str) => format!(
        "expected expression, found {found}"
    );
    /// Tokens left over after an interpolation's expression.
    syntax_expected_in_interpolation = "syntax-expected:in-interpolation" (found: &str) => format!(
        "unexpected {found} in string interpolation"
    );

    // [test-kind]
    /// An implicit parameter on a test.
    test_kind_implicit_param = "test-kind:implicit-param" () =>
        "a test's parameters are given by its kind, not found: an implicit parameter has nothing to fill it";
    /// A test kind no visible `comptime fn` names.
    test_kind_unknown = "test-kind:unknown" (name: &str, hint: &str) => format!(
        "no test kind `{name}`: `test {name} \"…\"` stamps a `comptime fn {name}(test: Test, …)` the file can see{hint}"
    );
    /// A test kind two visible modules declare.
    test_kind_ambiguous = "test-kind:ambiguous" (name: &str, places: &str) => format!(
        "`{name}` is a test kind in several modules ({places}): import only one"
    );
    /// An argument the kind has no parameter for.
    test_kind_unknown_argument = "test-kind:unknown-argument" (kind: &str, arg: &str, known: &str) => format!(
        "test kind `{kind}` takes {known}, not `{arg}`"
    );
    /// A kind argument without a default, not given.
    test_kind_missing_argument = "test-kind:missing-argument" (kind: &str, arg: &str) => format!(
        "test kind `{kind}` needs `{arg}=…`: it has no default"
    );
    /// A kind argument that is not a constant.
    test_kind_argument_not_constant = "test-kind:argument-not-constant" (arg: &str) => format!(
        "`{arg}` must be a constant — a number, string, character, boolean or `None` — since the runner reads it before anything runs"
    );
    /// A `runtime` that is not one of the two runtimes.
    test_kind_runtime = "test-kind:runtime" () =>
        "a test kind's `runtime` must be the string literal \"threaded\" or \"virtual\"";
    /// A parameter type with several slotted qualifiers.
    test_kind_slots_several = "test-kind:slots-several" (ty: &dyn std::fmt::Display) => format!(
        "`{ty}` has several qualifiers with value slots: a parameter's generator takes the slots of one"
    );

    // [test-decl]
    /// `export` before a `test`.
    test_decl_exported_test = "test-decl:exported-test" () =>
        "`export` cannot precede a `test`: a test is run, never referenced, so there is \
         nothing to make visible";
    /// A test whose name is not a string literal.
    test_decl_name_not_string = "test-decl:name-not-string" (found: &str) => format!(
        "a test's name must be a string literal, found {found}"
    );
    /// A test whose name interpolates.
    test_decl_interpolated_name = "test-decl:interpolated-name" () =>
        "a test's name must be a plain string literal: `salvo test` lists and filters \
         tests without running them, so an interpolated name could not be known";

    // [throw-try]
    /// A `try` not followed by a block.
    throw_try_missing_block = "throw-try:missing-block" () =>
        "`try` takes a block: `try { ... }` (or `try ...`)";

    // [type-alias]
    /// A `linear` type alias.
    type_alias_linear_alias = "type-alias:linear-alias" () =>
        "an alias cannot be linear: the obligation belongs to the type itself, so write \
         `linear intrinsic type` (or `linear struct`) where it is declared";

    // [type-literal]
    /// A literal type that interpolates.
    type_literal_interpolated = "type-literal:interpolated" () =>
        "a literal type cannot interpolate";
    /// A float literal used as a type.
    type_literal_float = "type-literal:float" () =>
        "a float cannot be a literal type: equality on floats does not name a value";

    // [type-array]
    /// `Array` written with other than one type argument.
    type_array_arity = "type-array:arity" () =>
        "an array type takes exactly one type argument, its element type: `Array<T>`";
    /// A declaration named `Array`.
    type_array_reserved_name = "type-array:reserved-name" (what: &str) => format!(
        "a {what} cannot be named `Array`: the name is the array type's, `Array<T>`, \
         wherever a type is written"
    );

    // [waitfor-effect]
    /// `waitfor` in an effect list.
    waitfor_effect_declared = "waitfor-effect:declared" () =>
        "`waitfor` is not a declarable effect: occupancy is inferred (a wait needs no \
         capability): delete it from this list";

    // [when-condition]
    /// A `when` branch after its `else`.
    when_condition_else_not_last = "when-condition:else-not-last" () =>
        "`else` is the last branch of a `when`: it runs when no condition above it held";
    /// A subject-less `when` without an `else`.
    when_condition_missing_else = "when-condition:missing-else" () =>
        "a subject-less `when` must end with an `else`: `when` is always exhaustive, and \
         with no subject the `else` is what makes it so (use `if`/`elif` when there is \
         nothing to fall back to)";
    /// A `when` with only an `else`.
    when_condition_only_else = "when-condition:only-else" () =>
        "a `when` with only an `else` has nothing to decide: write the block on its own";

    // [when-exhaustive]
    /// An `else` on a `[when]` with a subject.
    when_exhaustive_comptime_when_else = "when-exhaustive:comptime-when-else" (remedy: &str) => format!(
        "a `[when]` with a subject takes no `else`, as a `when` with one does not: {remedy}"
    );

    // [when-union-subject]
    /// An `else` on a `when` over a subject.
    when_union_subject_else = "when-union-subject:else" () =>
        "`when` over a subject is exhaustive over the union's arms, so it takes no \
         `else`: drop the subject to write a condition chain (`when { cond { … } else { … \
         } }`)";

    // ===== desugar =====

    // [iter-fn]
    /// An `iter fn` without a body.
    iter_fn_missing_body = "iter-fn:missing-body" () =>
        "an `iter fn` needs a body: it *is* the `next` the compiler would otherwise \
         generate";
    /// An `iter fn` with implicit parameters.
    iter_fn_implicit_params = "iter-fn:implicit-params" () =>
        "an `iter fn` cannot take implicit parameters yet: write the iterator struct and \
         its `next` by hand, or take the iterator as a concrete type";
    /// An `iter fn` with a variadic parameter.
    iter_fn_variadic_param = "iter-fn:variadic-param" (param: &str) => format!(
        "an `iter fn` cannot take a variadic parameter (`...{param}`): the iterator \
         struct holds each parameter as a field"
    );
    /// An `iter fn` parameter whose type is not a named type.
    iter_fn_unnamed_param_type = "iter-fn:unnamed-param-type" (param: &str) => format!(
        "an `iter fn`'s parameter `{param}` must be a named type — the iterator struct \
         holds it as a field; wrap an array, tuple or union in a struct of your own"
    );
    /// An `iter fn` parameter with a qualifier.
    iter_fn_qualified_param = "iter-fn:qualified-param" (qualifier: &str, param: &str) => format!(
        "an `iter fn`'s parameter is read, not advanced: drop the `{qualifier}` from \
         `{param}` — the generated iterator struct holds the position, and each call \
         mints a fresh one"
    );
    /// An `iter fn` with no result type.
    iter_fn_return_type = "iter-fn:return-type" () =>
        "an `iter fn` declares the type of the elements it yields (`-> Int`): its body \
         answers an element, or `None` at the end of the sequence";
    /// An `iter fn` state field named like a parameter.
    iter_fn_state_shadows_param = "iter-fn:state-shadows-param" (field: &str) => format!(
        "`{field}` is a parameter's name: a `state` field may not shadow it"
    );
    /// An `iter fn` state field declared twice.
    iter_fn_duplicate_state_field = "iter-fn:duplicate-state-field" (field: &str) => format!(
        "`state` field `{field}` is declared twice"
    );
    /// A binding in an `iter fn`'s body that reuses a parameter or state field name.
    iter_fn_shadowing_binding = "iter-fn:shadowing-binding" (name: &str, iter_fn: &str) => format!(
        "`{name}` is already a name of `iter fn {iter_fn}` (a parameter or a `state` \
         field), and a binding may not reuse it: rename the binding"
    );

    // [mod-namespace]
    /// A file- or module-scoped item (an import, refn, rename, test or effects alias) in a `namespace`.
    mod_namespace_not_a_declaration = "mod-namespace:not-a-declaration" (what: &str) => format!(
        "a `{what}` cannot appear inside a `namespace`: it is file- or module-scoped, not a \
         named declaration"
    );

    // [test-unique]
    /// Two tests with one name in a file.
    test_unique_duplicate = "test-unique:duplicate" (name: &str) => format!(
        "a test called `{name}` is already declared in this file: test names identify a \
         test to the runner, so they have to differ"
    );

    // ===== expand =====

    // [test-file]
    /// A `test` block in a production source file.
    test_file_test_in_production = "test-file:test-in-production" (annex: &str) => format!(
        "a `test` block belongs in a test annex, not in a production source file: move \
         it to `{annex}`, which is part of this module and sees its private declarations"
    );

    // ===== comptime =====

    // [comptime-access]
    /// `.[b]` with an arm binder.
    comptime_access_arm_binder = "comptime-access:arm-binder" (b: &str) => format!(
        "`.[{b}]` reads a field, and `{b}` is an arm binder"
    );
    /// `.[b]` where `b` is no binder of an enclosing `[for …]`.
    /// `hint` follows the text: empty, or what a call of the name may have
    /// meant (`[f](…)`, the old spelling of the comptime call `[f(…)]`).
    comptime_access_not_a_binder = "comptime-access:not-a-binder" (b: &str, hint: &str) => format!(
        "`{b}` is not a binder of an enclosing `[for …]`{hint}"
    );
    /// `[b]:` where `b` is no field binder of an enclosing `[for …]`.
    comptime_access_not_a_field_binder = "comptime-access:not-a-field-binder" (b: &str) => format!(
        "`[{b}]:` names a field through a binder, and `{b}` is not a field binder of an \
         enclosing `[for …]`"
    );

    // [comptime-arm]
    /// A `None` arm called like a constructor.
    comptime_arm_none_called = "comptime-arm:none-called" () =>
        "a `None` arm is built with `None`, not called";
    /// An arm built by calling a type that has no constructor.
    comptime_arm_no_constructor = "comptime-arm:no-constructor" (ty: &dyn std::fmt::Display) => format!(
        "`{ty}` has no constructor to call: an arm built this way is a named type, \
         qualified or not; a `None` arm is `None`"
    );

    // [comptime-bound]
    /// A `by @module` whose module has the member, but not for this kind.
    comptime_bound_wrong_kind = "comptime-bound:wrong-kind" (module: &dyn std::fmt::Display, member: &str, kind: &str) => format!(
        "`{module}` has no `comptime fn {member}<T is {kind}>`: its `{member}` is not \
         written for a `{kind}`"
    );
    /// A module that declares one `comptime fn` for a kind twice.
    comptime_bound_duplicate = "comptime-bound:duplicate" (module: &dyn std::fmt::Display, member: &str, kind: &str) => format!(
        "`{module}` declares `comptime fn {member}<T is {kind}>` more than once"
    );

    // [comptime-default]
    /// `.default` read on an arm binder.
    comptime_default_arm_default = "comptime-default:arm-default" (binder: &str) => format!(
        "`{binder}` is an arm, and only a field has a default"
    );

    // [comptime-docs]
    /// `.docs` read on something that is neither a binder nor a type.
    comptime_docs_not_binder_or_type = "comptime-docs:not-binder-or-type" (name: &str) => format!(
        "`{name}` is neither a binder nor a type"
    );

    // [comptime-fields]
    /// A name used as a binder that no enclosing `[for …]` or `[when …]` binds.
    comptime_fields_not_a_binder = "comptime-fields:not-a-binder" (name: &str) => format!(
        "`{name}` is not a binder of an enclosing `[for …]` or `[when …]`"
    );
    /// A compile-time type root that names nothing walkable.
    comptime_fields_unknown_type = "comptime-fields:unknown-type" (name: &str) => format!(
        "`{name}` is not the bound type parameter, a binder's `.type`, or a declared \
         struct or union type"
    );
    /// `.arms` of a type that is not a union.
    comptime_fields_arms_of_non_union = "comptime-fields:arms-of-non-union" (ty: &dyn std::fmt::Display, kind: &str) => format!(
        "`{ty}` is a `{kind}`, and only a `Union` has `.arms`"
    );
    /// `.fields` of a type that is not a struct.
    comptime_fields_fields_of_non_struct = "comptime-fields:fields-of-non-struct" (ty: &dyn std::fmt::Display, kind: &str) => format!(
        "`{ty}` is a `{kind}`, and only a `Struct` has `.fields`"
    );
    /// A property a `Field`/`Arm` binder does not have.
    /// `.kind` gets the spelling to write: a kind is its type's.
    comptime_fields_unknown_property = "comptime-fields:unknown-property" (other: &str) => format!(
        "a `Field`/`Arm` has `.name`, `.type`, `.index`, `.first`, `.last`, `.docs` and (a \
         field) `.default`, not `.{other}`{}",
        kind_is_the_types(other)
    );

    // [comptime-tuple]
    /// `.indices` of a type that is not a tuple.
    comptime_tuple_indices_of_non_tuple = "comptime-tuple:indices-of-non-tuple" (ty: &dyn std::fmt::Display, kind: &str) => format!(
        "`{ty}` is a `{kind}`, and only a `Tuple` has `.indices`"
    );
    /// A comptime-qualifier test on an `Index` binder.
    comptime_tuple_qualifier_on_index = "comptime-tuple:qualifier-on-index" (name: &str) => format!(
        "`{name}` is a tuple element, and an element carries no comptime qualifiers"
    );
    /// A property an `Index` binder does not have.
    /// `.kind` gets the spelling to write, as for a field.
    comptime_tuple_unknown_property = "comptime-tuple:unknown-property" (other: &str) => format!(
        "an `Index` has `.index`, `.type`, `.first` and `.last`, not `.{other}`{}",
        kind_is_the_types(other)
    );

    // [comptime-generic]
    /// A stamp at a generic type, not supported yet.
    comptime_generic_generic_target = "comptime-generic:generic-target" (target: &str, template: &str, param: &str, group: &str) => format!(
        "`{target}` is generic, and stamping `{template}` at a generic type is not \
         supported yet: the copy for a field of type `{param}` would need an implicit \
         for it — write the fulfilment by hand, with `?{group}<{param}>` (ROADMAP §2c)"
    );

    /// A written `fn … by` at a generic `type` (a union, or an alias of a
    /// tuple), whose arms the stamp has no instance to read at.
    comptime_generic_generic_type_target = "comptime-generic:generic-type-target" (target: &str, template: &str) => format!(
        "`{target}` is a generic `type`, and a written `fn … by` stamping `{template}` at one \
         is not supported yet: its arms are not read at the declaration's type arguments. A \
         generic struct or a written tuple type can be stamped at, with the implicits the \
         copies call written in the declaration; for `{target}`, write the fulfilment by hand \
         (ROADMAP §2c)"
    );

    // [comptime-generic-fn]
    /// A generic struct's fields or arms walked without type arguments.
    comptime_generic_fn_uninstantiated = "comptime-generic-fn:uninstantiated" (name: &str, what: &str, wanted: &str) => format!(
        "`{name}` is generic, so its {what} are walked at an instance: write \
         `{name}<{wanted}>.{what}` with the type arguments meant (a type parameter of \
         this fn, or a concrete type)"
    );
    /// A generic struct walked with the wrong number of type arguments.
    comptime_generic_fn_type_arg_count = "comptime-generic-fn:type-arg-count" (name: &str, params: usize, given: usize) => format!(
        "`{name}` takes {params} type argument(s), found {given}"
    );

    // [comptime-inline]
    /// A compile-time type test naming an unknown type.
    comptime_inline_unknown_type = "comptime-inline:unknown-type" (name: &str) => format!(
        "unknown type `{name}` in a compile-time type test"
    );
    /// A comptime condition's subject that is not a binder.
    comptime_inline_not_a_binder = "comptime-inline:not-a-binder" (name: &str, hint: &str) => format!(
        "`{name}` is not a binder{hint}"
    );
    /// A `[when …]` over a kind meeting a type of a kind it has no arm for.
    comptime_inline_unhandled_kind = "comptime-inline:unhandled-kind" (ty: &dyn std::fmt::Display, kind: &str) => format!(
        "`{ty}` is a `{kind}`, which this `[when …]` does not handle"
    );
    /// A `[when value]` over something other than a field read or parameter.
    comptime_inline_when_value_subject = "comptime-inline:when-value-subject" () =>
        "a `[when value]` dispatches on a field read (`v.[field]`) or a parameter of the \
         bound type";
    /// A `[when value]` over a value that is not a union.
    comptime_inline_when_value_not_union = "comptime-inline:when-value-not-union" (ty: &dyn std::fmt::Display) => format!(
        "`{ty}` is not a `Union`, so there are no arms to dispatch on"
    );
    /// A `[when value]` over a union with an arm `is` cannot test.
    comptime_inline_unnamed_arm = "comptime-inline:unnamed-arm" (arm: &dyn std::fmt::Display, ty: &dyn std::fmt::Display) => format!(
        "arm `{arm}` of `{ty}` cannot be dispatched on: only a named arm can be tested \
         with `is`"
    );

    // [comptime-is-splice]
    /// An `is [b.type]` whose type is not a named type.
    comptime_is_splice_untestable_type = "comptime-is-splice:untestable-type" (b: &str, ty: &dyn std::fmt::Display) => format!(
        "`{b}.type` is `{ty}` here, which an `is` cannot test: an `is` tests a named \
         type, qualified or not"
    );

    // [comptime-kind]
    /// A kind word used after `is` as if it were a type.
    comptime_kind_kind_as_type = "comptime-kind:kind-as-type" (name: &str) => format!(
        "`{name}` is a kind, not a type: a kind is tested on a type's `.kind` \
         (`field.type.kind is {name}`), and `is` after a type compares types"
    );
    /// `.kind` read as a value.
    comptime_kind_kind_as_value = "comptime-kind:kind-as-value" (root: &str) => format!(
        "`{root}.kind` is tested in a comptime head (`[if {root}.kind is Struct]`, `[when \
         {root}.kind]`), not read as a value"
    );

    // [comptime-literals]
    /// `.literals` of a type that is not a literal union.
    comptime_literals_not_literal_union = "comptime-literals:not-literal-union" (ty: &dyn std::fmt::Display) => format!(
        "`{ty}` has no literals: `.literals` walks a literal union's members (`\"json\" \
         | \"text\"`)"
    );
    /// `.value` read on a binder that is not a literal member.
    comptime_literals_value_outside_literals = "comptime-literals:value-outside-literals" (root: &str) => format!(
        "`{root}.value` is a literal member's, read in a `[for … in x.literals]`"
    );

    // [comptime-name]
    /// A name compared to a binder's `.name` that its sequence does not have.
    comptime_name_unknown_name = "comptime-name:unknown-name" (owner: &str, is_arm: bool, lit: &str) => format!(
        "`{owner}` has no {} `{lit}`",
        if is_arm { "arm" } else { "field" }
    );
    /// A `[when b.name]` whose range is known only where the template is stamped.
    comptime_name_when_over_derived_name = "comptime-name:when-over-derived-name" (b: &str, bound: &str, f: &str) => format!(
        "a `[when {b}.name]` cannot be checked here: `{b}.name` ranges over the names `{bound}` has, which are known only where `{f}` is stamped, and a `[when]` with a subject must cover its range — test with `[if {b}.name is …]`"
    );
    /// A `[when b.name]` whose binder no enclosing `[for …]` binds.
    comptime_name_not_a_binder = "comptime-name:not-a-binder" (name: &str) => format!(
        "`{name}` is not a binder of an enclosing `[for …]`"
    );
    /// A `[when b.name]` arm naming what an earlier arm covers.
    comptime_name_covered_twice = "comptime-name:covered-twice" (lit: &str, binder: &str) => format!(
        "`{lit}` is already covered by an earlier arm of this `[when {binder}.name]`"
    );
    /// A `[when b.name]` that leaves names of the sequence out.
    comptime_name_missing_names = "comptime-name:missing-names" (binder: &str, is_arm: bool, owner: &str, missing: &str) => format!(
        "this `[when {binder}.name]` does not cover every {} of `{owner}`: missing \
         {missing} — add them",
        if is_arm { "arm" } else { "field" }
    );

    // [comptime-pattern]
    /// A `[when T]` whose range is known only where the template is stamped.
    comptime_pattern_when_over_derived_type = "comptime-pattern:when-over-derived-type" (subject: &str, bound: &str, f: &str, root: &str) => format!(
        "a `[when {subject}]` cannot be checked here: `{subject}` ranges over the types `{bound}` has, which are known only where `{f}` is stamped, and a `[when]` with a subject must cover its range — dispatch on `[when {root}.kind]`, or test with `[if {subject} is …]`"
    );
    /// A pattern binder no copy used (a warning).
    comptime_pattern_unused_binder = "comptime-pattern:unused-binder" (name: &str) => format!(
        "pattern binder `{name}` is never used: write `*` in its place"
    );
    /// Pattern binders under `||` or `!`.
    comptime_pattern_binder_under_or_not = "comptime-pattern:binder-under-or-not" () =>
        "a pattern's binders bind nothing under `||` or `!` — what the test proves holds \
         only where it did: write `*` there";
    /// A pattern binder declared twice in one condition.
    comptime_pattern_duplicate_binder = "comptime-pattern:duplicate-binder" (name: &str) => format!(
        "pattern binder `{name}` is declared twice in one condition"
    );
    /// A pattern binder that would hide a type, type parameter or binder.
    comptime_pattern_binder_hides_name = "comptime-pattern:binder-hides-name" (name: &str) => format!(
        "pattern binder `{name}` would hide a type, type parameter or binder of that name: pick a fresh one"
    );
    /// A `[when T]` with no arm for the type `T` is at this stamp.
    comptime_pattern_no_arm_matches = "comptime-pattern:no-arm-matches" (subject: &str, ty: &dyn std::fmt::Display) => format!(
        "no arm of this `[when {subject}]` matches `{ty}`, which `{subject}` is here: add \
         an arm for it (`is *` matches every type the arms above it did not)"
    );

    // [comptime-qualifier]
    /// A test naming a qualifier that is not a comptime one.
    comptime_qualifier_not_comptime = "comptime-qualifier:not-comptime" (name: &str) => format!(
        "`{name}` is not a comptime qualifier"
    );
    /// A comptime qualifier tested on the wrong kind of declaration.
    comptime_qualifier_wrong_subject = "comptime-qualifier:wrong-subject" (name: &str, of: &str, subject: &str) => format!(
        "`{name}` describes a `{of}`, not a `{subject}`"
    );
    /// A comptime qualifier pattern binder spelled like a type.
    comptime_qualifier_type_binder = "comptime-qualifier:type-binder" (name: &str) => format!(
        "`{name}` would bind a type, and a comptime qualifier holds constants: name a \
         constant binder in lowercase"
    );
    /// A comptime qualifier test with the wrong number of constants.
    comptime_qualifier_constant_count = "comptime-qualifier:constant-count" (name: &str, slots: usize, found: usize) => format!(
        "`{name}` takes {slots} constant(s), found {found}"
    );
    /// A comptime qualifier's pattern argument that is neither a binder nor a constant.
    comptime_qualifier_pattern_argument = "comptime-qualifier:pattern-argument" (pattern: &dyn std::fmt::Display) => format!(
        "a qualifier's argument in a pattern is a constant binder declared before it \
         (`<c> Short(c)`) or a constant, not `{pattern}`"
    );
    /// A comptime qualifier tested on a binder's `.type`.
    comptime_qualifier_on_type = "comptime-qualifier:on-type" (qual: &str, root: &str) => format!(
        "`{qual}` describes a declaration, not a type: test the binder itself (`{root} is \
         {qual}`)"
    );
    /// A comptime qualifier tested on a type that is not a struct.
    comptime_qualifier_not_a_struct = "comptime-qualifier:not-a-struct" (root: &str) => format!(
        "`{root}` is not a struct, so it carries no comptime qualifiers"
    );
    /// A comptime qualifier tested on an arm binder.
    comptime_qualifier_on_arm = "comptime-qualifier:on-arm" (name: &str) => format!(
        "`{name}` is an arm, and an arm carries no comptime qualifiers yet"
    );

    // [comptime-refuse]
    /// A `refuse` message that is not literal text.
    comptime_refuse_non_literal_message = "comptime-refuse:non-literal-message" () =>
        "a `refuse` message is literal text, with `${T.name}`-style names substituted";
    /// A `refuse` reached at a stamp: its text, after what refused it (if anything).
    comptime_refuse_refused = "comptime-refuse:refused" (at: &str, text: &str) =>
        if at.is_empty() { text.to_string() } else { format!("`{at}` refused: {text}") };

    // [comptime-value]
    /// A comptime `[if …]` without an `else`, used as a value, whose condition
    /// does not hold at this stamp: no body is kept, so there is no value.
    comptime_value_no_branch = "comptime-value:no-branch" (at: &str) => format!(
        "{}this `[if …]` is used as a value, but its condition does not hold and it has no \
         `else`, so it keeps nothing to be the value: add an `else {{ … }}`",
        if at.is_empty() { String::new() } else { format!("at `{at}`, ") }
    );

    // [fn-by]
    /// A `fn … by` with no parameter to stamp at.
    fn_by_no_param = "fn-by:no-param" (name: &str) => format!(
        "`fn {name}` says `by`, but has no parameter to say which type it is stamped at"
    );
    /// A `fn … by` whose first parameter names no struct or union.
    fn_by_first_param_not_target = "fn-by:first-param-not-target" (name: &str) => format!(
        "`fn {name}` is stamped at the type of its first parameter, which has to be a \
         struct, a union or a tuple"
    );
    /// [comptime-union-anonymous] A `fn … by` at a union written out over one
    /// of the declaration's type parameters.
    fn_by_generic_union = "fn-by:generic-union" (name: &str, target: &str, param: &str) => format!(
        "`fn {name}` is stamped at `{target}`, which mentions its type parameter `{param}`: \
         a stamp at a union written out reads its arms where it is declared, and is not \
         supported over a type parameter yet; write the function by hand"
    );
    /// [comptime-union-order] A stamped declaration that spells the union it is
    /// stamped at twice, differently.
    fn_by_union_order = "fn-by:union-order" (what: &str, place: &str, declared: &str, stamped: &str) => format!(
        "{what} spells its union `{stamped}` as `{declared}` at {place}: a stamp sees a \
         union's arms in the order they are spelled, so every place it is spelled must \
         spell the same arms in the same order"
    );
    /// A `fn … by` stamped at a type that is opaque here.
    fn_by_opaque_target = "fn-by:opaque-target" (name: &str, target: &str) => format!(
        "`fn {name}` is stamped at `{target}`, which is opaque outside its module: its \
         fields are not this module's to walk, so stamp it where `{target}` is declared"
    );
    /// A `fn … by` stamped at a type that is not a struct or declared union.
    fn_by_target_not_struct_or_union = "fn-by:target-not-struct-or-union" (name: &str, target: &str) => format!(
        "`fn {name}` is stamped at `{target}`, which is not a struct, a declared union \
         type or a tuple"
    );
    /// A `by` naming several comptime fns of one name for a kind.
    fn_by_ambiguous_compfn = "fn-by:ambiguous-compfn" (by: &str, count: usize, kind: &str, places: &str) => format!(
        "`by {by}` names {count} comptime fns of that name for a `{kind}` (in {places}); \
         select one with `by {by}@<module>`"
    );
    /// A declaration whose parameter count differs from the stamped one's.
    fn_by_param_count = "fn-by:param-count" (what: &str, declared: usize, by: &str, template: &str, target: &str, stamped: usize) => format!(
        "{what} takes {declared} parameter(s), but `{by}`'s `compfn {template}` stamped at \
         `{target}` takes {stamped}"
    );
    /// A declaration's parameter type that differs from the stamped one's.
    fn_by_param_type = "fn-by:param-type" (what: &str, param: &str, declared: &dyn std::fmt::Display, template: &str, stamped: &dyn std::fmt::Display) => format!(
        "{what}'s parameter `{param}` is `{declared}`, but the stamped `{template}` takes \
         `{stamped}` there"
    );
    /// A declaration's return type that differs from the stamped one's.
    fn_by_return_type = "fn-by:return-type" (what: &str, declared: &str, template: &str, stamped: &str) => format!(
        "{what} returns `{declared}`, but the stamped `{template}` returns `{stamped}`"
    );
    /// A declaration's parameter named otherwise than the stamped template's; `member` when the declaration is a clause's group member.
    fn_by_param_name = "fn-by:param-name" (what: &str, declared: &str, by: &str, template: &str, expected: &str, member: bool) => if member {
        format!(
            "{what} names a parameter `{declared}` where `{by}`'s `{template}` names it \
             `{expected}`: a template a clause stamps names its parameters as the group's member does"
        )
    } else {
        format!("{what}'s parameter `{declared}` must be named `{expected}`, as `{by}`'s `{template}` names it")
    };

    // [obligation-by]
    /// A `by` clause whose group argument is not `self`.
    obligation_by_group_arg_not_self = "obligation-by:group-arg-not-self" (group: &str, by: &str) => format!(
        "`by` stamps the members for the type it is written on, so the group's argument \
         is `self`: write `: {group}<self> by {by}`"
    );
    /// A `by x` where `x` is both a module and a comptime fn.
    obligation_by_ambiguous_by = "obligation-by:ambiguous-by" (by: &str, module: &dyn std::fmt::Display, fn_module: &dyn std::fmt::Display) => format!(
        "`by {by}` is ambiguous: `{by}` is a module (`{module}`) and a `comptime fn` (in \
         `{fn_module}`). Write `by @{by}` for the module, or `by {by}@{fn_module}` for the \
         function"
    );
    /// A `by` path naming several modules.
    obligation_by_several_modules = "obligation-by:several-modules" (by: &str, count: usize, names: &str) => format!(
        "`by {by}` names {count} modules — {names}; write more of the path"
    );
    /// A `by @x` naming no module the file can see; `unseen` ends it.
    obligation_by_no_module = "obligation-by:no-module" (by: &str, unseen: &str) => format!(
        "`by @{by}` names no module this file can see{unseen}"
    );
    /// A `by` module without the member's comptime fn.
    obligation_by_module_lacks_member = "obligation-by:module-lacks-member" (module: &dyn std::fmt::Display, member: &str, by: &str) => format!(
        "`{module}` has no `comptime fn {member}`, so `by {by}` cannot stamp one"
    );
    /// A `by` naming neither a module nor a comptime fn; `unseen` ends it.
    obligation_by_names_nothing = "obligation-by:names-nothing" (by: &str, member: &str, unseen: &str) => format!(
        "`by {by}` names neither a module nor a `comptime fn` this file can see — nothing \
         to stamp `{member}` from{unseen}"
    );

    // [when-exhaustive]
    /// A `[when X.kind]` that leaves an arm of `Kind` out.
    when_exhaustive_kind_arms_missing = "when-exhaustive:kind-arms-missing" (missing: &str) => format!(
        "this `[when …]` over a kind does not consider every arm of `Kind`: missing \
         {missing} — add the arms (`is Opaque` covers `Basic` and `Generic`)"
    );

    // ===== resolve =====

    // [fn-attached]
    /// A private fn fulfilling an obligation of an exported type.
    fn_attached_private_fulfilment = "fn-attached:private-fulfilment" (name: &str, target: &str) => format!(
        "`{name}` fulfils an obligation of `{target}`, which is `export`ed, so it is \
         declared on an exported type and has to say so: write `export fn {name}(…)`. A \
         function declared on a type is imported with the type, and a private one would \
         be unreachable wherever the type is usable — or write it inside `{target}`'s \
         body, where the visibility is the type's"
    );

    // [fn-overload-return]
    /// Two fns of a module no call could tell apart.
    fn_overload_return_duplicate_fn = "fn-overload-return:duplicate-fn" (name: &str, params: &str, ret: &str, module: &dyn std::fmt::Display) => format!(
        "duplicate fn `{name}({params}) -> {ret}` in module `{module}`: an overload set is \
         distinguished by parameter *types*, or by the return type among overloads whose \
         parameters agree, so this one could never be called. Parameter names take no \
         part in choosing an overload"
    );

    // [ns-claim]
    /// A function of a qualifier's body and one of a namespace of that name.
    ns_claim_body_and_namespace = "ns-claim:body-and-namespace" (name: &str, qualifier: &str) => format!(
        "`{name}` is declared in the namespace `{qualifier}` and in the body of the qualifier \
         `{qualifier}`, which are one namespace: a name is declared once in it. Keep one, or \
         give the other another name"
    );

    // [fn-overload-same-union]
    /// A second overload on a union instance an earlier one already takes.
    fn_overload_same_union = "fn-overload:same-union" (name: &str, params: &str, first: &str) => format!(
        "`{name}({params})` takes the same union instance as `{name}({first})` at every \
         position: a subset of a union's arms is the union at run time, so one overload per \
         union instance is allowed. Keep one, or give the other another name"
    );

    // [iter-fn]
    /// An `iter fn` that reached resolution unexpanded (a driver bug).
    iter_fn_unexpanded = "iter-fn:unexpanded" () =>
        "internal: this `iter fn` reached resolution unexpanded — the driver that parsed \
         it skipped the `iter fn` expansion (`expand_iter_fns`); this is a \
         compiler-integration bug, not a mistake in this program";

    // [name-kind]
    /// Two declarations of different kinds with one name in a module or block.
    name_kind_collision = "name-kind:collision" (name: &str, kind: &str, other: &str, module: &dyn std::fmt::Display) => format!(
        "`{name}` is declared as {other} and as {kind} in module `{module}`: a struct, union, \
         opaque type, effect, qualifier and type alias each own the namespace of their name, \
         so one name is one of them"
    );

    // [name-kind]
    /// A type, qualifier or effect with the name of a `namespace` block at its level.
    name_kind_block = "name-kind:block" (name: &str, kind: &str, module: &dyn std::fmt::Display) => format!(
        "`{name}` is declared as {kind} and as a `namespace` block in module `{module}`: a \
         struct, union, opaque type, effect and qualifier each define the namespace of their \
         name, so a block of that name is a second one; write the block's contents with \
         dotted heads (`fn {name}.f`)"
    );

    // [body-member]
    /// A `fn` in a struct, named-union or qualifier body.
    body_member_fn = "body-member:fn" (container: &str, owner: &str, name: &str) => format!(
        "{container}: write `fn {owner}.{name}(…)` at the top level"
    );
    /// A `refn` in a struct, named-union, qualifier or opaque-type body.
    body_member_refn = "body-member:refn" (container: &str, owner: &str, name: &str) => format!(
        "{container}: write `refn {name}(…)` at the top level, in the file that declares `{owner}`"
    );

    // [mod-collision]
    /// Two declarations of one kind and name in a module.
    mod_collision_duplicate = "mod-collision:duplicate" (kind: &str, name: &str, module: &dyn std::fmt::Display) => format!(
        "duplicate {kind} `{name}` in module `{module}`"
    );
    /// One kind and name declared by two implicitly visible core modules.
    mod_collision_core_modules = "mod-collision:core-modules" (kind: &str, name: &str, other: &dyn std::fmt::Display, module: &dyn std::fmt::Display) => format!(
        "{kind} `{name}` is declared in multiple implicitly visible core modules: \
         `{other}` and `{module}`"
    );
    /// [call-over] A part list with the name of a type or an effect
    /// visible beside it (`other` says which, and whose).
    mod_collision_part_list = "mod-collision:part-list" (name: &str, other: &str) => format!(
        "the part list `{name}` has the name of {other}: a part list shares the names of types \
         and effects, so rename one of them (or import it with `as`)"
    );
    /// An imported name that conflicts with a declaration (`existing` `None`) or another import.
    mod_collision_import_conflict = "mod-collision:import-conflict" (kind: &str, name: &str, module: &dyn std::fmt::Display, existing: Option<&dyn std::fmt::Display>) => format!(
        "{kind} `{name}` (imported from `{module}`) conflicts with {}; rename it with `as`",
        match existing {
            None => "a declaration in this module".to_string(),
            Some(m) => format!("the import from `{m}`"),
        }
    );

    // [mod-export]
    /// An import of a declaration its module does not export.
    mod_export_not_exported = "mod-export:not-exported" (modules: &str, item: &str) => format!(
        "module `{modules}` declares `{item}` but does not export it, so it cannot be \
         imported: write `export` in front of that declaration"
    );

    // [mod-import]
    /// An import path that is not `module.item`.
    mod_import_path_shape = "mod-import:path-shape" () =>
        "import path must be `module.item`";
    /// An import no module declares.
    mod_import_unresolved = "mod-import:unresolved" (prefix: &str, item: &str) => format!(
        "unresolved import: no module matching `{prefix}` declares `{item}`"
    );
    /// An import several modules declare.
    mod_import_ambiguous = "mod-import:ambiguous" (item: &str, modules: &str) => format!(
        "ambiguous import `{item}`: found in modules {modules}"
    );

    // [mod-import-module]
    /// A whole-module import with an alias.
    mod_import_module_alias = "mod-import-module:alias" (alias: &str) => format!(
        "a whole-module import has no alias: `as {alias}` renames one imported *name*, \
         and Salvo has no module-qualified type references to rename a module for. Import \
         the names you want to alias individually"
    );
    /// One type name carried by two whole-module imports (a warning).
    mod_import_module_two_bulk_imports = "mod-import-module:two-bulk-imports" (kind: &str, name: &str, existing: &dyn std::fmt::Display, module: &dyn std::fmt::Display) => format!(
        "{kind} `{name}` is carried by two whole-module imports (`{existing}` and \
         `{module}`); `{existing}`'s wins — import the other by name (`import \
         {module}.{name} as …`) to pick it"
    );
    /// A whole-module import written without the trailing `/`, where the old spelling is refused.
    mod_import_module_unmarked = "mod-import-module:unmarked" (path: &str) => format!(
        "`import {path}` names a module on its own: a module alone ends with `/`, write \
         `import {path}/` (an unmarked last segment is a member of the module before it)"
    );
    /// A whole-module import of a path prefix that has modules under it.
    mod_import_module_path_prefix = "mod-import-module:path-prefix" (prefix: &str, under: &[String]) => format!(
        "no module `{prefix}` — it is a path prefix, not a module, and a whole-module \
         import names one module rather than the tree under it. Import the ones you want: \
         {}",
        under.iter().map(|m| format!("`import {m}`")).collect::<Vec<_>>().join(", ")
    );
    /// A single-segment import naming no module; `known` are the importable ones.
    mod_import_module_unknown_module = "mod-import-module:unknown-module" (prefix: &str, known: &[String]) => format!(
        "unknown module `{prefix}`: `import <module>` imports every name in a module{}",
        if known.is_empty() {
            String::new()
        } else {
            format!(" (importable modules: {})", known.join(", "))
        }
    );

    // [mod-namespace]
    /// A namespace import several modules declare.
    mod_namespace_ambiguous_import = "mod-namespace:ambiguous-import" (item: &str, modules: &str) => format!(
        "ambiguous namespace import `{item}`: found in modules {modules}"
    );
    /// A namespace import that brings nothing (a warning).
    mod_namespace_exports_nothing = "mod-namespace:exports-nothing" (ns: &str, module: &dyn std::fmt::Display) => format!(
        "namespace `{ns}` of `{module}` exports nothing, so this import brings no names"
    );

    // [mod-std-internal]
    /// An import of std's internal module from outside std.
    mod_std_internal_import = "mod-std-internal:import" (root: &str, internal: &str) => format!(
        "`{root}.{internal}` is the standard library's own module: the runtime every \
         program runs on, reachable only from std itself"
    );

    // [mod-visibility]
    /// An import of what is already visible (a warning); `sees_itself` when it may be the file's own module.
    mod_visibility_redundant_import = "mod-visibility:redundant-import" (module: &str, sees_itself: bool) => format!(
        "redundant import: everything in `{module}` is already visible here (`core.*` is \
         implicit{})",
        if sees_itself { ", and a module sees itself" } else { "" }
    );

    // [name-casing]
    /// A module path segment that starts uppercase.
    name_casing_module_segment = "name-casing:module-segment" (seg: &str) => format!(
        "module path segment `{seg}` must start with a lowercase letter: module paths are \
         file paths, so rename the file or directory"
    );

    // [name-dot]
    /// A namespaced name whose flattened spelling is also visible.
    name_dot_flattened_collision = "name-dot:flattened-collision" (name: &str, concatenated: &str) => format!(
        "the namespaced name `{name}` collides with `{concatenated}`, which is also visible \
         here: the Rust backend flattens a namespaced name (`A.b` is `A_b`) and overload mangling \
         concatenates it — rename one of them"
    );

    // [path-slash]
    /// A module path ending in `/` where a name is wanted.
    path_slash_trailing_not_a_name = "path-slash:trailing-not-a-name" (text: &str) => format!(
        "`{text}/` names a module, not a function or a type: a trailing `/` marks a module \
         standing alone (`by auto/`, `import shop/list/`), and a division is written with \
         spaces (`a / b`)"
    );
    /// A module path after a receiver dot.
    path_slash_after_dot = "path-slash:after-dot" (text: &str) => format!(
        "a module path does not follow a `.`: write the qualified function in parentheses, \
         `x.({text})()`, which calls it with `x` first; a division is written with spaces \
         (`a / b`)"
    );
    /// A `/` with a space before it and none after.
    path_slash_space_before_only = "path-slash:space-before-only" () =>
        "`/` has a space before it and none after: a division is written with a space on \
         both sides (`a / b`)";
    /// A trailing `/` on an import whose last segment is a type or a namespace.
    path_slash_import_mark_on_type = "path-slash:import-mark-on-type" (path: &str) => format!(
        "a trailing `/` on an import marks a module, and `{path}` ends in a type or a \
         namespace: write `import {path}`"
    );
    /// A leading `/` with no name after it.
    path_slash_own_no_name = "path-slash:own-no-name" () =>
        "`/` alone names nothing: `/name` is the top-level `name` of this module, and \
         `/Type.name` its `Type.name`";
    /// A leading `/` followed by a module path.
    path_slash_own_is_one_name = "path-slash:own-is-one-name" (text: &str) => format!(
        "a leading `/` names this module's own `name` or `Type.name`, not a path: `/{text}` \
         reads as `/` and the module path `{text}`"
    );
    /// `.( … )` holding a lowercase name before an argument list.
    path_slash_recv_lowercase = "path-slash:recv-lowercase" (name: &str) => format!(
        "`.({name})(…)` takes a qualified function (`.(Net.close)()`, `.(core/list/size)()`), \
         and a field tuple is `p.(a, b)`: to call `{name}` with this value first, write \
         `{name}(…)` or `x.{name}(…)`"
    );
    /// A qualified function in `.( … )` with no argument list after it.
    path_slash_recv_no_args = "path-slash:recv-no-args" (found: &str) => format!(
        "a qualified function in `.( … )` is called: its argument list follows the \
         parenthesis, `x.(Net.close)()`; found {found}"
    );
    /// A qualified function in `.( … )` with no function name.
    path_slash_recv_no_function = "path-slash:recv-no-function" (text: &str) => format!(
        "`.({text})` names no function: write the function after the type or the module, \
         `.({text}.name)` or `.(module/name)`"
    );
    /// `/name` where the module's top level declares no `name`.
    path_slash_own_no_fn = "path-slash:own-no-fn" (name: &str, module: &str) => format!(
        "module `{module}` declares no function `{name}` at its top level: a leading `/` names \
         this module's own `name` or `Type.name`, and another module's is written `module/name`"
    );
    /// A module named where a function is called, which no module in scope
    /// matches.
    path_slash_no_module = "path-slash:no-module" (module: &str, name: &str) => format!(
        "no module `{module}` is in scope for `{module}/{name}`: a `/` between two names with \
         no space is a module path, and a division is written `{module} / {name}`"
    );

    // [obligation-by]
    /// A fn a `by` clause stamps that the file also declares by hand.
    obligation_by_stamped_and_written = "obligation-by:stamped-and-written" (name: &str, params: &str, module: &dyn std::fmt::Display) => format!(
        "`{name}({params})` is declared twice in module `{module}`: a `by` clause stamps \
         it, and this file also declares it by hand. Keep one — remove the member's group \
         from the `by` clause, or delete the hand-written fn"
    );

    // [std-root]
    /// A module under `std` outside the standard library.
    std_root_reserved_module = "std-root:reserved-module" (module: &dyn std::fmt::Display, root: &str) => format!(
        "module `{module}` is under `{root}`, which is reserved for the standard library: \
         only a tree whose manifest says `[project] std = true` declares modules there — \
         move this file out of its `{root}/` directory"
    );
    /// An import of a std module without its `std.` root.
    std_root_bare_std_import = "std-root:bare-std-import" (root: &str, path: &str) => format!(
        "the standard library's modules are under `{root}`: write `import {root}.{path}`"
    );

    // [test-file]
    /// A `test` block that reached resolution unexpanded (a driver bug).
    test_file_unexpanded = "test-file:unexpanded" () =>
        "internal: this `test` block reached resolution unexpanded — the driver that \
         parsed it skipped the program-level expansion (`salvo_core::expand`); this is a \
         compiler-integration bug, not a mistake in this program";

    // [type-literal]
    /// Overloads apart only by literal types of one base.
    type_literal_erased_overload = "type-literal:erased-overload" (name: &str, erased: &str) => format!(
        "`{name}` is overloaded on literal types of one base, and a literal is its base at \
         run time, so both would be `{name}({erased})` on either backend; take the union \
         of the literals in one fn and `when` over it"
    );

    // ===== unique shape =====

    // [op-unique-shape]
    /// A unique-shape fn outside its type's file. `declared`: the home declares the type (else std names it); `std_home`: the home is std's and this file is not.
    op_unique_shape_outside_home = "op-unique-shape:outside-home" (sig: &str, shape: &str, what: &str, ops: &str, plural: bool, declared: bool, home: &str, std_home: bool) => format!(
        "`{sig}` has the shape of `{shape}` on {what}, which {ops} {}, and a function of \
         that shape is declared only in {}, {home}: so nothing elsewhere can change what \
         {ops} {} on {what}. {} where it is wanted (`{shape} = by_name`)",
        if plural { "call" } else { "calls" },
        if declared {
            format!("the file that declares {what}")
        } else {
            format!("the file std names as the home of {what}")
        },
        if plural { "mean" } else { "means" },
        if std_home {
            "Give this one another name and pass it explicitly"
        } else {
            "Move this one into that file, or give it another name and pass it explicitly"
        }
    );
    /// A unique-shape fn over a bare type parameter.
    op_unique_shape_bare_type_param = "op-unique-shape:bare-type-param" (sig: &str, shape: &str, param: &str, ops: &str, plural: bool) => format!(
        "`{sig}` has the shape of `{shape}` on the type parameter `{param}`, which has no \
         declaring file: it would be the `{shape}` of every type at once, which {ops} {}. \
         A function of a unique shape is declared in its type's own file; give this one \
         another name and pass it explicitly where it is wanted (`{shape} = by_name`)",
        if plural { "call" } else { "calls" }
    );

    // [union-arm-home]
    /// A unique-shape fn on a union with an arm defined in another file.
    union_arm_home_foreign_arm = "union-arm-home:foreign-arm" (sig: &str, shape: &str, union: &str, ops: &str, plural: bool, arm: &str, home: &str) => format!(
        "`{sig}` has the shape of `{shape}` on the union {union}, which {ops} {}, but its \
         arm {arm} is defined in {home}: an operator on a union is declared only in a file \
         that defines every arm, so nothing elsewhere changes what {ops} {} on those arms. \
         Give this one another name and pass it explicitly where it is wanted (`{shape} = by_name`)",
        if plural { "call" } else { "calls" },
        if plural { "mean" } else { "means" }
    );
    /// A unique-shape fn on a union with an arm no file defines; `why` says
    /// what the arm is (a bare type parameter, qualifiers in several files…).
    union_arm_home_no_home = "union-arm-home:no-home" (sig: &str, shape: &str, union: &str, ops: &str, plural: bool, arm: &str, why: &str) => format!(
        "`{sig}` has the shape of `{shape}` on the union {union}, which {ops} {}, but its \
         arm {arm} is {why}, which no file defines: an operator on a union is declared only \
         in a file that defines every arm. Give this one another name and pass it explicitly \
         where it is wanted (`{shape} = by_name`)",
        if plural { "call" } else { "calls" }
    );
    /// A unique shape a `by` clause on a named union would stamp where the
    /// union's arms are not all this file's; `why` names the arm.
    union_arm_home_by_clause = "union-arm-home:by-clause" (sig: &str, shape: &str, union: &str, ops: &str, plural: bool, why: &str) => format!(
        "this `by` clause stamps `{sig}`, the `{shape}` of the union {union}, which {ops} {}, \
         but {why}: an operator on a union is declared only in a file that defines every arm, \
         and a stamp is a declaration too. Stamp it under another name with the member's \
         signature (`fn my_{shape}(…) by {shape}@auto`) and pass it explicitly where it is \
         wanted (`{shape} = my_{shape}`)",
        if plural { "call" } else { "calls" }
    );
    /// A unique-shape fn taking nothing but `None`.
    union_arm_home_only_none = "union-arm-home:only-none" (sig: &str, shape: &str, ops: &str, plural: bool) => format!(
        "`{sig}` has the shape of `{shape}` on `None` alone, which {ops} {}: `None` is no \
         file's own, and its operators are `std.core.union`'s. Give this one another name \
         and pass it explicitly where it is wanted (`{shape} = by_name`)",
        if plural { "call" } else { "calls" }
    );

    // ===== refine =====

    // [qual-depend]
    /// A `preserve` naming a qualifier with no value slots.
    qual_depend_preserve_not_dependent = "qual-depend:preserve-not-dependent" (q: &str) => format!(
        "`{q}` is not a dependent qualifier: `preserve` speaks about claims other values \
         hold, which only a qualifier with value slots can be"
    );

    // [qual-of]
    /// A refined qualifier whose `for` type is not the parameter's.
    qual_of_wrong_subject = "qual-of:wrong-subject" (q: &str, of: &dyn std::fmt::Display, base: &str, refn: &str, param: &str, ty: &dyn std::fmt::Display) => format!(
        "`{q}` applies to `{of}`, not to `{base}`: `{refn}` is declared `{param}: {ty}`"
    );

    // [qual-preserve]
    /// A `preserve` parameter no value slot of the qualifier accepts.
    qual_preserve_no_value_slot = "qual-preserve:no-value-slot" (q: &str, ty: &dyn std::fmt::Display) => format!(
        "no value slot of `{q}` accepts a `{ty}`: `preserve` names the parameter the \
         claims depend on"
    );

    // [qual-refn-match]
    /// An owner declaring one refinement twice: the same target, parameters and entries.
    qual_refn_duplicate = "qual-refn:duplicate" (name: &str) => format!(
        "this refinement of `{name}` is already declared in this body: the same target, parameters and entries say nothing new"
    );
    /// A refinement deduction naming one parameter twice.
    qual_refn_duplicate_param = "qual-refn:duplicate-param" (param: &str) => format!(
        "`{param}` appears twice in this refinement's deductions"
    );
    /// A refinement deduction naming no parameter of the refinement.
    qual_refn_unknown_param = "qual-refn:unknown-param" (param: &str) => format!(
        "`{param}` is not a parameter of this refinement"
    );
    /// A refinement deduction that states nothing.
    qual_refn_states_nothing = "qual-refn:states-nothing" (param: &str) => format!(
        "`{param}` states nothing: write `+Qual` if the call establishes a qualifier, \
         `-Qual` if it invalidates one"
    );
    /// A refinement of a parameter the refined fn moves.
    qual_refn_moved_param = "qual-refn:moved-param" (name: &str, param: &str) => format!(
        "`{name}` moves `{param}`, so a caller knows nothing about it afterwards — there \
         is nothing to refine"
    );
    /// A refinement entry that both establishes and invalidates a qualifier.
    qual_refn_entry_contradiction = "qual-refn:entry-contradiction" (q: &str, param: &str) => format!(
        "this refinement both establishes and invalidates `{q}` for `{param}`"
    );
    /// A refinement that both establishes and invalidates a qualifier at one parameter position.
    qual_refn_position_contradiction = "qual-refn:position-contradiction" (q: &str, position: usize) => format!(
        "this refinement both establishes and invalidates `{q}` for parameter {position} — \
         it cannot do both"
    );
    /// A qualifier's refinement speaking about another qualifier's claim.
    qual_refn_foreign_qualifier = "qual-refn:foreign-qualifier" (owner: &str, verb: &str, q: &str) => format!(
        "a refinement declared by `{owner}` can only {verb} `{owner}`, not `{q}`: a \
         qualifier states what happens to *its own* claim. A call that needs both \
         statements names the place it means (`f@place`)"
    );
    /// A refinement naming an unknown qualifier.
    qual_refn_unknown_qualifier = "qual-refn:unknown-qualifier" (q: &str) => format!(
        "unknown qualifier `{q}`"
    );

    // [qual-refn-match]
    /// An unknown type in a refinement's parameter list.
    qual_refn_match_unknown_type = "qual-refn-match:unknown-type" (name: &str, refn: &str) => format!(
        "unknown type `{name}` in this refinement's parameter list: if it is a type \
         parameter of the function being refined, declare it here too (`refn \
         {refn}<{name}>(...)`)"
    );
    /// A refinement of a name no function in scope has.
    qual_refn_match_no_function = "qual-refn-match:no-function" (name: &str) => format!(
        "no function `{name}` is visible here, so there is nothing to refine: a \
         refinement names an existing function and repeats its parameter list to pick \
         one overload"
    );
    /// A refinement whose parameters line up with no overload in scope.
    qual_refn_match_no_overload = "qual-refn-match:no-overload" (name: &str, shapes: &str) => format!(
        "this refinement matches no `{name}` in scope: its parameters must line up \
         positionally with an overload's (each base type a super- or subtype of the \
         other, `*` for the rest). In scope: {shapes}"
    );

    // [qual-subject]
    /// A refinement of one of the compiler's own qualifiers.
    qual_subject_compiler_qualifier = "qual-subject:compiler-qualifier" (q: &str, verb: &str) => format!(
        "`{q}` is one of the compiler's own qualifiers: a refinement may only {verb} a \
         state qualifier, since it changes what is *known* about a value and not what may \
         be done with it"
    );
    /// A refinement of a provenance qualifier.
    qual_subject_provenance = "qual-subject:provenance" (q: &str) => format!(
        "`{q}` is a provenance qualifier, which no call can invalidate — so there is \
         nothing for a refinement to say about it; only state qualifiers can be refined"
    );

    // ===== deduce =====

    // [deduce-default]
    /// A written entry keeps a parameter the body moves.
    deduce_default_promised_back_moved = "deduce-default:promised-back-moved" (param: &str) => format!(
        "deduction promises `{param}` back to the caller, but the body moves it"
    );
    /// A defaulted parameter the body moves.
    deduce_default_kept_by_default_moved = "deduce-default:kept-by-default-moved" (param: &str) => format!(
        "`{param}` is kept by default, but the body moves it (returns it, stores it, or \
         passes it to a consuming call): write `=> !{param}` to declare the move, or \
         `copy(…)` at the move site to keep the caller's value"
    );

    // [deduce-gained]
    /// A promised qualifier the body may remove.
    deduce_gained_qualifier_removed = "deduce-gained:qualifier-removed" (q: &str, param: &str) => format!(
        "deduction promises qualifier `{q}` on `{param}`, but the body may remove it"
    );
    /// A kept qualifier the parameter does not declare and the body does not establish.
    deduce_gained_qualifier_not_established = "deduce-gained:qualifier-not-established" (q: &str, param: &str) => format!(
        "deduction keeps qualifier `{q}`, which is not declared on parameter `{param}` and \
         nothing in the body establishes it — a plain entry reports what the body leaves \
         behind, and `+{q}` (legal only in `{q}`'s own file) is how a function *claims* to \
         establish one"
    );
    /// A bodiless declaration keeping a qualifier its parameter does not declare.
    deduce_gained_bodiless = "deduce-gained:bodiless" (q: &str, param: &str) => format!(
        "deduction keeps qualifier `{q}`, which is not declared on parameter `{param}` (a \
         bodiless declaration has nothing to establish it; `+{q}` is how a function says \
         it *establishes* one)"
    );

    // [deduce-syntax]
    /// A deduction naming no parameter of the function.
    deduce_syntax_unknown_param = "deduce-syntax:unknown-param" (name: &str) => format!(
        "deduction names unknown parameter `{name}`"
    );
    /// Two deductions for one parameter.
    deduce_syntax_duplicate_param = "deduce-syntax:duplicate-param" (name: &str) => format!(
        "duplicate deduction for parameter `{name}`"
    );
    /// A keep-all deduction on a parameter the function mutates.
    deduce_syntax_mutated_keep_all = "deduce-syntax:mutated-keep-all" (name: &str, declared: &str) => format!(
        "`{name}` is mutated by this function, so the deduction cannot keep every \
         qualifier: mutation can invalidate qualifiers the caller has and this signature \
         never mentions. List exactly what survives (`[{name}: {declared}]`)"
    );
    /// A `-Q` deduction on a parameter the function mutates.
    deduce_syntax_mutated_remove = "deduce-syntax:mutated-remove" (name: &str, declared: &str) => format!(
        "`{name}` is mutated by this function, so the deduction cannot drop qualifiers \
         selectively: mutation can invalidate qualifiers the caller has and this \
         signature never mentions. List exactly what survives (`[{name}: {declared}]`)"
    );
    /// A deduction entry naming a type rather than a qualifier.
    deduce_syntax_type_narrowing = "deduce-syntax:type-narrowing" () =>
        "a deduction entry may only name qualifiers (and `Never`): type narrowing in \
         deductions is not supported yet";

    // ===== deadlock =====

    // [actor-deadlock-cycle]
    /// A cycle of actors whose members wait for each other.
    actor_deadlock_cycle_wait_cycle = "actor-deadlock-cycle:wait-cycle" (path: &str, handlers: &str) => format!(
        "these actors wait for each other: {path} ({handlers}). A handler whose member \
         waits serves no message while it waits, so each of them is waiting for an answer \
         the next can only produce after its own arrives — and a thread of its own does \
         not help, since the fulfilment routes back through a stalled mailbox. Break the \
         cycle: park a continuation with `replyto` instead of waiting, or have the answer \
         come from a third actor neither of them waits on"
    );
    /// A cycle of `replyto!` gates.
    actor_deadlock_cycle_gate_cycle = "actor-deadlock-cycle:gate-cycle" (path: &str, handlers: &str) => format!(
        "these actors wait for each other: {path} ({handlers}). A `replyto!` gate serves \
         nothing but its own answer, so each of them is waiting for a reply the next can \
         only produce after its own arrives — a deadlock whenever the requests cross. \
         Break the cycle: make one side's continuation ungated (`replyto`, whose mailbox \
         stays open), or have the answer come from a third actor neither of them waits on"
    );
    /// A cycle of sends, which deadlocks only when the mailboxes fill (a warning).
    actor_deadlock_cycle_send_cycle = "actor-deadlock-cycle:send-cycle" (path: &str, handlers: &str) => format!(
        "these actors send to each other in a cycle: {path} ({handlers}). A send blocks \
         while the target's mailbox is full, so this deadlocks if the mailboxes fill at \
         the same time — a failure that appears under load and not in a test. Give the \
         queues room (a larger `capacity`), or break the cycle by routing one direction \
         through a reply token, which has capacity reserved and never blocks"
    );

    // [actor-mixed-handler]
    /// A wait cycle through a mixed handler's servant.
    actor_mixed_handler_occupancy_cycle = "actor-mixed-handler:occupancy-cycle" (path: &str, handlers: &str) => format!(
        "these actors can wait for each other through a shared handler: {path} \
         ({handlers}). A sync member of a mixed handler parks its caller until the servant \
         answers, and a parked activation serves nothing of its own mailbox — so each \
         step of this cycle waits on the next, and the fulfilment routes back through a \
         stalled queue. Break the cycle: have the servant answer without reaching the \
         peer, respell the consulting call as a send plus a continuation, or bind a \
         handler of the effect that does not wait — a monitor, or a scope-local `use`"
    );

    // ===== platform =====

    // [platform-root]
    /// Platform declarations in a program with no `salvo.toml`.
    platform_root_no_manifest = "platform-root:no-manifest" (what: &str) => format!(
        "{what} is implemented in platform files, which are found through a platform root \
         named in the project's `salvo.toml` — and this program has no `salvo.toml`"
    );
    /// Platform declarations with no platform root for a backend.
    platform_root_no_root = "platform-root:no-root" (what: &str, backend: &str) => format!(
        "{what} is implemented in platform files, but `salvo.toml` names no platform root \
         for {backend}: add `[build] platform = \"…\"` (every backend) or `[{backend}] \
         platform = \"…\"`"
    );

    // [platform-tree]
    /// A module whose platform implementation file is missing.
    platform_tree_missing_host_file = "platform-tree:missing-host-file" (what: &str, module: &dyn std::fmt::Display, rel_path: &std::path::Path) => format!(
        "error: module `{module}` declares {what}, implemented by the host in `{}` under \
         the platform root, but that file does not exist: run `salvo platform generate` \
         to create the skeleton",
        rel_path.display()
    );

    // ===== naming =====

    // [fn-emit-name]
    /// Overloads no naming rule tells apart.
    fn_emit_name_indistinct_overloads = "fn-emit-name:indistinct-overloads" (module: &str, name: &str, which: &str) => format!(
        "module `{module}` declares overloads of `{name}` that no naming rule tells apart \
         ({which}): their parameter types, qualifiers, implicit parameters and return \
         types all agree, so neither backend can give them names of their own"
    );
    // ===== check =====

    // [actor-effect-kind]
    /// A plain effect bound to an actor.
    actor_effect_kind_plain_effect_actor = "actor-effect-kind:plain-effect-actor" (form: &dyn std::fmt::Display, name: &dyn std::fmt::Display) => format!(
        "`{form}` cannot bind `{name}` to an actor: it is a plain effect, and a \
         synchronous protocol has no mailbox — declare `actor effect {name}` (its \
         members then give up kept and `Mut` parameters, `proj` returns and non-sendable \
         payloads)"
    );

    // [actor-free-send-fn]
    /// A generic free `send fn`.
    actor_free_send_fn_generic = "actor-free-send-fn:generic" (fn_name: &dyn std::fmt::Display, generic: &dyn std::fmt::Display) => format!(
        "`send fn {fn_name}` cannot be generic: a mint carries captures and no type \
         arguments, so `{generic}` would have nothing to be chosen by"
    );
    /// A free `send fn` that keeps a parameter.
    actor_free_send_fn_kept_param = "actor-free-send-fn:kept-param" (fn_name: &dyn std::fmt::Display, param: &dyn std::fmt::Display) => format!(
        "`send fn {fn_name}` cannot keep `{param}`: a scheduled body outlives the frame \
         that minted it, so what it is given is always consumed — write `=> !{param}`, \
         or make `{fn_name}` an ordinary `fn`"
    );
    /// A free `send fn` taking a type that cannot cross.
    actor_free_send_fn_unsendable_param = "actor-free-send-fn:unsendable-param" (fn_name: &dyn std::fmt::Display, ty: &dyn std::fmt::Display, why: &dyn std::fmt::Display) => format!(
        "`send fn {fn_name}` cannot take `{ty}`: {why}, and everything a scheduled body \
         is given crosses a thread boundary"
    );
    /// A free `send fn` returning a `proj` view.
    actor_free_send_fn_borrowed_return = "actor-free-send-fn:borrowed-return" (fn_name: &dyn std::fmt::Display) => format!(
        "`send fn {fn_name}` cannot return a `proj` view: it would borrow a value the \
         minting frame owns"
    );
    /// A free `send fn` declaring an effect.
    actor_free_send_fn_effect = "actor-free-send-fn:effect" (fn_name: &dyn std::fmt::Display, eff: &dyn std::fmt::Display, why: &dyn std::fmt::Display) => format!(
        "`send fn {fn_name}` cannot declare `{eff}`: {why}. Take an `eff[…]` as a capture \
         and send to it — reaching an actor needs no effect declaration — or do that \
         work in the function that mints"
    );
    /// A `send fn` passed as a value.
    actor_free_send_fn_not_a_value = "actor-free-send-fn:not-a-value" (name: &dyn std::fmt::Display) => format!(
        "`{name}` is a `send fn`, so it is not a value: it runs by being scheduled, and a \
         function value runs by being called. Mint a continuation for it instead — \
         `replyto {name}(…)`"
    );
    /// A free `send fn` called directly.
    actor_free_send_fn_called = "actor-free-send-fn:called" (name: &dyn std::fmt::Display) => format!(
        "`{name}` is a `send fn`, so it runs by being scheduled rather than called: mint \
         a continuation for it with `replyto {name}(…)` and let whoever answers the \
         token run it"
    );

    // [actor-group]
    /// `in` of something that is not a group handle.
    actor_group_not_a_group = "actor-group:not-a-group" (gty: &dyn std::fmt::Display) => format!(
        "`in` takes a group handle — an `eff[ActorGroup<E>]` — and this is `{gty}`"
    );
    /// A spawn joining a group of none of its faces.
    actor_group_no_face = "actor-group:no-face" (of: &dyn std::fmt::Display, serves: &dyn std::fmt::Display) => format!(
        "this spawn answers no `eff[{of}]` to join the group with: it serves {serves} — \
         `in` needs a group of one of the handler's faces"
    );

    // [actor-mailbox]
    /// A handler with a mailbox that does not say how deep it is.
    actor_mailbox_no_capacity = "actor-mailbox:no-capacity" (handler: &dyn std::fmt::Display, why: &dyn std::fmt::Display) => format!(
        "`{handler}` has a mailbox — {why} — and has to say how deep it is: add `mailbox \
         {{ capacity: 16 }}` (or take it as a constructor parameter — `mailbox \
         {{ capacity: capacity }}`). There is no default, because a queue bound chosen \
         by the compiler is a performance cliff nobody wrote"
    );
    /// A mailbox slot on a handler with nothing to enqueue.
    actor_mailbox_nothing_to_enqueue = "actor-mailbox:nothing-to-enqueue" (handler: &dyn std::fmt::Display) => format!(
        "only a handler with something to enqueue has a mailbox, and `{handler}` has no \
         actor face and no `send fn` member: its members run on the caller's thread, so \
         there is no queue to bound"
    );
    /// A mailbox slot of the wrong type.
    actor_mailbox_slot_type = "actor-mailbox:slot-type" (expected: &dyn std::fmt::Display, got: &dyn std::fmt::Display) => format!(
        "a `mailbox` slot builds a `{expected}`, found `{got}`"
    );

    // [actor-mixed-handler]
    /// An `init` block in a mixed handler.
    actor_mixed_handler_init_block = "actor-mixed-handler:init-block" (handler: &dyn std::fmt::Display) => format!(
        "handler `{handler}` is mixed, and a mixed handler has no `init` block yet: start \
         it with a send member instead"
    );
    /// A handler of both actor and plain effects.
    actor_mixed_handler_two_kinds = "actor-mixed-handler:two-kinds" (handler: &dyn std::fmt::Display, async_kind: &dyn std::fmt::Display, sync_kind: &dyn std::fmt::Display) => format!(
        "handler `{handler}` implements effects of two kinds — {async_kind} is an `actor \
         effect` and {sync_kind} is not: a handler is bound one way or the other \
         (`spawn` or `use`), so its faces must agree"
    );
    /// A mixed handler bound with `use`.
    actor_mixed_handler_use_bound = "actor-mixed-handler:use-bound" (handler: &dyn std::fmt::Display) => format!(
        "handler `{handler}` is mixed — its state is confined to `send fn` members, and \
         its sync members send to that servant — so it can only be `spawn`ed: bound with \
         `use` there would be no mailbox for the sends to arrive on. Write `let handle = \
         spawn {handler}(...)` and `use handle`"
    );
    /// A servant `send fn` without a written deduction clause.
    actor_mixed_handler_send_clause = "actor-mixed-handler:send-clause" (fn_name: &dyn std::fmt::Display, entries: &dyn std::fmt::Display) => format!(
        "`send fn {fn_name}` implements no effect member, so its deduction clause must be \
         written out: a scheduled body outlives the frame that enqueued it, so every \
         parameter is consumed — `=> {entries}`"
    );
    /// A servant `send fn` that keeps a parameter.
    actor_mixed_handler_kept_param = "actor-mixed-handler:kept-param" (fn_name: &dyn std::fmt::Display, param: &dyn std::fmt::Display) => format!(
        "`send fn {fn_name}` cannot keep `{param}`: a scheduled body outlives the frame \
         that enqueued it, so every parameter is consumed (`=> !{param}`)"
    );
    /// A generic servant `send fn`.
    actor_mixed_handler_generic_send = "actor-mixed-handler:generic-send" (fn_name: &dyn std::fmt::Display, generic: &dyn std::fmt::Display) => format!(
        "`send fn {fn_name}` cannot be generic: a message carries payloads and no type \
         arguments, so `{generic}` would have nothing to be chosen by"
    );
    /// A servant `send fn` carrying a type that cannot cross.
    actor_mixed_handler_unsendable_param = "actor-mixed-handler:unsendable-param" (fn_name: &dyn std::fmt::Display, ty: &dyn std::fmt::Display, why: &dyn std::fmt::Display) => format!(
        "`send fn {fn_name}` cannot carry `{ty}`: {why}, and everything crossing to the \
         servant must be sendable"
    );
    /// An overloaded servant `send fn`.
    actor_mixed_handler_overloaded_send = "actor-mixed-handler:overloaded-send" (fn_name: &dyn std::fmt::Display) => format!(
        "`send fn {fn_name}` is overloaded, which a servant protocol does not support \
         yet: the message dispatch is by member name — rename one"
    );
    /// A call that is both a servant send and an effect member.
    actor_mixed_handler_send_or_member = "actor-mixed-handler:send-or-member" (name: &dyn std::fmt::Display, effects: &dyn std::fmt::Display) => format!(
        "`{name}` is both a `send fn` of this handler and a member of {effects} available \
         here: say which — `{name}@self(…)` for a send to this handler's servant, or \
         name the effect (`{name}@E(…)`)"
    );
    /// A received reply whose answer outlives the activation undeclared.
    actor_mixed_handler_undeclared_defer = "actor-mixed-handler:undeclared-defer" (name: &dyn std::fmt::Display, how: &dyn std::fmt::Display) => format!(
        "`{name}` is a reply this member received, and {how} lets its answer outlive the \
         activation: declare it — `=> defer {name}` — which is the handler's opt-in to \
         deferred answers, and what the deadlock graph prices"
    );
    /// A mixed handler of several plain effects.
    actor_mixed_handler_several_faces = "actor-mixed-handler:several-faces" (handler: &dyn std::fmt::Display, faces: &dyn std::fmt::Display) => format!(
        "handler `{handler}` implements several plain effects ({faces}), and a façade \
         behind several faces is not supported yet: split the handler, or give it a \
         single face"
    );
    /// A mixed handler with a `Mut` constructor parameter.
    actor_mixed_handler_mut_ctor_param = "actor-mixed-handler:mut-ctor-param" (handler: &dyn std::fmt::Display, param: &dyn std::fmt::Display) => format!(
        "`{handler}` cannot be shared: its constructor parameter `{param}` is `Mut`, and \
         the façade value carries a copy of every parameter — a mutable one would go two \
         ways at once. Move the mutable state into a field (the servant owns it), or \
         pass immutable data"
    );
    /// A mixed handler whose constructor parameter cannot cross.
    actor_mixed_handler_unsendable_ctor_param = "actor-mixed-handler:unsendable-ctor-param" (handler: &dyn std::fmt::Display, param: &dyn std::fmt::Display, ty: &dyn std::fmt::Display, why: &dyn std::fmt::Display) => format!(
        "`{handler}` cannot be shared: its constructor parameter `{param}` is `{ty}` — \
         {why}, and the façade value carries a copy of it to every thread that binds the \
         handle"
    );
    /// A servant's state read from a sync member.
    actor_mixed_handler_servant_state_sync = "actor-mixed-handler:servant-state-sync" (name: &dyn std::fmt::Display) => format!(
        "`{name}` is the servant's state, which a mixed handler confines to its `send fn` \
         members: a sync member runs on the caller's thread, where reading it would race \
         an activation — send to a member that answers instead"
    );
    /// A mixed handler's sync member calling a dependency.
    actor_mixed_handler_sync_member_dependency = "actor-mixed-handler:sync-member-dependency" (member: &dyn std::fmt::Display, effect: &dyn std::fmt::Display) => format!(
        "`{member}` is a member of `{effect}`, a dependency of this handler, and a mixed \
         handler's dependencies are its servant's: a sync member runs on the caller's \
         thread and cannot reach them. Call it from a `send fn` member and send to that"
    );

    // [actor-monitor-handler]
    /// A `with` clause on a spawn that shares a monitor.
    actor_monitor_handler_with_clause = "actor-monitor-handler:with-clause" (handler: &dyn std::fmt::Display) => format!(
        "`{handler}` is shared as a monitor, and a monitor's dependencies come from the \
         enclosing scope at the spawn — not from a `with` clause: bind the dependency \
         with `use` before this spawn and drop the clause"
    );
    /// A monitor's dependency with no handler in scope.
    actor_monitor_handler_missing_dep = "actor-monitor-handler:missing-dep" (handler: &dyn std::fmt::Display, want: &dyn std::fmt::Display) => format!(
        "handler `{handler}` depends on effect `{want}`, which has no handler in scope \
         here: register one before this spawn"
    );
    /// A monitor of several plain effects.
    actor_monitor_handler_several_faces = "actor-monitor-handler:several-faces" (handler: &dyn std::fmt::Display, faces: &dyn std::fmt::Display) => format!(
        "handler `{handler}` implements several plain effects ({faces}), and a shared \
         instance behind several faces is not supported yet: split the handler, or give \
         it a single face"
    );
    /// A monitor spawn with an `on` clause.
    actor_monitor_handler_on_pool = "actor-monitor-handler:on-pool" (handler: &dyn std::fmt::Display) => format!(
        "`{handler}` implements a plain effect, so this spawn shares it as a monitor — \
         its members run on the callers' threads, and there is nothing to place `on` a \
         pool. Remove the `on` clause"
    );
    /// A monitor spawn of a handler with a send member (a compiler bug).
    actor_monitor_handler_send_member = "actor-monitor-handler:send-member" (handler: &dyn std::fmt::Display, member: &dyn std::fmt::Display) => format!(
        "internal: monitor spawn of `{handler}` with send member `{member}` — the mixed \
         path should have taken it"
    );
    /// A monitor whose constructor parameter cannot cross.
    actor_monitor_handler_unsendable_param = "actor-monitor-handler:unsendable-param" (handler: &dyn std::fmt::Display, param: &dyn std::fmt::Display, ty: &dyn std::fmt::Display, why: &dyn std::fmt::Display) => format!(
        "`{handler}` cannot be shared: its constructor parameter `{param}` is `{ty}` — \
         {why}, and a shared handler's state must be sendable"
    );
    /// A monitor whose state field cannot cross.
    actor_monitor_handler_unsendable_field = "actor-monitor-handler:unsendable-field" (handler: &dyn std::fmt::Display, field: &dyn std::fmt::Display, ty: &dyn std::fmt::Display, why: &dyn std::fmt::Display) => format!(
        "`{handler}` cannot be shared: its state field `{field}` is `{ty}` — {why}, and a \
         shared handler's state must be sendable"
    );

    // [actor-replyto]
    /// A handler that mints continuations, bound with `use`.
    actor_replyto_use_bound = "actor-replyto:use-bound" (handler: &dyn std::fmt::Display) => format!(
        "handler `{handler}` mints a continuation with `replyto`, or names its own \
         address with `self@…`, so it can only be `spawn`ed: bound with `use` its \
         members run inline, and there is no mailbox for the answer to arrive on and no \
         address to name — write `spawn {handler}(...) on pool(1)` instead"
    );
    /// A continuation `on` something that is not a pool.
    actor_replyto_pool_type = "actor-replyto:pool-type" (pool_type: &dyn std::fmt::Display, pool_ty: &dyn std::fmt::Display) => format!(
        "a continuation runs on a `{pool_type}`, found `{pool_ty}`: `on pool(2)` builds \
         one, `on thread()` a dedicated one"
    );
    /// A `replyto` with the wrong number of captures.
    actor_replyto_capture_count = "actor-replyto:capture-count" (member: &dyn std::fmt::Display, params: &dyn std::fmt::Display, wanted: &dyn std::fmt::Display, found: &dyn std::fmt::Display) => format!(
        "`{member}` takes {params} parameter(s): the last is the answer the token carries \
         and the {wanted} before it are the captures, so `replyto` here wants {wanted} \
         capture(s), found {found}"
    );
    /// A `replyto` capture of the wrong type.
    actor_replyto_capture_mismatch = "actor-replyto:capture-mismatch" (want: &dyn std::fmt::Display, got: &dyn std::fmt::Display) => format!(
        "expected `{want}`, found `{got}`"
    );
    /// An `on` clause on a mint whose target is a member of this handler.
    actor_replyto_own_member_on = "actor-replyto:own-member-on" (form: &dyn std::fmt::Display) => format!(
        "`{form}` targeting a member of this handler takes no `on` clause: the answer \
         arrives on the actor's own mailbox, which is where the continuation belongs. A \
         placement is written where the *actor* is spawned, or on a mint whose target is \
         a free `send fn`"
    );
    /// A mint into the own handler outside a handler member.
    actor_replyto_outside_member = "actor-replyto:outside-member" (form: &dyn std::fmt::Display, detail: &dyn std::fmt::Display) => format!(
        "`{form}` mints a continuation into the handler it is written in, so it is legal \
         only inside a handler member{detail}"
    );
    /// A mint toward another actor's member.
    actor_replyto_other_actor_member = "actor-replyto:other-actor-member" (form: &dyn std::fmt::Display, member: &dyn std::fmt::Display, handlers: &dyn std::fmt::Display) => format!(
        "`{form}` targets a member of the handler it is written in, and `{member}` is a \
         member of {handlers} instead: minting toward another actor's member is not \
         supported yet. Have the handler that owns `{member}` mint the token and pass it \
         here — a `Reply<T>` is an ordinary linear value"
    );
    /// A mint naming no member of this handler.
    actor_replyto_unknown_member = "actor-replyto:unknown-member" (handler: &dyn std::fmt::Display, member: &dyn std::fmt::Display, form: &dyn std::fmt::Display) => format!(
        "handler `{handler}` has no member `{member}` for `{form}` to deliver to"
    );
    /// A mint targeting a member that is not a `send fn`.
    actor_replyto_not_send = "actor-replyto:not-send" (member: &dyn std::fmt::Display, form: &dyn std::fmt::Display) => format!(
        "`{member}` is not a `send fn`, so `{form}` cannot deliver to it: an answer \
         arrives as a message"
    );
    /// A `replyto` toward a send member with no parameter to receive the answer.
    actor_replyto_no_answer_param = "actor-replyto:no-answer-param" (member: &dyn std::fmt::Display, form: &dyn std::fmt::Display) => format!(
        "`{member}` takes no parameter, so `{form}` has nowhere to deliver the answer: its last \
         parameter receives it"
    );
    /// A mint into the own handler with the wrong number of captures.
    actor_replyto_member_capture_count = "actor-replyto:member-capture-count" (member: &dyn std::fmt::Display, params: &dyn std::fmt::Display, wanted: &dyn std::fmt::Display, form: &dyn std::fmt::Display, found: &dyn std::fmt::Display) => format!(
        "`{member}` takes {params} parameter(s): the last is the answer the token carries \
         and the {wanted} before it are the captures, so `{form}` here wants {wanted} \
         capture(s), found {found}"
    );

    // [actor-self-send]
    /// `k@self(…)` outside a handler member.
    actor_self_send_outside_member = "actor-self-send:outside-member" (member: &dyn std::fmt::Display, detail: &dyn std::fmt::Display) => format!(
        "`{member}@self(…)` names a member of the enclosing handler, so it is legal only \
         inside a handler member{detail}"
    );
    /// A self-send naming no member.
    actor_self_send_no_member = "actor-self-send:no-member" (handler: &dyn std::fmt::Display, member: &dyn std::fmt::Display) => format!(
        "handler `{handler}` has no member `{member}` to send to"
    );
    /// A self-send to a member that is not a `send fn`.
    actor_self_send_not_send = "actor-self-send:not-send" (member: &dyn std::fmt::Display) => format!(
        "`{member}` is not a `send fn`, so `{member}@self(…)` cannot reach it: a \
         self-send is a message, and a member that answers would have to wait for itself"
    );
    /// `k@self` as a value.
    actor_self_send_member_value = "actor-self-send:member-value" (member: &dyn std::fmt::Display) => format!(
        "`{member}@self` names a member of the enclosing handler, which is not a value: \
         call it (`{member}@self(…)`) to send it a message"
    );
    /// `self@…` outside a handler member.
    actor_self_send_address_outside_member = "actor-self-send:address-outside-member" () =>
        "`self@…` names the enclosing handler's own address, so it is legal only inside a \
         handler member or its `init` block";
    /// `self@Face` naming no actor face of the handler.
    actor_self_send_no_face = "actor-self-send:no-face" (ty: &dyn std::fmt::Display, handler: &dyn std::fmt::Display, faces: &dyn std::fmt::Display) => format!(
        "`self@{ty}`: handler `{handler}` has no actor face `{ty}` — it implements \
         `{faces}` — and an address is a face of an actor effect"
    );

    // [actor-send-fn]
    /// A `send fn` in a plain effect.
    actor_send_fn_plain_effect = "actor-send-fn:plain-effect" (member: &dyn std::fmt::Display, effect: &dyn std::fmt::Display) => format!(
        "`send fn {member}` needs an `actor effect`: a message is enqueued on an actor, \
         which a synchronous effect never has — declare `actor effect {effect}` if this \
         protocol is meant to be spawned"
    );
    /// A `send fn` with a return type.
    actor_send_fn_return_type = "actor-send-fn:return-type" (fn_name: &dyn std::fmt::Display) => format!(
        "`send fn {fn_name}` cannot declare a return type: sending a member enqueues it \
         and answers nothing, so a reply travels as a parameter — `send fn {fn_name}(…, \
         out: Reply<T>)`, which the sender mints with `replyto`"
    );

    // [actor-sendable]
    /// An actor effect member that keeps a parameter.
    actor_sendable_kept_payload = "actor-sendable:kept-payload" (member: &dyn std::fmt::Display, effect: &dyn std::fmt::Display, param: &dyn std::fmt::Display) => format!(
        "member `{member}` of `actor effect {effect}` cannot keep `{param}`: a message \
         payload crosses to another actor, so it is always consumed — write `=> \
         !{param}`, or make `{effect}` a plain effect"
    );
    /// An actor effect member carrying a type that cannot cross.
    actor_sendable_unsendable_payload = "actor-sendable:unsendable-payload" (member: &dyn std::fmt::Display, effect: &dyn std::fmt::Display, ty: &dyn std::fmt::Display, why: &dyn std::fmt::Display) => format!(
        "member `{member}` of `actor effect {effect}` cannot carry `{ty}`: {why}, and \
         everything crossing to another actor must be sendable"
    );
    /// An actor effect member returning a `ref` or `proj`.
    actor_sendable_borrowed_return = "actor-sendable:borrowed-return" (member: &dyn std::fmt::Display, effect: &dyn std::fmt::Display, what: &dyn std::fmt::Display) => format!(
        "member `{member}` of `actor effect {effect}` cannot return {what}: it would \
         borrow state the actor owns and keeps mutating"
    );
    /// A task capture of a type that cannot cross.
    actor_sendable_capture = "actor-sendable:capture" (member: &dyn std::fmt::Display, got: &dyn std::fmt::Display, why: &dyn std::fmt::Display) => format!(
        "a capture of `{member}` cannot be `{got}`: {why}, and a task's captures cross a \
         thread boundary"
    );

    // [actor-spawn-effect]
    /// `spawn` in a fn type.
    actor_spawn_effect_fn_type = "actor-spawn-effect:fn-type" () =>
        "a fn type cannot declare `spawn`: creating an actor is local to a body, so a \
         lambda may spawn exactly when the function containing it may";
    /// `spawn` inside a lambda.
    actor_spawn_effect_in_lambda = "actor-spawn-effect:in-lambda" () =>
        "`spawn` cannot be written inside a lambda: a function value's body runs wherever \
         it is called, and a fn type cannot declare `spawn` — spawn in the function that \
         holds the capability and pass the `eff[…]` handle";
    /// A fn declaring `spawn` used as a value.
    actor_spawn_effect_fn_value = "actor-spawn-effect:fn-value" (name: &dyn std::fmt::Display) => format!(
        "`{name}` declares `spawn`, so it cannot be used as a value: a function value runs \
         wherever it is called, and a fn type cannot declare `spawn` — call `{name}` from \
         the function that holds the capability"
    );
    actor_spawn_effect_missing = "actor-spawn-effect:missing" () =>
        "`spawn` requires the `spawn` capability in the function's effect list (`[use, \
         spawn]`)";
    /// A call of a fn needing `spawn` from one without it.
    actor_spawn_effect_callee_needs_spawn = "actor-spawn-effect:callee-needs-spawn" (name: &dyn std::fmt::Display) => format!(
        "`{name}` requires the `spawn` capability, so this function must declare it too \
         (`[spawn]` in its effect list)"
    );

    // [actor-spawn-expr]
    /// A spawn `on` something that is not a pool.
    actor_spawn_expr_pool_type = "actor-spawn-expr:pool-type" (pool_type: &dyn std::fmt::Display, pool_ty: &dyn std::fmt::Display) => format!(
        "a spawn runs on a `{pool_type}`, found `{pool_ty}`: `on pool(2)` builds one"
    );
    /// A spawn without `on`.
    actor_spawn_expr_no_pool = "actor-spawn-expr:no-pool" (handler: &dyn std::fmt::Display) => format!(
        "`spawn` must name the pool it runs on: write `on pool(n)` (or `on POOL` for a \
         pool already built). To register `{handler}` in this scope instead, write `use \
         {handler}(...)`"
    );
    /// A handler of several effects constructed in a spawn's `with` clause.
    actor_spawn_expr_with_several_faces = "actor-spawn-expr:with-several-faces" (handler: &dyn std::fmt::Display, faces: &dyn std::fmt::Display) => format!(
        "handler `{handler}` implements several effects ({faces}), so it cannot be \
         constructed in a spawn's `with` clause: the child would own it, and one \
         instance cannot be two of its dependencies — spawn it separately and pass an \
         `eff[…]` per face"
    );
    /// A handler with dependencies constructed in a spawn's `with` clause.
    actor_spawn_expr_with_dependencies = "actor-spawn-expr:with-dependencies" (handler: &dyn std::fmt::Display, dep: &dyn std::fmt::Display, effect: &dyn std::fmt::Display) => format!(
        "handler `{handler}` depends on effect `{dep}`, so it cannot be constructed in a \
         spawn's `with` clause: give the child a `eff[…]` of an actor serving `{effect}` \
         instead, or construct it inside the child with `use`"
    );
    /// A spawn's `with` item that is neither a handler nor a handle.
    actor_spawn_expr_with_not_a_handler = "actor-spawn-expr:with-not-a-handler" (ty: &dyn std::fmt::Display) => format!(
        "a spawn's `with` clause supplies handlers: write a handler construction \
         (`SomeHandler(...)`) or a `eff[…]` of the effect an actor already serves, not a \
         `{ty}`"
    );

    // [actor-spawn-inherit]
    /// A dependency several instances in scope could supply.
    actor_spawn_inherit_ambiguous_dep = "actor-spawn-inherit:ambiguous-dep" (handler: &dyn std::fmt::Display, want: &dyn std::fmt::Display, instances: &dyn std::fmt::Display) => format!(
        "handler `{handler}` depends on effect `{want}`, and this scope has several \
         instances it could mean ({instances}): name the one you want with `with`"
    );
    /// A dependency neither the spawn nor the scope supplies.
    actor_spawn_inherit_missing_dep = "actor-spawn-inherit:missing-dep" (handler: &dyn std::fmt::Display, want: &dyn std::fmt::Display) => format!(
        "handler `{handler}` depends on effect `{want}`, which this spawn does not supply \
         and this scope has no handler for: bind one before the spawn (it is then \
         inherited), or supply it in the clause (`spawn {handler}(...) with \
         SomeHandler()`)"
    );
    /// A spawn's `with` item the handler does not depend on.
    actor_spawn_inherit_not_a_dep = "actor-spawn-inherit:not-a-dep" (handler: &dyn std::fmt::Display, eff: &dyn std::fmt::Display) => format!(
        "handler `{handler}` does not depend on effect `{eff}`, so supplying it here has \
         no effect"
    );

    // [actor-use-addr]
    /// `use … on POOL` of a handler with several faces.
    actor_use_addr_several_faces = "actor-use-addr:several-faces" () =>
        "`use … on POOL` binds one face, and this handler has several: spawn it (`let (a, \
         b) = spawn H(...) on POOL`) and `use` each face yourself";
    /// `use` of a tuple that is not all handles.
    actor_use_addr_tuple = "actor-use-addr:tuple" (ty: &dyn std::fmt::Display) => format!(
        "`use` binds a handler or an effect handle, and `{ty}` is a tuple that is not all \
         handles"
    );
    /// `use` of something that is neither a handler nor a handle.
    actor_use_addr_not_a_handle = "actor-use-addr:not-a-handle" (ty: &dyn std::fmt::Display) => format!(
        "`use` registers a handler or binds an `eff[…]`, and `{ty}` is neither: write a \
         handler construction (`use SomeHandler(...)`), or bind the addr a `spawn` \
         answered"
    );
    /// A send through an effect not in scope.
    actor_use_addr_not_in_scope = "actor-use-addr:not-in-scope" (effect_name: &dyn std::fmt::Display) => format!(
        "effect `{effect_name}` is not in scope here"
    );
    /// A send through a handle naming no member.
    actor_use_addr_no_member = "actor-use-addr:no-member" (instance: &dyn std::fmt::Display, effect_name: &dyn std::fmt::Display, member: &dyn std::fmt::Display) => format!(
        "`{instance}` serves effect `{effect_name}`, which has no member named `{member}`, \
         and no function named `{member}` takes it as its first argument"
    );
    /// A call through a handle to a member that is not a `send fn`.
    actor_use_addr_not_send = "actor-use-addr:not-send" (member: &dyn std::fmt::Display) => format!(
        "`{member}` is not a `send fn`, so it cannot be called through a `eff[…]`: an \
         actor serves messages, and a member that answers would have to park its caller"
    );

    // [actor-waitfor]
    /// A `waitfor` inside a lambda.
    actor_waitfor_in_lambda = "actor-waitfor:in-lambda" () =>
        "`waitfor` cannot be written inside a lambda: a function value runs wherever it \
         is called, so the wait would occupy call sites nothing can enumerate — wait in \
         the function that calls the value, and pass what it needs";
    /// A `waitfor` binding annotated with something other than a `Reply<T>`.
    actor_waitfor_binding_type = "actor-waitfor:binding-type" (reply_type: &dyn std::fmt::Display, other: &dyn std::fmt::Display) => format!(
        "`waitfor` mints a reply token, so its binding is a `{reply_type}<T>`, not a \
         `{other}`"
    );

    // [assert-fn]
    /// An assertion message that is not a `Str`.
    assert_fn_message_not_str = "assert-fn:message-not-str" (t: &dyn std::fmt::Display) => format!(
        "an assertion's message must be a `Str`, found `{t}`"
    );
    /// A `todo!()` (a warning).
    assert_fn_todo = "assert-fn:todo" () =>
        "`todo!()` marks code that is not implemented yet";

    // [call-resolve]
    /// A call or fn value naming no function in scope.
    call_resolve_unknown_fn = "call-resolve:unknown-fn" (name: &dyn std::fmt::Display) => format!(
        "no function named `{name}` is in scope"
    );
    /// A call of a local whose type is a type parameter.
    call_resolve_type_param_call = "call-resolve:type-param-call" (name: &dyn std::fmt::Display, vty: &dyn std::fmt::Display) => format!(
        "`{name}` is a type parameter (`{vty}`), so nothing is known about its values — \
         including whether they are functions. Declare it with a fn type to call it"
    );
    /// A call of a local that is not a function.
    call_resolve_not_callable_local = "call-resolve:not-callable-local" (name: &dyn std::fmt::Display, vty: &dyn std::fmt::Display) => format!(
        "`{name}` is not callable: its type is `{vty}`"
    );
    /// A call of an expression that is not a function.
    call_resolve_not_callable = "call-resolve:not-callable" (cty: &dyn std::fmt::Display) => format!(
        "this expression is not callable: its type is `{cty}`"
    );
    /// A fn value called with an argument of the wrong type.
    call_resolve_fn_value_arg_mismatch = "call-resolve:fn-value-arg-mismatch" (callee: &dyn std::fmt::Display, p: &dyn std::fmt::Display, aty: &dyn std::fmt::Display) => format!(
        "{callee} takes `{p}` here, found `{aty}`"
    );
    /// A fn value called with an argument that lacks what the parameter claims.
    call_resolve_fn_value_claim_mismatch = "call-resolve:fn-value-claim-mismatch" (callee: &dyn std::fmt::Display, p: &dyn std::fmt::Display, aty: &dyn std::fmt::Display) => format!(
        "{callee} takes `{p}` here, found `{aty}`: the argument does not carry what the \
         parameter claims"
    );
    /// A fn value called with the wrong number of arguments.
    call_resolve_fn_value_arg_count = "call-resolve:fn-value-arg-count" (callee: &dyn std::fmt::Display, expected: &dyn std::fmt::Display, found: &dyn std::fmt::Display) => format!(
        "{callee} takes {expected} argument(s), found {found}"
    );
    /// A call no overload fits, with the reason.
    call_resolve_no_overload_why = "call-resolve:no-overload-why" (name: &dyn std::fmt::Display, args: &dyn std::fmt::Display, hint: &dyn std::fmt::Display) => format!(
        "no matching overload for `{name}({args})`: {hint}"
    );
    /// [proj-write-own-state] A write (or a call) that would drop a state
    /// qualifier the declaration of a struct field fixes: `place` the
    /// place that would lose it (`` `s.inner` ``, `` an element of `s.xs` ``),
    /// `field` the field's declaration (`S.inner: Healthy Mut P`),
    /// `whole` the field's place, which an assignment may change whole.
    proj_write_own_state_declared_field = "proj-write-own-state:declared-field" (what: &dyn std::fmt::Display, q: &dyn std::fmt::Display, place: &dyn std::fmt::Display, field: &dyn std::fmt::Display, whole: &dyn std::fmt::Display) => format!(
        "{what} would drop `{q}` from {place}, which the declaration `{field}` fixes; \
         declare the field without `{q}`, or assign {whole} whole with a value that has it"
    );
    /// A call no overload fits.
    call_resolve_no_overload = "call-resolve:no-overload" (name: &dyn std::fmt::Display, args: &dyn std::fmt::Display, hint: &dyn std::fmt::Display) => format!(
        "no matching overload for `{name}({args})`{hint}"
    );

    // [call-type-args]
    /// A call whose type arguments nothing determines.
    call_type_args_cannot_infer = "call-type-args:cannot-infer" (plural: &dyn std::fmt::Display, list: &dyn std::fmt::Display, name: &dyn std::fmt::Display, pronoun: &dyn std::fmt::Display) => format!(
        "cannot infer type argument{plural} {list} of `{name}`: no argument determines \
         {pronoun} and neither does the context — write the type argument{plural} \
         (`{name}<...>(...)`) or annotate where the result goes"
    );

    // [cmp-binder]
    /// A `?name` argument naming no function slot.
    cmp_binder_unknown_slot = "cmp-binder:unknown-slot" (slot: &dyn std::fmt::Display, known: &dyn std::fmt::Display) => format!(
        "`?{slot}` names no function slot here{known}"
    );
    /// More function-slot arguments than slots.
    cmp_binder_too_many = "cmp-binder:too-many" (count: &dyn std::fmt::Display, names: &dyn std::fmt::Display) => format!(
        "too many arguments: this declaration has {count} function slot(s){names}"
    );
    /// A function slot filled twice.
    cmp_binder_filled_twice = "cmp-binder:filled-twice" (slot: &dyn std::fmt::Display) => format!(
        "the function slot `?{slot}` is filled twice"
    );

    // [cmp-carry]
    /// A carried identity that does not fit the callee's implicit.
    cmp_carry_carried_mismatch = "cmp-carry:carried-mismatch" (callee: &dyn std::fmt::Display, implicit: &dyn std::fmt::Display, id: &dyn std::fmt::Display, want: &dyn std::fmt::Display) => format!(
        "`{callee}` needs the `{implicit}` this value was \
         built with — `{id}` — and it does \
         not fit `?{implicit}: {want}` here"
    );
    /// [cmp-carry-override] A value written for a binder the arguments
    /// already carry.
    cmp_carry_override_carried = "cmp-carry:override-carried" (callee: &dyn std::fmt::Display, implicit: &dyn std::fmt::Display, id: &dyn std::fmt::Display) => format!(
        "`{callee}`'s `{implicit}` is the one its argument was built with — \
         `{id}` — so it is given already: drop `{implicit} = ...`"
    );
    /// A value with no identity where a carried one is claimed.
    cmp_carry_no_identity = "cmp-carry:no-identity" () =>
        "this value has no identity a type can carry: the position's claim names the \
         function it was built with, so pass a named top-level `fn` (a lambda or a local \
         cannot be named in a type)";
    /// A carried identity that does not fit its slot.
    cmp_carry_slot_mismatch = "cmp-carry:slot-mismatch" (id: &dyn std::fmt::Display, slot: &dyn std::fmt::Display, name: &dyn std::fmt::Display, want: &dyn std::fmt::Display) => format!(
        "`{id}` does not fit the `{slot}` slot of `{name}`, which needs `{want}`"
    );
    /// A `?Group` slot spread naming no group.
    cmp_carry_unknown_group = "cmp-carry:unknown-group" (name: &dyn std::fmt::Display) => format!(
        "no `fns` group named `{name}` is in scope: `?{name}` spreads a group's members \
         as function slots"
    );
    /// A type where a function identity goes.
    cmp_carry_type_not_identity = "cmp-carry:type-not-identity" () =>
        "a function slot takes a function identity — a name like `cmp`, `cmp@Person` or \
         the signature's `?cmp` — not a type";
    /// A function identity written with qualifiers or type arguments.
    cmp_carry_identity_not_plain = "cmp-carry:identity-not-plain" () =>
        "a function identity is a plain name (`cmp`, `cmp@Person`): it takes no \
         qualifiers and no type arguments of its own";
    /// A local or lambda where a function identity goes.
    cmp_carry_local_identity = "cmp-carry:local-identity" (name: &dyn std::fmt::Display) => format!(
        "`{name}` is a local here, and a lambda or local has no identity a type can \
         carry: declare it as a `fn` (a type carries only what it can print — a named, \
         top-level, capture-free function)"
    );
    /// A type parameter where a function identity goes.
    cmp_carry_type_param_identity = "cmp-carry:type-param-identity" (name: &dyn std::fmt::Display) => format!(
        "`{name}` is a type parameter, and this position carries a function identity: \
         name a function, or the signature's binder (`?{name}`)"
    );
    /// A function identity naming no function in scope.
    cmp_carry_unknown_fn = "cmp-carry:unknown-fn" (name: &dyn std::fmt::Display) => format!(
        "no function `{name}` in scope to carry here"
    );
    /// A function identity several functions fit.
    cmp_carry_ambiguous = "cmp-carry:ambiguous" (shown: &dyn std::fmt::Display, want: &dyn std::fmt::Display, text: &dyn std::fmt::Display) => format!(
        "the identity `{shown}` is ambiguous at `{want}`: {text}"
    );

    // [col-index-resolve]
    /// `[]` on something that is not an array.
    col_index_resolve_not_indexable = "col-index-resolve:not-indexable" (other: &dyn std::fmt::Display) => format!(
        "`{other}` cannot be indexed with `[]`: only arrays can, and other collections \
         expose element access as functions (e.g. `get(collection, index)`)"
    );
    // [type-array]
    /// `arr[i] = v` on an array that is not `Mut`.
    type_array_immutable_write = "type-array:immutable-write" (base_ty: &dyn std::fmt::Display) => format!(
        "cannot replace an element of `{base_ty}`: only a `Mut Array` may have its \
         elements replaced; declare it `Mut Array<…>`, or `copy` it into one"
    );

    // [comptime-fields]
    /// A compile-time type in an ordinary type position.
    comptime_fields_data_position = "comptime-fields:data-position" (name: &dyn std::fmt::Display) => format!(
        "`{name}` is a compile-time type (`core.comptime`): it describes a type to a \
         `comptime fn` and is never a value, so it cannot appear in an ordinary type \
         position"
    );
    /// A literal of a compile-time type.
    comptime_fields_literal = "comptime-fields:literal" (name: &dyn std::fmt::Display) => format!(
        "`{name}` is a compile-time type (`core.comptime`) and has no values: the \
         compiler fills it for a `comptime fn`, and nothing constructs one"
    );

    // [comptime-inline]
    /// A comptime statement that reached the checker (a compiler bug).
    comptime_inline_not_expanded = "comptime-inline:not-expanded" () =>
        "internal: a comptime statement reached the checker — the comptime expansion did \
         not run";

    // [comptime-qualifier]
    /// A comptime qualifier written in a type.
    comptime_qualifier_in_type = "comptime-qualifier:in-type" (qualifier: &dyn std::fmt::Display) => format!(
        "`{qualifier}` is a comptime qualifier: it is written before a field's name \
         (`{qualifier}(…) port: Int`) or a declaration, and is never part of a type"
    );
    /// A comptime qualifier applied twice.
    comptime_qualifier_applied_twice = "comptime-qualifier:applied-twice" (name: &dyn std::fmt::Display) => format!(
        "qualifier `{name}` is applied more than once"
    );
    /// A qualifier that is not comptime written where a comptime one goes.
    comptime_qualifier_not_comptime_annotation = "comptime-qualifier:not-comptime-annotation" (name: &dyn std::fmt::Display, place: &dyn std::fmt::Display, subject: &dyn std::fmt::Display) => format!(
        "`{name}` is not a comptime qualifier: what is written {place} is a `comptime \
         qualifier … of {subject}`, read by comptime code; a claim about the value goes \
         in the type"
    );
    /// A comptime qualifier written with type arguments.
    comptime_qualifier_type_args = "comptime-qualifier:type-args" (name: &dyn std::fmt::Display) => format!(
        "`{name}` takes no type arguments"
    );
    /// A comptime qualifier with the wrong number of constants.
    comptime_qualifier_const_count = "comptime-qualifier:const-count" (name: &dyn std::fmt::Display, expected: &dyn std::fmt::Display, found: &dyn std::fmt::Display) => format!(
        "`{name}` takes {expected} constant(s), found {found}"
    );
    /// A comptime qualifier's slot given something other than a constant.
    comptime_qualifier_slot_not_constant = "comptime-qualifier:slot-not-constant" () =>
        "a comptime qualifier's slot takes a constant (`'p'`, `\"rm\"`, `3`): nothing \
         else exists where it is written";
    /// A comptime qualifier of something other than `Field` or `Struct`.
    comptime_qualifier_subject = "comptime-qualifier:subject" (subject: &dyn std::fmt::Display) => format!(
        "a comptime qualifier describes a `core.comptime` `Field` or `Struct`, not \
         `{subject}`"
    );
    /// A comptime qualifier with a body.
    comptime_qualifier_body = "comptime-qualifier:body" (qualifier: &dyn std::fmt::Display) => format!(
        "comptime qualifier `{qualifier}` cannot have a body: it is written on a \
         declaration and read by comptime code, so there is nothing to test or refine"
    );
    /// A comptime qualifier with type parameters or fn slots.
    comptime_qualifier_generics = "comptime-qualifier:generics" (qualifier: &dyn std::fmt::Display, subject: &dyn std::fmt::Display) => format!(
        "comptime qualifier `{qualifier}` takes no type parameters or fn slots: \
         `{subject}` already ranges over every declaration it can describe"
    );
    /// A comptime qualifier slot of a type other than `Int`, `Char` or `Str`.
    comptime_qualifier_slot_type = "comptime-qualifier:slot-type" (ty: &dyn std::fmt::Display) => format!(
        "a comptime qualifier's slot holds a constant: `Int`, `Char` or `Str`, not `{ty}`"
    );

    // [copy-scalar-free]
    /// A `!v` on a Copy scalar parameter (a warning).
    copy_scalar_free_moved_scalar = "copy-scalar-free:moved-scalar" (ty: &dyn std::fmt::Display, param: &dyn std::fmt::Display) => format!(
        "moving an `{ty}` is a copy, so `!{param}` changes nothing for the caller: drop it"
    );

    // [decl-body]
    /// A bodiless declaration without a return type.
    decl_body_return_type = "decl-body:return-type" (kind: &dyn std::fmt::Display, name: &dyn std::fmt::Display) => format!(
        "{kind} `{name}` must declare its return type (write `-> None` when it returns no \
         value): with no body to infer from, the signature is the whole contract"
    );
    /// A bodiless declaration without an effect list.
    decl_body_effect_list = "decl-body:effect-list" (kind: &dyn std::fmt::Display, name: &dyn std::fmt::Display) => format!(
        "{kind} `{name}` must declare its effect list (write `[]` when it is pure): with \
         no body to infer from, the signature is the whole contract"
    );

    // [deduce-conditional]
    /// A conditional response naming no parameter.
    deduce_conditional_not_a_param = "deduce-conditional:not-a-param" (subject: &dyn std::fmt::Display, fn_name: &dyn std::fmt::Display) => format!(
        "a conditional response names `{subject}`, which is not a parameter of `{fn_name}`"
    );
    /// A conditional response about a moved parameter.
    deduce_conditional_moved = "deduce-conditional:moved" (subject: &dyn std::fmt::Display, fn_name: &dyn std::fmt::Display) => format!(
        "a conditional response speaks about `{subject}`, but `{fn_name}` moves it — a \
         caller knows nothing about a moved value afterwards. Keep the parameter (drop \
         its `!{subject}`)"
    );
    /// A conditional response naming no qualifier.
    deduce_conditional_unknown_qualifier = "deduce-conditional:unknown-qualifier" (qualifier: &dyn std::fmt::Display) => format!(
        "unknown qualifier `{qualifier}`"
    );
    /// A conditional response's qualifier that does not apply to its subject.
    deduce_conditional_not_applicable = "deduce-conditional:not-applicable" (qualifier: &dyn std::fmt::Display, subject: &dyn std::fmt::Display) => format!(
        "`{qualifier}` does not apply to `{subject}`"
    );
    /// A `return true` claiming `!is` where the claim holds.
    deduce_conditional_claims_not = "deduce-conditional:claims-not" (subject: &dyn std::fmt::Display, qualifier: &dyn std::fmt::Display) => format!(
        "this `return true` claims `{subject} !is {qualifier}`, but `{subject}` carries \
         `{qualifier}` on this path"
    );
    /// A `return true` claiming `is` where nothing proved it.
    deduce_conditional_unproven = "deduce-conditional:unproven" (subject: &dyn std::fmt::Display, qualifier: &dyn std::fmt::Display) => format!(
        "this `return true` claims `{subject} is {qualifier}`, but nothing on this path \
         proved it — narrow `{subject}` with `is` first"
    );

    // [deduce-field]
    /// A mutation outside the fields a clause promises.
    deduce_field_unpromised_mutation = "deduce-field:unpromised-mutation" (promised: &dyn std::fmt::Display, param: &dyn std::fmt::Display, did: &dyn std::fmt::Display) => format!(
        "this function's clause promises it mutates only {promised} of `{param}`, but the \
         body mutates {did}: widen the entry, or write `{param}: Mut` for the whole value"
    );

    // [deduce-reapply]
    /// A trusted `+Q` outside the file that declares `Q`.
    deduce_reapply_other_file = "deduce-reapply:other-file" (name: &dyn std::fmt::Display) => format!(
        "`+{name}` is trusted, so it is allowed only in the file that declares `{name}` — \
         exactly like a constructor"
    );
    /// A `+Q` in a `=>[…]` group.
    deduce_reapply_group_claim = "deduce-reapply:group-claim" (qualifier: &dyn std::fmt::Display, fn_name: &dyn std::fmt::Display) => format!(
        "`+{qualifier}` cannot appear in `{fn_name}`'s contract: a `=>[{fn_name}]` group \
         says what *that* function does, and nothing here could establish the claim on \
         its behalf. State what a call of someone else's function leaves behind with a \
         `refn` in the qualifier"
    );
    /// A `+Q` on no parameter.
    deduce_reapply_no_param = "deduce-reapply:no-param" (qualifier: &dyn std::fmt::Display) => format!(
        "`+{qualifier}` states what this function establishes about a *parameter*, so it \
         needs one: write it on the parameter's entry (`=> p: +{qualifier} Mut`)"
    );
    /// A `+Q` of a compiler qualifier.
    deduce_reapply_compiler_qualifier = "deduce-reapply:compiler-qualifier" (name: &dyn std::fmt::Display) => format!(
        "`{name}` cannot be established: it is the compiler's own qualifier — a \
         representation choice rather than a claim about the value — and nothing could \
         establish it. Only a qualifier declared in this file may be written `+{name}`"
    );
    /// A `+Q` of a qualifier another file declares.
    deduce_reapply_foreign_qualifier = "deduce-reapply:foreign-qualifier" (name: &dyn std::fmt::Display) => format!(
        "`+{name}` establishes `{name}`, which this file does not declare: a function may \
         only claim to establish a qualifier its own file owns, the same rule a \
         constructor fn and a refinement follow. Declare a constructor there, or consume \
         the value and return it as `{name}`"
    );
    /// A `+Q<…>` whose arguments differ from the parameter's claim.
    deduce_reapply_args_differ = "deduce-reapply:args-differ" (name: &dyn std::fmt::Display, args: &dyn std::fmt::Display, param: &dyn std::fmt::Display, declared: &dyn std::fmt::Display) => format!(
        "`+{name}<{args}>` does not match the claim on `{param}`, which is \
         `{name}<{declared}>`: a re-established claim is the parameter's own, so its \
         arguments cannot differ — a *different* one is a new value, and belongs in the \
         return type (`-> … as {name}<{args}>`)"
    );
    /// A `+Q` of a qualifier that does not apply to the parameter.
    deduce_reapply_does_not_apply = "deduce-reapply:does-not-apply" (name: &dyn std::fmt::Display, param_ty: &dyn std::fmt::Display, param: &dyn std::fmt::Display) => format!(
        "qualifier `{name}` does not apply to `{param_ty}`, so this function cannot \
         establish it on `{param}`"
    );
    /// A `+Q` of a qualifier with fn slots, written without them.
    deduce_reapply_no_identity = "deduce-reapply:no-identity" (name: &dyn std::fmt::Display, what: &dyn std::fmt::Display, slots: &dyn std::fmt::Display) => format!(
        "`+{name}` establishes a claim with no identity: `{name}` holds {what} that every \
         operation reading the claim binds, so the claim has to name what this function \
         established it with — write `+{name}<…, {slots}>`"
    );

    // [deduce-std-explicit]
    /// An exported std fn whose deduction clause leaves parameters out.
    deduce_std_explicit_uncovered_params = "deduce-std-explicit:uncovered-params" (fn_name: &dyn std::fmt::Display, params: &dyn std::fmt::Display, verb: &dyn std::fmt::Display, fix: &dyn std::fmt::Display) => format!(
        "exported `fn {fn_name}` in a `std = true` tree must declare a deduction clause \
         naming every parameter, so its ownership contract does not depend on the \
         program that uses it: {params} {verb} not covered{fix}"
    );

    // [deduce-syntax]
    /// A bodiless declaration whose clause leaves a parameter out.
    deduce_syntax_bodiless_clause = "deduce-syntax:bodiless-clause" (what: &dyn std::fmt::Display, param: &dyn std::fmt::Display) => format!(
        "{what} has no body to infer from, so its deduction clause must say what happens \
         to `{param}`: `=> {param}` to keep it, `=> !{param}` to consume it"
    );

    // [default-fits]
    /// A default that does not fit its parameter's type.
    default_fits_mismatch = "default-fits:mismatch" (expected: &dyn std::fmt::Display, got: &dyn std::fmt::Display, why: &dyn std::fmt::Display) => format!(
        "this default does not fit its type: expected `{expected}`, found `{got}`{why}"
    );

    // [doc-compilerrules]
    /// An `@compilerrules` without its bracketed rule list (a warning).
    doc_compilerrules_no_rules = "doc-compilerrules:no-rules" () =>
        "`@compilerrules` lists the rules it cites in brackets: `@compilerrules [rule-a, \
         rule-b]`, then how they apply here, if that needs saying";

    // [doc-tags]
    /// A doc tag this version does not know (a warning).
    doc_tags_unknown_tag = "doc-tags:unknown-tag" (tag: &dyn std::fmt::Display, known: &dyn std::fmt::Display) => format!(
        "`@{tag}` is not a doc tag: the tags are {known}"
    );
    /// An `@param` naming no parameter (a warning).
    doc_tags_param_unnamed = "doc-tags:param-unnamed" () =>
        "`@param` names the parameter it describes: `@param name  what it is`";
    /// An `@param` naming a parameter the fn does not have (a warning).
    doc_tags_param_unknown = "doc-tags:param-unknown" (param: &dyn std::fmt::Display, fn_name: &dyn std::fmt::Display) => format!(
        "`@param {param}`: `{fn_name}` has no parameter `{param}`"
    );
    /// An `@param` on something that is not a fn (a warning).
    doc_tags_param_not_fn = "doc-tags:param-not-fn" (name: &dyn std::fmt::Display) => format!(
        "`@param` describes a fn's parameter, and `{name}` is not a fn"
    );

    // [effect-alias]
    /// `use` or `spawn` in an effect alias.
    effect_alias_capability = "effect-alias:capability" () =>
        "an effect alias names effects: `use` and `spawn` are per-function capabilities, \
         not effects a group can stand for";
    /// A claim in an effect alias.
    effect_alias_claim = "effect-alias:claim" () =>
        "an effect alias is a set of effects, and a claim is about the binding of one \
         effect: write the claim where the effect is required";
    /// A claim on an effect alias.
    effect_alias_claim_alias = "effect-alias:claim-alias" (name: &dyn std::fmt::Display) => format!(
        "`{name}` is an effect alias (several effects), and a claim is about the binding \
         of one effect: write the claim on the individual effect"
    );
    /// An effect alias that is cyclic.
    effect_alias_cycle = "effect-alias:cycle" (alias: &dyn std::fmt::Display, chain: &dyn std::fmt::Display) => format!(
        "the effect alias `{alias}` is cyclic: {chain}"
    );

    // [effect-claim]
    /// A claim in a fn type.
    effect_claim_fn_type = "effect-claim:fn-type" (effect: &dyn std::fmt::Display) => format!(
        "a fn type's effects carry no claims — `{effect}` is refused here: declare the \
         claim on the function that calls the value"
    );
    /// A callee requiring claims the binding here does not make.
    effect_claim_unmet = "effect-claim:unmet" (name: &dyn std::fmt::Display, want: &dyn std::fmt::Display, effect: &dyn std::fmt::Display, have: &dyn std::fmt::Display) => format!(
        "`{name}` requires `[{want}]`, but the binding of `{effect}` here claims {have}: \
         bind a handler written `for {want}`, or declare the claim where it is bound"
    );
    /// A claim naming something other than a qualifier for `Effect`.
    effect_claim_not_a_claim = "effect-claim:not-a-claim" (name: &dyn std::fmt::Display, effect: &dyn std::fmt::Display) => format!(
        "`{name}` before `{effect}` is not a claim: a claim is a provenance qualifier \
         declared `for Effect`"
    );
    /// A claim qualifier written on a value type.
    effect_claim_on_value = "effect-claim:on-value" (name: &dyn std::fmt::Display, ty: &dyn std::fmt::Display) => format!(
        "`{name}` is a claim about an effect's binding (declared `for Effect`), so it \
         cannot qualify the value type `{ty}`"
    );
    /// A state qualifier declared for `Effect`.
    effect_claim_state = "effect-claim:state" (name: &dyn std::fmt::Display) => format!(
        "`{name}` is declared `for Effect`, so it is a claim about where a binding came \
         from: declare it `provenance qualifier {name} for Effect`"
    );

    // [effect-at]
    /// A `member@Effect` value whose own implicits cannot be filled.
    effect_at_value_incomplete = "effect-at:value-incomplete" (member: &dyn std::fmt::Display, effect: &dyn std::fmt::Display, want: &dyn std::fmt::Display, text: &dyn std::fmt::Display) => format!(
        "`{member}@{effect}` fits `{want}` here, but cannot be completed: {text}"
    );
    /// A `member@Effect` value several candidates fit.
    effect_at_value_ambiguous = "effect-at:value-ambiguous" (member: &dyn std::fmt::Display, effect: &dyn std::fmt::Display, want: &dyn std::fmt::Display, text: &dyn std::fmt::Display) => format!(
        "`{member}@{effect}` is ambiguous at `{want}`: {text}"
    );
    /// A `member@Effect` value that does not fit, with the reason.
    effect_at_value_near_miss = "effect-at:value-near-miss" (member: &dyn std::fmt::Display, effect: &dyn std::fmt::Display, want: &dyn std::fmt::Display, reason: &dyn std::fmt::Display) => format!(
        "`{member}@{effect}` does not fit `{want}`: {reason}"
    );
    /// A `member@Effect` value that does not fit.
    effect_at_value_no_fit = "effect-at:value-no-fit" (member: &dyn std::fmt::Display, effect: &dyn std::fmt::Display, want: &dyn std::fmt::Display) => format!(
        "`{member}@{effect}` does not fit `{want}`"
    );
    /// A `member@Effect` value where no function type is expected.
    effect_at_value_not_expected = "effect-at:value-not-expected" (member: &dyn std::fmt::Display, effect: &dyn std::fmt::Display) => format!(
        "`{member}@{effect}` selects an effect's member, which is a value only where a \
         function type is expected and a handler for it is in scope: call it \
         (`{member}@{effect}(…)`), or pass it where a function is wanted"
    );
    /// An `@Effect` naming no effect in scope.
    effect_at_unknown_effect = "effect-at:unknown-effect" (effect: &dyn std::fmt::Display) => format!(
        "no effect named `{effect}` is in scope"
    );
    /// An `@Effect` call naming no member of the effect.
    effect_at_no_member = "effect-at:no-member" (effect: &dyn std::fmt::Display, member: &dyn std::fmt::Display) => format!(
        "effect `{effect}` has no member named `{member}`"
    );

    // [effect-available]
    /// A function value whose effect has no handler in scope.
    effect_available_fn_value = "effect-available:fn-value" (want: &dyn std::fmt::Display) => format!(
        "no handler for effect `{want}` in scope, required by this function value \
         (declare it in the function's effect list or `use` a handler)"
    );
    /// A member call none of whose effects has a handler in scope.
    effect_available_member_no_handler = "effect-available:member-no-handler" (name: &dyn std::fmt::Display, owners: &dyn std::fmt::Display) => format!(
        "`{name}` is a member of {owners}, none of which has a handler in scope: declare \
         one in the function's effect list or `use` a handler"
    );
    /// A callee's effect with no handler in scope.
    effect_available_callee_no_handler = "effect-available:callee-no-handler" (want: &dyn std::fmt::Display, name: &dyn std::fmt::Display) => format!(
        "no handler for effect `{want}` in scope, required by `{name}` (declare it in the \
         function's effect list or `use` a handler)"
    );
    /// An effect with no handler in scope.
    effect_available_no_handler = "effect-available:no-handler" (want: &dyn std::fmt::Display) => format!(
        "no handler for effect `{want}` in scope (declare it in the function's effect \
         list or `use` a handler)"
    );
    /// A handler member calling a member of its own handler's effect.
    effect_available_own_effect = "effect-available:own-effect" (member: &dyn std::fmt::Display, of: &dyn std::fmt::Display, remedy: &dyn std::fmt::Display) => format!(
        "a handler member cannot call `{member}`, a member of `{of}` — the effect its own \
         handler implements: a handler cannot dispatch to itself, and declaring `{of}` \
         as a dependency would bind to the handler registered *before* this one. {remedy}"
    );
    /// A member call no handler in scope matches.
    effect_available_no_handler_matches = "effect-available:no-handler-matches" (effect: &dyn std::fmt::Display) => format!(
        "no handler for effect `{effect}` in scope matches this call (declare it in the \
         function's effect list or `use` a handler)"
    );

    // [effect-disambiguation]
    /// A member call several handlers of one effect could take.
    effect_disambiguation_ambiguous = "effect-disambiguation:ambiguous" (effect: &dyn std::fmt::Display, member: &dyn std::fmt::Display) => format!(
        "ambiguous effect call: multiple `{effect}` handlers in scope; specify the type, \
         e.g. `{member}<T>()`"
    );

    // [effect-eff-handle]
    /// A projection `e[A]` of something that is not an effect handle.
    effect_eff_handle_not_a_handle = "effect-eff-handle:not-a-handle" (base_ty: &dyn std::fmt::Display) => format!(
        "`{base_ty}` is not an effect handle, so it has no effects to project — \
         projection `e[A]` narrows an `eff[…]` handle"
    );
    /// A projection of an effect the handle does not carry.
    effect_eff_handle_effect_not_carried = "effect-eff-handle:effect-not-carried" (base_ty: &dyn std::fmt::Display, w: &dyn std::fmt::Display) => format!(
        "`{base_ty}` does not carry effect `{w}`, so it cannot be projected out — \
         projection narrows to a subset"
    );
    /// An `eff[…]` merge item that is not a handle.
    effect_eff_handle_merge_not_handle = "effect-eff-handle:merge-not-handle" (ty: &dyn std::fmt::Display) => format!(
        "`eff[…]` merges effect handles, and `{ty}` is not one: each item is a bound \
         handle"
    );

    // [effect-generic-decl]
    /// An effect-argument effect bound while a sibling instance is.
    effect_generic_decl_sibling_bound = "effect-generic-decl:sibling-bound" (effect: &dyn std::fmt::Display, sibling: &dyn std::fmt::Display, name: &dyn std::fmt::Display) => format!(
        "`{effect}` cannot be bound while `{sibling}` is: an effect whose arguments are \
         effects is one type in the generated code, so one scope holds one instance of \
         `{name}` — bind this one in a nested block (`{{ use …; … }}`), or after the \
         other has gone out of scope"
    );

    // [effect-handler-deps]
    /// A handler whose dependency has no handler in scope.
    effect_handler_deps_missing = "effect-handler-deps:missing" (handler: &dyn std::fmt::Display, want: &dyn std::fmt::Display) => format!(
        "handler `{handler}` depends on effect `{want}`, which has no handler in scope \
         here: register one before it, or supply it with `with {want}Handler(...)`"
    );
    /// A handler depending on `use`.
    effect_handler_deps_use = "effect-handler-deps:use" (handler: &dyn std::fmt::Display) => format!(
        "handler `{handler}` cannot depend on `use`: a handler registers no handlers of \
         its own"
    );
    /// A handler depending on `Throw`.
    effect_handler_deps_throw = "effect-handler-deps:throw" (handler: &dyn std::fmt::Display, throw_effect: &dyn std::fmt::Display) => format!(
        "handler `{handler}` cannot depend on `{throw_effect}`: a throw is delimited by a \
         `try {{ ... }}` block, not supplied by a handler"
    );
    /// A handler declaring one dependency twice.
    effect_handler_deps_duplicate = "effect-handler-deps:duplicate" (handler: &dyn std::fmt::Display, effect: &dyn std::fmt::Display) => format!(
        "handler `{handler}` declares `{effect}` twice"
    );

    // [effect-handler-generics]
    /// A handler written with the wrong number of type arguments.
    effect_handler_generics_type_arg_count = "effect-handler-generics:type-arg-count" (handler: &dyn std::fmt::Display, expected: &dyn std::fmt::Display, found: &dyn std::fmt::Display) => format!(
        "handler `{handler}` takes {expected} type argument(s), found {found}"
    );
    /// A handler type argument an argument contradicts.
    effect_handler_generics_conflict = "effect-handler-generics:conflict" (handler: &dyn std::fmt::Display, name: &dyn std::fmt::Display, written: &dyn std::fmt::Display, ty: &dyn std::fmt::Display) => format!(
        "handler `{handler}` was used at `{name} = {written}`, but an argument makes it \
         `{ty}`"
    );
    /// A handler argument that does not fit its parameter.
    effect_handler_generics_arg_mismatch = "effect-handler-generics:arg-mismatch" (handler: &dyn std::fmt::Display, pname: &dyn std::fmt::Display, sp: &dyn std::fmt::Display, logical: &dyn std::fmt::Display) => format!(
        "handler `{handler}` declares `{pname}: {sp}`, and this argument is `{logical}`"
    );

    // [effect-handler-multi]
    /// A handler naming one effect twice.
    effect_handler_multi_face_twice = "effect-handler-multi:face-twice" (handler: &dyn std::fmt::Display, ty: &dyn std::fmt::Display) => format!(
        "handler `{handler}` already implements `{ty}`: a handler wears each face once"
    );
    /// An intrinsic or platform handler of several effects.
    effect_handler_multi_bodyless_faces = "effect-handler-multi:bodyless-faces" (kind: &dyn std::fmt::Display, handler: &dyn std::fmt::Display) => format!(
        "`{kind} handler {handler}` implements several effects: its members are \
         implemented outside Salvo, where one class implements one generated interface — \
         declare one handler per effect"
    );
    /// A handler missing a member of an effect it implements.
    effect_handler_multi_missing_member = "effect-handler-multi:missing-member" (handler: &dyn std::fmt::Display, effect: &dyn std::fmt::Display, member: &dyn std::fmt::Display, params: &dyn std::fmt::Display) => format!(
        "handler `{handler}` does not implement `{effect}.{member}({params})`: a handler \
         covers every member of every effect it implements"
    );
    /// One member implementing two faces' members whose signatures differ.
    effect_handler_multi_member_conflict = "effect-handler-multi:member-conflict" (member: &dyn std::fmt::Display, first: &dyn std::fmt::Display, first_member: &dyn std::fmt::Display, other: &dyn std::fmt::Display, other_member: &dyn std::fmt::Display) => format!(
        "`{member}` implements `{first}.{first_member}` and `{other}.{other_member}`, \
         whose signatures differ in what overloading cannot see — the parameters are the \
         same, so one member cannot answer for both: give them different parameters, or \
         split the faces across two handlers"
    );

    // [handler-member-ns]
    /// A method written in the namespace of an effect the handler does not implement.
    handler_member_ns_not_an_effect = "handler-member-ns:not-an-effect" (method: &dyn std::fmt::Display, pin: &dyn std::fmt::Display, handler: &dyn std::fmt::Display) => format!(
        "`fn {method}` is written in the namespace of `{pin}`, which handler `{handler}` does not \
         implement: name one of its effects, or add `{pin}` to its `for` list"
    );
    /// A method written in an effect's namespace that the effect has no member for.
    handler_member_ns_no_member = "handler-member-ns:no-member" (method: &dyn std::fmt::Display, effect: &dyn std::fmt::Display, member: &dyn std::fmt::Display) => format!(
        "`fn {method}` implements `{effect}.{member}`, but effect `{effect}` has no member `{member}`"
    );
    /// A method in an effect's namespace whose signature is not its member's.
    handler_member_ns_signature = "handler-member-ns:signature" (method: &dyn std::fmt::Display, params: &dyn std::fmt::Display) => format!(
        "`fn {method}` does not have the signature of the member it implements: write its parameters \
         and result as the effect declares them (`({params})`)"
    );
    /// A method in an effect's namespace that is a `send fn` for a plain member, or a plain method for a `send` one.
    handler_member_ns_send = "handler-member-ns:send" (method: &dyn std::fmt::Display, effect: &dyn std::fmt::Display, is_send: bool) => format!(
        "`{}{method}` implements a member of `{effect}` that {}: a `send` member is answered by a `send fn` and a plain member by a plain `fn`",
        if is_send { "send fn " } else { "fn " },
        if is_send { "is not a `send fn`" } else { "is a `send fn`" }
    );
    /// Two methods for one member of one effect, one of them written in the effect's namespace.
    handler_member_ns_duplicate = "handler-member-ns:duplicate" (effect: &dyn std::fmt::Display, member: &dyn std::fmt::Display, first: &dyn std::fmt::Display, second: &dyn std::fmt::Display) => format!(
        "`{second}` implements `{effect}.{member}` again: `{first}` already does, so a flat method \
         and a method in the namespace of `{effect}` cannot both stand for one member"
    );

    // [effect-intercept]
    /// An intercepting handler with nothing in scope to wrap.
    effect_intercept_nothing_to_wrap = "effect-intercept:nothing-to-wrap" (handler: &dyn std::fmt::Display, want: &dyn std::fmt::Display) => format!(
        "handler `{handler}` intercepts `{want}` — it depends on the effect it implements \
         — but no handler for `{want}` is registered before this `use`, and the `with` \
         clause does not supply one: an intercepting handler wraps the instance already \
         in scope, or the one you name with `with`"
    );

    // [effect-member-call]

    // [effect-member-no-effects]
    /// Effect dependencies on a member.
    effect_member_no_effects_declared = "effect-member-no-effects:declared" (what: &dyn std::fmt::Display) => format!(
        "{what} cannot declare effect dependencies yet"
    );

    // [effect-member-overload]

    // [effect-member-unique]
    /// Two members of an effect with one name and parameter types.
    effect_member_unique_duplicate = "effect-member-unique:duplicate" (effect: &dyn std::fmt::Display, member: &dyn std::fmt::Display) => format!(
        "effect `{effect}` already declares a member named `{member}` with these \
         parameter types: members overload like functions, so two of them must differ in \
         what they take"
    );

    // [effect-no-dup]
    /// One effect twice in an effect list.
    effect_no_dup_duplicate = "effect-no-dup:duplicate" (effect: &dyn std::fmt::Display) => format!(
        "duplicate effect `{effect}` in the effect list (two effects of the same type \
         must differ in their generic arguments)"
    );

    // [effect-not-data]
    /// An effect in a data position.
    effect_not_data_data_position = "effect-not-data:data-position" (name: &dyn std::fmt::Display) => format!(
        "`{name}` is an effect, not a data type: effects appear in a function's effect \
         list (`[{name}]`) or a handler's `for` clause, and their handlers are reached \
         with `use`"
    );

    // [effect-prereq]
    /// Prerequisites on an actor effect.
    effect_prereq_actor_effect = "effect-prereq:actor-effect" (name: &dyn std::fmt::Display) => format!(
        "`actor effect {name}` cannot have prerequisites: a mailbox protocol that needs \
         another effect in scope is not supported yet"
    );
    /// `use` or `spawn` as a prerequisite.
    effect_prereq_capability = "effect-prereq:capability" () =>
        "a prerequisite names an effect: `use` and `spawn` are capabilities of a \
         function, not something an effect can require";
    /// A claim in a prerequisite.
    effect_prereq_claim = "effect-prereq:claim" () =>
        "a prerequisite cannot carry a claim: it is whatever binding is around every use \
         of the effect";
    /// A prerequisite naming no effect.
    effect_prereq_unknown = "effect-prereq:unknown" (pname: &dyn std::fmt::Display, name: &dyn std::fmt::Display) => format!(
        "unknown effect `{pname}` in the prerequisites of `{name}`"
    );
    /// An actor effect as a prerequisite.
    effect_prereq_actor_prereq = "effect-prereq:actor-prereq" (prereq: &dyn std::fmt::Display) => format!(
        "`{prereq}` is an actor effect, which cannot be a prerequisite yet"
    );
    /// An exported effect whose prerequisite is not exported.
    effect_prereq_not_exported = "effect-prereq:not-exported" (name: &dyn std::fmt::Display, prereq: &dyn std::fmt::Display) => format!(
        "`{name}` is exported but its prerequisite `{prereq}` is not: every module that \
         names `{name}` needs `{prereq}` too — export it"
    );
    /// Prerequisites that form a cycle.
    effect_prereq_cycle = "effect-prereq:cycle" (chain: &dyn std::fmt::Display) => format!(
        "effect prerequisites form a cycle: {chain}"
    );
    /// A handler whose face's prerequisite is not in scope.
    effect_prereq_face_needs = "effect-prereq:face-needs" (handler: &dyn std::fmt::Display, face: &dyn std::fmt::Display, want: &dyn std::fmt::Display) => format!(
        "handler `{handler}` implements `{face}`, which needs `{want}` in scope: `use` a \
         handler of `{want}` before it"
    );

    // [effect-state-store]
    /// A value moved out of handler storage the handler still owns.
    effect_state_store_moved_out = "effect-state-store:moved-out" (action: &dyn std::fmt::Display, name: &dyn std::fmt::Display, kind: &dyn std::fmt::Display, handler: &dyn std::fmt::Display) => format!(
        "cannot {action} `{name}`: it is a {kind} of handler `{handler}`, which still \
         owns it after this member returns — so the value cannot move out. Use \
         `copy({name})` to hand over an independent value"
    );

    // [effect-use-requires-use]
    /// A `use` in a fn without the `use` effect.
    effect_use_requires_use_missing = "effect-use-requires-use:missing" () =>
        "`use` requires the `use` effect in the function's effect list";

    // [effect-with-clause]
    /// A `with` clause on a `use` of an existing handle.
    effect_with_clause_on_handle = "effect-with-clause:on-handle" () =>
        "`with` supplies a handler's dependencies at construction, and this `use` binds \
         an existing handle — its dependencies were settled where it was built: drop the \
         clause";
    /// A `with` item that is neither a handler nor a handle.
    effect_with_clause_not_a_handler = "effect-with-clause:not-a-handler" (ty: &dyn std::fmt::Display) => format!(
        "a `with` clause supplies handlers: write a handler construction \
         (`SomeHandler(...)`) or an `eff[…]` of the effect a shared handler already \
         serves, not a `{ty}`"
    );
    /// A handler of several effects constructed in a `with` clause.
    effect_with_clause_several_faces = "effect-with-clause:several-faces" (handler: &dyn std::fmt::Display, faces: &dyn std::fmt::Display) => format!(
        "handler `{handler}` implements several effects ({faces}), so it cannot be \
         constructed in a `with` clause: the clause builds one private instance per item \
         — bind it with its own `use` (or spawn it) and supply an `eff[…]` per face"
    );
    /// A handler with dependencies constructed in a `with` clause.
    effect_with_clause_has_dependencies = "effect-with-clause:has-dependencies" (handler: &dyn std::fmt::Display, dep: &dyn std::fmt::Display) => format!(
        "handler `{handler}` depends on effect `{dep}`, so it cannot be constructed in a \
         `with` clause: a clause item is a private instance with no scope to resolve its \
         own dependencies — register it with `use` before this one instead"
    );
    /// A `with` item the handler does not depend on.
    effect_with_clause_not_a_dep = "effect-with-clause:not-a-dep" (handler: &dyn std::fmt::Display, eff: &dyn std::fmt::Display) => format!(
        "handler `{handler}` does not depend on effect `{eff}`, so supplying it with \
         `with` has no effect"
    );

    // [expr-cond-bool]
    /// A condition that is not a `Bool`.
    expr_cond_bool_not_bool = "expr-cond-bool:not-bool" (ty: &dyn std::fmt::Display) => format!(
        "a condition must be a `Bool` (found `{ty}`): Salvo has no truthiness — compare \
         explicitly (`n != 0`, `list.size() > 0`) or test the type with `is`"
    );

    // [expr-dead-code]
    /// Code after a statement that never returns (a warning).
    expr_dead_code_unreachable = "expr-dead-code:unreachable" () =>
        "this code is unreachable: an earlier statement never returns";

    // [fn-recursion-same]
    /// A call that reaches the enclosing fn with its own values (a warning):
    /// directly, or `through` a call whose implicit it fills; `arm` adds,
    /// in a stamp, why the copy came back to the stamp.
    fn_recursion_same_same_values = "fn-recursion-same:same-values" (name: &str, through: Option<&str>, arm: &str) => match through {
        None => format!(
            "this call reaches `{name}` itself with the same values, so if it is reached it never ends{arm}"
        ),
        Some(via) => format!(
            "this call to `{via}` reaches `{name}` itself with the same values, as the function its implicit \
             is filled with, so if it is reached it never ends{arm}"
        ),
    };

    // [fn-recursion-cycle]
    /// A cycle of calls that hand each other their own values (a warning).
    fn_recursion_cycle_same_values = "fn-recursion-cycle:same-values" (path: &str) => format!(
        "these functions call each other with the same values, so if this call is reached it never \
         ends: {path}"
    );

    // [fn-recursion-always]
    /// A fn every path of which calls the fn itself (a warning).
    fn_recursion_always_every_path = "fn-recursion-always:every-path" (name: &str, calls: &str) => format!(
        "every path through `{name}` calls `{name}` again before it can return, so a call to it never \
         ends ({calls})"
    );

    // [expr-escape]
    /// `break` outside a loop.
    expr_escape_break_outside_loop = "expr-escape:break-outside-loop" () =>
        "`break` outside of a loop";
    /// `continue` outside a loop.
    expr_escape_continue_outside_loop = "expr-escape:continue-outside-loop" () =>
        "`continue` outside of a loop";

    // [expr-pipe]
    /// A `|>` whose right side does not use `_`.
    expr_pipe_unused_placeholder = "expr-pipe:unused-placeholder" () =>
        "the right side of `|>` must use the piped value `_` (`x |> f(_)`); it reads \
         nothing here, so write a plain statement instead";

    // [expr-placeholder]
    /// `_` read outside a pick or a pipe.
    expr_placeholder_outside_pick = "expr-placeholder:outside-pick" () =>
        "`_` is the arm a pick elides, so it reads only in the right-hand side of a \
         pick (`r ?: f(_)`) or a pipe (`x |> f(_)`)";

    // [expr-safe-pipe]
    /// `?>` on a value with one arm.
    expr_safe_pipe_single_arm = "expr-safe-pipe:single-arm" (lhs_ty: &dyn std::fmt::Display) => format!(
        "`?>` pipes every arm of a union but the last, but this value is `{lhs_ty}` — it \
         has only one arm, so write a plain `|>`"
    );
    /// [when-lowered] A `?>` that reached the checker unlowered.
    expr_safe_pipe_not_lowered = "expr-safe-pipe:not-lowered" () =>
        "internal: this `?>` was not lowered to the `when` it is before checking";
    /// A `?>` whose right side does not use `_`.
    expr_safe_pipe_unused_placeholder = "expr-safe-pipe:unused-placeholder" () =>
        "the right side of `?>` must use the piped value `_` (`x ?> f(_)`); it reads \
         nothing here, so write a plain statement instead";

    // [expr-tuple-index]
    /// An assignment to a tuple element.
    expr_tuple_index_assign = "expr-tuple-index:assign" (index: &dyn std::fmt::Display) => format!(
        "cannot assign to tuple element `{index}`: `Mut` cannot apply to a tuple, so \
         tuple elements are read-only — rebuild the tuple instead"
    );
    /// A tuple element index past the end.
    expr_tuple_index_out_of_range = "expr-tuple-index:out-of-range" (base_ty: &dyn std::fmt::Display, len: &dyn std::fmt::Display, index: &dyn std::fmt::Display) => format!(
        "tuple `{base_ty}` has {len} element(s), so it has no element `{index}`"
    );
    /// A tuple element read on something that is not a tuple.
    expr_tuple_index_not_a_tuple = "expr-tuple-index:not-a-tuple" (index: &dyn std::fmt::Display, base_ty: &dyn std::fmt::Display) => format!(
        "`.{index}` reads a tuple element, but `{base_ty}` is not a tuple"
    );

    // [fate-derived-readonly]
    /// A view moved or mutated where it can only be read.
    fate_derived_readonly_view_moved = "fate-derived-readonly:view-moved" (action: &dyn std::fmt::Display, root: &dyn std::fmt::Display) => format!(
        "cannot {action} this value: it is a view of `{root}` (it borrows from it), so it \
         can only be read here; use `copy` to make an independent value, or declare the \
         borrow on this function's return (`… in {root}`)"
    );

    // [fate-elem-distinct]
    /// Two mutable handles into one container in one call.
    proj_disjoint_scalar = "proj-disjoint:scalar" (ty: &dyn std::fmt::Display) => format!(
        "`Disjoint` cannot be tested on `{ty}`: a scalar has no storage of its own, so two \
         values of it cannot overlap or be told apart"
    );
    proj_disjoint_no_test = "proj-disjoint:no-test" (ty: &dyn std::fmt::Display) => format!(
        "no `disjoint` tests `Disjoint` on `{ty}`: std's tests answer for two writable \
         projections of elements and for two array slices; a type whose values can \
         overlap otherwise declares its own `fn disjoint(a: {ty}, b: {ty}) -> Bool`"
    );
    fate_elem_distinct_two_handles = "fate-elem-distinct:two-handles" (root: &dyn std::fmt::Display) => format!(
        "a writable projection of `{root}` cannot be passed here: an earlier argument \
         of this call is already a writable projection into `{root}`, and the two may be the \
         same element; bind both and prove them apart first (`b is Disjoint(a)`), or \
         mutate through one handle at a time"
    );

    // [fate-lambda]
    /// A lambda that captures and mutates a kept parameter.
    fate_lambda_captures_kept = "fate-lambda:captures-kept" (name: &dyn std::fmt::Display) => format!(
        "this lambda captures and mutates `{name}`, which is a kept parameter (the caller \
         keeps it): capture `copy({name})` instead, or declare the move with `=> !{name}`"
    );

    // [fate-move-mode]
    /// Mutable data moved out of a kept parameter.
    fate_move_mode_kept_mutable = "fate-move-mode:kept-mutable" (root: &dyn std::fmt::Display) => format!(
        "cannot move mutable data out of `{root}`: it is a kept parameter (the caller \
         keeps it), so its projections can only be read; use `copy` to pass an \
         independent value"
    );

    // [fn-attached]
    /// A function passed by name with an `@Type` that declares none.
    fn_attached_no_fn_on_type = "fn-attached:no-fn-on-type" (name: &dyn std::fmt::Display, wanted: &dyn std::fmt::Display) => format!(
        "no `fn {name}@{wanted}` is declared: `@{wanted}` names the canonical `{name}` \
         for that type, which is declared in the type's own file"
    );
    /// An `@Type` call whose type declares no fitting fn.
    fn_attached_no_fit_on_type = "fn-attached:no-fit-on-type" (name: &dyn std::fmt::Display, wanted: &dyn std::fmt::Display, args: &dyn std::fmt::Display) => format!(
        "no `fn {name}@{wanted}` fits `{name}({args})`: `@{wanted}` names the canonical \
         `{name}` for that type, declared in the type's own file"
    );
    /// A function identity `name@Type` whose type declares no such fn.
    fn_attached_no_identity_on_type = "fn-attached:no-identity-on-type" (name: &dyn std::fmt::Display, at_name: &dyn std::fmt::Display) => format!(
        "no `{name}@{at_name}` in scope: declare `fn {name}@{at_name}(…)` in the file \
         that declares `{at_name}`"
    );

    // [fn-contract]
    /// A lambda consuming a parameter its contract keeps.
    fn_contract_consume_kept = "fn-contract:consume-kept" (name: &dyn std::fmt::Display) => format!(
        "cannot consume `{name}`: this lambda's contract keeps it (the caller retains the \
         value); use `copy({name})`"
    );
    /// A fn type's contract naming no parameter of it.
    fn_contract_not_a_param = "fn-contract:not-a-param" (name: &dyn std::fmt::Display) => format!(
        "`{name}` names no parameter of this function type (name the parameter in the \
         type: `({name}: ...) -> ...`)"
    );

    // [fn-lambda]
    /// A lambda parameter with no written type where no fn type is expected.
    fn_lambda_untyped_param = "fn-lambda:untyped-param" (name: &dyn std::fmt::Display) => format!(
        "lambda parameter `{name}` has no type: no function type is expected where the \
         lambda is written, so nothing says what it is. Write its type: `({name}: T) -> …`"
    );

    // [fn-lambda-sig]
    /// A lambda clause entry other than `p` or `!p`.
    fn_lambda_sig_entry_kind = "fn-lambda-sig:entry-kind" () =>
        "a lambda's deduction clause says which parameters it consumes (`!p`) and which it \
         keeps (`p`, the default); a qualifier, field or projection entry is written on a \
         declared function";
    /// A lambda clause entry naming no parameter.
    fn_lambda_sig_unknown_param = "fn-lambda-sig:unknown-param" (name: &dyn std::fmt::Display) => format!(
        "`{name}` names no parameter of this lambda"
    );
    /// A lambda consuming what the expected fn type keeps.
    fn_lambda_sig_consumes_kept = "fn-lambda-sig:consumes-kept" (name: &dyn std::fmt::Display) => format!(
        "this lambda consumes `{name}`, but the function type it is passed as keeps that \
         argument (its caller still owns it): drop `!{name}`, and consume a `copy({name})` \
         if the body needs one"
    );
    /// A lambda declaring an effect the expected fn type does not.
    fn_lambda_sig_effect_not_expected = "fn-lambda-sig:effect-not-expected" (effect: &dyn std::fmt::Display, ty: &dyn std::fmt::Display) => format!(
        "this lambda declares `{effect}`, which the function type it is passed as \
         (`{ty}`) does not: whoever calls the value could not supply it"
    );

    // [fn-uniform]
    /// A uniform call naming no function in scope, and no member of the receiver.
    fn_uniform_unknown_fn = "fn-uniform:unknown-fn" (name: &dyn std::fmt::Display) => format!(
        "no function named `{name}` is in scope, and the receiver has no member `{name}`: \
         `x.{name}(…)` calls the receiver's member, or else a function with the receiver as \
         its first argument; a target-language method is reached by declaring it in an \
         effect a `platform handler` implements"
    );

    // [fn-member-call]
    /// A member call on a member that is not a function.
    fn_member_call_not_callable = "fn-member-call:not-callable" (member: &dyn std::fmt::Display, owner: &dyn std::fmt::Display, ty: &dyn std::fmt::Display) => format!(
        "`{member}` is a field of `{owner}` of type `{ty}`, not a function, so it cannot be \
         called: a member takes `.{member}(…)` before any function of its name, so to call \
         the function `{member}` with the receiver first, write `{member}(…)` with the \
         receiver as its first argument"
    );
    /// A member call that hides a function a uniform call would reach.
    fn_member_call_shadows = "fn-member-call:shadows" (member: &dyn std::fmt::Display, owner: &dyn std::fmt::Display) => format!(
        "`.{member}(…)` calls the member `{member}` of `{owner}`, not the function `{member}` \
         in scope that takes it first: write `(x.{member})(…)` to say you mean the member, or \
         `{member}(x, …)` for the function"
    );

    // [fn-effects]
    /// `use` in a fn type.
    fn_effects_use = "fn-effects:use" () =>
        "a fn type or a lambda cannot declare `use`: registering a handler is local to a \
         body, so a lambda may `use` exactly when the function containing it may";
    /// An effect written as a qualifier of a fn type.
    fn_effects_in_qualifier_position = "fn-effects:in-qualifier-position" (effect: &dyn std::fmt::Display) => format!(
        "a function type declares its effects in its own list (`(…) [{effect}] -> …`), \
         not in qualifier position"
    );
    /// An effect written as a qualifier of a type.
    fn_effects_effect_as_qualifier = "fn-effects:effect-as-qualifier" (effect: &dyn std::fmt::Display) => format!(
        "`{effect}` is an effect, not a qualifier: an iterator performs its effects in \
         its `next`, so declare them there (`yield fn next(…) [{effect}] -> …`) rather \
         than on the type"
    );

    // [fn-must-return]
    /// A path through a fn that returns no value.
    fn_must_return_missing_return = "fn-must-return:missing-return" (fn_name: &dyn std::fmt::Display, ret: &dyn std::fmt::Display) => format!(
        "missing return: not all paths in `{fn_name}` return a value (declared return \
         type is `{ret}`)"
    );

    // [fn-overload-ambiguous]
    /// An implicit several candidates fit equally.
    fn_overload_ambiguous_implicit = "fn-overload-ambiguous:implicit" (implicit: &dyn std::fmt::Display, callee: &dyn std::fmt::Display, want: &dyn std::fmt::Display, text: &dyn std::fmt::Display) => format!(
        "`{implicit}` is ambiguous for `{callee}` at `?{implicit}: {want}`: {text}"
    );
    /// A call several overloads fit with none more specific.
    fn_overload_ambiguous_call = "fn-overload-ambiguous:call" (name: &dyn std::fmt::Display, args: &dyn std::fmt::Display, candidates: &dyn std::fmt::Display, remedy: &dyn std::fmt::Display) => format!(
        "ambiguous call to `{name}({args})`: {candidates} all fit and none is more \
         specific — a broader union, a smaller qualifier set and a type variable are \
         each less specific, but these differ in ways the rule does not rank. {remedy}"
    );

    // [fn-overload-at]
    /// An `@` selector that is a suffix of several modules.
    fn_overload_at_ambiguous_suffix = "fn-overload-at:ambiguous-suffix" (wanted: &dyn std::fmt::Display, modules: &dyn std::fmt::Display) => format!(
        "`@{wanted}` is ambiguous: it is a suffix of {modules} — write more of the path"
    );
    /// A function passed by name with an `@module` that declares none.
    fn_overload_at_no_fn_in_module = "fn-overload-at:no-fn-in-module" (name: &dyn std::fmt::Display, wanted: &dyn std::fmt::Display) => format!(
        "no function named `{name}` is declared in module `{wanted}`"
    );
    /// An `@module` call whose module declares no fitting overload.
    fn_overload_at_no_overload_in_module = "fn-overload-at:no-overload-in-module" (name: &dyn std::fmt::Display, args: &dyn std::fmt::Display, wanted: &dyn std::fmt::Display, modules: &dyn std::fmt::Display) => format!(
        "no overload of `{name}({args})` is declared in module `{wanted}`; the modules \
         that declare a fitting one are: {modules}"
    );
    /// An `@` selector the call does not need (a warning).
    fn_overload_at_not_needed = "fn-overload-at:not-needed" (written: &dyn std::fmt::Display, name: &dyn std::fmt::Display, args: &dyn std::fmt::Display) => format!(
        "the module `{written}` written before `{name}` is not needed: `{name}({args})` \
         resolves to the same function without it, and no refinement of it disagrees here"
    );
    /// A function identity `name@module` whose module declares no such fn.
    fn_overload_at_no_identity_in_module = "fn-overload-at:no-identity-in-module" (name: &dyn std::fmt::Display, at_name: &dyn std::fmt::Display) => format!(
        "no `{name}@{at_name}` in scope: module `{at_name}` declares no `{name}`"
    );
    /// A receiver on a scope-selected fn value.
    fn_overload_at_value_receiver = "fn-overload-at:value-receiver" (name: &dyn std::fmt::Display, module: &dyn std::fmt::Display) => format!(
        "`{name}` here is a *value*, so it takes no receiver: write `{name}@{module}` to \
         name the function, or call it"
    );

    // [fn-overload-rank]
    /// A lambda argument the overloads cannot type.
    fn_overload_rank_lambda_untyped = "fn-overload-rank:lambda-untyped" (name: &dyn std::fmt::Display, why: &dyn std::fmt::Display) => format!(
        "cannot type this lambda: the overloads of `{name}` {why}; write the lambda's \
         parameter types"
    );

    // [fn-overload-return]
    /// Return-type overloads whose return types overlap.
    fn_overload_return_overlap = "fn-overload-return:overlap" (fn_name: &dyn std::fmt::Display, a: &dyn std::fmt::Display, b: &dyn std::fmt::Display, expected: &dyn std::fmt::Display) => format!(
        "`{fn_name}` is overloaded on its return type alone, and `{a}` and `{b}` overlap: \
         where `{expected}` is expected both would fit, so nothing could choose. Give \
         the overloads return types neither of which is a subtype of the other, or \
         different parameters"
    );
    /// Return-type overloads the call site does not choose between.
    fn_overload_return_ambiguous = "fn-overload-return:ambiguous" (name: &dyn std::fmt::Display, args: &dyn std::fmt::Display, rets: &dyn std::fmt::Display, why: &dyn std::fmt::Display, first: &dyn std::fmt::Display) => format!(
        "`{name}({args})` has overloads that differ only in their return type ({rets}), \
         and {why}: annotate where the result goes (`let x: {first} = {name}(…)`), or \
         pass it where one type is expected"
    );

    // [fn-param-const]
    /// An assignment to a parameter.
    fn_param_const_assigned = "fn-param-const:assigned" (how: &dyn std::fmt::Display, name: &dyn std::fmt::Display) => format!(
        "cannot {how} parameter `{name}`: a parameter is a constant binding. Bind a local \
         instead (`let next = {name} + 1`), or — to change what the caller holds — \
         assign a field of it (`{name}.field = …`)"
    );

    // [fn-param-default]
    /// A handler argument given by name that has no default.
    fn_param_default_named_without_default = "fn-param-default:named-without-default" (name: &dyn std::fmt::Display) => format!(
        "`{name}` has no default, so it cannot be given by name here: only a defaulted \
         parameter may be named"
    );
    /// A named argument to a handler with a variadic parameter.
    fn_param_default_variadic_named = "fn-param-default:variadic-named" (handler: &dyn std::fmt::Display) => format!(
        "handler `{handler}` has a variadic constructor parameter, so its arguments are \
         given positionally"
    );
    /// A handler argument given both by position and by name.
    fn_param_default_named_and_positional = "fn-param-default:named-and-positional" (name: &dyn std::fmt::Display) => format!(
        "`{name}` is already given positionally"
    );
    /// A handler argument given by name twice.
    fn_param_default_named_twice = "fn-param-default:named-twice" (name: &dyn std::fmt::Display) => format!(
        "`{name}` is given by name twice"
    );
    /// A handler constructed with the wrong number of arguments.
    fn_param_default_handler_arg_count = "fn-param-default:handler-arg-count" (handler: &dyn std::fmt::Display, expected: &dyn std::fmt::Display, found: &dyn std::fmt::Display, dep_note: &dyn std::fmt::Display) => format!(
        "handler `{handler}` expects {expected} constructor argument(s), found \
         {found}{dep_note}"
    );
    /// A handler constructed with too many arguments.
    fn_param_default_handler_too_many = "fn-param-default:handler-too-many" (handler: &dyn std::fmt::Display, max: &dyn std::fmt::Display, found: &dyn std::fmt::Display, dep_note: &dyn std::fmt::Display) => format!(
        "handler `{handler}` takes at most {max} constructor argument(s), found \
         {found}{dep_note}"
    );
    /// A handler constructed without a parameter that has no default.
    fn_param_default_handler_missing = "fn-param-default:handler-missing" (handler: &dyn std::fmt::Display, missing: &dyn std::fmt::Display, verb: &dyn std::fmt::Display, dep_note: &dyn std::fmt::Display) => format!(
        "handler `{handler}` is constructed without {missing}, which ha{verb} no \
         default{dep_note}"
    );

    // [fn-rename]
    /// A rename whose new name is a function in scope.
    fn_rename_name_is_fn = "fn-rename:name-is-fn" (new_name: &dyn std::fmt::Display, target: &dyn std::fmt::Display) => format!(
        "`{new_name}` is already a function in scope, so it cannot name a renamed \
         overload too: pick a name of its own (a rename is not an alias — the overload \
         stops answering to `{target}`)"
    );
    /// A rename whose new name is an effect member in scope.
    fn_rename_name_is_member = "fn-rename:name-is-member" (new_name: &dyn std::fmt::Display) => format!(
        "`{new_name}` is already an effect member in scope"
    );
    /// Two renames with one new name.
    fn_rename_name_taken = "fn-rename:name-taken" (new_name: &dyn std::fmt::Display, start: &dyn std::fmt::Display, end: &dyn std::fmt::Display) => format!(
        "`{new_name}` already names a renamed overload in this scope (declared at \
         {start}..{end})"
    );
    /// A rename of a function that is not visible.
    fn_rename_no_target = "fn-rename:no-target" (target: &dyn std::fmt::Display) => format!(
        "no function `{target}` is visible here, so there is nothing to rename"
    );
    /// A rename whose parameters match no overload.
    fn_rename_no_overload = "fn-rename:no-overload" (target: &dyn std::fmt::Display, shapes: &dyn std::fmt::Display) => format!(
        "this names no `{target}` in scope: a rename repeats one overload's parameters \
         exactly — same names, same types (type parameters match by position). In scope: \
         {shapes}"
    );
    /// An `@module` on a renamed overload.
    fn_rename_at_on_renamed = "fn-rename:at-on-renamed" (name: &dyn std::fmt::Display) => format!(
        "`{name}` is a renamed overload, so it already names one declaration: drop the \
         `@module`"
    );

    // [fn-return-none]
    /// A bare `return` in a fn that returns a value.
    fn_return_none_bare_return = "fn-return-none:bare-return" (expected: &dyn std::fmt::Display) => format!(
        "bare `return` in a function returning `{expected}`"
    );

    // [fn-syntax]
    /// A returned value that does not fit the return type.
    fn_syntax_return_mismatch = "fn-syntax:return-mismatch" (expected: &dyn std::fmt::Display, vty: &dyn std::fmt::Display) => format!(
        "expected return type `{expected}`, found `{vty}`"
    );

    // [fn-type-named]
    /// A type-named function without a return type.
    fn_type_named_no_return = "fn-type-named:no-return" () =>
        "a type-named function must declare a return type";
    /// A type-named function whose return type lacks its qualifier.
    fn_type_named_missing_qualifier = "fn-type-named:missing-qualifier" (fn_name: &dyn std::fmt::Display, named: &dyn std::fmt::Display, q: &dyn std::fmt::Display) => format!(
        "`{fn_name}` is named after `{named}`, so its return type must carry the `{q}` \
         qualifier"
    );
    /// A type-named function whose return type lacks its provenance qualifier.
    fn_type_named_missing_provenance = "fn-type-named:missing-provenance" (fn_name: &dyn std::fmt::Display, bn: &dyn std::fmt::Display) => format!(
        "`{fn_name}` is named after the provenance qualifier `{bn}`, so its return type \
         must carry it (`-> +{bn} T`)"
    );
    /// A type-named function whose return type has another base.
    fn_type_named_wrong_base = "fn-type-named:wrong-base" (fn_name: &dyn std::fmt::Display, named: &dyn std::fmt::Display, bn: &dyn std::fmt::Display, ret: &dyn std::fmt::Display) => format!(
        "`{fn_name}` is named after `{named}`, so its return type's base must be `{bn}`, \
         not `{ret}`"
    );
    /// A type-named function whose name has no base type.
    fn_type_named_no_base = "fn-type-named:no-base" () =>
        "a type-named function's name must have a base type";

    // [fn-value-select]
    /// An overloaded function passed by name with nothing to select by.
    fn_value_select_overloaded = "fn-value-select:overloaded" (name: &dyn std::fmt::Display, candidates: &dyn std::fmt::Display) => format!(
        "`{name}` is overloaded, so passing it by name is ambiguous: {candidates} all fit \
         here. Annotate the position with the fn type you mean, or give one overload its \
         own name with `rename fn <new> = {name}(...)`"
    );
    /// A mint naming its target with an effect or `self` selector.
    actor_replyto_selector = "actor-replyto:selector" () =>
        "a mint names a function, so its target takes only a module selector: \
         `replyto k@module(…)`";
    /// A send whose arguments a message cannot carry as written yet.
    actor_send_fn_message_shape = "actor-send-fn:message-shape" (name: &dyn std::fmt::Display, what: &dyn std::fmt::Display) => format!(
        "`{name}` is sent as a message, which carries its arguments as written, and a \
         send with {what} is not supported yet; pass every parameter positionally"
    );
    /// A self-send, servant send or member mint naming an overloaded member.
    actor_send_fn_overloaded_own = "actor-send-fn:overloaded-own" (name: &dyn std::fmt::Display, handler: &dyn std::fmt::Display) => format!(
        "`{name}` names several members of `{handler}`: a send to this actor or a mint \
         names its member, which cannot say which overload yet; send through an addr \
         (`addr.{name}(…)`) or give the overloads names of their own. Members of different \
         effects are named by their effect: `Effect.{name}@self(…)`, `replyto Effect.{name}(…)`"
    );
    /// An effect's member named as a value where no function type is expected.
    fn_value_select_member_not_expected = "fn-value-select:member-not-expected" (name: &dyn std::fmt::Display, effect: &dyn std::fmt::Display) => format!(
        "`{name}` is a member of `{effect}`, which is a value only where a function type \
         is expected: call it (`{name}(…)`), or pass it where a function is wanted"
    );
    /// A function passed by name that several overloads fit equally.
    fn_value_select_ambiguous = "fn-value-select:ambiguous" (name: &dyn std::fmt::Display, want: &dyn std::fmt::Display, text: &dyn std::fmt::Display) => format!(
        "`{name}` passed by name is ambiguous at `{want}`: {text}"
    );
    /// A function passed by name that no overload fits.
    fn_value_select_no_fit = "fn-value-select:no-fit" (name: &dyn std::fmt::Display, want: &dyn std::fmt::Display, candidates: &dyn std::fmt::Display) => format!(
        "no overload of `{name}` fits `{want}` here: {candidates}"
    );

    // [group-not-a-value]
    /// A `fns` group in a type position.
    group_not_a_value_data_position = "group-not-a-value:data-position" (name: &dyn std::fmt::Display) => format!(
        "`{name}` is a `fns` group, not a type: no value may have a group as its type — a \
         named type satisfies it with `: {name}<...>` on its declaration, or a signature \
         spreads its members with `?{name}<...>`"
    );

    // [group-obligation]
    /// One obligation written twice.
    group_obligation_duplicate = "group-obligation:duplicate" (obligation: &dyn std::fmt::Display) => format!(
        "obligation `{obligation}` is declared more than once"
    );
    /// An obligation naming no `fns` group.
    group_obligation_unknown_group = "group-obligation:unknown-group" (name: &dyn std::fmt::Display, hint: &dyn std::fmt::Display) => format!(
        "unknown `fns` group `{name}`{hint}"
    );
    /// An obligation with the wrong number of type arguments.
    group_obligation_type_arg_count = "group-obligation:type-arg-count" (group: &dyn std::fmt::Display, expected: &dyn std::fmt::Display, found: &dyn std::fmt::Display) => format!(
        "`{group}` takes {expected} type argument(s), found {found}"
    );
    /// An obligation with no visible fn for a member.
    group_obligation_no_member = "group-obligation:no-member" (name: &dyn std::fmt::Display, obligation: &dyn std::fmt::Display, member: &dyn std::fmt::Display, params: &dyn std::fmt::Display, ret: &dyn std::fmt::Display) => format!(
        "`{name}` declares `: {obligation}` but no visible `{member}` matches `fn \
         {member}({params}) -> {ret}`"
    );
    /// [effect-var] An obligation's member performing effects the obligation
    /// does not let it.
    group_obligation_member_effects = "group-obligation:member-effects" (name: &dyn std::fmt::Display, member: &dyn std::fmt::Display, extra: &dyn std::fmt::Display, group: &dyn std::fmt::Display) => format!(
        "`{name}`'s `{member}` performs `[{extra}]`, which its `: {group}` does not declare: \
         write them as the group's effect argument (`{group}<…, [{extra}]>`)"
    );

    // [handler-init]
    /// A member named `init` beside an `init` block.
    handler_init_member_named_init = "handler-init:member-named-init" (handler: &dyn std::fmt::Display) => format!(
        "handler `{handler}` has an `init` block, so it cannot also declare a member \
         named `init`: the block is that member"
    );

    // [handler-not-value]
    /// `use`/`spawn` of something that is not a handler name or construction.
    handler_not_value_construction = "handler-not-value:construction" (form: &dyn std::fmt::Display) => format!(
        "`{form}` expects a handler name or constructor call"
    );
    /// A handler called like a function.
    handler_not_value_called = "handler-not-value:called" (name: &dyn std::fmt::Display) => format!(
        "`{name}` is a handler, not a value: register it with `use {name}(...)` and call \
         the effect's members"
    );

    // [handler-state-name]
    /// A handler whose default state name is a type's.
    handler_state_name_default_clash = "handler-state-name:default-clash" (handler: &dyn std::fmt::Display) => format!(
        "handler `{handler}`'s state is named `{handler}` by default, which is also a \
         type's name here: name it explicitly, `state {handler}State {{ … }}`"
    );
    /// A handler state named like a declaration in scope.
    handler_state_name_declared_clash = "handler-state-name:declared-clash" (handler: &dyn std::fmt::Display, state: &dyn std::fmt::Display) => format!(
        "handler `{handler}`'s state `{state}` has the name of a declaration already in \
         scope: rename the state"
    );

    // [implicit-fit]
    /// A call whose only fitting overload needs an implicit nothing fills.
    implicit_fit_no_fill = "implicit-fit:no-fill" (name: &dyn std::fmt::Display, args: &dyn std::fmt::Display, module: &dyn std::fmt::Display, missing: &dyn std::fmt::Display, hint: &dyn std::fmt::Display) => format!(
        "no matching overload for `{name}({args})`: the one from `{module}` that fits by \
         type needs `{missing}`, which nothing in scope fills{hint}"
    );

    // [implicit-fn-only]
    /// An implicit parameter on something other than a fn.
    implicit_fn_only_implicit_param = "implicit-fn-only:implicit-param" (what: &dyn std::fmt::Display) => format!(
        "{what} cannot take implicit parameters: only a fn declaration has a call site \
         that resolves them"
    );
    /// A `fns` group spread on something other than a fn.
    implicit_fn_only_group_spread = "implicit-fn-only:group-spread" (what: &dyn std::fmt::Display) => format!(
        "{what} cannot spread a `fns` group: only a fn declaration has a call site that \
         resolves one"
    );

    // [implicit-group]
    /// A `fns` group member with a body.
    implicit_group_member_body = "implicit-group:member-body" (group: &dyn std::fmt::Display, member: &dyn std::fmt::Display) => format!(
        "`{group}.{member}` is a signature, not an implementation: a `fns` group declares \
         what a caller must supply, and the default comes from a matching top- level fn"
    );
    /// A `?Group` spread naming no group.
    implicit_group_unknown_group = "implicit-group:unknown-group" (group: &dyn std::fmt::Display) => format!(
        "no `fns` group named `{group}` is in scope: `?{group}` spreads a group's members \
         as implicit parameters"
    );
    /// A group spread with the wrong number of type arguments.
    implicit_group_type_arg_count = "implicit-group:type-arg-count" (group: &dyn std::fmt::Display, expected: &dyn std::fmt::Display, found: &dyn std::fmt::Display) => format!(
        "`{group}` takes {expected} type argument(s), found {found}"
    );
    /// A function slot declared twice at different types.
    implicit_group_slot_twice = "implicit-group:slot-twice" (owner: &dyn std::fmt::Display, slot: &dyn std::fmt::Display, first: &dyn std::fmt::Display, second: &dyn std::fmt::Display) => format!(
        "`{owner}` declares the function slot `?{slot}` twice, at two different types \
         (`{first}` and `{second}`): with no binder nothing tells two slots of one name \
         apart"
    );

    // [implicit-override]
    /// A named argument naming no implicit parameter of a callee.
    implicit_override_no_implicit = "implicit-override:no-implicit" (callee: &dyn std::fmt::Display, name: &dyn std::fmt::Display) => format!(
        "`{callee}` has no implicit parameter named `{name}`"
    );
    /// An override that does not fit its implicit.
    implicit_override_does_not_fit = "implicit-override:does-not-fit" (implicit: &dyn std::fmt::Display, detail: &dyn std::fmt::Display) => format!(
        "`{implicit}` does not fit here: {detail}"
    );

    // [implicit-param]
    /// A handler's implicit parameter that is not of a function type.
    implicit_param_handler_not_fn_type = "implicit-param:handler-not-fn-type" () =>
        "an implicit parameter must have a function type: what fills it is resolved as a \
         function of that name";
    /// An implicit parameter that is not of a function type.
    implicit_param_not_fn_type = "implicit-param:not-fn-type" (param: &dyn std::fmt::Display, ty: &dyn std::fmt::Display) => format!(
        "an implicit parameter must have a function type, but `{param}` is `{ty}`: what \
         fills it is resolved as a function of that name"
    );

    // [implicit-recursive]
    /// An implicit of a nested fill that cannot be filled.
    implicit_recursive_nested_unfilled = "implicit-recursive:nested-unfilled" (implicit: &dyn std::fmt::Display, want: &dyn std::fmt::Display) => format!(
        "`?{implicit}: {want}` cannot be filled"
    );
    /// An implicit whose candidate's own implicits cannot be filled.
    implicit_recursive_incomplete = "implicit-recursive:incomplete" (implicit: &dyn std::fmt::Display, want: &dyn std::fmt::Display, callee: &dyn std::fmt::Display, text: &dyn std::fmt::Display) => format!(
        "`?{implicit}: {want}` for `{callee}` cannot be completed: {text}"
    );
    /// A function value whose own implicits cannot be filled.
    implicit_recursive_value_incomplete = "implicit-recursive:value-incomplete" (name: &dyn std::fmt::Display, w: &dyn std::fmt::Display, reason: &dyn std::fmt::Display) => format!(
        "`{name}` fits `{w}` here, but cannot be completed: {reason}"
    );

    // [implicit-resolve]
    /// No function of an implicit's name.
    implicit_resolve_none = "implicit-resolve:none" (implicit: &dyn std::fmt::Display, callee: &dyn std::fmt::Display, want: &dyn std::fmt::Display, remedy: &dyn std::fmt::Display) => format!(
        "no `{implicit}` for this call: `{callee}` needs `?{implicit}: {want}` — {remedy}"
    );
    /// Functions of an implicit's name, none of which fits.
    implicit_resolve_no_fit = "implicit-resolve:no-fit" (implicit: &dyn std::fmt::Display, want: &dyn std::fmt::Display, callee: &dyn std::fmt::Display, reason: &dyn std::fmt::Display) => format!(
        "no `{implicit}` fits `?{implicit}: {want}` for `{callee}`: {reason}"
    );

    // [type-slot-resolve]
    /// A written type's unwritten slot, with no function of its name.
    type_slot_resolve_none = "type-slot-resolve:none" (slot: &dyn std::fmt::Display, ty: &dyn std::fmt::Display, want: &dyn std::fmt::Display) => format!(
        "no `{slot}` for `{ty}`: it needs `?{slot}: {want}` — declare a matching `fn {slot}`, \
         or name one in the type"
    );
    /// A written type's unwritten slot, with functions of its name none of which fits.
    type_slot_resolve_no_fit = "type-slot-resolve:no-fit" (slot: &dyn std::fmt::Display, want: &dyn std::fmt::Display, ty: &dyn std::fmt::Display, reason: &dyn std::fmt::Display) => format!(
        "no `{slot}` fits `?{slot}: {want}` for `{ty}`: {reason}"
    );

    // [implicit-same-name]
    /// An override by name of an implicit two positions share.
    implicit_same_name_override = "implicit-same-name:override" (callee: &dyn std::fmt::Display, name: &dyn std::fmt::Display) => format!(
        "`{callee}` has more than one implicit named `{name}`, at different types, so \
         `{name} = …` does not say which it fills; the typed override (`{name}: (…) -> … \
         = f`) is not built yet"
    );
    /// A call that could go through several implicits of one name.
    implicit_same_name_ambiguous = "implicit-same-name:ambiguous" (name: &dyn std::fmt::Display, candidates: &dyn std::fmt::Display) => format!(
        "`{name}` here could go through more than one implicit of that name \
         ({candidates}): the arguments fit each and none is more specific"
    );
    /// An operator several implicits of its name could go through.
    implicit_same_name_operator = "implicit-same-name:operator" (sym: &dyn std::fmt::Display, lt: &dyn std::fmt::Display, member: &dyn std::fmt::Display, rt: &dyn std::fmt::Display, tied: &dyn std::fmt::Display, candidates: &dyn std::fmt::Display) => format!(
        "`{sym}` on `{lt}` is `{member}({lt}, {rt})`, and this function has {tied} of \
         them in scope ({candidates}), and none is more specific: the operator cannot \
         choose, so call the one you mean"
    );

    // [implicit-with]
    /// A `with` entry naming no implicit parameter.
    implicit_with_not_implicit = "implicit-with:not-implicit" (missing: &dyn std::fmt::Display) => format!(
        "`{missing}` is not an implicit parameter of this signature, so it cannot be \
         filled together with anything: a `with` entry relates the `?name` positions a \
         call fills"
    );
    /// Implicits filled together that come from different places.
    implicit_with_different_places = "implicit-with:different-places" (names: &dyn std::fmt::Display, callee: &dyn std::fmt::Display, places: &dyn std::fmt::Display, remedy: &dyn std::fmt::Display) => format!(
        "{names} of `{callee}` are filled together, but they come from different places \
         here: {places}. {remedy}"
    );

    // [interp-no-none]
    /// `None` interpolated into a string.
    interp_no_none_none_value = "interp-no-none:none-value" () =>
        "cannot interpolate `None` into a string: it has no text form";
    /// A value that may be `None` interpolated into a string.
    interp_no_none_optional_value = "interp-no-none:optional-value" (ty: &dyn std::fmt::Display) => format!(
        "cannot interpolate a value that may be `None` (its type is `{ty}`): narrow it \
         first (`is` / `when`), or default it with `?:`"
    );

    // [interp-to-str]
    /// A value whose text form several functions give.
    interp_to_str_ambiguous = "interp-to-str:ambiguous" (ty: &dyn std::fmt::Display, text: &dyn std::fmt::Display) => format!(
        "the text form of `{ty}` is ambiguous: {text}"
    );
    /// A value with no text form, interpolated.
    interp_to_str_no_text = "interp-to-str:no-text" (ty: &dyn std::fmt::Display, remedy: &dyn std::fmt::Display) => format!(
        "`{ty}` has no text form, so it cannot be interpolated: declare `fn to_str({ty}) \
         -> Str` (or one that accepts it) and it will be used here{remedy}"
    );

    // [is-bind-once]
    /// A binding `is` on a subject that cannot be evaluated once.
    is_bind_once_not_hoistable = "is-bind-once:not-hoistable" (what: &dyn std::fmt::Display) => format!(
        "this `is` binds its subject, and the subject is not a variable or a field chain \
         — so it has to be evaluated exactly once, which is only possible when the `is` \
         is the whole condition of a `while` or of an `if`'s first branch (here it is \
         {what}). Bind the subject first: `let x = …` and then test `x`"
    );

    // [is-binding]
    /// An `is` binding whose check matches several types.
    is_binding_several_types = "is-binding:several-types" () =>
        "an `is` binding requires a check matching a single type";

    // [is-qualifies]
    /// An `is Q` whose qualifier does not apply to the subject.
    is_qualifies_does_not_apply = "is-qualifies:does-not-apply" (q: &dyn std::fmt::Display, subj_ty: &dyn std::fmt::Display) => format!(
        "qualifier `{q}` does not apply to `{subj_ty}`"
    );
    /// An `is Q T` whose subject can never be a `T`.
    is_qualifies_never_succeeds = "is-qualifies:never-succeeds" () =>
        "this check can never succeed";
    /// An `is` test of a qualifier with no runtime test.
    is_qualifies_unknown_qualifier = "is-qualifies:unknown-qualifier" () =>
        "this qualifier check cannot be performed at runtime (unknown qualifier)";

    // [is-qualifies-effects]
    /// A predicate qualifier whose effect has no handler in scope.
    is_qualifies_effects_no_handler = "is-qualifies-effects:no-handler" (q: &dyn std::fmt::Display, ename: &dyn std::fmt::Display) => format!(
        "predicate qualifier `{q}` requires effect `{ename}`, but no handler for it is in \
         scope (declare it in the function's effect list or `use` a handler)"
    );

    // [is-union]
    /// An `is` that matches no arm of its union subject.
    is_union_no_arm_matches = "is-union:no-arm-matches" () =>
        "this check can never succeed";

    // [iter-drive-in-place]
    /// A `for` that would consume a linear iterator.
    iter_drive_in_place_linear_consumed = "iter-drive-in-place:linear-consumed" (bare: &dyn std::fmt::Display, hint: &dyn std::fmt::Display) => format!(
        "a `for` cannot consume a linear iterator (`{bare}`): the loop never discharges \
         what it drives — bind the iterator with `let`, loop over it, then discharge it \
         with {hint}"
    );
    /// A `for` that would consume an iterator that may be linear.
    iter_drive_in_place_maybe_linear_consumed = "iter-drive-in-place:maybe-linear-consumed" (bare: &dyn std::fmt::Display) => format!(
        "a `for` cannot consume an iterator that may be linear (`{bare}` is `canbe \
         linear`): the loop never discharges what it drives — keep the iterator (drive \
         it in place and let the caller discharge it), or take a consuming callback \
         (`end: ({bare}) -> None` with `=>[end] !it`) and hand the iterator to it after \
         the loop"
    );

    // [iter-for]
    /// A `for` over a value both a `next` and an `iter` take.
    iter_for_ambiguous = "iter-for:ambiguous" (ty: &dyn std::fmt::Display, e: &dyn std::fmt::Display) => format!(
        "`for` over `{ty}` has two answers: a `next` takes it (drive it) and an `iter` takes it \
         (mint an iterator from it); say which — `for x in next({e})` or `for x in iter({e})`"
    );

    // [iter-protocol]
    /// A `for` whose `iter(…)` result no `next` takes.
    iter_protocol_no_next = "iter-protocol:no-next" (subject: &dyn std::fmt::Display, call: &dyn std::fmt::Display, it: &dyn std::fmt::Display, state: &dyn std::fmt::Display) => format!(
        "`{subject}` is not iterable: `for` over it is `{call}`, and `iter({subject})` is \
         a `{it}`, which no `next` in scope takes — declare `next(it: Mut {state}) -> \
         T?` beside it"
    );
    /// A `next` that does not return an optional.
    iter_protocol_next_return = "iter-protocol:next-return" (subject: &dyn std::fmt::Display, call: &dyn std::fmt::Display, ret: &dyn std::fmt::Display) => format!(
        "`for` over `{subject}` is `{call}`, which must return an optional `T?` (the element, \
         or `None` at the end), and the `next` it resolves to returns `{ret}`"
    );
    /// A `next` that does not take its state as `Mut`.
    iter_protocol_next_not_mut = "iter-protocol:next-not-mut" (state: &dyn std::fmt::Display) => format!(
        "`next` has to take its state as `Mut {state}` — advancing an iterator mutates \
         its position"
    );

    // [iter-resolve]
    /// A `for` subject no `next` or `iter` takes.
    iter_resolve_not_iterable = "iter-resolve:not-iterable" (subject: &dyn std::fmt::Display, remedy: &dyn std::fmt::Display) => format!(
        "`{subject}` is not iterable: `for x in e` is `next(e)` when a `next` takes `e`, \
         and `next(iter(e))` otherwise, and no `next` or `iter` in scope takes \
         `{subject}`{remedy}"
    );

    // [iter-step-call]
    /// A step's result iterated instead of its call.
    iter_step_call_step_value = "iter-step-call:step-value" (iter_ty: &dyn std::fmt::Display) => format!(
        "`{iter_ty}` is a step's result, not something to iterate: `for` re-invokes a \
         step *call* each turn (`for x in next(p)`), so write the call in the loop \
         header rather than its value"
    );
    /// A step call in a `for` header with an argument that is not a place.
    iter_step_call_argument_not_place = "iter-step-call:argument-not-place" () =>
        "a step call in a `for` header is re-invoked every turn, so each argument has to \
         be a place (a variable or a field path) or a literal: bind this expression with \
         `let` first";
    /// [iter-option] A step call answering an optional that advances nothing.
    iter_step_call_advances_nothing = "iter-step-call:advances-nothing" (callee_name: &dyn std::fmt::Display) => format!(
        "`{callee_name}` takes nothing as `Mut` and performs no effect, so re-invoking it each \
         turn would answer the same value every time: a step called from a `for` header advances \
         a `Mut` argument (`for x in next(p)`); to read an optional once, bind it and test it \
         (`if x is T`)"
    );
    /// A step call in a `for` header that consumes an argument.
    iter_step_call_consumes_argument = "iter-step-call:consumes-argument" (callee_name: &dyn std::fmt::Display, param: &dyn std::fmt::Display) => format!(
        "`{callee_name}` consumes its parameter `{param}`, so it cannot be re-invoked on \
         the same argument each turn: a step called from a `for` header keeps every \
         argument (`=> {param}: Mut`)"
    );

    // [iter-yield-proj]
    /// A `proj` obligation whose member returns an owned element.
    iter_yield_proj_owned_element = "iter-yield-proj:owned-element" (name: &dyn std::fmt::Display, obligation: &dyn std::fmt::Display, member: &dyn std::fmt::Display) => format!(
        "`{name}` declares `: {obligation}<self, T in …>`, but its `{member}` returns an \
         owned element: write `(T in p)?`, or name an owned element \
         in the obligation (`<self, T>`)"
    );
    /// A member returning a borrow its obligation does not declare.
    iter_yield_proj_undeclared_borrow = "iter-yield-proj:undeclared-borrow" (name: &dyn std::fmt::Display, member: &dyn std::fmt::Display, obligation: &dyn std::fmt::Display) => format!(
        "`{name}`'s `{member}` returns a borrowed element (`proj`), so its obligation \
         must say so: `: {obligation}<self, T in r>`, for the struct's root `r` it is in"
    );

    // [let-const]
    /// An assignment to a `const` local.
    let_const_assigned = "let-const:assigned" (how: &dyn std::fmt::Display, name: &dyn std::fmt::Display) => format!(
        "cannot {how} `{name}`: a `const` binding cannot be reassigned. Declare it with `let` \
         to reassign it, or bind a new local (`let next = …`)"
    );

    // [linear-composite]
    /// A linear type in a component that cannot hold it.
    linear_composite_position = "linear-composite:position" (linear: &dyn std::fmt::Display, reason: &dyn std::fmt::Display) => format!(
        "`{linear}` is linear, so it cannot go here: {reason}"
    );
    /// A linear field in a struct not declared `linear`.
    linear_composite_field = "linear-composite:field" (linear: &dyn std::fmt::Display, owner: &dyn std::fmt::Display, field: &dyn std::fmt::Display) => format!(
        "`{linear}` is linear, so field `{owner}.{field}` makes the container a resource \
         too: declare `linear struct {owner}` (and a same-file fn consuming it) to say so"
    );
    /// A linear value consumed out of a handler's storage.
    linear_composite_handler_storage = "linear-composite:handler-storage" (action: &dyn std::fmt::Display, name: &dyn std::fmt::Display, kind: &dyn std::fmt::Display, handler: &dyn std::fmt::Display) => format!(
        "cannot {action} `{name}`: it is a {kind} of handler `{handler}`, which owns it \
         for its whole lifetime — and a linear value cannot be copied out of it, so \
         there is nothing to hand over here. Discharge it where the handler itself is \
         settled"
    );

    // [linear-container]
    /// A linear type where nothing would carry its obligation.
    linear_container_position = "linear-container:position" (linear: &dyn std::fmt::Display, position: &dyn std::fmt::Display) => format!(
        "`{linear}` is linear, so it cannot be {position}: nothing here would carry its \
         obligation onward. A linear value lives in a local, a parameter, a return \
         value, a union arm, a `linear struct`'s field, or a container that opts in — a \
         `Mut List<{linear}>` or a `Mut Map<K, {linear}>`, whose terminal is `drain`"
    );


    // [linear-generics]
    /// A function value instantiating an unopted generic with a linear type.
    linear_generics_fn_value = "linear-generics:fn-value" (generic: &dyn std::fmt::Display, name: &dyn std::fmt::Display, bound: &dyn std::fmt::Display) => format!(
        "cannot instantiate generic parameter `{generic}` of `{name}` with linear type \
         `{bound}`: `{name}` does not declare `<{generic} canbe linear>`, so it does not \
         honor the use obligation"
    );
    /// A type parameter's `canbe` naming something other than `linear`.
    linear_generics_with_clause = "linear-generics:with-clause" (qualifier: &dyn std::fmt::Display) => format!(
        "a type parameter's `canbe` takes `linear` (found `{qualifier}`)"
    );
    /// `copy` of a linear value.
    linear_generics_copy_linear = "linear-generics:copy-linear" (ty: &dyn std::fmt::Display) => format!(
        "cannot `copy` a value of linear type `{ty}`: that would duplicate its \
         obligation; every linear value has exactly one owner"
    );
    /// A generic instantiated with a linear type it does not opt into.
    linear_generics_not_opted = "linear-generics:not-opted" (var_name: &dyn std::fmt::Display, name: &dyn std::fmt::Display, ty: &dyn std::fmt::Display) => format!(
        "cannot instantiate generic parameter `{var_name}` of `{name}` with linear type \
         `{ty}`: `{name}` does not declare `<{var_name} canbe linear>`, so it does not \
         honor the use obligation"
    );
    // [proj-handler]
    /// A handler's type argument bound to a projection or a view.
    proj_handler_type_arg = "proj-handler:type-arg" (var_name: &dyn std::fmt::Display, name: &dyn std::fmt::Display, ty: &dyn std::fmt::Display) => format!(
        "handler `{name}`'s `{var_name}` would bind `{ty}`, which reaches the caller's places, and a \
         handler's type arguments never do: its state is its own for the whole `use`, so it \
         cannot keep a view of a value the caller may change; pass `copy(…)`"
    );
    // [proj-root-slot]
    /// A projection type that names no root.
    proj_type_rootless = "proj-type:rootless" (place: &str) =>
        format!("a projection type names its root: {place}");
    /// A root slot written outside a signature.
    proj_root_slot_outside_signature = "proj-root-slot:outside-signature" (slot: &str) => format!(
        "the root slot `?{slot}` is written only in a function's signature; in its body, \
         name the root `{slot}`"
    );
    /// A root slot named like a parameter or an identity slot of its signature
    /// (user, 2026-11-21).
    proj_root_slot_name_clash = "proj-root-slot:name-clash" (slot: &str, other: &str) => format!(
        "the root slot `?{slot}` is named like {other} of the same signature: in one \
         signature a name is one thing, so rename one of them"
    );
    // [proj-generic-lend]
    proj_generic_lend_not_writable = "proj-generic-lend:not-writable" (var_name: &dyn std::fmt::Display, callee: &dyn std::fmt::Display, ty: &dyn std::fmt::Display) => format!(
        "`{callee}` hands its `{var_name}` elements to a callback that may write them (`(x: Mut \
         {var_name})`), but here `{var_name}` is `{ty}`, whose values are not writable in place: \
         the `Mut` on a container is the right to change its shape, not its elements. Declare \
         the elements `Mut {ty}` if they are meant to change, or call a function whose \
         callback only reads"
    );
    // [generic-canbe-mut]
    /// A `!canbe Mut` type variable bound to a type carrying `Mut`.
    /// `why` says where the `Mut` is and what to write instead
    /// ([`generic_canbe_mut_top`], [`generic_canbe_mut_nested`],
    /// [`generic_canbe_mut_field`], [`generic_canbe_mut_field_nested`]).
    generic_canbe_mut_binds_mut = "generic-canbe-mut:binds-mut" (var_name: &dyn std::fmt::Display, name: &dyn std::fmt::Display, ty: &dyn std::fmt::Display, why: &dyn std::fmt::Display) => format!(
        "`{name}` declares `<{var_name} !canbe Mut>`, but here `{var_name}` is `{ty}`, {why}"
    );
    /// A type variable without `!canbe Mut` passed where one is required.
    generic_canbe_mut_not_declared = "generic-canbe-mut:not-declared" (var_name: &dyn std::fmt::Display, name: &dyn std::fmt::Display, outer: &dyn std::fmt::Display) => format!(
        "`{name}` declares `<{var_name} !canbe Mut>`, and `{var_name}` is bound here to the type \
         parameter `{outer}`, which may be a type carrying `Mut`: declare `<{outer} !canbe Mut>`"
    );
    /// [platform-proj] A writable projection in host code rooted in a generic type.
    platform_proj_generic_root = "platform-proj:generic-root" (what: &dyn std::fmt::Display, root: &dyn std::fmt::Display, ty: &dyn std::fmt::Display) => format!(
        "{what} answers a projection into `{root}`, whose type `{ty}` is a type parameter: \
         host code answers projections only into values of its own platform types, and \
         cannot build a position into a type it does not know. Give `{root}` a platform \
         type, or write the function in Salvo"
    );
    /// [proj-send] A projection, or a value holding one, sent to an actor.
    proj_send_view = "proj-send:view" (ty: &dyn std::fmt::Display) => format!(
        "a value holding a projection (`{ty}`) cannot be sent to an actor: it is a view of \
         the sender's value, which stays here. Send `copy(…)` of what it shows"
    );
    /// A linear value in a kept variadic position.
    linear_generics_variadic = "linear-generics:variadic" () =>
        "a linear value cannot be passed to a variadic tail the function keeps: the \
         tail is one array, lent to the call and handed back, and a linear value moved \
         into it would still be owed — pass it to a function that consumes its tail \
         (`=> !rest`)";
    /// An effect member instantiated with a linear type it does not opt into.
    linear_generics_effect_member_not_opted = "linear-generics:effect-member-not-opted" (var_name: &dyn std::fmt::Display, member: &dyn std::fmt::Display, bound: &dyn std::fmt::Display) => format!(
        "cannot instantiate generic parameter `{var_name}` of effect member `{member}` \
         with linear type `{bound}`: the member does not declare `<{var_name} canbe \
         linear>`, so its handlers do not honor the use obligation"
    );

    // [linear-group]
    /// Linearity written as an obligation.
    linear_group_linear_obligation = "linear-group:linear-obligation" () =>
        "linearity is declared with the `linear struct` modifier, not as an obligation: \
         write `linear struct …` and supply a same-file fn that consumes the value";
    /// `canbe linear` on a type.
    linear_group_canbe_linear = "linear-group:canbe-linear" () =>
        "linearity is declared as an obligation, not granted with `canbe`: write `linear \
         struct` and supply a same-file discharger";
    /// `Linear` written in a type.
    linear_group_linear_in_type = "linear-group:linear-in-type" () =>
        "`Linear` cannot be written in a type: linearity is declared on the type itself \
         (`canbe linear`) and applies to every value of it";

    // [linear-lambda]
    /// A lambda that consumes a linear value.
    linear_lambda_consume = "linear-lambda:consume" (name: &dyn std::fmt::Display) => format!(
        "a lambda cannot consume `{name}`: it holds a linear value, and the closure would \
         inherit an obligation to be called exactly once (not supported yet); pass the \
         value explicitly instead"
    );
    /// A lambda that captures and mutates a linear value.
    linear_lambda_captures_linear = "linear-lambda:captures-linear" (name: &dyn std::fmt::Display) => format!(
        "this lambda captures and mutates `{name}`, which holds a linear value: the \
         closure would swallow its obligation; restructure so the value is passed \
         explicitly"
    );

    // [linear-obligation]
    /// A linear struct nothing in its file consumes.
    linear_obligation_no_discharger = "linear-obligation:no-discharger" (what: &dyn std::fmt::Display, name: &dyn std::fmt::Display) => format!(
        "{what} has no discharger: nothing in this file consumes a `{name}` — no fn, and \
         no member of an effect declared here — so the obligation has no legal death; \
         declare one (e.g. `fn close(x: {name}) -> None => !x {{}}`)"
    );
    /// A linear value dropped in statement position.
    linear_obligation_dropped_statement = "linear-obligation:dropped-statement" () =>
        "this expression produces a linear value that is dropped immediately; bind it, \
         move it onward, or pass it to one of its dischargers";

    // [linear-opaque]
    /// A linear intrinsic type nothing in its file consumes.
    linear_opaque_no_discharger = "linear-opaque:no-discharger" (ty_name: &dyn std::fmt::Display) => format!(
        "linear intrinsic type `{ty_name}` has no discharger: nothing in this file \
         consumes a `{ty_name}` — no fn, and no member of an effect declared here — so \
         the obligation has no legal death; declare one (e.g. `intrinsic fn send<T>(r: \
         {ty_name}<T>, value: T) [] -> None => !r`)"
    );

    // [linear-state]
    /// A linear value held directly in a handler's state.
    linear_state_field = "linear-state:field" (linear: &dyn std::fmt::Display, owner: &dyn std::fmt::Display, field: &dyn std::fmt::Display) => format!(
        "`{linear}` is linear, so field `{owner}.{field}` would hold an obligation this \
         handler can never discharge: taking it back out would leave the state with a \
         hole, and nothing could be put back. Hold it in a container instead — a `Mut \
         List<{linear}>` or a `Mut Map<K, {linear}>`, whose `remove_first`/`remove` take \
         one element at a time and whose `drain` is the terminal"
    );

    // [mod-namespace]
    /// A leading-dot reference with no expected type to resolve against.
    mod_namespace_no_expected_type = "mod-namespace:no-expected-type" (written: &dyn std::fmt::Display) => format!(
        "`{written}` needs a known type to resolve against: there is no expected type \
         here, so write the namespace (`Ns{written}`)"
    );
    /// A leading-dot reference matching no arm of the expected union.
    mod_namespace_no_arm = "mod-namespace:no-arm" (written: &dyn std::fmt::Display, expected: &dyn std::fmt::Display, arms: &dyn std::fmt::Display) => format!(
        "`{written}` matches no arm of `{expected}` — its arms are {arms}"
    );
    /// A leading-dot reference several arms of the expected union match.
    mod_namespace_ambiguous_arms = "mod-namespace:ambiguous-arms" (written: &dyn std::fmt::Display, expected: &dyn std::fmt::Display, candidates: &dyn std::fmt::Display) => format!(
        "`{written}` is ambiguous across the arms of `{expected}`: {candidates} — write \
         more of the path"
    );
    /// A leading-dot reference naming no member of the expected type's namespace.
    mod_namespace_no_member = "mod-namespace:no-member" (written: &dyn std::fmt::Display, expected: &dyn std::fmt::Display) => format!(
        "`{written}` names no member in the namespace of `{expected}`"
    );
    /// A leading-dot reference several namespace members match.
    mod_namespace_ambiguous = "mod-namespace:ambiguous" (written: &dyn std::fmt::Display, candidates: &dyn std::fmt::Display) => format!(
        "`{written}` is ambiguous: {candidates} — write more of the path"
    );
    /// A leading-dot reference whose expected type exposes no namespace.
    mod_namespace_not_namespaced = "mod-namespace:not-namespaced" (written: &dyn std::fmt::Display, expected: &dyn std::fmt::Display) => format!(
        "`{written}` resolves against a namespaced type, but `{expected}` exposes none \
         here — write the namespace explicitly"
    );
    /// A leading-dot arm naming no member of its alias's namespace.
    mod_namespace_no_alias_member = "mod-namespace:no-alias-member" (written: &dyn std::fmt::Display, ns: &dyn std::fmt::Display, suffix: &dyn std::fmt::Display) => format!(
        "`{written}` names no member of `{ns}` — its declared members are what \
         `{ns}.{suffix}` would have to be"
    );

    // [mod-use]
    /// A module-level `use` outside the runtime module.
    mod_use_module_level = "mod-use:module-level" () =>
        "a `use` belongs in a function body: a module-level binding is the runtime \
         module's alone, since anywhere else it would be state every function reaches \
         without declaring it";

    // [name-bare]
    /// A state field named like the handler's constructor parameter.
    name_bare_state_param_clash = "name-bare:state-param-clash" (field: &dyn std::fmt::Display, handler: &dyn std::fmt::Display, param: &dyn std::fmt::Display) => format!(
        "state field `{field}` of handler `{handler}` has the name of its constructor \
         parameter `{param}`: a member reads both by bare name, so one must be renamed"
    );
    /// A member's parameter named like the handler's state or parameter.
    name_bare_param_clash = "name-bare:param-clash" (param: &dyn std::fmt::Display, fn_name: &dyn std::fmt::Display, handler: &dyn std::fmt::Display, what: &dyn std::fmt::Display) => format!(
        "parameter `{param}` of `{fn_name}` has the name of handler `{handler}`'s {what} \
         `{param}`, which the body reads by bare name: rename the parameter"
    );

    // [name-camel]
    /// Two names of one scope spelled alike in camel case.
    name_camel_clash = "name-camel:clash" (second: &str, first: &str, camel: &str, what: &str) => format!(
        "`{second}` and `{first}` are both `{camel}` in camel case, and {what} cannot \
         hold both: the Kotlin backend writes camel case — rename one"
    );

    // [name-ident-resolve]
    /// A name that is a declaration but not a value.
    name_ident_resolve_not_a_value = "name-ident-resolve:not-a-value" (name: &dyn std::fmt::Display, what: &dyn std::fmt::Display) => format!(
        "`{name}` is {what}"
    );
    /// A name that resolves to no variable or function.
    name_ident_resolve_unknown = "name-ident-resolve:unknown" (name: &dyn std::fmt::Display) => format!(
        "no variable or function named `{name}` is in scope"
    );

    // [name-resolve]
    /// An effect list entry naming no effect.
    name_resolve_unknown_effect = "name-resolve:unknown-effect" (name: &dyn std::fmt::Display) => format!(
        "unknown effect `{name}`"
    );
    /// An effect written with the wrong number of type arguments.
    name_resolve_effect_type_arg_count = "name-resolve:effect-type-arg-count" (name: &dyn std::fmt::Display, expected: &dyn std::fmt::Display, found: &dyn std::fmt::Display) => format!(
        "effect `{name}` expects {expected} type argument(s), found {found}"
    );
    /// A `use`/`spawn` naming no handler.
    name_resolve_unknown_handler = "name-resolve:unknown-handler" (handler: &dyn std::fmt::Display, form: &dyn std::fmt::Display) => format!(
        "unknown handler `{handler}` in `{form}`"
    );
    /// A type or qualifier name that resolves to nothing visible.
    name_resolve_unknown_type = "name-resolve:unknown-type" (what: &dyn std::fmt::Display, name: &dyn std::fmt::Display, hint: &dyn std::fmt::Display) => format!(
        "unknown {what} `{name}`{hint}"
    );
    /// An assignment to a variable that is not declared.
    name_resolve_assign_undeclared = "name-resolve:assign-undeclared" (name: &dyn std::fmt::Display) => format!(
        "assignment to undeclared variable `{name}`"
    );
    /// An `is` naming no type or qualifier.
    name_resolve_unknown_type_or_qualifier = "name-resolve:unknown-type-or-qualifier" (name: &dyn std::fmt::Display) => format!(
        "unknown type or qualifier `{name}`"
    );

    // [net-noremote]
    /// A wire-form argument of a type with none.
    net_noremote_no_wire_form = "net-noremote:no-wire-form" (fn_name: &dyn std::fmt::Display, subject: &dyn std::fmt::Display, why: &dyn std::fmt::Display) => format!(
        "`{fn_name}` needs a type with a wire form, and `{subject}` has none: {why}"
    );
    /// A group spanning nodes whose protocol has no wire form.
    net_noremote_group_across_nodes = "net-noremote:group-across-nodes" (effect: &dyn std::fmt::Display, member: &dyn std::fmt::Display, pty: &dyn std::fmt::Display, why: &dyn std::fmt::Display, via: &dyn std::fmt::Display) => format!(
        "a group of `{effect}` cannot span nodes: `{effect}.{member}` takes `{pty}`, and \
         {why} — so `{via}<{effect}>` has nothing to name on the wire. Keep the actor \
         local, or give the payload a wire form"
    );

    // [obligation-by]
    /// `by` on an obligation of an `intrinsic type`.
    obligation_by_intrinsic_type = "obligation-by:intrinsic-type" (by: &dyn std::fmt::Display, obligation: &dyn std::fmt::Display) => format!(
        "`by {by}` has no body to stamp on an `intrinsic type`: its implementation is a \
         hand-written `intrinsic fn`, so declare `{obligation}` without `by` and write \
         the `intrinsic fn`(s) it names"
    );
    // [op-arith]

    // [assign-tuple]
    /// A tuple of places whose right side is not a tuple of as many values.
    assign_tuple_arity = "assign-tuple:arity" (count: &dyn std::fmt::Display, what: &dyn std::fmt::Display) => format!(
        "this assignment writes a tuple of {count} places, but {what}"
    );
    /// Two places of one tuple assignment that are, or contain, the same storage.
    assign_tuple_overlap = "assign-tuple:overlap" (a: &dyn std::fmt::Display, b: &dyn std::fmt::Display) => format!(
        "`{a}` and `{b}` are written by the same assignment, and one is (or holds) the \
         other: which value it ends up with would depend on the order of the writes"
    );
    /// A subscript of one place reading a place another place of the
    /// assignment writes, or a part of one.
    assign_tuple_index_written = "assign-tuple:index-written" (place: &dyn std::fmt::Display, written: &dyn std::fmt::Display) => format!(
        "the subscript of `{place}` reads `{written}` (or a part of it), which this \
         assignment also writes: bind the index to a name first, so it is plain which \
         value it means"
    );

    // [op-assign]
    /// An assignment to something that is not a place.
    op_assign_not_a_place = "op-assign:not-a-place" () =>
        "this is not a place, so it cannot be assigned to: an assignment writes a \
         variable, a field path (`p.name`) or a subscript (`xs[i]`). A call answers a \
         value, and writing to it would write to nothing";

    // [op-bool]
    /// A logical operator on an operand that is not a `Bool`.
    op_bool_not_bool = "op-bool:not-bool" (sym: &dyn std::fmt::Display, ty: &dyn std::fmt::Display) => format!(
        "`{sym}` needs `Bool` operands (found `{ty}`): Salvo has no truthiness — compare \
         explicitly (`n != 0`) or test the type with `is`"
    );

    // [syntax-lowered]
    /// Surface sugar that reached the checker as written: a driver skipped
    /// `desugar::lower_sugar`, which every driver runs.
    syntax_lowered_not_lowered = "syntax-lowered:not-lowered" () =>
        "internal: this syntax was not lowered to the code it stands for before checking";

    // [op-elvis]
    /// [when-lowered] A `?:` that reached the checker unlowered: a driver
    /// skipped `desugar::lower_picks`, which every driver runs.
    op_elvis_not_lowered = "op-elvis:not-lowered" () =>
        "internal: this `?:` was not lowered to the `when` it is before checking";
    /// `?:` on a value with one arm.
    op_elvis_single_arm = "op-elvis:single-arm" (subj_ty: &dyn std::fmt::Display) => format!(
        "`?:` on `{subj_ty}` keeps its only arm and leaves nothing for the right-hand \
         side: `?:` keeps every arm of a union but the last (the same dead \
         scaffolding a throw-free `try` is refused for)"
    );

    // [op-order]
    /// A comparison's function that returns the wrong type.
    op_order_return_type = "op-order:return-type" (sym: &dyn std::fmt::Display, lt: &dyn std::fmt::Display, member: &dyn std::fmt::Display, rt: &dyn std::fmt::Display, want: &dyn std::fmt::Display, got: &dyn std::fmt::Display) => format!(
        "`{sym}` on `{lt}` is `{member}({lt}, {rt})`, which must return `{want}`, and the \
         `{member}` it resolves to returns `{got}`"
    );

    // [op-promote]
    /// An operator on an integer and a floating-point operand.
    op_promote_mixed_classes = "op-promote:mixed-classes" (sym: &dyn std::fmt::Display, lw: &dyn std::fmt::Display, rw: &dyn std::fmt::Display) => format!(
        "`{sym}` cannot mix `{lw}` and `{rw}`: integer and floating-point operands need \
         an explicit conversion (`to_double`, `to_long`, …)"
    );

    // [op-safe-nav]
    /// `?.` on a receiver with one arm.
    op_safe_nav_single_arm = "op-safe-nav:single-arm" (base_ty: &dyn std::fmt::Display) => format!(
        "`?.` applies its link to every arm of a union but the last, but this receiver \
         is `{base_ty}` — it has only one arm, so write a plain `.`"
    );
    /// [interp-union] A part of an interpolation, or an implicit's fill, over a
    /// union no one function takes whole, called on each of its arms, which
    /// some arm resolves on its own but not these.
    interp_union_unresolved = "interp-union:unresolved" (name: &dyn std::fmt::Display, arms: &dyn std::fmt::Display, union: &dyn std::fmt::Display) => format!(
        "no one `{name}` takes `{union}`, so `{name}` is called on each of its arms, but no \
         `{name}` takes {arms}: declare one for each arm, one taking `{union}`, or write a \
         `when`"
    );
    /// [when-lowered] A `?.` that reached the checker unlowered.
    op_safe_nav_not_lowered = "op-safe-nav:not-lowered" () =>
        "internal: this `?.` was not lowered to the `when` it is before checking";

    // [platform-check]
    /// A host value checked element by element (a warning).
    platform_check_element_cost = "platform-check:element-cost" (what: &dyn std::fmt::Display, ty: &dyn std::fmt::Display) => format!(
        "{what} is checked element by element when the host returns it, a cost that grows \
         with its size ({ty})"
    );
    /// A host value's claim of a qualifier the boundary cannot check.
    platform_check_unchecked_claim = "platform-check:unchecked-claim" (what: &dyn std::fmt::Display, qualifier: &dyn std::fmt::Display) => format!(
        "{what} claims `{qualifier}`, whose `qualifies` needs effects or slot values the \
         boundary does not have, so the claim cannot be checked when the host returns it"
    );
    /// A host value's claim of another module's constructive qualifier.
    platform_check_foreign_constructive = "platform-check:foreign-constructive" (what: &dyn std::fmt::Display, qualifier: &dyn std::fmt::Display) => format!(
        "{what} claims `{qualifier}`, a constructive qualifier declared in another \
         module: nothing proves it of a value the host returns — declare the platform \
         declaration in that module, or drop the claim"
    );
    /// A host value keyed by a Salvo-defined identity.
    platform_check_custom_key = "platform-check:custom-key" (what: &dyn std::fmt::Display, ty: &dyn std::fmt::Display) => format!(
        "{what} is `{ty}`, a collection keyed by a Salvo-defined identity, which host \
         code cannot build: key it by the canonical identity, or return a `List`"
    );
    /// A host value of a recursive type with checked fields.
    platform_check_recursive_type = "platform-check:recursive-type" (what: &dyn std::fmt::Display, name: &dyn std::fmt::Display) => format!(
        "{what} contains `{name}`, a recursive type with fields the boundary must check, \
         which is not supported yet"
    );

    // [platform-fn]
    /// A `platform fn` with implicits or effects.
    platform_fn_not_allowed = "platform-fn:not-allowed" (fn_name: &dyn std::fmt::Display, why: &dyn std::fmt::Display) => format!(
        "`platform fn {fn_name}` {why}"
    );
    /// Two platform fns of one name.
    platform_fn_overloaded = "platform-fn:overloaded" (fn_name: &dyn std::fmt::Display) => format!(
        "`platform fn {fn_name}` is declared twice: two platform fns may not overload \
         each other — give one another name"
    );

    // [platform-fn-value]
    /// A lambda or local where a platform fn keeps its callback.
    platform_fn_value_kept_callback = "platform-fn-value:kept-callback" (fn_name: &dyn std::fmt::Display, param: &dyn std::fmt::Display) => format!(
        "`{fn_name}` keeps its `{param}` callback past the call, so it takes a named \
         top-level fn, not a lambda or a local: write the callback as a fn and pass it \
         by name"
    );

    // [platform-handler]
    /// A platform handler member with a body.
    platform_handler_body = "platform-handler:body" (handler: &dyn std::fmt::Display) => format!(
        "`platform handler {handler}` has no body in Salvo: the host implements its \
         members, in the module's implementation file under the platform root — or drop \
         `platform` to handle the effect here"
    );
    /// A platform handler with Salvo state.
    platform_handler_state = "platform-handler:state" (handler: &dyn std::fmt::Display) => format!(
        "`platform handler {handler}` declares Salvo state, but its implementation class \
         owns its fields: keep them there, and pass what they need as the handler's \
         parameters"
    );
    /// A platform handler with effect dependencies.
    platform_handler_dependencies = "platform-handler:dependencies" (handler: &dyn std::fmt::Display) => format!(
        "`platform handler {handler}` may not declare effect dependencies: its members \
         are host code, which performs no Salvo effect — write a Salvo handler that \
         depends on this one's effect if you need one in between"
    );
    /// A generic platform handler.
    platform_handler_generic = "platform-handler:generic" (handler: &dyn std::fmt::Display) => format!(
        "`platform handler {handler}` may not be generic: the host implements one \
         concrete class, and an instance per type argument is not expressible on every \
         backend"
    );

    // [platform-intrinsic-std-only]
    /// An `intrinsic` declaration outside std.
    platform_intrinsic_std_only_outside_std = "platform-intrinsic-std-only:outside-std" (kind: &dyn std::fmt::Display, name: &dyn std::fmt::Display) => format!(
        "`intrinsic {kind} {name}` is the compiler's to declare, not yours: every backend \
         lowers intrinsics from a table keyed by name, so one declared here has no \
         implementation anywhere. To reach the target language, declare an effect for \
         what you need and implement it with a `platform handler`"
    );

    // [platform-iterable]
    /// An iterable platform type without `: Iter`.
    platform_iterable_no_iter = "platform-iterable:no-iter" (name: &dyn std::fmt::Display) => format!(
        "`iterable platform type {name}` must also declare `: Iter<self, It, T>`: the \
         host's loop and Salvo's pass are two ways through one sequence, and the clause \
         is what makes them agree on the element type"
    );

    // [platform-slots]
    /// A linear platform type with no slots.
    platform_slots_no_slots = "platform-slots:no-slots" (name: &dyn std::fmt::Display) => format!(
        "`linear platform type {name}` declares no slots"
    );

    // [platform-type]
    /// A platform type with an obligation clause other than `Iter`.
    platform_type_obligation = "platform-type:obligation" (name: &dyn std::fmt::Display) => format!(
        "`platform type {name}` cannot take this obligation clause: it has no fields to \
         stamp over, and its comparisons are `platform fn`s; `: Iter<self, It, T>`, \
         without `by`, is the one it may declare"
    );
    /// A platform type both `threadsafe` and `linear`.
    platform_type_threadsafe_linear = "platform-type:threadsafe-linear" (name: &dyn std::fmt::Display) => format!(
        "`platform type {name}` cannot be both `threadsafe` and `linear`: a linear value \
         has one owner, so there is no sharing to make safe"
    );

    // [platform-value-type]
    /// A platform type both `threadsafe` and `canbe Mut`.
    platform_value_type_threadsafe_mut = "platform-value-type:threadsafe-mut" (name: &dyn std::fmt::Display) => format!(
        "`platform type {name}` cannot be both `threadsafe` and `canbe Mut`: a value type \
         is copied, never shared"
    );

    // [proj-anywhere]
    /// A view of a temporary, bound or returned.
    proj_anywhere_temporary = "proj-anywhere:temporary" (what: &dyn std::fmt::Display, name: &dyn std::fmt::Display) => format!(
        "cannot {what} a view of a temporary: `{name}` borrows an argument that dies at \
         the end of this statement; bind that argument with `let` first, so the view has \
         something to borrow from"
    );

    // [proj-field]
    /// A `proj` field that names a source.
    proj_field_source_named = "proj-field:source-named" (owner: &dyn std::fmt::Display, field: &dyn std::fmt::Display, root: &dyn std::fmt::Display) => format!(
        "field `{owner}.{field}`: `{root}` is not one of `{owner}`'s roots — write `proj` alone, \
         and the value stored in it at each literal decides what it projects, or declare the \
         root in the struct's parentheses (`struct {owner}<…>({root})`)"
    );

    // [proj-root-slot]
    /// A root declared after a fn slot.
    proj_root_slot_after_slot = "proj-root-slot:after-slot" (name: &dyn std::fmt::Display) => format!(
        "the root `{name}` comes after a fn slot: a struct's roots come first in its parentheses \
         (`struct Lookup<K, V>(m, ?hash: (K) -> Long)`), so a use names them first"
    );
    /// A root declared by something other than a struct or a named union.
    proj_root_slot_not_a_struct = "proj-root-slot:not-a-struct" (name: &dyn std::fmt::Display) => format!(
        "`{name}` declares a root, which only a struct (`struct Pair<T, U>(a, b)`) or a named union \
         (`type Text(l) = View (Str in l) | Owned Str`) has: another type or a \
         qualifier's parentheses hold fn slots (`?name: (T) -> R`) and value slots (`name: T`)"
    );
    /// A use naming the wrong number of roots.
    proj_root_slot_arity = "proj-root-slot:arity" (ty: &dyn std::fmt::Display, want: &usize, got: &usize) => format!(
        "`{ty}` declares {want} root(s), and this names {got}: name every root, in order"
    );
    /// A view struct in a signature written without its roots.
    proj_root_slot_unsaid = "proj-root-slot:unsaid" (ty: &dyn std::fmt::Display, slots: &dyn std::fmt::Display, named: &Option<Option<String>>) => match named {
        Some(Some(named)) => format!(
            "`{ty}` is a view (it declares roots), so a result names them: write the parameters \
             it views in its parentheses (`{ty}({named})`), or slots a parameter binds (`{ty}({slots})`)"
        ),
        Some(None) => format!(
            "`{ty}` is a view (it declares roots), so a result names them: write the parameters \
             it views in its parentheses, or slots a parameter binds (`{ty}({slots})`)"
        ),
        None => format!(
            "`{ty}` is a view (it declares roots), so a parameter names them: write \
             `{ty}({slots})`, root slots bound to the caller's places at each call"
        ),
    };
    /// A root written on a parameter's type.
    proj_root_slot_param = "proj-root-slot:param" (ty: &dyn std::fmt::Display) => format!(
        "a parameter's `{ty}` names another parameter it is anchored in, or root slots bound \
         to the caller's places at each call (`{ty}(?r)`), never another value"
    );
    /// A use's root that names no parameter (on a result) or local (on a `let`).
    /// A result's root slot that no parameter's type binds.
    proj_root_slot_unbound = "proj-root-slot:unbound" (name: &dyn std::fmt::Display, ty: &dyn std::fmt::Display) => format!(
        "`?{name}` is a root of `{ty}` in this result, but no parameter's type names `?{name}`, so no call binds it: name a parameter, or write the slot on the parameter the result projects into"
    );
    proj_root_slot_not_a_value = "proj-root-slot:not-a-value" (name: &dyn std::fmt::Display, ty: &dyn std::fmt::Display) => format!(
        "`{name}` is a root of `{ty}` here, so it must name a parameter of this fn (on a result) or \
         a value in scope (on a `let`)"
    );
    /// A local's written roots that its value does not project into.
    proj_root_slot_mismatch = "proj-root-slot:mismatch" (name: &dyn std::fmt::Display, root: &dyn std::fmt::Display) => format!(
        "`{name}`'s type names its roots, and its value projects into `{root}`, which they do not \
         name: add the root, or leave the annotation off to have the type inferred"
    );

    // [proj-infer]
    /// A parameter both consumed and projected by the result.
    proj_infer_consumed_and_projected = "proj-infer:consumed-and-projected" (param: &dyn std::fmt::Display) => format!(
        "`{param}` cannot be both consumed (`!{param}`) and projected by the result: a \
         borrow needs the caller to keep the value"
    );
    /// A `proj` return type naming no source.
    proj_infer_return_no_source = "proj-infer:return-no-source" () =>
        "this projection has no root: the function keeps no parameter it could borrow \
         from (a Copy scalar is copied in, and a consumed parameter is gone). Name the \
         root, `in param`, or answer an owned value";

    // [proj-root]
    /// A writable view whose struct root is one of several places.
    proj_root_several_view = "proj-root:several-view" (ty: &dyn std::fmt::Display, root: &dyn std::fmt::Display) => format!(
        "`{ty}` writes through its root `{root}`, so that root is one place: a write through \
         one of several places (`a | b`) is refused. Name the one container, or answer a view \
         that only reads"
    );
    /// A writable result naming several roots.
    proj_root_several = "proj-root:several" () =>
        "a writable projection has one root: `in (a | b)` may only be read. Name the \
         one container the place is in, or drop the `Mut` for a read-only result";
    /// A result's `in …` naming no parameter.
    proj_infer_not_a_param = "proj-infer:not-a-param" (source: &dyn std::fmt::Display) => format!(
        "`in {source}` names no parameter of this function"
    );
    /// An `in p` return whose source is moved.
    proj_infer_moved_source = "proj-infer:moved-source" (source: &dyn std::fmt::Display) => format!(
        "`in {source}` requires `{source}` to be kept: a moved parameter is owned by \
         this function, so its data is returned by ordinary moves"
    );
    /// Written `proj` entries that disagree with the body.
    proj_infer_lends_disagree = "proj-infer:lends-disagree" (declared: &dyn std::fmt::Display, inferred: &dyn std::fmt::Display) => format!(
        "the deduction list says the result projects {declared}, but the body returns a \
         value that projects {inferred}: every lend the body performs must be written \
         (or omit the `proj` entries and let them be inferred)"
    );
    /// A returned value holding a borrow of a local.
    proj_infer_local_borrow = "proj-infer:local-borrow" (root: &dyn std::fmt::Display) => format!(
        "cannot return this value: it holds a borrow of `{root}`, a local that dies with \
         this call; return a `copy`, or borrow from a parameter instead"
    );
    /// A returned value holding a borrow the signature does not lend.
    proj_infer_unlent_borrow = "proj-infer:unlent-borrow" (root: &dyn std::fmt::Display) => format!(
        "cannot return this value: it holds a borrow of `{root}`, which this function's \
         signature does not lend; name it as a root of the result (`… in {root}`)"
    );
    /// `proj` as a type argument of a struct.
    proj_infer_struct_type_arg = "proj-infer:struct-type-arg" (name: &dyn std::fmt::Display) => format!(
        "`proj` cannot be a type argument of `{name}`: a struct's fields own their \
         values, so it cannot hold a borrow through a generic parameter (only the \
         intrinsic containers — `List`, arrays — may be views)"
    );

    // [proj-type]
    /// [proj-mixed] A computed owned value given to a read-only projection
    /// slot or result: it has no owner.
    proj_type_owned_value = "proj-type:owned-value" (slot: &dyn std::fmt::Display, value_ty: &dyn std::fmt::Display, owned: &dyn std::fmt::Display, result: bool, answer: bool) => if answer {
        // An owned value answered where the type says a place is: a result
        // typed by a type variable's own slot, or a fn value's result the
        // call has bound to a root.
        format!(
            "an owned `{value_ty}` cannot be answered as a `{slot}`: the result is a place in what \
             the caller passed, and an owned value (a copy, a computed or a named value) is in \
             none of it. Answer the projection itself, or give the result an owned type"
        )
    } else {
        format!(
            "an owned `{value_ty}` cannot be held as a `{slot}`: a projection slot holds only \
             projections, and this value is neither a literal nor a named value. {}",
            if result {
                format!("Give the result a type that may be owned: `{owned}`")
            } else {
                format!("Bind it with `let` and give the name, or write a type that may be owned: `{owned}`")
            }
        )
    };
    /// A named value given to a read-only projection slot that outlives it.
    proj_type_named_escapes = "proj-type:named-escapes" (name: &dyn std::fmt::Display, slot: &dyn std::fmt::Display) => format!(
        "`{name}` cannot be held as a `{slot}` here: a slot holding projections only borrows a \
         named value, and this one outlives `{name}` (a parameter's list, a value this function \
         does not hold, or a local declared outside the block that declares `{name}`). Store \
         `copy({name})` in a slot with an owned arm (`{slot} | …`), or declare the holder where \
         `{name}` is"
    );
    /// An owned linear value stored into a read-only projection slot.
    proj_type_linear_owned = "proj-type:linear-owned" (slot: &dyn std::fmt::Display, value_ty: &dyn std::fmt::Display) => format!(
        "an owned `{value_ty}` cannot be held as a `{slot}`: `{value_ty}` is linear, so it \
         must be used, and nothing may consume a projection. Keep it in a variable of its \
         own type, or pass it to a function that keeps it"
    );

    // [proj-readonly-return]
    /// A returned value not derived from the projected source.
    proj_readonly_return_not_derived = "proj-readonly-return:not-derived" (shown: &dyn std::fmt::Display) => format!(
        "this function returns a projection `in {shown}`, so every returned value must be derived \
         from `{shown}` (a projection, element, or alias) or be `None`"
    );

    // [fn-type-roots]
    /// A root naming an enclosing fn type's parameter inside a nested fn type.
    fn_type_roots_outer_param = "fn-type-roots:outer-param" (name: &dyn std::fmt::Display) => format!(
        "`{name}` is a parameter of an enclosing function type: a function type's roots name only its own \
         parameters, so a nested one cannot name `{name}`. Name a root of the nested type's own, or take \
         the place as a parameter of the nested type"
    );

    // [proj-consume]
    /// A projection given away: moved, returned as an owned value, stored by
    /// move, or passed where the callee consumes.
    proj_consume_moved = "proj-consume:moved" (what: &dyn std::fmt::Display) => format!(
        "{what}: a projection is a view of a place that stays where it is, so it cannot \
         be given away. Use `copy(…)` for a value of your own"
    );

    // [proj-type]
    /// A projection passed where its roots do not fit the parameter's: only
    /// the roots stand in the way.
    proj_type_root_mismatch = "proj-type:root-mismatch" (what: &dyn std::fmt::Display, arg_shown: &dyn std::fmt::Display, callee: &dyn std::fmt::Display, pname: &dyn std::fmt::Display, param_shown: &dyn std::fmt::Display) => format!(
        "{what} (`{arg_shown}`) is in roots `{callee}` does not take for `{pname}` \
         (`{param_shown}`): a projection's roots are part of its type, and it fits only \
         where every root it names is named too (`T in a` fits `T in (a | b)`, never \
         the reverse), the same roots exactly inside a container that is written. Pass \
         a value in the roots the parameter names, or `copy(…)` it"
    );
    /// A borrowed value passed where the callee expects an owned one.
    proj_type_nested_borrow = "proj-type:nested-borrow" (what: &dyn std::fmt::Display, arg_shown: &dyn std::fmt::Display, callee: &dyn std::fmt::Display, pname: &dyn std::fmt::Display) => format!(
        "{what} holds a borrowed value (`{arg_shown}`) where `{callee}` expects an owned \
         one for `{pname}`: the two are the same on the JVM and different in Rust. Write \
         the parameter's type with the `proj` (as the argument has it), or pass \
         `copy(...)`"
    );

    // [qual-canbe-optin]
    /// A `canbe` of something that cannot be opted into.
    qual_canbe_optin_unknown = "qual-canbe-optin:unknown" (qualifier: &dyn std::fmt::Display) => format!(
        "only `Mut` and `once` can be opted into with `canbe` (found `{qualifier}`)"
    );

    // [qual-const]
    /// A constant that does not fit its qualifier slot.
    qual_const_slot_mismatch = "qual-const:slot-mismatch" (c: &dyn std::fmt::Display, slot: &dyn std::fmt::Display, qualifier: &dyn std::fmt::Display, want: &dyn std::fmt::Display, found: &dyn std::fmt::Display) => format!(
        "`{c}` fills the `{slot}` slot of `{qualifier}`, which needs `{want}`, not \
         `{found}`"
    );

    // [qual-constructive]
    /// An `is` test of a constructive qualifier on a non-union value.
    qual_constructive_is_test = "qual-constructive:is-test" (q: &dyn std::fmt::Display) => format!(
        "`{q}` is a constructive qualifier; values only gain it from constructor \
         functions, so it cannot be tested with `is` on a non-union value"
    );

    // [qual-ctor-fn]
    /// A constructor return type naming no qualifier.
    qual_ctor_fn_unknown_qualifier = "qual-ctor-fn:unknown-qualifier" (name: &dyn std::fmt::Display) => format!(
        "unknown qualifier `{name}` in constructor return type"
    );
    /// A qualifier constructor without a return type.
    qual_ctor_fn_no_return = "qual-ctor-fn:no-return" () =>
        "a qualifier constructor must declare a return type";

    // [qual-ctor-same-file]
    /// A qualifier constructor outside the qualifier's file.
    qual_ctor_same_file_other_file = "qual-ctor-same-file:other-file" (name: &dyn std::fmt::Display) => format!(
        "constructor functions for `{name}` must be declared in the same file as the \
         qualifier"
    );

    // [qual-ctor-simple]
    /// A qualifier constructor returning a union.
    qual_ctor_simple_union = "qual-ctor-simple:union" () =>
        "a qualifier constructor must return a simple type, not a union";
    /// A qualifier constructor returning a tuple.
    qual_ctor_simple_tuple = "qual-ctor-simple:tuple" () =>
        "a qualifier constructor must return a simple type, not a tuple";
    /// A qualifier constructor whose return type the qualifier does not apply to.
    qual_ctor_simple_does_not_apply = "qual-ctor-simple:does-not-apply" (name: &dyn std::fmt::Display, base: &dyn std::fmt::Display) => format!(
        "qualifier `{name}` does not apply to `{base}`"
    );

    // [qual-depend]
    /// A qualifier with both fn slots and value slots.
    qual_depend_mixed_slots = "qual-depend:mixed-slots" () =>
        "a qualifier declares fn slots or value slots, not both";
    /// A dependent `qualifies` without one parameter per value slot.
    qual_depend_param_count = "qual-depend:param-count" (count: &dyn std::fmt::Display) => format!(
        "`qualifies` must take the candidate value and then one parameter per value slot \
         ({count} more)"
    );
    /// A dependent `qualifies` parameter that does not accept its slot's type.
    qual_depend_slot_param_type = "qual-depend:slot-param-type" (slot: &dyn std::fmt::Display, want: &dyn std::fmt::Display) => format!(
        "this parameter fills the `{slot}` slot, so it must accept `{want}`"
    );
    /// Value arguments to a qualifier that takes none.
    qual_depend_no_value_args = "qual-depend:no-value-args" (q: &dyn std::fmt::Display) => format!(
        "`{q}` takes no value arguments"
    );
    /// A dependent qualifier given fewer or more value arguments than it has
    /// value slots, in an `is` test or a type.
    qual_depend_unfilled = "qual-depend:unfilled" (q: &dyn std::fmt::Display, count: &dyn std::fmt::Display, filled: &dyn std::fmt::Display) => format!(
        "`{q}` depends on {count} value(s) ({filled}): write the filled form, \
         `{q}({filled})`"
    );
    /// A dependent qualifier's argument that is not a value in scope.
    qual_depend_not_a_value = "qual-depend:not-a-value" (path: &dyn std::fmt::Display) => format!(
        "`{path}` is not a value in scope"
    );
    /// A dependent qualifier's argument that does not fit its slot.
    qual_depend_slot_mismatch = "qual-depend:slot-mismatch" (path: &dyn std::fmt::Display, slot: &dyn std::fmt::Display, qualifier: &dyn std::fmt::Display, want: &dyn std::fmt::Display, place_ty: &dyn std::fmt::Display) => format!(
        "`{path}` fills the `{slot}` slot of `{qualifier}`, which needs `{want}`, not \
         `{place_ty}`"
    );
    /// A dependent qualifier's argument that is not a place.
    qual_depend_arg_not_place = "qual-depend:arg-not-place" () =>
        "a dependent qualifier's argument is a place: a variable or a field chain out of \
         one";

    // [qual-depend-field]
    /// A struct field's claim naming something other than a sibling field.
    qual_depend_field_not_a_sibling = "qual-depend-field:not-a-sibling" (path: &dyn std::fmt::Display, field: &dyn std::fmt::Display, owner: &dyn std::fmt::Display) => format!(
        "`{path}` is not another field of `{owner}`: a claim in the type of field `{field}` \
         is about a sibling field of the same value"
    );
    /// A struct field's claim about a sibling whose contents can change in place.
    qual_depend_field_mutable_sibling = "qual-depend-field:mutable-sibling" (field: &dyn std::fmt::Display, sibling: &dyn std::fmt::Display) => format!(
        "field `{field}` claims something about field `{sibling}`, so `{sibling}` cannot be \
         mutable in place (`Mut` or `canbe Mut`): a change to it would leave the stored \
         claim false"
    );
    /// A struct literal storing a value its field's sibling claim is not proven of.
    qual_depend_field_unproven_claim = "qual-depend-field:unproven-claim" (field: &dyn std::fmt::Display, claim: &dyn std::fmt::Display, value: &dyn std::fmt::Display) => format!(
        "field `{field}` claims `{claim}` about the value it holds, and nothing here proves \
         it of this value: bind the value to a local if it is not one, and prove it before \
         building the struct, as in `assert!({value} is {claim})`"
    );
    /// Assigning a field another field's stored claim is about.
    qual_depend_field_assign_depended = "qual-depend-field:assign-depended" (sibling: &dyn std::fmt::Display, field: &dyn std::fmt::Display, owner: &dyn std::fmt::Display) => format!(
        "cannot assign field `{sibling}` of `{owner}`: field `{field}` holds a claim about \
         it that the new value would not satisfy; build a new `{owner}` with both fields \
         instead"
    );
    /// A literal replacing a field that a field taken from its spread holds a claim about.
    qual_depend_field_spread_pair = "qual-depend-field:spread-pair" (sibling: &dyn std::fmt::Display, field: &dyn std::fmt::Display) => format!(
        "this replaces `{sibling}`, but `{field}` comes from the spread and holds a claim \
         about the spread's `{sibling}`: write `{field}` here too"
    );

    // [qual-field-override]
    /// A field override that is not a subtype of the field.
    qual_field_override_not_subtype = "qual-field-override:not-subtype" (field: &dyn std::fmt::Display, override_ty: &dyn std::fmt::Display, orig: &dyn std::fmt::Display) => format!(
        "field override `{field}: {override_ty}` is not a subtype of the declared `{orig}`"
    );
    /// A field override naming no field of the struct.
    qual_field_override_no_field = "qual-field-override:no-field" (name: &dyn std::fmt::Display, field: &dyn std::fmt::Display) => format!(
        "struct `{name}` has no field `{field}`"
    );

    // [qual-retype]
    /// A `+Q` in a re-typing.
    qual_retype_reapply = "qual-retype:reapply" () =>
        "a re-typing only drops qualifiers: `+Q` re-establishes one, which a function's own \
         deduction clause may claim, never a value";
    /// A re-typing naming no qualifier.
    qual_retype_missing_qualifiers = "qual-retype:missing-qualifiers" () =>
        "a re-typing names the qualifiers to drop (`x :: -Mut`) or the ones to keep (`x :: \
         NonEmpty`, `x :: List`)";
    /// `None` or `Never` in a re-typing.
    qual_retype_none_or_never = "qual-retype:none-or-never" (name: &dyn std::fmt::Display) => format!(
        "`{name}` has no meaning in a re-typing: name the qualifiers to drop (`-Mut -NonEmpty`), or \
         write the value's base type to drop them all (`x ::= List`)"
    );
    /// A re-typing mixing `-` names with kept ones.
    qual_retype_keep_and_drop = "qual-retype:keep-and-drop" () =>
        "a re-typing either drops the names it lists (`-A -B`) or keeps only them (`A B`), \
         not both: a kept list already drops what it leaves out";
    /// A qualifier a re-typing may not drop.
    qual_retype_cannot_remove = "qual-retype:cannot-remove" (q: &dyn std::fmt::Display, reason: &dyn std::fmt::Display) => format!(
        "`{q}` cannot be dropped: {reason}"
    );
    /// A re-typing naming a qualifier the value does not carry.
    qual_retype_not_carried = "qual-retype:not-carried" (ty: &dyn std::fmt::Display, quals: &dyn std::fmt::Display) => format!(
        "`{ty}` does not carry `{quals}`: a re-typing only drops qualifiers, it never adds \
         one (test for it with `is`)"
    );
    /// A re-typing of a union with an arm that does not carry the qualifier.
    qual_retype_arm_not_carried = "qual-retype:arm-not-carried" (ty: &dyn std::fmt::Display, quals: &dyn std::fmt::Display) => format!(
        "not every arm of `{ty}` carries `{quals}`: narrow to the arms that do first (`if x is \
         {quals} {{ x ::= -{quals} }}`)"
    );
    /// A re-typing that would merge two arms of a union.
    qual_retype_arms_merge = "qual-retype:arms-merge" (from: &dyn std::fmt::Display, to: &dyn std::fmt::Display) => format!(
        "dropping these qualifiers from `{from}` would merge its arms into `{to}`, which is a \
         different value at run time: narrow it first, or bind the arm you want"
    );
    /// A bare re-typing (`x ::`) where nothing says which type is expected.
    qual_retype_no_expected = "qual-retype:no-expected" () =>
        "nothing here says which type `::` converts to: write the type (`x :: Int | Str`), or \
         use the bare `x ::` where a type is expected (an argument, a typed `let`, a return)";
    /// [union-tag-apply] A tag with a payload written with none, as a value
    /// (`Good`) or as a type (`fn f(x: Good)`).
    union_tag_apply_payload_missing = "union-tag-apply:payload-missing" (tag: &str) => format!(
        "`{tag}` is a tag that carries a payload: write the value it tags (`{tag} x`) or, in a \
         type, the type it tags (`{tag} Int`)"
    );
    /// [union-tag-apply] A payload given to a tag that declares none
    /// (`Timeout 3`, `Timeout Int`).
    union_tag_apply_no_payload = "union-tag-apply:no-payload" (tag: &str) => format!(
        "`{tag}` is declared with no payload, so nothing follows it: write `{tag}` alone"
    );
    /// [union-tag-apply] The call form of an application with other than
    /// one positional argument (`Good(a, b)`, `Good(x: 1)`).
    union_tag_apply_one_payload = "union-tag-apply:one-payload" (tag: &str) => format!(
        "`{tag}(..)` applies the tag to one value: write `{tag}(x)` or `{tag} x`"
    );
    /// [union-tag-apply] A type-named call or struct literal that begins with
    /// a tag (`Good List(1, 2)`, `Good P { .. }`).
    union_tag_apply_joined = "union-tag-apply:joined" (tag: &str) => format!(
        "`{tag}` is a tag, and a tag takes the value written after it as its payload: bracket \
         the payload (`{tag}(List(1, 2))`) so it is read as one"
    );
    /// [union-tag-apply] Type arguments or a value block after a tag's name
    /// (`Good<Int> List`).
    union_tag_apply_arguments = "union-tag-apply:arguments" (tag: &str) => format!(
        "`{tag}` takes no type arguments: its payload is the type written after it (`{tag} Int`)"
    );
    /// [union-marked-order] A `|` arm after a `?|` arm: every marked arm
    /// comes last.
    union_decl_marked_order = "union-decl:marked-order" () =>
        "a `|` arm cannot follow a `?|` arm: every arm a `?:`, `?.` or `?>` removes is written after the arms they keep, \
         so move the `?|` arms to the end of the declaration";
    /// [union-recursive] A recursive reference at other type arguments than the
    /// declaration's own: each level would be a new type.
    union_decl_non_regular = "union-decl:non-regular" (name: &str, written: &str, own: &str) => format!(
        "`{written}` names the union `{name}` at other type arguments than its own: a recursive union refers to itself as `{own}`"
    );
    /// [union-recursive] A name narrowed, past an exit, to an arm whose payload is the union
    /// itself: the IR has no arm to narrow it to yet.
    union_recursive_narrow_after = "union-recursive:narrow-after" (name: &str) => format!(
        "`{name}` is narrowed here to an arm that holds its own union, by the exit before it, and that is not \
         built yet: narrow it with `is` or `when` around the use (`if {name} is … {{ … }}`)"
    );
    /// [union-recursive] A field (or tuple element) read narrowed to an arm whose payload is
    /// the union itself: a place has no binding for the arm, so the read has nothing to say which.
    union_recursive_narrow_place = "union-recursive:narrow-place" (name: &str) => format!(
        "`{name}` is narrowed here to an arm that holds its own union, and reading a field narrowed so is \
         not built yet: bind the arm by name (`if {name} is … x {{ … }}`, or `when` with a binding)"
    );
    /// [union-arm-reading] An internal error: a value typed as one arm of a union reaches a reader
    /// of its payload, and the checker recorded no unwrap for it.
    union_arm_reading_unrecorded_read = "union-arm-reading:unrecorded-read" (read: &str, ty: &str) => format!(
        "internal error: {read} reads a value typed `{ty}`, one arm of a union, as its payload, and the checker \
         recorded no unwrap for it"
    );
    /// [union-arm-reading] An internal error: a payload enters a slot typed as one arm of a
    /// union, and the checker recorded no wrap for it.
    union_arm_reading_unrecorded_wrap = "union-arm-reading:unrecorded-wrap" (into: &str, ty: &str) => format!(
        "internal error: a payload enters {into} typed `{ty}`, one arm of a union, and the checker recorded no \
         wrap for it"
    );
    /// [pick-kept-binder] An internal error: a branch's generated binder was bound by no
    /// narrowing the IR builder made, so its reads would name nothing.
    pick_kept_binder_unbound = "pick-kept-binder:unbound" (binder: &str) => format!(
        "internal error: the generated binder `{binder}` of this branch is bound by no narrowing"
    );
    /// [union-arm-reading] A value of one arm of a named union read as that arm's payload: the arm
    /// is the union's, and the payload is reached by a binder.
    union_arm_reading_payload_read = "union-arm-reading:payload-read" (arm: &str) => format!(
        "a value of `{arm}` is one arm of its union, not the arm's payload: bind the payload first (`if x is Tag name {{ … }}`, \
         a `when` arm `is Tag name`, or `let Tag name = x` where `x` is exactly that arm)"
    );
    /// [union-recursive] A recursive union every arm of which needs a value of the union
    /// itself: no value of it can be built.
    union_decl_no_base = "union-decl:no-base" (name: &str) => format!(
        "every arm of `{name}` holds a `{name}`, so no value of it can ever be built: add an arm that does not \
         (a unit tag, or a payload with the union under `?` or in a container)"
    );
    /// [union-decl] A declaration with a `?|`-marked arm or a row parameter,
    /// until the checker builds named-union declarations.
    union_decl_not_yet = "union-decl:not-yet" (what: &str) => format!(
        "{what} is not supported yet"
    );
    /// [union-decl] An arm that has no named type constructor and no written
    /// tag (a tuple, a function type, a projection, an alias of one).
    union_decl_untagged_arm = "union-decl:untagged-arm" (written: &str) => format!(
        "the arm `{written}` has no name to tag it by: write a tag (`Items {written}`)"
    );
    /// [union-decl] An arm whose type is a type variable and has no tag.
    union_decl_untagged_variable = "union-decl:untagged-variable" (name: &str) => format!(
        "an arm of type `{name}` must be tagged, since a type variable names no tag: write `Tag {name}`"
    );
    /// [union-struct-arm] A struct-like arm the per-file expansion did not declare (a compiler fault).
    union_struct_arm_undeclared = "union-struct-arm:undeclared" () => format!(
        "this arm's fields were not declared: a struct-like arm is declared by the per-file expansion of its type declaration (an internal error)"
    );
    /// [union-struct-arm] A function written among a struct-like arm's fields.
    union_struct_arm_fn_in_fields = "union-struct-arm:fn-in-fields" () => format!(
        "an arm's braces hold its fields; a function of the union goes in the union's own body, after the arms (`type U = A | B {{ x: Int }} {{ fn f(u: U) … }}`)"
    );
    /// [union-struct-arm] A struct-like arm that declares a field twice.
    union_struct_arm_duplicate_field = "union-struct-arm:duplicate-field" (arm: &str, field: &str) => format!(
        "the arm `{arm}` declares the field `{field}` twice: write each field once"
    );
    /// [union-struct-arm] A field of a struct-like arm and a function of its union with one name.
    union_struct_arm_field_fn_collision = "union-struct-arm:field-fn-collision" (arm: &str, field: &str, union: &str) => format!(
        "the field `{field}` of the arm `{arm}` is also a function of `{union}`: `x.{field}` would be a field read and a call at once; rename the field or the function"
    );
    /// [union-struct-arm] A field of a struct-like arm written through a name narrowed to the arm.
    union_struct_arm_write_through_name = "union-struct-arm:write-through-name" (field: &str) => format!(
        "the field `{field}` is written through a name narrowed to its arm: the name reads the arm's fields, and a write goes through a binder (`is Arm r {{ r.{field} = … }}`)"
    );
    /// [union-decl] Two arms of one union with one tag.
    union_decl_duplicate_tag = "union-decl:duplicate-tag" (tag: &str) => format!(
        "two arms of this union are tagged `{tag}`: write a different tag on one of them"
    );
    /// [union-recursive] Two or more declared unions that hold one another.
    union_decl_mutual_recursion = "union-decl:mutual-recursion" (name: &str, other: &str) => format!(
        "`{name}` and `{other}` hold each other, and a union may hold only itself: give the cycle one union (`{name}` with the arms of `{other}`) or break it with a struct"
    );
    /// [literal-other] A plain arm of the literals' base beside the open arm.
    union_decl_overlapping_base = "union-decl:overlapping-base" (base: &str) => format!(
        "a plain `{base}` arm overlaps the literals and the open arm `Other {base}`, which already takes every `{base}` no literal lists: drop this arm"
    );
    /// [union-tag-own-name] An arm of a union of several arms tagged with the union's own name.
    union_decl_own_name_tag = "union-decl:own-name-tag" (name: &str) => format!(
        "in a union of several arms `{name}` names the union; give the arm another tag"
    );
    /// [union-decl] Two auto-tagged arms of one type once claims are erased.
    union_decl_claim_only_arms = "union-decl:claim-only-arms" (tag: &str) => format!(
        "two arms are a `{tag}` once their claims are erased, so a value could not tell them apart: write a tag on each"
    );
    /// [union-decl] A declared tag whose name is close to a type, qualifier or claim in scope (a warning).
    union_decl_tag_like_type = "union-decl:tag-like-type" (tag: &str, near: &str, what: &str) => format!(
        "`{tag}` declares a tag; did you mean the {what} `{near}`?"
    );
    /// [union-decl] `Union.Tag` names the arm and also another declaration.
    union_decl_ambiguous_qualified = "union-decl:ambiguous-qualified" (written: &str, tag: &str) => format!(
        "`{written}` names the arm `{tag}` of this union and also another declaration: rename one of them"
    );
    /// [union-decl] A tag whose name another module of the program declares as a
    /// type or a qualifier.
    union_decl_tag_taken = "union-decl:tag-taken" (tag: &str) => format!(
        "the tag `{tag}` has the name of a type or qualifier another module declares: a tag is told apart by its name, so choose another"
    );
    /// [union-nominal] An `is` check that no arm passes and that reaches into several
    /// named-union arms.
    union_nominal_reach_ambiguous = "union-nominal:reach-ambiguous" (subject: &dyn std::fmt::Display, arms: &str) => format!(
        "no arm of `{subject}` is what this check tests, and several of its arms hold it ({arms}): test the arm first (`is` its union), then what it holds"
    );
    /// [union-nominal] An arm that enters a named-union arm of the target only through a
    /// tag dropped or another union inside it.
    union_nominal_nested_rewrap = "union-nominal:nested-rewrap" (arm: &dyn std::fmt::Display, held: &dyn std::fmt::Display, to: &dyn std::fmt::Display) => format!(
        "`{arm}` would enter `{held}`, an arm of `{to}`, where it is no arm of its own or is told apart from another only by its tag, and that conversion is not built yet: narrow it first and convert it in steps"
    );
    /// [union-claim] `Mut` written on a union value.
    union_claim_mut_on_union = "union-claim:mut-on-union" (ty: &str) => format!(
        "`Mut` does not apply to a union (`{ty}`): a union is a fixed type; declare `Mut` on the arms that are written through (`type Shapes = Mut Circle | Mut Square`)"
    );
    /// [union-row] A check or `when` head reaching into a row a function is generic over.
    union_row_inspect = "union-row:inspect" (subject: &dyn std::fmt::Display) => format!(
        "this function is generic over the row of `{subject}`, so it knows nothing of the row's members: it can pass the arm on (or test the arm's tag), and its caller, who knows the members, tests them"
    );
    /// [union-derive] `eq`, `hash`, `cmp` or `to_str` on a union instance with a free union in it,
    /// which the program has not declared for that instance.
    union_derive_free_union = "union-derive:free-union" (name: &str, ty: &dyn std::fmt::Display, over: &str, declare: &Option<String>) => format!(
        "`{ty}` holds a free union, so it has no `{name}`: no function is derived or filled in for it; \
         call `{name}` per member with `over` (`{over}`){}",
        declare.as_ref().map(|d| format!(", or, since the union is this program's, declare one for this instance (`{d}`)")).unwrap_or_default()
    );
    /// [union-derive] A `by` clause on a union with a row parameter.
    union_derive_row_clause = "union-derive:row-clause" (union: &str, row: &str, by: &str) => format!(
        "`{union}` has a row `...{row}`, and what its functions compare depends on the members an instance's row holds: write each one at an instance, as `fn eq(a: {union}<…>, b: {union}<…>) -> Bool by eq@{by}`, rather than one clause for every instance"
    );
    /// [free-union] A tag two members of a free union both declare, tested bare.
    free_union_tag_ambiguous = "free-union:tag-ambiguous" (tag: &str, members: &str) => format!(
        "the tag `{tag}` is an arm of more than one member of this free union ({members}): qualify it with the member, as `Member.{tag}`"
    );
    /// [union-set] A written set that no declared union in scope holds.
    union_set_none = "union-set:none" (set: &str) => format!(
        "no union in scope has the arms `{set}`: declare one (`type Name = {set}`) and write its name"
    );
    /// [union-set] A written set with an arm whose type is a type variable.
    union_set_untagged_variable = "union-set:untagged-variable" (set: &str, name: &str) => format!(
        "an arm of type `{name}` in `{set}` has no tag, and a type variable names none: declare a union with a tag on it (`type Either<{name}> = Left {name} | Right Str`) and write its name"
    );
    /// [union-set] A written set with two arms of one type told apart only by a claim.
    union_set_claim_only = "union-set:claim-only" (set: &str, first: &str, second: &str) => format!(
        "the arms `{first}` and `{second}` of `{set}` differ only by a claim, so a value could not tell them apart: declare a union with a tag on each (`type Text = Full {first} | Plain {second}`) and write its name"
    );
    /// [union-set] A written set with two arms of one type told apart only by a
    /// dependent claim (`Idx(a.str) Int | Idx(b.str) Int`).
    union_set_dependent_claims = "union-set:dependent-claims" (set: &str, first: &str, second: &str) => format!(
        "the arms `{first}` and `{second}` of `{set}` differ only by what their claims are about, so a value could not tell them apart: \
         declare a union with a tag on each (`type Which = ByA Int | ByB Int`) and write the claims under the tags (`ByA {first} | ByB {second}`)"
    );
    /// [union-set] [union-root] A written set with an arm told apart by a projection.
    union_set_projection_arm = "union-set:projection-arm" (set: &str, arm: &str) => format!(
        "the arm `{arm}` of `{set}` is a projection, and an arm told apart by where it lives needs a tag: declare a union \
         generic over the root (`type Text(l) = View (Str in l) | Owned Str`) and write its name with the root (`Text(xs)`)"
    );
    /// [union-set] A written set that several declared unions in scope hold.
    union_set_ambiguous = "union-set:ambiguous" (set: &str, unions: &str, example: &str) => format!(
        "`{set}` is held by several unions in scope ({unions}): qualify one arm with its union ({example})"
    );
    /// [union-set] A claim added to or left off an arm of a set named through its union.
    union_set_arm_claims = "union-set:arm-claims" (set: &str, verb: &str, claim: &str, declared: &str, union: &str) => format!(
        "`{set}` {verb} `{claim}` on an arm that `{union}` declares as `{declared}`: a set's arms are the declared arms, claims included (write the arm as declared)"
    );
    /// [union-set] A group `Union.( … )` holds an arm that is no tag or literal.
    union_set_group_arm = "union-set:group-arm" (union: &str) => format!(
        "an arm of `{union}.( … )` is a tag of `{union}`, written with its payload if it has one (`Ok Int`), or a literal (`\"GET\"`)"
    );
    /// [union-subset-spelling] A subset written with its union's arguments or roots whose head
    /// names no union that holds arms.
    union_subset_not_a_union = "union-subset:not-a-union" (name: &str) => format!(
        "`{name}` is not a named union, so `{name}<…>.Tag` names no subset of it"
    );
    /// [union-subset-spelling] A tag the written union does not declare.
    union_subset_no_tag = "union-subset:no-tag" (union: &str, tag: &str) => format!(
        "`{union}` declares no arm `{tag}`"
    );
    /// [union-subset-spelling] A payload written after a tag that is not the one the union declares.
    union_subset_payload = "union-subset:payload" (set: &str, declared: &str) => format!(
        "the payload written in `{set}` is not the declared one: the arm is `{declared}`"
    );
    /// [union-subset-arguments] A subset of a union with an argument it leaves open, in a parameter,
    /// a result, a field or any type that is no `let`'s annotation.
    union_subset_open_argument = "union-subset:open-argument" (set: &str, param: &str, spelling: &str) => format!(
        "`{set}` leaves the type argument `{param}` of its union open: write every argument of the union before the arms \
         (`{spelling}`), or declare it as a generic of the function"
    );
    /// [union-subset-spelling] A group of literals written with arguments on the union.
    union_set_group_literal_head = "union-set:group-literal-head" (union: &str) => format!(
        "a literal arm of `{union}.( … )` takes no arguments: a union of literals is not generic, so write `{union}.(…)` without them"
    );
    /// [union-set] A set qualifying only some of its arms.
    union_set_partly_qualified = "union-set:partly-qualified" (set: &str, union: &str, example: &str) => format!(
        "`{set}` qualifies some of its arms with `{union}` and not the others: write the set through its union (`{example}`)"
    );
    /// [union-set] A set whose arms are qualified with different unions.
    union_set_mixed_qualifiers = "union-set:mixed-qualifiers" (set: &str, unions: &str) => format!(
        "the arms of `{set}` are qualified with different unions ({unions}): a set is a subset of one union"
    );
    /// [union-set] A set of a generic union whose arguments its payloads do not
    /// fix.
    union_set_cannot_infer = "union-set:cannot-infer" (set: &str, param: &str, full: &str) => format!(
        "the type argument `{param}` of `{set}` cannot be inferred from its arms: write the full type (`{full}`)"
    );
    /// [arm-marked] A pick (`?:`, `?.`, `?>`) over a named union none of whose arms
    /// the subject holds is marked `?|`: it has nothing to remove.
    arm_marked_none = "arm-marked:none" (ty: &dyn std::fmt::Display) => format!(
        "a `?:`, `?.` or `?>` removes the arms a union marks with `?|`, and none of the arms of `{ty}` is marked: \
         mark the arm it removes in the declaration (`... ?| Err E`), or write a `when`"
    );
    /// [arm-marked] [union-row] A pick over a subset that holds none of the arms its union
    /// marks, because a row of no types left them out (`Result<Int>` has no `Err`): the
    /// other side can never run.
    arm_marked_dead = "arm-marked:dead" (ty: &dyn std::fmt::Display) => format!(
        "`{ty}` holds no arm its union marks with `?|`, so a `?:`, `?.` or `?>` on it removes nothing and its other side never runs"
    );
    /// [arm-marked] [union-row] The other side of a pick that is dead gives a value that is
    /// not the type of the arm the subject holds.
    arm_marked_dead_join = "arm-marked:dead-join" (other: &dyn std::fmt::Display, kept: &dyn std::fmt::Display) => format!(
        "the other side of this `?:` is a `{other}`, and the value it picks from is a `{kept}`: the two meet as one type, though the other side never runs"
    );
    /// [arm-marked] A pick over a named union whose every arm is marked: nothing
    /// is left for the other side.
    arm_marked_all = "arm-marked:all" (ty: &dyn std::fmt::Display) => format!(
        "a `?:`, `?.` or `?>` removes the arms a union marks with `?|`, and every arm of `{ty}` is marked, \
         which leaves nothing for the other side"
    );
    /// [arm-marked] A pick over a named union read through a borrow (`e` of a `for e in xs`
    /// over `List<Either<Int, Str>>`), whose kept side no join unwraps yet.
    arm_marked_borrowed = "arm-marked:borrowed" (ty: &dyn std::fmt::Display) => format!(
        "a `?:`, `?.` or `?>` over `{ty}`, a named union borrowed from a container, is not supported yet: \
         write a `when`, or copy the value first"
    );
    /// [option] A nested optional reaching code generation, which neither backend spells
    /// yet.
    option_nested_not_yet = "option:nested-not-yet" (what: &str) => format!(
        "{what} is not supported yet: this backend cannot tell its inner `None` from its outer one; \
         keep one level of `?` (a struct or a named union with tags can hold the inner case)"
    );
    /// [union-wire] A named-union subset in a message or host position.
    union_wire_subset_not_yet = "union-wire:subset-not-yet" (ty: &str, ceiling: &str) => format!(
        "`{ty}` is a subset of `{ceiling}`, and no decoder checks it at this position (a message parameter or a struct field is checked as it is decoded): write `{ceiling}` here"
    );
    /// [union-tag-scope] A bare tag that two unions in scope declare.
    union_tag_scope_ambiguous = "union-tag-scope:ambiguous" (tag: &str, unions: &str) => format!(
        "`{tag}` is a tag of several unions in scope ({unions}): write it with its union (`Union.{tag}`)"
    );
    /// [union-tag-type-or-tag] A bare name at a use that is a declared tag and a type in scope,
    /// where the expected type does not decide.
    union_tag_scope_type_or_tag = "union-tag-scope:type-or-tag" (name: &str, tags: &str) => format!(
        "`{name}` is a tag of a union in scope ({tags}) and also a type in scope, and nothing here picks the tag or the type: write the tag with its union, or the type as `{name}@<module>`"
    );
    /// [union-row] A row parameter on a `type` that declares no union.
    union_row_not_a_union = "union-row:not-a-union" (name: &str) => format!(
        "`{name}` declares no union, so it has no arm to take a row (`...E`): a row parameter belongs to a union declaration"
    );
    /// [union-row] `...E` written as the argument of a type that takes no row,
    /// or at a position that is not the row's.
    union_row_argument = "union-row:argument" (name: &str) => format!(
        "`...E` is a row argument, and `{name}` takes none there: a row is the last parameter of a union declared with one (`Result<T, ...E>`)"
    );
    /// [union-row] `...E` written where no row goes.
    union_row_spread_position = "union-row:spread-position" (written: &str) => format!(
        "`{written}` passes a row on, which goes only where a row is taken: a union's row argument \
         (`Result<T, {written}>`), a tag's payload in a union declaration (`Err {written}`), a `Throw` \
         entry (`Throw<{written}>`) or a function parameter's type (`x: {written}`), for a row \
         parameter declared `{written}` there"
    );
    /// [union-row] A read of a parameter typed `...E` other than handing it on.
    union_row_value_use = "union-row:value-use" (name: &str, row: &str) => format!(
        "`{name}` holds one member of the row `...{row}`, which this function knows nothing of: it can \
         only hand it on, as a tag's payload (`Err {name}`), to `throw({name})`, or to a parameter typed `...{row}`"
    );
    /// [union-row] A row parameter written as a type of its own (`x: E`).
    union_row_bare = "union-row:bare" (name: &str) => format!(
        "`{name}` is a row, a set of types and no type of a value: write `...{name}` where the row is passed on (`Result<T, ...{name}>`, `Err ...{name}`)"
    );
    /// [union-row] A row that grows in a generic function (`...E | Timeout`), at code
    /// generation, until row-generic functions are built.
    union_row_grow_not_yet = "union-row:grow-not-yet" (what: &str) => format!(
        "{what} is not supported yet: a function generic over a row cannot add members to it in generated code"
    );
    /// [union-row] `Err ...E`, a tag over a row, outside a union declaration.
    union_row_tag_position = "union-row:tag-position" () =>
        "a tag over a row (`Err ...E`) is an arm of a union declaration: write the union (`Result<T, ...E>`) where a type is wanted";
    /// [free-union] A member of a free union that is not a named type.
    free_union_member = "free-union:member" (member: &str, why: &str) => format!(
        "`{member}` cannot be a member of a free union: {why}"
    );
    /// [free-union] Two members the backends cannot tell apart at run time.
    free_union_erasure = "free-union:erasure" (first: &str, second: &str) => format!(
        "`{first}` and `{second}` cannot both be members of a free union: they are one type at run time, so a value could not say which it is"
    );
    /// [free-union] A member that is an arm of another member.
    free_union_overlap = "free-union:overlap" (member: &str, whole: &str) => format!(
        "`{member}` is an arm of `{whole}`, so the two are not disjoint members of one free union: keep `{whole}`"
    );
    /// [union-row] A row parameter written other than last in a generics
    /// list, or a second one.
    union_row_param_position = "union-row:param-position" (second: bool) => if second {
        "a declaration has at most one row parameter (`...E`)".to_string()
    } else {
        "the row parameter (`...E`) is the last parameter of a declaration".to_string()
    };
    /// [union-row] A row parameter on a declaration that takes none.
    union_row_param_misplaced = "union-row:param-misplaced" () =>
        "only a `type`, an `effect` or a `fn` takes a row parameter (`...E`)";
    /// [literal-qualified] `Method."GET"` where `Method` is no union that lists literals.
    literal_qualified_not_a_union = "literal-qualified:not-a-union" (name: &str) => format!(
        "`{name}` names no union of literals, so `{name}.` cannot name one of its literals"
    );
    /// [literal-other] `Other "A"` where the union lists `"A"`.
    literal_other_listed = "literal-other:listed" (lit: &dyn std::fmt::Display, want: &dyn std::fmt::Display) => format!(
        "`{lit}` is one of the values `{want}` lists, so a value of it is that listed arm and never `Other`: write `{lit}`"
    );
    /// [union-convert] An arm enters the arm of its tag, whose payload its own payload does
    /// not convert to.
    union_convert_payload = "union-convert:payload" (arm: &dyn std::fmt::Display, to: &dyn std::fmt::Display) => format!(
        "the `{arm}` arm would enter `{to}`, the arm of its tag, but its payload does not convert to that arm's: \
         a payload converts as it is, or as a union rebuilt arm by arm; convert it first"
    );
    /// [union-convert] A rebuild of a value the program only borrows.
    union_convert_borrowed = "union-convert:borrowed" (from: &dyn std::fmt::Display, what: &str) => format!(
        "`::` rebuilds `{from}` and consumes it, and {what} is borrowed: the rebuilt value would take payloads that are not copied for free; \
         convert an owned value (`copy(x) ::` to convert a copy)"
    );
    /// [tag-unit] A struct literal written with a tag's name.
    tag_unit_not_a_struct = "tag-unit:not-a-struct" (tag: &str, has_payload: bool) => if has_payload {
        format!("`{tag}` is a tag, not a struct: write the value it tags after it (`{tag} x`)")
    } else {
        format!("`{tag}` is a tag with no payload, not a struct: the value is written `{tag}`, with no braces")
    };
    /// [type-union] One tag over two payload types in one union.
    type_union_tag_payload_conflict = "type-union:tag-payload-conflict" (tag: &str, first: &dyn std::fmt::Display, second: &dyn std::fmt::Display) => format!(
        "a union holds one payload type per tag, but `{tag}` is over `{first}` and `{second}` \
         here: use one payload (`{tag} ({first} | {second})`)"
    );
    /// [qual-retype] A tag named in a re-typing's drop or keep list.
    qual_retype_tag_not_claim = "qual-retype:tag-not-claim" (tag: &str) => format!(
        "`{tag}` is a tag, not a claim: `::` cannot drop or keep it (a tag names an arm of its union, and \
         a binder reaches the arm's payload: `is {tag} name`)"
    );
    /// [union-tag-apply] A name written before a value as a tag is
    /// applied (`Mut x`) that no union in scope declares.
    union_tag_apply_not_a_tag = "union-tag-apply:not-a-tag" (name: &str) => format!(
        "`{name}` is not a tag, so it cannot be applied to the value after it"
    );
    /// A re-typing to a bare type variable.
    qual_retype_type_variable_target = "qual-retype:type-variable-target" (to: &dyn std::fmt::Display) => format!(
        "`::` cannot convert to `{to}`: a type variable says nothing of the arms it holds; \
         write the type it is here"
    );
    /// A re-typing that leaves arms of the value with no home in the target.
    qual_retype_missing_arms = "qual-retype:missing-arms" (from: &dyn std::fmt::Display, to: &dyn std::fmt::Display, arms: &dyn std::fmt::Display) => format!(
        "`{from}` cannot be converted to `{to}`: {arms} would have no arm to enter; narrow the \
         value first (`if x !is ... {{ ... }}`) or add the arms"
    );
    /// A re-typing of a container to other element types.
    qual_retype_container = "qual-retype:container" (from: &dyn std::fmt::Display, to: &dyn std::fmt::Display) => format!(
        "`::` does not convert a container: `{from}` to `{to}` converts each element, which \
         `map` does (`xs.map((x) -> x :: T)`, with the element type written)"
    );
    /// A re-typing of a union of places.
    qual_retype_place_union = "qual-retype:place-union" (from: &dyn std::fmt::Display) => format!(
        "`{from}` holds `Mut` or borrowed arms, which a conversion would copy: narrow it to \
         one arm first"
    );
    /// A re-typing to a type the value has no conversion to.
    qual_retype_no_conversion = "qual-retype:no-conversion" (from: &dyn std::fmt::Display, to: &dyn std::fmt::Display) => format!(
        "there is no conversion from `{from}` to `{to}`: `::` widens a union, collapses one \
         into a type every arm fits, or puts a value into a union it fits"
    );

    // [qual-no-dup]
    /// A qualifier applied twice in one type.
    qual_no_dup_applied_twice = "qual-no-dup:applied-twice" (qualifier: &dyn std::fmt::Display) => format!(
        "qualifier `{qualifier}` is applied more than once"
    );

    // [qual-of]
    /// A qualifier whose `for` type does not fit.
    qual_of_does_not_apply = "qual-of:does-not-apply" (qualifier: &dyn std::fmt::Display, base: &dyn std::fmt::Display) => format!(
        "qualifier `{qualifier}` does not apply to `{base}`"
    );
    /// A qualifier of a union type.
    qual_of_union_subject = "qual-of:union-subject" () =>
        "a qualifier cannot apply to a union type; qualify the arms instead";
    /// A qualifier of a tuple type.
    qual_of_tuple_subject = "qual-of:tuple-subject" () =>
        "a qualifier cannot apply to a tuple type; qualify the parts instead";

    // [qual-predicate]
    /// A `qualifies` that does not take exactly one parameter.
    qual_predicate_param_count = "qual-predicate:param-count" () =>
        "`qualifies` must take exactly one parameter (the candidate value)";
    /// A `qualifies` whose parameter does not accept the `for` type.
    qual_predicate_param_type = "qual-predicate:param-type" (of_ty: &dyn std::fmt::Display) => format!(
        "`qualifies` must accept a `{of_ty}` parameter"
    );
    /// A `qualifies` that does not return `Bool`.
    qual_predicate_return_type = "qual-predicate:return-type" () =>
        "`qualifies` must return `Bool`";
    /// A `qualifies` with a deduction clause.
    qual_predicate_deductions = "qual-predicate:deductions" () =>
        "`qualifies` does not support deductions (it never moves the value)";

    // [qual-preserve]
    /// A `preserve` entry naming no parameter.
    qual_preserve_not_a_param = "qual-preserve:not-a-param" (name: &dyn std::fmt::Display) => format!(
        "`{name}` names no parameter"
    );
    /// A call that may invalidate a claim the fn promises to preserve.
    qual_preserve_call_invalidates = "qual-preserve:call-invalidates" (q: &dyn std::fmt::Display, name: &dyn std::fmt::Display) => format!(
        "this call may invalidate `{q}` claims about `{name}`, which the enclosing \
         function promises to preserve: only calls that themselves preserve `{q}` may \
         take `{name}` as `Mut`"
    );

    // [qual-refn]
    /// `preserve` on a bodiless declaration.
    qual_refn_bodiless_preserve = "qual-refn:bodiless-preserve" () =>
        "a bodiless declaration cannot promise `preserve`: there is nothing to check it \
         against — the qualifier's owner writes a `refn` instead";

    // [qual-refn-scope]
    /// A qualifier body with members that need a `qualifies`.
    qual_refn_scope_no_qualifies = "qual-refn-scope:no-qualifies" (qualifier: &dyn std::fmt::Display) => format!(
        "qualifier `{qualifier}` has a body but no `qualifies`: a body may hold \
         a `qualifies` (which makes the claim testable), \
         refinements, or both — this one holds members that need a \
         `qualifies` beside them"
    );

    // [qual-imply]
    /// A qualifier implying itself through its `for` types.
    qual_imply_cycle = "qual-imply:cycle" (name: &dyn std::fmt::Display, implied: &dyn std::fmt::Display) => format!(
        "`{name}` implies `{implied}`, which implies `{name}` again: implication runs one \
         way, so one of the two `for` types must not name the other"
    );
    /// An implication across the state and provenance families.
    qual_imply_family = "qual-imply:family" (name: &dyn std::fmt::Display, kind: &dyn std::fmt::Display, implied: &dyn std::fmt::Display, other: &dyn std::fmt::Display) => format!(
        "`{name}` is a {kind} qualifier and cannot imply the {other} qualifier `{implied}`: \
         a claim about contents cannot say where a value came from, and a claim about \
         where it came from cannot say what it holds"
    );

    // [qual-subject]
    /// A provenance qualifier with a body.
    qual_subject_provenance_body = "qual-subject:provenance-body" (qualifier: &dyn std::fmt::Display) => format!(
        "provenance qualifier `{qualifier}` cannot have a body: provenance is not \
         testable at runtime (no `qualifies`) and describes the handle, not its contents \
         (no field overrides) — values gain it from constructor functions"
    );

    // [qual-value-arg]
    /// Type arguments to a qualifier that declares no type parameters.
    qual_value_arg_no_type_args = "qual-value-arg:no-type-args" (name: &dyn std::fmt::Display) => format!(
        "`{name}` takes no type arguments"
    );
    /// A partial list of type arguments.
    qual_value_arg_partial_type_args = "qual-value-arg:partial-type-args" (type_arity: &dyn std::fmt::Display) => format!(
        "type arguments are all-or-none: this declaration has {type_arity} type \
         parameter(s), so write all of them or none (value arguments go in the `(…)` \
         block)"
    );
    /// A type written with the wrong number of type arguments.
    qual_value_arg_type_arg_count = "qual-value-arg:type-arg-count" (name: &dyn std::fmt::Display, expected: &dyn std::fmt::Display, found: &dyn std::fmt::Display) => format!(
        "`{name}` takes {expected} type argument(s), found {found}: write all of them \
         (`{name}<...>`) — unlike a struct literal's fields, a type position like this \
         has no values to infer a missing one from"
    );

    // [qual-whynot]
    /// A `whynot?` that binds a name.
    qual_whynot_binding = "qual-whynot:binding" () =>
        "`whynot?` answers a message, and binds nothing: drop the name";
    /// A `whynot?` of a qualifier that tests a union's arm.
    qual_whynot_union_test = "qual-whynot:union-test" () =>
        "`whynot?` explains a predicate qualifier's test, and this one tests which arm a \
         union holds: write `x is T` as a condition";
    /// An `@whynot` anywhere but on a qualifier's `fn qualifies` (a warning).
    qual_whynot_misplaced_tag = "qual-whynot:misplaced-tag" () =>
        "`@whynot` says why a value fails a predicate qualifier: it belongs on the \
         qualifier's `fn qualifies`";
    /// A `whynot` fn in a qualifier.
    qual_whynot_on_fn = "qual-whynot:on-fn" (qualifier: &dyn std::fmt::Display) => format!(
        "a qualifier says why a value fails it in a doc tag, not a fn: write `// @whynot \
         …` above `{qualifier}.qualifies`, with `[name]` for its parameters"
    );
    /// An `@whynot` slot whose parameter type cannot be shown.
    qual_whynot_slot_type = "qual-whynot:slot-type" (name: &dyn std::fmt::Display, ty: &dyn std::fmt::Display) => format!(
        "`@whynot` shows `[{name}]`, a `{ty}`: a slot shown in the message is an `Int`, \
         `Long`, `Double`, `Bool`, `Char` or `Str`"
    );
    /// An `@whynot` slot naming no parameter of `qualifies`.
    qual_whynot_unknown_slot = "qual-whynot:unknown-slot" (name: &dyn std::fmt::Display, qualifier: &dyn std::fmt::Display, names: &dyn std::fmt::Display) => format!(
        "`@whynot` shows `[{name}]`, which is not a parameter of `{qualifier}.qualifies`: \
         write one of {names} (`[[` is a literal `[`)"
    );
    /// A direct call of a `qualifies` that takes implicits.
    qual_whynot_call_implicits = "qual-whynot:call-implicits" (qualifier: &dyn std::fmt::Display, member: &dyn std::fmt::Display) => format!(
        "`{qualifier}.{member}` takes implicit parameters, which a direct call does not \
         fill: test with `is`"
    );
    /// A direct call of a `qualifies` with the wrong number of arguments.
    qual_whynot_call_arg_count = "qual-whynot:call-arg-count" (qualifier: &dyn std::fmt::Display, member: &dyn std::fmt::Display, expected: &dyn std::fmt::Display, found: &dyn std::fmt::Display) => format!(
        "`{qualifier}.{member}` takes {expected} argument(s) — the subject, then one per \
         slot — found {found}"
    );
    /// A direct call of a `qualifies` with an argument of the wrong type.
    qual_whynot_call_arg_mismatch = "qual-whynot:call-arg-mismatch" (qualifier: &dyn std::fmt::Display, member: &dyn std::fmt::Display, want: &dyn std::fmt::Display, got: &dyn std::fmt::Display) => format!(
        "`{qualifier}.{member}` expects `{want}`, found `{got}`"
    );

    // [proj-anchor]
    /// An `in …` parameter naming no other parameter.
    proj_anchor_not_a_param = "proj-anchor:not-a-param" (source: &dyn std::fmt::Display) => format!(
        "`in {source}` names no other parameter of this function: a projection \
         parameter names the container parameter it is a place in"
    );
    /// An argument for an anchored `in …` parameter that is not a projection into its container.
    // [proj-independent]
    /// An argument rooted in a value another parameter of the same call
    /// takes mutably, or consumes, where no anchor says they may share it.
    proj_independent_shared = "proj-independent:shared" (root: &dyn std::fmt::Display, param: &dyn std::fmt::Display, how: &dyn std::fmt::Display) => format!(
        "this argument is rooted in `{root}`, which `{param}` {how} in the same call: \
         the callee's parameters are independent, so it may change `{param}` and then read \
         this one. Pass `copy(...)`, compute it in a statement of its own, or anchor the \
         parameter in `{param}` (`… in {param}`) if the callee means to share it"
    );

    proj_independent_two_views = "proj-independent:two-views" (root: &dyn std::fmt::Display, param: &dyn std::fmt::Display) => format!(
        "this argument is a view of `{root}`, and so is the one `{param}` takes in the same \
         call, and one of them can write `{root}`: two views of one root meet in one call only \
         through parameters anchored in that root, so the callee knows they may overlap. Anchor \
         both parameters in a parameter taking `{root}` (`fn f(c: Mut C, a: View(c), b: View(c))`), \
         or pass them to separate calls (where `Disjoint` proves them apart)"
    );

    proj_anchor_not_a_handle = "proj-anchor:not-a-handle" () =>
        "this argument must be a projection into the container passed for its `in …` \
         parameter: the callee reads and writes it at a place in that container. Get it \
         from that container with its locator (`get(…)`)";

    // [proj-handle]
    /// A projection that is not a position where a function value writes through it.
    proj_handle_plain_projection = "proj-handle:plain-projection" (t: &dyn std::fmt::Display) => format!(
        "this argument is a projection with no known place (`{t}`), and the function value \
         writes through it: only a place, or a locator's result (a function declared \
         `-> Mut … in c` whose body answers a place), may be written through. Get it \
         with the container's locator (`get(…)`), or pass `copy(...)` for a value of your own"
    );
    /// A writable result built from a function that answers a borrow.
    proj_handle_from_reader = "proj-handle:from-reader" (name: &dyn std::fmt::Display) => format!(
        "a writable projection cannot come from a reader: `{name}` answers a borrow with \
         no known place, and a place is never recovered from a borrow. Declare `{name}` to \
         return a writable projection `-> Mut … in c` (a locator), or return a place — a field path, a \
         search loop's element, or a locator's result"
    );
    /// A read-only projection passed where the callee mutates.
    proj_handle_read_only_projection = "proj-handle:read-only-projection" (what: &dyn std::fmt::Display, arg_shown: &dyn std::fmt::Display, callee: &dyn std::fmt::Display, pname: &dyn std::fmt::Display) => format!(
        "{what} is a read-only projection (`{arg_shown}`), and `{callee}` mutates \
         `{pname}` — a writable projection needs a `Mut` element type (`List<Mut T>`). Use \
         `copy(...)` for a value of your own"
    );
    /// A projection that is not a position passed where the callee mutates.
    proj_handle_plain_projection_mutated = "proj-handle:plain-projection-mutated" (what: &dyn std::fmt::Display, arg_shown: &dyn std::fmt::Display, callee: &dyn std::fmt::Display, pname: &dyn std::fmt::Display) => format!(
        "{what} is a projection with no known place (`{arg_shown}`), and `{callee}` \
         mutates `{pname}`: only a place, or a locator's result (a function declared \
         `-> Mut … in c` whose body answers a place), may be written through. Get it \
         with the container's locator (`get(…)`), or pass `copy(...)` for a value of your own"
    );
    /// [proj-root-slot] A `root = x` override whose value is not a local or
    /// a parameter.
    proj_root_slot_override_not_a_root = "proj-root-slot:override-not-a-root" (slot: &dyn std::fmt::Display) => format!(
        "`{slot} = …` names the root the slot `?{slot}` is bound to, so its value must be a \
         local or a parameter, the value the projections are in: name it, or leave the \
         override off to have the slot bound from the arguments"
    );
    /// [proj-root-slot] A `root = x` override that misses a root the
    /// arguments bound.
    proj_root_slot_override_disagrees = "proj-root-slot:override-disagrees" (slot: &dyn std::fmt::Display, written: &dyn std::fmt::Display, stray: &dyn std::fmt::Display) => format!(
        "`{slot} = {written}` binds the slot `?{slot}` to `{written}`, but an argument here is \
         {stray}: a written root is checked against the arguments, not assumed. Name \
         the root the arguments are in, or leave the override off"
    );
    /// [proj-root-slot] A value stored into a list of positions that is not
    /// a place in the list's container (the owner rule).
    proj_handle_foreign_place = "proj-handle:foreign-place" (what: &dyn std::fmt::Display, arg_shown: &dyn std::fmt::Display, callee: &dyn std::fmt::Display, own: &dyn std::fmt::Display, theirs: &dyn std::fmt::Display) => format!(
        "{what} (`{arg_shown}`) holds places in {own} only, and `{callee}` would store a \
         place in {theirs} into it: a list of positions keeps positions in its own \
         container. Store an element of {own}, or `copy(…)` the values into a list of \
         your own"
    );
    /// [proj-root-slot] An owned value stored into a list of positions.
    proj_handle_owned_in_positions = "proj-handle:owned-in-positions" (slot: &dyn std::fmt::Display, value_ty: &dyn std::fmt::Display) => format!(
        "an owned `{value_ty}` cannot be stored as a `{slot}`: a list of positions \
         holds places in its container, and this value is in none (binding it with \
         `let` does not put it there). Add it to the container itself, or `copy(…)` the \
         values into a list with an owned element type"
    );
    /// A writable-projection annotation over a value that has no place.
    proj_handle_annotation_not_ref = "proj-handle:annotation-not-ref" (ann: &dyn std::fmt::Display, value_ty: &dyn std::fmt::Display) => format!(
        "the annotation is `{ann}`, and the value has no place to write through \
         (`{value_ty}`): an annotation only checks what the value is, so this binding would \
         be a copy. Get a writable projection from the container's locator (`get(…)`), or \
         annotate the value's own type"
    );
    /// A field written through a projection that is read-only.
    proj_readonly_field_write = "proj-readonly:field-write" (field: &dyn std::fmt::Display, ty: &dyn std::fmt::Display) => format!(
        "cannot assign to field `{field}` through `{ty}`: this projection is read-only. If \
         the container's elements are meant to change in place, declare its element type \
         `Mut` (`List<Mut T>`); for a value of your own, `copy(…)` it"
    );
    /// [proj-handle] A field written through a projection that may be
    /// in any of several containers.
    proj_handle_several_roots = "proj-handle:several-roots" (field: &dyn std::fmt::Display, ty: &dyn std::fmt::Display) => format!(
        "cannot assign to field `{field}` through `{ty}`: this value may live in any of \
         these containers, so the write would need to hold all of them for as long as the \
         value lives, and a mere read of one would have to end it. Write through an \
         element of one container (`get(…)` on it), or `copy(…)` the value for one of \
         your own"
    );
    /// A field written through a `Mut … in _` that has no known place.
    proj_handle_no_place_write = "proj-handle:no-place-write" (field: &dyn std::fmt::Display, ty: &dyn std::fmt::Display) => format!(
        "cannot assign to field `{field}` through `{ty}`: this projection has no known \
         place (it came from an iterator, a lambda, or a host reader), so it can only be \
         read, whatever its `Mut` says. Get the element from its container's locator \
         (`get(…)`, or a function declared `-> Mut … in c` whose body answers a place), \
         or `copy(…)` it for a value of your own"
    );

    /// A field written through a position over a union element, narrowed.
    proj_handle_narrowed_union_write = "proj-handle:narrowed-union-write" (what: &dyn std::fmt::Display, ty: &dyn std::fmt::Display) => format!(
        "cannot write through {what} here: the value is a projection of a union \
         element (`{ty}`) narrowed to one arm, and writing through a narrowed union \
         projection is not supported yet. Replace the element (`replace`), or copy it, \
         change the copy and put it back"
    );

    // [proj-local]
    /// A root written in a local's annotation that names no local or
    /// parameter in scope (`let s: Str in o = …` with no `o`).
    proj_local_unknown_root = "proj-local:unknown-root" (name: &dyn std::fmt::Display) => format!(
        "`{name}` names no local or parameter here, so it cannot be a root: a written root \
         names the place the value is in"
    );
    /// A local whose written root is not where its value is.
    proj_local_root_mismatch = "proj-local:root-mismatch" (written: &dyn std::fmt::Display, actual: &dyn std::fmt::Display) => format!(
        "the annotation says this projects `{written}`, and the value is {actual}: a \
         written root is checked, not assumed. Name the value it is in, or leave the \
         annotation off to have the type inferred"
    );
    /// [proj-local] A written root that does not contain where the value is
    /// (the value's type says it), with the annotations that would.
    proj_local_root_outside = "proj-local:root-outside" (written: &dyn std::fmt::Display, value_ty: &dyn std::fmt::Display, actual: &dyn std::fmt::Display, fits: &dyn std::fmt::Display) => format!(
        "the annotation says this is in `{written}`, and the value, `{value_ty}`, is in `{actual}`: a \
         written root may name a wider place than the value's (a field's owner), never another \
         one. Write {fits}, or leave the annotation off to have the type inferred"
    );
    /// An owned annotation over a projection.
    proj_local_owned_annotation = "proj-local:owned-annotation" (ann: &dyn std::fmt::Display, value_ty: &dyn std::fmt::Display) => format!(
        "the annotation is an owned `{ann}`, and the value is a projection (`{value_ty}`): a \
         projection never silently becomes an owned value. Write `copy(…)` for a value of \
         your own, or annotate it with its roots, `{value_ty}`"
    );

    // [let-in-roots]
    /// `let x: in r` over a value with several root positions, or a chain.
    let_in_roots_several = "let-in-roots:several" (value_ty: &dyn std::fmt::Display, what: &str) => format!(
        "an annotation naming only roots re-roots the value's one root position, and `{value_ty}` \
         has {what}: write its full type with the roots you mean"
    );
    /// `let x: in r` over a value that holds no place.
    let_in_roots_none = "let-in-roots:none" (value_ty: &dyn std::fmt::Display) => format!(
        "`{value_ty}` holds no place, so there is no root to re-root: the local owns its value. \
         Leave the annotation off, or write its type"
    );
    /// `let x: in a & b`: a chain written where one link is re-rooted.
    let_in_roots_chain = "let-in-roots:chain" () =>
        "an annotation naming only roots names one link (`in a` or `in (a | b)`): a chain \
         (`in a & b`) needs the full type, `T in a & b`";
    /// `let (a, b): in r` or `let { a }: in r`.
    let_in_roots_pattern = "let-in-roots:pattern" () =>
        "an annotation naming only roots is for a `let` or `const` of one name: re-rooting a \
         destructured value would re-root every name it binds. Write the full type";

    // [runtime-layers]
    /// The runtime's core importing one of its services.
    runtime_layers_core_imports_service = "runtime-layers:core-imports-service" (service: &dyn std::fmt::Display) => format!(
        "the runtime's core may not import its service `{service}`: services are built on \
         the core, which never calls them"
    );

    // [seq-lazy]
    /// A stored iterator callback capturing mutable data.
    seq_lazy_mutable_capture = "seq-lazy:mutable-capture" (what: &dyn std::fmt::Display, captured: &dyn std::fmt::Display, param_name: &dyn std::fmt::Display, fn_name: &dyn std::fmt::Display) => format!(
        "this lambda {what} `{captured}`, and it is the `{param_name}` callback of the \
         iterator function `{fn_name}`: a producer's callback runs once per element in \
         *every* pass, so what the capture accumulates would depend on how often the \
         producer was consumed. Capture an immutable snapshot instead (bind \
         `copy({captured})` to a local at a non-`Mut` type *before* the lambda), or pass \
         the state in and yield it back"
    );

    // [struct-decl]
    /// A struct literal field value that does not fit the field.
    struct_decl_field_mismatch = "struct-decl:field-mismatch" (field: &dyn std::fmt::Display, fty: &dyn std::fmt::Display, vty: &dyn std::fmt::Display) => format!(
        "field `{field}` expects `{fty}`, found `{vty}`"
    );

    // [comptime-list-for]
    /// A `[for …]` head in a list position, written without the `...`.
    comptime_list_for_needs_spread = "comptime-list-for:needs-spread" () =>
        "a `[for …]` that fills a list (a call's arguments, a struct literal's entries) is written `[...for …]`: it contributes entries, as a `...` spread does, rather than repeating statements";

    // [expr-as-qual]
    /// A binding after `as!`/`as?`'s qualifier.
    expr_as_qual_binding = "expr-as-qual:binding" () =>
        "`as!` and `as?` give the value a qualifier and name nothing: drop the name";

    // [struct-defaults]
    /// A struct literal missing a field that has no default.
    struct_defaults_missing_field = "struct-defaults:missing-field" (field: &dyn std::fmt::Display, name: &dyn std::fmt::Display) => format!(
        "missing field `{field}` in `{name}` literal"
    );

    // [struct-field-canbe-mut]
    /// `canbe Mut` on a handler's state field.
    struct_field_canbe_mut_handler_state = "struct-field-canbe-mut:handler-state" () =>
        "`canbe Mut` is for a struct's fields; a handler's state is mutable already, so \
         write `Mut` or nothing";
    /// `canbe Mut` on a field of a struct that is not `canbe Mut`.
    struct_field_canbe_mut_struct_not_canbe_mut = "struct-field-canbe-mut:struct-not-canbe-mut" (field: &dyn std::fmt::Display, name: &dyn std::fmt::Display) => format!(
        "field `{field}` says `canbe Mut`, but struct `{name}` does not: a `{name}` value \
         is never `Mut`, so the field never would be; declare `struct {name} canbe Mut`"
    );
    /// `canbe Mut` on a field that is `Mut` already.
    struct_field_canbe_mut_already_mut = "struct-field-canbe-mut:already-mut" (field: &dyn std::fmt::Display) => format!(
        "field `{field}` is already `Mut`; `canbe Mut` gives a field `Mut` only when the \
         struct value has it, so write one or the other"
    );
    /// `canbe Mut` on a field of a type that does not opt into `Mut`.
    struct_field_canbe_mut_not_applicable = "struct-field-canbe-mut:not-applicable" (ty: &dyn std::fmt::Display) => format!(
        "`canbe Mut` does not apply to `{ty}` (its declaration does not say `canbe Mut`)"
    );
    /// A `Mut` literal taking a `canbe Mut` field from a plain spread.
    struct_field_canbe_mut_plain_spread = "struct-field-canbe-mut:plain-spread" (name: &dyn std::fmt::Display, field: &dyn std::fmt::Display, sty: &dyn std::fmt::Display) => format!(
        "a `Mut {name}` literal cannot take field `{field}` (`canbe Mut`) from a plain \
         `{sty}`: it would make the field mutable where the plain value is not; spread a \
         `Mut` value, or give `{field}` here"
    );
    /// A `Mut` literal leaving a `canbe Mut` field to its default.
    struct_field_canbe_mut_default_not_mut = "struct-field-canbe-mut:default-not-mut" (name: &dyn std::fmt::Display, field: &dyn std::fmt::Display) => format!(
        "a `Mut {name}` literal must give field `{field}`: its default is a plain value \
         and the field is `canbe Mut`"
    );

    // [struct-field-resolve]
    /// A field read naming no field of the struct.
    struct_field_resolve_no_field = "struct-field-resolve:no-field" (name: &dyn std::fmt::Display, field: &dyn std::fmt::Display) => format!(
        "struct `{name}` has no field `{field}`"
    );
    /// A field read on a value of a type parameter.
    struct_field_resolve_type_param = "struct-field-resolve:type-param" (name: &dyn std::fmt::Display, field: &dyn std::fmt::Display) => format!(
        "`{name}` is a type parameter, so nothing is known about its values: it has no \
         field `{field}`. Take the concrete type as a parameter instead"
    );
    /// A field read on a value that is not a struct.
    struct_field_resolve_not_a_struct = "struct-field-resolve:not-a-struct" (other: &dyn std::fmt::Display, field: &dyn std::fmt::Display) => format!(
        "`{other}` has no field `{field}`: only structs have fields, and a \
         target-language member needs an accessor fn"
    );
    /// A struct literal naming no field of the struct.
    struct_field_resolve_literal_no_field = "struct-field-resolve:literal-no-field" (name: &dyn std::fmt::Display, field: &dyn std::fmt::Display) => format!(
        "struct `{name}` has no field `{field}`"
    );

    // [struct-mut]
    /// `Mut` on a type that does not opt into it.
    struct_mut_not_canbe_mut = "struct-mut:not-canbe-mut" (base: &dyn std::fmt::Display) => format!(
        "`Mut` does not apply to `{base}` (its declaration does not say `canbe Mut`)"
    );
    /// A field assignment on a value that is not `Mut`.
    struct_mut_immutable_field_assign = "struct-mut:immutable-field-assign" (field: &dyn std::fmt::Display, base_ty: &dyn std::fmt::Display) => format!(
        "cannot assign to field `{field}` of an immutable `{base_ty}` value: only \
         `Mut`-qualified values may have fields assigned"
    );

    // [struct-opaque]
    /// An opaque struct opened outside its module.
    struct_opaque_outside_module = "struct-opaque:outside-module" (shown: &dyn std::fmt::Display, module: &dyn std::fmt::Display, what: &dyn std::fmt::Display, pointer: &dyn std::fmt::Display) => format!(
        "`{shown}` is opaque outside `{module}`, so {what} is not allowed here{pointer}"
    );

    // [task-effects]
    /// A task effect several instances in scope could supply.
    task_effects_ambiguous = "task-effects:ambiguous" (target: &dyn std::fmt::Display, want: &dyn std::fmt::Display, instances: &dyn std::fmt::Display) => format!(
        "`send fn {target}` performs `{want}`, and this scope has several instances the \
         task could inherit ({instances}): the mint carries one, so bind only the \
         instance this task means"
    );
    /// A task effect with no handler in scope.
    task_effects_missing = "task-effects:missing" (target: &dyn std::fmt::Display, want: &dyn std::fmt::Display) => format!(
        "`send fn {target}` performs `{want}`, which a task inherits from the frame that \
         mints it — and this scope has no handler for it. Bind one before the mint, or \
         declare `{want}` here so it is supplied from further out"
    );

    // [task-mint]
    /// A mint of a `send fn` several overloads could be.
    task_mint_ambiguous_send = "task-mint:ambiguous-send" (form: &dyn std::fmt::Display, member: &dyn std::fmt::Display, captures: &dyn std::fmt::Display, remedy: &dyn std::fmt::Display) => format!(
        "`{form}` cannot tell which `send fn {member}` it means: several take the \
         captures ({captures}) and none is more specific. Name the one you mean — \
         {remedy} — or give one its own name"
    );
    /// `replyto!` of a free `send fn`.
    task_mint_gated_free_send = "task-mint:gated-free-send" (member: &dyn std::fmt::Display) => format!(
        "`replyto!` gates the minting actor's mailbox until the answer arrives, and \
         `{member}` is a free `send fn` — a task has no mailbox to gate. Use a bare \
         `replyto`"
    );
    /// A mint targeting a plain `fn`.
    task_mint_plain_fn_target = "task-mint:plain-fn-target" (member: &dyn std::fmt::Display, form: &dyn std::fmt::Display) => format!(
        "`{member}` is a plain `fn`, so `{form}` cannot target it: a free function minted \
         this way runs as a detached task, which needs `send fn {member}(...)` instead \
         of `fn {member}(...)`"
    );

    // [throw]
    /// A handler of `Throw`.
    throw_no_handlers = "throw:no-handlers" (throw_effect: &dyn std::fmt::Display) => format!(
        "`{throw_effect}` has no handlers: a throw is delimited by a `try {{ ... }}` \
         block, not handled"
    );
    /// A throw nothing receives.
    throw_no_receiver = "throw:no-receiver" (throw_effect: &dyn std::fmt::Display, message: &dyn std::fmt::Display) => format!(
        "nothing here can receive a throw: wrap the call in a `try {{ ... }}` block, or \
         declare `[{throw_effect}<{message}>]` in this function's effect list to pass it \
         on"
    );
    /// `throw` with other than one argument.
    throw_argument_count = "throw:argument-count" (member: &dyn std::fmt::Display) => format!(
        "`{member}` takes the throw message as its only argument"
    );

    // [throw-row]
    /// Two `Throw` entries in one effect list.
    throw_row_two_entries = "throw-row:two-entries" (first: &dyn std::fmt::Display, second: &dyn std::fmt::Display, merged: &dyn std::fmt::Display) => format!(
        "an effect list declares one `Throw`, and this one has `{first}` and `{second}`: write the \
         merged row, `[Throw<{merged}>]`"
    );
    /// `Throw<>`: a throw with no message types.
    throw_row_empty = "throw-row:empty" (throw_effect: &dyn std::fmt::Display) => format!(
        "`{throw_effect}<>` throws nothing: a function that throws nothing declares no `{throw_effect}`"
    );

    /// A set of thrown types that is no free union (a member that is no struct or named union).
    throw_row_no_free_union = "throw-row:no-free-union" (set: &dyn std::fmt::Display, member: &dyn std::fmt::Display) => format!(
        "`{set}` is no set of thrown members, since `{member}` is not a struct or a named union: \
         declare a named union (`type Failure = {set}`) and write `Throw<Failure>`"
    );

    // [throw-not-main]
    /// `main` declaring `Throw`.
    /// [main-effects] An entry point that declares an effect.
    main_effects_declared = "main-effects:declared" (effect: &dyn std::fmt::Display) => format!(
        "`main` cannot declare `{effect}`: nothing calls `main`, so nothing can hand it a handler \
         — declare `[use]` and register a handler of `{effect}` inside it (`use H()`)"
    );
    throw_not_main_declared = "throw-not-main:declared" (throw_effect: &dyn std::fmt::Display) => format!(
        "`main` cannot declare `{throw_effect}`: there is no caller to receive the throw \
         — delimit it inside `main` with a `try {{ ... }}` block instead"
    );

    // [throw-try]
    /// A throw whose message the receiving throw does not carry.
    throw_try_message_mismatch = "throw-try:message-mismatch" (message: &dyn std::fmt::Display, target: &dyn std::fmt::Display) => format!(
        "this throw carries a `{message}` message, but the throw it lands in carries \
         `{target}`"
    );
    /// A `try` block nothing in which can throw.
    throw_try_nothing_throws = "throw-try:nothing-throws" (throw_effect: &dyn std::fmt::Display) => format!(
        "nothing in this `try` block can throw, so it has no outcome to produce: drop the \
         `try`, or call something that declares `[{throw_effect}<M>]`"
    );
    /// A `try` body that throws types forming no free union (Q21).
    throw_try_no_free_union = "throw-try:no-free-union" (set: &dyn std::fmt::Display, why: &dyn std::fmt::Display) => format!(
        "this `try` body throws `{set}`, which is no set of thrown members, since {why}: declare a \
         named union (`type Failure = {set}`) and throw that"
    );
    /// A `try` whose `Result` type is not in scope.
    throw_try_result_missing = "throw-try:result-missing" (name: &dyn std::fmt::Display) => format!(
        "`try` gives a `{name}`, which is not in scope (is `std` on the source path?)"
    );

    // [type-literal]
    /// A literal arm beside its base type's arm (a warning).
    type_literal_subsumed = "type-literal:subsumed" (value: &dyn std::fmt::Display, base: &dyn std::fmt::Display) => format!(
        "`{value}` is subsumed by the `{base}` arm beside it, which already holds every \
         `{base}`; for the rest of a set of values, write `Other {base}`"
    );
    /// An `is` of a literal its subject can never be.
    type_literal_never_matches = "type-literal:never-matches" (repr: &dyn std::fmt::Display, lit: &dyn std::fmt::Display) => format!(
        "this check can never succeed: a `{repr}` is never `{lit}`"
    );
    /// A literal the expected literal union does not list.
    type_literal_not_listed = "type-literal:not-listed" (lit: &dyn std::fmt::Display, want: &dyn std::fmt::Display, listed: &dyn std::fmt::Display, hint: &dyn std::fmt::Display) => format!(
        "`{lit}` is not one of the values `{want}` lists ({listed}){hint}"
    );
    /// A plain value where a literal union is expected.
    type_literal_needs_narrowing = "type-literal:needs-narrowing" (base: &dyn std::fmt::Display, want: &dyn std::fmt::Display, listed: &dyn std::fmt::Display, hint: &dyn std::fmt::Display) => format!(
        "a `{base}` is not a `{want}`: narrow it to one of {listed} with `is` or `when` \
         first{hint}"
    );

    // [type-literal-qualified]
    /// A union listing one literal twice under different qualifiers.
    type_literal_qualified_listed_twice = "type-literal-qualified:listed-twice" (lit: &dyn std::fmt::Display, a: &dyn std::fmt::Display, b: &dyn std::fmt::Display) => format!(
        "this union lists `{lit}` twice, as `{a}` and as `{b}`: qualifiers erase, so a \
         value of `{lit}` cannot say which arm it is; list it once"
    );

    // [type-no-cycle]
    /// A struct that contains itself.
    type_no_cycle_contains_itself = "type-no-cycle:contains-itself" (start: &dyn std::fmt::Display, field: &dyn std::fmt::Display, via: &dyn std::fmt::Display) => format!(
        "`{start}` contains itself through field `{field}`{via}, so a value of it would \
         be infinitely large. Indirect through a container — `List<{start}>` holds any \
         number of them, including none, and is how a tree or a linked structure is \
         written"
    );

    // [type-union]
    /// `None` where the expected union has no `None` arm.
    type_union_none_not_arm = "type-union:none-not-arm" (expected: &dyn std::fmt::Display) => format!(
        "`None` is not an arm of `{expected}`"
    );
    /// A value several arms of the expected union accept.
    type_union_ambiguous_arm = "type-union:ambiguous-arm" (logical: &dyn std::fmt::Display, expected: &dyn std::fmt::Display, tags: &dyn std::fmt::Display) => {
        let tags = tags.to_string();
        if tags.is_empty() {
            format!("a value of type `{logical}` matches multiple arms of `{expected}`; qualify the value to disambiguate")
        } else {
            format!("a value of type `{logical}` matches multiple arms of `{expected}`: write the tag of the arm it goes into ({tags})")
        }
    };
    /// A value no arm of the expected union accepts.
    type_union_no_arm = "type-union:no-arm" (expected: &dyn std::fmt::Display, logical: &dyn std::fmt::Display, deduplicated: bool) => format!(
        "no arm of `{expected}` accepts a value of type `{logical}`{}",
        if deduplicated {
            "; a qualifier applied to a value that already carries it deduplicates, so bind \
             the inner union to an annotated local first (`let inner: A | B = ...`)"
        } else {
            ""
        }
    );
    /// A union that fits a parameter or a local that is no union only arm
    /// by arm.
    type_union_no_whole = "type-union:no-whole" (from: &dyn std::fmt::Display, to: &dyn std::fmt::Display, over: bool) => format!(
        "`{from}` fits `{to}` only arm by arm, and nothing here takes the union whole: \
         narrow it to an arm first (`is` / `when`){}",
        if over { ", or call once per arm with `over` (`f(x) over *`)" } else { "" }
    );

    // [type-widen]
    /// A union widened, given `None`, or narrowed into another union at a
    /// call's argument or an assignment to a local, without `::`.
    type_widen_explicit = "type-widen:explicit" (from: &dyn std::fmt::Display, to: &dyn std::fmt::Display, how: &str, link: bool) => format!(
        "`{from}` would be {how} `{to}` here, and a union changes into another union only \
         where the program says so: {}",
        if link {
            "a `?.` or `?>` link cannot convert what it keeps, so narrow first (`is` / `when`), \
             or write a function that takes the kept arms whole"
                .to_string()
        } else {
            format!("convert it with `::` (`f(x ::)`, `y = x ::`; `x :: {to}` where nothing is expected, an operand)")
        }
    );

    // [union-lift-needless]
    /// A bare `::` that converts nothing the program would not do by itself.
    union_lift_needless = "union-lift:needless" (from: &dyn std::fmt::Display, to: &dyn std::fmt::Display) => format!(
        "this `::` converts nothing: a `{from}` is taken as `{to}` here without it (a wrap into an \
         arm and a widening are implicit; `::` is for re-wrapping the arms of one declared union \
         as another's)"
    );

    // [union-join]
    /// Values joined (`if`, `when`, `?:`, a loop) whose types no declared union holds.
    union_join_none = "union-join:none" (arms: &str) => format!(
        "the values joined here have the types `{arms}`, and no union in scope holds them all: \
         write the type they join to (`let x: T = …`), or declare a union with these arms"
    );
    /// Values joined whose types several declared unions hold.
    union_join_ambiguous = "union-join:ambiguous" (arms: &str, names: &str) => format!(
        "the values joined here have the types `{arms}`, which `{names}` all hold: write the \
         type they join to (`let x: T = …`)"
    );

    // [union-arm-entry]
    /// A value several arms of the expected union accept, none of them the
    /// most specific (every other accepting arm a supertype of it).
    union_arm_entry_several = "union-arm-entry:several" (logical: &dyn std::fmt::Display, expected: &dyn std::fmt::Display, fitting: &dyn std::fmt::Display) => format!(
        "a value of type `{logical}` fits several arms of `{expected}` ({fitting}) and none of \
         them is the most specific; drop the qualifier that should not decide the arm first"
    );
    /// An arm of a union re-wrapped into another that no arm of the target
    /// accepts.
    union_arm_entry_no_arm = "union-arm-entry:no-arm" (arm: &dyn std::fmt::Display, from: &dyn std::fmt::Display, expected: &dyn std::fmt::Display, suggest: &str) => format!(
        "the `{arm}` arm of `{from}` has no arm of `{expected}` to go into{}",
        if suggest.is_empty() { String::new() } else { format!("; to keep it, convert to `{suggest}` (`:: {suggest}`)") }
    );
    /// Two arms of a union that share one runtime arm (literals and the
    /// arm of their base) entering different arms of the target.
    union_arm_entry_split = "union-arm-entry:split" (a: &dyn std::fmt::Display, b: &dyn std::fmt::Display, from: &dyn std::fmt::Display, expected: &dyn std::fmt::Display) => format!(
        "the `{a}` and `{b}` arms of `{from}` are one arm at run time but go into different \
         arms of `{expected}`; narrow the value first"
    );

    // [union-generic]
    /// A union parameter arm other than a bare type variable that fits several
    /// of the argument's arms, or two that fit one: `name` the callee, `arms`
    /// the parameter's arms (several: `both`), `fits` the argument's.
    union_generic_ambiguous = "union-generic:ambiguous" (name: &dyn std::fmt::Display, arms: &dyn std::fmt::Display, both: bool, fits: &dyn std::fmt::Display) => format!(
        "this call to `{name}` is ambiguous: {}, and an arm other than a bare type variable \
         takes exactly one of the argument's arms; write the type arguments (`{name}<…>(…)`), \
         or carve the union with `over`",
        if both { format!("its parameter's arms {arms} both fit {fits}") } else { format!("its parameter's arm {arms} fits {fits}") }
    );

    // [var-let-destructure]
    /// A tuple pattern of the wrong arity.
    var_let_destructure_arity = "var-let-destructure:arity" (count: &dyn std::fmt::Display, what: &dyn std::fmt::Display) => format!(
        "this pattern destructures a tuple of {count}, but {what}"
    );

    // [var-let-infer]
    /// A `let` value that does not fit its annotation.
    var_let_infer_annotation_mismatch = "var-let-infer:annotation-mismatch" (ann: &dyn std::fmt::Display, value_ty: &dyn std::fmt::Display, why: &dyn std::fmt::Display) => format!(
        "expected `{ann}`, found `{value_ty}`{why}"
    );

    // [var-no-shadow]
    /// A local that shadows another.
    var_no_shadow_already_declared = "var-no-shadow:already-declared" (name: &dyn std::fmt::Display) => format!(
        "`{name}` is already declared (shadowing is not allowed)"
    );

    // [var-discard]
    /// A deduction clause naming `_`, which binds no parameter.
    var_discard_deduction = "var-discard:deduction" () =>
        "a deduction cannot name `_`: a `_` parameter binds no name, and is always kept";

    // [var-no-widen]
    /// An assignment of a value that does not fit the variable's type.
    var_no_widen_assign_mismatch = "var-no-widen:assign-mismatch" (value_ty: &dyn std::fmt::Display, target_ty: &dyn std::fmt::Display) => format!(
        "cannot assign `{value_ty}` to `{target_ty}` (a variable's type can never widen)"
    );
    /// [type-union-open-never] An assignment of one arm of a union to a local that holds another.
    var_no_widen_open_arm = "var-no-widen:open-arm" (name: &str, value_ty: &dyn std::fmt::Display, target_ty: &dyn std::fmt::Display, full: &str) => format!(
        "cannot assign `{value_ty}` to `{name}`, which holds `{target_ty}` (a variable's type can never widen): \
         write the type where `{name}` is declared to hold either arm (`let {name}: {full} = ..`)"
    );
    /// [let-arm] `let Neg child = x` binds the payload of the one arm `x` holds: `x`'s type must be
    /// that arm (or a subset of only it).
    let_arm_not_the_arm = "let-arm:not-the-arm" (tag: &dyn std::fmt::Display, value_ty: &dyn std::fmt::Display) => format!(
        "`let {tag} …` needs a value that is the `{tag}` arm, and this one is `{value_ty}`: bind it in the test \
         (`if x is {tag} name {{ … }}`, or a `when` arm `is {tag} name`), or take a parameter written as the arm"
    );
    /// [binder-projection] A binder of a union's arm is a projection of the subject's payload and
    /// has no other position to move to: it is written through, never assigned whole.
    binder_projection_assigned_whole = "binder-projection:assigned-whole" (name: &dyn std::fmt::Display, subject: &dyn std::fmt::Display) => format!(
        "cannot assign to `{name}` as a whole: it is the payload of an arm of `{subject}`, so it can only \
         be written through (`{name}.field = …`); to replace what `{subject}` holds, assign `{subject}`"
    );
    /// [proj-local] An assignment refused to an unannotated local bound to
    /// a place (`let name = o.customer`): it is a view of the place.
    proj_local_place_bound = "proj-local:place-bound" (name: &dyn std::fmt::Display, place: &dyn std::fmt::Display, value_ty: &dyn std::fmt::Display, target_ty: &dyn std::fmt::Display, wider: &Option<String>, copy: bool) => {
        let lead = format!(
            "cannot assign `{value_ty}` to `{name}`, which is `{target_ty}`: `{name}` is bound to \
             the place `{place}`, so it is a view of it: it can hold only a `{target_ty}`"
        );
        let own = if copy { format!(". For a value of its own, bind `copy({place})`") } else { String::new() };
        match wider {
            Some(wider) => format!("{lead}{own}; to let it hold this too, write its type: `let {name}: {wider} = …`"),
            None => format!("{lead}{own}"),
        }
    };
    /// [var-local-widen] A writable container of views given wider roots
    /// by a value something else may hold: neither fresh nor a named place,
    /// or (`named`) a named place whose elements are handed out writable.
    var_local_widen_held_mut = "var-local-widen:held-mut" (value_ty: &dyn std::fmt::Display, target_ty: &dyn std::fmt::Display, read_only: &Option<String>, named: bool) => {
        let lead = if named {
            format!(
                "`{value_ty}` does not fit `{target_ty}`: its elements are handed out writable, so an \
                 element written through one of them in the wider roots would be read through this \
                 name as in its own; a container of writable elements takes wider roots only from a \
                 fresh value (a call's result or a struct literal, which nothing else holds)"
            )
        } else {
            format!(
                "`{value_ty}` does not fit `{target_ty}`: a writable container takes elements in wider \
                 roots only from a fresh value (a call's result or a struct literal, which nothing else \
                 holds) or from a named place, and this value is neither: something else may hold it, \
                 which would read an element written through the wider type as in its own roots"
            )
        };
        match read_only {
            Some(t) => format!("{lead}. A read-only type, `{t}`, takes it"),
            None => lead,
        }
    };
    /// [proj-local] An assignment to an unannotated local of a projection
    /// in a root its initializer did not name.
    var_no_widen_roots = "var-no-widen:roots" (name: &dyn std::fmt::Display, value_ty: &dyn std::fmt::Display, target_ty: &dyn std::fmt::Display, widened: &Option<String>, writable: &Option<String>) => {
        let lead = format!("cannot assign `{value_ty}` to `{name}`, which is `{target_ty}`: a local's type, roots included, is fixed by its initializer");
        match (widened, writable) {
            (Some(widened), Some(writable)) => format!(
                "{lead}. To let it take both, write its type with its roots: `let {name}: {widened} = …`, \
                 or, to write it too, `let {name}: {writable} = …`, which takes only fresh values (a \
                 call's result, a struct literal) and named places, which it then takes over"
            ),
            (Some(widened), None) => format!("{lead}. To let it take both, write its type with its roots: `let {name}: {widened} = …`"),
            (None, _) => format!(
                "{lead}, and no annotation written at its `let` takes both (a writable projection \
                 has one root, a writable container of views takes wider roots only from a fresh \
                 value, a root declared after the local is not in scope at its `let`, and a \
                 temporary, `f(…)` in `T in f(…)`, is a root no annotation can name). Bind the \
                 new value to a local of its own"
            ),
        }
    };

    // [var-unused]
    /// A local that is never used (a warning).
    var_unused_never_used = "var-unused:never-used" (name: &dyn std::fmt::Display) => format!(
        "`{name}` is never used; prefix it with `_` (`_{name}`) if that is deliberate"
    );

    // [waitfor-infer]
    /// A `waitfor` whose token nothing passes to a `Reply<T>` parameter.
    waitfor_infer_no_reply_param = "waitfor-infer:no-reply-param" (binding: &dyn std::fmt::Display, reply_type: &dyn std::fmt::Display) => format!(
        "cannot tell what `{binding}` waits for: nothing in the block passes it to a \
         `{reply_type}<T>` parameter. Write the type out (`waitfor {binding}: \
         {reply_type}<Int> {{ … }}`) or send the token somewhere"
    );
    /// A `waitfor` whose token several `Reply<T>` types could take.
    waitfor_infer_ambiguous = "waitfor-infer:ambiguous" (binding: &dyn std::fmt::Display, candidates: &dyn std::fmt::Display, first: &dyn std::fmt::Display) => format!(
        "`{binding}` could wait for any of {candidates}: write the type out (`waitfor \
         {binding}: {first} {{ … }}`)"
    );

    // [when-bind]
    /// A `when` binding whose check matches several types.
    when_bind_several_types = "when-bind:several-types" () =>
        "a `when` binding requires a check matching a single type";

    // [when-exhaustive]
    /// A `when` branch that matches no remaining arm.
    when_exhaustive_dead_branch = "when-exhaustive:dead-branch" () =>
        "this `when` branch matches no remaining union arm";
    /// A `when` that leaves union arms unhandled.
    when_exhaustive_missing_arms = "when-exhaustive:missing-arms" (plural: &dyn std::fmt::Display, missing: &dyn std::fmt::Display) => format!(
        "non-exhaustive `when`: unhandled union arm{plural} {missing}"
    );

    // [when-union-subject]
    /// A `when` subject that is not a plain variable.
    when_union_subject_not_a_variable = "when-union-subject:not-a-variable" () =>
        "`when` requires a plain variable as its subject (or the binding form `when name \
         = subject { … }`)";
    /// A `when` subject that is a claim about a union.
    when_union_subject_qualified_union = "when-union-subject:qualified-union" (subj_ty: &dyn std::fmt::Display, qual: &dyn std::fmt::Display, base: &dyn std::fmt::Display) => format!(
        "`when` requires a union-typed subject, and `{subj_ty}` is the claim `{qual}` \
         *about* a union: drop the claim first (`x ::= -{qual}`) and match the union \
         `{base}` it leaves"
    );

    // [when-proj-subject]
    /// A `when` subject that is a handle to a union, or a borrow carrying `Mut`.
    when_proj_subject_mutable = "when-proj-subject:mutable" (subj_ty: &dyn std::fmt::Display, base: &dyn std::fmt::Display) => format!(
        "`when` cannot match `{subj_ty}` arm by arm: a borrowed union is matched only \
         when it is a read-only borrow (`({base}) in _`), and narrowing a handle, or a \
         borrow that carries `Mut`, to its arms is not supported yet"
    );
    /// A `when` subject that is not a union.
    when_union_subject_not_a_union = "when-union-subject:not-a-union" (subj_ty: &dyn std::fmt::Display) => format!(
        "`when` requires a union-typed subject (found `{subj_ty}`)"
    );
    // ===== ir =====

    // [actor-self-send]
    /// The IR builder met a self-send selector used as a value.
    actor_self_send_lower_value = "actor-self-send:lower-value" (name: &dyn std::fmt::Display) => format!(
        "`{name}@self` as a value"
    );

    // [call-resolve]
    /// The IR builder met a call through a local it has no binding for.
    call_resolve_lower_unknown_local = "call-resolve:lower-unknown-local" (name: &dyn std::fmt::Display) => format!(
        "call through unknown local `{name}`"
    );

    // [comptime-inline]
    /// The IR builder met a comptime inline-for in a struct literal.
    comptime_inline_lower_unexpanded = "comptime-inline:lower-unexpanded" () =>
        "comptime inline-for survived expansion";

    // [effect-available]
    /// The IR builder found no instance in scope for an effect.
    effect_available_lower_no_instance = "effect-available:lower-no-instance" (want: &dyn std::fmt::Display) => format!(
        "no instance of `{want}` in scope"
    );

    // [effect-use]
    /// The IR builder met a `use` whose value is not a handler construction.
    effect_use_lower_not_construction = "effect-use:lower-not-construction" () =>
        "`use` of something that is not a handler construction";

    // [fate-derived-readonly]
    /// A move or mutation of a derived value whose binding stays borrow-mode.
    fate_derived_readonly_shares_fate = "fate-derived-readonly:shares-fate" (action: &dyn std::fmt::Display, name: &dyn std::fmt::Display, root: &dyn std::fmt::Display) => format!(
        "cannot {action} `{name}`: it was bound from `{root}` and shares \
         its fate, so it can only be read; use `copy` to make an \
         independent value (e.g. `copy({name})`, or bind it with \
         `copy(...)`)"
    );

    // [fate-move-mode]
    /// A use of a root a move-mode binding took; `at` names the binding (" at line 3"), or is empty.
    fate_move_mode_bound_away = "fate-move-mode:bound-away" (x: &dyn std::fmt::Display, binding: &dyn std::fmt::Display, at: &dyn std::fmt::Display) => format!(
        "`{x}` cannot be used here: `{binding}` was bound from it{at} and later moves the value, so the binding \
         took ownership; bind with `copy(...)` (e.g. `let {binding} = copy(...)`) to keep `{x}` usable, or \
         reassign it before use"
    );

    // [fate-partial-move]
    /// A use of a place overlapping one moved out; `at` names the move (" at line 3"), or is empty.
    fate_partial_move_overlapping_use = "fate-partial-move:overlapping-use" (place: &dyn std::fmt::Display, moved: &dyn std::fmt::Display, root: &dyn std::fmt::Display, at: &dyn std::fmt::Display) => format!(
        "`{place}` cannot be used here: `{moved}` was moved out of `{root}`{at}, and this reads the same data; \
         `copy` at the site that moved it to keep this readable"
    );
    /// A use of a view of a place whose immutable data was handed to a consuming position, which only a copy can take while the view lives; `at` names the move (" at line 3"), or is empty.
    fate_partial_move_viewed_copy = "fate-partial-move:viewed-copy" (subject: &dyn std::fmt::Display, place: &dyn std::fmt::Display, at: &dyn std::fmt::Display, remedy: &dyn std::fmt::Display) => format!(
        "{subject} `{place}`, which was moved{at} while it is still read, so the move would silently be a copy; \
         write the copy out ({remedy}) to keep reading it"
    );
    /// A use as a whole of a value something was moved out of; `at` names the move (" at line 3"), or is empty.
    fate_partial_move_whole_use = "fate-partial-move:whole-use" (root: &dyn std::fmt::Display, moved: &dyn std::fmt::Display, at: &dyn std::fmt::Display) => format!(
        "`{root}` cannot be used as a whole here: `{moved}` was moved out of it{at}, so part of the value is gone; \
         move the remaining parts individually, or `copy` at the site that moved `{moved}`"
    );

    // [fate-poison]
    /// A `for` whose next step would walk a place changed inside the loop; `at` names the change (" at line 3"), or is empty.
    fate_poison_loop_source = "fate-poison:loop-source" (root: &dyn std::fmt::Display, event: &dyn std::fmt::Display, at: &dyn std::fmt::Display) => format!(
        "this loop walks `{root}`, and `{root}` was {event}{at} inside it: the loop's next step would read `{root}` through a pass that \
         change ended; make the change after the loop, `break` right after it, or walk a `copy(...)`"
    );

    // [fate-held]
    /// A call through a handler a `use` bound, after a write to a place the handler holds; `at` names the event (" at line 3"), or is empty.
    fate_poison_handler = "fate-poison:handler" (root: &dyn std::fmt::Display, event: &dyn std::fmt::Display, at: &dyn std::fmt::Display) => format!(
        "this call reaches a handler that holds `{root}` (a value its `use` was built over, or one a member kept, reaches `{root}`), \
         and `{root}` was {event}{at} since; make the change after the handler's last call, or give the handler a `copy(...)`"
    );

    // [fate-poison]
    /// A use of a derived value whose root an event ended; `at` names the event (" at line 3"), or is empty.
    fate_poison_shared_root = "fate-poison:shared-root" (x: &dyn std::fmt::Display, root: &dyn std::fmt::Display, event: &dyn std::fmt::Display, at: &dyn std::fmt::Display) => format!(
        "`{x}` cannot be used here: it was bound from `{root}` and shares its fate, and `{root}` was {event}{at} \
         after the binding; bind it with `copy(...)` to keep an independent value, or reassign it before use"
    );

    // [flow-use-after-move]
    /// A use of a wholly moved value; `line` is the move's, when known.
    flow_use_after_move_consumed = "flow-use-after-move:consumed" (local: &dyn std::fmt::Display, line: Option<&dyn std::fmt::Display>) => match line {
        None => format!("`{local}` cannot be used here: it was consumed (moved) earlier; reassign it before use"),
        Some(line) => format!(
            "`{local}` cannot be used here: it was consumed (moved) at line {line}; reassign it before use, or `copy` it where it is moved"
        ),
    };
    /// An assignment into a place strictly inside one moved out; `at` names the move (" at line 3"), or is empty.
    flow_use_after_move_write_into_moved = "flow-use-after-move:write-into-moved" (place: &dyn std::fmt::Display, moved: &dyn std::fmt::Display, root: &dyn std::fmt::Display, at: &dyn std::fmt::Display) => format!(
        "`{place}` cannot be assigned here: `{moved}` was moved out of `{root}`{at}, and this writes into it; \
         assign `{moved}` as a whole to put it back, or `copy` at the site that moved it"
    );

    // [fn-effects]
    /// The IR builder cannot adapt a fn value to a fn type lacking an effect the fn needs.
    fn_effects_lower_adapter_effect = "fn-effects:lower-adapter-effect" (effect: &dyn std::fmt::Display) => format!(
        "a fn needs effect `{effect}`, which the fn type it is passed as does not declare"
    );

    // [fn-value]
    /// The IR builder met a scoped reference the checker resolved to nothing.
    fn_value_lower_scoped_reference = "fn-value:lower-scoped-reference" () =>
        "unresolved scoped reference";

    // [implicit-forward]
    /// The IR builder met a forwarded implicit that is not in scope.
    implicit_forward_lower_not_in_scope = "implicit-forward:lower-not-in-scope" (name: &dyn std::fmt::Display) => format!(
        "forwarded implicit `{name}` is not in scope"
    );

    // [interp-to-str]
    /// The IR builder found no text form for an interpolated value.
    interp_to_str_lower_no_to_str = "interp-to-str:lower-no-to-str" (ty: &dyn std::fmt::Display) => format!(
        "no `to_str` for `{ty}` in an interpolation"
    );

    // [ir-build]
    /// The IR builder met an identifier the checker resolved to nothing.
    ir_build_unresolved_identifier = "ir-build:unresolved-identifier" (name: &dyn std::fmt::Display) => format!(
        "unresolved identifier `{name}`"
    );

    // [ir-linear-check]
    /// A linear value still owed across a call that may throw; `arms` names its live linear arms (" (the `T` arm)"), or is empty.
    ir_linear_check_leak_across_throw = "ir-linear-check:leak-across-throw" (subject: &dyn std::fmt::Display, arms: &dyn std::fmt::Display) => format!(
        "{subject} still owns a linear value{arms} across a call that may throw: the code after it does not run on \
         the throw path, so release it before the call, or move it onward so the obligation travels with it"
    );
    /// A `for` that moves the elements out of a linear array.
    ir_linear_check_array_for = "ir-linear-check:array-for" (ty: &dyn std::fmt::Display) => format!(
        "a `for` cannot move the elements out of a linear array (`{ty}`): a loop can stop \
         early, and the elements it did not reach would be owed by nobody. Empty the \
         array whole — `drain(items, each)` hands every element to `each`, \
         `append(list, items)` moves them into a list — or loop over it to read only"
    );
    /// A linear value still owed when a path leaves; `arms` names its live linear arms (" (the `T` arm)"), or is empty.
    ir_linear_check_leak_at_exit = "ir-linear-check:leak-at-exit" (subject: &dyn std::fmt::Display, arms: &dyn std::fmt::Display) => format!(
        "{subject} still owns a linear value{arms} when the path leaves; move it onward (pass, return, or store it) \
         or discharge it"
    );

    // [iter-for]
    /// The IR builder met a `for` with no driving call recorded.
    iter_for_lower_no_call = "iter-for:lower-no-call" () =>
        "a `for` with no call recorded for its iterator";

    // [linear-obligation]
    /// An assignment over a local (or state field) that still owes a linear value.
    linear_obligation_assign_drops = "linear-obligation:assign-drops" (x: &dyn std::fmt::Display) => format!(
        "assigning to `{x}` drops the linear value it still owns; move it onward or discharge it first"
    );
    /// A linear value consumed on some of the paths that join, and not others.
    linear_obligation_some_paths = "linear-obligation:some-paths" (name: &dyn std::fmt::Display) => format!(
        "`{name}` owns a linear value that is consumed on some paths but not others; discharge or move it on every path"
    );

    // [linear-state]
    /// An exit from a handler member that leaves a state field moved out of; `what` is the exit.
    linear_state_hole = "linear-state:hole" (what: &dyn std::fmt::Display, name: &dyn std::fmt::Display) => format!(
        "cannot {what}: the state field `{name}` was moved out of and nothing was put back, so this \
         activation would leave the handler with a hole — assign it a value first (`{name} = …`), since \
         the obligations an actor holds must survive between activations"
    );

    // [interp-union]
    /// The IR builder found a per-arm fill's union unlike the arms the checker filled.
    interp_union_lower_arm_mismatch = "interp-union:lower-arm-mismatch" (ty: &dyn std::fmt::Display) => format!(
        "the arms of `{ty}` do not match the ones the checker filled"
    );

    // [op-arith]
    /// The IR builder found no function for an arithmetic operator.
    op_arith_lower_no_member = "op-arith:lower-no-member" (op: &dyn std::fmt::Debug, member: &dyn std::fmt::Display) => format!(
        "arithmetic `{op:?}` resolves to no `{member}`"
    );

    // [op-assign]
    /// The IR builder met an assignment whose target is not a place.
    op_assign_lower_non_place = "op-assign:lower-non-place" () =>
        "assignment to a non-place";

    // [op-equality]
    /// The IR builder found no function for a comparison operator.
    op_equality_lower_no_member = "op-equality:lower-no-member" (op: &dyn std::fmt::Debug, member: &dyn std::fmt::Display) => format!(
        "comparison `{op:?}` resolves to no `{member}`"
    );

    // [proj-readonly]
    /// A move or mutation of a wholesale projection.
    proj_readonly_projection_use = "proj-readonly:projection-use" (action: &str, name: &dyn std::fmt::Display, root: &dyn std::fmt::Display) => {
        let why = if action == "mutate" {
            " — a read-only projection never satisfies a `Mut` position \
             (a writable one comes from a container of `Mut` elements, \
             `List<Mut T>`, through its locator)"
        } else {
            ""
        };
        format!(
            "cannot {action} `{name}`: it is a projection (`proj`) of `{root}`, \
             which can only be read{why}; use `copy({name})` for a value of your own"
        )
    };

    // [qual-whynot]
    /// The IR builder found no such fn on a predicate qualifier.
    qual_whynot_lower_no_member = "qual-whynot:lower-no-member" (qualifier: &dyn std::fmt::Display, member: &dyn std::fmt::Display) => format!(
        "qualifier `{qualifier}` has no `{member}`"
    );

    // ===== manifest =====

    // [manifest]
    /// A `salvo.toml` that does not parse; `message` is the TOML reader's.
    manifest_invalid_toml = "manifest:invalid-toml" (path: &dyn std::fmt::Display, message: &dyn std::fmt::Display) => format!(
        "`{path}`: {message}"
    );
    /// A `backend` key naming no backend.
    manifest_unknown_backend = "manifest:unknown-backend" (path: &dyn std::fmt::Display, section: &str, backend: &str) => format!(
        "`{path}`: `[{section}] backend` is `{backend}`; it names a backend (`rust`, \
         `kotlin`) or `*` for every backend"
    );

    // [manifest-deps]
    /// `[dependencies]` in a manifest with no `[build] modules`.
    manifest_deps_no_modules = "manifest-deps:no-modules" (path: &dyn std::fmt::Display, name: &str, manifest_file: &str) => format!(
        "`{path}`: `[dependencies]` names `{name}`, but nothing says where dependencies \
         live — add `[build] modules = \"salvo_modules\"` (the directory holding \
         `{name}/{manifest_file}`)"
    );
    /// `[dependencies]` without `[build] modules`, in a manifest built by hand.
    manifest_deps_without_modules = "manifest-deps:without-modules" (path: &dyn std::fmt::Display) => format!(
        "`{path}`: `[dependencies]` without `[build] modules`"
    );
    /// A declared dependency whose directory has no manifest.
    manifest_deps_missing_manifest = "manifest-deps:missing-manifest" (path: &dyn std::fmt::Display, name: &str, manifest_path: &dyn std::fmt::Display) => format!(
        "`{path}`: dependency `{name}` is declared, but `{manifest_path}` does not exist"
    );
    /// A dependency whose manifest states another version than the one declared.
    manifest_deps_version_mismatch = "manifest-deps:version-mismatch" (path: &dyn std::fmt::Display, name: &str, version: &str, manifest_path: &dyn std::fmt::Display, found: &str) => format!(
        "`{path}`: dependency `{name}` is declared at version `{version}`, but `{manifest_path}` \
         says `{found}`"
    );

    // [platform-host-deps]
    /// One crate declared at two versions across the build.
    platform_host_deps_crate_twice = "platform-host-deps:crate-twice" (name: &str, spec: &dyn std::fmt::Display, declared_by: &str, existing: &dyn std::fmt::Display) => format!(
        "crate `{name}` is declared twice at different versions: `{spec}` by {declared_by} \
         and `{existing}` earlier in the build — one version per crate"
    );
    /// A Kotlin artifact that is not a Maven coordinate.
    platform_host_deps_bad_coordinate = "platform-host-deps:bad-coordinate" (path: &dyn std::fmt::Display, coord: &str) => format!(
        "`{path}`: artifact `{coord}` is not `group:artifact:version`"
    );
    /// One Kotlin artifact declared at two versions across the build.
    platform_host_deps_artifact_twice = "platform-host-deps:artifact-twice" (ga: &str, coord: &str, declared_by: &str, other: &str) => format!(
        "artifact `{ga}` is declared twice at different versions: `{coord}` by \
         {declared_by} and `{other}` earlier in the build — one version per artifact"
    );

    // [test-output]
    /// A `[test]` output key outside its closed set; `allowed` lists the set.
    test_output_unknown_value = "test-output:unknown-value" (path: &dyn std::fmt::Display, key: &str, value: &str, allowed: &dyn std::fmt::Display) => format!(
        "`{path}`: `[test] {key}` is `{value}`; it is one of {allowed}"
    );

    // ===== sources =====

    // [manifest-deps]
    /// A dependency whose source directory is missing.
    manifest_deps_missing_source_dir = "manifest-deps:missing-source-dir" (name: &str, src: &dyn std::fmt::Display) => format!(
        "dependency `{name}`: source directory `{src}` does not exist"
    );
    /// A dependency, not `std = true`, declaring a module of the standard library.
    manifest_deps_std_module = "manifest-deps:std-module" (file: &str, dep: &str, module: &dyn std::fmt::Display) => format!(
        "`{file}`: dependency `{dep}` declares module `{module}`, which is the standard \
         library's — a dependency may replace std modules only if its own \
         manifest says `[project] std = true`"
    );

    // [platform-root]
    /// A host file under the other backend's platform root; `lang` and `other` are `Kotlin` / `Rust`.
    platform_root_other_backend_root = "platform-root:other-backend-root" (path: &dyn std::fmt::Display, lang: &str, other: &str) => format!(
        "`{path}` is a {lang} file under the {other} platform root, which is not where {lang} \
         platform files are read from"
    );
    /// A host file in a `platform/` directory, with no platform root for its backend.
    platform_root_file_without_root = "platform-root:file-without-root" (path: &dyn std::fmt::Display, backend: &str) => format!(
        "`{path}` is a platform file, but no platform root is set for {backend}: name it in \
         `salvo.toml` — `[build] platform = \"…\"` for every backend, or `[{backend}] \
         platform` for this one"
    );
    /// A host file in a `platform/` directory outside its backend's platform root.
    platform_root_outside_root = "platform-root:outside-root" (path: &dyn std::fmt::Display, backend: &str, root: &dyn std::fmt::Display) => format!(
        "`{path}` is outside the {backend} platform root `{root}`, so it is not read"
    );

    // [test-file]
    /// A test annex with nothing in front of `.test.sv`.
    test_file_nameless_annex = "test-file:nameless-annex" (path: &dyn std::fmt::Display) => format!(
        "`{path}`: a test annex is named after the module it tests, so there \
         has to be a name in front of `.test.sv`"
    );
    /// A test annex with no module beside it to test.
    test_file_no_tested_module = "test-file:no-tested-module" (annex: &str, tested: &dyn std::fmt::Display, stem: &str) => format!(
        "`{annex}`: no module `{tested}` to test — a test annex is named after \
         the module it belongs to, so this one is looking for a \
         `{stem}.sv` beside it"
    );
    /// A test annex whose module path another file also has.
    test_file_module_collision = "test-file:module-collision" (annex: &str, other: &str, module: &dyn std::fmt::Display) => format!(
        "`{annex}` and `{other}` are both module `{module}`: a test annex takes the \
         module path of the file it is named after plus `test`, so the \
         two spellings collide — rename one"
    );

    // ===== lock =====

    // [actor-protocol-lock]
    /// A lock file that does not parse; `message` is the TOML reader's.
    actor_protocol_lock_invalid_toml = "actor-protocol-lock:invalid-toml" (path: &dyn std::fmt::Display, message: &dyn std::fmt::Display) => format!(
        "`{path}`: {message}"
    );
    /// A locked protocol hash that changed without a version bump; `changed` lists them.
    actor_protocol_lock_changed_without_bump = "actor-protocol-lock:changed-without-bump" (changed: &str, version: &str, path: &dyn std::fmt::Display) => format!(
        "protocol changed without a version bump: {changed} — at version {version}, `{path}` locks the \
         protocols a deployed peer was built against, so a rolling fleet would meet \
         two shapes under one name. Bump `[project] version` in salvo.toml, and the \
         lock is rewritten"
    );

    // ===== backend =====

    // [backend-companion]
    /// Two emitted files at one path.
    backend_companion_duplicate_path = "backend-companion:duplicate-path" (path: &dyn std::fmt::Display, n: usize) => format!(
        "two emitted files claim `{path}` ({n} of them): a module's path and a \
         runtime file collide, so one would silently overwrite the other — \
         rename the runtime file"
    );

    // [backend-derived-names]
    /// A module emitted at the path of a runtime file.
    backend_derived_names_runtime_file = "backend-derived-names:runtime-file" (module: &dyn std::fmt::Display, path: &dyn std::fmt::Display) => format!(
        "module `{module}` would be emitted as `{path}`, a file the backend's runtime ships, and one would \
         overwrite the other: rename the module"
    );
    /// The note at the declaration a backend derived a name from.
    backend_derived_names_declared_here = "backend-derived-names:declared-here" (what: &dyn std::fmt::Display, name: &dyn std::fmt::Display) => format!(
        "{what} `{name}` is declared here"
    );

    // [backend-host-tool]
    /// A host build tool that is not there; `place` says where it was looked for.
    backend_host_tool_not_found = "backend-host-tool:not-found" (place: &dyn std::fmt::Display, key: &str) => format!(
        "{place}: it builds the declared host libraries — install it, or name the \
         one to use with `{key} = \"…\"` in `salvo.toml`"
    );

    // ===== diag =====

    // [diag-std-hidden]
    /// The one line shown in place of errors hidden in the embedded std.
    diag_std_hidden_std_errors = "diag-std-hidden:std-errors" (errors: usize) => format!(
        "the standard library does not check with this program ({errors} error{} in std; \
         this is a compiler bug)",
        if errors == 1 { "" } else { "s" }
    );

    // ===== cli =====

    // [cli-build]
    /// `--backend '*'` with a backend that names no `out` of its own.
    cli_build_star_needs_out = "cli-build:star-needs-out" (name: &str) => format!(
        "`--backend '*'` builds every backend, so each needs its own \
         artifact directory: give `[{name}] out` in the manifest (or pass \
         `--out` and build one backend at a time)"
    );
    /// A build whose tests failed.
    cli_build_tests_failed = "cli-build:tests-failed" () =>
        "tests failed; no artifact was built";

    // [cli-init]
    /// `salvo init` where a manifest already exists.
    cli_init_exists = "cli-init:exists" (path: &dyn std::fmt::Display) => format!(
        "`{path}` already exists: `salvo init` will not overwrite an existing \
         project"
    );

    // [manifest]
    /// One `--target` for a command building both backends.
    manifest_target_for_both_backends = "manifest:target-for-both-backends" (target: &dyn std::fmt::Display) => format!(
        "`--target {target}` cannot serve both backends: drop it and give each a \
         `target` in the manifest (`[rust]`, `[kotlin]`), or pass `--backend`"
    );
    /// No output directory for a backend.
    manifest_no_target = "manifest:no-target" (backend: &str) => format!(
        "no output directory for `{backend}`: pass `--target`, or state one in the \
         manifest (`[build] target`, or `[{backend}] target`)"
    );

    // [manifest-discovery]
    /// No manifest above the starting directory, and no `--src` or `--main`.
    manifest_discovery_no_manifest = "manifest-discovery:no-manifest" (manifest_file: &str, start: &dyn std::fmt::Display) => format!(
        "no `{manifest_file}` found above `{start}`: pass `--src` (or `--main`), or write a manifest"
    );
    /// The language server's note on a document no manifest covers.
    manifest_discovery_workspace_fallback = "manifest-discovery:workspace-fallback" (manifest_file: &str, root: &dyn std::fmt::Display) => format!(
        "no `{manifest_file}` above this file: analysed under the workspace root `{root}`"
    );

    // [manifest-src]
    /// A `--src` inside, or containing, the project's source root.
    manifest_src_overlaps_root = "manifest-src:overlaps-root" (src: &dyn std::fmt::Display, relation: &str, root: &str, manifest: &str) => format!(
        "`{src}` {relation} the project's source root `{root}` (from `{manifest}`): pass \
         `--src {root}`, or no `--src`; scope a command to one module with \
         `--module` where it has one"
    );

    // [platform-stamp]
    /// A dependency with platform code and no generated host project.
    platform_stamp_no_host_project = "platform-stamp:no-host-project" (dep: &str, root: &dyn std::fmt::Display, regenerate: &str) => format!(
        "dependency `{dep}` has platform code but no generated host project under `{root}`: \
         {regenerate}"
    );
    /// A dependency's host project generated for another ABI or other signatures; `why` says which.
    platform_stamp_stale = "platform-stamp:stale" (dep: &str, why: &str, path: &dyn std::fmt::Display, regenerate: &str) => format!(
        "dependency `{dep}`'s host project {why} (`{path}`): {regenerate}"
    );

    // [test-file]
    /// A test run with no tests; `matching` is "match `f` " under a filter, or empty.
    test_file_no_tests = "test-file:no-tests" (matching: &str, src: &dyn std::fmt::Display) => format!(
        "no tests {matching}in `{src}`: a test is a `test \"name\" {{ … }}` block in a \
         `<module>.test.sv` file beside the module it tests"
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
            assert!(id_well_formed(id), "`{id}` is not `label:name`");
            assert!(name_matches_id(name, id), "`{name}` is not named after `{id}`");
        }
        assert!(name_matches_id("op_unique_shape_bare_type_param", "op-unique-shape:bare-type-param"));
        assert!(!id_well_formed("op-unique-shape"));
        assert!(!id_well_formed("Op-x:y"));
    }

    /// [diag-id] A rendered message is its text, led by its id under `-v`.
    #[test]
    fn rendered_shows_the_id_only_when_ids_are_shown() {
        let m = Message { id: "diag-id:example", text: "some text".into() };
        assert_eq!(rendered(&m), "some text");
        crate::diag::show_ids(true);
        let shown = rendered(&m);
        crate::diag::show_ids(false);
        assert_eq!(shown, "[diag-id:example] some text");
        assert_eq!(rendered(&m), "some text");
    }
}
