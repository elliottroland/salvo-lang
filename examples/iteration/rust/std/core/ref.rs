
pub fn Disjoint_qualifies_<'i_, T: crate::lent::Own + 'i_>(mut b: crate::lent::Ref<'_, T>, mut a: crate::lent::Ref<'_, T>, disjoint: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>, crate::lent::Ref<'_, T>) -> bool) -> bool {
    return disjoint(a, b);
}
