//! [effect-member-overload] Effect-member naming, shared by the backends.
//!
//! An effect may declare one member name several times, as an *overload*
//! (`close(InStream)` and `close(OutStream)` on phase 4's `Fs`). Salvo
//! resolves the overload in the checker, and both target languages must be
//! kept from having a second opinion — Rust cannot overload a trait method at
//! all, and Kotlin would resolve by *Kotlin's* type lattice
//! (the same hazard for top-level fns, [fn-emit-name]). So every overload
//! after the first gets a distinct emitted name.
//!
//! The rule lives here rather than twice in the emitters because the two must
//! agree by construction: an interface declares the name, a handler overrides
//! it, a fused forwarder calls it, and a `platform generate` skeleton
//! implements it — four renderers, one answer.

use salvo_syntax::ast::{EffectDecl, FnDecl, HandlerDecl};

/// [effect-handle] Whether a handler is **stateful** — the one distinction the
/// handle emission keys on, on both backends (user decision 2026-09-28): a
/// stateful handler's members run under a lock (`Mutex` / `synchronized`)
/// through its handle, a stateless handler's run on the shared instance with
/// no lock. Read off the declaration, the same way everywhere:
///
/// * a declared `state` field;
/// * a member that **mints** a continuation (`replyto`, from the checker's
///   `parking_handlers`): the parked table is state the mint writes;
/// * a **fn-typed constructor parameter**: the stored callback is a
///   `FnMut`, and a lambda may mutate what it captured;
/// * a **platform handler without `threadsafe`**: the host's state is
///   invisible, so the undeclared case is the safe one [platform-threadsafe].
///
/// An `intrinsic` handler is trusted at its declared (stateless) shape. The
/// generated actor fields (`__addr`, `__parked`) do not count: the actor body
/// owns the instance and writes them itself, never through a handle.
pub fn handler_is_stateful(h: &HandlerDecl, parks: bool) -> bool {
    if h.intrinsic {
        return false;
    }
    !h.state.is_empty()
        || parks
        || h.params.iter().any(|p| matches!(p.ty, salvo_syntax::ast::Type::Fn { .. }))
        || (h.platform && !h.threadsafe)
}


/// [effect-generic-decl] Whether every type argument of `r` names an effect
/// (an instance that erases to a monomorphic type), `true` for no arguments.
/// `is_effect` answers for a name; an actor effect counts, since it is the
/// common argument (`ActorGroup<Ping>`).
pub fn effect_only_args(r: &salvo_syntax::ast::TypeRef, is_effect: &impl Fn(&str) -> bool) -> bool {
    r.args.iter().all(|a| match a {
        salvo_syntax::ast::Type::Named { base, qualifiers } => {
            qualifiers.is_empty() && base.args.is_empty() && is_effect(&base.name.name)
        }
        _ => false,
    })
}


/// [effect-member-overload] The emitted name of the member at `idx` in
/// `effect`'s declaration order: the plain name for a member whose name is
/// declared once; for an overload set, the name suffixed from its parameter
/// types by the rule top-level fns follow [fn-emit-name] (`close__InStream`,
/// `close__OutStream`). The backends pass the result through their own
/// identifier escaping.
pub fn effect_member_name(effect: &EffectDecl, idx: usize) -> String {
    let Some(member) = effect.fns.get(idx) else {
        return String::new();
    };
    let name = &member.name.name;
    let set: Vec<&FnDecl> = effect.fns.iter().filter(|f| f.name.name == *name).collect();
    let at = set.iter().position(|f| std::ptr::eq(*f, member)).unwrap_or(0);
    match crate::naming::overload_names(name, &set) {
        Ok(names) => names[at].clone(),
        Err(_) => name.clone(),
    }
}

/// [handler-member-ns] The effect a handler method is written in and its
/// base name: `A.close` is `(Some("A"), "close")`, a flat `close` is
/// `(None, "close")`.
pub fn handler_method_head(name: &str) -> (Option<&str>, &str) {
    match name.rsplit_once('.') {
        Some((pin, base)) => (Some(pin), base),
        None => (None, name),
    }
}

/// [handler-member-ns] Whether the handler method named `method` can
/// implement the member `member` of the effect `effect`: the base names agree
/// and a method in an effect's namespace is that effect's.
pub fn handler_method_serves(method: &str, effect: &str, member: &str) -> bool {
    let (pin, base) = handler_method_head(method);
    base == member && pin.is_none_or(|p| p == effect)
}

/// [handler-member-ns] The name a handler method goes by once checked: its
/// written name, except a flat `send fn` that shares its base name with
/// another of the handler's methods and serves one face's member, which is
/// that member's qualified name (`A.put`). A qualified self-send or `replyto`
/// names it so, and the IR keys it so, as it keys a method written `A.put`.
pub fn handler_method_key(methods: &[FnDecl], faces: &[&EffectDecl], method: &FnDecl) -> String {
    let (pin, base) = handler_method_head(&method.name.name);
    if method.is_send && pin.is_none() && handler_base_shared(methods, method, base) {
        if let [(face, _)] = handler_member_faces(faces, method).as_slice() {
            return format!("{}.{base}", face.name.name);
        }
    }
    method.name.name.clone()
}

/// [handler-member-ns] Whether another of the handler's methods has the base
/// name `base`.
pub fn handler_base_shared(methods: &[FnDecl], method: &FnDecl, base: &str) -> bool {
    methods.iter().any(|o| !std::ptr::eq(o, method) && handler_method_head(&o.name.name).1 == base)
}

/// [effect-member-overload] Where `member` sits in `effect`'s declaration
/// order. Identity first (a member *of* this effect), then — for a
/// declaration that only mirrors one, like a handler's implementing fn or a
/// checker-side clone — by name and written parameter types, which is what
/// distinguishes one overload from another.
pub fn effect_member_index(effect: &EffectDecl, member: &FnDecl) -> Option<usize> {
    // [handler-member-ns] A method written in an effect's namespace
    // (`fn A.close`) implements that effect's members only, by their base name.
    let (pin, base) = handler_method_head(&member.name.name);
    if pin.is_some_and(|p| p != effect.name.name) {
        return None;
    }
    if let Some(i) = effect
        .fns
        .iter()
        .position(|f| std::ptr::eq(f as *const FnDecl, member as *const FnDecl))
    {
        return Some(i);
    }
    let same_name: Vec<usize> = effect
        .fns
        .iter()
        .enumerate()
        .filter(|(_, f)| f.name.name == base)
        .map(|(i, _)| i)
        .collect();
    match same_name.as_slice() {
        [] => None,
        [only] => Some(*only),
        several => {
            let sig = |f: &FnDecl| -> Vec<String> {
                f.params
                    .iter()
                    .filter(|p| !p.implicit)
                    .map(|p| p.ty.to_string())
                    .collect()
            };
            let mine = sig(member);
            several
                .iter()
                .copied()
                .find(|&i| sig(&effect.fns[i]) == mine)
                // A signature that matches nothing exactly (a type spelled
                // through an alias, say) still has to emit *something*
                // deterministic rather than silently taking the first
                // overload's name: the arity narrows it, then declaration
                // order decides.
                .or_else(|| {
                    several
                        .iter()
                        .copied()
                        .find(|&i| sig(&effect.fns[i]).len() == mine.len())
                })
        }
    }
}

/// [effect-member-overload] Every member of `effect` named `name`, in
/// declaration order — the candidate set a call resolves within.
pub fn effect_members_named<'e>(effect: &'e EffectDecl, name: &str) -> Vec<&'e FnDecl> {
    effect.fns.iter().filter(|f| f.name.name == name).collect()
}

/// [effect-handler-multi] Which member of which **face** a handler's member
/// implements: one entry per face it satisfies, in the handler's declaration
/// order of faces.
///
/// Why this is not just [`effect_member_index`] per face: that function is
/// deliberately lenient — a face declaring exactly one member of the name
/// matches by name alone, so a type spelled through an alias still lands on it
/// — and across faces that leniency makes `A.ping(Int)` and `B.ping(Str)`
/// both claim a handler's `ping(n: Int)`. So a member matching several faces
/// keeps those whose **written parameter types** agree exactly, which is what
/// overloading distinguishes them by; if none agree, all of them are kept, so
/// the mismatch surfaces as a diagnostic rather than being silently dropped.
///
/// Several entries therefore means one method implements a same-named member of
/// several faces, which is legal only when the signatures are identical — the
/// checker's rule, and the reason both emitters may treat any of them as *the*
/// one that names the member.
pub fn handler_member_faces<'a>(
    faces: &[&'a EffectDecl],
    member: &FnDecl,
) -> Vec<(&'a EffectDecl, usize)> {
    let matched: Vec<(&'a EffectDecl, usize)> = faces
        .iter()
        .filter_map(|e| effect_member_index(e, member).map(|i| (*e, i)))
        .collect();
    if matched.len() < 2 {
        return matched;
    }
    let sig = |f: &FnDecl| -> Vec<String> {
        f.params
            .iter()
            .filter(|p| !p.implicit)
            .map(|p| p.ty.to_string())
            .collect()
    };
    let mine = sig(member);
    let exact: Vec<(&'a EffectDecl, usize)> = matched
        .iter()
        .copied()
        .filter(|(e, i)| e.fns.get(*i).map(sig).as_ref() == Some(&mine))
        .collect();
    if exact.is_empty() {
        matched
    } else {
        exact
    }
}
