//! The listing hook of the named-unions build (NAMED_UNIONS_BUILD.md, N0a;
//! removed in N20): with `SALVO_NU_LIST=<file>` set, the checker appends one
//! tab-separated line per written union and per use of the protocol names to
//! `<file>`, and `tools/nu_list_report.py` turns the raw lines into
//! `notes/NU-0-*.txt`. With the variable unset (the default) nothing here
//! runs and nothing changes.
//!
//! Lines (first column the record kind, second the program context, third
//! `file:line:col`, fourth a hash of the file's text):
//!
//! - `SITE kind flags arms ceiling candidates`: a written union (`T?`, `A | B`,
//!   an `is` set). `ceiling` is `none`, `unique` or `several`, the candidates
//!   the declared unions holding the arms (what a ceiling lookup would find).
//! - `DECL kind name arms`: a named union's declaration.
//! - `USE token`: a use of a protocol name; `SHADOW`, `NEXT`, `CLAIM`: the
//!   records (j), (l) and (n); `NESTED`: (k); `WIRE`: (m).
//!
//! The context is the data file and case (set by the test helpers), the test's
//! thread name where none is set, and `std` for the standard library's files.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::rc::Rc;
use std::sync::{Mutex, OnceLock};

use salvo_syntax::ast::{self, EffectDecl, FnDecl, Item, Module, Type, TypeRef};
use salvo_syntax::print::type_text;
use salvo_syntax::span::{line_col, Span};
use salvo_syntax::token::TokenKind;

use crate::program::Symbols;
use crate::source::SourceFile;

fn target() -> Option<&'static std::path::PathBuf> {
    static TARGET: OnceLock<Option<std::path::PathBuf>> = OnceLock::new();
    TARGET.get_or_init(|| std::env::var_os("SALVO_NU_LIST").filter(|v| !v.is_empty()).map(Into::into)).as_ref()
}

/// Whether the hook is on.
pub fn enabled() -> bool {
    target().is_some()
}

thread_local! {
    static CONTEXT: RefCell<Option<String>> = const { RefCell::new(None) };
    static TABLES: RefCell<Option<(u64, Rc<Tables>)>> = const { RefCell::new(None) };
}

/// The alias bodies of declared unions, by file text and span: the checker
/// walks one program's files on several threads.
static DECL_BODIES: Mutex<Option<HashSet<(String, u32, u32)>>> = Mutex::new(None);

fn mark_body(cx: &Cx, span: Span) {
    DECL_BODIES.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashSet::new).insert((content_hash(cx), span.start, span.end));
}

fn is_body(cx: &Cx, span: Span) -> bool {
    DECL_BODIES.lock().unwrap_or_else(|e| e.into_inner()).as_ref().is_some_and(|d| d.contains(&(content_hash(cx), span.start, span.end)))
}

/// Names the program the checks on this thread belong to (a data file and
/// case), for the lines the hook writes.
pub fn set_context(context: &str) {
    if enabled() {
        CONTEXT.with(|c| *c.borrow_mut() = Some(context.to_string()));
    }
}

fn context() -> String {
    CONTEXT.with(|c| c.borrow().clone()).unwrap_or_else(|| std::thread::current().name().unwrap_or("-").to_string())
}

fn write_line(line: String) {
    static OUT: Mutex<Option<(std::fs::File, HashSet<String>)>> = Mutex::new(None);
    let Some(path) = target() else { return };
    let mut guard = OUT.lock().unwrap_or_else(|e| e.into_inner());
    if guard.is_none() {
        let file = std::fs::OpenOptions::new().create(true).append(true).open(path).expect("SALVO_NU_LIST: cannot open the listing file");
        *guard = Some((file, HashSet::new()));
    }
    let (file, seen) = guard.as_mut().unwrap();
    if seen.insert(line.clone()) {
        let _ = file.write_all(format!("{line}\n").as_bytes());
    }
}

/// What the hook reads of the program being checked.
pub struct Cx<'a> {
    pub file_idx: usize,
    pub file: &'a SourceFile,
    pub symbols: &'a Symbols<'a>,
    pub generics: &'a HashSet<String>,
    pub decls: &'a crate::decl_id::DeclIndex,
    /// [union-ceiling] The lookup the `ceiling` column reads: the declared
    /// unions, the scope the set is written in and its writer.
    pub unions: Option<&'a crate::ceiling::UnionTable<'a>>,
    pub scope: &'a crate::resolve::ModuleScope<'a>,
    pub writer: &'a crate::source::ModulePath,
}

impl Cx<'_> {
    /// The arm count of each declared union holding a written set.
    fn holder_sizes(&self, arms: &[&Type]) -> Vec<usize> {
        let Some(unions) = self.unions else { return Vec::new() };
        match unions.locate(self.scope, &crate::ceiling::Writer { module: self.writer }, arms) {
            Some(crate::ceiling::Held::By(found)) => found.iter().map(|(d, _)| d.arms.len()).collect(),
            _ => Vec::new(),
        }
    }

    /// The ceiling column and the candidates of a written set.
    fn ceiling_of(&self, arms: &[&Type]) -> (&'static str, String) {
        use crate::ceiling::Ceilings;
        let Some(unions) = self.unions else { return ("none", String::new()) };
        match unions.ceilings(self.scope, &crate::ceiling::Writer { module: self.writer }, arms) {
            None => ("-", String::new()),
            Some(Ceilings::None) => ("none", String::new()),
            Some(Ceilings::Unique(name)) => ("unique", name),
            Some(Ceilings::Several(names)) => ("several", names.join(",")),
            Some(Ceilings::Mixed(names)) => ("mixed", names.join(",")),
        }
    }
}

impl Cx<'_> {
    /// Whether `span` is written in the file being checked: a type a std
    /// declaration contributes while a user file is checked is listed with
    /// its own file.
    fn own(&self, span: Span) -> bool {
        !span.is_expanded() && self.decls.file_of(span).is_none_or(|f| f == self.file_idx) && !self.in_comment(span)
    }

    /// Whether the text under the type's span is the type: a type the
    /// checker lowers from a declaration in another file (a named union's
    /// body, a stamp's copy) carries a span of that file, which here is
    /// some other text.
    fn reads_as_written(&self, ty: &Type) -> bool {
        let span = ty.span();
        let Some(slice) = self.file.content.get(span.start as usize..span.end as usize) else { return false };
        let squash = |text: &str| -> String {
            let mut out = String::new();
            for l in text.lines() {
                let code = l.split("//").next().unwrap_or("");
                out.extend(code.chars().filter(|c| !c.is_whitespace() && *c != '(' && *c != ')'));
            }
            out.trim_start_matches('|').to_string()
        };
        squash(slice) == squash(&type_text(ty))
    }

    /// A type written in a comment (a `//~ type[T]` annotation is lowered
    /// where it is read) is no site.
    fn in_comment(&self, span: Span) -> bool {
        let Some(head) = self.file.content.get(..span.start as usize) else { return true };
        let start = head.rfind('\n').map_or(0, |i| i + 1);
        head[start..].contains("//")
    }
}

/// The program's declared unions and tag names, built once per program.
struct Tables {
    union_names: HashSet<String>,
    /// Provenance qualifiers and Phase 1 tags (what `notes/NU-survey.md` counts as tags).
    tags: HashSet<String>,
    phase1: HashSet<String>,
}

fn base_name(key: &str) -> &str {
    key.split('§').next().unwrap_or(key)
}

fn tables(cx: &Cx) -> Rc<Tables> {
    let mut fingerprint = cx.symbols.type_aliases.len() as u64 ^ ((cx.symbols.qualifiers.len() as u64) << 20) ^ ((cx.symbols.union_tags.len() as u64) << 40);
    for t in cx.symbols.type_aliases.values() {
        fingerprint = fingerprint.wrapping_mul(31).wrapping_add(*t as *const ast::TypeDecl as u64);
    }
    if let Some(found) = TABLES.with(|t| t.borrow().as_ref().filter(|(f, _)| *f == fingerprint).map(|(_, t)| t.clone())) {
        return found;
    }
    let mut tags: HashSet<String> = HashSet::new();
    for (key, decls) in &cx.symbols.qualifiers {
        if decls.iter().any(|d| d.subject == ast::QualSubject::Provenance) {
            tags.insert(base_name(key).to_string());
        }
    }
    let phase1: HashSet<String> = cx.symbols.union_tags.iter().map(|k| base_name(k).to_string()).collect();
    tags.extend(phase1.iter().cloned());
    let mut built = Tables { union_names: HashSet::new(), tags, phase1 };
    let mut declared: Vec<(&str, &ast::TypeDecl)> = cx.symbols.type_aliases.iter().map(|(k, t)| (*k, *t)).collect();
    declared.sort_by_key(|(k, _)| *k);
    for (key, decl) in declared {
        if !decl.is_named_union() {
            continue;
        }
        built.union_names.insert(base_name(key).to_string());
    }
    let built = Rc::new(built);
    TABLES.with(|t| *t.borrow_mut() = Some((fingerprint, built.clone())));
    built
}

/// One written arm, read for classification.
#[derive(Default)]
struct Arm {
    key: String,
    base: String,
    tags: Vec<String>,
    claims: Vec<String>,
    none: bool,
    lit: bool,
    mut_: bool,
    proj: bool,
    dep: bool,
    fn_: bool,
    spread: bool,
    named_union: bool,
    tyvar: bool,
}

fn qualifier_flags(qualifiers: &[TypeRef], tables: &Tables, a: &mut Arm) {
    for q in qualifiers {
        let n = q.name.name.as_str();
        if !q.value_args.is_empty() {
            a.dep = true;
        }
        if n == "Mut" {
            a.mut_ = true;
        } else if n == "proj" || !q.from.is_empty() {
            a.proj = true;
        } else if tables.tags.contains(n) {
            a.tags.push(n.to_string());
        } else {
            a.claims.push(n.to_string());
        }
    }
}

fn info(t: &Type, tables: &Tables, generics: &HashSet<String>) -> Arm {
    let mut a = Arm::default();
    match t {
        Type::Named { qualifiers, base } => {
            qualifier_flags(qualifiers, tables, &mut a);
            a.base = base.name.name.clone();
            a.none = a.base == "None" && base.args.is_empty() && qualifiers.is_empty();
            a.named_union = base.args.is_empty() && tables.union_names.contains(&a.base);
            a.tyvar = generics.contains(&a.base);
            let bare = Type::Named { qualifiers: Vec::new(), base: base.clone() };
            a.key = format!("{}{}", a.tags.iter().map(|t| format!("{t} ")).collect::<String>(), type_text(&bare));
        }
        Type::QualifiedGroup { qualifiers, base, .. } => {
            qualifier_flags(qualifiers, tables, &mut a);
            let inner = info(base, tables, generics);
            a.base = inner.base.clone();
            a.lit = inner.lit;
            a.fn_ = inner.fn_;
            a.named_union = inner.named_union;
            a.tyvar = inner.tyvar;
            a.mut_ |= inner.mut_;
            a.proj |= inner.proj;
            a.dep |= inner.dep;
            a.tags.extend(inner.tags.iter().cloned());
            a.key = format!("{}{}", a.tags.iter().map(|t| format!("{t} ")).collect::<String>(), type_text(base));
        }
        Type::Literal { .. } => {
            a.lit = true;
            a.key = type_text(t);
            a.base = a.key.clone();
        }
        Type::Fn { .. } => {
            a.fn_ = true;
            a.key = type_text(t);
        }
        Type::Spread { .. } => {
            a.spread = true;
            a.key = type_text(t);
        }
        _ => {
            a.key = type_text(t);
            a.base = a.key.clone();
        }
    }
    a
}

fn is_plain_ok_err(tags: &[&str], want: &[&str]) -> bool {
    want.iter().all(|w| tags.contains(w))
}

/// The survey's kind of a written `|` set, and the non-exclusive flags.
fn classify(arms: &[Arm], tables: &Tables) -> (String, Vec<&'static str>) {
    let tags: Vec<&str> = arms.iter().flat_map(|a| a.tags.iter().map(String::as_str)).collect();
    let none = arms.iter().any(|a| a.none);
    let n = arms.len();
    let mut flags: Vec<&'static str> = Vec::new();
    let mut flag = |on: bool, name: &'static str| {
        if on {
            flags.push(name);
        }
    };
    flag(arms.iter().any(|a| a.mut_), "mut");
    flag(arms.iter().any(|a| a.proj), "proj");
    flag(arms.iter().any(|a| a.dep), "dep");
    flag(arms.iter().any(|a| a.fn_), "fn");
    flag(arms.iter().any(|a| a.spread), "spread");
    flag(arms.iter().any(|a| a.tyvar), "tyvar");
    flag(arms.iter().any(|a| a.named_union), "named-arm");
    let differ = arms.iter().enumerate().any(|(i, a)| !a.none && arms.iter().skip(i + 1).any(|b| a.base == b.base && (a.tags != b.tags || a.claims != b.claims)));
    flag(differ, "differ");
    let tagged_and_plain = arms.iter().any(|a| !a.tags.is_empty()) && arms.iter().any(|a| a.tags.is_empty() && !a.none);
    flag(tagged_and_plain, "tag+plain");
    let kind = if arms.iter().any(|a| a.spread) {
        "spread"
    } else if arms.iter().all(|a| a.lit || a.tags.iter().any(|t| t == "Other")) && arms.iter().any(|a| a.lit) {
        "literal"
    } else if tags.contains(&"Emitted") && arms.iter().any(|a| a.base == "Finished") {
        "Emitted|Finished"
    } else if is_plain_ok_err(&tags, &["Ok", "Err"]) && arms.iter().any(|a| a.base == "End") {
        "Ok|End|Err"
    } else if is_plain_ok_err(&tags, &["Ok", "Errs"]) {
        "Ok|Errs"
    } else if tags.contains(&"Thrown") && (tags.contains(&"Ok") || tags.contains(&"Err")) && n == 2 {
        "Ok|Thrown"
    } else if is_plain_ok_err(&tags, &["Ok", "Err"]) && n == 2 {
        "Ok|Err"
    } else if is_plain_ok_err(&tags, &["Ok", "Err"]) && n == 3 && none {
        "Ok|Err|None"
    } else if is_plain_ok_err(&tags, &["Ok", "Err"]) && n >= 3 {
        "Ok|Err|third"
    } else if n == 2 && none {
        "X|None"
    } else if flags.contains(&"mut") {
        "mut"
    } else if flags.contains(&"proj") {
        "proj"
    } else if flags.contains(&"dep") {
        "dep"
    } else if flags.contains(&"fn") {
        "fn"
    } else if arms.iter().any(|a| a.tags.iter().any(|t| tables.phase1.contains(t))) {
        "tagged"
    } else if differ {
        "differ"
    } else if tagged_and_plain {
        "tag+plain"
    } else if flags.contains(&"tyvar") {
        "tyvar"
    } else if flags.contains(&"named-arm") {
        "named-arm"
    } else if none {
        "anon+None"
    } else {
        "anon"
    };
    (kind.to_string(), flags)
}

fn place(cx: &Cx, span: Span) -> String {
    let (line, col) = line_col(&cx.file.content, span.start);
    let name = if cx.file.is_std { format!("<std>/{}", cx.file.name) } else { cx.file.name.clone() };
    format!("{name}:{line}:{col}")
}

fn ctx_of(cx: &Cx) -> String {
    if cx.file.is_std {
        "std".to_string()
    } else {
        context()
    }
}

/// A short hash of the file's text, so that the same program read by two
/// tests is one program in the report.
fn content_hash(cx: &Cx) -> String {
    thread_local! {
        static HASHES: RefCell<HashMap<(usize, usize), String>> = RefCell::new(HashMap::new());
    }
    let key = (cx.file.content.as_ptr() as usize, cx.file.content.len());
    HASHES.with(|h| {
        h.borrow_mut()
            .entry(key)
            .or_insert_with(|| {
                let mut hash: u64 = 0xcbf29ce484222325;
                for b in cx.file.content.bytes() {
                    hash = (hash ^ b as u64).wrapping_mul(0x100000001b3);
                }
                format!("{:08x}", hash >> 32)
            })
            .clone()
    })
}

fn line(kind: &str, cx: &Cx, span: Span, rest: &[&str]) {
    write_line(format!("{kind}\t{}\t{}\t{}\t{}", ctx_of(cx), place(cx, span), content_hash(cx), rest.join("\t")));
}

/// A named union's declaration (the alias body of a `type`), recorded before
/// its body is lowered so that the body is not also listed as a site.
pub fn declaration(cx: &Cx, decl: &ast::TypeDecl) {
    let Some(alias) = decl.alias.as_ref().filter(|_| decl.is_named_union()) else { return };
    let span = alias.span();
    if !cx.own(span) {
        return;
    }
    mark_body(cx, span);
    let t = tables(cx);
    let (kind, arms) = match alias {
        Type::Union { arms, .. } => {
            let infos: Vec<Arm> = arms.iter().map(|a| info(a, &t, cx.generics)).collect();
            let texts: Vec<String> = arms.iter().map(type_text).collect();
            let kind = if infos.iter().any(|a| a.lit) && infos.iter().all(|a| a.lit || a.tags.iter().any(|t| t == "Other")) {
                "literal"
            } else if texts.iter().any(|t| t.starts_with('.')) {
                "leading-dot"
            } else if infos.iter().any(|a| !a.tags.is_empty()) {
                "tagged"
            } else {
                "auto"
            };
            for a in &infos {
                if SHADOWED.contains(&a.base.as_str()) {
                    line("SHADOW", cx, span, &["arm", &a.base, user(cx)]);
                }
            }
            (kind, texts.join(" | "))
        }
        other => ("optional-alias", type_text(other)),
    };
    line("DECL", cx, span, &[kind, &decl.name.name, &arms]);
}

fn user(cx: &Cx) -> &'static str {
    if cx.file.is_std {
        "std"
    } else {
        "user"
    }
}

/// A written union or optional, reached by `lower_type_subst`. Stamped copies
/// (expanded spans) and declaration bodies are not sites.
pub fn site(cx: &Cx, ty: &Type) {
    let span = ty.span();
    if !cx.own(span) {
        return;
    }
    if !cx.reads_as_written(ty) {
        line("SKIPPED", cx, span, &[&type_text(ty)]);
        return;
    }
    if is_body(cx, span) {
        return;
    }
    let t = tables(cx);
    match ty {
        Type::Union { arms, .. } => {
            let infos: Vec<Arm> = arms.iter().map(|a| info(a, &t, cx.generics)).collect();
            let (kind, flags) = classify(&infos, &t);
            let written: Vec<&Type> = arms.iter().collect();
            let (ceiling, found) = cx.ceiling_of(&written);
            let text = infos.iter().map(|a| a.key.clone()).collect::<Vec<_>>().join(" | ");
            line("SITE", cx, span, &[&kind, &flags.join(","), &text, ceiling, &found]);
        }
        Type::Nullable { inner, .. } => {
            let a = info(inner, &t, cx.generics);
            let kind = match &**inner {
                Type::Tuple { .. } | Type::Fn { .. } | Type::Union { .. } => "paren?",
                Type::QualifiedGroup { base, .. } if matches!(**base, Type::Tuple { .. } | Type::Fn { .. } | Type::Union { .. }) => "paren?",
                _ if a.tyvar => "T?var",
                _ if a.named_union => "N?",
                _ => "T?",
            };
            line("SITE", cx, span, &[kind, "", &a.key, "-", ""]);
        }
        _ => {}
    }
}

/// `is A | B`: an `is` set (two or more alternatives).
pub fn is_set(cx: &Cx, check: &[TypeRef], span: Span) {
    if check.len() < 2 || !cx.own(span) {
        return;
    }
    let keys: Vec<String> = check
        .iter()
        .map(|r| type_text(&Type::Named { qualifiers: Vec::new(), base: r.clone() }))
        .collect();
    let written: Vec<Type> = check.iter().map(|r| Type::Named { qualifiers: Vec::new(), base: r.clone() }).collect();
    let refs: Vec<&Type> = written.iter().collect();
    let (ceiling, found) = cx.ceiling_of(&refs);
    let ceiling = if ceiling == "-" { "none" } else { ceiling };
    line("SITE", cx, span, &["is-set", "", &keys.join(" | "), ceiling, &found]);
}

/// Names a user declaration may shadow in the future prelude.
const SHADOWED: &[&str] = &["Result", "Option", "Some", "Ok", "Err", "None", "End", "Timeout"];

const PROTOCOL: &[&str] = &["Ok", "Err", "Errs", "Thrown", "Emitted", "Finished", "End", "Other"];
const LOWER: &[&str] = &["ok", "err", "errs", "thrown", "emitted", "finished", "other"];

/// Per-file records: protocol-name uses, shadowing declarations, direct
/// `next()` uses and claim uses of the provenance qualifiers (token scans),
/// and the written sets in wire or host positions (an AST walk).
pub fn module(cx: &Cx, module: &Module) {
    mark_declarations(cx, &module.items);
    scan_tokens(cx);
    wire(cx, &module.items);
}

/// Marks every named union's alias body before anything is lowered: a
/// body reached through a use earlier in the file is a declaration, not a site.
fn mark_declarations(cx: &Cx, items: &[Item]) {
    for item in items {
        match item {
            Item::Type(t) if t.is_named_union() => {
                let span = t.alias.as_ref().unwrap().span();
                mark_body(cx, span);
            }
            Item::Namespace(n) => mark_declarations(cx, &n.items),
            _ => {}
        }
    }
}

fn scan_tokens(cx: &Cx) {
    let lexed = salvo_syntax::lexer::lex(&cx.file.content);
    let toks = &lexed.tokens;
    let ident = |i: usize| -> Option<&str> {
        match toks.get(i).map(|t| &t.kind) {
            Some(TokenKind::Ident(n)) => Some(n.as_str()),
            _ => None,
        }
    };
    let kind_at = |i: usize| toks.get(i).map(|t| &t.kind);
    let declares_next = (0..toks.len()).any(|i| matches!(kind_at(i), Some(TokenKind::KwFn)) && ident(i + 1) == Some("next"));
    for i in 0..toks.len() {
        let span = toks[i].span;
        match &toks[i].kind {
            TokenKind::Ident(n) => {
                let n = n.as_str();
                let call = matches!(kind_at(i + 1), Some(TokenKind::LParen));
                let after_dot = i > 0 && matches!(kind_at(i - 1), Some(TokenKind::Dot));
                if PROTOCOL.contains(&n) && !after_dot {
                    line("USE", cx, span, &[n]);
                }
                if LOWER.contains(&n) && call && !after_dot && !matches!(i.checked_sub(1).and_then(kind_at), Some(TokenKind::KwFn)) {
                    line("USE", cx, span, &[&format!("{n}(")]);
                }
                if n == "Throw" && matches!(kind_at(i + 1), Some(TokenKind::Lt)) {
                    line("USE", cx, span, &["Throw<"]);
                }
                if n == "next" && call && !cx.file.is_std && !matches!(i.checked_sub(1).and_then(kind_at), Some(TokenKind::KwFn)) {
                    line("NEXT", cx, span, &[if after_dot { "method" } else { "call" }, if declares_next { "declares-next" } else { "uses-std" }]);
                }
                // [j] claim uses of the provenance qualifiers.
                let prev = i.checked_sub(1).and_then(kind_at);
                if (n == "Ok" || n == "Err") && !after_dot {
                    match prev {
                        Some(TokenKind::Minus) | Some(TokenKind::Plus) => {
                            let sign = if matches!(prev, Some(TokenKind::Minus)) { "-" } else { "+" };
                            line("CLAIM", cx, span, &[&format!("{sign}{n}")]);
                        }
                        Some(TokenKind::Colon) | Some(TokenKind::Arrow) if lone_annotation(toks, i) => {
                            line("CLAIM", cx, span, &[&format!("lone {n}")]);
                        }
                        _ => {}
                    }
                }
                if n == "Thrown" && !after_dot {
                    let form = match prev {
                        Some(TokenKind::KwIs) => "is Thrown",
                        Some(TokenKind::Minus) | Some(TokenKind::Plus) => "-+Thrown",
                        _ => "Thrown annotation",
                    };
                    line("CLAIM", cx, span, &[form]);
                }
                if n == "thrown" && call && !matches!(i.checked_sub(1).and_then(kind_at), Some(TokenKind::KwFn)) {
                    line("CLAIM", cx, span, &["thrown("]);
                }
                // [j] declarations that shadow a prelude name.
                if SHADOWED.contains(&n) {
                    let decl = match prev {
                        Some(TokenKind::KwStruct) => Some("struct"),
                        Some(TokenKind::KwType) => Some("type"),
                        Some(TokenKind::KwQualifier) => Some("qualifier"),
                        Some(TokenKind::KwEffect) => Some("effect"),
                        Some(TokenKind::KwHandler) => Some("handler"),
                        Some(TokenKind::KwFn) => Some("fn"),
                        _ => None,
                    };
                    let tag_decl = i >= 2 && ident(i - 1) == Some("tag") && matches!(kind_at(i), Some(TokenKind::Ident(_)));
                    if let Some(d) = decl.or(tag_decl.then_some("tag")) {
                        line("SHADOW", cx, span, &[d, n, user(cx)]);
                    }
                }
            }
            TokenKind::KwTry => line("USE", cx, span, &["try"]),
            _ => {}
        }
    }
}

/// `: Ok T` / `-> Err E` with no `|` at the top level of the type: a claim on
/// a value, not an arm of a written set.
fn lone_annotation(toks: &[salvo_syntax::token::Token], at: usize) -> bool {
    let starts_type = matches!(toks.get(at + 1).map(|t| &t.kind), Some(TokenKind::Ident(_)) | Some(TokenKind::LParen));
    if !starts_type {
        return false;
    }
    let mut depth = 0i32;
    let mut j = at + 1;
    while let Some(t) = toks.get(j) {
        match &t.kind {
            TokenKind::LParen | TokenKind::LBracket | TokenKind::Lt => depth += 1,
            TokenKind::RParen | TokenKind::RBracket | TokenKind::Gt => {
                depth -= 1;
                if depth < 0 {
                    return true;
                }
            }
            TokenKind::Pipe if depth == 0 => return false,
            TokenKind::Comma | TokenKind::Eq | TokenKind::LBrace | TokenKind::Eof if depth <= 0 => return true,
            _ => {}
        }
        if j > at + 1 && t.newline_before && depth <= 0 {
            // A continuation line may start with `|`.
            return !matches!(t.kind, TokenKind::Pipe);
        }
        j += 1;
    }
    true
}

fn wire(cx: &Cx, items: &[Item]) {
    for item in items {
        match item {
            Item::Fn(f) => host_fn(cx, f, "platform-fn"),
            Item::Fns(f) => f.fns.iter().for_each(|f| host_fn(cx, f, "platform-fn")),
            Item::Effect(e) => effect(cx, e),
            Item::Handler(h) => h.fns.iter().chain(h.init.as_ref()).for_each(|f| host_fn(cx, f, if h.platform { "platform-handler" } else { "platform-fn" })),
            Item::Namespace(n) => wire(cx, &n.items),
            _ => {}
        }
    }
}

fn effect(cx: &Cx, e: &EffectDecl) {
    let implemented_by_the_host = cx
        .symbols
        .handlers
        .values()
        .any(|h| h.platform && h.of.iter().any(|t| matches!(t, Type::Named { base, .. } if base.name.name == e.name.name)));
    let position = if e.is_actor {
        "actor-message"
    } else if implemented_by_the_host {
        "platform-effect"
    } else {
        "platform-fn"
    };
    for f in &e.fns {
        host_fn(cx, f, position);
    }
}

fn host_fn(cx: &Cx, f: &FnDecl, position: &str) {
    if position == "platform-fn" && !f.platform {
        return;
    }
    let t = tables(cx);
    let mut sets: Vec<(&Type, &str)> = Vec::new();
    for p in &f.params {
        sets.push((&p.ty, "param"));
    }
    if let Some(r) = &f.return_type {
        sets.push((r, "result"));
    }
    for (ty, role) in sets {
        walk_unions(ty, &mut |u| {
            if !cx.own(u.span()) {
                return;
            }
            let Type::Union { arms, .. } = u else { return };
            let infos: Vec<Arm> = arms.iter().map(|a| info(a, &t, cx.generics)).collect();
            let (kind, _) = classify(&infos, &t);
            let text = infos.iter().map(|a| a.key.clone()).collect::<Vec<_>>().join(" | ");
            let written: Vec<&Type> = arms.iter().collect();
            let holders = cx.holder_sizes(&written);
            let held = if holders.iter().any(|len| *len > infos.iter().filter(|a| !a.none).count()) {
                "strict-in-declared"
            } else if holders.is_empty() {
                "no-declared"
            } else {
                "equal-declared"
            };
            line("WIRE", cx, u.span(), &[position, &f.name.name, role, &kind, held, &text]);
        });
    }
}

fn walk_unions<'t>(ty: &'t Type, f: &mut dyn FnMut(&'t Type)) {
    match ty {
        Type::Union { arms, .. } => {
            f(ty);
            arms.iter().for_each(|a| walk_unions(a, f));
        }
        Type::Named { qualifiers, base } => {
            qualifiers.iter().flat_map(|q| &q.args).for_each(|a| walk_unions(a, f));
            base.args.iter().for_each(|a| walk_unions(a, f));
        }
        Type::QualifiedGroup { base, .. } => walk_unions(base, f),
        Type::Nullable { inner, .. } | Type::Array { elem: inner, .. } | Type::Spread { inner, .. } | Type::Marked { inner, .. } => walk_unions(inner, f),
        Type::Tuple { elems, .. } => elems.iter().for_each(|e| walk_unions(e, f)),
        Type::Fn { params, ret, .. } => {
            params.iter().for_each(|p| walk_unions(p, f));
            walk_unions(ret, f);
        }
        Type::Literal { .. } | Type::QualifiedLiteral { .. } => {}
    }
}

/// A `T?` whose `T` is itself optional (written `T??`, through an alias, or by
/// a type variable bound to an optional): record (k).
pub fn nested_optional(cx: &Cx, ty: &Type, how: &str, bound: &str) {
    if !cx.own(ty.span()) {
        return;
    }
    line("NESTED", cx, ty.span(), &[how, bound]);
}

/// A call whose callee is generic and whose inferred arguments include an
/// optional type, where the callee's signature writes `T?` over that
/// parameter: the `T?` instantiates as a nested optional (k).
pub fn instantiation<'a>(cx: &Cx, span: Span, callee: &str, decl: &FnDecl, bound: impl Iterator<Item = (&'a String, bool, String)>) {
    if !cx.own(span) {
        return;
    }
    let mut mentioned: HashSet<String> = HashSet::new();
    let mut tys: Vec<&Type> = decl.params.iter().map(|p| &p.ty).collect();
    tys.extend(decl.return_type.iter());
    for t in tys {
        nullable_vars(t, &mut mentioned);
    }
    for (var, optional, shown) in bound {
        if optional && mentioned.contains(var) {
            line("NESTED", cx, span, &["call", callee, var, &shown]);
        }
    }
}

/// The type variables a written type puts `?` over: `T?`, `Option<T>` and `T | None`.
pub fn nullable_vars(ty: &Type, out: &mut HashSet<String>) {
    fn bare_name(t: &Type) -> Option<&str> {
        let mut bare = t;
        while let Type::QualifiedGroup { base, .. } = bare {
            bare = base;
        }
        match bare {
            Type::Named { base, .. } if base.args.is_empty() => Some(base.name.name.as_str()),
            _ => None,
        }
    }
    match ty {
        Type::Nullable { inner, .. } => {
            out.extend(bare_name(inner).map(str::to_string));
            nullable_vars(inner, out);
        }
        Type::Union { arms, .. } => {
            if arms.iter().any(|a| bare_name(a) == Some("None")) {
                out.extend(arms.iter().filter_map(bare_name).filter(|n| *n != "None").map(str::to_string));
            }
            arms.iter().for_each(|a| nullable_vars(a, out))
        }
        Type::Named { base, .. } => {
            if base.name.name == salvo_syntax::known::OPTION_TYPE && base.args.len() == 1 {
                out.extend(bare_name(&base.args[0]).map(str::to_string));
            }
            base.args.iter().for_each(|a| nullable_vars(a, out))
        }
        Type::QualifiedGroup { base, .. } => nullable_vars(base, out),
        Type::Array { elem, .. } | Type::Spread { inner: elem, .. } | Type::Marked { inner: elem, .. } => nullable_vars(elem, out),
        Type::Tuple { elems, .. } => elems.iter().for_each(|e| nullable_vars(e, out)),
        Type::Fn { params, ret, .. } => {
            params.iter().for_each(|p| nullable_vars(p, out));
            nullable_vars(ret, out);
        }
        Type::Literal { .. } | Type::QualifiedLiteral { .. } => {}
    }
}

/// Whether the declared `type` alias `name` is itself optional (a `T?`
/// alias), for the `Maybe?` form of (k).
pub fn alias_is_optional(cx: &Cx, name: &str) -> bool {
    cx.symbols
        .type_aliases
        .iter()
        .any(|(k, d)| base_name(k) == name && matches!(d.alias, Some(Type::Nullable { .. })) )
}

/// A value that is no union lifted into a union at a call (N6a1's
/// measurement): `kind` is `plain`, `tag` or `prov`.
pub fn lift(cx: &Cx, span: Span, kind: &str, from: &str, to: &str) {
    if !cx.own(span) {
        return;
    }
    line("LIFT", cx, span, &[kind, from, to]);
}

/// A join of values no declared union holds (`none`) or several do (`several`),
/// N6a1's measurement.
pub fn join(cx: &Cx, span: Span, kind: &str, arms: &str) {
    if !cx.own(span) {
        return;
    }
    line("JOIN", cx, span, &[kind, arms]);
}
