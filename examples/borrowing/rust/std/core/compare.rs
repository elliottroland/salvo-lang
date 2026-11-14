
pub fn hash__List_<T: Clone>(value: &Vec<T>, hash: &mut dyn FnMut(&T) -> i64) -> i64 {
    let mut h: i64 = 7i64;
    for mut x in value.iter() {
        h = crate::std_core_compare::mix_hash(h, hash(x));
    }
    return h;
}

pub fn hash__TOpt_<T: Clone>(value: &Option<T>, hash: &mut dyn FnMut(&T) -> i64) -> i64 {
    if value.is_none() {
        return 0i64;
    };
    let mut value__1_ = value.as_ref().unwrap();
    return hash(value__1_);
}

pub fn hash__TupleAB_<A: Clone, B: Clone>(value: &(A, B), hash: &mut dyn FnMut(&A) -> i64, hash__1: &mut dyn FnMut(&B) -> i64) -> i64 {
    return crate::std_core_compare::mix_hash(crate::std_core_compare::mix_hash(7i64, hash(&value.0)), hash__1(&value.1));
}

pub fn hash__TupleABC_<A: Clone, B: Clone, C: Clone>(value: &(A, B, C), hash: &mut dyn FnMut(&A) -> i64, hash__1: &mut dyn FnMut(&B) -> i64, hash__2: &mut dyn FnMut(&C) -> i64) -> i64 {
    return crate::std_core_compare::mix_hash(crate::std_core_compare::mix_hash(crate::std_core_compare::mix_hash(7i64, hash(&value.0)), hash__1(&value.1)), hash__2(&value.2));
}

pub fn hash__TupleABCD_<A: Clone, B: Clone, C: Clone, D: Clone>(value: &(A, B, C, D), hash: &mut dyn FnMut(&A) -> i64, hash__1: &mut dyn FnMut(&B) -> i64, hash__2: &mut dyn FnMut(&C) -> i64, hash__3: &mut dyn FnMut(&D) -> i64) -> i64 {
    let mut h: i64 = 7i64;
    h = crate::std_core_compare::mix_hash(h, hash(&value.0));
    h = crate::std_core_compare::mix_hash(h, hash__1(&value.1));
    h = crate::std_core_compare::mix_hash(h, hash__2(&value.2));
    h = crate::std_core_compare::mix_hash(h, hash__3(&value.3));
    return h;
}

pub fn hash__TupleABCDE_<A: Clone, B: Clone, C: Clone, D: Clone, E: Clone>(value: &(A, B, C, D, E), hash: &mut dyn FnMut(&A) -> i64, hash__1: &mut dyn FnMut(&B) -> i64, hash__2: &mut dyn FnMut(&C) -> i64, hash__3: &mut dyn FnMut(&D) -> i64, hash__4: &mut dyn FnMut(&E) -> i64) -> i64 {
    let mut h: i64 = 7i64;
    h = crate::std_core_compare::mix_hash(h, hash(&value.0));
    h = crate::std_core_compare::mix_hash(h, hash__1(&value.1));
    h = crate::std_core_compare::mix_hash(h, hash__2(&value.2));
    h = crate::std_core_compare::mix_hash(h, hash__3(&value.3));
    h = crate::std_core_compare::mix_hash(h, hash__4(&value.4));
    return h;
}

pub fn hash__TupleABCDEF_<A: Clone, B: Clone, C: Clone, D: Clone, E: Clone, F: Clone>(value: &(A, B, C, D, E, F), hash: &mut dyn FnMut(&A) -> i64, hash__1: &mut dyn FnMut(&B) -> i64, hash__2: &mut dyn FnMut(&C) -> i64, hash__3: &mut dyn FnMut(&D) -> i64, hash__4: &mut dyn FnMut(&E) -> i64, hash__5: &mut dyn FnMut(&F) -> i64) -> i64 {
    let mut h: i64 = 7i64;
    h = crate::std_core_compare::mix_hash(h, hash(&value.0));
    h = crate::std_core_compare::mix_hash(h, hash__1(&value.1));
    h = crate::std_core_compare::mix_hash(h, hash__2(&value.2));
    h = crate::std_core_compare::mix_hash(h, hash__3(&value.3));
    h = crate::std_core_compare::mix_hash(h, hash__4(&value.4));
    h = crate::std_core_compare::mix_hash(h, hash__5(&value.5));
    return h;
}

pub fn mix_hash(mut seed: i64, mut value: i64) -> i64 {
    return i64::wrapping_add(i64::wrapping_mul(seed, 31i64), value);
}
