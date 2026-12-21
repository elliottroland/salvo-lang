//! [kt-ir] [kt-actor] Actors over the IR: the wire codecs per type, the
//! message classes and codec per actor interface, the dispatch body per actor
//! impl, and the scheduler primitives (IR record §6, §9 decision 2: the codecs
//! and the dispatch body are the backend's for now).

use std::collections::HashMap;

use salvo_core::types::Ty;
use salvo_core::ir::{Decl, Expr, ExprKind, FnDecl, ImplDecl, InterfaceDecl, ReplyTarget, StructDecl};

use super::{kt_local, ModuleEmitter};
use crate::emit::{kotlin_package, kt_ident};
use crate::messages;

impl<'a, 'p> ModuleEmitter<'a, 'p> {
    /// [kt-wire] The codec expression of a type.
    pub(super) fn codec(&mut self, ty: &Ty) -> String {
        if salvo_core::literal::mentions_lit(ty) {
            return self.codec(&salvo_core::literal::collapse_ty(ty));
        }
        match &*ty.flat_view() {
            Ty::Qualified { quals, base } => {
                if quals.iter().any(|q| q.name == "Mut") {
                    if let Ty::Named { name, args, .. } = base.as_ref() {
                        if name == "List" && args.len() == 1 {
                            let inner = self.codec(&args[0]);
                            return format!("salvo.MutListCodec({inner})");
                        }
                        if name == "Str" {
                            return "salvo.MutStrCodec".to_string();
                        }
                    }
                }
                self.codec(base)
            }
            Ty::Var(name) | Ty::RootedVar { name, .. } => format!("__c_{name}_"),
            Ty::Array(elem) => format!("salvo.MutListCodec({})", self.codec(elem)),
            Ty::Tuple(elems) => {
                let cs: Vec<String> = elems.iter().map(|e| self.codec(e)).collect();
                match cs.len() {
                    2 => format!("salvo.PairCodec({})", cs.join(", ")),
                    3 => format!("salvo.TripleCodec({})", cs.join(", ")),
                    n => {
                        self.error(messages::kt_wire_no_tuple_codec(n));
                        "salvo.UnitCodec".to_string()
                    }
                }
            }
            Ty::Inst { .. } => {
                let allow = self.pending_allow.take();
                if let Some(c) = self.sealed_codec(ty, allow.clone()) {
                    return c;
                }
                if let Some(c) = self.free_codec(ty, allow.clone()) {
                    return c;
                }
                let arms: Vec<Ty> = ty.value_arms().into_iter().cloned().collect();
                let inner = match arms.len() {
                    0 => "salvo.UnitCodec".to_string(),
                    1 => self.codec(&arms[0]),
                    // [kt-union-positional] Every union of several arms has an interface, whose codec is above.
                    n => self.s.positional(n),
                };
                self.optional_codec(ty, &arms, inner)
            }
            Ty::Named { name, args, .. } => match name.as_str() {
                "Bool" => "salvo.BoolCodec".into(),
                "Byte" => "salvo.ByteCodec".into(),
                "Int" => "salvo.IntCodec".into(),
                "Long" => "salvo.LongCodec".into(),
                "Float" => "salvo.FloatCodec".into(),
                "Double" => "salvo.DoubleCodec".into(),
                "Char" => "salvo.CharCodec".into(),
                "Str" => "salvo.StrCodec".into(),
                "Bytes" => "salvo.BytesCodec".into(),
                "None" => "salvo.UnitCodec".into(),
                "Eff" => "salvo.EffCodec".into(),
                "Reply" => "salvo.ReplyCodec".into(),
                "List" if args.len() == 1 => format!("salvo.ListCodec({})", self.codec(&args[0])),
                _ => {
                    if let Some(alias) = self.s.symbols.type_aliases.get(name.as_str()).copied() {
                        let subst: HashMap<String, Ty> = alias.generics.iter().map(|g| g.name.clone()).zip(args.iter().cloned()).collect();
                        if let Some(def) = &alias.alias {
                            if let Some(t) = self.s.env().lowered(def, &subst) {
                                return self.codec(&t);
                            }
                        }
                    }
                    if self.s.symbols.structs.contains_key(name.as_str()) {
                        let codec = self.struct_codec_name(name);
                        // [effect-generic-decl] an erased struct's codec is an object.
                        if args.is_empty() || self.s.erased.is_erased(salvo_core::typekey::plain(name)) {
                            return codec;
                        }
                        let cs: Vec<String> = args.iter().map(|a| self.codec(a)).collect();
                        return format!("{codec}({})", cs.join(", "));
                    }
                    self.error(messages::kt_wire_no_codec(&name));
                    "salvo.UnitCodec".to_string()
                }
            },
            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) => "salvo.UnitCodec".to_string(),
            _ => "salvo.UnitCodec".to_string(),
        }
    }

    /// [union-wire] The codec of a value of `ty` that admits only what `allow` says: a subset's
    /// arms by name, a union of literals by value, through lists, optionals and tuples.
    pub(super) fn codec_allowed(&mut self, ty: &Ty, allow: Option<&salvo_core::abi::Allow>) -> String {
        use salvo_core::abi::Allow as A;
        let Some(allow) = allow else { return self.codec(ty) };
        let base = ty.strip_quals().clone();
        match allow {
            A::Names(names) => {
                self.pending_allow = Some(names.clone());
                let c = self.codec(ty);
                self.pending_allow = None;
                c
            }
            A::Lits(lits) => {
                let inner = self.codec(ty);
                let values: Vec<String> = lits.iter().map(crate::emit::kt_literal).collect();
                format!("salvo.OneOfCodec({inner}, setOf<kotlin.Any?>({}))", values.join(", "))
            }
            A::Refuse => {
                let c = self.codec(ty);
                format!("salvo.RefusedCodec({c})")
            }
            A::Struct { args: allows, .. } => match &base {
                Ty::Named { name, args, .. } if self.s.symbols.structs.contains_key(name.as_str()) && !args.is_empty() && !self.s.erased.is_erased(salvo_core::typekey::plain(name)) => {
                    let codec = self.struct_codec_name(name);
                    let cs: Vec<String> = args.iter().enumerate().map(|(i, a)| self.codec_allowed(a, allows.get(i).and_then(Option::as_ref))).collect();
                    format!("{codec}({})", cs.join(", "))
                }
                _ => {
                    self.error(messages::kt_wire_no_codec(&base));
                    "salvo.UnitCodec".to_string()
                }
            },
            A::List(inner) if matches!(&base, Ty::Array(_)) => {
                let Ty::Array(elem) = &base else { unreachable!() };
                let e = self.codec_allowed(elem, Some(inner));
                format!("salvo.MutListCodec({e})")
            }
            A::List(inner) => match &base {
                Ty::Named { name, args, .. } if name == "List" && args.len() == 1 => {
                    let e = self.codec_allowed(&args[0], Some(inner));
                    let mutable = ty.quals().iter().any(|q| q.name == "Mut");
                    format!("salvo.{}ListCodec({e})", if mutable { "Mut" } else { "" })
                }
                _ => {
                    self.error(messages::kt_wire_no_codec(&base));
                    "salvo.UnitCodec".to_string()
                }
            },
            A::Opt(inner) => {
                // An optional named union holds its `None` in its own codec: the names go to it.
                if matches!(**inner, A::Names(_)) {
                    return self.codec_allowed(ty, Some(inner));
                }
                let arms: Vec<Ty> = base.value_arms().into_iter().cloned().collect();
                match arms.as_slice() {
                    [one] => {
                        let c = self.codec_allowed(one, Some(inner));
                        self.optional_codec(&base, &arms, c)
                    }
                    _ => {
                        self.error(messages::kt_wire_no_codec(&base));
                        "salvo.UnitCodec".to_string()
                    }
                }
            }
            A::Tuple(items) => match &base {
                Ty::Tuple(elems) => {
                    let cs: Vec<String> = elems.iter().enumerate().map(|(i, e)| self.codec_allowed(e, items.iter().find(|(k, _)| *k == i).map(|(_, a)| a))).collect();
                    match cs.len() {
                        2 => format!("salvo.PairCodec({})", cs.join(", ")),
                        3 => format!("salvo.TripleCodec({})", cs.join(", ")),
                        n => {
                            self.error(messages::kt_wire_no_tuple_codec(n));
                            "salvo.UnitCodec".to_string()
                        }
                    }
                }
                _ => {
                    self.error(messages::kt_wire_no_codec(&base));
                    "salvo.UnitCodec".to_string()
                }
            },
        }
    }

    /// [kt-wire] [kt-option-box] The optional's codec over `inner`, the codec of its value arms:
    /// a payload that can hold `null` or a box (an optional, `None`, a type variable) is
    /// written through `some`/`unsome`.
    pub(super) fn optional_codec(&mut self, ty: &Ty, arms: &[Ty], inner: String) -> String {
        if !ty.has_none_arm() {
            return inner;
        }
        let boxed = arms.is_empty() || matches!(arms, [one] if { let t = one.strip_quals(); t.has_none_arm() || t.is_none_ty() || matches!(t, Ty::Var(_) | Ty::RootedVar { .. }) });
        if boxed {
            // The codec is over `Any?`; the cast says what Kotlin spells the optional as (`T?` in generic code).
            let kt = self.ty(ty);
            format!("(salvo.SomeCodec({inner}) as salvo.WireCodec<{kt}>)")
        } else {
            format!("salvo.OptCodec({inner})")
        }
    }

    /// [union-wire] The name a type has as a member of a free union: its
    /// qualified name, spelled as the Rust runtime's `__name_` spells it.
    pub(super) fn wire_name(&mut self, ty: &Ty) -> String {
        if salvo_core::literal::mentions_lit(ty) {
            return self.wire_name(&salvo_core::literal::collapse_ty(ty));
        }
        // [union-wire] A whole union of one arm is a member by its declaration, not its payload.
        if let Some((key, args)) = salvo_core::ir::unions::member_decl(ty, &self.s.ir.unions) {
            let (key, args) = (key.to_string(), args.to_vec());
            return if args.is_empty() { key } else { format!("{key}<{}>", args.iter().map(|a| self.wire_name(a)).collect::<Vec<_>>().join(",")) };
        }
        match &*ty.flat_view() {
            Ty::Qualified { base, .. } => self.wire_name(base),
            Ty::Var(name) | Ty::RootedVar { name, .. } => {
                self.error(messages::kt_wire_generic_member_name(&name));
                name.clone()
            }
            Ty::Array(elem) => format!("List<{}>", self.wire_name(elem)),
            Ty::Tuple(elems) => format!("({})", elems.iter().map(|e| self.wire_name(e)).collect::<Vec<_>>().join(",")),
            Ty::Inst { key, args, view } if !key.is_empty() && key != salvo_core::types::ANON_SET_KEY => {
                let inner = if args.is_empty() { key.clone() } else { format!("{key}<{}>", args.iter().map(|a| self.wire_name(a)).collect::<Vec<_>>().join(",")) };
                if view.has_none_arm() { format!("{inner}?") } else { inner }
            }
            Ty::Inst { .. } => {
                let arms: Vec<Ty> = ty.value_arms().into_iter().cloned().collect();
                let inner = match arms.len() {
                    0 => "None".to_string(),
                    1 => self.wire_name(&arms[0]),
                    _ => format!("({})", arms.iter().map(|a| self.wire_name(a)).collect::<Vec<_>>().join("|")),
                };
                if ty.has_none_arm() { format!("{inner}?") } else { inner }
            }
            Ty::Named { name, args, .. } => match name.as_str() {
                "Bool" | "Byte" | "Int" | "Long" | "Float" | "Double" | "Char" | "Str" | "None" | "Eff" | "Reply" => name.clone(),
                "Bytes" => "List<Byte>".to_string(),
                "List" if args.len() == 1 => format!("List<{}>", self.wire_name(&args[0])),
                _ => {
                    if let Some(alias) = self.s.symbols.type_aliases.get(name.as_str()).copied() {
                        let subst: HashMap<String, Ty> = alias.generics.iter().map(|g| g.name.clone()).zip(args.iter().cloned()).collect();
                        if let Some(t) = alias.alias.as_ref().and_then(|def| self.s.env().lowered(def, &subst)) {
                            return self.wire_name(&t);
                        }
                    }
                    if args.is_empty() || self.s.erased.is_erased(salvo_core::typekey::plain(name)) {
                        name.clone()
                    } else {
                        format!("{name}<{}>", args.iter().map(|a| self.wire_name(a)).collect::<Vec<_>>().join(","))
                    }
                }
            },
            _ => "None".to_string(),
        }
    }

    fn struct_codec_name(&self, key: &str) -> String {
        // [tag-unit-name] A payload-less tag's struct is named by its union.
        let plain = match salvo_backend::names::unit_tag_struct(self.s.symbols, key) {
            Some(name) => name.trim_end_matches('_').to_string(),
            None => salvo_core::typekey::plain(key).replace('.', "_"),
        };
        match self.s.symbols.key_modules.get(key) {
            Some(m) if **m != self.module.path || self.qualify => format!("{}.__Codec_{plain}_", kotlin_package(m)),
            _ => format!("__Codec_{plain}_"),
        }
    }

    pub(super) fn reply_decoder(&mut self, ty: &Ty) -> String {
        if salvo_core::wire_blocker(&self.s.env(), ty.strip_quals()).is_some() {
            return "{ _: ByteArray -> kotlin.Pair(false, null) }".to_string();
        }
        let codec = self.codec(ty);
        format!("{{ __b_: ByteArray -> salvo.salvoDecodeChecked(salvo.SalvoBytes(__b_), {codec}) }}")
    }

    /// [kt-wire] `object __Codec_S : WireCodec<S>` for a struct with a wire form.
    pub(super) fn struct_codec(&mut self, s: &StructDecl) {
        let unit = self.s.symbols.key_of_id(s.id).and_then(|k| salvo_backend::names::unit_tag_struct(self.s.symbols, k));
        let codec_name = format!("__Codec_{}_", unit.as_deref().map_or_else(|| s.name.replace('.', "_"), |n| n.trim_end_matches('_').to_string()));
        let mut enc = String::new();
        let mut dec: Vec<String> = Vec::new();
        for f in &s.fields {
            let c = self.codec_allowed(&f.ty, f.allow.as_ref());
            enc.push_str(&format!("        {c}.enc(v.{}, out)\n", kt_ident(&f.name)));
            dec.push(format!("{c}.dec(inp)"));
        }
        let ctor = dec.join(", ");
        let name = &unit.unwrap_or_else(|| s.name.clone());
        if self.decl_type_params(&s.name, &s.type_params).is_empty() {
            self.out.push_str(&format!(
                "\nobject {codec_name} : salvo.WireCodec<{name}> {{\n    override fun enc(v: {name}, out: salvo.WireOut) {{\n{enc}    }}\n    override fun dec(inp: salvo.WireIn): {name} = {name}({ctor})\n}}\n"
            ));
        } else {
            let params: Vec<String> = s.type_params.iter().map(|t| t.name.clone()).collect();
            let cps: Vec<String> = params.iter().map(|g| format!("private val __c_{g}_: salvo.WireCodec<{g}>")).collect();
            let ty = format!("{name}<{}>", params.join(", "));
            self.out.push_str(&format!(
                "\nclass {codec_name}<{}>({}) : salvo.WireCodec<{ty}> {{\n    override fun enc(v: {ty}, out: salvo.WireOut) {{\n{enc}    }}\n    override fun dec(inp: salvo.WireIn): {ty} = {name}({ctor})\n}}\n",
                params.join(", "),
                cps.join(", ")
            ));
        }
    }

    /// Whether the effect behind an actor interface has a wire form.
    fn interface_has_wire(&self, i: &InterfaceDecl) -> bool {
        i.protocol_hash.is_some()
    }

    /// [actor-msg] A generated enum as a sealed class; a message enum with a
    /// wire form also gets its codec and the protocol constant (the codec is
    /// the backend's, IR record §9 decision 2).
    pub(super) fn enum_decl(&mut self, e: &salvo_core::ir::EnumDecl) {
        use salvo_core::ir::EnumKind;
        let name = e.name.clone();
        if let EnumKind::Message { interface } = &e.kind {
            let Some(i) = self.s.ir.modules.iter().flat_map(|m| &m.decls).find_map(|d| match d {
                Decl::Interface(i) if i.id == *interface => Some(i),
                _ => None,
            }) else {
                return;
            };
            // A generic protocol is refused where its stub is rendered.
            if !self.decl_type_params(&i.name, &i.type_params).is_empty() {
                return;
            }
        }
        self.out.push_str(&format!("\nsealed class {name} {{\n"));
        for v in &e.variants {
            if v.fields.is_empty() && v.member.is_none() {
                self.out.push_str(&format!("    object {} : {name}()\n", v.name));
                continue;
            }
            let payload: Vec<String> = v.fields.iter().map(|(n, t)| format!("val {}: {}", kt_local(&salvo_core::ir::Local(n.clone())), self.ty(t))).collect();
            self.out.push_str(&format!("    class {}({}) : {name}()\n", v.name, payload.join(", ")));
        }
        self.out.push_str("}\n");
        if let (EnumKind::Message { interface }, Some(hash)) = (&e.kind, &e.protocol_hash) {
            let msg = &name;
            let mut enc = String::new();
            let mut dec = String::new();
            for v in &e.variants {
                // [union-wire] A message is its send member's name, then its parameters.
                let wire = format!("{:?}", v.member.clone().unwrap_or_else(|| v.name.clone()));
                let mut encs = vec![format!("salvo.StrCodec.enc({wire}, out)")];
                let mut decs = Vec::new();
                for (k, (n, t)) in v.fields.iter().enumerate() {
                    let c = self.codec_allowed(t, v.allow.get(k).and_then(Option::as_ref));
                    encs.push(format!("{c}.enc(v.{}, out)", kt_local(&salvo_core::ir::Local(n.clone()))));
                    decs.push(format!("{c}.dec(inp)"));
                }
                enc.push_str(&format!("            is {msg}.{} -> {{ {} }}\n", v.name, encs.join("; ")));
                dec.push_str(&format!("            {wire} -> {msg}.{}({})\n", v.name, decs.join(", ")));
            }
            self.out.push_str(&format!(
                "\nobject __Codec_{msg}_ : salvo.WireCodec<{msg}> {{\n    override fun enc(v: {msg}, out: salvo.WireOut) {{\n        when (v) {{\n{enc}        }}\n    }}\n    override fun dec(inp: salvo.WireIn): {msg} = when (salvo.StrCodec.dec(inp)) {{\n{dec}        else -> throw salvo.WireError()\n    }}\n}}\n"
            ));
            let iname = self.s.ir.modules.iter().flat_map(|m| &m.decls).find_map(|d| match d {
                Decl::Interface(i) if i.id == *interface => Some(i.name.clone()),
                _ => None,
            });
            self.out.push_str(&format!("\nconst val __PROTO_{}_: String = \"{hash}\"\n", iname.unwrap_or_default()));
        }
    }

    /// [kt-actor] The message classes, their codec, the protocol constant and
    /// the addr stub of an actor interface.
    pub(super) fn actor_interface(&mut self, i: &InterfaceDecl) {
        let sends: Vec<&salvo_core::ir::Member> = i.members.iter().filter(|m| m.send).collect();
        if sends.is_empty() {
            return;
        }
        if !self.decl_type_params(&i.name, &i.type_params).is_empty() {
            self.error(messages::kt_actor_generic_protocol(&i.name));
            return;
        }
    }

    /// The actor interfaces an impl serves, in face order. Empty for a
    /// handler of plain effects; a handler mixing the two kinds is refused by
    /// the caller ([actor-mixed-handler] is not rendered over the IR yet).
    pub(super) fn actor_faces(&self, h: &ImplDecl) -> Vec<&'p InterfaceDecl> {
        // A stub implements an actor interface without being an actor.
        if h.stub {
            return Vec::new();
        }
        h.faces
            .iter()
            .filter_map(|f| match f.strip_quals() {
                Ty::Named { name, .. } => self.interface_by_key(name),
                Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => None,
                _ => None,
            })
            .filter(|i| i.actor)
            .collect()
    }

    /// [type-identity] The interface a type key names: the declaration of
    /// that name in the key's module, so two modules' effects of one name
    /// stay apart.
    pub(super) fn interface_by_key(&self, key: &str) -> Option<&'p InterfaceDecl> {
        let module = self.s.symbols.key_modules.get(key)?;
        let plain = salvo_core::typekey::plain(key);
        self.s.ir.modules.iter().flat_map(|m| &m.decls).find_map(|d| match d {
            Decl::Interface(i) if i.name == plain && *i.id.module() == **module => Some(i),
            _ => None,
        })
    }

    /// [actor-private-send] The impl's `send fn`s no face declares.
    pub(super) fn private_sends<'h>(h: &'h ImplDecl, faces: &[&InterfaceDecl]) -> Vec<&'h FnDecl> {
        h.members.iter().filter(|m| m.send && !faces.iter().any(|f| f.members.iter().any(|fm| serves(m, f, fm)))).collect()
    }

    /// Whether the impl needs a private message class: an `init` or a
    /// private `send fn`.
    pub(super) fn has_private(h: &ImplDecl, faces: &[&InterfaceDecl]) -> bool {
        h.init.is_some() || !Self::private_sends(h, faces).is_empty()
    }

    /// [kt-actor] The fields an actor impl carries, inside its class body.
    pub(super) fn actor_fields(&mut self, h: &ImplDecl) -> String {
        let cap_expr = h.mailbox.as_ref().and_then(|m| match &m.kind {
            ExprKind::Construct { fields } => fields.iter().find(|(n, _)| n == "capacity").map(|(_, v)| v.clone()),
            _ => None,
        });
        let cap = match cap_expr {
            Some(e) => self.expr(&e, 1),
            None => "0".to_string(),
        };
        format!(
            "    val __mailboxCapacity_: Int = {cap}\n    var __addr_: Int? = null\n    val __parked_: MutableMap<Long, __Cont_{}_> = kotlin.collections.mutableMapOf()\n",
            h.name
        )
    }

    /// The declared (non-effect, non-implicit) parameters of a member.
    fn declared_params<'f>(m: &'f FnDecl) -> Vec<&'f salvo_core::ir::Param> {
        m.params.iter().skip(m.effect_params).take(m.params.len() - m.effect_params - m.implicit_params).collect()
    }

    /// [kt-actor] `__Cont_H`, `__Priv_H` and `__Actor_H` beside an actor impl.
    pub(super) fn actor_body(&mut self, h: &ImplDecl, faces: &[&'p InterfaceDecl]) {
        let privs = Self::private_sends(h, faces);
        let cont = format!("__Cont_{}_", h.name);
        let priv_cls = format!("__Priv_{}_", h.name);
        // Every send member, face or private, that parks: those with at
        // least one declared parameter (the answer is the last).
        let mut parking: Vec<&FnDecl> = Vec::new();
        for face in faces {
            // [actor-send-fn] An overloaded send member cannot be a mint's
            // target (the checker refuses it, the pipeline record B3.7), so it has no
            // continuation — and a plain-named one would collide.
            let overloaded = |name: &str| face.members.iter().filter(|o| o.send && o.name == name).count() > 1;
            for fm in face.members.iter().filter(|m| m.send && !overloaded(&m.name)) {
                if let Some(m) = h.members.iter().find(|m| m.send && serves(m, face, fm)) {
                    if !Self::declared_params(m).is_empty() && !parking.iter().any(|p| std::ptr::eq(*p, m)) {
                        parking.push(m);
                    }
                }
            }
        }
        for m in &privs {
            if !Self::declared_params(m).is_empty() {
                parking.push(m);
            }
        }
        let has_priv = Self::has_private(h, faces);
        // Dispatch: the functions the builder generated, one per face and one
        // for the private messages [actor-dispatch].
        let dispatcher = |this: &mut Self, which: &dyn Fn(&salvo_core::ir::EnumKind) -> bool| -> Option<String> {
            let id = h.dispatch.iter().find(|d| this.s.ir.modules.iter().flat_map(|m| &m.decls).any(|x| matches!(x, Decl::Enum(e) if e.id == d.message && which(&e.kind))))?.func.clone();
            Some(this.fn_name(&id))
        };
        let mut handle_arms = String::new();
        let mut only: Option<(String, String)> = None;
        for face in faces {
            let msg = self.msg_class(face);
            let Some(f) = dispatcher(self, &|k| matches!(k, salvo_core::ir::EnumKind::Message { interface } if *interface == face.id)) else {
                self.error(messages::kt_actor_ir_no_dispatcher(&h.name, &face.name));
                continue;
            };
            handle_arms.push_str(&format!("            is {msg} -> {f}(handler, msg)\n"));
            only = Some((msg, f));
        }
        if has_priv {
            if let Some(f) = dispatcher(self, &|k| matches!(k, salvo_core::ir::EnumKind::Private { handler } if *handler == h.id)) {
                handle_arms.push_str(&format!("            is {priv_cls} -> {f}(handler, msg)\n"));
            }
        }
        let dispatchers = String::new();
        let handle = match (&only, faces.len() == 1 && !has_priv) {
            (Some((msg, f)), true) => format!("        {f}(handler, msg as {msg})\n"),
            _ => format!("        when (msg) {{\n{handle_arms}            else -> kotlin.error(\"a message of one of this actor's protocols\")\n        }}\n"),
        };
        let mut resume = String::new();
        let mut decode = String::new();
        for m in &parking {
            let v = member_variant(&m.name);
            // A method written in an effect's namespace is a member of that face's object.
            let kt = match faces.iter().find_map(|f| f.members.iter().find(|fm| fm.send && serves(m, f, fm)).map(|fm| (f, fm))) {
                Some((f, fm)) if self.face_field_of(h, &f.id).is_some() => format!("{}.{}", self.face_field_of(h, &f.id).unwrap_or_default(), kt_ident(&fm.emitted_name)),
                _ => self.impl_member_name_of(h, &m.name, Some(m)),
            };
            let declared = Self::declared_params(m);
            let mut res: Vec<String> = declared.iter().take(declared.len() - 1).map(|p| format!("c.{}", kt_local(&p.local))).collect();
            let last = declared[declared.len() - 1];
            let t = self.ty(&last.ty);
            res.push(format!("value as {t}"));
            let dec = self.reply_decoder(&last.ty);
            decode.push_str(&format!("            is {cont}.{v} -> ({dec})(payload)\n"));
            resume.push_str(&format!("            is {cont}.{v} -> handler.{kt}({})\n", res.join(", ")));
        }
        let mut proto_arms = String::new();
        for face in faces {
            if self.interface_has_wire(face) {
                let msg = self.msg_class(face);
                let proto = self.proto_const(face);
                proto_arms.push_str(&format!(
                    "                {proto} -> salvo.salvoDecode(salvo.SalvoBytes(payload), {})?.let {{ kotlin.Pair(true, it) }} ?: kotlin.Pair(false, null)\n",
                    self.msg_codec(face)
                ));
                let _ = msg;
            }
        }
        self.out.push_str(&format!(
            "\nclass __Actor_{h}_(private val handler: {h}) : salvo.SalvoActor {{\n    \
             override fun handle(ctx: salvo.SalvoCtx, msg: Any?) {{\n        handler.__addr_ = ctx.addr\n{handle}    }}\n{dispatchers}\n    \
             override fun resume(ctx: salvo.SalvoCtx, slot: Long, value: Any?) {{\n        handler.__addr_ = ctx.addr\n        val c = handler.__parked_.remove(slot) ?: return\n        when (c) {{\n{resume}{resume_else}        }}\n    }}\n\n    \
             @Suppress(\"REDUNDANT_ELSE_IN_WHEN\")\n    override fun decodeReply(slot: Long, payload: ByteArray): Pair<Boolean, Any?> {{\n        val c = handler.__parked_[slot] ?: return Pair(false, null)\n        return when (c) {{\n{decode}            else -> Pair(false, null)\n        }}\n    }}\n\n    \
             companion object {{\n        val __DECODE_: ((String, ByteArray) -> Pair<Boolean, Any?>)? = {{ proto, payload ->\n            when (proto) {{\n{proto_arms}                else -> Pair(false, null)\n            }}\n        }}\n    }}\n}}\n",
            h = h.name,
            resume_else = if parking.is_empty() { "            else -> {}\n" } else { "" }
        ));
    }

    /// [actor-monitor-handler] [kt-monitor] `__Mon_E`: the effect implemented by
    /// locking a shared instance and delegating; emitted for every interface
    /// so a shared `spawn` of a plain-effect handler has its wrapper.
    pub(super) fn monitor_stub(&mut self, i: &InterfaceDecl) {
        let tps = self.decl_type_params(&i.name, &i.type_params);
        let targs = tps.clone();
        let name = &i.name;
        self.out.push_str(&format!(
            "\nclass __Mon_{name}_{tps}(\n    private val inner: {name}{targs},\n    private val lock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock(),\n) : {name}{targs} {{\n"
        ));
        for m in &i.members {
            let mtps = self.type_params(&m.type_params);
            let ps = self.params(&m.params);
            let ret = self.ret_ty(&m.ret);
            let args: Vec<String> = m.params.iter().map(|p| kt_local(&p.local)).collect();
            let kt = kt_ident(&m.emitted_name);
            // [kt-monitor-reentry] re-entering the handle on its own thread
            // would deadlock on Rust, so it traps here [backend-parity].
            self.out.push_str(&format!(
                "    override fun{mtps} {kt}({ps}){ret} {{\n        kotlin.check(!lock.isHeldByCurrentThread) {{ \"salvo: a handler's lock was entered again through its own handle, which on Rust would deadlock [actor-monitor-handler]\" }}\n        lock.lock()\n        try {{ {}inner.{kt}({}) }} finally {{ lock.unlock() }}\n    }}\n",
                if ret.is_empty() { "" } else { "return " },
                args.join(", ")
            ));
        }
        self.out.push_str("}\n");
    }

    /// The package prefix of a declaration in another module.
    pub(super) fn pkg_prefix(&self, module: &salvo_core::ModulePath) -> String {
        if *module == self.module.path { String::new() } else { format!("{}.", kotlin_package(module)) }
    }

    /// `__Msg_E`, qualified from another module.
    pub(super) fn msg_class(&self, i: &InterfaceDecl) -> String {
        format!("{}__Msg_{}_", self.pkg_prefix(i.id.module()), i.name)
    }

    pub(super) fn msg_codec(&self, i: &InterfaceDecl) -> String {
        format!("{}__Codec___Msg_{}__", self.pkg_prefix(i.id.module()), i.name)
    }

    pub(super) fn proto_const(&self, i: &InterfaceDecl) -> String {
        format!("{}__PROTO_{}_", self.pkg_prefix(i.id.module()), i.name)
    }

    // ------------------------------------------------- the primitives --

    /// [actor-self-send] A message to the enclosing actor: the face's class
    /// for a face member, `__Priv_H` for a private one; inline when the
    /// handler runs synchronously (no addr).
    pub(super) fn self_send(&mut self, member: &str, args: &[Expr], indent: usize) -> String {
        let a = self.exprs(args, indent).join(", ");
        let Some(hname) = self.current_impl.clone() else {
            self.error(messages::kt_actor_self_send_outside_actor());
            return "kotlin.TODO()".to_string();
        };
        let Some(h) = self.s.ir.modules.iter().flat_map(|m| &m.decls).find_map(|d| match d {
            Decl::Impl(h) if h.name == hname => Some(h),
            _ => None,
        }) else {
            self.error(messages::kt_actor_self_send_no_impl(&hname));
            return "kotlin.TODO()".to_string();
        };
        let faces = self.actor_faces(h);
        let mut kt = self.impl_member_name(h, member);
        // Inside a face object `this` is the object, not the handler.
        let this_ = if Self::is_split(h) { format!("this@{hname}") } else { "this".to_string() };
        let served = |m: &salvo_core::ir::Member, f: &InterfaceDecl| salvo_core::handler_method_serves(member, &f.name, &m.name);
        if let Some(face) = faces.iter().find(|f| f.members.iter().any(|m| served(m, f))) {
            let fm = face.members.iter().find(|m| served(m, face)).unwrap();
            if let Some(field) = self.face_field_of(h, &face.id) {
                kt = format!("{field}.{}", kt_ident(&fm.emitted_name));
            }
            let msg = self.msg_class(face);
            return format!(
                "kotlin.run {{ val __a_ = __addr_; if (__a_ != null) salvo.SalvoSched.send(__a_, {msg}.{}({a})) else {this_}.{kt}({a}) }}",
                variant(&fm.emitted_name)
            );
        }
        let built = if a.is_empty() { format!("__Priv_{hname}_.{}", member_variant(member)) } else { format!("__Priv_{hname}_.{}({a})", member_variant(member)) };
        if self.in_facade {
            // [kt-mixed] the façade's addr is the servant's, always set.
            return format!("salvo.SalvoSched.send(__addr_, {built})");
        }
        format!("kotlin.run {{ val __a_ = __addr_; if (__a_ != null) salvo.SalvoSched.send(__a_, {built}) else {this_}.{kt}({a}) }}")
    }

    /// [handler-own-call] A call of one of the enclosing handler's own
    /// members, run inline.
    pub(super) fn own_call(&mut self, member: &str, args: &[Expr], indent: usize) -> String {
        let a = self.exprs(args, indent).join(", ");
        let Some(hname) = self.current_impl.clone() else {
            self.error(messages::kt_actor_self_send_outside_actor());
            return "kotlin.TODO()".to_string();
        };
        let Some(h) = self.s.ir.modules.iter().flat_map(|m| &m.decls).find_map(|d| match d {
            Decl::Impl(h) if h.name == hname => Some(h),
            _ => None,
        }) else {
            self.error(messages::kt_actor_self_send_no_impl(&hname));
            return "kotlin.TODO()".to_string();
        };
        let faces: Vec<&InterfaceDecl> = h
            .faces
            .iter()
            .filter_map(|f| match f.strip_quals() {
                Ty::Named { name, .. } => self.interface_by_key(name),
                _ => None,
            })
            .collect();
        let mut kt = self.impl_member_name(h, member);
        let this_ = if Self::is_split(h) { format!("this@{hname}") } else { "this".to_string() };
        let served = |m: &salvo_core::ir::Member, f: &InterfaceDecl| salvo_core::handler_method_serves(member, &f.name, &m.name);
        if let Some(face) = faces.iter().find(|f| f.members.iter().any(|m| served(m, f))) {
            let fm = face.members.iter().find(|m| served(m, face)).unwrap();
            if let Some(field) = self.face_field_of(h, &face.id) {
                kt = format!("{field}.{}", kt_ident(&fm.emitted_name));
            }
        }
        format!("{this_}.{kt}({a})")
    }

    /// [kt-actor] `spawn H(…) [on p] [in g]`: build the instance, spawn the
    /// actor around it, send `Init` first [handler-init], join the group,
    /// answer one addr per face [effect-handler-multi].
    pub(super) fn spawn(&mut self, e: &Expr, handler: &Expr, pool: Option<&Expr>, join: Option<&Expr>, indent: usize) -> String {
        let e = e.through_arm();
        let handler = handler.through_arm();
        let Ty::Named { name, .. } = handler.ty.strip_quals() else {
            self.error(messages::kt_actor_spawn_non_handler());
            return "kotlin.TODO()".to_string();
        };
        let plain = salvo_core::typekey::plain(name).to_string();
        let Some(decl) = self.s.ir.modules.iter().flat_map(|m| &m.decls).find_map(|d| match d {
            Decl::Impl(h) if h.name == plain => Some(h),
            _ => None,
        }) else {
            self.error(messages::kt_actor_spawn_unknown_handler(&plain));
            return "kotlin.TODO()".to_string();
        };
        let faces = self.actor_faces(decl);
        if faces.is_empty() && self.is_mixed(decl) {
            // [actor-mixed-handler] [kt-mixed] the mixed spawn: constructor
            // arguments evaluated once, shared by servant and façade.
            let ExprKind::Construct { fields } = &handler.kind else {
                self.error(messages::kt_mixed_spawn_no_construction());
                return "kotlin.TODO()".to_string();
            };
            let mut lets = String::new();
            let mut all: Vec<String> = Vec::new();
            let mut fac: Vec<String> = vec!["__a_".to_string()];
            for (i, (fname, v)) in fields.iter().enumerate() {
                let code = self.expr(v, indent);
                lets.push_str(&format!("val __c{i}_ = {code}; "));
                all.push(format!("__c{i}_"));
                if !(salvo_syntax::is_reserved_name(fname) && fname.starts_with("__dep")) {
                    fac.push(format!("__c{i}_"));
                }
            }
            let pool_code = match pool {
                Some(p) => self.expr(p, indent),
                None => "salvo.SalvoSched.currentPool()".to_string(),
            };
            let ctor = self.construct_ty(&handler.ty);
            let actor = self.handler_path(name, &format!("__Actor_{plain}_"));
            let facade = self.handler_path(name, &format!("__Fac_{plain}_"));
            let init = if decl.init.is_some() { format!("salvo.SalvoSched.send(__a_, {}.Init); ", self.handler_path(name, &format!("__Priv_{plain}_"))) } else { String::new() };
            return format!(
                "kotlin.run {{ {lets}val __h_ = {ctor}({}); val __a_ = salvo.SalvoSched.spawn({pool_code}, __h_.__mailboxCapacity_, {actor}(__h_), {actor}.__DECODE_); {init}{facade}({}) }}",
                all.join(", "),
                fac.join(", ")
            );
        }
        if faces.is_empty() {
            // [actor-monitor-handler] a plain-effect spawn: the instance shared
            // behind the effect's monitor.
            if decl.faces.len() != 1 {
                self.error(messages::kt_monitor_several_plain_faces(&plain));
                return "kotlin.TODO()".to_string();
            }
            let h = self.expr(handler, indent);
            let h = self.as_face(h, &handler.ty, &decl.faces[0]);
            let face = self.ty(&decl.faces[0]);
            return format!("{}({h})", self.monitor_for(&face));
        }
        if faces.len() != decl.faces.len() {
            self.error(messages::kt_mixed_unrendered(&plain));
            return "kotlin.TODO()".to_string();
        }
        let h = self.expr(handler, indent);
        let pool_code = match pool {
            Some(p) => self.expr(p, indent),
            None => "salvo.SalvoSched.currentPool()".to_string(),
        };
        let actor = self.handler_path(name, &format!("__Actor_{plain}_"));
        let init = if decl.init.is_some() {
            let priv_cls = self.handler_path(name, &format!("__Priv_{plain}_"));
            format!("salvo.SalvoSched.send(__a_, {priv_cls}.Init); ")
        } else {
            String::new()
        };
        let joined = match join {
            Some(g) => {
                let Some(group) = self.interface_by_key(salvo_syntax::known::ACTOR_GROUP_EFFECT) else {
                    self.error(messages::kt_actor_group_needs_net());
                    return "kotlin.TODO()".to_string();
                };
                let Some(idx) = group.members.iter().position(|m| m.name == "join") else {
                    self.error(messages::kt_actor_group_no_join());
                    return "kotlin.TODO()".to_string();
                };
                let g_code = self.expr(g, indent);
                let built = format!("{}.{}(__a_)", self.msg_class(group), variant(&group.members[idx].emitted_name));
                format!("{}; ", self.send_call(group, &g_code, &built))
            }
            None => String::new(),
        };
        let result = match faces.len() {
            1 => "__a_".to_string(),
            2 => "kotlin.Pair(__a_, __a_)".to_string(),
            3 => "kotlin.Triple(__a_, __a_, __a_)".to_string(),
            n => {
                self.error(messages::kt_actor_spawn_too_many_faces(&plain, n));
                return "kotlin.TODO()".to_string();
            }
        };
        let _ = e;
        format!("kotlin.run {{ val __h_ = {h}; val __a_ = salvo.SalvoSched.spawn({pool_code}, __h_.__mailboxCapacity_, {actor}(__h_), {actor}.__DECODE_); {init}{joined}{result} }}")
    }

    fn handler_path(&self, key: &str, class: &str) -> String {
        match self.s.symbols.key_modules.get(key) {
            Some(m) if **m != self.module.path => format!("{}.{class}", kotlin_package(m)),
            _ => class.to_string(),
        }
    }

    /// [kt-monitor] `__Mon_E` for a rendered effect type `E<…>`.
    pub(super) fn monitor_for(&self, rendered: &str) -> String {
        match rendered.split_once('<') {
            Some((base, rest)) => match base.rsplit_once('.') {
                Some((pkg, n)) => format!("{pkg}.__Mon_{n}_<{rest}"),
                None => format!("__Mon_{base}_<{rest}"),
            },
            None => match rendered.rsplit_once('.') {
                Some((pkg, n)) => format!("{pkg}.__Mon_{n}_"),
                None => format!("__Mon_{rendered}_"),
            },
        }
    }

    pub(super) fn send(&mut self, addr: &Expr, member: &salvo_core::ir::MemberRef, args: &[Expr], indent: usize) -> String {
        let addr = addr.through_arm();
        let a = self.expr(addr, indent);
        let iface = self.s.ir.modules.iter().flat_map(|m| &m.decls).find_map(|d| match d {
            Decl::Interface(i) if i.id == member.interface => Some(i),
            _ => None,
        });
        let Some(iface) = iface else {
            self.error(messages::kt_actor_send_unknown_interface());
            return "kotlin.TODO()".to_string();
        };
        let m = &iface.members[member.index];
        let args_code = self.exprs(args, indent);
        let built = format!("{}.{}({})", self.msg_class(iface), variant(&m.emitted_name), args_code.join(", "));
        self.send_call(iface, &a, &built)
    }

    /// [kt-wire] A send: over the wire layer when the protocol has a wire
    /// form, in-process otherwise.
    pub(super) fn send_call(&mut self, iface: &InterfaceDecl, target: &str, built: &str) -> String {
        if self.interface_has_wire(iface) {
            format!("salvo.SalvoSched.sendWire({target}, {built}, {}, {})", self.proto_const(iface), self.msg_codec(iface))
        } else {
            format!("salvo.SalvoSched.send({target}, {built})")
        }
    }

    pub(super) fn replyto(&mut self, target: &ReplyTarget, captures: &[Expr], gated: bool, pool: Option<&Expr>, indent: usize) -> String {
        match target {
            ReplyTarget::Member(member) => {
                let Some(h) = self.current_impl.clone() else {
                    self.error(messages::kt_actor_replyto_outside_handler());
                    return "kotlin.TODO()".to_string();
                };
                let caps = self.exprs(captures, indent);
                let mint = if gated { "mintGated" } else { "mint" };
                format!(
                    "kotlin.run {{ val (__r_, __s_) = salvo.SalvoSched.{mint}(__addr_!!); __parked_[__s_] = __Cont_{h}_.{}({}); __r_ }}",
                    member_variant(member),
                    caps.join(", ")
                )
            }
            ReplyTarget::Task { target, effects } => {
                let Some(decl) = self.s.ir.modules.iter().flat_map(|m| &m.decls).find_map(|d| match d {
                    Decl::Fn(f) if &f.id == target => Some(f),
                    _ => None,
                }) else {
                    self.error(messages::kt_actor_replyto_unknown_task());
                    return "kotlin.TODO()".to_string();
                };
                let declared: Vec<&salvo_core::ir::Param> = decl.params.iter().skip(decl.effect_params).collect();
                let Some(last) = declared.last() else {
                    self.error(messages::kt_actor_task_no_answer_param());
                    return "kotlin.TODO()".to_string();
                };
                let payload = self.ty(&last.ty);
                let decoder = self.reply_decoder(&last.ty);
                let name = self.fn_name(target);
                let mut lets = String::new();
                let mut args = Vec::new();
                for (i, e) in effects.iter().enumerate() {
                    let code = self.expr(e, indent);
                    lets.push_str(&format!("val __e{i}_ = {code}; "));
                    args.push(format!("__e{i}_"));
                }
                for (i, c) in captures.iter().enumerate() {
                    let code = self.expr(c, indent);
                    lets.push_str(&format!("val __c{i}_ = {code}; "));
                    args.push(format!("__c{i}_"));
                }
                args.push(format!("__v_ as {payload}"));
                let pool_code = match pool {
                    Some(p) => self.expr(p, indent),
                    None => "salvo.SalvoSched.currentPool()".to_string(),
                };
                format!("kotlin.run {{ {lets}salvo.SalvoSched.mintTask({pool_code}, {decoder}) {{ __v_ -> {name}({}) }} }}", args.join(", "))
            }
        }
    }

    pub(super) fn waitfor(&mut self, local: &salvo_core::ir::Local, token_ty: &Ty, body: &salvo_core::ir::Block, indent: usize) -> String {
        let pad = "    ".repeat(indent + 1);
        let close = "    ".repeat(indent);
        let payload_ty = match token_ty.strip_quals() {
            Ty::Named { name, args, .. } if name == "Reply" && args.len() == 1 => args[0].clone(),
            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => {
                self.error(messages::kt_actor_waitfor_not_reply());
                return "kotlin.TODO()".to_string();
            },
            _ => {
                self.error(messages::kt_actor_waitfor_not_reply());
                return "kotlin.TODO()".to_string();
            }
        };
        let payload = self.ty(&payload_ty);
        let decoder = self.reply_decoder(&payload_ty);
        let saved = std::mem::take(&mut self.out);
        self.block_stmts(body, indent + 1);
        let stmts = std::mem::replace(&mut self.out, saved);
        format!(
            "kotlin.run {{\n{pad}val ({}, __wid_) = salvo.SalvoSched.waiter()\n{pad}salvo.SalvoSched.waiterDecoder(__wid_, {decoder})\n{stmts}{pad}salvo.SalvoSched.awaitReply(__wid_) as {payload}\n{close}}}",
            kt_local(local)
        )
    }

    /// [actor-protocol-hash] `setProtocols` at the top of `main`.
    pub(super) fn protocol_prelude(&mut self) -> String {
        let mut pairs: Vec<String> = Vec::new();
        let mut ifaces: Vec<&InterfaceDecl> = self.s.ir.modules.iter().flat_map(|m| &m.decls).filter_map(|d| match d {
            Decl::Interface(i) if i.actor && i.protocol_hash.is_some() => Some(i),
            _ => None,
        }).collect();
        ifaces.sort_by(|a, b| a.name.cmp(&b.name));
        for iface in ifaces {
            let name = &iface.name;
            pairs.push(format!("kotlin.Pair(\"{name}\", {}.__PROTO_{name}_)", kotlin_package(iface.id.module())));
        }
        if pairs.is_empty() {
            return String::new();
        }
        format!("    salvo.SalvoSched.setProtocols(kotlin.collections.listOf({}))\n", pairs.join(", "))
    }
}

/// [handler-member-ns] The variant of a handler's own member (its continuation
/// or private message), keyed by the written name: `Counter.bump` is not
/// `Logger.bump`.
pub(super) fn member_variant(written: &str) -> String {
    variant(&salvo_core::naming::handler_member_key(written))
}

/// [handler-member-ns] Whether the handler member `m` answers the member `fm` of `face`.
pub(super) fn serves(m: &FnDecl, face: &InterfaceDecl, fm: &salvo_core::ir::Member) -> bool {
    salvo_core::handler_method_serves(&m.name, &face.name, &fm.name)
}

/// A message or continuation class: the member's name, capitalized.
pub(super) fn variant(member: &str) -> String {
    salvo_backend::emit_util::msg_variant_name(member)
}
