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
pub fn wire_blocker(env: &DeclEnv<'_, '_>, ty: &Ty) -> Option<WireBlock> {
    wire_blocker_at(env, ty, 0)
}

fn wire_blocker_at(env: &DeclEnv<'_, '_>, ty: &Ty, depth: usize) -> Option<WireBlock> {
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
            wire_blocker_at(env, base, depth + 1)
        }
        // [union-tag-type] A tag travels as its payload, so it blocks as it does.
        UnionForm::One(Ty::Tagged { payload, .. }) => wire_blocker_at(env, payload, depth + 1),
        UnionForm::Arms(arms) => {
            if let Some(b) = arms.iter().find_map(|a| wire_blocker_at(env, a, depth + 1)) {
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
            .find_map(|a| wire_blocker_at(env, a, depth + 1)),
        UnionForm::One(Ty::Array(elem)) => wire_blocker_at(env, elem, depth + 1),
        UnionForm::One(Ty::Named { name, args, .. }) => {
            match name.as_str() {
                "Bool" | "Byte" | "Int" | "Long" | "Float" | "Double" | "Char" | "Str"
                | "Bytes" | "None" => return None,
                "List" => return args.iter().find_map(|a| wire_blocker_at(env, a, depth + 1)),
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
                    let Some(e) = env.symbols.effects.get(effect.as_str()) else {
                        return None;
                    };
                    let empty = HashMap::new();
                    for f in e.fns.iter().filter(|f| f.is_send) {
                        for p in f.params.iter().filter(|p| !p.implicit) {
                            {
                                if let Some(b) = env.written_blocker(&p.ty, &empty, depth + 1) {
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
                "Reply" => return args.iter().find_map(|a| wire_blocker_at(env, a, depth + 1)),
                _ => {}
            }
            if let Some(decl) = env.symbols.intrinsic_types.get(name.as_str()) {
                // [platform-type] A host object is always `noremote`.
                if decl.noremote || decl.platform {
                    return Some(WireBlock::NoRemote(name.clone()));
                }
                // An intrinsic type without a codec in the runtimes is a
                // gap the emitters report by name; the predicate trusts the
                // declaration.
                return args.iter().find_map(|a| wire_blocker_at(env, a, depth + 1));
            }
            if let Some(alias) = env.symbols.type_aliases.get(name.as_str()) {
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
                    if let Some(lowered) = env.lowered(def, &subst) {
                        return wire_blocker_at(env, &lowered, depth + 1);
                    }
                }
                return None;
            }
            if let Some(a) = args.iter().find_map(|a| wire_blocker_at(env, a, depth + 1)) {
                return Some(a);
            }
            let Some(decl) = env.symbols.structs.get(name.as_str()) else {
                return None;
            };
            struct_blocker(env, decl, args, depth)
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
fn struct_blocker(env: &DeclEnv<'_, '_>, decl: &StructDecl, args: &[Ty], depth: usize) -> Option<WireBlock> {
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
        let Some(field_ty) = env.lowered(written, &subst) else { continue };
        // A field over a parameter the instantiation passes on as a variable
        // (a generic effect's `Box<T>`) is the instantiation's business, not a block.
        if let Ty::Var(_) = field_ty {
            continue;
        }
        if let Some(b) = env.written_blocker_of(written, &field_ty, depth + 1) {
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
pub fn struct_has_wire_form(env: &DeclEnv<'_, '_>, decl: &StructDecl) -> bool {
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
    struct_blocker(env, decl, &[], 0).is_none()
}

/// [decl-env] What a walker over declared shapes reads: the program's symbols and the checker's
/// lowering of every written type (`Checked::written_types`, keyed by node address). A struct
/// field, an alias target or an effect member's parameter is read as the checker lowered it, its
/// generic parameters (rows are lowered with the declaration's generics as variables) replaced
/// from a substitution; a name the substitution does not hold stays a plain name, which blocks
/// nothing and is the instantiation's business.
#[derive(Clone, Copy)]
pub struct DeclEnv<'a, 'p> {
    pub symbols: &'a Symbols<'p>,
    pub written: &'a HashMap<usize, Ty>,
}

impl<'a, 'p> DeclEnv<'a, 'p> {
    pub fn new(symbols: &'a Symbols<'p>, written: &'a HashMap<usize, Ty>) -> Self {
        DeclEnv { symbols, written }
    }

    /// The checker's lowering of the written type `t` with `subst` applied, or `None` when the
    /// checker recorded no row for the node (a type it reported as an error is `Unknown` and has
    /// none): the walkers treat that as they treated a type that could not be lowered.
    pub fn lowered(&self, t: &Type, subst: &HashMap<String, Ty>) -> Option<Ty> {
        self.written.get(&crate::check::written_type_key(t)).map(|row| substitute(row, subst))
    }

    /// [net-noremote] [comptime-fields] The block a written type carries by naming an alias the
    /// checker's lowering expanded: a `noremote` or compile-time alias, directly or through other
    /// aliases. The row keeps no alias name, so this reads the written names (not entering a fn
    /// type, which blocks as a fn value).
    pub fn alias_block(&self, t: &Type) -> Option<WireBlock> {
        self.alias_block_at(t, 0)
    }

    fn alias_block_at(&self, t: &Type, depth: usize) -> Option<WireBlock> {
        if depth > 16 {
            return None;
        }
        let named = |r: &salvo_syntax::ast::TypeRef| -> Option<WireBlock> {
            if let Some(alias) = self.symbols.type_aliases.get(self.symbols.ref_key(r)) {
                if alias.noremote || alias.comptime {
                    return Some(WireBlock::NoRemote(r.name.name.clone()));
                }
                if let Some(b) = alias.alias.as_ref().and_then(|def| self.alias_block_at(def, depth + 1)) {
                    return Some(b);
                }
            }
            r.args.iter().find_map(|a| self.alias_block_at(a, depth + 1))
        };
        match t {
            Type::Named { base, .. } => named(base),
            Type::QualifiedGroup { base, .. } => self.alias_block_at(base, depth + 1),
            Type::Union { arms, .. } => arms.iter().find_map(|a| self.alias_block_at(a, depth + 1)),
            Type::Tuple { elems, .. } => elems.iter().find_map(|e| self.alias_block_at(e, depth + 1)),
            Type::Array { elem: inner, .. } | Type::Nullable { inner, .. } | Type::Spread { inner, .. } | Type::Marked { inner, .. } => self.alias_block_at(inner, depth + 1),
            Type::Literal { .. } | Type::QualifiedLiteral { .. } | Type::Fn { .. } | Type::StructArm { .. } => None,
        }
    }

    /// [net-noremote] What blocks the written type `t` from the wire, read off its row with
    /// `subst` applied and off the aliases it names; `None` for a node with no row.
    fn written_blocker(&self, t: &Type, subst: &HashMap<String, Ty>, depth: usize) -> Option<WireBlock> {
        let ty = self.lowered(t, subst)?;
        self.written_blocker_of(t, &ty, depth)
    }

    /// [`DeclEnv::written_blocker`] over the row already read: an alias's own `noremote` first, as
    /// the written type names it.
    fn written_blocker_of(&self, t: &Type, ty: &Ty, depth: usize) -> Option<WireBlock> {
        self.alias_block(t).or_else(|| wire_blocker_at(self, ty, depth))
    }
}

/// A lowered row with its type variables replaced from `subst` (a variable the substitution does
/// not hold becomes the plain name).
fn substitute(t: &Ty, subst: &HashMap<String, Ty>) -> Ty {
    if let Some(set) = t.map_set(|a| substitute(a, subst)) {
        return set;
    }
    match t.union_form() {
        UnionForm::One(Ty::Var(v)) => subst.get(v).cloned().unwrap_or_else(|| Ty::named(v)),
        UnionForm::One(Ty::Named { .. }) => t.map_named(|x| substitute(x, subst)),
        UnionForm::One(Ty::Qualified { quals, base }) => Ty::Qualified { quals: quals.clone(), base: Box::new(substitute(base, subst)) },
        UnionForm::One(Ty::Tagged { tag, payload }) => Ty::tagged(tag.clone(), substitute(payload, subst)),
        UnionForm::Arms(v) => Ty::union_of(v.iter().map(|x| substitute(x, subst)).collect()),
        UnionForm::One(Ty::Tuple(v)) => Ty::Tuple(v.iter().map(|x| substitute(x, subst)).collect()),
        UnionForm::One(Ty::Array(e)) => Ty::Array(Box::new(substitute(e, subst))),
        UnionForm::One(Ty::Fn { params, ret, contract, effects }) => Ty::Fn {
            params: params.iter().map(|x| substitute(x, subst)).collect(),
            ret: Box::new(substitute(ret, subst)),
            contract: contract.clone(),
            effects: effects.iter().map(|x| substitute(x, subst)).collect(),
        },
        UnionForm::One(other) => other.clone(),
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
pub fn effect_has_wire_form(env: &DeclEnv<'_, '_>, e: &EffectDecl) -> bool {
    let empty = HashMap::new();
    e.fns.iter().filter(|f| f.is_send).all(|f| {
        f.params
            .iter()
            .filter(|p| !p.implicit)
            .all(|p| env.lowered(&p.ty, &empty).is_some() && env.written_blocker(&p.ty, &empty, 0).is_none())
    })
}

pub fn protocol_canonical(env: &DeclEnv<'_, '_>, effect: &EffectDecl) -> String {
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
            match env.lowered(&p.ty, &generics) {
                Some(ty) => canonical_ty(env, &ty, &mut out, 0),
                None => out.push('?'),
            }
        }
        out.push_str(");");
        members.push(out);
    }
    members.sort();
    members.concat()
}

fn canonical_ty(env: &DeclEnv<'_, '_>, ty: &Ty, out: &mut String, depth: usize) {
    if depth > 8 {
        out.push_str("...");
        return;
    }
    match ty.union_form() {
        UnionForm::One(Ty::Qualified { base, .. }) => canonical_ty(env, base, out, depth),
        // [union-wire] A tag is part of what crosses the wire: the arm's name, then its payload.
        UnionForm::One(Ty::Tagged { tag, payload }) => {
            out.push_str(tag);
            if !ty.is_unit_tag() {
                out.push(':');
                canonical_ty(env, payload, out, depth)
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
                        Ty::Named { name, .. } if env.symbols.structs.contains_key(name.as_str()) => part.push_str(name),
                        // [actor-message] A protocol's message set of one message is that struct, a member by its key.
                        Ty::Subset { ceiling, .. } if ceiling.info.arms.len() == 1 && crate::union_model::message_union_effect(&ceiling.key).is_some() => {
                            if let Some(Ty::Named { name, .. }) = ceiling.info.arms.first().map(|x| x.payload.strip_quals()) {
                                part.push_str(name);
                            }
                        }
                        // A whole union of one arm is a member by its declaration's key, as on the wire.
                        Ty::Subset { ceiling, arms: held, .. } if arms.iter().filter(|x| !x.is_none_ty()).count() >= 2 && ceiling.info.arms.len() == 1 && held.len() == 1 && !ceiling.info.is_option() => part.push_str(&ceiling.key),
                        _ => {}
                    }
                    canonical_ty(env, a, &mut part, depth + 1);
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
                canonical_ty(env, e, out, depth + 1);
            }
            out.push('>');
        }
        UnionForm::One(Ty::Array(elem)) => {
            out.push('[');
            canonical_ty(env, elem, out, depth + 1);
            out.push(']');
        }
        UnionForm::One(Ty::Fn { .. }) => out.push_str("fn"),
        UnionForm::One(Ty::Var(v) | Ty::RootedVar { name: v, .. }) => out.push_str(v),
        // [type-literal] A literal is part of a protocol's meaning even though
        // it travels as its base: `"A" | "B"` and `"A" | "C"` hash apart.
        UnionForm::One(Ty::Lit(l)) => out.push_str(&l.to_string()),
        UnionForm::One(Ty::Named { name, args, .. }) => {
            if let Some(decl) = env.symbols.structs.get(name.as_str()) {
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
                    match field.ty.as_ref().and_then(|t| env.lowered(t, &subst)) {
                        Some(t) => canonical_ty(env, &t, out, depth + 1),
                        None => out.push('?'),
                    }
                }
                out.push('}');
                return;
            }
            if let Some(alias) = env.symbols.type_aliases.get(name.as_str()) {
                let subst: HashMap<String, Ty> = alias
                    .generics
                    .iter()
                    .map(|g| g.name.clone())
                    .zip(args.iter().cloned())
                    .collect();
                if let Some(def) = &alias.alias {
                    if let Some(t) = env.lowered(def, &subst) {
                        canonical_ty(env, &t, out, depth + 1);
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
                    canonical_ty(env, a, out, depth + 1);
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
