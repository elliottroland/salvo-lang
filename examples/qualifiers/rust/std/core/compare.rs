
pub fn hash__List_<'i_, T: crate::lent::Own + 'i_>(value: &Vec<T>, hash: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>) -> i64) -> i64 {
    let mut h: i64 = 7i64;
    for mut x in value.iter() {
        h = crate::std_core_compare::mix_hash(h, hash(crate::lent::LentAt::lend(crate::lent::Peel::<'_, T>::peel(x))));
    }
    return h;
}

pub fn hash__TOpt_<'i_, T: crate::lent::Own + 'i_>(mut value: Option<crate::lent::Ref<'_, T>>, hash: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>) -> i64) -> i64 {
    if value.is_none() {
        return 0i64;
    };
    let mut value__1_ = value.unwrap();
    return hash(value__1_);
}

pub fn hash__TupleAB_<'i_, A: crate::lent::Own + 'i_, B: crate::lent::Own + 'i_>(value: &(A, B), hash: &'i_ mut dyn FnMut(crate::lent::Ref<'_, A>) -> i64, hash__1: &'i_ mut dyn FnMut(crate::lent::Ref<'_, B>) -> i64) -> i64 {
    return crate::std_core_compare::mix_hash(crate::std_core_compare::mix_hash(7i64, hash(crate::lent::LentAt::lend(&*&value.0))), hash__1(crate::lent::LentAt::lend(&*&value.1)));
}

pub fn hash__TupleABC_<'i_, A: crate::lent::Own + 'i_, B: crate::lent::Own + 'i_, C: crate::lent::Own + 'i_>(value: &(A, B, C), hash: &'i_ mut dyn FnMut(crate::lent::Ref<'_, A>) -> i64, hash__1: &'i_ mut dyn FnMut(crate::lent::Ref<'_, B>) -> i64, hash__2: &'i_ mut dyn FnMut(crate::lent::Ref<'_, C>) -> i64) -> i64 {
    return crate::std_core_compare::mix_hash(crate::std_core_compare::mix_hash(crate::std_core_compare::mix_hash(7i64, hash(crate::lent::LentAt::lend(&*&value.0))), hash__1(crate::lent::LentAt::lend(&*&value.1))), hash__2(crate::lent::LentAt::lend(&*&value.2)));
}

pub fn hash__TupleABCD_<'i_, A: crate::lent::Own + 'i_, B: crate::lent::Own + 'i_, C: crate::lent::Own + 'i_, D: crate::lent::Own + 'i_>(value: &(A, B, C, D), hash: &'i_ mut dyn FnMut(crate::lent::Ref<'_, A>) -> i64, hash__1: &'i_ mut dyn FnMut(crate::lent::Ref<'_, B>) -> i64, hash__2: &'i_ mut dyn FnMut(crate::lent::Ref<'_, C>) -> i64, hash__3: &'i_ mut dyn FnMut(crate::lent::Ref<'_, D>) -> i64) -> i64 {
    let mut h: i64 = 7i64;
    h = crate::std_core_compare::mix_hash(h, hash(crate::lent::LentAt::lend(&*&value.0)));
    h = crate::std_core_compare::mix_hash(h, hash__1(crate::lent::LentAt::lend(&*&value.1)));
    h = crate::std_core_compare::mix_hash(h, hash__2(crate::lent::LentAt::lend(&*&value.2)));
    h = crate::std_core_compare::mix_hash(h, hash__3(crate::lent::LentAt::lend(&*&value.3)));
    return h;
}

pub fn hash__TupleABCDE_<'i_, A: crate::lent::Own + 'i_, B: crate::lent::Own + 'i_, C: crate::lent::Own + 'i_, D: crate::lent::Own + 'i_, E: crate::lent::Own + 'i_>(value: &(A, B, C, D, E), hash: &'i_ mut dyn FnMut(crate::lent::Ref<'_, A>) -> i64, hash__1: &'i_ mut dyn FnMut(crate::lent::Ref<'_, B>) -> i64, hash__2: &'i_ mut dyn FnMut(crate::lent::Ref<'_, C>) -> i64, hash__3: &'i_ mut dyn FnMut(crate::lent::Ref<'_, D>) -> i64, hash__4: &'i_ mut dyn FnMut(crate::lent::Ref<'_, E>) -> i64) -> i64 {
    let mut h: i64 = 7i64;
    h = crate::std_core_compare::mix_hash(h, hash(crate::lent::LentAt::lend(&*&value.0)));
    h = crate::std_core_compare::mix_hash(h, hash__1(crate::lent::LentAt::lend(&*&value.1)));
    h = crate::std_core_compare::mix_hash(h, hash__2(crate::lent::LentAt::lend(&*&value.2)));
    h = crate::std_core_compare::mix_hash(h, hash__3(crate::lent::LentAt::lend(&*&value.3)));
    h = crate::std_core_compare::mix_hash(h, hash__4(crate::lent::LentAt::lend(&*&value.4)));
    return h;
}

pub fn hash__TupleABCDEF_<'i_, A: crate::lent::Own + 'i_, B: crate::lent::Own + 'i_, C: crate::lent::Own + 'i_, D: crate::lent::Own + 'i_, E: crate::lent::Own + 'i_, F: crate::lent::Own + 'i_>(value: &(A, B, C, D, E, F), hash: &'i_ mut dyn FnMut(crate::lent::Ref<'_, A>) -> i64, hash__1: &'i_ mut dyn FnMut(crate::lent::Ref<'_, B>) -> i64, hash__2: &'i_ mut dyn FnMut(crate::lent::Ref<'_, C>) -> i64, hash__3: &'i_ mut dyn FnMut(crate::lent::Ref<'_, D>) -> i64, hash__4: &'i_ mut dyn FnMut(crate::lent::Ref<'_, E>) -> i64, hash__5: &'i_ mut dyn FnMut(crate::lent::Ref<'_, F>) -> i64) -> i64 {
    let mut h: i64 = 7i64;
    h = crate::std_core_compare::mix_hash(h, hash(crate::lent::LentAt::lend(&*&value.0)));
    h = crate::std_core_compare::mix_hash(h, hash__1(crate::lent::LentAt::lend(&*&value.1)));
    h = crate::std_core_compare::mix_hash(h, hash__2(crate::lent::LentAt::lend(&*&value.2)));
    h = crate::std_core_compare::mix_hash(h, hash__3(crate::lent::LentAt::lend(&*&value.3)));
    h = crate::std_core_compare::mix_hash(h, hash__4(crate::lent::LentAt::lend(&*&value.4)));
    h = crate::std_core_compare::mix_hash(h, hash__5(crate::lent::LentAt::lend(&*&value.5)));
    return h;
}

pub fn mix_hash(mut seed: i64, mut value: i64) -> i64 {
    return i64::wrapping_add(i64::wrapping_mul(seed, 31i64), value);
}
