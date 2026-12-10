use crate::std_core_iterator::Finished;
use crate::std_core_list::add_platform_;
use crate::std_core_iterator::emitted;
use crate::std_core_iterator::finished;
use crate::std_core_list::remove_back;


/// [platform-type] The host's `Str`.
pub use crate::platform_std_core_string::Str;
const _: fn() = || { fn __contract_<T: Send + 'static + crate::lent::LentMut + Clone + crate::lent::Own + std::fmt::Debug + PartialEq + Eq + std::hash::Hash>() {} __contract_::<Str>(); };
const _: fn() = || { fn __each_(x: &Str) -> impl Iterator<Item = char> + '_ { crate::platform_std_core_string::each(x).map(|e| e.clone()) } let _ = __each_; };

pub fn Mut_Str(mut parts: crate::lent::SalvoArray<String>) -> String {
    let mut out: String = crate::std_core_string::empty_str_platform_();
    for mut part in parts.iter().cloned() {
        crate::std_core_string::append_platform_(&mut out, &part);
    }
    return out;
}

pub fn empty_str_platform_() -> String {
    crate::platform_std_core_string::empty_str()
}

pub fn size_platform_(str: &str) -> i32 {
    crate::platform_std_core_string::size(str)
}

pub fn byte_size_platform_(str: &str) -> i64 {
    crate::platform_std_core_string::byte_size(str)
}

pub fn char_at_platform_(str: &str, mut index: i32) -> Option<char> {
    crate::platform_std_core_string::char_at(str, index)
}

pub fn char_at(str: &str, mut index: i32) -> char {
    let mut char: Option<char> = crate::std_core_string::char_at_platform_(str, index);
    if !(char.is_some()) { panic!("salvo: assertion failed at std.core.string:167:5") };
    let mut char__1_ = char.unwrap();
    return char__1_;
}

pub fn iter(str: &str) -> crate::std_core_string::StrIter<'_> {
    return crate::std_core_string::StrIter { text: str, at: 0i32 };
}

#[derive(Clone, Debug, PartialEq)]
pub struct StrIter<'s_> {
    pub text: &'s_ str,
    pub at: i32,
}
crate::lent::lent_by_clone!(['s_] StrIter<'s_>);

pub fn next(p: &mut crate::std_core_string::StrIter<'_>) -> crate::unions::Union2<char, crate::std_core_iterator::Finished> {
    let mut chr: Option<char> = crate::std_core_string::char_at_platform_(p.text, p.at);
    if chr.is_none() {
        return crate::unions::Union2::U2(crate::std_core_iterator::finished());
    };
    p.at = i32::wrapping_add(p.at, 1i32);
    let mut chr__1_ = chr.unwrap();
    return crate::unions::Union2::U1(crate::std_core_iterator::emitted::<char>(chr__1_));
}

pub fn split_platform_(str: &str, sep: &str) -> Vec<String> {
    crate::platform_std_core_string::split(str, sep)
}

pub fn index_of_platform_(str: &str, needle: &str) -> Option<i32> {
    crate::platform_std_core_string::index_of(str, needle)
}

pub fn index_of(str: &str, needle: &str, mut from: i32) -> Option<i32> {
    return crate::std_core_string::index_of_from_platform_(str, needle, from);
}

pub fn index_of_from_platform_(str: &str, needle: &str, mut from: i32) -> Option<i32> {
    crate::platform_std_core_string::index_of_from(str, needle, from)
}

pub fn last_index_of_platform_(str: &str, needle: &str) -> Option<i32> {
    crate::platform_std_core_string::last_index_of(str, needle)
}

pub fn replace_platform_(str: &str, from: &str, to: &str) -> String {
    crate::platform_std_core_string::replace(str, from, to)
}

pub fn trim_start_platform_(str: &str) -> String {
    crate::platform_std_core_string::trim_start(str)
}

pub fn trim_end_platform_(str: &str) -> String {
    crate::platform_std_core_string::trim_end(str)
}

pub fn contains_platform_(str: &str, needle: &str) -> bool {
    crate::platform_std_core_string::contains(str, needle)
}

pub fn starts_with_platform_(str: &str, prefix: &str) -> bool {
    crate::platform_std_core_string::starts_with(str, prefix)
}

pub fn ends_with_platform_(str: &str, suffix: &str) -> bool {
    crate::platform_std_core_string::ends_with(str, suffix)
}

pub fn trim_platform_(str: &str) -> String {
    crate::platform_std_core_string::trim(str)
}

pub fn trim_prefix_platform_(str: &str, prefix: &str) -> String {
    crate::platform_std_core_string::trim_prefix(str, prefix)
}

pub fn trim_suffix_platform_(str: &str, suffix: &str) -> String {
    crate::platform_std_core_string::trim_suffix(str, suffix)
}

pub fn substr_platform_(str: &str, mut start: i32, mut end: i32) -> Option<&str> {
    crate::platform_std_core_string::substr(str, start, end)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Span {
    pub start: i32,
    pub end: i32,
}
crate::lent::lent_by_clone!([] Span);

impl crate::wire::__Wire_ for Span {
    fn __name_() -> String {
        "Span".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.start, out);
        crate::wire::__Wire_::__enc_(&self.end, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            start: crate::wire::__Wire_::__dec_(r)?,
            end: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn SpanOf__Span_qualifies_(span: &crate::std_core_string::Span, str: &str) -> bool {
    return (((span.start >= 0i32) && (span.start <= span.end)) && (span.end <= crate::std_core_string::size_platform_(str)));
}

pub fn substr<'a_>(str: &'a_ str, at: &crate::std_core_string::Span) -> &'a_ str {
    return {
        let mut __pick1_: Option<&str> = crate::std_core_string::substr_platform_(str, at.start, at.end);
        if __pick1_.is_some() {
            let mut __pick1__1_ = __pick1_.unwrap();
            __pick1__1_
        } else {
            panic!("salvo: unreachable at std.core.string:362:45")
        }
    };
}

pub fn to_upper_platform_(str: &str) -> String {
    crate::platform_std_core_string::to_upper(str)
}

pub fn to_lower_platform_(str: &str) -> String {
    crate::platform_std_core_string::to_lower(str)
}

pub fn join_platform_(parts: &Vec<String>, sep: &str) -> String {
    crate::platform_std_core_string::join(parts, sep)
}

pub fn parse_int_platform_(str: &str) -> Option<i32> {
    crate::platform_std_core_string::parse_int(str)
}

pub fn parse_long_platform_(str: &str) -> Option<i64> {
    crate::platform_std_core_string::parse_long(str)
}

pub fn parse_double_platform_(str: &str) -> Option<f64> {
    crate::platform_std_core_string::parse_double(str)
}

pub fn parse_bool(str: &str) -> Option<bool> {
    if (&str[..] == &String::from("true")[..]) {
        return Some(true);
    };
    if (&str[..] == &String::from("false")[..]) {
        return Some(false);
    };
    return None;
}

pub fn from_str__Str_StrOpt_(s: &str) -> Option<String> {
    return Some((s).to_string());
}

pub fn from_str__Str_IntOpt_(s: &str) -> Option<i32> {
    return crate::std_core_string::parse_int_platform_(s);
}

pub fn from_str__Str_LongOpt_(s: &str) -> Option<i64> {
    return crate::std_core_string::parse_long_platform_(s);
}

pub fn from_str__Str_DoubleOpt_(s: &str) -> Option<f64> {
    return crate::std_core_string::parse_double_platform_(s);
}

pub fn from_str__Str_BoolOpt_(s: &str) -> Option<bool> {
    return crate::std_core_string::parse_bool(s);
}

pub fn append_platform_(str: &mut String, text: &str) {
    crate::platform_std_core_string::append(str, text)
}

pub fn append(str: &mut String, mut char: char) {
    crate::std_core_string::append_char_platform_(&mut *str, char);
}

pub fn append_char_platform_(str: &mut String, mut char: char) {
    crate::platform_std_core_string::append_char(str, char)
}

pub fn set_platform_(str: &mut String, mut index: i32, mut chr: char) -> bool {
    crate::platform_std_core_string::set(str, index, chr)
}

pub fn clear_platform_(str: &mut String) {
    crate::platform_std_core_string::clear(str)
}

pub fn is_empty(str: &str) -> bool {
    return (crate::std_core_string::size_platform_(str) == 0i32);
}

pub fn repeat(str: &str, mut n: i32) -> String {
    let mut out: String = crate::std_core_string::Mut_Str(crate::lent::SalvoArray(vec![]));
    let mut i: i32 = 0i32;
    loop {
        if !((i < n)) {
            break;
        };
        crate::std_core_string::append_platform_(&mut out, str);
        i = i32::wrapping_add(i, 1i32);
    }
    return out;
}

pub fn lines(str: &str) -> Vec<String> {
    let mut parts: Vec<String> = crate::std_core_string::split_platform_(str, &String::from("\n"));
    if ((crate::std_core_list::size_platform_::<String>(&parts) > 1i32) && crate::std_core_string::ends_with_platform_(str, &String::from("\n"))) {
        let mut _end: Vec<String> = crate::std_core_list::remove_back::<String>(&mut parts, 1i32);
    };
    let mut out: Vec<String> = vec![];
    for mut p in parts.iter() {
        crate::std_core_list::add_platform_::<String>(&mut out, crate::std_core_string::trim_suffix_platform_(p, &String::from("\r")));
    }
    return out;
}

pub fn split_once(str: &str, sep: &str) -> Option<(String, String)> {
    let mut at: Option<i32> = crate::std_core_string::index_of_platform_(str, sep);
    if at.is_some() {
        let mut i = at.unwrap();
        let mut before: String = {
            let mut __pick2_: Option<&str> = crate::std_core_string::substr_platform_(str, 0i32, i);
            if __pick2_.is_some() {
                let mut __pick2__1_ = __pick2_.unwrap();
                (__pick2__1_).to_string()
            } else {
                ("").to_string()
            }
        };
        let mut after: String = {
            let mut __pick3_: Option<&str> = crate::std_core_string::substr_platform_(str, i32::wrapping_add(i, crate::std_core_string::size_platform_(sep)), crate::std_core_string::size_platform_(str));
            if __pick3_.is_some() {
                let mut __pick3__2_ = __pick3_.unwrap();
                (__pick3__2_).to_string()
            } else {
                ("").to_string()
            }
        };
        return Some((before, after));
    };
    return None;
}

pub fn split_last(str: &str, sep: &str) -> Option<(String, String)> {
    let mut at: Option<i32> = crate::std_core_string::last_index_of_platform_(str, sep);
    if at.is_some() {
        let mut i = at.unwrap();
        let mut before: String = {
            let mut __pick4_: Option<&str> = crate::std_core_string::substr_platform_(str, 0i32, i);
            if __pick4_.is_some() {
                let mut __pick4__1_ = __pick4_.unwrap();
                (__pick4__1_).to_string()
            } else {
                ("").to_string()
            }
        };
        let mut after: String = {
            let mut __pick5_: Option<&str> = crate::std_core_string::substr_platform_(str, i32::wrapping_add(i, crate::std_core_string::size_platform_(sep)), crate::std_core_string::size_platform_(str));
            if __pick5_.is_some() {
                let mut __pick5__2_ = __pick5_.unwrap();
                (__pick5__2_).to_string()
            } else {
                ("").to_string()
            }
        };
        return Some((before, after));
    };
    return None;
}
