//! [cli-facts] The pre-IR dumper (the pipeline record D1): the checker's facts,
//! declaration by declaration — each expression's type, the declaration a
//! call or a name resolved to, and the coercions, moves and dot-calls the
//! checker recorded. It is the readable form of what the walks hand the IR
//! builder, the way the IR dump is of what the builder hands the backends, so
//! a fact can be looked at (and snapshot-tested) before anything lowers it.
//!
//! [decl-rows] The rows are the checker's own partition by declaration
//! (`Checked::split_decls`): each declaration of a file, in declaration
//! order, under its id [decl-id], with one line per expression it owns, in
//! source order:
//!
//! ```text
//! total(C) -> Int@main
//!   3:9   `sum`                      Int
//!   4:5   `size(xs)`                 Int  -> std.core.list::size
//! ```

use salvo_syntax::ast::Item;
use salvo_syntax::Span;

use crate::check::{Checked, Key};
use crate::decl_id::{DeclId, DeclKind};
use crate::program::Symbols;
use crate::Program;

/// Dumps the facts of every declaration in the files [wanted] accepts.
pub fn dump(program: &Program, symbols: &Symbols<'_>, checked: &Checked, wanted: &dyn Fn(usize) -> bool) -> String {
    let rows = checked.split_decls(program, symbols);
    let mut by_file: Vec<Vec<(DeclId, &Checked)>> = (0..program.files.len()).map(|_| Vec::new()).collect();
    for (id, part) in &rows.parts {
        if let Some(loc) = checked.decls.loc(*id) {
            if loc.file < by_file.len() && !part.expr_ty.is_empty() {
                by_file[loc.file].push((*id, part));
            }
        }
    }
    let mut out = String::new();
    for (file_idx, decls) in by_file.iter_mut().enumerate() {
        if !wanted(file_idx) {
            continue;
        }
        let file = &program.files[file_idx];
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(&format!("module {} ({})\n", file.module, file.name));
        // In declaration order: the file's own nodes first, as they are
        // numbered, then each item, its members after it.
        decls.sort_by_key(|(id, _)| {
            let l = checked.decls.loc(*id).expect("placed above");
            (l.item != usize::MAX, l.item, l.sub)
        });
        for (id, part) in decls.iter() {
            decl(&mut out, program, checked, file_idx, *id, part);
        }
    }
    out
}

fn decl(out: &mut String, program: &Program, checked: &Checked, file: usize, id: DeclId, part: &Checked) {
    let source = program.files[file].content.as_str();
    if id.kind() == DeclKind::File {
        out.push_str(&format!("(file)@{}\n", id.module()));
    } else {
        out.push_str(&format!("{id}\n"));
    }
    let mut keys: Vec<&Key> = part.expr_ty.keys().collect();
    // [node-id] One row per expression, in source order and then walk
    // order: expressions sharing a span (what a desugaring made, at its
    // declaration's span) are each listed, a row repeating the one above
    // once.
    keys.sort_by_key(|k| (k.span.expn, k.span.start, std::cmp::Reverse(k.span.end), k.node));
    let mut last_row = String::new();
    for key in keys {
        let ty = &part.expr_ty[key];
        let span = key.span;
        // [node-origin] A copied node is listed where a diagnostic about it would
        // land (`origin::landing`): its field or arm, the `by` site, or the
        // written code an in-place copy stands for — named by its file when
        // that is another (a field of an imported type).
        let (at_file, at) = crate::origin::landing(&program.modules, file, span);
        let at_source = program.files[at_file].content.as_str();
        let (line, col) = line_col(at_source, if at.is_expanded() { at_source.len() as u32 } else { at.start });
        let place = match at_file == file {
            true => format!("{line}:{col}"),
            false => format!("{}:{line}:{col}", program.files[at_file].name),
        };
        let mut row = format!("  {:<8}{:<30} {ty}", place, snippet(at_source, at));
        // [ir-coerce] A conversion is marked after the type, `#{as T}`, as
        // the typed dump marks one after the converted expression.
        if let Some(to) = part.converts.get(key).and_then(|c| c.to_ty()) {
            row.push_str(&format!(" #{{as {to}}}"));
        }
        // [call-resolve] What the call is.
        use crate::check::Callee;
        let call = part.calls.get(key);
        match call.map(|c| &c.callee) {
            Some(Callee::Fn { decl, .. }) => row.push_str(&format!("  -> {}", fn_name(program, &checked.decls, *decl))),
            Some(Callee::Member { effect, index, .. }) => row.push_str(&format!("  -> {}.#{index}", crate::typekey::plain(effect))),
            Some(Callee::QualMember { qualifier, member, .. }) => row.push_str(&format!("  -> {qualifier}.{member}")),
            Some(Callee::Local { local, .. }) => row.push_str(&format!("  -> local {local}")),
            Some(Callee::Field { .. }) => row.push_str("  -> field"),
            Some(Callee::Computed { .. }) => row.push_str("  -> computed"),
            Some(Callee::Send { effect, index, .. }) => row.push_str(&format!("  -> send {}.#{index}", crate::typekey::shown_text(&effect.to_string()))),
            Some(Callee::OwnSend { member }) => row.push_str(&format!("  -> own send {member}")),
            Some(Callee::OwnCall { member, .. }) => row.push_str(&format!("  -> own call {member}")),
            Some(Callee::Throw) => row.push_str("  -> throw"),
            Some(Callee::Tag) => row.push_str("  -> tag"),
            None => {}
        }
        let mut marks: Vec<&str> = Vec::new();
        if call.is_some_and(|c| c.dot) {
            marks.push("dot");
        }
        // [fate-move-mode] Binding and loop modes are the IR flow pass's
        // decision, not checker facts (docs/compiler/Phases.md).
        if part.moves.get(key).is_some_and(|m| m.linear) {
            marks.push("linear-move");
        }
        // [ir-narrow] A read whose storage keeps another type: narrowed by
        // the flow, or claimed by a qualifier's field override.
        let narrowed = part.narrowed_reads.get(key).filter(|n| n.stored != *ty).map(|n| match n.by {
            crate::check::NarrowBy::Flow => format!("narrowed from {}", n.stored),
            crate::check::NarrowBy::Claim => format!("claimed from {}", n.stored),
        });
        if let Some(n) = &narrowed {
            marks.push(n);
        }
        // [fn-effects] The effects the callable here takes, or a call gives.
        let join = |v: &[crate::types::Ty]| v.iter().map(|t| t.to_string()).collect::<Vec<_>>().join(", ");
        let taken = part.effects_taken.get(key).filter(|v| !v.is_empty()).map(|v| format!("takes {}", join(v)));
        if let Some(t) = &taken {
            marks.push(t);
        }
        let passed = part.effects_passed.get(key).map(|e| match e {
            crate::check::EffectsPassed::Receiver(t) => format!("receiver {}", instance_mark(source, t)),
            crate::check::EffectsPassed::Leading(v) => format!("passes {}", instances_mark(source, v)),
            crate::check::EffectsPassed::Inferred(v) => format!("stands for {}", instances_mark(source, v)),
        });
        if let Some(p) = &passed {
            marks.push(p);
        }
        // [is-narrowing] A test this node asks.
        let test = part.tests.get(key).map(test_mark);
        if let Some(t) = &test {
            marks.push(t);
        }
        // [effect-handle] The handles a node puts in scope or yields, and
        // [effect-handler-deps] the handler it builds, with each
        // dependency's instance and the `with` item that supplied it.
        let handles = part.handles.get(key).map(|v| format!("handles {}", join(v)));
        if let Some(h) = &handles {
            marks.push(h);
        }
        let built = part.constructions.get(key).map(|c| construction_mark(source, c));
        if let Some(c) = &built {
            marks.push(c);
        }
        // [proj-readonly-return] [proj-infer] What a call's result borrows.
        let borrowed = part.borrows.get(key).map(|b| {
            let from: Vec<String> = b.from.iter().map(|i| if b.moved.contains(i) { format!("{i} (moved)") } else { i.to_string() }).collect();
            let kind = match b.kind {
                crate::check::BorrowKind::View => "view of arg",
                crate::check::BorrowKind::Held => "holds arg",
            };
            format!("{kind} {}{}", from.join(", "), if b.temporary { " temporary" } else { "" })
        });
        if let Some(b) = &borrowed {
            marks.push(b);
        }
        if !marks.is_empty() {
            row.push_str(&format!("  [{}]", marks.join(", ")));
        }
        let row = row.trim_end().to_string();
        if row != last_row {
            out.push_str(&row);
            out.push('\n');
            last_row = row;
        }
    }
}

/// `module::name`, with the parameter types when the module declares the
/// name more than once.
fn fn_name(program: &Program, decls: &crate::decl_id::DeclIndex, key: DeclId) -> String {
    let Some(loc) = decls.loc(key) else { return "?".to_string() };
    let (Some(file), Some(module)) = (program.files.get(loc.file), program.modules.get(loc.file)) else {
        return "?".to_string();
    };
    let Some(Item::Fn(f)) = module.items.get(loc.item) else { return "?".to_string() };
    let overloads = module.items.iter().filter(|i| matches!(i, Item::Fn(g) if g.name.name == f.name.name)).count();
    if overloads > 1 {
        let params: Vec<String> = f.params.iter().filter(|p| !p.implicit).map(|p| p.ty.to_string()).collect();
        format!("{}::{}({})", file.module, f.name.name, params.join(", "))
    } else {
        format!("{}::{}", file.module, f.name.name)
    }
}

/// [effect-instance] An instance as the binding that put it in scope: a
/// `use` by where it is written.
fn instance_mark(source: &str, i: &crate::check::Instance) -> String {
    match i.binder {
        crate::check::Binder::Use(k) if !k.span.is_expanded() => {
            let (line, col) = line_col(source, k.span.start);
            format!("{} (use {line}:{col})", i.ty)
        }
        _ => i.to_string(),
    }
}

fn instances_mark(source: &str, v: &[crate::check::Instance]) -> String {
    v.iter().map(|i| instance_mark(source, i)).collect::<Vec<_>>().join(", ")
}

fn line_col(source: &str, at: u32) -> (usize, usize) {
    let at = (at as usize).min(source.len());
    let before = &source[..at];
    let line = before.matches('\n').count() + 1;
    let col = before.rfind('\n').map(|i| at - i).unwrap_or(at + 1);
    (line, col)
}

/// The source text of a span on one line, shortened.
fn snippet(source: &str, span: Span) -> String {
    let (s, e) = (span.start as usize, (span.end as usize).min(source.len()));
    if span.is_expanded() || s >= e || s >= source.len() {
        // A copied node (a stamp's): no text of its own here.
        return "`…`".to_string();
    }
    let text = &source[s..e];
    let first = text.lines().next().unwrap_or("");
    let mut shown: String = first.chars().take(26).collect();
    if shown.len() < text.len() {
        shown.push('…');
    }
    format!("`{shown}`")
}

/// [effect-handler-deps] A construction's mark: what it builds (a declared
/// handler at its type arguments), then each
/// dependency's instance, with the `with` item that supplied it.
fn construction_mark(source: &str, c: &crate::check::Construction) -> String {
    let built = match &c.handler {
        crate::check::Constructed::Handler(h) => crate::typekey::shown_text(h).into_owned(),
    };
    let args = if c.type_args.is_empty() {
        String::new()
    } else {
        format!("<{}>", c.type_args.iter().map(|t| t.to_string()).collect::<Vec<_>>().join(", "))
    };
    let with = if c.deps.is_empty() { String::new() } else { format!(" with {}", instances_mark(source, &c.deps)) };
    format!("constructs {built}{args}{with}")
}

/// [is-narrowing] A test's mark: the runtime arms it accepts (a literal
/// arm with the values it accepts or refuses), `None`, or the qualifiers
/// whose `qualifies` it calls.
fn test_mark(t: &crate::check::Test) -> String {
    match t {
        crate::check::Test::Holds(checks) => {
            format!("test qualifies {}", checks.iter().map(|c| c.name.as_str()).collect::<Vec<_>>().join(", "))
        }
        crate::check::Test::Arms(u) if u.match_none && u.arms.is_empty() => "test None".to_string(),
        crate::check::Test::Arms(u) => {
            let arms: Vec<String> = u
                .arms
                .iter()
                .map(|a| match u.values.iter().find(|(i, ..)| i == a) {
                    Some((_, negate, lits)) => {
                        let lits: Vec<String> = lits.iter().map(|l| l.to_string()).collect();
                        format!("{a} {} {}", if *negate { "not" } else { "is" }, lits.join(" | "))
                    }
                    None => a.to_string(),
                })
                .collect();
            let none = if u.match_none { ", None" } else { "" };
            format!("test arms {}{none}", arms.join(", "))
        }
    }
}
