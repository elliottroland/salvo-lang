//! [union-tag-payload-primary] A tag's payload is one primary expression.
//!
//! The parser reads a run of capitalized names before a `{` or a `(` as a type
//! (`Mut Cell { .. }`, `Mut List(1, 2)`) and cannot tell a tag from a
//! qualifier, so `Err Invalid Diagnostic { .. }` arrives as a struct literal of
//! the type `Err Invalid Diagnostic` and `Err Invalid(d)` as a call of the
//! joined name `Err_Invalid`. A name the program's unions declare as a tag and
//! no qualifier answers to cannot be a qualifier, so here, over the whole
//! program (the one place that knows every declared tag), such a leading name
//! is split off: `Err Invalid Diagnostic { .. }` becomes `Err (Invalid
//! Diagnostic { .. })`. Nothing that was accepted changes meaning: a literal or
//! call led by a tag was refused (`union-tag-apply:joined`).

use std::collections::HashSet;

use salvo_syntax::ast::{Expr, Ident, Type, TypeRef};
use salvo_syntax::visit::Visitor;
use salvo_syntax::visit_mut::MutVisitor;

use crate::expand::ModuleSlot;
use crate::source::SourceFile;

/// Splits the leading tag off every literal and type-named call that begins
/// with one, in the files of the program that are not std's, and renumbers
/// what it changed.
pub fn apply<M: ModuleSlot>(files: &[SourceFile], modules: &mut [M]) {
    // A tag is also written qualified by its union (`Json.Object`), as `Union.Tag`.
    let tags: HashSet<String> = {
        let units: Vec<_> = files.iter().zip(modules.iter()).map(|(f, m)| (&f.module, m.borrow())).collect();
        crate::ceiling::declared_tags_over(&units).iter().flat_map(|t| [t.name.name.clone(), format!("{}.{}", t.decl.name.name, t.name.name)]).collect()
    };
    if tags.is_empty() {
        return;
    }
    for (file, slot) in files.iter().zip(modules.iter_mut()) {
        if file.is_std {
            continue;
        }
        let mut found = Finder { tags: &tags, found: false };
        for item in &slot.borrow().items {
            crate::check_cache::walk_item(&mut found, item);
        }
        if !found.found {
            continue;
        }
        let module = slot.module_mut();
        let mut splitter = Splitter { tags: &tags };
        salvo_syntax::node_id::walk_module(&mut splitter, module);
        salvo_syntax::node_id::number(module);
    }
}

struct Finder<'a> {
    tags: &'a HashSet<String>,
    found: bool,
}

impl Visitor for Finder<'_> {
    fn visit_expr(&mut self, expr: &Expr) {
        self.found |= led_by_tag(expr, self.tags).is_some();
    }
}

struct Splitter<'a> {
    tags: &'a HashSet<String>,
}

impl MutVisitor for Splitter<'_> {
    fn visit_expr(&mut self, expr: &mut Expr) {
        if led_by_tag(expr, self.tags).is_none() {
            return;
        }
        let placeholder = Expr::Placeholder { span: expr.span() };
        *expr = match std::mem::replace(expr, placeholder) {
            Expr::StructLit { ty: Some(Type::Named { mut qualifiers, base }), fields, span } => {
                let lead = qualifiers.remove(0);
                let inner_start = qualifiers.first().map_or(base.span, |q| q.span);
                Expr::Tag {
                    tag: lead.name,
                    payload: Box::new(Expr::StructLit { ty: Some(Type::Named { qualifiers, base }), fields, span: inner_start.to(span) }),
                    dot: false,
                    span,
                }
            }
            // `Json.Object(m)`: a qualified tag applied to its payload, as `Object(m)` is.
            Expr::Call { callee, type_args, mut args, named, span } if matches!(&*callee, Expr::Ident(n) if qualified_tag(&n.name, self.tags)) => {
                let Expr::Ident(name) = *callee else { unreachable!("matched an identifier") };
                debug_assert!(type_args.is_empty() && named.is_empty() && args.len() == 1);
                Expr::Tag { tag: name, payload: Box::new(args.remove(0)), dot: false, span }
            }
            Expr::Call { callee, type_args, args, named, span } => {
                let Expr::Ident(name) = *callee else { unreachable!("led_by_tag matched a call by its identifier") };
                let tag = joined_tag(&name.name, self.tags).expect("led_by_tag found the tag");
                let rest = name.name[tag.len() + 1..].to_string();
                let (mut tag_span, mut rest_span) = (name.span, name.span);
                tag_span.end = name.span.start + tag.len() as u32;
                rest_span.start = name.span.end - rest.len() as u32;
                let payload = Expr::Call { callee: Box::new(Expr::Ident(Ident { name: rest, span: rest_span })), type_args, args, named, span: rest_span.to(span) };
                Expr::Tag { tag: Ident { name: tag.clone(), span: tag_span }, payload: Box::new(payload), dot: false, span }
            }
            other => other,
        };
    }
}

/// Whether `e` is a struct literal or type-named call whose first written name is a declared tag.
fn led_by_tag(e: &Expr, tags: &HashSet<String>) -> Option<()> {
    match e {
        Expr::StructLit { ty: Some(Type::Named { qualifiers, .. }), .. } => {
            let lead: &TypeRef = qualifiers.first()?;
            let plain = lead.args.is_empty() && lead.value_args.is_empty() && lead.from.is_empty() && lead.at.is_none() && !lead.binder && !lead.name.name.contains('.');
            (plain && tags.contains(&lead.name.name)).then_some(())
        }
        Expr::Call { callee, type_args, args, named, .. } => {
            let Expr::Ident(name) = &**callee else { return None };
            if qualified_tag(&name.name, tags) {
                return (type_args.is_empty() && named.is_empty() && args.len() == 1 && !matches!(args[0], Expr::Spread { .. })).then_some(());
            }
            joined_tag(&name.name, tags).map(|_| ())
        }
        _ => None,
    }
}

/// The longest declared tag a joined type-named call's key (`Err_Invalid`) begins with, followed
/// by `_` and a capitalized name.
fn joined_tag<'a>(key: &str, tags: &'a HashSet<String>) -> Option<&'a String> {
    tags.iter()
        .filter(|t| key.strip_prefix(t.as_str()).is_some_and(|r| r.starts_with('_') && r[1..].starts_with(|c: char| c.is_uppercase())))
        .max_by_key(|t| t.len())
}

/// Whether a call's name is a tag qualified by its union (`Json.Object`).
fn qualified_tag(name: &str, tags: &HashSet<String>) -> bool {
    name.contains('.') && tags.contains(name)
}
