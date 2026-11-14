
pub fn to_str__TupleAB_<A: Clone, B: Clone>(value: &(A, B), to_str: &mut dyn FnMut(&A) -> String, to_str__1: &mut dyn FnMut(&B) -> String) -> String {
    return format!("({}, {})", to_str(&value.0), to_str__1(&value.1));
}

pub fn to_str__TupleABC_<A: Clone, B: Clone, C: Clone>(value: &(A, B, C), to_str: &mut dyn FnMut(&A) -> String, to_str__1: &mut dyn FnMut(&B) -> String, to_str__2: &mut dyn FnMut(&C) -> String) -> String {
    return format!("({}, {}, {})", to_str(&value.0), to_str__1(&value.1), to_str__2(&value.2));
}

pub fn eq__TOpt_TOpt_<T: Clone>(a: &Option<T>, b: &Option<T>, eq: &mut dyn FnMut(&T, &T) -> bool) -> bool {
    return ((a.is_none() && b.is_none()) || if (!(a.is_none()) && !(b.is_none())) {
        let mut a__1_ = a.as_ref().unwrap();
        let mut b__2_ = b.as_ref().unwrap();
        eq(a__1_, b__2_)
    } else {
        false
    });
}

pub fn eq__TupleAB_TupleAB_<A: Clone, B: Clone>(a: &(A, B), b: &(A, B), eq: &mut dyn FnMut(&A, &A) -> bool, eq__1: &mut dyn FnMut(&B, &B) -> bool) -> bool {
    return (eq(&a.0, &b.0) && eq__1(&a.1, &b.1));
}

pub fn cmp__TupleAB_TupleAB_<A: Clone, B: Clone>(a: &(A, B), b: &(A, B), cmp: &mut dyn FnMut(&A, &A) -> i32, cmp__1: &mut dyn FnMut(&B, &B) -> i32) -> i32 {
    let mut c: i32 = cmp(&a.0, &b.0);
    if (c != 0i32) {
        return c;
    };
    return cmp__1(&a.1, &b.1);
}

pub fn eq__TupleABC_TupleABC_<A: Clone, B: Clone, C: Clone>(a: &(A, B, C), b: &(A, B, C), eq: &mut dyn FnMut(&A, &A) -> bool, eq__1: &mut dyn FnMut(&B, &B) -> bool, eq__2: &mut dyn FnMut(&C, &C) -> bool) -> bool {
    return ((eq(&a.0, &b.0) && eq__1(&a.1, &b.1)) && eq__2(&a.2, &b.2));
}

pub fn cmp__TupleABC_TupleABC_<A: Clone, B: Clone, C: Clone>(a: &(A, B, C), b: &(A, B, C), cmp: &mut dyn FnMut(&A, &A) -> i32, cmp__1: &mut dyn FnMut(&B, &B) -> i32, cmp__2: &mut dyn FnMut(&C, &C) -> i32) -> i32 {
    let mut c: i32 = cmp(&a.0, &b.0);
    if (c != 0i32) {
        return c;
    };
    let mut d: i32 = cmp__1(&a.1, &b.1);
    if (d != 0i32) {
        return d;
    };
    return cmp__2(&a.2, &b.2);
}

pub fn eq__TupleABCD_TupleABCD_<A: Clone, B: Clone, C: Clone, D: Clone>(a: &(A, B, C, D), b: &(A, B, C, D), eq: &mut dyn FnMut(&A, &A) -> bool, eq__1: &mut dyn FnMut(&B, &B) -> bool, eq__2: &mut dyn FnMut(&C, &C) -> bool, eq__3: &mut dyn FnMut(&D, &D) -> bool) -> bool {
    return (((eq(&a.0, &b.0) && eq__1(&a.1, &b.1)) && eq__2(&a.2, &b.2)) && eq__3(&a.3, &b.3));
}

pub fn cmp__TupleABCD_TupleABCD_<A: Clone, B: Clone, C: Clone, D: Clone>(a: &(A, B, C, D), b: &(A, B, C, D), cmp: &mut dyn FnMut(&A, &A) -> i32, cmp__1: &mut dyn FnMut(&B, &B) -> i32, cmp__2: &mut dyn FnMut(&C, &C) -> i32, cmp__3: &mut dyn FnMut(&D, &D) -> i32) -> i32 {
    let mut c0: i32 = cmp(&a.0, &b.0);
    if (c0 != 0i32) {
        return c0;
    };
    let mut c1: i32 = cmp__1(&a.1, &b.1);
    if (c1 != 0i32) {
        return c1;
    };
    let mut c2: i32 = cmp__2(&a.2, &b.2);
    if (c2 != 0i32) {
        return c2;
    };
    return cmp__3(&a.3, &b.3);
}

pub fn eq__TupleABCDE_TupleABCDE_<A: Clone, B: Clone, C: Clone, D: Clone, E: Clone>(a: &(A, B, C, D, E), b: &(A, B, C, D, E), eq: &mut dyn FnMut(&A, &A) -> bool, eq__1: &mut dyn FnMut(&B, &B) -> bool, eq__2: &mut dyn FnMut(&C, &C) -> bool, eq__3: &mut dyn FnMut(&D, &D) -> bool, eq__4: &mut dyn FnMut(&E, &E) -> bool) -> bool {
    return ((((eq(&a.0, &b.0) && eq__1(&a.1, &b.1)) && eq__2(&a.2, &b.2)) && eq__3(&a.3, &b.3)) && eq__4(&a.4, &b.4));
}

pub fn cmp__TupleABCDE_TupleABCDE_<A: Clone, B: Clone, C: Clone, D: Clone, E: Clone>(a: &(A, B, C, D, E), b: &(A, B, C, D, E), cmp: &mut dyn FnMut(&A, &A) -> i32, cmp__1: &mut dyn FnMut(&B, &B) -> i32, cmp__2: &mut dyn FnMut(&C, &C) -> i32, cmp__3: &mut dyn FnMut(&D, &D) -> i32, cmp__4: &mut dyn FnMut(&E, &E) -> i32) -> i32 {
    let mut c0: i32 = cmp(&a.0, &b.0);
    if (c0 != 0i32) {
        return c0;
    };
    let mut c1: i32 = cmp__1(&a.1, &b.1);
    if (c1 != 0i32) {
        return c1;
    };
    let mut c2: i32 = cmp__2(&a.2, &b.2);
    if (c2 != 0i32) {
        return c2;
    };
    let mut c3: i32 = cmp__3(&a.3, &b.3);
    if (c3 != 0i32) {
        return c3;
    };
    return cmp__4(&a.4, &b.4);
}

pub fn eq__TupleABCDEF_TupleABCDEF_<A: Clone, B: Clone, C: Clone, D: Clone, E: Clone, F: Clone>(a: &(A, B, C, D, E, F), b: &(A, B, C, D, E, F), eq: &mut dyn FnMut(&A, &A) -> bool, eq__1: &mut dyn FnMut(&B, &B) -> bool, eq__2: &mut dyn FnMut(&C, &C) -> bool, eq__3: &mut dyn FnMut(&D, &D) -> bool, eq__4: &mut dyn FnMut(&E, &E) -> bool, eq__5: &mut dyn FnMut(&F, &F) -> bool) -> bool {
    return (((((eq(&a.0, &b.0) && eq__1(&a.1, &b.1)) && eq__2(&a.2, &b.2)) && eq__3(&a.3, &b.3)) && eq__4(&a.4, &b.4)) && eq__5(&a.5, &b.5));
}

pub fn cmp__TupleABCDEF_TupleABCDEF_<A: Clone, B: Clone, C: Clone, D: Clone, E: Clone, F: Clone>(a: &(A, B, C, D, E, F), b: &(A, B, C, D, E, F), cmp: &mut dyn FnMut(&A, &A) -> i32, cmp__1: &mut dyn FnMut(&B, &B) -> i32, cmp__2: &mut dyn FnMut(&C, &C) -> i32, cmp__3: &mut dyn FnMut(&D, &D) -> i32, cmp__4: &mut dyn FnMut(&E, &E) -> i32, cmp__5: &mut dyn FnMut(&F, &F) -> i32) -> i32 {
    let mut c0: i32 = cmp(&a.0, &b.0);
    if (c0 != 0i32) {
        return c0;
    };
    let mut c1: i32 = cmp__1(&a.1, &b.1);
    if (c1 != 0i32) {
        return c1;
    };
    let mut c2: i32 = cmp__2(&a.2, &b.2);
    if (c2 != 0i32) {
        return c2;
    };
    let mut c3: i32 = cmp__3(&a.3, &b.3);
    if (c3 != 0i32) {
        return c3;
    };
    let mut c4: i32 = cmp__4(&a.4, &b.4);
    if (c4 != 0i32) {
        return c4;
    };
    return cmp__5(&a.5, &b.5);
}
