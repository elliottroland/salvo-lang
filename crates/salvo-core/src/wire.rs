//! [net-wire-format] [net-noremote] [actor-protocol-hash] What may cross a machine, and the
//! two compile-time facts a wire needs: whether a type has a wire form, and
//! the canonical hash of an actor protocol.
//!
//! Step ② of the network sequence (user decisions 2026-09-26; ROADMAP.md
//! section 2). **Serializable by default, `noremote` the opt-out**: a type has
//! a wire form unless it is, or transitively holds, something process-local —
//! a `noremote` declaration, a function value, a `proj` view. The predicate is
//! *shared* between the checker (which refuses `encode`/`decode` of a blocked
//! type at the call, and — from step ⑤ — `attach<E>` of a protocol with a
//! blocked payload) and both emitters (which generate a codec for exactly the
//! structs that pass), so the two can never disagree about which types have a
//! form [backend-never-wrong].
//!
//! The encoding itself is fixed here in prose and implemented twice, in each
//! backend's `wire` runtime, byte for byte — that is what lets a Kotlin node
//! and a Rust node share a group:
//!
//! * `Bool` one byte (0/1); `Byte` one byte; `Int` four bytes big-endian
//!   two's complement; `Long` eight; `Float` four (IEEE-754 bits); `Double`
//!   eight; `Char` four (the code point); `Str` a `u32` byte length then
//!   UTF-8; `Bytes` a `u32` length then the bytes; `None` nothing.
//! * An optional (`T?`, or a union with a `None` arm) is one byte — 0 absent,
//!   1 present — then the payload; it nests without ambiguity (`Some None` is
//!   `01`, `None` is `00`).
//! * [union-wire] A union arm is its **name**, a `Str`, then its payload (none
//!   for a payload-less tag). A named union's arm is its tag; the arm of a free
//!   union, or of a union of base types such as `Number`, is the member's
//!   qualified name (`Int`, `Name§module`, `List<Int>`). Decoding a name the
//!   union does not list, or one outside a subset, fails.
//! * A struct is its fields in declaration order; a tuple its components;
//!   qualifiers erase [qual-erasure].
//! * A `List`/array is a `u32` count then the elements.
//! * Actor messages (`__Msg_E`) are a union of the effect's `send fn`
//!   members, each variant the member's name then its parameters in order.

use std::collections::HashMap;

use salvo_syntax::ast::{EffectDecl, StructDecl, Type};
use salvo_syntax::known;

use crate::program::Symbols;
use crate::types::{Qual, Ty};
use crate::types::UnionForm;

/// Why a type has no wire form. `Later` is step ②'s own cut: the type *will*
/// have one, but not until the step that gives it a routable identity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WireBlock {
    /// A declaration marked `noremote`, or one of the process-local
    /// intrinsics — named, so the diagnostic can point at it.
    NoRemote(String),
    /// A function value: shared, not owned, and no representation.
    FnValue,
    /// A `proj` view: a borrow of a value the sender still owns.
    Proj,
    /// A keyed container (`Set`, `Map` and their sorted forms): its identity
    /// capabilities (`hash`/`eq`, or `cmp`) are resolved by the checker per
    /// type and would have to be threaded into the decoder. Recorded cut.
    Keyed(String),
    /// A generic parameter: the form is the instantiation's, and `encode`
    /// inside a generic body has nothing to dispatch on yet.
    Generic(String),
    /// [union-wire] Two members of a union that the wire names alike (`Bytes` and
    /// `List<Byte>` are one encoding), so an arm could not be told from the other.
    SameName(String),
}

impl WireBlock {
    /// The diagnostic's account of the block, phrased so the remedy reads off
    /// it.
    pub fn describe(&self) -> String {
        match self {
            WireBlock::NoRemote(name) => {
                format!("`{name}` is declared `noremote`, so it has no wire form")
            }
            WireBlock::FnValue => {
                "it holds a function value, which is shared rather than owned and has no \
                 wire form"
                    .to_string()
            }
            WireBlock::Proj => {
                "it holds a `proj` view, which borrows the sender's value".to_string()
            }
            WireBlock::Keyed(name) => format!(
                "`{name}` is a keyed container, whose identity capabilities are not yet \
                 carried on the wire — send a `List` of its entries"
            ),
            WireBlock::SameName(name) => format!(
                "two members of one union are named `{name}` on the wire, so a decoded arm could not be told from the other"
            ),
            WireBlock::Generic(name) => format!(
                "`{name}` is a generic parameter, and a wire form is the instantiation's \
                 — encode at a concrete type"
            ),
        }
    }
}

/// [net-noremote] Whether `ty` is, or transitively holds, something without a
/// wire form — and which thing, for the diagnostic. `None` means the type
/// has a codec on both backends.
pub fn wire_blocker(symbols: &Symbols<'_>, ty: &Ty) -> Option<WireBlock> {
    wire_blocker_at(symbols, ty, 0)
}

fn wire_blocker_at(symbols: &Symbols<'_>, ty: &Ty, depth: usize) -> Option<WireBlock> {
    if depth > 8 {
        return None;
    }
    match ty.union_form() {
        UnionForm::One(Ty::Fn { .. }) => Some(WireBlock::FnValue),
        UnionForm::One(Ty::Var(name) | Ty::RootedVar { name, .. }) => Some(WireBlock::Generic(name.clone())),
        UnionForm::One(Ty::Qualified { quals, base }) => {
            if quals.iter().any(|q: &Qual| crate::types::is_proj_name(&q.name)) {
                return Some(WireBlock::Proj);
            }
            wire_blocker_at(symbols, base, depth + 1)
        }
        // [union-tag-type] A tag travels as its payload, so it blocks as it does.
        UnionForm::One(Ty::Tagged { payload, .. }) => wire_blocker_at(symbols, payload, depth + 1),
        UnionForm::Arms(arms) => {
            if let Some(b) = arms.iter().find_map(|a| wire_blocker_at(symbols, a, depth + 1)) {
                return Some(b);
            }
            let mut seen: Vec<String> = Vec::new();
            for a in arms.iter().filter(|a| !a.is_none_ty() && !matches!(a.strip_quals(), Ty::Tagged { .. })) {
                let n = member_name(a);
                if seen.contains(&n) {
                    return Some(WireBlock::SameName(n));
                }
                seen.push(n);
            }
            None
        }
        UnionForm::One(Ty::Tuple(arms)) => arms
            .iter()
            .find_map(|a| wire_blocker_at(symbols, a, depth + 1)),
        UnionForm::One(Ty::Array(elem)) => wire_blocker_at(symbols, elem, depth + 1),
        UnionForm::One(Ty::Named { name, args, .. }) => {
            match name.as_str() {
                "Bool" | "Byte" | "Int" | "Long" | "Float" | "Double" | "Char" | "Str"
                | "Bytes" | "None" => return None,
                "List" => return args.iter().find_map(|a| wire_blocker_at(symbols, a, depth + 1)),
                known::SET_TYPE | known::MAP_TYPE | known::SORTED_SET_TYPE | known::SORTED_MAP_TYPE => {
                    return Some(WireBlock::Keyed(name.clone()))
                }
                // [net-addr-routable] An addr crosses as its routable identity —
                // when the protocol behind it has a wire form, since a proxy
                // is only good for sends that can be framed; a reply token
                // crosses when its answer can.
                "Eff" if args.len() == 1 => {
                    let Ty::Named { name: effect, .. } = args[0].strip_quals() else {
                        return None;
                    };
                    let Some(e) = symbols.effects.get(effect.as_str()) else {
                        return None;
                    };
                    let empty = HashMap::new();
                    for f in e.fns.iter().filter(|f| f.is_send) {
                        for p in f.params.iter().filter(|p| !p.implicit) {
                            if let Some(t) = approx_ty(&p.ty, &empty, symbols) {
                                if let Some(b) = wire_blocker_at(symbols, &t, depth + 1) {
                                    return Some(match b {
                                        WireBlock::NoRemote(inner) => WireBlock::NoRemote(format!(
                                            "eff[{effect}] ({effect}.{} takes {inner})",
                                            f.name.name
                                        )),
                                        other => other,
                                    });
                                }
                            }
                        }
                    }
                    return None;
                }
                "Reply" => return args.iter().find_map(|a| wire_blocker_at(symbols, a, depth + 1)),
                _ => {}
            }
            if let Some(decl) = symbols.intrinsic_types.get(name.as_str()) {
                // [platform-type] A host object is always `noremote`.
                if decl.noremote || decl.platform {
                    return Some(WireBlock::NoRemote(name.clone()));
                }
                // An intrinsic type without a codec in the runtimes is a
                // gap the emitters report by name; the predicate trusts the
                // declaration.
                return args.iter().find_map(|a| wire_blocker_at(symbols, a, depth + 1));
            }
            if let Some(alias) = symbols.type_aliases.get(name.as_str()) {
                // [comptime-fields] A compile-time type has no runtime value,
                // let alone a wire form.
                if alias.noremote || alias.comptime {
                    return Some(WireBlock::NoRemote(name.clone()));
                }
                let subst: HashMap<String, Ty> = alias
                    .generics
                    .iter()
                    .map(|g| g.name.clone())
                    .zip(args.iter().cloned())
                    .collect();
                if let Some(def) = &alias.alias {
                    if let Some(lowered) = approx_ty(def, &subst, symbols) {
                        return wire_blocker_at(symbols, &lowered, depth + 1);
                    }
                }
                return None;
            }
            if let Some(a) = args.iter().find_map(|a| wire_blocker_at(symbols, a, depth + 1)) {
                return Some(a);
            }
            let Some(decl) = symbols.structs.get(name.as_str()) else {
                return None;
            };
            struct_blocker(symbols, decl, args, depth)
        }
        UnionForm::One(Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_)) => None,
        _ => None,
    }
}

/// [union-wire] The name a type has as a member of a union on the wire, as far as telling two
/// members apart needs it (the backends' runtimes spell the same text).
pub(crate) fn member_name(ty: &Ty) -> String {
    match ty {
        Ty::Qualified { base, .. } => member_name(base),
        Ty::Array(e) => format!("List<{}>", member_name(e)),
        Ty::Tuple(es) => format!("({})", es.iter().map(member_name).collect::<Vec<_>>().join(",")),
        Ty::Named { name, args, .. } => match name.as_str() {
            "Bytes" => "List<Byte>".to_string(),
            _ if args.is_empty() => name.clone(),
            _ => format!("{name}<{}>", args.iter().map(member_name).collect::<Vec<_>>().join(",")),
        },
        other => other.to_string(),
    }
}

/// The block in a struct declaration's fields, at `args`.
fn struct_blocker(symbols: &Symbols<'_>, decl: &StructDecl, args: &[Ty], depth: usize) -> Option<WireBlock> {
    let name = &decl.name.name;
    // [effect-var] A pack of instances never crosses a wire.
    if decl.noremote || decl.comptime || !decl.effect_generics.is_empty() {
        return Some(WireBlock::NoRemote(name.clone()));
    }
    let subst: HashMap<String, Ty> = decl
        .generics
        .iter()
        .map(|g| g.name.clone())
        .zip(args.iter().cloned())
        .collect();
    for field in &decl.fields {
        // [handler-state-infer] A generated iterator struct's inferred field has no
        // written type here; such a struct is never serialized, so it never
        // needs a wire form. Treating the field as determinable-elsewhere
        // (skip) keeps that true without a type to inspect.
        let Some(written) = &field.ty else { continue };
        let Some(field_ty) = approx_ty(written, &subst, symbols) else {
            continue;
        };
        // A generic field left unsubstituted (the struct checked at
        // its declaration rather than at an instantiation) is the
        // instantiation's business, not a block.
        if let Ty::Var(_) = field_ty {
            continue;
        }
        if let Some(b) = wire_blocker_at(symbols, &field_ty, depth + 1) {
            return Some(match b {
                WireBlock::NoRemote(inner) => {
                    WireBlock::NoRemote(format!("{name}.{} ({inner})", field.name.name))
                }
                other => other,
            });
        }
    }
    None
}

/// Whether a struct **declaration** has a wire form, judged with its generic
/// parameters left free: what the emitters ask before generating a codec for
/// it (a generic struct's codec is conditional on its arguments).
pub fn struct_has_wire_form(symbols: &Symbols<'_>, decl: &StructDecl) -> bool {
    // [effect-var] A struct over an effect variable holds a pack of
    // instances, which never crosses a wire.
    if !decl.effect_generics.is_empty() {
        return false;
    }
    // The declaration itself, not a lookup by name: a program's own struct
    // may share a name with one of std's private ones (`Token`), and the
    // name-keyed table holds only one of them.
    if decl.noremote {
        return false;
    }
    // The generic parameters are left *out* rather than passed as free
    // variables: a free variable is a block (`WireBlock::Generic`), which
    // made every generic struct codec-less while an instantiation such as
    // `Box<Int>` was judged wire-capable — so a `Reply<Box<Int>>` took the
    // encoding path to a codec that did not exist (found 2026-09-29 with
    // `Reply<Ok Long | Err Checked<StreamError>>`). Without arguments the
    // fields' parameters stay unresolved names, which block nothing: the codec
    // is conditional on its arguments, and the instantiation decides.
    struct_blocker(symbols, decl, &[], 0).is_none()
}

/// A written type lowered structurally, with a struct's generic parameters
/// substituted from `subst` and every name resolved to its key
/// ([`Symbols::ref_key`]). The checker's `lower_type` is the real thing;
/// this is enough for a predicate over declared shapes (and was the Kotlin
/// emitter's private helper until the wire needed it in three places).
pub fn approx_ty(t: &Type, subst: &HashMap<String, Ty>, symbols: &Symbols<'_>) -> Option<Ty> {
    match t {
        Type::Literal { value, .. } | Type::QualifiedLiteral { value, .. } => Some(Ty::Lit(value.clone())),
        Type::Named { qualifiers, base } => {
            // A parameter under projections only (`T in s`, `Option`'s arm) is the parameter,
            // projected; under another qualifier (`Good T`) it stays approximated by its name.
            if base.args.is_empty() && qualifiers.iter().all(|q| crate::types::is_proj_name(&q.name.name)) {
                if let Some(ty) = subst.get(&base.name.name) {
                    return Some(if qualifiers.is_empty() { ty.clone() } else { crate::types::qualify_written(symbols, ty.clone(), qualifiers) });
                }
            }
            let args: Option<Vec<Ty>> = base.args.iter().map(|a| approx_ty(a, subst, symbols)).collect();
            // [type-identity] The key of what the name means where it was
            // written: a field `token: Token` in `runtime` is runtime's
            // `Token`, whichever module holds the plain key (ROADMAP §2d
            // item 8: it was judged by `args.lex`'s, which can cross the
            // wire, and given a codec that asked for one runtime's lacks).
            let named = Ty::named_plain(symbols.ref_key(base).to_string(), args?);
            // [union-tag-type] A tag among the qualifiers wraps the payload.
            Some(crate::types::qualify_written(symbols, named, qualifiers))
        }
        Type::QualifiedGroup { qualifiers, base, .. } => {
            let inner = approx_ty(base, subst, symbols)?;
            Some(crate::types::qualify_written(symbols, inner, qualifiers))
        }
        Type::Union { arms, .. } => {
            let arms: Option<Vec<Ty>> = arms.iter().map(|a| approx_ty(a, subst, symbols)).collect();
            Some(crate::union_probe::built("approx", Ty::Union(arms?)))
        }
        Type::Tuple { elems, .. } => {
            let elems: Option<Vec<Ty>> = elems.iter().map(|e| approx_ty(e, subst, symbols)).collect();
            Some(Ty::Tuple(elems?))
        }
        Type::Array { elem, .. } => Some(Ty::Array(Box::new(approx_ty(elem, subst, symbols)?))),
        Type::Nullable { inner, .. } => {
            Some(crate::union_probe::built("approx", Ty::Union(vec![approx_ty(inner, subst, symbols)?, Ty::none()])))
        }
        Type::Spread { inner, .. } => approx_ty(inner, subst, symbols),
        Type::Marked { inner, .. } => approx_ty(inner, subst, symbols),
        Type::Fn { .. } => Some(Ty::Fn {
            contract: None,
            effects: Vec::new(),
            params: Vec::new(),
            ret: Box::new(Ty::Unknown),
        }),
    }
}

// ------------------------------------------------------------- protocol ----

/// [actor-protocol-hash] The canonical form of an actor protocol: every `send fn`
/// member by name (the wire names a message by its member, so their order is
/// not part of it), each as its name and its parameters' types in order, with
/// every struct **expanded to its fields** (so a renamed struct is the same
/// protocol and a reordered field is not — a struct's fields are positional),
/// a union as its arms by name ([union-wire]: a tag, or a member's key, a whole
/// union of one arm's included) in sorted order, since the wire names an arm
/// rather than numbering it, and a subset as the arms it holds; qualifiers
/// erased. Two
/// nodes may talk on `E` exactly when their canonical forms agree; the hash
/// is exchanged in the handshake and compared at `attach`/`join` (steps
/// ④/⑤), never at decode.
/// [actor-protocol-hash] Whether every payload of an actor effect's `send fn`
/// members has a wire form — the predicate under "this protocol has a hash",
/// shared by both emitters and the lock file [actor-protocol-lock].
pub fn effect_has_wire_form(symbols: &Symbols<'_>, e: &EffectDecl) -> bool {
    let empty = HashMap::new();
    e.fns.iter().filter(|f| f.is_send).all(|f| {
        f.params
            .iter()
            .filter(|p| !p.implicit)
            .all(|p| approx_ty(&p.ty, &empty, symbols).is_some_and(|t| wire_blocker(symbols, &t).is_none()))
    })
}

pub fn protocol_canonical(symbols: &Symbols<'_>, effect: &EffectDecl) -> String {
    // [union-wire] Members by their text, so overloads that share a name sort alike too.
    let mut members: Vec<String> = Vec::new();
    for f in effect.fns.iter().filter(|f| f.is_send) {
        let mut out = String::new();
        // [decl-id] The effect's and the member's type parameters are
        // parameters, whatever type of the name the file declares (ROADMAP
        // 0ab: a `struct E` beside `actor effect Box<E>` changed `Box`'s
        // hash); hashed by name, as an unknown name always was.
        let generics: HashMap<String, Ty> = effect.generics.iter().chain(f.generics.iter()).map(|g| (g.name.clone(), Ty::Var(g.name.clone()))).collect();
        out.push_str(&f.name.name);
        out.push('(');
        let mut first = true;
        for p in &f.params {
            if p.implicit {
                continue;
            }
            if !first {
                out.push(',');
            }
            first = false;
            match approx_ty(&p.ty, &generics, symbols) {
                Some(ty) => canonical_ty(symbols, &ty, &mut out, 0),
                None => out.push('?'),
            }
        }
        out.push_str(");");
        members.push(out);
    }
    members.sort();
    members.concat()
}

fn canonical_ty(symbols: &Symbols<'_>, ty: &Ty, out: &mut String, depth: usize) {
    if depth > 8 {
        out.push_str("...");
        return;
    }
    match ty.union_form() {
        UnionForm::One(Ty::Qualified { base, .. }) => canonical_ty(symbols, base, out, depth),
        // [union-wire] A tag is part of what crosses the wire: the arm's name, then its payload.
        UnionForm::One(Ty::Tagged { tag, payload }) => {
            out.push_str(tag);
            if !ty.is_unit_tag() {
                out.push(':');
                canonical_ty(symbols, payload, out, depth)
            }
        }
        // [union-wire] The arms by name, in sorted order. A struct arm is its key
        // (the member's name on the wire) and then its fields.
        UnionForm::Arms(arms) => {
            let mut parts: Vec<String> = arms
                .iter()
                .map(|a| {
                    let mut part = String::new();
                    match a.strip_quals() {
                        Ty::Named { name, .. } if symbols.structs.contains_key(name.as_str()) => part.push_str(name),
                        // A whole union of one arm is a member by its declaration's key, as on the wire.
                        Ty::Subset { ceiling, arms: held, .. } if arms.iter().filter(|x| !x.is_none_ty()).count() >= 2 && ceiling.info.arms.len() == 1 && held.len() == 1 && !ceiling.info.is_option() => part.push_str(&ceiling.key),
                        _ => {}
                    }
                    canonical_ty(symbols, a, &mut part, depth + 1);
                    part
                })
                .collect();
            parts.sort();
            out.push('(');
            out.push_str(&parts.join("|"));
            out.push(')');
        }
        UnionForm::One(Ty::Tuple(elems)) => {
            out.push('<');
            for (i, e) in elems.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                canonical_ty(symbols, e, out, depth + 1);
            }
            out.push('>');
        }
        UnionForm::One(Ty::Array(elem)) => {
            out.push('[');
            canonical_ty(symbols, elem, out, depth + 1);
            out.push(']');
        }
        UnionForm::One(Ty::Fn { .. }) => out.push_str("fn"),
        UnionForm::One(Ty::Var(v) | Ty::RootedVar { name: v, .. }) => out.push_str(v),
        // [type-literal] A literal is part of a protocol's meaning even though
        // it travels as its base: `"A" | "B"` and `"A" | "C"` hash apart.
        UnionForm::One(Ty::Lit(l)) => out.push_str(&l.to_string()),
        UnionForm::One(Ty::Named { name, args, .. }) => {
            if let Some(decl) = symbols.structs.get(name.as_str()) {
                let subst: HashMap<String, Ty> = decl
                    .generics
                    .iter()
                    .map(|g| g.name.clone())
                    .zip(args.iter().cloned())
                    .collect();
                out.push('{');
                for (i, field) in decl.fields.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    match field.ty.as_ref().and_then(|t| approx_ty(t, &subst, symbols)) {
                        Some(t) => canonical_ty(symbols, &t, out, depth + 1),
                        None => out.push('?'),
                    }
                }
                out.push('}');
                return;
            }
            if let Some(alias) = symbols.type_aliases.get(name.as_str()) {
                let subst: HashMap<String, Ty> = alias
                    .generics
                    .iter()
                    .map(|g| g.name.clone())
                    .zip(args.iter().cloned())
                    .collect();
                if let Some(def) = &alias.alias {
                    if let Some(t) = approx_ty(def, &subst, symbols) {
                        canonical_ty(symbols, &t, out, depth + 1);
                        return;
                    }
                }
            }
            // The written name: which module holds the plain key is an
            // accident of order, and a hash must not depend on it.
            out.push_str(crate::typekey::plain(name));
            if !args.is_empty() {
                out.push('<');
                for (i, a) in args.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    canonical_ty(symbols, a, out, depth + 1);
                }
                out.push('>');
            }
        }
        UnionForm::One(other @ (Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_))) => out.push_str(&format!("{other}")),
        UnionForm::One(other) => out.push_str(&format!("{other}")),
    }
}

/// [actor-protocol-hash] FNV-1a 64 over the canonical form, rendered as sixteen
/// lowercase hex digits. Computed by the compiler, so the two backends carry
/// the same constant without either runtime hashing anything.
pub fn protocol_hash(canonical: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in canonical.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{h:016x}")
}
