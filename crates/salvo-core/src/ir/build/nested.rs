//! [option] Where generic code makes a nested optional of an instantiation: the type variables a
//! generic fn or struct puts under `?` anywhere (its signature, its body's types, a generic
//! callee's or a field's), so a call or a type that binds one at a type that may be `None` is
//! refused until a backend spells the second level (N13c on Rust, N14b on Kotlin).

use std::collections::{HashMap, HashSet};

use salvo_syntax::ast;
use salvo_syntax::visit::{self, Visitor};

use super::Ctx;
use crate::check::Callee as CalleeKind;
use crate::types::Ty;
use crate::types::UnionForm;
use crate::DeclId;

/// The memo of [`Ctx::option_vars`] and [`Ctx::struct_option_params`]. A fn or struct being
/// computed is in it already (empty), so recursion through itself ends.
#[derive(Default)]
pub struct OptionVars {
    fns: std::sync::Mutex<HashMap<DeclId, HashSet<String>>>,
    structs: std::sync::Mutex<HashMap<String, HashSet<usize>>>,
}

/// The type variables `ty` holds directly under an `Option` (`T?`, `(T | Str)?`), at any depth.
fn optional_vars(ty: &Ty, out: &mut HashSet<String>) {
    if let (Ty::Subset { ceiling, .. }, Some(payload)) = (ty.strip_quals(), ty.strip_quals().option_payload()) {
        let _ = ceiling;
        for arm in payload.arms() {
            if let Ty::Var(v) | Ty::RootedVar { name: v, .. } = arm.strip_quals().untag().strip_quals() {
                out.insert(v.clone());
            }
        }
        if let Ty::Var(v) | Ty::RootedVar { name: v, .. } = payload.strip_quals() {
            out.insert(v.clone());
        }
    }
    match ty {
        Ty::Subset { ceiling, .. } => ceiling.args.iter().for_each(|a| optional_vars(a, out)),
        Ty::Free { members, .. } | Ty::Tuple(members) => members.iter().for_each(|a| optional_vars(a, out)),
        Ty::Inst { view, .. } => view.parts().iter().for_each(|a| optional_vars(a, out)),
        Ty::Named { args, .. } => args.iter().for_each(|a| optional_vars(a, out)),
        Ty::Qualified { base, .. } | Ty::Array(base) => optional_vars(base, out),
        Ty::Tagged { payload, .. } => optional_vars(payload, out),
        Ty::Fn { params, ret, .. } => {
            params.iter().for_each(|a| optional_vars(a, out));
            optional_vars(ret, out);
        }
        _ => {}
    }
}

/// The type variables `ty` names, at any depth.
fn vars_in(ty: &Ty, out: &mut HashSet<String>) {
    match ty {
        Ty::Var(v) | Ty::RootedVar { name: v, .. } => {
            out.insert(v.clone());
        }
        Ty::Subset { ceiling, .. } => ceiling.args.iter().for_each(|a| vars_in(a, out)),
        Ty::Free { members, .. } | Ty::Tuple(members) => members.iter().for_each(|a| vars_in(a, out)),
        Ty::Inst { view, .. } => view.parts().iter().for_each(|a| vars_in(a, out)),
        Ty::Named { args, .. } => args.iter().for_each(|a| vars_in(a, out)),
        Ty::Qualified { base, .. } | Ty::Array(base) => vars_in(base, out),
        Ty::Tagged { payload, .. } => vars_in(payload, out),
        Ty::Fn { params, ret, .. } => {
            params.iter().for_each(|a| vars_in(a, out));
            vars_in(ret, out);
        }
        _ => {}
    }
}

impl<'p> Ctx<'p> {
    /// [option] The type variables of the fn `id` that its code holds under an `Option`: in its
    /// signature, in any type its body's expressions or written types have, and through the
    /// generic fns it calls (`fn absent<T>(x: T) { let y: T? = x }` holds `T`).
    pub fn option_vars(&self, id: DeclId) -> HashSet<String> {
        if let Some(found) = self.option_vars.fns.lock().ok().and_then(|m| m.get(&id).cloned()) {
            return found;
        }
        if let Ok(mut m) = self.option_vars.fns.lock() {
            m.insert(id, HashSet::new());
        }
        let found = self.compute_option_vars(id);
        if let Ok(mut m) = self.option_vars.fns.lock() {
            m.insert(id, found.clone());
        }
        found
    }

    fn compute_option_vars(&self, id: DeclId) -> HashSet<String> {
        let Some(f) = self.fn_by_key(id) else { return HashSet::new() };
        let Some(file) = self.resolution.decls.loc(id).map(|l| l.file) else { return HashSet::new() };
        let mut out: HashSet<String> = HashSet::new();
        for t in f.params.iter().map(|p| &p.ty).chain(f.return_type.iter()) {
            nullable_vars(t, &mut out);
        }
        if f.generics.is_empty() {
            return out;
        }
        struct Walk<'c, 'p> {
            ctx: &'c Ctx<'p>,
            file: usize,
            found: HashSet<String>,
            calls: Vec<(DeclId, Vec<Ty>)>,
        }
        impl Visitor for Walk<'_, '_> {
            fn visit_expr(&mut self, e: &ast::Expr) {
                if let Some(t) = self.ctx.checked.ty_of(self.file, e.span()) {
                    optional_vars(t, &mut self.found);
                    self.ctx.struct_vars(t, &mut self.found);
                }
                if let ast::Expr::Call { span, .. } = e {
                    if let Some(CalleeKind::Fn { decl, type_args }) = self.ctx.checked.call(self.ctx.checked.key_at(self.file, *span)).map(|c| &c.callee) {
                        self.calls.push((*decl, type_args.clone()));
                    }
                }
            }
            fn visit_type(&mut self, t: &ast::Type) {
                if let Some(t) = self.ctx.written_ty_unerased(t) {
                    optional_vars(&t, &mut self.found);
                    self.ctx.struct_vars(&t, &mut self.found);
                }
            }
        }
        let mut walk = Walk { ctx: self, file, found: HashSet::new(), calls: Vec::new() };
        visit::walk_fn(&mut walk, f);
        out.extend(walk.found);
        for (callee, type_args) in walk.calls {
            let Some(cf) = self.fn_by_key(callee) else { continue };
            let held = self.option_vars(callee);
            for (g, arg) in cf.generics.iter().zip(&type_args) {
                if held.contains(&g.name) {
                    vars_in(arg, &mut out);
                }
            }
        }
        let own: HashSet<&str> = f.generics.iter().map(|g| g.name.as_str()).collect();
        out.retain(|v| own.contains(v.as_str()));
        out
    }

    /// [option] The type parameters (by position) of the struct `name` its fields hold under an
    /// `Option`, directly or through another generic struct.
    pub fn struct_option_params(&self, name: &str) -> HashSet<usize> {
        if let Some(found) = self.option_vars.structs.lock().ok().and_then(|m| m.get(name).cloned()) {
            return found;
        }
        if let Ok(mut m) = self.option_vars.structs.lock() {
            m.insert(name.to_string(), HashSet::new());
        }
        let mut found: HashSet<usize> = HashSet::new();
        if let Some(s) = self.symbols.structs.get(name) {
            let mut vars: HashSet<String> = HashSet::new();
            for field in &s.fields {
                if let Some(t) = field.ty.as_ref().and_then(|t| self.written_ty_unerased(t)) {
                    optional_vars(&t, &mut vars);
                    self.struct_vars(&t, &mut vars);
                }
            }
            found = s.generics.iter().enumerate().filter(|(_, g)| vars.contains(&g.name)).map(|(i, _)| i).collect();
        }
        if let Ok(mut m) = self.option_vars.structs.lock() {
            m.insert(name.to_string(), found.clone());
        }
        found
    }

    /// [option] The type variables `ty` passes to a generic struct's parameter that struct holds
    /// under an `Option` (`Slot<T>` with `struct Slot<T> { v: T? }` holds `T`).
    fn struct_vars(&self, ty: &Ty, out: &mut HashSet<String>) {
        walk_named(ty, &mut |name, args| {
            for i in self.struct_option_params(name) {
                if let Some(a) = args.get(i) {
                    vars_in(a, out);
                }
            }
        });
    }

    /// [option] What makes the generic fn `id` (`decl`), taken as a value of the fn type `value`,
    /// a nested optional: a type variable its code holds under `?` bound to a type that may be
    /// `None`. The binding is read off the declared parameter and result types where they are a
    /// type variable or an optional of one; any other shape holding such a type is refused too.
    pub fn nested_fn_value(&self, id: DeclId, decl: &ast::FnDecl, value: &Ty) -> Option<String> {
        let held = self.option_vars(id);
        if held.is_empty() {
            return None;
        }
        let Ty::Fn { params, ret, .. } = value.strip_quals() else { return None };
        let declared: Vec<Option<Ty>> = decl.params.iter().filter(|p| !p.implicit).map(|p| self.written_ty_unerased(&p.ty)).chain(std::iter::once(decl.return_type.as_ref().and_then(|t| self.written_ty_unerased(t)))).collect();
        let given: Vec<&Ty> = params.iter().chain(std::iter::once(&**ret)).collect();
        let mut understood = declared.len() == given.len();
        let mut bound: HashMap<String, Ty> = HashMap::new();
        for (d, g) in declared.iter().zip(&given) {
            match d {
                Some(d) => understood &= bind_walk(d, g, &held, &mut bound),
                None => understood = false,
            }
        }
        for (v, t) in &bound {
            if held.contains(v) && t.may_be_none() {
                return Some(format!("the fn `{}` as a value with `{v}` = `{t}`, which makes the `{v}?` its code holds a nested optional,", decl.name.name));
            }
        }
        if !understood && given.iter().any(|g| g.may_be_none()) {
            return Some(format!("the generic fn `{}` as a value at a type that may be `None`, where its code holds a type variable under `?`,", decl.name.name));
        }
        None
    }

    /// [option] A nested optional anywhere in `ty`, as [`Ty::nested_option`] finds one, or a
    /// generic struct instantiated at a type that may be `None` for a parameter its fields put
    /// under `?` (`Slot<Int?>` for `struct Slot<T> { v: T? }`).
    pub fn nested_in(&self, ty: &Ty) -> Option<Ty> {
        if let Some(n) = ty.nested_option() {
            return Some(n.clone());
        }
        if let Some(n) = nested_arm(ty, 0) {
            return Some(n);
        }
        let mut hit: Option<Ty> = None;
        walk_named(ty, &mut |name, args| {
            if hit.is_none() && self.struct_option_params(name).iter().any(|&i| args.get(i).is_some_and(Ty::may_be_none)) {
                hit = Some(Ty::Named { name: name.to_string(), roots: Vec::new(), args: args.to_vec() });
            }
        });
        hit
    }
}

/// Every named type in `ty`, with its arguments.
fn walk_named(ty: &Ty, f: &mut dyn FnMut(&str, &[Ty])) {
    match ty {
        Ty::Named { name, args, .. } => {
            f(name, args);
            args.iter().for_each(|a| walk_named(a, f));
        }
        Ty::Subset { ceiling, .. } => ceiling.args.iter().for_each(|a| walk_named(a, f)),
        Ty::Free { members, .. } | Ty::Tuple(members) => members.iter().for_each(|a| walk_named(a, f)),
        Ty::Inst { view, .. } => view.parts().iter().for_each(|a| walk_named(a, f)),
        Ty::Qualified { base, .. } | Ty::Array(base) => walk_named(base, f),
        Ty::Tagged { payload, .. } => walk_named(payload, f),
        Ty::Fn { params, ret, .. } => {
            params.iter().for_each(|a| walk_named(a, f));
            walk_named(ret, f);
        }
        _ => {}
    }
}

/// A nested optional among the arms of a named union in `ty` (`B<Int?>` for `type B<T> = Held T? |
/// Bare`: its arm `Held (Int??)`), which the union's arguments alone do not show. A few levels
/// deep, for a recursive union.
fn nested_arm(ty: &Ty, depth: usize) -> Option<Ty> {
    if depth > 4 {
        return None;
    }
    match ty {
        Ty::Subset { ceiling, .. } if !ty.is_option() => {
            for i in 0..ceiling.info.arms.len() {
                let arm = ceiling.arm_ty(i);
                if let Some(n) = arm.nested_option().cloned().or_else(|| nested_arm(&arm, depth + 1)) {
                    return Some(n);
                }
            }
            ceiling.args.iter().find_map(|a| nested_arm(a, depth + 1))
        }
        Ty::Subset { ceiling, .. } => ceiling.args.iter().find_map(|a| nested_arm(a, depth + 1)),
        Ty::Free { members, .. } | Ty::Tuple(members) => members.iter().find_map(|a| nested_arm(a, depth + 1)),
        Ty::Inst { view, .. } => view.parts().iter().find_map(|a| nested_arm(a, depth + 1)),
        Ty::Named { args, .. } => args.iter().find_map(|a| nested_arm(a, depth + 1)),
        Ty::Qualified { base, .. } | Ty::Array(base) => nested_arm(base, depth + 1),
        Ty::Tagged { payload, .. } => nested_arm(payload, depth + 1),
        Ty::Fn { params, ret, .. } => params.iter().find_map(|a| nested_arm(a, depth + 1)).or_else(|| nested_arm(ret, depth + 1)),
        _ => None,
    }
}

/// Binds the type variables of `declared` (a generic fn's parameter or result type) from `given`
/// (the type it has as a value) where the two have one shape: a variable, an `Option`, a named
/// type's arguments, a tuple, an array, a fn type, through qualifiers. `false` when a variable of
/// `held` sits where the shapes part.
fn bind_walk(declared: &Ty, given: &Ty, held: &HashSet<String>, out: &mut HashMap<String, Ty>) -> bool {
    let (d, g) = (declared.strip_quals(), given.strip_quals());
    if let Ty::Var(v) | Ty::RootedVar { name: v, .. } = d {
        out.entry(v.clone()).or_insert_with(|| g.clone());
        return true;
    }
    if d.is_option() {
        // An erased optional is the flat union with `None` it reads as.
        let given_payload = match g.walk_form() {
            _ if g.is_option() => g.option_payload().cloned(),
            UnionForm::Arms(arms) if arms.iter().any(Ty::is_none_ty) => Some(Ty::union_of_plain(arms.iter().filter(|a| !a.is_none_ty()).cloned().collect())),
            _ => None,
        };
        return match (d.option_payload(), given_payload) {
            (Some(dp), Some(gp)) => bind_walk(dp, &gp, held, out),
            _ => !mentions_held(d, held),
        };
    }
    match (d, g) {
        (Ty::Named { name: dn, args: da, .. }, Ty::Named { name: gn, args: ga, .. }) if dn == gn && da.len() == ga.len() => da.iter().zip(ga).all(|(x, y)| bind_walk(x, y, held, out)),
        (Ty::Tuple(da), Ty::Tuple(ga)) if da.len() == ga.len() => da.iter().zip(ga).all(|(x, y)| bind_walk(x, y, held, out)),
        (Ty::Array(x), Ty::Array(y)) => bind_walk(x, y, held, out),
        (Ty::Fn { params: dp, ret: dr, .. }, Ty::Fn { params: gp, ret: gr, .. }) if dp.len() == gp.len() => dp.iter().zip(gp).all(|(x, y)| bind_walk(x, y, held, out)) && bind_walk(dr, gr, held, out),
        _ => !mentions_held(d, held),
    }
}

fn mentions_held(ty: &Ty, held: &HashSet<String>) -> bool {
    let mut vars = HashSet::new();
    vars_in(ty, &mut vars);
    vars.iter().any(|v| held.contains(v))
}

/// The type variables a written type puts `?` over: `T?`, `Option<T>` and `T | None`.
fn nullable_vars(ty: &ast::Type, out: &mut HashSet<String>) {
    fn bare_name(t: &ast::Type) -> Option<&str> {
        let mut bare = t;
        while let ast::Type::QualifiedGroup { base, .. } = bare {
            bare = base;
        }
        match bare {
            ast::Type::Named { base, .. } if base.args.is_empty() => Some(base.name.name.as_str()),
            _ => None,
        }
    }
    match ty {
        ast::Type::Nullable { inner, .. } => {
            out.extend(bare_name(inner).map(str::to_string));
            nullable_vars(inner, out);
        }
        ast::Type::Union { arms, .. } => {
            if arms.iter().any(|a| bare_name(a) == Some("None")) {
                out.extend(arms.iter().filter_map(bare_name).filter(|n| *n != "None").map(str::to_string));
            }
            arms.iter().for_each(|a| nullable_vars(a, out))
        }
        ast::Type::Named { base, .. } => {
            if base.name.name == salvo_syntax::known::OPTION_TYPE && base.args.len() == 1 {
                out.extend(bare_name(&base.args[0]).map(str::to_string));
            }
            base.args.iter().for_each(|a| nullable_vars(a, out))
        }
        ast::Type::QualifiedGroup { base, .. } => nullable_vars(base, out),
        ast::Type::Array { elem, .. } | ast::Type::Spread { inner: elem, .. } | ast::Type::Marked { inner: elem, .. } => nullable_vars(elem, out),
        ast::Type::Tuple { elems, .. } => elems.iter().for_each(|e| nullable_vars(e, out)),
        ast::Type::Fn { params, ret, .. } => {
            params.iter().for_each(|p| nullable_vars(p, out));
            nullable_vars(ret, out);
        }
        ast::Type::Literal { .. } | ast::Type::QualifiedLiteral { .. } | ast::Type::StructArm { .. } => {}
    }
}
