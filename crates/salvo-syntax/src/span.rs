//! Byte-offset source spans.

use std::fmt;

/// A half-open byte range into a source file, and the expansion that copied
/// the node there, if one did [node-origin].
///
/// A node as written has `expn` 0, and its range is in its own file. A node
/// an expansion copied (a comptime stamp's body, an unrolled `[for]` copy)
/// keeps the range of the code it was copied from — the template's, which
/// may be another file's — and carries the expansion's id, which the
/// declaration's `Stamp` records (`ast::Expansion`): what it is a copy of,
/// and where a diagnostic about it lands. Nothing invents a position. Two
/// copies of one template are told apart by their ids; positions compare
/// meaningfully only between spans of one expansion (`order_key`), and only
/// a written span covers an offset of its file (`holds`).
///
/// [node-id] The span is also where the node's **identity** rides: `node`,
/// its ordinal in its file, assigned after the last rewrite of the tree
/// (`node_id::number`), which the checker's fact keys are made of (a
/// declaration and the node's ordinal within it, `salvo_core::check::Key`).
/// It is identity, not origin, so spans compare, hash and order as origins:
/// `node` takes no part in `==`, `Hash` or `Ord`.
///
/// [node-file] `file` is the **tag** of the file whose tree holds the node,
/// set with `node` (`Module::file_tag`, which a program's driver gives each
/// file before numbering it): with it a node — a copy of one included, which
/// keeps both — names itself in its program without the tree it was copied
/// from. Identity too, so no part of `==` either.
///
/// [expr-group] `parens` is spelling: how many pairs of grouping
/// parentheses the source wrote around the node (`(x)`, `((a + b))`), which
/// the printer writes back [ast-print]. The range is the node's own, inside
/// them. No part of `==`, `Hash` or `Ord` either, so a phase after the parse
/// cannot tell `(x)` from `x`, and a tree compared with its printing is the
/// same tree whatever parentheses it was written with.
///
/// [call-union-arms] `copy` tells apart the copies of one call, operator or
/// field read the checker makes to dispatch it over a union operand's arms
/// (`desugar::dispatch_when`): 0 for every node of a tree, `n` for the copy
/// made for the `n`th arm, and for a node inside another's copy both
/// numbers (`Span::in_copy`). It is identity, as `expn` is for a comptime
/// copy, so it takes part in `==`, `Hash` and `Ord` (the IR's facts keyed by
/// span tell the copies apart), and the checker's fact key carries it; the
/// copies keep the node's range and expansion, so a diagnostic about one
/// lands where the node is written.
#[derive(Clone, Copy)]
pub struct Span {
    pub start: u32,
    pub end: u32,
    /// [node-origin] The expansion this node was copied by: an id among its
    /// file's expansions, 0 for written code.
    pub expn: u32,
    /// [node-id] The node's ordinal in its file ([`NO_NODE`] for a span no
    /// node holds: one made after numbering, or by `to`/`at`).
    pub node: u32,
    /// [node-file] The tag of the file whose tree holds the node
    /// ([`NO_FILE`] where no program tagged it: a bare parse, or no node).
    pub file: u32,
    /// [expr-group] The grouping parentheses written around the node.
    pub parens: u8,
    /// [call-union-arms] Which per-arm copy of a dispatched node holds it:
    /// 0 for the tree's own nodes; a copy made inside another copy composes
    /// the two (`Span::in_copy`).
    pub copy: u32,
}

/// [node-id] The `node` of a span no numbered node holds.
pub const NO_NODE: u32 = u32::MAX;

/// [node-file] The `file` of a span no tagged file holds.
pub const NO_FILE: u32 = u32::MAX;

impl PartialEq for Span {
    fn eq(&self, other: &Self) -> bool {
        (self.start, self.end, self.expn, self.copy) == (other.start, other.end, other.expn, other.copy)
    }
}
impl Eq for Span {}
impl std::hash::Hash for Span {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        (self.start, self.end, self.expn, self.copy).hash(state)
    }
}
impl Default for Span {
    fn default() -> Self {
        Span::new(0, 0)
    }
}

impl Span {
    pub fn new(start: u32, end: u32) -> Self {
        Span { start, end, expn: 0, node: NO_NODE, file: NO_FILE, parens: 0, copy: 0 }
    }

    /// [node-id] Whether a numbered node holds this span.
    pub fn is_numbered(self) -> bool {
        self.node != NO_NODE
    }

    /// The smallest span covering both `self` and `other`, in `self`'s
    /// expansion (and per-arm copy). Not a node's.
    pub fn to(self, other: Span) -> Span {
        Span {
            start: self.start.min(other.start),
            end: self.end.max(other.end),
            expn: self.expn,
            node: NO_NODE,
            file: NO_FILE,
            parens: 0,
            copy: self.copy,
        }
    }

    /// Another range of the code `self` is in: the same expansion (and the
    /// same per-arm copy). Not a node's.
    pub fn at(self, start: u32, end: u32) -> Span {
        Span { start, end, expn: self.expn, node: NO_NODE, file: NO_FILE, parens: 0, copy: self.copy }
    }

    /// [node-origin] The same range, copied by expansion `expn` (0: as written).
    pub fn in_expansion(self, expn: u32) -> Span {
        Span { expn, ..self }
    }

    /// [call-union-arms] The most copies one dispatched node gets (over all
    /// the operands tried), and how deep copies nest: a copy's number holds
    /// each enclosing copy's.
    pub const COPY_ARMS: u32 = 63;
    pub const COPY_DEPTH: u32 = 5;

    /// [call-union-arms] The same node in copy `n` (from 1, at most
    /// [`Span::COPY_ARMS`]) of a dispatched node: the copy it is already in
    /// stays part of the number, so copies of a node inside another
    /// dispatch's copies are apart from each other's.
    pub fn in_copy(self, n: u32) -> Span {
        debug_assert!((1..=Self::COPY_ARMS).contains(&n) && self.copy_depth() < Self::COPY_DEPTH, "[call-union-arms] copy out of range");
        Span { copy: self.copy * (Self::COPY_ARMS + 1) + n, ..self }
    }

    /// [call-union-arms] How many per-arm copies the node is nested in.
    pub fn copy_depth(self) -> u32 {
        let (mut c, mut d) = (self.copy, 0);
        while c != 0 {
            c /= Self::COPY_ARMS + 1;
            d += 1;
        }
        d
    }

    /// [call-union-arms] The same range as written, in no per-arm copy: what
    /// a reader that places a node in its file (the language server) reads.
    pub fn uncopied(self) -> Span {
        Span { copy: 0, ..self }
    }

    /// [expr-group] The same span inside one more pair of parentheses.
    pub fn grouped(self) -> Span {
        Span { parens: self.parens.saturating_add(1), ..self }
    }

    /// [expr-group] The same span with no parentheses written around it.
    pub fn ungrouped(self) -> Span {
        Span { parens: 0, ..self }
    }

    /// [node-origin] Whether this is a node as written in its own file.
    pub fn is_written(self) -> bool {
        self.expn == 0
    }

    /// [node-origin] Whether an expansion copied this node ([`Span::is_written`]'s
    /// negation).
    pub fn is_expanded(self) -> bool {
        self.expn != 0
    }

    /// [node-origin] The order of spans in one file: the written ones by
    /// position, then each expansion's in the order the expansions were
    /// made, by position within it.
    pub fn order_key(self) -> (u32, u32, u32) {
        (self.expn, self.start, self.end)
    }

    /// [node-origin] Whether this written span covers `offset` of its file
    /// (half-open). A copied node is never at an offset of the file it was
    /// copied into: its range is the template's.
    pub fn holds(self, offset: u32) -> bool {
        self.is_written() && self.start <= offset && offset < self.end
    }

    /// [node-origin] [`Span::holds`], with the end included.
    pub fn reaches(self, offset: u32) -> bool {
        self.is_written() && self.start <= offset && offset <= self.end
    }

    pub fn len(self) -> u32 {
        self.end - self.start
    }

    pub fn is_empty(self) -> bool {
        self.start == self.end
    }
}

/// [node-origin] Spans order as [`Span::order_key`] does.
impl PartialOrd for Span {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Span {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (self.order_key(), self.copy).cmp(&(other.order_key(), other.copy))
    }
}

/// `12..15`, `12..15#3` when an expansion copied it, `12..15@2` in a `?.`
/// link's copy for its second kept arm, and inside the
/// parentheses written around the node, `((12..15))` [expr-group].
impl fmt::Debug for Span {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for _ in 0..self.parens {
            f.write_str("(")?;
        }
        if self.expn == 0 {
            write!(f, "{}..{}", self.start, self.end)?;
        } else {
            write!(f, "{}..{}#{}", self.start, self.end, self.expn)?;
        }
        if self.copy != 0 {
            write!(f, "@{}", self.copy)?;
        }
        for _ in 0..self.parens {
            f.write_str(")")?;
        }
        Ok(())
    }
}

/// [node-origin] [`line_col`] of a span's start in `source`, the file the node is
/// in. A copied node's range is its template's, not a position of that
/// file, so it is placed at the end of the file — where a copy's synthetic
/// span past the end of the file landed before origins (ROADMAP 0ac: such a
/// location should name the origin's site).
pub fn span_line_col(source: &str, span: Span) -> (u32, u32) {
    if span.is_expanded() {
        return line_col(source, source.len() as u32);
    }
    line_col(source, span.start)
}

/// Computes 1-based line and column numbers for a byte offset.
pub fn line_col(source: &str, offset: u32) -> (u32, u32) {
    let offset = (offset as usize).min(source.len());
    let mut line = 1;
    let mut col = 1;
    for (i, c) in source.char_indices() {
        if i >= offset {
            break;
        }
        if c == '\n' {
            line += 1;
            col = 1;
        } else {
            col += 1;
        }
    }
    (line, col)
}
