# Naming: build plan

The plan for building the naming rework designed in NAMING.md (decisions 1 to 8 of its section 1a, design D). It follows AGENTS.md, "Large changes: plan, review, then build". Written 2026-12-17 against main at 6783e65fe. **Status: approved by the user 2026-12-17, with the answers below.** Nothing in this file changes the compiler.

Evidence marks, as in NAMING.md: **run** (I ran a scratch program with `target/debug/salvo` today), **spec** (read in the docs, spec or source, not run), **unverified**.

## 0. Resume here / Summary for approval

### What gets built

The language after this build, in the user's terms (NAMING.md section 1a):

```salvo
import std/json                       // today: import std.json
import shop/Person.cmp                // a function in namespace Person of module shop

fn List.get(list: List<T>, i: Int) [] -> (T in list)?      // claim-refined pair in
fn Idx.get(list: List<T>, i: Idx(list) Int) [] -> T in list // the claim's namespace

let xs = List.new(1, 2, 3)            // today: List(1, 2, 3)
let ys = List.mut(1, 2)               // today: Mut List(1, 2)
let e  = List.empty<Int>()            // today: List<Int>()
let n  = seq/map(names, f)            // today: map@seq(names, f)
let c  = errors/Cancelled             // today: Cancelled@errors
sort(xs, cmp = Person.cmp)            // today: cmp = cmp@Person
Fs.close(h)                           // today: close@Fs(h)
xs.get(i)                             // bare and dot calls rank across List.get and Idx.get
```

Internally: namespaced functions become candidates for their bare name, a dot call, an implicit and a by-name value; the module separator `/` is lexed by spacing; two functions of one module, namespace and base name are an error; the type-named functions, the `@module`, `@Type` and `@Effect` selectors and `rename fn` are removed; std is swept to match.

### Package order

| # | Package | Ends green how | Stop |
|---|---|---|---|
| P0 | Docs and spec draft (a names/modules page and the pages it touches; LANGUAGE_SPEC rule changes), on the local branch `wip/naming-docs`. The reviewed design that later packages land piece by piece | no compiler change | **Hard stop 1** |
| P1 | Std naming table: a script and the generated table of every std function that needs a namespace or a rename. Kept on `wip/naming-docs`; the script and table are committed with P2 | no compiler change | with P0 |
| P2 | Checker: namespaced functions reach bare names, dot calls, implicits and by-name values, `@module` selectors match module suffix, namespace, base name; an import of a base name reaches the namespaced functions of that name; fixes G5 (an ambiguity is an error); lands its docs and spec rules | additive, except N1 to N3 (section 9, Q-I) | |
| P3 | `/` module paths in every position (lexer, parser, resolve), both spellings accepted for now; `salvo fmt`, LSP and TextMate for `/`; lands its docs and spec rules | additive | |
| P4 | Declaration forms: dotted function heads (if Q-A says so), nested claim namespaces, refn targets with a namespace, import of a namespace member by full name; lands its docs and spec rules | additive, except N4 (section 9, Q-I) | |
| P5 | The migration tool (AST-span codemod, checker-assisted for renames), dry run on std | tool only | **Hard stop 2** (sample diff) |
| P6a | Std, additive: namespaces for every same-module overload set, the `new`/`empty`/`mut` constructors beside the old type-named heads, host files and ABI, intrinsic keys, wiki anchors by full name; callers untouched; lands the collections docs | additive | |
| P6b | Std base-name renames (`range`, the `Streams` members, the `rename fn` aliases in `sorted.sv`): each declaration and every caller in the repository changes in one commit, by the codemod | one cut, small by count (P1 table) | |
| P7a to P7d | Sweep the rest: P7a `examples/` and `modules/aws` (and its generator); P7b check data, including every file that uses `rename fn`, `@Type` or `@Effect`; P7c run data, parser corpus, CLI tests, inline sources in Rust tests, insta snapshots; P7d the docs pages' remaining old-form examples, spec and backend-spec snippets, README, TOUR | additive | |
| P8a | Remove the old spellings: `.` imports, `@module`/`@Type`/`@Effect`, `rename fn`, type-named functions and their intrinsic keys, `by @mod`; delete the transitional code and the old docs and spec text | one cut, everything already migrated | **Hard stop 3** before P8b |
| P8b | Uniqueness: two functions with one module, namespace and base name are an error; rewrite the overload tests | green after rewrite | |
| P9 | Tooling to finish: LSP completion/hover/rename/organize-imports on `/` and namespaces, dump spelling | | |
| P10 | Retire: COMPLETED.md consolidation, ROADMAP.md, backend specs; delete NAMING.md, NAMING_PLAN.md and the naming tools | | **Hard stop 4** |

**Docs land with the code.** AGENTS.md has syntax, checker, tests, spec and docs land together, and a label in code absent from a spec is a bug. So P2, P3, P4, P6a and P6b each land their own `docs/language/` text and LANGUAGE_SPEC.md rules, cut from the P0 draft, with the old text left in place and marked `<!-- removed by naming P8a -->` (spec: "removed by naming P8a"); P8a deletes the marked text. Each package also adds its COMPLETED.md decision-log entry. P0 itself is the user's review of the whole draft before any code.

**Hard stops.** Stop 1 after P0 and P1 (the questions below answered, docs and std table approved). Stop 2 after P5 (the user sees the codemod's diff on std and five other samples). Stop 3 before P8b: the user sees how many overload tests the uniqueness rule breaks (measured by P8a's last step) and a sample of their rewrite. Stop 4 at retirement. Any language question found mid-package stops that package (AGENTS.md rule 6).

### Questions the user must answer before code

Every question of NAMING.md, in order. Nine need an answer (Q-A to Q-I below); the rest are decided or not needed.

| Q | Status |
|---|---|
| Q1 | **Decided (user, 2026-12-17): D.** |
| Q2 | Settled by D: the author-written qualifier is D's namespace. |
| Q3 | Settled by D (rule 5, one filter by trailing segments) and decision 1 (imports are written in full, with `/`). |
| Q4 | Settled by D: `@Type` and `@Effect` become `Type.name` and `Effect.name`. |
| Q5 | Decided (decision 1): `/` for modules, `.` within a module. |
| Q6 | Not needed: a lowercase head with `.` is always a value (decision 1). |
| Q7 | Not needed for this build. Recommendation stays (b): `.Tag` is not extended to tags. |
| Q8 | Not needed: uniqueness replaces the signature selector. |
| Q9 | Settled by D: a slot identity is a full name, `Heap<Person>(Person.cmp)`. |
| Q10 | A checker defect against the documented [fn-overload-ambiguous] (G5), but fixing it changes what existing programs mean, so it is put to you as N2 of **Q-I**. Built in P2 once you approve (an ambiguity becomes an error naming the full names of the candidates). |
| Q11 | Decided (decision 3): `by auto/` is the module, `by auto` the function. Not part of Q-D. |
| Q12 | **Needed before P9** (question Q-E below). |
| Q13 | Settled by decision 1 (no backticks, no two pools). Its part 2, the uppercase qualifier after a receiver dot, is **needed before P0** (Q-B). Parts 3 and 4 are moot. |
| Q14 | Decided (decision 4): types are namespaces (option (a)), plus explicit capitalized namespaces. The std choices it implies are in Q-G. |
| Q15, Q16 | Settled by decisions 4 and 5: no type-named functions, so nothing to overload or qualify. |
| Q17 | Settled by decision 1 for the module, type and effect forms and by decision 3 for `by`. The rest is **needed before P0** (Q-D): `rename fn`. |
| Q18 | Settled in effect by decision 8 (a bare or dot call ranks across namespaces). Recommendation (a), as today; confirm in bulk (Q-C). |
| Q19 | **Needed before P0** (Q-C): when a bare name reaches a namespaced function. |
| Q20 | **Needed before P0** (Q-A): block or dotted head; NAMING.md's own text recommends the block, decision 4 writes the dotted head. |
| Q21 | Decided (decision 1): `/`. |
| Q22 to Q24 | Decided (decisions 5 to 7). |
| Q25 | Settled in the P0 draft: the lexical rule is written out in section 4 below for the user to read. Not a separate question. |
| Q26, Q27 | Decided (decision 8, Q26, Q27). Q27's one open check is **verified** (section 3). |

**Q-A (Q20). How is a function declared in a namespace?** Decision 4's snippets already write a dotted head. NAMING.md section 4.4 and the spec ([name-dot], 2026-10-31) say a declaration's name is one segment and a namespace is a block.
- (a) Block only: `namespace List { fn get(...) }`.
- (b) Dotted head for functions, as sugar for the block: `fn List.get(...)`, `fn Idx.get(...)`, `fn IntBuffer.Idx.get(...)`. Types and qualifiers keep the block.
- (c) Both for everything.

Today (a): 
```salvo
namespace Idx {
    fn get(list: List<T>, index: Idx(list) Int) [] -> T in list { ... }
}
```
Proposal (b): `fn Idx.get(list: List<T>, index: Idx(list) Int) [] -> T in list { ... }`. **Recommendation: (b).** It is what decision 4 and 8 already show, it keeps std's 187 declarations one line each, and the reversal is one rule ([name-dot]) for functions only. Costs: P4 parser work; a block remains for namespaces that hold types.

**Q-B (Q13 part 2). May an uppercase qualifier follow a receiver dot?** After `h.` today the form is `h.close@Net()`.
- (a) Yes: `h.Net.close()` means `Net.close(h)`; `xs.List.get(i)` means `List.get(xs, i)`.
- (b) No: write `Net.close(h)`.

**Recommendation: (a).** Without it, retiring `close@Net` loses the dot form for effects. It is the one place a `.` after a value does not name a member, so say so in the docs. Verified for the parser: it already builds `Field(Field(h, Net), close)` (NAMING.md section 5.3).

**Q-C (Q19, Q18). When does a bare name reach a namespaced function?** Today never (G8, **run** again today: `get2(xs, i)` is "no function named `get2` is in scope" for a function of `namespace Idx`).
- (a) Whenever the function is in scope under its full name (declared in this module, or imported with its module, namespace or name). Then `xs.get(i)` ranks `List.get` and `Idx.get` as decision 8 needs. `import shop/Person` brings `cmp` as a bare candidate too. An import of a base name (`import std.heap.peek`, where `peek` now lives in a namespace of `std.heap`) reaches every namespaced function of that module with that base name, and each is a bare candidate; this keeps the existing imports of moved functions working with no caller edited.
- (b) Only after an explicit import of the function by name (`import shop/Person.cmp`); a namespace or module import brings the qualified spelling only.

**Recommendation: (a).** Decision 8 says `xs.get(i)` ranks across `List.get` and `Idx.get` in std without any import in user code, which (b) cannot give. It reverses Modules.md's sentence that a whole-namespace import does not add bare names, for functions only. Types and tags still need `X.Thing`.

**Q-D (Q17 rest). Is `rename fn` removed?** (`by auto/` is already decided by decision 3.) `rename fn min_opt = min(set: SortedSet<T>)` (49 uses in `.sv` files, 32 in Rust-embedded test sources) exists to take one overload out of a shared name. With uniqueness the plain function simply gets its own name or namespace.

  ```salvo
  // today (lib/std/core/sorted.sv:457, :474): take the plain overload out of `min` so the refined one can call it
  rename fn min_opt = min<T>(set: SortedSet<T>)
  export fn min<T !canbe Mut>(set: NonEmpty SortedSet<T>) [] -> T => set { return min_opt(set) ?: unreachable!() }

  // after (a), written with Q-A (b)'s dotted head (a namespace block if Q-A is (a)):
  // the two have different full names (decision 8), so the refined one names the plain one
  export platform fn SortedSet.min<T !canbe Mut>(set: SortedSet<T>) [] -> T? => set
  export fn NonEmpty.min<T !canbe Mut>(set: NonEmpty SortedSet<T>) [] -> T => set {
      return SortedSet.min(set) ?: unreachable!()
  }
  ```
- (a) Remove it. (b) Keep it.

**Recommendation: (a)**, one spelling per concept. If (b), P8a keeps its parser and checker code and P7b and P8b shrink.

**Q-E (Q12). How do dumps spell a module path and a full name?** Today `tag(Int)@main`, `show@app.svc`, `to_str(Int)@std.core.basic`.
- (a) Keep `.` in module paths (dumps are for reading).
- (b) Module paths with `/`, as the source spells them, and namespaced functions by full name: `to_str(Int)@std/core/basic`, `List.get(List<Int>, Int)@std/core/list`.

**Recommendation: (b).** After this build `@module` is no longer source syntax, so a dump line cannot be mistaken for source, and one spelling of a module path is easier to read. Cost: 56 insta snapshots and the dump tests change in P9. If (a), P9 shrinks and the snapshots stay.

**Q-F. May the build run with old and new spellings accepted together for about ten commits? (A build method, not a language choice.)** AGENTS.md forbids dual-accepting grammars; **a yes is your exception to that rule, for the build only, ended by P8a**. Concretely, from P3 to P7 the compiler accepts both of these at once, and every line below means the same thing:

```salvo
import std.json            import std/json
size@core.list(xs)         core/list/size(xs)      // after P6a also List.size(xs)
let a = List(1, 2)         let a = List.new(1, 2)
```

P8a then deletes the left column's grammar and every transitional accept (section 9 lists each, and the package that removes it). The alternative is one flag-day commit: no transitional code, but one unreviewable diff of about 1,000 files (4,000 changed lines of std, 20,000 of tests, section 5) and no green point inside it. **Recommendation: yes, additive.** Four steps are not additive even then, N1 to N4 of section 9. They are language behaviour changes, not build method, so they are put to you separately as Q-I.

**Q-G. Std and API shape, answered in bulk after P1's table.** The table (generated, one row per function) lists each function's proposed full name. What the user approves are the classes, with counts from NAMING.md section 2.6 (plus or minus two; P1 recounts):

1. 187 same-module overloads get a namespace; 148 are named after the first parameter's type (about 45 namespaces: `Int` 27, `List` 21, `Long` 21, `Str` 16, `Double` 14, `Float` 12, `TestConfig` 10, `SortedSet` 9, `SortedMap` 9, ...). Example: `fn tag(v: Int)` and `fn tag(v: Str)` in one module become `fn Int.tag(v: Int)` and `fn Str.tag(v: Str)`; `tag(7)` and `tag("x")` still work bare.
2. 43 clash even after that, and need a claim namespace (decision 8: `get`, `first`, `swap`, `min`, `max`, `first_key`, `last_key`, `char_at`, `peek`, `pop`, `heapify`, `replace`, `gen`: `Idx.get`, `NonEmpty.first`, nested under the type where a module has several receivers) or a rename. The five `from_str` overloads (`Str?`, `Int?`, `Long?`, `Double?`, `Bool?`) become `Int.from_str`, `Long.from_str`, ... ; `arg_or` and `arg_or_manifest` (five each in `std.test`) likewise; `range` (three arities on `Int`) needs one rename or two names. Today `let n = from_str("1")` with no annotation is refused anyway; with `Int.from_str("1")` it works.
3. 21 tuple families (`eq`, `cmp`, `hash`, `to_str` over 2- to 5-tuples; four `gen`), 9 on a bare `T`, 9 with no parameter: a human picks each. Proposal for tuples: namespaces `Tuple2` to `Tuple5` (`Tuple3.eq`).
4. The `rename fn` aliases in `core/sorted.sv` (lines 457 to 460) disappear if Q-D is (a): the plain `min` and `max` move to `SortedSet`, the plain `first_key` and `last_key` to `SortedMap`, and the refined ones to `NonEmpty.min`, `NonEmpty.max`, `NonEmpty.first_key`, `NonEmpty.last_key` (no base name is shared by both receivers, so no nesting). P6a adds the namespaced declarations and keeps the four `rename fn` lines resolving over them (the selector's parameter list still matches `SortedSet.min`); P6b deletes the aliases and rewrites the refined bodies to call `SortedSet.min` etc.
5. Different instances of one generic union (`Result<Int, Str>` against `Result<Bool, Str>`) can no longer be overloaded in one namespace (NAMING.md section 6.7, narrows the fifty-seventh batch's Q87 (a)). std has none today (**spec**, P1 confirms).
6. Constructors, decisions 5 and 6: `List`, `Map`, `Set`, `SortedSet`, `SortedMap` each get `new`, `empty`, `mut`; `Str.mut()`; `Heap.new` and `Heap.empty` (decision 7). Test data's provenance type-functions become `Good.new(t)`. `List.mut_empty` of decision 4's snippet is dropped (decision 5 supersedes it).

**Recommendation:** approve the classes; the user reviews the rows of classes 2 and 3 only.

**Q-H. Effect members that overload inside one effect.** `Streams` declares `fn read_to(s: InStream, buf: Mut Bytes, max: Int)`, `fn read_to(s: InStream, buf: Mut Str)` and `position` for both `InStream` and `OutStream` (`lib/std/stream.sv` 289 to 314), and the handlers that mirror them. Uniqueness forbids one effect holding two members of one name, and an effect body is not a namespace.
- (a) Rename the members: `read_to_bytes`, `read_to_str`, `in_position`, `out_position`; callers change (`h.position()` becomes `h.in_position()`).
- (b) Let an effect hold namespaces, so `Streams.InStream.position(s)` and `Streams.OutStream.position(s)` exist. This changes effect declarations (a language-surface change) and is not planned.

**Recommendation: (a).** Few callers (P1 counts them); P6b does it with its callers.

**Q-I. Four behaviour changes to programs that compile today (N1 to N4).** Each changes what an existing program means, so each is your decision. P2's entry gate is your answer to N1 to N3, and P4's entry gate is your answer to N4. Decision 2's change, a tight `a/b` reading as a module path instead of a division (none found in `.sv` files), is already yours and is built in P3.

- **N1. Bare reach (follows from Q-C (a)).** Namespaced functions become candidates for their base name, for a bare call, a dot call, an implicit, a by-name value, an `@module` selector (`size@core.list(xs)` finds `List.size`) and an import of a base name (`import m.eq` imports a flat `eq<T>` and `Int.eq` together, so an importer's `eq(1, 2)` that bound the generic before now binds `Int.eq`).
  ```salvo
  namespace Person { fn cmp(a: Person, b: Person) -> Int { ... } }
  fn cmp(a: Int, b: Int) -> Int { ... }
  let f = cmp        // today: the Int one, the only candidate. Proposal: ambiguous, an error naming cmp and Person.cmp
  ```
  Options: (a) accept; (b) keep the old behaviour, which is Q-C (b). **Recommendation: (a).** Only test data has such programs; none is in `lib/`.
- **N2. An ambiguity is an error (G5).** When two overloads are equally good for a free type variable, today the checker silently takes one; [fn-overload-ambiguous] already says it is an error.
  ```salvo
  fn tag(v: Int) -> Str { ... }
  fn tag(v: Str) -> Str { ... }
  apply_any(tag)     // today: one is picked silently. Proposal: error naming both, "write Int.tag or annotate"
  ```
  Options: (a) error; (b) keep the pick and document which one wins. **Recommendation: (a).** It is the documented rule, and bare reach (N1) would otherwise make the silent pick hit far more programs.
- **N3. A qualifier body and a namespace of one name are one namespace.**
  ```salvo
  qualifier Idx { fn half(n: Int) -> Int { ... } }
  namespace Idx { fn half(n: Int) -> Int { ... } }
  Idx.half(4)        // today: the qualifier body's wins, the other is shadowed without a word. Proposal: declaration error
  ```
  Options: (a) one namespace for uniqueness, a same-named member pair is an error; (b) two namespaces, the body shadows as today. **Recommendation: (a).** It is what uniqueness (D) means for a name, and (b) leaves a silent shadow. V15 checks today's behaviour first; if it differs from the example, the question comes back to you.
- **N4. A bare `refn` target matches namespaced functions too.**
  ```salvo
  refn replace(...)  // today: matches only the top-level function replace. Proposal: also Deque.replace and Idx.replace (module suffix, then any namespace, then base name)
  ```
  Options: (a) match them, as every other name lookup does; (b) a bare target matches only top-level functions, and a namespaced one is written `refn Deque.replace(...)`. **Recommendation: (a)**, for one rule for every name. P4 lists std's `refn`s whose set grows.

### Answers (user, 2026-12-17)

Recorded in NAMING.md section 1a, decision 9. Q-A, Q-C, Q-D, Q-F, Q-G, Q-H and N2 to N4: as recommended. **Q-B changed:** a qualified function after a receiver dot is parenthesized, `h.(Net.close)()` (not `h.Net.close()`); this needs a parser change (P3): inside `.( … )` an uppercase head or a module path followed by an argument list is the qualified call, beside the field-tuple sugar `p.(a, b)`. **Q-E changed:** dumps print full names with module paths, `std/core/basic/Int.to_str`, no parameter list once P8b has made names unique (P9). **N1 accepted with a new form:** a leading `/` names the current module's top level (`/cmp`, `/Person.cmp`), lexed by the same spacing rule as decision 2 (P3), resolved like any full name (P2's candidate filter), documented in P0.

### Standing assumptions

D, decisions 1 to 8 and Q22 to Q27 are as NAMING.md section 1a states them. Language-surface questions that come up during a package are not decided by it (AGENTS.md).

## 1. Starting state and preconditions

- Main is 6783e65fe, equal to origin/main. Never push.
- Uncommitted and untracked paths the build never touches: `demo/` (the deleted `demo/demo.sv` and the untracked `demo/build`, `demo/json.sv`, `demo/json.test.sv`, `demo/salvo.lock`), `.vscode/`, `SLICES.md`, `DATA_STACKS.md`, `PROJ_TODO.md`, `tmp-clean.log`, `UNION_VS_ENUM.md`, `ERROR_TRACES.md`. Every package stages explicit paths.
- NAMING.md belongs to the orchestrator; the stale spots of its sections 1, 2.2, 4.4, 5, 6, 7 and 8 were corrected before this plan went to review (superseded backtick text is marked, not rewritten).
- P0's draft lives on a local branch `wip/naming-docs`, because `docs/language/` examples are checked by tests (`salvo docs --check`, the parser corpus), so a docs page ahead of the compiler would break the suite. The draft is cut into pieces that each land with the package that makes them true (section 7, "Docs land with the code"). P1's script and table ride on the same branch and are committed with P2; no commit holds docs or a table alone.
- `cargo build -j 4`, nextest `--build-jobs 4 --test-threads 4`, one heavy command at a time. A cargo build of the current tree took 10 s incremental today (**run**).
- Measured costs of this planning: reading and verification took about 45 minutes; no suite was run.

## 2. Code map (verified by grep today)

Line numbers drift; function names are the anchor.

**Lexer and parser** (`crates/salvo-syntax/src/`)
- `lexer.rs:648` `/` is `TokenKind::Slash`, `lexer.rs:651` `@` is `TokenKind::At`, `lexer.rs:609` `SlashEq`. `parser.rs:609` `touches_prev` is the touching test ([syntax-space]); `parser.rs:7788` `infix_bp` and `:7839` give `/` its division precedence; `:6569` is the comptime-expression division.
- `parser.rs:1588` `parse_import`; `:1143` `parse_namespace`; `:2380` `parse_by` (`@` at 2388, 2401); `:2690` `parse_rename`; `:2730` `parse_refn` (`@` at 2735); `:3397` `parse_fn_rest` (type-named heads at 3380 to 3423, `@` at 3417 for `fn cmp@Person`); `:4586` and `:4591` the type-name parsers for type-named fns and calls; `:5356` `parse_type_ref_opts` (`@` after a type name at 5401, the `errors/Cancelled` spelling of today's `Cancelled@errors`); `:8368` `parse_postfix_from` (the selector `@` at 8424, where every following `.name` is read as a module path); `:9024` `parse_comptime_call` (`@` at 9034); `:9088` `parse_primary` (type-named call at 9546); `:9677` `payload_follows` and `:9683` the capitalized run before `(` or `<`; `:10236` `parse_replyto` (`@` at 10247); `:10619` `type_fn_key` (the `Mut_List` key).
- `ast.rs:1391` the type-named marker on `FnDecl`; `desugar.rs:1742` `flatten_namespaces` (a block member becomes the flat name `X.Thing`; the dotted head of P4 flattens to the same name); `print.rs:260` `binary_symbol`, `:281` `binary_level`, `:1573` and `:1660` import printing, `:1699` namespace printing; `salvo-cli/src/fmt.rs`.

**Resolve** (`crates/salvo-core/src/resolve.rs`): `:91` `Scope::fns` (a map from the flat name to `FnEntry` lists); `:999` the duplicate-overload check ([fn-overload-duplicate]), where uniqueness lands in P8b; `:1282` and `:2107` refn matching ([qual-refn-match]); `:2065` `resolve_import` (module path split, `trailing_upper` handling; `import shop.NonEmpty.first2` fails today with "no module matching `shop.NonEmpty` declares `first2`", **run**).

**Checker** (`crates/salvo-core/src/check.rs`, 62,314 lines; `check/over.rs`)
- Candidates: `:12641` `overloads_of` (15 call sites) and `:12688` `has_callable` (both keyed by one flat name; this is where D's rule 5 and 6 plug in), `:10986` `implicit_candidates`, `:11730` `resolve_implicit_fn_in`, `:11795` `select_fn_value`, `:30192` `written_declaration` (a function stored in a type), `:48478` `most_specific_arm`, ranking types at `:223` and `:238`.
- Calls: `:52508` `check_call`; the namespaced-call path at `:52543` (a `Field` chain of uppercase segments, flat key tried with `has_callable`); `:60614` `namespace_path_of`; `:51907` `check_dot_call` (member call first, then the uniform call, [fn-member-call] [fn-uniform]); `:55964` `resolve_named_call`; `:34948` `check_qual_member_call` (a function in a qualifier's body, called `Even.half(n)` style; reached from `check_call` at `:52538` before any namespace lookup, and kept in the qualifier's own `decl.fns`, not in the flat function table); the value path that refuses `Idx.get2` (G3) is the identifier-as-value path that reports "`Idx` is a qualifier, not a value" and "`Pt` is a struct type, not a value" (**run**, both messages today).
- Selectors: `:349` and `:5548` the `@module` selectors, `:942` the module-suffix resolution ([mod-suffix]), `:12186` `cmp@Person` as a value, `:12198` and `:12783` suffix ambiguity.
- Retiring: `:35430` `check_type_named_fn`, `:14449` its caller; `:228`, `:5585`, `:7590`, `:8322` `rename fn`.
- `naming.rs:219` `suffix_at` is the emitted-name suffix per overload ([fn-emit-name]).

**Backends**: `salvo-backend-rust/src/intrinsics.rs` and `salvo-backend-kotlin/src/intrinsics.rs` (419 and 340 lines) choose a lowering by `(name, receiver)` and by the type-named key (`("Mut_List", _)` at rust `:289`, kotlin `:199`); the key is `(name, recv)` with `recv` the first parameter's base type (`"[]"` for a list) and `None` for a nullary function, so `List.mut`, `Map.mut`, `Str.mut`, `List.empty` and `Set.empty` would all collide on `("mut" | "empty", None)`. P6a puts the namespace into the key (below). Namespaced functions are flattened by concatenation on Rust (`Listempty`, **run** today) and by underscores on Kotlin (`Str_mut`, **run**); the collision ban of [name-dot] covers the concatenated spelling. 300 `intrinsic fn` and `platform fn` declarations in `lib/std` are keyed this way. Host files and ABI: `lib/platform/std/**`. The generated `*.sv.rs`/`*.sv.kt` are regenerated (test `the_checked_in_host_project_is_current`); the hand-written `lib/platform/std/core/{list,map,deque,sorted,set,string,buffer,bytes,console}.{rs,kt}` (18 files; the `.kt` ones hold 20, 32, 14, 38, 27, 30, 14, 16 and 3 `fun`s in the order list, map, deque, sorted, set, string, buffer, bytes, console) define each platform function under its emitted name (`get` in `list.rs:24`, `get` in `list.kt:15`, `size` in `list.kt:21`, `get` in `bytes.kt:28`), so every platform fn moved into a namespace (`List.get` is emitted `List_get` on both backends once P6a switches Rust to `_`) needs its host function renamed by hand. `core/list.sv:303` `get` is one (list, map, deque, sorted and bytes hold 83 `platform fn`s between them).

**LSP**: `salvo-cli/src/lsp.rs` `:996` `hover`, `:2246` `prepare_rename`, `:2271` `rename`, `:2363` `completion`, `:3211` `import_completions`, `:3503` `namespace_path_before`, `:3539` `enclosing_namespace`, `:3608` `namespace_member_items`, `:3691` `leading_dot_items`, `:3872` `import_insert_position`, `:3918` `resolve_rename_target`, `:4347` `import_target`, `:4387` `import_fn_ref`; `lsp/rename.rs`; `lsp/actions.rs` (organize imports, quickfixes).

**Docs and editor**: `salvo-cli/src/site.rs` (`anchor`, `:153`: `#<kind>-<name>`; one entry per overload under one heading, `:108`) and `salvo-cli/src/docs.rs` (hover text; links from `docs/language/`); `vscode/syntaxes/salvo.tmLanguage.json` and `vscode/src/extension.ts`; the `.vsix` is a build product (not edited).

**Tests**: check data `crates/salvo-core/tests/check/<area>/*.sv` (409 files; `names/`, `overloads/`, `over/`, `module_imports/`, `implicits/`, `qualifiers/`, `refinements/` are the touched areas), run data `crates/salvo-cli/tests/run/<area>/*.sv` (1,264 `//---` cases), parser corpus `crates/salvo-syntax/tests/corpus/` (17 `.sv` and snapshots), 56 `.snap` files, CLI tests, Rust-embedded sources.

## 3. Verification results (task 1)

Scratch programs in `tmp/nm1` (emptied at the end), analyzed with `target/debug/salvo analyze`. Built tree is main at 6783e65fe.

| # | Question | Result |
|---|---|---|
| V1 | May `namespace Idx { ... }` be declared where the qualifier `Idx` is visible (std's `Idx`, always visible)? | **run: yes.** The declaration is accepted, and inside it `Idx(xs) Int` still reads as the qualifier. |
| V2 | Same for `namespace NonEmpty`, and for a namespace beside a qualifier declared in the same module (`qualifier Even` with `namespace Even`)? | **run: yes**, both. |
| V3 | Do calls into them resolve? | **run: yes.** `Idx.get2(xs, i)`, `NonEmpty.first2(ne)`, `Even.half(n)`, `List.new(1, 2)`, `List.empty()`, `List.mut(1)` all resolve, and `new`, `mut`, `empty` are not reserved words. |
| V4 | Across modules: `export namespace Idx` in `shop`, `import shop.Idx`, used beside the std qualifier `Idx` in a type position? | **run: yes**, in the same function (`i: Idx(xs) Int` and `Idx.get2(xs, i)`). Without the import, `NonEmpty.first2` is "`NonEmpty` is a qualifier, not a value". |
| V5 | Two modules each exporting `namespace Str` with different functions, both imported into one file? | **run: both resolve** (`Str.shout` and `Str.whisper`); no clash is reported between imported namespaces of one name. A same-name namespace declared twice in one module is a collision by [mod-namespace] (**spec**). |
| V6 | Nested claim and type namespaces, both orders: `Pt.Idx.get` (type outside) and `Idx.Pt2.get` (claim outside), beside `struct Pt`? | **run: both declare and call.** Q27's "either may nest in the other" holds today for calls. |
| V7 | Generic namespaced constructors: `List.empty<Int>()`, `List.mut<Int>()`, `let c: Mut List<Int> = List.mut()`, `List.mut(1, 2)`, `Str.mut()`? | **run: all accepted** (NAMING.md section 8 listed these as not tried). Rust emits `Listempty` and Kotlin `Str_mut`. |
| V8 | A namespaced function as a value (`let f = Idx.get2`, `let h = Pt.make`)? | **run: refused** (G3), with the qualifier or struct-type message above. P2 changes it. |
| V9 | A bare name reaching a namespaced function (`get2(xs, i)`)? | **run: refused** (G8). P2 changes it. |
| V10 | Import of a namespace member by name: `import shop.NonEmpty.first2`? | **run: refused**, "no module matching `shop.NonEmpty` declares `first2`". Decision 1 writes `import shop/Person.cmp`, so P4 must build it. |
| V11 | Does `salvo fmt` already put spaces around every binary operator (decision 2)? | **run: yes.** `a*b+a/b-a%b` and `a**2` print as `a * b + a / b - a % b` and `a ** 2`. That half of decision 2 is already built. |
| V12 | Is a tight `a/b` used as a division in the repository's `.sv` files? | **run (grep, comments and strings excluded): none** in `lib/`, `examples/`, `modules/` or `crates/`. Rust-embedded sources not scanned; P3's first step greps them. |
| V13 | `Fs.close(h)` and `h.Net.close()` resolve? | **unverified**: no use exists in the repository and I did not build an effect scratch. P2's first step settles it; it is the entry gate of the effect part. |
| V14 | Does the emitted name stay unique for `List.get` beside `Idx.get`? | **spec**: [fn-emit-name] suffixes by parameter types, and `List.get`/`Idx.get` flatten to different strings (`List_get`, `Idx_get`). Not run (needs both declared). P2 adds the run test. |
| V15 | Whether a `qualifier Idx` body (which declares `qualifies` and the `refn`s) and `namespace Idx` of one module merge or collide. | **unverified.** V2 shows the pair accepted for a body with only `qualifies`; `export qualifier Idx` in std holds `refn`s, and `Idx.get` beside them is not run. The checker keeps a qualifier body's fns apart from namespace functions and tries the body first (`check.rs:52538`), so a same-named pair would be silently shadowed today. P2's first step runs it; the rule P2 and P8b build is in section 7 (P2). |
| V16 | NAMING.md section 8's other not-verified items: leading-path import matching, `import ... as` for one overload, Koka/Roc/Lean details | not needed by any package (no design depends on them). |

## 4. The lexical rule (for the user to read; the P0 draft states it in the docs)

1. A **qualified name** is a lowercase identifier, then `/`, then an identifier, with no spaces anywhere in the run: `a/b`, `std/core/seq/map`, `shop/Person.cmp`, `errors/Cancelled`. After the last `/`, the usual `.` continues inside the module: `shop/Person.cmp`, `shop/Json.Str`. Division is `a / b`; the lexer reads `a/b` as one name only when both neighbours are identifiers.
2. `total/count` is therefore a name, not a division, and name resolution reports "no module `total`" (decision 2). `x/2` and `(a)/b` stay divisions (a digit or a bracket is not an identifier); `salvo fmt` prints every division with spaces anyway.
3. A **trailing `/`** names a module on its own: `by auto/`, and an import of a whole module may be written either way (`import std/json`). The `/` counts as trailing when no identifier touches it on the right.
4. After a receiver dot, a qualified module name is allowed: `xs.core/list/size()` (decision 1); a lowercase head written with `.` is always a value.
5. `@` keeps `k@self`, `self@Face` and `name@[site]`, nothing else.

## 5. The sweep, counted

Grep counts today, lines matching (not occurrences); comments and doc examples included. "Rs" is Rust test sources with Salvo inside strings.

| What | `lib/` | `examples/` | `modules/` | `crates/**/*.sv` | Rust-embedded | `docs/language` | specs | other docs |
|---|---|---|---|---|---|---|---|---|
| `.sv` files / lines | 73 / 26,932 | 12 / 3,186 | 26 / 9,547 | 960 / 144,927 | n/a | 0 | n/a | n/a |
| `List(`, `Mut List(`, `Map(`, `Set(`, `SortedSet(`, `SortedMap(` calls | 528 | 45 | 27 | 2,388 | 278 | 147 | LANGUAGE_SPEC 111, rust spec 8 | COMPLETED 188, ROADMAP 53, TOUR 1 |
| `Mut Str(` | 34 | 3 | 0 | 101 | 24 | 10 | 5 | COMPLETED 7 |
| `import` lines | 64 | 14 | 58 | 597 | 42 | 51 | | |
| lowercase `@` selectors (`size@list`, `@[site`, `k@self` included) | 107 | 0 | 0 | 307 | 253 | 180 | LANGUAGE_SPEC 103 | |
| `name@Upper` selectors | 10 | | | 99 | 112 | 36 | | |
| `rename fn` | 49 in all `.sv` | | | | 32 | | | |

`@[site` and `k@self` stay and are included in the `@` rows, so the rewrite count is lower; the codemod separates them by AST, not by regex. Std: 13 type-named heads, 86 overload sets with 273 functions in 21 modules (a script run today over all `.sv` files: `lib/` 88 sets and 278 functions in 23 files; `examples/` 3 sets, `modules/` 3 sets). The same script over `crates/` reports 1,516 sets and 5,463 functions in 542 files; **that figure over-counts** because a check-data file holds many `//---` cases that may reuse one function name, so P8a measures the real number by implementing the diagnostic first. Rust-embedded sources: `crates/**/*.rs` lines matching a type-named call 278, `@` selector 253 (lowercase) and 112 (uppercase), imports 42.

**Order of the codemod and the std edit.** A checker-assisted rewrite needs the std that existed when the callers were checked, because the checker's call table says which overload a call chose. So the codemod always runs against the tree before the declarations it renames change: it computes every edit (declarations and callers) first, then applies them together in one commit (P6b), or, for P6a, runs after P6a only for spellings that P6a left valid. It reports, and does not rewrite, a file that does not check: such a file (check data with deliberate errors, a Rust-embedded fragment that is not a whole program) gets no call-table renames, so P6b's gate includes a hand-fix step over the report (P6b).

The sweeps by tool: the codemod (P5) handles imports, `@` forms, type-named calls and declarations from the parsed tree. It cannot see which overload a call resolved to, so base-name renames of std functions (the unavoidable part of class 2 of Q-G) use the checker's call table (`Checked`), through a small example binary linked against `salvo-core`. Rust-embedded sources are rewritten inside raw-string literals found by a Rust tokenizer pass, and each rewritten string must re-parse.

## 6. Traceability

| Decision or recommendation | Built by |
|---|---|
| D1 `/` between modules, `.` within a module; imports use the same spelling | P3 (lexer, parser, resolve), P4 (namespace-member import), P7 sweeps, P8a removes the `.` spelling |
| D1 a lowercase head with `.` is always a value; `@` keeps `k@self`, `self@Face`, `name@[site]` | P3 (the new reading), P8a (old `@` forms removed) |
| D2 spacing decides `/`; `total/count` is an error | P3. `salvo fmt` spaces already **built** (V11); P3 adds a test pinning it |
| D3 trailing `/` | P3 (`by auto/`), P0 docs |
| D4 type-named functions retired; constructors in the type's namespace | P6a (constructors added beside the old heads), P7 (call sites), P8a (removal, [fn-type-named] and the capitalized callee of [name-casing], the old intrinsic key) |
| D5 Q22: `new`, `empty`, `mut` per collection, `Str.mut()` | P6a |
| D6 Q23: provenance qualifiers get `Good.new(t)` | P6a (std has none), P7b (test data) |
| D7 Q24: no general rule; `Heap.new`, `Heap.empty` | P6a |
| D8 claim-refined overloads in the claim's namespace; bare `xs.get(i)` ranks across | P2 (reach), P4 (nested and dotted heads), P6a (std) |
| Q26 refinements one-to-many; a namespace in a refn target narrows; no uniqueness for refns; exact duplicates a lint error | P4 (target namespace), P8b (the lint) |
| Q27 either namespace nests in the other | **Already built** (V6); P2 adds a check case |
| Q1 = D: no overloading on a full name | P8b (the diagnostic), P6a and P6b (std brought into line), P2 (bare reach) |
| Q-A recommendation (dotted head for functions) | P4 |
| Q-B recommendation (`h.Net.close()`) | no parser change (the `Field` tree already parses `h.Net.close()`), P2 (resolution) |
| Q-C recommendation (bare reach whenever in scope; an import of a base name reaches the namespaced functions of that name) | P2 |
| Q-I N1 to N4 (behaviour changes) | N1, N2, N3: P2; N4: P4. Each needs your answer first (entry gates) |
| Q-D recommendation (remove `rename fn`, `by auto/`) | P3 (`by auto/`), P8a (removal) |
| Q-E recommendation (dump with `/` and full names) | P9 (dump respelling and snapshots) |
| Q-F additive staging | the package order itself; transitional list section 9 |
| Q-G std classes | P1 (table), P6a (classes 1, 2 but renames, 3 by namespace, 6), P6b (renames, class 4) |
| Q-H effect member renames | P6b |
| Docs and spec rules for each feature | the package that builds it (P2, P3, P4, P6a, P6b); old text deleted in P8a; no docs-only commit |
| Q3 uniform suffix rule | P2 for functions (one filter: module suffix, then any namespace, then base name, shared by calls, values, implicits, `by`, `@module` selectors, and imports of a base name); P4 for `refn` targets (matching at `resolve.rs` ~1282 and ~2107) |
| Q4, Q9, Q11 settled by D and decision 3 | P2, P3 |
| Q7 `.Tag` not extended | out of scope |
| Q8 signature selector | out of scope (not needed under D) |
| Q10 G5 silent pick | P2 (fixed: an ambiguity error, [fn-overload-ambiguous]), after Q-I N2 |
| Q13 backticks, Q5, Q6, Q21 | out of scope (decision 1 removed them) |
| G1, G2, G3, G4, G5, G8 closed | P2 (G1, G3, G5, G8), P6a (G2: `Int.from_str`), P3 (G4: `main/tag` is a module name, `main.tag` is a value) |
| Doc links and wiki anchors by full name | P9 |

## 7. Work packages

Every package: entry gate, code, grep checks, acceptance tests named in advance, exit gate. Exit gate for a compiler package is `cargo build -j 4` warning-free, `cargo nextest run --no-fail-fast --build-jobs 4 --test-threads 4` (the warm run, AGENTS.md), `cd lib && ../target/debug/salvo analyze` clean, `python3 tools/check-doc-examples.py --code-unchanged` where docs change, `salvo docs --check`. Not byte-identical output. Each package keeps `notes/<package>.md` (gitignored), logs with `tools/timelog.sh`, stages explicit paths, and lands **with its own commit** the docs pages, LANGUAGE_SPEC.md rules and COMPLETED.md decision-log entry for what it builds (cut from the P0 draft; old text stays, marked `removed by naming P8a`; every label used in code exists in the spec in the same commit).

### P0. Docs and spec draft (hard stop 1)

- **Entry:** this plan approved in outline; Q-A to Q-I answered or defaulted to the recommendations.
- **Writes** (branch `wip/naming-docs`; nothing lands from it until the package that makes it true): a new `docs/language/Names-and-Modules.md` (the model in decisions 1 to 8: full names, namespaces, the lexical rule of section 4, bare reach, claim namespaces, constructors, with an Overview that compares with Rust, Koka, Lean and Roc); changes to `Modules.md` (imports with `/`, the namespace sentence on bare names), `Functions.md` (uniqueness replaces overload rules; type-named functions removed; dotted heads per Q-A), `Collections.md` and `Qualifiers.md` (`List.new`, `Idx.get`), `Implicit-Parameters.md` (`cmp = Person.cmp`), `Effects-and-Handlers.md` (`Fs.close(h)`, Q-H), `Compile-Time-Functions.md` (`by auto/`), `Dumps.md` (Q-E), `Formatting.md` (division spacing), and the README index. LANGUAGE_SPEC.md rule drafts: replace [fn-overload-duplicate], [fn-overload-return], [fn-overload-same-union] by one [fn-unique]; rewrite [mod-suffix], [fn-overload-at], [effect-at], [mod-import], [name-dot], [name-casing] (callee part), [fn-attached], [fn-rename] (removed), [qual-refn-match]; new labels [path-slash] (the lexical rule), [fn-reach] (bare reach), [ns-claim] (claim namespaces), [ctor-names] (`new`, `empty`, `mut`). No rule labels in the docs pages.
- **A cut table** at the top of the draft's notes assigns every page section and rule to the package that lands it: reach, claim namespaces and G5 wording to P2; `[path-slash]`, `by auto/`, formatting to P3; dotted heads, refn targets, imports of members to P4; constructors and `Collections.md` to P6a; Q-H's effect text to P6b; dumps to P9. Decision 4 and decision 5 disagree on `List.mut_empty`; the draft follows decision 5 (no `mut_empty`).
- **Grep checks:** every `@`-form and type-named call in the pages listed is rewritten or deliberately kept; `grep -n 'List(' docs/language` has no constructor left in the draft.
- **Acceptance:** the user reads the draft. No tests (code unchanged on the branch).
- **Exit:** the user's written approval. **Hard stop.**

### P1. Std naming table (with hard stop 1)

- **Entry:** none beyond P0's questions; can run in parallel with P0.
- **Code:** `tools/naming-scan.py` (a line scanner like the one used for NAMING.md section 2.6, but reading the parser's output through `salvo dump --phase resolve` so modifiers and signatures are exact) and its output `NAMING_STD_TABLE.md` at the root: one row per function of `lib/std` that is in a same-module same-base set, plus every type-named function, with its proposed full name, class (Q-G 1 to 6), the reason for any rename, whether it is a `platform fn` or `intrinsic fn` (host file and intrinsic key affected), and for each rename the count of callers in `.sv`, docs and Rust-embedded sources.
- **Commit:** none of its own. The script and table are committed with P2 (no standalone commit of a table or docs).
- **Grep checks:** the table's row count equals the scan's (273 plus or minus two); every `rename fn` of `lib/` is a row.
- **Acceptance:** the table's totals match NAMING.md section 2.6's within two, and the script is deterministic (run twice, diff empty).
- **Exit:** the user approves the classes. **Hard stop 1** covers P0 and P1.

### P2. Checker: namespaced functions are candidates (and G5)

- **Entry:** hard stop 1, **with your answers to Q-C and to Q-I N1 to N3 recorded**; V13 and V15 resolved first (a scratch with an effect, `Fs.close(h)` and `h.Net.close()`; a qualifier body beside a namespace of its name, with a clashing member name). **G5 is fixed in this package** (Q-I N2, once approved), because P2 widens it: bare reach makes every namespaced function a candidate for its base name, so `sort(xs, cmp = cmp)` or `apply_any(tag)` sees many, and today a free `T` with two equally good candidates silently takes one. The fix fulfils the documented [fn-overload-ambiguous] ("no single most specific candidate is an error"); the behaviour change itself is Q-I N2, so it waits for your answer. The error names the candidates by full name and suggests the full name (`Int.tag`) or an annotation. Wording is a diagnostic, not a surface decision; a different shape is a question, raised before P2 starts.
- **Code:** `check.rs` `overloads_of` (15 call sites), `has_callable`, `implicit_candidates`, `check_call`'s namespaced path (:52543), `check_dot_call`, `select_fn_value`, `resolve_implicit_fn_in`, the identifier-as-value path (G3: `Idx.get`, `Pt.make`, `Shapes.area` as values; `Idx` the qualifier or `Pt` the struct must not shadow a namespace path whose last segment is a function); the `@module` selector code (:349, :942, :5548) matches module suffix, then any namespace, then base name (the full name is `std.core.list.List.size`, so `size@list` and `size@core.list` find it, `size@List` does not select a module), so `size@core.list(xs)` still finds `List.size` after P6a moves it (this is what keeps P6a additive); **`resolve_import`** (`resolve.rs:2065`): an import of a base name takes every function of the module with that base name, flat and namespaced alike (a mixed set such as a flat generic `eq<T>` beside `Int.eq` is imported whole, so a call ranks both) (`import std.heap.peek` reaches `Heap.peek`), each becoming a bare candidate and a qualified one, and it is an error only when none exists (this is what keeps P6a's callers unedited: a grep of the `.sv` files for imports whose last segment is one of 24 base names of Q-G classes 1 and 2 finds 9 (`peek` twice, `tag` twice, `eq` twice, `hash`, `heapify`, `first`), among them `crates/salvo-cli/tests/run/types/placed.sv:9` and `crates/salvo-backend-rust/tests/emit/types/placed.sv:87`, both `import std.heap.peek`; P1's table lists the exact set for std, and 91 `.sv` import lines in all end in a lowercase name of std, whole-module imports such as `import std.json` included); the ambiguity message lists full names; effect members as `Fs.close(h)` / `h.Net.close()` per Q-B; `naming.rs` and both backends' flattening verified distinct for `List.get` and `Idx.get` (V14). **Qualifier body against namespace:** the checker tries a qualifier body's functions first (:52538) and keeps them out of the flat table, so a `qualifier Idx { fn half }` and a `namespace Idx { fn half }` in one module are silently shadowed today. The rule built here (Q-I N3, once approved) and used by P8b: they are **one namespace for uniqueness**, key `(module, "Idx", "half")`, and the pair is a declaration error. (If V15 shows another behaviour, stop and ask: it is a language question.)
- **Docs, spec, log (landed here):** the reach, claim-namespace and by-name-value sections of `Names-and-Modules.md` (first cut), `Functions.md` and `Implicit-Parameters.md` text for ambiguity, `Modules.md`'s bare-name sentence; rules [fn-reach], [ns-claim], [fn-overload-ambiguous] (as fixed), [mod-suffix] (module suffix, namespace, base name), [mod-import] (an import of a base name); COMPLETED.md entry. Old sentences marked.
- **Grep checks:** `grep -rn 'overloads_of(' crates/salvo-core/src/check.rs` shows 15 call sites, each classified (bare reach, or not); no new `.contains('.')` string tests on names added (use the namespace structure).
- **Acceptance (named in advance):**
  - check data `crates/salvo-core/tests/check/names/namespace_reach.sv`: a bare call, a dot call and an implicit named `cmp` each reach a function of `namespace Person`; `xs.get(i)` over `List.get` and `Idx.get` ranks by the index argument's claim; and the N1 case, `let f = cmp` with a top-level `cmp` and a `Person.cmp` is an ambiguity error naming both (Q-I N1).
  - `names/ambiguous_by_name.sv` (G5): `namespace Int { fn tag }`, `namespace Str { fn tag }`, `apply_any(tag)` with a free `T` is an error naming `Int.tag` and `Str.tag`; `sort(xs, cmp = cmp)` with two namespaced `cmp` and no deciding type is an error naming both; with a deciding type (`cmp: (Person, Person) -> Int`) it resolves; the former silent pick with two same-module overloads is the same error. Cases that relied on the silent pick are listed in the notes and fixed in the package.
  - `names/namespace_values.sv`: `let f = Idx.get`, `let h = Pt.make`, `sort(xs, cmp = Person.cmp)`, `Heap<Person>(Person.cmp)`; the by-name value of a *unique* full name with no expected type works (closes G1).
  - `names/claim_namespaces.sv`: `namespace Idx` and `namespace NonEmpty` beside the visible qualifiers, nested both ways (V1 to V6 as permanent cases), and the qualifier-body-plus-namespace error (V15).
  - `names/selector_trailing.sv`: `size@m(xs)` finds `size` inside `namespace List` of `m`; negatives: with `a.m` and `b.m` both holding `namespace List { fn size }`, `size@m(xs)` is an ambiguous-suffix error naming both modules, and `size@a.m(xs)` selects one; a module `mm` (a different last segment that merely ends in the same letters) is not matched by `size@m`; `size@List(xs)` does not treat `List` as a module.
  - `module_imports/import_base_name.sv`: `import m.peek` reaches `Heap.peek` of `m` as a bare call and a value; with two namespaced `peek` (`Heap.peek`, `Deque.peek`) both are candidates and a call ranks them; `import m.nothing` is still an error; a module with a flat generic `eq<T>` beside `Int.eq`: `import m.eq` imports both and `eq(1, 2)` binds `Int.eq` (the mixed set, round 3)
  - `names/effect_namespace.sv`: `Fs.close(h)`, `h.Net.close()` (V13).
  - run data `crates/salvo-cli/tests/run/functions/namespaced_reach.sv`: the same programs executed on both backends, output identical.
- **Exit gate:** the suite green; no existing test changed except where G8's old error or G5's silent pick is expected (listed in the notes).

### P3. `/` module paths, additive

- **Entry:** hard stop 1.
- **Code:** `lexer.rs` or `parser.rs` (decide in the package: a lexer token for the run `ident/ident`, using `touches_prev`'s precedent, or a parser rule on `Slash` between touching identifiers; the lexer is preferred so `fmt` and the TextMate grammar see one token) at the sites of section 2: import paths, callee and value names, type positions (`errors/Cancelled`), `by auto/`, `refn` targets, `replyto`, comptime selectors (`to_json@json` becomes `json/to_json`), the receiver form `xs.core/list/size()`. `resolve.rs` resolves a module path by the suffix rule ([mod-suffix]) written with `/`, and reports "no module `total`" for `total/count` (decision 2). Old spellings stay accepted (T1). `salvo fmt` prints the new spellings; a test pins decision 2's spacing (V11). The TextMate grammar highlights a `/` run as a module path; LSP hover and go-to-definition work on a `/` path (completion and rename are P9).
- **Docs, spec, log (landed here):** the module-path section of `Names-and-Modules.md`, `Modules.md` imports, `Compile-Time-Functions.md` (`by auto/`), `Formatting.md` (division spacing); rule [path-slash]; COMPLETED.md entry.
- **Grep checks:** `grep -rn 'TokenKind::Slash' crates/salvo-syntax/src` sites each classified; the Rust-embedded sources and the docs are searched for a tight `a/b` used as division before the lexer change (V12 repeat).
- **Acceptance:** parser corpus `crates/salvo-syntax/tests/corpus/names_slash.sv` plus its insta snapshot (paths in every position of the list above); check data `module_imports/slash_paths.sv` (the new spellings resolve, a suffix is accepted, an ambiguous suffix is an error, `total/count` is `no module`); a CLI/fmt test that `a/b` between identifiers is a path and `a / b` a division and that `fmt` keeps both.
- **Exit gate:** suite green. P3 touches the `@module` selector code last (it overlaps P2; section 8).

### P4. Declaration forms and imports

- **Entry:** P2 and P3 landed; Q-A and Q-I N4 answered.
- **Code:** per Q-A (b): `parse_fn_rest` accepts `fn List.get(...)` and `fn IntBuffer.Idx.get(...)`, `desugar::flatten_namespaces` (`desugar.rs:1742`) flattens it to the same flat name a block produces (so the checker is unchanged); `fn Idx.get` inside a module declaring the claim and one that does not both work; **refinement targets** (`resolve.rs` ~1282 and ~2107, [qual-refn-match]) with a namespace (`refn Deque.replace(...)`, `refn IntBuffer.Idx.replace(...)`) narrow the domain, any suffix of a full name, one-to-many as today; `resolve_import` accepts `import shop/Person.cmp` and `import shop/Person` (V10; the base-name import `import shop/cmp` already works from P2); `@module` on a refn becomes `refn core/list/add(...)`. **Not additive (Q-I N4):** a bare `refn replace(...)` now matches by module suffix, namespace, then base name, so it also matches a namespaced `X.replace`, which it did not (flat name) before; P4 lists every existing refn whose match set grows (std's `refn`s in `Idx`, `Str`) in its notes, and the acceptance case pins the new set.
- **Docs, spec, log (landed here):** dotted heads in `Functions.md`; refn targets and claim namespaces in `Qualifiers.md`; rules [name-dot] (rewritten), [fn-attached], [qual-refn-match]; COMPLETED.md entry.
- **Grep checks:** `grep -rn 'trailing_upper' crates/salvo-core/src/resolve.rs` reviewed (the cap noted in ROADMAP "N"); every `RefnDecl` construction site updated.
- **Acceptance:** check data `names/dotted_heads.sv`; `refinements/namespace_targets.sv` (a target namespace narrows; a bare target matches all, including namespaced; duplicate refinements are an error only when exactly equal); `module_imports/import_namespace_member.sv`; parser snapshots for dotted heads; run data `qualifiers/claim_namespace.sv`.
- **Exit gate:** suite green.

### P5. The migration tool (hard stop 2 after the dry run)

- **Entry:** P3 and P4 landed (the tool's output must parse under the new grammar).
- **Code:** `tools/naming-migrate/` (a Cargo example binary over `salvo-syntax` and `salvo-core`; removed at retirement). It rewrites by text edits keyed to AST spans: imports to `/`; `name@module` to `module/name`; `name@Type` and `name@Effect` to `Type.name`; `Cancelled@errors` to `errors/Cancelled`; `by auto` and `by @auto` to the new forms; type-named calls and heads to `List.new`, `List.empty`, `List.mut`, `Str.mut`, `Heap.new` and the other constructors, by the rules of Q22 to Q24 (`List(1, 2)` to `List.new(1, 2)`, `List()` to `List.empty()`, `Mut List(1)` to `List.mut(1)`, `Mut List<Int>()` to `List.mut<Int>()`); a rename mode driven by P1's table (declaration and callers, section 5, "Order of the codemod and the std edit"); `rename fn` uses removed with their target renamed; `.sv` files, fenced ```` ```salvo ```` blocks in `.md`, and raw strings in `.rs`. A `--check` mode fails when any file would change; every rewritten file must re-parse and, for `.sv`, re-check.
- **Acceptance (named in advance):** the tool run over `lib/` leaves `salvo analyze` clean; over `examples/` the generated Kotlin and Rust trees compile and `expected.txt` matches (the `examples` run data); idempotent (second run empty); run over a fixture directory `tools/naming-migrate/fixtures/` whose before/after pairs cover every rule in this list. A `Mut List(...)` inside a string or comment is untouched (fixture). Rename mode on a fixture: a call to one overload of a renamed pair changes, the other does not.
- **Exit:** the tool's diff over `lib/` plus five test files is shown to the user. **Hard stop 2.**

### P6a. Std, additive

- **Entry:** hard stop 2; the Q-G table approved; P2 landed (the callers' bare names and `@module` selectors reach namespaced functions, which is why no caller changes here).
- **Code:** `lib/std/**` (every file the table names): every same-module overload set gets namespaces or dotted heads (classes 1 to 3), **keeping its base name**, so `tag(7)`, `from_str("1")`, `arg_or(...)` and `xs.get(i)` still resolve, and `size@core.list(xs)` still selects; the `new`/`empty`/`mut` constructors are added **beside** the old type-named heads (T2), written in Salvo over the one old intrinsic (`Mut_List`), so no new intrinsic is needed for them; `lib/**/*.test.sv`. Not here: renames of a base name (P6b), removing a type-named head (P8a).
- **Hand-written host files:** a `platform fn` is bound to its host function by emitted name, and namespacing changes it (`get` becomes `List_get` on both backends, after the flattening change below). Edit by hand `lib/platform/std/core/{list,map,deque,sorted,set,string,buffer,bytes,console}.rs` **and** the same nine `.kt` files (`list.kt:15` `get`, `:21` `size` and so on; the Kotlin side is not only `bytes.kt`), wherever the table marks a `platform fn` (list, map, deque, sorted and bytes alone hold 83); then regenerate the `*.sv.rs`/`*.sv.kt` ABI files (test `the_checked_in_host_project_is_current`). The table's platform column drives the list.
- **Rust flattens dotted names with `_` (user, 2026-12-17):** `rs_ident` (`salvo-backend-rust/src/emit.rs`, the one funnel; also the `replace('.', "")` sites at `ir_emit/mod.rs` ~1399 and `ir_emit/decls.rs` ~2561) joins the segments of a dotted name with `_` instead of concatenating them, for every kind (types, namespaced functions, any depth): `List.get` is `List_get`, `Environment.Id` is `Environment_Id`, `Outer.Inner.make` is `Outer_Inner_make`, as Kotlin spells them. Reason: concatenation merges distinct names (`A.bc` and `Ab.c` are both `Abc`), and one host name per platform fn on both backends. The overload mangling keeps `__`, so it cannot meet a single `_`. Before changing it, check whether a name containing `_` beside a dotted one can still collide (`A_b.c` against `A.b_c` both give `A_b_c`; a namespace or type with `_` in its name is rare and may be refused by [name-casing]); if it can, extend [name-dot]'s collision ban to the flattened names and test it. Update BACKEND_SPEC.rust.md [name-dot] (the flattening rule and its reason). Every generated Rust type and function with a dotted name changes (examples' checked-in `rust/`, insta snapshots, the host files above); that is expected and not a gate. Acceptance adds run data `names/flatten_distinct.sv` (namespaces `A` with `bc` and `Ab` with `c` in one program, both called, on both backends).
- **Intrinsic keys:** both backends select a lowering by `(name, recv)`, `recv` the first parameter's base type, `None` for a nullary function (`rust/src/intrinsics.rs:289`, `kotlin/src/intrinsics.rs:199`). After namespacing, `List.mut`, `Map.mut`, `Str.mut`, `List.empty`, `Set.empty` would collide on `("mut" | "empty", None)`. The key becomes **the full flat name** of a namespaced declaration (`"List.get"`), its base name when it has none; `recv` is unchanged, so `("List.get", Some("[]"))` replaces `("get", Some("[]"))`. There is no base-name fallback (a fallback would bring the collision back). Every existing arm for a function moved into a namespace is re-keyed. Tests, in each backend crate: `intrinsic_keys_unique` keys a declaration by **(module, key)**, because today `lib/std/core/comptime.sv:329`/`:333` (`size`, `get` on a list) and `lib/std/core/array.sv:81`/`:87` (`size`, `get` on an array) already share `("size", "[]")` and `("get", "[]")` and the comptime ones are lowered by the comptime evaluator, not the backend (so they are exempt from the backend table; the test names the exemption and fails if the exempt set grows); and `intrinsic_keys_complete`, which cannot introspect a `match`: the test emits a program that calls every `intrinsic`/`platform` declaration of `lib/std` (generated from the declaration list) and fails on the backend's no-lowering error for any of them. The final arm of the lowering `match` is `_ => return None` (`rust/src/intrinsics.rs:373`, `:408`), which fails loudly as that error, not as wrong code; the test pins that.
- **Docs tooling:** `site.rs` gives each full name its own heading and anchor (`#fn-list.get`, `#fn-idx.get`), because `salvo docs --check` runs in every suite and `wiki/` is regenerated here (`(cd lib && ../target/debug/salvo docs)`); P9 keeps only doc links.
- **Docs, spec, log (landed here):** constructors in `Collections.md`, `Idx.get`/`NonEmpty.first` in `Qualifiers.md`; rule [ctor-names]; std's doc comments rewritten per AGENTS.md's documentation style (examples use new spellings); COMPLETED.md entry.
- **Grep checks:** `python3 tools/naming-scan.py --check` reports no same-module same-namespace same-base set in `lib/std` other than the named leftovers of P6b (`range`, the `Streams` members, the `sorted.sv` aliases); the old `fn [A-Z]` heads are still there (they go in P8a).
- **Acceptance:** `cargo run -- test --src lib` green; `salvo analyze` in `lib/` clean; run data on both backends: `collections/constructors.sv` (`List.new`, `List.empty`, `List.mut`, the same for `Map`, `Set`, `SortedSet`, `SortedMap`, `Str.mut`, `Heap.new`, `Heap.empty`), `types/from_str_namespaces.sv` (`Int.from_str("1")` and bare `from_str` by expected type), `collections/claim_pairs.sv` (`List.get` with `Idx.get`, `NonEmpty.first`), an unchanged-caller case (`size@core.list(xs)` and `tag(7)` over moved functions); the two intrinsic-key tests.
- **Exit gate:** full warm nextest green with no caller edited, imports of moved functions included (only expected-text changes the notes list); one fresh run (`SALVO_E2E_FRESH=1`), because emitted names changed and the stamps key on generated text, not on std's host dependency.

### P6b. Std renames, each with every caller

- **Entry:** P6a landed.
- **Code:** the base-name renames of the table (`range`'s arities, `Streams.read_to`/`position` per Q-H, the `rename fn` aliases of `core/sorted.sv` per Q-D, and whatever class 3 names). Each declaration and **every caller in the repository** (`.sv`, docs fences, Rust-embedded sources) change in one commit, by the codemod's rename mode computed before the declarations change (section 5). The callers are counted in the table, so the diff size is known before the package starts; if the count is above 500 lines the package is split by rename. Platform functions renamed here touch host files as in P6a.
- **Docs, spec, log (landed here):** Q-H's effect text in `Effects-and-Handlers.md`; COMPLETED.md entry.
- **Grep checks:** `grep -rn 'rename fn' lib` empty; `python3 tools/naming-scan.py --check` reports no same-module same-namespace same-base set in `lib/std` (the uniqueness diagnostic is not on yet, this is its stand-in, T6); the old names do not appear in `crates/`, `examples/`, `modules/`, `docs/` (grep per renamed name).
- **Acceptance:** the codemod's rename-mode fixtures; the full suite green with no unrewritten caller. **Hand-fix step:** the codemod reports and does not rewrite a file that does not check (check data with deliberate errors, Rust-embedded fragments, snippets that are not whole programs), so it gets no call-table renames. Before the commit, the package lists those files (the codemod's report), greps each for the renamed names, and edits the hits by hand; the "no unrewritten caller" gate is the per-name grep after that step, over the reported files too.
- **Exit gate:** full warm nextest green.

### P7a to P7d. The rest of the repository (parallel lanes)

- **Entry:** P6b. Each lane its own worktree under `target/wt-<lane>`, own `CARGO_TARGET_DIR`, rebase between packages, generated files regenerated after a rebase, runs staggered.
- **P7a** `examples/**` (source, checked-in generated output, `expected.txt`, `examples/README.md`) and `modules/aws` (including `codegen/` generator templates that print `List(`, imports and `@`; `check.sh`; its DESIGN.md snippets). Acceptance: `examples` run data and `modules/aws/check.sh` green.
- **P7b** check data, 409 files under `crates/salvo-core/tests/check/`, and the 32 Rust-embedded sources that use `rename fn`. **Every file that uses `rename fn`, `@Type` or `@Effect` is migrated here, including the overload areas**: `overloads/rename.sv` and the other files whose subject is a removed form are deleted with their feature (their parse-error cases are P8a's); `overloads/selector.sv` and the others that use a removed form for a different subject are rewritten into namespaces. The rest of the overload areas (`overloads/rank.sv`, `returns.sv`, `scope.sv`, `union_arms.sv`, `values.sv`, parts of `implicits/`), which test the same-module rules and use no removed form, migrate only imports, selectors and constructors now and are restructured by P8b. **Type-named functions declared in user programs** (four files, **run** today): `check/comptime/qualifiers.sv:61` `fn Tag<T>`, `check/carry/type_named.sv` (lines 8, 18, 26, 40, 46: `fn Mut List<T>`, `fn List<T>`, `fn Good<T>`, `fn Bad<T>`), `check/collections/mut_keys.sv:168` `fn Bag<T>`, `run/comptime/comptime.sv:63` `fn Valid<T>`. Each is rewritten here to a lowercase function in the type's namespace, per decisions 4 to 7: `fn Tag.new<T>(value: T)`, `fn Good.new`, `fn Bag.empty<T>()`, `fn Valid.new`, and the calls `Tag(x)` to `Tag.new(x)`; `type_named.sv`, whose subject is the type-named head itself (the carry rules of `fn Mut List<T>`), is rewritten to the `List.mut` form if its cases still say something, else deleted with its feature (the choice per case recorded in the notes). This makes P8a's entry grep (`^fn [A-Z]` over `crates`) pass. Acceptance: `check_data.rs` green per area; `grep -rlE '(^|[^a-z_])rename fn' crates --include='*.sv'` empty; `grep -rnE '[a-z_]@[A-Z]' crates --include='*.sv' | grep -v 'self@'` empty (`self@Face` is kept and `@[A-Z]` alone would match it).
- **P7c** run data (1,264 cases), parser corpus and its snapshots, 56 insta snapshots (dumps keep their spelling until P9, T5), CLI tests, Rust-embedded sources in `crates/**/*.rs`, `crates/**/tests/**/*.sv`. Acceptance: nextest green; every snapshot diff reviewed (AGENTS.md).
- **P7d** the old-form examples left in `docs/language/**` (new text already landed with P2 to P6b; every page must compile under the new grammar before P8a), `LANGUAGE_SPEC.md` and both `BACKEND_SPEC.*.md` snippets, README.md, TOUR.md, and the syntax references in COMPLETED.md and ROADMAP.md (AGENTS.md: neither is a historical archive). Acceptance: `salvo docs --check`, `tools/check-doc-examples.py`, the doc tests.
- **Exit gate:** each lane green on its own; merged order P7a, P7b, P7c, P7d.

### P8a. Remove the old spellings (then hard stop 3)

- **Entry:** P7 landed; `tools/naming-migrate --check` reports nothing over the whole repository; `grep` finds no `rename fn`, `@Type`, `@Effect`, `@module` selector, `.` import or type-named head or call outside the P8a parse-error cases; in particular `grep -rlE '^(fn|export fn) (Mut )?[A-Z]' crates lib examples modules --include='*.sv'` is empty (the four user-program files are P7b's).
- **Code:** delete the `.` import and `@module`/`@Type`/`@Effect` forms in `parse_postfix_from`, `parse_by`, `parse_refn`, `parse_comptime_call`, `parse_replyto`, `parse_type_ref_opts`, `parse_fn_rest`; delete `rename fn` (`parse_rename`, `check.rs` :228, :5585, :7590, :8322) if Q-D is (a) and the `name@Type` machinery; delete the type-named function parser, `check_type_named_fn`, `type_fn_key` (`parser.rs:10619`), the `ast.rs` marker, the type-named heads in `lib/std` (the 13 `fn [A-Z]` heads; the old `Mut_List` intrinsic is re-declared as a non-exported intrinsic in `List`'s namespace under the name P1's table records, with its full-name key), [fn-type-named] and the capitalized callee of [name-casing]; remove every transitional item (section 9), **and every docs and spec text marked `removed by naming P8a`**; old syntax becomes a plain parse error (AGENTS.md: no transitional diagnostic).
- **Grep checks:** `grep -rn 'fn-type-named\|fn-rename' crates` empty; `grep -rn 'removed by naming P8a' docs LANGUAGE_SPEC.md BACKEND_SPEC.*.md` empty; `grep -rnE '[a-z_]+@[a-z]' lib examples modules docs crates --include='*.sv'` shows only `@[site` and `k@self`/`self@Face`; `grep -rn '^export fn [A-Z]\|^fn [A-Z]' lib` empty.
- **Acceptance:** parser tests that the old spellings are parse errors, one case each (`size@list(xs)`, `import std.json`, `List(1, 2)`, `rename fn x = f(...)`); everything else unchanged and green.
- **Last step:** implement the uniqueness diagnostic behind a **test-only switch** (T9: an environment variable read by the checker tests, not a language flag; removed in P8b), run check and run data, and report how many cases break and how many functions need a namespace in user programs. **Hard stop 3** on that number.

### P8b. Uniqueness

- **Entry:** hard stop 3.
- **Code:** `resolve.rs` :999 replaced by [fn-unique]: two declarations with one module, namespace and base name are an error naming both, whatever their parameters and return types; the namespace of a `qualifier X { … }` body and of a `namespace X` of one module is one namespace (P2's rule), and a `refn` has no key; effect members count (Q-H's renames were done in P6b); an exact duplicate refinement is a lint error (Q26); [fn-overload-return] and [fn-overload-same-union] code removed or reduced to what cross-namespace ranking still needs (return-type ranking across namespaces stays: `Int.from_str` against `Bool.from_str` selected by the expected type for bare `from_str`); the test-only switch is removed.
- **Docs, spec, log (landed here):** [fn-unique] final text, the uniqueness section of `Names-and-Modules.md`; COMPLETED.md entry.
- **Tests:** the same-module overload areas are rewritten, not preserved: each case that tested an overload within one module becomes a case with namespaces (`overloads/rank.sv`, `returns.sv`, `scope.sv`, `union_arms.sv`, `values.sv`; `selector.sv` and `rename.sv` were handled in P7b). New check data: `names/unique.sv` (the diagnostic; two namespaces fine; one namespace twice an error; qualifier body plus namespace of one name an error), `refinements/duplicate_lint.sv`.
- **Exit gate:** full warm nextest and one fresh run; `salvo analyze` over `lib/`, `examples/`, `modules/aws` clean.

### P9. Tooling to finish

- **Entry:** P8a (the old forms gone; LSP no longer needs both).
- **Code:** LSP completion after `/` (module paths, then members), after a namespace dot and after a receiver dot (Q-B), hover and go-to-definition on full names, rename of a module from any segment of a `/` path (today only the last segment, [lsp-rename]), rename of a namespace, organize-imports on `/` (`lsp/actions.rs`), quickfixes that offered `@module` now offer `module/name`; doc links resolve `[List.get]` and `[Idx.get]` by full name; the TextMate grammar's final form; dump spelling per Q-E (`names/dump.rs`), with the 56 snapshots and dump tests respelled and reviewed here.
- **Acceptance:** the LSP test suites (`crates/salvo-cli/tests`) with named cases `lsp_slash_completion`, `lsp_rename_module_segment`, `lsp_namespace_hover`; `salvo docs --check`.
- **Exit gate:** suite green.

### P10. Retire

Consolidate the per-package COMPLETED.md entries into one decision-log entry with the record (gotchas: the `Listempty` flattening, the check-data duplicate-name over-count, intrinsic keys, host-file names), put the leftovers in ROADMAP.md (anything parked), confirm the final rules in LANGUAGE_SPEC.md and both backend specs (check `grep -rn '\[old-label\]'` for every removed label), update README. Delete NAMING.md, NAMING_PLAN.md, NAMING_STD_TABLE.md, `tools/naming-scan.py`, `tools/naming-migrate/`, and the `wip/naming-docs` branch. Empty `tmp/` except `timelog.txt`; `git worktree prune`. **Hard stop 4.**

## 8. Dependency graph and parallel lanes

```
P0, P1 (parallel) ──> hard stop 1 ──> P2 ─┐
                                   └─> P3 ─┴─> P4 ──> P5 ──> hard stop 2 ──> P6a ──> P6b ──> P7a, P7b, P7c ──> P7d ──> P8a ──> hard stop 3 ──> P8b ──> P9 ──> P10
```

- P2 and P3 run in parallel lanes: P2 edits the candidate lookup and call paths in `check.rs`, P3 the lexer, parser, `resolve.rs` import code and `fmt`/grammar. They meet at the `@module` selector code in `check.rs` (:349, :942, :5548), which P3 changes to read a `/` path and P2 changes to match module suffix, namespace and base name; the rebase is the risk, so P3 touches that code last.
- P4 needs P3's parser and P2's resolution. P5 needs P4. The codemod's early work (a fixture-driven rewriter for the old grammar) can start beside P2 to P4.
- P7a, P7b, P7c touch disjoint files and run as three lanes; P7d last. P8a and P8b are serial. Stagger full test runs; never `cargo clean` while a lane is live.

## 9. Transitional list, and the steps that are not additive

| # | Workaround | Introduced | Removed |
|---|---|---|---|
| T1 | The parser and resolver accept both the new `/` paths and the old `.` imports, `@module`, `@Type`, `@Effect` selectors and the old `by @auto` spelling (Q-F's exception) | P3 | P8a |
| T2 | Type-named functions and calls still accepted beside `List.new` and the other constructors; the constructors are Salvo over the old `Mut_List` intrinsic key | P6a | P8a |
| T3 | `rename fn` still accepted while `lib/` and tests migrate | exists today | P8a (if Q-D (a)); files using it migrate in P7b |
| T4 | The same-module overload rules ([fn-overload-duplicate], [fn-overload-return], [fn-overload-same-union]) stay in force, so std and the check data keep compiling until swept | exists today | P8b |
| T5 | Dumps keep the `.` spelling and the snapshots stay (if Q-E (b)) | P3 | P9 |
| T6 | `tools/naming-scan.py --check` stands in for the uniqueness diagnostic when std is brought into line | P2 | P8b (diagnostic replaces it) |
| T7 | Old docs and spec text stays beside the new, marked `removed by naming P8a`; the P0 draft stays on `wip/naming-docs` and each package lands its cut | P2 | P8a (text), P10 (branch) |
| T8 | The `tools/naming-migrate/` binary | P5 | P10 |
| T9 | The uniqueness diagnostic behind a test-only switch (an environment variable read by the checker tests), to measure P8b's size | P8a | P8b |

**Steps that change existing programs, so are not additive even under Q-F.** Each is a question to you (Q-I, in section 0) and an entry gate of its package, and each lists its cases in its notes.

| # | Step | What changes |
|---|---|---|
| N1 | P2 bare reach, dot calls, implicits, by-name values and `@module` selectors | A program that already uses `namespace X { fn f }` and has a bare `f` (or `f@m`) elsewhere now sees `X.f` as a candidate: a unique pick can become an ambiguity (risk 4). Test data only; none in `lib/`. Q-I N1. |
| N2 | P2 G5 fix | A silent pick among equally good overloads becomes an error ([fn-overload-ambiguous]). Q-I N2. |
| N3 | P2 qualifier body and namespace | A same-named pair, shadowed silently today, becomes a declaration error. Q-I N3. |
| N4 | P4 refinement matching | A bare `refn f(...)` also matches a namespaced `X.f`; its match set can grow. Q-I N4. |

## 10. Risks

1. **Check-data volume.** `check/` holds 409 files and the overload areas test the rules D removes. P8b rewrites cases by judgement, and the count is unknown until P8a's last step measures it; hard stop 3 exists for this.
2. **Intrinsic keys and host names.** Lowering is chosen by `(name, receiver)` and a platform function is bound by its emitted name; a namespaced function changes both. A missed key or host name emits wrong code or fails the build; the first is silent unless a test hits it ([backend-never-wrong]). Mitigation: P6a's key-uniqueness and completeness tests on both backends, its constructor and claim-pair run data, and the host-project currency test.
3. **Rust flattening collisions.** Concatenation merged distinct names (`A.bc`, `Ab.c` → `Abc`); P6a switches Rust to `_` (`List_get`, as Kotlin), which leaves only names that themselves contain `_` (`A_b.c` against `A.b_c`); P6a checks those and extends [name-dot]'s ban if needed, and `names/flatten_distinct.sv` tests it.
4. **Bare reach changes ranking** (N1). Mitigation: P2 lists each changed case in its notes.
5. **The codemod cannot see overload choices** (renames); it uses the checker's call table, which exists only for programs that check, and runs before the declarations change. A file that does not check is reported, not rewritten.
6. **`/` lexing near comments and doc text** (`//` is a comment; `a//b`) and in Rust-embedded sources (V12 not run there). Mitigation: P3's first step greps those sources; the lexer rule requires identifier neighbours.
7. **Docs ahead of code.** Mitigated by landing each cut with its package (T7); the draft branch never merges whole.
8. **Machine load.** The suite takes about 70 to 90 s warm under normal load and minutes cold; parallel lanes must stagger runs.
9. **check.rs is 62,000 lines**; a package that touches candidate lookup must grep all 15 `overloads_of` sites (P2 grep check).
10. **P6b's diff size** depends on P1's caller counts; it is split when above 500 lines.

## 11. Status table

| Package | State | Commit | Notes |
|---|---|---|---|
| P0 | done, approved 2026-12-17 (hard stop 1) | wip/naming-docs e27fc5cae, 3e3db7bda, 412d6ba9c | answers: NAMING.md decisions 9, 10 |
| P1 | done, approved 2026-12-17 | wip/naming-docs 90aed15c4, 7fa018f1e | script and table committed with P2 |
| P2 | done | c8fb9e4e7 | notes/NM-P2.md; items for P3/P4 there |
| P3 | done | a99c58138 | notes/NM-P3.md |
| P4 | not started | | |
| P5 | not started | | |
| P6a | not started | | |
| P6b | not started | | |
| P7a to P7d | not started | | |
| P8a | not started | | |
| P8b | not started | | |
| P9 | not started | | |
| P10 | not started | | |

## 12. How the plan retires

P10: the record goes to COMPLETED.md (one decision-log entry, test counts, gotchas), the open items to ROADMAP.md ("Next: naming" section replaced), the rules to LANGUAGE_SPEC.md and the backend specs, the language pages already in `docs/language/` (landed per package). Then NAMING.md, NAMING_PLAN.md, NAMING_STD_TABLE.md, the naming tools and the `wip/naming-docs` branch are deleted (AGENTS.md: a finished project's working document is retired).
