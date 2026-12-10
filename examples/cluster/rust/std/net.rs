use crate::std_core_bytes::Bytes;
use crate::std_time::Duration;
use crate::std_core_iterator::Finished;
use crate::std_core_list::List__T_TArray_;
use crate::std_core_map::Map;
use crate::std_core_map::MapKeyIter;
use crate::std_core_map::Mut_Map_platform_;
use crate::std_core_set::Mut_Set_platform_;
use crate::std_runtime_routing::RemoteRef;
use crate::std_core_set::Set;
use crate::std_core_map::contains_key_platform_;
use crate::std_core_set::contains_platform_;
use crate::std_runtime_routing::control_frame;
use crate::std_core_actor::eq;
use crate::std_core_map::get_platform_;
use crate::std_runtime_routing::here_node;
use crate::std_runtime_routing::identity;
use crate::std_core_map::keys;
use crate::std_runtime_routing::local_protocols;
use crate::std_core_compare::mix_hash;
use crate::std_core_map::next__MapKeyIter_;
use crate::std_runtime_routing::outbound_bound;
use crate::std_core_actor::pool;
use crate::std_core_map::put_platform_;
use crate::std_core_list::remove_at_platform_;
use crate::std_core_list::size_platform_;


#[derive(Clone, Debug, PartialEq)]
pub struct NodeEndpoint {
    pub host: String,
    pub port: i32,
}
crate::lent::lent_by_clone!([] NodeEndpoint);

impl crate::wire::__Wire_ for NodeEndpoint {
    fn __name_() -> String {
        "NodeEndpoint".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.host, out);
        crate::wire::__Wire_::__enc_(&self.port, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            host: crate::wire::__Wire_::__dec_(r)?,
            port: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn to_str__NodeEndpoint_(e: &crate::std_net::NodeEndpoint) -> String {
    return format!("{}:{}", e.host, e.port);
}

#[derive(Clone, Debug, PartialEq)]
pub struct Unreachable {
    pub to: crate::std_net::NodeEndpoint,
}
crate::lent::lent_by_clone!([] Unreachable);

impl crate::wire::__Wire_ for Unreachable {
    fn __name_() -> String {
        "Unreachable".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.to, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            to: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct WireFailed {
    pub to: crate::std_net::NodeEndpoint,
    pub reason: String,
}
crate::lent::lent_by_clone!([] WireFailed);

impl crate::wire::__Wire_ for WireFailed {
    fn __name_() -> String {
        "WireFailed".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.to, out);
        crate::wire::__Wire_::__enc_(&self.reason, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            to: crate::wire::__Wire_::__dec_(r)?,
            reason: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum NetError {
    Unreachable(crate::std_net::Unreachable),
    WireFailed(crate::std_net::WireFailed),
}
crate::lent::lent_by_clone!([] NetError);

impl crate::wire::__Wire_ for NetError {
    fn __arm_(&self) -> Option<String> {
        Some(match self {
            NetError::Unreachable(_) => "Unreachable",
            NetError::WireFailed(_) => "WireFailed",
        }.to_string())
    }
    fn __name_() -> String {
        "NetError".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            NetError::Unreachable(v) => {
                crate::wire::__enc_name_("Unreachable", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            NetError::WireFailed(v) => {
                crate::wire::__enc_name_("WireFailed", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "Unreachable" => Some(NetError::Unreachable(crate::wire::__Wire_::__dec_(r)?)),
            "WireFailed" => Some(NetError::WireFailed(crate::wire::__Wire_::__dec_(r)?)),
            _ => None,
        }
    }
}

/// Factories for the host: one per arm of the union [platform-factory].
impl NetError {
    pub fn unreachable(value: crate::std_net::Unreachable) -> Self {
        crate::std_net::NetError::Unreachable(value)
    }
    pub fn wire_failed(value: crate::std_net::WireFailed) -> Self {
        crate::std_net::NetError::WireFailed(value)
    }
}

pub fn to_str__NetError_(e: &crate::std_net::NetError) -> String {
    return if matches!(e, crate::std_net::NetError::Unreachable(_)) {
        let mut e__1_ = match &e { crate::std_net::NetError::Unreachable(__v_) => __v_, _ => unreachable!() };
        return format!("unreachable: {}", crate::std_net::to_str__NodeEndpoint_(&e__1_.to));
    } else if matches!(e, crate::std_net::NetError::WireFailed(_)) {
        let mut e__2_ = match &e { crate::std_net::NetError::WireFailed(__v_) => __v_, _ => unreachable!() };
        return format!("wire failed to {}: {}", crate::std_net::to_str__NodeEndpoint_(&e__2_.to), e__2_.reason);
    } else {
        panic!("salvo: unhandled union arm at std.net:191:5");
    };
}

pub trait __Stateless_Inbound_: Send + Sync {
    fn receive_frame(&self, from: crate::std_net::NodeEndpoint, frame: crate::std_core_bytes::Bytes);
}

pub trait __Stateful_Inbound_: Send {
    fn receive_frame(&mut self, from: crate::std_net::NodeEndpoint, frame: crate::std_core_bytes::Bytes);
}

pub struct Inbound {
    inner: __Inner_Inbound_,
}

pub enum __Inner_Inbound_ {
    Shared(std::sync::Arc<dyn __Stateless_Inbound_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_Inbound_>>),
}

impl Clone for Inbound {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_Inbound_::Shared(h) => __Inner_Inbound_::Shared(h.clone()),
            __Inner_Inbound_::Locked(h) => __Inner_Inbound_::Locked(h.clone()),
        } }
    }
}

impl Inbound {
    pub fn shared<__H_: __Stateless_Inbound_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Inbound_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_Inbound_>) -> Self {
        Self { inner: __Inner_Inbound_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_Inbound_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Inbound_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_Inbound_>>) -> Self {
        Self { inner: __Inner_Inbound_::Locked(inner) }
    }
    pub fn receive_frame(&self, from: crate::std_net::NodeEndpoint, frame: crate::std_core_bytes::Bytes) {
        match &self.inner {
            __Inner_Inbound_::Shared(h) => h.receive_frame(from, frame),
            __Inner_Inbound_::Locked(h) => h.lock().unwrap().receive_frame(from, frame),
        }
    }
}
crate::lent::lent_by_clone!([] Inbound);

pub trait __Stateless_Transport_: Send + Sync {
    fn listen(&self, at: &crate::std_net::NodeEndpoint, sink: usize) -> crate::std_core_result::Result<(), crate::std_net::NetError>;
    fn unlisten(&self, at: &crate::std_net::NodeEndpoint);
    fn deliver(&self, to: &crate::std_net::NodeEndpoint, frame: crate::std_core_bytes::Bytes) -> crate::std_core_result::Result<(), crate::std_net::NetError>;
    fn local_endpoint(&self) -> crate::std_net::NodeEndpoint;
}

pub trait __Stateful_Transport_: Send {
    fn listen(&mut self, at: &crate::std_net::NodeEndpoint, sink: usize) -> crate::std_core_result::Result<(), crate::std_net::NetError>;
    fn unlisten(&mut self, at: &crate::std_net::NodeEndpoint);
    fn deliver(&mut self, to: &crate::std_net::NodeEndpoint, frame: crate::std_core_bytes::Bytes) -> crate::std_core_result::Result<(), crate::std_net::NetError>;
    fn local_endpoint(&mut self) -> crate::std_net::NodeEndpoint;
}

pub struct Transport {
    inner: __Inner_Transport_,
}

pub enum __Inner_Transport_ {
    Shared(std::sync::Arc<dyn __Stateless_Transport_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_Transport_>>),
}

impl Clone for Transport {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_Transport_::Shared(h) => __Inner_Transport_::Shared(h.clone()),
            __Inner_Transport_::Locked(h) => __Inner_Transport_::Locked(h.clone()),
        } }
    }
}

impl Transport {
    pub fn shared<__H_: __Stateless_Transport_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Transport_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_Transport_>) -> Self {
        Self { inner: __Inner_Transport_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_Transport_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Transport_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_Transport_>>) -> Self {
        Self { inner: __Inner_Transport_::Locked(inner) }
    }
    pub fn listen(&self, at: &crate::std_net::NodeEndpoint, sink: usize) -> crate::std_core_result::Result<(), crate::std_net::NetError> {
        match &self.inner {
            __Inner_Transport_::Shared(h) => h.listen(at, sink),
            __Inner_Transport_::Locked(h) => h.lock().unwrap().listen(at, sink),
        }
    }
    pub fn unlisten(&self, at: &crate::std_net::NodeEndpoint) {
        match &self.inner {
            __Inner_Transport_::Shared(h) => h.unlisten(at),
            __Inner_Transport_::Locked(h) => h.lock().unwrap().unlisten(at),
        }
    }
    pub fn deliver(&self, to: &crate::std_net::NodeEndpoint, frame: crate::std_core_bytes::Bytes) -> crate::std_core_result::Result<(), crate::std_net::NetError> {
        match &self.inner {
            __Inner_Transport_::Shared(h) => h.deliver(to, frame),
            __Inner_Transport_::Locked(h) => h.lock().unwrap().deliver(to, frame),
        }
    }
    pub fn local_endpoint(&self) -> crate::std_net::NodeEndpoint {
        match &self.inner {
            __Inner_Transport_::Shared(h) => h.local_endpoint(),
            __Inner_Transport_::Locked(h) => h.lock().unwrap().local_endpoint(),
        }
    }
}
crate::lent::lent_by_clone!([] Transport);

/// The adapter a `use` of a platform handler of `Transport` constructs [platform-abi].
pub struct __Platform_Transport_<T>(pub T);
crate::lent::lent_by_ref!([T] __Platform_Transport_<T>);

/// What a `threadsafe platform handler` of `Transport` implements [platform-abi].
pub trait TransportPlatformSync: Send + Sync {
    fn listen(&self, at: &crate::std_net::NodeEndpoint, sink: usize) -> crate::std_core_result::Result<(), crate::std_net::NetError>;
    fn unlisten(&self, at: &crate::std_net::NodeEndpoint);
    fn deliver(&self, to: &crate::std_net::NodeEndpoint, frame: crate::std_core_bytes::Bytes) -> crate::std_core_result::Result<(), crate::std_net::NetError>;
    fn local_endpoint(&self) -> crate::std_net::NodeEndpoint;
}

impl<T: TransportPlatformSync> __Stateless_Transport_ for __Platform_Transport_<T> {
    fn listen(&self, at: &crate::std_net::NodeEndpoint, sink: usize) -> crate::std_core_result::Result<(), crate::std_net::NetError> {
        self.0.listen(at, sink)
    }
    fn unlisten(&self, at: &crate::std_net::NodeEndpoint) {
        self.0.unlisten(at)
    }
    fn deliver(&self, to: &crate::std_net::NodeEndpoint, frame: crate::std_core_bytes::Bytes) -> crate::std_core_result::Result<(), crate::std_net::NetError> {
        self.0.deliver(to, frame)
    }
    fn local_endpoint(&self) -> crate::std_net::NodeEndpoint {
        self.0.local_endpoint()
    }
}

/// Factories for the host: one per arm of the union [platform-factory].
pub struct Listen;

impl Listen {
    pub fn ok(value: ()) -> crate::std_core_result::Result<(), crate::std_net::NetError> {
        crate::std_core_result::Result::Ok(value)
    }
    pub fn err(value: crate::std_net::NetError) -> crate::std_core_result::Result<(), crate::std_net::NetError> {
        crate::std_core_result::Result::Err(value)
    }
}

/// Factories for the host: one per arm of the union [platform-factory].
pub struct Deliver;

impl Deliver {
    pub fn ok(value: ()) -> crate::std_core_result::Result<(), crate::std_net::NetError> {
        crate::std_core_result::Result::Ok(value)
    }
    pub fn err(value: crate::std_net::NetError) -> crate::std_core_result::Result<(), crate::std_net::NetError> {
        crate::std_core_result::Result::Err(value)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NodeId {
    pub value: i64,
}
crate::lent::lent_by_clone!([] NodeId);

impl crate::wire::__Wire_ for NodeId {
    fn __name_() -> String {
        "NodeId".to_string()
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

pub fn this_node() -> crate::std_net::NodeId {
    return crate::std_net::NodeId { value: crate::std_runtime_routing::here_node() };
}

pub fn new_node() -> crate::std_net::NodeId {
    return crate::std_net::NodeId { value: crate::std_runtime_routing::new_node() };
}

pub fn pool_at(node: &crate::std_net::NodeId, mut size: i32) -> usize {
    return ((crate::std_runtime_routing::pool_at(node.value, size)) as usize);
}

pub fn add_route(node: &crate::std_net::NodeId, at: &crate::std_net::NodeEndpoint) {
    crate::std_runtime_routing::route(node.value, { let __enc_: crate::std_net::NodeEndpoint = (at).clone(); crate::wire::salvo_encode(&__enc_) });
}

pub fn route_frames(mut out: usize) {
    crate::std_net::bind_outbound_platform_(crate::std_runtime_routing::here_node(), (((out).clone()) as i32), |__a0_: i32, __a1_: &crate::std_core_bytes::Bytes, __a2_: crate::std_core_bytes::Bytes| crate::std_net::forward_frame(__a0_, __a1_, __a2_));
    crate::std_runtime_routing::outbound_bound();
}

pub fn forward_frame(mut out: i32, to: &crate::std_core_bytes::Bytes, mut frame: crate::std_core_bytes::Bytes) {
    let mut __subject__1_: Option<crate::std_net::NodeEndpoint> = crate::wire::salvo_decode::<crate::std_net::NodeEndpoint>(&to);
    if __subject__1_.is_some() {
        let mut ep = __subject__1_.unwrap();
        let mut sending: usize = ((out) as usize);
        crate::scheduler::salvo_send_wire(sending, crate::std_net::__Msg_Outbound_::SendFrame(ep, frame), crate::std_net::__PROTO_Outbound_);
    };
}

pub fn bind_outbound_platform_(mut node: i64, mut out: i32, hook: fn(i32, &crate::std_core_bytes::Bytes, crate::std_core_bytes::Bytes)) {
    crate::platform_std_net::bind_outbound(node, out, hook)
}

pub fn deliver_frame(data: &crate::std_core_bytes::Bytes) -> bool {
    return crate::std_runtime_routing::deliver(data);
}

pub fn credits(mut a: usize) -> Option<i32> {
    let mut c: Option<i32> = crate::std_runtime_routing::credits((((a).clone()) as i32));
    if c.is_none() {
        return None;
    };
    let mut c__1_ = c.unwrap();
    if (c__1_ < 0i32) {
        return Some(0i32);
    };
    let mut c__2_ = c.unwrap();
    return Some(c__2_);
}

pub trait __Stateless_Outbound_: Send + Sync {
    fn send_frame(&self, to: crate::std_net::NodeEndpoint, frame: crate::std_core_bytes::Bytes);
}

pub trait __Stateful_Outbound_: Send {
    fn send_frame(&mut self, to: crate::std_net::NodeEndpoint, frame: crate::std_core_bytes::Bytes);
}

pub struct Outbound {
    inner: __Inner_Outbound_,
}

pub enum __Inner_Outbound_ {
    Shared(std::sync::Arc<dyn __Stateless_Outbound_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_Outbound_>>),
}

impl Clone for Outbound {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_Outbound_::Shared(h) => __Inner_Outbound_::Shared(h.clone()),
            __Inner_Outbound_::Locked(h) => __Inner_Outbound_::Locked(h.clone()),
        } }
    }
}

impl Outbound {
    pub fn shared<__H_: __Stateless_Outbound_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Outbound_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_Outbound_>) -> Self {
        Self { inner: __Inner_Outbound_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_Outbound_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Outbound_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_Outbound_>>) -> Self {
        Self { inner: __Inner_Outbound_::Locked(inner) }
    }
    pub fn send_frame(&self, to: crate::std_net::NodeEndpoint, frame: crate::std_core_bytes::Bytes) {
        match &self.inner {
            __Inner_Outbound_::Shared(h) => h.send_frame(to, frame),
            __Inner_Outbound_::Locked(h) => h.lock().unwrap().send_frame(to, frame),
        }
    }
}
crate::lent::lent_by_clone!([] Outbound);

pub struct Sending {
    __dep0_: crate::std_net::Transport,
    pub __mailbox_capacity_: i32,
    __addr_: Option<usize>,
    __parked_: std::collections::HashMap<u64, __Cont_Sending_>,
}
crate::lent::lent_by_ref!([] Sending);

impl Sending {
    pub fn new(__dep0_: crate::std_net::Transport) -> Self {
        Self {
            __dep0_,
            __mailbox_capacity_: 256i32,
            __addr_: None,
            __parked_: std::collections::HashMap::new()
        }
    }
}

impl crate::std_net::__Stateless_Outbound_ for Sending {
    fn send_frame(&self, to: crate::std_net::NodeEndpoint, frame: crate::std_core_bytes::Bytes) {
        let mut _sent: crate::std_core_result::Result<(), crate::std_net::NetError> = self.__dep0_.deliver(&to, frame);
    }
}

pub struct __Actor_Sending_ {
    handler: Sending,
}

impl __Actor_Sending_ {
    pub fn new(handler: Sending) -> Self {
        Self { handler }
    }
}

impl crate::scheduler::SalvoActor for __Actor_Sending_ {
    fn handle(&mut self, _ctx: &crate::scheduler::SalvoCtx, msg: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let msg = *msg.downcast::<crate::std_net::__Msg_Outbound_>().expect("message of this protocol");
        crate::std_net::__dispatch_Sending_Outbound_(&mut self.handler, msg);
    }

    fn resume(&mut self, _ctx: &crate::scheduler::SalvoCtx, slot: u64, value: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let Some(__cont_) = self.handler.__parked_.remove(&slot) else {
            return; // a reply whose continuation is gone: nothing to run
        };
        match __cont_ {
            __Cont_Sending_::SendFrame(to) => crate::std_net::__dispatch_Sending_Outbound_(&mut self.handler, crate::std_net::__Msg_Outbound_::SendFrame(to, *value.downcast::<crate::std_core_bytes::Bytes>().expect("the awaited answer"))),
        }
    }

    fn decode_reply(&self, slot: u64, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
        match self.handler.__parked_.get(&slot)? {
            __Cont_Sending_::SendFrame{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<crate::std_core_bytes::Bytes>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
        }
    }
}

pub const __DECODE_Sending_: Option<crate::scheduler::MsgDecoder> = Some(__decode_msg_Sending_);
fn __decode_msg_Sending_(proto: &str, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
    if proto == crate::std_net::__PROTO_Outbound_ {
        return crate::wire::salvo_decode::<crate::std_net::__Msg_Outbound_>(payload).map(|__m_| std::boxed::Box::new(__m_) as crate::scheduler::SalvoMsg);
    }
    None
}

pub struct Receiving {
    pub __mailbox_capacity_: i32,
    __addr_: Option<usize>,
    __parked_: std::collections::HashMap<u64, __Cont_Receiving_>,
}
crate::lent::lent_by_ref!([] Receiving);

impl Receiving {
    pub fn new() -> Self {
        Self {
            __mailbox_capacity_: 256i32,
            __addr_: None,
            __parked_: std::collections::HashMap::new()
        }
    }
}

impl crate::std_net::__Stateless_Inbound_ for Receiving {
    fn receive_frame(&self, from: crate::std_net::NodeEndpoint, frame: crate::std_core_bytes::Bytes) {
        let mut _delivered: bool = crate::std_net::deliver_frame(&frame);
    }
}

pub struct __Actor_Receiving_ {
    handler: Receiving,
}

impl __Actor_Receiving_ {
    pub fn new(handler: Receiving) -> Self {
        Self { handler }
    }
}

impl crate::scheduler::SalvoActor for __Actor_Receiving_ {
    fn handle(&mut self, _ctx: &crate::scheduler::SalvoCtx, msg: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let msg = *msg.downcast::<crate::std_net::__Msg_Inbound_>().expect("message of this protocol");
        crate::std_net::__dispatch_Receiving_Inbound_(&mut self.handler, msg);
    }

    fn resume(&mut self, _ctx: &crate::scheduler::SalvoCtx, slot: u64, value: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let Some(__cont_) = self.handler.__parked_.remove(&slot) else {
            return; // a reply whose continuation is gone: nothing to run
        };
        match __cont_ {
            __Cont_Receiving_::ReceiveFrame(from) => crate::std_net::__dispatch_Receiving_Inbound_(&mut self.handler, crate::std_net::__Msg_Inbound_::ReceiveFrame(from, *value.downcast::<crate::std_core_bytes::Bytes>().expect("the awaited answer"))),
        }
    }

    fn decode_reply(&self, slot: u64, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
        match self.handler.__parked_.get(&slot)? {
            __Cont_Receiving_::ReceiveFrame{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<crate::std_core_bytes::Bytes>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
        }
    }
}

pub const __DECODE_Receiving_: Option<crate::scheduler::MsgDecoder> = Some(__decode_msg_Receiving_);
fn __decode_msg_Receiving_(proto: &str, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
    if proto == crate::std_net::__PROTO_Inbound_ {
        return crate::wire::salvo_decode::<crate::std_net::__Msg_Inbound_>(payload).map(|__m_| std::boxed::Box::new(__m_) as crate::scheduler::SalvoMsg);
    }
    None
}

pub fn connected() -> bool {
    return crate::std_runtime_routing::connected();
}

pub fn connect__NodeEndpoint_(transport_: &crate::std_net::Transport, mut me: crate::std_net::NodeEndpoint) -> bool {
    return crate::std_net::connect__NodeEndpoint_Pool_(transport_, me, crate::std_core_actor::pool(1i32));
}

pub fn connect__NodeEndpoint_Pool_(transport_: &crate::std_net::Transport, mut me: crate::std_net::NodeEndpoint, mut on: usize) -> bool {
    if crate::std_net::connected() {
        return false;
    };
    let mut sending: usize = ({ let __h_ = crate::std_net::Sending::new(transport_.clone()); let __cap_ = __h_.__mailbox_capacity_; let __a_ = crate::scheduler::salvo_spawn(on, __cap_ as usize, std::boxed::Box::new(crate::std_net::__Actor_Sending_::new(__h_)), crate::std_net::__DECODE_Sending_); __a_ });
    let mut receiving: usize = ({ let __h_ = crate::std_net::Receiving::new(); let __cap_ = __h_.__mailbox_capacity_; let __a_ = crate::scheduler::salvo_spawn(on, __cap_ as usize, std::boxed::Box::new(crate::std_net::__Actor_Receiving_::new(__h_)), crate::std_net::__DECODE_Receiving_); __a_ });
    crate::std_net::route_frames(sending);
    let mut _listening: crate::std_core_result::Result<(), crate::std_net::NetError> = transport_.listen(&(me).clone(), receiving);
    crate::std_net::add_route(&crate::std_net::this_node(), &me);
    return true;
}

#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub id: crate::std_net::NodeId,
    pub at: crate::std_net::NodeEndpoint,
}
crate::lent::lent_by_clone!([] Node);

impl crate::wire::__Wire_ for Node {
    fn __name_() -> String {
        "Node".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.id, out);
        crate::wire::__Wire_::__enc_(&self.at, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            id: crate::wire::__Wire_::__dec_(r)?,
            at: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub trait __Stateless_NodeGroup_: Send + Sync {
    fn members(&self, out: crate::scheduler::SalvoReply);
    fn subscribe(&self, w: usize);
    fn leave(&self);
}

pub trait __Stateful_NodeGroup_: Send {
    fn members(&mut self, out: crate::scheduler::SalvoReply);
    fn subscribe(&mut self, w: usize);
    fn leave(&mut self);
}

pub struct NodeGroup {
    inner: __Inner_NodeGroup_,
}

pub enum __Inner_NodeGroup_ {
    Shared(std::sync::Arc<dyn __Stateless_NodeGroup_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_NodeGroup_>>),
}

impl Clone for NodeGroup {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_NodeGroup_::Shared(h) => __Inner_NodeGroup_::Shared(h.clone()),
            __Inner_NodeGroup_::Locked(h) => __Inner_NodeGroup_::Locked(h.clone()),
        } }
    }
}

impl NodeGroup {
    pub fn shared<__H_: __Stateless_NodeGroup_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_NodeGroup_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_NodeGroup_>) -> Self {
        Self { inner: __Inner_NodeGroup_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_NodeGroup_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_NodeGroup_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_NodeGroup_>>) -> Self {
        Self { inner: __Inner_NodeGroup_::Locked(inner) }
    }
    pub fn members(&self, out: crate::scheduler::SalvoReply) {
        match &self.inner {
            __Inner_NodeGroup_::Shared(h) => h.members(out),
            __Inner_NodeGroup_::Locked(h) => h.lock().unwrap().members(out),
        }
    }
    pub fn subscribe(&self, w: usize) {
        match &self.inner {
            __Inner_NodeGroup_::Shared(h) => h.subscribe(w),
            __Inner_NodeGroup_::Locked(h) => h.lock().unwrap().subscribe(w),
        }
    }
    pub fn leave(&self) {
        match &self.inner {
            __Inner_NodeGroup_::Shared(h) => h.leave(),
            __Inner_NodeGroup_::Locked(h) => h.lock().unwrap().leave(),
        }
    }
}
crate::lent::lent_by_clone!([] NodeGroup);

pub trait __Stateless_NodeGroupWatcher_: Send + Sync {
    fn joined(&self, n: crate::std_net::Node);
    fn left(&self, n: crate::std_net::Node, why: String);
}

pub trait __Stateful_NodeGroupWatcher_: Send {
    fn joined(&mut self, n: crate::std_net::Node);
    fn left(&mut self, n: crate::std_net::Node, why: String);
}

pub struct NodeGroupWatcher {
    inner: __Inner_NodeGroupWatcher_,
}

pub enum __Inner_NodeGroupWatcher_ {
    Shared(std::sync::Arc<dyn __Stateless_NodeGroupWatcher_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_NodeGroupWatcher_>>),
}

impl Clone for NodeGroupWatcher {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_NodeGroupWatcher_::Shared(h) => __Inner_NodeGroupWatcher_::Shared(h.clone()),
            __Inner_NodeGroupWatcher_::Locked(h) => __Inner_NodeGroupWatcher_::Locked(h.clone()),
        } }
    }
}

impl NodeGroupWatcher {
    pub fn shared<__H_: __Stateless_NodeGroupWatcher_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_NodeGroupWatcher_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_NodeGroupWatcher_>) -> Self {
        Self { inner: __Inner_NodeGroupWatcher_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_NodeGroupWatcher_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_NodeGroupWatcher_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_NodeGroupWatcher_>>) -> Self {
        Self { inner: __Inner_NodeGroupWatcher_::Locked(inner) }
    }
    pub fn joined(&self, n: crate::std_net::Node) {
        match &self.inner {
            __Inner_NodeGroupWatcher_::Shared(h) => h.joined(n),
            __Inner_NodeGroupWatcher_::Locked(h) => h.lock().unwrap().joined(n),
        }
    }
    pub fn left(&self, n: crate::std_net::Node, why: String) {
        match &self.inner {
            __Inner_NodeGroupWatcher_::Shared(h) => h.left(n, why),
            __Inner_NodeGroupWatcher_::Locked(h) => h.lock().unwrap().left(n, why),
        }
    }
}
crate::lent::lent_by_clone!([] NodeGroupWatcher);

#[derive(Clone, Debug, PartialEq)]
pub struct Hello {
    pub group: String,
    pub at: crate::std_net::NodeEndpoint,
    pub protocols: Vec<(String, String)>,
}
crate::lent::lent_by_clone!([] Hello);

impl crate::wire::__Wire_ for Hello {
    fn __name_() -> String {
        "Hello".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.group, out);
        crate::wire::__Wire_::__enc_(&self.at, out);
        crate::wire::__Wire_::__enc_(&self.protocols, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            group: crate::wire::__Wire_::__dec_(r)?,
            at: crate::wire::__Wire_::__dec_(r)?,
            protocols: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Ack {
    pub group: String,
    pub at: crate::std_net::NodeEndpoint,
    pub protocols: Vec<(String, String)>,
}
crate::lent::lent_by_clone!([] Ack);

impl crate::wire::__Wire_ for Ack {
    fn __name_() -> String {
        "Ack".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.group, out);
        crate::wire::__Wire_::__enc_(&self.at, out);
        crate::wire::__Wire_::__enc_(&self.protocols, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            group: crate::wire::__Wire_::__dec_(r)?,
            at: crate::wire::__Wire_::__dec_(r)?,
            protocols: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Leaving {
}
crate::lent::lent_by_clone!([] Leaving);

impl crate::wire::__Wire_ for Leaving {
    fn __name_() -> String {
        "Leaving".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Intro {
    pub peers: Vec<crate::std_net::NodeEndpoint>,
}
crate::lent::lent_by_clone!([] Intro);

impl crate::wire::__Wire_ for Intro {
    fn __name_() -> String {
        "Intro".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.peers, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            peers: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Handshake {
    Hello(crate::std_net::Hello),
    Ack(crate::std_net::Ack),
    Leaving(crate::std_net::Leaving),
    Intro(crate::std_net::Intro),
}
crate::lent::lent_by_clone!([] Handshake);

impl crate::wire::__Wire_ for Handshake {
    fn __arm_(&self) -> Option<String> {
        Some(match self {
            Handshake::Hello(_) => "Hello",
            Handshake::Ack(_) => "Ack",
            Handshake::Leaving(_) => "Leaving",
            Handshake::Intro(_) => "Intro",
        }.to_string())
    }
    fn __name_() -> String {
        "Handshake".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            Handshake::Hello(v) => {
                crate::wire::__enc_name_("Hello", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            Handshake::Ack(v) => {
                crate::wire::__enc_name_("Ack", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            Handshake::Leaving(v) => {
                crate::wire::__enc_name_("Leaving", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            Handshake::Intro(v) => {
                crate::wire::__enc_name_("Intro", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "Hello" => Some(Handshake::Hello(crate::wire::__Wire_::__dec_(r)?)),
            "Ack" => Some(Handshake::Ack(crate::wire::__Wire_::__dec_(r)?)),
            "Leaving" => Some(Handshake::Leaving(crate::wire::__Wire_::__dec_(r)?)),
            "Intro" => Some(Handshake::Intro(crate::wire::__Wire_::__dec_(r)?)),
            _ => None,
        }
    }
}

pub fn send_control(to: &crate::std_net::NodeId, channel: &str, mut payload: crate::std_core_bytes::Bytes) {
    crate::std_runtime_routing::send_control(to.value, (channel).to_string(), payload);
}

pub fn node_left(node: &crate::std_net::NodeId) {
    crate::std_runtime_routing::node_left(node.value);
}

pub fn set_peer_protocols(node: &crate::std_net::NodeId, table: &Vec<(String, String)>) {
    crate::std_runtime_routing::set_peer_protocols(node.value, (table).clone());
}

pub fn peer_protocol(node: &crate::std_net::NodeId, protocol: &str) -> Option<String> {
    return crate::std_runtime_routing::peer_protocol(node.value, protocol);
}

pub fn hello_frame(transport_: &crate::std_net::Transport, group: &str) -> crate::std_core_bytes::Bytes {
    let mut hello: crate::std_net::Handshake = crate::std_net::Handshake::Hello(crate::std_net::Hello { group: (group).to_string(), at: transport_.local_endpoint(), protocols: crate::std_runtime_routing::local_protocols() });
    return crate::std_runtime_routing::control_frame(String::from(""), crate::wire::salvo_encode(&hello));
}

#[derive(Clone, Debug, PartialEq)]
pub struct PeerHello {
    pub node: crate::std_net::NodeId,
    pub at: crate::std_net::NodeEndpoint,
}
crate::lent::lent_by_clone!([] PeerHello);

impl crate::wire::__Wire_ for PeerHello {
    fn __name_() -> String {
        "PeerHello".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.node, out);
        crate::wire::__Wire_::__enc_(&self.at, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            node: crate::wire::__Wire_::__dec_(r)?,
            at: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PeerGone {
    pub node: crate::std_net::NodeId,
}
crate::lent::lent_by_clone!([] PeerGone);

impl crate::wire::__Wire_ for PeerGone {
    fn __name_() -> String {
        "PeerGone".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.node, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            node: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PeerIntro {
    pub peers: Vec<crate::std_net::NodeEndpoint>,
}
crate::lent::lent_by_clone!([] PeerIntro);

impl crate::wire::__Wire_ for PeerIntro {
    fn __name_() -> String {
        "PeerIntro".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.peers, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            peers: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn handshake(transport_: &crate::std_net::Transport, group: &str, mut from: crate::std_net::NodeId, mut data: crate::std_core_bytes::Bytes) -> Option<crate::std_net::HandshakeReply> {
    let mut msg: Option<crate::std_net::Handshake> = crate::wire::salvo_decode::<crate::std_net::Handshake>(&data);
    return if matches!(msg, Some(crate::std_net::Handshake::Hello(_))) {
        let mut msg__1_ = match &msg { Some(crate::std_net::Handshake::Hello(__v_)) => __v_, _ => unreachable!() };
        if !((&msg__1_.group[..] == &group[..])) {
            return None;
        };
        crate::std_net::add_route(&(from).clone(), &(msg__1_.at).clone());
        crate::std_net::set_peer_protocols(&(from).clone(), &(msg__1_.protocols).clone());
        let mut ack: crate::std_net::Handshake = crate::std_net::Handshake::Ack(crate::std_net::Ack { group: (group).to_string(), at: transport_.local_endpoint(), protocols: crate::std_runtime_routing::local_protocols() });
        crate::std_net::send_control(&(from).clone(), &String::from(""), crate::wire::salvo_encode(&ack));
        return Some(crate::std_net::HandshakeReply::PeerHello(crate::std_net::PeerHello { node: from, at: (msg__1_.at).clone() }));
    } else if matches!(msg, Some(crate::std_net::Handshake::Ack(_))) {
        let mut msg__2_ = match &msg { Some(crate::std_net::Handshake::Ack(__v_)) => __v_, _ => unreachable!() };
        if !((&msg__2_.group[..] == &group[..])) {
            return None;
        };
        crate::std_net::add_route(&(from).clone(), &(msg__2_.at).clone());
        crate::std_net::set_peer_protocols(&(from).clone(), &(msg__2_.protocols).clone());
        return Some(crate::std_net::HandshakeReply::PeerHello(crate::std_net::PeerHello { node: from, at: (msg__2_.at).clone() }));
    } else if matches!(msg, Some(crate::std_net::Handshake::Leaving(_))) {
        let mut msg__3_ = match &msg { Some(crate::std_net::Handshake::Leaving(__v_)) => __v_, _ => unreachable!() };
        crate::std_net::node_left(&(from).clone());
        return Some(crate::std_net::HandshakeReply::PeerGone(crate::std_net::PeerGone { node: from }));
    } else if matches!(msg, Some(crate::std_net::Handshake::Intro(_))) {
        let mut msg__4_ = match &msg { Some(crate::std_net::Handshake::Intro(__v_)) => __v_, _ => unreachable!() };
        return Some(crate::std_net::HandshakeReply::PeerIntro(crate::std_net::PeerIntro { peers: (msg__4_.peers).clone() }));
    } else if msg.is_none() {
        return None;
    } else {
        panic!("salvo: unhandled union arm at std.net:761:5");
    };
}

pub fn introduce(node: &crate::std_net::NodeId, peers: &Vec<crate::std_net::NodeEndpoint>) {
    let mut intro: crate::std_net::Handshake = crate::std_net::Handshake::Intro(crate::std_net::Intro { peers: (peers).clone() });
    crate::std_net::send_control(&(node).clone(), &String::from(""), crate::wire::salvo_encode(&intro));
}

pub fn leave_group(known: &crate::std_core_map::Map<crate::std_net::NodeId, crate::std_net::Node>) {
    let mut __pass__1_: crate::std_core_map::MapKeyIter<crate::std_net::NodeId> = crate::std_core_map::keys::<crate::std_net::NodeId, crate::std_net::Node>(known);
    loop {
        let mut __step__2_: crate::unions::Union2<crate::std_net::NodeId, crate::std_core_iterator::Finished> = crate::std_core_map::next__MapKeyIter_(&mut __pass__1_);
        if matches!(__step__2_, crate::unions::Union2::U1(_)) {
            let mut __emitted__3_ = match __step__2_ { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
            let mut id: crate::std_net::NodeId = __emitted__3_;
            let mut leaving: crate::std_net::Handshake = crate::std_net::Handshake::Leaving(crate::std_net::Leaving {});
            crate::std_net::send_control(&(id).clone(), &String::from(""), crate::wire::salvo_encode(&leaving));
        } else {
            break;
        };
    }
}

pub struct StaticNodeGroup {
    name: String,
    all: Vec<crate::std_net::NodeEndpoint>,
    __dep0_: crate::std_net::Transport,
    known: crate::std_core_map::Map<crate::std_net::NodeId, crate::std_net::Node>,
    watchers: Vec<usize>,
    pub __mailbox_capacity_: i32,
    __addr_: Option<usize>,
    __parked_: std::collections::HashMap<u64, __Cont_StaticNodeGroup_>,
}
crate::lent::lent_by_ref!([] StaticNodeGroup);

impl StaticNodeGroup {
    pub fn new(name: String, all: Vec<crate::std_net::NodeEndpoint>, __dep0_: crate::std_net::Transport) -> Self {
        Self {
            name: name.clone(),
            all: all.clone(),
            __dep0_,
            known: crate::std_core_map::Mut_Map_platform_::<crate::std_net::NodeId, crate::std_net::Node>(crate::lent::SalvoArray(vec![]), &mut |__a0_: &crate::std_net::NodeId| crate::std_net::hash__NodeId_(__a0_), &mut |__a0_: &crate::std_net::NodeId, __a1_: &crate::std_net::NodeId| crate::std_net::eq__NodeId_NodeId_(__a0_, __a1_)),
            watchers: vec![],
            __mailbox_capacity_: 64i32,
            __addr_: None,
            __parked_: std::collections::HashMap::new()
        }
    }
    fn init(&mut self) {
        let mut me: crate::std_net::NodeEndpoint = self.__dep0_.local_endpoint();
        let mut _connected: bool = crate::std_net::connect__NodeEndpoint_(&self.__dep0_, (me).clone());
        crate::scheduler::salvo_watch_control((String::from("")).clone(), (self.__addr_.expect("an actor's own addr")).clone(), |__n_, __d_| std::boxed::Box::new(crate::std_net::__Priv_StaticNodeGroup_::Control(crate::std_net::NodeId { value: __n_ as i64 }, __d_)));
        for mut e in self.all.iter() {
            if !(crate::std_net::eq__NodeEndpoint_NodeEndpoint_(e, &me)) {
                let mut _sent: crate::std_core_result::Result<(), crate::std_net::NetError> = self.__dep0_.deliver(&(e).clone(), crate::std_net::hello_frame(&self.__dep0_, &self.name));
            };
        }
    }
    fn control(&mut self, from: crate::std_net::NodeId, data: crate::std_core_bytes::Bytes) {
        let mut event: Option<crate::std_net::HandshakeReply> = crate::std_net::handshake(&self.__dep0_, &self.name, from, data);
        if matches!(event, Some(crate::std_net::HandshakeReply::PeerHello(_))) {
            let mut event__1_ = match &event { Some(crate::std_net::HandshakeReply::PeerHello(__v_)) => __v_, _ => unreachable!() };
            if crate::std_core_map::contains_key_platform_::<crate::std_net::NodeId, crate::std_net::Node>(&self.known, &event__1_.node, &mut |__a0_: &crate::std_net::NodeId| crate::std_net::hash__NodeId_(__a0_), &mut |__a0_: &crate::std_net::NodeId, __a1_: &crate::std_net::NodeId| crate::std_net::eq__NodeId_NodeId_(__a0_, __a1_)) {
                return;
            };
            let mut n: crate::std_net::Node = crate::std_net::Node { id: (event__1_.node).clone(), at: (event__1_.at).clone() };
            crate::std_core_map::put_platform_::<crate::std_net::NodeId, crate::std_net::Node>(&mut self.known, (event__1_.node).clone(), (n).clone(), &mut |__a0_: &crate::std_net::NodeId| crate::std_net::hash__NodeId_(__a0_), &mut |__a0_: &crate::std_net::NodeId, __a1_: &crate::std_net::NodeId| crate::std_net::eq__NodeId_NodeId_(__a0_, __a1_));
            for mut w in self.watchers.iter().copied() {
                crate::scheduler::salvo_send_wire(w, crate::std_net::__Msg_NodeGroupWatcher_::Joined((n).clone()), crate::std_net::__PROTO_NodeGroupWatcher_);
            }
        } else if matches!(event, Some(crate::std_net::HandshakeReply::PeerGone(_))) {
            let mut event__2_ = match &event { Some(crate::std_net::HandshakeReply::PeerGone(__v_)) => __v_, _ => unreachable!() };
            let mut n: Option<crate::std_net::Node> = crate::std_core_map::remove_platform_::<crate::std_net::NodeId, crate::std_net::Node>(&mut self.known, &event__2_.node, &mut |__a0_: &crate::std_net::NodeId| crate::std_net::hash__NodeId_(__a0_), &mut |__a0_: &crate::std_net::NodeId, __a1_: &crate::std_net::NodeId| crate::std_net::eq__NodeId_NodeId_(__a0_, __a1_));
            if n.is_none() {
                return;
            };
            for mut w in self.watchers.iter().copied() {
                let mut n__3_ = n.as_ref().unwrap();
                crate::scheduler::salvo_send_wire(w, crate::std_net::__Msg_NodeGroupWatcher_::Left((n__3_).clone(), String::from("left")), crate::std_net::__PROTO_NodeGroupWatcher_);
            }
        } else if matches!(event, Some(crate::std_net::HandshakeReply::PeerIntro(_))) {
            let mut event__4_ = match &event { Some(crate::std_net::HandshakeReply::PeerIntro(__v_)) => __v_, _ => unreachable!() };
        } else if event.is_none() {
        } else {
            panic!("salvo: unhandled union arm at std.net:888:9");
        };
    }
}

impl crate::std_net::__Stateful_NodeGroup_ for StaticNodeGroup {
    fn members(&mut self, out: crate::scheduler::SalvoReply) {
        crate::scheduler::salvo_reply_wire::<Vec<crate::std_net::Node>>(out, crate::std_net::known_nodes(&self.known));
    }
    fn subscribe(&mut self, w: usize) {
        let mut __pass__1_: crate::std_core_map::MapKeyIter<crate::std_net::NodeId> = crate::std_core_map::keys::<crate::std_net::NodeId, crate::std_net::Node>(&self.known);
        loop {
            let mut __step__2_: crate::unions::Union2<crate::std_net::NodeId, crate::std_core_iterator::Finished> = crate::std_core_map::next__MapKeyIter_(&mut __pass__1_);
            if matches!(__step__2_, crate::unions::Union2::U1(_)) {
                let mut __emitted__3_ = match __step__2_ { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
                let mut id: crate::std_net::NodeId = __emitted__3_;
                let mut n: Option<&crate::std_net::Node> = { match crate::std_core_map::get_platform_(&self.known, &id, &mut |__a0_: &crate::std_net::NodeId| crate::std_net::hash__NodeId_(__a0_), &mut |__a0_: &crate::std_net::NodeId, __a1_: &crate::std_net::NodeId| crate::std_net::eq__NodeId_NodeId_(__a0_, __a1_)) { Some(__l1__) => Some(&self.known[__l1__]), None => None } };
                if !(n.is_none()) {
                    let mut n__4_ = n.unwrap();
                    crate::scheduler::salvo_send_wire(w, crate::std_net::__Msg_NodeGroupWatcher_::Joined((n__4_).clone()), crate::std_net::__PROTO_NodeGroupWatcher_);
                };
            } else {
                break;
            };
        }
        crate::std_core_list::add_platform_::<usize>(&mut self.watchers, w);
    }
    fn leave(&mut self) {
        crate::std_net::leave_group(&self.known);
    }
}

pub struct __Actor_StaticNodeGroup_ {
    handler: StaticNodeGroup,
}

impl __Actor_StaticNodeGroup_ {
    pub fn new(handler: StaticNodeGroup) -> Self {
        Self { handler }
    }
}

impl crate::scheduler::SalvoActor for __Actor_StaticNodeGroup_ {
    fn handle(&mut self, _ctx: &crate::scheduler::SalvoCtx, msg: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let msg = match msg.downcast::<crate::std_net::__Msg_NodeGroup_>() {
            ::std::result::Result::Ok(__m_) => return crate::std_net::__dispatch_StaticNodeGroup_NodeGroup_(&mut self.handler, *__m_),
            ::std::result::Result::Err(__m_) => __m_,
        };
        let msg = match msg.downcast::<__Priv_StaticNodeGroup_>() {
            ::std::result::Result::Ok(__m_) => return crate::std_net::__dispatch_priv_StaticNodeGroup_(&mut self.handler, *__m_),
            ::std::result::Result::Err(__m_) => __m_,
        };
        let _ = msg;
        unreachable!("a message of one of this actor's protocols")
    }

    fn resume(&mut self, _ctx: &crate::scheduler::SalvoCtx, slot: u64, value: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let Some(__cont_) = self.handler.__parked_.remove(&slot) else {
            return; // a reply whose continuation is gone: nothing to run
        };
        match __cont_ {
            __Cont_StaticNodeGroup_::Members => crate::std_net::__dispatch_StaticNodeGroup_NodeGroup_(&mut self.handler, crate::std_net::__Msg_NodeGroup_::Members(*value.downcast::<crate::scheduler::SalvoReply>().expect("the awaited answer"))),
            __Cont_StaticNodeGroup_::Subscribe => crate::std_net::__dispatch_StaticNodeGroup_NodeGroup_(&mut self.handler, crate::std_net::__Msg_NodeGroup_::Subscribe(*value.downcast::<usize>().expect("the awaited answer"))),
            __Cont_StaticNodeGroup_::Control(from) => crate::std_net::__dispatch_priv_StaticNodeGroup_(&mut self.handler, __Priv_StaticNodeGroup_::Control(from, *value.downcast::<crate::std_core_bytes::Bytes>().expect("the awaited answer"))),
        }
    }

    fn decode_reply(&self, slot: u64, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
        match self.handler.__parked_.get(&slot)? {
            __Cont_StaticNodeGroup_::Members{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<crate::scheduler::SalvoReply>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
            __Cont_StaticNodeGroup_::Subscribe{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<usize>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
            __Cont_StaticNodeGroup_::Control{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<crate::std_core_bytes::Bytes>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
        }
    }
}

pub const __DECODE_StaticNodeGroup_: Option<crate::scheduler::MsgDecoder> = Some(__decode_msg_StaticNodeGroup_);
fn __decode_msg_StaticNodeGroup_(proto: &str, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
    if proto == crate::std_net::__PROTO_NodeGroup_ {
        return crate::wire::salvo_decode::<crate::std_net::__Msg_NodeGroup_>(payload).map(|__m_| std::boxed::Box::new(__m_) as crate::scheduler::SalvoMsg);
    }
    None
}

pub fn known_nodes(known: &crate::std_core_map::Map<crate::std_net::NodeId, crate::std_net::Node>) -> Vec<crate::std_net::Node> {
    let mut all_known: Vec<crate::std_net::Node> = vec![];
    let mut __pass__1_: crate::std_core_map::MapKeyIter<crate::std_net::NodeId> = crate::std_core_map::keys::<crate::std_net::NodeId, crate::std_net::Node>(known);
    loop {
        let mut __step__2_: crate::unions::Union2<crate::std_net::NodeId, crate::std_core_iterator::Finished> = crate::std_core_map::next__MapKeyIter_(&mut __pass__1_);
        if matches!(__step__2_, crate::unions::Union2::U1(_)) {
            let mut __emitted__3_ = match __step__2_ { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
            let mut id: crate::std_net::NodeId = __emitted__3_;
            let mut n: Option<&crate::std_net::Node> = { match crate::std_core_map::get_platform_(known, &id, &mut |__a0_: &crate::std_net::NodeId| crate::std_net::hash__NodeId_(__a0_), &mut |__a0_: &crate::std_net::NodeId, __a1_: &crate::std_net::NodeId| crate::std_net::eq__NodeId_NodeId_(__a0_, __a1_)) { Some(__l1__) => Some(&known[__l1__]), None => None } };
            if !(n.is_none()) {
                let mut n__4_ = n.unwrap();
                crate::std_core_list::add_platform_::<crate::std_net::Node>(&mut all_known, (n__4_).clone());
            };
        } else {
            break;
        };
    }
    return all_known;
}

pub struct GossipNodeGroup {
    name: String,
    seeds: Vec<crate::std_net::NodeEndpoint>,
    __dep0_: crate::std_net::Transport,
    known: crate::std_core_map::Map<crate::std_net::NodeId, crate::std_net::Node>,
    dialed: crate::std_core_set::Set<String>,
    watchers: Vec<usize>,
    pub __mailbox_capacity_: i32,
    __addr_: Option<usize>,
    __parked_: std::collections::HashMap<u64, __Cont_GossipNodeGroup_>,
}
crate::lent::lent_by_ref!([] GossipNodeGroup);

impl GossipNodeGroup {
    pub fn new(name: String, seeds: Vec<crate::std_net::NodeEndpoint>, __dep0_: crate::std_net::Transport) -> Self {
        Self {
            name: name.clone(),
            seeds: seeds.clone(),
            __dep0_,
            known: crate::std_core_map::Mut_Map_platform_::<crate::std_net::NodeId, crate::std_net::Node>(crate::lent::SalvoArray(vec![]), &mut |__a0_: &crate::std_net::NodeId| crate::std_net::hash__NodeId_(__a0_), &mut |__a0_: &crate::std_net::NodeId, __a1_: &crate::std_net::NodeId| crate::std_net::eq__NodeId_NodeId_(__a0_, __a1_)),
            dialed: crate::std_core_set::Mut_Set_platform_::<String>(crate::lent::SalvoArray(vec![]), &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..])),
            watchers: vec![],
            __mailbox_capacity_: 64i32,
            __addr_: None,
            __parked_: std::collections::HashMap::new()
        }
    }
    fn init(&mut self) {
        let mut me: crate::std_net::NodeEndpoint = self.__dep0_.local_endpoint();
        let mut _connected: bool = crate::std_net::connect__NodeEndpoint_(&self.__dep0_, (me).clone());
        crate::scheduler::salvo_watch_control((String::from("")).clone(), (self.__addr_.expect("an actor's own addr")).clone(), |__n_, __d_| std::boxed::Box::new(crate::std_net::__Priv_GossipNodeGroup_::Control(crate::std_net::NodeId { value: __n_ as i64 }, __d_)));
        for mut e in self.seeds.iter() {
            crate::std_net::dial(&self.__dep0_, &mut self.dialed, &self.name, (e).clone());
        }
    }
    fn control(&mut self, from: crate::std_net::NodeId, data: crate::std_core_bytes::Bytes) {
        let mut event: Option<crate::std_net::HandshakeReply> = crate::std_net::handshake(&self.__dep0_, &self.name, from, data);
        if matches!(event, Some(crate::std_net::HandshakeReply::PeerHello(_))) {
            let mut event__1_ = match &event { Some(crate::std_net::HandshakeReply::PeerHello(__v_)) => __v_, _ => unreachable!() };
            if crate::std_core_map::contains_key_platform_::<crate::std_net::NodeId, crate::std_net::Node>(&self.known, &event__1_.node, &mut |__a0_: &crate::std_net::NodeId| crate::std_net::hash__NodeId_(__a0_), &mut |__a0_: &crate::std_net::NodeId, __a1_: &crate::std_net::NodeId| crate::std_net::eq__NodeId_NodeId_(__a0_, __a1_)) {
                return;
            };
            let mut others: Vec<crate::std_net::NodeEndpoint> = vec![];
            let mut __pass__2_: crate::std_core_map::MapKeyIter<crate::std_net::NodeId> = crate::std_core_map::keys::<crate::std_net::NodeId, crate::std_net::Node>(&self.known);
            loop {
                let mut __step__3_: crate::unions::Union2<crate::std_net::NodeId, crate::std_core_iterator::Finished> = crate::std_core_map::next__MapKeyIter_(&mut __pass__2_);
                if matches!(__step__3_, crate::unions::Union2::U1(_)) {
                    let mut __emitted__4_ = match __step__3_ { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
                    let mut id: crate::std_net::NodeId = __emitted__4_;
                    let mut n: Option<&crate::std_net::Node> = { match crate::std_core_map::get_platform_(&self.known, &id, &mut |__a0_: &crate::std_net::NodeId| crate::std_net::hash__NodeId_(__a0_), &mut |__a0_: &crate::std_net::NodeId, __a1_: &crate::std_net::NodeId| crate::std_net::eq__NodeId_NodeId_(__a0_, __a1_)) { Some(__l1__) => Some(&self.known[__l1__]), None => None } };
                    if !(n.is_none()) {
                        let mut n__5_ = n.unwrap();
                        crate::std_core_list::add_platform_::<crate::std_net::NodeEndpoint>(&mut others, (n__5_.at).clone());
                    };
                    crate::std_net::introduce(&(id).clone(), &crate::std_core_list::List__T_TArray_::<crate::std_net::NodeEndpoint>((event__1_.at).clone(), crate::lent::SalvoArray(vec![])));
                } else {
                    break;
                };
            }
            crate::std_net::introduce(&(event__1_.node).clone(), &others);
            crate::std_core_set::add_platform_::<String>(&mut self.dialed, crate::std_net::to_str__NodeEndpoint_(&event__1_.at), &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..]));
            let mut n: crate::std_net::Node = crate::std_net::Node { id: (event__1_.node).clone(), at: (event__1_.at).clone() };
            crate::std_core_map::put_platform_::<crate::std_net::NodeId, crate::std_net::Node>(&mut self.known, (event__1_.node).clone(), (n).clone(), &mut |__a0_: &crate::std_net::NodeId| crate::std_net::hash__NodeId_(__a0_), &mut |__a0_: &crate::std_net::NodeId, __a1_: &crate::std_net::NodeId| crate::std_net::eq__NodeId_NodeId_(__a0_, __a1_));
            for mut w in self.watchers.iter().copied() {
                crate::scheduler::salvo_send_wire(w, crate::std_net::__Msg_NodeGroupWatcher_::Joined((n).clone()), crate::std_net::__PROTO_NodeGroupWatcher_);
            }
        } else if matches!(event, Some(crate::std_net::HandshakeReply::PeerGone(_))) {
            let mut event__6_ = match &event { Some(crate::std_net::HandshakeReply::PeerGone(__v_)) => __v_, _ => unreachable!() };
            let mut n: Option<crate::std_net::Node> = crate::std_core_map::remove_platform_::<crate::std_net::NodeId, crate::std_net::Node>(&mut self.known, &event__6_.node, &mut |__a0_: &crate::std_net::NodeId| crate::std_net::hash__NodeId_(__a0_), &mut |__a0_: &crate::std_net::NodeId, __a1_: &crate::std_net::NodeId| crate::std_net::eq__NodeId_NodeId_(__a0_, __a1_));
            if n.is_none() {
                return;
            };
            for mut w in self.watchers.iter().copied() {
                let mut n__7_ = n.as_ref().unwrap();
                crate::scheduler::salvo_send_wire(w, crate::std_net::__Msg_NodeGroupWatcher_::Left((n__7_).clone(), String::from("left")), crate::std_net::__PROTO_NodeGroupWatcher_);
            }
        } else if matches!(event, Some(crate::std_net::HandshakeReply::PeerIntro(_))) {
            let mut event__8_ = match &event { Some(crate::std_net::HandshakeReply::PeerIntro(__v_)) => __v_, _ => unreachable!() };
            for mut e in event__8_.peers.iter() {
                crate::std_net::dial(&self.__dep0_, &mut self.dialed, &self.name, (e).clone());
            }
        } else if event.is_none() {
        } else {
            panic!("salvo: unhandled union arm at std.net:998:9");
        };
    }
}

impl crate::std_net::__Stateful_NodeGroup_ for GossipNodeGroup {
    fn members(&mut self, out: crate::scheduler::SalvoReply) {
        crate::scheduler::salvo_reply_wire::<Vec<crate::std_net::Node>>(out, crate::std_net::known_nodes(&self.known));
    }
    fn subscribe(&mut self, w: usize) {
        let mut __pass__1_: crate::std_core_map::MapKeyIter<crate::std_net::NodeId> = crate::std_core_map::keys::<crate::std_net::NodeId, crate::std_net::Node>(&self.known);
        loop {
            let mut __step__2_: crate::unions::Union2<crate::std_net::NodeId, crate::std_core_iterator::Finished> = crate::std_core_map::next__MapKeyIter_(&mut __pass__1_);
            if matches!(__step__2_, crate::unions::Union2::U1(_)) {
                let mut __emitted__3_ = match __step__2_ { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
                let mut id: crate::std_net::NodeId = __emitted__3_;
                let mut n: Option<&crate::std_net::Node> = { match crate::std_core_map::get_platform_(&self.known, &id, &mut |__a0_: &crate::std_net::NodeId| crate::std_net::hash__NodeId_(__a0_), &mut |__a0_: &crate::std_net::NodeId, __a1_: &crate::std_net::NodeId| crate::std_net::eq__NodeId_NodeId_(__a0_, __a1_)) { Some(__l1__) => Some(&self.known[__l1__]), None => None } };
                if !(n.is_none()) {
                    let mut n__4_ = n.unwrap();
                    crate::scheduler::salvo_send_wire(w, crate::std_net::__Msg_NodeGroupWatcher_::Joined((n__4_).clone()), crate::std_net::__PROTO_NodeGroupWatcher_);
                };
            } else {
                break;
            };
        }
        crate::std_core_list::add_platform_::<usize>(&mut self.watchers, w);
    }
    fn leave(&mut self) {
        crate::std_net::leave_group(&self.known);
    }
}

pub struct __Actor_GossipNodeGroup_ {
    handler: GossipNodeGroup,
}

impl __Actor_GossipNodeGroup_ {
    pub fn new(handler: GossipNodeGroup) -> Self {
        Self { handler }
    }
}

impl crate::scheduler::SalvoActor for __Actor_GossipNodeGroup_ {
    fn handle(&mut self, _ctx: &crate::scheduler::SalvoCtx, msg: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let msg = match msg.downcast::<crate::std_net::__Msg_NodeGroup_>() {
            ::std::result::Result::Ok(__m_) => return crate::std_net::__dispatch_GossipNodeGroup_NodeGroup_(&mut self.handler, *__m_),
            ::std::result::Result::Err(__m_) => __m_,
        };
        let msg = match msg.downcast::<__Priv_GossipNodeGroup_>() {
            ::std::result::Result::Ok(__m_) => return crate::std_net::__dispatch_priv_GossipNodeGroup_(&mut self.handler, *__m_),
            ::std::result::Result::Err(__m_) => __m_,
        };
        let _ = msg;
        unreachable!("a message of one of this actor's protocols")
    }

    fn resume(&mut self, _ctx: &crate::scheduler::SalvoCtx, slot: u64, value: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let Some(__cont_) = self.handler.__parked_.remove(&slot) else {
            return; // a reply whose continuation is gone: nothing to run
        };
        match __cont_ {
            __Cont_GossipNodeGroup_::Members => crate::std_net::__dispatch_GossipNodeGroup_NodeGroup_(&mut self.handler, crate::std_net::__Msg_NodeGroup_::Members(*value.downcast::<crate::scheduler::SalvoReply>().expect("the awaited answer"))),
            __Cont_GossipNodeGroup_::Subscribe => crate::std_net::__dispatch_GossipNodeGroup_NodeGroup_(&mut self.handler, crate::std_net::__Msg_NodeGroup_::Subscribe(*value.downcast::<usize>().expect("the awaited answer"))),
            __Cont_GossipNodeGroup_::Control(from) => crate::std_net::__dispatch_priv_GossipNodeGroup_(&mut self.handler, __Priv_GossipNodeGroup_::Control(from, *value.downcast::<crate::std_core_bytes::Bytes>().expect("the awaited answer"))),
        }
    }

    fn decode_reply(&self, slot: u64, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
        match self.handler.__parked_.get(&slot)? {
            __Cont_GossipNodeGroup_::Members{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<crate::scheduler::SalvoReply>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
            __Cont_GossipNodeGroup_::Subscribe{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<usize>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
            __Cont_GossipNodeGroup_::Control{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<crate::std_core_bytes::Bytes>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
        }
    }
}

pub const __DECODE_GossipNodeGroup_: Option<crate::scheduler::MsgDecoder> = Some(__decode_msg_GossipNodeGroup_);
fn __decode_msg_GossipNodeGroup_(proto: &str, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
    if proto == crate::std_net::__PROTO_NodeGroup_ {
        return crate::wire::salvo_decode::<crate::std_net::__Msg_NodeGroup_>(payload).map(|__m_| std::boxed::Box::new(__m_) as crate::scheduler::SalvoMsg);
    }
    None
}

pub fn dial(transport_: &crate::std_net::Transport, dialed: &mut crate::std_core_set::Set<String>, group: &str, mut e: crate::std_net::NodeEndpoint) {
    if (crate::std_net::eq__NodeEndpoint_NodeEndpoint_(&e, &transport_.local_endpoint()) || crate::std_core_set::contains_platform_::<String>(&*dialed, &crate::std_net::to_str__NodeEndpoint_(&e), &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..]))) {
        return;
    };
    crate::std_core_set::add_platform_::<String>(&mut *dialed, crate::std_net::to_str__NodeEndpoint_(&e), &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..]));
    let mut sent: crate::std_core_result::Result<(), crate::std_net::NetError> = transport_.deliver(&(e).clone(), crate::std_net::hello_frame(transport_, group));
    if matches!(sent, crate::std_core_result::Result::Err(_)) {
        let mut sent__1_ = match &sent { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
        let mut _forgot: bool = crate::std_core_set::remove_platform_::<String>(&mut *dialed, &crate::std_net::to_str__NodeEndpoint_(&e), &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..]));
    };
}

#[derive(Clone, Debug, PartialEq)]
pub struct Protocol {
    pub name: String,
    pub hash: String,
}
crate::lent::lent_by_clone!([] Protocol);

impl crate::wire::__Wire_ for Protocol {
    fn __name_() -> String {
        "Protocol".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.name, out);
        crate::wire::__Wire_::__enc_(&self.hash, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            name: crate::wire::__Wire_::__dec_(r)?,
            hash: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub trait __Stateless_ActorGroup_: Send + Sync {
    fn join(&self, member: usize);
    fn leave(&self, member: usize);
    fn members(&self, out: crate::scheduler::SalvoReply);
    fn subscribe(&self, w: usize);
    fn refresh(&self);
}

pub trait __Stateful_ActorGroup_: Send {
    fn join(&mut self, member: usize);
    fn leave(&mut self, member: usize);
    fn members(&mut self, out: crate::scheduler::SalvoReply);
    fn subscribe(&mut self, w: usize);
    fn refresh(&mut self);
}

pub struct ActorGroup {
    inner: __Inner_ActorGroup_,
}

pub enum __Inner_ActorGroup_ {
    Shared(std::sync::Arc<dyn __Stateless_ActorGroup_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_ActorGroup_>>),
}

impl Clone for ActorGroup {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_ActorGroup_::Shared(h) => __Inner_ActorGroup_::Shared(h.clone()),
            __Inner_ActorGroup_::Locked(h) => __Inner_ActorGroup_::Locked(h.clone()),
        } }
    }
}

impl ActorGroup {
    pub fn shared<__H_: __Stateless_ActorGroup_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_ActorGroup_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_ActorGroup_>) -> Self {
        Self { inner: __Inner_ActorGroup_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_ActorGroup_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_ActorGroup_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_ActorGroup_>>) -> Self {
        Self { inner: __Inner_ActorGroup_::Locked(inner) }
    }
    pub fn join(&self, member: usize) {
        match &self.inner {
            __Inner_ActorGroup_::Shared(h) => h.join(member),
            __Inner_ActorGroup_::Locked(h) => h.lock().unwrap().join(member),
        }
    }
    pub fn leave(&self, member: usize) {
        match &self.inner {
            __Inner_ActorGroup_::Shared(h) => h.leave(member),
            __Inner_ActorGroup_::Locked(h) => h.lock().unwrap().leave(member),
        }
    }
    pub fn members(&self, out: crate::scheduler::SalvoReply) {
        match &self.inner {
            __Inner_ActorGroup_::Shared(h) => h.members(out),
            __Inner_ActorGroup_::Locked(h) => h.lock().unwrap().members(out),
        }
    }
    pub fn subscribe(&self, w: usize) {
        match &self.inner {
            __Inner_ActorGroup_::Shared(h) => h.subscribe(w),
            __Inner_ActorGroup_::Locked(h) => h.lock().unwrap().subscribe(w),
        }
    }
    pub fn refresh(&self) {
        match &self.inner {
            __Inner_ActorGroup_::Shared(h) => h.refresh(),
            __Inner_ActorGroup_::Locked(h) => h.lock().unwrap().refresh(),
        }
    }
}
crate::lent::lent_by_clone!([] ActorGroup);

pub trait __Stateless_ActorGroupWatcher_: Send + Sync {
    fn joined(&self, member: usize);
    fn left(&self, member: usize);
}

pub trait __Stateful_ActorGroupWatcher_: Send {
    fn joined(&mut self, member: usize);
    fn left(&mut self, member: usize);
}

pub struct ActorGroupWatcher {
    inner: __Inner_ActorGroupWatcher_,
}

pub enum __Inner_ActorGroupWatcher_ {
    Shared(std::sync::Arc<dyn __Stateless_ActorGroupWatcher_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_ActorGroupWatcher_>>),
}

impl Clone for ActorGroupWatcher {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_ActorGroupWatcher_::Shared(h) => __Inner_ActorGroupWatcher_::Shared(h.clone()),
            __Inner_ActorGroupWatcher_::Locked(h) => __Inner_ActorGroupWatcher_::Locked(h.clone()),
        } }
    }
}

impl ActorGroupWatcher {
    pub fn shared<__H_: __Stateless_ActorGroupWatcher_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_ActorGroupWatcher_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_ActorGroupWatcher_>) -> Self {
        Self { inner: __Inner_ActorGroupWatcher_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_ActorGroupWatcher_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_ActorGroupWatcher_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_ActorGroupWatcher_>>) -> Self {
        Self { inner: __Inner_ActorGroupWatcher_::Locked(inner) }
    }
    pub fn joined(&self, member: usize) {
        match &self.inner {
            __Inner_ActorGroupWatcher_::Shared(h) => h.joined(member),
            __Inner_ActorGroupWatcher_::Locked(h) => h.lock().unwrap().joined(member),
        }
    }
    pub fn left(&self, member: usize) {
        match &self.inner {
            __Inner_ActorGroupWatcher_::Shared(h) => h.left(member),
            __Inner_ActorGroupWatcher_::Locked(h) => h.lock().unwrap().left(member),
        }
    }
}
crate::lent::lent_by_clone!([] ActorGroupWatcher);

pub fn share_members(name: &str, hash: &str, node: &crate::std_net::NodeId, members: &Vec<usize>) {
    crate::std_net::send_control(&(node).clone(), &(name).to_string(), { let __enc_: (String, Vec<usize>) = ((hash).to_string(), (members).clone()); crate::wire::salvo_encode(&__enc_) });
}

pub fn pending(mut a: usize) -> i32 {
    return crate::std_runtime_routing::pending((((a).clone()) as i32));
}

pub fn actor_group__Eff_(mut nodes: usize, protocol: &mut dyn FnMut() -> crate::std_net::Protocol) -> usize {
    let mut proto: crate::std_net::Protocol = protocol();
    let mut name: String = (proto.name).to_string();
    return crate::std_net::actor_group__Str_Eff_(name, nodes, &mut *protocol);
}

pub fn actor_group__Str_Eff_(mut name: String, mut nodes: usize, protocol: &mut dyn FnMut() -> crate::std_net::Protocol) -> usize {
    let mut __destructured__1_: (usize, usize) = ({ let __h_ = crate::std_net::ActorGrouping::new(name, protocol()); let __cap_ = __h_.__mailbox_capacity_; let __a_ = crate::scheduler::salvo_spawn(crate::std_core_actor::pool(1i32), __cap_ as usize, std::boxed::Box::new(crate::std_net::__Actor_ActorGrouping_::new(__h_)), crate::std_net::__DECODE_ActorGrouping_); crate::scheduler::salvo_send(__a_, std::boxed::Box::new(crate::std_net::__Priv_ActorGrouping_::Init)); (__a_, __a_) });
    let mut group: usize = __destructured__1_.0;
    let mut watcher: usize = __destructured__1_.1;
    crate::scheduler::salvo_send_wire(nodes, crate::std_net::__Msg_NodeGroup_::Subscribe(watcher), crate::std_net::__PROTO_NodeGroup_);
    return group;
}

pub fn join(mut group: usize, mut member: usize) {
    crate::scheduler::salvo_send_wire(group, crate::std_net::__Msg_ActorGroup_::Join(member), crate::std_net::__PROTO_ActorGroup_);
}

pub struct ActorGrouping {
    name: String,
    proto: crate::std_net::Protocol,
    all: Vec<usize>,
    peers: Vec<crate::std_net::NodeId>,
    watchers: Vec<usize>,
    pub __mailbox_capacity_: i32,
    __addr_: Option<usize>,
    __parked_: std::collections::HashMap<u64, __Cont_ActorGrouping_>,
}
crate::lent::lent_by_ref!([] ActorGrouping);

impl ActorGrouping {
    pub fn new(name: String, proto: crate::std_net::Protocol) -> Self {
        Self {
            name: name.clone(),
            proto: proto.clone(),
            all: vec![],
            peers: vec![],
            watchers: vec![],
            __mailbox_capacity_: 64i32,
            __addr_: None,
            __parked_: std::collections::HashMap::new()
        }
    }
    fn init(&mut self) {
        crate::scheduler::salvo_watch_control(((self.name).to_string()).clone(), (self.__addr_.expect("an actor's own addr")).clone(), |__n_, __d_| std::boxed::Box::new(crate::std_net::__Priv_ActorGrouping_::Control(crate::std_net::NodeId { value: __n_ as i64 }, __d_)));
    }
    fn control(&mut self, from: crate::std_net::NodeId, data: crate::std_core_bytes::Bytes) {
        let mut got: Option<(String, Vec<usize>)> = crate::wire::salvo_decode::<(String, Vec<usize>)>(&data);
        if got.is_none() {
            return;
        };
        let mut got__1_ = got.as_ref().unwrap();
        if !((&got__1_.0[..] == &self.proto.hash[..])) {
            return;
        };
        if !(crate::std_net::contains_node(&self.peers, &(from).clone())) {
            crate::std_core_list::add_platform_::<crate::std_net::NodeId>(&mut self.peers, (from).clone());
            crate::std_net::share_members(&self.name, &self.proto.hash, &(from).clone(), &self.all);
        };
        let mut changed: bool = false;
        let mut got__2_ = got.as_ref().unwrap();
        for mut m in got__2_.1.iter().copied() {
            if crate::std_net::admit(&mut self.all, m) {
                changed = true;
                for mut w in self.watchers.iter().copied() {
                    crate::scheduler::salvo_send_wire(w, crate::std_net::__Msg_ActorGroupWatcher_::Joined(m), crate::std_net::__PROTO_ActorGroupWatcher_);
                }
            };
        }
        if changed {
            crate::std_net::mirror(self.__addr_.expect("an actor's own addr"), &self.all);
        };
    }
}

impl crate::std_net::__Stateful_ActorGroup_ for ActorGrouping {
    fn join(&mut self, member: usize) {
        if !(crate::std_net::admit(&mut self.all, member)) {
            return;
        };
        crate::std_net::mirror(self.__addr_.expect("an actor's own addr"), &self.all);
        for mut w in self.watchers.iter().copied() {
            crate::scheduler::salvo_send_wire(w, crate::std_net::__Msg_ActorGroupWatcher_::Joined(member), crate::std_net::__PROTO_ActorGroupWatcher_);
        }
        for mut p in self.peers.iter() {
            crate::std_net::share_members(&self.name, &self.proto.hash, &(p).clone(), &crate::std_core_list::List__T_TArray_::<usize>(member, crate::lent::SalvoArray(vec![])));
        }
    }
    fn leave(&mut self, member: usize) {
        if !(crate::std_net::withdraw(&mut self.all, member)) {
            return;
        };
        crate::std_net::mirror(self.__addr_.expect("an actor's own addr"), &self.all);
        for mut w in self.watchers.iter().copied() {
            crate::scheduler::salvo_send_wire(w, crate::std_net::__Msg_ActorGroupWatcher_::Left(member), crate::std_net::__PROTO_ActorGroupWatcher_);
        }
    }
    fn members(&mut self, out: crate::scheduler::SalvoReply) {
        crate::scheduler::salvo_reply_wire::<Vec<usize>>(out, (self.all).clone());
    }
    fn subscribe(&mut self, w: usize) {
        crate::std_core_list::add_platform_::<usize>(&mut self.watchers, w);
    }
    fn refresh(&mut self) {
        crate::std_net::view_refresh(self.__addr_.expect("an actor's own addr"));
    }
}

impl crate::std_net::__Stateful_NodeGroupWatcher_ for ActorGrouping {
    fn joined(&mut self, n: crate::std_net::Node) {
        crate::std_net::share_members(&self.name, &self.proto.hash, &n.id, &self.all);
    }
    fn left(&mut self, n: crate::std_net::Node, why: String) {
        let mut gone: Vec<usize> = vec![];
        for mut m in self.all.iter().copied() {
            if crate::std_net::eq__NodeId_NodeId_(&crate::std_net::node_of(m), &n.id) {
                crate::std_core_list::add_platform_::<usize>(&mut gone, m);
            };
        }
        for mut m in gone.iter().copied() {
            if crate::std_net::withdraw(&mut self.all, m) {
                for mut w in self.watchers.iter().copied() {
                    crate::scheduler::salvo_send_wire(w, crate::std_net::__Msg_ActorGroupWatcher_::Left(m), crate::std_net::__PROTO_ActorGroupWatcher_);
                }
            };
        }
        if (crate::std_core_list::size_platform_::<usize>(&gone) > 0i32) {
            crate::std_net::mirror(self.__addr_.expect("an actor's own addr"), &self.all);
        };
    }
}

pub struct __Actor_ActorGrouping_ {
    handler: ActorGrouping,
}

impl __Actor_ActorGrouping_ {
    pub fn new(handler: ActorGrouping) -> Self {
        Self { handler }
    }
}

impl crate::scheduler::SalvoActor for __Actor_ActorGrouping_ {
    fn handle(&mut self, _ctx: &crate::scheduler::SalvoCtx, msg: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let msg = match msg.downcast::<crate::std_net::__Msg_ActorGroup_>() {
            ::std::result::Result::Ok(__m_) => return crate::std_net::__dispatch_ActorGrouping_ActorGroup_(&mut self.handler, *__m_),
            ::std::result::Result::Err(__m_) => __m_,
        };
        let msg = match msg.downcast::<crate::std_net::__Msg_NodeGroupWatcher_>() {
            ::std::result::Result::Ok(__m_) => return crate::std_net::__dispatch_ActorGrouping_NodeGroupWatcher_(&mut self.handler, *__m_),
            ::std::result::Result::Err(__m_) => __m_,
        };
        let msg = match msg.downcast::<__Priv_ActorGrouping_>() {
            ::std::result::Result::Ok(__m_) => return crate::std_net::__dispatch_priv_ActorGrouping_(&mut self.handler, *__m_),
            ::std::result::Result::Err(__m_) => __m_,
        };
        let _ = msg;
        unreachable!("a message of one of this actor's protocols")
    }

    fn resume(&mut self, _ctx: &crate::scheduler::SalvoCtx, slot: u64, value: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let Some(__cont_) = self.handler.__parked_.remove(&slot) else {
            return; // a reply whose continuation is gone: nothing to run
        };
        match __cont_ {
            __Cont_ActorGrouping_::Join => crate::std_net::__dispatch_ActorGrouping_ActorGroup_(&mut self.handler, crate::std_net::__Msg_ActorGroup_::Join(*value.downcast::<usize>().expect("the awaited answer"))),
            __Cont_ActorGrouping_::Leave => crate::std_net::__dispatch_ActorGrouping_ActorGroup_(&mut self.handler, crate::std_net::__Msg_ActorGroup_::Leave(*value.downcast::<usize>().expect("the awaited answer"))),
            __Cont_ActorGrouping_::Members => crate::std_net::__dispatch_ActorGrouping_ActorGroup_(&mut self.handler, crate::std_net::__Msg_ActorGroup_::Members(*value.downcast::<crate::scheduler::SalvoReply>().expect("the awaited answer"))),
            __Cont_ActorGrouping_::Subscribe => crate::std_net::__dispatch_ActorGrouping_ActorGroup_(&mut self.handler, crate::std_net::__Msg_ActorGroup_::Subscribe(*value.downcast::<usize>().expect("the awaited answer"))),
            __Cont_ActorGrouping_::Joined => crate::std_net::__dispatch_ActorGrouping_NodeGroupWatcher_(&mut self.handler, crate::std_net::__Msg_NodeGroupWatcher_::Joined(*value.downcast::<crate::std_net::Node>().expect("the awaited answer"))),
            __Cont_ActorGrouping_::Left(n) => crate::std_net::__dispatch_ActorGrouping_NodeGroupWatcher_(&mut self.handler, crate::std_net::__Msg_NodeGroupWatcher_::Left(n, *value.downcast::<String>().expect("the awaited answer"))),
            __Cont_ActorGrouping_::Control(from) => crate::std_net::__dispatch_priv_ActorGrouping_(&mut self.handler, __Priv_ActorGrouping_::Control(from, *value.downcast::<crate::std_core_bytes::Bytes>().expect("the awaited answer"))),
        }
    }

    fn decode_reply(&self, slot: u64, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
        match self.handler.__parked_.get(&slot)? {
            __Cont_ActorGrouping_::Join{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<usize>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
            __Cont_ActorGrouping_::Leave{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<usize>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
            __Cont_ActorGrouping_::Members{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<crate::scheduler::SalvoReply>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
            __Cont_ActorGrouping_::Subscribe{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<usize>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
            __Cont_ActorGrouping_::Joined{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<crate::std_net::Node>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
            __Cont_ActorGrouping_::Left{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<String>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
            __Cont_ActorGrouping_::Control{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<crate::std_core_bytes::Bytes>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
        }
    }
}

pub const __DECODE_ActorGrouping_: Option<crate::scheduler::MsgDecoder> = Some(__decode_msg_ActorGrouping_);
fn __decode_msg_ActorGrouping_(proto: &str, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
    if proto == crate::std_net::__PROTO_ActorGroup_ {
        return crate::wire::salvo_decode::<crate::std_net::__Msg_ActorGroup_>(payload).map(|__m_| std::boxed::Box::new(__m_) as crate::scheduler::SalvoMsg);
    }
    if proto == crate::std_net::__PROTO_NodeGroupWatcher_ {
        return crate::wire::salvo_decode::<crate::std_net::__Msg_NodeGroupWatcher_>(payload).map(|__m_| std::boxed::Box::new(__m_) as crate::scheduler::SalvoMsg);
    }
    None
}

pub fn mirror(mut group: usize, members: &Vec<usize>) {
    crate::std_net::view_set(group, (members).clone());
}

pub fn admit(list: &mut Vec<usize>, mut a: usize) -> bool {
    for mut x in list.iter().copied() {
        if crate::std_core_actor::eq(x, a) {
            return false;
        };
    }
    crate::std_core_list::add_platform_::<usize>(&mut *list, a);
    return true;
}

pub fn contains_node(list: &Vec<crate::std_net::NodeId>, n: &crate::std_net::NodeId) -> bool {
    for mut x in list.iter() {
        if crate::std_net::eq__NodeId_NodeId_(x, n) {
            return true;
        };
    }
    return false;
}

pub fn withdraw(list: &mut Vec<usize>, mut a: usize) -> bool {
    let mut mut_index: Option<i32> = None;
    let mut i: i32 = 0i32;
    for mut x in list.iter().copied() {
        if crate::std_core_actor::eq(x, a) {
            mut_index = Some(i);
        };
        i = i32::wrapping_add(i, 1i32);
    }
    if mut_index.is_none() {
        return false;
    };
    let mut mut_index__1_ = mut_index.unwrap();
    let mut _removed: Option<usize> = crate::std_core_list::remove_at_platform_::<usize>(&mut *list, mut_index__1_);
    return true;
}

pub fn node_of(mut a: usize) -> crate::std_net::NodeId {
    return crate::std_net::NodeId { value: {
        let mut __proj__1_: crate::std_runtime_routing::RemoteRef = crate::std_runtime_routing::identity((((a).clone()) as i32));
        __proj__1_.node
    } };
}

pub fn view_set(mut group: usize, mut members: Vec<usize>) {
    let mut ixs: Vec<i32> = vec![];
    for mut m in members.iter().copied() {
        crate::std_core_list::add_platform_::<i32>(&mut ixs, (((m).clone()) as i32));
    }
    crate::std_runtime_routing::view_set((((group).clone()) as i32), ixs);
}

pub fn view_members(mut group: usize) -> Vec<usize> {
    let mut out: Vec<usize> = vec![];
    for mut ix in crate::std_runtime_routing::view_members((((group).clone()) as i32)).iter().copied() {
        crate::std_core_list::add_platform_::<usize>(&mut out, ((ix) as usize));
    }
    return out;
}

pub fn view_version(mut group: usize) -> i64 {
    return crate::std_runtime_routing::view_version((((group).clone()) as i32));
}

pub fn view_refresh(mut group: usize) {
    crate::std_runtime_routing::view_refresh((((group).clone()) as i32));
}

pub fn view_wait(mut group: usize, mut seen: i64, mut nanos: i64) {
    crate::std_runtime_routing::view_wait((((group).clone()) as i32), seen, nanos);
}

#[derive(Clone, Debug, PartialEq)]
pub struct RouteMember {
    pub addr: usize,
    pub local: bool,
}
crate::lent::lent_by_clone!([] RouteMember);

impl crate::wire::__Wire_ for RouteMember {
    fn __name_() -> String {
        "RouteMember".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.addr, out);
        crate::wire::__Wire_::__enc_(&self.local, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            addr: crate::wire::__Wire_::__dec_(r)?,
            local: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RouteView {
    pub members: Vec<crate::std_net::RouteMember>,
    pub version: i64,
}
crate::lent::lent_by_clone!([] RouteView);

impl crate::wire::__Wire_ for RouteView {
    fn __name_() -> String {
        "RouteView".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.members, out);
        crate::wire::__Wire_::__enc_(&self.version, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            members: crate::wire::__Wire_::__dec_(r)?,
            version: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn route_view(mut group: usize) -> crate::std_net::RouteView {
    let mut version: i64 = crate::std_net::view_version(group);
    let mut members: Vec<crate::std_net::RouteMember> = vec![];
    for mut m in crate::std_net::view_members(group).iter().copied() {
        crate::std_core_list::add_platform_::<crate::std_net::RouteMember>(&mut members, crate::std_net::RouteMember { addr: m, local: crate::std_net::eq__NodeId_NodeId_(&crate::std_net::node_of(m), &crate::std_net::this_node()) });
    }
    return crate::std_net::RouteView { members: (members).clone(), version: version };
}

pub fn route_wait(mut group: usize, view: &crate::std_net::RouteView, mut wait: crate::std_time::Duration, config: &crate::std_net::RouteConfig) -> crate::std_time::Duration {
    crate::std_net::view_wait(group, view.version, wait.nanos);
    let mut next: i64 = i64::wrapping_mul(wait.nanos, 2i64);
    if (next > config.max_wait.nanos) {
        return (config.max_wait).clone();
    };
    return crate::std_time::Duration { nanos: next };
}

pub fn default_route_config() -> crate::std_net::RouteConfig {
    return crate::std_net::RouteConfig { first_wait: crate::std_time::Duration { nanos: 1000000i64 }, max_wait: crate::std_time::Duration { nanos: 5000000000i64 } };
}

#[derive(Clone, Debug, PartialEq)]
pub struct RouteConfig {
    pub first_wait: crate::std_time::Duration,
    pub max_wait: crate::std_time::Duration,
}
crate::lent::lent_by_clone!([] RouteConfig);

impl crate::wire::__Wire_ for RouteConfig {
    fn __name_() -> String {
        "RouteConfig".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.first_wait, out);
        crate::wire::__Wire_::__enc_(&self.max_wait, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            first_wait: crate::wire::__Wire_::__dec_(r)?,
            max_wait: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn least_loaded(view: &crate::std_net::RouteView, mut prefer_local: bool) -> Option<usize> {
    let mut best: Option<crate::std_net::RouteMember> = None;
    let mut best_pending: i32 = 0i32;
    for mut a in view.members.iter() {
        let mut load: i32 = crate::std_net::pending(a.addr);
        if best.is_none() {
            best = Some((a).clone());
            best_pending = load;
        } else {
            let mut best__1_ = best.as_ref().unwrap();
            let mut b = best__1_;
            let mut take: bool = if ((prefer_local && a.local) && !(b.local)) {
                true
            } else if ((prefer_local && !(a.local)) && b.local) {
                false
            } else {
                (load < best_pending)
            };
            if take {
                best = Some((a).clone());
                best_pending = load;
            };
        };
    }
    let mut chosen: crate::std_net::RouteMember = if best.is_some() {
        let mut best__2_ = best.as_ref().unwrap();
        best__2_.clone()
    } else {
        return None;
    };
    return Some(chosen.addr);
}

pub trait __Stateless_Leader_: Send + Sync {
    fn leader(&self) -> Option<crate::std_net::NodeId>;
}

pub trait __Stateful_Leader_: Send {
    fn leader(&mut self) -> Option<crate::std_net::NodeId>;
}

pub struct Leader {
    inner: __Inner_Leader_,
}

pub enum __Inner_Leader_ {
    Shared(std::sync::Arc<dyn __Stateless_Leader_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_Leader_>>),
}

impl Clone for Leader {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_Leader_::Shared(h) => __Inner_Leader_::Shared(h.clone()),
            __Inner_Leader_::Locked(h) => __Inner_Leader_::Locked(h.clone()),
        } }
    }
}

impl Leader {
    pub fn shared<__H_: __Stateless_Leader_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Leader_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_Leader_>) -> Self {
        Self { inner: __Inner_Leader_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_Leader_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Leader_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_Leader_>>) -> Self {
        Self { inner: __Inner_Leader_::Locked(inner) }
    }
    pub fn leader(&self) -> Option<crate::std_net::NodeId> {
        match &self.inner {
            __Inner_Leader_::Shared(h) => h.leader(),
            __Inner_Leader_::Locked(h) => h.lock().unwrap().leader(),
        }
    }
}
crate::lent::lent_by_clone!([] Leader);

#[derive(Clone)]
pub struct StaticLeader {
    node: crate::std_net::NodeId,
}
crate::lent::lent_by_clone!([] StaticLeader);

impl StaticLeader {
    pub fn new(node: crate::std_net::NodeId) -> Self {
        Self {
            node
        }
    }
}

impl crate::std_net::__Stateless_Leader_ for StaticLeader {
    fn leader(&self) -> Option<crate::std_net::NodeId> {
        return Some((self.node).clone());
    }
}

pub fn on_leader(leader_: &crate::std_net::Leader, view: &crate::std_net::RouteView) -> Option<usize> {
    let mut l: crate::std_net::NodeId = {
        let mut __pick3_: Option<crate::std_net::NodeId> = leader_.leader();
        if __pick3_.is_some() {
            let mut __pick3__1_ = __pick3_.unwrap();
            __pick3__1_
        } else {
            return None;
        }
    };
    for mut a in view.members.iter() {
        if crate::std_net::eq__NodeId_NodeId_(&crate::std_net::node_of(a.addr), &l) {
            return Some(a.addr);
        };
    }
    return None;
}

pub type __Platform_HostTcpTransport_ = crate::std_net::__Platform_Transport_<crate::platform_std_net::HostTcpTransport>;

impl __Platform_HostTcpTransport_ {
    pub fn new(bind: crate::std_net::NodeEndpoint) -> Self {
        crate::std_net::__Platform_Transport_(crate::platform_std_net::HostTcpTransport::new(bind))
    }
}

pub trait __Stateless_MemNet_: Send + Sync {
    fn attach(&self, at: crate::std_net::NodeEndpoint, sink: usize);
    fn detach(&self, at: crate::std_net::NodeEndpoint);
    fn route(&self, from: crate::std_net::NodeEndpoint, to: crate::std_net::NodeEndpoint, out: crate::scheduler::SalvoReply);
    fn partition(&self, a: crate::std_net::NodeEndpoint, b: crate::std_net::NodeEndpoint);
    fn heal(&self, a: crate::std_net::NodeEndpoint, b: crate::std_net::NodeEndpoint);
    fn kill(&self, node: crate::std_net::NodeEndpoint);
    fn delivered(&self, out: crate::scheduler::SalvoReply);
}

pub trait __Stateful_MemNet_: Send {
    fn attach(&mut self, at: crate::std_net::NodeEndpoint, sink: usize);
    fn detach(&mut self, at: crate::std_net::NodeEndpoint);
    fn route(&mut self, from: crate::std_net::NodeEndpoint, to: crate::std_net::NodeEndpoint, out: crate::scheduler::SalvoReply);
    fn partition(&mut self, a: crate::std_net::NodeEndpoint, b: crate::std_net::NodeEndpoint);
    fn heal(&mut self, a: crate::std_net::NodeEndpoint, b: crate::std_net::NodeEndpoint);
    fn kill(&mut self, node: crate::std_net::NodeEndpoint);
    fn delivered(&mut self, out: crate::scheduler::SalvoReply);
}

pub struct MemNet {
    inner: __Inner_MemNet_,
}

pub enum __Inner_MemNet_ {
    Shared(std::sync::Arc<dyn __Stateless_MemNet_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_MemNet_>>),
}

impl Clone for MemNet {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_MemNet_::Shared(h) => __Inner_MemNet_::Shared(h.clone()),
            __Inner_MemNet_::Locked(h) => __Inner_MemNet_::Locked(h.clone()),
        } }
    }
}

impl MemNet {
    pub fn shared<__H_: __Stateless_MemNet_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_MemNet_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_MemNet_>) -> Self {
        Self { inner: __Inner_MemNet_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_MemNet_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_MemNet_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_MemNet_>>) -> Self {
        Self { inner: __Inner_MemNet_::Locked(inner) }
    }
    pub fn attach(&self, at: crate::std_net::NodeEndpoint, sink: usize) {
        match &self.inner {
            __Inner_MemNet_::Shared(h) => h.attach(at, sink),
            __Inner_MemNet_::Locked(h) => h.lock().unwrap().attach(at, sink),
        }
    }
    pub fn detach(&self, at: crate::std_net::NodeEndpoint) {
        match &self.inner {
            __Inner_MemNet_::Shared(h) => h.detach(at),
            __Inner_MemNet_::Locked(h) => h.lock().unwrap().detach(at),
        }
    }
    pub fn route(&self, from: crate::std_net::NodeEndpoint, to: crate::std_net::NodeEndpoint, out: crate::scheduler::SalvoReply) {
        match &self.inner {
            __Inner_MemNet_::Shared(h) => h.route(from, to, out),
            __Inner_MemNet_::Locked(h) => h.lock().unwrap().route(from, to, out),
        }
    }
    pub fn partition(&self, a: crate::std_net::NodeEndpoint, b: crate::std_net::NodeEndpoint) {
        match &self.inner {
            __Inner_MemNet_::Shared(h) => h.partition(a, b),
            __Inner_MemNet_::Locked(h) => h.lock().unwrap().partition(a, b),
        }
    }
    pub fn heal(&self, a: crate::std_net::NodeEndpoint, b: crate::std_net::NodeEndpoint) {
        match &self.inner {
            __Inner_MemNet_::Shared(h) => h.heal(a, b),
            __Inner_MemNet_::Locked(h) => h.lock().unwrap().heal(a, b),
        }
    }
    pub fn kill(&self, node: crate::std_net::NodeEndpoint) {
        match &self.inner {
            __Inner_MemNet_::Shared(h) => h.kill(node),
            __Inner_MemNet_::Locked(h) => h.lock().unwrap().kill(node),
        }
    }
    pub fn delivered(&self, out: crate::scheduler::SalvoReply) {
        match &self.inner {
            __Inner_MemNet_::Shared(h) => h.delivered(out),
            __Inner_MemNet_::Locked(h) => h.lock().unwrap().delivered(out),
        }
    }
}
crate::lent::lent_by_clone!([] MemNet);

pub struct MemNetwork {
    listeners: crate::std_core_map::Map<crate::std_net::NodeEndpoint, usize>,
    cuts: crate::std_core_set::Set<String>,
    dead: crate::std_core_set::Set<crate::std_net::NodeEndpoint>,
    count: i32,
    pub __mailbox_capacity_: i32,
    __addr_: Option<usize>,
    __parked_: std::collections::HashMap<u64, __Cont_MemNetwork_>,
}
crate::lent::lent_by_ref!([] MemNetwork);

impl MemNetwork {
    pub fn new() -> Self {
        Self {
            listeners: crate::std_core_map::Mut_Map_platform_::<crate::std_net::NodeEndpoint, usize>(crate::lent::SalvoArray(vec![]), &mut |__a0_: &crate::std_net::NodeEndpoint| crate::std_net::hash__NodeEndpoint_(__a0_), &mut |__a0_: &crate::std_net::NodeEndpoint, __a1_: &crate::std_net::NodeEndpoint| crate::std_net::eq__NodeEndpoint_NodeEndpoint_(__a0_, __a1_)),
            cuts: crate::std_core_set::Mut_Set_platform_::<String>(crate::lent::SalvoArray(vec![]), &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..])),
            dead: crate::std_core_set::Mut_Set_platform_::<crate::std_net::NodeEndpoint>(crate::lent::SalvoArray(vec![]), &mut |__a0_: &crate::std_net::NodeEndpoint| crate::std_net::hash__NodeEndpoint_(__a0_), &mut |__a0_: &crate::std_net::NodeEndpoint, __a1_: &crate::std_net::NodeEndpoint| crate::std_net::eq__NodeEndpoint_NodeEndpoint_(__a0_, __a1_)),
            count: 0i32,
            __mailbox_capacity_: 64i32,
            __addr_: None,
            __parked_: std::collections::HashMap::new()
        }
    }
}

impl crate::std_net::__Stateful_MemNet_ for MemNetwork {
    fn attach(&mut self, at: crate::std_net::NodeEndpoint, sink: usize) {
        crate::std_core_set::remove_platform_::<crate::std_net::NodeEndpoint>(&mut self.dead, &at, &mut |__a0_: &crate::std_net::NodeEndpoint| crate::std_net::hash__NodeEndpoint_(__a0_), &mut |__a0_: &crate::std_net::NodeEndpoint, __a1_: &crate::std_net::NodeEndpoint| crate::std_net::eq__NodeEndpoint_NodeEndpoint_(__a0_, __a1_));
        crate::std_core_map::put_platform_::<crate::std_net::NodeEndpoint, usize>(&mut self.listeners, at, sink, &mut |__a0_: &crate::std_net::NodeEndpoint| crate::std_net::hash__NodeEndpoint_(__a0_), &mut |__a0_: &crate::std_net::NodeEndpoint, __a1_: &crate::std_net::NodeEndpoint| crate::std_net::eq__NodeEndpoint_NodeEndpoint_(__a0_, __a1_));
    }
    fn detach(&mut self, at: crate::std_net::NodeEndpoint) {
        crate::std_core_map::remove_platform_::<crate::std_net::NodeEndpoint, usize>(&mut self.listeners, &at, &mut |__a0_: &crate::std_net::NodeEndpoint| crate::std_net::hash__NodeEndpoint_(__a0_), &mut |__a0_: &crate::std_net::NodeEndpoint, __a1_: &crate::std_net::NodeEndpoint| crate::std_net::eq__NodeEndpoint_NodeEndpoint_(__a0_, __a1_));
    }
    fn route(&mut self, from: crate::std_net::NodeEndpoint, to: crate::std_net::NodeEndpoint, out: crate::scheduler::SalvoReply) {
        if (crate::std_core_set::contains_platform_::<crate::std_net::NodeEndpoint>(&self.dead, &to, &mut |__a0_: &crate::std_net::NodeEndpoint| crate::std_net::hash__NodeEndpoint_(__a0_), &mut |__a0_: &crate::std_net::NodeEndpoint, __a1_: &crate::std_net::NodeEndpoint| crate::std_net::eq__NodeEndpoint_NodeEndpoint_(__a0_, __a1_)) || crate::std_core_set::contains_platform_::<String>(&self.cuts, &crate::std_net::cut_key(&from, &to), &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..]))) {
            crate::scheduler::salvo_reply_wire::<Option<usize>>(out, None);
            return;
        };
        let mut sink: Option<usize> = { match crate::std_core_map::get_platform_(&self.listeners, &to, &mut |__a0_: &crate::std_net::NodeEndpoint| crate::std_net::hash__NodeEndpoint_(__a0_), &mut |__a0_: &crate::std_net::NodeEndpoint, __a1_: &crate::std_net::NodeEndpoint| crate::std_net::eq__NodeEndpoint_NodeEndpoint_(__a0_, __a1_)) { Some(__l1__) => Some(self.listeners[__l1__]), None => None } };
        if sink.is_none() {
            crate::scheduler::salvo_reply_wire::<Option<usize>>(out, None);
            return;
        };
        self.count = i32::wrapping_add(self.count, 1i32);
        let mut sink__1_ = sink.unwrap();
        crate::scheduler::salvo_reply_wire::<Option<usize>>(out, Some(sink__1_));
    }
    fn partition(&mut self, a: crate::std_net::NodeEndpoint, b: crate::std_net::NodeEndpoint) {
        crate::std_core_set::add_platform_::<String>(&mut self.cuts, crate::std_net::cut_key(&a, &b), &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..]));
        crate::std_core_set::add_platform_::<String>(&mut self.cuts, crate::std_net::cut_key(&b, &a), &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..]));
    }
    fn heal(&mut self, a: crate::std_net::NodeEndpoint, b: crate::std_net::NodeEndpoint) {
        crate::std_core_set::remove_platform_::<String>(&mut self.cuts, &crate::std_net::cut_key(&a, &b), &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..]));
        crate::std_core_set::remove_platform_::<String>(&mut self.cuts, &crate::std_net::cut_key(&b, &a), &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..]));
    }
    fn kill(&mut self, node: crate::std_net::NodeEndpoint) {
        crate::std_core_map::remove_platform_::<crate::std_net::NodeEndpoint, usize>(&mut self.listeners, &node, &mut |__a0_: &crate::std_net::NodeEndpoint| crate::std_net::hash__NodeEndpoint_(__a0_), &mut |__a0_: &crate::std_net::NodeEndpoint, __a1_: &crate::std_net::NodeEndpoint| crate::std_net::eq__NodeEndpoint_NodeEndpoint_(__a0_, __a1_));
        crate::std_core_set::add_platform_::<crate::std_net::NodeEndpoint>(&mut self.dead, node, &mut |__a0_: &crate::std_net::NodeEndpoint| crate::std_net::hash__NodeEndpoint_(__a0_), &mut |__a0_: &crate::std_net::NodeEndpoint, __a1_: &crate::std_net::NodeEndpoint| crate::std_net::eq__NodeEndpoint_NodeEndpoint_(__a0_, __a1_));
    }
    fn delivered(&mut self, out: crate::scheduler::SalvoReply) {
        crate::scheduler::salvo_reply_wire::<i32>(out, self.count);
    }
}

pub struct __Actor_MemNetwork_ {
    handler: MemNetwork,
}

impl __Actor_MemNetwork_ {
    pub fn new(handler: MemNetwork) -> Self {
        Self { handler }
    }
}

impl crate::scheduler::SalvoActor for __Actor_MemNetwork_ {
    fn handle(&mut self, _ctx: &crate::scheduler::SalvoCtx, msg: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let msg = *msg.downcast::<crate::std_net::__Msg_MemNet_>().expect("message of this protocol");
        crate::std_net::__dispatch_MemNetwork_MemNet_(&mut self.handler, msg);
    }

    fn resume(&mut self, _ctx: &crate::scheduler::SalvoCtx, slot: u64, value: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let Some(__cont_) = self.handler.__parked_.remove(&slot) else {
            return; // a reply whose continuation is gone: nothing to run
        };
        match __cont_ {
            __Cont_MemNetwork_::Attach(at) => crate::std_net::__dispatch_MemNetwork_MemNet_(&mut self.handler, crate::std_net::__Msg_MemNet_::Attach(at, *value.downcast::<usize>().expect("the awaited answer"))),
            __Cont_MemNetwork_::Detach => crate::std_net::__dispatch_MemNetwork_MemNet_(&mut self.handler, crate::std_net::__Msg_MemNet_::Detach(*value.downcast::<crate::std_net::NodeEndpoint>().expect("the awaited answer"))),
            __Cont_MemNetwork_::Route(from, to) => crate::std_net::__dispatch_MemNetwork_MemNet_(&mut self.handler, crate::std_net::__Msg_MemNet_::Route(from, to, *value.downcast::<crate::scheduler::SalvoReply>().expect("the awaited answer"))),
            __Cont_MemNetwork_::Partition(a) => crate::std_net::__dispatch_MemNetwork_MemNet_(&mut self.handler, crate::std_net::__Msg_MemNet_::Partition(a, *value.downcast::<crate::std_net::NodeEndpoint>().expect("the awaited answer"))),
            __Cont_MemNetwork_::Heal(a) => crate::std_net::__dispatch_MemNetwork_MemNet_(&mut self.handler, crate::std_net::__Msg_MemNet_::Heal(a, *value.downcast::<crate::std_net::NodeEndpoint>().expect("the awaited answer"))),
            __Cont_MemNetwork_::Kill => crate::std_net::__dispatch_MemNetwork_MemNet_(&mut self.handler, crate::std_net::__Msg_MemNet_::Kill(*value.downcast::<crate::std_net::NodeEndpoint>().expect("the awaited answer"))),
            __Cont_MemNetwork_::Delivered => crate::std_net::__dispatch_MemNetwork_MemNet_(&mut self.handler, crate::std_net::__Msg_MemNet_::Delivered(*value.downcast::<crate::scheduler::SalvoReply>().expect("the awaited answer"))),
        }
    }

    fn decode_reply(&self, slot: u64, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
        match self.handler.__parked_.get(&slot)? {
            __Cont_MemNetwork_::Attach{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<usize>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
            __Cont_MemNetwork_::Detach{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<crate::std_net::NodeEndpoint>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
            __Cont_MemNetwork_::Route{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<crate::scheduler::SalvoReply>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
            __Cont_MemNetwork_::Partition{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<crate::std_net::NodeEndpoint>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
            __Cont_MemNetwork_::Heal{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<crate::std_net::NodeEndpoint>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
            __Cont_MemNetwork_::Kill{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<crate::std_net::NodeEndpoint>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
            __Cont_MemNetwork_::Delivered{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<crate::scheduler::SalvoReply>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
        }
    }
}

pub const __DECODE_MemNetwork_: Option<crate::scheduler::MsgDecoder> = Some(__decode_msg_MemNetwork_);
fn __decode_msg_MemNetwork_(proto: &str, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
    if proto == crate::std_net::__PROTO_MemNet_ {
        return crate::wire::salvo_decode::<crate::std_net::__Msg_MemNet_>(payload).map(|__m_| std::boxed::Box::new(__m_) as crate::scheduler::SalvoMsg);
    }
    None
}

#[derive(Clone)]
pub struct MemTransport {
    me: crate::std_net::NodeEndpoint,
    net: usize,
}
crate::lent::lent_by_clone!([] MemTransport);

impl MemTransport {
    pub fn new(me: crate::std_net::NodeEndpoint, net: usize) -> Self {
        Self {
            me,
            net
        }
    }
}

impl crate::std_net::__Stateless_Transport_ for MemTransport {
    fn listen(&self, at: &crate::std_net::NodeEndpoint, sink: usize) -> crate::std_core_result::Result<(), crate::std_net::NetError> {
        crate::scheduler::salvo_send_wire(self.net, crate::std_net::__Msg_MemNet_::Attach((at).clone(), sink), crate::std_net::__PROTO_MemNet_);
        return crate::std_core_result::Result::Ok(());
    }
    fn unlisten(&self, at: &crate::std_net::NodeEndpoint) {
        crate::scheduler::salvo_send_wire(self.net, crate::std_net::__Msg_MemNet_::Detach((at).clone()), crate::std_net::__PROTO_MemNet_);
    }
    fn deliver(&self, to: &crate::std_net::NodeEndpoint, frame: crate::std_core_bytes::Bytes) -> crate::std_core_result::Result<(), crate::std_net::NetError> {
        let mut sink: Option<usize> = {
            let (mut out, __wid_) = crate::scheduler::salvo_waiter();
            crate::scheduler::salvo_waiter_decoder(__wid_, (|__b_: &[u8]| crate::wire::salvo_decode::<Option<usize>>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg)));
            crate::scheduler::salvo_send_wire(self.net, crate::std_net::__Msg_MemNet_::Route((self.me).clone(), (to).clone(), out), crate::std_net::__PROTO_MemNet_);
            *crate::scheduler::salvo_wait(__wid_).downcast::<Option<usize>>().expect("the awaited answer")
        };
        if sink.is_none() {
            return crate::std_core_result::Result::Err(crate::std_net::NetError::Unreachable(crate::std_net::Unreachable { to: (to).clone() }));
        };
        let mut sink__1_ = sink.unwrap();
        crate::scheduler::salvo_send_wire(sink__1_, crate::std_net::__Msg_Inbound_::ReceiveFrame((self.me).clone(), frame), crate::std_net::__PROTO_Inbound_);
        return crate::std_core_result::Result::Ok(());
    }
    fn local_endpoint(&self) -> crate::std_net::NodeEndpoint {
        return (self.me).clone();
    }
}

pub fn cut_key(a: &crate::std_net::NodeEndpoint, b: &crate::std_net::NodeEndpoint) -> String {
    return format!("{}>{}", crate::std_net::to_str__NodeEndpoint_(a), crate::std_net::to_str__NodeEndpoint_(b));
}

#[derive(Clone, Debug, PartialEq)]
pub enum HandshakeReply {
    PeerHello(crate::std_net::PeerHello),
    PeerGone(crate::std_net::PeerGone),
    PeerIntro(crate::std_net::PeerIntro),
}
crate::lent::lent_by_clone!([] HandshakeReply);

impl crate::wire::__Wire_ for HandshakeReply {
    fn __arm_(&self) -> Option<String> {
        Some(match self {
            HandshakeReply::PeerHello(_) => "PeerHello",
            HandshakeReply::PeerGone(_) => "PeerGone",
            HandshakeReply::PeerIntro(_) => "PeerIntro",
        }.to_string())
    }
    fn __name_() -> String {
        "HandshakeReply".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            HandshakeReply::PeerHello(v) => {
                crate::wire::__enc_name_("PeerHello", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            HandshakeReply::PeerGone(v) => {
                crate::wire::__enc_name_("PeerGone", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            HandshakeReply::PeerIntro(v) => {
                crate::wire::__enc_name_("PeerIntro", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "PeerHello" => Some(HandshakeReply::PeerHello(crate::wire::__Wire_::__dec_(r)?)),
            "PeerGone" => Some(HandshakeReply::PeerGone(crate::wire::__Wire_::__dec_(r)?)),
            "PeerIntro" => Some(HandshakeReply::PeerIntro(crate::wire::__Wire_::__dec_(r)?)),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct InboundReceiveFrame {
    pub from: crate::std_net::NodeEndpoint,
    pub frame: crate::std_core_bytes::Bytes,
}
crate::lent::lent_by_clone!([] InboundReceiveFrame);

impl crate::wire::__Wire_ for InboundReceiveFrame {
    fn __name_() -> String {
        "Inbound.ReceiveFrame".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.from, out);
        crate::wire::__Wire_::__enc_(&self.frame, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            from: crate::wire::__Wire_::__dec_(r)?,
            frame: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct OutboundSendFrame {
    pub to: crate::std_net::NodeEndpoint,
    pub frame: crate::std_core_bytes::Bytes,
}
crate::lent::lent_by_clone!([] OutboundSendFrame);

impl crate::wire::__Wire_ for OutboundSendFrame {
    fn __name_() -> String {
        "Outbound.SendFrame".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.to, out);
        crate::wire::__Wire_::__enc_(&self.frame, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            to: crate::wire::__Wire_::__dec_(r)?,
            frame: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub struct NodeGroupMembers {
    pub out: crate::scheduler::SalvoReply,
}
crate::lent::lent_by_ref!([] NodeGroupMembers);

impl std::fmt::Debug for NodeGroupMembers {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NodeGroup.Members")
            .field("out", &"<opaque>")
            .finish()
    }
}

impl crate::wire::__Wire_ for NodeGroupMembers {
    fn __name_() -> String {
        "NodeGroup.Members".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.out, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            out: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NodeGroupSubscribe {
    pub w: usize,
}
crate::lent::lent_by_clone!([] NodeGroupSubscribe);

impl crate::wire::__Wire_ for NodeGroupSubscribe {
    fn __name_() -> String {
        "NodeGroup.Subscribe".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.w, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            w: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NodeGroupLeave {
}
crate::lent::lent_by_clone!([] NodeGroupLeave);

impl crate::wire::__Wire_ for NodeGroupLeave {
    fn __name_() -> String {
        "NodeGroup.Leave".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NodeGroupWatcherJoined {
    pub n: crate::std_net::Node,
}
crate::lent::lent_by_clone!([] NodeGroupWatcherJoined);

impl crate::wire::__Wire_ for NodeGroupWatcherJoined {
    fn __name_() -> String {
        "NodeGroupWatcher.Joined".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.n, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            n: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NodeGroupWatcherLeft {
    pub n: crate::std_net::Node,
    pub why: String,
}
crate::lent::lent_by_clone!([] NodeGroupWatcherLeft);

impl crate::wire::__Wire_ for NodeGroupWatcherLeft {
    fn __name_() -> String {
        "NodeGroupWatcher.Left".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.n, out);
        crate::wire::__Wire_::__enc_(&self.why, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            n: crate::wire::__Wire_::__dec_(r)?,
            why: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MemNetAttach {
    pub at: crate::std_net::NodeEndpoint,
    pub sink: usize,
}
crate::lent::lent_by_clone!([] MemNetAttach);

impl crate::wire::__Wire_ for MemNetAttach {
    fn __name_() -> String {
        "MemNet.Attach".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.at, out);
        crate::wire::__Wire_::__enc_(&self.sink, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            at: crate::wire::__Wire_::__dec_(r)?,
            sink: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MemNetDetach {
    pub at: crate::std_net::NodeEndpoint,
}
crate::lent::lent_by_clone!([] MemNetDetach);

impl crate::wire::__Wire_ for MemNetDetach {
    fn __name_() -> String {
        "MemNet.Detach".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.at, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            at: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub struct MemNetRoute {
    pub from: crate::std_net::NodeEndpoint,
    pub to: crate::std_net::NodeEndpoint,
    pub out: crate::scheduler::SalvoReply,
}
crate::lent::lent_by_ref!([] MemNetRoute);

impl std::fmt::Debug for MemNetRoute {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MemNet.Route")
            .field("from", &self.from)
            .field("to", &self.to)
            .field("out", &"<opaque>")
            .finish()
    }
}

impl crate::wire::__Wire_ for MemNetRoute {
    fn __name_() -> String {
        "MemNet.Route".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.from, out);
        crate::wire::__Wire_::__enc_(&self.to, out);
        crate::wire::__Wire_::__enc_(&self.out, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            from: crate::wire::__Wire_::__dec_(r)?,
            to: crate::wire::__Wire_::__dec_(r)?,
            out: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MemNetPartition {
    pub a: crate::std_net::NodeEndpoint,
    pub b: crate::std_net::NodeEndpoint,
}
crate::lent::lent_by_clone!([] MemNetPartition);

impl crate::wire::__Wire_ for MemNetPartition {
    fn __name_() -> String {
        "MemNet.Partition".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.a, out);
        crate::wire::__Wire_::__enc_(&self.b, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            a: crate::wire::__Wire_::__dec_(r)?,
            b: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MemNetHeal {
    pub a: crate::std_net::NodeEndpoint,
    pub b: crate::std_net::NodeEndpoint,
}
crate::lent::lent_by_clone!([] MemNetHeal);

impl crate::wire::__Wire_ for MemNetHeal {
    fn __name_() -> String {
        "MemNet.Heal".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.a, out);
        crate::wire::__Wire_::__enc_(&self.b, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            a: crate::wire::__Wire_::__dec_(r)?,
            b: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MemNetKill {
    pub node: crate::std_net::NodeEndpoint,
}
crate::lent::lent_by_clone!([] MemNetKill);

impl crate::wire::__Wire_ for MemNetKill {
    fn __name_() -> String {
        "MemNet.Kill".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.node, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            node: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub struct MemNetDelivered {
    pub out: crate::scheduler::SalvoReply,
}
crate::lent::lent_by_ref!([] MemNetDelivered);

impl std::fmt::Debug for MemNetDelivered {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MemNet.Delivered")
            .field("out", &"<opaque>")
            .finish()
    }
}

impl crate::wire::__Wire_ for MemNetDelivered {
    fn __name_() -> String {
        "MemNet.Delivered".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.out, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            out: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn cmp(a: &crate::std_net::NodeEndpoint, b: &crate::std_net::NodeEndpoint) -> i32 {
    let mut c: i32 = (Ord::cmp(&a.host[..], &b.host[..]) as i32);
    if (c != 0i32) {
        return c;
    };
    let mut c__1_: i32 = (Ord::cmp(&(a.port), &(b.port)) as i32);
    if (c__1_ != 0i32) {
        return c__1_;
    };
    return 0i32;
}

pub fn hash__NodeEndpoint_(value: &crate::std_net::NodeEndpoint) -> i64 {
    let mut h: i64 = 17i64;
    h = crate::std_core_compare::mix_hash(h, { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&value.host[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) });
    h = crate::std_core_compare::mix_hash(h, { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(value.port), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) });
    return h;
}

pub fn eq__NodeEndpoint_NodeEndpoint_(a: &crate::std_net::NodeEndpoint, b: &crate::std_net::NodeEndpoint) -> bool {
    if !((&a.host[..] == &b.host[..])) {
        return false;
    };
    if !(((a.port) == (b.port))) {
        return false;
    };
    return true;
}

pub fn hash__NodeId_(value: &crate::std_net::NodeId) -> i64 {
    let mut h: i64 = 17i64;
    h = crate::std_core_compare::mix_hash(h, { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(value.value), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) });
    return h;
}

pub fn eq__NodeId_NodeId_(a: &crate::std_net::NodeId, b: &crate::std_net::NodeId) -> bool {
    if !(((a.value) == (b.value))) {
        return false;
    };
    return true;
}

pub fn hash__Node_(value: &crate::std_net::Node) -> i64 {
    let mut h: i64 = 17i64;
    h = crate::std_core_compare::mix_hash(h, crate::std_net::hash__NodeId_(&value.id));
    h = crate::std_core_compare::mix_hash(h, crate::std_net::hash__NodeEndpoint_(&value.at));
    return h;
}

pub fn eq__Node_Node_(a: &crate::std_net::Node, b: &crate::std_net::Node) -> bool {
    if !(crate::std_net::eq__NodeId_NodeId_(&a.id, &b.id)) {
        return false;
    };
    if !(crate::std_net::eq__NodeEndpoint_NodeEndpoint_(&a.at, &b.at)) {
        return false;
    };
    return true;
}

pub enum __Msg_Inbound_ {
    ReceiveFrame(crate::std_net::NodeEndpoint, crate::std_core_bytes::Bytes),
}
crate::lent::lent_by_ref!([] __Msg_Inbound_);

impl crate::wire::__Wire_ for __Msg_Inbound_ {
    fn __name_() -> String {
        "__Msg_Inbound_".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            __Msg_Inbound_::ReceiveFrame(__p0_, __p1_) => {
                crate::wire::__enc_name_("receive_frame", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
                crate::wire::__Wire_::__enc_(__p1_, out);
            }
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "receive_frame" => Some(__Msg_Inbound_::ReceiveFrame(crate::wire::__Wire_::__dec_(r)?, crate::wire::__Wire_::__dec_(r)?)),
            _ => None,
        }
    }
}

/// [actor-protocol-hash] The canonical hash of `Inbound`.
pub const __PROTO_Inbound_: &str = "8e46ddb2a3e90b03";

pub enum __Msg_Outbound_ {
    SendFrame(crate::std_net::NodeEndpoint, crate::std_core_bytes::Bytes),
}
crate::lent::lent_by_ref!([] __Msg_Outbound_);

impl crate::wire::__Wire_ for __Msg_Outbound_ {
    fn __name_() -> String {
        "__Msg_Outbound_".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            __Msg_Outbound_::SendFrame(__p0_, __p1_) => {
                crate::wire::__enc_name_("send_frame", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
                crate::wire::__Wire_::__enc_(__p1_, out);
            }
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "send_frame" => Some(__Msg_Outbound_::SendFrame(crate::wire::__Wire_::__dec_(r)?, crate::wire::__Wire_::__dec_(r)?)),
            _ => None,
        }
    }
}

/// [actor-protocol-hash] The canonical hash of `Outbound`.
pub const __PROTO_Outbound_: &str = "e754249e848e9986";

pub enum __Msg_NodeGroup_ {
    Members(crate::scheduler::SalvoReply),
    Subscribe(usize),
    Leave,
}
crate::lent::lent_by_ref!([] __Msg_NodeGroup_);

impl crate::wire::__Wire_ for __Msg_NodeGroup_ {
    fn __name_() -> String {
        "__Msg_NodeGroup_".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            __Msg_NodeGroup_::Members(__p0_) => {
                crate::wire::__enc_name_("members", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
            }
            __Msg_NodeGroup_::Subscribe(__p0_) => {
                crate::wire::__enc_name_("subscribe", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
            }
            __Msg_NodeGroup_::Leave => crate::wire::__enc_name_("leave", out),
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "members" => Some(__Msg_NodeGroup_::Members(crate::wire::__Wire_::__dec_(r)?)),
            "subscribe" => Some(__Msg_NodeGroup_::Subscribe(crate::wire::__Wire_::__dec_(r)?)),
            "leave" => Some(__Msg_NodeGroup_::Leave),
            _ => None,
        }
    }
}

/// [actor-protocol-hash] The canonical hash of `NodeGroup`.
pub const __PROTO_NodeGroup_: &str = "c0b5f9f569a14151";

pub enum __Msg_NodeGroupWatcher_ {
    Joined(crate::std_net::Node),
    Left(crate::std_net::Node, String),
}
crate::lent::lent_by_ref!([] __Msg_NodeGroupWatcher_);

impl crate::wire::__Wire_ for __Msg_NodeGroupWatcher_ {
    fn __name_() -> String {
        "__Msg_NodeGroupWatcher_".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            __Msg_NodeGroupWatcher_::Joined(__p0_) => {
                crate::wire::__enc_name_("joined", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
            }
            __Msg_NodeGroupWatcher_::Left(__p0_, __p1_) => {
                crate::wire::__enc_name_("left", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
                crate::wire::__Wire_::__enc_(__p1_, out);
            }
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "joined" => Some(__Msg_NodeGroupWatcher_::Joined(crate::wire::__Wire_::__dec_(r)?)),
            "left" => Some(__Msg_NodeGroupWatcher_::Left(crate::wire::__Wire_::__dec_(r)?, crate::wire::__Wire_::__dec_(r)?)),
            _ => None,
        }
    }
}

/// [actor-protocol-hash] The canonical hash of `NodeGroupWatcher`.
pub const __PROTO_NodeGroupWatcher_: &str = "db3e0aa5831c2e44";

pub enum __Msg_ActorGroup_ {
    Join(usize),
    Leave(usize),
    Members(crate::scheduler::SalvoReply),
    Subscribe(usize),
    Refresh,
}
crate::lent::lent_by_ref!([] __Msg_ActorGroup_);

impl crate::wire::__Wire_ for __Msg_ActorGroup_ {
    fn __name_() -> String {
        "__Msg_ActorGroup_".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            __Msg_ActorGroup_::Join(__p0_) => {
                crate::wire::__enc_name_("join", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
            }
            __Msg_ActorGroup_::Leave(__p0_) => {
                crate::wire::__enc_name_("leave", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
            }
            __Msg_ActorGroup_::Members(__p0_) => {
                crate::wire::__enc_name_("members", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
            }
            __Msg_ActorGroup_::Subscribe(__p0_) => {
                crate::wire::__enc_name_("subscribe", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
            }
            __Msg_ActorGroup_::Refresh => crate::wire::__enc_name_("refresh", out),
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "join" => Some(__Msg_ActorGroup_::Join(crate::wire::__Wire_::__dec_(r)?)),
            "leave" => Some(__Msg_ActorGroup_::Leave(crate::wire::__Wire_::__dec_(r)?)),
            "members" => Some(__Msg_ActorGroup_::Members(crate::wire::__Wire_::__dec_(r)?)),
            "subscribe" => Some(__Msg_ActorGroup_::Subscribe(crate::wire::__Wire_::__dec_(r)?)),
            "refresh" => Some(__Msg_ActorGroup_::Refresh),
            _ => None,
        }
    }
}

/// [actor-protocol-hash] The canonical hash of `ActorGroup`.
pub const __PROTO_ActorGroup_: &str = "ec55c793b6e98de6";

pub enum __Msg_ActorGroupWatcher_ {
    Joined(usize),
    Left(usize),
}
crate::lent::lent_by_ref!([] __Msg_ActorGroupWatcher_);

impl crate::wire::__Wire_ for __Msg_ActorGroupWatcher_ {
    fn __name_() -> String {
        "__Msg_ActorGroupWatcher_".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            __Msg_ActorGroupWatcher_::Joined(__p0_) => {
                crate::wire::__enc_name_("joined", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
            }
            __Msg_ActorGroupWatcher_::Left(__p0_) => {
                crate::wire::__enc_name_("left", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
            }
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "joined" => Some(__Msg_ActorGroupWatcher_::Joined(crate::wire::__Wire_::__dec_(r)?)),
            "left" => Some(__Msg_ActorGroupWatcher_::Left(crate::wire::__Wire_::__dec_(r)?)),
            _ => None,
        }
    }
}

/// [actor-protocol-hash] The canonical hash of `ActorGroupWatcher`.
pub const __PROTO_ActorGroupWatcher_: &str = "286f4bc93c017b27";

pub enum __Msg_MemNet_ {
    Attach(crate::std_net::NodeEndpoint, usize),
    Detach(crate::std_net::NodeEndpoint),
    Route(crate::std_net::NodeEndpoint, crate::std_net::NodeEndpoint, crate::scheduler::SalvoReply),
    Partition(crate::std_net::NodeEndpoint, crate::std_net::NodeEndpoint),
    Heal(crate::std_net::NodeEndpoint, crate::std_net::NodeEndpoint),
    Kill(crate::std_net::NodeEndpoint),
    Delivered(crate::scheduler::SalvoReply),
}
crate::lent::lent_by_ref!([] __Msg_MemNet_);

impl crate::wire::__Wire_ for __Msg_MemNet_ {
    fn __name_() -> String {
        "__Msg_MemNet_".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            __Msg_MemNet_::Attach(__p0_, __p1_) => {
                crate::wire::__enc_name_("attach", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
                crate::wire::__Wire_::__enc_(__p1_, out);
            }
            __Msg_MemNet_::Detach(__p0_) => {
                crate::wire::__enc_name_("detach", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
            }
            __Msg_MemNet_::Route(__p0_, __p1_, __p2_) => {
                crate::wire::__enc_name_("route", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
                crate::wire::__Wire_::__enc_(__p1_, out);
                crate::wire::__Wire_::__enc_(__p2_, out);
            }
            __Msg_MemNet_::Partition(__p0_, __p1_) => {
                crate::wire::__enc_name_("partition", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
                crate::wire::__Wire_::__enc_(__p1_, out);
            }
            __Msg_MemNet_::Heal(__p0_, __p1_) => {
                crate::wire::__enc_name_("heal", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
                crate::wire::__Wire_::__enc_(__p1_, out);
            }
            __Msg_MemNet_::Kill(__p0_) => {
                crate::wire::__enc_name_("kill", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
            }
            __Msg_MemNet_::Delivered(__p0_) => {
                crate::wire::__enc_name_("delivered", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
            }
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "attach" => Some(__Msg_MemNet_::Attach(crate::wire::__Wire_::__dec_(r)?, crate::wire::__Wire_::__dec_(r)?)),
            "detach" => Some(__Msg_MemNet_::Detach(crate::wire::__Wire_::__dec_(r)?)),
            "route" => Some(__Msg_MemNet_::Route(crate::wire::__Wire_::__dec_(r)?, crate::wire::__Wire_::__dec_(r)?, crate::wire::__Wire_::__dec_(r)?)),
            "partition" => Some(__Msg_MemNet_::Partition(crate::wire::__Wire_::__dec_(r)?, crate::wire::__Wire_::__dec_(r)?)),
            "heal" => Some(__Msg_MemNet_::Heal(crate::wire::__Wire_::__dec_(r)?, crate::wire::__Wire_::__dec_(r)?)),
            "kill" => Some(__Msg_MemNet_::Kill(crate::wire::__Wire_::__dec_(r)?)),
            "delivered" => Some(__Msg_MemNet_::Delivered(crate::wire::__Wire_::__dec_(r)?)),
            _ => None,
        }
    }
}

/// [actor-protocol-hash] The canonical hash of `MemNet`.
pub const __PROTO_MemNet_: &str = "1fb525e596c94ad4";

pub enum __Cont_Sending_ {
    SendFrame(crate::std_net::NodeEndpoint),
}
crate::lent::lent_by_ref!([] __Cont_Sending_);

pub enum __Cont_Receiving_ {
    ReceiveFrame(crate::std_net::NodeEndpoint),
}
crate::lent::lent_by_ref!([] __Cont_Receiving_);

pub enum __Cont_StaticNodeGroup_ {
    Members,
    Subscribe,
    Control(crate::std_net::NodeId),
}
crate::lent::lent_by_ref!([] __Cont_StaticNodeGroup_);

pub enum __Priv_StaticNodeGroup_ {
    Init,
    Control(crate::std_net::NodeId, crate::std_core_bytes::Bytes),
}
crate::lent::lent_by_ref!([] __Priv_StaticNodeGroup_);

pub enum __Cont_GossipNodeGroup_ {
    Members,
    Subscribe,
    Control(crate::std_net::NodeId),
}
crate::lent::lent_by_ref!([] __Cont_GossipNodeGroup_);

pub enum __Priv_GossipNodeGroup_ {
    Init,
    Control(crate::std_net::NodeId, crate::std_core_bytes::Bytes),
}
crate::lent::lent_by_ref!([] __Priv_GossipNodeGroup_);

pub enum __Cont_ActorGrouping_ {
    Join,
    Leave,
    Members,
    Subscribe,
    Joined,
    Left(crate::std_net::Node),
    Control(crate::std_net::NodeId),
}
crate::lent::lent_by_ref!([] __Cont_ActorGrouping_);

pub enum __Priv_ActorGrouping_ {
    Init,
    Control(crate::std_net::NodeId, crate::std_core_bytes::Bytes),
}
crate::lent::lent_by_ref!([] __Priv_ActorGrouping_);

pub enum __Cont_MemNetwork_ {
    Attach(crate::std_net::NodeEndpoint),
    Detach,
    Route(crate::std_net::NodeEndpoint, crate::std_net::NodeEndpoint),
    Partition(crate::std_net::NodeEndpoint),
    Heal(crate::std_net::NodeEndpoint),
    Kill,
    Delivered,
}
crate::lent::lent_by_ref!([] __Cont_MemNetwork_);

#[derive(Clone)]
pub struct __Stub_Inbound_ {
    addr_: usize,
}
crate::lent::lent_by_clone!([] __Stub_Inbound_);

impl __Stub_Inbound_ {
    pub fn new(addr_: usize) -> Self {
        Self {
            addr_
        }
    }
}

impl crate::std_net::__Stateless_Inbound_ for __Stub_Inbound_ {
    fn receive_frame(&self, from: crate::std_net::NodeEndpoint, frame: crate::std_core_bytes::Bytes) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::std_net::__Msg_Inbound_::ReceiveFrame(from, frame), crate::std_net::__PROTO_Inbound_);
    }
}

#[derive(Clone)]
pub struct __Stub_Outbound_ {
    addr_: usize,
}
crate::lent::lent_by_clone!([] __Stub_Outbound_);

impl __Stub_Outbound_ {
    pub fn new(addr_: usize) -> Self {
        Self {
            addr_
        }
    }
}

impl crate::std_net::__Stateless_Outbound_ for __Stub_Outbound_ {
    fn send_frame(&self, to: crate::std_net::NodeEndpoint, frame: crate::std_core_bytes::Bytes) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::std_net::__Msg_Outbound_::SendFrame(to, frame), crate::std_net::__PROTO_Outbound_);
    }
}

#[derive(Clone)]
pub struct __Stub_NodeGroup_ {
    addr_: usize,
}
crate::lent::lent_by_clone!([] __Stub_NodeGroup_);

impl __Stub_NodeGroup_ {
    pub fn new(addr_: usize) -> Self {
        Self {
            addr_
        }
    }
}

impl crate::std_net::__Stateless_NodeGroup_ for __Stub_NodeGroup_ {
    fn members(&self, out: crate::scheduler::SalvoReply) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::std_net::__Msg_NodeGroup_::Members(out), crate::std_net::__PROTO_NodeGroup_);
    }
    fn subscribe(&self, w: usize) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::std_net::__Msg_NodeGroup_::Subscribe(w), crate::std_net::__PROTO_NodeGroup_);
    }
    fn leave(&self) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::std_net::__Msg_NodeGroup_::Leave, crate::std_net::__PROTO_NodeGroup_);
    }
}

#[derive(Clone)]
pub struct __Stub_NodeGroupWatcher_ {
    addr_: usize,
}
crate::lent::lent_by_clone!([] __Stub_NodeGroupWatcher_);

impl __Stub_NodeGroupWatcher_ {
    pub fn new(addr_: usize) -> Self {
        Self {
            addr_
        }
    }
}

impl crate::std_net::__Stateless_NodeGroupWatcher_ for __Stub_NodeGroupWatcher_ {
    fn joined(&self, n: crate::std_net::Node) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::std_net::__Msg_NodeGroupWatcher_::Joined(n), crate::std_net::__PROTO_NodeGroupWatcher_);
    }
    fn left(&self, n: crate::std_net::Node, why: String) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::std_net::__Msg_NodeGroupWatcher_::Left(n, why), crate::std_net::__PROTO_NodeGroupWatcher_);
    }
}

#[derive(Clone)]
pub struct __Stub_ActorGroup_ {
    addr_: usize,
}
crate::lent::lent_by_clone!([] __Stub_ActorGroup_);

impl __Stub_ActorGroup_ {
    pub fn new(addr_: usize) -> Self {
        Self {
            addr_
        }
    }
}

impl crate::std_net::__Stateless_ActorGroup_ for __Stub_ActorGroup_ {
    fn join(&self, member: usize) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::std_net::__Msg_ActorGroup_::Join(member), crate::std_net::__PROTO_ActorGroup_);
    }
    fn leave(&self, member: usize) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::std_net::__Msg_ActorGroup_::Leave(member), crate::std_net::__PROTO_ActorGroup_);
    }
    fn members(&self, out: crate::scheduler::SalvoReply) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::std_net::__Msg_ActorGroup_::Members(out), crate::std_net::__PROTO_ActorGroup_);
    }
    fn subscribe(&self, w: usize) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::std_net::__Msg_ActorGroup_::Subscribe(w), crate::std_net::__PROTO_ActorGroup_);
    }
    fn refresh(&self) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::std_net::__Msg_ActorGroup_::Refresh, crate::std_net::__PROTO_ActorGroup_);
    }
}

#[derive(Clone)]
pub struct __Stub_ActorGroupWatcher_ {
    addr_: usize,
}
crate::lent::lent_by_clone!([] __Stub_ActorGroupWatcher_);

impl __Stub_ActorGroupWatcher_ {
    pub fn new(addr_: usize) -> Self {
        Self {
            addr_
        }
    }
}

impl crate::std_net::__Stateless_ActorGroupWatcher_ for __Stub_ActorGroupWatcher_ {
    fn joined(&self, member: usize) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::std_net::__Msg_ActorGroupWatcher_::Joined(member), crate::std_net::__PROTO_ActorGroupWatcher_);
    }
    fn left(&self, member: usize) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::std_net::__Msg_ActorGroupWatcher_::Left(member), crate::std_net::__PROTO_ActorGroupWatcher_);
    }
}

#[derive(Clone)]
pub struct __Stub_MemNet_ {
    addr_: usize,
}
crate::lent::lent_by_clone!([] __Stub_MemNet_);

impl __Stub_MemNet_ {
    pub fn new(addr_: usize) -> Self {
        Self {
            addr_
        }
    }
}

impl crate::std_net::__Stateless_MemNet_ for __Stub_MemNet_ {
    fn attach(&self, at: crate::std_net::NodeEndpoint, sink: usize) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::std_net::__Msg_MemNet_::Attach(at, sink), crate::std_net::__PROTO_MemNet_);
    }
    fn detach(&self, at: crate::std_net::NodeEndpoint) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::std_net::__Msg_MemNet_::Detach(at), crate::std_net::__PROTO_MemNet_);
    }
    fn route(&self, from: crate::std_net::NodeEndpoint, to: crate::std_net::NodeEndpoint, out: crate::scheduler::SalvoReply) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::std_net::__Msg_MemNet_::Route(from, to, out), crate::std_net::__PROTO_MemNet_);
    }
    fn partition(&self, a: crate::std_net::NodeEndpoint, b: crate::std_net::NodeEndpoint) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::std_net::__Msg_MemNet_::Partition(a, b), crate::std_net::__PROTO_MemNet_);
    }
    fn heal(&self, a: crate::std_net::NodeEndpoint, b: crate::std_net::NodeEndpoint) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::std_net::__Msg_MemNet_::Heal(a, b), crate::std_net::__PROTO_MemNet_);
    }
    fn kill(&self, node: crate::std_net::NodeEndpoint) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::std_net::__Msg_MemNet_::Kill(node), crate::std_net::__PROTO_MemNet_);
    }
    fn delivered(&self, out: crate::scheduler::SalvoReply) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::std_net::__Msg_MemNet_::Delivered(out), crate::std_net::__PROTO_MemNet_);
    }
}

pub fn __dispatch_Sending_Outbound_(__handler_: &mut crate::std_net::Sending, mut __msg_: crate::std_net::__Msg_Outbound_) {
    if matches!(__msg_, crate::std_net::__Msg_Outbound_::SendFrame(..)) {
        let crate::std_net::__Msg_Outbound_::SendFrame(to, frame) = __msg_;
        crate::std_net::__Stateless_Outbound_::send_frame(&mut *__handler_, to, frame);
    };
}

pub fn __dispatch_Receiving_Inbound_(__handler_: &mut crate::std_net::Receiving, mut __msg_: crate::std_net::__Msg_Inbound_) {
    if matches!(__msg_, crate::std_net::__Msg_Inbound_::ReceiveFrame(..)) {
        let crate::std_net::__Msg_Inbound_::ReceiveFrame(from, frame) = __msg_;
        crate::std_net::__Stateless_Inbound_::receive_frame(&mut *__handler_, from, frame);
    };
}

pub fn __dispatch_StaticNodeGroup_NodeGroup_(__handler_: &mut crate::std_net::StaticNodeGroup, mut __msg_: crate::std_net::__Msg_NodeGroup_) {
    if matches!(__msg_, crate::std_net::__Msg_NodeGroup_::Members(..)) {
        let crate::std_net::__Msg_NodeGroup_::Members(out) = __msg_ else { unreachable!() };
        crate::std_net::__Stateful_NodeGroup_::members(&mut *__handler_, out);
    } else if matches!(__msg_, crate::std_net::__Msg_NodeGroup_::Subscribe(..)) {
        let crate::std_net::__Msg_NodeGroup_::Subscribe(w) = __msg_ else { unreachable!() };
        crate::std_net::__Stateful_NodeGroup_::subscribe(&mut *__handler_, w);
    } else {
        let crate::std_net::__Msg_NodeGroup_::Leave = __msg_ else { unreachable!() };
        crate::std_net::__Stateful_NodeGroup_::leave(&mut *__handler_);
    };
}

pub fn __dispatch_priv_StaticNodeGroup_(__handler_: &mut crate::std_net::StaticNodeGroup, mut __msg_: crate::std_net::__Priv_StaticNodeGroup_) {
    if matches!(__msg_, crate::std_net::__Priv_StaticNodeGroup_::Init) {
        let crate::std_net::__Priv_StaticNodeGroup_::Init = __msg_ else { unreachable!() };
        __handler_.init();
    } else {
        let crate::std_net::__Priv_StaticNodeGroup_::Control(from, data) = __msg_ else { unreachable!() };
        __handler_.control(from, data);
    };
}

pub fn __dispatch_GossipNodeGroup_NodeGroup_(__handler_: &mut crate::std_net::GossipNodeGroup, mut __msg_: crate::std_net::__Msg_NodeGroup_) {
    if matches!(__msg_, crate::std_net::__Msg_NodeGroup_::Members(..)) {
        let crate::std_net::__Msg_NodeGroup_::Members(out) = __msg_ else { unreachable!() };
        crate::std_net::__Stateful_NodeGroup_::members(&mut *__handler_, out);
    } else if matches!(__msg_, crate::std_net::__Msg_NodeGroup_::Subscribe(..)) {
        let crate::std_net::__Msg_NodeGroup_::Subscribe(w) = __msg_ else { unreachable!() };
        crate::std_net::__Stateful_NodeGroup_::subscribe(&mut *__handler_, w);
    } else {
        let crate::std_net::__Msg_NodeGroup_::Leave = __msg_ else { unreachable!() };
        crate::std_net::__Stateful_NodeGroup_::leave(&mut *__handler_);
    };
}

pub fn __dispatch_priv_GossipNodeGroup_(__handler_: &mut crate::std_net::GossipNodeGroup, mut __msg_: crate::std_net::__Priv_GossipNodeGroup_) {
    if matches!(__msg_, crate::std_net::__Priv_GossipNodeGroup_::Init) {
        let crate::std_net::__Priv_GossipNodeGroup_::Init = __msg_ else { unreachable!() };
        __handler_.init();
    } else {
        let crate::std_net::__Priv_GossipNodeGroup_::Control(from, data) = __msg_ else { unreachable!() };
        __handler_.control(from, data);
    };
}

pub fn __dispatch_ActorGrouping_ActorGroup_(__handler_: &mut crate::std_net::ActorGrouping, mut __msg_: crate::std_net::__Msg_ActorGroup_) {
    if matches!(__msg_, crate::std_net::__Msg_ActorGroup_::Join(..)) {
        let crate::std_net::__Msg_ActorGroup_::Join(member) = __msg_ else { unreachable!() };
        crate::std_net::__Stateful_ActorGroup_::join(&mut *__handler_, member);
    } else if matches!(__msg_, crate::std_net::__Msg_ActorGroup_::Leave(..)) {
        let crate::std_net::__Msg_ActorGroup_::Leave(member) = __msg_ else { unreachable!() };
        crate::std_net::__Stateful_ActorGroup_::leave(&mut *__handler_, member);
    } else if matches!(__msg_, crate::std_net::__Msg_ActorGroup_::Members(..)) {
        let crate::std_net::__Msg_ActorGroup_::Members(out) = __msg_ else { unreachable!() };
        crate::std_net::__Stateful_ActorGroup_::members(&mut *__handler_, out);
    } else if matches!(__msg_, crate::std_net::__Msg_ActorGroup_::Subscribe(..)) {
        let crate::std_net::__Msg_ActorGroup_::Subscribe(w) = __msg_ else { unreachable!() };
        crate::std_net::__Stateful_ActorGroup_::subscribe(&mut *__handler_, w);
    } else {
        let crate::std_net::__Msg_ActorGroup_::Refresh = __msg_ else { unreachable!() };
        crate::std_net::__Stateful_ActorGroup_::refresh(&mut *__handler_);
    };
}

pub fn __dispatch_ActorGrouping_NodeGroupWatcher_(__handler_: &mut crate::std_net::ActorGrouping, mut __msg_: crate::std_net::__Msg_NodeGroupWatcher_) {
    if matches!(__msg_, crate::std_net::__Msg_NodeGroupWatcher_::Joined(..)) {
        let crate::std_net::__Msg_NodeGroupWatcher_::Joined(n) = __msg_ else { unreachable!() };
        crate::std_net::__Stateful_NodeGroupWatcher_::joined(&mut *__handler_, n);
    } else {
        let crate::std_net::__Msg_NodeGroupWatcher_::Left(n, why) = __msg_ else { unreachable!() };
        crate::std_net::__Stateful_NodeGroupWatcher_::left(&mut *__handler_, n, why);
    };
}

pub fn __dispatch_priv_ActorGrouping_(__handler_: &mut crate::std_net::ActorGrouping, mut __msg_: crate::std_net::__Priv_ActorGrouping_) {
    if matches!(__msg_, crate::std_net::__Priv_ActorGrouping_::Init) {
        let crate::std_net::__Priv_ActorGrouping_::Init = __msg_ else { unreachable!() };
        __handler_.init();
    } else {
        let crate::std_net::__Priv_ActorGrouping_::Control(from, data) = __msg_ else { unreachable!() };
        __handler_.control(from, data);
    };
}

pub fn __dispatch_MemNetwork_MemNet_(__handler_: &mut crate::std_net::MemNetwork, mut __msg_: crate::std_net::__Msg_MemNet_) {
    if matches!(__msg_, crate::std_net::__Msg_MemNet_::Attach(..)) {
        let crate::std_net::__Msg_MemNet_::Attach(at, sink) = __msg_ else { unreachable!() };
        crate::std_net::__Stateful_MemNet_::attach(&mut *__handler_, at, sink);
    } else if matches!(__msg_, crate::std_net::__Msg_MemNet_::Detach(..)) {
        let crate::std_net::__Msg_MemNet_::Detach(at) = __msg_ else { unreachable!() };
        crate::std_net::__Stateful_MemNet_::detach(&mut *__handler_, at);
    } else if matches!(__msg_, crate::std_net::__Msg_MemNet_::Route(..)) {
        let crate::std_net::__Msg_MemNet_::Route(from, to, out) = __msg_ else { unreachable!() };
        crate::std_net::__Stateful_MemNet_::route(&mut *__handler_, from, to, out);
    } else if matches!(__msg_, crate::std_net::__Msg_MemNet_::Partition(..)) {
        let crate::std_net::__Msg_MemNet_::Partition(a, b) = __msg_ else { unreachable!() };
        crate::std_net::__Stateful_MemNet_::partition(&mut *__handler_, a, b);
    } else if matches!(__msg_, crate::std_net::__Msg_MemNet_::Heal(..)) {
        let crate::std_net::__Msg_MemNet_::Heal(a, b) = __msg_ else { unreachable!() };
        crate::std_net::__Stateful_MemNet_::heal(&mut *__handler_, a, b);
    } else if matches!(__msg_, crate::std_net::__Msg_MemNet_::Kill(..)) {
        let crate::std_net::__Msg_MemNet_::Kill(node) = __msg_ else { unreachable!() };
        crate::std_net::__Stateful_MemNet_::kill(&mut *__handler_, node);
    } else {
        let crate::std_net::__Msg_MemNet_::Delivered(out) = __msg_ else { unreachable!() };
        crate::std_net::__Stateful_MemNet_::delivered(&mut *__handler_, out);
    };
}
