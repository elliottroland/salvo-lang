//! [rs-canbe-proj] One shape for a fn over a slotted type parameter (one
//! written under a root slot, `List<T in ?root>`): it is emitted once,
//! generic over how its list's elements are held. Each type parameter that
//! a list parameter holds as its element (`xs: List<T>`) takes a hidden
//! root alongside (`__r0_: &__R0_`) and the bound `T: Proj<__R0_, __E0_>`:
//! an owned value or a borrow is its own element with the root `()`, a
//! position resolves against the caller's root. The fn's callbacks over
//! `T` take the element (`&__E0_`); the body rebinds each, on entry, to one
//! over the representation that resolves its argument, so the rest of the
//! body is emitted as for any generic and rustc monomorphizes it.

use std::collections::{HashMap, HashSet};

use salvo_core::ir::{FnDecl, FnKind, Param, PassMode, Ty};

use super::decls::fn_ty_param_mode;
use super::ModuleEmitter;

/// A type parameter of a fn's that takes a root alongside.
#[derive(Clone, Debug)]
pub struct Rooted {
    pub var: String,
    /// Its index among the fn's rooted parameters: `__R{k}_`, `__r{k}_`.
    pub k: usize,
    /// Whether a callback writes through an element (`f: (x: Mut T)`): the
    /// root is then lent `&mut`, and the bound is `ProjMut`.
    pub mutable: bool,
    /// The value parameters holding it as their element (`xs: List<T>`).
    pub lists: Vec<usize>,
}

/// Whether `t` is the bare type parameter `v`, under any qualifiers.
pub fn is_bare_var(t: &Ty, v: &str) -> bool {
    match t.strip_quals() {
        Ty::Var(x) | Ty::RootedVar { name: x, .. } => x == v,
        Ty::Named { name, args, .. } => args.is_empty() && name == v,
        Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) => false,
        _ => false,
    }
}

/// Whether `t` mentions the type parameter `v` anywhere.
pub fn mentions(t: &Ty, v: &str) -> bool {
    match t {
        Ty::Var(x) | Ty::RootedVar { name: x, .. } => x == v,
        Ty::Named { name, args, .. } => (args.is_empty() && name == v) || args.iter().any(|a| mentions(a, v)),
        Ty::Inst { view, .. } => mentions(view, v),
        Ty::Union(xs) | Ty::Tuple(xs) => xs.iter().any(|a| mentions(a, v)),
        Ty::Qualified { base, quals } => mentions(base, v) || quals.iter().any(|q| q.args.iter().any(|a| mentions(a, v))),
        Ty::Array(e) => mentions(e, v),
        Ty::Fn { params, ret, .. } => params.iter().any(|p| mentions(p, v)) || mentions(ret, v),
        Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) => false,
        _ => false,
    }
}

/// The element a list parameter holds bare (`List<T>`, `Mut List<T>`).
pub(crate) fn list_elem(t: &Ty) -> Option<&Ty> {
    match t.strip_quals() {
        Ty::Named { name, args, .. } if name == "List" && args.len() == 1 && !args[0].is_proj() => Some(&args[0]),
        Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => None,
        _ => None,
    }
}

impl<'a, 'p> ModuleEmitter<'a, 'p> {
    /// [rs-canbe-proj] The type parameters of `f` that take a root
    /// alongside. A parameter qualifies when it is written under a root slot
    /// (`Shared::slotted_vars`), a list parameter holds it as its element,
    /// and every callback over it can be rebound: it takes the element bare
    /// (`(x: T)`, `(x: Mut T)`, lent), answers no `T`, and is an ordinary
    /// lent callback. Locators render as
    /// their path, and a fn keeping its callbacks takes them `impl Fn`, so
    /// neither is rooted. A writing callback must be the only one over `T`.
    pub fn rooted_vars(&self, f: &FnDecl) -> Vec<Rooted> {
        if !(f.kind == FnKind::Plain && f.body.is_some() || f.kind == FnKind::Platform) || self.s.is_locator(f) || self.stores_callbacks_pub(f) {
            return Vec::new();
        }
        if f.params.iter().any(|p| super::body::is_pos_list(&p.ty)) {
            return Vec::new();
        }
        let erased = self.s.ast_fn(&f.id).is_some_and(|af| {
            let fi = self.s.file_of(&f.id).unwrap_or(0);
            self.s.erased.fns.contains(&(fi, af.name.span))
        });
        if erased {
            return Vec::new();
        }
        let mut out = Vec::new();
        for v in self.s.slotted_vars(f) {
            let lists: Vec<usize> = f
                .params
                .iter()
                .enumerate()
                .skip(f.effect_params)
                .filter(|(_, p)| list_elem(&p.ty).is_some_and(|e| is_bare_var(e, v) && e.quals().is_empty()))
                .map(|(i, _)| i)
                .collect();
            if lists.is_empty() {
                continue;
            }
            let mut callbacks = 0;
            let mut mutable = false;
            let mut ok = true;
            for (i, p) in f.params.iter().enumerate().skip(f.effect_params) {
                let ty = self.s.unalias(&p.ty);
                let Ty::Fn { params, ret, .. } = ty.strip_quals() else { continue };
                if !mentions(&ty, v) {
                    continue;
                }
                callbacks += 1;
                if mentions(ret, v) || self.s.kept_param(f, i).is_some() || self.s.once_param(f, i) || p.mode == PassMode::Moved {
                    ok = false;
                }
                for (j, x) in params.iter().enumerate() {
                    if !mentions(x, v) {
                        continue;
                    }
                    if !is_bare_var(x, v) || x.is_proj() {
                        ok = false;
                    }
                    match fn_ty_param_mode(ty.strip_quals(), j) {
                        PassMode::LentMut => mutable = true,
                        PassMode::Lent => {}
                        PassMode::Moved => ok = false,
                    }
                }
            }
            if !ok || (mutable && callbacks > 1) {
                continue;
            }
            let k = out.len();
            out.push(Rooted { var: v.to_string(), k, mutable, lists });
        }
        out
    }

    /// [rs-canbe-proj] A callback parameter's type with each bare rooted
    /// `T` among its parameters read as the element, `__E{k}_`.
    pub fn over_elements(t: &Ty, rooted: &[Rooted]) -> Ty {
        let Ty::Fn { params, .. } = t.strip_quals() else { return t.clone() };
        let mut out = t.strip_quals().clone();
        if let Ty::Fn { params: ps, .. } = &mut out {
            for (j, x) in params.iter().enumerate() {
                if let Some(r) = rooted.iter().find(|r| is_bare_var(x, &r.var)) {
                    let e = Ty::Var(format!("__E{}_", r.k));
                    ps[j] = if x.quals().is_empty() { e } else { e.qualify(x.quals().to_vec()) };
                }
            }
        }
        if t.quals().is_empty() { out } else { out.qualify(t.quals().to_vec()) }
    }

    /// [rs-canbe-proj] The entry rebinding of a callback over rooted
    /// elements: a closure over the representation, which resolves each
    /// rooted argument against its root and calls the parameter. `ty` is
    /// the callback's type over the representation, rendered.
    pub fn rebind_callback(&self, p: &Param, ty: &str, rooted: &[Rooted], pad: &str) -> String {
        let t = self.s.unalias(&p.ty);
        let Ty::Fn { params, effects, .. } = t.strip_quals() else { return String::new() };
        let n = super::body::rs_local(&p.local.0);
        let fx = salvo_core::threaded_effects(effects).len();
        let mut xs = Vec::new();
        let mut args = Vec::new();
        for k in 0..fx {
            xs.push(format!("__f{k}_"));
            args.push(format!("__f{k}_"));
        }
        for (j, x) in params.iter().enumerate() {
            let a = format!("__x{j}_");
            xs.push(a.clone());
            match rooted.iter().find(|r| is_bare_var(x, &r.var)) {
                Some(r) if r.mutable && fn_ty_param_mode(t.strip_quals(), j) == PassMode::LentMut => args.push(format!("{a}.elem_mut(&mut *__r{}_)", r.k)),
                Some(r) => args.push(format!("{a}.elem(&*__r{}_)", r.k)),
                None => args.push(a),
            }
        }
        format!("{pad}let {n}: {ty} = &mut |{}| {n}({});\n", xs.join(", "), args.join(", "))
    }
}

/// [rs-pos-list] The root type of a list of positions and its element: the
/// positions are indices into a list of the element (`List<Mut
/// X in xs>` holds indices into the `List<Mut X>` `xs`).
pub fn pos_list_root(t: &Ty) -> Option<(Ty, Ty)> {
    let Ty::Named { args, .. } = t.strip_quals() else { return None };
    let e = salvo_core::ir::build::refs::storage(args.first()?);
    Some((Ty::named_plain("List", vec![e.clone()]), e))
}

/// [rs-pos-list] The parameter a list-of-places parameter's positions are
/// in, when it is another of the fn's own (`hurt: Mut List<Mut
/// Player in squad>` beside `squad: List<Mut Player>`): they resolve there, so the
/// fn takes no hidden root for it, and a call passes none.
pub fn pos_list_param_root(params: &[Param], i: usize) -> Option<usize> {
    let Ty::Named { args, .. } = params.get(i)?.ty.strip_quals() else { return None };
    let roots = args.first()?.own_roots();
    let [Ty::ValueRef { path, at, .. }] = roots.as_slice() else { return None };
    if !at.is_empty() {
        return None;
    }
    params.iter().position(|p| p.local.0 == *path).filter(|&j| j != i && matches!(params[j].ty.strip_quals(), Ty::Named { name, .. } if name == "List"))
}

impl<'a, 'p> ModuleEmitter<'a, 'p> {
    /// [rs-pos-list] Binds a fn's list-of-places parameters (`ps:
    /// List<Mut Player in _>`, root elided) to their hidden roots, lent
    /// `&mut`; answers the hidden parameters' declarations.
    pub fn bind_pos_list_params(&mut self, params: &[Param]) -> Vec<String> {
        let mut out = Vec::new();
        for (i, p) in params.iter().enumerate() {
            if !super::body::is_pos_list(&p.ty) {
                continue;
            }
            if let Some(j) = pos_list_param_root(params, i) {
                self.f.pos_lists.insert(p.local.0.clone(), super::paths::Handle { root: params[j].local.0.clone(), steps: Vec::new() });
                continue;
            }
            let Some((c, _)) = pos_list_root(&p.ty) else { continue };
            let r = format!("__pr{i}_");
            let t = self.ty(&c);
            out.push(format!("{r}: &mut {t}"));
            self.f.kinds.insert(r.clone(), super::body::Kind::RefMut);
            self.f.pos_lists.insert(p.local.0.clone(), super::paths::Handle { root: r, steps: Vec::new() });
        }
        out
    }

    /// The text of a root handle, borrowed for a hidden root argument.
    pub fn root_arg(&mut self, h: &super::paths::Handle, mutable: bool) -> String {
        if h.steps.is_empty() {
            self.proj_root(&h.root, mutable)
        } else {
            let place = self.render_path(&h.root, &h.steps, mutable);
            if mutable { format!("&mut {place}") } else { format!("&{place}") }
        }
    }

    /// [rs-pos-list] The list of positions an argument reads, if any: its
    /// local, looking through the conversions a call wraps it in.
    pub fn pos_list_arg(&self, a: &salvo_core::ir::Expr) -> Option<String> {
        let a = a.through_arm();
        use salvo_core::ir::ExprKind;
        let mut a = a;
        while let ExprKind::DropMut { value } | ExprKind::BorrowAs { value, .. } | ExprKind::Rewrap { value, .. } | ExprKind::UnwrapArm { value } | ExprKind::WrapArm { value } = &a.kind {
            a = value;
        }
        match &a.through_arm().kind {
            ExprKind::Read { place, .. } if place.steps.is_empty() && self.f.pos_lists.contains_key(&place.root.0) => Some(place.root.0.clone()),
            _ => None,
        }
    }
}

/// [rs-iter-place] How a walk of positions is held.
#[derive(Clone, Debug)]
pub enum WalkShape {
    /// Over a list it owns the elements of: the walk struct with its view
    /// of the list detached (see [`Detach`]), each step lent the list.
    Detached(Detach),
    /// Over a list of positions: the walk borrows that list, and each step
    /// copies the position it answers out.
    Stored,
}

/// [rs-iter-place] A walk struct held apart from the list it walks: its
/// fields viewing the list (`items: List<T> in l`) point at an empty
/// list between steps, and each step makes the struct again over the list
/// for that step only, its other fields (scalars: `at`) carried in and back.
#[derive(Clone, Debug)]
pub struct Detach {
    /// The struct's Rust path (`crate::std_core_list::ListIter`).
    pub path: String,
    /// The fields viewing the list, and the others, by Rust name.
    pub views: Vec<String>,
    pub state: Vec<String>,
    /// Whether the maker takes its list's elements' hidden root
    /// (`iter(&squad, &())`, a slot over them), or none (`iter(&squad)`).
    pub hidden: bool,
}

impl Detach {
    /// The struct over `list` (a borrow of the list) with `from`'s state.
    pub fn over(&self, list: &str, from: &str) -> String {
        let fields: Vec<String> = self.views.iter().map(|v| format!("{v}: {list}")).chain(self.state.iter().map(|s| format!("{s}: {from}.{s}"))).collect();
        format!("{} {{ {} }}", self.path, fields.join(", "))
    }

    /// The statements writing `from`'s state back into `to`.
    pub fn back(&self, from: &str, to: &str) -> String {
        self.state.iter().map(|s| format!("{to}.{s} = {from}.{s};")).collect::<Vec<_>>().join(" ")
    }
}

/// [rs-iter-place] Re-arms a step's answer (`Emitted X | Finished`, `ret`
/// its type) with the emitted element mapped by `map` (the bound name
/// `__e_`); `None` when the step answers another shape.
pub(crate) fn map_emitted(ret: &Ty, code: &str, map: &str) -> Option<String> {
    let Ty::Union(arms) = ret.strip_quals() else { return None };
    let fin = arms.iter().position(|a| matches!(a.strip_quals(), Ty::Named { name, .. } if name == "Finished"))?;
    if arms.len() != 2 || !arms[1 - fin].is_proj() {
        return None;
    }
    let (e, f) = (2 - fin, fin + 1);
    Some(format!("match {code} {{ crate::unions::Union2::U{e}(__e_) => crate::unions::Union2::U{e}({map}), crate::unions::Union2::U{f}(__f_) => crate::unions::Union2::U{f}(__f_) }}"))
}

/// [rs-iter-place] [iter-hands-out] Whether `g` can step a walk held as
/// positions: a step (`Emitted T | Finished`) handing out places through
/// its one written parameter (past its effect pack, which does not mention
/// what it walks), of a type generic in what it walks
/// (`ListIter<T>`, `Filtering<It, T>`), so it steps a walk of positions as
/// it steps one of elements, whatever it is called.
pub(crate) fn steps_positions(g: &FnDecl) -> bool {
    let e = g.effect_params;
    // A step's shape, `Emitted T | Finished`: what a walk's steps are
    // tested and narrowed as.
    let stepped = matches!(g.ret.strip_quals(), Ty::Union(arms) if arms.iter().any(|a| matches!(a.strip_quals(), Ty::Named { name, .. } if name == "Finished")));
    if g.hands_out_places != Some(e) || g.params.len() != e + 1 || !stepped {
        return false;
    }
    let Ty::Named { args, .. } = g.params[e].ty.strip_quals() else { return false };
    // An effect over what it walks would be instantiated at positions too.
    args.first().and_then(|a| g.type_params.iter().find(|t| !t.effect && is_bare_var(a, &t.name))).is_some_and(|v| !g.params[..e].iter().any(|p| mentions(&p.ty, &v.name)))
}

/// [rs-slot-root] Whether `arg` is a lambda answering its last parameter as
/// it is, reading and doing nothing else (`(q) -> q`, or a block whose only
/// content is that tail).
fn answers_its_element(arg: &salvo_core::ir::Expr) -> bool {
    let arg = arg.through_arm();
    use salvo_core::ir::ExprKind;
    let ExprKind::Lambda { params, body, .. } = &super::body::peel_wrappers(arg).kind else { return false };
    let Some(last) = params.last() else { return false };
    body.stmts.is_empty() && body.value.as_deref().is_some_and(|v| matches!(&super::body::peel_wrappers(v).kind, ExprKind::Read { place, .. } if place.root == last.local && place.steps.is_empty()))
}

/// [rs-iter-place] Whether a walk's type hands out writable places: its
/// element is `Mut` (`Mut ListIter<Mut Player>`).
fn walks_writable(t: &Ty) -> bool {
    matches!(t.strip_quals(), Ty::Named { args, .. } if args.first().is_some_and(|a| a.quals().iter().any(|q| q.name == "Mut")))
}

impl<'a, 'p> ModuleEmitter<'a, 'p> {
    /// [rs-iter-place] [iter-hands-out] Whether `g` makes a walk positions
    /// can stand in for its list in: one lent parameter, a list of a type
    /// parameter's elements (`list: List<T in ?root>`), answering a
    /// struct of one root, that list, over the same type parameter (`-> Mut
    /// ListIter<T in ?root>(list)`), whose fields either view the list
    /// (`items: List<T> in l`) or are scalars ([`Detach`]). Generic in
    /// what it walks, it walks positions as it walks elements, whatever it
    /// is called: std's `iter`, `reversed`, `enumerate` and a walk of the
    /// program's own alike.
    pub(crate) fn walk_maker(&self, g: &FnDecl) -> Option<Detach> {
        if g.effect_params != 0 || g.implicit_params != 0 || g.params.len() != 1 || g.params[0].mode != PassMode::Lent {
            return None;
        }
        let Ty::Named { name, args, .. } = g.params[0].ty.strip_quals() else { return None };
        if name != "List" || args.len() != 1 {
            return None;
        }
        let v = g.type_params.iter().find(|t| !t.effect && is_bare_var(&args[0], &t.name))?;
        // Rendered as any fn rooted over its list's elements: the list, then
        // its hidden root (`iter(&squad, &())`) [rs-canbe-proj]; or, with no
        // slot over them (`list: List<T>`), the list alone ([rs-generic-proj]:
        // the elements are what the caller holds, positions included).
        let rooted = self.rooted_vars(g);
        let hidden = matches!(rooted.as_slice(), [r] if r.lists == [0]);
        // Called `uiter::<usize>(&hurt)` over positions: one type parameter.
        let unslotted = rooted.is_empty() && g.type_params.len() == 1 && !args[0].is_proj() && !self.s.slot_over_var(g, &v.name) && self.bundle_vars_of(g).is_none() && self.hidden_roots(g).is_empty();
        if !hidden && !unslotted {
            return None;
        }
        let Ty::Named { name: s, args: rargs, roots } = g.ret.strip_quals() else { return None };
        if roots.len() != 1 || !rargs.first().is_some_and(|a| is_bare_var(a, &v.name)) || salvo_core::ir::sig::ret_roots(salvo_core::ir::sig::Sig::of(g)) != [0] {
            return None;
        }
        let sd = self.s.struct_decl(s)?;
        let t0 = &sd.type_params.iter().find(|t| !t.effect)?.name;
        if sd.roots.len() != 1 || sd.type_params.iter().filter(|t| !t.effect).count() != 1 {
            return None;
        }
        let (mut views, mut state) = (Vec::new(), Vec::new());
        for f in &sd.fields {
            let n = crate::emit::rs_ident(&f.name);
            if !salvo_core::ir::sig::field_root_slots(sd, f).is_empty() {
                // A projection of type `List<T>` into a `List<T>` with `T`
                // opaque is the list itself; read-only, it is held as a
                // borrow (a writable one would be a position).
                let list = matches!(f.ty.strip_quals(), Ty::Named { name, args, .. } if name == "List" && args.len() == 1 && is_bare_var(&args[0], t0));
                if !list || !f.ty.is_proj() || super::is_mut(&f.ty) {
                    return None;
                }
                views.push(n);
            } else if super::is_copy_ty(&f.ty) && !mentions(&f.ty, t0) {
                state.push(n);
            } else {
                return None;
            }
        }
        if views.is_empty() {
            return None;
        }
        let path = self.type_path(&self.s.key_of(&sd.id, &sd.name));
        Some(Detach { path, views, state, hidden })
    }

    /// [rs-iter-place] Whether `value` makes a walk of a list's places (a
    /// call of a [`walk_maker`](Self::walk_maker)); answers the call, the
    /// list and how the walk detaches from it.
    pub(crate) fn walk_maker_call<'e>(&self, value: &'e salvo_core::ir::Expr) -> Option<(&'e salvo_core::ir::DeclId, &'e salvo_core::ir::Expr, Detach)> {
        let value = value.through_arm();
        use salvo_core::ir::{ExprKind, FnRef};
        let ExprKind::Call { target: FnRef::Decl(id), args, .. } = &super::body::peel_wrappers(value).kind else { return None };
        let d = self.s.fn_decl(id).and_then(|g| self.walk_maker(g))?;
        if args.len() != 1 {
            return None;
        }
        Some((id, &args[0], d))
    }

    /// [rs-iter-place] A step of the walk `it` (its text: a local, or a
    /// closure's `__p1_`) held as `shape`, through `call` (given the walk
    /// argument's text), answering the position by value: over a detached
    /// walk the struct is made again over `list` (a borrow of the list) for
    /// the step only and the answered borrow becomes its index; over a list
    /// of positions the position is copied out. `ret` is the step's result.
    pub(crate) fn step_through(&self, shape: &WalkShape, ret: &Ty, it: &str, list: &str, call: impl FnOnce(&str) -> String) -> Option<String> {
        match shape {
            WalkShape::Detached(d) => {
                let made = d.over(list, it);
                let back = d.back("__w_", it);
                let mapped = map_emitted(ret, "__s_", &format!("crate::seq::index_in({list}, __e_)"))?;
                Some(format!("{{ let mut __w_ = {made}; let __s_ = {}; {back} {mapped} }}", call("&mut __w_")))
            }
            WalkShape::Stored => {
                let step = call(&format!("&mut {it}"));
                // A view holding positions (an `Enumerated` pair) is
                // answered as it is.
                match map_emitted(ret, "__s_", "*__e_") {
                    Some(mapped) => Some(format!("{{ let __s_ = {step}; {mapped} }}")),
                    None => Some(step),
                }
            }
        }
    }

    /// [rs-iter-place] The walks of `b` held as positions: a local bound to
    /// a walk maker's call ([`Self::walk_maker`]) over writable places, read
    /// only as a step's argument ([`steps_positions`]; a `for` over it is
    /// one), whose steps are only tested and narrowed, and whose elements
    /// are written (a field assigned, or lent to a `Mut` parameter; any use
    /// at all over a list of positions) and otherwise only read through,
    /// passed to a call (not a view holding positions), or bound to another
    /// name. Anything else keeps the walk a borrow of its source (and a
    /// write through it refused).
    pub(crate) fn positioned_walks(&self, b: &salvo_core::ir::Block) -> HashSet<String> {
        use salvo_core::ir::{ExprKind, FnRef, Stmt};
        use super::body::{peel_wrappers, walk_block};
        let mut iters: HashSet<String> = HashSet::new();
        // The walks over a list of positions: held as positions even when
        // only read, since a borrow of the list would read positions.
        let mut over_positions: HashSet<String> = HashSet::new();
        walk_block(b, &mut |s| {
            if let Stmt::Let { local, value, .. } = s {
                if let Some(inner) = self.adaptor_chain(value) {
                    iters.insert(local.0.clone());
                    if self.walk_maker_call(inner).is_some_and(|(_, l, _)| super::body::is_pos_list(&l.ty)) {
                        over_positions.insert(local.0.clone());
                    }
                }
            }
        }, &mut |_| {});
        if iters.is_empty() {
            return iters;
        }
        let next_of = |value: &salvo_core::ir::Expr| -> Option<String> {
            let ExprKind::Call { target: FnRef::Decl(id), args, .. } = &value.through_arm().kind else { return None };
            // An adaptor's `next` takes its effect pack first.
            let effects = self.s.fn_decl(id).filter(|g| steps_positions(g))?.effect_params;
            if args.len() != effects + 1 {
                return None;
            }
            match &peel_wrappers(&args[effects]).kind {
                ExprKind::Read { place, .. } if place.steps.is_empty() => Some(place.root.0.clone()),
                _ => None,
            }
        };
        // Each step and element, by the walks it comes from (one name may be
        // bound in several scopes).
        let mut steps: HashMap<String, std::collections::BTreeSet<String>> = HashMap::new();
        let mut elems: HashMap<String, std::collections::BTreeSet<String>> = HashMap::new();
        // The elements that are views holding positions (an `Enumerated`
        // pair), read only through their fields.
        let mut views: HashSet<String> = HashSet::new();
        let size = |m: &HashMap<String, std::collections::BTreeSet<String>>| m.values().map(|v| v.len()).sum::<usize>();
        loop {
            let before = size(&steps) + size(&elems);
            walk_block(b, &mut |s| match s {
                Stmt::Let { local, value, .. } => {
                    if let Some(it) = next_of(value).filter(|it| iters.contains(it)) {
                        steps.entry(local.0.clone()).or_default().insert(it);
                    } else if let ExprKind::Read { place, .. } = &peel_wrappers(value).kind {
                        if let Some(its) = elems.get(&place.root.0).filter(|_| place.steps.is_empty()).cloned() {
                            elems.entry(local.0.clone()).or_default().extend(its);
                            if views.contains(&place.root.0) {
                                views.insert(local.0.clone());
                            }
                        }
                    }
                }
                Stmt::Narrow { local, from, ty, .. } if from.steps.is_empty() => {
                    if let Some(its) = steps.get(&from.root.0).cloned() {
                        elems.entry(local.0.clone()).or_default().extend(its);
                        if !ty.is_proj() {
                            views.insert(local.0.clone());
                        }
                    }
                }
                _ => {}
            }, &mut |_| {});
            if size(&steps) + size(&elems) == before {
                break;
            }
        }
        let bad: std::cell::RefCell<HashSet<String>> = Default::default();
        let written: std::cell::RefCell<HashSet<String>> = Default::default();
        // Reads of each name, all and the allowed ones.
        let all: std::cell::RefCell<HashMap<String, usize>> = Default::default();
        let ok: std::cell::RefCell<HashMap<String, usize>> = Default::default();
        let origin = |n: &str| -> Vec<String> {
            let mut out: Vec<String> = iters.get(n).cloned().into_iter().collect();
            out.extend(steps.get(n).into_iter().flatten().cloned());
            out.extend(elems.get(n).into_iter().flatten().cloned());
            out
        };
        let decls = &self.s.decls;
        walk_block(b, &mut |s| match s {
            Stmt::Let { value, .. } => {
                if let Some(it) = next_of(value) {
                    *ok.borrow_mut().entry(it).or_default() += 1;
                } else if let ExprKind::Read { place, .. } = &peel_wrappers(value).kind {
                    if place.steps.is_empty() && elems.contains_key(&place.root.0) {
                        *ok.borrow_mut().entry(place.root.0.clone()).or_default() += 1;
                    }
                }
            }
            Stmt::Assign { place, .. } => {
                if let Some(its) = elems.get(&place.root.0) {
                    if place.steps.is_empty() {
                        bad.borrow_mut().extend(its.iter().cloned());
                    } else {
                        written.borrow_mut().extend(its.iter().cloned());
                    }
                }
                if iters.contains(&place.root.0) || steps.contains_key(&place.root.0) {
                    bad.borrow_mut().extend(origin(&place.root.0));
                }
            }
            _ => {}
        }, &mut |e| match &e.kind {
            ExprKind::Read { place, .. } => {
                if !origin(&place.root.0).is_empty() {
                    *all.borrow_mut().entry(place.root.0.clone()).or_default() += 1;
                    if !place.steps.is_empty() && elems.contains_key(&place.root.0) {
                        *ok.borrow_mut().entry(place.root.0.clone()).or_default() += 1;
                    }
                }
            }
            ExprKind::Switch { subject, .. } | ExprKind::Test { subject, .. } => {
                if let ExprKind::Read { place, .. } = &subject.through_arm().kind {
                    if place.steps.is_empty() && steps.contains_key(&place.root.0) {
                        *ok.borrow_mut().entry(place.root.0.clone()).or_default() += 1;
                    }
                }
            }
            ExprKind::Call { target: FnRef::Decl(id), args, .. } => {
                for (i, a) in args.iter().enumerate() {
                    let ExprKind::Read { place, .. } = &peel_wrappers(a).kind else { continue };
                    if !place.steps.is_empty() {
                        continue;
                    }
                    // [rs-root-bundle] A walk handed to a bundled fn that
                    // writes through its elements (`each_mut(it, f)`).
                    if iters.contains(&place.root.0) {
                        if let Some(g) = self.s.fn_decl(id).filter(|g| self.walk_param(g) == Some(i) && self.bundled_fn(g) && self.bundled_fn_mut(g)) {
                            let _ = g;
                            *ok.borrow_mut().entry(place.root.0.clone()).or_default() += 1;
                            written.borrow_mut().insert(place.root.0.clone());
                        }
                    }
                    if let Some(its) = elems.get(&place.root.0) {
                        *ok.borrow_mut().entry(place.root.0.clone()).or_default() += 1;
                        if views.contains(&place.root.0) {
                            // A pair holding a position, where the callee
                            // expects one holding the element.
                            bad.borrow_mut().extend(its.iter().cloned());
                        }
                        let lends_mut = decls.get(id).and_then(|d| match d {
                            salvo_core::ir::Decl::Fn(f) => f.params.get(i).map(|p| p.mode == PassMode::LentMut),
                            _ => None,
                        });
                        match lends_mut {
                            Some(true) => written.borrow_mut().extend(its.iter().cloned()),
                            Some(false) => {}
                            None => bad.borrow_mut().extend(its.iter().cloned()),
                        }
                    }
                }
            }
            ExprKind::Lambda { params, body, .. } => {
                walk_block(body, &mut |_| {}, &mut |x| {
                    if let ExprKind::Read { place, .. } = &x.through_arm().kind {
                        if params.iter().any(|p| p.local == place.root) {
                            return;
                        }
                        bad.borrow_mut().extend(origin(&place.root.0));
                    }
                });
            }
            _ => {}
        });
        for (n, k) in all.borrow().iter() {
            if ok.borrow().get(n).copied().unwrap_or(0) < *k {
                bad.borrow_mut().extend(origin(n));
            }
        }
        let (written, bad) = (written.into_inner(), bad.into_inner());
        iters.into_iter().filter(|it| (written.contains(it) || over_positions.contains(it)) && !bad.contains(it)).collect()
    }
}

impl<'a, 'p> ModuleEmitter<'a, 'p> {
    /// [rs-iter-place] A `let` of a walk held as positions, of one of its
    /// steps, or of another name for one of its elements: the walk as
    /// [`Self::walk_source`] makes it, each step as [`Self::step_through`]
    /// takes it (a position, by value), and the element a handle into the
    /// root at it (`squad[__emitted__3_].hp`).
    pub(crate) fn positioned_let(&mut self, local: &salvo_core::ir::Local, ty: &Ty, value: &salvo_core::ir::Expr, indent: usize) -> Option<String> {
        let value = value.through_arm();
        use salvo_core::ir::{ExprKind, FnRef};
        let pad = "    ".repeat(indent);
        let n = super::body::rs_local(&local.0);
        if self.f.pos_walks.contains(&local.0) {
            // [rs-root-bundle] An adaptor over a walk of positions: rendered
            // positioned, its positions bound ahead of it.
            if self.walk_maker_call(value).is_none() {
                let inner = self.adaptor_chain(value)?.clone();
                let (h, _) = self.walk_root(&inner, indent)?;
                self.f.force_pos.insert(super::body::peel_wrappers(value) as *const salvo_core::ir::Expr as usize);
                let v = self.value(value, indent);
                let binds: String = std::mem::take(&mut self.f.walk_binds).into_iter().map(|b| format!("{pad}{b}\n")).collect();
                self.f.tys.insert(local.0.clone(), ty.clone());
                self.f.kinds.insert(local.0.clone(), super::body::Kind::Owned);
                self.f.pos_iters.insert(local.0.clone(), h);
                return Some(format!("{binds}{pad}let mut {n} = {v};\n"));
            }
            let (_, list, d) = self.walk_maker_call(value)?;
            let list = list.clone();
            let (walk, bind, h, shape) = self.walk_source(value, &list, d, indent)?;
            self.f.tys.insert(local.0.clone(), ty.clone());
            self.f.kinds.insert(local.0.clone(), super::body::Kind::Owned);
            self.f.pos_iters.insert(local.0.clone(), h);
            self.f.pos_shapes.insert(local.0.clone(), shape);
            let bind = bind.map(|b| format!("{pad}{b}\n")).unwrap_or_default();
            return Some(format!("{bind}{pad}let mut {n} = {walk};\n"));
        }
        let pv = super::body::peel_wrappers(value);
        if let ExprKind::Call { target: FnRef::Decl(id), args, .. } = &pv.through_arm().kind {
            let effects = self.s.fn_decl(id).map(|g| g.effect_params).unwrap_or(0);
            if self.s.fn_decl(id).is_some_and(steps_positions) && args.len() == effects + 1 {
                if let ExprKind::Read { place, .. } = &super::body::peel_wrappers(&args[effects]).kind {
                    if let Some(h) = self.f.pos_iters.get(&place.root.0).cloned().filter(|_| place.steps.is_empty()) {
                        let it = super::body::rs_local(&place.root.0);
                        let path = self.fn_path(id);
                        self.f.tys.insert(local.0.clone(), ty.clone());
                        self.f.kinds.insert(local.0.clone(), super::body::Kind::Owned);
                        self.f.pos_steps.insert(local.0.clone(), h.clone());
                        // [rs-root-bundle] An adaptor's `next` takes its
                        // effect pack first and the root as its bundle.
                        let g = self.s.fn_decl(id).filter(|g| self.bundled_fn(g));
                        let Some(g) = g else {
                            // A step of the walk itself, answering the position.
                            let Some(shape) = self.f.pos_shapes.get(&place.root.0).cloned() else {
                                return Some(format!("{pad}let mut {n} = {path}(&mut {it});\n"));
                            };
                            let ret = self.s.fn_decl(id).map(|g| g.ret.clone()).unwrap_or(Ty::Unknown);
                            let list = self.root_arg(&h, false);
                            let Some(step) = self.step_through(&shape, &ret, &it, &list, |w| format!("{path}({w})")) else {
                                self.error(super::super::messages::rs_iter_place_unsupported());
                                return Some(String::new());
                            };
                            return Some(format!("{pad}let mut {n} = {step};\n"));
                        };
                        let ps = self.fn_params(g);
                        let (lets, mut a) = self.call_args(&ps[..effects], &args[..effects], indent);
                        a.push(format!("&mut {it}"));
                        let r = self.root_arg(&h, self.bundled_fn_mut(g));
                        a.push(r);
                        let call = format!("{path}({})", a.join(", "));
                        let call = if lets.is_empty() { call } else { format!("{{ {} {call} }}", lets.join(" ")) };
                        return Some(format!("{pad}let mut {n} = {call};\n"));
                    }
                }
            }
        }
        if let ExprKind::Read { place, .. } = &pv.through_arm().kind {
            if place.steps.is_empty() && self.f.pos_views.contains(&place.root.0) {
                // Another name for a view holding positions: the pair, and
                // its fields resolved as the first name's are.
                let from = super::body::rs_local(&place.root.0);
                let v = self.f.views.get(&from).cloned()?;
                self.f.tys.insert(local.0.clone(), ty.clone());
                self.f.views.insert(n.clone(), v);
                self.f.kinds.insert(local.0.clone(), super::body::Kind::Owned);
                self.f.pos_views.insert(local.0.clone());
                return Some(format!("{pad}let mut {n} = {from};\n"));
            }
            if place.steps.is_empty() {
                if let Some(b) = self.f.pos_elems.get(&place.root.0).cloned() {
                    self.f.tys.insert(local.0.clone(), ty.clone());
                    self.f.pos_elems.insert(local.0.clone(), b.clone());
                    self.bind_handle(&local.0, super::paths::HandleBinding::Total(b));
                    return Some(String::new());
                }
            }
        }
        None
    }

    /// [rs-iter-place] A name bound anew is no longer a walk's.
    pub(crate) fn forget_walk(&mut self, name: &str) {
        self.f.pos_iters.remove(name);
        self.f.pos_steps.remove(name);
        self.f.pos_shapes.remove(name);
        if self.f.pos_views.remove(name) {
            self.f.views.remove(&super::body::rs_local(name));
        }
        if self.f.pos_elems.remove(name).is_some() {
            self.f.ref_handles.remove(name);
        }
    }

    /// [rs-iter-place] Binds the narrowed step `local` (a position, by
    /// value) as a handle into the walk's root at it; or, when the step
    /// answers a view holding positions (`Enumerated { index, elem }` over a
    /// list of positions), as that view, each of its fields into the root
    /// resolved there (`squad[*e.elem]`).
    pub(crate) fn bind_pos_elem(&mut self, local: &str, root: super::paths::Handle, ty: &Ty) -> bool {
        if !ty.is_proj() {
            let Some(sd) = (match ty.strip_quals() {
                Ty::Named { name, .. } => self.s.struct_decl(name),
                _ => None,
            }) else { return false };
            let Some((c, el)) = pos_list_root(ty) else { return false };
            let Ok(pt) = self.s.path_ty(&c, &el) else { return false };
            let t0 = sd.type_params.iter().find(|t| !t.effect).map(|t| t.name.clone()).unwrap_or_default();
            let mut fields = Vec::new();
            for f in &sd.fields {
                if salvo_core::ir::sig::field_root_slots(sd, f).is_empty() {
                    continue;
                }
                if !f.ty.is_proj() || !is_bare_var(&f.ty, &t0) {
                    return false;
                }
                fields.push((f.name.clone(), pt.clone()));
            }
            let name = sd.name.clone();
            let n = super::body::rs_local(local);
            self.f.views.insert(n, super::views::ViewBinding { roots: vec![root], fields, name, deref: true });
            self.f.pos_views.insert(local.to_string());
            return true;
        }
        let mut steps = root.steps.clone();
        steps.push(super::paths::SStep::Dyn(super::paths::PStep::Index, super::body::rs_local(local)));
        let h = super::paths::Handle { root: root.root.clone(), steps };
        self.f.pos_elems.insert(local.to_string(), h.clone());
        self.bind_handle(local, super::paths::HandleBinding::Total(h));
        true
    }
}

/// [rs-iter-place] [rs-root-bundle] A walk of writable places handed to a
/// bundled fn (`each_mut(iter(squad), f)`, `filtering(iter(squad), keep)`):
/// the walk is over the positions, the root is the call's bundle, and each
/// callback over the elements is wrapped at the call to resolve them there.
#[derive(Clone, Debug)]
pub struct WalkCall {
    /// The parameter given the walk, and how the walk is made.
    pub idx: usize,
    pub walk: WalkArg,
    /// The element's type parameter, the root and the element.
    pub t_var: String,
    pub root: super::paths::Handle,
    pub elem: Ty,
    /// The `?Next` fills: the parameter, the `next` they call, how many
    /// parameters the fill takes, and the effect packs the fill hands the
    /// `next` (by the fill's parameter it reads, or rendered).
    pub fills: Vec<(usize, salvo_core::ir::DeclId, usize, Vec<Result<usize, String>>)>,
    /// The callbacks over the elements.
    pub callbacks: Vec<usize>,
    /// [rs-slot-root] Of those, the ones answering places in the walk's root
    /// ([`ModuleEmitter::answers_source_places`]), rendered as positions.
    pub answers: Vec<usize>,
    /// Whether the callee lends its bundle writable.
    pub mutable: bool,
    /// Whether the caller holds the walk as positions (a bound walk, or an
    /// adaptor given to another positioned call): the positions' binding
    /// goes ahead of the statement, not inside the call.
    pub forced: bool,
}

/// [rs-iter-place] How a positioned call's walk argument is made.
#[derive(Clone, Debug)]
pub enum WalkArg {
    /// A walk maker's call (`iter(xs)`), made here (see
    /// [`ModuleEmitter::walk_source`]), with what is bound ahead of it.
    Make { walk: String, bind: Option<String>, shape: WalkShape },
    /// A local walk held as positions already.
    Local(String),
    /// An adaptor over such a walk, rendered positioned by its own call.
    Adaptor,
}

/// [rs-iter-place] Where a positioned walk's elements come from.
enum WalkSrc<'e> {
    /// The maker's call, its list and how the walk detaches from it.
    Make(&'e salvo_core::ir::Expr, &'e salvo_core::ir::Expr, Detach),
    Local(String),
    Adaptor(&'e salvo_core::ir::Expr),
}

impl<'a, 'p> ModuleEmitter<'a, 'p> {
    /// [rs-iter-place] The innermost walk of an adaptor chain over writable
    /// places (`taking(filtering(iter(squad), …), 2)` is `iter(squad)`), or
    /// a walk itself.
    pub(crate) fn adaptor_chain<'e>(&self, value: &'e salvo_core::ir::Expr) -> Option<&'e salvo_core::ir::Expr> {
        let value = value.through_arm();
        use salvo_core::ir::{ExprKind, FnRef};
        let v = super::body::peel_wrappers(value);
        if self.walk_maker_call(v).is_some() {
            return walks_writable(&v.ty).then_some(v);
        }
        let ExprKind::Call { target: FnRef::Decl(id), args, .. } = &v.through_arm().kind else { return None };
        let g = self.s.fn_decl(id)?;
        if !self.bundled_fn(g) || !self.names_bundled(&g.ret) {
            return None;
        }
        // Only an adaptor handing out its source's elements (`filtering`,
        // `taking`): its result's element is the type parameter its source's
        // step answers. One answering values of its own (a pair) is not;
        // `mapping`'s callback answering places in the elements' root
        // ([`Self::answers_source_places`]) hands out the source's elements.
        let vars: Vec<&str> = g.type_params.iter().filter(|t| !t.effect).map(|t| t.name.as_str()).collect();
        let answers_places = self.answers_source_places(g, &v.ty);
        let makes_values = g.params.iter().any(|p| {
            let t = self.s.unalias(&p.ty);
            matches!(t.strip_quals(), Ty::Fn { ret, .. } if !super::bundle::is_step(&t) && vars.iter().any(|v| mentions(ret, v)) && !answers_places.as_deref().is_some_and(|u| is_bare_var(ret, u)))
        });
        let source_elem = g.params.iter().find_map(|p| {
            let t = self.s.unalias(&p.ty);
            let Ty::Fn { ret, .. } = t.strip_quals() else { return None };
            if !super::bundle::is_step(&t) {
                return None;
            }
            let Ty::Union(arms) = ret.strip_quals() else { return None };
            arms.iter().find(|a| !matches!(a.strip_quals(), Ty::Named { name, .. } if name == "Finished")).and_then(|a| match a.strip_quals() {
                Ty::Named { name, args, .. } if name == "Emitted" => args.first().cloned(),
                x @ (Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. }) => Some(x.clone()),
                x => Some(x.clone()),
            })
        });
        let passes_through = match (&source_elem, g.ret.strip_quals()) {
            (Some(e), Ty::Named { args, .. }) => args.get(1).is_some_and(|x| x.strip_quals() == e.strip_quals() && vars.iter().any(|v| super::rooted::is_bare_var(x, v))),
            _ => false,
        };
        if makes_values || !passes_through {
            return None;
        }
        self.adaptor_chain(args.get(self.walk_param(g)?)?)
    }

    /// [rs-slot-root] [proj-struct-rooted-field] The type variable an
    /// adaptor's callback answers places in, when the call puts them in the
    /// root its source's elements are in: `mapping`'s `f: (x: T in ?e)
    /// -> U in ?u` at a call whose result is `Mapping<It, Mut Player, Mut
    /// Player>(squad, squad, squad)` (the identity mapping). The callback's
    /// answer is then a place in the bundle the source's elements resolve
    /// in, rendered as its position ([`Self::render_walk_call`]). Elsewhere
    /// (`?u := None`, or a root apart from the elements') `None`.
    pub(crate) fn answers_source_places(&self, g: &FnDecl, call_ty: &Ty) -> Option<String> {
        let Ty::Named { name, roots, args } = call_ty.strip_quals() else { return None };
        let Ty::Named { name: gname, args: gargs, .. } = g.ret.strip_quals() else { return None };
        if name != gname || args.len() != gargs.len() {
            return None;
        }
        // The struct's variables under handed roots, as the result writes
        // them: the elements' (`T`, which the step answers) first, then
        // the one a callback answers (`U`).
        let over = self.s.slotted.handed_over(name);
        let [(re, vt), (ru, vu)] = over else { return None };
        let Ty::Var(u) = gargs.get(*vu)?.strip_quals() else { return None };
        let held = |i: usize| match roots.get(i) {
            Some(Ty::Link(rs)) if !rs.is_empty() => Some(rs.clone()),
            _ => None,
        };
        // The same type at both, in the same root.
        (args.get(*vt)?.strip_quals() == args.get(*vu)?.strip_quals() && held(*re).is_some() && held(*re) == held(*ru)).then(|| u.clone())
    }

    /// [rs-slot-root] Whether a call of `g` typed `call_ty` puts the type
    /// variable `var` under a handed root that holds a place (`Mapping`'s
    /// `U` at `u := bench`); `false` where it holds none (`u := None`).
    fn call_root_of_var(&self, g: &FnDecl, call_ty: &Ty, var: &str) -> bool {
        let (Ty::Named { name, roots, .. }, Ty::Named { args: gargs, .. }) = (call_ty.strip_quals(), g.ret.strip_quals()) else { return false };
        self.s.slotted.handed_over(name).iter().any(|(ri, vi)| gargs.get(*vi).is_some_and(|a| is_bare_var(a, var)) && matches!(roots.get(*ri), Some(Ty::Link(rs)) if !rs.is_empty()))
    }

    fn walk_src<'e>(&self, a: &'e salvo_core::ir::Expr) -> Option<WalkSrc<'e>> {
        let a = a.through_arm();
        use salvo_core::ir::ExprKind;
        let v = super::body::peel_wrappers(a);
        if let Some((_, list, d)) = self.walk_maker_call(v) {
            return walks_writable(&v.ty).then_some(WalkSrc::Make(v, list, d));
        }
        if let ExprKind::Read { place, .. } = &v.through_arm().kind {
            if place.steps.is_empty() && self.f.pos_iters.contains_key(&place.root.0) {
                return Some(WalkSrc::Local(place.root.0.clone()));
            }
            return None;
        }
        self.adaptor_chain(v).map(|_| WalkSrc::Adaptor(v))
    }

    /// [rs-iter-place] The root and element of a positioned walk argument.
    fn walk_root(&mut self, a: &salvo_core::ir::Expr, indent: usize) -> Option<(super::paths::Handle, Ty)> {
        let a = a.through_arm();
        let elem_of = |t: &Ty| match salvo_core::ir::build::refs::storage(t).strip_quals() {
            Ty::Named { args: xs, .. } => xs.first().map(salvo_core::ir::build::refs::storage).unwrap_or(Ty::Unknown),
            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => Ty::Unknown,
            _ => Ty::Unknown,
        };
        match self.walk_src(a)? {
            WalkSrc::Make(_, list, _) => {
                let elem = elem_of(&list.ty);
                if let Some(l) = self.pos_list_arg(list) {
                    return Some((self.f.pos_lists.get(&l).cloned()?, elem));
                }
                let mut pre = Vec::new();
                let h = self.anchor_handle(list, indent, &mut pre).filter(|_| pre.is_empty())?;
                Some((self.norm_handle(h), elem))
            }
            WalkSrc::Local(n) => {
                let h = self.f.pos_iters.get(&n).cloned()?;
                let t = self.f.tys.get(&n).cloned().unwrap_or(Ty::Unknown);
                Some((h, elem_of(&t)))
            }
            WalkSrc::Adaptor(v) => {
                let inner = self.adaptor_chain(v)?.clone();
                self.walk_root(&inner, indent)
            }
        }
    }

    /// [rs-iter-place] [rs-root-bundle] How a walk of writable places
    /// reaches `f` (see [`WalkCall`]): `None` when no argument is one, or
    /// (unless `forced`, for a walk the caller holds as positions) no
    /// callback over its elements writes them, so the call renders as any
    /// other; else the call's shape or why it cannot be rendered.
    pub fn walk_call(&mut self, f: &FnDecl, ps: &[Param], args: &[salvo_core::ir::Expr], call_ty: &Ty, forced: bool, indent: usize) -> Option<Result<WalkCall, &'static str>> {
        use salvo_core::ir::ExprKind;
        let idx = self.walk_param(f).filter(|&i| args.get(i).is_some_and(|a| self.walk_src(a).is_some()))?;
        if self.bundle_vars_of(f).is_none() {
            return None;
        }
        let it_var = f.type_params.iter().find(|t| !t.effect && is_bare_var(&ps[idx].ty, &t.name)).map(|t| t.name.clone())?;
        let mut fills = Vec::new();
        let mut callbacks = Vec::new();
        let mut answers: Vec<usize> = Vec::new();
        let mut writes = false;
        let mut why: Option<&'static str> = None;
        // The element: what the fill's step answers besides `Finished`.
        let mut t_var: Option<String> = None;
        for p in ps.iter().skip(f.effect_params) {
            let t = self.s.unalias(&p.ty);
            if !super::bundle::is_step(&t) || !mentions(&t, &it_var) {
                continue;
            }
            if let Ty::Fn { ret, .. } = t.strip_quals() {
                t_var = f.type_params.iter().find(|tp| !tp.effect && tp.name != it_var && mentions(ret, &tp.name)).map(|tp| tp.name.clone());
            }
        }
        let t_var = t_var?;
        for (j, p) in ps.iter().enumerate().skip(f.effect_params) {
            if j == idx {
                continue;
            }
            let t = self.s.unalias(&p.ty);
            let over_it = mentions(&t, &it_var);
            let over_t = mentions(&t, &t_var);
            if !over_it && !over_t {
                continue;
            }
            let Ty::Fn { params, ret, .. } = t.strip_quals() else {
                why = Some("takes the walk, or one of its elements, in another parameter");
                continue;
            };
            if self.s.kept_param(f, j).is_some() || self.s.once_param(f, j) {
                why = Some("keeps a callback over the walk past the call");
                continue;
            }
            if over_it {
                // A `?Next` fill: `(e, it) -> next(it)`.
                let fill = self.fill_step(&t, &args[j], indent).map(|(nid, n, fx)| (j, nid, n, fx));
                match fill {
                    Some(x) => fills.push(x),
                    None => why = Some("steps the walk other than by a step of it"),
                }
                continue;
            }
            if mentions(ret, &t_var) {
                why = Some("has a callback answer an element");
                continue;
            }
            // [rs-slot-root] A callback answering places under a handed root
            // (`mapping`'s `U in ?u`): in the elements' root, its answer
            // is rendered as the position ([`Self::render_walk_call`]); in
            // another, the bundle holds one root only.
            let answered = f.type_params.iter().find(|tp| !tp.effect && is_bare_var(ret, &tp.name) && self.s.slot_over_var(f, &tp.name)).map(|tp| tp.name.clone());
            if let Some(v) = &answered {
                if self.answers_source_places(f, call_ty).as_deref() == Some(v.as_str()) {
                    // Only a lambda answering the element it is given, which
                    // then is the position it was handed.
                    if !answers_its_element(&args[j]) {
                        why = Some("has a callback answer a place other than the element it is given");
                        continue;
                    }
                    answers.push(j);
                } else if self.call_root_of_var(f, call_ty, v) {
                    why = Some("has a callback answer a place other than the element it is given");
                    continue;
                }
            }
            for (k, x) in params.iter().enumerate() {
                if !mentions(x, &t_var) {
                    continue;
                }
                if !is_bare_var(x, &t_var) {
                    why = Some("hands a callback something other than an element");
                }
                match fn_ty_param_mode(t.strip_quals(), k) {
                    PassMode::LentMut => writes = true,
                    PassMode::Lent => {}
                    PassMode::Moved => why = Some("moves an element into a callback"),
                }
            }
            callbacks.push(j);
        }
        if !writes && !forced {
            return None;
        }
        if let Some(why) = why {
            return Some(Err(why));
        }
        if (mentions(&f.ret, &it_var) || mentions(&f.ret, &t_var)) && !self.names_bundled(&f.ret) {
            return Some(Err("answers the walk, or its elements"));
        }
        if args.iter().enumerate().any(|(i, a)| i != idx && self.walk_src(a).is_some()) {
            return Some(Err("takes a second walk of writable places (two roots in one bundle)"));
        }
        let Some((root, elem)) = self.walk_root(&args[idx], indent) else {
            return Some(Err("walks a list that is not a place"));
        };
        // The root is the call's bundle, so no callback may read it too.
        for a in args {
            if let ExprKind::Lambda { body, .. } = &super::body::peel_wrappers(a).kind {
                let mut reads = false;
                super::body::walk_block(body, &mut |_| {}, &mut |e| {
                    if let ExprKind::Read { place, .. } = &e.through_arm().kind {
                        if super::body::rs_local(&place.root.0) == root.root {
                            reads = true;
                        }
                    }
                });
                if reads {
                    return Some(Err("is handed a callback that reads the walked list itself"));
                }
            }
        }
        let walk = match self.walk_src(&args[idx]) {
            Some(WalkSrc::Make(maker, list, d)) => {
                let (maker, list) = (maker.clone(), list.clone());
                let Some((walk, bind, _, shape)) = self.walk_source(&maker, &list, d, indent) else {
                    return Some(Err("walks a list that is not a place"));
                };
                WalkArg::Make { walk, bind, shape }
            }
            Some(WalkSrc::Local(n)) => WalkArg::Local(n),
            Some(WalkSrc::Adaptor(v)) => {
                self.f.force_pos.insert(v as *const salvo_core::ir::Expr as usize);
                WalkArg::Adaptor
            }
            None => return None,
        };
        let mutable = self.bundled_fn_mut(f);
        if !answers.is_empty() && !root.steps.is_empty() {
            return Some(Err("has a callback answer places in a list reached through a path"));
        }
        Some(Ok(WalkCall { idx, walk, t_var, root, elem, fills, callbacks, answers, mutable, forced }))
    }

    /// [rs-iter-place] A `?Next` fill `arg` of fn type `t` that steps its
    /// walk by a step of it (`(e, it) -> next(it)`, or the step by name):
    /// the step, how many parameters the fill takes, and the effect packs it
    /// hands the step (by the fill's parameter it reads, or rendered).
    pub(crate) fn fill_step(&mut self, t: &Ty, arg: &salvo_core::ir::Expr, indent: usize) -> Option<(salvo_core::ir::DeclId, usize, Vec<Result<usize, String>>)> {
        let arg = arg.through_arm();
        use salvo_core::ir::{ExprKind, FnRef};
        match &super::body::peel_wrappers(arg).kind {
            ExprKind::Lambda { params: lps, body, .. } => {
                let last = lps.last().map(|x| x.local.0.clone());
                let call = body.value.as_deref().or(match body.stmts.as_slice() {
                    [salvo_core::ir::Stmt::Expr(e)] | [salvo_core::ir::Stmt::Return(Some(e), _)] => Some(e),
                    _ => None,
                });
                match call.map(|c| &super::body::peel_wrappers(c).kind) {
                    Some(ExprKind::Call { target: FnRef::Decl(nid), args: nargs, .. })
                        if self.s.fn_decl(nid).is_some_and(steps_positions) && nargs.last().is_some_and(|x| matches!(&super::body::peel_wrappers(x).kind, ExprKind::Read { place, .. } if place.steps.is_empty() && Some(&place.root.0) == last.as_ref())) =>
                    {
                        let (nid, nargs, lps) = (nid.clone(), nargs.clone(), lps.clone());
                        let fx: Vec<Result<usize, String>> = nargs[..nargs.len() - 1]
                            .iter()
                            .map(|x| match &super::body::peel_wrappers(x).kind {
                                ExprKind::Read { place, .. } if place.steps.is_empty() && lps.iter().any(|p| p.local == place.root) => Ok(lps.iter().position(|p| p.local == place.root).unwrap_or(0)),
                                _ => Err(format!("&{}", self.value(x, indent))),
                            })
                            .collect();
                        Some((nid, lps.len(), fx))
                    }
                    _ => None,
                }
            }
            // A named step given as it is.
            ExprKind::FnValue(FnRef::Decl(nid)) if self.s.fn_decl(nid).is_some_and(steps_positions) => {
                let n = match t.strip_quals() {
                    Ty::Fn { params, effects, .. } => salvo_core::threaded_effects(effects).len() + params.len(),
                    Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => 1,
                    _ => 1,
                };
                let fx = (0..n.saturating_sub(1)).map(Ok).collect();
                Some((nid.clone(), n, fx))
            }
            _ => None,
        }
    }

    /// [rs-iter-place] [rs-root-bundle] Rewrites a walk call's arguments (see
    /// [`WalkCall`]): the walk over the positions, each `?Next` fill a
    /// closure handing the bundle on, each callback over the elements bound
    /// over the element and handed on inside a closure resolving it in the
    /// bundle, and the root itself as the bundle:
    /// `crate::std_core_seq::each_mut(&(), &mut { let __w_ = crate::std_core_list::iter::<_, (), _>(&squad, &()); … },
    /// &mut |__f0_, __x0_, __b_| __wcb3__(__f0_, crate::seq::Path::resolve(&*__x0_, &mut *__b_)),
    /// &mut |__p0_, __p1_, __b_| { let mut __w_ = crate::std_core_list::ListIter { items: &*__b_, at: (*__p1_).at }; … }, &mut squad)`:
    /// a fill stepping the walk itself steps it as [`Self::step_through`] does.
    pub fn render_walk_call(&mut self, w: &WalkCall, ps: &[Param], lets: &mut Vec<String>, a: &mut Vec<String>) {
        let lend = match ps[w.idx].mode {
            PassMode::LentMut => "&mut ",
            PassMode::Lent => "&",
            PassMode::Moved => "",
        };
        match &w.walk {
            WalkArg::Make { walk, bind, .. } => {
                if let Some(b) = bind {
                    if w.forced {
                        self.f.walk_binds.push(b.clone());
                    } else {
                        lets.insert(0, b.clone());
                    }
                }
                a[w.idx] = format!("{lend}{walk}");
            }
            WalkArg::Local(n) => a[w.idx] = format!("{lend}{}", super::body::rs_local(n)),
            WalkArg::Adaptor => {}
        }
        let shape = match &w.walk {
            WalkArg::Make { shape, .. } => Some(shape.clone()),
            WalkArg::Local(n) => self.f.pos_shapes.get(n).cloned(),
            WalkArg::Adaptor => None,
        };
        for (j, nid, n, fxs) in &w.fills {
            let next = self.fn_path(nid);
            let mut xs: Vec<String> = (0..*n).map(|k| format!("__p{k}_")).collect();
            xs.push("__b_".to_string());
            let it = format!("&mut *__p{}_", n.saturating_sub(1));
            let call = match self.s.fn_decl(nid).filter(|g| self.bundled_fn(g)) {
                Some(g) => {
                    let mut xa: Vec<String> = fxs.iter().take(g.effect_params).map(|x| match x {
                        Ok(k) => format!("__p{k}_"),
                        Err(code) => code.clone(),
                    }).collect();
                    xa.push(it);
                    xa.push(if self.bundled_fn_mut(g) { "&mut *__b_".to_string() } else { "&*__b_".to_string() });
                    format!("{next}({})", xa.join(", "))
                }
                // A step of the walk itself, answering the position: the
                // bundle is the list a detached walk walks.
                None => match (&shape, self.s.fn_decl(nid)) {
                    (Some(shape), Some(g)) => {
                        let held = format!("(*__p{}_)", n.saturating_sub(1));
                        match self.step_through(shape, &g.ret, &held, "&*__b_", |w| format!("{next}({w})")) {
                            Some(step) => step,
                            None => {
                                self.error(super::super::messages::rs_iter_place_unsupported());
                                String::new()
                            }
                        }
                    }
                    _ => format!("{next}({it})"),
                },
            };
            let stored = ps[*j].mode == PassMode::Moved;
            // The fill as the arguments rendered it, bound ahead of the
            // call, is replaced: a closure with no effect, and typed over the
            // elements rather than their positions (rustc could not infer an
            // adaptor's other type arguments from it), so its binding goes.
            let old = a[*j].trim().to_string();
            if old.starts_with("__arg") && old.ends_with("__") {
                let head = format!("let {old} = ");
                lets.retain(|l| !(l.starts_with(&head) && (l[head.len()..].starts_with("move |") || l[head.len()..].starts_with('|'))));
            }
            a[*j] = if stored { format!("move |{}| {call}", xs.join(", ")) } else { format!("&mut |{}| {call}", xs.join(", ")) };
        }
        for &j in &w.callbacks {
            let t = self.s.unalias(&ps[j].ty);
            let Ty::Fn { params, effects, .. } = t.strip_quals() else { continue };
            let cb = self.fresh("wcb");
            let stored = ps[j].mode == PassMode::Moved;
            if w.answers.contains(&j) {
                // [rs-slot-root] A lambda answering the element it is given
                // (the identity mapping), which reads nothing and performs
                // nothing: what it answers is the position it is handed.
                // Over a list root (`walk_call` takes no other), a position
                // is an index.
                let fx = salvo_core::threaded_effects(effects).len();
                let mut xs: Vec<String> = (0..fx).map(|k| format!("__f{k}_")).collect();
                let last = params.len().saturating_sub(1);
                xs.extend((0..params.len()).map(|k| if k == last { format!("__x{k}_: &usize") } else { format!("__x{k}_") }));
                xs.push("__b_".to_string());
                a[j] = if stored { format!("move |{}| *__x{last}_", xs.join(", ")) } else { format!("&mut |{}| *__x{last}_", xs.join(", ")) };
                continue;
            }
            if stored {
                lets.push(format!("let {cb} = {};", a[j]));
            } else {
                let mut subst = self.f.call_subst.clone();
                subst.insert(w.t_var.clone(), w.elem.clone());
                let over = super::decls::subst_ty(&t, &subst);
                let saved = (std::mem::take(&mut self.f.bundle_vars), self.f.callee_bundle.take(), std::mem::take(&mut self.f.extra_roots));
                let over = self.fn_ty(&over, super::decls::FnPos::DynParam);
                (self.f.bundle_vars, self.f.callee_bundle, self.f.extra_roots) = saved;
                lets.push(format!("let {cb}: {over} = {};", a[j]));
            }
            let fx = salvo_core::threaded_effects(effects).len();
            let mut xs = Vec::new();
            let mut call = Vec::new();
            for k in 0..fx {
                xs.push(format!("__f{k}_"));
                call.push(format!("__f{k}_"));
            }
            for (k, x) in params.iter().enumerate() {
                let n = format!("__x{k}_");
                xs.push(n.clone());
                if is_bare_var(x, &w.t_var) {
                    if fn_ty_param_mode(t.strip_quals(), k) == PassMode::LentMut {
                        call.push(format!("crate::seq::Path::resolve(&*{n}, &mut *__b_)"));
                    } else {
                        call.push(format!("crate::seq::Path::resolve_ref(&*{n}, &*__b_)"));
                    }
                } else {
                    call.push(n);
                }
            }
            xs.push("__b_".to_string());
            let call = format!("{cb}({})", call.join(", "));
            a[j] = if stored {
                format!("move |{}| {call}", xs.join(", "))
            } else {
                format!("&mut |{}| {call}", xs.join(", "))
            };
        }
    }
}

impl<'a, 'p> ModuleEmitter<'a, 'p> {
    /// [rs-iter-place] The walk a maker's call `maker` makes over `list`,
    /// held as positions, what is bound ahead of it, the root its positions
    /// are in and how it is held. A list of positions is walked as it is
    /// (`iter::<usize, (), _>(&hurt, &())`, rooted where its positions are);
    /// any other list's walk is made over the list and detached from it, its
    /// view pointing at an empty list bound first:
    /// `let __nil1__ = crate::seq::nil_of(&squad);` and
    /// `{ let __w_ = crate::std_core_list::iter(&squad, &()); crate::std_core_list::ListIter { items: &__nil1__, at: __w_.at } }`.
    /// Nothing is copied: each step lends it the list ([`Self::step_through`]).
    pub(crate) fn walk_source(&mut self, maker: &salvo_core::ir::Expr, list: &salvo_core::ir::Expr, d: Detach, indent: usize) -> Option<(String, Option<String>, super::paths::Handle, WalkShape)> {
        let maker = maker.through_arm();
        let list = list.through_arm();
        use salvo_core::ir::{ExprKind, FnRef};
        let ExprKind::Call { target: FnRef::Decl(id), .. } = &super::body::peel_wrappers(maker).kind else { return None };
        if let Some(l) = self.pos_list_arg(list) {
            let root = self.f.pos_lists.get(&l).cloned()?;
            let path = self.fn_path(id);
            let call = if d.hidden { format!("{path}::<usize, (), _>(&{}, &())", super::body::rs_local(&l)) } else { format!("{path}::<usize>(&{})", super::body::rs_local(&l)) };
            return Some((call, None, root, WalkShape::Stored));
        }
        let mut pre = Vec::new();
        let h = self.anchor_handle(list, indent, &mut pre).filter(|_| pre.is_empty())?;
        let h = self.norm_handle(h);
        // Each position on the way to the list is evaluated once, where the
        // walk is made: the steps and the elements resolve the list again,
        // and an index written while the walk lives must not move them.
        let mut binds = Vec::new();
        let steps = h
            .steps
            .iter()
            .map(|st| {
                let mut once = |code: &String| {
                    let v = self.fresh("wi");
                    binds.push(format!("let {v} = {code};"));
                    v
                };
                match st {
                    super::paths::SStep::Dyn(k, code) => super::paths::SStep::Dyn(k.clone(), once(code)),
                    super::paths::SStep::Opaque(t, code) => super::paths::SStep::Opaque(t.clone(), once(code)),
                    super::paths::SStep::Proj(code) => super::paths::SStep::Proj(once(code)),
                    other => other.clone(),
                }
            })
            .collect();
        let h = super::paths::Handle { root: h.root, steps };
        let place = self.render_path(&h.root, &h.steps, false);
        let nil = self.fresh("nil");
        // The maker over the list as the steps will lend it (its hidden
        // root `()`: the list's elements are its own, [rs-slot-root]).
        let maker = self.fn_path(id);
        let made = if d.hidden { format!("{maker}::<_, (), _>(&{place}, &())") } else { format!("{maker}(&{place})") };
        let walk = format!("{{ let __w_ = {made}; {} }}", d.over(&format!("&{nil}"), "__w_"));
        binds.push(format!("let {nil} = crate::seq::nil_of(&{place});"));
        Some((walk, Some(binds.join(" ")), h, WalkShape::Detached(d)))
    }
}
