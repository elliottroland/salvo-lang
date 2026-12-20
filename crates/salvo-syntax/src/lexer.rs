//! Hand-written lexer for Salvo source code.

use crate::diag::Diagnostic;
use crate::messages;
use crate::span::Span;
use crate::token::{StrPart, Token, TokenKind};

pub struct LexResult {
    pub tokens: Vec<Token>,
    pub diagnostics: Vec<Diagnostic>,
    /// Every `//` comment in source order [doc-comment]. Comments are not
    /// tokens (the grammar never sees them); they are collected here so
    /// the parser can attach the run above a declaration as its docs.
    pub comments: Vec<Comment>,
}

/// One `//` comment line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Comment {
    /// Spans the `//` through the end of the line (excluding the newline).
    pub span: Span,
    /// The text after `//`, with a single leading space removed so that
    /// `// text` and `//text` read alike; further indentation is kept for
    /// markdown [doc-markdown].
    pub text: String,
    /// Whether only whitespace precedes the `//` on its line. A trailing
    /// comment (`let x = 1 // note`) documents nothing.
    pub own_line: bool,
}

/// Lex a full source file into tokens. Never fails: unknown characters are
/// reported as diagnostics and skipped.
pub fn lex(source: &str) -> LexResult {
    Lexer::new(source).run()
}

/// [name-reserved] Lex source the compiler wrote (the test harness), where
/// the names the compiler makes, ending in `_`, are what it calls.
pub fn lex_generated(source: &str) -> LexResult {
    let mut lexer = Lexer::new(source);
    lexer.reserved_ok = true;
    lexer.run()
}

struct Lexer<'s> {
    source: &'s str,
    chars: Vec<(usize, char)>,
    /// Index into `chars`.
    pos: usize,
    tokens: Vec<Token>,
    diagnostics: Vec<Diagnostic>,
    comments: Vec<Comment>,
    newline_pending: bool,
    /// [name-reserved] Whether a name ending in `_` is accepted: only in
    /// source the compiler wrote.
    reserved_ok: bool,
}

impl<'s> Lexer<'s> {
    fn new(source: &'s str) -> Self {
        Lexer {
            source,
            chars: source.char_indices().collect(),
            pos: 0,
            tokens: Vec::new(),
            diagnostics: Vec::new(),
            comments: Vec::new(),
            newline_pending: false,
            reserved_ok: false,
        }
    }

    fn run(mut self) -> LexResult {
        while let Some(c) = self.peek() {
            let start = self.offset();
            match c {
                ' ' | '\t' | '\r' => {
                    self.bump();
                }
                '\n' => {
                    self.newline_pending = true;
                    self.bump();
                }
                '/' if self.peek_at(1) == Some('/') => {
                    while let Some(c) = self.peek() {
                        if c == '\n' {
                            break;
                        }
                        self.bump();
                    }
                    self.push_comment(start);
                }
                '"' => self.string(start),
                '\'' => self.char_literal(start),
                c if c.is_ascii_digit() => self.number(start),
                c if c.is_alphabetic() || c == '_' => self.ident(start),
                _ => self.symbol(start),
            }
        }
        let end = self.source.len() as u32;
        self.push(TokenKind::Eof, Span::new(end, end));
        LexResult {
            tokens: self.tokens,
            diagnostics: self.diagnostics,
            comments: self.comments,
        }
    }

    // --- Character helpers ---

    fn peek(&self) -> Option<char> {
        self.peek_at(0)
    }

    fn peek_at(&self, n: usize) -> Option<char> {
        self.chars.get(self.pos + n).map(|&(_, c)| c)
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek();
        if c.is_some() {
            self.pos += 1;
        }
        c
    }

    /// Byte offset of the current position.
    fn offset(&self) -> u32 {
        self.chars
            .get(self.pos)
            .map(|&(i, _)| i as u32)
            .unwrap_or(self.source.len() as u32)
    }

    fn push(&mut self, kind: TokenKind, span: Span) {
        let newline_before = std::mem::take(&mut self.newline_pending);
        self.tokens.push(Token {
            kind,
            span,
            newline_before,
            spelling: None,
        });
    }

    /// [lit-spelling] A literal token, keeping its text where the printer
    /// would spell the value differently.
    fn push_literal(&mut self, kind: TokenKind, span: Span) {
        let written = &self.source[span.start as usize..span.end as usize];
        let printed = match &kind {
            TokenKind::Int { value, long } => format!("{value}{}", if *long { "L" } else { "" }),
            TokenKind::Float { value, single } => crate::print::float_text(*value, *single),
            TokenKind::Char(c) => crate::print::quote_char(*c),
            _ => written.to_string(),
        };
        let spelling = (printed != written).then(|| written.into());
        self.push(kind, span);
        self.tokens.last_mut().expect("just pushed").spelling = spelling;
    }

    /// [lit-spelling] A string literal's run of text, ending here: its
    /// source from `start` is kept where the printer would escape `text`
    /// differently.
    fn text_part(&self, text: String, start: u32, end: u32) -> StrPart {
        let written = &self.source[start as usize..end as usize];
        let spelling = (crate::print::escape_str(&text) != written).then(|| written.into());
        StrPart::Text { text, spelling }
    }

    fn push_here(&mut self, kind: TokenKind, start: u32) {
        let span = Span::new(start, self.offset());
        self.push(kind, span);
    }

    fn error(&mut self, message: impl crate::diag::IntoMessage, span: Span) {
        self.diagnostics.push(Diagnostic::error(message, span));
    }

    /// Records the `//` comment running from `start` to the current
    /// position [doc-comment].
    fn push_comment(&mut self, start: u32) {
        let span = Span::new(start, self.offset());
        let raw = &self.source[(start as usize + 2)..span.end as usize];
        let text = raw.strip_prefix(' ').unwrap_or(raw).to_string();
        let line_start = self.source[..start as usize]
            .rfind('\n')
            .map_or(0, |i| i + 1);
        let own_line = self.source[line_start..start as usize]
            .chars()
            .all(char::is_whitespace);
        self.comments.push(Comment {
            span,
            text,
            own_line,
        });
    }

    // --- Token scanners ---

    fn ident(&mut self, start: u32) {
        let mut text = String::new();
        while let Some(c) = self.peek() {
            if c.is_alphanumeric() || c == '_' {
                text.push(c);
                self.bump();
            } else {
                break;
            }
        }
        // [name-reserved] A trailing `_` is the compiler's: refused here, at
        // every place a name is written, and still lexed as the name so the
        // parse goes on.
        if !self.reserved_ok && crate::is_reserved_name(&text) {
            self.error(messages::name_reserved_trailing_underscore(&text), Span::new(start, self.offset()));
        }
        let kind = TokenKind::keyword(&text).unwrap_or(TokenKind::Ident(text));
        if let TokenKind::Ident(head) = &kind {
            if head.starts_with(|c: char| c.is_lowercase() || c == '_') && head != "_" && self.peek() == Some('/') {
                let head = head.clone();
                self.path(start, head);
                return;
            }
        }
        self.push_here(kind, start);
    }

    /// [path-slash] The run `ident/ident…` after its first identifier: one
    /// token, so spacing decides what a `/` is (`a/b` a name, `a / b` a
    /// division). A segment that starts uppercase ends the run (`errors/
    /// Cancelled`: a type), and a `/` that no identifier touches closes it
    /// when what follows cannot start a division operand (`auto/ `).
    fn path(&mut self, start: u32, head: String) {
        let mut segments = vec![head];
        let mut trailing = false;
        while self.peek() == Some('/') {
            let next = self.peek_at(1);
            if next.is_some_and(|c| c.is_alphabetic() || c == '_') {
                self.bump();
                let seg_start = self.offset();
                let mut seg = String::new();
                while let Some(c) = self.peek() {
                    if c.is_alphanumeric() || c == '_' {
                        seg.push(c);
                        self.bump();
                    } else {
                        break;
                    }
                }
                // [name-reserved] A segment of a path is a name written too.
                if !self.reserved_ok && crate::is_reserved_name(&seg) {
                    self.error(messages::name_reserved_trailing_underscore(&seg), Span::new(seg_start, self.offset()));
                }
                let upper = seg.starts_with(|c: char| c.is_uppercase());
                segments.push(seg);
                if upper {
                    break;
                }
            } else if next.is_none_or(|c| c.is_whitespace() || matches!(c, ')' | ',' | ']' | '}')) {
                self.bump();
                trailing = true;
                break;
            } else {
                break;
            }
        }
        if segments.len() == 1 && !trailing {
            self.push_here(TokenKind::Ident(segments.pop().unwrap_or_default()), start);
        } else {
            self.push_here(TokenKind::Path { segments, trailing }, start);
        }
    }

    /// Scans a numeric literal [type-lit-numeric]: `1` (`Int`), `1L` (`Long`),
    /// `1.2` (`Double`), `1.2f` (`Float`). The `f` suffix requires a
    /// decimal point; `L` forbids one.
    fn number(&mut self, start: u32) {
        let mut text = String::new();
        while let Some(c) = self.peek() {
            if c.is_ascii_digit() || c == '_' {
                if c != '_' {
                    text.push(c);
                }
                self.bump();
            } else {
                break;
            }
        }
        // A float requires `.` followed by a digit (so `1.size()` stays an
        // int followed by a method call).
        //
        // [expr-tuple-index] A digit sequence that *follows* a `.` is a
        // tuple index, so it never takes a decimal point of its own:
        // `t.0.1` is element 0 of element... 1, two indices — not `t.0`
        // and the float `0.1`. Nothing else in the grammar puts a numeric
        // literal directly after a dot (paths and dot-calls take
        // identifiers, spread is one `...` token), so the rule is
        // unambiguous.
        let after_dot = matches!(
            self.tokens.last().map(|t| &t.kind),
            Some(TokenKind::Dot)
        );
        let mut is_float = false;
        if !after_dot
            && self.peek() == Some('.')
            && self.peek_at(1).is_some_and(|c| c.is_ascii_digit())
        {
            is_float = true;
            text.push('.');
            self.bump();
            // [type-lit-numeric] Separators are allowed after the point too
            // (`0.500_5`), for the same readability reason they are allowed
            // before it — a rule that used to stop at the decimal point, so
            // `1_000.500_5` was an "invalid numeric literal" while
            // `1_000.5005` was fine (fixed 2026-09-18, user request).
            while let Some(c) = self.peek() {
                if c.is_ascii_digit() || c == '_' {
                    if c != '_' {
                        text.push(c);
                    }
                    self.bump();
                } else {
                    break;
                }
            }
        }
        // Optional suffix: `f` (Float, fractional literals only) or `L`
        // (Long, integer literals only) [type-lit-numeric].
        let suffix = match self.peek() {
            Some(c @ ('f' | 'L')) => {
                self.bump();
                Some(c)
            }
            _ => None,
        };
        // The literal must end here: `1.2fx` or `10Lx` is an error, and a
        // suffixless literal followed by an identifier char (`10x`) too.
        let lit_end = self.offset();
        while self.peek().is_some_and(|c| c.is_alphanumeric() || c == '_') {
            self.bump();
        }
        let span = Span::new(start, self.offset());
        if span.end > lit_end {
            let source = &self.source[start as usize..span.end as usize];
            self.error(messages::type_lit_numeric_invalid_literal(source), span);
            return;
        }
        match suffix {
            Some('f') if !is_float => {
                self.error(messages::type_lit_numeric_float_suffix_without_point(&text), span);
            }
            Some('L') if is_float => {
                self.error(messages::type_lit_numeric_long_suffix_on_float(&text), span);
            }
            Some('f') => match text.parse::<f64>() {
                Ok(value) => self.push_literal(TokenKind::Float { value, single: true }, span),
                Err(_) => self.error(messages::type_lit_numeric_invalid_float(&text), span),
            },
            Some('L') => match text.parse::<i64>() {
                Ok(value) => self.push_literal(TokenKind::Int { value, long: true }, span),
                Err(_) => self.error(messages::type_lit_numeric_invalid_integer(&text), span),
            },
            _ if is_float => match text.parse::<f64>() {
                Ok(value) => self.push_literal(TokenKind::Float { value, single: false }, span),
                Err(_) => self.error(messages::type_lit_numeric_invalid_float(&text), span),
            },
            _ => match text.parse::<i64>() {
                Ok(value) => self.push_literal(TokenKind::Int { value, long: false }, span),
                Err(_) => self.error(messages::type_lit_numeric_invalid_integer(&text), span),
            },
        }
    }

    /// Scans a `"..."` string literal, splitting out `${...}` interpolations.
    fn string(&mut self, start: u32) {
        self.bump(); // consume opening quote
        let mut parts: Vec<StrPart> = Vec::new();
        let mut text = String::new();
        let mut run_start = self.offset();
        let mut run_end;
        loop {
            run_end = self.offset();
            let Some(c) = self.peek() else {
                let span = Span::new(start, self.offset());
                self.error(messages::type_str_unterminated_string(), span);
                break;
            };
            match c {
                '"' => {
                    self.bump();
                    break;
                }
                '\n' => {
                    let span = Span::new(start, self.offset());
                    self.error(messages::type_str_unterminated_string(), span);
                    break;
                }
                '\\' => {
                    self.bump();
                    match self.bump() {
                        Some('n') => text.push('\n'),
                        Some('t') => text.push('\t'),
                        Some('r') => text.push('\r'),
                        Some('\\') => text.push('\\'),
                        Some('"') => text.push('"'),
                        Some('$') => text.push('$'),
                        Some('\'') => text.push('\''),
                        Some('0') => text.push('\0'),
                        other => {
                            let span = Span::new(self.offset().saturating_sub(1), self.offset());
                            self.error(
                                match other {
                                    Some(c) => messages::type_str_unknown_escape(c),
                                    None => messages::type_str_unterminated_string(),
                                },
                                span,
                            );
                        }
                    }
                }
                '$' if self.peek_at(1) == Some('{') => {
                    if !text.is_empty() {
                        let part = self.text_part(std::mem::take(&mut text), run_start, self.offset());
                        parts.push(part);
                    }
                    self.bump(); // $
                    self.bump(); // {
                    let expr_start = self.offset();
                    let mut depth = 1usize;
                    loop {
                        let Some(c) = self.peek() else { break };
                        match c {
                            '{' => {
                                depth += 1;
                                self.bump();
                            }
                            '}' => {
                                depth -= 1;
                                if depth == 0 {
                                    break;
                                }
                                self.bump();
                            }
                            // A nested literal is skipped whole, so its own
                            // quotes and braces cannot end the interpolation
                            // [interp-nested-str].
                            '"' => {
                                if !self.skip_nested_string() {
                                    break;
                                }
                            }
                            '\n' => break,
                            _ => {
                                self.bump();
                            }
                        }
                    }
                    let expr_end = self.offset();
                    if self.peek() == Some('}') {
                        self.bump();
                    } else {
                        let span = Span::new(expr_start, expr_end);
                        self.error(messages::type_str_unterminated_interpolation(), span);
                    }
                    let source = self.source[expr_start as usize..expr_end as usize].to_string();
                    parts.push(StrPart::Interp {
                        source,
                        offset: expr_start,
                    });
                    run_start = self.offset();
                }
                _ => {
                    text.push(c);
                    self.bump();
                }
            }
        }
        if !text.is_empty() || parts.is_empty() {
            let part = self.text_part(text, run_start, run_end);
            parts.push(part);
        }
        self.push_here(TokenKind::Str(parts), start);
    }

    /// Skips a `"..."` literal met inside a `${...}` interpolation, so the
    /// literal's own quotes and braces do not end the interpolation. A literal
    /// may interpolate in turn, which is why this recurses. Answers false when
    /// the literal is unterminated, leaving the caller to report it.
    /// [interp-nested-str]
    fn skip_nested_string(&mut self) -> bool {
        self.bump(); // opening quote
        loop {
            match self.peek() {
                None | Some('\n') => return false,
                Some('"') => {
                    self.bump();
                    return true;
                }
                Some('\\') => {
                    self.bump();
                    if self.bump().is_none() {
                        return false;
                    }
                }
                Some('$') if self.peek_at(1) == Some('{') => {
                    self.bump(); // $
                    self.bump(); // {
                    let mut depth = 1usize;
                    loop {
                        match self.peek() {
                            None | Some('\n') => return false,
                            Some('"') => {
                                if !self.skip_nested_string() {
                                    return false;
                                }
                            }
                            Some('{') => {
                                depth += 1;
                                self.bump();
                            }
                            Some('}') => {
                                depth -= 1;
                                self.bump();
                                if depth == 0 {
                                    break;
                                }
                            }
                            _ => {
                                self.bump();
                            }
                        }
                    }
                }
                _ => {
                    self.bump();
                }
            }
        }
    }

    fn char_literal(&mut self, start: u32) {
        self.bump(); // opening quote
        let c = match self.bump() {
            Some('\\') => match self.bump() {
                Some('n') => Some('\n'),
                Some('t') => Some('\t'),
                Some('r') => Some('\r'),
                Some('\\') => Some('\\'),
                Some('\'') => Some('\''),
                Some('"') => Some('"'),
                Some('0') => Some('\0'),
                _ => None,
            },
            Some(c) if c != '\'' && c != '\n' => Some(c),
            _ => None,
        };
        let closed = self.peek() == Some('\'');
        if closed {
            self.bump();
        }
        let span = Span::new(start, self.offset());
        match (c, closed) {
            (Some(c), true) => self.push_literal(TokenKind::Char(c), span),
            _ => self.error(messages::type_basic_invalid_char_literal(), span),
        }
    }

    fn symbol(&mut self, start: u32) {
        let c = self.bump().expect("symbol() requires a current char");
        let two = self.peek();
        let kind = match (c, two) {
            ('-', Some('>')) => {
                self.bump();
                TokenKind::Arrow
            }
            ('.', Some('.')) if self.peek_at(1) == Some('.') => {
                self.bump();
                self.bump();
                TokenKind::Ellipsis
            }
            ('.', Some('.')) => {
                self.bump();
                TokenKind::DotDot
            }
            ('|', Some('|')) => {
                self.bump();
                TokenKind::PipePipe
            }
            ('&', Some('&')) => {
                self.bump();
                TokenKind::AmpAmp
            }
            ('=', Some('=')) => {
                self.bump();
                TokenKind::EqEq
            }
            // [qual-retype] `e :: -Mut`, the re-typing postfix, and `x ::=
            // -Mut`, the re-typing statement (the longer token first).
            (':', Some(':')) => {
                self.bump();
                if self.peek() == Some('=') {
                    self.bump();
                    TokenKind::ColonColonEq
                } else {
                    TokenKind::ColonColon
                }
            }
            // [deduce-syntax] `=>` introduces a deduction clause.
            ('=', Some('>')) => {
                self.bump();
                TokenKind::FatArrow
            }
            ('!', Some('=')) => {
                self.bump();
                TokenKind::BangEq
            }
            ('<', Some('=')) => {
                self.bump();
                TokenKind::LtEq
            }
            ('>', Some('=')) => {
                self.bump();
                TokenKind::GtEq
            }
            ('+', Some('+')) => {
                self.bump();
                TokenKind::PlusPlus
            }
            // [op-inc-dec] Before the `-` cases below, so `--` is one token.
            ('-', Some('-')) => {
                self.bump();
                TokenKind::MinusMinus
            }
            // [op-compound] One token each, and after `++`/`--` so the
            // step operators keep their spelling. `/=` cannot collide with a
            // comment: `//`, Salvo's only comment, is consumed before this
            // dispatch.
            ('+', Some('=')) => {
                self.bump();
                TokenKind::PlusEq
            }
            ('-', Some('=')) => {
                self.bump();
                TokenKind::MinusEq
            }
            // [op-pow] `**` is one token, before `*=` and the bare `*`: no
            // other construct writes two stars together. [op-compound] `**=`
            // is its compound assignment (user decision 2026-10-30).
            ('*', Some('*')) => {
                self.bump();
                if self.peek() == Some('=') {
                    self.bump();
                    TokenKind::StarStarEq
                } else {
                    TokenKind::StarStar
                }
            }
            ('*', Some('=')) => {
                self.bump();
                TokenKind::StarEq
            }
            ('/', Some('=')) => {
                self.bump();
                TokenKind::SlashEq
            }
            // [op-elvis] `?` and `:` are separate tokens (`Question`, `Colon`):
            // the elvis family counts a *run* of `?`s (`??:`, `:??`), which the
            // parser recognises by looking ahead over plain `Question` tokens
            // rather than any glued pair. [op-safe-nav] `?.` is likewise not a
            // glued token: the postfix parser takes a `Question` immediately
            // followed by a `Dot`. (The safe-call operator was removed on
            // 2026-10-11 and re-added 2026-10-12 as reconstruction-lowered
            // optional chaining, when a real use arose — see COMPLETED.md.)
            //
            // [expr-pipe] `|>` is one glued token, before the bare `|` below
            // and after `||` above, so `|`, `||`, `|>` are three distinct
            // operators.
            ('|', Some('>')) => {
                self.bump();
                TokenKind::PipeGt
            }
            ('(', _) => TokenKind::LParen,
            (')', _) => TokenKind::RParen,
            ('{', _) => TokenKind::LBrace,
            ('}', _) => TokenKind::RBrace,
            ('[', _) => TokenKind::LBracket,
            (']', _) => TokenKind::RBracket,
            (',', _) => TokenKind::Comma,
            (':', _) => TokenKind::Colon,
            ('.', _) => TokenKind::Dot,
            ('|', _) => TokenKind::Pipe,
            // [proj-type] `&` joins a projection chain's links: `Player in
            // squad & list`.
            ('&', _) => TokenKind::Amp,
            ('?', _) => TokenKind::Question,
            ('!', _) => TokenKind::Bang,
            ('=', _) => TokenKind::Eq,
            ('<', _) => TokenKind::Lt,
            ('>', _) => TokenKind::Gt,
            ('+', _) => TokenKind::Plus,
            ('-', _) => TokenKind::Minus,
            ('*', _) => TokenKind::Star,
            ('/', _) => TokenKind::Slash,
            ('%', _) => TokenKind::Percent,
            // [at-selector] Salvo has no `@`: the token exists to be refused by name.
            ('@', _) => TokenKind::At,
            // [stmt-line] Salvo has no statement separator. The error names
            // the fix, and the `;` reads as a line break, so the statement
            // after it is not also refused as sharing a line (a flattening
            // operator after it, `x; |> f(_)`, then continues `x`: the `;`
            // is an error either way).
            (';', _) => {
                let span = Span::new(start, self.offset());
                self.error(messages::stmt_line_semicolon(), span);
                self.newline_pending = true;
                return;
            }
            _ => {
                let span = Span::new(start, self.offset());
                self.error(messages::syntax_expected_unexpected_character(c), span);
                return;
            }
        };
        self.push_here(kind, start);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::token::TokenKind;

    fn kinds(source: &str) -> (Vec<TokenKind>, Vec<Diagnostic>) {
        let result = lex(source);
        let kinds = result
            .tokens
            .into_iter()
            .map(|t| t.kind)
            .filter(|k| *k != TokenKind::Eof)
            .collect();
        (kinds, result.diagnostics)
    }

    // [type-lit-numeric] `1` Int, `1L` Long, `1.2` Double, `1.2f` Float;
    // underscores allowed.
    #[test]
    fn numeric_literal_suffixes() {
        let (kinds, diags) = kinds("1 1L 1.2 1.2f 1_000L 3.5");
        assert!(diags.is_empty(), "{diags:?}");
        assert_eq!(
            kinds,
            vec![
                TokenKind::Int { value: 1, long: false },
                TokenKind::Int { value: 1, long: true },
                TokenKind::Float { value: 1.2, single: false },
                TokenKind::Float { value: 1.2, single: true },
                TokenKind::Int { value: 1000, long: true },
                TokenKind::Float { value: 3.5, single: false },
            ]
        );
    }

    // [type-lit-numeric] `f` requires a decimal point; `L` forbids one; and a
    // literal must not run into identifier characters.
    #[test]
    fn invalid_numeric_suffixes() {
        let (_, diags) = kinds("1f");
        assert_eq!(diags.len(), 1);
        assert!(diags[0].message.contains("requires a decimal point"));

        let (_, diags) = kinds("1.2L");
        assert_eq!(diags.len(), 1);
        assert!(diags[0].message.contains("not valid on the float literal"));

        let (_, diags) = kinds("10x");
        assert_eq!(diags.len(), 1);
        assert!(diags[0].message.contains("invalid numeric literal `10x`"));

        let (_, diags) = kinds("1.2fx");
        assert_eq!(diags.len(), 1);
        assert!(diags[0].message.contains("invalid numeric literal `1.2fx`"));
    }

    // The float rule is unchanged by suffixes: `1.size()` lexes as an
    // int, `.`, ident — not a float.
    #[test]
    fn dot_method_call_on_int_is_not_a_float() {
        let (kinds, diags) = kinds("1.size");
        assert!(diags.is_empty(), "{diags:?}");
        assert_eq!(
            kinds,
            vec![
                TokenKind::Int { value: 1, long: false },
                TokenKind::Dot,
                TokenKind::Ident("size".into()),
            ]
        );
    }

    // [path-slash] An identifier, `/`, an identifier with no space is one
    // module path; a division has its spaces.
    #[test]
    fn a_slash_between_touching_names_is_a_module_path() {
        let path = |segments: &[&str], trailing: bool| TokenKind::Path { segments: segments.iter().map(|s| s.to_string()).collect(), trailing };
        let (got, diags) = kinds("seq/map std/core/list/size errors/Cancelled shop/Person.cmp");
        assert!(diags.is_empty(), "{diags:?}");
        assert_eq!(
            got,
            vec![
                path(&["seq", "map"], false),
                path(&["std", "core", "list", "size"], false),
                path(&["errors", "Cancelled"], false),
                path(&["shop", "Person"], false),
                TokenKind::Dot,
                TokenKind::Ident("cmp".into()),
            ]
        );
        let (got, _) = kinds("a / b");
        assert_eq!(got, vec![TokenKind::Ident("a".into()), TokenKind::Slash, TokenKind::Ident("b".into())]);
    }

    // [path-slash] A digit or a bracket after the `/`, a bracket or a number
    // before it, an uppercase head and a comment are no module path.
    #[test]
    fn a_slash_that_is_no_path_stays_a_division_or_a_comment() {
        let (got, _) = kinds("a/2 a/(b) (a)/b 2/b a // c");
        assert_eq!(
            got,
            vec![
                TokenKind::Ident("a".into()),
                TokenKind::Slash,
                TokenKind::Int { value: 2, long: false },
                TokenKind::Ident("a".into()),
                TokenKind::Slash,
                TokenKind::LParen,
                TokenKind::Ident("b".into()),
                TokenKind::RParen,
                TokenKind::LParen,
                TokenKind::Ident("a".into()),
                TokenKind::RParen,
                TokenKind::Slash,
                TokenKind::Ident("b".into()),
                TokenKind::Int { value: 2, long: false },
                TokenKind::Slash,
                TokenKind::Ident("b".into()),
                TokenKind::Ident("a".into()),
            ]
        );
        let (got, _) = kinds("a/b/c//d");
        assert_eq!(got, vec![TokenKind::Path { segments: vec!["a".into(), "b".into(), "c".into()], trailing: false }]);
        let (got, _) = kinds("x/*");
        assert_eq!(got, vec![TokenKind::Ident("x".into()), TokenKind::Slash, TokenKind::Star]);
        let (got, _) = kinds("A/b");
        assert_eq!(got, vec![TokenKind::Ident("A".into()), TokenKind::Slash, TokenKind::Ident("b".into())]);
    }

    // [path-slash] A `/` no identifier touches on the right closes the path
    // where a module stands alone.
    #[test]
    fn a_trailing_slash_closes_the_path() {
        let (got, _) = kinds("auto/ std/json/\nb/)");
        assert_eq!(
            got,
            vec![
                TokenKind::Path { segments: vec!["auto".into()], trailing: true },
                TokenKind::Path { segments: vec!["std".into(), "json".into()], trailing: true },
                TokenKind::Path { segments: vec!["b".into()], trailing: true },
                TokenKind::RParen,
            ]
        );
    }
}
