//! Token definitions for the Salvo lexer.

use crate::span::Span;

#[derive(Clone, Debug, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
    /// True when at least one newline appears between the previous token and
    /// this one. Used by the parser for implicit statement termination.
    pub newline_before: bool,
    /// [lit-spelling] A numeric or char literal as written, where that is not
    /// the printer's spelling of its value (`1_000`, `0.50`, `'\"'`).
    pub spelling: Option<Box<str>>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TokenKind {
    // Literals and identifiers
    Ident(String),
    /// [path-slash] A module path: a lowercase identifier, `/`, and more
    /// identifiers, no space anywhere in the run (`std/core/seq`,
    /// `seq/map`, `errors/Cancelled`). `trailing` is a final `/` no
    /// identifier touches (`auto/`): the module named on its own.
    Path { segments: Vec<String>, trailing: bool },
    /// Integer literal [type-lit-numeric]: `1` is `Int`; the `L` suffix
    /// (`1L`, `long: true`) makes it a `Long`.
    Int { value: i64, long: bool },
    /// Floating-point literal [type-lit-numeric]: `1.2` is `Double`; the `f`
    /// suffix (`1.2f`, `single: true`) makes it a `Float`.
    Float { value: f64, single: bool },
    /// String literal, decomposed into text and `${...}` interpolation parts.
    Str(Vec<StrPart>),
    Char(char),

    // Keywords
    KwFn,
    KwLet,
    KwStruct,
    KwQualifier,
    KwEffect,
    KwHandler,
    KwFns,
    KwType,
    KwIntrinsic,
    KwPlatform,
    KwImport,
    KwAs,
    KwWith,
    KwCanbe,
    KwProvenance,
    /// `rename fn add2 = add(a: Int, b: Int)` — a scope-local name for one
    /// overload, which stops answering to its own name [fn-rename].
    KwRename,
    /// `refn` — a qualifier *refinement* of an existing function
    /// [qual-refn].
    KwRefn,
    KwIs,
    KwIf,
    KwElif,
    KwElse,
    KwWhen,
    KwWhile,
    /// [loop-do] `do { … } while c` / `do ... while c`: the loop whose
    /// body runs before its condition is first tested.
    KwDo,
    KwFor,
    KwIn,
    KwReturn,
    KwBreak,
    KwContinue,
    /// [iter-fn] The `state { ... }` block at the top of an `iter fn`: the
    /// pass's own fields, declared like a struct's and initialized once per
    /// pass.
    ///
    /// `iter` itself is *not* a keyword — it has to stay callable, since that is
    /// the name of the function an `iter fn` generates — so the form is
    /// recognised at item level from `iter` followed by `fn`.
    KwState,
    KwUse,
    KwTry,
    KwTrue,
    KwFalse,
    /// [obligation-spelling] `proj` — reserved: the projection meta
    /// assertions `proj?(x)` and `proj!(x: roots)`, and the refused `canbe
    /// proj`. A projection type is written `T in root` [proj-type].
    KwProj,
    /// `ref` — reserved, with no grammar: the internal name of a position
    /// ([`crate::positions::POSITION`]), which no program can write.
    KwRef,
    /// [proj-root-const] `const` — reserved: the constant root (`Str in
    /// const`), and later constant bindings.
    KwConst,
    /// [obligation-spelling] `once` — the at-most-once obligation.
    KwOnce,
    /// [obligation-spelling] `linear` — the exactly-once obligation:
    /// `linear struct X` declarations and `canbe linear` bounds.
    KwLinear,

    // Punctuation and operators
    LParen,
    RParen,
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    Comma,
    Colon,
    Dot,
    Ellipsis, // ...
    /// `..`: the range step of a subscript, `arr[a..b]` [place].
    DotDot,
    Arrow,    // ->
    FatArrow, // =>
    Pipe,     // |
    PipePipe, // ||
    PipeGt,   // |> — the [expr-pipe] pipe operator
    AmpAmp,   // &&
    Amp,      // & — a projection chain's links [proj-type]
    Question, // ? — the first token of an [op-elvis] run (`?`, `??`, …)
    Bang,     // !
    Eq,       // =
    EqEq,     // ==
    BangEq,   // !=
    Lt,       // <
    Gt,       // >
    LtEq,     // <=
    GtEq,     // >=
    Plus,     // +
    Minus,    // -
    Star,     // *
    StarStar, // ** — [op-pow] the power operator
    Slash,    // /
    Percent,  // %
    PlusPlus, // ++
    MinusMinus, // --
    // [op-compound] Compound assignment: `x += 1` is `x = x + 1`.
    PlusEq,   // +=
    MinusEq,  // -=
    StarEq,   // *=
    SlashEq,  // /=
    StarStarEq, // **= — [op-pow] (user decision 2026-10-30)
    ColonColon,   // :: — the re-typing postfix [qual-retype]
    ColonColonEq, // ::= — the re-typing statement [qual-retype]
    At,       // @ — the scope selector on a call [fn-overload-at]

    Eof,
}

/// A piece of a string literal: either literal text or an interpolated
/// expression. Interpolations keep their raw source and the byte offset of
/// that source within the file, so the parser can parse them with correct
/// spans.
#[derive(Clone, Debug, PartialEq)]
pub enum StrPart {
    /// A run of text, its escapes read, and the run as written where that is
    /// not the printer's escaping of it [lit-spelling].
    Text { text: String, spelling: Option<Box<str>> },
    /// Raw expression source of a `${...}` interpolation and the byte offset
    /// where it starts in the original file.
    Interp { source: String, offset: u32 },
}

/// Every Salvo keyword, paired with its token. The single source of truth
/// shared by the lexer (`TokenKind::keyword`) and tooling that needs the
/// keyword inventory (e.g. `salvo lang tm-grammar` [cli-lang]).
pub const KEYWORDS: &[(&str, TokenKind)] = &[
    ("fn", TokenKind::KwFn),
    ("let", TokenKind::KwLet),
    ("struct", TokenKind::KwStruct),
    ("qualifier", TokenKind::KwQualifier),
    ("effect", TokenKind::KwEffect),
    ("handler", TokenKind::KwHandler),
    ("fns", TokenKind::KwFns),
    ("type", TokenKind::KwType),
    ("intrinsic", TokenKind::KwIntrinsic),
    ("platform", TokenKind::KwPlatform),
    ("import", TokenKind::KwImport),
    ("as", TokenKind::KwAs),
    ("with", TokenKind::KwWith),
    ("canbe", TokenKind::KwCanbe),
    ("provenance", TokenKind::KwProvenance),
    ("refn", TokenKind::KwRefn),
    ("rename", TokenKind::KwRename),
    ("is", TokenKind::KwIs),
    ("if", TokenKind::KwIf),
    ("elif", TokenKind::KwElif),
    ("else", TokenKind::KwElse),
    ("when", TokenKind::KwWhen),
    ("while", TokenKind::KwWhile),
    ("do", TokenKind::KwDo),
    ("for", TokenKind::KwFor),
    ("in", TokenKind::KwIn),
    ("return", TokenKind::KwReturn),
    ("break", TokenKind::KwBreak),
    ("continue", TokenKind::KwContinue),
    ("state", TokenKind::KwState),
    ("use", TokenKind::KwUse),
    ("try", TokenKind::KwTry),
    ("true", TokenKind::KwTrue),
    ("false", TokenKind::KwFalse),
    // [obligation-spelling] The obligation keywords: lowercase, reserved —
    // compiler-owned behaviors, visually distinct from user qualifiers
    // (user decision 2026-09-12). `proj`/`once` appear in type positions;
    // `linear` before `struct` and in `canbe linear` bounds.
    ("proj", TokenKind::KwProj),
    ("ref", TokenKind::KwRef),
    ("const", TokenKind::KwConst),
    ("once", TokenKind::KwOnce),
    ("linear", TokenKind::KwLinear),
];

impl TokenKind {
    pub fn keyword(ident: &str) -> Option<TokenKind> {
        KEYWORDS
            .iter()
            .find(|(text, _)| *text == ident)
            .map(|(_, kind)| kind.clone())
    }

    /// Human-readable description for diagnostics.
    pub fn describe(&self) -> String {
        match self {
            TokenKind::Ident(name) => format!("identifier `{name}`"),
            TokenKind::Path { segments, trailing } => {
                format!("module path `{}{}`", segments.join("/"), if *trailing { "/" } else { "" })
            }
            TokenKind::Int { value, long } => {
                format!("integer `{value}{}`", if *long { "L" } else { "" })
            }
            TokenKind::Float { value, single } => {
                format!("float `{value}{}`", if *single { "f" } else { "" })
            }
            TokenKind::Str(_) => "string literal".to_string(),
            TokenKind::Char(c) => format!("character literal `{c}`"),
            TokenKind::Eof => "end of file".to_string(),
            other => format!("`{}`", other.symbol()),
        }
    }

    /// The source spelling of a symbol or keyword token. Keywords resolve
    /// through `KEYWORDS`, the single source of truth, so adding one to the
    /// table is enough — a missing arm here used to panic a diagnostic.
    fn symbol(&self) -> &'static str {
        if let Some((text, _)) = KEYWORDS.iter().find(|(_, kind)| kind == self) {
            return text;
        }
        match self {
            TokenKind::LParen => "(",
            TokenKind::RParen => ")",
            TokenKind::LBrace => "{",
            TokenKind::RBrace => "}",
            TokenKind::LBracket => "[",
            TokenKind::RBracket => "]",
            TokenKind::Comma => ",",
            TokenKind::Colon => ":",
            TokenKind::Dot => ".",
            TokenKind::Ellipsis => "...",
            TokenKind::DotDot => "..",
            TokenKind::Arrow => "->",
            TokenKind::FatArrow => "=>",
            TokenKind::Pipe => "|",
            TokenKind::PipePipe => "||",
            TokenKind::PipeGt => "|>",
            TokenKind::AmpAmp => "&&",
            TokenKind::Amp => "&",
            TokenKind::Question => "?",
            TokenKind::Bang => "!",
            TokenKind::Eq => "=",
            TokenKind::EqEq => "==",
            TokenKind::BangEq => "!=",
            TokenKind::Lt => "<",
            TokenKind::Gt => ">",
            TokenKind::LtEq => "<=",
            TokenKind::GtEq => ">=",
            TokenKind::Plus => "+",
            TokenKind::Minus => "-",
            TokenKind::Star => "*",
            TokenKind::StarStar => "**",
            TokenKind::Slash => "/",
            TokenKind::Percent => "%",
            TokenKind::PlusPlus => "++",
            TokenKind::MinusMinus => "--",
            TokenKind::PlusEq => "+=",
            TokenKind::MinusEq => "-=",
            TokenKind::StarEq => "*=",
            TokenKind::SlashEq => "/=",
            TokenKind::StarStarEq => "**=",
            TokenKind::ColonColon => "::",
            TokenKind::ColonColonEq => "::=",
            TokenKind::At => "@",
            _ => unreachable!("symbol() called on non-symbol token"),
        }
    }
}
