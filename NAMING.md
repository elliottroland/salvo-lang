# Naming: unique names, qualifiers and one way to refer to a declaration

A design-space document, not a decision. It asks whether Salvo should give every declaration one unique, qualifiable name, in the way Koka does, and what that would change in the forms Salvo uses today to say "this one": `.`, `@`, `rename fn`, `by`, imports and the leading-dot shorthand. Nothing here changes the language. Facts are marked; judgements are marked **Assessment**.

**Revision note (2026-12-16, second pass).** The first version compared three designs (A, B, C). This revision adds a fourth, **D**, the user's proposal that no function is overloaded on a fully qualified name: every function has a unique full name (module path, optional namespace, base name), a call may write any suffix of it, and backticks quote a qualified name where a plain dot would read as member access (section 4.4). It also adds Roc as prior art (section 3.8), the measured cost of D in `lib/std` (section 2.6), a verified reading of Koka's own library (section 3.1), the lexer and parser facts behind the backtick (section 5.2), the user's direction that **backticks should be rare** with a worked-out rule for when an unquoted `list.map(names, f)` is a qualified name and when it is a dot call (section 5.3, compared with other languages in 5.4), and questions Q13 to Q20. Q1 to Q12 keep their numbers; section 7 marks, under each of them, whether D settles or reframes it. Two statements from the chat with the user were corrected against the compiler: a namespace must stay capitalized (section 4.4, rule 2), and under Q14 (a) std gets almost nothing from a function's "natural type" because std declares its functions at the top level (section 2.6).

**How to read it.** Section 1 states the problem and the central question. Section 2 is an inventory of every way a name is written or qualified in Salvo today, with the gaps and a measurement of std. Section 3 is prior art. Section 4 lays out four designs (A, B, C, D) on one set of test cases. Section 5 treats the separator character on its own, then the backtick and the rule for unquoted dotted names. Section 6 checks the designs against recent decisions. Section 7 is the list of questions for the user, central question first, ending with the recommended package of answers. Section 8 lists what I could not verify. Section 9 is the review record.

**Evidence marks used in tables and examples.**

| Mark | Meaning |
|---|---|
| **run** | I ran the snippet with `target/debug/salvo analyze` or `run` on a scratch program (since deleted) and the result is as stated. |
| **spec** | Read in `docs/language/` or `LANGUAGE_SPEC.md` (rule label given) or in the parser/lexer source; not run. |
| **sketch** | A language that does not exist; today's compiler rejects it. |
| **unverified** | From memory or from a source I could not fetch; named in section 8. |

**Two words that need pinning.** In this repository "qualifier" already means two things: a *type* qualifier (`Mut`, `Heap`, `NonEmpty`, and provenance qualifiers such as `Good`), and, as in Koka, a *name* qualifier (`list/map`). This document calls the second kind a **namespace**: a capitalized name that a function lives under, written with `namespace X { … }` today [mod-namespace]. "Qualified name" means a name written with a path in front of it, whatever supplies the path (module, namespace, type, effect).

## 1. Summary

> **Superseded in part by section 1a, decision 1 (user, 2027-02): no backticks.** Backtick quoting, the two-pool resolution and the "backticks are rare" rule in this section's text are replaced by `/` between modules and `.` within a module. Q1 is decided: D.** The analysis below is kept as the record of the options; it is not the plan.

**The problem.** A Salvo function is named by a bare word, and several functions may share the word. Which one a use means is decided by the types at the use (an argument list, an expected function type, an implicit's type). Where the types cannot decide, the program has to say which one it means, and the language gives it several unrelated spellings:

- `size@core.list(xs)` names the **module** of an overload (`@` followed by a lowercase module path, any unambiguous suffix of it).
- `close@Fs(h)` names the **effect** of a member, and `cmp@Person` names the **type** a function is declared on (`@` followed by a capitalized name; what the name declares decides which).
- `k@self(args)` and `name@[site](args)` are two more selectors with the same `@`.
- `Json.Str`, `Shapes.Sq`, `Inventory.Reserve` descend into a **type-level** name with `.`, and `.Sq` is a suffix shorthand for such a name where an expected type is in view.
- `by auto`, `by @auto`, `by auto@mymod` take a module suffix, a module, or a comptime function in a module.
- `rename fn label_small = label(n: Small Int)` gives one overload a new name, scoped to a file or a block, not importable.

What these have in common is that each is a partial answer to "name this declaration". None of them can name every declaration. Four gaps were verified in the first version (section 2.3, G1 to G4; G8, found in this revision, is the fifth that matters here): an overloaded function with no expected type has no spelling at all (`let f = tag` is an error whose only remedies are an annotation or `rename fn`; G1); a return-type overload set cannot be singled out by `rename fn` (G2); a function declared in a `namespace` cannot be used as a value (`Shapes.area` as a value is refused; G3); and a module that has the same name as a function in scope is read as that function (`main.tag(1)` is the call `tag(main, 1)`; G4).

**The user's observation, checked.** The user said that today it is technically not possible to refer to a function unambiguously when assigning it to a variable or passing an implicit. That is right for a variable with no annotation and for a position whose function type still has a free type variable. It is not right where the position has a known function type: `apply(tag, "x")`, `cmp = cmp@Person` and `Heap<Person>(cmp@Person)` all select by the expected type today (**run**, section 2.3). So the gap is narrower than "any fn value or implicit", and it is real.

**What Koka does** (section 3). Every function has a full name made of a module path and a base name (`std/core/list/map`). Any suffix of the path that is unambiguous may be written (`list/map`, `core/map`). The base name alone is also accepted; then the types of the call choose among all functions of that base name. A qualifier is therefore a filter on the candidates, not a different kind of call. Koka's `/` is the only qualification separator, and `.` is left for dot-call sugar, which is why the two never collide.

**What Salvo already has.** A suffix rule for module selectors [mod-suffix], type-directed selection shared by calls, fn values and implicits [call-one] [fn-value], a unique printed name for every declaration in its dumps (`tag(Int)@main`), and a deterministic unique emitted name per overload inside a module [fn-emit-name]. It does not have a unique *written* name for an overload, one suffix rule across `@` and `.`, or one spelling that works in every position.

**A fourth design, D** (section 4.4), which the user wants worked through: *no overloading on a fully qualified function name*. Every function has a unique full name made of its module path, an optional namespace and its base name. Two functions of one module with one base name must differ by namespace. A call may write any trailing part of the full name down to the bare base name, and the argument types choose among the functions that share what was written (today's ranking, now across namespaces). A name written in full never overloads, so a function value, an implicit override and a `rename fn` target each get an exact spelling: ``let f = `seq.List.map` ``, `sort(people, cmp = Person.cmp)`. D reuses what exists (`namespace` blocks, [fn-attached] bodies, the one overload ranking) and adds a uniqueness rule, namespaced functions as candidates for bare names, a namespace for a type's body functions, namespaced functions as values, and one new token.

**Where backticks are needed, and why they are rare.** The user's direction is that backticks should be a last resort. Two facts make that possible (section 5.3). First, casing separates the qualified names whose qualifier is a type: after an uppercase head (a namespace, type, union or effect) a dotted name is a member of that type, never a field of a value, so `List.map`, `Person.cmp` and `Fs.close` need no quoting. A lowercase head followed by an uppercase segment (`errors.Cancelled`) is *not* treated as unambiguous: the user plans top-level constants named in camel case, and a module-level value could then have an uppercase-looking member, so that shape falls under the same rule as an all-lowercase chain (section 5.3). Second, the only ambiguous shape is an all-lowercase chain `a.b(...)`, which parses today as a field read or dot call on a value `a` whatever `a` is (the parser builds one tree for both; the choice is made by the checker). The proposed rule reads it as a module-qualified name when no value `a` is in scope and `a` is a suffix of a module that has a function `b` in scope; as a dot call when `a` is a value and no such module function exists; and when both readings exist, the call is checked both ways against two separate candidate pools and the reading with a fitting candidate is taken (an error naming both fixes if both fit). Adding a local named `list` can then turn a valid module call into an error, never into a different valid call. In today's std `map` is declared in `std.core.seq`, so the example that works is `seq.map(names, (n) -> n.size())`; a local `list: List<Int>` with `list.map((x) -> x + 1)` is a plain dot call. Backticks remain for the both-fit case, for a lowercase module qualifier after a receiver dot (``names.`list.map`(f)``), and for a module whose name is a reserved word (`ref`). Counted over `lib/`, `examples/` and `crates/**/*.sv`, 58 existing `x.f(…)` calls have a lowercase receiver spelled like a std module that declares `f`; none of the 58 has both readings fit by argument count (section 5.3); a rule that made a value plus a module an error whatever the types would reject all 58.

**The central question** (Q1 in section 7): should Salvo move toward Koka's model (A: unique qualified names, one separator, one suffix rule), toward Lean's (B: a function's qualifier is its type's namespace), keep today's forms and add what is missing (C: one suffix rule, an overload selector by signature, namespaced functions as values), or take D? **Assessment (revised):** D and C are the two serious candidates. C is the smaller step: it closes G1 and G3 without moving any existing spelling (G2 only if the selector can carry a return type, Q8 (a); G4 untouched) and costs a parser change, no sweep. D closes G1 to G4 and G8 with one mechanism and no selector syntax, gives every function a name an author chose and a doc link can use, and retires `@` for everything but `k@self`, `self@Face`, `[site]` and `by @mod` (Q17). Its price is measured in section 2.6: 187 of the 273 same-module overloads in `lib/std` (in 86 sets) would need a written namespace (about 45 distinct namespaces, since the 148 that name a concrete first type share them), and 43 of the 148 would still clash after that (claim-refined, `Mut`-refined and return-type overloads such as the five `from_str`) and need a rename; std declares only two functions in a type body, so the namespace "of the type a function is declared on" (Q14 (a)) gives std almost nothing by itself; the rule also narrows the fifty-seventh batch (Q14); and type-named constructors such as `List()` / `List(first, ...rest)` clash on one spelling (Q15). (The first regex pass gave 273 functions and 187 needing a namespace; a second gave 271 and 185; treat the figures as plus or minus two.) I recommend **D** if the user accepts that price, and **C** if not; A and B are dominated (D is A with a namespace as the local qualifier, and B's `Person.cmp` is D's spelling for the attached case). C and D should not both be built: C's `tag@(Str)` would be redundant under D. The separator question (section 5) is separable and has its own question.

## 1a. Decisions so far (user, 2027-02, in chat)

These were settled in conversation after the review rounds; the sections below still describe the options as they were weighed, and the questions they settle are marked in section 7.

0. **Q1: design D (user, 2026-12-17).** No function is overloaded on its fully qualified name: every function has a unique full name (module path, optional namespace, base name), a call may write any trailing part of it, and the argument types choose among the functions that share what was written (section 4.4). The decisions below are written against it.

1. **Modules are qualified with `/`, everything inside a module with `.`.** `/` crosses files and folders, `.` stays inside one file (fields, namespaces, type members, tags, effect members). Imports and qualified names use the same spelling:

   ```salvo
   import std/json
   import shop/Person.cmp

   seq.map(xs, f)          // seq is a value: member call, then uniform call
   seq/map(xs, f)          // the function map in the module seq (a suffix of std/core/seq)
   xs.core/list/size()     // after a receiver dot (today xs.size@core.list())
   json/eq(a, b)           // today eq@json
   errors/Cancelled        // a type through its module (today Cancelled@errors)
   shop/Person.cmp         // namespace Person in module shop
   Json.Str, List.empty()  // inside a module: unchanged
   ```

   A lowercase head written with `.` is always a value; there is no module-versus-value rule, no two pools, and no backticks. Postfix `@` keeps only its non-module jobs (`k@self`, `self@Face`, `name@[site]`). This replaces Q13's options and settles Q5, Q6 and Q21 in `/`'s favour; Q17 is answered by it.
2. **Spacing decides `/`.** An identifier, `/`, identifier with no spaces is one qualified name; division is written with spaces (`a / b`). `total/count` is then an error ("no module `total`"), never a silent change. `salvo fmt` prints every binary arithmetic operator with spaces, consistently, not only `/`.
3. **A trailing `/` marks a module named on its own:** `by auto/` is the module `std/core/auto`, `by auto` the comptime fn; the same mark names any top-level module where a module, not a member, is meant. This settles Q11.
4. **Type-named functions are retired; constructors are functions in their type's namespace.** Spaces in function names go with them, and so do capitalized function names. With types as namespaces (Q14 (a)), a constructor is an ordinary lowercase function on its type:

   ```salvo
   fn List.empty<T canbe linear>() [] -> List<T>
   fn List.new<T canbe linear>(first: T, ...rest: Array<T>) [] -> NonEmpty List<T>
   fn List.mut<T canbe linear>(...elems: Array<T>) [] -> Mut List<T>

   let xs = List.new(1, 2, 3)
   let ys = List.mut(1, 2)
   ```

   The names are those of decision 5 below (which dropped `mut_empty` and the non-empty mutable constructor). This settles Q15 and Q16 by removing their subject: no function name has a space or a type's qualifiers, so `Mut List.empty()` has nothing to mean. It reverses [fn-type-named] (user decision 2026-10-12) and the capitalized-callee rule in [name-casing]. **Measured in std:** 13 type-named functions, all constructors: `List` ×2 and `Mut List` ×2 (`core/list.sv`), `Map` and `Mut Map` (`core/map.sv`), `Set` and `Mut Set` (`core/set.sv`), `SortedSet`, `Mut SortedSet`, `SortedMap`, `Mut SortedMap` (`core/sorted.sv`), `Mut Str` (`core/string.sv`); several are `platform fn`s. No provenance type-function (`fn Good<T>(t: T) -> +Good T`) is declared in std; test data has them.

5. **Q22: three constructors per collection, to start.** `new` builds a non-empty immutable collection (`List.new(1, 2) -> NonEmpty List<T>`, at least one element); `empty` an immutable empty one (`List.empty()`); `mut` a mutable one that may be empty (`List.mut(...elems) -> Mut List<T>`, its only parameter `...elems: Array<T>`). There is no `mut_empty` and no non-empty mutable constructor: the bet is that a mutable collection is usually built in order to add to it, and once something is added it is known non-empty anyway (`add` establishes the claim). `List.mut()` with no elements needs its element type from the expected type or written (`let xs: Mut List<Int> = List.mut()`, `List.mut<Int>()`), as `Mut List<Int>()` does today; `List.mut(1, 2)` gives a `Mut List<Int>` without the `NonEmpty` claim. The same three names serve `Map`, `Set`, `SortedSet`, `SortedMap` (`Map.new("a": 1)`, `Map.mut()`), and `Str`'s mutable builder (`Str.mut()`). Rejected: `of`/`mut_of`/`of_mut` (too much to write), a fourth `mut_empty` (the bet above).
6. **Q23: provenance qualifiers get bespoke functions that attach them.** No general rule; they are less common since named unions. Test data writes `Good.new(t)` (the qualifier as the namespace).
7. **Q24: no general rule yet for qualifiers on a constructor's result.** Each type chooses: `Heap.new(…)` (non-empty) and `Heap.empty()` both return a `Mut List`, so `Heap` needs no `mut` variants.
8. **A claim-refined overload lives in its claim's namespace (2026-12-17).** The checked and precise pair keep one base name: `List.get(list, index: Int) -> (T in list)?` beside `Idx.get(list, index: Idx(list) Int) -> T in list`, and `List.first` beside `NonEmpty.first`. A bare `xs.get(i)` still ranks across both (D's rule 5), so call sites do not change; the full name forces one. Where one module holds several receivers that need the same refined name, the claim namespace nests under the type's: `core/buffer.sv` stays one file with `IntBuffer.Idx.get` and `LongBuffer.Idx.get` (and `IntBuffer.Idx.replace`, `LongBuffer.Idx.replace`). Rejected: renaming one of each pair (it loses the one-name idiom), a `refn` that narrows the result to `Some` (it loses the precise path and widens `refn`), and a return type conditional on a claim (a new kind of signature). Measured in std: the claim-refined sets are `get` in list, deque, map and buffer; `first`, `swap` in list; `min`, `max`, `first_key`, `last_key` in sorted; `char_at` in string; `peek`, `pop`, `heapify` in heap; `replace` in buffer; one `gen` in test/random. Only buffer has two receivers sharing a refined name today; sorted (`SortedSet`, `SortedMap`) would on the first overlap.

9. **The plan's questions (NAMING_PLAN.md section 0), answered (user, 2026-12-17).**
   - **Q-A, Q-C, Q-D, Q-F, Q-G, Q-H, and N2 to N4 of Q-I: as recommended.** A function in a namespace is declared with a dotted head, `fn Idx.get(…)` (a block stays for namespaces holding types); a bare name reaches every function in scope under its full name, and an import of a base name brings every function of that name in the module, flat and namespaced; `rename fn` is removed; the build is additive until P8a (the user's exception to the no-dual-grammar rule, for this build only); std's classes are approved in bulk; effect members overloaded inside one effect are renamed (`read_to_bytes`, `read_to_str`, `in_position`, `out_position`); a silent overload pick is an ambiguity error; a qualifier body and a same-named namespace in one module are one namespace; a bare `refn` target matches namespaced functions too.
   - **Q-B: a qualified function after a receiver dot is parenthesized:** `h.(Net.close)()` means `Net.close(h)`, `xs.(List.get)(i)` means `List.get(xs, i)`, and a module path works inside too (`h.(net/close)()`). `h.Net.close()` is not a call form. It shares `.(…)` with the field-tuple sugar `p.(a, b)` (`(p.a, p.b)`); casing and `/` tell them apart, since a field is lowercase and has no `/`, so an uppercase head or a module path inside `.( … )` followed by an argument list is the qualified call.
   - **Q-E: dumps spell a function the way source does**, as its full name with its module path: `std/core/basic/Int.to_str`, `std/core/list/List.get`, not `to_str(Int)@std.core.basic`. With uniqueness (P8b) the full name identifies the function, so the parameter list is dropped; an undecided candidate set prints full names (`describe#{main/describe, shapes/Shape.describe}`).
   - **N1, with a shorthand:** bare reach is accepted (`let f = cmp` with `cmp(Int, Int)` and `Person.cmp` in scope is an ambiguity error), and **a leading `/` names this module's own top level**: `/cmp` is the top-level `cmp` of the current module, `/Person.cmp` its `Person.cmp`, the short form of writing the module's own path (`main/cmp`). It is a value or a callee like any full name: `let f = /cmp`, `sort(xs, cmp = /cmp)`, `/cmp(a, b)`. Spacing still decides: a `/` where an operand starts is this prefix; after an operand, `/` is division with spaces on both sides (`a / b`), and `a /b` is an error. Confirmed (user, 2026-12-17): `/` alone means nothing, and the prefix is relative to the file's own module, not the source root.

10. **Hard stop 1 questions (target/wt-naming/NAMING_DOCS_CUT.md section 4), answered (user, 2026-12-17).**
   - **Q-J (b):** effects are namespaces of their members, so a handler for two effects that share a member name writes each method in its effect's namespace: `fn A.close(s: Int)` and `fn B.close(s: Str)` in one handler.
   - **Q-K:** `Streams.close` becomes `in_close` / `out_close` (beside `in_position` / `out_position`), in `Streams`, `MemFs` and `DefaultStreams`.
   - **Q-L:** the qualifier is the namespace, the general rule: `Mut.slice(list: Mut List<T>, …)` beside `List.slice`; the whole-range `slice(list)` becomes `slice_all`. Same for `range_step` and the `Mut` `gen`.
   - **Q-M:** the table's renames as proposed, except `range`: `range(end)` is dropped (callers write `range(0, end)`), and `range(start, end)` and `range(start, end, step)` collapse into one `fn range(start: Int, end: Int, step: Int = 1)` ([fn-param-default]); no `range_from` or `range_stepped`.
   - **Q-N:** `Deque.new`, `Deque.empty`, `Deque.mut` replace `deque_of` and `mut_deque_of`.
   - **Q-O:** after a receiver dot, only the parenthesized form: `xs.(core/list/size)()`; decision 1's `xs.core/list/size()` is not a form.
   - **Q-P:** `p.(f)(3)` (one lowercase name inside `.( … )` before an argument list) is an error; `p.(a, b)` stays the field tuple.
   - **Q-Q:** tuple namespaces `Tuple2` to `Tuple6`.
   - **Hard stop 1 passed (user, 2026-12-17):** the docs draft (`docs/language/Names-and-Modules.md` and the pages it touches, the LANGUAGE_SPEC "Names" section) and the std table on `wip/naming-docs` are approved.
   - **`Option.gen`** (the last table pick): the property-test generator of a `T?` lives in `Option`, since `T?` is the std union `Option<T>`.
   - **Q-S:** `Heap.heapify` (and `NonEmpty.heapify`): an author-chosen namespace, since it establishes a `Heap`.
   - **Q-R (A), revised by decision 12** (a module with both a sub-module `m/k` and a function `k` is an error, so the unmarked import is never ambiguous): decision 3's mark applies in imports: without a trailing `/` the last segment names the member, with one it names the module. `import shop/list` is the function `list` of module `shop` when `shop` declares one, and the module `shop/list` otherwise; `import shop/list/` is always the module. A function added later changes what an unmarked import means, and every use of the module then fails loudly (a function is never followed by `/`), so the change is never silent. This replaces the error-on-clash recommendation.

11. **Constructors and the type-call sugar (user, 2026-12-17; revisits decisions 4 and 5, Q22–Q24).**
   - **`constructor fn`** marks a constructor, written out in full: `constructor fn List.new<T>(first: T, ...rest: Array<T>) [] -> NonEmpty List<T>`. Constructors get stricter rules than plain functions (an operator mark may follow the same pattern later).
   - **The sugar:** `Q1 … Qn T(args)` in the place of a function, where `T` is a type or a qualifier, is a call of the one constructor in the top-level namespace `T` that returns a `T` with the given qualifiers and takes the given arguments. Exactly one must fit; a constructor set in which a call could fit two is refused at declaration, and the choice is defined so that ambiguity is well-defined. When `T` is a qualifier (`Heap`, `Good`), "returns a `T`" means returns a type `S` carrying the qualifier `T`, so any qualifier can serve as the base of a construction (`Good(t)`, `Heap(…)`).
   - **Names:** `new`, `empty`, `mut_new`, `mut_empty` (so `List(1, 2)` is `List.new`, `List<Int>()` `List.empty`, `Mut List(1, 2)` `List.mut_new` with `NonEmpty`, `Mut List<Int>()` `List.mut_empty`). Decision 5's single `List.mut(...elems)` is withdrawn; existing `List(…)` / `Mut List(…)` spellings stay the language.
   - **Imports:** importing a type `T` from a module brings every exported function of `T`'s namespace with it, which makes ambiguous constructors hard to write by accident; where a call could still fit two, the user writes the full name.
   - **Choosing a constructor (user, 2026-12-17, option (b)):** the written qualifiers name a namespace path inside `T`, not a property of the return type. `Q1 … Qn T(args)` calls a constructor in the namespace `T.Q1…Qn`, the qualifiers read in any order: `List(1, 2)` is `List.new`, `Mut List<Int>()` is `List.Mut.empty`, `Heap(3, 1)` is `Heap.new` (its author puts it in `Heap`'s own namespace though it returns a `Mut List`), `Mut Heap(3, 1)` and `NonEmpty List(1)` are errors (no `Heap.Mut`, no `List.NonEmpty`). The names are `T.new`, `T.empty`, `T.Mut.new`, `T.Mut.empty` (replacing `mut_new` / `mut_empty` above). Rules: (1) constructors live only in the module that declares `T` (the type or the qualifier); (2) the path after `T` is a set, so `List.Mut.NonEmpty` and `List.NonEmpty.Mut` are one path and declaring both is refused; (3) a constructor returns a `T` (or a type carrying the qualifier `T`) with every qualifier of its path, and may add more (`List.Mut.new` returns `NonEmpty Mut List`); (4) within one path, constructors are chosen by their arguments as function overloads are ([fn-overload-rank], same arity allowed when the types tell them apart), and a pair a call could fit with no single most specific is refused at the declaration; no fit is an error listing the forms that exist.
   - **Confirmed (user, 2026-12-17): one rule for constructors and functions.** Ranking inside a path picks the more specific constructor, so with `List.new<T>(first: T, ...rest)` beside `List.from_array<T>(xs: Array<T>)` in one path, `List(arr)` calls `from_array`. If it bites, the rule changes for functions and constructors together.

12. **Hard stop 2 and the open questions, answered (user, 2026-12-17).** The migration tool's dry run is approved. `range` keeps `step: Int = 1` (`range(5, 0)` is empty; P6b hand-checks the 14 calls the tool flags). The parser accepts dotted heads on `comptime fn` (`comptime fn Struct.cmp<T is Struct>`). The two colliding table rows (`append` → `append_char`, `index_of` → `index_of_from`) merge with their private platform fns where the wrapper only forwards (the platform fn takes the public name), else the private one is renamed. Renames of functions the compiler names (`arg_or`, `arg_or_manifest`, `pow` for `**`, `pool`, `slice`) go ahead with a compiler edit in P6b. Handler methods in an effect's namespace (Q-J (b)) are their own package, P4b, before P6b. `n /2` stays an error (an operator's spacing is symmetric). `a/in` is left as it is. `import m.peek as look` aliases the whole set (flat and namespaced).
   - **Q-U (user, 2026-12-17): constructors reach bare names like any namespaced function, (a).** No exception: with `fn empty() -> Bool` in scope, `empty()` ranks against `List.empty`, `Set.empty` and the other constructors in scope (an ambiguity is an error naming them, written apart by the full name). Revisit if it bites in practice.
   - **A module and a same-named function (revises Q-R):** a module `m` that has a sub-module `m/k` and also declares a top-level function `k` is an error, reported at the function. So `import m/k` can never mean both, and no warning is needed. Decision 3's trailing `/` still marks a module where one is meant (`import m/k/`, `by auto/`). Checked 2026-12-17: no module in lib/, examples/ or modules/ has such a pair.

13. **After P4b and P4c (user, 2026-12-17).**
   - **Constructor names are `new` and `new_empty`** in each path (Q-U (a) stands): `List.new`, `List.new_empty`, `List.Mut.new`, `List.Mut.new_empty` (the `Mut` lives in the path, so no `new_mut`), and the same for `Map`, `Set`, `SortedSet`, `SortedMap`, `Deque`, `Str`, `Heap`. A user's `fn empty()` then meets no std constructor. Replaces decision 11's `empty`.
   - **`send fn` methods may be written in an effect's namespace** in a handler, as any handler method can (no exception): the actor and mixed lowerings on both backends key members by effect and member. A package of its own.
   - **Namespace blocks and dotted namespaces are one domain** and collide with each other; a type declared inside a `namespace` block takes constructors like any other type (`constructor fn Shapes.Pool.new`), its owner read as the longest prefix that names a declared type or qualifier.
   - The constructor ambiguity check stays cautious (parameter types and arities, not `canbe` bounds); a key such as `Foo_Bar` that could mean the type `Foo_Bar` or the qualifier `Foo` on `Bar` stays refused as ambiguous.
   - **`message[E]` stays as it is** (user, 2026-12-17): its arms are already named `Inventory.Reserve` in the effect's namespace; naming the union itself (`Inventory.Message`) is left for the user to reconsider later.
   - **The type-call key becomes a structured path** (replacing the flat `Mut_List` string), so the sugar parses on a namespaced type (`Mut Shapes.Pool(…)`) and the `Foo_Bar` ambiguity disappears; the constructor owner is the longest prefix naming a declared type or qualifier.

14. **No member bodies on types (user, 2026-12-17).** Structs, named unions and `platform`/`intrinsic` types hold no member bodies: a struct's body is its fields, a union's declaration its arms and obligations (`: Eq<self> by auto` stays), and every function or refinement about the type is written at the top level with a dotted head (`fn Json.to_str(json: Json) -> Str`; `operator fn` is a later follow-up, so plain `fn` for now). A qualifier's body holds only its `qualifies` function; everything else in it moves out (`fn Even.half`), which also retires N3's qualifier-body-plus-namespace error. Effect and handler bodies stay as they are.
   - **Namespace blocks are the only bodies that define names**, and their members are defined only inside the block: a dotted head names a type, a qualifier or an effect (its first segment, resolved where the head is written), never a namespace block, so `constructor fn Shapes.Pool.new` outside `namespace Shapes` is refused and written as `namespace Shapes { constructor fn Pool.new(…) }`. References still dot in from outside (`Shapes.Pool { n: 1 }`, `Mut Shapes.Pool(3)`, `import geo/Shapes.Pool`). This replaces decision 13's longest-prefix owner rule.
   - **A refinement outside a body** is a top-level `refn` (today refused) with the type's trust: legal only in the file that declares the type it is about ([qual-refn-type]) or the qualifier whose claim it states ([qual-refn-scope]).
   - **One name, one declaration kind (user, 2026-12-17):** a struct, a union, an opaque type, an effect, a qualifier and a type alias of one name in one module (or one `namespace` block) are refused: each is a namespace, so two of them would be one namespace with colliding members (`struct Pool` beside `effect Pool { fn go() }` and `fn Pool.go()`). Built in P4f.
   - **After P4f (user, 2026-12-17):** a dotted head inside a `namespace` block names a type, qualifier or effect declared in that block; one whose first segment names an outer declaration is refused (`namespace Shapes { fn Person.height(…) }` with `Person` outside: "write `fn Person.height` at the top level"). A type, qualifier or effect defines an implicit namespace, which conflicts with an explicit `namespace` block of the same name at the same level (`struct Pool` beside `namespace Pool { … }` is refused; the convenience is dropped).
   - **Importing a type brings everything in its dotted namespaces**, nested ones included (`List.Mut.new`, `IntBuffer.Idx.get`), with a test.

15. **After P4d (user, 2026-12-17).** `replyto` and a self-send name a dotted method's effect as a call does when two send methods of a handler share a base name: `replyto Ask.arrived(out)`, `Ask.arrived@self(…)` (`k@self` is one of the `@` forms that stays); a base name with one method keeps its short form. A flat plain `fn bump` that would serve an effect's `send fn bump` is refused (`handler-member-ns:send`), as the dotted form already is. A `namespace` block beside an actor effect of the same name is refused by decision 14's block rule (it would collide with the effect's message namespace). Built in a small package P4d2, after the let/arm-tag fix and P5c.

16. **A module named on its own always ends with `/` (user, 2026-12-17; generalises decision 3, revises Q-R (A) and decision 12's clash rule).** Wherever a module stands alone (an import, a `by` clause, a doc link), it is written with a trailing `/`: `import std/json/`, `import shop/list/`, `by auto/`, `[std/json/]`. An unmarked last segment is always a member: `import shop/list` is the function (or type, or namespace) `list` of module `shop`, never the module. A module followed by a member needs no extra mark (`seq/map(xs, f)`: the `/` before `map` says `seq` is a module). So Q-R (A)'s fallback (member if one exists, else the module) goes, and decision 12's error for a module with both a sub-module `m/k` and a function `k` goes too: the two are told apart by how they are written. Built in a small package P4g before P6a; the old unmarked whole-module import stays accepted until P8a (Q-F), where it becomes an error naming the `/` form; the migration tool rewrites the imports (about 334 whole-module imports of std modules in the repository, plus user modules).

17. **Stamped functions live in the type's namespace (user, 2026-12-17).** What an obligation's `by` clause stamps for a type goes into the type's implicit namespace: `struct Point : Ordered<self> by auto/` stamps `Point.cmp` (with `Point.eq` and the others it derives), reached bare as `cmp(p, q)` like any namespaced function. A written `fn A.hash(…)` beside a stamped `A.hash` is the stamped-and-written duplicate error again, under full names. `fn Direction.eq(…)` on a literal union (`type Direction = "n" | "s"`) is an ordinary function about the union (the body-era `union-arm-home:foreign-arm` refusal is not restored). Built in package P4h before P7c.

18. **No `@` left: handlers call their own members by default (user, 2026-12-17).**
   - **A bare call inside a handler reaches the handler's own member first:** `k(args)` with a member `k` calls it inline, in the current activation; otherwise the name resolves as today (effects in scope, then functions).
   - **A dependency may be named, and must be when the handler implements the same effect** (interception): `handler Loud [inner: Greeter] for Greeter { fn greet(name: Str) -> Str { return "${inner.greet(name)}!" } }`. An unnamed dependency of an effect the handler implements is an error naming the fix, since a bare `greet(name)` inside `greet` now means the handler's own member (it would otherwise silently become recursion). Named dependencies also tell two instances of one generic effect apart. `Greeter.greet()` keeps its meaning (choosing between effects' members).
   - **`self.k(args)` is a send to the handler's own mailbox** (finish this activation, then run `k`; was `k@self(args)`); `self.(Ask.arrived)(…)` where base names are shared (was `Ask.arrived@self(…)`); in a `use`-bound handler it is the inline call.
   - **`self` as a value is the handler's own address under all its actor faces**, `eff[F1, …, Fn]`, which by set-subsumption fits wherever one face is wanted (`registry.join(self)`), with `self[Face]` the existing projection; plain faces are not in it, a handler with no actor face has no `self` value, and using `self` makes a handler spawn-only (was `self@Face`).
   - **`name@[site](…)` is `[site]/name(…)`** (and `[site canbe self]/name(…)`).
   - So Salvo has no `@`. Built in package P8c, after P8b.
   - **Hard stop 3 passed (user, 2026-12-17):** P8b rewrites the 226 data programs and 3 examples the uniqueness rule refuses (per-type overloads to `Type.fn`, claim-refined pairs to claim namespaces per decision 8, arity-only pairs renamed, tests that only test overloading deleted and listed), changes `iter fn`'s desugaring to `XIter.next` / `X.iter`, gives the aws codegen and std's random test annex per-type namespaces, makes [fn-unique] unconditional and removes the switch.

19. **After P8c (user, 2026-12-17).** A bare call of a handler's own `send fn` schedules it, as a plain call of a free `send fn` does ([actor-free-send-fn]): an enqueue on the actor's mailbox when spawned, inline when `use`-bound, the same as `self.k(…)`. `self.k(…)` names the handler's own member `k` of any kind (a plain member inline, a send member scheduled). A bare `k(…)` where both a handler member `k` and a function `k` are in scope is an ambiguity error naming `self.k(…)` and `module/k(…)`. An own call inside a lambda stays refused (`handler-own-call:in-lambda`). Built in package P8d, before P9.

**Open questions these decisions raise** (added to section 7 as Q22–Q27):

- **Q22. The constructor names.** `List.new` / `List.empty` / `List.mut` / `List.mut_empty`, or `List.of(...)`, `List.mut_of(...)`, `Mut.list(...)`? The same scheme for `Map("a": 1)` (today a call with key-value arguments), `Set`, `SortedSet`, `SortedMap` and `Mut Str`. Rust's `Vec::new()` / `vec![…]` and Kotlin's `listOf` / `mutableListOf` are the prior art.
- **Q23. Provenance type-functions.** `fn Good<T>(t: T) -> +Good T` establishes a claim; it has no type to be a namespace of except the qualifier itself. Options: `Good.new(t)` (the qualifier as a namespace), a lowercase `good(t)`, or a different way to establish a provenance claim.
- **Q24. Type qualifiers on a constructor's result.** `Mut` is a type qualifier, so `List.mut(…)` encodes it in the name. Is that the pattern for every qualifier a constructor can produce (`Heap`, `NonEmpty`), or does a qualifier ever apply from outside a call?
- **Q25. Calling a type-namespaced function through a module.** `std/core/list/List.new(…)` (module path, then the namespace) — confirm the lexer rule (identifier `/` … `/` identifier with no spaces, then `.` members) and that nothing needs a space.
- **Q26. Refinements under unique full names.** *Decided in part (user, 2026-12-17):* a refinement is a matcher over functions, so it stays one-to-many ([qual-refn-match], 2026-10-12): it may match several functions if its author wants that. Its target is written as a call writes a name, any suffix of a full name, and a namespace in it only narrows the functions it considers: `refn replace(…)` considers every visible function whose full name ends in `replace` that passes its gate, `refn Deque.replace(…)` only those in `Deque`, `refn IntBuffer.Idx.replace(…)` one. `@module` on a refn goes with the other module selectors. No one-to-one pairing is needed, and [qual-refn-docs] merges a refinement's doc into each function it matches, as today. *Uniqueness, decided (user, 2026-12-17):* refinements need no uniqueness rule and have no full name of their own. Uniqueness exists for functions because a name is how one is referred to (a value, an argument, an implicit override); a refinement is never referred to: it is not a value, it is not called, it is opted into through its qualifier ([qual-refn-scope]), all matching refinements apply in no order, and a `+Q`/`-Q` contradiction is already refused at the declaration. Same-name refinements in one owner (the four `refn replace` in `Idx`'s body, `core/index.sv` lines 78–95; `Str`'s two `refn append`, `core/string.sv` lines 91–92) stay as written, told apart by their parameter gates. A refinement would get a name only if a way to refer to one arrives (excluding one on import, a doc link to one, an override). Kept as a lint, like [fn-overload-duplicate]: an owner declaring the same refinement twice (same target, parameters and entries) is an error.
- **Q27. Where a claim namespace sits.** *Decided (user, 2026-12-17):* the language does not fix it. A type namespace and a claim namespace may each be top level, and either may nest in the other (`IntBuffer.Idx.get` or `Idx.IntBuffer.get`); which one is used is std's convention, and user code may choose differently. std's convention is decision 8's: the claim namespace at the top level of a module with one receiver (`NonEmpty.first`, `Idx.get`), nested under the type where a module holds several (`IntBuffer.Idx.get`, `LongBuffer.Idx.get`). Still to verify in the plan: that a namespace may be named `Idx` or `NonEmpty` in a module where the qualifier of that name is visible, which a top-level claim namespace needs. *Verified (2026-12-17, NAMING_PLAN.md V1, V2, V6): yes, in the same module and across modules, and either nesting order declares and calls.*

## 2. Salvo today

### 2.1 What a name is, in one paragraph

A module is a file; its name is the file's path under the source root (`main.sv` is `main`, `shop/list.sv` is `shop.list`) [mod-file]. A declaration's own name is one segment [name-dot]. Casing is a rule: types, qualifiers, effects, handlers, namespaces and type parameters start uppercase; values (functions, parameters, fields, variables) and module path segments start lowercase [name-casing]. An uppercase head identifier therefore starts a type path (and, where it names a payload-less tag, a unit struct, or a type-named call such as `List(1, 2)`, a value written with an uppercase name); a lowercase head is always a value, a field, a function or a module segment. The spec's own sentence ("an uppercase-initial head identifier always starts a *type path*", [name-casing]) is stricter than the parser, since `Null` and `Timeout` (payload-less tags) are uppercase-headed values.

Overloads of one name may coexist in one module; two with the same parameter types and return type are a duplicate [fn-overload-duplicate]. A second declaration that is the same union instance as an earlier one, or a subset of its arms, is refused as the same overload [fn-overload-same-union]. A struct's body may declare functions, which are hoisted to module level as ordinary overloads and "travel with the type" [fn-attached]. 

The identity the checker uses for a function stored in a type (`Heap<Person>(cmp@Person)`) is `FnId::Named { name, at, module, qualify }` (`qualify` only says whether it prints as `name@module`; **spec**, `crates/salvo-core/src/types.rs` line 312 [cmp-carry]): two overloads of one name in one module have the same identity, and the overload is picked by the slot's function type (`written_declaration`, from the repo notes; I did not re-read that function).

### 2.2 The inventory

Every row is a way a name is written or qualified today. "Suffix rule" says whether a shortened form is accepted.

| # | Form | Example | Separator | What it selects | Suffix rule | Mark | Gap today |
|---|---|---|---|---|---|---|---|
| 1 | Bare call | `size(xs)` | none | all visible `size` overloads compete; types decide [fn-overload-rank] | n/a | run | An ambiguity is an error with remedies named. |
| 2 | Uniform (dot) call | `xs.size()` is `size(xs)` [fn-uniform] | `.` after a **lowercase** value | same as row 1 | n/a | spec | A field or effect member of the receiver shadows (warning) [fn-member-call]. |
| 3 | Module selector on a call | `size@core.list(xs)`, `xs.size@list()` | `@` then lowercase path | overloads declared in that module [fn-overload-at] | **yes**, any unambiguous trailing part of the module path [mod-suffix] | run (ambiguity message), spec (suffix) | Names a module, not a declaration. Two overloads in one module stay indistinguishable without an expected type. |
| 4 | Module selector as a value | `apply(tag@main, 1)`, `show(size@list)` | same | the overloads of that module, then the expected type [fn-value-select] | yes | run | Same as row 3. |
| 5 | Type selector | `cmp@Person`, `Heap<Person>(cmp@Person)` | `@` then capitalized type | the fn **declared on** that type, in its body or by fulfilling its obligation [fn-attached] | no | run | Refused for a function declared elsewhere: "declared in the type's own file". |
| 6 | Effect selector | `close@Fs(h)`, `h.close@Net()`, `to_str = to_str@Fmt`, `next_random@Random<Int>()` | `@` then capitalized effect | members of that effect alone [effect-at] | no | spec | `m@E` as a value only at a fn-typed position. |
| 7 | Actor self-send | `k@self(args)` | `@` then the word `self` | a `send fn` of the enclosing handler [actor-self-send] | n/a | spec | `self` is a contextual keyword; a module named `self` is unreachable by `@`. |
| 8 | Handler address | `self@Face` | `@` then a face type | the enclosing handler's own address as that face [handler-init] | n/a | spec | |
| 9 | Mint target | `replyto k@module(…)` | `@` then module | a `send fn` of that module [task-mint] | yes | spec | |
| 10 | Comptime site selector | `eq@[site](a, b)`, `eq@[site canbe self]` | `@` then `[site]` | the function the stamping site sees [comptime-site-self] | n/a | spec | Only inside a comptime template. |
| 11 | Comptime module selector | `append@string(out, ", ")`, `[to_json@json(t.[field])]` | `@` then module | as row 3, inside templates | yes | spec | |
| 12 | Refinement scope | `refn add@core.list(list: Mut List<T>, …)` | `@` then module path | scopes which candidates a refinement matches to that module [qual-refn-match] | yes | spec (`parse_refn`, parser line 2720) | A refn without `@` matches every overload that fits its parameter list. |
| 13 | `rename fn` | `rename fn label_small = label(n: Small Int)` | `=` | gives **one overload** a new name; the overload leaves the old name's candidate set [fn-rename] | n/a | spec | Module-level or block-scoped, not importable; cannot single out one of a set that differs only in return type; the parameter list repeats names and types. |
| 14 | Namespaced free fn, call | `Shapes.area(s)` | `.` after an **uppercase** namespace | the fn of that flat key [mod-namespace] | no | run | **No value form** (row 15); **not found by a bare name or a dot call** (G8). |
| 15 | Namespaced free fn, value | `let h = Shapes.area` | | | | run | **Refused**: "no variable or function named `Shapes` is in scope". |
| 16 | Namespaced type | `Shapes.Sq { side: 2 }`, `Environment.Id` | `.` | a type of the namespace [name-dot] | **only through the leading-dot shorthand** (row 17) | run | By design (docs/language/Modules.md, "referred to as `X.Thing`, inside the namespace as well as outside it"): inside the namespace members are written in full too, and `fn area(s: Sq)` is "unknown type `Sq`" (**run**). |
| 17 | Leading-dot shorthand | `is .S`, `return .S { value: v }`, `let s: Shape = .Sq { side: 1 }` | `.` with no head | a namespaced type by a **suffix** of its path, resolved against the **expected type's** shape [mod-namespace] | **yes** (a different rule from row 3: a path suffix of a type name, not of a module) | run | Does not apply to union tags: `is .Null` over `type Json = Str Str | Num Int | Null` is "`.Null` matches no arm of `Json`" (**run**). A type-named call `.S(…)` resolves nowhere yet (ROADMAP §0bx). |
| 18 | Tag through its union | `Json.Str "x"`, `Json.Num(3)`, `is Json.Str`, `Stops.Cancelled` | `.` after the union | the arm tag [union-decl-self-qualified] | no | run | `Stops.Cancelled` is always the tag. |
| 19 | Bare tag | `Num`, `Null`, `is Num` | none | the tag when one union in scope declares it; the expected type decides when a type of that name also exists [union-tag-type-or-tag] | n/a | run | Two unions with one tag: `union-tag-scope:ambiguous`. |
| 20 | Type through a module | `Cancelled@errors`, `Bool@std.core.basic` | `@` then module after a **type** name | the type, never a tag [union-decl-self-qualified] | yes | spec | `@` follows an uppercase name here and a lowercase one in rows 3 to 6; the parser tells them apart by casing. |
| 21 | Subset of a union | `Number.(Int \| Long)`, `Tri<Int, Str, Bool>.X`, `Result<Int, Str>.Ok`, `Result.Ok Int` | `.` then arm or `.(…)` | a written subset of a named union's arms | no | spec | |
| 22 | Message arm | `Inventory.Reserve { … }`, `.Reserve`, `message[Inventory]` | `.` | the struct generated for a `send fn` member; they live in a namespace named after the effect | yes (row 17) | spec | A generated declaration modelled as a namespace member, on purpose (repo notes). |
| 23 | Type-named fn | `List(1, 2)`, `Mut List(…)`, `Map("a": 1)` | none | a function whose name is a type; key `Mut_List` [fn-type-named] | no | spec | A capitalized callee is a type-fn lookup. `Ok(value)` is a tag application when `Ok` is a union tag (row 18) and a type-named call when `Ok` is a provenance qualifier (`Ok<T>`, key `Ok`, [fn-type-named]); which one is decided by what `Ok` declares. |
| 24 | Import | `import shop.list.size`, `import std.time` (whole module), `import env.types.Environment as Env` | `.` | one name (all its overloads), a whole module, a namespace [mod-import] [name-dot-import] | **partly**: the spec says an import writes the whole path [mod-suffix], and also that "import prefixes match module paths exactly or as a leading path" (`import std.core.Str` finds `std.core.string`) [mod-import]; I did not test how far that goes | run (ambiguity), spec | An import names a *name*, with no parameter list, so `as` renames all overloads of it together (inferred from the grammar, not run). **Run (2026-12-17): an import cannot name a function inside a namespace**: `import shop.NonEmpty.first2` is "no module matching `shop.NonEmpty` declares `first2`"; decision 1's `import shop/Person.cmp` needs new work. |
| 25 | `by` clause | `by auto`, `by @auto`, `by auto@mymod`, `by hash@auto`, `by eq@auto` | none, `@` | a module of comptime fns, or one comptime fn [obligation-by] [fn-by] | yes (module part) | spec | A name that is both a module and a comptime fn is refused; the remedies are `@auto` (module) and `auto@mymod` (fn). |
| 26 | Implicit override | `sort(xs, cmp = cmp@main)`, `to_str = to_str@Fmt` | `=` | the value filling one implicit, by the call's own selection [implicit-override] | as the value form | run | The one place a unique name would be most useful. |
| 27 | Fn value by name | `apply(tag, "x")`, `let g: (Int) -> Str = tag` | none | selected by the expected function type [fn-value-select] | n/a | run | `let f = tag` is an error (**run**): annotate, or `rename`. |
| 28 | Slot identity in a type | `Heap<Person>(min_by_age)`, `Heap<T>(?cmp)` | none | a function identity: name plus module, plus the type it is declared on [cmp-carry] | n/a | spec | Overloads of one name in one module share an identity; the slot's fn type picks. |
| 29 | Doc link | `[Person]`, `[split]`, `@see [split]` | `[…]` | a type, qualifier, effect, handler or fn declared in the program | no: `[symbol]` resolves a bare name [doc-symbol-ref]; the spec says nothing of a selector inside brackets | spec | A bare name cannot say which overload. Wiki anchors are `#<kind>-<name>` lowercased, and overloads share a heading. |
| 30 | LSP rename | rename a fn, a tag, a module (from its last segment in an import or an `@module`), a send member | n/a | a declaration by `DeclId`, a module by its path, a test by its name string | n/a | spec [lsp-rename] [lsp-rename-more] | A module is renamed from its last segment only. |
| 31 | Dump notation | `tag(Int)@main`, `show@app.svc`, `greet@Greeter`, `p#{12:9}` | | what the checker chose, written as a unique name | n/a | run (`dump --phase generate-ir`) | Not source syntax. |
| 32 | Emitted names | `<name>__<suffix>_` per overload, `<name>__<module>_` on import collision, Kotlin `Outer_Inner_make`, Rust `EnvironmentId` | | the backend's name for a declaration | n/a | spec [fn-emit-name] [name-dot] | Local to a module, so another module's declarations never rename it. |

**Other naming forms** found by the review and not given a row above: `alias { str, pos } = parsing` and `alias str = parsing.str` introduce a place name rewritten at every use [alias]; the grouped explicit member call `(x.name)(args)` is always a field read, never a uniform call [fn-member-call]; qualifier overloading by subject [qual-overload]; `refn name(…)` without `@` matches every overload that fits; `use H with Dep()` binds a handler and `eff[E]`, `message[E]` are type spellings over effects; `import mod.X as Y` rewrites the `X.` prefix for references in the file [name-dot-import]; test names (`test "…"`) are renamed by the LSP [lsp-rename-more]; the comptime reflection names `field.name`, `field.docs`; and the dump's undecided set `describe#{@main, @shapes}` (the `describe` row of Dumps.md's candidate table). None is a way to select one of several functions, so none changes the analysis below. I did not read each of them in the parser.

Not about functions but part of "a name written with a qualifier": qualifier names (`+Good`, `Mut`, `Heap(?cmp)`), roots (`Idx(xs)`, `T in xs`), and comptime splices (`value.[field]`, `t.[index]`). They follow the same casing rule and none is changed by anything below, except that a function identity inside `Heap<Person>(…)` is row 28.

### 2.3 Verified gaps

Each of these was run on `target/debug/salvo` built at the time of writing.

**G1. An overloaded function has no spelling as a value when nothing says which.**

The two lines of use below are excerpts from one `fn main`; the declarations are at module level.

```salvo
fn tag(v: Int) -> Str => v { return "int" }
fn tag(v: Str) -> Str => v { return "str" }

fn apply(f: (Str) -> Str, s: Str) -> Str => f, s { return f(s) }

// inside main:
apply(tag, "x")      // run: fine, the expected type picks the Str overload
let f = tag          // run: error, "`tag` is overloaded, so passing it by name is
                     //      ambiguous ... annotate the position ... or give one overload
                     //      its own name with `rename fn <new> = tag(...)`"
```

`tag@main` does not help: it names the module, and both overloads are in it. The only unique name is the one `rename fn` makes, and that name is private to a file or block and repeats the parameters with their names (`rename fn tag_str = tag(v: Str)`, **run**).

**G2. A return-type overload set cannot be singled out by `rename fn`** (**spec** [fn-rename], [fn-overload-return]: "`rename fn` names an overload by its parameter list"). A module-qualified use still needs an expected type: with `fn from_str(s: Str) -> Int?` and `fn from_str(s: Str) -> Bool?` in `shop.list`, `let a: Int? = from_str@shop.list("1")` and `let g: (Str) -> Bool? = from_str@shop.list` compile, and `let b = from_str@shop.list("1")` is refused, asking for an annotation (**run**).

**G3. A function in a namespace is called by its path and cannot be a value.** `Shapes.area(Shapes.Sq { side: 2 })` works. `let h = Shapes.area` is "no variable or function named `Shapes` is in scope" (**run**), though `let c = cmp@Person` works. The call rule is spec'd as a `Field` chain of uppercase segments ending in a lowercase fn name [mod-namespace], and the checker has that path only for calls; I found no value path.

**G4. A module name and a function name share the value namespace at a dot.** A file `main.sv` is the module `main` and also declares `fn main()`. `main.tag(1)` is read as the uniform call `tag(main, 1)` with `main` the function used as a value, and fails with ``no matching overload for `tag(() -> None, Int)` `` (**run**). This is the collision the user named: any `.`-qualified lowercase name in expression position competes with the dot call on a value of that name. The only place a module path is written inside an expression today is after `@` (`size@a.b.c(x)`), where the parser takes every following `.name` as part of the path (`parser.rs` near line 8443), so a field read cannot follow a selector without parentheses. A dot-qualified lowercase name before the function name is not written anywhere, so the collision is latent, apart from this accidental form.

**G5. A generic position with two equally good overloads takes one silently.** With `fn apply_any<T>(f: (T) -> Str) -> Int` and the two `tag` overloads above, `apply_any(tag)` is accepted with no diagnostic. `salvo dump --phase generate-ir` shows the call bound to `tag(Int)@main` with `T := Int` (**run**). The documentation says "no single winner is an error" [fn-overload-ambiguous] and "the unspecified winner" appears only under un-inferred types [type-unknown-lenient]. I did not investigate further; it is recorded here because it is an unnamed overload being picked, which is the topic of this document. It is a candidate defect, independent of the questions below (Q10).

**G6. `.Tag` does not apply to tags.** The leading-dot shorthand names namespaced types (row 17). Tags are not namespaced types, so over `type Json = Str Str | Num Int | Null`, `is .Null` is refused while `is Null`, `is Num` and `is Json.Str` are accepted (**run**). This is by the spec as written; it is listed because the user described `.` as a shorthand shared by namespaces and arms, and for tags it is not.

**G7. Four different shortening rules.** A module selector accepts any unambiguous suffix of the module path (`@list`). The leading-dot shorthand accepts a suffix of a namespaced type's path, resolved against an expected type. A bare tag or imported name is accepted when exactly one is in scope. An import writes the whole path ([mod-suffix]); [mod-import] also says an import prefix may match a module path "exactly or as a leading path", which [mod-import-module] (2026-09-26) narrowed for whole-module imports (`import std.fs` does not bring `std.fs.mem`). I did not test how far the leading-path matching still goes. Nothing shortens `Shapes.area` or `Json.Str`. The rules are each reasonable alone and do not share a definition.

**G8. A namespaced function is found only by its full path.** With `namespace Shapes { struct Sq { side: Int }; fn area(s: Shapes.Sq) -> Int …; fn twice(s: Shapes.Sq) -> Int … return area(s) … }`, the call `area(s)` is "no function named `area` is in scope", also from inside the namespace, and the dot call `s.area()` is refused too; `Shapes.area(s)` works (**run**). That matches Modules.md ("referred to as `X.Thing`, inside the namespace as well as outside it") and its statement that a whole-namespace import does not flood the scope with bare names. It follows that a namespaced function is not a candidate for a bare call, a uniform call or an implicit parameter of its base name (the last is inferred from the flat key, not run). D makes the bare name reach it, so this is the rule D reverses (Q19). Three nearby facts, all **run**: `namespace List`, `namespace Int` and `namespace Pt` beside `struct Pt` are accepted and `List.zero()` works, so a namespace may be named after a builtin type; a function-only `namespace Json` beside `type Json = Str Str | Num Int | Null` is accepted (the ban in [union-decl-namespace-name] bites type members, not functions); a lowercase `namespace seq { … }` is a parse error ("expected item, found identifier `namespace`"), as [name-casing] has it. *(Superseded in part by decision 14: a namespace block may not share its name with a type, qualifier or effect at the same level.)*

### 2.4 What is not a gap

- Calls are fully covered. The types of the arguments choose, and an unresolved case is an error that names the selectors (`size@shop.list(...)` or `size@std.core.string(...)`, **run**).
- A fn value or an implicit at a position with a known function type is covered: the same `select_fn_value` selection runs for a call, a by-name value and an implicit [fn-value] [call-one]. The user's rule "implicits are lambdas which are automatically selected" holds, and any new spelling must feed that one selection.
- Emission is covered. Each overload already gets a deterministic, unique, module-local emitted name from its explicit parameter types and, where needed, qualifiers, type arguments, implicit names and the return type [fn-emit-name]. The compiler has the unique name; the language has no way to write it.
- Effect members overload within and across effects, and each call records which member it chose [effect-member-overload].

### 2.5 The count of what a change would touch

Rough counts from `grep` over `*.sv` files (Rust-embedded test sources not counted; comment text may be included): `@` selectors in `lib/` 136, `examples/` 5, `crates/` 435; `@[site` 11 in `lib/` and 55 in `crates/`; `name@Capital` (effect or type selectors) 10 in `lib/` and 94 in `crates/`; `rename fn` 4 in `lib/` and 15 in `crates/`. `Upper.Upper` dotted type names: 9 in `lib/`, 922 in `crates/`, and about 150 in `docs/language/`. By a rough scan of top-level `fn` lines, `lib/` (excluding `*.test.sv`) has about 946 top-level functions, of which 271 are members of 86 same-module overload sets in 21 files (`lib/std/core/basic.sv` alone has 21 sets, 88 functions). These numbers size the sweep for options A and B (section 4). Section 2.6 measures the part that matters for D more carefully.

### 2.6 What D would cost in `lib/std`, measured

**Method.** A line-based scratch script (deleted afterwards) read the 52 non-test `.sv` files of `lib/std`: each `fn` head with its modifiers (`export`, `intrinsic`, `platform`, `iter`, `send`, …), the name up to the first `<` or `(`, the first parameter's type, and the column-0 declaration (`struct`, `effect`, `handler`, `actor`, `qualifier`, …) that an indented head sits in. It is not a parser, so a count can be off by a few where a signature or a declaration line is unusual. The rule being costed is Q14 (a): two functions of one module with one base name must differ by namespace, a function in a type's body takes the type as its namespace, and a top-level function has no namespace unless one is written. One function per set may stay un-namespaced, so a set of *n* needs *n − 1* written namespaces. Same base name in *different* modules is not a clash (the module path is part of the name) and is not counted.

| What | Count |
|---|---|
| function heads found | 1,347: 962 top level; 385 inside effect, handler, actor and qualifier bodies (154, 200, 25, 6), plus 2 inside `type Number` (below) |
| `namespace` blocks in `lib/` | none |
| same-module, same-base sets among top-level value-named functions | **86 sets, 273 functions, in 21 modules** (56 pairs, 8 triples, 11 sets of four, 4 of five, 3 of twelve, 2 of six, one of nine, one of sixteen) |
| functions that would need a written namespace (273 − 86) | **187**, 19% of the 962 top-level heads |
| of those: first parameter names a concrete type, so a namespace named after it is mechanical to *write* (`Str.char_at`, `List.get`, `Mapping.next`); about 45 distinct namespaces (`Int` 27 functions, `List` 21, `Long` 21, `Str` 16, `Double` 14, `Float` 12, `TestConfig` 10, `SortedSet` 9, `SortedMap` 9, …) | 148 |
| of those: first parameter is a tuple (arity families: `eq`, `cmp`, `hash`, `to_str` over 2- to 5-tuples; four `gen`) | 21 |
| of those: first parameter is a bare type variable (`std.core.auto` templates, `heap_of`, `deque_of`, `heap.pop`, `println`) | 9 |
| of those: no parameters (`gen()` in `std.test.random`, selected by return type) | 9 |
| of the 148: still clash with another function of the same name on the same first type, so a second namespace or a rename is needed | **43, in 29 sets** |
| functions declared in a **type body** (what Q14 (a) would give a namespace for free) | **2**, both in `type Number` (`std.core.basic` lines 73 and 77: `to_str`, `eq`); none in a struct body. Everything else is top level, including every function on `List`, `Str`, `Int` and the iterator adaptors, because those types are builtin or declared without a body. So under Q14 (a) the 187 are 187 *explicit* namespaces; only Q14 (b) would derive the 148 |
| type-named functions ([fn-type-named]) | 13 heads, 2 clashing sets: `List()` / `List(first, ...rest)` and `Mut List()` / `Mut List(first, ...rest)`, all in `std.core.list` (Q15); `Map`, `Mut Map`, `Set`, `Mut Set`, `SortedSet`, `Mut SortedSet`, `SortedMap`, `Mut SortedMap`, `Mut Str` are one head per spelling |
| `rename fn` in `lib/` | 4, all in `std.core.sorted` (lines 456 to 459): they take the plain `min`, `max`, `first_key`, `last_key` out of the shared name so the `NonEmpty` overloads can delegate to them; under D the plain ones are simply named `min_opt` and so on, and the overloads on one first type that differ by a claim are among the 43 |
| effect-member sets that overload inside one effect | `Streams.read_to` and `Streams.position` (two each, `InStream` against `OutStream`), mirrored in the handlers that implement them |

**Reading the 43 that remain.** They are the overloads that differ by something other than the receiver's type, which D forces apart. From the signatures of the sets in the table above (I read the examples, not all 43; a second regex pass over `lib/std` gave 86 sets and 271 functions in 21 modules, two fewer than the first pass, because of how modifiers before `fn` were read): a **claim on another parameter** (`get(list, index: Int) -> T?` against `get(list, index: Idx(list) Int) -> T`, `swap`, `char_at`; at `std.core.list` lines 303 and 324, 350 and 545, `std.core.string` lines 143 and 165); a **receiver qualifier** (`first(List)` against `first(NonEmpty List)`; `slice(List)` against `slice(Mut List)`, lines 633 and 639, 754 to 780); a **return type or a default's type** (`from_str(s: Str)` five times, returning `Str?`, `Int?`, `Long?`, `Double?`, `Bool?`, `std.core.string` lines 434 to 450; `arg_or` and `arg_or_manifest` five times each in `std.test`); and an **arity** (`range`, three overloads on `Int`). The receiver-qualifier cases have a natural namespace if the namespace may be a whole type spelling (`NonEmpty List.first`, `Mut List.slice`; Q16). The return-type cases have one too, the type produced (`Int.from_str`, `Bool.from_str`), which is also Roc's spelling (section 3.8). The claim cases have none: one of the two gets a new name (`get` and a second name), which is a loss of the "one name for a precise and a checked version" idiom, and the cost D adds that nothing else here does.

**What this does not measure.** Cross-module overload sets (for example the many `to_str` of different modules) need nothing. The `.test.sv` files, `modules/aws`, `examples/`, `crates/**/tests/**/*.sv` and the std host files in `lib/platform/` were not scanned, and whether the host files refer to emitted function names that a namespace would change is not examined (section 8).

## 3. Prior art

Each language is shown on the same four things: how a function is named in full, how a shorter name is accepted, how two functions with one base name are told apart, and how a function is used as a value. **Source** marks what was fetched in this session; "unverified" is in section 8.

### 3.1 Koka

**Source:** [Koka book](https://koka-lang.github.io/koka/doc/book.html) (lexical section and tour), [what's new](https://github.com/koka-lang/koka/blob/dev/support/vscode/koka.language-koka/whatsnew.md) (v3.0.1 to v3.2.x), [Principal Type Inference under a Prefix](https://www.microsoft.com/en-us/research/publication/principal-type-inference-under-a-prefix/) (the formalization of its static overloading), the technical report ["Syntactic Implicits with Static Overloading"](https://www.microsoft.com/en-us/research/wp-content/uploads/2025/11/implicits-tr-v6.pdf) (PDF, not readable by my fetch tool; known from its listing and the release notes).

What the sources say:

- **Qualified names are prefixed with a module path, and "module paths can be partial as long as they are unambiguous".** The book's lexical grammar gives `core/map` and `std/core/(&)` as examples. The separator is `/`.
- **Dot is sugar for the first argument.** `s.encode(3)` is `encode(s, 3)`; the book says this does not select a method of `s` (book, "Dot selection"). Identifiers may contain `-` (`visit-left`), with a restriction on where a dash may stand.
- **Overloading is static and type-directed.** The tour says the program is ambiguous without an annotation where `map` is defined for both lists and strings. The static overloading is the subject of the "Principal Type Inference under a Prefix" paper.
- **Locally qualified names** were introduced in v3.0.1 "to always be able to refer to (overloaded) identifiers explicitly", and extended in v3.2.0 to parameters and local values and functions. The release notes show the qualified spellings `list/show` and `int/show`.
- **Implicits** (v3.2.0): resolution must give a unique solution but takes scope into account (an inner declaration is preferred); an implicit "can be passed as a regular argument", as in `[1].println(list/show)`; `_` eta-expands, as in `list/show(_, int/show(_))`. Qualified names are how an implicit is named explicitly.

- **Lexing.** The book's lexical grammar says all white space is explicit and not implied between juxtaposed symbols, and defines `qvarid ::= modulepath varid` with `modulepath ::= varid / { varid / }`. So a lowercase word, `/`, and another word with no spaces between them is a qualified name, and division of two variables needs spaces (`x / y`); I infer that from the grammar and did not test the compiler. The same grammar lists `/` among operator symbols. Identifiers may contain `-` and `_` (so `n-x-1` is illegal and `n-x - 1` is an identifier minus one). Type constructors are qualified the same way (`qconid ::= modulepath conid`).

**Koka's own library, read in this revision.** The standard library declares a function with a local qualifier when it needs to. In `lib/std/core/list.kk` the list functions are plain (`pub fip fun map(xs : list<a>, ^f : a -> e b) : e list<b>`, line 217), and a second `map` in the same module carries a qualifier: `pub fun string/map( s : string, f : char -> e char ) : e string` (line 583). Other qualified declarations in the same files: `pub fbip fun maybe/head( xs : list<a> )` (line 23), `pub fun range/list( lo: int, hi: int )` (66), `pub fun concat/join( xs : list<string> )` and `pub fun joinsep/join( xs : list<string>, sep : string )` (457, 465), and in `string.kk` `pub fun sep/split( s : string, sep : string )` and `pub fun splitn/split(…)` (206, 211). Three things follow. (1) The qualifier is **author-chosen and not always a type**: `string/` and `maybe/` are types; `range/list` names what builds the list; `concat/join` and `joinsep/join` are variant labels. (2) The module path is the primary namespace, and the local qualifier appears only where a base name repeats inside one module, which is the model of D and of Q14 (c). (3) The qualifier is written before the base name with the same `/` as a module path. Source: [`list.kk`](https://raw.githubusercontent.com/koka-lang/koka/dev/lib/std/core/list.kk) and [`string.kk`](https://raw.githubusercontent.com/koka-lang/koka/dev/lib/std/core/string.kk) on the `dev` branch, fetched 2026-12-16. Not verified: whether the compiler *requires* a qualifier for a second same-name declaration in one module, and the semantics of `samples/basic/qualifiers` (the release notes point to it; its path returned 404).

```koka
// Unverified as a program; each form is quoted or paraphrased from the pages above.
val s = [1,2,3].println(list/show)   // implicit passed as an ordinary argument
val t = core/map(xs, f)              // partial module path (book's example: `core/map`)
val u = s.encode(3)                  // dot: encode(s, 3)
```

**Assessment.** The dot being spent on first-argument sugar is probably why `/` carries qualification (my reading; the sources do not say). The part that matters for Salvo: (1) the qualifier narrows the candidate set and the types still choose among what is left; (2) the same spelling serves a call, a value and an implicit argument; (3) the separator is not the dot, and spacing tells qualification from division. Salvo already has a spacing rule of the same kind: [syntax-space] decides `f(x)` against `f (x)` and `Valid(1, 2)` against `Valid (1, 2)` by whether tokens touch (`Parser::touches_prev`), so a touching rule for `a/b` is parser-decidable and has precedent. What it would cost is a change of meaning for any existing tight `a/b` division, which I did not count.

### 3.2 Lean 4

**Source:** [Lean reference, Namespaces and Sections](https://lean-lang.org/doc/reference/latest/Namespaces-and-Sections/), [Function Application](https://lean-lang.org/doc/reference/latest/Terms/Function-Application/) (generalized field notation).

- Names with periods are hierarchical: all but the last component is the namespace. Namespaces group definitions and are **orthogonal to modules**: a module may contain names in any namespace.
- `namespace Nat … def seventeen …` declares `Nat.seventeen`; `def Nat.half` is a declaration with a dotted name (both appear in the reference's examples).
- **Generalized field notation:** `e.f` is "roughly short for `T.f e`" where `T` is the head constant of `e`'s type: the identifier after the dot is looked up in the namespace of the term's type (and, if absent, of what the type unfolds to); `e` becomes the first explicit argument whose type fits.
- `open` brings a namespace's names into scope, with `hiding`, `renaming` and a restricted form; `export` re-exposes names under the current namespace; a name in the current namespace wins over `open` ones.
- Two definitions of one full name in one namespace are not allowed (`Json.eq` is one definition). Ambiguity arises between names reachable through several `open`s. I believe Lean elaborates each alternative and keeps those that type-check, reporting an ambiguity when more than one does; I did not find that in the pages I fetched (unverified).

```lean
namespace Json
def eq (a b : Json) : Bool := …
end Json
-- j.eq k          -- generalized field notation: Json.eq j k
-- Json.eq j k     -- the full name
```

**Assessment.** Lean's `.` serves modules-as-namespaces, types-as-namespaces and field access, and is resolved by the value's type, with no overloading to compete. That works because a Lean name is unique by construction. Salvo's dot call (`x.f(a)` is exactly `f(x, a)` with all visible `f` competing [fn-uniform]) is Koka's rule, not Lean's. Adopting Lean's would mean a dot call looks first in the type's namespace and then falls back, which is a second rule for a call and conflicts with the user's "one rule for every spelling of a call". Salvo already has Lean's other half: `namespace Person { fn cmp … }` puts a function under a capitalized path (`Person.cmp(a, b)` works today, **run**, section 2.3 G8), and a namespace may share a type's name. What Salvo lacks is Lean's *use* of it, the dot call through the receiver's namespace, and the bare-name reach that D wants. That is Q18 and Q19. *(Superseded in part by decision 14: a namespace block may not share its name with a type, qualifier or effect at the same level.)*

### 3.3 Rust

**Source:** [Rust reference, call expressions: disambiguating function calls](https://doc.rust-lang.org/reference/expressions/call-expr.html).

Paths use `::` (`std::collections::HashMap`), `use` imports a name or renames it (`use a::f as g`). "All function calls are sugar for a more explicit fully-qualified syntax", needed where two traits supply the same method name: `the call form that names the trait, in the shape `Trait::method(&x)` or `<Type as Trait>::method(&x)`. The reference's example has two traits with a `print` method; the extract I read stopped before the calls, so the exact lines are not quoted. A function is a value by its path (`Type::method`, `Trait::method`), and a path with an ambiguous trait method must be qualified.

**Assessment.** Rust names the declaration by its path and breaks ties with a qualified path that adds the *source of the method* (the trait). Salvo's `m@E` and `cmp@Person` are the same idea with the source after the name.

### 3.4 OCaml and Haskell

**Source:** unverified (standard module-system behaviour, not re-fetched). OCaml: `List.map`, `M.f` after `module M = Foo`, `let open M in …`, `M.(expr)`. Haskell: `import qualified Data.Map as M` and `M.lookup`; `import Data.Map (lookup)`; an ambiguous unqualified name is an error at the use. Both use `.` for module qualification with an uppercase module name, so the lowercase value never collides with a module; both have no ad hoc overloading (type classes or modules do that job).

### 3.5 Kotlin

**Source:** [Kotlin spec, overload resolution](https://kotlinlang.org/spec/overload-resolution.html) (fetched 2026-12-16, for the call forms below); the rest is from general knowledge (the reflection page did not fetch).

- **The spec names the same two-way ambiguity and settles it by declaration kind.** It lists "a fully-qualified call without receiver: `package.foo()`" and "a call with an explicit receiver: `a.foo()`" and says that although syntactically similar, "in the first case, `package` is a name of a Kotlin package, while in the second case `a` is a value or a type". For a fully-qualified call the candidate set is every top-level callable of that name in that package, "as a package name can never clash with any other declared entity". I did not test what the compiler does when a local is named like a package (`val kotlin = 1; kotlin.collections.listOf()`), so whether that sentence is a guarantee or a simplification is open (section 8).
- **A member beats an extension of the same name**, and the spec ranks the candidate sets in a fixed order (members, then local, explicitly imported, same-package, star-imported and default-imported extensions) and takes the first non-empty set before looking at argument types ("the callables from set X will be picked despite them being less suitable"). Salvo's [fn-member-call] gives a field or effect member of the receiver the same priority over a function, with a warning.
- **`import a.b.f as g`** renames; **`::f`** is a function reference and for an overloaded `f` the compiler picks by the expected function type (general knowledge, not fetched), which is Salvo's by-name fn-value rule.
- **Backticks** in Kotlin (and Scala) quote *one identifier* so a reserved word or a name with spaces can be used (`` `when` ``, `` fun `a test`() ``). They do not qualify. That matters for D's token: to a Kotlin reader `` `a.b` `` suggests an identifier that contains a dot (section 5.2).

**Assessment.** Kotlin's `::f` rule matches Salvo's fn-value selection by expected type; it has no spelling for "the `f(Int)` overload" other than an annotated expected type, which is Salvo's present state. The package-or-value split is the closest mainstream precedent for the rule in section 5.3, and Kotlin resolves it by *what the leftmost name declares*, never by the argument types.

### 3.6 Swift

**Source:** unverified. Argument labels are part of a function's name: `foo(a:b:)` names a function with labels `a` and `b`, and a reference may write `Type.method(arg:)` or the bare label list to choose among overloads. Overloads by type are allowed and are resolved by context.

**Assessment.** Swift is prior art for naming an overload by the **labels** of its parameters, which is a lighter name than C's type list. Overloads with the same labels and different types are chosen by context or by a typed coercion, which is Salvo's annotation remedy, so Swift is not prior art for C's type-list selector.

### 3.7 Javadoc, Gleam

**Javadoc** (unverified): `{@link Class#method(Type, Type)}` names one overload by its parameter types after a `#`. It is documentation syntax, not code, and shows that a parameter-type list is a workable overload name that people read easily.

**Gleam** ([language tour](https://tour.gleam.run/everything/), fetched 2026-12-16, for the import rule; the rest unverified): `import gleam/list` and the name used afterwards is "the last part of the module name", so `list.map`; modules are lowercase and use `.`; there is no overloading, and labelled arguments are part of the call, not the name. Whether a local named `list` shadows the module at `list.map` I did not check.

### 3.8 Roc

The user asked how Roc handles dot calls and namespacing. Roc changed both recently, so this section separates what the current language reference states from what is proposed, in progress, or only reported second-hand.

**Sources (fetched 2026-12-16).** The language reference: [Static Dispatch](https://www.roc-lang.org/docs/stable/langref/static-dispatch/), [Modules](https://www.roc-lang.org/docs/stable/langref/modules/), [Types](https://www.roc-lang.org/docs/stable/langref/types/) (nominal types, nested types, "Names Inside a `.{ … }` Block"), [Naming](https://www.roc-lang.org/docs/stable/langref/naming/) and [Operators](https://www.roc-lang.org/docs/stable/langref/operators/). The tracking issue [roc-lang/roc#7458](https://github.com/roc-lang/roc/issues/7458). A [gist on why the syntax changed](https://gist.github.com/Anton-4/ed716a285182266fd0dcda9611b5d21f), used only for stated rationale: it says of itself that a model compiled it from the Zulip export and that it was "not completely fact checked", and it is wrong, or out of date, on at least one point (it says the pipe operator was removed; the current Operators page documents `a |> f(b, c)` as `f(a, b, c)`).

**Status.**

- *Settled, in the reference.* The reference banner says it describes Roc 0.1.0. It states that "Roc's only ad hoc polymorphism system is static dispatch", with methods defined on nominal types, and describes the behaviours below.
- *Implemented.* Issue #7458, "Move to Static Dispatch in place of Abilities" (title changed 2025-01-03), carries a collaborator's comment dated 2025-12-30: "This has been implemented in the new zig compiler." The langref examples are in the new syntax (`|x| …`, `match`, parenthesised calls).
- *Replaced.* A February 2025 comment in the same issue proposed `module(a).decode(bytes)` to dispatch on a return type. The current reference instead gives a type variable an uppercase alias inside the body (`Thing : thing`, then `Thing.default()`). When the change happened I do not know.
- *Planned, not built.* Alias modules ("planned for after 0.1.0 and have not been implemented yet", Modules page).
- *Not verified.* What the old compiler's spellings were before the change (`List.map list f`, abilities, `@` wrapping): I did not fetch the old documentation. Whether two members with one name in one `.{ … }` block are an error: the pages I fetched do not say. The rationale that "full overloading/multiple dispatch was rejected on compile-time-performance grounds" is from the gist only.

**What Roc does (reference).**

1. **A method is a function associated with a nominal type**, written in a `.{ … }` block after the type's declaration. The page's example: `Counter := { value : I64 }.{ new : () -> Counter  new = || { value: 0 }  increment : Counter -> Counter  increment = |{ value }| { value: value + 1 } }`. Methods are defined "for a nominal type".
2. **Two call forms, one meaning.** `Counter.increment(c)` writes the type's name, a dot and the method. `c.increment()` "looks at the type of the value before the `.`", and `value.method(a, b)` "is the same as `Type.method(value, a, b)`, where `Type` is the type of `value`". It is decided at compile time; a type with no such method is a compile-time error. Builtins work the same way: `list.len()` calls `List.len`, `name.is_empty()` calls `Str.is_empty`.
3. **The module is the namespace.** "Every `.roc` file is a module." A *type module* is a file with a capitalized name, such as `Url.roc`, that contains the nominal type `Url`; other modules "can't see anything else defined in the top level of `Url.roc`", so what a type exposes is exactly its associated items (functions, constants, nested types: `Url.from_str`, `Url.ParseErr`, `Url.ParseErr.Foo.blah`). A collection of plain functions is a *void module*: `Util :: [].{ public_utility_function : … }`, a type with no values whose only job is to be a namespace. Opaque types (`::`) hide their backing type outside the module.
4. **Casing separates the kinds.** Lowercase names are values, functions, fields and type variables; uppercase names are types and tags ([Naming](https://www.roc-lang.org/docs/stable/langref/naming/)). A qualified function name therefore starts with a type: `Str.is_empty`, `Counter.increment`.
5. **Bare names come from `exposing`.** `import Color` gives `Color.to_str`; `import Color exposing [all, to_str]` gives the bare `all` and `to_str`; `as` renames an import. Only types are imported, and "constants (and functions) are imported by way of the type they're associated with."
6. **Names inside a block.** Within a type's `.{ … }` block a member's plain name refers to that member everywhere in the block, whatever the order. A member that has the same name as a definition outside the block shadows it, and the compiler gives a shadowing *warning* (Types page).
7. **No overloading by argument types.** Dispatch is on the receiver's type only; operators call a method on the *left* operand and require both operands (and the result) to have one type (Static Dispatch page: "Both operands of an arithmetic operator, and its result, all have the same type"). Generic code states what it needs with `where [a.to_str : a -> Str]`: "These aren't interfaces or traits that a type 'implements.' A type just has a method with the right name and type."
8. **A call with no receiver value** (a constructor, `default`) is made through the type's own name (`U64.from_str(b)` in the Operators page's `?` example) or, in generic code, through an uppercase alias of the type variable (`Thing : thing`, `Thing.default()`).
9. **Free functions are not dot-callable.** The pipe covers them: "`a |> f(b, c)` is another way to write `f(a, b, c)`", where `f` is a function's name such as `parse` or `List.map`.
10. **Syntax is wired to method names.** `a + b` is `a.plus(b)`; `==` calls `is_eq`; `for` calls `iter`; number and string literals call `from_numeral` and `from_quote`. Records, tuples and structural tag unions get `is_eq`, `to_hash` and a few more derived; a nominal type opts in with `is_eq : _`.

**Roc and Salvo side by side.**

| | Roc | Salvo today | D |
|---|---|---|---|
| where a function's name lives | its nominal type, in the type's `.{ }` block; one type per module file | the module; a struct body's functions are hoisted to module level; `namespace` blocks are rare (none in `lib/`) | module, then an optional namespace (a type's, or an explicit capitalized one) |
| name unique where it lives | yes by construction (duplicate members: not verified) | no: overloads share a name | yes: one base name per namespace per module |
| what `x.f(…)` searches | the namespace of `x`'s type only | every visible `f`, receiver first, ranked by all argument types [fn-uniform] | every visible `f` matching what is written (Q18 asks whether to narrow it) |
| bare `f(x)` | only through `exposing` | any visible `f` | any visible `f` whose full name ends in `f` (Q19) |
| overloading by argument types | none; generics through `where` constraints | ranked overloads, implicits by type | ranked overloads, across namespaces |
| call with no receiver | `Type.from_str(s)`; alias `Thing.default()` | return-type overloads chosen by the expected type (G2) | `Int.from_str(s)`, or bare with an expected type |
| a plain function used like a method | not possible; `|>` | `x.f(…)` for any visible `f` | same |

**What Salvo would take from it.**

1. **The uniqueness rule itself.** D's "one base name per namespace" is Roc's rule, and Roc's builtins show it in use: `List.len` and `Str.is_empty` are separate functions in separate namespaces that a dot call picks by the receiver. That is the same shape as D's `Seq.map` against `List.map`.
2. **Constructors by the type they produce.** The five `from_str` overloads of `std.core.string` differ only in their return type and are today chosen by an annotation (G2). Under D they become `Int.from_str`, `Long.from_str`, `Double.from_str`, `Bool.from_str`, `Str.from_str`, the spelling Roc uses (`U64.from_str(b)`). A bare `from_str("1")` with an expected `Int?` still resolves by the suffix rule and the return type.
3. **A namespace for functions with no type.** Roc's void module (`Util :: [].{ … }`) is what D's explicit namespace for the iterator `map` is (`namespace Seq { … }`, section 4.4). Salvo already has the form.
4. **A dot call through the receiver's namespace** is Roc's (and Lean's) whole rule. Salvo can take it as the *only* rule, as a first rule with a fallback, or not at all: Q18. Its payoff is predictability and editor completion after the dot; its cost is that a function outside the receiver's namespace is no longer a dot call, and Salvo's uniform call currently lets any visible function act as a method (a user's `names.sort_by_len()` over a `List<Str>`).
5. **`exposing`-style imports** for bare names: `import std.core.seq.List.map` is the Salvo spelling of Roc's `import … exposing [map]` if namespaced functions are not visible bare by default (Q19).

What Salvo would not take: one type per file (Salvo's modules are not organised around a type, and std has none of its functions in type bodies), no overloading (Salvo's implicits, return-type selection and `Idx` claims lean on it), and the pipe operator (the uniform call already covers the case).

**What Roc shows about the backtick question.** In a Roc expression a lowercase head is always a value and an uppercase head is always a type or module, so `list.len()` (value, dot call) and `List.len(list)` (type namespace) cannot be confused, and there is nothing to quote. Roc pays for that with its structure: functions live only in a type's block, modules are organised around one type each, and a plain function is not dot-callable. Salvo's lowercase module names are what make `seq.map(…)` against a local `seq` ambiguous at all. D's namespaces are capitalized (rule 2 of section 4.4), so a qualification written with a namespace, `List.map`, has Roc's property; only the lowercase *module* prefix needs the rule of section 5.3. The same code in both, with the Salvo lines under D (sketch):

```text
# Roc (reference)                         // Salvo under D
names.map(|n| n.len())                    names.map((n) -> n.size())            // dot call, unchanged
List.map(names, |n| n.len())              List.map(names, (n) -> n.size())      // namespace `List`; no quoting
U64.from_str(b)                           Int.from_str(s)                       // the type produced is the namespace
```

**Q18** (section 7) is the choice Roc suggests that the others do not cover: whether a dot call searches only the receiver's namespace (Roc, and Lean's generalized field notation), every visible function (Salvo's uniform call today), or the first and then the second.


## 4. Design options for Salvo

All four designs keep the checker's one selection (`resolve_named_call` and `select_fn_value`, shared by calls, values and implicits) and add or reshape how a **selector** reaches it. Today's `Selector` enum has `Module`, `Type` and `Effect` (**spec**, `crates/salvo-core/src/check.rs` line 361), and `self` and `[site]` are handled beside it. A selector is erased before emission: the checker records which declaration a call chose (`Checked::calls`, `Checked::fn_values`) and a backend reads that, never the selector text. So none of the designs below needs a change in a backend unless it adds a *declared* name (B's `fn Person.cmp`, or D's if Q20 (b) is chosen and the emitted name changes with the namespace). (The LANGUAGE_SPEC text of [fn-rename] still names `renamed_calls`, which no longer exists in `crates/`; renames now live in `resolve.rs` and `scope_ids.rs`. That is a stale spec sentence, not part of this proposal.)

### 4.0 The test cases

The same seven cases are written in each design (D's are in 4.4). They are the ones that fail or are awkward today.

| Case | Setup |
|---|---|
| T1 | Two overloads in one module: `tag(Int)` and `tag(Str)`; take one as a value with no expected type. |
| T2 | Two modules, `shop.list` and `std.core.string`, each with `size(Str)`; use one as a call and as an implicit override. |
| T3 | A function declared on a type (`cmp` on `Person`) used as an implicit override and as a slot identity. |
| T4 | Effect members: `close` on `Fs` and on `Net`, as a call, in dot form, and as a value. |
| T5 | A tag and a type of one name: tag `Cancelled` of `Stops`, struct `Cancelled` in module `errors`. |
| T6 | A `by` clause: module `auto` and comptime fn `auto` in `mymod`. |
| T7 | A local value `json` and a module `json` with `eq`: the dot-call collision. |

### 4.1 Option A: Koka-like unique qualified names

**The idea.** Every declaration has one **full name**: module path, then any namespace or type qualifier, then the base name. A reference may write any trailing part of the full name. A part that matches more than one declaration is narrowed by the types; if it still matches more than one, the use is an error naming the remaining full names. Two functions of one module with one base name have different full names because they carry a **local qualifier**. The separator is a parameter of the design (section 5); the examples use `/` for Koka's sake and then show `.`.

**How an overload gets a unique name.** Three variants:

- **A-author: the author writes a local qualifier on each of the overloads** (Koka's locally qualified names, as far as I could verify them). Sketch: `fn int/tag(v: Int)`, `fn str/tag(v: Str)`. Cost: 185 of the declarations in `lib/` would need one (271 functions in 86 sets, minus one unqualified per set; section 2.5), and every std overload set would need author-chosen names (`to_str`, `eq`, `cmp`, `hash`, `size`) that today are nothing but their types.
- **A-derived: the qualifier is derived from the first parameter's type name** (the type, namespace or union it is "on"): `tag(Int)` is `Int/tag`, `tag(Str)` is `Str/tag`. Cost: no author work for the common case, but two overloads with one first parameter (`eq(Json, Json)` and `eq(Json, Str)`) still clash, and a function whose first parameter is generic (`size<T>(List<T>)` is `List/size`, `eq<T>(a: T, …)` has no type) needs another rule.
- **A-signature: the unique name is the base name plus the explicit parameter types**: `tag(Int)`, `tag(Str)`. This is C's selector (4.3). It needs no author-written name and is unique by rules the compiler already enforces ([fn-overload-duplicate], [fn-overload-same-union], return type for the return-overload sets).

**Test cases in A (sketch, with `/`).**

```salvo
// T1: unique names by local qualifier (A-author)
fn int/tag(v: Int) -> Str => v { return "int" }
fn str/tag(v: Str) -> Str => v { return "str" }
let f = str/tag                      // no annotation needed: the name is unique

// T2: modules are qualifiers; any suffix that is unambiguous
size(s)                              // all `size`s compete; types decide; ambiguous here
list/size(s)                         // ambiguous too if `std.core.list` has one: a longer suffix
shop/list/size(s)                    // unique
show(shop/list/size)                 // `show(f: (Str) -> Int)`: a fn value is the same name as a call's
to_str = Fmt/to_str                  // an implicit override is the same name again

// T3: a function on a type; the type is a qualifier
Heap<Person>(Person/cmp)             // the slot identity is a full name

// T4: an effect is a qualifier of its members
Fs/close(h)                          // call
h.Net/close()                        // dot form: qualifier attaches to the name
to_str = Fmt/to_str                  // value

// T5: tag and type: the qualifier decides
Stops/Cancelled                      // the tag (union as qualifier)
errors/Cancelled                     // the type (module as qualifier)

// T6: by
by auto                              // module `auto` and fn `auto` still clash...
by @auto                             // ...so a kind marker survives, or the fn is `mymod/auto`

// T7: dot and slash do different jobs; the collision is gone
json/eq(a, b)                        // module `json`
json.eq(b)                           // dot call on a value `json`
```

**What happens to the existing forms in A.**

| Today | In A |
|---|---|
| `name@mod` | `mod/name` (qualifier before the name); `@` disappears for modules |
| `name@Type`, `name@Effect` | `Type/name`, `Effect/name` |
| `name@self` | stays, or `self/name` (the user decided on a selector, not a receiver, on 2026-09-15 [actor-self-send]) |
| `name@[site]` | stays; a comptime-only selector |
| `Union.Tag`, `Shapes.Sq`, `Inventory.Reserve` | `.` becomes `/` if the separator is uniform (`Union/Tag`), or stays `.` if qualification of type-level names keeps its own character (two separators remain) |
| `.Tag` | unchanged in meaning (suffix with an expected type); would become `/Tag` or stay |
| `rename fn` | unnecessary for naming; still the way to take an overload out of a shared name |
| imports | still fully qualified; `import shop/list/size` or unchanged with `.` |
| `by` | the suffix rule applies uniformly; the module/fn clash needs a kind marker or a different rule |

**The dot-call collision in A.** With `/`, `list/size(xs)` and `xs.list/size()` are both unambiguous: the qualifier attaches to the name and the dot is only the dot call. With `.` as the separator, `list.size(xs)` collides with a dot call on a value `list` (G4), and `xs.list.size()` collides with a field `list` of `xs`. Resolving it needs a rule (section 5: value wins, module wins, or error). The postfix selector `@` exists today precisely so that qualification can attach to a name after a receiver dot (`xs.size@core.list()`, **spec** [fn-overload-at]); a prefix qualifier with `.` cannot do that.

**Backend names.** Unchanged if qualifiers are erased: the backend keeps its deterministic `<name>__<suffix>_` per module [fn-emit-name]. A-author could be tempted to emit the author's qualifier, which would make the generated name depend on author choice; the existing rule ("a name never changes because another module gained a declaration") argues against it.

**LSP and errors.** One reference form to complete after (`Type/`, `mod/`, `Effect/`) and to rename. The diagnostics already print `name@module` and `name(Types)@module`; they would print the full name or its shortest unique suffix.

**Cost, in one list.** A new declaration form (A-author) or a derived rule (A-derived), a sweep of ~270 declarations for A-author, a decision on the separator and its collision with division or the dot call, retiring or keeping `@`, and a decision on `Json.Str` (about 920 dotted type names in `crates/`, 150 in the docs, if the type-level `.` also becomes `/`).

### 4.2 Option B: Lean-like type namespaces

**The idea.** The qualifier of a function is the namespace of its type: a function on `Person` is `Person.cmp`; a function on the union `Json` is `Json.eq`; a function of an effect is `Fs.close`. `.` is used everywhere for descent, and a call `x.f(a)` looks through the namespace of the type of `x`.

What B means in Salvo, given what exists: [fn-attached] already makes a function "on a type" by being declared in its body or by fulfilling its obligation, hoists it to module level, and imports it with the type. `cmp@Person` already names it. B proposes the spelling `Person.cmp` for that and optionally a declaration `fn Person.cmp(…)` outside the body.

**How an overload gets a unique name.** The type is the qualifier, so overloads of one function on one type are not separated by B alone: `Json.eq(Json, Json)` and `Json.eq(Json, Str)` still share `Json.eq`. B needs the signature (C) for those, or Lean's answer, which is that there is only one `Json.eq` (different name for the second). Free functions that are not on a type (`size(Str)` in two modules) are not separated either; B has nothing for them. **Assessment:** B names fewer declarations than A or C; its value is in the *spelling* of what is already attached to a type, not in making names unique.

**Test cases in B (sketch).**

```salvo
// T1: not helped: both overloads are on the free-function level
let f = tag                          // still an error without an expected type

// T2: not helped: the qualifier is a type, not a module
size@shop.list(s)                    // unchanged

// T3: a function on a type
Person.cmp                           // value, same as `cmp@Person` today
Heap<Person>(Person.cmp)             // slot identity
sort(xs, cmp = Person.cmp)           // implicit override

// T4: an effect as a type-level namespace
Fs.close(h)                          // call; `Fs` is uppercase, `close` lowercase: a qualified fn
to_str = Fmt.to_str                  // value (today `to_str@Fmt`)
h.close@Net()                        // dot form: has no `.` spelling; stays postfix or becomes `Net.close(h)`

// T5: unchanged
Stops.Cancelled                      // tag
Cancelled@errors                     // type

// T6: unchanged
// T7: no collision: a qualifier is uppercase, a dot on a lowercase head is a dot call
json.eq(b)                           // always a dot call on a value
```

**The dot-call collision in B.** None, by [name-casing]: an uppercase head is a type path and a lowercase head is a value. B uses `.` only after an uppercase name, which is how `Shapes.area(x)` and `Json.Str` already parse. Modules stay out of the dot, so G4 does not arise for a *dotted* form (it remains as the accidental `main.tag(1)` reading).

**What happens to the existing forms in B.**

| Today | In B |
|---|---|
| `name@Type` | `Type.name` (one spelling per concept: the `@Type` selector is retired) |
| `name@Effect` | `Effect.name`; the dot form `h.close@Net()` needs a decision (below) |
| `name@mod`, `by`, imports | unchanged |
| `fn cmp(…)` in a struct body | unchanged; `fn Person.cmp(…)` outside the body is new and would reverse two user decisions: 2026-09-26 ([fn-attached] replaced `fn cmp@Person(…)` with in-body declaration) and 2026-10-31 ([name-dot]: a declaration's own name is one segment; dotted names only through `namespace`) |
| `Heap<Person>(cmp@Person)` | `Heap<Person>(Person.cmp)`; a lowercase last segment tells a fn identity from a type |
| `rename fn` | unchanged |

**Two costs specific to B.**

1. **The dot form.** `h.close@Net()` and `xs.size@core.list()` rely on a postfix selector because after `h.` a prefix `Net.close` would read as field `Net` of `h` (an uppercase field name is illegal, so the parser could decide by casing: `h.Net.close()`, but that reads as `Net.close(h)` written backwards and is a second spelling for one call). B either drops the dot form for qualified calls (write `Net.close(h)`) or keeps `@` for it. Dropping is a loss: **spec** [fn-overload-at] says the dot form exists so a selector can follow a receiver.
2. **Generic types.** `Random<Int>.next_random()` (pinning an effect instance) puts type arguments before the dot; today `next_random@Random<Int>()` does that. Expression-position `Type<Args>.name(…)` is not in the parser today, and `<` after an uppercase name in an expression would need checking against less-than (unverified; `Heap<Person>(…)` and `Tri<Int, Str, Bool>.X` already parse in expression and type positions, which suggests it is feasible).

### 4.3 Option C: keep today's forms, make them uniform, add a signature selector

**The idea.** Do not rename anything. Make four changes: (1) a single suffix rule for every shortening; (2) a **signature selector** that names one overload by its explicit parameter types, usable wherever a module selector is; (3) namespaced functions as values; (4) one written statement of which character does what. The smallest version of the user's goal: "a non-ambiguous way of referring to a function".

**The signature selector.** Written after the name, as `@` followed by a parenthesised type list, with an optional return type for the sets that differ only there:

```salvo
tag@(Int)                            // sketch: the overload tag(v: Int)
tag@(Str)                            // sketch: the overload tag(v: Str)
from_str@(Str) -> Int?               // sketch (Q8 (a) only): the return-type overload
size@shop.list@(Str)                 // sketch: a new chain; today a second `@` is a parse error (`fn_overload_at_misplaced`)
```

**A parse caution.** Lambdas are written `(n: Int) -> Int { … }` and `(i) -> expr` (docs/language/Lambdas-and-Variadics.md), so `from_str@(Str) -> Int?` followed by `{` on the same line (`if x == from_str@(Str) -> Int? { … }`) reads like a lambda. A selector that is only the parameter list (`tag@(Str)`) does not have that problem (Q8 (d)). Writing the whole function type in parentheses to carry a return (`from_str@((Str) -> Int?)`) would be ambiguous with a one-parameter list whose parameter is a function type. I did not try any of these in the parser.

It answers to the same rule as everything else: the selector is part of the callee, and the call or fn-value selection runs over the declarations it leaves. In a call it is redundant with the arguments (and warns if it changes nothing [fn-overload-at]); as a value, as an implicit override and as a slot identity it is the missing unique name. The compiler already prints this name in its dumps (`tag(Int)@main`) and builds the emitted name from the same parts [fn-emit-name]; the new thing is that the user can write it.

**Uniqueness holds by rules that already exist.** Two overloads of a module may not have the same parameter types and return type [fn-overload-duplicate]; two that are the same union instance, or a subset of its arms, count as one [fn-overload-same-union]; so `(types)` plus `-> return` identifies a declaration in its module. The selector is matched with the comparison that [fn-overload-duplicate] and [fn-overload-same-union] use to refuse a second declaration (`check_same_union_overloads`), and **not** with `rename fn`'s matcher, which is a loose, one-to-many gate on base types [qual-refn-match] (it would make `f@(Any)` match several overloads). A written `f@(Number.Int)` then names the overload that `f(n: Number)` is, since they are one overload. A payload is not its arm, so `f@(Int)` and `f@(Number.Int)` stay two selectors.

**Test cases in C (sketch where marked).**

```salvo
// T1
let f = tag@(Str)                    // sketch: unique; no annotation or rename needed
apply(tag@(Str), "x")                // redundant here (the expected type decides): warns, like `@main` today

// T2
size@shop.list(s)                    // unchanged: run, with the current ambiguity message's remedy
show(size@shop.list@(Str))           // sketch: module and signature, as a fn value

// T3: unchanged
sort(xs, cmp = cmp@Person)
Heap<Person>(cmp@Person)

// T4: unchanged
close@Fs(h)    h.close@Net()    to_str = to_str@Fmt

// T5, T6: unchanged
Stops.Cancelled    Cancelled@errors    by @auto    by auto@mymod

// T7: no new form introduces a dotted lowercase qualifier, so no collision
```

**Item (1), one suffix rule.** Today four shortening rules exist (G7). C states one: **a written qualifier is any trailing part of the declaration's full path; it is accepted when exactly one declaration of the candidates matches, and an ambiguous suffix is an error naming each full path and asking for more of it** (the text of [mod-suffix], already used by every module selector). Applied to the other forms: `.Thing` already is a suffix rule over a type path, and names inside a namespace keep being written `X.Thing` (Modules.md). Whether to change imports and type paths is Q3.

**Item (3), namespaced functions as values.** `Shapes.area` as a value follows the same selection as a bare name; the call rule already resolves `Shapes.area(x)` to the flat key. A small change in the same place as `fn_value_by_name`.

**What happens to the existing forms in C.** Nothing is removed. `rename fn` stays as the tool that takes an overload out of a shared name for a whole scope (a different job from naming one: after `rename`, the *other* calls become unambiguous); with the signature selector it is no longer the only way to get a value, and the "cannot single out a return-type overload" limit disappears only if the return tail of Q8 (a) is adopted.

**The dot-call collision in C.** None is introduced.

**Cost.** A parser-only change with no new token (`@` followed by `(` is unused today: **spec**, the parser's `@` sites accept an identifier, `[site]`, `self` or a path), one new `Selector` variant, the diagnostics' remedy text (they would offer `tag@(Int)` beside `tag@main`), the formatter, LSP hover and completion, and a documentation page. Not a sweep.

### 4.4 Option D: no overloading on a fully qualified name

> **Superseded in part by section 1a, decision 1 (user, 2027-02): D is chosen, and its backtick spelling is dropped.** The full-name rules below stand; every backticked name in this section (and the "New token" row of 4.5) is written with `/` instead, and a lowercase head with `.` is always a value.** The analysis below is kept as the record of the options; it is not the plan.

**The idea (the user's, restated and checked).** Every function has one unique **full name**: module path, then an optional **namespace**, then the base name. Two functions of one module that have the same base name must differ by namespace. A use may write any trailing part of the full name down to the bare base name; the argument types (or the expected type) choose among the functions that share what was written, which is today's overload ranking applied across namespaces. A name written so that it matches one function never overloads, so a function value, an implicit override and a slot identity each get an exact spelling. Inside backticks a dot qualifies; outside backticks the rules of section 5.3 decide.

**What exists already (verified).** `namespace X { … }` blocks, capitalized, nestable, with functions in them called by path (`Shapes.area(s)`, **run**); functions declared in a struct or union body, hoisted and attached to the type [fn-attached]; one ranking for calls, values and implicits [call-one] [fn-value]; effect members, which already live under their effect's name. What does not exist: a bare call, dot call or implicit reaching a namespaced function (G8), a namespaced function as a value (G3), and any uniqueness rule (today two same-module functions with one name are ordinary overloads).

**Rules.**

1. **Full name** = module path + namespace path + base name: `std.core.seq.map` (the iterator adaptor) and `std.core.seq.List.map` (the list one) are the two `map`s of `lib/std/core/seq.sv` (lines 72 and 138) once the second is put in a namespace `List`; `shop.Person.cmp` for `cmp` declared in `struct Person`'s body.
2. **A namespace is capitalized.** The chat said "an explicit lowercase namespace for functions with no natural type". That is not available: [name-casing] makes namespaces uppercase and a lowercase `namespace seq { … }` is a parse error (**run**, section 2.3 G8), and a lowercase namespace would be indistinguishable from a module segment in `a.b.c`, the ambiguity section 5.3 has to resolve. The namespaces D needs are capitalized names: `Seq` for the iterator adaptors, `List`, `Str`, `Int` for functions on those types (Roc does the same, section 3.8).
3. **Uniqueness.** Two declarations with one module, one namespace and one base name are an error naming both, whatever their parameter lists and return types. This replaces, within a module and namespace, the overload rules [fn-overload-duplicate], [fn-overload-return] and [fn-overload-same-union]; overloading across modules and across namespaces is unchanged. Effect members are functions in the effect's namespace, so the two sets that overload inside one effect (`Streams.read_to`, `Streams.position`, `InStream` against `OutStream`) must be renamed.
4. **Where the namespace comes from** is Q14 (declared-on type, derived from the first parameter, or explicit only).
5. **A written name is a filter.** `a.b.f` (or `` `a.b.f` ``, or `f`) denotes the in-scope functions whose full name ends in those segments. One function: exact. Several: selected by argument types, or by the expected type for a value, exactly as today [fn-overload-rank] [fn-value-select]; if no single winner, an error that lists the full names and suggests the next longer suffix. A call, a by-name value, an implicit override (`cmp = Person.cmp`), the module part of `by`, and a `refn` scope are all this one filter. "In scope" is what `size@shop.list` already needs: with `import shop.list.tally` alone, `size@shop.list("x")` is refused because `size` is not in scope (**run**, scratch program, deleted), so the filter narrows what a file can already see and never reaches an unimported module.
6. **Bare names reach namespaced functions** (reverses G8 for functions; Q19). `tag(7)` over `Int.tag` and `Str.tag` is the overload call it is today.
7. **A type-named function** is outside this: its name is a type spelling (Q15, Q16).
8. **Backends** read the declaration the checker chose, never the written name [fn-emit-name]; D changes no emitted name unless Q20 (b) is chosen. I did not read how a namespaced function's flat key (`Shapes.area`) is emitted for the hoisted type-body functions this design would move into namespaces (section 8).

**Test cases in D (sketch).**

```salvo
// T1: two overloads in one module become two namespaces
namespace Int { fn tag(v: Int) -> Str => v { return "int" } }
namespace Str { fn tag(v: Str) -> Str => v { return "str" } }
let f = Str.tag                     // exact: no annotation, no rename
tag("x")                            // the bare name still ranks both by argument type

// T2: two modules, one name; module path is part of the full name
list.size(s)                        // `list` is a suffix of shop.list and std.core.list; `s: Str` fits only shop.list.size
show(`shop.list.size`)              // a fn value: backticks only if `shop` could be a value
to_str = Fmt.to_str                 // an implicit override is the same name again

// T3: a function on a type
Heap<Person>(Person.cmp)            // slot identity: a full name
sort(xs, cmp = Person.cmp)          // implicit override

// T4: an effect is the namespace of its members
Fs.close(h)                         // call; replaces `close@Fs(h)`
h.Net.close()                       // after a receiver dot, an uppercase qualifier needs no backticks (Q13 part 2 (a))
to_str = Fmt.to_str                 // value (today `to_str@Fmt`)

// T5: tag and type
Stops.Cancelled                     // the tag, as today
errors.Cancelled                    // the type through its module; a lowercase head, so the module-vs-value rule of 5.3 applies (no quoting unless both readings fit)

// T6: by
by auto                             // module `auto` or fn `auto`: still refused when both
by mymod.auto                       // the comptime fn; the module keeps `by @auto` (Q11, Q17)

// T7: a local `json` and a module `json` with `eq`
json.eq(b)                          // dot call on the local: `eq(json, b)` fits, `json.eq(b)` as a module call does not
`json.eq`(a, b)                     // the module's two-argument eq, forced
```

**What happens to the existing forms in D.**

| Today | In D |
|---|---|
| `size@core.list(xs)` | `list.size(xs)` or `core.list.size(xs)`; `` `core.list.size`(xs) `` when a value `core` or `list` is in scope and both readings fit (section 5.3) |
| `xs.size@core.list()` | ``xs.`core.list.size`()`` (a lowercase module qualifier after a receiver dot always needs backticks, section 5.3) |
| `cmp@Person`, `Heap<Person>(cmp@Person)` | `Person.cmp`, `Heap<Person>(Person.cmp)` |
| `close@Fs(h)`, `h.close@Net()`, `to_str@Fmt` | `Fs.close(h)`, `h.Net.close()`, `Fmt.to_str` |
| `Cancelled@errors` | `errors.Cancelled` (type position or expression) |
| `k@self(args)`, `self@Face`, `eq@[site](a, b)` | unchanged: a handler's own message, its own address and a comptime stamping site are not "where does this name live" (Q17) |
| `refn add@core.list(…)` | `refn core.list.add(…)` (a declaration position, no value reading possible) |
| `replyto k@module(…)` | `replyto module.k(…)` |
| `by auto@mymod` | `by mymod.auto`; `by @auto` for the module stays (Q11, Q17) |
| `rename fn min_opt = min<T>(set: …)` | unnecessary: the plain one is *named* `min_opt` (uniqueness forces it); the four std uses are the sorted-set `min`, `max`, `first_key`, `last_key` |
| `Json.Str`, `Shapes.Sq`, `.Sq` | unchanged (type-level names; section 6.3) |
| import | unchanged, fully qualified [mod-suffix] |

**Gaps closed.** G1 (`let f = Str.tag`), G2 (`Int.from_str`, `Bool.from_str` instead of five `from_str(s: Str)` told apart by the expected type), G3 (a namespaced function is a function value like any other, through rule 5), G4 (the module-or-value reading is decided by section 5.3, and `main.tag(1)` no longer silently means `tag(main, 1)`), G8 (rule 6). **Not closed:** G5 (an un-inferred position picks one of two overloads silently) is a checker defect independent of naming (Q10); G6 (`.Null`) is unrelated.

**Cost, in one list.** A lexer token and its LSP and TextMate support (section 5.2); a name-resolution rule for unquoted dotted names (section 5.3); a uniqueness diagnostic; making functions in namespaces candidates for bare names; namespaced functions as values; deciding Q14 to Q20; and the sweep of std measured in section 2.6 (187 declarations into about 45 namespaces, 43 of them also renamed), plus the same sweep for `examples/`, `modules/aws` and `crates/**/*.sv` (not counted). Salvo itself can do the mechanical part of the sweep for the 148 whose first parameter names a type; the 39 whose first parameter is a tuple, a bare type variable, absent or unnamed need a human to pick a namespace. D reverses no recorded user decision unless Q20 (b) is chosen (it would reverse [name-dot], 2026-10-31); it narrows the fifty-seventh batch's Q87 (a) (Q14).

### 4.5 The four designs side by side

| Question | A (Koka-like) | B (Lean-like) | C (unify + signature selector) | D (no overloading on a full name) |
|---|---|---|---|---|
| T1 overloads in one module as a value | unique local qualifier or signature | not helped | signature selector | `Str.tag`: one namespace each |
| T2 two modules, one name | module qualifier, any suffix | not helped | as today (`@mod`) | `list.size`, any suffix; backticks only when a value competes |
| T3 fn on a type | `Person/cmp` | `Person.cmp` | `cmp@Person` (unchanged) | `Person.cmp` |
| T4 effect member | `Fs/close` | `Fs.close` | `close@Fs` (unchanged) | `Fs.close`, `h.Net.close()` |
| T5 tag or type | qualifier decides | unchanged | unchanged | unchanged (`errors.Cancelled` replaces `Cancelled@errors`) |
| T6 `by` | needs a kind marker | unchanged | unchanged | `by mymod.auto`; module keeps `by @auto` |
| T7 dot-call collision | none with `/`; a rule with `.` | none (uppercase only) | none | resolved by section 5.3; backticks as the last resort |
| `rename fn` | unnecessary for naming | unchanged | unchanged | unnecessary (uniqueness forces distinct names) |
| `@` | disappears for modules | partly retired | unchanged, one rule | only `k@self`, `self@Face`, `[site]`, `by @mod` |
| `.Tag` | unchanged | unchanged | unchanged (G6 is a separate item) | unchanged |
| New token | no (`/` exists, with a touching rule) | no | no | **yes**, the backtick |
| Overloads in one module | allowed, told apart by qualifier | allowed | allowed | **refused** (187 std declarations move, 43 renamed) |
| Reverses a user decision | `.` for type names if `/` is uniform | 2026-09-26 and 2026-10-31 if `fn Type.f` is added | none | none, unless Q20 (b); narrows the fifty-seventh batch |
| Sweep | large (~270 declarations for A-author; ~1,070 dotted type names if the type separator changes) | small | none | large for std (187), mechanical for 148 |
| Needs a backend change | no (qualifiers erased) | no, unless a dotted declaration is emitted | no | no (not verified for hoisted body functions) |

**Assessment.** A gives every declaration a unique *name the author chose* and makes `.` and `@` uniform, at the price of a sweep and a glyph decision. B improves the spelling of what is attached to a type and changes nothing for free functions, which is where the clashes are. C closes G1 and G3 (G2 only with the Q8 (a) return tail; G4 untouched) and leaves the spelling disconnect, with the reason written down (section 5). D has A's reach (every declaration has a unique, writable name) without a new separator, because casing carries the qualification for type members and the remaining ambiguity (any lowercase head: a module against a value) has a rule. Its distinctive cost is that it forbids what Salvo allows today, two same-name functions in one module and namespace, which is the price of "a name written in full never overloads". If the priority is a unique name with no sweep, C. If it is one name for every use and the user accepts renaming 43 std functions, D.

## 5. The separator question

> **Superseded in part by section 1a, decision 1 (user, 2027-02): this whole section is the record of a path not taken.** Decision 1 chose `/` for module paths, so the backtick (5.2), the unquoted-dotted-name rule and its two pools (5.3) and the comparison with other languages (5.4) do not apply. Only the lexer facts of 5.1 (what `/` and the backtick do today) are still evidence.** The analysis below is kept as the record of the options; it is not the plan.

### 5.1 The candidate characters

Two things are asked about a separator character: where the qualifier stands (before the name, as in Koka and Lean; after it, as `@` does today) and what the character is. The verified facts about each candidate in Salvo's lexer (**spec**, `crates/salvo-syntax/src/lexer.rs`; characters checked with `salvo analyze`: **run**):

| Character | Token today | Where it is used | Collision for a qualifier |
|---|---|---|---|
| `.` | `Dot`, `..` `DotDot`, `...` `Ellipsis` | field read, dot call, `?.`, leading-dot shorthand (`.Sq`), `Type.Tag`, namespaced paths, subsets `Tri.(X \| Y)`, comptime `t.[index]`, import paths, module paths inside `@core.list` | Lowercase head in expression position: a dot call on a value (G4). Uppercase head: none, because [name-casing] makes it a type path. In a type *path* a lowercase module head is unambiguous, since a type path is not a value; a type position that holds a value (a qualifier's value block `Idx(xs) Int`, a root `T in xs`, `Heap<Person>(cmp@Person)`) is the exception. |
| `/` | `Slash`, `/=` `SlashEq` | division and `/=`; `//` is the comment and is consumed first | `list/size` is today the division of two values. Telling them apart takes a touching rule (`a/b` qualified, `a / b` division, as Koka's grammar does), which [syntax-space] shows is decidable by the parser and has precedent in Salvo (`f(x)` against `f (x)`); it would change what a tight `a/b` means today. A rule on the operands' kinds is not decidable without types. Uppercase operands (`Json/Str`) are mostly not values (a payload-less tag or unit struct is one), so for type-level names the collision is small but not nil. |
| `@` | `At` | selectors: module (lowercase), effect or type (capitalized), `self`, `[site]`; `by @auto`; `refn … @module`; doc tags `@param` inside comments only | none; it is the status quo. The parser consumes `@` at eight sites: `by @auto` (line 2375) and `by f@mod` (2388); `refn name@module` (2722); `fn name@Type` on a declaration, which is refused (3404, [fn-attached]); a type or function identity in a type position, `Cancelled@errors` and `cmp@Person` (5335); a callee's selector, which takes a module path, an effect, `self`, `[site]` and `self@Face` (8350); the bracketed `[f@m]` comptime form (8960); and `replyto k@module` (10173). Lines 5405 and 9612 only look ahead for it. |
| `::` | `ColonColon`, `::=` | re-typing: `e :: -Mut`, `e :: Json`, bare `::`, statement `x ::= -Mut` | `list::size` against `x :: size`: the right of a re-typing is a type, so a lowercase identifier could be read as a qualified name by casing; the user's principle "one spelling per concept" says `::` has a meaning already. Rust users would read it as a path. |
| `:` | `Colon` | annotation, `is T name`, `?:` family, `name = v` call forms | taken. |
| `#` | none; "unexpected character" (**run**) | not Salvo source. **Dump notation** uses it: `p#{12:9}`, `#{???}` | Free lexically; Javadoc and Ruby write `Class#member`. Using it in source would collide with dump spellings, which the user required not to resemble source punctuation (repo notes: dump notation "must not collide with a Salvo meaning"). It would need dump respelling. |
| `~`, `$`, `^`, `\` | none; "unexpected character" (**run**) | `$` appears only inside strings (`${…}`); `\` only in string escapes; `^` was `^Ok`, replaced by `:`/`:=` | Free. Each reads as something else in some language (`~` negation or home, `$` variable or splice, `^` caret or xor). |
| backtick | none; ``let x = `tag`(1)`` is "unexpected character" at both backticks (**run**, scratch program); `lexer.rs` has no backtick handling and `token.rs` no token for it | doc comments only (Markdown code spans and fences, which are comment text) | Free. D's choice (section 5.2). Kotlin and Scala use it to quote *one identifier* (section 3.5). |
| `->`, `=>`, `\|>`, `?`, `!`, `&`, `\|` | glued tokens or operators | arrows, deductions, pipe, optional, claims, projection chains, unions | taken. |
| space | n/a | n/a | not a separator. |

**What the separator question reduces to.**

1. **Position.** A prefix qualifier (`list/size`, `Person.cmp`) reads as a path, and a postfix one (`size@list`) reads as a selector. The dot form `xs.size@core.list()` requires the qualifier to attach to the name after the receiver dot. A prefix qualifier can do that only with a character that is not `.` (`xs.list/size()`); with `.` it reads as a field path. The postfix selector has its own cost: the module path after `@` takes every following `.name` (`size@a.b.c(x)`), so a field read directly after a selector needs parentheses.
2. **Casing already separates `.`'s two jobs for uppercase heads.** `.` after an uppercase name is a type path (a qualified name); `.` after a lowercase name is a member. B uses that and is collision-free. The collision exists only if a *lowercase* qualifier (a module) is written with `.` in expression position.
3. **If `.` is wanted for modules too** (A with `.`, or D), a resolution rule is required (section 5.3 works one out) when a lowercase head is both a value and a module suffix in scope: (a) error and name the fixes (consistent with the user's rule of explicit disambiguation, and no shadowing); (b) the value wins (silent, and a local named `list` would make `list.size(xs)` mean something else than the module); (c) the module wins (silent, and a local `json` stops working as a receiver). Under (a) a local named `list` in a file that sees `std.core.list` would be an error at every `list.f(…)`; std itself has a value called `list` (`lib/std/core/array.sv` line 154, `list.append(items)`), so (a) has a visible cost. I did not measure how many programs it would reject.
4. **A new character** is possible but each free one costs a respelling elsewhere or a reader's habit. The one with prior art in this role (`#`) collides with dump notation.

**Assessment.** The least costly consistent rule is: **`.` descends into an uppercase thing (namespace, type, union, effect, subset); `@` says where a lowercase name comes from or which declaration it is (module, signature, `self`, `[site]`)**, and it exists because a qualification must be attachable to a name after a receiver dot. That is today's rule with the reason stated; the places where it bends are `@` after an uppercase name (`cmp@Person`, `close@Fs`, `self@Face`, `Cancelled@errors`), and `cmp@Person` and `close@Fs` are there for the dot form (`self@Face` is the handler's own address and has no dot form). If the user wants one character for everything, `/` is the only candidate with a Koka precedent, and it needs the touching rule decided first (Q5). D takes a third course: `.` for everything, casing and scope to tell the readings apart, and a backtick-quoted path where they cannot (sections 5.2 and 5.3).

### 5.2 The backtick, as D would use it

**What it is.** A quoted qualified name: `` `std.core.list.map` `` is one token whose segments are identifiers (any casing) separated by dots, with no spaces, no empty segment and no nested backtick. Inside the token a dot always qualifies. Outside it a dot is what it is today: a field read, a dot call, a leading-dot shorthand, a path in a type. A quoted name is a callee or a value like any other name:

```salvo
let f = `std.core.seq.List.map`            // exact fn value (sketch)
names.`core.list.map`((n) -> n.size())     // a module-qualified dot call: the receiver comes first
sort(people, cmp = `shop.Person.cmp`)      // an implicit override
```

**Verified.** The lexer has no use for the backtick (**run**, section 5.1), so no existing program changes meaning. The parser's postfix loop builds the same `Field { base, field }` chain for `a.b(x)` whatever `a` is (`parse_postfix_from` in `parser.rs`); [mod-namespace] already gives an all-uppercase head a namespace reading in the *checker* (`namespace_path_of` in `check.rs`; the call falls back to the dot call when no such function exists), so "same tree, meaning from scope" is the existing division of labour.

**What it costs.**

- *Lexer and grammar:* one token kind, its span carrying the segments' spans (the LSP renames a module from one segment today [lsp-rename-more], so a quoted name needs per-segment spans for go to definition, rename, hover and completion after `` `std.core. ``).
- *TextMate grammar:* it is generated from the compiler (`salvo lang tm-grammar`, the file's own header says so), so the token goes into the generator.
- *Documentation:* a Markdown inline code span that contains a backtick needs a double-backtick delimiter, ``` ``xs.`core.list.map`(g)`` ```; doc comments in std are Markdown, so each such example in a doc comment pays it. Fences (```` ```salvo ````) are unaffected.
- *Readers from Kotlin and Scala* see a quoted identifier, not a path. D's reading is a documentation cost, not a parsing one.
- *Reserved words come for free.* A segment that is a reserved word cannot start an unquoted expression: `ref` (module `std.core.ref`) is the only module name in `lib/std` that is reserved (`fn let struct … proj ref const once linear`, `token.rs`). `` `ref.get`(x) `` is then the spelling, as Kotlin's backticks would give.
- *`salvo fmt` keeps a backtick as written* and neither adds nor removes one: removing could change meaning when a value of that name is added later, and adding is the author's call. The checker may warn when the unquoted spelling would resolve to the same function ([fn-overload-at] makes `@list` that changes nothing a warning, user decision 2026-09-26); whether to follow that precedent is Q13 part 3. The LSP offers "quote this name" as a fix on the ambiguity error (the LSP already offers code actions and quick fixes).

### 5.3 When is an unquoted dotted name qualified, and when is it a dot call

The user's direction: backticks should be rare. The user's example: `list.map(names, (n) -> n.size())` should need no quoting when `list` is just the suffix of a module and no local is named `list`. In today's std `map` is in `std.core.seq`, so the runnable-in-principle form is `seq.map(names, (n) -> n.size())`; the rule is the same for any module suffix.

**What the parser does today (verified).** `a.b(x)` becomes a call whose callee is `Field { base: Ident a, field: b }` for every `a`; `a.b.c(x)` is a nested `Field`. A trailing `@selector` attaches to the name. `t.0`, `p.(a, b)` and `v.[field]` are separate cases that start with a digit, `(` or `[` after the dot. So the parser never needs to know whether `a` is a value or a module. The checker decides: an all-uppercase head chain ending in a lowercase function is tried as a namespaced function first and falls back to a dot call (the `Expr::Field` callee handling in `check.rs`, **spec**); any other head is a dot call, and a lowercase head that is no value is "no variable or function named `list` is in scope" (**run**, section 5.3's scratch program, deleted).

**Casing does part of the work, and only for type qualifiers.** [name-casing]: values, fields and module segments are lowercase; types, qualifiers, effects, namespaces and tags are uppercase. The user's direction (2027-02) is that only *members of types* count as unambiguous: a dotted name whose head is a type, union, effect or namespace (`List.map`, `Person.cmp`, `Json.Str`, `Fs.close`). Any name whose head is lowercase (a module or a value) goes through the rule below, whatever the casing of its later segments, because planned camel-case top-level constants would make a module-level value with an uppercase-looking member possible.

| Written | Reading | Backticks? |
|---|---|---|
| `Json.eq(a, b)`, `Person.cmp`, `List.map(xs, f)`, `Fs.close(h)` | uppercase head: a namespace, type, union or effect path. A value has no uppercase head except a payload-less tag or unit struct, and the checker already tries the namespaced function first | no |
| `shop.Person.cmp`, `list.List.map`, `errors.Cancelled`, `shop.list.Item { … }` | **lowercase head**, then uppercase segments. Not assumed unambiguous (user, 2027-02): top-level constants named in camel case are planned, so a lowercase head may be a module-level value whose members do not follow today's field casing. These go through the rule below like an all-lowercase chain | rule below |
| `seq.map(names, f)`, `shop.list.size(s)` | **all lowercase** | rule below |
| ``xs.`seq.map`(f)`` | a module qualifier after a receiver dot | yes (below) |
| `xs.List.map(f)`, `h.Net.close()` | an uppercase qualifier after a receiver dot, which can only be a path | no, if Q13 part 2 (a) is accepted |

**The all-lowercase chain `s0.s1…sn(args)`.** Two readings:

- **V (value):** `s0` names a value in scope: a local, a parameter, a captured variable, a pattern binding, or a function used as a value (G4's `main`). Then `s0.s1…s(n-1)` is a receiver expression (fields) and `sn` is the dot call, member or field, as today.
- **M (module):** some in-scope function named `sn` has a full name that ends in `s0.…s(n-1).sn`, that is, `s0.…s(n-1)` is a suffix of the module path of a function of that name. "In scope" is section 4.4 rule 5's filter: std.core always (Modules.md: "the `std.core` modules ... every file sees"), and whatever the file imports; a module the file does not import is invisible (**run**, 4.4).

|  | M absent | M present |
|---|---|---|
| **V absent** | error: "no value `s0`, and no module ending in `s0` that declares `sn`", naming near misses (a module that declares `sn` but is not imported: `help: add import …`; a module `s0` without `sn`) | **M**: a qualified name; the argument types choose among the matching functions as for any overload set |
| **V present** | **V**: today's dot call, unchanged | both readings exist: types choose between them, below |

**Where `map` actually lives.** The examples below use functions that exist. In today's std, `map` over a list is declared in `std.core.seq` (`lib/std/core/seq.sv` lines 72 and 138), not in `std.core.list`; `std.core.list` declares `add`, `append`, `size`, `get` and others, and no `map`. So `seq.map(names, (n) -> n.size())` is a real module-qualified call, while `list.map(names, f)` has no module reading in today's std and `list.map(f)` on a local `list` is a plain dot call (verified by `grep`, not run). Where the user's `list.map(names, …)` is wanted as a module call, the module has to declare `map`; section 4.4's `List.map` gets it through a namespace.

**The both-case, resolved by types (Q13 part 1, recommended).** When a value `s0` is in scope *and* some in-scope module suffix `s0…` declares `sn`, check the call both ways and take the reading for which a candidate fits:

- the **dot-call reading** `sn(s0, args)`: the candidate pool is every visible function named `sn`, receiver first, as [fn-uniform] defines it today;
- the **module reading** `s0.sn(args)`: the pool is the in-scope functions whose full name ends in `s0.sn`, with no receiver.

The two pools **never rank against each other**; the existing ranking [fn-overload-rank] runs inside each pool only. One pool with a fitting candidate: that reading is the call. Both: an error naming both readings and both fixes. Neither: an error that reports what failed in *each* reading (the dot call's `no matching overload for map(List<Int>, …)` and the module call's `no matching overload for seq.map(…)`), not only one of them. A lambda with inferred parameter types, `list.map((x) -> x + 1)`, is typed from the lead candidate of *each* pool, the way [fn-overload-rank] types it from one pool's lead today, and the untyped-lambda refusal (`fn-overload-rank:lambda-untyped`, when no candidate dominates) applies per pool. Two pools mean two speculative checks of the lambda body; the checker's tables are keyed by span, so the check of the losing pool must leave no entry (not designed here, section 8). An implicit fill (`?cmp`) is checked by shape ([implicit-fit]), so "fits" for it means shape-fit in each pool; a value of unknown type (`Ty::Unknown`) fits both pools, so the both-fit error would arise from it alone; [type-unknown-lenient] says an unknown type is never an error by itself (one mistake, one diagnostic), so the rule has to be: when the both-fit depends on an unknown argument or receiver, report nothing new (an earlier diagnostic exists) and take the dot reading, as today. That is an exception I propose, not behaviour I checked. Hover on the call shows which reading was taken (the LSP's current hover was not read).

Worked cases (sketches, not run through `salvo analyze`; `list: Mut List<Int>` a local, `names: List<Str>`, a user module `shop.list` that exports `parse(text: Str)` and `scale(k: Int)`, and a function `scale(xs: List<Int>, k: Int)` declared in the calling file, so it is in the dot pool and, being also named `scale`, not in the module pool):

| Call | Dot-call reading | Module reading | Result |
|---|---|---|---|
| `list.map((x) -> x + 1)` | `map(list, (x) -> x + 1)` fits `std.core.seq.map(List, f)` | no module suffix `list` declares `map` | dot call (the user's example: `std.core.list` has no `map`) |
| `list.add(4)` | `add(list, 4)` fits (`add` takes a `Mut List`, which is why `list` is `Mut` here) | `std.core.list.add(4)`: no one-argument `add` | dot call |
| `list.parse("1")` | `parse(list, "1")`: no overload | `shop.list.parse("1")` fits | module call, though a local `list` exists |
| `list.scale(2)` | `scale(list, 2)` fits | `shop.list.scale(2)` fits | **error**: fix with ``` `list.scale`(2) ``` or `scale(list, 2)` |
| `seq.map(names, (n) -> n.size())` (no local `seq`) | no value `seq` | `std.core.seq.map(names, f)` fits | module call, no quoting |

**The two fixes.** For the both-fit error on `list.scale(2)`:

- ``` `list.scale`(2) ```: the module function. The backtick quotes the whole path, so the dot inside it qualifies.
- `scale(list, 2)`: the value as the first argument in plain call form. It is always available, needs no new syntax, and is what a dot call means anyway [fn-uniform]. **This is the fix to document.**

A third spelling falls out of the lexer without being designed: a quoted *single* segment is an ordinary name, and a dot outside backticks is still a dot call, so ``` list.`scale`(2) ``` is valid and means the dot call on the value (and `` `list`.scale(2) `` too). Not worth documenting: it is a second way to write `scale(list, 2)` and reads as if quoting `scale` mattered. Its better use is a field or function whose name is a reserved word (``x.`type` ``).

**Two rejected treatments.**

- *Scope decides, always an error:* both readings exist by name (a value `s0` and a module suffix declaring `sn`), so it is an error whatever the types are. Plainest, and it matches "if there is no local named `list`". Rejected because std.core is always visible, so every local named like a std.core module with a same-named function would be an error: `list.add(x)`, `list.size()`, `list.get(i)`, `list.append(items)` (`lib/std/core/array.sv` line 154 is one). In this repository 58 existing calls have a lowercase receiver spelled like a std module that declares the called function (`lib/` 12, lib tests 8, `crates/**/*.sv` 38, examples 0; regex, comments stripped, the receiver assumed to be a local). By argument count 51 are dot calls on a value, 7 would be module calls (probably something else, such as a handler member), and none fits both ways. Under this treatment all 58 are errors; under the types rule none is.
- *Value always wins, silently:* the dot call whenever a value `s0` exists, the order Kotlin's spec suggests (the spec says a package name "can never clash" with another declared entity; I did not test a local named like a package). Backticks then force the module. Simple, and no existing program changes, but adding a local `list` later can change what an existing `list.parse("1")` means: usually loudly (the dot call has an extra argument and no overload fits, so the call becomes an error), not always (a second overload that happens to fit gives a valid program with another meaning). It breaks the user's rule against silent shadowing. G4 is today's example (`main.tag(1)` is the dot call).

**Prior art for the both-case.** Koka and Rust have no such case (different separators, section 5.4). Lean 4 is the closest prior art for the two-pool rule: I believe it elaborates each alternative of an ambiguous identifier and reports an error when more than one succeeds, and that a local variable wins over a global in `a.b` (the equivalent of "value always wins"); both are believed, not checked (section 8). Kotlin separates the two readings by what the leftmost name declares and gives no type-directed choice between them.

**Chains and value position.** `a.b.c(x)` has readings V (value `a`, field `b`, dot call `c`) and M (module suffix `a.b`, function `c`), and in a deeper chain the longest prefix that is a module suffix is tried. A lowercase module path is only read at the *start* of an expression: after a receiver dot, `xs.list.size()` is a field `list` of `xs` (as today), so a module qualifier there needs backticks, ``xs.`list.size`()``, which also reads as "the module function, with the receiver first". Without a call, `list.map` as a value has V = a field read of `map` and M = the function value; "fits" is then "the value has that field" and "the expected type accepts the function".

**Stability under change.** What the two-pool rule guarantees is stability *across* pools: a reading never silently replaces the other.

- Adding `let list = …` leaves a call that the module reading already typed as it is, unless the dot-call reading also fits, which is then the both-fit error. It cannot turn a valid module call into a valid dot call.
- Adding a function that fits the other pool, or making a function or a module suffix visible (a new import, a std.core addition), can only turn a one-fit call into a both-fit error, found by the next build. The dot pool is every visible function named `sn`, so an added or newly imported `parse(xs: List<Int>, s: Str)` counts, not only additions to a module that already matched.
- Removing a local or a function can turn an error into a valid call, never a valid call into one of the other reading.
- *Inside* a pool nothing changes from today: adding or removing an overload there can change which candidate [fn-overload-rank] picks, exactly as it does for any overload set.
- The bare call `scale(list, 2)` is unaffected by the module pool.

Pools do not rank against each other, so no "better" reading can displace a worse one. The argument assumes "fits" is the overload selection's own notion (arity, parameter types with inference, qualifiers, effects); the 58-call count above uses arity only, because I counted text, not types. For a function used as a value (`list.map` without a call), "fits" is a different notion (the value has that field; the expected type accepts the function) and is not covered by this argument (section 8).

**Imports and aliases.** An import stays fully qualified [mod-suffix]. `import x.y.list as ext_list` renames the *function* names it imports (a module import takes no `as`, Modules.md), so a suffix written in an expression is of the full path, not of an alias. A whole-module import (`import std.time`) puts every function of the module in scope, so `time.between(a, b)` is M with no further import.

**`salvo fmt` and the LSP.** `salvo fmt` leaves quoting as written (5.2). The LSP completes after `list.` with both the value's dot-call candidates and the module's functions, labelled, since the arguments do not exist yet; hover on a call shows which reading was chosen. I did not check the LSP's current completion code against this.

### 5.4 The same problem in other languages

| Language | Qualified name | Dot on a value | How the two are told apart | Source |
|---|---|---|---|---|
| Koka | `list/map`, `std/core/map` (any unambiguous module-path suffix) | `xs.map(f)` is `map(xs, f)` | different separators; spacing separates `a/b` from division | section 3.1 |
| Kotlin | `kotlin.collections.listOf()` (package path) | `a.foo()` | per the spec text, by what the leftmost name is (a package, or a value or type); the spec says a package name "can never clash"; untested for a local named like a package | section 3.5 |
| Rust | `std::mem::swap(a, b)` | `a.swap(b)` | different operators (`::`, `.`) | section 3.3 |
| OCaml, Haskell, Elm, Roc | `List.map`, `Data.Map.lookup`, `Url.parse` | `r.field`; Roc `list.len()` | capitalized module or type names; in expressions a lowercase head is a value (Roc's `import json.Parser` and `pf.Stdout` use lowercase package prefixes only in imports) | sections 3.4, 3.8 |
| Gleam | `list.map` after `import gleam/list`, named by the last path segment | record field access | I did not find what Gleam does for a local named like an import | section 3.7 |
| Salvo today | `size@core.list(xs)` | `xs.size()` | different glyph (`@`), postfix on the name | section 2.2 |
| Salvo under D | `List.map`, `Person.cmp` (capitalized): no ambiguity. `seq.map` (lowercase module): the rule above. `` `core.list.map` ``: quoted | `xs.size()` | casing where it can, scope and types otherwise, backticks last | this section |

D's position is Gleam's (lowercase modules written with `.`) with Roc's and OCaml's casing used wherever a namespace is the qualifier. The cost of the Gleam half is exactly the question above, which the languages with capitalized modules and Koka and Rust with separate operators do not have.

## 6. Interaction with other decisions

> **Superseded in part by section 1a, decision 1 (user, 2027-02): where this section writes a backtick or the section 5.3 rule, read the `/` spelling.** The interactions themselves (tags, struct-like arms, implicits, one overload per union instance) are unaffected.** The analysis below is kept as the record of the options; it is not the plan.

### 6.1 The tag-or-type rule (seventy-seventh and seventy-eighth batches)

Today: a bare name that is both a declared tag and a type in scope is decided by the expected type (when it is the tag's union the name is the tag; when it is the type, a union holding the type, `Any` or a type variable, the type); elsewhere it is `union-tag-scope:type-or-tag`, asking for `Stops.Cancelled` (tag, always) or `Cancelled@errors` (type, never a tag) [union-tag-type-or-tag] [union-decl-self-qualified]. An `is` head or `when` arm is decided by its subject (78th batch, question 104 (a)).

- **A:** the full names are `errors/Stops/Cancelled` (tag) and `errors/Cancelled` (type). A written `Stops/Cancelled` can only be the tag; `errors/Cancelled` can only be the type; the bare `Cancelled` is the existing expected-type rule. The two escape spellings become one family. Under A with `/`, a type written through its module loses `@` (`Cancelled@errors` becomes `errors/Cancelled`); in a type position `errors.Cancelled` with `.` would also work, since a type position has no dot call.
- **D:** `Stops.Cancelled` (tag, an uppercase path) and `errors.Cancelled` (type; a lowercase head, so it goes through section 5.3's module-vs-value rule: unquoted unless a value `errors` with a member `Cancelled` also fits) replace the pair `Stops.Cancelled` / `Cancelled@errors`; the bare `Cancelled` is the existing expected-type rule. Same shape as A, without a new separator.
- **B, C:** unchanged. C's uniform suffix rule would say `Stops.Cancelled` is a suffix of the tag's path and `Cancelled@errors` is a module qualifier for the type; no new rule.
- **Constraint all four keep:** `Stops.Cancelled` must remain the tag whatever types are in scope (a decided rule, and a payload-less self-qualified tag beside a type of its name is built).

### 6.2 Struct-like arms (eightieth batch)

An arm declared as `InvalidValue { pos: Int, message: Str }` is an anonymous struct whose only spelling is the arm type `JsonParseError.InvalidValue`, and its fields are members of that type. Its full name is module, union, arm. In every design the qualifier is the union, `.` or `/`, and the literal `InvalidValue { pos, message }` is the bare tag form. No design changes this. A function on the arm type (`fn show(e: JsonParseError.InvalidValue)`) is, under the fifty-seventh batch and the seventy-ninth batch (a written arm is the union's subset), the same overload as `show(e: JsonParseError)`, and the two cannot coexist [fn-overload-same-union]; a signature selector for it is `show@(JsonParseError)` or `show@(JsonParseError.InvalidValue)`, one declaration (section 6.5).

### 6.3 Named unions' `Type.Tag` and functions in a union body

[type-union-body] hoists a union body's functions like a struct's. `Json.eq` (B) and `eq@Json` (today) name them. The tag form `Json.Str` uses `.` for descent into a union; a function in the same union's body is on the same namespace. If B's `Type.fn` is adopted, `Json.Str` (tag) and `Json.eq` (fn) are one family of one prefix, distinguished by casing of the last segment, as `Shapes.Sq` and `Shapes.area` already are.

### 6.4 Implicits and fn values must use the same selection

The user's rule is that implicits are lambdas which are automatically selected: typing, fit and selection are one rule set for a call, a by-name value and an implicit [fn-value] [call-one]. All four designs honour it only if the new selector is a *callee* selector, parsed by the one callee path and fed to `select_fn_value` and `resolve_implicit_fn_in`. `sort(xs, cmp = tag@(Str))` and `apply(tag@(Str), …)` and `tag@(Str)("x")` must then be the same declaration, and an implicit's *default* resolution (no written override) is unchanged: it competes every visible overload by type and takes the most specific. The signature selector as an *override* of a default is the same as `cmp = cmp@main` today. A slot identity (`Heap<Person>(cmp@Person)`) is `FnId::Named { name, at, module, qualify }` today, with the slot's fn type picking among same-module overloads; a signature selector there would make the identity unique by signature, which is a decision of its own (Q9).

### 6.5 One overload per union instance (fifty-seventh batch)

`f(n: Number)`, `f(n: Number.(Int | Long))` and `f(n: Number.Int)` are one overload; `f(n: Int)` beside `f(n: Number.Int)` are two [fn-overload-same-union]. For a signature name this means the selector is matched by the same equivalence, so `f@(Number)`, `f@(Number.(Int | Long))` and `f@(Number.Int)` name the one declaration, and `f@(Int)` names the other. The fn-emit-name rule already treats every written parameter type alike (`naming::suffix_at`), so a selector gives no new mangling.

### 6.6 Other recorded user rules this touches

| Rule (repo notes) | Effect on the options |
|---|---|
| Explicit disambiguation over ranked selection | All options keep "ambiguous is an error with a selector as the remedy". |
| One spelling per concept across constructs | Favours B's retirement of `@Type`/`@Effect`, or A's retirement of `@`; opposes adding `Person.cmp` beside `cmp@Person` (two spellings). |
| Syntax must be decidable by the parser | Rules out `/` read by operand types and rules out resolving `a.b` by whether `a` is a value (G4) unless it is an error. A touching rule for `/` is decidable ([syntax-space] is the precedent) and is not ruled out. D's `a.b(x)` rule does not change the parse (one `Field` tree for every `a`, section 5.3); the meaning comes from name resolution, as for `Upper.lower` today, and from argument types if Q13 part 1 (a) is chosen, which is overload selection, not grammar. The backtick is a token, decidable by the lexer. |
| No name shadowing | Opposes silent "value wins" or "module wins" for a dotted lowercase qualifier (Q13 part 1 (c); Q6 (b), (c)). D with Q13 part 1 (a) or (b) never picks silently. |
| Overloading that would make generated names collide is refused, not mangled | Applies if B adds `fn Person.cmp` declarations: the Rust backend flattens dotted names and [name-dot] bans a concatenated spelling. |
| Dump notation must not resemble Salvo punctuation | Rules out `#` unless the dump is respelled. |
| Keep reserved words few | None of the options adds a keyword; `fn`-prefixed selector spellings would reuse `fn`. |
| One machinery for parallel cases (repo notes) | Favours D's single filter (rule 5, section 4.4) for call, value, implicit, `by` and `refn`, and Q14 (a) over a second derivation rule (b) beside explicit namespaces. |
| Written inference overrides (repo notes) | A backtick or a full name is a written choice; the rules of section 5.3 let it override the resolution that scope and types would otherwise give. |

### 6.7 Functions on union arms and generic unions under D

- **A function on a union arm** (`fn show(e: JsonParseError.InvalidValue)`) is, by the fifty-seventh and seventy-ninth batches, the same overload as `show(e: JsonParseError)`; under D it lives in the union's namespace (`JsonParseError.show`) and needs nothing new.
- **Different instances of one generic union.** The fifty-seventh batch's Q87 (a) says `Result<Int, Str>` and `Result<Bool, Str>` are different parameters and may be overloaded (mangled as today). Under D two same-name functions of that shape would share the namespace `Result` and be refused as a duplicate; they would need to be one generic function or be named apart. This is the one recorded decision D narrows (Q14).
- **Provenance type-fns** (`Ok<T>`, key `Ok`, [fn-type-named]) are type-named functions and follow Q15, not this section.

## 7. Questions for the user

> **Status (2026-12-17).** Q1 is decided: D. Decision 1 of section 1a settles **Q5, Q6, Q13 (parts 1, 3, 4 moot; part 2, the uppercase qualifier after a receiver dot, stays open as Q-B of NAMING_PLAN.md), Q17 (module, type, effect forms), Q21 and Q11's spelling** (`by auto/`, decision 3). Decisions 4 to 8 settle Q14 to Q16 and Q22 to Q27. Open, and asked in NAMING_PLAN.md section 0: Q19, Q20, Q18 (confirm), Q12, and `rename fn` from Q17. Backtick options in the questions below are superseded by decision 1.

Numbers are stable; add new questions at the end. Each has lettered options, a Salvo example (sketch unless marked), and a recommendation. Q1 is the central question.

**Q1. Which model of naming?** (Central.) *Decided (user, 2026-12-17): D*, no overloading on a fully qualified name (section 4.4).

- (a) **A, Koka-like**: every declaration has a unique full name (module path, qualifiers, base name); any unambiguous trailing part may be written; one separator. Example: `show(shop/list/size)`, `Fs/close(h)`, `errors/Cancelled`.
- (b) **B, Lean-like**: the qualifier of a function is its type's namespace; `.` everywhere. Example: `sort(xs, cmp = Person.cmp)`, `Fs.close(h)`; `size(Str)` in two modules stays `size@shop.list(s)`.
- (c) **C, keep the forms, add what is missing**: signature selector, uniform suffix rule, namespaced functions as values. Example: `let f = tag@(Str)`, `let h = Shapes.area`, everything else as today.
- (d) Do nothing; document the remedies.
- (e) **D, no overloading on a fully qualified name**: unique full name (module, optional capitalized namespace, base name); any suffix may be written, types choose among what it matches; a name that matches one function never overloads; backticks quote a path where unquoted would be ambiguous (rarely). Example: ``let f = `std.core.seq.List.map` ``, `sort(xs, cmp = Person.cmp)`, `List.map(names, (n) -> n.size())`.

*Recommendation (revised): (e) if the user accepts renaming 43 and namespacing 187 std declarations (section 2.6) and Q14 to Q20 as recommended below; otherwise (c).* The two are not additive: under (e) C's `tag@(Str)` is redundant. (a) and (b) are dominated by (e). The earlier recommendation of (c) stands as the fallback: It closes G1 and G3 with no change to any existing spelling (G2 only with the Q8 (a) return tail, G4 not at all) and keeps (a) and (b) open. (a) is the answer only if the user wants one visual form for every qualification and accepts a glyph decision (Q5) and a sweep.

**Q2. How does an overload in one module get a unique name?** (Applies to C and to A.)

- (a) **Derived from the signature**, written `name@(Types)`, no author work (whether it can carry a return type is Q8). Example: `let f = tag@(Str)`.
- (b) **An author-written local qualifier**, required on every overload but one. Example: `fn int/tag(v: Int)`, `fn str/tag(v: Str)`.
- (c) **Derived from the first parameter's type**: `Int.tag`, `Str.tag`. Fails for two overloads on one first type and for generic first parameters.
- (d) **Only improve `rename fn`**: make it importable and able to name a return-type overload.

*Recommendation: (a).* It is unique by existing rules ([fn-overload-duplicate], [fn-overload-same-union]), it matches what the dumps and emitted names already compute, and it needs no sweep. (b) costs about 185 declarations in `lib/` alone.

*Status under D:* **settled by D** if Q1 is (e): two same-module functions cannot share a base name and namespace, so option (b)'s author-written qualifier is D's namespace and option (c) is Q14 (b). Still live if Q1 is (c) or (a).

**Q3. One suffix rule?** The shortening forms are the module selector (suffix of the module path), the leading-dot shorthand (suffix of a type path against an expected type), bare names where exactly one is in scope, and the leading-path matching of an import prefix (G7).

- (a) **One rule**: any trailing part of a declaration's full path is accepted when exactly one candidate matches, else an error naming each full path. Example: with `shop.list.size` and `std.core.string.size`, `size@list`, `size@shop.list` and `size@string`. (This does **not** shorten names inside a namespace: Modules.md says members are written `X.Thing` inside the namespace too, and (a) leaves that alone.)
- (b) **Keep the four rules**; document the difference.
- (c) (a) and also allow a suffix in imports (`import list.size`), which [mod-suffix] keeps fully qualified (user decision 2026-09-29).

*Recommendation: (a), not (c).* The 2026-09-29 decision said an import says where a name comes from and keeps the whole path, and nothing here argues against it.

*Status under D:* **reframed.** D's rule 5 is option (a) in a stronger form: one filter by trailing segments for calls, values, implicits, `by` and `refn`. It does not shorten names *inside* a namespace unless Q19 is (a). Imports stay fully qualified.

**Q4. If Q1 is (c): what do `.` and `@` each mean?** (Skip if Q1 is (a), (b) or (d).)

- (a) **State the current rule and finish it**: `.` descends into an uppercase thing (namespace, type, union, effect, subset, namespaced fn); `@` says where a lowercase name comes from or which declaration it is (module, signature, `self`, `[site]`), plus today's `@Type` and `@Effect`, which exist for the dot form. Fix G3. Example: `let h = Shapes.area` works; `xs.size@core.list()` stays.
- (b) **Retire `@Type` and `@Effect` for `Type.name` and `Effect.name`** (B's spelling); `@` is then for modules, signatures, `self` and `[site]`. Example: `to_str = Fmt.to_str` replaces `to_str@Fmt`; `Heap<Person>(Person.cmp)` replaces `Heap<Person>(cmp@Person)`; `h.close@Net()` becomes `Net.close(h)`.

*Recommendation: (a).* (b) gives "one spelling per concept" and is the right next step if the user wants fewer meanings for `@`, but it removes the dot form for effect and type selectors (section 4.2, cost 1); say so before choosing it. Tags are Q7's.

*Status under D:* **moot if Q1 is (e)**: `@Type` and `@Effect` are replaced by `Type.name` and `Effect.name` (Q17), which is option (b) here; the dot form becomes `h.Net.close()` (Q13 part 2) instead of being lost.

**Q5. Which separator or separators carry qualification?** (Only if Q1 is (a), or Q4 is (b) and the user also wants module qualification written before the name.)

- (a) `/` (Koka). Needs a touching rule for `a/b` against `list/size`: Koka's is that spaces separate division from qualification, and [syntax-space] is Salvo's precedent for a touching rule. Example: `list/size(xs)`, `xs.list/size()`.
- (b) `.` with a collision rule (Q6). Example: `list.size(xs)`.
- (c) `::`. Example: `list::size(xs)`; it is already the re-typing token.
- (d) `#` (Javadoc style). Example: `list#size(xs)`; needs the dump notation respelled.
- (e) Two characters, as today: `.` for uppercase descent and `@` for the postfix selector. Not a single character; it is the status quo.

*Recommendation: (e).* It is the only option that keeps the dot form and needs no new lexical rule. If a prefix form is wanted, `/` is the only one with prior art, and it needs the touching rule and a count of existing tight divisions.

*Status under D:* **settled by D**: `.` for everything, with casing and the rule of section 5.3 telling the readings apart, and the backtick where they cannot be. Option (b) is D; Q6 is answered by Q13.

**Q6. If `.` qualifies a lowercase module name in an expression (Q5 (b)), who wins when a local has the same name?**

- (a) Error, naming `size@list` as the fix. Example: with a parameter `list: List<Int>` and a visible module `std.core.list`, `list.size()` is an error asking which is meant.
- (b) The value wins.
- (c) The module wins.

*Recommendation: (a)*, in line with the no-shadowing and explicit-disambiguation rules. Not needed if Q5 is not (b). Note G4: today `main.tag(1)` already means `tag(main, 1)`, silently.

*Status under D:* **replaced by Q13 part 1**, which answers it with options (types choose, error, value wins) and the two fixes; its (a) is Q13 part 1 (b) and its (b) is Q13 part 1 (c); Q6 (c), "the module wins", has no counterpart and is dropped.

**Q7. Does the leading-dot shorthand cover tags and functions?** Today `.Sq` works for namespaced types and `.Null` is refused for a tag (G6).

- (a) **Extend `.Tag` to tags**, decided by the expected type like a bare tag. Example: `is .Null`, `let j: Json = .Num(3)`.
- (b) Keep it for namespaced types only.
- (c) Extend to functions on the expected type, `.cmp`. Not recommended: it would let the type of a position choose a function.

*Recommendation: (b).* A bare tag is already accepted whenever one union declares it; a second spelling for the same thing has little to add. (a) is cheap if the user wants `.` to read as "the arm of the expected type" everywhere.

*Status under D:* unchanged by D.

**Q8. Spelling of the signature selector, and what it covers** (only if Q2 is (a)).

- (a) `name@(T1, T2)` for the parameters, with an optional return tail `name@(T1) -> R` for return-type sets. Example: `let f = tag@(Str)`; `from_str@(Str) -> Int?`. The return tail reads like a lambda when a `{` follows on the same line (section 4.3).
- (b) `name(T1, T2)` as a value. Example: `let f = tag(Str)`. Collides with a call whose argument is a payload-less tag or a unit struct value (`Timeout`).
- (c) `fn name(T1, T2)`. Example: `let f = fn tag(Str)`. Reuses `fn` as a reference marker, and reads like a declaration.
- (d) `name@(T1, T2)` for the parameters **only**; a return-type set keeps being chosen by the expected type (as today, [fn-overload-return]). Example: `let f = tag@(Str)`; for a return-type set, `let a: Int? = from_str("1")` as today.

*Recommendation: (d), with the return tail left for later.* `@` already means "which declaration", and `@(` is unused in the parser today, so it needs no lookahead. Writing the function type inside the parentheses to carry a return (`from_str@((Str) -> Int?)`) is ambiguous with a one-parameter list whose parameter has a function type (`apply@((Str) -> Int)`), so I do not offer it. What the selector covers, in every option: generic overloads are written with their type parameters positional (`size@(List<T>)`), qualifiers are part of the type (`label@(Small Int)`), `...` and `?` parameters are written as they are (the duplicate check keeps them: "types only, type parameters positional, `...`/`?` kept", [fn-overload-same-union] quoting [fn-overload-duplicate]), and implicit parameters are not written because they do not separate alternatives (stated in [fn-overload-return]); I read both rules and did not test the selector against them. Return-type overload sets remain the one case with no selector by name alone (G2); they stay selected by an expected type. I did not try any of these forms in the parser.

*Status under D:* **not needed under D** (uniqueness replaces the selector). Still live if Q1 is (c).

**Q9. Does a slot identity name an overload by signature?** `Heap<Person>(cmp@Person)` carries `FnId::Named { name, at, module, qualify }`; two same-module overloads share an identity and the slot's fn type picks.

- (a) Unchanged: the identity is name plus module, the slot's fn type picks the overload.
- (b) The identity includes the signature, so `Heap<Person>(by_len@(Person))` and `Heap<Person>(by_len@(Str))` are different types even where the slot type would fit both.

*Recommendation: (a).* The slot has a function type, so selection by type always has an input; (b) matters only if a case appears where it does not. I did not look for one.

*Status under D:* **settled by D**: a slot identity is a full name, `Heap<Person>(Person.cmp)`, and there are no same-name overloads in one namespace to separate; option (a) holds.

**Q10. G5, the silent pick.** `apply_any(tag)` with a free `T` and two overloads compiles and binds `tag(Int)` (**run**). This is a defect against the rule as written ([fn-overload-ambiguous]: "no single most specific candidate is an error"), not a language decision, and it is not in ROADMAP.md (`grep apply_any ROADMAP.md` finds nothing; I did not edit ROADMAP.md, as this task writes only NAMING.md).

- (a) Treat it as a defect: record it in ROADMAP.md with this repro and fix it, so the error names the overloads and the remedy (`tag@(Int)`, or annotate).
- (b) Say it is intended (an un-inferred `T` is lenient [type-unknown-lenient]) and document it.

*Recommendation: (a).* It is the topic of this document (an unnamed overload chosen by position in the file). A possible cause, which I did not check: fitting the first candidate binds `T := Int` in a shared substitution so the second no longer fits.

*Status under D:* unchanged by D; the repro does not involve a qualified name.

**Q11. `by` and the module/function clash.** Today `by auto` refuses a name that is both a module and a comptime fn; `by @auto` names the module and `by auto@mymod` the fn.

- (a) Keep the two spellings. Example unchanged.
- (b) Under a uniform suffix rule, let the kind decide by casing or by a marker. Example: `by auto@mymod` for the fn and `by auto` for the module only (the fn needs a qualifier). Reverses the 2026-09-29 pair of spellings.

*Recommendation: (a).* The existing pair works, and the clash is rare.

*Status under D:* **reframed.** The comptime fn is `by mymod.auto` and the module keeps `by @auto` (Q17), so the clash is still a refusal of the bare `by auto`; option (a) with the second spelling shortened.

**Q12. Should the dump's spelling and the source spelling match?** The IR dump writes a declaration as `to_str(Int)@std.core.basic` (signature before `@`, module after, `Dumps.md` line 80) and the resolve dump as `size@app.svc`. C proposes `tag@(Int)` in source.

- (a) Keep them different; dumps are for reading, source is for parsing (user rule: dump notation must not resemble source punctuation, repo notes).
- (b) Change the dump to the source spelling, so a dump line can be pasted into a program: `tag@main@(Int)`, module first and signature last, as in 4.3.
- (c) Make the source accept the dump's order, `tag(Int)@main`, which collides with a call (Q8 (b)).

*Recommendation: (a).* The dump has to stay unambiguous where the source relies on context; copying a dump line into a program is not a goal anyone has stated. If (b), choose the order once and keep `@` for the module last.

*Status under D:* unchanged; the dump has no backticks and would print a full name (`std.core.seq.List.map`) where it prints `map(…)@std.core.seq` today, if the user wants dumps to match source.

**G4 and the questions (revised).** Under D, G4 (`main.tag(1)` read as `tag(main, 1)`) is decided by Q13 part 1 (a), not left to a silent reading: with the types-choose rule the dot call does not fit and the module call does, so it resolves to the module function.

**Q13. When are backticks required?** *Superseded by decision 1: no backticks. Part 2 survives as Q-B of NAMING_PLAN.md.* The user's direction is that they should be rare. Four things are asked.

*Q13 part 1: both readings, a value `list` and a module suffix `list` that declares the called function* (the rule is section 5.3; the common instance is a local named after its type next to a std.core module).

- (a) **Types choose, two pools** (the user's direction): check the call as the dot call `scale(list, 2)` and as the module call `list.scale(2)`, each against its own candidate pool (the existing ranking runs inside a pool only); take the reading with a fitting candidate; both fit is an error naming both fixes; neither fits reports both readings' failures. Example: `list.map((x) -> x + 1)` with a local `list: List<Int>` is the dot call, because no module suffix `list` declares a `map` (in today's std `map` is in `std.core.seq`); `list.parse("1")` is the module call `shop.list.parse("1")` even with that local, because `parse(list, "1")` fits nothing; `list.scale(2)` with both `scale(k)` in `shop.list` and `scale(xs, k)` visible is the error.
- (b) **Scope decides, error:** whenever a value and a module suffix declaring the function both exist, it is an error whatever the types. Example: `fn f(list: Mut List<Str>) { list.add("x") }` is an error because `std.core.list` is always visible and declares `add`; fixes ``` `list.add`("x") ``` and `add(list, "x")`. Rejected by the numbers: 58 existing calls, every local named like a std.core module.
- (c) **The value always wins**, silently. Example: with a local `list`, `list.parse("1")` is `parse(list, "1")` and fails; adding a local can change a call's meaning, usually loudly, not always. Today's G4 behaviour.
- (d) **Backticks always** for a lowercase module qualifier: ``` `list.parse`("1") ```. Never ambiguous, not rare. *A fallback outside the exclusive choice:* it is a style anyone may use beside (a), not a resolution rule.
- (e) **No dotted module prefix at all** (added in chat, 2027-02; the user agrees it is better than (a)). A lowercase head in an expression is always a value: `x.y(…)` is today's member call, then the uniform call ([fn-member-call], [fn-uniform]), and never a module call. Module qualification is written only in backticks. This removes the ambiguity rather than resolving it: no two pools, no speculative lambda checks, no both-fit error, no hover needed to know the reading. It is cheap only under D, where every function has a namespace (Q14), usually its type's or a capitalized one such as `Seq`, and bare names reach it (Q19), so the qualifier a program writes is almost always uppercase:

  ```salvo
  Seq.map(names, (n) -> n.size())     // instead of seq.map(…)
  List.empty()                         // Q15 (b)
  Json.eq(a, b)
  `shop.Person.cmp`                    // a module path: only when two modules declare the same full name
  `errors.Cancelled`                   // a type through its module, only where the bare name and the expected type do not settle it
  list.add("x")                        // a local `list`: always the value, whatever modules exist
  ```

  What it gives up: writing a lowercase module as a dotted prefix (`seq.map(…)`), which becomes `Seq.map(…)` (a namespace) or `` `seq.map`(…) ``. The `by` clause keeps its own module-suffix syntax for now (a separate position, Q11; the user wants to revisit it together with this option), and imports stay fully qualified. The member, uniform and module readings are then ordered, never pooled: a member of the receiver's type first ([fn-member-call], unchanged, including its shadow warning), then the uniform call; a backtick path is always a qualified name.

*Recommendation: (e)* (revised 2027-02; previously (a)). It is the only option with no resolution rule for a lowercase head, and D's renaming already supplies the uppercase namespaces that make module prefixes rare. (a) remains the fallback if the user wants lowercase module prefixes written with `.`: it is the error the user wants where a real ambiguity exists and keeps the idiomatic local `list` working; (b) is the same error one step earlier and would make the most natural variable names unusable next to std.core's modules (`lib/std/core/array.sv` line 154, `list.append(items)`, is such a call); (c) is the silent shadowing the user's rules forbid.

*The two fixes the error names* (options (a) and (b)):

- ``` `list.scale`(2) ```: the module function.
- `scale(list, 2)`: the value as first argument, in plain call form. It always works, needs no new syntax, and is what a dot call means anyway [fn-uniform]. **Recommended as the documented fix for the value.**

Is ``` list.`scale`(2) ``` valid? Yes: a quoted single segment is an ordinary name, and a dot outside backticks is a dot call, so it means the dot call on the value (and `` `list`.scale(2) `` the same). Not worth documenting: it is a second spelling of `scale(list, 2)` and reads as if quoting `scale` mattered; its real use is a name that is a reserved word (``x.`type` ``).

*Q13 part 2: a qualifier after a receiver dot.* Under (e) a module qualifier is only ever written in backticks, so this asks only about uppercase qualifiers. A lowercase module qualifier after `xs.` always needs backticks, since `xs.list.size()` is a field `list` of `xs` today: ``xs.`core.list.size`()``. Is an *uppercase* qualifier after a receiver, `h.Net.close()`, `xs.List.map(f)`, allowed without backticks? The parser already builds `Field(Field(h, Net), close)`; a field cannot be uppercase, so it can only be a path.

- (a) Yes: it is the replacement for `h.close@Net()` and `xs.size@core.list()`-style calls on a type or effect.
- (b) No: write `Net.close(h)` or ``h.`Net.close`()``.

*Recommendation: (a).* Without it, retiring `@Type` and `@Effect` (Q17) would remove the dot form for them (section 4.2, cost 1). Note it is a second spelling of `Net.close(h)`, which is true of the `@` form today.

*Q13 part 3: redundant backticks.* If the unquoted spelling would resolve to the same function (``` `list.size`(xs) ``` where no value `list` is in scope and `list.size(xs)` means the same), should the checker warn, as [fn-overload-at] does for an `@place` that changes nothing (user decision 2026-09-26)? (a) Warn. (b) Never warn; backticks are quoting, not a selector. *Recommendation: (b)*: a defensive backtick on a lowercase module path is cheap and stays correct when a value of that name appears later; the `@` precedent is about a disambiguation spelling, which a quoted name is also, so say so if (a) is chosen.

*Q13 part 4: reserved-word segments* (`ref`) need backticks in every option; there is nothing to decide beyond saying so.

**Q14. Where does a function's namespace come from?** (Applies if Q1 is (e).) Example from std: the two `map`s in `lib/std/core/seq.sv` (line 72, the iterator adaptor over `It`; line 138, over `List<T>`).

- (a) **The type the function is declared on** (a type's body, or `fn List.map(…)` written out, Lean-like), **plus an explicit capitalized namespace** for functions with no natural type; two functions with one base name in one namespace are an error naming both. Example: `namespace Seq { export fn map(it: Mut It, f, ?Next<It, T, [E]>) … }` and `namespace List { export fn map(list: List<T>, f) … }`; full names `std.core.seq.Seq.map`, `std.core.seq.List.map`; ``let f = `seq.List.map` ``.
- (b) **Derived from the first parameter's type.** `map(list: List<T>, …)` is `List.map` with nothing written; a bare type variable, a tuple or no parameter has none and needs (a)'s explicit form anyway.
- (c) **Explicit only**, Koka's `fun string/map(…)`, an author-chosen label that need not be a type (`range/list`, `concat/join`, section 3.1).

*Measured (section 2.6).* std declares only 2 functions in a type body (`type Number`), so under (a) the namespace of "the type it is declared on" gives std nothing by itself: the 187 same-module overloads that need a namespace would each be written, as about 45 `namespace` blocks (`Int` 27 functions, `List` 21, `Long` 21, `Str` 16, …) or as 187 dotted heads (Q20). Under (b) 148 of them are free and 39 (tuple, bare `T`, no parameters) need (a) as well. In every option 43 overloads still clash on one first type (claim-refined `get(list, index)`, `Mut`-refined `slice`, return-type `from_str` ×5) and need a second namespace or a rename; return-type sets fit `Int.from_str`, `Bool.from_str`, receiver-qualifier sets fit `NonEmpty List.first` (Q16), claim sets fit nothing and lose their one-name idiom.

*Recommendation: (a).* One mechanism (a namespace is written, or is a type's body), no hidden derivation that changes a function's full name when a parameter's type is edited, and (b) needs (a) as a fallback for 39 declarations, so it is two mechanisms. The std sweep for the 148 can be done by a script. It **narrows the fifty-seventh batch's Q87 (a)**: `Result<Int, Str>` and `Result<Bool, Str>` overloads of one function would share the namespace `Result` and clash, so they become one generic function or two names (section 6.7). Correction to the chat: the namespace is capitalized (section 4.4, rule 2), not lowercase.

**Q15. May type-named functions overload?** ([fn-type-named]; "qualifier" means two things, so this document says **namespace** for a name qualifier.) A type-named function's name is its type spelling, with key `Mut_List` for `Mut List` and `List` for `List`, so almost all are unique (section 2.6: `Map`, `Mut Map`, `Set`, `Mut Set`, `SortedSet`, `Mut SortedSet`, `SortedMap`, `Mut SortedMap`, `Mut Str`). The collisions are the same spelling with different signatures, both in `lib/std/core/list.sv`: `List()` (line 175) with `List(first, ...rest) -> NonEmpty List<T>` (183), and `Mut List()` (204, intrinsic) with `Mut List(first, ...rest) -> NonEmpty Mut List<T>` (207).

- (a) **Yes, as an exception:** a constructor is overloaded by shape (arity, variadic) like a Java constructor. `List()` and `List(1, 2)` stay.
- (b) **No: one per type spelling per module.** The extra constructors become functions in the type's namespace, as Rust's `Vec::new`: `List.empty()` and `Mut List.empty()`, with `List(first, ...rest)` keeping the spelling (or the reverse).

*Recommendation: (b), with the cost stated.* It makes "a name written in full never overloads" true without a hole, and `let f = List` stops being the G1 error for constructors. What it renames in std: the four heads above (two heads leave the type spelling, either the empty pair or the variadic pair), and their call sites. By regex over `.sv` and `.md` files, the zero-argument forms `List()` and `Mut List()` appear about 170 times in `lib/`, 8 in `examples/`, 380 in `crates/` and 30 in `docs/language/`; the element forms `List(x, …)` and `Mut List(x, …)` about 180 in `lib/`, 28 in `examples/`, 1,790 in `crates/` and 80 in docs. The cheaper rename is the empty pair (`List.empty()`); the idiom `Mut List<Int>()` becomes `Mut List.empty<Int>()` or `Mut List<Int>.empty()` (the second form puts type arguments before the dot, which `Tri<Int, Str, Bool>.X` already does in a type path; not tried in expression position). If the user is not willing to rename the empty constructor, (a) for these two sets is the fallback and the rest of D is unchanged. Provenance type-fns and functions on a union arm (they go into the union's namespace, section 6.7) need nothing new.

**Q16. What does `Mut List.empty()` mean?** (Only if Q15 is (b).)

- (a) **The namespace is the whole type spelling:** `empty` on `Mut List`, distinct from `List.empty`. Example: `Mut List.empty()` and `List.empty()` are two functions with full names `std.core.list.Mut List.empty` (namespace `Mut List`, key `Mut_List` internally) and `std.core.list.List.empty`. Matches how `Mut List` and `List` are already two type-named functions (keys `Mut_List` and `List`).
- (b) **`Mut` applied to `List.empty()`:** one function, `Mut` retypes its result. Needs an expression-level qualifier operator; the nearest existing thing is the re-typing `e :: -Mut` / `::=`, which removes qualifiers, so it is not the same.
- (c) **Backticks required:** ``` `Mut List`.empty() ```. Never ambiguous, not rare.

*Recommendation: (a).* It is the same rule [fn-type-named] already applies to constructors (the spelling with its qualifier is the name), it keeps functions separate when a mutable and an immutable form differ (`Mut List.slice` against `List.slice`, some of the 43 (those that clash on a receiver qualifier)), and it needs only a parser change from `Mut List(…)` to `Mut List.empty(…)`. I did not try the parse. The written form of the namespace key follows the existing flat key `Mut_List` only internally; sources write `Mut List`.

**Q17. Which `@` forms survive?**

- (a) **Replace all but `k@self`:** `eq@json` becomes `json.eq` (backticks only when ambiguous, Q13 part 1); `member@Effect` becomes `Effect.member`; `Cancelled@errors` becomes `errors.Cancelled`; `rename fn` is dropped as mostly unneeded.
- (b) **Replace the qualifications and keep the contextual selectors:** as (a), and also keep `self@Face`, `eq@[site]`, `by @auto`, which are not "where does this name live".
- (c) Keep `@` as it is beside D.

*Recommendation: (b).* `k@self` selects a handler's own `send fn` (a message to this actor, user decision 2026-09-15 [actor-self-send]); `self@Face` is the handler's own address as a face [handler-init]; `eq@[site]` is the function the stamping site sees [comptime-site-self]; `by @auto` says "this is the module" where a module and a comptime fn share a name [obligation-by]. None is a qualification by a module, namespace or effect, so D does not replace them, and the chat's "all but `k@self`" left these three out. `rename fn`: its second job, taking one overload out of the shared name so a refined overload can delegate to the plain one (the four uses in `lib/std/core/sorted.sv`, lines 456 to 459, and 15 in `crates/`), is done by naming the plain function differently (`min_opt`), which D's uniqueness rule forces. Drop it with D; keep it if Q1 is (c). Size of the sweep: `@` selectors in `lib/` 136, `examples/` 5, `crates/` 435 (section 2.5), of which `k@self`, `self@Face`, `[site]` and `by @` stay.

**Q18. Does a dot call search only the receiver's namespace?** (Prompted by Roc, section 3.8, and by Lean's generalized field notation, section 3.2; independent of Q1.)

- (a) **Uniform call, as today:** `x.f(a)` is `f(x, a)` with every visible `f` ranked by all argument types [fn-uniform]. Under D, `f` includes namespaced functions (Q19). Example: `names.sort_by_len()` over a `List<Str>` calls a user's own `sort_by_len(xs: List<Str>)`.
- (b) **The receiver's namespace only** (Roc): `names.size()` is `List.size(names)`. Example: the user's `sort_by_len` is not a method unless declared in `namespace List`.
- (c) **The receiver's namespace first, then the uniform call:** two rules for one call; against the user's "one rule for every spelling of a call".

*Recommendation: (a), and give the editor Roc's benefit without changing the language:* the LSP ranks completions after `xs.` with the functions in the receiver type's namespace first. (b) would stop generic receivers (`T`) from having methods at all and removes a use the language has today.

**Q19. Do bare names reach namespaced functions?** Today they do not (G8): `area(s)` is "no function named `area`", also inside the namespace.

- (a) **Yes, for functions:** a namespaced function is a candidate for its bare name, a dot call and an implicit of that name, ranked with the rest. Types and other members still need `X.Thing` (Modules.md). Example: `tag(7)` calls `Int.tag`; `names.size()` may call `List.size`.
- (b) **No:** a namespaced function is reached only by `X.f`; cross-namespace overloading by argument type then does not exist, which contradicts D's model.
- (c) **Only by opt-in**, as Roc's `import Color exposing [to_str]`: a module or name import brings the bare names.

*Recommendation: (a).* It is what "a call may write any suffix, down to the bare base name" means, and namespaced functions already compete with top-level ones by type once visible. It reverses the statement in Modules.md that a whole-namespace import does not flood the scope with bare names, for functions only.

**Q20. How is an explicit namespace written?** *Open; asked as Q-A in NAMING_PLAN.md.* Decisions 4 and 8 write the dotted head (`fn List.get`), but the recommendation below (a), the block, was written before them and [name-dot] still forbids the head, so the user has not yet decided it.

- (a) **The existing block:** `namespace List { export fn map(…) … }`. No new syntax; within a block the members are written `X.Thing` today and, with Q19 (a), bare too.
- (b) **A dotted head:** `export fn List.map(…)` (Lean's `def Nat.half`). Less nesting for the 187 std declarations; reverses [name-dot] (2026-10-31: a declaration's own name is one segment) and the 2026-09-26 decision that replaced `fn cmp@Person(…)`; also needs `Mut List.empty` handled (Q16).
- (c) **Type bodies only**, no namespace for a free function; a clash is then a rename. 45 blocks become 187 renames in std.

*Recommendation: (a).* It uses what exists and reverses nothing; with about 45 blocks for std's 187 functions the noise is moderate. Revisit (b) if the user finds the blocks heavy.

*Superseded: Q1 is decided (D), and decision 1 removed the backtick parts.* **The recommended package, for Q1 (e):** Q13 part 1 (a) with the plain-call fix, part 2 (a), part 3 (b); Q14 (a); Q15 (b) (fallback (a) for the two `List` sets); Q16 (a); Q17 (b); Q18 (a); Q19 (a); Q20 (a). If the user wants no new token and no sweep, Q1 (c) with Q2 (a), Q3 (a), Q4 (a), Q5 (e), Q8 (d) and none of Q13 to Q20.

**Q21. If D is chosen, is the qualified-path spelling backticks or a separator such as Koka's `/`?** *Decided (decision 1): `/`.* (Added in chat, 2027-02. The question assumes the D renaming is accepted, so every function has a unique writable name either way.)

- (a) **`/`**: qualification has its own operator everywhere: `seq/map(xs, f)`, `xs.seq/map(f)`, `errors/Cancelled`, and (for one spelling of everything) `Json/eq`, `List/map`. *Gains:* no ambiguity rule of any kind; `a.b` is always a value or member and `a/b` always a qualified name. *Costs:* `/` is division, so Koka's spacing rule (`total/count` against `total / count`) would join [syntax-space] and `salvo fmt` would have to enforce it; keeping `.` for type members (`Json.eq`) brings back a two-operator split; the common call gets noisier; it is unfamiliar to readers of Rust, Kotlin and TypeScript, where `.` is the path separator.
- (b) **Backticks with Q13 (e)**: `.` keeps one meaning (a member, or a path below an uppercase head); a module path is written `` `seq.map` `` and is rare, because D's namespaces carry the qualifier. *Gains:* the common case reads as in most languages; no new operator and no spacing rule; and, with (e), no ambiguity rule either, which was `/`'s main advantage. *Costs:* a new token (lexer, TextMate grammar, LSP spans); double-backtick spans for inline code in Markdown docs and doc comments.
- (c) **Backticks with Q13 (a)** (the two-pool rule): as (b), with lowercase module prefixes also written with `.` and resolved by types. *Cost:* the only rule in any option where the types decide what the text means.

*Recommendation: (b).* With Q13 (e) the backtick scheme has no resolution rule, so it keeps what makes `/` attractive and avoids the spacing rule and the second operator.

**Q22–Q27** are stated in section 1a (raised by the user's decisions of 2027-02); Q22, Q23, Q24, Q26 and Q27 are decided there, Q25 is settled by the lexical rule written in NAMING_PLAN.md section 4.

## 8. Not verified

> **Verified since (2026-12-17, `target/debug/salvo analyze` on scratch programs; NAMING_PLAN.md section 3):** V1 a namespace named `Idx` or `NonEmpty` beside the visible qualifier is accepted; V2 the same beside a qualifier of the same module; V6 `Pt.Idx.get` and `Idx.Pt2.get` both declare and call; V7 `List.empty<Int>()`, `List.mut<Int>()`, `List.mut(1, 2)`, `Str.mut()` all parse and check (so the `Mut List.empty<Int>()` item below is moot). Still unverified: `Fs.close(h)` and `h.Net.close()` (V13).

- **Koka:** read from the library and release notes this session (section 3.1); not verified: whether the compiler *requires* a qualifier for a second same-name declaration in one module; the semantics of "locally qualified names" in v3.0.1 and v3.2.0 beyond the release notes; the content of the implicits technical report (PDF); whether `xs.list/size()` is accepted; that `x/y` with no spaces is a qualified name in the compiler (read from the lexical grammar, Koka not run).
- **Lean:** how the elaborator resolves an ambiguous name reachable through two `open`s (I believe it elaborates each alternative and errors when several succeed); whether Lean resolves a local before a namespace in `a.b.c` (I believe a local wins); both believed, not checked.
- **Kotlin:** whether a local variable named like a package shadows it in `kotlin.collections.listOf()` (the spec says package names "can never clash with any other declared entity"; not tested); `::f` for overloaded `f` is from general knowledge.
- **Roc:** everything in section 3.8 is from the langref pages fetched 2026-12-16 (Static Dispatch, Modules, and, in the earlier pass, Types, Naming, Operators) and issue #7458; not verified: the old compiler's spellings before static dispatch; whether two members of one name in one `.{ }` block are an error; the "overloading was rejected for performance" rationale (gist only); when the `module(a).decode` proposal was replaced by the uppercase-alias form. I did not run Roc.
- **Rust, OCaml, Haskell, Swift, Gleam, Javadoc:** Rust from the reference page (extract stopped before the call lines); Gleam's import-name rule from its tour, and what Gleam does for a local named like an import not checked; the rest general knowledge.
- **Salvo, language:** how far the leading-path matching of imports goes ([mod-import]); that `import … as` cannot rename one overload (inferred); `size@list` against two modules ending in `list` (read, not run); whether `Type<Args>.name(…)` and `Mut List.empty<Int>()` parse in expression position (Q15, Q16: not tried); whether `Fs.close(h)` and `h.Net.close()` resolve (not tried; today's forms are `close@Fs(h)` and `h.close@Net()`); whether a namespaced function's flat key is what the backends emit for functions hoisted from type bodies (D would move many into namespaces; I did not read the emitters); the checker's exact treatment of a function name used as a value in `a.b(x)` beyond the run of `main.tag(1)` in the first pass.
- **Salvo, measurements:** the counts in 2.5 and 2.6 and in 5.3 are regex scans over source text (two passes over `lib/std` agree on 86 sets and 21 modules and differ by two functions, 271 against 273); the 58 calls of 5.3 assume that a lowercase receiver spelled like a module is a local and that argument count stands for "fits"; the "about 45 namespaces" is a count of distinct first-parameter type heads after stripping `Mut`, `NonEmpty`, `proj`, `linear`; Q15's call-site counts are regex counts over `.sv` and `.md` files and include doc examples.
- **Two-pool resolution (5.3):** how the checker would run two candidate pools, type a lambda per pool, and discard the losing pool's span-keyed table entries; the proposed `Ty::Unknown` exception; "fits" for a function used as a value; the worked-case table (sketches, not run through `salvo analyze`). The 58-call count uses arity as "fits".
- **LSP and editor:** the cost of per-segment spans for a quoted name, and the completion behaviour proposed in 5.3, are estimates; I did not read `lsp.rs` for them.
- **The G5 silent pick** was reproduced once on the current build; I did not find out why the ambiguity is not reported.
- **Module-level constants:** I found no module-level constant item (`const limit = 3` is "expected item, found `const`", **run**); the only module-level lowercase values are functions (G4). If a constant item is added, it is a value for the rule of section 5.3.

## 9. Review record

**First pass (the three-design version).** Three rounds of a read-only reviewer sub-agent (`gpu-reviewer`) checked claims about Salvo against `docs/language/`, `LANGUAGE_SPEC.md` and the parser, claims about other languages, the inventory and the questions. In all three rounds the reviewer's sandbox denied running `target/debug/salvo` and fetching pages, so the **run** marks of that pass rest on my own runs.

| Round | Findings | What changed |
|---|---|---|
| 1 | 33: `Ok(value)` and `Heap<…>(…)` wrongly listed as type-named fns; wrong rule cited for the signature selector's equivalence; `renamed_calls` gone from `crates/`; `refn` spelling; imports match a leading path; the casing sentence is stricter than the parser; G4 wording; the `@` site list; missing rule labels; Koka lexing and local qualifiers; ill-typed T2 examples; Q4 to Q8 overlaps; Q10 is a defect; §6.2. | All applied except the Koka library lookup (since done, section 3.1). |
| 2 | 8: Q8 (d) ambiguity; a spacing rule for `/` wrongly called contrary to Salvo's principles; leftover sentences; selector coverage; Q4's skip condition. | All applied. |
| 3 | 7: a leftover cell in the §4.4 table; gap counts against Q1; "three" and "four" shortening rules; `self@Face` tied to the dot form; a Dumps.md line citation; Q8 coverage labels. | All applied by the author; no fourth round then. |

**Second pass (this revision: D, backticks, Roc, Q13 to Q20).** The agent `gpu-reviewer` named in the task is not among the agents available in this session, so three rounds ran on `gpu-research` with a read-only brief (no edits, no builds, scratch programs only under `tmp/`). It could run `salvo analyze` and fetch pages, and checked claims against `docs/language/`, `LANGUAGE_SPEC.md`, the parser (`parse_postfix_from`) and the checker (`namespace_path_of`, the `Expr::Field` callee handling), recounted std, and read Koka, Kotlin and Roc sources.

| Round | Findings | What changed |
|---|---|---|
| 1 (BLOCKED) | 17: the `list.map` example named a module that does not declare `map` (it is in `std.core.seq`); §2.6 said no type-body functions while listing 2; stale "three designs" in §6.4; a wrong Q13 letter in §6.6; the "fits" rule undefined for lambdas, implicits and unknown types; 273/187 against 271/185 (two regex passes); stale §9; line-number references drifted; `[lsp-refactorings-built]` is a memory name, not a rule label; `fip fun` in Koka's `list.kk`; Roc "lowercase head" holds only in expressions; Kotlin cell overstated; Q13's option (d) not exclusive. Confirmed: the parser builds one `Field` tree for `a.b(x)` whatever `a` is; the backtick is free; the 58-call and 86-set counts reproduce; the Koka and Roc quotes match; G3 and G8 reproduce. | All applied. Examples now use `seq.map`, `list.add` on a `Mut List`, and a sketched `shop.list`. |
| 2 (APPROVED, nine should-fix) | the orchestrator's revised Q13 (two candidate pools, never ranked against each other) was reviewed: stability holds across pools, not inside one (ranking inside a pool is today's); `add` takes a `Mut List` so the example local must be `Mut`; the `Ty::Unknown` both-fit error contradicts [type-unknown-lenient]; lambdas are typed per pool and the losing pool's span-keyed table entries must be dropped; Kotlin and Lean wording; bare `Q13` references; "the 43" in Q16; §8 gaps. | All applied: stability bullets rewritten, the Unknown exception stated as a proposal, per-pool lambda typing described, §8 extended. |
| 3 (APPROVED) | five bare `Q13` references, two Lean bullets in §8, one missing line on option (d). | Applied except the line on (d), which is stated in Q13. |

**Not resolved by review.** The behaviour of Kotlin, Lean and Gleam for a local named like a module or package (section 8); whether `Fs.close(h)`, `h.Net.close()` and `Mut List.empty()` parse and resolve; how the checker would run two pools without double-recording span-keyed tables; the worked-case tables are sketches, not `salvo analyze` runs.
