// [str-drop-mut] [type-canbe-mut] `Str canbe Mut`, and what it refuses. The
// `Mut` drops the checker records at every site a `Mut Str` flows into a
// plain `Str` are `str_tests.rs`'s (a table).

// [type-canbe-mut] `Str canbe Mut`, so `Mut Str` is a type. (That `Mut Int`
// still is not stays `str_tests.rs`'s: the refusal also reports the
// annotation mismatch, a second diagnostic for one mistake.)
fn opts_into_mut() -> None {
    let _b: Mut Str = Mut Str()
}

// A `Str` literal is not a `Mut Str`: mutability is asked for, which is what
// makes `Mut Str()` mirror `Mut List`.
fn a_literal_is_not_a_builder() -> None {
    //~ error[var-let-infer:annotation-mismatch]
    let _b: Mut Str = "plain"
}

// [op-arith] `+` on strings is refused outright (user decision 2026-09-14):
// interpolation is the concatenation story, and the error says so.
fn no_concatenation() -> None {
    let x = Mut Str()
    //~ error[call-resolve:no-overload]
    let _joined = x + x
}

// ===== interpolation renderability [interp-to-str] [interp-struct] =====

// [interp-to-str] [backend-never-wrong] A value with no text form used to
// pass the checker and become rustc's "doesn't implement Display". It is a
// Salvo error now, naming the `to_str` that would fix it.
struct Inner { n: Int }
struct Opaque { inner: Inner }

fn no_text_form(o: Opaque) -> None => o {
    //~ error[interp-to-str:no-text]
    let _s = "${o}"
}

// [interp-to-str] [interp-union] An interpolated part is the call
// `to_str(part)`: a union no `to_str` takes whole is dispatched over its
// arms, so every arm needs a `to_str` (the scalars and `Str` have one), and
// the refusal names the arms that have none.
struct Bare { n: Int }

fn union_arm_without_text(u: Int | Bare) -> None => u {
    //~ error[interp-union:unresolved]
    let _s = "${u}"
}

// [interp-union] [implicit-resolve] An interpolation's nested fill over a
// union that no candidate takes whole is made arm by arm, so its refusal
// names the arms; a plain call does not fill a union that way: `println`'s
// `?to_str` is refused, and nested, at a list's element.
fn implicit_arm_without_text(u: Int | Bare, xs: List<Int | Bare>) [Console] -> None => u, xs {
    //~ error[implicit-fit:no-fill]
    println(u)
    //~ error[interp-union:unresolved]
    println("${xs}")
    //~ error[implicit-recursive:incomplete]
    println(xs)
}

// [interp-union] [implicit-recursive] An arm whose `to_str` is found but
// cannot be completed is that refusal, not a missing `to_str`.
fn union_arm_incomplete(u: Int | List<Bare>) -> None => u {
    //~ error[implicit-recursive:incomplete]
    let _s = "${u}"
}

// [interp-union] No arm has a `to_str`: the part's own refusal stands.
struct Bare2 { n: Int }

fn union_no_arm_text(u: Bare | Bare2) -> None => u {
    //~ error[interp-to-str:no-text]
    let _s = "${u}"
}

// [interp-to-str] A `to_str` in scope is resolved *at the interpolation
// site* (user decision 2026-09-11), so declaring one is all it takes — for a
// union arm and a plain value alike.
struct Shown { inner: Inner }

fn to_str(o: Shown) [] -> Str => o { return "op" }

fn union_arms_with_text(u: Int | Shown | Str) -> None => u {
    let _s = "${u}"
}

fn a_to_str_in_scope(o: Shown) -> None => o {
    let _s = "${o}"
}

// [interp-to-str] [obligation-by] A struct interpolates by **opting in**
// (user decision 2026-09-28, replacing the default-on derivation): with no
// `to_str`, the diagnostic names the clause that stamps the field-wise one.
struct Person { name: Str, age: Int }

fn native_fields(p: Person) -> None => p {
    //~ error[interp-to-str:no-text]
    let _s = "${p}"
}

// [interp-to-str] A struct holding another struct has no text form either
// without a declaration; the diagnostic asks for one.
struct Outer { inner: Inner }

fn non_native_field(o: Outer) -> None => o {
    //~ error[interp-to-str:no-text]
    let _s = "${o}"
}

// ===== reading and writing one character [str-char] =====

// [str-char] [qual-refn-narrow] Appending a character makes any string
// non-empty, an empty one included; appending text only keeps a string that
// already was, since the text may be empty.
fn a_character_makes_a_string_non_empty() -> None {
    let s = Mut Str()
    append(s, 'x')
    type!(s: NonEmpty Mut Str)
}

fn text_makes_nothing_non_empty() -> None {
    let s = Mut Str()
    append(s, "x")
    //~ error[type-assert:mismatch]
    type!(s: NonEmpty Mut Str)
}

// [str-char] [col-idx] The total `char_at` answers a `Char` at a proven
// index; an untested one reaches the optional read.
fn the_total_read_needs_a_claim(s: Str, i: Int) -> None => s, i {
    let _maybe = char_at(s, i)
    type!(_maybe: Char?)
    if i is Idx(s) {
        let _sure = char_at(s, i)
        type!(_sure: Char)
    }
}

type IntOrBare = Int | Bare
type IntOrList = Int | List<Bare>
type BareOrBare2 = Bare | Bare2
type AnyIntShownStr = Int | Shown | Str
