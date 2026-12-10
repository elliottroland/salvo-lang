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
#[path = "std/core/set.rs"]
pub mod std_core_set;
#[path = "std/core/string.rs"]
pub mod std_core_string;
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
#[path = "platform/std/core/string.rs"]
pub mod platform_std_core_string;
#[path = "platform/std/runtime/routing.rs"]
pub mod platform_std_runtime_routing;
#[path = "platform/std/runtime.rs"]
pub mod platform_std_runtime;
#[path = "platform/std/time.rs"]
pub mod platform_std_time;

use crate::std_time::DefaultClock;
use crate::std_time::DefaultTicker;
use crate::std_time::Duration;
use crate::std_time::Fired;
use crate::std_core_actor::Idle;
use crate::std_time::Instant;
use crate::std_time::Tick;
use crate::std_time::Ticker;
use crate::std_time::Timer;
use crate::std_time::between__Tick_Tick_;
use crate::std_time::cmp__Duration_Duration_;
use crate::std_time::elapsed;
use crate::std_time::epoch_milli;
use crate::std_time::millis;
use crate::std_time::minus__Duration_Duration_;
use crate::std_time::minutes;
use crate::std_time::nanos;
use crate::std_core_actor::on_idle;
use crate::std_time::plus__Duration_Duration_;
use crate::std_time::plus__Instant_Duration_;
use crate::std_core_actor::pool;
use crate::std_core_console::println__Str_;
use crate::std_time::seconds;
use crate::std_time::times;
use crate::std_time::to_epoch_second;
use crate::std_time::to_millis;
use crate::std_time::to_str;


pub fn verdict(started: &crate::std_time::Tick, at: &crate::std_time::Tick, budget: &crate::std_time::Duration) -> String {
    let mut took: crate::std_time::Duration = crate::std_time::between__Tick_Tick_(started, at);
    if (crate::std_time::cmp__Duration_Duration_(&took, budget) > 0i32) {
        return format!("late by {}", crate::std_time::to_str(&crate::std_time::minus__Duration_Duration_(&took, budget)));
    };
    return format!("in time, {} to spare", crate::std_time::to_str(&crate::std_time::minus__Duration_Duration_(budget, &took)));
}

pub fn overdue(ticker_: &crate::std_time::Ticker, started: &crate::std_time::Tick, budget: &crate::std_time::Duration) -> bool {
    return (crate::std_time::cmp__Duration_Duration_(&crate::std_time::elapsed(ticker_, started), budget) > 0i32);
}

pub struct SteppingTicker {
    step: crate::std_time::Duration,
    at: i64,
}
crate::lent::lent_by_ref!([] SteppingTicker);

impl SteppingTicker {
    pub fn new(step: crate::std_time::Duration) -> Self {
        Self {
            step: step.clone(),
            at: 0i64
        }
    }
}

impl crate::std_time::__Stateful_Ticker_ for SteppingTicker {
    fn tick(&mut self) -> crate::std_time::Tick {
        self.at = i64::wrapping_add(self.at, self.step.nanos);
        return crate::std_time::Tick { nanos: self.at };
    }
}

pub trait __Stateless_Session_: Send + Sync {
    fn open(&self, started: crate::std_time::Tick, budget: crate::std_time::Duration, out: crate::scheduler::SalvoReply);
    fn expire(&self, started: crate::std_time::Tick, budget: crate::std_time::Duration, out: crate::scheduler::SalvoReply, f: crate::std_time::Fired);
}

pub trait __Stateful_Session_: Send {
    fn open(&mut self, started: crate::std_time::Tick, budget: crate::std_time::Duration, out: crate::scheduler::SalvoReply);
    fn expire(&mut self, started: crate::std_time::Tick, budget: crate::std_time::Duration, out: crate::scheduler::SalvoReply, f: crate::std_time::Fired);
}

pub struct Session {
    inner: __Inner_Session_,
}

pub enum __Inner_Session_ {
    Shared(std::sync::Arc<dyn __Stateless_Session_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_Session_>>),
}

impl Clone for Session {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_Session_::Shared(h) => __Inner_Session_::Shared(h.clone()),
            __Inner_Session_::Locked(h) => __Inner_Session_::Locked(h.clone()),
        } }
    }
}

impl Session {
    pub fn shared<__H_: __Stateless_Session_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Session_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_Session_>) -> Self {
        Self { inner: __Inner_Session_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_Session_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Session_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_Session_>>) -> Self {
        Self { inner: __Inner_Session_::Locked(inner) }
    }
    pub fn open(&self, started: crate::std_time::Tick, budget: crate::std_time::Duration, out: crate::scheduler::SalvoReply) {
        match &self.inner {
            __Inner_Session_::Shared(h) => h.open(started, budget, out),
            __Inner_Session_::Locked(h) => h.lock().unwrap().open(started, budget, out),
        }
    }
    pub fn expire(&self, started: crate::std_time::Tick, budget: crate::std_time::Duration, out: crate::scheduler::SalvoReply, f: crate::std_time::Fired) {
        match &self.inner {
            __Inner_Session_::Shared(h) => h.expire(started, budget, out, f),
            __Inner_Session_::Locked(h) => h.lock().unwrap().expire(started, budget, out, f),
        }
    }
}
crate::lent::lent_by_clone!([] Session);

pub struct Sessions {
    __dep0_: crate::std_time::Timer,
    pub __mailbox_capacity_: i32,
    __addr_: Option<usize>,
    __parked_: std::collections::HashMap<u64, __Cont_Sessions_>,
}
crate::lent::lent_by_ref!([] Sessions);

impl Sessions {
    pub fn new(__dep0_: crate::std_time::Timer) -> Self {
        Self {
            __dep0_,
            __mailbox_capacity_: 8i32,
            __addr_: None,
            __parked_: std::collections::HashMap::new()
        }
    }
}

impl crate::__Stateful_Session_ for Sessions {
    fn open(&mut self, started: crate::std_time::Tick, budget: crate::std_time::Duration, out: crate::scheduler::SalvoReply) {
        self.__dep0_.after(crate::std_time::plus__Duration_Duration_(&budget, &crate::std_time::seconds(1i64)), { let (__r_, __s_) = crate::scheduler::salvo_mint(self.__addr_.expect("a parking handler runs as an actor")); self.__parked_.insert(__s_, __Cont_Sessions_::Expire(started, budget, out)); __r_ });
    }
    fn expire(&mut self, started: crate::std_time::Tick, budget: crate::std_time::Duration, out: crate::scheduler::SalvoReply, f: crate::std_time::Fired) {
        crate::scheduler::salvo_reply_wire::<String>(out, crate::verdict(&started, &f.at, &budget));
    }
}

pub struct __Actor_Sessions_ {
    handler: Sessions,
}

impl __Actor_Sessions_ {
    pub fn new(handler: Sessions) -> Self {
        Self { handler }
    }
}

impl crate::scheduler::SalvoActor for __Actor_Sessions_ {
    fn handle(&mut self, _ctx: &crate::scheduler::SalvoCtx, msg: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let msg = *msg.downcast::<crate::__Msg_Session_>().expect("message of this protocol");
        crate::__dispatch_Sessions_Session_(&mut self.handler, msg);
    }

    fn resume(&mut self, _ctx: &crate::scheduler::SalvoCtx, slot: u64, value: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let Some(__cont_) = self.handler.__parked_.remove(&slot) else {
            return; // a reply whose continuation is gone: nothing to run
        };
        match __cont_ {
            __Cont_Sessions_::Open(started, budget) => crate::__dispatch_Sessions_Session_(&mut self.handler, crate::__Msg_Session_::Open(started, budget, *value.downcast::<crate::scheduler::SalvoReply>().expect("the awaited answer"))),
            __Cont_Sessions_::Expire(started, budget, out) => crate::__dispatch_Sessions_Session_(&mut self.handler, crate::__Msg_Session_::Expire(started, budget, out, *value.downcast::<crate::std_time::Fired>().expect("the awaited answer"))),
        }
    }

    fn decode_reply(&self, slot: u64, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
        match self.handler.__parked_.get(&slot)? {
            __Cont_Sessions_::Open{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<crate::scheduler::SalvoReply>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
            __Cont_Sessions_::Expire{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<crate::std_time::Fired>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
        }
    }
}

pub const __DECODE_Sessions_: Option<crate::scheduler::MsgDecoder> = Some(__decode_msg_Sessions_);
fn __decode_msg_Sessions_(proto: &str, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
    if proto == crate::__PROTO_Session_ {
        return crate::wire::salvo_decode::<crate::__Msg_Session_>(payload).map(|__m_| std::boxed::Box::new(__m_) as crate::scheduler::SalvoMsg);
    }
    None
}

#[derive(Clone)]
pub struct TestTicker {
    timer: usize,
}
crate::lent::lent_by_clone!([] TestTicker);

impl TestTicker {
    pub fn new(timer: usize) -> Self {
        Self {
            timer
        }
    }
}

impl crate::std_time::__Stateless_Ticker_ for TestTicker {
    fn tick(&self) -> crate::std_time::Tick {
        let mut fired: crate::std_time::Fired = {
            let (mut answer, __wid_) = crate::scheduler::salvo_waiter();
            crate::scheduler::salvo_waiter_decoder(__wid_, (|__b_: &[u8]| crate::wire::salvo_decode::<crate::std_time::Fired>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg)));
            crate::scheduler::salvo_send_wire(self.timer, crate::std_time::__Msg_Timer_::After(crate::std_time::nanos(0i64), answer), crate::std_time::__PROTO_Timer_);
            *crate::scheduler::salvo_wait(__wid_).downcast::<crate::std_time::Fired>().expect("the awaited answer")
        };
        return fired.at.clone();
    }
}

pub trait __Stateless_Sleeper_: Send + Sync {
    fn nap(&self, wait: crate::std_time::Duration, out: crate::scheduler::SalvoReply);
    fn woke(&self, started: crate::std_time::Tick, out: crate::scheduler::SalvoReply, f: crate::std_time::Fired);
}

pub trait __Stateful_Sleeper_: Send {
    fn nap(&mut self, wait: crate::std_time::Duration, out: crate::scheduler::SalvoReply);
    fn woke(&mut self, started: crate::std_time::Tick, out: crate::scheduler::SalvoReply, f: crate::std_time::Fired);
}

pub struct Sleeper {
    inner: __Inner_Sleeper_,
}

pub enum __Inner_Sleeper_ {
    Shared(std::sync::Arc<dyn __Stateless_Sleeper_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_Sleeper_>>),
}

impl Clone for Sleeper {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_Sleeper_::Shared(h) => __Inner_Sleeper_::Shared(h.clone()),
            __Inner_Sleeper_::Locked(h) => __Inner_Sleeper_::Locked(h.clone()),
        } }
    }
}

impl Sleeper {
    pub fn shared<__H_: __Stateless_Sleeper_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Sleeper_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_Sleeper_>) -> Self {
        Self { inner: __Inner_Sleeper_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_Sleeper_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Sleeper_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_Sleeper_>>) -> Self {
        Self { inner: __Inner_Sleeper_::Locked(inner) }
    }
    pub fn nap(&self, wait: crate::std_time::Duration, out: crate::scheduler::SalvoReply) {
        match &self.inner {
            __Inner_Sleeper_::Shared(h) => h.nap(wait, out),
            __Inner_Sleeper_::Locked(h) => h.lock().unwrap().nap(wait, out),
        }
    }
    pub fn woke(&self, started: crate::std_time::Tick, out: crate::scheduler::SalvoReply, f: crate::std_time::Fired) {
        match &self.inner {
            __Inner_Sleeper_::Shared(h) => h.woke(started, out, f),
            __Inner_Sleeper_::Locked(h) => h.lock().unwrap().woke(started, out, f),
        }
    }
}
crate::lent::lent_by_clone!([] Sleeper);

pub struct Napping {
    __dep0_: crate::std_time::Timer,
    __dep1_: crate::std_time::Ticker,
    pub __mailbox_capacity_: i32,
    __addr_: Option<usize>,
    __parked_: std::collections::HashMap<u64, __Cont_Napping_>,
}
crate::lent::lent_by_ref!([] Napping);

impl Napping {
    pub fn new(__dep0_: crate::std_time::Timer, __dep1_: crate::std_time::Ticker) -> Self {
        Self {
            __dep0_,
            __dep1_,
            __mailbox_capacity_: 8i32,
            __addr_: None,
            __parked_: std::collections::HashMap::new()
        }
    }
}

impl crate::__Stateful_Sleeper_ for Napping {
    fn nap(&mut self, wait: crate::std_time::Duration, out: crate::scheduler::SalvoReply) {
        self.__dep0_.after(wait, { let (__r_, __s_) = crate::scheduler::salvo_mint(self.__addr_.expect("a parking handler runs as an actor")); self.__parked_.insert(__s_, __Cont_Napping_::Woke(self.__dep1_.tick(), out)); __r_ });
    }
    fn woke(&mut self, started: crate::std_time::Tick, out: crate::scheduler::SalvoReply, f: crate::std_time::Fired) {
        crate::scheduler::salvo_reply_wire::<String>(out, format!("napped {}", crate::std_time::to_str(&crate::std_time::elapsed(&self.__dep1_, &started))));
    }
}

pub struct __Actor_Napping_ {
    handler: Napping,
}

impl __Actor_Napping_ {
    pub fn new(handler: Napping) -> Self {
        Self { handler }
    }
}

impl crate::scheduler::SalvoActor for __Actor_Napping_ {
    fn handle(&mut self, _ctx: &crate::scheduler::SalvoCtx, msg: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let msg = *msg.downcast::<crate::__Msg_Sleeper_>().expect("message of this protocol");
        crate::__dispatch_Napping_Sleeper_(&mut self.handler, msg);
    }

    fn resume(&mut self, _ctx: &crate::scheduler::SalvoCtx, slot: u64, value: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let Some(__cont_) = self.handler.__parked_.remove(&slot) else {
            return; // a reply whose continuation is gone: nothing to run
        };
        match __cont_ {
            __Cont_Napping_::Nap(wait) => crate::__dispatch_Napping_Sleeper_(&mut self.handler, crate::__Msg_Sleeper_::Nap(wait, *value.downcast::<crate::scheduler::SalvoReply>().expect("the awaited answer"))),
            __Cont_Napping_::Woke(started, out) => crate::__dispatch_Napping_Sleeper_(&mut self.handler, crate::__Msg_Sleeper_::Woke(started, out, *value.downcast::<crate::std_time::Fired>().expect("the awaited answer"))),
        }
    }

    fn decode_reply(&self, slot: u64, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
        match self.handler.__parked_.get(&slot)? {
            __Cont_Napping_::Nap{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<crate::scheduler::SalvoReply>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
            __Cont_Napping_::Woke{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<crate::std_time::Fired>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
        }
    }
}

pub const __DECODE_Napping_: Option<crate::scheduler::MsgDecoder> = Some(__decode_msg_Napping_);
fn __decode_msg_Napping_(proto: &str, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
    if proto == crate::__PROTO_Sleeper_ {
        return crate::wire::salvo_decode::<crate::__Msg_Sleeper_>(payload).map(|__m_| std::boxed::Box::new(__m_) as crate::scheduler::SalvoMsg);
    }
    None
}

pub fn main() {
    crate::scheduler::salvo_set_protocols(vec![("Faults".to_string(), crate::std_core_actor::__PROTO_Faults_.to_string()), ("Session".to_string(), crate::__PROTO_Session_.to_string()), ("Sleeper".to_string(), crate::__PROTO_Sleeper_.to_string()), ("Timer".to_string(), crate::std_time::__PROTO_Timer_.to_string()), ("TimerCtl".to_string(), crate::std_time::__PROTO_TimerCtl_.to_string()), ("Wheel".to_string(), crate::std_runtime_timers::__PROTO_Wheel_.to_string())]);
    let mut __use__1_: crate::std_core_console::__Platform_StdConsole_ = crate::std_core_console::__Platform_StdConsole_::new();
    let __handle__2_ = crate::std_core_console::Console::shared(__use__1_);
    let mut budget: crate::std_time::Duration = crate::std_time::millis(1500i64);
    crate::std_core_console::println__Str_(&__handle__2_, &format!("budget {}, doubled {}, in millis {}", crate::std_time::to_str(&budget), crate::std_time::to_str(&crate::std_time::times(&budget, 2i64)), crate::std_time::to_millis(&budget)));
    let mut stamp: crate::std_time::Instant = crate::std_time::epoch_milli(1700000000000i64);
    crate::std_core_console::println__Str_(&__handle__2_, &format!("stamp {}s, a minute later {}s", crate::std_time::to_epoch_second(&stamp), crate::std_time::to_epoch_second(&crate::std_time::plus__Instant_Duration_(&stamp, &crate::std_time::minutes(1i64)))));
    let mut __use__3_: crate::std_time::DefaultClock = crate::std_time::DefaultClock::new();
    let __handle__4_ = crate::std_time::Clock::locked(__use__3_);
    let mut __use__5_: crate::std_time::DefaultTicker = crate::std_time::DefaultTicker::new();
    let __handle__6_ = crate::std_time::Ticker::shared(__use__5_);
    crate::std_core_console::println__Str_(&__handle__2_, &format!("wall clock is set: {}", (crate::std_time::to_epoch_second(&__handle__4_.now()) > 1600000000i64)));
    let mut __use__7_: crate::SteppingTicker = crate::SteppingTicker::new(crate::std_time::millis(500i64));
    let __handle__8_ = crate::std_time::Ticker::locked(__use__7_);
    let mut started: crate::std_time::Tick = __handle__8_.tick();
    crate::std_core_console::println__Str_(&__handle__2_, &format!("overdue after one more read: {}", crate::overdue(&__handle__8_, &started, &budget)));
    crate::std_core_console::println__Str_(&__handle__2_, &format!("overdue after three: {} {} {}", crate::overdue(&__handle__8_, &started, &budget), crate::overdue(&__handle__8_, &started, &budget), crate::overdue(&__handle__8_, &started, &budget)));
    crate::std_core_console::println__Str_(&__handle__2_, &crate::verdict(&crate::std_time::Tick { nanos: 0i64 }, &crate::std_time::Tick { nanos: 1000000000i64 }, &budget));
    crate::std_core_console::println__Str_(&__handle__2_, &crate::verdict(&crate::std_time::Tick { nanos: 0i64 }, &crate::std_time::Tick { nanos: 2000000000i64 }, &budget));
    let mut p: usize = crate::std_core_actor::pool(1i32);
    let mut __destructured__9_: (usize, usize) = ({ let __h_ = crate::std_time::ManualTime::new(); let __cap_ = __h_.__mailbox_capacity_; let __a_ = crate::scheduler::salvo_spawn(p, __cap_ as usize, std::boxed::Box::new(crate::std_time::__Actor_ManualTime_::new(__h_)), crate::std_time::__DECODE_ManualTime_); (__a_, __a_) });
    let mut timer: usize = __destructured__9_.0;
    let mut ctl: usize = __destructured__9_.1;
    let mut sessions: usize = ({ let __h_ = crate::Sessions::new(crate::std_time::Timer::shared(crate::std_time::__Stub_Timer_::new(timer))); let __cap_ = __h_.__mailbox_capacity_; let __a_ = crate::scheduler::salvo_spawn(p, __cap_ as usize, std::boxed::Box::new(crate::__Actor_Sessions_::new(__h_)), crate::__DECODE_Sessions_); __a_ });
    let mut outcome: String = {
        let (mut answer, __wid_) = crate::scheduler::salvo_waiter();
        crate::scheduler::salvo_waiter_decoder(__wid_, (|__b_: &[u8]| crate::wire::salvo_decode::<String>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg)));
        crate::scheduler::salvo_send_wire(sessions, crate::__Msg_Session_::Open(crate::std_time::Tick { nanos: 0i64 }, budget, answer), crate::__PROTO_Session_);
        {
            let (mut settled, __wid_) = crate::scheduler::salvo_waiter();
            crate::scheduler::salvo_waiter_decoder(__wid_, (|__b_: &[u8]| crate::wire::salvo_decode::<crate::std_core_actor::Idle>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg)));
            crate::std_core_actor::on_idle(p, settled);
            *crate::scheduler::salvo_wait(__wid_).downcast::<crate::std_core_actor::Idle>().expect("the awaited answer")
        };
        crate::scheduler::salvo_send_wire(ctl, crate::std_time::__Msg_TimerCtl_::Advance(crate::std_time::millis(2500i64)), crate::std_time::__PROTO_TimerCtl_);
        *crate::scheduler::salvo_wait(__wid_).downcast::<String>().expect("the awaited answer")
    };
    crate::std_core_console::println__Str_(&__handle__2_, &format!("session: {}", outcome));
    let mut sleeper: usize = ({ let __h_ = crate::Napping::new(crate::std_time::Timer::shared(crate::std_time::__Stub_Timer_::new(timer)), crate::std_time::Ticker::shared(crate::TestTicker::new(timer))); let __cap_ = __h_.__mailbox_capacity_; let __a_ = crate::scheduler::salvo_spawn(crate::scheduler::salvo_thread(), __cap_ as usize, std::boxed::Box::new(crate::__Actor_Napping_::new(__h_)), crate::__DECODE_Napping_); __a_ });
    let mut napped: String = {
        let (mut answer, __wid_) = crate::scheduler::salvo_waiter();
        crate::scheduler::salvo_waiter_decoder(__wid_, (|__b_: &[u8]| crate::wire::salvo_decode::<String>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg)));
        crate::scheduler::salvo_send_wire(sleeper, crate::__Msg_Sleeper_::Nap(crate::std_time::seconds(2i64), answer), crate::__PROTO_Sleeper_);
        {
            let (mut settled, __wid_) = crate::scheduler::salvo_waiter();
            crate::scheduler::salvo_waiter_decoder(__wid_, (|__b_: &[u8]| crate::wire::salvo_decode::<crate::std_core_actor::Idle>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg)));
            crate::std_core_actor::on_idle(p, settled);
            *crate::scheduler::salvo_wait(__wid_).downcast::<crate::std_core_actor::Idle>().expect("the awaited answer")
        };
        crate::scheduler::salvo_send_wire(ctl, crate::std_time::__Msg_TimerCtl_::Advance(crate::std_time::seconds(2i64)), crate::std_time::__PROTO_TimerCtl_);
        *crate::scheduler::salvo_wait(__wid_).downcast::<String>().expect("the awaited answer")
    };
    crate::std_core_console::println__Str_(&__handle__2_, &napped);
}

pub struct SessionOpen {
    pub started: crate::std_time::Tick,
    pub budget: crate::std_time::Duration,
    pub out: crate::scheduler::SalvoReply,
}
crate::lent::lent_by_ref!([] SessionOpen);

impl std::fmt::Debug for SessionOpen {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Session.Open")
            .field("started", &self.started)
            .field("budget", &self.budget)
            .field("out", &"<opaque>")
            .finish()
    }
}

impl crate::wire::__Wire_ for SessionOpen {
    fn __name_() -> String {
        "Session.Open§main".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.started, out);
        crate::wire::__Wire_::__enc_(&self.budget, out);
        crate::wire::__Wire_::__enc_(&self.out, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            started: crate::wire::__Wire_::__dec_(r)?,
            budget: crate::wire::__Wire_::__dec_(r)?,
            out: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub struct SessionExpire {
    pub started: crate::std_time::Tick,
    pub budget: crate::std_time::Duration,
    pub out: crate::scheduler::SalvoReply,
    pub f: crate::std_time::Fired,
}
crate::lent::lent_by_ref!([] SessionExpire);

impl std::fmt::Debug for SessionExpire {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Session.Expire")
            .field("started", &self.started)
            .field("budget", &self.budget)
            .field("out", &"<opaque>")
            .field("f", &self.f)
            .finish()
    }
}

impl crate::wire::__Wire_ for SessionExpire {
    fn __name_() -> String {
        "Session.Expire§main".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.started, out);
        crate::wire::__Wire_::__enc_(&self.budget, out);
        crate::wire::__Wire_::__enc_(&self.out, out);
        crate::wire::__Wire_::__enc_(&self.f, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            started: crate::wire::__Wire_::__dec_(r)?,
            budget: crate::wire::__Wire_::__dec_(r)?,
            out: crate::wire::__Wire_::__dec_(r)?,
            f: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub struct SleeperNap {
    pub wait: crate::std_time::Duration,
    pub out: crate::scheduler::SalvoReply,
}
crate::lent::lent_by_ref!([] SleeperNap);

impl std::fmt::Debug for SleeperNap {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Sleeper.Nap")
            .field("wait", &self.wait)
            .field("out", &"<opaque>")
            .finish()
    }
}

impl crate::wire::__Wire_ for SleeperNap {
    fn __name_() -> String {
        "Sleeper.Nap§main".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.wait, out);
        crate::wire::__Wire_::__enc_(&self.out, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            wait: crate::wire::__Wire_::__dec_(r)?,
            out: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub struct SleeperWoke {
    pub started: crate::std_time::Tick,
    pub out: crate::scheduler::SalvoReply,
    pub f: crate::std_time::Fired,
}
crate::lent::lent_by_ref!([] SleeperWoke);

impl std::fmt::Debug for SleeperWoke {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Sleeper.Woke")
            .field("started", &self.started)
            .field("out", &"<opaque>")
            .field("f", &self.f)
            .finish()
    }
}

impl crate::wire::__Wire_ for SleeperWoke {
    fn __name_() -> String {
        "Sleeper.Woke§main".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.started, out);
        crate::wire::__Wire_::__enc_(&self.out, out);
        crate::wire::__Wire_::__enc_(&self.f, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            started: crate::wire::__Wire_::__dec_(r)?,
            out: crate::wire::__Wire_::__dec_(r)?,
            f: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub enum __Msg_Session_ {
    Open(crate::std_time::Tick, crate::std_time::Duration, crate::scheduler::SalvoReply),
    Expire(crate::std_time::Tick, crate::std_time::Duration, crate::scheduler::SalvoReply, crate::std_time::Fired),
}
crate::lent::lent_by_ref!([] __Msg_Session_);

impl crate::wire::__Wire_ for __Msg_Session_ {
    fn __name_() -> String {
        "__Msg_Session_".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            __Msg_Session_::Open(__p0_, __p1_, __p2_) => {
                crate::wire::__enc_name_("open", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
                crate::wire::__Wire_::__enc_(__p1_, out);
                crate::wire::__Wire_::__enc_(__p2_, out);
            }
            __Msg_Session_::Expire(__p0_, __p1_, __p2_, __p3_) => {
                crate::wire::__enc_name_("expire", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
                crate::wire::__Wire_::__enc_(__p1_, out);
                crate::wire::__Wire_::__enc_(__p2_, out);
                crate::wire::__Wire_::__enc_(__p3_, out);
            }
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "open" => Some(__Msg_Session_::Open(crate::wire::__Wire_::__dec_(r)?, crate::wire::__Wire_::__dec_(r)?, crate::wire::__Wire_::__dec_(r)?)),
            "expire" => Some(__Msg_Session_::Expire(crate::wire::__Wire_::__dec_(r)?, crate::wire::__Wire_::__dec_(r)?, crate::wire::__Wire_::__dec_(r)?, crate::wire::__Wire_::__dec_(r)?)),
            _ => None,
        }
    }
}

/// [actor-protocol-hash] The canonical hash of `Session`.
pub const __PROTO_Session_: &str = "45befca3b90d963c";

pub enum __Msg_Sleeper_ {
    Nap(crate::std_time::Duration, crate::scheduler::SalvoReply),
    Woke(crate::std_time::Tick, crate::scheduler::SalvoReply, crate::std_time::Fired),
}
crate::lent::lent_by_ref!([] __Msg_Sleeper_);

impl crate::wire::__Wire_ for __Msg_Sleeper_ {
    fn __name_() -> String {
        "__Msg_Sleeper_".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            __Msg_Sleeper_::Nap(__p0_, __p1_) => {
                crate::wire::__enc_name_("nap", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
                crate::wire::__Wire_::__enc_(__p1_, out);
            }
            __Msg_Sleeper_::Woke(__p0_, __p1_, __p2_) => {
                crate::wire::__enc_name_("woke", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
                crate::wire::__Wire_::__enc_(__p1_, out);
                crate::wire::__Wire_::__enc_(__p2_, out);
            }
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "nap" => Some(__Msg_Sleeper_::Nap(crate::wire::__Wire_::__dec_(r)?, crate::wire::__Wire_::__dec_(r)?)),
            "woke" => Some(__Msg_Sleeper_::Woke(crate::wire::__Wire_::__dec_(r)?, crate::wire::__Wire_::__dec_(r)?, crate::wire::__Wire_::__dec_(r)?)),
            _ => None,
        }
    }
}

/// [actor-protocol-hash] The canonical hash of `Sleeper`.
pub const __PROTO_Sleeper_: &str = "2385b53950dcbd9c";

pub enum __Cont_Sessions_ {
    Open(crate::std_time::Tick, crate::std_time::Duration),
    Expire(crate::std_time::Tick, crate::std_time::Duration, crate::scheduler::SalvoReply),
}
crate::lent::lent_by_ref!([] __Cont_Sessions_);

pub enum __Cont_Napping_ {
    Nap(crate::std_time::Duration),
    Woke(crate::std_time::Tick, crate::scheduler::SalvoReply),
}
crate::lent::lent_by_ref!([] __Cont_Napping_);

#[derive(Clone)]
pub struct __Stub_Session_ {
    addr_: usize,
}
crate::lent::lent_by_clone!([] __Stub_Session_);

impl __Stub_Session_ {
    pub fn new(addr_: usize) -> Self {
        Self {
            addr_
        }
    }
}

impl crate::__Stateless_Session_ for __Stub_Session_ {
    fn open(&self, started: crate::std_time::Tick, budget: crate::std_time::Duration, out: crate::scheduler::SalvoReply) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::__Msg_Session_::Open(started, budget, out), crate::__PROTO_Session_);
    }
    fn expire(&self, started: crate::std_time::Tick, budget: crate::std_time::Duration, out: crate::scheduler::SalvoReply, f: crate::std_time::Fired) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::__Msg_Session_::Expire(started, budget, out, f), crate::__PROTO_Session_);
    }
}

#[derive(Clone)]
pub struct __Stub_Sleeper_ {
    addr_: usize,
}
crate::lent::lent_by_clone!([] __Stub_Sleeper_);

impl __Stub_Sleeper_ {
    pub fn new(addr_: usize) -> Self {
        Self {
            addr_
        }
    }
}

impl crate::__Stateless_Sleeper_ for __Stub_Sleeper_ {
    fn nap(&self, wait: crate::std_time::Duration, out: crate::scheduler::SalvoReply) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::__Msg_Sleeper_::Nap(wait, out), crate::__PROTO_Sleeper_);
    }
    fn woke(&self, started: crate::std_time::Tick, out: crate::scheduler::SalvoReply, f: crate::std_time::Fired) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::__Msg_Sleeper_::Woke(started, out, f), crate::__PROTO_Sleeper_);
    }
}

pub fn __dispatch_Sessions_Session_(__handler_: &mut crate::Sessions, mut __msg_: crate::__Msg_Session_) {
    if matches!(__msg_, crate::__Msg_Session_::Open(..)) {
        let crate::__Msg_Session_::Open(started, budget, out) = __msg_ else { unreachable!() };
        crate::__Stateful_Session_::open(&mut *__handler_, started, budget, out);
    } else {
        let crate::__Msg_Session_::Expire(started, budget, out, f) = __msg_ else { unreachable!() };
        crate::__Stateful_Session_::expire(&mut *__handler_, started, budget, out, f);
    };
}

pub fn __dispatch_Napping_Sleeper_(__handler_: &mut crate::Napping, mut __msg_: crate::__Msg_Sleeper_) {
    if matches!(__msg_, crate::__Msg_Sleeper_::Nap(..)) {
        let crate::__Msg_Sleeper_::Nap(wait, out) = __msg_ else { unreachable!() };
        crate::__Stateful_Sleeper_::nap(&mut *__handler_, wait, out);
    } else {
        let crate::__Msg_Sleeper_::Woke(started, out, f) = __msg_ else { unreachable!() };
        crate::__Stateful_Sleeper_::woke(&mut *__handler_, started, out, f);
    };
}
