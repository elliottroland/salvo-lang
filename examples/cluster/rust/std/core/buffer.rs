use crate::std_core_iterator::Finished;
use crate::std_core_index::Idx__Int_qualifies_;
use crate::std_core_string::Mut_Str;
use crate::std_core_range::RangeIter;
use crate::std_core_string::append_platform_;
use crate::std_core_iterator::emitted;
use crate::std_core_iterator::finished;
use crate::std_core_range::next;
use crate::std_core_range::range__Int_;


/// [platform-type] The host's `IntBuffer`.
pub use crate::platform_std_core_buffer::IntBuffer;
const _: fn() = || { fn __contract_<T: Send + 'static + crate::lent::LentMut + Clone + crate::lent::Own + std::fmt::Debug + PartialEq + Eq + std::hash::Hash>() {} __contract_::<IntBuffer>(); };
const _: fn() = || { fn __each_(x: &IntBuffer) -> impl Iterator<Item = i32> + '_ { crate::platform_std_core_buffer::each_int_buffer(x).map(|e| e.clone()) } let _ = __each_; };

/// [platform-type] The host's `LongBuffer`.
pub use crate::platform_std_core_buffer::LongBuffer;
const _: fn() = || { fn __contract_<T: Send + 'static + crate::lent::LentMut + Clone + crate::lent::Own + std::fmt::Debug + PartialEq + Eq + std::hash::Hash>() {} __contract_::<LongBuffer>(); };
const _: fn() = || { fn __each_(x: &LongBuffer) -> impl Iterator<Item = i64> + '_ { crate::platform_std_core_buffer::each_long_buffer(x).map(|e| e.clone()) } let _ = __each_; };

pub fn int_buffer(mut size: i32, mut fill: i32) -> crate::std_core_buffer::IntBuffer {
    return crate::std_core_buffer::new_int_platform_(size, fill);
}

pub fn long_buffer(mut size: i32, mut fill: i64) -> crate::std_core_buffer::LongBuffer {
    return crate::std_core_buffer::new_long_platform_(size, fill);
}

pub fn size__IntBuffer_(buf: &crate::std_core_buffer::IntBuffer) -> i32 {
    return crate::std_core_buffer::int_size_platform_(buf);
}

pub fn size__LongBuffer_(buf: &crate::std_core_buffer::LongBuffer) -> i32 {
    return crate::std_core_buffer::long_size_platform_(buf);
}

pub fn get__IntBuffer_Int_(buf: &crate::std_core_buffer::IntBuffer, mut index: i32) -> Option<i32> {
    if crate::std_core_index::Idx__Int_qualifies_::<crate::std_core_buffer::IntBuffer>(index, buf, &mut |__a0_: &crate::std_core_buffer::IntBuffer| crate::std_core_buffer::size__IntBuffer_(__a0_)) {
        return Some(crate::std_core_buffer::int_get_platform_(buf, i32::wrapping_add(index, 0i32)));
    };
    return None;
}

pub fn get__LongBuffer_Int_(buf: &crate::std_core_buffer::LongBuffer, mut index: i32) -> Option<i64> {
    if crate::std_core_index::Idx__Int_qualifies_::<crate::std_core_buffer::LongBuffer>(index, buf, &mut |__a0_: &crate::std_core_buffer::LongBuffer| crate::std_core_buffer::size__LongBuffer_(__a0_)) {
        return Some(crate::std_core_buffer::long_get_platform_(buf, i32::wrapping_add(index, 0i32)));
    };
    return None;
}

pub fn get__IntBuffer_IdxInt_(buf: &crate::std_core_buffer::IntBuffer, mut index: i32) -> i32 {
    return crate::std_core_buffer::int_get_platform_(buf, i32::wrapping_add(index, 0i32));
}

pub fn get__LongBuffer_IdxInt_(buf: &crate::std_core_buffer::LongBuffer, mut index: i32) -> i64 {
    return crate::std_core_buffer::long_get_platform_(buf, i32::wrapping_add(index, 0i32));
}

pub fn replace__IntBuffer_Int_Int_(buf: &mut crate::std_core_buffer::IntBuffer, mut index: i32, mut value: i32) -> i32 {
    return crate::std_core_buffer::int_replace_platform_(&mut *buf, i32::wrapping_add(index, 0i32), value);
}

pub fn replace__LongBuffer_Int_Long_(buf: &mut crate::std_core_buffer::LongBuffer, mut index: i32, mut value: i64) -> i64 {
    return crate::std_core_buffer::long_replace_platform_(&mut *buf, i32::wrapping_add(index, 0i32), value);
}

pub fn clear__IntBuffer_Int_(buf: &mut crate::std_core_buffer::IntBuffer, mut fill: i32) {
    crate::std_core_buffer::int_clear_platform_(&mut *buf, fill);
}

pub fn clear__LongBuffer_Long_(buf: &mut crate::std_core_buffer::LongBuffer, mut fill: i64) {
    crate::std_core_buffer::long_clear_platform_(&mut *buf, fill);
}

pub fn iter__IntBuffer_(buf: &crate::std_core_buffer::IntBuffer) -> crate::std_core_buffer::IntBufferIter<'_> {
    return crate::std_core_buffer::IntBufferIter { buf: buf, at: 0i32 };
}

#[derive(Clone, Debug, PartialEq)]
pub struct IntBufferIter<'s_> {
    pub buf: &'s_ crate::std_core_buffer::IntBuffer,
    pub at: i32,
}
crate::lent::lent_by_clone!(['s_] IntBufferIter<'s_>);

pub fn next__IntBufferIter_(p: &mut crate::std_core_buffer::IntBufferIter<'_>) -> crate::unions::Union2<i32, crate::std_core_iterator::Finished> {
    if (p.at >= crate::std_core_buffer::int_size_platform_(p.buf)) {
        return crate::unions::Union2::U2(crate::std_core_iterator::finished());
    };
    let mut value: i32 = crate::std_core_buffer::int_get_platform_(p.buf, p.at);
    p.at = i32::wrapping_add(p.at, 1i32);
    return crate::unions::Union2::U1(crate::std_core_iterator::emitted::<i32>(value));
}

pub fn iter__LongBuffer_(buf: &crate::std_core_buffer::LongBuffer) -> crate::std_core_buffer::LongBufferIter<'_> {
    return crate::std_core_buffer::LongBufferIter { buf: buf, at: 0i32 };
}

#[derive(Clone, Debug, PartialEq)]
pub struct LongBufferIter<'s_> {
    pub buf: &'s_ crate::std_core_buffer::LongBuffer,
    pub at: i32,
}
crate::lent::lent_by_clone!(['s_] LongBufferIter<'s_>);

pub fn next__LongBufferIter_(p: &mut crate::std_core_buffer::LongBufferIter<'_>) -> crate::unions::Union2<i64, crate::std_core_iterator::Finished> {
    if (p.at >= crate::std_core_buffer::long_size_platform_(p.buf)) {
        return crate::unions::Union2::U2(crate::std_core_iterator::finished());
    };
    let mut value: i64 = crate::std_core_buffer::long_get_platform_(p.buf, p.at);
    p.at = i32::wrapping_add(p.at, 1i32);
    return crate::unions::Union2::U1(crate::std_core_iterator::emitted::<i64>(value));
}

pub fn to_str__IntBuffer_(buf: &crate::std_core_buffer::IntBuffer) -> String {
    let mut out: String = crate::std_core_string::Mut_Str(crate::lent::SalvoArray(vec![String::from("[")]));
    let mut __pass__1_: crate::std_core_range::RangeIter = crate::std_core_range::range__Int_(crate::std_core_buffer::size__IntBuffer_(buf));
    loop {
        let mut __step__2_: crate::unions::Union2<i32, crate::std_core_iterator::Finished> = crate::std_core_range::next(&mut __pass__1_);
        if matches!(__step__2_, crate::unions::Union2::U1(_)) {
            let mut __emitted__3_ = match &__step__2_ { crate::unions::Union2::U1(__v_) => *__v_, _ => unreachable!() };
            let mut i: i32 = __emitted__3_;
            if (i > 0i32) {
                crate::std_core_string::append_platform_(&mut out, &String::from(", "));
            };
            crate::std_core_string::append_platform_(&mut out, &format!("{}", crate::std_core_buffer::int_get_platform_(buf, i)));
        } else {
            break;
        };
    }
    crate::std_core_string::append_platform_(&mut out, &String::from("]"));
    return out;
}

pub fn to_str__LongBuffer_(buf: &crate::std_core_buffer::LongBuffer) -> String {
    let mut out: String = crate::std_core_string::Mut_Str(crate::lent::SalvoArray(vec![String::from("[")]));
    let mut __pass__1_: crate::std_core_range::RangeIter = crate::std_core_range::range__Int_(crate::std_core_buffer::size__LongBuffer_(buf));
    loop {
        let mut __step__2_: crate::unions::Union2<i32, crate::std_core_iterator::Finished> = crate::std_core_range::next(&mut __pass__1_);
        if matches!(__step__2_, crate::unions::Union2::U1(_)) {
            let mut __emitted__3_ = match &__step__2_ { crate::unions::Union2::U1(__v_) => *__v_, _ => unreachable!() };
            let mut i: i32 = __emitted__3_;
            if (i > 0i32) {
                crate::std_core_string::append_platform_(&mut out, &String::from(", "));
            };
            crate::std_core_string::append_platform_(&mut out, &format!("{}", crate::std_core_buffer::long_get_platform_(buf, i)));
        } else {
            break;
        };
    }
    crate::std_core_string::append_platform_(&mut out, &String::from("]"));
    return out;
}

pub fn new_int_platform_(mut size: i32, mut fill: i32) -> crate::std_core_buffer::IntBuffer {
    crate::platform_std_core_buffer::new_int(size, fill)
}

pub fn int_size_platform_(buf: &crate::std_core_buffer::IntBuffer) -> i32 {
    crate::platform_std_core_buffer::int_size(buf)
}

pub fn int_get_platform_(buf: &crate::std_core_buffer::IntBuffer, mut index: i32) -> i32 {
    crate::platform_std_core_buffer::int_get(buf, index)
}

pub fn int_replace_platform_(buf: &mut crate::std_core_buffer::IntBuffer, mut index: i32, mut value: i32) -> i32 {
    crate::platform_std_core_buffer::int_replace(buf, index, value)
}

pub fn int_clear_platform_(buf: &mut crate::std_core_buffer::IntBuffer, mut fill: i32) {
    crate::platform_std_core_buffer::int_clear(buf, fill)
}

pub fn new_long_platform_(mut size: i32, mut fill: i64) -> crate::std_core_buffer::LongBuffer {
    crate::platform_std_core_buffer::new_long(size, fill)
}

pub fn long_size_platform_(buf: &crate::std_core_buffer::LongBuffer) -> i32 {
    crate::platform_std_core_buffer::long_size(buf)
}

pub fn long_get_platform_(buf: &crate::std_core_buffer::LongBuffer, mut index: i32) -> i64 {
    crate::platform_std_core_buffer::long_get(buf, index)
}

pub fn long_replace_platform_(buf: &mut crate::std_core_buffer::LongBuffer, mut index: i32, mut value: i64) -> i64 {
    crate::platform_std_core_buffer::long_replace(buf, index, value)
}

pub fn long_clear_platform_(buf: &mut crate::std_core_buffer::LongBuffer, mut fill: i64) {
    crate::platform_std_core_buffer::long_clear(buf, fill)
}
