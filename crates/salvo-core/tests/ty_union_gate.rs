//! [union-model] The grep gate on `Ty::Union(..)` patterns. A reader that
//! matches the legacy union variant directly does not see a [`Ty::Subset`] or
//! a [`Ty::Free`], and reads it as "not a union" (the fail-open hazard of
//! UNION_TAGS 6b-2). So a *pattern* naming `Ty::Union` must match on
//! `Ty::union_view()` (or `into_union_view()`; for a tuple scrutinee, the
//! element the pattern sits at), or sit in a match with an arm that names
//! `Ty::Subset`/`Ty::Free`, or be listed in `ty_union_allow.txt` with its
//! reason. Constructions (`Ty::Union(vec![..])`) are not patterns and are not
//! checked. The scan reads code only: comments and string literals are blanked
//! first. The test and the allow-list are deleted with the variant (N17b).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// `src` with comments, string literals and char literals blanked (length and
/// newlines kept), so the scan sees code only.
fn mask(src: &str) -> Vec<u8> {
    let b = src.as_bytes();
    let mut out = b.to_vec();
    let n = b.len();
    let blank = |out: &mut Vec<u8>, from: usize, to: usize| {
        for k in from..to.min(n) {
            if out[k] != b'\n' {
                out[k] = b' ';
            }
        }
    };
    let mut i = 0;
    while i < n {
        let c = b[i];
        if b[i..].starts_with(b"//") {
            let j = src[i..].find('\n').map_or(n, |x| i + x);
            blank(&mut out, i, j);
            i = j;
        } else if b[i..].starts_with(b"/*") {
            let j = src[i..].find("*/").map_or(n, |x| i + x + 2);
            blank(&mut out, i, j);
            i = j;
        } else if c == b'"' {
            let mut j = i + 1;
            while j < n && b[j] != b'"' {
                j += if b[j] == b'\\' { 2 } else { 1 };
            }
            blank(&mut out, i + 1, j);
            i = j + 1;
        } else if c == b'\'' {
            // A char literal (`'a'`, `'\n'`, `'\u{1F600}'`) or a lifetime.
            let rest = &src[i + 1..];
            let close = if rest.starts_with('\\') { rest.find('\'').filter(|x| *x <= 12) } else { rest.chars().next().and_then(|ch| rest[ch.len_utf8()..].starts_with('\'').then_some(ch.len_utf8())) };
            match close {
                Some(x) => {
                    blank(&mut out, i + 1, i + 1 + x);
                    i += x + 2;
                }
                None => i += 1,
            }
        } else if c == b'r' && (i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_')) && raw_open(&b[i..]).is_some() {
            let (hashes, len) = raw_open(&b[i..]).unwrap();
            let close = format!("\"{}", "#".repeat(hashes));
            let end = src[i + len..].find(&close).map_or(n, |x| i + len + x + close.len());
            blank(&mut out, i + len, end.saturating_sub(close.len()));
            i = end;
        } else {
            i += 1;
        }
    }
    out
}

/// `r"`, `r#"`, ...: the number of hashes and the length of the opener.
fn raw_open(b: &[u8]) -> Option<(usize, usize)> {
    let hashes = b[1..].iter().take_while(|c| **c == b'#').count();
    (b.get(1 + hashes) == Some(&b'"')).then_some((hashes, 2 + hashes))
}

struct Code<'a> {
    src: &'a str,
    m: Vec<u8>,
    /// For each byte, the innermost bracket group opener around it (or MAX).
    enclosing: Vec<usize>,
    /// For each opener, its closer.
    close: Vec<usize>,
}

impl<'a> Code<'a> {
    fn new(src: &'a str) -> Code<'a> {
        let m = mask(src);
        let n = m.len();
        let mut enclosing = vec![usize::MAX; n];
        let mut close = vec![usize::MAX; n];
        let mut stack: Vec<usize> = Vec::new();
        for i in 0..n {
            enclosing[i] = stack.last().copied().unwrap_or(usize::MAX);
            match m[i] {
                b'(' | b'[' | b'{' => stack.push(i),
                b')' | b']' | b'}' => {
                    if let Some(o) = stack.pop() {
                        close[o] = i;
                    }
                }
                _ => {}
            }
        }
        Code { src, m, enclosing, close }
    }

    fn at(&self, i: usize) -> u8 {
        self.m.get(i).copied().unwrap_or(0)
    }

    fn starts(&self, i: usize, s: &str) -> bool {
        self.m.get(i..).is_some_and(|r| r.starts_with(s.as_bytes()))
    }

    fn text(&self, a: usize, b: usize) -> &str {
        &self.src[a..b]
    }

    fn skip_ws(&self, mut i: usize) -> usize {
        while i < self.m.len() && self.m[i].is_ascii_whitespace() {
            i += 1;
        }
        i
    }

    fn is_word(&self, i: usize, w: &str) -> bool {
        self.starts(i, w) && !self.at(i + w.len()).is_ascii_alphanumeric() && self.at(i + w.len()) != b'_' && (i == 0 || !(self.at(i - 1).is_ascii_alphanumeric() || self.at(i - 1) == b'_'))
    }

    /// Whether the group opened at `g` is the argument list of `matches!`.
    fn is_matches_call(&self, g: usize) -> bool {
        self.at(g) == b'(' && self.text(g.saturating_sub(12), g).trim_end().ends_with("matches!")
    }

    /// What a pattern that ends at `end` is the head of: a match arm, a
    /// `let`, or a `matches!` pattern; `None` for an expression.
    fn follows(&self, end: usize) -> Option<Kind> {
        let i = self.skip_ws(end);
        if i >= self.m.len() {
            return None;
        }
        if self.starts(i, "=>") || self.is_word(i, "if") {
            return Some(Kind::Arm);
        }
        if self.at(i) == b'=' && !self.starts(i, "==") {
            return Some(Kind::Let);
        }
        if self.at(i) == b'|' && !self.starts(i, "||") {
            let mut j = i + 1;
            let mut depth = 0usize;
            while j < self.m.len() {
                let c = self.at(j);
                match c {
                    b'(' | b'[' | b'{' => depth += 1,
                    b')' | b']' | b'}' => {
                        if depth == 0 {
                            let g = self.enclosing[j];
                            if g == usize::MAX {
                                return None;
                            }
                            if self.is_matches_call(g) {
                                return Some(Kind::Matches);
                            }
                            return self.follows(self.close[g] + 1);
                        }
                        depth -= 1;
                    }
                    _ if depth == 0 && self.starts(j, "=>") => return Some(Kind::Arm),
                    _ if depth == 0 && self.is_word(j, "if") => return Some(Kind::Arm),
                    b'=' if depth == 0 && !self.starts(j, "==") && !b"=!<>+-*/%&|^".contains(&self.at(j - 1)) => return Some(Kind::Let),
                    b';' if depth == 0 => return None,
                    _ => {}
                }
                j += 1;
            }
            return None;
        }
        if matches!(self.at(i), b',' | b')' | b']' | b'}') {
            let g = self.enclosing[i];
            if g == usize::MAX {
                return None;
            }
            if self.is_matches_call(g) {
                return Some(Kind::Matches);
            }
            return self.follows(self.close[g] + 1);
        }
        None
    }

    /// The scrutinee text and the body range of the `match` whose arm holds
    /// the pattern at `pos`.
    fn match_head(&self, pos: usize) -> Option<(&str, (usize, usize))> {
        let mut g = self.enclosing[pos];
        while g != usize::MAX {
            if self.at(g) == b'{' {
                let mut j = g;
                while j > 0 && !matches!(self.at(j - 1), b';' | b'{' | b'}') {
                    j -= 1;
                }
                let head = &self.m[j..g];
                let head_s = std::str::from_utf8(head).unwrap_or("");
                let mut found = None;
                let mut from = 0;
                while let Some(k) = head_s[from..].find("match") {
                    let k = from + k;
                    let after = &head_s[k + 5..];
                    let boundary = k == 0 || !(head[k - 1].is_ascii_alphanumeric() || head[k - 1] == b'_');
                    if boundary && after.starts_with(char::is_whitespace) {
                        found = Some(k + 5);
                    }
                    from = k + 5;
                }
                if let Some(k) = found {
                    if !head_s[k..].trim().is_empty() {
                        return Some((self.text(j + k, g).trim(), (g, self.close[g])));
                    }
                }
            }
            g = self.enclosing[g];
        }
        None
    }

    /// The expression a `let`/`if let`/`while let` pattern ending at `end` is
    /// matched against.
    fn let_scrutinee(&self, end: usize) -> Option<&str> {
        let n = self.m.len();
        let mut i = end;
        let mut depth = 0isize;
        let mut eq = None;
        while i < n {
            let c = self.at(i);
            match c {
                b'(' | b'[' | b'{' => depth += 1,
                b')' | b']' | b'}' => depth -= 1,
                b'=' if depth <= 0 && !self.starts(i, "==") && !self.starts(i, "=>") && !b"=!<>+-*/%&|^".contains(&self.at(i - 1)) => {
                    eq = Some(i);
                    break;
                }
                b';' => break,
                _ => {}
            }
            i += 1;
        }
        let eq = eq?;
        let mut j = eq + 1;
        let mut depth = 0isize;
        while j < n {
            let c = self.at(j);
            match c {
                b'(' | b'[' => depth += 1,
                b')' | b']' => depth -= 1,
                b'{' | b';' if depth == 0 => break,
                _ if depth == 0 && (self.starts(j, "&&") || (self.at(j).is_ascii_whitespace() && self.is_word(self.skip_ws(j), "else"))) => break,
                _ => {}
            }
            j += 1;
        }
        Some(self.text(eq + 1, j).trim())
    }

    /// The first argument of the `matches!` call that holds `pos`.
    fn matches_scrutinee(&self, pos: usize) -> Option<&str> {
        let mut g = self.enclosing[pos];
        while g != usize::MAX && !self.is_matches_call(g) {
            g = self.enclosing[g];
        }
        if g == usize::MAX {
            return None;
        }
        let mut depth = 0isize;
        let mut k = g + 1;
        while k < self.close[g] {
            match self.at(k) {
                b'(' | b'[' | b'{' => depth += 1,
                b')' | b']' | b'}' => depth -= 1,
                b',' if depth == 0 => return Some(self.text(g + 1, k).trim()),
                _ => {}
            }
            k += 1;
        }
        None
    }

    /// Whether the body `(open, close)` has an arm whose pattern names
    /// `Ty::Subset` or `Ty::Free`: the match handles sets itself.
    fn names_sets_in_a_pattern(&self, (open, close): (usize, usize)) -> bool {
        ["Ty::Subset", "Ty::Free"].iter().any(|name| {
            let mut from = open;
            while let Some(k) = self.src[from..close].find(name) {
                let at = from + k;
                from = at + name.len();
                let end = match self.at(from) {
                    b' ' | b'{' | b'(' => {
                        let o = self.skip_ws(from);
                        if matches!(self.at(o), b'{' | b'(') { self.close[o] + 1 } else { from }
                    }
                    _ => from,
                };
                if self.follows(end).is_some() {
                    return true;
                }
            }
            false
        })
    }

    /// For a tuple scrutinee `(a, b)` and an arm pattern `(P, Q)` holding the
    /// pattern at `pos`: the scrutinee element `pos` is matched against.
    fn tuple_element<'s>(&self, scrutinee: &'s str, pos: usize) -> Option<&'s str> {
        let t = scrutinee.trim();
        if !(t.starts_with('(') && t.ends_with(')')) {
            return None;
        }
        let mut g = self.enclosing[pos];
        while g != usize::MAX {
            let before = self.m[..g].iter().rposition(|c| !c.is_ascii_whitespace()).map(|i| self.m[i]);
            if self.at(g) == b'(' && matches!(before, Some(b'{' | b',' | b'}' | b'|')) {
                break;
            }
            g = self.enclosing[g];
        }
        if g == usize::MAX {
            return None;
        }
        let (mut idx, mut depth) = (0usize, 0isize);
        for k in g + 1..pos {
            match self.at(k) {
                b'(' | b'[' | b'{' => depth += 1,
                b')' | b']' | b'}' => depth -= 1,
                b',' if depth == 0 => idx += 1,
                _ => {}
            }
        }
        let inner = &t[1..t.len() - 1];
        let (mut parts, mut depth, mut start) = (Vec::new(), 0isize, 0usize);
        for (i, c) in inner.char_indices() {
            match c {
                '(' | '[' | '{' => depth += 1,
                ')' | ']' | '}' => depth -= 1,
                ',' if depth == 0 => {
                    parts.push(&inner[start..i]);
                    start = i + 1;
                }
                _ => {}
            }
        }
        parts.push(&inner[start..]);
        parts.get(idx).copied()
    }

    fn fn_name(&self, pos: usize) -> String {
        let head = &self.src[..pos];
        let mut name = "?";
        let mut from = 0;
        while let Some(k) = head[from..].find("fn ") {
            let k = from + k;
            if k == 0 || !(self.at(k - 1).is_ascii_alphanumeric() || self.at(k - 1) == b'_') {
                let rest = &head[k + 3..];
                let len = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').count();
                if len > 0 {
                    name = &rest[..len];
                }
            }
            from = k + 3;
        }
        name.to_string()
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Arm,
    Let,
    Matches,
}

/// Every pattern in `src` that names `Ty::Union` without reading through the
/// union view: `(line, fn name)`.
fn violations(src: &str) -> Vec<(usize, String)> {
    let code = Code::new(src);
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(k) = code.src[from..].find("Ty::Union") {
        let pos = from + k;
        from = pos + "Ty::Union".len();
        if code.m[pos..].iter().take("Ty::Union".len()).copied().collect::<Vec<u8>>() != b"Ty::Union" || code.at(from).is_ascii_alphanumeric() {
            continue;
        }
        let end = if code.at(from) == b'(' { code.close[from] + 1 } else { from };
        let Some(kind) = code.follows(end) else { continue };
        // [union-recursive] `walk_view` is the union view a walker over a recursive union reads.
        let reads_view = |s: &str| s.contains("union_view") || s.contains("walk_view");
        let ok = match kind {
            Kind::Arm => match code.match_head(pos) {
                Some((scrutinee, body)) => match code.tuple_element(scrutinee, pos) {
                    Some(element) => reads_view(element) || code.names_sets_in_a_pattern(body),
                    None => reads_view(scrutinee) || code.names_sets_in_a_pattern(body),
                },
                None => match code.matches_scrutinee(pos) {
                    Some(s) => reads_view(s),
                    None => false,
                },
            },
            Kind::Let => code.let_scrutinee(end).is_some_and(reads_view),
            Kind::Matches => code.matches_scrutinee(pos).is_some_and(reads_view),
        };
        if !ok {
            let line = code.src[..pos].matches('\n').count() + 1;
            out.push((line, code.fn_name(pos)));
        }
    }
    out
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            rust_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// `(file, fn or "*", reason)` per line of `ty_union_allow.txt`.
fn allowed() -> Vec<(String, String, String)> {
    let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/ty_union_allow.txt")).expect("tests/ty_union_allow.txt");
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| {
            let parts: Vec<&str> = l.splitn(3, " :: ").collect();
            assert_eq!(parts.len(), 3, "ty_union_allow.txt: `file :: fn :: reason`, got `{l}`");
            (parts[0].to_string(), parts[1].to_string(), parts[2].to_string())
        })
        .collect()
}

#[test]
fn no_pattern_names_ty_union_without_the_union_view() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();
    for krate in std::fs::read_dir(&root).unwrap().flatten() {
        rust_files(&krate.path().join("src"), &mut files);
    }
    files.sort();
    let allow = allowed();
    let mut used: BTreeSet<usize> = BTreeSet::new();
    let mut bad = Vec::new();
    for f in &files {
        let rel = f.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/");
        let rel = format!("crates/{rel}");
        let src = std::fs::read_to_string(f).unwrap();
        if !src.contains("Ty::Union") {
            continue;
        }
        for (line, name) in violations(&src) {
            match allow.iter().position(|(file, func, _)| *file == rel && (func == "*" || *func == name)) {
                Some(i) => {
                    used.insert(i);
                }
                None => bad.push(format!("{rel}:{line} in fn {name}")),
            }
        }
    }
    assert!(
        bad.is_empty(),
        "a pattern names `Ty::Union` without `union_view()` (a `Ty::Subset` or `Ty::Free` would not match it). Match on `x.union_view()` / `x.into_union_view()`, \
         use `Ty::union_arms` / `Ty::is_union_like`, or list the function in tests/ty_union_allow.txt with its reason:\n  {}",
        bad.join("\n  ")
    );
    let stale: Vec<String> = allow.iter().enumerate().filter(|(i, _)| !used.contains(i)).map(|(_, (f, n, _))| format!("{f} :: {n}")).collect();
    assert!(stale.is_empty(), "ty_union_allow.txt lists sites that no longer match a bare `Ty::Union` pattern; delete them:\n  {}", stale.join("\n  "));
}

#[test]
fn the_gate_flags_a_bare_match_and_accepts_the_view() {
    let bare = "fn f(t: &Ty) -> usize {\n    match t {\n        Ty::Union(arms) => arms.len(),\n        _ => 0,\n    }\n}\n";
    assert_eq!(violations(bare), vec![(3, "f".to_string())]);
    let viewed = "fn f(t: &Ty) -> usize {\n    match t.union_view() {\n        Ty::Union(arms) => arms.len(),\n        _ => 0,\n    }\n}\n";
    assert!(violations(viewed).is_empty());
    let explicit = "fn f(t: &Ty) -> usize {\n    match t {\n        Ty::Subset { .. } | Ty::Free { .. } => 1,\n        Ty::Union(arms) => arms.len(),\n        _ => 0,\n    }\n}\n";
    assert!(violations(explicit).is_empty());
    // A set named only in an arm's body is not handled by the match.
    let in_body = "fn f(t: &Ty) -> Ty {\n    match t {\n        Ty::Union(arms) => Ty::Subset { a: 1 },\n        _ => t.clone(),\n    }\n}\n";
    assert_eq!(violations(in_body), vec![(3, "f".to_string())]);
}

#[test]
fn the_gate_reads_let_forms_and_matches_calls() {
    let iflet = "fn f(t: &Ty) {\n    if let Ty::Union(arms) = t {\n        drop(arms);\n    }\n}\n";
    assert_eq!(violations(iflet), vec![(2, "f".to_string())]);
    let letelse = "fn f(t: &Ty) {\n    let Ty::Union(arms) = t.strip_quals().union_view() else { return };\n}\n";
    assert!(violations(letelse).is_empty());
    let matches_bare = "fn f(t: &Ty) -> bool {\n    matches!(t, Ty::Union(_))\n}\n";
    assert_eq!(violations(matches_bare), vec![(2, "f".to_string())]);
    let matches_view = "fn f(t: &Ty) -> bool {\n    matches!(t.union_view(), Ty::Union(a) if a.len() > 2)\n}\n";
    assert!(violations(matches_view).is_empty());
    // Only the element the pattern sits at has to be viewed.
    let tuple_ok = "fn f(a: &Ty, b: &Ty) -> bool {\n    match (a.union_view(), b) {\n        (Ty::Union(x), _) => x.is_empty(),\n        _ => false,\n    }\n}\n";
    assert!(violations(tuple_ok).is_empty());
    let tuple_bad = "fn f(a: &Ty, b: &Ty) -> bool {\n    match (a.union_view(), b) {\n        (_, Ty::Union(x)) => x.is_empty(),\n        _ => false,\n    }\n}\n";
    assert_eq!(violations(tuple_bad), vec![(3, "f".to_string())]);
    let nested = "fn f(t: &Ty) -> bool {\n    match (a, t) {\n        (Some(x), Ty::Union(_)) | (None, Ty::Tuple(_)) => true,\n        _ => false,\n    }\n}\n";
    assert_eq!(violations(nested), vec![(3, "f".to_string())]);
}

#[test]
fn the_gate_ignores_constructions_comments_and_strings() {
    let src = "fn f() -> Ty {\n    // Ty::Union(a) => in a comment\n    let s = \"match x { Ty::Union(a) => 1 }\";\n    let u = Ty::Union(vec![a, b]);\n    foo(Ty::Union(v)); Ty::Union(w)\n}\n";
    assert!(violations(src).is_empty());
    let after_arm = "fn f(t: &Ty) -> Ty {\n    match t.union_view() {\n        Ty::Union(arms) => Ty::Union(arms.clone()),\n        Ty::Tuple(_) => Ty::Union(vec![]),\n        _ => t.clone(),\n    }\n}\n";
    assert!(violations(after_arm).is_empty());
}
