//! [lsp-namespace] A namespace as an editor target: hover, go-to-definition, references and rename
//! from its header (`namespace Json {`) or from any segment of a dotted full name that writes it
//! (`Json.Deep.Leaf`). The checker sees only the flattened
//! dotted names, so the headers are read from the files' own text.

use salvo_syntax::ast::{Item, NamespaceDecl};
use salvo_syntax::Span;

use super::{markdown_hover, DocView, Server};
use crate::analysis::Analysis;

/// One written `namespace X` header.
pub(super) struct Header {
    pub file: usize,
    /// The full dotted path, `["Json", "Deep"]`.
    pub path: Vec<String>,
    /// The header's name.
    pub name: Span,
    pub docs: Vec<String>,
}

fn collect(file: usize, ns: &NamespaceDecl, prefix: &[String], out: &mut Vec<Header>) {
    let mut path = prefix.to_vec();
    path.push(ns.name.name.clone());
    out.push(Header { file, path: path.clone(), name: ns.name.span, docs: ns.docs.clone() });
    for item in &ns.items {
        if let Item::Namespace(inner) = item {
            collect(file, inner, &path, out);
        }
    }
}

/// The namespace headers written in file `idx`.
fn headers_in(analysis: &Analysis, idx: usize) -> Vec<Header> {
    let mut out = Vec::new();
    let Some(file) = analysis.program.files.get(idx) else { return out };
    if file.is_test || !file.content.contains("namespace ") {
        return out;
    }
    let (module, _) = salvo_syntax::parse_module(&file.content);
    for item in &module.items {
        if let Item::Namespace(ns) = item {
            collect(idx, ns, &[], &mut out);
        }
    }
    out
}

/// Every namespace header of the program's files, std's included.
pub(super) fn headers(analysis: &Analysis) -> Vec<Header> {
    (0..analysis.program.files.len()).flat_map(|idx| headers_in(analysis, idx)).collect()
}

/// A dotted run of names written without spaces: `Json.Deep.Leaf`, as `(name, span)` per segment.
type Chain = Vec<(String, Span)>;

/// The dotted runs in `text` outside comments and strings; the code inside a string's `${ … }`
/// counts.
fn chains(text: &str) -> Vec<Chain> {
    let mut out = Vec::new();
    scan(text, 0, text.len(), &mut out);
    out
}

fn scan(text: &str, from: usize, end: usize, out: &mut Vec<Chain>) {
    let bytes = text.as_bytes();
    let word = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    let mut i = from;
    while i < end {
        match bytes[i] {
            b'/' if bytes.get(i + 1) == Some(&b'/') => {
                while i < end && bytes[i] != b'\n' {
                    i += 1;
                }
            }
            // A character literal: `'"'`, `'\n'`.
            b'\'' => {
                let close = if bytes.get(i + 1) == Some(&b'\\') { i + 3 } else { i + 2 };
                i = if bytes.get(close) == Some(&b'\'') { close + 1 } else { i + 1 };
            }
            b'"' => {
                i += 1;
                while i < end && bytes[i] != b'"' {
                    if bytes[i] == b'\\' {
                        i += 2;
                    } else if bytes[i] == b'$' && bytes.get(i + 1) == Some(&b'{') {
                        let (open, mut depth) = (i + 2, 1);
                        i = open;
                        while i < end && depth > 0 {
                            match bytes[i] {
                                b'{' => depth += 1,
                                b'}' => depth -= 1,
                                _ => {}
                            }
                            i += 1;
                        }
                        scan(text, open, i.saturating_sub(1).max(open), out);
                    } else {
                        i += 1;
                    }
                }
                i += 1;
            }
            b if (b.is_ascii_alphabetic() || b == b'_') && (i == from || !(word(bytes[i - 1]) || bytes[i - 1] == b'.')) => {
                let mut chain: Chain = Vec::new();
                loop {
                    let start = i;
                    while i < end && word(bytes[i]) {
                        i += 1;
                    }
                    chain.push((text[start..i].to_string(), Span::new(start as u32, i as u32)));
                    if bytes.get(i) == Some(&b'.') && bytes.get(i + 1).is_some_and(|b| b.is_ascii_alphabetic() || *b == b'_') {
                        i += 1;
                    } else {
                        break;
                    }
                }
                out.push(chain);
            }
            _ => i += 1,
        }
    }
}

/// The namespace written at `offset` of the file `file`: its full path and the segment's span. A
/// namespace is reached by its full name only, so the segments before the cursor are its path.
pub(super) fn namespace_at(analysis: &Analysis, file: usize, content: &str, offset: u32) -> Option<(Vec<String>, Span)> {
    if let Some(h) = headers_in(analysis, file).into_iter().find(|h| h.name.start <= offset && offset <= h.name.end) {
        return Some((h.path, h.name));
    }
    let chain = chains(content).into_iter().find(|c| c.first().is_some_and(|f| f.1.start <= offset) && c.last().is_some_and(|l| offset <= l.1.end))?;
    let j = chain.iter().position(|(_, s)| s.start <= offset && offset <= s.end)?;
    // A namespace is a capitalized name that something follows.
    if j + 1 == chain.len() || !chain[j].0.starts_with(|c: char| c.is_ascii_uppercase()) {
        return None;
    }
    let written: Vec<&str> = chain[..=j].iter().map(|(n, _)| n.as_str()).collect();
    // A type of the same name is what the checker resolves the name to.
    let dotted = written.join(".");
    if analysis.type_completions.get(file).into_iter().flatten().any(|(n, _)| *n == dotted) {
        return None;
    }
    headers(analysis).into_iter().find(|h| h.path.iter().map(String::as_str).eq(written.iter().copied())).map(|h| (h.path, chain[j].1))
}

/// Every place the last segment of the namespace `path` is written: its headers, and each dotted
/// full name that goes through it.
pub(super) fn occurrences(analysis: &Analysis, path: &[String]) -> Vec<(usize, Span)> {
    let mut out: Vec<(usize, Span)> = headers(analysis).iter().filter(|h| h.path == path).map(|h| (h.file, h.name)).collect();
    for (idx, file) in analysis.program.files.iter().enumerate() {
        if file.is_test || !file.content.contains(path[path.len() - 1].as_str()) {
            continue;
        }
        for chain in chains(&file.content) {
            if chain.len() > path.len() && chain[..path.len()].iter().map(|(n, _)| n.as_str()).eq(path.iter().map(String::as_str)) {
                out.push((idx, chain[path.len() - 1].1));
            }
        }
    }
    out.sort_unstable_by_key(|(f, s)| (*f, s.start));
    out.dedup();
    out
}

impl Server<'_> {
    /// The hover on a namespace's name: its path, its docs, and the module it is declared in.
    pub(super) fn namespace_hover(&self, analysis: &Analysis, view: &DocView<'_>, offset: u32) -> Option<lsp_types::Hover> {
        let (path, segment) = namespace_at(analysis, view.file, view.content, offset)?;
        let header = headers(analysis).into_iter().find(|h| h.path == path)?;
        let mut text = format!("```salvo\nnamespace {}\n```", path.join("."));
        if !header.docs.is_empty() {
            text.push_str(&format!("\n\n{}", header.docs.join("\n")));
        }
        let from = analysis.program.files.get(header.file).map(|f| f.module.slashed()).unwrap_or_default();
        text.push_str(&format!("\n\n*({from})*"));
        Some(markdown_hover(text, view.range(segment)))
    }

    /// The headers of the namespace at `offset`, where go-to-definition goes.
    pub(super) fn namespace_definitions(&self, analysis: &Analysis, view: &DocView<'_>, offset: u32) -> Option<Vec<lsp_types::Location>> {
        let (path, _) = namespace_at(analysis, view.file, view.content, offset)?;
        let found: Vec<_> = headers(analysis)
            .into_iter()
            .filter(|h| h.path == path)
            .filter_map(|h| self.site_location(analysis, h.file, h.name))
            .map(|(uri, range)| lsp_types::Location { uri, range })
            .collect();
        (!found.is_empty()).then_some(found)
    }
}

#[cfg(test)]
mod tests {
    use super::chains;

    /// [lsp-namespace] Comments and strings hold no names; the code in a `${ }` and after a
    /// character literal does.
    #[test]
    fn chains_skip_comments_and_strings_but_read_interpolations() {
        let text = "// Json.A\nlet a = '\"' + Json.B\nlet s = \"Json.C ${Json.D.x} \\\" Json.E\"\nJson.F";
        let names: Vec<String> = chains(text).iter().map(|c| c.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>().join(".")).collect();
        assert!(names.contains(&"Json.B".to_string()) && names.contains(&"Json.D.x".to_string()) && names.contains(&"Json.F".to_string()), "{names:?}");
        assert!(!names.iter().any(|n| matches!(n.as_str(), "Json.A" | "Json.C" | "Json.E")), "{names:?}");
    }
}
