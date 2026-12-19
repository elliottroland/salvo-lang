//! Recursive-descent parser for Salvo.
//!
//! Design notes:
//! * Salvo has no statement terminators; statements end at newlines. Tokens
//!   carry a `newline_before` flag; inside parentheses/brackets
//!   (`group_depth > 0`) a newline is nothing, and outside them only a
//!   flattening operator (`|>`, `?>`, `?:`, a postfix `.`/`replyto`), or a
//!   `||`/`&&`, may begin a continuation line [expr-wrap]; the tighter
//!   operators neither begin nor end one.
//! * Struct literals (`Person { ... }`) are ambiguous with blocks in
//!   condition position (`if x is Person { ... }`), so struct-literal
//!   speculation is disabled while parsing conditions (`no_struct`)
//!   [expr-cond-bool].
//! * Type names and qualifiers are uppercase by convention; `is` checks use
//!   this to distinguish the checked type from an optional binding
//!   (`if x is Str s`) [is-binding].

use std::collections::HashMap;

use crate::ast::*;
use crate::diag::Diagnostic;
use crate::lexer;
use crate::lexer::Comment;
use crate::messages;
use crate::span::Span;
use crate::token::{StrPart, Token, TokenKind};

/// [stmt-line] A statement or declaration begun on the line of what was read
/// before it, at its first token.
enum Joined {
    /// After another statement or declaration.
    Line(Span),
    /// The first statement of a terminal `...` body, on the head's line,
    /// with the text around the head's `...` where it is on one line.
    Terminal(Span, Option<Braces>),
}

/// [stmt-line] The longest braces form a `stmt-line:after-terminal` message
/// shows; a longer one is the generic `{ … }`.
const BRACES_FORM_WIDTH: usize = 100;

/// [stmt-line] A terminal `...` head's statement around its `...`: the text
/// before it, the text after it, and where its body's first statement
/// begins.
struct Braces {
    head: String,
    tail: String,
    first: u32,
}

pub struct Parser<'s> {
    source: &'s str,
    tokens: Vec<Token>,
    pos: usize,
    diagnostics: Vec<Diagnostic>,
    /// [diag-parse-scope] The declarations recovery skipped (`Module::dropped`).
    dropped: Vec<DroppedItem>,
    /// Own-line `//` comments by the line they sit on [doc-comment],
    /// used to attach the run above a declaration as its docs.
    comments: HashMap<u32, String>,
    /// [fmt-comments] Every comment, as the lexer found it: what is not
    /// docs becomes the module's trivia.
    all_comments: Vec<Comment>,
    /// [fmt-comments] The lines whose comments a declaration (or the
    /// module) took as its docs: no trivia of the file.
    doc_lines: std::cell::RefCell<std::collections::HashSet<u32>>,
    /// Byte offset of the start of each line, for offset -> line lookup.
    line_starts: Vec<u32>,
    /// [implicit-with] Entries a **plural** `with` subject desugared to
    /// (one entry per subject), taken by the clause loop after the entry
    /// that produced them.
    pending_deductions: Vec<Deduction>,
    /// Depth of explicit grouping (parens/brackets); newlines are ignored
    /// inside groups.
    group_depth: u32,
    /// [type-array] How many `namespace` bodies enclose the item being
    /// parsed: a member is always named through its namespace (`Json.Array`),
    /// so it may take a name a bare type cannot.
    namespace_depth: u32,
    /// When true, do not speculate struct literals / trailing braces
    /// (condition position).
    no_struct: bool,
    /// [comptime-inline] Inside a `compfn` body: the comptime syntax (`inline`,
    /// `refuse`, `v.[field]`, `[field]:`, `T.fields`, `[field.type]` in a type
    /// position) is legal. Anywhere else each form is a parse error naming the
    /// scope it belongs to.
    in_compfn: bool,
    /// [comptime-pattern] Inside the type after a comptime `is`: `*` is a
    /// wildcard type there, and nowhere else.
    in_comp_pattern: bool,
    /// [union-row] Set by a declaration that may take a row parameter
    /// (`type`, `effect`, `fn`) just before it reads its generics; the list
    /// reads and clears it, and any other `...E` in a list is refused.
    row_ok: bool,
    /// [fn-dotted-head] Set while a body that is not a namespace holds the
    /// fns being parsed (a type, a qualifier, an effect, a `fns` group): a
    /// dotted head names a namespace there is nothing to put the fn in.
    in_body_fns: bool,
    /// [handler-member-ns] While a handler's body is read: a dotted head
    /// there is a method in the namespace of one of its effects, which the
    /// checker holds to the handler's `for` list.
    in_handler: bool,
    /// [union-row] The row parameter the last generics list declared.
    row_param: Option<Ident>,
    /// [union-decl] Set by a type declaration just before it reads its
    /// alias: the union `parse_type` reads next may carry `?|` marked arms.
    /// Read and cleared there, so a nested type never sees it.
    marked_ok: bool,
    /// [union-marked-order] True while a declaration's own union arm list is read:
    /// `?|` there separates a marked arm.
    glue_marked: bool,
    /// [union-marked-order] Set when a declaration's alias opens with `(`: the
    /// parenthesised arm list is the declaration's own (`type Json = (` / `Null` /
    /// `| Bool` / `?| Nothing` / `)`).
    paren_marked: bool,
    /// [syntax-space] Inside an `is` test's refs, where no qualified type
    /// can stand: a spaced `(` of constants there is the arguments too.
    refs_only: bool,
    /// Where `source` starts in the file the spans count in: an
    /// interpolation's text is parsed on its own, its spans moved to the
    /// file's.
    span_base: u32,
    /// [expr-terminal-scope] True while parsing a statement's own expression at the
    /// top of a block, where a body-taking construct (`if`/`while`/`for`/
    /// `try`/`waitfor`) may write its body as a terminal `...` that runs to the
    /// end of the enclosing block instead of a braced block. Cleared the moment
    /// parsing descends into any sub-expression (a condition, an operand, a
    /// `let` value, a call argument, a parenthesised group), so `...` is a body
    /// only for the construct that *is* the statement.
    allow_terminal: bool,
    /// [expr-terminal-lambda] True while parsing a statement's own expression tree —
    /// including through a `return`/`let`/assignment value and call arguments,
    /// where `allow_terminal` is cleared — but false inside a nested block or a
    /// lambda body. The gate for a **trailing-lambda terminal scope**
    /// (`map(xs, (e) -> ...)`): the last argument's lambda body may be written
    /// `...` and becomes the rest of the enclosing block.
    in_stmt_expr: bool,
    /// [expr-terminal-lambda] Set when a trailing `(params) -> ...` lambda has been
    /// parsed in the current statement; its body is filled with the rest of the
    /// block once the statement closes. At most one per statement. Holds the
    /// lambda's `...`.
    pending_terminal_lambda: Option<Span>,
    /// [stmt-line] Where the statement being parsed by `parse_block_stmt`
    /// begins: the start of a terminal `...` head's text.
    stmt_start: u32,
    /// [elvis-wrap] Suppresses the forward `?:`'s line-wrap: set while parsing
    /// a nested right side (a `return`/escape value) so a next-line `?:` is
    /// left for the *enclosing* elvis chain to pick up, bracketing everything
    /// before the newline on the left (user decision 2026-10-12).
    elvis_no_wrap: bool,
    /// [assign-tuple] The spans of the short forms `p.(a, b)` parsed and not
    /// yet placed: a statement takes the ones that are its assignment's left
    /// side (or an element of a tuple there) and refuses the rest; what no
    /// statement took is refused when the parse ends. The flag says whether
    /// the form itself was refused (a path, one field, a base it cannot
    /// repeat).
    field_tuples: Vec<(Span, bool)>,
}

struct Snapshot {
    pos: usize,
    diag_len: usize,
    field_tuples: usize,
}

/// [expr-infix] What the current token is, as an infix operator, for the
/// precedence-climbing loop (`parse_binary`). Paired with a left binding power
/// by `infix_bp`.
#[derive(Clone, Copy)]
enum InfixKind {
    /// A plain `lhs OP rhs` binary that builds `Expr::Binary`.
    Binary(BinaryOp),
    /// `is` — a type/qualifier check (`Expr::Is`).
    Is,
    /// `!is` — the negated check, sugar for `!(x is Q)`.
    IsNot,
    /// [expr-as-qual] `as!` / `as?` — a value given a qualifier, trapping or
    /// answering `None` when it does not qualify; handled by `parse_as_tail`.
    AsQual,
    /// The positional-pick elvis (`?…?:` / `:?…?`), handled by
    /// `parse_elvis_tail`.
    Elvis,
    /// [expr-pipe] `|>` — the pipe, handled by `parse_pipe_tail`.
    Pipe,
    /// [expr-safe-pipe] `?>` — the null-safe pipe, handled by
    /// `parse_safe_pipe_tail`.
    SafePipe,
}

/// [actor-self-send] The contextual selector that names the enclosing handler:
/// `k@self(args)`. Contextual, not reserved — `self` stays an ordinary name
/// everywhere else, and it is only special immediately after `@`.
pub const SELF_SELECTOR: &str = "self";

/// [comptime-hygiene] The one segment of the module path `name@[site]`
/// parses to: no module can be named it, so it never meets a real one.
pub const SITE_SELECTOR: &str = "[site]";
/// [comptime-site-self] The one segment of `name@[site canbe self]`: the
/// stamping site's `name`, the function being stamped among its candidates.
pub const SITE_SELF_SELECTOR: &str = "[site canbe self]";

/// [comptime-hygiene] Whether a module segment is a `@[site]` selector, with
/// or without `canbe self`.
pub fn is_site_selector(name: &str) -> bool {
    name == SITE_SELECTOR || name == SITE_SELF_SELECTOR
}
/// [path-slash] The one-segment module selector a leading `/` writes
/// (`/cmp`): the file's own module, its top level. No module is named `/`.
pub const OWN_SELECTOR: &str = "/";

/// [path-slash] Whether a module segment is the leading-`/` selector.
pub fn is_own_selector(name: &str) -> bool {
    name == OWN_SELECTOR
}
/// [handler-init] The contextual name of a handler's `init { … }` block.
pub const INIT_BLOCK: &str = "init";

/// [mod-export] The contextual modifier that makes a declaration visible to
/// other modules: `export fn size(...)`. Declarations are module-private by
/// default (user decision 2026-09-18), and this is the only way out. Contextual
/// like the rest — a variable may still be called `export`; only the start of a
/// top-level declaration makes it a modifier, where a bare identifier would be
/// a parse error anyway.
pub const EXPORT_MODIFIER: &str = "export";

/// [assert-fn] The two compiler-owned assertion forms, spelled with a trailing
/// `!`: `assert!(cond, "why")` and `unreachable!("why")`. Contextual — both
/// names stay ordinary identifiers everywhere else.
pub const ASSERT_FORM: &str = "assert";
pub const UNREACHABLE_FORM: &str = "unreachable";

/// [assert-fn] `todo!()` / `todo!("why")`: a place not yet implemented. Like
/// `unreachable!()` it is type `Never` and traps at runtime, but it also
/// **warns at every site** — the compiler flags unfinished code during a
/// build. Contextual, like the other two.
pub const TODO_FORM: &str = "todo";
/// [qual-whynot] `whynot?(x is Q)`: why a predicate test fails, or `None`.
/// Spelled with `?` rather than `!`, which marks the forms that stop the
/// program or the build; `name?(` is no other expression, so it cannot
/// collide with a user's function.
pub const WHYNOT_FORM: &str = "whynot";

/// [actor-effect-kind] The contextual modifier that makes an effect an actor
/// protocol: `actor effect E { … }`. Contextual, not reserved — and the only
/// place the word appears in the language, since the phase decided against
/// colouring functions.
pub const ACTOR_MODIFIER: &str = "actor";

/// [platform-threadsafe] The contextual modifier that states a platform
/// handler's thread-safety contract: `threadsafe platform handler H for E`
/// (user decision 2026-09-26). The host class may be entered concurrently
/// from any thread; without it the compiler serializes the instance on both
/// backends. Contextual like `actor` — an ordinary identifier everywhere
/// else — and the only word it may precede is `platform`.
pub const THREADSAFE_MODIFIER: &str = "threadsafe";

/// [platform-iterable] The contextual modifier declaring that a platform
/// type's host loops natively: `iterable platform type List<T> : Iter<self,
/// T>` (user decision 2026-10-05). Only `platform type` may follow it.
pub const ITERABLE_MODIFIER: &str = "iterable";

/// [net-noremote] The contextual modifier that keeps a type off the wire:
/// `noremote struct Canvas { … }`, `noremote intrinsic type Pool` (user
/// decision 2026-09-26). Every type is serializable by default; this is the
/// opt-out, and it is transitive — a struct holding a `noremote` field is
/// `noremote` itself. Contextual like the others: an ordinary identifier
/// everywhere but directly before a type-declaring keyword.
pub const NOREMOTE_MODIFIER: &str = "noremote";

/// [struct-opaque] The contextual modifier that keeps a struct's fields in its
/// module: `opaque struct Map<K, V> { … }`.
pub const OPAQUE_MODIFIER: &str = "opaque";

/// [comptime-bound] [comptime-fields] The contextual modifier of the whole
/// compile-time facility: `comptime fn cmp<T is Struct>(…)`, `comptime struct
/// Field { … }`, `comptime type Type = …` (user decision 2026-09-29, replacing
/// the standalone `compfn`). Contextual like the other declaration words: at
/// item level, and inside a struct body, a bare identifier is otherwise a
/// parse error.
pub const COMPTIME_WORD: &str = "comptime";

/// [mod-namespace] The contextual word opening a `namespace X { … }` grouping. A
/// **contextual** keyword, not reserved: it is read as a keyword only at item
/// position when a capitalized name follows (`namespace AttributeValue`),
/// which is what lets `namespace` stay an ordinary identifier (a variable, a
/// field, a call) everywhere else — talking *about* namespaces is common.
pub const NAMESPACE_WORD: &str = "namespace";

/// [effect-alias] The contextual word opening an `effects IO = [...]` group.
/// Contextual like `namespace`: read as a keyword only at item position before
/// a capitalized name, so `effects` stays an ordinary identifier.
pub const EFFECTS_WORD: &str = "effects";

/// [effect-eff-handle] The internal nominal type an `eff[…]` handle lowers to — the
/// name `Eff<E>` used before the surface rename. Kept as the internal
/// spelling so the compiler's actor/handle machinery (keyed on this name) is
/// untouched by the surface change; only the written syntax moved to `eff[…]`.
pub const EFF_TYPE_NAME: &str = "Eff";

/// [effect-eff-handle] The contextual type former `eff[A, B, …]`: the type of a
/// first-class handle over a flat set of effects (what `Eff<E>` was spelled
/// before — the mailbox analogy no longer fit once a handle covers any effect,
/// actor or not). Lowercase and compiler-owned like `proj`/`iter`/`ref`, read
/// as the former only before `[`, so `eff` stays an ordinary identifier.
pub const EFF_WORD: &str = "eff";
/// [actor-message] The word of the `message[E]` type former.
pub const MESSAGE_WORD: &str = "message";
/// [actor-message] The compiler's internal name for one protocol's messages,
/// `message[E]` (as `Eff` is `eff[E]`'s): std.core.actor's
/// `intrinsic type Message<E>`, never written.
pub const MESSAGE_TYPE_NAME: &str = "Message";

/// [obligation-by] [fn-by] The contextual word naming where a body is stamped
/// from: `: Ordered<self> by auto`, `fn cmp(a: P, b: P) -> Int by auto`.
/// Contextual — `by` is an ordinary value name elsewhere, and both positions
/// (after an obligation's type, after a fn signature on the same line) are
/// otherwise the end of the declaration.
pub const BY_WORD: &str = "by";

/// [comptime-refuse] `refuse!("…")`: an error at the instantiation site, with
/// the bang and parens of `assert!`/`unreachable!` [assert-fn].
pub const REFUSE_FORM: &str = "refuse";

/// [alias] `alias { str, pos } = parsing`: a keyword only at a statement's
/// start, before what it names.
pub const ALIAS_WORD: &str = "alias";

/// [actor-mailbox] The contextual name of an actor handler's settings slot:
/// `mailbox { capacity: 16 }` (user decision 2026-09-16). Contextual like every
/// other word this phase added — a state field may still be called `mailbox`;
/// only a brace after it makes the slot.
pub const MAILBOX_SLOT: &str = "mailbox";

/// [actor-mailbox] The std struct the slot's braces build: the block is that
/// struct's literal with the type elided, which is what gives the fields their
/// names, types, defaults and diagnostics for free.
pub const MAILBOX_TYPE: &str = crate::known::MAILBOX_TYPE;

/// [call-over] The contextual word that starts an `over` clause after a
/// call.
pub const OVER_WORD: &str = "over";

/// [diag-parse-scope] The contextual words a declaration may start with: where
/// recovery from a broken declaration stops, at the start of a line.
/// [ctor-fn] The contextual modifier of a constructor, `constructor fn`.
pub const CONSTRUCTOR_MODIFIER: &str = "constructor";

const DECLARATION_WORDS: &[&str] = &["export", "linear", "comptime", "iter", "send", "actor", "test", "namespace", "effects", "fns", CONSTRUCTOR_MODIFIER, OVER_WORD];

/// [union-literal-binder] Whether a test is one literal (`"fast"`, `3`, `true`).
fn is_literal_test(check: &[TypeRef]) -> bool {
    matches!(check, [r] if TypeLit::from_ref_name(&r.name.name).is_some())
}

/// [union-literal-binder] Whether every test is a literal and they share a base type, the one a
/// binder after them has.
fn are_literals_of_one_base(checks: &[&[TypeRef]]) -> bool {
    let bases: Vec<Option<&'static str>> = checks.iter().map(|c| c.first().and_then(|r| TypeLit::from_ref_name(&r.name.name)).map(|l| l.base())).collect();
    checks.iter().all(|c| is_literal_test(c)) && bases.windows(2).all(|w| w[0] == w[1])
}

impl<'s> Parser<'s> {
    pub fn new(source: &'s str, tokens: Vec<Token>, comments: Vec<Comment>) -> Self {
        let mut line_starts = vec![0u32];
        line_starts.extend(
            source
                .char_indices()
                .filter(|&(_, c)| c == '\n')
                .map(|(i, _)| i as u32 + 1),
        );
        let line_of = |offset: u32| match line_starts.binary_search(&offset) {
            Ok(line) => line,
            Err(next) => next - 1,
        };
        let own_line = comments
            .iter()
            .filter(|c| c.own_line)
            .map(|c| (line_of(c.span.start) as u32, c.text.clone()))
            .collect();
        Parser {
            source,
            tokens,
            pos: 0,
            diagnostics: Vec::new(),
            dropped: Vec::new(),
            comments: own_line,
            all_comments: comments,
            doc_lines: Default::default(),
            line_starts,
            pending_deductions: Vec::new(),
            group_depth: 0,
            namespace_depth: 0,
            no_struct: false,
            in_compfn: false,
            in_comp_pattern: false,
            row_ok: false,
            in_body_fns: false,
            in_handler: false,
            row_param: None,
            marked_ok: false,
            glue_marked: false,
            paren_marked: false,
            refs_only: false,
            span_base: 0,
            allow_terminal: false,
            in_stmt_expr: false,
            pending_terminal_lambda: None,
            stmt_start: 0,
            elvis_no_wrap: false,
            field_tuples: Vec::new(),
        }
    }

    pub fn into_diagnostics(mut self) -> Vec<Diagnostic> {
        // [assign-tuple] A short form no statement took as its left side.
        for (span, _) in std::mem::take(&mut self.field_tuples) {
            self.error(messages::assign_tuple_short_not_target(), span);
        }
        self.diagnostics
    }

    // --- Doc comments ---

    /// The line a byte offset falls on (0-based).
    fn line_of(&self, offset: u32) -> u32 {
        match self.line_starts.binary_search(&offset) {
            Ok(line) => line as u32,
            Err(next) => next as u32 - 1,
        }
    }

    /// The doc comment of the declaration starting at `offset`
    /// [doc-comment]: the maximal run of own-line `//` comments on the
    /// lines *immediately* above it. One blank line — or any code — ends
    /// the run, which is what makes an unrelated comment earlier in the
    /// file stay unrelated.
    fn docs_before(&self, offset: u32) -> Vec<String> {
        let mut line = self.line_of(offset);
        let mut docs = Vec::new();
        while line > 0 {
            line -= 1;
            match self.comments.get(&line) {
                Some(text) => {
                    docs.push(text.clone());
                    self.doc_lines.borrow_mut().insert(line);
                }
                None => break,
            }
        }
        docs.reverse();
        docs
    }

    /// The docs of the declaration the parser is positioned at.
    fn docs_here(&self) -> Vec<String> {
        self.docs_before(self.peek().span.start)
    }

    /// [doc-module] The module's own documentation: the **first** comment run
    /// in the file — leading blank lines allowed — provided it documents no
    /// declaration. It is the module's when a blank line follows it, or when
    /// the file's first token is `import` on the very next line (an import
    /// carries no docs, so the run cannot be anyone else's). A run sitting
    /// directly above a declaration is that declaration's [doc-comment], and
    /// the module then has no docs of its own (user decision 2026-09-29,
    /// option (b): the header-then-imports layout needs no blank line).
    fn module_docs(&self) -> Vec<String> {
        // The first line holding code; every comment before it is a
        // candidate. A file of nothing but comments has no such line.
        let first_code = self.tokens.first().filter(|t| !matches!(t.kind, TokenKind::Eof))
            .map(|t| self.line_of(t.span.start));
        // Bounded by the file's own lines: a file with no code (empty, or
        // only blank lines) would otherwise search every `u32`, about 1.4s.
        let limit = first_code.unwrap_or(self.line_starts.len() as u32);
        let Some(start) = (0..limit).find(|line| self.comments.contains_key(line)) else {
            return Vec::new();
        };
        let mut end = start;
        while end + 1 < limit && self.comments.contains_key(&(end + 1)) {
            end += 1;
        }
        let documents_code = first_code.is_some_and(|code| end + 1 == code);
        if documents_code
            && !matches!(self.tokens.first().map(|t| &t.kind), Some(TokenKind::KwImport))
        {
            return Vec::new();
        }
        self.doc_lines.borrow_mut().extend(start..=end);
        (start..=end).map(|line| self.comments[&line].clone()).collect()
    }

    /// [fmt-comments] [fmt-blank-lines] The file's trivia, once its tree is
    /// parsed: the comments no declaration took as docs, and the blank lines.
    fn trivia(&mut self) -> crate::trivia::Trivia {
        let comments = std::mem::take(&mut self.all_comments);
        let closers = self
            .tokens
            .iter()
            .filter_map(|t| {
                let c = match t.kind {
                    TokenKind::RParen => ')',
                    TokenKind::RBracket => ']',
                    TokenKind::RBrace => '}',
                    TokenKind::Gt => '>',
                    _ => return None,
                };
                Some((t.span.start, c))
            })
            .collect();
        crate::trivia::Trivia::new(self.source, comments, self.line_starts.clone(), &self.doc_lines.borrow(), closers)
    }

    // --- Token helpers ---

    fn peek(&self) -> &Token {
        &self.tokens[self.pos.min(self.tokens.len() - 1)]
    }

    fn peek_at(&self, n: usize) -> &Token {
        &self.tokens[(self.pos + n).min(self.tokens.len() - 1)]
    }

    fn kind(&self) -> &TokenKind {
        &self.peek().kind
    }

    fn at(&self, kind: &TokenKind) -> bool {
        self.kind() == kind
    }

    fn at_eof(&self) -> bool {
        matches!(self.kind(), TokenKind::Eof)
    }

    fn bump(&mut self) -> Token {
        let tok = self.peek().clone();
        if self.pos < self.tokens.len() - 1 {
            self.pos += 1;
        }
        tok
    }

    fn eat(&mut self, kind: &TokenKind) -> Option<Token> {
        if self.at(kind) {
            Some(self.bump())
        } else {
            None
        }
    }

    fn expect(&mut self, kind: &TokenKind) -> Option<Token> {
        if let Some(tok) = self.eat(kind) {
            Some(tok)
        } else {
            let found = self.kind().describe();
            let span = self.peek().span;
            self.error(messages::syntax_expected_token(&kind.describe(), &found), span);
            None
        }
    }

    fn error(&mut self, message: impl crate::diag::IntoMessage, span: Span) {
        self.diagnostics.push(Diagnostic::error(message, span));
    }

    /// An identifier that must name a *type* — struct, qualifier, type,
    /// effect, handler, generic parameter — and therefore starts with an
    /// uppercase letter [name-casing].
    fn ident_type(&mut self, what: &str) -> Option<Ident> {
        let id = self.ident()?;
        if !id.name.starts_with(|c: char| c.is_uppercase()) {
            self.error(messages::name_casing_type_name_lowercase(what), id.span);
        } else if id.name == crate::known::ARRAY_TYPE && self.namespace_depth == 0 {
            // [type-array] The name is the array type's wherever a type is
            // written, so nothing declared under it could be named; a
            // namespace's member is named through its namespace
            // (`Json.Array`, `.Array`), so it may take it.
            self.error(messages::type_array_reserved_name(what), id.span);
        }
        Some(id)
    }

    /// [type-array] A type *parameter*'s name (a generic, an effect
    /// variable): named bare wherever it is in scope, a namespace's body
    /// included, so it may never take the array type's name.
    fn ident_type_param(&mut self, what: &str) -> Option<Ident> {
        let id = self.ident_type(what)?;
        if id.name == crate::known::ARRAY_TYPE && self.namespace_depth > 0 {
            self.error(messages::type_array_reserved_name(what), id.span);
        }
        Some(id)
    }

    /// An identifier that must name a *value* — fn, parameter, field,
    /// variable — and therefore does not start with an uppercase letter
    /// [name-casing]. Values must stay distinguishable from type paths:
    /// `Environment.Id { … }` is a struct literal, `person.name` a field
    /// read [name-dot].
    fn ident_value(&mut self, what: &str) -> Option<Ident> {
        let id = self.ident()?;
        if id.name.starts_with(|c: char| c.is_uppercase()) {
            self.error(messages::name_casing_value_name_uppercase(what), id.span);
        }
        Some(id)
    }

    fn snapshot(&self) -> Snapshot {
        Snapshot {
            pos: self.pos,
            diag_len: self.diagnostics.len(),
            field_tuples: self.field_tuples.len(),
        }
    }

    fn rollback(&mut self, snap: Snapshot) {
        self.pos = snap.pos;
        self.diagnostics.truncate(snap.diag_len);
        self.field_tuples.truncate(snap.field_tuples);
    }

    /// The source text a span covers, where the parser holds it.
    fn text_of(&self, span: Span) -> Option<&str> {
        let start = span.start.checked_sub(self.span_base)? as usize;
        let end = span.end.checked_sub(self.span_base)? as usize;
        self.source.get(start..end)
    }

    /// [syntax-space] Whether the current token touches the one before it:
    /// no space, tab or line break between them.
    fn touches_prev(&self) -> bool {
        self.pos > 0 && self.tokens[self.pos - 1].span.end == self.peek().span.start
    }

    /// [syntax-space] The source text before the current token that a fix
    /// writes the `(` after: the token before it, with a form's name before
    /// its `!` or `?` (`assert!`, `type?`) and a name before its generics'
    /// `>` (`twice<Int>`).
    fn prev_text(&self) -> String {
        let Some(last) = self.pos.checked_sub(1) else { return String::new() };
        let mut first = last;
        match self.tokens[last].kind {
            TokenKind::Bang | TokenKind::Question if last > 0 => first = last - 1,
            TokenKind::Gt => {
                let mut depth = 0usize;
                for i in (0..=last).rev() {
                    match self.tokens[i].kind {
                        TokenKind::Gt => depth += 1,
                        TokenKind::Lt => {
                            depth -= 1;
                            if depth == 0 {
                                first = i.saturating_sub(1);
                                break;
                            }
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        let span = self.tokens[first].span.to(self.tokens[last].span);
        match self.text_of(span) {
            Some(text) => text.to_string(),
            None => match &self.tokens[last].kind {
                TokenKind::Ident(n) => n.clone(),
                other => other.describe(),
            },
        }
    }

    /// [syntax-space] At a `(`: whether a type starts on the same line right
    /// after its `)`, as in `InRange (0, 100) Int`, where the parentheses
    /// can only have been meant as the arguments.
    fn paren_then_type(&self) -> bool {
        let mut depth = 0usize;
        for i in self.pos..self.tokens.len() {
            match self.tokens[i].kind {
                TokenKind::LParen => depth += 1,
                TokenKind::RParen => {
                    depth -= 1;
                    if depth == 0 {
                        let next = &self.tokens[(i + 1).min(self.tokens.len() - 1)];
                        return !next.newline_before
                            && matches!(&next.kind, TokenKind::Ident(n) if n.starts_with(|c: char| c.is_uppercase()));
                    }
                }
                TokenKind::Eof => return false,
                _ => {}
            }
        }
        false
    }

    /// [syntax-space] At the `(` of a name's argument list — a call's, a
    /// declaration's parameters, a qualifier's or a type's value arguments —
    /// which follows the name with nothing between: a space or a line break
    /// there is refused, and the list read as the name's all the same.
    fn args_touch(&mut self) {
        if self.at(&TokenKind::LParen) && self.pos > 0 && !self.touches_prev() {
            let span = self.peek().span;
            let name = self.prev_text();
            self.error(messages::syntax_space_before_args(&name), span);
        }
    }

    /// [syntax-space] At the `<` of a name's type arguments or type
    /// parameters, which follows the name (or its `@` selector) with nothing
    /// between, as a `(` does: a space or a line break there is refused, and
    /// the list read as the name's all the same.
    fn type_args_touch(&mut self) {
        if self.at(&TokenKind::Lt) && self.pos > 0 && !self.touches_prev() {
            let span = self.peek().span;
            let name = self.prev_text();
            self.error(messages::syntax_space_before_type_args(&name), span);
        }
    }

    /// [syntax-space] At the `!` or `?` that ends a compiler-known name
    /// (`assert!`, `type?`, `replyto!`): the suffix is part of the name, so a
    /// space or a line break before it is refused as one inside a name would
    /// be, and the form read all the same.
    fn name_suffix_touch(&mut self) {
        if matches!(self.kind(), TokenKind::Bang | TokenKind::Question) && self.pos > 0 && !self.touches_prev() {
            let prev = &self.tokens[self.pos - 1];
            let head = self.text_of(prev.span).map_or_else(|| prev.kind.describe(), str::to_string);
            let suffix = if matches!(self.kind(), TokenKind::Bang) { "!" } else { "?" };
            let span = self.peek().span;
            self.error(messages::syntax_space_inside_name(&format!("{head}{suffix}")), span);
        }
    }

    /// [syntax-space] At the second token of an operator the lexer leaves as
    /// two and the parser reads as one (`?:`, `?.`, `?>`, `!is`, `as!`,
    /// `as?`): the operator is one, so a space or a line break
    /// inside it is refused, and it is read all the same.
    fn op_touch(&mut self, op: &str) {
        if self.pos > 0 && !self.touches_prev() {
            let span = self.peek().span;
            self.error(messages::syntax_space_inside_operator(op), span);
        }
    }

    /// True when the current token may continue an expression (it is not
    /// preceded by a newline, or we are inside a group).
    fn same_line(&self) -> bool {
        self.group_depth > 0 || !self.peek().newline_before
    }

    /// [expr-wrap] True when a `||` or `&&` here continues the expression so
    /// far: on its line, or leading a continuation line, as long as that
    /// line does not follow a `}` (a block's or a literal's, which ends what
    /// may be a statement: `binary_leads_line` refuses it), a value-less
    /// escape, or a trailing `(x) -> ...` argument (whose body starts on the
    /// next line). Where the operator leads, it binds at its own precedence,
    /// as on one line. The tighter operators continue no line (`same_line`).
    fn continues_line(&self) -> bool {
        self.same_line() || (!self.after_brace() && !self.after_escape() && self.pending_terminal_lambda.is_none())
    }

    /// Whether the token before the current one is a `return`, `break` or
    /// `continue`: an escape whose value ended at the newline
    /// (`stmt_value_follows`), which nothing continues.
    fn after_escape(&self) -> bool {
        self.pos > 0 && matches!(self.tokens[self.pos - 1].kind, TokenKind::KwReturn | TokenKind::KwBreak | TokenKind::KwContinue)
    }

    /// [expr-wrap] A statement that begins with a binary operator on a line
    /// of its own: a `||` or `&&` after a `}` (which would continue the
    /// expression above anywhere else), or an operator of the tighter tier,
    /// which continues no line, are refused rather than read as the start
    /// of a statement. A `-` is a negation and begins one. The operator is
    /// stepped over, so its operand parses as the statement and the slip is
    /// reported once; after one that takes a type (`is`, `|`, …) the line is
    /// skipped, and the result is true.
    fn binary_leads_line(&mut self) -> bool {
        if !self.peek().newline_before || self.pos == 0 {
            return false;
        }
        let Some(op) = self.at_binary_operator() else { return false };
        let span = self.peek().span;
        match op {
            "-" => return false,
            "||" | "&&" if self.after_brace() => self.error(messages::expr_wrap_after_brace(op), span),
            "||" | "&&" => return false,
            _ => self.error(messages::expr_wrap_tier3_leading(op), span),
        }
        self.bump();
        // A type follows `is`, `as!` and `|`: the rest of the line is skipped.
        if matches!(op, "is" | "!is" | "as!" | "as?" | "|") {
            if op != "is" && op != "|" {
                self.op_touch(op);
                self.bump();
            }
            self.recover_in_block();
            return true;
        }
        false
    }

    /// [expr-wrap] After an operator of the tighter tier (equality,
    /// comparison, arithmetic, `is`, `as!`/`as?`, an `is` head's `|`) has
    /// been read: one that ends its line outside brackets is refused, and
    /// its operand is read from the next line, so the slip is reported once.
    fn refuse_trailing(&mut self, op: &str, span: Span) {
        if self.group_depth == 0 && self.peek().newline_before && !self.at_eof() {
            self.error(messages::expr_wrap_tier3_trailing(op), span);
        }
    }

    /// Whether the token before the current one is a `}`.
    fn after_brace(&self) -> bool {
        self.pos > 0 && matches!(self.tokens[self.pos - 1].kind, TokenKind::RBrace)
    }

    /// [expr-wrap] The binary operator the current token begins: `&&`,
    /// `||`, a comparison, an arithmetic operator, `**`, `is`, `!is`, `as!`,
    /// `as?` or a union's `|`.
    fn at_binary_operator(&self) -> Option<&'static str> {
        Some(match self.kind() {
            TokenKind::PipePipe => "||",
            TokenKind::AmpAmp => "&&",
            TokenKind::EqEq => "==",
            TokenKind::BangEq => "!=",
            TokenKind::Lt => "<",
            TokenKind::Gt => ">",
            TokenKind::LtEq => "<=",
            TokenKind::GtEq => ">=",
            TokenKind::Plus => "+",
            TokenKind::Minus => "-",
            TokenKind::Star => "*",
            TokenKind::Slash => "/",
            TokenKind::Percent => "%",
            TokenKind::StarStar => "**",
            TokenKind::Pipe => "|",
            TokenKind::KwIs => "is",
            TokenKind::Bang if matches!(self.peek_at(1).kind, TokenKind::KwIs) => "!is",
            TokenKind::KwAs if matches!(self.peek_at(1).kind, TokenKind::Bang) => "as!",
            TokenKind::KwAs if matches!(self.peek_at(1).kind, TokenKind::Question) => "as?",
            _ => return None,
        })
    }

    fn ident(&mut self) -> Option<Ident> {
        match self.kind().clone() {
            TokenKind::Ident(name) => {
                let tok = self.bump();
                Some(Ident {
                    name,
                    span: tok.span,
                })
            }
            _ => {
                let found = self.kind().describe();
                let span = self.peek().span;
                self.error(messages::syntax_expected_identifier(&found), span);
                None
            }
        }
    }

    /// [path-slash] Whether the cursor is on a module path token
    /// (`seq/map`, `core/list/`).
    fn at_path(&self) -> bool {
        matches!(self.kind(), TokenKind::Path { .. })
    }

    /// [path-slash] The segments of a module path token, each with its own
    /// span (they sit contiguous in the source, `/` between), and whether a
    /// trailing `/` closes it.
    fn path_idents(tok: &Token) -> Option<(Vec<Ident>, bool)> {
        let TokenKind::Path { segments, trailing } = &tok.kind else { return None };
        let mut at = tok.span.start;
        let mut out = Vec::with_capacity(segments.len());
        for seg in segments {
            let end = at + seg.len() as u32;
            out.push(Ident { name: seg.clone(), span: Span::new(at, end) });
            at = end + 1;
        }
        Some((out, *trailing))
    }

    /// [path-slash] Consumes the module path token at the cursor.
    fn take_path(&mut self) -> Option<(Vec<Ident>, bool)> {
        let parsed = Self::path_idents(self.peek())?;
        self.bump();
        Some(parsed)
    }

    fn at_ident(&self) -> bool {
        matches!(self.kind(), TokenKind::Ident(_))
    }

    /// True when the current token is the *contextual* keyword `word` — an
    /// identifier the grammar reads as a keyword in one position without
    /// reserving it anywhere else (`send fn`, `spawn`, `mailbox`, `on`).
    fn at_word(&self, word: &str) -> bool {
        matches!(self.kind(), TokenKind::Ident(name) if name == word)
    }

    // --- Module / items ---

    pub fn parse_module(&mut self) -> Module {
        // [doc-module] Read before any item is parsed: the rule looks at the
        // file's first token, which is still where the parser stands.
        let docs = self.module_docs();
        let mut items = Vec::new();
        let mut uses = Vec::new();
        // [stmt-line] The first token of a declaration written on the line
        // of the one before it.
        let mut joined: Option<Joined> = None;
        while !self.at_eof() {
            let before = self.pos;
            let mark = self.diagnostics.len();
            let mut dropped = false;
            // [mod-use] A module-level `use H()`; whether this module may
            // have one is the checker's call.
            if self.at(&TokenKind::KwUse) {
                let start = self.bump().span;
                if let Some(mut handler) = self.parse_expr() {
                    let mut span = start.to(handler.span());
                    // `use H() on POOL`, the spawn sugar a `use` statement has,
                    // as written [syntax-lowered].
                    if self.at_word("on") && self.same_line() {
                        self.bump();
                        if let Some(pool) = self.parse_expr() {
                            span = start.to(pool.span());
                            let spawn_span = handler.span().to(pool.span());
                            handler = Expr::Sugar(Box::new(Sugar::UseOn { handler, with_items: Vec::new(), pool, span: spawn_span }));
                        }
                    }
                    uses.push(ModuleUse { handler, span });
                    self.end_of_line(&mut joined, mark, "declaration");
                } else {
                    joined = None;
                    self.recover_to_item_start();
                }
                continue;
            }
            match self.parse_item() {
                Some(item) => {
                    items.push(item);
                    self.end_of_line(&mut joined, mark, "declaration");
                }
                None => {
                    joined = None;
                    self.recover_to_item_start_from(before);
                    dropped = true;
                }
            }
            if self.pos == before {
                // Safety net: never loop without progress.
                self.bump();
            }
            if dropped {
                self.note_dropped(before);
            }
        }
        let trivia = self.trivia();
        Module { docs, items, uses, namespaces: Vec::new(), blocks: Vec::new(), node_ranges: Vec::new(), file_tag: crate::span::NO_FILE, trivia, written_sigs: Default::default(), refused_slots: Default::default(), dropped: std::mem::take(&mut self.dropped) }
    }

    /// [diag-parse-scope] Records the declaration the parser gave up on, from
    /// `start` (its first token) to where recovery left it, with the names its
    /// declaration keywords introduce: recovery may skip a following
    /// declaration too (an unclosed `{`), whose name is then recorded as well.
    fn note_dropped(&mut self, start: usize) {
        let end = self.pos.min(self.tokens.len()).max(start + 1).min(self.tokens.len());
        if start >= end {
            return;
        }
        let import = matches!(self.tokens[start].kind, TokenKind::KwImport);
        let tokens = &self.tokens[start..end];
        let span = tokens[0].span.to(tokens[tokens.len() - 1].span);
        let mut names = Vec::new();
        for (i, token) in tokens.iter().enumerate() {
            let declares = match &token.kind {
                TokenKind::KwFn | TokenKind::KwStruct | TokenKind::KwQualifier | TokenKind::KwEffect | TokenKind::KwHandler | TokenKind::KwType | TokenKind::KwRefn => true,
                TokenKind::Ident(w) => matches!(w.as_str(), "actor" | "namespace" | "effects"),
                _ => false,
            };
            if !declares {
                continue;
            }
            // The last segment of a dotted name (`fn Json.to_str`) is what a
            // use names.
            let mut name = None;
            let mut j = i + 1;
            while let Some(TokenKind::Ident(n)) = tokens.get(j).map(|t| &t.kind) {
                name = Some(n.clone());
                if !matches!(tokens.get(j + 1).map(|t| &t.kind), Some(TokenKind::Dot)) {
                    break;
                }
                j += 2;
            }
            names.extend(name);
        }
        self.dropped.push(DroppedItem { span, names, import });
    }

    /// [diag-parse-scope] [`Self::recover_to_item_start`] for a declaration
    /// that began at token `start`: the braces it opened and did not close
    /// are skipped to their end, so a broken struct's or handler's members
    /// are not read as declarations of their own.
    fn recover_to_item_start_from(&mut self, start: usize) {
        let mut open = 0u32;
        for token in &self.tokens[start.min(self.pos)..self.pos] {
            match token.kind {
                TokenKind::LBrace => open += 1,
                TokenKind::RBrace => open = open.saturating_sub(1),
                _ => {}
            }
        }
        self.recover_from_depth(open);
    }

    /// Skips tokens until something that can plausibly start a top-level item.
    fn recover_to_item_start(&mut self) {
        self.recover_from_depth(0);
    }

    /// Skips tokens until something that can plausibly start a top-level
    /// item, inside `open` braces already open.
    ///
    /// [diag-parse-scope] With braces open, recovery ends at the `}` that
    /// closes them (taking it), or before a declaration written at the start
    /// of a line, which a member never is: a `{` left unclosed then does not
    /// swallow the declarations after it. Without, it ends before a
    /// declaration keyword outside braces, or before a declaration's
    /// contextual modifier (`export`, `comptime`, …) at the start of a line.
    fn recover_from_depth(&mut self, open: u32) {
        let mut depth = open;
        while !self.at_eof() {
            let at_line_start = self.line_starts.binary_search(&self.peek().span.start).is_ok();
            let declares = matches!(
                self.kind(),
                TokenKind::KwFn
                    | TokenKind::KwStruct
                    | TokenKind::KwQualifier
                    | TokenKind::KwEffect
                    | TokenKind::KwHandler
                    | TokenKind::KwType
                    | TokenKind::KwIntrinsic
                    | TokenKind::KwPlatform
                    | TokenKind::KwProvenance
                    | TokenKind::KwRefn
                    | TokenKind::KwImport
            );
            let modifier = matches!(self.kind(), TokenKind::Ident(w) if DECLARATION_WORDS.contains(&w.as_str()) || w.starts_with(|c: char| c.is_uppercase()));
            match self.kind() {
                TokenKind::LBrace => depth += 1,
                TokenKind::RBrace => {
                    if depth == 0 {
                        self.bump();
                        return;
                    }
                    depth -= 1;
                    if depth == 0 && open > 0 {
                        self.bump();
                        return;
                    }
                }
                _ if declares && (depth == 0 || at_line_start) => return,
                _ if modifier && at_line_start && (depth == 0 || open > 0) => return,
                _ => {}
            }
            self.bump();
        }
    }

    /// [mod-export] A declaration, with the optional `export` modifier in
    /// front of it.
    ///
    /// **Contextual**, like `iter`, `send` and `actor`: `export` stays an
    /// ordinary identifier everywhere else, and there is nothing to
    /// disambiguate here because a bare identifier at item level is a parse
    /// error anyway. It comes first, before `intrinsic` / `linear` / `actor` /
    /// `platform` / `provenance`, so a declaration reads
    /// "who can see it, what kind it is, what it is called".
    fn parse_item(&mut self) -> Option<Item> {
        // [comptime-qualifier] `Named("rm") export struct Remove`: comptime
        // qualifiers before a declaration, ahead of its modifiers. At item
        // level an uppercase name is otherwise an error, so this is the only
        // reading; the next line may hold the declaration.
        if matches!(&self.kind(), TokenKind::Ident(n) if n.starts_with(|c: char| c.is_uppercase())) {
            let docs = self.docs_here();
            let start = self.peek().span;
            let mut annotations = Vec::new();
            while matches!(&self.kind(), TokenKind::Ident(n) if n.starts_with(|c: char| c.is_uppercase())) {
                annotations.push(self.parse_type_ref()?);
            }
            let item = self.parse_item()?;
            return match item {
                Item::Struct(mut s) => {
                    s.annotations.extend(annotations);
                    if s.docs.is_empty() {
                        s.docs = docs;
                    }
                    Some(Item::Struct(s))
                }
                other => {
                    self.error(messages::comptime_qualifier_not_before_struct(), start);
                    Some(other)
                }
            };
        }
        let export_span = match self.kind() {
            TokenKind::Ident(name) if name == EXPORT_MODIFIER => {
                let span = self.peek().span;
                self.bump();
                Some(span)
            }
            _ => None,
        };
        let item = self.parse_declaration()?;
        let Some(span) = export_span else {
            return Some(item);
        };
        // Only declarations carry visibility. The three items that are not
        // declarations each get their own reason, since "expected item" would
        // hide what is actually wrong.
        match item {
            Item::Type(mut d) => {
                d.exported = true;
                Some(Item::Type(d))
            }
            Item::Struct(mut d) => {
                d.exported = true;
                Some(Item::Struct(d))
            }
            Item::Qualifier(mut d) => {
                d.exported = true;
                Some(Item::Qualifier(d))
            }
            Item::Effect(mut d) => {
                d.exported = true;
                Some(Item::Effect(d))
            }
            Item::Handler(mut d) => {
                d.exported = true;
                Some(Item::Handler(d))
            }
            Item::Fns(mut d) => {
                d.exported = true;
                Some(Item::Fns(d))
            }
            Item::Fn(mut d) => {
                d.exported = true;
                Some(Item::Fn(d))
            }
            Item::Namespace(mut d) => {
                // [mod-namespace] [name-dot] `export namespace X` exports every
                // member (D6); the flag is distributed when the body is
                // flattened.
                d.exported = true;
                Some(Item::Namespace(d))
            }
            Item::EffectAlias(mut d) => {
                d.exported = true;
                Some(Item::EffectAlias(d))
            }
            Item::OverParts(mut d) => {
                d.exported = true;
                Some(Item::OverParts(d))
            }
            Item::Import(_) => {
                self.error(messages::mod_export_export_import(), span);
                Some(item)
            }
            Item::Refn(_) => {
                self.error(messages::mod_export_export_refn(), span);
                Some(item)
            }
            Item::Rename(_) => {
                self.error(messages::mod_export_export_rename(), span);
                Some(item)
            }
            Item::Test(_) => {
                self.error(messages::test_decl_exported_test(), span);
                Some(item)
            }
        }
    }

    /// [mod-namespace] `namespace X { items }`, or the terminal form
    /// `namespace X ...` whose body runs to the end of the enclosing item list
    /// [expr-terminal-scope]. The caller is positioned on `namespace`.
    ///
    /// Namespaces nest, so the body is parsed with the same `parse_item` loop
    /// the module uses. A braced body ends at its `}`; a terminal body ends at
    /// EOF or the `}` of an enclosing braced namespace — nothing may follow a
    /// terminal scope at the same level.
    fn parse_namespace(&mut self) -> Option<NamespaceDecl> {
        let docs = self.docs_here();
        let start = self.bump().span; // `namespace`
        let name = self.ident_type("namespace")?;
        let terminal = self.at(&TokenKind::Ellipsis);
        if terminal {
            self.bump();
        } else if !self.at(&TokenKind::LBrace) {
            let found = self.kind().describe();
            let span = self.peek().span;
            self.error(messages::mod_namespace_expected_body(&name.name, &found), span);
            return None;
        } else {
            self.bump(); // `{`
        }
        let mut items = Vec::new();
        // [stmt-line] As in the module's own list.
        let mut joined: Option<Joined> = None;
        self.namespace_depth += 1;
        loop {
            if terminal {
                // Runs to the end of the enclosing item list: EOF at the top
                // level, or the `}` that closes an enclosing braced namespace.
                if self.at_eof() || self.at(&TokenKind::RBrace) {
                    break;
                }
            } else if self.at(&TokenKind::RBrace) {
                self.bump();
                break;
            } else if self.at_eof() {
                self.error(messages::mod_namespace_unterminated(&name.name), start);
                break;
            }
            let before = self.pos;
            let mark = self.diagnostics.len();
            let mut dropped = false;
            match self.parse_item() {
                Some(item) => {
                    items.push(item);
                    self.end_of_line(&mut joined, mark, "declaration");
                }
                None => {
                    joined = None;
                    self.recover_to_item_start_from(before);
                    dropped = true;
                }
            }
            if self.pos == before {
                self.bump();
            }
            if dropped {
                self.note_dropped(before);
            }
        }
        self.namespace_depth -= 1;
        let end = self.tokens[self.pos.saturating_sub(1)].span;
        let span = start.to(end);
        Some(NamespaceDecl {
            docs,
            exported: false,
            name,
            items,
            terminal,
            span,
        })
    }

    fn parse_declaration(&mut self) -> Option<Item> {
        match self.kind() {
            TokenKind::KwImport => self.parse_import().map(Item::Import),
            // [platform-intrinsic-fn] [platform-intrinsic-std-only] `intrinsic` marks a
            // declaration the *compiler* implements. It is the only backing
            // modifier there is, now that `external`/`define` are gone, and
            // only the standard library may write it — which the checker
            // enforces, since the parser does not know which file it is in.
            TokenKind::KwIntrinsic => {
                self.bump();
                match self.kind() {
                    TokenKind::KwType => self.parse_type_decl(true).map(Item::Type),
                    TokenKind::KwFn => self.parse_fn(true).map(Item::Fn),
                    // [ctor-fn] `intrinsic constructor fn`.
                    TokenKind::Ident(w) if w == CONSTRUCTOR_MODIFIER && matches!(self.peek_at(1).kind, TokenKind::KwFn) => {
                        self.bump();
                        let mut f = self.parse_fn(true)?;
                        f.is_constructor = true;
                        Some(Item::Fn(f))
                    }
                    TokenKind::KwQualifier => self
                        .parse_qualifier(true, QualSubject::State)
                        .map(Item::Qualifier),
                    TokenKind::KwHandler => self.parse_handler(true).map(Item::Handler),
                    _ => {
                        let found = self.kind().describe();
                        let span = self.peek().span;
                        self.error(messages::syntax_expected_after_intrinsic(&found), span);
                        None
                    }
                }
            }
            TokenKind::KwType => {
                let t = self.parse_type_decl(false)?;
                // [decl-body] A bodiless `type` was only ever meaningful as
                // `external type`; with `external` gone there is nothing for
                // one to mean, so it is a parse error naming both forms that
                // do exist.
                if t.alias.is_none() {
                    self.error(messages::decl_body_type_without_definition(&t.name.name), t.span);
                }
                Some(Item::Type(t))
            }
            // [effect-alias] `effects IO = [Console, Fs, Streams]` — a named
            // effect group. A **contextual** keyword, recognised only before a
            // capitalized name (and an `=` follows), so `effects` stays an
            // ordinary identifier.
            TokenKind::Ident(name)
                if name == EFFECTS_WORD
                    && matches!(&self.peek_at(1).kind, TokenKind::Ident(n) if n.starts_with(|c: char| c.is_uppercase())) =>
            {
                self.parse_effect_alias().map(Item::EffectAlias)
            }
            // [call-over] `over Key = Json | *` — a named part list. Contextual:
            // only before a capitalized name and an `=`, so `over` stays an
            // ordinary identifier.
            TokenKind::Ident(name)
                if name == OVER_WORD
                    && matches!(&self.peek_at(1).kind, TokenKind::Ident(n) if n.starts_with(|c: char| c.is_uppercase()))
                    && matches!(self.peek_at(2).kind, TokenKind::Eq) =>
            {
                self.parse_over_parts().map(Item::OverParts)
            }
            // [mod-namespace] `namespace X { … }` or `namespace X ...` — a
            // grouping of declarations, flattened to dotted names before
            // resolution [name-dot]. A **contextual** keyword: recognised only
            // when a capitalized name follows, so `namespace` stays an
            // ordinary identifier (a variable, a call) everywhere else. At item
            // level a bare identifier is otherwise a parse error, which is what
            // makes this unambiguous with one token of lookahead.
            TokenKind::Ident(name)
                if name == NAMESPACE_WORD
                    && matches!(&self.peek_at(1).kind, TokenKind::Ident(n) if n.starts_with(|c: char| c.is_uppercase())) =>
            {
                self.parse_namespace().map(Item::Namespace)
            }
            // [iter-fn] `iter fn range(start: Int, end: Int) -> T` — a
            // hand-written `next` whose iterator struct is
            // generated; the declaration is the minter.
            //
            // A **contextual** keyword, and it has to be: `iter` is also the name
            // of every container's minter, so it must stay callable and declarable. At item level
            // a bare identifier is otherwise a parse error, which is what makes
            // `iter fn` unambiguous with no lookahead beyond the next token.
            TokenKind::Ident(name)
                if name == "iter" && matches!(self.peek_at(1).kind, TokenKind::KwFn) =>
            {
                self.bump();
                self.parse_fn_flavored(false, FnFlavor::Iter).map(Item::Fn)
            }
            // [actor-free-send-fn] `send fn parse_row(out: Reply<User>, row: Row)` —
            // the send kind extended to a *free* function (user decision
            // 2026-09-17, FC-1(a)): a unit of work that runs by being
            // scheduled rather than called, and what a `replyto` may target
            // outside a handler. Contextual for the same reasons as the member
            // form: `send` is an ordinary name, and `r.send(v)` is how a reply
            // token is discharged.
            TokenKind::Ident(name)
                if name == "send" && matches!(self.peek_at(1).kind, TokenKind::KwFn) =>
            {
                self.bump();
                self.parse_fn_flavored(false, FnFlavor::Send).map(Item::Fn)
            }
            // [comptime-bound] `compfn cmp<struct T>(a: T, b: T) -> Int { … }` — a
            // compile-time function, the one scope the comptime syntax is legal
            // in. Contextual for the reason `iter fn` is: at item level a bare
            // identifier is otherwise a parse error, and `compfn` is not a
            // reserved word (a value may be called that).
            // [comptime-bound] [comptime-fields] `comptime fn`, `comptime struct`,
            // `comptime type`: the compile-time facility's one modifier.
            TokenKind::Ident(name) if name == COMPTIME_WORD => {
                let span = self.peek().span;
                match self.peek_at(1).kind {
                    TokenKind::KwFn => self.parse_compfn().map(Item::Fn),
                    TokenKind::KwIntrinsic if matches!(self.peek_at(2).kind, TokenKind::KwFn) => self.parse_compfn().map(Item::Fn),
                    TokenKind::KwStruct => {
                        self.bump();
                        let mut s = self.parse_struct(false)?;
                        s.comptime = true;
                        Some(Item::Struct(s))
                    }
                    TokenKind::KwType => {
                        self.bump();
                        let mut t = self.parse_type_decl(false)?;
                        t.comptime = true;
                        Some(Item::Type(t))
                    }
                    // [comptime-qualifier] `comptime qualifier Short(c: Char) for Field`.
                    TokenKind::KwQualifier => {
                        self.bump();
                        let mut q = self.parse_qualifier(false, QualSubject::Provenance)?;
                        q.comptime = true;
                        Some(Item::Qualifier(q))
                    }
                    _ => {
                        let found = self.peek_at(1).kind.describe();
                        self.error(messages::comptime_bound_after_comptime(&found), span);
                        None
                    }
                }
            }
            // [test-decl] `test "an empty heap pops nothing" { … }` — a test,
            // named by a string literal. Contextual for the same reason
            // `iter fn` is: `test` is an ordinary name everywhere else (a
            // variable, a module, `std.test` itself), and the string literal
            // in the next position is what makes the form unambiguous with no
            // lookahead beyond it.
            TokenKind::Ident(name)
                if name == "test"
                    && (matches!(self.peek_at(1).kind, TokenKind::Str(_))
                        || (matches!(&self.peek_at(1).kind, TokenKind::Ident(_))
                            && matches!(self.peek_at(2).kind, TokenKind::Str(_) | TokenKind::LParen))) =>
            {
                self.parse_test().map(Item::Test)
            }
            TokenKind::KwStruct => self.parse_struct(false).map(Item::Struct),
            // [net-noremote] `noremote struct S`, `noremote linear struct S`,
            // `noremote intrinsic type T`, `noremote type A = …`: the type
            // stays off the wire. The word is peeled and the declaration
            // parsed as usual, then flagged; anything but a type declaration
            // after it is an error naming what it is for.
            TokenKind::Ident(name)
                if name == NOREMOTE_MODIFIER
                    && matches!(
                        self.peek_at(1).kind,
                        TokenKind::KwStruct
                            | TokenKind::KwLinear
                            | TokenKind::KwIntrinsic
                            | TokenKind::KwType
                            | TokenKind::KwFn
                            | TokenKind::KwHandler
                            | TokenKind::KwEffect
                            | TokenKind::KwQualifier
                    ) || (name == NOREMOTE_MODIFIER
                        && matches!(&self.peek_at(1).kind, TokenKind::Ident(w) if w == OPAQUE_MODIFIER)) =>
            {
                let span = self.peek().span;
                self.bump();
                let item = self.parse_declaration()?;
                match item {
                    Item::Struct(mut d) => {
                        d.noremote = true;
                        Some(Item::Struct(d))
                    }
                    Item::Type(mut d) => {
                        d.noremote = true;
                        Some(Item::Type(d))
                    }
                    other => {
                        self.error(messages::net_noremote_not_before_type(), span);
                        Some(other)
                    }
                }
            }
            // [struct-opaque] `opaque struct S`, `opaque linear struct S`: the
            // fields are the declaring module's. Contextual, like `noremote`.
            TokenKind::Ident(name)
                if name == OPAQUE_MODIFIER
                    && matches!(self.peek_at(1).kind, TokenKind::KwStruct | TokenKind::KwLinear) =>
            {
                let span = self.peek().span;
                self.bump();
                let item = self.parse_declaration()?;
                match item {
                    Item::Struct(mut d) => {
                        d.opaque = true;
                        Some(Item::Struct(d))
                    }
                    other => {
                        self.error(messages::struct_opaque_not_before_struct(), span);
                        Some(other)
                    }
                }
            }
            // [linear-group] [obligation-spelling] `linear struct X { … }`:
            // the exactly-once obligation as a declaration modifier.
            TokenKind::KwLinear if matches!(self.peek_at(1).kind, TokenKind::KwStruct) => {
                self.bump();
                self.parse_struct(true).map(Item::Struct)
            }
            // [platform-type] `linear platform type HostIn`: a host handle with
            // an obligation.
            TokenKind::KwLinear if matches!(self.peek_at(1).kind, TokenKind::KwPlatform) => {
                self.bump();
                self.bump();
                if !self.at(&TokenKind::KwType) {
                    let found = self.kind().describe();
                    let span = self.peek().span;
                    self.error(messages::platform_type_linear_platform_not_type(&found), span);
                    return None;
                }
                self.parse_platform_type(false, true)
            }
            // [linear-group] `linear intrinsic type Reply<T>` — a linear
            // **opaque** type, the same modifier on the other declaration
            // form that can carry an obligation (user decision 2026-09-15).
            // The token's representation is the backend's business, so it has
            // no fields to make a `linear struct` of.
            TokenKind::KwLinear if matches!(self.peek_at(1).kind, TokenKind::KwIntrinsic) => {
                self.bump();
                self.bump();
                if !self.at(&TokenKind::KwType) {
                    let found = self.kind().describe();
                    let span = self.peek().span;
                    self.error(messages::linear_opaque_linear_intrinsic_not_type(&found), span);
                    return None;
                }
                self.parse_type_decl_linear(true, true).map(Item::Type)
            }
            TokenKind::KwQualifier => self
                .parse_qualifier(false, QualSubject::State)
                .map(Item::Qualifier),
            // [qual-subject] `provenance qualifier Q for T`: a claim about
            // where the handle came from, not about its contents.
            TokenKind::KwProvenance => {
                self.bump();
                if !self.at(&TokenKind::KwQualifier) {
                    let found = self.kind().describe();
                    let span = self.peek().span;
                    self.error(messages::syntax_expected_after_provenance(&found), span);
                    return None;
                }
                self.parse_qualifier(false, QualSubject::Provenance)
                    .map(Item::Qualifier)
            }
            // [platform-handler] `platform handler H for E`: a host
            // implementation of a Salvo effect.
            TokenKind::KwPlatform => {
                self.bump();
                self.parse_platform_rest(false)
            }
            // [platform-threadsafe] `threadsafe platform handler H for E`: the
            // host class is safe to enter concurrently, so the compiler shares
            // it without a lock on either backend. Contextual: `threadsafe`
            // is an ordinary name everywhere but directly before `platform`.
            TokenKind::Ident(name)
                if name == THREADSAFE_MODIFIER
                    && matches!(self.peek_at(1).kind, TokenKind::KwPlatform) =>
            {
                let span = self.peek().span;
                self.bump();
                self.bump();
                match self.kind() {
                    TokenKind::KwHandler | TokenKind::KwType => self.parse_platform_rest(true),
                    other => {
                        let found = other.describe();
                        self.error(
                            messages::platform_threadsafe_not_before_handler_or_type(&found),
                            span,
                        );
                        // A `platform fn` is recovered as one, so the one
                        // mistake is one diagnostic (it was re-read as a
                        // plain fn, and told to write `platform fn`).
                        if self.at(&TokenKind::KwFn) {
                            return self.parse_platform_rest(false);
                        }
                        None
                    }
                }
            }
            // [platform-iterable] `iterable platform type List<T> : Iter<self,
            // T>`. Contextual, like `threadsafe`.
            TokenKind::Ident(name)
                if name == ITERABLE_MODIFIER
                    && matches!(self.peek_at(1).kind, TokenKind::KwPlatform) =>
            {
                let span = self.peek().span;
                self.bump();
                self.bump();
                if !self.at(&TokenKind::KwType) {
                    let found = self.kind().describe();
                    self.error(messages::platform_iterable_not_before_type(&found), span);
                    // A `platform fn` or `handler` is recovered as one, as
                    // above.
                    if self.at(&TokenKind::KwFn) || self.at(&TokenKind::KwHandler) {
                        return self.parse_platform_rest(false);
                    }
                    return None;
                }
                let item = self.parse_platform_type(false, false)?;
                match item {
                    Item::Type(mut t) => {
                        t.iterable = true;
                        Some(Item::Type(t))
                    }
                    other => Some(other),
                }
            }
            TokenKind::KwEffect => self.parse_effect().map(Item::Effect),
            // [actor-effect-kind] `actor effect E { … }`: an actor protocol.
            // Contextual — at item level a bare identifier is otherwise a
            // parse error, which is what makes one token of lookahead enough
            // (the `iter fn` precedent).
            TokenKind::Ident(name)
                if name == ACTOR_MODIFIER && matches!(self.peek_at(1).kind, TokenKind::KwEffect) =>
            {
                self.bump();
                self.parse_effect_kinded(true).map(Item::Effect)
            }
            // [actor-effect-kind] The word every other language uses for this,
            // and the one this kind was spelled with until 2026-09-16. Worth a
            // diagnostic of its own rather than "expected item": `async` is
            // what an author will reach for, and the rename exists partly to
            // stop implying the colouring `async` carries elsewhere.
            TokenKind::Ident(name)
                if name == "async" && matches!(self.peek_at(1).kind, TokenKind::KwEffect) =>
            {
                let span = self.peek().span;
                self.error(messages::actor_effect_kind_async_effect(), span);
                self.bump();
                self.parse_effect_kinded(true).map(Item::Effect)
            }
            TokenKind::KwHandler => self.parse_handler(false).map(Item::Handler),
            // [qual-refn-scope] A top-level refinement is legal in the file
            // that declares what it states; resolution reads its owner from
            // the file's declarations and refuses one that is about nothing
            // the file declares.
            TokenKind::KwRefn => self.parse_refn().map(Item::Refn),
            // [fn-rename] A module-scoped name for one overload.
            TokenKind::KwRename => self.parse_rename().map(Item::Rename),
            TokenKind::KwFns => self.parse_fns_group().map(Item::Fns),
            // [ctor-fn] `constructor fn List.Mut.new<T>(…)`: contextual, as
            // `export` and `iter` are, and read only directly before `fn`.
            TokenKind::Ident(w) if w == CONSTRUCTOR_MODIFIER && matches!(self.peek_at(1).kind, TokenKind::KwFn) => {
                self.bump();
                let Some(Item::Fn(mut f)) = self.parse_declaration() else { return None };
                f.is_constructor = true;
                Some(Item::Fn(f))
            }
            // [ctor-fn] A comptime function is not a constructor: the head
            // is read as the comptime function it is, so the one mistake is
            // one diagnostic.
            TokenKind::Ident(w)
                if w == CONSTRUCTOR_MODIFIER
                    && matches!(&self.peek_at(1).kind, TokenKind::Ident(c) if c == COMPTIME_WORD)
                    && matches!(self.peek_at(2).kind, TokenKind::KwFn) =>
            {
                let span = self.peek().span;
                self.error(messages::ctor_fn_comptime(), span);
                self.bump();
                self.parse_declaration()
            }
            TokenKind::KwFn => {
                let f = self.parse_fn(false)?;
                // [decl-body] [platform-fn] A top-level `fn` without a body:
                // the host's to implement only when it says so.
                if f.body.is_none() && f.by.is_none() {
                    self.error(messages::platform_fn_missing_body(&f.name.name), f.span);
                }
                Some(Item::Fn(f))
            }
            _ => {
                let found = self.kind().describe();
                let span = self.peek().span;
                self.error(messages::syntax_expected_item(&found), span);
                None
            }
        }
    }

    fn parse_import(&mut self) -> Option<ImportDecl> {
        let start = self.expect(&TokenKind::KwImport)?.span;
        // [path-slash] `import std/json`: the modules of the path are
        // separated by `/`, and what follows a capitalized segment by `.`
        // (`import shop/Person.cmp`). The `.` between modules is the old
        // spelling, still read.
        let (mut path, module_mark) = match self.take_path() {
            Some((path, mark)) => (path, mark),
            None => (vec![self.ident()?], false),
        };
        if !module_mark {
            while self.eat(&TokenKind::Dot).is_some() {
                path.push(self.ident()?);
            }
        }
        let alias = if self.at(&TokenKind::KwAs) && self.same_line() {
            self.bump();
            Some(self.ident()?)
        } else {
            None
        };
        let end = alias
            .as_ref()
            .map(|a| a.span)
            .unwrap_or_else(|| path.last().unwrap().span);
        Some(ImportDecl {
            path,
            module_mark,
            alias,
            span: start.to(end),
        })
    }

    fn parse_type_decl(&mut self, intrinsic: bool) -> Option<TypeDecl> {
        self.parse_type_decl_linear(intrinsic, false)
    }

    /// [test-decl] `test "an empty heap pops nothing" { … }`.
    ///
    /// The name is a **literal**: the runner enumerates and filters tests
    /// (`salvo test --list`, a substring filter) without running anything, so
    /// an interpolated name has nothing to be known by and is refused here
    /// rather than half-supported.
    fn parse_test(&mut self) -> Option<TestDecl> {
        let docs = self.docs_here();
        let start = self.peek().span;
        self.bump(); // `test`
        // [test-kind] `test property(runs=200) "…"(params) { … }`: a kind
        // (any name; a `comptime fn` whose first parameter is a `Test` is
        // looked up where the test is expanded), its arguments written as
        // named arguments are (user decision 2026-11-05), then the name, then
        // the parameters. The parentheses may be left off when there are no
        // arguments.
        let mut kind: Option<Ident> = None;
        let mut args: Vec<(Ident, Expr)> = Vec::new();
        if matches!(self.kind(), TokenKind::Ident(_)) {
            kind = Some(self.ident()?);
            if self.at(&TokenKind::LParen) {
                self.args_touch();
                self.bump(); // (
                self.group_depth += 1;
                while !self.at(&TokenKind::RParen) && !self.at_eof() {
                    let Some(arg) = self.ident() else {
                        self.group_depth -= 1;
                        return None;
                    };
                    if self.expect(&TokenKind::Eq).is_none() {
                        self.group_depth -= 1;
                        return None;
                    }
                    let Some(value) = self.parse_expr() else {
                        self.group_depth -= 1;
                        return None;
                    };
                    args.push((arg, value));
                    if self.eat(&TokenKind::Comma).is_none() {
                        break;
                    }
                }
                self.group_depth -= 1;
                self.expect(&TokenKind::RParen)?;
            }
        }
        let name_token = self.peek().clone();
        let TokenKind::Str(parts) = &name_token.kind else {
            // Unreachable: the caller only dispatches here on a string
            // literal. Kept honest rather than panicking.
            let found = self.kind().describe();
            self.error(messages::test_decl_name_not_string(&found), name_token.span);
            return None;
        };
        let name = match parts.as_slice() {
            [] => String::new(),
            [StrPart::Text { text, .. }] => text.clone(),
            _ => {
                self.error(messages::test_decl_interpolated_name(), name_token.span);
                return None;
            }
        };
        let name_span = name_token.span;
        self.bump(); // the name
        // [test-kind] The parameters follow the name, as a fn's do.
        let mut params = Vec::new();
        if self.at(&TokenKind::LParen) {
            let (ps, groups) = self.parse_params()?;
            if let Some(g) = groups.first() {
                self.error(messages::test_kind_implicit_param(), g.span);
            }
            params = ps;
        }
        let body = self.parse_block()?;
        Some(TestDecl {
            docs,
            name,
            name_span,
            kind,
            args,
            params,
            span: start.to(body.span),
            body,
        })
    }

    /// [linear-group] `linear intrinsic type Reply<T>`: the obligation
    /// modifier on an opaque type. Only an `intrinsic type` may carry it —
    /// an alias is a name for another type, and the obligation belongs to
    /// the type itself.
    fn parse_type_decl_linear(&mut self, intrinsic: bool, linear: bool) -> Option<TypeDecl> {
        let docs = self.docs_here();
        let start = self.expect(&TokenKind::KwType)?.span;
        let name = self.ident_type("type")?;
        // [linear-container] A type declaration takes per-parameter `canbe`
        // opt-ins like a struct's: `intrinsic type List<T canbe linear>` is
        // what makes `List<Reply<T>>` a linear type and `List<Int>` a plain
        // one (user decision 2026-09-16).
        // [cmp-carry] [qual-value-arg] And value slots in a `(…)` block after
        // the generics, which is how a keyed container names the ordering or
        // hash its keys are kept by:
        // `intrinsic type SortedSet<T>(?cmp: (T, T) -> Int = cmp)`.
        self.row_ok = true;
        let (generics, generic_canbe, generic_not_canbe, mut fn_slots) = self.parse_generics_slots();
        let row = self.row_param.take();
        let (block_slots, value_slots) = self.parse_slot_block();
        fn_slots.extend(block_slots);
        for v in &value_slots {
            // [qual-depend] Value slots belong to qualifiers alone: a type's
            // values carry identities [cmp-carry], not claims about other
            // values.
            self.error(messages::qual_depend_value_slot_outside_qualifier(), v.span);
        }
        // `canbe Mut` — auto-qualifiers the type opts into
        // [type-canbe-mut] [qual-canbe-optin].
        let mut auto_qualifiers = Vec::new();
        if self.eat(&TokenKind::KwCanbe).is_some() {
            loop {
                auto_qualifiers.push(self.parse_type_ref()?);
                if self.eat(&TokenKind::Comma).is_none() {
                    break;
                }
            }
        }
        let alias = if self.eat(&TokenKind::Eq).is_some() {
            self.marked_ok = true;
            Some(self.parse_type()?)
        } else {
            None
        };
        // [union-root] A root belongs to a struct or to a named union: `type
        // Text(l) = View (Str in l) | Owned Str`. Any other type declaration's
        // bare slot name is refused and dropped.
        if !TypeDecl::alias_is_union(alias.as_ref()) {
            fn_slots = self.refuse_roots(fn_slots);
        }
        // [group-obligation] [obligation-by] The clause closes a type
        // declaration (comptime round 2, R-1): `type Source = A | B : ToStr<self>
        // by auto`, `intrinsic type List<T> canbe Mut : Hashed<self>`. Last,
        // because an alias has to be read before what it promises.
        let obligations = self.parse_obligations()?;
        if linear && alias.is_some() {
            self.error(messages::type_alias_linear_alias(), name.span);
        }
        // [qual-refn-type] An opaque type's optional body: its refinements,
        // nothing else. [type-union-body] A named union's: its fns, as a
        // struct body's, and its refinements. Any other alias has none.
        let mut fns = Vec::new();
        let mut refns = Vec::new();
        let mut body_end = None;
        if self.at(&TokenKind::LBrace) && self.same_line() {
            let open = self.bump().span;
            let named_union = TypeDecl::alias_is_union(alias.as_ref());
            if alias.is_some() && !named_union {
                // One mistake, one diagnostic: the body is skipped whole.
                self.error(messages::type_union_body_not_a_union(&name.name), open);
                self.skip_to_body_end();
            }
            while !self.at(&TokenKind::RBrace) && !self.at_eof() {
                if self.at(&TokenKind::KwRefn) {
                    refns.push(self.parse_refn()?);
                    continue;
                }
                if named_union {
                    if let Some(f) = self.parse_body_fn()? {
                        fns.push(f);
                        continue;
                    }
                }
                let found = self.kind().describe();
                let span = self.peek().span;
                if named_union {
                    self.error(messages::type_union_body_only_fns(&found), span);
                    // Skip to the next member, so the fns after the mistake
                    // are still declared: one mistake, one diagnostic. A `{`
                    // is counted by the skip, so that its `}` is not taken
                    // for the body's.
                    if !self.at(&TokenKind::LBrace) {
                        self.bump();
                    }
                    self.skip_to_body_member();
                    continue;
                }
                self.error(messages::qual_refn_type_only_refns(&found), span);
                // Skip to the body's own `}`: one mistake, one diagnostic.
                self.skip_to_body_end();
            }
            body_end = Some(self.expect(&TokenKind::RBrace)?.span);
        }
        let end = body_end.or_else(|| obligations
            .last()
            .map(|o| o.by.as_ref().map(|b| b.span).unwrap_or(o.group.span)))
            .or_else(|| alias.as_ref().map(|t| t.span()))
            .or_else(|| auto_qualifiers.last().map(|q| q.span))
            .unwrap_or(name.span);
        Some(TypeDecl {
            // [mod-export] Set by `parse_item`, which reads the modifier.
            exported: false,
            // [net-noremote] Set by `parse_declaration`, which peels the word.
            noremote: false,
            comptime: false,
            platform: false,
            threadsafe: false,
            iterable: false,
            docs,
            intrinsic,
            linear,
            name,
            generics,
            row,
            generic_canbe,
            generic_not_canbe,
            fn_slots,
            auto_qualifiers,
            alias,
            obligations,
            fns,
            refns,
            span: start.to(end),
        })
    }

    /// Skips to the `}` closing the body the parser is in, leaving it next:
    /// the recovery after a body member that cannot be read.
    fn skip_to_body_end(&mut self) {
        let mut depth = 0usize;
        while !self.at_eof() {
            if self.at(&TokenKind::LBrace) {
                depth += 1;
            } else if self.at(&TokenKind::RBrace) {
                if depth == 0 {
                    break;
                }
                depth -= 1;
            }
            self.bump();
        }
    }

    /// Skips to the next `fn` or `refn` of the body the parser is in, or to
    /// its closing `}`, leaving it next: the recovery after something a named
    /// union's body cannot hold [type-union-body].
    fn skip_to_body_member(&mut self) {
        let mut depth = 0usize;
        while !self.at_eof() {
            if self.at(&TokenKind::LBrace) {
                depth += 1;
            } else if self.at(&TokenKind::RBrace) {
                if depth == 0 {
                    break;
                }
                depth -= 1;
            } else if depth == 0 && (self.at(&TokenKind::KwFn) || self.at(&TokenKind::KwRefn)) {
                break;
            }
            self.bump();
        }
    }

    /// `<A, B, C>` — declaration-site generic parameters.
    fn parse_generics(&mut self) -> Vec<Ident> {
        let (generics, not_canbe) = self.parse_generics_not_canbe();
        for (ident, _) in &not_canbe {
            self.error(messages::linear_generics_canbe_type_param_unsupported(), ident.span);
        }
        generics
    }

    /// [generic-canbe-mut] An effect's or a handler's generics: plain type
    /// parameters, each of which may say `!canbe Mut` (no `canbe` opt-in,
    /// fn slot or effect variable).
    fn parse_generics_not_canbe(&mut self) -> (Vec<Ident>, Vec<(Ident, TypeRef)>) {
        let (generics, canbe, not_canbe, slots, effect_vars) = self.parse_generics_all();
        for (ident, _) in &canbe {
            self.error(messages::linear_generics_canbe_type_param_unsupported(), ident.span);
        }
        for e in &effect_vars {
            self.error(messages::effect_var_misplaced(), e.span);
        }
        for slot in &slots {
            // [cmp-carry] A fn slot belongs to a declaration whose *values*
            // can carry an identity — a qualifier or an intrinsic type. On a
            // fn the binder binds bare in the signature instead (the ordering round
            // decision 11): it is an indirect way of declaring a fn in the
            // parameter scope, so it does not belong in the generics list.
            let (name, span) = slot_name_span(slot);
            self.error(messages::cmp_carry_fn_slot_on_function(&name), span);
        }
        (generics, not_canbe)
    }

    /// [cmp-carry] A generics list that may declare **fn slots**:
    /// `<T, ?cmp: (T, T) -> Int = cmp>` — for a qualifier or an
    /// `intrinsic type`.
    fn parse_generics_slots(&mut self) -> (Vec<Ident>, Vec<(Ident, TypeRef)>, Vec<(Ident, TypeRef)>, Vec<SlotDecl>) {
        let (generics, canbe, not_canbe, slots, effect_vars) = self.parse_generics_all();
        for e in &effect_vars {
            self.error(messages::effect_var_misplaced(), e.span);
        }
        (generics, canbe, not_canbe, slots)
    }

    /// [effect-var] A struct's generics: slots, opt-ins, and effect variables.
    fn parse_struct_generics(&mut self) -> (Vec<Ident>, Vec<(Ident, TypeRef)>, Vec<(Ident, TypeRef)>, Vec<SlotDecl>, Vec<Ident>) {
        self.parse_generics_all()
    }

    /// Type parameters with optional per-parameter `canbe` opt-ins
    /// [linear-generics] [qual-canbe-optin]: `<T canbe linear, U>` — one
    /// `canbe` per parameter, several opt-ins joined by `|` (`T canbe
    /// linear | proj`; the comma separates parameters) — and
    /// [effect-var] effect variables, `[E]`.
    fn parse_generics_canbe(&mut self) -> (Vec<Ident>, Vec<(Ident, TypeRef)>, Vec<(Ident, TypeRef)>, Vec<Ident>) {
        let (generics, canbe, not_canbe, slots, effect_vars) = self.parse_generics_all();
        for slot in &slots {
            let (name, span) = slot_name_span(slot);
            self.error(messages::cmp_carry_fn_slot_misplaced(&name), span);
        }
        (generics, canbe, not_canbe, effect_vars)
    }

    fn parse_generics_all(&mut self) -> (Vec<Ident>, Vec<(Ident, TypeRef)>, Vec<(Ident, TypeRef)>, Vec<SlotDecl>, Vec<Ident>) {
        let mut generics = Vec::new();
        let mut canbe = Vec::new();
        let mut not_canbe = Vec::new();
        let mut slots: Vec<SlotDecl> = Vec::new();
        let mut effect_vars: Vec<Ident> = Vec::new();
        let row_ok = std::mem::take(&mut self.row_ok);
        self.row_param = None;
        if self.at(&TokenKind::Lt) {
            self.type_args_touch();
            self.group_depth += 1;
            self.bump();
            loop {
                if self.eat(&TokenKind::Gt).is_some() || self.at_eof() {
                    break;
                }
                // [union-row] `...E`: the row parameter. It is the last
                // parameter and a declaration has at most one.
                if self.at(&TokenKind::Ellipsis) {
                    let dots = self.bump().span;
                    if !row_ok {
                        self.error(messages::union_row_param_misplaced(), dots);
                    } else if self.row_param.is_some() {
                        self.error(messages::union_row_param_position(true), dots);
                    }
                    match self.ident_type_param("row parameter") {
                        Some(id) => {
                            if row_ok && self.row_param.is_none() {
                                self.row_param = Some(id.clone());
                            }
                            generics.push(id);
                        }
                        None => {
                            self.bump();
                            continue;
                        }
                    }
                    if self.eat(&TokenKind::Comma).is_none() {
                        if self.expect(&TokenKind::Gt).is_none() {
                            break;
                        }
                        break;
                    }
                    continue;
                }
                if self.row_param.is_some() {
                    let span = self.peek().span;
                    self.error(messages::union_row_param_position(false), span);
                }
                // [effect-var] `[E]`: a parameter ranging over a set of
                // effects. Kept in `generics` at its written position.
                if self.at(&TokenKind::LBracket) {
                    self.bump();
                    match self.ident_type_param("effect variable") {
                        Some(id) => {
                            if self.expect(&TokenKind::RBracket).is_none() {
                                break;
                            }
                            effect_vars.push(id.clone());
                            generics.push(id);
                        }
                        None => {
                            self.bump();
                            continue;
                        }
                    }
                    if self.eat(&TokenKind::Comma).is_none() {
                        if self.expect(&TokenKind::Gt).is_none() {
                            break;
                        }
                        break;
                    }
                    continue;
                }
                // [qual-value-arg] `?` in a `<…>` list is the old mixed
                // spelling: slots are declared in a `(…)` block after the
                // type generics (user decision 2026-09-23) —
                // `qualifier Sorted<T>(?cmp: (T, T) -> Int) for List<T>`.
                // Parsed as before for recovery; the error stops the build.
                if let Some(q) = self.eat(&TokenKind::Question).map(|t| t.span) {
                    self.error(messages::qual_value_arg_slot_in_generics(), q);
                    if self.at_type_name() {
                        match self.parse_type_ref() {
                            Some(group) => slots.push(SlotDecl::Group(group)),
                            None => {
                                self.bump();
                                continue;
                            }
                        }
                        if self.eat(&TokenKind::Comma).is_none() {
                            if self.expect(&TokenKind::Gt).is_none() {
                                break;
                            }
                            break;
                        }
                        continue;
                    }
                    match self.parse_fn_slot(q) {
                        Some(slot) => slots.push(SlotDecl::One(slot)),
                        None => {
                            self.bump();
                            continue;
                        }
                    }
                    if self.eat(&TokenKind::Comma).is_none() {
                        if self.expect(&TokenKind::Gt).is_none() {
                            break;
                        }
                        break;
                    }
                    continue;
                }
                match self.ident_type_param("generic parameter") {
                    Some(id) => {
                        if !slots.is_empty() {
                            // [cmp-carry] Slots trail the type parameters, as
                            // an implicit parameter trails the ordinary ones.
                            self.error(messages::cmp_carry_type_param_after_slot(), id.span);
                        }
                        // [linear-generics] One `canbe`, its opt-ins
                        // joined by `|`. A second `canbe` is a parse error.
                        // [proj-type-var] A type variable binds any type, and a
                        // signature sharing a place writes it as `T in ?root`.
                        // [generic-canbe-mut] `T !canbe Mut`: the variable
                        // never binds a type carrying `Mut`. Only `Mut`
                        // follows it, and it stands instead of `canbe`.
                        if self.at(&TokenKind::Bang) && matches!(self.peek_at(1).kind, TokenKind::KwCanbe) {
                            self.bump();
                            self.bump();
                            if let Some(q) = self.parse_type_ref() {
                                if q.name.name != "Mut" || !q.args.is_empty() {
                                    self.error(messages::generic_canbe_mut_not_mut(&q.to_string()), q.span);
                                }
                                not_canbe.push((id.clone(), q));
                            }
                        } else if self.eat(&TokenKind::KwCanbe).is_some() {
                            loop {
                                match self.parse_type_ref() {
                                    Some(q) => canbe.push((id.clone(), q)),
                                    None => break,
                                }
                                if self.eat(&TokenKind::Pipe).is_none() {
                                    break;
                                }
                            }
                            if self.at(&TokenKind::KwCanbe) {
                                // One error, then read on past the opt-in.
                                self.expect(&TokenKind::Pipe);
                                self.bump();
                                let _ = self.parse_type_ref();
                            }
                        }
                        generics.push(id);
                    }
                    None => {
                        self.bump();
                        continue;
                    }
                }
                if self.eat(&TokenKind::Comma).is_none() {
                    if self.expect(&TokenKind::Gt).is_none() {
                        break;
                    }
                    break;
                }
            }
            self.group_depth -= 1;
        }
        (generics, canbe, not_canbe, slots, effect_vars)
    }

    /// [qual-value-arg] The declaration-side **slot block** (user decision
    /// 2026-09-23): a round-bracket list after the type generics holding the
    /// declaration's value slots — `(?cmp: (T, T) -> Int)`, `(?Ordered<T>)` —
    /// for a qualifier or an `intrinsic type`. A `?`-led entry is an
    /// implicit (a fn slot or a group spread); an unprefixed `name: Type`
    /// entry is a **value slot** [qual-depend]
    /// (`qualifier KeyOf<K, V>(map: Map<K, V>) for K`), which only a
    /// qualifier may declare; constants join in a later step of the
    /// refinement-types sequence.
    fn parse_slot_block(&mut self) -> (Vec<SlotDecl>, Vec<ValueSlot>) {
        let mut slots = Vec::new();
        let mut values = Vec::new();
        if !self.at(&TokenKind::LParen) || !self.same_line() {
            return (slots, values);
        }
        self.args_touch();
        self.group_depth += 1;
        self.bump(); // (
        loop {
            if self.eat(&TokenKind::RParen).is_some() || self.at_eof() {
                break;
            }
            let Some(q) = self.eat(&TokenKind::Question).map(|t| t.span) else {
                // [qual-depend] An unprefixed entry declares a value slot:
                // `map: Map<K, V>`.
                let Some(name) = self.ident_value("slot") else {
                    self.bump();
                    continue;
                };
                // [proj-root-slot] A bare name is a root: `struct Pair<T,
                // U>(a, b)`. Before the fn slots, so a use reads its roots
                // off the front of the block.
                if self.at(&TokenKind::Comma) || self.at(&TokenKind::RParen) {
                    if slots.iter().any(|s| !matches!(s, SlotDecl::Root(_))) {
                        self.error(messages::proj_root_slot_after_slot(&name.name), name.span);
                    }
                    let at = slots.iter().take_while(|s| matches!(s, SlotDecl::Root(_))).count();
                    slots.insert(at, SlotDecl::Root(name));
                    if self.eat(&TokenKind::Comma).is_none() {
                        self.expect(&TokenKind::RParen);
                        break;
                    }
                    continue;
                }
                if self.expect(&TokenKind::Colon).is_none() {
                    continue;
                }
                let Some(ty) = self.parse_type() else {
                    continue;
                };
                let span = name.span.to(ty.span());
                values.push(ValueSlot { name, ty, span });
                if self.eat(&TokenKind::Comma).is_none() {
                    if self.expect(&TokenKind::RParen).is_none() {
                        break;
                    }
                    break;
                }
                continue;
            };
            // [cmp-carry] `?Ordered<T>` — a group spread, recognised by its
            // casing exactly as a parameter list's is [implicit-group].
            if self.at_type_name() {
                match self.parse_type_ref() {
                    Some(group) => slots.push(SlotDecl::Group(group)),
                    None => {
                        self.bump();
                        continue;
                    }
                }
            } else {
                match self.parse_fn_slot(q) {
                    Some(slot) => slots.push(SlotDecl::One(slot)),
                    None => {
                        self.bump();
                        continue;
                    }
                }
            }
            if self.eat(&TokenKind::Comma).is_none() {
                if self.expect(&TokenKind::RParen).is_none() {
                    break;
                }
                break;
            }
        }
        self.group_depth -= 1;
        (slots, values)
    }

    /// [proj-root-slot] [union-root] Roots belong to a struct or a named union:
    /// another type or a qualifier declaration's bare slot name is refused and
    /// dropped.
    fn refuse_roots(&mut self, slots: Vec<SlotDecl>) -> Vec<SlotDecl> {
        let mut kept = Vec::with_capacity(slots.len());
        for s in slots {
            match s {
                SlotDecl::Root(name) => self.error(messages::proj_root_slot_not_a_struct(&name.name), name.span),
                other => kept.push(other),
            }
        }
        kept
    }

    /// [cmp-carry] One fn slot, after its `?`: `cmp: (T, T) -> Int = cmp`.
    fn parse_fn_slot(&mut self, question: Span) -> Option<FnSlot> {
        let name = self.ident_value("function slot")?;
        self.expect(&TokenKind::Colon)?;
        let ty = self.parse_type()?;
        let ty_span = ty.span();
        if !matches!(ty, Type::Fn { .. }) {
            // The same requirement an implicit parameter has, for the same
            // reason: what fills it is a function [implicit-param].
            self.error(messages::cmp_carry_slot_not_fn_type(&ty, &name.name), ty.span());
        }
        // [cmp-carry] No `= default`: the slot's **name** is what an unwritten
        // one resolves by, exactly as an implicit parameter's is
        // [implicit-resolve]. Writing one would restate the mechanism, so the
        // form does not exist.
        Some(FnSlot {
            name,
            ty,
            span: question.to(ty_span),
        })
    }

    /// A selector after `@`: a type name (`Person`) or a dotted module path
    /// (`std.core.list`), kept as one identifier whose name holds the dots.
    fn ident_dotted_path(&mut self) -> Option<Ident> {
        let first = self.ident()?;
        let mut name = first.name.clone();
        let mut span = first.span;
        while self.at(&TokenKind::Dot) {
            self.bump();
            let next = self.ident()?;
            name.push('.');
            name.push_str(&next.name);
            span = span.to(next.span);
        }
        Some(Ident { name, span })
    }

    fn parse_struct(&mut self, linear: bool) -> Option<StructDecl> {
        let docs = self.docs_here();
        let start = self.expect(&TokenKind::KwStruct)?.span;
        let name = self.ident_type("struct")?;
        // [linear-generics] Structs take per-parameter `canbe` opt-ins too
        // (user decision 2026-09-12): `struct Box<T canbe linear>` is the
        // conditional-container declaration.
        // [struct-slot] And fn slots, as a type declaration has them
        // [cmp-carry]: `struct Map<K, V>(?hash: (K) -> Long, ?eq: (K, K) ->
        // Bool)`.
        let (generics, generic_canbe, generic_not_canbe, mut fn_slots, effect_generics) = self.parse_struct_generics();
        let (block_slots, value_slots) = self.parse_slot_block();
        fn_slots.extend(block_slots);
        for v in &value_slots {
            self.error(messages::qual_depend_value_slot_outside_qualifier(), v.span);
        }
        // `: Next<self, Str>` — obligation groups this type satisfies
        // [group-obligation]. Before `canbe`, because `:` states what the
        // type must *provide* while `canbe` states what it may be qualified
        // as.
        let obligations = self.parse_obligations()?;
        // `canbe Mut` — auto-qualifiers the struct opts into
        // [struct-mut] [qual-canbe-optin].
        let mut auto_qualifiers = Vec::new();
        if self.eat(&TokenKind::KwCanbe).is_some() {
            loop {
                auto_qualifiers.push(self.parse_type_ref()?);
                if self.eat(&TokenKind::Comma).is_none() {
                    break;
                }
            }
        }
        self.expect(&TokenKind::LBrace)?;
        let mut fields = Vec::new();
        let mut fns = Vec::new();
        let mut refns = Vec::new();
        while !self.at(&TokenKind::RBrace) && !self.at_eof() {
            // [fn-attached] A `fn` inside the body is **declared on** the
            // struct: it travels with the type, and its visibility is the
            // type's.
            if let Some(f) = self.parse_body_fn()? {
                fns.push(f);
                continue;
            }
            // [qual-refn-type] The type's author refining its own functions
            // for a generic claim.
            if self.at(&TokenKind::KwRefn) {
                refns.push(self.parse_refn()?);
                continue;
            }
            fields.push(self.parse_field_decl(false)?);
            self.eat(&TokenKind::Comma);
        }
        let end = self.expect(&TokenKind::RBrace)?.span;
        Some(StructDecl {
            // [comptime-qualifier] Set by `parse_item`, which reads them.
            annotations: Vec::new(),
            // [mod-export] Set by `parse_item`, which reads the modifier.
            exported: false,
            // [net-noremote] Set by `parse_declaration`, which peels the word.
            noremote: false,
            // [comptime-fields] Set by `parse_declaration` too.
            comptime: false,
            docs,
            name,
            fns,
            refns,
            generics,
            generic_canbe,
            generic_not_canbe,
            fn_slots,
            effect_generics,
            obligations,
            auto_qualifiers,
            fields,
            linear,
            // [struct-opaque] Set by `parse_declaration`, which peels the word.
            opaque: false,
            message_arm: None,
            union_arm: None,
            span: start.to(end),
        })
    }

    /// [fn-attached] [type-union-body] A function written inside a struct's or
    /// a named union's body: `Some(fn)` when one starts here, `None` when the
    /// body goes on with something else. The two bodies take the same fns
    /// because they are the same declaration — a function declared on its type.
    fn parse_body_fn(&mut self) -> Option<Option<FnDecl>> {
        // [fn-attached] An inner fn's visibility *is* the type's, so writing
        // `export` on one says something the language does not let it say.
        if self.at_word(EXPORT_MODIFIER) && matches!(self.peek_at(1).kind, TokenKind::KwFn) {
            let sp = self.peek().span;
            self.error(messages::fn_attached_export_inside_body(), sp);
            self.bump();
        }
        // [comptime-bound] A concrete `compfn` inside the body: its own single
        // instantiation, declared on the type like any inner fn (comptime
        // round 2, 12.1).
        if self.at_word(COMPTIME_WORD) && matches!(self.peek_at(1).kind, TokenKind::KwFn) {
            return Some(Some(self.parse_compfn()?));
        }
        if self.at_fn_start() {
            return Some(Some(self.parse_body_member_fn(false)?));
        }
        Some(None)
    }

    /// `: Next<self, Str>, Ordered<self> by auto` — the obligation clause a
    /// struct or type declaration carries [group-obligation], each entry
    /// optionally saying where its members are stamped from [obligation-by].
    /// Answers an empty list when there is no `:`.
    fn parse_obligations(&mut self) -> Option<Vec<Obligation>> {
        let mut obligations = Vec::new();
        if self.eat(&TokenKind::Colon).is_none() {
            return Some(obligations);
        }
        loop {
            let group = self.parse_type_ref()?;
            let by = self.parse_by()?;
            obligations.push(Obligation { by, group });
            if self.eat(&TokenKind::Comma).is_none() {
                break;
            }
        }
        Some(obligations)
    }

    /// [obligation-by] [fn-by] The optional `by auto` / `by json` / `by
    /// my_compfn` clause: a lowercase dotted path. Same-line, like every
    /// trailing clause.
    fn parse_by(&mut self) -> Option<Option<ByRef>> {
        if !(self.at_word(BY_WORD) && self.same_line()) {
            return Some(None);
        }
        let start = self.bump().span;
        // [path-slash] `by auto/` is the module `auto`, `by mymod/auto` the
        // comptime fn `auto` of the module `mymod`.
        if self.at_path() {
            let (mut segs, trailing) = self.take_path()?;
            let last = segs.last()?.span;
            if trailing {
                let slash = Span::new(last.end, last.end + 1);
                return Some(Some(ByRef { path: segs, at: Some(ByAt::Module(slash)), span: start.to(slash) }));
            }
            let name = segs.pop()?;
            let span = start.to(name.span);
            return Some(Some(ByRef { path: vec![name], at: Some(ByAt::Fn(segs)), span }));
        }
        // [obligation-by] `by @auto`: a leading `@` says the path is a module
        // (a module stands on the right of `@`, as in `size@list`).
        let mut at = None;
        if self.at(&TokenKind::At) && self.same_line() {
            let sp = self.bump().span;
            at = Some(ByAt::Module(sp));
        }
        let mut path = vec![self.ident_value("scope after `by`")?];
        while self.at(&TokenKind::Dot)
            && matches!(&self.peek_at(1).kind, TokenKind::Ident(n) if n.starts_with(|c: char| c.is_lowercase()))
        {
            self.bump();
            path.push(self.ident()?);
        }
        let mut end = path.last().map(|p| p.span).unwrap_or(start);
        // `by auto@mymod`: the comptime fn `auto` of module `mymod`.
        if self.at(&TokenKind::At) && self.same_line() {
            let at_span = self.bump().span;
            if at.is_some() {
                self.error(messages::obligation_by_double_at(), at_span);
                return None;
            }
            let mut sel = vec![self.ident_value("module after `@`")?];
            while self.at(&TokenKind::Dot)
                && matches!(&self.peek_at(1).kind, TokenKind::Ident(n) if n.starts_with(|c: char| c.is_lowercase()))
            {
                self.bump();
                sel.push(self.ident()?);
            }
            end = sel.last().map(|p| p.span).unwrap_or(end);
            at = Some(ByAt::Fn(sel));
        }
        let span = start.to(end);
        Some(Some(ByRef { path, at, span }))
    }

    /// [comptime-bound] `compfn cmp<struct T>(a: T, b: T) -> Int => a, b { … }`:
    /// a `fn` in every respect but two — the generics take a **kind bound**
    /// (`<struct T>` or `<union T>`, at most one parameter), and the body is
    /// parsed with the comptime syntax enabled. A `compfn` with no generics is
    /// concrete: its own single instantiation.
    fn parse_compfn(&mut self) -> Option<FnDecl> {
        let docs = self.docs_here();
        let start = self.expect_word(COMPTIME_WORD)?;
        // [comptime-eval-fns] `comptime intrinsic fn size<T>(xs: List<T>) ->
        // Int`: a compile-time function the expansion implements, callable
        // in a head and nowhere else.
        let intrinsic = self.eat(&TokenKind::KwIntrinsic).is_some();
        self.expect(&TokenKind::KwFn)?;
        // [fn-dotted-head] The head may name a namespace, `comptime fn
        // Struct.cmp<T is Struct>`: the lowercase-name rule is the last
        // segment's.
        let name = if self.at_dotted_head() { self.parse_dotted_head()? } else { self.ident_value("comptime fn")? };
        let mut bound = None;
        // `<T is Struct>` / `<T is Union>` / `<T is Tuple>` is a kind bound — a stamped fn.
        // Any other `<…>` is an ordinary generics list, read with the rest
        // of the signature: an expanded-in-place fn may be generic, and
        // stays so (user decision 2026-10-20) [comptime-generic-fn].
        if self.at(&TokenKind::Lt) && matches!(self.peek_at(2).kind, TokenKind::KwIs) {
            self.type_args_touch();
            self.group_depth += 1;
            self.bump();
            // `<T is Struct>` / `<T is Union>`: the bound names an arm of
            // `std.core.comptime`'s `Kind`, spelled as the narrowing it is — the
            // same `is` a `[when field.type]` arm tests (user decision
            // 2026-09-29).
            let param = self.ident_type_param("type parameter")?;
            if self.expect(&TokenKind::KwIs).is_none() {
                self.group_depth -= 1;
                return None;
            }
            let kind_span = self.peek().span;
            let kind = match self.kind() {
                TokenKind::Ident(n) if n == crate::known::COMPTIME_STRUCT => CompKind::Struct,
                TokenKind::Ident(n) if n == crate::known::COMPTIME_UNION => CompKind::Union,
                // [comptime-tuple]
                TokenKind::Ident(n) if n == crate::known::COMPTIME_TUPLE => CompKind::Tuple,
                other => {
                    let found = other.describe();
                    self.error(messages::comptime_bound_unbounded_param(&found), kind_span);
                    self.group_depth -= 1;
                    return None;
                }
            };
            self.bump();
            if self.at(&TokenKind::Comma) {
                let sp = self.peek().span;
                self.error(messages::comptime_bound_param_count(), sp);
            }
            self.group_depth -= 1;
            self.expect(&TokenKind::Gt)?;
            bound = Some((kind, param));
        }
        // The rest is a fn signature and body, with the comptime syntax on.
        let saved = std::mem::replace(&mut self.in_compfn, true);
        let fake_fn_span = start;
        let rest = self.parse_fn_rest(fake_fn_span, name, None, Vec::new(), Default::default(), docs, intrinsic, FnFlavor::Plain);
        self.in_compfn = saved;
        let mut f = rest?;
        if let Some((_, param)) = &bound {
            f.generics = vec![param.clone()];
        }
        f.intrinsic = intrinsic;
        if intrinsic && (f.body.is_some() || bound.is_some()) {
            self.error(messages::comptime_eval_fns_intrinsic_shape(&f.name.name), f.span);
        }
        if f.body.is_none() && f.by.is_none() && !intrinsic {
            self.error(messages::comptime_bound_missing_body(&f.name.name), f.span);
        }
        if f.by.is_some() {
            self.error(messages::comptime_bound_says_by(&f.name.name), f.span);
        }
        f.compfn = Some(CompFn {
            bound,
            span: start,
        });
        Some(f)
    }

    /// Consumes a contextual word, answering its span.
    fn expect_word(&mut self, word: &str) -> Option<Span> {
        if self.at_word(word) {
            return Some(self.bump().span);
        }
        let found = self.kind().describe();
        let span = self.peek().span;
        self.error(messages::syntax_expected_word(word, &found), span);
        None
    }

    /// `name: Type (= default)?`, or — when `allow_inferred` — `name = value`
    /// with the type inferred from the initializer [handler-state-infer]. The inferred
    /// form is for `state { … }` blocks only (handlers and `iter fn`s); a
    /// struct field or qualifier override always writes its type.
    fn parse_field_decl(&mut self, allow_inferred: bool) -> Option<FieldDecl> {
        // [doc-comment] A field that does not open its line (one of a one-line
        // `struct S { f: T }`) has no docs: the run above the line is the
        // struct's.
        let at = self.peek().span.start;
        let line_start = self.line_starts[self.line_of(at) as usize] as usize;
        let opens_line = self.source.get(line_start..at as usize).is_none_or(|before| before.trim().is_empty());
        let docs = if opens_line { self.docs_here() } else { Vec::new() };
        // [comptime-qualifier] `Short('p') port: Int`: comptime qualifiers
        // before the field's name. A field name is lowercase [name-casing],
        // so an uppercase name here can only be one.
        let mut annotations = Vec::new();
        while matches!(&self.kind(), TokenKind::Ident(n) if n.starts_with(|c: char| c.is_uppercase()))
            && !matches!(self.peek_at(1).kind, TokenKind::Colon | TokenKind::Eq)
        {
            annotations.push(self.parse_type_ref()?);
        }
        if allow_inferred {
            if let Some(a) = annotations.first() {
                self.error(messages::comptime_qualifier_on_state_field(), a.span);
            }
        }
        // [comptime-fields] `type` is a keyword, and `Field.type` is the one
        // field spelled with it — the projection a comptime body reads as
        // `field.type`. Accepted as a field name here so `std.core.comptime` can
        // declare what the body reads.
        let name = if self.at(&TokenKind::KwType) && matches!(self.peek_at(1).kind, TokenKind::Colon) {
            let span = self.bump().span;
            Ident {
                name: "type".to_string(),
                span,
            }
        } else {
            self.ident_value("field")?
        };
        // [handler-state-infer] `name = value` in a state block: no annotation, the
        // type is the initializer's. Recognised by an `=` where a `:` would
        // otherwise be.
        if allow_inferred && self.at(&TokenKind::Eq) {
            self.bump(); // `=`
            let value = self.parse_expr()?;
            let span = name.span.to(value.span());
            return Some(FieldDecl {
                docs,
                annotations,
                name,
                ty: None,
                canbe_mut: false,
                default: Some(value),
                span,
            });
        }
        self.expect(&TokenKind::Colon)?;
        let ty = self.parse_type()?;
        // [struct-field-canbe-mut] `name: T canbe Mut` (user decision 2026-10-20; it
        // was `name: canbe Mut T`): written after the type, as a declaration's
        // own `canbe Mut` is after its name. Only `Mut` may follow, since it is
        // the one auto-qualifier a struct value carries.
        let canbe_mut = if self.at(&TokenKind::KwCanbe) && self.same_line() {
            self.bump();
            let q = self.ident_type("`Mut`")?;
            if q.name != "Mut" {
                self.error(messages::struct_field_canbe_mut_not_mut(&q.name), q.span);
            }
            true
        } else {
            false
        };
        let default = if self.eat(&TokenKind::Eq).is_some() {
            Some(self.parse_expr()?)
        } else {
            None
        };
        let end = default
            .as_ref()
            .map(|e| e.span())
            .unwrap_or_else(|| ty.span());
        let span = name.span.to(end);
        Some(FieldDecl {
            docs,
            annotations,
            name,
            ty: Some(ty),
            canbe_mut,
            default,
            span,
        })
    }

    fn parse_qualifier(
        &mut self,
        intrinsic: bool,
        subject: QualSubject,
    ) -> Option<QualifierDecl> {
        let docs = self.docs_here();
        let start = self.expect(&TokenKind::KwQualifier)?.span;
        let name = self.ident_type("qualifier")?;
        // [cmp-carry] [qual-value-arg] `qualifier Sorted<T>(?cmp: (T, T) ->
        // Int)`: type generics in `<…>`, value slots in the `(…)` block —
        // which is how a structure *holds* an ordering, and [qual-depend]
        // how a claim names the value it depends on.
        let (generics, generic_canbe, generic_not_canbe, mut fn_slots) = self.parse_generics_slots();
        let (block_slots, value_slots) = self.parse_slot_block();
        let block_slots = self.refuse_roots(block_slots);
        fn_slots.extend(block_slots);
        self.expect(&TokenKind::KwFor)?;
        let of = self.parse_type()?;
        // [qual-no-with] The `with` compatibility clause is retired (user
        // decision 2026-10-12): qualifiers compose freely, so there is no
        // allowlist to declare. A `with` here is no longer a qualifier
        // clause (the keyword survives for `use … with …`).
        let mut field_overrides = Vec::new();
        let mut fns = Vec::new();
        let mut refns = Vec::new();
        let mut has_body = false;
        let mut end = of.span();
        if self.at(&TokenKind::LBrace) && self.same_line() {
            has_body = true;
            self.bump();
            while !self.at(&TokenKind::RBrace) && !self.at_eof() {
                if self.at_fn_start() {
                    fns.push(self.parse_body_member_fn(false)?);
                } else if self.at(&TokenKind::KwRefn) {
                    // [qual-refn] A refinement of a function this
                    // qualifier does not own.
                    refns.push(self.parse_refn()?);
                } else {
                    let field = self.parse_field_decl(false)?;
                    if let Some(a) = field.annotations.first() {
                        self.error(messages::comptime_qualifier_on_field_override(), a.span);
                    }
                    field_overrides.push(field);
                    self.eat(&TokenKind::Comma);
                }
            }
            end = self.expect(&TokenKind::RBrace)?.span;
        }
        Some(QualifierDecl {
            // [mod-export] Set by `parse_item`, which reads the modifier.
            exported: false,
            docs,
            intrinsic,
            subject,
            name,
            generics,
            generic_canbe,
            generic_not_canbe,
            fn_slots,
            value_slots,
            of,
            field_overrides,
            fns,
            refns,
            has_body,
            comptime: false,
            span: start.to(end),
        })
    }

    /// `refn add(list: Mut List<T>, elem: T) => list: +NonEmpty`
    /// [qual-refn].
    ///
    /// Narrower than a `fn` by construction: no body, no effect list, no
    /// return type, and a deduction list that can only add and remove
    /// qualifiers. Each of the three omissions is a diagnostic naming the
    /// reason rather than a bare parse error, since each is a plausible
    /// thing to try.
    /// [fn-rename] `rename fn add2 = add(a: Int, b: Int)`.
    ///
    /// The parameter list is there to pick one overload, so it repeats the
    /// parameters exactly — same names, same types [qual-refn-match]. What it
    /// may *not* repeat is anything that plays no part in selection: an
    /// effect list, a deduction list, or a return type. Each is reported by
    /// name, since writing one is a reasonable guess about how this works.
    fn parse_rename(&mut self) -> Option<RenameDecl> {
        let docs = self.docs_here();
        let start = self.expect(&TokenKind::KwRename)?.span;
        self.expect(&TokenKind::KwFn)?;
        let name = self.ident_value("renamed function")?;
        self.expect(&TokenKind::Eq)?;
        let target = self.ident_value("function")?;
        let generics = self.parse_generics();
        let (params, implicit_groups) = self.parse_params()?;
        // [implicit-param] Implicits play no part in selection either, so a
        // group spread here is the same mistake as an effect list.
        if !implicit_groups.is_empty() {
            let span = name.span;
            self.error(messages::fn_rename_implicit_group(&name.name), span);
            return None;
        }
        let params_end = params
            .last()
            .map(|p| p.span)
            .unwrap_or(target.span);
        if (self.at(&TokenKind::LBracket) || self.at(&TokenKind::FatArrow)) && self.same_line() {
            let span = self.peek().span;
            self.error(messages::fn_rename_effects_or_deductions(&name.name), span);
            return None;
        }
        if self.at(&TokenKind::Arrow) && self.same_line() {
            let span = self.peek().span;
            self.error(messages::fn_rename_return_type(&name.name), span);
            return None;
        }
        Some(RenameDecl {
            docs,
            name,
            target,
            generics,
            params,
            span: start.to(params_end),
        })
    }

    fn parse_refn(&mut self) -> Option<RefnDecl> {
        let docs = self.docs_here();
        let start = self.expect(&TokenKind::KwRefn)?.span;
        // [path-slash] `refn core/list/size(…)`: the module before the name.
        let (name, path_at) = match self.path_name() {
            Some(Some((name, module))) => (name, Some(module)),
            // [fn-dotted-head] `refn Deque.replace(…)`: a namespace in the
            // target narrows the functions it considers.
            Some(None) if self.at_dotted_head() => (self.parse_dotted_head()?, None),
            Some(None) => (self.ident_value("refinement")?, None),
            None => return None,
        };
        // [qual-refn-match] An optional `@module` selector scopes the match.
        let at = if path_at.is_some() {
            path_at
        } else if self.at(&TokenKind::At) && self.same_line() {
            self.bump();
            self.ident_dotted_path()
        } else {
            None
        };
        let generics = self.parse_generics();
        // [qual-refn-match] A refn's parameter list may end with `*`, which
        // matches all remaining parameters of a candidate. Parsed here (not
        // via `parse_params`) so the wildcard is allowed.
        self.args_touch();
        self.expect(&TokenKind::LParen)?;
        self.group_depth += 1;
        let mut params = Vec::new();
        let mut wildcard = false;
        while !self.at(&TokenKind::RParen) && !self.at_eof() {
            if self.at(&TokenKind::Star) {
                self.bump();
                wildcard = true;
                break;
            }
            let pname = self.ident()?;
            self.expect(&TokenKind::Colon)?;
            let ty = self.parse_type()?;
            let pspan = pname.span.to(ty.span());
            params.push(Param {
                annotations: Vec::new(),
                name: pname,
                ty,
                variadic: false,
                implicit: false,
                default: None,
                span: pspan,
            });
            if self.eat(&TokenKind::Comma).is_none() {
                break;
            }
        }
        self.group_depth -= 1;
        self.expect(&TokenKind::RParen)?;
        // An effect list here is the most likely mistake: a refinement
        // states what is *known* after a call, and a function's effects
        // belong to the function.
        if self.at(&TokenKind::LBracket) {
            let span = self.peek().span;
            self.error(messages::qual_refn_effects(&name.name), span);
            return None;
        }
        // [deduce-conditional] A refn may carry a `-> subject is Q` response
        // (6c): it applies the conditional claim to each matched Bool fn.
        // Any *other* `->` (a return type) is still refused.
        let mut response = None;
        if self.at(&TokenKind::Arrow) {
            let is_cond = self.same_line()
                && {
                    // `-> ident (is | !is) …`
                    matches!(self.peek_at(1).kind, TokenKind::Ident(_))
                        && (matches!(self.peek_at(2).kind, TokenKind::KwIs)
                            || (matches!(self.peek_at(2).kind, TokenKind::Bang)
                                && matches!(self.peek_at(3).kind, TokenKind::KwIs)))
                };
            if !is_cond {
                let span = self.peek().span;
                self.error(
                    messages::qual_refn_return_type(
                        &name.name,
                        params.first().map(|p| p.name.name.as_str()).unwrap_or("param"),
                    ),
                    span,
                );
                return None;
            }
            self.bump();
            let mut responses = Vec::new();
            loop {
                let subject = self.ident()?;
                let negated = if self.at(&TokenKind::Bang) {
                    self.bump();
                    self.op_touch("!is");
                    true
                } else {
                    false
                };
                self.expect(&TokenKind::KwIs)?;
                let qual = self.parse_type_ref()?;
                let span = subject.span.to(qual.span);
                responses.push(ConditionalResponse { subject, negated, qual, span });
                if !(self.at(&TokenKind::AmpAmp) && self.same_line()) {
                    break;
                }
                self.bump();
            }
            response = Some(responses);
        }
        // [qual-refn] The `=>` deduction clause is optional when a response
        // clause is present; otherwise a refn must state something.
        let deductions = if self.at(&TokenKind::FatArrow) {
            self.bump();
            self.parse_refn_deduction_list()?
        } else if response.is_some() {
            Vec::new()
        } else {
            let span = self.peek().span;
            self.error(
                messages::qual_refn_missing_deductions(
                    &name.name,
                    params.first().map(|p| p.name.name.as_str()).unwrap_or("param"),
                ),
                span,
            );
            return None;
        };
        let end = deductions
            .last()
            .map(|d| d.span)
            .or_else(|| response.as_ref().and_then(|r| r.last()).map(|r| r.span))
            .unwrap_or(start);
        Some(RefnDecl {
            docs,
            name,
            at,
            generics,
            params,
            wildcard,
            deductions,
            response,
            span: start.to(end),
        })
    }

    /// `=> list: +NonEmpty`, `=> list: -Sorted`, `=> a: +P, b: -Q`
    /// [qual-refn]: every entry is a set of additions and removals, so a
    /// plain (exhaustive) name or `Never` is rejected — a refinement
    /// never decides whether a parameter is kept.
    fn parse_refn_deduction_list(&mut self) -> Option<Vec<RefnDeduction>> {
        let mut entries: Vec<RefnDeduction> = Vec::new();
        loop {
            let param = self.ident()?;
            let mut end = param.span;
            let mut add: Vec<TypeRef> = Vec::new();
            let mut remove: Vec<TypeRef> = Vec::new();
            let mut preserve: Vec<TypeRef> = Vec::new();
            if self.eat(&TokenKind::Colon).is_none() {
                self.error(messages::qual_refn_empty_entry(&param.name), param.span);
            }
            loop {
                // [qual-preserve] `preserve Q`: the call does not invalidate
                // the dependent claims other values hold about this
                // parameter. Contextual, like `defer` in a deduction entry.
                if self.at_word("preserve")
                    && matches!(&self.peek_at(1).kind, TokenKind::Ident(n) if n.starts_with(|c: char| c.is_uppercase()))
                {
                    self.bump();
                    while self.at_type_name() {
                        let Some(r) = self.parse_type_ref() else { break };
                        end = r.span;
                        preserve.push(r);
                    }
                    continue;
                }
                let plus = self.at(&TokenKind::Plus);
                let minus = self.at(&TokenKind::Minus);
                if !plus && !minus {
                    // On the same line: the next declaration of a file begins one.
                    if self.at_ident() && self.same_line() {
                        // A plain name would be the exhaustive form, which
                        // decides keptness — not a refinement's business.
                        let r = self.parse_type_ref()?;
                        self.error(messages::qual_refn_unsigned_qualifier(&r.name.name), r.span);
                        end = r.span;
                        continue;
                    }
                    break;
                }
                self.bump();
                if !self.at_ident() {
                    break;
                }
                let Some(r) = self.parse_type_ref() else { break };
                end = r.span;
                if plus {
                    add.push(r);
                } else {
                    remove.push(r);
                }
            }
            entries.push(RefnDeduction {
                span: param.span.to(end),
                param,
                add,
                remove,
                preserve,
            });
            if self.eat(&TokenKind::Comma).is_none() {
                break;
            }
        }
        Some(entries)
    }

    /// [effect-alias] `effects IO = [Console, Fs, Streams]` — the caller is
    /// positioned on the `effects` identifier.
    fn parse_effect_alias(&mut self) -> Option<EffectAliasDecl> {
        let docs = self.docs_here();
        let start = self.bump().span; // `effects`
        let name = self.ident_type("effect alias")?;
        self.expect(&TokenKind::Eq)?;
        let effects = self.parse_effect_list()?;
        let end = effects.last().map(|e| match e {
            EffectRef::Use(s) | EffectRef::Spawn(s) => *s,
            EffectRef::Effect(r) | EffectRef::Claimed { effect: r, .. } => r.span,
        }).unwrap_or(name.span);
        Some(EffectAliasDecl {
            exported: false,
            docs,
            name,
            effects,
            span: start.to(end),
        })
    }

    fn parse_effect(&mut self) -> Option<EffectDecl> {
        self.parse_effect_kinded(false)
    }

    /// [actor-effect-kind] `actor effect E { … }` — an actor protocol. The
    /// modifier is **contextual** (`actor` followed by `effect`), like every
    /// other word this phase added: nothing is reserved, so `actor` stays a
    /// legal name. There is deliberately no `actor fn` — the phase decided
    /// against colouring — so this is the only place the word appears.
    fn parse_effect_kinded(&mut self, is_actor: bool) -> Option<EffectDecl> {
        let docs = self.docs_here();
        let start = self.expect(&TokenKind::KwEffect)?.span;
        let name = self.ident_type("effect")?;
        self.row_ok = true;
        let (generics, generic_not_canbe) = self.parse_generics_not_canbe();
        let row = self.row_param.take();
        // [effect-prereq] `effect Fs [Streams] { … }` — the dependency-list
        // spelling a handler already uses for "needs this from the scope".
        let prereqs = if self.at(&TokenKind::LBracket) {
            self.parse_effect_list()?
        } else {
            Vec::new()
        };
        self.expect(&TokenKind::LBrace)?;
        let mut fns = Vec::new();
        while !self.at(&TokenKind::RBrace) && !self.at_eof() {
            fns.push(self.parse_body_member_fn(true)?);
        }
        let end = self.expect(&TokenKind::RBrace)?.span;
        Some(EffectDecl {
            // [mod-export] Set by `parse_item`, which reads the modifier.
            exported: false,
            docs,
            is_actor,
            name,
            generics,
            row,
            generic_not_canbe,
            prereqs,
            fns,
            span: start.to(end),
        })
    }

    /// `fns Field<T> { fn add(a: T, b: T) -> T ... }` [implicit-group]: a
    /// named bundle of implicit parameters. Shaped like an effect
    /// declaration, because it is the same thing — a set of function
    /// signatures — but supplied by *resolution* rather than by a handler.
    fn parse_fns_group(&mut self) -> Option<FnsDecl> {
        let docs = self.docs_here();
        let start = self.expect(&TokenKind::KwFns)?.span;
        let name = self.ident_type("fns group")?;
        // [effect-var] A group may declare effect variables, as a fn does.
        let (generics, canbe, not_canbe, effect_generics) = self.parse_generics_canbe();
        for (ident, _) in canbe.iter().chain(&not_canbe) {
            self.error(messages::linear_generics_canbe_type_param_unsupported(), ident.span);
        }
        // [implicit-with] The group's own clause, before the body: `fns
        // Hashed<T> => eq with hash { … }`. Spreading a group opts into its
        // deductions along with its members (user decision 2026-09-26), so the
        // clause is written where the members are.
        let mut deductions: Vec<Deduction> = Vec::new();
        if self.at(&TokenKind::FatArrow) {
            let arrow = self.bump().span;
            loop {
                let Some(entry) = self.parse_deduction_entry() else {
                    return None;
                };
                if !matches!(entry.kind, DeductionKind::With { .. }) {
                    self.error(messages::implicit_group_clause_shape(), entry.span);
                    return None;
                }
                deductions.push(entry);
                deductions.extend(std::mem::take(&mut self.pending_deductions));
                if self.eat(&TokenKind::Comma).is_none() {
                    break;
                }
            }
            if deductions.is_empty() {
                self.error(messages::deduce_syntax_missing_entry(), arrow);
                return None;
            }
        }
        self.expect(&TokenKind::LBrace)?;
        let mut fns = Vec::new();
        while !self.at(&TokenKind::RBrace) && !self.at_eof() {
            fns.push(self.parse_body_member_fn(false)?);
        }
        let end = self.expect(&TokenKind::RBrace)?.span;
        Some(FnsDecl {
            // [mod-export] Set by `parse_item`, which reads the modifier.
            exported: false,
            docs,
            name,
            generics,
            effect_generics,
            fns,
            deductions,
            span: start.to(end),
        })
    }

    fn parse_handler(&mut self, intrinsic: bool) -> Option<HandlerDecl> {
        self.parse_handler_flavored(intrinsic, false, false)
    }

    /// What follows `platform` (and `threadsafe platform`): `handler`, or
    /// `fn` [platform-fn].
    fn parse_platform_rest(&mut self, threadsafe: bool) -> Option<Item> {
        match self.kind() {
            // [platform-fn] `platform fn f(…) -> T`: a host implementation of
            // one function. Bodiless; `threadsafe` belongs to a handler.
            TokenKind::KwFn if !threadsafe => {
                let mut f = self.parse_fn(false)?;
                f.platform = true;
                if f.body.is_some() || f.by.is_some() {
                    self.error(messages::platform_fn_has_body(&f.name.name), f.name.span);
                }
                Some(Item::Fn(f))
            }
            // [ctor-fn] `platform constructor fn`.
            TokenKind::Ident(w) if w == CONSTRUCTOR_MODIFIER && !threadsafe && matches!(self.peek_at(1).kind, TokenKind::KwFn) => {
                self.bump();
                let mut f = self.parse_fn(false)?;
                f.platform = true;
                f.is_constructor = true;
                if f.body.is_some() || f.by.is_some() {
                    self.error(messages::platform_fn_has_body(&f.name.name), f.name.span);
                }
                Some(Item::Fn(f))
            }
            // [platform-handler] `platform handler HostRawFs for RawFs`: a
            // host implementation of an *ordinary* Salvo effect, registered
            // with `use` like any handler.
            TokenKind::KwHandler => self
                .parse_handler_flavored(false, true, threadsafe)
                .map(Item::Handler),
            // [platform-type] `platform type Client`: an opaque host handle.
            TokenKind::KwType => self.parse_platform_type(threadsafe, false),
            other => {
                let span = self.peek().span;
                let found = other.describe();
                self.error(messages::syntax_expected_after_platform(&found), span);
                None
            }
        }
    }

    /// [platform-type] `platform type Name<T>` (after `platform`, and after
    /// `threadsafe` or `linear` where written): the ordinary type grammar, then
    /// the flags. An alias is refused — a platform type *is* its host class.
    fn parse_platform_type(&mut self, threadsafe: bool, linear: bool) -> Option<Item> {
        let mut t = self.parse_type_decl_linear(false, linear)?;
        t.platform = true;
        t.threadsafe = threadsafe;
        t.noremote = true;
        if t.alias.is_some() {
            self.error(messages::platform_type_alias(&t.name.name), t.name.span);
        }
        Some(Item::Type(t))
    }

    /// `handler`, `intrinsic handler` [backend-intrinsic] and
    /// `platform handler` [platform-handler] share every piece of grammar:
    /// the two modifiers differ only in who supplies the members.
    /// `threadsafe` [platform-threadsafe] rides on the platform form.
    fn parse_handler_flavored(
        &mut self,
        intrinsic: bool,
        platform: bool,
        threadsafe: bool,
    ) -> Option<HandlerDecl> {
        let docs = self.docs_here();
        let start = self.expect(&TokenKind::KwHandler)?.span;
        let name = self.ident_type("handler")?;
        let (generics, generic_not_canbe) = self.parse_generics_not_canbe();
        let mut params = Vec::new();
        if self.at(&TokenKind::LParen) {
            // A handler constructor takes no implicit parameters; the checker
            // reports one written here [implicit-fn-only].
            params = self.parse_params()?.0;
        }
        // [effect-handler-deps] The effects the handler depends on, written
        // exactly as a fn's: `handler Stamped [Logger, Clock] for Logger`.
        // They have no names because nothing can refer to them — a member
        // body calls their members like any other code.
        let effects = if self.at(&TokenKind::LBracket) {
            Some(self.parse_effect_list()?)
        } else {
            None
        };
        self.expect(&TokenKind::KwFor)?;
        // [effect-handler-multi] One effect or several, comma-separated: the
        // handler wears one face per effect over one piece of state.
        // [effect-claim] `for Ordered Counter`: the claims parse as the
        // face type's qualifiers and are moved off it.
        let mut of_claims = Vec::new();
        let mut of = Vec::new();
        loop {
            let (claims, face) = Self::split_face_claims(self.parse_type()?);
            of_claims.push(claims);
            of.push(face);
            if self.eat(&TokenKind::Comma).is_none() {
                break;
            }
        }
        let mut state = Vec::new();
        let mut state_name = None;
        let mut state_seen = false;
        let mut fns = Vec::new();
        let mut mailbox = None;
        let mut init: Option<FnDecl> = None;
        let mut end = of.last().map(|t| t.span()).unwrap_or(start);
        if self.at(&TokenKind::LBrace) && self.same_line() {
            self.bump();
            while !self.at(&TokenKind::RBrace) && !self.at_eof() {
                // [actor-send-fn] `send fn` is a member too; anything else
                // that is not a `fn` — or the `mailbox` slot — is a state
                // field.
                let is_send_member =
                    self.at_word("send") && matches!(self.peek_at(1).kind, TokenKind::KwFn);
                let is_mailbox = self.at_word(MAILBOX_SLOT)
                    && matches!(self.peek_at(1).kind, TokenKind::LBrace);
                // [handler-init] `init { … }`: contextual like `mailbox` — a
                // state field named `init` is `init: T = …`.
                let is_init = self.at_word(INIT_BLOCK)
                    && matches!(self.peek_at(1).kind, TokenKind::LBrace);
                if self.at_fn_start() || is_send_member {
                    fns.push(self.parse_handler_member_fn()?);
                } else if is_init {
                    let name_tok = self.bump();
                    let body = self.parse_block()?;
                    if init.is_some() {
                        self.error(messages::handler_init_duplicate(), name_tok.span);
                    }
                    let name = Ident { name: INIT_BLOCK.to_string(), span: name_tok.span };
                    let span = name_tok.span.to(body.span);
                    init = Some(FnDecl {
                        docs: Vec::new(),
                        exported: false,
                        intrinsic: false,
                        platform: false,
                        is_iter: false,
                        iter_state: Vec::new(),
                        iter_state_name: None,
                        is_send: true,
                        is_constructor: false,
                        block: String::new(),
                        name,
                        type_name: None,
                        scoped_to: None,
                        compfn: None,
                        by: None,
                        stamped: None,
                        generics: Vec::new(),
                        row: None,
                        generic_canbe: Vec::new(),
                        generic_not_canbe: Vec::new(),
                        effect_generics: Vec::new(),
                        derived_return: None,
                        params: Vec::new(),
                        implicit_groups: Vec::new(),
                        effects: None,
                        deductions: None,
                        return_type: None,
                        response: None,
                        constructs: None,
                        body: Some(body),
                        span,
                    });
                } else if is_mailbox {
                    // [actor-mailbox] The slot is a struct literal with its
                    // type elided: `mailbox { capacity: 16 }` *is*
                    // `Mailbox { capacity: 16 }`, so every field rule, default
                    // and diagnostic is the struct machinery's. Contextual, so
                    // `mailbox` stays an ordinary field name — a state field
                    // called `mailbox` is `mailbox: T = …`, and only a brace
                    // makes it the slot.
                    let start = self.bump().span;
                    let lit = self.parse_struct_lit_body(Some(Type::Named {
                        qualifiers: Vec::new(),
                        base: TypeRef {
                            alias: None,
                            at: None,
                            binder: false,
                            established: false,
                            union_head: false,
                            value_args: Vec::new(),
                            name: Ident {
                                name: MAILBOX_TYPE.to_string(),
                                span: start,
                            },
                            args: Vec::new(),
                            from: Vec::new(),
                            span: start,
                        },
                    }))?;
                    if mailbox.is_some() {
                        self.error(messages::actor_mailbox_duplicate(), start);
                    }
                    mailbox = Some(lit);
                } else if self.at(&TokenKind::KwState) {
                    // [effect-handler] [handler-state-infer] A handler's state lives in
                    // a `state { … }` block, the same shape an `iter fn` uses
                    // (user decision 2026-10-20, replacing the free field decls
                    // that used to sit in the handler body). Each field is
                    // `name: Type = value` or the inferred `name = value`; the
                    // type, when inferred, is the initializer's.
                    // [handler-state-name] `state Tally { … }` names the struct; the
                    // name is optional, and the handler's own by default.
                    let state_kw = self.bump().span;
                    if state_seen {
                        self.error(messages::handler_state_name_duplicate_block(), state_kw);
                    }
                    state_seen = true;
                    if self.at_ident() {
                        state_name = self.ident();
                    }
                    if self.expect(&TokenKind::LBrace).is_some() {
                        while !self.at(&TokenKind::RBrace) && !self.at_eof() {
                            let before = self.pos;
                            match self.parse_field_decl(true) {
                                Some(field) => {
                                    if field.default.is_none() {
                                        self.error(
                                            messages::handler_state_missing_initializer(&field.name.name),
                                            field.span,
                                        );
                                    }
                                    state.push(field);
                                }
                                None => self.recover_in_block(),
                            }
                            if self.pos == before {
                                self.bump();
                            }
                            self.eat(&TokenKind::Comma);
                        }
                        self.expect(&TokenKind::RBrace)?;
                    }
                } else {
                    // [effect-handler] A bare field declaration in the handler
                    // body is no longer state — state moved into the `state {
                    // … }` block (user decision 2026-10-20). Name the block so
                    // the fix is obvious.
                    let fspan = self.peek().span;
                    self.error(messages::handler_state_name_bare_field(), fspan);
                    // Recover by parsing it as a field anyway, so one stray
                    // field is one diagnostic rather than a cascade.
                    let before = self.pos;
                    if let Some(field) = self.parse_field_decl(true) {
                        state.push(field);
                    } else {
                        self.recover_in_block();
                    }
                    // A token neither a field nor recovery consumes (a
                    // keyword such as `is` at the start of a line) would
                    // otherwise loop here forever, one diagnostic per turn.
                    if self.pos == before {
                        self.bump();
                    }
                    self.eat(&TokenKind::Comma);
                }
            }
            end = self.expect(&TokenKind::RBrace)?.span;
        }
        Some(HandlerDecl {
            // [mod-export] Set by `parse_item`, which reads the modifier.
            exported: false,
            docs,
            intrinsic,
            platform,
            threadsafe,
            name,
            generics,
            generic_not_canbe,
            params,
            effects,
            of,
            of_claims,
            init,
            mailbox,
            state,
            state_name,
            fns,
            span: start.to(end),
        })
    }

    /// [effect-claim] A handler face's claims: the qualifiers its type was
    /// written with (`Ordered Counter`), and the bare face.
    fn split_face_claims(face: Type) -> (Vec<TypeRef>, Type) {
        match face {
            Type::Named { qualifiers, base } => (qualifiers, Type::Named { qualifiers: Vec::new(), base }),
            other => (Vec::new(), other),
        }
    }

    /// [effect-claim] An effect entry with its claims: type names on one
    /// line, the last the effect (`Ordered ShardKeyOrdered Counter<Int>`).
    fn parse_claimed_ref(&mut self) -> Option<(Vec<TypeRef>, TypeRef)> {
        let mut claims = Vec::new();
        let mut r = self.parse_type_ref()?;
        while self.at_type_name() && self.same_line() {
            claims.push(r);
            r = self.parse_type_ref()?;
        }
        Some((claims, r))
    }

    // --- Functions ---

    fn parse_fn(&mut self, intrinsic: bool) -> Option<FnDecl> {
        self.parse_fn_flavored(intrinsic, FnFlavor::Plain)
    }

    /// [iter-fn] `iter fn` is the generated-pass form; the flavour is carried on
    /// the declaration rather than inferred from the body.
    /// [actor-send-fn] A member of an effect or a handler, with the
    /// contextual `send` modifier: `send fn bump(n: Int)`. Contextual for
    /// the reason `iter fn` is (a member named `send` must stay declarable,
    /// and `r.send(v)` is how a reply token is discharged), and unambiguous
    /// with no lookahead beyond the next token: inside a member list a bare
    /// identifier is otherwise a parse error.
    fn parse_member_fn(&mut self) -> Option<FnDecl> {
        self.refuse_constructor_in_body();
        if self.at_word("send") && matches!(self.peek_at(1).kind, TokenKind::KwFn) {
            self.bump();
            return self.parse_fn_flavored(false, FnFlavor::Send);
        }
        self.parse_fn(false)
    }

    /// [fn-dotted-head] A fn of a body that is not a namespace's or a
    /// handler's: the head is one segment. `member`: an effect's member list,
    /// which also takes the `send` modifier.
    fn parse_body_member_fn(&mut self, member: bool) -> Option<FnDecl> {
        let saved = std::mem::replace(&mut self.in_body_fns, true);
        let f = if member {
            self.parse_member_fn()
        } else {
            self.refuse_constructor_in_body();
            self.parse_fn(false)
        };
        self.in_body_fns = saved;
        f
    }

    /// [handler-member-ns] A method of a handler: its head may be dotted, a
    /// method in the namespace of one of the handler's effects.
    fn parse_handler_member_fn(&mut self) -> Option<FnDecl> {
        let saved = (std::mem::replace(&mut self.in_body_fns, true), std::mem::replace(&mut self.in_handler, true));
        let f = self.parse_member_fn();
        (self.in_body_fns, self.in_handler) = saved;
        f
    }

    /// Whether a `fn` starts here, with or without the contextual
    /// `constructor` modifier [ctor-fn]: what a body's member loop looks for,
    /// so a constructor written in a body gets its own diagnostic.
    fn at_fn_start(&self) -> bool {
        self.at(&TokenKind::KwFn) || self.at_word(CONSTRUCTOR_MODIFIER) && matches!(self.peek_at(1).kind, TokenKind::KwFn)
    }

    /// [ctor-fn] A constructor lives in the namespace of its type: a body
    /// (struct, type, qualifier, effect, handler, `fns`) is none. The word is
    /// dropped after the diagnostic and the function read as the member it
    /// would otherwise be.
    fn refuse_constructor_in_body(&mut self) {
        if self.at_word(CONSTRUCTOR_MODIFIER) && matches!(self.peek_at(1).kind, TokenKind::KwFn) {
            let span = self.peek().span;
            self.error(messages::ctor_fn_in_body(), span);
            self.bump();
        }
    }

    /// [fn-dotted-head] Whether the tokens here are a dotted head: capitalized
    /// segments each followed by a touching `.`, then the lowercase function
    /// name (`List.get`, `IntBuffer.Idx.get`).
    fn at_dotted_head(&self) -> bool {
        let mut i = 0;
        loop {
            let (a, b) = (self.peek_at(i), self.peek_at(i + 1));
            let TokenKind::Ident(seg) = &a.kind else { return false };
            if !seg.starts_with(|c: char| c.is_uppercase()) || b.kind != TokenKind::Dot || a.span.end != b.span.start {
                return false;
            }
            let next = self.peek_at(i + 2);
            if b.span.end != next.span.start {
                return false;
            }
            match &next.kind {
                TokenKind::Ident(n) if n.starts_with(|c: char| c.is_lowercase() || c == '_') => return true,
                TokenKind::Ident(_) => i += 2,
                _ => return false,
            }
        }
    }

    /// [fn-dotted-head] `Idx.get`: the namespace path and the name as one
    /// dotted identifier. Its span is the function's own name (the last
    /// segment), as a block member's is, so a rename or a diagnostic lands on
    /// the name and not on the namespaces.
    fn parse_dotted_head(&mut self) -> Option<Ident> {
        let mut name = String::new();
        loop {
            let seg = self.ident()?;
            name.push_str(&seg.name);
            if seg.name.starts_with(|c: char| c.is_lowercase() || c == '_') {
                return Some(Ident { name, span: seg.span });
            }
            self.expect(&TokenKind::Dot)?;
            name.push('.');
        }
    }

    fn parse_fn_flavored(&mut self, intrinsic: bool, flavor: FnFlavor) -> Option<FnDecl> {
        // The docs sit above the whole declaration; `external`/`intrinsic`
        // is on the same line as `fn`, so the line lookup finds them
        // whether or not the modifier was already consumed [doc-comment].
        let docs = self.docs_here();
        let start = self.expect(&TokenKind::KwFn)?.span;
        // [fn-type-named] A capitalized name is a **type**: `fn Mut List<T>(…)`,
        // `fn Ok<T>(…)`. The type's generics become the fn's; `name` holds the
        // canonical key derived from the type. Otherwise an ordinary lowercase
        // fn name.
        if self.at_dotted_head() {
            let mut name = self.parse_dotted_head()?;
            if self.in_handler {
                return self.parse_fn_rest(start, name, None, Vec::new(), Default::default(), docs, intrinsic, flavor);
            }
            if self.in_body_fns {
                self.error(messages::fn_dotted_head_in_body(&name.name), name.span);
                // Read under its own name, so the one mistake is the one diagnostic.
                name.name = name.name.rsplit('.').next().unwrap_or_default().to_string();
            }
            return self.parse_fn_rest(start, name, None, Vec::new(), Default::default(), docs, intrinsic, flavor);
        }
        if self.at_type_name() {
            let (ty, generics, canbe) = self.parse_type_fn_name()?;
            let name = Ident { name: type_fn_flat_key(&ty), span: ty.span() };
            return self.parse_fn_rest(start, name, Some(ty), generics, canbe, docs, intrinsic, flavor);
        }
        let name = self.ident_value("fn")?;
        self.parse_fn_rest(start, name, None, Vec::new(), Default::default(), docs, intrinsic, flavor)
    }

    /// Everything after the declaration word and the name: generics,
    /// parameters, effects, return type, deductions, then a body — or a `by`
    /// clause [fn-by] — or nothing (a signature).
    fn parse_fn_rest(
        &mut self,
        start: Span,
        name: Ident,
        type_name: Option<Type>,
        type_generics: Vec<Ident>,
        type_canbe: (Vec<(Ident, TypeRef)>, Vec<(Ident, TypeRef)>),
        docs: Vec<String>,
        intrinsic: bool,
        flavor: FnFlavor,
    ) -> Option<FnDecl> {
        let is_iter = flavor == FnFlavor::Iter;
        let is_send = flavor == FnFlavor::Send;
        // [fn-attached] A function is **declared on** a type by being written
        // inside its body, or by being the file's fulfilment of one of the
        // type's obligations — never by a selector on the declaration (user
        // decision 2026-09-26, replacing `fn cmp@Person(…)`). Both spellings
        // are "declare something on the struct", which is the same shape
        // actors and qualifiers already use.
        let scoped_to = None;
        if self.at(&TokenKind::At) && self.same_line() {
            let at = self.bump().span;
            let target = self.ident();
            let target = target.map(|t| t.name).unwrap_or_else(|| "Type".to_string());
            self.error(messages::fn_attached_at_selector(&target), at);
        }
        // [fn-type-named] A type-named fn's generics came from the type
        // (`fn Mut List<T>` → `T`, `fn Ok<T canbe linear>` → the opt-in);
        // only an ordinary fn reads `<…>` here.
        let mut row = None;
        let (generics, generic_canbe, generic_not_canbe, effect_generics) = if type_name.is_some() {
            (type_generics, type_canbe.0, type_canbe.1, Vec::new())
        } else {
            self.row_ok = true;
            let parsed = self.parse_generics_canbe();
            row = self.row_param.take();
            parsed
        };
        let (mut params, implicit_groups) = self.parse_params()?;

        // Effects: `[Random<Int>, Console, use]`
        let effects = if self.at(&TokenKind::LBracket) && self.same_line() {
            Some(self.parse_effect_list()?)
        } else {
            None
        };

        // `-> return_type (as Qualifier)?`, then the deduction clause
        // `=> entries` [deduce-syntax].
        let mut return_type = None;
        let mut constructs = None;
        let mut derived_return = None;
        let mut response = None;
        // [proj-infer] The roots written on nested positions of the result,
        // held for synthesis into the deduction list once the clause is
        // parsed.
        let mut opaque_lends: Option<(Vec<Ident>, Span)> = None;
        if self.at(&TokenKind::Arrow) && self.same_line() {
            self.bump();
            if self.at(&TokenKind::LBracket) {
                let span = self.peek().span;
                self.error(messages::deduce_syntax_bracketed_deductions(), span);
                return None;
            }
            // [qual-ctor-fn] `-> +Qualifier T` marks a constructive-qualifier
            // constructor: the qualifier is applied *by construction*, and
            // the `+` is the same establishment marker deductions use
            // [deduce-reapply] (user decision 2026-09-23, replacing the old
            // trailing `-> T as Qualifier`).
            if self.at(&TokenKind::Plus) && self.same_line() {
                self.bump();
                constructs = Some(self.parse_type_ref()?);
            }
            // [deduce-conditional] `-> list is NonEmpty` / `-> list !is Q`
            // (chainable with `&&`): a qualifier-conditional response. The fn
            // returns `Bool`; the clause says what a `true` result proves.
            // Recognised by a lowercase identifier followed by `is` or `!is`.
            if constructs.is_none()
                && self.at_ident()
                && (matches!(self.peek_at(1).kind, TokenKind::KwIs)
                    || (matches!(self.peek_at(1).kind, TokenKind::Bang)
                        && matches!(self.peek_at(2).kind, TokenKind::KwIs)))
            {
                let mut responses = Vec::new();
                loop {
                    let subject = self.ident()?;
                    let negated = if self.at(&TokenKind::Bang) {
                        self.bump();
                        self.op_touch("!is");
                        true
                    } else {
                        false
                    };
                    self.expect(&TokenKind::KwIs)?;
                    let qual = self.parse_type_ref()?;
                    let span = subject.span.to(qual.span);
                    responses.push(ConditionalResponse { subject, negated, qual, span });
                    // `&&` chains more entries; anything else ends the clause.
                    if !(self.at(&TokenKind::AmpAmp) && self.same_line()) {
                        break;
                    }
                    self.bump();
                }
                response = Some(responses);
                // The real return type is `Bool`.
                return_type = Some(Type::Named {
                    qualifiers: Vec::new(),
                    base: TypeRef {
                        name: Ident { name: "Bool".to_string(), span: start },
                        args: Vec::new(),
                        value_args: Vec::new(),
                        from: Vec::new(),
                        at: None,
                        binder: false,
                        established: false,
                        union_head: false,
                        alias: None,
                        span: start,
                    },
                });
            } else {
            let ty = self.parse_type()?;
            // [proj-infer] A root written on a nested position (`-> Mut
            // List<T in list>`): the result is owned and holds borrows of
            // the named parameters inside it.
            // A root naming no parameter is the checker's to report, once
            // (`proj-infer:not-a-param`), so only parameters become lends.
            let mut nested = nested_proj_roots(&ty);
            // [proj-root-slot] The roots a struct in the result names are
            // its lends too: `-> Pair<T, U>(xs, ys)` lends `xs` and `ys`.
            for r in struct_root_names(&ty) {
                if !params.iter().any(|p| p.name.name == r.name) {
                    continue;
                }
                match &mut nested {
                    Some((roots, _)) => {
                        if !roots.iter().any(|o| o.name == r.name) {
                            roots.push(r);
                        }
                    }
                    None => nested = Some((vec![r.clone()], r.span)),
                }
            }
            opaque_lends = nested
                .map(|(roots, span)| (roots.into_iter().filter(|r| params.iter().any(|p| p.name.name == r.name)).collect::<Vec<_>>(), span))
                .filter(|(roots, _)| !roots.is_empty());
            // [proj-anywhere] The derived-return summary the checker and the
            // emitters consume: the parameter named by the *first* `proj` in
            // the return type, which `T in p` holds as a `proj` qualifier
            // on `T`.
            derived_return = first_proj_source(&ty);
            return_type = Some(ty);
            }
        }
        // [deduce-syntax] `=> …` groups: the unnamed ones are the fn's own
        // clause; `=>[f] …` belongs to the fn-typed parameter `f`.
        let mut deductions = self.parse_deduction_clause(&mut params)?;
        // [proj-infer] The nested roots *are* a written lends entry:
        // synthesized here so the checker's written-entry machinery
        // (validation, `declared_lends`, the hover's `lent` flags) reads
        // them as it reads every written lend.
        if let Some((sources, span)) = opaque_lends {
            deductions.get_or_insert_with(Vec::new).push(Deduction {
                target: DeductionTarget::Opaque,
                kind: DeductionKind::Proj(sources),
                span,
            });
        }

        // [fn-by] `fn cmp(a: P, b: P) -> Int by auto`: the body is stamped,
        // so none is written. Same-line, where a body would open.
        let by = self.parse_by()?;
        // [iter-fn] An `iter fn`'s body opens with the pass's own fields. It is
        // parsed here rather than as a statement so the body that follows is an
        // ordinary block: `state` declares data, it does not run.
        let mut iter_state = Vec::new();
        let mut iter_state_name = None;
        let body = if by.is_none() && self.at(&TokenKind::LBrace) && self.same_line() {
            if is_iter {
                Some(self.parse_iter_body(&mut iter_state, &mut iter_state_name)?)
            } else {
                Some(self.parse_block()?)
            }
        } else {
            None
        };
        if by.is_some() && self.at(&TokenKind::LBrace) && self.same_line() {
            let sp = self.peek().span;
            self.error(messages::fn_by_body(&name.name), sp);
            self.parse_block()?;
        }

        let end = body
            .as_ref()
            .map(|b| b.span)
            .or_else(|| by.as_ref().map(|b| b.span))
            .or_else(|| constructs.as_ref().map(|c| c.span))
            .or_else(|| return_type.as_ref().map(|t| t.span()))
            .unwrap_or(name.span);
        Some(FnDecl {
            // [mod-export] Set by `parse_item`, which reads the modifier.
            exported: false,
            docs,
            intrinsic,
            platform: false,
            is_iter,
            is_send,
            is_constructor: false,
            block: String::new(),
            iter_state,
            iter_state_name,
            name,
            type_name,
            scoped_to,
            compfn: None,
            by,
            stamped: None,
            generics,
            row,
            generic_canbe,
            generic_not_canbe,
            effect_generics,
            params,
            implicit_groups,
            derived_return,
            effects,
            deductions,
            return_type,
            response,
            constructs,
            body,
            span: start.to(end),
        })
    }

    /// A parameter list, with the implicit parameters it declares
    /// [implicit-param] [implicit-group]. Two spellings share the `?`:
    ///
    /// - `?cmp: (T, T) -> Int` — one implicit parameter, named and typed.
    /// - `?Field<T>` — a *spread* of a `fns` group, with no binder: its
    ///   members become implicit parameters in their own right.
    ///
    /// [name-casing] decides which, from the first token after `?`: values
    /// are lowercase and types uppercase, so no lookahead is needed.
    /// Implicit parameters trail the ordinary ones — an implicit followed by
    /// a normal parameter is a parse error, since a caller could not then
    /// pass the normal one positionally.
    fn parse_params(&mut self) -> Option<(Vec<Param>, Vec<TypeRef>)> {
        self.args_touch();
        self.expect(&TokenKind::LParen)?;
        self.group_depth += 1;
        let mut params = Vec::new();
        let mut implicit_groups = Vec::new();
        let mut seen_implicit: Option<Span> = None;
        while !self.at(&TokenKind::RParen) && !self.at_eof() {
            // [comptime-qualifier] `ShardKey sku: Str`: comptime qualifiers
            // before the parameter's name, as before a field's. A parameter
            // name is lowercase [name-casing], so an uppercase name here can
            // only be one; the checker says where they are legal.
            let mut annotations = Vec::new();
            while matches!(&self.kind(), TokenKind::Ident(n) if n.starts_with(|c: char| c.is_uppercase()))
                && !matches!(self.peek_at(1).kind, TokenKind::Colon | TokenKind::Eq)
            {
                let Some(a) = self.parse_type_ref() else {
                    self.group_depth -= 1;
                    return None;
                };
                annotations.push(a);
            }
            let variadic = self.eat(&TokenKind::Ellipsis).is_some();
            let implicit_at = self.eat(&TokenKind::Question).map(|t| t.span);
            if let Some(span) = implicit_at {
                if variadic {
                    self.error(messages::implicit_param_variadic(), span);
                    self.group_depth -= 1;
                    return None;
                }
                seen_implicit = Some(span);
                // `?Field<T>`: a group spread, recognised by its casing.
                if self.at_type_name() {
                    let Some(group) = self.parse_type_ref() else {
                        self.group_depth -= 1;
                        return None;
                    };
                    implicit_groups.push(group);
                    if self.eat(&TokenKind::Comma).is_none() {
                        break;
                    }
                    continue;
                }
            } else if let Some(prev) = seen_implicit {
                self.error(messages::implicit_param_not_last(), prev);
                self.group_depth -= 1;
                return None;
            }
            let Some(name) = self.ident_value("parameter") else {
                self.group_depth -= 1;
                return None;
            };
            if self.expect(&TokenKind::Colon).is_none() {
                self.group_depth -= 1;
                return None;
            }
            let Some(ty) = self.parse_type() else {
                self.group_depth -= 1;
                return None;
            };
            // [fn-param-default] `name: T = expr`. A variadic tail and an
            // implicit parameter each already fill themselves, so neither
            // takes a default.
            let default = if let Some(eq) = self.eat(&TokenKind::Eq) {
                if variadic {
                    self.error(messages::fn_param_default_variadic_default(), eq.span);
                    self.group_depth -= 1;
                    return None;
                }
                if implicit_at.is_some() {
                    self.error(messages::fn_param_default_implicit_default(), eq.span);
                    self.group_depth -= 1;
                    return None;
                }
                let Some(expr) = self.parse_expr() else {
                    self.group_depth -= 1;
                    return None;
                };
                Some(expr)
            } else {
                None
            };
            let span = name.span.to(default.as_ref().map(|e| e.span()).unwrap_or_else(|| ty.span()));
            params.push(Param {
                annotations,
                name,
                ty,
                variadic,
                implicit: implicit_at.is_some(),
                default,
                span,
            });
            if self.eat(&TokenKind::Comma).is_none() {
                break;
            }
        }
        self.group_depth -= 1;
        self.expect(&TokenKind::RParen)?;
        Some((params, implicit_groups))
    }

    /// Whether the next token is an identifier naming a *type*
    /// [name-casing] — which is what tells `?Field<T>` from `?cmp: …`.
    fn at_type_name(&self) -> bool {
        match self.kind() {
            TokenKind::Ident(name) => name.starts_with(|c: char| c.is_uppercase()),
            // [path-slash] `shop/Cart`: a type through its module.
            TokenKind::Path { segments, trailing: false } => segments.last().is_some_and(|l| l.starts_with(|c: char| c.is_uppercase())),
            _ => false,
        }
    }

    fn parse_effect_list(&mut self) -> Option<Vec<EffectRef>> {
        self.expect(&TokenKind::LBracket)?;
        self.group_depth += 1;
        let mut effects = Vec::new();
        while !self.at(&TokenKind::RBracket) && !self.at_eof() {
            match self.kind() {
                TokenKind::KwUse => {
                    let tok = self.bump();
                    effects.push(EffectRef::Use(tok.span));
                }
                // [actor-spawn-effect] `[spawn]`: the actor-creation
                // capability, lowercase and compiler-owned like `use`.
                // Contextual, so `spawn` stays available as a name.
                TokenKind::Ident(name) if name == "spawn" => {
                    let tok = self.bump();
                    effects.push(EffectRef::Spawn(tok.span));
                }
                // `waitfor` in an effect list was the deleted capability
                // (SH-5(d), user decision 2026-09-19): occupancy is inferred,
                // not declared, so the word here is a plain unknown-effect
                // error like any other — named, because the fix is deletion.
                TokenKind::Ident(name) if name == "waitfor" => {
                    let tok = self.bump();
                    self.error(messages::waitfor_effect_declared(), tok.span);
                }
                // [effect-claim] `Ordered Counter`: a run of type names on
                // one line is claims and then the effect, the way a type's
                // qualifiers precede its base.
                _ => match self.parse_claimed_ref() {
                    Some((claims, r)) if claims.is_empty() => effects.push(EffectRef::Effect(r)),
                    Some((claims, effect)) => effects.push(EffectRef::Claimed { claims, effect }),
                    None => {
                        self.group_depth -= 1;
                        return None;
                    }
                },
            }
            if self.eat(&TokenKind::Comma).is_none() {
                break;
            }
        }
        self.group_depth -= 1;
        self.expect(&TokenKind::RBracket)?;
        Some(effects)
    }

    /// [deduce-syntax] The deduction clause of a declaration: zero or more
    /// groups, each `=> entry, entry, …` (the fn's own) or `=>[f] entry, …`
    /// (the contract of the fn-typed parameter `f`, attached to its type).
    /// A group may start on the line after the return type; the body's `{`
    /// follows the last entry on its line. Returns the fn's own entries,
    /// `None` when no unnamed group was written.
    fn parse_deduction_clause(&mut self, params: &mut [Param]) -> Option<Option<Vec<Deduction>>> {
        let mut own: Option<Vec<Deduction>> = None;
        while self.at(&TokenKind::FatArrow) {
            let arrow = self.bump().span;
            let group_of: Option<Ident> = if self.at(&TokenKind::LBracket) {
                self.bump();
                let name = self.ident()?;
                self.expect(&TokenKind::RBracket)?;
                Some(name)
            } else {
                None
            };
            let mut entries: Vec<Deduction> = Vec::new();
            loop {
                let Some(entry) = self.parse_deduction_entry() else {
                    return None;
                };
                entries.push(entry);
                // [implicit-with] A plural subject's extra entries.
                entries.extend(std::mem::take(&mut self.pending_deductions));
                if self.eat(&TokenKind::Comma).is_none() {
                    break;
                }
            }
            if entries.is_empty() {
                self.error(messages::deduce_syntax_missing_entry(), arrow);
                return None;
            }
            match group_of {
                None => own.get_or_insert_with(Vec::new).extend(entries),
                Some(name) => {
                    let Some(param) = params.iter_mut().find(|p| p.name.name == name.name) else {
                        self.error(
                            messages::fn_contract_group_unknown_param(&name.name),
                            name.span,
                        );
                        return None;
                    };
                    // [fn-contract] [fn-once] Through a qualifier group: a
                    // `once (t: T) -> None` parameter parses as a
                    // `QualifiedGroup` wrapping the fn type, so matching
                    // `Type::Fn` alone rejected exactly the parameter that
                    // most wants a contract — a callback that consumes what
                    // it is given can only be called once.
                    let target = match &mut param.ty {
                        Type::QualifiedGroup { base, .. } => base.as_mut(),
                        other => other,
                    };
                    match target {
                        Type::Fn { deductions, .. } => {
                            deductions.get_or_insert_with(Vec::new).extend(entries);
                        }
                        _ => {
                            self.error(
                                messages::fn_contract_group_not_fn_param(&name.name),
                                name.span,
                            );
                            return None;
                        }
                    }
                }
            }
        }
        Some(own)
    }

    /// Whether the cursor sits on a **contextual modifier that starts the next
    /// declaration** — `export fn`, `iter fn`, `send fn`, `actor effect`.
    ///
    /// These four words are ordinary identifiers [mod-export]
    /// [actor-effect-kind], which makes them indistinguishable from a
    /// qualifier name to any parser loop that runs "while the next token is an
    /// identifier". A trailing qualifier list is exactly such a loop, and a
    /// declaration whose last thing is one — `=> data: Mut` on a bodiless
    /// `intrinsic fn` — has nothing after it to stop at, so the *following*
    /// declaration's modifier got absorbed as a qualifier. Recognizing the
    /// pair by shape, with one token of lookahead, is how the item parser
    /// itself recognizes them.
    fn at_contextual_decl_modifier(&self) -> bool {
        let TokenKind::Ident(name) = &self.kind() else {
            return false;
        };
        let name: &str = name;
        let next = &self.peek_at(1).kind;
        match name {
            EXPORT_MODIFIER => matches!(
                next,
                TokenKind::KwFn
                    | TokenKind::KwStruct
                    | TokenKind::KwQualifier
                    | TokenKind::KwEffect
                    | TokenKind::KwHandler
                    | TokenKind::KwType
                    | TokenKind::KwIntrinsic
                    | TokenKind::KwPlatform
                    | TokenKind::KwProvenance
                    | TokenKind::KwLinear
                    | TokenKind::KwFns
            ) || matches!(next, TokenKind::Ident(w) if w == "iter" || w == "send" || w == ACTOR_MODIFIER || w == THREADSAFE_MODIFIER || w == NOREMOTE_MODIFIER),
            "iter" | "send" => matches!(next, TokenKind::KwFn),
            ACTOR_MODIFIER => matches!(next, TokenKind::KwEffect),
            THREADSAFE_MODIFIER => matches!(next, TokenKind::KwPlatform),
            NOREMOTE_MODIFIER => matches!(
                next,
                TokenKind::KwStruct | TokenKind::KwLinear | TokenKind::KwIntrinsic | TokenKind::KwType
            ),
            _ => false,
        }
    }

    /// One entry [deduce-syntax]: `!elem`, `elem`, `elem: Qual…`,
    /// `elem: None`, `elem: Never`, `elem: -Qual…`, `elem: +Qual…`,
    /// `x.f: in a`, `.f: in a`, or a bare `in a`.
    fn parse_deduction_entry(&mut self) -> Option<Deduction> {
        let start = self.peek().span;
        // `!elem`: consumed.
        if self.at(&TokenKind::Bang) {
            self.bump();
            let name = self.ident()?;
            // [deduce-field] `!h.tags`: the **field** is replaced — its
            // storage identity is destroyed, which at field level is what
            // consumption means (the caller keeps the field, not the
            // object that was in it).
            let mut path: Vec<Ident> = Vec::new();
            while self.at(&TokenKind::Dot) {
                self.bump();
                path.push(self.ident()?);
            }
            let end = path.last().map(|i| i.span).unwrap_or(name.span);
            return Some(Deduction {
                span: start.to(end),
                target: DeductionTarget::Param { name, path },
                kind: DeductionKind::Moved,
            });
        }
        // [linear-defer] `defer elem`: consumed, and the obligation may
        // outlive the frame. Contextual — a parameter named `defer` stays
        // writable as a bare keep (`=> defer`), since the form here needs a
        // name after the word.
        if self.at_word("defer")
            && matches!(&self.peek_at(1).kind, TokenKind::Ident(_))
        {
            self.bump();
            let name = self.ident()?;
            return Some(Deduction {
                span: start.to(name.span),
                target: DeductionTarget::Param { name, path: Vec::new() },
                kind: DeductionKind::Deferred,
            });
        }
        // (A result's lends are roots on its type's positions [proj-infer];
        // a `proj` here falls through to the identifier expectation and is
        // a plain parse error.)
        // The target: `.f.g` (result path) or `x` / `x.f` (parameter path).
        let mut path: Vec<Ident> = Vec::new();
        // Extra subjects of a plural `with` entry.
        let mut plural_subjects: Vec<Ident> = Vec::new();
        let target = if self.at(&TokenKind::Dot) {
            self.bump();
            path.push(self.ident()?);
            while self.at(&TokenKind::Dot) {
                self.bump();
                path.push(self.ident()?);
            }
            None
        } else {
            let name = self.ident()?;
            // A **plural subject** — `a|b|c with hash` — is sugar for one
            // entry per subject; the extra subjects are collected here,
            // before the relation is read.
            let mut extra_subjects: Vec<Ident> = Vec::new();
            while self.at(&TokenKind::Pipe)
                && matches!(&self.peek_at(1).kind, TokenKind::Ident(_))
            {
                self.bump();
                extra_subjects.push(self.ident()?);
            }
            if !extra_subjects.is_empty() {
                plural_subjects = extra_subjects;
            }
            while self.at(&TokenKind::Dot) {
                self.bump();
                path.push(self.ident()?);
            }
            Some(name)
        };
        let mut end = path.last().map(|i| i.span).or(target.as_ref().map(|n| n.span)).unwrap_or(start);
        // [implicit-with] `=> eq with hash`, and chains (`a with b with c`) —
        // implicit parameters that are only meaningful together (user decision
        // 2026-09-26). Symmetric because the entry states a relation between parameters rather than a
        // property of one.
        if self.at(&TokenKind::KwWith) {
            let mut others: Vec<Ident> = Vec::new();
            while self.eat(&TokenKind::KwWith).is_some() {
                let other = self.ident()?;
                end = other.span;
                others.push(other);
            }
            let Some(name) = target else {
                self.error(messages::implicit_with_result_path(), start.to(end));
                return None;
            };
            if !path.is_empty() {
                self.error(messages::implicit_with_field_path(), start.to(end));
            }
            for subject in plural_subjects {
                self.pending_deductions.push(Deduction {
                    span: start.to(end),
                    target: DeductionTarget::Param {
                        name: subject,
                        path: Vec::new(),
                    },
                    kind: DeductionKind::With {
                        others: others.clone(),
                    },
                });
            }
            return Some(Deduction {
                span: start.to(end),
                target: DeductionTarget::Param { name, path: Vec::new() },
                kind: DeductionKind::With { others },
            });
        }
        let kind = if self.eat(&TokenKind::Colon).is_some() {
            // `: in list`, `: in (a | b)` [proj-type]
            if self.at(&TokenKind::KwIn) {
                let in_span = self.peek().span;
                if !self.peek_at(1).newline_before && matches!(self.peek_at(1).kind, TokenKind::Ident(_) | TokenKind::LParen | TokenKind::Question | TokenKind::KwConst) {
                    let r = self.parse_in_links(true)?.pop()?;
                    if r.from.is_empty() {
                        self.error(messages::deduce_syntax_projection_without_sources(), r.span);
                    }
                    end = r.span;
                    DeductionKind::Proj(r.from)
                } else {
                    self.bump();
                    self.error(messages::deduce_syntax_projection_without_sources(), in_span);
                    end = in_span;
                    DeductionKind::Proj(Vec::new())
                }
            } else if self.at_word("preserve")
                && matches!(&self.peek_at(1).kind, TokenKind::Ident(n) if n.starts_with(|c: char| c.is_uppercase()))
            {
                // [qual-preserve] `=> map: preserve KeyOf`: the fn does not
                // invalidate the named dependent claims other values hold
                // about this parameter [qual-depend]. Contextual, like
                // `defer`; a separate entry, so it may accompany the
                // parameter's ordinary one (it is about other values'
                // claims, not this parameter's own list).
                self.bump();
                let mut quals: Vec<TypeRef> = Vec::new();
                while self.at_type_name() {
                    let Some(r) = self.parse_type_ref() else { break };
                    end = r.span;
                    quals.push(r);
                }
                DeductionKind::Preserve(quals)
            } else {
                // Plain names are *exhaustive* (only these survive); `-`-
                // prefixed names are a delta (drop these, keep the rest);
                // `+`-prefixed names are **re-applied** — claims this function
                // establishes afresh, trusted, and only in the qualifier's own
                // file [deduce-reapply]. A delta may not mix with either, since
                // an exhaustive list already drops what it does not name
                // [deduce-syntax].
                let mut plain: Vec<TypeRef> = Vec::new();
                let mut removed: Vec<TypeRef> = Vec::new();
                let mut reapplied: Vec<TypeRef> = Vec::new();
                loop {
                    let sign = if self.at(&TokenKind::Minus) {
                        end = self.bump().span;
                        Some(false)
                    } else if self.at(&TokenKind::Plus) {
                        end = self.bump().span;
                        Some(true)
                    } else {
                        None
                    };
                    if !self.at_ident() || self.at_contextual_decl_modifier() {
                        break;
                    }
                    let Some(r) = self.parse_type_ref() else { break };
                    end = r.span;
                    match sign {
                        Some(false) => removed.push(r),
                        Some(true) => reapplied.push(r),
                        None => plain.push(r),
                    }
                }
                let exhaustive = |quals: Vec<TypeRef>, reapplied: Vec<TypeRef>| {
                    DeductionKind::Exhaustive { quals, reapplied }
                };
                match (
                    plain.is_empty() && reapplied.is_empty(),
                    removed.is_empty(),
                ) {
                    (true, true) => {
                        self.error(messages::deduce_syntax_missing_qualifiers(), end);
                        exhaustive(Vec::new(), Vec::new())
                    }
                    (false, true) => {
                        let lone = |what: &str| {
                            reapplied.is_empty()
                                && plain.len() == 1
                                && plain[0].name.name == what
                                && plain[0].args.is_empty()
                        };
                        if lone("Never") {
                            DeductionKind::Moved
                        } else if lone("None") {
                            exhaustive(Vec::new(), Vec::new())
                        } else {
                            exhaustive(plain, reapplied)
                        }
                    }
                    (true, false) => DeductionKind::Remove(removed),
                    (false, false) => {
                        self.error(messages::deduce_syntax_exhaustive_and_delta(), start.to(end));
                        exhaustive(plain, reapplied)
                    }
                }
            }
        } else {
            DeductionKind::KeepAll
        };
        let target = match target {
            Some(name) => DeductionTarget::Param { name, path },
            None => DeductionTarget::Result { path },
        };
        if matches!(target, DeductionTarget::Result { .. }) && !matches!(kind, DeductionKind::Proj(_)) {
            self.error(messages::deduce_field_result_path_not_projection(), start.to(end));
        }
        if let DeductionTarget::Param { path, .. } = &target {
            // [deduce-field] A parameter's **field path** may state a
            // projection (`v.items: in p`) or — since 2026-09-25 — a
            // *field-granular mutation*: `=> h.tags: Mut` says the call
            // mutates only that field, narrowing the whole-value event the
            // parameter's `Mut` would otherwise produce, and `=> !h.tags`
            // says the field is **replaced** (its storage identity
            // destroyed — consumption, one level down). Nothing else.
            let field_ok = matches!(
                kind,
                DeductionKind::Proj(_) | DeductionKind::Exhaustive { .. } | DeductionKind::Moved
            );
            if !path.is_empty() && !field_ok {
                self.error(messages::deduce_field_param_path_shape(), start.to(end));
            }
        }
        Some(Deduction { span: start.to(end), target, kind })
    }

    // --- Types ---

    pub fn parse_type(&mut self) -> Option<Type> {
        // A leading `...` makes the first arm a spread: a lone `...T` with no `|` is still
        // built as a `Spread`, and the checker reads it where it is written.
        let marked_ok = std::mem::take(&mut self.marked_ok);
        // [union-marked-order] The `?|` glue rule holds in a declaration's own arm list only:
        // a nested type (a generic argument, a bracket) restores its own setting.
        let outer_glue = std::mem::replace(&mut self.glue_marked, marked_ok);
        self.paren_marked = marked_ok && self.at(&TokenKind::LParen) && self.paren_is_whole_alias();
        let ty = self.parse_union_arms();
        self.glue_marked = outer_glue;
        ty
    }

    fn parse_union_arms(&mut self) -> Option<Type> {
        let first = self.parse_union_arm()?;
        if !self.at(&TokenKind::Pipe) && !self.at_marked_sep() {
            return Some(first);
        }
        let mut arms = vec![first];
        let mut marked_seen: Option<Span> = None;
        while self.at(&TokenKind::Pipe) || self.at_marked_sep() {
            // [expr-wrap] Outside brackets a union is on one line: a `|` that
            // begins or ends one is refused, and the union read on, so the
            // slip is reported once.
            // [union-decl-lines] A `type` declaration's own arm list continues on lines that
            // begin with `|` (or `?|`); a trailing `|` is refused everywhere.
            let leading = self.group_depth == 0 && self.peek().newline_before && !self.glue_marked;
            let marked = self.at_marked_sep();
            let start = self.peek().span;
            if marked {
                self.bump();
            }
            let bar = self.bump().span;
            if leading {
                self.error(messages::expr_wrap_union_type_line(true), bar);
            } else if self.group_depth == 0 && self.peek().newline_before && !self.at_eof() {
                self.error(messages::expr_wrap_union_type_line(false), bar);
            }
            let arm = self.parse_union_arm()?;
            if marked {
                marked_seen.get_or_insert(start);
                let span = start.to(arm.span());
                arms.push(Type::Marked { inner: Box::new(arm), span });
            } else {
                if let Some(first_marked) = marked_seen {
                    self.error(messages::union_decl_marked_order(), first_marked.to(bar));
                }
                arms.push(arm);
            }
        }
        let span = arms.first().unwrap().span().to(arms.last().unwrap().span());
        Some(Type::Union { arms, span, qualifier: None })
    }

    /// [union-marked-order] At a `(` that opens a declaration's alias: whether its
    /// group is the whole alias (an arm list), not a tuple (`(A, B)`), a fn
    /// type's parameters (`(A) -> B`) or the head of a longer type.
    fn paren_is_whole_alias(&self) -> bool {
        let mut depth = 0usize;
        // Generic brackets: in a type, `<` and `>` always pair, and a comma between
        // them is an argument list's, not a tuple's.
        let mut angle = 0usize;
        let mut i = 0;
        loop {
            let t = self.peek_at(i);
            match t.kind {
                TokenKind::Eof => return false,
                TokenKind::Lt => angle += 1,
                TokenKind::Gt => angle = angle.saturating_sub(1),
                TokenKind::LParen | TokenKind::LBracket | TokenKind::LBrace => depth += 1,
                TokenKind::RParen | TokenKind::RBracket | TokenKind::RBrace => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        let next = self.peek_at(i + 1);
                        // The group must end the alias: what may follow it is a new line, a
                        // body, or the declaration's obligation clause.
                        return next.newline_before || matches!(next.kind, TokenKind::Eof | TokenKind::LBrace | TokenKind::Colon | TokenKind::RBrace);
                    }
                }
                TokenKind::Comma if depth == 1 && angle == 0 => return false,
                _ => {}
            }
            i += 1;
        }
    }

    /// [union-marked-order] A `?` touching the `|` after it, in a type
    /// declaration's arm list: the separator of a marked arm, never the
    /// optional postfix of the arm before it.
    fn at_marked_sep(&self) -> bool {
        self.glue_marked
            && self.at(&TokenKind::Question)
            && matches!(self.peek_at(1).kind, TokenKind::Pipe)
            && self.peek().span.end == self.peek_at(1).span.start
    }

    /// [literal-qualified] An uppercase name, a dot and a literal, the dot
    /// touching both: `Method."GET"`, `Code.3`.
    fn at_qualified_literal(&self) -> bool {
        if !self.at_type_name() {
            return false;
        }
        let (name, dot, lit) = (self.peek_at(0), self.peek_at(1), self.peek_at(2));
        matches!(dot.kind, TokenKind::Dot)
            && name.span.end == dot.span.start
            && dot.span.end == lit.span.start
            && matches!(&lit.kind, TokenKind::Str(_) | TokenKind::Int { .. } | TokenKind::KwTrue | TokenKind::KwFalse | TokenKind::Minus)
    }

    /// [test-data] The whole token stream as one type (`crate::parse_type`).
    pub fn parse_whole_type(&mut self) -> Option<Type> {
        let ty = self.parse_type()?;
        self.at_eof().then_some(ty)
    }

    /// One arm of a union: a `...T` spread (a row, [union-generic]), or an ordinary postfix type.
    fn parse_union_arm(&mut self) -> Option<Type> {
        if self.at(&TokenKind::Ellipsis) {
            let start = self.bump().span;
            let inner = self.parse_type_postfix()?;
            let span = start.to(inner.span());
            return Some(Type::Spread { inner: Box::new(inner), span });
        }
        let ty = self.parse_type_postfix()?;
        if let Some(arm) = self.parse_struct_arm(&ty) {
            return arm;
        }
        self.parse_in_tail(ty)
    }

    /// [union-struct-arm] At a `{` after an arm's type, whether the braces hold the arm's own
    /// fields (`InvalidValue { pos: Int, message: Str }`) and not the union's body (`fn`,
    /// `refn`, `}`): a field name, then its `:`. `None` leaves the arm as it was read.
    fn at_struct_arm_fields(&self) -> bool {
        // Only a declaration's own arm list: elsewhere a `{` after a type is the body of what it
        // names (`qualifier Q for Person { … }`).
        self.glue_marked
            && self.at(&TokenKind::LBrace)
            && matches!(self.peek_at(1).kind, TokenKind::Ident(_) | TokenKind::KwType)
            && matches!(self.peek_at(2).kind, TokenKind::Colon)
    }

    /// [union-struct-arm] An arm that declares its payload in place: its tag (a bare name, with
    /// the `Mut` it may carry as a qualifier) and the braces of its fields. `Some(None)` after a
    /// parse error in the fields.
    fn parse_struct_arm(&mut self, ty: &Type) -> Option<Option<Type>> {
        if !self.at_struct_arm_fields() {
            return None;
        }
        let Type::Named { qualifiers, base } = ty else { return None };
        if base.binder || !base.args.is_empty() || !base.value_args.is_empty() || base.at.is_some() || !base.from.is_empty() {
            return None;
        }
        let tag = base.name.clone();
        let qualifiers = qualifiers.clone();
        self.bump();
        // The braces open a body of their own: its lines end its fields, as a struct's do, inside
        // a parenthesized arm list too.
        let outer_depth = std::mem::replace(&mut self.group_depth, 0);
        let mut fields = Vec::new();
        while !self.at(&TokenKind::RBrace) && !self.at_eof() {
            // The union's functions are its body's, after the arms, not the arm's.
            if self.at(&TokenKind::KwRefn) || self.at(&TokenKind::KwFn) {
                let at = self.peek().span;
                self.error(messages::union_struct_arm_fn_in_fields(), at);
                if self.at(&TokenKind::KwRefn) {
                    self.parse_refn()?;
                } else {
                    self.parse_body_fn()?;
                }
                continue;
            }
            let Some(f) = self.parse_field_decl(false) else {
                self.group_depth = outer_depth;
                return Some(None);
            };
            fields.push(f);
            self.eat(&TokenKind::Comma);
        }
        self.group_depth = outer_depth;
        let Some(end) = self.expect(&TokenKind::RBrace) else { return Some(None) };
        let span = ty.span().to(end.span);
        Some(Some(Type::StructArm { qualifiers, tag, fields, span }))
    }

    /// [proj-type] A projection's postfix `in`: `T in root`, `Mut Player in
    /// (starting | bench)`, a chain innermost first `Player in squad & list`.
    /// It binds after the qualifiers and `?`s of the type before it (`Int?
    /// in s` holds an `Int?`) and before a union's `|` (`Str in strings |
    /// Str` is `(Str in strings) | Str`). A `?` after the roots is refused:
    /// an optional projection is bracketed, `(T in list)?`. The projection
    /// is the `proj` qualifier it always was, one per link, outermost first.
    fn parse_in_tail(&mut self, ty: Type) -> Option<Type> {
        if !(self.at(&TokenKind::KwIn) && self.same_line()) {
            return Some(ty);
        }
        // A projection of a projection is a chain, written with `&`: `(T in
        // a) in b` is refused and read as `T in a & b`.
        let nested = crate::print::split_in(&ty).or_else(|| match &ty {
            // `Mut (T in a) in b`: the bracketed projection under the outer
            // qualifiers is the chain's inner link too.
            Type::QualifiedGroup { qualifiers, base, span } => crate::print::split_in(base).map(|(inner, rest)| {
                (inner, Type::QualifiedGroup { qualifiers: qualifiers.clone(), base: Box::new(rest), span: *span })
            }),
            _ => None,
        });
        let mut links = self.parse_in_links(false)?;
        let ty = match nested {
            Some((inner, rest)) => {
                let span = links.first().map(|l| l.span).unwrap_or(ty.span());
                self.error(messages::proj_type_nested_in(), span);
                let mut all: Vec<TypeRef> = inner.into_iter().rev().collect();
                all.append(&mut links);
                links = all;
                rest
            }
            None => ty,
        };
        let mut ty = wrap_in(ty, links);
        if self.at(&TokenKind::Question) && self.same_line() && !self.at_marked_sep() {
            let end = self.bump().span;
            self.error(messages::proj_type_optional_unbracketed(&crate::print::type_text(&ty)), end);
            let span = ty.span().to(end);
            ty = Type::Nullable { inner: Box::new(ty), span };
        }
        Some(ty)
    }

    /// [proj-type] The links after an `in` (at the `in`): each one root, or
    /// several bracketed and joined by `|` (`(a | b)`), joined by `&`,
    /// innermost first, as `proj` qualifiers. A root is a local or
    /// parameter, a slot `?r`, `None`, the constant root `const`, or `_`
    /// (any root, for an `is` test: a link with no roots). `single` reads
    /// one link (a deduction's entry).
    fn parse_in_links(&mut self, single: bool) -> Option<Vec<TypeRef>> {
        let mut links = Vec::new();
        let mut head = self.bump().span; // `in`
        loop {
            let mut from = Vec::new();
            let end;
            if self.at(&TokenKind::LParen) && self.same_line() {
                self.bump();
                self.group_depth += 1;
                loop {
                    let Some(root) = self.parse_in_root() else {
                        self.group_depth -= 1;
                        return None;
                    };
                    from.extend(root);
                    if let Some(comma) = self.eat(&TokenKind::Comma) {
                        self.error(messages::proj_type_roots_comma(), comma.span);
                        continue;
                    }
                    if self.eat(&TokenKind::Pipe).is_none() {
                        break;
                    }
                }
                self.group_depth -= 1;
                end = self.expect(&TokenKind::RParen)?.span;
            } else {
                let at = self.peek().span;
                let root = self.parse_in_root()?;
                end = root.first().map(|r| r.span).unwrap_or(at);
                from.extend(root);
            }
            links.push(TypeRef {
                name: Ident { name: "proj".to_string(), span: head },
                args: Vec::new(),
                value_args: Vec::new(),
                from,
                at: None,
                binder: false,
                established: false,
                union_head: false,
                alias: None,
                span: head.to(end),
            });
            if single || !(self.at(&TokenKind::Amp) && self.same_line()) {
                break;
            }
            head = self.bump().span;
        }
        Some(links)
    }

    /// [proj-type] One root after `in`: `Some(vec![])` for `_` (any root).
    fn parse_in_root(&mut self) -> Option<Vec<Ident>> {
        let span = self.peek().span;
        match self.kind().clone() {
            TokenKind::Question if matches!(&self.peek_at(1).kind, TokenKind::Ident(n) if n.starts_with(|c: char| c.is_lowercase())) => {
                let q = self.bump().span;
                let mut root = self.ident()?;
                root.name = format!("{}{}", crate::roots::SLOT_PREFIX, root.name);
                root.span = q.to(root.span);
                Some(vec![root])
            }
            TokenKind::KwConst => {
                self.bump();
                Some(vec![Ident { name: crate::roots::CONST_ROOT.to_string(), span }])
            }
            TokenKind::Ident(n) if n == crate::DISCARD => {
                self.bump();
                Some(Vec::new())
            }
            TokenKind::Ident(n) if n == "None" => Some(vec![self.ident()?]),
            TokenKind::Ident(n) if n.starts_with(|c: char| c.is_lowercase()) => {
                let root = self.ident()?;
                Some(vec![self.parse_root_path(root)])
            }
            other => {
                self.error(messages::proj_type_expected_root(&other.describe()), span);
                None
            }
        }
    }

    /// [proj-root-path] How many tokens the root at the cursor spans: its
    /// name and each `.step` after it.
    fn root_path_len(&self) -> usize {
        let mut k = 1;
        while matches!(self.peek_at(k).kind, TokenKind::Dot)
            && (matches!(&self.peek_at(k + 1).kind, TokenKind::Ident(n) if n.starts_with(|c: char| c.is_lowercase() || c == '_'))
                || matches!(self.peek_at(k + 1).kind, TokenKind::Int { long: false, .. }))
        {
            k += 2;
        }
        k
    }

    /// [proj-root-path] The static path after a root's name, `t.members` or
    /// `p.0.items`: fields and tuple positions, carried as one name spelled
    /// with its dots (as a dependent claim's place is, [qual-depend]). A
    /// subscript (`t.members[0]`) is refused: a root is a place every use of
    /// the type names alike.
    fn parse_root_path(&mut self, mut root: Ident) -> Ident {
        while self.at(&TokenKind::Dot) && self.same_line() {
            let step = match self.peek_at(1).kind.clone() {
                TokenKind::Ident(n) if n.starts_with(|c: char| c.is_lowercase() || c == '_') => n,
                TokenKind::Int { value, long: false } if value >= 0 => value.to_string(),
                _ => break,
            };
            self.bump();
            let end = self.bump().span;
            root.name = format!("{}.{step}", root.name);
            root.span = root.span.to(end);
        }
        if self.at(&TokenKind::LBracket) && self.same_line() {
            let open = self.peek().span;
            self.error(messages::proj_root_path_dynamic_step(&root.name), root.span.to(open));
            // Skip the subscript so one mistake is one diagnostic.
            let mut depth = 0usize;
            loop {
                match self.kind() {
                    TokenKind::LBracket => depth += 1,
                    TokenKind::RBracket => depth -= 1,
                    TokenKind::Eof => break,
                    _ => {}
                }
                self.bump();
                if depth == 0 {
                    break;
                }
            }
        }
        root
    }

    /// [type-literal] A literal in type position: a plain string (no
    /// interpolation), an integer (optionally negative, `L` for a `Long`), or
    /// `true`/`false`. A float is refused here rather than parsed, since it
    /// is never a literal type.
    fn parse_type_literal(&mut self) -> Option<Type> {
        let start = self.peek().span;
        let negative = self.at(&TokenKind::Minus) && matches!(self.peek_at(1).kind, TokenKind::Int { .. } | TokenKind::Float { .. });
        let at = if negative { 1 } else { 0 };
        let value = match &self.peek_at(at).kind {
            TokenKind::Str(parts) if !negative => {
                let mut text = String::new();
                for part in parts {
                    match part {
                        StrPart::Text { text: t, .. } => text.push_str(t),
                        StrPart::Interp { .. } => {
                            self.error(messages::type_literal_interpolated(), start);
                            self.bump();
                            return Some(Type::Literal { value: TypeLit::Str(String::new()), span: start });
                        }
                    }
                }
                TypeLit::Str(text)
            }
            TokenKind::Int { value, long } => {
                let v = if negative { -*value } else { *value };
                if *long { TypeLit::Long(v) } else { TypeLit::Int(v) }
            }
            TokenKind::KwTrue if !negative => TypeLit::Bool(true),
            TokenKind::KwFalse if !negative => TypeLit::Bool(false),
            TokenKind::Float { .. } => {
                if negative {
                    self.bump();
                }
                let span = self.bump().span;
                self.error(messages::type_literal_float(), start.to(span));
                return Some(Type::Literal { value: TypeLit::Int(0), span: start.to(span) });
            }
            _ => return None,
        };
        if negative {
            self.bump();
        }
        let end = self.bump().span;
        Some(Type::Literal { value, span: start.to(end) })
    }

    /// A type atom followed by `?` postfixes.
    fn parse_type_postfix(&mut self) -> Option<Type> {
        let mut ty = self.parse_type_atom()?;
        loop {
            if self.at(&TokenKind::Question) && !self.at_marked_sep() {
                let end = self.bump().span;
                let span = ty.span().to(end);
                ty = Type::Nullable {
                    inner: Box::new(ty),
                    span,
                };
            } else {
                break;
            }
        }
        Some(ty)
    }

    /// [fn-type-named] Parse a function's **type name** — a run of qualifier
    /// refs followed by a base (`Mut List<T>`, `Heap List<T>`, `Ok<T>`,
    /// `Ok<T canbe linear>`) — stopping before the parameter list `(`. The
    /// base's generics are parsed with `canbe` awareness, returned alongside
    /// the type and its generic names.
    /// [fn-type-named] The type name of a type-fn **call** — qualifiers then a
    /// base, stopping before the `(` — whose `<…>` are type *arguments*, so
    /// any type may stand there (`Mut Set<(Int, Str)>()`, `Mut List<Int?>()`).
    /// The declaration side reads generic *parameters* instead
    /// ([`Self::parse_type_fn_name`]); sharing that reader is what refused a
    /// tuple argument at a qualified call.
    fn parse_type_call_name(&mut self) -> Option<Type> {
        // A selector (`Ok@m`) or a borrow source is not part of a type-fn
        // name: leave those to the expression forms that read them.
        let plain = |r: &TypeRef| r.at.is_none() && r.from.is_empty();
        // A ref's span is its name's, as the declaration reader gives it: the
        // callee's span (hover, references) covers the name, not its `<…>`.
        let named = |mut r: TypeRef| {
            r.span = r.name.span;
            r
        };
        let mut quals: Vec<TypeRef> = Vec::new();
        let mut base = self.parse_type_ref_opts(false).filter(plain).map(named)?;
        while self.at_type_name() && self.same_line() {
            quals.push(base);
            base = self.parse_type_ref_opts(false).filter(plain).map(named)?;
        }
        Some(Type::Named { qualifiers: quals, base })
    }

    fn parse_type_fn_name(&mut self) -> Option<(Type, Vec<Ident>, (Vec<(Ident, TypeRef)>, Vec<(Ident, TypeRef)>))> {
        // Parse a run of refs; each is a name with optional (canbe-aware)
        // `<…>` generics. The last is the base, the rest qualifiers. Value
        // args (`(…)`) are never consumed — those are the fn's parameters.
        let parse_one = |p: &mut Self| -> Option<(TypeRef, Vec<Ident>, (Vec<(Ident, TypeRef)>, Vec<(Ident, TypeRef)>))> {
            let name = p.type_ref_name()?;
            let (gen_idents, canbe) = if p.at(&TokenKind::Lt) {
                let (g, c, n, effect_vars) = p.parse_generics_canbe();
                for e in &effect_vars {
                    p.error(messages::effect_var_misplaced(), e.span);
                }
                (g, (c, n))
            } else {
                (Vec::new(), Default::default())
            };
            let args: Vec<Type> = gen_idents
                .iter()
                .map(|g| Type::Named {
                    qualifiers: Vec::new(),
                    base: TypeRef {
                        name: g.clone(),
                        args: Vec::new(),
                        value_args: Vec::new(),
                        from: Vec::new(),
                        at: None,
                        binder: false,
                        established: false,
                        union_head: false,
                        alias: None,
                        span: g.span,
                    },
                })
                .collect();
            let span = name.span;
            let r = TypeRef {
                name,
                args,
                value_args: Vec::new(),
                from: Vec::new(),
                at: None,
                binder: false,
                established: false,
                union_head: false,
                alias: None,
                span,
            };
            Some((r, gen_idents, canbe))
        };
        let mut quals: Vec<TypeRef> = Vec::new();
        let (mut base, mut generics, mut canbe) = parse_one(self)?;
        while self.at_type_name() && self.same_line() {
            quals.push(base);
            let (r, g, c) = parse_one(self)?;
            base = r;
            generics = g;
            canbe = c;
        }
        let ty = Type::Named { qualifiers: quals, base };
        Some((ty, generics, canbe))
    }

    /// [effect-eff-handle] `eff[A, B, …]` → the internal `Eff` type carrying the
    /// effect set as its arguments. One effect reproduces the old `Eff<E>`
    /// exactly (`args: [E]`); several is a multi-effect handle (`args: [A,
    /// B]`). Members are effect refs with their claims [effect-claim]
    /// (`eff[Ordered Counter]`); `use`/`spawn` are capabilities, not handle
    /// contents, so they are not accepted here.
    fn parse_eff_handle(&mut self) -> Option<Type> {
        let start = self.bump().span; // `eff`
        self.expect(&TokenKind::LBracket)?;
        self.group_depth += 1;
        let mut args: Vec<Type> = Vec::new();
        while !self.at(&TokenKind::RBracket) && !self.at_eof() {
            // [effect-claim] `eff[Ordered Counter]`: an entry's claims ride
            // as its qualifiers.
            let (claims, r) = match self.parse_claimed_ref() {
                Some(r) => r,
                None => {
                    self.group_depth -= 1;
                    return None;
                }
            };
            args.push(Type::Named { qualifiers: claims, base: r });
            if self.eat(&TokenKind::Comma).is_none() {
                break;
            }
        }
        self.group_depth -= 1;
        let end = self.expect(&TokenKind::RBracket)?.span;
        // [effect-var] `eff[]` is the handle over no effects, as `()` is the
        // tuple of no values: what `eff[E]` is when `E` binds the empty set.
        let base = TypeRef {
            name: Ident { name: EFF_TYPE_NAME.to_string(), span: start },
            args,
            value_args: Vec::new(),
            from: Vec::new(),
            at: None,
            binder: false,
            established: false,
            union_head: false,
            alias: None,
            span: start.to(end),
        };
        Some(Type::Named { qualifiers: Vec::new(), base })
    }

    /// [actor-message] `message[A, B, …]`: one `Message<E>` per effect named,
    /// a union of them when there are several. A claim has no place here.
    fn parse_message_type(&mut self) -> Option<Type> {
        let start = self.bump().span; // `message`
        self.expect(&TokenKind::LBracket)?;
        self.group_depth += 1;
        let mut arms: Vec<Type> = Vec::new();
        while !self.at(&TokenKind::RBracket) && !self.at_eof() {
            let (claims, r) = match self.parse_claimed_ref() {
                Some(r) => r,
                None => {
                    self.group_depth -= 1;
                    return None;
                }
            };
            if let Some(c) = claims.first() {
                self.error(messages::actor_message_claim(&c.name.name), c.span);
            }
            let span = r.span;
            let effect = Type::Named { qualifiers: Vec::new(), base: r };
            let base = TypeRef {
                name: Ident { name: MESSAGE_TYPE_NAME.to_string(), span: start },
                args: vec![effect],
                value_args: Vec::new(),
                from: Vec::new(),
                at: None,
                binder: false,
                established: false,
                union_head: false,
                alias: None,
                span: start.to(span),
            };
            arms.push(Type::Named { qualifiers: Vec::new(), base });
            if self.eat(&TokenKind::Comma).is_none() {
                break;
            }
        }
        self.group_depth -= 1;
        let end = self.expect(&TokenKind::RBracket)?.span;
        match arms.len() {
            0 => {
                self.error(messages::actor_message_empty(), start.to(end));
                None
            }
            1 => arms.pop(),
            _ => Some(Type::Union { arms, span: start.to(end), qualifier: None }),
        }
    }

    /// [effect-var] `[A, B]` / `[]` in a type position: carried as a ref named
    /// [`EFFECT_ROW_TYPE_NAME`] whose arguments are the effects.
    fn parse_effect_row_type(&mut self) -> Option<Type> {
        let start = self.expect(&TokenKind::LBracket)?.span;
        self.group_depth += 1;
        let mut args: Vec<Type> = Vec::new();
        while !self.at(&TokenKind::RBracket) && !self.at_eof() {
            let Some(r) = self.parse_type_ref() else {
                self.group_depth -= 1;
                return None;
            };
            args.push(Type::Named { qualifiers: Vec::new(), base: r });
            if self.eat(&TokenKind::Comma).is_none() {
                break;
            }
        }
        self.group_depth -= 1;
        let end = self.expect(&TokenKind::RBracket)?.span;
        let base = TypeRef {
            name: Ident { name: EFFECT_ROW_TYPE_NAME.to_string(), span: start },
            args,
            value_args: Vec::new(),
            from: Vec::new(),
            at: None,
            binder: false,
            established: false,
            union_head: false,
            alias: None,
            span: start.to(end),
        };
        Some(Type::Named { qualifiers: Vec::new(), base })
    }

    /// [comptime-inline] Whether a type splice `[binder.type]` starts here:
    /// exactly `[`, a lowercase name, `.`, `type`, `]`.
    fn at_type_splice(&self) -> bool {
        self.at(&TokenKind::LBracket)
            && matches!(&self.peek_at(1).kind, TokenKind::Ident(n) if n.starts_with(|c: char| c.is_lowercase()))
            && matches!(self.peek_at(2).kind, TokenKind::Dot)
            && matches!(self.peek_at(3).kind, TokenKind::KwType)
            && matches!(self.peek_at(4).kind, TokenKind::RBracket)
    }

    /// [comptime-inline] [comptime-fields] `[field.type]`: a binder's type
    /// spliced into a type position (the CLI design record §13 (B), user decision
    /// 2026-10-20). Carried as a ref named `field.type` — a name with a dot
    /// in it, which no written type can spell — that the expansion replaces
    /// per copy; the span covers the brackets.
    fn parse_type_splice(&mut self) -> Option<TypeRef> {
        let open = self.expect(&TokenKind::LBracket)?.span;
        self.require_compfn(open, "a type splice `[field.type]`");
        let binder = self.ident()?;
        self.bump(); // .
        self.bump(); // type
        let close = self.expect(&TokenKind::RBracket)?.span;
        let span = open.to(close);
        Some(TypeRef {
            name: Ident { name: format!("{}.type", binder.name), span },
            args: Vec::new(),
            value_args: Vec::new(),
            from: Vec::new(),
            at: None,
            binder: false,
            established: false,
            union_head: false,
            alias: None,
            span,
        })
    }

    fn parse_type_atom(&mut self) -> Option<Type> {
        if self.at(&TokenKind::LParen) {
            return self.parse_paren_type();
        }
        if self.at_type_splice() {
            let base = self.parse_type_splice()?;
            return Some(Type::Named { qualifiers: Vec::new(), base });
        }
        // [effect-var] `[A, B]`: an effect list as a type argument, for a
        // struct's effect variable (`Later<[Console]>`, `Later<[]>`). Only
        // the checker knows the position is one.
        if self.at(&TokenKind::LBracket) {
            return self.parse_effect_row_type();
        }
        // [comptime-pattern] `*` — any type, in a comptime type pattern only.
        // Carried as a named type spelled `*`, which no declaration can spell;
        // the expansion matches it and it never survives into checked code.
        if self.in_comp_pattern && self.at(&TokenKind::Star) {
            let span = self.bump().span;
            return Some(Type::Named {
                qualifiers: Vec::new(),
                base: TypeRef {
                    name: Ident { name: "*".to_string(), span },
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
            });
        }
        // [effect-eff-handle] `eff[A, B, …]`: a first-class handle over a flat set of
        // effects. Contextual — only before `[` — so `eff` stays a name. It
        // lowers to the internal `Eff` type (unchanged machinery): a single
        // effect is `Eff<E>` as before, several is a multi-effect handle.
        if self.at_word(EFF_WORD) && matches!(self.peek_at(1).kind, TokenKind::LBracket) {
            return self.parse_eff_handle();
        }
        // [actor-message] `message[A, B, …]`: the messages of the effects
        // named, a union of their arms. Contextual, as `eff` is. One effect is
        // the internal `Message<E>`; several are the union of each one's, so
        // everything after the parser reads `message[A, B]` as `message[A] |
        // message[B]` (which `Type`'s display writes back as the list).
        if self.at_word(MESSAGE_WORD) && matches!(self.peek_at(1).kind, TokenKind::LBracket) {
            return self.parse_message_type();
        }
        // [actor-message] `Message<…>` is the internal spelling, not the
        // language's: a plain parse error naming `message[E]`.
        if matches!(&self.kind(), TokenKind::Ident(n) if n == MESSAGE_TYPE_NAME)
            && matches!(self.peek_at(1).kind, TokenKind::Lt)
        {
            let span = self.peek().span;
            self.error(messages::actor_message_old_spelling(), span);
            return None;
        }
        // [effect-eff-handle] The old handle spelling `Eff<…>` is no longer the
        // language: a plain parse error naming the replacement. (`Eff` is the
        // compiler's internal name for the handle; the surface is `eff[…]`.)
        if matches!(&self.kind(), TokenKind::Ident(n) if n == EFF_TYPE_NAME)
            && matches!(self.peek_at(1).kind, TokenKind::Lt)
        {
            let span = self.peek().span;
            self.error(messages::effect_eff_handle_addr_type(), span);
            return None;
        }
        if let Some(lit) = self.parse_type_literal() {
            return Some(lit);
        }
        // [literal-qualified] `Method."GET"`: a literal named through the
        // union that lists it.
        if self.at_qualified_literal() {
            let qualifier = self.ident()?;
            self.bump(); // .
            let Some(Type::Literal { value, span }) = self.parse_type_literal() else { return None };
            return Some(Type::QualifiedLiteral { span: qualifier.span.to(span), qualifier, value });
        }
        // A sequence of type refs: qualifiers followed by a base type.
        // Only continue the sequence on the same line (or inside a group) so
        // a type at the end of a line never swallows the next line.
        // [deduce-reapply] A `+` before a qualifier marks it **established**
        // (`-> (+Idx(list) Int)?`): trusted like a constructor's head `+Q`,
        // and validated in return position by the checker — anywhere else a
        // `+` in a type is meaningless and the checker reports it.
        let mut established_first = false;
        if self.at(&TokenKind::Plus)
            && (matches!(&self.peek_at(1).kind, TokenKind::Ident(n) if n.starts_with(|c: char| c.is_uppercase()))
                || matches!(&self.peek_at(1).kind, TokenKind::Path { segments, trailing: false } if segments.last().is_some_and(|l| l.starts_with(|c: char| c.is_uppercase()))))
        {
            self.bump();
            established_first = true;
        }
        let mut first_ref = self.parse_type_ref()?;
        first_ref.established = established_first;
        // [union-subset-spelling] `Number.(Int | Long)`: a set of arms of one union, written
        // through its name.
        if self.at(&TokenKind::Dot)
            && self.same_line()
            && matches!(self.peek_at(1).kind, TokenKind::LParen)
        {
            return self.parse_subset_group(first_ref);
        }
        // [union-subset-spelling] `Result<Int, Str>.Ok`, `Text(xs).Plain`: a tag of a union that
        // is given its arguments or roots; they stay on the reference, marked as the union's.
        if (!first_ref.args.is_empty() || !first_ref.value_args.is_empty())
            && first_ref.from.is_empty()
            && self.at(&TokenKind::Dot)
            && self.same_line()
            && matches!(&self.peek_at(1).kind, TokenKind::Ident(n) if n.starts_with(|c: char| c.is_uppercase()))
        {
            self.bump();
            let tag = self.ident()?;
            first_ref.name = Ident { name: format!("{}.{}", first_ref.name.name, tag.name), span: first_ref.name.span };
            first_ref.span = first_ref.span.to(tag.span);
            first_ref.union_head = true;
        }
        let mut refs = vec![first_ref];
        loop {
            let established = if self.at(&TokenKind::Plus)
                && self.same_line()
                && (matches!(&self.peek_at(1).kind, TokenKind::Ident(n) if n.starts_with(|c: char| c.is_uppercase()))
                    || matches!(&self.peek_at(1).kind, TokenKind::Path { segments, trailing: false } if segments.last().is_some_and(|l| l.starts_with(|c: char| c.is_uppercase()))))
            {
                self.bump();
                true
            } else {
                false
            };
            if !established
                && !((self.at_ident()
                    || self.at_type_name()
                    || matches!(
                        self.kind(),
                        TokenKind::KwOnce | TokenKind::KwLinear
                    ))
                    && self.same_line())
            {
                break;
            }
            // [fn-by] [obligation-by] `-> Long by auto`, `: Ordered<self> by
            // auto`: the clause word closes the type. It cannot be a type or a
            // qualifier, which are uppercase by rule [name-casing].
            if !established && self.at_word(BY_WORD) {
                break;
            }
            let mut r = self.parse_type_ref()?;
            r.established = established;
            refs.push(r);
        }
        // [comptime-qualifier] Qualifiers on any type, in a comptime pattern:
        // `InRange(lo, hi) *`.
        if self.in_comp_pattern && self.at(&TokenKind::Star) && self.same_line() {
            let span = self.bump().span;
            return Some(Type::Named {
                qualifiers: refs,
                base: TypeRef {
                    name: Ident { name: "*".to_string(), span },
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
            });
        }
        // [comptime-inline] Qualifiers applied to a type splice: `Mut
        // [field.type]`. Every ref read so far is a qualifier; the expansion
        // puts them in front of the binder's own.
        if self.at_type_splice() && self.same_line() {
            let base = self.parse_type_splice()?;
            return Some(Type::Named { qualifiers: refs, base });
        }
        // [union-row] A tag over a row: `Err ...E`. Every ref read so far is
        // a qualifier, as before a parenthesized type.
        if self.at(&TokenKind::Ellipsis) && self.same_line() {
            let dots = self.bump().span;
            let inner = self.parse_type_postfix()?;
            let span = dots.to(inner.span());
            let start = refs.first().unwrap().span;
            return Some(Type::QualifiedGroup {
                qualifiers: refs,
                base: Box::new(Type::Spread { inner: Box::new(inner), span }),
                span: start.to(span),
            });
        }
        // Qualifiers applied to a parenthesized type: `Ok (Ok Str | Err Int)`.
        if self.at(&TokenKind::LParen) && self.same_line() {
            let base = self.parse_paren_type()?;
            let start = refs.first().unwrap().span;
            let span = start.to(base.span());
            return Some(Type::QualifiedGroup {
                qualifiers: refs,
                base: Box::new(base),
                span,
            });
        }
        // [type-literal-qualified] Qualifiers applied to a literal type:
        // `Short "port"`. Every ref read so far is a qualifier, so none is
        // popped as the base. (It used to stop here, leaving the literal
        // to fail as "expected item"; only the alias spelling worked.)
        if self.same_line() {
            if let Some(lit) = self.parse_type_literal() {
                let start = refs.first().unwrap().span;
                let span = start.to(lit.span());
                return Some(Type::QualifiedGroup {
                    qualifiers: refs,
                    base: Box::new(lit),
                    span,
                });
            }
        }
        // [union-subset-spelling] A subset group under qualifiers or a tag:
        // `Ok Json.(Bool | Null)`. The last ref names the union, the ones
        // before it are the qualifiers of the set.
        if refs.len() > 1 && self.at(&TokenKind::Dot) && self.same_line() && matches!(self.peek_at(1).kind, TokenKind::LParen) {
            let union = refs.pop().unwrap();
            let group = self.parse_subset_group(union)?;
            let start = refs.first().unwrap().span;
            let span = start.to(group.span());
            return Some(Type::QualifiedGroup { qualifiers: refs, base: Box::new(group), span });
        }
        let base = refs.pop().unwrap();
        if base.name.name == crate::known::ARRAY_TYPE {
            return Some(self.array_type(refs, base));
        }
        Some(Type::Named {
            qualifiers: refs,
            base,
        })
    }

    /// [union-subset-spelling] The group of `Union.( Tag | Tag Payload | "lit" )`, after the
    /// union's name. Each arm is read as the arm of a union with the qualifier written
    /// in front (`Union.Tag`), so everything after the parser sees the qualified arms; a
    /// single arm is that arm alone (`Result.(Ok Int)` is `Result.Ok Int`).
    fn parse_subset_group(&mut self, union: TypeRef) -> Option<Type> {
        self.bump(); // .
        self.expect(&TokenKind::LParen)?;
        self.group_depth += 1;
        let mut arms = Vec::new();
        loop {
            let Some(arm) = self.parse_union_arm() else {
                self.group_depth -= 1;
                return None;
            };
            arms.push(arm);
            if self.eat(&TokenKind::Pipe).is_none() {
                break;
            }
        }
        self.group_depth -= 1;
        let end = self.expect(&TokenKind::RParen)?.span;
        let span = union.span.to(end);
        let qualifier = union.name.clone();
        let head = (!union.args.is_empty() || !union.value_args.is_empty()).then(|| (union.args.clone(), union.value_args.clone()));
        let mut qualified = Vec::new();
        for arm in arms {
            let arm_span = arm.span();
            if head.is_some() && matches!(arm, Type::Literal { .. }) {
                self.error(messages::union_set_group_literal_head(&qualifier.name), arm_span);
                return None;
            }
            match qualify_group_arm(arm, &qualifier, head.as_ref()) {
                Some(q) => qualified.push(q),
                None => {
                    self.error(messages::union_set_group_arm(&qualifier.name), arm_span);
                    return None;
                }
            }
        }
        if qualified.len() == 1 {
            return qualified.pop();
        }
        Some(Type::Union { arms: qualified, span, qualifier: Some(qualifier) })
    }

    /// [type-array] `Array<T>`, the compiler-known array type: the element
    /// type is the one type argument, and the qualifiers written before
    /// `Array` are the array's own (`Mut Array<T>`, a group over the array),
    /// as the element's are inside the brackets (`Array<Mut T>`).
    fn array_type(&mut self, qualifiers: Vec<TypeRef>, base: TypeRef) -> Type {
        let span = base.span;
        let well_formed = base.args.len() == 1
            && base.value_args.is_empty()
            && base.from.is_empty()
            && base.at.is_none()
            && !base.binder
            && !base.established;
        if !well_formed {
            self.error(messages::type_array_arity(), span);
        }
        let elem = base.args.into_iter().next().unwrap_or(Type::Tuple { elems: Vec::new(), span });
        let array = Type::Array { elem: Box::new(elem), span };
        match qualifiers.first() {
            None => array,
            Some(first) => {
                let span = first.span.to(span);
                Type::QualifiedGroup { qualifiers, base: Box::new(array), span }
            }
        }
    }

    /// `(A, B) -> R`, `(A) [E] -> R`, `(A, B, C)` tuple, or `(T)` grouping.
    fn parse_paren_type(&mut self) -> Option<Type> {
        let start = self.expect(&TokenKind::LParen)?.span;
        let own_arms = std::mem::take(&mut self.paren_marked);
        self.group_depth += 1;
        let mut elems = Vec::new();
        let mut names: Vec<Option<Ident>> = Vec::new();
        while !self.at(&TokenKind::RParen) && !self.at_eof() {
            // A named fn-type parameter: `v: List<Int>` [fn-contract].
            let name = if matches!(self.peek().kind, TokenKind::Ident(_))
                && matches!(self.peek_at(1).kind, TokenKind::Colon)
            {
                let id = self.ident()?;
                self.bump(); // :
                Some(id)
            } else {
                None
            };
            self.marked_ok = own_arms && elems.is_empty() && name.is_none();
            let Some(ty) = self.parse_type() else {
                self.group_depth -= 1;
                return None;
            };
            names.push(name);
            elems.push(ty);
            if self.eat(&TokenKind::Comma).is_none() {
                break;
            }
        }
        self.group_depth -= 1;
        let end = self.expect(&TokenKind::RParen)?.span;

        let effects = if self.at(&TokenKind::LBracket) && self.same_line() {
            // [type-tuple] A `[` here opens a fn type's effect list
            // (`(Int) [] -> Str`) only when `->` follows; otherwise it is
            // left for the caller (a tuple type followed by something else),
            // so speculate and roll back.
            let snap = self.snapshot();
            match self.parse_effect_list() {
                Some(list) if self.at(&TokenKind::Arrow) && self.same_line() => Some(list),
                _ => {
                    self.rollback(snap);
                    None
                }
            }
        } else {
            None
        };
        if self.at(&TokenKind::Arrow) && self.same_line() {
            self.bump();
            if self.at(&TokenKind::LBracket) && self.same_line() {
                let span = self.peek().span;
                self.error(messages::fn_contract_bracketed_deductions(), span);
                return None;
            }
            let ret = self.parse_type()?;
            // [proj-infer] A root on a nested position of a fn type's
            // result (`-> Mut List<T in c>`): the value's result holds
            // borrows of its own parameter `c`. The synthesized entry lands
            // in the fn type's own contract list, which an `=>[f]` group
            // extends rather than replaces.
            let mut nested = nested_proj_roots(&ret);
            // [proj-root-slot] The roots a struct in the result names are its
            // lends too, as for a fn: `(xs: List<T>) -> Pair<T, T>(xs, xs)`.
            for r in struct_root_names(&ret) {
                if !names.iter().flatten().any(|n| n.name == r.name) {
                    continue;
                }
                match &mut nested {
                    Some((roots, _)) => {
                        if !roots.iter().any(|o| o.name == r.name) {
                            roots.push(r);
                        }
                    }
                    None => nested = Some((vec![r.clone()], r.span)),
                }
            }
            if let Some((sources, dspan)) = nested {
                let entry = Deduction {
                    target: DeductionTarget::Opaque,
                    kind: DeductionKind::Proj(sources),
                    span: dspan,
                };
                let span = start.to(ret.span());
                return Some(Type::Fn {
                    params: elems,
                    param_names: names,
                    effects,
                    deductions: Some(vec![entry]),
                    ret: Box::new(ret),
                    span,
                });
            }
            let span = start.to(ret.span());
            // The contract [fn-contract] is filled in by the enclosing fn
            // declaration's `=>[name]` group, if one is written.
            return Some(Type::Fn {
                params: elems,
                param_names: names,
                effects,
                deductions: None,
                ret: Box::new(ret),
                span,
            });
        }
        if names.iter().any(|n| n.is_some()) {
            self.error(messages::fn_contract_named_params_outside_fn_type(), start);
        }
        if let Some(effects) = effects {
            // `[...]` after a paren type only makes sense for fn types.
            let _ = effects;
            self.error(messages::syntax_expected_fn_type_arrow(), start);
        }
        if elems.len() == 1 {
            // [expr-group] A grouped type, its parentheses counted.
            let mut ty = elems.into_iter().next().unwrap();
            ty.group();
            return Some(ty);
        }
        let span = start.to(end);
        Some(Type::Tuple { elems, span })
    }

    /// `Name` or `Name<T, U>`.
    /// The name in a type reference: `Name`, or a dot-name `Ns.Name`
    /// [name-dot]. The dot is only taken when *both* segments are type
    /// names, so `person.name` (a field read) and `list.size()` (a
    /// dot-call) are untouched — the casing rule [name-casing] is what
    /// makes that decidable.
    fn type_ref_name(&mut self) -> Option<Ident> {
        // [obligation-spelling] The obligation keywords stand in qualifier
        // position: `once (A) -> B`, `canbe linear`. They carry
        // their keyword spelling as the name, so the checker and displays
        // agree with the source. `linear` parses here too — `canbe linear`
        // bounds arrive through this path — and the *checker* refuses it in
        // use-site type positions ([linear-group]: a per-value spelling
        // could be forgotten), keeping the diagnostic better than a parse
        // error.
        match self.kind() {
            TokenKind::KwOnce => {
                let span = self.bump().span;
                return Some(Ident { name: "once".to_string(), span });
            }
            TokenKind::KwLinear => {
                let span = self.bump().span;
                return Some(Ident { name: "linear".to_string(), span });
            }
            _ => {}
        }
        // [comptime-inline] A bare `field.type` in a type position is not the
        // language: a binder's type is spliced in brackets, `[field.type]`
        // (the CLI design record §13 (B)). Reported here and still read as the splice,
        // so a speculative parse that rolls back (a generic call's `<…>`)
        // does not turn it into a misleading error elsewhere.
        if matches!(&self.kind(), TokenKind::Ident(n) if n.starts_with(|c: char| c.is_lowercase()))
            && matches!(self.peek_at(1).kind, TokenKind::Dot)
            && matches!(self.peek_at(2).kind, TokenKind::KwType)
        {
            let binder = self.ident()?;
            self.bump();
            let end = self.bump().span;
            let span = binder.span.to(end);
            self.error(messages::comptime_inline_unbracketed_binder_type(&binder.name), span);
            return Some(Ident { name: format!("{}.type", binder.name), span });
        }
        let head = self.ident()?;
        // A leading `_` in a type position is the compiler's namespace: the
        // names it generates must not be writable, so that none can clash
        // with a program's own.
        if head.name.starts_with('_') {
            self.error(messages::comptime_hygiene_generated_name(&head.name), head.span);
            return Some(head);
        }
        if !head.name.starts_with(|c: char| c.is_uppercase()) {
            return Some(head);
        }
        if !self.at(&TokenKind::Dot) || !self.same_line() {
            return Some(head);
        }
        if !matches!(&self.peek_at(1).kind, TokenKind::Ident(n) if n.starts_with(|c: char| c.is_uppercase()))
        {
            return Some(head);
        }
        // [mod-namespace] A dotted type reference may have any number of
        // uppercase segments (`Outer.Inner.Thing`), since namespaces nest
        // [name-dot] [name-casing]. Each `.Uppercase` extends the name; the
        // whole dotted path is one key, as the two-segment form always was.
        let mut name = head.name;
        let mut span = head.span;
        while self.at(&TokenKind::Dot)
            && self.same_line()
            && matches!(&self.peek_at(1).kind, TokenKind::Ident(n) if n.starts_with(|c: char| c.is_uppercase()))
        {
            self.bump();
            let seg = self.ident()?;
            name = format!("{name}.{}", seg.name);
            span = span.to(seg.span);
        }
        Some(Ident { name, span })
    }

    /// [path-slash] A module path at the cursor, as a written name: the
    /// segments after the modules (a capitalized last one takes the
    /// `.Name` segments that follow it, `shop/Person.cmp`) as one name, and
    /// the modules as one dotted selector, the form `name@module` has. `Some(None)`
    /// when the cursor is on no path, `None` after a reported error.
    fn path_name(&mut self) -> Option<Option<(Ident, Ident)>> {
        if !self.at_path() {
            return Some(None);
        }
        let (name, module) = self.path_name_parts()?;
        let mut text = String::new();
        for (i, m) in module.iter().enumerate() {
            if i > 0 {
                text.push('.');
            }
            text.push_str(&m.name);
        }
        let span = module.first()?.span.to(module.last()?.span);
        Some(Some((name, Ident { name: text, span })))
    }

    /// [path-slash] The name and the modules of the path token at the cursor
    /// (consumed). A path that ends in `/` names a module and no name: an
    /// error here.
    fn path_name_parts(&mut self) -> Option<(Ident, Vec<Ident>)> {
        let (mut segs, trailing) = self.take_path()?;
        if trailing {
            let span = segs.first()?.span.to(segs.last()?.span);
            let text = segs.iter().map(|s| s.name.as_str()).collect::<Vec<_>>().join("/");
            self.error(messages::path_slash_trailing_not_a_name(&text), span);
            return None;
        }
        let mut name = segs.pop()?;
        if segs.is_empty() {
            return Some((name, segs));
        }
        // `shop/Person.cmp`: what follows a capitalized segment is its member.
        while name.name.starts_with(|c: char| c.is_uppercase())
            && self.at(&TokenKind::Dot)
            && self.touches_prev()
            && matches!(self.peek_at(1).kind, TokenKind::Ident(_))
            && self.peek_at(1).span.start == self.peek().span.end
        {
            self.bump();
            let seg = self.ident()?;
            name = Ident { name: format!("{}.{}", name.name, seg.name), span: name.span.to(seg.span) };
        }
        Some((name, segs))
    }

    /// [path-slash] At offset `at` from the cursor, a fn identity written by
    /// its full name in a value-argument block: `/by_len`, `/Person.cmp`
    /// (this module's own), `Person.cmp`, `Outer.Inner.cmp` (a namespaced
    /// fn), each followed by `,` or `)`. The tokens it takes.
    fn identity_by_full_name_at(&self, at: usize) -> Option<usize> {
        let mut i = at;
        let own = matches!(self.peek_at(i).kind, TokenKind::Slash)
            && self.peek_at(i).span.end == self.peek_at(i + 1).span.start;
        if own {
            i += 1;
        }
        let upper = |k: &TokenKind| matches!(k, TokenKind::Ident(n) if n.starts_with(|c: char| c.is_uppercase()));
        let lower = |k: &TokenKind| matches!(k, TokenKind::Ident(n) if n.starts_with(|c: char| c.is_lowercase()));
        if own && lower(&self.peek_at(i).kind) {
            return matches!(self.peek_at(i + 1).kind, TokenKind::Comma | TokenKind::RParen).then_some(i + 1 - at);
        }
        if !upper(&self.peek_at(i).kind) {
            return None;
        }
        while matches!(self.peek_at(i + 1).kind, TokenKind::Dot) && upper(&self.peek_at(i + 2).kind) {
            i += 2;
        }
        if matches!(self.peek_at(i + 1).kind, TokenKind::Dot)
            && lower(&self.peek_at(i + 2).kind)
            && matches!(self.peek_at(i + 3).kind, TokenKind::Comma | TokenKind::RParen)
        {
            return Some(i + 3 - at);
        }
        None
    }

    fn parse_type_ref(&mut self) -> Option<TypeRef> {
        self.parse_type_ref_opts(true)
    }

    /// [fn-type-named] `parse_type_ref` with a flag to suppress the
    /// value-argument block (`Heap(?cmp)`, `Buffer(8)`): a type-fn *name*
    /// never carries value args — a following `(` there is the function's
    /// parameter / argument list, not part of the type.
    fn parse_type_ref_opts(&mut self, allow_value_args: bool) -> Option<TypeRef> {
        // [mod-namespace] `.S` / `.S.T` — the leading-dot sugar: a reference whose
        // namespace is left to the expected type (D3/D4). Parsed as a name
        // that keeps its leading dot (`.S`), which no ordinary type can spell,
        // so the checker recognises and resolves it against the expected
        // type's exposed namespaces. Only uppercase segments follow the dot
        // (a type-like member); a lowercase one would be a field access.
        if self.at(&TokenKind::Dot)
            && matches!(&self.peek_at(1).kind, TokenKind::Ident(n) if n.starts_with(|c: char| c.is_uppercase()))
        {
            let dot = self.bump().span;
            let first = self.ident()?;
            let mut name_str = format!(".{}", first.name);
            let mut span = dot.to(first.span);
            while self.at(&TokenKind::Dot)
                && self.same_line()
                && matches!(&self.peek_at(1).kind, TokenKind::Ident(n) if n.starts_with(|c: char| c.is_uppercase()))
            {
                self.bump();
                let seg = self.ident()?;
                name_str = format!("{name_str}.{}", seg.name);
                span = span.to(seg.span);
            }
            return Some(TypeRef {
                name: Ident { name: name_str, span },
                args: Vec::new(),
                value_args: Vec::new(),
                from: Vec::new(),
                at: None,
                binder: false,
                established: false,
                union_head: false,
                alias: None,
                span,
            });
        }
        // [path-slash] `errors/Cancelled`, `core/list/size`: the module
        // path before the name, read as the `@` selector after it.
        let (name, mut at) = match self.path_name() {
            Some(Some((name, module))) => (name, Some(module)),
            Some(None) => (self.type_ref_name()?, None),
            None => return None,
        };
        let mut args = Vec::new();
        let mut end = name.span;
        // [cmp-carry] `cmp@Person` / `size@core.list` — a function **identity**
        // in a type-argument position, which is what a structure that holds an
        // ordering carries. The selector is what tells an identity from a type
        // without knowing the slot; a bare name is decided by the slot at
        // lowering, and where no slot expects one it stays an ordinary type.
        if at.is_none() && self.at(&TokenKind::At) && self.same_line() {
            self.bump();
            let sel = self.ident_dotted_path()?;
            end = sel.span;
            at = Some(sel);
        }
        let from = Vec::new();
        if self.at(&TokenKind::Lt) {
            // [syntax-space] `List <Int>`, and `List` / `<Int>` across a
            // line break, are refused and read as `List<Int>`.
            self.type_args_touch();
            self.group_depth += 1;
            self.bump();
            loop {
                if self.at(&TokenKind::Gt) || self.at_eof() {
                    break;
                }
                // [qual-value-arg] `?` in a `<…>` list is the old mixed
                // spelling: value arguments moved to the round-bracket block
                // (user decision 2026-09-23).
                if let Some(q) = self.eat(&TokenKind::Question).map(|t| t.span) {
                    self.error(messages::qual_value_arg_value_arg_in_generics(), q);
                    let _ = self.ident();
                    if self.eat(&TokenKind::Colon).is_some() {
                        let _ = self.ident();
                    }
                    if self.eat(&TokenKind::Comma).is_none() {
                        break;
                    }
                    continue;
                }
                let Some(ty) = self.parse_type() else {
                    self.group_depth -= 1;
                    return None;
                };
                args.push(ty);
                if self.eat(&TokenKind::Comma).is_none() {
                    break;
                }
            }
            self.group_depth -= 1;
            end = self.expect(&TokenKind::Gt)?.span;
        }
        // [qual-value-arg] The value-argument block: `Sorted(?cmp)`,
        // `Heap(min_by_age)`, `SortedSet<Str>(by_len)` — implicit binders and
        // fn identities, after the type generics, in round brackets (user
        // decision 2026-09-23).
        let mut value_args = Vec::new();
        // [syntax-space] Which parentheses are the arguments is decided by
        // spacing: a `(` touching the name (or its `>`) is its argument
        // list, as `InRange(0, 100) Int`; one after a space or a line break is
        // the type a qualifier qualifies, as `Ok (1, 2)`. A spaced list that
        // can only be arguments (`?cmp`, a value name) is refused and read
        // as the arguments, and so is a spaced one of constants where only
        // refs can stand (an `is` test) or a type follows it (`InRange (0,
        // 100) Int`). A touching one holding a type is refused and read as
        // the qualified type.
        let paren_here = allow_value_args && self.at(&TokenKind::LParen) && self.same_line();
        let touching = paren_here && self.touches_prev();
        let at_paren = paren_here && name.name != "proj";
        let constant_first = matches!(self.peek_at(1).kind, TokenKind::Int { .. } | TokenKind::Char(_) | TokenKind::Str(_))
            && matches!(self.peek_at(2).kind, TokenKind::Comma | TokenKind::RParen)
            // [qual-const] A negative constant: `InRange(-5, 5)`.
            || (matches!(self.peek_at(1).kind, TokenKind::Minus)
                && matches!(self.peek_at(2).kind, TokenKind::Int { .. })
                && matches!(self.peek_at(3).kind, TokenKind::Comma | TokenKind::RParen));
        let value_first = matches!(self.peek_at(1).kind, TokenKind::Question)
            // [path-slash] `SortedSet<Str>(core/str/by_len)`: a fn identity
            // written through its module.
            || (matches!(self.peek_at(1).kind, TokenKind::Path { trailing: false, .. })
                && matches!(self.peek_at(2).kind, TokenKind::Comma | TokenKind::RParen))
            || self.identity_by_full_name_at(1).is_some()
            || (matches!(&self.peek_at(1).kind, TokenKind::Ident(n) if n.starts_with(|c: char| c.is_lowercase()))
                && matches!(
                    self.peek_at(2).kind,
                    TokenKind::Comma | TokenKind::RParen | TokenKind::At | TokenKind::Dot | TokenKind::Pipe
                ))
            // [proj-root-none] A struct root holding no place, `None`, touching
            // its type: `Pair<Int, Int>(None, None)`.
            || (touching
                && matches!(&self.peek_at(1).kind, TokenKind::Ident(n) if n == "None")
                && matches!(self.peek_at(2).kind, TokenKind::Comma | TokenKind::RParen));
        let read_args = at_paren
            && (value_first
                || ((touching || self.refs_only || self.paren_then_type()) && constant_first));
        if touching && !read_args && from.is_empty() {
            let span = self.peek().span;
            self.error(messages::syntax_space_qualifier_touching(&name.name, true), span);
        }
        if read_args {
            self.args_touch();
            self.group_depth += 1;
            self.bump(); // (
            loop {
                if self.at(&TokenKind::RParen) || self.at_eof() {
                    break;
                }
                // [proj-root-slot] A slot or `None` first among the places a
                // struct root may be one of (`Two(?r | s)`): no place.
                let slot_first = matches!(self.peek().kind, TokenKind::Question)
                    && matches!(self.peek_at(1).kind, TokenKind::Ident(_))
                    && matches!(self.peek_at(2).kind, TokenKind::Pipe);
                let none_first = matches!(&self.peek().kind, TokenKind::Ident(n) if n == "None") && matches!(self.peek_at(1).kind, TokenKind::Pipe);
                if slot_first || none_first {
                    let span = self.peek().span;
                    self.error(messages::proj_root_slot_one_of_not_a_place(), span);
                    self.group_depth -= 1;
                    return None;
                }
                // [cmp-carry] `?cmp`: the signature's binder. [cmp-binder]
                // `?cmp: cmp2` — the binder introduced under another name.
                if let Some(q) = self.eat(&TokenKind::Question).map(|t| t.span) {
                    let Some(id) = self.ident_value("function slot") else {
                        self.group_depth -= 1;
                        return None;
                    };
                    let alias = if self.eat(&TokenKind::Colon).is_some() {
                        match self.ident_value("binder alias") {
                            Some(a) => Some(a),
                            None => {
                                self.group_depth -= 1;
                                return None;
                            }
                        }
                    } else {
                        None
                    };
                    let span = q.to(alias.as_ref().map(|a| a.span).unwrap_or(id.span));
                    value_args.push(Type::Named {
                        qualifiers: Vec::new(),
                        base: TypeRef {
                            alias,
                            name: id,
                            args: Vec::new(),
                            value_args: Vec::new(),
                            from: Vec::new(),
                            at: None,
                            binder: true,
                            established: false,
                            union_head: false,
                            span,
                        },
                    });
                    if self.eat(&TokenKind::Comma).is_none() {
                        break;
                    }
                    continue;
                }
                // [path-slash] A fn identity by its full name: `/by_len` (this
                // module's own), `Person.cmp` (a namespaced fn).
                if self.identity_by_full_name_at(0).is_some() {
                    let slash = self.at(&TokenKind::Slash).then(|| self.bump().span);
                    let mut segs = vec![self.ident()?];
                    while self.eat(&TokenKind::Dot).is_some() {
                        segs.push(self.ident()?);
                    }
                    let join = |segs: &[Ident]| Ident {
                        name: segs.iter().map(|s| s.name.as_str()).collect::<Vec<_>>().join("."),
                        span: segs[0].span.to(segs[segs.len() - 1].span),
                    };
                    let (name, at) = match slash {
                        Some(slash) => (join(&segs), Ident { name: OWN_SELECTOR.to_string(), span: slash }),
                        None => {
                            let last = segs.pop()?;
                            (last, join(&segs))
                        }
                    };
                    let span = at.span.to(name.span);
                    value_args.push(Type::Named {
                        qualifiers: Vec::new(),
                        base: TypeRef {
                            alias: None,
                            name,
                            args: Vec::new(),
                            value_args: Vec::new(),
                            from: Vec::new(),
                            at: Some(at),
                            binder: false,
                            established: false,
                            union_head: false,
                            span,
                        },
                    });
                    if self.eat(&TokenKind::Comma).is_none() {
                        break;
                    }
                    continue;
                }
                // [qual-const] A **constant** filling a value slot:
                // `InRange(0, 65535) Int`, `Short('p')`, `Prefix("arn:")`.
                // Carried as a ref named by its text — digits, `'c'`, or
                // `"text"` — since the AST's type language has no literal
                // node; the lowering reads it back (`Const::parse`), a
                // recorded shortcut.
                // [qual-const] A negative constant, `-5`: the sign and the
                // digits as one constant.
                if matches!(self.peek().kind, TokenKind::Minus) && matches!(self.peek_at(1).kind, TokenKind::Int { .. }) {
                    let minus = self.bump().span;
                    let TokenKind::Int { value, .. } = self.peek().kind.clone() else { unreachable!() };
                    let span = minus.to(self.bump().span);
                    value_args.push(Type::Named {
                        qualifiers: Vec::new(),
                        base: TypeRef {
                            alias: None,
                            name: Ident { name: format!("-{value}"), span },
                            args: Vec::new(),
                            value_args: Vec::new(),
                            from: Vec::new(),
                            at: None,
                            binder: false,
                            established: false,
                            union_head: false,
                            span,
                        },
                    });
                    if self.eat(&TokenKind::Comma).is_none() {
                        break;
                    }
                    continue;
                }
                let constant = match self.peek().kind.clone() {
                    TokenKind::Int { value, .. } => Some(value.to_string()),
                    TokenKind::Char(c) => Some(format!("'{c}'")),
                    TokenKind::Str(parts) => {
                        let mut text = String::new();
                        let mut plain = true;
                        for part in parts {
                            match part {
                                StrPart::Text { text: t, .. } => text.push_str(&t),
                                StrPart::Interp { .. } => plain = false,
                            }
                        }
                        if !plain {
                            let span = self.peek().span;
                            self.error(messages::qual_const_interpolated(), span);
                        }
                        Some(format!("\"{text}\""))
                    }
                    _ => None,
                };
                if let Some(value) = constant {
                    let span = self.bump().span;
                    value_args.push(Type::Named {
                        qualifiers: Vec::new(),
                        base: TypeRef {
                            alias: None,
                            name: Ident {
                                name: value.to_string(),
                                span,
                            },
                            args: Vec::new(),
                            value_args: Vec::new(),
                            from: Vec::new(),
                            at: None,
                            binder: false,
                            established: false,
                            union_head: false,
                            span,
                        },
                    });
                    if self.eat(&TokenKind::Comma).is_none() {
                        break;
                    }
                    continue;
                }
                // [proj-root-slot] A struct root that may be one of several
                // places: `Two(t | s)`, a union of their names (the checker
                // refuses it anywhere but a struct's roots). Places only: a
                // slot or `None` is no place to be one of.
                if matches!(&self.peek().kind, TokenKind::Ident(n) if n.starts_with(|c: char| c.is_lowercase()))
                    && matches!(self.peek_at(self.root_path_len()).kind, TokenKind::Pipe)
                {
                    let mut arms = Vec::new();
                    loop {
                        let place = match &self.peek().kind {
                            // [proj-root-path] A place may be a path below a variable.
                            TokenKind::Ident(n) if n.starts_with(|c: char| c.is_lowercase()) => {
                                let root = self.ident()?;
                                self.parse_root_path(root)
                            }
                            _ => {
                                let span = self.peek().span;
                                self.error(messages::proj_root_slot_one_of_not_a_place(), span);
                                self.group_depth -= 1;
                                return None;
                            }
                        };
                        let span = place.span;
                        arms.push(Type::Named {
                            qualifiers: Vec::new(),
                            base: TypeRef {
                                alias: None,
                                name: place,
                                args: Vec::new(),
                                value_args: Vec::new(),
                                from: Vec::new(),
                                at: None,
                                binder: false,
                                established: false,
                                union_head: false,
                                span,
                            },
                        });
                        if self.eat(&TokenKind::Pipe).is_none() {
                            break;
                        }
                    }
                    let span = arms[0].span().to(arms[arms.len() - 1].span());
                    value_args.push(Type::Union { arms, span, qualifier: None });
                    if self.eat(&TokenKind::Comma).is_none() {
                        break;
                    }
                    continue;
                }
                // [qual-depend] A **place** filling a value slot:
                // `KeyOf(m)`, `ValidFor(state.data)` — a lowercase name,
                // possibly a field chain. Parsed here because
                // `parse_type` reads a dot after a lowercase name as
                // nothing (types are uppercase [name-casing]).
                if matches!(&self.peek().kind, TokenKind::Ident(n) if n.starts_with(|c: char| c.is_lowercase()))
                    && matches!(self.peek_at(1).kind, TokenKind::Dot)
                {
                    let head = self.ident()?;
                    let mut path = head.name.clone();
                    let start_span = head.span;
                    let mut end_span = head.span;
                    while self.eat(&TokenKind::Dot).is_some() {
                        let part = self.ident()?;
                        path.push('.');
                        path.push_str(&part.name);
                        end_span = part.span;
                    }
                    let span = start_span.to(end_span);
                    value_args.push(Type::Named {
                        qualifiers: Vec::new(),
                        base: TypeRef {
                            alias: None,
                            name: Ident { name: path, span },
                            args: Vec::new(),
                            value_args: Vec::new(),
                            from: Vec::new(),
                            at: None,
                            binder: false,
                            established: false,
                            union_head: false,
                            span,
                        },
                    });
                    if self.eat(&TokenKind::Comma).is_none() {
                        break;
                    }
                    continue;
                }
                let Some(ty) = self.parse_type() else {
                    self.group_depth -= 1;
                    return None;
                };
                value_args.push(ty);
                if self.eat(&TokenKind::Comma).is_none() {
                    break;
                }
            }
            self.group_depth -= 1;
            end = self.expect(&TokenKind::RParen)?.span;
        }
        // [syntax-space] What a qualifier qualifies is a space away from its
        // arguments' `)`: `InRange(0, 9)Int` is refused, and read as
        // `InRange(0, 9) Int`.
        if (!from.is_empty() || !value_args.is_empty())
            && self.touches_prev()
            && matches!(
                self.kind(),
                TokenKind::Ident(_)
                    | TokenKind::KwOnce
                    | TokenKind::KwLinear
                    | TokenKind::LParen
                    | TokenKind::Int { .. }
                    | TokenKind::Str(_)
                    | TokenKind::Char(_)
            )
        {
            let span = self.peek().span;
            let qual = self.text_of(name.span.to(end)).map_or_else(|| format!("{}(…)", name.name), str::to_string);
            let next = match self.kind() {
                TokenKind::Ident(n) => n.clone(),
                _ => "…".to_string(),
            };
            self.error(messages::syntax_space_qualifier_touching(&format!("{qual} {next}"), false), span);
        }
        let span = name.span.to(end);
        Some(TypeRef {
            alias: None,
            name,
            args,
            value_args,
            from,
            at,
            binder: false,
            established: false,
            union_head: false,
            span,
        })
    }

    // --- Blocks and statements ---

    /// [iter-fn] An `iter fn`'s body: the `state Name { … }` block naming the
    /// iterator struct (user decision 2026-10-20, R3/R4), then ordinary
    /// statements. The block is *declarations only* (user decision
    /// 2026-09-09) — it is the pass's shape, not code that runs — so it is
    /// parsed with the same `parse_field_decl` a struct body uses, and every
    /// field needs an initializer. The type may be written (`i: Int = 0`) or
    /// inferred from the initializer (`i = 0`) [handler-state-infer]. The block may be
    /// empty: the struct then holds the parameters only.
    fn parse_iter_body(
        &mut self,
        state: &mut Vec<FieldDecl>,
        state_name: &mut Option<Ident>,
    ) -> Option<Block> {
        let start = self.expect(&TokenKind::LBrace)?.span;
        let saved_depth = std::mem::replace(&mut self.group_depth, 0);
        let saved_no_struct = std::mem::replace(&mut self.no_struct, false);
        let mut joined = None;
        if !self.at(&TokenKind::KwState) {
            self.error(messages::iter_fn_missing_state(), self.peek().span);
        } else {
            let state_span = self.peek().span;
            self.bump();
            if self.at_ident() {
                *state_name = self.ident();
            } else {
                self.error(messages::iter_fn_unnamed_state(), state_span);
            }
            if self.expect(&TokenKind::LBrace).is_some() {
                while !self.at(&TokenKind::RBrace) && !self.at_eof() {
                    let before = self.pos;
                    match self.parse_field_decl(true) {
                        Some(field) => {
                            if field.default.is_none() {
                                self.error(
                                    messages::iter_fn_state_missing_initializer(&field.name.name),
                                    field.span,
                                );
                            }
                            state.push(field);
                        }
                        None => self.recover_in_block(),
                    }
                    if self.pos == before {
                        self.bump();
                    }
                    self.eat(&TokenKind::Comma);
                }
                self.expect(&TokenKind::RBrace)?;
                // [stmt-line] The `state` block is the body's first line.
                joined = self.joined_here().map(Joined::Line);
            }
        }
        let stmts = self.parse_stmt_list(Self::parse_stmt, joined);
        self.group_depth = saved_depth;
        self.no_struct = saved_no_struct;
        let end = self.expect(&TokenKind::RBrace)?.span;
        Some(Block {
            stmts,
            span: start.to(end),
            terminal: false,
        })
    }

    /// [expr-terminal-scope] Runs `f` with terminal-`...` bodies **disallowed** —
    /// used for every sub-expression (a condition, an operand, a call
    /// argument, a `let` value), so `...` is a body only for the construct
    /// that *is* a statement. Restores the flag afterwards.
    fn sub_expr<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        let saved = std::mem::replace(&mut self.allow_terminal, false);
        let out = f(self);
        self.allow_terminal = saved;
        out
    }

    /// [expr-terminal-scope] The remaining statements of the enclosing block as a
    /// `Block` — a terminal scope's body. The enclosing `parse_block` loop sees
    /// `}` next and ends, so nothing may follow at the same level.
    /// [stmt-line] The head (`for x in xs ...`, `if c ... else { … }`, a
    /// `(x) -> ...` argument) is a statement of its own line, so the body's
    /// first statement starts on the next one; one written on the head's
    /// line is refused naming the braces form (`stmt-line:after-terminal`).
    /// `ellipsis` is the head's `...`.
    fn parse_terminal_rest(&mut self, ellipsis: Span) -> Block {
        let start = self.peek().span;
        let saved_depth = std::mem::replace(&mut self.group_depth, 0);
        let saved_no_struct = std::mem::replace(&mut self.no_struct, false);
        let joined = self.joined_here().map(|first| Joined::Terminal(first, self.terminal_head(ellipsis, first)));
        let stmts = self.parse_stmt_list(Self::parse_block_stmt, joined);
        self.group_depth = saved_depth;
        self.no_struct = saved_no_struct;
        let end = self.peek().span;
        let span = start.to(end);
        // [syntax-lowered] The spelling, kept on the block.
        Block { stmts, span, terminal: true }
    }

    /// [expr-terminal-scope] Parses a body-taking construct's body for the simple
    /// constructs (`try`/`while`/`for`/`waitfor`, which take no inline `else`
    /// after a terminal `...`): a braced block, or — only when the construct is
    /// itself a statement — a terminal `...` whose body is the rest of the
    /// enclosing block. The second element is `true` for the terminal form.
    fn parse_body(&mut self, what: &str) -> Option<(Block, bool)> {
        if self.at(&TokenKind::Ellipsis) {
            if !self.allow_terminal || self.group_depth != 0 {
                let span = self.peek().span;
                self.error(messages::expr_terminal_scope_nested_body(what), span);
                return None;
            }
            let ellipsis = self.bump().span;
            return Some((self.parse_terminal_rest(ellipsis), true));
        }
        Some((self.parse_block()?, false))
    }

    fn parse_block(&mut self) -> Option<Block> {
        let start = self.expect(&TokenKind::LBrace)?.span;
        // Blocks reset grouping: statements inside are newline-terminated
        // even when the block itself appears inside parentheses.
        let saved_depth = std::mem::replace(&mut self.group_depth, 0);
        let saved_no_struct = std::mem::replace(&mut self.no_struct, false);
        // [expr-terminal-lambda] A nested block is not the enclosing statement's
        // expression tree; `parse_block_stmt` re-arms the flag per statement.
        let saved_in_stmt = std::mem::replace(&mut self.in_stmt_expr, false);
        let stmts = self.parse_stmt_list(Self::parse_block_stmt, None);
        self.group_depth = saved_depth;
        self.no_struct = saved_no_struct;
        self.in_stmt_expr = saved_in_stmt;
        let end = self.expect(&TokenKind::RBrace)?.span;
        Some(Block {
            stmts,
            span: start.to(end),
            terminal: false,
        })
    }

    /// [expr-terminal-scope] [expr-terminal-lambda] One statement of a block, with the
    /// terminal-scope flags set for its own expression and the trailing-lambda
    /// capture run afterwards. Shared by `parse_block` and
    /// `parse_terminal_rest`.
    fn parse_block_stmt(&mut self) -> Option<Stmt> {
        // [expr-terminal-scope] A statement's own expression may end in a terminal
        // `...` body; a sub-expression may not. [expr-terminal-lambda] And its last
        // call argument may be a `(…) -> ...` lambda, allowed through the whole
        // statement expression tree (`in_stmt_expr`).
        self.allow_terminal = true;
        self.in_stmt_expr = true;
        let start = self.peek().span.start;
        let saved_start = std::mem::replace(&mut self.stmt_start, start);
        let mut stmt = self.parse_stmt();
        self.allow_terminal = false;
        self.in_stmt_expr = false;
        // [expr-terminal-lambda] If a trailing `(…) -> ...` lambda was parsed, the
        // rest of the enclosing block is now its body.
        if let Some(ellipsis) = self.pending_terminal_lambda.take() {
            let rest = self.parse_terminal_rest(ellipsis);
            if let Some(s) = &mut stmt {
                fill_terminal_lambda(s, rest);
            }
        }
        self.stmt_start = saved_start;
        stmt
    }

    /// [stmt-line] A block's statements, up to its `}` (or the end of the
    /// input), each read by `stmt`. Salvo has no statement separator: a
    /// statement ends at its line's end, so one that begins on the line of
    /// the statement before it is refused, once, at its first token. The
    /// statement is still parsed and kept, so parsing continues as if it had
    /// been on its own line. The error waits for that statement to parse, so
    /// a stray token after a statement (`f(x) )`) reports only what it is,
    /// not also where it sits. `joined` is the first statement's own token
    /// when what precedes the list ended a line's statement already (a
    /// terminal `...` head, an `iter fn`'s `state { … }`), else `None`.
    fn parse_stmt_list(&mut self, stmt: fn(&mut Self) -> Option<Stmt>, mut joined: Option<Joined>) -> Vec<Stmt> {
        let mut stmts = Vec::new();
        while !self.at(&TokenKind::RBrace) && !self.at_eof() {
            let before = self.pos;
            let mark = self.diagnostics.len();
            match stmt(self) {
                Some(s) => {
                    self.end_of_line(&mut joined, mark, "statement");
                    stmts.push(s);
                }
                None => {
                    joined = None;
                    self.recover_in_block();
                }
            }
            if self.pos == before {
                self.bump();
            }
        }
        stmts
    }

    /// [stmt-line] Called after a statement or declaration parsed, `mark`
    /// being the diagnostic count before it: refuses it if it began on the
    /// line of the one before (`joined`), and records whether the next one
    /// begins on this one's line. The `}` closing the list, or the end of
    /// the input, may follow on the line.
    fn end_of_line(&mut self, joined: &mut Option<Joined>, mark: usize, what: &str) {
        let refused = match joined.take() {
            Some(Joined::Line(span)) => Some(Diagnostic::error(messages::stmt_line_same_line(what), span)),
            Some(Joined::Terminal(span, braces)) => {
                let fix = self.braces_form(braces);
                Some(Diagnostic::error(messages::stmt_line_after_terminal(fix.as_deref()), span))
            }
            None => None,
        };
        if let Some(d) = refused {
            self.diagnostics.insert(mark, d);
        }
        *joined = self.joined_here().map(Joined::Line);
    }

    /// [stmt-line] The text of a terminal `...` head's statement around its
    /// `...` (`ellipsis`), for a body begun on the head's line at `first`:
    /// the statement up to the `...`, and what the head wrote after it (an
    /// inline `else { … }`, a call's closing `)`). `None` when either spans
    /// lines.
    fn terminal_head(&self, ellipsis: Span, first: Span) -> Option<Braces> {
        let text = |a: u32, b: u32| self.source.get(a as usize..b as usize);
        let head = text(self.stmt_start, ellipsis.start)?.trim_end();
        let tail = text(ellipsis.end, first.start)?.trim();
        (!head.is_empty() && !head.contains('\n') && !tail.contains('\n'))
            .then(|| Braces { head: head.to_string(), tail: tail.to_string(), first: first.start })
    }

    /// [stmt-line] The statement of `braces` with its body in braces, once
    /// that body's first statement has parsed: `None` when that statement
    /// ran past its line or is not the whole body (another follows it, on
    /// the line or below), or the form would be longer than a message can
    /// show.
    fn braces_form(&self, braces: Option<Braces>) -> Option<String> {
        let Braces { head, tail, first } = braces?;
        let end = self.tokens[..self.pos].last()?.span.end;
        let body = self.source.get(first as usize..end as usize)?;
        // The braces hold the whole body, or the fix would move what follows
        // out of the construct.
        let whole = self.at(&TokenKind::RBrace) || self.at_eof();
        if body.contains('\n') || !whole {
            return None;
        }
        let form = match tail.as_str() {
            "" => format!("{head} {{ {body} }}"),
            t if t.starts_with("else") || t.starts_with("while") => format!("{head} {{ {body} }} {t}"),
            t => format!("{head} {{ {body} }}{t}"),
        };
        (form.chars().count() <= BRACES_FORM_WIDTH).then_some(form)
    }

    /// [stmt-line] The current token's span when it begins a statement or
    /// declaration on the line of what was just read: not a newline before
    /// it, and not the `}` closing the list or the end of the input.
    fn joined_here(&self) -> Option<Span> {
        (!self.at(&TokenKind::RBrace) && !self.at_eof() && !self.peek().newline_before)
            .then(|| self.peek().span)
    }

    /// Skips to the start of the next statement (a token on a new line) or
    /// the end of the block.
    fn recover_in_block(&mut self) {
        let mut depth = 0u32;
        while !self.at_eof() {
            match self.kind() {
                TokenKind::LBrace => depth += 1,
                TokenKind::RBrace => {
                    if depth == 0 {
                        return;
                    }
                    depth -= 1;
                }
                _ if depth == 0 && self.peek().newline_before => return,
                _ => {}
            }
            self.bump();
        }
    }

    fn parse_stmt(&mut self) -> Option<Stmt> {
        let before = self.field_tuples.len();
        let stmt = self.parse_stmt_inner();
        // [assign-tuple] The short forms this statement's own expressions
        // hold (a nested statement took its own): only an assignment's left
        // side may be one, or an element of a tuple there.
        let spans = self.field_tuples.split_off(before.min(self.field_tuples.len()));
        let leaves = |target: &Expr| -> Vec<Span> {
            assign_leaves(target)
                .into_iter()
                .filter_map(|(_, e)| match e {
                    Expr::Sugar(s) if matches!(**s, Sugar::Fields { .. }) => Some(s.span()),
                    _ => None,
                })
                .collect()
        };
        let mut stmt = stmt;
        // A statement writing a short form already refused is read as
        // nothing, as a compound one is: the places it would write are not
        // the ones meant (one mistake, one diagnostic).
        let refused = |allowed: &[Span]| spans.iter().any(|(s, ok)| !ok && allowed.contains(s));
        let allowed = match &stmt {
            Some(Stmt::Assign { target, .. }) => leaves(target),
            // A compound assignment writes one place: refused, and read as
            // nothing, so the arithmetic it would lower to reports nothing
            // more (one mistake, one diagnostic).
            Some(Stmt::CompoundAssign { target, span, .. }) if matches!(target, Expr::Tuple { .. }) || !leaves(target).is_empty() => {
                self.error(messages::assign_tuple_compound(), target.span());
                let allowed = leaves(target);
                stmt = Some(Stmt::Expr(Expr::Error { span: *span }));
                allowed
            }
            _ => Vec::new(),
        };
        if let Some(Stmt::Assign { span, .. }) = &stmt {
            if refused(&allowed) {
                stmt = Some(Stmt::Expr(Expr::Error { span: *span }));
            }
        }
        for (span, _) in spans {
            if !allowed.contains(&span) {
                self.error(messages::assign_tuple_short_not_target(), span);
            }
        }
        stmt
    }

    fn parse_stmt_inner(&mut self) -> Option<Stmt> {
        match self.kind() {
            TokenKind::KwLet | TokenKind::KwConst => self.parse_let(),
            // [comptime-inline] `[for …]` / `[if …]` / `[when …]`: a bracketed
            // head is a compile-time construct (user decision 2026-09-29,
            // replacing the `inline` word) — brackets appear exactly where the
            // same text without them would be runtime Salvo.
            TokenKind::LBracket
                if matches!(
                    self.peek_at(1).kind,
                    TokenKind::KwFor | TokenKind::KwIf | TokenKind::KwWhen | TokenKind::KwLet
                ) =>
            {
                self.parse_inline().map(Stmt::Comp)
            }
            // [comptime-refuse] `refuse!("…")`.
            TokenKind::Ident(w)
                if w == REFUSE_FORM && matches!(self.peek_at(1).kind, TokenKind::Bang) =>
            {
                let start = self.bump().span;
                self.name_suffix_touch();
                self.bump();
                self.require_compfn(start, "`refuse!`");
                self.args_touch();
                self.expect(&TokenKind::LParen)?;
                self.group_depth += 1;
                let message = self.parse_expr();
                self.group_depth -= 1;
                let message = message?;
                let end = self.expect(&TokenKind::RParen)?.span;
                Some(Stmt::Comp(CompStmt::Refuse {
                    message,
                    span: start.to(end),
                }))
            }
            // [fn-rename] In force from here to the end of the block.
            TokenKind::KwRename => self.parse_rename().map(Stmt::Rename),
            // [alias] `alias { str, pos } = parsing` / `alias str = parsing.str`:
            // a contextual keyword, read only at a statement's start before
            // what it names, so `alias` stays an ordinary name everywhere else.
            TokenKind::Ident(w) if w == ALIAS_WORD && self.alias_follows() => self.parse_alias(),
            // [loop-do] A statement only, so it is read here and nowhere in
            // `parse_primary`.
            TokenKind::KwDo => self.parse_do().map(Stmt::Expr),
            TokenKind::KwUse => {
                let start = self.bump().span;
                // [effect-eff-handle] Share one parser with the expression form; the
                // statement is the discarded-value case.
                let Expr::Use { handler, with_items, span } = self.parse_use_expr(start)? else {
                    return None;
                };
                Some(Stmt::Use {
                    handler: *handler,
                    with_items,
                    span,
                })
            }
            _ => {
                if self.binary_leads_line() {
                    return None;
                }
                let expr = self.parse_expr()?;
                // [qual-retype] `place ::= -Mut`, kept as written
                // [syntax-lowered]: it is `place = place :: -Mut`.
                if self.at(&TokenKind::ColonColonEq) && self.same_line() {
                    let op = self.bump().span;
                    let retype = self.parse_retype(op)?;
                    let span = expr.span().to(retype.span);
                    return Some(Stmt::Retype { target: expr, retype, span });
                }
                if self.at(&TokenKind::Eq) && self.same_line() {
                    self.bump();
                    let value = self.sub_expr(|p| p.parse_expr())?;
                    let span = expr.span().to(value.span());
                    return Some(Stmt::Assign {
                        target: expr,
                        value,
                        span,
                    });
                }
                // [op-compound] `x += e`, kept as written [syntax-lowered]:
                // `x = x + e` is written before resolution.
                if let Some(op) = compound_op(self.kind()) {
                    if self.same_line() {
                        let op_span = self.bump().span;
                        let value = self.sub_expr(|p| p.parse_expr())?;
                        let span = expr.span().to(value.span());
                        return Some(Stmt::CompoundAssign { target: expr, op, op_span, value, span });
                    }
                }
                Some(Stmt::Expr(expr))
            }
        }
    }

    /// True when a `return`/`break` is followed by a value expression on the
    /// same line.
    fn stmt_value_follows(&self) -> bool {
        if self.peek().newline_before {
            return false;
        }
        !matches!(self.kind(), TokenKind::RBrace | TokenKind::Eof)
    }

    /// [comptime-inline] Each comptime form is legal only inside a `compfn`;
    /// elsewhere the error names the scope rather than reporting a bare
    /// "expected item".
    fn require_compfn(&mut self, span: Span, what: &str) {
        if !self.in_compfn {
            self.error(messages::comptime_inline_outside_compfn(what), span);
        }
    }

    /// `[for field in T.fields] { … }`, `[if <cond>] { … } else { … }`,
    /// `[when field.type.kind] { is Struct { … } … }`, `[when value] { [arm] { … }
    /// }`. [expr-terminal-scope] `[for …]` and `[if …]` also take a terminal `...`
    /// body, as `for` and `if` do: the rest of the enclosing block.
    fn parse_inline(&mut self) -> Option<CompStmt> {
        let start = self.expect(&TokenKind::LBracket)?.span;
        self.require_compfn(start, "a `[for …]`/`[if …]`/`[when …]` head");
        match self.kind() {
            // [comptime-eval] `[let name = expr]`: a compile-time value for
            // the rest of the block.
            TokenKind::KwLet => {
                self.bump();
                let name = self.ident_value("name")?;
                self.expect(&TokenKind::Eq)?;
                let value = self.parse_comp_expr()?;
                let end = self.expect(&TokenKind::RBracket)?.span;
                Some(CompStmt::Let { name, value, span: start.to(end) })
            }
            TokenKind::KwFor => {
                self.bump();
                let binder = self.ident_value("binder")?;
                self.expect(&TokenKind::KwIn)?;
                let seq = self.parse_comp_expr()?;
                self.expect(&TokenKind::RBracket)?;
                // [expr-terminal-scope] `[for f in T.fields] ...`: the rest of the
                // block, once per field.
                let (body, _terminal) = self.parse_body("the `[for …]`")?;
                let span = start.to(body.span);
                Some(CompStmt::For {
                    binder,
                    seq,
                    body,
                    span,
                })
            }
            TokenKind::KwIf => {
                self.bump();
                let cond = self.parse_comp_expr()?;
                self.expect(&TokenKind::RBracket)?;
                // [expr-terminal-scope] `[if cond] ...` keeps the rest of the block
                // when the condition holds; an optional braced `else { … }`
                // written inline right after the `...` is kept instead when it
                // does not — the runtime `if cond ...` shape.
                if self.at(&TokenKind::Ellipsis) {
                    if !self.allow_terminal || self.group_depth != 0 {
                        let span = self.peek().span;
                        self.error(messages::expr_terminal_scope_nested_comptime_if(), span);
                        return None;
                    }
                    let ellipsis = self.bump().span;
                    let mut else_ = None;
                    if self.at(&TokenKind::KwElse) {
                        self.bump();
                        if self.at(&TokenKind::Ellipsis) {
                            let span = self.peek().span;
                            self.error(
                                messages::expr_terminal_scope_terminal_comptime_if_else(),
                                span,
                            );
                            return None;
                        }
                        else_ = Some(self.parse_block()?);
                    }
                    let then = self.parse_terminal_rest(ellipsis);
                    // The rest follows the `else`, so it is what the statement ends with.
                    let span = start.to(then.span);
                    return Some(CompStmt::If { cond, then, else_, span });
                }
                let then = self.parse_block()?;
                let mut end = then.span;
                let else_ = if self.at(&TokenKind::KwElse) {
                    self.bump();
                    let b = self.parse_block()?;
                    end = b.span;
                    Some(b)
                } else {
                    None
                };
                Some(CompStmt::If {
                    cond,
                    then,
                    else_,
                    span: start.to(end),
                })
            }
            _ => {
                self.expect(&TokenKind::KwWhen)?;
                // [comptime-name] `[when field.name] { is "a" | "b" { … } … }`.
                if let TokenKind::Ident(b) = self.kind().clone() {
                    if b.starts_with(|c: char| c.is_lowercase())
                        && matches!(self.peek_at(1).kind, TokenKind::Dot)
                        && matches!(&self.peek_at(2).kind, TokenKind::Ident(p) if p == "name")
                        && matches!(self.peek_at(3).kind, TokenKind::RBracket)
                    {
                        let binder = self.ident()?;
                        self.bump();
                        self.bump();
                        self.expect(&TokenKind::RBracket)?;
                        return self.parse_inline_when_name(start, binder);
                    }
                    // [comptime-kind] `[when field.kind] { is … }`: a kind is
                    // the type's (`field.type.kind`), and a binder has none;
                    // carried as a kind dispatch over the binder itself
                    // (`via_type: false`), which the expansion reports with
                    // the spelling to write.
                    if b.starts_with(|c: char| c.is_lowercase())
                        && matches!(self.peek_at(1).kind, TokenKind::Dot)
                        && matches!(&self.peek_at(2).kind, TokenKind::Ident(p) if p == "kind")
                        && matches!(self.peek_at(3).kind, TokenKind::RBracket)
                        && matches!(self.peek_at(4).kind, TokenKind::LBrace)
                        && matches!(self.peek_at(5).kind, TokenKind::KwIs | TokenKind::KwElse | TokenKind::RBrace)
                    {
                        let root = self.ident()?;
                        self.bump();
                        let end = self.bump().span;
                        self.expect(&TokenKind::RBracket)?;
                        let ty = CompTy { span: root.span.to(end), root, via_type: false, args: Vec::new() };
                        return self.parse_inline_when_kind(start, ty);
                    }
                }
                // [comptime-kind] A type subject (`T`, `field.type`) with
                // `.kind` opens the kind dispatch; a value subject the arm
                // dispatch. The brace decides which was meant: `{ is Kind`
                // against `{ [arm]`. A binder's type's kind,
                // `field.type.kind`, is spanned to its `kind`, the member
                // hovered.
                let snap = self.snapshot();
                if let Some(mut ty) = self.try_parse_comp_ty() {
                    if self.at(&TokenKind::Dot)
                        && matches!(&self.peek_at(1).kind, TokenKind::Ident(n) if n == "kind")
                        && matches!(self.peek_at(2).kind, TokenKind::RBracket)
                    {
                        self.bump();
                        let kind = self.bump().span;
                        self.bump();
                        if ty.via_type {
                            ty.span = ty.span.to(kind);
                        }
                        return self.parse_inline_when_kind(start, ty);
                    }
                    if self.at(&TokenKind::RBracket)
                        && matches!(self.peek_at(1).kind, TokenKind::LBrace)
                        && matches!(self.peek_at(2).kind, TokenKind::KwIs | TokenKind::KwElse | TokenKind::RBrace)
                    {
                        // [comptime-pattern] A dispatch over the type itself,
                        // by pattern. (A kind dispatch is over `.kind`
                        // [comptime-kind]: a kind word here is a type name, and
                        // the expansion says so when none is declared.)
                        self.bump();
                        return self.parse_inline_when_type(start, ty);
                    }
                }
                self.rollback(snap);
                let saved_no_struct = std::mem::replace(&mut self.no_struct, true);
                let value = self.parse_expr();
                self.no_struct = saved_no_struct;
                let value = value?;
                self.expect(&TokenKind::RBracket)?;
                self.expect(&TokenKind::LBrace)?;
                self.expect(&TokenKind::LBracket)?;
                let binder = self.ident_value("arm binder")?;
                self.expect(&TokenKind::RBracket)?;
                let body = self.parse_block()?;
                if !self.at(&TokenKind::RBrace) {
                    let sp = self.peek().span;
                    self.error(messages::comptime_inline_union_when_arms(), sp);
                }
                let end = self.expect(&TokenKind::RBrace)?.span;
                Some(CompStmt::WhenArms {
                    value,
                    binder,
                    body,
                    span: start.to(end),
                })
            }
        }
    }

    /// [comptime-name] The arms of a `[when field.name]`: `is "a" | "b" { … }`,
    /// and an optional `else`.
    fn parse_inline_when_name(&mut self, start: Span, binder: Ident) -> Option<CompStmt> {
        self.expect(&TokenKind::LBrace)?;
        let mut arms = Vec::new();
        while !self.at(&TokenKind::RBrace) && !self.at_eof() {
            if self.at(&TokenKind::KwElse) {
                self.comp_when_else("name the rest in an arm — `is \"a\" | \"b\" { … }` — since the arms cover every field (or arm) name")?;
                continue;
            }
            let head = self.expect(&TokenKind::KwIs)?.span;
            let lits = self.comp_name_lits()?;
            let body = self.parse_block()?;
            let span = head.to(body.span);
            arms.push(NameArm { lits, body, span });
        }
        let end = self.expect(&TokenKind::RBrace)?.span;
        Some(CompStmt::WhenName {
            binder,
            arms,
            span: start.to(end),
        })
    }

    /// [when-exhaustive] An `else` in a comptime `[when]` with a subject: refused,
    /// as an ordinary `when` refuses one — the arms are the cases, and covering
    /// them is what is checked (user decision 2026-10-20). The block is read
    /// and dropped, so the rest of the dispatch still parses.
    fn comp_when_else(&mut self, remedy: &str) -> Option<()> {
        let span = self.bump().span;
        self.error(messages::when_exhaustive_comptime_when_else(remedy), span);
        self.parse_block()?;
        Some(())
    }

    fn parse_inline_when_kind(&mut self, start: Span, ty: CompTy) -> Option<CompStmt> {
        self.expect(&TokenKind::LBrace)?;
        let mut arms = Vec::new();
        while !self.at(&TokenKind::RBrace) && !self.at_eof() {
            if self.at(&TokenKind::KwElse) {
                self.comp_when_else("name the rest in an arm — `is Opaque` covers `Basic` and `Generic` — since the arms cover every kind")?;
                continue;
            }
            let head = self.expect(&TokenKind::KwIs)?.span;
            let kind = self.parse_kind_word()?;
            let body = self.parse_block()?;
            let span = head.to(body.span);
            arms.push(KindArm { kind, body, span });
        }
        let end = self.expect(&TokenKind::RBrace)?.span;
        Some(CompStmt::WhenKind {
            ty,
            arms,
            span: start.to(end),
        })
    }

    /// An arm of `std.core.comptime`'s `Kind`: `Struct`, `Union`, `Tuple`,
    /// `FnType`, `Opaque` (or its halves `Basic`, `Generic`).
    fn parse_kind_word(&mut self) -> Option<TypeKindWord> {
        let span = self.peek().span;
        let word = match self.kind() {
            TokenKind::Ident(n) => TypeKindWord::parse(n),
            _ => None,
        };
        let Some(word) = word else {
            let found = self.kind().describe();
            self.error(messages::comptime_inline_expected_kind_arm(&found), span);
            return None;
        };
        self.bump();
        Some(word)
    }

    /// `T`, `Reading`, or `field.type` — with no lookahead commitment: answers
    /// `None` (having consumed nothing durable; callers roll back) when what
    /// follows is not one of those shapes.
    fn try_parse_comp_ty(&mut self) -> Option<CompTy> {
        let TokenKind::Ident(head) = self.kind().clone() else {
            return None;
        };
        let root_span = self.peek().span;
        if head.starts_with(|c: char| c.is_uppercase()) {
            // [comptime-generic-fn] `Arg<T>` — an instantiated root.
            if matches!(self.peek_at(1).kind, TokenKind::Lt) {
                let r = self.parse_type_ref_opts(false)?;
                return Some(CompTy {
                    root: r.name,
                    via_type: false,
                    args: r.args,
                    span: r.span,
                });
            }
            self.bump();
            return Some(CompTy {
                root: Ident { name: head, span: root_span },
                via_type: false,
                args: Vec::new(),
                span: root_span,
            });
        }
        if self.at(&TokenKind::Ident(head.clone()))
            && matches!(self.peek_at(1).kind, TokenKind::Dot)
            && matches!(self.peek_at(2).kind, TokenKind::KwType)
        {
            self.bump();
            self.bump();
            let end = self.bump().span;
            return Some(CompTy {
                root: Ident { name: head, span: root_span },
                via_type: true,
                args: Vec::new(),
                span: root_span.to(end),
            });
        }
        None
    }

    /// [comptime-eval] A compile-time expression: a head's condition, a
    /// `[for … in …]`'s sequence, a `[let]`'s value. The operators and their
    /// precedence are the ordinary ones; after `is`, a comptime pattern
    /// [comptime-pattern] or a union of string literals. Lambdas take
    /// parenthesized parameters and an expression body, `(f) -> f is Key`.
    fn parse_comp_expr(&mut self) -> Option<CompExpr> {
        let mut lhs = self.parse_comp_and()?;
        while self.at(&TokenKind::PipePipe) {
            self.bump();
            let rhs = self.parse_comp_and()?;
            let span = lhs.span().to(rhs.span());
            lhs = CompExpr::Binary { op: BinaryOp::Or, lhs: Box::new(lhs), rhs: Box::new(rhs), span };
        }
        Some(lhs)
    }

    fn parse_comp_and(&mut self) -> Option<CompExpr> {
        let mut lhs = self.parse_comp_cmp()?;
        while self.at(&TokenKind::AmpAmp) {
            self.bump();
            let rhs = self.parse_comp_cmp()?;
            let span = lhs.span().to(rhs.span());
            lhs = CompExpr::Binary { op: BinaryOp::And, lhs: Box::new(lhs), rhs: Box::new(rhs), span };
        }
        Some(lhs)
    }

    fn parse_comp_cmp(&mut self) -> Option<CompExpr> {
        let lhs = self.parse_comp_add()?;
        if self.at(&TokenKind::KwCanbe) {
            let sp = self.peek().span;
            self.error(messages::comptime_inline_canbe_test(), sp);
            return None;
        }
        if self.at(&TokenKind::KwIs) || (self.at(&TokenKind::Bang) && matches!(self.peek_at(1).kind, TokenKind::KwIs)) {
            return self.parse_comp_is(lhs);
        }
        let op = match self.kind() {
            TokenKind::EqEq => BinaryOp::Eq,
            TokenKind::BangEq => BinaryOp::NotEq,
            TokenKind::Lt => BinaryOp::Lt,
            TokenKind::Gt => BinaryOp::Gt,
            TokenKind::LtEq => BinaryOp::LtEq,
            TokenKind::GtEq => BinaryOp::GtEq,
            _ => return Some(lhs),
        };
        self.bump();
        let rhs = self.parse_comp_add()?;
        let span = lhs.span().to(rhs.span());
        Some(CompExpr::Binary { op, lhs: Box::new(lhs), rhs: Box::new(rhs), span })
    }

    fn parse_comp_add(&mut self) -> Option<CompExpr> {
        let mut lhs = self.parse_comp_mul()?;
        loop {
            let op = match self.kind() {
                TokenKind::Plus => BinaryOp::Add,
                TokenKind::Minus => BinaryOp::Sub,
                _ => return Some(lhs),
            };
            self.bump();
            let rhs = self.parse_comp_mul()?;
            let span = lhs.span().to(rhs.span());
            lhs = CompExpr::Binary { op, lhs: Box::new(lhs), rhs: Box::new(rhs), span };
        }
    }

    fn parse_comp_mul(&mut self) -> Option<CompExpr> {
        let mut lhs = self.parse_comp_unary()?;
        loop {
            let op = match self.kind() {
                TokenKind::Star => BinaryOp::Mul,
                TokenKind::Slash => BinaryOp::Div,
                TokenKind::Percent => BinaryOp::Rem,
                _ => return Some(lhs),
            };
            self.bump();
            let rhs = self.parse_comp_unary()?;
            let span = lhs.span().to(rhs.span());
            lhs = CompExpr::Binary { op, lhs: Box::new(lhs), rhs: Box::new(rhs), span };
        }
    }

    fn parse_comp_unary(&mut self) -> Option<CompExpr> {
        if self.at(&TokenKind::Bang) {
            let start = self.bump().span;
            let inner = self.parse_comp_unary()?;
            let span = start.to(inner.span());
            return Some(CompExpr::Not(Box::new(inner), span));
        }
        if self.at(&TokenKind::Minus) {
            let start = self.bump().span;
            let inner = self.parse_comp_unary()?;
            let span = start.to(inner.span());
            return Some(CompExpr::Neg(Box::new(inner), span));
        }
        let mut e = self.parse_comp_primary()?;
        // `x.name`, `field.type`, `T.fields`: projections, left to right.
        while self.at(&TokenKind::Dot) {
            self.bump();
            let field = if self.at(&TokenKind::KwType) {
                let sp = self.bump().span;
                Ident { name: "type".to_string(), span: sp }
            } else {
                self.ident_value("a compile-time property")?
            };
            let span = e.span().to(field.span);
            e = CompExpr::Proj { base: Box::new(e), field, span };
        }
        Some(e)
    }

    fn parse_comp_primary(&mut self) -> Option<CompExpr> {
        let span = self.peek().span;
        match self.kind().clone() {
            TokenKind::KwTrue => {
                self.bump();
                Some(CompExpr::Bool(true, span))
            }
            TokenKind::KwFalse => {
                self.bump();
                Some(CompExpr::Bool(false, span))
            }
            TokenKind::Int { value, long } => {
                self.bump();
                Some(CompExpr::Int { value, long, span })
            }
            TokenKind::Char(c) => {
                self.bump();
                Some(CompExpr::Char(c, span))
            }
            TokenKind::Str(_) => {
                let (text, span) = self.comp_name_lit()?;
                Some(CompExpr::Str(text, span))
            }
            TokenKind::LParen => {
                // `(a, b) -> e` is a lambda; `(e)` a group.
                let mut k = 1;
                let mut lambda = false;
                loop {
                    match &self.peek_at(k).kind {
                        TokenKind::Ident(_) => {
                            k += 1;
                            match &self.peek_at(k).kind {
                                TokenKind::Comma => k += 1,
                                TokenKind::RParen => {
                                    lambda = matches!(self.peek_at(k + 1).kind, TokenKind::Arrow);
                                    break;
                                }
                                _ => break,
                            }
                        }
                        TokenKind::RParen => {
                            lambda = matches!(self.peek_at(k + 1).kind, TokenKind::Arrow);
                            break;
                        }
                        _ => break,
                    }
                }
                self.bump();
                self.group_depth += 1;
                if lambda {
                    let mut params = Vec::new();
                    while !self.at(&TokenKind::RParen) {
                        let Some(p) = self.ident() else {
                            self.group_depth -= 1;
                            return None;
                        };
                        params.push(p);
                        if self.eat(&TokenKind::Comma).is_none() {
                            break;
                        }
                    }
                    self.group_depth -= 1;
                    self.expect(&TokenKind::RParen)?;
                    self.expect(&TokenKind::Arrow)?;
                    let body = self.parse_comp_expr()?;
                    let span = span.to(body.span());
                    return Some(CompExpr::Lambda { params, body: Box::new(body), span });
                }
                let inner = self.parse_comp_expr();
                self.group_depth -= 1;
                let mut inner = inner?;
                self.expect(&TokenKind::RParen)?;
                // [expr-group] Its parentheses counted on its span.
                inner.group();
                Some(inner)
            }
            TokenKind::Ident(name) => {
                if name == "None" {
                    self.bump();
                    return Some(CompExpr::None(span));
                }
                // [comptime-generic-fn] `Arg<T>` — an instantiated root.
                if name.starts_with(|c: char| c.is_uppercase()) && matches!(self.peek_at(1).kind, TokenKind::Lt) {
                    let r = self.parse_type_ref_opts(false)?;
                    return Some(CompExpr::Name { id: r.name, args: r.args, span: r.span });
                }
                let id = self.ident()?;
                if self.at(&TokenKind::LParen) {
                    self.args_touch();
                    self.bump();
                    self.group_depth += 1;
                    let mut args = Vec::new();
                    while !self.at(&TokenKind::RParen) && !self.at_eof() {
                        let Some(a) = self.parse_comp_expr() else {
                            self.group_depth -= 1;
                            return None;
                        };
                        args.push(a);
                        if self.eat(&TokenKind::Comma).is_none() {
                            break;
                        }
                    }
                    self.group_depth -= 1;
                    let end = self.expect(&TokenKind::RParen)?.span;
                    return Some(CompExpr::Call { callee: id, args, span: span.to(end) });
                }
                Some(CompExpr::Name { span: id.span, id, args: Vec::new() })
            }
            other => {
                let found = other.describe();
                self.error(messages::comptime_eval_expected_expr(&found), span);
                None
            }
        }
    }

    /// `subject is <B> pattern`, `subject is "a" | "b"`, and the `!is`
    /// forms. A `.kind` subject takes a kind word [comptime-kind], and a
    /// `.default`/`.docs` subject only `None` [comptime-default]
    /// [comptime-docs]: what those tests can say, decided here.
    fn parse_comp_is(&mut self, subject: CompExpr) -> Option<CompExpr> {
        let negated = self.comp_is_or_not_is()?;
        let start = subject.span();
        let proj = match &subject {
            CompExpr::Proj { field, .. } => Some(field.name.clone()),
            _ => None,
        };
        let (binders, pattern) = match proj.as_deref() {
            Some("kind") => {
                let sp = self.peek().span;
                let kind = self.parse_kind_word()?;
                let ty = Type::Named {
                    qualifiers: Vec::new(),
                    base: TypeRef {
                        alias: None, at: None, binder: false, established: false, union_head: false,
                        value_args: Vec::new(), from: Vec::new(),
                        name: Ident { name: kind.word().to_string(), span: sp },
                        args: Vec::new(), span: sp,
                    },
                };
                (Vec::new(), CompPattern::Type(ty))
            }
            Some(p @ ("default" | "docs")) => {
                let none = self.peek().span;
                if !matches!(self.kind(), TokenKind::Ident(n) if n == "None") {
                    let base = match &subject {
                        CompExpr::Proj { base, .. } => match &**base {
                            CompExpr::Name { id, .. } => id.name.clone(),
                            _ => String::new(),
                        },
                        _ => String::new(),
                    };
                    let message = if p == "docs" {
                        messages::comptime_docs_unset_test(&base)
                    } else {
                        messages::comptime_default_unset_test(&base)
                    };
                    self.error(message, none);
                    return None;
                }
                let (b, t) = self.comp_type_pattern()?;
                (b, CompPattern::Type(t))
            }
            _ if matches!(self.kind(), TokenKind::Str(_)) => (Vec::new(), CompPattern::Strs(self.comp_name_lits()?)),
            _ => {
                let (b, t) = self.comp_type_pattern()?;
                (b, CompPattern::Type(t))
            }
        };
        let end = match &pattern {
            CompPattern::Type(t) => t.span(),
            CompPattern::Strs(lits) => lits.last().map(|(_, s)| *s).unwrap_or(start),
        };
        let span = start.to(end);
        let is = CompExpr::Is { subject: Box::new(subject), binders, pattern, span };
        Some(if negated { CompExpr::Not(Box::new(is), span) } else { is })
    }

    /// `is` or `!is`, answering whether it was negated.
    fn comp_is_or_not_is(&mut self) -> Option<bool> {
        if self.at(&TokenKind::Bang) && matches!(self.peek_at(1).kind, TokenKind::KwIs) {
            self.bump();
            self.op_touch("!is");
            self.bump();
            return Some(true);
        }
        self.expect(&TokenKind::KwIs)?;
        Some(false)
    }

    /// A plain string literal (no interpolation) in a comptime head: a
    /// binder's name is compared to one [comptime-name].
    fn comp_name_lit(&mut self) -> Option<(String, Span)> {
        let lit_span = self.peek().span;
        let TokenKind::Str(parts) = self.kind().clone() else {
            let found = self.kind().describe();
            self.error(messages::comptime_name_expected_string(&found), lit_span);
            return None;
        };
        self.bump();
        let mut lit = String::new();
        for part in parts {
            match part {
                StrPart::Text { text: t, .. } => lit.push_str(&t),
                StrPart::Interp { .. } => {
                    self.error(messages::comptime_name_interpolated(), lit_span);
                    return None;
                }
            }
        }
        Some((lit, lit_span))
    }

    /// `"a" | "b" | …` — the literals a `field.name is` test or a `[when
    /// field.name]` arm names [comptime-name].
    fn comp_name_lits(&mut self) -> Option<Vec<(String, Span)>> {
        let mut lits = vec![self.comp_name_lit()?];
        while self.at(&TokenKind::Pipe) {
            self.bump();
            lits.push(self.comp_name_lit()?);
        }
        Some(lits)
    }

    /// [comptime-pattern] `<E, K> Map<K, List<E>>` / `List<*>` / `Str`: the
    /// binders a pattern declares (before it, like a fn's generics), then
    /// the pattern, in which `*` is any type.
    fn comp_type_pattern(&mut self) -> Option<(Vec<Ident>, Type)> {
        let mut binders = Vec::new();
        if self.at(&TokenKind::Lt) {
            self.bump();
            self.group_depth += 1;
            loop {
                // [comptime-qualifier] A lowercase binder stands for a
                // constant (`<c> Short(c)`, `<lo, hi> InRange(lo, hi) *`), an
                // uppercase one for a type.
                match self.ident() {
                    Some(b) => binders.push(b),
                    None => {
                        self.group_depth -= 1;
                        return None;
                    }
                }
                if self.eat(&TokenKind::Comma).is_none() {
                    break;
                }
            }
            self.group_depth -= 1;
            self.expect(&TokenKind::Gt)?;
        }
        let saved = std::mem::replace(&mut self.in_comp_pattern, true);
        let target = self.parse_type();
        self.in_comp_pattern = saved;
        Some((binders, target?))
    }

    /// [comptime-pattern] The arms of a `[when field.type]`: `is <E> List<E> {
    /// … }`, `is Str { … }`, and the `else` the expansion requires.
    fn parse_inline_when_type(&mut self, start: Span, ty: CompTy) -> Option<CompStmt> {
        self.expect(&TokenKind::LBrace)?;
        let mut arms = Vec::new();
        while !self.at(&TokenKind::RBrace) && !self.at_eof() {
            if self.at(&TokenKind::KwElse) {
                self.comp_when_else("end with `is * { … }`, which matches every type the arms above it did not")?;
                continue;
            }
            let head = self.expect(&TokenKind::KwIs)?.span;
            let (binders, pattern) = self.comp_type_pattern()?;
            let body = self.parse_block()?;
            let span = head.to(body.span);
            arms.push(TypeArm { binders, pattern, body, span });
        }
        let end = self.expect(&TokenKind::RBrace)?.span;
        Some(CompStmt::WhenType {
            ty,
            arms,
            span: start.to(end),
        })
    }

    /// `let …`, or [let-const] `const …`: the same statement, the second
    /// with names that cannot be reassigned.
    fn parse_let(&mut self) -> Option<Stmt> {
        let constant = self.at(&TokenKind::KwConst);
        let start = if constant { self.bump().span } else { self.expect(&TokenKind::KwLet)?.span };
        // [let-arm] `let Neg child = x`: a tag, then the name its payload binds (no nesting).
        // Neither `const` nor a written type: the binder's type is the arm's payload's.
        let tagged = !constant
            && matches!(self.kind(), TokenKind::Ident(t) if t.starts_with(|c: char| c.is_uppercase()))
            && matches!(&self.peek_at(1).kind, TokenKind::Ident(_) | TokenKind::LParen | TokenKind::LBrace);
        let pattern = if tagged {
            let tag = self.ident()?;
            let binder = self.ident_value("binding")?;
            let span = tag.span.to(binder.span);
            Pattern::Arm { tag, binder, span }
        } else {
            self.parse_pattern()?
        };
        let ty = if !matches!(pattern, Pattern::Arm { .. }) && self.eat(&TokenKind::Colon).is_some() {
            // [let-in-roots] `let who: in o = …`: only the roots are
            // written; the type is the initializer's, re-rooted.
            if self.at(&TokenKind::KwIn) {
                let at = self.peek().span;
                let links = self.parse_in_links(false)?;
                let base = TypeRef {
                    name: Ident { name: crate::roots::ROOTS_ONLY.to_string(), span: at },
                    args: Vec::new(),
                    value_args: Vec::new(),
                    from: Vec::new(),
                    at: None,
                    binder: false,
                    established: false,
                    union_head: false,
                    alias: None,
                    span: at,
                };
                Some(wrap_in(Type::Named { qualifiers: Vec::new(), base }, links))
            } else {
                Some(self.parse_type()?)
            }
        } else {
            None
        };
        self.expect(&TokenKind::Eq)?;
        // [expr-terminal-scope] A `let` value is a sub-expression: no terminal `...`.
        let value = self.sub_expr(|p| p.parse_expr())?;
        let span = start.to(value.span());
        Some(Stmt::Let {
            constant,
            pattern,
            ty,
            value,
            span,
        })
    }

    fn parse_pattern(&mut self) -> Option<Pattern> {
        // [comptime-access] `let [p]: [p.type] = …` inside a compfn: the
        // pattern names the local a binder's name stands for, written in
        // brackets as `[field]:` is in a struct literal.
        if self.in_compfn && self.at(&TokenKind::LBracket) {
            let snap = self.snapshot();
            if let Some(id) = self.parse_splice_name() {
                return Some(Pattern::Ident(id));
            }
            self.rollback(snap);
        }
        match self.kind() {
            TokenKind::LParen => {
                let start = self.bump().span;
                self.group_depth += 1;
                let mut elems = Vec::new();
                while !self.at(&TokenKind::RParen) && !self.at_eof() {
                    let Some(pat) = self.parse_pattern() else {
                        self.group_depth -= 1;
                        return None;
                    };
                    elems.push(pat);
                    if self.eat(&TokenKind::Comma).is_none() {
                        break;
                    }
                }
                self.group_depth -= 1;
                let end = self.expect(&TokenKind::RParen)?.span;
                Some(Pattern::Tuple {
                    elems,
                    span: start.to(end),
                })
            }
            TokenKind::LBrace => {
                let start = self.bump().span;
                self.group_depth += 1;
                let mut fields = Vec::new();
                while !self.at(&TokenKind::RBrace) && !self.at_eof() {
                    let Some(field) = self.ident_value("field") else {
                        self.group_depth -= 1;
                        return None;
                    };
                    // [var-let-destructure] Any pattern may follow a field's
                    // `:`; a plain name renames.
                    let binding = if self.eat(&TokenKind::Colon).is_some() {
                        let Some(b) = self.parse_pattern() else {
                            self.group_depth -= 1;
                            return None;
                        };
                        b
                    } else {
                        Pattern::Ident(field.clone())
                    };
                    let span = field.span.to(binding.span());
                    fields.push(StructPatternField {
                        field,
                        binding,
                        span,
                    });
                    if self.eat(&TokenKind::Comma).is_none() {
                        break;
                    }
                }
                self.group_depth -= 1;
                let end = self.expect(&TokenKind::RBrace)?.span;
                Some(Pattern::Struct {
                    fields,
                    span: start.to(end),
                })
            }
            _ => self.ident_value("binding").map(Pattern::Ident),
        }
    }

    // --- Expressions ---

    pub fn parse_expr(&mut self) -> Option<Expr> {
        // [fn-lambda] A lambda: `(a, b) -> ...`, its parameters always
        // parenthesized.
        if self.at(&TokenKind::LParen) {
            if let Some(lambda) = self.try_parse_paren_lambda() {
                return Some(lambda);
            }
        }
        let mut e = self.parse_binary(0)?;
        // [expr-wrap] A line-leading `.` or `replyto` brackets everything
        // before it; an operator leading the line after one (`||`, `&&` or a
        // flattening one) continues that whole, `(x.f()) || ok`, as it would
        // continue any other line.
        loop {
            let before = self.pos;
            e = self.newline_postfix(e)?;
            if self.pos == before {
                break;
            }
            let before = self.pos;
            e = self.parse_binary_from(e, 0)?;
            if self.pos == before {
                break;
            }
        }
        // [call-over] `f(a, b) over A | B else { … }`: ends the whole
        // expression, so it is read after every infix operator and postfix
        // continuation, and nothing but the expression's end follows it.
        if self.at_over_clause(&e) {
            return self.parse_over(e);
        }
        // [qual-retype] `e :: -Mut`, `e :: NonEmpty List`: the loosest-binding
        // postfix, so `(x :: -Mut) is Int` needs its parentheses.
        if self.at(&TokenKind::ColonColon) && self.same_line() {
            let op = self.bump().span;
            let retype = self.parse_retype(op)?;
            let span = e.span().to(retype.span);
            return Some(Expr::Retype { subject: Box::new(e), retype, span });
        }
        Some(e)
    }

    /// [call-over] Whether the word at the cursor starts an `over` clause
    /// after `e`: `over` on `e`'s line, or anywhere inside brackets, or
    /// leading the next line after a call outside brackets, which
    /// `parse_over` refuses and reads on, when what follows on its line can
    /// only be a part: an uppercase name, a `(` not touching it (touching,
    /// it calls a function named `over`), or a `*` that ends the line, an
    /// alternative or a block (not a product, `over * 2`). Anything else is
    /// left to the next statement.
    fn at_over_clause(&self, e: &Expr) -> bool {
        if !self.at_word(OVER_WORD) {
            return false;
        }
        if self.same_line() {
            return true;
        }
        if !matches!(e, Expr::Call { .. } | Expr::SafeNav { .. }) {
            return false;
        }
        let word = self.peek();
        let next = self.peek_at(1);
        if next.newline_before {
            return false;
        }
        match &next.kind {
            // `over * 2`, a product, has an operand after its `*`; a part
            // `*` ends the clause, its alternative or its line.
            TokenKind::Star => {
                let after = self.peek_at(2);
                after.newline_before || matches!(after.kind, TokenKind::Pipe | TokenKind::KwElse | TokenKind::RBrace | TokenKind::Eof)
            }
            TokenKind::LParen => word.span.end != next.span.start,
            TokenKind::Ident(n) => n.starts_with(|c: char| c.is_uppercase()),
            _ => false,
        }
    }

    /// [call-over] The clause after `call`, at its `over`: the alternatives,
    /// separated by `|`, then an `else` block on the same line. The clause
    /// ends the expression: an operator, a `.` or a `?.` after it is
    /// refused (and read on, as if the `over` were in parentheses, so the
    /// slip is reported once). An `over` after anything but a call whose
    /// callee names its function is refused, and the clause dropped.
    fn parse_over(&mut self, call: Expr) -> Option<Expr> {
        let word = self.peek().span;
        if !self.same_line() {
            self.error(messages::expr_wrap_tier3_leading(OVER_WORD), word);
        }
        self.bump(); // `over`
        self.refuse_trailing(OVER_WORD, word);
        let alts = self.parse_over_alts()?;
        let mut else_block = None;
        if self.at(&TokenKind::KwElse) {
            if !self.same_line() {
                let span = self.peek().span;
                self.error(messages::expr_wrap_tier3_leading("else"), span);
            }
            self.bump();
            else_block = Some(self.parse_block()?);
        }
        let end = else_block.as_ref().map_or_else(|| alts.last().map_or(word, |a| a.span), |b| b.span);
        let span = call.span().to(end);
        // [over-fn-value] A function's name before the clause is the
        // function-value form, wherever it is written: whether it is a call's
        // argument, and a namespace path when it is a field chain, are the
        // checker's to say.
        let fn_name = match &call {
            Expr::Ident(_) | Expr::Scoped { .. } | Expr::EffectScoped { .. } | Expr::SelfScoped { .. } => call.parens() == 0,
            Expr::Field { grouped: false, .. } => call.parens() == 0 && over_fn_chain(&call),
            _ => false,
        };
        let refusal = match &call {
            _ if fn_name => None,
            Expr::Call { callee, .. } if over_callee(callee) => None,
            Expr::Call { .. } => Some(messages::call_over_callee()),
            Expr::SafeNav { access: SafeAccess::Call { .. }, .. } => Some(messages::call_over_safe_nav()),
            Expr::Binary { .. }
            | Expr::Unary { .. }
            | Expr::Is { .. }
            | Expr::Elvis { .. }
            | Expr::Pipe { .. }
            | Expr::SafePipe { .. }
            | Expr::Spread { .. }
            | Expr::Sugar(_) => Some(messages::call_over_operand()),
            _ => Some(messages::call_over_fn_value_callee()),
        };
        let expr = match refusal {
            Some(m) => {
                self.error(m, call.span());
                call
            }
            None if fn_name => Expr::OverFn { callee: Box::new(call), alts, else_block, arg: false, span },
            None => Expr::Over { call: Box::new(call), alts, else_block, span },
        };
        // A `?:` after a part ending in a type reads as that type's `?` and
        // a `:`, at any depth (a pair's key ending in an optional part is
        // parenthesized, `(k(u) over Str?): 0`); a `::` starts a re-typing.
        // Either continues the expression: refused, its right side read and
        // dropped. A `:` alone is left to a pair [col-pairs].
        let elvis = matches!(self.tokens[self.pos - 1].kind, TokenKind::Question)
            && self.at(&TokenKind::Colon);
        if self.same_line() && (elvis || self.at(&TokenKind::ColonColon)) {
            let prev = self.tokens[self.pos - 1].clone();
            self.error(messages::call_over_trailing(), if elvis { prev.span } else { self.peek().span });
            let op = self.bump().span; // `:` or `::`
            if elvis {
                self.parse_expr()?;
            } else {
                self.parse_retype(op)?;
            }
            return Some(expr);
        }
        // An operator that may lead a line ([expr-wrap]: `|>`, `?:`, `||`,
        // …) continues the expression from the next one too.
        let continued = self.infix_bp().is_some()
            || (self.same_line()
                && (self.at(&TokenKind::Dot)
                    || self.at(&TokenKind::LBracket)
                    || (self.at(&TokenKind::Question) && matches!(self.peek_at(1).kind, TokenKind::Dot))));
        let leading_dot = self.group_depth == 0
            && !self.same_line()
            && self.at(&TokenKind::Dot)
            && matches!(&self.peek_at(1).kind, TokenKind::Ident(n) if n.starts_with(|c: char| c.is_lowercase()));
        if continued || leading_dot {
            let at = self.peek().span;
            self.error(messages::call_over_trailing(), at);
            let e = if leading_dot { self.newline_postfix(expr)? } else { self.parse_postfix_from(expr)? };
            return self.parse_binary_from(e, 0);
        }
        Some(expr)
    }

    /// [call-over] The alternatives of a clause or a part list, separated
    /// by `|`. A `|` beginning the next line, outside brackets, is refused
    /// and read on, as an `is` head's is.
    fn parse_over_alts(&mut self) -> Option<Vec<OverAlt>> {
        let mut alts = vec![self.parse_over_alt()?];
        while self.at(&TokenKind::Pipe) && (self.same_line() || self.group_depth == 0) {
            if !self.same_line() {
                let span = self.peek().span;
                self.error(messages::expr_wrap_tier3_leading("|"), span);
            }
            let bar = self.bump().span;
            self.refuse_trailing("|", bar);
            alts.push(self.parse_over_alt()?);
        }
        Some(alts)
    }

    /// [call-over] `over Key = Json | *`, a named part list; the caller is
    /// positioned on `over`. The alternatives are a clause's; an `else` is
    /// never part of a list (`call-over:parts-else`, the block read and
    /// dropped).
    fn parse_over_parts(&mut self) -> Option<OverPartsDecl> {
        let docs = self.docs_here();
        let start = self.bump().span; // `over`
        let name = self.ident_type("part list")?;
        self.expect(&TokenKind::Eq)?;
        let alts = self.parse_over_alts()?;
        if self.at(&TokenKind::KwElse) && self.same_line() {
            let at = self.bump().span;
            self.error(messages::call_over_parts_else(), at);
            if self.at(&TokenKind::LBrace) {
                self.parse_block()?;
            }
        }
        let end = alts.last().map_or(name.span, |a| a.span);
        Some(OverPartsDecl { docs, exported: false, name, alts, span: start.to(end) })
    }

    /// [call-over] One alternative: `*`, a type, or a part per position in
    /// parentheses with a top-level comma, `(Json, *)`. Parentheses without
    /// one group a type (`(Str | None)`, `((Int, Int))`, a tuple type).
    fn parse_over_alt(&mut self) -> Option<OverAlt> {
        if self.at(&TokenKind::Star) {
            let span = self.bump().span;
            return Some(OverAlt { parts: vec![OverPart::Star(span)], tuple: false, span });
        }
        if self.at(&TokenKind::LParen) {
            if let Some(alt) = self.parse_over_tuple()? {
                return Some(alt);
            }
        }
        if !self.at_over_part_start() {
            let span = self.peek().span;
            self.error(messages::call_over_part(&self.kind().describe()), span);
            return None;
        }
        let ty = self.parse_union_arm()?;
        let span = ty.span();
        Some(OverAlt { parts: vec![OverPart::Type(ty)], tuple: false, span })
    }

    /// [call-over] A part per position, `(A, *, B)`, at its `(`: `Some(None)`,
    /// with nothing read, when the parentheses hold no top-level comma (they
    /// group a type then), and `None` when a part fails to parse. `(*)` is
    /// refused: a `*` alone is the diagonal.
    fn parse_over_tuple(&mut self) -> Option<Option<OverAlt>> {
        let snap = self.snapshot();
        let depth = self.group_depth;
        let start = self.bump().span; // `(`
        self.group_depth += 1;
        let first = self.parse_over_part();
        if first.is_none() || !self.at(&TokenKind::Comma) {
            if let (Some(OverPart::Star(star)), true) = (&first, self.at(&TokenKind::RParen)) {
                let star = *star;
                self.group_depth = depth;
                let end = self.bump().span;
                self.error(messages::call_over_star_grouped(), star);
                return Some(Some(OverAlt { parts: vec![OverPart::Star(star)], tuple: false, span: start.to(end) }));
            }
            self.rollback(snap);
            self.group_depth = depth;
            return Some(None);
        }
        let mut parts = first.into_iter().collect::<Vec<_>>();
        while self.eat(&TokenKind::Comma).is_some() {
            let Some(part) = self.parse_over_part() else {
                self.group_depth = depth;
                return None;
            };
            parts.push(part);
        }
        self.group_depth = depth;
        let end = self.expect(&TokenKind::RParen)?.span;
        Some(Some(OverAlt { parts, tuple: true, span: start.to(end) }))
    }

    /// [call-over] Whether a part may begin at the cursor: anything but what
    /// ends a list or opens a block (a type's own parser says what else it
    /// refuses).
    fn at_over_part_start(&self) -> bool {
        !matches!(
            self.kind(),
            TokenKind::RParen | TokenKind::RBracket | TokenKind::RBrace | TokenKind::LBrace | TokenKind::Comma | TokenKind::Pipe | TokenKind::KwElse | TokenKind::Eof
        )
    }

    /// [call-over] One part of a per-position tuple: `*`, or a type, where
    /// inside the parentheses `|` is the union type's.
    fn parse_over_part(&mut self) -> Option<OverPart> {
        if self.at(&TokenKind::Star) {
            return Some(OverPart::Star(self.bump().span));
        }
        if !self.at_over_part_start() {
            let span = self.peek().span;
            self.error(messages::call_over_part(&self.kind().describe()), span);
            return None;
        }
        self.parse_type().map(OverPart::Type)
    }

    /// [qual-retype] What follows a re-typing's `::` or `::=` (at `op`):
    /// `-A -B` (drop these) or `A B` (keep only these, optionally ending in a
    /// base type), the deduction clause's list [deduce-syntax] less what has
    /// no meaning on a value (`+Q`, a re-establishment this file cannot vouch
    /// for, `None` and `Never`); a written type of any other shape, read by
    /// the type parser on the same line (`x :: Ok Int | Err Str`); or nothing,
    /// the bare form, when the next token is on another line or cannot start
    /// a list (`f(x ::)`, `f(x ::, y)`, `read() ::` at a line end). A `-` or
    /// `+` always starts a list.
    fn parse_retype(&mut self, op: Span) -> Option<Retype> {
        // On another line, inside brackets too: `f(x ::` never reads the
        // next line's `Foo(..)`.
        if self.peek().newline_before || !self.at_retype_list() {
            return Some(Retype { kind: RetypeKind::Expected, span: op });
        }
        let negative_literal = self.at(&TokenKind::Minus) && matches!(self.peek_at(1).kind, TokenKind::Int { .. } | TokenKind::Float { .. });
        let names_first = matches!(self.kind(), TokenKind::Minus | TokenKind::Plus | TokenKind::KwOnce | TokenKind::KwLinear) || self.at_type_name();
        if negative_literal || !names_first {
            let ty = self.parse_type()?;
            let span = ty.span();
            return Some(Retype { kind: RetypeKind::To(ty), span });
        }
        let snap = self.snapshot();
        let start = self.peek().span;
        let mut end = start;
        let mut keep: Vec<TypeRef> = Vec::new();
        let mut drop: Vec<TypeRef> = Vec::new();
        loop {
            if !self.same_line() {
                break;
            }
            let sign = if self.at(&TokenKind::Minus) {
                end = self.bump().span;
                Some(false)
            } else if self.at(&TokenKind::Plus) {
                let plus = self.bump().span;
                self.error(messages::qual_retype_reapply(), plus);
                end = plus;
                Some(true)
            } else {
                None
            };
            let opens_ref = self.at_type_name()
                || matches!(self.kind(), TokenKind::KwOnce | TokenKind::KwLinear);
            if !opens_ref {
                if sign.is_some() {
                    let span = self.peek().span;
                    self.error(messages::qual_retype_missing_qualifiers(), span);
                    return None;
                }
                break;
            }
            let r = self.parse_type_ref()?;
            end = r.span;
            if sign == Some(false) {
                drop.push(r);
            } else {
                keep.push(r);
            }
        }
        let span = start.to(end);
        if keep.is_empty() && drop.is_empty() {
            self.error(messages::qual_retype_missing_qualifiers(), span);
            return None;
        }
        // A run of names that the type parser reads on (`Ok Int | Err Str`,
        // `None | Int`, `Int?`, `Ok (A | B)`, `T in xs`) is a written type;
        // a `?` that starts `?:`, `?.`, `?>` or `??` is the operator's.
        let reads_on = self.same_line()
            && (matches!(self.kind(), TokenKind::Pipe | TokenKind::LParen | TokenKind::KwIn)
                || self.at(&TokenKind::Dot) && matches!(self.peek_at(1).kind, TokenKind::LParen)
                || self.at(&TokenKind::Question) && !matches!(self.peek_at(1).kind, TokenKind::Colon | TokenKind::Dot | TokenKind::Gt | TokenKind::Question));
        if drop.is_empty() && reads_on {
            self.rollback(snap);
            let ty = self.parse_type()?;
            let span = ty.span();
            return Some(Retype { kind: RetypeKind::To(ty), span });
        }
        for r in keep.iter().chain(&drop) {
            if r.args.is_empty() && (r.name.name == "None" || r.name.name == "Never") {
                self.error(messages::qual_retype_none_or_never(&r.name.name), r.span);
                return None;
            }
        }
        let kind = match (keep.is_empty(), drop.is_empty()) {
            (true, false) => RetypeKind::Drop(drop),
            (false, true) => RetypeKind::Keep(keep),
            _ => {
                self.error(messages::qual_retype_keep_and_drop(), span);
                return None;
            }
        };
        Some(Retype { kind, span })
    }

    /// [qual-retype] Whether the token after a re-typing's `::` starts its
    /// list or written type: a `-` or `+`, a type name, `once`, `linear`, a
    /// bracket, a literal type or a spread. Anything else (`)`, `,`, `]`,
    /// `}`, an operator, the end of input) leaves the bare form.
    fn at_retype_list(&self) -> bool {
        self.at_type_name()
            || matches!(
                self.kind(),
                TokenKind::Minus
                    | TokenKind::Plus
                    | TokenKind::KwOnce
                    | TokenKind::KwLinear
                    | TokenKind::LParen
                    | TokenKind::Str(_)
                    | TokenKind::Int { .. }
                    | TokenKind::Float { .. }
                    | TokenKind::KwTrue
                    | TokenKind::KwFalse
                    | TokenKind::Ellipsis
            )
    }

    /// [type-assert] The rest of `type!(place: T)`, after its `(`: the place
    /// (read as an operand, up to the form's `:`), the `:`, the type
    /// (`-Q`/`+Q` lists are refused, and skipped to the `)`), and the `)`. A
    /// message is refused: the form is checked when compiling.
    fn parse_type_assert(&mut self, start: Span, saved_depth: u32) -> Option<Expr> {
        let place = self.parse_binary(0).and_then(|e| self.newline_postfix(e))?;
        self.expect(&TokenKind::Colon)?;
        // A `-` before a number is a negative literal type (`type!(x: -1)`),
        // not a drop.
        let negative_literal = self.at(&TokenKind::Minus) && matches!(self.peek_at(1).kind, TokenKind::Int { .. } | TokenKind::Float { .. });
        let ty = if matches!(self.kind(), TokenKind::Minus | TokenKind::Plus) && !negative_literal {
            let at = self.peek().span;
            self.error(messages::type_assert_signed(), at);
            let mut depth = 0usize;
            while !self.at_eof() {
                match self.kind() {
                    TokenKind::LParen => depth += 1,
                    TokenKind::RParen if depth == 0 => break,
                    TokenKind::RParen => depth -= 1,
                    _ => {}
                }
                self.bump();
            }
            None
        } else {
            Some(self.parse_type()?)
        };
        if let Some(comma) = self.eat(&TokenKind::Comma) {
            let message = self.parse_expr()?;
            self.error(messages::type_assert_message(), comma.span.to(message.span()));
        }
        let end = self.expect(&TokenKind::RParen)?.span;
        self.group_depth = saved_depth;
        Some(Expr::TypeAssert { place: Box::new(place), ty, span: start.to(end) })
    }

    /// [proj-assert] The rest of `proj!(place: r1 r2 …)`, after its `(`: the
    /// place (read as an operand, up to the form's `:`), the `:`, the roots
    /// as names written like qualifiers (`None` alone for none), and the
    /// `)`. A message is refused: the form is checked when compiling.
    fn parse_proj_assert(&mut self, start: Span, saved_depth: u32) -> Option<Expr> {
        let place = self.parse_binary(0).and_then(|e| self.newline_postfix(e))?;
        self.expect(&TokenKind::Colon)?;
        // [proj-root-path] A root may be a path below a variable.
        let first = self.ident()?;
        let mut names = vec![self.parse_root_path(first)];
        while self.at_ident() {
            let next = self.ident()?;
            names.push(self.parse_root_path(next));
        }
        // [proj-mixed] `None` alone is no live root; beside roots it says the
        // value may be owned (`proj!(u: xs None)`).
        let roots = match names.iter().position(|n| n.name == "None") {
            Some(_) if names.len() == 1 => Some(Vec::new()),
            _ => Some(names),
        };
        if let Some(comma) = self.eat(&TokenKind::Comma) {
            // A name after the comma, ending the form or followed by another
            // root, is a root written as a list's; anything else a message.
            if self.at_ident() && matches!(self.peek_at(1).kind, TokenKind::RParen | TokenKind::Comma | TokenKind::Ident(_)) {
                self.error(messages::proj_assert_comma(), comma.span);
                while self.eat(&TokenKind::Comma).is_some() || self.at_ident() {
                    if self.at_ident() {
                        self.bump();
                    }
                }
                let end = self.expect(&TokenKind::RParen)?.span;
                self.group_depth = saved_depth;
                return Some(Expr::ProjAssert { place: Box::new(place), roots: None, span: start.to(end) });
            }
            let message = self.parse_expr()?;
            self.error(messages::proj_assert_message(), comma.span.to(message.span()));
        }
        let end = self.expect(&TokenKind::RParen)?.span;
        self.group_depth = saved_depth;
        Some(Expr::ProjAssert { place: Box::new(place), roots, span: start.to(end) })
    }

    /// Attempts `(a, b) -> ...`; rolls back and returns `None` when the
    /// parens are not a lambda parameter list.
    fn try_parse_paren_lambda(&mut self) -> Option<Expr> {
        let snap = self.snapshot();
        let start = self.bump().span; // (
        self.group_depth += 1;
        let mut params = Vec::new();
        let mut ok = true;
        while !self.at(&TokenKind::RParen) && !self.at_eof() {
            let Some(name) = (if self.at_ident() {
                self.ident_value("lambda parameter")
            } else {
                None
            }) else {
                ok = false;
                break;
            };
            let ty = if self.eat(&TokenKind::Colon).is_some() {
                match self.parse_type() {
                    Some(t) => Some(t),
                    None => {
                        ok = false;
                        break;
                    }
                }
            } else {
                None
            };
            let span = name.span;
            params.push(LambdaParam { name, ty, span });
            if self.eat(&TokenKind::Comma).is_none() {
                break;
            }
        }
        self.group_depth -= 1;
        if !ok || self.eat(&TokenKind::RParen).is_none() {
            self.rollback(snap);
            return None;
        }
        // [fn-lambda-sig] `(s) [Logger] => !s -> …`: an effect list and a
        // deduction clause between the parameters and `->`, as a fn writes
        // them after its parameters. Speculative like the rest: `(xs)[0]`
        // and `(a)[i]` are subscripts, which `->` never follows.
        let effects = if self.at(&TokenKind::LBracket) && self.same_line() {
            match self.parse_effect_list() {
                Some(list) => Some(list),
                None => {
                    self.rollback(snap);
                    return None;
                }
            }
        } else {
            None
        };
        let deductions = if self.at(&TokenKind::FatArrow) && self.same_line() {
            self.bump();
            let mut entries: Vec<Deduction> = Vec::new();
            loop {
                let Some(entry) = self.parse_deduction_entry() else {
                    self.pending_deductions.clear();
                    self.rollback(snap);
                    return None;
                };
                entries.push(entry);
                entries.extend(std::mem::take(&mut self.pending_deductions));
                if self.eat(&TokenKind::Comma).is_none() {
                    break;
                }
            }
            Some(entries)
        } else {
            None
        };
        if !self.at(&TokenKind::Arrow) {
            self.rollback(snap);
            return None;
        }
        self.bump(); // ->
        let ret = self.lambda_return_type();
        let body = match self.parse_lambda_body() {
            Some(b) => b,
            None => {
                self.rollback(snap);
                return None;
            }
        };
        let end = match &body {
            LambdaBody::Expr(e) => e.span(),
            LambdaBody::Block(b) => b.span,
            // [expr-terminal-lambda] The body is captured after the statement; use
            // the span so far.
            LambdaBody::Terminal => start,
        };
        Some(Expr::Lambda {
            params,
            effects,
            deductions,
            ret,
            body,
            span: start.to(end),
        })
    }

    /// [fn-lambda] A lambda's written return type: a type followed, on its
    /// line, by a block that does not open a struct literal, or by `...`
    /// (user decision 2026-10-30, option (a)). Anything else after `->` is
    /// the body, so `(n) -> Point { x: n }` still returns a struct literal,
    /// and a fieldless one is written `(n) -> (Finished {})`.
    fn lambda_return_type(&mut self) -> Option<Type> {
        if self.at(&TokenKind::LBrace) || self.at(&TokenKind::Ellipsis) {
            return None;
        }
        let snap = self.snapshot();
        let ty = self.parse_type();
        let typed = ty.is_some()
            && self.same_line()
            && ((self.at(&TokenKind::LBrace) && !self.brace_is_struct_lit()) || self.at(&TokenKind::Ellipsis));
        if typed {
            ty
        } else {
            self.rollback(snap);
            None
        }
    }

    fn parse_lambda_body(&mut self) -> Option<LambdaBody> {
        // [expr-terminal-lambda] `(params) -> ...` — the lambda's body is the rest
        // of the enclosing block, captured after the statement closes. Allowed
        // only as the trailing argument of a statement's expression tree
        // (`in_stmt_expr`), and only one per statement.
        if self.at(&TokenKind::Ellipsis) {
            if !self.in_stmt_expr {
                let span = self.peek().span;
                self.error(messages::expr_terminal_lambda_nested(), span);
                return None;
            }
            if self.pending_terminal_lambda.is_some() {
                let span = self.peek().span;
                self.error(messages::expr_terminal_lambda_two_per_statement(), span);
                return None;
            }
            self.pending_terminal_lambda = Some(self.bump().span); // `...`
            return Some(LambdaBody::Terminal);
        }
        let saved_in_stmt = std::mem::replace(&mut self.in_stmt_expr, false);
        let body = if self.at(&TokenKind::LBrace) {
            Some(LambdaBody::Block(self.parse_block()?))
        } else {
            Some(LambdaBody::Expr(Box::new(self.parse_expr()?)))
        };
        self.in_stmt_expr = saved_in_stmt;
        body
    }

    /// [expr-infix] Every infix operator, parsed by one **precedence-climbing**
    /// loop over a single binding-power table (`infix_bp`), replacing the
    /// former tier-per-operator cascade (`parse_or`/`parse_and`/… — user
    /// decision 2026-10-14). `min_bp` is the lowest left binding power this
    /// call will consume: the top-level entry passes 0, and each operator
    /// recurses for its right side at its own *right* binding power, so a
    /// left-associative operator (every one Salvo has) folds left.
    ///
    /// The table is the one source of truth for precedence; see `infix_bp` for
    /// the levels. Three operators are not plain `lhs OP rhs` binaries and are
    /// dispatched specially from the loop at their tier: `is`/`!is` (a
    /// type-ref check, no expression right side), the positional-pick elvis
    /// (`?…?:` / `:?…?`, a `?`-run with its own wrap rule), and the pipe
    /// `|>` (binds `_` in its right side). The rest build `Expr::Binary`.
    ///
    /// [expr-wrap] The operators are in three tiers by where a line may
    /// break. Tier 1, the *flattening* operators (`|>`, `?>`, `?:`, and — in
    /// the postfix level — `.`/`replyto`), may begin a continuation line,
    /// where they bracket the whole expression so far on their left (the
    /// loop's left fold *is* that bracketing, since a flattening operator
    /// sits at a loose level and `lhs` already holds everything to its
    /// left), after a `}` too. Tier 2, `||` and `&&`, may begin one where
    /// `continues_line` says (not after a `}`, a value-less escape or a
    /// trailing `(x) -> ...` argument) and binds there at its own
    /// precedence, as on one line. Tier 3, every tighter operator, neither
    /// begins nor ends a line outside brackets (`refuse_trailing`).
    fn parse_binary(&mut self, min_bp: u8) -> Option<Expr> {
        let lhs = self.parse_unary()?;
        self.parse_binary_from(lhs, min_bp)
    }

    /// The infix loop of [`Self::parse_binary`], from an already-parsed left
    /// side.
    fn parse_binary_from(&mut self, mut lhs: Expr, min_bp: u8) -> Option<Expr> {
        loop {
            let Some((lbp, kind)) = self.infix_bp() else { break };
            if lbp <= min_bp {
                break;
            }
            // [expr-wrap] A tier-1 operator leading its line brackets
            // everything before it: inside a right side (a pipe's, whose
            // level is looser than the pick's) it is left for the loop that
            // began the expression, so `x |> f(_)` / `?: d` is
            // `(x |> f(_)) ?: d`.
            if min_bp > 0 && !self.same_line() && matches!(kind, InfixKind::Elvis | InfixKind::Pipe | InfixKind::SafePipe) {
                break;
            }
            // `is`/`!is`: a check, not a binary. Same tier as comparison.
            if matches!(kind, InfixKind::Is | InfixKind::IsNot) {
                lhs = self.parse_is_tail(lhs, matches!(kind, InfixKind::IsNot))?;
                continue;
            }
            if matches!(kind, InfixKind::AsQual) {
                lhs = self.parse_as_tail(lhs)?;
                continue;
            }
            // Elvis: the positional pick, with its own `?`-run scan and
            // [elvis-wrap] continuation rule.
            if matches!(kind, InfixKind::Elvis) {
                match self.parse_elvis_tail(lhs.clone())? {
                    Some(e) => {
                        lhs = e;
                        continue;
                    }
                    // Not actually an elvis operator here (a lone `?`/`:`, or
                    // a wrap left for an enclosing chain): stop.
                    None => break,
                }
            }
            // [expr-pipe] The pipe `|>`: evaluate the left side once, bind it
            // to `_`, read it in the right side.
            if matches!(kind, InfixKind::Pipe) {
                lhs = self.parse_pipe_tail(lhs)?;
                continue;
            }
            // [expr-safe-pipe] The null-safe pipe `?>`.
            if matches!(kind, InfixKind::SafePipe) {
                lhs = self.parse_safe_pipe_tail(lhs)?;
                continue;
            }
            // A plain binary operator. `rbp = lbp + 1` makes it left-associative.
            let InfixKind::Binary(op) = kind else { break };
            let at = self.bump().span;
            // [path-slash] A division has a space on both sides; `a /b` is
            // neither that nor a name.
            if op == BinaryOp::Div
                && self.pos >= 2
                && self.tokens[self.pos - 2].span.end != at.start
                && self.peek().span.start == at.end
            {
                self.error(messages::path_slash_space_before_only(), at);
            }
            if !matches!(op, BinaryOp::Or | BinaryOp::And) {
                self.refuse_trailing(crate::print::binary_symbol(op), at);
            }
            let rhs = self.sub_expr(|p| p.parse_binary(lbp + 1))?;
            let span = lhs.span().to(rhs.span());
            lhs = Expr::Binary {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
                span,
            };
        }
        Some(lhs)
    }

    /// [expr-infix] The binding-power table: the current token's **left**
    /// binding power and what kind of infix operator it is, or `None` when it
    /// is not an infix operator here. The single definition of operator
    /// precedence — loosest (lowest) first:
    ///
    /// | bp | operators | tier |
    /// |----|-----------|------|
    /// |  2 | `\|>` `?>` (pipe) | 1 |
    /// |  4 | `?:` (pick) | 1 |
    /// |  6 | `\|\|` | 2 |
    /// |  8 | `&&` | 2 |
    /// | 10 | `==` `!=` | 3 |
    /// | 12 | `<` `>` `<=` `>=`, `is`, `!is`, `as!`, `as?` | 3 |
    /// | 14 | `+` `-` | 3 |
    /// | 16 | `*` `/` `%` | 3 |
    ///
    /// Tighter than all of them, and than the prefix operators, is `**`
    /// [op-pow], right-associative, which is parsed at the unary level
    /// (`parse_power`) rather than here.
    ///
    /// The tier says where a line may break [expr-wrap]: tier 1 (the
    /// flattening operators) may begin a continuation line anywhere, tier 2
    /// where `continues_line` says (not after a `}`, a value-less escape or
    /// a trailing `(x) -> ...` argument), and tier 3 never: those return
    /// `None` there so the statement ends.
    /// Even-numbered levels leave the odd `lbp + 1` for each left-associative
    /// operator's right side.
    fn infix_bp(&self) -> Option<(u8, InfixKind)> {
        let same = self.same_line();
        Some(match self.kind() {
            // The flattening operators may start a continuation line
            // [expr-wrap]; a newline before them brackets the whole expression
            // so far on its left. (`|>` is unambiguous line-leading — nothing
            // in Salvo starts a statement with it.)
            TokenKind::PipeGt => (2, InfixKind::Pipe),
            // [expr-safe-pipe] `?>` — a `Question` glued to a `Gt` (not a
            // lexer token, like `?.`): the null-safe pipe, at the pipe tier,
            // detected before the elvis `?`-run so a `?>` is never read as an
            // elvis operator.
            TokenKind::Question
                if matches!(self.peek_at(1).kind, TokenKind::Gt) =>
            {
                (2, InfixKind::SafePipe)
            }
            // [op-elvis] `?:` may start a continuation line [elvis-wrap]; the
            // wrap decision is in `parse_elvis_tail`. Only `?` begins a pick
            // now (the backward `:?` form was retired), so a lone `:` is left
            // unconsumed.
            TokenKind::Question => (4, InfixKind::Elvis),
            // [expr-wrap] `||` and `&&` may lead a continuation line too,
            // where `continues_line` says, binding at their own level.
            TokenKind::PipePipe if same || self.continues_line() => (6, InfixKind::Binary(BinaryOp::Or)),
            TokenKind::AmpAmp if same || self.continues_line() => (8, InfixKind::Binary(BinaryOp::And)),
            // [expr-wrap] The tighter operators continue no line.
            _ if !same => return None,
            TokenKind::EqEq => (10, InfixKind::Binary(BinaryOp::Eq)),
            TokenKind::BangEq => (10, InfixKind::Binary(BinaryOp::NotEq)),
            TokenKind::Lt => (12, InfixKind::Binary(BinaryOp::Lt)),
            TokenKind::Gt => (12, InfixKind::Binary(BinaryOp::Gt)),
            TokenKind::LtEq => (12, InfixKind::Binary(BinaryOp::LtEq)),
            TokenKind::GtEq => (12, InfixKind::Binary(BinaryOp::GtEq)),
            TokenKind::KwIs => (12, InfixKind::Is),
            // [expr-as-qual] `as!` and `as?`, the bang or question mark written
            // against the `as`; written after a space, or a line break inside
            // brackets, it is refused as an operator split in two
            // (`parse_as_tail`) [syntax-space].
            TokenKind::KwAs
                if matches!(self.peek_at(1).kind, TokenKind::Bang | TokenKind::Question)
                    && (self.group_depth > 0 || !self.peek_at(1).newline_before) =>
            {
                (12, InfixKind::AsQual)
            }
            TokenKind::Bang if matches!(self.peek_at(1).kind, TokenKind::KwIs) => {
                (12, InfixKind::IsNot)
            }
            TokenKind::Plus => (14, InfixKind::Binary(BinaryOp::Add)),
            TokenKind::Minus => (14, InfixKind::Binary(BinaryOp::Sub)),
            TokenKind::Star => (16, InfixKind::Binary(BinaryOp::Mul)),
            TokenKind::Slash => (16, InfixKind::Binary(BinaryOp::Div)),
            TokenKind::Percent => (16, InfixKind::Binary(BinaryOp::Rem)),
            _ => return None,
        })
    }

    /// [is-union] An `is`/`!is` tail, folded onto `lhs` as the subject. `not`
    /// is the `!is` form, sugar for `!(x is Q)` (user decision 2026-09-22),
    /// kept as written with the union form (`Sugar::Is`) [syntax-lowered]:
    /// one `Expr::Is` under a `Not` once lowered, so narrowing, `when` heads
    /// and the guard rule all reach it unchanged.
    fn parse_is_tail(&mut self, lhs: Expr, not: bool) -> Option<Expr> {
        let not = not.then(|| self.bump().span);
        if not.is_some() {
            self.op_touch("!is");
        }
        let is = self.bump().span; // `is`
        let across = self.group_depth == 0 && self.peek().newline_before;
        self.refuse_trailing(if not.is_some() { "!is" } else { "is" }, not.unwrap_or(is).to(is));
        let (mut checks, binding, end, head) = self.parse_is_head(across)?;
        // [is-union] `s is "json" | "text"`, `x is Int | Str`: the
        // disjunction of the tests, which narrows to the union of what they
        // test (the CLI design record X4, Q9). Written over a place, read once per
        // test as `s is "json" || s is "text"` is; a value with a binding or
        // a lift has nothing single to name.
        if checks.len() > 1 {
            if let Some(b) = &binding {
                if !are_literals_of_one_base(&checks.iter().map(Vec::as_slice).collect::<Vec<_>>()) {
                    self.error(messages::is_union_binding(), b.span);
                }
            }
            if !is_place_expr(&lhs) {
                self.error(messages::is_union_subject_not_place(), lhs.span());
            }
        } else {
            // A negated test narrows nothing in its *then* branch, so there
            // is no value for a binding to name.
            if let (Some(b), Some(_)) = (&binding, not) {
                self.error(messages::is_not_binding(), b.span);
            }
        }
        let span = lhs.span().to(end);
        if checks.len() == 1 && not.is_none() {
            let check = checks.pop()?;
            return Some(Expr::Is { subject: Box::new(lhs), check, binding, hole: None, head, span });
        }
        Some(Expr::Sugar(Box::new(Sugar::Is { subject: lhs, checks, binding, not, head, span })))
    }

    /// [is-union] [when-union-head] The tests of an `is` head, `A`, `A | B`
    /// or `(A | B)`, with the first test's binding (a later test's is
    /// refused), where the head ends, and the head itself: the span of its
    /// tests and binding, with the parentheses written around them counted
    /// [expr-group]. Outside brackets the `|`s stay on the head's line
    /// [expr-wrap]; in parentheses, which group the tests as they would a
    /// union type, the head may break before each `|`. `across` reads the
    /// first test from the next line, after an `is` that ended its line
    /// (already refused).
    fn parse_is_head(&mut self, across: bool) -> Option<(Vec<Vec<TypeRef>>, Option<Ident>, Span, Span)> {
        let mut opens = Vec::new();
        while self.at(&TokenKind::LParen) {
            opens.push(self.bump().span);
        }
        let depth = opens.len() as u32;
        self.group_depth += depth;
        let out = self.parse_is_tests(across || depth > 0);
        self.group_depth -= depth;
        let (checks, binding, mut head) = out?;
        let mut end = head;
        for _ in &opens {
            end = self.expect(&TokenKind::RParen)?.span;
            head = head.grouped();
        }
        Some((checks, binding, end, head))
    }

    /// The tests of an `is` head inside the parentheses written around it,
    /// if any, with the first test's binding and their span.
    fn parse_is_tests(&mut self, across: bool) -> Option<(Vec<Vec<TypeRef>>, Option<Ident>, Span)> {
        let at = self.peek().span;
        // [union-subset-spelling] `x is Number.(Int | Long)`: one test per arm, each led by the union.
        if matches!(&self.peek().kind, TokenKind::Ident(n) if n.starts_with(|c: char| c.is_uppercase()))
            && matches!(self.peek_at(1).kind, TokenKind::Dot)
            && matches!(self.peek_at(2).kind, TokenKind::LParen)
            && !self.peek_at(1).newline_before
            && !self.peek_at(2).newline_before
        {
            let union = self.ident()?;
            self.bump(); // .
            self.bump(); // (
            self.group_depth += 1;
            let mut checks: Vec<Vec<TypeRef>> = Vec::new();
            loop {
                let Some((mut refs, binding)) = self.parse_is_check_from(true) else {
                    self.group_depth -= 1;
                    return None;
                };
                if let Some(b) = binding {
                    self.error(messages::is_union_binding(), b.span);
                }
                if let Some(first) = refs.first_mut() {
                    first.name = Ident { name: format!("{}.{}", union.name, first.name.name), span: first.name.span };
                }
                checks.push(refs);
                if self.eat(&TokenKind::Pipe).is_none() {
                    break;
                }
            }
            self.group_depth -= 1;
            let close = self.expect(&TokenKind::RParen)?.span;
            return Some((checks, None, union.span.to(close)));
        }
        let (check, mut binding) = self.parse_is_check_from(across)?;
        let start = check.first().map(|r| r.span).unwrap_or(at);
        let mut end = binding.as_ref().map(|b| b.span).or(check.last().map(|r| r.span)).unwrap_or(at);
        let mut checks = vec![check];
        // A `|` beginning the next line, outside brackets, is refused and
        // read on, so the slip is reported once (a line cannot begin with
        // `|` otherwise).
        while self.at(&TokenKind::Pipe) && (self.same_line() || self.group_depth == 0) {
            if !self.same_line() {
                let span = self.peek().span;
                self.error(messages::expr_wrap_tier3_leading("|"), span);
            }
            let bar = self.bump().span;
            self.refuse_trailing("|", bar);
            // [union-literal-binder] The binder of `is "a" | "b" s` follows the last literal test.
            if checks.len() == 1 {
                if let Some(first) = binding.take() {
                    self.error(messages::is_union_binding(), first.span);
                }
            }
            let (more, b) = self.parse_is_check_after_bar()?;
            if let Some(b) = b {
                let all: Vec<&[TypeRef]> = checks.iter().map(Vec::as_slice).chain(std::iter::once(more.as_slice())).collect();
                if binding.is_none() && are_literals_of_one_base(&all) {
                    binding = Some(b.clone());
                } else {
                    self.error(messages::is_union_binding(), b.span);
                }
                end = b.span;
            }
            end = more.last().map(|r| r.span).filter(|r| r.end > end.end).unwrap_or(end);
            checks.push(more);
        }
        Some((checks, binding, start.to(end)))
    }

    /// [expr-as-qual] `x as! Q` and `x as? Q` (user decision 2026-11-05): `x`
    /// given the qualifier `Q`, kept as written [syntax-lowered]; the code it
    /// stands for is written before resolution (`desugar::lower_sugar`).
    fn parse_as_tail(&mut self, lhs: Expr) -> Option<Expr> {
        let op = self.bump().span; // `as`
        let trap = matches!(self.kind(), TokenKind::Bang);
        self.op_touch(if trap { "as!" } else { "as?" });
        let mark = self.bump(); // `!` or `?`
        let across = self.group_depth == 0 && self.peek().newline_before;
        self.refuse_trailing(if trap { "as!" } else { "as?" }, op.to(mark.span));
        let (check, binding) = self.parse_is_check_from(across)?;
        if let Some(b) = &binding {
            self.error(messages::expr_as_qual_binding(), b.span);
        }
        let end = check.last().map(|r| r.span).unwrap_or(mark.span);
        let span = lhs.span().to(end);
        Some(Expr::Sugar(Box::new(Sugar::AsQual { subject: lhs, check, trap, op, mark: mark.span, span })))
    }

    /// [expr-wrap] A test after an `is` head's `|`: when the `|` ended its
    /// line (refused, `refuse_trailing`), the test is read from the next.
    fn parse_is_check_after_bar(&mut self) -> Option<(Vec<TypeRef>, Option<Ident>)> {
        self.parse_is_check_from(true)
    }

    /// The type-ref sequence of a test, with an optional trailing binding.
    /// Type names are uppercase by convention; a trailing lowercase
    /// identifier is a binding: `is Str s`, `is Err Str`, `is NonEmpty`.
    /// `across` reads its first ref from the next line, after an operator
    /// that ended its line (already refused), or after a `(`.
    fn parse_is_check_from(&mut self, across: bool) -> Option<(Vec<TypeRef>, Option<Ident>)> {
        let saved = std::mem::replace(&mut self.refs_only, true);
        let out = self.parse_is_check_refs(across);
        self.refs_only = saved;
        out
    }

    fn parse_is_check_refs(&mut self, across: bool) -> Option<(Vec<TypeRef>, Option<Ident>)> {
        let mut refs = Vec::new();
        let mut binding = None;
        loop {
            if !self.same_line() && !(across && refs.is_empty()) {
                break;
            }
            // [comptime-is-splice] `v is [field.type]`: every claim the
            // binder's type carries, then its base, spliced per copy.
            if refs.is_empty() && self.at_type_splice() {
                refs.push(self.parse_type_splice()?);
                continue;
            }
            // [obligation-spelling] `is once (A) -> B`: the obligation
            // keywords open a type ref like any qualifier.
            if matches!(self.kind(), TokenKind::KwOnce | TokenKind::KwLinear) {
                refs.push(self.parse_type_ref()?);
                continue;
            }
            // [proj-mixed] `is Str in strings`, `is Str in _` (any root):
            // the projection arm of a mixed value, its links in front of
            // the refs as a written type holds them.
            // The roots end the test, as they end a type: only a binding
            // may follow (`is Str in xs s`).
            if !refs.is_empty() && self.at(&TokenKind::KwIn) {
                let mut links = self.parse_in_links(false)?;
                links.reverse();
                links.extend(refs);
                refs = links;
                if self.same_line() && matches!(self.kind(), TokenKind::Ident(n) if n == crate::DISCARD || n.starts_with(|c: char| c.is_lowercase())) {
                    binding = self.ident();
                }
                break;
            }
            // [type-literal] `is "STANDARD"`, `is 3`, `is true`: a literal
            // tests the value. It rides the check as a type ref spelled as
            // the literal ([`TypeLit::from_ref_name`] reads it back), and
            // takes no qualifiers or binding of its own.
            if refs.is_empty() {
                if let Some(Type::Literal { value, span }) = self.parse_type_literal() {
                    refs.push(value.as_type_ref(span));
                    // [union-literal-binder] `is "fast" s`: the binder names the payload of the arm the literal
                    // is at run time, as a binder of any arm does.
                    if self.same_line() && matches!(self.kind(), TokenKind::Ident(n) if n == crate::DISCARD || n.starts_with(|c: char| c.is_lowercase())) {
                        binding = self.ident();
                    }
                    break;
                }
            }
            // [mod-namespace] `is .S` — the leading-dot sugar: the namespace is
            // left to the subject type [mod-namespace]. A `.` then an uppercase
            // name opens a dot-ref, which `parse_type_ref` reads.
            if self.at(&TokenKind::Dot)
                && matches!(&self.peek_at(1).kind, TokenKind::Ident(n) if n.starts_with(|c: char| c.is_uppercase()))
            {
                refs.push(self.parse_type_ref()?);
                continue;
            }
            // [path-slash] `is errors/Cancelled`: a type through its module.
            if matches!(self.kind(), TokenKind::Path { trailing: false, .. }) {
                refs.push(self.parse_type_ref()?);
                continue;
            }
            let TokenKind::Ident(name) = self.kind() else {
                break;
            };
            // [var-discard] `is Int _` is a binding, as `is Int n` is, under no name.
            let lowercase = name == crate::DISCARD || name.chars().next().is_some_and(|c| c.is_lowercase());
            if lowercase {
                if refs.is_empty() {
                    // Something like `is x` — still record it as a check so
                    // later phases can report a proper error.
                    refs.push(self.parse_type_ref()?);
                } else {
                    binding = self.ident();
                }
                break;
            }
            refs.push(self.parse_type_ref()?);
        }
        if refs.is_empty() {
            let span = self.peek().span;
            let found = self.kind().describe();
            self.error(messages::syntax_expected_type_after_is(&found), span);
            return None;
        }
        Some((refs, binding))
    }

    /// [op-elvis] A `?:` tail, folded onto an already-parsed `subject`. The
    /// subject's arms but its last are the value when it holds one;
    /// otherwise `rhs` runs with `_` bound to the last.
    /// Returns `Some(expr)` when a `?:` was consumed, `Some(None)` when the
    /// current token is not a `?:` here (a lone `?`/`:`, or a next-line `?:`
    /// left for an enclosing chain) — the loop then stops at this tier.
    ///
    /// Precedence is the pick's own (user decision 2026-11-12): tighter than
    /// the pipe, looser than `||`, and the chain is **left-associative** —
    /// the loop folds it, and the right side is parsed one level up (`||`,
    /// bp 5+), not recursively, which is what makes `a ?: b ?: c` read
    /// `(a ?: b) ?: c`.
    ///
    /// The right side is an ordinary expression — which since [expr-escape]
    /// includes `return`/`break`/`continue`, so `x ?: return _` needs no
    /// exception.
    fn parse_elvis_tail(&mut self, subject: Expr) -> Option<Option<Expr>> {
        // `?:` is a `?` immediately followed by a `:` (two separate tokens
        // [op-elvis]). Anything else at this tier is not a pick.
        if !matches!(self.kind(), TokenKind::Question)
            || !matches!(self.peek_at(1).kind, TokenKind::Colon)
        {
            return Some(None);
        }
        // [elvis-wrap] `?:` may start a continuation line, so a chain can wrap
        // (`a ?: b\n    ?: c`); a line beginning with `?` is unambiguous
        // (nothing in Salvo starts a statement with `?`). But inside a nested
        // escape right side (`elvis_no_wrap`) the operator belongs to the
        // *enclosing* chain: a `return`/escape value parses a full expression,
        // and left-associativity means a following `?:` brackets the whole
        // chain so far. A parenthesised sub-expression (`group_depth > 0`) is
        // self-contained, so the flag does not reach into it.
        if self.elvis_no_wrap && self.group_depth == 0 {
            return Some(None);
        }
        self.bump(); // `?`
        self.op_touch("?:");
        self.expect(&TokenKind::Colon)?;
        // The right side is an operand one level up (`||`, bp 5+), *not* a
        // recursive elvis: that is what makes the chain left-associative. It
        // may still be a `return`/escape, whose value must not wrap a next-line
        // `?:` — that operator brackets the whole chain so far on its left
        // (`elvis_no_wrap`), not the escape's value.
        let saved = std::mem::replace(&mut self.elvis_no_wrap, true);
        let rhs = self.sub_expr(|p| p.parse_binary(5));
        self.elvis_no_wrap = saved;
        let rhs = rhs?;
        let span = subject.span().to(rhs.span());
        Some(Some(Expr::Elvis {
            subject: Box::new(subject),
            rhs: Box::new(rhs),
            span,
        }))
    }

    /// [expr-pipe] A pipe `|>` tail, folded onto an already-parsed `lhs`. The
    /// left side is evaluated once and bound to `_`, read in the right side.
    /// Dispatched from `parse_binary` at the pipe tier (bp 2, the loosest), so
    /// `a + b |> f(_)` pipes the whole sum and `x |> f(_) |> g(_)` folds left
    /// into `g(f(x))`.
    ///
    /// The right side is parsed one tier up (bp 3), which — since the pipe is
    /// the loosest operator — is every tighter operator, i.e. a full
    /// expression stopping only at the next `|>`. That is what makes the chain
    /// left-associative. The `_` it must contain is checked later
    /// ([expr-placeholder]); here it is an ordinary expression, so `_` parses as a
    /// placeholder exactly as it does in an elvis right side.
    /// [expr-safe-pipe] A null-safe pipe `?>` tail, folded onto `lhs`. `v ?>
    /// f(_)` runs `f(_)` only when `v` is present (`T` of a `T?`), binding the
    /// narrowed value to `_`, and rewraps the result `X` as `X?`; when `v` is
    /// absent the result is `None` and the right side never runs — the pipe
    /// analogue of `?.`. Same tier and newline behaviour as `|>`: the right
    /// side is parsed at bp 3 (every tighter operator).
    fn parse_safe_pipe_tail(&mut self, lhs: Expr) -> Option<Expr> {
        self.bump(); // `?`
        self.op_touch("?>");
        self.bump(); // `>`
        let rhs = self.sub_expr(|p| p.parse_binary(3))?;
        let span = lhs.span().to(rhs.span());
        Some(Expr::SafePipe {
            lhs: Box::new(lhs),
            rhs: Box::new(rhs),
            span,
        })
    }

    fn parse_pipe_tail(&mut self, lhs: Expr) -> Option<Expr> {
        self.bump(); // `|>`
        // The right side is parsed at bp 3 — every operator tighter than the
        // pipe, i.e. a full expression stopping only at the next `|>`. It is
        // *not* under `elvis_no_wrap`: unlike an elvis right side (parsed at
        // the `||` level, so a following elvis must be left for the chain),
        // the pipe is the loosest operator, so a tighter operator in its right
        // side (`x |> f(_) ?: g(_)` is `x |> (f(_) ?: g(_))`) belongs to the
        // right side and the bp-3 recursion absorbs it correctly, on its
        // line: a line-leading `?:` is left for the loop that began the
        // expression (`parse_binary_from`) [expr-wrap].
        let rhs = self.sub_expr(|p| p.parse_binary(3))?;
        let span = lhs.span().to(rhs.span());
        Some(Expr::Pipe {
            lhs: Box::new(lhs),
            rhs: Box::new(rhs),
            span,
        })
    }

    fn parse_unary(&mut self) -> Option<Expr> {
        match self.kind() {
            // [op-inc-dec] `++i` / `--i`: the step happens first, so the
            // expression's value is the *new* one.
            TokenKind::PlusPlus | TokenKind::MinusMinus => {
                let down = matches!(self.kind(), TokenKind::MinusMinus);
                let start = self.bump().span;
                let operand = self.sub_expr(|p| p.parse_unary())?;
                let span = start.to(operand.span());
                Some(Expr::IncDec {
                    operand: Box::new(operand),
                    down,
                    prefix: true,
                    span,
                })
            }
            TokenKind::Minus => {
                let start = self.bump().span;
                let operand = self.sub_expr(|p| p.parse_unary())?;
                let span = start.to(operand.span());
                Some(Expr::Unary {
                    op: UnaryOp::Neg,
                    operand: Box::new(operand),
                    span,
                })
            }
            TokenKind::Bang => {
                let start = self.bump().span;
                let operand = self.sub_expr(|p| p.parse_unary())?;
                let span = start.to(operand.span());
                Some(Expr::Unary {
                    op: UnaryOp::Not,
                    operand: Box::new(operand),
                    span,
                })
            }
            TokenKind::Ellipsis => {
                let start = self.bump().span;
                let operand = self.sub_expr(|p| p.parse_unary())?;
                let span = start.to(operand.span());
                Some(Expr::Spread {
                    operand: Box::new(operand),
                    span,
                })
            }
            _ => self.parse_power(),
        }
    }

    /// [op-pow] `a ** b`: tighter than every binary operator and than the
    /// unary ones on its left, and right-associative, so `-a ** b` is
    /// `-(a ** b)` and `a ** b ** c` is `a ** (b ** c)`; its right operand
    /// may itself be unary (`2 ** -1`). Parsed at the unary level for that
    /// reason, not in the binding-power table: a prefix operator's operand is
    /// a power. It continues no line, as `*` does not [expr-wrap].
    fn parse_power(&mut self) -> Option<Expr> {
        let base = self.parse_postfix()?;
        if !(self.at(&TokenKind::StarStar) && self.same_line()) {
            return Some(base);
        }
        let at = self.bump().span;
        self.refuse_trailing("**", at);
        let exponent = self.sub_expr(|p| p.parse_unary())?;
        let span = base.span().to(exponent.span());
        Some(Expr::Binary { op: BinaryOp::Pow, lhs: Box::new(base), rhs: Box::new(exponent), span })
    }

    /// After a `.`, an integer token is a **tuple index**
    /// [expr-tuple-index]: `t.0`, and `t.0.1` for a nested one (the lexer
    /// never reads a fraction after a dot, so these are two tokens).
    /// Returns `None` when the next token is not an integer, leaving the
    /// field-name path to the caller.
    fn tuple_index_suffix(&mut self, base: &Expr) -> Option<Expr> {
        let TokenKind::Int { value, long } = *self.kind() else {
            return None;
        };
        let token = self.bump();
        if long {
            self.error(messages::expr_tuple_index_long_suffix(), token.span);
        }
        let index = match usize::try_from(value) {
            Ok(i) => i,
            Err(_) => {
                self.error(messages::expr_tuple_index_invalid(value), token.span);
                0
            }
        };
        Some(Expr::TupleIndex {
            base: Box::new(base.clone()),
            index,
            span: base.span().to(token.span),
        })
    }

    /// [assign-tuple] `base.(a, b)`, from its `(`: the names of two or more
    /// fields of `base`, which must be a place whose subscripts are names or
    /// literals (the lowering writes the base once per field). A path
    /// (`p.(a.x, b)`) is refused: the long form writes one.
    /// [name-recv-qual] At the `(` after a receiver dot: whether the
    /// parentheses hold a qualified function (a module path, or a name with a
    /// capital: a type, an effect) and not field names, which are lowercase
    /// and have no `/`. A lone lowercase name followed by an argument list is
    /// taken here too, to refuse it [name-recv-qual].
    fn recv_form_ahead(&self) -> bool {
        match &self.peek_at(1).kind {
            TokenKind::Path { .. } => true,
            TokenKind::Ident(n) if n.starts_with(|c: char| c.is_uppercase()) => true,
            TokenKind::Ident(_) => {
                matches!(self.peek_at(2).kind, TokenKind::RParen)
                    && matches!(self.peek_at(3).kind, TokenKind::LParen)
                    && self.peek_at(3).span.start == self.peek_at(2).span.end
            }
            _ => false,
        }
    }

    /// [name-recv-qual] `x.(Net.close)(a)`, `x.(List.get)(i)`,
    /// `x.(core/list/size)()`: the qualified function in the parentheses,
    /// then its argument list, and `x` is the first argument. The parentheses
    /// hold nothing else: `p.(f)(3)` is refused, `p.(a, b)` is the field tuple.
    fn parse_recv_call(&mut self, base: Expr) -> Option<Expr> {
        self.bump(); // (
        self.group_depth += 1;
        let callee = self.parse_recv_callee();
        self.group_depth -= 1;
        let Some(callee) = callee else {
            // Reported: read through the parentheses and the argument list.
            while !self.at(&TokenKind::RParen) && !self.at_eof() {
                self.bump();
            }
            let close = self.bump().span;
            if self.at(&TokenKind::LParen) && self.same_line() {
                let _ = self.parse_call_args();
            }
            return Some(Expr::Error { span: base.span().to(close) });
        };
        self.expect(&TokenKind::RParen)?;
        // A module path is the selector `x.f@m(…)` has: the call keeps `x`
        // as its receiver, and the arguments that follow parse as any call's.
        if let Expr::Scoped { base: None, name, module, span } = callee {
            let span = base.span().to(span);
            return Some(Expr::Scoped { base: Some(Box::new(base)), name, module, span });
        }
        let call = if self.at(&TokenKind::Lt) && self.same_line() {
            match self.try_parse_generic_call(&callee) {
                Some(call) => call,
                None => {
                    let found = self.kind().describe();
                    let span = callee.span();
                    self.error(messages::path_slash_recv_no_args(&found), span);
                    return Some(Expr::Error { span: base.span().to(span) });
                }
            }
        } else if self.at(&TokenKind::LParen) && self.same_line() {
            let (args, named, end) = self.parse_call_args()?;
            let span = callee.span().to(end);
            Expr::Call { callee: Box::new(callee), type_callee: None, type_args: Vec::new(), args, named, span }
        } else {
            let found = self.kind().describe();
            self.error(messages::path_slash_recv_no_args(&found), callee.span());
            return Some(Expr::Error { span: base.span().to(callee.span()) });
        };
        let span = base.span().to(call.span());
        Some(Expr::Sugar(Box::new(Sugar::RecvCall { base, call, span })))
    }

    /// [name-recv-qual] The name inside `.( … )`: a module path (`core/list/size`,
    /// `shop/Person.cmp`) or a capitalized head and the `.name`s after it
    /// (`Net.close`, `List.get`, `Idx.get`).
    fn parse_recv_callee(&mut self) -> Option<Expr> {
        if self.at_path() {
            let (name, module) = self.path_name_parts()?;
            let span = module.first()?.span.to(name.span);
            return Some(Expr::Scoped { base: None, name, module, span });
        }
        let first = self.ident()?;
        if !first.name.starts_with(|c: char| c.is_uppercase()) {
            self.error(messages::path_slash_recv_lowercase(&first.name), first.span);
            return None;
        }
        let mut callee = Expr::Ident(first.clone());
        let mut dotted = false;
        while self.at(&TokenKind::Dot) && matches!(self.peek_at(1).kind, TokenKind::Ident(_)) {
            self.bump();
            let field = self.ident()?;
            let span = callee.span().to(field.span);
            callee = Expr::Field { base: Box::new(callee), field, span, grouped: false };
            dotted = true;
        }
        if !dotted {
            self.error(messages::path_slash_recv_no_function(&first.name), first.span);
            return None;
        }
        Some(callee)
    }

    fn parse_field_tuple(&mut self, base: Expr) -> Option<Expr> {
        let open = self.bump().span;
        self.group_depth += 1;
        let names = self.field_tuple_names();
        self.group_depth -= 1;
        let (fields, close, path_ok) = names?;
        let span = base.span().to(close);
        let mut ok = path_ok;
        if fields.len() < 2 {
            self.error(messages::assign_tuple_short_one(&fields[0].name), open.to(close));
            ok = false;
        }
        if !short_base_ok(&base) {
            self.error(messages::assign_tuple_short_base(), base.span());
            ok = false;
        }
        self.field_tuples.push((span, ok));
        Some(Expr::Sugar(Box::new(Sugar::Fields { base, fields, span })))
    }

    /// [assign-tuple] The field names of a short form, through its `)`, and
    /// whether none was a path.
    fn field_tuple_names(&mut self) -> Option<(Vec<Ident>, Span, bool)> {
        let mut fields = Vec::new();
        let mut ok = true;
        loop {
            let field = self.ident()?;
            if self.at(&TokenKind::Dot) {
                let mut end = field.span;
                while self.eat(&TokenKind::Dot).is_some() {
                    match self.ident() {
                        Some(f) => end = f.span,
                        None => break,
                    }
                }
                self.error(messages::assign_tuple_short_path(&field.name), field.span.to(end));
                ok = false;
            }
            fields.push(field);
            if self.eat(&TokenKind::Comma).is_none() {
                let close = self.expect(&TokenKind::RParen)?.span;
                return Some((fields, close, ok));
            }
        }
    }

    fn parse_postfix(&mut self) -> Option<Expr> {
        let expr = self.parse_primary()?;
        self.parse_postfix_from(expr)
    }

    /// The trailer loop (`.field`, `(call)`, `[index]`, `?.`, `!`, `@`),
    /// starting from an already-parsed base. Same-line only: a trailer that
    /// begins a continuation line is left for [`Self::newline_postfix`],
    /// which brackets it onto the whole expression (user decision
    /// 2026-10-12, [expr-wrap]).
    fn parse_postfix_from(&mut self, mut expr: Expr) -> Option<Expr> {
        loop {
            match self.kind() {
                TokenKind::Dot if self.same_line() => {
                    self.bump();
                    // [assign-tuple] `p.(a, b)`: the short form of `(p.a,
                    // p.b)`, kept as written [syntax-lowered].
                    if self.at(&TokenKind::LParen) {
                        // [name-recv-qual] `h.(Net.close)()`: a qualified
                        // function called with `h` first, in the same
                        // parentheses.
                        expr = if self.recv_form_ahead() { self.parse_recv_call(expr)? } else { self.parse_field_tuple(expr)? };
                        continue;
                    }
                    // `t.0` — a tuple element by constant index
                    // [expr-tuple-index].
                    if let Some(indexed) = self.tuple_index_suffix(&expr) {
                        expr = indexed;
                        continue;
                    }
                    // [comptime-access] `v.[field]` — a read by compile-time
                    // name, the binder in brackets; the expansion rewrites it
                    // to the field the copy is for.
                    if self.at(&TokenKind::LBracket) {
                        let open = self.bump().span;
                        self.require_compfn(open, "`.[field]`");
                        let binder = self.ident_value("binder")?;
                        let close = self.expect(&TokenKind::RBracket)?.span;
                        let field = Ident {
                            name: format!("[{}]", binder.name),
                            span: open.to(close),
                        };
                        let span = expr.span().to(close);
                        expr = Expr::Field {
                            base: Box::new(expr),
                            field,
                            span,
                            grouped: false,
                        };
                        continue;
                    }
                    // [path-slash] `p.x/n` reads `x/n` as a module path: a
                    // division is written with spaces.
                    if self.at_path() {
                        let tok = self.bump();
                        let text = match &tok.kind {
                            TokenKind::Path { segments, .. } => segments.join("/"),
                            _ => String::new(),
                        };
                        self.error(messages::path_slash_after_dot(&text), tok.span);
                        return Some(Expr::Error { span: expr.span().to(tok.span) });
                    }
                    let field = self.ident()?;
                    let span = expr.span().to(field.span);
                    expr = Expr::Field {
                        base: Box::new(expr),
                        field,
                        span,
                        grouped: false,
                    };
                }
                // [fn-overload-at] `name@core.list(...)`: the module whose
                // overload is meant. Written on the *name*, so it attaches
                // to an identifier or to the field of a dot-notation call.
                // [effect-at] `name@Fs(...)`: a *capitalized* name after
                // `@` is an effect instead — the member's owner, where two
                // effects declare the same member name
                // [effect-member-overload]. A generic instance is pinned by
                // the call's type arguments (`next_random@Random<Int>()`),
                // which parse exactly as they do without the `@`.
                TokenKind::At if self.same_line() => {
                    let at = self.bump().span;
                    // [handler-init] `self@Face`: the enclosing handler's own
                    // address as the face named — a type ref, so a generic
                    // face (`self@ActorGroup<E>`) parses with its arguments.
                    if matches!(&expr, Expr::Ident(id) if id.name == SELF_SELECTOR)
                        && matches!(self.kind(), TokenKind::Ident(n) if n.chars().next().is_some_and(|c| c.is_uppercase()))
                    {
                        let face = self.parse_type_ref()?;
                        let span = expr.span().to(face.span);
                        expr = Expr::SelfAddr { face, span };
                        continue;
                    }
                    // [comptime-hygiene] `name@[site]`: in a template, the
                    // stamping site's `name` — written as a module path of
                    // one segment, `[site]`, which no module can be named.
                    let first = if self.at(&TokenKind::LBracket) {
                        let open = self.bump().span;
                        let word = self.ident()?;
                        // [comptime-site-self] `canbe self` lets the call reach the stamp.
                        let mut canbe_self = false;
                        if self.at(&TokenKind::KwCanbe) {
                            self.bump();
                            let me = self.ident()?;
                            if me.name != SELF_SELECTOR {
                                self.error(messages::comptime_hygiene_site_canbe(&me.name), me.span);
                            }
                            canbe_self = true;
                        }
                        let close = self.expect(&TokenKind::RBracket)?.span;
                        if word.name != "site" {
                            self.error(messages::comptime_hygiene_unknown_place(&word.name), word.span);
                        }
                        self.require_compfn(open, "a `name@[site]` selector");
                        let name = if canbe_self { SITE_SELF_SELECTOR } else { SITE_SELECTOR };
                        Ident { name: name.to_string(), span: open.to(close) }
                    } else {
                        self.ident()?
                    };
                    // [actor-self-send] `k@self(args)`: the enclosing
                    // *handler*'s member — a message to this actor. One
                    // selector family with `k@E` (an effect's member) and
                    // `k@module` (a module's overload), which is why the
                    // spelling is a selector and not a `self.` receiver: a
                    // reader learns one rule for "the call says which it
                    // means". `self` is lowercase, where [effect-at] reads a
                    // lowercase name as a module path, so it is recognised
                    // here as a contextual selector keyword — a *module*
                    // named `self` is therefore unreachable this way, which
                    // costs nothing (module names are file paths).
                    if first.name == SELF_SELECTOR {
                        let span = expr.span().to(first.span);
                        expr = match expr {
                            Expr::Ident(name) => Expr::SelfScoped { name, span },
                            // [handler-member-ns] `Ask.arrived@self(…)`: the
                            // method written in an effect's namespace, named
                            // as its head is written.
                            Expr::Field { base, field, grouped: false, .. }
                                if matches!(&*base, Expr::Ident(e) if e.name.starts_with(|c: char| c.is_uppercase())) =>
                            {
                                let Expr::Ident(effect) = *base else { unreachable!() };
                                let name = Ident {
                                    name: format!("{}.{}", effect.name, field.name),
                                    span: effect.span.to(field.span),
                                };
                                Expr::SelfScoped { name, span }
                            }
                            other => {
                                self.error(messages::actor_self_send_misplaced_selector(), at);
                                other
                            }
                        };
                        continue;
                    }
                    let is_effect = first
                        .name
                        .chars()
                        .next()
                        .is_some_and(|c| c.is_uppercase());
                    if is_effect {
                        let end = first.span;
                        expr = match expr {
                            Expr::Ident(name) => {
                                let span = name.span.to(end);
                                Expr::EffectScoped {
                                    base: None,
                                    name,
                                    effect: first,
                                    span,
                                }
                            }
                            Expr::Field { base, field, .. } => {
                                let span = base.span().to(end);
                                Expr::EffectScoped {
                                    base: Some(base),
                                    name: field,
                                    effect: first,
                                    span,
                                }
                            }
                            other => {
                                self.error(messages::effect_at_misplaced(), at);
                                other
                            }
                        };
                        continue;
                    }
                    let mut module = vec![first];
                    while self.at(&TokenKind::Dot) && self.same_line() {
                        // A dot after the module path may belong to the path
                        // (`std.core.list`) or to a following field access; a
                        // module segment is always a lowercase name, and so
                        // is a field, so the path simply takes them all —
                        // `f@a.b.c(x)` names module `a.b.c`.
                        self.bump();
                        module.push(self.ident()?);
                    }
                    let end = module.last().unwrap().span;
                    expr = match expr {
                        Expr::Ident(name) => {
                            let span = name.span.to(end);
                            Expr::Scoped {
                                base: None,
                                name,
                                module,
                                span,
                            }
                        }
                        Expr::Field { base, field, .. } => {
                            let span = base.span().to(end);
                            Expr::Scoped {
                                base: Some(base),
                                name: field,
                                module,
                                span,
                            }
                        }
                        other => {
                            self.error(messages::fn_overload_at_misplaced(), at);
                            other
                        }
                    };
                }
                TokenKind::LParen if self.same_line() => {
                    let (args, named, end) = self.parse_call_args()?;
                    let span = expr.span().to(end);
                    expr = Expr::Call {
                        callee: Box::new(expr),
                        type_callee: None,
                        type_args: Vec::new(),
                        args,
                        named,
                        span,
                    };
                }
                TokenKind::Lt if self.same_line() => {
                    // Possibly explicit generic args on a call:
                    // `next_random<Int>()`. Speculative — falls back to a
                    // comparison operator.
                    match self.try_parse_generic_call(&expr) {
                        Some(call) => expr = call,
                        None => break,
                    }
                }
                TokenKind::LBracket if self.same_line() => {
                    // [effect-eff-handle] `e[A, B]` / `e[IO]` — projection of an
                    // effect handle: the bracket holds capitalised effect/alias
                    // **names**, each followed by `,` or `]`. Anything else is
                    // array indexing (a value expression). The first token
                    // being a capitalised ident that `,`/`]` follows is the
                    // tell — a value expression would continue (`.`, `(`, `[`,
                    // an operator) or be lowercase/a literal.
                    let is_projection = matches!(&self.peek_at(1).kind, TokenKind::Ident(n) if n.starts_with(|c: char| c.is_uppercase()))
                        && matches!(self.peek_at(2).kind, TokenKind::Comma | TokenKind::RBracket);
                    if is_projection {
                        let start = self.bump().span; // `[`
                        self.group_depth += 1;
                        let mut effects: Vec<TypeRef> = Vec::new();
                        while !self.at(&TokenKind::RBracket) && !self.at_eof() {
                            match self.parse_type_ref() {
                                Some(r) => effects.push(r),
                                None => {
                                    self.group_depth -= 1;
                                    return None;
                                }
                            }
                            if self.eat(&TokenKind::Comma).is_none() {
                                break;
                            }
                        }
                        self.group_depth -= 1;
                        let end = self.expect(&TokenKind::RBracket)?.span;
                        let _ = start;
                        let pspan = expr.span().to(end);
                        expr = Expr::Project { base: Box::new(expr), effects, span: pspan };
                        continue;
                    }
                    let start = self.bump().span;
                    self.group_depth += 1;
                    let index = self.parse_expr();
                    // [place] The range step `arr[a..b]`.
                    let to = match index {
                        Some(_) if self.eat(&TokenKind::DotDot).is_some() => Some(self.parse_expr()),
                        _ => None,
                    };
                    self.group_depth -= 1;
                    let index = index?;
                    let to = match to {
                        Some(t) => Some(Box::new(t?)),
                        None => None,
                    };
                    let end = self.expect(&TokenKind::RBracket)?.span;
                    let span = expr.span().to(end);
                    let _ = start;
                    expr = Expr::Index {
                        base: Box::new(expr),
                        index: Box::new(index),
                        to,
                        span,
                    };
                }
                // [op-safe-nav] `base?.field` / `base?.method(args)`: a `?`
                // immediately followed by `.`. A single `?` run ending in
                // `:` is the elvis operator and belongs to the lower
                // precedence tier (`parse_elvis`), so only `?.` is taken
                // here. One `?.` guards one link: the field, and a call on
                // it when `(` follows on the same line.
                TokenKind::Question
                    if self.same_line()
                        && matches!(self.peek_at(1).kind, TokenKind::Dot) =>
                {
                    self.bump(); // `?`
                    self.op_touch("?.");
                    self.bump(); // `.`
                    let field = self.ident()?;
                    let (access, end) = if self.at(&TokenKind::LParen) && self.same_line() {
                        let (args, named, end) = self.parse_call_args()?;
                        (SafeAccess::Call { field, type_args: Vec::new(), args, named }, end)
                    } else {
                        let fspan = field.span;
                        (SafeAccess::Field(field), fspan)
                    };
                    let span = expr.span().to(end);
                    expr = Expr::SafeNav {
                        base: Box::new(expr),
                        access,
                        span,
                    };
                }
                // [is-not] `!` directly before `is` is the **negated check**,
                // not an assert: `s !is Str` used to parse as `(s!) is Str`,
                // which type-checked and meant the opposite of what it reads
                // like (the assert makes the value present, then the test
                // passes) — so the spelling the demo's author reached for
                // silently inverted the guard. The comparison tier takes it.
                // [assert-op] A postfix `!` is not Salvo (user decision
                // 2026-10-20: asserting presence should not be easy). Refused
                // where it is written rather than left to misparse: on the
                // next line, a stray `!` would read as a prefix `!` of the
                // next statement.
                TokenKind::Bang
                    if self.same_line()
                        && !matches!(self.peek_at(1).kind, TokenKind::KwIs) =>
                {
                    let end = self.bump().span;
                    self.error(messages::assert_op_postfix_bang(), end);
                }
                // [op-inc-dec] Postfix, same line so a leading `++`/`--` on the
                // next line is not swallowed as this expression's suffix.
                TokenKind::PlusPlus | TokenKind::MinusMinus if self.same_line() => {
                    let down = matches!(self.kind(), TokenKind::MinusMinus);
                    let end = self.bump().span;
                    let span = expr.span().to(end);
                    expr = Expr::IncDec {
                        operand: Box::new(expr),
                        down,
                        prefix: false,
                        span,
                    };
                }
                // [actor-replyto] [expr-replyto-flat] A trailing `replyto k(…)`
                // (or `replyto!`) after a call fills that call's final
                // `Reply<T>` argument — the flattened form of
                // `send(…, replyto k(…))` (user decision 2026-10-20). Same
                // line here; a newline-leading one is taken by
                // `newline_postfix`, bracketing left like `.`.
                TokenKind::Ident(name)
                    if self.same_line()
                        && name == "replyto"
                        && self.replyto_follows() =>
                {
                    expr = self.append_replyto(expr)?;
                }
                _ => break,
            }
        }
        Some(expr)
    }

    /// [expr-wrap] A trailer that begins a *continuation line* — a `.field`
    /// or `.method(…)` after a newline, outside any brackets — brackets the
    /// **whole** expression so far on its left (user decision 2026-10-12),
    /// the same rule the elvis operator follows [elvis-wrap]. So
    /// `a ?: b\n    .m()` is `(a ?: b).m()`, and a wrapped method chain
    /// `x\n    .a()\n    .b()` is `((x).a()).b()`. Nothing in Salvo starts a
    /// statement with `.`, so a leading dot is unambiguous. Applied once the full expression is parsed.
    fn newline_postfix(&mut self, mut expr: Expr) -> Option<Expr> {
        // Each pass takes one continuation line: a newline-leading `.` or a
        // newline-leading `replyto` outside any brackets. Its own same-line
        // trailers (`.a().b[0]`) attach normally; the next newline trailer is
        // a fresh pass, so every newline brackets what precedes it on the left.
        while self.group_depth == 0 && !self.elvis_no_wrap && !self.same_line() {
            // [actor-replyto] [expr-replyto-flat] A newline-leading `replyto`
            // fills the preceding call's final `Reply<T>` argument, bracketing
            // the whole call chain so far on its left.
            if self.at_word("replyto") && self.replyto_follows() {
                expr = self.append_replyto(expr)?;
                continue;
            }
            if !self.at(&TokenKind::Dot) {
                break;
            }
            // Consume the leading `.member` (and any same-line trailers after
            // it) with the whole expression as the base. The newline barrier
            // is lifted only for this first dot by stepping over it here and
            // reading the member directly, then handing back to the same-line
            // trailer loop.
            self.bump(); // the continuation `.`
            if let Some(indexed) = self.tuple_index_suffix(&expr) {
                expr = indexed;
                continue;
            }
            let field = self.ident()?;
            let span = expr.span().to(field.span);
            expr = Expr::Field {
                base: Box::new(expr),
                field,
                span,
                grouped: false,
            };
            // Same-line trailers after the member (`()`, `[i]`, further
            // `.x`) attach here as usual.
            expr = self.parse_postfix_from(expr)?;
        }
        Some(expr)
    }

    /// Parses `(arg, arg, ...)`; returns the args and the closing-paren span.
    /// The arguments of a call: positional, then any `name = value`
    /// overrides of implicit parameters [implicit-override].
    ///
    /// The name is recognised *after* parsing the expression, by the `=`
    /// that follows it — unambiguous because assignment is a statement in
    /// Salvo, never an expression, so `=` cannot otherwise appear here.
    /// [struct-lit-condition] Inside parentheses a `{` cannot open the
    /// condition's block, so a struct literal is allowed again there:
    /// `for n in notices(Path { text: t }, s) { … }`.
    fn parse_call_args(&mut self) -> Option<(Vec<Expr>, Vec<NamedArg>, Span)> {
        let saved = std::mem::replace(&mut self.no_struct, false);
        let out = self.parse_call_args_inner();
        self.no_struct = saved;
        out
    }

    fn parse_call_args_inner(&mut self) -> Option<(Vec<Expr>, Vec<NamedArg>, Span)> {
        self.args_touch();
        self.expect(&TokenKind::LParen)?;
        self.group_depth += 1;
        let mut args = Vec::new();
        let mut named: Vec<NamedArg> = Vec::new();
        // [col-pairs] Whether this call uses the `k: v` pair sugar. Each pair
        // is a 2-tuple `(k, v)` filling a `...pairs: Array<(K, V)>` variadic
        // (so `Map("a": 1)` is `Map(("a", 1))`). Pairs are all-or-nothing
        // in one call (user decision 2026-10-12, Q6): no mixing with
        // positional or `=`-named arguments.
        self.parse_call_arg_list(&mut args, &mut named)?;
        self.group_depth -= 1;
        let end = self.expect(&TokenKind::RParen)?.span;
        Some((args, named, end))
    }

    /// [comptime-list-for] Whether a list position (a call's arguments, a
    /// struct literal's entries) is at a compile-time head: `[...for` — and
    /// the old `[for`, to be refused with the spelling that replaces it.
    fn at_list_for(&self) -> bool {
        self.at(&TokenKind::LBracket)
            && (matches!(self.peek_at(1).kind, TokenKind::KwFor)
                || (matches!(self.peek_at(1).kind, TokenKind::Ellipsis) && matches!(self.peek_at(2).kind, TokenKind::KwFor)))
    }

    /// [comptime-list-for] The `...` of `[...for`: the head contributes
    /// entries to the list it is in, as a spread does, rather than repeating
    /// statements. Its absence is an error naming it; the head is read as if
    /// it were there.
    fn eat_list_spread(&mut self, open: Span) {
        if self.at(&TokenKind::Ellipsis) {
            self.bump();
        } else {
            self.error(messages::comptime_list_for_needs_spread(), open.to(self.peek().span));
        }
    }

    /// [comptime-inline] A `[...for binder in seq] { arg, … }` head in a call's
    /// argument list.
    fn parse_arg_head(&mut self) -> Option<Expr> {
        let start = self.bump().span; // `[`
        self.require_compfn(start, "a `[...for …]` head");
        self.eat_list_spread(start);
        self.bump(); // `for`
        let binder = self.ident_value("binder")?;
        self.expect(&TokenKind::KwIn)?;
        let seq = self.parse_comp_expr()?;
        self.expect(&TokenKind::RBracket)?;
        self.expect(&TokenKind::LBrace)?;
        self.group_depth += 1;
        let mut entries = Vec::new();
        while !self.at(&TokenKind::RBrace) && !self.at_eof() {
            let Some(value) = self.parse_expr() else {
                self.group_depth -= 1;
                return None;
            };
            let span = value.span();
            entries.push(StructLitField {
                kind: StructLitFieldKind::Named { name: Ident { name: "_arg".to_string(), span }, value },
                span,
            });
            if self.eat(&TokenKind::Comma).is_none() {
                break;
            }
        }
        self.group_depth -= 1;
        let end = self.expect(&TokenKind::RBrace)?.span;
        let span = start.to(end);
        Some(Expr::StructLit {
            ty: None,
            fields: vec![StructLitField { kind: StructLitFieldKind::InlineFor { binder, seq, entries }, span }],
            span,
        })
    }

    /// The arguments of a call up to its `)` [col-pairs]. On `None` the group
    /// depth is already back where the call found it.
    fn parse_call_arg_list(&mut self, args: &mut Vec<Expr>, named: &mut Vec<NamedArg>) -> Option<()> {
        let mut saw_pair = false;
        let mut saw_plain = false;
        while !self.at(&TokenKind::RParen) && !self.at_eof() {
            // [comptime-inline] `f([for p in test.params] { [p] })`: a head in
            // argument position, one argument per copy. Carried as a struct
            // literal of one `InlineFor` whose entries are named `_arg` (a
            // recorded shortcut: no new `Expr` variant); the expansion unrolls
            // it and splices the values into the call's arguments.
            if self.at_list_for() {
                let Some(head) = self.parse_arg_head() else {
                    self.group_depth -= 1;
                    return None;
                };
                args.push(head);
                if self.eat(&TokenKind::Comma).is_none() {
                    break;
                }
                continue;
            }
            let Some(arg) = self.parse_expr() else {
                self.group_depth -= 1;
                return None;
            };
            if self.at(&TokenKind::Colon) {
                // [col-pairs] `k: v` — a key-value pair argument.
                let colon = self.bump().span;
                if saw_plain || !named.is_empty() {
                    self.error(messages::col_pairs_pair_after_other(), colon);
                    self.group_depth -= 1;
                    return None;
                }
                let Some(value) = self.parse_expr() else {
                    self.group_depth -= 1;
                    return None;
                };
                saw_pair = true;
                let span = arg.span().to(value.span());
                // As written [syntax-lowered]: the 2-tuple is written before
                // resolution.
                args.push(Expr::Sugar(Box::new(Sugar::Pair { key: arg, value, span })));
            } else if self.at(&TokenKind::Eq) {
                self.bump();
                let Expr::Ident(name) = arg else {
                    let span = arg.span();
                    self.error(messages::implicit_override_named_ordinary_param(), span);
                    self.group_depth -= 1;
                    return None;
                };
                let Some(mut value) = self.parse_expr() else {
                    self.group_depth -= 1;
                    return None;
                };
                mark_over_fn_arg(&mut value);
                let span = name.span.to(value.span());
                named.push(NamedArg { name, value, span });
            } else {
                if saw_pair {
                    let span = arg.span();
                    self.error(messages::col_pairs_positional_after_pair(), span);
                    self.group_depth -= 1;
                    return None;
                }
                if let Some(prev) = named.first() {
                    let span = arg.span();
                    let prev_span = prev.span;
                    let _ = prev_span;
                    self.error(messages::implicit_override_positional_after_named(), span);
                    self.group_depth -= 1;
                    return None;
                }
                saw_plain = true;
                let mut arg = arg;
                mark_over_fn_arg(&mut arg);
                args.push(arg);
            }
            if self.eat(&TokenKind::Comma).is_none() {
                break;
            }
        }
        Some(())
    }

    /// Speculatively parses `<T, U>(args)` as a generic call. [syntax-space]
    /// Which `<` this is stays decided by the tokens alone, as before the
    /// spacing rule: type arguments when a type list, `>` and `(` follow,
    /// else (`None`, nothing consumed) a comparison. Read as type arguments
    /// after a space or (inside brackets) a line break, the `<` is refused.
    fn try_parse_generic_call(&mut self, callee: &Expr) -> Option<Expr> {
        let snap = self.snapshot();
        let touching = self.touches_prev();
        let lt = self.peek().span;
        let name = self.prev_text();
        self.group_depth += 1;
        self.bump(); // <
        let mut type_args = Vec::new();
        loop {
            if self.at(&TokenKind::Gt) {
                break;
            }
            match self.parse_type() {
                Some(ty) => type_args.push(ty),
                None => {
                    self.group_depth -= 1;
                    self.rollback(snap);
                    return None;
                }
            }
            if self.eat(&TokenKind::Comma).is_none() {
                break;
            }
        }
        self.group_depth -= 1;
        if self.eat(&TokenKind::Gt).is_none() || !self.at(&TokenKind::LParen) {
            self.rollback(snap);
            return None;
        }
        let (args, named, end) = match self.parse_call_args() {
            Some(a) => a,
            None => {
                self.rollback(snap);
                return None;
            }
        };
        let span = callee.span().to(end);
        if !touching {
            self.error(messages::syntax_space_before_type_args(&name), lt);
        }
        Some(Expr::Call {
            callee: Box::new(callee.clone()),
            type_callee: None,
            type_args,
            args,
            named,
            span,
        })
    }

    /// [comptime-access] `[p]`, `[test.body]`, `[s]`: a bracketed path inside
    /// a compfn, as one identifier named with its brackets (`"[p]"`,
    /// `"[test.body]"`). A binder's name, or a generated name, becomes
    /// structure where the expansion substitutes it; never a value.
    fn parse_splice_name(&mut self) -> Option<Ident> {
        let open = self.expect(&TokenKind::LBracket)?.span;
        let first = self.ident_value("name")?;
        let mut path = first.name.clone();
        while self.eat(&TokenKind::Dot).is_some() {
            let part = if self.at(&TokenKind::KwType) {
                let sp = self.bump().span;
                Ident { name: "type".to_string(), span: sp }
            } else {
                self.ident_value("name")?
            };
            path.push('.');
            path.push_str(&part.name);
        }
        let close = self.expect(&TokenKind::RBracket)?.span;
        Some(Ident { name: format!("[{path}]"), span: open.to(close) })
    }

    /// [comptime-call] `[to_json@demo(t.[field])]` / `[to_json(x)]`: a
    /// comptime call — the whole call in the brackets, a template reference
    /// and an argument list. Carried as an ordinary call whose callee is one
    /// identifier named with its brackets, its selector and `()`
    /// (`"[to_json@demo()]"`), which no splice name can be (`[p](…)` and
    /// `[test.body](…)` stay splice calls); the expansion replaces it by the
    /// hidden fn it stamps. `None` (nothing consumed) when what follows is
    /// not that shape. Outside a comptime fn the form is reported, and
    /// parsed as an error (there are no list literals [col-no-literal]).
    ///
    /// `[f@m](…)`, a bracketed name with a selector and then arguments, is
    /// no splice call either — a binder's name has no `@` — and is reported
    /// with the spelling it may have meant.
    fn parse_comptime_call(&mut self) -> Option<Expr> {
        if !(self.at(&TokenKind::LBracket)
            && (matches!(&self.peek_at(1).kind, TokenKind::Ident(n) if n.starts_with(|c: char| c.is_lowercase()))
                || matches!(&self.peek_at(1).kind, TokenKind::Path { trailing: false, .. })))
        {
            return None;
        }
        let snap = self.snapshot();
        let parsed = (|| {
            let open = self.bump().span;
            // [path-slash] `[json/to_json(x)]` is `[to_json@json(x)]`.
            let (name, written_module) = if self.at_path() {
                let (name, module) = self.path_name_parts()?;
                (name, Some(module))
            } else {
                (self.ident()?, None)
            };
            let mut text = name.name.clone();
            let mut name_span = name.span;
            if let Some(module) = &written_module {
                text.push('@');
                text.push_str(&module.iter().map(|m| m.name.as_str()).collect::<Vec<_>>().join("."));
                if let Some(first) = module.first() {
                    name_span = first.span.to(name_span);
                }
            } else if self.at(&TokenKind::At) {
                self.bump();
                let m = self.ident()?;
                text.push('@');
                text.push_str(&m.name);
                name_span = name_span.to(m.span);
                while self.eat(&TokenKind::Dot).is_some() {
                    let m = self.ident()?;
                    text.push('.');
                    text.push_str(&m.name);
                    name_span = name_span.to(m.span);
                }
            }
            if self.at(&TokenKind::RBracket) && text.contains('@') {
                // `[f@m](…)`: the bracketed-name shape, which is no comptime call.
                let close = self.bump().span;
                if self.at(&TokenKind::LParen) && self.same_line() {
                    let end = self.parse_call_args().map(|(_, _, end)| end).unwrap_or(close);
                    let hint = format!(": to expand a template, write the whole call in the brackets, `[{text}(…)]`");
                    if self.in_compfn {
                        self.error(messages::comptime_access_not_a_binder(&text, &hint), open.to(close));
                    } else {
                        self.require_compfn(open.to(close), "a bracketed name `[name]`");
                    }
                    return Some(Expr::Error { span: open.to(end) });
                }
                return None;
            }
            if !(self.at(&TokenKind::LParen) && self.same_line()) {
                return None;
            }
            let (args, named, _) = self.parse_call_args()?;
            if !self.at(&TokenKind::RBracket) {
                return None;
            }
            let close = self.bump().span;
            let span = open.to(close);
            if !self.in_compfn {
                // Reported; the call is parsed and left to nothing more.
                self.require_compfn(span, "a comptime call `[name(…)]`");
                return Some(Expr::Error { span });
            }
            let callee = Expr::Ident(Ident { name: format!("[{text}()]"), span: name_span });
            Some(Expr::Call { callee: Box::new(callee), type_callee: None, type_args: Vec::new(), args, named, span })
        })();
        match parsed {
            Some(e) => Some(e),
            None => {
                self.rollback(snap);
                None
            }
        }
    }

    fn parse_primary(&mut self) -> Option<Expr> {
        // [comptime-value] `[when …] { … }` and `[if …] { … } else { … }`
        // where a value goes: the comptime construct, held by a block
        // expression whose value is the kept arm's. No terminal `...`: the
        // construct is a sub-expression here.
        if self.at(&TokenKind::LBracket) && matches!(self.peek_at(1).kind, TokenKind::KwWhen | TokenKind::KwIf) {
            let saved = std::mem::replace(&mut self.allow_terminal, false);
            let comp = self.parse_inline();
            self.allow_terminal = saved;
            let comp = comp?;
            let span = comp.span();
            // Refused outside a comptime fn, which nothing expands: an
            // error node, so the checker says nothing more.
            if !self.in_compfn {
                return Some(Expr::Error { span });
            }
            let body = Block { stmts: vec![Stmt::Comp(comp)], span, terminal: false };
            return Some(Expr::Block { body, comptime: true, span });
        }
        // [comptime-call] `[to_json@demo(t.[field])]`: expand a template here.
        // Outside a comptime fn the form is reported.
        if let Some(call) = self.parse_comptime_call() {
            return Some(call);
        }
        // [comptime-access] `[p]` / `[test.body]` as an expression: a name the
        // expansion substitutes (a binder's local, a generated fn). A path
        // ending in `.type` is the type splice below.
        if self.in_compfn && self.at(&TokenKind::LBracket) && !self.at_type_splice() {
            let snap = self.snapshot();
            if let Some(id) = self.parse_splice_name() {
                return Some(Expr::Ident(id));
            }
            self.rollback(snap);
        }
        // [comptime-inline] `[arm.type] { … }`: a struct literal whose head is
        // a binder's type, spliced per copy (the CLI design record §13 (B)).
        if self.at_type_splice() && !self.no_struct {
            let snap = self.snapshot();
            if let Some(ty) = self.parse_type_atom() {
                // [comptime-arm] `[arm.type](value)`: the arm's constructor,
                // named once the expansion knows the arm (`Ok(value)` for an
                // `Ok Str` arm). The callee is carried as the splice's name.
                if self.at(&TokenKind::LParen) && self.same_line() {
                    if let (Type::Named { base, .. }, Some((args, named, end))) = (&ty, self.parse_call_args()) {
                        let callee = Expr::Ident(base.name.clone());
                        return Some(Expr::Call { callee: Box::new(callee), type_callee: None, type_args: Vec::new(), args, named, span: ty.span().to(end) });
                    }
                }
                let shorthand = matches!(self.peek_at(1).kind, TokenKind::Ident(_))
                    && matches!(self.peek_at(2).kind, TokenKind::Comma | TokenKind::RBrace);
                if self.at(&TokenKind::LBrace)
                    && self.same_line()
                    && (self.brace_is_struct_lit() || shorthand || matches!(self.peek_at(1).kind, TokenKind::RBrace))
                {
                    return self.parse_struct_lit_body(Some(ty));
                }
            }
            self.rollback(snap);
            let span = self.peek().span;
            self.error(messages::comptime_inline_splice_not_head(), span);
            return None;
        }
        match self.kind().clone() {
            // [effect-eff-handle] `use H(...)` as an expression — the value-producing
            // form, yielding the registered handle. `use` is a real keyword,
            // so no contextual guard.
            TokenKind::KwUse => {
                let start = self.bump().span;
                self.parse_use_expr(start)
            }
            // [mod-namespace] `.S { … }` / `.S(…)` / `.S` — the leading-dot
            // shorthand in expression position: a namespaced type whose
            // namespace is left to the expected type (D3/D4). A `.` followed
            // by an uppercase name opens a dot-type atom (`parse_type_atom`
            // reads the `.S`/`.S.T` name); a `{` after it is a struct literal,
            // a `(` a type-fn call, otherwise the bare type value. The checker
            // resolves the `.`-prefixed name against the expected type.
            TokenKind::Dot
                if matches!(&self.peek_at(1).kind, TokenKind::Ident(n) if n.starts_with(|c: char| c.is_uppercase())) =>
            {
                // [union-tag-apply] `.Ok 3`: a tag applied to what follows,
                // resolved against the expected type.
                if self.at_dot_tag_application() {
                    let dot = self.bump().span;
                    let tag = self.ident()?;
                    let payload = self.sub_expr(|p| p.parse_postfix())?;
                    let span = dot.to(payload.span());
                    return Some(Expr::Tag { tag, payload: Box::new(payload), dot: true, span });
                }
                let snap = self.snapshot();
                if let Some(ty) = self.parse_type_atom() {
                    // Struct literal: `.S { … }`, and `.S {}` (a fieldless
                    // one, as `Finished {}` is) where a struct literal may
                    // stand: in a condition the `{}` is the body.
                    if self.at(&TokenKind::LBrace)
                        && self.same_line()
                        && (self.brace_is_struct_lit() || (!self.no_struct && matches!(self.peek_at(1).kind, TokenKind::RBrace)))
                    {
                        return self.parse_struct_lit_body(Some(ty));
                    }
                    // Type-fn call: `.S(…)`.
                    if self.at(&TokenKind::LParen) && self.same_line() {
                        if let Some((args, named, end)) = self.parse_call_args() {
                            let type_args = match &ty {
                                Type::Named { base, .. } => base.args.clone(),
                                _ => Vec::new(),
                            };
                            let callee = Expr::Ident(Ident { name: type_fn_flat_key(&ty), span: ty.span() });
                            return Some(Expr::Call {
                                callee: Box::new(callee),
                                type_callee: TypeCallee::of_type(&ty),
                                type_args,
                                args,
                                named,
                                span: ty.span().to(end),
                            });
                        }
                    }
                    // A bare dot-type value (`.S` as a fieldless literal, or
                    // where the expected type makes it a value): a fieldless
                    // struct literal carries the type only.
                    return Some(Expr::StructLit { ty: Some(ty.clone()), fields: Vec::new(), span: ty.span() });
                }
                self.rollback(snap);
                let found = self.kind().describe();
                let span = self.peek().span;
                self.error(messages::syntax_expected_expression(&found), span);
                None
            }
            // [expr-placeholder] `_` is the value the enclosing construct left
            // unnamed: the elided arm in a pick's right-hand side, the piped
            // value in a pipe's. A contextual keyword rather than a lexer
            // token: `_` lexes as an identifier, and written where a binding
            // goes it binds no name [var-discard], so reading it here is never
            // ambiguous with a variable somebody named `_`.
            TokenKind::Ident(name) if name == crate::DISCARD => {
                let span = self.bump().span;
                Some(Expr::Placeholder { span })
            }
            // [assert-fn] `assert!(cond, "why")` and `unreachable!("why")`: the
            // two assertion forms, spelled with a `!` because a bang in Salvo
            // marks a place that can fail (user decision 2026-09-23).
            // Contextual, like every other keyword-shaped name here — a
            // variable may still be called `assert`; only `assert!(` is the
            // form, which no other reading of those three tokens has (a
            // non-null assertion on a *name* followed by a call would be
            // `assert!` applied to a fn value, which is not callable).
            TokenKind::Ident(name)
                if (name == ASSERT_FORM || name == UNREACHABLE_FORM || name == TODO_FORM)
                    && matches!(self.peek_at(1).kind, TokenKind::Bang)
                    && matches!(self.peek_at(2).kind, TokenKind::LParen) =>
            {
                let assert = name == ASSERT_FORM;
                let is_todo = name == TODO_FORM;
                let start = self.bump().span;
                self.name_suffix_touch();
                self.bump(); // `!`
                self.args_touch();
                self.expect(&TokenKind::LParen)?;
                let saved_depth = self.group_depth;
                self.group_depth += 1;
                let cond = if assert {
                    let mut cond = self.parse_expr()?;
                    // [type-assert] `assert!(x: T)` is no re-typing and no
                    // condition: refused with a hint to `type!`, the list
                    // read and the condition left out, so that one mistake
                    // is one diagnostic.
                    if self.at(&TokenKind::Colon) && self.same_line() {
                        let colon = self.bump().span;
                        self.error(messages::type_assert_in_assert(), colon);
                        let retype = self.parse_retype(colon)?;
                        cond = Expr::Error { span: cond.span().to(retype.span) };
                    }
                    Some(Box::new(cond))
                } else {
                    None
                };
                let message = if assert {
                    if self.eat(&TokenKind::Comma).is_some() {
                        Some(Box::new(self.parse_expr()?))
                    } else {
                        None
                    }
                } else if self.at(&TokenKind::RParen) {
                    None
                } else {
                    Some(Box::new(self.parse_expr()?))
                };
                let end = self.expect(&TokenKind::RParen)?.span;
                self.group_depth = saved_depth;
                let span = start.to(end);
                Some(match cond {
                    Some(cond) => Expr::Assert {
                        cond,
                        message,
                        span,
                    },
                    None if is_todo => Expr::Todo { message, span },
                    None => Expr::Unreachable { message, span },
                })
            }
            // [qual-whynot] `whynot?(x is Q)`.
            TokenKind::Ident(name)
                if name == WHYNOT_FORM
                    && matches!(self.peek_at(1).kind, TokenKind::Question)
                    && matches!(self.peek_at(2).kind, TokenKind::LParen) =>
            {
                let start = self.bump().span;
                self.name_suffix_touch();
                self.bump(); // `?`
                self.args_touch();
                self.expect(&TokenKind::LParen)?;
                let saved_depth = self.group_depth;
                self.group_depth += 1;
                let test = self.parse_expr()?;
                let end = self.expect(&TokenKind::RParen)?.span;
                self.group_depth = saved_depth;
                if !matches!(test, Expr::Is { .. }) {
                    self.error(messages::qual_whynot_not_is_test(), test.span());
                }
                Some(Expr::WhyNot { test: Box::new(test), span: start.to(end) })
            }
            // [type-query] `type?(place)`: `type` is a keyword, so `type?(`
            // is read where an expression starts and nowhere else (a
            // declaration's `type` is never followed by `?`). Spelled like
            // `whynot?`: `?` marks a form that answers rather than stops.
            TokenKind::KwType
                if matches!(self.peek_at(1).kind, TokenKind::Question)
                    && matches!(self.peek_at(2).kind, TokenKind::LParen) =>
            {
                let start = self.bump().span;
                self.name_suffix_touch();
                self.bump(); // `?`
                self.args_touch();
                self.expect(&TokenKind::LParen)?;
                let saved_depth = self.group_depth;
                self.group_depth += 1;
                let place = self.parse_expr()?;
                let end = self.expect(&TokenKind::RParen)?.span;
                self.group_depth = saved_depth;
                Some(Expr::TypeQuery { place: Box::new(place), span: start.to(end) })
            }
            // [type-assert] `type!(place: T)`: read as `type?(` is (a
            // declaration's `type` is never followed by `!` either). The `!`
            // marks a form that can fail, here the build.
            TokenKind::KwType
                if matches!(self.peek_at(1).kind, TokenKind::Bang)
                    && matches!(self.peek_at(2).kind, TokenKind::LParen) =>
            {
                let start = self.bump().span;
                self.name_suffix_touch();
                self.bump(); // `!`
                self.args_touch();
                self.expect(&TokenKind::LParen)?;
                let saved_depth = self.group_depth;
                self.group_depth += 1;
                self.parse_type_assert(start, saved_depth)
            }
            // [proj-query] `proj?(place)`: `proj` is a keyword, read so where
            // an expression starts, as `type?(` is (a type's `proj` is never
            // followed by `?` or `!`).
            TokenKind::KwProj
                if matches!(self.peek_at(1).kind, TokenKind::Question)
                    && matches!(self.peek_at(2).kind, TokenKind::LParen) =>
            {
                let start = self.bump().span;
                self.name_suffix_touch();
                self.bump(); // `?`
                self.args_touch();
                self.expect(&TokenKind::LParen)?;
                let saved_depth = self.group_depth;
                self.group_depth += 1;
                let place = self.parse_expr()?;
                let end = self.expect(&TokenKind::RParen)?.span;
                self.group_depth = saved_depth;
                Some(Expr::ProjQuery { place: Box::new(place), span: start.to(end) })
            }
            // [proj-assert] `proj!(place: r1 r2 …)`: read as `type!(` is.
            TokenKind::KwProj
                if matches!(self.peek_at(1).kind, TokenKind::Bang)
                    && matches!(self.peek_at(2).kind, TokenKind::LParen) =>
            {
                let start = self.bump().span;
                self.name_suffix_touch();
                self.bump(); // `!`
                self.args_touch();
                self.expect(&TokenKind::LParen)?;
                let saved_depth = self.group_depth;
                self.group_depth += 1;
                self.parse_proj_assert(start, saved_depth)
            }
            // [expr-escape] The three escapes are **expressions** of type
            // `Never` (user decision 2026-09-21), so a tail position can hold
            // one with no grammar exception — which is what `?:`'s right side
            // needs. A value follows only on the same line and only when
            // something can start one, so `return` alone before a `}` or a
            // newline is still the value-less form.
            TokenKind::KwReturn | TokenKind::KwBreak => {
                let is_break = matches!(self.kind(), TokenKind::KwBreak);
                let start = self.bump().span;
                // [expr-terminal-scope] An escape's value is a sub-expression.
                let value = if self.stmt_value_follows() {
                    Some(Box::new(self.sub_expr(|p| p.parse_expr())?))
                } else {
                    None
                };
                let end = value.as_ref().map(|e| e.span()).unwrap_or(start);
                let span = start.to(end);
                Some(if is_break {
                    Expr::Break { value, span }
                } else {
                    Expr::Return { value, span }
                })
            }
            TokenKind::KwContinue => {
                let span = self.bump().span;
                Some(Expr::Continue { span })
            }
            TokenKind::Int { value, long } => {
                let tok = self.bump();
                Some(Expr::Int {
                    value,
                    long,
                    spelling: tok.spelling,
                    span: tok.span,
                })
            }
            TokenKind::Float { value, single } => {
                let tok = self.bump();
                Some(Expr::Float {
                    value,
                    single,
                    spelling: tok.spelling,
                    span: tok.span,
                })
            }
            TokenKind::KwTrue => {
                let tok = self.bump();
                Some(Expr::Bool {
                    value: true,
                    span: tok.span,
                })
            }
            TokenKind::KwFalse => {
                let tok = self.bump();
                Some(Expr::Bool {
                    value: false,
                    span: tok.span,
                })
            }
            TokenKind::Char(value) => {
                let tok = self.bump();
                Some(Expr::Char {
                    value,
                    spelling: tok.spelling,
                    span: tok.span,
                })
            }
            TokenKind::Str(parts) => {
                let tok = self.bump();
                let parts = self.parse_str_parts(parts);
                Some(Expr::Str {
                    parts,
                    span: tok.span,
                })
            }
            TokenKind::Ident(_) => {
                // [actor-self-send] The old self-send spelling. `self.k(…)`
                // was the first-pass form for a matter of hours; it is a plain
                // parse error now, naming the selector that replaced it (user
                // decision 2026-09-15). No transitional accept — nothing
                // outside this repository writes Salvo.
                if self.at_word(SELF_SELECTOR) && matches!(self.peek_at(1).kind, TokenKind::Dot) {
                    let span = self.peek().span;
                    self.error(messages::actor_self_send_self_dot_call(), span);
                    self.bump();
                    return Some(Expr::Error { span });
                }
                // The asynchronous forms are **contextual**: each is
                // recognised from its word plus what follows, so `spawn`,
                // `replyto` and `waitfor` all stay usable as ordinary names.
                // [effect-eff-handle] `eff[a, b]` — **merge**: combine already-bound
                // handle values into one. Contextual (`eff` before `[`), like
                // the type former; the operands are value expressions, and
                // `eff[*]` is every handle in scope.
                if self.at_word(EFF_WORD) && matches!(self.peek_at(1).kind, TokenKind::LBracket) {
                    return self.parse_eff_merge();
                }
                // [actor-spawn-expr] `spawn H(...)` — a *name* follows.
                if self.at_word("spawn") && matches!(self.peek_at(1).kind, TokenKind::Ident(_)) {
                    return self.parse_spawn();
                }
                // [actor-replyto] `replyto k(...)` / `replyto! k(...)`.
                if self.at_word("replyto")
                    && (matches!(self.peek_at(1).kind, TokenKind::Ident(_) | TokenKind::Path { .. })
                        || (matches!(self.peek_at(1).kind, TokenKind::Bang)
                            && matches!(self.peek_at(2).kind, TokenKind::Ident(_) | TokenKind::Path { .. })))
                {
                    return self.parse_replyto();
                }
                // [actor-waitfor] [waitfor-infer] `waitfor out { … }`, or
                // `waitfor out: Reply<T> { … }` with the type written, or the
                // terminal `waitfor out ...` [expr-terminal-scope]. A name
                // followed by a `:`, a `{` or a `...` is the tell, and none can
                // be a call of a fn named `waitfor`: an argument list opens
                // with `(`.
                if self.at_word("waitfor")
                    && matches!(self.peek_at(1).kind, TokenKind::Ident(_))
                    && matches!(
                        self.peek_at(2).kind,
                        TokenKind::Colon | TokenKind::LBrace | TokenKind::Ellipsis
                    )
                {
                    return self.parse_waitfor();
                }
                self.parse_ident_expr()
            }
            // [path-slash] `seq/map`, `errors/Cancelled`: a name through its
            // module.
            TokenKind::Path { .. } => self.parse_path_expr(),
            // [path-slash] `/cmp`, `/Person.cmp`: a name of this module's own
            // top level, where an operand starts.
            TokenKind::Slash => self.parse_own_expr(),
            TokenKind::LParen => {
                // [struct-lit-condition] As in call arguments.
                let saved = std::mem::replace(&mut self.no_struct, false);
                let e = self.parse_paren_expr();
                self.no_struct = saved;
                e
            }
            TokenKind::LBrace => self.parse_brace_expr(),
            TokenKind::KwIf => self.parse_if(),
            TokenKind::KwWhen => self.parse_when(),
            TokenKind::KwWhile => self.parse_while(),
            // [loop-do] Where a value goes, a `do` loop is refused: it has
            // none. It is read through, so what follows parses as usual.
            TokenKind::KwDo => {
                let span = self.peek().span;
                self.error(messages::loop_do_value(), span);
                let _ = self.parse_do();
                None
            }
            TokenKind::KwFor => self.parse_for(),
            TokenKind::KwTry => self.parse_try(),
            _ => {
                let found = self.kind().describe();
                let span = self.peek().span;
                self.error(messages::syntax_expected_expression(&found), span);
                None
            }
        }
    }

    /// [path-slash] A module path as an operand: `seq/map` is the function
    /// `map` of the module `seq` (the `map@seq` selector), `errors/Cancelled`
    /// a type through its module, a struct literal when braces follow it. A
    /// path after a `.` is a division written without spaces.
    fn parse_path_expr(&mut self) -> Option<Expr> {
        let tok = self.peek().clone();
        if self.pos > 0
            && matches!(self.tokens[self.pos - 1].kind, TokenKind::Dot)
            && self.tokens[self.pos - 1].span.end == tok.span.start
        {
            let text = match &tok.kind {
                TokenKind::Path { segments, .. } => segments.join("/"),
                _ => String::new(),
            };
            self.error(messages::path_slash_after_dot(&text), tok.span);
        }
        let upper_last = matches!(&tok.kind, TokenKind::Path { segments, trailing: false }
            if segments.last().is_some_and(|l| l.starts_with(|c: char| c.is_uppercase())));
        if upper_last && !self.no_struct {
            let snap = self.snapshot();
            if let Some(ty) = self.parse_type_atom() {
                let shorthand = matches!(self.peek_at(1).kind, TokenKind::Ident(_))
                    && matches!(self.peek_at(2).kind, TokenKind::Comma | TokenKind::RBrace);
                let braced = self.at(&TokenKind::LBrace)
                    && self.same_line()
                    && (self.brace_is_struct_lit() || shorthand || matches!(self.peek_at(1).kind, TokenKind::RBrace));
                if braced {
                    return self.parse_struct_lit_body(Some(ty));
                }
            }
            self.rollback(snap);
        }
        if matches!(&tok.kind, TokenKind::Path { trailing: true, .. }) {
            // Reported by `path_name_parts`; the operand stays an error node.
            let _ = self.path_name_parts();
            return Some(Expr::Error { span: tok.span });
        }
        let (name, module) = self.path_name_parts()?;
        let span = module.first()?.span.to(name.span);
        Some(Expr::Scoped { base: None, name, module, span })
    }

    /// [path-slash] A leading `/` where an operand starts: `/name` is the
    /// top-level `name` of the file's own module, `/Type.name` its `Type.name`.
    /// Written as the selector `[/]`, which no module is named.
    fn parse_own_expr(&mut self) -> Option<Expr> {
        let slash = self.bump().span;
        let touching = self.peek().span.start == slash.end;
        match self.kind().clone() {
            TokenKind::Ident(_) if touching => {}
            TokenKind::Path { segments, .. } if touching => {
                let span = self.peek().span;
                self.error(messages::path_slash_own_is_one_name(&segments.join("/")), slash.to(span));
                self.bump();
                return Some(Expr::Error { span: slash.to(span) });
            }
            _ => {
                self.error(messages::path_slash_own_no_name(), slash);
                return Some(Expr::Error { span: slash });
            }
        }
        let mut name = self.ident()?;
        while name.name.starts_with(|c: char| c.is_uppercase())
            && self.at(&TokenKind::Dot)
            && self.touches_prev()
            && matches!(self.peek_at(1).kind, TokenKind::Ident(_))
            && self.peek_at(1).span.start == self.peek().span.end
        {
            self.bump();
            let seg = self.ident()?;
            name = Ident { name: format!("{}.{}", name.name, seg.name), span: name.span.to(seg.span) };
        }
        let module = vec![Ident { name: OWN_SELECTOR.to_string(), span: slash }];
        let span = slash.to(name.span);
        Some(Expr::Scoped { base: None, name, module, span })
    }

    /// An identifier — possibly the start of a struct literal
    /// (`Person { ... }`, `Mut Person { ... }`, `Pair<Int, Str> { ... }`).
    fn parse_ident_expr(&mut self) -> Option<Expr> {
        // [literal-qualified] `Method."GET"`.
        if self.at_qualified_literal() {
            let qualifier = self.ident()?;
            self.bump(); // .
            let Some(Type::Literal { value, span }) = self.parse_type_literal() else { return None };
            return Some(Expr::QualifiedLiteral { span: qualifier.span.to(span), qualifier, value });
        }
        if !self.no_struct {
            // [fn-type-named] A capitalized type in call position names a
            // type-fn: `Mut List(1, 2, 3)`, `List(…)`, `Heap List(…)`,
            // `Ok(x)`. Parse the type *name* (stopping before `(`) first; if
            // a `(` follows it is the call's argument list (Q1 — a
            // capitalized callee is a type-fn lookup). Otherwise roll back to
            // the struct-literal / bare-ident handling below.
            if self.at_type_name() {
                let snap = self.snapshot();
                if let Some(ty) = self.parse_type_call_name() {
                    // A `(` here is the call's argument list — UNLESS a `{`
                    // follows the parens, in which case this was a struct
                    // literal with value-args (`Ranked<T>(?cmp) { … }`), or
                    // the parens hold value-args (`?`-binders / identities)
                    // rather than call arguments. Both roll back to the
                    // struct-literal / value-args handling below.
                    if self.at(&TokenKind::LParen) && self.same_line() {
                        if let Some((args, named, end)) = self.parse_call_args() {
                            if !(self.at(&TokenKind::LBrace) && self.same_line()) {
                                let type_args = match &ty {
                                    Type::Named { base, .. } => base.args.clone(),
                                    _ => Vec::new(),
                                };
                                let callee = Expr::Ident(Ident { name: type_fn_flat_key(&ty), span: ty.span() });
                                return Some(Expr::Call {
                                    callee: Box::new(callee),
                                    type_callee: TypeCallee::of_type(&ty),
                                    type_args,
                                    args,
                                    named,
                                    span: ty.span().to(end),
                                });
                            }
                        }
                    }
                }
                self.rollback(snap);
            }
            let snap = self.snapshot();
            if let Some(ty) = self.parse_type_atom() {
                // With a type name in front, `{}` is a fieldless struct
                // literal (`Finished {}`); a bare `{}` is an empty block
                // [expr-block].
                // [struct-lit-shorthand] `Name { x, y }`: with a type name in
                // front, a bare field name is `x: x`.
                let shorthand = matches!(self.peek_at(1).kind, TokenKind::Ident(_))
                    && matches!(self.peek_at(2).kind, TokenKind::Comma | TokenKind::RBrace);
                let braced_body = self.at(&TokenKind::LBrace)
                    && self.same_line()
                    && (self.brace_is_struct_lit()
                        || shorthand
                        || matches!(self.peek_at(1).kind, TokenKind::RBrace));
                if braced_body {
                    let is_plain_ident = matches!(
                        &ty,
                        Type::Named { qualifiers, base } if qualifiers.is_empty() && base.args.is_empty()
                    );
                    // Only treat it as a struct literal if the name looks
                    // like a type (uppercase), or it is qualified/generic.
                    let looks_like_type = match &ty {
                        Type::Named { base, .. } => base
                            .name
                            .name
                            .chars()
                            .next()
                            .is_some_and(|c| c.is_uppercase()),
                        _ => false,
                    };
                    let _ = is_plain_ident;
                    if looks_like_type {
                        return self.parse_struct_lit_body(Some(ty));
                    }
                }
            }
            self.rollback(snap);
        }
        // [union-tag-apply] `Result.Ok 3`: a tag qualified with its union, applied
        // to what follows. No space before the dot (`Good .Ok 3` is the tag `Good`
        // over the leading-dot tag `.Ok 3`).
        if self.at_qualified_tag_application() {
            let union = self.ident()?;
            self.bump(); // .
            let last = self.ident()?;
            let tag = Ident { name: format!("{}.{}", union.name, last.name), span: union.span.to(last.span) };
            let payload = self.sub_expr(|p| p.parse_postfix())?;
            let span = tag.span.to(payload.span());
            return Some(Expr::Tag { tag, payload: Box::new(payload), dot: false, span });
        }
        if self.at_tag_application() {
            let tag = self.ident()?;
            let payload = self.sub_expr(|p| p.parse_postfix())?;
            let span = tag.span.to(payload.span());
            return Some(Expr::Tag { tag, payload: Box::new(payload), dot: false, span });
        }
        let ident = self.ident()?;
        Some(Expr::Ident(ident))
    }

    /// [union-tag-apply] Whether the capitalized name at the cursor is a tag
    /// applied to what follows it on the same line: a name, a literal or a
    /// further capitalized name (`Good x`, `Good 3`, `Good Bad x`). A `(`
    /// after the name is a call (`Good(x)`, `Mut List(1)`) and a `{` a
    /// struct literal (`Good P { .. }`), both read before this; a word that
    /// continues an expression (`over`, `by`, `replyto`, `on`) is not a
    /// payload, nor is an operator, so `Timeout - 1` stays a subtraction.
    fn at_tag_application(&self) -> bool {
        self.at_type_name() && self.payload_follows(1)
    }

    /// [union-tag-apply] `Result.Ok 3`, `Number.Int 3`: a capitalized name, a dot,
    /// a capitalized name (no space between), and a payload on the same line.
    fn at_qualified_tag_application(&self) -> bool {
        let (name, dot, last) = (self.peek_at(0), self.peek_at(1), self.peek_at(2));
        self.at_type_name()
            && matches!(dot.kind, TokenKind::Dot)
            && matches!(&last.kind, TokenKind::Ident(n) if n.starts_with(|c: char| c.is_uppercase()))
            && name.span.end == dot.span.start
            && dot.span.end == last.span.start
            && self.payload_follows(3)
    }

    /// [union-tag-apply] `.Ok 3`: a dot and a capitalized name that is a tag
    /// applied to what follows, as [`Parser::at_tag_application`] reads one.
    fn at_dot_tag_application(&self) -> bool {
        matches!(self.kind(), TokenKind::Dot)
            && matches!(&self.peek_at(1).kind, TokenKind::Ident(n) if n.starts_with(|c: char| c.is_uppercase()))
            && self.peek_at(0).span.end == self.peek_at(1).span.start
            && self.payload_follows(2)
    }

    /// Whether the token `at` ahead of the cursor begins the payload of a tag
    /// applied on this line.
    fn payload_follows(&self, at: usize) -> bool {
        let next = self.peek_at(at);
        if next.newline_before {
            return false;
        }
        match &next.kind {
            // A run of capitalized names before `(` or `<` is a type-named
            // call's (`Mut Map(..)`), even where its arguments fail to parse.
            TokenKind::Ident(w) if w.starts_with(|c: char| c.is_uppercase()) => {
                !matches!(self.peek_at(at + 1).kind, TokenKind::LParen | TokenKind::Lt | TokenKind::At)
            }
            TokenKind::Ident(w) => !matches!(w.as_str(), OVER_WORD | BY_WORD | "replyto" | "on"),
            // [union-tag-apply] A further tag written with its dot (`.Ok .Err x`).
            // A dot with no space before it belongs to the name before it (`Result.Ok`).
            TokenKind::Dot => {
                matches!(&self.peek_at(at + 1).kind, TokenKind::Ident(w) if w.starts_with(|c: char| c.is_uppercase()))
                    && next.span.end == self.peek_at(at + 1).span.start
                    && self.peek_at(at - 1).span.end != next.span.start
            }
            TokenKind::Int { .. }
            | TokenKind::Float { .. }
            | TokenKind::Str(_)
            | TokenKind::Char(_)
            | TokenKind::KwTrue
            | TokenKind::KwFalse => true,
            _ => false,
        }
    }

    /// Lookahead: does the `{` ahead open a struct literal body
    /// (`}`, `ident:`, or `...`) rather than a block?
    fn brace_is_struct_lit(&self) -> bool {
        debug_assert!(self.at(&TokenKind::LBrace));
        match &self.peek_at(1).kind {
            // A bare `{}` is not a struct literal (a fieldless struct is
            // written with its name, `Finished {}`): it is an empty block
            // [expr-block].
            TokenKind::RBrace => false,
            TokenKind::Ellipsis => true,
            // [comptime-access] `{ [field]: … }` and `{ inline for … }` open a
            // struct literal only inside a compfn; elsewhere the brace is a
            // block [expr-block], and outside a compfn its `[` line fails as
            // a statement would.
            TokenKind::LBracket => {
                self.in_compfn
                    // [comptime-list-for] `{ [...for … }` fills a literal; a
                    // plain `{ [for … }` opens a block of statements.
                    && ((matches!(self.peek_at(2).kind, TokenKind::Ellipsis) && matches!(self.peek_at(3).kind, TokenKind::KwFor))
                        || (matches!(self.peek_at(2).kind, TokenKind::Ident(_))
                            && matches!(self.peek_at(3).kind, TokenKind::RBracket)
                            && matches!(self.peek_at(4).kind, TokenKind::Colon)))
            }
            TokenKind::Ident(_) => matches!(self.peek_at(2).kind, TokenKind::Colon),
            // [comptime-fields] `type` is a field name a struct may declare
            // (`parse_field_decl`'s carve-out for `std.core.comptime`'s
            // `Field.type`), so `{ type: … }` must be recognised as a struct
            // literal even when `type:` is its *first* field — the ordinary
            // `Ident(_)` arm above never matches `KwType`, so without this
            // a literal spelled `P { type: 1 }` fell through to `_ => false`
            // and was misread as "neither a struct literal nor a lambda"
            // (2026-10-19).
            TokenKind::KwType => matches!(self.peek_at(2).kind, TokenKind::Colon),
            _ => false,
        }
    }

    /// Parses `{ field: expr, ...spread, field: expr }` given an optional
    /// preceding type.
    fn parse_struct_lit_body(&mut self, ty: Option<Type>) -> Option<Expr> {
        let start = ty
            .as_ref()
            .map(|t| t.span())
            .unwrap_or_else(|| self.peek().span);
        self.expect(&TokenKind::LBrace)?;
        self.group_depth += 1;
        let fields = self.parse_struct_lit_entries();
        self.group_depth -= 1;
        let fields = fields?;
        let end = self.expect(&TokenKind::RBrace)?.span;
        Some(Expr::StructLit {
            ty,
            fields,
            span: start.to(end),
        })
    }

    /// The entries of a struct literal up to its closing brace: `name: expr`,
    /// `...spread`, and inside a compfn `[field]: expr` and `inline for field in
    /// T.fields { entries }` [comptime-access] [comptime-inline].
    fn parse_struct_lit_entries(&mut self) -> Option<Vec<StructLitField>> {
        let mut fields = Vec::new();
        while !self.at(&TokenKind::RBrace) && !self.at_eof() {
            if self.at(&TokenKind::Ellipsis) {
                let spread_start = self.bump().span;
                let value = self.parse_expr()?;
                let span = spread_start.to(value.span());
                fields.push(StructLitField {
                    kind: StructLitFieldKind::Spread(value),
                    span,
                });
            } else if self.at_list_for() {
                let start = self.bump().span;
                self.require_compfn(start, "a `[...for …]` head");
                self.eat_list_spread(start);
                self.bump();
                let binder = self.ident_value("binder")?;
                self.expect(&TokenKind::KwIn)?;
                let seq = self.parse_comp_expr()?;
                self.expect(&TokenKind::RBracket)?;
                self.expect(&TokenKind::LBrace)?;
                let entries = self.parse_struct_lit_entries()?;
                let end = self.expect(&TokenKind::RBrace)?.span;
                fields.push(StructLitField {
                    kind: StructLitFieldKind::InlineFor {
                        binder,
                        seq,
                        entries,
                    },
                    span: start.to(end),
                });
            } else {
                let name = if self.at(&TokenKind::LBracket) {
                    let open = self.bump().span;
                    self.require_compfn(open, "`[field]:`");
                    let binder = self.ident_value("binder")?;
                    let close = self.expect(&TokenKind::RBracket)?.span;
                    Ident {
                        name: format!("[{}]", binder.name),
                        span: open.to(close),
                    }
                } else if self.at(&TokenKind::KwType) && matches!(self.peek_at(1).kind, TokenKind::Colon) {
                    // [comptime-fields] `type` is a keyword, but `Field.type`
                    // (and any struct declaring a field spelled that way,
                    // following the same carve-out `parse_field_decl` makes)
                    // must still be constructible as a struct literal — the
                    // field label and the ordinary `type` item/type-position
                    // keyword never collide, since this only fires with a
                    // `:` immediately after.
                    let span = self.bump().span;
                    Ident { name: "type".to_string(), span }
                } else {
                    self.ident()?
                };
                // [struct-lit-shorthand] `{ x }` is `{ x: x }`, the inverse
                // of destructuring.
                let value = if !name.name.starts_with('[')
                    && matches!(self.kind(), TokenKind::Comma | TokenKind::RBrace)
                {
                    Expr::Ident(name.clone())
                } else {
                    self.expect(&TokenKind::Colon)?;
                    self.parse_expr()?
                };
                let span = name.span.to(value.span());
                fields.push(StructLitField {
                    kind: StructLitFieldKind::Named { name, value },
                    span,
                });
            }
            if self.eat(&TokenKind::Comma).is_none() {
                break;
            }
        }
        Some(fields)
    }

    /// `(expr)` grouping or `(a, b, c)` tuple literal.
    fn parse_paren_expr(&mut self) -> Option<Expr> {
        let start = self.expect(&TokenKind::LParen)?.span;
        self.group_depth += 1;
        let mut elems = Vec::new();
        while !self.at(&TokenKind::RParen) && !self.at_eof() {
            let Some(e) = self.parse_expr() else {
                self.group_depth -= 1;
                return None;
            };
            elems.push(e);
            if self.eat(&TokenKind::Comma).is_none() {
                break;
            }
        }
        self.group_depth -= 1;
        let end = self.expect(&TokenKind::RParen)?.span;
        match elems.len() {
            // [expr-group] A group is the expression, with its parentheses
            // counted on its span. [fn-member-call] `(x.f)` also keeps that
            // it was grouped: as a callee it is the explicit member call.
            1 => Some(match elems.into_iter().next().unwrap() {
                Expr::Field { base, field, span, .. } => Expr::Field { base, field, span: span.grouped(), grouped: true },
                mut e => {
                    e.group();
                    e
                }
            }),
            _ => Some(Expr::Tuple {
                elems,
                span: start.to(end),
            }),
        }
    }

    /// A `{` in expression position: a bare struct literal (`{name: ...,
    /// age: ...}`), or else a block expression [expr-block]. Every other
    /// brace follows something that owns it (a type name, a `->`, a
    /// construct's head), so a `{` that starts an expression or a statement
    /// has these two readings only.
    fn parse_brace_expr(&mut self) -> Option<Expr> {
        if self.brace_is_struct_lit() {
            return self.parse_struct_lit_body(None);
        }
        let body = self.parse_block()?;
        let span = body.span;
        Some(Expr::Block { body, comptime: false, span })
    }

    /// [alias] Whether the `alias` here begins an alias statement: on its
    /// line, a name and `=` (`alias str = parsing.str`) or a brace holding a
    /// name (`alias { str, pos } = parsing`).
    fn alias_follows(&self) -> bool {
        let next = self.peek_at(1);
        if next.newline_before {
            return false;
        }
        match &next.kind {
            TokenKind::Ident(_) => matches!(self.peek_at(2).kind, TokenKind::Eq),
            TokenKind::LBrace => {
                matches!(self.peek_at(2).kind, TokenKind::Ident(_))
                    && matches!(self.peek_at(3).kind, TokenKind::Comma | TokenKind::RBrace | TokenKind::Colon)
            }
            _ => false,
        }
    }

    /// [alias] `alias { str, pos } = parsing`, `alias { str: root } = parsing`
    /// or `alias str = parsing.str`, kept as written (`Stmt::Alias`); the
    /// expansion checks the subject and writes the places in
    /// (`desugar::lower_aliases`).
    fn parse_alias(&mut self) -> Option<Stmt> {
        let start = self.bump().span;
        let (fields, name) = if self.eat(&TokenKind::LBrace).is_some() {
            let mut fields = Vec::new();
            while !self.at(&TokenKind::RBrace) {
                let field = self.ident_value("aliased field")?;
                let name = if self.eat(&TokenKind::Colon).is_some() { self.ident_value("alias")? } else { field.clone() };
                fields.push(AliasField { field, name });
                if self.eat(&TokenKind::Comma).is_none() {
                    break;
                }
            }
            self.expect(&TokenKind::RBrace)?;
            (Some(fields), None)
        } else {
            (None, Some(self.ident_value("alias")?))
        };
        self.expect(&TokenKind::Eq)?;
        let subject = self.sub_expr(|p| p.parse_expr())?;
        let span = start.to(subject.span());
        Some(Stmt::Alias(AliasDecl { subject, fields, name, bound: Vec::new(), span }))
    }

    fn parse_condition(&mut self) -> Option<Expr> {
        let saved = std::mem::replace(&mut self.no_struct, true);
        // [expr-terminal-scope] A condition is a sub-expression: no terminal `...`
        // in it, but the construct's *body* keeps the statement's flag.
        let result = self.sub_expr(|p| p.parse_expr());
        self.no_struct = saved;
        result
    }

    fn parse_if(&mut self) -> Option<Expr> {
        let start = self.expect(&TokenKind::KwIf)?.span;
        let cond = self.parse_condition()?;
        // [expr-terminal-scope] `if cond ...` — the then-body is the rest of the
        // enclosing block. An optional braced `else` is written inline right
        // after the `...`, before that rest; no `elif`, no `else ...`.
        if self.at(&TokenKind::Ellipsis) {
            if !self.allow_terminal || self.group_depth != 0 {
                let span = self.peek().span;
                self.error(messages::expr_terminal_scope_nested_if(), span);
                return None;
            }
            let ellipsis = self.bump().span; // `...`
            let mut else_block = None;
            if self.at(&TokenKind::KwElif) {
                let span = self.peek().span;
                self.error(messages::expr_terminal_scope_terminal_if_elif(), span);
                return None;
            }
            if self.at(&TokenKind::KwElse) {
                self.bump();
                if self.at(&TokenKind::Ellipsis) {
                    let span = self.peek().span;
                    self.error(messages::expr_terminal_scope_terminal_if_else(), span);
                    return None;
                }
                else_block = Some(self.parse_block()?);
            }
            // Now the rest of the enclosing block is the then-body.
            let then_block = self.parse_terminal_rest(ellipsis);
            let end = else_block
                .as_ref()
                .map(|b| b.span)
                .unwrap_or(then_block.span);
            return Some(Expr::If {
                branches: vec![(cond, then_block)],
                else_block,
                span: start.to(end),
            });
        }
        let block = self.parse_block()?;
        let mut branches = vec![(cond, block)];
        let mut else_block = None;
        let mut end = branches.last().unwrap().1.span;
        loop {
            if self.at(&TokenKind::KwElif) {
                self.bump();
                let cond = self.parse_condition()?;
                let block = self.parse_block()?;
                end = block.span;
                branches.push((cond, block));
            } else if self.at(&TokenKind::KwElse) {
                self.bump();
                let block = self.parse_block()?;
                end = block.span;
                else_block = Some(block);
                break;
            } else {
                break;
            }
        }
        Some(Expr::If {
            branches,
            else_block,
            span: start.to(end),
        })
    }

    /// `try { ... }` / `try ...` — the throw delimiter [throw-try]. A braced block,
    /// or a terminal `...` scope [expr-terminal-scope] when `try` is a statement.
    fn parse_try(&mut self) -> Option<Expr> {
        let start = self.expect(&TokenKind::KwTry)?.span;
        if !self.at(&TokenKind::LBrace) && !self.at(&TokenKind::Ellipsis) {
            let span = self.peek().span;
            self.error(messages::throw_try_missing_block(), span);
            return None;
        }
        let (body, _terminal) = self.parse_body("the `try`")?;
        let span = start.to(body.span);
        Some(Expr::Try { body, span })
    }

    /// [actor-spawn-expr] `spawn H(args) with D1(...), addr on POOL` — the
    /// asynchronous binding of a handler. Both clauses are optional: a
    /// handler with no dependencies needs no `use`, and an omitted `on` means
    /// the pool current at the spawn [actor-main-pool] — which in `main` is the
    /// main pool. The mailbox bound is the *handler's* [actor-mailbox].
    ///
    /// No clause takes a `{ ... }` body, so struct-literal speculation stays
    /// on throughout: a constructor argument may be a struct literal like
    /// any other argument.
    fn parse_spawn(&mut self) -> Option<Expr> {
        let start = self.bump().span; // `spawn`
        let handler = self.parse_expr()?;
        let with_items = self.parse_with_clause()?;
        let mut end = handler.span();
        let mut pool = None;
        if self.at_word("on") && self.same_line() {
            self.bump();
            let expr = self.parse_expr()?;
            end = expr.span();
            pool = Some(Box::new(expr));
        } else if let Some(last) = with_items.last() {
            end = last.span();
        }
        // [actor-group] `in GROUP`: join the spawned actor to an actor group.
        // After `on`, since a placement reads before a membership; a real
        // keyword (`for x in xs`), so no contextual guard is needed.
        let mut join = None;
        if self.at(&TokenKind::KwIn) && self.same_line() {
            self.bump();
            let expr = self.parse_expr()?;
            end = expr.span();
            join = Some(Box::new(expr));
        }
        Some(Expr::Spawn {
            handler: Box::new(handler),
            with_items,
            pool,
            join,
            span: start.to(end),
        })
    }

    /// [effect-eff-handle] `use H(args) [with …] [on POOL]` as an **expression**:
    /// the `use` keyword is already consumed; `start` is its span. Registers
    /// the handler and yields its handle. The `on POOL` form is the sugar for
    /// a `spawn` bound as an addr (`Sugar::UseOn`, lowered before resolution),
    /// so the checker/IR handle it as they do for the statement.
    /// [effect-eff-handle] `eff[a, b]` / `eff[*]` — the merge constructor in value
    /// position: `eff` then `[`, with value operands (or a lone `*` for every
    /// in-scope handle). Distinct from the type former by context (this is
    /// `parse_primary`).
    fn parse_eff_merge(&mut self) -> Option<Expr> {
        let start = self.bump().span; // `eff`
        self.expect(&TokenKind::LBracket)?;
        self.group_depth += 1;
        // `eff[*]`: every handle in scope.
        if self.at(&TokenKind::Star) {
            self.bump();
            self.group_depth -= 1;
            let end = self.expect(&TokenKind::RBracket)?.span;
            return Some(Expr::Merge { items: Vec::new(), all: true, span: start.to(end) });
        }
        let mut items: Vec<Expr> = Vec::new();
        while !self.at(&TokenKind::RBracket) && !self.at_eof() {
            match self.parse_expr() {
                Some(e) => items.push(e),
                None => {
                    self.group_depth -= 1;
                    return None;
                }
            }
            if self.eat(&TokenKind::Comma).is_none() {
                break;
            }
        }
        self.group_depth -= 1;
        let end = self.expect(&TokenKind::RBracket)?.span;
        Some(Expr::Merge { items, all: false, span: start.to(end) })
    }

    fn parse_use_expr(&mut self, start: Span) -> Option<Expr> {
        let handler = self.parse_expr()?;
        let with_items = self.parse_with_clause()?;
        // [actor-use-addr] `use H(args) on POOL` — the sugar, as written
        // [syntax-lowered]: a `spawn` handler bound as an addr, exactly as the
        // statement form does, so one code path serves both. The clause
        // belongs to the spawn (the instance is the child's).
        if self.at_word("on") && self.same_line() {
            self.bump();
            let pool = self.parse_expr()?;
            let span = start.to(pool.span());
            let spawn_span = handler.span().to(pool.span());
            let handler = Expr::Sugar(Box::new(Sugar::UseOn { handler, with_items, pool, span: spawn_span }));
            return Some(Expr::Use {
                handler: Box::new(handler),
                with_items: Vec::new(),
                span,
            });
        }
        let end = with_items.last().map(|i| i.span()).unwrap_or_else(|| handler.span());
        Some(Expr::Use {
            handler: Box::new(handler),
            with_items,
            span: start.to(end),
        })
    }

    /// [effect-with-clause] The `with` clause of a `use` or `spawn`: the dependency
    /// instances to supply instead of the scope's resolution
    /// ([actor-spawn-inherit]), as a comma-separated list of handler constructions
    /// and `Eff` values — the parser keeps both as expressions, as the
    /// `use` *statement* does, and the checker tells them apart.
    ///
    /// Same line as its binding form, like the `on` clause: without the
    /// guard a bare spawn followed by a `use` *statement* swallowed the next
    /// line as its clause (the defect that retired the clause's original
    /// `use` spelling — 2026-09-19, and the reason the word is now `with`,
    /// user decision 2026-09-20). `with` is a keyword already — the
    /// qualifier-compatibility clause uses it (`qualifier Q for T with A`) —
    /// and the two positions cannot be confused: one follows a qualifier's
    /// `for` type, the other a `use`/`spawn` handler expression.
    fn parse_with_clause(&mut self) -> Option<Vec<Expr>> {
        let mut items = Vec::new();
        if self.at(&TokenKind::KwWith) && self.same_line() {
            self.bump();
            loop {
                items.push(self.parse_expr()?);
                if self.eat(&TokenKind::Comma).is_none() {
                    break;
                }
            }
        }
        Some(items)
    }

    /// [expr-replyto-flat] Whether a `replyto` word at the current position is
    /// the flattened reply operator: `replyto k(…)` or `replyto! k(…)` — a
    /// member name (or `!` then a name) follows. The same lookahead the
    /// primary-position mint uses, so a variable or call named `replyto` is
    /// untouched.
    fn replyto_follows(&self) -> bool {
        matches!(self.peek_at(1).kind, TokenKind::Ident(_))
            || (matches!(self.peek_at(1).kind, TokenKind::Bang)
                && matches!(self.peek_at(2).kind, TokenKind::Ident(_)))
    }

    /// [expr-replyto-flat] Append a flattened `replyto k(…)` to the preceding
    /// call, filling its final `Reply<T>` argument (user decision 2026-10-20).
    /// `send(a, b) replyto k(c)` is exactly `send(a, b, replyto k(c))`: the
    /// minted continuation becomes the call's last positional argument, so no
    /// checker or backend rule knows the flattened spelling exists. The base
    /// must be a call — a `replyto` after anything else has no argument slot
    /// to fill, which is an error naming the shape.
    ///
    /// A **chain** nests rightward: `a() replyto b() replyto c()` is
    /// `a(replyto b(replyto c()))` — each further `replyto` fills the previous
    /// mint's own reply slot, not the outer call's (user decision 2026-10-20).
    /// `parse_replyto_chain` builds that nested mint; this only appends it.
    /// Kept as written (`Sugar::TrailingReply`) [syntax-lowered]; the
    /// appending is the sugar lowering's.
    fn append_replyto(&mut self, base: Expr) -> Option<Expr> {
        let reply = self.parse_replyto_chain()?;
        // A call, or a mint (nesting a chain: the previous mint's own
        // `Reply<T>` slot is filled by this one), or one of these with a
        // trailing `replyto` of its own, in parentheses.
        fn fills(e: &Expr) -> bool {
            match e {
                Expr::Call { .. } | Expr::ReplyTo { .. } => true,
                Expr::Sugar(s) => matches!(&**s, Sugar::TrailingReply { base, .. } if fills(base)),
                _ => false,
            }
        }
        if !fills(&base) {
            self.error(messages::actor_replyto_not_after_call(), base.span().to(reply.span()));
            // Recover with the base unchanged; the reply is dropped.
            return Some(base);
        }
        let span = base.span().to(reply.span());
        Some(Expr::Sugar(Box::new(Sugar::TrailingReply { base, reply, span })))
    }

    /// [expr-replyto-flat] One mint, with any further trailing `replyto`
    /// nested into *its* captures (right-associative). A trailing `replyto`
    /// may be same-line or begin a continuation line (bracketing left like the
    /// other flattening operators); either way it fills the mint it follows.
    fn parse_replyto_chain(&mut self) -> Option<Expr> {
        let reply = self.parse_replyto()?;
        // Another `replyto` after this mint — same line, or a newline-leading
        // one outside brackets — fills this mint's own `Reply<T>` slot.
        let follows = (self.same_line()
            || (self.group_depth == 0 && !self.elvis_no_wrap))
            && self.at_word("replyto")
            && self.replyto_follows();
        if follows {
            return self.append_replyto(reply);
        }
        Some(reply)
    }

    /// [actor-replyto] `replyto k(captures)` — mint a parked one-shot
    /// continuation targeting member `k` of the enclosing handler, yielding
    /// its linear `Reply<T>`. `replyto! k(captures)` is the gated mint: the
    /// actor serves nothing else until the answer arrives.
    ///
    /// [task-pool-inherit] A trailing `on POOL` names where the continuation
    /// runs, and is optional: omitted, it runs on the pool current at the
    /// mint. Same line as the mint, so a following statement that happens to
    /// call a function named `on` cannot be swallowed.
    fn parse_replyto(&mut self) -> Option<Expr> {
        let start = self.bump().span; // `replyto`
        if self.at(&TokenKind::Bang) {
            self.name_suffix_touch();
        }
        let gated = self.eat(&TokenKind::Bang).is_some();
        // [path-slash] `replyto net/k(…)`: the module before the member.
        let (member, path_module) = if self.at_path() {
            let (member, module) = self.path_name_parts()?;
            (member, Some(module))
        } else {
            let first = self.ident()?;
            // [handler-member-ns] `replyto Ask.arrived(…)`: a method written in
            // an effect's namespace, named as its head is written.
            if first.name.starts_with(|c: char| c.is_uppercase())
                && self.at(&TokenKind::Dot)
                && self.same_line()
                && matches!(self.peek_at(1).kind, TokenKind::Ident(_))
            {
                self.bump();
                let base = self.ident()?;
                (Ident { name: format!("{}.{}", first.name, base.name), span: first.span.to(base.span) }, None)
            } else {
                (first, None)
            }
        };
        // [task-mint] [fn-overload-at] `replyto k@module(…)`: the module whose
        // `send fn` is meant. A mint names a function, so only a module
        // selector applies.
        let mut module = path_module;
        if module.is_none() && self.at(&TokenKind::At) && self.same_line() {
            let at = self.bump().span;
            let first = self.ident()?;
            let misplaced = first.name.chars().next().is_some_and(|c| c.is_uppercase()) || first.name == SELF_SELECTOR;
            if misplaced {
                self.error(messages::actor_replyto_selector(), at.to(first.span));
            }
            let mut path = vec![first];
            while self.at(&TokenKind::Dot) && self.same_line() {
                self.bump();
                path.push(self.ident()?);
            }
            // One mistake, one diagnostic: a refused selector selects nothing.
            if !misplaced {
                module = Some(path);
            }
        }
        // The parentheses are part of the form even when there is nothing to
        // capture — `replyto k()` reads as the continuation it is.
        if !self.at(&TokenKind::LParen) {
            let span = self.peek().span;
            self.error(messages::actor_replyto_missing_member(), span);
            return None;
        }
        let (captures, named, end) = self.parse_call_args()?;
        if let Some(first) = named.first() {
            self.error(messages::actor_replyto_named_captures(), first.span);
        }
        // [task-pool-inherit] The optional placement clause.
        let mut end = end;
        let mut pool = None;
        if self.at_word("on") && self.same_line() {
            self.bump();
            let expr = self.parse_expr()?;
            end = expr.span();
            pool = Some(Box::new(expr));
        }
        Some(Expr::ReplyTo {
            member,
            module,
            captures,
            gated,
            pool,
            span: start.to(end),
        })
    }

    /// [actor-waitfor] `waitfor out: Reply<T> { ... }` — `main`'s bridge
    /// into the asynchronous world. The binder's type is written out, since
    /// nothing else in the block says what answer is being waited for.
    fn parse_waitfor(&mut self) -> Option<Expr> {
        let start = self.bump().span; // `waitfor`
        let binding = self.ident()?;
        // [waitfor-infer] The type is optional: `waitfor out { p.total(out) }`
        // reads it off the send the block makes (user decision 2026-09-21).
        let ty = if self.eat(&TokenKind::Colon).is_some() {
            Some(self.parse_type()?)
        } else {
            None
        };
        if !self.at(&TokenKind::LBrace) && !self.at(&TokenKind::Ellipsis) {
            let span = self.peek().span;
            self.error(messages::actor_waitfor_shape(), span);
            return None;
        }
        let (body, _terminal) = self.parse_body("the `waitfor`")?;
        let span = start.to(body.span);
        Some(Expr::WaitFor {
            binding,
            ty,
            body,
            span,
        })
    }

    fn parse_when(&mut self) -> Option<Expr> {
        let start = self.expect(&TokenKind::KwWhen)?.span;
        // [when-condition] `when {` is the subject-less form: a subject is
        // always a plain variable, so a brace here cannot be one.
        if self.at(&TokenKind::LBrace) {
            return self.parse_when_cond(start);
        }
        // [when-bind] `when name = subject { … }`: a fresh local bound to the
        // subject, scoped to the `when`. Recognized by an identifier followed
        // by a single `=` (not `==`, which is a comparison in the subject).
        let binding = if matches!(self.kind(), TokenKind::Ident(_))
            && matches!(self.peek_at(1).kind, TokenKind::Eq)
        {
            let name = self.ident()?;
            self.expect(&TokenKind::Eq)?;
            Some(name)
        } else {
            None
        };
        let subject = self.parse_condition()?;
        self.expect(&TokenKind::LBrace)?;
        let mut branches = Vec::new();
        while !self.at(&TokenKind::RBrace) && !self.at_eof() {
            // [when-union-subject] A subject `when` is exhaustive over the
            // union's arms, so it has no default branch. Name the two forms
            // rather than reporting a missing `is`.
            if self.at(&TokenKind::KwElse) {
                let span = self.bump().span;
                self.error(messages::when_union_subject_else(), span);
                self.parse_block()?;
                continue;
            }
            let head_span = self.expect(&TokenKind::KwIs)?.span;
            // [when-union-head] `is A | B { … }`: one arm for every
            // alternative (user decision 2026-10-30, option 1a), as `x is A
            // | B` is in a condition [is-union]: no binding.
            let (mut or, binding, _, head) = self.parse_is_head(false)?;
            let check = or.remove(0);
            if !or.is_empty() {
                if let Some(b) = &binding {
                    let all: Vec<&[TypeRef]> = std::iter::once(check.as_slice()).chain(or.iter().map(Vec::as_slice)).collect();
                    if !are_literals_of_one_base(&all) {
                        self.error(messages::is_union_binding(), b.span);
                    }
                }
            }
            let body = self.parse_block()?;
            let span = head_span.to(body.span);
            branches.push(WhenBranch {
                check,
                or,
                hole: None,
                binding,
                head,
                body,
                span,
            });
        }
        let end = self.expect(&TokenKind::RBrace)?.span;
        Some(Expr::When {
            binding,
            subject: Box::new(subject),
            branches,
            origin: None,
            span: start.to(end),
        })
    }

    /// [when-condition] The subject-less `when`: bare boolean branch heads
    /// followed by blocks, closed by a mandatory `else`. `when` is always
    /// exhaustive — with no subject there are no arms to be exhaustive
    /// over, so the `else` is what supplies it.
    fn parse_when_cond(&mut self, start: Span) -> Option<Expr> {
        self.expect(&TokenKind::LBrace)?;
        let mut branches: Vec<(Expr, Block)> = Vec::new();
        let mut else_block: Option<Block> = None;
        while !self.at(&TokenKind::RBrace) && !self.at_eof() {
            if self.at(&TokenKind::KwElse) {
                let else_span = self.bump().span;
                let block = self.parse_block()?;
                if !self.at(&TokenKind::RBrace) && !self.at_eof() {
                    self.error(messages::when_condition_else_not_last(), else_span);
                }
                else_block = Some(block);
                continue;
            }
            let cond = self.parse_condition()?;
            let block = self.parse_block()?;
            branches.push((cond, block));
        }
        let end = self.expect(&TokenKind::RBrace)?.span;
        let span = start.to(end);
        let Some(else_block) = else_block else {
            self.error(messages::when_condition_missing_else(), span);
            return Some(Expr::Error { span });
        };
        if branches.is_empty() {
            self.error(messages::when_condition_only_else(), span);
            return Some(Expr::Error { span });
        }
        Some(Expr::WhenCond {
            branches,
            else_block,
            span,
        })
    }

    fn parse_while(&mut self) -> Option<Expr> {
        let start = self.expect(&TokenKind::KwWhile)?.span;
        let cond = self.parse_condition()?;
        let (body, terminal) = self.parse_body("the loop")?;
        let mut end = body.span;
        // [expr-terminal-scope] A terminal loop body is the rest of the block, so
        // nothing — not even an `else` — can follow it.
        let else_block = if !terminal && self.at(&TokenKind::KwElse) {
            self.bump();
            let b = self.parse_block()?;
            end = b.span;
            Some(b)
        } else {
            None
        };
        Some(Expr::While {
            cond: Box::new(cond),
            body,
            else_block,
            span: start.to(end),
        })
    }

    /// [loop-do] `do { … } while cond`, or `do ... while cond` with the rest
    /// of the enclosing block as the body [expr-terminal-scope]. The `while`
    /// is written on the line of the body's `}` (of the `...`), since a
    /// `while` that starts a line is a loop of its own. A statement only:
    /// the caller is `parse_stmt`.
    fn parse_do(&mut self) -> Option<Expr> {
        let start = self.expect(&TokenKind::KwDo)?.span;
        if self.at(&TokenKind::Ellipsis) {
            if !self.allow_terminal || self.group_depth != 0 {
                let span = self.peek().span;
                self.error(messages::expr_terminal_scope_nested_body("the loop"), span);
                return None;
            }
            let ellipsis = self.bump().span;
            let cond = self.parse_do_condition(start)?;
            self.refuse_do_else();
            let body = self.parse_terminal_rest(ellipsis);
            let span = start.to(cond.span()).to(body.span);
            return Some(Expr::DoWhile { body, cond: Box::new(cond), span });
        }
        let body = self.parse_block()?;
        let cond = self.parse_do_condition(start)?;
        self.refuse_do_else();
        let span = start.to(cond.span());
        Some(Expr::DoWhile { body, cond: Box::new(cond), span })
    }

    /// [loop-do] The `while cond` after a `do`'s body, on its line.
    fn parse_do_condition(&mut self, start: Span) -> Option<Expr> {
        if !self.at(&TokenKind::KwWhile) || self.peek().newline_before {
            self.error(messages::loop_do_missing_while(), start);
            return None;
        }
        self.bump();
        self.parse_condition()
    }

    /// [loop-do] A `do` loop has no `else`: its body always runs. The block
    /// is read, so what follows parses as usual.
    fn refuse_do_else(&mut self) {
        if self.at(&TokenKind::KwElse) && !self.peek().newline_before {
            let span = self.bump().span;
            self.error(messages::loop_do_else(), span);
            if self.at(&TokenKind::LBrace) {
                let _ = self.parse_block();
            }
        }
    }

    fn parse_for(&mut self) -> Option<Expr> {
        let start = self.expect(&TokenKind::KwFor)?.span;
        let pattern = self.parse_pattern()?;
        self.expect(&TokenKind::KwIn)?;
        let iterable = self.parse_condition()?;
        let (body, terminal) = self.parse_body("the loop")?;
        let mut end = body.span;
        let else_block = if !terminal && self.at(&TokenKind::KwElse) {
            self.bump();
            let b = self.parse_block()?;
            end = b.span;
            Some(b)
        } else {
            None
        };
        Some(Expr::For {
            pattern,
            iterable: Box::new(iterable),
            body,
            else_block,
            span: start.to(end),
        })
    }

    /// Converts lexer string parts into expression parts by parsing each
    /// `${...}` fragment.
    fn parse_str_parts(&mut self, parts: Vec<StrPart>) -> Vec<StrExprPart> {
        parts
            .into_iter()
            .map(|part| match part {
                StrPart::Text { text, spelling } => StrExprPart::Text { text, spelling },
                StrPart::Interp { source, offset } => {
                    let (expr, diags) = parse_interpolated_expr(&source, offset, self.in_compfn);
                    self.diagnostics.extend(diags);
                    StrExprPart::Interp(Box::new(expr))
                }
            })
            .collect()
    }
}


/// [assign-tuple] Whether `e` may be the base of a short form `e.(a, b)`: a
/// place (a name, then fields, tuple elements and subscripts) whose every
/// subscript is a name, a field path or a literal, so the lowering's copy of
/// it per field evaluates nothing twice.
fn short_base_ok(e: &Expr) -> bool {
    fn pure(e: &Expr) -> bool {
        match e {
            Expr::Ident(_) | Expr::Int { .. } | Expr::Char { .. } | Expr::Bool { .. } => true,
            Expr::Str { parts, .. } => parts.iter().all(|p| matches!(p, StrExprPart::Text { .. })),
            Expr::Field { base, .. } | Expr::TupleIndex { base, .. } => pure(base),
            _ => false,
        }
    }
    match e {
        Expr::Ident(_) => true,
        Expr::Field { base, .. } | Expr::TupleIndex { base, .. } => short_base_ok(base),
        Expr::Index { base, index, .. } => short_base_ok(base) && pure(index),
        _ => false,
    }
}

/// Parses a `${...}` fragment as an expression, shifting all spans by
/// `offset` so they point back into the original file.
fn parse_interpolated_expr(source: &str, offset: u32, in_compfn: bool) -> (Expr, Vec<Diagnostic>) {
    let lexed = lexer::lex(source);
    let mut diagnostics = lexed.diagnostics;
    let tokens: Vec<Token> = lexed
        .tokens
        .into_iter()
        .map(|mut t| {
            t.span = Span::new(t.span.start + offset, t.span.end + offset);
            t
        })
        .collect();
    for d in &mut diagnostics {
        d.span = Span::new(d.span.start + offset, d.span.end + offset);
    }
    // Interpolations hold expressions, never declarations, so they carry
    // no docs.
    let mut parser = Parser::new(source, tokens, Vec::new());
    parser.span_base = offset;
    // [comptime-inline] An interpolation inside a compfn body may read
    // `value.[field]` or `field.name` like the body around it.
    parser.in_compfn = in_compfn;
    let expr = parser.parse_expr().unwrap_or(Expr::Error {
        span: Span::new(offset, offset + source.len() as u32),
    });
    if !parser.at_eof() {
        let span = parser.peek().span;
        let found = parser.kind().describe();
        parser.error(messages::syntax_expected_in_interpolation(&found), span);
    }
    diagnostics.extend(parser.into_diagnostics());
    (expr, diagnostics)
}


/// Which flavour of `fn` is being parsed. A modifier is carried on the
/// declaration rather than inferred from the body: [iter-fn] for
/// `yield fn`, [iter-fn] for `iter fn`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum FnFlavor {
    Plain,
    Iter,
    /// [actor-send-fn] `send fn`: an asynchronous member of an actor
    /// protocol — legal only inside an effect or a handler.
    Send,
}

/// [fn-type-named] The flat key an old type-named head registers under, and
/// that the backends' intrinsic arms read (`Mut_List`): the callee's
/// qualifiers in written order, then its owner path, joined with `_` so the
/// key is a valid target-language identifier and cannot collide with a
/// lowercase value fn [name-casing]. Only that registration and those keys
/// read it: matching a call to a head or to a constructor compares the
/// structure ([`TypeCallee`]), where `Foo_Bar` and `Foo Bar` are different.
pub fn flat_key(callee: &TypeCallee) -> String {
    let dot = if callee.dot { "." } else { "" };
    let mut parts: Vec<String> = callee.qualifiers.iter().map(|q| q.name.clone()).collect();
    parts.push(format!("{dot}{}", callee.owner_name()));
    parts.join("_")
}

/// The flat key of a type as a head or a call names it. A type that is not a
/// named type (a group, union, …) is not a valid type-fn name; a later check
/// reports it, so the key only needs to be stable and non-colliding.
pub fn type_fn_flat_key(ty: &Type) -> String {
    match TypeCallee::of_type(ty) {
        Some(c) => flat_key(&c),
        None => "<type-fn>".to_string(),
    }
}

/// [over-fn-value] The function-value form written as a call's argument,
/// positional or named, says so: the one place it may be.
fn mark_over_fn_arg(e: &mut Expr) {
    if let Expr::OverFn { arg, .. } = e {
        *arg = true;
    }
}

/// [over-fn-value] Whether a field read before `over` is a chain of names
/// (`Geo.area`, `x.f`), which may name a function in a namespace.
fn over_fn_chain(e: &Expr) -> bool {
    match e {
        Expr::Ident(_) => e.parens() == 0,
        Expr::Field { base, grouped: false, .. } => e.parens() == 0 && over_fn_chain(base),
        _ => false,
    }
}

/// [call-over] A callee an `over` call may have: a name, a `@`-scoped name
/// (`f@module`, `m@Effect`, `k@self`), or an ungrouped field (a dot call, or
/// a namespaced function, `Geo.area`).
fn over_callee(callee: &Expr) -> bool {
    match callee {
        // [actor-self-send] `k@self(u)` too: no send goes through `over`,
        // which the checker says, knowing it for a send.
        Expr::Ident(_) | Expr::Scoped { .. } | Expr::EffectScoped { .. } | Expr::SelfScoped { .. } => true,
        Expr::Field { grouped: false, .. } => callee.parens() == 0,
        _ => false,
    }
}

/// [is-union] A place: a variable, or a field chain over one.
fn is_place_expr(e: &Expr) -> bool {
    match e {
        Expr::Ident(_) => true,
        Expr::Field { base, .. } => is_place_expr(base),
        _ => false,
    }
}

/// [proj-type] `ty in links` (links innermost first): the projection's
/// `proj` qualifiers in front of `ty`'s own, outermost first, as the chain
/// `Player in squad & list` was always held. A named type takes them
/// as qualifiers; anything else (a group, an optional, a tuple) is
/// qualified as a group.
pub fn wrap_in(ty: Type, links: Vec<TypeRef>) -> Type {
    let end = links.last().map(|l| l.span).unwrap_or(ty.span());
    let mut projs: Vec<TypeRef> = links;
    projs.reverse();
    match ty {
        Type::Named { qualifiers, base } if base.span.parens == 0 => {
            projs.extend(qualifiers);
            Type::Named { qualifiers: projs, base }
        }
        Type::QualifiedGroup { qualifiers, base, span } if span.parens == 0 => {
            projs.extend(qualifiers);
            Type::QualifiedGroup { qualifiers: projs, base, span: span.to(end) }
        }
        other => {
            let span = other.span().ungrouped().to(end);
            Type::QualifiedGroup { qualifiers: projs, base: Box::new(other), span }
        }
    }
}

/// [proj-anywhere] The source parameter of the first `in p` in a
/// type, searching arms, arguments and elements in order.
pub fn first_proj_source(ty: &Type) -> Option<Ident> {
    // [proj-infer] Only a *wholesale* `proj` — on the result itself, an
    // arm, a tuple element — makes a derived return. A `proj` inside a type
    // argument (`List<T in _>`) is a borrow the result *holds*, tracked as a
    // lend, so type arguments are not descended into.
    fn in_ref(r: &TypeRef) -> Option<Ident> {
        if r.name.name == "proj" || r.name.name == "ref" {
            // [proj-root-path] The parameter a path below one is in.
            if let Some(from) = r.from.first() {
                return Some(Ident { name: crate::roots::root_head(&from.name).to_string(), span: from.span });
            }
        }
        None
    }
    match ty {
        Type::Named { qualifiers, base } => qualifiers
            .iter()
            .find_map(in_ref)
            .or_else(|| in_ref(base)),
        Type::QualifiedGroup {
            qualifiers, base, ..
        } => qualifiers
            .iter()
            .find_map(in_ref)
            .or_else(|| first_proj_source(base)),
        Type::Nullable { inner, .. } | Type::Array { elem: inner, .. } => first_proj_source(inner),
        Type::Union { arms, .. } | Type::Tuple { elems: arms, .. } => {
            arms.iter().find_map(first_proj_source)
        }
        _ => None,
    }
}

/// [proj-root-slot] The roots a result's struct types name at the use,
/// `-> Pair<T, U>(xs, ys)`: the bare names in the value-argument blocks of
/// `ty`'s base types (a qualifier's value arguments are values it depends
/// on, `Idx(list)`, not roots). The caller keeps those naming a parameter,
/// which a fn identity (a block's other bare names) never does.
pub fn struct_root_names(ty: &Type) -> Vec<Ident> {
    fn walk(ty: &Type, out: &mut Vec<Ident>) {
        let in_ref = |r: &TypeRef, base: bool, out: &mut Vec<Ident>| {
            for a in r.value_args.iter().filter(|_| base) {
                // [proj-root-slot] A root that may be one of several places
                // (`Two(t | s)`) names each.
                for place in a.one_of_roots().unwrap_or_default() {
                    if !out.iter().any(|o| o.name == place.name.name) {
                        out.push(place.name.clone());
                    }
                }
                if let Type::Named { qualifiers, base } = a {
                    if qualifiers.is_empty() && !base.binder && base.at.is_none() && base.args.is_empty() && base.value_args.is_empty() && !out.iter().any(|o| o.name == base.name.name) {
                        out.push(base.name.clone());
                    }
                }
            }
            for a in &r.args {
                walk(a, out);
            }
        };
        match ty {
            Type::Named { qualifiers, base } => {
                for q in qualifiers {
                    in_ref(q, false, out);
                }
                in_ref(base, true, out);
            }
            Type::QualifiedGroup { qualifiers, base, .. } => {
                for q in qualifiers {
                    in_ref(q, false, out);
                }
                walk(base, out);
            }
            Type::Union { arms, .. } | Type::Tuple { elems: arms, .. } => {
                for a in arms {
                    walk(a, out);
                }
            }
            Type::Nullable { inner, .. } | Type::Array { elem: inner, .. } | Type::Spread { inner, .. } | Type::Marked { inner, .. } => walk(inner, out),
            Type::Literal { .. } | Type::QualifiedLiteral { .. } | Type::Fn { .. } | Type::StructArm { .. } => {}
        }
    }
    let mut out = Vec::new();
    walk(ty, &mut out);
    out
}

/// [proj-infer] The roots written on the *nested* projections of a result
/// type: an `in c` inside a type argument (`List<T in c>`,
/// `List<(T in xs, U in ys)>`), where the value holds a borrow
/// rather than being one. Answers the roots, in order and without repeats,
/// and the span of the first, or `None` when no nested position names one.
pub fn nested_proj_roots(ty: &Type) -> Option<(Vec<Ident>, Span)> {
    fn walk(ty: &Type, inside_arg: bool, out: &mut Vec<Ident>, span: &mut Option<Span>) {
        let in_ref = |r: &TypeRef, out: &mut Vec<Ident>, span: &mut Option<Span>| {
            if inside_arg && (r.name.name == "proj" || r.name.name == "ref") {
                for f in &r.from {
                    if !out.iter().any(|o| o.name == f.name) {
                        out.push(f.clone());
                    }
                    span.get_or_insert(r.span);
                }
            }
            for a in &r.args {
                walk(a, true, out, span);
            }
        };
        match ty {
            Type::Named { qualifiers, base } => {
                for q in qualifiers {
                    in_ref(q, out, span);
                }
                in_ref(base, out, span);
            }
            Type::QualifiedGroup { qualifiers, base, .. } => {
                for q in qualifiers {
                    in_ref(q, out, span);
                }
                walk(base, inside_arg, out, span);
            }
            Type::Union { arms, .. } | Type::Tuple { elems: arms, .. } => {
                for a in arms {
                    walk(a, inside_arg, out, span);
                }
            }
            Type::Nullable { inner, .. } | Type::Array { elem: inner, .. } | Type::Spread { inner, .. } | Type::Marked { inner, .. } => {
                walk(inner, inside_arg, out, span)
            }
            Type::Literal { .. } | Type::QualifiedLiteral { .. } | Type::Fn { .. } | Type::StructArm { .. } => {}
        }
    }
    let mut out = Vec::new();
    let mut span = None;
    walk(ty, false, &mut out, &mut span);
    span.map(|s| (out, s))
}

/// [cmp-carry] How a slot-list entry reads back in a diagnostic: the slot's own
/// name, or the group's.
fn slot_name_span(slot: &SlotDecl) -> (String, Span) {
    match slot {
        SlotDecl::One(s) => (s.name.name.clone(), s.span),
        SlotDecl::Group(g) => (g.name.name.clone(), g.span),
        SlotDecl::Root(r) => (r.name.clone(), r.span),
    }
}

/// [op-compound] The arithmetic operator a compound assignment carries, or
/// `None` for anything else: the four arithmetic operators and `**`
/// (`**=`, user decision 2026-10-30, so the numeric operators are
/// consistent). `%=` is deliberately absent, since a remainder-in-place has
/// no reading a reader would guess.
fn compound_op(kind: &TokenKind) -> Option<BinaryOp> {
    match kind {
        TokenKind::PlusEq => Some(BinaryOp::Add),
        TokenKind::MinusEq => Some(BinaryOp::Sub),
        TokenKind::StarEq => Some(BinaryOp::Mul),
        TokenKind::SlashEq => Some(BinaryOp::Div),
        TokenKind::StarStarEq => Some(BinaryOp::Pow),
        _ => None,
    }
}

/// [expr-terminal-lambda] Fills the single `LambdaBody::Terminal` placeholder in a
/// just-parsed statement with the captured rest-of-block, in place. There is at
/// most one per statement (the parser refuses a second).
fn fill_terminal_lambda(stmt: &mut Stmt, body: Block) {
    use crate::visit_mut::{self, MutVisitor};
    struct Fill {
        body: Option<Block>,
    }
    impl MutVisitor for Fill {
        fn visit_expr(&mut self, e: &mut Expr) {
            // The framework's `walk_expr` descends into children after this
            // returns, so we only act on the placeholder and never recurse
            // (calling `walk_expr` here would re-enter `visit_expr` on `e`).
            if let Expr::Lambda { body: lb, .. } = e {
                if matches!(lb, LambdaBody::Terminal) {
                    if let Some(b) = self.body.take() {
                        *lb = LambdaBody::Block(b);
                    }
                }
            }
        }
    }
    let mut fill = Fill { body: Some(body) };
    visit_mut::walk_stmt(&mut fill, stmt);
}


/// [union-subset-spelling] An arm written inside `Union.( … )`, as the arm of that union written
/// out in full: the tag (or, for an arm without one, the type's name) and a literal take the
/// union's name in front. `None` for an arm that cannot be qualified.
fn qualify_group_arm(arm: Type, union: &Ident, head: Option<&(Vec<Type>, Vec<Type>)>) -> Option<Type> {
    let give = |tag: &mut TypeRef| {
        if let Some((args, roots)) = head {
            tag.args = args.clone();
            tag.value_args = roots.clone();
            tag.union_head = true;
        }
    };
    let prefixed = |id: &Ident| Ident { name: format!("{}.{}", union.name, id.name), span: id.span };
    match arm {
        Type::Named { mut qualifiers, mut base } => {
            // The tag is the first qualifier that is no built-in claim (`Mut A` is the arm `A`).
            let claim = |q: &TypeRef| matches!(q.name.name.as_str(), "Mut" | "once" | "linear" | "proj" | "ref");
            match qualifiers.iter_mut().find(|q| !claim(q)) {
                Some(tag) => {
                    tag.name = prefixed(&tag.name);
                    give(tag);
                }
                None => {
                    base.name = prefixed(&base.name);
                    give(&mut base);
                }
            }
            Some(Type::Named { qualifiers, base })
        }
        Type::Literal { value, span } => Some(Type::QualifiedLiteral { qualifier: union.clone(), value, span }),
        _ => None,
    }
}
