use crate::std_core_list::add_platform_;
use crate::std_runtime_timers::after_nanos;
use crate::std_core_list::get_platform_;
use crate::std_core_compare::mix_hash;
use crate::std_runtime::now_nanos;
use crate::std_core_list::remove_at_platform_;
use crate::std_core_list::size_platform_;


#[derive(Clone, Debug, PartialEq)]
pub struct Duration {
    pub nanos: i64,
}
crate::lent::lent_by_clone!([] Duration);

impl crate::wire::__Wire_ for Duration {
    fn __name_() -> String {
        "Duration".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.nanos, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            nanos: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Instant {
    pub nanos: i64,
}
crate::lent::lent_by_clone!([] Instant);

impl crate::wire::__Wire_ for Instant {
    fn __name_() -> String {
        "Instant".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.nanos, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            nanos: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tick {
    pub nanos: i64,
}
crate::lent::lent_by_clone!([] Tick);

impl crate::wire::__Wire_ for Tick {
    fn __name_() -> String {
        "Tick".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.nanos, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            nanos: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn nanos(mut n: i64) -> crate::std_time::Duration {
    return crate::std_time::Duration { nanos: n };
}

pub fn micros(mut n: i64) -> crate::std_time::Duration {
    return crate::std_time::Duration { nanos: i64::wrapping_mul(n, 1000i64) };
}

pub fn millis(mut n: i64) -> crate::std_time::Duration {
    return crate::std_time::Duration { nanos: i64::wrapping_mul(n, 1000000i64) };
}

pub fn seconds(mut n: i64) -> crate::std_time::Duration {
    return crate::std_time::Duration { nanos: i64::wrapping_mul(n, 1000000000i64) };
}

pub fn minutes(mut n: i64) -> crate::std_time::Duration {
    return crate::std_time::Duration { nanos: i64::wrapping_mul(n, 60000000000i64) };
}

pub fn hours(mut n: i64) -> crate::std_time::Duration {
    return crate::std_time::Duration { nanos: i64::wrapping_mul(n, 3600000000000i64) };
}

pub fn to_nanos(d: &crate::std_time::Duration) -> i64 {
    return d.nanos;
}

pub fn to_micros(d: &crate::std_time::Duration) -> i64 {
    return i64::wrapping_div(d.nanos, 1000i64);
}

pub fn to_millis(d: &crate::std_time::Duration) -> i64 {
    return i64::wrapping_div(d.nanos, 1000000i64);
}

pub fn to_seconds(d: &crate::std_time::Duration) -> i64 {
    return i64::wrapping_div(d.nanos, 1000000000i64);
}

pub fn plus__Duration_Duration_(d1: &crate::std_time::Duration, d2: &crate::std_time::Duration) -> crate::std_time::Duration {
    return crate::std_time::Duration { nanos: i64::wrapping_add(d1.nanos, d2.nanos) };
}

pub fn minus__Duration_Duration_(d1: &crate::std_time::Duration, d2: &crate::std_time::Duration) -> crate::std_time::Duration {
    return crate::std_time::Duration { nanos: i64::wrapping_sub(d1.nanos, d2.nanos) };
}

pub fn times(d: &crate::std_time::Duration, mut n: i64) -> crate::std_time::Duration {
    return crate::std_time::Duration { nanos: i64::wrapping_mul(d.nanos, n) };
}

pub fn abs(mut d: crate::std_time::Duration) -> crate::std_time::Duration {
    if (d.nanos < 0i64) {
        return crate::std_time::Duration { nanos: i64::wrapping_sub(0i64, d.nanos) };
    };
    return d;
}

pub fn to_str(d: &crate::std_time::Duration) -> String {
    if (d.nanos < 0i64) {
        let mut positive: crate::std_time::Duration = crate::std_time::Duration { nanos: i64::wrapping_sub(0i64, d.nanos) };
        return format!("-{}", crate::std_time::to_str(&positive));
    };
    if (d.nanos == 0i64) {
        return String::from("0s");
    };
    if (i64::wrapping_rem(d.nanos, 1000000000i64) == 0i64) {
        return format!("{}s", i64::wrapping_div(d.nanos, 1000000000i64));
    };
    if (i64::wrapping_rem(d.nanos, 1000000i64) == 0i64) {
        return format!("{}ms", i64::wrapping_div(d.nanos, 1000000i64));
    };
    if (i64::wrapping_rem(d.nanos, 1000i64) == 0i64) {
        return format!("{}us", i64::wrapping_div(d.nanos, 1000i64));
    };
    return format!("{}ns", d.nanos);
}

pub fn epoch_nano(mut n: i64) -> crate::std_time::Instant {
    return crate::std_time::Instant { nanos: n };
}

pub fn epoch_milli(mut n: i64) -> crate::std_time::Instant {
    return crate::std_time::Instant { nanos: i64::wrapping_mul(n, 1000000i64) };
}

pub fn epoch_second(mut n: i64) -> crate::std_time::Instant {
    return crate::std_time::Instant { nanos: i64::wrapping_mul(n, 1000000000i64) };
}

pub fn to_epoch_nano(at: &crate::std_time::Instant) -> i64 {
    return at.nanos;
}

pub fn to_epoch_milli(at: &crate::std_time::Instant) -> i64 {
    return i64::wrapping_div(at.nanos, 1000000i64);
}

pub fn to_epoch_second(at: &crate::std_time::Instant) -> i64 {
    return i64::wrapping_div(at.nanos, 1000000000i64);
}

pub fn between__Instant_Instant_(start: &crate::std_time::Instant, end: &crate::std_time::Instant) -> crate::std_time::Duration {
    return crate::std_time::Duration { nanos: i64::wrapping_sub(end.nanos, start.nanos) };
}

pub fn between__Tick_Tick_(start: &crate::std_time::Tick, end: &crate::std_time::Tick) -> crate::std_time::Duration {
    return crate::std_time::Duration { nanos: i64::wrapping_sub(end.nanos, start.nanos) };
}

pub fn plus__Instant_Duration_(at: &crate::std_time::Instant, d: &crate::std_time::Duration) -> crate::std_time::Instant {
    return crate::std_time::Instant { nanos: i64::wrapping_add(at.nanos, d.nanos) };
}

pub fn minus__Instant_Duration_(at: &crate::std_time::Instant, d: &crate::std_time::Duration) -> crate::std_time::Instant {
    return crate::std_time::Instant { nanos: i64::wrapping_sub(at.nanos, d.nanos) };
}

pub fn plus__Tick_Duration_(at: &crate::std_time::Tick, d: &crate::std_time::Duration) -> crate::std_time::Tick {
    return crate::std_time::Tick { nanos: i64::wrapping_add(at.nanos, d.nanos) };
}

pub fn minus__Tick_Duration_(at: &crate::std_time::Tick, d: &crate::std_time::Duration) -> crate::std_time::Tick {
    return crate::std_time::Tick { nanos: i64::wrapping_sub(at.nanos, d.nanos) };
}

pub trait __Stateless_Ticker_: Send + Sync {
    fn tick(&self) -> crate::std_time::Tick;
}

pub trait __Stateful_Ticker_: Send {
    fn tick(&mut self) -> crate::std_time::Tick;
}

pub struct Ticker {
    inner: __Inner_Ticker_,
}

pub enum __Inner_Ticker_ {
    Shared(std::sync::Arc<dyn __Stateless_Ticker_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_Ticker_>>),
}

impl Clone for Ticker {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_Ticker_::Shared(h) => __Inner_Ticker_::Shared(h.clone()),
            __Inner_Ticker_::Locked(h) => __Inner_Ticker_::Locked(h.clone()),
        } }
    }
}

impl Ticker {
    pub fn shared<__H_: __Stateless_Ticker_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Ticker_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_Ticker_>) -> Self {
        Self { inner: __Inner_Ticker_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_Ticker_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Ticker_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_Ticker_>>) -> Self {
        Self { inner: __Inner_Ticker_::Locked(inner) }
    }
    pub fn tick(&self) -> crate::std_time::Tick {
        match &self.inner {
            __Inner_Ticker_::Shared(h) => h.tick(),
            __Inner_Ticker_::Locked(h) => h.lock().unwrap().tick(),
        }
    }
}
crate::lent::lent_by_clone!([] Ticker);

pub trait __Stateless_Clock_: Send + Sync {
    fn now(&self) -> crate::std_time::Instant;
    fn to_instant(&self, at: &crate::std_time::Tick) -> crate::std_time::Instant;
    fn to_tick(&self, at: &crate::std_time::Instant) -> crate::std_time::Tick;
}

pub trait __Stateful_Clock_: Send {
    fn now(&mut self) -> crate::std_time::Instant;
    fn to_instant(&mut self, at: &crate::std_time::Tick) -> crate::std_time::Instant;
    fn to_tick(&mut self, at: &crate::std_time::Instant) -> crate::std_time::Tick;
}

pub struct Clock {
    inner: __Inner_Clock_,
}

pub enum __Inner_Clock_ {
    Shared(std::sync::Arc<dyn __Stateless_Clock_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_Clock_>>),
}

impl Clone for Clock {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_Clock_::Shared(h) => __Inner_Clock_::Shared(h.clone()),
            __Inner_Clock_::Locked(h) => __Inner_Clock_::Locked(h.clone()),
        } }
    }
}

impl Clock {
    pub fn shared<__H_: __Stateless_Clock_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Clock_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_Clock_>) -> Self {
        Self { inner: __Inner_Clock_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_Clock_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Clock_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_Clock_>>) -> Self {
        Self { inner: __Inner_Clock_::Locked(inner) }
    }
    pub fn now(&self) -> crate::std_time::Instant {
        match &self.inner {
            __Inner_Clock_::Shared(h) => h.now(),
            __Inner_Clock_::Locked(h) => h.lock().unwrap().now(),
        }
    }
    pub fn to_instant(&self, at: &crate::std_time::Tick) -> crate::std_time::Instant {
        match &self.inner {
            __Inner_Clock_::Shared(h) => h.to_instant(at),
            __Inner_Clock_::Locked(h) => h.lock().unwrap().to_instant(at),
        }
    }
    pub fn to_tick(&self, at: &crate::std_time::Instant) -> crate::std_time::Tick {
        match &self.inner {
            __Inner_Clock_::Shared(h) => h.to_tick(at),
            __Inner_Clock_::Locked(h) => h.lock().unwrap().to_tick(at),
        }
    }
}
crate::lent::lent_by_clone!([] Clock);

pub fn elapsed(ticker_: &crate::std_time::Ticker, since: &crate::std_time::Tick) -> crate::std_time::Duration {
    return crate::std_time::between__Tick_Tick_(since, &ticker_.tick());
}

#[derive(Clone)]
pub struct DefaultTicker {
}
crate::lent::lent_by_clone!([] DefaultTicker);

impl DefaultTicker {
    pub fn new() -> Self {
        Self {
            
        }
    }
}

impl crate::std_time::__Stateless_Ticker_ for DefaultTicker {
    fn tick(&self) -> crate::std_time::Tick {
        return crate::std_time::Tick { nanos: crate::std_time::monotonic_nanos() };
    }
}

pub struct DefaultClock {
    base_tick: i64,
    base_epoch: i64,
}
crate::lent::lent_by_ref!([] DefaultClock);

impl DefaultClock {
    pub fn new() -> Self {
        Self {
            base_tick: crate::std_time::monotonic_nanos(),
            base_epoch: crate::std_time::epoch_nanos_platform_()
        }
    }
}

impl crate::std_time::__Stateful_Clock_ for DefaultClock {
    fn now(&mut self) -> crate::std_time::Instant {
        return crate::std_time::Instant { nanos: crate::std_time::epoch_nanos_platform_() };
    }
    fn to_instant(&mut self, at: &crate::std_time::Tick) -> crate::std_time::Instant {
        return crate::std_time::Instant { nanos: i64::wrapping_add(self.base_epoch, i64::wrapping_sub(at.nanos, self.base_tick)) };
    }
    fn to_tick(&mut self, at: &crate::std_time::Instant) -> crate::std_time::Tick {
        return crate::std_time::Tick { nanos: i64::wrapping_add(self.base_tick, i64::wrapping_sub(at.nanos, self.base_epoch)) };
    }
}

pub fn monotonic_nanos() -> i64 {
    return crate::std_runtime::now_nanos();
}

pub fn epoch_nanos_platform_() -> i64 {
    crate::platform_std_time::epoch_nanos()
}

#[derive(Clone, Debug, PartialEq)]
pub struct Fired {
    pub at: crate::std_time::Tick,
}
crate::lent::lent_by_clone!([] Fired);

impl crate::wire::__Wire_ for Fired {
    fn __name_() -> String {
        "Fired".to_string()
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

pub trait __Stateless_Timer_: Send + Sync {
    fn after(&self, wait: crate::std_time::Duration, done: crate::scheduler::SalvoReply);
}

pub trait __Stateful_Timer_: Send {
    fn after(&mut self, wait: crate::std_time::Duration, done: crate::scheduler::SalvoReply);
}

pub struct Timer {
    inner: __Inner_Timer_,
}

pub enum __Inner_Timer_ {
    Shared(std::sync::Arc<dyn __Stateless_Timer_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_Timer_>>),
}

impl Clone for Timer {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_Timer_::Shared(h) => __Inner_Timer_::Shared(h.clone()),
            __Inner_Timer_::Locked(h) => __Inner_Timer_::Locked(h.clone()),
        } }
    }
}

impl Timer {
    pub fn shared<__H_: __Stateless_Timer_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Timer_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_Timer_>) -> Self {
        Self { inner: __Inner_Timer_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_Timer_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Timer_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_Timer_>>) -> Self {
        Self { inner: __Inner_Timer_::Locked(inner) }
    }
    pub fn after(&self, wait: crate::std_time::Duration, done: crate::scheduler::SalvoReply) {
        match &self.inner {
            __Inner_Timer_::Shared(h) => h.after(wait, done),
            __Inner_Timer_::Locked(h) => h.lock().unwrap().after(wait, done),
        }
    }
}
crate::lent::lent_by_clone!([] Timer);

pub struct DefaultTimer {
    pub __mailbox_capacity_: i32,
    __addr_: Option<usize>,
    __parked_: std::collections::HashMap<u64, __Cont_DefaultTimer_>,
}
crate::lent::lent_by_ref!([] DefaultTimer);

impl DefaultTimer {
    pub fn new() -> Self {
        Self {
            __mailbox_capacity_: 64i32,
            __addr_: None,
            __parked_: std::collections::HashMap::new()
        }
    }
}

impl crate::std_time::__Stateless_Timer_ for DefaultTimer {
    fn after(&self, wait: crate::std_time::Duration, done: crate::scheduler::SalvoReply) {
        crate::std_runtime_timers::after_nanos(wait.nanos, done);
    }
}

pub struct __Actor_DefaultTimer_ {
    handler: DefaultTimer,
}

impl __Actor_DefaultTimer_ {
    pub fn new(handler: DefaultTimer) -> Self {
        Self { handler }
    }
}

impl crate::scheduler::SalvoActor for __Actor_DefaultTimer_ {
    fn handle(&mut self, _ctx: &crate::scheduler::SalvoCtx, msg: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let msg = *msg.downcast::<crate::std_time::__Msg_Timer_>().expect("message of this protocol");
        crate::std_time::__dispatch_DefaultTimer_Timer_(&mut self.handler, msg);
    }

    fn resume(&mut self, _ctx: &crate::scheduler::SalvoCtx, slot: u64, value: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let Some(__cont_) = self.handler.__parked_.remove(&slot) else {
            return; // a reply whose continuation is gone: nothing to run
        };
        match __cont_ {
            __Cont_DefaultTimer_::After(wait) => crate::std_time::__dispatch_DefaultTimer_Timer_(&mut self.handler, crate::std_time::__Msg_Timer_::After(wait, *value.downcast::<crate::scheduler::SalvoReply>().expect("the awaited answer"))),
        }
    }

    fn decode_reply(&self, slot: u64, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
        match self.handler.__parked_.get(&slot)? {
            __Cont_DefaultTimer_::After{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<crate::scheduler::SalvoReply>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
        }
    }
}

pub const __DECODE_DefaultTimer_: Option<crate::scheduler::MsgDecoder> = Some(__decode_msg_DefaultTimer_);
fn __decode_msg_DefaultTimer_(proto: &str, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
    if proto == crate::std_time::__PROTO_Timer_ {
        return crate::wire::salvo_decode::<crate::std_time::__Msg_Timer_>(payload).map(|__m_| std::boxed::Box::new(__m_) as crate::scheduler::SalvoMsg);
    }
    None
}

pub trait __Stateless_TimerCtl_: Send + Sync {
    fn advance(&self, by: crate::std_time::Duration);
}

pub trait __Stateful_TimerCtl_: Send {
    fn advance(&mut self, by: crate::std_time::Duration);
}

pub struct TimerCtl {
    inner: __Inner_TimerCtl_,
}

pub enum __Inner_TimerCtl_ {
    Shared(std::sync::Arc<dyn __Stateless_TimerCtl_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_TimerCtl_>>),
}

impl Clone for TimerCtl {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_TimerCtl_::Shared(h) => __Inner_TimerCtl_::Shared(h.clone()),
            __Inner_TimerCtl_::Locked(h) => __Inner_TimerCtl_::Locked(h.clone()),
        } }
    }
}

impl TimerCtl {
    pub fn shared<__H_: __Stateless_TimerCtl_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_TimerCtl_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_TimerCtl_>) -> Self {
        Self { inner: __Inner_TimerCtl_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_TimerCtl_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_TimerCtl_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_TimerCtl_>>) -> Self {
        Self { inner: __Inner_TimerCtl_::Locked(inner) }
    }
    pub fn advance(&self, by: crate::std_time::Duration) {
        match &self.inner {
            __Inner_TimerCtl_::Shared(h) => h.advance(by),
            __Inner_TimerCtl_::Locked(h) => h.lock().unwrap().advance(by),
        }
    }
}
crate::lent::lent_by_clone!([] TimerCtl);

pub struct ManualTime {
    now: i64,
    deadlines: Vec<i64>,
    pending: Vec<crate::scheduler::SalvoReply>,
    pub __mailbox_capacity_: i32,
    __addr_: Option<usize>,
    __parked_: std::collections::HashMap<u64, __Cont_ManualTime_>,
}
crate::lent::lent_by_ref!([] ManualTime);

impl ManualTime {
    pub fn new() -> Self {
        Self {
            now: 0i64,
            deadlines: vec![],
            pending: vec![],
            __mailbox_capacity_: 64i32,
            __addr_: None,
            __parked_: std::collections::HashMap::new()
        }
    }
}

impl crate::std_time::__Stateful_Timer_ for ManualTime {
    fn after(&mut self, wait: crate::std_time::Duration, done: crate::scheduler::SalvoReply) {
        if (wait.nanos <= 0i64) {
            crate::scheduler::salvo_reply_wire::<crate::std_time::Fired>(done, crate::std_time::Fired { at: crate::std_time::Tick { nanos: self.now } });
        } else {
            crate::std_core_list::add_platform_::<i64>(&mut self.deadlines, i64::wrapping_add(self.now, wait.nanos));
            crate::std_core_list::add_platform_::<crate::scheduler::SalvoReply>(&mut self.pending, done);
        };
    }
}

impl crate::std_time::__Stateful_TimerCtl_ for ManualTime {
    fn advance(&mut self, by: crate::std_time::Duration) {
        let mut target: i64 = i64::wrapping_add(self.now, by.nanos);
        loop {
            let mut __subject__1_: Option<i32> = crate::std_time::earliest_due(&self.deadlines, target);
            if !(__subject__1_.is_some()) {
                break;
            };
            let mut at = __subject__1_.unwrap();
            let mut deadline: i64 = {
                let mut __pick1_: Option<i64> = crate::std_core_list::get_platform_::<_, crate::seq::Stored>(&self.deadlines, at);
                if __pick1_.is_some() {
                    let mut __pick1__2_ = __pick1_.unwrap();
                    __pick1__2_
                } else {
                    panic!("salvo: unreachable at std.time:694:55")
                }
            };
            crate::std_core_list::remove_at_platform_::<i64>(&mut self.deadlines, at);
            self.now = deadline;
            let mut __subject__3_: Option<crate::scheduler::SalvoReply> = crate::std_core_list::remove_at_platform_::<crate::scheduler::SalvoReply>(&mut self.pending, at);
            if __subject__3_.is_some() {
                let mut token = __subject__3_.unwrap();
                crate::scheduler::salvo_reply_wire::<crate::std_time::Fired>(token, crate::std_time::Fired { at: crate::std_time::Tick { nanos: deadline } });
            };
        }
        self.now = target;
    }
}

pub struct __Actor_ManualTime_ {
    handler: ManualTime,
}

impl __Actor_ManualTime_ {
    pub fn new(handler: ManualTime) -> Self {
        Self { handler }
    }
}

impl crate::scheduler::SalvoActor for __Actor_ManualTime_ {
    fn handle(&mut self, _ctx: &crate::scheduler::SalvoCtx, msg: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let msg = match msg.downcast::<crate::std_time::__Msg_Timer_>() {
            ::std::result::Result::Ok(__m_) => return crate::std_time::__dispatch_ManualTime_Timer_(&mut self.handler, *__m_),
            ::std::result::Result::Err(__m_) => __m_,
        };
        let msg = match msg.downcast::<crate::std_time::__Msg_TimerCtl_>() {
            ::std::result::Result::Ok(__m_) => return crate::std_time::__dispatch_ManualTime_TimerCtl_(&mut self.handler, *__m_),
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
            __Cont_ManualTime_::After(wait) => crate::std_time::__dispatch_ManualTime_Timer_(&mut self.handler, crate::std_time::__Msg_Timer_::After(wait, *value.downcast::<crate::scheduler::SalvoReply>().expect("the awaited answer"))),
            __Cont_ManualTime_::Advance => crate::std_time::__dispatch_ManualTime_TimerCtl_(&mut self.handler, crate::std_time::__Msg_TimerCtl_::Advance(*value.downcast::<crate::std_time::Duration>().expect("the awaited answer"))),
        }
    }

    fn decode_reply(&self, slot: u64, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
        match self.handler.__parked_.get(&slot)? {
            __Cont_ManualTime_::After{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<crate::scheduler::SalvoReply>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
            __Cont_ManualTime_::Advance{ .. } => (|__b_: &[u8]| crate::wire::salvo_decode::<crate::std_time::Duration>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))(payload),
        }
    }
}

pub const __DECODE_ManualTime_: Option<crate::scheduler::MsgDecoder> = Some(__decode_msg_ManualTime_);
fn __decode_msg_ManualTime_(proto: &str, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
    if proto == crate::std_time::__PROTO_Timer_ {
        return crate::wire::salvo_decode::<crate::std_time::__Msg_Timer_>(payload).map(|__m_| std::boxed::Box::new(__m_) as crate::scheduler::SalvoMsg);
    }
    if proto == crate::std_time::__PROTO_TimerCtl_ {
        return crate::wire::salvo_decode::<crate::std_time::__Msg_TimerCtl_>(payload).map(|__m_| std::boxed::Box::new(__m_) as crate::scheduler::SalvoMsg);
    }
    None
}

pub fn earliest_due(deadlines: &Vec<i64>, mut target: i64) -> Option<i32> {
    let mut best: i32 = i32::wrapping_neg(1i32);
    let mut best_at: i64 = 0i64;
    let mut i: i32 = 0i32;
    loop {
        if !((i < crate::std_core_list::size_platform_::<i64>(deadlines))) {
            break;
        };
        let mut at: i64 = {
            let mut __pick2_: Option<i64> = crate::std_core_list::get_platform_::<_, crate::seq::Stored>(deadlines, i);
            if __pick2_.is_some() {
                let mut __pick2__1_ = __pick2_.unwrap();
                __pick2__1_
            } else {
                panic!("salvo: unreachable at std.time:719:44")
            }
        };
        if ((at <= target) && ((best < 0i32) || (at < best_at))) {
            best = i;
            best_at = at;
        };
        i = i32::wrapping_add(i, 1i32);
    }
    if (best < 0i32) {
        return None;
    };
    return Some(best);
}

pub struct TimerAfter {
    pub wait: crate::std_time::Duration,
    pub done: crate::scheduler::SalvoReply,
}
crate::lent::lent_by_ref!([] TimerAfter);

impl std::fmt::Debug for TimerAfter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Timer.After")
            .field("wait", &self.wait)
            .field("done", &"<opaque>")
            .finish()
    }
}

impl crate::wire::__Wire_ for TimerAfter {
    fn __name_() -> String {
        "Timer.After".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.wait, out);
        crate::wire::__Wire_::__enc_(&self.done, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            wait: crate::wire::__Wire_::__dec_(r)?,
            done: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TimerCtlAdvance {
    pub by: crate::std_time::Duration,
}
crate::lent::lent_by_clone!([] TimerCtlAdvance);

impl crate::wire::__Wire_ for TimerCtlAdvance {
    fn __name_() -> String {
        "TimerCtl.Advance".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.by, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            by: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn cmp__Duration_Duration_(a: &crate::std_time::Duration, b: &crate::std_time::Duration) -> i32 {
    let mut c: i32 = (Ord::cmp(&(a.nanos), &(b.nanos)) as i32);
    if (c != 0i32) {
        return c;
    };
    return 0i32;
}

pub fn hash__Duration_(value: &crate::std_time::Duration) -> i64 {
    let mut h: i64 = 17i64;
    h = crate::std_core_compare::mix_hash(h, { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(value.nanos), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) });
    return h;
}

pub fn eq__Duration_Duration_(a: &crate::std_time::Duration, b: &crate::std_time::Duration) -> bool {
    if !(((a.nanos) == (b.nanos))) {
        return false;
    };
    return true;
}

pub fn cmp__Instant_Instant_(a: &crate::std_time::Instant, b: &crate::std_time::Instant) -> i32 {
    let mut c: i32 = (Ord::cmp(&(a.nanos), &(b.nanos)) as i32);
    if (c != 0i32) {
        return c;
    };
    return 0i32;
}

pub fn hash__Instant_(value: &crate::std_time::Instant) -> i64 {
    let mut h: i64 = 17i64;
    h = crate::std_core_compare::mix_hash(h, { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(value.nanos), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) });
    return h;
}

pub fn eq__Instant_Instant_(a: &crate::std_time::Instant, b: &crate::std_time::Instant) -> bool {
    if !(((a.nanos) == (b.nanos))) {
        return false;
    };
    return true;
}

pub fn cmp__Tick_Tick_(a: &crate::std_time::Tick, b: &crate::std_time::Tick) -> i32 {
    let mut c: i32 = (Ord::cmp(&(a.nanos), &(b.nanos)) as i32);
    if (c != 0i32) {
        return c;
    };
    return 0i32;
}

pub fn hash__Tick_(value: &crate::std_time::Tick) -> i64 {
    let mut h: i64 = 17i64;
    h = crate::std_core_compare::mix_hash(h, { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(value.nanos), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) });
    return h;
}

pub fn eq__Tick_Tick_(a: &crate::std_time::Tick, b: &crate::std_time::Tick) -> bool {
    if !(((a.nanos) == (b.nanos))) {
        return false;
    };
    return true;
}

pub enum __Msg_Timer_ {
    After(crate::std_time::Duration, crate::scheduler::SalvoReply),
}
crate::lent::lent_by_ref!([] __Msg_Timer_);

impl crate::wire::__Wire_ for __Msg_Timer_ {
    fn __name_() -> String {
        "__Msg_Timer_".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            __Msg_Timer_::After(__p0_, __p1_) => {
                crate::wire::__enc_name_("after", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
                crate::wire::__Wire_::__enc_(__p1_, out);
            }
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "after" => Some(__Msg_Timer_::After(crate::wire::__Wire_::__dec_(r)?, crate::wire::__Wire_::__dec_(r)?)),
            _ => None,
        }
    }
}

/// [actor-protocol-hash] The canonical hash of `Timer`.
pub const __PROTO_Timer_: &str = "d0432e460a159011";

pub enum __Msg_TimerCtl_ {
    Advance(crate::std_time::Duration),
}
crate::lent::lent_by_ref!([] __Msg_TimerCtl_);

impl crate::wire::__Wire_ for __Msg_TimerCtl_ {
    fn __name_() -> String {
        "__Msg_TimerCtl_".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            __Msg_TimerCtl_::Advance(__p0_) => {
                crate::wire::__enc_name_("advance", out);
                crate::wire::__Wire_::__enc_(__p0_, out);
            }
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "advance" => Some(__Msg_TimerCtl_::Advance(crate::wire::__Wire_::__dec_(r)?)),
            _ => None,
        }
    }
}

/// [actor-protocol-hash] The canonical hash of `TimerCtl`.
pub const __PROTO_TimerCtl_: &str = "93f92d20477305ad";

pub enum __Cont_DefaultTimer_ {
    After(crate::std_time::Duration),
}
crate::lent::lent_by_ref!([] __Cont_DefaultTimer_);

pub enum __Cont_ManualTime_ {
    After(crate::std_time::Duration),
    Advance,
}
crate::lent::lent_by_ref!([] __Cont_ManualTime_);

#[derive(Clone)]
pub struct __Stub_Timer_ {
    addr_: usize,
}
crate::lent::lent_by_clone!([] __Stub_Timer_);

impl __Stub_Timer_ {
    pub fn new(addr_: usize) -> Self {
        Self {
            addr_
        }
    }
}

impl crate::std_time::__Stateless_Timer_ for __Stub_Timer_ {
    fn after(&self, wait: crate::std_time::Duration, done: crate::scheduler::SalvoReply) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::std_time::__Msg_Timer_::After(wait, done), crate::std_time::__PROTO_Timer_);
    }
}

#[derive(Clone)]
pub struct __Stub_TimerCtl_ {
    addr_: usize,
}
crate::lent::lent_by_clone!([] __Stub_TimerCtl_);

impl __Stub_TimerCtl_ {
    pub fn new(addr_: usize) -> Self {
        Self {
            addr_
        }
    }
}

impl crate::std_time::__Stateless_TimerCtl_ for __Stub_TimerCtl_ {
    fn advance(&self, by: crate::std_time::Duration) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::std_time::__Msg_TimerCtl_::Advance(by), crate::std_time::__PROTO_TimerCtl_);
    }
}

pub fn __dispatch_DefaultTimer_Timer_(__handler_: &mut crate::std_time::DefaultTimer, mut __msg_: crate::std_time::__Msg_Timer_) {
    if matches!(__msg_, crate::std_time::__Msg_Timer_::After(..)) {
        let crate::std_time::__Msg_Timer_::After(wait, done) = __msg_;
        crate::std_time::__Stateless_Timer_::after(&mut *__handler_, wait, done);
    };
}

pub fn __dispatch_ManualTime_Timer_(__handler_: &mut crate::std_time::ManualTime, mut __msg_: crate::std_time::__Msg_Timer_) {
    if matches!(__msg_, crate::std_time::__Msg_Timer_::After(..)) {
        let crate::std_time::__Msg_Timer_::After(wait, done) = __msg_;
        crate::std_time::__Stateful_Timer_::after(&mut *__handler_, wait, done);
    };
}

pub fn __dispatch_ManualTime_TimerCtl_(__handler_: &mut crate::std_time::ManualTime, mut __msg_: crate::std_time::__Msg_TimerCtl_) {
    if matches!(__msg_, crate::std_time::__Msg_TimerCtl_::Advance(..)) {
        let crate::std_time::__Msg_TimerCtl_::Advance(by) = __msg_;
        crate::std_time::__Stateful_TimerCtl_::advance(&mut *__handler_, by);
    };
}
