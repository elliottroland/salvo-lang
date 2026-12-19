//! Abstract syntax tree for Salvo.
//!
//! The AST is deliberately close to the surface syntax; desugaring (e.g.
//! `T?` -> `T | None`) happens during lowering in `salvo-core`.

use std::fmt;

use crate::span::Span;

#[derive(Clone, Debug, PartialEq)]
pub struct Ident {
    pub name: String,
    pub span: Span,
}

/// [ctor-sugar] The callee of a type-named call as written, as a structure:
/// the qualifiers in written order, then the owner path (`Shapes.Pool` is two
/// segments). `Mut Shapes.Pool(1)` is `{[Mut], [Shapes, Pool]}`; `Foo_Bar(1)`
/// and `Foo Bar(1)` are different callees, `{[], [Foo_Bar]}` and
/// `{[Foo], [Bar]}`. The call keeps its callee identifier too, holding
/// [`TypeCallee::flat_key`], the key a type-named head registers under.
#[derive(Clone, Debug, PartialEq)]
pub struct TypeCallee {
    pub qualifiers: Vec<Ident>,
    pub owner: Vec<Ident>,
    /// `.S(…)`: the owner is left to the expected type.
    pub dot: bool,
}

impl TypeCallee {
    /// The callee a type as written names: its qualifiers, and its base split at
    /// the dots of a namespaced name. `None` for a type that is not named.
    pub fn of_type(ty: &Type) -> Option<TypeCallee> {
        let Type::Named { qualifiers, base } = ty else { return None };
        let dot = base.name.name.starts_with('.');
        let mut start = base.name.span.start + u32::from(dot);
        let mut owner = Vec::new();
        for seg in base.name.name.trim_start_matches('.').split('.') {
            let mut span = base.name.span;
            span.start = start;
            span.end = start + seg.len() as u32;
            owner.push(Ident { name: seg.to_string(), span });
            start += seg.len() as u32 + 1;
        }
        Some(TypeCallee { qualifiers: qualifiers.iter().map(|q| q.name.clone()).collect(), owner, dot })
    }

    /// The callee a bare name reads as: no qualifiers, the owner split at its dots.
    pub fn of_name(name: &Ident) -> TypeCallee {
        let ty = Type::Named {
            qualifiers: Vec::new(),
            base: TypeRef {
                name: name.clone(),
                args: Vec::new(),
                value_args: Vec::new(),
                from: Vec::new(),
                at: None,
                binder: false,
                established: false,
                union_head: false,
                alias: None,
                span: name.span,
            },
        };
        Self::of_type(&ty).expect("a named type")
    }

    /// The owner as the dotted name a type of a namespace goes by (`Shapes.Pool`).
    pub fn owner_name(&self) -> String {
        self.owner.iter().map(|s| s.name.as_str()).collect::<Vec<_>>().join(".")
    }

    /// Whether two callees are written with the same names, in the same order.
    pub fn same_names(&self, other: &TypeCallee) -> bool {
        let names = |v: &[Ident]| v.iter().map(|i| i.name.clone()).collect::<Vec<_>>();
        self.dot == other.dot && names(&self.qualifiers) == names(&other.qualifiers) && names(&self.owner) == names(&other.owner)
    }

    /// The qualifiers then the owner, space-joined: the call as written.
    pub fn written(&self) -> String {
        let dot = if self.dot { "." } else { "" };
        let mut parts: Vec<String> = self.qualifiers.iter().map(|q| q.name.clone()).collect();
        parts.push(format!("{dot}{}", self.owner_name()));
        parts.join(" ")
    }
}

/// A parsed source file.
#[derive(Clone, PartialEq)]
pub struct Module {
    /// [doc-module] The module's own documentation: the first `//` comment
    /// run in the file, when it documents no declaration — a blank line
    /// follows it, or the file's first `import` (an import carries no docs,
    /// so a run directly above one is the module's). One entry per line,
    /// `//` and one leading space stripped, as for [doc-comment]. Empty when
    /// the file opens with code, or when its first comment run sits directly
    /// above a declaration (that run is the declaration's).
    pub docs: Vec<String>,
    pub items: Vec<Item>,
    /// [mod-use] Module-level `use H()` bindings: bound once, on first use,
    /// for the life of the process, and visible to every function of the
    /// module without being declared. Allowed in std's runtime module only
    /// (user decision 2026-10-02, runtime E4); empty everywhere else.
    pub uses: Vec<ModuleUse>,
    /// [mod-namespace] The dotted paths of every `namespace` declared in this
    /// file (`AttributeValue`, `Outer`, `Outer.Inner`), recorded when the
    /// namespace bodies were flattened into dotted names. A namespace leaves
    /// no other trace after flattening, so this is how `check_dot_names`, the
    /// `.Thing` sugar and LSP know a dotted prefix was a namespace — a
    /// namespace may share its name with a type, so it is not enough to look
    /// for a declaration [mod-namespace].
    pub namespaces: Vec<String>,
    /// [mod-namespace] The dotted paths of the `namespace` *blocks* of this
    /// file, a subset of `namespaces` (which also holds the namespaces dotted
    /// heads declare). A dotted head's first segment never names one
    /// [fn-dotted-head].
    pub blocks: Vec<String>,
    /// [node-id] Every declaration's run of node ordinals, in numbering
    /// order (`node_id::number`): the file's own nodes (its imports,
    /// renames, refinements and module-level `use`s) first, then each
    /// declaration, a member after its container's own nodes. Empty until
    /// the module is numbered.
    pub node_ranges: Vec<NodeRange>,
    /// [node-file] The tag numbering stamps on every span of this file
    /// (`Span::file`): given by a program's driver, which knows the file
    /// (`salvo_core::source::file_tag`); `NO_FILE` for a bare parse.
    pub file_tag: u32,
    /// [fmt-comments] [fmt-blank-lines] The file's comments that are no
    /// docs, and its blank lines: beside the tree, for the printer alone
    /// (equal whatever it holds, and not in the debug form).
    pub trivia: crate::trivia::Trivia,
    /// [proj-root-slot] Every fn's signature as written, with where its root
    /// slots occur (`roots::lower`): beside the tree, for the checker
    /// (equal whatever it holds, and not in the debug form).
    pub written_sigs: crate::roots::WrittenSigs,
    /// [proj-root-slot] The spans of the projections outside a signature
    /// whose root slots `roots::lower` refused, left rootless: the checker
    /// does not refuse them again [proj-body-roots] (equal whatever it
    /// holds, and not in the debug form).
    pub refused_slots: crate::roots::RefusedSlots,
    /// [diag-parse-scope] The declarations the parser could not build: the
    /// text it skipped to the next item, and the names declared there. Not
    /// in the debug form.
    pub dropped: Vec<DroppedItem>,
}

/// [diag-parse-scope] A declaration the parser dropped: from its first token
/// to where recovery stopped, and every name a declaration keyword in that
/// text introduces (`struct P`, `fn Json.to_str` gives `to_str`), so what
/// names a dropped declaration can be told from what is wrong on its own.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct DroppedItem {
    pub span: Span,
    pub names: Vec<String>,
    /// An `import`: what it would have brought into scope is unknown, so
    /// nothing else of its file is reliable.
    pub import: bool,
}

impl Default for Module {
    fn default() -> Self {
        Module {
            docs: Vec::new(),
            items: Vec::new(),
            uses: Vec::new(),
            namespaces: Vec::new(),
            blocks: Vec::new(),
            node_ranges: Vec::new(),
            file_tag: crate::span::NO_FILE,
            trivia: Default::default(),
            written_sigs: Default::default(),
            refused_slots: Default::default(),
            dropped: Vec::new(),
        }
    }
}

/// The tree, without the numbering (`node_ranges`): what the parser made.
impl fmt::Debug for Module {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Module { docs, items, uses, namespaces, blocks: _, node_ranges: _, file_tag: _, trivia: _, written_sigs: _, refused_slots: _, dropped: _ } = self;
        f.debug_struct("Module").field("docs", docs).field("items", items).field("uses", uses).field("namespaces", namespaces).finish()
    }
}

/// [node-id] One declaration's nodes: ordinals `first..first + len` of its
/// file. `item` and `sub` say which declaration, as `DeclLoc` does (`sub` 0
/// for the item, the member's position plus one for a member);
/// [`NodeRange::FILE`] for the file's own nodes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct NodeRange {
    pub first: u32,
    pub len: u32,
    pub item: u32,
    pub sub: u32,
}

impl NodeRange {
    /// The `item` of the file's own nodes, which no declaration holds.
    pub const FILE: u32 = u32::MAX;
}

/// [mod-use] One module-level `use`.
#[derive(Clone, Debug, PartialEq)]
pub struct ModuleUse {
    pub handler: Expr,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    Import(ImportDecl),
    Type(TypeDecl),
    Struct(StructDecl),
    Qualifier(QualifierDecl),
    Effect(EffectDecl),
    Handler(HandlerDecl),
    Fns(FnsDecl),
    Fn(FnDecl),
    /// [effect-alias] `effects IO = [Console, Fs, Streams]` — a named effect
    /// group, expanded to its members before resolution.
    EffectAlias(EffectAliasDecl),
    /// [call-over] `over Key = Json | *`: a named part list, expanded in
    /// place wherever an `over` clause names it.
    OverParts(OverPartsDecl),
    /// [mod-namespace] `namespace X { … }` — a nestable grouping of top-level
    /// declarations. Its body is itself a list of items (any declaration, and
    /// nested namespaces). Flattened to dotted names [name-dot] before
    /// resolution, so nothing downstream sees the block form.
    Namespace(NamespaceDecl),
    /// A top-level `refn` [qual-refn]: a refinement written by the
    /// *consumer* rather than by a qualifier, which is how two
    /// conflicting refinements are reconciled in one's own module.
    Refn(RefnDecl),
    /// `rename fn add2 = add(a: Int, b: Int)` [fn-rename].
    Rename(RenameDecl),
    /// [test-decl] `test "an empty heap pops nothing" { … }` — a test,
    /// named by a string. Legal only in a `<module>.test.sv` companion
    /// [test-file]; expanded into an ordinary exported fn before
    /// resolution (`desugar::expand_tests`), so nothing downstream knows
    /// the form exists.
    Test(TestDecl),
}

impl Item {
    /// The span the declaration covers.
    pub fn span(&self) -> Span {
        match self {
            Item::Import(i) => i.span,
            Item::Type(t) => t.span,
            Item::Struct(s) => s.span,
            Item::Qualifier(q) => q.span,
            Item::Effect(e) => e.span,
            Item::Handler(h) => h.span,
            Item::Fns(g) => g.span,
            Item::Fn(f) => f.span,
            Item::EffectAlias(a) => a.span,
            Item::OverParts(o) => o.span,
            Item::Namespace(n) => n.span,
            Item::Refn(r) => r.span,
            Item::Rename(r) => r.span,
            Item::Test(t) => t.span,
        }
    }
}

/// [test-decl] `test "trim removes both edges" { … }`: a test declaration.
///
/// Named by a **string literal** rather than an identifier — a test name is
/// prose, and there is nothing to call it by, so no identifier is invented
/// (user decision 2026-09-23). Not a function: it takes no parameters,
/// declares no effects and returns nothing, and `export test` is refused —
/// a test is run, never referenced.
#[derive(Clone, Debug, PartialEq)]
pub struct TestDecl {
    /// The `//` comment block directly above the declaration, one entry
    /// per line, `//` and one leading space stripped [doc-comment].
    pub docs: Vec<String>,
    /// The name as written, with no quotes. Interpolation is refused: the
    /// runner enumerates and filters tests without running anything, so a
    /// name has to be knowable statically [test-decl].
    pub name: String,
    /// The span of the name literal — the test's identity for diagnostics,
    /// and (uniquely per test) the span the synthesized fn is keyed by.
    pub name_span: Span,
    /// [test-kind] The kind written before the name (`test property(…) "…"`):
    /// a `comptime fn` whose first parameter is a `Test`, found by name where
    /// the test is expanded (comptime); `None` is `plain`. A kind's arguments
    /// and the test's own parameters are below.
    pub kind: Option<Ident>,
    /// [test-kind] The kind's arguments, `name=value`: comptime constants,
    /// checked where the test is expanded.
    pub args: Vec<(Ident, Expr)>,
    /// [test-kind] The test's parameters, written after the name as a fn's
    /// are; what the kind does with them (draw them, refuse them) is its own.
    pub params: Vec<Param>,
    pub body: Block,
    pub span: Span,
}

/// `refn add(list: Mut List<T>, elem: T) -> [list: +NonEmpty]`
/// [qual-refn]: additional deductions for a function *someone else*
/// declared, stated by the qualifier whose claim they are about.
///
/// The syntax is deliberately narrower than a `fn`'s: a refinement cannot
/// declare effects or a return type (it does not change what the function
/// *does*, only what is known afterwards), and its deduction entries can
/// only add or remove state qualifiers — never decide whether a parameter
/// is kept. The parameter list is there to pick one overload
/// [qual-refn-match], so it carries types *and* names.
#[derive(Clone, Debug, PartialEq)]
pub struct RefnDecl {
    /// The `//` comment block directly above the declaration, one entry
    /// per line, `//` and one leading space stripped [doc-comment]. Merged
    /// into the refined function's documentation wherever the refinement
    /// applies [qual-refn-docs].
    pub docs: Vec<String>,
    /// The name of the function being refined.
    pub name: Ident,
    /// [qual-refn-match] An optional `@module` selector on the refn
    /// (`refn add@core.list(...)`): scopes the *match* to that module's
    /// overloads of the name, so a same-named fn elsewhere is excluded.
    pub at: Option<Ident>,
    /// Type parameters written on the refinement itself. A refinement in a
    /// qualifier body also sees the *qualifier's* parameters, which come
    /// first when matching an overload [qual-refn-match].
    pub generics: Vec<Ident>,
    pub params: Vec<Param>,
    /// [qual-refn-match] A trailing `*` matches all remaining parameters of
    /// a candidate (`refn add(list: List<T>, *)`): the refn is a *gate*, so
    /// it need not spell every parameter.
    pub wildcard: bool,
    pub deductions: Vec<RefnDeduction>,
    /// [deduce-conditional] A `-> subject is Q` response: the refn applies
    /// the conditional claim to the Bool result of each matched fn (6c).
    pub response: Option<Vec<ConditionalResponse>>,
    pub span: Span,
}

/// [fn-rename] `rename fn add2 = add(a: Int | Str, b: Int | Str)`: a
/// scope-local name for **one** overload, which from that point on stops
/// answering to its own name (user decision 2026-09-07). Not an alias: the
/// renamed overload leaves the `add` candidate set for the rest of the
/// scope, which is what makes it a way *out* of an ambiguity rather than a
/// second way in.
///
/// The parameter list identifies the overload and nothing else — same names,
/// same types, type parameters positional, as `refn` matches [qual-refn-match].
/// Effects, deductions and a return type may not be written: none of them
/// takes part in selecting an overload, so writing one could only be wrong.
#[derive(Clone, Debug, PartialEq)]
pub struct RenameDecl {
    /// The `//` comment block above the declaration [doc-comment].
    pub docs: Vec<String>,
    /// The new name.
    pub name: Ident,
    /// The overload's own name.
    pub target: Ident,
    /// Type parameters written on the rename, matched positionally against
    /// the declaration's.
    pub generics: Vec<Ident>,
    pub params: Vec<Param>,
    pub span: Span,
}

/// One entry of a refinement's deduction list [qual-refn]:
/// `[list: +NonEmpty]`, `[list: -Sorted]`, or both.
///
/// A separate type from [`Deduction`] on purpose: a refinement can *only*
/// add and remove, so the restriction is structural rather than a check on
/// a shape that could express more.
#[derive(Clone, Debug, PartialEq)]
pub struct RefnDeduction {
    pub param: Ident,
    /// `+Q`: the call establishes `Q`.
    pub add: Vec<TypeRef>,
    /// `-Q`: the call invalidates `Q`.
    pub remove: Vec<TypeRef>,
    /// [qual-preserve] `preserve Q`: the call does not invalidate the
    /// dependent claims other values hold about this parameter
    /// [qual-depend]. A refinement may only preserve its own qualifier's
    /// claim, like everything else it says [qual-refn].
    pub preserve: Vec<TypeRef>,
    pub span: Span,
}

/// `fns Field<T> { fn add(a: T, b: T) -> T ... }` [implicit-group]: a
/// named bundle of implicit parameters, written once and spread into a
/// signature as `?Field<T>`.
///
/// Not a struct and never a value: the members are *parameters* after
/// expansion, which is what keeps a group free of any runtime
/// representation — nothing is boxed, and neither backend needs to know
/// groups exist. Declaring it as a struct of fn-typed fields would need
/// `Box<dyn Fn>` fields on Rust (`impl Trait` is illegal in a field type)
/// and a member call [fn-member-call] would make `group.f(x)` call the
/// field rather than reach `f(group, x)`.
#[derive(Clone, Debug, PartialEq)]
pub struct FnsDecl {
    /// The `//` comment block directly above the declaration, one entry
    /// per line, `//` and one leading space stripped [doc-comment].
    pub docs: Vec<String>,
    /// [mod-export] `export`: visible to other modules. Declarations are
    /// module-private by default (user decision 2026-09-18), so this is the
    /// whole of a module's public surface — a name without it can be used
    /// only inside the file that declares it [mod-file].
    pub exported: bool,
    pub name: Ident,
    pub generics: Vec<Ident>,
    /// [effect-var] Which of `generics` are effect variables (`fns Next<It,
    /// T, [E]>`): a member's effect list may name one, and a spread or an
    /// obligation fills it with a row, or leaves the trailing one out for
    /// `[]`.
    pub effect_generics: Vec<Ident>,
    /// Member signatures: bodiless, like an effect's [effect-decl].
    pub fns: Vec<FnDecl>,
    /// [implicit-with] The group's own deduction clause — `fns Hashed<T>
    /// => eq with hash { … }` — which travels with its members wherever the
    /// group is spread: spreading a group opts into its deductions along with
    /// its functions (user decision 2026-09-26). Only `with` entries are
    /// meaningful here; a group has no body and no parameters of its own.
    pub deductions: Vec<Deduction>,
    pub span: Span,
}

/// [effect-alias] `effects IO = [Console, Fs, Streams]` — a named group of
/// effects, shorthand for its member list anywhere an effect list appears. An
/// alias may name other aliases. It is resolved in scope like a type alias
/// and flattened wherever an effect list is lowered (the checker's
/// `expand_effect_refs`), as a prerequisite is added there [effect-prereq]. `use`/`spawn`/`any` are refused (an alias is a set
/// of effects, not a per-fn capability).
#[derive(Clone, Debug, PartialEq)]
pub struct EffectAliasDecl {
    /// The `//` comment block directly above the declaration [doc-comment].
    pub docs: Vec<String>,
    /// [mod-export] `export`: visible to other modules.
    pub exported: bool,
    /// The alias name — capitalized, like an effect [name-casing].
    pub name: Ident,
    /// The effects it stands for, as an effect list (named effects and other
    /// aliases; `use`/`spawn`/`any` rejected by the expansion).
    pub effects: Vec<EffectRef>,
    pub span: Span,
}

/// [call-over] `over Key = Json | *`: a named list of `over` alternatives,
/// so functions that must carve a union alike (a `hash` and an `eq` for one
/// key type) name the parts once. A clause naming it takes its alternatives
/// in place, in written order; its types resolve where it is declared.
#[derive(Clone, Debug, PartialEq)]
pub struct OverPartsDecl {
    /// The `//` comment block directly above the declaration [doc-comment].
    pub docs: Vec<String>,
    /// [mod-export] `export`: visible to other modules.
    pub exported: bool,
    /// The list's name, capitalized like a type [name-casing].
    pub name: Ident,
    /// The alternatives, as an `over` clause writes them (no `else`).
    pub alts: Vec<OverAlt>,
    pub span: Span,
}

/// `import path.to.item (as alias)?`
#[derive(Clone, Debug, PartialEq)]
pub struct ImportDecl {
    pub path: Vec<Ident>,
    /// [path-slash] `import shop/list/`: the trailing `/` says the last
    /// segment names a module, never a member of the one before it.
    pub module_mark: bool,
    pub alias: Option<Ident>,
    pub span: Span,
}

/// [mod-namespace] `namespace X { items }`, or the terminal form `namespace X ...`
/// whose body is the rest of the enclosing file [expr-terminal-scope].
///
/// A nestable grouping: `items` may hold any top-level declaration, including
/// further `Namespace`s. Before resolution the body is flattened — each inner
/// declaration's name is prefixed with `X.` (recursively, `X.Y.Thing`) and the
/// declaration hoisted to module level — so the rest of the compiler sees only
/// the dotted names it already understands [name-dot].
#[derive(Clone, Debug, PartialEq)]
pub struct NamespaceDecl {
    /// The `//` comment block directly above the declaration [doc-comment].
    pub docs: Vec<String>,
    /// [mod-namespace] `export namespace X`: exports *every* member (D6). An inner
    /// `export` still works and is redundant under this (D7).
    pub exported: bool,
    /// The namespace name — a single capitalized segment [name-casing].
    pub name: Ident,
    /// The declarations inside the namespace, in source order.
    pub items: Vec<Item>,
    /// True for the terminal form `namespace X ...` (body is the rest of the
    /// file) rather than a braced `{ … }` block [expr-terminal-scope].
    pub terminal: bool,
    pub span: Span,
}

/// `intrinsic type Str`, `intrinsic type List<T> canbe Mut`, or a type alias
/// `type Result<S, T> = Ok S | Err T`.
#[derive(Clone, Debug, PartialEq)]
pub struct TypeDecl {
    /// The `//` comment block directly above the declaration, one entry
    /// per line, `//` and one leading space stripped [doc-comment].
    pub docs: Vec<String>,
    /// [mod-export] `export`: visible to other modules. Declarations are
    /// module-private by default (user decision 2026-09-18), so this is the
    /// whole of a module's public surface — a name without it can be used
    /// only inside the file that declares it [mod-file].
    pub exported: bool,
    /// `intrinsic`: declared by the standard library and implemented inside
    /// the compiler — every backend must lower every one of them
    /// [backend-intrinsic] [platform-intrinsic-fn] [platform-intrinsic-std-only]. A flag
    /// rather than an enum: it is the only backing modifier there is, now
    /// that `external`/`define` are gone (user decision 2026-09-05).
    pub intrinsic: bool,
    /// [linear-group] `linear intrinsic type Reply<T>` — the exactly-once
    /// obligation on an **opaque** type (user decision 2026-09-15, taken for
    /// the first linear type whose representation belongs to the backend: a
    /// reply token is a scheduler handle, so there is nothing to make a
    /// `linear struct` out of). The struct modifier's rules apply unchanged —
    /// the declaring file must contain a discharger, and every value owes.
    /// Only an `intrinsic type` may carry it, never an alias.
    pub linear: bool,
    /// [net-noremote] `noremote intrinsic type Pool`: no wire form — a value of
    /// it cannot cross to another machine, and neither can anything holding
    /// one. The opt-out of serializable-by-default (user decision
    /// 2026-09-26); std marks its process-local handles with it.
    pub noremote: bool,
    /// [comptime-fields] `comptime type Type = Struct | Union | …`: an alias
    /// over compile-time structs, itself compile-time only.
    pub comptime: bool,
    /// [platform-type] `platform type Client`: an opaque handle to a host
    /// object, implemented by a class or struct of the same name in the
    /// module's platform implementation file. Never an alias; always
    /// `noremote` (a host object has no wire form).
    pub platform: bool,
    /// [platform-type] `threadsafe platform type Parker`: the handle may be
    /// used from several threads at once (Rust adds `Sync`).
    pub threadsafe: bool,
    /// [platform-iterable] `iterable platform type List<T> : Iter<self, It, T>`:
    /// a `for` over a value of it is the host's own loop, over the host's
    /// `each` (and, on Rust, `each_mut`) rather than the Salvo pass.
    pub iterable: bool,
    pub name: Ident,
    pub generics: Vec<Ident>,
    /// [union-row] The row parameter written last in the generics, `type
    /// Result<T, ...E>`. It is in `generics` too, at its written position, as
    /// an effect variable is, so type arguments stay positional; this says
    /// which one is the row.
    pub row: Option<Ident>,
    /// [linear-container] Per-parameter `canbe` opt-ins, exactly as a
    /// struct's (`intrinsic type List<T canbe linear>`, user decision
    /// 2026-09-16): an opaque container opts a parameter into holding
    /// **linear** values, and the instantiation is then linear exactly when
    /// that argument is. An opaque type has no fields to inspect, so an opted
    /// parameter is taken to reach one — which is what `List` means by
    /// holding its elements.
    pub generic_canbe: Vec<(Ident, TypeRef)>,
    /// [generic-canbe-mut] `<T !canbe Mut>`: the type parameters that never
    /// bind a type carrying `Mut` (a writable owned value or a writable
    /// place). Only `Mut` may follow `!canbe`.
    pub generic_not_canbe: Vec<(Ident, TypeRef)>,
    /// [cmp-carry] The **slot list** in the generics, after the type
    /// parameters: `intrinsic type SortedSet<T>(?cmp: (T, T) -> Int = cmp)`, or a
    /// group spread (`?Ordered<T>`). Each slot carries an identity, not a type, so
    /// they are kept apart from `generics` — arity, `canbe` and substitution are
    /// about types only.
    pub fn_slots: Vec<SlotDecl>,
    /// Auto-qualifiers, e.g. `canbe Mut` [type-canbe-mut]: the type opts
    /// into the language-level `Mut` qualifier (like `struct ... canbe
    /// Mut` [struct-mut]).
    pub auto_qualifiers: Vec<TypeRef>,
    pub alias: Option<Type>,
    /// [group-obligation] [obligation-by] Obligations on a type declaration
    /// (comptime round 2, R-1): `type Source = Manual | Imported : ToStr<self>
    /// by auto` is how a **named union** opts into a capability, and
    /// `intrinsic type List<T> canbe Mut : Hashed<self>` how an opaque type
    /// declares its canonical one. Written last, after the alias or the
    /// `canbe` list.
    pub obligations: Vec<Obligation>,
    /// [type-union-body] [fn-attached] Functions written inside a **named
    /// union**'s body (`type Json = A | B { fn to_str(json: Json in _) -> Str
    /// … }`): declared on the type exactly as a struct body's are, hoisted to
    /// module level by the same desugaring. Always empty on an opaque type,
    /// whose body holds refinements only.
    pub fns: Vec<FnDecl>,
    /// [qual-refn-type] The refinements of the optional body: an opaque
    /// type's (`platform type List<T> … { refn add(…) => list: +NonEmpty }`),
    /// where they are all the body may hold, or a named union's
    /// [type-union-body], beside its fns.
    pub refns: Vec<RefnDecl>,
    pub span: Span,
}

impl TypeDecl {
    /// [type-union-body] Whether this declaration names a union — `A | B`, or
    /// `T?`, which is `T | None` — and so may have a body of fns: the alias
    /// form that is a type of its own arms rather than another name for one
    /// type.
    pub fn is_named_union(&self) -> bool {
        Self::alias_is_union(self.alias.as_ref())
    }

    /// [type-union-body] Whether an alias's right-hand side is a union, the
    /// test [`TypeDecl::is_named_union`] makes, for the parser, which asks
    /// before the declaration is built.
    pub fn alias_is_union(alias: Option<&Type>) -> bool {
        matches!(alias, Some(Type::Union { .. } | Type::Nullable { .. } | Type::Marked { .. }))
    }
}

/// `struct Person canbe Mut { name: Str, ... }`, optionally with an
/// obligation clause: `linear struct Lines : Next<self, Str> canbe Mut { ... }`
/// [group-obligation].
#[derive(Clone, Debug, PartialEq)]
pub struct StructDecl {
    /// The `//` comment block directly above the declaration, one entry
    /// per line, `//` and one leading space stripped [doc-comment].
    pub docs: Vec<String>,
    /// [comptime-qualifier] The comptime qualifiers `for Struct` written
    /// before the declaration (`Named("rm") export struct Remove`): read by
    /// comptime code, erased everywhere else.
    pub annotations: Vec<TypeRef>,
    /// [mod-export] `export`: visible to other modules. Declarations are
    /// module-private by default (user decision 2026-09-18), so this is the
    /// whole of a module's public surface — a name without it can be used
    /// only inside the file that declares it [mod-file].
    pub exported: bool,
    pub name: Ident,
    pub generics: Vec<Ident>,
    /// Per-type-parameter opt-ins, `<T canbe linear>` [linear-generics]:
    /// a **conditional container** — the struct is linear exactly when the
    /// instantiation puts a linear type in a field the parameter reaches
    /// (user decision 2026-09-12).
    pub generic_canbe: Vec<(Ident, TypeRef)>,
    /// [generic-canbe-mut] `<T !canbe Mut>`: the type parameters that never
    /// bind a type carrying `Mut` (a writable owned value or a writable
    /// place). Only `Mut` may follow `!canbe`.
    pub generic_not_canbe: Vec<(Ident, TypeRef)>,
    /// [struct-slot] [cmp-carry] The **slot list**, as a type declaration
    /// has it: `struct Map<K, V>(?hash: (K) -> Long, ?eq: (K, K) -> Bool)`.
    /// The identity is carried by the struct's *type*; no value stores it.
    pub fn_slots: Vec<SlotDecl>,
    /// [effect-var] The generics written `[E]`, as a fn's
    /// (`FnDecl::effect_generics`): in `generics` too, at their position.
    pub effect_generics: Vec<Ident>,
    /// Obligations [group-obligation]: `fns` groups this type promises
    /// to satisfy, written `: Group<Args>` after the generics and before
    /// `canbe`. Each member of each named group must have a matching
    /// visible fn, with `self` in the argument list standing for this type —
    /// checked at this declaration, not at a use site.
    pub obligations: Vec<Obligation>,
    /// Auto-qualifiers, e.g. `canbe Mut`.
    pub auto_qualifiers: Vec<TypeRef>,
    pub fields: Vec<FieldDecl>,
    /// [fn-attached] Functions written **inside** the body: declared on the
    /// type, so they travel with it wherever it is imported and take their
    /// visibility from it. Hoisted to module level by desugaring, which is
    /// where they get their attachment (a named union's body is hoisted the
    /// same way, `TypeDecl::fns` [type-union-body]).
    pub fns: Vec<FnDecl>,
    /// [qual-refn-type] Refinements written in the body: the type's author
    /// stating what its own functions do to a generic claim
    /// (`refn add(list: Mut List<T>, elem: T) => list: +NonEmpty`).
    pub refns: Vec<RefnDecl>,
    /// [linear-group] `linear struct X` — the exactly-once obligation,
    /// declared as a modifier (user decision 2026-09-12; replaces the
    /// `: Linear<self>` group entry). A generic struct with a
    /// `canbe linear` parameter is *conditionally* linear without the
    /// modifier; the modifier is for leaf types and concrete linear
    /// fields.
    pub linear: bool,
    /// [struct-opaque] `opaque struct Map<K, V> { … }`: an ordinary struct in
    /// its declaring module (and that module's test annex); elsewhere the
    /// type is usable but its fields are not.
    pub opaque: bool,
    /// [net-noremote] `noremote struct Canvas { … }`: no wire form, and
    /// transitive — a struct with a `noremote` field is `noremote` whether or
    /// not it says so. The opt-out of serializable-by-default (user decision
    /// 2026-09-26).
    pub noremote: bool,
    /// [comptime-fields] `comptime struct Field { … }`: a type that exists at
    /// compile time only — what a `comptime fn` may know about a type,
    /// declared in `std.core.comptime` so the surface is readable and hoverable.
    /// Never constructed, never a value; the compiler fills its fields.
    pub comptime: bool,
    /// [actor-message] A message arm: the struct the compiler declares for
    /// one `send fn` of the actor effect named here, `Inventory.reserve` for
    /// `Inventory`'s `reserve` — its fields the member's parameters, an arm
    /// of `Message<Inventory>`. Linear exactly when a field is, settled by
    /// moving its linear fields out, as a tuple is [linear-container].
    pub message_arm: Option<Ident>,
    /// [union-struct-arm] A struct-like arm: the struct the compiler declares for the arm
    /// `InvalidValue { pos: Int, message: Str }` of the union named here, `JsonParseError_InvalidValue`.
    /// Its fields are the arm's, its generics the union's, and it carries the union's obligations.
    pub union_arm: Option<Ident>,
    pub span: Span,
}

/// One entry of a type's obligation clause [group-obligation].
#[derive(Clone, Debug, PartialEq)]
pub struct Obligation {
    /// [obligation-by] `: Ordered<self> by auto` — every member of the group
    /// is **stamped** from the named scope's `compfn` of the same name,
    /// instantiated at this type (user decision 2026-09-28, comptime round 1).
    /// The result is an ordinary fn declared on the type [fn-attached].
    ///
    /// Without it the clause is only a *promise*, checked at the declaration
    /// [group-obligation]: what satisfies it may be a stamped fn (`fn cmp(…)
    /// by auto` in the body) or a hand-written one, which is how a type mixes
    /// a structural `cmp` with a hand-written `eq`.
    pub by: Option<ByRef>,
    /// The group and its type arguments, `self` standing for the declaring
    /// type [group-self].
    pub group: TypeRef,
}

/// [obligation-by] [fn-by] What follows `by`: the scope a `compfn` is taken
/// from. A lowercase dotted path — a module (`auto`, `json`; matched against
/// the program's module paths by suffix, so `by auto` reaches `std.core.auto`
/// without an import) or, in the function form, a `compfn` named directly.
#[derive(Clone, Debug, PartialEq)]
pub struct ByRef {
    pub path: Vec<Ident>,
    /// [obligation-by] The `@` selector, when written, settling the two
    /// readings a one-segment path can have: `by @auto` names the **module**
    /// `auto` — a module always stands on the right of an `@`, as in
    /// `size@list` — and `by auto@mymod` the **comptime fn** `auto` declared in
    /// module `mymod`, the call selector [fn-overload-at]. Without one, a name
    /// that is both a module and a comptime fn is refused as ambiguous (user
    /// decisions 2026-09-29).
    pub at: Option<ByAt>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ByAt {
    /// `by @auto`: the path is a module.
    Module(Span),
    /// `by auto@module.path`: the path is a comptime fn declared in that module.
    Fn(Vec<Ident>),
}

impl ByRef {
    pub fn text(&self) -> String {
        self.path
            .iter()
            .map(|p| p.name.as_str())
            .collect::<Vec<_>>()
            .join(".")
    }
}

/// [comptime-bound] The kind a `comptime fn`'s type parameter is bound to:
/// `comptime fn cmp<T is Struct>(a: T, b: T)` is instantiated at struct types
/// only, `<T is Union>` at named union types, `<T is Tuple>` at tuple types
/// [comptime-tuple] — the bound names an arm of `std.core.comptime`'s `Kind`.
/// Which of a module's same-named comptime fns a `by` picks is decided by the
/// target's kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompKind {
    Struct,
    Union,
    Tuple,
}

impl CompKind {
    pub fn word(self) -> &'static str {
        match self {
            CompKind::Struct => crate::known::COMPTIME_STRUCT,
            CompKind::Union => crate::known::COMPTIME_UNION,
            CompKind::Tuple => crate::known::COMPTIME_TUPLE,
        }
    }
}

/// [comptime-bound] What makes a fn a `comptime fn`: the declaration kind, and
/// its one bounded type parameter (`<T is Struct>` / `<T is Union>`) for a
/// **stamped** one — or none, for one **expanded in place** (`comptime fn
/// cmp(a: Reading, b: Reading) -> Int { … }`), which is its own single
/// instantiation, declared where a fn is, and an ordinary callable fn once
/// expanded (comptime round 2; callable by decision 2026-10-20).
#[derive(Clone, Debug, PartialEq)]
pub struct CompFn {
    pub bound: Option<(CompKind, Ident)>,
    pub span: Span,
}

/// [comptime-instantiate] [node-origin] Where a stamped fn came from, for the
/// diagnostics about it: an error inside an unrolled copy names the compfn,
/// the scope it was taken from, and the type it was stamped at, so a failed
/// resolution reads "in `cmp` from `auto` for `Point`: …" at the field it
/// was for.
#[derive(Clone, Debug, PartialEq)]
pub struct Stamp {
    pub compfn: String,
    pub from: String,
    pub at_type: String,
    /// The `by` site: where a diagnostic lands when it is not about one
    /// field or arm in particular.
    pub site: Span,
    /// [node-origin] The expansions the fn's copied nodes carry (`Span::expn`):
    /// the template copied whole, each unrolled copy with the field or arm
    /// it was for, and what the expansion made up. A copied node keeps the
    /// range of the code it was copied from; its expansion says what it is a
    /// copy of, and where a diagnostic about it lands.
    pub expansions: Vec<ExpansionRecord>,
    /// [comptime-root-visible] The type names an **expanded-in-place**
    /// comptime fn's comptime constructs named directly (`Pt` in
    /// `[for field in Pt.fields]`), at their written spans. The expansion
    /// looks these up program-wide, before resolution; the checker then
    /// requires each to be visible where it is written, like any type name,
    /// and records it for go-to-definition. Empty for a stamped fn.
    pub roots: Vec<Ident>,
    /// [comptime-hygiene] The file the template was written in (an index
    /// into the program's files): the names of the template's own text
    /// resolve there, private declarations included. `None` for an
    /// expanded-in-place fn, whose template is its own text.
    pub template_file: Option<usize>,
    /// [comptime-hygiene] The bare names the template writes that its own
    /// file does not see: the stamping site's, which is where they resolve
    /// (user decision 2026-10-30). Every other name the template's own text
    /// writes resolves where the template is written, unless selected
    /// `@[site]`.
    pub site_names: Vec<String>,
    /// [comptime-scope] The scopes the expansion spliced flat: each unrolled
    /// copy and each kept `[if]`/`[when]` body, by its first and last
    /// statement as spliced, outermost first. What one declares is not
    /// visible after its last statement — resolution, the checker and the
    /// IR open a scope at the first and close it after the last, so two
    /// copies' `let c` are two bindings without renaming either.
    pub scopes: Vec<(Span, Span)>,
}

impl Stamp {
    /// [node-origin] The expansion `expn` (an id `Span::expn` carries).
    pub fn expansion(&self, expn: u32) -> Option<&ExpansionRecord> {
        self.expansions
            .binary_search_by_key(&expn, |e| e.id)
            .ok()
            .map(|i| &self.expansions[i])
    }
}

/// [node-origin] One expansion step a stamped fn's nodes came from: the nodes
/// that carry its `id` were copied (or made) by it. Ids are the file's,
/// in the order the expansions were made, and a fn's are ascending.
#[derive(Clone, Debug, PartialEq)]
pub struct ExpansionRecord {
    pub id: u32,
    /// The expansion the copied code was itself in: an unrolled copy's
    /// enclosing copy, or the template's whole copy; 0 for code as written
    /// (an expanded-in-place fn's own text).
    pub parent: u32,
    pub kind: ExpansionKind,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ExpansionKind {
    /// The template's text, copied whole for one stamp: a node of the body
    /// that no unrolled copy holds. Its diagnostics land at the `by` site.
    Template,
    /// Nodes the expansion made rather than copied, at the range of what
    /// they were made from: a clause member's signature [obligation-by],
    /// the `when` an `[when value]` unrolls into and its arms' tests. Their
    /// diagnostics land at the `by` site.
    Made,
    /// [comptime-generic] The name a clause gives a member stamped at a
    /// generic target, so each member's implicits are its own: reported at
    /// the `by` site, for `label`.
    Member { label: String },
    /// [comptime-hygiene] A type the expansion put in place of a splice
    /// (`[field.type]`, a pattern binder, the bound `T`), as written in the
    /// program's file `file`: resolution reads it there. A diagnostic at it
    /// lands where one at its parent would.
    Splice { file: usize },
    /// One unrolled copy, of a `[for]` body or a `[when value]` arm, for one
    /// field or arm.
    Copy {
        /// Where a diagnostic about the copy lands in a stamp: the field or
        /// arm declaration.
        target: Span,
        /// The field or arm, for the message (`Point.y: Double`).
        label: String,
        /// [comptime-inline] For a copy in an **expanded-in-place** fn, whose
        /// template is the author's own text: which copy it is, in the terms
        /// of the code it stands for — "`field` is `groups` (`Map<Str,
        /// ArgGroup>`)" — since a diagnostic lands on that code. `None` in a
        /// stamp, whose template is another declaration.
        written: Option<String>,
    },
}

/// [comptime-fields] A compile-time type expression a comptime construct
/// walks or tests: the bound parameter (`T`), a concrete type name in a
/// expanded-in-place compfn (`Reading`), or a binder's type (`field.type`,
/// `arm.type`).
#[derive(Clone, Debug, PartialEq)]
pub struct CompTy {
    /// `T`, `Reading`, or the binder (`field`) when `via_type`.
    pub root: Ident,
    /// `.type` follows the root: the root is an `inline for`/`inline when`
    /// binder and the type meant is the field's or arm's.
    pub via_type: bool,
    /// [comptime-generic-fn] The type arguments of an instantiated root
    /// (`Arg<T>` in `Arg<T>.fields`): a generic struct is walked at an
    /// instance, so its field types come out with the arguments substituted.
    /// Empty for a non-generic root, the bound parameter and a binder.
    pub args: Vec<Type>,
    pub span: Span,
}

/// [comptime-fields] The kinds of a compile-time type — the arms of
/// `std.core.comptime`'s `Kind` union (`Struct | Union | Tuple | FnType | Opaque`,
/// with `Opaque = Basic | Generic`), so a `[when field.type.kind]` is an ordinary
/// exhaustive `when` over a union and `is Opaque` matches either of its two
/// arms (comptime rounds 5 and 8; `Kind` split from `Type` 2026-10-20).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypeKindWord {
    Struct,
    Union,
    Tuple,
    FnType,
    Opaque,
    Basic,
    Generic,
}

impl TypeKindWord {
    pub fn parse(word: &str) -> Option<Self> {
        Some(match word {
            crate::known::COMPTIME_STRUCT => TypeKindWord::Struct,
            crate::known::COMPTIME_UNION => TypeKindWord::Union,
            crate::known::COMPTIME_TUPLE => TypeKindWord::Tuple,
            crate::known::COMPTIME_FN_TYPE => TypeKindWord::FnType,
            crate::known::COMPTIME_OPAQUE => TypeKindWord::Opaque,
            crate::known::COMPTIME_BASIC => TypeKindWord::Basic,
            crate::known::COMPTIME_GENERIC => TypeKindWord::Generic,
            _ => return None,
        })
    }

    pub fn word(self) -> &'static str {
        match self {
            TypeKindWord::Struct => crate::known::COMPTIME_STRUCT,
            TypeKindWord::Union => crate::known::COMPTIME_UNION,
            TypeKindWord::Tuple => crate::known::COMPTIME_TUPLE,
            TypeKindWord::FnType => crate::known::COMPTIME_FN_TYPE,
            TypeKindWord::Opaque => crate::known::COMPTIME_OPAQUE,
            TypeKindWord::Basic => crate::known::COMPTIME_BASIC,
            TypeKindWord::Generic => crate::known::COMPTIME_GENERIC,
        }
    }
}

/// [comptime-eval] A compile-time expression: the head of a `[if …]`, the
/// sequence of a `[for … in …]`, the value of a `[let … = …]` (user decision
/// 2026-11-05, the routes record §11: heads are expressions, evaluated over
/// `std.core.comptime`'s model; the twelve hand-parsed condition shapes they
/// replace are each one of these forms). Gone before resolution: the
/// expansion evaluates every one.
#[derive(Clone, Debug, PartialEq)]
pub enum CompExpr {
    Bool(bool, Span),
    Int { value: i64, long: bool, span: Span },
    Char(char, Span),
    /// A plain string literal (no interpolation).
    Str(String, Span),
    /// `None`.
    None(Span),
    /// A name: a walk's binder, a `[let]`, a lambda parameter, the bound
    /// parameter, a pattern binder, or a declared type (`Reading`,
    /// `Arg<T>`, with its type arguments).
    Name { id: Ident, args: Vec<Type>, span: Span },
    /// `x.p`: a projection of the model (`field.name`, `field.type`,
    /// `T.fields`, `arm.type.literals`).
    Proj { base: Box<CompExpr>, field: Ident, span: Span },
    /// `f(a, b)`: a compile-time function [comptime-eval-fns].
    Call { callee: Ident, args: Vec<CompExpr>, span: Span },
    /// `(f) -> f is ShardKey`: a lambda, evaluated where it is called.
    Lambda { params: Vec<Ident>, body: Box<CompExpr>, span: Span },
    /// `!e`.
    Not(Box<CompExpr>, Span),
    /// `-e`.
    Neg(Box<CompExpr>, Span),
    /// `a op b`: `&&`, `||`, comparisons, arithmetic.
    Binary { op: BinaryOp, lhs: Box<CompExpr>, rhs: Box<CompExpr>, span: Span },
    /// `e is <B> pattern`, `e is "a" | "b"` — what the test means depends on
    /// what `e` is: a kind test on a `Kind`, a type test (a pattern
    /// [comptime-pattern]) on a `Type`, a comptime-qualifier test on a field
    /// or a struct [comptime-qualifier], a literal test on a name or a
    /// string. `!is` is `Not` of it.
    Is { subject: Box<CompExpr>, binders: Vec<Ident>, pattern: CompPattern, span: Span },
}

/// [comptime-eval] What follows `is` in a compile-time expression.
#[derive(Clone, Debug, PartialEq)]
pub enum CompPattern {
    /// A type pattern, a kind word, a comptime qualifier, or `None`.
    Type(Type),
    /// `"a" | "b"`: string literals, each with its span.
    Strs(Vec<(String, Span)>),
}

impl CompExpr {
    pub fn span(&self) -> Span {
        match self {
            CompExpr::Bool(_, span)
            | CompExpr::Char(_, span)
            | CompExpr::Str(_, span)
            | CompExpr::None(span)
            | CompExpr::Not(_, span)
            | CompExpr::Neg(_, span)
            | CompExpr::Int { span, .. }
            | CompExpr::Name { span, .. }
            | CompExpr::Proj { span, .. }
            | CompExpr::Call { span, .. }
            | CompExpr::Lambda { span, .. }
            | CompExpr::Binary { span, .. }
            | CompExpr::Is { span, .. } => *span,
        }
    }

    /// [expr-group] The expression inside one more pair of parentheses.
    pub fn group(&mut self) {
        let span = match self {
            CompExpr::Bool(_, span)
            | CompExpr::Char(_, span)
            | CompExpr::Str(_, span)
            | CompExpr::None(span)
            | CompExpr::Not(_, span)
            | CompExpr::Neg(_, span)
            | CompExpr::Int { span, .. }
            | CompExpr::Name { span, .. }
            | CompExpr::Proj { span, .. }
            | CompExpr::Call { span, .. }
            | CompExpr::Lambda { span, .. }
            | CompExpr::Binary { span, .. }
            | CompExpr::Is { span, .. } => span,
        };
        *span = span.grouped();
    }
}

/// [comptime-inline] One arm of a `[when X.kind]`.
#[derive(Clone, Debug, PartialEq)]
pub struct KindArm {
    pub kind: TypeKindWord,
    pub body: Block,
    pub span: Span,
}

/// [comptime-pattern] One arm of a `[when field.type]`: `is <E> List<E> { … }`.
#[derive(Clone, Debug, PartialEq)]
pub struct TypeArm {
    pub binders: Vec<Ident>,
    pub pattern: Type,
    pub body: Block,
    pub span: Span,
}

/// [comptime-name] One arm of a `[when field.name]`: `is "a" | "b" { … }`.
#[derive(Clone, Debug, PartialEq)]
pub struct NameArm {
    /// The literals the arm covers, each with its written span.
    pub lits: Vec<(String, Span)>,
    pub body: Block,
    pub span: Span,
}

/// [comptime-inline] The comptime statements, legal only inside a `compfn`
/// and gone before resolution: the expansion unrolls, selects and refuses,
/// leaving ordinary Salvo.
#[derive(Clone, Debug, PartialEq)]
pub enum CompStmt {
    /// `[for field in T.fields] { … }` — one copy of the body per field (or
    /// arm), each checked with the binder's type concrete.
    For {
        binder: Ident,
        /// [comptime-eval] A list of fields, arms or literals: `T.fields`, or
        /// any expression answering one (`filter(T.fields, …)`).
        seq: CompExpr,
        body: Block,
        span: Span,
    },
    /// `[if <cond>] { … } else { … }` — kept or dropped per instantiation;
    /// the dropped branch is never checked.
    If {
        cond: CompExpr,
        then: Block,
        else_: Option<Block>,
        span: Span,
    },
    /// `[when field.type.kind] { is Struct { … } is Union { … } … }` — a `when`
    /// over `std.core.comptime`'s `Kind` union, of the kind of the type `ty`
    /// denotes. Exhaustive over its arms, and like every `when` with a
    /// subject it takes no `else` [when-exhaustive], so that a kind added to
    /// the language is an error in every comptime fn that did not consider it
    /// (round 3). Spelled `[when field.type]` until 2026-10-20 [comptime-kind].
    WhenKind {
        ty: CompTy,
        arms: Vec<KindArm>,
        span: Span,
    },
    /// `[when value] { [arm] { … } }` — a dispatch over a **union value**:
    /// the one written arm is stamped once per declared arm, with the value
    /// narrowed to `arm.type` inside, so the result is an ordinary exhaustive
    /// `when` (comptime round 2, R-4).
    WhenArms {
        value: Expr,
        binder: Ident,
        body: Block,
        span: Span,
    },
    /// `[when field.name] { is "a" | "b" { … } is "c" { … } }` — a dispatch
    /// over the binder's name, the literal union of its struct's field names
    /// (or its union's arm names). **Exhaustive** over those names, with no
    /// `else` [when-exhaustive], so a field added later is an error in every
    /// `[when field.name]` that did not consider it [comptime-name].
    WhenName {
        binder: Ident,
        arms: Vec<NameArm>,
        span: Span,
    },
    /// `[when field.type] { is <E> List<E> { … } is Str { … } is * { … } }`
    /// — a dispatch over a type by **pattern** [comptime-pattern], the
    /// first matching arm taken. Exhaustive over the subject's range like
    /// any `when` with a subject, and so with no `else` [when-exhaustive]
    /// (`is *` is the catch-all arm): the walk's fields or arms, checked
    /// where the fn is declared — so refused in a stamped fn over the bound
    /// parameter's fields, which only a stamp knows.
    WhenType {
        ty: CompTy,
        arms: Vec<TypeArm>,
        span: Span,
    },
    /// `refuse!("…")` — an error at the instantiation site, in the caller's
    /// terms, with `${T.name}`-style interpolations substituted. Spelled with
    /// the bang and parens of `assert!`/`unreachable!` [assert-fn]: a place
    /// that fails.
    Refuse { message: Expr, span: Span },
    /// [comptime-eval] `[let keys = filter(T.fields, (f) -> f is Key)]` — a
    /// compile-time value for the rest of the block: heads read it, and the
    /// body reads a scalar one as its literal and a field or arm one as a
    /// binder.
    Let { name: Ident, value: CompExpr, span: Span },
}

impl CompStmt {
    pub fn span(&self) -> Span {
        match self {
            CompStmt::For { span, .. }
            | CompStmt::If { span, .. }
            | CompStmt::WhenKind { span, .. }
            | CompStmt::WhenArms { span, .. }
            | CompStmt::WhenName { span, .. }
            | CompStmt::WhenType { span, .. }
            | CompStmt::Refuse { span, .. }
            | CompStmt::Let { span, .. } => *span,
        }
    }
}

/// A struct field, optionally with a default value.
#[derive(Clone, Debug, PartialEq)]
pub struct FieldDecl {
    /// The `//` comment block directly above the declaration, one entry
    /// per line, `//` and one leading space stripped [doc-comment].
    pub docs: Vec<String>,
    /// [comptime-qualifier] The comptime qualifiers `for Field` written
    /// before the field's name (`Short('p') port: Int`): read by comptime
    /// code, erased everywhere else.
    pub annotations: Vec<TypeRef>,
    pub name: Ident,
    /// The written type. `None` only for an **inferred state field**
    /// (`name = value` in a handler's or `iter fn`'s `state { … }` block
    /// [handler-state-infer]): the field's type is the initializer's, filled in by
    /// the checker and read back by the IR via the field-name span. A struct
    /// field, a qualifier override, and an *annotated* state field all carry
    /// `Some`.
    pub ty: Option<Type>,
    /// `name: T canbe Mut` [struct-field-canbe-mut]: the field is `Mut T` exactly
    /// when the struct value is `Mut`, and `T` otherwise. `ty` is the plain
    /// `T`.
    pub canbe_mut: bool,
    pub default: Option<Expr>,
    pub span: Span,
}

impl FieldDecl {
    /// The written type, for a context where one is always present (a struct
    /// field, a qualifier override, an annotated or already-lowered state
    /// field). Panics only on a bare inferred state field, which these
    /// contexts never hold.
    pub fn written_ty(&self) -> &Type {
        self.ty
            .as_ref()
            .expect("field type is written in this context")
    }
}

/// What a qualifier's claim is *about* [qual-subject]: the value's
/// contents, or where the handle came from. The subject decides whether a
/// mutating call may strip it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum QualSubject {
    /// A claim about the contents (`NonEmpty`, `Sorted`): a call that
    /// mutates the value may invalidate it, so it is stripped unless the
    /// callee's deduction list keeps it [deduce-syntax].
    #[default]
    State,
    /// A claim about the handle's origin (`Authenticated`,
    /// `Environment.Id`): content-independent, so mutation cannot
    /// invalidate it and it survives stripping. Mint-only — a provenance
    /// qualifier has no body, since no inspection of the bits can
    /// establish it.
    Provenance,
}

/// `qualifier Name<G> for Type with Other { field-overrides fns }`
#[derive(Clone, Debug, PartialEq)]
pub struct QualifierDecl {
    /// The `//` comment block directly above the declaration, one entry
    /// per line, `//` and one leading space stripped [doc-comment].
    pub docs: Vec<String>,
    /// [mod-export] `export`: visible to other modules. Declarations are
    /// module-private by default (user decision 2026-09-18), so this is the
    /// whole of a module's public surface — a name without it can be used
    /// only inside the file that declares it [mod-file].
    pub exported: bool,
    /// `intrinsic`: declared by the standard library and implemented inside
    /// the compiler — every backend must lower every one of them
    /// [backend-intrinsic] [platform-intrinsic-fn] [platform-intrinsic-std-only]. A flag
    /// rather than an enum: it is the only backing modifier there is, now
    /// that `external`/`define` are gone (user decision 2026-09-05).
    pub intrinsic: bool,
    /// State (default) or provenance [qual-subject].
    pub subject: QualSubject,
    pub name: Ident,
    pub generics: Vec<Ident>,
    /// [linear-container] `qualifier Idx<T canbe linear>(list: List<T>) for
    /// Int`: the type parameters the claim admits a linear instantiation of
    /// (2026-10-05, ROADMAP §0j step 6d), as on a fn or struct.
    pub generic_canbe: Vec<(Ident, TypeRef)>,
    /// [generic-canbe-mut] `<T !canbe Mut>`: the type parameters that never
    /// bind a type carrying `Mut` (a writable owned value or a writable
    /// place). Only `Mut` may follow `!canbe`.
    pub generic_not_canbe: Vec<(Ident, TypeRef)>,
    /// [cmp-carry] The **slot list** in the generics, after the type parameters:
    /// `qualifier Heap<T>(?cmp: (T, T) -> Int) for List<T>`, or a group spread
    /// (`?Ordered<T>`). The identity a use site writes (`Heap<Person>(cmp@Person)`)
    /// fills one.
    pub fn_slots: Vec<SlotDecl>,
    /// [qual-depend] The **value slots** in the block — unprefixed entries
    /// naming the values the claim depends on:
    /// `qualifier KeyOf<K, V>(map: Map<K, V>) for K`. A use site fills one
    /// with a **place** (`KeyOf(m)`), and the claim is bound to that
    /// place's fate roots.
    pub value_slots: Vec<ValueSlot>,
    pub of: Type,
    /// Field type overrides for predicate qualifiers on structs.
    pub field_overrides: Vec<FieldDecl>,
    /// Functions defined in the qualifier body (e.g. `qualifies`).
    pub fns: Vec<FnDecl>,
    /// Refinements of *other* functions [qual-refn]: extra deductions this
    /// qualifier claims for functions it does not own, in scope wherever
    /// the qualifier is.
    pub refns: Vec<RefnDecl>,
    /// True when the declaration had a `{ ... }` body (predicate qualifier).
    pub has_body: bool,
    /// [comptime-qualifier] `comptime qualifier Short(c: Char) for Field`: a
    /// qualifier on a `std.core.comptime` description, written on a declaration
    /// and read by comptime code; it has no body and claims nothing about a
    /// value.
    pub comptime: bool,
    pub span: Span,
}

/// `effect Console { fn println(...) }`.
#[derive(Clone, Debug, PartialEq)]
pub struct EffectDecl {
    /// The `//` comment block directly above the declaration, one entry
    /// per line, `//` and one leading space stripped [doc-comment].
    pub docs: Vec<String>,
    /// [mod-export] `export`: visible to other modules. Declarations are
    /// module-private by default (user decision 2026-09-18), so this is the
    /// whole of a module's public surface — a name without it can be used
    /// only inside the file that declares it [mod-file].
    pub exported: bool,
    /// [actor-effect-kind] True for `actor effect` — a **actor protocol**
    /// (user decision 2026-09-15, EU-5). The kind is declared on the effect
    /// rather than diagnosed at a binding, because it is a design-time choice:
    /// an actor effect's members give up what cannot cross a seam (kept
    /// parameters, `Mut` parameters, `proj` returns, non-sendable payloads),
    /// and only an actor effect may be bound with `spawn` or `use addr`. A
    /// plain effect is never actor-backed.
    pub is_actor: bool,
    pub name: Ident,
    pub generics: Vec<Ident>,
    /// [union-row] The row parameter, `effect Throw<...M>`; in `generics` too,
    /// as a type's is.
    pub row: Option<Ident>,
    /// [generic-canbe-mut] The type parameters written `T !canbe Mut`
    /// (`effect Registry<T !canbe Mut>`): they never bind a type carrying
    /// `Mut`, so the members may key a container by them.
    pub generic_not_canbe: Vec<(Ident, TypeRef)>,
    /// [effect-prereq] `effect Fs [Streams] { … }`: the effects that must be
    /// in scope wherever this one is. Not inheritance — a handler of `Fs`
    /// does not implement `Streams`; it *reaches* the `Streams` bound around
    /// it, as a handler dependency does, and an effect list naming `Fs`
    /// implies `Streams` (user decision 2026-09-29, R2). Parsed as an effect
    /// list so its spelling is a handler's dependency list; only plain named
    /// entries are legal, which the checker's `check_effect_prereqs` checks.
    pub prereqs: Vec<EffectRef>,
    pub fns: Vec<FnDecl>,
    pub span: Span,
}

/// `handler CyclicRandom<T>(values: Array<T>) for Random<T> { state fns }`,
/// `threadsafe platform handler StdConsole() for Console`, or `platform
/// handler HostRawFs for RawFs` [platform-handler].
#[derive(Clone, Debug, PartialEq)]
pub struct HandlerDecl {
    /// The `//` comment block directly above the declaration, one entry
    /// per line, `//` and one leading space stripped [doc-comment].
    pub docs: Vec<String>,
    /// [mod-export] `export`: visible to other modules. Declarations are
    /// module-private by default (user decision 2026-09-18), so this is the
    /// whole of a module's public surface — a name without it can be used
    /// only inside the file that declares it [mod-file].
    pub exported: bool,
    /// `intrinsic`: declared by the standard library and implemented inside
    /// the compiler — every backend must lower every one of them
    /// [backend-intrinsic] [platform-intrinsic-fn] [platform-intrinsic-std-only]. A flag
    /// rather than an enum: it is the only backing modifier there is, now
    /// that `external`/`define` are gone (user decision 2026-09-05).
    pub intrinsic: bool,
    /// [platform-handler] `platform handler HostRawFs for RawFs`: a handler
    /// of an *ordinary* Salvo effect whose implementation is a class the
    /// host supplies — a companion in the `platform/` tree of the module
    /// that declares it [platform-tree]. Bodyless in Salvo, and registered
    /// with `use` like any handler: the generated code constructs the host
    /// class.
    ///
    /// A flag beside `intrinsic` rather than a shared enum: the two never
    /// combine — `intrinsic` means
    /// *the compiler* implements the members, `platform` means the *build*
    /// does — and the grammar admits only one of them.
    pub platform: bool,
    /// [platform-threadsafe] `threadsafe platform handler H for E` (user
    /// decision 2026-09-26): the host class may be entered concurrently from
    /// any thread — it synchronizes internally, or holds nothing that needs
    /// it. A shareable `use` of it then binds **bare** on both backends (Rust
    /// shares an `Arc<H>` through `&self` members, Kotlin the raw instance).
    /// Without the word a platform handler binds as a **monitor** on both
    /// backends — serialized behind a lock — so a host that did not claim
    /// safety works identically everywhere, at the cost of the lock. Only
    /// meaningful with `platform`; the parser refuses it elsewhere.
    pub threadsafe: bool,
    pub name: Ident,
    pub generics: Vec<Ident>,
    /// [generic-canbe-mut] The type parameters written `T !canbe Mut`, as on
    /// an effect: never bound to a type carrying `Mut`.
    pub generic_not_canbe: Vec<(Ident, TypeRef)>,
    /// Constructor parameters, e.g. `(values: Array<T>)`.
    pub params: Vec<Param>,
    /// The effects this handler *depends on*, written like a fn's
    /// ([effect-handler-deps]): `handler Stamped [Logger, Clock] for Logger`.
    /// They are supplied by the compiler at the `use` site, so they are
    /// unnamed — the members reach them by calling their members, exactly as
    /// any other code does. `None` when the list is absent, as on a fn.
    pub effects: Option<Vec<EffectRef>>,
    /// [effect-handler-multi] The effects this handler *implements*, in
    /// declaration order: `handler ManualTime() for Timer, TimerCtl`. Always at
    /// least one, and one is the common case — several is how a handler wears
    /// more than one face over the same state (T-4(a), user decision
    /// 2026-09-17), which a `spawn` answers one addr per and a `use` binds all
    /// of.
    pub of: Vec<Type>,
    /// [effect-claim] Parallel to `of`: the claims written before each face
    /// (`for Ordered Counter`), which a `use` of the handler binds and a
    /// `spawn` of it answers on its handle (`eff[Ordered Counter]`). The
    /// parser moves them off the face's type, so `of` holds the bare
    /// effects.
    pub of_claims: Vec<Vec<TypeRef>>,
    /// [handler-init] `init { … }` — the body that runs **once, first**: as a
    /// spawned handler's first activation (before any message anyone sends
    /// it), or inline right after a `use` constructs the instance (user
    /// decision 2026-09-27). Held as a `send fn` named `init` with no
    /// parameters — a private member [actor-private-send] the runtime sends
    /// once — so the checker and emitters treat it as one; it is not in
    /// `fns`, so no `init@self(…)` can reach it.
    pub init: Option<FnDecl>,
    /// [actor-mailbox] `mailbox { capacity: 16 }` — the **actor settings slot**
    /// (user decision 2026-09-16). A handler of an `actor effect` states its
    /// mailbox here rather than at every spawn: the author who knows the
    /// protocol's traffic is the one writing the handler, and the bound is then
    /// written once instead of at each binding site.
    ///
    /// Held as the **struct literal it is**: `mailbox` names a compiler-known
    /// slot whose type is std's `Mailbox`, and the braces are that struct's
    /// literal with the type elided, so field names, types, defaults and
    /// diagnostics are the ordinary ones. Its field expressions may read
    /// **constructor parameters only** — the value is needed before the actor
    /// exists, ahead of any state initialiser.
    pub mailbox: Option<Expr>,
    /// State fields with initializers, e.g. `i: Int = 0`.
    pub state: Vec<FieldDecl>,
    /// [handler-state-name] `state Tally { … }`: the state struct's name when written.
    /// Unwritten, the state is named by the handler; it must be written when
    /// the handler shares its name with a type.
    pub state_name: Option<Ident>,
    pub fns: Vec<FnDecl>,
    pub span: Span,
}

/// A function declaration or signature.
///
/// `fn name<G>(params) [effects] -> [deductions] return_type (as Qualifier)? { body }`
#[derive(Clone, Debug, PartialEq)]
pub struct FnDecl {
    /// The `//` comment block directly above the declaration, one entry
    /// per line, `//` and one leading space stripped [doc-comment].
    pub docs: Vec<String>,
    /// [mod-export] `export`: visible to other modules. Declarations are
    /// module-private by default (user decision 2026-09-18), so this is the
    /// whole of a module's public surface — a name without it can be used
    /// only inside the file that declares it [mod-file].
    pub exported: bool,
    /// `intrinsic`: declared by the standard library and implemented inside
    /// the compiler — every backend must lower every one of them
    /// [backend-intrinsic] [platform-intrinsic-fn] [platform-intrinsic-std-only]. A flag
    /// rather than an enum: it is the only backing modifier there is, now
    /// that `external`/`define` are gone (user decision 2026-09-05).
    pub intrinsic: bool,
    /// [platform-fn] `platform fn name(…) -> T`: a top-level fn the **host**
    /// implements in the target language (user decision 2026-10-01, the ABI decisions
    /// D1). Always bodiless; a bodiless top-level fn without it is an error,
    /// so every interop point is one searchable word.
    pub platform: bool,
    /// [iter-fn] `iter fn range(start: Int, end: Int) -> T`:
    /// a hand-written `next` whose **iterator struct is generated**. The
    /// declaration is the *minter* — its own name and parameters — the
    /// struct's own fields are declared in the `state { … }` block below and
    /// initialized once per iterator, and the body is the step. Desugared away
    /// before the checker ever sees it (`desugar::expand_iter_fns`), into a
    /// hidden struct, the minter, and this body as an ordinary `next` — so
    /// nothing downstream knows the form exists.
    pub is_iter: bool,
    /// [iter-fn] The `state { … }` block's fields, in declaration order. Each
    /// carries an annotation and an initializer, exactly like a handler's state
    /// [effect-handler]; the initializer may read the parameters and runs when
    /// the iterator is minted.
    pub iter_state: Vec<FieldDecl>,
    /// [iter-fn] The state struct's name, `state Range { … }`: on the `iter
    /// fn` as written, and kept on the minter and the `next` the desugaring
    /// writes, which is how a reader (the language server) tells them from
    /// hand-written fns. `None` on every other fn.
    pub iter_state_name: Option<Ident>,
    /// [actor-send-fn] `send fn bump(n: Int)`: an **asynchronous** member —
    /// a message, not a call. Sending one enqueues an invocation on the
    /// target actor and returns immediately, so the member answers
    /// nothing: a reply travels as a `Reply<T>` parameter the sender mints
    /// with `replyto`. In the first pass every member of an actor protocol
    /// is one, and the unmarked `fn` spelling stays reserved for the later
    /// call-member sugar (a `-> T` member desugars *to* a `send fn` with a
    /// trailing token). Contextual, like `iter fn`: `send` is not a
    /// reserved word.
    pub is_send: bool,
    /// [ctor-fn] `constructor fn List.Mut.new<T>(…)`: a function the type-call
    /// sugar `Mut List(…)` reaches through the namespace its head names. The
    /// head is a dotted head (`T.Q1.….Qn.name`); the checker holds a
    /// constructor to the rules of `[ctor-fn]`.
    pub is_constructor: bool,
    /// [fn-dotted-head] The `namespace` block the declaration was written in,
    /// as a dotted path (`Shapes`, `A.B`), empty at the top of a module: set
    /// when the blocks are flattened. A dotted head is read relative to it
    /// (`Pool.new` in `namespace Shapes` has the block `Shapes` and the written
    /// head `Pool.new`), so its first segment is resolved from the block
    /// outward.
    pub block: String,
    pub name: Ident,
    /// [fn-type-named] When this fn is **named after a type**
    /// (`fn Mut List<T>(...)`, `fn Ok<T>(...)`), the type as written. `name`
    /// then holds the canonical key derived from it (qualifiers sorted, then
    /// the base, generics dropped — `Mut List<T>` → `"Mut List"`), and
    /// `generics` holds the type's own type parameters. `None` for an
    /// ordinary lowercase-named fn. A type-named fn constructs values of the
    /// named type and is not callable with dot-notation [fn-type-named].
    pub type_name: Option<Type>,
    /// [fn-attached] The type this fn is **declared on**, set when a fn written
    /// *inside* a struct body — or a named union's [type-union-body] — was
    /// hoisted to module level (user decision
    /// 2026-09-26). An ordinary top-level overload with two extra properties —
    /// it *travels with the type* (importing `Person` imports it, so it is in
    /// scope wherever the type is usable) and it is the **default selection**
    /// for an implicit parameter of the same name and shape
    /// [implicit-resolve]. Its visibility is the struct's.
    ///
    /// The *other* attachment route — being the file's fulfilment of one of the
    /// struct's obligations — leaves nothing on the AST: it is a fact about the
    /// pair, worked out in resolution (`Resolution::attached`), since the
    /// obligation's group has to be resolved first. Read the two together
    /// through the checker's `attached_to`.
    pub scoped_to: Option<Ident>,
    /// [comptime-bound] `comptime fn`: a compile-time function, the scope in which
    /// the comptime syntax (`inline for`, `v.[field]`, `T.fields`, `refuse`) is
    /// legal. **Not callable**: a generic one exists only to be instantiated
    /// by `by` [obligation-by] [fn-by], and the expansion removes it before
    /// resolution; a concrete one (no bound) is its own instantiation and
    /// stays as an ordinary fn (user decisions 2026-09-28, comptime rounds
    /// 1–2).
    pub compfn: Option<CompFn>,
    /// [fn-by] `fn cmp(a: Person, b: Person) -> Int by auto` — a bodiless
    /// declaration whose body is stamped from the named scope's `compfn`
    /// at the parameter's type. The full signature stays written
    /// [decl-explicit] and is checked against the instantiation.
    pub by: Option<ByRef>,
    /// [comptime-instantiate] Set on the fn a stamping produced; `None` on
    /// everything written by hand.
    pub stamped: Option<Stamp>,
    pub generics: Vec<Ident>,
    /// [union-row] The row parameter written last in the generics, `fn
    /// f<T, ...E>`; in `generics` too, as a type's is.
    pub row: Option<Ident>,
    /// Per-type-parameter opt-ins: `<T canbe linear>` [linear-generics].
    pub generic_canbe: Vec<(Ident, TypeRef)>,
    /// [generic-canbe-mut] `<T !canbe Mut>`: the type parameters that never
    /// bind a type carrying `Mut` (a writable owned value or a writable
    /// place). Only `Mut` may follow `!canbe`.
    pub generic_not_canbe: Vec<(Ident, TypeRef)>,
    /// [effect-var] The generics written `[E]`: each ranges over a *set* of
    /// effects, not a type. They are in `generics` too, in their written
    /// position, so type arguments stay positional; this says which ones
    /// are effect variables.
    pub effect_generics: Vec<Ident>,
    /// `-> T in param`: the returned value is derived from
    /// (borrows) the named kept parameter [proj-readonly-return].
    pub derived_return: Option<Ident>,
    pub params: Vec<Param>,
    /// `?Field<T>` spreads [implicit-group]: a *declaration-side* shorthand
    /// for one implicit parameter per member of a `fns` group. There is
    /// no binder — the members become ordinary implicit parameters, so
    /// resolution, forwarding and call-site override all key on a member's
    /// own name and type. The checker publishes the expansion (written
    /// implicits first, then each group's members in declaration order) as
    /// the one ordered list both emitters render.
    pub implicit_groups: Vec<TypeRef>,
    /// `None` means unspecified (pure); `Some(vec![])` means explicit `[]`.
    pub effects: Option<Vec<EffectRef>>,
    /// `None` means unspecified (inferred); `Some(vec![])` means explicit `[]`.
    pub deductions: Option<Vec<Deduction>>,
    /// `None` means the function returns `None` (the unit type).
    pub return_type: Option<Type>,
    /// [deduce-conditional] A **qualifier-conditional response**: `fn
    /// non_empty<T>(list: List<T>) -> list is NonEmpty => list` returns `Bool`
    /// (so `return_type` is set to `Bool`), and the clause states what a
    /// `true` result proves about a kept parameter. `subject !is Q` is the
    /// negation. Chainable with `&&`, so several entries share the clause.
    /// Proof-only and erased [qual-erasure]; checker-only metadata.
    pub response: Option<Vec<ConditionalResponse>>,
    /// `-> T as Qualifier` marks a constructive-qualifier constructor: the
    /// body returns plain `T` values which gain the qualifier by
    /// construction; callers see `Qualifier T`.
    pub constructs: Option<TypeRef>,
    /// `None` for signatures (`intrinsic fn`, effect members).
    pub body: Option<Block>,
    pub span: Span,
}

/// [deduce-conditional] One entry of a qualifier-conditional response:
/// `list is NonEmpty` or `list !is NonEmpty`. A `true` result proves the
/// (non-)qualifier about `subject` on the branch that took it.
#[derive(Clone, Debug, PartialEq)]
pub struct ConditionalResponse {
    pub subject: Ident,
    /// `!is`: the `true` result proves the qualifier is *absent*.
    pub negated: bool,
    pub qual: TypeRef,
    pub span: Span,
}


#[derive(Clone, Debug, PartialEq)]
pub struct Param {
    /// [comptime-qualifier] The comptime qualifiers `for Field` written
    /// before a parameter's name (`ShardKey sku: Str`): legal on a `send
    /// fn`'s parameter, where they carry to the field of its message arm
    /// [actor-message]; read by comptime code, erased everywhere else.
    pub annotations: Vec<TypeRef>,
    pub name: Ident,
    pub ty: Type,
    /// True for `...args: Array<T>`.
    pub variadic: bool,
    /// True for `?cmp: (T, T) -> Int` [implicit-param]: the caller need not
    /// pass it. A call site fills it by resolving the parameter's *name* at
    /// the parameter's *type* — an ordinary overload query, only against a
    /// type instead of an argument list — or by forwarding an implicit of
    /// the same name and type from the enclosing fn [implicit-forward].
    pub implicit: bool,
    /// `name: T = expr` [fn-param-default]: the default value a caller may
    /// omit. Checked once at the declaration — against `ty`, with only the
    /// *earlier* parameters in scope and no effects — and substituted fresh
    /// at each call site that leaves the argument out. Mutually exclusive
    /// with `variadic` and `implicit`.
    pub default: Option<Expr>,
    pub span: Span,
}

/// An entry in a function's effect list: `[Random<Int>, Console, use]`.
#[derive(Clone, Debug, PartialEq)]
pub enum EffectRef {
    /// The special `use` effect, allowing handler registration.
    Use(Span),
    /// [actor-spawn-effect] The special `spawn` effect, allowing actor
    /// creation. Lowercase and compiler-owned like `use`: it names a
    /// capability rather than a declared effect, so there is no handler to
    /// resolve and nothing to thread — `fn main() [use, spawn]` is the
    /// typical entry point.
    Spawn(Span),
    /// A named effect, possibly generic: `Random<Int>`. [effect-handle]
    /// Every binding of it is a handle (user decision 2026-09-28; the
    /// `local E` form that disclaimed seam rights was removed with it).
    Effect(TypeRef),
    /// [effect-claim] `Ordered Counter` — a named effect with **claims**:
    /// provenance qualifiers declared `for Effect`, written before the
    /// effect's name (user decisions 2026-11-05, the routes record A2). In a fn's
    /// list it is the requirement that the binding make those claims; a
    /// bare `[E]` assumes nothing about order or instances. `claims` is
    /// never empty: a bare entry is `Effect`.
    Claimed { claims: Vec<TypeRef>, effect: TypeRef },
}

/// An entry in a function's deduction clause [deduce-syntax], written after
/// the return type behind `=>`:
/// `=> person` (bare — every qualifier the argument has survives),
/// `=> list: Mut` (*exhaustive* — afterwards only `Mut` applies),
/// `=> list: None` (exhaustive and empty — every qualifier stripped),
/// `=> list: -NonEmpty` (*delta* — drop `NonEmpty`, keep the rest),
/// `=> !list` (moved; `list: Never` says the same),
/// `=> .items: in list` (the result's field projects `list`),
/// `=> v.items: in other` (a parameter's field is re-pointed), and
/// the **opaque** entry (`DeductionTarget::Opaque`) synthesized by the
/// parser from the roots written on the return type's nested positions
/// (`-> Mut List<T in c>`) — the result holds a borrow of `c` inside
/// [proj-infer]. A parameter the clause does not mention is *inferred*
/// from the body; a bodiless declaration must mention every parameter
/// except Copy scalars.
#[derive(Clone, Debug, PartialEq)]
pub struct Deduction {
    pub target: DeductionTarget,
    pub kind: DeductionKind,
    pub span: Span,
}

impl Deduction {
    /// The parameter a *plain* entry is about — `elem`, `!elem`,
    /// `elem: Qual` — an entry that decides a parameter's keptness and
    /// afterwards-qualifiers. `None` for a projection entry, a result path,
    /// or a parameter *field* path.
    pub fn param_name(&self) -> Option<&Ident> {
        match (&self.target, &self.kind) {
            (DeductionTarget::Param { name, path }, kind)
                if path.is_empty() && !matches!(kind, DeductionKind::Proj(_)) =>
            {
                Some(name)
            }
            _ => None,
        }
    }

    /// The sources of a projection entry, if it is one.
    pub fn proj_sources(&self) -> Option<&[Ident]> {
        match &self.kind {
            DeductionKind::Proj(sources) => Some(sources),
            _ => None,
        }
    }
}

/// The subject of a deduction entry [deduce-syntax].
#[derive(Clone, Debug, PartialEq)]
pub enum DeductionTarget {
    /// A parameter (`elem`), or a field path under one (`v.items`).
    Param { name: Ident, path: Vec<Ident> },
    /// A field path of the result (`.items`).
    Result { path: Vec<Ident> },
    /// The result as a whole, opaquely: the result *holds* a borrow of the
    /// sources somewhere inside [proj-infer]. Never written as a clause
    /// entry — the parser synthesizes it from the roots on the return
    /// type's nested positions (`-> Mut List<T in c>`, on fn declarations
    /// and fn types alike).
    Opaque,
}

/// The polarity of one deduction entry [deduce-syntax]. A written entry is
/// either exhaustive (plain qualifier names) or a delta (`-`-prefixed
/// names); mixing them in one entry is an error.
#[derive(Clone, Debug, PartialEq)]
pub enum DeductionKind {
    /// Bare `=> list`: the parameter is kept and *nothing* is stripped.
    KeepAll,
    /// `=> list: A B` / `=> list: None`: afterwards exactly these apply.
    /// `reapplied` holds the ones written `+Q` — the claims this function
    /// **re-establishes** rather than merely preserves [deduce-reapply], which
    /// is what lets a mutator keep a qualifier its own body strips. Trusted,
    /// and only legal in the file declaring the qualifier; the rest of the list
    /// is validated against the body as ever. The caller sees the union: an
    /// exhaustive list means *these and nothing else*, however each got there.
    Exhaustive {
        quals: Vec<TypeRef>,
        reapplied: Vec<TypeRef>,
    },
    /// `=> list: -A -B`: these are dropped, everything else survives.
    Remove(Vec<TypeRef>),
    /// `=> !list` / `=> list: Never`: moved (the caller loses access).
    Moved,
    /// [linear-defer] `=> defer out`: consumed like `!out`, and the
    /// obligation it carries **may outlive the frame** — parked, stored,
    /// forwarded or captured instead of discharged here (SH-10, user
    /// decision 2026-09-19). An upper bound: a declared `defer` need not be
    /// exercised. The load-bearing consequence is the mixed handler's
    /// rung-4 opt-in [actor-mixed-handler]; elsewhere it is checked documentation.
    Deferred,
    /// `in (a | b)`: a projection of the named parameters — of the
    /// entry's target (a result path, a parameter, a parameter's field) or,
    /// with no target, held somewhere inside the result [proj-infer].
    Proj(Vec<Ident>),
    /// [qual-preserve] `=> map: preserve KeyOf`: the call does not
    /// invalidate the named **dependent claims** other values hold about
    /// this parameter [qual-depend] — the opt-back from the conservative
    /// cross-value stripping. In a fn's own clause it is checked: every
    /// call in the body passing the parameter at a `Mut` position must
    /// itself preserve the claim. May accompany the parameter's ordinary
    /// entry (it is about *other* values' claims, not this parameter's own
    /// qualifier list).
    Preserve(Vec<TypeRef>),
    /// [implicit-with] `=> eq with hash` — two **implicit** parameters that
    /// are only meaningful together, so a call fills them from one source or
    /// not at all (user decision 2026-09-26). Symmetric, because the relation
    /// states that the two must *agree* and agreement has no direction, and
    /// transitive by the check: a `with` component is one class. The target is
    /// the left subject and `others` the rest of the chain
    /// (`a with b with c` is one entry naming `b` and `c`).
    With { others: Vec<Ident> },
}

// --- Types ---

/// [type-literal] The value of a literal type. No floats: equality on them is
/// not what a set of named values wants.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum TypeLit {
    Str(String),
    Int(i64),
    Long(i64),
    Bool(bool),
}

impl TypeLit {
    /// The base type the literal belongs to — what it is at run time.
    pub fn base(&self) -> &'static str {
        match self {
            TypeLit::Str(_) => "Str",
            TypeLit::Int(_) => "Int",
            TypeLit::Long(_) => "Long",
            TypeLit::Bool(_) => "Bool",
        }
    }
}

impl TypeLit {
    /// The written base type, as a plain `Named` type at [span] — what a
    /// literal type is rendered as by a backend.
    pub fn base_type(&self, span: Span) -> Type {
        Type::Named {
            qualifiers: Vec::new(),
            base: TypeRef {
                name: Ident { name: self.base().to_string(), span },
                args: Vec::new(),
                value_args: Vec::new(),
                from: Vec::new(),
                at: None,
                binder: false,
                established: false,
                union_head: false,
                alias: None,
                span,
            },
        }
    }
}

impl TypeLit {
    /// [type-literal] A literal standing in an `is` check, which is a chain
    /// of type refs: the ref is *named* by the literal as written
    /// (`"STANDARD"`, `-3`, `3L`, `true`), which no type name can be.
    pub fn as_type_ref(&self, span: Span) -> TypeRef {
        let name = match self {
            TypeLit::Str(v) => format!("\"{v}\""),
            other => other.to_string(),
        };
        let Type::Named { mut base, .. } = self.base_type(span) else { unreachable!() };
        base.name.name = name;
        base
    }

    /// The literal a type ref made by [`TypeLit::as_type_ref`] stands for.
    pub fn from_ref_name(name: &str) -> Option<TypeLit> {
        if name.len() >= 2 && name.starts_with('"') && name.ends_with('"') {
            return Some(TypeLit::Str(name[1..name.len() - 1].to_string()));
        }
        match name {
            "true" => return Some(TypeLit::Bool(true)),
            "false" => return Some(TypeLit::Bool(false)),
            _ => {}
        }
        if let Some(digits) = name.strip_suffix('L') {
            return digits.parse().ok().map(TypeLit::Long);
        }
        if name.starts_with(|c: char| c == '-' || c.is_ascii_digit()) {
            return name.parse().ok().map(TypeLit::Int);
        }
        None
    }
}

impl std::fmt::Display for TypeLit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TypeLit::Str(v) => write!(f, "{v:?}"),
            TypeLit::Int(v) => write!(f, "{v}"),
            TypeLit::Long(v) => write!(f, "{v}L"),
            TypeLit::Bool(v) => write!(f, "{v}"),
        }
    }
}

/// A type expression as written in source.
#[derive(Clone, Debug, PartialEq)]
pub enum Type {
    /// A (possibly qualified, possibly generic) named type: `Str`,
    /// `List<Int>`, `Mut NonEmpty List<T>`. The last element of `path` is the
    /// base type; the preceding elements are qualifiers.
    Named {
        qualifiers: Vec<TypeRef>,
        base: TypeRef,
    },
    /// Qualifiers applied to a parenthesized type:
    /// `Ok (Ok Str | Err Int)`.
    QualifiedGroup {
        qualifiers: Vec<TypeRef>,
        base: Box<Type>,
        span: Span,
    },
    /// `A | B | C`. `qualifier` is the union named by the written group `Number.(Int | Long)`
    /// [union-subset-spelling]: the arms then carry it (`Number.Int`, `Number.Long`), and it
    /// only decides how the set is printed.
    Union { arms: Vec<Type>, span: Span, qualifier: Option<Ident> },
    /// [union-marked-order] `?| Err E`, `?| None`: an arm of a type declaration's
    /// union written after a `?|` separator, the arms the `?` operators remove.
    /// Only the parser builds one, as a later arm of a declaration's union.
    Marked { inner: Box<Type>, span: Span },
    /// [literal-qualified] `Method."GET"`: a literal arm named through the
    /// union that lists it, as a type.
    QualifiedLiteral { qualifier: Ident, value: TypeLit, span: Span },
    /// [union-generic] `...T`: a row (`...E`) where rows are built; as a union arm it is
    /// the retired span spread, which the checker refuses.
    Spread { inner: Box<Type>, span: Span },
    /// [type-literal] A literal as a type — `"STANDARD"`, `3`, `-1`, `3L`,
    /// `true` — the type whose one value is that literal. Meant for unions
    /// (`"A" | "B" | Other Str`), which collapse a base type's literals into
    /// one arm of that base [type-union-arm-identity].
    Literal { value: TypeLit, span: Span },
    /// [union-struct-arm] `InvalidValue { pos: Int, message: Str }`: an arm of a type
    /// declaration's union that declares its payload, a struct of those fields, in place. The
    /// qualifiers are those written before the tag (`Mut Rect { … }`). Only the parser builds one,
    /// as an arm of a declaration's union, and the per-file expansion declares its struct
    /// (`declare_struct_arms`) and leaves the arm naming it.
    StructArm { qualifiers: Vec<TypeRef>, tag: Ident, fields: Vec<FieldDecl>, span: Span },
    /// `(A, B, C)`
    Tuple { elems: Vec<Type>, span: Span },
    /// [type-array] `Array<T>`. Qualifiers written before `Array` are the
    /// array's, carried by a `QualifiedGroup` around this node (`Mut
    /// Array<T>`); the element's are its own (`Array<Mut T>`).
    Array { elem: Box<Type>, span: Span },
    /// `T?` — sugar for `T | None`.
    Nullable { inner: Box<Type>, span: Span },
    /// `(S) -> T` or `(S) [E] -> T` — a function/lambda type. Parameters
    /// may be *named* (`(v: List<Int>) -> [v] Int`), which lets a
    /// deduction list state the fn value's contract [fn-contract]; an
    /// unannotated fn type keeps everything (the default contract).
    Fn {
        params: Vec<Type>,
        /// Parallel to `params`: the optional parameter names.
        param_names: Vec<Option<Ident>>,
        effects: Option<Vec<EffectRef>>,
        /// `-> [deductions] R` inside the fn type [fn-contract].
        deductions: Option<Vec<Deduction>>,
        ret: Box<Type>,
        span: Span,
    },
}

impl Type {
    /// [proj-root-slot] The places a struct root written `t | s` may be one
    /// of (`Two(t | s)`): the arms of a value-argument union of bare names.
    /// `None` for anything else, a root written as one name included.
    pub fn one_of_roots(&self) -> Option<Vec<&TypeRef>> {
        let Type::Union { arms, .. } = self else { return None };
        arms.iter()
            .map(|a| match a {
                Type::Named { qualifiers, base } if qualifiers.is_empty() && !base.binder && base.args.is_empty() && base.value_args.is_empty() && base.at.is_none() && base.from.is_empty() => Some(base),
                _ => None,
            })
            .collect()
    }

    pub fn span(&self) -> Span {
        match self {
            // [proj-type] A projection's `in` link follows its type, so the
            // span covers every qualifier, wherever it was written.
            Type::Named { qualifiers, base } => qualifiers.iter().fold(base.span, |s, q| q.span.to(s)),
            Type::Union { span, .. }
            | Type::Literal { span, .. }
            | Type::Tuple { span, .. }
            | Type::Array { span, .. }
            | Type::Nullable { span, .. }
            | Type::Fn { span, .. }
            | Type::Spread { span, .. }
            | Type::Marked { span, .. }
            | Type::StructArm { span, .. }
            | Type::QualifiedLiteral { span, .. }
            | Type::QualifiedGroup { span, .. } => *span,
        }
    }

    /// [expr-group] The span a type's written parentheses are counted on:
    /// its own, or a named type's base's, since it has none of its own.
    fn group_span_mut(&mut self) -> &mut Span {
        match self {
            Type::Named { base, .. } => &mut base.span,
            Type::Union { span, .. }
            | Type::Literal { span, .. }
            | Type::Tuple { span, .. }
            | Type::Array { span, .. }
            | Type::Nullable { span, .. }
            | Type::Fn { span, .. }
            | Type::Spread { span, .. }
            | Type::Marked { span, .. }
            | Type::StructArm { span, .. }
            | Type::QualifiedLiteral { span, .. }
            | Type::QualifiedGroup { span, .. } => span,
        }
    }

    /// [expr-group] How many pairs of grouping parentheses were written
    /// around the type (`(A | B)`, `(Idx(s) Int)` in `(Idx(s) Int)?`).
    pub fn parens(&self) -> u8 {
        match self {
            Type::Named { base, .. } => base.span.parens,
            other => other.span().parens,
        }
    }

    /// [expr-group] The type inside one more pair of parentheses.
    pub fn group(&mut self) {
        let span = self.group_span_mut();
        *span = span.grouped();
    }

    /// [expr-group] The type with no parentheses written around it.
    pub fn ungroup(&mut self) {
        let span = self.group_span_mut();
        *span = span.ungrouped();
    }
}

/// [cmp-carry] Whether a written type argument is a function **identity** rather
/// than a type: the signature's binder (`?cmp`), a selector (`cmp@Person`), or a
/// bare lowercase name — [name-casing] reserves uppercase for types, so a
/// lowercase bare name in a type-argument position is a function.
///
/// Both backends need this: an identity is carried by the checker and by the
/// container's own machinery, never by the emitted type, so it is dropped when a
/// type is rendered. One definition, so the two cannot drop different things.
pub fn is_identity_arg(arg: &Type) -> bool {
    match arg {
        Type::Named { qualifiers, base } => {
            qualifiers.is_empty()
                && base.args.is_empty()
                && (base.binder
                    || base.at.is_some()
                    || base.name.name.starts_with(|c: char| c.is_lowercase()))
        }
        _ => false,
    }
}

/// [cmp-carry] One entry of a declaration's **slot list**: a slot written out,
/// or a `fns` group spread into one slot per member (user decision
/// 2026-09-22).
///
/// `qualifier Heap<T>(?Ordered<T>) for List<T>` is sugar for
/// `qualifier Heap<T>(?cmp: (T, T) -> Int)`, exactly as `?Ordered<T>` in a
/// parameter list is sugar for the members as implicit parameters
/// [implicit-group]. One ordered list, because slots are filled positionally and
/// a group's members take the positions where the spread is written.
#[derive(Clone, Debug, PartialEq)]
pub enum SlotDecl {
    /// `?cmp: (T, T) -> Int = cmp`
    One(FnSlot),
    /// `?Ordered<T>` — expanded by the checker, which is where a group's
    /// members are visible.
    Group(TypeRef),
    /// [proj-root-slot] A struct's **root**, a bare name: `struct Pair<T,
    /// U>(a, b) { first: T in a, … }`. A value of the type projects into
    /// the values its use names there (`Pair<T, U>(xs, ys)`). Roots come
    /// before the fn slots, and only a struct declares them.
    Root(Ident),
}

/// [cmp-carry] A **fn slot** in a declaration's generics list:
/// `qualifier Heap<T>(?cmp: (T, T) -> Int)`,
/// `intrinsic type SortedSet<T>(?cmp: (T, T) -> Int)`.
///
/// There is no default to write: **the slot's name *is* its default**, because
/// that is how an implicit parameter already works [implicit-resolve] — a `?cmp`
/// nobody writes is resolved by the name `cmp` where it is needed (user decision
/// 2026-09-22).
///
/// The position a function **identity** fills, spelled like the implicit
/// parameter it is resolved as [implicit-param] — so a reader who knows
/// `?cmp: (T, T) -> Int` on a fn knows it here. Slots trail the ordinary
/// type parameters, for the same reason an implicit parameter trails the
/// ordinary ones: a type argument written after one could not be passed.
#[derive(Clone, Debug, PartialEq)]
pub struct FnSlot {
    pub name: Ident,
    /// The fn type an identity must have to fill the slot, over the
    /// declaration's own type parameters.
    pub ty: Type,
    pub span: Span,
}

/// [qual-depend] A **value slot** in a qualifier's block — an unprefixed
/// entry naming a value the claim depends on:
/// `qualifier KeyOf<K, V>(map: Map<K, V>) for K`. A dependent `qualifies`
/// takes it as a parameter after the subject; a use site fills it with a
/// **place**, and the claim binds to that place's fate roots.
#[derive(Clone, Debug, PartialEq)]
pub struct ValueSlot {
    pub name: Ident,
    /// The type the filling place must have.
    pub ty: Type,
    pub span: Span,
}

/// [effect-var] The name a type argument written as an effect list
/// (`Later<[Console, Fs]>`, `Later<[]>`) is carried under: its effects are
/// the reference's arguments. Unwritable as a type name.
pub const EFFECT_ROW_TYPE_NAME: &str = "[]";

/// A reference to a named type or qualifier, with optional generic arguments:
/// `Str`, `List<Int>`, `Ok<T>`.
#[derive(Clone, Debug, PartialEq)]
pub struct TypeRef {
    pub name: Ident,
    pub args: Vec<Type>,
    /// [qual-value-arg] The round-bracket **value-argument block** after the
    /// type generics: `Sorted(?cmp)`, `Heap(min_by_age)`,
    /// `SortedSet<Str>(by_len)`. Implicits (`?`-prefixed binders) and fn
    /// identities live here — never types, which go in `args` — and the
    /// block is where local references and constants will land in later
    /// steps of the refinement-types sequence.
    pub value_args: Vec<Type>,
    /// [proj-anywhere] `in (a | b)`: for the `proj` qualifier, the
    /// kept parameters the value borrows from (several when a projection is
    /// joined across branches). Only `proj` carries them, wherever a type
    /// does — a return, a union arm (`(T in xs)?`). Empty on a
    /// field or parameter (the source is the value's, not the type's).
    pub from: Vec<Ident>,
    /// [cmp-carry] `cmp@Person` in a type-argument position: the selector
    /// naming which `cmp` this identity is — a type (`@Person`, an
    /// `@`-scoped canonical [fn-attached]) or a module (`@core.list`,
    /// dotted, [fn-overload-at]). Only a function **identity** carries one;
    /// a type never does, so a selector here is what tells the two apart
    /// without knowing the slot.
    pub at: Option<Ident>,
    /// [cmp-carry] `?cmp`: this argument is the signature's **binder**
    /// rather than a named fn or a type.
    pub binder: bool,
    /// [deduce-reapply] [qual-depend] `+Q` in a return type: the qualifier
    /// is **established** by the function — trusted, legal only in the
    /// qualifier's own file — rather than checked against the body. The
    /// same marker a constructor's head `+Q` and a deduction's `+Q` carry,
    /// legal anywhere in a return type (`-> (+Idx(list) Int)?`), which is
    /// how a mint reaches a union arm.
    pub established: bool,
    /// [cmp-binder] `?cmp: cmp2` — the **alias** a binder is introduced under,
    /// when the slot's own name is taken. The destructuring spelling
    /// (`field: variable_name`), for the same reason: the left is what is being
    /// named, the right is the name it gets here. Only meaningful with
    /// `binder`.
    pub alias: Option<Ident>,
    /// [union-subset-spelling] `Result<Int, Str>.Ok`, `Text(xs).Plain`: `args` and `value_args`
    /// belong to the union named by every segment of `name` but the last, which is the tag.
    pub union_head: bool,
    pub span: Span,
}

// --- Source-like rendering (hover, diagnostics) ---

impl fmt::Display for TypeRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // [cmp-carry] An identity reads as it is written: `?cmp`, `cmp@Person`.
        if self.binder {
            write!(f, "?")?;
        }
        // [effect-eff-handle] The internal handle name `Eff` reads as its surface
        // spelling `eff[A, B, …]` — never the old `Eff<…>`. (No binder, `@`,
        // or value-args ever attach to a handle type.)
        // [effect-var] An effect row type argument reads as its list: `[A, B]`.
        if self.name.name == EFFECT_ROW_TYPE_NAME {
            let args: Vec<String> = self.args.iter().map(|a| a.to_string()).collect();
            return write!(f, "[{}]", args.join(", "));
        }
        if self.name.name == "Eff" && !self.binder && self.at.is_none() {
            let args: Vec<String> = self.args.iter().map(|a| a.to_string()).collect();
            return write!(f, "eff[{}]", args.join(", "));
        }
        // [actor-message] The internal `Message<E>` reads as `message[E]`.
        if self.name.name == "Message" && !self.binder && self.at.is_none() && self.args.len() == 1 {
            return write!(f, "message[{}]", self.args[0]);
        }
        // [proj-type] A projection link alone reads as the `in` clause it
        // was written as: `in xs`, `in (a | b)`, `in _`.
        if crate::positions::is_projection(&self.name.name) {
            let names: Vec<&str> = self.from.iter().map(|i| i.name.as_str()).collect();
            return match names.as_slice() {
                [] => write!(f, "in _"),
                _ => write!(f, "in {}", crate::roots::in_roots_text(&names)),
            };
        }
        let (union_part, tag_part) = match self.name.name.rsplit_once('.') {
            Some((u, t)) if self.union_head => (u, Some(t)),
            _ => (self.name.name.as_str(), None),
        };
        write!(f, "{union_part}")?;
        if let Some(alias) = &self.alias {
            write!(f, ": {}", alias.name)?;
        }
        if let Some(at) = &self.at {
            write!(f, "@{}", at.name)?;
        }
        if !self.args.is_empty() {
            let args: Vec<String> = self.args.iter().map(|a| a.to_string()).collect();
            write!(f, "<{}>", args.join(", "))?;
        }
        if !self.value_args.is_empty() {
            let args: Vec<String> = self.value_args.iter().map(|a| a.to_string()).collect();
            write!(f, "({})", args.join(", "))?;
        }
        if let Some(tag) = tag_part {
            write!(f, ".{tag}")?;
        }
        Ok(())
    }
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // [proj-type] A projection reads after its type, as written:
        // `Mut Player in squad`, `Player in (a | b) & list`.
        if let Some((links, rest)) = crate::print::split_in(self) {
            let paren = matches!(rest, Type::Union { .. } | Type::Spread { .. } | Type::Fn { .. });
            if paren {
                write!(f, "({rest}) in ")?;
            } else {
                write!(f, "{rest} in ")?;
            }
            for (i, l) in links.iter().rev().enumerate() {
                if i > 0 {
                    write!(f, " & ")?;
                }
                match l.from.as_slice() {
                    [] => write!(f, "_")?,
                    [one] => write!(f, "{}", one.name)?,
                    many => {
                        let names: Vec<&str> = many.iter().map(|i| i.name.as_str()).collect();
                        write!(f, "({})", names.join(" | "))?;
                    }
                }
            }
            return Ok(());
        }
        match self {
            Type::Named { qualifiers, base } => {
                for q in qualifiers {
                    write!(f, "{q} ")?;
                }
                write!(f, "{base}")
            }
            Type::QualifiedGroup {
                qualifiers, base, ..
            } => {
                for q in qualifiers {
                    write!(f, "{q} ")?;
                }
                // [type-array] `Mut Array<T>` needs no group.
                match base.as_ref() {
                    Type::Array { .. } => write!(f, "{base}"),
                    _ => write!(f, "({base})"),
                }
            }
            Type::Union { arms, .. } => {
                // [actor-message] A union of protocols' messages reads as the
                // list it was written as: `message[A, B]`.
                let message_of = |a: &Type| match a {
                    Type::Named { qualifiers, base } if qualifiers.is_empty() && base.name.name == "Message" && base.args.len() == 1 => {
                        Some(base.args[0].to_string())
                    }
                    _ => None,
                };
                if let Some(effects) = arms.iter().map(message_of).collect::<Option<Vec<String>>>() {
                    return write!(f, "message[{}]", effects.join(", "));
                }
                use std::fmt::Write as _;
                let mut text = String::new();
                for (i, a) in arms.iter().enumerate() {
                    match a {
                        Type::Marked { inner, .. } if i > 0 => write!(text, " ?| {inner}")?,
                        _ if i > 0 => write!(text, " | {a}")?,
                        _ => write!(text, "{a}")?,
                    }
                }
                write!(f, "{text}")
            }
            Type::Literal { value, .. } => write!(f, "{value}"),
            Type::StructArm { qualifiers, tag, fields, .. } => {
                for q in qualifiers {
                    write!(f, "{q} ")?;
                }
                let fields: Vec<String> = fields.iter().map(|d| format!("{}: {}", d.name.name, d.written_ty())).collect();
                write!(f, "{} {{ {} }}", tag.name, fields.join(", "))
            }
            Type::Tuple { elems, .. } => {
                let elems: Vec<String> = elems.iter().map(|e| e.to_string()).collect();
                write!(f, "({})", elems.join(", "))
            }
            Type::Array { elem, .. } => write!(f, "Array<{elem}>"),
            Type::Nullable { inner, .. } if crate::print::split_in(inner).is_some() => write!(f, "({inner})?"),
            Type::Nullable { inner, .. } if matches!(&**inner, Type::Named { qualifiers, .. } | Type::QualifiedGroup { qualifiers, .. } if qualifiers.iter().any(|q| q.established)) => write!(f, "({inner})?"),
            Type::Nullable { inner, .. } => write!(f, "{inner}?"),
            Type::Spread { inner, .. } => write!(f, "...{inner}"),
            Type::Marked { inner, .. } if matches!(**inner, Type::Union { .. }) => write!(f, "?({inner})"),
            Type::Marked { inner, .. } => write!(f, "?{inner}"),
            Type::QualifiedLiteral { qualifier, value, .. } => write!(f, "{}.{value}", qualifier.name),
            Type::Fn {
                params,
                effects,
                ret,
                deductions: _,
                ..
            } => {
                let params: Vec<String> = params.iter().map(|p| p.to_string()).collect();
                write!(f, "({})", params.join(", "))?;
                if let Some(effects) = effects {
                    let effects: Vec<String> =
                        effects.iter().map(|e| e.to_string()).collect();
                    write!(f, " [{}]", effects.join(", "))?;
                }
                // [proj-infer] Nested roots render where they are written,
                // on the return type's positions.
                write!(f, " -> {ret}")
            }
        }
    }
}

impl fmt::Display for EffectRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EffectRef::Use(_) => write!(f, "use"),
            EffectRef::Spawn(_) => write!(f, "spawn"),
            EffectRef::Effect(r) => write!(f, "{r}"),
            EffectRef::Claimed { claims, effect } => {
                for c in claims {
                    write!(f, "{c} ")?;
                }
                write!(f, "{effect}")
            }
        }
    }
}

// --- Statements and expressions ---

#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub stmts: Vec<Stmt>,
    pub span: Span,
    /// [expr-terminal-scope] [syntax-lowered] Written as a terminal `...`:
    /// the rest of the enclosing block, held as the construct's body like a
    /// braced one. A spelling, which no phase reads but the printer
    /// [ast-print]: it writes such a body back as `...` and its statements
    /// after the construct. Like `NamespaceDecl::terminal`.
    pub terminal: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Stmt {
    /// `let pattern (: Type)? = expr`, or [let-const] `const pattern (: Type)? =
    /// expr` when `constant`: a binding whose names cannot be reassigned.
    Let {
        constant: bool,
        pattern: Pattern,
        ty: Option<Type>,
        value: Expr,
        span: Span,
    },
    /// `target = expr` (assignment to a variable or field). [assign-tuple] A
    /// tuple of places is a target too, `(a, b) = (b, a)`: see
    /// [`assign_leaves`].
    Assign {
        target: Expr,
        value: Expr,
        span: Span,
    },
    /// `use HandlerExpr(...)` — register a handler for the current context.
    /// [effect-handle] The binding is a handle, shareable and capturable
    /// (user decision 2026-09-28: one shape; `use local` was removed).
    /// [effect-with-clause] `use H(...) with D(), addr` supplies `H`'s declared
    /// dependencies from the clause instead of from the scope — private
    /// instances, the self-dependency included (user decision 2026-09-20).
    Use {
        handler: Expr,
        with_items: Vec<Expr>,
        span: Span,
    },
    /// [fn-rename] `rename fn add2 = add(a: Int, b: Int)` inside a block:
    /// in force from this line to the end of the enclosing scope.
    Rename(RenameDecl),
    /// A bare expression statement.
    Expr(Expr),
    /// [comptime-inline] A comptime construct, legal only inside a `comptime
    /// fn` and expanded away before resolution.
    Comp(CompStmt),
    /// [qual-retype] [syntax-lowered] `place ::= L` as written; lowered before
    /// resolution to the assignment `place = place :: L`, whose one set of
    /// rules the checker applies (user decision 2026-12).
    Retype {
        target: Expr,
        retype: Retype,
        span: Span,
    },
    /// [op-compound] [syntax-lowered] `target op= value` (`+=`, `-=`, `*=`,
    /// `/=`, `**=`) as written; lowered before resolution to `target = target
    /// op value`. `op_span` is the operator's.
    CompoundAssign {
        target: Expr,
        op: BinaryOp,
        op_span: Span,
        value: Expr,
        span: Span,
    },
    /// [alias] `alias { str, pos } = parsing` / `alias str = parsing.str`:
    /// names for places, in force to the end of the enclosing block. The
    /// per-file expansion writes the place in for every use of a name
    /// (`desugar::lower_aliases`); the statement stays, holding the places,
    /// so the checker can type them where they are named and keep the names
    /// out of the block's other bindings.
    Alias(AliasDecl),
}

/// [alias] An `alias` statement.
#[derive(Clone, Debug, PartialEq)]
pub struct AliasDecl {
    /// What follows `=`: a place of static steps (a name, fields, constant
    /// tuple indices), which the expansion checks.
    pub subject: Expr,
    /// The braced form's entries, `{ str, pos }` / `{ str: root }`; `None`
    /// for the single form `alias name = place`.
    pub fields: Option<Vec<AliasField>>,
    /// The single form's name.
    pub name: Option<Ident>,
    /// Each name with the place it stands for, filled by the expansion (and
    /// empty before it, or when the subject was refused).
    pub bound: Vec<AliasBound>,
    pub span: Span,
}

/// [alias] `str` or `str: root` in `alias { … } = subject`: the subject's
/// field `field`, named `name` (the field's own name in the short form,
/// where the two are one identifier, `name.span == field.span`).
#[derive(Clone, Debug, PartialEq)]
pub struct AliasField {
    pub field: Ident,
    pub name: Ident,
}

/// [alias] A name an `alias` binds and the place it stands for.
#[derive(Clone, Debug, PartialEq)]
pub struct AliasBound {
    pub name: Ident,
    /// The place, or an `Expr::Error` where the subject was refused.
    pub place: Expr,
    /// Where the expansion wrote the place in: each use's span.
    pub uses: Vec<Span>,
}

impl AliasDecl {
    /// The names the statement declares, in order.
    pub fn names(&self) -> Vec<&Ident> {
        match &self.fields {
            Some(fields) => fields.iter().map(|f| &f.name).collect(),
            None => self.name.iter().collect(),
        }
    }
}

/// [qual-retype] What a re-typing writes after `::` or `::=`: the deduction
/// clause's list ([deduce-syntax]) without `+`, `None` or `Never`, a written
/// type, or nothing (the bare `x ::`).
#[derive(Clone, Debug, PartialEq)]
pub struct Retype {
    pub kind: RetypeKind,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub enum RetypeKind {
    /// `-A -B`: drop these, keep the rest.
    Drop(Vec<TypeRef>),
    /// `A B`, optionally ending in a base type (`NonEmpty List`, `List`):
    /// afterwards only these apply, when every name is a claim qualifier and
    /// the base is the value's own; otherwise the written type the refs
    /// spell, converted to as [`RetypeKind::To`] is.
    Keep(Vec<TypeRef>),
    /// `x :: Ok Int | Err Str`: a written type of any other shape (a union,
    /// an optional, a group, a literal), which the value is converted to.
    To(Type),
    /// `x ::`: the bare form, a conversion to the type the position expects.
    Expected,
}

impl Retype {
    /// The qualifier names and the base a drop or keep list writes; none
    /// for a written type or the bare form.
    pub fn refs(&self) -> &[TypeRef] {
        match &self.kind {
            RetypeKind::Drop(r) | RetypeKind::Keep(r) => r,
            RetypeKind::To(_) | RetypeKind::Expected => &[],
        }
    }

    /// The written type a conversion names.
    pub fn written_type(&self) -> Option<&Type> {
        match &self.kind {
            RetypeKind::To(ty) => Some(ty),
            _ => None,
        }
    }
}

impl Stmt {
    /// The source span of the whole statement.
    pub fn span(&self) -> Span {
        match self {
            Stmt::Let { span, .. }
            | Stmt::Assign { span, .. }
            | Stmt::Retype { span, .. }
            | Stmt::CompoundAssign { span, .. }
            | Stmt::Use { span, .. } => *span,
            Stmt::Rename(decl) => decl.span,
            Stmt::Alias(decl) => decl.span,
            Stmt::Expr(e) => e.span(),
            Stmt::Comp(c) => c.span(),
        }
    }
}

/// [assign-tuple] The places an assignment's target writes, each with the
/// path of tuple indices that reaches its value in the right side: the target
/// itself (path `[]`) unless it is a tuple, whose elements are flattened, a
/// nested tuple in turn. A `_` element is a leaf too, which writes nothing.
pub fn assign_leaves(target: &Expr) -> Vec<(Vec<usize>, &Expr)> {
    fn go<'e>(e: &'e Expr, path: &mut Vec<usize>, out: &mut Vec<(Vec<usize>, &'e Expr)>) {
        match e {
            Expr::Tuple { elems, .. } => {
                for (i, x) in elems.iter().enumerate() {
                    path.push(i);
                    go(x, path, out);
                    path.pop();
                }
            }
            other => out.push((path.clone(), other)),
        }
    }
    let mut out = Vec::new();
    go(target, &mut Vec::new(), &mut out);
    out
}

/// [assign-tuple] The element of `value` that `path` (an [`assign_leaves`]
/// path) reaches, when every tuple along it is written out: `None` where a
/// step meets anything else (a call, a tuple local).
pub fn tuple_elem<'e>(value: &'e Expr, path: &[usize]) -> Option<&'e Expr> {
    path.iter().try_fold(value, |at, &i| match at {
        Expr::Tuple { elems, .. } => elems.get(i),
        _ => None,
    })
}

/// Destructuring patterns for `let`.
#[derive(Clone, Debug, PartialEq)]
pub enum Pattern {
    Ident(Ident),
    /// `let (a, b, c) = ...`
    Tuple { elems: Vec<Pattern>, span: Span },
    /// `let {name, age: their_age, inner: (a, _)} = ...`
    Struct {
        fields: Vec<StructPatternField>,
        span: Span,
    },
    /// [let-arm] `let Neg child = x`: the payload of the one arm `x` holds, bound as `is Neg
    /// child` binds it (a projection of `x`'s payload). Only the whole pattern of a `let`.
    Arm { tag: Ident, binder: Ident, span: Span },
}

impl Pattern {
    /// A name's span, or the bracketed pattern's.
    pub fn span(&self) -> Span {
        match self {
            Pattern::Ident(id) => id.span,
            Pattern::Tuple { span, .. } | Pattern::Struct { span, .. } | Pattern::Arm { span, .. } => *span,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StructPatternField {
    /// Field name in the struct.
    pub field: Ident,
    /// [var-let-destructure] What the field binds: any pattern, a plain
    /// name (a rename) included; shorthand `{ name }` binds `field` itself.
    pub binding: Pattern,
    pub span: Span,
}

impl StructPatternField {
    /// Whether the field is written alone (`{ name }`), binding its own name.
    pub fn is_shorthand(&self) -> bool {
        matches!(&self.binding, Pattern::Ident(b) if b.name == self.field.name && b.span == self.field.span)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    /// Integer literal [type-lit-numeric]: `Int`, or `Long` with the `L`
    /// suffix (`long: true`). `spelling` is the literal as written where it
    /// is not the printer's spelling of the value (`1_000`) [lit-spelling].
    Int { value: i64, long: bool, spelling: Option<Box<str>>, span: Span },
    /// Floating-point literal [type-lit-numeric]: `Double`, or `Float` with
    /// the `f` suffix (`single: true`). `spelling` as for `Int`.
    Float { value: f64, single: bool, spelling: Option<Box<str>>, span: Span },
    /// Boolean literal.
    Bool { value: bool, span: Span },
    /// Character literal; `spelling` as for `Int` (`'\"'`).
    Char { value: char, spelling: Option<Box<str>>, span: Span },
    /// String literal with interpolation parts.
    Str { parts: Vec<StrExprPart>, span: Span },
    /// A variable or type-name reference.
    Ident(Ident),
    /// `expr.field`
    Field {
        base: Box<Expr>,
        field: Ident,
        span: Span,
        /// [fn-member-call] Written in parentheses, `(x.f)`: as a callee,
        /// `(x.f)(a)` is the explicit member call — `x`'s member `f`, never
        /// the uniform call `f(x, a)`. Anywhere else it reads the field as
        /// `x.f` does.
        grouped: bool,
    },
    /// `expr.0` — a tuple element by constant index [expr-tuple-index].
    /// Distinct from `Index`: the position is known statically, so it
    /// names one element rather than an unknown one.
    TupleIndex {
        base: Box<Expr>,
        index: usize,
        span: Span,
    },
    /// `callee(args)` — including dot-notation `list.size()` which is kept
    /// as a `Field` callee and normalized later.
    /// [fn-overload-at] `add@core.list(x)`, or `xs.add@core.list(x)` in dot
    /// form: the *module* whose overload is meant, written where scope
    /// precedence would otherwise choose [fn-overload-scope]. Also valid as
    /// a value (`describe@main` passed to a higher-order function), which is
    /// how an overloaded name is disambiguated in a non-call position.
    Scoped {
        /// The dot-notation receiver, when written as `base.name@module(..)`.
        base: Option<Box<Expr>>,
        name: Ident,
        /// The module path, as written (`std.core.list`).
        module: Vec<Ident>,
        span: Span,
    },
    /// [effect-at] `close@Fs(s)`, or `s.close@Fs()` in dot form: the
    /// *effect* whose member is meant, written where two effects declare
    /// the same member name [effect-member-overload]. The effect is named
    /// bare; a generic instance is pinned with the call's type arguments
    /// (`next_random@Random<Int>()`), which keep their
    /// [effect-disambiguation] meaning.
    EffectScoped {
        /// The dot-notation receiver, when written as `base.name@Effect(..)`.
        base: Option<Box<Expr>>,
        name: Ident,
        /// The effect's name, as written (capitalized — a lowercase name
        /// after `@` is a module path).
        effect: Ident,
        span: Span,
    },
    Call {
        callee: Box<Expr>,
        /// [ctor-sugar] The structure of a type-named callee (`Mut List(1)`,
        /// `Shapes.Pool(1)`), whose identifier holds only the derived flat key
        /// ([`crate::parser::flat_key`]); `None` for any other callee.
        type_callee: Option<TypeCallee>,
        /// Explicit generic args: `next_random<Int>()`.
        type_args: Vec<Type>,
        args: Vec<Arg>,
        /// `sort(xs, cmp = my_cmp)` [implicit-override]: an implicit
        /// parameter supplied by name instead of resolved. Named arguments
        /// exist for exactly this — Salvo has no general named-argument
        /// form — so a name that matches no implicit parameter of the
        /// callee is an error.
        named: Vec<NamedArg>,
        span: Span,
    },
    /// `expr[index]`, or the range step `expr[index..to]` [place]: a
    /// projection of the run `index..to` of an array, which the expansion
    /// lowers to std's `range_step` (`desugar::lower_range_steps`), so
    /// `to` is `None` everywhere after it.
    Index {
        base: Box<Expr>,
        index: Box<Expr>,
        to: Option<Box<Expr>>,
        span: Span,
    },
    /// `(a, b, c)` — tuple literal (a single-element paren is just grouping).
    Tuple { elems: Vec<Expr>, span: Span },
    /// `Person {name: "R", ...other, age: 36}` or `Mut Person {...p}` or a
    /// bare `{name: ...}` when the type is contextually known.
    StructLit {
        /// Type as written (`None` for a bare `{...}` literal).
        ty: Option<Type>,
        fields: Vec<StructLitField>,
        span: Span,
    },
    /// Unary operators.
    Unary {
        op: UnaryOp,
        operand: Box<Expr>,
        span: Span,
    },
    /// Binary operators.
    Binary {
        op: BinaryOp,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
        span: Span,
    },
    /// `expr is TypeRefSeq binding?` — type/qualifier check with optional
    /// value binding (`if x is Str s { ... }`).
    Is {
        subject: Box<Expr>,
        /// The checked type: a sequence of qualifiers ending in an optional
        /// base type, e.g. `Str`, `Err Str`, `Surname`.
        check: Vec<TypeRef>,
        binding: Option<Ident>,
        /// [call-over] A test the type checker fills (`check` is then
        /// empty): only in the condition chain an `over` call expands to.
        /// Never parsed.
        hole: Option<ArmHole>,
        /// [expr-group] The head: the test and its binding, with the
        /// parentheses written around them counted, `x is (Str s)`.
        head: Span,
        span: Span,
    },
    /// [qual-retype] `expr :: -Mut`, `expr :: NonEmpty List` — the value of
    /// `expr` with qualifiers dropped (user decision 2026-10-30, replacing
    /// the lift `x is ^Q`). Never adds one, never tests anything: the runtime work
    /// is `is`'s.
    Retype {
        subject: Box<Expr>,
        retype: Retype,
        span: Span,
    },
    /// [union-tag-apply] `Good x`: the tag `tag` applied to the next postfix
    /// expression, so `Good f(x)` and `Good x.y` tag the call and the field
    /// read, and `Good x + 1` is `(Good x) + 1`. A payload-less tag value is
    /// a plain [`Expr::Ident`], and `Good(x)` a call to the tag's name.
    ///
    /// [union-tag-apply] `dot` is set for the leading-dot form `.Ok 3`, the
    /// tag resolved against the expected type.
    Tag {
        tag: Ident,
        payload: Box<Expr>,
        dot: bool,
        span: Span,
    },
    /// [literal-qualified] `Method."GET"`: a literal named through the union
    /// that lists it, as a value.
    QualifiedLiteral {
        qualifier: Ident,
        value: TypeLit,
        span: Span,
    },
    /// `base?.field` or `base?.method(args)` — safe navigation [op-safe-nav].
    /// The whole expression is `None` when `base` is `None`; otherwise it is
    /// the `access` performed on the non-`None` `base`, wrapped back into an
    /// optional. One `?.` guards exactly **one** link: `a?.b.c` is a parse
    /// error (the `.c` would read a field of an optional) — write `a?.b?.c`.
    /// It rides on ordinary dot/dot-call lowering: a call access splices
    /// `base` as the receiver exactly as `a.m(args)` does.
    SafeNav {
        base: Box<Expr>,
        access: SafeAccess,
        span: Span,
    },
    /// [assert-fn] `assert!(cond)` / `assert!(cond, "why")`: a condition that
    /// must hold, checked at run time in every build [assert-trap], and — when
    /// the condition is an `is` test — **narrowing** for the rest of the scope
    /// [assert-narrow].
    ///
    /// Written with the `!` deliberately (user decision 2026-09-23): a bang in
    /// Salvo marks a place that can fail, so the two assertion forms wear one.
    /// Compiler-owned rather than a library function, because a call could not
    /// do what these do — the message is evaluated **only on failure**, the
    /// condition's narrowing reaches the enclosing scope, and neither name can
    /// be shadowed or renamed.
    Assert {
        cond: Box<Expr>,
        /// The message, evaluated only when the assertion fails.
        message: Option<Box<Expr>>,
        span: Span,
    },
    /// [assert-fn] `unreachable!()` / `unreachable!("why")`: a place the program
    /// says it cannot reach. Type `Never`, so it stands in for any value and
    /// ends a path like `throw` does [throw].
    Unreachable {
        message: Option<Box<Expr>>,
        span: Span,
    },
    /// [assert-fn] `todo!()` / `todo!("why")`: a place not yet implemented.
    /// Type `Never` and lowered exactly like `unreachable!()` (it traps at
    /// runtime), but the checker **warns at every site** so a build flags
    /// unfinished code.
    Todo {
        message: Option<Box<Expr>>,
        span: Span,
    },
    /// [qual-whynot] `whynot?(x is Q)`: why the test fails — the failing
    /// qualifier's `@whynot` message — or `None` when it holds. A compiler
    /// form, like `assert!`, expanded where it is written; the `?` says it
    /// answers an optional (user decision 2026-10-20). `test` is an `is`.
    WhyNot {
        test: Box<Expr>,
        span: Span,
    },
    /// [type-query] `type?(place)`: the checker reports the place's current
    /// type as a `type` diagnostic. Evaluates to `None` and lowers to
    /// nothing; the place is not read, moved, borrowed or narrowed. A
    /// compiler form spelled like `whynot?`.
    TypeQuery {
        place: Box<Expr>,
        span: Span,
    },
    /// [type-assert] `type!(place: T)`: a check, when compiling, that the
    /// place's current type is exactly `T`. Changes nothing and lowers to
    /// nothing. `ty` is `None` where the parser refused what followed the
    /// `:` (a `-Q` or `+Q` list), having reported it.
    TypeAssert {
        place: Box<Expr>,
        ty: Option<Type>,
        span: Span,
    },
    /// [proj-query] `proj?(place)`: the flow pass reports, per root of the
    /// place's value, where the value sits in it and whether it is live or
    /// poisoned there, as a `proj` diagnostic. Evaluates to `None` and lowers
    /// to nothing a backend sees; the place is not read, moved, borrowed or
    /// narrowed. Spelled like `type?`.
    ProjQuery {
        place: Box<Expr>,
        span: Span,
    },
    /// [proj-assert] `proj!(place: r1 r2 …)`: a check, when compiling, that
    /// the value's live roots are exactly the names listed (`proj!(x:
    /// None)`: none). Changes nothing and lowers to nothing a backend sees.
    /// `roots` is empty for `None`, and `None` where the parser refused
    /// what followed the `:`, having reported it.
    ProjAssert {
        place: Box<Expr>,
        roots: Option<Vec<Ident>>,
        span: Span,
    },
    /// `i++` — postfix increment.
    /// [op-inc-dec] `i++`, `++i`, `i--`, `--i`: a step of one on a place, in
    /// either fixity. One node rather than four variants — every consumer
    /// but the emitters treats them identically (a mutation of the operand),
    /// so the distinction belongs in fields.
    IncDec {
        operand: Box<Expr>,
        /// Which way the step goes.
        down: bool,
        /// Prefix (`++i`) rather than postfix (`i++`): the difference is the
        /// *value* the expression has, not what it does to the operand.
        prefix: bool,
        span: Span,
    },
    /// `if cond { } elif cond { } else { }`
    If {
        branches: Vec<(Expr, Block)>,
        else_block: Option<Block>,
        span: Span,
    },
    /// `when subject { is X { } is Y { } }`, or the **binding form**
    /// `when name = subject { … }` [when-bind], where `name` is a fresh
    /// local scoped to the `when` and bound to `subject` — so the arms refer
    /// to it without an outer `let` and without shadowing concerns.
    When {
        /// The binding name in `when name = subject { … }`; `None` for the
        /// plain `when subject { … }`.
        binding: Option<Ident>,
        subject: Box<Expr>,
        branches: Vec<WhenBranch>,
        /// [when-lowered] The operator this `when` was lowered from (`?:`),
        /// for its diagnostics; `None` for a written `when`.
        origin: Option<WhenOrigin>,
        span: Span,
    },
    /// `when { cond { } cond { } else { } }` — the subject-less form
    /// [when-condition]: a condition chain whose `else` is mandatory, so
    /// the expression is exhaustive without one of its branches ever
    /// contributing `None` to the value (which is what separates it from
    /// `if`/`elif`/`else`).
    WhenCond {
        branches: Vec<(Expr, Block)>,
        else_block: Block,
        span: Span,
    },
    /// `while cond { } else { }`
    While {
        cond: Box<Expr>,
        body: Block,
        else_block: Option<Block>,
        span: Span,
    },
    /// [loop-do] `do { } while cond`, or the terminal `do ... while cond`,
    /// whose body (`Block::terminal`) is the rest of the enclosing block.
    /// The body runs once before the condition is first tested. A statement
    /// only: it has no value and no `else`.
    DoWhile {
        body: Block,
        cond: Box<Expr>,
        span: Span,
    },
    /// `for pat in iterable { } else { }`
    For {
        pattern: Pattern,
        iterable: Box<Expr>,
        body: Block,
        else_block: Option<Block>,
        span: Span,
    },
    /// `(i) -> expr`, `(a, b) -> { ... }`, `(a: Int) -> Int { ... }`,
    /// `(b: Box) [Console] => !b -> ...`
    /// [fn-lambda]: parameters always parenthesized; a block (or `...`)
    /// body may follow a written return type; an effect list and a deduction
    /// clause may precede the `->` [fn-lambda-sig].
    Lambda {
        params: Vec<LambdaParam>,
        /// [fn-lambda-sig] The written effect list, `(s) [Logger] -> …`:
        /// the effects the body may perform, supplied by whoever calls the
        /// value. `None` when not written (then the fn type it is checked
        /// against says, or the body's calls are the set).
        effects: Option<Vec<EffectRef>>,
        /// [fn-lambda-sig] The written deduction clause, `(b) => !b -> …`:
        /// which parameters the lambda consumes. `None` when not written.
        deductions: Option<Vec<Deduction>>,
        /// [fn-lambda] The written return type of a block body, if any.
        ret: Option<Type>,
        body: LambdaBody,
        span: Span,
    },
    /// `try { ... }` — the abort delimiter [throw-try]. A compiler intrinsic
    /// rather than an effect: the block's value becomes the `Ok T` arm of
    /// the outcome `Ok T | Aborted M`, and an `abort` performed inside it
    /// becomes the `Aborted M` arm.
    Try { body: Block, span: Span },
    /// [expr-block] `{ … }` where an expression or a statement starts: a
    /// block expression. Its statements run in order in a scope of their own,
    /// and its value is its last line's, as an `if` arm's is. `comptime` marks
    /// a comptime `[when …]` or `[if …]` written where a value goes
    /// [comptime-value]: the block holds that one `Stmt::Comp`, which the
    /// expansion replaces with the kept arm's statements (and clears the
    /// mark), so nothing after the expansion meets a marked block.
    Block { body: Block, comptime: bool, span: Span },
    /// [op-elvis] [op-elvis-last] `subject ?: rhs` — the pick (user decision
    /// 2026-11-13, replacing the first-arm pick of 2026-10-14). The
    /// expression's value is the subject's when it holds any arm but the
    /// **last** (`None` wherever written, else the last written arm);
    /// otherwise `rhs` runs, with `_` bound to the last arm. A diverging
    /// `rhs` (`x ?: return _`) narrows the subject to the kept arms below.
    Elvis {
        subject: Box<Expr>,
        rhs: Box<Expr>,
        span: Span,
    },
    /// [expr-pipe] `value |> f(_)` — the pipe operator (user decision
    /// 2026-10-14). The left side is evaluated once and bound to the
    /// placeholder `_`, which the right side reads (mandatorily, at least
    /// once): `calculate_age(person) |> list.add(_)` is `list.add(the age)`.
    /// Loosest infix precedence and left-associative, so `x |> f(_) |> g(_)`
    /// is `g(f(x))`, and it may begin a continuation line (bracketing left,
    /// like the elvis forms). Pure sugar: it lowers to the same temp-and-`_`
    /// shape the elvis right side uses.
    Pipe {
        lhs: Box<Expr>,
        rhs: Box<Expr>,
        span: Span,
    },
    /// [expr-safe-pipe] `value ?> f(_)` — the null-safe pipe (user decision
    /// 2026-10-14), the pipe analogue of `?.`. `value` is a `T?`: when it is
    /// present (`T`), the narrowed value binds to `_`, the right side runs,
    /// and its result `X` is rewrapped as `X?`; when absent, the result is
    /// `None` and the right side does not run. Loosest infix precedence and
    /// left-associative, like `|>`, and a flattening operator (may begin a
    /// continuation line, bracketing left).
    SafePipe {
        lhs: Box<Expr>,
        rhs: Box<Expr>,
        span: Span,
    },
    /// [expr-placeholder] `_` — the value the enclosing construct left unnamed.
    /// Legal only inside an `?:` right-hand side today, where it is the arms
    /// the pick did **not** claim.
    Placeholder { span: Span },
    /// [expr-escape] `return expr?` — an **expression** of type `Never`
    /// (user decision 2026-09-21), not a statement. The three escapes are
    /// expressions so that a tail position can hold one without the grammar
    /// naming them: `maybe_t() ?: return _` needs no exception, and a
    /// `Never`-typed escape behaves exactly as a `Never`-returning call like
    /// `throw(m)` already did [type-any-never].
    Return { value: Option<Box<Expr>>, span: Span },
    /// [expr-escape] `break expr?` — type `Never`.
    Break { value: Option<Box<Expr>>, span: Span },
    /// [expr-escape] `continue` — type `Never`.
    Continue { span: Span },
    /// `...expr` — spread in call arguments or struct literals.
    Spread { operand: Box<Expr>, span: Span },
    /// [actor-self-send] `k@self(args)` — a message to **the actor the
    /// enclosing member belongs to**: the selector names the enclosing
    /// handler, as `k@E` names an effect and `k@module` a module's overload.
    ///
    /// A leaf: there is no receiver expression to hold, because the target is
    /// the handler the code is written in. Legal only as a call's callee, and
    /// only inside a handler member — both the checker's rules.
    SelfScoped { name: Ident, span: Span },
    /// [handler-init] [actor-self-send] `self@Face` — the enclosing handler's
    /// own address, as the face named: an `Eff<Face>`, read off what the
    /// runtime wrote before this activation. Legal in `init` and in send
    /// members; a handler that uses it is spawn-only, since a `use`-bound
    /// instance has no address.
    SelfAddr { face: TypeRef, span: Span },
    /// [actor-spawn-expr] `spawn Counting(0) with ScriptedDb(f), ddb
    /// on pool(2)` — bind a handler *asynchronously*: the actor. Read left to
    /// right: what to run, what it depends on, where it runs. Its value is the
    /// child's `Eff`.
    ///
    /// The mailbox is **not** here: it is the handler's own
    /// `mailbox { capacity: … }` slot [actor-mailbox], stated once by the
    /// author who knows the protocol rather than at every spawn (user decision
    /// 2026-09-16, replacing the frozen `capacity N` clause).
    ///
    /// `spawn` and the clause words are **contextual** (the `iter fn`
    /// precedent): the form is recognised from `spawn` followed by a name,
    /// so a function called `spawn` keeps working.
    Spawn {
        /// The handler construction — a name plus its constructor
        /// arguments, the shape `use` takes, because a handler is not a
        /// value and only `use`/`spawn` may construct one.
        handler: Box<Expr>,
        /// [effect-with-clause] The `with` clause, empty when it is absent: handler
        /// constructions *or* `Eff` values, supplying the child's declared
        /// dependencies [effect-handler-deps] instead of the spawning
        /// scope's resolution [actor-spawn-inherit]. Arguments evaluate in the
        /// parent and cross the seam; construction happens on the child.
        /// Spelled `with` since 2026-09-20 (user decision, superseding the
        /// clause's original `use`, which shared a word with the statement).
        with_items: Vec<Expr>,

        /// `on POOL` — an ordinary expression. `pool(n)` is a function, not
        /// syntax.
        ///
        /// [actor-main-pool] **Optional**: omitted, the child runs on the pool
        /// current where the spawn is written (in `main`, the main pool; in a
        /// member, the actor's own pool) — FC-3's inheritance rule extended
        /// to `spawn`, which is also how a spawn site *names* the main pool
        /// without new vocabulary.
        pool: Option<Box<Expr>>,
        /// [actor-group] `in GROUP` — an `Eff<ActorGroup<E>>` the spawned
        /// actor joins (user decision 2026-09-27): the spawn stays local, on
        /// its pool; the clause adds the one message `join(group, addr)`
        /// sends. A place, not a placement — which is why it is not `on`.
        join: Option<Box<Expr>>,
        span: Span,
    },
    /// [effect-eff-handle] `e[A, B]` — **projection** of an effect handle: a
    /// non-consuming copy of the sub-handle carrying the named effects (a
    /// subset of what `e` carries), `eff[A, B]`. An alias among the names
    /// expands. The `[…]` holds effect/alias **names** (capitalised), which
    /// is what tells it from array indexing `e[i]` (a value expression).
    Project {
        base: Box<Expr>,
        effects: Vec<TypeRef>,
        span: Span,
    },
    /// [effect-eff-handle] `eff[a, b]` — **merge**: combine already-bound handle
    /// values into one handle carrying the union of their effects (a tuple of
    /// the single handles). `eff[*]` (`all`) is every effect handle in scope.
    /// The value-position twin of the `eff[…]` type former.
    Merge {
        items: Vec<Expr>,
        all: bool,
        span: Span,
    },
    /// [effect-eff-handle] `use H(args)` as an **expression**: registers the handler
    /// in the current scope and *yields its handle* — one `eff[E]` for a
    /// single-face handler, one flat `eff[F1, F2]` for several. `let x = use
    /// H()` binds the handle to `x`; a bare statement `use H()` is the
    /// discarded-value case (`Stmt::Expr` of this). The value-producing half
    /// of first-class effects (user decision 2026-10-18); the consumer side
    /// `use e` over a handle value is the existing `use addr` path.
    Use {
        /// The handler construction (or an `eff[…]`/addr value to re-bind),
        /// the same shape `spawn` takes. In `use H() on POOL` it is the
        /// sugar as written (`Sugar::UseOn`), lowered before resolution to
        /// the `spawn` handler [syntax-lowered], exactly as the statement
        /// form's, so once lowered `handler` carries the placement.
        handler: Box<Expr>,
        /// [effect-with-clause] The `with` clause, as on a `spawn`.
        with_items: Vec<Expr>,
        span: Span,
    },
    /// [actor-replyto] `replyto batch_arrived(id)` — allocate a parked
    /// one-shot continuation targeting a member of the *enclosing handler*,
    /// yielding its linear `Reply<T>` [linear-obligation]. The arguments are
    /// the continuation's *captures*: what the member needs besides the
    /// answer it is waiting for.
    ///
    /// `replyto!` (`gated`) is the same mint plus the gate — bounded
    /// selective receive, at most one outstanding per actor — so the
    /// actor serves nothing else until the answer arrives.
    ReplyTo {
        member: Ident,
        /// [task-mint] [fn-overload-at] `replyto k@module(…)`: the module whose
        /// `send fn` is meant, where several are visible (the pipeline record B3.7).
        module: Option<Vec<Ident>>,
        captures: Vec<Expr>,
        /// Written `replyto!`: the gated mint.
        gated: bool,
        /// [task-pool-inherit] `on POOL` — where the continuation runs, for a
        /// mint that targets a free `send fn` [actor-free-send-fn]. Optional: omitted
        /// means the pool current at the mint site, so whoever creates work
        /// pays for it. A mint at a *member* target ignores it — the answer
        /// arrives on the actor's own mailbox — so writing one there is an
        /// error.
        pool: Option<Box<Expr>>,
        span: Span,
    },
    /// [actor-waitfor] `waitfor out: Reply<Int> { counter.total(out) }` —
    /// `main`'s explicit bridge into the asynchronous world, and `main`'s
    /// only source of a token: mints one, requires the block to consume it
    /// (ordinary linearity), blocks the real thread until it is sent to, and
    /// yields what was sent. Legal only in `main`; the program still ends
    /// when `main` returns.
    WaitFor {
        /// The token's name inside the block.
        binding: Ident,
        /// [waitfor-infer] Its type, when written (`waitfor out: Reply<Int>`).
        /// **Optional** since 2026-09-21: omitted, it is inferred from where the
        /// binder is used in the block, and written out only where that is
        /// ambiguous.
        ty: Option<Type>,
        body: Block,
        span: Span,
    },
    /// [comptime-default] A field's declared default, placed by the comptime
    /// expansion where a copy reads `field.default`: never written, and never
    /// re-checked where it lands. It is the `= expr` on field `field` of the
    /// struct `owner` (an instance's type arguments included), of type `ty`
    /// (the field's type at that instance), checked once where the struct is
    /// declared and lowered in that file's scope, as every applied default is
    /// [struct-defaults].
    FieldDefault { owner: Type, field: Ident, ty: Type, span: Span },
    /// [call-over] `f(a, b) over Json | Str else { false }`: the call made
    /// once per carved part of its union arguments, the `when` a user would
    /// write by hand with each branch's call spelled once. `call` is the
    /// written call (an `Expr::Call` whose callee is a name, a `@`-scoped
    /// name or an ungrouped field), `alts` the alternatives in written
    /// order, and `else_block` the block that covers the cells no
    /// alternative claims. The checker expands it; the written `call` is
    /// never checked as a call of its own.
    Over {
        call: Box<Expr>,
        alts: Vec<OverAlt>,
        else_block: Option<Block>,
        span: Span,
    },
    /// [over-fn-value] `eq over Json | Str else { false }` as a call
    /// argument: the lambda `(x, y) -> eq(x, y) over Json | Str else { false
    /// }`, its arity the function type of the parameter it is passed to
    /// (`desugar::over_fn_lambda` builds it, the checker records the arity).
    /// `callee` is the function's name as written (a name, `f@module`,
    /// `m@Effect`, or a field chain the checker requires to be a namespace
    /// path, `Geo.area`); the clause is a call form's. `arg` says the parser
    /// read it as a call's argument, positional or named, the one place it
    /// may be (`call-over:fn-value-place`, the checker's).
    OverFn {
        callee: Box<Expr>,
        alts: Vec<OverAlt>,
        else_block: Option<Block>,
        arg: bool,
        span: Span,
    },
    /// [syntax-lowered] A piece of surface syntax as written, which the
    /// parser keeps so a printer can write it back (`salvo fmt`), and which
    /// `desugar::lower_sugar` lowers to the constructs it stands for before
    /// resolution: nothing after the per-file expansion meets one.
    Sugar(Box<Sugar>),
    /// Placeholder produced on parse errors so parsing can continue.
    Error { span: Span },
}

/// [syntax-lowered] The surface sugar an [`Expr::Sugar`] holds: each as
/// written, lowered before resolution to the code it stands for
/// (`desugar::lower_sugar`).
#[derive(Clone, Debug, PartialEq)]
pub enum Sugar {
    /// [expr-as-qual] `x as! Q` (`trap`) and `x as? Q`: `x` given the
    /// qualifier `Q`. `op` is the `as` and `mark` the `!` or `?`: the lowering
    /// gives the names it writes spans of their own out of them.
    AsQual { subject: Expr, check: Vec<TypeRef>, trap: bool, op: Span, mark: Span, span: Span },
    /// [is-union] `x !is Q` (`not`, the span of its `!`), `x is A |
    /// B` and `x !is A | B` (`checks`, one per alternative): `!(x is Q)`,
    /// `x is A || x is B`, `!(x is A || x is B)`. A plain `x is Q` is an
    /// `Expr::Is`. `binding` is the one written after the first check, which
    /// the parser refuses for all three; `head` is the tests', with the
    /// parentheses written around them counted [expr-group], `x is (A |
    /// B)`; `span` runs from the subject.
    Is { subject: Expr, checks: Vec<Vec<TypeRef>>, binding: Option<Ident>, not: Option<Span>, head: Span, span: Span },
    /// [col-pairs] A `key: value` call argument (`Map("a": 1)`): the 2-tuple
    /// `(key, value)` filling a `...pairs: Array<(K, V)>` variadic.
    Pair { key: Expr, value: Expr, span: Span },
    /// [actor-use-addr] The handler of `use H(args) with D on POOL` (a `use`
    /// statement, expression or module-level `use`), as written: `H(args)
    /// with D on POOL`, which is the `spawn H(args) with D on POOL` the `use`
    /// binds as an address. The `use` itself has no `with` clause then: it
    /// belongs to the spawn. `span` runs from the handler to the pool.
    UseOn { handler: Expr, with_items: Vec<Expr>, pool: Expr, span: Span },
    /// [expr-replyto-flat] `send(a) replyto k(c)`, as written: the mint
    /// `reply` after `base`, a call it is the last argument of, or a mint
    /// whose last capture it is (a chain, `a() replyto b() replyto c()`).
    TrailingReply { base: Expr, reply: Expr, span: Span },
    /// [assign-tuple] `p.(a, b)`, the short form of a tuple of places: `(p.a,
    /// p.b)`, each field of the place `base`. Only an assignment's left side
    /// (or an element of a tuple there) may be one, which the parser checks;
    /// `span` runs from the base to the `)`.
    Fields { base: Expr, fields: Vec<Ident>, span: Span },
    /// [name-recv-qual] `h.(Net.close)()`, `xs.(core/list/size)(a)`: the call
    /// `Net.close(h)`, `core/list/size(xs, a)` of a qualified function, written
    /// with its first argument before the dot. `call` is the [`Expr::Call`]
    /// as the parentheses and what follows them read: the qualified name as
    /// its callee, and the arguments after `base`. `span` runs from the base
    /// to the `)` of the argument list.
    RecvCall { base: Expr, call: Expr, span: Span },
}

impl Sugar {
    pub fn span(&self) -> Span {
        match self {
            Sugar::AsQual { span, .. } | Sugar::Is { span, .. } | Sugar::Pair { span, .. } | Sugar::UseOn { span, .. } | Sugar::TrailingReply { span, .. } | Sugar::Fields { span, .. } | Sugar::RecvCall { span, .. } => *span,
        }
    }

    fn span_mut(&mut self) -> &mut Span {
        match self {
            Sugar::AsQual { span, .. } | Sugar::Is { span, .. } | Sugar::Pair { span, .. } | Sugar::UseOn { span, .. } | Sugar::TrailingReply { span, .. } | Sugar::Fields { span, .. } | Sugar::RecvCall { span, .. } => span,
        }
    }
}

/// [call-over] One alternative of an `over` clause: a part per position,
/// `(Json, *)` (`tuple`, the parentheses written with a top-level comma), or
/// one part for every position, `Json` or `*` (the diagonal). `span` covers
/// the alternative, its parentheses included.
#[derive(Clone, Debug, PartialEq)]
pub struct OverAlt {
    pub parts: Vec<OverPart>,
    pub tuple: bool,
    pub span: Span,
}

/// [call-over] One part of an `over` alternative: `*`, every arm as it is,
/// or a type selecting the arms that fit it (`Json`, `Str?`, `(Str | None)`,
/// `Ok T`, a tuple type in its own parentheses `((Int, Int))`).
#[derive(Clone, Debug, PartialEq)]
pub enum OverPart {
    Star(Span),
    Type(Type),
}

impl OverPart {
    pub fn span(&self) -> Span {
        match self {
            OverPart::Star(span) => *span,
            OverPart::Type(ty) => ty.span(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StrExprPart {
    /// A run of text, its escapes read. `spelling` is the run as written
    /// where it is not the printer's escaping of `text` (`\$` before
    /// anything but `{`, `\'`) [lit-spelling]; a part made by a rewrite
    /// has none, and one whose text a rewrite changes must drop it.
    Text { text: String, spelling: Option<Box<str>> },
    Interp(Box<Expr>),
}

impl StrExprPart {
    /// A run of text with no written spelling: what a rewrite makes.
    pub fn text(text: impl Into<String>) -> StrExprPart {
        StrExprPart::Text { text: text.into(), spelling: None }
    }
}

/// A call argument (possibly spread).
pub type Arg = Expr;

/// [op-safe-nav] The single link a `?.` performs on its non-`None` receiver:
/// a field read, or a method/dot call. The receiver is held by the
/// enclosing [`Expr::SafeNav`]; it is spliced in as the call's first
/// argument at lowering, exactly as a plain `a.m(args)` dot call is.
#[derive(Clone, Debug, PartialEq)]
pub enum SafeAccess {
    /// `base?.field`
    Field(Ident),
    /// `base?.method(args)` — `field` is the member name after `?.`.
    Call {
        field: Ident,
        type_args: Vec<Type>,
        args: Vec<Arg>,
        named: Vec<NamedArg>,
    },
}

/// One `name = value` argument [implicit-override]: an implicit parameter
/// supplied at the call site rather than resolved.
#[derive(Clone, Debug, PartialEq)]
pub struct NamedArg {
    pub name: Ident,
    pub value: Expr,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct StructLitField {
    pub kind: StructLitFieldKind,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub enum StructLitFieldKind {
    /// `name: expr` — or, inside a `compfn`, `[field]: expr`, the entry for
    /// the field an enclosing `[for …]` is at, spelled with the binder in
    /// brackets [comptime-access].
    Named { name: Ident, value: Expr },
    /// `...expr`
    Spread(Expr),
    /// [comptime-inline] `[for field in T.fields] { [field]: … }` inside a
    /// struct literal: the entries, once per field, which is how a comptime fn
    /// builds a `T` (comptime round 1, CT-2's construction form).
    InlineFor {
        binder: Ident,
        seq: CompExpr,
        entries: Vec<StructLitField>,
    },
}

/// [when-lowered] The operator a lowered `when` stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WhenOrigin {
    /// `subject ?: rhs` [op-elvis].
    Pick,
    /// `base?.link` [op-safe-nav]: the kept arms perform the link, the
    /// last passes through.
    SafeNav,
    /// `lhs ?> rhs` [expr-safe-pipe]: the kept arms run `rhs`, the last
    /// passes through. `reads_placeholder`: whether `rhs` read `_`, which
    /// the lowering replaced (a right side that reads nothing is refused
    /// unless it diverges, which only the checker can tell).
    SafePipe { reads_placeholder: bool },
}

/// [when-lowered] An arm head the type checker fills: every arm of the
/// subject but its last, or the last arm the branch before it left.
/// [call-over] `Over { leaf, pos }`: the arms leaf `leaf` of an `over`
/// call's expansion selects at its `pos`th tested position, held by the
/// checker's plan; only an `Expr::Is` test carries it, never a `when` head.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArmHole {
    Kept,
    Last,
    Over { leaf: u8, pos: u8 },
}

#[derive(Clone, Debug, PartialEq)]
pub struct WhenBranch {
    /// The `is ...` check.
    pub check: Vec<TypeRef>,
    /// [when-union-head] The further alternatives of a union head, `is A |
    /// B`: the arm covers every one (`check` is the first). Empty for a
    /// plain head.
    pub or: Vec<Vec<TypeRef>>,
    /// [when-lowered] A head the type checker fills (`check` is then empty):
    /// only in a `when` lowered from an operator.
    pub hole: Option<ArmHole>,
    pub binding: Option<Ident>,
    /// [expr-group] The head after `is`: its tests and binding, with the
    /// parentheses written around them counted, `is (A | B) { … }`.
    pub head: Span,
    pub body: Block,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LambdaParam {
    pub name: Ident,
    pub ty: Option<Type>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub enum LambdaBody {
    /// `(i) -> "${i}"` — the expression is the value; no `return` required.
    Expr(Box<Expr>),
    /// `(i) -> Str { return "${i}" }` — a full block; requires `return`.
    Block(Block),
    /// [expr-terminal-lambda] `map(xs, (e) -> ...)` — the lambda's body is the
    /// **rest of the enclosing block**, captured after the call and statement
    /// close. A transient placeholder: the parser rewrites it to `Block` once
    /// it has read the rest of the block, so it never reaches the checker or
    /// a backend.
    Terminal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnaryOp {
    Neg, // -x
    Not, // !x
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    /// [op-pow] `a ** b`, which is `pow(a, b)`.
    Pow,
    Eq,
    NotEq,
    Lt,
    Gt,
    LtEq,
    GtEq,
    And,
    Or,
}

impl Expr {
    /// [assert-op] [op-elvis] `subject ?: unreachable!(…)` — or another escape on
    /// the right (`todo!()`, `return`, `break`, `continue`): the subject's
    /// kept arms, or nothing at all. What `subject!` was until the postfix `!`
    /// was removed (user decision 2026-10-20), so an analysis that follows a
    /// value's provenance reads through it to `subject`.
    pub fn presence_unwrapped(&self) -> Option<&Expr> {
        let escape = |e: &Expr| {
            matches!(e, Expr::Unreachable { .. } | Expr::Todo { .. } | Expr::Return { .. } | Expr::Break { .. } | Expr::Continue { .. })
        };
        match self {
            Expr::Elvis { subject, rhs, .. } if escape(rhs) => Some(subject),
            // [when-lowered] The `when` a `?:` lowers to: its rest arm is
            // the right side.
            Expr::When { origin: Some(WhenOrigin::Pick), subject, branches, .. } => match branches.as_slice() {
                [_, rest] if matches!(rest.body.stmts.as_slice(), [Stmt::Expr(e)] if escape(e)) => Some(subject),
                _ => None,
            },
            _ => None,
        }
    }

    /// [when-lowered] The `when` a `?:` was lowered to.
    pub fn is_lowered_pick(&self) -> bool {
        matches!(self, Expr::When { origin: Some(WhenOrigin::Pick), .. })
    }

    pub fn span(&self) -> Span {
        match self {
            Expr::Int { span, .. }
            | Expr::Float { span, .. }
            | Expr::Bool { span, .. }
            | Expr::Char { span, .. }
            | Expr::Str { span, .. }
            | Expr::Field { span, .. }
            | Expr::TupleIndex { span, .. }
            | Expr::Scoped { span, .. }
            | Expr::EffectScoped { span, .. }
            | Expr::Call { span, .. }
            | Expr::Index { span, .. }
            | Expr::Tuple { span, .. }
            | Expr::StructLit { span, .. }
            | Expr::Unary { span, .. }
            | Expr::Binary { span, .. }
            | Expr::Is { span, .. }
            | Expr::Retype { span, .. }
            | Expr::Tag { span, .. }
            | Expr::QualifiedLiteral { span, .. }
            | Expr::SafeNav { span, .. }
            | Expr::Assert { span, .. }
            | Expr::Unreachable { span, .. }
            | Expr::Todo { span, .. }
            | Expr::WhyNot { span, .. }
            | Expr::TypeQuery { span, .. }
            | Expr::TypeAssert { span, .. }
            | Expr::ProjQuery { span, .. }
            | Expr::ProjAssert { span, .. }
            | Expr::IncDec { span, .. }
            | Expr::If { span, .. }
            | Expr::When { span, .. }
            | Expr::WhenCond { span, .. }
            | Expr::While { span, .. }
            | Expr::DoWhile { span, .. }
            | Expr::For { span, .. }
            | Expr::Lambda { span, .. }
            | Expr::Try { span, .. }
            | Expr::Block { span, .. }
            | Expr::Return { span, .. }
            | Expr::Break { span, .. }
            | Expr::Continue { span, .. }
            | Expr::Elvis { span, .. }
            | Expr::Pipe { span, .. }
            | Expr::SafePipe { span, .. }
            | Expr::Placeholder { span }
            | Expr::SelfScoped { span, .. }
            | Expr::SelfAddr { span, .. }
            | Expr::Spawn { span, .. }
            | Expr::Use { span, .. }
            | Expr::Project { span, .. }
            | Expr::Merge { span, .. }
            | Expr::ReplyTo { span, .. }
            | Expr::WaitFor { span, .. }
            | Expr::Spread { span, .. }
            | Expr::FieldDefault { span, .. }
            | Expr::Over { span, .. }
            | Expr::OverFn { span, .. }
            | Expr::Error { span } => *span,
            Expr::Ident(ident) => ident.span,
            Expr::Sugar(s) => s.span(),
        }
    }

    /// [expr-group] The node's own span, where its written parentheses are
    /// counted.
    fn span_mut(&mut self) -> &mut Span {
        match self {
            Expr::Int { span, .. }
            | Expr::Float { span, .. }
            | Expr::Bool { span, .. }
            | Expr::Char { span, .. }
            | Expr::Str { span, .. }
            | Expr::Field { span, .. }
            | Expr::TupleIndex { span, .. }
            | Expr::Scoped { span, .. }
            | Expr::EffectScoped { span, .. }
            | Expr::Call { span, .. }
            | Expr::Index { span, .. }
            | Expr::Tuple { span, .. }
            | Expr::StructLit { span, .. }
            | Expr::Unary { span, .. }
            | Expr::Binary { span, .. }
            | Expr::Is { span, .. }
            | Expr::Retype { span, .. }
            | Expr::Tag { span, .. }
            | Expr::QualifiedLiteral { span, .. }
            | Expr::SafeNav { span, .. }
            | Expr::Assert { span, .. }
            | Expr::Unreachable { span, .. }
            | Expr::Todo { span, .. }
            | Expr::WhyNot { span, .. }
            | Expr::TypeQuery { span, .. }
            | Expr::TypeAssert { span, .. }
            | Expr::ProjQuery { span, .. }
            | Expr::ProjAssert { span, .. }
            | Expr::IncDec { span, .. }
            | Expr::If { span, .. }
            | Expr::When { span, .. }
            | Expr::WhenCond { span, .. }
            | Expr::While { span, .. }
            | Expr::DoWhile { span, .. }
            | Expr::For { span, .. }
            | Expr::Lambda { span, .. }
            | Expr::Try { span, .. }
            | Expr::Block { span, .. }
            | Expr::Return { span, .. }
            | Expr::Break { span, .. }
            | Expr::Continue { span, .. }
            | Expr::Elvis { span, .. }
            | Expr::Pipe { span, .. }
            | Expr::SafePipe { span, .. }
            | Expr::Placeholder { span }
            | Expr::SelfScoped { span, .. }
            | Expr::SelfAddr { span, .. }
            | Expr::Spawn { span, .. }
            | Expr::Use { span, .. }
            | Expr::Project { span, .. }
            | Expr::Merge { span, .. }
            | Expr::ReplyTo { span, .. }
            | Expr::WaitFor { span, .. }
            | Expr::Spread { span, .. }
            | Expr::FieldDefault { span, .. }
            | Expr::Over { span, .. }
            | Expr::OverFn { span, .. }
            | Expr::Error { span } => span,
            Expr::Ident(ident) => &mut ident.span,
            Expr::Sugar(s) => s.span_mut(),
        }
    }

    /// [expr-group] How many pairs of grouping parentheses were written
    /// around the expression.
    pub fn parens(&self) -> u8 {
        self.span().parens
    }

    /// [expr-group] The expression inside one more pair of parentheses.
    pub fn group(&mut self) {
        let span = self.span_mut();
        *span = span.grouped();
    }
}
