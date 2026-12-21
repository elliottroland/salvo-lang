//! [kt-union-class] A named union is one `sealed interface` per declaration,
//! with a nested `data class` per arm holding the arm's payload in `value`.
//! The IR types name the union by `Ty::Inst` (the declaration's key and
//! arguments); a subset shares its ceiling's class, and the position of an
//! arm of the type's own union is turned into the declared arm by tag, or by
//! payload type in order. A structural union is its set's interface
//! ([kt-union-set], `sets.rs`), read through the same code.

use salvo_core::ir::unions::IrUnion;
use salvo_core::types::{Ty, UnionForm};

use super::ModuleEmitter;
use crate::messages;

/// A sealed union as one IR type uses it.
pub(super) struct NamedUnion {
    /// The Kotlin path of the interface, without arguments.
    pub path: String,
    /// The instance's type arguments, rendered.
    pub args: Vec<String>,
    /// The class name of each of the type's own arms, by position.
    pub tags: Vec<String>,
    /// Which of `tags` is a unit arm, an `object`.
    pub units: Vec<bool>,
    /// The type is the union or `None` (Kotlin's `Shape?`).
    pub nullable: bool,
    /// [kt-union-set] The interface is a structural union's set: its class names are labels, not tags.
    pub set: bool,
}

impl NamedUnion {
    pub fn ty(&self) -> String {
        let q = if self.nullable { "?" } else { "" };
        if self.args.is_empty() { format!("{}{q}", self.path) } else { format!("{}<{}>{q}", self.path, self.args.join(", ")) }
    }
    pub fn ctor(&self, arm: usize) -> String {
        let c = format!("{}.{}", self.path, self.tags[arm]);
        if self.args.is_empty() || self.units[arm] { c } else { format!("{c}<{}>", self.args.join(", ")) }
    }
    pub fn star(&self, arm: usize) -> String {
        let c = format!("{}.{}", self.path, self.tags[arm]);
        if self.args.is_empty() || self.units[arm] { c } else { format!("{c}<{}>", vec!["*"; self.args.len()].join(", ")) }
    }
    pub fn star_ty(&self) -> String {
        if self.args.is_empty() { self.path.clone() } else { format!("{}<{}>", self.path, vec!["*"; self.args.len()].join(", ")) }
    }
}

/// `I | None` with `I` a union instance, as the optional of that instance
/// over the flat view (how `unions::instance` writes `Shape?`).
pub(super) fn flat_optional(t: &Ty) -> Ty {
    if let Some(arms) = t.set_arms() {
        if let [Ty::Inst { key, args, view }, n] | [n, Ty::Inst { key, args, view }] = arms {
            if n.is_none_ty() && !key.is_empty() && key != salvo_core::types::ANON_SET_KEY {
                if let Some(xs) = view.inst_arms() {
                    return Ty::inst(key.clone(), args.clone(), salvo_core::types::InstView::arms(xs.iter().cloned().chain(std::iter::once(Ty::none())).collect()));
                }
            }
        }
    }
    t.clone()
}

/// The tag an erased arm carries (a tag kept on an erasure clash).
fn arm_tag(t: &Ty) -> Option<&str> {
    match t {
        Ty::Tagged { tag, .. } => Some(tag),
        Ty::Qualified { quals, .. } => quals.first().map(|q| q.name.as_str()).filter(|n| *n != "Mut" && !salvo_core::types::is_proj_name(n)),
        _ => None,
    }
}

/// Kotlin names for a declaration's type parameters.
fn kt_params(params: &[String]) -> Vec<String> {
    params
        .iter()
        .enumerate()
        .map(|(i, p)| if p.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && p.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) { p.clone() } else { format!("T{}", i + 1) })
        .collect()
}

/// A declared arm with no payload: one value, an `object`.
pub(super) fn is_unit(decl_payload: &Ty) -> bool {
    decl_payload.strip_quals().is_none_ty()
}

pub(super) fn class_name(tag: &str) -> String {
    if crate::emit::KOTLIN_KEYWORDS.contains(&tag) { format!("`{tag}`") } else { tag.to_string() }
}

impl<'a, 'p> ModuleEmitter<'a, 'p> {
    /// Whether the union declared under `key` is a sealed interface: every
    /// instance of it is free of the host paths and of unit and literal arms.
    pub(super) fn is_sealed_decl(&mut self, key: &str) -> bool {
        // [kt-message-union] A `message[E]` is no sealed interface: its value is the struct.
        if salvo_core::union_model::message_union_effect(key).is_some() {
            return false;
        }
        if let Some(&b) = self.s.named_decls.get(key) {
            return b;
        }
        let mut any = false;
        let mut ok = true;
        for u in self.s.ir.unions.unions.iter().filter(|u| u.key == key) {
            any = true;
            // `positional_only` and `borrowed` are Rust's: a Kotlin value is a
            // reference whatever lends it.
            ok &= u.key != salvo_syntax::known::OPTION_TYPE
                && u.arms.len() >= 2
                && !u.decl_payloads.iter().any(salvo_core::literal::mentions_lit)
                && !u.arms.iter().any(|a| a.literal || salvo_core::literal::mentions_lit(&a.payload));
        }
        let b = any && ok;
        self.s.named_decls.insert(key.to_string(), b);
        b
    }

    fn table_of(&self, key: &str, args: &[Ty]) -> Option<&'p IrUnion> {
        let ir = self.s.ir;
        ir.unions.unions.iter().find(|u| u.key == key && u.args == args).or_else(|| ir.unions.unions.iter().find(|u| u.key == key))
    }

    /// The sealed union `ty` is, if it is one.
    pub(super) fn sealed(&mut self, ty: &Ty) -> Option<NamedUnion> {
        // [kt-union-set] A bare union met outside the walked IR (a boundary's or a factory's type) is its set.
        if ty.strip_quals().is_anon_set() {
            let r = self.s.resolver.canonical(ty.strip_quals());
            if matches!(r, Ty::Inst { .. }) && !r.is_anon_set() {
                return self.sealed(&r);
            }
        }
        if matches!(ty.strip_quals(), Ty::Subset { .. } | Ty::Free { .. }) {
            let erased = salvo_core::ir::build::erase(ty.strip_quals());
            // An optional of no instance is no sealed union (and erases to itself).
            return if erased.is_bare_option() { None } else { self.sealed(&erased) };
        }
        if ty.strip_quals().is_anon_set() {
            let flat = flat_optional(ty.strip_quals());
            if matches!(flat, Ty::Inst { .. }) && !flat.is_anon_set() {
                return self.sealed(&flat);
            }
        }
        let Ty::Inst { key, args, view } = ty.strip_quals() else { return None };
        if key.is_empty() || !self.is_sealed_decl(key) {
            return None;
        }
        // [union-recursive] A recursive position names the whole union: every arm of its table.
        if ty.strip_quals().is_recursive_ref() {
            let u = self.table_of(key, args)?;
            let tags = u.arms.iter().map(|a| class_name(&a.tag)).collect();
            let units = u.decl_payloads.iter().map(is_unit).collect();
            let erased = self.s.erased.is_erased(salvo_core::typekey::plain(key));
            let args: Vec<String> = if erased { Vec::new() } else { args.iter().filter(|a| !matches!(a, Ty::FnName(_))).cloned().collect::<Vec<_>>().iter().map(|a| self.ty(a)).collect() };
            return Some(NamedUnion { path: self.type_path(key), args, tags, units, nullable: false, set: self.s.sets.contains(key) });
        }
        let u = self.table_of(key, args)?;
        let view_arms: Vec<&Ty> = view.value_arms();
        // [union-recursive] A recursive union held whole: its view may spell a self-reference
        // expanded a level down, where the class names the union, so the table decides.
        if u.recursive && view_arms.len() == u.arms.len() && !view.has_none_arm() {
            let tags = u.arms.iter().map(|a| class_name(&a.tag)).collect();
            let units = u.decl_payloads.iter().map(is_unit).collect();
            let erased = self.s.erased.is_erased(salvo_core::typekey::plain(key));
            let args: Vec<String> = if erased { Vec::new() } else { args.iter().filter(|a| !matches!(a, Ty::FnName(_))).cloned().collect::<Vec<_>>().iter().map(|a| self.ty(a)).collect() };
            return Some(NamedUnion { path: self.type_path(key), args, tags, units, nullable: false, set: self.s.sets.contains(key) });
        }
        let mut tags = Vec::new();
        let mut units = Vec::new();
        let mut used = vec![false; u.arms.len()];
        let mut from = 0usize;
        for a in &view_arms {
            // By tag; else the first unused arm of that payload, in order. An arm
            // taken twice is never chosen: two view arms are two declared arms.
            let at = match arm_tag(a) {
                Some(tag) if u.arms.iter().any(|x| x.tag == tag) => u.arms.iter().position(|x| x.tag == tag),
                _ => {
                    let a = a.strip_quals();
                    let fits = |k: usize| u.arms[k].payload.strip_quals() == a || u.arms[k].payload.strip_quals().untag() == a.untag();
                    (from..u.arms.len()).find(|&k| !used[k] && fits(k)).or_else(|| (0..u.arms.len()).find(|&k| !used[k] && fits(k)))
                }
            };
            let at = at.filter(|&k| !used[k]);
            let Some(k) = at else {
                self.error(messages::kt_ir_unrenderable_type(ty));
                return None;
            };
            used[k] = true;
            from = k + 1;
            // An arm held otherwise than the declaration holds it (`Mut Str` where
            // the union has `Str`: a builder, not a string) is not this
            // union's class: the type stays positional.
            // A table of other arguments (none was recorded for these) holds the declaration's
            // payload at its own: the arm is compared with the declaration's at these.
            let held = if u.args.as_slice() == args.as_slice() {
                u.arms[k].payload.clone()
            } else {
                let at: std::collections::HashMap<String, Ty> = u.params.iter().cloned().zip(args.iter().cloned()).collect();
                super::subst_ty_raw(&u.decl_payloads[k], &at)
            };
            if !is_unit(&u.decl_payloads[k]) && self.ty(a.untag_tags()) != self.ty(&held) {
                return None;
            }
            tags.push(class_name(&u.arms[k].tag));
            units.push(is_unit(&u.decl_payloads[k]));
        }
        let erased = self.s.erased.is_erased(salvo_core::typekey::plain(key));
        let args: Vec<String> = if erased { Vec::new() } else { args.iter().filter(|a| !matches!(a, Ty::FnName(_))).cloned().collect::<Vec<_>>().iter().map(|a| self.ty(a)).collect() };
        let path = self.type_path(key);
        Some(NamedUnion { path, args, tags, units, nullable: view.has_none_arm(), set: self.s.sets.contains(key) })
    }

    /// `ty`'s arm `arm` as a pattern for `is` and `as`: the arm's class with
    /// every argument starred.
    pub(super) fn arm_star(&mut self, ty: &Ty, arm: usize) -> String {
        if let Some(n) = self.sealed(ty) {
            return n.star(arm);
        }
        if let Some(star) = self.free_star(ty, arm) {
            return star;
        }
        let _ = arm;
        self.s.positional(ty.strip_quals().value_arms().len())
    }

    /// `ty` as the interface with every argument starred.
    pub(super) fn union_star(&mut self, ty: &Ty) -> String {
        if let Some(n) = self.sealed(ty) {
            return n.star_ty();
        }
        if self.free(ty).is_some() {
            return "Any".to_string();
        }
        self.s.positional(ty.strip_quals().value_arms().len())
    }

    /// The sealed interface of a declaration, and its arm classes.
    pub(super) fn sealed_decl(&mut self, key: &str, name: &str) -> Option<String> {
        if !self.is_sealed_decl(key) {
            return None;
        }
        let u = self.s.ir.unions.unions.iter().find(|u| u.key == key)?;
        let saved = std::mem::replace(&mut self.qualify, true);
        // A declaration's parameters may be the compiler's (`#arm0`): Kotlin's are named for their position then.
        let params: Vec<String> = kt_params(&u.params);
        let rename: std::collections::HashMap<String, Ty> = u.params.iter().zip(&params).filter(|(a, b)| a != b).map(|(a, b)| (a.clone(), Ty::Var(b.clone()))).collect();
        let payloads: Vec<Ty> = u.decl_payloads.iter().map(|p| super::subst_ty_raw(p, &rename)).collect();
        let list = if params.is_empty() { String::new() } else { format!("<{}>", params.join(", ")) };
        let decl_list = if params.is_empty() { String::new() } else { format!("<{}>", params.iter().map(|p| format!("out {p}")).collect::<Vec<_>>().join(", ")) };
        let nothing = if params.is_empty() { String::new() } else { format!("<{}>", vec!["kotlin.Nothing"; params.len()].join(", ")) };
        // [kt-union-class] The interface is written by its last segment: its namespace's `object` holds it.
        let plain = salvo_core::typekey::plain(name).rsplit('.').next().unwrap_or(name).to_string();
        let mut out = format!("\nsealed interface {plain}{decl_list} {{\n    val value: Any?\n");
        for (a, p) in u.arms.iter().zip(&payloads) {
            let cls = class_name(&a.tag);
            if is_unit(p) {
                // A unit arm is one value; `Done(Unit)` is it too, so every arm builds alike.
                out.push_str(&format!(
                    "    data object {cls} : {plain}{nothing} {{\n        override val value: kotlin.Any? get() = kotlin.Unit\n        operator fun invoke(@Suppress(\"UNUSED_PARAMETER\") value: kotlin.Unit): {cls} = this\n    }}\n"
                ));
                continue;
            }
            let payload = self.ty(p);
            // The arms are invariant (a payload may use a parameter invariantly); the interface is `out`, so `Ok<Int, Nothing>` is a `Result<Int, Str>`.
            // [kt-trace-hidden-field] std's `Result` keeps a caught failure's trace beside its `Err`'s
            // payload, in the body: the data class's equality, hashing and text ignore it.
            if key == salvo_syntax::known::RESULT_TYPE && a.tag == "Err" {
                self.s.needs_throw.set(true);
                out.push_str(&format!(
                    "    data class {cls}{list}(override val value: {payload}) : {plain}{list}, salvo.Traced {{\n        override var trace: salvo.Trace? = null\n        override fun retraced(t: salvo.Trace?): salvo.Traced {{\n            val copy = {cls}{list}(value)\n            copy.trace = t\n            return copy\n        }}\n    }}\n"
                ));
                continue;
            }
            out.push_str(&format!("    data class {cls}{list}(override val value: {payload}) : {plain}{list}\n"));
        }
        out.push_str("}\n");
        self.qualify = saved;
        Some(out)
    }

    /// [kt-wire] The codec of a sealed union: the arm's tag as a `Str`, then
    /// the payload. Recorded to be written beside the unions.
    pub(super) fn sealed_codec(&mut self, ty: &Ty, allow: Option<Vec<String>>) -> Option<String> {
        let outer = std::mem::replace(&mut self.qualify, true);
        let r = self.sealed_codec_inner(ty, allow);
        self.qualify = outer;
        r
    }

    fn sealed_codec_inner(&mut self, ty: &Ty, allow: Option<Vec<String>>) -> Option<String> {
        let n = self.sealed(ty)?;
        let Ty::Inst { key, args, .. } = ty.strip_quals() else { return None };
        let u = self.table_of(key, args)?;
        let stem = format!("{}Codec", n.path.replace('.', "_"));
        let full = format!("salvo.unions.{stem}");
        if !self.s.named_codecs.contains_key(&stem) {
            // [union-recursive] An arm that names the union asks for this codec again: it is taken before the arms are walked.
            self.s.named_codecs.insert(stem.clone(), String::new());
            let params = kt_params(&u.params);
            let rename: std::collections::HashMap<String, Ty> = u.params.iter().zip(&params).filter(|(a, b)| a != b).map(|(a, b)| (a.clone(), Ty::Var(b.clone()))).collect();
            let mut enc = String::new();
            let mut dec = String::new();
            let path = n.path.clone();
            for (a, p) in u.arms.iter().zip(u.decl_payloads.iter().map(|p| super::subst_ty_raw(p, &rename)).collect::<Vec<_>>()) {
                let cls = class_name(&a.tag);
                // [union-wire] An arm is its tag's name, then its payload.
                let tag = format!("{:?}", a.tag);
                if is_unit(&p) {
                    enc.push_str(&format!("            is {path}.{cls} -> salvo.StrCodec.enc({tag}, out)\n"));
                    dec.push_str(&format!("            {tag} -> {path}.{cls}\n"));
                    continue;
                }
                let c = self.codec(&p);
                enc.push_str(&format!("            is {path}.{cls} -> {{ salvo.StrCodec.enc({tag}, out); {c}.enc(v.value, out) }}\n"));
                dec.push_str(&format!("            {tag} -> {path}.{cls}({c}.dec(inp))\n"));
            }
            let mut ctor: Vec<String> = params.iter().map(|p| format!("private val __c_{p}_: salvo.WireCodec<{p}>")).collect();
            ctor.push("private val allow: Set<String>? = null".to_string());
            let tyargs = if params.is_empty() { String::new() } else { format!("<{}>", params.join(", ")) };
            let text = format!(
                "class {stem}{tyargs}({}) : salvo.WireCodec<{path}{tyargs}> {{\n    override fun enc(v: {path}{tyargs}, out: salvo.WireOut) {{\n        when (v) {{\n{enc}        }}\n    }}\n    override fun dec(inp: salvo.WireIn): {path}{tyargs} {{\n        val __tag_ = salvo.StrCodec.dec(inp)\n        if (allow != null && __tag_ !in allow) throw salvo.WireError()\n        return when (__tag_) {{\n{dec}            else -> throw salvo.WireError()\n        }}\n    }}\n}}\n",
                ctor.join(", ")
            );
            self.s.named_codecs.insert(stem.clone(), text);
        }
        let cs: Vec<String> = n.args.iter().zip(args).map(|(_, a)| self.codec(a)).collect();
        let mut cs = cs;
        if let Some(a) = allow {
            cs.push(format!("allow = setOf({})", a.iter().map(|n| format!("{n:?}")).collect::<Vec<_>>().join(", ")));
        }
        let c = if cs.is_empty() { format!("{full}()") } else { format!("{full}({})", cs.join(", ")) };
        Some(if n.nullable { format!("salvo.OptCodec({c})") } else { c })
    }
}

impl<'a, 'p> ModuleEmitter<'a, 'p> {
    /// [kt-union-bridge] `code`, of type `from`, where a `to` is expected that
    /// Kotlin spells another way: a sealed union and the positional union of
    /// the same arms (the IR calls them one type, since their arms are), or
    /// two sealed unions. Arm by arm, each pairing proved by tag, by a type
    /// only one arm on each side has, or by position where every arm's Kotlin
    /// type tells it apart; anything else is a codegen error. `code` when no
    /// bridge is needed.
    pub(super) fn bridge(&mut self, code: &str, from: &Ty, to: &Ty) -> String {
        let (fs, ts) = (self.sealed(from), self.sealed(to));
        match (&fs, &ts) {
            (None, None) => return code.to_string(),
            (Some(a), Some(b)) if a.path == b.path => return code.to_string(),
            _ => {}
        }
        // `None` into an optional union is Kotlin's `null` on either side; a
        // `Never` (a branch that throws or returns) has no value to convert.
        if matches!(from.strip_quals(), Ty::Never) || (from.strip_quals().is_none_ty() && to.strip_quals().has_none_arm()) {
            return code.to_string();
        }
        let (from, to) = (&flat_optional(from.strip_quals()), &flat_optional(to.strip_quals()));
        let from_arms: Vec<Ty> = from.value_arms().into_iter().cloned().collect();
        let to_arms: Vec<Ty> = to.value_arms().into_iter().cloned().collect();
        // A side that is no union class at all (a bare payload, an `Int?`) has
        // no arm to match: the value is neither passed nor guessed at.
        let wrapper = |sealed: bool, arms: &[Ty]| sealed || arms.len() >= 2;
        if !wrapper(fs.is_some(), &from_arms) || !wrapper(ts.is_some(), &to_arms) {
            self.error(messages::kt_ir_unrenderable_type(to));
            return code.to_string();
        }
        // The IR's type of a value read through a narrowing or an arm payload
        // may name the positional union where the value is the sealed one: the
        // value is taken as it is when it already is the sealed target (tested
        // as `Any?`, so Kotlin allows every test). A positional target is never
        // taken so, since a positional value says nothing of its arms' order.
        let target = self.ty(to);
        let mut cases = Vec::new();
        if from.has_none_arm() || to.has_none_arm() {
            cases.push("null -> null".to_string());
        }
        if ts.is_some() {
            let whole = self.union_star(to);
            cases.push(format!("is {whole} -> it"));
        }
        let keys = |me: &mut Self, n: Option<&NamedUnion>, arms: &[Ty]| -> Option<Vec<BridgeArm>> {
            // A sealed side's tags follow its view's arms; any other count
            // would align a tag with the wrong arm.
            if n.is_some_and(|n| n.tags.len() != arms.len()) {
                return None;
            }
            Some(
                arms.iter()
                    .enumerate()
                    .map(|(i, a)| BridgeArm {
                        ty: a.clone(),
                        tag: match n {
                            // A set's classes are its labels: an arm's own tag pairs only where it is its class's name.
                            Some(n) if n.set => arm_tag(a).map(class_name).filter(|t| *t == n.tags[i]),
                            Some(n) => Some(n.tags[i].clone()),
                            None => arm_tag(a).map(class_name),
                        },
                        kt: me.ty(a),
                    })
                    .collect(),
            )
        };
        let (fk, tk) = (keys(self, fs.as_ref(), &from_arms), keys(self, ts.as_ref(), &to_arms));
        let Some(map) = fk.zip(tk).and_then(|(fk, tk)| pair_arms(&fk, &tk)) else {
            self.error(messages::kt_ir_unrenderable_type(to));
            return code.to_string();
        };
        for (i, a) in from_arms.iter().enumerate() {
            let pat = self.arm_star(from, i);
            let Some((ctor, _)) = self.union_arm(to, map[i]) else {
                self.error(messages::kt_ir_unrenderable_type(to));
                return code.to_string();
            };
            let at = self.ty(a);
            // [kt-free-union] A free union's member is its own object; any other arm holds it in `value`.
            let read = self.arm_value(from, i);
            let built = format!("{ctor}(it{read} as {at})");
            // [kt-trace-hidden-field] A `Result`'s `Err` keeps its trace across the conversion.
            let built = if self.traced_arm(from, i) && self.traced_arm(to, map[i]) { format!("salvo.carryTrace(it, {built})") } else { built };
            cases.push(format!("is {pat} -> {built}"));
        }
        cases.push("else -> throw IllegalStateException(\"salvo: unreachable union arm\")".to_string());
        format!("((({code}) as Any?).let {{ when (it) {{ {} }} }} as {target})", cases.join("; "))
    }
}

/// One union arm as `bridge` pairs it: its IR type, the tag its side knows
/// (every declared tag on a sealed side, a kept tag on a positional one), and
/// its Kotlin type.
#[derive(Clone, Debug)]
struct BridgeArm {
    ty: Ty,
    tag: Option<String>,
    kt: String,
}

/// [kt-union-bridge] Which arm of `to` each arm of `from` is, or `None` when
/// some arm's partner cannot be proved: never by position alone, never by a
/// match another arm shares, and never two arms into one.
fn pair_arms(from: &[BridgeArm], to: &[BridgeArm]) -> Option<Vec<usize>> {
    // Two arms of one side under one tag tell nothing apart by tag.
    let unique = |v: &[BridgeArm], t: &str| v.iter().filter(|x| x.tag.as_deref() == Some(t)).count() == 1;
    // The tags of `from[i]` and `to[j]` do not contradict each other.
    let agree = |i: usize, j: usize| match (&from[i].tag, &to[j].tag) {
        (Some(a), Some(b)) => a == b,
        _ => true,
    };
    // The one arm of `to` that `same` accepts for `from[i]`, when `from[i]` is
    // also the one arm of `from` it accepts for that `to` arm.
    let sole = |i: usize, same: &dyn Fn(&Ty, &Ty) -> bool| -> Option<usize> {
        let mut hits = (0..to.len()).filter(|&j| same(&from[i].ty, &to[j].ty));
        let j = hits.next()?;
        let twin = hits.next().is_some() || from.iter().filter(|o| same(&o.ty, &to[j].ty)).count() != 1;
        (!twin && agree(i, j)).then_some(j)
    };
    let same_ty = |x: &Ty, y: &Ty| x == y;
    // The same value under other roots (`Str in ?l` and `Str in ?root`): a projection stays one.
    let same_proj = |x: &Ty, y: &Ty| x.is_proj() == y.is_proj() && x.strip_top_proj() == y.strip_top_proj();
    // Position decides only where the Kotlin spelling identifies it: the arms
    // render pairwise distinct on each side and alike in order.
    let distinct = |v: &[BridgeArm]| v.iter().enumerate().all(|(i, a)| v[i + 1..].iter().all(|b| a.kt != b.kt));
    let aligned = from.len() == to.len() && distinct(from) && distinct(to) && (0..from.len()).all(|i| from[i].kt == to[i].kt && agree(i, i));
    let mut map = Vec::with_capacity(from.len());
    for i in 0..from.len() {
        let by_tag = from[i]
            .tag
            .as_deref()
            .filter(|t| unique(from, t) && unique(to, t))
            .and_then(|t| to.iter().position(|x| x.tag.as_deref() == Some(t)));
        let j = match by_tag {
            // One tag on two payloads is two arms, not a pairing.
            Some(j) if from[i].kt != to[j].kt => return None,
            Some(j) => j,
            None => sole(i, &same_ty).or_else(|| sole(i, &same_proj)).or_else(|| aligned.then_some(i))?,
        };
        map.push(j);
    }
    // Two arms sent to one arm would lose which one the value was.
    let mut seen = vec![false; to.len()];
    for &j in &map {
        if std::mem::replace(&mut seen[j], true) {
            return None;
        }
    }
    Some(map)
}

#[cfg(test)]
mod tests {
    use super::{pair_arms, BridgeArm};
    use salvo_core::types::{Qual, Ty};

    /// [generic-union-span] An optional whose one arm is an anonymous set (`T?` at `T = A | B`)
    /// stays one arm beside `None`: only a declared instance's optional is flattened.
    #[test]
    fn an_anonymous_set_arm_beside_none_is_not_flattened() {
        let ab = Ty::anon_union(vec![Ty::named("A"), Ty::named("B")]);
        let opt = Ty::anon_union(vec![ab, Ty::none()]);
        assert_eq!(super::flat_optional(&opt).union_arms().map(<[Ty]>::len), Some(2));
    }

    fn arm(ty: Ty, tag: Option<&str>) -> BridgeArm {
        let kt = match ty.strip_quals() {
            Ty::Named { name, .. } if name == "Str" => "String".to_string(),
            Ty::Named { name, .. } => name.clone(),
            other => format!("{other}"),
        };
        BridgeArm { ty, tag: tag.map(str::to_string), kt }
    }

    fn str_in(root: &str) -> Ty {
        Ty::Qualified {
            quals: vec![Qual { name: "proj".into(), args: vec![], links: vec![Ty::Link(vec![Ty::RootSlot(root.into())])], effect: false }],
            base: Box::new(Ty::named("Str")),
        }
    }

    // [kt-union-bridge]
    #[test]
    fn tags_pair_arms_of_one_payload_in_any_order() {
        let from = [arm(Ty::named("Str"), Some("View")), arm(Ty::named("Str"), Some("Owned"))];
        let to = [arm(Ty::named("Str"), Some("Owned")), arm(Ty::named("Str"), Some("View"))];
        assert_eq!(pair_arms(&from, &to), Some(vec![1, 0]));
    }

    // [kt-union-bridge]
    #[test]
    fn untagged_arms_of_one_payload_are_refused() {
        let from = [arm(Ty::named("Str"), Some("View")), arm(Ty::named("Str"), Some("Owned"))];
        let to = [arm(Ty::named("Str"), None), arm(Ty::named("Str"), None)];
        assert_eq!(pair_arms(&from, &to), None);
    }

    // [kt-union-bridge]
    #[test]
    fn two_projections_of_one_payload_are_refused() {
        let from = [arm(str_in("a"), None), arm(str_in("b"), None)];
        let to = [arm(str_in("c"), None), arm(str_in("d"), None)];
        assert_eq!(pair_arms(&from, &to), None);
    }

    // [kt-union-bridge]
    #[test]
    fn one_projection_pairs_under_another_root() {
        let from = [arm(str_in("a"), None), arm(Ty::named("Int"), None)];
        let to = [arm(Ty::named("Int"), None), arm(str_in("c"), None)];
        assert_eq!(pair_arms(&from, &to), Some(vec![1, 0]));
    }

    // [kt-union-bridge]
    #[test]
    fn a_tag_over_another_payload_is_refused() {
        let from = [arm(Ty::named("Int"), Some("Ok")), arm(Ty::named("Str"), Some("Err"))];
        let to = [arm(Ty::named("Str"), Some("Ok")), arm(Ty::named("Str"), Some("Err"))];
        assert_eq!(pair_arms(&from, &to), None);
    }

    // [kt-union-bridge]
    #[test]
    fn two_arms_into_one_are_refused() {
        let from = [arm(Ty::named("Int"), Some("A")), arm(Ty::named("Int"), Some("B"))];
        let to = [arm(Ty::named("Int"), Some("A")), arm(Ty::named("Str"), Some("C"))];
        // `B` has no partner by tag, and `Int` is two arms of `from`.
        assert_eq!(pair_arms(&from, &to), None);
    }

    // [kt-union-bridge]
    #[test]
    fn a_subset_pairs_into_its_ceiling_and_a_wider_union_does_not() {
        let small = [arm(Ty::named("Int"), Some("Good")), arm(Ty::named("Str"), Some("Bad"))];
        let wide = [arm(Ty::named("Int"), Some("Good")), arm(Ty::named("Str"), Some("Bad")), arm(Ty::named("Bool"), Some("Unsure"))];
        assert_eq!(pair_arms(&small, &wide), Some(vec![0, 1]));
        assert_eq!(pair_arms(&wide, &small), None);
    }

    // [kt-union-bridge]
    #[test]
    fn distinct_renders_pair_by_position() {
        let from = [arm(Ty::named("Int"), None), arm(Ty::named("Long"), None)];
        let to = [arm(Ty::named("Int"), None), arm(Ty::named("Long"), None)];
        assert_eq!(pair_arms(&from, &to), Some(vec![0, 1]));
    }
}


impl<'a, 'p> ModuleEmitter<'a, 'p> {
    /// [kt-union-class] The sealed union `from` (an optional instance) is without its `None`,
    /// when `to` names the same arms positionally.
    pub(super) fn narrowed_sealed(&mut self, from: &Ty, to: &Ty) -> Option<Ty> {
        let Ty::Inst { key, args, view } = from.strip_quals() else { return None };
        if !to.strip_quals().is_anon_set() || to.strip_quals().has_none_arm() || !view.has_none_arm() || self.sealed(to).is_some() {
            return None;
        }
        let arms: Vec<Ty> = view.value_arms().into_iter().cloned().collect();
        let whole = Ty::inst(key.clone(), args.clone(), salvo_core::types::InstView::arms(arms.clone()));
        let to_arms: Vec<Ty> = to.strip_quals().value_arms().into_iter().cloned().collect();
        self.same_sealed_arms(&whole, &arms, &to_arms).then_some(whole)
    }

    /// [kt-union-class] Whether `from`, a sealed union, and the positional arms `to` are
    /// one union arm for arm but for projections (which Kotlin does not hold): the
    /// same tag, `Mut` alike, and the payload alike, a self-reference of a
    /// recursive union matching however far the other side spells it out.
    pub(super) fn same_sealed_arms(&mut self, from: &Ty, from_arms: &[Ty], to: &[Ty]) -> bool {
        let Some(key) = from.instance().map(|(k, _)| k.to_string()).or_else(|| match from.strip_quals() {
            Ty::Subset { ceiling, .. } => Some(ceiling.key.clone()),
            _ => None,
        }) else {
            return false;
        };
        if self.sealed(from).is_none() || from_arms.len() != to.len() || to.len() < 2 {
            return false;
        }
        from_arms.iter().zip(to).all(|(a, b)| arm_tag(a) == arm_tag(b) && loose_eq(a, b, &key))
    }
}

/// `a` and `b` alike but for projections; a reference to the union `key` matches
/// that union spelled at any depth.
fn loose_eq(a: &Ty, b: &Ty, key: &str) -> bool {
    if a.is_mut() != b.is_mut() {
        return false;
    }
    let names_self = |t: &Ty| match t {
        Ty::Named { name, .. } => name == key,
        Ty::Inst { key: k, .. } => k == key,
        _ => false,
    };
    let (x, y) = (a.strip_quals(), b.strip_quals());
    let spelled = |t: &Ty| names_self(t) || matches!(t.flat_union_form(), UnionForm::Arms(_) | UnionForm::One(Ty::Inst { .. }));
    if (names_self(x) && spelled(y)) || (names_self(y) && spelled(x)) {
        return true;
    }
    let each = |xs: &[Ty], ys: &[Ty]| xs.len() == ys.len() && xs.iter().zip(ys).all(|(p, q)| loose_eq(p, q, key));
    match (&*x.flat_view(), &*y.flat_view()) {
        (Ty::Named { name: n, args: xs, .. }, Ty::Named { name: m, args: ys, .. }) => n == m && each(xs, ys),
        (p, q) if p.set_arms().is_some() && q.set_arms().is_some() => each(p.set_arms().unwrap_or_default(), q.set_arms().unwrap_or_default()),
        (Ty::Tuple(xs), Ty::Tuple(ys)) => each(xs, ys),
        (Ty::Array(p), Ty::Array(q)) => loose_eq(p, q, key),
        (Ty::Tagged { tag: s, payload: p }, Ty::Tagged { tag: t, payload: q }) => s == t && loose_eq(p, q, key),
        _ => x == y,
    }
}
