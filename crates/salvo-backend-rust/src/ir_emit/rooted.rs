//! [rs-canbe-proj] One shape for a `canbe proj` fn: it is emitted once,
//! generic over how its list's elements are held. Each type parameter that
//! a list parameter holds as its element (`xs: List<T>`) takes a hidden
//! root alongside (`__r0_: &__R0_`) and the bound `T: Proj<__R0_, __E0_>`:
//! an owned value or a borrow is its own element with the root `()`, a
//! position resolves against the caller's root. The fn's callbacks over
//! `T` take the element (`&__E0_`); the body rebinds each, on entry, to one
//! over the representation that resolves its argument, so the rest of the
//! body is emitted as for any generic and rustc monomorphizes it.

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
