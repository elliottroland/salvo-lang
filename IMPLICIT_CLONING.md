# Implicit cloning in the emitted code

## 1. Purpose

The user wants every implicit clone gone from the code the backends emit.
An implicit clone is a copy in the generated code that the Salvo program did
not ask for. Salvo's own `copy` (and `.copy()`) is explicit and is not
counted here, and neither is copying a `Copy` scalar. What is counted is any
`.clone()`, `.to_string()` / `String::from` / `.to_owned()` that makes an
owned string out of a borrowed or literal one, `.cloned()`, `.to_vec()`, and
any other deep copy the Rust emitter writes to get an owned value out of a
borrowed one or to duplicate a value. The Kotlin backend and std's host files
are covered briefly at the end.

This document is a census taken on 2026-11-29, and it is worked through one
case at a time as the language evolves. When a case is fixed, its section is
deleted from here and the fix is recorded in COMPLETED.md's decision log,
following the AGENTS.md rule for retiring a working document. A case whose
fix needs a language decision (class C) goes to the user first.

Each case is classified by what removing the clone would take:

- **(A)** a Rust spelling fix only, with no Salvo rule changed;
- **(B)** the planned *lent form* for generics: a Rust trait giving each type
  the form a kept value of it takes (`&A`, `&str`, the scalar itself,
  `Union2<&A, &B>` for a union, since kept-ness distributes over the arms),
  so a generic body holds a kept `T` as `Ref<'a, T>` instead of `&T`, and an
  owned `T` comes only from an explicit `copy`. It is built ([rs-lent]); its design,
  the user's decisions and the packages are COMPLETED.md's "Design record: the
  lent form", and what it left is ROADMAP.md §0cg. (The lent form is unrelated to this
  backend's existing *views*, [rs-view].);
- **(C)** a language decision, because Salvo's semantics currently require a
  copy at that point;
- **(D)** unclear, with what to find out.

Handle clones (an `Arc` bump that shares, never a deep copy) are listed
separately in section 3.5.

## 2. Summary

Counts are clone spellings in the emitted Rust of `examples/*/rust` and the
Rust golden snapshots, with each std module counted once (section 6 says how).
"Mixed" means the regex bucket holds several cases; the split is by
inspection of the samples.

| # | case | where | class | correctness | count |
|---|---|---|---|---|---|
| 2 | A copy of a value whose `Mut` elements are written later | `body.rs` `borrow_local` 2482, captures 6176–6187 | C | **silently wrong** (binding variant known, stored-closure variant new) | 0 |
| 4 | A string literal in a lent position | `body.rs` 3146 with `borrow` 2971 | A | no | 236 |
| 5 | Captures of a `once` closure | `body.rs` 6176–6187 | A | no | 19 |
| 6 | A reassigned name owns its value from the start | `body.rs` 2315–2331, 4350–4359 | A (one shape D) | no | 4 + mixed 24 |
| 7 | Moves the IR does not mark as consuming | salvo-core consume marks, rendered at `body.rs` 3172–3185 | A | no | mixed 24 |
| 8 | A branch value or interpolated part that is only read | `body.rs` 3159–3185 | A | no | 0 seen |
| 9 | Destructuring a kept or borrowed value | `salvo-core/src/ir/build/body.rs` 676 + the value read | A | no | 3 |
| 10 | `for` over a kept container | `body.rs` 4544, 4707 | A | no | 8 |
| 11 | `?.` chains | `body.rs` `safe_nav_chain` 3845 | A | no | 0 seen |
| 12 | Kept variadic tails | `body.rs` 3311–3318, `intrinsics.rs` 84–88 | A (B for a generic element) | no | 2 |
| 13 | Handler constructor parameters stored in state | `ir_emit/decls.rs` 1079–1086 | A | no | 16 |
| 14 | Mixed-spawn constructor arguments | `ir_emit/actors.rs` 318–327 | A | no | 0 seen |
| 15 | Protocol names registered at start-up | `actors.rs` 583, 655 | A | no | 76 |
| 18 | Stored and thread closures own their captures | `body.rs` 6176–6187 | C | silently wrong with `Mut` elements (case 2); fails rustc for a kept `Str` capture (new) | 2 |
| 19 | Immutable data given to a consuming position | [fate-partial-move] rendering, `body.rs` 3183 | C | no | mixed 12 |
| 20 | Immutable data read before a later argument writes its root | `body.rs` `call_args` 4725 [rs-mut-arg-hoist] | C | no | 0 seen |
| 21 | std API answering owned copies out of kept values | `intrinsics.rs` 362–368, std `.sv` signatures | C | no | 2 + 1 |
| 22 | A string literal in an owned slot | `body.rs` 3146 | D | no | 275 |
| 23 | A generic callee's borrowed result read as a value | `body.rs` `deref_scalar` 6402–6470 | D | unknown | 0 seen |
| 24 | A consuming fn adapted to a lending slot | `body.rs` 5742 | D | unknown | 0 seen |
| 25 | A kept span slot regroups a clone of its argument | `body.rs` `convert_union` 3933, at a kept `T \| Box<C>` slot ([generic-union-span]) | B | no (a `Mut` slot not tried) | 0 seen |
| H | Handle clones (`Arc`), section 3.5 | several | not a deep copy | no | 126 |

Cases 1 and 3 were fixed on 2026-11-29; their sections below say what is
left of them. Cases 16 and 17 (class B) were removed by the lent form on
2026-12-02 (the lent form's packages 2 and 3, BACKEND_SPEC.rust.md [rs-lent]);
their numbers are kept free.

Not counted as implicit: 264 explicit `copy` spellings ([rs-copy], `body.rs`
~7640–7705), 45 `((a).clone()) as i32` of a `usize` address (a `Copy`
value, `intrinsics.rs` 251), and 8 `.clone()`s inside the
`const _: fn() = || { … }` contract stubs of std's platform types, which never
run.

## 3. The cases

Every Rust excerpt below was produced by
`target/debug/salvo compile --src notes/census-cases/<case> --backend rust --target tmp/<case>-out`
on the compiler at the time of writing. Where a case is a correctness
problem, both backends were run with `salvo run`.

### 3.1 Correctness bugs

#### 1. Narrowing a union to several arms (fixed 2026-11-29)

Fixed: a union narrowed to several of its arms is now a union of borrows of
the arms it keeps, and the lost write is gone (COMPLETED.md's decision log,
"Narrow a union of borrows without cloning it"; BACKEND_SPEC.rust.md
[rs-opt-borrow]). What is left of it, kept on purpose:

- **A narrowed name read where the IR needs the owned union** copies it at
  that read, arm by arm (`(match o__1_ { U1(__v_) => U1((__v_).clone()), …
  })`): `let v = o ?: B { … }` with `o: A | B | None` kept binds an owned
  `A | B`. The binding owns its value, as a reassigned name does (case 6),
  and Kotlin shares the arms; removing it means holding `v` as a union of
  borrows too, which its other arm (a fresh `B`) does not allow without the
  lent form. A copy of `Mut` arms there is refused
  (`rs-opt-borrow:mut-copy`), never made.
- **A narrowing a closure captures** is an owned copy, as before: a kept
  (`move`) closure clones its captures into itself, and a union of borrows
  would not outlive the frame it borrows from (`Probe { f: () -> show(u) }`
  failed rustc's `'static` bound). Case 5 (`once` captures) and case 18
  (stored closures) are where it goes; a written one is refused.
- *(A narrowed name at a generic `UnionN<T, S>` slot is no longer copied:
  the slot takes the lent form, 2026-12-02.)*

#### 2. A copy of a value whose `Mut` elements are written later (C, silently wrong)

A list of `Mut` elements given a second name that a closure captures, or
captured by a stored closure, is a clone on Rust, so a later write into the
elements through the original does not reach it. Kotlin shares the list.

```salvo
struct Player canbe Mut { hp: Int }
struct Probe { f: () -> Int }

fn heal(xs: List<Mut Player>) -> None {
    for p in xs {
        p.hp = 9
    }
}

fn main() [use] -> None {
    use StdConsole()
    let xs = List(Mut Player { hp: 1 })
    let u = xs
    let g = () -> (get(u, 0) ?: unreachable!()).hp
    heal(xs)
    println("binding: ${g()}")
    let ys = List(Mut Player { hp: 1 })
    let probe = Probe { f: () -> (get(ys, 0) ?: unreachable!()).hp }
    heal(ys)
    let f = probe.f
    println("stored: ${f()}")
}
```

```rust
let mut u: Vec<crate::Player> = xs.clone();
let mut g = || -> i32 { … u[__h1__].hp … };
crate::heal(&mut xs);
…
let mut probe: crate::Probe = crate::Probe { f: std::sync::Arc::new({ let mut ys = ys.clone(); move || -> i32 { … ys[__h2__].hp … } }) };
crate::heal(&mut ys);
```

```text
rust:   binding: 1   stored: 1
kotlin: binding: 9   stored: 9
```

The binding variant is ROADMAP's open defect "A copy of a binding where the
precedent's `Mut` elements are written" (ROADMAP.md ~1048). The
stored-closure variant is not recorded there: `rs-mut-field:kept-closure`
refuses it for a value holding a `Mut` *field*, but not for a list of `Mut`
elements.

**Why.** `borrow_local` (`body.rs` 2482–2510) will not bind a captured name as
a borrow, so `let u = xs` takes a value (`value_into`, a clone). The closure
stored in a field is a `move` closure, and every capture is cloned into it
(`body.rs` 6185–6186, case 18). The checker treats neither as a problem:
a call writing a list's `Mut` elements is not a mutation event of the list,
so nothing is poisoned. The `rs-mut-field:copied-binding` and
`:kept-closure` refusals (`body.rs` 2381, `holds_mut_field` in
`ir_emit/mod.rs` 544) look only for `Mut` fields.

**Removing it (C).** Rust cannot hold a borrow of `xs` in `g` across
`heal(&mut xs)` (E0502), so sharing needs either interior mutability or a
program the checker refuses. The decision:

- (a) refuse on Rust only: extend `holds_mut_field` to types holding `Mut`
  elements, so both refusals cover lists. The clone stays where the program
  is accepted, and Rust refuses a program Kotlin runs.
- (b) the checker treats a call writing a list's `Mut` elements as a mutation
  of the list ([fate-poison]), so `g` and `u` are poisoned at `heal(xs)` on
  both backends. With the alias poisoned, `u` can be a borrow and the clone
  goes.
- (c) a captured alias or stored closure captures a snapshot. This changes
  Kotlin and makes the copy a rule rather than an accident.

**Recommendation:** (b) for the binding, since it removes the clone and
makes both backends agree; the stored closure follows case 18's decision.

### 3.2 Class A: Rust spelling fixes

#### 3. Widening a union into a kept parameter (fixed 2026-11-29)

Fixed with case 1: a re-wrap into a wider kept slot is built from the value
where it stands ([rs-union-convert], COMPLETED.md's decision log).

#### 4. A string literal in a lent position (A)

A literal handed to a kept `Str` parameter or compared is first made a
`String`.

```salvo
fn flag(s: Str) -> Bool => s { return s == "true" }
fn main() [use] -> None {
    use StdConsole()
    println("plain")
    println("${flag("true")}")
}
```

```rust
return (&s[..] == &String::from("true")[..]);
crate::std_core_console::println__Str_(&__handle__2_, &String::from("plain"));
crate::std_core_console::println__Str_(&__handle__2_, &format!("{}", crate::flag(&String::from("true"))));
```

**Why.** `ExprKind::Str` always renders `String::from("…")` (`body.rs` 3146),
and `borrow` (2971) lends a non-place as `&value` ([rs-borrows]: "a non-place
argument in a borrowed position is borrowed where it stands").

**Removing it (A).** In a lent `Str` position (a `&str` slot, an operand of
`==`), a literal is `"…"`; at a `&String` slot of a generic it stays as is
(case 17). The literal case already exists for `T = Str in _` (`&"def"`,
[rs-str-borrow]).

#### 5. Captures of a `once` closure (A)

A lambda handed to a `once` parameter is a `move` closure, and each capture
is cloned into it, although the callee's `impl FnOnce` is not `'static` and
the closure could borrow.

```salvo
struct Big { items: List<Str> }
fn run<Q>(f: once () -> Q) -> Q => !f { return f() }
fn main() [use] -> None {
    use StdConsole()
    let big = Big { items: List("a", "b") }
    let n = run(() -> size(big.items))
    println("${n} ${size(big.items)}")
}
```

```rust
let mut n: i32 = crate::run({ let mut big = big.clone(); move || -> i32 { … } });
```

In `examples/cli` this is 19 clones: 16 of the whole parsed-arguments map
`found`, one per field of each derived `FromArgs` struct, and 3 of a string
`s`
(`crate::std_args::eval({ let mut found = found.clone(); move || … })`;
`eval` is `fn eval<Q>(f: once () -> Q)`, `lib/std/args.sv` 1975).

**Why.** The closure emitter (`body.rs` ~6170–6187) clones every capture of a
`move` closure (`let mut {n} = {n}.clone();`, `self.{n}.clone()` for a state
field), and [fn-once] makes every `once` lambda a `move` closure.

**Removing it (A).** A `once` closure not stored and not sent to a thread can
capture by reference: `let big = &big; move || …`, or a plain closure. A
capture at its last use can be moved instead of cloned.

#### 6. A reassigned name owns its value from the start (A; one shape D)

A local that is reassigned later is stored owned, so binding it from a
borrowed value copies, even when the program only reads it until the
reassignment. This is the user's known case 3 ([rs-opt-borrow],
BACKEND_SPEC.rust.md ~2690).

```salvo
fn shout(s: Str) [Console] -> None => s {
    let t = s
    if size(t) > 1 { t = "long" }
    println(t)
}

fn pick(k: A | B, fresh: Bool) -> Int => k {
    let j = k
    if fresh { j = A { n: 7 } }
    return show(j)
}

fn main() [use] -> None {
    use StdConsole()
    let s = name()                     // Str?
    if s is Str k {
        k = "${k}b"
        println(k)
    }
    let a = "x"
    let b = "y"
    println(b)
    b = a
    println("${a} ${b}")
}
```

```rust
let mut t: String = s.to_string();
let mut j: crate::unions::Union2<crate::A, crate::B> = (match k.clone() { crate::unions::Union2::U1(__v_) => crate::unions::Union2::U1((__v_).clone()), crate::unions::Union2::U2(__v_) => crate::unions::Union2::U2((__v_).clone()), … });
let mut k = s.as_ref().unwrap().clone();
b = a.clone();
```

Both backends print the same. In std, `let k = key` over a `Str?` in
`lib/std/args.sv` emits `(match key.clone() { Some(__v_) => Some((__v_).to_string()), … })`
twice, and `let acc = init` in `reduce` over an iterator, whose `init` is kept
(`lib/std/core/seq.sv` 128), emits `let mut acc: A = init.clone();` (that one
is case 21's).

**Why.** `let_stmt_plain` (`body.rs` 2315–2331, "such a local owns its value
from the start [rs-borrow-locals]", ROADMAP §2d item 11) clones a union of
borrows arm by arm (`own_borrowed_union`, 4091); a plain place falls through
to a value read because `borrow_local` (2482) refuses an assigned name. An
`is` binding reassigned as a whole is cloned so the write leaves the subject
alone (`narrow`, 4350–4359, [rs-narrow-mut]).

**Removing it (A).** The value is only read before the reassignment, so the
local can hold either a borrow or an owned value: `Cow<'_, str>` for a string,
a borrowed-or-owned union, or [rs-repoint]'s variable split when the old value
is dead at the assignment (here it is not: `t` flows out of the `if`). The
`is` binding can start as a borrow of the subject's payload and be shadowed
by the owned value at the assignment.

The generic shape, a local of a type variable seeded from a lent parameter
and assigned only other lent values, is fixed (2026-12-02, §3.3).

The shape `b = a` with `a` still live afterwards is **(D)**: `b` can borrow
`a` only if nothing writes `a` while `b` is live. Find out whether the
checker's links already say so; otherwise sharing needs a shared string
representation.

#### 7. Moves the IR does not mark as consuming (A)

Several reads are the last use of an owned value, and the checker treats them
as moves, but the IR does not mark the read consuming, so the emitter clones
instead of moving.

```salvo
fn refine(v: Str) -> Str? => !v {
    return if v is Str { v } else { None }
}

fn pick() -> Str? {
    let first: Str? = None
    let here = given()
    if here !is None { first = here }
    return first
}

fn build() -> Ok List<Str> | Err Int {
    let out = Mut List<Str>()
    add(out, "a")
    let done: List<Str> = out
    return ok(done)
}

fn main() [use] -> None {
    let a = P { name: "a" }
    let b = P { name: "bb" }
    let t = if size(a.name) > 0 { a } else { b }   // the checker: `t` takes ownership
    …
}
```

```rust
Some(v.clone())                                   // refine: `v` is owned and dead
first = Some(here__1_.to_string());               // the narrowed `here`, dead after
let mut done: Vec<String> = out.clone();          // a `Mut` drop of a dead local
let mut t: crate::P = if … { a.clone() } else { b.clone() };
```

The census found the same in std: `reduce` over a list declares `=> !init`
(`lib/std/core/seq.sv` 188) and emits `let mut acc: A = init.clone();` with
`mut init: A` owned; `lib/std/fs.rs` emits `let mut done: Vec<String> =
out.clone()` and `… = buf.clone()`; and `examples/cli` has five
`Some(v.clone())` from the `refine`-shaped closures its `FromArgs` derive
writes.

**Why.** A read renders as a move only when the IR marks it `consume`
(`body.rs` 3172–3185, [rs-read-mode]); the marks are set by the IR builder in
salvo-core, which misses branch tails, an assignment of a narrowed local, and
a binding through a coercion (`DropMut`).

**Removing it (A).** Mark these reads consuming in the IR builder (the
checker already knows: it reports a later use as use-after-move). This is a
core fact, not a Rust spelling, but no Salvo rule changes; Kotlin ignores the
mark.

#### 8. A branch value or interpolated part that is only read (A)

A field read as the value of an `if` arm, or a narrowed string interpolated,
is cloned although the result is only lent or formatted.

```salvo
fn pickname(p: P, q: P, c: Bool) -> Int => p, q, c {
    let t = if c { p.name } else { q.name }
    return len(t)
}
// in main, with s: Str?
println("${s ?: unreachable!()}")
```

```rust
let mut t: String = if c { p.name.clone() } else { q.name.clone() };
return crate::len(&t);
…
format!("{} …", if s.is_some() { let mut s__3_ = s.as_ref().unwrap(); s__3_.to_string() } else { … })
```

**Why.** An `if` used as a value is a value position, and a value read of a
non-Copy field clones (`body.rs` 3183, [rs-read-mode]); [rs-borrow-locals]
binds a borrow only for a pure place, not for a branch expression. An
interpolated part is treated as a value ([rs-read-mode]'s last bullet).

**Removing it (A).** Lend the branch value when every arm is a place and the
binding is only read (`let t: &str = if c { &p.name } else { &q.name };`).
`format!` borrows its arguments, so an interpolated place needs no clone.
No instance was found in the examples or goldens; the regex bucket that would
hold them (`c-field-into-owned`) is mostly case 19.

#### 9. Destructuring a kept or borrowed value (A)

`let (a, b) = t` and `let { name: n, age: g } = p` copy the whole value
first when it is kept.

```salvo
fn split(t: (Str, Str)) [Console] -> None => t {
    let (a, b) = t
    println("${a} ${b}")
}
```

```rust
pub fn split(console_: &crate::std_core_console::Console, t: &(String, String)) {
    let mut __destructured__1_: (String, String) = t.clone();
    …
```

The same for a struct (`let mut __destructured__1_: crate::P = p.clone();`)
and a narrowed optional tuple. Std has three (`lib/std/args.sv`,
`lib/std/fs/path.sv`). An owned local destructured is consumed by the checker,
so it moves; `notes/census-cases` probed that a `Mut List` destructured from a tuple
cannot be observed through the tuple afterwards (use after move).

**Why.** The IR builder lowers a pattern `let` to a fresh local bound to the
value (`destructure_value`, `salvo-core/src/ir/build/body.rs` 676), and that
local is a value read of a kept place, hence a clone.

**Removing it (A).** Bind the fresh local by reference
(`let __d = &t; let a = &__d.0;`), or let the pattern match a reference
(`let (a, b) = t;` with `t: &(String, String)` binds `&String`s).

#### 10. `for` over a kept container (A)

A loop over a kept container whose element type is not a projection yields
owned copies of the elements, even when the body only reads them.

```salvo
fn total(xs: Array<Str>) -> Int => xs {
    let n = 0
    for x in xs { n = n + size(x) }
    return n
}
// in main: for y in Set("s") { println(y) }
```

```rust
for mut x in xs.iter().cloned() {
for mut y in crate::platform_std_core_set::each(&set).map(|__x_| __x_.clone()) {
for mut z in crate::platform_std_core_sorted::each(&ss).map(|__x_| __x_.clone()) {
```

A `List` subject iterates by reference (`list.iter()`), so only arrays, sets
and sorted sets show it here; std has 3 `.iter().cloned()` (`array.sv`,
`string.sv`, `bytes.sv`) and 5 host `each(…).map(clone)` (`set.sv`,
`sorted.sv`).

**Why.** `for_iter` (`body.rs` 4707) answers `.iter().cloned()` "when an owned
element is needed from a kept one" ([iter-for-native]); a host container's
`each` arm (`body.rs` 4544) clones each item since "the host's items may be
borrows or values".

**Removing it (A).** Iterate by reference (`xs.iter()`, `each(&set)`) and bind
the loop variable as a reference, as the `List` path does, unless the body
consumes the element. In std's generic bodies a by-reference element held
where a `T` is wanted needs the lent form (B).

#### 11. `?.` chains (A)

A `?.` chain copies the receiver and each link, then answers an owned value.

```salvo
struct In { name: Str }
struct Out { inner: In? }
fn nav(o: Out?) -> Int => o {
    let n = o?.inner?.name
    return if n is Str { size(n) } else { 0 }
}
```

```rust
let mut n: Option<String> = o.clone().and_then(|__nav1__1_| __nav1__1_.inner.clone()).map(|__nav2__2_| __nav2__2_.name.clone());
```

Here `o` is `Option<&Out>`, so `o.clone()` is a `Copy` of the reference, but
`inner.clone()` copies the `In` and `name.clone()` the string. On an owned
receiver `o.clone()` copies the whole `Out`. No instance in the examples or
goldens.

**Why.** `safe_nav_chain` (`body.rs` 3845–3880) renders the receiver with
`self.value` and each link's field read as a value; "a non-`consume` field
read `.clone()`s / copies through either".

**Removing it (A).** When the result is only read, walk borrows:
`o.and_then(|x| x.inner.as_ref()).map(|y| y.name.as_str())`, giving
`Option<&str>`, and `(o).as_ref()` first on an owned receiver. A `Mut` case
was probed: `let l = o?.xs` then `add(l, 2)` is refused by the checker (the
binding takes ownership), so no lost write.

#### 12. Kept variadic tails (A; B for a generic element)

Every variadic tail is passed as an owned array (a `Vec`, wrapped
`crate::lent::SalvoArray(..)` since 2026-12-02, [rs-array]; the snippet below
leaves the wrapper out), so a part the caller keeps is cloned into it, even
when the callee only reads the tail.

```salvo
fn varia(...parts: Array<Str>) -> Int => parts { … }
fn main() [use] -> None {
    let a = "x"
    let rest = array_of("y", "z")
    let sb = Mut Str(a, a)
    let sc = Mut Str(...rest)
    println("${varia(a, a)} ${varia(a, ...rest)} …")
}
```

```rust
let mut sb: String = crate::std_core_string::Mut_Str(vec![a.clone(), a.clone()]);
let mut sc: String = crate::std_core_string::Mut_Str(rest.clone());
crate::varia(vec![a.clone(), a.clone()])
crate::varia({ let mut __v_ = Vec::new(); __v_.push(a.clone()); __v_.extend(rest.iter().cloned()); __v_ })
for mut x in parts.iter().cloned() {           // inside varia: case 10
```

`Mut Str(...)` and `mut_bytes(...)` are readers: they keep their tail
(`linear-variadic-tails`), and std has two `mut_bytes(vec![x.clone()])`.

**Why.** [fn-variadic]: "a spread the callee consumes moves its array in; one
it keeps is copied, the caller's array staying usable" (`body.rs` 3311–3318);
the intrinsic path does the same for a borrowed forward (`owned_vec`,
`intrinsics.rs` 84–88).

**Removing it (A).** A kept tail is lent, so it can be a slice of the parts'
lent forms: `&[&str]` built as `&[&a[..], &a[..]]`, and a sole spread of a
kept array passed as `&rest`. This changes how a kept variadic parameter
renders (`&[&str]` rather than `&[String]`). For a generic element (`...xs:
Array<T>`) the slice element is `Ref<'_, T>`, which needs the lent form (B).

#### 13. Handler constructor parameters stored in state (A)

A stateful handler's constructor parameter is cloned into its own field.

```salvo
handler Named(who: Str) for Greeter {
    state {
        count: Int = 0
        label: Str = "${who}!"
    }
    …
}
```

```rust
pub fn new(who: String) -> Self {
    Self {
        who: who.clone(),
        count: 0i32,
        label: format!("{}!", who)
    }
}
```

There are 16: 9 in examples (`examples/cluster`, `examples/actors`,
`examples/time`), 6 in std (`std/net.sv`), 1 golden.

**Why.** `handler_decl` (`ir_emit/decls.rs` 1079–1086) writes
`{0}: {0}.clone()` for every constructor parameter of a handler with state,
so later state initializers can still read the parameter.

**Removing it (A).** Evaluate the state initializers into locals first, then
move the parameters: `let label = format!("{}!", who); Self { who, count: 0, label }`.

#### 14. Mixed-spawn constructor arguments (A)

A mixed spawn (an actor whose handler also has sync members) evaluates each
constructor argument once, clones it into the servant and moves it into the
façade.

```salvo
handler Counted(name: Str) for Random { mailbox { capacity: 8 } … }
fn main() [use, spawn] -> None {
    use StdConsole()
    let rng = spawn Counted("seven")
    use rng
    println("drew ${next()}")
}
```

```rust
let mut rng: crate::Random = ({ let __c0_ = String::from("seven"); let __h_ = crate::Counted::new(__c0_.clone()); … crate::Random::shared(crate::__Fac_Counted_ { __addr_: __a_, name: __c0_ }) });
```

**Why.** `actors.rs` 318–327 (`servant_args.push(format!("__c{i}_.clone()"))`):
the servant runs on the actor's thread and the façade's sync members read the
parameters on the caller's thread ([rs-mixed], BACKEND_SPEC.rust.md ~4066).

**Removing it (A).** Give the façade only the parameters its sync members
read (here `next` reads none, so `name` need not be stored twice), and share
the rest through an `Arc` (constructor parameters are immutable).

#### 15. Protocol names registered at start-up (A)

Each program's `main` registers its protocols as owned strings:
`crate::scheduler::salvo_set_protocols(vec![("Faults".to_string(), crate::std_core_actor::__PROTO_Faults_.to_string())])`,
and a protocol value is built as `Protocol { name: "E".to_string(), hash: __PROTO_E_.to_string() }`
(`actors.rs` 583, 655). These are compiler constants, not program values (76
spellings, about one registration per example). **Removing it (A):** the
runtime takes `&'static str`.

### 3.3 Class B: needs the lent form

Cases 16 (a generic over `T | S` called at `T = A | B`, which failed rustc)
and 17 (a kept `Str` at a generic `&T` slot, copied with `to_string`) are
gone: a kept `T` is `Ref<'_, T>`, so `pair<A | B, C>(u)` lends
`Union2<Union2<&A, &B>, &C>` by moving the borrows, and `bigger::<String>(a,
b, …)` takes the `&str`s as they are (run data `types/lent_generics.sv`).
A generic answering a value it was lent (`pick<T>(a: T in ?r, b: T in ?r,
c) -> T in ?r`, no locator) copied it with `Own::own` at each `return`, which
at `T = A`, `A | B` or `Str` over owned locals cloned the struct, each arm or
the string; it answers `crate::lent::Ref<'a_, T>` now, and the caller holds
the borrow (2026-12-02, run data `types/lent_results.sv`). So does a generic
local seeded from a lent parameter and assigned others (`let best = a`, then
`best = b`): it holds the lent form, each value shortened to its lifetime
(`Lent::shorten`), where it was `Own::own` at the `let` and at each
assignment (case 6's generic shape).
What class B still covers: the generic half of case 12, std's generic
bodies in case 10, and case 25.

#### 25. A kept span slot regroups a clone of its argument (B)

Found 2026-12-03 (DISPATCH_OVER package 3, ROADMAP §0cf). A kept generic
parameter whose union has one bare variable arm beside another
(`x: T | Box<C>`, or `...T | Box<C>`; [type-union-spread],
[generic-union-span]) is rendered `&Union2<T, Box<C>>`, a borrow of a union
that owns its arms. Called with `w: Str | Int | Box<A>`, `T` binds the
two arms `Box<C>` leaves (`T = Str | Int`), so the argument has to be
regrouped into the slot's shape, and the caller regroups a clone of `w` and
lends that:

```salvo
struct A { n: Int }
struct Box<C> { item: C }

fn g<T, C>(x: T | Box<C>) [] -> Str { return "g" }

fn main() [use] {
    use StdConsole()
    let w: Str | Int | Box<A> = "s"
    println(g(w))
}
```

```rust
pub fn g<T: crate::lent::Own, C: crate::lent::Own>(x: &crate::unions::Union2<T, crate::Box<C>>) -> String {
// in main:
crate::g::<crate::unions::Union2<String, i32>, crate::A>(&((match w.clone() {
    crate::unions::Union3::U1(__v_) => crate::unions::Union2::U1(crate::unions::Union2::U1(__v_)),
    crate::unions::Union3::U2(__v_) => crate::unions::Union2::U1(crate::unions::Union2::U2(__v_)),
    crate::unions::Union3::U3(__v_) => crate::unions::Union2::U2(__v_), … })))
```

Correct for a read (both backends print `g`). A `Mut` slot is passed the
regrouped value unborrowed (not tried; the emitter does not lend it `&mut`,
so rustc should refuse it rather than lose writes). Removing the clone
means lending each arm: the slot in a lent form of its own
(`Union2<Ref<'_, T>, &Box<C>>`, which the caller builds by matching `&w`),
as the lent form did for a bare `T`.

### 3.4 Class C: needs a language decision

#### 18. Stored and thread closures own their captures (C)

A closure that is stored (a struct's fn field, a returned fn value) or handed
to a thread must be `'static` on Rust, so each capture is cloned into it,
where Salvo's capture is lexical aliasing [fate-lambda] and Kotlin shares.

```salvo
struct Holder { f: (n: Int) -> Int }
fn holder() -> Int {
    let word = "hello"
    let h = Holder { f: (n: Int) -> Int { return n + size(word) } }
    let g = h.f
    return g(1)
}
fn make(name: Str) -> (n: Int) -> Int => name {
    return (n: Int) -> Int { return n + size(name) }
}
```

```rust
let mut h: crate::Holder = crate::Holder { f: std::sync::Arc::new({ let mut word = word.clone(); move |mut n: i32| -> i32 { … } }) };
let mut g = h.f.clone();                       // an Arc bump (section 3.5)
…
pub fn make(name: &str) -> std::sync::Arc<dyn Fn(i32) -> i32 + Send + Sync> {
    return std::sync::Arc::new({ let mut name = name.clone(); move |mut n: i32| -> i32 { … } });
}
```

`make` **fails rustc** ("returning this value requires that `'1` must
outlive `'static`"; Kotlin runs the program and prints `2 2`): `name` is a
kept `Str`, a `&str`, and `.clone()` of a `&str` is the reference, not an
owned string. This is not recorded in ROADMAP. In std the two thread bodies
clone their captures (`start_thread_platform_(Box::new({ let mut id = id.clone(); … }))`
in `std/runtime.sv` and `std/runtime/streams.sv`). With `Mut` elements this
is case 2's stored variant, silently wrong.

**Why.** The closure emitter (`body.rs` 6176–6187) clones every capture of a
`move` closure; a stored position is `Arc<dyn Fn + Send + Sync>` with an
implied `'static` ([rs-fn-field]). A captured read-only view is left
unannotated so that "a kept closure's `.clone()` of it is the owned value"
(`body.rs` ~2357), which holds for `&String` and not for `&str`.

**Removing it (C).** The decision is what a stored closure's capture means:

- (a) keep the copy (today), and refuse captures that hold `Mut` data the
  program writes afterwards (case 2's (a));
- (b) a stored or thread closure consumes what it captures: the capture moves
  in, the original is used up, and the program writes `copy(x)` to keep `x`
  (a kept parameter cannot be consumed, so `make` would need `copy(name)` or
  `=> !name`);
- (c) captures are shared through an `Arc` when immutable, and a `Mut`
  capture is refused.

**Recommendation:** (b). It removes the implicit copy, settles case 2's
stored variant (the original is gone, so no write can miss the copy), and
matches how `once` already consumes its fn. Until then, a `&str` capture
needs `.to_string()` (A) to fix `make`.

#### 19. Immutable data given to a consuming position (C)

A consuming position given a field of immutable data takes a copy, and the
field stays readable.

```salvo
struct R { data: Str, tags: List<Str> }
fn eat(s: Str) -> Int => !s { return size(s) }
fn local() -> Int {
    let r = mk()
    return eat(r.data) + eat(r.data)
}
fn kept(r: R) -> Int => r { return eat(r.data) }
fn give() -> R {
    let r = mk()
    return R { data: r.data, tags: r.tags }
}
fn names(ps: List<P>) -> Int => ps {
    let out = Mut List<Str>()
    for p in ps { add(out, p.name) }
    return size(out)
}
```

```rust
return i32::wrapping_add(crate::eat(r.data.clone()), crate::eat(r.data.clone()));
return crate::eat(r.data.clone());
return crate::R { data: r.data.clone(), tags: r.tags.clone() };
crate::std_core_list::add_platform_::<String>(&mut out, p.name.clone());
```

In the goldens `return person.name.clone()` (a field of a kept parameter
returned as an owned `Str`) is the same rule; `examples/borrowing` and std's
`args`, `stream` and `runtime/streams` modules have the rest of the 12 in the
`c-field-into-owned` bucket.

**Why.** User decision H3 (2026-11-27, [fate-partial-move], LANGUAGE_SPEC.md
~13084): "Immutable data is copied, and a copy while a view reads the place
is refused". The field read renders as a clone (`body.rs` 3183). `give` is
also a missed move: `r` is an owned local that is dead after the literal, so
its fields could be partial moves (case 7's mechanism).

**Removing it (C).** The decision is whether H3's copy latitude stays:

- (a) keep it: giving away immutable data copies;
- (b) move where the place is dead afterwards (an owned local's field at its
  last use, which needs no rule change), and otherwise require `copy(…)`:
  `eat(r.data)` twice, a kept parameter's field, or a field of a borrowed
  element would be errors whose fix is `eat(copy(r.data))`.

**Recommendation:** (b), with the dead-place moves built first since they
need no decision.

#### 20. Immutable data read before a later argument writes its root (C)

When a call's argument lends a root mutably and another argument reads that
root, the read is evaluated first into a temporary, and a lent read becomes an
owned copy.

```salvo
struct Box canbe Mut { n: Int, tag: Str }
fn bumped(b: Mut Box) -> Int => b: Mut { b.n++; b.tag = "u"; return b.n }
fn label(s: Str, n: Int) -> Str => s, n { return "${s}/${n}" }
fn main() [use] {
    use StdConsole()
    let b = Mut Box { n: 1, tag: "t" }
    println("${label(b.tag, bumped(b))}")
}
```

```rust
{ let __arg4__ = b.tag.clone(); let __arg5__ = crate::bumped(&mut b); crate::label(&__arg4__, __arg5__) }
```

Both backends print `t/2`. For mutable data the same shape is already
refused (probed: `count(b.items, bumped(b))` reports "a copy would be a
snapshot on one backend and a live handle on the other, so the program has to
choose: `copy(b.items)` …").

**Why.** [rs-mut-arg-hoist] (`call_args`, `body.rs` 4725; BACKEND_SPEC.rust.md
~2795): Salvo evaluates arguments left to right and the read must see the old
value, but a borrow of `b.tag` cannot live across `&mut b`.

**Removing it (C).** Options: (a) keep the hoisted copy; (b) refuse it as the
mutable case is, with the fix `copy(b.tag)` or a separate statement.
**Recommendation:** (b), since the diagnostic exists and the copy then becomes
the program's.

#### 21. std API answering owned copies out of kept values (C)

Some std signatures keep a value and answer or store an owned copy of part of
it, so the generated std code clones where a view or a move would do.

- **Set and map iterators.** `snapshot_at` (`intrinsics.rs` 362–368,
  [col-key-eligible]: "an owned read of a snapshot element — a clone here,
  where Kotlin can share") answers `.get(i).cloned()`; std's set and map
  iterators call it, so `for x in iter(s)` gets owned elements
  (`let mut elem: Option<T> = p.items.get(…).cloned()` in `std/core/set.rs`
  and `map.rs`).
- **`reduce` over an iterator** keeps `init` (`lib/std/core/seq.sv` 128) and
  must own `acc`, so `let mut acc: A = init.clone()`. The list overload
  already consumes it (`=> !init`, line 188; its clone is case 7).
- The host fns in section 5 that answer owned elements of kept collections
  (`min`, `max`, `to_list`, `keys`, `to_set`, `to_map`).

**Removing it (C).** Std's API shape is the user's call. Options: answer views
(`T in s`) from set and map iterators, as `ListIter` does, and from
`min`/`max`; consume where the value is only used once (`reduce(it, !init)`,
`to_set(!list)`). **Recommendation:** views for the iterators and
`min`/`max`, consumption for `init` and the constructors.

### 3.5 Handle clones (cheap, shared)

These clone an `Arc` (or a struct of `Arc`s) and share the value; none is a
deep copy. Counted separately: 126.

- **The handle type's own `Clone`** (92): `__Inner_E_::Shared(h) => __Inner_E_::Shared(h.clone())`,
  `Locked(h) => Locked(h.clone())`, generated per effect.
- **`use` and spawn clone the scope's handles into `new`** (19):
  `crate::Stamped::new(logger_.clone(), clock_.clone())`,
  `crate::Counted::new(__c0_.clone(), __handle__2_.clone(), …)`, a dependency
  `self.__dep0_.clone()`, `use rng` as `let mut __use__3_ = rng.clone();`
  ([rs-handle], BACKEND_SPEC.rust.md ~3400), and `share_locked(__use__15_.clone())`
  when one instance serves two effects (`body.rs` 2632).
- **Module-level `use` statics** (5): `RuntimeHost::share_shared(__module_use0_().clone())`
  (`decls.rs` 2103).
- **Reading a fn-typed field** (10, plus user code): `let mut g = h.f.clone();`,
  an `Arc<dyn Fn>` ([rs-fn-field]; `body.rs` 3172, 5636, 5666).
- **Task bodies** clone inherited handles into the `move` closure
  (`let __e0_ = streams_.clone();`), and `salvo_watch_control((channel).clone(), (sink).clone(), …)`
  (`actors.rs` 681).

Removing them would mean passing `&Handle` where the callee does not keep it;
there is no correctness reason to.

### 3.6 Class D: unclear

#### 22. A string literal in an owned slot (D)

A literal stored, returned or passed to a consuming position allocates:
`crate::P { name: String::from("a"), … }`, `Some(String::from("127.0.0.1"))`,
`String::from(", ")` (275 spellings, the largest bucket after explicit
`copy`). Salvo's semantics do not ask for a copy; the owned `Str` is `String`
on Rust. **To find out:** whether an owned `Str` rendering that can hold a
`&'static str` without allocating (`Cow<'static, str>`, or an `Arc<str>` with
interned literals) is worth its cost across the emitter and the host's
`&str`/`String` signatures; measure first how many of the 275 run in a loop.

#### 23. A generic callee's borrowed result read as a value (D)

`deref_scalar` (`body.rs` 6402–6470) clones a callee's `proj` result when the
instantiation reads it as a value (`owned(decl, inst)`: `({code}).clone()`,
`{code}.into_iter().cloned().collect::<Vec<_>>()`, per-arm `__v_.clone()`).
No instance was found in the examples or goldens. **To find out:** which
programs reach the `owned` arm (when the IR types a call's result as owned
while the callee answers a borrow); if none do, it can become an error.

#### 24. A consuming fn adapted to a lending slot (D)

A resolved fn whose parameter is consumed, adapted to a fn-typed slot that
lends, clones out of the borrow: `(*__a0_).clone()` (`body.rs` 5742,
[implicit-intrinsic]: "a consumed one is cloned out of the borrow";
BACKEND_SPEC.rust.md ~1061 shows `f((*__a0_).clone(), *__a1_)`). A direct
probe (`apply(xs, eat)` with `eat(s: Str) => !s` into `f: (s: Str) -> Int`)
is refused by the checker ("no matching overload"). **To find out:** which
path still reaches this arm (implicit fills, intrinsics with consumed
parameters); its decision would be the same as case 19's.

## 4. Kotlin

Kotlin shares object references, so most of the cases above have no Kotlin
counterpart: a union re-wrap, a capture and a kept parameter all alias.
Explicit `copy` goes through `CopyPlan` (`render_copy`,
`crates/salvo-backend-kotlin/src/ir_emit/mod.rs` 2465) and is not counted. The
implicit copies are about `Mut`, which Kotlin renders as a type of its own for
strings and lists:

- **Dropping `Mut` from a string** copies the buffer: a `Mut Str` passed where
  a `Str` is wanted is `sb.toString()` (`drop_mut_suffix`,
  `crates/salvo-backend-kotlin/src/intrinsics.rs` ~339, [kt-mut-str]). From
  `notes/census-cases/kotlin`: `salvo.main.show(__handle__2_, sb.toString())`, and a
  builder returned as `Str` (`return out.toString()`). Rust moves or lends the
  `String`. Counting each std module once, about 30 `out.toString()`-style
  drops are in std's generated Kotlin (`to_str` methods building into a
  `Mut Str`) and a handful in the examples' own modules.
- **A plain value stored into `Mut` storage** is rebuilt
  ([var-drop-assign], `IntoMut`, `ir_emit/mod.rs` 1621–1626):
  `x = StringBuilder("plain")`,
  `xs = (salvo.std.core.list.List__T_TArray_(2, mutableListOf<Int>(3))).toMutableList()`.
  The copy cannot be observed (nothing else holds the fresh value), so a
  freshly built value could skip it; a named one cannot without aliasing the
  `Mut` storage to a value the program reads as immutable.
- **`substr`** copies the characters (the JVM's `substring`, [kt-str-slice]);
  Rust lends a slice.

None of these is a correctness problem. The `StringBuilder`/`toMutableList`
copies would go if Kotlin rendered `Mut Str` and `Mut List` as the same
classes as their plain forms, which is a backend design question (D).

## 5. Host files

`lib/platform/std/**/*.{rs,kt}`, hand-written, excluding the generated
`*.sv.rs`/`*.sv.kt` glue. Grouped by reason; line numbers are of the `.rs`
files.

- **Owned results by contract, from borrowed inputs.** `string.rs` 32–91
  (`split`, `trim_start`, `trim_end`, `trim`, `strip_prefix`, `strip_suffix`
  answer `.to_string()`), `bytes.rs` 19, 24, 43 (`from_str`, `to_str`,
  `slice` copy bytes); Kotlin `string.kt` 24, `list.kt` 50. The Salvo
  signatures answer an owned `Str` or `Bytes`; `trim`/`strip_*` could answer a
  view as `substr` does (C, std API).
- **Owned elements of kept collections.** `sorted.rs` 191–199, 273–281
  (`min`, `max`, `to_list`, `keys`: `.first().cloned()`, `.items.clone()`),
  `map.rs` 287, `set.rs` 251, and the constructors `to_map` (`map.rs` 213,
  `pairs.clone()`) and `to_set` (`set.rs` 219, `list.clone()`) over a kept
  list; Kotlin `map.kt` 238–242, `set.kt` 218, `sorted.kt` 106, 152, 186.
  Case 21 (C).
- **Implementation copies.** `list.rs` 107–139: `sort_by` copies the list (its
  contract: it answers a new list), then the merge sort copies both halves
  (`to_vec`) and clones each element back on every merge level. Merging by
  moves (or sorting a vector of indices) needs no element clone (A). Kotlin
  `list.kt` 81, 92–93 does the same; `list.kt` 68 (`intoMut`) copies a list
  that is not already mutable.
- **Errors and messages owning their text.** `fs/host.rs` 28–118
  (`path.to_string()` into each error struct), `runtime.rs` 51–90, 210–212
  (a panic payload's message), `net.rs` 64, 71 (`to.clone()` into
  `Unreachable`/`WireFailed`). The new value needs its own text; these are
  not duplicates of program values. `e.to_string()` on an `io::Error`
  (`streams.rs`, `net.rs`) is formatting, not a copy.
- **Net host keys.** `net.rs` 137–199 clones `at.host` to build a
  `(String, u16)` key for every map lookup and removal (A: a key type that
  borrows, or a map keyed by host then port).
- **Handles.** `net.rs` 148–206 (`slot.clone()`, `c.clone()`, `self.bind.clone()`),
  `routing.rs` 35 (`wires.get(&from).cloned()`): `Arc`s.
- **Other.** `routing.rs` 31 copies a kept `payload` into the decoded message
  (the Salvo signature keeps it, `routing.sv` 161; consuming it would remove
  the copy, C); `net.rs` 217 `to.to_vec()` in a frame hook.
- Kotlin's `copyOf` in `map.kt` 52–54, `set.kt` 55–56 and `streams.kt` 19 grows
  or trims arrays, and `buffer.kt` 20–22 and `sorted.kt` 37–55 implement
  explicit `copy`; none is an implicit copy of a value.

## 6. How the census was made

**Cases.** Each case is a small program in `notes/census-cases/<case>/main.sv` (the
programs above are those, trimmed). To see a case's clones:

```sh
c=<case>
rm -rf notes/census-cases/$c-out
target/debug/salvo compile --src notes/census-cases/$c --backend rust --target notes/census-cases/$c-out
grep -n -E '\.clone\(\)|\.to_string\(\)|\.cloned\(\)|\.to_vec\(\)|\.to_owned\(\)' notes/census-cases/$c-out/main.rs
```

and to compare the backends,
`target/debug/salvo run --src notes/census-cases/$c --backend rust --target notes/census-cases/$c-run-rust --clean-target both`
(and `--backend kotlin`). Every case program compiled on both backends except
three that failed rustc: `generic-union` (case 16), `widen` (case 3, since
fixed) and `lambda-captures` (case 18's `make`). Two probes confirmed guards that stop
a silent copy: a `Mut` field read before a later argument writes its root is
refused (case 20), and a `?.` result bound and then written is refused
(case 11); a destructured tuple is consumed (case 9).

**Where clones are emitted.** The string literals that write a clone, in the
Rust backend:

```sh
cd crates/salvo-backend-rust/src
grep -n -E '\.clone\(\)|to_string\(\)|\.cloned\(\)|to_vec\(\)|to_owned\(\)|String::from' ir_emit/*.rs emit.rs intrinsics.rs \
  | grep -E '"[^"]*(\.clone\(\)|to_string\(\)|\.cloned\(\)|to_vec\(\)|to_owned\(\)|String::from)'
```

and in the Kotlin backend `toMutableList|toList()|.copy(|ArrayList(|StringBuilder(|copyOf|toString()`
over `crates/salvo-backend-kotlin/src`. The host files were grepped with the
same patterns, excluding `*.sv.rs` / `*.sv.kt`.

**Counts.** A script (it lived at `notes/census-cases/classify.py`) counts clone
spellings in emitted code:

1. Files: every example's own modules under `examples/*/rust` (skipping
   `platform/`, `unions/`, `tuples/` and the runtime files `hosttime.rs`,
   `index.rs`, `scheduler.rs`, `seq.rs`, `wire.rs`, `strings.rs`,
   `hoststreams.rs`); each `std/**` module once, the first example that has
   it winning; and the Rust golden snapshots
   (`crates/salvo-backend-rust/tests/snapshots/*.snap`), split at their
   `// ===== <path> =====` headers, with std modules again counted once.
   That was 55 files.
2. Matches of
   `\.clone\(\)|\.to_string\(\)|\.cloned\(\)|\.to_vec\(\)|\.to_owned\(\)|String::from\(`.
3. Each match is given to the first rule whose regex matches its line up to
   and including the match (the last 300 characters). The rules, in order:

| bucket | regex (on the line up to the match) | section |
|---|---|---|
| x-contract-stub | `const _: fn\(\) = \|\| \{ fn __each_` | not counted |
| x-protocol-names | `(__PROTO_\w+_\.to_string\(\)\|\("\w+"\.to_string\(\)\|name: "\w+"\.to_string\(\))$` | 15 |
| x-addr-index-copy | `\(\([\w.]+\)\.clone\(\)$` | not counted (Copy) |
| h-handle-impl | `__Inner_\w+_::(Shared\|Locked)\(h\)\s*=>\s*__Inner_\w+_::(Shared\|Locked)\(h\.clone\(\)$` | 3.5 |
| h-module-static | `__module_use\d+_\(\)\.clone\(\)$` | 3.5 |
| h-handle | `(?<![\w.])(__handle__\d+_\|__use__\d+_\|self\.__dep\d+_\|[a-z][a-z0-9]*(_[a-z][a-z0-9]*)*_)\.clone\(\)$` | 3.5 |
| h-fn-field-arc | `let mut (\w+) = [\w.]+\.\1\.clone\(\)$` | 3.5 |
| a-lit-lent | `&String::from\($` | 4 |
| d-lit-owned | `String::from\($` | 22 |
| b-kept-T-str | `&\([\w.]+\)\.to_string\(\)$` | 17 |
| b-snapshot-at | `\.get\(\(.*\) as i64 as usize\)\.cloned\(\)$` | 21 |
| b-generic-result | `\.into_iter\(\)\.cloned\(\)$` | 23 |
| c-capture-stored | `Arc::new\(\{(\s*let mut \w+ = [^;]+;)*\s*let mut (\w+) = (self\.)?\2\.clone\(\)$` | 18 |
| c-capture-thread | the same with `Box::new` | 18 |
| a-capture-once | `let mut (\w+) = (self\.)?\1\.clone\(\)$` | 5 |
| a-mixed-spawn | `__c\d+_\.clone\(\)$` | 14 |
| a-handler-ctor | `^\s+(\w+): \1\.clone\(\)$` | 13 |
| a-widen | `\(&\(\(match [\w.]+\.clone\(\)$` | 3 |
| a-subunion | `let mut \w+__\d+_ = \(match [\w.]+\.clone\(\)$`, or the same binding with a `(__v_).clone()`/`.to_string()` arm, or `match &x { … U\d+\(__v_\.clone\(\)$` | 1 |
| a-reassigned | `\(__v_\)\.(clone\|to_string)\(\)$`, `let mut \w+: … = \(match [\w.]+\.clone\(\)$`, `=> __v_\.clone\(\)$`, `\.as_ref\(\)\.unwrap\(\)\.clone\(\)$` | 6 |
| a-destructure | `__destructured__\d+_: .* = [\w.]+\.clone\(\)$` | 9 |
| a-host-each | `\.map\(\|__x_\| __x_\.clone\(\)$` | 10 |
| a-variadic | `__v_\.extend\([\w.]+\.iter\(\)\.cloned\(\)$` or `vec!\[([^\]]*, )?[\w.]+\.(clone\|to_string)\(\)$` | 12 |
| a-for-cloned | `\.iter\(\)\.cloned\(\)$` | 10 |
| a-safe-nav | `\|__nav\w+\| __nav\w+\.[\w.]+\.clone\(\)$` or `\.clone\(\)\.and_then$` | 11 |
| c-eval-hoist | `let __arg\d+__ = [\w.]+\.(clone\|to_string)\(\)$` | 20 |
| copy-explicit | `\)\.(clone\|to_string\|to_vec\|cloned)\(\)$`, `\(\*\*?__v_\)\.clone\(\)$`, `=> \w+::U\d+\(__v_\.to_string\(\)$`, `\|__s_\| __s_\.to_string\(\)$` | not counted |
| c-field-into-owned | `[\w\]\[]+(\.\w+)+\.(clone\|to_string)\(\)$` | mostly 19, some 7 and 8 |
| a-local-into-owned | `\b\w+\.(clone\|to_string)\(\)$` | mixed: 7, 6 and narrowed bindings given away |

The result on 2026-11-29 (user = examples' own modules, std = std modules
once, golden = goldens' own modules):

| bucket | total | user | std | golden |
|---|---|---|---|---|
| x-contract-stub | 8 | 0 | 8 | 0 |
| x-protocol-names | 76 | 76 | 0 | 0 |
| x-addr-index-copy | 45 | 6 | 39 | 0 |
| h-handle-impl | 92 | 36 | 54 | 2 |
| h-module-static | 5 | 0 | 5 | 0 |
| h-handle | 19 | 16 | 3 | 0 |
| h-fn-field-arc | 10 | 0 | 10 | 0 |
| a-lit-lent | 236 | 136 | 98 | 2 |
| d-lit-owned | 275 | 207 | 52 | 16 |
| b-kept-T-str | 7 | 0 | 7 | 0 |
| b-snapshot-at | 2 | 0 | 2 | 0 |
| c-capture-thread | 2 | 0 | 2 | 0 |
| a-capture-once | 19 | 19 | 0 | 0 |
| a-handler-ctor | 16 | 9 | 6 | 1 |
| a-widen | 1 | 1 | 0 | 0 |
| a-subunion | 1 | 1 | 0 | 0 |
| a-reassigned | 4 | 0 | 4 | 0 |
| a-destructure | 3 | 0 | 3 | 0 |
| a-host-each | 5 | 0 | 5 | 0 |
| a-variadic | 2 | 0 | 2 | 0 |
| a-for-cloned | 3 | 0 | 3 | 0 |
| copy-explicit | 264 | 37 | 226 | 1 |
| c-field-into-owned | 12 | 4 | 6 | 2 |
| a-local-into-owned | 24 | 6 | 18 | 0 |
| **all** | 1131 | | | |

The examples and goldens exercise the union, closure and generic cases only
lightly, so the counts say where the volume is (literals, handles, explicit
`copy`), not how often a case bites; the case programs are the evidence for
the rest. The regexes are approximate: `copy-explicit` catches any
parenthesized place, a few `&(copy(x)).to_string()` land in `b-kept-T-str`,
and the two `into-owned` buckets hold several cases each.
