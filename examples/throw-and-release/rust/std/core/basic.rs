
#[derive(Clone, Debug, PartialEq)]
pub enum Number {
    Int(i32),
    Long(i64),
    Double(f64),
    Float(f32),
}
crate::lent::lent_by_clone!([] Number);

impl crate::wire::__Wire_ for Number {
    fn __arm_(&self) -> Option<String> {
        Some(match self {
            Number::Int(_) => "Int",
            Number::Long(_) => "Long",
            Number::Double(_) => "Double",
            Number::Float(_) => "Float",
        }.to_string())
    }
    fn __name_() -> String {
        "Number".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            Number::Int(v) => {
                crate::wire::__enc_name_("Int", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            Number::Long(v) => {
                crate::wire::__enc_name_("Long", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            Number::Double(v) => {
                crate::wire::__enc_name_("Double", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            Number::Float(v) => {
                crate::wire::__enc_name_("Float", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "Int" => Some(Number::Int(crate::wire::__Wire_::__dec_(r)?)),
            "Long" => Some(Number::Long(crate::wire::__Wire_::__dec_(r)?)),
            "Double" => Some(Number::Double(crate::wire::__Wire_::__dec_(r)?)),
            "Float" => Some(Number::Float(crate::wire::__Wire_::__dec_(r)?)),
            _ => None,
        }
    }
}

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

pub fn to_str__Number_(value: &crate::std_core_basic::Number) -> String {
    return if matches!(value, crate::std_core_basic::Number::Int(_)) {
        let mut value__1_ = match &value { crate::std_core_basic::Number::Int(__v_) => *__v_, _ => unreachable!() };
        format!("{}", value__1_)
    } else if matches!(value, crate::std_core_basic::Number::Long(_)) {
        let mut value__2_ = match &value { crate::std_core_basic::Number::Long(__v_) => *__v_, _ => unreachable!() };
        format!("{}", value__2_)
    } else if matches!(value, crate::std_core_basic::Number::Double(_)) {
        let mut value__3_ = match &value { crate::std_core_basic::Number::Double(__v_) => *__v_, _ => unreachable!() };
        crate::strings::salvo_f64_text(value__3_)
    } else if matches!(value, crate::std_core_basic::Number::Float(_)) {
        let mut value__4_ = match &value { crate::std_core_basic::Number::Float(__v_) => *__v_, _ => unreachable!() };
        crate::strings::salvo_f32_text(value__4_)
    } else {
        panic!("salvo: unreachable at std.core.basic:74:16")
    };
}

pub fn eq__Number_Number_(a: &crate::std_core_basic::Number, b: &crate::std_core_basic::Number) -> bool {
    let mut eq_diag: Option<bool> = if (matches!(a, crate::std_core_basic::Number::Int(_)) && matches!(b, crate::std_core_basic::Number::Int(_))) {
        let mut a__1_ = match &a { crate::std_core_basic::Number::Int(__v_) => *__v_, _ => unreachable!() };
        let mut b__2_ = match &b { crate::std_core_basic::Number::Int(__v_) => *__v_, _ => unreachable!() };
        Some(((a__1_) == (b__2_)))
    } else if (matches!(a, crate::std_core_basic::Number::Long(_)) && matches!(b, crate::std_core_basic::Number::Long(_))) {
        let mut a__3_ = match &a { crate::std_core_basic::Number::Long(__v_) => *__v_, _ => unreachable!() };
        let mut b__4_ = match &b { crate::std_core_basic::Number::Long(__v_) => *__v_, _ => unreachable!() };
        Some(((a__3_) == (b__4_)))
    } else if (matches!(a, crate::std_core_basic::Number::Double(_)) && matches!(b, crate::std_core_basic::Number::Double(_))) {
        let mut a__5_ = match &a { crate::std_core_basic::Number::Double(__v_) => *__v_, _ => unreachable!() };
        let mut b__6_ = match &b { crate::std_core_basic::Number::Double(__v_) => *__v_, _ => unreachable!() };
        Some(((a__5_) == (b__6_)))
    } else if (matches!(a, crate::std_core_basic::Number::Float(_)) && matches!(b, crate::std_core_basic::Number::Float(_))) {
        let mut a__7_ = match &a { crate::std_core_basic::Number::Float(__v_) => *__v_, _ => unreachable!() };
        let mut b__8_ = match &b { crate::std_core_basic::Number::Float(__v_) => *__v_, _ => unreachable!() };
        Some(((a__7_) == (b__8_)))
    } else {
        None
    };
    if !(eq_diag.is_none()) {
        let mut eq_diag__9_ = eq_diag.unwrap();
        return eq_diag__9_;
    };
    return if (matches!(a, crate::std_core_basic::Number::Int(_)) && matches!(b, crate::std_core_basic::Number::Double(_))) {
        let mut a_int2 = match &a { crate::std_core_basic::Number::Int(__v_) => *__v_, _ => unreachable!() };
        let mut b_double = match &b { crate::std_core_basic::Number::Double(__v_) => *__v_, _ => unreachable!() };
        return (((a_int2) as f64) == b_double);
    } else if (matches!(a, crate::std_core_basic::Number::Long(_)) && matches!(b, crate::std_core_basic::Number::Double(_))) {
        let mut a_long = match &a { crate::std_core_basic::Number::Long(__v_) => *__v_, _ => unreachable!() };
        let mut b_double2 = match &b { crate::std_core_basic::Number::Double(__v_) => *__v_, _ => unreachable!() };
        return (((a_long) as f64) == b_double2);
    } else if (matches!(a, crate::std_core_basic::Number::Int(_)) && matches!(b, crate::std_core_basic::Number::Float(_))) {
        let mut a_int3 = match &a { crate::std_core_basic::Number::Int(__v_) => *__v_, _ => unreachable!() };
        let mut b_float = match &b { crate::std_core_basic::Number::Float(__v_) => *__v_, _ => unreachable!() };
        return (((a_int3) as f32) == b_float);
    } else if (matches!(a, crate::std_core_basic::Number::Long(_)) && matches!(b, crate::std_core_basic::Number::Float(_))) {
        let mut a_long2 = match &a { crate::std_core_basic::Number::Long(__v_) => *__v_, _ => unreachable!() };
        let mut b_float2 = match &b { crate::std_core_basic::Number::Float(__v_) => *__v_, _ => unreachable!() };
        return (((a_long2) as f32) == b_float2);
    } else if (matches!(a, crate::std_core_basic::Number::Int(_)) && matches!(b, crate::std_core_basic::Number::Long(_))) {
        let mut a_int = match &a { crate::std_core_basic::Number::Int(__v_) => *__v_, _ => unreachable!() };
        let mut b_long = match &b { crate::std_core_basic::Number::Long(__v_) => *__v_, _ => unreachable!() };
        return (((a_int) as i64) == b_long);
    } else {
        return crate::std_core_basic::eq__Number_Number_(b, a);
    };
}
