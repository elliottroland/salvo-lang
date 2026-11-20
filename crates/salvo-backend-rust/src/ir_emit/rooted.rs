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
        Ty::Var(x) => x == v,
        Ty::Named { name, args } => args.is_empty() && name == v,
        _ => false,
    }
}

/// Whether `t` mentions the type parameter `v` anywhere.
pub fn mentions(t: &Ty, v: &str) -> bool {
    match t {
        Ty::Var(x) => x == v,
        Ty::Named { name, args } => (args.is_empty() && name == v) || args.iter().any(|a| mentions(a, v)),
        Ty::Union(xs) | Ty::Tuple(xs) => xs.iter().any(|a| mentions(a, v)),
        Ty::Qualified { base, quals } => mentions(base, v) || quals.iter().any(|q| q.args.iter().any(|a| mentions(a, v))),
        Ty::Array(e) => mentions(e, v),
        Ty::Fn { params, ret, .. } => params.iter().any(|p| mentions(p, v)) || mentions(ret, v),
        _ => false,
    }
}

/// The element a list parameter holds bare (`List<T>`, `Mut List<T>`).
pub(crate) fn list_elem(t: &Ty) -> Option<&Ty> {
    match t.strip_quals() {
        Ty::Named { name, args } if name == "List" && args.len() == 1 && !args[0].is_proj() => Some(&args[0]),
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
    Some((Ty::Named { name: "List".to_string(), args: vec![e.clone()] }, e))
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
            let list_result = matches!(f.ret.strip_quals(), Ty::Named { name, args } if name == "List" && args.first().is_some_and(|a| is_bare_var(a, &v) && a.quals().is_empty()));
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

/// [rs-iter-place] Whether a walk's type hands out writable places: its
/// element is `Mut` (`Mut ListIter<Mut Player>`).
fn walks_writable(t: &Ty) -> bool {
    matches!(t.strip_quals(), Ty::Named { args, .. } if args.first().is_some_and(|a| a.quals().iter().any(|q| q.name == "Mut")))
}

impl<'a, 'p> ModuleEmitter<'a, 'p> {
    /// [rs-iter-place] The walks of `b` held as positions: a local bound to
    /// `iter(xs)` or `reversed(xs)` over writable places, read only as
    /// `next`'s argument (a `for` over it is one), whose steps are only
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
            if let Stmt::Let { local, ty, value, .. } = s {
                if list_walk_call(value).is_some() && walks_writable(ty) {
                    iters.insert(local.0.clone());
                }
            }
        }, &mut |_| {});
        if iters.is_empty() {
            return iters;
        }
        let next_of = |value: &salvo_core::ir::Expr| -> Option<String> {
            let ExprKind::Call { target: FnRef::Decl(id), args, .. } = &value.kind else { return None };
            if id.name() != "next" || id.module().to_string() != "std.core.list" || args.len() != 1 {
                return None;
            }
            match &peel_wrappers(&args[0]).kind {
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
            if id.name() == "next" && args.len() == 1 {
                if let ExprKind::Read { place, .. } = &super::body::peel_wrappers(&args[0]).kind {
                    if let Some(h) = self.f.pos_iters.get(&place.root.0).cloned().filter(|_| place.steps.is_empty()) {
                        let it = super::body::rs_local(&place.root.0);
                        let path = self.fn_path(id);
                        self.f.tys.insert(local.0.clone(), ty.clone());
                        self.f.kinds.insert(local.0.clone(), super::body::Kind::Owned);
                        self.f.pos_steps.insert(local.0.clone(), h);
                        return Some(format!("{pad}let mut {n} = {path}(&mut {it});\n"));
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

/// [rs-iter-place] A walk of writable places handed to a generic fn whose
/// callback writes its elements (`each_mut(iter(squad), f)`): the walk is
/// over the positions, and the callback is wrapped at the call to resolve
/// each against the root.
#[derive(Clone, Debug)]
pub struct WalkCall {
    /// The parameter given the walk, and the walk's maker (`iter`).
    pub idx: usize,
    pub maker: salvo_core::ir::DeclId,
    /// The element's type parameter, the root and the element.
    pub t_var: String,
    pub root: super::paths::Handle,
    pub elem: Ty,
    /// The `?Next` fills: the parameter, the `next` they call and how many
    /// parameters the fill takes.
    pub fills: Vec<(usize, salvo_core::ir::DeclId, usize)>,
    /// The one callback over the element.
    pub callback: usize,
    /// The positions walked, and their binding when they are made here.
    pub positions: String,
    pub bind: Option<String>,
}

impl<'a, 'p> ModuleEmitter<'a, 'p> {
    /// [rs-iter-place] How a walk of writable places reaches `f` (see
    /// [`WalkCall`]): `None` when no argument is one or no callback over its
    /// elements writes them (the call renders as any other), else the call's
    /// shape or why it cannot be rendered.
    pub fn walk_call(&mut self, f: &FnDecl, ps: &[Param], args: &[salvo_core::ir::Expr], indent: usize) -> Option<Result<WalkCall, &'static str>> {
        use salvo_core::ir::{ExprKind, FnRef};
        let idx = args.iter().position(|a| list_walk_call(a).is_some() && walks_writable(&a.ty))?;
        let it_var = f.type_params.iter().find(|t| !t.effect && is_bare_var(&ps[idx].ty, &t.name)).map(|t| t.name.clone());
        let mut fills = Vec::new();
        let mut callbacks = Vec::new();
        let mut t_var: Option<String> = None;
        let mut writes = false;
        let mut why: Option<&'static str> = None;
        let it_var = it_var?;
        for (j, p) in ps.iter().enumerate().skip(f.effect_params) {
            if j == idx {
                continue;
            }
            let t = self.s.unalias(&p.ty);
            let vars: Vec<String> = f.type_params.iter().filter(|tp| !tp.effect && tp.name != it_var && mentions(&t, &tp.name)).map(|tp| tp.name.clone()).collect();
            if !mentions(&t, &it_var) && vars.is_empty() {
                continue;
            }
            let Ty::Fn { params, ret, .. } = t.strip_quals() else {
                why = Some("takes the walk, or one of its elements, in another parameter");
                continue;
            };
            if self.s.kept_param(f, j).is_some() || self.s.once_param(f, j) || p.mode == PassMode::Moved {
                why = Some("keeps a callback over the walk");
                continue;
            }
            if mentions(&t, &it_var) {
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
                                if nid.name() == "next" && nargs.len() == 1 && matches!(&super::body::peel_wrappers(&nargs[0]).kind, ExprKind::Read { place, .. } if place.steps.is_empty() && Some(&place.root.0) == last.as_ref()) =>
                            {
                                Some((j, nid.clone(), lps.len()))
                            }
                            _ => None,
                        }
                    }
                    _ => None,
                };
                match fill {
                    Some(x) if vars.len() <= 1 => fills.push(x),
                    _ => why = Some("steps the walk other than by its own `next`"),
                }
                continue;
            }
            if vars.len() > 1 || mentions(ret, &vars[0]) {
                why = Some("hands a callback something other than an element, or has one answer one");
                continue;
            }
            for (k, x) in params.iter().enumerate() {
                if !mentions(x, &vars[0]) {
                    continue;
                }
                if !is_bare_var(x, &vars[0]) {
                    why = Some("hands a callback something other than an element");
                }
                match fn_ty_param_mode(t.strip_quals(), k) {
                    PassMode::LentMut => writes = true,
                    PassMode::Lent => {}
                    PassMode::Moved => why = Some("moves an element into a callback"),
                }
            }
            t_var = Some(vars[0].clone());
            callbacks.push(j);
        }
        if !writes {
            return None;
        }
        if let Some(why) = why {
            return Some(Err(why));
        }
        let t_var = t_var?;
        if mentions(&f.ret, &it_var) || mentions(&f.ret, &t_var) {
            return Some(Err("answers the walk, or its elements"));
        }
        if callbacks.len() != 1 {
            return Some(Err("hands the elements to two callbacks"));
        }
        let (maker, list) = list_walk_call(&args[idx])?;
        let (maker, list) = (maker.clone(), list.clone());
        let Some((positions, bind, root)) = self.walk_positions(&list, indent) else {
            return Some(Err("walks a list that is not a place"));
        };
        // The root is borrowed for the whole call, so the callback may not
        // read it too.
        if let ExprKind::Lambda { body, .. } = &super::body::peel_wrappers(&args[callbacks[0]]).kind {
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
        let elem = match salvo_core::ir::build::refs::storage(&list.ty).strip_quals() {
            Ty::Named { args: xs, .. } => xs.first().map(salvo_core::ir::build::refs::storage).unwrap_or(Ty::Unknown),
            _ => Ty::Unknown,
        };
        Some(Ok(WalkCall { idx, maker, t_var, root, elem, fills, callback: callbacks[0], positions, bind }))
    }

    /// [rs-iter-place] Rewrites a walk call's arguments (see [`WalkCall`]):
    /// `let __ps1__: Vec<usize> = (0..squad.len()).collect(); let __wr2__ =
    /// &mut squad; let __wcb3__: … = <callback over the element>;
    /// crate::std_core_seq::each_mut(&(), &mut crate::std_core_list::iter::<usize, (), _>(&__ps1__, &()),
    /// &mut |__f0_, __x0_| __wcb3__(__f0_, crate::seq::Path::resolve(*__x0_, &mut *__wr2__)),
    /// &mut |__p0_, __p1_| crate::std_core_list::next__ListIter_(&mut *__p1_))`.
    pub fn render_walk_call(&mut self, w: &WalkCall, ps: &[Param], lets: &mut Vec<String>, a: &mut [String]) {
        if let Some(b) = &w.bind {
            lets.insert(0, b.clone());
        }
        let maker = self.fn_path(&w.maker);
        a[w.idx] = format!("&mut {maker}::<usize, (), _>({}, &())", w.positions);
        for (j, nid, n) in &w.fills {
            let next = self.fn_path(nid);
            let mut xs: Vec<String> = (0..*n).map(|k| format!("__p{k}_")).collect();
            xs.push("__b_".to_string());
            a[*j] = format!("&mut |{}| {next}(&mut *__p{}_)", xs.join(", "), n.saturating_sub(1));
        }
        let r = self.fresh("wr");
        let root = self.root_arg(&w.root, true);
        lets.push(format!("let {r} = {root};"));
        let j = w.callback;
        let t = self.s.unalias(&ps[j].ty);
        let Ty::Fn { params, effects, .. } = t.strip_quals() else { return };
        let cb = self.fresh("wcb");
        let mut subst = self.f.call_subst.clone();
        subst.insert(w.t_var.clone(), w.elem.clone());
        let over = super::decls::subst_ty(&t, &subst);
        let over = self.fn_ty(&over, super::decls::FnPos::DynParam);
        lets.push(format!("let {cb}: {over} = {};", a[j]));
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
                    call.push(format!("crate::seq::Path::resolve(*{n}, &mut *{r})"));
                } else {
                    call.push(format!("crate::seq::Path::resolve_ref(*{n}, &*{r})"));
                }
            } else {
                call.push(n);
            }
        }
        xs.push("__b_".to_string());
        a[j] = format!("&mut |{}| {cb}({})", xs.join(", "), call.join(", "));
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
