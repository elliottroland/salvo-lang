use crate::std_core_nonempty::NonEmpty_qualifies_;
use crate::std_core_list::add_platform_;
use crate::std_core_list::size_platform_;


#[derive(Clone, Debug, PartialEq)]
pub enum Result<T, E> {
    Ok(T),
    Err(E, crate::trace::Trace),
}

impl<T, E> Result<T, E> {
    pub fn __trace_(&self) -> crate::trace::Trace {
        match self {
            Result::Err(_, __t_) => __t_.clone(),
            #[allow(unreachable_patterns)]
            _ => crate::trace::Trace::none(),
        }
    }

    pub fn err(e: E) -> Self {
        Result::Err(e, crate::trace::Trace::none())
    }

    pub fn with_trace_(self, t: crate::trace::Trace) -> Self {
        match self {
            Result::Err(e, _) => Result::Err(e, t),
            #[allow(unreachable_patterns)]
            other => other,
        }
    }

    pub fn returned_(self, element: &'static str) -> Self {
        match self {
            Result::Err(e, t) => Result::Err(e, t.push(element)),
            #[allow(unreachable_patterns)]
            other => other,
        }
    }
}
crate::lent::lent_by_clone!([T, E] Result<T, E>);

impl<T: Clone + 'static + crate::wire::__Wire_, E: Clone + 'static + crate::wire::__Wire_> crate::wire::__Wire_ for Result<T, E> {
    fn __arm_(&self) -> Option<String> {
        Some(match self {
            Result::Ok(_) => "Ok",
            Result::Err(..) => "Err",
        }.to_string())
    }
    fn __name_() -> String {
        format!("Result<{}>", [<T as crate::wire::__Wire_>::__name_(), <E as crate::wire::__Wire_>::__name_()].join(","))
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            Result::Ok(v) => {
                crate::wire::__enc_name_("Ok", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            Result::Err(v, _) => {
                crate::wire::__enc_name_("Err", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "Ok" => Some(Result::Ok(crate::wire::__Wire_::__dec_(r)?)),
            "Err" => Some(Result::Err(crate::wire::__Wire_::__dec_(r)?, crate::trace::Trace::none())),
            _ => None,
        }
    }
}

pub fn eq<'i_, T: crate::lent::Own + 'i_, E: crate::lent::Own + 'i_>(a: &crate::std_core_result::Result<T, E>, b: &crate::std_core_result::Result<T, E>, eq: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>, crate::lent::Ref<'_, T>) -> bool, eq__1: &'i_ mut dyn FnMut(crate::lent::Ref<'_, E>, crate::lent::Ref<'_, E>) -> bool) -> bool {
    return if (matches!(a, crate::std_core_result::Result::Ok(_)) && matches!(b, crate::std_core_result::Result::Ok(_))) {
        let mut a_ok3 = match &a { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        let mut b_ok3 = match &b { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        eq(crate::lent::LentAt::lend(&*a_ok3), crate::lent::LentAt::lend(&*b_ok3))
    } else if (matches!(a, crate::std_core_result::Result::Err(_, ..)) && matches!(b, crate::std_core_result::Result::Err(_, ..))) {
        let mut a_err3 = match &a { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        let mut b_err5 = match &b { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        eq__1(crate::lent::LentAt::lend(&*a_err3), crate::lent::LentAt::lend(&*b_err5))
    } else {
        false
    };
}

pub fn to_str<'i_, T: crate::lent::Own + 'i_, E: crate::lent::Own + 'i_>(r: &crate::std_core_result::Result<T, E>, to_str: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>) -> String, to_str__1: &'i_ mut dyn FnMut(crate::lent::Ref<'_, E>) -> String) -> String {
    return if matches!(r, crate::std_core_result::Result::Ok(_)) {
        let mut r_ok = match &r { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        to_str(crate::lent::LentAt::lend(&*r_ok))
    } else if matches!(r, crate::std_core_result::Result::Err(_, ..)) {
        let mut r_err = match &r { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        to_str__1(crate::lent::LentAt::lend(&*r_err))
    } else {
        panic!("salvo: unhandled union arm at std/core/result:151:12");
    };
}

pub fn both<'i_, A: crate::lent::Own, B: crate::lent::Own, E: crate::lent::Own + 'i_>(mut a: crate::std_core_result::Result<A, Vec<E>>, mut b: crate::std_core_result::Result<B, Vec<E>>, copy: &'i_ mut dyn FnMut(crate::lent::Ref<'_, E>) -> E) -> crate::std_core_result::Result<(A, B), Vec<E>> {
    return if matches!(a, crate::std_core_result::Result::Ok(_)) {
        let mut a_ok = match a { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        if matches!(b, crate::std_core_result::Result::Ok(_)) {
            let mut b_ok = match b { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
            let mut x: A = a_ok;
            let mut y: B = b_ok;
            return (crate::std_core_result::Result::Ok((x, y))).returned_("returned\u{1f}std/core/result:188:21\u{1f}std/core/result/both");
        } else if matches!(b, crate::std_core_result::Result::Err(_, ..)) {
            let mut b_err = match b { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Err(b_err, crate::trace::Trace::none())).returned_("returned\u{1f}std/core/result:191:21\u{1f}std/core/result/both");
        } else {
            panic!("salvo: unhandled union arm at std/core/result:184:13");
        }
    } else if matches!(a, crate::std_core_result::Result::Err(_, ..)) {
        let mut a_err = match a { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        if matches!(b, crate::std_core_result::Result::Ok(_)) {
            let mut b__1_ = match &b { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Err(a_err, crate::trace::Trace::none())).returned_("returned\u{1f}std/core/result:198:21\u{1f}std/core/result/both");
        } else if matches!(b, crate::std_core_result::Result::Err(_, ..)) {
            let mut b_err2 = match b { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Err(crate::std_core_result::joined::<E>(a_err, b_err2, &mut *copy), crate::trace::Trace::none())).returned_("returned\u{1f}std/core/result:201:21\u{1f}std/core/result/both");
        } else {
            panic!("salvo: unhandled union arm at std/core/result:196:13");
        }
    } else {
        panic!("salvo: unhandled union arm at std/core/result:182:5");
    };
}

pub fn map2<'i_, A: crate::lent::Own, B: crate::lent::Own, C: crate::lent::Own, E: crate::lent::Own + 'i_, Fx: crate::lent::Own>(fx_: &Fx, mut a: crate::std_core_result::Result<A, Vec<E>>, mut b: crate::std_core_result::Result<B, Vec<E>>, f: &mut dyn FnMut(&Fx, A, B) -> C, copy: &'i_ mut dyn FnMut(crate::lent::Ref<'_, E>) -> E) -> crate::std_core_result::Result<C, Vec<E>> {
    return if matches!(a, crate::std_core_result::Result::Ok(_)) {
        let mut a_ok2 = match a { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        if matches!(b, crate::std_core_result::Result::Ok(_)) {
            let mut b_ok2 = match b { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
            let mut x: A = a_ok2;
            let mut y: B = b_ok2;
            return (crate::std_core_result::Result::Ok(f(fx_, x, y))).returned_("returned\u{1f}std/core/result:231:21\u{1f}std/core/result/map2");
        } else if matches!(b, crate::std_core_result::Result::Err(_, ..)) {
            let mut b_err3 = match b { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Err(b_err3, crate::trace::Trace::none())).returned_("returned\u{1f}std/core/result:234:21\u{1f}std/core/result/map2");
        } else {
            panic!("salvo: unhandled union arm at std/core/result:227:13");
        }
    } else if matches!(a, crate::std_core_result::Result::Err(_, ..)) {
        let mut a_err2 = match a { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        if matches!(b, crate::std_core_result::Result::Ok(_)) {
            let mut b__1_ = match &b { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Err(a_err2, crate::trace::Trace::none())).returned_("returned\u{1f}std/core/result:241:21\u{1f}std/core/result/map2");
        } else if matches!(b, crate::std_core_result::Result::Err(_, ..)) {
            let mut b_err4 = match b { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Err(crate::std_core_result::joined::<E>(a_err2, b_err4, &mut *copy), crate::trace::Trace::none())).returned_("returned\u{1f}std/core/result:244:21\u{1f}std/core/result/map2");
        } else {
            panic!("salvo: unhandled union arm at std/core/result:239:13");
        }
    } else {
        panic!("salvo: unhandled union arm at std/core/result:225:5");
    };
}

pub fn joined<'i_, X: crate::lent::Own + 'i_>(mut a: Vec<X>, mut b: Vec<X>, copy: &'i_ mut dyn FnMut(crate::lent::Ref<'_, X>) -> X) -> Vec<X> {
    let mut errors: Vec<X> = vec![];
    for mut e in a.iter() {
        crate::std_core_list::add_platform_::<X>(&mut errors, copy(crate::lent::LentAt::lend(crate::lent::Peel::<'_, X>::peel(e))));
    }
    for mut e in b.iter() {
        crate::std_core_list::add_platform_::<X>(&mut errors, copy(crate::lent::LentAt::lend(crate::lent::Peel::<'_, X>::peel(e))));
    }
    if crate::std_core_nonempty::NonEmpty_qualifies_::<Vec<X>>(&errors, &mut |__a0_: &Vec<X>| crate::std_core_list::size_platform_(__a0_)) {
        return errors;
    };
    return panic!("salvo: two non-empty lists joined are not empty at std/core/result:266:5");
}
