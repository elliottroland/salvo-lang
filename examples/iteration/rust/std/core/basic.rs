
pub fn to_str__TupleAB_<'i_, A: crate::lent::Own + 'i_, B: crate::lent::Own + 'i_>(value: &(A, B), to_str: &'i_ mut dyn FnMut(crate::lent::Ref<'_, A>) -> String, to_str__1: &'i_ mut dyn FnMut(crate::lent::Ref<'_, B>) -> String) -> String {
    return format!("({}, {})", to_str(crate::lent::LentAt::lend(&*&value.0)), to_str__1(crate::lent::LentAt::lend(&*&value.1)));
}

pub fn to_str__TupleABC_<'i_, A: crate::lent::Own + 'i_, B: crate::lent::Own + 'i_, C: crate::lent::Own + 'i_>(value: &(A, B, C), to_str: &'i_ mut dyn FnMut(crate::lent::Ref<'_, A>) -> String, to_str__1: &'i_ mut dyn FnMut(crate::lent::Ref<'_, B>) -> String, to_str__2: &'i_ mut dyn FnMut(crate::lent::Ref<'_, C>) -> String) -> String {
    return format!("({}, {}, {})", to_str(crate::lent::LentAt::lend(&*&value.0)), to_str__1(crate::lent::LentAt::lend(&*&value.1)), to_str__2(crate::lent::LentAt::lend(&*&value.2)));
}

pub fn eq__TupleAB_TupleAB_<'i_, A: crate::lent::Own + 'i_, B: crate::lent::Own + 'i_>(a: &(A, B), b: &(A, B), eq: &'i_ mut dyn FnMut(crate::lent::Ref<'_, A>, crate::lent::Ref<'_, A>) -> bool, eq__1: &'i_ mut dyn FnMut(crate::lent::Ref<'_, B>, crate::lent::Ref<'_, B>) -> bool) -> bool {
    return (eq(crate::lent::LentAt::lend(&*&a.0), crate::lent::LentAt::lend(&*&b.0)) && eq__1(crate::lent::LentAt::lend(&*&a.1), crate::lent::LentAt::lend(&*&b.1)));
}

pub fn cmp__TupleAB_TupleAB_<'i_, A: crate::lent::Own + 'i_, B: crate::lent::Own + 'i_>(a: &(A, B), b: &(A, B), cmp: &'i_ mut dyn FnMut(crate::lent::Ref<'_, A>, crate::lent::Ref<'_, A>) -> i32, cmp__1: &'i_ mut dyn FnMut(crate::lent::Ref<'_, B>, crate::lent::Ref<'_, B>) -> i32) -> i32 {
    let mut c: i32 = cmp(crate::lent::LentAt::lend(&*&a.0), crate::lent::LentAt::lend(&*&b.0));
    if (c != 0i32) {
        return c;
    };
    return cmp__1(crate::lent::LentAt::lend(&*&a.1), crate::lent::LentAt::lend(&*&b.1));
}

pub fn eq__TupleABC_TupleABC_<'i_, A: crate::lent::Own + 'i_, B: crate::lent::Own + 'i_, C: crate::lent::Own + 'i_>(a: &(A, B, C), b: &(A, B, C), eq: &'i_ mut dyn FnMut(crate::lent::Ref<'_, A>, crate::lent::Ref<'_, A>) -> bool, eq__1: &'i_ mut dyn FnMut(crate::lent::Ref<'_, B>, crate::lent::Ref<'_, B>) -> bool, eq__2: &'i_ mut dyn FnMut(crate::lent::Ref<'_, C>, crate::lent::Ref<'_, C>) -> bool) -> bool {
    return ((eq(crate::lent::LentAt::lend(&*&a.0), crate::lent::LentAt::lend(&*&b.0)) && eq__1(crate::lent::LentAt::lend(&*&a.1), crate::lent::LentAt::lend(&*&b.1))) && eq__2(crate::lent::LentAt::lend(&*&a.2), crate::lent::LentAt::lend(&*&b.2)));
}

pub fn cmp__TupleABC_TupleABC_<'i_, A: crate::lent::Own + 'i_, B: crate::lent::Own + 'i_, C: crate::lent::Own + 'i_>(a: &(A, B, C), b: &(A, B, C), cmp: &'i_ mut dyn FnMut(crate::lent::Ref<'_, A>, crate::lent::Ref<'_, A>) -> i32, cmp__1: &'i_ mut dyn FnMut(crate::lent::Ref<'_, B>, crate::lent::Ref<'_, B>) -> i32, cmp__2: &'i_ mut dyn FnMut(crate::lent::Ref<'_, C>, crate::lent::Ref<'_, C>) -> i32) -> i32 {
    let mut c: i32 = cmp(crate::lent::LentAt::lend(&*&a.0), crate::lent::LentAt::lend(&*&b.0));
    if (c != 0i32) {
        return c;
    };
    let mut d: i32 = cmp__1(crate::lent::LentAt::lend(&*&a.1), crate::lent::LentAt::lend(&*&b.1));
    if (d != 0i32) {
        return d;
    };
    return cmp__2(crate::lent::LentAt::lend(&*&a.2), crate::lent::LentAt::lend(&*&b.2));
}

pub fn eq__TupleABCD_TupleABCD_<'i_, A: crate::lent::Own + 'i_, B: crate::lent::Own + 'i_, C: crate::lent::Own + 'i_, D: crate::lent::Own + 'i_>(a: &(A, B, C, D), b: &(A, B, C, D), eq: &'i_ mut dyn FnMut(crate::lent::Ref<'_, A>, crate::lent::Ref<'_, A>) -> bool, eq__1: &'i_ mut dyn FnMut(crate::lent::Ref<'_, B>, crate::lent::Ref<'_, B>) -> bool, eq__2: &'i_ mut dyn FnMut(crate::lent::Ref<'_, C>, crate::lent::Ref<'_, C>) -> bool, eq__3: &'i_ mut dyn FnMut(crate::lent::Ref<'_, D>, crate::lent::Ref<'_, D>) -> bool) -> bool {
    return (((eq(crate::lent::LentAt::lend(&*&a.0), crate::lent::LentAt::lend(&*&b.0)) && eq__1(crate::lent::LentAt::lend(&*&a.1), crate::lent::LentAt::lend(&*&b.1))) && eq__2(crate::lent::LentAt::lend(&*&a.2), crate::lent::LentAt::lend(&*&b.2))) && eq__3(crate::lent::LentAt::lend(&*&a.3), crate::lent::LentAt::lend(&*&b.3)));
}

pub fn cmp__TupleABCD_TupleABCD_<'i_, A: crate::lent::Own + 'i_, B: crate::lent::Own + 'i_, C: crate::lent::Own + 'i_, D: crate::lent::Own + 'i_>(a: &(A, B, C, D), b: &(A, B, C, D), cmp: &'i_ mut dyn FnMut(crate::lent::Ref<'_, A>, crate::lent::Ref<'_, A>) -> i32, cmp__1: &'i_ mut dyn FnMut(crate::lent::Ref<'_, B>, crate::lent::Ref<'_, B>) -> i32, cmp__2: &'i_ mut dyn FnMut(crate::lent::Ref<'_, C>, crate::lent::Ref<'_, C>) -> i32, cmp__3: &'i_ mut dyn FnMut(crate::lent::Ref<'_, D>, crate::lent::Ref<'_, D>) -> i32) -> i32 {
    let mut c0: i32 = cmp(crate::lent::LentAt::lend(&*&a.0), crate::lent::LentAt::lend(&*&b.0));
    if (c0 != 0i32) {
        return c0;
    };
    let mut c1: i32 = cmp__1(crate::lent::LentAt::lend(&*&a.1), crate::lent::LentAt::lend(&*&b.1));
    if (c1 != 0i32) {
        return c1;
    };
    let mut c2: i32 = cmp__2(crate::lent::LentAt::lend(&*&a.2), crate::lent::LentAt::lend(&*&b.2));
    if (c2 != 0i32) {
        return c2;
    };
    return cmp__3(crate::lent::LentAt::lend(&*&a.3), crate::lent::LentAt::lend(&*&b.3));
}

pub fn eq__TupleABCDE_TupleABCDE_<'i_, A: crate::lent::Own + 'i_, B: crate::lent::Own + 'i_, C: crate::lent::Own + 'i_, D: crate::lent::Own + 'i_, E: crate::lent::Own + 'i_>(a: &(A, B, C, D, E), b: &(A, B, C, D, E), eq: &'i_ mut dyn FnMut(crate::lent::Ref<'_, A>, crate::lent::Ref<'_, A>) -> bool, eq__1: &'i_ mut dyn FnMut(crate::lent::Ref<'_, B>, crate::lent::Ref<'_, B>) -> bool, eq__2: &'i_ mut dyn FnMut(crate::lent::Ref<'_, C>, crate::lent::Ref<'_, C>) -> bool, eq__3: &'i_ mut dyn FnMut(crate::lent::Ref<'_, D>, crate::lent::Ref<'_, D>) -> bool, eq__4: &'i_ mut dyn FnMut(crate::lent::Ref<'_, E>, crate::lent::Ref<'_, E>) -> bool) -> bool {
    return ((((eq(crate::lent::LentAt::lend(&*&a.0), crate::lent::LentAt::lend(&*&b.0)) && eq__1(crate::lent::LentAt::lend(&*&a.1), crate::lent::LentAt::lend(&*&b.1))) && eq__2(crate::lent::LentAt::lend(&*&a.2), crate::lent::LentAt::lend(&*&b.2))) && eq__3(crate::lent::LentAt::lend(&*&a.3), crate::lent::LentAt::lend(&*&b.3))) && eq__4(crate::lent::LentAt::lend(&*&a.4), crate::lent::LentAt::lend(&*&b.4)));
}

pub fn cmp__TupleABCDE_TupleABCDE_<'i_, A: crate::lent::Own + 'i_, B: crate::lent::Own + 'i_, C: crate::lent::Own + 'i_, D: crate::lent::Own + 'i_, E: crate::lent::Own + 'i_>(a: &(A, B, C, D, E), b: &(A, B, C, D, E), cmp: &'i_ mut dyn FnMut(crate::lent::Ref<'_, A>, crate::lent::Ref<'_, A>) -> i32, cmp__1: &'i_ mut dyn FnMut(crate::lent::Ref<'_, B>, crate::lent::Ref<'_, B>) -> i32, cmp__2: &'i_ mut dyn FnMut(crate::lent::Ref<'_, C>, crate::lent::Ref<'_, C>) -> i32, cmp__3: &'i_ mut dyn FnMut(crate::lent::Ref<'_, D>, crate::lent::Ref<'_, D>) -> i32, cmp__4: &'i_ mut dyn FnMut(crate::lent::Ref<'_, E>, crate::lent::Ref<'_, E>) -> i32) -> i32 {
    let mut c0: i32 = cmp(crate::lent::LentAt::lend(&*&a.0), crate::lent::LentAt::lend(&*&b.0));
    if (c0 != 0i32) {
        return c0;
    };
    let mut c1: i32 = cmp__1(crate::lent::LentAt::lend(&*&a.1), crate::lent::LentAt::lend(&*&b.1));
    if (c1 != 0i32) {
        return c1;
    };
    let mut c2: i32 = cmp__2(crate::lent::LentAt::lend(&*&a.2), crate::lent::LentAt::lend(&*&b.2));
    if (c2 != 0i32) {
        return c2;
    };
    let mut c3: i32 = cmp__3(crate::lent::LentAt::lend(&*&a.3), crate::lent::LentAt::lend(&*&b.3));
    if (c3 != 0i32) {
        return c3;
    };
    return cmp__4(crate::lent::LentAt::lend(&*&a.4), crate::lent::LentAt::lend(&*&b.4));
}

pub fn eq__TupleABCDEF_TupleABCDEF_<'i_, A: crate::lent::Own + 'i_, B: crate::lent::Own + 'i_, C: crate::lent::Own + 'i_, D: crate::lent::Own + 'i_, E: crate::lent::Own + 'i_, F: crate::lent::Own + 'i_>(a: &(A, B, C, D, E, F), b: &(A, B, C, D, E, F), eq: &'i_ mut dyn FnMut(crate::lent::Ref<'_, A>, crate::lent::Ref<'_, A>) -> bool, eq__1: &'i_ mut dyn FnMut(crate::lent::Ref<'_, B>, crate::lent::Ref<'_, B>) -> bool, eq__2: &'i_ mut dyn FnMut(crate::lent::Ref<'_, C>, crate::lent::Ref<'_, C>) -> bool, eq__3: &'i_ mut dyn FnMut(crate::lent::Ref<'_, D>, crate::lent::Ref<'_, D>) -> bool, eq__4: &'i_ mut dyn FnMut(crate::lent::Ref<'_, E>, crate::lent::Ref<'_, E>) -> bool, eq__5: &'i_ mut dyn FnMut(crate::lent::Ref<'_, F>, crate::lent::Ref<'_, F>) -> bool) -> bool {
    return (((((eq(crate::lent::LentAt::lend(&*&a.0), crate::lent::LentAt::lend(&*&b.0)) && eq__1(crate::lent::LentAt::lend(&*&a.1), crate::lent::LentAt::lend(&*&b.1))) && eq__2(crate::lent::LentAt::lend(&*&a.2), crate::lent::LentAt::lend(&*&b.2))) && eq__3(crate::lent::LentAt::lend(&*&a.3), crate::lent::LentAt::lend(&*&b.3))) && eq__4(crate::lent::LentAt::lend(&*&a.4), crate::lent::LentAt::lend(&*&b.4))) && eq__5(crate::lent::LentAt::lend(&*&a.5), crate::lent::LentAt::lend(&*&b.5)));
}

pub fn cmp__TupleABCDEF_TupleABCDEF_<'i_, A: crate::lent::Own + 'i_, B: crate::lent::Own + 'i_, C: crate::lent::Own + 'i_, D: crate::lent::Own + 'i_, E: crate::lent::Own + 'i_, F: crate::lent::Own + 'i_>(a: &(A, B, C, D, E, F), b: &(A, B, C, D, E, F), cmp: &'i_ mut dyn FnMut(crate::lent::Ref<'_, A>, crate::lent::Ref<'_, A>) -> i32, cmp__1: &'i_ mut dyn FnMut(crate::lent::Ref<'_, B>, crate::lent::Ref<'_, B>) -> i32, cmp__2: &'i_ mut dyn FnMut(crate::lent::Ref<'_, C>, crate::lent::Ref<'_, C>) -> i32, cmp__3: &'i_ mut dyn FnMut(crate::lent::Ref<'_, D>, crate::lent::Ref<'_, D>) -> i32, cmp__4: &'i_ mut dyn FnMut(crate::lent::Ref<'_, E>, crate::lent::Ref<'_, E>) -> i32, cmp__5: &'i_ mut dyn FnMut(crate::lent::Ref<'_, F>, crate::lent::Ref<'_, F>) -> i32) -> i32 {
    let mut c0: i32 = cmp(crate::lent::LentAt::lend(&*&a.0), crate::lent::LentAt::lend(&*&b.0));
    if (c0 != 0i32) {
        return c0;
    };
    let mut c1: i32 = cmp__1(crate::lent::LentAt::lend(&*&a.1), crate::lent::LentAt::lend(&*&b.1));
    if (c1 != 0i32) {
        return c1;
    };
    let mut c2: i32 = cmp__2(crate::lent::LentAt::lend(&*&a.2), crate::lent::LentAt::lend(&*&b.2));
    if (c2 != 0i32) {
        return c2;
    };
    let mut c3: i32 = cmp__3(crate::lent::LentAt::lend(&*&a.3), crate::lent::LentAt::lend(&*&b.3));
    if (c3 != 0i32) {
        return c3;
    };
    let mut c4: i32 = cmp__4(crate::lent::LentAt::lend(&*&a.4), crate::lent::LentAt::lend(&*&b.4));
    if (c4 != 0i32) {
        return c4;
    };
    return cmp__5(crate::lent::LentAt::lend(&*&a.5), crate::lent::LentAt::lend(&*&b.5));
}

pub fn eq__Number_Number_(a: &crate::unions::Union4<i32, i64, f64, f32>, b: &crate::unions::Union4<i32, i64, f64, f32>) -> bool {
    let mut eq_diag: Option<bool> = if (matches!(a, crate::unions::Union4::U1(_)) && matches!(b, crate::unions::Union4::U1(_))) {
        let mut a__1_ = match &a { crate::unions::Union4::U1(__v_) => *__v_, _ => unreachable!() };
        let mut b__2_ = match &b { crate::unions::Union4::U1(__v_) => *__v_, _ => unreachable!() };
        Some(((a__1_) == (b__2_)))
    } else if (matches!(a, crate::unions::Union4::U2(_)) && matches!(b, crate::unions::Union4::U2(_))) {
        let mut a__3_ = match &a { crate::unions::Union4::U2(__v_) => *__v_, _ => unreachable!() };
        let mut b__4_ = match &b { crate::unions::Union4::U2(__v_) => *__v_, _ => unreachable!() };
        Some(((a__3_) == (b__4_)))
    } else if (matches!(a, crate::unions::Union4::U3(_)) && matches!(b, crate::unions::Union4::U3(_))) {
        let mut a__5_ = match &a { crate::unions::Union4::U3(__v_) => *__v_, _ => unreachable!() };
        let mut b__6_ = match &b { crate::unions::Union4::U3(__v_) => *__v_, _ => unreachable!() };
        Some(((a__5_) == (b__6_)))
    } else if (matches!(a, crate::unions::Union4::U4(_)) && matches!(b, crate::unions::Union4::U4(_))) {
        let mut a__7_ = match &a { crate::unions::Union4::U4(__v_) => *__v_, _ => unreachable!() };
        let mut b__8_ = match &b { crate::unions::Union4::U4(__v_) => *__v_, _ => unreachable!() };
        Some(((a__7_) == (b__8_)))
    } else {
        None
    };
    if !(eq_diag.is_none()) {
        let mut eq_diag__9_ = eq_diag.unwrap();
        return eq_diag__9_;
    };
    return if (matches!(a, crate::unions::Union4::U1(_)) && matches!(b, crate::unions::Union4::U3(_))) {
        let mut a__10_ = match &a { crate::unions::Union4::U1(__v_) => *__v_, _ => unreachable!() };
        let mut b__11_ = match &b { crate::unions::Union4::U3(__v_) => *__v_, _ => unreachable!() };
        return (((a__10_) as f64) == b__11_);
    } else if (matches!(a, crate::unions::Union4::U2(_)) && matches!(b, crate::unions::Union4::U3(_))) {
        let mut a__12_ = match &a { crate::unions::Union4::U2(__v_) => *__v_, _ => unreachable!() };
        let mut b__13_ = match &b { crate::unions::Union4::U3(__v_) => *__v_, _ => unreachable!() };
        return (((a__12_) as f64) == b__13_);
    } else if (matches!(a, crate::unions::Union4::U1(_)) && matches!(b, crate::unions::Union4::U4(_))) {
        let mut a__14_ = match &a { crate::unions::Union4::U1(__v_) => *__v_, _ => unreachable!() };
        let mut b__15_ = match &b { crate::unions::Union4::U4(__v_) => *__v_, _ => unreachable!() };
        return (((a__14_) as f32) == b__15_);
    } else if (matches!(a, crate::unions::Union4::U2(_)) && matches!(b, crate::unions::Union4::U4(_))) {
        let mut a__16_ = match &a { crate::unions::Union4::U2(__v_) => *__v_, _ => unreachable!() };
        let mut b__17_ = match &b { crate::unions::Union4::U4(__v_) => *__v_, _ => unreachable!() };
        return (((a__16_) as f32) == b__17_);
    } else if (matches!(a, crate::unions::Union4::U1(_)) && matches!(b, crate::unions::Union4::U2(_))) {
        let mut a__18_ = match &a { crate::unions::Union4::U1(__v_) => *__v_, _ => unreachable!() };
        let mut b__19_ = match &b { crate::unions::Union4::U2(__v_) => *__v_, _ => unreachable!() };
        return (((a__18_) as i64) == b__19_);
    } else {
        return crate::std_core_basic::eq__Number_Number_(b, a);
    };
}
