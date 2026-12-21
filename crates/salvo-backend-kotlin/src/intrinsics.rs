//! Kotlin lowerings for the standard library's `intrinsic` declarations
//! [backend-intrinsic].
//!
//! Every `intrinsic type`, `intrinsic fn` and `intrinsic handler` std
//! declares must be lowered here; anything missing is a codegen error at
//! the reference site, never a pass-through [backend-never-wrong]. This
//! table replaced the per-backend `define` template files that used to live
//! next to the std modules: the emitted text is the same, but it is now code
//! the backend owns, dispatched on the *checker-resolved* declaration rather
//! than matched by name and arity.
//!
//! Interpolation conventions match what the templates relied on: `args`
//! holds the already-rendered argument code in declaration order (a
//! variadic tail is pre-joined by the caller), and `type_args` holds the
//! call's resolved type arguments ([call-type-args]) — Kotlin needs them
//! spelled out for the list constructors, which kotlinc cannot infer from
//! an empty argument list.

/// The Kotlin lowering of a call to an `intrinsic fn` [platform-intrinsic-fn].
///
/// `name` is the declaration's name and `recv` the base type name of its
/// first parameter ([`crate::emit::type_base_name`] conventions, so an
/// array is `[]`) — together they identify the declaration the checker
/// resolved, which is what distinguishes std's overloads: `size(Str)`,
/// `size(List<T>)` and `size(Array<T>)` are three different lowerings.
///
/// `None` means this backend has no lowering, which the caller reports.
/// `copy` is absent deliberately: it dispatches on the
/// argument's *type* rather than the declaration, so the emitter lowers
/// it itself ([kt-copy]).
/// [col-index-trap] The intrinsics that trap at a bound out of range: the
/// emitter appends the call's location (`module:line:col`) last.
pub fn takes_location(name: &str, recv: Option<&str>) -> bool {
    matches!((name, recv), ("Array.range_step" | "Mut.range_step", Some("[]")) | ("List.slice" | "Mut.slice", Some("List")) | ("swap", Some("[]")))
}

pub fn fn_call(
    name: &str,
    recv: Option<&str>,
    args: &[String],
    type_args: &[String],
) -> Option<String> {
    let elem = || type_args.first().map(String::as_str).unwrap_or("Any");
    let a = |i: usize| args.get(i).map(String::as_str).unwrap_or("kotlin.TODO()");
    Some(match (name, recv) {
        // std.core.basic -----------------------------------------------------
        // [op-convert] The explicit numeric conversions. Kotlin's `toX()`
        // agrees with Rust's `as` case by case: float→int truncates toward
        // zero and saturates (NaN → 0), Long→Int keeps the low 32 bits,
        // Double→Float rounds.
        ("Long.to_int" | "Double.to_int" | "Float.to_int", Some("Long" | "Double" | "Float")) => format!("({}).toInt()", a(0)),
        ("Int.to_long" | "Double.to_long" | "Float.to_long", Some("Int" | "Double" | "Float")) => format!("({}).toLong()", a(0)),
        ("Int.to_double" | "Long.to_double" | "Float.to_double", Some("Int" | "Long" | "Float")) => format!("({}).toDouble()", a(0)),
        ("Int.to_float" | "Long.to_float" | "Double.to_float", Some("Int" | "Long" | "Double")) => format!("({}).toFloat()", a(0)),
        // [kt-byte-unsigned] [type-byte] A `Byte` is a `UByte` here, so the
        // pair round-trips through the unsigned type: `toUByte()` keeps the
        // low 8 bits exactly as Rust's `as u8` does, and `toInt()` widens
        // into 0..255 exactly as `as i32` does.
        ("to_byte", Some("Int")) => format!("({}).toUByte()", a(0)),
        ("Byte.to_int", Some("Byte")) => format!("({}).toInt()", a(0)),
        // std.throw ----------------------------------------------------------
        // [error-trace-read] [kt-trace-hidden-field] The trace of a `Result`: the runtime's
        // `traceParts`, built into std's structs by std's own `errorTraceOfParts`.
        ("ErrorTrace.from", Some("Result")) => format!("salvo.std.throw_.errorTraceOfParts(salvo.traceParts(salvo.traceOf({})))", a(0)),
        // std.core.basic and std.core.string (`cmp`, `eq`), std.core.compare
        // (`hash`) ------------------------------------------------------------
        // [cmp-groups] The canonical `cmp`/`eq`/`hash` at each intrinsic type;
        // `cmp` and `eq` are declared beside their types [op-unique-shape], and
        // the table keys on name and receiver, not module.
        //
        // Every one of these is `Comparable` on the JVM *except* `Str`, whose
        // `compareTo` is UTF-16 code-unit order where Salvo's `Str` order is
        // code point [kt-ordered] — so the string case goes through the same
        // runtime helper the sorted collections use, and the rest compare
        // natively.
        ("cmp", Some("Str")) => format!("salvo.__salvoCompare_({}, {})", a(0), a(1)),
        ("Int.cmp" | "Long.cmp" | "Byte.cmp" | "Char.cmp" | "Bool.cmp", Some("Int" | "Long" | "Byte" | "Char" | "Bool")) => {
            format!("({}).compareTo({})", a(0), a(1))
        }
        // [op-order] The floats' `cmp` is IEEE comparison, as `<` is: not
        // `compareTo`, whose total order puts `NaN` last. Each operand is
        // evaluated once, in order.
        ("Float.cmp" | "Double.cmp", Some(t @ ("Float" | "Double"))) => format!(
            "({{ __a_: {t}, __b_: {t} -> if (__a_ < __b_) -1 else if (__a_ > __b_) 1 else 0 }})({}, {})",
            a(0),
            a(1)
        ),
        // [interp-to-str] The scalars' text form as a function, so a
        // `?ToStr<T>` implicit can resolve one (added 2026-09-23 with the test
        // surface). `toString()` is what interpolation lowers to as well, so
        // `to_str(x)` and `"${x}"` agree by construction. `Double`/`Float`
        // have no `to_str`: the two hosts disagree about printing a whole
        // float.
        // A `Str` is its own text: `toString()` on one is kotlinc's
        // "redundant conversion" warning (0c item 15).
        ("to_str", Some("Str")) => a(0).to_string(),
        // [interp-float] Kotlin's own text is Salvo's rule.
        ("Int.to_str" | "Long.to_str" | "Byte.to_str" | "Char.to_str" | "Bool.to_str" | "Double.to_str" | "Float.to_str", Some("Int" | "Long" | "Byte" | "Char" | "Bool" | "Double" | "Float")) => {
            format!("({}).toString()", a(0))
        }
        // Structural equality on every intrinsic type: Kotlin's `==` is
        // `equals`, which is value equality for the boxed primitives and for
        // `String`. The float widths are IEEE here as they are on Rust
        // (`NaN != NaN`) because `Double == Double` on *primitive* operands
        // compiles to a numeric comparison.
        ("Int.eq" | "Long.eq" | "Double.eq" | "Float.eq" | "Byte.eq" | "Char.eq" | "Bool.eq" | "eq", Some("Int" | "Long" | "Double" | "Float" | "Byte" | "Char" | "Bool" | "Str")) => {
            format!("(({}) == ({}))", a(0), a(1))
        }
        // [fn-attached] [kt-bytes] A buffer compares **structurally**: the
        // [cmp-hash-values] The host's own digest, widened to the `Long` the
        // signature answers. Values differ from Rust's by design; what holds
        // on both is that equal values hash equal.
        ("Int.hash" | "Long.hash" | "Byte.hash" | "Char.hash" | "Bool.hash" | "Str.hash", Some("Int" | "Long" | "Byte" | "Char" | "Bool" | "Str")) => {
            format!("({}).hashCode().toLong()", a(0))
        }
        // [cmp-hash-values] The wrapping fold a structural `hash` combines
        // its fields with; the JVM's `Long` arithmetic wraps by itself.
        // [op-arith] [kt-op-arith] The arithmetic operators' functions, for a
        // call written out or a function value: an operator resolved to one of
        // these is the IR's own operator, and these are the same text. The
        // JVM's integer arithmetic wraps [op-wrap].
        ("Int.plus" | "Long.plus" | "Float.plus" | "Double.plus", Some("Int" | "Long" | "Float" | "Double")) => format!("(({}) + ({}))", a(0), a(1)),
        ("Int.minus" | "Long.minus" | "Float.minus" | "Double.minus", Some("Int" | "Long" | "Float" | "Double")) => format!("(({}) - ({}))", a(0), a(1)),
        ("Int.times" | "Long.times" | "Float.times" | "Double.times", Some("Int" | "Long" | "Float" | "Double")) => format!("(({}) * ({}))", a(0), a(1)),
        ("Int.divide" | "Long.divide" | "Float.divide" | "Double.divide", Some("Int" | "Long" | "Float" | "Double")) => format!("(({}) / ({}))", a(0), a(1)),
        ("Int.rem" | "Long.rem" | "Float.rem" | "Double.rem", Some("Int" | "Long" | "Float" | "Double")) => format!("(({}) % ({}))", a(0), a(1)),
        ("Int.neg" | "Long.neg" | "Float.neg" | "Double.neg", Some("Int" | "Long" | "Float" | "Double")) => format!("(-({}))", a(0)),
        // [op-pow] [kt-pow] `**`, which is always this call: the namespaced
        // `Int.pow`, `Long.pow` and `Double.pow`, and `Double.pow_double` for
        // `Double ** Double`. An
        // immediately invoked lambda takes the operands as its parameters, so
        // each is evaluated once, in order, and a nested `**` in an operand
        // shadows nothing. The integer powers are repeated squaring in the
        // wrapping arithmetic (the low bits of the exact power, as Rust's
        // `wrapping_pow`), and a negative exponent throws, as a zero divisor
        // does; `Double ** Int` is the same squaring, in the order the Rust
        // spelling uses, so the same bits; `Double ** Double` is the host's
        // `Math.pow`.
        ("Int.pow" | "Long.pow", Some(k @ ("Int" | "Long"))) => {
            let (t, one) = if k.starts_with("Long") { ("Long", "1L") } else { ("Int", "1") };
            format!(
                "({{ __b_: {t}, __e_: Int -> if (__e_ < 0) throw ArithmeticException(\"negative exponent in `**`: \" + __e_); \
                 var __x_ = __b_; var __n_ = __e_; var __r_ = {one}; while (__n_ > 0) {{ if ((__n_ and 1) == 1) __r_ *= __x_; \
                 __x_ *= __x_; __n_ = __n_ shr 1 }}; __r_ }})({}, {})",
                a(0),
                a(1)
            )
        }
        ("Double.pow", Some("Double")) => format!(
            "({{ __b_: Double, __e_: Int -> var __x_ = __b_; var __n_ = kotlin.math.abs(__e_.toLong()); var __r_ = 1.0; \
             while (__n_ > 0L) {{ if ((__n_ and 1L) == 1L) __r_ *= __x_; __x_ *= __x_; __n_ = __n_ shr 1 }}; \
             if (__e_ < 0) 1.0 / __r_ else __r_ }})({}, {})",
            a(0),
            a(1)
        ),
        ("Double.pow_double", Some("Double")) => format!("java.lang.Math.pow({}, {})", a(0), a(1)),
        // [op-bits] Kotlin's infix bit operations; its shifts already take
        // the count modulo the width, which is the language's rule.
        ("Int.bit_and" | "Long.bit_and", Some("Int" | "Long")) => format!("(({}) and ({}))", a(0), a(1)),
        ("Int.bit_or" | "Long.bit_or", Some("Int" | "Long")) => format!("(({}) or ({}))", a(0), a(1)),
        ("Int.bit_xor" | "Long.bit_xor", Some("Int" | "Long")) => format!("(({}) xor ({}))", a(0), a(1)),
        ("Int.bit_not" | "Long.bit_not", Some("Int" | "Long")) => format!("({}).inv()", a(0)),
        ("Int.bit_shl" | "Long.bit_shl", Some("Int" | "Long")) => format!("(({}) shl ({}))", a(0), a(1)),
        ("Int.bit_shr" | "Long.bit_shr", Some("Int" | "Long")) => format!("(({}) shr ({}))", a(0), a(1)),
        ("Int.bit_ushr" | "Long.bit_ushr", Some("Int" | "Long")) => format!("(({}) ushr ({}))", a(0), a(1)),
        // runtime ------------------------------------------------------
        // [runtime-handles] An addr and a pool are `Int` indices already.
        ("addr_index", Some("Eff")) | ("pool_index", Some("Pool")) | ("addr_of", Some("Int"))
        | ("pool_of", Some("Int")) => format!("({})", a(0)),
        // std.core.actor ---------------------------------------------------
        // [actor-replyto] [kt-actor] Answering a request: the token is
        // consumed and the payload crosses the seam as the runtime's `Any?`.
        ("Reply.send", Some("Reply")) => format!("{}.send({})", a(0), a(1)),
        // [actor-spawn-expr] A pool is a scheduler id; `pool(n)` starts its
        // daemon worker threads.
        // [actor-pool-fault-sink] `pool_with_sink`: the sink's addr plus the
        // builder that turns the host's reason into the language's `Fault`
        // message — the runtime cannot construct one, exactly as with `Exit`
        // [actor-watch].
        ("pool_with_sink", Some("Int")) => format!(
            "salvo.SalvoSched.poolWithSink({}, {}, {{ __reason_ -> \
             __Msg_Faults_.Faulted(Fault(__reason_)) }})",
            a(0),
            a(1)
        ),
        // [waitfor-dedicated] `thread()` is a pool of one, and the only
        // placement the language types `Dedicated` — the qualifier is erased,
        // so what reaches here is a plain pool id.
        ("thread", None) => "salvo.SalvoSched.thread()".to_string(),
        // [runtime-handles] The core's token inside a reply token, or `null`
        // for one minted on another node.
        ("reply_token", Some("Reply")) => format!("({}).takeLocal()", a(0)),
        // time -----------------------------------------------------------
        // [time-ticker] [time-clock] [kt-time] The two clock readings, each a
        // `Long` of nanoseconds — the whole of the host's contribution to the
        // time surface, matching `time.rs` number for number.
        // [stream-handle] One counter for every stream table in the process.
        // std.core.list ------------------------------------------------------
        // [col-of-nonempty] The one intrinsic list constructor, the empty
        // mutable one; the others are Salvo over it and `add`. The element
        // type is spelled out: `mutableListOf()` with no arguments leaves
        // kotlinc with nothing to infer from [backend-intrinsic].
        ("List.Mut.new_empty", None) => format!("mutableListOf<{}>()", elem()),
        // [interp-to-str] `[1, 2, 3]`, the language's format rather than the
        // JVM's — `joinToString` already produces exactly it, but writing it
        // out is what pins the parity with Rust [backend-parity].
        ("to_str", Some("[]")) => {
            format!("{}.joinToString(\", \", \"[\", \"]\")", a(0))
        }


        // [col-by] The generated constructors. The callback is handed to a
        // Kotlin builder (`Array(n, init)`, `MutableList(n, init)`) or to
        // `.map(init)` rather than being invoked inline: an immediately
        // applied lambda literal has no expected type, and kotlinc then
        // demands an explicit parameter type ("an explicit type is required
        // on a value parameter"). Passing it where a `(Int) -> T` is wanted
        // is what types its parameter.
        // [test-recover] [kt-assert-trap] The harness's catch: run the body,
        // answer the trap's message or `null`. `Throwable` rather than a
        // narrower type on purpose — the harness wants *every* death it can
        // survive, ours (`AssertionError`) and the host's (a null dereference,
        // an index out of bounds, a division by zero) alike.
        // [effect-var] `a(0)` is the callback's pack, passed to it first at
        // every index; bound ahead of the loop so each argument is evaluated
        // once, in order.
        ("array_by", Some("Int")) => {
            format!(
                "run {{ val __e_ = {}; val __n_ = {}; val __f_ = {}; MutableList<{}>(__n_) {{ __i_ -> __f_(__e_, __i_) }} }}",
                a(0),
                a(1),
                a(2),
                elem()
            )
        }
        // std.core.set -------------------------------------------------------
        // [col-key-eligible] An owned read of a snapshot element (`snapshot_at`)
        // is the emitter's, with `get` and `first` of an array: each answers a
        // `T?` built with `salvo.some` [kt-option-box]. Identity is the copy,
        // because element/key types are the immutable intrinsic types, which
        // is what `copy` of a generic cannot assume [kt-copy].

        // std.core.array -----------------------------------------------------
        // [fn-variadic] The variadic tail *is* the array; a `...spread`
        // arrives as `*arr`, which `arrayOf` re-wraps into an array of the
        // same elements.
        ("array_of", Some("[]")) => {
            if args.iter().any(|x| x.starts_with("*(")) {
                let parts: Vec<String> = args
                    .iter()
                    .map(|x| match x.strip_prefix("*(").and_then(|r| r.strip_suffix(')')) {
                        Some(inner) => format!("addAll({inner})"),
                        None => format!("add({x})"),
                    })
                    .collect();
                format!("mutableListOf<{}>().apply {{ {} }}", elem(), parts.join("; "))
            } else {
                format!("mutableListOf<{}>({})", elem(), args.join(", "))
            }
        }
        // [col-slice] The range step and a list's slice: a `SalvoSlice`
        // view of the run, the location last for the trap.
        ("Array.range_step" | "Mut.range_step", Some("[]")) | ("List.slice" | "Mut.slice", Some("List")) => format!("salvo.salvoSlice({}, {}, {}, {})", a(0), a(1), a(2), a(3)),
        ("disjoint", Some("[]")) => format!("salvo.salvoDisjoint({}, {})", a(0), a(1)),
        // [proj-disjoint] Two elements are disjoint when they are two objects.
        ("disjoint", _) => format!("({} !== {})", a(0), a(1)),
        ("swap", Some("[]")) => format!("salvo.salvoSwap({}, {}, {}, {})", a(0), a(1), a(2), a(3)),
        ("sort_in_place", Some("[]")) => format!("({}).sortWith {{ __x_, __y_ -> ({})(__x_, __y_) }}", a(0), a(1)),
        // `Array<T>` maps to Kotlin's `Array<T>`, which is *not* `Iterable`, hence the
        // `asIterable()` the list case does not need [type-array].
        ("size", Some("[]")) => format!("{}.size", a(0)),


        // std.core.bytes is platform code since 2026-10-04 [platform-value-type]:
        // `lib/platform/std/core/bytes.{rs,kt}`.

        _ => return None,
    })
}

/// The Kotlin type an `intrinsic type` maps to [backend-intrinsic], to
/// which the caller appends the rendered generic arguments.
pub fn type_name(name: &str) -> Option<&'static str> {
    Some(match name {
        "Str" => "String",
        "Int" => "Int",
        "Long" => "Long",
        "Float" => "Float",
        "Double" => "Double",
        "Bool" => "Boolean",
        "Char" => "Char",
        // [kt-byte-unsigned] Unsigned, so the same octet prints and compares
        // the same on both backends: a signed `Byte` would render 255 as
        // `-1` where Rust's `u8` renders `255` [backend-parity].
        "Byte" => "UByte",
        // [actor-types] [kt-actor] The scheduler's handles: an addr and a pool
        // are ids into it, a reply token is its own class. Their Salvo type
        // *arguments* are dropped by `emit_named_parts` — the effect a
        // `Eff<E>` serves is the checker's business, and the generated message
        // classes carry payload types.
        "Eff" => "Int",
        "Pool" => "Int",
        "Reply" => "salvo.SalvoReply",
        "None" => "Unit",
        "Any" => "Any",
        "Never" => "Nothing",
        "List" => "List",
        // [col-deque] One class for `Deque` and `Mut Deque`, as `SalvoBytes`
        // is for `Bytes` [type-canbe-mut].
        "Deque" => "kotlin.collections.ArrayDeque",
        _ => return None,
    })
}

/// The Kotlin type a `Mut`-qualified use of an `intrinsic type` maps to,
/// where that is a *different type* rather than an erased qualifier
/// [type-canbe-mut] — the one place a qualifier survives erasure on this
/// backend. `None` means the plain mapping applies.
pub fn mut_type_name(name: &str) -> Option<&'static str> {
    match name {
        "List" => Some("MutableList"),
        // [kt-mut-str] A string under construction. Unlike `MutableList`,
        // this is *not* a subtype of its immutable form, which is what
        // makes dropping `Mut` a conversion [str-drop-mut].
        "Str" => Some("StringBuilder"),
        _ => None,
    }
}

/// [str-drop-mut] [kt-mut-str] The conversion a value needs when its `Mut`
/// qualifier is dropped — i.e. when a `Mut T` is used where `T` is
/// required. `None` means none is needed: `MutableList<T>` *is* a
/// `List<T>`, so that drop is free, and every qualifier other than `Mut`
/// erases entirely [qual-erasure]. `StringBuilder` is the exception the
/// mechanism exists for: it is not a `String`.
///
/// Suffix rather than a wrapper call, so the caller appends it to the
/// already-emitted code.
pub fn drop_mut_suffix(name: &str) -> Option<&'static str> {
    match name {
        "Str" => Some(".toString()"),
        _ => None,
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
        let program = salvo_testkit::front::clean_program("kt", &[("main.sv", "fn main() -> None {}\n")]);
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

    /// The element reads whose result the emitter boxes [kt-option-box] before the table is asked.
    fn boxed_read(name: &str, recv: Option<&str>) -> bool {
        matches!((name, recv), ("get" | "first", Some("[]")) | ("snapshot_at", Some("List")))
    }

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
            if LOWERED_BY_THE_EMITTER.contains(&name.as_str()) || boxed_read(&name, recv.as_deref()) {
                continue;
            }
            if fn_call(&name, recv.as_deref(), &args, &["T".to_string()]).is_none() {
                missing.push(format!("{module}: {name} on {recv:?}"));
            }
        }
        assert!(missing.is_empty(), "intrinsic fns with no Kotlin lowering: {missing:#?}");
        // The last arm of the table says no, rather than guessing.
        assert!(fn_call("no_such_intrinsic", None, &args, &[]).is_none());
    }
}
