use crate::std_runtime::Token;
use crate::std_runtime_routing::adopt;
use crate::std_runtime::new_pool_of;
use crate::std_runtime_routing::same_actor;


pub fn eq(mut a: usize, mut b: usize) -> bool {
    return crate::std_runtime_routing::same_actor((((a).clone()) as i32), (((b).clone()) as i32));
}

#[derive(Clone, Debug, PartialEq)]
pub struct Mailbox {
    pub capacity: i32,
}
crate::lent::lent_by_clone!([] Mailbox);

impl crate::wire::__Wire_ for Mailbox {
    fn __name_() -> String {
        "Mailbox".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.capacity, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            capacity: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn pool(mut size: i32) -> usize {
    let mut p: i32 = crate::std_runtime::new_pool_of(size, i32::wrapping_neg(1i32));
    crate::std_runtime_routing::adopt(p);
    return ((p) as usize);
}

#[derive(Clone, Debug, PartialEq)]
pub struct Fault {
    pub reason: String,
}
crate::lent::lent_by_clone!([] Fault);

impl crate::wire::__Wire_ for Fault {
    fn __name_() -> String {
        "Fault".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.reason, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            reason: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub trait __Stateless_Faults_: Send + Sync {
    fn faulted(&self, fault: crate::std_core_actor::Fault);
}

pub trait __Stateful_Faults_: Send {
    fn faulted(&mut self, fault: crate::std_core_actor::Fault);
}

pub struct Faults {
    inner: __Inner_Faults_,
}

pub enum __Inner_Faults_ {
    Shared(std::sync::Arc<dyn __Stateless_Faults_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_Faults_>>),
}

impl Clone for Faults {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_Faults_::Shared(h) => __Inner_Faults_::Shared(h.clone()),
            __Inner_Faults_::Locked(h) => __Inner_Faults_::Locked(h.clone()),
        } }
    }
}

impl Faults {
    pub fn shared<__H_: __Stateless_Faults_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Faults_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_Faults_>) -> Self {
        Self { inner: __Inner_Faults_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_Faults_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Faults_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_Faults_>>) -> Self {
        Self { inner: __Inner_Faults_::Locked(inner) }
    }
    pub fn faulted(&self, fault: crate::std_core_actor::Fault) {
        match &self.inner {
            __Inner_Faults_::Shared(h) => h.faulted(fault),
            __Inner_Faults_::Locked(h) => h.lock().unwrap().faulted(fault),
        }
    }
}
crate::lent::lent_by_clone!([] Faults);

#[derive(Clone, Debug, PartialEq)]
pub struct Exit {
    pub reason: String,
}
crate::lent::lent_by_clone!([] Exit);

impl crate::wire::__Wire_ for Exit {
    fn __name_() -> String {
        "Exit".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.reason, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            reason: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn watch(mut target: usize, mut on_exit: crate::scheduler::SalvoReply) {
    let mut __subject__1_: Option<crate::std_runtime::Token> = (on_exit).take_local();
    if __subject__1_.is_some() {
        let mut t = __subject__1_.unwrap();
        crate::std_runtime::watch((((target).clone()) as i32), t);
    };
}

#[derive(Clone, Debug, PartialEq)]
pub struct Idle {
    pub parked_gates: i32,
    pub parked_tokens: i32,
}
crate::lent::lent_by_clone!([] Idle);

impl crate::wire::__Wire_ for Idle {
    fn __name_() -> String {
        "Idle".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.parked_gates, out);
        crate::wire::__Wire_::__enc_(&self.parked_tokens, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            parked_gates: crate::wire::__Wire_::__dec_(r)?,
            parked_tokens: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn on_idle(mut p: usize, mut notify: crate::scheduler::SalvoReply) {
    let mut __subject__1_: Option<crate::std_runtime::Token> = (notify).take_local();
    if __subject__1_.is_some() {
        let mut t = __subject__1_.unwrap();
        crate::std_runtime::on_idle((((p).clone()) as i32), t);
    };
}

#[derive(Clone, Debug, PartialEq)]
pub struct Faults_Faulted {
    pub fault: crate::std_core_actor::Fault,
}
crate::lent::lent_by_clone!([] Faults_Faulted);

impl crate::wire::__Wire_ for Faults_Faulted {
    fn __name_() -> String {
        "Faults.Faulted".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.fault, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            fault: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub enum __Msg_Faults_ {
    Faulted(crate::std_core_actor::Fault),
}
crate::lent::lent_by_ref!([] __Msg_Faults_);

impl crate::wire::__Wire_ for __Msg_Faults_ {
    fn __name_() -> String {
        "__Msg_Faults_".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            __Msg_Faults_::Faulted(__p0_) => {
                crate::wire::__enc_name_("faulted", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
            }
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "faulted" => Some(__Msg_Faults_::Faulted(crate::wire::__Wire_::__dec_(r)?)),
            _ => None,
        }
    }
}

/// [actor-protocol-hash] The canonical hash of `Faults`.
pub const __PROTO_Faults_: &str = "b2ab28f759af3855";

#[derive(Clone)]
pub struct __Stub_Faults_ {
    addr_: usize,
}
crate::lent::lent_by_clone!([] __Stub_Faults_);

impl __Stub_Faults_ {
    pub fn new(addr_: usize) -> Self {
        Self {
            addr_
        }
    }
}

impl crate::std_core_actor::__Stateless_Faults_ for __Stub_Faults_ {
    fn faulted(&self, fault: crate::std_core_actor::Fault) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::std_core_actor::__Msg_Faults_::Faulted(fault), crate::std_core_actor::__PROTO_Faults_);
    }
}
