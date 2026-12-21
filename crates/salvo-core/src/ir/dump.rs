//! The text form of the IR (IR record §8): for inspection and golden tests, not
//! for parsing back.

use std::fmt::Write;

use crate::ir::*;

pub struct Dumper<'a> {
    program: &'a Program,
    out: String,
    /// [ir-linear-check] Inline leak notes: each leak's span and message. When
    /// a dumped statement carries a leak's span, ` !!! <message>` is appended
    /// to that line, so a reader sees the leak beside the point that produced
    /// it rather than in a block after the fn.
    leaks: &'a [(Span, String)],
}

impl<'a> Dumper<'a> {
    pub fn module(program: &'a Program, module: &Module) -> String {
        Self::module_with_leaks(program, module, &[])
    }

    /// Dump `module`, inlining each leak in `leaks` on the line whose statement
    /// shares its span.
    pub fn module_with_leaks(program: &'a Program, module: &Module, leaks: &'a [(Span, String)]) -> String {
        // [dump-spelling] A keyed type reads `module/Name` here.
        crate::types::with_keys_shown(|| Self::module_in(program, module, leaks))
    }

    fn module_in(program: &'a Program, module: &Module, leaks: &'a [(Span, String)]) -> String {
        let mut d = Dumper { program, out: String::new(), leaks };
        let _ = writeln!(d.out, "module {}", module.path.slashed());
        for decl in &module.decls {
            d.out.push('\n');
            d.decl(decl);
        }
        d.out
    }

    fn name_of(&self, id: &DeclId) -> String {
        self.program.ref_name(id)
    }

    fn type_params(&mut self, tps: &[TypeParam]) {
        if tps.is_empty() {
            return;
        }
        let parts: Vec<String> = tps
            .iter()
            .map(|t| if t.canbe_linear { format!("{} canbe linear", t.name) } else { t.name.clone() })
            .collect();
        let _ = write!(self.out, "<{}>", parts.join(", "));
    }

    fn params(&mut self, params: &[Param]) {
        let mut first = true;
        for p in params {
            if !first {
                self.out.push_str(", ");
            }
            first = false;
            let mode = match p.mode {
                PassMode::Moved => "moved ",
                PassMode::Lent => "lent ",
                PassMode::LentMut => "lent_mut ",
            };
            let _ = write!(self.out, "{mode}{}{}: {}", if p.variadic { "..." } else { "" }, p.local.0, p.ty);
        }
    }

    fn decl(&mut self, decl: &Decl) {
        match decl {
            Decl::Struct(s) => {
                let _ = write!(
                    self.out,
                    "{}{}{}struct {}",
                    if s.exported { "export " } else { "" },
                    if s.opaque { "opaque " } else { "" },
                    if s.linear { "linear " } else { "" },
                    s.name
                );
                self.type_params(&s.type_params);
                if s.canbe_mut {
                    self.out.push_str(" canbe Mut");
                }
                if s.has_wire_form {
                    self.out.push_str(" wire");
                }
                self.out.push_str(" {\n");
                for f in &s.fields {
                    let _ = write!(self.out, "  {}{}: {}", if f.canbe_mut { "canbe_mut " } else { "" }, f.name, f.ty);
                    if let Some(d) = &f.default {
                        self.out.push_str(" = ");
                        self.expr(d, 1);
                    }
                    self.out.push('\n');
                }
                self.out.push_str("}\n");
            }
            Decl::Enum(e) => {
                let _ = write!(self.out, "enum {}", e.name);
                if let Some(h) = &e.protocol_hash {
                    let _ = write!(self.out, " [proto {h}]");
                }
                self.out.push_str(" {\n");
                for v in &e.variants {
                    let fs: Vec<String> = v.fields.iter().map(|(n, t)| format!("{n}: {t}")).collect();
                    let _ = writeln!(self.out, "  {}({})", v.name, fs.join(", "));
                }
                self.out.push_str("}\n");
            }
            Decl::Union(u) => {
                let _ = write!(self.out, "{}union {}", if u.exported { "export " } else { "" }, u.name);
                self.type_params(&u.type_params);
                let _ = writeln!(self.out, " = {}", &u.ty);
            }
            Decl::Interface(i) => {
                let _ = write!(
                    self.out,
                    "{}{}interface {}",
                    if i.exported { "export " } else { "" },
                    if i.actor { "actor " } else { "" },
                    i.name
                );
                self.type_params(&i.type_params);
                if !i.prereqs.is_empty() {
                    let ps: Vec<String> = i.prereqs.iter().map(|t| t.to_string()).collect();
                    let _ = write!(self.out, " [{}]", ps.join(", "));
                }
                self.out.push_str(" {\n");
                for m in &i.members {
                    let _ = write!(self.out, "  {}fn {}", if m.send { "send " } else { "" }, m.name);
                    if m.emitted_name != m.name {
                        let _ = write!(self.out, " as {}", m.emitted_name);
                    }
                    self.type_params(&m.type_params);
                    self.out.push('(');
                    self.params(&m.params);
                    let _ = writeln!(self.out, ") -> {}", m.ret);
                }
                self.out.push_str("}\n");
            }
            Decl::Impl(h) => {
                let _ = write!(
                    self.out,
                    "{}{}{}{}impl {}",
                    if h.exported { "export " } else { "" },
                    if h.platform { "platform " } else { "" },
                    if h.threadsafe { "threadsafe " } else { "" },
                    if h.intrinsic { "intrinsic " } else { "" },
                    h.name
                );
                self.type_params(&h.type_params);
                self.out.push('(');
                self.params(&h.ctor_params);
                self.out.push(')');
                let faces: Vec<String> = h.faces.iter().map(|f| f.to_string()).collect();
                let _ = write!(self.out, " for {}", faces.join(", "));
                if !h.deps.is_empty() {
                    let ds: Vec<String> = h.deps.iter().map(|t| t.to_string()).collect();
                    let _ = write!(self.out, " deps [{}]", ds.join(", "));
                }
                let _ = writeln!(self.out, "{} {{", if h.stateful { " stateful" } else { "" });
                if let Some(m) = &h.mailbox {
                    self.out.push_str("  mailbox ");
                    self.expr(m, 1);
                    self.out.push('\n');
                }
                for f in &h.state {
                    let _ = write!(self.out, "  state {}: {}", f.name, f.ty);
                    if let Some(d) = &f.default {
                        self.out.push_str(" = ");
                        self.expr(d, 1);
                    }
                    self.out.push('\n');
                }
                if let Some(init) = &h.init {
                    self.fn_decl(init, 1);
                }
                for m in &h.members {
                    self.fn_decl(m, 1);
                }
                self.out.push_str("}\n");
            }
            Decl::Fn(f) => self.fn_decl(f, 0),
            Decl::Static(st) => {
                let _ = write!(self.out, "static {}: {} ", st.local.0, st.ty);
                self.block(&Block { stmts: st.stmts.clone(), value: None, span: st.span }, 0);
                self.out.push('\n');
            }
            Decl::PlatformType(t) => {
                let _ = write!(
                    self.out,
                    "{}{}platform type {}",
                    if t.exported { "export " } else { "" },
                    if t.linear { "linear " } else { "" },
                    t.name
                );
                self.type_params(&t.type_params);
                if t.canbe_mut {
                    self.out.push_str(" canbe Mut");
                }
                self.out.push('\n');
            }
        }
    }

    fn fn_decl(&mut self, f: &FnDecl, indent: usize) {
        let pad = "  ".repeat(indent);
        let kind = match f.kind {
            FnKind::Plain | FnKind::Member { .. } => "",
            FnKind::Intrinsic => "intrinsic ",
            FnKind::Platform => "platform ",
            FnKind::Qualifies => "qualifies ",
        };
        let shown = if matches!(f.kind, FnKind::Member { .. }) { f.name.clone() } else { self.name_of(&f.id) };
        let _ = write!(self.out, "{pad}{}{kind}fn {}", if f.exported { "export " } else { "" }, shown);
        self.type_params(&f.type_params);
        self.out.push('(');
        // Effects, declared, implicits: separated by `;` in the dump.
        let n = f.params.len();
        let declared_end = n - f.implicit_params;
        let mut first = true;
        for (i, p) in f.params.iter().enumerate() {
            if i == f.effect_params && f.effect_params > 0 {
                self.out.push_str("; ");
                first = true;
            }
            if i == declared_end && f.implicit_params > 0 {
                self.out.push_str("; ?");
                first = true;
            }
            if !first {
                self.out.push_str(", ");
            }
            first = false;
            self.params(std::slice::from_ref(p));
        }
        let _ = write!(self.out, ") -> {}", f.ret);
        if !f.borrows.is_empty() {
            let bs: Vec<String> = f.borrows.iter().map(|i| f.params[*i].local.0.clone()).collect();
            let _ = write!(self.out, " borrows [{}]", bs.join(", "));
        }
        if !f.holds.is_empty() {
            let hs: Vec<String> = f.holds.iter().map(|(a, b)| format!("{} <- {}", f.params[*a].local.0, f.params[*b].local.0)).collect();
            let _ = write!(self.out, " holds [{}]", hs.join(", "));
        }
        if let Some(t) = &f.throws {
            let _ = write!(self.out, " throws {t}");
        }
        // [proj-anchor] which container each handle parameter names.
        let ref_anchors = super::sig::ref_anchors(super::sig::Sig::of(f));
        if !ref_anchors.is_empty() {
            let name = |i: usize| f.params[i].local.0.clone();
            let entries: Vec<String> =
                ref_anchors.iter().map(|(a, c)| format!("{} in {}", name(*a), name(*c))).collect();
            let _ = write!(self.out, " anchors {}", entries.join(", "));
        }
        match &f.body {
            None => self.out.push('\n'),
            Some(b) => {
                self.out.push(' ');
                self.block(b, indent);
                self.out.push('\n');
            }
        }
    }

    fn block(&mut self, b: &Block, indent: usize) {
        let pad = "  ".repeat(indent + 1);
        self.out.push_str("{\n");
        for s in &b.stmts {
            self.out.push_str(&pad);
            self.stmt(s, indent + 1);
            self.inline_leaks(dump_stmt_span(s));
            self.out.push('\n');
        }
        if let Some(v) = &b.value {
            self.out.push_str(&pad);
            self.out.push_str("value ");
            self.expr(v, indent + 1);
            self.inline_leaks(v.span);
            self.out.push('\n');
        }
        let _ = write!(self.out, "{}}}", "  ".repeat(indent));
    }

    /// [ir-linear-check] Append ` !!! <message>` for every leak whose span is
    /// `span` — called right after a statement/value line is written, so a
    /// leak lands at the end of the line that produced it.
    fn inline_leaks(&mut self, span: Span) {
        if span == Span::default() {
            return;
        }
        for (s, msg) in self.leaks {
            if *s == span {
                let _ = write!(self.out, "  !!! {msg}");
            }
        }
    }

    /// [error-trace-element] The place a failure is recorded at, when the node records one.
    fn site(&mut self, site: &Option<Hop>) {
        if let Some(h) = site {
            let _ = write!(self.out, " site[{} {} in {}]", h.kind.word(), h.at, h.function);
        }
    }

    /// [error-trace-cause] Where a throw reads a trace from.
    fn source(&mut self, s: &TraceSource) {
        match s {
            TraceSource::Local(l) => self.out.push_str(&l.0),
            TraceSource::Place(p) => {
                self.out.push_str("place ");
                self.place(p, 0);
            }
        }
    }

    fn place(&mut self, p: &Place, indent: usize) {
        self.out.push_str(&p.root.0);
        for s in &p.steps {
            match s {
                Step::Field(f) => {
                    let _ = write!(self.out, ".{f}");
                }
                Step::Tuple(i) => {
                    let _ = write!(self.out, ".{i}");
                }
                Step::Index(e) => {
                    self.out.push('[');
                    self.expr(e, indent);
                    self.out.push(']');
                }
            }
        }
    }

    fn stmt(&mut self, s: &Stmt, indent: usize) {
        match s {
            Stmt::Loop { id, kind, body } => {
                let _ = write!(self.out, "loop#{} ", id.0);
                // [loop-do] What the builder lowered a `do` loop to.
                if *kind == LoopKind::DoWhile {
                    self.out.push_str("do-while ");
                }
                self.block(body, indent);
            }
            Stmt::ForEach { id, local, ty, iterable, body } => {
                // [proj-type] A projection's own `in` is bracketed, so the
                // loop's `in` reads as the loop's.
                if ty.presents_proj() {
                    let _ = write!(self.out, "foreach#{} {}: ({ty}) in ", id.0, local.0);
                } else {
                    let _ = write!(self.out, "foreach#{} {}: {ty} in ", id.0, local.0);
                }
                self.expr(iterable, indent);
                self.out.push(' ');
                self.block(body, indent);
            }
            Stmt::Let { id, local, ty, value } => {
                let _ = write!(self.out, "bind#{} let {}: {ty} = ", id.0, local.0);
                self.expr(value, indent);
            }
            Stmt::Unpack { id, locals, from, from_ty: _, variant } => {
                let ls: Vec<String> = locals.iter().map(|(l, t)| format!("{}: {t}", l.0)).collect();
                let _ = write!(self.out, "unpack#{} ({}) = ", id.0, ls.join(", "));
                self.place(from, indent);
                let _ = write!(self.out, " as variant {variant}");
            }
            Stmt::Alias { id, local, ty, place } => {
                let _ = write!(self.out, "alias#{} {}: {ty} = ", id.0, local.0);
                self.place(place, indent);
            }
            Stmt::Retype { id, local, ty, reads, from, from_ty, steps, because } => {
                let _ = write!(self.out, "retype#{} ", id.0);
                self.place(from, indent);
                let _ = write!(self.out, ": {from_ty} -> {ty}, reads {reads}");
                for s in steps {
                    if let crate::check::ConvertStep::DropMut { .. } = s {
                        self.out.push_str(" by drop-mut");
                    }
                }
                if let Some(local) = local {
                    let _ = write!(self.out, " bound {}[{}]", local.0, justification(because));
                }
            }
            Stmt::Narrow { id, local, ty, from, from_ty: _, because, trace } => {
                let why = justification(because);
                let _ = write!(self.out, "narrow#{}[{why}] {}: {ty} = ", id.0, local.0);
                self.place(from, indent);
                // [error-trace-store] The trace read when the `Err` arm was selected.
                if let Some(t) = trace {
                    let _ = write!(self.out, " trace {}: Trace", t.0);
                }
            }
            Stmt::Assign { place, value } => {
                self.out.push_str("assign ");
                self.place(place, indent);
                self.out.push_str(" = ");
                self.expr(value, indent);
            }
            Stmt::Expr(e) => self.expr(e, indent),
            Stmt::Return(None, _) => self.out.push_str("return"),
            Stmt::Return(Some(e), _) => {
                self.out.push_str("return ");
                self.expr(e, indent);
            }
            Stmt::Break => self.out.push_str("break"),
            Stmt::Continue => self.out.push_str("continue"),
            Stmt::Obligation(o) => {
                let kind = match o.kind {
                    ObligationKind::GainParams => "gain-params",
                    ObligationKind::Gain => "gain",
                    ObligationKind::Release => "release",
                    ObligationKind::Discharge => "discharge",
                };
                let _ = write!(self.out, "obligation {kind} [");
                for (i, r) in o.refs.iter().enumerate() {
                    if i > 0 {
                        self.out.push_str(", ");
                    }
                    self.place(&r.place, indent);
                    if let Some(arms) = &r.arms {
                        let a: Vec<String> = arms.iter().map(|a| a.to_string()).collect();
                        let _ = write!(self.out, ".arms{{{}}}", a.join(","));
                    }
                    if !r.container_fields.is_empty() {
                        let _ = write!(self.out, ".fields{{{}}}", r.container_fields.join(","));
                    }
                }
                self.out.push(']');
            }
        }
    }

    fn args(&mut self, args: &[Expr], indent: usize) {
        self.out.push('(');
        for (i, a) in args.iter().enumerate() {
            if i > 0 {
                self.out.push_str(", ");
            }
            self.expr(a, indent);
        }
        self.out.push(')');
    }

    fn type_args(&mut self, tys: &[Ty]) {
        if tys.is_empty() {
            return;
        }
        let parts: Vec<String> = tys.iter().map(|t| t.to_string()).collect();
        let _ = write!(self.out, "<{}>", parts.join(", "));
    }

    fn fn_ref(&mut self, r: &FnRef) {
        match r {
            FnRef::Decl(id) => {
                let n = self.name_of(id);
                self.out.push_str(&n);
            }
            FnRef::Local(l) => {
                let _ = write!(self.out, "local {}", l.0);
            }
        }
    }

    /// [union-convert] One payload rebuild, as the dump prints it.
    fn rebuild(r: &crate::union_convert::Rebuild) -> String {
        let map: Vec<String> = r.arms.iter().map(|a| a.map_or("_".to_string(), |j| j.to_string())).collect();
        let inner: String = r.inner.iter().enumerate().filter_map(|(i, r)| r.as_ref().map(|r| format!("{{{i}: {}}}", Self::rebuild(r)))).collect();
        format!("[{} -> {}]#[{}]{inner}", r.from, r.to, map.join(", "))
    }

    pub fn expr(&mut self, e: &Expr, indent: usize) {
        match &e.kind {
            ExprKind::Int(v) => {
                let _ = write!(self.out, "{v}");
            }
            ExprKind::Long(v) => {
                let _ = write!(self.out, "{v}L");
            }
            // [dump-spelling] Literals as Salvo writes them, the printer's
            // spelling [ast-print].
            ExprKind::Float(v) => self.out.push_str(&salvo_syntax::print::float_text(*v, true)),
            ExprKind::Double(v) => self.out.push_str(&salvo_syntax::print::float_text(*v, false)),
            ExprKind::Bool(v) => {
                let _ = write!(self.out, "{v}");
            }
            ExprKind::Char(c) => self.out.push_str(&salvo_syntax::print::quote_char(*c)),
            ExprKind::Str(s) => self.out.push_str(&salvo_syntax::print::quote_str(s)),
            ExprKind::Unit => self.out.push_str("unit"),
            ExprKind::MakeNone => {
                let _ = write!(self.out, "none[{}]", e.ty);
            }
            ExprKind::Read { place, consume, .. } => {
                self.out.push_str(if *consume { "!read " } else { "read " });
                self.place(place, indent);
            }
            ExprKind::Call { target, type_args, args, site, .. } => {
                self.out.push_str("call ");
                self.fn_ref(target);
                self.type_args(type_args);
                self.args(args, indent);
                self.site(site);
            }
            ExprKind::HandlerCall { instance, member, args, site } => {
                self.out.push_str("handler_call ");
                match member {
                    HandlerMember::Face(m) => {
                        let n = self.program.member_name(m);
                        self.out.push_str(&n);
                    }
                    HandlerMember::Own(n) => self.out.push_str(n),
                }
                self.out.push('(');
                self.expr(instance, indent);
                for a in args {
                    self.out.push_str(", ");
                    self.expr(a, indent);
                }
                self.out.push(')');
                self.site(site);
            }
            ExprKind::MemberCall { instance, member, type_args, args, site, .. } => {
                self.out.push_str("member ");
                let n = self.program.member_name(member);
                self.out.push_str(&n);
                self.type_args(type_args);
                self.out.push('(');
                self.expr(instance, indent);
                for a in args {
                    self.out.push_str(", ");
                    self.expr(a, indent);
                }
                self.out.push(')');
                self.site(site);
            }
            // [ir-dump] Inline, as the source spells it. Every binary operation
            // is parenthesized, and a unary operand always is, so `!(read x)`
            // never reads as the consuming `!read x`.
            ExprKind::Op { op, args } => {
                // [ast-print] A binary operation's symbol is the printer's.
                use salvo_syntax::ast::BinaryOp as B;
                let binary = |b: B| salvo_syntax::print::binary_symbol(b);
                let sym = match op {
                    Op::Add => binary(B::Add),
                    Op::Sub => binary(B::Sub),
                    Op::Mul => binary(B::Mul),
                    Op::Div => binary(B::Div),
                    Op::Rem => binary(B::Rem),
                    Op::And => binary(B::And),
                    Op::Or => binary(B::Or),
                    Op::Lt => binary(B::Lt),
                    Op::Gt => binary(B::Gt),
                    Op::LtEq => binary(B::LtEq),
                    Op::GtEq => binary(B::GtEq),
                    Op::Eq => binary(B::Eq),
                    Op::NotEq => binary(B::NotEq),
                    Op::Not => "!",
                    Op::Neg => "-",
                };
                match args.as_slice() {
                    [x] => {
                        // A binary operand brings its own parentheses.
                        let bracketed = matches!(&x.kind, ExprKind::Op { args, .. } if args.len() == 2);
                        self.out.push_str(sym);
                        if !bracketed {
                            self.out.push('(');
                        }
                        self.expr(x, indent);
                        if !bracketed {
                            self.out.push(')');
                        }
                    }
                    [l, r] => {
                        self.out.push('(');
                        self.expr(l, indent);
                        let _ = write!(self.out, " {sym} ");
                        self.expr(r, indent);
                        self.out.push(')');
                    }
                    _ => {
                        let _ = write!(self.out, "op {op:?}");
                        self.args(args, indent);
                    }
                }
            }
            ExprKind::Construct { fields } => {
                let _ = write!(self.out, "construct {} {{", e.ty);
                for (i, (n, v)) in fields.iter().enumerate() {
                    if i > 0 {
                        self.out.push(',');
                    }
                    let _ = write!(self.out, " {n}: ");
                    self.expr(v, indent);
                }
                self.out.push_str(" }");
            }
            ExprKind::MakeUnion { arm, value, union } => {
                let named = union.as_ref().map(|u| format!("={}.{}", u.union, u.tag)).unwrap_or_default();
                let _ = write!(self.out, "make_union[{}]#{arm}{named}(", e.ty);
                self.expr(value, indent);
                self.out.push(')');
            }
            ExprKind::Rewrap { from, value, arms, inner } => {
                let map: Vec<String> = arms.iter().map(|a| a.map_or("_".to_string(), |j| j.to_string())).collect();
                let _ = write!(self.out, "rewrap[{from} -> {}]#[{}]", e.ty, map.join(", "));
                for (i, r) in inner.iter().enumerate() {
                    if let Some(r) = r {
                        let _ = write!(self.out, "{{{i}: {}}}", Self::rebuild(r));
                    }
                }
                self.out.push('(');
                self.expr(value, indent);
                self.out.push(')');
            }
            ExprKind::DropMut { value } => {
                self.out.push_str("drop_mut(");
                self.expr(value, indent);
                self.out.push(')');
            }
            ExprKind::IntoMut { value } => {
                self.out.push_str("into_mut(");
                self.expr(value, indent);
                self.out.push(')');
            }
            ExprKind::UnwrapArm { value, .. } => {
                self.out.push_str("unwrap_arm(");
                self.expr(value, indent);
                self.out.push(')');
            }
            ExprKind::WrapArm { value, .. } => {
                self.out.push_str("wrap_arm(");
                self.expr(value, indent);
                self.out.push(')');
            }
            ExprKind::Held { value, .. } => {
                self.out.push_str("held(");
                self.expr(value, indent);
                self.out.push(')');
            }
            ExprKind::BorrowAs { value, arms } => {
                let pairs: Vec<String> = arms
                    .iter()
                    .map(|a| match &a.from {
                        Some(f) => format!("{f} -> {}", a.to),
                        None => format!("_ -> {}", a.to),
                    })
                    .collect();
                let _ = write!(self.out, "borrow_as[{}](", pairs.join(", "));
                self.expr(value, indent);
                self.out.push(')');
            }
            ExprKind::Tuple(es) => {
                self.out.push_str("tuple");
                self.args(es, indent);
            }
            ExprKind::List(es) => {
                let _ = write!(self.out, "list[{}]", e.ty);
                self.args(es, indent);
            }
            ExprKind::Array(es) => {
                let _ = write!(self.out, "array[{}]", e.ty);
                self.args(es, indent);
            }
            ExprKind::Concat(es) => {
                self.out.push_str("concat");
                self.args(es, indent);
            }
            ExprKind::Branch { id, arms, otherwise } => {
                let _ = write!(self.out, "branch#{}", id.0);
                for (i, (c, b)) in arms.iter().enumerate() {
                    let _ = write!(self.out, " cond#{i} ");
                    self.expr(c, indent);
                    self.out.push(' ');
                    self.block(b, indent);
                }
                if let Some(o) = otherwise {
                    self.out.push_str(" else ");
                    self.block(o, indent);
                }
            }
            ExprKind::Switch { id, subject, arms } => {
                let _ = write!(self.out, "switch#{} ", id.0);
                self.expr(subject, indent);
                self.out.push_str(" {\n");
                let pad = "  ".repeat(indent + 1);
                for (i, arm) in arms.iter().enumerate() {
                    let test = arm_test_text(&arm.test);
                    let _ = write!(self.out, "{pad}arm#{i} ({test}) ");
                    self.block(&arm.body, indent + 1);
                    self.out.push('\n');
                }
                let _ = write!(self.out, "{}}}", "  ".repeat(indent));
            }
            ExprKind::Test { id, subject, test } => {
                let t = arm_test_text(test);
                let _ = write!(self.out, "check#{} (", id.0);
                self.expr(subject, indent);
                let _ = write!(self.out, " is {t})");
            }
            ExprKind::Lambda { params, ret, body, captures } => {
                self.out.push_str("lambda(");
                self.params(params);
                let _ = write!(self.out, ") -> {ret}");
                if !captures.is_empty() {
                    let cs: Vec<String> = captures
                        .iter()
                        .map(|c| {
                            format!(
                                "{}{}{}",
                                if c.consumed { "!" } else { "" },
                                if c.mutable { "mut " } else { "" },
                                c.local.0
                            )
                        })
                        .collect();
                    let _ = write!(self.out, " captures [{}]", cs.join(", "));
                }
                self.out.push(' ');
                self.block(body, indent);
            }
            ExprKind::FnValue(r) => {
                self.out.push_str("fn ");
                self.fn_ref(r);
            }
            ExprKind::Try { body, site } => {
                let _ = write!(self.out, "try[{}]", e.ty);
                self.site(site);
                self.out.push(' ');
                self.block(body, indent);
            }
            ExprKind::Throw { message, origin, cause, site } => {
                self.out.push_str("throw(");
                self.expr(message, indent);
                self.out.push(')');
                if let ThrowOrigin::Continue(s) = origin {
                    self.out.push_str(" continues ");
                    self.source(s);
                }
                if let Some(s) = cause {
                    self.out.push_str(" cause ");
                    self.source(s);
                }
                self.site(site);
            }
            ExprKind::Assert { cond, message, at } => {
                self.out.push_str("assert(");
                self.expr(cond, indent);
                if let Some(m) = message {
                    self.out.push_str(", ");
                    self.expr(m, indent);
                }
                let _ = write!(self.out, ") at {at}");
            }
            ExprKind::Unreachable { message, at } => {
                self.out.push_str("unreachable(");
                if let Some(m) = message {
                    self.expr(m, indent);
                }
                let _ = write!(self.out, ") at {at}");
            }
            ExprKind::Spawn { handler, deps, pool, join, effects } => {
                let _ = write!(self.out, "spawn[{}](", e.ty);
                self.expr(handler, indent);
                if !deps.is_empty() {
                    self.out.push_str(", deps: ");
                    self.args(deps, indent);
                }
                if let Some(p) = pool {
                    self.out.push_str(", on: ");
                    self.expr(p, indent);
                }
                if let Some(j) = join {
                    self.out.push_str(", in: ");
                    self.expr(j, indent);
                }
                self.out.push(')');
                let es: Vec<String> = effects.iter().map(|t| t.to_string()).collect();
                let _ = write!(self.out, " serves [{}]", es.join(", "));
            }
            ExprKind::Send { addr, member, args } => {
                self.out.push_str("send ");
                let n = self.program.member_name(member);
                let _ = write!(self.out, "{n}(");
                self.expr(addr, indent);
                for a in args {
                    self.out.push_str(", ");
                    self.expr(a, indent);
                }
                self.out.push(')');
            }
            ExprKind::ReplyTo { target, captures, gated, pool } => {
                let _ = write!(self.out, "replyto{} ", if *gated { "!" } else { "" });
                match target {
                    ReplyTarget::Member(m) => self.out.push_str(m),
                    ReplyTarget::Task { target, effects } => {
                        self.out.push_str("task ");
                        let n = self.name_of(target);
                        self.out.push_str(&n);
                        if !effects.is_empty() {
                            self.out.push_str(" effects");
                            self.args(effects, indent);
                        }
                    }
                }
                self.args(captures, indent);
                if let Some(p) = pool {
                    self.out.push_str(" on ");
                    self.expr(p, indent);
                }
            }
            ExprKind::WaitFor { local, token_ty, body } => {
                let _ = write!(self.out, "waitfor {}: {token_ty} ", local.0);
                self.block(body, indent);
            }
            ExprKind::Spread { value } => {
                self.out.push_str("...");
                self.expr(value, indent);
            }
            ExprKind::CarryTrace { value, source } => {
                self.out.push_str("carry_trace(");
                self.expr(value, indent);
                self.out.push_str(", ");
                self.source(source);
                self.out.push(')');
            }
            ExprKind::Returned { value, site } => {
                self.out.push_str("returned(");
                self.expr(value, indent);
                let _ = write!(self.out, ", site[{} {} in {}])", site.kind.word(), site.at, site.function);
            }
            ExprKind::Present { value } => {
                self.out.push_str("present(");
                self.expr(value, indent);
                self.out.push(')');
            }
            ExprKind::Widen { value } => {
                let _ = write!(self.out, "widen[{}](", e.ty);
                self.expr(value, indent);
                self.out.push(')');
            }
            ExprKind::Handle { instance } => {
                let _ = write!(self.out, "handle[{}](", e.ty);
                self.expr(instance, indent);
                self.out.push(')');
            }
            ExprKind::AddrInstance { addr } => {
                self.out.push_str("instance_at(");
                self.expr(addr, indent);
                self.out.push(')');
            }
            ExprKind::SelfAddr => self.out.push_str("self_addr"),
            ExprKind::SelfSend { member, args } => {
                let _ = write!(self.out, "self_send {member}");
                self.args(args, indent);
            }
            ExprKind::OwnCall { member, args, .. } => {
                let _ = write!(self.out, "own_call {member}");
                self.args(args, indent);
            }
            ExprKind::Unsupported(what) => {
                let _ = write!(self.out, "UNSUPPORTED({what})");
            }
            // [proj-query] [proj-assert] Stripped before the dump's build
            // returns; shown for an IR that keeps it.
            ExprKind::ProjProbe(p) => match &p.expect {
                None => {
                    let _ = write!(self.out, "proj?({})", p.shown);
                }
                Some(roots) => {
                    let _ = write!(self.out, "proj!({}: {})", p.shown, if roots.is_empty() { "None".to_string() } else { roots.join(" ") });
                }
            },
        }
    }
}

/// [ir-linear-check] The span a leak on this statement would carry, matched
/// against each leak's span to place its inline note. A leak's span is the
/// point an obligation was gained — a binding/return/assign value's span — so
/// it lands on that readable line rather than on the (same-span) `obligation
/// gain` directive, which is excluded to avoid a double note.
/// `Span::default()` for a statement that gains nothing, so it never matches.
fn dump_stmt_span(s: &Stmt) -> Span {
    match s {
        Stmt::Return(Some(e), _) | Stmt::Expr(e) | Stmt::Let { value: e, .. } | Stmt::Assign { value: e, .. } => e.span,
        _ => Span::default(),
    }
}

/// An arm test as the dump prints it.
fn arm_test_text(test: &ArmTest) -> String {
    match test {
        ArmTest::Arm(a) => format!("arm {a}"),
        ArmTest::Arms(a) => format!("arms {a:?}"),
        ArmTest::None => "none".to_string(),
        ArmTest::Lit(ls) => format!("lit {}", ls.iter().map(|a| format!("{}{}{:?}", a.arm, if a.negate { " not " } else { " " }, a.lits)).collect::<Vec<_>>().join(" | ")),
        // [when-union-head]
        ArmTest::OrNone(inner) => format!("none or {}", arm_test_text(inner)),
        ArmTest::Else => "else".to_string(),
    }
}

/// How a narrowing names what justifies it.
fn justification(because: &Justification) -> String {
    match because {
        Justification::Test { test } => format!("check#{}", test.0),
        Justification::Arm { switch, arm } => format!("switch#{}.arm#{arm}", switch.0),
        // [op-safe-nav] `?.` marks the hint: the present arm of a
        // safe-navigation switch, which backends reconstruct as a
        // native optional chain.
        Justification::SafeNav { switch } => format!("switch#{}.?.", switch.0),
        Justification::Cond { branch, arm } => format!("branch#{}.cond#{arm}", branch.0),
        Justification::After { branch, arm } => format!("after branch#{}.cond#{arm}", branch.0),
        Justification::LoopValue { loop_ } => format!("loop#{} value", loop_.0),
        Justification::Claim => "claim".to_string(),
        Justification::DoBody { loop_ } => format!("loop#{} body", loop_.0),
        Justification::Held { arm, .. } => format!("held arm {arm}"),
    }
}
