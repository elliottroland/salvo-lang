//! The rewrite rules: text edits keyed to the spans of a parsed file.
//!
//! A file is parsed (`salvo_syntax::parse_module`, before any desugaring, so
//! the spans are the written text's), walked once, and every rule that
//! applies adds an edit. What a rule needs from the checker (which overload a
//! call chose) comes through [`View::decls`], the call table of the file as
//! the tree stands before any declaration changes. A rule never rewrites a
//! form unless the old spelling is textually present, which is what makes a
//! second run empty.

use std::collections::{HashMap, HashSet};

use salvo_syntax::ast::*;
use salvo_syntax::node_id;
use salvo_syntax::visit_mut::MutVisitor;
use salvo_syntax::Span;

use crate::edit::{line_of, Edit, Kind};
use crate::table::{Row, RowKind};

/// The base name of a constructor with no argument (`Pool.new_empty`); the other is `new`.
const CTOR_EMPTY: &str = "new_empty";
const CTOR_NEW: &str = "new";

/// What the checker resolved a name token to.
#[derive(Clone, Debug)]
pub struct DeclInfo {
    /// The declaration's own name (its last path segment).
    pub name: String,
    pub is_fn: bool,
    pub module: String,
    pub sig: String,
    /// The table row of the declaration, when it has one.
    pub row: Option<Row>,
}

/// What a pass knows about the file it rewrites.
pub struct View<'a> {
    pub text: &'a str,
    /// The file checks: the call table is usable.
    pub checks: bool,
    /// The tree is std: its type-named heads are P6a's, not the tool's.
    pub std_tree: bool,
    /// A call expression `(start, end)` to the declaration it resolved to.
    pub calls: HashMap<(u32, u32), DeclInfo>,
    /// Name token `(start, end)` to what it resolved to, for names that are not callees (a fn passed by name).
    pub decls: HashMap<(u32, u32), DeclInfo>,
    /// The table rows of this file's module, when it is a std file the table covers.
    pub rows: Vec<Row>,
    /// Rewrite a user's type-named heads into `constructor fn`s.
    pub ctors: bool,
    /// Apply the std renames (declarations and callers).
    pub renames: bool,
    /// Give std declarations their namespaces (and let an alias use take the full name).
    pub namespaces: bool,
    /// The rule groups in force: the members group moves text other groups' edits sit in.
    pub groups: crate::driver::Groups,
    /// The text is a fragment (a fence, a string) the checker never sees: the members group moves what it can parse.
    pub fragment: bool,
    /// Every old base name the table renames, in any module.
    pub renamed_bases: &'a std::collections::BTreeSet<String>,
    /// The file's own module path (empty for a fragment).
    pub module: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Note {
    pub kind: &'static str,
    pub offset: usize,
    pub msg: String,
}

#[derive(Default)]
pub struct Out {
    pub edits: Vec<Edit>,
    pub notes: Vec<Note>,
}

/// What the program's modules are, for the rule that marks a module named on its own: the modules by dotted path, what each
/// declares at its top level (a function's full name and its last dotted segment), and the names of comptime functions.
#[derive(Clone, Debug, Default)]
pub struct ModuleInfo {
    pub modules: HashSet<Vec<String>>,
    pub members: HashMap<Vec<String>, HashSet<String>>,
    pub compfns: HashSet<String>,
}

thread_local! {
    static MODULES: std::cell::RefCell<ModuleInfo> = std::cell::RefCell::new(ModuleInfo::default());
    /// What the fragments of a run (a fence, a Rust string, a doc link in prose) are read against: the last project's modules.
    static FRAGMENTS: std::cell::RefCell<Option<ModuleInfo>> = const { std::cell::RefCell::new(None) };
}

/// Forgets what the fragments were read against: the next run sets it again.
pub fn reset_fragment_info() {
    FRAGMENTS.with(|f| *f.borrow_mut() = None);
}

pub fn set_fragment_info(info: ModuleInfo) {
    FRAGMENTS.with(|f| *f.borrow_mut() = Some(info));
}

pub fn has_fragment_info() -> bool {
    FRAGMENTS.with(|f| f.borrow().is_some())
}

/// Puts `saved` back as the thread's module information when dropped (also when a rule panics).
struct Restore(Option<ModuleInfo>);

impl Drop for Restore {
    fn drop(&mut self) {
        if let Some(saved) = self.0.take() {
            MODULES.with(|m| *m.borrow_mut() = saved);
        }
    }
}

/// Runs `f` with the fragments' module information in force.
pub fn with_fragment_info<T>(f: impl FnOnce() -> T) -> T {
    let fragments = FRAGMENTS.with(|f| f.borrow().clone());
    let Some(info) = fragments else { return f() };
    let _restore = Restore(Some(MODULES.with(|m| std::mem::replace(&mut *m.borrow_mut(), info))));
    f()
}

/// Sets the module information the rules of this thread read (a run sets it once, after its analysis).
pub fn set_module_info(info: ModuleInfo) {
    MODULES.with(|m| *m.borrow_mut() = info);
}

impl ModuleInfo {
    /// The modules of `program` (tests and doc examples left out) and what they declare.
    pub fn of(program: &salvo_core::Program) -> ModuleInfo {
        let mut info = ModuleInfo::default();
        for (i, f) in program.files.iter().enumerate() {
            // A test annex (`m.test`) is a module of its own for imports, and its generated names are no member of `m`.
            if f.is_test || f.doc_example.is_some() {
                continue;
            }
            let key = f.module.0.clone();
            info.modules.insert(key.clone());
            let names = info.members.entry(key).or_default();
            // What the resolver's `has_name_or_base` counts: the module's own top-level names, and the last segment of a dotted fn.
            for item in &program.modules[i].items {
                let name = match item {
                    Item::Fn(f) => {
                        if let Some(tail) = f.name.name.rsplit('.').next() {
                            names.insert(tail.to_string());
                        }
                        &f.name
                    }
                    Item::Struct(d) => &d.name,
                    Item::Effect(d) => &d.name,
                    Item::Fns(d) => &d.name,
                    Item::Handler(d) => &d.name,
                    Item::Qualifier(d) => &d.name,
                    Item::Type(d) => &d.name,
                    Item::EffectAlias(d) => &d.name,
                    Item::OverParts(d) => &d.name,
                    _ => continue,
                };
                names.insert(name.name.clone());
            }
            let mut fns = Vec::new();
            all_fns(&program.modules[i].items, &mut fns);
            for d in fns.into_iter().filter(|d| d.compfn.is_some()) {
                info.compfns.insert(d.name.name.rsplit('.').next().unwrap_or(&d.name.name).to_string());
            }
        }
        info
    }

    /// Whether the unmarked import `path` is the old whole-module import: it names a module, and the module before it
    /// declares no member of the last segment's name (the checker's reading, where a member wins).
    fn legacy_module_import(&self, path: &[&str]) -> bool {
        if path.is_empty() || path.iter().any(|s| s.starts_with(|c: char| c.is_uppercase())) {
            return false;
        }
        let key: Vec<String> = path.iter().map(|s| s.to_string()).collect();
        if !self.modules.contains(&key) {
            return false;
        }
        let (last, parent) = path.split_last().unwrap();
        let parent: Vec<String> = parent.iter().map(|s| s.to_string()).collect();
        !self.members.get(&parent).is_some_and(|m| m.contains(*last))
    }

    /// How many modules visible from a file (std's core, the file's own, those it imports whole) end with `path`: a `by` clause
    /// names a module by a suffix of those.
    fn visible_suffix_matches(&self, path: &[&str], imports: &[Vec<String>], own: &[String]) -> usize {
        self.modules
            .iter()
            .filter(|m| m.len() >= path.len() && m[m.len() - path.len()..].iter().map(String::as_str).eq(path.iter().copied()))
            .filter(|m| m.starts_with(&["std".to_string(), "core".to_string()]) || m.as_slice() == own || imports.contains(m))
            .count()
    }
}

/// Runs every rule over `module`, which was parsed from `view.text`.
pub fn rewrite(view: &View, module: &mut Module, out: &mut Out) {
    let imports: Vec<Vec<String>> = module
        .items
        .iter()
        .filter_map(|it| match it {
            Item::Import(i) if i.alias.is_none() => Some(i.path.iter().map(|s| s.name.clone()).collect()),
            _ => None,
        })
        .collect();
    let mut local_compfns = HashSet::new();
    let mut fns = Vec::new();
    all_fns(&module.items, &mut fns);
    for f in fns.into_iter().filter(|f| f.compfn.is_some()) {
        local_compfns.insert(f.name.name.rsplit('.').next().unwrap_or(&f.name.name).to_string());
    }
    let mut pass = Pass { view, out, handled: HashSet::new(), tokens: HashSet::new(), head_spans: HashSet::new(), heads: Vec::new(), declared: HashSet::new(), imports, local_compfns };
    pass.collect(&module.items);
    pass.items(&module.items);
    node_id::walk_module(&mut pass, module);
    pass.post_renames();
    pass.doc_links();
    drop(pass);
    crate::members::rewrite(view, module, out);
}

struct Pass<'v, 'o> {
    view: &'v View<'v>,
    out: &'o mut Out,
    /// Name tokens of scoped callees a call rule already rewrote.
    handled: HashSet<u32>,
    /// Callee name tokens a call rule looked at; the by-name pass leaves them.
    tokens: HashSet<(u32, u32)>,
    /// The name tokens of this file's own declarations: not callers, whatever the call table says of them.
    head_spans: HashSet<(u32, u32)>,
    /// The type-named heads this file declares: where the name starts, the namespace path they would take, and the base name.
    heads: Vec<(u32, String, &'static str)>,
    /// The types and qualifiers this file declares: a head of any other type is a foreign head.
    declared: HashSet<String>,
    /// The modules the file imports whole (an unaliased import path), as written.
    imports: Vec<Vec<String>>,
    /// The comptime fns the file itself declares.
    local_compfns: HashSet<String>,
}

fn is_ident(s: &str) -> bool {
    let mut cs = s.chars();
    cs.next().is_some_and(|c| c.is_alphabetic() || c == '_') && cs.all(|c| c.is_alphanumeric() || c == '_')
}

impl<'v, 'o> Pass<'v, 'o> {
    fn slice(&self, sp: Span) -> &'v str {
        &self.view.text[sp.start as usize..sp.end as usize]
    }

    fn push(&mut self, start: u32, end: u32, text: impl Into<String>, kind: Kind) {
        self.out.edits.push(Edit::replace(start as usize, end as usize, text, kind));
    }

    fn note(&mut self, kind: &'static str, at: u32, msg: impl Into<String>) {
        self.out.notes.push(Note { kind, offset: at as usize, msg: msg.into() });
    }

    // ---- collection ------------------------------------------------------

    fn collect(&mut self, items: &[Item]) {
        for it in items {
            if let Item::Namespace(n) = it {
                self.collect(&n.items);
                continue;
            }
            match it {
                Item::Type(t) => {
                    self.declared.insert(t.name.name.clone());
                }
                Item::Struct(s) => {
                    self.declared.insert(s.name.name.clone());
                }
                Item::Qualifier(q) => {
                    self.declared.insert(q.name.name.clone());
                }
                _ => {}
            }
            self.each_fn(it, &mut |this, f| {
                this.head_spans.insert((f.name.span.start, f.name.span.end));
                if matches!(f.name.name.as_str(), "new" | "empty" | "new_empty") && f.type_name.is_none() {
                    this.note("user-fn-new", f.name.span.start, format!("`fn {}` is a flat name; std's `constructor fn`s are `T.new` and `T.new_empty`, candidates for the bare `new` and `new_empty` once bare names reach them (a call of `new` or `new_empty` may become ambiguous; `empty` is not one of them)", f.name.name));
                }
                if let Some((path, method)) = this.head_plan(f) {
                    this.heads.push((f.name.span.start, path, method));
                }
            });
        }
    }

    /// The namespace path and base name a type-named head would take as a `constructor fn`; none for a head written some other way.
    fn head_plan(&self, f: &FnDecl) -> Option<(String, &'static str)> {
        f.type_name.as_ref()?;
        if !f.name.name.starts_with(|c: char| c.is_uppercase()) || f.is_constructor || f.compfn.is_some() {
            return None;
        }
        let text = self.slice(f.name.span);
        let words: Vec<&str> = text.split_whitespace().collect();
        let (base, quals) = words.split_last()?;
        if !words.iter().all(|w| is_ident(w)) || f.name.name != words.join("_") {
            return None;
        }
        let path = std::iter::once(*base).chain(quals.iter().copied()).collect::<Vec<_>>().join(".");
        Some((path, if f.params.iter().any(|p| !p.implicit) { CTOR_NEW } else { CTOR_EMPTY }))
    }

    /// Calls `f` for every function declaration `item` holds, however nested.
    fn each_fn(&mut self, item: &Item, f: &mut dyn FnMut(&mut Self, &FnDecl)) {
        match item {
            Item::Fn(d) => f(self, d),
            Item::Effect(e) => e.fns.iter().for_each(|d| f(self, d)),
            Item::Handler(h) => h.fns.iter().chain(h.init.iter()).for_each(|d| f(self, d)),
            Item::Qualifier(q) => q.fns.iter().for_each(|d| f(self, d)),
            Item::Fns(g) => g.fns.iter().for_each(|d| f(self, d)),
            Item::Struct(s) => s.fns.iter().for_each(|d| f(self, d)),
            Item::Type(t) => t.fns.iter().for_each(|d| f(self, d)),
            Item::Namespace(n) => {
                for i in &n.items {
                    self.each_fn(i, f);
                }
            }
            _ => {}
        }
    }

    // ---- declarations and file-level items --------------------------------

    fn items(&mut self, items: &[Item]) {
        for it in items {
            match it {
                Item::Import(i) => self.import(i),
                Item::Refn(r) => self.refn(r),
                Item::Rename(r) => self.rename_fn(r),
                Item::Namespace(n) => {
                    self.items(&n.items);
                    continue;
                }
                Item::Qualifier(q) => q.refns.iter().for_each(|r| self.refn(r)),
                Item::Struct(s) => {
                    s.refns.iter().for_each(|r| self.refn(r));
                    s.obligations.iter().for_each(|o| self.obligation(o));
                }
                Item::Type(t) => {
                    t.refns.iter().for_each(|r| self.refn(r));
                    t.obligations.iter().for_each(|o| self.obligation(o));
                }
                _ => {}
            }
            self.each_fn(it, &mut |this, f| this.decl(f));
        }
    }

    fn import(&mut self, i: &ImportDecl) {
        let (Some(first), Some(last)) = (i.path.first(), i.path.last()) else { return };
        let mut text = String::new();
        let mut dotted = false;
        for (n, id) in i.path.iter().enumerate() {
            if n > 0 {
                text.push(if dotted { '.' } else { '/' });
            }
            dotted = dotted || id.name.starts_with(|c: char| c.is_uppercase());
            text.push_str(&id.name);
        }
        let old = &self.view.text[first.span.start as usize..last.span.end as usize];
        // A module named on its own ends with `/`: the old whole-module import gains it. Without the `paths` group a dotted path
        // is respelled by the mark's own edit (a `/` after a dotted path would not lex).
        let legacy = !i.module_mark && i.alias.is_none() && MODULES.with(|m| m.borrow().legacy_module_import(&i.path.iter().map(|s| s.name.as_str()).collect::<Vec<_>>()));
        if legacy && old != text && !self.view.groups.paths {
            self.push(first.span.start, last.span.end, format!("{text}/"), Kind::ModuleMark);
            return;
        }
        if old != text {
            self.push(first.span.start, last.span.end, text, Kind::ImportPath);
        }
        if legacy {
            self.out.edits.push(Edit::insert(last.span.end as usize, "/", Kind::ModuleMark));
        }
    }

    /// `[std.net]` in a comment, a doc link to a module, becomes `[std/net/]`. A one-segment name is left: it may be a parameter's.
    fn doc_links(&mut self) {
        let text = self.view.text;
        let mut at = 0usize;
        for line in text.split_inclusive('\n') {
            let start = at;
            at += line.len();
            let Some(c) = line.find("//") else { continue };
            if !line[..c].trim().is_empty() {
                continue;
            }
            let b = line.as_bytes();
            let mut i = c;
            let mut in_code = false;
            while i < b.len() {
                match b[i] {
                    b'`' => in_code = !in_code,
                    b'[' if !in_code => {
                        if let Some(len) = line[i + 1..].find(']') {
                            let name = &line[i + 1..i + 1 + len];
                            let after = b.get(i + 2 + len).copied();
                            let segs: Vec<&str> = name.split('.').collect();
                            let is_path = segs.len() >= 2 && segs.iter().all(|s| is_ident(s) && !s.starts_with(|c: char| c.is_uppercase()));
                            if is_path && after != Some(b'(') && after != Some(b'[') && MODULES.with(|m| m.borrow().modules.contains(&segs.iter().map(|s| s.to_string()).collect::<Vec<_>>())) {
                                let (s, e) = (start + i + 1, start + i + 1 + len);
                                self.push(s as u32, e as u32, format!("{}/", segs.join("/")), Kind::ModuleMark);
                            }
                        }
                    }
                    _ => {}
                }
                i += 1;
            }
        }
    }

    fn refn(&mut self, r: &RefnDecl) {
        if self.view.renames && self.view.renamed_bases.contains(&r.name.name) {
            let name = r.name.name.clone();
            self.note("refn-target", r.name.span.start, format!("`refn {name}` targets a name a std rename moves; check its match set by hand"));
        }
        let Some(at) = &r.at else { return };
        if at.span.start < r.name.span.start || self.slice(at.span).starts_with('[') {
            return;
        }
        let module = self.slice(at.span).replace('.', "/");
        let name = r.name.name.clone();
        self.push(r.name.span.start, at.span.end, format!("{module}/{name}"), Kind::RefnSelector);
    }

    fn rename_fn(&mut self, r: &RenameDecl) {
        if !self.view.renames || !self.view.namespaces {
            return;
        }
        let line = line_of(self.view.text, r.span.start as usize);
        if self.view.rows.iter().any(|row| row.kind == RowKind::RenameFn && row.line == line && row.old == r.name.name) {
            self.delete_item(r.span, Kind::DeclDrop);
        } else {
            self.note("rename-fn", r.span.start, format!("`rename fn {}` stays: it is not a std alias the table removes (P7b migrates it)", r.name.name));
        }
    }

    fn obligation(&mut self, o: &Obligation) {
        if let Some(by) = &o.by {
            self.by(by);
        }
    }

    fn by(&mut self, by: &ByRef) {
        let (Some(first), Some(last)) = (by.path.first(), by.path.last()) else { return };
        match &by.at {
            Some(ByAt::Module(sp)) => {
                if self.slice(*sp) == "@" {
                    self.push(sp.start, sp.end, "", Kind::By);
                    self.out.edits.push(Edit::insert(last.span.end as usize, "/", Kind::By));
                }
            }
            Some(ByAt::Fn(sel)) => {
                let Some(sel_last) = sel.last() else { return };
                if sel[0].span.start > first.span.start && !self.slice(sel[0].span).starts_with('[') {
                    let module = sel.iter().map(|s| s.name.as_str()).collect::<Vec<_>>().join("/");
                    let path = by.path.iter().map(|s| s.name.as_str()).collect::<Vec<_>>().join(".");
                    self.push(first.span.start, sel_last.span.end, format!("{module}/{path}"), Kind::By);
                }
            }
            None => {
                // `by auto`: a module named on its own ends with `/`. The checker reads an unmarked `by` name as the module when
                // one fits and no comptime fn does (both is an error), so a module that fits and a fn name that does not is one.
                let segs: Vec<&str> = by.path.iter().map(|s| s.name.as_str()).collect();
                let module = MODULES.with(|m| {
                    let m = m.borrow();
                    m.visible_suffix_matches(&segs, &self.imports, &self.view.module) > 0
                        && !(segs.len() == 1 && (m.compfns.contains(segs[0]) || self.local_compfns.contains(segs[0])))
                });
                if module {
                    if segs.len() == 1 {
                        self.out.edits.push(Edit::insert(last.span.end as usize, "/", Kind::ModuleMark));
                    } else {
                        self.push(first.span.start, last.span.end, format!("{}/", segs.join("/")), Kind::ModuleMark);
                    }
                }
            }
        }
    }

    /// One function declaration: its `by`, its type-named head, its table row.
    fn decl(&mut self, f: &FnDecl) {
        if let Some(by) = &f.by {
            self.by(by);
        }
        if f.name.name.contains('.') {
            return;
        }
        if f.type_name.is_some() && f.name.name.starts_with(|c: char| c.is_uppercase()) {
            if !self.view.std_tree && self.view.ctors {
                self.type_head(f);
            }
            return;
        }
        if !self.view.renames && !self.view.namespaces {
            return;
        }
        let Some(row) = find_row(self.view.text, &self.view.rows, f) else { return };
        if !matches!(row.kind, RowKind::Fn | RowKind::Effect) {
            return;
        }
        self.head_spans.insert((f.name.span.start, f.name.span.end));
        if row.module == "std.core.range" && row.old == "range" {
            if self.view.renames {
                self.range_decl(f, &row);
            }
            return;
        }
        if row.dropped() {
            if !self.view.renames {
                return;
            }
            self.delete_item(f.span, Kind::DeclDrop);
        } else if row.new_base() == row.old {
            if self.view.namespaces && row.new != row.old {
                self.push(f.name.span.start, f.name.span.end, row.new.clone(), Kind::DeclNamespace);
            }
        } else {
            let text = if self.view.namespaces { row.new.clone() } else { row.new_base().to_string() };
            self.push(f.name.span.start, f.name.span.end, text, Kind::DeclRename);
        }
    }

    /// Q-M: `range(end)` goes, and the two- and three-argument forms become one with a default step.
    fn range_decl(&mut self, f: &FnDecl, row: &Row) {
        if row.dropped() || f.params.len() == 1 {
            self.delete_item(f.span, Kind::DeclDrop);
        } else if f.params.len() == 2 {
            self.delete_item(f.span, Kind::DeclDrop);
            self.note("range-docs", f.span.start, "the two-argument `range` is merged into the three-argument one; its doc comment goes with it, so the merged doc needs a hand edit");
        } else if f.params.len() == 3 && f.params[2].default.is_none() {
            let at = f.params[2].ty.span().end;
            self.out.edits.push(Edit::insert(at as usize, " = 1", Kind::DeclEdit));
        }
    }

    /// A user's `fn Good<T>(..)` or `fn Mut Pool<T>(..)` head becomes a `constructor fn` in the type's namespace:
    /// `constructor fn Good.new<T>(..)`, `constructor fn Pool.Mut.new<T>(..)`, `.new_empty` when it takes no parameter.
    fn type_head(&mut self, f: &FnDecl) {
        let at = f.name.span.start;
        let Some((path, method)) = self.head_plan(f) else {
            if f.type_name.is_some() && f.name.name.starts_with(|c: char| c.is_uppercase()) && !f.is_constructor {
                self.note("head-written", at, format!("the head `fn {}` is not written as qualifiers and a type name: left; write its `constructor fn` by hand", self.slice(f.name.span)));
            }
            return;
        };
        let base = path.split('.').next().unwrap_or_default().to_string();
        if !self.declared.contains(&base) {
            self.note("foreign-head", at, format!("`fn {}` is a head of `{base}`, a type this file does not declare: constructors live in the declaring module, so no `constructor fn` is written", self.slice(f.name.span)));
            return;
        }
        let twins: Vec<u32> = self.heads.iter().filter(|(_, p, m)| *p == path && *m == method).map(|(s, _, _)| *s).collect();
        if twins.len() > 1 {
            if twins[0] != at {
                return;
            }
            let lines: Vec<String> = twins.iter().map(|s| line_of(self.view.text, *s as usize).to_string()).collect();
            self.note("head-same-name", at, format!("the heads at lines {} become `{path}.{method}`, and one path holds one constructor of a base name: left as heads; give all but one another name by hand", lines.join(", ")));
            return;
        }
        let text = self.view.text;
        let before = text[..f.name.span.start as usize].trim_end();
        if !before.ends_with("fn") {
            return;
        }
        let fn_at = before.len() - 2;
        self.push(fn_at as u32, f.name.span.end, format!("constructor fn {path}.{method}"), Kind::TypeHead);
    }

    /// Deletes a whole declaration: the comment block directly above it, its text, its line end.
    fn delete_item(&mut self, span: Span, kind: Kind) {
        let text = self.view.text;
        let mut start = text[..span.start as usize].rfind('\n').map_or(0, |i| i + 1);
        // the comment block directly above, with no blank line between
        loop {
            if start == 0 {
                break;
            }
            let prev_end = start - 1;
            let prev_start = text[..prev_end].rfind('\n').map_or(0, |i| i + 1);
            if text[prev_start..prev_end].trim_start().starts_with("//") {
                start = prev_start;
            } else {
                break;
            }
        }
        let mut end = span.end as usize;
        if let Some(i) = text[end..].find('\n') {
            end += i + 1;
        } else {
            end = text.len();
        }
        // one blank line goes with it when both neighbours are blank
        let blank_before = start == 0 || text[..start].ends_with("\n\n") || text[..start].is_empty();
        let blank_after = text[end..].starts_with('\n');
        if blank_before && blank_after {
            end += 1;
        }
        self.out.edits.push(Edit::replace(start, end, "", kind));
    }

    // ---- expressions and types ---------------------------------------------

    fn call(&mut self, callee: &Expr, args: &[Expr], named: &[NamedArg], span: Span) {
        let info = self.view.calls.get(&(span.start, span.end));
        let token = match callee {
            Expr::Ident(id) => Some(id.span),
            Expr::Field { field, .. } => Some(field.span),
            Expr::Scoped { name, .. } | Expr::EffectScoped { name, .. } => Some(name.span),
            _ => None,
        };
        if let Some(t) = token {
            self.tokens.insert((t.start, t.end));
        }
        match callee {
            Expr::Ident(id) => self.ctor_caller(id, info),
            Expr::Scoped { .. } => self.scoped(callee, true, info),
            Expr::EffectScoped { .. } => self.effect_scoped(callee, true, info),
            Expr::Field { field, .. } => {
                if let Some(callee) = info.and_then(|i| i.row.as_ref()).and_then(|r| r.ctor_callee()) {
                    self.note("ctor-method", field.span.start, format!("`x.{}(..)` is a dot call of a function that becomes `{callee}(x, ..)`: rewrite by hand", self.slice(field.span)));
                } else if let Some((new, kind)) = info.and_then(|i| self.rename_text(i, field.span)) {
                    if new.contains('.') {
                        self.note("alias-method", field.span.start, format!("`x.{}()` goes through an alias that becomes `{new}`; write `x.({new})()` by hand", self.slice(field.span)));
                    } else {
                        self.push(field.span.start, field.span.end, new, kind);
                    }
                }
            }
            _ => {}
        }
        let Some(t) = token else { return };
        let Some(info) = info else {
            if self.view.checks && self.view.renames && self.view.renamed_bases.contains(self.slice(t)) {
                self.note("unresolved-call", t.start, format!("a call of `{}` the checker did not resolve (inside a comptime body or a stamped template?): rename it by hand if it means a renamed std function", self.slice(t)));
            }
            return;
        };
        if matches!(info.name.as_str(), "new" | "empty" | "new_empty") && !info.module.starts_with("std.") {
            self.note("user-call-new", t.start, format!("a call of the flat `{}` declared in `{}`: it ranks beside std's constructors once they are bare candidates", info.name, info.module));
        }
        if let Expr::Ident(id) = callee {
            if let Some((new, kind)) = self.rename_text(info, id.span) {
                self.push(id.span.start, id.span.end, new, kind);
            }
        }
        if !self.view.renames {
            return;
        }
        if info.name == "range" && info.module == "std.core.range" {
            let params = param_count(&info.sig);
            if info.row.as_ref().is_some_and(|r| r.dropped()) && args.len() == 1 && named.is_empty() {
                self.out.edits.push(Edit::insert(args[0].span().start as usize, "0, ", Kind::RangeEnd));
            } else if params == 2 && args.len() == 2 && !ascending_literals(&args[0], &args[1]) {
                self.note("range-direction", t.start, "two-argument `range` counted down when start > end; with the default step it is empty (check the bounds)");
            }
        }
    }

    /// A call of `heap_of`, `deque_of` or `mut_deque_of` becomes the type-named call (`Heap(..)`, `Mut Deque(..)`); the arguments stay.
    fn ctor_caller(&mut self, id: &Ident, info: Option<&DeclInfo>) {
        if !self.view.renames {
            return;
        }
        let Some(row) = info.and_then(|i| i.row.as_ref()) else { return };
        let Some(callee) = row.ctor_callee() else { return };
        if self.slice(id.span) == row.old {
            self.push(id.span.start, id.span.end, callee, Kind::CtorCaller);
        } else {
            self.note("ctor-alias", id.span.start, format!("`{}` goes through an alias of `{}`: write `{callee}(..)` by hand", self.slice(id.span), row.old));
        }
    }

    /// The text a name token becomes when the table moves it, else its own.
    fn new_name(&self, info: Option<&DeclInfo>, sp: Span, written: &str) -> String {
        info.and_then(|i| self.rename_text(i, sp)).map(|(t, _)| t).unwrap_or_else(|| written.to_string())
    }

    /// The replacement for a caller's name token, when a table row changes it, and the kind of edit.
    fn rename_text(&self, info: &DeclInfo, sp: Span) -> Option<(String, Kind)> {
        let row = info.row.as_ref()?;
        if row.dropped() || !row.changes_callers_or_aliased() {
            return None;
        }
        let written = self.slice(sp);
        if !is_ident(written) {
            return None;
        }
        match row.kind {
            RowKind::Fn | RowKind::Effect if self.view.renames => {
                if written == row.old {
                    (row.new_base() != row.old).then(|| (row.new_base().to_string(), Kind::CallRename))
                } else if self.view.namespaces {
                    Some((row.new.clone(), Kind::CallRename))
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    fn scoped(&mut self, e: &Expr, in_call: bool, info: Option<&DeclInfo>) {
        let Expr::Scoped { base, name, module, .. } = e else { return };
        if self.handled.contains(&name.span.start) {
            return;
        }
        let (Some(first), Some(last)) = (module.first(), module.last()) else { return };
        if first.span.start < name.span.start || self.slice(first.span).starts_with('[') {
            return;
        }
        self.handled.insert(name.span.start);
        let module_text = module.iter().map(|m| m.name.as_str()).collect::<Vec<_>>().join("/");
        if let Some(callee) = info.and_then(|i| i.row.as_ref()).and_then(|r| r.ctor_callee()) {
            match base {
                None if self.view.renames => self.push(name.span.start, last.span.end, callee, Kind::CtorCaller),
                _ => self.note("ctor-scoped", name.span.start, format!("`{}@{module_text}` becomes the type-named call `{callee}(..)`: rewrite by hand", name.name)),
            }
            return;
        }
        let new = self.new_name(info, name.span, &name.name);
        match base {
            None => self.push(name.span.start, last.span.end, format!("{module_text}/{new}"), Kind::ModuleSelector),
            Some(_) if in_call => self.push(name.span.start, last.span.end, format!("({module_text}/{new})"), Kind::ModuleSelector),
            Some(_) => self.note("receiver-value", name.span.start, format!("`x.{}@{}` used as a value, not called: the parenthesized receiver form needs a call", name.name, module_text)),
        }
    }

    fn effect_scoped(&mut self, e: &Expr, in_call: bool, info: Option<&DeclInfo>) {
        let Expr::EffectScoped { base, name, effect, .. } = e else { return };
        if self.handled.contains(&name.span.start) {
            return;
        }
        if effect.span.start < name.span.start {
            return;
        }
        self.handled.insert(name.span.start);
        let new = self.new_name(info, name.span, &name.name);
        match base {
            None => self.push(name.span.start, effect.span.end, format!("{}.{new}", effect.name), Kind::TypeSelector),
            Some(_) if in_call => self.push(name.span.start, effect.span.end, format!("({}.{new})", effect.name), Kind::TypeSelector),
            Some(_) => self.note("receiver-value", name.span.start, format!("`x.{}@{}` used as a value, not called: the parenthesized receiver form needs a call", name.name, effect.name)),
        }
    }

    fn type_ref(&mut self, t: &TypeRef) {
        let Some(at) = &t.at else { return };
        if at.span.start < t.name.span.start || self.slice(at.span).starts_with('[') {
            return;
        }
        let text = self.view.text;
        let Some(sign) = text[t.name.span.end as usize..at.span.start as usize].rfind('@').map(|i| i + t.name.span.end as usize) else { return };
        let target = self.slice(at.span);
        if target.starts_with(|c: char| c.is_uppercase()) {
            let new = self.new_name(self.view.decls.get(&(t.name.span.start, t.name.span.end)), t.name.span, &t.name.name);
            self.push(t.name.span.start, t.name.span.end, format!("{target}.{new}"), Kind::TypeSelector);
        } else {
            let module = target.replace('.', "/");
            self.push(t.name.span.start, t.name.span.end, format!("{module}/{}", t.name.name), Kind::ModuleType);
        }
        self.out.edits.push(Edit::replace(sign, at.span.end as usize, "", if target.starts_with(|c: char| c.is_uppercase()) { Kind::TypeSelector } else { Kind::ModuleType }));
    }

    fn replyto(&mut self, member: &Ident, module: &[Ident]) {
        let (Some(first), Some(last)) = (module.first(), module.last()) else { return };
        if first.span.start < member.span.start || self.slice(first.span).starts_with('[') {
            return;
        }
        let m = module.iter().map(|m| m.name.as_str()).collect::<Vec<_>>().join("/");
        self.push(member.span.start, last.span.end, format!("{m}/{}", member.name), Kind::ReplyTo);
    }

    /// Names of renamed functions used as values (passed by name), which no call rule saw.
    fn post_renames(&mut self) {
        if !self.view.renames && !self.view.ctors {
            return;
        }
        let mut spans: Vec<(u32, u32)> = self.view.decls.iter().filter(|(_, d)| d.row.is_some()).map(|(k, _)| *k).collect();
        spans.sort_unstable();
        for (start, end) in spans {
            if self.head_spans.contains(&(start, end)) || self.tokens.contains(&(start, end)) {
                continue;
            }
            if self.out.edits.iter().any(|e| e.start <= start as usize && end as usize <= e.end && e.start != e.end) {
                continue;
            }
            let sp = Span { start, end, ..Span::default() };
            let info = &self.view.decls[&(start, end)];
            if let Some(callee) = info.row.as_ref().and_then(|r| r.ctor_callee()) {
                self.note("ctor-value", start, format!("`{}` used as a value: a constructor is not a value, rewrite it by hand (`{callee}(..)` in a lambda)", self.slice(sp)));
                continue;
            }
            if let Some((new, kind)) = self.rename_text(info, sp) {
                self.push(start, end, new, kind);
            }
        }
    }
}

fn param_count(sig: &str) -> usize {
    let inner = sig.strip_prefix('(').and_then(|s| s.split(')').next()).unwrap_or("");
    if inner.trim().is_empty() {
        0
    } else {
        let mut depth = 0i32;
        let mut n = 1;
        for c in inner.chars() {
            match c {
                '(' | '<' | '[' => depth += 1,
                ')' | '>' | ']' => depth -= 1,
                ',' if depth == 0 => n += 1,
                _ => {}
            }
        }
        n
    }
}

/// The table row of a function declaration: the row of its module that names its line and name.
pub fn find_row(text: &str, rows: &[Row], f: &FnDecl) -> Option<Row> {
    if f.name.name.contains('.') {
        return None;
    }
    let line = line_of(text, f.name.span.start as usize);
    rows.iter().find(|r| matches!(r.kind, RowKind::Fn | RowKind::Effect | RowKind::CtorFn) && r.line == line && r.old == f.name.name).cloned()
}

/// Every function declaration `items` hold, however nested.
pub fn all_fns<'a>(items: &'a [Item], out: &mut Vec<&'a FnDecl>) {
    for it in items {
        match it {
            Item::Fn(d) => out.push(d),
            Item::Effect(e) => out.extend(e.fns.iter()),
            Item::Handler(h) => out.extend(h.fns.iter().chain(h.init.iter())),
            Item::Qualifier(q) => out.extend(q.fns.iter()),
            Item::Fns(g) => out.extend(g.fns.iter()),
            Item::Struct(s) => out.extend(s.fns.iter()),
            Item::Type(t) => out.extend(t.fns.iter()),
            Item::Namespace(n) => all_fns(&n.items, out),
            _ => {}
        }
    }
}

/// Every declaration of `module` with a table row, by its name token.
pub fn head_rows(text: &str, module: &Module, rows: &[Row]) -> Vec<((u32, u32), Row)> {
    let mut fns = Vec::new();
    all_fns(&module.items, &mut fns);
    fns.into_iter().filter_map(|f| find_row(text, rows, f).map(|r| ((f.name.span.start, f.name.span.end), r))).collect()
}

fn ascending_literals(a: &Expr, b: &Expr) -> bool {
    match (a, b) {
        (Expr::Int { value: x, .. }, Expr::Int { value: y, .. }) => x < y,
        _ => false,
    }
}

impl<'v, 'o> MutVisitor for Pass<'v, 'o> {
    fn visit_expr(&mut self, e: &mut Expr) {
        match e {
            Expr::Call { callee, args, named, span, .. } => self.call(callee, args, named, *span),
            Expr::Scoped { name, .. } => {
                let info = self.view.decls.get(&(name.span.start, name.span.end));
                self.scoped(e, false, info)
            }
            Expr::EffectScoped { name, .. } => {
                let info = self.view.decls.get(&(name.span.start, name.span.end));
                self.effect_scoped(e, false, info)
            }
            Expr::ReplyTo { member, module: Some(m), .. } => self.replyto(member, m),
            _ => {}
        }
    }

    fn visit_type_ref(&mut self, t: &mut TypeRef) {
        self.type_ref(t);
    }
}
