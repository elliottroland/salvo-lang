
pub fn disjoint<T: Clone>(a: &T, b: &T) -> bool {
    return !(std::ptr::eq(a, b));
}

pub fn Disjoint_qualifies_<T: Clone>(b: &T, a: &T, disjoint: &mut dyn FnMut(&T, &T) -> bool) -> bool {
    return disjoint(a, b);
}
