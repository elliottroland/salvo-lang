use crate::std_core_list::List__T_TArray_;
use crate::std_core_nonempty::NonEmpty_qualifies_;
use crate::std_core_list::add_platform_;
use crate::std_core_list::size_platform_;


pub fn ok<T>(mut value: T) -> T {
    return value;
}

pub fn err<T>(mut value: T) -> T {
    return value;
}

pub fn Ok<T>(mut value: T) -> T {
    return value;
}

pub fn Err<T>(mut value: T) -> T {
    return value;
}

pub fn errs<E: Clone>(mut first: E) -> Vec<E> {
    return crate::std_core_list::List__T_TArray_::<E>(first, vec![]);
}

pub fn Errs<T>(mut value: T) -> T {
    return value;
}

pub fn both<A: Clone, B: Clone, E: Clone>(mut a: crate::unions::Union2_<A, Vec<E>>, mut b: crate::unions::Union2_<B, Vec<E>>, copy: &mut dyn FnMut(&E) -> E) -> crate::unions::Union2_<(A, B), Vec<E>> {
    return if matches!(a, crate::unions::Union2_::U1(_)) {
        let mut a__1_ = match a { crate::unions::Union2_::U1(__v_) => __v_, _ => unreachable!() };
        if matches!(b, crate::unions::Union2_::U1(_)) {
            let mut b__2_ = match b { crate::unions::Union2_::U1(__v_) => __v_, _ => unreachable!() };
            return crate::unions::Union2_::U1(crate::std_core_result::Ok::<(A, B)>((a__1_, b__2_)));
        } else if matches!(b, crate::unions::Union2_::U2(_)) {
            let mut b__3_ = match b { crate::unions::Union2_::U2(__v_) => __v_, _ => unreachable!() };
            return crate::unions::Union2_::U2(crate::std_core_result::Errs::<Vec<E>>(b__3_));
        } else {
            panic!("salvo: unhandled union arm at std.core.result:197:13");
        }
    } else if matches!(a, crate::unions::Union2_::U2(_)) {
        let mut a__4_ = match a { crate::unions::Union2_::U2(__v_) => __v_, _ => unreachable!() };
        if matches!(b, crate::unions::Union2_::U1(_)) {
            let mut b__5_ = match &b { crate::unions::Union2_::U1(__v_) => __v_, _ => unreachable!() };
            return crate::unions::Union2_::U2(crate::std_core_result::Errs::<Vec<E>>(a__4_));
        } else if matches!(b, crate::unions::Union2_::U2(_)) {
            let mut b__6_ = match b { crate::unions::Union2_::U2(__v_) => __v_, _ => unreachable!() };
            return crate::unions::Union2_::U2(crate::std_core_result::Errs::<Vec<E>>(crate::std_core_result::joined::<E>(a__4_, b__6_, &mut *copy)));
        } else {
            panic!("salvo: unhandled union arm at std.core.result:207:13");
        }
    } else {
        panic!("salvo: unhandled union arm at std.core.result:195:5");
    };
}

pub fn map2<A: Clone, B: Clone, C: Clone, E: Clone, Fx: Clone>(fx_: &Fx, mut a: crate::unions::Union2_<A, Vec<E>>, mut b: crate::unions::Union2_<B, Vec<E>>, f: &mut dyn FnMut(&Fx, A, B) -> C, copy: &mut dyn FnMut(&E) -> E) -> crate::unions::Union2_<C, Vec<E>> {
    return if matches!(a, crate::unions::Union2_::U1(_)) {
        let mut a__1_ = match a { crate::unions::Union2_::U1(__v_) => __v_, _ => unreachable!() };
        if matches!(b, crate::unions::Union2_::U1(_)) {
            let mut b__2_ = match b { crate::unions::Union2_::U1(__v_) => __v_, _ => unreachable!() };
            return crate::unions::Union2_::U1(crate::std_core_result::Ok::<C>(f(fx_, a__1_, b__2_)));
        } else if matches!(b, crate::unions::Union2_::U2(_)) {
            let mut b__3_ = match b { crate::unions::Union2_::U2(__v_) => __v_, _ => unreachable!() };
            return crate::unions::Union2_::U2(crate::std_core_result::Errs::<Vec<E>>(b__3_));
        } else {
            panic!("salvo: unhandled union arm at std.core.result:238:13");
        }
    } else if matches!(a, crate::unions::Union2_::U2(_)) {
        let mut a__4_ = match a { crate::unions::Union2_::U2(__v_) => __v_, _ => unreachable!() };
        if matches!(b, crate::unions::Union2_::U1(_)) {
            let mut b__5_ = match &b { crate::unions::Union2_::U1(__v_) => __v_, _ => unreachable!() };
            return crate::unions::Union2_::U2(crate::std_core_result::Errs::<Vec<E>>(a__4_));
        } else if matches!(b, crate::unions::Union2_::U2(_)) {
            let mut b__6_ = match b { crate::unions::Union2_::U2(__v_) => __v_, _ => unreachable!() };
            return crate::unions::Union2_::U2(crate::std_core_result::Errs::<Vec<E>>(crate::std_core_result::joined::<E>(a__4_, b__6_, &mut *copy)));
        } else {
            panic!("salvo: unhandled union arm at std.core.result:248:13");
        }
    } else {
        panic!("salvo: unhandled union arm at std.core.result:236:5");
    };
}

pub fn joined<X: Clone>(mut a: Vec<X>, mut b: Vec<X>, copy: &mut dyn FnMut(&X) -> X) -> Vec<X> {
    let mut errors: Vec<X> = vec![];
    for mut e in a.iter() {
        crate::std_core_list::add_platform_::<X>(&mut errors, copy(e));
    }
    for mut e in b.iter() {
        crate::std_core_list::add_platform_::<X>(&mut errors, copy(e));
    }
    if crate::std_core_nonempty::NonEmpty_qualifies_::<Vec<X>>(&errors, &mut |__a0_: &Vec<X>| crate::std_core_list::size_platform_(__a0_)) {
        return errors;
    };
    return panic!("salvo: two non-empty lists joined are not empty at std.core.result:275:5");
}
