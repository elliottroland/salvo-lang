//! Salvo inside other files: fenced blocks of Markdown, strings of Rust sources.
//!
//! No checker sees these, so only the rules that need none apply (imports,
//! selectors, a user's type-named heads by their written form). A snippet that
//! is a statement fragment is parsed inside a wrapper function; one that does
//! not parse either way is reported and left alone.

use std::collections::{BTreeSet, HashMap};

use crate::driver::Groups;
use crate::edit::Edit;
use crate::syntax::{self, Note, Out, View};

const WRAP_HEAD: &str = "fn snippet_wrapper() {\n";
const WRAP_TAIL: &str = "\n}\n";

pub struct Snippet {
    pub edits: Vec<Edit>,
    pub notes: Vec<Note>,
    pub parsed: bool,
}

fn run(text: &str, groups: Groups) -> Option<Out> {
    let (mut module, diags) = salvo_syntax::parse_module(text);
    if diags.iter().any(|d| d.is_error()) {
        if std::env::var_os("NAMING_MIGRATE_DEBUG").is_some() {
            eprintln!("snippet does not parse: {}", diags.iter().find(|d| d.is_error()).map(|d| d.message.clone()).unwrap_or_default());
        }
        return None;
    }
    let bases = BTreeSet::new();
    let view = View {
        text,
        checks: false,
        std_tree: false,
        calls: HashMap::new(),
        decls: HashMap::new(),
        rows: Vec::new(),
        ctors: groups.ctors,
        renames: false,
        namespaces: false,
        groups,
        fragment: true,
        renamed_bases: &bases,
        module: Vec::new(),
    };
    let mut out = Out::default();
    syntax::with_fragment_info(|| syntax::rewrite(&view, &mut module, &mut out));
    Some(out)
}

/// The edits for one snippet of Salvo, in its own offsets.
pub fn rewrite_snippet(text: &str, groups: Groups) -> Snippet {
    if let Some(out) = run(text, groups) {
        return Snippet { edits: out.edits, notes: out.notes, parsed: true };
    }
    let wrapped = format!("{WRAP_HEAD}{text}{WRAP_TAIL}");
    if let Some(out) = run(&wrapped, groups) {
        let (lo, hi) = (WRAP_HEAD.len(), WRAP_HEAD.len() + text.len());
        let edits = out
            .edits
            .into_iter()
            .filter(|e| e.start >= lo && e.end <= hi)
            .map(|e| Edit { start: e.start - lo, end: e.end - lo, ..e })
            .collect();
        let notes = out.notes.into_iter().filter(|n| n.offset >= lo && n.offset <= hi).map(|n| Note { offset: n.offset - lo, ..n }).collect();
        return Snippet { edits, notes, parsed: true };
    }
    Snippet { edits: Vec::new(), notes: Vec::new(), parsed: false }
}

/// Whether a snippet may hold anything the syntax rules rewrite.
fn might_need(text: &str, groups: Groups) -> bool {
    // a body that may hold members: a type or qualifier with a `{`
    if groups.members && ["struct ", "type ", "qualifier ", "namespace "].iter().any(|t| text.contains(t)) && text.contains("fn ") | text.contains("refn ") {
        return true;
    }
    if groups.modules && ["import ", " by ", "//"].iter().any(|t| text.contains(t)) {
        return true;
    }
    ["import ", "@", "List(", "List<", "Map(", "Map<", "Set(", "Set<", "SortedSet", "SortedMap", "Mut ", "Str(", " by ", "replyto", "refn "].iter().any(|t| text.contains(t))
}

/// Whether a string looks like Salvo source and not a message or an expected output: it has a declaration or
/// statement keyword (a newline alone does not make a program).
fn looks_like_salvo(text: &str) -> bool {
    ["let ", "fn ", "import ", "return ", "struct ", "type ", "effect ", "handler ", "qualifier ", "namespace ", "test \"", "for ", "when ", "refn "]
        .iter()
        .any(|t| text.starts_with(t) || text.contains(&format!(" {t}")) || text.contains(&format!("\n{t}")) || text.contains(&format!("{{{t}")))
}

pub struct Found {
    pub edits: Vec<Edit>,
    pub notes: Vec<Note>,
    /// Snippets with something to rewrite that did not parse.
    pub unparsed: Vec<usize>,
    pub snippets: usize,
}

/// The fenced ```` ```salvo ```` and ```` ```no-check ```` blocks of a Markdown file.
pub fn markdown(text: &str, groups: Groups) -> Found {
    let mut found = Found { edits: Vec::new(), notes: Vec::new(), unparsed: Vec::new(), snippets: 0 };
    let mut offset = 0usize;
    let mut open: Option<(usize, bool, String)> = None; // content start, is salvo, the fence marker
    for line in text.split_inclusive('\n') {
        let trimmed = line.trim_end_matches(['\n', '\r']);
        let t = trimmed.trim_start();
        match &open {
            None => {
                if let Some(rest) = t.strip_prefix("```") {
                    let marker: String = "`".repeat(3 + rest.chars().take_while(|c| *c == '`').count());
                    let info = rest.trim_start_matches('`').trim();
                    let salvo = matches!(info, "salvo" | "no-check");
                    open = Some((offset + line.len(), salvo, marker));
                }
            }
            Some((start, salvo, marker)) => {
                if t.starts_with(marker.as_str()) && t.trim_start_matches('`').is_empty() {
                    if *salvo {
                        let content = &text[*start..offset];
                        if might_need(content, groups) {
                            found.snippets += 1;
                            let s = rewrite_snippet(content, groups);
                            if !s.parsed {
                                found.unparsed.push(*start);
                            }
                            found.edits.extend(s.edits.into_iter().map(|e| Edit { start: e.start + start, end: e.end + start, ..e }));
                            found.notes.extend(s.notes.into_iter().map(|n| Note { offset: n.offset + start, ..n }));
                        }
                    }
                    open = None;
                }
            }
        }
        offset += line.len();
    }
    found
}

/// One string literal of a Rust source: where its text starts and ends in the file, the text it decodes to,
/// and for each decoded byte the file offset it came from.
struct Lit {
    raw: bool,
    decoded: String,
    map: Vec<usize>,
}

fn rust_literals(src: &str) -> Vec<Lit> {
    let b = src.as_bytes();
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < b.len() {
        match b[i] {
            b'/' if b.get(i + 1) == Some(&b'/') => {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
            }
            b'/' if b.get(i + 1) == Some(&b'*') => {
                let mut depth = 1;
                i += 2;
                while i < b.len() && depth > 0 {
                    if b[i] == b'/' && b.get(i + 1) == Some(&b'*') {
                        depth += 1;
                        i += 2;
                    } else if b[i] == b'*' && b.get(i + 1) == Some(&b'/') {
                        depth -= 1;
                        i += 2;
                    } else {
                        i += 1;
                    }
                }
            }
            b'\'' => {
                // a char literal or a lifetime
                if b.get(i + 1) == Some(&b'\\') {
                    // skip the quote, the backslash and the escaped character, then to the closing quote
                    i += 3;
                    while i < b.len() && b[i] != b'\'' {
                        i += 1;
                    }
                    i += 1;
                } else if b.get(i + 2) == Some(&b'\'') {
                    i += 3;
                } else if let Some(c) = src[i + 1..].chars().next() {
                    if src[i + 1 + c.len_utf8()..].starts_with('\'') {
                        i += 2 + c.len_utf8();
                    } else {
                        i += 1;
                    }
                } else {
                    i += 1;
                }
            }
            b'r' | b'b' if is_raw_start(b, i) && !(i > 0 && (b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_')) => {
                let mut j = i + 1;
                if b[i] == b'b' {
                    j += 1;
                }
                let mut hashes = 0;
                while b.get(j) == Some(&b'#') {
                    hashes += 1;
                    j += 1;
                }
                // j is at the quote
                let start = j + 1;
                let close = format!("\"{}", "#".repeat(hashes));
                let end = src[start..].find(&close).map(|k| k + start).unwrap_or(b.len());
                if b[i] != b'b' {
                    let text = &src[start..end];
                    out.push(Lit { raw: true, decoded: text.to_string(), map: (start..=end).collect() });
                }
                i = end + close.len();
            }
            b'"' => {
                let byte_string = i > 0 && b[i - 1] == b'b' && !(i > 1 && (b[i - 2].is_ascii_alphanumeric() || b[i - 2] == b'_'));
                let start = i + 1;
                let mut j = start;
                let mut decoded = String::new();
                let mut map: Vec<usize> = Vec::new();
                let mut ok = true;
                while j < b.len() && b[j] != b'"' {
                    if b[j] == b'\\' {
                        let esc_start = j;
                        j += 1;
                        let c = b.get(j).copied().unwrap_or(b'"');
                        let push = |s: &str, decoded: &mut String, map: &mut Vec<usize>| {
                            for _ in 0..s.len() {
                                map.push(esc_start);
                            }
                            decoded.push_str(s);
                        };
                        match c {
                            b'n' => push("\n", &mut decoded, &mut map),
                            b't' => push("\t", &mut decoded, &mut map),
                            b'r' => push("\r", &mut decoded, &mut map),
                            b'0' => push("\0", &mut decoded, &mut map),
                            b'\\' => push("\\", &mut decoded, &mut map),
                            b'"' => push("\"", &mut decoded, &mut map),
                            b'\'' => push("'", &mut decoded, &mut map),
                            b'\n' | b'\r' => {
                                // line continuation: skip the newline and the next line's indentation
                                while j < b.len() && (b[j] == b' ' || b[j] == b'\t' || b[j] == b'\n' || b[j] == b'\r') {
                                    j += 1;
                                }
                                continue;
                            }
                            b'x' => {
                                let hex = &src[j + 1..(j + 3).min(src.len())];
                                if let Ok(v) = u8::from_str_radix(hex, 16) {
                                    push(&(v as char).to_string(), &mut decoded, &mut map);
                                    j += 2;
                                } else {
                                    ok = false;
                                }
                            }
                            b'u' => {
                                if let Some(close) = src[j..].find('}') {
                                    let hex = &src[j + 2..j + close];
                                    if let Some(ch) = u32::from_str_radix(hex, 16).ok().and_then(char::from_u32) {
                                        push(&ch.to_string(), &mut decoded, &mut map);
                                        j += close;
                                    } else {
                                        ok = false;
                                    }
                                } else {
                                    ok = false;
                                }
                            }
                            _ => ok = false,
                        }
                        j += 1;
                    } else {
                        let ch = src[j..].chars().next().unwrap();
                        for _ in 0..ch.len_utf8() {
                            map.push(j);
                        }
                        decoded.push(ch);
                        j += ch.len_utf8();
                    }
                }
                map.push(j.min(b.len()));
                if ok && !byte_string {
                    out.push(Lit { raw: false, decoded, map });
                }
                i = j + 1;
            }
            _ => i += 1,
        }
    }
    out
}

fn is_raw_start(b: &[u8], i: usize) -> bool {
    let mut j = i;
    if b[j] == b'b' {
        j += 1;
    }
    if b.get(j) != Some(&b'r') {
        return false;
    }
    j += 1;
    while b.get(j) == Some(&b'#') {
        j += 1;
    }
    b.get(j) == Some(&b'"')
}

fn escape_into(text: &str, raw: bool) -> Option<String> {
    if raw {
        return Some(text.to_string());
    }
    if text.contains(['"', '\\']) {
        return None;
    }
    Some(text.replace('\n', "\\n"))
}

/// The Salvo programs inside the string literals of a Rust source.
pub fn rust_source(src: &str, groups: Groups) -> Found {
    let mut found = Found { edits: Vec::new(), notes: Vec::new(), unparsed: Vec::new(), snippets: 0 };
    for lit in rust_literals(src) {
        if !might_need(&lit.decoded, groups) || !looks_like_salvo(&lit.decoded) {
            continue;
        }
        found.snippets += 1;
        // A Rust test of the body-member refusal itself keeps its body members.
        let at = lit.map[0];
        let fn_start = src[..at].rfind("\nfn ").unwrap_or(0);
        let fn_end = src[at..].find("\nfn ").map_or(src.len(), |i| at + i);
        let tests_refusal = groups.members && src[fn_start..fn_end].contains("body_member");
        let groups = if tests_refusal { Groups { members: false, ..groups } } else { groups };
        let s = rewrite_snippet(&lit.decoded, groups);
        if !s.parsed {
            found.unparsed.push(lit.map[0]);
            continue;
        }
        for e in s.edits {
            let (start, end) = (lit.map[e.start], lit.map[e.end]);
            match escape_into(&e.text, lit.raw) {
                Some(text) if end >= start => found.edits.push(Edit { start, end, text, kind: e.kind }),
                _ => found.notes.push(Note { kind: "rust-string", offset: start, msg: format!("an edit in a Rust string could not be written: `{}`", e.text) }),
            }
        }
        found.notes.extend(s.notes.into_iter().map(|n| Note { offset: lit.map[n.offset], ..n }));
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_escaped_quote_char_does_not_end_early() {
        let src = "let q = '\\''; let s = \"List(1)\";";
        let lits = rust_literals(src);
        assert_eq!(lits.len(), 1);
        assert_eq!(lits[0].decoded, "List(1)");
    }

    #[test]
    fn a_test_of_the_body_member_refusal_keeps_its_members() {
        let src = "#[test]\nfn refused() {\n    let r = body_member_ids(\"struct J {\\n    n: Int\\n    fn f(j: J) -> Int {\\n        return j.n\\n    }\\n}\\n\");\n}\n#[test]\nfn moved() {\n    let s = \"struct J {\\n    n: Int\\n    fn f(j: J) -> Int {\\n        return j.n\\n    }\\n}\\n\";\n}\n";
        let found = rust_source(src, Groups::parse("members").unwrap());
        let applied = crate::edit::apply(src, &found.edits).unwrap();
        assert!(applied.contains("body_member_ids(\"struct J {\\n    n: Int\\n    fn f(j: J)"), "the refusal's test is left: {applied}");
        assert!(applied.contains("fn J.f(j: J)"), "another test's body member moves: {applied}");
    }

    #[test]
    fn output_and_messages_are_not_programs() {
        assert!(!looks_like_salvo("Set()\n"));
        assert!(!looks_like_salvo("List(1, 2)\nMap()\n"));
        assert!(!looks_like_salvo("an @ in a message"));
        assert!(looks_like_salvo("    let xs = Mut List(1)\n"));
        assert!(looks_like_salvo("fn main() { let a = List(1) }"));
    }

    #[test]
    fn decodes_escapes_and_maps_back() {
        let src = "let s = \"a\\nb\"; let r = r#\"x\"y\"#;";
        let lits = rust_literals(src);
        assert_eq!(lits.len(), 2);
        assert_eq!(lits[0].decoded, "a\nb");
        assert_eq!(&src[lits[0].map[0]..lits[0].map[1]], "a");
        assert_eq!(lits[1].decoded, "x\"y");
    }
}
