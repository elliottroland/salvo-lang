//! [op-unique-shape] **A function of a unique shape on a type is declared in the
//! type's own file** (user decision O1-D, 2026-10-27; the operator record
//! "D's details"). The operators are names (`a == b` is `eq(a, b)`, `"${x}"`
//! is `to_str(x)`, `for x in c` is `next(iter(c))`, O1-B), resolved exactly
//! as those calls are; this placement rule is what makes the name-based call
//! *the* type's operator: for a concrete type there is never a second
//! candidate, so no import or local declaration can change what `==` means
//! on it.
//!
//! A per-declaration check, an interface fact of the `resolve` phase: each
//! fn declaration (top-level, hoisted from a struct body, stamped, an effect
//! member, a qualifier's fn) whose name, explicit arity and — for `eq`,
//! `cmp` and `next` — return type match a row of [`SHAPES`] is *on* the base
//! type of its first explicit parameter, qualifiers stripped (D-2), and that
//! type's declaring file (D-1) is the only file it may be declared in. A
//! second one anywhere else is an error at its declaration, used or not.
//!
//! * Exempt (D-4): a `fns` group's member signatures (they state a shape,
//!   they implement nothing), comptime templates (what they stamp lands on
//!   the type and is checked as a written fn there), and a handler's members
//!   (each implements its effect's member, which is the declaration checked).
//! * Structural types have a std home (D-5): tuples and fn types
//!   `std.core.basic`, arrays `std.core.array`; an `eff[E]` handle is the
//!   type `Eff` and lives where `Eff` is declared. A literal type is on its
//!   base. A non-union alias names the type it expands to ([type-alias]:
//!   aliases are structural).
//! * [union-arm-home] A union, anonymous or named, has a home **per arm**
//!   (user decision 2026-11-29): a shape on it is declared only in a file
//!   that defines every arm, `None` neutral, and `std.core.union` is the one
//!   exempt file (`eq<T>(T?, T?)`). A `by` clause on a named union stamps
//!   its members as fns declared there, so it is refused the same way, at
//!   its `by` site.
//! * A bare type parameter has no home, so a shape on one is refused: the
//!   catch-all `fn to_str<T>(x: T)`.

use std::collections::HashSet;

use salvo_syntax::ast::{FnDecl, Item, Type, TypeDecl};
use salvo_syntax::messages;

use crate::diag::FileDiagnostic;
use crate::resolve::ModuleScope;
use crate::source::{ModulePath, SourceFile};

/// What a shape's return type must be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ret {
    /// Anything.
    Any,
    /// std's scalar of this name.
    Scalar(&'static str),
    /// `T?`, for any `T` [iter-option].
    Next,
}

/// [op-unique-shape] The class (D-3, D-6): name, explicit parameters (implicit
/// ones not counted), return. Adding a member is a row here.
const SHAPES: &[(&str, usize, Ret)] = &[
    ("eq", 2, Ret::Scalar("Bool")),
    ("cmp", 2, Ret::Scalar("Int")),
    ("plus", 2, Ret::Any),
    ("minus", 2, Ret::Any),
    ("times", 2, Ret::Any),
    ("divide", 2, Ret::Any),
    ("rem", 2, Ret::Any),
    ("neg", 1, Ret::Any),
    ("pow", 2, Ret::Any),
    ("to_str", 1, Ret::Any),
    ("iter", 1, Ret::Any),
    ("next", 1, Ret::Next),
];

/// The surface syntax a shape answers, for the message, and whether it reads
/// as a plural (`` `<`, `>`, `<=` and `>=` mean ``).
fn spelled(name: &str) -> (&'static str, bool) {
    match name {
        "eq" => ("`==` and `!=`", true),
        "cmp" => ("`<`, `>`, `<=` and `>=`", true),
        "plus" => ("`+`", false),
        "minus" => ("`-`", false),
        "times" => ("`*`", false),
        "divide" => ("`/`", false),
        "rem" => ("`%`", false),
        "neg" => ("unary `-`", false),
        "pow" => ("`**`", false),
        "to_str" => ("interpolation (`${…}`)", false),
        _ => ("`for`", false),
    }
}

/// [op-unique-shape] Which unique shape `f` has, if any: a row's name, its
/// explicit arity, and its return type where the row names one
/// (`written_ret_is` says whether a written type is std's scalar of a name).
/// A type-named fn (`fn Mut List<T>(…)`) is a constructor, never a shape.
fn shape_of(f: &FnDecl, written_ret_is: &dyn Fn(&Type, &str) -> bool) -> Option<&'static str> {
    let (name, arity, ret) = SHAPES.iter().find(|(n, _, _)| *n == shape_name(f))?;
    if f.type_name.is_some() || f.params.iter().filter(|p| !p.implicit).count() != *arity {
        return None;
    }
    let fits = match ret {
        Ret::Any => true,
        Ret::Scalar(s) => f.return_type.as_ref().is_some_and(|t| written_ret_is(t, s)),
        Ret::Next => f.return_type.as_ref().is_some_and(is_next_return),
    };
    fits.then_some(*name)
}

/// [obligation-by] The name a shape is read from: a clause's stamp is written in
/// its type's namespace (`Point.cmp`), and it is the shape `cmp`. A written
/// dotted head (`fn Point.cmp`) is an ordinary function about the type and has
/// no shape.
fn shape_name(f: &FnDecl) -> &str {
    match &f.stamped {
        Some(st) if st.site == f.span => f.name.name.strip_prefix(st.at_type.as_str()).and_then(|r| r.strip_prefix('.')).unwrap_or(&f.name.name),
        _ => &f.name.name,
    }
}

/// `T?`, `T` anything.
fn is_next_return(t: &Type) -> bool {
    matches!(t, Type::Nullable { .. })
}

/// Where a shape on a type may be declared.
enum Home {
    /// The file declaring the type, how the message names the type, and
    /// whether the type is declared there (or is a structural type std gives
    /// that file as its home).
    File(usize, String, bool),
    /// A bare type parameter: nowhere.
    Nowhere(String),
    /// [union-arm-home] A union: its arms, flattened (a named component
    /// expanded in place), each with its own home.
    Union(Vec<UnionArm>),
    /// Not resolvable here (an unresolved name is reported elsewhere, and a
    /// program without std has no structural homes): not checked.
    Unknown,
}

/// [union-arm-home] Where one arm of a union is defined.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ArmHome {
    /// The file that defines it: its base type's, or, for an arm built from
    /// type variables (`Ok T`, `Ok List<T>`), its qualifier's.
    File(usize),
    /// `None`, which neither gives nor denies a home.
    Neutral,
    /// No file, and why, as the message says it.
    Nowhere(&'static str),
}

/// [union-arm-home] One arm of a union, as a message names it, and its home.
#[derive(Clone, Debug, PartialEq, Eq)]
struct UnionArm {
    text: String,
    home: ArmHome,
}

/// [union-arm-home] Where a type is read: its file, the type parameters in
/// scope there, and the alias parameters bound to the arguments written
/// where the alias was used (each read in the scope of that use).
#[derive(Clone, Default)]
struct Env {
    file: usize,
    generics: Vec<String>,
    subst: Vec<Bound>,
    /// Inside a declaration that declares tags: an arm's leading name is one of its tags,
    /// and the arm is at home in its file whatever its payload.
    tags: bool,
}

/// [union-arm-home] An alias's type parameter and its argument.
#[derive(Clone)]
struct Bound {
    name: String,
    arg: Type,
    env: Env,
}

impl Env {
    fn new(file: usize, generics: &[&str]) -> Env {
        Env { file, generics: generics.iter().map(|g| g.to_string()).collect(), subst: Vec::new(), tags: false }
    }

    fn bound(&self, name: &str) -> Option<&Bound> {
        self.subst.iter().find(|b| b.name == name)
    }

    fn is_var(&self, name: &str) -> bool {
        self.bound(name).is_none() && self.generics.iter().any(|g| g == name)
    }

    /// The scope of alias `t`'s right-hand side, in its file, its parameters
    /// bound to `args` read here.
    fn enter(&self, t: &TypeDecl, alias_file: usize, args: &[Type]) -> Env {
        Env {
            file: alias_file,
            generics: t.generics.iter().map(|g| g.name.clone()).collect(),
            subst: t
                .generics
                .iter()
                .zip(args)
                .map(|(g, a)| Bound { name: g.name.clone(), arg: a.clone(), env: self.clone() })
                .collect(),
            tags: crate::ceiling::declares_tags(t),
        }
    }

    /// [union-arm-home] Whether `ty` mentions a type variable: a parameter in
    /// scope, or an alias parameter bound to an argument that does.
    fn mentions_var(&self, ty: &Type) -> bool {
        match ty {
            Type::Named { base, .. } => {
                let name = base.name.name.as_str();
                if let Some(b) = self.bound(name) {
                    return b.env.mentions_var(&b.arg);
                }
                self.is_var(name) || base.args.iter().any(|a| self.mentions_var(a))
            }
            Type::QualifiedGroup { base, .. } => self.mentions_var(base),
            Type::Union { arms, .. } => arms.iter().any(|a| self.mentions_var(a)),
            Type::Spread { .. } => true,
            Type::Marked { inner, .. } => self.mentions_var(inner),
            Type::Literal { .. } | Type::QualifiedLiteral { .. } | Type::StructArm { .. } => false,
            Type::Tuple { elems, .. } => elems.iter().any(|a| self.mentions_var(a)),
            Type::Array { elem, .. } => self.mentions_var(elem),
            Type::Nullable { inner, .. } => self.mentions_var(inner),
            Type::Fn { params, ret, .. } => params.iter().any(|a| self.mentions_var(a)) || self.mentions_var(ret),
        }
    }
}

/// The qualifiers that are the language's own and no file's.
const LANGUAGE_QUALIFIERS: &[&str] = &["Mut", "once", "proj"];

/// The std files structural types live in [op-unique-shape] (D-5), and the
/// one file exempt from [union-arm-home].
struct StdHomes {
    basic: Option<usize>,
    array: Option<usize>,
    union: Option<usize>,
}

struct Ctx<'a, 'p> {
    files: &'a [SourceFile],
    scopes: &'a [ModuleScope<'p>],
    decls: &'a crate::decl_id::DeclIndex,
    homes: StdHomes,
    /// [union-recursive] The declarations [`Ctx::nominal`] is testing: a union that names
    /// itself (`Arr List<J>`) is nominal if its arms are, the reference taken as holding.
    nominal_testing: std::cell::RefCell<Vec<usize>>,
}

impl Ctx<'_, '_> {
    /// [op-unique-shape] The home of `ty` written in `file` with the type
    /// parameters `generics` in scope (D-2, D-5); a union's is per arm
    /// [union-arm-home].
    fn home(&self, ty: &Type, file: usize, generics: &[&str], depth: u8) -> Home {
        let at = |f: Option<usize>, what: &str| match f {
            Some(f) => Home::File(f, what.to_string(), false),
            None => Home::Unknown,
        };
        // [union-arm-home] An arm of a named union written as a type, by its tag (`Object
        // Map<Str, Json>`) or through its union (`Json.Object`), is one type: the arm, at home
        // where the union that declares the tag is.
        if let Some(home) = self.tag_arm_home(ty, file) {
            return home;
        }
        match ty {
            Type::Named { base, .. } => {
                let name = base.name.name.as_str();
                if generics.contains(&name) {
                    return Home::Nowhere(name.to_string());
                }
                let scope = &self.scopes[file];
                // The checker expands an alias before it looks a struct up
                // (`lower_base_ref`), so a file's own alias beside an
                // imported struct of its name is the alias.
                if let Some(t) = scope.type_aliases.get(name) {
                    return self.alias_home(t, name, &base.args, &Env::new(file, generics), depth);
                }
                if let Some(f) = scope.struct_files.get(name) {
                    return Home::File(*f, format!("`{name}`"), true);
                }
                if let Some(f) = scope.opaque_type_files.get(name) {
                    // [effect-eff-handle] `eff[E]` is the type `Eff`, which nobody
                    // writes: named as the handle it is.
                    if name == crate::check::EFF_TYPE {
                        return Home::File(*f, "`eff[…]` handles".to_string(), false);
                    }
                    return Home::File(*f, format!("`{name}`"), true);
                }
                // [union-arm-home] `None` is the language's, an arm with no
                // home of its own.
                if name == "None" && base.args.is_empty() {
                    return Home::Union(vec![UnionArm { text: "`None`".to_string(), home: ArmHome::Neutral }]);
                }
                Home::Unknown
            }
            // [union-arm-home] Qualifiers over a union (`Good (T | S)`) are
            // read as the arm they make, as inside a union.
            Type::QualifiedGroup { base, .. } if matches!(**base, Type::Union { .. } | Type::Nullable { .. }) => {
                self.union_home(ty, &Env::new(file, generics), depth)
            }
            Type::QualifiedGroup { base, .. } => self.home(base, file, generics, depth),
            Type::StructArm { .. } => Home::Unknown,
            Type::Literal { value, .. } | Type::QualifiedLiteral { value, .. } => {
                let base = value.base();
                let scope = &self.scopes[file];
                match scope.opaque_type_files.get(base) {
                    Some(f) => Home::File(*f, format!("`{base}`"), true),
                    None => Home::Unknown,
                }
            }
            Type::Tuple { .. } => at(self.homes.basic, "tuples"),
            Type::Fn { .. } => at(self.homes.basic, "fn types"),
            Type::Array { .. } => at(self.homes.array, "arrays (`Array<T>`)"),
            Type::Union { arms, .. } => match self.qualified_by(arms, file, depth) {
                Some(home) => home,
                None => self.union_home(ty, &Env::new(file, generics), depth),
            },
            Type::Nullable { .. } => self.union_home(ty, &Env::new(file, generics), depth),
            Type::Spread { .. } => Home::Unknown,
            Type::Marked { inner, .. } => self.home(inner, file, generics, depth),
        }
    }

    /// [union-arm-home] A named union is not its own home: its arms are,
    /// read in the alias's own file with its parameters bound to `args`
    /// (read in `env`). Any other alias is structural [type-alias] and names
    /// what it expands to, its parameters bound the same way.
    fn alias_home(&self, t: &TypeDecl, name: &str, args: &[Type], env: &Env, depth: u8) -> Home {
        // [node-file] A declaration's file is its name's.
        let Some(alias_file) = self.decls.file_of(t.name.span) else {
            return Home::Unknown;
        };
        if depth >= 8 {
            return Home::Unknown;
        }
        let inner = env.enter(t, alias_file, args);
        // [union-nominal] A named union the type model carries is a type of its own,
        // declared in its file, whatever its arms are.
        if self.nominal(t, alias_file, depth) {
            return Home::File(alias_file, format!("`{name}`"), true);
        }
        match &t.alias {
            Some(target @ (Type::Union { .. } | Type::Nullable { .. })) => self.union_home(target, &inner, depth + 1),
            None => Home::File(alias_file, format!("`{name}`"), true),
            Some(target) => match self.home_in(target, &inner, depth + 1) {
                // Unbound (`Id` with no argument): depends on the use.
                Home::Nowhere(n) if inner.is_var(&n) => Home::Unknown,
                h => h,
            },
        }
    }

    /// [union-nominal] The home of a written set one of whose arms names its union
    /// (`Plain.Json | Str`): that union's, when it is one of its own ([`Ctx::nominal`]).
    fn qualified_by(&self, arms: &[Type], file: usize, depth: u8) -> Option<Home> {
        let scope = &self.scopes[file];
        arms.iter().find_map(|a| {
            let Type::Named { qualifiers, base } = a else { return None };
            let (union, _) = base.name.name.rsplit_once('.')?;
            let t = scope.type_aliases.get(union).filter(|_| qualifiers.is_empty())?;
            let f = self.decls.file_of(t.name.span)?;
            self.nominal(t, f, depth).then(|| Home::File(f, format!("`{union}`"), true))
        })
    }

    /// [union-nominal] Whether the alias `t` (declared in `file`) declares a named union the
    /// type model carries as a type of its own: a union of plain arms, each a type, a tag
    /// over one or a named union of the same kind; no `None`, literal, spread, `?` mark,
    /// claim, `Mut`, projection or bare type parameter arm (those stay the structural union
    /// of their arms, whose home is per arm).
    fn nominal(&self, t: &TypeDecl, file: usize, depth: u8) -> bool {
        if depth >= 8 || t.row.is_some() {
            return false;
        }
        let Some(Type::Union { arms, .. }) = &t.alias else { return false };
        // [union-root] A union generic over a root is a type of its own (the
        // checker's `whole_ceiling` gives it a ceiling whatever its arms project).
        if t.fn_slots.iter().any(|s| matches!(s, salvo_syntax::ast::SlotDecl::Root(_))) {
            return true;
        }
        let addr = t as *const TypeDecl as usize;
        if self.nominal_testing.borrow().contains(&addr) {
            return true;
        }
        self.nominal_testing.borrow_mut().push(addr);
        let generics: Vec<&str> = t.generics.iter().map(|g| g.name.as_str()).collect();
        let nominal = arms.iter().all(|a| self.plain_top(a, file, &generics, false, depth));
        self.nominal_testing.borrow_mut().pop();
        nominal
    }

    /// [union-claim] [`Ctx::nominal`]'s test of one arm at its top, where `Mut` stays in the
    /// payload (`Mut InEntry`, `Got Mut A`) and so does a declared claim under a tag
    /// (`Full NonEmpty Str`, no value arguments); the checker's `plain_union_arm` agrees.
    fn plain_top(&self, ty: &Type, file: usize, generics: &[&str], tagged: bool, depth: u8) -> bool {
        let scope = &self.scopes[file];
        let language = |q: &salvo_syntax::ast::TypeRef| LANGUAGE_QUALIFIERS.contains(&q.name.name.as_str()) || q.name.name == "ref";
        let declared = |q: &salvo_syntax::ast::TypeRef| scope.qualifiers.contains_key(q.name.name.as_str());
        let split = |qs: &[salvo_syntax::ast::TypeRef]| -> Option<(Vec<salvo_syntax::ast::TypeRef>, bool)> {
            let tagged = tagged || qs.iter().any(|q| !language(q) && !declared(q));
            let kept = |q: &salvo_syntax::ast::TypeRef| q.from.is_empty() && q.args.is_empty() && q.value_args.is_empty() && (q.name.name == "Mut" || (tagged && declared(q)));
            if qs.iter().any(|q| (language(q) || declared(q)) && !kept(q)) {
                return None;
            }
            Some((qs.iter().filter(|q| !language(q) && !declared(q)).cloned().collect(), tagged))
        };
        match ty {
            Type::Named { qualifiers, base } => {
                let Some((tags, tagged)) = split(qualifiers) else { return false };
                // An auto-tagged `Mut T` is a bare variable under its claim.
                let claimed = tags.len() < qualifiers.len();
                if claimed && !tagged && base.args.is_empty() && generics.contains(&base.name.name.as_str()) {
                    return false;
                }
                self.plain_arm(&Type::Named { qualifiers: tags, base: base.clone() }, file, generics, true, depth)
            }
            Type::QualifiedGroup { qualifiers, base, .. } if !matches!(**base, Type::Union { .. }) => {
                let Some((tags, tagged)) = split(qualifiers) else { return false };
                let _ = tags;
                self.plain_top(base, file, generics, tagged, depth)
            }
            other => self.plain_arm(other, file, generics, true, depth),
        }
    }

    /// [union-nominal] [`Ctx::nominal`]'s test of one arm (`top`) or a type inside one.
    fn plain_arm(&self, ty: &Type, file: usize, generics: &[&str], top: bool, depth: u8) -> bool {
        let scope = &self.scopes[file];
        let claims = |qs: &[salvo_syntax::ast::TypeRef]| qs.iter().any(|q| LANGUAGE_QUALIFIERS.contains(&q.name.name.as_str()) || q.name.name == "ref" || scope.qualifiers.contains_key(q.name.name.as_str()));
        match ty {
            Type::Named { qualifiers, base } => {
                let name = base.name.name.as_str();
                if claims(qualifiers) || !base.from.is_empty() || !base.value_args.is_empty() || name == "None" && base.args.is_empty() {
                    return false;
                }
                if top && qualifiers.is_empty() && base.args.is_empty() && generics.contains(&name) {
                    return false;
                }
                if let Some(t) = scope.type_aliases.get(name) {
                    if matches!(t.alias, Some(Type::Union { .. } | Type::Nullable { .. })) {
                        return self.decls.file_of(t.name.span).is_some_and(|f| self.nominal(t, f, depth + 1));
                    }
                }
                base.args.iter().all(|a| self.plain_arm(a, file, generics, false, depth))
            }
            Type::QualifiedGroup { qualifiers, base, .. } => !claims(qualifiers) && self.plain_arm(base, file, generics, false, depth),
            Type::Tuple { elems, .. } => elems.iter().all(|e| self.plain_arm(e, file, generics, false, depth)),
            Type::Array { elem, .. } => self.plain_arm(elem, file, generics, false, depth),
            Type::Fn { params, ret, .. } => params.iter().all(|p| self.plain_arm(p, file, generics, false, depth)) && self.plain_arm(ret, file, generics, false, depth),
            Type::Union { arms, .. } => !top && arms.iter().all(|a| self.plain_arm(a, file, generics, false, depth)),
            Type::Nullable { inner, .. } => !top && self.plain_arm(inner, file, generics, false, depth),
            Type::Literal { .. } | Type::QualifiedLiteral { .. } | Type::StructArm { .. } | Type::Spread { .. } | Type::Marked { .. } => false,
        }
    }

    /// [union-arm-home] [`Ctx::home`] of `ty` read in `env`, whose alias
    /// parameters are bound to the arguments at their uses: a bound
    /// parameter is its argument, an alias is entered with its own bound.
    fn home_in(&self, ty: &Type, env: &Env, depth: u8) -> Home {
        if depth >= 16 {
            return Home::Unknown;
        }
        let generics: Vec<&str> = env.generics.iter().map(String::as_str).collect();
        if env.subst.is_empty() {
            return self.home(ty, env.file, &generics, depth);
        }
        match ty {
            Type::Named { base, .. } => {
                let name = base.name.name.as_str();
                if let Some(b) = env.bound(name) {
                    return self.home_in(&b.arg, &b.env, depth + 1);
                }
                if env.is_var(name) {
                    return Home::Nowhere(name.to_string());
                }
                match self.scopes[env.file].type_aliases.get(name) {
                    Some(t) => self.alias_home(t, name, &base.args, env, depth + 1),
                    None => self.home(ty, env.file, &generics, depth),
                }
            }
            Type::Union { .. } | Type::Nullable { .. } => self.union_home(ty, env, depth),
            Type::QualifiedGroup { base, .. } if matches!(**base, Type::Union { .. } | Type::Nullable { .. }) => {
                self.union_home(ty, env, depth)
            }
            Type::QualifiedGroup { base, .. } => self.home_in(base, env, depth + 1),
            _ => self.home(ty, env.file, &generics, depth),
        }
    }

    /// [union-arm-home] The arms of a union and their homes, or `Unknown`
    /// when one cannot be told here.
    fn union_home(&self, ty: &Type, env: &Env, depth: u8) -> Home {
        let mut arms = Vec::new();
        if self.union_arms(ty, env, depth, &mut arms) {
            Home::Union(arms)
        } else {
            Home::Unknown
        }
    }

    /// [union-arm-home] Push each arm of `ty` (read in `env`) with its home,
    /// flattening named components and aliases; false when an arm's home
    /// cannot be told (an unresolved name, reported elsewhere; a program
    /// without std).
    fn union_arms(&self, ty: &Type, env: &Env, depth: u8, out: &mut Vec<UnionArm>) -> bool {
        if depth >= 16 {
            return false;
        }
        let arm = |home: ArmHome| UnionArm { text: format!("`{ty}`"), home };
        match ty {
            Type::Union { arms, .. } => arms.iter().all(|a| self.union_arms(a, env, depth + 1, out)),
            Type::Nullable { inner, .. } => {
                if !self.union_arms(inner, env, depth + 1, out) {
                    return false;
                }
                out.push(UnionArm { text: "`None`".to_string(), home: ArmHome::Neutral });
                true
            }
            Type::Spread { .. } => {
                out.push(arm(ArmHome::Nowhere("a spread of a type parameter")));
                true
            }
            Type::Marked { inner, .. } => self.union_arms(inner, env, depth + 1, out),
            Type::StructArm { .. } => false,
            Type::Named { qualifiers, base } => {
                let name = base.name.name.as_str();
                if env.tags && qualifiers.first().is_some_and(|q| self.leads_a_tag(q, env)) {
                    out.push(arm(ArmHome::File(env.file)));
                    return true;
                }
                if let Some(b) = env.bound(name) {
                    if !qualifiers.is_empty() && b.env.mentions_var(&b.arg) {
                        return self.qualified_arm(ty, qualifiers, env, out);
                    }
                    return self.union_arms(&b.arg, &b.env, depth + 1, out);
                }
                if env.mentions_var(ty) {
                    if !qualifiers.is_empty() {
                        return self.qualified_arm(ty, qualifiers, env, out);
                    }
                    if env.is_var(name) {
                        out.push(arm(ArmHome::Nowhere("a bare type parameter")));
                        return true;
                    }
                }
                let scope = &self.scopes[env.file];
                if let Some(t) = scope.type_aliases.get(name) {
                    let Some(alias_file) = self.decls.file_of(t.name.span) else { return false };
                    // [union-nominal] A named union among the arms is one arm, its file's.
                    if self.nominal(t, alias_file, depth) {
                        out.push(arm(ArmHome::File(alias_file)));
                        return true;
                    }
                    let Some(target) = &t.alias else {
                        out.push(arm(ArmHome::File(alias_file)));
                        return true;
                    };
                    return self.union_arms(target, &env.enter(t, alias_file, &base.args), depth + 1, out);
                }
                if name == "None" && qualifiers.is_empty() && base.args.is_empty() && !scope.struct_files.contains_key(name) {
                    out.push(arm(ArmHome::Neutral));
                    return true;
                }
                let bare = Type::Named { qualifiers: vec![], base: base.clone() };
                self.base_arm(&bare, ty, env, depth, out)
            }
            Type::QualifiedGroup { qualifiers, base, .. } => {
                if env.tags && qualifiers.first().is_some_and(|q| self.leads_a_tag(q, env)) {
                    out.push(arm(ArmHome::File(env.file)));
                    return true;
                }
                if env.mentions_var(base) {
                    self.qualified_arm(ty, qualifiers, env, out)
                } else {
                    self.union_arms(base, env, depth + 1, out)
                }
            }
            Type::Literal { .. } | Type::QualifiedLiteral { .. } | Type::Tuple { .. } | Type::Fn { .. } | Type::Array { .. } => {
                self.base_arm(ty, ty, env, depth, out)
            }
        }
    }

    /// [union-arm-home] An arm whose base names a concrete type (not an
    /// alias): that type's home, whatever its qualifiers.
    fn base_arm(&self, bare: &Type, written: &Type, env: &Env, depth: u8, out: &mut Vec<UnionArm>) -> bool {
        let text = format!("`{written}`");
        let generics: Vec<&str> = env.generics.iter().map(String::as_str).collect();
        match self.home(bare, env.file, &generics, depth + 1) {
            Home::File(f, ..) => out.push(UnionArm { text, home: ArmHome::File(f) }),
            Home::Union(arms) => out.extend(arms),
            Home::Nowhere(_) => out.push(UnionArm { text, home: ArmHome::Nowhere("a bare type parameter") }),
            Home::Unknown => return false,
        }
        true
    }

    /// [union-arm-home] The home of a type that is one arm of a named union in scope: `Tag
    /// Payload` with `Tag` a tag a union declares (no qualifier answering to it), or
    /// `Union.Tag`. The union's file; `None` for any other type.
    fn tag_arm_home(&self, ty: &Type, file: usize) -> Option<Home> {
        let scope = &self.scopes[file];
        let (union, tag): (Option<&str>, &str) = match ty {
            Type::Named { qualifiers, base } if qualifiers.is_empty() && base.args.is_empty() && base.value_args.is_empty() => {
                let (u, t) = base.name.name.rsplit_once('.')?;
                (Some(u), t)
            }
            Type::Named { qualifiers, .. } | Type::QualifiedGroup { qualifiers, .. } => {
                let q = qualifiers.first()?;
                let name = q.name.name.as_str();
                if LANGUAGE_QUALIFIERS.contains(&name) || name == "ref" || scope.qualifiers.contains_key(name) || !q.args.is_empty() || !q.value_args.is_empty() || name.contains('.') {
                    return None;
                }
                (None, name)
            }
            _ => return None,
        };
        let declares = |t: &TypeDecl| -> bool {
            let arms: Vec<&Type> = match &t.alias {
                Some(Type::Union { arms, .. }) => arms.iter().collect(),
                Some(other) => vec![other],
                None => return false,
            };
            arms.iter().any(|a| {
                let a = match a {
                    Type::Marked { inner, .. } => &**inner,
                    other => *other,
                };
                match a {
                    Type::Named { qualifiers, base } => match qualifiers.first() {
                        Some(q) => q.name.name == tag,
                        None => union.is_some() && base.name.name == tag && base.args.is_empty(),
                    },
                    Type::QualifiedGroup { qualifiers, .. } => qualifiers.first().is_some_and(|q| q.name.name == tag),
                    _ => false,
                }
            })
        };
        let found: Vec<&TypeDecl> = match union {
            Some(u) => scope.type_aliases.get(u).copied().filter(|t| declares(t)).into_iter().collect(),
            None => scope.type_aliases.values().copied().filter(|t| declares(t)).collect(),
        };
        let [decl] = found[..] else { return None };
        let home = self.decls.file_of(decl.name.span)?;
        Some(Home::File(home, format!("the `{tag}` arm of `{}`", decl.name.name), true))
    }

    /// [union-arm-home] Whether an arm's leading name in a declaration that declares tags is
    /// one of its tags: not the language's, and no qualifier answers to it (a provenance
    /// qualifier is a claim, never a tag [union-claim-arm]).
    fn leads_a_tag(&self, q: &salvo_syntax::ast::TypeRef, env: &Env) -> bool {
        let name = q.name.name.as_str();
        !LANGUAGE_QUALIFIERS.contains(&name) && !self.scopes[env.file].qualifiers.contains_key(name)
    }

    /// [union-arm-home] An arm built from type variables (`Ok T`, `Ok
    /// List<T>`): its qualifiers' file, when they are all declared in one;
    /// the language's own (`Mut`) are nobody's. An unresolved qualifier is
    /// reported elsewhere, so the arm is not judged.
    fn qualified_arm(&self, ty: &Type, qualifiers: &[salvo_syntax::ast::TypeRef], env: &Env, out: &mut Vec<UnionArm>) -> bool {
        let scope = &self.scopes[env.file];
        let mut homes: Vec<usize> = Vec::new();
        for q in qualifiers {
            let name = q.name.name.as_str();
            if LANGUAGE_QUALIFIERS.contains(&name) {
                continue;
            }
            let Some(decls) = scope.qualifiers.get(name) else { return false };
            for f in decls.iter().filter_map(|d| self.decls.file_of(d.name.span)) {
                if !homes.contains(&f) {
                    homes.push(f);
                }
            }
        }
        let home = match homes.as_slice() {
            [one] => ArmHome::File(*one),
            [] => ArmHome::Nowhere("built from type parameters with no declared qualifier"),
            _ => ArmHome::Nowhere("built from type parameters with qualifiers declared in several files"),
        };
        out.push(UnionArm { text: format!("`{ty}`"), home });
        true
    }

    /// Whether a written return type is std's scalar `name`.
    fn is_scalar(&self, file: usize, ty: &Type, name: &str) -> bool {
        let Type::Named { qualifiers, base } = ty else { return false };
        if !qualifiers.is_empty() || base.name.name != name {
            return false;
        }
        match self.homes.basic {
            Some(basic) => self.scopes[file].opaque_type_files.get(name) == Some(&basic),
            None => true,
        }
    }

    fn file_text(&self, file: usize) -> String {
        let f = &self.files[file];
        format!("`{}` (module `{}`)", f.name, f.module)
    }

    /// [op-unique-shape] Check one declaration; `outer` are the type parameters
    /// of the declaration containing it (an effect's, a qualifier's).
    fn check(&self, file: usize, f: &FnDecl, outer: &[&str], out: &mut Vec<FileDiagnostic>, refused: &mut HashSet<usize>) {
        if f.compfn.as_ref().is_some_and(|c| c.bound.is_some()) {
            return;
        }
        let Some(shape) = shape_of(f, &|t, s| self.is_scalar(file, t, s)) else { return };
        let Some(first) = f.params.iter().find(|p| !p.implicit) else { return };
        let mut generics: Vec<&str> = outer.to_vec();
        generics.extend(f.generics.iter().map(|g| g.name.as_str()));
        generics.extend(f.generic_canbe.iter().map(|(g, _)| g.name.as_str()));
        let explicit: Vec<String> =
            f.params.iter().filter(|p| !p.implicit).map(|p| p.ty.to_string()).collect();
        let sig = format!("{}({})", shape_name(f), explicit.join(", "));
        let (ops, plural) = spelled(shape);
        let message = match self.home(&first.ty, file, &generics, 0) {
            Home::Unknown => return,
            Home::File(home, ..) if home == file => return,
            Home::File(home, what, declared) => {
                // A std file is not the program's to edit: the remedy is the name.
                let std_home = self.files[home].is_std && !self.files[file].is_std;
                messages::op_unique_shape_outside_home(
                    &sig,
                    shape,
                    &what,
                    ops,
                    plural,
                    declared,
                    &self.file_text(home),
                    std_home,
                )
            }
            Home::Nowhere(param) => messages::op_unique_shape_bare_type_param(&sig, shape, &param, ops, plural),
            Home::Union(arms) => {
                let what = format!("`{}`", first.ty);
                let Some(refusal) = self.union_refusal(&arms, file) else { return };
                // [obligation-by] A clause's member is declared at the `by`
                // site (`member_decl` gives it that span; a written `fn … by`
                // keeps its own): the remedy is a stamp of another name, not
                // a rename of a fn nobody wrote.
                let from_clause = f.stamped.as_ref().is_some_and(|st| st.site == f.span);
                match refusal {
                    r if from_clause => {
                        let why = match r {
                            Refusal::OnlyNone => "it takes nothing but `None`".to_string(),
                            Refusal::Foreign(arm, home) => format!("its arm {arm} is defined in {}", self.file_text(home)),
                            Refusal::NoHome(arm, why) => format!("its arm {arm} is {why}, which no file defines"),
                        };
                        messages::union_arm_home_by_clause(&sig, shape, &what, ops, plural, &why)
                    }
                    Refusal::OnlyNone => messages::union_arm_home_only_none(&sig, shape, ops, plural),
                    Refusal::Foreign(arm, home) => {
                        messages::union_arm_home_foreign_arm(&sig, shape, &what, ops, plural, &arm, &self.file_text(home))
                    }
                    Refusal::NoHome(arm, why) => messages::union_arm_home_no_home(&sig, shape, &what, ops, plural, &arm, why),
                }
            }
        };
        // A clause's member is reported at its `by` site, where it is declared
        // (at a generic target its name keeps the group member's span).
        let at = if f.stamped.as_ref().is_some_and(|st| st.site == f.span) { f.span } else { f.name.span };
        out.push(FileDiagnostic::error(file, at, message));
        refused.insert(f as *const FnDecl as usize);
    }

    /// [union-arm-home] Why a shape on a union with these arms may not be
    /// declared in `file`, if it may not: an arm defined elsewhere, an arm
    /// with no home, or nothing but `None`. `std.core.union` is exempt.
    fn union_refusal(&self, arms: &[UnionArm], file: usize) -> Option<Refusal> {
        if self.homes.union == Some(file) {
            return None;
        }
        if arms.iter().all(|a| a.home == ArmHome::Neutral) {
            return Some(Refusal::OnlyNone);
        }
        arms.iter().find_map(|a| match a.home {
            ArmHome::File(h) if h != file => Some(Refusal::Foreign(a.text.clone(), h)),
            ArmHome::Nowhere(why) => Some(Refusal::NoHome(a.text.clone(), why)),
            _ => None,
        })
    }
}

/// [union-arm-home] Why a union's shape is refused in a file.
enum Refusal {
    /// An arm, as the message names it, and the file that defines it.
    Foreign(String, usize),
    /// An arm with no home, and why.
    NoHome(String, &'static str),
    /// Nothing but `None`.
    OnlyNone,
}

/// [op-unique-shape] Every declaration of a unique shape outside its type's
/// declaring file, as errors at the declaration (the `resolve` phase), and
/// the refused declarations by address: a refused one is a candidate nowhere
/// (one mistake, one diagnostic; ROADMAP 0ag, closed in B3.3c).
pub fn check_program<'p>(
    files: &[SourceFile],
    modules: &[&'p salvo_syntax::ast::Module],
    scopes: &[ModuleScope<'p>],
    decls: &crate::decl_id::DeclIndex,
    errors: &mut Vec<FileDiagnostic>,
) -> HashSet<usize> {
    let mut refused: HashSet<usize> = HashSet::new();
    let home_of = |path: ModulePath| {
        files.iter().position(|f| f.module == path && !f.is_test)
    };
    let ctx = Ctx {
        files,
        scopes,
        decls,
        nominal_testing: std::cell::RefCell::new(Vec::new()),
        homes: StdHomes {
            basic: home_of(ModulePath::std(&["core", "basic"])),
            array: home_of(ModulePath::std(&["core", "array"])),
            union: home_of(ModulePath::std(&["core", "union"])),
        },
    };
    for (file, ast) in modules.iter().enumerate() {
        if file >= scopes.len() {
            break;
        }
        for item in &ast.items {
            match item {
                Item::Fn(f) => ctx.check(file, f, &[], errors, &mut refused),
                Item::Effect(e) => {
                    let outer: Vec<&str> = e.generics.iter().map(|g| g.name.as_str()).collect();
                    for f in &e.fns {
                        ctx.check(file, f, &outer, errors, &mut refused);
                    }
                }
                Item::Qualifier(q) => {
                    let outer: Vec<&str> = q.generics.iter().map(|g| g.name.as_str()).collect();
                    for f in &q.fns {
                        ctx.check(file, f, &outer, errors, &mut refused);
                    }
                }
                _ => {}
            }
        }
    }
    refused
}
