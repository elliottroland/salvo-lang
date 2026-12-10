#![allow(non_snake_case, non_camel_case_types, unused_mut, unused_parens, unused_imports, dead_code, unreachable_code, unused_variables, path_statements, unused_must_use, suspicious_double_ref_op, non_upper_case_globals, unused_braces, unused_assignments)]
#[path = "unions/mod.rs"]
pub mod unions;
#[path = "lent.rs"]
pub mod lent;
#[path = "strings.rs"]
pub mod strings;
#[path = "seq.rs"]
pub mod seq;
#[path = "index.rs"]
pub mod index;
#[path = "scheduler.rs"]
pub mod scheduler;
#[path = "hosttime.rs"]
pub mod hosttime;
#[path = "wire.rs"]
pub mod wire;
#[path = "std/core/actor.rs"]
pub mod std_core_actor;
#[path = "std/core/array.rs"]
pub mod std_core_array;
#[path = "std/core/basic.rs"]
pub mod std_core_basic;
#[path = "std/core/buffer.rs"]
pub mod std_core_buffer;
#[path = "std/core/bytes.rs"]
pub mod std_core_bytes;
#[path = "std/core/checked.rs"]
pub mod std_core_checked;
#[path = "std/core/compare.rs"]
pub mod std_core_compare;
#[path = "std/core/console.rs"]
pub mod std_core_console;
#[path = "std/core/deque.rs"]
pub mod std_core_deque;
#[path = "std/core/index.rs"]
pub mod std_core_index;
#[path = "std/core/iterator.rs"]
pub mod std_core_iterator;
#[path = "std/core/list.rs"]
pub mod std_core_list;
#[path = "std/core/map.rs"]
pub mod std_core_map;
#[path = "std/core/nonempty.rs"]
pub mod std_core_nonempty;
#[path = "std/core/range.rs"]
pub mod std_core_range;
#[path = "std/core/ref.rs"]
pub mod std_core_ref;
#[path = "std/core/result.rs"]
pub mod std_core_result;
#[path = "std/core/seq.rs"]
pub mod std_core_seq;
#[path = "std/core/set.rs"]
pub mod std_core_set;
#[path = "std/core/sorted.rs"]
pub mod std_core_sorted;
#[path = "std/core/string.rs"]
pub mod std_core_string;
#[path = "std/net.rs"]
pub mod std_net;
#[path = "std/runtime.rs"]
pub mod std_runtime;
#[path = "std/runtime/routing.rs"]
pub mod std_runtime_routing;
#[path = "std/runtime/timers.rs"]
pub mod std_runtime_timers;
#[path = "std/time.rs"]
pub mod std_time;
#[path = "platform/std/core/buffer.rs"]
pub mod platform_std_core_buffer;
#[path = "platform/std/core/bytes.rs"]
pub mod platform_std_core_bytes;
#[path = "platform/std/core/console.rs"]
pub mod platform_std_core_console;
#[path = "platform/std/core/deque.rs"]
pub mod platform_std_core_deque;
#[path = "platform/std/core/list.rs"]
pub mod platform_std_core_list;
#[path = "platform/std/core/map.rs"]
pub mod platform_std_core_map;
#[path = "platform/std/core/set.rs"]
pub mod platform_std_core_set;
#[path = "platform/std/core/sorted.rs"]
pub mod platform_std_core_sorted;
#[path = "platform/std/core/string.rs"]
pub mod platform_std_core_string;
#[path = "platform/std/net.rs"]
pub mod platform_std_net;
#[path = "platform/std/runtime/routing.rs"]
pub mod platform_std_runtime_routing;
#[path = "platform/std/runtime.rs"]
pub mod platform_std_runtime;
#[path = "platform/std/time.rs"]
pub mod platform_std_time;

use crate::std_core_console::Console;
use crate::std_time::Duration;
use crate::std_time::Fired;
use crate::std_net::Leader;
use crate::std_core_list::List__T_TArray_;
use crate::std_net::MemTransport;
use crate::std_net::Node;
use crate::std_net::NodeEndpoint;
use crate::std_net::NodeId;
use crate::std_net::Protocol;
use crate::std_net::RouteConfig;
use crate::std_net::RouteMember;
use crate::std_net::RouteView;
use crate::std_net::Transport;
use crate::std_net::actor_group__Eff_;
use crate::std_core_deque::add_last_platform_;
use crate::std_core_list::add_platform_;
use crate::std_net::default_route_config;
use crate::std_net::eq__NodeId_NodeId_;
use crate::std_core_list::get_platform_;
use crate::std_time::millis;
use crate::std_core_deque::mut_deque_of;
use crate::std_net::new_node;
use crate::std_net::node_of;
use crate::std_net::on_leader;
use crate::std_core_actor::pool;
use crate::std_net::pool_at;
use crate::std_core_console::println__Str_;
use crate::std_core_deque::remove_first_platform_;
use crate::std_net::route_view;
use crate::std_net::route_wait;
use crate::std_core_list::size_platform_;
use crate::std_core_string::split_platform_;
use crate::std_net::this_node;


pub trait __Stateless_Sequencer_: Send + Sync {
    fn next(&self, out: crate::scheduler::SalvoReply);
}

pub trait __Stateful_Sequencer_: Send {
    fn next(&mut self, out: crate::scheduler::SalvoReply);
}

pub struct Sequencer {
    inner: __Inner_Sequencer_,
}

pub enum __Inner_Sequencer_ {
    Shared(std::sync::Arc<dyn __Stateless_Sequencer_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_Sequencer_>>),
}

impl Clone for Sequencer {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_Sequencer_::Shared(h) => __Inner_Sequencer_::Shared(h.clone()),
            __Inner_Sequencer_::Locked(h) => __Inner_Sequencer_::Locked(h.clone()),
        } }
    }
}

impl Sequencer {
    pub fn shared<__H_: __Stateless_Sequencer_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Sequencer_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_Sequencer_>) -> Self {
        Self { inner: __Inner_Sequencer_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_Sequencer_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Sequencer_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_Sequencer_>>) -> Self {
        Self { inner: __Inner_Sequencer_::Locked(inner) }
    }
    pub fn next(&self, out: crate::scheduler::SalvoReply) {
        match &self.inner {
            __Inner_Sequencer_::Shared(h) => h.next(out),
            __Inner_Sequencer_::Locked(h) => h.lock().unwrap().next(out),
        }
    }
}
crate::lent::lent_by_clone!([] Sequencer);

pub trait __Stateless_Inventory_: Send + Sync {
    fn reserve(&self, sku: String, qty: i32, out: crate::scheduler::SalvoReply);
}

pub trait __Stateful_Inventory_: Send {
    fn reserve(&mut self, sku: String, qty: i32, out: crate::scheduler::SalvoReply);
}

pub struct Inventory {
    inner: __Inner_Inventory_,
}

pub enum __Inner_Inventory_ {
    Shared(std::sync::Arc<dyn __Stateless_Inventory_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_Inventory_>>),
}

impl Clone for Inventory {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_Inventory_::Shared(h) => __Inner_Inventory_::Shared(h.clone()),
            __Inner_Inventory_::Locked(h) => __Inner_Inventory_::Locked(h.clone()),
        } }
    }
}

impl Inventory {
    pub fn shared<__H_: __Stateless_Inventory_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Inventory_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_Inventory_>) -> Self {
        Self { inner: __Inner_Inventory_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_Inventory_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Inventory_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_Inventory_>>) -> Self {
        Self { inner: __Inner_Inventory_::Locked(inner) }
    }
    pub fn reserve(&self, sku: String, qty: i32, out: crate::scheduler::SalvoReply) {
        match &self.inner {
            __Inner_Inventory_::Shared(h) => h.reserve(sku, qty, out),
            __Inner_Inventory_::Locked(h) => h.lock().unwrap().reserve(sku, qty, out),
        }
    }
}
crate::lent::lent_by_clone!([] Inventory);

pub fn key(m: &crate::InventoryReserve) -> Option<i64> {
    return Some(crate::scheduler::salvo_key_hash(&crate::wire::salvo_encode(&m.sku)));
}

pub trait __Stateless_Search_: Send + Sync {
    fn query(&self, word: String, out: crate::scheduler::SalvoReply);
}

pub trait __Stateful_Search_: Send {
    fn query(&mut self, word: String, out: crate::scheduler::SalvoReply);
}

pub struct Search {
    inner: __Inner_Search_,
}

pub enum __Inner_Search_ {
    Shared(std::sync::Arc<dyn __Stateless_Search_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_Search_>>),
}

impl Clone for Search {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_Search_::Shared(h) => __Inner_Search_::Shared(h.clone()),
            __Inner_Search_::Locked(h) => __Inner_Search_::Locked(h.clone()),
        } }
    }
}

impl Search {
    pub fn shared<__H_: __Stateless_Search_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Search_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_Search_>) -> Self {
        Self { inner: __Inner_Search_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_Search_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Search_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_Search_>>) -> Self {
        Self { inner: __Inner_Search_::Locked(inner) }
    }
    pub fn query(&self, word: String, out: crate::scheduler::SalvoReply) {
        match &self.inner {
            __Inner_Search_::Shared(h) => h.query(word, out),
            __Inner_Search_::Locked(h) => h.lock().unwrap().query(word, out),
        }
    }
}
crate::lent::lent_by_clone!([] Search);

pub trait __Stateless_Lookup_: Send + Sync {
    fn lookup(&self, key: String, out: crate::scheduler::SalvoReply);
}

pub trait __Stateful_Lookup_: Send {
    fn lookup(&mut self, key: String, out: crate::scheduler::SalvoReply);
}

pub struct Lookup {
    inner: __Inner_Lookup_,
}

pub enum __Inner_Lookup_ {
    Shared(std::sync::Arc<dyn __Stateless_Lookup_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_Lookup_>>),
}

impl Clone for Lookup {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_Lookup_::Shared(h) => __Inner_Lookup_::Shared(h.clone()),
            __Inner_Lookup_::Locked(h) => __Inner_Lookup_::Locked(h.clone()),
        } }
    }
}

impl Lookup {
    pub fn shared<__H_: __Stateless_Lookup_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Lookup_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_Lookup_>) -> Self {
        Self { inner: __Inner_Lookup_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_Lookup_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Lookup_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_Lookup_>>) -> Self {
        Self { inner: __Inner_Lookup_::Locked(inner) }
    }
    pub fn lookup(&self, key: String, out: crate::scheduler::SalvoReply) {
        match &self.inner {
            __Inner_Lookup_::Shared(h) => h.lookup(key, out),
            __Inner_Lookup_::Locked(h) => h.lock().unwrap().lookup(key, out),
        }
    }
}
crate::lent::lent_by_clone!([] Lookup);

pub struct Sequencing {
    who: String,
    n: i32,
    pub __mailbox_capacity_: i32,
    __addr_: Option<usize>,
    __parked_: std::collections::HashMap<u64, __Cont_Sequencing_>,
}
crate::lent::lent_by_ref!([] Sequencing);

impl Sequencing {
    pub fn new(who: String) -> Self {
        Self {
            who: who.clone(),
            n: 0i32,
            __mailbox_capacity_: 16i32,
            __addr_: None,
            __parked_: std::collections::HashMap::new()
        }
    }
}

impl crate::__Stateful_Sequencer_ for Sequencing {
    fn next(&mut self, out: crate::scheduler::SalvoReply) {
        self.n = i32::wrapping_add(self.n, 1i32);
        crate::scheduler::salvo_reply_wire::<String>(out, format!("{}#{}", self.who, self.n));
    }
}

pub struct __Actor_Sequencing_ {
    handler: Sequencing,
}

impl __Actor_Sequencing_ {
    pub fn new(handler: Sequencing) -> Self {
        Self { handler }
    }
}

impl crate::scheduler::SalvoActor for __Actor_Sequencing_ {
    fn handle(&mut self, _ctx: &crate::scheduler::SalvoCtx, msg: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let msg = *msg.downcast::<crate::__Msg_Sequencer_>().expect("message of this protocol");
        crate::__dispatch_Sequencing_Sequencer_(&mut self.handler, msg);
    }

    fn resume(&mut self, _ctx: &crate::scheduler::SalvoCtx, slot: u64, value: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let Some(__cont_) = self.handler.__parked_.remove(&slot) else {
            return; // a reply whose continuation is gone: nothing to run
        };
        match __cont_ {
            __Cont_Sequencing_::Next => crate::__dispatch_Sequencing_Sequencer_(&mut self.handler, crate::__Msg_Sequencer_::Next(*value.downcast::<crate::scheduler::SalvoReply>().expect("the awaited answer"))),
        }
    }

    fn decode_reply(&self, slot: u64, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
        match self.handler.__parked_.get(&slot)? {
            __Cont_Sequencing_::Next{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<crate::scheduler::SalvoReply>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
        }
    }
}

pub const __DECODE_Sequencing_: Option<crate::scheduler::MsgDecoder> = Some(__decode_msg_Sequencing_);
fn __decode_msg_Sequencing_(proto: &str, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
    if proto == crate::__PROTO_Sequencer_ {
        return crate::wire::salvo_decode::<crate::__Msg_Sequencer_>(payload).map(|__m_| std::boxed::Box::new(__m_) as crate::scheduler::SalvoMsg);
    }
    None
}

pub struct Stocking {
    shard: String,
    served: i32,
    pub __mailbox_capacity_: i32,
    __addr_: Option<usize>,
    __parked_: std::collections::HashMap<u64, __Cont_Stocking_>,
}
crate::lent::lent_by_ref!([] Stocking);

impl Stocking {
    pub fn new(shard: String) -> Self {
        Self {
            shard: shard.clone(),
            served: 0i32,
            __mailbox_capacity_: 32i32,
            __addr_: None,
            __parked_: std::collections::HashMap::new()
        }
    }
}

impl crate::__Stateful_Inventory_ for Stocking {
    fn reserve(&mut self, sku: String, qty: i32, out: crate::scheduler::SalvoReply) {
        self.served = i32::wrapping_add(self.served, qty);
        crate::scheduler::salvo_reply_wire::<String>(out, format!("{}:{}", self.shard, self.served));
    }
}

pub struct __Actor_Stocking_ {
    handler: Stocking,
}

impl __Actor_Stocking_ {
    pub fn new(handler: Stocking) -> Self {
        Self { handler }
    }
}

impl crate::scheduler::SalvoActor for __Actor_Stocking_ {
    fn handle(&mut self, _ctx: &crate::scheduler::SalvoCtx, msg: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let msg = *msg.downcast::<crate::__Msg_Inventory_>().expect("message of this protocol");
        crate::__dispatch_Stocking_Inventory_(&mut self.handler, msg);
    }

    fn resume(&mut self, _ctx: &crate::scheduler::SalvoCtx, slot: u64, value: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let Some(__cont_) = self.handler.__parked_.remove(&slot) else {
            return; // a reply whose continuation is gone: nothing to run
        };
        match __cont_ {
            __Cont_Stocking_::Reserve(sku, qty) => crate::__dispatch_Stocking_Inventory_(&mut self.handler, crate::__Msg_Inventory_::Reserve(sku, qty, *value.downcast::<crate::scheduler::SalvoReply>().expect("the awaited answer"))),
        }
    }

    fn decode_reply(&self, slot: u64, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
        match self.handler.__parked_.get(&slot)? {
            __Cont_Stocking_::Reserve{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<crate::scheduler::SalvoReply>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
        }
    }
}

pub const __DECODE_Stocking_: Option<crate::scheduler::MsgDecoder> = Some(__decode_msg_Stocking_);
fn __decode_msg_Stocking_(proto: &str, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
    if proto == crate::__PROTO_Inventory_ {
        return crate::wire::salvo_decode::<crate::__Msg_Inventory_>(payload).map(|__m_| std::boxed::Box::new(__m_) as crate::scheduler::SalvoMsg);
    }
    None
}

pub struct Indexing {
    words: Vec<String>,
    pub __mailbox_capacity_: i32,
    __addr_: Option<usize>,
    __parked_: std::collections::HashMap<u64, __Cont_Indexing_>,
}
crate::lent::lent_by_ref!([] Indexing);

impl Indexing {
    pub fn new(words: Vec<String>) -> Self {
        Self {
            words,
            __mailbox_capacity_: 16i32,
            __addr_: None,
            __parked_: std::collections::HashMap::new()
        }
    }
}

impl crate::__Stateless_Search_ for Indexing {
    fn query(&self, word: String, out: crate::scheduler::SalvoReply) {
        let mut n: i32 = 0i32;
        for mut w in self.words.iter() {
            if (&w[..] == &word[..]) {
                n = i32::wrapping_add(n, 1i32);
            };
        }
        crate::scheduler::salvo_reply_wire::<i32>(out, n);
    }
}

pub struct __Actor_Indexing_ {
    handler: Indexing,
}

impl __Actor_Indexing_ {
    pub fn new(handler: Indexing) -> Self {
        Self { handler }
    }
}

impl crate::scheduler::SalvoActor for __Actor_Indexing_ {
    fn handle(&mut self, _ctx: &crate::scheduler::SalvoCtx, msg: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let msg = *msg.downcast::<crate::__Msg_Search_>().expect("message of this protocol");
        crate::__dispatch_Indexing_Search_(&mut self.handler, msg);
    }

    fn resume(&mut self, _ctx: &crate::scheduler::SalvoCtx, slot: u64, value: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let Some(__cont_) = self.handler.__parked_.remove(&slot) else {
            return; // a reply whose continuation is gone: nothing to run
        };
        match __cont_ {
            __Cont_Indexing_::Query(word) => crate::__dispatch_Indexing_Search_(&mut self.handler, crate::__Msg_Search_::Query(word, *value.downcast::<crate::scheduler::SalvoReply>().expect("the awaited answer"))),
        }
    }

    fn decode_reply(&self, slot: u64, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
        match self.handler.__parked_.get(&slot)? {
            __Cont_Indexing_::Query{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<crate::scheduler::SalvoReply>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
        }
    }
}

pub const __DECODE_Indexing_: Option<crate::scheduler::MsgDecoder> = Some(__decode_msg_Indexing_);
fn __decode_msg_Indexing_(proto: &str, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
    if proto == crate::__PROTO_Search_ {
        return crate::wire::salvo_decode::<crate::__Msg_Search_>(payload).map(|__m_| std::boxed::Box::new(__m_) as crate::scheduler::SalvoMsg);
    }
    None
}

pub struct Looking {
    who: String,
    pub __mailbox_capacity_: i32,
    __addr_: Option<usize>,
    __parked_: std::collections::HashMap<u64, __Cont_Looking_>,
}
crate::lent::lent_by_ref!([] Looking);

impl Looking {
    pub fn new(who: String) -> Self {
        Self {
            who,
            __mailbox_capacity_: 16i32,
            __addr_: None,
            __parked_: std::collections::HashMap::new()
        }
    }
}

impl crate::__Stateless_Lookup_ for Looking {
    fn lookup(&self, key: String, out: crate::scheduler::SalvoReply) {
        crate::scheduler::salvo_reply_wire::<String>(out, format!("{} from {}", key, self.who));
    }
}

pub struct __Actor_Looking_ {
    handler: Looking,
}

impl __Actor_Looking_ {
    pub fn new(handler: Looking) -> Self {
        Self { handler }
    }
}

impl crate::scheduler::SalvoActor for __Actor_Looking_ {
    fn handle(&mut self, _ctx: &crate::scheduler::SalvoCtx, msg: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let msg = *msg.downcast::<crate::__Msg_Lookup_>().expect("message of this protocol");
        crate::__dispatch_Looking_Lookup_(&mut self.handler, msg);
    }

    fn resume(&mut self, _ctx: &crate::scheduler::SalvoCtx, slot: u64, value: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let Some(__cont_) = self.handler.__parked_.remove(&slot) else {
            return; // a reply whose continuation is gone: nothing to run
        };
        match __cont_ {
            __Cont_Looking_::Lookup(key) => crate::__dispatch_Looking_Lookup_(&mut self.handler, crate::__Msg_Lookup_::Lookup(key, *value.downcast::<crate::scheduler::SalvoReply>().expect("the awaited answer"))),
        }
    }

    fn decode_reply(&self, slot: u64, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
        match self.handler.__parked_.get(&slot)? {
            __Cont_Looking_::Lookup{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<crate::scheduler::SalvoReply>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
        }
    }
}

pub const __DECODE_Looking_: Option<crate::scheduler::MsgDecoder> = Some(__decode_msg_Looking_);
fn __decode_msg_Looking_(proto: &str, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
    if proto == crate::__PROTO_Lookup_ {
        return crate::wire::salvo_decode::<crate::__Msg_Lookup_>(payload).map(|__m_| std::boxed::Box::new(__m_) as crate::scheduler::SalvoMsg);
    }
    None
}

pub struct SlowLooking {
    who: String,
    timer: usize,
    pub __mailbox_capacity_: i32,
    __addr_: Option<usize>,
    __parked_: std::collections::HashMap<u64, __Cont_SlowLooking_>,
}
crate::lent::lent_by_ref!([] SlowLooking);

impl SlowLooking {
    pub fn new(who: String, timer: usize) -> Self {
        Self {
            who,
            timer,
            __mailbox_capacity_: 16i32,
            __addr_: None,
            __parked_: std::collections::HashMap::new()
        }
    }
    fn answer(&mut self, key: String, out: crate::scheduler::SalvoReply, fired: crate::std_time::Fired) {
        crate::scheduler::salvo_reply_wire::<String>(out, format!("{} from {}", key, self.who));
    }
}

impl crate::__Stateful_Lookup_ for SlowLooking {
    fn lookup(&mut self, key: String, out: crate::scheduler::SalvoReply) {
        crate::scheduler::salvo_send_wire(self.timer, crate::std_time::__Msg_Timer_::After(crate::std_time::millis(150i64), { let (__r_, __s_) = crate::scheduler::salvo_mint(self.__addr_.expect("a parking handler runs as an actor")); self.__parked_.insert(__s_, __Cont_SlowLooking_::Answer(key, out)); __r_ }), crate::std_time::__PROTO_Timer_);
    }
}

pub struct __Actor_SlowLooking_ {
    handler: SlowLooking,
}

impl __Actor_SlowLooking_ {
    pub fn new(handler: SlowLooking) -> Self {
        Self { handler }
    }
}

impl crate::scheduler::SalvoActor for __Actor_SlowLooking_ {
    fn handle(&mut self, _ctx: &crate::scheduler::SalvoCtx, msg: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let msg = match msg.downcast::<crate::__Msg_Lookup_>() {
            ::std::result::Result::Ok(__m_) => return crate::__dispatch_SlowLooking_Lookup_(&mut self.handler, *__m_),
            ::std::result::Result::Err(__m_) => __m_,
        };
        let msg = match msg.downcast::<__Priv_SlowLooking_>() {
            ::std::result::Result::Ok(__m_) => return crate::__dispatch_priv_SlowLooking_(&mut self.handler, *__m_),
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
            __Cont_SlowLooking_::Lookup(key) => crate::__dispatch_SlowLooking_Lookup_(&mut self.handler, crate::__Msg_Lookup_::Lookup(key, *value.downcast::<crate::scheduler::SalvoReply>().expect("the awaited answer"))),
            __Cont_SlowLooking_::Answer(key, out) => crate::__dispatch_priv_SlowLooking_(&mut self.handler, __Priv_SlowLooking_::Answer(key, out, *value.downcast::<crate::std_time::Fired>().expect("the awaited answer"))),
        }
    }

    fn decode_reply(&self, slot: u64, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
        match self.handler.__parked_.get(&slot)? {
            __Cont_SlowLooking_::Lookup{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<crate::scheduler::SalvoReply>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
            __Cont_SlowLooking_::Answer{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<crate::std_time::Fired>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
        }
    }
}

pub const __DECODE_SlowLooking_: Option<crate::scheduler::MsgDecoder> = Some(__decode_msg_SlowLooking_);
fn __decode_msg_SlowLooking_(proto: &str, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
    if proto == crate::__PROTO_Lookup_ {
        return crate::wire::salvo_decode::<crate::__Msg_Lookup_>(payload).map(|__m_| std::boxed::Box::new(__m_) as crate::scheduler::SalvoMsg);
    }
    None
}

pub struct Scattering {
    group: usize,
    gather: usize,
    pub __mailbox_capacity_: i32,
    __addr_: Option<usize>,
    __parked_: std::collections::HashMap<u64, __Cont_Scattering_>,
}
crate::lent::lent_by_ref!([] Scattering);

impl Scattering {
    pub fn new(group: usize, gather: usize) -> Self {
        Self {
            group,
            gather,
            __mailbox_capacity_: 16i32,
            __addr_: None,
            __parked_: std::collections::HashMap::new()
        }
    }
}

impl crate::__Stateless_Search_ for Scattering {
    fn query(&self, word: String, out: crate::scheduler::SalvoReply) {
        let mut members: Vec<usize> = {
            let (mut ms, __wid_) = crate::scheduler::salvo_waiter();
            crate::scheduler::salvo_waiter_decoder(__wid_, (|__b_: &[u8]| crate::wire::salvo_decode::<Vec<usize>>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg)));
            crate::scheduler::salvo_send_wire(self.group, crate::std_net::__Msg_ActorGroup_::Members(ms), crate::std_net::__PROTO_ActorGroup_);
            *crate::scheduler::salvo_wait(__wid_).downcast::<Vec<usize>>().expect("the awaited answer")
        };
        crate::scheduler::salvo_send_wire(self.gather, crate::__Msg_Gather_::Scatter(word, members, out), crate::__PROTO_Gather_);
    }
}

pub struct __Actor_Scattering_ {
    handler: Scattering,
}

impl __Actor_Scattering_ {
    pub fn new(handler: Scattering) -> Self {
        Self { handler }
    }
}

impl crate::scheduler::SalvoActor for __Actor_Scattering_ {
    fn handle(&mut self, _ctx: &crate::scheduler::SalvoCtx, msg: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let msg = *msg.downcast::<crate::__Msg_Search_>().expect("message of this protocol");
        crate::__dispatch_Scattering_Search_(&mut self.handler, msg);
    }

    fn resume(&mut self, _ctx: &crate::scheduler::SalvoCtx, slot: u64, value: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let Some(__cont_) = self.handler.__parked_.remove(&slot) else {
            return; // a reply whose continuation is gone: nothing to run
        };
        match __cont_ {
            __Cont_Scattering_::Query(word) => crate::__dispatch_Scattering_Search_(&mut self.handler, crate::__Msg_Search_::Query(word, *value.downcast::<crate::scheduler::SalvoReply>().expect("the awaited answer"))),
        }
    }

    fn decode_reply(&self, slot: u64, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
        match self.handler.__parked_.get(&slot)? {
            __Cont_Scattering_::Query{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<crate::scheduler::SalvoReply>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
        }
    }
}

pub const __DECODE_Scattering_: Option<crate::scheduler::MsgDecoder> = Some(__decode_msg_Scattering_);
fn __decode_msg_Scattering_(proto: &str, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
    if proto == crate::__PROTO_Search_ {
        return crate::wire::salvo_decode::<crate::__Msg_Search_>(payload).map(|__m_| std::boxed::Box::new(__m_) as crate::scheduler::SalvoMsg);
    }
    None
}

pub trait __Stateless_Gather_: Send + Sync {
    fn scatter(&self, word: String, members: Vec<usize>, out: crate::scheduler::SalvoReply);
}

pub trait __Stateful_Gather_: Send {
    fn scatter(&mut self, word: String, members: Vec<usize>, out: crate::scheduler::SalvoReply);
}

pub struct Gather {
    inner: __Inner_Gather_,
}

pub enum __Inner_Gather_ {
    Shared(std::sync::Arc<dyn __Stateless_Gather_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_Gather_>>),
}

impl Clone for Gather {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_Gather_::Shared(h) => __Inner_Gather_::Shared(h.clone()),
            __Inner_Gather_::Locked(h) => __Inner_Gather_::Locked(h.clone()),
        } }
    }
}

impl Gather {
    pub fn shared<__H_: __Stateless_Gather_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Gather_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_Gather_>) -> Self {
        Self { inner: __Inner_Gather_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_Gather_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Gather_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_Gather_>>) -> Self {
        Self { inner: __Inner_Gather_::Locked(inner) }
    }
    pub fn scatter(&self, word: String, members: Vec<usize>, out: crate::scheduler::SalvoReply) {
        match &self.inner {
            __Inner_Gather_::Shared(h) => h.scatter(word, members, out),
            __Inner_Gather_::Locked(h) => h.lock().unwrap().scatter(word, members, out),
        }
    }
}
crate::lent::lent_by_clone!([] Gather);

pub struct Gathering {
    pending: std::collections::VecDeque<crate::scheduler::SalvoReply>,
    left: i32,
    total: i32,
    pub __mailbox_capacity_: i32,
    __addr_: Option<usize>,
    __parked_: std::collections::HashMap<u64, __Cont_Gathering_>,
}
crate::lent::lent_by_ref!([] Gathering);

impl Gathering {
    pub fn new() -> Self {
        Self {
            pending: crate::std_core_deque::mut_deque_of::<crate::scheduler::SalvoReply>(),
            left: 0i32,
            total: 0i32,
            __mailbox_capacity_: 16i32,
            __addr_: None,
            __parked_: std::collections::HashMap::new()
        }
    }
    fn partial(&mut self, n: i32) {
        self.total = i32::wrapping_add(self.total, n);
        self.left = i32::wrapping_sub(self.left, 1i32);
        if (self.left == 0i32) {
            let mut out: Option<crate::scheduler::SalvoReply> = crate::std_core_deque::remove_first_platform_::<crate::scheduler::SalvoReply>(&mut self.pending);
            if out.is_some() {
                let mut out__1_ = out.unwrap();
                crate::scheduler::salvo_reply_wire::<i32>(out__1_, self.total);
            } else if out.is_none() {
            } else {
                panic!("salvo: unhandled union arm at main:148:13");
            };
        };
    }
}

impl crate::__Stateful_Gather_ for Gathering {
    fn scatter(&mut self, word: String, members: Vec<usize>, out: crate::scheduler::SalvoReply) {
        crate::std_core_deque::add_last_platform_::<crate::scheduler::SalvoReply>(&mut self.pending, out);
        self.left = crate::std_core_list::size_platform_::<usize>(&members);
        self.total = 0i32;
        for mut m in members.iter().copied() {
            crate::scheduler::salvo_send_wire(m, crate::__Msg_Search_::Query((word).to_string(), { let (__r_, __s_) = crate::scheduler::salvo_mint(self.__addr_.expect("a parking handler runs as an actor")); self.__parked_.insert(__s_, __Cont_Gathering_::Partial); __r_ }), crate::__PROTO_Search_);
        }
    }
}

pub struct __Actor_Gathering_ {
    handler: Gathering,
}

impl __Actor_Gathering_ {
    pub fn new(handler: Gathering) -> Self {
        Self { handler }
    }
}

impl crate::scheduler::SalvoActor for __Actor_Gathering_ {
    fn handle(&mut self, _ctx: &crate::scheduler::SalvoCtx, msg: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let msg = match msg.downcast::<crate::__Msg_Gather_>() {
            ::std::result::Result::Ok(__m_) => return crate::__dispatch_Gathering_Gather_(&mut self.handler, *__m_),
            ::std::result::Result::Err(__m_) => __m_,
        };
        let msg = match msg.downcast::<__Priv_Gathering_>() {
            ::std::result::Result::Ok(__m_) => return crate::__dispatch_priv_Gathering_(&mut self.handler, *__m_),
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
            __Cont_Gathering_::Scatter(word, members) => crate::__dispatch_Gathering_Gather_(&mut self.handler, crate::__Msg_Gather_::Scatter(word, members, *value.downcast::<crate::scheduler::SalvoReply>().expect("the awaited answer"))),
            __Cont_Gathering_::Partial => crate::__dispatch_priv_Gathering_(&mut self.handler, __Priv_Gathering_::Partial(*value.downcast::<i32>().expect("the awaited answer"))),
        }
    }

    fn decode_reply(&self, slot: u64, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
        match self.handler.__parked_.get(&slot)? {
            __Cont_Gathering_::Scatter{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<crate::scheduler::SalvoReply>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
            __Cont_Gathering_::Partial{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<i32>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
        }
    }
}

pub const __DECODE_Gathering_: Option<crate::scheduler::MsgDecoder> = Some(__decode_msg_Gathering_);
fn __decode_msg_Gathering_(proto: &str, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
    if proto == crate::__PROTO_Gather_ {
        return crate::wire::salvo_decode::<crate::__Msg_Gather_>(payload).map(|__m_| std::boxed::Box::new(__m_) as crate::scheduler::SalvoMsg);
    }
    None
}

pub struct Hedging {
    group: usize,
    racer: usize,
    pub __mailbox_capacity_: i32,
    __addr_: Option<usize>,
    __parked_: std::collections::HashMap<u64, __Cont_Hedging_>,
}
crate::lent::lent_by_ref!([] Hedging);

impl Hedging {
    pub fn new(group: usize, racer: usize) -> Self {
        Self {
            group,
            racer,
            __mailbox_capacity_: 16i32,
            __addr_: None,
            __parked_: std::collections::HashMap::new()
        }
    }
}

impl crate::__Stateless_Lookup_ for Hedging {
    fn lookup(&self, key: String, out: crate::scheduler::SalvoReply) {
        let mut members: Vec<usize> = {
            let (mut ms, __wid_) = crate::scheduler::salvo_waiter();
            crate::scheduler::salvo_waiter_decoder(__wid_, (|__b_: &[u8]| crate::wire::salvo_decode::<Vec<usize>>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg)));
            crate::scheduler::salvo_send_wire(self.group, crate::std_net::__Msg_ActorGroup_::Members(ms), crate::std_net::__PROTO_ActorGroup_);
            *crate::scheduler::salvo_wait(__wid_).downcast::<Vec<usize>>().expect("the awaited answer")
        };
        crate::scheduler::salvo_send_wire(self.racer, crate::__Msg_Race_::Race(key, members, out), crate::__PROTO_Race_);
    }
}

pub struct __Actor_Hedging_ {
    handler: Hedging,
}

impl __Actor_Hedging_ {
    pub fn new(handler: Hedging) -> Self {
        Self { handler }
    }
}

impl crate::scheduler::SalvoActor for __Actor_Hedging_ {
    fn handle(&mut self, _ctx: &crate::scheduler::SalvoCtx, msg: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let msg = *msg.downcast::<crate::__Msg_Lookup_>().expect("message of this protocol");
        crate::__dispatch_Hedging_Lookup_(&mut self.handler, msg);
    }

    fn resume(&mut self, _ctx: &crate::scheduler::SalvoCtx, slot: u64, value: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let Some(__cont_) = self.handler.__parked_.remove(&slot) else {
            return; // a reply whose continuation is gone: nothing to run
        };
        match __cont_ {
            __Cont_Hedging_::Lookup(key) => crate::__dispatch_Hedging_Lookup_(&mut self.handler, crate::__Msg_Lookup_::Lookup(key, *value.downcast::<crate::scheduler::SalvoReply>().expect("the awaited answer"))),
        }
    }

    fn decode_reply(&self, slot: u64, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
        match self.handler.__parked_.get(&slot)? {
            __Cont_Hedging_::Lookup{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<crate::scheduler::SalvoReply>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
        }
    }
}

pub const __DECODE_Hedging_: Option<crate::scheduler::MsgDecoder> = Some(__decode_msg_Hedging_);
fn __decode_msg_Hedging_(proto: &str, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
    if proto == crate::__PROTO_Lookup_ {
        return crate::wire::salvo_decode::<crate::__Msg_Lookup_>(payload).map(|__m_| std::boxed::Box::new(__m_) as crate::scheduler::SalvoMsg);
    }
    None
}

pub trait __Stateless_Race_: Send + Sync {
    fn race(&self, key: String, members: Vec<usize>, out: crate::scheduler::SalvoReply);
}

pub trait __Stateful_Race_: Send {
    fn race(&mut self, key: String, members: Vec<usize>, out: crate::scheduler::SalvoReply);
}

pub struct Race {
    inner: __Inner_Race_,
}

pub enum __Inner_Race_ {
    Shared(std::sync::Arc<dyn __Stateless_Race_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_Race_>>),
}

impl Clone for Race {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_Race_::Shared(h) => __Inner_Race_::Shared(h.clone()),
            __Inner_Race_::Locked(h) => __Inner_Race_::Locked(h.clone()),
        } }
    }
}

impl Race {
    pub fn shared<__H_: __Stateless_Race_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Race_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_Race_>) -> Self {
        Self { inner: __Inner_Race_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_Race_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Race_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_Race_>>) -> Self {
        Self { inner: __Inner_Race_::Locked(inner) }
    }
    pub fn race(&self, key: String, members: Vec<usize>, out: crate::scheduler::SalvoReply) {
        match &self.inner {
            __Inner_Race_::Shared(h) => h.race(key, members, out),
            __Inner_Race_::Locked(h) => h.lock().unwrap().race(key, members, out),
        }
    }
}
crate::lent::lent_by_clone!([] Race);

pub struct Racing {
    pending: std::collections::VecDeque<crate::scheduler::SalvoReply>,
    pub __mailbox_capacity_: i32,
    __addr_: Option<usize>,
    __parked_: std::collections::HashMap<u64, __Cont_Racing_>,
}
crate::lent::lent_by_ref!([] Racing);

impl Racing {
    pub fn new() -> Self {
        Self {
            pending: crate::std_core_deque::mut_deque_of::<crate::scheduler::SalvoReply>(),
            __mailbox_capacity_: 16i32,
            __addr_: None,
            __parked_: std::collections::HashMap::new()
        }
    }
    fn first(&mut self, answer: String) {
        let mut out: Option<crate::scheduler::SalvoReply> = crate::std_core_deque::remove_first_platform_::<crate::scheduler::SalvoReply>(&mut self.pending);
        if out.is_some() {
            let mut out__1_ = out.unwrap();
            crate::scheduler::salvo_reply_wire::<String>(out__1_, answer);
        } else if out.is_none() {
        } else {
            panic!("salvo: unhandled union arm at main:188:9");
        };
    }
}

impl crate::__Stateful_Race_ for Racing {
    fn race(&mut self, key: String, members: Vec<usize>, out: crate::scheduler::SalvoReply) {
        crate::std_core_deque::add_last_platform_::<crate::scheduler::SalvoReply>(&mut self.pending, out);
        for mut m in members.iter().copied() {
            crate::scheduler::salvo_send_wire(m, crate::__Msg_Lookup_::Lookup((key).to_string(), { let (__r_, __s_) = crate::scheduler::salvo_mint(self.__addr_.expect("a parking handler runs as an actor")); self.__parked_.insert(__s_, __Cont_Racing_::First); __r_ }), crate::__PROTO_Lookup_);
        }
    }
}

pub struct __Actor_Racing_ {
    handler: Racing,
}

impl __Actor_Racing_ {
    pub fn new(handler: Racing) -> Self {
        Self { handler }
    }
}

impl crate::scheduler::SalvoActor for __Actor_Racing_ {
    fn handle(&mut self, _ctx: &crate::scheduler::SalvoCtx, msg: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let msg = match msg.downcast::<crate::__Msg_Race_>() {
            ::std::result::Result::Ok(__m_) => return crate::__dispatch_Racing_Race_(&mut self.handler, *__m_),
            ::std::result::Result::Err(__m_) => __m_,
        };
        let msg = match msg.downcast::<__Priv_Racing_>() {
            ::std::result::Result::Ok(__m_) => return crate::__dispatch_priv_Racing_(&mut self.handler, *__m_),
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
            __Cont_Racing_::Race(key, members) => crate::__dispatch_Racing_Race_(&mut self.handler, crate::__Msg_Race_::Race(key, members, *value.downcast::<crate::scheduler::SalvoReply>().expect("the awaited answer"))),
            __Cont_Racing_::First => crate::__dispatch_priv_Racing_(&mut self.handler, __Priv_Racing_::First(*value.downcast::<String>().expect("the awaited answer"))),
        }
    }

    fn decode_reply(&self, slot: u64, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
        match self.handler.__parked_.get(&slot)? {
            __Cont_Racing_::Race{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<crate::scheduler::SalvoReply>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
            __Cont_Racing_::First{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<String>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
        }
    }
}

pub const __DECODE_Racing_: Option<crate::scheduler::MsgDecoder> = Some(__decode_msg_Racing_);
fn __decode_msg_Racing_(proto: &str, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
    if proto == crate::__PROTO_Race_ {
        return crate::wire::salvo_decode::<crate::__Msg_Race_>(payload).map(|__m_| std::boxed::Box::new(__m_) as crate::scheduler::SalvoMsg);
    }
    None
}

#[derive(Clone)]
pub struct LastHost {
    nodes: usize,
    me: crate::std_net::NodeEndpoint,
}
crate::lent::lent_by_clone!([] LastHost);

impl LastHost {
    pub fn new(nodes: usize, me: crate::std_net::NodeEndpoint) -> Self {
        Self {
            nodes,
            me
        }
    }
}

impl crate::std_net::__Stateless_Leader_ for LastHost {
    fn leader(&self) -> Option<crate::std_net::NodeId> {
        let mut peers: Vec<crate::std_net::Node> = {
            let (mut out, __wid_) = crate::scheduler::salvo_waiter();
            crate::scheduler::salvo_waiter_decoder(__wid_, (|__b_: &[u8]| crate::wire::salvo_decode::<Vec<crate::std_net::Node>>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg)));
            crate::scheduler::salvo_send_wire(self.nodes, crate::std_net::__Msg_NodeGroup_::Members(out), crate::std_net::__PROTO_NodeGroup_);
            *crate::scheduler::salvo_wait(__wid_).downcast::<Vec<crate::std_net::Node>>().expect("the awaited answer")
        };
        let mut best_host: String = (self.me.host).to_string();
        let mut best: crate::std_net::NodeId = crate::std_net::this_node();
        for mut n in peers.iter() {
            if ((Ord::cmp(&n.at.host[..], &best_host[..]) as i32) > 0i32) {
                best_host = (n.at.host).to_string();
                best = (n.id).clone();
            };
        }
        return Some(best);
    }
}

pub fn fresh_id(sequencer_: &crate::Sequencer) -> String {
    return {
        let (mut out, __wid_) = crate::scheduler::salvo_waiter();
        crate::scheduler::salvo_waiter_decoder(__wid_, (|__b_: &[u8]| crate::wire::salvo_decode::<String>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg)));
        sequencer_.next(out);
        *crate::scheduler::salvo_wait(__wid_).downcast::<String>().expect("the awaited answer")
    };
}

pub fn checkout(inventory_: &crate::Inventory, console_: &crate::std_core_console::Console, skus: &Vec<String>) {
    let mut shards: Vec<String> = vec![];
    for mut sku in skus.iter() {
        let mut answer: String = {
            let (mut out, __wid_) = crate::scheduler::salvo_waiter();
            crate::scheduler::salvo_waiter_decoder(__wid_, (|__b_: &[u8]| crate::wire::salvo_decode::<String>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg)));
            inventory_.reserve((sku).to_string(), 1i32, out);
            *crate::scheduler::salvo_wait(__wid_).downcast::<String>().expect("the awaited answer")
        };
        let mut parts: Vec<String> = crate::std_core_string::split_platform_(&answer, &String::from(":"));
        crate::std_core_list::add_platform_::<String>(&mut shards, {
            let mut __pick1_: Option<&str> = { match crate::std_core_list::get_platform_::<_, crate::seq::Owned>(&parts, 0i32) { Some(__l1__) => Some(&parts[__l1__]), None => None } };
            if __pick1_.is_some() {
                let mut __pick1__1_ = __pick1_.unwrap();
                (__pick1__1_).to_string()
            } else {
                panic!("salvo: unreachable at main:247:43")
            }
        });
        crate::std_core_console::println__Str_(console_, &format!("  {}: {} reserved on its shard so far", sku, {
            let mut __pick2_: Option<&str> = { match crate::std_core_list::get_platform_::<_, crate::seq::Owned>(&parts, 1i32) { Some(__l2__) => Some(&parts[__l2__]), None => None } };
            if __pick2_.is_some() {
                let mut __pick2__2_ = __pick2_.unwrap();
                __pick2__2_
            } else {
                panic!("salvo: unreachable at main:248:47")
            }
        }));
    }
    crate::std_core_console::println__Str_(console_, &format!("  apple and apple on one shard: {}", (&{
        let mut __pick3_: Option<&str> = { match crate::std_core_list::get_platform_::<_, crate::seq::Owned>(&shards, 0i32) { Some(__l3__) => Some(&shards[__l3__]), None => None } };
        if __pick3_.is_some() {
            let mut __pick3__3_ = __pick3_.unwrap();
            __pick3__3_
        } else {
            panic!("salvo: unreachable at main:250:69")
        }
    }[..] == &{
        let mut __pick4_: Option<&str> = { match crate::std_core_list::get_platform_::<_, crate::seq::Owned>(&shards, 2i32) { Some(__l4__) => Some(&shards[__l4__]), None => None } };
        if __pick4_.is_some() {
            let mut __pick4__4_ = __pick4_.unwrap();
            __pick4__4_
        } else {
            panic!("salvo: unreachable at main:250:103")
        }
    }[..])));
    crate::std_core_console::println__Str_(console_, &format!("  apple and fig on one shard: {}", (&{
        let mut __pick5_: Option<&str> = { match crate::std_core_list::get_platform_::<_, crate::seq::Owned>(&shards, 0i32) { Some(__l5__) => Some(&shards[__l5__]), None => None } };
        if __pick5_.is_some() {
            let mut __pick5__5_ = __pick5_.unwrap();
            __pick5__5_
        } else {
            panic!("salvo: unreachable at main:251:67")
        }
    }[..] == &{
        let mut __pick6_: Option<&str> = { match crate::std_core_list::get_platform_::<_, crate::seq::Owned>(&shards, 3i32) { Some(__l6__) => Some(&shards[__l6__]), None => None } };
        if __pick6_.is_some() {
            let mut __pick6__6_ = __pick6_.unwrap();
            __pick6__6_
        } else {
            panic!("salvo: unreachable at main:251:101")
        }
    }[..])));
    crate::std_core_console::println__Str_(console_, &format!("  apple and pear on one shard: {}", (&{
        let mut __pick7_: Option<&str> = { match crate::std_core_list::get_platform_::<_, crate::seq::Owned>(&shards, 0i32) { Some(__l7__) => Some(&shards[__l7__]), None => None } };
        if __pick7_.is_some() {
            let mut __pick7__7_ = __pick7_.unwrap();
            __pick7__7_
        } else {
            panic!("salvo: unreachable at main:252:68")
        }
    }[..] == &{
        let mut __pick8_: Option<&str> = { match crate::std_core_list::get_platform_::<_, crate::seq::Owned>(&shards, 1i32) { Some(__l8__) => Some(&shards[__l8__]), None => None } };
        if __pick8_.is_some() {
            let mut __pick8__8_ = __pick8_.unwrap();
            __pick8__8_
        } else {
            panic!("salvo: unreachable at main:252:102")
        }
    }[..])));
}

pub fn count(search_: &crate::Search, mut word: String) -> i32 {
    return {
        let (mut out, __wid_) = crate::scheduler::salvo_waiter();
        crate::scheduler::salvo_waiter_decoder(__wid_, (|__b_: &[u8]| crate::wire::salvo_decode::<i32>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg)));
        search_.query(word, out);
        *crate::scheduler::salvo_wait(__wid_).downcast::<i32>().expect("the awaited answer")
    };
}

pub fn find(lookup_: &crate::Lookup, mut key: String) -> String {
    return {
        let (mut out, __wid_) = crate::scheduler::salvo_waiter();
        crate::scheduler::salvo_waiter_decoder(__wid_, (|__b_: &[u8]| crate::wire::salvo_decode::<String>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg)));
        lookup_.lookup(key, out);
        *crate::scheduler::salvo_wait(__wid_).downcast::<String>().expect("the awaited answer")
    };
}

pub fn two_ids(leader_: &crate::std_net::Leader, console_: &crate::std_core_console::Console, mut seq: usize) {
    let mut __use__1_: crate::Elected__Sequencer_ = crate::Elected__Sequencer_::new(seq, crate::std_net::default_route_config(), leader_.clone());
    let __handle__2_ = crate::Sequencer::locked(__use__1_);
    crate::std_core_console::println__Str_(console_, &format!("  {} {}", crate::fresh_id(&__handle__2_), crate::fresh_id(&__handle__2_)));
}

pub fn shop(console_: &crate::std_core_console::Console, mut stock: usize) {
    let mut __use__1_: crate::Sharded__Inventory_ = crate::Sharded__Inventory_::new(stock, crate::std_net::default_route_config(), move |__a0_: &crate::InventoryReserve| crate::key(__a0_));
    let __handle__2_ = crate::Inventory::locked(__use__1_);
    crate::checkout(&__handle__2_, console_, &crate::std_core_list::List__T_TArray_::<String>(String::from("apple"), crate::lent::SalvoArray(vec![String::from("pear"), String::from("apple"), String::from("fig"), String::from("pear")])));
}

pub trait __Stateless_Boot_: Send + Sync {
    fn boot(&self, done: crate::scheduler::SalvoReply);
    fn stop(&self, done: crate::scheduler::SalvoReply);
}

pub trait __Stateful_Boot_: Send {
    fn boot(&mut self, done: crate::scheduler::SalvoReply);
    fn stop(&mut self, done: crate::scheduler::SalvoReply);
}

pub struct Boot {
    inner: __Inner_Boot_,
}

pub enum __Inner_Boot_ {
    Shared(std::sync::Arc<dyn __Stateless_Boot_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_Boot_>>),
}

impl Clone for Boot {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_Boot_::Shared(h) => __Inner_Boot_::Shared(h.clone()),
            __Inner_Boot_::Locked(h) => __Inner_Boot_::Locked(h.clone()),
        } }
    }
}

impl Boot {
    pub fn shared<__H_: __Stateless_Boot_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Boot_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_Boot_>) -> Self {
        Self { inner: __Inner_Boot_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_Boot_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Boot_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_Boot_>>) -> Self {
        Self { inner: __Inner_Boot_::Locked(inner) }
    }
    pub fn boot(&self, done: crate::scheduler::SalvoReply) {
        match &self.inner {
            __Inner_Boot_::Shared(h) => h.boot(done),
            __Inner_Boot_::Locked(h) => h.lock().unwrap().boot(done),
        }
    }
    pub fn stop(&self, done: crate::scheduler::SalvoReply) {
        match &self.inner {
            __Inner_Boot_::Shared(h) => h.stop(done),
            __Inner_Boot_::Locked(h) => h.lock().unwrap().stop(done),
        }
    }
}
crate::lent::lent_by_clone!([] Boot);

pub struct Booting {
    at: crate::std_net::NodeEndpoint,
    all: Vec<crate::std_net::NodeEndpoint>,
    net: usize,
    __dep0_: crate::std_net::Transport,
    nodes: Option<usize>,
    pub __mailbox_capacity_: i32,
    __addr_: Option<usize>,
    __parked_: std::collections::HashMap<u64, __Cont_Booting_>,
}
crate::lent::lent_by_ref!([] Booting);

impl Booting {
    pub fn new(at: crate::std_net::NodeEndpoint, all: Vec<crate::std_net::NodeEndpoint>, net: usize, __dep0_: crate::std_net::Transport) -> Self {
        Self {
            at: at.clone(),
            all: all.clone(),
            net: net.clone(),
            __dep0_,
            nodes: None,
            __mailbox_capacity_: 2i32,
            __addr_: None,
            __parked_: std::collections::HashMap::new()
        }
    }
}

impl crate::__Stateful_Boot_ for Booting {
    fn boot(&mut self, done: crate::scheduler::SalvoReply) {
        let mut p: usize = crate::std_core_actor::pool(1i32);
        let mut group: usize = ({ let __h_ = crate::std_net::StaticNodeGroup::new(String::from("cluster"), (self.all).clone(), self.__dep0_.clone()); let __cap_ = __h_.__mailbox_capacity_; let __a_ = crate::scheduler::salvo_spawn(p, __cap_ as usize, std::boxed::Box::new(crate::std_net::__Actor_StaticNodeGroup_::new(__h_)), crate::std_net::__DECODE_StaticNodeGroup_); crate::scheduler::salvo_send(__a_, std::boxed::Box::new(crate::std_net::__Priv_StaticNodeGroup_::Init)); __a_ });
        self.nodes = Some(group);
        let mut seq: usize = crate::std_net::actor_group__Eff_(group, &mut || crate::std_net::Protocol { name: "Sequencer".to_string(), hash: crate::__PROTO_Sequencer_.to_string() });
        let mut mine: usize = ({ let __h_ = crate::Sequencing::new(String::from("b")); let __cap_ = __h_.__mailbox_capacity_; let __a_ = crate::scheduler::salvo_spawn(p, __cap_ as usize, std::boxed::Box::new(crate::__Actor_Sequencing_::new(__h_)), crate::__DECODE_Sequencing_); crate::scheduler::salvo_send_wire(seq, crate::std_net::__Msg_ActorGroup_::Join(__a_), crate::std_net::__PROTO_ActorGroup_); __a_ });
        let mut stock: usize = crate::std_net::actor_group__Eff_(group, &mut || crate::std_net::Protocol { name: "Inventory".to_string(), hash: crate::__PROTO_Inventory_.to_string() });
        ({ let __h_ = crate::Stocking::new(String::from("shard-b")); let __cap_ = __h_.__mailbox_capacity_; let __a_ = crate::scheduler::salvo_spawn(p, __cap_ as usize, std::boxed::Box::new(crate::__Actor_Stocking_::new(__h_)), crate::__DECODE_Stocking_); crate::scheduler::salvo_send_wire(stock, crate::std_net::__Msg_ActorGroup_::Join(__a_), crate::std_net::__PROTO_ActorGroup_); __a_ });
        let mut index: usize = crate::std_net::actor_group__Eff_(group, &mut || crate::std_net::Protocol { name: "Search".to_string(), hash: crate::__PROTO_Search_.to_string() });
        ({ let __h_ = crate::Indexing::new(crate::std_core_list::List__T_TArray_::<String>(String::from("salvo"), crate::lent::SalvoArray(vec![String::from("actors"), String::from("salvo"), String::from("nodes")]))); let __cap_ = __h_.__mailbox_capacity_; let __a_ = crate::scheduler::salvo_spawn(p, __cap_ as usize, std::boxed::Box::new(crate::__Actor_Indexing_::new(__h_)), crate::__DECODE_Indexing_); crate::scheduler::salvo_send_wire(index, crate::std_net::__Msg_ActorGroup_::Join(__a_), crate::std_net::__PROTO_ActorGroup_); __a_ });
        let mut looks: usize = crate::std_net::actor_group__Eff_(group, &mut || crate::std_net::Protocol { name: "Lookup".to_string(), hash: crate::__PROTO_Lookup_.to_string() });
        let mut timer: usize = ({ let __h_ = crate::std_time::DefaultTimer::new(); let __cap_ = __h_.__mailbox_capacity_; let __a_ = crate::scheduler::salvo_spawn(p, __cap_ as usize, std::boxed::Box::new(crate::std_time::__Actor_DefaultTimer_::new(__h_)), crate::std_time::__DECODE_DefaultTimer_); __a_ });
        ({ let __h_ = crate::SlowLooking::new(String::from("b (slow)"), timer); let __cap_ = __h_.__mailbox_capacity_; let __a_ = crate::scheduler::salvo_spawn(p, __cap_ as usize, std::boxed::Box::new(crate::__Actor_SlowLooking_::new(__h_)), crate::__DECODE_SlowLooking_); crate::scheduler::salvo_send_wire(looks, crate::std_net::__Msg_ActorGroup_::Join(__a_), crate::std_net::__PROTO_ActorGroup_); __a_ });
        crate::scheduler::salvo_reply_wire::<usize>(done, mine);
    }
    fn stop(&mut self, done: crate::scheduler::SalvoReply) {
        let mut group = &self.nodes;
        if !(group.is_none()) {
            let mut group__1_ = group.unwrap();
            crate::scheduler::salvo_send_wire(group__1_, crate::std_net::__Msg_NodeGroup_::Leave, crate::std_net::__PROTO_NodeGroup_);
        };
        crate::scheduler::salvo_reply_wire::<bool>(done, true);
    }
}

pub struct __Actor_Booting_ {
    handler: Booting,
}

impl __Actor_Booting_ {
    pub fn new(handler: Booting) -> Self {
        Self { handler }
    }
}

impl crate::scheduler::SalvoActor for __Actor_Booting_ {
    fn handle(&mut self, _ctx: &crate::scheduler::SalvoCtx, msg: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let msg = *msg.downcast::<crate::__Msg_Boot_>().expect("message of this protocol");
        crate::__dispatch_Booting_Boot_(&mut self.handler, msg);
    }

    fn resume(&mut self, _ctx: &crate::scheduler::SalvoCtx, slot: u64, value: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let Some(__cont_) = self.handler.__parked_.remove(&slot) else {
            return; // a reply whose continuation is gone: nothing to run
        };
        match __cont_ {
            __Cont_Booting_::Boot => crate::__dispatch_Booting_Boot_(&mut self.handler, crate::__Msg_Boot_::Boot(*value.downcast::<crate::scheduler::SalvoReply>().expect("the awaited answer"))),
            __Cont_Booting_::Stop => crate::__dispatch_Booting_Boot_(&mut self.handler, crate::__Msg_Boot_::Stop(*value.downcast::<crate::scheduler::SalvoReply>().expect("the awaited answer"))),
        }
    }

    fn decode_reply(&self, slot: u64, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
        match self.handler.__parked_.get(&slot)? {
            __Cont_Booting_::Boot{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<crate::scheduler::SalvoReply>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
            __Cont_Booting_::Stop{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<crate::scheduler::SalvoReply>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
        }
    }
}

pub const __DECODE_Booting_: Option<crate::scheduler::MsgDecoder> = Some(__decode_msg_Booting_);
fn __decode_msg_Booting_(proto: &str, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
    if proto == crate::__PROTO_Boot_ {
        return crate::wire::salvo_decode::<crate::__Msg_Boot_>(payload).map(|__m_| std::boxed::Box::new(__m_) as crate::scheduler::SalvoMsg);
    }
    None
}

pub fn settle(mut timer: usize) {
    let mut _f: crate::std_time::Fired = {
        let (mut f, __wid_) = crate::scheduler::salvo_waiter();
        crate::scheduler::salvo_waiter_decoder(__wid_, (|__b_: &[u8]| crate::wire::salvo_decode::<crate::std_time::Fired>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg)));
        crate::scheduler::salvo_send_wire(timer, crate::std_time::__Msg_Timer_::After(crate::std_time::millis(400i64), f), crate::std_time::__PROTO_Timer_);
        *crate::scheduler::salvo_wait(__wid_).downcast::<crate::std_time::Fired>().expect("the awaited answer")
    };
}

pub fn main() {
    crate::scheduler::salvo_set_protocols(vec![("ActorGroup".to_string(), crate::std_net::__PROTO_ActorGroup_.to_string()), ("ActorGroupWatcher".to_string(), crate::std_net::__PROTO_ActorGroupWatcher_.to_string()), ("Boot".to_string(), crate::__PROTO_Boot_.to_string()), ("Faults".to_string(), crate::std_core_actor::__PROTO_Faults_.to_string()), ("Gather".to_string(), crate::__PROTO_Gather_.to_string()), ("Inbound".to_string(), crate::std_net::__PROTO_Inbound_.to_string()), ("Inventory".to_string(), crate::__PROTO_Inventory_.to_string()), ("Lookup".to_string(), crate::__PROTO_Lookup_.to_string()), ("MemNet".to_string(), crate::std_net::__PROTO_MemNet_.to_string()), ("NodeGroup".to_string(), crate::std_net::__PROTO_NodeGroup_.to_string()), ("NodeGroupWatcher".to_string(), crate::std_net::__PROTO_NodeGroupWatcher_.to_string()), ("Outbound".to_string(), crate::std_net::__PROTO_Outbound_.to_string()), ("Race".to_string(), crate::__PROTO_Race_.to_string()), ("Search".to_string(), crate::__PROTO_Search_.to_string()), ("Sequencer".to_string(), crate::__PROTO_Sequencer_.to_string()), ("Timer".to_string(), crate::std_time::__PROTO_Timer_.to_string()), ("TimerCtl".to_string(), crate::std_time::__PROTO_TimerCtl_.to_string()), ("Wheel".to_string(), crate::std_runtime_timers::__PROTO_Wheel_.to_string())]);
    let mut __use__1_: crate::std_core_console::__Platform_StdConsole_ = crate::std_core_console::__Platform_StdConsole_::new();
    let __handle__2_ = crate::std_core_console::Console::shared(__use__1_);
    let mut a: crate::std_net::NodeEndpoint = crate::std_net::NodeEndpoint { host: String::from("a"), port: 1i32 };
    let mut b: crate::std_net::NodeEndpoint = crate::std_net::NodeEndpoint { host: String::from("b"), port: 1i32 };
    let mut all: Vec<crate::std_net::NodeEndpoint> = crate::std_core_list::List__T_TArray_::<crate::std_net::NodeEndpoint>((a).clone(), crate::lent::SalvoArray(vec![(b).clone()]));
    let mut network: usize = ({ let __h_ = crate::std_net::MemNetwork::new(); let __cap_ = __h_.__mailbox_capacity_; let __a_ = crate::scheduler::salvo_spawn(crate::std_core_actor::pool(1i32), __cap_ as usize, std::boxed::Box::new(crate::std_net::__Actor_MemNetwork_::new(__h_)), crate::std_net::__DECODE_MemNetwork_); __a_ });
    let mut __use__3_: crate::std_net::MemTransport = crate::std_net::MemTransport::new((a).clone(), network);
    let __handle__4_ = crate::std_net::Transport::shared(__use__3_);
    let mut p: usize = crate::std_core_actor::pool(2i32);
    let mut nodes: usize = ({ let __h_ = crate::std_net::StaticNodeGroup::new(String::from("cluster"), (all).clone(), __handle__4_.clone()); let __cap_ = __h_.__mailbox_capacity_; let __a_ = crate::scheduler::salvo_spawn(p, __cap_ as usize, std::boxed::Box::new(crate::std_net::__Actor_StaticNodeGroup_::new(__h_)), crate::std_net::__DECODE_StaticNodeGroup_); crate::scheduler::salvo_send(__a_, std::boxed::Box::new(crate::std_net::__Priv_StaticNodeGroup_::Init)); __a_ });
    let mut seq: usize = crate::std_net::actor_group__Eff_(nodes, &mut || crate::std_net::Protocol { name: "Sequencer".to_string(), hash: crate::__PROTO_Sequencer_.to_string() });
    ({ let __h_ = crate::Sequencing::new(String::from("a")); let __cap_ = __h_.__mailbox_capacity_; let __a_ = crate::scheduler::salvo_spawn(p, __cap_ as usize, std::boxed::Box::new(crate::__Actor_Sequencing_::new(__h_)), crate::__DECODE_Sequencing_); crate::scheduler::salvo_send_wire(seq, crate::std_net::__Msg_ActorGroup_::Join(__a_), crate::std_net::__PROTO_ActorGroup_); __a_ });
    let mut stock: usize = crate::std_net::actor_group__Eff_(nodes, &mut || crate::std_net::Protocol { name: "Inventory".to_string(), hash: crate::__PROTO_Inventory_.to_string() });
    ({ let __h_ = crate::Stocking::new(String::from("shard-a")); let __cap_ = __h_.__mailbox_capacity_; let __a_ = crate::scheduler::salvo_spawn(p, __cap_ as usize, std::boxed::Box::new(crate::__Actor_Stocking_::new(__h_)), crate::__DECODE_Stocking_); crate::scheduler::salvo_send_wire(stock, crate::std_net::__Msg_ActorGroup_::Join(__a_), crate::std_net::__PROTO_ActorGroup_); __a_ });
    let mut index: usize = crate::std_net::actor_group__Eff_(nodes, &mut || crate::std_net::Protocol { name: "Search".to_string(), hash: crate::__PROTO_Search_.to_string() });
    ({ let __h_ = crate::Indexing::new(crate::std_core_list::List__T_TArray_::<String>(String::from("salvo"), crate::lent::SalvoArray(vec![String::from("is"), String::from("salvo")]))); let __cap_ = __h_.__mailbox_capacity_; let __a_ = crate::scheduler::salvo_spawn(p, __cap_ as usize, std::boxed::Box::new(crate::__Actor_Indexing_::new(__h_)), crate::__DECODE_Indexing_); crate::scheduler::salvo_send_wire(index, crate::std_net::__Msg_ActorGroup_::Join(__a_), crate::std_net::__PROTO_ActorGroup_); __a_ });
    let mut looks: usize = crate::std_net::actor_group__Eff_(nodes, &mut || crate::std_net::Protocol { name: "Lookup".to_string(), hash: crate::__PROTO_Lookup_.to_string() });
    ({ let __h_ = crate::Looking::new(String::from("a")); let __cap_ = __h_.__mailbox_capacity_; let __a_ = crate::scheduler::salvo_spawn(p, __cap_ as usize, std::boxed::Box::new(crate::__Actor_Looking_::new(__h_)), crate::__DECODE_Looking_); crate::scheduler::salvo_send_wire(looks, crate::std_net::__Msg_ActorGroup_::Join(__a_), crate::std_net::__PROTO_ActorGroup_); __a_ });
    let mut pb: usize = crate::std_net::pool_at(&crate::std_net::new_node(), 1i32);
    let mut booter: usize = ({ let __h_ = crate::Booting::new((b).clone(), (all).clone(), network, crate::std_net::Transport::shared(crate::std_net::MemTransport::new((b).clone(), network))); let __cap_ = __h_.__mailbox_capacity_; let __a_ = crate::scheduler::salvo_spawn(pb, __cap_ as usize, std::boxed::Box::new(crate::__Actor_Booting_::new(__h_)), crate::__DECODE_Booting_); __a_ });
    let mut remote_seq: usize = {
        let (mut done, __wid_) = crate::scheduler::salvo_waiter();
        crate::scheduler::salvo_waiter_decoder(__wid_, (|__b_: &[u8]| crate::wire::salvo_decode::<usize>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg)));
        crate::scheduler::salvo_send_wire(booter, crate::__Msg_Boot_::Boot(done), crate::__PROTO_Boot_);
        *crate::scheduler::salvo_wait(__wid_).downcast::<usize>().expect("the awaited answer")
    };
    let mut timer: usize = ({ let __h_ = crate::std_time::DefaultTimer::new(); let __cap_ = __h_.__mailbox_capacity_; let __a_ = crate::scheduler::salvo_spawn(crate::std_core_actor::pool(1i32), __cap_ as usize, std::boxed::Box::new(crate::std_time::__Actor_DefaultTimer_::new(__h_)), crate::std_time::__DECODE_DefaultTimer_); __a_ });
    crate::settle(timer);
    let mut members: Vec<crate::std_net::Node> = {
        let (mut out, __wid_) = crate::scheduler::salvo_waiter();
        crate::scheduler::salvo_waiter_decoder(__wid_, (|__b_: &[u8]| crate::wire::salvo_decode::<Vec<crate::std_net::Node>>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg)));
        crate::scheduler::salvo_send_wire(nodes, crate::std_net::__Msg_NodeGroup_::Members(out), crate::std_net::__PROTO_NodeGroup_);
        *crate::scheduler::salvo_wait(__wid_).downcast::<Vec<crate::std_net::Node>>().expect("the awaited answer")
    };
    crate::std_core_console::println__Str_(&__handle__2_, &format!("nodes: {}, sequencers: {}", i32::wrapping_add(crate::std_core_list::size_platform_::<crate::std_net::Node>(&members), 1i32), crate::std_core_list::size_platform_::<usize>(&{
        let (mut out, __wid_) = crate::scheduler::salvo_waiter();
        crate::scheduler::salvo_waiter_decoder(__wid_, (|__b_: &[u8]| crate::wire::salvo_decode::<Vec<usize>>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg)));
        crate::scheduler::salvo_send_wire(seq, crate::std_net::__Msg_ActorGroup_::Members(out), crate::std_net::__PROTO_ActorGroup_);
        *crate::scheduler::salvo_wait(__wid_).downcast::<Vec<usize>>().expect("the awaited answer")
    })));
    crate::std_core_console::println__Str_(&__handle__2_, &format!("singleton (b's sequencer is remote: {}):", !(crate::std_net::eq__NodeId_NodeId_(&crate::std_net::node_of(remote_seq), &crate::std_net::this_node()))));
    let mut __use__5_: crate::LastHost = crate::LastHost::new(nodes, (a).clone());
    let __handle__6_ = crate::std_net::Leader::shared(__use__5_);
    crate::two_ids(&__handle__6_, &__handle__2_, seq);
    crate::std_core_console::println__Str_(&__handle__2_, &String::from("sharded:"));
    crate::shop(&__handle__2_, stock);
    crate::std_core_console::println__Str_(&__handle__2_, &String::from("scatter:"));
    let mut __use__7_: crate::Scattering = crate::Scattering::new(index, ({ let __h_ = crate::Gathering::new(); let __cap_ = __h_.__mailbox_capacity_; let __a_ = crate::scheduler::salvo_spawn(p, __cap_ as usize, std::boxed::Box::new(crate::__Actor_Gathering_::new(__h_)), crate::__DECODE_Gathering_); __a_ }));
    let __handle__8_ = crate::Search::shared(__use__7_);
    crate::std_core_console::println__Str_(&__handle__2_, &format!("  salvo: {}, actors: {}, none: {}", crate::count(&__handle__8_, String::from("salvo")), crate::count(&__handle__8_, String::from("actors")), crate::count(&__handle__8_, String::from("none"))));
    crate::std_core_console::println__Str_(&__handle__2_, &String::from("hedge:"));
    let mut __use__9_: crate::Hedging = crate::Hedging::new(looks, ({ let __h_ = crate::Racing::new(); let __cap_ = __h_.__mailbox_capacity_; let __a_ = crate::scheduler::salvo_spawn(p, __cap_ as usize, std::boxed::Box::new(crate::__Actor_Racing_::new(__h_)), crate::__DECODE_Racing_); __a_ }));
    let __handle__10_ = crate::Lookup::shared(__use__9_);
    crate::std_core_console::println__Str_(&__handle__2_, &format!("  {}", crate::find(&__handle__10_, String::from("k1"))));
    let mut _stopped: bool = {
        let (mut done, __wid_) = crate::scheduler::salvo_waiter();
        crate::scheduler::salvo_waiter_decoder(__wid_, (|__b_: &[u8]| crate::wire::salvo_decode::<bool>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg)));
        crate::scheduler::salvo_send_wire(booter, crate::__Msg_Boot_::Stop(done), crate::__PROTO_Boot_);
        *crate::scheduler::salvo_wait(__wid_).downcast::<bool>().expect("the awaited answer")
    };
    crate::settle(timer);
    crate::std_core_console::println__Str_(&__handle__2_, &String::from("after b left:"));
    crate::std_core_console::println__Str_(&__handle__2_, &format!("  sequencers: {}", crate::std_core_list::size_platform_::<usize>(&{
        let (mut out, __wid_) = crate::scheduler::salvo_waiter();
        crate::scheduler::salvo_waiter_decoder(__wid_, (|__b_: &[u8]| crate::wire::salvo_decode::<Vec<usize>>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg)));
        crate::scheduler::salvo_send_wire(seq, crate::std_net::__Msg_ActorGroup_::Members(out), crate::std_net::__PROTO_ActorGroup_);
        *crate::scheduler::salvo_wait(__wid_).downcast::<Vec<usize>>().expect("the awaited answer")
    })));
    crate::two_ids(&__handle__6_, &__handle__2_, seq);
}

pub struct SequencerNext {
    pub out: crate::scheduler::SalvoReply,
}
crate::lent::lent_by_ref!([] SequencerNext);

impl std::fmt::Debug for SequencerNext {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Sequencer.Next")
            .field("out", &"<opaque>")
            .finish()
    }
}

impl crate::wire::__Wire_ for SequencerNext {
    fn __name_() -> String {
        "Sequencer.Next§main".to_string()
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

pub struct InventoryReserve {
    pub sku: String,
    pub qty: i32,
    pub out: crate::scheduler::SalvoReply,
}
crate::lent::lent_by_ref!([] InventoryReserve);

impl std::fmt::Debug for InventoryReserve {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Inventory.Reserve")
            .field("sku", &self.sku)
            .field("qty", &self.qty)
            .field("out", &"<opaque>")
            .finish()
    }
}

impl crate::wire::__Wire_ for InventoryReserve {
    fn __name_() -> String {
        "Inventory.Reserve§main".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.sku, out);
        crate::wire::__Wire_::__enc_(&self.qty, out);
        crate::wire::__Wire_::__enc_(&self.out, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            sku: crate::wire::__Wire_::__dec_(r)?,
            qty: crate::wire::__Wire_::__dec_(r)?,
            out: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub struct SearchQuery {
    pub word: String,
    pub out: crate::scheduler::SalvoReply,
}
crate::lent::lent_by_ref!([] SearchQuery);

impl std::fmt::Debug for SearchQuery {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Search.Query")
            .field("word", &self.word)
            .field("out", &"<opaque>")
            .finish()
    }
}

impl crate::wire::__Wire_ for SearchQuery {
    fn __name_() -> String {
        "Search.Query§main".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.word, out);
        crate::wire::__Wire_::__enc_(&self.out, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            word: crate::wire::__Wire_::__dec_(r)?,
            out: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub struct LookupLookup {
    pub key: String,
    pub out: crate::scheduler::SalvoReply,
}
crate::lent::lent_by_ref!([] LookupLookup);

impl std::fmt::Debug for LookupLookup {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Lookup.Lookup")
            .field("key", &self.key)
            .field("out", &"<opaque>")
            .finish()
    }
}

impl crate::wire::__Wire_ for LookupLookup {
    fn __name_() -> String {
        "Lookup.Lookup§main".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.key, out);
        crate::wire::__Wire_::__enc_(&self.out, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            key: crate::wire::__Wire_::__dec_(r)?,
            out: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub struct GatherScatter {
    pub word: String,
    pub members: Vec<usize>,
    pub out: crate::scheduler::SalvoReply,
}
crate::lent::lent_by_ref!([] GatherScatter);

impl std::fmt::Debug for GatherScatter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Gather.Scatter")
            .field("word", &self.word)
            .field("members", &self.members)
            .field("out", &"<opaque>")
            .finish()
    }
}

impl crate::wire::__Wire_ for GatherScatter {
    fn __name_() -> String {
        "Gather.Scatter§main".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.word, out);
        crate::wire::__Wire_::__enc_(&self.members, out);
        crate::wire::__Wire_::__enc_(&self.out, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            word: crate::wire::__Wire_::__dec_(r)?,
            members: crate::wire::__Wire_::__dec_(r)?,
            out: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub struct RaceRace {
    pub key: String,
    pub members: Vec<usize>,
    pub out: crate::scheduler::SalvoReply,
}
crate::lent::lent_by_ref!([] RaceRace);

impl std::fmt::Debug for RaceRace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Race.Race")
            .field("key", &self.key)
            .field("members", &self.members)
            .field("out", &"<opaque>")
            .finish()
    }
}

impl crate::wire::__Wire_ for RaceRace {
    fn __name_() -> String {
        "Race.Race§main".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.key, out);
        crate::wire::__Wire_::__enc_(&self.members, out);
        crate::wire::__Wire_::__enc_(&self.out, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            key: crate::wire::__Wire_::__dec_(r)?,
            members: crate::wire::__Wire_::__dec_(r)?,
            out: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub struct BootBoot {
    pub done: crate::scheduler::SalvoReply,
}
crate::lent::lent_by_ref!([] BootBoot);

impl std::fmt::Debug for BootBoot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Boot.Boot")
            .field("done", &"<opaque>")
            .finish()
    }
}

impl crate::wire::__Wire_ for BootBoot {
    fn __name_() -> String {
        "Boot.Boot§main".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.done, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            done: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub struct BootStop {
    pub done: crate::scheduler::SalvoReply,
}
crate::lent::lent_by_ref!([] BootStop);

impl std::fmt::Debug for BootStop {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Boot.Stop")
            .field("done", &"<opaque>")
            .finish()
    }
}

impl crate::wire::__Wire_ for BootStop {
    fn __name_() -> String {
        "Boot.Stop§main".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.done, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            done: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub struct Elected__Sequencer_ {
    group: usize,
    config: crate::std_net::RouteConfig,
    __dep0_: crate::std_net::Leader,
    seen: i64,
    chosen: Option<usize>,
    pub __mailbox_capacity_: i32,
    __addr_: Option<usize>,
    __parked_: std::collections::HashMap<u64, __Cont_Elected__Sequencer__>,
}
crate::lent::lent_by_ref!([] Elected__Sequencer_);

impl Elected__Sequencer_ {
    pub fn new(group: usize, config: crate::std_net::RouteConfig, __dep0_: crate::std_net::Leader) -> Self {
        Self {
            group: group.clone(),
            config: config.clone(),
            __dep0_,
            seen: i64::wrapping_neg(1i64),
            chosen: None,
            __mailbox_capacity_: 16i32,
            __addr_: None,
            __parked_: std::collections::HashMap::new()
        }
    }
}

impl crate::__Stateful_Sequencer_ for Elected__Sequencer_ {
    fn next(&mut self, out: crate::scheduler::SalvoReply) {
        let __msg_p0_ = out;
        let mut m: crate::SequencerNext = crate::SequencerNext { out: __msg_p0_ };
        let mut wait: crate::std_time::Duration = (self.config.first_wait).clone();
        loop {
            let mut view: crate::std_net::RouteView = crate::std_net::route_view(self.group);
            if (view.version != self.seen) {
                self.chosen = crate::std_net::on_leader(&self.__dep0_, &view);
                self.seen = view.version;
            };
            let mut to: Option<usize> = (self.chosen).clone();
            if !(to.is_none()) {
                let mut to__1_ = to.unwrap();
                let mut __fwd_to__m1_: usize = to__1_;
                let mut __fwd_msg__m2_: crate::SequencerNext = m;
                crate::scheduler::salvo_send_wire(__fwd_to__m1_, crate::__Msg_Sequencer_::Next(__fwd_msg__m2_.out), crate::__PROTO_Sequencer_);
                return;
            };
            wait = crate::std_net::route_wait(self.group, &view, wait, &self.config);
        }
        panic!("salvo: unreachable at std.net:1893:9");
    }
}

pub struct __Actor_Elected__Sequencer__ {
    handler: Elected__Sequencer_,
}

impl __Actor_Elected__Sequencer__ {
    pub fn new(handler: Elected__Sequencer_) -> Self {
        Self { handler }
    }
}

impl crate::scheduler::SalvoActor for __Actor_Elected__Sequencer__ {
    fn handle(&mut self, _ctx: &crate::scheduler::SalvoCtx, msg: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let msg = *msg.downcast::<crate::__Msg_Sequencer_>().expect("message of this protocol");
        crate::__dispatch_Elected__Sequencer__Sequencer_(&mut self.handler, msg);
    }

    fn resume(&mut self, _ctx: &crate::scheduler::SalvoCtx, slot: u64, value: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let Some(__cont_) = self.handler.__parked_.remove(&slot) else {
            return; // a reply whose continuation is gone: nothing to run
        };
        match __cont_ {
            __Cont_Elected__Sequencer__::Next => crate::__dispatch_Elected__Sequencer__Sequencer_(&mut self.handler, crate::__Msg_Sequencer_::Next(*value.downcast::<crate::scheduler::SalvoReply>().expect("the awaited answer"))),
        }
    }

    fn decode_reply(&self, slot: u64, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
        match self.handler.__parked_.get(&slot)? {
            __Cont_Elected__Sequencer__::Next{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<crate::scheduler::SalvoReply>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
        }
    }
}

pub const __DECODE_Elected__Sequencer__: Option<crate::scheduler::MsgDecoder> = Some(__decode_msg_Elected__Sequencer__);
fn __decode_msg_Elected__Sequencer__(proto: &str, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
    if proto == crate::__PROTO_Sequencer_ {
        return crate::wire::salvo_decode::<crate::__Msg_Sequencer_>(payload).map(|__m_| std::boxed::Box::new(__m_) as crate::scheduler::SalvoMsg);
    }
    None
}

pub struct Sharded__Inventory_ {
    group: usize,
    config: crate::std_net::RouteConfig,
    key: std::boxed::Box<dyn Fn(&crate::InventoryReserve) -> Option<i64> + Send + Sync>,
    pub __mailbox_capacity_: i32,
    __addr_: Option<usize>,
    __parked_: std::collections::HashMap<u64, __Cont_Sharded__Inventory__>,
}
crate::lent::lent_by_ref!([] Sharded__Inventory_);

impl Sharded__Inventory_ {
    pub fn new(group: usize, config: crate::std_net::RouteConfig, key: impl Fn(&crate::InventoryReserve) -> Option<i64> + Send + Sync + 'static) -> Self {
        Self {
            group,
            config,
            key: std::boxed::Box::new(key),
            __mailbox_capacity_: 16i32,
            __addr_: None,
            __parked_: std::collections::HashMap::new()
        }
    }
}

impl crate::__Stateful_Inventory_ for Sharded__Inventory_ {
    fn reserve(&mut self, sku: String, qty: i32, out: crate::scheduler::SalvoReply) {
        let __msg_p0_ = sku;
        let __msg_p1_ = qty;
        let __msg_p2_ = out;
        let mut m: crate::InventoryReserve = crate::InventoryReserve { sku: __msg_p0_, qty: __msg_p1_, out: __msg_p2_ };
        let mut k: i64 = {
            let mut __pick1_: Option<i64> = (self.key)(&m);
            if __pick1_.is_some() {
                let mut __pick1__1_ = __pick1_.unwrap();
                __pick1__1_
            } else {
                0i64
            }
        };
        let mut magnitude: i64 = if (k < 0i64) {
            i64::wrapping_sub(0i64, k)
        } else {
            k
        };
        let mut wait: crate::std_time::Duration = (self.config.first_wait).clone();
        loop {
            let mut view: crate::std_net::RouteView = crate::std_net::route_view(self.group);
            let mut n: i32 = crate::std_core_list::size_platform_::<crate::std_net::RouteMember>(&view.members);
            if (n > 0i32) {
                let __h1__: usize = crate::std_core_list::get_platform_::<_, crate::seq::Owned>(&view.members, ((i64::wrapping_rem(magnitude, ((n) as i64))) as i32)).expect("salvo: value is absent at std.net:1793:83");
                let mut __fwd_to__m1_: usize = view.members[__h1__].addr;
                let mut __fwd_msg__m2_: crate::InventoryReserve = m;
                crate::scheduler::salvo_send_wire(__fwd_to__m1_, crate::__Msg_Inventory_::Reserve(__fwd_msg__m2_.sku, __fwd_msg__m2_.qty, __fwd_msg__m2_.out), crate::__PROTO_Inventory_);
                return;
            };
            wait = crate::std_net::route_wait(self.group, &view, wait, &self.config);
        }
        panic!("salvo: unreachable at std.net:1789:9");
    }
}

pub struct __Actor_Sharded__Inventory__ {
    handler: Sharded__Inventory_,
}

impl __Actor_Sharded__Inventory__ {
    pub fn new(handler: Sharded__Inventory_) -> Self {
        Self { handler }
    }
}

impl crate::scheduler::SalvoActor for __Actor_Sharded__Inventory__ {
    fn handle(&mut self, _ctx: &crate::scheduler::SalvoCtx, msg: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let msg = *msg.downcast::<crate::__Msg_Inventory_>().expect("message of this protocol");
        crate::__dispatch_Sharded__Inventory__Inventory_(&mut self.handler, msg);
    }

    fn resume(&mut self, _ctx: &crate::scheduler::SalvoCtx, slot: u64, value: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let Some(__cont_) = self.handler.__parked_.remove(&slot) else {
            return; // a reply whose continuation is gone: nothing to run
        };
        match __cont_ {
            __Cont_Sharded__Inventory__::Reserve(__msg_p0_, __msg_p1_) => crate::__dispatch_Sharded__Inventory__Inventory_(&mut self.handler, crate::__Msg_Inventory_::Reserve(__msg_p0_, __msg_p1_, *value.downcast::<crate::scheduler::SalvoReply>().expect("the awaited answer"))),
        }
    }

    fn decode_reply(&self, slot: u64, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
        match self.handler.__parked_.get(&slot)? {
            __Cont_Sharded__Inventory__::Reserve{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<crate::scheduler::SalvoReply>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
        }
    }
}

pub const __DECODE_Sharded__Inventory__: Option<crate::scheduler::MsgDecoder> = Some(__decode_msg_Sharded__Inventory__);
fn __decode_msg_Sharded__Inventory__(proto: &str, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
    if proto == crate::__PROTO_Inventory_ {
        return crate::wire::salvo_decode::<crate::__Msg_Inventory_>(payload).map(|__m_| std::boxed::Box::new(__m_) as crate::scheduler::SalvoMsg);
    }
    None
}

pub enum __Msg_Sequencer_ {
    Next(crate::scheduler::SalvoReply),
}
crate::lent::lent_by_ref!([] __Msg_Sequencer_);

impl crate::wire::__Wire_ for __Msg_Sequencer_ {
    fn __name_() -> String {
        "__Msg_Sequencer_".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            __Msg_Sequencer_::Next(__p0_) => {
                crate::wire::__enc_name_("next", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
            }
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "next" => Some(__Msg_Sequencer_::Next(crate::wire::__Wire_::__dec_(r)?)),
            _ => None,
        }
    }
}

/// [actor-protocol-hash] The canonical hash of `Sequencer`.
pub const __PROTO_Sequencer_: &str = "7a5334482e5247f7";

pub enum __Msg_Inventory_ {
    Reserve(String, i32, crate::scheduler::SalvoReply),
}
crate::lent::lent_by_ref!([] __Msg_Inventory_);

impl crate::wire::__Wire_ for __Msg_Inventory_ {
    fn __name_() -> String {
        "__Msg_Inventory_".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            __Msg_Inventory_::Reserve(__p0_, __p1_, __p2_) => {
                crate::wire::__enc_name_("reserve", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
                crate::wire::__Wire_::__enc_(__p1_, out);
                crate::wire::__Wire_::__enc_(__p2_, out);
            }
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "reserve" => Some(__Msg_Inventory_::Reserve(crate::wire::__Wire_::__dec_(r)?, crate::wire::__Wire_::__dec_(r)?, crate::wire::__Wire_::__dec_(r)?)),
            _ => None,
        }
    }
}

/// [actor-protocol-hash] The canonical hash of `Inventory`.
pub const __PROTO_Inventory_: &str = "d3482a697a944808";

pub enum __Msg_Search_ {
    Query(String, crate::scheduler::SalvoReply),
}
crate::lent::lent_by_ref!([] __Msg_Search_);

impl crate::wire::__Wire_ for __Msg_Search_ {
    fn __name_() -> String {
        "__Msg_Search_".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            __Msg_Search_::Query(__p0_, __p1_) => {
                crate::wire::__enc_name_("query", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
                crate::wire::__Wire_::__enc_(__p1_, out);
            }
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "query" => Some(__Msg_Search_::Query(crate::wire::__Wire_::__dec_(r)?, crate::wire::__Wire_::__dec_(r)?)),
            _ => None,
        }
    }
}

/// [actor-protocol-hash] The canonical hash of `Search`.
pub const __PROTO_Search_: &str = "ed817fc30774f01d";

pub enum __Msg_Lookup_ {
    Lookup(String, crate::scheduler::SalvoReply),
}
crate::lent::lent_by_ref!([] __Msg_Lookup_);

impl crate::wire::__Wire_ for __Msg_Lookup_ {
    fn __name_() -> String {
        "__Msg_Lookup_".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            __Msg_Lookup_::Lookup(__p0_, __p1_) => {
                crate::wire::__enc_name_("lookup", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
                crate::wire::__Wire_::__enc_(__p1_, out);
            }
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "lookup" => Some(__Msg_Lookup_::Lookup(crate::wire::__Wire_::__dec_(r)?, crate::wire::__Wire_::__dec_(r)?)),
            _ => None,
        }
    }
}

/// [actor-protocol-hash] The canonical hash of `Lookup`.
pub const __PROTO_Lookup_: &str = "7c0f441570dc9a6f";

pub enum __Msg_Gather_ {
    Scatter(String, Vec<usize>, crate::scheduler::SalvoReply),
}
crate::lent::lent_by_ref!([] __Msg_Gather_);

impl crate::wire::__Wire_ for __Msg_Gather_ {
    fn __name_() -> String {
        "__Msg_Gather_".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            __Msg_Gather_::Scatter(__p0_, __p1_, __p2_) => {
                crate::wire::__enc_name_("scatter", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
                crate::wire::__Wire_::__enc_(__p1_, out);
                crate::wire::__Wire_::__enc_(__p2_, out);
            }
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "scatter" => Some(__Msg_Gather_::Scatter(crate::wire::__Wire_::__dec_(r)?, crate::wire::__Wire_::__dec_(r)?, crate::wire::__Wire_::__dec_(r)?)),
            _ => None,
        }
    }
}

/// [actor-protocol-hash] The canonical hash of `Gather`.
pub const __PROTO_Gather_: &str = "0291bc402e333bd0";

pub enum __Msg_Race_ {
    Race(String, Vec<usize>, crate::scheduler::SalvoReply),
}
crate::lent::lent_by_ref!([] __Msg_Race_);

impl crate::wire::__Wire_ for __Msg_Race_ {
    fn __name_() -> String {
        "__Msg_Race_".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            __Msg_Race_::Race(__p0_, __p1_, __p2_) => {
                crate::wire::__enc_name_("race", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
                crate::wire::__Wire_::__enc_(__p1_, out);
                crate::wire::__Wire_::__enc_(__p2_, out);
            }
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "race" => Some(__Msg_Race_::Race(crate::wire::__Wire_::__dec_(r)?, crate::wire::__Wire_::__dec_(r)?, crate::wire::__Wire_::__dec_(r)?)),
            _ => None,
        }
    }
}

/// [actor-protocol-hash] The canonical hash of `Race`.
pub const __PROTO_Race_: &str = "fb655970ed453877";

pub enum __Msg_Boot_ {
    Boot(crate::scheduler::SalvoReply),
    Stop(crate::scheduler::SalvoReply),
}
crate::lent::lent_by_ref!([] __Msg_Boot_);

impl crate::wire::__Wire_ for __Msg_Boot_ {
    fn __name_() -> String {
        "__Msg_Boot_".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            __Msg_Boot_::Boot(__p0_) => {
                crate::wire::__enc_name_("boot", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
            }
            __Msg_Boot_::Stop(__p0_) => {
                crate::wire::__enc_name_("stop", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
            }
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "boot" => Some(__Msg_Boot_::Boot(crate::wire::__Wire_::__dec_(r)?)),
            "stop" => Some(__Msg_Boot_::Stop(crate::wire::__Wire_::__dec_(r)?)),
            _ => None,
        }
    }
}

/// [actor-protocol-hash] The canonical hash of `Boot`.
pub const __PROTO_Boot_: &str = "a5a2c563761bc205";

pub enum __Cont_Sequencing_ {
    Next,
}
crate::lent::lent_by_ref!([] __Cont_Sequencing_);

pub enum __Cont_Stocking_ {
    Reserve(String, i32),
}
crate::lent::lent_by_ref!([] __Cont_Stocking_);

pub enum __Cont_Indexing_ {
    Query(String),
}
crate::lent::lent_by_ref!([] __Cont_Indexing_);

pub enum __Cont_Looking_ {
    Lookup(String),
}
crate::lent::lent_by_ref!([] __Cont_Looking_);

pub enum __Cont_SlowLooking_ {
    Lookup(String),
    Answer(String, crate::scheduler::SalvoReply),
}
crate::lent::lent_by_ref!([] __Cont_SlowLooking_);

pub enum __Priv_SlowLooking_ {
    Answer(String, crate::scheduler::SalvoReply, crate::std_time::Fired),
}
crate::lent::lent_by_ref!([] __Priv_SlowLooking_);

pub enum __Cont_Scattering_ {
    Query(String),
}
crate::lent::lent_by_ref!([] __Cont_Scattering_);

pub enum __Cont_Gathering_ {
    Scatter(String, Vec<usize>),
    Partial,
}
crate::lent::lent_by_ref!([] __Cont_Gathering_);

pub enum __Priv_Gathering_ {
    Partial(i32),
}
crate::lent::lent_by_ref!([] __Priv_Gathering_);

pub enum __Cont_Hedging_ {
    Lookup(String),
}
crate::lent::lent_by_ref!([] __Cont_Hedging_);

pub enum __Cont_Racing_ {
    Race(String, Vec<usize>),
    First,
}
crate::lent::lent_by_ref!([] __Cont_Racing_);

pub enum __Priv_Racing_ {
    First(String),
}
crate::lent::lent_by_ref!([] __Priv_Racing_);

pub enum __Cont_Booting_ {
    Boot,
    Stop,
}
crate::lent::lent_by_ref!([] __Cont_Booting_);

pub enum __Cont_Elected__Sequencer__ {
    Next,
}
crate::lent::lent_by_ref!([] __Cont_Elected__Sequencer__);

pub enum __Cont_Sharded__Inventory__ {
    Reserve(String, i32),
}
crate::lent::lent_by_ref!([] __Cont_Sharded__Inventory__);

#[derive(Clone)]
pub struct __Stub_Sequencer_ {
    addr_: usize,
}
crate::lent::lent_by_clone!([] __Stub_Sequencer_);

impl __Stub_Sequencer_ {
    pub fn new(addr_: usize) -> Self {
        Self {
            addr_
        }
    }
}

impl crate::__Stateless_Sequencer_ for __Stub_Sequencer_ {
    fn next(&self, out: crate::scheduler::SalvoReply) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::__Msg_Sequencer_::Next(out), crate::__PROTO_Sequencer_);
    }
}

#[derive(Clone)]
pub struct __Stub_Inventory_ {
    addr_: usize,
}
crate::lent::lent_by_clone!([] __Stub_Inventory_);

impl __Stub_Inventory_ {
    pub fn new(addr_: usize) -> Self {
        Self {
            addr_
        }
    }
}

impl crate::__Stateless_Inventory_ for __Stub_Inventory_ {
    fn reserve(&self, sku: String, qty: i32, out: crate::scheduler::SalvoReply) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::__Msg_Inventory_::Reserve(sku, qty, out), crate::__PROTO_Inventory_);
    }
}

#[derive(Clone)]
pub struct __Stub_Search_ {
    addr_: usize,
}
crate::lent::lent_by_clone!([] __Stub_Search_);

impl __Stub_Search_ {
    pub fn new(addr_: usize) -> Self {
        Self {
            addr_
        }
    }
}

impl crate::__Stateless_Search_ for __Stub_Search_ {
    fn query(&self, word: String, out: crate::scheduler::SalvoReply) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::__Msg_Search_::Query(word, out), crate::__PROTO_Search_);
    }
}

#[derive(Clone)]
pub struct __Stub_Lookup_ {
    addr_: usize,
}
crate::lent::lent_by_clone!([] __Stub_Lookup_);

impl __Stub_Lookup_ {
    pub fn new(addr_: usize) -> Self {
        Self {
            addr_
        }
    }
}

impl crate::__Stateless_Lookup_ for __Stub_Lookup_ {
    fn lookup(&self, key: String, out: crate::scheduler::SalvoReply) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::__Msg_Lookup_::Lookup(key, out), crate::__PROTO_Lookup_);
    }
}

#[derive(Clone)]
pub struct __Stub_Gather_ {
    addr_: usize,
}
crate::lent::lent_by_clone!([] __Stub_Gather_);

impl __Stub_Gather_ {
    pub fn new(addr_: usize) -> Self {
        Self {
            addr_
        }
    }
}

impl crate::__Stateless_Gather_ for __Stub_Gather_ {
    fn scatter(&self, word: String, members: Vec<usize>, out: crate::scheduler::SalvoReply) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::__Msg_Gather_::Scatter(word, members, out), crate::__PROTO_Gather_);
    }
}

#[derive(Clone)]
pub struct __Stub_Race_ {
    addr_: usize,
}
crate::lent::lent_by_clone!([] __Stub_Race_);

impl __Stub_Race_ {
    pub fn new(addr_: usize) -> Self {
        Self {
            addr_
        }
    }
}

impl crate::__Stateless_Race_ for __Stub_Race_ {
    fn race(&self, key: String, members: Vec<usize>, out: crate::scheduler::SalvoReply) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::__Msg_Race_::Race(key, members, out), crate::__PROTO_Race_);
    }
}

#[derive(Clone)]
pub struct __Stub_Boot_ {
    addr_: usize,
}
crate::lent::lent_by_clone!([] __Stub_Boot_);

impl __Stub_Boot_ {
    pub fn new(addr_: usize) -> Self {
        Self {
            addr_
        }
    }
}

impl crate::__Stateless_Boot_ for __Stub_Boot_ {
    fn boot(&self, done: crate::scheduler::SalvoReply) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::__Msg_Boot_::Boot(done), crate::__PROTO_Boot_);
    }
    fn stop(&self, done: crate::scheduler::SalvoReply) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::__Msg_Boot_::Stop(done), crate::__PROTO_Boot_);
    }
}

pub fn __dispatch_Sequencing_Sequencer_(__handler_: &mut crate::Sequencing, mut __msg_: crate::__Msg_Sequencer_) {
    if matches!(__msg_, crate::__Msg_Sequencer_::Next(..)) {
        let crate::__Msg_Sequencer_::Next(out) = __msg_;
        crate::__Stateful_Sequencer_::next(&mut *__handler_, out);
    };
}

pub fn __dispatch_Stocking_Inventory_(__handler_: &mut crate::Stocking, mut __msg_: crate::__Msg_Inventory_) {
    if matches!(__msg_, crate::__Msg_Inventory_::Reserve(..)) {
        let crate::__Msg_Inventory_::Reserve(sku, qty, out) = __msg_;
        crate::__Stateful_Inventory_::reserve(&mut *__handler_, sku, qty, out);
    };
}

pub fn __dispatch_Indexing_Search_(__handler_: &mut crate::Indexing, mut __msg_: crate::__Msg_Search_) {
    if matches!(__msg_, crate::__Msg_Search_::Query(..)) {
        let crate::__Msg_Search_::Query(word, out) = __msg_;
        crate::__Stateless_Search_::query(&mut *__handler_, word, out);
    };
}

pub fn __dispatch_Looking_Lookup_(__handler_: &mut crate::Looking, mut __msg_: crate::__Msg_Lookup_) {
    if matches!(__msg_, crate::__Msg_Lookup_::Lookup(..)) {
        let crate::__Msg_Lookup_::Lookup(key, out) = __msg_;
        crate::__Stateless_Lookup_::lookup(&mut *__handler_, key, out);
    };
}

pub fn __dispatch_SlowLooking_Lookup_(__handler_: &mut crate::SlowLooking, mut __msg_: crate::__Msg_Lookup_) {
    if matches!(__msg_, crate::__Msg_Lookup_::Lookup(..)) {
        let crate::__Msg_Lookup_::Lookup(key, out) = __msg_;
        crate::__Stateful_Lookup_::lookup(&mut *__handler_, key, out);
    };
}

pub fn __dispatch_priv_SlowLooking_(__handler_: &mut crate::SlowLooking, mut __msg_: crate::__Priv_SlowLooking_) {
    if matches!(__msg_, crate::__Priv_SlowLooking_::Answer(..)) {
        let crate::__Priv_SlowLooking_::Answer(key, out, fired) = __msg_;
        __handler_.answer(key, out, fired);
    };
}

pub fn __dispatch_Scattering_Search_(__handler_: &mut crate::Scattering, mut __msg_: crate::__Msg_Search_) {
    if matches!(__msg_, crate::__Msg_Search_::Query(..)) {
        let crate::__Msg_Search_::Query(word, out) = __msg_;
        crate::__Stateless_Search_::query(&mut *__handler_, word, out);
    };
}

pub fn __dispatch_Gathering_Gather_(__handler_: &mut crate::Gathering, mut __msg_: crate::__Msg_Gather_) {
    if matches!(__msg_, crate::__Msg_Gather_::Scatter(..)) {
        let crate::__Msg_Gather_::Scatter(word, members, out) = __msg_;
        crate::__Stateful_Gather_::scatter(&mut *__handler_, word, members, out);
    };
}

pub fn __dispatch_priv_Gathering_(__handler_: &mut crate::Gathering, mut __msg_: crate::__Priv_Gathering_) {
    if matches!(__msg_, crate::__Priv_Gathering_::Partial(..)) {
        let crate::__Priv_Gathering_::Partial(n) = __msg_;
        __handler_.partial(n);
    };
}

pub fn __dispatch_Hedging_Lookup_(__handler_: &mut crate::Hedging, mut __msg_: crate::__Msg_Lookup_) {
    if matches!(__msg_, crate::__Msg_Lookup_::Lookup(..)) {
        let crate::__Msg_Lookup_::Lookup(key, out) = __msg_;
        crate::__Stateless_Lookup_::lookup(&mut *__handler_, key, out);
    };
}

pub fn __dispatch_Racing_Race_(__handler_: &mut crate::Racing, mut __msg_: crate::__Msg_Race_) {
    if matches!(__msg_, crate::__Msg_Race_::Race(..)) {
        let crate::__Msg_Race_::Race(key, members, out) = __msg_;
        crate::__Stateful_Race_::race(&mut *__handler_, key, members, out);
    };
}

pub fn __dispatch_priv_Racing_(__handler_: &mut crate::Racing, mut __msg_: crate::__Priv_Racing_) {
    if matches!(__msg_, crate::__Priv_Racing_::First(..)) {
        let crate::__Priv_Racing_::First(answer) = __msg_;
        __handler_.first(answer);
    };
}

pub fn __dispatch_Booting_Boot_(__handler_: &mut crate::Booting, mut __msg_: crate::__Msg_Boot_) {
    if matches!(__msg_, crate::__Msg_Boot_::Boot(..)) {
        let crate::__Msg_Boot_::Boot(done) = __msg_ else { unreachable!() };
        crate::__Stateful_Boot_::boot(&mut *__handler_, done);
    } else {
        let crate::__Msg_Boot_::Stop(done) = __msg_ else { unreachable!() };
        crate::__Stateful_Boot_::stop(&mut *__handler_, done);
    };
}

pub fn __dispatch_Elected__Sequencer__Sequencer_(__handler_: &mut crate::Elected__Sequencer_, mut __msg_: crate::__Msg_Sequencer_) {
    if matches!(__msg_, crate::__Msg_Sequencer_::Next(..)) {
        let crate::__Msg_Sequencer_::Next(out) = __msg_;
        crate::__Stateful_Sequencer_::next(&mut *__handler_, out);
    };
}

pub fn __dispatch_Sharded__Inventory__Inventory_(__handler_: &mut crate::Sharded__Inventory_, mut __msg_: crate::__Msg_Inventory_) {
    if matches!(__msg_, crate::__Msg_Inventory_::Reserve(..)) {
        let crate::__Msg_Inventory_::Reserve(sku, qty, out) = __msg_;
        crate::__Stateful_Inventory_::reserve(&mut *__handler_, sku, qty, out);
    };
}
