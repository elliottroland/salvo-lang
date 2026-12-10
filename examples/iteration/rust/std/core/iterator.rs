
#[derive(Clone, Debug, PartialEq)]
pub struct Finished {
}
crate::lent::lent_by_clone!([] Finished);

impl crate::wire::__Wire_ for Finished {
    fn __name_() -> String {
        "Finished".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
        })
    }
}

pub fn emitted<T: crate::lent::Lent>(mut value: T) -> T {
    return value;
}

pub fn finished() -> crate::std_core_iterator::Finished {
    return crate::std_core_iterator::Finished {};
}
