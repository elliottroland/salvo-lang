//! The parsed program and its global symbol tables.
//!
//! For now Salvo uses a flat global namespace: imports are parsed but
//! cross-module name resolution simply merges every module's declarations.
//! Proper per-module scoping (honoring `import` and aliases) comes with the
//! full resolver.

use std::collections::{HashMap, HashSet};

use salvo_syntax::ast::{
    EffectDecl, FnDecl, HandlerDecl, Item, Module, QualifierDecl, StructDecl, TypeDecl, TypeRef,
};

use crate::source::{CompanionFile, ModulePath, SourceFile};

/// A parsed compilation: one AST per source file, in `SourceSet` order.
pub struct Program {
    pub files: Vec<SourceFile>,
    /// [lsp-warm-std] Shared, so a language server can hand every analysis
    /// the same parsed and expanded std modules without cloning them (and
    /// at the same addresses, which the address-keyed checker tables of the
    /// check cache rely on). A driver building its own program owns every
    /// `Arc` uniquely, and an expansion mutating one (`Arc::make_mut`) does
    /// not clone it.
    pub modules: Vec<std::sync::Arc<Module>>,
    /// Backend-native companion files, copied into the output when their
    /// module is reachable [backend-companion].
    pub companions: Vec<CompanionFile>,
    /// [comptime-instantiate] [decl-id] The interfaces comptime stamped this
    /// program's modules against (`Expansion::interfaces`): its resolution
    /// views the scopes the stamping left as they were. `None` for a
    /// program put together otherwise, which is resolved in full.
    pub interfaces: Option<std::sync::Arc<crate::resolve::Interfaces>>,
}

/// A single parsed unit (file + AST).
pub struct Unit<'p> {
    pub file: &'p SourceFile,
    pub ast: &'p Module,
}

impl Program {
    pub fn units(&self) -> impl Iterator<Item = Unit<'_>> {
        self.files
            .iter()
            .zip(&self.modules)
            .map(|(file, ast)| Unit { file, ast: &**ast })
    }

    /// [lsp-warm-std] Modules a driver parsed and owns, as a `Program`
    /// holds them.
    pub fn share(modules: Vec<Module>) -> Vec<std::sync::Arc<Module>> {
        modules.into_iter().map(std::sync::Arc::new).collect()
    }
}

/// [type-identity] A declaration with a key: what `Symbols::key_of` takes.
/// A trait rather than any `T`, so passing a reference to one (`&&EffectDecl`
/// from an iterator) is a type error instead of the address of the
/// reference.
pub trait TypeDeclaration {}
impl TypeDeclaration for StructDecl {}
impl TypeDeclaration for EffectDecl {}
impl TypeDeclaration for HandlerDecl {}
impl TypeDeclaration for TypeDecl {}

/// Program-wide symbol tables: types by key [type-identity], which a
/// declaration determines alone, and the few by name that a name settles —
/// std's intrinsics [intrinsic-std-only], and qualifiers, which types carry
/// by name. Everything a *written* name means is a file's scope's question
/// (`resolve::ModuleScope`), never these tables' (the pipeline record C1).
#[derive(Default)]
pub struct Symbols<'p> {
    /// [intrinsic-std-only] std's `intrinsic fn`s, by name: an intrinsic is
    /// the compiler's, declared once by std, so its name is its identity.
    /// Multiple entries are overloads.
    pub intrinsic_fns: HashMap<&'p str, Vec<&'p FnDecl>>,
    pub structs: HashMap<&'p str, &'p StructDecl>,
    pub effects: HashMap<&'p str, &'p EffectDecl>,
    pub handlers: HashMap<&'p str, &'p HandlerDecl>,
    /// [platform-handler] [platform-tree] The module a handler is declared
    /// in. Only a `platform handler` needs it — the host class implementing
    /// it lives in *that* module's `platform/` companion, so a `use` site in
    /// another module still has to name the right package (Kotlin) or mount
    /// (Rust).
    pub handler_modules: HashMap<&'p str, &'p ModulePath>,
    /// [qual-overload] [qual-identity] Overload sets by **key**: one module's
    /// declarations of a name over several subject types share it, and the
    /// subject in hand picks among them. A key is a qualifier's identity, as a
    /// type's is: std's first declaration of a name is the name, every other
    /// `Name§module` (`typekey`).
    pub qualifiers: HashMap<&'p str, Vec<&'p QualifierDecl>>,
    /// [union-decl] Every tag a union declaration declares as its own, by
    /// written name (`ceiling::declared_tags`). A tag's name is its identity
    /// in a type; two unions may declare one name.
    pub union_tags: HashSet<&'p str>,
    /// [tag-unit] The empty struct each payload-less tag stands for at the IR
    /// boundary, by tag name. The tag's key is its written name.
    pub unit_tag_structs: HashMap<&'p str, &'p StructDecl>,
    /// [tag-unit] The union whose declaration declares each payload-less tag's struct (the
    /// first that writes the tag; others share it), by tag name: what a backend names the
    /// struct by, so it never clashes with a type of the tag's name.
    pub unit_tag_unions: HashMap<&'p str, &'p str>,
    /// [tag-unit] The payload-less tags of each union declaration (by the
    /// declaration's address), in arm order.
    pub unit_tags_of: HashMap<usize, Vec<&'p str>>,
    /// [qual-identity] The key of every qualifier declaration, by address.
    pub qual_keys: HashMap<usize, &'p str>,
    /// [platform-check] The module each qualifier is declared in, by
    /// declaration: a boundary check calls its `qualifies` by full path.
    pub qualifier_modules: Vec<(&'p QualifierDecl, &'p ModulePath)>,
    pub type_aliases: HashMap<&'p str, &'p TypeDecl>,
    /// `intrinsic type` declarations (mapped natively by each backend)
    /// [backend-intrinsic].
    pub intrinsic_types: HashMap<&'p str, &'p TypeDecl>,
    /// [type-identity] The key of every type declaration (struct, effect,
    /// alias, intrinsic or platform type, handler), by the declaration's
    /// address: what `key_of` answers. See `typekey`.
    pub decl_keys: HashMap<usize, &'p str>,
    /// [decl-id] The key of every type declaration, by its id: what the IR,
    /// which names declarations by id, reads a key from.
    pub id_keys: HashMap<crate::decl_id::DeclId, &'p str>,
    /// [type-identity] The module every key is declared in.
    pub key_modules: HashMap<&'p str, &'p ModulePath>,
    /// [type-identity] The names more than one module declares: an emitter
    /// spells every declaration of one with its module's path, since a
    /// glob or star import of two would be ambiguous in the host.
    pub clashing: std::collections::HashSet<&'p str>,
    /// [actor-message] Each non-generic actor effect's message arms, by the
    /// effect's key: the arm structs' keys, in send-member order — the
    /// arms of `Message<E>`, positional as every union's are
    /// [type-union-arm-identity].
    pub message_arms: HashMap<&'p str, Vec<&'p str>>,
    /// [type-identity] The program the tables were collected from, for
    /// [`Symbols::ref_key`].
    program: Option<&'p Program>,
    /// [type-identity] [name-table] The key of every written type reference
    /// of `program` whose key is not its name, by its copy key [node-file]
    /// (`resolve::written_keys_by_span`): read off the resolved names and
    /// handed over by whoever resolved them (`seed_ref_keys`).
    ref_keys: std::sync::OnceLock<HashMap<crate::resolve::CopyKey, String>>,
    /// [qual-identity] The key of every written qualifier reference whose key
    /// is not its name, by its copy key (`resolve::qual_ref_keys`), handed
    /// over by whoever resolved the names (`seed_qual_keys`).
    qual_ref_keys: std::sync::OnceLock<std::sync::Arc<HashMap<crate::resolve::CopyKey, String>>>,
}

impl<'p> Symbols<'p> {
    /// [tag-unit] The empty struct a payload-less tag is at the IR boundary
    /// (`None` for a tag with a payload).
    pub fn unit_tag_struct(&self, name: &str) -> Option<&'p StructDecl> {
        self.unit_tag_structs.get(name).copied()
    }

    /// [qual-identity] The key of a qualifier declaration.
    pub fn qual_key(&self, decl: &QualifierDecl) -> &'p str {
        self.qual_keys.get(&(decl as *const QualifierDecl as usize)).copied().unwrap_or_else(|| crate::typekey::keyed(&decl.name.name, "?"))
    }

    /// [platform-check] The module declaring `decl`.
    pub fn qualifier_module(&self, decl: &QualifierDecl) -> Option<&'p ModulePath> {
        self.qualifier_modules.iter().find(|(q, _)| std::ptr::eq(*q, decl)).map(|(_, m)| *m)
    }

    /// [type-identity] The key of a type declaration: its name, unless
    /// another module declared that name first.
    pub fn key_of<D: TypeDeclaration>(&self, decl: &D) -> Option<&'p str> {
        self.decl_keys.get(&(decl as *const D as usize)).copied()
    }

    /// [decl-id] The key of the type declaration `id` names.
    pub fn key_of_id(&self, id: crate::decl_id::DeclId) -> Option<&'p str> {
        self.id_keys.get(&id).copied()
    }

    /// [type-identity] The key of a declaration, or [name] (its written
    /// name) for one the tables do not hold.
    pub fn clashes(&self, key: &str) -> bool {
        self.clashing.contains(crate::typekey::plain(key))
    }

    pub fn key_or<'a, D: TypeDeclaration>(&self, decl: &D, name: &'a str) -> &'a str
    where
        'p: 'a,
    {
        self.key_of(decl).unwrap_or(name)
    }

    /// [name-table] Symbols for a program nothing has checked (the ABI
    /// stamp of a platform root, a dependency's stamp): collected, with the
    /// program's names resolved and seeded for [`Symbols::ref_key`].
    pub fn collect_resolved(program: &'p Program) -> Self {
        let symbols = Symbols::collect(program);
        let resolution = crate::resolve::resolve(program);
        symbols.seed_ref_keys(&crate::resolve::written_keys_by_span(program, &resolution, &symbols));
        symbols.seed_qual_keys(std::sync::Arc::new(crate::resolve::qual_ref_keys(program, &resolution, &symbols, 0)));
        symbols
    }

    /// [qual-identity] Hands [`Symbols::qual_ref_key`] the program's written
    /// qualifier keys. A no-op once they are known.
    pub fn seed_qual_keys(&self, keys: std::sync::Arc<HashMap<crate::resolve::CopyKey, String>>) {
        let _ = self.qual_ref_keys.set(keys);
    }

    /// [qual-identity] The written qualifier keys, as seeded.
    pub fn qual_keys_table(&self) -> Option<std::sync::Arc<HashMap<crate::resolve::CopyKey, String>>> {
        self.qual_ref_keys.get().cloned()
    }

    /// [qual-identity] The key a written qualifier reference means where it is
    /// written (its name when that is its key: std's, a compiler qualifier).
    pub fn qual_ref_key<'a>(&'a self, q: &'a TypeRef) -> &'a str {
        self.qual_ref_keys
            .get()
            .and_then(|keys| crate::resolve::copy_key(q).and_then(|at| keys.get(&at)))
            .map(String::as_str)
            .unwrap_or(&q.name.name)
    }

    /// [type-identity] [name-table] Hands [`Symbols::ref_key`] the program's
    /// written keys (`resolve::written_keys_by_span` over a resolution of the
    /// same program). A no-op once they are known.
    pub fn seed_ref_keys(&self, keys: &HashMap<crate::resolve::CopyKey, String>) {
        if self.ref_keys.get().is_none() {
            let _ = self.ref_keys.set(keys.clone());
        }
    }

    /// [type-identity] [name-table] The key of the declaration a written type
    /// reference of the collected program names, in the scope of the file
    /// that wrote it: what a reading of a declaration's own field and
    /// parameter types must use, since the tables are keyed. A declared,
    /// unclashing name is its own key; anything else (a clashing name, an
    /// import alias, a generic parameter) is read off the program's resolved
    /// names, which the checker hands over (`seed_ref_keys`) — by the
    /// reference's copy key, which a copy shares [node-file].
    ///
    /// Unseeded (a caller that never checked the program), the names are
    /// resolved here, once: a debug build refuses that, so a path that
    /// forgets to seed is found by the suite rather than paying a second
    /// resolution in release.
    pub fn ref_key<'a>(&'a self, r: &'a TypeRef) -> &'a str {
        let name = r.name.name.as_str();
        if !self.clashing.contains(name) && self.key_modules.contains_key(name) {
            return name;
        }
        let Some(program) = self.program else { return name };
        let keys = self.ref_keys.get_or_init(|| {
            debug_assert!(false, "Symbols::ref_key before seed_ref_keys: resolve the names once and seed them");
            let resolution = crate::resolve::resolve(program);
            crate::resolve::written_keys_by_span(program, &resolution, self)
        });
        crate::resolve::copy_key(r).and_then(|at| keys.get(&at)).map(String::as_str).unwrap_or(name)
    }

    /// Collects symbols from every module of the program.
    pub fn collect(program: &'p Program) -> Self {
        let mut symbols = Symbols { program: Some(program), ..Symbols::default() };
        // [type-identity] Which module first declared each type name, and
        // which handler name: one namespace for types and effects, one for
        // handlers.
        let mut first_type: HashMap<&'p str, &'p ModulePath> = HashMap::new();
        let mut first_handler: HashMap<&'p str, &'p ModulePath> = HashMap::new();
        for unit in program.units() {
            let module = &unit.file.module;
            for item in &unit.ast.items {
                let (name, table) = match item {
                    Item::Struct(s) => (s.name.name.as_str(), &mut first_type),
                    Item::Effect(e) => (e.name.name.as_str(), &mut first_type),
                    Item::Type(t) => (t.name.name.as_str(), &mut first_type),
                    Item::Handler(h) => (h.name.name.as_str(), &mut first_handler),
                    _ => continue,
                };
                if table.get(name).is_some_and(|m| *m != module) {
                    symbols.clashing.insert(name);
                }
                table.entry(name).or_insert(module);
            }
        }
        // [type-identity] A handler named like a type of another module: two
        // namespaces in Salvo, one in each host's imports (0c item 13), so
        // the name clashes and the handler is the one keyed.
        let cross: Vec<&'p str> = first_handler
            .iter()
            .filter(|(n, m)| first_type.get(*n).is_some_and(|tm| tm != *m))
            .map(|(n, _)| *n)
            .collect();
        for name in &cross {
            symbols.clashing.insert(name);
        }
        // [decl-id] Which std module first declared each name: std's own
        // text is fixed, so its first declarer is too.
        let mut first_std_type: HashMap<&'p str, &'p ModulePath> = HashMap::new();
        let mut first_std_handler: HashMap<&'p str, &'p ModulePath> = HashMap::new();
        for unit in program.units().filter(|u| u.file.is_std) {
            for item in &unit.ast.items {
                let (name, table) = match item {
                    Item::Struct(s) => (s.name.name.as_str(), &mut first_std_type),
                    Item::Effect(e) => (e.name.name.as_str(), &mut first_std_type),
                    Item::Type(t) => (t.name.name.as_str(), &mut first_std_type),
                    Item::Handler(h) => (h.name.name.as_str(), &mut first_std_handler),
                    _ => continue,
                };
                table.entry(name).or_insert(&unit.file.module);
            }
        }
        for unit in program.units() {
            let module: &'p ModulePath = &unit.file.module;
            let std = unit.file.is_std;
            // [decl-id] A key is a function of the declaration alone: std's
            // first declaration of a name is the name, every other
            // declaration `Name§module`, whatever else the program declares.
            let key_in = |name: &'p str, first: &HashMap<&'p str, &'p ModulePath>| -> &'p str {
                match first.get(name) {
                    Some(m) if std && *m == module => name,
                    _ => crate::typekey::keyed(name, &module.to_string()),
                }
            };
            let first_type = &first_std_type;
            let first_handler = &first_std_handler;
            for item in &unit.ast.items {
                use crate::decl_id::DeclKind;
                let (addr, key, kind, name) = match item {
                    Item::Struct(s) => (s as *const StructDecl as usize, key_in(&s.name.name, first_type), DeclKind::Struct, &s.name.name),
                    Item::Effect(e) => (e as *const EffectDecl as usize, key_in(&e.name.name, first_type), DeclKind::Effect, &e.name.name),
                    Item::Type(t) => (t as *const TypeDecl as usize, key_in(&t.name.name, first_type), DeclKind::Type, &t.name.name),
                    Item::Handler(h) if first_type.get(h.name.name.as_str()).is_some_and(|m| *m != module) => (
                        h as *const HandlerDecl as usize,
                        crate::typekey::keyed(&h.name.name, &module.to_string()),
                        DeclKind::Handler,
                        &h.name.name,
                    ),
                    Item::Handler(h) => (h as *const HandlerDecl as usize, key_in(&h.name.name, first_handler), DeclKind::Handler, &h.name.name),
                    _ => continue,
                };
                symbols.decl_keys.insert(addr, key);
                symbols.key_modules.insert(key, module);
                // [decl-id] The id the key spells (a type is not overloaded:
                // no signature, and the ordinal a duplicate would take is
                // not a key of its own).
                let id = crate::decl_id::DeclId::intern(crate::decl_id::DeclPath { module: module.clone(), kind, path: vec![name.clone()], sig: None, ordinal: 0 });
                symbols.id_keys.entry(id).or_insert(key);
            }
        }
        // [union-decl] The tags the program's unions declare.
        // [tag-unit] A payload-less tag is an empty struct of the same name at
        // the IR boundary, keyed by its written name (the erased type of a
        // value of it carries no table). Two unions declaring one payload-less
        // name share the struct.
        let mut taken: HashSet<&'p str> = HashSet::new();
        for t in crate::ceiling::declared_tags(program) {
            let name: &'p str = t.name;
            symbols.union_tags.insert(name);
            if !t.unit {
                continue;
            }
            if symbols.unit_tag_structs.contains_key(name) {
                continue;
            }
            // A name a type of the program holds as its key is no unit tag: the
            // declaration reports it (`union-decl:tag-taken`).
            if symbols.key_modules.contains_key(name) {
                taken.insert(name);
                continue;
            }
            symbols.unit_tags_of.entry(t.decl as *const TypeDecl as usize).or_default().push(name);
            let decl: &'p StructDecl = unit_struct(&salvo_syntax::ast::Ident { name: name.to_string(), span: t.span }, t.decl.exported, t.span);
            symbols.unit_tag_structs.insert(name, decl);
            symbols.unit_tag_unions.insert(name, t.decl.name.name.as_str());
            symbols.structs.insert(name, decl);
            symbols.decl_keys.insert(decl as *const StructDecl as usize, name);
            symbols.key_modules.insert(name, t.module);
            let id = crate::decl_id::DeclId::intern(crate::decl_id::DeclPath { module: t.module.clone(), kind: crate::decl_id::DeclKind::Tag, path: vec![name.to_string()], sig: None, ordinal: 0 });
            symbols.id_keys.entry(id).or_insert(name);
        }
        for name in taken {
            symbols.union_tags.remove(name);
        }
        let keys = symbols.decl_keys.clone();
        // [qual-identity] Which std module first declared each qualifier name.
        let mut first_std_qual: HashMap<&'p str, &'p ModulePath> = HashMap::new();
        let key = |addr: usize, name: &'p str| -> &'p str { keys.get(&addr).copied().unwrap_or(name) };
        for unit in program.units() {
            for item in &unit.ast.items {
                match item {
                    Item::Fn(f) if f.intrinsic => symbols.intrinsic_fns.entry(&f.name.name).or_default().push(f),
                    Item::Fn(_) => {}
                    // [fn-rename] A rename introduces no declaration: it is a
                    // scope-local name for one that already exists, and it is
                    // erased before emission.
                    Item::Rename(_) => {}
                    // [mod-namespace] Flattened away before symbol collection.
                    Item::Namespace(_) => {}
                    Item::Struct(s) => {
                        symbols.structs.insert(key(s as *const StructDecl as usize, &s.name.name), s);
                    }
                    Item::Effect(e) => {
                        let k = key(e as *const EffectDecl as usize, &e.name.name);
                        symbols.effects.insert(k, e);
                    }
                    Item::Handler(h) => {
                        let k = key(h as *const HandlerDecl as usize, &h.name.name);
                        symbols.handlers.insert(k, h);
                        symbols.handler_modules.insert(k, &unit.file.module);
                    }
                    Item::Fns(_) => {}
                    Item::Qualifier(q) => {
                        // [qual-identity] std's first declaration of a name is
                        // the name (std's text is fixed, and its claims are
                        // named by the compiler), every other `Name§module`.
                        let module: &'p ModulePath = &unit.file.module;
                        let plain = unit.file.is_std && *first_std_qual.entry(q.name.name.as_str()).or_insert(module) == module;
                        let k: &'p str = if plain { &q.name.name } else { crate::typekey::keyed(&q.name.name, &module.to_string()) };
                        symbols.qualifiers.entry(k).or_default().push(q);
                        symbols.qual_keys.insert(q as *const QualifierDecl as usize, k);
                        symbols.qualifier_modules.push((q, &unit.file.module));
                    }
                    // An `intrinsic type` is the compiler's; anything else
                    // is an alias, since a bodiless non-intrinsic `type` is
                    // a parse error [decl-body].
                    // [platform-type] A platform type is opaque the same way:
                    // a name with no Salvo representation.
                    Item::Type(t) if t.intrinsic || t.platform => {
                        symbols.intrinsic_types.insert(key(t as *const TypeDecl as usize, &t.name.name), t);
                    }
                    Item::Type(t) => {
                        symbols.type_aliases.insert(key(t as *const TypeDecl as usize, &t.name.name), t);
                    }
                    Item::Import(_) => {}
                    // [qual-refn] A refinement declares no symbol of its
                    // own: it names a function declared elsewhere. Its
                    // index is built by `refine::collect`, which needs
                    // per-file *visibility* rather than the flat table.
                    Item::Refn(_) => {}
                    // [test-decl] Likewise: a `test` declares no symbol. In
                    // an annex it is an ordinary fn by now [test-run]; here
                    // it can only be one resolution is about to refuse
                    // [test-file].
                    Item::Test(_) => {}
                    // [effect-alias] Expanded away before symbol collection.
                    Item::EffectAlias(_) => {}
                    // [call-over] Resolved by name, like an effect alias.
                    Item::OverParts(_) => {}
                }
            }
        }
        // [actor-message] Each actor effect's arms, in send order: the arm
        // structs are declared beside the effect, in its module.
        for unit in program.units() {
            for item in &unit.ast.items {
                let Item::Effect(e) = item else { continue };
                if !e.is_actor || !e.generics.is_empty() {
                    continue;
                }
                let ekey = key(e as *const EffectDecl as usize, &e.name.name);
                let mut arms: Vec<&'p str> = Vec::new();
                for (idx, _) in e.fns.iter().enumerate().filter(|(_, f)| f.is_send) {
                    let name = crate::message::arm_name(e, idx);
                    let found = unit.ast.items.iter().find_map(|it| match it {
                        Item::Struct(s) if s.message_arm.is_some() && s.name.name == name => Some(key(s as *const StructDecl as usize, &s.name.name)),
                        _ => None,
                    });
                    if let Some(k) = found {
                        arms.push(k);
                    }
                }
                if !arms.is_empty() {
                    symbols.message_arms.insert(ekey, arms);
                }
            }
        }
        symbols
    }
}


/// [tag-unit] The empty struct standing for a payload-less tag. Interned for
/// the process, as declaration ids and type keys are: it is a function of
/// the tag's own text, so the same tag has the same struct in every program
/// that holds it, and `Symbols` can borrow it for as long as the program. A
/// language server leaks one small declaration per distinct text of a tag
/// (an edit that moves it is a new one), as it does a type key.
fn unit_struct(name: &salvo_syntax::ast::Ident, exported: bool, span: salvo_syntax::span::Span) -> &'static StructDecl {
    static POOL: std::sync::Mutex<Option<HashMap<String, Vec<&'static StructDecl>>>> = std::sync::Mutex::new(None);
    let made = StructDecl {
        docs: Vec::new(),
        annotations: Vec::new(),
        exported,
        name: name.clone(),
        generics: Vec::new(),
        generic_canbe: Vec::new(),
        generic_not_canbe: Vec::new(),
        fn_slots: Vec::new(),
        effect_generics: Vec::new(),
        obligations: Vec::new(),
        auto_qualifiers: Vec::new(),
        fields: Vec::new(),
        fns: Vec::new(),
        refns: Vec::new(),
        linear: false,
        opaque: false,
        noremote: false,
        comptime: false,
        message_arm: None,
        union_arm: None,
        span,
    };
    let mut pool = POOL.lock().unwrap_or_else(|e| e.into_inner());
    let same_name = pool.get_or_insert_with(HashMap::new).entry(name.name.clone()).or_default();
    if let Some(found) = same_name.iter().find(|s| ***s == made) {
        return found;
    }
    let leaked: &'static StructDecl = Box::leak(Box::new(made));
    same_name.push(leaked);
    leaked
}
