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
#[path = "std/core/basic.rs"]
pub mod std_core_basic;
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
#[path = "std/core/set.rs"]
pub mod std_core_set;
#[path = "std/core/string.rs"]
pub mod std_core_string;
#[path = "std/runtime.rs"]
pub mod std_runtime;
#[path = "std/runtime/routing.rs"]
pub mod std_runtime_routing;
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
#[path = "platform/std/core/string.rs"]
pub mod platform_std_core_string;
#[path = "platform/std/runtime/routing.rs"]
pub mod platform_std_runtime_routing;
#[path = "platform/std/runtime.rs"]
pub mod platform_std_runtime;

use crate::std_core_actor::Exit;
use crate::std_core_list::List;
use crate::std_core_deque::add_last_platform_;
use crate::std_core_deque::drain;
use crate::std_core_list::get_platform_;
use crate::std_core_deque::mut_deque_of;
use crate::std_core_actor::pool;
use crate::std_core_console::println__Str_;
use crate::std_core_deque::remove_first_platform_;
use crate::std_core_string::size_platform_;
use crate::std_core_actor::watch;


pub trait __Stateless_Counter_: Send + Sync {
    fn bump(&self, n: i32);
    fn total(&self, out: crate::scheduler::SalvoReply);
}

pub trait __Stateful_Counter_: Send {
    fn bump(&mut self, n: i32);
    fn total(&mut self, out: crate::scheduler::SalvoReply);
}

pub struct Counter {
    inner: __Inner_Counter_,
}

pub enum __Inner_Counter_ {
    Shared(std::sync::Arc<dyn __Stateless_Counter_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_Counter_>>),
}

impl Clone for Counter {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_Counter_::Shared(h) => __Inner_Counter_::Shared(h.clone()),
            __Inner_Counter_::Locked(h) => __Inner_Counter_::Locked(h.clone()),
        } }
    }
}

impl Counter {
    pub fn shared<__H_: __Stateless_Counter_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Counter_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_Counter_>) -> Self {
        Self { inner: __Inner_Counter_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_Counter_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Counter_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_Counter_>>) -> Self {
        Self { inner: __Inner_Counter_::Locked(inner) }
    }
    pub fn bump(&self, n: i32) {
        match &self.inner {
            __Inner_Counter_::Shared(h) => h.bump(n),
            __Inner_Counter_::Locked(h) => h.lock().unwrap().bump(n),
        }
    }
    pub fn total(&self, out: crate::scheduler::SalvoReply) {
        match &self.inner {
            __Inner_Counter_::Shared(h) => h.total(out),
            __Inner_Counter_::Locked(h) => h.lock().unwrap().total(out),
        }
    }
}
crate::lent::lent_by_clone!([] Counter);

pub struct Counting {
    sum: i32,
    pub __mailbox_capacity_: i32,
    __addr_: Option<usize>,
    __parked_: std::collections::HashMap<u64, __Cont_Counting_>,
}
crate::lent::lent_by_ref!([] Counting);

impl Counting {
    pub fn new() -> Self {
        Self {
            sum: 0i32,
            __mailbox_capacity_: 8i32,
            __addr_: None,
            __parked_: std::collections::HashMap::new()
        }
    }
}

impl crate::__Stateful_Counter_ for Counting {
    fn bump(&mut self, n: i32) {
        self.sum = i32::wrapping_add(self.sum, n);
    }
    fn total(&mut self, out: crate::scheduler::SalvoReply) {
        crate::scheduler::salvo_reply_wire::<i32>(out, self.sum);
    }
}

pub struct __Actor_Counting_ {
    handler: Counting,
}

impl __Actor_Counting_ {
    pub fn new(handler: Counting) -> Self {
        Self { handler }
    }
}

impl crate::scheduler::SalvoActor for __Actor_Counting_ {
    fn handle(&mut self, _ctx: &crate::scheduler::SalvoCtx, msg: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let msg = *msg.downcast::<crate::__Msg_Counter_>().expect("message of this protocol");
        crate::__dispatch_Counting_Counter_(&mut self.handler, msg);
    }

    fn resume(&mut self, _ctx: &crate::scheduler::SalvoCtx, slot: u64, value: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let Some(__cont_) = self.handler.__parked_.remove(&slot) else {
            return; // a reply whose continuation is gone: nothing to run
        };
        match __cont_ {
            __Cont_Counting_::Bump => crate::__dispatch_Counting_Counter_(&mut self.handler, crate::__Msg_Counter_::Bump(*value.downcast::<i32>().expect("the awaited answer"))),
            __Cont_Counting_::Total => crate::__dispatch_Counting_Counter_(&mut self.handler, crate::__Msg_Counter_::Total(*value.downcast::<crate::scheduler::SalvoReply>().expect("the awaited answer"))),
        }
    }

    fn decode_reply(&self, slot: u64, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
        match self.handler.__parked_.get(&slot)? {
            __Cont_Counting_::Bump{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<i32>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
            __Cont_Counting_::Total{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<crate::scheduler::SalvoReply>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
        }
    }
}

pub const __DECODE_Counting_: Option<crate::scheduler::MsgDecoder> = Some(__decode_msg_Counting_);
fn __decode_msg_Counting_(proto: &str, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
    if proto == crate::__PROTO_Counter_ {
        return crate::wire::salvo_decode::<crate::__Msg_Counter_>(payload).map(|__m_| std::boxed::Box::new(__m_) as crate::scheduler::SalvoMsg);
    }
    None
}

pub trait __Stateless_Ledger_: Send + Sync {
    fn report(&self, label: String, out: crate::scheduler::SalvoReply);
    fn reported(&self, label: String, out: crate::scheduler::SalvoReply, total: i32);
}

pub trait __Stateful_Ledger_: Send {
    fn report(&mut self, label: String, out: crate::scheduler::SalvoReply);
    fn reported(&mut self, label: String, out: crate::scheduler::SalvoReply, total: i32);
}

pub struct Ledger {
    inner: __Inner_Ledger_,
}

pub enum __Inner_Ledger_ {
    Shared(std::sync::Arc<dyn __Stateless_Ledger_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_Ledger_>>),
}

impl Clone for Ledger {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_Ledger_::Shared(h) => __Inner_Ledger_::Shared(h.clone()),
            __Inner_Ledger_::Locked(h) => __Inner_Ledger_::Locked(h.clone()),
        } }
    }
}

impl Ledger {
    pub fn shared<__H_: __Stateless_Ledger_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Ledger_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_Ledger_>) -> Self {
        Self { inner: __Inner_Ledger_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_Ledger_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Ledger_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_Ledger_>>) -> Self {
        Self { inner: __Inner_Ledger_::Locked(inner) }
    }
    pub fn report(&self, label: String, out: crate::scheduler::SalvoReply) {
        match &self.inner {
            __Inner_Ledger_::Shared(h) => h.report(label, out),
            __Inner_Ledger_::Locked(h) => h.lock().unwrap().report(label, out),
        }
    }
    pub fn reported(&self, label: String, out: crate::scheduler::SalvoReply, total: i32) {
        match &self.inner {
            __Inner_Ledger_::Shared(h) => h.reported(label, out, total),
            __Inner_Ledger_::Locked(h) => h.lock().unwrap().reported(label, out, total),
        }
    }
}
crate::lent::lent_by_clone!([] Ledger);

pub struct Bookkeeping {
    __dep0_: crate::Counter,
    pub __mailbox_capacity_: i32,
    __addr_: Option<usize>,
    __parked_: std::collections::HashMap<u64, __Cont_Bookkeeping_>,
}
crate::lent::lent_by_ref!([] Bookkeeping);

impl Bookkeeping {
    pub fn new(__dep0_: crate::Counter) -> Self {
        Self {
            __dep0_,
            __mailbox_capacity_: 4i32,
            __addr_: None,
            __parked_: std::collections::HashMap::new()
        }
    }
}

impl crate::__Stateful_Ledger_ for Bookkeeping {
    fn report(&mut self, label: String, out: crate::scheduler::SalvoReply) {
        self.__dep0_.total({ let (__r_, __s_) = crate::scheduler::salvo_mint(self.__addr_.expect("a parking handler runs as an actor")); self.__parked_.insert(__s_, __Cont_Bookkeeping_::Reported(label, out)); __r_ });
    }
    fn reported(&mut self, label: String, out: crate::scheduler::SalvoReply, total: i32) {
        crate::scheduler::salvo_reply_wire::<String>(out, format!("{}={}", label, total));
    }
}

pub struct __Actor_Bookkeeping_ {
    handler: Bookkeeping,
}

impl __Actor_Bookkeeping_ {
    pub fn new(handler: Bookkeeping) -> Self {
        Self { handler }
    }
}

impl crate::scheduler::SalvoActor for __Actor_Bookkeeping_ {
    fn handle(&mut self, _ctx: &crate::scheduler::SalvoCtx, msg: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let msg = *msg.downcast::<crate::__Msg_Ledger_>().expect("message of this protocol");
        crate::__dispatch_Bookkeeping_Ledger_(&mut self.handler, msg);
    }

    fn resume(&mut self, _ctx: &crate::scheduler::SalvoCtx, slot: u64, value: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let Some(__cont_) = self.handler.__parked_.remove(&slot) else {
            return; // a reply whose continuation is gone: nothing to run
        };
        match __cont_ {
            __Cont_Bookkeeping_::Report(label) => crate::__dispatch_Bookkeeping_Ledger_(&mut self.handler, crate::__Msg_Ledger_::Report(label, *value.downcast::<crate::scheduler::SalvoReply>().expect("the awaited answer"))),
            __Cont_Bookkeeping_::Reported(label, out) => crate::__dispatch_Bookkeeping_Ledger_(&mut self.handler, crate::__Msg_Ledger_::Reported(label, out, *value.downcast::<i32>().expect("the awaited answer"))),
        }
    }

    fn decode_reply(&self, slot: u64, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
        match self.handler.__parked_.get(&slot)? {
            __Cont_Bookkeeping_::Report{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<crate::scheduler::SalvoReply>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
            __Cont_Bookkeeping_::Reported{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<i32>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
        }
    }
}

pub const __DECODE_Bookkeeping_: Option<crate::scheduler::MsgDecoder> = Some(__decode_msg_Bookkeeping_);
fn __decode_msg_Bookkeeping_(proto: &str, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
    if proto == crate::__PROTO_Ledger_ {
        return crate::wire::salvo_decode::<crate::__Msg_Ledger_>(payload).map(|__m_| std::boxed::Box::new(__m_) as crate::scheduler::SalvoMsg);
    }
    None
}

pub trait __Stateless_Desk_: Send + Sync {
    fn ticket(&self, out: crate::scheduler::SalvoReply);
    fn serve(&self, name: String);
    fn close_up(&self, reason: String);
}

pub trait __Stateful_Desk_: Send {
    fn ticket(&mut self, out: crate::scheduler::SalvoReply);
    fn serve(&mut self, name: String);
    fn close_up(&mut self, reason: String);
}

pub struct Desk {
    inner: __Inner_Desk_,
}

pub enum __Inner_Desk_ {
    Shared(std::sync::Arc<dyn __Stateless_Desk_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_Desk_>>),
}

impl Clone for Desk {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_Desk_::Shared(h) => __Inner_Desk_::Shared(h.clone()),
            __Inner_Desk_::Locked(h) => __Inner_Desk_::Locked(h.clone()),
        } }
    }
}

impl Desk {
    pub fn shared<__H_: __Stateless_Desk_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Desk_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_Desk_>) -> Self {
        Self { inner: __Inner_Desk_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_Desk_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Desk_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_Desk_>>) -> Self {
        Self { inner: __Inner_Desk_::Locked(inner) }
    }
    pub fn ticket(&self, out: crate::scheduler::SalvoReply) {
        match &self.inner {
            __Inner_Desk_::Shared(h) => h.ticket(out),
            __Inner_Desk_::Locked(h) => h.lock().unwrap().ticket(out),
        }
    }
    pub fn serve(&self, name: String) {
        match &self.inner {
            __Inner_Desk_::Shared(h) => h.serve(name),
            __Inner_Desk_::Locked(h) => h.lock().unwrap().serve(name),
        }
    }
    pub fn close_up(&self, reason: String) {
        match &self.inner {
            __Inner_Desk_::Shared(h) => h.close_up(reason),
            __Inner_Desk_::Locked(h) => h.lock().unwrap().close_up(reason),
        }
    }
}
crate::lent::lent_by_clone!([] Desk);

pub struct Desking {
    room: i32,
    waiting: std::collections::VecDeque<crate::scheduler::SalvoReply>,
    pub __mailbox_capacity_: i32,
    __addr_: Option<usize>,
    __parked_: std::collections::HashMap<u64, __Cont_Desking_>,
}
crate::lent::lent_by_ref!([] Desking);

impl Desking {
    pub fn new(room: i32) -> Self {
        Self {
            room: room.clone(),
            waiting: crate::std_core_deque::mut_deque_of::<crate::scheduler::SalvoReply>(),
            __mailbox_capacity_: room,
            __addr_: None,
            __parked_: std::collections::HashMap::new()
        }
    }
}

impl crate::__Stateful_Desk_ for Desking {
    fn ticket(&mut self, out: crate::scheduler::SalvoReply) {
        crate::std_core_deque::add_last_platform_::<crate::scheduler::SalvoReply>(&mut self.waiting, out);
    }
    fn serve(&mut self, name: String) {
        let mut next: Option<crate::scheduler::SalvoReply> = crate::std_core_deque::remove_first_platform_::<crate::scheduler::SalvoReply>(&mut self.waiting);
        if next.is_some() {
            let mut next__1_ = next.unwrap();
            crate::scheduler::salvo_reply_wire::<String>(next__1_, format!("served {}", name));
        } else if next.is_none() {
        } else {
            panic!("salvo: unhandled union arm at main:118:9");
        };
    }
    fn close_up(&mut self, reason: String) {
        crate::std_core_deque::drain::<crate::scheduler::SalvoReply, ()>(&(), std::mem::take(&mut self.waiting), &mut |mut __leff0_, mut r| {
            crate::scheduler::salvo_reply_wire::<String>(r, format!("closed: {}", reason))
        });
        self.waiting = crate::std_core_deque::mut_deque_of::<crate::scheduler::SalvoReply>();
    }
}

pub struct __Actor_Desking_ {
    handler: Desking,
}

impl __Actor_Desking_ {
    pub fn new(handler: Desking) -> Self {
        Self { handler }
    }
}

impl crate::scheduler::SalvoActor for __Actor_Desking_ {
    fn handle(&mut self, _ctx: &crate::scheduler::SalvoCtx, msg: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let msg = *msg.downcast::<crate::__Msg_Desk_>().expect("message of this protocol");
        crate::__dispatch_Desking_Desk_(&mut self.handler, msg);
    }

    fn resume(&mut self, _ctx: &crate::scheduler::SalvoCtx, slot: u64, value: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let Some(__cont_) = self.handler.__parked_.remove(&slot) else {
            return; // a reply whose continuation is gone: nothing to run
        };
        match __cont_ {
            __Cont_Desking_::Ticket => crate::__dispatch_Desking_Desk_(&mut self.handler, crate::__Msg_Desk_::Ticket(*value.downcast::<crate::scheduler::SalvoReply>().expect("the awaited answer"))),
            __Cont_Desking_::Serve => crate::__dispatch_Desking_Desk_(&mut self.handler, crate::__Msg_Desk_::Serve(*value.downcast::<String>().expect("the awaited answer"))),
            __Cont_Desking_::CloseUp => crate::__dispatch_Desking_Desk_(&mut self.handler, crate::__Msg_Desk_::CloseUp(*value.downcast::<String>().expect("the awaited answer"))),
        }
    }

    fn decode_reply(&self, slot: u64, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
        match self.handler.__parked_.get(&slot)? {
            __Cont_Desking_::Ticket{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<crate::scheduler::SalvoReply>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
            __Cont_Desking_::Serve{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<String>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
            __Cont_Desking_::CloseUp{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<String>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
        }
    }
}

pub const __DECODE_Desking_: Option<crate::scheduler::MsgDecoder> = Some(__decode_msg_Desking_);
fn __decode_msg_Desking_(proto: &str, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
    if proto == crate::__PROTO_Desk_ {
        return crate::wire::salvo_decode::<crate::__Msg_Desk_>(payload).map(|__m_| std::boxed::Box::new(__m_) as crate::scheduler::SalvoMsg);
    }
    None
}

pub trait __Stateless_Fragile_: Send + Sync {
    fn crash(&self);
}

pub trait __Stateful_Fragile_: Send {
    fn crash(&mut self);
}

pub struct Fragile {
    inner: __Inner_Fragile_,
}

pub enum __Inner_Fragile_ {
    Shared(std::sync::Arc<dyn __Stateless_Fragile_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_Fragile_>>),
}

impl Clone for Fragile {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_Fragile_::Shared(h) => __Inner_Fragile_::Shared(h.clone()),
            __Inner_Fragile_::Locked(h) => __Inner_Fragile_::Locked(h.clone()),
        } }
    }
}

impl Fragile {
    pub fn shared<__H_: __Stateless_Fragile_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Fragile_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_Fragile_>) -> Self {
        Self { inner: __Inner_Fragile_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_Fragile_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Fragile_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_Fragile_>>) -> Self {
        Self { inner: __Inner_Fragile_::Locked(inner) }
    }
    pub fn crash(&self) {
        match &self.inner {
            __Inner_Fragile_::Shared(h) => h.crash(),
            __Inner_Fragile_::Locked(h) => h.lock().unwrap().crash(),
        }
    }
}
crate::lent::lent_by_clone!([] Fragile);

pub struct Breaking {
    pub __mailbox_capacity_: i32,
    __addr_: Option<usize>,
}
crate::lent::lent_by_ref!([] Breaking);

impl Breaking {
    pub fn new() -> Self {
        Self {
            __mailbox_capacity_: 1i32,
            __addr_: None
        }
    }
}

impl crate::__Stateless_Fragile_ for Breaking {
    fn crash(&self) {
        let mut empty: Vec<i32> = crate::std_core_list::List::<i32>();
        let mut boom: i32 = {
            let mut __pick1_: Option<i32> = crate::std_core_list::get_platform_::<_, crate::seq::Stored>(&empty, 7i32);
            if __pick1_.is_some() {
                let mut __pick1__1_ = __pick1_.unwrap();
                __pick1__1_
            } else {
                panic!("salvo: unreachable at main:151:37")
            }
        };
    }
}

pub struct __Actor_Breaking_ {
    handler: Breaking,
}

impl __Actor_Breaking_ {
    pub fn new(handler: Breaking) -> Self {
        Self { handler }
    }
}

impl crate::scheduler::SalvoActor for __Actor_Breaking_ {
    fn handle(&mut self, _ctx: &crate::scheduler::SalvoCtx, msg: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let msg = *msg.downcast::<crate::__Msg_Fragile_>().expect("message of this protocol");
        crate::__dispatch_Breaking_Fragile_(&mut self.handler, msg);
    }

    fn resume(&mut self, _ctx: &crate::scheduler::SalvoCtx, _slot: u64, _value: crate::scheduler::SalvoMsg) {
        unreachable!("this protocol has no continuation targets")
    }
}

pub const __DECODE_Breaking_: Option<crate::scheduler::MsgDecoder> = Some(__decode_msg_Breaking_);
fn __decode_msg_Breaking_(proto: &str, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
    if proto == crate::__PROTO_Fragile_ {
        return crate::wire::salvo_decode::<crate::__Msg_Fragile_>(payload).map(|__m_| std::boxed::Box::new(__m_) as crate::scheduler::SalvoMsg);
    }
    None
}

pub fn formatted(mut label: String, mut out: crate::scheduler::SalvoReply, mut total: i32) {
    crate::scheduler::salvo_reply_wire::<String>(out, format!("{} totalled {}", label, total));
}

pub fn report_line(mut counter: usize, mut label: String, mut out: crate::scheduler::SalvoReply) {
    crate::scheduler::salvo_send_wire(counter, crate::__Msg_Counter_::Total(({ let __c0_ = label; let __c1_ = out; crate::scheduler::salvo_mint_task(crate::scheduler::salvo_current_pool(), std::boxed::Box::new(move |__v_| crate::formatted(__c0_, __c1_, *__v_.downcast::<i32>().expect("the awaited answer"))), (|__b_: &[u8]| crate::wire::salvo_decode::<i32>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))) })), crate::__PROTO_Counter_);
}

pub fn main() {
    crate::scheduler::salvo_set_protocols(vec![("Counter".to_string(), crate::__PROTO_Counter_.to_string()), ("Desk".to_string(), crate::__PROTO_Desk_.to_string()), ("Faults".to_string(), crate::std_core_actor::__PROTO_Faults_.to_string()), ("Fragile".to_string(), crate::__PROTO_Fragile_.to_string()), ("Ledger".to_string(), crate::__PROTO_Ledger_.to_string())]);
    let mut __use__1_: crate::std_core_console::__Platform_StdConsole_ = crate::std_core_console::__Platform_StdConsole_::new();
    let __handle__2_ = crate::std_core_console::Console::shared(__use__1_);
    let mut workers: usize = crate::std_core_actor::pool(2i32);
    let mut counter: usize = ({ let __h_ = crate::Counting::new(); let __cap_ = __h_.__mailbox_capacity_; let __a_ = crate::scheduler::salvo_spawn(workers, __cap_ as usize, std::boxed::Box::new(crate::__Actor_Counting_::new(__h_)), crate::__DECODE_Counting_); __a_ });
    crate::scheduler::salvo_send_wire(counter, crate::__Msg_Counter_::Bump(2i32), crate::__PROTO_Counter_);
    crate::scheduler::salvo_send_wire(counter, crate::__Msg_Counter_::Bump(3i32), crate::__PROTO_Counter_);
    let mut sum: i32 = {
        let (mut out, __wid_) = crate::scheduler::salvo_waiter();
        crate::scheduler::salvo_waiter_decoder(__wid_, (|__b_: &[u8]| crate::wire::salvo_decode::<i32>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg)));
        crate::scheduler::salvo_send_wire(counter, crate::__Msg_Counter_::Total(out), crate::__PROTO_Counter_);
        *crate::scheduler::salvo_wait(__wid_).downcast::<i32>().expect("the awaited answer")
    };
    crate::std_core_console::println__Str_(&__handle__2_, &format!("1. counter total is {}", sum));
    let mut ledger: usize = ({ let __h_ = crate::Bookkeeping::new(crate::Counter::shared(crate::__Stub_Counter_::new(counter))); let __cap_ = __h_.__mailbox_capacity_; let __a_ = crate::scheduler::salvo_spawn(workers, __cap_ as usize, std::boxed::Box::new(crate::__Actor_Bookkeeping_::new(__h_)), crate::__DECODE_Bookkeeping_); __a_ });
    let mut line: String = {
        let (mut out, __wid_) = crate::scheduler::salvo_waiter();
        crate::scheduler::salvo_waiter_decoder(__wid_, (|__b_: &[u8]| crate::wire::salvo_decode::<String>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg)));
        crate::scheduler::salvo_send_wire(ledger, crate::__Msg_Ledger_::Report(String::from("counter"), out), crate::__PROTO_Ledger_);
        *crate::scheduler::salvo_wait(__wid_).downcast::<String>().expect("the awaited answer")
    };
    crate::std_core_console::println__Str_(&__handle__2_, &format!("3. ledger says {}", line));
    let mut desk: usize = ({ let __h_ = crate::Desking::new(8i32); let __cap_ = __h_.__mailbox_capacity_; let __a_ = crate::scheduler::salvo_spawn(workers, __cap_ as usize, std::boxed::Box::new(crate::__Actor_Desking_::new(__h_)), crate::__DECODE_Desking_); __a_ });
    let mut first: String = {
        let (mut a, __wid_) = crate::scheduler::salvo_waiter();
        crate::scheduler::salvo_waiter_decoder(__wid_, (|__b_: &[u8]| crate::wire::salvo_decode::<String>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg)));
        crate::scheduler::salvo_send_wire(desk, crate::__Msg_Desk_::Ticket(a), crate::__PROTO_Desk_);
        let mut second: String = {
            let (mut b, __wid_) = crate::scheduler::salvo_waiter();
            crate::scheduler::salvo_waiter_decoder(__wid_, (|__b_: &[u8]| crate::wire::salvo_decode::<String>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg)));
            crate::scheduler::salvo_send_wire(desk, crate::__Msg_Desk_::Ticket(b), crate::__PROTO_Desk_);
            crate::scheduler::salvo_send_wire(desk, crate::__Msg_Desk_::Serve(String::from("ada")), crate::__PROTO_Desk_);
            crate::scheduler::salvo_send_wire(desk, crate::__Msg_Desk_::CloseUp(String::from("end of day")), crate::__PROTO_Desk_);
            *crate::scheduler::salvo_wait(__wid_).downcast::<String>().expect("the awaited answer")
        };
        crate::std_core_console::println__Str_(&__handle__2_, &format!("4. second waiter got: {}", second));
        *crate::scheduler::salvo_wait(__wid_).downcast::<String>().expect("the awaited answer")
    };
    crate::std_core_console::println__Str_(&__handle__2_, &format!("4. first waiter got: {}", first));
    let mut fragile: usize = ({ let __h_ = crate::Breaking::new(); let __cap_ = __h_.__mailbox_capacity_; let __a_ = crate::scheduler::salvo_spawn(workers, __cap_ as usize, std::boxed::Box::new(crate::__Actor_Breaking_::new(__h_)), crate::__DECODE_Breaking_); __a_ });
    let mut exit: crate::std_core_actor::Exit = {
        let (mut gone, __wid_) = crate::scheduler::salvo_waiter();
        crate::scheduler::salvo_waiter_decoder(__wid_, (|__b_: &[u8]| crate::wire::salvo_decode::<crate::std_core_actor::Exit>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg)));
        crate::std_core_actor::watch(fragile, gone);
        crate::scheduler::salvo_send_wire(fragile, crate::__Msg_Fragile_::Crash, crate::__PROTO_Fragile_);
        *crate::scheduler::salvo_wait(__wid_).downcast::<crate::std_core_actor::Exit>().expect("the awaited answer")
    };
    crate::std_core_console::println__Str_(&__handle__2_, &format!("5. it died with a reason: {}", (crate::std_core_string::size_platform_(&exit.reason) > 0i32)));
    crate::scheduler::salvo_send_wire(fragile, crate::__Msg_Fragile_::Crash, crate::__PROTO_Fragile_);
    let mut __use__3_: crate::Counting = crate::Counting::new();
    let __handle__4_ = crate::Counter::locked(__use__3_);
    __handle__4_.bump(4i32);
    __handle__4_.bump(5i32);
    let mut inline: i32 = {
        let (mut out, __wid_) = crate::scheduler::salvo_waiter();
        crate::scheduler::salvo_waiter_decoder(__wid_, (|__b_: &[u8]| crate::wire::salvo_decode::<i32>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg)));
        __handle__4_.total(out);
        *crate::scheduler::salvo_wait(__wid_).downcast::<i32>().expect("the awaited answer")
    };
    crate::std_core_console::println__Str_(&__handle__2_, &format!("6. inline total is {}", inline));
    let mut solo: usize = crate::std_core_actor::pool(1i32);
    let mut mine: usize = ({ let __h_ = crate::Counting::new(); let __cap_ = __h_.__mailbox_capacity_; let __a_ = crate::scheduler::salvo_spawn(solo, __cap_ as usize, std::boxed::Box::new(crate::__Actor_Counting_::new(__h_)), crate::__DECODE_Counting_); __a_ });
    crate::scheduler::salvo_send_wire(mine, crate::__Msg_Counter_::Bump(6i32), crate::__PROTO_Counter_);
    let mut local: i32 = {
        let (mut out, __wid_) = crate::scheduler::salvo_waiter();
        crate::scheduler::salvo_waiter_decoder(__wid_, (|__b_: &[u8]| crate::wire::salvo_decode::<i32>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg)));
        crate::scheduler::salvo_send_wire(mine, crate::__Msg_Counter_::Total(out), crate::__PROTO_Counter_);
        *crate::scheduler::salvo_wait(__wid_).downcast::<i32>().expect("the awaited answer")
    };
    crate::std_core_console::println__Str_(&__handle__2_, &format!("7. the solo pool's own actor totalled {}", local));
    let mut line8: String = {
        let (mut out, __wid_) = crate::scheduler::salvo_waiter();
        crate::scheduler::salvo_waiter_decoder(__wid_, (|__b_: &[u8]| crate::wire::salvo_decode::<String>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg)));
        crate::report_line(mine, String::from("the counter"), out);
        *crate::scheduler::salvo_wait(__wid_).downcast::<String>().expect("the awaited answer")
    };
    crate::std_core_console::println__Str_(&__handle__2_, &format!("8. {}", line8));
    crate::std_core_console::println__Str_(&__handle__2_, &String::from("done"));
}

#[derive(Clone, Debug, PartialEq)]
pub struct CounterBump {
    pub n: i32,
}
crate::lent::lent_by_clone!([] CounterBump);

impl crate::wire::__Wire_ for CounterBump {
    fn __name_() -> String {
        "Counter.Bump§main".to_string()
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

pub struct CounterTotal {
    pub out: crate::scheduler::SalvoReply,
}
crate::lent::lent_by_ref!([] CounterTotal);

impl std::fmt::Debug for CounterTotal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Counter.Total")
            .field("out", &"<opaque>")
            .finish()
    }
}

impl crate::wire::__Wire_ for CounterTotal {
    fn __name_() -> String {
        "Counter.Total§main".to_string()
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

pub struct LedgerReport {
    pub label: String,
    pub out: crate::scheduler::SalvoReply,
}
crate::lent::lent_by_ref!([] LedgerReport);

impl std::fmt::Debug for LedgerReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Ledger.Report")
            .field("label", &self.label)
            .field("out", &"<opaque>")
            .finish()
    }
}

impl crate::wire::__Wire_ for LedgerReport {
    fn __name_() -> String {
        "Ledger.Report§main".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.label, out);
        crate::wire::__Wire_::__enc_(&self.out, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            label: crate::wire::__Wire_::__dec_(r)?,
            out: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub struct LedgerReported {
    pub label: String,
    pub out: crate::scheduler::SalvoReply,
    pub total: i32,
}
crate::lent::lent_by_ref!([] LedgerReported);

impl std::fmt::Debug for LedgerReported {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Ledger.Reported")
            .field("label", &self.label)
            .field("out", &"<opaque>")
            .field("total", &self.total)
            .finish()
    }
}

impl crate::wire::__Wire_ for LedgerReported {
    fn __name_() -> String {
        "Ledger.Reported§main".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.label, out);
        crate::wire::__Wire_::__enc_(&self.out, out);
        crate::wire::__Wire_::__enc_(&self.total, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            label: crate::wire::__Wire_::__dec_(r)?,
            out: crate::wire::__Wire_::__dec_(r)?,
            total: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub struct DeskTicket {
    pub out: crate::scheduler::SalvoReply,
}
crate::lent::lent_by_ref!([] DeskTicket);

impl std::fmt::Debug for DeskTicket {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Desk.Ticket")
            .field("out", &"<opaque>")
            .finish()
    }
}

impl crate::wire::__Wire_ for DeskTicket {
    fn __name_() -> String {
        "Desk.Ticket§main".to_string()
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
pub struct DeskServe {
    pub name: String,
}
crate::lent::lent_by_clone!([] DeskServe);

impl crate::wire::__Wire_ for DeskServe {
    fn __name_() -> String {
        "Desk.Serve§main".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.name, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            name: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeskCloseUp {
    pub reason: String,
}
crate::lent::lent_by_clone!([] DeskCloseUp);

impl crate::wire::__Wire_ for DeskCloseUp {
    fn __name_() -> String {
        "Desk.CloseUp§main".to_string()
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

#[derive(Clone, Debug, PartialEq)]
pub struct FragileCrash {
}
crate::lent::lent_by_clone!([] FragileCrash);

impl crate::wire::__Wire_ for FragileCrash {
    fn __name_() -> String {
        "Fragile.Crash§main".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
        })
    }
}

pub enum __Msg_Counter_ {
    Bump(i32),
    Total(crate::scheduler::SalvoReply),
}
crate::lent::lent_by_ref!([] __Msg_Counter_);

impl crate::wire::__Wire_ for __Msg_Counter_ {
    fn __name_() -> String {
        "__Msg_Counter_".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            __Msg_Counter_::Bump(__p0_) => {
                crate::wire::__enc_name_("bump", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
            }
            __Msg_Counter_::Total(__p0_) => {
                crate::wire::__enc_name_("total", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
            }
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "bump" => Some(__Msg_Counter_::Bump(crate::wire::__Wire_::__dec_(r)?)),
            "total" => Some(__Msg_Counter_::Total(crate::wire::__Wire_::__dec_(r)?)),
            _ => None,
        }
    }
}

/// [actor-protocol-hash] The canonical hash of `Counter`.
pub const __PROTO_Counter_: &str = "f39d50f9ee8f9923";

pub enum __Msg_Ledger_ {
    Report(String, crate::scheduler::SalvoReply),
    Reported(String, crate::scheduler::SalvoReply, i32),
}
crate::lent::lent_by_ref!([] __Msg_Ledger_);

impl crate::wire::__Wire_ for __Msg_Ledger_ {
    fn __name_() -> String {
        "__Msg_Ledger_".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            __Msg_Ledger_::Report(__p0_, __p1_) => {
                crate::wire::__enc_name_("report", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
                crate::wire::__Wire_::__enc_(__p1_, out);
            }
            __Msg_Ledger_::Reported(__p0_, __p1_, __p2_) => {
                crate::wire::__enc_name_("reported", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
                crate::wire::__Wire_::__enc_(__p1_, out);
                crate::wire::__Wire_::__enc_(__p2_, out);
            }
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "report" => Some(__Msg_Ledger_::Report(crate::wire::__Wire_::__dec_(r)?, crate::wire::__Wire_::__dec_(r)?)),
            "reported" => Some(__Msg_Ledger_::Reported(crate::wire::__Wire_::__dec_(r)?, crate::wire::__Wire_::__dec_(r)?, crate::wire::__Wire_::__dec_(r)?)),
            _ => None,
        }
    }
}

/// [actor-protocol-hash] The canonical hash of `Ledger`.
pub const __PROTO_Ledger_: &str = "4a99401c8b66babf";

pub enum __Msg_Desk_ {
    Ticket(crate::scheduler::SalvoReply),
    Serve(String),
    CloseUp(String),
}
crate::lent::lent_by_ref!([] __Msg_Desk_);

impl crate::wire::__Wire_ for __Msg_Desk_ {
    fn __name_() -> String {
        "__Msg_Desk_".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            __Msg_Desk_::Ticket(__p0_) => {
                crate::wire::__enc_name_("ticket", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
            }
            __Msg_Desk_::Serve(__p0_) => {
                crate::wire::__enc_name_("serve", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
            }
            __Msg_Desk_::CloseUp(__p0_) => {
                crate::wire::__enc_name_("close_up", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
            }
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "ticket" => Some(__Msg_Desk_::Ticket(crate::wire::__Wire_::__dec_(r)?)),
            "serve" => Some(__Msg_Desk_::Serve(crate::wire::__Wire_::__dec_(r)?)),
            "close_up" => Some(__Msg_Desk_::CloseUp(crate::wire::__Wire_::__dec_(r)?)),
            _ => None,
        }
    }
}

/// [actor-protocol-hash] The canonical hash of `Desk`.
pub const __PROTO_Desk_: &str = "10d96e788a117a71";

pub enum __Msg_Fragile_ {
    Crash,
}
crate::lent::lent_by_ref!([] __Msg_Fragile_);

impl crate::wire::__Wire_ for __Msg_Fragile_ {
    fn __name_() -> String {
        "__Msg_Fragile_".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            __Msg_Fragile_::Crash => crate::wire::__enc_name_("crash", out),
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "crash" => Some(__Msg_Fragile_::Crash),
            _ => None,
        }
    }
}

/// [actor-protocol-hash] The canonical hash of `Fragile`.
pub const __PROTO_Fragile_: &str = "a8c912bc262644a0";

pub enum __Cont_Counting_ {
    Bump,
    Total,
}
crate::lent::lent_by_ref!([] __Cont_Counting_);

pub enum __Cont_Bookkeeping_ {
    Report(String),
    Reported(String, crate::scheduler::SalvoReply),
}
crate::lent::lent_by_ref!([] __Cont_Bookkeeping_);

pub enum __Cont_Desking_ {
    Ticket,
    Serve,
    CloseUp,
}
crate::lent::lent_by_ref!([] __Cont_Desking_);

#[derive(Clone)]
pub struct __Stub_Counter_ {
    addr_: usize,
}
crate::lent::lent_by_clone!([] __Stub_Counter_);

impl __Stub_Counter_ {
    pub fn new(addr_: usize) -> Self {
        Self {
            addr_
        }
    }
}

impl crate::__Stateless_Counter_ for __Stub_Counter_ {
    fn bump(&self, n: i32) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::__Msg_Counter_::Bump(n), crate::__PROTO_Counter_);
    }
    fn total(&self, out: crate::scheduler::SalvoReply) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::__Msg_Counter_::Total(out), crate::__PROTO_Counter_);
    }
}

#[derive(Clone)]
pub struct __Stub_Ledger_ {
    addr_: usize,
}
crate::lent::lent_by_clone!([] __Stub_Ledger_);

impl __Stub_Ledger_ {
    pub fn new(addr_: usize) -> Self {
        Self {
            addr_
        }
    }
}

impl crate::__Stateless_Ledger_ for __Stub_Ledger_ {
    fn report(&self, label: String, out: crate::scheduler::SalvoReply) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::__Msg_Ledger_::Report(label, out), crate::__PROTO_Ledger_);
    }
    fn reported(&self, label: String, out: crate::scheduler::SalvoReply, total: i32) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::__Msg_Ledger_::Reported(label, out, total), crate::__PROTO_Ledger_);
    }
}

#[derive(Clone)]
pub struct __Stub_Desk_ {
    addr_: usize,
}
crate::lent::lent_by_clone!([] __Stub_Desk_);

impl __Stub_Desk_ {
    pub fn new(addr_: usize) -> Self {
        Self {
            addr_
        }
    }
}

impl crate::__Stateless_Desk_ for __Stub_Desk_ {
    fn ticket(&self, out: crate::scheduler::SalvoReply) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::__Msg_Desk_::Ticket(out), crate::__PROTO_Desk_);
    }
    fn serve(&self, name: String) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::__Msg_Desk_::Serve(name), crate::__PROTO_Desk_);
    }
    fn close_up(&self, reason: String) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::__Msg_Desk_::CloseUp(reason), crate::__PROTO_Desk_);
    }
}

#[derive(Clone)]
pub struct __Stub_Fragile_ {
    addr_: usize,
}
crate::lent::lent_by_clone!([] __Stub_Fragile_);

impl __Stub_Fragile_ {
    pub fn new(addr_: usize) -> Self {
        Self {
            addr_
        }
    }
}

impl crate::__Stateless_Fragile_ for __Stub_Fragile_ {
    fn crash(&self) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::__Msg_Fragile_::Crash, crate::__PROTO_Fragile_);
    }
}

pub fn __dispatch_Counting_Counter_(__handler_: &mut crate::Counting, mut __msg_: crate::__Msg_Counter_) {
    if matches!(__msg_, crate::__Msg_Counter_::Bump(..)) {
        let crate::__Msg_Counter_::Bump(n) = __msg_ else { unreachable!() };
        crate::__Stateful_Counter_::bump(&mut *__handler_, n);
    } else {
        let crate::__Msg_Counter_::Total(out) = __msg_ else { unreachable!() };
        crate::__Stateful_Counter_::total(&mut *__handler_, out);
    };
}

pub fn __dispatch_Bookkeeping_Ledger_(__handler_: &mut crate::Bookkeeping, mut __msg_: crate::__Msg_Ledger_) {
    if matches!(__msg_, crate::__Msg_Ledger_::Report(..)) {
        let crate::__Msg_Ledger_::Report(label, out) = __msg_ else { unreachable!() };
        crate::__Stateful_Ledger_::report(&mut *__handler_, label, out);
    } else {
        let crate::__Msg_Ledger_::Reported(label, out, total) = __msg_ else { unreachable!() };
        crate::__Stateful_Ledger_::reported(&mut *__handler_, label, out, total);
    };
}

pub fn __dispatch_Desking_Desk_(__handler_: &mut crate::Desking, mut __msg_: crate::__Msg_Desk_) {
    if matches!(__msg_, crate::__Msg_Desk_::Ticket(..)) {
        let crate::__Msg_Desk_::Ticket(out) = __msg_ else { unreachable!() };
        crate::__Stateful_Desk_::ticket(&mut *__handler_, out);
    } else if matches!(__msg_, crate::__Msg_Desk_::Serve(..)) {
        let crate::__Msg_Desk_::Serve(name) = __msg_ else { unreachable!() };
        crate::__Stateful_Desk_::serve(&mut *__handler_, name);
    } else {
        let crate::__Msg_Desk_::CloseUp(reason) = __msg_ else { unreachable!() };
        crate::__Stateful_Desk_::close_up(&mut *__handler_, reason);
    };
}

pub fn __dispatch_Breaking_Fragile_(__handler_: &mut crate::Breaking, mut __msg_: crate::__Msg_Fragile_) {
    if matches!(__msg_, crate::__Msg_Fragile_::Crash) {
        let crate::__Msg_Fragile_::Crash = __msg_;
        crate::__Stateless_Fragile_::crash(&mut *__handler_);
    };
}
