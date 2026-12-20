# naming-migrate

The naming build's migration tool (NAMING_PLAN.md, P5; removed at retirement, P10). It rewrites Salvo
sources to the forms P2 to P4 built, as text edits keyed to the spans of the parsed file, and applies
the std table's renames with the checker's call table.

```bash
python3 tools/naming-table.py --json tmp/table.json          # the std table as data
cargo run -p naming-migrate -- --table tmp/table.json --out tmp/out lib   # a dry run into tmp/out
cargo run -p naming-migrate -- --only paths,selectors --write examples    # in place, two rule groups
```

| group | rewrites |
|---|---|
| `paths` | `import a.b.c` to `import a/b/c`, `by @auto` and `by auto@m` to `by auto/` and `by m/auto`, `refn name@m`, `replyto k@m` |
| `selectors` | `name@module` to `module/name` (`x.name@m()` to `x.(m/name)()`), `name@Type` and `name@Effect` to `Type.name` (`h.(Effect.name)()`), `Cancelled@errors` to `errors/Cancelled`; `@[site]`, `k@self` and `self@Face` stay |
| `ctors` | a user's type-named head becomes a `constructor fn` in its type's namespace: `fn Good<T>(..)` to `constructor fn Good.new<T>(..)`, `fn Mut Pool<T>()` to `constructor fn Pool.Mut.new` or `.new_empty` (by whether it has parameters). A head of a type the file does not declare is reported (`foreign-head`); two heads of one path with one base name are reported (`head-same-name`) and left. A constructor call (`List(1)`, `Mut List<Int>()`) is never rewritten |
| `namespaces` | the table's dotted heads (comptime functions included: `comptime fn Struct.cmp`), `fn tag(..)` to `fn Int.tag(..)`, and an alias use (`min_opt`) to the full name |
| `members` | the members of a struct, a named union, an opaque type and a qualifier (`qualifies` excepted) leave the body (decision 14): see below |
| `modules` | a module named on its own gains the trailing `/` (decision 16): an unmarked import that names a module and no member of its parent (`import std.json` to `import std/json/`; an aliased import is an error and is left), a `by` name that fits a module and no comptime fn (`by auto` to `by auto/`), a doc link to a module in a comment that starts its line (`[std.core.seq]` to `[std/core/seq/]`; one segment is left, it may be a parameter's, and so is a link after code). Which names are modules is read from the analysis; fences and Rust strings are read against the last project's modules, or std's |
| `renames` | the table's base-name changes (declaration and callers), `range(n)` to `range(0, n)`, the dropped declarations and `rename fn` aliases, and the callers of `heap_of`, `deque_of` and `mut_deque_of` (`Heap(..)`, `Deque(..)`, `Mut Deque(..)`, the arguments untouched) |

**The `members` group.** Every `fn` and `refn` in a struct, named-union, opaque-type or qualifier body is cut out, with the doc comment above it, and written at top
level right after the declaration (same file, same block): `fn f(..)` becomes `fn T.f(..)` (a moved head carries the type's `export`, and the type's generics it mentions, written as
its own: `fn Box.unbox<T>`), a `refn add(..)` stays `refn add<T>(..)` (generics by name only, no owner is written), a `by auto` becomes `by auto/f` (a dotted head would have the clause
stamp `T.f`), and an emptied body is dropped (a struct keeps `{}`). A `namespace X { .. }` block beside a type, effect or qualifier `X` (refused by `name-kind:block`) is dissolved in
place into `fn X.f`. Reported and left: a body in a file that does not check (`member-unchecked`; a fence or a Rust string is read as it stands), a member whose head would duplicate a
top-level `fn T.f` of the same signature (`member-duplicate`), a type that is also a block's name (`member-block-name`), a `by` clause naming a bare comptime fn or module the parser
cannot tell apart (`member-by`), a block that holds types (`block-with-types`), a type-named or already dotted head (`member-odd-head`). The edits are made against the original text, and
edits another group made inside a moved member go with it, so `--only members` and `--only all` give one result. Moved members in a doc example are written into its comment, prefixes
included, all or none. `NAMING_MIGRATE_UNCHECKED_MEMBERS=1` lifts the `member-unchecked` gate (test data whose programs annotate an error on purpose); read the diff and run the data after. Proof on `lib/`: `python3 tools/naming-migrate/accept.py lib WORK members` analyzes the rewritten copy with `SALVO_REFUSE_BODY_MEMBERS=1`: no body member is left.

**Which overload a call chose.** The tree is analyzed first, before any declaration changes. The checker's call table (`Checked::calls`, one `Callee` per call
expression: a declared fn, or an effect's member) gives each call its declaration; the table's rows are bound to declarations by module, line and name; a call of a
renamed declaration changes, a call of its twin does not. Every edit of a file is computed against the original text and applied together; two overlapping
edits are an error. A rule rewrites only when the old spelling is written, so a second run is empty.

**A file that does not check** (an error in its analysis) gets the syntactic rewrites only, which find their targets by the written form; it is reported
(`UNCHECKED`), and so is each mention of a renamed name in it (`unchecked-name`) for the hand-fix step. A rewrite that would not parse is not written (`SKIPPED`).

**What is read.** A directory with a `salvo.toml` is one project (its doc comments' examples are rewritten too); other directories are walked. A `.sv` file with
`//---` headers is test data: each program is analyzed on its own over a warm std cache. `.md` files: fenced `salvo` and `no-check` blocks. `.rs` files
(with `--rust`): string literals that look like Salvo, raw or escaped, a fragment parsed inside a wrapper function. Strings and comments of a Salvo file are never touched.

`accept.py` runs the acceptance on copies (`lib`, `examples`, `examples-after`, `idempotent`); `dryrun.py` writes the diffs of the whole repository; `fixtures/` holds the
before and after pairs (`regen.py` proposes an `after`, to be read before it is kept) and `tests/fixtures.rs` runs them.
