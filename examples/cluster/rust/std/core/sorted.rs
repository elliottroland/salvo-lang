use crate::std_core_map::MapEntry;
use crate::std_core_map::MapKeyIter;
use crate::std_core_set::SetIter;
use crate::std_core_string::Str_Mut_new;
use crate::std_core_string::Str_append_platform_;


/// [platform-type] The host's `SortedSet`.
pub use crate::platform_std_core_sorted::SortedSet;
const _: fn() = || { fn __contract_<T: Send + 'static + crate::lent::LentMut + Clone + crate::lent::Own + std::fmt::Debug + PartialEq + Eq>() {} __contract_::<SortedSet<i32>>(); };
const _: fn() = || { fn __each_(x: &SortedSet<i32>) -> impl Iterator<Item = i32> + '_ { crate::platform_std_core_sorted::each(x).map(|e| e.clone()) } let _ = __each_; };
const _: fn() = || { fn __each_ref_(x: &SortedSet<i32>) -> impl Iterator<Item = &i32> + '_ { crate::platform_std_core_sorted::each(x) } fn __each_mut_(x: &mut SortedSet<i32>) -> impl Iterator<Item = &mut i32> + '_ { crate::platform_std_core_sorted::each_mut(x) } fn __into_each_(x: SortedSet<i32>) -> impl Iterator<Item = i32> { crate::platform_std_core_sorted::into_each(x) } let _ = (__each_ref_, __each_mut_, __into_each_); };

pub fn SortedSet_new_platform_<'i_, T: crate::lent::Own + 'i_>(mut elems: crate::lent::SalvoArray<T>, cmp: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>, crate::lent::Ref<'_, T>) -> i32) -> crate::std_core_sorted::SortedSet<T> {
    let mut cmp = cmp;
    crate::platform_std_core_sorted::SortedSet_new(elems, &mut cmp)
}

pub fn SortedSet_Mut_new_platform_<'i_, T: crate::lent::Own + 'i_>(mut elems: crate::lent::SalvoArray<T>, cmp: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>, crate::lent::Ref<'_, T>) -> i32) -> crate::std_core_sorted::SortedSet<T> {
    let mut cmp = cmp;
    crate::platform_std_core_sorted::SortedSet_Mut_new(elems, &mut cmp)
}

pub fn add_platform_<'i_, T: crate::lent::Own + 'i_>(set: &mut crate::std_core_sorted::SortedSet<T>, mut elem: T, cmp: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>, crate::lent::Ref<'_, T>) -> i32) -> bool {
    let mut cmp = cmp;
    crate::platform_std_core_sorted::add(set, elem, &mut cmp)
}

pub fn SortedSet_remove<'i_, T: crate::lent::Own + 'i_>(set: &mut crate::std_core_sorted::SortedSet<T>, mut elem: crate::lent::Ref<'_, T>, cmp: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>, crate::lent::Ref<'_, T>) -> i32) -> bool {
    return crate::std_core_sorted::remove_elem_platform_::<T>(&mut *set, elem, &mut *cmp);
}

pub fn remove_elem_platform_<'i_, T: crate::lent::Own + 'i_>(set: &mut crate::std_core_sorted::SortedSet<T>, mut elem: crate::lent::Ref<'_, T>, cmp: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>, crate::lent::Ref<'_, T>) -> i32) -> bool {
    let mut cmp = cmp;
    crate::platform_std_core_sorted::remove_elem(set, elem, &mut cmp)
}

pub fn set_size_platform_<T: crate::lent::Own>(set: &crate::std_core_sorted::SortedSet<T>) -> i32 {
    crate::platform_std_core_sorted::set_size(set)
}

pub fn remove_key_platform_<'i_, K: crate::lent::Own + 'i_, V: crate::lent::Own>(map: &mut crate::std_core_sorted::SortedMap<K, V>, mut key: crate::lent::Ref<'_, K>, cmp: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>, crate::lent::Ref<'_, K>) -> i32) -> Option<V> {
    let mut cmp = cmp;
    crate::platform_std_core_sorted::remove_key(map, key, &mut cmp)
}

pub fn map_size_platform_<K: crate::lent::Own, V: crate::lent::Own>(map: &crate::std_core_sorted::SortedMap<K, V>) -> i32 {
    crate::platform_std_core_sorted::map_size(map)
}

pub fn contains_platform_<'i_, T: crate::lent::Own + 'i_>(set: &crate::std_core_sorted::SortedSet<T>, mut elem: crate::lent::Ref<'_, T>, cmp: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>, crate::lent::Ref<'_, T>) -> i32) -> bool {
    let mut cmp = cmp;
    crate::platform_std_core_sorted::contains(set, elem, &mut cmp)
}

pub fn SortedSet_size<T: crate::lent::Own>(set: &crate::std_core_sorted::SortedSet<T>) -> i32 {
    return crate::std_core_sorted::set_size_platform_::<T>(set);
}

pub fn SortedSet_min_platform_<T: crate::lent::Own>(set: &crate::std_core_sorted::SortedSet<T>) -> Option<T> {
    crate::platform_std_core_sorted::SortedSet_min(set)
}

pub fn SortedSet_max_platform_<T: crate::lent::Own>(set: &crate::std_core_sorted::SortedSet<T>) -> Option<T> {
    crate::platform_std_core_sorted::SortedSet_max(set)
}

pub fn to_list_platform_<T: crate::lent::Own>(set: &crate::std_core_sorted::SortedSet<T>) -> Vec<T> {
    crate::platform_std_core_sorted::to_list(set)
}

pub fn SortedSet_to_str<'i_, T: crate::lent::Own + 'i_>(set: &crate::std_core_sorted::SortedSet<T>, to_str: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>) -> String) -> String {
    let mut out: String = crate::std_core_string::Str_Mut_new(crate::lent::SalvoArray(vec![String::from("{")]));
    let mut i: i32 = 0i32;
    for mut x in crate::platform_std_core_sorted::each(set).map(|__x_| __x_.clone()) {
        if (i > 0i32) {
            crate::std_core_string::Str_append_platform_(&mut out, &String::from(", "));
        };
        crate::std_core_string::Str_append_platform_(&mut out, &to_str(crate::lent::LentAt::lend(&*&x)));
        i = i32::wrapping_add(i, 1i32);
    }
    crate::std_core_string::Str_append_platform_(&mut out, &String::from("}"));
    return out;
}

pub fn SortedSet_iter<T: crate::lent::Own>(set: &crate::std_core_sorted::SortedSet<T>) -> crate::std_core_set::SetIter<T> {
    return crate::std_core_set::SetIter { items: crate::std_core_sorted::to_list_platform_::<T>(set), at: 0i32 };
}

/// [platform-type] The host's `SortedMap`.
pub use crate::platform_std_core_sorted::SortedMap;
const _: fn() = || { fn __contract_<T: Send + 'static + crate::lent::LentMut + Clone + crate::lent::Own + std::fmt::Debug + PartialEq + Eq>() {} __contract_::<SortedMap<i32, i32>>(); };

pub fn SortedMap_new_platform_<'i_, K: crate::lent::Own + 'i_, V: crate::lent::Own>(mut entries: crate::lent::SalvoArray<(K, V)>, cmp: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>, crate::lent::Ref<'_, K>) -> i32) -> crate::std_core_sorted::SortedMap<K, V> {
    let mut cmp = cmp;
    crate::platform_std_core_sorted::SortedMap_new(entries, &mut cmp)
}

pub fn SortedMap_Mut_new_platform_<'i_, K: crate::lent::Own + 'i_, V: crate::lent::Own>(mut entries: crate::lent::SalvoArray<(K, V)>, cmp: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>, crate::lent::Ref<'_, K>) -> i32) -> crate::std_core_sorted::SortedMap<K, V> {
    let mut cmp = cmp;
    crate::platform_std_core_sorted::SortedMap_Mut_new(entries, &mut cmp)
}

pub fn get_platform_<'i_, K: crate::lent::Own + 'i_, V: crate::lent::Own>(map: &crate::std_core_sorted::SortedMap<K, V>, mut key: crate::lent::Ref<'_, K>, cmp: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>, crate::lent::Ref<'_, K>) -> i32) -> Option<usize> {
    crate::platform_std_core_sorted::get(map, key, cmp)
}

pub fn put_platform_<'i_, K: crate::lent::Own + 'i_, V: crate::lent::Own>(map: &mut crate::std_core_sorted::SortedMap<K, V>, mut key: K, mut value: V, cmp: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>, crate::lent::Ref<'_, K>) -> i32) {
    let mut cmp = cmp;
    crate::platform_std_core_sorted::put(map, key, value, &mut cmp)
}

pub fn SortedMap_remove<'i_, K: crate::lent::Own + 'i_, V: crate::lent::Own>(map: &mut crate::std_core_sorted::SortedMap<K, V>, mut key: crate::lent::Ref<'_, K>, cmp: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>, crate::lent::Ref<'_, K>) -> i32) -> Option<V> {
    return crate::std_core_sorted::remove_key_platform_::<K, V>(&mut *map, key, &mut *cmp);
}

pub fn contains_key_platform_<'i_, K: crate::lent::Own + 'i_, V: crate::lent::Own>(map: &crate::std_core_sorted::SortedMap<K, V>, mut key: crate::lent::Ref<'_, K>, cmp: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>, crate::lent::Ref<'_, K>) -> i32) -> bool {
    let mut cmp = cmp;
    crate::platform_std_core_sorted::contains_key(map, key, &mut cmp)
}

pub fn SortedMap_size<K: crate::lent::Own, V: crate::lent::Own>(map: &crate::std_core_sorted::SortedMap<K, V>) -> i32 {
    return crate::std_core_sorted::map_size_platform_::<K, V>(map);
}

pub fn SortedMap_first_key_platform_<K: crate::lent::Own, V: crate::lent::Own>(map: &crate::std_core_sorted::SortedMap<K, V>) -> Option<K> {
    crate::platform_std_core_sorted::SortedMap_first_key(map)
}

pub fn SortedMap_last_key_platform_<K: crate::lent::Own, V: crate::lent::Own>(map: &crate::std_core_sorted::SortedMap<K, V>) -> Option<K> {
    crate::platform_std_core_sorted::SortedMap_last_key(map)
}

pub fn keys<K: crate::lent::Own, V: crate::lent::Own>(map: &crate::std_core_sorted::SortedMap<K, V>) -> crate::std_core_map::MapKeyIter<K> {
    return crate::std_core_map::MapKeyIter { items: crate::std_core_sorted::key_list_platform_::<K, V>(map), at: 0i32 };
}

pub fn key_list_platform_<K: crate::lent::Own, V: crate::lent::Own>(map: &crate::std_core_sorted::SortedMap<K, V>) -> Vec<K> {
    crate::platform_std_core_sorted::key_list(map)
}

pub fn key_at_platform_<K: crate::lent::Own, V: crate::lent::Own>(map: &crate::std_core_sorted::SortedMap<K, V>, mut at: i32) -> usize {
    crate::platform_std_core_sorted::key_at(map, at)
}

pub fn value_at_platform_<K: crate::lent::Own, V: crate::lent::Own>(map: &crate::std_core_sorted::SortedMap<K, V>, mut at: i32) -> usize {
    crate::platform_std_core_sorted::value_at(map, at)
}

pub fn SortedMap_to_str<'i_, K: crate::lent::Own + 'i_, V: crate::lent::Own + 'i_>(map: &crate::std_core_sorted::SortedMap<K, V>, to_str: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>) -> String, to_str__1: &'i_ mut dyn FnMut(crate::lent::Ref<'_, V>) -> String, cmp: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>, crate::lent::Ref<'_, K>) -> i32) -> String {
    let mut out: String = crate::std_core_string::Str_Mut_new(crate::lent::SalvoArray(vec![String::from("{")]));
    let mut i: i32 = 0i32;
    let mut __pass__1_: crate::std_core_sorted::SortedMapEntriesIter<'_, K, V> = crate::std_core_sorted::SortedMap_iter(map);
    loop {
        let mut __step__2_: Option<crate::std_core_map::MapEntry<'_, K, V>> = crate::std_core_sorted::next(&mut __pass__1_);
        if __step__2_.is_some() {
            let mut __emitted__3_ = __step__2_.unwrap();
            let mut __elem__4_: crate::std_core_map::MapEntry<'_, K, V> = __emitted__3_;
            let mut key: &K = __elem__4_.key;
            let mut value: &V = __elem__4_.value;
            if (i > 0i32) {
                crate::std_core_string::Str_append_platform_(&mut out, &String::from(", "));
            };
            crate::std_core_string::Str_append_platform_(&mut out, &to_str(crate::lent::LentAt::lend(crate::lent::Peel::<'_, K>::peel(key))));
            crate::std_core_string::Str_append_platform_(&mut out, &String::from(": "));
            crate::std_core_string::Str_append_platform_(&mut out, &to_str__1(crate::lent::LentAt::lend(crate::lent::Peel::<'_, V>::peel(value))));
            i = i32::wrapping_add(i, 1i32);
        } else {
            break;
        };
    }
    crate::std_core_string::Str_append_platform_(&mut out, &String::from("}"));
    return out;
}

pub fn SortedSet_eq<'i_, T: crate::lent::Own + 'i_>(a: &crate::std_core_sorted::SortedSet<T>, b: &crate::std_core_sorted::SortedSet<T>, cmp: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>, crate::lent::Ref<'_, T>) -> i32) -> bool {
    if (crate::std_core_sorted::SortedSet_size::<T>(a) != crate::std_core_sorted::SortedSet_size::<T>(b)) {
        return false;
    };
    for mut x in crate::platform_std_core_sorted::each(a).map(|__x_| __x_.clone()) {
        if !(crate::std_core_sorted::contains_platform_::<T>(b, crate::lent::LentAt::lend(&*&x), &mut *cmp)) {
            return false;
        };
    }
    return true;
}

pub fn SortedMap_eq<'i_, K: crate::lent::Own + 'i_, V: crate::lent::Own + 'i_>(a: &crate::std_core_sorted::SortedMap<K, V>, b: &crate::std_core_sorted::SortedMap<K, V>, eq: &'i_ mut dyn FnMut(crate::lent::Ref<'_, V>, crate::lent::Ref<'_, V>) -> bool, cmp: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>, crate::lent::Ref<'_, K>) -> i32) -> bool {
    if (crate::std_core_sorted::SortedMap_size::<K, V>(a) != crate::std_core_sorted::SortedMap_size::<K, V>(b)) {
        return false;
    };
    let mut __pass__1_: crate::std_core_sorted::SortedMapEntriesIter<'_, K, V> = crate::std_core_sorted::SortedMap_iter(a);
    loop {
        let mut __step__2_: Option<crate::std_core_map::MapEntry<'_, K, V>> = crate::std_core_sorted::next(&mut __pass__1_);
        if __step__2_.is_some() {
            let mut __emitted__3_ = __step__2_.unwrap();
            let mut __elem__4_: crate::std_core_map::MapEntry<'_, K, V> = __emitted__3_;
            let mut key: &K = __elem__4_.key;
            let mut value: &V = __elem__4_.value;
            let __h1__: Option<usize> = crate::std_core_sorted::get_platform_(b, crate::lent::LentAt::lend(crate::lent::Peel::<'_, K>::peel(key)), &mut *cmp);
            if __h1__.map(|__x_| &b[__x_]).is_none() {
                return false;
            };
            let __h2__ = __h1__.expect("salvo: value is absent");
            if !(eq(crate::lent::LentAt::lend(crate::lent::Peel::<'_, V>::peel(value)), crate::lent::LentAt::lend(crate::lent::Peel::<'_, V>::peel(&b[__h2__])))) {
                return false;
            };
        } else {
            break;
        };
    }
    return true;
}

pub fn SortedMap_iter<K: crate::lent::Own, V: crate::lent::Own>(map: &crate::std_core_sorted::SortedMap<K, V>) -> crate::std_core_sorted::SortedMapEntriesIter<'_, K, V> {
    return crate::std_core_sorted::SortedMapEntriesIter { map: map, at: 0i32 };
}

#[derive(Clone, Debug, PartialEq)]
pub struct SortedMapEntriesIter<'s_, K, V> {
    pub map: &'s_ crate::std_core_sorted::SortedMap<K, V>,
    pub at: i32,
}
crate::lent::lent_by_clone!(['s_, K, V] SortedMapEntriesIter<'s_, K, V>);

pub fn next<'a_, K: crate::lent::Own, V: crate::lent::Own>(p: &mut crate::std_core_sorted::SortedMapEntriesIter<'a_, K, V>) -> Option<crate::std_core_map::MapEntry<'a_, K, V>> {
    if (p.at >= crate::std_core_sorted::map_size_platform_::<K, V>(p.map)) {
        return None;
    };
    let mut here: i32 = p.at;
    p.at = i32::wrapping_add(p.at, 1i32);
    return Some(crate::std_core_map::MapEntry { key: { let __l1__ = crate::std_core_sorted::key_at_platform_(p.map, here); &(*p.map.slot_key(__l1__)) }, value: { let __l2__ = crate::std_core_sorted::value_at_platform_(p.map, here); &p.map[__l2__] } });
}

pub fn NonEmpty_min<T: crate::lent::Own>(set: &crate::std_core_sorted::SortedSet<T>) -> T {
    return {
        let mut __pick1_: Option<T> = crate::std_core_sorted::SortedSet_min_platform_::<T>(set);
        if __pick1_.is_some() {
            let mut __kept1_ = __pick1_.unwrap();
            __kept1_
        } else {
            panic!("salvo: unreachable at std.core.sorted:456:34")
        }
    };
}

pub fn NonEmpty_max<T: crate::lent::Own>(set: &crate::std_core_sorted::SortedSet<T>) -> T {
    return {
        let mut __pick2_: Option<T> = crate::std_core_sorted::SortedSet_max_platform_::<T>(set);
        if __pick2_.is_some() {
            let mut __kept2_ = __pick2_.unwrap();
            __kept2_
        } else {
            panic!("salvo: unreachable at std.core.sorted:461:34")
        }
    };
}

pub fn NonEmpty_first_key<K: crate::lent::Own, V: crate::lent::Own>(map: &crate::std_core_sorted::SortedMap<K, V>) -> K {
    return {
        let mut __pick3_: Option<K> = crate::std_core_sorted::SortedMap_first_key_platform_::<K, V>(map);
        if __pick3_.is_some() {
            let mut __kept3_ = __pick3_.unwrap();
            __kept3_
        } else {
            panic!("salvo: unreachable at std.core.sorted:466:40")
        }
    };
}

pub fn NonEmpty_last_key<K: crate::lent::Own, V: crate::lent::Own>(map: &crate::std_core_sorted::SortedMap<K, V>) -> K {
    return {
        let mut __pick4_: Option<K> = crate::std_core_sorted::SortedMap_last_key_platform_::<K, V>(map);
        if __pick4_.is_some() {
            let mut __kept4_ = __pick4_.unwrap();
            __kept4_
        } else {
            panic!("salvo: unreachable at std.core.sorted:471:39")
        }
    };
}
