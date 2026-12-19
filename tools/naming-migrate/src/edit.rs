//! Text edits keyed to byte ranges of one text, and their application.
//!
//! Every rule produces edits against the original text; they are applied
//! together, so no rule sees another's output. Two edits may not overlap
//! (inserting at the same point is fine): an overlap is a rule bug and is
//! reported, never resolved silently.

use std::collections::BTreeMap;

/// Which rewrite made an edit, for the counts in the report.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    /// `import a.b.c` to `import a/b/c`.
    ImportPath,
    /// `name@module` (and `x.name@module()`) to `module/name` (`x.(module/name)()`).
    ModuleSelector,
    /// `name@Type` and `name@Effect` (and the receiver form) to `Type.name`.
    TypeSelector,
    /// `Cancelled@errors` to `errors/Cancelled`.
    ModuleType,
    /// `by @auto` and `by auto@m` to `by auto/` and `by m/auto`.
    By,
    /// A module named on its own gains the trailing `/`: `import std/json` to `import std/json/`, `by auto` to `by auto/`, `[std.json]` to `[std/json/]`.
    ModuleMark,
    /// `refn name@module` to `refn module/name`.
    RefnSelector,
    /// `replyto k@module` to `replyto module/k`.
    ReplyTo,
    /// `heap_of(..)`, `deque_of(..)` and `mut_deque_of(..)` to `Heap(..)`, `Deque(..)` and `Mut Deque(..)`.
    CtorCaller,
    /// A user's type-named head, `fn Good<T>` to `constructor fn Good.new<T>` (`Good.new_empty` when it takes no parameter).
    TypeHead,
    /// `range(n)` to `range(0, n)`.
    RangeEnd,
    /// A std declaration gets its namespace (`fn tag` to `fn Int.tag`).
    DeclNamespace,
    /// A std declaration's base name changes.
    DeclRename,
    /// A caller of a renamed function.
    CallRename,
    /// A declaration the table drops (`range(end)`, a `rename fn`).
    DeclDrop,
    /// A declaration that changes in a way no other kind names (`range`'s default step).
    DeclEdit,
    /// A member (`fn`, `refn`) cut out of a type's or qualifier's body.
    BodyMemberOut,
    /// The members of one body written after its declaration.
    BodyMemberIn,
    /// A `namespace X { .. }` block beside a type `X`, dissolved into `fn X.f`.
    BlockMember,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Kind::ImportPath => "import path",
            Kind::ModuleSelector => "name@module selector",
            Kind::TypeSelector => "name@Type / name@Effect selector",
            Kind::ModuleType => "Type@module type reference",
            Kind::By => "by clause",
            Kind::ModuleMark => "module named on its own: trailing /",
            Kind::RefnSelector => "refn selector",
            Kind::ReplyTo => "replyto selector",
            Kind::CtorCaller => "caller of heap_of / deque_of / mut_deque_of",
            Kind::TypeHead => "type-named head (user)",
            Kind::RangeEnd => "range(n) to range(0, n)",
            Kind::DeclNamespace => "std declaration: namespace",
            Kind::DeclRename => "std declaration: base-name rename",
            Kind::CallRename => "caller of a renamed std function",
            Kind::DeclDrop => "dropped declaration",
            Kind::DeclEdit => "declaration edited",
            Kind::BodyMemberOut => "member cut out of a body",
            Kind::BodyMemberIn => "body members written after their type (one per body)",
            Kind::BlockMember => "namespace block beside its type dissolved",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edit {
    pub start: usize,
    pub end: usize,
    pub text: String,
    pub kind: Kind,
}

impl Edit {
    pub fn replace(start: usize, end: usize, text: impl Into<String>, kind: Kind) -> Edit {
        Edit { start, end, text: text.into(), kind }
    }
    pub fn insert(at: usize, text: impl Into<String>, kind: Kind) -> Edit {
        Edit { start: at, end: at, text: text.into(), kind }
    }
}

/// Applies `edits` to `text`. Identical duplicate edits are merged; any other
/// overlap is an error naming both.
pub fn apply(text: &str, edits: &[Edit]) -> Result<String, String> {
    let mut sorted: Vec<&Edit> = edits.iter().collect();
    sorted.sort_by(|a, b| (a.start, a.end, &a.text, a.kind).cmp(&(b.start, b.end, &b.text, b.kind)));
    sorted.dedup_by(|a, b| a == b);
    let mut out = String::with_capacity(text.len() + 64);
    let mut at = 0usize;
    let mut last: Option<&Edit> = None;
    for e in sorted {
        if e.start < at {
            let prev = last.unwrap();
            return Err(format!(
                "edits overlap: {:?} at {}..{} and {:?} at {}..{}",
                prev.text, prev.start, prev.end, e.text, e.start, e.end
            ));
        }
        out.push_str(&text[at..e.start]);
        out.push_str(&e.text);
        at = e.end;
        last = Some(e);
    }
    out.push_str(&text[at..]);
    Ok(out)
}

/// Counts per kind.
pub fn count(edits: &[Edit]) -> BTreeMap<Kind, usize> {
    let mut m = BTreeMap::new();
    for e in edits {
        *m.entry(e.kind).or_insert(0) += 1;
    }
    m
}

/// The 1-based line of a byte offset.
pub fn line_of(text: &str, offset: usize) -> usize {
    text.as_bytes()[..offset.min(text.len())].iter().filter(|b| **b == b'\n').count() + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_in_order_and_merges_duplicates() {
        let e = vec![
            Edit::replace(4, 5, "X", Kind::CallRename),
            Edit::insert(0, ">", Kind::CallRename),
            Edit::replace(4, 5, "X", Kind::CallRename),
        ];
        assert_eq!(apply("abcdefg", &e).unwrap(), ">abcdXfg");
    }

    #[test]
    fn equal_inserts_apart_are_merged_too() {
        let e = vec![
            Edit::insert(2, "A", Kind::CallRename),
            Edit::insert(2, "B", Kind::CallRename),
            Edit::insert(2, "A", Kind::CallRename),
        ];
        assert_eq!(apply("abcd", &e).unwrap(), "abABcd");
    }

    #[test]
    fn overlap_is_an_error() {
        let e = vec![Edit::replace(1, 4, "X", Kind::CallRename), Edit::replace(3, 5, "Y", Kind::CallRename)];
        assert!(apply("abcdefg", &e).is_err());
    }
}
