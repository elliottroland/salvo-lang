#![allow(non_snake_case, non_camel_case_types, unused_mut, unused_parens, unused_imports, dead_code, unreachable_code, unused_variables, path_statements, unused_must_use, suspicious_double_ref_op, non_upper_case_globals, unused_braces, unused_assignments)]
#[path = "unions/mod.rs"]
pub mod unions;
#[path = "lent.rs"]
pub mod lent;
#[path = "strings.rs"]
pub mod strings;
#[path = "seq.rs"]
pub mod seq;
#[path = "index.rs"]
pub mod index;
#[path = "hosttime.rs"]
pub mod hosttime;
#[path = "wire.rs"]
pub mod wire;
#[path = "std/core/array.rs"]
pub mod std_core_array;
#[path = "std/core/basic.rs"]
pub mod std_core_basic;
#[path = "std/core/checked.rs"]
pub mod std_core_checked;
#[path = "std/core/compare.rs"]
pub mod std_core_compare;
#[path = "std/core/console.rs"]
pub mod std_core_console;
#[path = "std/core/index.rs"]
pub mod std_core_index;
#[path = "std/core/iterator.rs"]
pub mod std_core_iterator;
#[path = "std/core/list.rs"]
pub mod std_core_list;
#[path = "std/core/nonempty.rs"]
pub mod std_core_nonempty;
#[path = "std/core/range.rs"]
pub mod std_core_range;
#[path = "std/core/ref.rs"]
pub mod std_core_ref;
#[path = "std/core/seq.rs"]
pub mod std_core_seq;
#[path = "std/core/string.rs"]
pub mod std_core_string;
#[path = "platform/std/core/console.rs"]
pub mod platform_std_core_console;
#[path = "platform/std/core/list.rs"]
pub mod platform_std_core_list;
#[path = "platform/std/core/string.rs"]
pub mod platform_std_core_string;

use crate::std_core_console::Console;
use crate::std_core_iterator::Finished;
use crate::std_core_list::ListIter;
use crate::std_core_list::List__T_TArray_;
use crate::std_core_string::Mut_Str;
use crate::std_core_range::RangeIter;
use crate::std_core_string::StrIter;
use crate::std_core_list::add_platform_;
use crate::std_core_string::append_platform_;
use crate::std_core_iterator::emitted;
use crate::std_core_seq::filter__It_Fn_;
use crate::std_core_seq::filter__List_Fn_;
use crate::std_core_iterator::finished;
use crate::std_core_list::get_platform_;
use crate::std_core_seq::map__It_Fn_;
use crate::std_core_seq::map__List_Fn_;
use crate::std_core_seq::map_to;
use crate::std_core_list::next__ListIter_;
use crate::std_core_console::println__Str_;
use crate::std_core_range::range__Int_Int_Int_;
use crate::std_core_seq::reduce__It_A_Fn_;
use crate::std_core_seq::reduce__List_A_Fn_;


pub fn describe_container(console_: &crate::std_core_console::Console, xs: &Vec<i32>) {
    let mut sum: i32 = 0i32;
    for mut n in xs.iter().copied() {
        sum = i32::wrapping_add(sum, n);
    }
    crate::std_core_console::println__Str_(console_, &format!("1. list of {} sums to {}", crate::std_core_list::size_platform_::<i32>(xs), sum));
    let mut letters: String = crate::std_core_string::Mut_Str(crate::lent::SalvoArray(vec![]));
    for mut c in String::from("salvo").chars() {
        crate::std_core_string::append_platform_(&mut letters, &format!("{}.", c));
    }
    crate::std_core_console::println__Str_(console_, &format!("1. string: {}", letters));
    let mut arr: crate::lent::SalvoArray<i32> = crate::lent::SalvoArray(vec![10i32, 20i32, 30i32]);
    let mut from_array: i32 = 0i32;
    for mut n in arr.iter().copied() {
        from_array = i32::wrapping_add(from_array, n);
    }
    crate::std_core_console::println__Str_(console_, &format!("1. array sums to {}", from_array));
}

#[derive(Clone, Debug, PartialEq)]
pub struct Countdown {
    pub at: i32,
}
crate::lent::lent_by_clone!([] Countdown);

impl crate::wire::__Wire_ for Countdown {
    fn __name_() -> String {
        "Countdown§main".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.at, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            at: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn countdown(mut from: i32) -> crate::Countdown {
    return crate::Countdown { at: from };
}

pub fn next__Countdown_(p: &mut crate::Countdown) -> crate::unions::Union2<i32, crate::std_core_iterator::Finished> {
    if (p.at <= 0i32) {
        return crate::unions::Union2::U2(crate::std_core_iterator::finished());
    };
    let mut now: i32 = p.at;
    p.at = i32::wrapping_sub(p.at, 1i32);
    return crate::unions::Union2::U1(crate::std_core_iterator::emitted::<i32>(now));
}

pub fn skip(p: &mut crate::Countdown) -> crate::unions::Union2<i32, crate::std_core_iterator::Finished> {
    if (p.at <= 1i32) {
        return crate::unions::Union2::U2(crate::std_core_iterator::finished());
    };
    let mut now: i32 = p.at;
    p.at = i32::wrapping_sub(p.at, 2i32);
    return crate::unions::Union2::U1(crate::std_core_iterator::emitted::<i32>(now));
}

pub fn take(console_: &crate::std_core_console::Console, p: &mut crate::Countdown, mut count: i32) {
    let mut seen: i32 = 0i32;
    loop {
        let mut __step__2_: crate::unions::Union2<i32, crate::std_core_iterator::Finished> = crate::next__Countdown_(&mut *p);
        if matches!(__step__2_, crate::unions::Union2::U1(_)) {
            let mut __emitted__3_ = match &__step__2_ { crate::unions::Union2::U1(__v_) => *__v_, _ => unreachable!() };
            let mut n: i32 = __emitted__3_;
            crate::std_core_console::println__Str_(console_, &format!("2. got {}", n));
            seen = i32::wrapping_add(seen, 1i32);
            if (seen == count) {
                break;
            };
        } else {
            break;
        };
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Halving {
    pub start: i32,
    pub at: i32,
}
crate::lent::lent_by_clone!([] Halving);

impl crate::wire::__Wire_ for Halving {
    fn __name_() -> String {
        "Halving§main".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.start, out);
        crate::wire::__Wire_::__enc_(&self.at, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            start: crate::wire::__Wire_::__dec_(r)?,
            at: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn halving(mut start: i32) -> crate::Halving {
    return crate::Halving { start: start, at: start };
}

pub fn next__Halving_(__p_: &mut crate::Halving) -> crate::unions::Union2<i32, crate::std_core_iterator::Finished> {
    if (__p_.at <= 0i32) {
        return crate::unions::Union2::U2(crate::std_core_iterator::finished());
    };
    let mut now: i32 = __p_.at;
    __p_.at = i32::wrapping_div(__p_.at, 2i32);
    return crate::unions::Union2::U1(crate::std_core_iterator::emitted::<i32>(now));
}

pub fn halving_from_ten() -> crate::Halving {
    return crate::halving(10i32);
}

#[derive(Clone, Debug, PartialEq)]
pub struct Bag {
    pub items: Vec<i32>,
}
crate::lent::lent_by_clone!([] Bag);

impl crate::wire::__Wire_ for Bag {
    fn __name_() -> String {
        "Bag§main".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.items, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            items: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BagIter<'s_> {
    pub bag: &'s_ crate::Bag,
    pub at: i32,
}
crate::lent::lent_by_clone!(['s_] BagIter<'s_>);

pub fn iter(bag: &crate::Bag) -> crate::BagIter<'_> {
    return crate::BagIter { bag: bag, at: 0i32 };
}

pub fn next__BagIter_(__p_: &mut crate::BagIter<'_>) -> crate::unions::Union2<i32, crate::std_core_iterator::Finished> {
    let mut e: Option<i32> = crate::std_core_list::get_platform_::<_, crate::seq::Stored>(&__p_.bag.items, __p_.at);
    if e.is_none() {
        return crate::unions::Union2::U2(crate::std_core_iterator::finished());
    };
    __p_.at = i32::wrapping_add(__p_.at, 1i32);
    let mut e__1_ = e.unwrap();
    return crate::unions::Union2::U1(crate::std_core_iterator::emitted::<i32>(e__1_));
}

#[derive(Clone, Debug, PartialEq)]
pub struct Fibs {
    pub count: i32,
    pub a: i32,
    pub b: i32,
    pub made: i32,
}
crate::lent::lent_by_clone!([] Fibs);

impl crate::wire::__Wire_ for Fibs {
    fn __name_() -> String {
        "Fibs§main".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.count, out);
        crate::wire::__Wire_::__enc_(&self.a, out);
        crate::wire::__Wire_::__enc_(&self.b, out);
        crate::wire::__Wire_::__enc_(&self.made, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            count: crate::wire::__Wire_::__dec_(r)?,
            a: crate::wire::__Wire_::__dec_(r)?,
            b: crate::wire::__Wire_::__dec_(r)?,
            made: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn fibs(mut count: i32) -> crate::Fibs {
    return crate::Fibs { count: count, a: 0i32, b: 1i32, made: 0i32 };
}

pub fn next__Fibs_(console_: &crate::std_core_console::Console, __p_: &mut crate::Fibs) -> crate::unions::Union2<i32, crate::std_core_iterator::Finished> {
    if (__p_.made >= __p_.count) {
        crate::std_core_console::println__Str_(console_, &String::from("3. finished"));
        return crate::unions::Union2::U2(crate::std_core_iterator::finished());
    };
    let mut now: i32 = __p_.a;
    let mut sum: i32 = i32::wrapping_add(__p_.a, __p_.b);
    __p_.a = __p_.b;
    __p_.b = sum;
    __p_.made = i32::wrapping_add(__p_.made, 1i32);
    return crate::unions::Union2::U1(crate::std_core_iterator::emitted::<i32>(now));
}

#[derive(Clone, Debug, PartialEq)]
pub struct Naturals {
    pub from: i32,
    pub at: i32,
}
crate::lent::lent_by_clone!([] Naturals);

impl crate::wire::__Wire_ for Naturals {
    fn __name_() -> String {
        "Naturals§main".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.from, out);
        crate::wire::__Wire_::__enc_(&self.at, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            from: crate::wire::__Wire_::__dec_(r)?,
            at: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn naturals(mut from: i32) -> crate::Naturals {
    return crate::Naturals { from: from, at: from };
}

pub fn next__Naturals_(__p_: &mut crate::Naturals) -> crate::unions::Union2<i32, crate::std_core_iterator::Finished> {
    let mut now: i32 = __p_.at;
    __p_.at = i32::wrapping_add(__p_.at, 1i32);
    return crate::unions::Union2::U1(crate::std_core_iterator::emitted::<i32>(now));
}

pub fn sum_of<'i_, It: crate::lent::Own + crate::lent::LentMut + 'i_>(mut it: crate::lent::Mut<'_, It>, next: &'i_ mut dyn FnMut(crate::lent::Mut<'_, It>) -> crate::unions::Union2<i32, crate::std_core_iterator::Finished>) -> i32 {
    let mut total: i32 = 0i32;
    loop {
        let mut __step__2_: crate::unions::Union2<i32, crate::std_core_iterator::Finished> = next(<It as crate::lent::LentMut>::reborrow(&mut it));
        if matches!(__step__2_, crate::unions::Union2::U1(_)) {
            let mut __emitted__3_ = match &__step__2_ { crate::unions::Union2::U1(__v_) => *__v_, _ => unreachable!() };
            let mut n: i32 = __emitted__3_;
            total = i32::wrapping_add(total, n);
        } else {
            break;
        };
    }
    return total;
}

pub fn total<'i_, 'c, C: crate::lent::Own + 'i_, It: crate::lent::Own + 'i_, __R0_>(mut c: crate::lent::Ref<'c, C>, iter: &'i_ mut dyn FnMut(crate::lent::Ref<'c, C>, &__R0_) -> It, next: &mut dyn FnMut(&mut It, &__R0_) -> crate::unions::Union2<i32, crate::std_core_iterator::Finished>, __r0_: &__R0_) -> i32 {
    let mut total: i32 = 0i32;
    let mut __pass__1_: It = iter(c, &*__r0_);
    loop {
        let mut __step__2_: crate::unions::Union2<i32, crate::std_core_iterator::Finished> = next(&mut __pass__1_, &*__r0_);
        if matches!(__step__2_, crate::unions::Union2::U1(_)) {
            let mut __emitted__3_ = match &__step__2_ { crate::unions::Union2::U1(__v_) => *__v_, _ => unreachable!() };
            let mut n: i32 = __emitted__3_;
            total = i32::wrapping_add(total, n);
        } else {
            break;
        };
    }
    return total;
}

pub fn first<'i_, It: crate::lent::Own + crate::lent::LentMut + 'i_>(mut it: crate::lent::Mut<'_, It>, next: &'i_ mut dyn FnMut(crate::lent::Mut<'_, It>) -> crate::unions::Union2<i32, crate::std_core_iterator::Finished>) -> i32 {
    loop {
        let mut __step__2_: crate::unions::Union2<i32, crate::std_core_iterator::Finished> = next(<It as crate::lent::LentMut>::reborrow(&mut it));
        if matches!(__step__2_, crate::unions::Union2::U1(_)) {
            let mut __emitted__3_ = match &__step__2_ { crate::unions::Union2::U1(__v_) => *__v_, _ => unreachable!() };
            let mut n: i32 = __emitted__3_;
            return n;
        } else {
            break;
        };
    }
    return i32::wrapping_neg(1i32);
}

pub fn main() {
    let mut __use__1_: crate::std_core_console::__Platform_StdConsole_ = crate::std_core_console::__Platform_StdConsole_::new();
    let __handle__2_ = crate::std_core_console::Console::shared(__use__1_);
    let mut xs: Vec<i32> = crate::std_core_list::List__T_TArray_::<i32>(1i32, crate::lent::SalvoArray(vec![2i32, 3i32, 4i32]));
    crate::describe_container(&__handle__2_, &xs);
    let mut p: crate::Countdown = crate::countdown(5i32);
    crate::take(&__handle__2_, &mut p, 2i32);
    { let __arg3__ = { let __part2__ = crate::sum_of::<crate::Countdown>(&mut p, &mut |__a0_: &mut crate::Countdown| crate::next__Countdown_(&mut *__a0_)); format!("2. rest sums to {}", __part2__) }; crate::std_core_console::println__Str_(&__handle__2_, &__arg3__) };
    let mut q: crate::Countdown = crate::countdown(6i32);
    loop {
        let mut __step__4_: crate::unions::Union2<i32, crate::std_core_iterator::Finished> = crate::skip(&mut q);
        if matches!(__step__4_, crate::unions::Union2::U1(_)) {
            let mut __emitted__5_ = match &__step__4_ { crate::unions::Union2::U1(__v_) => *__v_, _ => unreachable!() };
            let mut n: i32 = __emitted__5_;
            crate::std_core_console::println__Str_(&__handle__2_, &format!("2. skip {}", n));
        } else {
            break;
        };
    }
    let mut __pass__6_: crate::Halving = crate::halving(20i32);
    loop {
        let mut __step__7_: crate::unions::Union2<i32, crate::std_core_iterator::Finished> = crate::next__Halving_(&mut __pass__6_);
        if matches!(__step__7_, crate::unions::Union2::U1(_)) {
            let mut __emitted__8_ = match &__step__7_ { crate::unions::Union2::U1(__v_) => *__v_, _ => unreachable!() };
            let mut n: i32 = __emitted__8_;
            crate::std_core_console::println__Str_(&__handle__2_, &format!("2b. halving {}", n));
        } else {
            break;
        };
    }
    let mut hp: crate::Halving = crate::halving(20i32);
    { let __arg6__ = { let __part5__ = crate::sum_of::<crate::Halving>(&mut hp, &mut |__a0_: &mut crate::Halving| crate::next__Halving_(&mut *__a0_)); format!("2b. summed from a held iterator: {}", __part5__) }; crate::std_core_console::println__Str_(&__handle__2_, &__arg6__) };
    crate::std_core_console::println__Str_(&__handle__2_, &{ let __part7__ = crate::first::<crate::Halving>(&mut crate::halving_from_ten(), &mut |__a0_: &mut crate::Halving| crate::next__Halving_(&mut *__a0_)); format!("2b. first from a fn returning one: {}", __part7__) });
    let mut bag: crate::Bag = crate::Bag { items: crate::std_core_list::List__T_TArray_::<i32>(7i32, crate::lent::SalvoArray(vec![8i32])) };
    let mut __pass__9_: crate::BagIter<'_> = crate::iter(&bag);
    loop {
        let mut __step__10_: crate::unions::Union2<i32, crate::std_core_iterator::Finished> = crate::next__BagIter_(&mut __pass__9_);
        if matches!(__step__10_, crate::unions::Union2::U1(_)) {
            let mut __emitted__11_ = match &__step__10_ { crate::unions::Union2::U1(__v_) => *__v_, _ => unreachable!() };
            let mut n: i32 = __emitted__11_;
            crate::std_core_console::println__Str_(&__handle__2_, &format!("2c. bag {}", n));
        } else {
            break;
        };
    }
    crate::std_core_console::println__Str_(&__handle__2_, &format!("2c. total of a bag {}, of a list {}", crate::total::<crate::Bag, crate::BagIter<'_>, ()>(&bag, &mut |__a0_: &crate::Bag, __b_: &()| crate::iter(__a0_), &mut |__a0_: &mut crate::BagIter<'_>, __b_: &()| crate::next__BagIter_(&mut *__a0_), &()), crate::total::<Vec<i32>, crate::std_core_list::ListIter<'_, i32>, ()>(&xs, &mut |__a0_: &Vec<i32>, __b_: &()| crate::std_core_list::iter(__a0_), &mut |__a0_: &mut crate::std_core_list::ListIter<'_, i32>, __b_: &()| (match crate::std_core_list::next__ListIter_(&mut *__a0_) { crate::unions::Union2::U1(__v_) => crate::unions::Union2::U1(*__v_), crate::unions::Union2::U2(__v_) => crate::unions::Union2::U2(__v_) }), &())));
    let mut __pass__12_: crate::Fibs = crate::fibs(6i32);
    loop {
        let mut __step__13_: crate::unions::Union2<i32, crate::std_core_iterator::Finished> = crate::next__Fibs_(&__handle__2_, &mut __pass__12_);
        if matches!(__step__13_, crate::unions::Union2::U1(_)) {
            let mut __emitted__14_ = match &__step__13_ { crate::unions::Union2::U1(__v_) => *__v_, _ => unreachable!() };
            let mut n: i32 = __emitted__14_;
            crate::std_core_console::println__Str_(&__handle__2_, &format!("3. fib {}", n));
        } else {
            break;
        };
    }
    let mut __pass__15_: crate::Naturals = crate::naturals(10i32);
    loop {
        let mut __step__16_: crate::unions::Union2<i32, crate::std_core_iterator::Finished> = crate::next__Naturals_(&mut __pass__15_);
        if matches!(__step__16_, crate::unions::Union2::U1(_)) {
            let mut __emitted__17_ = match &__step__16_ { crate::unions::Union2::U1(__v_) => *__v_, _ => unreachable!() };
            let mut n: i32 = __emitted__17_;
            if (n > 12i32) {
                break;
            };
            crate::std_core_console::println__Str_(&__handle__2_, &format!("3. natural {}", n));
        } else {
            break;
        };
    }
    let mut doubled: Vec<i32> = crate::std_core_seq::map__List_Fn_::<i32, i32, ()>(&(), &xs, &mut |mut __leff0_, mut n| -> i32 {
        i32::wrapping_mul(n, 2i32)
    });
    let mut odd: Vec<i32> = crate::std_core_seq::filter__List_Fn_::<i32, ()>(&(), &xs, &mut |mut __leff0_, mut n| -> bool {
        (i32::wrapping_rem(n, 2i32) == 1i32)
    }).into_iter().copied().collect::<Vec<_>>();
    let mut total: i32 = crate::std_core_seq::reduce__List_A_Fn_::<i32, i32, ()>(&(), &xs, 0i32, &mut |mut __leff0_, mut acc, mut n| -> i32 {
        i32::wrapping_add(acc, n)
    });
    crate::std_core_console::println__Str_(&__handle__2_, &format!("5. list: {} doubled, {} odd, total {}", crate::std_core_list::size_platform_::<i32>(&doubled), crate::std_core_list::size_platform_::<i32>(&odd), total));
    let mut words: Vec<String> = crate::std_core_list::List__T_TArray_::<String>(String::from("ann"), crate::lent::SalvoArray(vec![String::from("bo"), String::from("carol")]));
    let mut lengths: Vec<i32> = crate::std_core_seq::map__It_Fn_::<crate::std_core_list::ListIter<'_, String>, &str, i32, ()>(&(), &mut crate::std_core_list::iter::<String>(&words), &mut |mut __leff0_, mut w| -> i32 {
        crate::std_core_string::size_platform_(w)
    }, &mut |mut __fx0_, mut __a0_| -> crate::unions::Union2<&str, crate::std_core_iterator::Finished> {
        (match crate::std_core_list::next__ListIter_(&mut *__a0_) { crate::unions::Union2::U1(__v_) => crate::unions::Union2::U1(String::as_str(__v_)), crate::unions::Union2::U2(__v_) => crate::unions::Union2::U2(__v_) })
    });
    { let __arg10__ = { let __part9__ = crate::std_core_seq::reduce__It_A_Fn_::<crate::std_core_list::ListIter<'_, i32>, i32, i32, ()>(&(), &mut crate::std_core_list::iter::<i32>(&lengths), 0i32, &mut |mut __leff0_, mut acc, mut n| -> i32 {
        i32::wrapping_add(acc, n)
    }, &mut |mut __fx0_, mut __a0_| -> crate::unions::Union2<i32, crate::std_core_iterator::Finished> {
        (match crate::std_core_list::next__ListIter_(&mut *__a0_) { crate::unions::Union2::U1(__v_) => crate::unions::Union2::U1(*__v_), crate::unions::Union2::U2(__v_) => crate::unions::Union2::U2(__v_) })
    }); format!("5. lengths: {}", __part9__) }; crate::std_core_console::println__Str_(&__handle__2_, &__arg10__) };
    let mut word: String = String::from("iteration");
    let mut vowels: Vec<char> = crate::std_core_seq::filter__It_Fn_::<crate::std_core_string::StrIter<'_>, char, ()>(&(), &mut crate::std_core_string::iter(&word), &mut |mut __leff0_, mut c| -> bool {
        ((c == 'i') || (c == 'o'))
    }, &mut |mut __fx0_, mut __a0_| -> crate::unions::Union2<char, crate::std_core_iterator::Finished> {
        crate::std_core_string::next(&mut *__a0_)
    });
    crate::std_core_console::println__Str_(&__handle__2_, &format!("5. vowels: {}", crate::std_core_list::size_platform_::<char>(&vowels)));
    { let __arg13__ = { let __part12__ = crate::std_core_seq::reduce__It_A_Fn_::<crate::Halving, i32, i32, ()>(&(), &mut crate::halving(20i32), 0i32, &mut |mut __leff0_, mut acc, mut n| -> i32 {
        i32::wrapping_add(acc, n)
    }, &mut |mut __fx0_, mut __a0_| -> crate::unions::Union2<i32, crate::std_core_iterator::Finished> {
        crate::next__Halving_(&mut *__a0_)
    }); format!("5. halving total {}", __part12__) }; crate::std_core_console::println__Str_(&__handle__2_, &__arg13__) };
    let mut collected: Vec<i32> = crate::std_core_seq::map_to::<Vec<i32>, crate::Countdown, i32, i32>(vec![], &mut crate::countdown(3i32), &mut |mut n| -> i32 {
        i32::wrapping_mul(n, 10i32)
    }, &mut |__a0_: &mut Vec<i32>, __a1_: i32| crate::std_core_list::add_platform_(&mut *__a0_, __a1_), &mut |__a0_: &mut crate::Countdown| crate::next__Countdown_(&mut *__a0_));
    crate::std_core_console::println__Str_(&__handle__2_, &format!("6. collected {}", crate::std_core_list::size_platform_::<i32>(&collected)));
    let mut evens: String = crate::std_core_string::Mut_Str(crate::lent::SalvoArray(vec![]));
    let mut __pass__18_: crate::std_core_range::RangeIter = crate::std_core_range::range__Int_Int_Int_(0i32, 10i32, 2i32);
    loop {
        let mut __step__19_: crate::unions::Union2<i32, crate::std_core_iterator::Finished> = crate::std_core_range::next(&mut __pass__18_);
        if matches!(__step__19_, crate::unions::Union2::U1(_)) {
            let mut __emitted__20_ = match &__step__19_ { crate::unions::Union2::U1(__v_) => *__v_, _ => unreachable!() };
            let mut i: i32 = __emitted__20_;
            crate::std_core_string::append_platform_(&mut evens, &format!("{} ", i));
        } else {
            break;
        };
    }
    crate::std_core_console::println__Str_(&__handle__2_, &format!("7. evens {}", evens));
}
