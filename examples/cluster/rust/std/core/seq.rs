use crate::std_core_iterator::Finished;
use crate::std_core_list::add_platform_;
use crate::std_core_iterator::emitted;
use crate::std_core_iterator::finished;


pub fn map__It_Fn_<It, T: Clone, U: Clone, E: Clone>(e_: &E, it: &mut It, f: &mut dyn FnMut(&E, &T) -> U, next: &mut dyn FnMut(&E, &mut It) -> crate::unions::Union2<T, crate::std_core_iterator::Finished>) -> Vec<U> {
    let mut out: Vec<U> = vec![];
    loop {
        let mut __step__2_: crate::unions::Union2<T, crate::std_core_iterator::Finished> = next(e_, &mut *it);
        if matches!(__step__2_, crate::unions::Union2::U1(_)) {
            let mut __emitted__3_ = match __step__2_ { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
            let mut x: T = __emitted__3_;
            crate::std_core_list::add_platform_::<U>(&mut out, f(e_, &x));
        } else {
            break;
        };
    }
    return out;
}

pub fn filter__It_Fn_<It, T: Clone, E: Clone>(e_: &E, it: &mut It, keep: &mut dyn FnMut(&E, &T) -> bool, next: &mut dyn FnMut(&E, &mut It) -> crate::unions::Union2<T, crate::std_core_iterator::Finished>) -> Vec<T> {
    let mut out: Vec<T> = vec![];
    loop {
        let mut __step__2_: crate::unions::Union2<T, crate::std_core_iterator::Finished> = next(e_, &mut *it);
        if matches!(__step__2_, crate::unions::Union2::U1(_)) {
            let mut __emitted__3_ = match __step__2_ { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
            let mut x: T = __emitted__3_;
            if keep(e_, &x) {
                crate::std_core_list::add_platform_::<T>(&mut out, x);
            };
        } else {
            break;
        };
    }
    return out;
}

pub fn reduce__It_A_Fn_<It, T: Clone, A: Clone, E: Clone>(e_: &E, it: &mut It, init: &A, f: &mut dyn FnMut(&E, &A, &T) -> A, next: &mut dyn FnMut(&E, &mut It) -> crate::unions::Union2<T, crate::std_core_iterator::Finished>) -> A {
    let mut acc: A = init.clone();
    loop {
        let mut __step__2_: crate::unions::Union2<T, crate::std_core_iterator::Finished> = next(e_, &mut *it);
        if matches!(__step__2_, crate::unions::Union2::U1(_)) {
            let mut __emitted__3_ = match __step__2_ { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
            let mut x: T = __emitted__3_;
            acc = f(e_, &acc, &x);
        } else {
            break;
        };
    }
    return acc;
}

pub fn map__List_Fn_<T: Clone, U: Clone, E: Clone>(e_: &E, list: &Vec<T>, f: &mut dyn FnMut(&E, &T) -> U) -> Vec<U> {
    let mut out: Vec<U> = vec![];
    for mut x in list.iter() {
        crate::std_core_list::add_platform_::<U>(&mut out, f(e_, x));
    }
    return out;
}

pub fn filter__List_Fn_<'a_, T: Clone, E: Clone>(e_: &E, list: &'a_ Vec<T>, keep: &mut dyn FnMut(&E, &T) -> bool) -> Vec<&'a_ T> {
    let mut out: Vec<&T> = vec![];
    for mut x in list.iter() {
        if keep(e_, x) {
            crate::std_core_list::add_platform_(&mut out, x);
        };
    }
    return out;
}

pub fn reduce__List_A_Fn_<T: Clone, A: Clone, E: Clone>(e_: &E, list: &Vec<T>, mut init: A, f: &mut dyn FnMut(&E, &A, &T) -> A) -> A {
    let mut acc: A = init.clone();
    for mut x in list.iter() {
        acc = f(e_, &acc, x);
    }
    return acc;
}

pub fn map_to<D: Clone, It: Clone, T: Clone, U: Clone>(mut dest: D, it: &mut It, f: &mut dyn FnMut(&T) -> U, add: &mut dyn FnMut(&mut D, U), next: &mut dyn FnMut(&mut It) -> crate::unions::Union2<T, crate::std_core_iterator::Finished>) -> D {
    loop {
        let mut __step__2_: crate::unions::Union2<T, crate::std_core_iterator::Finished> = next(&mut *it);
        if matches!(__step__2_, crate::unions::Union2::U1(_)) {
            let mut __emitted__3_ = match __step__2_ { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
            let mut x: T = __emitted__3_;
            add(&mut dest, f(&x));
        } else {
            break;
        };
    }
    return dest;
}

pub fn filter_to<D: Clone, It: Clone, T: Clone>(mut dest: D, it: &mut It, keep: &mut dyn FnMut(&T) -> bool, add: &mut dyn FnMut(&mut D, T), copy: &mut dyn FnMut(&T) -> T, next: &mut dyn FnMut(&mut It) -> crate::unions::Union2<T, crate::std_core_iterator::Finished>) -> D {
    loop {
        let mut __step__2_: crate::unions::Union2<T, crate::std_core_iterator::Finished> = next(&mut *it);
        if matches!(__step__2_, crate::unions::Union2::U1(_)) {
            let mut __emitted__3_ = match __step__2_ { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
            let mut x: T = __emitted__3_;
            if keep(&x) {
                add(&mut dest, copy(&x));
            };
        } else {
            break;
        };
    }
    return dest;
}

pub fn drop<T: Clone>(mut value: T) {
}

#[derive(Clone)]
pub struct Mapping<It, T, U, E, __R0_> {
    pub src: It,
    pub step: std::sync::Arc<dyn Fn(&E, &mut It, &__R0_) -> crate::unions::Union2<T, crate::std_core_iterator::Finished> + Send + Sync>,
    pub f: std::sync::Arc<dyn Fn(&E, &T, &__R0_) -> U + Send + Sync>,
}
crate::lent::lent_by_clone!([It, T, U, E, __R0_] Mapping<It, T, U, E, __R0_>);

impl<It: std::fmt::Debug, T: std::fmt::Debug, U: std::fmt::Debug, E: std::fmt::Debug, __R0_> std::fmt::Debug for Mapping<It, T, U, E, __R0_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Mapping")
            .field("src", &self.src)
            .field("step", &"<fn>")
            .field("f", &"<fn>")
            .finish()
    }
}

pub fn next__Mapping_<It, T: Clone, U: Clone, E: Clone, __R0_>(e_: &E, m: &mut crate::std_core_seq::Mapping<It, T, U, E, __R0_>, __r0_: &__R0_) -> crate::unions::Union2<U, crate::std_core_iterator::Finished> {
    let mut step = m.step.clone();
    let mut x: crate::unions::Union2<T, crate::std_core_iterator::Finished> = step(e_, &mut m.src, &*__r0_);
    if matches!(x, crate::unions::Union2::U2(_)) {
        let mut x__1_ = match &x { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        return crate::unions::Union2::U2(crate::std_core_iterator::finished());
    };
    let mut f = m.f.clone();
    let mut x__2_ = match &x { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
    let mut y: U = f(e_, x__2_, &*__r0_);
    return crate::unions::Union2::U1(crate::std_core_iterator::emitted::<U>(y));
}

pub fn mapping<It, T: Clone, U: Clone, E: Clone, __R0_>(mut it: It, f: impl Fn(&E, &T, &__R0_) -> U + Send + Sync + 'static, next: impl Fn(&E, &mut It, &__R0_) -> crate::unions::Union2<T, crate::std_core_iterator::Finished> + Send + Sync + 'static, __r0_: &__R0_) -> crate::std_core_seq::Mapping<It, T, U, E, __R0_> {
    return crate::std_core_seq::Mapping { src: it, step: std::sync::Arc::new(next), f: std::sync::Arc::new(f) };
}

pub fn detach__Mapping_<It, T: Clone, U: Clone, E: Clone, __R0_>(mut it: crate::std_core_seq::Mapping<It, T, U, E, __R0_>, __r0_: &__R0_) -> It {
    return it.src;
}

#[derive(Clone)]
pub struct Filtering<It, T, E, __R0_> {
    pub src: It,
    pub step: std::sync::Arc<dyn Fn(&E, &mut It, &__R0_) -> crate::unions::Union2<T, crate::std_core_iterator::Finished> + Send + Sync>,
    pub keep: std::sync::Arc<dyn Fn(&E, &T, &__R0_) -> bool + Send + Sync>,
}
crate::lent::lent_by_clone!([It, T, E, __R0_] Filtering<It, T, E, __R0_>);

impl<It: std::fmt::Debug, T: std::fmt::Debug, E: std::fmt::Debug, __R0_> std::fmt::Debug for Filtering<It, T, E, __R0_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Filtering")
            .field("src", &self.src)
            .field("step", &"<fn>")
            .field("keep", &"<fn>")
            .finish()
    }
}

pub fn next__Filtering_<It, T: Clone, E: Clone, __R0_>(e_: &E, t: &mut crate::std_core_seq::Filtering<It, T, E, __R0_>, __r0_: &__R0_) -> crate::unions::Union2<T, crate::std_core_iterator::Finished> {
    let mut step = t.step.clone();
    let mut keep = t.keep.clone();
    loop {
        let mut x: crate::unions::Union2<T, crate::std_core_iterator::Finished> = step(e_, &mut t.src, &*__r0_);
        if matches!(x, crate::unions::Union2::U2(_)) {
            let mut x__1_ = match &x { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
            return crate::unions::Union2::U2(crate::std_core_iterator::finished());
        };
        let mut x__2_ = match x { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
        if keep(e_, &x__2_, &*__r0_) {
            return crate::unions::Union2::U1(crate::std_core_iterator::emitted::<T>(x__2_));
        };
    }
    panic!("salvo: unreachable at std.core.seq:377:5");
    return crate::unions::Union2::U2(crate::std_core_iterator::finished());
}

pub fn filtering<It, T: Clone, E: Clone, __R0_>(mut it: It, keep: impl Fn(&E, &T, &__R0_) -> bool + Send + Sync + 'static, next: impl Fn(&E, &mut It, &__R0_) -> crate::unions::Union2<T, crate::std_core_iterator::Finished> + Send + Sync + 'static, __r0_: &__R0_) -> crate::std_core_seq::Filtering<It, T, E, __R0_> {
    return crate::std_core_seq::Filtering { src: it, step: std::sync::Arc::new(next), keep: std::sync::Arc::new(keep) };
}

pub fn detach__Filtering_<It, T: Clone, E: Clone, __R0_>(mut it: crate::std_core_seq::Filtering<It, T, E, __R0_>, __r0_: &__R0_) -> It {
    return it.src;
}

#[derive(Clone)]
pub struct Taking<It, T, E, __R0_> {
    pub src: It,
    pub step: std::sync::Arc<dyn Fn(&E, &mut It, &__R0_) -> crate::unions::Union2<T, crate::std_core_iterator::Finished> + Send + Sync>,
    pub left: i32,
}
crate::lent::lent_by_clone!([It, T, E, __R0_] Taking<It, T, E, __R0_>);

impl<It: std::fmt::Debug, T: std::fmt::Debug, E: std::fmt::Debug, __R0_> std::fmt::Debug for Taking<It, T, E, __R0_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Taking")
            .field("src", &self.src)
            .field("step", &"<fn>")
            .field("left", &self.left)
            .finish()
    }
}

pub fn next__Taking_<It, T: Clone, E: Clone, __R0_>(e_: &E, t: &mut crate::std_core_seq::Taking<It, T, E, __R0_>, __r0_: &__R0_) -> crate::unions::Union2<T, crate::std_core_iterator::Finished> {
    if (t.left <= 0i32) {
        return crate::unions::Union2::U2(crate::std_core_iterator::finished());
    };
    t.left = i32::wrapping_sub(t.left, 1i32);
    let mut step = t.step.clone();
    return step(e_, &mut t.src, &*__r0_);
}

pub fn taking<It, T: Clone, E: Clone, __R0_>(mut it: It, mut n: i32, next: impl Fn(&E, &mut It, &__R0_) -> crate::unions::Union2<T, crate::std_core_iterator::Finished> + Send + Sync + 'static, __r0_: &__R0_) -> crate::std_core_seq::Taking<It, T, E, __R0_> {
    return crate::std_core_seq::Taking { src: it, step: std::sync::Arc::new(next), left: n };
}

pub fn detach__Taking_<It, T: Clone, E: Clone, __R0_>(mut it: crate::std_core_seq::Taking<It, T, E, __R0_>, __r0_: &__R0_) -> It {
    return it.src;
}

#[derive(Clone)]
pub struct TakingWhile<It, T, E, __R0_> {
    pub src: It,
    pub step: std::sync::Arc<dyn Fn(&E, &mut It, &__R0_) -> crate::unions::Union2<T, crate::std_core_iterator::Finished> + Send + Sync>,
    pub keep: std::sync::Arc<dyn Fn(&E, &T, &__R0_) -> bool + Send + Sync>,
    pub done: bool,
}
crate::lent::lent_by_clone!([It, T, E, __R0_] TakingWhile<It, T, E, __R0_>);

impl<It: std::fmt::Debug, T: std::fmt::Debug, E: std::fmt::Debug, __R0_> std::fmt::Debug for TakingWhile<It, T, E, __R0_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TakingWhile")
            .field("src", &self.src)
            .field("step", &"<fn>")
            .field("keep", &"<fn>")
            .field("done", &self.done)
            .finish()
    }
}

pub fn next__TakingWhile_<It, T: Clone, E: Clone, __R0_>(e_: &E, t: &mut crate::std_core_seq::TakingWhile<It, T, E, __R0_>, __r0_: &__R0_) -> crate::unions::Union2<T, crate::std_core_iterator::Finished> {
    if t.done {
        return crate::unions::Union2::U2(crate::std_core_iterator::finished());
    };
    let mut step = t.step.clone();
    let mut x: crate::unions::Union2<T, crate::std_core_iterator::Finished> = step(e_, &mut t.src, &*__r0_);
    if matches!(x, crate::unions::Union2::U2(_)) {
        let mut x__1_ = match &x { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        t.done = true;
        return crate::unions::Union2::U2(crate::std_core_iterator::finished());
    };
    let mut keep = t.keep.clone();
    let mut x__2_ = match x { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
    if keep(e_, &x__2_, &*__r0_) {
        return crate::unions::Union2::U1(crate::std_core_iterator::emitted::<T>(x__2_));
    };
    t.done = true;
    return crate::unions::Union2::U2(crate::std_core_iterator::finished());
}

pub fn taking_while<It, T: Clone, E: Clone, __R0_>(mut it: It, keep: impl Fn(&E, &T, &__R0_) -> bool + Send + Sync + 'static, next: impl Fn(&E, &mut It, &__R0_) -> crate::unions::Union2<T, crate::std_core_iterator::Finished> + Send + Sync + 'static, __r0_: &__R0_) -> crate::std_core_seq::TakingWhile<It, T, E, __R0_> {
    return crate::std_core_seq::TakingWhile { src: it, step: std::sync::Arc::new(next), keep: std::sync::Arc::new(keep), done: false };
}

pub fn detach__TakingWhile_<It, T: Clone, E: Clone, __R0_>(mut it: crate::std_core_seq::TakingWhile<It, T, E, __R0_>, __r0_: &__R0_) -> It {
    return it.src;
}

#[derive(Clone)]
pub struct Skipping<It, T, E, __R0_> {
    pub src: It,
    pub step: std::sync::Arc<dyn Fn(&E, &mut It, &__R0_) -> crate::unions::Union2<T, crate::std_core_iterator::Finished> + Send + Sync>,
    pub left: i32,
}
crate::lent::lent_by_clone!([It, T, E, __R0_] Skipping<It, T, E, __R0_>);

impl<It: std::fmt::Debug, T: std::fmt::Debug, E: std::fmt::Debug, __R0_> std::fmt::Debug for Skipping<It, T, E, __R0_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Skipping")
            .field("src", &self.src)
            .field("step", &"<fn>")
            .field("left", &self.left)
            .finish()
    }
}

pub fn next__Skipping_<It, T: Clone, E: Clone, __R0_>(e_: &E, t: &mut crate::std_core_seq::Skipping<It, T, E, __R0_>, __r0_: &__R0_) -> crate::unions::Union2<T, crate::std_core_iterator::Finished> {
    let mut step = t.step.clone();
    loop {
        if !((t.left > 0i32)) {
            break;
        };
        t.left = i32::wrapping_sub(t.left, 1i32);
        let mut x: crate::unions::Union2<T, crate::std_core_iterator::Finished> = step(e_, &mut t.src, &*__r0_);
        if matches!(x, crate::unions::Union2::U2(_)) {
            let mut x__1_ = match &x { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
            return crate::unions::Union2::U2(crate::std_core_iterator::finished());
        };
    }
    return step(e_, &mut t.src, &*__r0_);
}

pub fn skipping<It, T: Clone, E: Clone, __R0_>(mut it: It, mut n: i32, next: impl Fn(&E, &mut It, &__R0_) -> crate::unions::Union2<T, crate::std_core_iterator::Finished> + Send + Sync + 'static, __r0_: &__R0_) -> crate::std_core_seq::Skipping<It, T, E, __R0_> {
    return crate::std_core_seq::Skipping { src: it, step: std::sync::Arc::new(next), left: n };
}

pub fn detach__Skipping_<It, T: Clone, E: Clone, __R0_>(mut it: crate::std_core_seq::Skipping<It, T, E, __R0_>, __r0_: &__R0_) -> It {
    return it.src;
}

#[derive(Clone)]
pub struct SkippingWhile<It, T, E, __R0_> {
    pub src: It,
    pub step: std::sync::Arc<dyn Fn(&E, &mut It, &__R0_) -> crate::unions::Union2<T, crate::std_core_iterator::Finished> + Send + Sync>,
    pub skip: std::sync::Arc<dyn Fn(&E, &T, &__R0_) -> bool + Send + Sync>,
    pub started: bool,
}
crate::lent::lent_by_clone!([It, T, E, __R0_] SkippingWhile<It, T, E, __R0_>);

impl<It: std::fmt::Debug, T: std::fmt::Debug, E: std::fmt::Debug, __R0_> std::fmt::Debug for SkippingWhile<It, T, E, __R0_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SkippingWhile")
            .field("src", &self.src)
            .field("step", &"<fn>")
            .field("skip", &"<fn>")
            .field("started", &self.started)
            .finish()
    }
}

pub fn next__SkippingWhile_<It, T: Clone, E: Clone, __R0_>(e_: &E, t: &mut crate::std_core_seq::SkippingWhile<It, T, E, __R0_>, __r0_: &__R0_) -> crate::unions::Union2<T, crate::std_core_iterator::Finished> {
    let mut step = t.step.clone();
    if t.started {
        return step(e_, &mut t.src, &*__r0_);
    };
    let mut skip = t.skip.clone();
    loop {
        let mut x: crate::unions::Union2<T, crate::std_core_iterator::Finished> = step(e_, &mut t.src, &*__r0_);
        if matches!(x, crate::unions::Union2::U2(_)) {
            let mut x__1_ = match &x { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
            return crate::unions::Union2::U2(crate::std_core_iterator::finished());
        };
        let mut x__2_ = match &x { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
        if !(skip(e_, x__2_, &*__r0_)) {
            t.started = true;
            let mut x__3_ = match x { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
            return crate::unions::Union2::U1(crate::std_core_iterator::emitted::<T>(x__3_));
        };
    }
    panic!("salvo: unreachable at std.core.seq:600:5");
    return crate::unions::Union2::U2(crate::std_core_iterator::finished());
}

pub fn skipping_while<It, T: Clone, E: Clone, __R0_>(mut it: It, skip: impl Fn(&E, &T, &__R0_) -> bool + Send + Sync + 'static, next: impl Fn(&E, &mut It, &__R0_) -> crate::unions::Union2<T, crate::std_core_iterator::Finished> + Send + Sync + 'static, __r0_: &__R0_) -> crate::std_core_seq::SkippingWhile<It, T, E, __R0_> {
    return crate::std_core_seq::SkippingWhile { src: it, step: std::sync::Arc::new(next), skip: std::sync::Arc::new(skip), started: false };
}

pub fn detach__SkippingWhile_<It, T: Clone, E: Clone, __R0_>(mut it: crate::std_core_seq::SkippingWhile<It, T, E, __R0_>, __r0_: &__R0_) -> It {
    return it.src;
}

pub fn to_list<It, T: Clone, E: Clone>(e_: &E, it: &mut It, next: &mut dyn FnMut(&E, &mut It) -> crate::unions::Union2<T, crate::std_core_iterator::Finished>) -> Vec<T> {
    let mut out: Vec<T> = vec![];
    loop {
        let mut __step__2_: crate::unions::Union2<T, crate::std_core_iterator::Finished> = next(e_, &mut *it);
        if matches!(__step__2_, crate::unions::Union2::U1(_)) {
            let mut __emitted__3_ = match __step__2_ { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
            let mut x: T = __emitted__3_;
            crate::std_core_list::add_platform_::<T>(&mut out, x);
        } else {
            break;
        };
    }
    return out;
}

pub fn count<It, T: Clone, E: Clone>(e_: &E, it: &mut It, next: &mut dyn FnMut(&E, &mut It) -> crate::unions::Union2<T, crate::std_core_iterator::Finished>) -> i32 {
    let mut n: i32 = 0i32;
    loop {
        let mut __step__2_: crate::unions::Union2<T, crate::std_core_iterator::Finished> = next(e_, &mut *it);
        if matches!(__step__2_, crate::unions::Union2::U1(_)) {
            let mut __emitted__3_ = match __step__2_ { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
            let mut _x: T = __emitted__3_;
            n = i32::wrapping_add(n, 1i32);
        } else {
            break;
        };
    }
    return n;
}

pub fn each_mut<It, T: Clone, E: Clone, __R0_>(e_: &E, it: &mut It, f: &mut dyn FnMut(&E, &mut T, &mut __R0_), next: &mut dyn FnMut(&E, &mut It, &__R0_) -> crate::unions::Union2<T, crate::std_core_iterator::Finished>, __r0_: &mut __R0_) {
    loop {
        let mut __step__2_: crate::unions::Union2<T, crate::std_core_iterator::Finished> = next(e_, &mut *it, &*__r0_);
        if matches!(__step__2_, crate::unions::Union2::U1(_)) {
            let mut __emitted__3_ = match __step__2_ { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
            let mut x: T = __emitted__3_;
            f(e_, &mut x, &mut *__r0_);
        } else {
            break;
        };
    }
}
