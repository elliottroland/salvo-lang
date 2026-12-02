use crate::std_core_iterator::Finished;
use crate::std_core_iterator::emitted;
use crate::std_core_iterator::finished;


/// [platform-type] The host's `Bytes`.
pub use crate::platform_std_core_bytes::Bytes;
const _: fn() = || { fn __contract_<T: Send + 'static + crate::lent::LentMut + Clone + crate::lent::Own + std::fmt::Debug + PartialEq + Eq + std::hash::Hash>() {} __contract_::<Bytes>(); };
const _: fn() = || { fn __each_(x: &Bytes) -> impl Iterator<Item = u8> + '_ { crate::platform_std_core_bytes::each(x).map(|e| e.clone()) } let _ = __each_; };

pub fn bytes_of(mut elems: crate::lent::SalvoArray<u8>) -> crate::std_core_bytes::Bytes {
    let mut out: crate::std_core_bytes::Bytes = crate::std_core_bytes::empty_bytes_platform_();
    for mut b in elems.iter().copied() {
        crate::std_core_bytes::add_platform_(&mut out, b);
    }
    return out;
}

pub fn mut_bytes(mut parts: crate::lent::SalvoArray<crate::std_core_bytes::Bytes>) -> crate::std_core_bytes::Bytes {
    let mut out: crate::std_core_bytes::Bytes = crate::std_core_bytes::empty_bytes_platform_();
    for mut part in parts.iter().cloned() {
        crate::std_core_bytes::append_platform_(&mut out, &part);
    }
    return out;
}

pub fn empty_bytes_platform_() -> crate::std_core_bytes::Bytes {
    crate::platform_std_core_bytes::empty_bytes()
}

pub fn to_bytes_platform_(str: &str) -> crate::std_core_bytes::Bytes {
    crate::platform_std_core_bytes::to_bytes(str)
}

pub fn str_of_bytes_platform_(data: &crate::std_core_bytes::Bytes) -> Option<String> {
    crate::platform_std_core_bytes::str_of_bytes(data)
}

pub fn eq_platform_(a: &crate::std_core_bytes::Bytes, b: &crate::std_core_bytes::Bytes) -> bool {
    crate::platform_std_core_bytes::eq(a, b)
}

pub fn size_platform_(data: &crate::std_core_bytes::Bytes) -> i32 {
    crate::platform_std_core_bytes::size(data)
}

pub fn get_platform_(data: &crate::std_core_bytes::Bytes, mut index: i32) -> Option<u8> {
    crate::platform_std_core_bytes::get(data, index)
}

pub fn slice_platform_(data: &crate::std_core_bytes::Bytes, mut start: i32, mut end: i32) -> Option<crate::std_core_bytes::Bytes> {
    crate::platform_std_core_bytes::slice(data, start, end)
}

pub fn index_of_platform_(data: &crate::std_core_bytes::Bytes, mut byte: u8) -> Option<i32> {
    crate::platform_std_core_bytes::index_of(data, byte)
}

pub fn add_platform_(data: &mut crate::std_core_bytes::Bytes, mut byte: u8) {
    crate::platform_std_core_bytes::add(data, byte)
}

pub fn append_platform_(data: &mut crate::std_core_bytes::Bytes, more: &crate::std_core_bytes::Bytes) {
    crate::platform_std_core_bytes::append(data, more)
}

pub fn set_platform_(data: &mut crate::std_core_bytes::Bytes, mut index: i32, mut byte: u8) -> bool {
    crate::platform_std_core_bytes::set(data, index, byte)
}

pub fn clear_platform_(data: &mut crate::std_core_bytes::Bytes) {
    crate::platform_std_core_bytes::clear(data)
}

pub fn to_str_platform_(data: &crate::std_core_bytes::Bytes) -> String {
    crate::platform_std_core_bytes::to_str(data)
}

pub fn to_hex_platform_(data: &crate::std_core_bytes::Bytes) -> String {
    crate::platform_std_core_bytes::to_hex(data)
}

pub fn iter(data: &crate::std_core_bytes::Bytes) -> crate::std_core_bytes::BytesIter<'_> {
    return crate::std_core_bytes::BytesIter { data: data, at: 0i32 };
}

#[derive(Clone, Debug, PartialEq)]
pub struct BytesIter<'s_> {
    pub data: &'s_ crate::std_core_bytes::Bytes,
    pub at: i32,
}
crate::lent::lent_by_clone!(['s_] BytesIter<'s_>);

pub fn next(p: &mut crate::std_core_bytes::BytesIter<'_>) -> crate::unions::Union2<u8, crate::std_core_iterator::Finished> {
    let mut b: Option<u8> = crate::std_core_bytes::get_platform_(p.data, p.at);
    if b.is_none() {
        return crate::unions::Union2::U2(crate::std_core_iterator::finished());
    };
    p.at = i32::wrapping_add(p.at, 1i32);
    let mut b__1_ = b.unwrap();
    return crate::unions::Union2::U1(crate::std_core_iterator::emitted::<u8>(b__1_));
}
