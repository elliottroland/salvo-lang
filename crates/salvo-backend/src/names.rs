//! [name-reserved] How a backend spells the names the compiler makes, so that
//! none is ever a name the program wrote and no two of them spell alike.
//!
//! A source name never ends in `_` (the lexer refuses one), and every name
//! the compiler makes does. Three shapes keep the compiler's own names apart:
//!
//! - a **fixed** name, `base_` ([`generated`]): `__v_`, `__a0_`,
//!   `__Codec_Point_`, `println__Str_`. No base ends in `_`, and none has a
//!   last `__` followed by a lowercase letter or digit only. The one fixed
//!   name made from another is a message enum's Kotlin codec, `__Codec_` +
//!   `__Msg_E_` + `_` = `__Codec___Msg_E__`: it ends in `__` like a
//!   temporary, but has `_` inside its word, which no temporary has;
//! - a **numbered IR local**, `base~n` in the IR, spelled `base__n_`
//!   ([`ir_local`]): `v~2` is `v__2_`, `__first~1` is `__first__1_`. What
//!   follows its last `__` is the IR's number (digits, or `f`, digits, `_`
//!   and digits), which is no fixed name's;
//! - an **emitter temporary**, `__{base}{n}__` ([`temp`]) with a base of
//!   lowercase letters only: it ends in `__` after a digit, which a numbered
//!   local never does and a fixed name does only as that codec.

use std::borrow::Cow;

pub use salvo_syntax::{generated_name as generated, is_reserved_name};

/// The spelling of an IR local's name: a name the program wrote as written
/// (the emitter still applies its own case and keyword rules to it), a
/// fixed name the compiler made (it already ends in `_`) as is, and a
/// numbered one, `base~n`, as `base__n_`.
pub fn ir_local(name: &str) -> Cow<'_, str> {
    match name.split_once('~') {
        Some((base, n)) => Cow::Owned(format!("{base}__{}_", n.replace('~', "__"))),
        None => Cow::Borrowed(name),
    }
}

/// Whether an IR local's name is one the compiler made: numbered, or fixed
/// with the trailing `_`. The emitters leave such a name's case alone.
pub fn is_generated_local(name: &str) -> bool {
    name.contains('~') || is_reserved_name(name)
}

/// The `n`th temporary an emitter makes for `base` (lowercase letters only):
/// `__{base}{n}__`.
pub fn temp(base: &str, n: u32) -> String {
    debug_assert!(!base.is_empty() && base.bytes().all(|b| b.is_ascii_lowercase()), "temporary base `{base}`");
    format!("__{base}{n}__")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// [name-reserved] The three shapes never meet, and none is a source name.
    #[test]
    fn generated_shapes_are_disjoint() {
        assert_eq!(ir_local("v~2"), "v__2_");
        assert_eq!(ir_local("__first~1"), "__first__1_");
        assert_eq!(ir_local("v_2"), "v_2");
        assert_eq!(ir_local("x~f3_2"), "x__f3_2_");
        assert_eq!(generated("__v"), "__v_");
        assert_eq!(temp("arg", 3), "__arg3__");
        for name in [ir_local("v~2").into_owned(), generated("__a0"), temp("c", 1)] {
            assert!(is_reserved_name(&name), "{name}");
        }
        assert_ne!(ir_local("__a0~1"), generated("__a0_1"));
        assert_ne!(ir_local("__c~1"), temp("c", 1));
        assert!(!is_generated_local("v_2") && !is_generated_local("__first") && !is_generated_local("_"));
        assert!(is_generated_local("v~2") && is_generated_local("__v_"));
    }
}

/// [tag-unit-name] The name of the empty struct a payload-less tag is, by the union that declares
/// it: `Stops_Cancelled_` for `Cancelled` of `type Stops = Timeout | Cancelled`. A fixed name the
/// compiler makes, so it is never a type the program declares (a `struct Cancelled` beside the
/// tag keeps its own name). `None` when `key` is no payload-less tag's struct.
pub fn unit_tag_struct(symbols: &salvo_core::Symbols<'_>, key: &str) -> Option<String> {
    let union = symbols.unit_tag_unions.get(key)?;
    Some(generated(&format!("{}_{key}", union.replace('.', "_"))))
}
