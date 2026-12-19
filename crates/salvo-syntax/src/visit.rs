//! A read-only, pre-order visitor (generated from `visit_mut.rs`: the
//! same traversal with shared references). Originally: a mutable, pre-order visitor over the syntax tree — every expression,
//! statement, type, pattern and span a declaration holds.
//!
//! Written for the comptime expansion [comptime-instantiate], which needs two
//! whole-tree rewrites of a cloned body: substituting the binders and the
//! bound type parameter, and moving every span into a fresh region so two
//! unrolled copies never share one (the checker's side tables are keyed by
//! span — see the `Spans` note in `desugar.rs` for the afternoon that cost).
//! The traversal is exhaustive over the AST by construction: a new variant is
//! a compile error here, which is the point.

use crate::ast::*;
use crate::span::Span;

/// The hooks. Each is called **before** the walk descends into the node, so a
/// hook may replace the node wholesale and the walk continues into the
/// replacement.
pub trait Visitor {
    fn visit_span(&mut self, _span: &Span) {}
    fn visit_ident(&mut self, ident: &Ident) {
        self.visit_span(&ident.span);
    }
    fn visit_expr(&mut self, _expr: &Expr) {}
    fn visit_stmt(&mut self, _stmt: &Stmt) {}
    fn visit_type(&mut self, _ty: &Type) {}
    fn visit_type_ref(&mut self, _ty: &TypeRef) {}
    fn visit_block(&mut self, _block: &Block) {}
    fn visit_struct_lit_field(&mut self, _field: &StructLitField) {}
    /// [name-table] Around a declaration that brings type parameters into
    /// scope (an item, a member fn, a refinement): called by a walk that knows
    /// declaration boundaries (`salvo_core::check_cache::walk_item`), not by
    /// the walks here, which start inside one.
    fn enter_generics(&mut self, _generics: &[Ident], _canbe: &[(Ident, TypeRef)]) {}
    /// [effect-var] Called right after `enter_generics` with the ones of them
    /// written `[E]`; `leave_generics` ends both.
    fn enter_effect_generics(&mut self, _effect_generics: &[Ident]) {}
    fn leave_generics(&mut self) {}
}

pub fn walk_fn<V: Visitor>(v: &mut V, f: &FnDecl) {
    v.visit_span(&f.span);
    v.visit_ident(&f.name);
    if let Some(s) = &f.scoped_to {
        v.visit_ident(s);
    }
    for g in &f.generics {
        v.visit_ident(g);
    }
    for (g, q) in f.generic_canbe.iter().chain(&f.generic_not_canbe) {
        v.visit_ident(g);
        walk_type_ref(v, q);
    }
    if let Some(d) = &f.derived_return {
        v.visit_ident(d);
    }
    for p in &f.params {
        v.visit_span(&p.span);
        v.visit_ident(&p.name);
        walk_type(v, &p.ty);
    }
    for g in &f.implicit_groups {
        walk_type_ref(v, g);
    }
    if let Some(effects) = &f.effects {
        for e in effects {
            walk_effect_ref(v, e);
        }
    }
    if let Some(ds) = &f.deductions {
        for d in ds {
            walk_deduction(v, d);
        }
    }
    if let Some(t) = &f.return_type {
        walk_type(v, t);
    }
    if let Some(c) = &f.constructs {
        walk_type_ref(v, c);
    }
    for st in &f.iter_state {
        walk_field_decl(v, st);
    }
    if let Some(b) = &f.body {
        walk_block(v, b);
    }
    if let Some(by) = &f.by {
        v.visit_span(&by.span);
        for p in &by.path {
            v.visit_ident(p);
        }
        match &by.at {
            Some(ByAt::Module(sp)) => v.visit_span(sp),
            Some(ByAt::Fn(sel)) => {
                for p in sel {
                    v.visit_ident(p);
                }
            }
            None => {}
        }
    }
    if let Some(c) = &f.compfn {
        v.visit_span(&c.span);
        if let Some((_, id)) = &c.bound {
            v.visit_ident(id);
        }
    }
}

pub fn walk_field_decl<V: Visitor>(v: &mut V, f: &FieldDecl) {
    v.visit_span(&f.span);
    v.visit_ident(&f.name);
    if let Some(t) = &f.ty {
        walk_type(v, t);
    }
    if let Some(d) = &f.default {
        walk_expr(v, d);
    }
}

/// [qual-retype] The type refs or the type a re-typing names.
pub fn walk_retype<V: Visitor>(v: &mut V, r: &Retype) {
    v.visit_span(&r.span);
    match &r.kind {
        RetypeKind::Drop(refs) | RetypeKind::Keep(refs) => {
            for q in refs {
                walk_type_ref(v, q);
            }
        }
        RetypeKind::To(ty) => walk_type(v, ty),
        RetypeKind::Expected => {}
    }
}

/// [call-over] One `over` alternative: its span, then each part.
pub fn walk_over_alt<V: Visitor>(v: &mut V, alt: &OverAlt) {
    v.visit_span(&alt.span);
    for part in &alt.parts {
        match part {
            OverPart::Star(s) => v.visit_span(s),
            OverPart::Type(t) => walk_type(v, t),
        }
    }
}

pub fn walk_effect_ref<V: Visitor>(v: &mut V, e: &EffectRef) {
    match e {
        EffectRef::Use(s) | EffectRef::Spawn(s) => v.visit_span(s),
        EffectRef::Effect(t) => walk_type_ref(v, t),
        EffectRef::Claimed { claims, effect } => {
            for c in claims {
                walk_type_ref(v, c);
            }
            walk_type_ref(v, effect);
        }
    }
}

pub fn walk_deduction<V: Visitor>(v: &mut V, d: &Deduction) {
    v.visit_span(&d.span);
    match &d.target {
        DeductionTarget::Param { name, path } => {
            v.visit_ident(name);
            for p in path {
                v.visit_ident(p);
            }
        }
        DeductionTarget::Result { path } => {
            for p in path {
                v.visit_ident(p);
            }
        }
        DeductionTarget::Opaque => {}
    }
    match &d.kind {
        DeductionKind::Exhaustive { quals, reapplied } => {
            for q in quals.iter().chain(reapplied.iter()) {
                walk_type_ref(v, q);
            }
        }
        DeductionKind::Remove(quals) | DeductionKind::Preserve(quals) => {
            for q in quals {
                walk_type_ref(v, q);
            }
        }
        DeductionKind::With { others } => {
            for id in others {
                v.visit_ident(id);
            }
        }
        DeductionKind::Proj(ids) => {
            for id in ids {
                v.visit_ident(id);
            }
        }
        DeductionKind::KeepAll | DeductionKind::Moved | DeductionKind::Deferred => {}
    }
}

pub fn walk_type<V: Visitor>(v: &mut V, t: &Type) {
    v.visit_type(t);
    match t {
        Type::Named { qualifiers, base } => {
            for q in qualifiers {
                walk_type_ref(v, q);
            }
            walk_type_ref(v, base);
        }
        Type::QualifiedGroup {
            qualifiers,
            base,
            span,
        } => {
            v.visit_span(span);
            for q in qualifiers {
                walk_type_ref(v, q);
            }
            walk_type(v, base);
        }
        Type::Union { arms, span, .. } => {
            v.visit_span(span);
            for a in arms {
                walk_type(v, a);
            }
        }
        Type::Literal { span, .. } => v.visit_span(span),
        Type::StructArm { qualifiers, tag, fields, span } => {
            v.visit_span(span);
            for q in qualifiers {
                walk_type_ref(v, q);
            }
            v.visit_ident(tag);
            for f in fields {
                walk_field_decl(v, f);
            }
        }
        Type::Tuple { elems, span } => {
            v.visit_span(span);
            for e in elems {
                walk_type(v, e);
            }
        }
        Type::Array { elem, span } => {
            v.visit_span(span);
            walk_type(v, elem);
        }
        Type::Nullable { inner, span } => {
            v.visit_span(span);
            walk_type(v, inner);
        }
        Type::Spread { inner, span } => {
            v.visit_span(span);
            walk_type(v, inner);
        }
        Type::Marked { inner, span } => {
            v.visit_span(span);
            walk_type(v, inner);
        }
        Type::QualifiedLiteral { qualifier, value: _, span } => {
            v.visit_span(span);
            v.visit_ident(qualifier);
        }
        Type::Fn {
            params,
            param_names,
            effects,
            deductions,
            ret,
            span,
        } => {
            v.visit_span(span);
            for p in params {
                walk_type(v, p);
            }
            for n in param_names.iter().flatten() {
                v.visit_ident(n);
            }
            if let Some(effects) = effects {
                for e in effects {
                    walk_effect_ref(v, e);
                }
            }
            if let Some(ds) = deductions {
                for d in ds {
                    walk_deduction(v, d);
                }
            }
            walk_type(v, ret);
        }
    }
}

pub fn walk_type_ref<V: Visitor>(v: &mut V, t: &TypeRef) {
    v.visit_type_ref(t);
    v.visit_span(&t.span);
    v.visit_ident(&t.name);
    for a in t.args.iter().chain(t.value_args.iter()) {
        walk_type(v, a);
    }
    for f in &t.from {
        v.visit_ident(f);
    }
    if let Some(at) = &t.at {
        v.visit_ident(at);
    }
    if let Some(al) = &t.alias {
        v.visit_ident(al);
    }
}

pub fn walk_pattern<V: Visitor>(v: &mut V, p: &Pattern) {
    match p {
        Pattern::Ident(id) => v.visit_ident(id),
        Pattern::Tuple { elems, span } => {
            v.visit_span(span);
            for e in elems {
                walk_pattern(v, e);
            }
        }
        Pattern::Struct { fields, span } => {
            v.visit_span(span);
            for f in fields {
                v.visit_span(&f.span);
                v.visit_ident(&f.field);
                walk_pattern(v, &f.binding);
            }
        }
        Pattern::Arm { tag, binder, span } => {
            v.visit_span(span);
            v.visit_ident(tag);
            v.visit_ident(binder);
        }
    }
}

pub fn walk_block<V: Visitor>(v: &mut V, b: &Block) {
    v.visit_block(b);
    v.visit_span(&b.span);
    for s in &b.stmts {
        walk_stmt(v, s);
    }
}

pub fn walk_stmt<V: Visitor>(v: &mut V, s: &Stmt) {
    v.visit_stmt(s);
    match s {
        Stmt::Let {
            pattern,
            ty,
            value,
            span,
            ..
        } => {
            v.visit_span(span);
            walk_pattern(v, pattern);
            if let Some(t) = ty {
                walk_type(v, t);
            }
            walk_expr(v, value);
        }
        Stmt::Assign {
            target,
            value,
            span,
        } => {
            v.visit_span(span);
            walk_expr(v, target);
            walk_expr(v, value);
        }
        Stmt::Retype { target, retype, span } => {
            v.visit_span(span);
            walk_expr(v, target);
            walk_retype(v, retype);
        }
        Stmt::CompoundAssign { target, op_span, value, span, .. } => {
            v.visit_span(span);
            walk_expr(v, target);
            v.visit_span(op_span);
            walk_expr(v, value);
        }
        Stmt::Use {
            handler,
            with_items,
            span,
            ..
        } => {
            v.visit_span(span);
            walk_expr(v, handler);
            for w in with_items {
                walk_expr(v, w);
            }
        }
        Stmt::Alias(a) => {
            v.visit_span(&a.span);
            if let Some(fields) = &a.fields {
                for f in fields {
                    v.visit_ident(&f.field);
                    v.visit_ident(&f.name);
                }
            }
            if let Some(name) = &a.name {
                v.visit_ident(name);
            }
            walk_expr(v, &a.subject);
            for b in &a.bound {
                v.visit_ident(&b.name);
                walk_expr(v, &b.place);
            }
        }
        Stmt::Rename(r) => {
            v.visit_span(&r.span);
            v.visit_ident(&r.name);
            v.visit_ident(&r.target);
            for g in &r.generics {
                v.visit_ident(g);
            }
            for p in &r.params {
                v.visit_span(&p.span);
                v.visit_ident(&p.name);
                walk_type(v, &p.ty);
            }
        }
        Stmt::Expr(e) => walk_expr(v, e),
        Stmt::Comp(c) => walk_comp_stmt(v, c),
    }
}

pub fn walk_comp_ty<V: Visitor>(v: &mut V, t: &CompTy) {
    v.visit_span(&t.span);
    v.visit_ident(&t.root);
    for a in &t.args {
        walk_type(v, a);
    }
}

/// [comptime-eval] Every span, ident and type of a compile-time expression.
pub fn walk_comp_expr<V: Visitor>(v: &mut V, e: &CompExpr) {
    match e {
        CompExpr::Bool(_, span) | CompExpr::Char(_, span) | CompExpr::Str(_, span) | CompExpr::None(span) => v.visit_span(span),
        CompExpr::Int { span, .. } => v.visit_span(span),
        CompExpr::Name { id, args, span } => {
            v.visit_span(span);
            v.visit_ident(id);
            for a in args {
                walk_type(v, a);
            }
        }
        CompExpr::Proj { base, field, span } => {
            v.visit_span(span);
            walk_comp_expr(v, base);
            v.visit_ident(field);
        }
        CompExpr::Call { callee, args, span } => {
            v.visit_span(span);
            v.visit_ident(callee);
            for a in args {
                walk_comp_expr(v, a);
            }
        }
        CompExpr::Lambda { params, body, span } => {
            v.visit_span(span);
            for p in params {
                v.visit_ident(p);
            }
            walk_comp_expr(v, body);
        }
        CompExpr::Not(inner, span) | CompExpr::Neg(inner, span) => {
            v.visit_span(span);
            walk_comp_expr(v, inner);
        }
        CompExpr::Binary { lhs, rhs, span, .. } => {
            v.visit_span(span);
            walk_comp_expr(v, lhs);
            walk_comp_expr(v, rhs);
        }
        CompExpr::Is { subject, binders, pattern, span } => {
            v.visit_span(span);
            walk_comp_expr(v, subject);
            for b in binders {
                v.visit_ident(b);
            }
            match pattern {
                CompPattern::Type(t) => walk_type(v, t),
                CompPattern::Strs(lits) => {
                    for (_, s) in lits {
                        v.visit_span(s);
                    }
                }
            }
        }
    }
}

pub fn walk_comp_stmt<V: Visitor>(v: &mut V, c: &CompStmt) {
    match c {
        CompStmt::For {
            binder,
            seq,
            body,
            span,
        } => {
            v.visit_span(span);
            v.visit_ident(binder);
            walk_comp_expr(v, seq);
            walk_block(v, body);
        }
        CompStmt::If {
            cond,
            then,
            else_,
            span,
        } => {
            v.visit_span(span);
            walk_comp_expr(v, cond);
            walk_block(v, then);
            if let Some(b) = else_ {
                walk_block(v, b);
            }
        }
        CompStmt::WhenKind {
            ty,
            arms,
            span,
        } => {
            v.visit_span(span);
            walk_comp_ty(v, ty);
            for arm in arms {
                v.visit_span(&arm.span);
                walk_block(v, &arm.body);
            }
        }
        CompStmt::WhenName {
            binder,
            arms,
            span,
        } => {
            v.visit_span(span);
            v.visit_ident(binder);
            for arm in arms {
                v.visit_span(&arm.span);
                for (_, lit_span) in &arm.lits {
                    v.visit_span(lit_span);
                }
                walk_block(v, &arm.body);
            }
        }
        CompStmt::WhenType {
            ty,
            arms,
            span,
        } => {
            v.visit_span(span);
            walk_comp_ty(v, ty);
            for arm in arms {
                v.visit_span(&arm.span);
                for b in &arm.binders {
                    v.visit_ident(b);
                }
                walk_type(v, &arm.pattern);
                walk_block(v, &arm.body);
            }
        }
        CompStmt::WhenArms {
            value,
            binder,
            body,
            span,
        } => {
            v.visit_span(span);
            walk_expr(v, value);
            v.visit_ident(binder);
            walk_block(v, body);
        }
        CompStmt::Refuse { message, span } => {
            v.visit_span(span);
            walk_expr(v, message);
        }
        CompStmt::Let { name, value, span } => {
            v.visit_span(span);
            v.visit_ident(name);
            walk_comp_expr(v, value);
        }
    }
}

pub fn walk_struct_lit_field<V: Visitor>(v: &mut V, f: &StructLitField) {
    v.visit_struct_lit_field(f);
    v.visit_span(&f.span);
    match &f.kind {
        StructLitFieldKind::Named { name, value } => {
            v.visit_ident(name);
            walk_expr(v, value);
        }
        StructLitFieldKind::Spread(e) => walk_expr(v, e),
        StructLitFieldKind::InlineFor {
            binder,
            seq,
            entries,
        } => {
            v.visit_ident(binder);
            walk_comp_expr(v, seq);
            for e in entries {
                walk_struct_lit_field(v, e);
            }
        }
    }
}

pub fn walk_expr<V: Visitor>(v: &mut V, e: &Expr) {
    v.visit_expr(e);
    match e {
        Expr::Int { span, .. }
        | Expr::Float { span, .. }
        | Expr::Bool { span, .. }
        | Expr::Char { span, .. }
        | Expr::Placeholder { span }
        | Expr::Continue { span } => v.visit_span(span),
        Expr::Str { parts, span } => {
            v.visit_span(span);
            for p in parts {
                if let StrExprPart::Interp(inner) = p {
                    walk_expr(v, inner);
                }
            }
        }
        Expr::Ident(id) => v.visit_ident(id),
        Expr::Field { base, field, span, .. } => {
            v.visit_span(span);
            walk_expr(v, base);
            v.visit_ident(field);
        }
        Expr::TupleIndex { base, span, .. } => {
            v.visit_span(span);
            walk_expr(v, base);
        }
        Expr::Scoped {
            base,
            name,
            module,
            span,
        } => {
            v.visit_span(span);
            if let Some(b) = base {
                walk_expr(v, b);
            }
            v.visit_ident(name);
            for m in module {
                v.visit_ident(m);
            }
        }
        Expr::EffectScoped {
            base,
            name,
            effect,
            span,
        } => {
            v.visit_span(span);
            if let Some(b) = base {
                walk_expr(v, b);
            }
            v.visit_ident(name);
            v.visit_ident(effect);
        }
        Expr::Call {
            callee,
            type_args,
            args,
            named,
            span,
            ..
        } => {
            v.visit_span(span);
            walk_expr(v, callee);
            for t in type_args {
                walk_type(v, t);
            }
            for a in args {
                walk_expr(v, a);
            }
            for n in named {
                v.visit_span(&n.span);
                v.visit_ident(&n.name);
                walk_expr(v, &n.value);
            }
        }
        Expr::Index { base, index, to, span } => {
            v.visit_span(span);
            walk_expr(v, base);
            walk_expr(v, index);
            if let Some(to) = to {
                walk_expr(v, to);
            }
        }
        Expr::Tuple { elems, span } => {
            v.visit_span(span);
            for e in elems {
                walk_expr(v, e);
            }
        }
        Expr::StructLit { ty, fields, span } => {
            v.visit_span(span);
            if let Some(t) = ty {
                walk_type(v, t);
            }
            for f in fields {
                walk_struct_lit_field(v, f);
            }
        }
        Expr::Unary { operand, span, .. } => {
            v.visit_span(span);
            walk_expr(v, operand);
        }
        Expr::Binary { lhs, rhs, span, .. } => {
            v.visit_span(span);
            walk_expr(v, lhs);
            walk_expr(v, rhs);
        }
        Expr::Is {
            subject,
            check,
            binding,
            hole: _,
            head,
            span,
        } => {
            v.visit_span(span);
            walk_expr(v, subject);
            for c in check {
                walk_type_ref(v, c);
            }
            if let Some(b) = binding {
                v.visit_ident(b);
            }
            v.visit_span(head);
        }
        Expr::Retype { subject, retype, span } => {
            v.visit_span(span);
            walk_expr(v, subject);
            walk_retype(v, retype);
        }
        Expr::Tag { tag, payload, dot: _, span } => {
            v.visit_span(span);
            v.visit_ident(tag);
            walk_expr(v, payload);
        }
        Expr::QualifiedLiteral { qualifier, value: _, span } => {
            v.visit_span(span);
            v.visit_ident(qualifier);
        }
        Expr::SafeNav { base, access, span } => {
            v.visit_span(span);
            walk_expr(v, base);
            match access {
                SafeAccess::Field(field) => v.visit_ident(field),
                SafeAccess::Call { field, type_args, args, named } => {
                    v.visit_ident(field);
                    for t in type_args {
                        walk_type(v, t);
                    }
                    for a in args {
                        walk_expr(v, a);
                    }
                    for n in named {
                        v.visit_span(&n.span);
                        v.visit_ident(&n.name);
                        walk_expr(v, &n.value);
                    }
                }
            }
        }
        Expr::Assert {
            cond,
            message,
            span,
        } => {
            v.visit_span(span);
            walk_expr(v, cond);
            if let Some(m) = message {
                walk_expr(v, m);
            }
        }
        Expr::WhyNot { test, span } => {
            v.visit_span(span);
            walk_expr(v, test);
        }
        Expr::TypeQuery { place, span } | Expr::ProjQuery { place, span } | Expr::ProjAssert { place, span, .. } => {
            v.visit_span(span);
            walk_expr(v, place);
        }
        Expr::TypeAssert { place, ty, span } => {
            v.visit_span(span);
            walk_expr(v, place);
            if let Some(t) = ty {
                walk_type(v, t);
            }
        }
        Expr::Unreachable { message, span } | Expr::Todo { message, span } => {
            v.visit_span(span);
            if let Some(m) = message {
                walk_expr(v, m);
            }
        }
        Expr::IncDec { operand, span, .. } => {
            v.visit_span(span);
            walk_expr(v, operand);
        }
        Expr::If {
            branches,
            else_block,
            span,
        } => {
            v.visit_span(span);
            for (c, b) in branches {
                walk_expr(v, c);
                walk_block(v, b);
            }
            if let Some(b) = else_block {
                walk_block(v, b);
            }
        }
        Expr::When {
            binding,
            subject,
            branches,
            span,
            origin: _,
        } => {
            v.visit_span(span);
            if let Some(b) = binding {
                v.visit_ident(b);
            }
            walk_expr(v, subject);
            for br in branches {
                v.visit_span(&br.span);
                for c in br.check.iter().chain(br.or.iter().flatten()) {
                    walk_type_ref(v, c);
                }
                if let Some(b) = &br.binding {
                    v.visit_ident(b);
                }
                v.visit_span(&br.head);
                walk_block(v, &br.body);
            }
        }
        Expr::WhenCond {
            branches,
            else_block,
            span,
        } => {
            v.visit_span(span);
            for (c, b) in branches {
                walk_expr(v, c);
                walk_block(v, b);
            }
            walk_block(v, else_block);
        }
        // [loop-do] In source order: the body, then the condition.
        Expr::DoWhile { body, cond, span } => {
            v.visit_span(span);
            walk_block(v, body);
            walk_expr(v, cond);
        }
        Expr::While {
            cond,
            body,
            else_block,
            span,
        } => {
            v.visit_span(span);
            walk_expr(v, cond);
            walk_block(v, body);
            if let Some(b) = else_block {
                walk_block(v, b);
            }
        }
        Expr::For {
            pattern,
            iterable,
            body,
            else_block,
            span,
        } => {
            v.visit_span(span);
            walk_pattern(v, pattern);
            walk_expr(v, iterable);
            walk_block(v, body);
            if let Some(b) = else_block {
                walk_block(v, b);
            }
        }
        Expr::Lambda { params, effects, deductions, ret, body, span } => {
            v.visit_span(span);
            for p in params {
                v.visit_span(&p.span);
                v.visit_ident(&p.name);
                if let Some(t) = &p.ty {
                    walk_type(v, t);
                }
            }
            for e in effects.iter().flatten() {
                walk_effect_ref(v, e);
            }
            for d in deductions.iter().flatten() {
                walk_deduction(v, d);
            }
            if let Some(t) = ret {
                walk_type(v, t);
            }
            match body {
                LambdaBody::Expr(e) => walk_expr(v, e),
                LambdaBody::Block(b) => walk_block(v, b),
                // [expr-terminal-lambda] Filled before any walk; nothing to visit.
                LambdaBody::Terminal => {}
            }
        }
        Expr::Try { body, span } => {
            v.visit_span(span);
            walk_block(v, body);
        }
        Expr::Block { body, span, .. } => {
            v.visit_span(span);
            walk_block(v, body);
        }
        Expr::Elvis {
            subject,
            rhs,
            span,
        } => {
            v.visit_span(span);
            walk_expr(v, subject);
            walk_expr(v, rhs);
        }
        Expr::Pipe { lhs, rhs, span } | Expr::SafePipe { lhs, rhs, span } => {
            v.visit_span(span);
            walk_expr(v, lhs);
            walk_expr(v, rhs);
        }
        Expr::Return { value, span } | Expr::Break { value, span } => {
            v.visit_span(span);
            if let Some(val) = value {
                walk_expr(v, val);
            }
        }
        Expr::Spread { operand, span } => {
            v.visit_span(span);
            walk_expr(v, operand);
        }
        Expr::SelfScoped { name, span } => {
            v.visit_span(span);
            v.visit_ident(name);
        }
        Expr::SelfAddr { face, span } => {
            v.visit_span(span);
            walk_type_ref(v, face);
        }
        Expr::Spawn {
            handler,
            with_items,
            pool,
            join,
            span,
        } => {
            v.visit_span(span);
            walk_expr(v, handler);
            for w in with_items {
                walk_expr(v, w);
            }
            if let Some(p) = pool {
                walk_expr(v, p);
            }
            if let Some(j) = join {
                walk_expr(v, j);
            }
        }
        Expr::Use {
            handler,
            with_items,
            span,
            ..
        } => {
            v.visit_span(span);
            walk_expr(v, handler);
            for w in with_items {
                walk_expr(v, w);
            }
        }
        Expr::Project { base, effects, span } => {
            v.visit_span(span);
            walk_expr(v, base);
            for e in effects {
                walk_type_ref(v, e);
            }
        }
        Expr::Merge { items, span, .. } => {
            v.visit_span(span);
            for i in items {
                walk_expr(v, i);
            }
        }
        Expr::ReplyTo {
            member,
            captures,
            pool,
            span,
            ..
        } => {
            v.visit_span(span);
            v.visit_ident(member);
            for c in captures {
                walk_expr(v, c);
            }
            if let Some(p) = pool {
                walk_expr(v, p);
            }
        }
        Expr::WaitFor {
            binding,
            ty,
            body,
            span,
        } => {
            v.visit_span(span);
            v.visit_ident(binding);
            if let Some(t) = ty {
                walk_type(v, t);
            }
            walk_block(v, body);
        }
        Expr::FieldDefault { owner, field, ty, span } => {
            v.visit_span(span);
            walk_type(v, owner);
            v.visit_ident(field);
            walk_type(v, ty);
        }
        // [call-over] The written call, then each alternative's part types,
        // then the `else` block, in source order.
        Expr::Over { call, alts, else_block, span } => {
            v.visit_span(span);
            walk_expr(v, call);
            for alt in alts {
                walk_over_alt(v, alt);
            }
            if let Some(b) = else_block {
                walk_block(v, b);
            }
        }
        // [over-fn-value] The written name, the parts, the `else` block.
        Expr::OverFn { callee, alts, else_block, span, .. } => {
            v.visit_span(span);
            walk_expr(v, callee);
            for alt in alts {
                walk_over_alt(v, alt);
            }
            if let Some(b) = else_block {
                walk_block(v, b);
            }
        }
        Expr::Error { span } => v.visit_span(span),
        Expr::Sugar(sugar) => walk_sugar(v, sugar),
    }
}

/// [syntax-lowered] Every node of a piece of sugar as written.
pub fn walk_sugar<V: Visitor>(v: &mut V, sugar: &Sugar) {
    match sugar {
        Sugar::AsQual { subject, check, op, mark, span, .. } => {
            v.visit_span(span);
            walk_expr(v, subject);
            for c in check {
                walk_type_ref(v, c);
            }
            v.visit_span(op);
            v.visit_span(mark);
        }
        Sugar::Is { subject, checks, binding, not, head, span } => {
            v.visit_span(span);
            walk_expr(v, subject);
            for c in checks.iter().flatten() {
                walk_type_ref(v, c);
            }
            if let Some(b) = binding {
                v.visit_ident(b);
            }
            if let Some(n) = not {
                v.visit_span(n);
            }
            v.visit_span(head);
        }
        Sugar::Pair { key, value, span } => {
            v.visit_span(span);
            walk_expr(v, key);
            walk_expr(v, value);
        }
        Sugar::UseOn { handler, with_items, pool, span } => {
            v.visit_span(span);
            walk_expr(v, handler);
            for w in with_items {
                walk_expr(v, w);
            }
            walk_expr(v, pool);
        }
        Sugar::TrailingReply { base, reply, span } => {
            v.visit_span(span);
            walk_expr(v, base);
            walk_expr(v, reply);
        }
        Sugar::Fields { base, fields, span } => {
            v.visit_span(span);
            walk_expr(v, base);
            for f in fields {
                v.visit_ident(f);
            }
        }
        Sugar::RecvCall { base, call, span } => {
            v.visit_span(span);
            walk_expr(v, base);
            walk_expr(v, call);
        }
    }
}
