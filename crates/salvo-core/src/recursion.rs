//! [fn-recursion-cycle] Cycles of calls that hand each other their own
//! values: `f` calls `g` with `f`'s parameters, `g` calls `f` with `g`'s,
//! and each parameter comes back to its own place, so the state never
//! changes and the cycle never ends. A warning, once per cycle, at its first
//! call in source order. The calls are the checker's (`Checked::self_calls`,
//! recorded where calls resolve), so the cycles are found over the whole
//! program, beside the deadlock graph, with the same cycle search.

use std::collections::BTreeMap;

use salvo_syntax::ast::Item;
use salvo_syntax::span::Span;

use crate::check::Checked;
use crate::diag::FileDiagnostic;
use crate::program::Program;
use salvo_syntax::messages;

/// A fn item, by where it is declared: its file and its item.
type Node = (usize, usize);

/// One call of the graph: which of the caller's parameters each of the
/// callee's receives, and where the call is written.
struct Edge {
    map: Vec<usize>,
    file: usize,
    span: Span,
}

/// [fn-recursion-cycle] Warns at every cycle of `self_calls` through two or
/// more fns whose parameters come back to their own places around it (a
/// call of a fn to itself is [fn-recursion-same]'s, warned at the call).
pub(crate) fn check(program: &Program, out: &mut Checked) {
    let decls = out.decls.clone();
    let fn_at = |(file, item): Node| match program.modules.get(file).and_then(|m| m.items.get(item)) {
        Some(Item::Fn(f)) => Some(f),
        _ => None,
    };
    let mut rows: Vec<_> = out.self_calls.iter().filter(|(_, c)| !c.same).collect();
    rows.sort_by_key(|(k, _)| (k.file(), k.span.order_key(), k.span.copy));
    let mut graph: BTreeMap<Node, BTreeMap<Node, Edge>> = BTreeMap::new();
    for (k, c) in rows {
        let (Some(from), Some(to)) = (decls.loc(k.decl), decls.loc(c.callee)) else { continue };
        if from.sub != 0 || to.sub != 0 {
            continue;
        }
        let (from, to) = ((from.file, from.item), (to.file, to.item));
        if from == to {
            continue;
        }
        graph
            .entry(from)
            .or_default()
            .entry(to)
            .or_insert(Edge { map: c.map.clone(), file: k.file(), span: k.span.uncopied() });
    }
    if graph.is_empty() {
        return;
    }
    let before = out.errors.len();
    for cycle in crate::deadlock::cycles(&graph) {
        let edges: Vec<(&Node, &Edge)> = cycle.windows(2).filter_map(|w| graph.get(&w[0])?.get(&w[1]).map(|e| (&w[0], e))).collect();
        if edges.len() + 1 != cycle.len() {
            continue;
        }
        // Around the cycle, which of the first fn's parameters each fn's
        // parameter holds: the first's own, in place, at the end.
        let Some(first) = fn_at(cycle[0]) else { continue };
        let count = first.params.iter().filter(|p| !p.implicit).count();
        let mut holds: Option<Vec<usize>> = Some((0..count).collect());
        for (_, e) in &edges {
            holds = holds.and_then(|h| e.map.iter().map(|&k| h.get(k).copied()).collect());
        }
        if holds != Some((0..count).collect()) {
            continue;
        }
        // Reported at its first call in source order, the cycle read from
        // the fn that call is in.
        let Some(at) = (0..edges.len()).min_by_key(|&i| (edges[i].1.file, edges[i].1.span.order_key())) else { continue };
        let e = edges[at].1;
        let fns: Vec<_> = (0..=edges.len()).map(|i| fn_at(cycle[(at + i) % edges.len()])).collect();
        // Overloads of one name are told apart by their parameter types.
        let distinct = &fns[..edges.len()];
        let repeated = distinct.iter().flatten().any(|f| distinct.iter().flatten().filter(|g| g.name.name == f.name.name).count() > 1);
        let names: Vec<String> = fns
            .iter()
            .map(|f| match f {
                Some(f) if repeated => {
                    let params: Vec<String> = f.params.iter().filter(|p| !p.implicit).map(|p| p.ty.to_string()).collect();
                    format!("`{}({})`", f.name.name, params.join(", "))
                }
                Some(f) => format!("`{}`", f.name.name),
                None => String::new(),
            })
            .collect();
        out.errors.push(FileDiagnostic::warning(e.file, e.span, messages::fn_recursion_cycle_same_values(&names.join(" -> "))));
    }
    // [node-origin] A call in copied code is reported where its origin says,
    // attributed to the stamped fn, as the checker's diagnostics are.
    for e in &mut out.errors[before..] {
        let Some(module) = program.modules.get(e.file) else { continue };
        let Some((item, stamp)) = crate::origin::stamp_of(module, e.span) else { continue };
        let (span, message) = crate::origin::render(stamp, e.span, std::mem::take(&mut e.message));
        e.decl = decls.item(e.file, item);
        e.file = crate::origin::file_of(&program.modules, e.file, span);
        e.span = span;
        e.message = message;
    }
}
