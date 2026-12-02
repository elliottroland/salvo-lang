
pub fn NonEmpty_qualifies_<'i_, T: crate::lent::Lent + 'i_>(mut value: crate::lent::Ref<'_, T>, size: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>) -> i32) -> bool {
    return (size(value) > 0i32);
}
