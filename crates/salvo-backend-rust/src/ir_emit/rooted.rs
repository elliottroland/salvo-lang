//! [rs-canbe-proj] One shape for a `canbe proj` fn: it is emitted once,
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
    /// alongside. A parameter qualifies when it says `canbe proj`, a list
    /// parameter holds it as its element, and every callback over it can be
    /// rebound: it takes the element bare (`(x: T)`, `(x: Mut T)`, lent),
    /// answers no `T`, and is an ordinary lent callback. Locators render as
    /// their path, and a fn keeping its callbacks takes them `impl Fn`, so
    /// neither is rooted. A writing callback must be the only one over `T`.
    pub fn rooted_vars(&self, f: &FnDecl) -> Vec<Rooted> {
        if f.kind != FnKind::Plain || f.body.is_none() || self.s.is_locator(f) || self.stores_callbacks_pub(f) {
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
        for tp in f.type_params.iter().filter(|t| t.canbe_proj && !t.effect) {
            let v = tp.name.as_str();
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
/// positions are indices into a list of the element (`List<proj(xs) Mut
/// X>` holds indices into the `List<Mut X>` `xs`).
pub fn pos_list_root(t: &Ty) -> Option<(Ty, Ty)> {
    let Ty::Named { args, .. } = t.strip_quals() else { return None };
    let e = salvo_core::ir::build::refs::storage(args.first()?);
    Some((Ty::named_plain("List", vec![e.clone()]), e))
}

impl<'a, 'p> ModuleEmitter<'a, 'p> {
    /// [rs-pos-list] Binds a fn's list-of-places parameters (`ps:
    /// List<proj Mut Player>`, root elided) to their hidden roots, lent
    /// `&mut`; answers the hidden parameters' declarations.
    pub fn bind_pos_list_params(&mut self, params: &[Param]) -> Vec<String> {
        let mut out = Vec::new();
        for (i, p) in params.iter().enumerate() {
            if !super::body::is_pos_list(&p.ty) {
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
        use salvo_core::ir::ExprKind;
        let mut a = a;
        while let ExprKind::DropMut { value } | ExprKind::BorrowAs { value, .. } | ExprKind::Rewrap { value, .. } = &a.kind {
            a = value;
        }
        match &a.kind {
            ExprKind::Read { place, .. } if place.steps.is_empty() && self.f.pos_lists.contains_key(&place.root.0) => Some(place.root.0.clone()),
            _ => None,
        }
    }
}

/// [rs-host-wrap] A host fn's type parameter whose list argument is a list
/// of positions: the host holds the positions as its `T`, opaque, and each
/// callback over `T` is wrapped at the call to resolve them.
#[derive(Clone, Debug)]
pub struct HostPos {
    pub var: String,
    /// The value parameters given the positions (`xs: List<T>`).
    pub lists: Vec<usize>,
    /// The positions' root, and the element they resolve to.
    pub root: super::paths::Handle,
    pub elem: Ty,
    /// Whether a callback writes through an element (`(x: Mut T)`): the
    /// root is then captured `&mut`.
    pub mutable: bool,
}

impl<'a, 'p> ModuleEmitter<'a, 'p> {
    /// [rs-host-wrap] How the lists of positions `pos_args` reach the host
    /// fn `f`, or why the call cannot render them: each must be given to a
    /// `List<T>` of a bare type parameter, every callback over `T` must take
    /// it bare and answer no `T`, no other parameter may hold a `T`, and the
    /// result may hold `T` only as a list of them (positions in the same root).
    pub fn host_positions(&self, f: &FnDecl, ps: &[Param], args: &[salvo_core::ir::Expr], pos_args: &[Option<String>]) -> Result<Vec<HostPos>, &'static str> {
        let mut out: Vec<HostPos> = Vec::new();
        for (i, l) in pos_args.iter().enumerate() {
            let Some(l) = l else { continue };
            let v = list_elem(&ps[i].ty)
                .filter(|e| e.quals().iter().all(|q| q.name == "Mut"))
                .and_then(|e| f.type_params.iter().find(|t| !t.effect && is_bare_var(e, &t.name)))
                .map(|t| t.name.clone())
                .ok_or("takes it as something other than a list of a type parameter")?;
            let root = self.f.pos_lists.get(l).cloned().ok_or("takes it without a known root")?;
            match out.iter_mut().find(|h| h.var == v) {
                Some(h) if h.root.root == root.root && h.root.steps.is_empty() && root.steps.is_empty() => h.lists.push(i),
                Some(_) => return Err("takes lists of positions into two roots as one type parameter"),
                None => {
                    let elem = pos_list_root(&args[i].ty).map(|(_, e)| e).ok_or("takes it without a known element type")?;
                    out.push(HostPos { var: v, lists: vec![i], root, elem, mutable: false })
                }
            }
        }
        let vars: Vec<String> = out.iter().map(|h| h.var.clone()).collect();
        for h in out.iter_mut() {
            let v = h.var.clone();
            let mut callbacks = 0;
            for (i, p) in ps.iter().enumerate().skip(f.effect_params) {
                if h.lists.contains(&i) {
                    continue;
                }
                let ty = self.s.unalias(&p.ty);
                if !mentions(&ty, &v) {
                    continue;
                }
                let Ty::Fn { params, ret, .. } = ty.strip_quals() else {
                    return Err("takes one of its elements, or a value holding them, in another parameter");
                };
                if mentions(ret, &v) || self.s.kept_param(f, i).is_some() || self.s.once_param(f, i) || p.mode == PassMode::Moved {
                    return Err("keeps a callback over its elements, or has one answer an element");
                }
                if vars.iter().filter(|w| mentions(&ty, w)).count() > 1 {
                    return Err("hands one callback elements of two lists of positions");
                }
                callbacks += 1;
                let mut writes = 0;
                for (j, x) in params.iter().enumerate() {
                    if !mentions(x, &v) {
                        continue;
                    }
                    if !is_bare_var(x, &v) || x.is_proj() {
                        return Err("hands a callback something other than an element");
                    }
                    match fn_ty_param_mode(ty.strip_quals(), j) {
                        PassMode::LentMut => writes += 1,
                        PassMode::Lent => {}
                        PassMode::Moved => return Err("moves an element into a callback"),
                    }
                }
                if writes > 1 {
                    return Err("hands one callback two elements to write at once");
                }
                h.mutable |= writes > 0;
            }
            if h.mutable && callbacks > 1 {
                return Err("hands its elements to a writing callback beside another");
            }
            let list_result = matches!(f.ret.strip_quals(), Ty::Named { name, args, .. } if name == "List" && args.first().is_some_and(|a| is_bare_var(a, &v) && a.quals().is_empty()));
            if mentions(&f.ret, &v) && !list_result {
                return Err("answers its elements other than as a list of them");
            }
        }
        Ok(out)
    }

    /// [rs-host-wrap] Wraps each callback argument over `h`'s type
    /// parameter in a closure over the positions, which resolves each
    /// against the root before calling the Salvo callback: `sort_by(&hurt,
    /// &mut |__x0_, __x1_| __hcb1__(__x0_.elem(&*__hr1__), __x1_.elem(&*__hr1__)))`.
    /// The callback is bound ahead of the call, so it must be one whose
    /// evaluation has no effects (a lambda, a named fn, a local): one
    /// computed by a call would run before the arguments written before it.
    pub fn wrap_host_callbacks(&mut self, h: &HostPos, callee: &str, ps: &[Param], args: &[salvo_core::ir::Expr], lets: &mut Vec<String>, a: &mut [String]) {
        use salvo_core::ir::ExprKind;
        let mut root: Option<String> = None;
        for (i, p) in ps.iter().enumerate() {
            let t = self.s.unalias(&p.ty);
            let Ty::Fn { params, effects, .. } = t.strip_quals() else { continue };
            if !mentions(&t, &h.var) || i >= a.len() {
                continue;
            }
            let pure = args.get(i).is_some_and(|x| matches!(super::body::peel_wrappers(x).kind, ExprKind::Lambda { .. } | ExprKind::FnValue(_) | ExprKind::Read { .. }));
            if !pure {
                self.error(super::super::messages::rs_pos_list_host(callee, "takes a callback over its elements computed by an expression the call would have to run first"));
                continue;
            }
            let r = match &root {
                Some(r) => r.clone(),
                None => {
                    let r = self.fresh("hr");
                    let arg = self.root_arg(&h.root, h.mutable);
                    lets.push(format!("let {r} = {arg};"));
                    root = Some(r.clone());
                    r
                }
            };
            let cb = self.fresh("hcb");
            let over = super::decls::subst_ty(&t, &std::iter::once((h.var.clone(), h.elem.clone())).collect());
            let over = self.fn_ty(&over, super::decls::FnPos::DynParam);
            lets.push(format!("let {cb}: {over} = {};", a[i]));
            let fx = salvo_core::threaded_effects(effects).len();
            let mut xs = Vec::new();
            let mut call = Vec::new();
            for k in 0..fx {
                xs.push(format!("__f{k}_"));
                call.push(format!("__f{k}_"));
            }
            for (j, x) in params.iter().enumerate() {
                let n = format!("__x{j}_");
                xs.push(n.clone());
                if is_bare_var(x, &h.var) {
                    if fn_ty_param_mode(t.strip_quals(), j) == PassMode::LentMut {
                        call.push(format!("crate::seq::ProjMut::elem_mut({n}, &mut *{r})"));
                    } else {
                        call.push(format!("crate::seq::Proj::elem({n}, &*{r})"));
                    }
                } else {
                    call.push(n);
                }
            }
            a[i] = format!("&mut |{}| {cb}({})", xs.join(", "), call.join(", "));
        }
    }
}

/// [rs-iter-place] Whether `value` makes a walk of a list's places: std's
/// `iter` or `reversed` over a list. Answers the call and the list.
pub(crate) fn list_walk_call(value: &salvo_core::ir::Expr) -> Option<(&salvo_core::ir::DeclId, &salvo_core::ir::Expr)> {
    use salvo_core::ir::{ExprKind, FnRef};
    let ExprKind::Call { target: FnRef::Decl(id), args, .. } = &super::body::peel_wrappers(value).kind else { return None };
    if id.module().to_string() != "std.core.list" || !matches!(id.name(), "iter" | "reversed") || args.len() != 1 {
        return None;
    }
    Some((id, &args[0]))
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

/// [rs-iter-place] Whether a walk's type hands out writable places: its
/// element is `Mut` (`Mut ListIter<Mut Player>`).
fn walks_writable(t: &Ty) -> bool {
    matches!(t.strip_quals(), Ty::Named { args, .. } if args.first().is_some_and(|a| a.quals().iter().any(|q| q.name == "Mut")))
}

impl<'a, 'p> ModuleEmitter<'a, 'p> {
    /// [rs-iter-place] The walks of `b` held as positions: a local bound to
    /// `iter(xs)` or `reversed(xs)` over writable places, read only as a
    /// step's argument ([`steps_positions`]; a `for` over it is one), whose steps are only
    /// tested and narrowed, and whose elements are written (a field
    /// assigned, or lent to a `Mut` parameter) and otherwise only read
    /// through, passed to a call, or bound to another name. Anything else
    /// keeps the walk a borrow of its source (and a write through it
    /// refused).
    pub(crate) fn positioned_walks(&self, b: &salvo_core::ir::Block) -> HashSet<String> {
        use salvo_core::ir::{ExprKind, FnRef, Stmt};
        use super::body::{peel_wrappers, walk_block};
        let mut iters: HashSet<String> = HashSet::new();
        walk_block(b, &mut |s| {
            if let Stmt::Let { local, value, .. } = s {
                if self.adaptor_chain(value).is_some() {
                    iters.insert(local.0.clone());
                }
            }
        }, &mut |_| {});
        if iters.is_empty() {
            return iters;
        }
        let next_of = |value: &salvo_core::ir::Expr| -> Option<String> {
            let ExprKind::Call { target: FnRef::Decl(id), args, .. } = &value.kind else { return None };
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
                        }
                    }
                }
                Stmt::Narrow { local, from, .. } if from.steps.is_empty() => {
                    if let Some(its) = steps.get(&from.root.0).cloned() {
                        elems.entry(local.0.clone()).or_default().extend(its);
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
                if let ExprKind::Read { place, .. } = &subject.kind {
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
                    if let ExprKind::Read { place, .. } = &x.kind {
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
        iters.into_iter().filter(|it| written.contains(it) && !bad.contains(it)).collect()
    }
}

impl<'a, 'p> ModuleEmitter<'a, 'p> {
    /// [rs-iter-place] A `let` of a walk held as positions, of one of its
    /// steps, or of another name for one of its elements:
    /// `let __ps1__ = (0..squad.len()).collect::<Vec<usize>>(); let mut it =
    /// crate::std_core_list::iter::<usize, (), _>(&__ps1__, &());` walks the
    /// positions, `let mut __step__2_ = crate::std_core_list::next__ListIter_(&mut it);`
    /// answers a borrow of one, and the element is a handle into the root at
    /// it (`squad[*__emitted__3_].hp`).
    pub(crate) fn positioned_let(&mut self, local: &salvo_core::ir::Local, ty: &Ty, value: &salvo_core::ir::Expr, indent: usize) -> Option<String> {
        use salvo_core::ir::{ExprKind, FnRef};
        let pad = "    ".repeat(indent);
        let n = super::body::rs_local(&local.0);
        if self.f.pos_walks.contains(&local.0) {
            // [rs-root-bundle] An adaptor over a walk of positions: rendered
            // positioned, its positions bound ahead of it.
            if list_walk_call(value).is_none() {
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
            let (id, list) = list_walk_call(value)?;
            let (id, list) = (id.clone(), list.clone());
            let (ps, bind, h) = self.walk_positions(&list, indent)?;
            let path = self.fn_path(&id);
            self.f.tys.insert(local.0.clone(), ty.clone());
            self.f.kinds.insert(local.0.clone(), super::body::Kind::Owned);
            self.f.pos_iters.insert(local.0.clone(), h);
            let bind = bind.map(|b| format!("{pad}{b}\n")).unwrap_or_default();
            return Some(format!("{bind}{pad}let mut {n} = {path}::<usize, (), _>({ps}, &());\n"));
        }
        let pv = super::body::peel_wrappers(value);
        if let ExprKind::Call { target: FnRef::Decl(id), args, .. } = &pv.kind {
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
                            return Some(format!("{pad}let mut {n} = {path}(&mut {it});\n"));
                        };
                        let ps = self.s.unalias_params(&g.params);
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
        if let ExprKind::Read { place, .. } = &pv.kind {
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
        if self.f.pos_elems.remove(name).is_some() {
            self.f.ref_handles.remove(name);
        }
    }

    /// [rs-iter-place] Binds the narrowed step `local` (a borrow of a
    /// position) as a handle into the walk's root at it.
    pub(crate) fn bind_pos_elem(&mut self, local: &str, root: super::paths::Handle) {
        let mut steps = root.steps.clone();
        steps.push(super::paths::SStep::Dyn(super::paths::PStep::Index, format!("*{}", super::body::rs_local(local))));
        let h = super::paths::Handle { root: root.root.clone(), steps };
        self.f.pos_elems.insert(local.to_string(), h.clone());
        self.bind_handle(local, super::paths::HandleBinding::Total(h));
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
    /// `iter(xs)` or `reversed(xs)`, made here over the positions (bound
    /// first when they are a copy).
    Make { maker: salvo_core::ir::DeclId, positions: String, bind: Option<String> },
    /// A local walk held as positions already.
    Local(String),
    /// An adaptor over such a walk, rendered positioned by its own call.
    Adaptor,
}

/// [rs-iter-place] Where a positioned walk's elements come from.
enum WalkSrc<'e> {
    Make(&'e salvo_core::ir::DeclId, &'e salvo_core::ir::Expr),
    Local(String),
    Adaptor(&'e salvo_core::ir::Expr),
}

impl<'a, 'p> ModuleEmitter<'a, 'p> {
    /// [rs-iter-place] The innermost walk of an adaptor chain over writable
    /// places (`taking(filtering(iter(squad), …), 2)` is `iter(squad)`), or
    /// a walk itself.
    pub(crate) fn adaptor_chain<'e>(&self, value: &'e salvo_core::ir::Expr) -> Option<&'e salvo_core::ir::Expr> {
        use salvo_core::ir::{ExprKind, FnRef};
        let v = super::body::peel_wrappers(value);
        if list_walk_call(v).is_some() {
            return walks_writable(&v.ty).then_some(v);
        }
        let ExprKind::Call { target: FnRef::Decl(id), args, .. } = &v.kind else { return None };
        let g = self.s.fn_decl(id)?;
        if !self.bundled_fn(g) || !self.names_bundled(&g.ret) {
            return None;
        }
        // Only an adaptor handing out its source's elements (`filtering`,
        // `taking`): its result's element is the type parameter its source's
        // step answers. One answering values of its own (`mapping`, a pair)
        // is not.
        let vars: Vec<&str> = g.type_params.iter().filter(|t| !t.effect).map(|t| t.name.as_str()).collect();
        let makes_values = g.params.iter().any(|p| {
            let t = self.s.unalias(&p.ty);
            matches!(t.strip_quals(), Ty::Fn { ret, .. } if !super::bundle::is_step(&t) && vars.iter().any(|v| mentions(ret, v)))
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

    fn walk_src<'e>(&self, a: &'e salvo_core::ir::Expr) -> Option<WalkSrc<'e>> {
        use salvo_core::ir::ExprKind;
        let v = super::body::peel_wrappers(a);
        if let Some((id, list)) = list_walk_call(v) {
            return walks_writable(&v.ty).then_some(WalkSrc::Make(id, list));
        }
        if let ExprKind::Read { place, .. } = &v.kind {
            if place.steps.is_empty() && self.f.pos_iters.contains_key(&place.root.0) {
                return Some(WalkSrc::Local(place.root.0.clone()));
            }
            return None;
        }
        self.adaptor_chain(v).map(|_| WalkSrc::Adaptor(v))
    }

    /// [rs-iter-place] The root and element of a positioned walk argument.
    fn walk_root(&mut self, a: &salvo_core::ir::Expr, indent: usize) -> Option<(super::paths::Handle, Ty)> {
        let elem_of = |t: &Ty| match salvo_core::ir::build::refs::storage(t).strip_quals() {
            Ty::Named { args: xs, .. } => xs.first().map(salvo_core::ir::build::refs::storage).unwrap_or(Ty::Unknown),
            Ty::Link(_) | Ty::RootSlot(_) | Ty::RootParam(_) | Ty::RootedVar { .. } => Ty::Unknown,
            _ => Ty::Unknown,
        };
        match self.walk_src(a)? {
            WalkSrc::Make(_, list) => {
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
    pub fn walk_call(&mut self, f: &FnDecl, ps: &[Param], args: &[salvo_core::ir::Expr], forced: bool, indent: usize) -> Option<Result<WalkCall, &'static str>> {
        use salvo_core::ir::{ExprKind, FnRef};
        let idx = self.walk_param(f).filter(|&i| args.get(i).is_some_and(|a| self.walk_src(a).is_some()))?;
        if self.bundle_vars_of(f).is_none() {
            return None;
        }
        let it_var = f.type_params.iter().find(|t| !t.effect && is_bare_var(&ps[idx].ty, &t.name)).map(|t| t.name.clone())?;
        let mut fills = Vec::new();
        let mut callbacks = Vec::new();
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
                let fill = match &super::body::peel_wrappers(&args[j]).kind {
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
                                Some((j, nid, lps.len(), fx))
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
                        Some((j, nid.clone(), n, fx))
                    }
                    _ => None,
                };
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
                    if let ExprKind::Read { place, .. } = &e.kind {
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
            Some(WalkSrc::Make(maker, list)) => {
                let (maker, list) = (maker.clone(), list.clone());
                let Some((positions, bind, _)) = self.walk_positions(&list, indent) else {
                    return Some(Err("walks a list that is not a place"));
                };
                WalkArg::Make { maker, positions, bind }
            }
            Some(WalkSrc::Local(n)) => WalkArg::Local(n),
            Some(WalkSrc::Adaptor(v)) => {
                self.f.force_pos.insert(v as *const salvo_core::ir::Expr as usize);
                WalkArg::Adaptor
            }
            None => return None,
        };
        let mutable = self.bundled_fn_mut(f);
        Some(Ok(WalkCall { idx, walk, t_var, root, elem, fills, callbacks, mutable, forced }))
    }

    /// [rs-iter-place] [rs-root-bundle] Rewrites a walk call's arguments (see
    /// [`WalkCall`]): the walk over the positions, each `?Next` fill a
    /// closure handing the bundle on, each callback over the elements bound
    /// over the element and handed on inside a closure resolving it in the
    /// bundle, and the root itself as the bundle:
    /// `crate::std_core_seq::each_mut(&(), &mut crate::std_core_list::iter::<usize, (), _>(&__ps1__, &()),
    /// &mut |__f0_, __x0_, __b_| __wcb3__(__f0_, crate::seq::Path::resolve(*__x0_, &mut *__b_)),
    /// &mut |__p0_, __p1_, __b_| crate::std_core_list::next__ListIter_(&mut *__p1_), &mut squad)`.
    pub fn render_walk_call(&mut self, w: &WalkCall, ps: &[Param], lets: &mut Vec<String>, a: &mut Vec<String>) {
        let lend = match ps[w.idx].mode {
            PassMode::LentMut => "&mut ",
            PassMode::Lent => "&",
            PassMode::Moved => "",
        };
        match &w.walk {
            WalkArg::Make { maker, positions, bind } => {
                if let Some(b) = bind {
                    if w.forced {
                        self.f.walk_binds.push(b.clone());
                    } else {
                        lets.insert(0, b.clone());
                    }
                }
                let maker = self.fn_path(maker);
                a[w.idx] = format!("{lend}{maker}::<usize, (), _>({positions}, &())");
            }
            WalkArg::Local(n) => a[w.idx] = format!("{lend}{}", super::body::rs_local(n)),
            WalkArg::Adaptor => {}
        }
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
                None => format!("{next}({it})"),
            };
            let stored = ps[*j].mode == PassMode::Moved;
            a[*j] = if stored { format!("move |{}| {call}", xs.join(", ")) } else { format!("&mut |{}| {call}", xs.join(", ")) };
        }
        for &j in &w.callbacks {
            let t = self.s.unalias(&ps[j].ty);
            let Ty::Fn { params, effects, .. } = t.strip_quals() else { continue };
            let cb = self.fresh("wcb");
            let stored = ps[j].mode == PassMode::Moved;
            if stored {
                lets.push(format!("let {cb} = {};", a[j]));
            } else {
                let mut subst = self.f.call_subst.clone();
                subst.insert(w.t_var.clone(), w.elem.clone());
                let over = super::decls::subst_ty(&t, &subst);
                let saved = (std::mem::take(&mut self.f.bundle_vars), self.f.callee_bundle.take());
                let over = self.fn_ty(&over, super::decls::FnPos::DynParam);
                (self.f.bundle_vars, self.f.callee_bundle) = saved;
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
                        call.push(format!("crate::seq::Path::resolve(*{n}, &mut *__b_)"));
                    } else {
                        call.push(format!("crate::seq::Path::resolve_ref(*{n}, &*__b_)"));
                    }
                } else {
                    call.push(n);
                }
            }
            xs.push("__b_".to_string());
            a[j] = if stored {
                format!("move |{}| {cb}({})", xs.join(", "), call.join(", "))
            } else {
                format!("&mut |{}| {cb}({})", xs.join(", "), call.join(", "))
            };
        }
    }
}

impl<'a, 'p> ModuleEmitter<'a, 'p> {
    /// [rs-iter-place] The positions a walk of `list` steps through and the
    /// root they are in: a list of positions is its own (`&hurt`, rooted
    /// where its positions are); any other list's are bound first
    /// (`let __ps1__: Vec<usize> = (0..squad.len()).collect();`).
    pub(crate) fn walk_positions(&mut self, list: &salvo_core::ir::Expr, indent: usize) -> Option<(String, Option<String>, super::paths::Handle)> {
        if let Some(l) = self.pos_list_arg(list) {
            let root = self.f.pos_lists.get(&l).cloned()?;
            return Some((format!("&{}", super::body::rs_local(&l)), None, root));
        }
        let mut pre = Vec::new();
        let h = self.anchor_handle(list, indent, &mut pre).filter(|_| pre.is_empty())?;
        let h = self.norm_handle(h);
        let place = self.render_path(&h.root, &h.steps, false);
        let ps = self.fresh("ps");
        Some((format!("&{ps}"), Some(format!("let {ps}: Vec<usize> = (0..{place}.len()).collect();")), h))
    }
}
