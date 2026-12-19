//! [iter-fn] Expanding an `iter fn` into ordinary declarations.
//!
//! An `iter fn` is the hand-written half of iteration [iter-protocol] with the
//! boilerplate removed: the author writes the step, and the **iterator struct
//! is generated**.
//!
//! ```text
//! iter fn range(start: Int, end: Int, step: Int) -> Int {
//!     state Range {
//!         i: Int = start
//!     }
//!     if step <= 0 || i >= end { return None }
//!     i += step
//!     return i - step
//! }
//! ```
//!
//! becomes, before anything else in the compiler sees it:
//!
//! ```text
//! struct Range : Next<self, Int> canbe Mut {
//!     start: Int, end: Int, step: Int,
//!     i: Int
//! }
//!
//! fn range(start: Int, end: Int, step: Int) [] -> Mut Range {
//!     return Mut Range { start: start, end: end, step: step, i: start }
//! }
//!
//! fn next(__p_: Mut Range) [] -> Int? => __p_: Mut {
//!     if __p_.step <= 0 || __p_.i >= __p_.end { return None }
//!     __p_.i += __p_.step
//!     return __p_.i - __p_.step
//! }
//! ```
//!
//! The `iter fn` keeps its own **name and parameters** (user decision
//! 2026-09-26): the declaration is the *minter*, and its body is the step. A
//! call `range(0, 10)` mints an iterator of the struct its `state` block names
//! (user decision 2026-10-20), and `for i in range(0, 10)` drives it. The one
//! named `iter` with one parameter is the canonical minter an `: Iter<self,
//! It, T>` obligation asks for [iter-group].
//!
//! The struct holds every parameter — a Copy scalar owned, anything else
//! borrowed whole — so its shape is a function of the declaration's header.
//!
//! Three consequences are the reason it is done *here*, in the syntax crate,
//! rather than as a checker feature:
//!
//! * **Nothing downstream knows the form exists.** Resolution, the checker,
//!   the deduction pass, both emitters and the LSP see an ordinary iterator
//!   struct with an ordinary `next` — the shape they already support — so
//!   `for`, the combinators and `let p = range(0, 3)` all work with no new
//!   machinery.
//! * **The `state` fields get every rule for free**, because they *are* struct
//!   fields: types, mutation, `Mut`, narrowing, deductions.
//! * **"No effects in an initializer" needs no check**: the initializers become
//!   the body of a minter declared `[]`, so an effectful call there is an
//!   ordinary effect error at that call.

use std::collections::BTreeMap;

use crate::ast::*;
use crate::diag::Diagnostic;
use crate::known;
use crate::messages;
use crate::messages::Message;
use crate::span::Span;

/// Expands every `iter fn` in `module` into its three declarations, in place.
/// Diagnostics are returned rather than thrown: an `iter fn` that cannot be
/// expanded is dropped, so the rest of the module still parses and checks.
pub fn expand_iter_fns(module: &mut Module) -> Vec<Diagnostic> {
    // [fn-attached] [type-union-body] The body hoist, run here because this
    // is the one entry point every consumer of a parsed module already calls
    // — so no path can forget it.
    hoist_body_fns(module);
    let mut diags = Vec::new();
    let mut expanded: Vec<Item> = Vec::with_capacity(module.items.len());
    for item in std::mem::take(&mut module.items) {
        match item {
            Item::Fn(f) if f.is_iter => {
                if let Some(items) = expand(&f, &mut diags) {
                    expanded.extend(items);
                }
            }
            other => expanded.push(other),
        }
    }
    module.items = expanded;
    diags
}

/// The generated `next`'s parameter name.
const PASS: &str = "__p_";

/// How the iterator struct holds one parameter of the `iter fn`: every
/// parameter is held (user decision 2026-10-20, R5).
enum Hold {
    /// Owned, as written: a Copy scalar, whose copy is free [copy-scalar-free].
    Owned,
    /// Borrowed whole: `T in _` [proj-field].
    Whole,
}

fn expand(f: &FnDecl, diags: &mut Vec<Diagnostic>) -> Option<Vec<Item>> {
    let span = f.name.span;
    let mut error = |message: messages::Message, span: Span| diags.push(Diagnostic::error(message, span));

    let Some(body) = f.body.clone() else {
        error(messages::iter_fn_missing_body(), span);
        return None;
    };
    if f.params.iter().any(|p| p.implicit) || !f.implicit_groups.is_empty() {
        // Round 6 of the design (a stage over a generic source) needs the
        // generated `next` to carry the forwarded implicits and the obligation
        // match to ignore them; not in this cut.
        error(messages::iter_fn_implicit_params(), span);
        return None;
    }
    // Every parameter is held by the iterator struct, so each has to be a
    // named type the struct can hold [iter-fn].
    for p in &f.params {
        if p.variadic {
            error(messages::iter_fn_variadic_param(&p.name.name), p.span);
            return None;
        }
        let Type::Named { qualifiers, .. } = &p.ty else {
            error(messages::iter_fn_unnamed_param_type(&p.name.name), p.span);
            return None;
        };
        if let Some(q) = qualifiers.first() {
            // The parameters are ordinary data the caller keeps: a fresh
            // iterator is minted per call, so advancing never writes through
            // them. `Mut` would promise the opposite.
            error(messages::iter_fn_qualified_param(&q.name.name, &p.name.name), p.span);
            return None;
        }
    }

    // [iter-option] The declared result is the element type, and the generated
    // `next` answers its optional (`-> Int` gives `next -> Int?`, `-> Int?`
    // gives `Int??`).
    let Some(declared) = f.return_type.clone() else {
        error(messages::iter_fn_return_type(), span);
        return None;
    };
    let elem = declared.clone();

    // Names the body may not rebind: the parameters and the state fields all
    // become fields of the iterator struct, and a shadowing local would
    // silently mean something else [iter-fn].
    let mut reserved: Vec<&Ident> = f.params.iter().map(|p| &p.name).filter(|n| n.name != crate::DISCARD).collect();
    for (i, field) in f.iter_state.iter().enumerate() {
        if f.params.iter().any(|p| p.name.name == field.name.name) {
            error(messages::iter_fn_state_shadows_param(&field.name.name), field.span);
            return None;
        }
        if f.iter_state[..i]
            .iter()
            .any(|prev| prev.name.name == field.name.name)
        {
            error(messages::iter_fn_duplicate_state_field(&field.name.name), field.span);
            return None;
        }
        reserved.push(&field.name);
    }
    let mut shadowed = Vec::new();
    collect_shadowing(&body, &reserved, &mut shadowed);
    if let Some((name, at)) = shadowed.first() {
        error(messages::iter_fn_shadowing_binding(name, &f.name.name), *at);
        return None;
    }

    // [iter-fn] [node-id] What the expansion makes has the declaration's
    // own span: the `next` (whose body is the author's) its name, the rest
    // the whole `iter fn`. Nodes sharing a span are still distinct nodes,
    // which is what the checker's facts are keyed by.
    let decl_span = f.span;
    let struct_span = decl_span;
    let mint_span = decl_span;
    let next_span = span;
    let field_span = decl_span;
    let lit_span = decl_span;
    let ret_span = decl_span;
    // [iter-fn] The struct is named by the `state Name { … }` block (user
    // decision 2026-10-20, R3/R4) and declared beside the fn, so it collides
    // with a same-named type, or another `iter fn`'s state, in that scope.
    // The parser has reported a missing name.
    let pass_name = f.iter_state_name.clone()?;
    // [iter-fn] [proj-root-slot] The pass struct's roots: every parameter it
    // borrows, by the parameter's name (`struct Pass<T>(xs) { xs: List<T>
    // in xs }`), so the minter answers `Pass<T>(xs)` and the step's
    // parameter writes a slot per root.
    let pass_roots: Vec<Ident> = f
        .params
        .iter()
        .filter(|p| p.name.name != crate::DISCARD && !is_copy_scalar(&p.ty))
        .map(|p| Ident { name: p.name.name.clone(), span: decl_span })
        .collect();
    let root_args = |slots: bool| -> Vec<Type> {
        pass_roots
            .iter()
            .map(|r| {
                let mut t = type_ref(&r.name, span);
                t.binder = slots;
                Type::Named { qualifiers: vec![], base: t }
            })
            .collect()
    };
    let pass_ty = |mutable: bool, roots: Vec<Type>| Type::Named {
        qualifiers: if mutable {
            vec![type_ref("Mut", span)]
        } else {
            vec![]
        },
        base: TypeRef {
            at: None,
            binder: false,
            established: false,
            union_head: false,
            alias: None,
            value_args: roots,
            name: pass_name.clone(),
            args: f
                .generics
                .iter()
                .map(|g| Type::Named {
                    qualifiers: vec![],
                    base: TypeRef {
                        at: None,
                        binder: false,
                        established: false,
                        union_head: false,
                        alias: None,
                        name: g.clone(),
                        args: vec![],
                        value_args: Vec::new(),
                        from: Vec::new(),
                        span: g.span,
                    },
                })
                .collect(),
            from: Vec::new(),
            span,
        },
    };

    // [iter-fn] The struct holds **every** parameter (user decision
    // 2026-10-20, R5): a Copy scalar owned, anything else borrowed whole
    // (`T in p`, in its root `p`), so the struct's shape is a function of
    // the header and not of what the step happens to read. The borrow makes
    // the iterator a view of the value [proj-field], so the value cannot be
    // written while the iterator lives [proj-infer].
    let state_names: Vec<String> = f
        .iter_state
        .iter()
        .map(|field| field.name.name.clone())
        .collect();
    let holds: Vec<Hold> = f
        .params
        .iter()
        .map(|p| if is_copy_scalar(&p.ty) { Hold::Owned } else { Hold::Whole })
        .collect();

    // 1. the iterator struct: what it holds of each parameter, then the state
    //    fields.
    let mut fields = Vec::new();
    let mut lit_fields: Vec<StructLitField> = Vec::new();
    // Parameter name -> the hidden field holding it whole (or owned).
    let mut held: BTreeMap<String, String> = BTreeMap::new();
    for (p, hold) in f.params.iter().zip(&holds) {
        // [var-discard] A `_` parameter is taken and held by nothing: the
        // step could never read it.
        if p.name.name == crate::DISCARD {
            continue;
        }
        let ty = if matches!(hold, Hold::Owned) {
            p.ty.clone()
        } else {
            // [proj-field] `T in p`: the iterator projects the value,
            // in the struct's root of the parameter's name.
            proj_of(&p.ty, &p.name.name, field_span)
        };
        fields.push(FieldDecl {
            annotations: Vec::new(),
            docs: vec![format!(
                "The `{}` being iterated — {} [iter-fn].",
                p.name.name,
                if matches!(hold, Hold::Owned) {
                    "a scalar, owned"
                } else {
                    "borrowed, so the iterator is a view of it [proj-field]: \
                     nothing is copied at the mint, and the value cannot be \
                     moved or mutated while the iterator lives"
                }
            )],
            name: Ident {
                name: p.name.name.clone(),
                span: field_span,
            },
            ty: Some(ty),
            canbe_mut: false,
            default: None,
            span: field_span,
        });
        let read_span = decl_span;
        lit_fields.push(StructLitField {
            kind: StructLitFieldKind::Named {
                name: Ident {
                    name: p.name.name.clone(),
                    span: field_span,
                },
                value: Expr::Ident(Ident {
                    name: p.name.name.clone(),
                    span: read_span,
                }),
            },
            span: field_span,
        });
        held.insert(p.name.name.clone(), p.name.name.clone());
    }
    for field in &f.iter_state {
        // [handler-state-infer] An `iter fn`'s state field keeps its written type, or
        // carries `None` for the inferred form (`at = 0`). The initializer
        // moves to the minter's returned struct literal (below), where it is
        // typed with the parameters in scope; the checker infers an untyped
        // field's type from that literal entry and records it at the field's
        // name span — the same channel handler state uses — and the generated
        // struct field, the `next` body's `__p_.<field>` reads, and the IR all
        // read it back there. The generated struct field therefore keeps the
        // **original** `state` field-name span, which nothing else may reuse.
        fields.push(FieldDecl {
            annotations: Vec::new(),
            docs: field.docs.clone(),
            name: field.name.clone(),
            ty: field.ty.clone(),
            canbe_mut: field.canbe_mut,
            // The initializer moves to the minter, where it can read the
            // parameters.
            default: None,
            span: field.span,
        });
        lit_fields.push(StructLitField {
            kind: StructLitFieldKind::Named {
                name: field.name.clone(),
                value: field
                    .default
                    .clone()
                    .unwrap_or(Expr::Error { span: field.span }),
            },
            span: field.span,
        });
    }
    // [qual-depend] A dependent claim in the element names a parameter
    // (`+Idx(list) Int`): in the obligation the place is the struct's
    // own field (`Idx(self.list)`), and in the generated `next` it is reached
    // through the parameter (`Idx(__p_.list)`). A parameter the struct does not
    // hold cannot be claimed about, so a claim on one is held whole.
    let mut ob_elem = elem.clone();
    for p in &f.params {
        if let Some(hidden) = held.get(&p.name.name) {
            rename_value_arg_root(&mut ob_elem, &p.name.name, &format!("self.{hidden}"));
        }
    }
    // [effect-var] [iter-fn] The generated `next` performs the `iter fn`'s
    // effects, so the obligation's row names them (`Next<self, T,
    // [Console]>`); a pure one leaves the row out, `[]`.
    let mut ob_args = vec![
        Type::Named {
            qualifiers: vec![],
            base: type_ref("self", span),
        },
        ob_elem,
    ];
    let row: Vec<Type> = f
        .effects
        .iter()
        .flatten()
        .filter_map(|e| match e {
            EffectRef::Effect(r) => Some(Type::Named { qualifiers: vec![], base: r.clone() }),
            _ => None,
        })
        .collect();
    if !row.is_empty() {
        let mut r = type_ref(crate::ast::EFFECT_ROW_TYPE_NAME, span);
        r.args = row;
        ob_args.push(Type::Named { qualifiers: vec![], base: r });
    }
    let pass_struct = StructDecl {
        annotations: Vec::new(),
        fns: Vec::new(),
        refns: Vec::new(),
        // [net-noremote] An iterator holds a position into a value the frame owns;
        // it is never sent anywhere, so the flag is moot — off.
        noremote: false,
        comptime: false,
        docs: vec![format!(
            "The iterator struct of `iter fn {}`, generated from it [iter-fn].",
            f.name.name
        )],
        // [mod-export] The iterator struct is exported exactly when its `iter
        // fn` is: a `for` over the iterator needs the *type* in scope, so
        // hiding it while exporting the function would make the iterator
        // undrivable from another module.
        exported: f.exported,
        name: pass_name.clone(),
        generic_canbe: Vec::new(),
        generic_not_canbe: f.generic_not_canbe.clone(),
        fn_slots: pass_roots.iter().cloned().map(SlotDecl::Root).collect(),
        effect_generics: Vec::new(),
        opaque: false,
        generics: f.generics.clone(),
        obligations: vec![Obligation {
            by: None,
            group: TypeRef {
                at: None,
                binder: false,
                established: false,
                union_head: false,
                alias: None,
                value_args: Vec::new(),
                name: Ident {
                    name: known::NEXT_GROUP.to_string(),
                    span: struct_span,
                },
                args: ob_args,
                from: Vec::new(),
                span,
            },
        }],
        auto_qualifiers: vec![type_ref("Mut", struct_span)],
        fields,
        // A generated iterator struct is never itself declared linear (user
        // decision 2026-09-27: no generated discharger); whether it owes
        // follows what it holds, and a linear `state` field is the ordinary
        // [linear-composite] refusal at the struct.
        linear: false,
        message_arm: None,
        union_arm: None,
        span: struct_span,
    };

    // 2. the minter: the `iter fn`'s own name and parameters, minting a fresh
    //    iterator over them. The parameters stay usable — borrowed, not copied
    //    (user decision 2026-09-11): the iterator is a view, linked to them by
    //    the ordinary fate rules [proj-infer], which is what keeps the two
    //    backends agreeing — a write during a drive is refused rather than
    //    differently visible [backend-parity]. An `iter fn` that wants a
    //    snapshot writes one: `state { rows: List<Int> = copy(c.rows) }`
    //    [copy-opt-in].
    let mint_fn = FnDecl {
        docs: {
            let mut docs = f.docs.clone();
            docs.push(String::new());
            docs.push(format!(
                "Mints a fresh `{}` — generated from `iter fn {}` [iter-fn].",
                pass_name.name,
                f.name.name
            ));
            docs
        },
        // [mod-export] Both halves inherit the `iter fn`'s own visibility.
        exported: f.exported,
        intrinsic: false,
        platform: false,
        is_iter: false,
        is_send: false,
        is_constructor: false,
        block: f.block.clone(),
        iter_state: vec![],
        iter_state_name: Some(pass_name.clone()),
        name: Ident {
            name: f.name.name.clone(),
            span: mint_span,
        },
        type_name: None,
        scoped_to: None,
        compfn: None,
        by: None,
        stamped: None,
        generics: f.generics.clone(),
        row: f.row.clone(),
        generic_canbe: f.generic_canbe.clone(),
        generic_not_canbe: f.generic_not_canbe.clone(),
        effect_generics: f.effect_generics.clone(),
        derived_return: None,
        params: f.params.clone(),
        implicit_groups: vec![],
        effects: Some(vec![]),
        // Every parameter is kept — the struct borrows it — except a Copy
        // scalar, which is stored by value and whose fate is nothing to
        // deduce [copy-scalar-free].
        deductions: Some(
            f.params
                .iter()
                .zip(&holds)
                .filter(|(p, h)| !matches!(h, Hold::Owned) && p.name.name != crate::DISCARD)
                .map(|(p, _)| Deduction {
                    target: DeductionTarget::Param { name: p.name.clone(), path: Vec::new() },
                    kind: DeductionKind::KeepAll,
                    span: mint_span,
                })
                // [proj-infer] The roots the result names are its lends, as
                // the parser synthesizes them for a written signature.
                .chain((!pass_roots.is_empty()).then(|| Deduction {
                    target: DeductionTarget::Opaque,
                    kind: DeductionKind::Proj(pass_roots.clone()),
                    span: mint_span,
                }))
                .collect(),
        ),
        return_type: Some(pass_ty(true, root_args(false))),
        response: None,
        constructs: None,
        body: Some(Block {
            stmts: vec![Stmt::Expr(Expr::Return {
                value: Some(Box::new(Expr::StructLit {
                    ty: Some(pass_ty(true, Vec::new())),
                    fields: lit_fields,
                    span: lit_span,
                })),
                span: ret_span,
            })],
            span: mint_span,
            terminal: false,
        }),
        span: mint_span,
    };

    // 3. `next`: the author's body, with the struct's fields written out.
    let mut next_body = body;
    let mut rewrite = Rewrite {
        params: held.clone(),
        state: state_names,
        decl_span,
    };
    rewrite.block(&mut next_body);
    // [iter-yield-proj] An `iter fn` emitting borrowed elements names the
    // *parameter* as their source (`T in list`); in the
    // generated `next` the value is reached through the iterator, so the
    // source is the struct parameter — the borrow chains through its `proj`
    // field to the value the caller holds. [qual-depend] A dependent claim
    // about a parameter likewise becomes one about the struct's field.
    let next_return = f.return_type.clone().map(|mut t| {
        let sp = t.span();
        t = Type::Nullable { inner: Box::new(t), span: sp };
        for p in &f.params {
            rename_proj_source(&mut t, &p.name.name, PASS);
            if let Some(hidden) = held.get(&p.name.name) {
                rename_value_arg_root(&mut t, &p.name.name, &format!("{PASS}.{hidden}"));
            }
        }
        t
    });
    // A root on a nested position of the `iter fn`'s result names a parameter the
    // generated `next` reaches through `__p_`.
    let next_deductions: Vec<Deduction> = {
        let mut list = vec![Deduction {
            target: DeductionTarget::Param {
                name: Ident {
                    name: PASS.to_string(),
                    span: next_span,
                },
                path: Vec::new(),
            },
            // Advancing mutates the iterator and hands it back: that is what
            // lets a caller drive it further [iter-drive-in-place].
            kind: DeductionKind::Exhaustive {
                quals: vec![type_ref("Mut", next_span)],
                reapplied: Vec::new(),
            },
            span: next_span,
        }];
        for d in f.deductions.iter().flatten() {
            if let (DeductionTarget::Opaque, DeductionKind::Proj(sources)) = (&d.target, &d.kind) {
                let sources: Vec<Ident> = sources
                    .iter()
                    .map(|s| Ident {
                        name: PASS.to_string(),
                        span: s.span,
                    })
                    .collect();
                if !sources.is_empty() {
                    list.push(Deduction {
                        target: DeductionTarget::Opaque,
                        kind: DeductionKind::Proj(vec![sources[0].clone()]),
                        span: d.span,
                    });
                }
            }
        }
        list
    };
    let next_fn = FnDecl {
        docs: vec![format!(
            "The step of `iter fn {}`, generated from its body [iter-fn].",
            f.name.name
        )],
        // [mod-export] Both halves inherit the `iter fn`'s own visibility.
        exported: f.exported,
        intrinsic: false,
        platform: false,
        is_iter: false,
        is_send: false,
        is_constructor: false,
        block: f.block.clone(),
        iter_state: vec![],
        iter_state_name: Some(pass_name.clone()),
        name: Ident {
            name: "next".to_string(),
            span: next_span,
        },
        // [fn-attached] An `iter fn` is never `@`-scoped: the form declares an
        // iterator, and the generated halves inherit its plain name.
        type_name: None,
        scoped_to: None,
        compfn: None,
        by: None,
        stamped: None,
        generics: f.generics.clone(),
        row: f.row.clone(),
        generic_canbe: f.generic_canbe.clone(),
        generic_not_canbe: f.generic_not_canbe.clone(),
        effect_generics: f.effect_generics.clone(),
        derived_return: next_return.as_ref().and_then(crate::parser::first_proj_source),
        params: vec![Param {
            annotations: Vec::new(),
            name: Ident {
                name: PASS.to_string(),
                span: next_span,
            },
            ty: pass_ty(true, root_args(true)),
            variadic: false,
            implicit: false,
            default: None,
            span: next_span,
        }],
        implicit_groups: Vec::new(),
        effects: f.effects.clone(),
        deductions: Some(next_deductions),
        return_type: next_return.clone(),
        response: None,
        constructs: None,
        body: Some(next_body),
        span: f.span,
    };

    Some(vec![
        Item::Struct(pass_struct),
        Item::Fn(mint_fn),
        Item::Fn(next_fn),
    ])
}

fn type_ref(name: &str, span: Span) -> TypeRef {
    TypeRef {
        alias: None,
        at: None,
        binder: false,
        established: false,
        union_head: false,
        value_args: Vec::new(),
        name: Ident {
            name: name.to_string(),
            span,
        },
        args: vec![],
        from: Vec::new(),
        span,
    }
}

// ===== [test-decl] tests =====

/// The prefix of a synthesized test function [test-run]; the name ends in the
/// compiler's `_` [name-reserved], so it cannot be one a program writes, and
/// the prefix reads as generated wherever it surfaces.
pub const TEST_FN_PREFIX: &str = "__salvo_test_";

/// One expanded test: what the runner needs to call it and what the report
/// calls it [test-run].
#[derive(Clone, Debug, PartialEq)]
pub struct ExpandedTest {
    /// The name as written in the `test "…"` declaration.
    pub name: String,
    /// The synthesized function the harness calls — exported, so the
    /// generated harness module can reach it [test-run].
    pub fn_name: String,
    /// The span of the name literal, for diagnostics.
    pub span: Span,
}

/// [test-decl] [test-run] Expands every `test "name" { … }` in `module` into an
/// **exported, parameterless fn** declaring `[use, Throw<Failure>]`, and
/// returns one [`ExpandedTest`] per test in declaration order.
///
/// Done here, in the syntax crate and before resolution, for the reason the
/// `iter fn` expansion is: nothing downstream learns the form exists. A test
/// body is then an ordinary fn body, so effects, linearity, narrowing,
/// deductions and both emitters need no test-shaped rules at all — the
/// implicit powers of a test [test-body] *are* the declared effect list of the
/// fn it becomes (`use` for handler registration, `Throw<Failure>` for the
/// assertion channel), and the harness reads a failure off an ordinary `try`.
///
/// `mangled` distinguishes one module's tests from another's in the flat
/// function namespace the harness calls into: the module path with `.`
/// replaced by `_`.
///
/// Diagnostics: two tests with the same name in one file are an error at the
/// second [test-unique], and the duplicate is dropped.
/// [test-decl] [test-run] Lists every `test "name" { … }` in `module`, in
/// declaration order, and drops a second test of a name already taken
/// [test-unique]. The blocks stay `Item::Test`: the comptime phase expands
/// each into its body fn and its run fn, once it can see the test kinds
/// ([test-kind]). `fn_name` is the run fn's name, which comptime gives the fn
/// it makes, so the runner can list the tests before anything is expanded.
///
/// `mangled` distinguishes one module's tests from another's in the flat
/// function namespace the harness calls into: the module path with `.`
/// replaced by `_`.
pub fn list_tests(module: &mut Module, mangled: &str) -> (Vec<ExpandedTest>, Vec<Diagnostic>) {
    let mut tests: Vec<ExpandedTest> = Vec::new();
    let mut diags = Vec::new();
    let mut kept: Vec<Item> = Vec::with_capacity(module.items.len());
    for item in std::mem::take(&mut module.items) {
        let Item::Test(test) = item else {
            kept.push(item);
            continue;
        };
        // [test-unique] Names identify a test to the runner (`--list`, the
        // filter, the report), so two tests cannot share one.
        if tests.iter().any(|t| t.name == test.name) {
            diags.push(Diagnostic::error(messages::test_unique_duplicate(&test.name), test.name_span));
            continue;
        }
        tests.push(ExpandedTest { name: test.name.clone(), fn_name: test_fn_name(mangled, tests.len()), span: test.name_span });
        kept.push(Item::Test(test));
    }
    module.items = kept;
    (tests, diags)
}

/// The name of the run fn of the `n`th test of a module.
pub fn test_fn_name(mangled: &str, n: usize) -> String {
    crate::generated_name(&format!("{TEST_FN_PREFIX}{mangled}_{n}"))
}

/// `Throw<Failure>`: the failure channel [test-fail].
pub fn throw_failure_effect(span: Span) -> EffectRef {
    let mut throw = type_ref(known::THROW_EFFECT, span);
    throw.args = vec![Type::Named { qualifiers: Vec::new(), base: type_ref(known::FAILURE_STRUCT, span) }];
    EffectRef::Effect(throw)
}

/// [test-body-throw] Whether `f` is the body fn a `test` block became: a name the
/// compiler made ([name-reserved], so no written fn has one), `__salvo_test_…_body_`.
pub fn is_test_body_fn(f: &FnDecl) -> bool {
    f.name.name.starts_with(TEST_FN_PREFIX) && f.name.name.ends_with("_body_")
}

/// [test-kind] The deduction clause of a test's body fn: every parameter is
/// moved into it, except a scalar (a copy, which `!` would only warn about)
/// and one another parameter's claim is about, which stays so the claim holds
/// while the body runs [qual-depend].
pub fn test_deductions(params: &[Param]) -> Option<Vec<Deduction>> {
    if params.is_empty() {
        return None;
    }
    let named_by_others = |n: &str| {
        params.iter().any(|p| match &p.ty {
            Type::Named { qualifiers, .. } => qualifiers.iter().any(|q| {
                q.value_args.iter().any(|a| matches!(a, Type::Named { base, .. } if base.name.name == n || base.name.name.starts_with(&format!("{n}."))))
            }),
            _ => false,
        })
    };
    let entries: Vec<String> = params
        .iter()
        .map(|p| {
            let scalar = matches!(&p.ty, Type::Named { base, .. } if matches!(base.name.name.as_str(), "Int" | "Long" | "Double" | "Float" | "Bool" | "Byte" | "Char"));
            if named_by_others(&p.name.name) || scalar { p.name.name.clone() } else { format!("!{}", p.name.name) }
        })
        .collect();
    let decls: Vec<String> = params.iter().map(|p| format!("{}: Int", p.name.name)).collect();
    let text = format!("fn x({}) [] -> None => {} {{\n}}\n", decls.join(", "), entries.join(", "));
    let (module, _) = crate::parse_module(&text);
    module.items.into_iter().find_map(|i| match i {
        Item::Fn(f) => f.deductions,
        _ => None,
    })
}

/// [test-kind] The fn a `test` block's body becomes: its parameters, the
/// body, and `effects` — the kind's powers plus `Throw<Failure>`. Exported so
/// the run fn, in the same module, and the harness can reach it.
pub fn test_body_fn(test: &TestDecl, fn_name: String, effects: Vec<EffectRef>) -> FnDecl {
    let span = test.name_span;
    FnDecl {
        docs: test.docs.clone(),
        // Exported so the generated harness module can call it, and for no
        // other reason: the `test` declaration itself refuses `export`
        // [test-decl].
        exported: true,
        intrinsic: false,
        platform: false,
        is_iter: false,
        iter_state: Vec::new(),
        iter_state_name: None,
        is_send: false,
        is_constructor: false,
        block: String::new(),
        name: Ident {
            name: fn_name,
            span,
        },
        type_name: None,
        scoped_to: None,
        compfn: None,
        by: None,
        stamped: None,
        generics: Vec::new(),
        row: None,
        generic_canbe: Vec::new(),
        generic_not_canbe: Vec::new(),
        effect_generics: Vec::new(),
        derived_return: None,
        params: test.params.clone(),
        implicit_groups: Vec::new(),
        // [test-body] A test has `main`'s powers for registration: `use` is
        // available without declaring anything, which is what lets a test
        // register a fake (`use MemFs()`) the way an entry point does.
        // [test-actor] An actor test may also spawn: actors are what it tests.
        effects: Some(effects),
        deductions: test_deductions(&test.params),
        return_type: None,
        response: None,
        constructs: None,
        body: Some(test.body.clone()),
        span: test.span,
    }
}

// ===================== the body rewrite =====================

/// Rewrites the parameters and the `state` fields into field reads of the
/// iterator parameter.
///
/// Every `Expr` and `Stmt` variant is matched **exhaustively**, so a new
/// variant is a compile error here rather than an unrewritten name that
/// resolves to nothing.
struct Rewrite {
    /// Parameter name -> the field holding it.
    params: BTreeMap<String, String>,
    state: Vec<String>,
    /// The span of the `__p_` bases this rewrite synthesizes: the
    /// declaration's.
    decl_span: Span,
}

impl Rewrite {
    /// The struct field a bare name refers to: a parameter held whole, or a
    /// `state` field.
    fn field_of(&mut self, ident: &Ident) -> Option<Expr> {
        let field = if let Some(hidden) = self.params.get(&ident.name) {
            hidden.clone()
        } else if self.state.iter().any(|s| *s == ident.name) {
            ident.name.clone()
        } else {
            return None;
        };
        let base_span = self.decl_span;
        Some(pass_field(&field, ident.span, base_span))
    }

    fn block(&mut self, block: &mut Block) {
        for stmt in &mut block.stmts {
            self.stmt(stmt);
        }
    }

    fn stmt(&mut self, stmt: &mut Stmt) {
        match stmt {
            Stmt::Let { value, .. } => self.expr(value),
            Stmt::Assign { target, value, .. } => {
                self.expr(target);
                self.expr(value);
            }
            Stmt::Retype { target, .. } => self.expr(target),
            Stmt::Use { handler, .. } => self.expr(handler),
            Stmt::Rename(_) => {}
            // [alias] The places its names stand for, as their uses' copies are.
            Stmt::Alias(decl) => {
                self.expr(&mut decl.subject);
                for b in &mut decl.bound {
                    self.expr(&mut b.place);
                }
            }
            Stmt::Expr(expr) => self.expr(expr),
            // [comptime-inline] Gone before this walk runs (a compfn is
            // never an `iter fn`).
            Stmt::Comp(_) => {}
            // [syntax-lowered] Lowered before the `iter fn` expansion.
            Stmt::CompoundAssign { .. } => {}
        }
    }

    fn expr(&mut self, expr: &mut Expr) {
        match expr {
            Expr::Ident(ident) => {
                if let Some(replacement) = self.field_of(ident) {
                    *expr = replacement;
                }
            }
            Expr::Int { .. }
            | Expr::Float { .. }
            | Expr::Bool { .. }
            | Expr::Char { .. }
            | Expr::QualifiedLiteral { .. }
            | Expr::FieldDefault { .. } | Expr::Error { .. } => {}
            // [syntax-lowered] Lowered before the `iter fn` expansion.
            Expr::Sugar(_) => {}
            Expr::Str { parts, .. } => {
                for part in parts {
                    match part {
                        StrExprPart::Text { .. } => {}
                        StrExprPart::Interp(inner) => self.expr(inner),
                    }
                }
            }
            Expr::Field { base, .. }
            | Expr::TupleIndex { base, .. }
            | Expr::IncDec { operand: base, .. }
            | Expr::Spread { operand: base, .. }
            | Expr::Unary { operand: base, .. } => self.expr(base),
            Expr::SafeNav { base, access, .. } => {
                self.expr(base);
                if let SafeAccess::Call { args, named, .. } = access {
                    for arg in args {
                        self.expr(arg);
                    }
                    for arg in named {
                        self.expr(&mut arg.value);
                    }
                }
            }
            // [assert-fn] Both forms hold ordinary expressions, rewritten like
            // any others so an `iter fn` body may assert.
            Expr::Assert { cond, message, .. } => {
                self.expr(cond);
                if let Some(m) = message {
                    self.expr(m);
                }
            }
            Expr::WhyNot { test, .. } => self.expr(test),
            // [type-query] [type-assert] The place, rewritten as any other.
            Expr::TypeQuery { place, .. } | Expr::TypeAssert { place, .. } => self.expr(place),
            // [proj-query] [proj-assert] Likewise.
            Expr::ProjQuery { place, .. } | Expr::ProjAssert { place, .. } => self.expr(place),
            Expr::Unreachable { message, .. } | Expr::Todo { message, .. } => {
                if let Some(m) = message {
                    self.expr(m);
                }
            }
            Expr::Scoped { base, .. } | Expr::EffectScoped { base, .. } => {
                if let Some(base) = base {
                    self.expr(base);
                }
            }
            Expr::Call {
                callee,
                args,
                named,
                ..
            } => {
                self.expr(callee);
                for arg in args {
                    self.expr(arg);
                }
                for arg in named {
                    self.expr(&mut arg.value);
                }
            }
            Expr::Index { base, index, .. } => {
                self.expr(base);
                self.expr(index);
            }
            Expr::Tuple { elems, .. } => {
                for elem in elems {
                    self.expr(elem);
                }
            }
            Expr::StructLit { fields, .. } => {
                for field in fields {
                    match &mut field.kind {
                        StructLitFieldKind::Named { value, .. } => self.expr(value),
                        StructLitFieldKind::Spread(value) => self.expr(value),
                        StructLitFieldKind::InlineFor { .. } => {}
                    }
                }
            }
            Expr::Binary { lhs, rhs, .. } => {
                self.expr(lhs);
                self.expr(rhs);
            }
            Expr::Is { subject, .. } | Expr::Retype { subject, .. } | Expr::Tag { payload: subject, .. } => self.expr(subject),
            Expr::If {
                branches,
                else_block,
                ..
            } => {
                for (cond, block) in branches {
                    self.expr(cond);
                    self.block(block);
                }
                if let Some(block) = else_block {
                    self.block(block);
                }
            }
            Expr::WhenCond {
                branches,
                else_block,
                ..
            } => {
                for (cond, block) in branches {
                    self.expr(cond);
                    self.block(block);
                }
                self.block(else_block);
            }
            Expr::Over { call, else_block, .. } => {
                self.expr(call);
                if let Some(block) = else_block {
                    self.block(block);
                }
            }
            Expr::OverFn { callee, else_block, .. } => {
                self.expr(callee);
                if let Some(block) = else_block {
                    self.block(block);
                }
            }
            Expr::When {
                subject, branches, ..
            } => {
                self.expr(subject);
                for branch in branches {
                    self.block(&mut branch.body);
                }
            }
            Expr::DoWhile { body, cond, .. } => {
                self.block(body);
                self.expr(cond);
            }
            Expr::While {
                cond,
                body,
                else_block,
                ..
            } => {
                self.expr(cond);
                self.block(body);
                if let Some(block) = else_block {
                    self.block(block);
                }
            }
            Expr::For {
                iterable,
                body,
                else_block,
                ..
            } => {
                self.expr(iterable);
                self.block(body);
                if let Some(block) = else_block {
                    self.block(block);
                }
            }
            Expr::Lambda { body, .. } => match body {
                LambdaBody::Expr(inner) => self.expr(inner),
                LambdaBody::Block(block) => self.block(block),
                LambdaBody::Terminal => {}
            },
            Expr::Try { body, .. } | Expr::Block { body, .. } => self.block(body),
            // [expr-escape] The escapes carry an optional value expression.
            Expr::Return { value, .. } | Expr::Break { value, .. } => {
                if let Some(value) = value {
                    self.expr(value);
                }
            }
            Expr::Continue { .. } => {}
            // [op-elvis] Both sides are ordinary expressions.
            Expr::Elvis { subject, rhs, .. } => {
                self.expr(subject);
                self.expr(rhs);
            }
            Expr::Pipe { lhs, rhs, .. } | Expr::SafePipe { lhs, rhs, .. } => {
                self.expr(lhs);
                self.expr(rhs);
            }
            Expr::Placeholder { .. } => {}
            // [actor-spawn-expr] Every clause is an ordinary expression, so
            // an `iter fn` subject read inside one rewrites like any other.
            Expr::Spawn {
                handler,
                with_items,
                pool,
                ..
            } => {
                self.expr(handler);
                for handler in with_items {
                    self.expr(handler);
                }
                if let Some(pool) = pool {
                    self.expr(pool);
                }
            }
            Expr::Use {
                handler,
                with_items,
                ..
            } => {
                self.expr(handler);
                for handler in with_items {
                    self.expr(handler);
                }
            }
            Expr::Project { base, .. } => self.expr(base),
            Expr::Merge { items, .. } => {
                for i in items {
                    self.expr(i);
                }
            }
            // [actor-self-send] A leaf: the selector names the enclosing
            // handler, so there is no sub-expression to rewrite.
            Expr::SelfScoped { .. } | Expr::SelfAddr { .. } => {}
            // [actor-replyto] The captures are expressions; the member name
            // is not one.
            Expr::ReplyTo { captures, .. } => {
                for capture in captures {
                    self.expr(capture);
                }
            }
            // [actor-waitfor] An ordinary block.
            Expr::WaitFor { body, .. } => self.block(body),
        }
    }
}

/// A field read of the pass parameter: `__p_.<name>`.
///
/// The **base** takes a span of its own, never the original identifier's. The
/// checker's side tables are keyed by span, so a base sharing the read's span
/// answers to that read's narrowing — and a backend that unwraps a narrowing
/// physically then unwraps `__p_` itself before reaching the field (a narrowed
/// `state` slot emitted `__p_.as_mut().unwrap().inner…`, which rustc rejected).
/// The `Field` node keeps the original span, since that is what a diagnostic
/// about this read should point at [iter-fn].
fn pass_field(name: &str, span: Span, base_span: Span) -> Expr {
    Expr::Field {
        base: Box::new(Expr::Ident(Ident {
            name: PASS.to_string(),
            span: base_span,
        })),
        field: Ident {
            name: name.to_string(),
            span,
        },
        span,
        grouped: false,
    }
}

/// Bindings in `body` whose name is one of `reserved` — the subject or a
/// `state` field. Reported rather than renamed: a shadowing binding would
/// silently mean something other than the field it hides.
fn collect_shadowing(body: &Block, reserved: &[&Ident], out: &mut Vec<(String, Span)>) {
    fn pattern(pat: &Pattern, reserved: &[&Ident], out: &mut Vec<(String, Span)>) {
        match pat {
            Pattern::Ident(ident) => {
                if reserved.iter().any(|r| r.name == ident.name) {
                    out.push((ident.name.clone(), ident.span));
                }
            }
            Pattern::Tuple { elems, .. } => {
                for elem in elems {
                    pattern(elem, reserved, out);
                }
            }
            Pattern::Struct { fields, .. } => {
                for field in fields {
                    pattern(&field.binding, reserved, out);
                }
            }
            Pattern::Arm { binder, .. } => {
                if reserved.iter().any(|r| r.name == binder.name) {
                    out.push((binder.name.clone(), binder.span));
                }
            }
        }
    }

    fn walk_block(block: &Block, reserved: &[&Ident], out: &mut Vec<(String, Span)>) {
        for stmt in &block.stmts {
            match stmt {
                Stmt::Let { pattern: pat, value, .. } => {
                    pattern(pat, reserved, out);
                    walk_expr(value, reserved, out);
                }
                Stmt::Assign { target, value, .. } => {
                    walk_expr(target, reserved, out);
                    walk_expr(value, reserved, out);
                }
                Stmt::Retype { target, .. } => walk_expr(target, reserved, out),
                Stmt::Use { handler, .. } => walk_expr(handler, reserved, out),
                Stmt::Rename(_) => {}
                // [alias] Its names are bindings too.
                Stmt::Alias(decl) => {
                    for name in decl.names() {
                        if reserved.iter().any(|r| r.name == name.name) {
                            out.push((name.name.clone(), name.span));
                        }
                    }
                    walk_expr(&decl.subject, reserved, out);
                }
                Stmt::Expr(expr) => walk_expr(expr, reserved, out),
                Stmt::Comp(_) => {}
                // [syntax-lowered] Lowered before the `iter fn` expansion.
                Stmt::CompoundAssign { .. } => {}
            }
        }
    }

    fn walk_expr(expr: &Expr, reserved: &[&Ident], out: &mut Vec<(String, Span)>) {
        match expr {
            Expr::Is { binding, .. } => {
                if let Some(binding) = binding {
                    if reserved.iter().any(|r| r.name == binding.name) {
                        out.push((binding.name.clone(), binding.span));
                    }
                }
            }
            Expr::For { pattern: pat, body, else_block, .. } => {
                pattern(pat, reserved, out);
                walk_block(body, reserved, out);
                if let Some(block) = else_block {
                    walk_block(block, reserved, out);
                }
            }
            Expr::Lambda { params, body, .. } => {
                for param in params {
                    if reserved.iter().any(|r| r.name == param.name.name) {
                        out.push((param.name.name.clone(), param.name.span));
                    }
                }
                match body {
                    LambdaBody::Expr(inner) => walk_expr(inner, reserved, out),
                    LambdaBody::Block(block) => walk_block(block, reserved, out),
                    LambdaBody::Terminal => {}
                }
            }
            Expr::If { branches, else_block, .. } => {
                for (cond, block) in branches {
                    walk_expr(cond, reserved, out);
                    walk_block(block, reserved, out);
                }
                if let Some(block) = else_block {
                    walk_block(block, reserved, out);
                }
            }
            Expr::WhenCond { branches, else_block, .. } => {
                for (cond, block) in branches {
                    walk_expr(cond, reserved, out);
                    walk_block(block, reserved, out);
                }
                walk_block(else_block, reserved, out);
            }
            Expr::Over { call, else_block, .. } => {
                walk_expr(call, reserved, out);
                if let Some(block) = else_block {
                    walk_block(block, reserved, out);
                }
            }
            Expr::OverFn { callee, else_block, .. } => {
                walk_expr(callee, reserved, out);
                if let Some(block) = else_block {
                    walk_block(block, reserved, out);
                }
            }
            Expr::When { subject, branches, .. } => {
                walk_expr(subject, reserved, out);
                for branch in branches {
                    if let Some(binding) = &branch.binding {
                        if reserved.iter().any(|r| r.name == binding.name) {
                            out.push((binding.name.clone(), binding.span));
                        }
                    }
                    walk_block(&branch.body, reserved, out);
                }
            }
            Expr::DoWhile { body, cond, .. } => {
                walk_block(body, reserved, out);
                walk_expr(cond, reserved, out);
            }
            Expr::While { cond, body, else_block, .. } => {
                walk_expr(cond, reserved, out);
                walk_block(body, reserved, out);
                if let Some(block) = else_block {
                    walk_block(block, reserved, out);
                }
            }
            Expr::Try { body, .. } | Expr::Block { body, .. } => walk_block(body, reserved, out),
            Expr::Return { value, .. } | Expr::Break { value, .. } => {
                if let Some(value) = value {
                    walk_expr(value, reserved, out);
                }
            }
            Expr::Continue { .. } => {}
            Expr::Elvis { subject, rhs, .. } => {
                walk_expr(subject, reserved, out);
                walk_expr(rhs, reserved, out);
            }
            Expr::Pipe { lhs, rhs, .. } | Expr::SafePipe { lhs, rhs, .. } => {
                walk_expr(lhs, reserved, out);
                walk_expr(rhs, reserved, out);
            }
            Expr::Placeholder { .. } => {}
            // [actor-spawn-expr] [actor-replyto] [actor-waitfor] The
            // asynchronous forms hold ordinary expressions and blocks.
            Expr::Spawn {
                handler,
                with_items,
                pool,
                ..
            } => {
                walk_expr(handler, reserved, out);
                for handler in with_items {
                    walk_expr(handler, reserved, out);
                }
                if let Some(pool) = pool {
                    walk_expr(pool, reserved, out);
                }
            }
            Expr::Use {
                handler,
                with_items,
                ..
            } => {
                walk_expr(handler, reserved, out);
                for handler in with_items {
                    walk_expr(handler, reserved, out);
                }
            }
            Expr::Project { base, .. } => walk_expr(base, reserved, out),
            Expr::Merge { items, .. } => {
                for i in items {
                    walk_expr(i, reserved, out);
                }
            }
            Expr::ReplyTo { captures, .. } => {
                for capture in captures {
                    walk_expr(capture, reserved, out);
                }
            }
            // [actor-self-send] A leaf: no sub-expressions, and the member
            // name is resolved against the handler rather than a scope.
            Expr::SelfScoped { .. } | Expr::SelfAddr { .. } => {}
            Expr::WaitFor { body, .. } => walk_block(body, reserved, out),
            Expr::Call { callee, args, named, .. } => {
                walk_expr(callee, reserved, out);
                for arg in args {
                    walk_expr(arg, reserved, out);
                }
                for arg in named {
                    walk_expr(&arg.value, reserved, out);
                }
            }
            Expr::Binary { lhs, rhs, .. } => {
                walk_expr(lhs, reserved, out);
                walk_expr(rhs, reserved, out);
            }
            Expr::Field { base, .. }
            | Expr::TupleIndex { base, .. }
            | Expr::IncDec { operand: base, .. }
            | Expr::Spread { operand: base, .. }
            | Expr::Unary { operand: base, .. }
            | Expr::Retype { subject: base, .. }
            | Expr::Tag { payload: base, .. } => walk_expr(base, reserved, out),
            Expr::SafeNav { base, access, .. } => {
                walk_expr(base, reserved, out);
                if let SafeAccess::Call { args, named, .. } = access {
                    for arg in args {
                        walk_expr(arg, reserved, out);
                    }
                    for arg in named {
                        walk_expr(&arg.value, reserved, out);
                    }
                }
            }
            Expr::Assert { cond, message, .. } => {
                walk_expr(cond, reserved, out);
                if let Some(m) = message {
                    walk_expr(m, reserved, out);
                }
            }
            Expr::WhyNot { test, .. } => walk_expr(test, reserved, out),
            Expr::TypeQuery { place, .. } | Expr::TypeAssert { place, .. } | Expr::ProjQuery { place, .. } | Expr::ProjAssert { place, .. } => {
                walk_expr(place, reserved, out)
            }
            Expr::Unreachable { message, .. } | Expr::Todo { message, .. } => {
                if let Some(m) = message {
                    walk_expr(m, reserved, out);
                }
            }
            Expr::Index { base, index, .. } => {
                walk_expr(base, reserved, out);
                walk_expr(index, reserved, out);
            }
            Expr::Tuple { elems, .. } => {
                for elem in elems {
                    walk_expr(elem, reserved, out);
                }
            }
            Expr::StructLit { fields, .. } => {
                for field in fields {
                    match &field.kind {
                        StructLitFieldKind::Named { value, .. } => {
                            walk_expr(value, reserved, out)
                        }
                        StructLitFieldKind::Spread(value) => walk_expr(value, reserved, out),
                        StructLitFieldKind::InlineFor { .. } => {}
                    }
                }
            }
            Expr::Str { parts, .. } => {
                for part in parts {
                    if let StrExprPart::Interp(inner) = part {
                        walk_expr(inner, reserved, out);
                    }
                }
            }
            Expr::Scoped { base, .. } | Expr::EffectScoped { base, .. } => {
                if let Some(base) = base {
                    walk_expr(base, reserved, out);
                }
            }
            Expr::Int { .. }
            | Expr::Float { .. }
            | Expr::Bool { .. }
            | Expr::Char { .. }
            | Expr::Ident(_)
            | Expr::QualifiedLiteral { .. }
            | Expr::FieldDefault { .. } | Expr::Error { .. } => {}
            // [syntax-lowered] Lowered before the `iter fn` expansion.
            Expr::Sugar(_) => {}
        }
    }

    walk_block(body, reserved, out);
}

/// [proj-field] `ty` under an `in root` qualifier: the pass struct's
/// borrowed field type.
fn proj_of(ty: &Type, root: &str, span: Span) -> Type {
    let mut proj = type_ref("proj", span);
    proj.from = vec![Ident { name: root.to_string(), span }];
    match ty {
        Type::Named { qualifiers, base } => {
            let mut qs = vec![proj];
            qs.extend(qualifiers.iter().cloned());
            Type::Named { qualifiers: qs, base: base.clone() }
        }
        other => Type::QualifiedGroup {
            qualifiers: vec![proj],
            base: Box::new(other.clone()),
            span,
        },
    }
}

/// [copy-scalar-free] A bare native scalar, whose copy is free.
fn is_copy_scalar(ty: &Type) -> bool {
    crate::is_copy_scalar_type(ty)
}

/// [iter-yield-proj] Renames the source of every `in old` in `ty` to
/// `new`, in place.
fn rename_proj_source(ty: &mut Type, old: &str, new: &str) {
    fn in_ref(r: &mut TypeRef, old: &str, new: &str) {
        if r.name.name == "proj" || r.name.name == "ref" {
            for from in &mut r.from {
                if crate::roots::root_head(&from.name) == old {
                    from.name = format!("{new}{}", &from.name[old.len()..]);
                }
            }
        }
        for a in &mut r.args {
            rename_proj_source(a, old, new);
        }
    }
    match ty {
        Type::Named { qualifiers, base } => {
            for q in qualifiers {
                in_ref(q, old, new);
            }
            in_ref(base, old, new);
        }
        Type::QualifiedGroup { qualifiers, base, .. } => {
            for q in qualifiers {
                in_ref(q, old, new);
            }
            rename_proj_source(base, old, new);
        }
        Type::Literal { .. } => {}
        Type::Union { arms, .. } | Type::Tuple { elems: arms, .. } => {
            for a in arms {
                rename_proj_source(a, old, new);
            }
        }
        Type::Array { elem, .. } | Type::Nullable { inner: elem, .. } => {
            rename_proj_source(elem, old, new)
        }
        Type::Spread { inner, .. } | Type::Marked { inner, .. } => rename_proj_source(inner, old, new),
        Type::QualifiedLiteral { .. } | Type::StructArm { .. } => {}
        Type::Fn { .. } => {}
    }
}

/// [qual-depend] Renames the root of every **place** value argument in `ty`
/// (`Idx(list)`, `Idx(list.items)`) from `old` to `new` — `Idx(__p_.list)` in
/// the generated `next`, `Idx(self.list)` in the obligation.
fn rename_value_arg_root(ty: &mut Type, old: &str, new: &str) {
    fn in_ref(r: &mut TypeRef, old: &str, new: &str) {
        // [proj-root-slot] A struct root that may be one of several places
        // (`Two(t | s)`) renames each.
        let one_of = r.value_args.iter_mut().filter_map(|v| match v {
            Type::Union { arms, .. } => Some(arms.iter_mut()),
            _ => None,
        });
        let places: Vec<&mut Type> = one_of.flatten().collect();
        for v in places {
            if let Type::Named { base, .. } = v {
                if base.name.name == old {
                    base.name.name = new.to_string();
                }
            }
        }
        for v in &mut r.value_args {
            if let Type::Named { base, .. } = v {
                if base.args.is_empty() && base.at.is_none() && !base.binder {
                    let name = &base.name.name;
                    if name == old {
                        base.name.name = new.to_string();
                    } else if let Some(rest) = name.strip_prefix(old) {
                        if rest.starts_with('.') {
                            base.name.name = format!("{new}{rest}");
                        }
                    }
                }
            }
        }
        for a in &mut r.args {
            rename_value_arg_root(a, old, new);
        }
    }
    match ty {
        Type::Named { qualifiers, base } => {
            for q in qualifiers {
                in_ref(q, old, new);
            }
            in_ref(base, old, new);
        }
        Type::QualifiedGroup { qualifiers, base, .. } => {
            for q in qualifiers {
                in_ref(q, old, new);
            }
            rename_value_arg_root(base, old, new);
        }
        Type::Literal { .. } => {}
        Type::Union { arms, .. } | Type::Tuple { elems: arms, .. } => {
            for a in arms {
                rename_value_arg_root(a, old, new);
            }
        }
        Type::Array { elem, .. } | Type::Nullable { inner: elem, .. } => {
            rename_value_arg_root(elem, old, new)
        }
        Type::Spread { inner, .. } | Type::Marked { inner, .. } => rename_value_arg_root(inner, old, new),
        Type::QualifiedLiteral { .. } | Type::StructArm { .. } => {}
        Type::Fn { .. } => {}
    }
}

// ===== [fn-attached] struct-body fns =====

/// [syntax-lowered] The lowering one file's tree as written needs before
/// resolution, in order: the namespaces flattened [mod-namespace], the sugar
/// the parser kept as the code it stands for, every `iter fn` expanded
/// [iter-fn], and every `?:` (and `?.`, `?>`) as the `when` it is
/// [when-lowered]. What `salvo_core::expand::expand_file` runs, and what a
/// test that asserts a lowered shape runs after [`crate::parse_module`];
/// the nodes are not numbered (`node_id::number`). Returns the namespaces'
/// and the `iter fn` expansion's diagnostics, in that order.
pub fn lower_module(module: &mut Module) -> Vec<Diagnostic> {
    // [mod-namespace] Dotted top-level declarations before any other pass
    // (the struct-fn hoist, the `iter fn` expansion, resolve, check, the
    // emitters) sees the module.
    let mut diags = flatten_namespaces(module);
    // [union-struct-arm] Before any pass that reads a type: the arm is the struct it declares.
    declare_struct_arms(module);
    // [proj-root-slot] Before the `iter fn` expansion, which copies
    // signatures' types.
    diags.extend(crate::roots::lower(module));
    // [alias] Before the other sugar, which the statements after an alias
    // may hold.
    diags.extend(lower_aliases(module));
    // Before every expansion after it, so they read only the code it stands for.
    lower_sugar(module);
    diags.extend(expand_iter_fns(module));
    lower_picks(module);
    module.trivia.lowered = true;
    diags
}

/// [union-struct-arm] The name of the struct a struct-like arm declares: its union's name and its
/// tag, one flat name (not the arm's own spelling `JsonParseError.InvalidValue`, which is the arm).
pub fn struct_arm_name(union: &str, tag: &str) -> String {
    format!("{union}_{tag}")
}

static STRUCT_ARM_SPELLINGS: std::sync::Mutex<BTreeMap<String, String>> = std::sync::Mutex::new(BTreeMap::new());

/// [union-struct-arm] How a user reads the arm struct `flat` names (`JsonParseError.InvalidValue`),
/// for diagnostics, `type?` and hover; `None` for any other name. The flat name is the arm struct's
/// identity in the checker and the backends, and is never shown.
pub fn struct_arm_spelling(flat: &str) -> Option<String> {
    STRUCT_ARM_SPELLINGS.lock().ok()?.get(flat).cloned()
}

/// [union-struct-arm] A message's text with every arm struct's flat name (`JsonParseError_InvalidValue`)
/// spelled as the arm (`JsonParseError.InvalidValue`).
pub fn respell_struct_arms(text: String) -> String {
    let Ok(spellings) = STRUCT_ARM_SPELLINGS.lock() else { return text };
    let mut text = text;
    for (flat, arm) in spellings.iter() {
        if !text.contains(flat.as_str()) {
            continue;
        }
        let ident = |c: char| c.is_alphanumeric() || c == '_';
        let mut out = String::with_capacity(text.len());
        let mut rest = text.as_str();
        let mut before: Option<char> = None;
        while let Some(at) = rest.find(flat.as_str()) {
            let head = &rest[..at];
            let prev = head.chars().next_back().or(before);
            let tail = &rest[at + flat.len()..];
            out.push_str(head);
            if prev.is_some_and(ident) || tail.chars().next().is_some_and(ident) {
                out.push_str(flat);
            } else {
                out.push_str(arm);
            }
            before = flat.chars().next_back();
            rest = tail;
        }
        out.push_str(rest);
        text = out;
    }
    text
}

/// [union-struct-arm] Declares the struct of every struct-like arm
/// (`type JsonParseError = Empty | InvalidValue { pos: Int, message: Str }`), beside its union,
/// as the declaration `struct JsonParseError_InvalidValue<…> { pos: Int, message: Str }` the arm
/// then names: a tagged arm over that struct (`InvalidValue JsonParseError_InvalidValue`). The struct takes
/// the union's type parameters and obligations (`: ToStr<self> by auto` stamps the arm's fields
/// too), and is `canbe Mut` for a `Mut` arm. Every later phase reads ordinary declarations; the
/// tree as written keeps the arm, for the printer.
pub fn declare_struct_arms(module: &mut Module) {
    let mut declared: Vec<Item> = Vec::new();
    for item in &mut module.items {
        let Item::Type(decl) = item else { continue };
        let Some(alias) = decl.alias.as_mut() else { continue };
        let args: Vec<Type> = decl.generics.iter().map(|g| Type::Named { qualifiers: vec![], base: type_ref(&g.name, g.span) }).collect();
        let mut one = |arm: &mut Type| {
            let Type::StructArm { qualifiers, tag, fields, span } = arm else { return };
            let name = struct_arm_name(&decl.name.name, &tag.name);
            if let Ok(mut spellings) = STRUCT_ARM_SPELLINGS.lock() {
                spellings.insert(name.clone(), format!("{}.{}", decl.name.name, tag.name));
            }
            let mut r = type_ref(&name, tag.span);
            r.args = args.clone();
            let mutable = qualifiers.iter().any(|q| q.name.name == "Mut");
            declared.push(Item::Struct(StructDecl {
                docs: Vec::new(),
                annotations: Vec::new(),
                exported: decl.exported,
                name: Ident { name: name.clone(), span: tag.span },
                generics: decl.generics.clone(),
                generic_canbe: decl.generic_canbe.clone(),
                generic_not_canbe: decl.generic_not_canbe.clone(),
                fn_slots: Vec::new(),
                effect_generics: Vec::new(),
                obligations: decl.obligations.clone(),
                auto_qualifiers: if mutable { vec![type_ref("Mut", tag.span)] } else { Vec::new() },
                fields: std::mem::take(fields),
                fns: Vec::new(),
                refns: Vec::new(),
                linear: false,
                opaque: false,
                noremote: false,
                comptime: false,
                message_arm: None,
                union_arm: Some(decl.name.clone()),
                span: *span,
            }));
            // The tag is the arm's own, over the struct: `InvalidValue JsonParseError_InvalidValue`.
            let mut quals = vec![type_ref(&tag.name, tag.span)];
            quals.extend(std::mem::take(qualifiers));
            *arm = Type::Named { qualifiers: quals, base: r };
        };
        match alias {
            Type::Union { arms, .. } => {
                for a in arms {
                    match a {
                        Type::Marked { inner, .. } => one(inner),
                        other => one(other),
                    }
                }
            }
            Type::Marked { inner, .. } => one(inner),
            other => one(other),
        }
    }
    module.items.extend(declared);
}

/// [mod-namespace] Flattens every `namespace X { … }` into dotted top-level
/// declarations before anything else sees the module. A member `Thing` inside
/// `namespace X` becomes a top-level declaration named `X.Thing`; nested
/// namespaces compose (`X.Y.Thing`) [name-dot]. `export namespace X`
/// distributes `export` to every member (D6/D7).
///
/// The first of the per-file lowerings ([`lower_module`]), so the `iter fn`/test/struct-hoist passes and all of
/// resolve, check and the emitters only ever see the dotted names they
/// already understand; the tree as written keeps its namespaces, for the
/// printer [syntax-lowered].
pub fn flatten_namespaces(module: &mut Module) -> Vec<Diagnostic> {
    let mut diags = Vec::new();
    let mut out = Vec::with_capacity(module.items.len());
    let mut namespaces = Vec::new();
    let mut blocks = Vec::new();
    for item in std::mem::take(&mut module.items) {
        flatten_item(item, "", false, &mut out, &mut namespaces, &mut blocks, &mut diags);
    }
    module.items = out;
    module.namespaces = namespaces;
    module.blocks = blocks;
    diags
}

/// Flattens one item under `prefix` (a dotted namespace path, or `""` at top
/// level). `force_export` is set by an enclosing `export namespace`.
fn flatten_item(
    item: Item,
    prefix: &str,
    force_export: bool,
    out: &mut Vec<Item>,
    namespaces: &mut Vec<String>,
    blocks: &mut Vec<String>,
    diags: &mut Vec<Diagnostic>,
) {
    // A name under the current prefix: `X.` + the declaration's own name.
    let under = |name: &str| {
        if prefix.is_empty() {
            name.to_string()
        } else {
            format!("{prefix}.{name}")
        }
    };
    match item {
        Item::Namespace(ns) => {
            // [name-casing] A namespace name is a single capitalized segment;
            // the parser already enforced the capital. A dotted namespace name
            // would come from a malformed parse — guard anyway.
            let inner_prefix = under(&ns.name.name);
            let inner_export = force_export || ns.exported;
            namespaces.push(inner_prefix.clone());
            blocks.push(inner_prefix.clone());
            for inner in ns.items {
                flatten_item(inner, &inner_prefix, inner_export, out, namespaces, blocks, diags);
            }
        }
        other => {
            // [fn-dotted-head] `fn Idx.get` declares in the namespace `Idx`
            // as a block would, so the namespaces of its head are declared
            // too (a whole-namespace import finds them).
            if let Item::Fn(f) = &other {
                let mut segs: Vec<&str> = f.name.name.split('.').collect();
                segs.pop();
                for n in 1..=segs.len() {
                    let ns = under(&segs[..n].join("."));
                    if !namespaces.contains(&ns) {
                        namespaces.push(ns);
                    }
                }
            }
            let prefixed = prefix_item_name(other, prefix, force_export, diags);
            if let Some(prefixed) = prefixed {
                out.push(prefixed);
            }
        }
    }
}

/// Rewrites a non-namespace item's name to `prefix.Name` (when `prefix` is
/// non-empty) and applies `force_export`. Items that cannot live in a
/// namespace (imports, renames, refns, tests) are reported when they appear
/// under a prefix, and kept unprefixed so the rest of the file still parses.
fn prefix_item_name(
    item: Item,
    prefix: &str,
    force_export: bool,
    diags: &mut Vec<Diagnostic>,
) -> Option<Item> {
    let under = |name: &str| {
        if prefix.is_empty() {
            name.to_string()
        } else {
            format!("{prefix}.{name}")
        }
    };
    let in_namespace = !prefix.is_empty();
    macro_rules! reject {
        ($span:expr, $what:literal) => {{
            if in_namespace {
                diags.push(Diagnostic::error(messages::mod_namespace_not_a_declaration($what), $span));
            }
        }};
    }
    match item {
        Item::Struct(mut s) => {
            s.name.name = under(&s.name.name);
            s.exported = s.exported || force_export;
            Some(Item::Struct(s))
        }
        Item::Type(mut t) => {
            t.name.name = under(&t.name.name);
            t.exported = t.exported || force_export;
            Some(Item::Type(t))
        }
        Item::Qualifier(mut q) => {
            q.name.name = under(&q.name.name);
            q.exported = q.exported || force_export;
            Some(Item::Qualifier(q))
        }
        Item::Effect(mut e) => {
            e.name.name = under(&e.name.name);
            e.exported = e.exported || force_export;
            Some(Item::Effect(e))
        }
        Item::Handler(mut h) => {
            h.name.name = under(&h.name.name);
            h.exported = h.exported || force_export;
            Some(Item::Handler(h))
        }
        Item::Fns(mut g) => {
            g.name.name = under(&g.name.name);
            g.exported = g.exported || force_export;
            Some(Item::Fns(g))
        }
        Item::Fn(mut f) => {
            f.name.name = under(&f.name.name);
            f.block = prefix.to_string();
            f.exported = f.exported || force_export;
            Some(Item::Fn(f))
        }
        Item::Namespace(_) => unreachable!("namespaces are handled by flatten_item"),
        Item::Import(d) => {
            reject!(d.span, "import");
            Some(Item::Import(d))
        }
        Item::Refn(d) => {
            reject!(d.span, "refn");
            Some(Item::Refn(d))
        }
        Item::Rename(d) => {
            reject!(d.span, "rename");
            Some(Item::Rename(d))
        }
        Item::Test(d) => {
            reject!(d.span, "test");
            Some(Item::Test(d))
        }
        Item::EffectAlias(d) => {
            reject!(d.span, "effects alias");
            Some(Item::EffectAlias(d))
        }
        Item::OverParts(d) => {
            reject!(d.span, "part list");
            Some(Item::OverParts(d))
        }
    }
}

/// [fn-attached] Hoists every fn written inside a struct body — or a named
/// union's [type-union-body] — to module level, attached to the type and
/// carrying its visibility. Hoisted rather than kept nested because it *is*
/// an ordinary top-level function in every other respect — it overloads, it
/// is called bare or with dot notation, and it takes part in ranking. A `by`
/// declaration [fn-by] and a concrete `compfn`
/// [comptime-bound] in the body travel the same way; the comptime expansion
/// finds them at module level afterwards. One hoist for both kinds of body,
/// so a union's canonical functions are a struct's in every later pass.
pub fn hoist_body_fns(module: &mut Module) {
    let mut generated: Vec<Item> = Vec::new();
    for item in &mut module.items {
        let (exported, name, fns) = match item {
            Item::Struct(s) => (s.exported, &s.name, &mut s.fns),
            Item::Type(t) => (t.exported, &t.name, &mut t.fns),
            _ => continue,
        };
        for mut f in std::mem::take(fns) {
            f.exported = exported;
            f.scoped_to = Some(name.clone());
            generated.push(Item::Fn(f));
        }
    }
    module.items.extend(generated);
}

/// [body-member] The refusal of member bodies on types: a `fn` or `refn`
/// in a struct body, a named union's or a qualifier's (`qualifies` excepted),
/// and any `fn` or `refn` in an opaque type's `{ … }` body, each reported at the
/// member with the top-level form that replaces it. A struct holds its
/// fields, a named union its arms and obligations, a qualifier its
/// `qualifies`; effect and handler bodies are not types' and are untouched.
///
/// Reads the module as parsed, before [`hoist_body_fns`] moves the members
/// out of their bodies. The parser does not call it yet: the body members are
/// still accepted, and `salvo_core::expand` calls it only when the test-only
/// switch is set, so the repository can prove none is left.
pub fn body_member_refusals(module: &Module) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let members = |container: &str, owner: &str, fns: &[FnDecl], refns: &[RefnDecl], out: &mut Vec<Diagnostic>| {
        for f in fns.iter().filter(|f| f.name.name != "qualifies") {
            out.push(Diagnostic::error(messages::body_member_fn(container, owner, &f.name.name), f.name.span));
        }
        for r in refns {
            out.push(Diagnostic::error(messages::body_member_refn(container, owner, &r.name.name), r.name.span));
        }
    };
    fn walk(items: &[Item], members: &dyn Fn(&str, &str, &[FnDecl], &[RefnDecl], &mut Vec<Diagnostic>), out: &mut Vec<Diagnostic>) {
        for item in items {
            match item {
                Item::Struct(s) => members("a struct holds its fields only", &s.name.name, &s.fns, &s.refns, out),
                Item::Type(t) if t.alias.is_none() => members("an opaque type has no body", &t.name.name, &t.fns, &t.refns, out),
                Item::Type(t) => members("a named union holds its arms and obligations only", &t.name.name, &t.fns, &t.refns, out),
                Item::Qualifier(q) => members("a qualifier's body holds `qualifies` only", &q.name.name, &q.fns, &q.refns, out),
                Item::Namespace(ns) => walk(&ns.items, members, out),
                _ => {}
            }
        }
    }
    walk(&module.items, &members, &mut out);
    out
}

/// [syntax-lowered] Lowers the surface sugar the parser keeps as written
/// ([`Sugar`]) to the code each piece stands for, over every node of the
/// file: the first of the per-file expansions, before the `iter fn`s, the
/// tests and numbering, so nothing after it meets a [`Sugar`]
/// ([`written_sugar`] is the check). The trees it writes are the ones the
/// parser wrote before it kept the sugar (user decision 2026-11-09).
pub fn lower_sugar(module: &mut Module) {
    crate::node_id::walk_module(&mut LowerSugar, module);
}

/// [syntax-lowered] The span of the first piece of sugar `module` still
/// holds: `None` once [`lower_sugar`] has run.
pub fn written_sugar(module: &mut Module) -> Option<Span> {
    struct Find(Option<Span>);
    impl crate::visit_mut::MutVisitor for Find {
        fn visit_expr(&mut self, expr: &mut Expr) {
            if let (None, Expr::Sugar(s)) = (&self.0, &*expr) {
                self.0 = Some(s.span());
            }
        }
        fn visit_stmt(&mut self, stmt: &mut Stmt) {
            if let (None, Stmt::CompoundAssign { span, .. } | Stmt::Retype { span, .. }) = (&self.0, &*stmt) {
                self.0 = Some(*span);
            }
        }
    }
    let mut f = Find(None);
    crate::node_id::walk_module(&mut f, module);
    f.0
}

struct LowerSugar;

impl crate::visit_mut::MutVisitor for LowerSugar {
    fn visit_expr(&mut self, expr: &mut Expr) {
        // The walk goes on into what replaced the sugar, so sugar inside it
        // is lowered in turn.
        if let Expr::Sugar(_) = expr {
            let Expr::Sugar(sugar) = std::mem::replace(expr, Expr::Placeholder { span: Span::default() }) else {
                unreachable!()
            };
            *expr = lower_one(*sugar);
        }
        // [place] The range step `arr[a..b]` is std's `range_step(arr, a,
        // b)`, the locator that projects the run: its overloads take an
        // array only, and the checker reports any other base as a
        // subscript of a non-array [col-index-resolve]. The callee's span
        // is the text between the bounds (the `..`), which no other node
        // holds.
        if let Expr::Index { to: Some(_), .. } = expr {
            let Expr::Index { base, index, to: Some(to), span } = std::mem::replace(expr, Expr::Placeholder { span: Span::default() }) else {
                unreachable!()
            };
            let mut at = index.span();
            at.start = at.end;
            at.end = to.span().start.max(at.start);
            at.node = crate::span::NO_NODE;
            *expr = Expr::Call {
                callee: Box::new(Expr::Ident(Ident { name: crate::known::RANGE_STEP_FN.to_string(), span: at })),
                type_callee: None,
                type_args: Vec::new(),
                args: vec![*base, *index, *to],
                named: Vec::new(),
                span,
            };
        }
    }

    fn visit_stmt(&mut self, stmt: &mut Stmt) {
        // [op-compound] `x += e` is `x = x + e`: the arithmetic rules
        // [op-arith], the place rules and the narrowing reset all come from
        // the two forms it is made of, so no checker or emitter knows this
        // spelling exists. Safe to duplicate the target because a Salvo place
        // is an identifier or a field path — there is nothing in one to
        // evaluate twice. The `Binary` spans the whole statement, which is
        // how a printing tells it from a written `x = x + e`
        // (`print::compound_origin`).
        if let Stmt::CompoundAssign { .. } = stmt {
            let Stmt::CompoundAssign { target, op, op_span, value, span } = std::mem::replace(stmt, Stmt::Expr(Expr::Placeholder { span: Span::default() })) else {
                unreachable!()
            };
            let target = bind_pick_target(target, &mut pick_bind);
            let value = Expr::Binary { op, lhs: Box::new(target.1.clone()), rhs: Box::new(value), span: op_span.to(span) };
            *stmt = wrap_pick_bind(target.0, Stmt::Assign { target: target.1, value, span }, span);
            return;
        }
        // [qual-retype] `place ::= -Mut` is `place = place :: -Mut` (user
        // decision 2026-12), as `x += e` is `x = x + e`: the checker decides
        // that one form, on resolved names, whichever way it was written.
        // The `Retype` spans the whole statement, which is how a printing
        // tells it from a written `place = place :: -Mut`
        // (`print::retype_origin`). A pick is not bound for it, as it is for
        // a write: a re-typing of a binding the statement made would last
        // only as long as the statement, so the checker refuses the pick
        // as no place.
        if let Stmt::Retype { .. } = stmt {
            let Stmt::Retype { target, retype, span } = std::mem::replace(stmt, Stmt::Expr(Expr::Placeholder { span: Span::default() })) else {
                unreachable!()
            };
            let value = Expr::Retype { subject: Box::new(target.clone()), retype, span };
            *stmt = Stmt::Assign { target, value, span };
            return;
        }
        // [place] A write through a pick (`(get(xs, 0) ?: unreachable!()).hp
        // = 5`): the pick whose kept arms are places and whose fallback never
        // returns is a place, so it is bound once and written through by
        // name, as `let h = get(xs, 0) ?: unreachable!(); h.hp = 5` is.
        if let Stmt::Assign { target, .. } = stmt {
            if pick_root(target).is_some() {
                let Stmt::Assign { target, value, span } = std::mem::replace(stmt, Stmt::Expr(Expr::Placeholder { span: Span::default() })) else {
                    unreachable!()
                };
                let target = bind_pick_target(target, &mut pick_bind);
                *stmt = wrap_pick_bind(target.0, Stmt::Assign { target: target.1, value, span }, span);
            }
        }
    }
}

/// [place] The pick at the root of an assignment target's place path
/// (`(p ?: unreachable!()).hp`, `(p ?: return)[0].n`), when there is one.
fn pick_root(target: &Expr) -> Option<&Expr> {
    match target {
        Expr::Field { base, .. } | Expr::TupleIndex { base, .. } | Expr::Index { base, .. } => match base.as_ref() {
            e @ Expr::Elvis { .. } if e.presence_unwrapped().is_some() => Some(e),
            other => pick_root(other),
        },
        _ => None,
    }
}

/// The `let` binding a target's pick, and the name it binds.
fn pick_bind(pick: Expr) -> (Stmt, Ident) {
    let at = pick.span();
    let name = Ident { name: crate::generated_name(&format!("__place{}x{}f{}", at.start, at.end, at.file)), span: at };
    (Stmt::Let { constant: false, pattern: Pattern::Ident(name.clone()), ty: None, value: pick, span: at }, name)
}

/// Replaces the pick at the root of `target`'s place path by a name,
/// answering the `let` that binds it (none when there is no pick).
fn bind_pick_target(target: Expr, bind: &mut dyn FnMut(Expr) -> (Stmt, Ident)) -> (Option<Stmt>, Expr) {
    fn go(e: Expr, bind: &mut dyn FnMut(Expr) -> (Stmt, Ident), out: &mut Option<Stmt>) -> Expr {
        let root = |b: Expr, bind: &mut dyn FnMut(Expr) -> (Stmt, Ident), out: &mut Option<Stmt>| -> Expr {
            if matches!(b, Expr::Elvis { .. }) && b.presence_unwrapped().is_some() {
                let (stmt, name) = bind(b);
                *out = Some(stmt);
                Expr::Ident(name)
            } else {
                go(b, bind, out)
            }
        };
        match e {
            Expr::Field { base, field, span, grouped } => Expr::Field { base: Box::new(root(*base, bind, out)), field, span, grouped },
            Expr::TupleIndex { base, index, span } => Expr::TupleIndex { base: Box::new(root(*base, bind, out)), index, span },
            Expr::Index { base, index, to, span } => Expr::Index { base: Box::new(root(*base, bind, out)), index, to, span },
            other => other,
        }
    }
    let mut out = None;
    let e = go(target, bind, &mut out);
    (out, e)
}

/// The assignment, in a block after the `let` binding its pick.
fn wrap_pick_bind(bind: Option<Stmt>, assign: Stmt, span: Span) -> Stmt {
    match bind {
        None => assign,
        Some(bind) => Stmt::Expr(Expr::Block { body: Block { stmts: vec![bind, assign], span, terminal: false }, comptime: false, span }),
    }
}

/// [syntax-lowered] What one piece of sugar stands for.
fn lower_one(sugar: Sugar) -> Expr {
    match sugar {
        Sugar::AsQual { subject, check, trap, op, mark, span } => lower_as_qual(subject, check, trap, op, mark, span),
        Sugar::Is { subject, checks, binding, not, head, span } => lower_is(subject, checks, binding, not, head, span),
        // [col-pairs] The 2-tuple, spanning the key and the value only: a
        // written tuple's span starts at its `(`, which is how a printing
        // tells the two apart.
        Sugar::Pair { key, value, span } => Expr::Tuple { elems: vec![key, value], span },
        // [actor-use-addr] The spawn the `use` binds as an address. It starts
        // where its handler does (a written `spawn` starts at the word), which
        // is how a printing tells the two apart.
        Sugar::UseOn { handler, with_items, pool, span } => {
            Expr::Spawn { handler: Box::new(handler), with_items, pool: Some(Box::new(pool)), join: None, span }
        }
        // [assign-tuple] `p.(a, b)` is `(p.a, p.b)`. Duplicating the base is
        // safe because the parser took a place whose subscripts are names or
        // literals, which nothing evaluates twice to any effect. Each field
        // read spans its field's name only, and the tuple runs from the base
        // (a written one starts at its `(`), which is how a printing tells
        // the two apart.
        // [name-recv-qual] `h.(Net.close)(a)` is `Net.close(h, a)`: the base
        // is the first argument of the qualified call.
        Sugar::RecvCall { base, call, span } => match call {
            Expr::Call { callee, type_callee, type_args, mut args, named, .. } => {
                args.insert(0, base);
                Expr::Call { callee, type_callee, type_args, args, named, span }
            }
            other => other,
        },
        Sugar::Fields { base, fields, span } => {
            let elems = fields.into_iter().map(|f| Expr::Field { base: Box::new(base.clone()), span: f.span, field: f, grouped: false }).collect();
            Expr::Tuple { elems, span }
        }
        // [expr-replyto-flat] `send(a, b) replyto k(c)` is exactly `send(a, b,
        // replyto k(c))`: the minted continuation is the call's last
        // positional argument, so no checker or backend rule knows the
        // flattened spelling exists; after a mint it is the mint's last
        // capture. A base with a trailing `replyto` of its own is lowered
        // first (the parser took nothing else).
        Sugar::TrailingReply { base, reply, .. } => {
            let base = match base {
                Expr::Sugar(s) => lower_one(*s),
                other => other,
            };
            match base {
                Expr::Call { callee, type_callee, type_args, mut args, named, span } => {
                    let span = span.to(reply.span());
                    args.push(reply);
                    Expr::Call { callee, type_callee, type_args, args, named, span }
                }
                Expr::ReplyTo { member, module, mut captures, gated, pool, span } => {
                    let span = span.to(reply.span());
                    captures.push(reply);
                    Expr::ReplyTo { member, module, captures, gated, pool, span }
                }
                other => other,
            }
        }
    }
}

/// [is-union] `x !is Q` is `!(x is Q)`, and `x is A | B` is `x is
/// A || x is B` (each test spanning from the subject to its last name, so
/// the second starts where the `||` does: how a printing tells it from a
/// written one), `!is` negating the whole. The binding is kept on a single
/// test, refused by the parser on a negated one, and dropped from a union;
/// so is the head's span, with its parentheses [expr-group], each of a
/// union's tests getting its own.
fn lower_is(subject: Expr, mut checks: Vec<Vec<TypeRef>>, binding: Option<Ident>, not: Option<Span>, head: Span, span: Span) -> Expr {
    let union = checks.len() > 1;
    let base = checks.first().and_then(|c| c.first()).and_then(|r| TypeLit::from_ref_name(&r.name.name)).map(|l| l.base());
    let mut end = checks[0].last().map(|r| r.span).unwrap_or_else(|| subject.span());
    for c in &checks[1..] {
        end = c.last().map(|r| r.span).unwrap_or(end);
    }
    let test = if union {
        let at = subject.span();
        let mut tests = checks.into_iter().map(|c| {
            let s = c.last().map(|r| at.to(r.span)).unwrap_or(span);
            let head = check_span(&c).unwrap_or(head.ungrouped());
            Expr::Is { subject: Box::new(subject.clone()), check: c, binding: None, hole: None, head, span: s }
        });
        let first = tests.next().expect("a union has tests");
        let any = tests.fold(first, |out, t| Expr::Binary { op: BinaryOp::Or, lhs: Box::new(out), rhs: Box::new(t), span });
        // [union-literal-binder] `s is "a" | "b" n`: the literals are one arm at run time, so the
        // binder is the base type's test of the subject the first tests narrowed.
        match (binding, base) {
            (Some(b), Some(base)) => {
                end = b.span;
                let check = vec![TypeRef { name: Ident { name: base.to_string(), span: b.span }, args: Vec::new(), value_args: Vec::new(), from: Vec::new(), at: None, binder: false, established: false, union_head: false, alias: None, span: b.span }];
                let bind = Expr::Is { subject: Box::new(subject.clone()), check, binding: Some(b.clone()), hole: None, head: b.span, span: b.span };
                Expr::Binary { op: BinaryOp::And, lhs: Box::new(any), rhs: Box::new(bind), span }
            }
            _ => any,
        }
    } else {
        end = binding.as_ref().map(|b| b.span).unwrap_or(end);
        Expr::Is { subject: Box::new(subject), check: checks.pop().unwrap_or_default(), binding, hole: None, head, span }
    };
    match not {
        Some(n) => Expr::Unary { op: UnaryOp::Not, operand: Box::new(test), span: n.to(end) },
        None => test,
    }
}

/// The span of a test's type refs, from its first to its last.
fn check_span(check: &[TypeRef]) -> Option<Span> {
    Some(check.first()?.span.to(check.last()?.span))
}

/// [expr-as-qual] `x as! Q` and `x as? Q`, written out as the code they stand
/// for, so every later phase reads ordinary constructs:
///
/// ```text
/// x as! Q   ==>  if true { let v = x; assert!(v is Q); v } else { unreachable!() }
/// x as? Q   ==>  if x is Q v { v } else { None }
/// ```
///
/// `x` is evaluated once, `v` is a name no program writes (`as_N_v_`, `N` the
/// offset of the `as`, ending in the compiler's `_` [name-reserved]), and the value is narrowed to `Q` by the test
/// (`assert!` narrows the rest of its scope [assert-narrow]).
fn lower_as_qual(lhs: Expr, check: Vec<TypeRef>, trap: bool, as_span: Span, mark: Span, span: Span) -> Expr {
    let name = crate::generated_name(&format!("as_{}_v", as_span.start));
    // The name is written three times, and what the later phases record
    // about a name is keyed by its span: each gets a span of its own, from
    // the characters of `as` and its mark.
    let (decl_at, test_at, tail_at) = (as_span.at(as_span.start, as_span.start + 1), as_span.at(as_span.start + 1, as_span.end), mark);
    let var = |sp: Span| Expr::Ident(Ident { name: name.clone(), span: sp });
    let block = |stmts: Vec<Stmt>| Block { stmts, span, terminal: false };
    if trap {
        let bind = Stmt::Let { constant: false, pattern: Pattern::Ident(Ident { name: name.clone(), span: decl_at }), ty: None, value: lhs, span };
        let head = check_span(&check).unwrap_or(mark);
        let test = Expr::Is { subject: Box::new(var(test_at)), check, binding: None, hole: None, head, span };
        let assertion = Stmt::Expr(Expr::Assert { cond: Box::new(test), message: None, span });
        let then = block(vec![bind, assertion, Stmt::Expr(var(tail_at))]);
        let never = block(vec![Stmt::Expr(Expr::Unreachable { message: None, span })]);
        return Expr::If { branches: vec![(Expr::Bool { value: true, span }, then)], else_block: Some(never), span };
    }
    // As if written `x is Q name`: the binding follows the qualifier.
    let end = check.last().map(|r| r.span).unwrap_or(mark);
    let bind_at = end.at(end.end, end.end);
    let head = check_span(&check).unwrap_or(mark);
    let test = Expr::Is { subject: Box::new(lhs), check, binding: Some(Ident { name: name.clone(), span: bind_at }), hole: None, head, span };
    let then = block(vec![Stmt::Expr(var(tail_at))]);
    let none = block(vec![Stmt::Expr(Expr::Ident(Ident { name: "None".to_string(), span }))]);
    Expr::If { branches: vec![(test, then)], else_block: Some(none), span }
}

/// [when-lowered] [op-elvis] Lowers every `subject ?: rhs` of `module` to the
/// `when` it is (user decisions 2026-10-30, the pipeline record D2):
///
/// ```text
/// when subject      { is #{kept} __keptN { __keptN } is #{last} __restN { rhs[_ := __restN] } }   // a place
/// when __pickN = s  { is #{kept} __keptN { __keptN } is #{last} __restN { rhs[_ := __restN] } }   // anything else
/// ```
///
/// The two heads are holes the type checker fills (`ArmHole`): every arm
/// of the subject but its last, and the last. A place subject (a
/// variable, a field chain out of one) is matched where it is, so a leaving
/// right side narrows it below as any `when` does [is-narrow-guard]; any
/// other subject is bound once. `_` in the right side reads the last branch's binder, the
/// removed arm's payload [pick-last-binder]; one
/// a pipe's right side holds is the pipe's. Runs before numbering, over
/// every node of the file, so nothing after it sees an `Elvis`.
pub fn lower_picks(module: &mut Module) {
    let mut l = LowerPicks { next: 0, kept: 0 };
    crate::node_id::walk_module(&mut l, module);
}

struct LowerPicks {
    next: u32,
    kept: u32,
}

impl crate::visit_mut::MutVisitor for LowerPicks {
    fn visit_expr(&mut self, expr: &mut Expr) {
        if matches!(expr, Expr::SafeNav { .. }) {
            return self.lower_safe_nav(expr);
        }
        if matches!(expr, Expr::SafePipe { .. }) {
            return self.lower_safe_pipe(expr);
        }
        if !matches!(expr, Expr::Elvis { .. }) {
            return;
        }
        let Expr::Elvis { subject, rhs, span } = std::mem::replace(expr, Expr::Placeholder { span: Span::default() }) else {
            unreachable!()
        };
        let (mut subject, mut rhs) = (*subject, *rhs);
        // Inner picks first: what is left of `_` in `rhs` is then this one's.
        crate::visit_mut::walk_expr(self, &mut subject);
        crate::visit_mut::walk_expr(self, &mut rhs);
        let place = is_pick_place(&subject);
        let binding = (!place).then(|| {
            self.next += 1;
            Ident { name: crate::generated_name(&format!("__pick{}", self.next)), span: subject.span() }
        });
        // [pick-last-binder] `_` reads the last branch's generated binder, the removed arm's payload
        // (their subset where several were removed), bound as the kept side's is.
        let kept_span = subject.span();
        let kept = self.kept_binder(kept_span);
        let last = Ident { name: crate::generated_name(&format!("__rest{}", self.kept)), span: rhs.span() };
        let last_binding = substitute_placeholder(&mut rhs, &Expr::Ident(last.clone())).then_some(last);
        let last_span = rhs.span();
        let branch = |hole: ArmHole, binding: Option<Ident>, value: Expr, span: Span| WhenBranch {
            check: Vec::new(),
            or: Vec::new(),
            hole: Some(hole),
            binding,
            head: span.ungrouped(),
            body: Block { stmts: vec![Stmt::Expr(value)], span, terminal: false },
            span,
        };
        *expr = Expr::When {
            binding,
            subject: Box::new(subject),
            branches: vec![branch(ArmHole::Kept, Some(kept.clone()), Expr::Ident(kept), kept_span), branch(ArmHole::Last, last_binding, rhs, last_span)],
            origin: Some(WhenOrigin::Pick),
            span,
        };
    }
}

impl LowerPicks {
    /// [when-lowered] [pick-kept-binder] The generated binder of a pick's kept branch: the kept
    /// arm's payload (the subset of the kept arms where there are several), bound as a `let` binds
    /// it (a copy or a move, never a projection of the subject).
    fn kept_binder(&mut self, span: Span) -> Ident {
        self.kept += 1;
        Ident { name: crate::generated_name(&format!("__kept{}", self.kept)), span }
    }

    /// [when-lowered] [expr-safe-pipe] `lhs ?> rhs` is
    /// `when __safeN = lhs { is #{kept} { rhs } is #{last} { __safeN } }`,
    /// `_` in `rhs` read as `__safeN`. The binding form whatever `lhs` is, as
    /// the operator always evaluated it into a temporary.
    fn lower_safe_pipe(&mut self, expr: &mut Expr) {
        let Expr::SafePipe { lhs, rhs, span } = std::mem::replace(expr, Expr::Placeholder { span: Span::default() }) else {
            unreachable!()
        };
        let (mut lhs, mut rhs) = (*lhs, *rhs);
        crate::visit_mut::walk_expr(self, &mut lhs);
        crate::visit_mut::walk_expr(self, &mut rhs);
        self.next += 1;
        let name = Ident { name: crate::generated_name(&format!("__safe{}", self.next)), span: lhs.span() };
        let read = Expr::Ident(name.clone());
        let (rhs_span, lhs_span) = (rhs.span(), lhs.span());
        let kept = self.kept_binder(lhs_span);
        let reads_placeholder = substitute_placeholder(&mut rhs, &Expr::Ident(kept.clone()));
        let branch = |hole: ArmHole, binding: Option<Ident>, value: Expr, span: Span| WhenBranch {
            check: Vec::new(),
            or: Vec::new(),
            hole: Some(hole),
            binding,
            head: span.ungrouped(),
            body: Block { stmts: vec![Stmt::Expr(value)], span, terminal: false },
            span,
        };
        *expr = Expr::When {
            binding: Some(name),
            subject: Box::new(lhs),
            branches: vec![branch(ArmHole::Kept, Some(kept), rhs, rhs_span), branch(ArmHole::Last, None, read, lhs_span)],
            origin: Some(WhenOrigin::SafePipe { reads_placeholder }),
            span,
        };
    }

    /// [when-lowered] [op-safe-nav] `base?.link` is
    /// `when __navN = base { is #{kept} { __navN.link } is #{last} { __navN } }`:
    /// the link on the kept arms, the last passed through. Always the
    /// binding form, whatever the base: the backends recognize the shape to
    /// write a native optional chain.
    fn lower_safe_nav(&mut self, expr: &mut Expr) {
        let Expr::SafeNav { base, access, span } = std::mem::replace(expr, Expr::Placeholder { span: Span::default() }) else {
            unreachable!()
        };
        let mut base = *base;
        crate::visit_mut::walk_expr(self, &mut base);
        self.next += 1;
        let name = Ident { name: crate::generated_name(&format!("__nav{}", self.next)), span: base.span() };
        let read = Expr::Ident(name.clone());
        let base_span = base.span();
        let kept = self.kept_binder(base_span);
        let link = match access {
            SafeAccess::Field(field) => Expr::Field { base: Box::new(Expr::Ident(kept.clone())), field, span, grouped: false },
            SafeAccess::Call { field, type_args, mut args, mut named } => {
                for a in &mut args {
                    crate::visit_mut::walk_expr(self, a);
                }
                for n in &mut named {
                    crate::visit_mut::walk_expr(self, &mut n.value);
                }
                let fspan = field.span;
                Expr::Call {
                    callee: Box::new(Expr::Field { base: Box::new(Expr::Ident(kept.clone())), field, span: fspan, grouped: false }),
                    type_callee: None,
                    type_args,
                    args,
                    named,
                    span,
                }
            }
        };
        let branch = |hole: ArmHole, binding: Option<Ident>, value: Expr, span: Span| WhenBranch {
            check: Vec::new(),
            or: Vec::new(),
            hole: Some(hole),
            binding,
            head: span.ungrouped(),
            body: Block { stmts: vec![Stmt::Expr(value)], span, terminal: false },
            span,
        };
        *expr = Expr::When {
            binding: Some(name),
            subject: Box::new(base),
            branches: vec![branch(ArmHole::Kept, Some(kept), link, span), branch(ArmHole::Last, None, read, base_span)],
            origin: Some(WhenOrigin::SafeNav),
            span,
        };
    }
}

/// [call-over-cells] Whether evaluating an operand has no
/// effect, so it may be read after an operand written later: a place, or
/// a number, `Bool` or `Char` literal.
pub fn is_inert(o: &Expr) -> bool {
    is_pick_place(o) || matches!(o, Expr::Int { .. } | Expr::Float { .. } | Expr::Bool { .. } | Expr::Char { .. })
}

/// [call-over-cells] Whether `over` needs the operand bound to a name, by
/// its shape: it is not a variable or a field chain out of one.
pub fn dispatch_binds(operand: &Expr) -> bool {
    !is_pick_place(operand)
}

/// [call-over] Whether `e` is a namespace path (`Geo`, `Outer.Inner`): a
/// chain of capitalized names, which a dot call's receiver can be without
/// being a value.
pub fn is_namespace_path(e: &Expr) -> bool {
    let cap = |s: &str| s.chars().next().is_some_and(|c| c.is_uppercase());
    match e {
        Expr::Ident(id) => cap(&id.name),
        Expr::Field { base, field, .. } => cap(&field.name) && is_namespace_path(base),
        _ => false,
    }
}

/// [call-over] The operands of an `over` call, in the order they are
/// evaluated: a dot call's receiver (unless it is a namespace path,
/// `Geo.area(s)`) and then the positional arguments. A `@`-scoped callee
/// (`f@module(x)`, `m@Effect(x)`) counts like a name, its dot receiver
/// (`x.f@module()`) like a dot call's. Empty for anything else.
pub fn over_operands(call: &Expr) -> Vec<&Expr> {
    let Expr::Call { callee, args, .. } = call else { return Vec::new() };
    let mut out: Vec<&Expr> = Vec::new();
    match &**callee {
        Expr::Field { base, grouped: false, .. } => {
            if !is_namespace_path(base) {
                out.push(base);
            }
        }
        Expr::Scoped { base, .. } | Expr::EffectScoped { base, .. } => out.extend(base.as_deref()),
        Expr::Ident(_) => {}
        _ => return Vec::new(),
    }
    out.extend(args.iter());
    out
}

/// [call-over] Operand `i` of an `over` call, as `over_operands` counts them.
fn over_operand_mut(call: &mut Expr, i: usize) -> Option<&mut Expr> {
    let Expr::Call { callee, args, .. } = call else { return None };
    let receiver = match &mut **callee {
        Expr::Field { base, grouped: false, .. } if !is_namespace_path(base) => Some(&mut **base),
        Expr::Scoped { base, .. } | Expr::EffectScoped { base, .. } => base.as_deref_mut(),
        Expr::Field { grouped: false, .. } | Expr::Ident(_) => None,
        _ => return None,
    };
    match receiver {
        Some(r) if i == 0 => Some(r),
        Some(_) => args.get_mut(i - 1),
        None => args.get_mut(i),
    }
}

/// [call-over-cells] The generated name a computed `over` subject (operand
/// `pos`) is bound to, by the node's place so every builder names it alike.
pub fn over_subject_name(over: Span, pos: usize) -> String {
    crate::generated_name(&format!("__over{}x{}f{}e{}p{}", over.start, over.end, over.file, over.expn, pos))
}

/// [call-over-cells] The condition chain an `over` call (`over`, the written
/// `Expr::Over`) stands for: one branch per leaf, in chain order, its head
/// the `&&` of one hole test per tested position (operands `tested`,
/// `over_operands`' indices) and its body the call copied at copy `first +
/// j`; then the written `else` block, or with `trap` a dead `else` that
/// cannot run. The tests are at the call's span one copy deeper, `(first +
/// j, p)` for the `p`-th tested position (its subject the operand marked
/// alike) and `(first + j, k + p)` for the `&&` joining up to test `p + 1`.
/// With `bound`, that operand (only ever the first) is evaluated once into
/// a generated name before the chain, in a block at the `over`'s span, and
/// the chain is at the call's span; otherwise the chain is at the
/// `over`'s. The trap is at the callee's span, which no check of the
/// written call reaches, since the call is never checked as written. With
/// no tested position the one leaf's call stands alone. The checker, the
/// deductions, the typed dump and the IR builder each build it with this
/// one definition.
pub fn over_when(over: &Expr, first: u32, leaves: u32, tested: &[usize], bound: Option<usize>, trap: bool) -> Option<Expr> {
    over_when_answering(over, first, leaves, tested, bound, trap, &[])
}

/// [call-over-unit] What a leaf whose operands are all in one payload-less arm is, in place of
/// its call: the tag answers for itself. `Bool` and `Int` are literals (`eq` of two `Null`s is
/// `true`, `cmp` is `0`), `Str` the tag's name (`to_str`), and `OnName` the call with its one
/// operand replaced by the tag's name (`hash("Null")`).
#[derive(Clone, Debug, PartialEq)]
pub enum OverAnswer {
    Bool(bool),
    Int(i64),
    Str(String),
    OnName(String),
}

/// [`over_when`] with some leaves answered by their tag ([`OverAnswer`], by leaf).
pub fn over_when_answering(over: &Expr, first: u32, leaves: u32, tested: &[usize], bound: Option<usize>, trap: bool, answers: &[Option<OverAnswer>]) -> Option<Expr> {
    struct Mark(u32);
    impl crate::visit_mut::MutVisitor for Mark {
        fn visit_span(&mut self, span: &mut Span) {
            *span = span.in_copy(self.0);
        }
    }
    let marked = |e: &Expr, copies: &[u32]| {
        let mut e = e.clone();
        for &c in copies {
            crate::visit_mut::walk_expr(&mut Mark(c), &mut e);
        }
        e
    };
    let Expr::Over { call, else_block, span: over_span, .. } = over else { return None };
    let operands = over_operands(call);
    let call_span = call.span();
    let bound = match bound {
        Some(b) => Some((b, *operands.get(b)?, over_subject_name(*over_span, b))),
        None => None,
    };
    let read = |at: Span, name: &str| Expr::Ident(Ident { name: name.to_string(), span: at });
    let k = tested.len() as u32;
    let mut branches: Vec<(Expr, Block)> = Vec::new();
    for j in 0..leaves {
        let n = first + j;
        let mut copy = marked(call, &[n]);
        if let Some((b, operand, name)) = &bound {
            *over_operand_mut(&mut copy, *b)? = read(operand.span().in_copy(n), name);
        }
        let text = |s: &str, span: Span| Expr::Str { parts: vec![StrExprPart::Text { text: s.to_string(), spelling: None }], span };
        match answers.get(j as usize).cloned().flatten() {
            None => {}
            Some(OverAnswer::Bool(value)) => copy = Expr::Bool { value, span: call_span.in_copy(n) },
            Some(OverAnswer::Int(value)) => copy = Expr::Int { value, long: false, spelling: None, span: call_span.in_copy(n) },
            Some(OverAnswer::Str(s)) => copy = text(&s, call_span.in_copy(n)),
            Some(OverAnswer::OnName(s)) => {
                let operand = over_operand_mut(&mut copy, 0)?;
                *operand = text(&s, operand.span());
            }
        }
        if k == 0 {
            return (leaves == 1 && bound.is_none()).then_some(copy);
        }
        let mut head: Option<Expr> = None;
        for (p, &i) in tested.iter().enumerate() {
            let p = p as u32 + 1;
            let operand = *operands.get(i)?;
            let subject = match &bound {
                Some((b, _, name)) if *b == i => read(operand.span().in_copy(n).in_copy(p), name),
                _ => marked(operand, &[n, p]),
            };
            let at = call_span.in_copy(n).in_copy(p);
            let test = Expr::Is {
                subject: Box::new(subject),
                check: Vec::new(),
                binding: None,
                hole: Some(ArmHole::Over { leaf: u8::try_from(j).ok()?, pos: u8::try_from(p).ok()? }),
                head: at.ungrouped(),
                span: at,
            };
            head = Some(match head {
                None => test,
                Some(lhs) => Expr::Binary { op: BinaryOp::And, lhs: Box::new(lhs), rhs: Box::new(test), span: call_span.in_copy(n).in_copy(k + p - 1) },
            });
        }
        let at = call_span.in_copy(n);
        branches.push((head?, Block { stmts: vec![Stmt::Expr(copy)], span: at, terminal: false }));
    }
    let else_block = match (else_block, trap) {
        (Some(b), false) => b.clone(),
        (None, true) => {
            let Expr::Call { callee, .. } = call.as_ref() else { return None };
            let at = callee.span();
            Block { stmts: vec![Stmt::Expr(Expr::Unreachable { message: None, span: at })], span: at, terminal: false }
        }
        _ => return None,
    };
    let Some((_, operand, name)) = bound else {
        return Some(Expr::WhenCond { branches, else_block, span: *over_span });
    };
    let chain = Expr::WhenCond { branches, else_block, span: call_span };
    let at = operand.span();
    let bind = Stmt::Let { constant: false, pattern: Pattern::Ident(Ident { name, span: at }), ty: None, value: operand.clone(), span: at };
    Some(Expr::Block { body: Block { stmts: vec![bind, Stmt::Expr(chain)], span: *over_span, terminal: false }, comptime: false, span: *over_span })
}

/// [over-fn-value] The most parameters the lambda of an `f over P` can take:
/// its nodes are numbered up to copy `2n + 2` of the written node.
pub const OVER_FN_MAX_ARITY: usize = ((Span::COPY_ARMS - 2) / 2) as usize;

/// [over-fn-value] The name of parameter `i` (from 1) of the lambda an `f
/// over P` at `at` stands for: generated, so it never hides a local the
/// callee could be, nor repeats one [var-no-shadow].
pub fn over_fn_param_name(at: Span, i: usize) -> String {
    crate::generated_name(&format!("__of{i}s{}e{}f{}x{}", at.start, at.end, at.file, at.expn))
}

/// [over-fn-value] Which parameter (from 1) of an `f over P`'s lambda a
/// name is, if it is one's ([`over_fn_param_name`]).
pub fn over_fn_param_index(name: &str) -> Option<usize> {
    let rest = name.strip_prefix("__of")?;
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    if !rest[digits.len()..].starts_with('s') || !name.ends_with('_') {
        return None;
    }
    digits.parse().ok()
}

/// [over-fn-value] Where the call the lambda of an `f over P` at `at` makes
/// is, at `arity` parameters ([`over_fn_lambda`]'s key scheme).
pub fn over_fn_call_span(at: Span, arity: usize) -> Span {
    at.in_copy(2 * arity as u32 + 1)
}

/// [over-fn-value] Where the `over` of the lambda of an `f over P` at `at`
/// is, at `arity` parameters ([`over_fn_lambda`]'s key scheme).
pub fn over_fn_over_span(at: Span, arity: usize) -> Span {
    at.in_copy(2 * arity as u32 + 2)
}

/// [over-fn-value] The lambda `f over P` (`e`, an `Expr::OverFn`) stands
/// for at `arity` parameters: `(x1, …, xn) -> f(x1, …, xn) over P`, the
/// clause as written. The lambda is at the written node's span; every node
/// it adds at that span one copy deeper, so none meets a written node's
/// key: parameter `i` at copy `i`, the call's argument `i` at copy `n + i`,
/// the call at `2n + 1` and the `over` at `2n + 2` (whose leaves and tests
/// are the call's copies, [call-over-cells]). `None` past
/// [`OVER_FN_MAX_ARITY`] or at the deepest copy. The checker and every pass
/// after it build it with this one definition, from the arity the checker
/// recorded.
pub fn over_fn_lambda(e: &Expr, arity: usize) -> Option<Expr> {
    let Expr::OverFn { callee, alts, else_block, span, .. } = e else { return None };
    let at = *span;
    if arity > OVER_FN_MAX_ARITY || at.copy_depth() >= Span::COPY_DEPTH {
        return None;
    }
    let n = arity as u32;
    let mut params = Vec::with_capacity(arity);
    let mut args = Vec::with_capacity(arity);
    for i in 1..=n {
        let name = over_fn_param_name(at, i as usize);
        let p = at.in_copy(i);
        params.push(LambdaParam { name: Ident { name: name.clone(), span: p }, ty: None, span: p });
        args.push(Expr::Ident(Ident { name, span: at.in_copy(n + i) }));
    }
    let call = Expr::Call { callee: callee.clone(), type_callee: None, type_args: Vec::new(), args, named: Vec::new(), span: over_fn_call_span(at, arity) };
    let over = Expr::Over { call: Box::new(call), alts: alts.clone(), else_block: else_block.clone(), span: over_fn_over_span(at, arity) };
    Some(Expr::Lambda { params, effects: None, deductions: None, ret: None, body: LambdaBody::Expr(Box::new(over)), span: at })
}

/// [when-lowered] A subject a lowered pick matches where it is: a variable,
/// or a field (or tuple element) chain out of one — the places a `when`
/// narrows.
fn is_pick_place(e: &Expr) -> bool {
    match e {
        Expr::Ident(id) => id.name != "None",
        Expr::Field { base, grouped: false, .. } | Expr::TupleIndex { base, .. } => is_pick_place(base),
        _ => false,
    }
}

/// [expr-placeholder] Replaces every `_` in `e` with `read`, except one a
/// pipe's right side holds (`|>`, `?>`), which is the pipe's. Whether it
/// replaced any.
fn substitute_placeholder(e: &mut Expr, read: &Expr) -> bool {
    use crate::visit::Visitor;
    struct Owned(Vec<Span>);
    impl Visitor for Owned {
        fn visit_expr(&mut self, expr: &Expr) {
            if let Expr::Pipe { rhs, .. } | Expr::SafePipe { rhs, .. } = expr {
                struct All<'a>(&'a mut Vec<Span>);
                impl Visitor for All<'_> {
                    fn visit_expr(&mut self, expr: &Expr) {
                        if let Expr::Placeholder { span } = expr {
                            self.0.push(*span);
                        }
                    }
                }
                crate::visit::walk_expr(&mut All(&mut self.0), rhs);
            }
        }
    }
    let mut owned = Owned(Vec::new());
    crate::visit::walk_expr(&mut owned, e);
    struct Sub<'a> {
        read: &'a Expr,
        skip: &'a [Span],
        any: bool,
    }
    impl crate::visit_mut::MutVisitor for Sub<'_> {
        fn visit_expr(&mut self, expr: &mut Expr) {
            if let Expr::Placeholder { span } = expr {
                if !self.skip.contains(span) {
                    let mut r = self.read.clone();
                    // The read stands where `_` was written.
                    set_root_span(&mut r, *span);
                    *expr = r;
                    self.any = true;
                }
            }
        }
    }
    let mut sub = Sub { read, skip: &owned.0, any: false };
    crate::visit_mut::walk_expr(&mut sub, e);
    sub.any
}

/// The span of a read's outermost node, set to `span` (a `_` it replaces).
fn set_root_span(e: &mut Expr, span: Span) {
    match e {
        Expr::Ident(id) => id.span = span,
        Expr::Field { span: s, .. } | Expr::TupleIndex { span: s, .. } => *s = span,
        _ => {}
    }
}

// ===== [alias] `alias` statements =====

/// [alias] Lowers every `alias` statement of the file: from the statement to
/// the end of its block, every use of a name it binds becomes a copy of the
/// place the name stands for (`pos` is `parsing.pos`, a read, a write, a
/// step, an `is` test and a qualifier's value argument, `Idx(str)`, alike).
/// No binding is made: `pos += 1` is `parsing.pos += 1`, checked as written,
/// so what may be written through a name is what may be written through its
/// place. The statement stays, its `bound` filled with each name's place, for
/// the checker to type the places where they are named and to keep the
/// names from being bound again. Outer statements first, so an alias whose
/// subject is another's name names the place under it.
pub fn lower_aliases(module: &mut Module) -> Vec<Diagnostic> {
    let mut lower = LowerAliases { diags: Vec::new() };
    crate::node_id::walk_module(&mut lower, module);
    lower.diags
}

struct LowerAliases {
    diags: Vec<Diagnostic>,
}

/// [alias] Whether `e` is a place of static steps: a lowercase name, then
/// fields (not a parenthesized `(x.f)`, a member call's callee) and
/// constant tuple indices. An index or key step is `alias:dynamic-step`;
/// anything else `alias:not-a-place`.
fn alias_subject(e: &Expr) -> Result<&Ident, Message> {
    match e {
        Expr::Ident(id) if id.name.starts_with(|c: char| c.is_lowercase() || c == '_') => Ok(id),
        Expr::Field { base, grouped: false, .. } | Expr::TupleIndex { base, .. } => alias_subject(base),
        Expr::Index { base, .. } => match alias_subject(base) {
            Ok(_) => Err(messages::alias_dynamic_step()),
            Err(e) => Err(e),
        },
        _ => Err(messages::alias_not_a_place()),
    }
}

/// [alias] The dotted spelling of a place, as a qualifier's value argument
/// writes one (`parsing.str`, `t.0`).
fn place_path(e: &Expr) -> Option<String> {
    match e {
        Expr::Ident(id) => Some(id.name.clone()),
        Expr::Field { base, field, .. } => Some(format!("{}.{}", place_path(base)?, field.name)),
        Expr::TupleIndex { base, index, .. } => Some(format!("{}.{index}", place_path(base)?)),
        _ => None,
    }
}

impl LowerAliases {
    /// The names `decl` binds with their places, filling `decl.bound`; none
    /// when its subject is refused.
    fn bind(&mut self, decl: &mut AliasDecl) -> Vec<AliasBound> {
        let root = match alias_subject(&decl.subject) {
            Ok(root) => root.name.clone(),
            Err(m) => {
                // The names stand for nothing, which their uses read as an
                // error already reported.
                let at = decl.subject.span();
                self.diags.push(Diagnostic::error(m, at));
                decl.bound = decl.names().into_iter().map(|n| AliasBound { name: n.clone(), place: Expr::Error { span: at }, uses: Vec::new() }).collect();
                return decl.bound.clone();
            }
        };
        let mut bound: Vec<AliasBound> = Vec::new();
        let entries: Vec<(Ident, Expr)> = match &decl.fields {
            Some(fields) => fields
                .iter()
                .map(|f| {
                    let place = Expr::Field { base: Box::new(decl.subject.clone()), field: f.field.clone(), span: f.field.span, grouped: false };
                    (f.name.clone(), place)
                })
                .collect(),
            None => decl.name.iter().map(|n| (n.clone(), decl.subject.clone())).collect(),
        };
        for (name, place) in entries {
            if name.name == root {
                self.diags.push(Diagnostic::error(messages::alias_names_itself(&name.name), name.span));
            } else if bound.iter().any(|b| b.name.name == name.name) {
                self.diags.push(Diagnostic::error(messages::var_no_shadow_already_declared(&name.name), name.span));
            } else {
                bound.push(AliasBound { name, place, uses: Vec::new() });
            }
        }
        decl.bound = bound.clone();
        bound
    }
}

impl crate::visit_mut::MutVisitor for LowerAliases {
    fn visit_block(&mut self, block: &mut Block) {
        for i in 0..block.stmts.len() {
            let Stmt::Alias(decl) = &mut block.stmts[i] else { continue };
            let bound = self.bind(decl);
            if bound.is_empty() {
                continue;
            }
            let mut subst = AliasSubst { uses: vec![0; bound.len()], bound };
            for stmt in &mut block.stmts[i + 1..] {
                crate::visit_mut::walk_stmt(&mut subst, stmt);
            }
            for (b, uses) in subst.bound.iter().zip(&subst.uses) {
                if *uses == 0 {
                    self.diags.push(Diagnostic::warning(messages::alias_unused(&b.name.name), b.name.span));
                }
            }
            if let Stmt::Alias(decl) = &mut block.stmts[i] {
                decl.bound = subst.bound;
            }
        }
    }
}

/// [alias] Writes one statement's places in for its names, in the
/// statements after it.
struct AliasSubst {
    bound: Vec<AliasBound>,
    /// How many times each name was written in.
    uses: Vec<u32>,
}

impl AliasSubst {
    fn find(&self, name: &str) -> Option<usize> {
        self.bound.iter().position(|b| b.name.name == name)
    }
}

impl crate::visit_mut::MutVisitor for AliasSubst {
    fn visit_expr(&mut self, expr: &mut Expr) {
        let Expr::Ident(id) = expr else { return };
        let Some(i) = self.find(&id.name) else { return };
        self.uses[i] += 1;
        // The place, its outermost node and its last field at the written
        // name, so a diagnostic about the use (a write the place does not
        // allow) lands on it; the nodes inside keep the spans of the
        // statement that named them, as `p.(a, b)`'s copies of `p` do.
        let at = id.span;
        self.bound[i].uses.push(at);
        let mut copy = self.bound[i].place.clone();
        match &mut copy {
            Expr::Ident(id) => id.span = at,
            Expr::Field { span, field, .. } => {
                *span = at;
                field.span = at;
            }
            Expr::TupleIndex { span, .. } | Expr::Error { span } => *span = at,
            _ => {}
        }
        *expr = copy;
    }

    fn visit_type_ref(&mut self, ty: &mut TypeRef) {
        // A place in a qualifier's value arguments (`Idx(str)`, `Idx(str.inner)`).
        for arg in &mut ty.value_args {
            let Type::Named { base, .. } = arg else { continue };
            // A binder (`?cmp`) declares a name; a selected fn (`cmp@P`)
            // names a function.
            if base.binder || base.at.is_some() {
                continue;
            }
            let name = &base.name.name;
            let head = name.split('.').next().unwrap_or(name);
            let Some(i) = self.find(head) else { continue };
            let Some(path) = place_path(&self.bound[i].place) else { continue };
            base.name.name = format!("{path}{}", &name[head.len()..]);
            self.uses[i] += 1;
        }
        // [proj-root-path] A root names the alias's place itself: `Str in
        // s`, `s` naming `p.str`, is `Str in p.str`.
        for f in &mut ty.from {
            let name = f.name.clone();
            let head = name.split('.').next().unwrap_or(&name);
            let Some(i) = self.find(head) else { continue };
            let Some(path) = place_path(&self.bound[i].place) else { continue };
            f.name = format!("{path}{}", &name[head.len()..]);
            self.uses[i] += 1;
        }
    }
}
