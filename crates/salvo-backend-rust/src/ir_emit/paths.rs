//! [rs-path] An `in c` handle on Rust is a **storage path** from its
//! container: field steps, tuple steps, list indices and map slots, computed
//! once when the locator answers it and walked at every use (COMPLETED.md's
//! "Design record: group borrowing"). The path's type belongs to the (container type, element type)
//! pair and is read off the type definitions, so handles from any accessor of
//! one container compare and split:
//! - one way from the container to the element: the tuple of its dynamic
//!   positions (`usize` for one, `()` for none) — a list handle is a `usize`,
//!   a `Grid`'s is the index into its `cells`;
//! - several ways: a generated enum, one variant per way, each holding that
//!   way's positions, walked by a `match`.
//!
//! Kotlin needs none of it: a handle there is the element itself.

use std::collections::HashMap;

use salvo_core::types::{same_repr, Ty};
use salvo_core::ModulePath;
use salvo_core::ir::build::refs::{ref_container, storage};

use super::body::Kind;
use super::{member_ident, rs_ident, ModuleEmitter, Shared};
use crate::messages;
use salvo_syntax::messages::Message;

/// [rs-path] [rs-host-abi] The name of an enum path's way `v`, after its
/// field path (`Captain`, `Bench(usize)`; a tuple step is `T0`, a way of
/// positions alone `At`), so host code answering one reads as the struct
/// does; numbered where two ways would share a name.
pub fn variant_name(shapes: &[Vec<PStep>], v: usize) -> String {
    let name = |s: &[PStep]| -> String {
        let mut out = String::new();
        for st in s {
            match st {
                PStep::Field(f) => {
                    for part in f.split('_').filter(|p| !p.is_empty()) {
                        let mut cs = part.chars();
                        if let Some(c) = cs.next() {
                            out.extend(c.to_uppercase());
                            out.push_str(cs.as_str());
                        }
                    }
                }
                PStep::Tuple(i) => out.push_str(&format!("T{i}")),
                PStep::Index | PStep::Slot | PStep::Key | PStep::Range => {}
            }
        }
        if out.is_empty() { "At".to_string() } else { out }
    };
    let n = name(&shapes[v]);
    if shapes.iter().enumerate().any(|(w, s)| w != v && name(s) == n) {
        format!("{n}{v}")
    } else {
        n
    }
}

/// One step of a path *shape*: what the type definitions say, positions not
/// filled in.
#[derive(Clone, Debug, PartialEq)]
pub enum PStep {
    Field(String),
    Tuple(usize),
    /// A list, deque or array position.
    Index,
    /// A map entry's slot, reaching its value.
    Slot,
    /// [rs-host-abi] A map entry's slot, reaching its key (read-only: a
    /// map's keys are `!canbe Mut`), read through the host's `slot_key`.
    Key,
    /// [col-slice] A run of a list's or an array's elements, `[from..to]`:
    /// a `(usize, usize)` pair, the run's bounds in the container.
    Range,
}

/// The path type of one (container type, element type) pair.
#[derive(Clone, Debug)]
pub struct PathTy {
    pub shapes: Vec<Vec<PStep>>,
    /// The generated enum, when there is more than one shape.
    pub enum_name: Option<String>,
    pub home: Option<ModulePath>,
    /// A handle into a container that is a type parameter: the Rust type
    /// parameter standing for its path, resolved through `Proj`.
    pub generic: Option<String>,
}

fn dyn_count(shape: &[PStep]) -> usize {
    shape.iter().filter(|s| matches!(s, PStep::Index | PStep::Slot | PStep::Key | PStep::Range)).count()
}

/// [col-slice] The element type of a container a slice may view: a list's
/// or an array's (a deque is a ring, with no contiguous run to view).
fn seq_elem(c: &Ty) -> Option<&Ty> {
    match c {
        Ty::Named { name, args, .. } if name == "List" && args.len() == 1 => Some(&args[0]),
        Ty::Array(x) => Some(x),
        Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => None,
        _ => None,
    }
}

/// [col-slice] A slice of a slice is one run of the root: adjacent range
/// steps compose, the inner bounds offset by the outer start (each was
/// checked against its own container when it was made).
pub fn compose_ranges(steps: &[SStep]) -> Vec<SStep> {
    let mut out: Vec<SStep> = Vec::new();
    for st in steps {
        if let (SStep::Dyn(PStep::Range, q), Some(SStep::Dyn(PStep::Range, p))) = (st, out.last()) {
            let p = p.clone();
            out.pop();
            out.push(SStep::Dyn(PStep::Range, format!("({p}.0 + {q}.0, {p}.0 + {q}.1)")));
            continue;
        }
        out.push(st.clone());
    }
    out
}

/// A step of a path whose positions are known as code.
#[derive(Clone, Debug)]
pub enum SStep {
    Field(String),
    Tuple(usize),
    /// A position (`PStep::Index` or `PStep::Slot`), as code.
    Dyn(PStep, String),
    /// A value of an enum path type: its shape is only known at run time.
    Opaque(PathTy, String),
    /// A value of a generic path type: resolved through `Proj`.
    Proj(String),
    /// [rs-proj-held] A writable projection owned on some path, held in the
    /// named `crate::seq::Held` local: a position of this path type in the
    /// place rendered so far, the index of one of the named values listed
    /// (each the place's code), or a value of its own. The steps after it
    /// apply to each.
    Held(PathTy, String, Vec<(String, bool)>),
    /// [rs-binder-path] The payload of the union arm named by the pattern (the whole pattern, binding
    /// `__v_`), in the place rendered so far, matched at each use (and what a shared and what a mutable
    /// borrow of the binding spell). A binder is this path, never a borrow held across the subject's reads.
    Arm(String, String, String),
}

/// A handle: the container's root place, and the path from it.
#[derive(Clone, Debug)]
pub struct Handle {
    pub root: String,
    pub steps: Vec<SStep>,
}

/// How a handle local is bound.
#[derive(Clone, Debug)]
pub enum HandleBinding {
    Total(Handle),
    /// An optional handle not yet tested: `var: Option<P>`, a position of
    /// `prefix` once present.
    Optional { var: String, prefix: Handle, pt: PathTy },
}

/// [rs-pos-list] Whether the locator `f` answers a place of its anchor
/// parameter `k`'s own element: `k` is a list of a type parameter's elements
/// with no slot over them (`list: List<T>`), the result, optional or not, is
/// a place of that `T` in it (`T in list`), one index into the list, and
/// no other parameter mentions `T` (a callback over it would be handed the
/// position for the element).
fn answers_own_element(s: &Shared<'_>, f: &salvo_core::ir::FnDecl, k: usize) -> bool {
    let Some(Ty::Named { name, args, .. }) = f.params.get(k).map(|p| p.ty.strip_quals()) else { return false };
    let [Ty::Var(v)] = args.as_slice() else { return false };
    if name != "List" || !f.type_params.iter().any(|t| !t.effect && &t.name == v) || s.slot_over_var(f, v) {
        return false;
    }
    if f.params.iter().enumerate().any(|(i, p)| i != k && super::rooted::mentions(&p.ty, v)) {
        return false;
    }
    let ret = f.ret.strip_quals().without_none();
    ret.is_proj() && super::rooted::is_bare_var(&ret, v) && salvo_core::ir::sig::ret_roots(salvo_core::ir::sig::Sig::of(f)) == [k]
}

/// The key a (container, element) pair is cached under: their storage,
/// spelled without roots (a type's roots never choose a path).
pub fn path_key(c: &Ty, e: &Ty) -> (String, String) {
    (storage(c).key_display(), storage(e).key_display())
}

impl<'p> Shared<'p> {
    /// Every way from `c` to `e` through the type definitions.
    fn shapes(&self, c: &Ty, e: &Ty, prefix: &mut Vec<PStep>, stack: &mut Vec<String>, out: &mut Vec<Vec<PStep>>) -> Result<(), Message> {
        let c = storage(&self.unalias(c));
        let e = storage(e);
        // [col-slice] An array of the container's own elements is a run of
        // them, a slice: a range, not the container itself.
        if let (Ty::Array(x), Some(ce)) = (&e, seq_elem(&c)) {
            if same_repr(&storage(ce), &storage(x)) {
                prefix.push(PStep::Range);
                out.push(prefix.clone());
                prefix.pop();
                return Ok(());
            }
        }
        if same_repr(&c, &e) {
            out.push(prefix.clone());
            // The element holding more of itself would make the paths
            // unbounded (a recursive type).
            let key = c.key_display();
            if stack.contains(&key) {
                return Err(messages::rs_path_recursive_container(&c));
            }
            stack.push(key);
            let mut deeper = Vec::new();
            let r = self.shapes_inner(&c, &e, prefix, stack, &mut deeper);
            stack.pop();
            r?;
            if !deeper.is_empty() {
                return Err(messages::rs_path_recursive_container(&c));
            }
            return Ok(());
        }
        let key = c.key_display();
        if stack.contains(&key) {
            return Ok(());
        }
        stack.push(key);
        let r = self.shapes_inner(&c, &e, prefix, stack, out);
        stack.pop();
        r
    }

    fn shapes_inner(&self, c: &Ty, e: &Ty, prefix: &mut Vec<PStep>, stack: &mut Vec<String>, out: &mut Vec<Vec<PStep>>) -> Result<(), Message> {
        let via = |step: PStep, t: &Ty, prefix: &mut Vec<PStep>, stack: &mut Vec<String>, out: &mut Vec<Vec<PStep>>| -> Result<(), Message> {
            prefix.push(step);
            let r = self.shapes(t, e, prefix, stack, out);
            prefix.pop();
            r
        };
        match c {
            Ty::Named { name, args, .. } if (name == "List" || name == "Deque") && args.len() == 1 => via(PStep::Index, &args[0], prefix, stack, out),
            Ty::Array(x) => via(PStep::Index, x, prefix, stack, out),
            // [rs-host-abi] A map's place is an entry's slot: the value's,
            // or, read-only, the key's (what std's hosts answer) where no
            // place in the value has the type. A locator answering a key's
            // place called where the value has one too is refused at the
            // call (`key_place_shifted`), never read as the value's.
            Ty::Named { name, args, .. } if (name == salvo_syntax::known::MAP_TYPE || name == salvo_syntax::known::SORTED_MAP_TYPE) && args.iter().filter(|a| !matches!(a, Ty::FnName(_))).count() == 2 => {
                let mut kv = args.iter().filter(|a| !matches!(a, Ty::FnName(_))).cloned();
                let (k, v) = (kv.next().unwrap(), kv.next().unwrap());
                let before = out.len();
                via(PStep::Slot, &v, prefix, stack, out)?;
                if out.len() > before {
                    return Ok(());
                }
                via(PStep::Key, &k, prefix, stack, out)
            }
            Ty::Tuple(es) => {
                for (i, t) in es.iter().enumerate() {
                    via(PStep::Tuple(i), t, prefix, stack, out)?;
                }
                Ok(())
            }
            Ty::Named { name, args, .. } => {
                let Some(s) = self.struct_decl(name) else { return Ok(()) };
                let subst: HashMap<String, Ty> = s.type_params.iter().map(|t| t.name.clone()).zip(args.iter().cloned()).collect();
                for f in &s.fields {
                    let ft = super::decls::subst_ty(&f.ty, &subst);
                    via(PStep::Field(f.name.clone()), &ft, prefix, stack, out)?;
                }
                Ok(())
            }
            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => Ok(()),
            _ => Ok(()),
        }
    }

    /// The path type of handles of element type `e` into `c`.
    pub fn path_ty(&mut self, c: &Ty, e: &Ty) -> Result<PathTy, Message> {
        let key = path_key(c, e);
        if let Some(p) = self.paths.get(&key) {
            return p.clone();
        }
        let r = self.compute_path_ty(c, e, false);
        self.paths.insert(key, r.clone());
        r
    }

    fn compute_path_ty(&self, c: &Ty, e: &Ty, may_enum: bool) -> Result<PathTy, Message> {
        let cs = storage(c);
        if matches!(cs, Ty::Var(_)) {
            return Err(messages::rs_path_generic_container(&cs));
        }
        let mut out = Vec::new();
        self.shapes(c, e, &mut Vec::new(), &mut Vec::new(), &mut out)?;
        if out.is_empty() {
            return Err(messages::rs_path_no_storage_holds(&cs, &storage(e)));
        }
        if out.len() == 1 {
            return Ok(PathTy { shapes: out, enum_name: None, home: None, generic: None });
        }
        if !may_enum {
            return Err(messages::rs_path_not_declared_ahead(&cs, &storage(e)));
        }
        let san = |t: &Ty| -> String { t.key_display().chars().map(|ch| if ch.is_alphanumeric() { ch } else { '_' }).collect() };
        let name = format!("__Proj_{}__{}_", san(&cs), san(&storage(e)));
        // Declared with the container's type, else the element's.
        let home = [&cs, &storage(e)].into_iter().find_map(|t| match t {
            Ty::Named { name, .. } => self.symbols.key_modules.get(name.as_str()).map(|m| (*m).clone()),
            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => None,
            _ => None,
        });
        Ok(PathTy { shapes: out, enum_name: Some(name), home, generic: None })
    }

    /// [rs-path] Every handle type the program mentions, its path type
    /// computed ahead so an enum is declared before any module names it.
    pub fn compute_paths(&mut self) {
        let mut pairs: Vec<(Ty, Ty)> = Vec::new();
        let mut root_pairs: Vec<(Ty, Ty)> = Vec::new();
        let seen_ty = |t: &Ty, pairs: &mut Vec<(Ty, Ty)>| {
            collect_handles(t, pairs);
        };
        for m in &self.ir.modules {
            for d in &m.decls {
                let fns: Vec<&salvo_core::ir::FnDecl> = match d {
                    salvo_core::ir::Decl::Fn(f) => vec![f],
                    salvo_core::ir::Decl::Impl(h) => h.members.iter().chain(h.init.iter()).collect(),
                    salvo_core::ir::Decl::Interface(i) => {
                        for mem in &i.members {
                            seen_ty(&mem.ret, &mut pairs);
                        }
                        Vec::new()
                    }
                    _ => Vec::new(),
                };
                for f in fns {
                    // [rs-canbe-proj] A fn with a slot over a type
                    // variable reads its elements through the runtime's
                    // `Proj`.
                    if !self.slotted_vars(f).is_empty() {
                        self.needs_seq = true;
                    }
                    if !ModuleEmitter::generic_path_pairs(f).is_empty() {
                        self.needs_proj = true;
                        self.needs_seq = true;
                    }
                    seen_ty(&f.ret, &mut pairs);
                    for p in &f.params {
                        seen_ty(&p.ty, &mut pairs);
                    }
                    // [rs-view] [proj-anchor] An anchor holding its view's
                    // root: the path from it is data.
                    for (i, _) in salvo_core::ir::sig::view_anchors(self.slotted.of_fn(f)) {
                        pairs.extend(self.anchor_root_pairs(f, i).into_iter().flatten());
                    }
                    // [rs-view] A view result carrying the path from its
                    // parameter, and a fn type answering one.
                    let carried: Vec<(Ty, Ty)> = self.ret_root_pairs(f).into_iter().flatten().chain(f.params.iter().flat_map(|p| self.fn_ty_root_pairs(&p.ty).into_iter().flatten())).collect();
                    root_pairs.extend(carried.iter().cloned());
                    pairs.extend(carried);
                    if let Some(b) = &f.body {
                        let mut from_stmts: Vec<(Ty, Ty)> = Vec::new();
                        let mut from_exprs: Vec<(Ty, Ty)> = Vec::new();
                        let mut loc_calls: Vec<(salvo_core::ir::DeclId, Vec<Ty>, Ty)> = Vec::new();
                        super::body::walk_block(
                            b,
                            &mut |s| match s {
                                salvo_core::ir::Stmt::Let { ty, .. } | salvo_core::ir::Stmt::ForEach { ty, .. } | salvo_core::ir::Stmt::Narrow { ty, .. } => collect_handles(ty, &mut from_stmts),
                                _ => {}
                            },
                            &mut |e| {
                                collect_handles(&e.ty, &mut from_exprs);
                                if let salvo_core::ir::ExprKind::Call { target: salvo_core::ir::FnRef::Decl(id), args, .. } = &e.kind {
                                    loc_calls.push((id.clone(), args.iter().map(|a| a.ty.clone()).collect(), e.ty.clone()));
                                }
                            },
                        );
                        pairs.extend(from_stmts);
                        pairs.extend(from_exprs);
                        // [rs-path] A locator generic over its container whose
                        // result the call reads as a borrow (its element can
                        // never be written there) still answers a path, which
                        // the concrete pair resolves.
                        for (id, arg_tys, ty) in loc_calls {
                            let Some(callee) = self.fn_decl(&id) else { continue };
                            if !self.is_locator(callee) || ModuleEmitter::generic_path_pairs(callee).is_empty() || salvo_core::ir::build::refs::has_ref(&ty) {
                                continue;
                            }
                            let Some(c) = self.lend_param(callee).and_then(|k| arg_tys.get(k)) else { continue };
                            let elem = ty.without_none();
                            pairs.push((c.clone(), storage(&elem)));
                        }
                    }
                }
            }
        }
        for (c, e) in pairs {
            let key = path_key(&c, &e);
            if self.paths.contains_key(&key) {
                continue;
            }
            let r = self.compute_path_ty(&c, &e, true);
            if let Ok(p) = &r {
                if p.enum_name.is_some() {
                    self.path_enums.push(p.clone());
                }
                if !mentions_var(&c) && !mentions_var(&e) {
                    self.path_pairs.push((storage(&c), storage(&e), p.clone()));
                }
            }
            self.paths.insert(key, r);
        }
        for (c, e) in root_pairs {
            if let Some(Ok(PathTy { enum_name: Some(n), .. })) = self.paths.get(&path_key(&c, &e)) {
                self.root_enums.insert(n.clone());
            }
        }
    }
}

fn mentions_var(t: &Ty) -> bool {
    match &*t.flat_view() {
        Ty::Var(_) | Ty::RootedVar { .. } => true,
        Ty::Inst { view, .. } => view.parts().iter().any(|a| mentions_var(a)),
        Ty::Named { args, .. } | Ty::Tuple(args) => args.iter().any(mentions_var),
        Ty::Qualified { base, .. } => mentions_var(base),
        Ty::Array(e) => mentions_var(e),
        Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) => false,
        _ => false,
    }
}

/// Every (container, element) pair of the handle types inside `t`.
pub fn collect_handles(t: &Ty, out: &mut Vec<(Ty, Ty)>) {
    match &*t.flat_view() {
        Ty::Qualified { quals, base } => {
            if let Some(c) = quals.iter().find(|q| q.name == "ref").and_then(|q| q.args.first()) {
                out.push((c.clone(), storage(base)));
            }
            collect_handles(base, out);
        }
        Ty::Inst { view, .. } => view.parts().iter().for_each(|a| collect_handles(a, out)),
        Ty::Tuple(arms) => arms.iter().for_each(|a| collect_handles(a, out)),
        Ty::Named { args, .. } => args.iter().for_each(|a| collect_handles(a, out)),
        Ty::Array(e) => collect_handles(e, out),
        Ty::Fn { params, ret, effects, .. } => {
            params.iter().chain(effects).for_each(|a| collect_handles(a, out));
            collect_handles(ret, out);
        }
        Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => {}
        _ => {}
    }
}

impl<'a, 'p> ModuleEmitter<'a, 'p> {
    /// [rs-path] Whether the locator `f`, declared to answer a map key's
    /// place (`PStep::Key`) in its parameter `k`, is called where the path
    /// from `container` to `element` is another shape (the instantiated
    /// map's value holds a place of the key's type): refused, since the
    /// caller would read the slot as the value's.
    pub fn key_place_shifted(&mut self, f: &salvo_core::ir::FnDecl, k: usize, container: &Ty, element: &Ty, inst: &PathTy) -> bool {
        let Some(p) = f.params.get(k) else { return false };
        let Ok(declared) = self.s.path_ty(&p.ty, &storage(&f.ret)) else { return false };
        if !declared.shapes.iter().flatten().any(|s| *s == PStep::Key) || declared.shapes == inst.shapes {
            return false;
        }
        self.error(messages::rs_path_key_place(&f.name, &storage(container), &storage(element)));
        true
    }

    /// The path type a locator variant of `f` answers: its result's, a
    /// handle's or a reader's (a path in the lent parameter).
    pub fn loc_path_ty(&mut self, f: &salvo_core::ir::FnDecl, anchor: usize) -> Option<PathTy> {
        if salvo_core::ir::build::refs::has_ref(&f.ret) {
            return self.handle_path_ty(&f.ret);
        }
        let c = f.params.get(anchor)?.ty.clone();
        match self.s.path_ty(&c, &storage(&f.ret)) {
            Ok(p) => Some(p),
            Err(msg) => {
                self.error(msg);
                None
            }
        }
    }

    /// The path type of a handle type (its `ref` names the container).
    pub fn handle_path_ty(&mut self, handle: &Ty) -> Option<PathTy> {
        let Some(c) = ref_container(handle).cloned() else {
            self.error(messages::rs_path_handle_names_no_container(&handle));
            return None;
        };
        let e = storage(handle);
        // [rs-path] A container that is a type parameter: the fn's own
        // path type parameter for the pair.
        if matches!(storage(&c), Ty::Var(_)) {
            let key = path_key(&c, &e);
            if let Some((_, name)) = self.f.gen_paths.iter().find(|(k, _)| *k == key) {
                return Some(PathTy { shapes: Vec::new(), enum_name: None, home: None, generic: Some(name.clone()) });
            }
        }
        match self.s.path_ty(&c, &e) {
            Ok(p) => Some(p),
            Err(msg) => {
                self.error(msg);
                None
            }
        }
    }

    /// A path type's Rust spelling.
    pub fn path_rust(&self, pt: &PathTy) -> String {
        if let Some(g) = &pt.generic {
            return g.clone();
        }
        if let Some(n) = &pt.enum_name {
            let prefix = pt.home.as_ref().map(|m| self.s.prefix(m)).unwrap_or_else(|| "crate::".to_string());
            return format!("{prefix}{n}");
        }
        let tys: Vec<&str> = pt.shapes[0]
            .iter()
            .filter_map(|s| match s {
                PStep::Index | PStep::Slot | PStep::Key => Some("usize"),
                PStep::Range => Some("(usize, usize)"),
                _ => None,
            })
            .collect();
        match tys.len() {
            0 => "()".to_string(),
            1 => tys[0].to_string(),
            _ => format!("({})", tys.join(", ")),
        }
    }

    /// The steps a value `code` of path type `pt` stands for.
    pub fn steps_of_value(&self, pt: &PathTy, code: &str) -> Vec<SStep> {
        if pt.generic.is_some() {
            return vec![SStep::Proj(code.to_string())];
        }
        if pt.enum_name.is_some() {
            return vec![SStep::Opaque(pt.clone(), code.to_string())];
        }
        let shape = &pt.shapes[0];
        let n = dyn_count(shape);
        let mut k = 0;
        shape
            .iter()
            .map(|s| match s {
                PStep::Field(f) => SStep::Field(f.clone()),
                PStep::Tuple(i) => SStep::Tuple(*i),
                d => {
                    let c = if n == 1 { code.to_string() } else { format!("{code}.{k}") };
                    k += 1;
                    SStep::Dyn(d.clone(), c)
                }
            })
            .collect()
    }

    /// The variant `v` of an enum path, its positions bound to fresh names:
    /// (pattern, steps).
    fn variant_steps(&mut self, pt: &PathTy, v: usize) -> (String, Vec<SStep>) {
        let name = self.path_rust(pt);
        let mut binders = Vec::new();
        let steps: Vec<SStep> = pt.shapes[v]
            .iter()
            .map(|s| match s {
                PStep::Field(f) => SStep::Field(f.clone()),
                PStep::Tuple(i) => SStep::Tuple(*i),
                d => {
                    let b = self.fresh("p");
                    binders.push(b.clone());
                    SStep::Dyn(d.clone(), b)
                }
            })
            .collect();
        let vn = variant_name(&pt.shapes, v);
        let pat = if binders.is_empty() { format!("{name}::{vn}") } else { format!("{name}::{vn}({})", binders.join(", ")) };
        (pat, steps)
    }

    /// The place a handle names, as Rust text: `root.f[i]…`. An enum path
    /// is walked by a `match`, borrowing `&mut` when `mutable` (a write) and
    /// `&` otherwise.
    pub fn render_path(&mut self, root: &str, steps: &[SStep], mutable: bool) -> String {
        // [rs-view] A path into a view's writable field is one at its root.
        let (vroot, steps) = self.norm_view(root, steps);
        // A view's field over its whole root, a reference parameter: the
        // place it refers to (`&*&mut x` would lend the reference itself).
        let root = if vroot != root && steps.is_empty() && matches!(self.f.kinds.get(&vroot), Some(Kind::Ref | Kind::RefMut)) { format!("(*{vroot})") } else { vroot };
        let steps = &compose_ranges(&steps)[..];
        let mut out = root.clone();
        for (i, s) in steps.iter().enumerate() {
            match s {
                SStep::Field(f) => {
                    out.push('.');
                    out.push_str(&rs_ident(f));
                }
                SStep::Tuple(t) => out.push_str(&format!(".{t}")),
                SStep::Dyn(PStep::Range, c) => out.push_str(&format!("[{c}.0..{c}.1]")),
                SStep::Dyn(PStep::Key, c) => out = format!("(*{out}.slot_key({c}))"),
                SStep::Dyn(_, c) => out.push_str(&format!("[{c}]")),
                SStep::Proj(code) => {
                    let arg = self.proj_root(&out, mutable);
                    out = if mutable { format!("(*{code}.resolve({arg}))") } else { format!("(*{code}.resolve_ref({arg}))") };
                }
                SStep::Held(pt, var, names) => {
                    // Re-resolved at each use: the position against the
                    // root as it is now, the named value, or the value the
                    // local owns.
                    let (pt, var, names) = (pt.clone(), var.clone(), names.clone());
                    let rest = steps[i + 1..].to_vec();
                    let (m, r) = if mutable { ("&mut ", "ref mut ") } else { ("&", "ref ") };
                    let (p, v) = (self.fresh("p"), self.fresh("v"));
                    let mut at = self.steps_of_value(&pt, &p);
                    at.extend(rest.iter().cloned());
                    let at = self.render_path(&out, &at, mutable);
                    let mut named = String::new();
                    for (k, (n, _)) in names.iter().enumerate() {
                        let place = self.render_path(n, &rest, mutable);
                        named.push_str(&format!("crate::seq::Held::Name({k}) => {m}{place}, "));
                    }
                    let own = self.render_path(&format!("(*{v})"), &rest, mutable);
                    return format!("(*match {var} {{ crate::seq::Held::At({p}) => {m}{at}, {named}crate::seq::Held::Name(_) => unreachable!(), crate::seq::Held::Own({r}{v}) => {m}{own} }})");
                }
                SStep::Arm(pat, by_ref, by_mut) => {
                    // [rs-binder-path] The arm re-matched at the use: the subject may have been read
                    // (or lent whole) since the binding, which a held borrow would forbid.
                    let rest = steps[i + 1..].to_vec();
                    let (m, by) = if mutable { ("&mut ", by_mut) } else { ("&", by_ref) };
                    let inner = format!("(*match {m}{out} {{ {pat} => {by}, _ => unreachable!() }})");
                    return self.render_path(&inner, &rest, mutable);
                }
                SStep::Opaque(pt, code) => {
                    let pt = pt.clone();
                    let code = code.clone();
                    let rest = steps[i + 1..].to_vec();
                    let m = if mutable { "&mut " } else { "&" };
                    let mut arms = Vec::new();
                    for v in 0..pt.shapes.len() {
                        let (pat, mut vs) = self.variant_steps(&pt, v);
                        vs.extend(rest.iter().cloned());
                        let place = self.render_path(&out, &vs, mutable);
                        arms.push(format!("{pat} => {m}{place}"));
                    }
                    return format!("(*match {code} {{ {} }})", arms.join(", "));
                }
            }
        }
        out
    }

    /// The value of path type `pt` the steps stand for, as code.
    pub fn path_value(&mut self, steps: &[SStep], pt: &PathTy) -> Option<String> {
        let steps = &compose_ranges(steps)[..];
        // [rs-proj-held] A value that may be owned is no position.
        if steps.iter().any(|s| matches!(s, SStep::Held(..) | SStep::Arm(..))) {
            self.error(messages::rs_proj_held_position());
            return None;
        }
        if let [SStep::Proj(code)] = steps {
            if pt.generic.is_some() {
                return Some(code.clone());
            }
        }
        if steps.iter().any(|s| matches!(s, SStep::Proj(_))) || pt.generic.is_some() {
            self.error(messages::rs_path_generic_where_other_expected());
            return None;
        }
        // The value itself, when it already is one of this type.
        if let [SStep::Opaque(inner, code)] = steps {
            if inner.enum_name.is_some() && inner.enum_name == pt.enum_name {
                return Some(code.clone());
            }
        }
        if let Some(i) = steps.iter().position(|s| matches!(s, SStep::Opaque(..))) {
            let SStep::Opaque(inner, code) = &steps[i] else { unreachable!() };
            let (inner, code) = (inner.clone(), code.clone());
            let mut arms = Vec::new();
            for v in 0..inner.shapes.len() {
                let (pat, vs) = self.variant_steps(&inner, v);
                let mut all: Vec<SStep> = steps[..i].to_vec();
                all.extend(vs);
                all.extend(steps[i + 1..].iter().cloned());
                let val = self.path_value(&all, pt)?;
                arms.push(format!("{pat} => {val}"));
            }
            return Some(format!("match {code} {{ {} }}", arms.join(", ")));
        }
        let shape: Vec<PStep> = steps
            .iter()
            .map(|s| match s {
                SStep::Field(f) => PStep::Field(f.clone()),
                SStep::Tuple(t) => PStep::Tuple(*t),
                SStep::Dyn(d, _) => d.clone(),
                SStep::Opaque(..) | SStep::Proj(_) | SStep::Held(..) | SStep::Arm(..) => unreachable!(),
            })
            .collect();
        let codes: Vec<String> = steps.iter().filter_map(|s| if let SStep::Dyn(_, c) = s { Some(c.clone()) } else { None }).collect();
        let Some(v) = pt.shapes.iter().position(|s| *s == shape) else {
            self.error(messages::rs_path_path_not_allowed());
            return None;
        };
        if pt.enum_name.is_some() {
            let name = self.path_rust(pt);
            let vn = variant_name(&pt.shapes, v);
            return Some(if codes.is_empty() { format!("{name}::{vn}") } else { format!("{name}::{vn}({})", codes.join(", ")) });
        }
        Some(match codes.len() {
            0 => "()".to_string(),
            1 => codes[0].clone(),
            _ => format!("({})", codes.join(", ")),
        })
    }

    /// A handle's steps with the container's own steps taken off the
    /// front (an `in c` argument is a path in the argument passed as `c`).
    pub fn strip_prefix(&mut self, h: &Handle, container: &Handle) -> Option<Vec<SStep>> {
        if h.root != container.root || h.steps.len() < container.steps.len() {
            return None;
        }
        for (a, b) in h.steps.iter().zip(&container.steps) {
            let same = match (a, b) {
                (SStep::Field(x), SStep::Field(y)) => x == y,
                (SStep::Tuple(x), SStep::Tuple(y)) => x == y,
                (SStep::Dyn(k, x), SStep::Dyn(l, y)) => k == l && x == y,
                (SStep::Proj(x), SStep::Proj(y)) => x == y,
                (SStep::Held(_, x, _), SStep::Held(_, y, _)) => x == y,
                _ => false,
            };
            if !same {
                return None;
            }
        }
        Some(h.steps[container.steps.len()..].to_vec())
    }

    /// Two live `&mut` into one container, split where the paths diverge:
    /// an expression of type `(&mut E, &mut E)`. Paths that do not diverge
    /// name one element, which the checker's proof ruled out — a trap.
    pub fn split_pair(&mut self, root: &str, a: &[SStep], b: &[SStep]) -> String {
        if let (Some(SStep::Proj(x)), Some(SStep::Proj(y))) = (a.first(), b.first()) {
            let arg = self.proj_root(root, true);
            let (pa, pb) = (self.fresh("u"), self.fresh("w"));
            let ra = self.render_path(&format!("(*{pa})"), &a[1..], true);
            let rb = self.render_path(&format!("(*{pb})"), &b[1..], true);
            return format!("{{ let ({pa}, {pb}) = {x}.resolve_split(&{y}, {arg}).expect({:?}); (&mut {ra}, &mut {rb}) }}", self.two_handles());
        }
        if let Some(i) = a.iter().position(|s| matches!(s, SStep::Opaque(..))).filter(|i| *i == 0) {
            let SStep::Opaque(pt, code) = &a[i] else { unreachable!() };
            let (pt, code) = (pt.clone(), code.clone());
            let mut arms = Vec::new();
            for v in 0..pt.shapes.len() {
                let (pat, mut vs) = self.variant_steps(&pt, v);
                vs.extend(a[1..].iter().cloned());
                let inner = self.split_pair(root, &vs, b);
                arms.push(format!("{pat} => {inner}"));
            }
            return format!("match {code} {{ {} }}", arms.join(", "));
        }
        if matches!(b.first(), Some(SStep::Opaque(..))) {
            let SStep::Opaque(pt, code) = &b[0] else { unreachable!() };
            let (pt, code) = (pt.clone(), code.clone());
            let mut arms = Vec::new();
            for v in 0..pt.shapes.len() {
                let (pat, mut vs) = self.variant_steps(&pt, v);
                vs.extend(b[1..].iter().cloned());
                let inner = self.split_pair(root, a, &vs);
                arms.push(format!("{pat} => {inner}"));
            }
            return format!("match {code} {{ {} }}", arms.join(", "));
        }
        match (a.first(), b.first()) {
            (None, None) => format!("panic!({:?})", self.two_handles()),
            (None, _) | (_, None) => {
                self.error(messages::rs_path_nested_live_handles());
                "panic!()".to_string()
            }
            (Some(x), Some(y)) => {
                let same_static = match (x, y) {
                    (SStep::Field(p), SStep::Field(q)) => Some(p == q),
                    (SStep::Tuple(p), SStep::Tuple(q)) => Some(p == q),
                    _ => None,
                };
                match same_static {
                    Some(true) => {
                        let next = self.render_path(root, &a[..1], true);
                        self.split_pair(&next, &a[1..], &b[1..])
                    }
                    Some(false) => {
                        // Different fields: disjoint by construction.
                        let pa = self.render_path(root, a, true);
                        let pb = self.render_path(root, b, true);
                        format!("(&mut {pa}, &mut {pb})")
                    }
                    None => {
                        let (SStep::Dyn(k, cx), SStep::Dyn(_, cy)) = (x, y) else {
                            self.error(messages::rs_path_paths_differ_in_kind());
                            return "panic!()".to_string();
                        };
                        // [rs-index-trap] An array subscript's position is a
                        // `SalvoIx`; a split takes the bare positions.
                        let pos = |c: &String| if c.starts_with("crate::index::SalvoIx(") { format!("usize::from({c})") } else { c.clone() };
                        let (k, cx, cy) = (k.clone(), pos(cx), pos(cy));
                        let (u, w) = (self.fresh("u"), self.fresh("w"));
                        // [col-slice] Two runs of one container: split
                        // where they part, a trap where they overlap.
                        if k == PStep::Range {
                            self.s.needs_index = true;
                            let pa = self.render_path(&format!("(*{u})"), &a[1..], true);
                            let pb = self.render_path(&format!("(*{w})"), &b[1..], true);
                            return format!("{{ let ({u}, {w}) = crate::index::salvo_split_ranges(&mut {root}[..], {cx}, {cy}, {:?}); (&mut {pa}, &mut {pb}) }}", self.f.split_at.clone().unwrap_or_default());
                        }
                        let split = match k {
                            PStep::Slot => format!("{root}.pair_mut({cx}, {cy})"),
                            // A map's keys are never written.
                            PStep::Key => {
                                self.error(messages::rs_path_paths_differ_in_kind());
                                return "panic!()".to_string();
                            }
                            _ => {
                                self.s.needs_seq = true;
                                format!("crate::seq::salvo_pair_mut(&mut {root}[..], {cx}, {cy})")
                            }
                        };
                        let pa = self.render_path(&format!("(*{u})"), &a[1..], true);
                        let pb = self.render_path(&format!("(*{w})"), &b[1..], true);
                        let next = self.render_path(root, &a[..1], true);
                        let same = self.split_pair(&next, &a[1..], &b[1..]);
                        format!("if {cx} != {cy} {{ let ({u}, {w}) = {split}.expect(\"salvo: value is absent\"); (&mut {pa}, &mut {pb}) }} else {{ {same} }}")
                    }
                }
            }
        }
    }

    /// [proj-disjoint] The trap two writable projections that turn out to be
    /// one place stop at, with the call's location when there is one (the
    /// Kotlin backend's `salvoApart` prints the same).
    fn two_handles(&self) -> String {
        match &self.f.split_at {
            Some(at) => format!("salvo: two handles to one element at {at}"),
            None => "salvo: two handles to one element".to_string(),
        }
    }

    /// A handle local's binding, if `name` is one.
    pub fn handle_of(&self, name: &str) -> Option<HandleBinding> {
        self.f.ref_handles.get(name).cloned()
    }

    /// Binds `local` as a handle.
    pub fn bind_handle(&mut self, local: &str, b: HandleBinding) {
        self.f.kinds.insert(local.to_string(), Kind::Elem);
        self.f.ref_handles.insert(local.to_string(), b);
    }

    /// The path type declarations this module carries.
    pub fn path_enums(&self) -> String {
        let mut out = String::new();
        for pt in &self.s.path_enums {
            if pt.home.as_ref() != Some(&self.module.path) && !(pt.home.is_none() && self.s.prefix(&self.module.path) == "crate::") {
                continue;
            }
            let n = pt.enum_name.as_ref().unwrap();
            let variants: Vec<String> = pt
                .shapes
                .iter()
                .enumerate()
                .map(|(v, s)| {
                    let k = dyn_count(s);
                    let vn = variant_name(&pt.shapes, v);
                    if k == 0 { vn } else { format!("{vn}({})", vec!["usize"; k].join(", ")) }
                })
                .collect();
            out.push_str(&format!("\n/// [rs-path] The paths to a handle's element.\n#[derive(Clone, Copy, PartialEq, Eq, Debug)]\npub enum {n} {{ {} }}\ncrate::lent::lent_by_value!([] {n});\n", variants.join(", ")));
            // [rs-view] Erased to a view's carried path and back.
            if self.s.root_enums.contains(n) {
                let mut to = Vec::new();
                let mut from = Vec::new();
                for (v, sh) in pt.shapes.iter().enumerate() {
                    let k = dyn_count(sh);
                    let bs: Vec<String> = (0..k).map(|j| format!("__p{j}")).collect();
                    let vn = variant_name(&pt.shapes, v);
                    let pat = if k == 0 { format!("{n}::{vn}") } else { format!("{n}::{vn}({})", bs.join(", ")) };
                    let mut xs = vec![format!("{v}usize")];
                    xs.extend(bs.iter().cloned());
                    to.push(format!("{pat} => crate::seq::Root::of(&[{}])", xs.join(", ")));
                    let got: Vec<String> = (0..k).map(|j| format!("r.at({})", j + 1)).collect();
                    from.push(if k == 0 { format!("{v} => {n}::{vn}") } else { format!("{v} => {n}::{vn}({})", got.join(", ")) });
                }
                out.push_str(&format!(
                    "\nimpl {n} {{\n    pub fn __root(self) -> crate::seq::Root {{\n        match self {{ {} }}\n    }}\n    pub fn __from_root(r: crate::seq::Root) -> Self {{\n        match r.at(0) {{ {}, _ => unreachable!() }}\n    }}\n}}\n",
                    to.join(", "),
                    from.join(", ")
                ));
            }
        }
        out
    }
}

/// A locator call seen at its use: what it is a handle into, and the code that
/// answers its path.
#[derive(Clone, Debug)]
pub struct LocatorUse {
    /// Statements to run first (a nested locator's path, bound).
    pub pre: Vec<String>,
    /// The handle of the container the callee is lent.
    pub prefix: Handle,
    /// The callee's path type, relative to `prefix`.
    pub pt: PathTy,
    /// The path, or an optional one.
    pub code: String,
    pub opt: bool,
}

impl<'a, 'p> ModuleEmitter<'a, 'p> {
    /// The handle a container argument is: a place (through a handle local
    /// or not), or a nested locator, its path bound in `pre`.
    pub fn anchor_handle(&mut self, a: &salvo_core::ir::Expr, indent: usize, pre: &mut Vec<String>) -> Option<Handle> {
        use salvo_core::ir::{ExprKind, Place, Step};
        match &a.kind {
            ExprKind::DropMut { value } => self.anchor_handle(value, indent, pre),
            ExprKind::Read { place, .. } => {
                let mut extra: Vec<SStep> = Vec::new();
                for st in &place.steps {
                    extra.push(match st {
                        Step::Field(f) => SStep::Field(f.clone()),
                        Step::Tuple(i) => SStep::Tuple(*i),
                        Step::Index(e) => SStep::Dyn(PStep::Index, self.index_code(e, indent)),
                    });
                }
                match self.handle_of(&place.root.0) {
                    Some(HandleBinding::Total(h)) => {
                        let mut steps = h.steps.clone();
                        steps.extend(extra);
                        Some(Handle { root: h.root, steps })
                    }
                    Some(HandleBinding::Optional { .. }) => None,
                    // [rs-loc] A search loop's element: its position.
                    None if self.f.loc_index.contains_key(&place.root.0) => {
                        let h = self.f.loc_index[&place.root.0].clone();
                        let mut steps = h.steps.clone();
                        steps.extend(extra);
                        Some(Handle { root: h.root, steps })
                    }
                    None => {
                        let (root, _) = self.place_text(&Place { root: place.root.clone(), steps: Vec::new() }, indent);
                        Some(Handle { root, steps: extra })
                    }
                }
            }
            // `h!.field` and the like, inline: a block binding a handle and
            // reading a place under it — the handle's path, extended.
            ExprKind::Branch { arms, otherwise: None, .. }
                if arms.len() == 1
                    && matches!(arms[0].0.kind, ExprKind::Bool(true))
                    && matches!(arms[0].1.stmts.as_slice(), [salvo_core::ir::Stmt::Let { .. }])
                    && matches!(arms[0].1.value.as_deref().map(|v| &v.kind), Some(ExprKind::Read { place, .. }) if matches!(&arms[0].1.stmts[0], salvo_core::ir::Stmt::Let { local, .. } if *local == place.root)) =>
            {
                let b = &arms[0].1;
                let salvo_core::ir::Stmt::Let { value, .. } = &b.stmts[0] else { return None };
                let Some(ExprKind::Read { place, .. }) = b.value.as_deref().map(|v| &v.kind) else { return None };
                let h = self.anchor_handle(value, indent, pre)?;
                let mut steps = h.steps.clone();
                for st in &place.steps {
                    steps.push(match st {
                        Step::Field(f) => SStep::Field(f.clone()),
                        Step::Tuple(i) => SStep::Tuple(*i),
                        Step::Index(e) => SStep::Dyn(PStep::Index, self.index_code(e, indent)),
                    });
                }
                Some(Handle { root: h.root, steps })
            }
            // [rs-proj-held] A `Held` a call answers, bound for this use.
            _ if super::body::held_mixed(&a.ty) => {
                let m = self.held_locator(a, indent)?;
                pre.extend(m.pre.iter().cloned());
                let q = self.fresh("q");
                pre.push(format!("let mut {q} = {};", m.code));
                let mut steps = m.prefix.steps.clone();
                steps.push(SStep::Held(m.pt, q, Vec::new()));
                Some(Handle { root: m.prefix.root, steps })
            }
            _ => {
                let m = self.locator(a, indent)?;
                pre.extend(m.pre.iter().cloned());
                let q = self.fresh("q");
                let code = if m.opt { format!("{}.expect(\"salvo: value is absent\")", m.code) } else { m.code.clone() };
                pre.push(format!("let {q} = {code};"));
                let mut steps = m.prefix.steps.clone();
                steps.extend(self.steps_of_value(&m.pt, &q));
                Some(Handle { root: m.prefix.root, steps })
            }
        }
    }

    /// [rs-pick-handle] Renders a locator's call with its anchor argument
    /// `a` lent as `prefix`, the path `anchor_handle` bound in `pre`, when
    /// that bound a nested locator (`pre` grew past `before`): evaluated
    /// again, the nested locator's arguments' effects (`get(get(ts, idx())
    /// ?: …)`) would run twice. The binding lives for this one render.
    fn with_bound_anchor<R>(&mut self, a: &salvo_core::ir::Expr, prefix: &Handle, bound: bool, render: impl FnOnce(&mut Self) -> R) -> R {
        let mut inner = a;
        while let salvo_core::ir::ExprKind::DropMut { value } | salvo_core::ir::ExprKind::UnwrapArm { value, .. } | salvo_core::ir::ExprKind::WrapArm { value, .. } = &inner.kind {
            inner = value;
        }
        let key = inner as *const salvo_core::ir::Expr as usize;
        if !bound || matches!(inner.kind, salvo_core::ir::ExprKind::Read { .. }) {
            return render(self);
        }
        let saved = self.f.bound_anchors.insert(key, prefix.clone());
        let out = render(self);
        match saved {
            Some(h) => self.f.bound_anchors.insert(key, h),
            None => self.f.bound_anchors.remove(&key),
        };
        out
    }

    /// The locator call `e` is, when it is one: a call to a fn answering a handle
    /// (a path fn), a reader used as a handle (its locator), a lending
    /// member or callback, or `x!` of one.
    pub fn locator(&mut self, e: &salvo_core::ir::Expr, indent: usize) -> Option<LocatorUse> {
        // [rs-proj-held] A call answering a `Held` answers no position: only
        // the readers that hold one ask for it ([`Self::held_locator`]).
        if super::body::held_mixed(&e.ty) {
            self.error(messages::rs_proj_held_position());
            return None;
        }
        self.locator_any(e, indent)
    }

    /// [rs-proj-held] A call answering a writable projection owned on some
    /// path (`-> Mut P in (c | None)`): the `Held` it answers, and the
    /// container its positions are in.
    pub fn held_locator(&mut self, e: &salvo_core::ir::Expr, indent: usize) -> Option<LocatorUse> {
        if !matches!(e.kind, salvo_core::ir::ExprKind::Call { .. }) {
            return None;
        }
        self.locator_any(e, indent)
    }

    fn locator_any(&mut self, e: &salvo_core::ir::Expr, indent: usize) -> Option<LocatorUse> {
        use salvo_core::ir::{ExprKind, FnRef, PassMode, Stmt};
        // [rs-place] Taken here, so no call among the arguments reads it;
        // handed to this call's own `loc_call`, or on to the call a pick or
        // a `!` wraps.
        let path = std::mem::take(&mut self.f.placed_path);
        match &e.kind {
            // Inside a locator, a forwarded call answers its own locator's
            // path whatever its type says (a reader forwarding a reader).
            ExprKind::Call { target: FnRef::Decl(id), args, type_args, root_bindings, .. }
                if (self.lends_loc(e) || path && self.s.fn_decl(id).is_some_and(|f| self.s.is_locator(f))) && !self.s.ast_fn(id).is_some_and(|af| af.intrinsic) =>
            {
                let reps = self.s.slot_reps(id, type_args, root_bindings, &self.f.own_slots);
                let type_args: &[Ty] = reps.as_deref().unwrap_or(type_args);
                let f = self.s.fn_decl(id)?;
                let k = self.s.lend_param(f)?;
                // [rs-place] [rs-generic-proj] A `Placed` locator over a list
                // of positions: the place collapses to the stored position
                // (`Stored`), a handle into the positions' root.
                // Only where nothing but the anchor mentions the variable:
                // any other argument over it would be rendered over the
                // binding, not the position.
                let alone = |v: &str| f.params.iter().enumerate().all(|(i, p)| i == k || !super::rooted::mentions(&self.s.unalias(&p.ty), v));
                if self.s.placed_var(f).is_some_and(|v| alone(&v)) {
                    if let Some(root) = self.pos_list_arg(args.get(k)?).and_then(|l| self.f.pos_lists.get(&l).cloned()) {
                        self.f.placed_stored = true;
                        let saved = std::mem::replace(&mut self.f.pos_list_size, true);
                        let code = self.loc_call(id, f, type_args, args, indent);
                        self.f.pos_list_size = saved;
                        let pt = PathTy { shapes: vec![vec![PStep::Index]], enum_name: None, home: None, generic: None };
                        let opt = f.ret.strip_quals().has_none_arm();
                        return Some(LocatorUse { pre: Vec::new(), prefix: root, pt, code, opt });
                    }
                }
                // [rs-pos-list] Any other locator over a list of positions
                // answering a place of that list's own element (one that is
                // not `Placed`, such as one with an effect variable): the
                // index it answers is into the positions, so the
                // position stored there is the handle into their root
                // (`hurt[k]`).
                if let Some(l) = self.pos_list_arg(args.get(k)?).filter(|_| answers_own_element(self.s, f, k)) {
                    let root = self.f.pos_lists.get(&l).cloned()?;
                    let saved = std::mem::replace(&mut self.f.pos_list_size, true);
                    let at = self.loc_call(id, f, type_args, args, indent);
                    self.f.pos_list_size = saved;
                    let list = super::body::rs_local(&l);
                    let opt = f.ret.strip_quals().has_none_arm();
                    let code = if opt { format!("{at}.map(|__k_| {list}[__k_])") } else { format!("{list}[{at}]") };
                    let pt = PathTy { shapes: vec![vec![PStep::Index]], enum_name: None, home: None, generic: None };
                    return Some(LocatorUse { pre: Vec::new(), prefix: root, pt, code, opt });
                }
                let mut pre = Vec::new();
                let prefix = self.anchor_handle(args.get(k)?, indent, &mut pre)?;
                let bound = !pre.is_empty();
                let pt = if salvo_core::ir::build::refs::has_ref(&e.ty) {
                    self.handle_path_ty(&e.ty)?
                } else {
                    match self.s.path_ty(&args[k].ty, &storage(&e.ty)) {
                        Ok(p) => p,
                        Err(msg) => {
                            self.error(msg);
                            return None;
                        }
                    }
                };
                if self.key_place_shifted(f, k, &args[k].ty, &e.ty, &pt) {
                    return None;
                }
                let code = self.with_bound_anchor(&args[k], &prefix, bound, |me| {
                    me.f.placed_path = path;
                    me.loc_call(id, f, type_args, args, indent)
                });
                // Optional where the locator's declared result is: an element
                // type that is itself optional (`List<Str?>`) is not.
                let opt = f.ret.strip_quals().has_none_arm();
                Some(LocatorUse { pre, prefix, pt, code, opt })
            }
            // [rs-generic-proj] A call answering one of the positions a list
            // among its arguments holds (`heaviest(hurt, f)`): the position,
            // a handle into their root.
            ExprKind::Call { target: target @ FnRef::Decl(_), args, type_args, .. } if self.answers_free_position(e) => {
                let errors = self.s.errors.len();
                self.f.pos_ret = true;
                self.f.free_pos_ret = None;
                let code = self.call(e, target, type_args, args, indent);
                self.f.pos_ret = false;
                let prefix = match self.f.free_pos_ret.take() {
                    Some(root) => root,
                    // Refused where the call was rendered: a stand-in.
                    None if self.s.errors.len() > errors => super::paths::Handle { root: "()".to_string(), steps: Vec::new() },
                    None => {
                        self.error(messages::rs_generic_proj_shape(&self.s.ir.ref_name(match target { FnRef::Decl(id) => id, _ => unreachable!() }), "T", &e.ty.to_string(), "it answers one of its positions where no handle is bound"));
                        super::paths::Handle { root: "()".to_string(), steps: Vec::new() }
                    }
                };
                let pt = PathTy { shapes: vec![vec![PStep::Index]], enum_name: None, home: None, generic: None };
                let opt = e.ty.strip_quals().has_none_arm();
                Some(LocatorUse { pre: Vec::new(), prefix, pt, code, opt })
            }
            ExprKind::Call { target: FnRef::Decl(id), args, .. } => {
                // An intrinsic with a locator form (a list's `get`).
                let af = self.s.ast_fn(id).filter(|af| af.intrinsic)?;
                if !salvo_core::ir::build::refs::has_ref(&e.ty) && self.f.loc.is_none() {
                    return None;
                }
                let name = af.name.name.clone();
                let recv = af.params.first().and_then(|p| salvo_backend::emit_util::type_base_name(&p.ty));
                let mut pre = Vec::new();
                let prefix = self.anchor_handle(args.first()?, indent, &mut pre)?;
                let bound = !pre.is_empty();
                let mut raw: Vec<String> = self.with_bound_anchor(&args[0], &prefix, bound, |me| args.iter().map(|x| me.raw(x, indent)).collect());
                if crate::intrinsics::takes_location(&name, recv) {
                    self.s.needs_index = true;
                    raw.push(format!("{:?}", self.location(e.span)));
                }
                let code = crate::intrinsics::fn_call(&name, recv, &raw, crate::intrinsics::Spread::None, true)?;
                let pt = match self.s.path_ty(&args[0].ty, &storage(&e.ty)) {
                    Ok(p) => p,
                    Err(msg) => {
                        self.error(msg);
                        return None;
                    }
                };
                Some(LocatorUse { pre, prefix, pt, code, opt: e.ty.strip_quals().has_none_arm() })
            }
            ExprKind::Call { target: target @ FnRef::Local(l), type_args, args, .. } => {
                let ty = self.s.unalias(&self.f.tys.get(&l.0).cloned().unwrap_or(Ty::Unknown));
                if !self.s.fn_ty_lends_mut(&ty) {
                    return None;
                }
                let mut pre = Vec::new();
                let anchor = args.iter().find(|a| !super::is_copy_ty(&a.ty))?;
                let prefix = self.anchor_handle(anchor, indent, &mut pre)?;
                let bound = !pre.is_empty();
                let pt = self.handle_path_ty(&e.ty)?;
                let saved = std::mem::replace(&mut self.f.want_path, true);
                let code = self.with_bound_anchor(anchor, &prefix, bound, |me| me.call(e, target, type_args, args, indent));
                self.f.want_path = saved;
                let opt = match ty.strip_quals() {
                    Ty::Fn { ret, .. } => ret.strip_quals().has_none_arm(),
                    Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => e.ty.strip_quals().has_none_arm(),
                    _ => e.ty.strip_quals().has_none_arm(),
                };
                Some(LocatorUse { pre, prefix, pt, code, opt })
            }
            ExprKind::MemberCall { instance, member, args, .. } => {
                let m = self.member_decl(member)?;
                let iface = self.s.interface_by_id(&member.interface)?;
                if !self.s.member_lends_mut(iface, m) {
                    return None;
                }
                let k = self.s.member_lend_param(m)?;
                let mut pre = Vec::new();
                let prefix = self.anchor_handle(args.get(k)?, indent, &mut pre)?;
                let bound = !pre.is_empty();
                let pt = self.handle_path_ty(&e.ty)?;
                let inst = self.raw(instance, indent);
                let mut ps = self.s.unalias_params(&m.params);
                ps[k].mode = PassMode::Lent;
                let a = self.with_bound_anchor(&args[k], &prefix, bound, |me| me.args(&ps, args, super::decls::FnPos::DynParam, indent));
                let code = format!("{inst}.{}({})", member_ident(&m.emitted_name), a.join(", "));
                let opt = m.ret.strip_quals().has_none_arm();
                Some(LocatorUse { pre, prefix, pt, code, opt })
            }
            // `x ?: unreachable!()`: the path, or the trap. The pick binds its
            // subject, tests the kept arms and traps on the last
            // [assert-op] (until 2026-10-20 a postfix `!`, a switch on the
            // bound subject with a trapping `None` arm).
            ExprKind::Branch { arms, otherwise: None, .. } if arms.len() == 1 && matches!(arms[0].0.kind, ExprKind::Bool(true)) => {
                let b = &arms[0].1;
                let [Stmt::Let { local, value, .. }] = b.stmts.as_slice() else { return None };
                let v = b.value.as_ref()?;
                let trap_at = |blk: &salvo_core::ir::Block| -> Option<String> {
                    let from_stmt = blk.stmts.iter().find_map(|s| match s {
                        Stmt::Expr(salvo_core::ir::Expr { kind: ExprKind::Unreachable { at, .. }, .. }) => Some(at.clone()),
                        _ => None,
                    });
                    match blk.value.as_deref().map(|x| &x.kind) {
                        Some(ExprKind::Unreachable { at, .. }) => Some(at.clone()),
                        _ => from_stmt,
                    }
                };
                // The arm that found the element, and the one that did not.
                let (hit, miss) = match &v.kind {
                    ExprKind::Branch { arms: picks, otherwise: Some(other), .. } if picks.len() == 1 => {
                        let ExprKind::Test { subject, .. } = &picks[0].0.kind else { return None };
                        if super::body::bare(subject) != Some(local) {
                            return None;
                        }
                        (&picks[0].1, other)
                    }
                    ExprKind::Switch { subject, arms: sarms, .. } => {
                        if super::body::bare(subject) != Some(local) {
                            return None;
                        }
                        let [h, m] = sarms.as_slice() else {
                            let at = sarms.iter().find_map(|a| trap_at(&a.body))?;
                            self.f.placed_path = path;
                            let mut m = self.locator(value, indent)?;
                            if m.opt {
                                m.code = format!("{}.expect(\"salvo: value is absent at {at}\")", m.code);
                                m.opt = false;
                            }
                            return Some(m);
                        };
                        if trap_at(&h.body).is_some() {
                            (&m.body, &h.body)
                        } else {
                            (&h.body, &m.body)
                        }
                    }
                    _ => return None,
                };
                // The found arm must keep every present arm of the subject:
                // the path answers any element there is, so a block that
                // keeps only some (`if x is A { x } else { return 0 }` over
                // `A | B` elements) is not this pick.
                let keeps_all = |blk: &salvo_core::ir::Block| -> bool {
                    let [Stmt::Narrow { local: nar, ty, from, from_ty, .. }] = blk.stmts.as_slice() else { return false };
                    let arms = |t: &Ty| salvo_core::types::spread_union_quals(t).value_arms().len();
                    blk.value.as_ref().and_then(|v| super::body::bare(v)) == Some(nar)
                        && from.root == *local
                        && from.steps.is_empty()
                        && !ty.strip_quals().has_none_arm()
                        && arms(ty) == arms(from_ty)
                };
                if let Some(at) = trap_at(miss) {
                    if !keeps_all(hit) {
                        return None;
                    }
                    self.f.placed_path = path;
                    let mut m = self.locator(value, indent)?;
                    if m.opt {
                        m.code = format!("{}.expect(\"salvo: value is absent at {at}\")", m.code);
                        m.opt = false;
                    }
                    return Some(m);
                }
                // [rs-pick-handle] `x ?: return …` (or `continue`, `break`,
                // `throw`): the path, or the escape. Only where the found arm
                // is the element itself, not a union holding it.
                if !keeps_all(hit) || !super::body::block_diverges(miss) {
                    return None;
                }
                self.f.placed_path = path;
                let mut m = self.locator(value, indent)?;
                if !m.opt {
                    return None;
                }
                let opt = self.fresh("h");
                let x = self.fresh("l");
                let pt_text = self.path_rust(&m.pt);
                m.pre.push(format!("let {opt}: Option<{pt_text}> = {};", m.code));
                let escape = self.block(miss, None, indent);
                // A one-statement escape stays on the binding's line (an
                // emitted line carries no `//` comment, so joining is safe).
                let lines: Vec<&str> = escape.lines().map(str::trim).collect();
                let escape = if lines.len() <= 3 { lines.join(" ") } else { escape };
                m.code = format!("match {opt} {{ Some({x}) => {x}, None => {escape} }}");
                m.opt = false;
                Some(m)
            }
            ExprKind::Present { value } => {
                self.f.placed_path = path;
                let mut m = self.locator(value, indent)?;
                if m.opt {
                    m.code = format!("{}.expect(\"salvo: value is absent\")", m.code);
                    m.opt = false;
                }
                Some(m)
            }
            _ => None,
        }
    }

    /// A locator's result used as a value: its element borrowed (or the
    /// optional of it), the path walked once. `&mut` exactly where the
    /// element carries `Mut`, the only projection that may be written
    /// through; any other is read, and its root may be a shared borrow.
    pub fn materialize(&mut self, m: LocatorUse, ty: &Ty) -> String {
        let mutable = super::elem_mut(ty);
        self.materialize_as(m, ty, mutable)
    }

    /// [col-slice] A projection borrowed for reading only, whatever its
    /// permission: what a test over two writable ones takes, so both may
    /// be borrowed at once.
    pub fn borrow_shared(&mut self, e: &salvo_core::ir::Expr, indent: usize) -> String {
        use salvo_core::ir::ExprKind;
        if let ExprKind::DropMut { value } = &e.kind {
            return self.borrow_shared(value, indent);
        }
        if let ExprKind::Read { place, .. } = &e.kind {
            if place.steps.is_empty() {
                if let Some(HandleBinding::Total(h)) = self.handle_of(&place.root.0) {
                    let p = self.render_path(&h.root, &h.steps, false);
                    return format!("&{p}");
                }
            }
        }
        if let Some(m) = self.locator(e, indent) {
            return self.materialize_as(m, &e.ty, false);
        }
        self.borrow(e, indent)
    }

    pub(crate) fn materialize_as(&mut self, m: LocatorUse, ty: &Ty, mutable: bool) -> String {
        // [copy-scalar-free] A projection of a Copy scalar is the number:
        // read out, never borrowed.
        let arms = salvo_core::types::spread_union_quals(ty);
        let scalar = !mutable && !arms.value_arms().is_empty() && arms.value_arms().iter().all(|a| super::is_copy_ty(a));
        let x = self.fresh("l");
        let mut steps = m.prefix.steps.clone();
        steps.extend(self.steps_of_value(&m.pt, &x));
        let place = self.render_path(&m.prefix.root, &steps, mutable);
        let r = if mutable { "&mut " } else if scalar { "" } else { "&" };
        let pre = if m.pre.is_empty() { String::new() } else { format!("{} ", m.pre.join(" ")) };
        let read = format!("{r}{place}");
        if m.opt {
            format!("{{ {pre}match {} {{ Some({x}) => Some({read}), None => None }} }}", m.code)
        } else {
            format!("{{ {pre}let {x} = {}; {read} }}", m.code)
        }
    }
}

impl<'a, 'p> ModuleEmitter<'a, 'p> {
    /// The container a `Proj` method takes: a reference local as itself (a
    /// `&mut C` parameter reborrows), anything else borrowed.
    pub fn proj_root(&self, root: &str, mutable: bool) -> String {
        let is_ref = matches!(self.f.kinds.get(root), Some(Kind::Ref | Kind::RefMut));
        if is_ref {
            if mutable { format!("&mut *{root}") } else { format!("&*{root}") }
        } else if mutable {
            format!("&mut {root}")
        } else {
            format!("&{root}")
        }
    }

    /// [rs-path] The path type parameters a fn's handles into generic
    /// containers need, in a stable order: one per (container, element).
    pub fn generic_path_pairs(f: &salvo_core::ir::FnDecl) -> Vec<(Ty, Ty)> {
        let mut pairs: Vec<(Ty, Ty)> = Vec::new();
        for p in &f.params {
            collect_handles(&p.ty, &mut pairs);
        }
        collect_handles(&f.ret, &mut pairs);
        let mut out: Vec<(Ty, Ty)> = Vec::new();
        for (c, e) in pairs {
            if matches!(storage(&c), Ty::Var(_)) && !out.iter().any(|(x, y)| path_key(x, y) == path_key(&c, &e)) {
                out.push((c, e));
            }
        }
        out
    }

    /// [rs-path] The `Proj` impls of the program's concrete handle types,
    /// declared once, in the root module: what a fn generic over the
    /// container calls.
    pub fn proj_impls(&mut self) -> String {
        if self.s.prefix(&self.module.path) != "crate::" || self.s.path_pairs.is_empty() || !self.s.needs_proj {
            return String::new();
        }
        let pairs = self.s.path_pairs.clone();
        let mut out = String::new();
        let mut seen = std::collections::HashSet::new();
        for (c, e, pt) in pairs {
            let ct = self.ty(&c);
            // [col-slice] A run's element is the unsized slice, `[T]`.
            let et = match (&e, pt.shapes.as_slice()) {
                (Ty::Array(x), [s]) if matches!(s.last(), Some(PStep::Range)) => format!("[{}]", self.ty(x)),
                _ => self.ty(&e),
            };
            let pr = self.path_rust(&pt);
            // The runtime has a list's and an array's index for every
            // element type.
            if pr == "usize" && (ct == format!("Vec<{et}>") || ct == format!("crate::lent::SalvoArray<{et}>")) {
                continue;
            }
            if !seen.insert((ct.clone(), et.clone(), pr.clone())) {
                continue;
            }
            let steps = self.steps_of_value(&pt, "(*self)");
            let resolve = self.render_path("c", &steps, true);
            let resolve_ref = self.render_path("c", &steps, false);
            let other = self.steps_of_value(&pt, "(*other)");
            let pair = self.split_pair("c", &steps, &other);
            out.push_str(&format!(
                "\nimpl crate::seq::Proj<{ct}, {et}> for {pr} {{\n    fn elem<'a>(&'a self, c: &'a {ct}) -> &'a {et} {{ &{resolve_ref} }}\n}}\nimpl crate::seq::ProjMut<{ct}, {et}> for {pr} {{\n    fn elem_mut<'a>(&'a mut self, c: &'a mut {ct}) -> &'a mut {et} {{ &mut {resolve} }}\n}}\nimpl crate::seq::Path<{ct}, {et}> for {pr} {{\n    fn resolve<'a>(&self, c: &'a mut {ct}) -> &'a mut {et} {{ &mut {resolve} }}\n    fn resolve_ref<'a>(&self, c: &'a {ct}) -> &'a {et} {{ &{resolve_ref} }}\n    fn resolve_split<'a>(&self, other: &Self, c: &'a mut {ct}) -> Option<(&'a mut {et}, &'a mut {et})> {{ if self == other {{ return None; }} Some({pair}) }}\n}}\n"
            ));
        }
        out
    }
}
