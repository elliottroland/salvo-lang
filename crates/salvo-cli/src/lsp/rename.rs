//! The renames beyond a declaration's own name [lsp-rename-more]: a test's
//! name (the string after `test`), and a module, from any segment of its path
//! (the import paths and `/` paths that write the segment, and the files or
//! directory it names).

use std::collections::HashMap;

use lsp_types::{
    DocumentChangeOperation, DocumentChanges, OptionalVersionedTextDocumentIdentifier, Range,
    RenameFile, ResourceOp, TextDocumentEdit, TextEdit, Url, WorkspaceEdit,
};
use salvo_syntax::ast::Item;
use salvo_syntax::Span;

use super::{module_at, span_text, DocView, Server};
use crate::analysis::Analysis;
use salvo_core::Checked;

/// What a rename of something other than a declaration would touch.
pub(super) enum Other {
    /// A test's name: the range inside its quotes.
    TestName(Range),
    /// [lsp-rename-module] The module path segment the cursor is on, and the path up to it: renaming
    /// `core` of `std/core/list` renames the directory every module under `std/core` lives in.
    Module { segment: Range, prefix: Vec<String> },
    /// [union-tag-scope] A tag a union declares, at its declaration or a use: the range under the
    /// cursor and the index of its `Analysis::tag_sites` entry.
    Tag { range: Range, site: usize },
    /// [lsp-namespace] A namespace's name, at its header or in a full name through it.
    Namespace { range: Range, path: Vec<String> },
}

fn valid_module_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase() || c == '_')
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// The test whose name is under `offset`, read from the buffer's text — the
/// analysed program has turned its tests into fns.
fn test_name_at(content: &str, offset: u32) -> Option<Span> {
    let (mut module, _) = salvo_syntax::parse_module(content);
    // [mod-namespace] As the analysed program has them.
    salvo_syntax::desugar::flatten_namespaces(&mut module);
    module.items.iter().find_map(|item| match item {
        Item::Test(t) if t.name_span.start <= offset && offset <= t.name_span.end => {
            let text = span_text(content, t.name_span);
            let inner = text.strip_prefix('"')?.strip_suffix('"')?;
            let start = t.name_span.start + 1;
            Some(Span::new(start, start + inner.len() as u32))
        }
        _ => None,
    })
}

/// The runs of module-name characters in written path text, as byte ranges: the segments, whatever
/// separates them (`/`, or the `.` of an import).
fn segment_runs(text: &str) -> Vec<(usize, usize)> {
    let mut runs = Vec::new();
    let mut start = None;
    for (i, c) in text.char_indices() {
        let part = c.is_alphanumeric() || c == '_';
        match (part, start) {
            (true, None) => start = Some(i),
            (false, Some(s)) => {
                runs.push((s, i));
                start = None;
            }
            _ => {}
        }
    }
    if let Some(s) = start {
        runs.push((s, text.len()));
    }
    runs
}

/// [lsp-rename-module] Every place the last segment of `prefix` is written as that segment of a
/// module path under `prefix`, as `(file, span)`: in import paths, and in the `/` paths that name
/// a module by a suffix of its path (`list/` for `std/core/list`: the segments are aligned to the
/// end of the module's full path).
fn module_segments(analysis: &Analysis, checked: &Checked, prefix: &[String]) -> Vec<(usize, Span)> {
    let mut out = Vec::new();
    let Some(k) = prefix.len().checked_sub(1) else { return out };
    for (idx, m) in analysis.program.modules.iter().enumerate() {
        for item in &m.items {
            let Item::Import(decl) = item else { continue };
            if decl.path.len() > k && decl.path[..=k].iter().zip(prefix).all(|(seg, want)| seg.name == *want) {
                out.push((idx, decl.path[k].span));
            }
        }
    }
    for (key, m) in checked.refs.iter().filter_map(|(key, r)| Some((key, r.module()?))) {
        if !m.0.starts_with(prefix) || !key.span.is_written() {
            continue;
        }
        let file = key.file();
        let Some(f) = analysis.program.files.get(file) else { continue };
        let runs = segment_runs(span_text(&f.content, key.span));
        let Some(j) = k.checked_sub(m.0.len().saturating_sub(runs.len())).filter(|&j| j < runs.len() && runs.len() <= m.0.len()) else { continue };
        out.push((file, Span::new(key.span.start + runs[j].0 as u32, key.span.start + runs[j].1 as u32)));
    }
    out.sort_unstable_by_key(|(f, s)| (*f, s.start));
    out.dedup();
    out
}

impl Server<'_> {
    /// What `offset` names, when it is a test or a module rather than a
    /// declaration.
    pub(super) fn other_rename_target(
        &self,
        analysis: &Analysis,
        checked: &Checked,
        view: &DocView<'_>,
        offset: u32,
    ) -> Option<Other> {
        if let Some(span) = test_name_at(view.content, offset) {
            return Some(Other::TestName(super::span_to_range(view.content, span)));
        }
        if let Some((site, span)) = analysis.tag_sites.iter().enumerate().find_map(|(i, t)| {
            std::iter::once((t.file, t.span))
                .chain(t.uses.iter().copied())
                .find(|(f, s)| *f == view.file && s.start <= offset && offset <= s.end)
                .map(|(_, s)| (i, s))
        }) {
            return Some(Other::Tag { range: super::span_to_range(view.content, span), site });
        }
        if let Some((path, span)) = super::namespace::namespace_at(analysis, view.file, view.content, offset) {
            return Some(Other::Namespace { range: super::span_to_range(view.content, span), path });
        }
        let (span, module) = module_at(analysis, checked, view.file, offset)?;
        // The segment under the cursor, and which segment of the module's full path it is.
        let runs = segment_runs(span_text(view.content, span));
        let rel = (offset - span.start) as usize;
        let j = runs.iter().position(|&(s, e)| s <= rel && rel <= e)?;
        let idx = (module.0.len().checked_sub(runs.len())? + j).min(module.0.len() - 1);
        let (s, e) = runs[j];
        let segment = Span::new(span.start + s as u32, span.start + e as u32);
        let prefix = module.0[..=idx].to_vec();
        module_segments(analysis, checked, &prefix)
            .into_iter()
            .any(|(file, found)| file == view.file && found == segment)
            .then(|| Other::Module { segment: super::span_to_range(view.content, segment), prefix })
    }

    /// The edit for a test or module rename found by `other_rename_target`.
    pub(super) fn rename_other(
        &self,
        analysis: &Analysis,
        checked: &Checked,
        view: &DocView<'_>,
        target: Other,
        new_name: &str,
    ) -> Result<Option<WorkspaceEdit>, String> {
        match target {
            Other::Tag { site, .. } => {
                let Some(first) = new_name.chars().next() else { return Err("a tag's name is empty".to_string()) };
                if !first.is_uppercase() || !new_name.chars().all(|c| c.is_alphanumeric() || c == '_') {
                    return Err("a tag's name is a capitalized identifier".to_string());
                }
                let tag = &analysis.tag_sites[site];
                if analysis.program.files.get(tag.file).is_some_and(|f| f.is_std && !f.is_shadow) {
                    return Err("this tag is declared in the standard library and cannot be renamed".to_string());
                }
                if tag.taken.iter().any(|t| t == new_name) {
                    return Err(format!("`{new_name}` is already an arm of this union"));
                }
                if analysis.type_completions.get(tag.file).is_some_and(|ts| ts.iter().any(|(t, _)| t == new_name)) {
                    return Err(format!("`{new_name}` names a type in scope where the tag is declared: a bare name that is both is ambiguous"));
                }
                let mut seen: Vec<(usize, u32, u32)> = Vec::new();
                let mut by_uri: HashMap<Url, Vec<TextEdit>> = HashMap::new();
                for (file, span) in std::iter::once((tag.file, tag.span)).chain(tag.uses.iter().copied()) {
                    if seen.contains(&(file, span.start, span.end)) {
                        continue;
                    }
                    seen.push((file, span.start, span.end));
                    let (uri, range) = self
                        .site_location(analysis, file, span)
                        .ok_or_else(|| "one occurrence has no editable location".to_string())?;
                    by_uri.entry(uri).or_default().push(TextEdit { range, new_text: new_name.to_string() });
                }
                Ok(Some(WorkspaceEdit { changes: Some(by_uri), ..Default::default() }))
            }
            Other::Namespace { path, .. } => {
                let Some(first) = new_name.chars().next() else { return Err("a namespace's name is empty".to_string()) };
                if !first.is_ascii_uppercase() || !new_name.chars().all(|c| c.is_alphanumeric() || c == '_') {
                    return Err("a namespace's name is a capitalized identifier".to_string());
                }
                let sites = super::namespace::occurrences(analysis, &path);
                if sites.iter().any(|&(file, _)| analysis.program.files.get(file).is_some_and(|f| f.is_std && !f.is_shadow)) {
                    return Err("this namespace is declared in the standard library and cannot be renamed".to_string());
                }
                let mut by_uri: HashMap<Url, Vec<TextEdit>> = HashMap::new();
                for (file, span) in sites {
                    let (uri, range) = self
                        .site_location(analysis, file, span)
                        .ok_or_else(|| "one occurrence has no editable location".to_string())?;
                    by_uri.entry(uri).or_default().push(TextEdit { range, new_text: new_name.to_string() });
                }
                Ok(Some(WorkspaceEdit { changes: Some(by_uri), ..Default::default() }))
            }
            Other::TestName(range) => {
                if new_name.is_empty() || new_name.contains(['"', '\n', '\\']) || new_name.contains("${") {
                    return Err("a test's name is a plain string: no quotes, newlines, backslashes or interpolation".to_string());
                }
                let uri = self.uri_of(analysis, view.file)?;
                Ok(Some(WorkspaceEdit {
                    changes: Some(HashMap::from([(uri, vec![TextEdit { range, new_text: new_name.to_string() }])])),
                    ..Default::default()
                }))
            }
            Other::Module { prefix, .. } => {
                if !valid_module_name(new_name) {
                    return Err("a module's name is lowercase letters, digits and `_`".to_string());
                }
                if !self.file_renames {
                    return Err("renaming a module renames its files; this editor does not support that".to_string());
                }
                // The files it names: `shapes.sv`, its annex and its backend companions, and the
                // directory `shapes/` when a segment on the way to deeper modules.
                let stem = prefix.join("/");
                let own = |name: &str| {
                    name == format!("{stem}.sv")
                        || (name.starts_with(&format!("{stem}.")) && name.ends_with(".sv") && !name[stem.len() + 1..].contains('/'))
                };
                let files: Vec<usize> = (0..analysis.program.files.len()).filter(|&i| own(&analysis.program.files[i].name)).collect();
                let below: Vec<usize> = (0..analysis.program.files.len())
                    .filter(|&i| analysis.program.files[i].name.starts_with(&format!("{stem}/")))
                    .collect();
                if files.is_empty() && below.is_empty() {
                    return Err("this module has no file of its own to rename".to_string());
                }
                if files.iter().chain(&below).any(|&i| {
                    let f = &analysis.program.files[i];
                    f.is_std && !f.is_shadow
                }) {
                    return Err("this module is part of the standard library and cannot be renamed".to_string());
                }
                let mut by_uri: HashMap<Url, Vec<TextEdit>> = HashMap::new();
                for (file, span) in module_segments(analysis, checked, &prefix) {
                    let (uri, range) = self
                        .site_location(analysis, file, span)
                        .ok_or_else(|| "one occurrence has no editable location".to_string())?;
                    by_uri.entry(uri).or_default().push(TextEdit { range, new_text: new_name.to_string() });
                }
                let mut ops: Vec<DocumentChangeOperation> = by_uri
                    .into_iter()
                    .map(|(uri, edits)| {
                        DocumentChangeOperation::Edit(TextDocumentEdit {
                            text_document: OptionalVersionedTextDocumentIdentifier { uri, version: None },
                            edits: edits.into_iter().map(lsp_types::OneOf::Left).collect(),
                        })
                    })
                    .collect();
                let last = prefix.last().cloned().unwrap_or_default();
                for i in files {
                    let (old_uri, _) = self
                        .site_location(analysis, i, Span::new(0, 0))
                        .ok_or_else(|| "a file of the module has no location".to_string())?;
                    let name = &analysis.program.files[i].name;
                    let file_name = name.rsplit('/').next().unwrap_or(name);
                    let renamed = format!("{new_name}{}", &file_name[last.len()..]);
                    let mut new_uri = old_uri.clone();
                    new_uri
                        .path_segments_mut()
                        .map_err(|_| "cannot rename this file".to_string())?
                        .pop()
                        .push(&renamed);
                    ops.push(DocumentChangeOperation::Op(ResourceOp::Rename(RenameFile {
                        old_uri,
                        new_uri,
                        options: None,
                        annotation_id: None,
                    })));
                }
                if let Some(&first) = below.first() {
                    let depth = analysis.program.files[first].name[stem.len() + 1..].split('/').count();
                    let (file_uri, _) = self
                        .site_location(analysis, first, Span::new(0, 0))
                        .ok_or_else(|| "a file of the module has no location".to_string())?;
                    let mut old_uri = file_uri;
                    {
                        let mut segments = old_uri.path_segments_mut().map_err(|_| "cannot rename this directory".to_string())?;
                        for _ in 0..depth {
                            segments.pop();
                        }
                    }
                    let mut new_uri = old_uri.clone();
                    new_uri.path_segments_mut().map_err(|_| "cannot rename this directory".to_string())?.pop().push(new_name);
                    ops.push(DocumentChangeOperation::Op(ResourceOp::Rename(RenameFile { old_uri, new_uri, options: None, annotation_id: None })));
                }
                Ok(Some(WorkspaceEdit {
                    document_changes: Some(DocumentChanges::Operations(ops)),
                    ..Default::default()
                }))
            }
        }
    }

    /// The URI the client knows file `idx` by.
    fn uri_of(&self, analysis: &Analysis, idx: usize) -> Result<Url, String> {
        self.site_location(analysis, idx, Span::new(0, 0))
            .map(|(uri, _)| uri)
            .ok_or_else(|| "this document has no location".to_string())
    }
}
