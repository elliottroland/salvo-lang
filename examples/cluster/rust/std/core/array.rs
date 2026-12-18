use crate::std_core_iterator::Finished;
use crate::std_core_string::Mut_Str;
use crate::std_core_iterator::emitted;
use crate::std_core_iterator::finished;


pub fn iter<T: crate::lent::Own>(array: &[T]) -> crate::std_core_array::ArrayIter<'_, T> {
    return crate::std_core_array::ArrayIter { items: array, at: 0i32 };
}

#[derive(Clone, Debug, PartialEq)]
pub struct ArrayIter<'s_, T> {
    pub items: &'s_ [T],
    pub at: i32,
}
crate::lent::lent_by_clone!(['s_, T] ArrayIter<'s_, T>);

pub fn next<'a_, T: crate::lent::Own>(p: &mut crate::std_core_array::ArrayIter<'a_, T>) -> crate::unions::Union2<&'a_ T, crate::std_core_iterator::Finished> {
    let mut elem: Option<&T> = p.items.get((p.at) as i64 as usize);
    if elem.is_none() {
        return crate::unions::Union2::U2(crate::std_core_iterator::finished());
    };
    p.at = i32::wrapping_add(p.at, 1i32);
    let mut elem__1_ = elem.unwrap();
    return crate::unions::Union2::U1(crate::std_core_iterator::emitted::<&T>(elem__1_));
}

pub fn drain<T: crate::lent::Lent, E: crate::lent::Own>(e_: &E, mut items: crate::lent::SalvoArray<T>, each: &mut dyn FnMut(&E, T)) {
    let mut list: Vec<T> = vec![];
    crate::std_core_list::append_platform_::<T>(&mut list, items);
    crate::std_core_list::drain::<T, E>(e_, list, &mut *each);
}

pub fn slice__TArray_Int_Int_<T: crate::lent::Own>(array: &[T], mut from: i32, mut to: i32) -> &[T] {
    return { let __r_ = crate::index::salvo_range(from, to, (array).len(), "std.core.array:193:12"); &(array)[__r_.0..__r_.1] };
}

pub fn slice__MutTArray_Int_Int_<T: crate::lent::Own>(array: &[T], mut from: i32, mut to: i32) -> (usize, usize) {
    return crate::index::salvo_range(from, to, (array).len(), "std.core.array:198:12");
}

pub fn slice__TArray_<T: crate::lent::Own>(array: &[T]) -> &[T] {
    return { let __r_ = crate::index::salvo_range(0i32, (array.len() as i32), (array).len(), "std.core.array:204:12"); &(array)[__r_.0..__r_.1] };
}

pub fn slice__MutTArray_<T: crate::lent::Own>(array: &[T]) -> (usize, usize) {
    return crate::index::salvo_range(0i32, (array.len() as i32), (array).len(), "std.core.array:209:12");
}

pub fn sort<'i_, T: crate::lent::Own + 'i_>(array: &mut [T], cmp: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>, crate::lent::Ref<'_, T>) -> i32) {
    { let mut __f_ = cmp; crate::index::salvo_sort_by(&mut (array)[..], &mut |__x_, __y_| __f_(crate::lent::LentAt::lend(__x_), crate::lent::LentAt::lend(__y_))) };
}

pub fn reverse<T: crate::lent::Own>(array: &mut [T]) {
    let mut i: i32 = 0i32;
    let mut j: i32 = i32::wrapping_sub((array.len() as i32), 1i32);
    loop {
        if !((i < j)) {
            break;
        };
        crate::index::salvo_swap(&mut (array)[..], i, j, "std.core.array:271:9");
        i = i32::wrapping_add(i, 1i32);
        j = i32::wrapping_sub(j, 1i32);
    }
}

pub fn fill<'i_, T: crate::lent::Own + 'i_>(array: &mut [T], mut value: crate::lent::Ref<'_, T>, copy: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>) -> T) {
    let mut i: i32 = 0i32;
    loop {
        if !((i < (array.len() as i32))) {
            break;
        };
        array[crate::index::SalvoIx(((i) as usize), "std.core.array:290:15")] = copy(value);
        i = i32::wrapping_add(i, 1i32);
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Split<T> {
    pub left: (usize, usize),
    pub right: (usize, usize),
    pub __of_: std::marker::PhantomData<fn() -> (T,)>,
}
crate::lent::lent_by_clone!([T] Split<T>);

pub fn split_at<T: crate::lent::Own>(xs: &mut [T], mut at: i32) -> crate::std_core_array::Split<T> {
    let mut cut: i32 = if (at < 0i32) {
        0i32
    } else if (at > (xs.len() as i32)) {
        (xs.len() as i32)
    } else {
        at
    };
    let __h1__: (usize, usize) = crate::index::salvo_range(0i32, cut, (xs).len(), "std.core.array:335:16");
    let __h2__: (usize, usize) = crate::index::salvo_range(cut, (xs.len() as i32), (xs).len(), "std.core.array:336:17");
    if !(crate::index::salvo_disjoint(&xs[__h1__.0..__h1__.1], &xs[__h2__.0..__h2__.1])) { panic!("salvo: {} at std.core.array:337:5", String::from("the value is not Disjoint(left)")) };
    return crate::std_core_array::Split { left: __h1__, right: __h2__, __of_: std::marker::PhantomData };
}

pub fn to_str<'i_, T: crate::lent::Own + 'i_>(array: &[T], to_str: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>) -> String) -> String {
    let mut out: String = crate::std_core_string::Mut_Str(crate::lent::SalvoArray(vec![String::from("[")]));
    let mut i: i32 = 0i32;
    for mut x in array.iter().cloned() {
        if (i > 0i32) {
            crate::std_core_string::append_platform_(&mut out, &String::from(", "));
        };
        crate::std_core_string::append_platform_(&mut out, &to_str(crate::lent::LentAt::lend(&*&x)));
        i = i32::wrapping_add(i, 1i32);
    }
    crate::std_core_string::append_platform_(&mut out, &String::from("]"));
    return out;
}
