//! [call-over] [call-over-cells] Checking an `over` call: its operands are
//! probed once, its union positions found, its alternatives turned into the
//! leaves of a condition chain (`desugar::over_when`), and that chain checked
//! as the hand-written code it stands for.

use super::*;
use crate::types::UnionForm;
use salvo_syntax::desugar;

/// [call-over] One union position of an `over` call: the operand
/// (`desugar::over_operands`' index), its type at the call, the arms its
/// tests choose among, and whether it is opaque (a type variable or `Any`:
/// one arm, the value as it is, never tested).
struct Position {
    operand: usize,
    ty: Ty,
    arms: Vec<Ty>,
    opaque: bool,
}

/// [call-over] What one alternative selects at one position.
enum Sel {
    Star,
    Arms(Vec<usize>),
}

/// [call-over] One alternative an `over` clause takes, a part list's in
/// the list's place: the alternative, where the clause writes it (the list's
/// name, for one of a list's), and the list it came from.
#[derive(Clone, Copy)]
struct Written<'p> {
    alt: &'p ast::OverAlt,
    site: Span,
    list: Option<&'p str>,
}

/// [call-over] The names a part's type writes that are not a type's: part
/// lists (which stand for alternatives), and names nothing declares, a
/// type parameter's look among them (`call-over:parts-generic` in a list).
#[derive(Default)]
struct PartNames {
    lists: Vec<(Span, String)>,
    unknown: Vec<(Span, String)>,
}

/// [call-over-unit] A leaf whose every operand is in one and the same payload-less arm, of a
/// call of `eq` or `cmp` (two operands) or `to_str` or `hash` (one), is answered by the tag:
/// two values of one unit tag are equal and compare `0`, its text is its name, and its hash is
/// its name's. A function in scope declared for that tag (`fn to_str(n: Null)`) is called
/// instead: `declared(name, tag)` says whether one is. Anything else is called.
fn unit_answer(call: &Expr, operands: usize, cell: &[Vec<Ty>], declared: &dyn Fn(&str, &str) -> bool) -> Option<desugar::OverAnswer> {
    let Expr::Call { callee, .. } = call else { return None };
    let name = match callee.as_ref() {
        Expr::Ident(id) => id.name.as_str(),
        Expr::Field { field, grouped: false, .. } => field.name.as_str(),
        _ => return None,
    };
    let arity = match name {
        "eq" | "cmp" => 2,
        "to_str" | "hash" => 1,
        _ => return None,
    };
    if operands != arity || cell.len() != arity {
        return None;
    }
    let mut tags = cell.iter().map(|arms| match arms.as_slice() {
        [arm] => match arm.strip_quals() {
            t @ Ty::Tagged { tag, .. } if t.is_unit_tag() => Some(tag.clone()),
            _ => None,
        },
        _ => None,
    });
    let tag = tags.next()??;
    if !tags.all(|t| t.as_ref() == Some(&tag)) || declared(name, &tag) {
        return None;
    }
    Some(match name {
        "eq" => desugar::OverAnswer::Bool(true),
        "cmp" => desugar::OverAnswer::Int(0),
        "to_str" => desugar::OverAnswer::Str(tag),
        _ => desugar::OverAnswer::OnName(tag),
    })
}

/// [free-union] Whether a type is a tag whose payload is a free union (a row arm).
fn is_row_arm(t: &Ty) -> bool {
    matches!(t, Ty::Tagged { payload, .. } if matches!(&**payload, Ty::Free { .. }))
}

/// [call-over] Whether an undeclared name is spelled as a type parameter
/// is: one capital letter, digits after it (`T`, `K2`).
fn looks_generic(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_uppercase()) && chars.all(|c| c.is_ascii_digit())
}

/// The most cells an `over` call's grid is enumerated over.
const MAX_GRID: usize = 1 << 16;

/// Every combination of one entry from each set, the first set outermost.
fn product(sets: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let mut out: Vec<Vec<usize>> = vec![Vec::new()];
    for set in sets {
        out = out.into_iter().flat_map(|prefix| set.iter().map(move |&i| prefix.iter().copied().chain([i]).collect())).collect();
    }
    out
}

/// How many combinations `product` would make, if it is at most `MAX_GRID`.
fn product_size(sets: &[Vec<usize>]) -> Option<usize> {
    sets.iter().try_fold(1usize, |n, s| n.checked_mul(s.len()).filter(|n| *n <= MAX_GRID))
}

impl<'p, 'r> Checker<'p, 'r> {
    /// [call-over] [call-over-cells] Checks `f(a, b) over …` as the condition
    /// chain it stands for (Unions.md, "Carving a union: `over`"): the
    /// leaves in chain order, each an ordinary call at the arms its head
    /// selects, and the `else`. Its value is the join of the
    /// leaves' and the `else`'s; a refused clause is unknown
    /// [type-unknown-lenient].
    pub(super) fn check_over(&mut self, over: &'p Expr, expected: Option<&Ty>) -> Ty {
        let Expr::Over { call, alts, else_block, span } = over else { unreachable!("check_over on a non-over expression") };
        let span = *span;
        let Expr::Call { callee, named, span: call_span, .. } = call.as_ref() else { return Ty::Unknown };
        let call_span = *call_span;
        let operands = desugar::over_operands(call);

        // The probe: each operand but a lambda checked once as written. Only a
        // subject keeps what its check said; any other operand is checked in
        // each leaf, at the parameter's type there.
        let entry = self.snapshot_narrows();
        let r0 = self.refusals.len();
        let mut probed: Vec<Option<(Ty, Vec<FileDiagnostic>)>> = Vec::new();
        for op in &operands {
            if lambda_like(op) {
                probed.push(None);
                continue;
            }
            let e = self.out.errors.len();
            let t = self.check_expr(op, None);
            let errs = self.out.errors.split_off(e);
            probed.push(Some((t, errs)));
        }
        self.refusals.truncate(r0);
        self.restore_narrows(&entry);

        // Refused before the operands' types matter: heads sit two copy
        // levels below the call's own.
        let early = if span.copy_depth() + 2 > Span::COPY_DEPTH {
            Some((span, messages::call_over_too_deep()))
        } else if let Some(n) = named.first() {
            Some((n.span, messages::call_over_argument()))
        } else if matches!(callee.as_ref(), Expr::SelfScoped { .. }) {
            Some((call_span, messages::call_over_send()))
        } else {
            None
        };
        if let Some((at, msg)) = early {
            self.error(at, msg);
            let subjects: Vec<usize> = probed.iter().enumerate().filter_map(|(i, p)| p.as_ref().and_then(|(t, _)| self.over_position(i, t)).map(|_| i)).collect();
            return self.over_refused(&mut probed, &|i| subjects.contains(&i), else_block.as_ref());
        }

        let mut positions: Vec<Position> = Vec::new();
        let (mut seen, mut unknown) = (0, 0);
        for (i, p) in probed.iter().enumerate() {
            let Some((t, _)) = p else { continue };
            seen += 1;
            if t.is_unknown() {
                unknown += 1;
                continue;
            }
            if let Some(pos) = self.over_position(i, t) {
                // [call-over] A name narrowed to an arm that holds a union is the arm, as a `when`
                // over it sees it; its payload union is reached by a binder.
                if t.strip_quals().tagged_arm().is_some() && t.strip_quals().payload_union().is_some() {
                    self.error(operands[i].span(), messages::call_over_narrowed_arm(&t.strip_quals().to_string()));
                    return self.over_refused(&mut probed, &|_| true, else_block.as_ref());
                }
                positions.push(pos);
            }
        }
        // [type-unknown-lenient] One mistake, one diagnostic.
        if seen > 0 && unknown == seen {
            return self.over_refused(&mut probed, &|_| true, else_block.as_ref());
        }
        if positions.is_empty() {
            self.error(call_span, messages::call_over_no_subjects());
            return self.over_refused(&mut probed, &|_| true, else_block.as_ref());
        }

        let mut failed = false;
        let tested: Vec<usize> = (0..positions.len()).filter(|&p| !positions[p].opaque).collect();
        if tested.len() * 2 > Span::COPY_ARMS as usize + 1 {
            self.error(call_span, messages::call_over_too_many_subjects(&tested.len()));
            failed = true;
        }

        // [call-over-cells] Evaluation order: each subject read once, in
        // written order.
        let mut bound: Option<usize> = None;
        let mut in_place: Vec<usize> = Vec::new();
        let mut places: Vec<Place> = Vec::new();
        for &p in &tested {
            let i = positions[p].operand;
            let op = operands[i];
            let place = if desugar::dispatch_binds(op) { None } else { Place::of_expr(op) };
            match place.filter(|pl| pl.narrowable() && self.lookup(&pl.root).is_some()) {
                Some(pl) => {
                    if places.contains(&pl) && !failed {
                        let text = salvo_syntax::print::expr_text(op);
                        self.error(op.span(), messages::call_over_same_subject(&text));
                        failed = true;
                    }
                    places.push(pl);
                    in_place.push(i);
                }
                None if i == 0 => bound = Some(0),
                None => {
                    self.error(op.span(), messages::call_over_order(&Self::over_arg_name(call, i)));
                    failed = true;
                }
            }
        }
        if let Some(last) = tested.last().map(|&p| positions[p].operand) {
            for (i, op) in operands.iter().enumerate().take(last) {
                if !tested.iter().any(|&p| positions[p].operand == i) && !desugar::is_inert(op) {
                    self.error(op.span(), messages::call_over_order(&Self::over_arg_name(call, i)));
                    failed = true;
                }
            }
        }

        // The alternatives as written, a part list's in its place, each with
        // where the clause writes it and the list it came from.
        let mut written: Vec<Written<'p>> = Vec::new();
        for alt in alts {
            self.over_list_ref(alt);
            if !self.over_expand(alt, alt.span, None, &mut Vec::new(), &mut written) {
                failed = true;
            }
        }
        // The alternatives: what each selects per position.
        let which = positions.iter().map(|p| Self::over_arg_name(call, p.operand)).collect::<Vec<_>>().join(", ");
        let mut chosen: Vec<(Written<'p>, Vec<Sel>, bool)> = Vec::new();
        let mut arity_told: Vec<Span> = Vec::new();
        for w in written {
            let alt = w.alt;
            if alt.tuple && alt.parts.len() != positions.len() {
                // [type-unknown-lenient] An operand of unknown type was not
                // counted: the count says nothing then. A list is told once,
                // however many of its alternatives miscount.
                if unknown == 0 && !(w.list.is_some() && arity_told.contains(&w.site)) {
                    arity_told.push(w.site);
                    self.error(w.site, messages::call_over_arity(&alt.parts.len(), &positions.len(), &which, w.list));
                }
                failed = true;
                continue;
            }
            let mut lowered: Vec<Option<Ty>> = Vec::new();
            for part in alt.parts.iter() {
                lowered.push(match part {
                    OverPart::Star(_) => None,
                    // A list's types are its declaration's to report on.
                    OverPart::Type(t) if w.list.is_some() => Some(self.lower_type(t)),
                    OverPart::Type(t) => {
                        // [name-resolve] A part's names resolve as a type's
                        // anywhere, and a part list stands for alternatives,
                        // never for a part.
                        let lists = self.over_part_names(t).lists;
                        for (at, name) in &lists {
                            self.error(*at, messages::call_over_parts_in_part(name));
                        }
                        let e0 = self.out.errors.len();
                        if lists.is_empty() {
                            self.validate_type(t);
                        }
                        if lists.is_empty() && !self.out.errors[e0..].iter().any(|d| d.is_error()) {
                            Some(self.lower_type(t))
                        } else {
                            Some(Ty::Unknown)
                        }
                    }
                });
            }
            let mut sels = Vec::new();
            let mut star = false;
            for (n, pos) in positions.iter().enumerate() {
                let k = if alt.tuple { n } else { 0 };
                let (part, ty) = (&alt.parts[k], &lowered[k]);
                match ty {
                    None => {
                        star = true;
                        sels.push(Sel::Star);
                    }
                    Some(t) if t.is_unknown() => {
                        failed = true;
                        sels.push(Sel::Arms(Vec::new()));
                    }
                    Some(t) => {
                        let sel: Vec<usize> = if pos.opaque {
                            if *t == pos.ty { vec![0] } else { Vec::new() }
                        } else {
                            (0..pos.arms.len()).filter(|&a| self.over_part_selects(&pos.arms, a, t)).collect()
                        };
                        if sel.is_empty() {
                            let ty = pos.ty.clone();
                            let at = if w.list.is_some() { w.site } else { part.span() };
                            self.error(at, messages::call_over_no_such_arm(t, &Self::over_arg_name(call, pos.operand), &ty));
                            failed = true;
                        }
                        sels.push(Sel::Arms(sel));
                    }
                }
            }
            chosen.push((w, sels, star));
        }

        // [call-over-cells] The leaves: explicit alternatives first, then
        // those with `*`, each in written order.
        let grid: Vec<Vec<usize>> = positions.iter().map(|p| (0..p.arms.len()).collect()).collect();
        if !failed && product_size(&grid).is_none() {
            self.error(call_span, messages::call_over_too_many_combinations(&MAX_GRID));
            failed = true;
        }
        let mut claimed: HashSet<Vec<usize>> = HashSet::new();
        let mut leaves: Vec<Vec<Vec<usize>>> = Vec::new();
        if !failed {
            for (w, sels, _) in chosen.iter().filter(|(_, _, star)| !star) {
                let sets: Vec<Vec<usize>> = sels.iter().map(|s| match s { Sel::Arms(a) => a.clone(), Sel::Star => Vec::new() }).collect();
                let mut reported = false;
                for cell in product(&sets) {
                    if !claimed.insert(cell.clone()) && !reported {
                        let text = self.over_cell_text(&positions, &cell.iter().map(|&a| vec![a]).collect::<Vec<_>>());
                        self.error(w.site, messages::call_over_overlap(&text));
                        failed = true;
                        reported = true;
                    }
                }
                leaves.push(sets);
            }
            for (w, sels, _) in chosen.iter().filter(|(_, _, star)| *star) {
                let candidates: Vec<Vec<Vec<usize>>> = if !w.alt.tuple {
                    if positions.len() > 1 && positions.iter().any(|p| p.opaque) {
                        self.error(w.site, messages::call_over_no_diagonal());
                        failed = true;
                        continue;
                    }
                    (0..positions[0].arms.len())
                        .filter_map(|a| {
                            let arm = &positions[0].arms[a];
                            positions.iter().map(|p| p.arms.iter().position(|x| x == arm).map(|i| vec![i])).collect::<Option<Vec<_>>>()
                        })
                        .collect()
                } else {
                    let choices: Vec<Vec<Vec<usize>>> = sels
                        .iter()
                        .zip(&positions)
                        .map(|(s, p)| match s {
                            Sel::Star => (0..p.arms.len()).map(|a| vec![a]).collect(),
                            Sel::Arms(a) => vec![a.clone()],
                        })
                        .collect();
                    let index: Vec<Vec<usize>> = choices.iter().map(|c| (0..c.len()).collect()).collect();
                    product(&index).into_iter().map(|pick| pick.iter().zip(&choices).map(|(&k, c)| c[k].clone()).collect()).collect()
                };
                let mut kept = false;
                for sets in candidates {
                    let cells = product(&sets);
                    if cells.iter().all(|c| claimed.contains(c)) {
                        continue;
                    }
                    claimed.extend(cells);
                    leaves.push(sets);
                    kept = true;
                }
                if !kept {
                    self.error(w.site, messages::call_over_dead_alternative());
                    failed = true;
                }
            }
        }
        // The budget before the unclaimed cells: an `else` would not help.
        let first = self.copies_used_in(call, span.copy) + 1;
        let room = (Span::COPY_ARMS + 1).saturating_sub(first) as usize;
        if !failed && leaves.len() > room {
            self.error(call_span, messages::call_over_too_many_cells(&leaves.len(), &room));
            failed = true;
        }
        let mut trap = false;
        if !failed {
            let unclaimed: Vec<Vec<usize>> = product(&grid).into_iter().filter(|c| !claimed.contains(c)).collect();
            match (unclaimed.is_empty(), else_block) {
                (false, None) => {
                    let mut named: Vec<String> = unclaimed.iter().take(5).map(|c| self.over_cell_text(&positions, &c.iter().map(|&a| vec![a]).collect::<Vec<_>>())).collect();
                    if unclaimed.len() > 5 {
                        named.push(format!("{} more", unclaimed.len() - 5));
                    }
                    self.error(call_span, messages::call_over_unclaimed(&named.join(", ")));
                    failed = true;
                }
                (true, Some(b)) => {
                    self.error(b.span, messages::call_over_dead_else());
                    failed = true;
                }
                (true, None) => trap = !tested.is_empty(),
                (false, Some(_)) => {}
            }
        }
        if failed {
            let subjects: Vec<usize> = tested.iter().map(|&q| positions[q].operand).collect();
            return self.over_refused(&mut probed, &|i| subjects.contains(&i), else_block.as_ref());
        }

        // The expansion is checked as written code is: what the probe
        // recorded of an operand checked again there is forgotten first.
        let decl = self.key(span).decl;
        for (i, op) in operands.iter().enumerate() {
            if in_place.contains(&i) {
                continue;
            }
            let mut nodes = NodeRun::default();
            salvo_syntax::visit::walk_expr(&mut nodes, op);
            for (at, lo, hi) in nodes.runs {
                self.out.forget_checked(decl, at.file, lo, hi, span.copy);
            }
        }
        let mut nodes = NodeRun::default();
        salvo_syntax::visit::walk_expr(&mut nodes, over);
        for (at, lo, hi) in nodes.runs {
            self.out.forget_copies(self.key(at).decl, at.file, lo, hi, span.copy);
        }
        let mut seen: HashSet<(usize, u32, u32, u32, Option<&'static str>, bool, String)> = HashSet::new();
        for (i, p) in probed.iter_mut().enumerate() {
            if in_place.contains(&i) {
                if let Some((_, errs)) = p {
                    for d in errs.drain(..) {
                        seen.insert((d.file, d.span.start, d.span.end, d.span.expn, d.id, d.is_error(), d.message.clone()));
                        self.out.errors.push(d);
                    }
                }
            }
        }
        let cells: Vec<Vec<Vec<Ty>>> = leaves.iter().map(|sets| tested.iter().map(|&p| sets[p].iter().map(|&a| positions[p].arms[a].clone()).collect()).collect()).collect();
        let declared = |name: &str, tag: &str| self.declared_for_tag(name, tag);
        let answers: Vec<Option<desugar::OverAnswer>> = cells.iter().map(|cell| unit_answer(call, operands.len(), cell, &declared)).collect();
        let plan = OverPlan {
            first: first as u8,
            leaves: leaves.len() as u8,
            tested: tested.iter().map(|&p| positions[p].operand as u8).collect(),
            bound: bound.map(|b| b as u8),
            trap,
            cells,
            answers,
        };
        let Some(expansion) = plan.when_of(over) else {
            debug_assert!(false, "[call-over-cells] no expansion for a checked plan");
            return Ty::Unknown;
        };
        // The checker reads the tree it checks for the program's lifetime;
        // the expansion is made here, so it is kept for as long.
        let expansion: &'p Expr = Box::leak(Box::new(expansion));
        let copies: Vec<Span> = (0..plan.leaves as u32).map(|j| call_span.in_copy(plan.first as u32 + j)).collect();
        let mut holes = Vec::new();
        for (j, at) in copies.iter().enumerate() {
            self.over_leaf_operands.insert(*at, plan.tested.clone());
            self.over_leaf_subjects.insert(*at, tested.iter().map(|&p| (positions[p].operand as u8, positions[p].ty.clone())).collect());
            for (p, arms) in plan.cells[j].iter().enumerate() {
                let key = self.key(at.in_copy(p as u32 + 1));
                self.over_holes.insert(key, arms.clone());
                holes.push(key);
            }
        }
        let (e1, r1) = (self.out.errors.len(), self.refusals.len());
        let ty = if tested.is_empty() { self.check_expr(expansion, expected) } else { self.check_expr_inner(expansion, expected) };
        for at in &copies {
            self.over_leaf_operands.remove(at);
            self.over_leaf_subjects.remove(at);
        }
        for key in &holes {
            self.over_holes.remove(key);
        }
        let leaf_at: Vec<Vec<Span>> = (0..plan.leaves as u32).map(|j| Self::over_link_spans(call, plan.first as u32 + j)).collect();
        let refused: Vec<bool> = leaf_at.iter().map(|at| self.refusals[r1..].iter().any(|s| at.contains(s))).collect();
        self.refusals.truncate(r1);
        let errs = self.out.errors.split_off(e1);
        // A warning at a node of the written call is said once, whatever
        // each leaf's copy says of it; that a `@` is not needed, only when
        // no leaf needs it.
        let at_node = |d: &FileDiagnostic| (d.file, d.span.start, d.span.end, d.span.expn, d.id);
        let mut raised: HashMap<(usize, u32, u32, u32, Option<&'static str>), usize> = HashMap::new();
        for d in errs.iter().filter(|d| !d.is_error()) {
            *raised.entry(at_node(d)).or_default() += 1;
        }
        let mut warned: HashSet<(usize, u32, u32, u32, Option<&'static str>)> = HashSet::new();
        // [call-over-leaf] A leaf handing the whole union back is refused below; the recursion
        // warning its call raised is that refusal's, said once.
        let whole: Vec<(String, String)> = copies.iter().filter_map(|at| self.over_whole_leaves.remove(at)).collect();
        for d in errs {
            if !whole.is_empty() && d.id == Some("fn-recursion-same:same-values") && Self::in_over_leaf(d.span, span, plan.first as u32, plan.leaves as u32) {
                continue;
            }
            if resolution_refusal(d.id) && leaf_at.iter().zip(&refused).any(|(at, r)| *r && at.contains(&d.span)) {
                continue;
            }
            if !d.is_error() {
                // Only a node inside the call has a copy per leaf; the `else`
                // and a bound subject are checked once.
                let every_leaf = !Self::in_over_leaf(d.span, span, plan.first as u32, plan.leaves as u32) || raised.get(&at_node(&d)).copied().unwrap_or(0) >= plan.leaves as usize;
                if d.id == Some("fn-overload-at:not-needed") && !every_leaf {
                    continue;
                }
                if !warned.insert(at_node(&d)) {
                    continue;
                }
            }
            // A diagnostic every leaf's copy of a node raises alike is said once.
            if seen.insert((d.file, d.span.start, d.span.end, d.span.expn, d.id, d.is_error(), d.message.clone())) {
                self.out.errors.push(d);
            }
        }
        // [call-over] No send goes through `over`.
        let sends = copies.iter().any(|at| match self.out.calls.get(&self.key(*at)).map(|c| &c.callee) {
            Some(Callee::Send { .. } | Callee::OwnSend { .. }) => true,
            Some(Callee::Fn { decl, .. }) => self.fn_decl_by_key(*decl).is_some_and(|f| f.is_send),
            Some(Callee::Member { effect, index, .. }) => self.symbols.effects.get(effect.as_str()).and_then(|e| e.fns.get(*index)).is_some_and(|f| f.is_send),
            _ => false,
        });
        if sends {
            self.error(call_span, messages::call_over_send());
            return Ty::Unknown;
        }
        // [call-over] A variadic call's positions are as many as its
        // arguments, so it takes only the parts written once for them all.
        let variadic = copies.iter().any(|at| match self.out.calls.get(&self.key(*at)).map(|c| &c.callee) {
            Some(Callee::Fn { decl, .. }) => self.fn_decl_by_key(*decl).is_some_and(|f| f.params.iter().any(|p| p.variadic)),
            _ => false,
        });
        // [call-over] No default argument is written at an `over` call: a
        // positional argument filling a parameter that has a default is one.
        let Expr::Call { args, .. } = call.as_ref() else { unreachable!() };
        let defaulted = copies.iter().find_map(|at| match self.out.calls.get(&self.key(*at)).map(|c| &c.callee) {
            Some(Callee::Fn { decl, .. }) => self.fn_decl_by_key(*decl).and_then(|f| {
                let fixed: Vec<&ast::Param> = f.params.iter().filter(|p| !p.implicit && !p.variadic).collect();
                args.iter().zip(fixed.iter().skip(operands.len() - args.len())).find(|(_, p)| p.default.is_some()).map(|(a, _)| a.span())
            }),
            _ => None,
        });
        if let Some(at) = defaulted {
            self.error(at, messages::call_over_argument());
            return Ty::Unknown;
        }
        if let Some((w, _, _)) = chosen.iter().find(|(w, _, _)| w.alt.tuple).filter(|_| variadic) {
            self.error(w.site, messages::call_over_variadic());
            return Ty::Unknown;
        }
        if let Some((name, union)) = whole.first() {
            self.error(call_span, messages::call_over_whole_union(name, union));
            return Ty::Unknown;
        }
        if refused.iter().any(|r| *r) {
            let name = Self::over_callee_name(callee);
            for (j, _) in refused.iter().enumerate().filter(|(_, r)| **r) {
                let text = self.over_cell_text(&positions, &leaves[j]);
                self.error(call_span, messages::call_over_no_call(&name, &text));
            }
            return Ty::Unknown;
        }
        self.out.over_plans.insert(self.key(span), plan);
        ty
    }

    /// [call-over-unit] Whether a function `name` in scope is declared for the payload-less tag
    /// `tag`: its first explicit parameter is written as the tag (`n: Null`) or as the arm
    /// through its union (`n: Json.Null`).
    fn declared_for_tag(&self, name: &str, tag: &str) -> bool {
        let Some(entries) = self.scope.fns.get(name) else { return false };
        entries.iter().any(|e| {
            e.decl.params.iter().find(|p| !p.implicit).is_some_and(|p| match &p.ty {
                ast::Type::Named { qualifiers, base } if qualifiers.is_empty() && base.args.is_empty() => {
                    base.name.name.rsplit('.').next() == Some(tag)
                }
                _ => false,
            })
        })
    }

    /// [call-over] What is left to check of a refused `over` call: the
    /// subjects' own diagnostics stand, and those of an operand whose type
    /// is unknown (its own mistake); the other operands were probed without
    /// their parameter's type, and what that said is not reported. The
    /// `else` block, which only the expansion would reach, is checked once
    /// as written, so its mistakes are said and the locals it reads are
    /// used [var-unused].
    fn over_refused(&mut self, probed: &mut [Option<(Ty, Vec<FileDiagnostic>)>], subject: &dyn Fn(usize) -> bool, else_block: Option<&'p Block>) -> Ty {
        for (i, p) in probed.iter_mut().enumerate() {
            if let Some((t, errs)) = p {
                if t.is_unknown() || subject(i) {
                    self.out.errors.append(errs);
                }
            }
        }
        if let Some(b) = else_block {
            let entry = self.snapshot_narrows();
            self.check_block_value(b);
            self.restore_narrows(&entry);
        }
        Ty::Unknown
    }

    /// [call-over] Whether an operand of type `t` is a position of an `over`
    /// call, and its arms: a union (an optional included; a borrowed one
    /// read as its union), or an opaque `Any` or type variable — unless a
    /// comptime fn's kind bound says the variable is never a union.
    fn over_position(&self, operand: usize, t: &Ty) -> Option<Position> {
        // [free-union] A row arm holding a free union is split by member, beside the other arms:
        // each part is the member, unwrapped.
        let union = |arms: &Vec<Ty>| {
            let arms = arms
                .iter()
                .flat_map(|a| match a {
                    Ty::Tagged { payload, .. } if matches!(&**payload, Ty::Free { .. }) => {
                        let Ty::Free { members, .. } = &**payload else { unreachable!() };
                        members.clone()
                    }
                    other => vec![other.clone()],
                })
                .collect();
            Some(Position { operand, ty: t.clone(), arms, opaque: false })
        };
        let opaque = || Some(Position { operand, ty: t.clone(), arms: vec![t.clone()], opaque: true });
        match t.union_form() {
            UnionForm::Arms(arms) => union(arms),
            // [free-union] Narrowed to the row arm (`r is Err`), the value keeps its union's
            // subset, and a call on it splits by member.
            UnionForm::One(a) if is_row_arm(a) => union(&vec![a.clone()]),
            // A union read through `proj`/`ref` alone tests as its union
            // (`is_info`, `strip_proj_union`); any other qualified union has
            // no test that narrows it, so it is not carved.
            UnionForm::One(Ty::Qualified { quals, base }) if quals.iter().all(|q| crate::types::is_proj_name(&q.name)) => match base.as_ref().union_form() {
                UnionForm::Arms(arms) => union(arms),
                // [free-union] A binder of the row arm is a projection of it.
                UnionForm::One(a) if is_row_arm(a) => union(&vec![a.clone()]),
                _ => None,
            },
            UnionForm::One(Ty::Any) => opaque(),
            UnionForm::One(Ty::Var(name) | Ty::RootedVar { name, .. }) => {
                let bounded = self
                    .own_decl
                    .and_then(|f| f.compfn.as_ref())
                    .and_then(|c| c.bound.as_ref())
                    .is_some_and(|(kind, var)| var.name == *name && *kind != ast::CompKind::Union);
                if bounded {
                    None
                } else {
                    opaque()
                }
            }
            _ => None,
        }
    }

    /// [call-over] Whether a listed type selects arm `a` of a position whose
    /// arms are `all`, as `is` would: a union part selects each arm one of
    /// its arms does, `None` the `None` arm.
    fn over_part_selects(&self, all: &[Ty], a: usize, part: &Ty) -> bool {
        let arm = &all[a];
        let refs: Vec<&Ty> = all.iter().collect();
        let parts: Vec<Ty> = match part.union_form() {
            UnionForm::Arms(arms) if arms.iter().any(|x| x.is_none_ty()) => {
                let rest: Vec<Ty> = arms.iter().filter(|x| !x.is_none_ty()).cloned().collect();
                let mut v = vec![Ty::none()];
                if !rest.is_empty() {
                    v.push(if rest.len() == 1 { rest[0].clone() } else { Ty::anon_union(rest) });
                }
                v
            }
            UnionForm::Arms(_) => vec![part.view_ty().into_owned()],
            UnionForm::One(t) => vec![t.clone()],
        };
        parts.iter().any(|p| {
            let pat = if p.is_none_ty() {
                CheckPat { quals: Vec::new(), tags: Vec::new(), qual_args: Vec::new(), base: None, is_none: true, unresolved: false, exact: None, roots: Vec::new(), some: false, tag_of: None }
            } else {
                CheckPat {
                    tags: Vec::new(),
                    quals: p.quals().iter().filter(|q| !crate::types::is_proj_name(&q.name)).map(|q| q.name.clone()).collect(),
                    qual_args: Vec::new(),
                    base: Some(p.strip_quals().clone()),
                    is_none: false,
                    unresolved: false,
                    exact: None,
                    roots: Vec::new(),
                    some: false,
                    tag_of: None,
                }
            };
            arm == p || self.arm_matches_among(arm, &refs, &pat)
        })
    }

    /// [call-over] How a diagnostic names operand `i` of an `over` call.
    fn over_arg_name(call: &Expr, i: usize) -> String {
        let receiver = match call {
            Expr::Call { callee, .. } => match callee.as_ref() {
                Expr::Field { base, .. } => !desugar::is_namespace_path(base),
                Expr::Scoped { base, .. } | Expr::EffectScoped { base, .. } => base.is_some(),
                _ => false,
            },
            _ => false,
        };
        match (receiver, i) {
            (true, 0) => "the receiver".to_string(),
            (true, i) => format!("argument {i}"),
            (false, i) => format!("argument {}", i + 1),
        }
    }

    /// [call-over] A cell (or a leaf's rectangle) as a diagnostic says it:
    /// the arms selected at each position, a union where there are several.
    fn over_cell_text(&self, positions: &[Position], sets: &[Vec<usize>]) -> String {
        let parts: Vec<String> = positions
            .iter()
            .zip(sets)
            .map(|(p, s)| {
                let arms: Vec<Ty> = s.iter().map(|&a| p.arms[a].clone()).collect();
                if arms.len() == 1 { arms[0].to_string() } else { crate::types::Arms(&arms).to_string() }
            })
            .collect();
        if parts.len() == 1 {
            format!("`{}`", parts[0])
        } else {
            format!("`({})`", parts.join(", "))
        }
    }

    /// [call-over] The name an `over` call's callee is written with.
    fn over_callee_name(callee: &Expr) -> String {
        match callee {
            Expr::Ident(id) => id.name.clone(),
            Expr::Field { field, .. } => field.name.clone(),
            Expr::Scoped { name, .. } | Expr::EffectScoped { name, .. } => name.name.clone(),
            _ => String::new(),
        }
    }

    /// [call-over] Where a refusal to resolve leaf `n`'s call lands: the copy
    /// and its callee's name.
    /// Whether `at` is in one of the leaf copies `first..first + leaves` of
    /// the `over` at `over` (its own copy, or a copy nested in it).
    fn in_over_leaf(at: Span, over: Span, first: u32, leaves: u32) -> bool {
        let (depth, own) = (at.copy_depth(), over.copy_depth());
        if depth <= own {
            return false;
        }
        let mut copy = at.copy;
        for _ in 0..depth - own - 1 {
            copy /= Span::COPY_ARMS + 1;
        }
        copy / (Span::COPY_ARMS + 1) == over.copy && (first..first + leaves).contains(&(copy % (Span::COPY_ARMS + 1)))
    }

    /// [call-over] The part list an alternative names, when it is one bare
    /// name that resolves to one.
    fn over_list_of(&self, alt: &ast::OverAlt) -> Option<&'p ast::OverPartsDecl> {
        if alt.tuple {
            return None;
        }
        let [OverPart::Type(ast::Type::Named { qualifiers, base })] = alt.parts.as_slice() else { return None };
        if !qualifiers.is_empty() || !base.args.is_empty() || !base.value_args.is_empty() {
            return None;
        }
        self.named(base).over_parts.map(|(o, _)| o)
    }

    /// [lsp-definition] An alternative naming a part list refers to its
    /// declaration.
    fn over_list_ref(&mut self, alt: &ast::OverAlt) {
        if self.over_list_of(alt).is_none() {
            return;
        }
        let [OverPart::Type(ast::Type::Named { base, .. })] = alt.parts.as_slice() else { return };
        if let Some(site) = self.named(base).def {
            self.record_ref(base.name.span, Ref::Def(site));
        }
    }

    /// [call-over] Adds `alt` to `out`, or, when it names a part list, the
    /// list's alternatives in its place, in written order, each expanded in
    /// turn. `false` when a list cannot be expanded: one that names itself
    /// (`stack` holds the lists being expanded) or whose names do not
    /// resolve, which its declaration reports.
    fn over_expand(&self, alt: &'p ast::OverAlt, site: Span, list: Option<&'p str>, stack: &mut Vec<&'p ast::OverPartsDecl>, out: &mut Vec<Written<'p>>) -> bool {
        let Some(decl) = self.over_list_of(alt) else {
            out.push(Written { alt, site, list });
            return true;
        };
        // Lists are told apart by declaration: an import alias can give
        // another module's list this one's name.
        if stack.iter().any(|d| std::ptr::eq(*d, decl)) || !self.over_list_sound(decl) {
            return false;
        }
        stack.push(decl);
        let mut ok = true;
        for a in &decl.alts {
            ok &= self.over_expand(a, site, Some(decl.name.name.as_str()), stack, out);
        }
        stack.pop();
        ok
    }

    /// [call-over] The names `ty` writes that are part lists, or that nothing
    /// declares where they are written.
    fn over_part_names(&self, ty: &ast::Type) -> PartNames {
        struct Walk<'c, 'p, 'r> {
            checker: &'c Checker<'p, 'r>,
            out: PartNames,
            // A type's value arguments (`Set<Int>(h, e)`'s identities,
            // `Idx(xs)`'s root) name values, not types.
            values: Vec<Span>,
        }
        impl salvo_syntax::visit::Visitor for Walk<'_, '_, '_> {
            fn visit_type_ref(&mut self, r: &TypeRef) {
                self.values.extend(r.value_args.iter().map(|a| a.span()));
                if self.values.iter().any(|v| v.start <= r.span.start && r.span.end <= v.end) {
                    return;
                }
                let name = r.name.name.as_str();
                let m = self.checker.named(r);
                if m.over_parts.is_some() {
                    self.out.lists.push((r.span, name.to_string()));
                } else if !(names_type(name, &m)
                    || names_qualifier(name, &m)
                    || self.checker.names_generic(r)
                    || name.starts_with('.')
                    || matches!(name, "Never" | "Any" | "self")
                    || ast::TypeLit::from_ref_name(name).is_some())
                {
                    self.out.unknown.push((r.span, name.to_string()));
                }
            }
        }
        let mut walk = Walk { checker: self, out: PartNames::default(), values: Vec::new() };
        salvo_syntax::visit::walk_type(&mut walk, ty);
        walk.out
    }

    /// [call-over] Whether every name a part list writes resolves, a list
    /// only where it stands for alternatives: what its declaration's check
    /// requires, so a clause naming a broken list adds nothing to it.
    fn over_list_sound(&self, decl: &ast::OverPartsDecl) -> bool {
        decl.alts.iter().filter(|a| self.over_list_of(a).is_none()).flat_map(|a| &a.parts).all(|p| match p {
            OverPart::Star(_) => true,
            OverPart::Type(t) => {
                let names = self.over_part_names(t);
                names.lists.is_empty() && names.unknown.is_empty()
            }
        })
    }

    /// [call-over] A part list's declaration: its parts are concrete types
    /// that resolve where it is written (a name spelled as a type parameter
    /// is `call-over:parts-generic`), a list stands only for alternatives
    /// (`call-over:parts-in-part`), and it does not name itself
    /// (`call-over:cyclic-parts`, at the alternative that starts the cycle).
    pub(super) fn check_over_parts(&mut self, decl: &'p ast::OverPartsDecl) {
        for alt in &decl.alts {
            if let Some(inner) = self.over_list_of(alt) {
                self.over_list_ref(alt);
                let mut chain = vec![decl];
                if self.over_cycle(decl, inner, &mut chain) {
                    let names: Vec<&str> = chain.iter().map(|d| d.name.name.as_str()).collect();
                    self.error(alt.span, messages::call_over_cyclic_parts(&decl.name.name, &names.join(" -> ")));
                }
                continue;
            }
            for part in &alt.parts {
                let OverPart::Type(t) = part else { continue };
                let names = self.over_part_names(t);
                for (at, name) in &names.lists {
                    self.error(*at, messages::call_over_parts_in_part(name));
                }
                let generic: Vec<&(Span, String)> = names.unknown.iter().filter(|(_, n)| looks_generic(n)).collect();
                for (at, name) in &generic {
                    self.error(*at, messages::call_over_parts_generic(name));
                }
                if names.lists.is_empty() && generic.is_empty() {
                    self.validate_type(t);
                }
            }
        }
    }

    /// [call-over] Whether expanding `list` comes back to `own`; `chain`
    /// holds the lists on the way, and the way back on `true`.
    fn over_cycle(&self, own: &'p ast::OverPartsDecl, list: &'p ast::OverPartsDecl, chain: &mut Vec<&'p ast::OverPartsDecl>) -> bool {
        if std::ptr::eq(list, own) {
            chain.push(list);
            return true;
        }
        if chain.iter().any(|d| std::ptr::eq(*d, list)) {
            return false;
        }
        chain.push(list);
        for alt in &list.alts {
            if let Some(inner) = self.over_list_of(alt) {
                if self.over_cycle(own, inner, chain) {
                    return true;
                }
            }
        }
        chain.pop();
        false
    }

    fn over_link_spans(call: &Expr, n: u32) -> Vec<Span> {
        let Expr::Call { callee, span, .. } = call else { return Vec::new() };
        let mut at = vec![span.in_copy(n)];
        match callee.as_ref() {
            Expr::Ident(id) => at.push(id.span.in_copy(n)),
            Expr::Field { field, span: fspan, .. } => at.extend([fspan.in_copy(n), field.span.in_copy(n)]),
            Expr::Scoped { name, span: s, .. } | Expr::EffectScoped { name, span: s, .. } => at.extend([s.in_copy(n), name.span.in_copy(n)]),
            _ => {}
        }
        at
    }
    /// [over-fn-value] Checks `f over P`, a call's argument, as the lambda
    /// `(x1, …, xn) -> f(x1, …, xn) over P` it stands for (Unions.md,
    /// "Passing a carved function"), `n` and the parameter types the
    /// function type of the parameter it is passed to (`expected`), exactly
    /// as an untyped lambda is typed there. Refused elsewhere
    /// (`call-over:fn-value-place`), before a callee that names no function
    /// (`call-over:fn-value-callee`), and where the slot's function type is
    /// not known yet (`call-over:fn-value-untyped`).
    pub(super) fn check_over_fn(&mut self, e: &'p Expr, expected: Option<&Ty>) -> Ty {
        let Expr::OverFn { callee, else_block, arg, span, .. } = e else { unreachable!("check_over_fn on another expression") };
        let span = *span;
        // A check before this one (a probe, another overload's) may have
        // made one at another arity.
        self.over_fn_lambdas.remove(&self.key(span));
        self.out.over_fn_arity.remove(&self.key(span));
        let refusal = if !*arg {
            Some((span, messages::call_over_fn_value_place()))
        } else {
            match callee.as_ref() {
                Expr::Ident(_) | Expr::Scoped { .. } | Expr::EffectScoped { .. } | Expr::SelfScoped { .. } => None,
                Expr::Field { base, .. } if desugar::is_namespace_path(base) => None,
                other => Some((other.span(), messages::call_over_fn_value_callee())),
            }
        };
        if let Some((at, msg)) = refusal {
            self.error(at, msg);
            return self.over_fn_refused(else_block.as_ref());
        }
        let why = match expected.map(|t| t.strip_quals()) {
            None | Some(Ty::Unknown) => Some("nothing gives this argument a type".to_string()),
            Some(Ty::Fn { params, .. }) => params
                .iter()
                .find(|p| ty_mentions_unknown(p) || mentions_unknown_var(p, &self.generics))
                .map(|p| format!("the parameter it is passed to takes `{p}`, which no argument before it has bound")),
            Some(t) => Some(format!("the parameter it is passed to is `{t}`, not a function type")),
        };
        if let Some(why) = why {
            // [type-unknown-lenient] An expected type nothing inferred is
            // another mistake's.
            if !expected.is_some_and(|t| t.is_unknown()) {
                self.error(span, messages::call_over_fn_value_untyped(&why));
            }
            return self.over_fn_refused(else_block.as_ref());
        }
        let Some(Ty::Fn { params, .. }) = expected.map(|t| t.strip_quals()) else { unreachable!() };
        let arity = params.len();
        let Some(lambda) = desugar::over_fn_lambda(e, arity) else {
            if span.copy_depth() >= Span::COPY_DEPTH {
                self.error(span, messages::call_over_too_deep());
            } else {
                self.error(span, messages::call_over_too_many_subjects(&arity));
            }
            return self.over_fn_refused(else_block.as_ref());
        };
        // The checker reads the tree it checks for the program's lifetime;
        // the lambda is made here, so it is kept for as long.
        let lambda: &'p Expr = Box::leak(Box::new(lambda));
        let key = self.key(span);
        self.over_fn_lambdas.insert(key, lambda);
        self.out.over_fn_arity.insert(key, arity as u8);
        self.check_expr_inner(lambda, expected)
    }

    /// [over-fn-value] What is left to check of a refused `f over P`: its
    /// `else` block, once, so its mistakes are said and the locals it reads
    /// are used [var-unused].
    pub(super) fn over_fn_refused(&mut self, else_block: Option<&'p Block>) -> Ty {
        if let Some(b) = else_block {
            let entry = self.snapshot_narrows();
            self.check_block_value(b);
            self.restore_narrows(&entry);
        }
        Ty::Unknown
    }

    /// [over-fn-value] What a pass over a call's arguments reads where it
    /// reads a lambda: for `f over P`, the lambda it was checked as (the
    /// same span, so every lambda table keyed by it finds it), and any other
    /// argument as it is.
    pub(super) fn lambda_view(&self, e: &'p Expr) -> &'p Expr {
        match e {
            Expr::OverFn { span, .. } => self.over_fn_lambdas.get(&self.key(*span)).copied().unwrap_or(e),
            _ => e,
        }
    }

}

/// [over-fn-value] A lambda as a call's argument, written or as `f over P`
/// stands for one: what may take its parameter types from the slot.
pub(super) fn lambda_like(e: &Expr) -> bool {
    matches!(e, Expr::Lambda { .. } | Expr::OverFn { .. })
}

/// [over-fn-value] Whether `t` mentions a type variable that is not one of
/// `known` (the enclosing declaration's): a callee's variable no argument
/// has bound yet.
fn mentions_unknown_var(t: &Ty, known: &HashSet<String>) -> bool {
    match t.walk_form() {
        UnionForm::One(Ty::Var(name) | Ty::RootedVar { name, .. }) => !known.contains(name),
        UnionForm::One(Ty::Named { args, .. }) | UnionForm::Arms(args) | UnionForm::One(Ty::Tuple(args)) => args.iter().any(|a| mentions_unknown_var(a, known)),
        UnionForm::One(Ty::Qualified { base, .. }) => mentions_unknown_var(base, known),
        UnionForm::One(Ty::Array(e)) => mentions_unknown_var(e, known),
        UnionForm::One(Ty::Fn { params, ret, .. }) => params.iter().any(|p| mentions_unknown_var(p, known)) || mentions_unknown_var(ret, known),
        _ => false,
    }
}
