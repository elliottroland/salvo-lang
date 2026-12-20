//! The `members` group: functions and refinements leave the bodies of types (decision 14).
//!
//! A struct, a named union, an opaque type and a qualifier hold no member bodies: every `fn` and `refn`
//! about the type is top level. For each container the members are cut out of the body, together with the
//! doc comment above them, and written right after the declaration (the same file, so a refinement's trust
//! rule holds and the reading order is kept): `fn f(..)` becomes `fn T.f(..)`, with the type's `export`
//! written on the moved head and the type's generics the member mentions written as its own; a `refn` keeps
//! its name and gets the generics too. An emptied body is dropped. A `namespace X { .. }` block beside a
//! same-named type is dissolved in place into `fn X.f`.
//!
//! The edits are against the original text, as every rule's are. Edits another group made inside a moved
//! member are carried to its new place.

use std::collections::{BTreeMap, HashSet};

use salvo_syntax::ast::*;
use salvo_syntax::lexer::lex;
use salvo_syntax::token::TokenKind;
use salvo_syntax::Span;

use crate::edit::{apply, Edit, Kind};
use crate::syntax::{Note, Out, View};

/// Words that may stand before `fn` on a member's first line.
const MODIFIERS: &[&str] = &["export", "platform", "intrinsic", "iter", "comptime", "constructor", "send", "threadsafe", "noremote"];

/// What a body belongs to, for the notes and the counts.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Body {
    Struct,
    Union,
    Opaque,
    Qualifier,
}

impl Body {
    fn moved(self) -> &'static str {
        match self {
            Body::Struct => "moved-struct",
            Body::Union => "moved-union",
            Body::Opaque => "moved-opaque",
            Body::Qualifier => "moved-qualifier",
        }
    }
}

/// One member to move: a function or a refinement.
struct Member<'a> {
    start: u32,
    end: u32,
    name: &'a Ident,
    generics: Vec<String>,
    is_fn: bool,
    /// The parameter types as written, whitespace removed: two members of one dotted name and one of these are duplicates.
    sig: String,
    /// A type-named head (`fn Mut Pool`) or a name that is already dotted: not a body fn this rule knows.
    odd: bool,
    /// The `by` clause of a stamped member: where its path ends, and whether it names the module only (`by auto`,
    /// `by tag/`), which a dotted head would have stamp `T.f`, so the stamped function is named (`by auto/f`).
    by: By,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum By {
    None,
    /// The clause names a comptime fn or a module's function outright: it moves as written.
    Explicit,
    /// The clause names the module `auto`-style, leaving the stamped function to the declared name: the name is added.
    Module(usize),
    /// A bare name that may be a comptime fn or a module: only the checker could say.
    Unknown,
}

struct Text<'a> {
    text: &'a str,
    tokens: Vec<(TokenKind, u32, u32)>,
}

impl<'a> Text<'a> {
    fn new(text: &'a str) -> Text<'a> {
        let tokens = lex(text).tokens.into_iter().map(|t| (t.kind, t.span.start, t.span.end)).collect();
        Text { text, tokens }
    }

    fn line_start(&self, at: usize) -> usize {
        self.text[..at.min(self.text.len())].rfind('\n').map_or(0, |i| i + 1)
    }

    /// The offset of the line break ending the line `at` is on (the text's length for the last line).
    fn line_end(&self, at: usize) -> usize {
        self.text[at.min(self.text.len())..].find('\n').map_or(self.text.len(), |i| at + i)
    }

    fn indent_at(&self, at: usize) -> &'a str {
        let ls = self.line_start(at);
        let line = &self.text[ls..self.line_end(ls)];
        &line[..line.len() - line.trim_start().len()]
    }

    fn is_blank_line(&self, ls: usize) -> bool {
        self.text[ls..self.line_end(ls)].trim().is_empty()
    }

    /// The start of the previous line, if there is one.
    fn prev_line(&self, ls: usize) -> Option<usize> {
        (ls > 0).then(|| self.line_start(ls - 1))
    }

    /// The first offset of the `//` comment block directly above the line at `ls`, or `ls`.
    fn docs_start(&self, mut ls: usize) -> usize {
        while let Some(p) = self.prev_line(ls) {
            if self.text[p..self.line_end(p)].trim_start().starts_with("//") {
                ls = p;
            } else {
                break;
            }
        }
        ls
    }

    /// The `{` and the `}` of the body a declaration ends with, when its span ends in a `}`.
    fn braces(&self, span: Span) -> Option<(u32, u32)> {
        let last = self.tokens.iter().rposition(|(_, _, e)| *e <= span.end)?;
        if self.tokens[last].0 != TokenKind::RBrace || self.tokens[last].2 != span.end {
            return None;
        }
        let mut depth = 0i32;
        for i in (0..=last).rev() {
            match self.tokens[i].0 {
                TokenKind::RBrace => depth += 1,
                TokenKind::LBrace => {
                    depth -= 1;
                    if depth == 0 {
                        return Some((self.tokens[i].1, self.tokens[last].1));
                    }
                }
                _ => {}
            }
        }
        None
    }

    /// The end of the last token before `at`.
    fn token_end_before(&self, at: u32) -> u32 {
        self.tokens.iter().rev().find(|(_, _, e)| *e <= at).map_or(0, |(_, _, e)| *e)
    }

    fn mentions(&self, name: &str, from: u32, to: u32) -> bool {
        self.tokens.iter().any(|(k, s, e)| *s >= from && *e <= to && matches!(k, TokenKind::Ident(n) if n == name))
    }
}

/// The text of one generic parameter as written (`T`, `T canbe linear`, `K !canbe Mut`, `[E]`).
fn param_text(text: &str, id: &Ident) -> String {
    let (s, mut e) = (id.span.start as usize, id.span.end as usize);
    let mut depth = 0i32;
    for (i, c) in text[e..].char_indices() {
        match c {
            '(' | '[' | '<' => depth += 1,
            ')' | ']' | '>' => {
                depth -= 1;
                if depth < 0 {
                    break;
                }
            }
            ',' if depth == 0 => break,
            _ => {}
        }
        e = id.span.end as usize + i + c.len_utf8();
    }
    let body = text[s..e].trim_end().to_string();
    if text[..s].ends_with("...") {
        return format!("...{body}");
    }
    if s > 0 && text.as_bytes()[s - 1] == b'[' {
        format!("[{body}]")
    } else {
        body
    }
}

fn norm(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

fn members_of<'a>(view: &View, fns: &'a [FnDecl], refns: &'a [RefnDecl], skip_qualifies: bool) -> Vec<Member<'a>> {
    let mut out = Vec::new();
    for f in fns.iter().filter(|f| !(skip_qualifies && f.name.name == "qualifies")) {
        let sig = f.params.iter().map(|p| norm(&view.text[p.ty.span().start as usize..p.ty.span().end as usize])).collect::<Vec<_>>().join(",");
        let odd = f.name.name.contains('.') || f.type_name.is_some();
        let generics = f.generics.iter().chain(&f.effect_generics).map(|g| g.name.clone()).collect();
        let by = match &f.by {
            None => By::None,
            Some(b) => {
                let written = view.text[b.span.start as usize..b.span.end as usize].trim();
                let body = written.strip_prefix("by").map_or(written, str::trim);
                if body == "auto" {
                    By::Module(b.span.end as usize)
                } else if body.ends_with('/') {
                    By::Module(b.span.end as usize)
                } else if body.contains('/') || body.contains('@') || body.contains('.') {
                    By::Explicit
                } else {
                    By::Unknown
                }
            }
        };
        out.push(Member { start: f.span.start, end: f.span.end, name: &f.name, generics, is_fn: true, sig, odd, by });
    }
    for r in refns {
        let sig = r.params.iter().map(|p| norm(&view.text[p.ty.span().start as usize..p.ty.span().end as usize])).collect::<Vec<_>>().join(",");
        let generics = r.generics.iter().map(|g| g.name.clone()).collect();
        out.push(Member { start: r.span.start, end: r.span.end, name: &r.name, generics, is_fn: false, sig, odd: false, by: By::None });
    }
    out.sort_by_key(|m| m.start);
    out
}

struct Pass<'v, 'o> {
    view: &'v View<'v>,
    t: Text<'v>,
    out: &'o mut Out,
    /// The edits other groups made, which a moved member takes along.
    foreign: Vec<Edit>,
    /// The foreign edits a move absorbed.
    taken: HashSet<usize>,
    edits: Vec<Edit>,
}

/// Runs the group over `module`. Edits already in `out` (other groups') that fall inside a moved member
/// move with it.
pub fn rewrite(view: &View, module: &Module, out: &mut Out) {
    if !view.groups.members {
        return;
    }
    let foreign = std::mem::take(&mut out.edits);
    let mut pass = Pass { view, t: Text::new(view.text), out, foreign, taken: HashSet::new(), edits: Vec::new() };
    pass.items(&module.items);
    let Pass { foreign, taken, edits, out, .. } = pass;
    out.edits = foreign.into_iter().enumerate().filter(|(i, _)| !taken.contains(i)).map(|(_, e)| e).collect();
    out.edits.extend(edits);
}

impl<'v, 'o> Pass<'v, 'o> {
    fn note(&mut self, kind: &'static str, at: u32, msg: impl Into<String>) {
        self.out.notes.push(Note { kind, offset: at as usize, msg: msg.into() });
    }

    fn items(&mut self, items: &[Item]) {
        let blocks: HashSet<&str> = items.iter().filter_map(|i| if let Item::Namespace(n) = i { Some(n.name.name.as_str()) } else { None }).collect();
        // the dotted heads already at this level, by name and signature
        let mut taken: HashSet<(String, String)> = HashSet::new();
        for it in items {
            if let Item::Fn(f) = it {
                if f.name.name.contains('.') {
                    let sig = f.params.iter().map(|p| norm(&self.view.text[p.ty.span().start as usize..p.ty.span().end as usize])).collect::<Vec<_>>().join(",");
                    taken.insert((f.name.name.clone(), sig));
                }
            }
        }
        let type_names: HashSet<String> = items.iter().filter_map(declared_name).collect();
        for it in items {
            match it {
                Item::Struct(s) => {
                    let m = members_of(self.view, &s.fns, &s.refns, false);
                    let g: Vec<&Ident> = s.generics.iter().collect();
                    self.container(Body::Struct, &s.name, s.exported, &g, s.span, m, &blocks, &mut taken);
                }
                Item::Type(t) => {
                    let m = members_of(self.view, &t.fns, &t.refns, false);
                    let g: Vec<&Ident> = t.generics.iter().collect();
                    let body = if t.alias.is_some() { Body::Union } else { Body::Opaque };
                    self.container(body, &t.name, t.exported, &g, t.span, m, &blocks, &mut taken);
                }
                Item::Qualifier(q) => {
                    let m = members_of(self.view, &q.fns, &q.refns, true);
                    let g: Vec<&Ident> = q.generics.iter().collect();
                    self.container(Body::Qualifier, &q.name, q.exported, &g, q.span, m, &blocks, &mut taken);
                }
                Item::Namespace(n) => {
                    self.block(n, &type_names);
                    self.items(&n.items);
                }
                _ => {}
            }
        }
    }

    fn unchecked(&self) -> bool {
        !self.view.checks && !self.view.fragment && std::env::var_os("NAMING_MIGRATE_UNCHECKED_MEMBERS").is_none()
    }

    #[allow(clippy::too_many_arguments)]
    fn container(&mut self, body: Body, name: &Ident, exported: bool, generics: &[&Ident], span: Span, members: Vec<Member>, blocks: &HashSet<&str>, taken: &mut HashSet<(String, String)>) {
        if members.is_empty() {
            return;
        }
        if self.unchecked() {
            self.note("member-unchecked", name.span.start, format!("`{}` has {} body member(s) and its file does not check: left", name.name, members.len()));
            return;
        }
        let owner = name.name.clone();
        if blocks.contains(owner.as_str()) {
            self.note("member-block-name", name.span.start, format!("`{owner}` is also a namespace block: its members would head `{owner}.f`, which names a block; left (once the block is gone, a second run moves them)"));
            return;
        }
        let Some((open, close)) = self.t.braces(span) else {
            self.note("member-no-body", name.span.start, format!("`{owner}`: no body found to take its members from; left"));
            return;
        };
        // which members move
        let mut moving: Vec<&Member> = Vec::new();
        for m in &members {
            if m.odd {
                self.note("member-odd-head", m.name.span.start, format!("`{}` in the body of `{owner}` has a head this tool does not rewrite; left", m.name.name));
                continue;
            }
            if self.member_start(m.start).is_none() {
                self.note("member-inline", m.name.span.start, format!("`{}` in the body of `{owner}` shares its line with the declaration: left", m.name.name));
                continue;
            }
            if m.by == By::Unknown {
                self.note("member-by", m.name.span.start, format!("`fn {}` in the body of `{owner}` stamps from a bare name that may be a comptime fn or a module: write `by module/{}` or `by fn_name` by hand; left", m.name.name, m.name.name));
                continue;
            }
            if m.is_fn {
                let key = (format!("{owner}.{}", m.name.name), m.sig.clone());
                if !taken.insert(key) {
                    self.note("member-duplicate", m.name.span.start, format!("`fn {owner}.{}` would duplicate a function of that head and signature; left in the body", m.name.name));
                    continue;
                }
            }
            moving.push(m);
        }
        if moving.is_empty() {
            return;
        }
        let gtexts: Vec<(String, String)> = generics.iter().map(|g| (g.name.clone(), param_text(self.view.text, g))).collect();
        let container_indent = self.t.indent_at(span.start as usize).to_string();
        let mut removals: Vec<(usize, usize)> = Vec::new();
        let mut moved: Vec<String> = Vec::new();
        for m in &moving {
            let Some((a, b, text)) = self.cut(m, &owner, exported, &gtexts, &container_indent) else {
                self.note("member-edit-overlap", m.name.span.start, format!("`{}` in the body of `{owner}` could not be moved: its edits overlap; left", m.name.name));
                continue;
            };
            let what = if m.is_fn { format!("fn {owner}.{}", m.name.name) } else { format!("refn {} (of {owner})", m.name.name) };
            self.note(body.moved(), m.name.span.start, format!("{what} out of the body"));
            removals.push((a, b));
            moved.push(text);
        }
        if removals.is_empty() {
            return;
        }
        // a blank line two neighbours both claimed goes with the first
        self.settle_blank_lines(&mut removals);
        // is the body empty afterwards?
        let mut rest = String::new();
        let mut at = open as usize + 1;
        let mut sorted = removals.clone();
        sorted.sort();
        for (a, b) in &sorted {
            if *a >= at {
                rest.push_str(&self.view.text[at..*a]);
            }
            at = at.max(*b);
        }
        rest.push_str(&self.view.text[at.min(close as usize)..close as usize]);
        let drop_body = rest.trim().is_empty();
        for (i, (a, b)) in removals.iter().enumerate() {
            let (mut a, mut b) = (*a, *b);
            // a struct keeps its braces (`struct Unit {}`); the other bodies are dropped with them
            let (from, to) = if body == Body::Struct { (open as usize + 1, close as usize) } else { (self.t.token_end_before(open) as usize, close as usize + 1) };
            if drop_body && i == 0 {
                a = from;
            }
            if drop_body && i + 1 == removals.len() {
                b = to;
            }
            self.edits.push(Edit::replace(a, b, "", Kind::BodyMemberOut));
        }
        // insertion after the declaration (and a comment trailing its last line)
        let end = span.end as usize;
        let le = self.t.line_end(end);
        let tail = self.view.text[end..le].trim();
        let ins = if tail.is_empty() || tail.starts_with("//") { le } else { end };
        let mut text = String::new();
        for m in moved {
            text.push_str("\n\n");
            text.push_str(&m);
        }
        self.edits.push(Edit::insert(ins, text, Kind::BodyMemberIn));
    }

    /// Members cut out of a body leave no stray blank lines: the lines of a run of members (or of members only blank lines
    /// part) are removed with the blank lines before them when what follows is a blank line or the body's end, and with the
    /// blank line after them when they began the body.
    fn settle_blank_lines(&self, removals: &mut Vec<(usize, usize)>) {
        let t = &self.t;
        let text = self.view.text;
        removals.sort();
        let mut i = 0;
        while i < removals.len() {
            // the run: ranges with only blank lines between them
            let mut j = i;
            while j + 1 < removals.len() && text[removals[j].1..removals[j + 1].0].trim().is_empty() {
                j += 1;
            }
            let (run_a, run_b) = (removals[i].0, removals[j].1);
            let whole = text[..run_a].ends_with('\n') || run_a == 0;
            let (mut a, mut b) = (run_a, run_b);
            if whole && run_b <= text.len() {
                let next_blank = b < text.len() && t.is_blank_line(b);
                let next_close = b >= text.len() || text[b..t.line_end(b)].trim_start().starts_with('}');
                if let Some(p) = t.prev_line(run_a) {
                    if t.is_blank_line(p) {
                        if next_blank || next_close {
                            let mut q = p;
                            while let Some(pp) = t.prev_line(q) {
                                if t.is_blank_line(pp) {
                                    q = pp;
                                } else {
                                    break;
                                }
                            }
                            a = q;
                        }
                    } else if text[p..t.line_end(p)].trim_end().ends_with('{') && next_blank {
                        b = (t.line_end(b) + 1).min(text.len());
                    }
                }
            }
            // chain the members of the run so the blank lines between them go too
            let n = j - i + 1;
            let cores: Vec<(usize, usize)> = removals[i..=j].to_vec();
            for k in 0..n {
                let from = if k == 0 { a } else { cores[k - 1].1 };
                let to = if k + 1 == n { b } else { cores[k].1 };
                removals[i + k] = (from, to);
            }
            i = j + 1;
        }
    }

    /// The start of a member's modifiers (`export iter fn f`), or `None` when something other than modifiers precedes it
    /// on its line (`type U = A | B { fn f(..) .. }`): such a member shares its line with the container and is not cut.
    fn member_start(&self, start: u32) -> Option<usize> {
        let s = start as usize;
        let ls = self.t.line_start(s);
        let before = &self.view.text[ls..s];
        if before.trim().is_empty() {
            return Some(s);
        }
        before.split_whitespace().all(|w| MODIFIERS.contains(&w)).then(|| ls + (before.len() - before.trim_start().len()))
    }

    /// Cuts one member out: the range to remove and the text to write after the type.
    fn cut(&mut self, m: &Member, owner: &str, exported: bool, gtexts: &[(String, String)], container_indent: &str) -> Option<(usize, usize, String)> {
        let t = &self.t;
        let text = self.view.text;
        // the member's first token: modifiers before `fn` on its line belong to it
        let s = self.member_start(m.start)?;
        let member_ls = t.line_start(s);
        let docs = t.docs_start(member_ls);
        let indent = t.indent_at(s).to_string();
        let mut e = m.end as usize;
        let le = t.line_end(e);
        let tail = text[e..le].trim();
        let whole_line = tail.is_empty() || tail.starts_with("//");
        if whole_line {
            e = le;
        }
        // the lines to remove (the blank lines around a run of them are the container's to settle)
        let (a, b) = (docs, if whole_line { (le + 1).min(text.len()) } else { e });
        // local edits, in original offsets
        let mut local: Vec<Edit> = Vec::new();
        let name = m.name.span;
        if m.is_fn {
            local.push(Edit::insert(name.start as usize, format!("{owner}."), Kind::BodyMemberIn));
        }
        // a refinement's generics are names only (`canbe` is a function's, a struct's and a qualifier's)
        let carried: Vec<&str> = gtexts
            .iter()
            .filter(|(n, _)| !m.generics.contains(n) && t.mentions(n, m.start, m.end))
            .map(|(n, p)| if m.is_fn { p.as_str() } else { n.as_str() })
            .collect();
        if !carried.is_empty() {
            let after = name.end as usize;
            if text[after..].starts_with('<') {
                local.push(Edit::insert(after + 1, format!("{}, ", carried.join(", ")), Kind::BodyMemberIn));
            } else {
                local.push(Edit::insert(after, format!("<{}>", carried.join(", ")), Kind::BodyMemberIn));
            }
        }
        if let By::Module(at) = m.by {
            local.push(Edit::insert(at, format!("/{}", m.name.name), Kind::BodyMemberIn));
        }
        if exported && m.is_fn && !text[s..].starts_with("export ") {
            local.push(Edit::insert(s, "export ", Kind::BodyMemberIn));
        }
        // other groups' edits inside the member go along
        let mut absorbed: Vec<usize> = Vec::new();
        for (i, f) in self.foreign.iter().enumerate() {
            if f.start >= docs && f.end <= e && !self.taken.contains(&i) {
                absorbed.push(i);
                // `by auto` moved as `by auto/f` already names its module: the mark is not added twice
                if matches!(m.by, By::Module(at) if f.kind == Kind::ModuleMark && f.start == at) {
                    continue;
                }
                local.push(f.clone());
            }
        }
        let rel: Vec<Edit> = local.iter().map(|x| Edit { start: x.start - docs, end: x.end - docs, ..x.clone() }).collect();
        let slice = &text[docs..e];
        let rewritten = apply(slice, &rel).ok()?;
        self.taken.extend(absorbed);
        // re-indent: the member's own indent out, the container's in
        let mut out = String::new();
        for (i, line) in rewritten.split('\n').enumerate() {
            if i > 0 {
                out.push('\n');
            }
            let body = line.strip_prefix(indent.as_str()).unwrap_or(line);
            if !body.trim().is_empty() {
                out.push_str(container_indent);
            }
            out.push_str(body);
        }
        Some((a, b, out))
    }

    /// A `namespace X { .. }` block beside a type, effect or qualifier of the same name: its functions are
    /// `fn X.f` at the block's own place.
    fn block(&mut self, n: &NamespaceDecl, type_names: &HashSet<String>) {
        if !type_names.contains(&n.name.name) {
            return;
        }
        // The shape is refused by `name-kind:block`, so the file it is in does not check: the rewrite does not wait for it to.
        // A program that annotates the refusal is a test of it: it is left.
        if self.view.text.contains("error[name-kind:block]") {
            self.note("block-expected", n.name.span.start, format!("`namespace {}` beside the type `{}` is a case of `name-kind:block` this program expects: left", n.name.name, n.name.name));
            return;
        }
        if n.terminal {
            self.note("block-terminal", n.name.span.start, format!("`namespace {}` beside the type `{}` is the terminal form: left", n.name.name, n.name.name));
            return;
        }
        if !n.items.iter().all(|i| matches!(i, Item::Fn(_))) {
            self.note("block-with-types", n.name.span.start, format!("`namespace {}` beside the type `{}` holds more than functions: rename the block or the type by hand", n.name.name, n.name.name));
            return;
        }
        let Some((open, close)) = self.t.braces(n.span) else { return };
        let text = self.view.text;
        let owner = &n.name.name;
        let mut local: Vec<Edit> = Vec::new();
        for it in &n.items {
            let Item::Fn(f) = it else { continue };
            if f.type_name.is_some() {
                self.note("block-odd-head", f.name.span.start, format!("`{}` in `namespace {owner}` has a head this tool does not rewrite; the block is left", f.name.name));
                return;
            }
            let Some(at) = self.member_start(f.span.start) else {
                self.note("block-inline", f.name.span.start, format!("`{}` in `namespace {owner}` shares its line with other code; the block is left", f.name.name));
                return;
            };
            local.push(Edit::insert(f.name.span.start as usize, format!("{owner}."), Kind::BlockMember));
            let modifiers = &text[at..f.span.start as usize];
            if n.exported && !modifiers.split_whitespace().any(|w| w == "export") {
                local.push(Edit::insert(at, "export ", Kind::BlockMember));
            }
        }
        let (from, to) = (open as usize + 1, close as usize);
        let mut absorbed = Vec::new();
        for (i, f) in self.foreign.iter().enumerate() {
            if f.start >= from && f.end <= to && !self.taken.contains(&i) {
                absorbed.push(i);
                local.push(f.clone());
            }
        }
        let rel: Vec<Edit> = local.iter().map(|x| Edit { start: x.start - from, end: x.end - from, ..x.clone() }).collect();
        let Ok(inner) = apply(&text[from..to], &rel) else { return };
        let inner = inner.trim_matches(|c| c == '\n' || c == '\r').trim_end().to_string();
        let block_indent = self.t.indent_at(n.span.start as usize).to_string();
        let first = inner.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
        let inner_indent = &first[..first.len() - first.trim_start().len()];
        let mut out = String::new();
        for (i, line) in inner.split('\n').enumerate() {
            if i > 0 {
                out.push('\n');
            }
            let body = line.strip_prefix(inner_indent).unwrap_or(line);
            if !body.trim().is_empty() {
                out.push_str(&block_indent);
            }
            out.push_str(body);
        }
        // the block's own first token is `namespace` or `export namespace`
        // the block's doc comment stays above the functions it described
        let start = self.t.line_start(n.span.start as usize);
        if self.t.docs_start(start) < start {
            self.note("block-docs-kept", n.name.span.start, format!("the doc comment of `namespace {}` now stands above its first function: reword it by hand if it names the block", n.name.name));
        }
        self.edits.push(Edit::replace(start, close as usize + 1, format!("{block_indent}{}", out.trim_start()), Kind::BlockMember));
        self.taken.extend(absorbed);
        self.note("moved-block", n.name.span.start, format!("`namespace {owner}` beside the type `{owner}`: {} function(s) now `fn {owner}.f`", n.items.len()));
    }
}

fn declared_name(item: &Item) -> Option<String> {
    match item {
        Item::Struct(s) => Some(s.name.name.clone()),
        Item::Type(t) => Some(t.name.name.clone()),
        Item::Qualifier(q) => Some(q.name.name.clone()),
        Item::Effect(e) => Some(e.name.name.clone()),
        _ => None,
    }
}

/// Counts of notes by kind, for tests.
#[allow(dead_code)]
pub fn note_counts(out: &Out) -> BTreeMap<&'static str, usize> {
    let mut m = BTreeMap::new();
    for n in &out.notes {
        *m.entry(n.kind).or_insert(0) += 1;
    }
    m
}
