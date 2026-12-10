
#[derive(Clone, Debug, PartialEq)]
pub struct Checked<T> {
    pub value: T,
}
crate::lent::lent_by_ref!([T] Checked<T>);

impl<T: Clone + 'static + crate::wire::__Wire_> crate::wire::__Wire_ for Checked<T> {
    fn __name_() -> String {
        format!("Checked<{}>", [<T as crate::wire::__Wire_>::__name_()].join(","))
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.value, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            value: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn checked<T: crate::lent::Lent>(mut value: T) -> crate::std_core_checked::Checked<T> {
    return crate::std_core_checked::Checked { value: value };
}

pub fn ignore<T: crate::lent::Own>(mut checked: crate::std_core_checked::Checked<T>) {
}

pub fn detach<T: crate::lent::Lent>(mut checked: crate::std_core_checked::Checked<T>) -> T {
    return checked.value;
}

pub fn to_str<'i_, T: crate::lent::Own + 'i_>(checked: &crate::std_core_checked::Checked<T>, to_str: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>) -> String) -> String {
    return to_str(crate::lent::LentAt::lend(&*&checked.value));
}
