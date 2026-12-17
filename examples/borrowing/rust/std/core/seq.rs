use crate::std_core_list::add_platform_;


pub fn map__It_Fn_<'i_, It: crate::lent::Lent + crate::lent::LentMut + 'i_, T: crate::lent::Own + 'i_, U: crate::lent::Own + 'i_, E: crate::lent::Own + 'i_>(e_: &E, mut it: crate::lent::Mut<'_, It>, f: &'i_ mut dyn FnMut(&E, crate::lent::Ref<'_, T>) -> U, next: &'i_ mut dyn FnMut(&E, crate::lent::Mut<'_, It>) -> Option<T>) -> Vec<U> {
    let mut out: Vec<U> = vec![];
    loop {
        let mut __step__2_: Option<T> = next(e_, <It as crate::lent::LentMut>::reborrow(&mut it));
        if __step__2_.is_some() {
            let mut __emitted__3_ = __step__2_.unwrap();
            let mut x: T = __emitted__3_;
            crate::std_core_list::add_platform_::<U>(&mut out, f(e_, crate::lent::LentAt::lend(&*&x)));
        } else {
            break;
        };
    }
    return out;
}

pub fn filter__It_Fn_<'i_, It: crate::lent::Lent + crate::lent::LentMut + 'i_, T: crate::lent::Own + 'i_, E: crate::lent::Own + 'i_>(e_: &E, mut it: crate::lent::Mut<'_, It>, keep: &'i_ mut dyn FnMut(&E, crate::lent::Ref<'_, T>) -> bool, next: &'i_ mut dyn FnMut(&E, crate::lent::Mut<'_, It>) -> Option<T>) -> Vec<T> {
    let mut out: Vec<T> = vec![];
    loop {
        let mut __step__2_: Option<T> = next(e_, <It as crate::lent::LentMut>::reborrow(&mut it));
        if __step__2_.is_some() {
            let mut __emitted__3_ = __step__2_.unwrap();
            let mut x: T = __emitted__3_;
            if keep(e_, crate::lent::LentAt::lend(&*&x)) {
                crate::std_core_list::add_platform_::<T>(&mut out, x);
            };
        } else {
            break;
        };
    }
    return out;
}

pub fn reduce__It_A_Fn_<'i_, It: crate::lent::Lent + crate::lent::LentMut + 'i_, T: crate::lent::Own + 'i_, A: crate::lent::Own + 'i_, E: crate::lent::Own + 'i_>(e_: &E, mut it: crate::lent::Mut<'_, It>, mut init: crate::lent::Ref<'_, A>, f: &'i_ mut dyn FnMut(&E, crate::lent::Ref<'_, A>, crate::lent::Ref<'_, T>) -> A, next: &'i_ mut dyn FnMut(&E, crate::lent::Mut<'_, It>) -> Option<T>) -> A {
    let mut acc: A = <A as crate::lent::Own>::own(init);
    loop {
        let mut __step__2_: Option<T> = next(e_, <It as crate::lent::LentMut>::reborrow(&mut it));
        if __step__2_.is_some() {
            let mut __emitted__3_ = __step__2_.unwrap();
            let mut x: T = __emitted__3_;
            acc = f(e_, crate::lent::LentAt::lend(&*&acc), crate::lent::LentAt::lend(&*&x));
        } else {
            break;
        };
    }
    return acc;
}

pub fn map__List_Fn_<'i_, T: crate::lent::Own + 'i_, U: crate::lent::Own + 'i_, E: crate::lent::Own + 'i_>(e_: &E, list: &Vec<T>, f: &'i_ mut dyn FnMut(&E, crate::lent::Ref<'_, T>) -> U) -> Vec<U> {
    let mut out: Vec<U> = vec![];
    for mut x in list.iter() {
        crate::std_core_list::add_platform_::<U>(&mut out, f(e_, crate::lent::LentAt::lend(crate::lent::Peel::<'_, T>::peel(x))));
    }
    return out;
}

pub fn filter__List_Fn_<'i_, 'a_, T: crate::lent::Own + 'i_, E: crate::lent::Own + 'i_>(e_: &E, list: &'a_ Vec<T>, keep: &'i_ mut dyn FnMut(&E, crate::lent::Ref<'_, T>) -> bool) -> Vec<&'a_ T> {
    let mut out: Vec<&T> = vec![];
    for mut x in list.iter() {
        if keep(e_, crate::lent::LentAt::lend(crate::lent::Peel::<'_, T>::peel(x))) {
            crate::std_core_list::add_platform_(&mut out, x);
        };
    }
    return out;
}

pub fn reduce__List_A_Fn_<'i_, T: crate::lent::Own + 'i_, A: crate::lent::Own + 'i_, E: crate::lent::Own + 'i_>(e_: &E, list: &Vec<T>, mut init: A, f: &'i_ mut dyn FnMut(&E, crate::lent::Ref<'_, A>, crate::lent::Ref<'_, T>) -> A) -> A {
    let mut acc: A = init.clone();
    for mut x in list.iter() {
        acc = f(e_, crate::lent::LentAt::lend(&*&acc), crate::lent::LentAt::lend(crate::lent::Peel::<'_, T>::peel(x)));
    }
    return acc;
}

pub fn map_to<'i_, D: crate::lent::Own + crate::lent::LentMut + 'i_, It: crate::lent::Own + crate::lent::LentMut + 'i_, T: crate::lent::Own + 'i_, U: crate::lent::Own + 'i_>(mut dest: D, mut it: crate::lent::Mut<'_, It>, f: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>) -> U, add: &'i_ mut dyn FnMut(crate::lent::Mut<'_, D>, U), next: &'i_ mut dyn FnMut(crate::lent::Mut<'_, It>) -> Option<T>) -> D {
    loop {
        let mut __step__2_: Option<T> = next(<It as crate::lent::LentMut>::reborrow(&mut it));
        if __step__2_.is_some() {
            let mut __emitted__3_ = __step__2_.unwrap();
            let mut x: T = __emitted__3_;
            add(crate::lent::LentMutAt::lend_mut(&mut *&mut dest), f(crate::lent::LentAt::lend(&*&x)));
        } else {
            break;
        };
    }
    return dest;
}

pub fn filter_to<'i_, D: crate::lent::Own + crate::lent::LentMut + 'i_, It: crate::lent::Own + crate::lent::LentMut + 'i_, T: crate::lent::Own + 'i_>(mut dest: D, mut it: crate::lent::Mut<'_, It>, keep: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>) -> bool, add: &'i_ mut dyn FnMut(crate::lent::Mut<'_, D>, T), copy: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>) -> T, next: &'i_ mut dyn FnMut(crate::lent::Mut<'_, It>) -> Option<T>) -> D {
    loop {
        let mut __step__2_: Option<T> = next(<It as crate::lent::LentMut>::reborrow(&mut it));
        if __step__2_.is_some() {
            let mut __emitted__3_ = __step__2_.unwrap();
            let mut x: T = __emitted__3_;
            if keep(crate::lent::LentAt::lend(&*&x)) {
                add(crate::lent::LentMutAt::lend_mut(&mut *&mut dest), copy(crate::lent::LentAt::lend(&*&x)));
            };
        } else {
            break;
        };
    }
    return dest;
}

pub fn drop<T: crate::lent::Own>(mut value: T) {
}

#[derive(Clone)]
pub struct Mapping<It, T, U, E, __R0_> {
    pub src: It,
    pub step: std::sync::Arc<dyn Fn(&E, &mut It, &__R0_) -> Option<T> + Send + Sync>,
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

pub fn next__Mapping_<It: crate::lent::Lent, T: crate::lent::Own, U: crate::lent::Own, E: crate::lent::Own, __R0_>(e_: &E, m: &mut crate::std_core_seq::Mapping<It, T, U, E, __R0_>, __r0_: &__R0_) -> Option<U> {
    let mut step = m.step.clone();
    let mut x: Option<T> = step(e_, &mut m.src, &*__r0_);
    if x.is_none() {
        return None;
    };
    let mut f = m.f.clone();
    let mut x_some = x.as_ref().unwrap();
    let mut y: U = f(e_, x_some, &*__r0_);
    return Some(y.clone());
}

pub fn mapping<It: crate::lent::Lent, T: crate::lent::Own, U: crate::lent::Own, E: crate::lent::Own, __R0_>(mut it: It, f: impl Fn(&E, &T, &__R0_) -> U + Send + Sync + 'static, next: impl Fn(&E, &mut It, &__R0_) -> Option<T> + Send + Sync + 'static, __r0_: &__R0_) -> crate::std_core_seq::Mapping<It, T, U, E, __R0_> {
    return crate::std_core_seq::Mapping { src: it, step: std::sync::Arc::new(next), f: std::sync::Arc::new(f) };
}

pub fn detach__Mapping_<It: crate::lent::Lent, T: crate::lent::Own, U: crate::lent::Own, E: crate::lent::Own, __R0_>(mut it: crate::std_core_seq::Mapping<It, T, U, E, __R0_>, __r0_: &__R0_) -> It {
    return it.src;
}

#[derive(Clone)]
pub struct Filtering<It, T, E, __R0_> {
    pub src: It,
    pub step: std::sync::Arc<dyn Fn(&E, &mut It, &__R0_) -> Option<T> + Send + Sync>,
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

pub fn next__Filtering_<It: crate::lent::Lent, T: crate::lent::Own, E: crate::lent::Own, __R0_>(e_: &E, t: &mut crate::std_core_seq::Filtering<It, T, E, __R0_>, __r0_: &__R0_) -> Option<T> {
    let mut step = t.step.clone();
    let mut keep = t.keep.clone();
    loop {
        let mut x: Option<T> = step(e_, &mut t.src, &*__r0_);
        if x.is_none() {
            return None;
        };
        let mut x_some2 = x.as_ref().unwrap();
        if keep(e_, x_some2, &*__r0_) {
            let mut x__1_ = x.as_ref().unwrap();
            return Some(x__1_.clone());
        };
    }
    panic!("salvo: unreachable at std.core.seq:378:5");
    return None;
}

pub fn filtering<It: crate::lent::Lent, T: crate::lent::Own, E: crate::lent::Own, __R0_>(mut it: It, keep: impl Fn(&E, &T, &__R0_) -> bool + Send + Sync + 'static, next: impl Fn(&E, &mut It, &__R0_) -> Option<T> + Send + Sync + 'static, __r0_: &__R0_) -> crate::std_core_seq::Filtering<It, T, E, __R0_> {
    return crate::std_core_seq::Filtering { src: it, step: std::sync::Arc::new(next), keep: std::sync::Arc::new(keep) };
}

pub fn detach__Filtering_<It: crate::lent::Lent, T: crate::lent::Own, E: crate::lent::Own, __R0_>(mut it: crate::std_core_seq::Filtering<It, T, E, __R0_>, __r0_: &__R0_) -> It {
    return it.src;
}

#[derive(Clone)]
pub struct Taking<It, T, E, __R0_> {
    pub src: It,
    pub step: std::sync::Arc<dyn Fn(&E, &mut It, &__R0_) -> Option<T> + Send + Sync>,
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

pub fn next__Taking_<It: crate::lent::Lent, T: crate::lent::Own, E: crate::lent::Own, __R0_>(e_: &E, t: &mut crate::std_core_seq::Taking<It, T, E, __R0_>, __r0_: &__R0_) -> Option<T> {
    if (t.left <= 0i32) {
        return None;
    };
    t.left = i32::wrapping_sub(t.left, 1i32);
    let mut step = t.step.clone();
    return step(e_, &mut t.src, &*__r0_);
}

pub fn taking<It: crate::lent::Lent, T: crate::lent::Own, E: crate::lent::Own, __R0_>(mut it: It, mut n: i32, next: impl Fn(&E, &mut It, &__R0_) -> Option<T> + Send + Sync + 'static, __r0_: &__R0_) -> crate::std_core_seq::Taking<It, T, E, __R0_> {
    return crate::std_core_seq::Taking { src: it, step: std::sync::Arc::new(next), left: n };
}

pub fn detach__Taking_<It: crate::lent::Lent, T: crate::lent::Own, E: crate::lent::Own, __R0_>(mut it: crate::std_core_seq::Taking<It, T, E, __R0_>, __r0_: &__R0_) -> It {
    return it.src;
}

#[derive(Clone)]
pub struct TakingWhile<It, T, E, __R0_> {
    pub src: It,
    pub step: std::sync::Arc<dyn Fn(&E, &mut It, &__R0_) -> Option<T> + Send + Sync>,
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

pub fn next__TakingWhile_<It: crate::lent::Lent, T: crate::lent::Own, E: crate::lent::Own, __R0_>(e_: &E, t: &mut crate::std_core_seq::TakingWhile<It, T, E, __R0_>, __r0_: &__R0_) -> Option<T> {
    if t.done {
        return None;
    };
    let mut step = t.step.clone();
    let mut x: Option<T> = step(e_, &mut t.src, &*__r0_);
    if x.is_none() {
        t.done = true;
        return None;
    };
    let mut keep = t.keep.clone();
    let mut x_some3 = x.as_ref().unwrap();
    if keep(e_, x_some3, &*__r0_) {
        let mut x__1_ = x.as_ref().unwrap();
        return Some(x__1_.clone());
    };
    t.done = true;
    return None;
}

pub fn taking_while<It: crate::lent::Lent, T: crate::lent::Own, E: crate::lent::Own, __R0_>(mut it: It, keep: impl Fn(&E, &T, &__R0_) -> bool + Send + Sync + 'static, next: impl Fn(&E, &mut It, &__R0_) -> Option<T> + Send + Sync + 'static, __r0_: &__R0_) -> crate::std_core_seq::TakingWhile<It, T, E, __R0_> {
    return crate::std_core_seq::TakingWhile { src: it, step: std::sync::Arc::new(next), keep: std::sync::Arc::new(keep), done: false };
}

pub fn detach__TakingWhile_<It: crate::lent::Lent, T: crate::lent::Own, E: crate::lent::Own, __R0_>(mut it: crate::std_core_seq::TakingWhile<It, T, E, __R0_>, __r0_: &__R0_) -> It {
    return it.src;
}

#[derive(Clone)]
pub struct Skipping<It, T, E, __R0_> {
    pub src: It,
    pub step: std::sync::Arc<dyn Fn(&E, &mut It, &__R0_) -> Option<T> + Send + Sync>,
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

pub fn next__Skipping_<It: crate::lent::Lent, T: crate::lent::Own, E: crate::lent::Own, __R0_>(e_: &E, t: &mut crate::std_core_seq::Skipping<It, T, E, __R0_>, __r0_: &__R0_) -> Option<T> {
    let mut step = t.step.clone();
    loop {
        if !((t.left > 0i32)) {
            break;
        };
        t.left = i32::wrapping_sub(t.left, 1i32);
        let mut x: Option<T> = step(e_, &mut t.src, &*__r0_);
        if x.is_none() {
            return None;
        };
    }
    return step(e_, &mut t.src, &*__r0_);
}

pub fn skipping<It: crate::lent::Lent, T: crate::lent::Own, E: crate::lent::Own, __R0_>(mut it: It, mut n: i32, next: impl Fn(&E, &mut It, &__R0_) -> Option<T> + Send + Sync + 'static, __r0_: &__R0_) -> crate::std_core_seq::Skipping<It, T, E, __R0_> {
    return crate::std_core_seq::Skipping { src: it, step: std::sync::Arc::new(next), left: n };
}

pub fn detach__Skipping_<It: crate::lent::Lent, T: crate::lent::Own, E: crate::lent::Own, __R0_>(mut it: crate::std_core_seq::Skipping<It, T, E, __R0_>, __r0_: &__R0_) -> It {
    return it.src;
}

#[derive(Clone)]
pub struct SkippingWhile<It, T, E, __R0_> {
    pub src: It,
    pub step: std::sync::Arc<dyn Fn(&E, &mut It, &__R0_) -> Option<T> + Send + Sync>,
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

pub fn next__SkippingWhile_<It: crate::lent::Lent, T: crate::lent::Own, E: crate::lent::Own, __R0_>(e_: &E, t: &mut crate::std_core_seq::SkippingWhile<It, T, E, __R0_>, __r0_: &__R0_) -> Option<T> {
    let mut step = t.step.clone();
    if t.started {
        return step(e_, &mut t.src, &*__r0_);
    };
    let mut skip = t.skip.clone();
    loop {
        let mut x: Option<T> = step(e_, &mut t.src, &*__r0_);
        if x.is_none() {
            return None;
        };
        let mut x_some4 = x.as_ref().unwrap();
        if !(skip(e_, x_some4, &*__r0_)) {
            t.started = true;
            let mut x__1_ = x.as_ref().unwrap();
            return Some(x__1_.clone());
        };
    }
    panic!("salvo: unreachable at std.core.seq:607:5");
    return None;
}

pub fn skipping_while<It: crate::lent::Lent, T: crate::lent::Own, E: crate::lent::Own, __R0_>(mut it: It, skip: impl Fn(&E, &T, &__R0_) -> bool + Send + Sync + 'static, next: impl Fn(&E, &mut It, &__R0_) -> Option<T> + Send + Sync + 'static, __r0_: &__R0_) -> crate::std_core_seq::SkippingWhile<It, T, E, __R0_> {
    return crate::std_core_seq::SkippingWhile { src: it, step: std::sync::Arc::new(next), skip: std::sync::Arc::new(skip), started: false };
}

pub fn detach__SkippingWhile_<It: crate::lent::Lent, T: crate::lent::Own, E: crate::lent::Own, __R0_>(mut it: crate::std_core_seq::SkippingWhile<It, T, E, __R0_>, __r0_: &__R0_) -> It {
    return it.src;
}

pub fn to_list<'i_, It: crate::lent::Lent + crate::lent::LentMut + 'i_, T: crate::lent::Own + 'i_, E: crate::lent::Own + 'i_>(e_: &E, mut it: crate::lent::Mut<'_, It>, next: &'i_ mut dyn FnMut(&E, crate::lent::Mut<'_, It>) -> Option<T>) -> Vec<T> {
    let mut out: Vec<T> = vec![];
    loop {
        let mut __step__2_: Option<T> = next(e_, <It as crate::lent::LentMut>::reborrow(&mut it));
        if __step__2_.is_some() {
            let mut __emitted__3_ = __step__2_.unwrap();
            let mut x: T = __emitted__3_;
            crate::std_core_list::add_platform_::<T>(&mut out, x);
        } else {
            break;
        };
    }
    return out;
}

pub fn count<'i_, It: crate::lent::Lent + crate::lent::LentMut + 'i_, T: crate::lent::Own + 'i_, E: crate::lent::Own + 'i_>(e_: &E, mut it: crate::lent::Mut<'_, It>, next: &'i_ mut dyn FnMut(&E, crate::lent::Mut<'_, It>) -> Option<T>) -> i32 {
    let mut n: i32 = 0i32;
    loop {
        let mut __step__2_: Option<T> = next(e_, <It as crate::lent::LentMut>::reborrow(&mut it));
        if __step__2_.is_some() {
            let mut __emitted__3_ = __step__2_.unwrap();
            let mut _x: T = __emitted__3_;
            n = i32::wrapping_add(n, 1i32);
        } else {
            break;
        };
    }
    return n;
}

pub fn each_mut<It: crate::lent::Lent, T: crate::lent::Own, E: crate::lent::Own, __R0_>(e_: &E, it: &mut It, f: &mut dyn FnMut(&E, &mut T, &mut __R0_), next: &mut dyn FnMut(&E, &mut It, &__R0_) -> Option<T>, __r0_: &mut __R0_) {
    loop {
        let mut __step__2_: Option<T> = next(e_, &mut *it, &*__r0_);
        if __step__2_.is_some() {
            let mut __emitted__3_ = __step__2_.unwrap();
            let mut x: T = __emitted__3_;
            f(e_, &mut x, &mut *__r0_);
        } else {
            break;
        };
    }
}
