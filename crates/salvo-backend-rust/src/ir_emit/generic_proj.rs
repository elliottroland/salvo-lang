//! [rs-generic-proj] The calls whose type variables bind a projection or a
//! type with roots where the callee writes no slot over them. The checker
//! accepts them (a type variable binds any type), and Kotlin runs them.
//! `Shared::keeps_fn_over_call` refuses the callees that may keep a fn
//! value over such a binding (the Rust rendering record §7 clauses 1 and 2);
//! `Shared::generic_proj_vars` finds the rest, and `ModuleEmitter::
//! free_plan` renders a Salvo fn's call where each such variable is the
//! position or what the caller holds, with each fn value over a position
//! built at the call over it (`free_callbacks`, §2.1, §3, §7 clause 3);
//! a shape with no rendering yet is refused under `shape`.
//!
//! Computed from the IR alone: the call's type arguments, the callee's
//! parameter types, implicit parameters and result, the slots the callee's
//! signature writes over its variables (`ir::sig::slot_over`) and the
//! enclosing fn's (a slotted body's own `T` may be a projection), and the
//! structs' roots.

use std::collections::HashSet;

use salvo_core::ir::sig::{self, Sig};
use salvo_core::ir::{Param, TypeParam};
use salvo_core::Ty;

use salvo_core::ir::{Expr, ExprKind, FnDecl, FnKind, PassMode};

use super::decls::fn_ty_param_mode;
use super::paths::Handle;
use super::{ModuleEmitter, Shared};

/// What a callee shows the predicate: its type parameters, its parameters
/// (effect instances dropped), how many trailing ones are implicit, its
/// result, and its signature with its slots.
pub(crate) struct CalleeSig<'a> {
    pub type_params: &'a [TypeParam],
    pub params: &'a [Param],
    pub implicit_params: usize,
    pub ret: &'a Ty,
    pub slotted: Sig<'a>,
    /// [rs-slot-root] The type variables a struct's handed root sits over
    /// (`Slotted::handed_vars`): slotted as much as a `T in ?r` is.
    pub handed: Vec<String>,
}

impl<'p> Shared<'p> {
    /// [rs-generic-proj] Every one of the callee's type variables, with its
    /// binding, that this call binds to what a generic body may hold over
    /// the caller's places: a projection (or a value holding one) the callee
    /// holds, or a type with roots, at a variable no slot is written over
    /// (in order). `own_proj` is the enclosing fn's slotted type variables.
    pub(crate) fn generic_proj_vars(&self, f: &CalleeSig<'_>, type_args: &[Ty], own_proj: &HashSet<String>) -> Vec<(String, Ty)> {
        let mut out = Vec::new();
        if type_args.len() != f.type_params.len() {
            return out;
        }
        let implicit_from = f.params.len().saturating_sub(f.implicit_params);
        let bare = |t: &Ty, v: &str| matches!(t.strip_quals(), Ty::Var(n) if n == v);
        // As the checker read the written signature: a value parameter and
        // the result mention `T` outside fn types, an implicit inside its
        // own fn type too; the variadic tail mentions nothing.
        let held = |v: &str| {
            let lent = f.params[..implicit_from].iter().any(|p| !p.variadic && bare(&p.ty, v));
            f.params.iter().enumerate().filter(|(_, p)| !p.variadic).any(|(i, p)| {
                if i >= implicit_from { !lent && implicit_mentions(&p.ty, v) } else { !bare(&p.ty, v) && mentions(&p.ty, v) }
            }) || mentions(f.ret, v)
        };
        for (tp, ty) in f.type_params.iter().zip(type_args) {
            if tp.effect || ty.is_unknown() || sig::slot_over(f.slotted, &tp.name) || f.handed.contains(&tp.name) {
                continue;
            }
            let refused = if held(&tp.name) { self.is_or_holds_projection(ty, own_proj) } else { self.declares_roots(ty) };
            if refused {
                out.push((tp.name.clone(), ty.clone()));
            }
        }
        out
    }

    /// [rs-generic-proj] The first of the callee's variables no slot
    /// touches, bound to a projection (or a value holding one) or a type
    /// with roots, that `keeps_fn_over` refuses: the variable, its binding
    /// and why. Every such variable counts, held or bare (`later<T>(x: T,
    /// ?to_str) -> () -> Str => !x`).
    pub(crate) fn keeps_fn_over_call(&self, f: &CalleeSig<'_>, type_args: &[Ty], own_proj: &HashSet<String>) -> Option<(String, Ty, &'static str)> {
        if type_args.len() != f.type_params.len() {
            return None;
        }
        f.type_params.iter().zip(type_args).find_map(|(tp, ty)| {
            if tp.effect || ty.is_unknown() || sig::slot_over(f.slotted, &tp.name) || f.handed.contains(&tp.name) || !(self.is_or_holds_projection(ty, own_proj) || self.declares_roots(ty)) {
                return None;
            }
            let read_only = !holds_mut_proj(ty) && !self.declares_roots(ty);
            self.keeps_fn_over(f, &tp.name, read_only).map(|why| (tp.name.clone(), ty.clone(), why))
        })
    }

    /// [rs-generic-proj] §7's clauses 1 and 2 (the Rust rendering record), read
    /// from the callee's signature for its variable `v`: why a call binding
    /// `v` to a projection or a type with roots is refused (`shape`), if it
    /// is. Struct types are expanded to their fields; fn binders, implicit
    /// parameters and groups count as fn types, a qualifier claim's binders
    /// do not.
    fn keeps_fn_over(&self, f: &CalleeSig<'_>, v: &str, read_only: bool) -> Option<&'static str> {
        let implicit_from = f.params.len().saturating_sub(f.implicit_params);
        let over = if read_only { FnSearch::OverFns(v) } else { FnSearch::Over(v) };
        // 1. A kept fn value over `v`.
        let mut kept = self.holds_fn(f.ret, over, &mut Vec::new());
        let mut consumed_v = false;
        let mut writable_fn = self.holds_fn(f.ret, FnSearch::Any, &mut Vec::new());
        for (i, p) in f.params.iter().enumerate() {
            let t = self.unalias(&p.ty);
            let implicit = i >= implicit_from;
            let kept_here = matches!(p.mode, PassMode::Moved | PassMode::LentMut);
            if implicit {
                // An implicit is a fn value (a group, its members).
                if kept_here && implicit_mentions(&t, v) {
                    kept = true;
                }
                continue;
            }
            if kept_here && self.holds_fn(&t, over, &mut Vec::new()) {
                kept = true;
            }
            if p.mode == PassMode::LentMut && self.holds_fn(&t, FnSearch::Any, &mut Vec::new()) {
                writable_fn = true;
            }
            if p.mode == PassMode::Moved && !matches!(t.strip_quals(), Ty::Fn { .. }) && mentions(&t, v) {
                consumed_v = true;
            }
        }
        if kept {
            return Some("the callee may keep a fn value over it past the call");
        }
        // 2. A closure over what the call consumed.
        if writable_fn && consumed_v {
            return Some("the callee may keep a closure over an argument it consumes past the call");
        }
        None
    }

    /// Whether a fn type `what` looks for occurs in `t`, struct fields
    /// expanded (`seen` guards a cycle by struct name).
    fn holds_fn(&self, t: &Ty, what: FnSearch<'_>, seen: &mut Vec<String>) -> bool {
        match t {
            Ty::Fn { .. } => match what {
                FnSearch::Any => true,
                FnSearch::Over(v) | FnSearch::OverFns(v) => super::rooted::mentions(t, v),
            },
            // A claim's binders (`Sorted<T>(?cmp)`) are not held.
            Ty::Qualified { base, .. } => self.holds_fn(base, what, seen),
            Ty::Inst { view, .. } => self.holds_fn(view, what, seen),
            Ty::Union(xs) | Ty::Tuple(xs) => xs.iter().any(|x| self.holds_fn(x, what, seen)),
            Ty::Array(e) => self.holds_fn(e, what, seen),
            Ty::Named { name, args, .. } => {
                // A fn binder (`Set<T>(?hash, ?eq)`) is a fn value over the
                // type arguments beside it.
                if args.iter().any(|a| matches!(a, Ty::FnName(_))) {
                    let hit = match what {
                        FnSearch::Any => true,
                        FnSearch::Over(v) => args.iter().any(|a| super::rooted::mentions(a, v)),
                        FnSearch::OverFns(_) => false,
                    };
                    if hit {
                        return true;
                    }
                }
                if args.iter().any(|a| self.holds_fn(a, what, seen)) {
                    return true;
                }
                if seen.contains(name) {
                    return false;
                }
                let Some(d) = self.struct_decl(name) else { return false };
                seen.push(name.clone());
                let subst: std::collections::HashMap<String, Ty> = d.type_params.iter().map(|tp| tp.name.clone()).zip(args.iter().cloned()).collect();
                let hit = d.fields.iter().any(|fd| self.holds_fn(&super::decls::subst_ty(&fd.ty, &subst), what, seen));
                seen.pop();
                hit
            }
            _ => false,
        }
    }
}

/// What `Shared::holds_fn` looks for: any fn type, or one mentioning a
/// type variable.
#[derive(Clone, Copy)]
enum FnSearch<'v> {
    Any,
    Over(&'v str),
    /// As `Over`, a container's fn binders aside: they are fills of named
    /// fns, capturing nothing, so over a read-only borrow they keep no root.
    OverFns(&'v str),
}

impl<'p> Shared<'p> {
    /// Whether `ty` is a struct type declaring roots.
    pub(crate) fn declares_roots(&self, ty: &Ty) -> bool {
        let Ty::Named { name, roots, .. } = ty.strip_quals() else { return false };
        !roots.is_empty() || self.struct_decl(name).is_some_and(|d| d.fields.iter().any(|f| !sig::field_root_slots(d, f).is_empty()))
    }

    /// Whether `ty` is, or holds, a projection: a `proj`/`ref` qualifier
    /// anywhere outside a fn type (a fn value holds none by its type here), a view struct (one declaring roots, or
    /// with a field holding a projection, however deep), or a slotted type
    /// variable of the enclosing fn.
    fn is_or_holds_projection(&self, ty: &Ty, own_proj: &HashSet<String>) -> bool {
        self.holds_projection_in(ty, own_proj, &mut Vec::new())
    }

    fn holds_projection_in(&self, ty: &Ty, own_proj: &HashSet<String>, seen: &mut Vec<String>) -> bool {
        match ty {
            Ty::Var(v) | Ty::RootedVar { name: v, .. } => own_proj.contains(v),
            Ty::Qualified { quals, base } => quals.iter().any(|q| salvo_core::types::is_proj_name(&q.name)) || self.holds_projection_in(base, own_proj, seen),
            Ty::Named { name, roots, args } => {
                if !roots.is_empty() || args.iter().any(|a| self.holds_projection_in(a, own_proj, seen)) {
                    return true;
                }
                if args.is_empty() && own_proj.contains(name) {
                    return true;
                }
                if seen.contains(name) {
                    return false;
                }
                seen.push(name.clone());
                let Some(d) = self.struct_decl(name) else { return false };
                d.fields.iter().any(|f| !sig::field_root_slots(d, f).is_empty() || self.holds_projection_in(&f.ty, &HashSet::new(), seen))
            }
            Ty::Inst { view, .. } => self.holds_projection_in(view, own_proj, seen),
            Ty::Union(arms) | Ty::Tuple(arms) => arms.iter().any(|a| self.holds_projection_in(a, own_proj, seen)),
            Ty::Array(e) => self.holds_projection_in(e, own_proj, seen),
            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) => false,
            _ => false,
        }
    }
}

/// Whether `t` is the bare variable `v`, or optional over it (`T?`).
pub(crate) fn bare_or_optional(t: &Ty, v: &str) -> bool {
    let t = t.strip_quals();
    bare_plain(t, v) || (t.has_none_arm() && bare_plain(&t.without_none(), v))
}

/// Whether `t` mentions the type variable `v` outside fn types.
fn mentions(t: &Ty, v: &str) -> bool {
    match t {
        Ty::Var(n) | Ty::RootedVar { name: n, .. } => n == v,
        Ty::Named { name, args, .. } => (name == v && args.is_empty()) || args.iter().any(|a| mentions(a, v)),
        Ty::Qualified { quals, base } => mentions(base, v) || quals.iter().any(|q| q.args.iter().any(|a| mentions(a, v))),
        Ty::Inst { view, .. } => mentions(view, v),
        Ty::Union(xs) | Ty::Tuple(xs) => xs.iter().any(|x| mentions(x, v)),
        Ty::Array(e) => mentions(e, v),
        _ => false,
    }
}

/// An implicit's type mentions `v` in its own fn type's parameters and
/// result too (`?to_str: (x: T) -> Str`, a group's `?Next<It, T>`).
fn implicit_mentions(t: &Ty, v: &str) -> bool {
    match t.strip_quals() {
        Ty::Fn { params, ret, .. } => params.iter().any(|p| implicit_mentions(p, v)) || implicit_mentions(ret, v),
        _ => mentions(t, v),
    }
}

/// [rs-generic-proj] A free variable a call holds as positions
/// (the Rust rendering record §2.1): its type parameter, the container its
/// positions index, and the element they resolve to there.
#[derive(Clone, Debug)]
pub struct FreePos {
    pub var: String,
    pub ti: usize,
    pub root: Handle,
    pub elem: Ty,
}

/// [rs-generic-proj] How a call-site callback over a position is built
/// (the Rust rendering record §3.1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CbKind {
    /// A lambda, rendered over the position: its parameter is a handle.
    Lambda,
    /// A fn by name, a local or an implicit fill, wrapped where it is.
    Wrap,
    /// A fn value computed by an expression: evaluated in its place in
    /// the argument order, and wrapped.
    Computed,
}

/// [rs-generic-proj] A fn value argument over a position variable.
#[derive(Clone, Debug)]
pub struct FreeCb {
    pub idx: usize,
    pub kind: CbKind,
}

/// [rs-generic-proj] How a call binding free variables to positions is
/// rendered: the variables, the arguments passed as the position of the
/// handle they are (`&h`), the lists of positions passed as they are, and
/// the callbacks.
#[derive(Clone, Debug, Default)]
pub struct FreePlan {
    pub pos: Vec<FreePos>,
    pub handles: Vec<(usize, String)>,
    pub lists: Vec<usize>,
    pub cbs: Vec<FreeCb>,
    /// Projection arguments at a bare lent variable held as a borrow
    /// (`&X`): lent one deeper, as the representation (`&&X`).
    pub deeper: Vec<usize>,
    /// Arguments at a written top-level slot, passed as their positions by
    /// `top_slot_args`.
    pub at_slots: Vec<usize>,
    /// [rs-iter-place] The `?Next` fills stepping a walk over a list of
    /// positions: each answers the position its step answers, copied out.
    pub fills: Vec<usize>,
    /// The walks those fills step: they hold positions and borrow only
    /// the list of them, never the positions' root.
    pub walks: Vec<usize>,
    /// Arguments reading a scalar of a root a callback writes: evaluated
    /// into an owned copy before the closures are built, as Salvo evaluates
    /// arguments left to right.
    pub copied: Vec<usize>,
    /// The root of the position the call answers as its bare result
    /// (`T`, `T?`), where the caller asked for one (`FnState::pos_ret`).
    pub ret_pos: Option<Handle>,
}

/// [rs-iter-place] How the walk a step fill steps holds its elements.
enum FillWalk {
    /// Over a list of positions (`iter(hurt)`): positions into that root.
    Positions(Handle),
    /// Over a list of its own elements, held as their borrows.
    Borrows,
    /// A walk of positions whose root is not known here (a temporary).
    Unknown,
}

/// [rs-generic-proj] Why a call binding a free variable to a projection
/// is refused.
#[derive(Clone, Debug)]
pub enum FreeRefusal {
    /// A shape the position rendering does not cover (the variable, its
    /// binding, and the shape).
    Shape(String, Ty, &'static str),
    /// A borrow beside positions (the variable).
    TwoReps(String),
    /// [rs-canbe-proj] A walk of positions made where no walk call copies
    /// each position out (the callee).
    Held(String),
}

/// [rs-generic-proj] Why a call's fn values over positions are refused.
#[derive(Clone, Debug)]
pub enum CbRefusal {
    /// §7 clause 3: a fn value capturing the root (named) beside another
    /// use of it.
    Captures(String),
    /// A fn-typed parameter shape the call-site callbacks do not cover.
    Shape(&'static str),
}

/// A lent list parameter holding `v` as its element (`List<T>`,
/// `Mut List<Mut T>`).
fn list_of(t: &Ty, v: &str) -> bool {
    matches!(t.strip_quals(), Ty::Named { name, args, .. } if name == "List" && args.len() == 1 && !args[0].is_proj() && super::rooted::is_bare_var(&args[0], v))
}

/// A list of places of `v` (`List<T in xs>`): over positions, a list of
/// borrows of them, which the caller copies flat.
fn list_of_places(t: &Ty, v: &str) -> bool {
    matches!(t.strip_quals(), Ty::Named { name, args, .. } if name == "List" && args.len() == 1 && args[0].is_proj() && !args[0].has_none_arm() && super::rooted::is_bare_var(&args[0], v))
}

/// A list of `v` or of its places, as a result over a variable held as
/// positions is a list of the positions.
pub(crate) fn list_over(t: &Ty, v: &str) -> bool {
    list_of(t, v) || list_of_places(t, v)
}

/// The bare variable `v` (`T`, `Mut T`), no projection or option.
pub(crate) fn bare_plain(t: &Ty, v: &str) -> bool {
    !t.is_proj() && !t.has_none_arm() && super::rooted::is_bare_var(t, v)
}

/// Whether `t` writes through `v`: `Mut T`, `T` under a `Mut` element, or a
/// fn type's `(x: Mut T)`.
fn writes_var(t: &Ty, v: &str) -> bool {
    match t {
        Ty::Qualified { quals, base } => (quals.iter().any(|q| q.name == "Mut") && super::rooted::is_bare_var(base, v)) || writes_var(base, v),
        Ty::Inst { view, .. } => writes_var(view, v),
        Ty::Named { args, .. } | Ty::Union(args) | Ty::Tuple(args) => args.iter().any(|a| writes_var(a, v)),
        Ty::Array(e) => writes_var(e, v),
        Ty::Fn { params, .. } => params.iter().any(|p| writes_var(p, v)),
        _ => false,
    }
}

/// Whether a fn type mentioning `v` occurs in `t` (a kept callback).
fn holds_fn_over(t: &Ty, v: &str) -> bool {
    match t {
        Ty::Fn { .. } => super::rooted::mentions(t, v),
        Ty::Qualified { base, .. } => holds_fn_over(base, v),
        Ty::Inst { view, .. } => holds_fn_over(view, v),
        Ty::Named { args, .. } | Ty::Union(args) | Ty::Tuple(args) => args.iter().any(|a| holds_fn_over(a, v)),
        Ty::Array(e) => holds_fn_over(e, v),
        _ => false,
    }
}

/// Whether a struct type's type arguments write `Mut` anywhere (an iterator
/// over writable elements, `ListIter<Mut Player>(squad)`).
fn writable_args(t: &Ty) -> bool {
    fn has_mut(t: &Ty) -> bool {
        match t {
            Ty::Qualified { quals, base } => quals.iter().any(|q| q.name == "Mut") || has_mut(base),
            Ty::Inst { view, .. } => has_mut(view),
            Ty::Named { args, .. } | Ty::Union(args) | Ty::Tuple(args) => args.iter().any(has_mut),
            Ty::Array(e) => has_mut(e),
            _ => false,
        }
    }
    matches!(t.strip_quals(), Ty::Named { args, .. } if args.iter().any(has_mut))
}

/// Whether `t` holds a writable projection outside fn types.
pub(crate) fn holds_mut_proj(t: &Ty) -> bool {
    match t {
        Ty::Qualified { quals, base } => (quals.iter().any(|q| salvo_core::types::is_proj_name(&q.name)) && quals.iter().any(|q| q.name == "Mut")) || holds_mut_proj(base),
        Ty::Inst { view, .. } => holds_mut_proj(view),
        Ty::Named { args, .. } | Ty::Union(args) | Ty::Tuple(args) => args.iter().any(holds_mut_proj),
        Ty::Array(e) => holds_mut_proj(e),
        _ => false,
    }
}

/// A binding the position rendering takes: a projection (`proj`/`ref`,
/// with or without `Mut`) of a struct or other non-scalar named type.
fn simple_proj(b: &Ty) -> bool {
    let Ty::Qualified { quals, base } = b else { return false };
    quals.iter().any(|q| salvo_core::types::is_proj_name(&q.name)) && quals.iter().all(|q| salvo_core::types::is_proj_name(&q.name) || q.name == "Mut") && matches!(base.as_ref(), Ty::Named { .. }) && !super::is_copy_ty(base)
}

/// The element a projection binding resolves to: the binding without its
/// projection qualifiers (`Mut Player in squad` is `Mut Player`).
pub(crate) fn elem_of(b: &Ty) -> Ty {
    let Ty::Qualified { quals, base } = b else { return b.clone() };
    let qs: Vec<salvo_core::types::Qual> = quals.iter().filter(|q| !salvo_core::types::is_proj_name(&q.name)).cloned().collect();
    if qs.is_empty() { base.as_ref().clone() } else { Ty::Qualified { quals: qs, base: base.clone() } }
}

/// The locals (Rust names) the projection links in `t` name.
fn collect_link_roots(t: &Ty, out: &mut Vec<String>) {
    match t {
        Ty::Qualified { quals, base } => {
            for q in quals {
                for l in &q.links {
                    if let Ty::Link(rs) = l {
                        for r in rs {
                            if let Ty::ValueRef { path, .. } = r {
                                out.push(super::body::rs_local(path.split('.').next().unwrap_or(path)));
                            }
                        }
                    }
                }
            }
            collect_link_roots(base, out);
        }
        Ty::Named { args, roots, .. } => {
            args.iter().chain(roots).for_each(|a| collect_link_roots(a, out));
        }
        Ty::Link(rs) => {
            for r in rs {
                if let Ty::ValueRef { path, .. } = r {
                    out.push(super::body::rs_local(path.split('.').next().unwrap_or(path)));
                }
            }
        }
        Ty::Inst { view, .. } => collect_link_roots(view, out),
        Ty::Union(args) | Ty::Tuple(args) => args.iter().for_each(|a| collect_link_roots(a, out)),
        Ty::Array(e) => collect_link_roots(e, out),
        _ => {}
    }
}

/// Whether `body` uses the local `local` (reads it, or assigns it).
pub(crate) fn block_uses(body: &salvo_core::ir::Block, local: &str) -> bool {
    let hit = std::cell::Cell::new(false);
    super::body::walk_block(
        body,
        &mut |st| match st {
            salvo_core::ir::Stmt::Assign { place, .. } | salvo_core::ir::Stmt::Alias { place, .. } | salvo_core::ir::Stmt::Narrow { from: place, .. } | salvo_core::ir::Stmt::Unpack { from: place, .. } if place.root.0 == local => hit.set(true),
            _ => {}
        },
        &mut |x| {
            if let ExprKind::Read { place, .. } = &x.through_arm().kind {
                if place.root.0 == local {
                    hit.set(true);
                }
            }
        },
    );
    hit.get()
}

/// Whether `e` mentions the local whose Rust name is `root`.
fn expr_mentions(e: &Expr, root: &str) -> bool {
    let e = e.through_arm();
    let mut hit = false;
    super::body::walk_expr(e, &mut |_| {}, &mut |x| match &x.kind {
        ExprKind::Read { place, .. } if super::body::rs_local(&place.root.0) == root => hit = true,
        ExprKind::FnValue(salvo_core::ir::FnRef::Local(l)) if super::body::rs_local(&l.0) == root => hit = true,
        _ => {}
    });
    hit
}

impl<'a, 'p> ModuleEmitter<'a, 'p> {
    /// [rs-generic-proj] Whether `e` calls a fn (a Salvo fn or a platform
    /// fn, no locator) answering a bare variable (`T`, `T?`) a list of
    /// positions among the arguments binds (`heaviest(hurt, f)`): it
    /// answers one of those positions, which `locator` binds as a handle
    /// into their root.
    pub(crate) fn answers_free_position(&self, e: &Expr) -> bool {
        let e = e.through_arm();
        let ExprKind::Call { target: salvo_core::ir::FnRef::Decl(id), args, .. } = &e.kind else { return false };
        if self.s.ast_fn(id).is_none_or(|af| af.intrinsic) {
            return false;
        }
        let Some(f) = self.s.fn_decl(id) else { return false };
        if self.s.is_locator(f) {
            return false;
        }
        f.type_params.iter().any(|tp| {
            bare_or_optional(&f.ret, &tp.name)
                && f.params.iter().zip(args).skip(f.effect_params).any(|(p, a)| list_of(&self.s.unalias(&p.ty), &tp.name) && self.pos_list_arg(a).is_some())
        })
    }

    /// [rs-generic-proj] The owned lists of `Mut` elements a call of an
    /// unslotted Salvo fn answers positions in (`filter(squad, keep)`, its
    /// result `Mut List<Mut Player in squad>` a list of positions): each
    /// registered in `pos_args` as a list of its own positions, so the
    /// variable is the position, as over a list of positions. Answers each
    /// list's argument, its place's rendering, the variable and the position
    /// it binds.
    pub(crate) fn own_pos_lists(&mut self, f: &FnDecl, type_args: &[Ty], args: &[Expr], pos_args: &mut [Option<String>], e_ty: &Ty, indent: usize) -> Vec<(usize, String, String, Ty)> {
        let mut out = Vec::new();
        if f.kind != FnKind::Plain || f.body.is_none() || type_args.len() != f.type_params.len() {
            return out;
        }
        let Ty::Named { args: eargs, .. } = e_ty.strip_quals() else { return out };
        let Some(elem) = eargs.first() else { return out };
        let root_name = elem.quals().iter().find(|q| q.name == "ref").and_then(|q| q.links.first()).and_then(|l| match l {
            Ty::Link(rs) => match rs.as_slice() {
                [Ty::ValueRef { path, .. }] if !path.contains('.') => Some(super::body::rs_local(path)),
                _ => None,
            },
            _ => None,
        });
        let Some(root_name) = root_name else { return out };
        let tys: Vec<Ty> = f.params.iter().map(|p| self.s.unalias(&p.ty)).collect();
        for (tp, b) in f.type_params.iter().zip(type_args) {
            if tp.effect || self.s.slot_over_var(f, &tp.name) || b.is_proj() || !b.quals().iter().any(|q| q.name == "Mut") || super::is_copy_ty(b) || !list_over(&f.ret, &tp.name) {
                continue;
            }
            let lists: Vec<usize> = (f.effect_params..tys.len().min(args.len()).min(pos_args.len())).filter(|&i| list_of(&tys[i], &tp.name) && f.params[i].mode != PassMode::Moved && pos_args[i].is_none()).collect();
            let [i] = lists.as_slice() else { continue };
            let mut pre = Vec::new();
            let Some(h) = self.anchor_handle(&args[*i], indent, &mut pre).filter(|_| pre.is_empty()) else { continue };
            let h = self.norm_handle(h);
            if !h.steps.is_empty() || h.root != root_name {
                continue;
            }
            let place = self.render_path(&h.root, &h.steps, false);
            let n = self.fresh("opl");
            self.f.pos_lists.insert(n.clone(), h);
            pos_args[*i] = Some(n);
            out.push((*i, place, tp.name.clone(), elem.clone()));
        }
        out
    }

    /// [rs-generic-proj] How a call of `f` renders the free variables
    /// `flagged` binds to projections (the Rust rendering record §2.1, §3): each is
    /// the position where an argument holds it as positions or the
    /// signature writes it, and otherwise rendered as the caller holds it.
    /// `pos_args` are the lists of positions among the arguments.
    pub(crate) fn free_plan(&mut self, f: &FnDecl, flagged: &[(String, Ty)], args: &[Expr], pos_args: &[Option<String>], e_ty: &Ty, pos_ret: bool) -> Result<FreePlan, FreeRefusal> {
        let renders_positions = (f.kind == FnKind::Plain && f.body.is_some() || f.kind == FnKind::Platform) && !self.s.is_locator(f) && !self.stores_callbacks_pub(f) && self.rooted_vars(f).is_empty() && self.bundle_vars_of(f).is_none() && self.hidden_roots(f).is_empty();
        let tys: Vec<Ty> = f.params.iter().map(|p| self.s.unalias(&p.ty)).collect();
        // [rs-lent] A lent parameter at a read-only projection binding takes
        // the borrow as itself (`Ref<'_, &'x X>` is `&'x X`).
        let lent: Vec<bool> = self.fn_params(f).iter().map(|p| super::lent::holds_lent(&p.ty)).collect();
        let mut plan = FreePlan::default();
        // Variables with no argument holding them, bound to a writable
        // projection: positions in the root their link names.
        let mut linked: Vec<(String, usize, Ty)> = Vec::new();
        for (v, b) in flagged {
            let shape = |why: &'static str| FreeRefusal::Shape(v.clone(), b.clone(), why);
            let Some(ti) = f.type_params.iter().position(|t| &t.name == v) else { return Err(shape("the callee does not declare it")) };
            if self.s.declares_roots(b) {
                // §2.1's table: a view or a type with roots is the caller's
                // own representation.
                continue;
            }
            if !simple_proj(b) {
                // A value holding writable projections without being one
                // has no position to stand for it. Otherwise (a scalar's
                // projection, a read-only holder, a union holding a
                // projection, the enclosing fn's slotted variable) the
                // caller's own representation: a mixed union is the union
                // ([rs-mixed-arg], the Rust rendering record §6.2 rule 1).
                if holds_mut_proj(b) {
                    return Err(shape("a value holding writable projections, without being one, is bound to it"));
                }
                continue;
            }
            let mut root: Option<Handle> = None;
            let mut borrow = false;
            let mut position = false;
            let mut adapt: Vec<(usize, Handle, String)> = Vec::new();
            let mut lists = Vec::new();
            let mut deeper = Vec::new();
            let writes = tys.iter().skip(f.effect_params).any(|t| writes_var(t, v));
            // [rs-iter-place] A step fill over `v` (`?Next<It, T>`): the walk
            // it steps holds `v` as the caller holds the walk's elements.
            let mut fills_v = Vec::new();
            let mut walks_v = Vec::new();
            for (j, t) in tys.iter().enumerate().skip(f.effect_params) {
                let Ty::Fn { params: fps, ret: fret, .. } = t.strip_quals() else { continue };
                if !super::bundle::is_step(t) || !super::rooted::mentions(fret, v) {
                    continue;
                }
                let itv = fps.iter().find_map(|fp| f.type_params.iter().find(|tp| !tp.effect && &tp.name != v && super::rooted::is_bare_var(fp, &tp.name)).map(|tp| tp.name.clone()));
                let k = itv.and_then(|itv| tys.iter().enumerate().skip(f.effect_params).find(|(_, pt)| !matches!(pt.strip_quals(), Ty::Fn { .. }) && super::rooted::is_bare_var(pt, &itv)).map(|(k, _)| k));
                // A walk made inside (`?iter`) is the callee's own, unless it
                // is minted from a source the call gives ([iter-group]: `?Iter<C,
                // It, T>`'s `iter: (C) -> Mut It` over `c: C`): the walk then
                // holds `v` as the caller holds the source's elements.
                let Some(k) = k else {
                    let src = itv_source(&tys, f, &fps[..], v).filter(|&s| s < args.len());
                    let Some(s) = src else { continue };
                    if pos_args.get(s).is_some_and(|l| l.is_some()) || super::body::is_pos_list(&args[s].ty) {
                        return Err(shape("it walks a source that is a list of positions, which a generic body would walk as the positions themselves"));
                    }
                    // A callback writing through it (a slot over it, which
                    // the checker asks for) is no free variable's: as before.
                    if writes {
                        continue;
                    }
                    borrow = true;
                    continue;
                };
                if k >= args.len() || j >= args.len() {
                    return Err(shape("a step over it is past the call's arguments"));
                }
                match self.fill_walk(&args[k]) {
                    Some(FillWalk::Positions(h)) => {
                        let h = self.norm_handle(h);
                        if !self.same_root(&mut root, h) {
                            return Err(shape("its positions are into two containers"));
                        }
                        position = true;
                        fills_v.push(j);
                        walks_v.push(k);
                    }
                    Some(FillWalk::Borrows) if writes => return Err(shape("its walk lends the elements of the list it walks, which a callback writes: the walk and the callback reach one list (a slot over it says they share it)")),
                    Some(FillWalk::Borrows) => borrow = true,
                    Some(FillWalk::Unknown) => return Err(shape("its walk is of positions whose container is not known here")),
                    // Any other walk: as before, by the binding.
                    None => {}
                }
            }
            // A read-only projection is the borrow the caller holds, whatever
            // the parameter's shape: only positions need one.
            let read_only = !b.quals().iter().any(|q| q.name == "Mut");
            for (i, (p, t)) in f.params.iter().zip(&tys).enumerate().skip(f.effect_params) {
                if matches!(t.strip_quals(), Ty::Fn { .. }) || !super::rooted::mentions(t, v) {
                    continue;
                }
                let plain_shape = !p.variadic && i < args.len() && ((list_of(t, v) || bare_plain(t, v)) && p.mode != PassMode::Moved);
                if read_only && !plain_shape {
                    borrow = true;
                    continue;
                }
                if p.variadic || i >= args.len() {
                    return Err(shape("a variadic parameter is over it"));
                }
                if list_of(t, v) && p.mode != PassMode::Moved {
                    match pos_args.get(i).cloned().flatten().and_then(|l| self.f.pos_lists.get(&l).cloned()) {
                        Some(h) => {
                            let h = self.norm_handle(h);
                            if !self.same_root(&mut root, h) {
                                return Err(shape("its positions are into two containers"));
                            }
                            position = true;
                            lists.push(i);
                        }
                        None if pos_args.get(i).is_some_and(|l| l.is_some()) => return Err(shape("a list of its positions has no container known here")),
                        None => borrow = true,
                    }
                } else if bare_plain(t, v) && p.mode != PassMode::Moved {
                    match self.index_handle(&args[i]) {
                        Some((h, code)) => adapt.push((i, h, code)),
                        None => {
                            borrow = true;
                            if self.s.holds_proj(&args[i].ty) && !lent.get(i).copied().unwrap_or(false) {
                                deeper.push(i);
                            }
                        }
                    }
                } else {
                    return Err(shape("a parameter over it is neither `List<T>`, `List<Mut T>` nor a lent bare `T`"));
                }
            }
            // The result: a list of the positions the caller holds as one,
            // or of what it holds as borrows.
            let mut ret_borrow = false;
            let mut ret_other = false;
            let mut ret_pos = false;
            if super::rooted::mentions(&f.ret, v) {
                if holds_fn_over(&f.ret, v) {
                    return Err(shape("its result holds a fn value over it"));
                }
                if self.walk_maker(f).is_some() {
                    // [rs-iter-place] A walk of its list: positions where
                    // the list is of positions, as the caller holds them —
                    // only as a walk call's own argument, which copies each
                    // position out [rs-canbe-proj]; held inside a value
                    // elsewhere the positions would have no root.
                    if lists.iter().any(|&i| pos_args.get(i).is_some_and(|l| l.is_some())) && !self.f.walk_args {
                        return Err(FreeRefusal::Held(f.name.clone()));
                    }
                } else if !list_of(&f.ret, v) && !list_of_places(&f.ret, v) {
                    // Any result shape over the borrow the caller holds; a
                    // bare `T` (or `T?`) over positions is one of them, which
                    // a caller asking for it binds as a handle.
                    if pos_ret && bare_or_optional(&f.ret, v) {
                        ret_pos = true;
                    } else {
                        ret_other = true;
                    }
                } else if super::body::is_pos_list(e_ty) {
                    position = true;
                } else {
                    ret_borrow = true;
                }
            }
            if !(position || writes) {
                // Rendered as the caller holds it: a borrow, as before.
                if !adapt.is_empty() {
                    return Err(shape("a handle is given at a read-only bare `T` beside no list of its positions"));
                }
                // A variable only a step fill mentions (`count`'s `T`) is the
                // walk's own element, whatever it is: nothing at the call
                // holds it.
                let elsewhere = super::rooted::mentions(&f.ret, v) || tys.iter().skip(f.effect_params).any(|t| !super::bundle::is_step(t) && super::rooted::mentions(t, v));
                if !borrow && !ret_borrow && !ret_other && elsewhere && b.quals().iter().any(|q| q.name == "Mut") {
                    linked.push((v.clone(), ti, b.clone()));
                }
                plan.deeper.extend(deeper);
                continue;
            }
            if borrow || ret_borrow {
                return Err(FreeRefusal::TwoReps(v.clone()));
            }
            if ret_other {
                return Err(shape("its result over it is not a list, beside its positions"));
            }
            for (i, h, code) in adapt {
                let h = self.norm_handle(h);
                if !self.same_root(&mut root, h) {
                    return Err(shape("its positions are into two containers"));
                }
                plan.handles.push((i, code));
            }
            let Some(root) = root else {
                if ret_pos {
                    return Err(shape("it answers a position whose container no argument gives"));
                }
                if b.quals().iter().any(|q| q.name == "Mut") || writes || position {
                    linked.push((v.clone(), ti, b.clone()));
                    continue;
                }
                return Err(shape("no argument gives its container"));
            };
            if ret_pos {
                plan.ret_pos = Some(root.clone());
            }
            plan.lists.extend(lists);
            plan.fills.extend(fills_v);
            plan.walks.extend(walks_v);
            plan.pos.push(FreePos { var: v.clone(), ti, root, elem: elem_of(b) });
        }
        // A variable met only in fn types and the result takes the root of
        // the position its link names.
        for (v, ti, b) in linked {
            let link = b.quals().iter().find(|q| salvo_core::types::is_proj_name(&q.name)).and_then(|q| q.links.first().cloned());
            // A variable bound with no root of its own that callbacks answer
            // from their parameters over positions (`map(hurt, (p) -> p)`'s
            // `U`): the root of those positions, when every position any such
            // callback is handed is in one.
            if link.is_none() {
                let mut roots: Vec<Handle> = Vec::new();
                let mut answering = false;
                for t in &tys {
                    let Ty::Fn { params: fps, ret: fret, .. } = t.strip_quals() else { continue };
                    if !bare_plain(fret, &v) {
                        continue;
                    }
                    answering = true;
                    roots.extend(plan.pos.iter().filter(|p| fps.iter().any(|fp| super::rooted::mentions(fp, &p.var))).map(|p| p.root.clone()));
                }
                if answering && !roots.is_empty() {
                    let mut one: Option<Handle> = None;
                    for r in roots {
                        if !self.same_root(&mut one, r) {
                            return Err(FreeRefusal::Shape(v, b, "a callback answers it from positions into two containers"));
                        }
                    }
                    if let Some(root) = one {
                        plan.pos.push(FreePos { var: v, ti, root, elem: elem_of(&b) });
                        continue;
                    }
                }
            }
            let name = match link {
                Some(Ty::Link(rs)) => match rs.as_slice() {
                    [Ty::ValueRef { path, .. }] if !path.contains('.') => super::body::rs_local(path),
                    _ => return Err(FreeRefusal::Shape(v, b, "its container is not one local")),
                },
                _ => return Err(FreeRefusal::Shape(v, b, "its container is not one local")),
            };
            let Some(root) = plan.pos.iter().find(|p| p.root.steps.is_empty() && p.root.root == name).map(|p| p.root.clone()) else {
                return Err(FreeRefusal::Shape(v, b, "no argument gives its container"));
            };
            plan.pos.push(FreePos { var: v, ti, root, elem: elem_of(&b) });
        }
        if !renders_positions && (!plan.pos.is_empty() || !plan.handles.is_empty() || !plan.lists.is_empty()) {
            let v = plan.pos.first().map(|p| p.var.clone()).unwrap_or_else(|| flagged[0].0.clone());
            let b = flagged.iter().find(|(x, _)| *x == v).map(|(_, t)| t.clone()).unwrap_or_else(|| flagged[0].1.clone());
            return Err(FreeRefusal::Shape(v, b, "the callee is a locator, keeps its callbacks or takes a root group"));
        }
        Ok(plan)
    }

    /// [rs-iter-place] How the walk `a` a step fill steps holds its
    /// elements: a walk maker's call over a list of positions, or a local
    /// walk held so, steps positions into their root; one over a list of
    /// its own elements, or a local walk held as a borrow, lends them.
    fn fill_walk(&self, a: &Expr) -> Option<FillWalk> {
        let a = a.through_arm();
        let x = super::body::peel_wrappers(a);
        if let Some((_, list, _)) = self.walk_maker_call(x) {
            if let Some(l) = self.pos_list_arg(list) {
                return Some(self.f.pos_lists.get(&l).cloned().map_or(FillWalk::Unknown, FillWalk::Positions));
            }
            return Some(if super::body::is_pos_list(&list.ty) { FillWalk::Unknown } else { FillWalk::Borrows });
        }
        let ExprKind::Read { place, .. } = &x.through_arm().kind else { return None };
        if !place.steps.is_empty() {
            return None;
        }
        if let Some(h) = self.f.pos_iters.get(&place.root.0) {
            return Some(if matches!(self.f.pos_shapes.get(&place.root.0), Some(super::rooted::WalkShape::Stored)) { FillWalk::Positions(h.clone()) } else { FillWalk::Unknown });
        }
        // A walk held as a borrow of its list: of its own elements only.
        let Ty::Named { args: wargs, .. } = x.ty.strip_quals() else { return None };
        if !self.s.declares_roots(&x.ty) {
            return None;
        }
        Some(if wargs.first().is_some_and(holds_mut_proj) { FillWalk::Unknown } else { FillWalk::Borrows })
    }

    /// Whether a value of type `t` may hold a borrow into the local
    /// `root`: a projection whose links name it, or one whose links name
    /// no local (conservatively).
    fn borrows_root(&self, t: &Ty, root: &str) -> bool {
        if !self.s.holds_proj(t) {
            return false;
        }
        let mut named = Vec::new();
        collect_link_roots(t, &mut named);
        named.is_empty() || named.iter().any(|n| n == root)
    }

    /// The root of the handle `local` is, if it is one.
    fn handle_root(&self, local: &str) -> Option<String> {
        match self.handle_of(local) {
            Some(super::paths::HandleBinding::Total(h)) => Some(h.root),
            Some(super::paths::HandleBinding::Optional { prefix, .. }) => Some(prefix.root),
            None => None,
        }
    }

    /// Whether `h` is the root positions so far are in (taking it when
    /// none is yet).
    fn same_root(&mut self, root: &mut Option<Handle>, h: Handle) -> bool {
        match root {
            Some(r) => {
                let (a, b) = (self.render_path(&r.root.clone(), &r.steps.clone(), false), self.render_path(&h.root, &h.steps, false));
                a == b
            }
            None => {
                *root = Some(h);
                true
            }
        }
    }

    /// [rs-generic-proj] The call's fn values over `plan`'s position
    /// variables (the Rust rendering record §3.1), and whether the closures it
    /// builds over their roots meet another use of those roots (§7 clause
    /// 3): answers the variable a refusal names, and why.
    pub(crate) fn free_callbacks(&mut self, f: &FnDecl, args: &[Expr], plan: &mut FreePlan) -> Result<(), (String, CbRefusal)> {
        let vars: Vec<String> = plan.pos.iter().map(|p| p.var.clone()).collect();
        let over = |t: &Ty| vars.iter().find(|v| super::rooted::mentions(t, v)).cloned();
        if let Some(v) = vars.iter().find(|v| holds_fn_over(&f.ret, v)) {
            return Err((v.clone(), CbRefusal::Shape("its result holds a fn value over it")));
        }
        // Per callback: the variables whose root it captures, and those it
        // captures writably (N8).
        let mut caps: Vec<(usize, Vec<String>, Vec<String>)> = Vec::new();
        for (i, p) in f.params.iter().enumerate().skip(f.effect_params) {
            let t = self.s.unalias(&p.ty);
            let Ty::Fn { params: fps, ret: fret, .. } = t.strip_quals() else { continue };
            let Some(v) = over(&t) else { continue };
            if plan.fills.contains(&i) {
                continue;
            }
            if p.mode != PassMode::Lent || p.variadic || i >= args.len() {
                return Err((v, CbRefusal::Shape("a fn value over it is consumed, written or variadic")));
            }
            let x = super::body::peel_wrappers(&args[i]);
            let kind = match &x.through_arm().kind {
                ExprKind::Lambda { .. } => CbKind::Lambda,
                ExprKind::FnValue(_) => CbKind::Wrap,
                ExprKind::Read { place, .. } if place.steps.is_empty() => CbKind::Wrap,
                _ => CbKind::Computed,
            };
            // A lambda's parameters line up with the fn type's from the end
            // (its threaded effects come first).
            let lambda_params: Option<&[Param]> = match &x.kind {
                ExprKind::Lambda { params, .. } => Some(params.as_slice()),
                _ => None,
            };
            let mut captured = Vec::new();
            let mut written = Vec::new();
            for (j, fp) in fps.iter().enumerate() {
                let Some(pv) = vars.iter().find(|v| super::rooted::mentions(fp, v)).cloned() else { continue };
                if !vars.iter().any(|v| bare_plain(fp, v)) {
                    return Err((v, CbRefusal::Shape("a fn value's parameter over it is not a bare `T`")));
                }
                let mode = fn_ty_param_mode(t.strip_quals(), j);
                if mode == PassMode::Moved {
                    return Err((v, CbRefusal::Shape("a fn value's parameter over it is consumed")));
                }
                // A wrapper always captures the root; a lambda only when its
                // body uses the parameter (each use resolves the handle).
                let uses = match (&x.kind, lambda_params) {
                    (ExprKind::Lambda { body, .. }, Some(lps)) => {
                        let off = lps.len().saturating_sub(fps.len());
                        lps.get(off + j).map_or(true, |lp| block_uses(body, &lp.local.0))
                    }
                    _ => true,
                };
                // [fn-callback-as-is] A bare `(x: T)` slot is read-only by
                // its type, but what is passed there may write through the
                // position: a lambda whose body does, a fn whose parameter
                // is lent mutably (wrapped, it is handed `&mut`).
                let writes_through = match (&x.kind, lambda_params) {
                    (ExprKind::Lambda { body, .. }, Some(lps)) => {
                        let off = lps.len().saturating_sub(fps.len());
                        lps.get(off + j).is_some_and(|lp| self.block_writes(body, &lp.local.0))
                    }
                    _ => self.value_writes_param(x, j),
                };
                if uses {
                    captured.push(pv.clone());
                    if mode == PassMode::LentMut || writes_through {
                        written.push(pv);
                    }
                }
            }
            if over(fret).is_some() && !(kind == CbKind::Lambda && vars.iter().any(|v| bare_plain(fret, v))) {
                return Err((v, CbRefusal::Shape("a fn value over it answers something other than a bare `T`")));
            }
            plan.cbs.push(FreeCb { idx: i, kind });
            caps.push((i, captured, written));
        }
        // [rs-generic-proj] Captures (§7 clause 3): a callback over a
        // position captures its root, writably when it writes the element.
        // Positions hold no borrow; an owned argument is evaluated before
        // the callbacks are built.
        let mut roots: Vec<(String, Vec<String>)> = Vec::new();
        for p in &plan.pos {
            match roots.iter_mut().find(|(r, _)| *r == p.root.root) {
                Some((_, vs)) => vs.push(p.var.clone()),
                None => roots.push((p.root.root.clone(), vec![p.var.clone()])),
            }
        }
        for (root, vs) in roots {
            let cb_args: Vec<usize> = plan
                .cbs
                .iter()
                .filter(|c| {
                    let t = self.s.unalias(&f.params[c.idx].ty);
                    vs.iter().any(|v| super::rooted::mentions(&t, v))
                })
                .map(|c| c.idx)
                .collect();
            if cb_args.is_empty() {
                continue;
            }
            let refuse = || Err((vs[0].clone(), CbRefusal::Captures(root.clone())));
            // The callbacks capturing the root, and whether one writes it:
            // through a parameter (N8), or by a by-name capture written that
            // is the root or a handle into it. A by-name capture whose value
            // borrows the root reaches it from inside the closure.
            let mut capturing = 0usize;
            let mut writes = false;
            let mut inner_reach = false;
            for &j in &cb_args {
                let (mut cap, mut wr) = caps.iter().find(|(i, _, _)| *i == j).map(|(_, c, w)| (vs.iter().any(|v| c.contains(v)), vs.iter().any(|v| w.contains(v)))).unwrap_or((true, false));
                let x = super::body::peel_wrappers(&args[j]);
                // A local fn value's captures are not seen here: it may
                // hold a borrow of the root.
                if matches!(&x.through_arm().kind, ExprKind::FnValue(salvo_core::ir::FnRef::Local(_))) || matches!(&x.through_arm().kind, ExprKind::Read { .. }) {
                    inner_reach = true;
                }
                if let ExprKind::Lambda { captures, .. } = &x.kind {
                    for c in captures {
                        let name = super::body::rs_local(&c.local.0);
                        let handle = self.handle_root(&c.local.0);
                        let into_root = name == root || handle.as_deref() == Some(root.as_str()) || self.f.pos_lists.get(&c.local.0).is_some_and(|h| h.root == root);
                        if into_root {
                            cap = true;
                            if c.mutable {
                                wr = true;
                            }
                        }
                        if handle.is_none() && name != root && self.f.tys.get(&c.local.0).is_some_and(|t| self.borrows_root(t, &root)) {
                            inner_reach = true;
                        }
                    }
                }
                if cap {
                    capturing += 1;
                }
                writes |= wr;
            }
            if capturing == 0 {
                continue;
            }
            if writes && (capturing > 1 || inner_reach) {
                return refuse();
            }
            for (j, x) in args.iter().enumerate() {
                if cb_args.contains(&j) || plan.lists.contains(&j) || plan.walks.contains(&j) || plan.fills.contains(&j) || plan.at_slots.contains(&j) || plan.handles.iter().any(|(i, _)| *i == j) {
                    continue;
                }
                let mode = f.params.get(j).map(|p| p.mode).unwrap_or(PassMode::Lent);
                let x = super::body::peel_wrappers(x);
                let (reaches, takes) = match &x.through_arm().kind {
                    ExprKind::Read { place, .. } => {
                        let at = super::body::rs_local(&place.root.0) == root;
                        let through = self.handle_root(&place.root.0).as_deref() == Some(root.as_str());
                        (at || through || self.borrows_root(&x.ty, &root), (at || through) && mode != PassMode::Lent)
                    }
                    ExprKind::Lambda { captures, .. } => {
                        let at = expr_mentions(x, &root) || captures.iter().any(|c| self.handle_root(&c.local.0).as_deref() == Some(root.as_str()) || self.f.tys.get(&c.local.0).is_some_and(|t| self.borrows_root(t, &root)));
                        (at, at)
                    }
                    _ => (self.borrows_root(&x.ty, &root), false),
                };
                // A scalar read through the root (`first.hp`), lent: its
                // value is all the callee sees, so a copy taken first
                // borrows nothing the closures need.
                let scalar_read = matches!(&x.through_arm().kind, ExprKind::Read { .. }) && mode == PassMode::Lent && super::is_copy_ty(&x.ty) && !self.borrows_root(&x.ty, &root);
                if writes && reaches && !takes && scalar_read {
                    if !plan.copied.contains(&j) {
                        plan.copied.push(j);
                    }
                    continue;
                }
                if (writes && reaches) || takes {
                    return refuse();
                }
            }
        }
        Ok(())
    }

    /// Whether `body` may write through the local `local`, or through a
    /// local bound from it (a `for` over it, an alias, a `let`, a narrowing
    /// or an unpacking of it, transitively): an assignment of a place
    /// rooted at one, one lent to a parameter not read-only (or to an
    /// effect member, a handler member or a fn value), or a call of one.
    /// Anything else reads.
    pub(crate) fn block_writes(&self, body: &salvo_core::ir::Block, local: &str) -> bool {
        use salvo_core::ir::Stmt;
        let mut set: HashSet<String> = HashSet::from([local.to_string()]);
        let rooted = |e: &Expr, set: &HashSet<String>| {
            let hit = std::cell::Cell::new(false);
            super::body::walk_expr(e, &mut |_| {}, &mut |x| {
                if let ExprKind::Read { place, .. } = &x.through_arm().kind {
                    if set.contains(&place.root.0) {
                        hit.set(true);
                    }
                }
            });
            hit.get()
        };
        loop {
            let mut grew: Vec<String> = Vec::new();
            super::body::walk_block(
                body,
                &mut |st| {
                    let derived = match st {
                        Stmt::ForEach { local: l, iterable, .. } => rooted(iterable, &set).then_some(l),
                        Stmt::Let { local: l, value, .. } => rooted(value, &set).then_some(l),
                        Stmt::Alias { local: l, place, .. } | Stmt::Narrow { local: l, from: place, .. } => set.contains(&place.root.0).then_some(l),
                        _ => None,
                    };
                    if let Some(l) = derived {
                        if !set.contains(&l.0) {
                            grew.push(l.0.clone());
                        }
                    }
                    if let Stmt::Unpack { locals, from, .. } = st {
                        if set.contains(&from.root.0) {
                            grew.extend(locals.iter().filter(|(l, _)| !set.contains(&l.0)).map(|(l, _)| l.0.clone()));
                        }
                    }
                },
                &mut |_| {},
            );
            if grew.is_empty() {
                break;
            }
            set.extend(grew);
        }
        let hit = std::cell::Cell::new(false);
        let at = |a: &Expr| matches!(&super::body::peel_wrappers(a).kind, ExprKind::Read { place, .. } if set.contains(&place.root.0));
        super::body::walk_block(
            body,
            &mut |st| {
                if let Stmt::Assign { place, .. } = st {
                    if set.contains(&place.root.0) {
                        hit.set(true);
                    }
                }
            },
            &mut |x| match &x.kind {
                ExprKind::Call { target, args, .. } => {
                    let modes: Option<Vec<PassMode>> = match target {
                        salvo_core::ir::FnRef::Decl(id) => self.s.fn_decl(id).map(|f| f.params.iter().map(|p| p.mode).collect()),
                        salvo_core::ir::FnRef::Local(l) => {
                            if set.contains(&l.0) {
                                hit.set(true);
                            }
                            None
                        }
                    };
                    for (i, a) in args.iter().enumerate() {
                        if at(a) && modes.as_ref().map_or(true, |m| m.get(i).map_or(true, |m| *m != PassMode::Lent)) {
                            hit.set(true);
                        }
                    }
                }
                ExprKind::MemberCall { args, .. } | ExprKind::HandlerCall { args, .. } => {
                    if args.iter().any(at) {
                        hit.set(true);
                    }
                }
                _ => {}
            },
        );
        hit.get()
    }

    /// Whether `body` calls or uses a fn value bound by a `let` outside it
    /// (not a parameter of the enclosing fn, whose fn values cannot hold
    /// its locals).
    fn uses_let_fn(&self, params: &[Param], body: &salvo_core::ir::Block) -> bool {
        use salvo_core::ir::Stmt;
        let own = std::cell::RefCell::new(params.iter().map(|p| p.local.0.clone()).collect::<HashSet<String>>());
        super::body::walk_block(
            body,
            &mut |st| {
                if let Stmt::Let { local, .. } | Stmt::ForEach { local, .. } | Stmt::Alias { local, .. } | Stmt::Narrow { local, .. } = st {
                    own.borrow_mut().insert(local.0.clone());
                }
            },
            &mut |x| {
                if let ExprKind::Lambda { params, .. } = &x.kind {
                    own.borrow_mut().extend(params.iter().map(|p| p.local.0.clone()));
                }
            },
        );
        let own = own.into_inner();
        let outer = |l: &str| !own.contains(l) && !matches!(self.f.kinds.get(l), Some(super::body::Kind::Ref | super::body::Kind::RefMut));
        let hit = std::cell::Cell::new(false);
        super::body::walk_block(body, &mut |_| {}, &mut |x| match &x.kind {
            ExprKind::Call { target: salvo_core::ir::FnRef::Local(l), .. } | ExprKind::FnValue(salvo_core::ir::FnRef::Local(l)) if outer(&l.0) => hit.set(true),
            ExprKind::Read { place, .. } if matches!(x.ty.strip_quals(), Ty::Fn { .. }) && outer(&place.root.0) => hit.set(true),
            _ => {}
        });
        hit.get()
    }

    /// [rs-generic-proj] §7 clause 3 for the variables `plan` renders as
    /// the caller holds them (a borrow, a view, a type with roots): the
    /// arguments at their parameters borrow the roots their bindings name,
    /// so a lambda of the call writing one of those roots beside them, or
    /// capturing one an argument takes writably, is refused, and so is a
    /// fn value a `let` of this fn bound (its captures are not read). Answers the
    /// variable and the root.
    pub(crate) fn borrow_captures(&self, f: &FnDecl, flagged: &[(String, Ty)], args: &[Expr], plan: &FreePlan) -> Option<(String, String)> {
        let tys: Vec<Ty> = f.params.iter().map(|p| self.s.unalias(&p.ty)).collect();
        for (v, b) in flagged {
            if plan.pos.iter().any(|p| &p.var == v) {
                continue;
            }
            // A view of read-only elements (`ListIter<Str>(ws)`) borrows its
            // root shared, however it is passed: a fn value beside it may
            // only read the root (a writer is the checker's independence
            // error), which a shared borrow allows.
            if self.s.declares_roots(b) && !holds_mut_proj(b) && !writable_args(b) {
                continue;
            }
            let mut roots = Vec::new();
            collect_link_roots(b, &mut roots);
            roots.sort();
            roots.dedup();
            for root in &roots {
                // The arguments holding `v`: they borrow `root`; one at a
                // writable or consumed parameter takes it so.
                let mut reaches = false;
                let mut takes = false;
                for (i, (p, t)) in f.params.iter().zip(&tys).enumerate().skip(f.effect_params) {
                    if i >= args.len() || matches!(t.strip_quals(), Ty::Fn { .. }) || !super::rooted::mentions(t, v) {
                        continue;
                    }
                    reaches = true;
                    // However passed, the value keeps the borrow it holds:
                    // `&mut` where the binding holds a writable projection.
                    takes |= p.mode == PassMode::LentMut || holds_mut_proj(b);
                }
                if !reaches {
                    continue;
                }
                for x in args {
                    let x = super::body::peel_wrappers(x);
                    // A fn value bound by a `let` of this fn may hold a
                    // borrow of the root for as long as it lives (its
                    // captures are not seen here); a parameter's cannot.
                    let local_fn = match &x.through_arm().kind {
                        ExprKind::FnValue(salvo_core::ir::FnRef::Local(l)) => Some(&l.0),
                        ExprKind::Read { place, .. } if place.steps.is_empty() && matches!(x.ty.strip_quals(), Ty::Fn { .. }) => Some(&place.root.0),
                        _ => None,
                    };
                    if local_fn.is_some_and(|l| !matches!(self.f.kinds.get(l), Some(super::body::Kind::Ref | super::body::Kind::RefMut))) {
                        return Some((v.clone(), root.clone()));
                    }
                    let ExprKind::Lambda { captures, body, params: lps, .. } = &x.kind else { continue };
                    // A fn value a `let` of this fn bound, called or used
                    // inside the lambda (a call of a local is no capture).
                    if self.uses_let_fn(lps, body) {
                        return Some((v.clone(), root.clone()));
                    }
                    for c in captures {
                        let name = super::body::rs_local(&c.local.0);
                        let into = name == *root || self.handle_root(&c.local.0).as_deref() == Some(root.as_str()) || self.f.pos_lists.get(&c.local.0).is_some_and(|h| h.root == *root);
                        let borrows = self.f.tys.get(&c.local.0).is_some_and(|t| self.borrows_root(t, root));
                        // A captured fn value a `let` bound: as at the call.
                        let let_fn = self.f.tys.get(&c.local.0).is_some_and(|t| matches!(t.strip_quals(), Ty::Fn { .. })) && !matches!(self.f.kinds.get(&c.local.0), Some(super::body::Kind::Ref | super::body::Kind::RefMut));
                        if let_fn {
                            return Some((v.clone(), root.clone()));
                        }
                        // A capture the IR marks `mut` the body may only
                        // read (a handle into a `Mut` list): it writes when
                        // the body assigns through it or lends it to a
                        // writer.
                        let writes = c.mutable && self.block_writes(body, &c.local.0);
                        if (writes && into) || (takes && (into || borrows)) {
                            return Some((v.clone(), root.clone()));
                        }
                    }
                }
            }
        }
        None
    }
}

/// [rs-generic-proj] [iter-group] The argument index of the source a step's
/// walk is minted from inside the callee: the explicit parameter typed with
/// the bare variable an `iter` fill (`(C) -> Mut It`, another fn-typed
/// parameter answering the walk the step `fps` takes) is over.
fn itv_source(tys: &[Ty], f: &FnDecl, fps: &[Ty], v: &str) -> Option<usize> {
    let walk = fps.iter().find_map(|fp| f.type_params.iter().find(|tp| !tp.effect && tp.name != v && super::rooted::is_bare_var(fp, &tp.name)).map(|tp| tp.name.clone()))?;
    let skip = f.effect_params;
    let source = tys.iter().skip(skip).find_map(|t| {
        let Ty::Fn { params: ips, ret: iret, .. } = t.strip_quals() else { return None };
        if ips.len() != 1 || !super::rooted::is_bare_var(iret.strip_quals(), &walk) {
            return None;
        }
        f.type_params.iter().find(|tp| !tp.effect && super::rooted::is_bare_var(ips[0].strip_quals(), &tp.name)).map(|tp| tp.name.clone())
    })?;
    let at: Vec<usize> = tys.iter().enumerate().skip(skip).filter(|(_, t)| !matches!(t.strip_quals(), Ty::Fn { .. }) && super::rooted::is_bare_var(t, &source)).map(|(i, _)| i).collect();
    match at.as_slice() {
        [one] => Some(*one),
        _ => None,
    }
}
