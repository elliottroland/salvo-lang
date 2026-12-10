use crate::std_core_iterator::Finished;
use crate::std_core_string::Mut_Str;
use crate::std_core_string::append_platform_;
use crate::std_core_iterator::emitted;
use crate::std_core_iterator::finished;
use crate::std_core_compare::mix_hash;


/// [platform-type] The host's `Map`.
pub use crate::platform_std_core_map::Map;
const _: fn() = || { fn __contract_<T: Send + 'static + crate::lent::LentMut + Clone + crate::lent::Own + std::fmt::Debug + PartialEq + Eq>() {} __contract_::<Map<i32, i32>>(); };

pub fn Map_platform_<'i_, K: crate::lent::Own + 'i_, V: crate::lent::Lent>(mut entries: crate::lent::SalvoArray<(K, V)>, hash: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>) -> i64, eq: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>, crate::lent::Ref<'_, K>) -> bool) -> crate::std_core_map::Map<K, V> {
    let mut hash = hash;
    let mut eq = eq;
    crate::platform_std_core_map::Map(entries, &mut hash, &mut eq)
}

pub fn Mut_Map_platform_<'i_, K: crate::lent::Own + 'i_, V: crate::lent::Lent>(mut entries: crate::lent::SalvoArray<(K, V)>, hash: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>) -> i64, eq: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>, crate::lent::Ref<'_, K>) -> bool) -> crate::std_core_map::Map<K, V> {
    let mut hash = hash;
    let mut eq = eq;
    crate::platform_std_core_map::Mut_Map(entries, &mut hash, &mut eq)
}

pub fn map_by_platform_<'i_, K: crate::lent::Own + 'i_, V: crate::lent::Lent, E: crate::lent::Own>(e_: &E, mut size: i32, init: &mut dyn FnMut(&E, i32) -> (K, V), hash: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>) -> i64, eq: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>, crate::lent::Ref<'_, K>) -> bool) -> crate::std_core_map::Map<K, V> {
    let mut hash = hash;
    let mut eq = eq;
    crate::platform_std_core_map::map_by(size, &mut |__x0_| init(e_, __x0_), &mut hash, &mut eq)
}

pub fn mut_map_by_platform_<'i_, K: crate::lent::Own + 'i_, V: crate::lent::Lent, E: crate::lent::Own>(e_: &E, mut size: i32, init: &mut dyn FnMut(&E, i32) -> (K, V), hash: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>) -> i64, eq: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>, crate::lent::Ref<'_, K>) -> bool) -> crate::std_core_map::Map<K, V> {
    let mut hash = hash;
    let mut eq = eq;
    crate::platform_std_core_map::mut_map_by(size, &mut |__x0_| init(e_, __x0_), &mut hash, &mut eq)
}

pub fn to_map_platform_<'i_, K: crate::lent::Own + 'i_, V: crate::lent::Own>(pairs: &Vec<(K, V)>, hash: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>) -> i64, eq: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>, crate::lent::Ref<'_, K>) -> bool) -> crate::std_core_map::Map<K, V> {
    let mut hash = hash;
    let mut eq = eq;
    crate::platform_std_core_map::to_map(pairs, &mut hash, &mut eq)
}

pub fn to_map<'i_, T: crate::lent::Own + 'i_, K: crate::lent::Own + 'i_, V: crate::lent::Own + 'i_, E: crate::lent::Own + 'i_>(e_: &E, items: &Vec<T>, entry: &'i_ mut dyn FnMut(&E, crate::lent::Ref<'_, T>) -> (K, V), hash: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>) -> i64, eq: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>, crate::lent::Ref<'_, K>) -> bool) -> crate::std_core_map::Map<K, V> {
    let mut map: crate::std_core_map::Map<K, V> = crate::std_core_map::Mut_Map_platform_::<K, V>(crate::lent::SalvoArray(vec![]), &mut *hash, &mut *eq);
    for mut x in items.iter() {
        let mut __destructured__1_: (K, V) = entry(e_, crate::lent::LentAt::lend(crate::lent::Peel::<'_, T>::peel(x)));
        let mut k: K = __destructured__1_.0;
        let mut v: V = __destructured__1_.1;
        crate::std_core_map::put_platform_::<K, V>(&mut map, k, v, &mut *hash, &mut *eq);
    }
    return map;
}

pub fn get_platform_<'i_, K: crate::lent::Own + 'i_, V: crate::lent::Own>(map: &crate::std_core_map::Map<K, V>, mut key: crate::lent::Ref<'_, K>, hash: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>) -> i64, eq: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>, crate::lent::Ref<'_, K>) -> bool) -> Option<usize> {
    crate::platform_std_core_map::get(map, key, hash, eq)
}

pub fn put_platform_<'i_, K: crate::lent::Own + 'i_, V: crate::lent::Own>(map: &mut crate::std_core_map::Map<K, V>, mut key: K, mut value: V, hash: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>) -> i64, eq: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>, crate::lent::Ref<'_, K>) -> bool) {
    let mut hash = hash;
    let mut eq = eq;
    crate::platform_std_core_map::put(map, key, value, &mut hash, &mut eq)
}

pub fn replace_platform_<'i_, K: crate::lent::Own + 'i_, V: crate::lent::Lent>(map: &mut crate::std_core_map::Map<K, V>, mut key: K, mut value: V, hash: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>) -> i64, eq: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>, crate::lent::Ref<'_, K>) -> bool) -> Option<V> {
    let mut hash = hash;
    let mut eq = eq;
    crate::platform_std_core_map::replace(map, key, value, &mut hash, &mut eq)
}

pub fn remove_platform_<'i_, K: crate::lent::Own + 'i_, V: crate::lent::Lent>(map: &mut crate::std_core_map::Map<K, V>, mut key: crate::lent::Ref<'_, K>, hash: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>) -> i64, eq: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>, crate::lent::Ref<'_, K>) -> bool) -> Option<V> {
    let mut hash = hash;
    let mut eq = eq;
    crate::platform_std_core_map::remove(map, key, &mut hash, &mut eq)
}

pub fn contains_key_platform_<'i_, K: crate::lent::Own + 'i_, V: crate::lent::Own>(map: &crate::std_core_map::Map<K, V>, mut key: crate::lent::Ref<'_, K>, hash: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>) -> i64, eq: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>, crate::lent::Ref<'_, K>) -> bool) -> bool {
    let mut hash = hash;
    let mut eq = eq;
    crate::platform_std_core_map::contains_key(map, key, &mut hash, &mut eq)
}

pub fn KeyOf_qualifies_<'i_, K: crate::lent::Own + 'i_, V: crate::lent::Own>(mut key: crate::lent::Ref<'_, K>, map: &crate::std_core_map::Map<K, V>, hash: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>) -> i64, eq: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>, crate::lent::Ref<'_, K>) -> bool) -> bool {
    return crate::std_core_map::contains_key_platform_::<K, V>(map, key, &mut *hash, &mut *eq);
}

pub fn get_present_platform_<'i_, K: crate::lent::Own + 'i_, V: crate::lent::Own>(map: &crate::std_core_map::Map<K, V>, mut key: crate::lent::Ref<'_, K>, hash: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>) -> i64, eq: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>, crate::lent::Ref<'_, K>) -> bool) -> usize {
    crate::platform_std_core_map::get_present(map, key, hash, eq)
}

pub fn get<'i_, K: crate::lent::Own + 'i_, V: crate::lent::Own>(map: &crate::std_core_map::Map<K, V>, mut key: crate::lent::Ref<'_, K>, hash: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>) -> i64, eq: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>, crate::lent::Ref<'_, K>) -> bool) -> usize {
    return crate::std_core_map::get_present_platform_(map, key, &mut *hash, &mut *eq);
}

pub fn size_platform_<K: crate::lent::Own, V: crate::lent::Lent>(map: &crate::std_core_map::Map<K, V>) -> i32 {
    crate::platform_std_core_map::size(map)
}

pub fn drain<K: crate::lent::Own, V: crate::lent::Lent, E: crate::lent::Own>(e_: &E, mut map: crate::std_core_map::Map<K, V>, each: &mut dyn FnMut(&E, V)) {
    crate::std_core_list::drain::<V, E>(e_, crate::std_core_map::into_values_platform_::<K, V>(map), &mut *each);
}

pub fn into_values_platform_<K: crate::lent::Own, V: crate::lent::Lent>(mut map: crate::std_core_map::Map<K, V>) -> Vec<V> {
    crate::platform_std_core_map::into_values(map)
}

pub fn to_str<'i_, K: crate::lent::Own + 'i_, V: crate::lent::Own + 'i_>(map: &crate::std_core_map::Map<K, V>, to_str: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>) -> String, to_str__1: &'i_ mut dyn FnMut(crate::lent::Ref<'_, V>) -> String, hash: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>) -> i64, eq: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>, crate::lent::Ref<'_, K>) -> bool) -> String {
    let mut out: String = crate::std_core_string::Mut_Str(crate::lent::SalvoArray(vec![String::from("{")]));
    let mut i: i32 = 0i32;
    let mut __pass__1_: crate::std_core_map::MapEntriesIter<'_, K, V> = crate::std_core_map::iter(map);
    loop {
        let mut __step__2_: crate::unions::Union2<crate::std_core_map::MapEntry<'_, K, V>, crate::std_core_iterator::Finished> = crate::std_core_map::next__MapEntriesIter_(&mut __pass__1_);
        if matches!(__step__2_, crate::unions::Union2::U1(_)) {
            let mut __emitted__3_ = match __step__2_ { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
            let mut __elem__4_: crate::std_core_map::MapEntry<'_, K, V> = __emitted__3_;
            let mut key: &K = __elem__4_.key;
            let mut value: &V = __elem__4_.value;
            if (i > 0i32) {
                crate::std_core_string::append_platform_(&mut out, &String::from(", "));
            };
            crate::std_core_string::append_platform_(&mut out, &to_str(crate::lent::LentAt::lend(crate::lent::Peel::<'_, K>::peel(key))));
            crate::std_core_string::append_platform_(&mut out, &String::from(": "));
            crate::std_core_string::append_platform_(&mut out, &to_str__1(crate::lent::LentAt::lend(crate::lent::Peel::<'_, V>::peel(value))));
            i = i32::wrapping_add(i, 1i32);
        } else {
            break;
        };
    }
    crate::std_core_string::append_platform_(&mut out, &String::from("}"));
    return out;
}

pub fn eq<'i_, K: crate::lent::Own + 'i_, V: crate::lent::Own + 'i_>(a: &crate::std_core_map::Map<K, V>, b: &crate::std_core_map::Map<K, V>, eq: &'i_ mut dyn FnMut(crate::lent::Ref<'_, V>, crate::lent::Ref<'_, V>) -> bool, hash: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>) -> i64, eq__1: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>, crate::lent::Ref<'_, K>) -> bool) -> bool {
    if (crate::std_core_map::size_platform_::<K, V>(a) != crate::std_core_map::size_platform_::<K, V>(b)) {
        return false;
    };
    let mut __pass__1_: crate::std_core_map::MapEntriesIter<'_, K, V> = crate::std_core_map::iter(a);
    loop {
        let mut __step__2_: crate::unions::Union2<crate::std_core_map::MapEntry<'_, K, V>, crate::std_core_iterator::Finished> = crate::std_core_map::next__MapEntriesIter_(&mut __pass__1_);
        if matches!(__step__2_, crate::unions::Union2::U1(_)) {
            let mut __emitted__3_ = match __step__2_ { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
            let mut __elem__4_: crate::std_core_map::MapEntry<'_, K, V> = __emitted__3_;
            let mut key: &K = __elem__4_.key;
            let mut value: &V = __elem__4_.value;
            let __h1__: Option<usize> = crate::std_core_map::get_platform_(b, crate::lent::LentAt::lend(crate::lent::Peel::<'_, K>::peel(key)), &mut *hash, &mut *eq__1);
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

pub fn hash<'i_, K: crate::lent::Own + 'i_, V: crate::lent::Own + 'i_>(value: &crate::std_core_map::Map<K, V>, hash: &'i_ mut dyn FnMut(crate::lent::Ref<'_, V>) -> i64, hash__1: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>) -> i64, eq: &'i_ mut dyn FnMut(crate::lent::Ref<'_, K>, crate::lent::Ref<'_, K>) -> bool) -> i64 {
    let mut h: i64 = 0i64;
    let mut __pass__1_: crate::std_core_map::MapEntriesIter<'_, K, V> = crate::std_core_map::iter(value);
    loop {
        let mut __step__2_: crate::unions::Union2<crate::std_core_map::MapEntry<'_, K, V>, crate::std_core_iterator::Finished> = crate::std_core_map::next__MapEntriesIter_(&mut __pass__1_);
        if matches!(__step__2_, crate::unions::Union2::U1(_)) {
            let mut __emitted__3_ = match __step__2_ { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
            let mut entry: crate::std_core_map::MapEntry<'_, K, V> = __emitted__3_;
            h = i64::wrapping_add(h, crate::std_core_compare::mix_hash(hash__1(crate::lent::LentAt::lend(crate::lent::Peel::<'_, K>::peel(entry.key))), hash(crate::lent::LentAt::lend(crate::lent::Peel::<'_, V>::peel(entry.value)))));
        } else {
            break;
        };
    }
    return h;
}

pub fn keys<K: crate::lent::Own, V: crate::lent::Lent>(map: &crate::std_core_map::Map<K, V>) -> crate::std_core_map::MapKeyIter<K> {
    return crate::std_core_map::MapKeyIter { items: crate::std_core_map::key_list_platform_::<K, V>(map), at: 0i32 };
}

pub fn key_list_platform_<K: crate::lent::Own, V: crate::lent::Lent>(map: &crate::std_core_map::Map<K, V>) -> Vec<K> {
    crate::platform_std_core_map::key_list(map)
}

#[derive(Clone, Debug, PartialEq)]
pub struct MapKeyIter<K> {
    pub items: Vec<K>,
    pub at: i32,
}
crate::lent::lent_by_clone!([K] MapKeyIter<K>);

impl<K: Clone + 'static + crate::wire::__Wire_> crate::wire::__Wire_ for MapKeyIter<K> {
    fn __name_() -> String {
        format!("MapKeyIter<{}>", [<K as crate::wire::__Wire_>::__name_()].join(","))
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.items, out);
        crate::wire::__Wire_::__enc_(&self.at, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            items: crate::wire::__Wire_::__dec_(r)?,
            at: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn next__MapKeyIter_<K: crate::lent::Own>(p: &mut crate::std_core_map::MapKeyIter<K>) -> crate::unions::Union2<K, crate::std_core_iterator::Finished> {
    let mut key: Option<K> = p.items.get((p.at) as i64 as usize).cloned();
    if key.is_none() {
        return crate::unions::Union2::U2(crate::std_core_iterator::finished());
    };
    p.at = i32::wrapping_add(p.at, 1i32);
    let mut key__1_ = key.unwrap();
    return crate::unions::Union2::U1(crate::std_core_iterator::emitted::<K>(key__1_));
}

pub fn slot_count_platform_<K: crate::lent::Own, V: crate::lent::Own>(map: &crate::std_core_map::Map<K, V>) -> i32 {
    crate::platform_std_core_map::slot_count(map)
}

pub fn key_at_platform_<K: crate::lent::Own, V: crate::lent::Own>(map: &crate::std_core_map::Map<K, V>, mut at: i32) -> Option<usize> {
    crate::platform_std_core_map::key_at(map, at)
}

pub fn value_at_platform_<K: crate::lent::Own, V: crate::lent::Own>(map: &crate::std_core_map::Map<K, V>, mut at: i32) -> usize {
    crate::platform_std_core_map::value_at(map, at)
}

#[derive(Clone, Debug, PartialEq)]
pub struct MapEntry<'s_, K, V> {
    pub key: &'s_ K,
    pub value: &'s_ V,
}
crate::lent::lent_by_clone!(['s_, K, V] MapEntry<'s_, K, V>);

pub fn iter<K: crate::lent::Own, V: crate::lent::Own>(map: &crate::std_core_map::Map<K, V>) -> crate::std_core_map::MapEntriesIter<'_, K, V> {
    return crate::std_core_map::MapEntriesIter { map: map, at: 0i32 };
}

#[derive(Clone, Debug, PartialEq)]
pub struct MapEntriesIter<'s_, K, V> {
    pub map: &'s_ crate::std_core_map::Map<K, V>,
    pub at: i32,
}
crate::lent::lent_by_clone!(['s_, K, V] MapEntriesIter<'s_, K, V>);

pub fn next__MapEntriesIter_<'a_, K: crate::lent::Own, V: crate::lent::Own>(p: &mut crate::std_core_map::MapEntriesIter<'a_, K, V>) -> crate::unions::Union2<crate::std_core_map::MapEntry<'a_, K, V>, crate::std_core_iterator::Finished> {
    loop {
        if !((p.at < crate::std_core_map::slot_count_platform_::<K, V>(p.map))) {
            break;
        };
        let mut here: i32 = p.at;
        p.at = i32::wrapping_add(p.at, 1i32);
        let __h1__: Option<usize> = crate::std_core_map::key_at_platform_(p.map, here);
        if !(__h1__.map(|__x_| &(*p.map.slot_key(__x_))).is_none()) {
            let __h2__: usize = crate::std_core_map::value_at_platform_(p.map, here);
            let __h3__ = __h1__.expect("salvo: value is absent");
            return crate::unions::Union2::U1(crate::std_core_iterator::emitted::<crate::std_core_map::MapEntry<'_, K, V>>(crate::std_core_map::MapEntry { key: &(*p.map.slot_key(__h3__)), value: &p.map[__h2__] }));
        };
    }
    return crate::unions::Union2::U2(crate::std_core_iterator::finished());
}

pub fn values<K: crate::lent::Own, V: crate::lent::Own>(map: &crate::std_core_map::Map<K, V>) -> crate::std_core_map::MapValuesIter<'_, K, V> {
    return crate::std_core_map::MapValuesIter { map: map, at: 0i32 };
}

#[derive(Clone, Debug, PartialEq)]
pub struct MapValuesIter<'s_, K, V> {
    pub map: &'s_ crate::std_core_map::Map<K, V>,
    pub at: i32,
}
crate::lent::lent_by_clone!(['s_, K, V] MapValuesIter<'s_, K, V>);

pub fn next__MapValuesIter_<'a_, K: crate::lent::Own, V: crate::lent::Own>(p: &mut crate::std_core_map::MapValuesIter<'a_, K, V>) -> crate::unions::Union2<&'a_ V, crate::std_core_iterator::Finished> {
    loop {
        if !((p.at < crate::std_core_map::slot_count_platform_::<K, V>(p.map))) {
            break;
        };
        let mut here: i32 = p.at;
        p.at = i32::wrapping_add(p.at, 1i32);
        if !(({ match crate::std_core_map::key_at_platform_(p.map, here) { Some(__l1__) => Some(&(*p.map.slot_key(__l1__))), None => None } }).is_none()) {
            let __h2__: usize = crate::std_core_map::value_at_platform_(p.map, here);
            return crate::unions::Union2::U1(crate::std_core_iterator::emitted::<&V>(&p.map[__h2__]));
        };
    }
    return crate::unions::Union2::U2(crate::std_core_iterator::finished());
}
