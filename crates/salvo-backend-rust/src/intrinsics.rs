//! Rust lowerings for the standard library's `intrinsic` declarations
//! [backend-intrinsic].
//!
//! Every `intrinsic type`, `intrinsic fn` and `intrinsic handler` std
//! declares must be lowered here; anything missing is a codegen error at
//! the reference site, never a pass-through [backend-never-wrong]. This
//! table replaced the per-backend `define` template files that used to live
//! next to
//! the std modules: the text is the same, but it is now code the backend
//! owns, dispatched on the *checker-resolved* declaration rather than
//! matched by name and arity.
//!
//! Argument conventions match what the templates relied on
//! [rs-borrows]: a *place* argument is spliced raw so a method-style
//! lowering borrows it natively (`list.push(..)`), while a variadic tail
//! is spliced owned because it lands inside a constructor (an array's
//! `crate::lent::SalvoArray(vec![..])`).
//! The caller decides which is which.

/// [fn-variadic] How a call supplied its variadic tail, which decides the
/// shape a constructor lowering wants.
///
/// The distinction is ownership, and it is the *caller's* to make: a lone
/// `...spread` of a local forwards that local's vector **borrowed**, so the
/// constructor has to clone; a tail that mixes plain arguments with a spread
/// is assembled into a fresh vector by the emitter and arrives **owned**, so
/// cloning it again would copy every element for nothing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Spread {
    /// No `...spread`: `args` are the individual elements.
    None,
    /// One `...spread`, forwarded as a borrowed collection in `args[0]`.
    Borrowed,
    /// The whole tail, assembled by the emitter into an owned collection in
    /// `args[0]` — a mixed `List(first, ...rest)` call.
    Owned,
}

/// The Rust lowering of a call to an `intrinsic fn` [platform-intrinsic-fn].
///
/// `name` is the declaration's name and `recv` the base type name of its
/// first parameter (`type_base_name` conventions, so an array is `[]`) —
/// together they identify the declaration the checker resolved, which is
/// what distinguishes std's overloads: `size(Str)`, `size(List<T>)` and
/// `size(Array<T>)` are three different lowerings.
///
/// `None` means this backend has no lowering, which the caller reports.
/// `copy` is absent deliberately: it dispatches on the
/// argument's *type* rather than the declaration, so the emitter lowers
/// it itself ([rs-copy]).
/// [col-index-trap] The intrinsics that trap at a bound out of range: the
/// emitter appends the call's location (`module:line:col`) as their last
/// argument.
pub fn takes_location(name: &str, recv: Option<&str>) -> bool {
    matches!((name, recv), ("Array.range_step" | "Mut.range_step", Some("[]")) | ("List.slice" | "Mut.slice", Some("List")) | ("swap", Some("[]")))
}

pub fn fn_call(
    name: &str,
    recv: Option<&str>,
    args: &[String],
    spread: Spread,
    // [rs-loc] The call is a return-path forward inside a lending fn's
    // **locator variant**: the lowering answers *position data* instead
    // of a borrow. Only the lenders with a locator form answer; the rest
    // fall through to `None`, which the caller reports
    // [backend-never-wrong].
    loc_lend: bool,
) -> Option<String> {
    if loc_lend && !matches!((name, recv), ("get", Some("List")) | ("get", Some("[]")) | ("Array.range_step" | "Mut.range_step", Some("[]")) | ("List.slice" | "Mut.slice", Some("List"))) {
        // [rs-loc] No locator form for this intrinsic yet: `None` makes
        // the reference site report it, never a silently-read lowering.
        return None;
    }
    let a = |i: usize| args.get(i).map(String::as_str).unwrap_or("todo!()");
    // [col-bounds] An `Int` argument in an **index** position. The cast goes
    // through `i64` rather than straight to `usize`, because a *literal* takes
    // its type from the cast target: `(-1) as usize` is rustc's E0600, so
    // `get(xs, -1)` type-checked in Salvo and then failed to build — a
    // [backend-never-wrong] violation, found and fixed 2026-09-22 while adding
    // `swap`. Through a signed type the negative value wraps to a huge `usize`,
    // which every length test rejects, which is the answer std promises.
    let index = |i: usize| format!("({}) as i64 as usize", a(i));
    let spread_any = spread != Spread::None;
    // The variadic tail as an **owned** array: already owned when the emitter
    // assembled it, cloned when it is a borrowed forward.
    let owned_vec = || match spread {
        Spread::Owned => a(0).to_string(),
        _ => format!("{}.clone()", a(0)),
    };
    Some(match (name, recv) {
        // std.core.basic -----------------------------------------------------
        // [op-convert] The explicit numeric conversions. `as` matches the
        // Kotlin `toX()` semantics case by case: float→int truncates
        // toward zero and saturates (NaN → 0), i64→i32 keeps the low 32
        // bits, f64→f32 rounds — verified per pair when the set was added
        // (2026-09-14).
        //
        // The operand is parenthesized because `as` binds tighter than unary
        // minus: `-1 as u8` is `-(1 as u8)`, which rustc refuses outright on
        // an unsigned target and would silently mean the wrong thing on a
        // saturating one [backend-never-wrong].
        ("Long.to_int" | "Double.to_int" | "Float.to_int", Some("Long" | "Double" | "Float")) => format!("(({}) as i32)", a(0)),
        ("Int.to_long" | "Double.to_long" | "Float.to_long", Some("Int" | "Double" | "Float")) => format!("(({}) as i64)", a(0)),
        ("Int.to_double" | "Long.to_double" | "Float.to_double", Some("Int" | "Long" | "Float")) => format!("(({}) as f64)", a(0)),
        ("Int.to_float" | "Long.to_float" | "Double.to_float", Some("Int" | "Long" | "Double")) => format!("(({}) as f32)", a(0)),
        // [type-byte] A `Byte` is a `u8` here and a `UByte` on Kotlin, so
        // both conversions mean the same thing on both: `as u8` keeps the low
        // 8 bits (300 → 44, -1 → 255) like `toUByte()`, and `as i32` widens
        // into 0..255 like `toInt()`.
        //
        // The `as i32` in the middle is not redundant: rustc infers an
        // unsuffixed literal's type *from the cast*, so `(-1) as u8` makes
        // the literal a `u8` and is rejected. Naming the source type — which
        // is what the parameter declares — is what keeps `to_byte(-1)`
        // meaning 255 on both backends.
        // std.throw ----------------------------------------------------------
        // [error-trace-read] [rs-trace-hidden-field] The trace of a `Result`: the runtime's
        // `Trace::parts`, built into std's structs by std's own `error_trace_of_parts`.
        ("ErrorTrace.from", Some("Result")) => format!("crate::std_throw::error_trace_of_parts(({}).__trace_().parts())", a(0)),
        ("to_byte", Some("Int")) => format!("((({}) as i32) as u8)", a(0)),
        ("Byte.to_int", Some("Byte")) => format!("(({}) as i32)", a(0)),
        // std.core.basic and std.core.string (`cmp`, `eq`), std.core.compare
        // (`hash`) ------------------------------------------------------------
        // [cmp-groups] The canonical `cmp`/`eq`/`hash` at each intrinsic type;
        // `cmp` and `eq` are declared beside their types [op-unique-shape], and
        // the table keys on name and receiver, not module.
        //
        // `Ord::cmp` answers an `Ordering`, which is a fieldless `#[repr(i8)]`
        // enum whose discriminants are exactly the sign convention Salvo's
        // `cmp` answers (-1/0/1), so the cast *is* the lowering. It is written
        // as a path call rather than a method call so it works whether the
        // argument arrives as a value or as a borrow: `&T` has its own `Ord`
        // that delegates to `T`'s [rs-borrows].
        //
        // A `Str` is compared as `str` — byte-wise UTF-8, which is code-point
        // order, matching what the Kotlin backend has to arrange by hand
        // [kt-ordered].
        ("cmp", Some("Str")) => {
            format!("(Ord::cmp(&{}[..], &{}[..]) as i32)", a(0), a(1))
        }
        ("Int.cmp" | "Long.cmp" | "Byte.cmp" | "Char.cmp" | "Bool.cmp", Some("Int" | "Long" | "Byte" | "Char" | "Bool")) => {
            format!("(Ord::cmp(&({}), &({})) as i32)", a(0), a(1))
        }
        // [op-order] The floats' `cmp` is IEEE comparison, as `<` is: a `NaN`
        // (no `partial_cmp`) ties.
        ("Float.cmp" | "Double.cmp", Some(t @ ("Float" | "Double"))) => format!(
            "(match {}::partial_cmp(&({}), &({})) {{ Some(std::cmp::Ordering::Less) => -1i32, Some(std::cmp::Ordering::Greater) => 1i32, _ => 0i32 }})",
            if t == "Float" { "f32" } else { "f64" },
            a(0),
            a(1)
        ),
        // [interp-to-str] The scalars' text form as a function, so a
        // `?ToStr<T>` implicit can resolve one (added 2026-09-23 with the test
        // surface). `Display` is what interpolation itself uses
        // [rs-interp-to-str], so `to_str(x)` and `"${x}"` are the same string
        // by construction; a float's text is Salvo's rule [interp-float].
        ("Double.to_str", Some("Double")) => format!("crate::strings::salvo_f64_text({})", a(0)),
        ("Float.to_str", Some("Float")) => format!("crate::strings::salvo_f32_text({})", a(0)),
        ("Int.to_str" | "Long.to_str" | "Byte.to_str" | "Char.to_str" | "Bool.to_str" | "to_str", Some("Int" | "Long" | "Byte" | "Char" | "Bool" | "Str")) => {
            format!("format!(\"{{}}\", {})", a(0))
        }
        ("eq", Some("Str")) => format!("(&{}[..] == &{}[..])", a(0), a(1)),
        // [fn-attached] A buffer compares **structurally**: `Vec<u8> ==
        // Vec<u8>` is element-wise, which is what the Kotlin runtime's
        // `SalvoBytes.equals` also does [kt-bytes].
        // [actor-types] Same actor: the same routable identity, so a proxy
        ("Int.eq" | "Long.eq" | "Double.eq" | "Float.eq" | "Byte.eq" | "Char.eq" | "Bool.eq", Some("Int" | "Long" | "Double" | "Float" | "Byte" | "Char" | "Bool")) => {
            format!("(({}) == ({}))", a(0), a(1))
        }
        // [cmp-hash-values] The host's own digest, which is `DefaultHasher`
        // here and `hashCode()` on Kotlin: the values differ between the
        // backends by design, and only the agreement with `eq` is promised.
        // A block expression keeps the hasher local, so a `hash` nested inside
        // another one is still one hasher per call.
        ("Str.hash", Some("Str")) => format!(
            "{{ let mut __h_ = std::hash::DefaultHasher::new(); \
             std::hash::Hash::hash(&{}[..], &mut __h_); \
             (std::hash::Hasher::finish(&__h_) as i64) }}",
            a(0)
        ),
        ("Int.hash" | "Long.hash" | "Byte.hash" | "Char.hash" | "Bool.hash", Some("Int" | "Long" | "Byte" | "Char" | "Bool")) => format!(
            "{{ let mut __h_ = std::hash::DefaultHasher::new(); \
             std::hash::Hash::hash(&({}), &mut __h_); \
             (std::hash::Hasher::finish(&__h_) as i64) }}",
            a(0)
        ),
        // [op-arith] [rs-op-wrap] The arithmetic operators' functions, for a
        // call written out or a function value (`reduce(xs, 0, plus)`): an
        // operator resolved to one of these is the IR's own operator, spelled
        // where `Op` is, and these are the same text. Integer arithmetic wraps
        // [op-wrap]; `wrapping_div` still panics on a zero divisor, as the
        // operator does.
        ("Int.plus" | "Long.plus", Some(t @ ("Int" | "Long"))) => format!("{}::wrapping_add({}, {})", rs_int(t), a(0), a(1)),
        ("Int.minus" | "Long.minus", Some(t @ ("Int" | "Long"))) => format!("{}::wrapping_sub({}, {})", rs_int(t), a(0), a(1)),
        ("Int.times" | "Long.times", Some(t @ ("Int" | "Long"))) => format!("{}::wrapping_mul({}, {})", rs_int(t), a(0), a(1)),
        ("Int.divide" | "Long.divide", Some(t @ ("Int" | "Long"))) => format!("{}::wrapping_div({}, {})", rs_int(t), a(0), a(1)),
        ("Int.rem" | "Long.rem", Some(t @ ("Int" | "Long"))) => format!("{}::wrapping_rem({}, {})", rs_int(t), a(0), a(1)),
        ("Int.neg" | "Long.neg", Some(t @ ("Int" | "Long"))) => format!("{}::wrapping_neg({})", rs_int(t), a(0)),
        ("Float.plus" | "Double.plus", Some("Float" | "Double")) => format!("(({}) + ({}))", a(0), a(1)),
        ("Float.minus" | "Double.minus", Some("Float" | "Double")) => format!("(({}) - ({}))", a(0), a(1)),
        ("Float.times" | "Double.times", Some("Float" | "Double")) => format!("(({}) * ({}))", a(0), a(1)),
        ("Float.divide" | "Double.divide", Some("Float" | "Double")) => format!("(({}) / ({}))", a(0), a(1)),
        ("Float.rem" | "Double.rem", Some("Float" | "Double")) => format!("(({}) % ({}))", a(0), a(1)),
        ("Float.neg" | "Double.neg", Some("Float" | "Double")) => format!("(-({}))", a(0)),
        // [op-pow] [rs-pow] `**`, which is always this call (no target has a
        // power operator). The integer and `Double ** Int` powers are the
        // namespaced `Int.pow`, `Long.pow` and `Double.pow`; `Double.pow_double` is
        // `Double ** Double`. Each operand is evaluated once, in
        // order, into a block local. An integer power is `wrapping_pow` (the
        // low bits of the exact power, which is what the JVM's repeated
        // wrapping multiplication gives), and a negative exponent panics, as
        // a zero divisor does. `Double ** Int` is repeated squaring written
        // out, the same multiplications in the same order as the Kotlin
        // spelling, so the same bits; `Double ** Double` is the host's `powf`.
        ("Int.pow" | "Long.pow", Some(k @ ("Int" | "Long"))) => format!(
            "({{ let __b_: {t} = {}; let __e_: i32 = {}; if __e_ < 0 {{ panic!(\"negative exponent in `**`: {{}}\", __e_) }} {t}::wrapping_pow(__b_, __e_ as u32) }})",
            a(0),
            a(1),
            t = rs_int(k)
        ),
        ("Double.pow", Some("Double")) => format!(
            "({{ let mut __x_: f64 = {}; let __e_: i32 = {}; let mut __n_ = __e_.unsigned_abs(); let mut __r_ = 1.0f64; \
             while __n_ > 0 {{ if __n_ & 1 == 1 {{ __r_ *= __x_; }} __x_ *= __x_; __n_ >>= 1; }} if __e_ < 0 {{ 1.0 / __r_ }} else {{ __r_ }} }})",
            a(0),
            a(1)
        ),
        ("Double.pow_double", Some("Double")) => format!("f64::powf({}, {})", a(0), a(1)),
        // [op-bits] Rust's operators for the three bitwise folds and `!`; the
        // shifts go through `wrapping_shl`/`wrapping_shr`, which take the
        // count modulo the width as the JVM does (a plain `<<` panics in a
        // debug build past the width). `bit_ushr` shifts the unsigned twin.
        // The function form (`i32::wrapping_shl(a, n)`) because a method on a
        // bare literal is E0689, and the value goes through its signed type
        // before the unsigned cast, which would otherwise type a literal `-16`
        // as `u32` (E0600).
        ("Int.bit_and" | "Long.bit_and", Some("Int" | "Long")) => format!("(({}) & ({}))", a(0), a(1)),
        ("Int.bit_or" | "Long.bit_or", Some("Int" | "Long")) => format!("(({}) | ({}))", a(0), a(1)),
        ("Int.bit_xor" | "Long.bit_xor", Some("Int" | "Long")) => format!("(({}) ^ ({}))", a(0), a(1)),
        ("Int.bit_not" | "Long.bit_not", Some("Int" | "Long")) => format!("(!({}))", a(0)),
        ("Int.bit_shl" | "Long.bit_shl", Some(t @ ("Int" | "Long"))) => {
            format!("{}::wrapping_shl({}, ({}) as u32)", rs_int(t), a(0), a(1))
        }
        ("Int.bit_shr" | "Long.bit_shr", Some(t @ ("Int" | "Long"))) => {
            format!("{}::wrapping_shr({}, ({}) as u32)", rs_int(t), a(0), a(1))
        }
        ("Int.bit_ushr" | "Long.bit_ushr", Some(t @ ("Int" | "Long"))) => format!(
            "({u}::wrapping_shr((({}) as {s}) as {u}, ({}) as u32) as {s})",
            a(0),
            a(1),
            s = rs_int(t),
            u = if t == "Long" { "u64" } else { "u32" }
        ),
        // runtime ------------------------------------------------------
        // [runtime-handles] An addr and a pool are `usize` indices here and
        // `i32` in the Salvo runtime.
        ("addr_index", Some("Eff")) | ("pool_index", Some("Pool")) => format!("((({}).clone()) as i32)", a(0)),
        ("addr_of", Some("Int")) | ("pool_of", Some("Int")) => format!("(({}) as usize)", a(0)),
        // std.core.actor ---------------------------------------------------
        // [actor-replyto] [rs-actor] Answering a request: the token is
        // consumed, and the payload crosses the seam as the runtime's untyped
        // box. `Box::new` is where the sendability the checker proved becomes
        // Rust's `Send` bound on `SalvoMsg`.
        ("Reply.send", Some("Reply")) => format!("({}).send(std::boxed::Box::new({}))", a(0), a(1)),
        // [actor-spawn-expr] A pool is a scheduler index; `pool(n)` starts its
        // worker threads.
        // [actor-pool-fault-sink] `pool_with_sink`: the sink's addr plus the
        // builder that turns the host's reason into the language's `Fault`
        // message — the runtime cannot construct one, exactly as with `Exit`
        // [actor-watch].
        ("pool_with_sink", Some("Int")) => format!(
            "crate::scheduler::salvo_pool_with_sink((({}) as usize), Some(((({}) as usize), \
             |__reason_| std::boxed::Box::new(__Msg_Faults_::Faulted(Fault {{ reason: __reason_ }})))))",
            a(0),
            a(1)
        ),
        // [waitfor-dedicated] `thread()` is a pool of one, and the only
        // placement the language types `Dedicated` — the qualifier is erased,
        // so what reaches here is a plain pool id.
        ("thread", None) => "crate::scheduler::salvo_thread()".to_string(),
        // [runtime-handles] The core's token inside a reply token, or `None`
        // for one minted on another node.
        ("reply_token", Some("Reply")) => format!("({}).take_local()", a(0)),
        // time -----------------------------------------------------------
        // [time-ticker] [time-clock] [rs-time] The two clock readings, each a
        // plain `i64` of nanoseconds — the whole of what the host contributes
        // to the time surface. Everything else (`Duration`, `between`, the
        // correlation `DefaultClock` keeps) is ordinary Salvo over these.
        // [stream-handle] One counter for every stream table in the process.
        // [col-of-nonempty] The one intrinsic list constructor, the empty
        // mutable one; the others are Salvo over it and `add`. `vec![]` needs
        // no element type — rustc infers it from later use.
        ("List.Mut.new_empty", None) => "vec![]".to_string(),
        // `T?` is physical here, so an out-of-range index must produce
        // `None` rather than panic. The element is **borrowed**
        // (`Option<&T>`): `get` declares `(T in list)?`, and a
        // caller that needs ownership says `copy` [copy-opt-in]. (Until
        // 2026-09-11 every read cloned, even one that only tested `None`.)
        ("get", Some("[]")) => {
            if loc_lend {
                // [rs-loc] The locator form: the position when present,
                // `None` where the read would have answered `None` — same
                // absence semantics, no borrow taken.
                format!(
                    "{{ let __i_ = {}; if __i_ < {}.len() {{ Some(__i_) }} else {{ None }} }}",
                    index(1),
                    a(0)
                )
            } else {
                format!("{}.get({})", a(0), index(1))
            }
        }
        // `first` is a derived return (`in list`), so it
        // borrows rather than clones [proj-readonly-return].
        ("first", Some("[]")) => format!("{}.first()", a(0)),
        ("size", Some("[]")) => {
            format!("({}.len() as i32)", a(0))
        }
        // [interp-to-str] `[1, 2, 3]` — the format is fixed by the language,
        // not by the target's own collection formatting, so both backends
        // print the same text [backend-parity]. (Rust `Debug` would quote
        // strings and Kotlin's `toString` would not.)
        ("to_str", Some("[]")) => format!(
            "format!(\"[{{}}]\", {}.iter().map(|__e_| __e_.to_string())\
             .collect::<Vec<_>>().join(\", \"))",
            a(0)
        ),

        // std.core.array -----------------------------------------------------
        // [fn-variadic] The variadic tail *is* the array, so the constructor
        // is its argument: a `...spread` arrives as the whole thing (cloned,
        // since a variadic position is untracked and the source stays
        // usable), and a literal list of arguments builds one.
        // [col-slice] The range step and a list's slice; the last argument
        // is the step's location, for the trap. The locator form answers
        // the run's bounds, a position; the reader borrows the run.
        ("Array.range_step" | "Mut.range_step", Some("[]")) | ("List.slice" | "Mut.slice", Some("List")) => {
            let range = format!("crate::index::salvo_range({}, {}, ({}).len(), {})", a(1), a(2), a(0), a(3));
            if loc_lend {
                range
            } else {
                format!("{{ let __r_ = {range}; &({})[__r_.0..__r_.1] }}", a(0))
            }
        }
        ("swap", Some("[]")) => format!("crate::index::salvo_swap(&mut ({})[..], {}, {}, {})", a(0), a(1), a(2), a(3)),
        ("sort_in_place", Some("[]")) => format!(
            "{{ let mut __f_ = {}; crate::index::salvo_sort_by(&mut ({})[..], &mut |__x_, __y_| __f_(crate::lent::LentAt::lend(__x_), crate::lent::LentAt::lend(__y_))) }}",
            a(1),
            a(0)
        ),
        ("array_of", Some("[]")) if spread_any => owned_vec(),
        ("array_of", Some("[]")) => format!("crate::lent::SalvoArray(vec![{}])", args.join(", ")),

        // [col-by] The generated constructors: the callback is called once
        // per index, in order. `(0..n)` yields `i32`, which is what the
        // callback's parameter is [rs-fn-param-convention]. [effect-var]
        // `a(0)` is the callback's pack, borrowed and passed to it first at
        // every index.
        ("array_by", Some("Int")) => {
            format!(
                "{{ let __e_ = &({}); let __n_ = {}; let mut __f_ = {}; (0..(__n_)).map(|__i_| __f_(__e_, __i_)).collect::<crate::lent::SalvoArray<_>>() }}",
                a(0),
                a(1),
                a(2)
            )
        }

        // std.core.set -------------------------------------------------------
        // [col-key-eligible] An owned read of a snapshot element — a clone
        // here, where Kotlin can share the reference.
        ("snapshot_at", Some("List")) => {
            format!("{}.get({}).cloned()", a(0), index(1))
        }



        _ => return None,
    })
}

/// The Rust type an `intrinsic type` maps to [backend-intrinsic].
///
/// There is deliberately no `Mut` variant, unlike Kotlin's table:
/// mutability lives in the binding and the reference here, so `Mut`
/// erases [type-canbe-mut]. `Any` is absent because the backend has no
/// mapping for it and says so at the reference [backend-never-wrong].
pub fn type_name(name: &str) -> Option<&'static str> {
    Some(match name {
        "Str" => "String",
        "Int" => "i32",
        "Long" => "i64",
        "Float" => "f32",
        "Double" => "f64",
        "Bool" => "bool",
        "Char" => "char",
        "Byte" => "u8",
        // [actor-types] [rs-actor] The scheduler's handles: an addr and a pool
        // are indices into it, a reply token is its own type. Their type
        // *arguments* are dropped by `emit_named_parts` — the effect a
        // `Eff<E>` serves is the checker's business, and the message enum is
        // what carries payload types into the runtime.
        "Eff" => "usize",
        "Pool" => "usize",
        "Reply" => "crate::scheduler::SalvoReply",
        "None" => "()",
        // Only reachable in dead positions.
        "Never" => "()",
        "List" => "Vec",
        // [col-deque] Both ends O(1); `Deque` and `Mut Deque` are one type,
        // mutability living in the binding as for `Vec` [type-canbe-mut].
        "Deque" => "std::collections::VecDeque",
        _ => return None,
    })
}

/// The Rust integer type of a Salvo one.
fn rs_int(salvo: &str) -> &'static str {
    if salvo == "Long" {
        "i64"
    } else {
        "i32"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use salvo_syntax::ast::Item;
    use std::collections::BTreeMap;

    /// Every non-comptime `intrinsic fn` of std as `(module, name, receiver)`, the key the
    /// emitter looks its lowering up by.
    fn intrinsic_decls() -> Vec<(String, String, Option<String>)> {
        let program = salvo_testkit::front::clean_program("rs", &[("main.sv", "fn main() -> None {}\n")]);
        let mut out = Vec::new();
        for (file, module) in program.files.iter().zip(&program.modules) {
            if !file.is_std {
                continue;
            }
            for item in &module.items {
                let Item::Fn(f) = item else { continue };
                if !f.intrinsic || f.compfn.is_some() {
                    continue;
                }
                let recv = f.params.first().and_then(|p| salvo_backend::emit_util::type_base_name(&p.ty)).map(str::to_string);
                out.push((file.module.to_string(), f.name.name.clone(), recv));
            }
        }
        out
    }

    /// The intrinsics the emitter lowers itself, before the table is asked: they need the
    /// call's types or the actor machinery, so the table has no arm.
    const LOWERED_BY_THE_EMITTER: &[&str] = &["copy", "disjoint", "encode", "decode", "key_hash", "send", "pool_with_sink", "protocol", "watch_control"];

    /// [name-dot] The lowering key of an intrinsic is the full flat name of its declaration, so
    /// no two declarations of std share a `(name, receiver)` (`encode` and `decode` are
    /// declared by `std.codec` and by the router, which one arm serves).
    #[test]
    fn intrinsic_keys_unique() {
        let mut seen: BTreeMap<(String, Option<String>), Vec<String>> = BTreeMap::new();
        for (module, name, recv) in intrinsic_decls() {
            seen.entry((name, recv)).or_default().push(module);
        }
        let shared: Vec<_> = seen
            .iter()
            .filter(|(_, modules)| modules.len() > 1)
            .map(|((name, recv), modules)| format!("{name} on {recv:?}: {modules:?}"))
            .collect();
        assert_eq!(
            shared,
            vec![
                r#"decode on Some("Bytes"): ["std.codec", "std.runtime.routing"]"#.to_string(),
                r#"encode on Some("T"): ["std.codec", "std.runtime.routing"]"#.to_string(),
            ],
            "two std intrinsics share one lowering key"
        );
    }

    /// [backend-never-wrong] Every `intrinsic fn` of std has a lowering: a declaration whose key
    /// no arm names (a namespaced one still keyed by its base name) would reach the
    /// "no lowering" error in a program that calls it.
    #[test]
    fn intrinsic_keys_complete() {
        let args: Vec<String> = ["a0", "a1", "a2", "a3"].iter().map(|s| s.to_string()).collect();
        let mut missing = Vec::new();
        for (module, name, recv) in intrinsic_decls() {
            if LOWERED_BY_THE_EMITTER.contains(&name.as_str()) {
                continue;
            }
            if fn_call(&name, recv.as_deref(), &args, Spread::None, false).is_none() {
                missing.push(format!("{module}: {name} on {recv:?}"));
            }
        }
        assert!(missing.is_empty(), "intrinsic fns with no Rust lowering: {missing:#?}");
        // The last arm of the table says no, rather than guessing.
        assert!(fn_call("no_such_intrinsic", None, &args, Spread::None, false).is_none());
    }
}
