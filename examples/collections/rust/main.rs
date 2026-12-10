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
#[path = "std/core/map.rs"]
pub mod std_core_map;
#[path = "std/core/nonempty.rs"]
pub mod std_core_nonempty;
#[path = "std/core/set.rs"]
pub mod std_core_set;
#[path = "std/core/sorted.rs"]
pub mod std_core_sorted;
#[path = "std/core/string.rs"]
pub mod std_core_string;
#[path = "platform/std/core/console.rs"]
pub mod platform_std_core_console;
#[path = "platform/std/core/list.rs"]
pub mod platform_std_core_list;
#[path = "platform/std/core/map.rs"]
pub mod platform_std_core_map;
#[path = "platform/std/core/set.rs"]
pub mod platform_std_core_set;
#[path = "platform/std/core/sorted.rs"]
pub mod platform_std_core_sorted;
#[path = "platform/std/core/string.rs"]
pub mod platform_std_core_string;

use crate::std_core_iterator::Finished;
use crate::std_core_list::List__T_TArray_;
use crate::std_core_map::Map;
use crate::std_core_map::MapEntriesIter;
use crate::std_core_map::MapEntry;
use crate::std_core_map::Map_platform_;
use crate::std_core_map::Mut_Map_platform_;
use crate::std_core_set::Mut_Set_platform_;
use crate::std_core_sorted::Mut_SortedSet_platform_;
use crate::std_core_set::Set;
use crate::std_core_set::SetIter;
use crate::std_core_set::Set_platform_;
use crate::std_core_sorted::SortedSet;
use crate::std_core_list::add_sorted;
use crate::std_core_list::binary_search;
use crate::std_core_list::first__NonEmptyList_;
use crate::std_core_map::get_platform_;
use crate::std_core_list::list_by;
use crate::std_core_sorted::min_platform_;
use crate::std_core_compare::mix_hash;
use crate::std_core_list::mut_sort;
use crate::std_core_set::next;
use crate::std_core_map::next__MapEntriesIter_;
use crate::std_core_console::println__Str_;
use crate::std_core_map::put_platform_;
use crate::std_core_list::sort;
use crate::std_core_set::to_list_platform_;
use crate::std_core_map::to_map;
use crate::std_core_set::to_set_platform_;
use crate::std_core_sorted::to_str__SortedSet_;


#[derive(Clone, Debug, PartialEq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
crate::lent::lent_by_clone!([] Point);

impl crate::wire::__Wire_ for Point {
    fn __name_() -> String {
        "Point§main".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.x, out);
        crate::wire::__Wire_::__enc_(&self.y, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            x: crate::wire::__Wire_::__dec_(r)?,
            y: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    pub text: String,
}
crate::lent::lent_by_clone!([] Note);

impl crate::wire::__Wire_ for Note {
    fn __name_() -> String {
        "Note§main".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.text, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            text: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn by_len(a: &str, b: &str) -> i32 {
    return (Ord::cmp(&(crate::std_core_string::size_platform_(a)), &(crate::std_core_string::size_platform_(b))) as i32);
}

pub fn count_unique(xs: &Vec<i32>) -> i32 {
    return crate::std_core_list::size_platform_::<i32>(xs);
}

pub fn main() {
    let mut __use__1_: crate::std_core_console::__Platform_StdConsole_ = crate::std_core_console::__Platform_StdConsole_::new();
    let __handle__2_ = crate::std_core_console::Console::shared(__use__1_);
    let mut primes: Vec<i32> = crate::std_core_list::List__T_TArray_::<i32>(2i32, crate::lent::SalvoArray(vec![3i32, 5i32, 7i32]));
    let mut vowels: crate::std_core_set::Set<String> = crate::std_core_set::Set_platform_::<String>(crate::lent::SalvoArray(vec![String::from("a"), String::from("e"), String::from("i"), String::from("o"), String::from("u")]), &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..]));
    let mut ages: crate::std_core_map::Map<String, i32> = crate::std_core_map::Map_platform_::<String, i32>(crate::lent::SalvoArray(vec![(String::from("ada"), 36i32), (String::from("grace"), 45i32)]), &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..]));
    crate::std_core_console::println__Str_(&__handle__2_, &format!("1. list {}", crate::std_core_list::to_str::<i32>(&primes, &mut |__a0_: i32| format!("{}", __a0_))));
    crate::std_core_console::println__Str_(&__handle__2_, &format!("1. set {} of {}", crate::std_core_set::to_str::<String>(&vowels, &mut |__a0_: &str| format!("{}", __a0_)), crate::std_core_set::size_platform_::<String>(&vowels)));
    crate::std_core_console::println__Str_(&__handle__2_, &format!("1. map {}", crate::std_core_map::to_str::<String, i32>(&ages, &mut |__a0_: &str| format!("{}", __a0_), &mut |__a0_: i32| format!("{}", __a0_), &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..]))));
    let mut note: crate::Note = crate::Note { text: String::from("still a struct literal") };
    crate::std_core_console::println__Str_(&__handle__2_, &format!("1. struct {}", note.text));
    let mut seen: crate::std_core_set::Set<String> = crate::std_core_set::Mut_Set_platform_::<String>(crate::lent::SalvoArray(vec![]), &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..]));
    crate::std_core_set::add_platform_::<String>(&mut seen, String::from("first"), &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..]));
    crate::std_core_console::println__Str_(&__handle__2_, &format!("1. empty then filled {}", crate::std_core_set::to_str::<String>(&seen, &mut |__a0_: &str| format!("{}", __a0_))));
    let mut tally: crate::std_core_map::Map<String, i32> = crate::std_core_map::Mut_Map_platform_::<String, i32>(crate::lent::SalvoArray(vec![(String::from("pear"), 1i32), (String::from("apple"), 2i32)]), &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..]));
    crate::std_core_map::put_platform_::<String, i32>(&mut tally, String::from("fig"), 3i32, &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..]));
    crate::std_core_map::put_platform_::<String, i32>(&mut tally, String::from("pear"), 99i32, &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..]));
    crate::std_core_console::println__Str_(&__handle__2_, &format!("2. insertion order kept {}", crate::std_core_map::to_str::<String, i32>(&tally, &mut |__a0_: &str| format!("{}", __a0_), &mut |__a0_: i32| format!("{}", __a0_), &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..]))));
    let mut ranked: crate::std_core_sorted::SortedSet<String> = crate::std_core_sorted::Mut_SortedSet_platform_::<String>(crate::lent::SalvoArray(vec![String::from("pear"), String::from("apple"), String::from("fig")]), &mut |__a0_: &str, __a1_: &str| (Ord::cmp(&__a0_[..], &__a1_[..]) as i32));
    crate::std_core_console::println__Str_(&__handle__2_, &format!("2. key order {}", crate::std_core_sorted::to_str__SortedSet_::<String>(&ranked, &mut |__a0_: &str| format!("{}", __a0_))));
    let mut smallest: Option<String> = crate::std_core_sorted::min_platform_::<String>(&ranked);
    if smallest.is_some() {
        let mut smallest__3_ = smallest.as_ref().unwrap();
        crate::std_core_console::println__Str_(&__handle__2_, &format!("2. min is cheap here {}", smallest__3_));
    };
    let mut corners: crate::std_core_set::Set<crate::Point> = crate::std_core_set::Mut_Set_platform_::<crate::Point>(crate::lent::SalvoArray(vec![]), &mut |__a0_: &crate::Point| crate::hash(__a0_), &mut |__a0_: &crate::Point, __a1_: &crate::Point| crate::eq__Point_Point_(__a0_, __a1_));
    crate::std_core_set::add_platform_::<crate::Point>(&mut corners, crate::Point { x: 0i32, y: 0i32 }, &mut |__a0_: &crate::Point| crate::hash(__a0_), &mut |__a0_: &crate::Point, __a1_: &crate::Point| crate::eq__Point_Point_(__a0_, __a1_));
    let mut again: bool = crate::std_core_set::add_platform_::<crate::Point>(&mut corners, crate::Point { x: 0i32, y: 0i32 }, &mut |__a0_: &crate::Point| crate::hash(__a0_), &mut |__a0_: &crate::Point, __a1_: &crate::Point| crate::eq__Point_Point_(__a0_, __a1_));
    crate::std_core_console::println__Str_(&__handle__2_, &format!("3. struct key: size {}, second add {}", crate::std_core_set::size_platform_::<crate::Point>(&corners), again));
    let mut labels: crate::std_core_map::Map<crate::Point, String> = crate::std_core_map::Mut_Map_platform_::<crate::Point, String>(crate::lent::SalvoArray(vec![]), &mut |__a0_: &crate::Point| crate::hash(__a0_), &mut |__a0_: &crate::Point, __a1_: &crate::Point| crate::eq__Point_Point_(__a0_, __a1_));
    crate::std_core_map::put_platform_::<crate::Point, String>(&mut labels, crate::Point { x: 1i32, y: 1i32 }, String::from("diagonal"), &mut |__a0_: &crate::Point| crate::hash(__a0_), &mut |__a0_: &crate::Point, __a1_: &crate::Point| crate::eq__Point_Point_(__a0_, __a1_));
    let mut __tmp1__ = crate::Point { x: 1i32, y: 1i32 };
    let mut found: Option<&str> = { match crate::std_core_map::get_platform_(&labels, &__tmp1__, &mut |__a0_: &crate::Point| crate::hash(__a0_), &mut |__a0_: &crate::Point, __a1_: &crate::Point| crate::eq__Point_Point_(__a0_, __a1_)) { Some(__l2__) => Some(&labels[__l2__]), None => None } };
    if found.is_some() {
        let mut found__4_ = found.unwrap();
        crate::std_core_console::println__Str_(&__handle__2_, &format!("3. looked up by value {}", found__4_));
    };
    let mut a: crate::Point = crate::Point { x: 1i32, y: 2i32 };
    let mut b: crate::Point = crate::Point { x: 1i32, y: 2i32 };
    let mut c: crate::Point = crate::Point { x: 1i32, y: 9i32 };
    let mut same: bool = crate::eq__Point_Point_(&a, &b);
    let mut before: bool = (crate::cmp(&a, &c) < 0i32);
    crate::std_core_console::println__Str_(&__handle__2_, &format!("4. equal {}, ordered {}", same, before));
    let mut n1: crate::Note = crate::Note { text: String::from("same") };
    let mut n2: crate::Note = crate::Note { text: String::from("same") };
    let mut notes_equal: bool = crate::eq__Note_Note_(&n1, &n2);
    crate::std_core_console::println__Str_(&__handle__2_, &format!("4. plain struct equality {}", notes_equal));
    let mut squares: Vec<i32> = crate::std_core_list::list_by::<i32, ()>(&(), 4i32, &mut |mut __leff0_, mut i| -> i32 {
        i32::wrapping_mul(i, i)
    });
    crate::std_core_console::println__Str_(&__handle__2_, &format!("5. generated {}", crate::std_core_list::to_str::<i32>(&squares, &mut |__a0_: i32| format!("{}", __a0_))));
    let mut deduped: crate::std_core_set::Set<i32> = crate::std_core_set::to_set_platform_::<i32>(&primes, &mut |__a0_: i32| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i32, __a1_: i32| ((__a0_) == (__a1_)));
    crate::std_core_console::println__Str_(&__handle__2_, &format!("5. to_set {}", crate::std_core_set::to_str::<i32>(&deduped, &mut |__a0_: i32| format!("{}", __a0_))));
    let mut words: Vec<String> = crate::std_core_list::List__T_TArray_::<String>(String::from("alpha"), crate::lent::SalvoArray(vec![String::from("be")]));
    let mut lengths: crate::std_core_map::Map<String, i32> = crate::std_core_map::to_map::<String, String, i32, ()>(&(), &words, &mut |mut __leff0_, mut w| -> (String, i32) {
        {
            let mut __part__5_: i32 = crate::std_core_string::size_platform_(w);
            (w.to_string(), __part__5_)
        }
    }, &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..]));
    crate::std_core_console::println__Str_(&__handle__2_, &format!("5. to_map with a rule {}", crate::std_core_map::to_str::<String, i32>(&lengths, &mut |__a0_: &str| format!("{}", __a0_), &mut |__a0_: i32| format!("{}", __a0_), &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..]))));
    let mut filled: Vec<String> = crate::std_core_list::List__T_TArray_::<String>(String::from("ada"), crate::lent::SalvoArray(vec![String::from("grace")]));
    crate::std_core_console::println__Str_(&__handle__2_, &format!("6. first is {}, no optional", { let __l3__ = crate::std_core_list::first__NonEmptyList_::<_, crate::seq::Owned>(&filled); &filled[__l3__] }));
    let mut growing: Vec<i32> = vec![];
    crate::std_core_list::add_platform_::<i32>(&mut growing, 7i32);
    crate::std_core_console::println__Str_(&__handle__2_, &format!("6. after add, first is {}", crate::std_core_list::first__NonEmptyList_::<_, crate::seq::Stored>(&growing)));
    let mut ordered: Vec<i32> = crate::std_core_list::sort::<i32>(&crate::std_core_list::List__T_TArray_::<i32>(40i32, crate::lent::SalvoArray(vec![10i32, 30i32, 20i32])), &mut |__a0_: i32, __a1_: i32| (Ord::cmp(&(__a0_), &(__a1_)) as i32));
    crate::std_core_console::println__Str_(&__handle__2_, &format!("6. sorted {}", crate::std_core_list::to_str::<i32>(&ordered, &mut |__a0_: i32| format!("{}", __a0_))));
    let mut __subject__6_: Option<i32> = crate::std_core_list::binary_search::<i32>(&ordered, 30i32, &mut |__a0_: i32, __a1_: i32| (Ord::cmp(&(__a0_), &(__a1_)) as i32));
    if __subject__6_.is_some() {
        let mut at = __subject__6_.unwrap();
        crate::std_core_console::println__Str_(&__handle__2_, &format!("6. found 30 at {}", at));
    };
    let mut live: Vec<i32> = crate::std_core_list::mut_sort::<i32>(&crate::std_core_list::List__T_TArray_::<i32>(10i32, crate::lent::SalvoArray(vec![30i32])), &mut |__a0_: i32, __a1_: i32| (Ord::cmp(&(__a0_), &(__a1_)) as i32));
    crate::std_core_list::add_sorted::<i32>(&mut live, 20i32, &mut |__a0_: i32, __a1_: i32| (Ord::cmp(&(__a0_), &(__a1_)) as i32));
    crate::std_core_list::add_sorted::<i32>(&mut live, 5i32, &mut |__a0_: i32, __a1_: i32| (Ord::cmp(&(__a0_), &(__a1_)) as i32));
    crate::std_core_console::println__Str_(&__handle__2_, &format!("6. still sorted {}", crate::std_core_list::to_str::<i32>(&live, &mut |__a0_: i32| format!("{}", __a0_))));
    let mut bylen: Vec<String> = crate::std_core_list::sort::<String>(&crate::std_core_list::List__T_TArray_::<String>(String::from("alpha"), crate::lent::SalvoArray(vec![String::from("be"), String::from("z")])), &mut |__a0_: &str, __a1_: &str| crate::by_len(__a0_, __a1_));
    crate::std_core_console::println__Str_(&__handle__2_, &format!("6. by length {}", crate::std_core_list::to_str::<String>(&bylen, &mut |__a0_: &str| format!("{}", __a0_))));
    let mut __subject__7_: Option<i32> = crate::std_core_list::binary_search::<String>(&bylen, &String::from("hi"), &mut |__a0_: &str, __a1_: &str| crate::by_len(__a0_, __a1_));
    if __subject__7_.is_some() {
        let mut at_len = __subject__7_.unwrap();
        crate::std_core_console::println__Str_(&__handle__2_, &format!("6. a two-letter word at {}", at_len));
    };
    let mut unique: Vec<i32> = crate::std_core_set::to_list_platform_::<i32>(&deduped);
    crate::std_core_console::println__Str_(&__handle__2_, &format!("6. distinct {} of {}", crate::std_core_list::to_str::<i32>(&unique, &mut |__a0_: i32| format!("{}", __a0_)), crate::count_unique(&unique)));
    let mut __pass__8_: crate::std_core_set::SetIter<String> = crate::std_core_set::iter::<String>(&vowels);
    loop {
        let mut __step__9_: crate::unions::Union2<String, crate::std_core_iterator::Finished> = crate::std_core_set::next(&mut __pass__8_);
        if matches!(__step__9_, crate::unions::Union2::U1(_)) {
            let mut __emitted__10_ = match __step__9_ { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
            let mut v: String = __emitted__10_;
            __handle__2_.print(&v);
        } else {
            break;
        };
    }
    crate::std_core_console::println__Str_(&__handle__2_, &String::from(""));
    let mut __pass__11_: crate::std_core_map::MapEntriesIter<'_, String, i32> = crate::std_core_map::iter(&ages);
    loop {
        let mut __step__12_: crate::unions::Union2<crate::std_core_map::MapEntry<'_, String, i32>, crate::std_core_iterator::Finished> = crate::std_core_map::next__MapEntriesIter_(&mut __pass__11_);
        if matches!(__step__12_, crate::unions::Union2::U1(_)) {
            let mut __emitted__13_ = match __step__12_ { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
            let mut __elem__14_: crate::std_core_map::MapEntry<'_, String, i32> = __emitted__13_;
            let mut name: &str = __elem__14_.key;
            let mut age: i32 = *__elem__14_.value;
            crate::std_core_console::println__Str_(&__handle__2_, &format!("7. {} is {}", name, age));
        } else {
            break;
        };
    }
}

pub fn cmp(a: &crate::Point, b: &crate::Point) -> i32 {
    let mut c: i32 = (Ord::cmp(&(a.x), &(b.x)) as i32);
    if (c != 0i32) {
        return c;
    };
    let mut c__1_: i32 = (Ord::cmp(&(a.y), &(b.y)) as i32);
    if (c__1_ != 0i32) {
        return c__1_;
    };
    return 0i32;
}

pub fn hash(value: &crate::Point) -> i64 {
    let mut h: i64 = 17i64;
    h = crate::std_core_compare::mix_hash(h, { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(value.x), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) });
    h = crate::std_core_compare::mix_hash(h, { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(value.y), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) });
    return h;
}

pub fn eq__Point_Point_(a: &crate::Point, b: &crate::Point) -> bool {
    if !(((a.x) == (b.x))) {
        return false;
    };
    if !(((a.y) == (b.y))) {
        return false;
    };
    return true;
}

pub fn eq__Note_Note_(a: &crate::Note, b: &crate::Note) -> bool {
    if !((&a.text[..] == &b.text[..])) {
        return false;
    };
    return true;
}
