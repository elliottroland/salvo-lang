use crate::std_core_list::List__T_TArray_;
use crate::std_core_nonempty::NonEmpty_qualifies_;
use crate::std_core_list::add_platform_;
use crate::std_core_list::size_platform_;


pub fn ok<T: crate::lent::Lent>(mut value: T) -> T {
    return value;
}

pub fn err<T: crate::lent::Lent>(mut value: T) -> T {
    return value;
}

pub fn Ok<T: crate::lent::Lent>(mut value: T) -> T {
    return value;
}

pub fn Err<T: crate::lent::Lent>(mut value: T) -> T {
    return value;
}

pub fn eq<'i_, 'u1_, 'u0_, T: crate::lent::Own + 'i_, E: crate::lent::Own + 'i_>(mut a: crate::unions::Union2<crate::lent::Ref<'u0_, T>, crate::lent::Ref<'u0_, E>>, mut b: crate::unions::Union2<crate::lent::Ref<'u1_, T>, crate::lent::Ref<'u1_, E>>, eq: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>, crate::lent::Ref<'_, T>) -> bool, eq__1: &'i_ mut dyn FnMut(crate::lent::Ref<'_, E>, crate::lent::Ref<'_, E>) -> bool) -> bool {
    return if (matches!(a, crate::unions::Union2::U1(_)) && matches!(b, crate::unions::Union2::U1(_))) {
        let mut a__1_ = match a { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
        let mut b__2_ = match b { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
        eq(a__1_, b__2_)
    } else if (matches!(a, crate::unions::Union2::U2(_)) && matches!(b, crate::unions::Union2::U2(_))) {
        let mut a__3_ = match a { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        let mut b__4_ = match b { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        eq__1(a__3_, b__4_)
    } else {
        false
    };
}

pub fn errs<E: crate::lent::Own>(mut first: E) -> Vec<E> {
    return crate::std_core_list::List__T_TArray_::<E>(first, crate::lent::SalvoArray(vec![]));
}

pub fn Errs<T: crate::lent::Lent>(mut value: T) -> T {
    return value;
}

pub fn both<'i_, A: crate::lent::Own, B: crate::lent::Own, E: crate::lent::Own + 'i_>(mut a: crate::unions::Union2<A, Vec<E>>, mut b: crate::unions::Union2<B, Vec<E>>, copy: &'i_ mut dyn FnMut(crate::lent::Ref<'_, E>) -> E) -> crate::unions::Union2<(A, B), Vec<E>> {
    return if matches!(a, crate::unions::Union2::U1(_)) {
        let mut a__1_ = match a { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
        if matches!(b, crate::unions::Union2::U1(_)) {
            let mut b__2_ = match b { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
            return crate::unions::Union2::U1(crate::std_core_result::Ok::<(A, B)>((a__1_, b__2_)));
        } else if matches!(b, crate::unions::Union2::U2(_)) {
            let mut b__3_ = match b { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
            return crate::unions::Union2::U2(crate::std_core_result::Errs::<Vec<E>>(b__3_));
        } else {
            panic!("salvo: unhandled union arm at std.core.result:205:13");
        }
    } else if matches!(a, crate::unions::Union2::U2(_)) {
        let mut a__4_ = match a { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        if matches!(b, crate::unions::Union2::U1(_)) {
            let mut b__5_ = match &b { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
            return crate::unions::Union2::U2(crate::std_core_result::Errs::<Vec<E>>(a__4_));
        } else if matches!(b, crate::unions::Union2::U2(_)) {
            let mut b__6_ = match b { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
            return crate::unions::Union2::U2(crate::std_core_result::Errs::<Vec<E>>(crate::std_core_result::joined::<E>(a__4_, b__6_, &mut *copy)));
        } else {
            panic!("salvo: unhandled union arm at std.core.result:215:13");
        }
    } else {
        panic!("salvo: unhandled union arm at std.core.result:203:5");
    };
}

pub fn map2<'i_, A: crate::lent::Own, B: crate::lent::Own, C: crate::lent::Own, E: crate::lent::Own + 'i_, Fx: crate::lent::Own>(fx_: &Fx, mut a: crate::unions::Union2<A, Vec<E>>, mut b: crate::unions::Union2<B, Vec<E>>, f: &mut dyn FnMut(&Fx, A, B) -> C, copy: &'i_ mut dyn FnMut(crate::lent::Ref<'_, E>) -> E) -> crate::unions::Union2<C, Vec<E>> {
    return if matches!(a, crate::unions::Union2::U1(_)) {
        let mut a__1_ = match a { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
        if matches!(b, crate::unions::Union2::U1(_)) {
            let mut b__2_ = match b { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
            return crate::unions::Union2::U1(crate::std_core_result::Ok::<C>(f(fx_, a__1_, b__2_)));
        } else if matches!(b, crate::unions::Union2::U2(_)) {
            let mut b__3_ = match b { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
            return crate::unions::Union2::U2(crate::std_core_result::Errs::<Vec<E>>(b__3_));
        } else {
            panic!("salvo: unhandled union arm at std.core.result:246:13");
        }
    } else if matches!(a, crate::unions::Union2::U2(_)) {
        let mut a__4_ = match a { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        if matches!(b, crate::unions::Union2::U1(_)) {
            let mut b__5_ = match &b { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
            return crate::unions::Union2::U2(crate::std_core_result::Errs::<Vec<E>>(a__4_));
        } else if matches!(b, crate::unions::Union2::U2(_)) {
            let mut b__6_ = match b { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
            return crate::unions::Union2::U2(crate::std_core_result::Errs::<Vec<E>>(crate::std_core_result::joined::<E>(a__4_, b__6_, &mut *copy)));
        } else {
            panic!("salvo: unhandled union arm at std.core.result:256:13");
        }
    } else {
        panic!("salvo: unhandled union arm at std.core.result:244:5");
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
    return panic!("salvo: two non-empty lists joined are not empty at std.core.result:283:5");
}
