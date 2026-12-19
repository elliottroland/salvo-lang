use crate::std_runtime::Dyn;
use crate::std_time::Fired;
use crate::std_core_list::List_get_platform_;
use crate::std_runtime::Parker;
use crate::std_time::Tick;
use crate::std_core_list::add_platform_;
use crate::std_runtime::body_of_platform_;
use crate::std_core_list::drain;
use crate::std_runtime::drop_dyn_platform_;
use crate::std_runtime::main_pool;
use crate::std_runtime::mint_task_on;
use crate::std_runtime::now_nanos;
use crate::std_runtime::on_clock;
use crate::std_runtime::park_nanos_platform_;
use crate::std_core_list::remove_at_platform_;
use crate::std_core_list::remove_first_platform_;
use crate::std_runtime::set_virtual_now;
use crate::std_core_list::size_platform_;
use crate::std_runtime::this_parker_platform_;
use crate::std_runtime::unpark_platform_;
use crate::std_runtime::virtual_runtime;


pub fn __module_use0_() -> &'static std::sync::Arc<std::sync::Mutex<crate::std_runtime_timers::Deadlines>> {
    static CELL: std::sync::OnceLock<std::sync::Arc<std::sync::Mutex<crate::std_runtime_timers::Deadlines>>> = std::sync::OnceLock::new();
    CELL.get_or_init(|| std::sync::Arc::new(std::sync::Mutex::new(crate::std_runtime_timers::Deadlines::new())))
}

pub fn __module_use0_0_() -> &'static crate::std_runtime_timers::DeadlineTable {
    static CELL: std::sync::OnceLock<crate::std_runtime_timers::DeadlineTable> = std::sync::OnceLock::new();
    CELL.get_or_init(|| crate::std_runtime_timers::DeadlineTable::share_locked(crate::std_runtime_timers::__module_use0_().clone()))
}

pub fn __module_use1_() -> &'static crate::std_runtime_timers::Wheel {
    static CELL: std::sync::OnceLock<crate::std_runtime_timers::Wheel> = std::sync::OnceLock::new();
    CELL.get_or_init(|| crate::std_runtime_timers::Wheel::shared(crate::std_runtime_timers::__Stub_Wheel_::new(({ let __h_ = crate::std_runtime_timers::Wheeling::new(); let __cap_ = __h_.__mailbox_capacity_; let __a_ = crate::scheduler::salvo_spawn(crate::scheduler::salvo_thread(), __cap_ as usize, std::boxed::Box::new(crate::std_runtime_timers::__Actor_Wheeling_::new(__h_)), crate::std_runtime_timers::__DECODE_Wheeling_); __a_ }))))
}

pub trait __Stateless_DeadlineTable_: Send + Sync {
    fn register(&self, at: i64, done: crate::scheduler::SalvoReply) -> bool;
    fn wheel_parker(&self, p: crate::std_runtime::Parker);
    fn waker(&self) -> Option<crate::std_runtime::Parker>;
    fn take_due(&self, now: i64) -> Vec<crate::scheduler::SalvoReply>;
    fn next_deadline(&self) -> Option<i64>;
    fn clear(&self);
}

pub trait __Stateful_DeadlineTable_: Send {
    fn register(&mut self, at: i64, done: crate::scheduler::SalvoReply) -> bool;
    fn wheel_parker(&mut self, p: crate::std_runtime::Parker);
    fn waker(&mut self) -> Option<crate::std_runtime::Parker>;
    fn take_due(&mut self, now: i64) -> Vec<crate::scheduler::SalvoReply>;
    fn next_deadline(&mut self) -> Option<i64>;
    fn clear(&mut self);
}

pub struct DeadlineTable {
    inner: __Inner_DeadlineTable_,
}

pub enum __Inner_DeadlineTable_ {
    Shared(std::sync::Arc<dyn __Stateless_DeadlineTable_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_DeadlineTable_>>),
}

impl Clone for DeadlineTable {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_DeadlineTable_::Shared(h) => __Inner_DeadlineTable_::Shared(h.clone()),
            __Inner_DeadlineTable_::Locked(h) => __Inner_DeadlineTable_::Locked(h.clone()),
        } }
    }
}

impl DeadlineTable {
    pub fn shared<__H_: __Stateless_DeadlineTable_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_DeadlineTable_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_DeadlineTable_>) -> Self {
        Self { inner: __Inner_DeadlineTable_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_DeadlineTable_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_DeadlineTable_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_DeadlineTable_>>) -> Self {
        Self { inner: __Inner_DeadlineTable_::Locked(inner) }
    }
    pub fn register(&self, at: i64, done: crate::scheduler::SalvoReply) -> bool {
        match &self.inner {
            __Inner_DeadlineTable_::Shared(h) => h.register(at, done),
            __Inner_DeadlineTable_::Locked(h) => h.lock().unwrap().register(at, done),
        }
    }
    pub fn wheel_parker(&self, p: crate::std_runtime::Parker) {
        match &self.inner {
            __Inner_DeadlineTable_::Shared(h) => h.wheel_parker(p),
            __Inner_DeadlineTable_::Locked(h) => h.lock().unwrap().wheel_parker(p),
        }
    }
    pub fn waker(&self) -> Option<crate::std_runtime::Parker> {
        match &self.inner {
            __Inner_DeadlineTable_::Shared(h) => h.waker(),
            __Inner_DeadlineTable_::Locked(h) => h.lock().unwrap().waker(),
        }
    }
    pub fn take_due(&self, now: i64) -> Vec<crate::scheduler::SalvoReply> {
        match &self.inner {
            __Inner_DeadlineTable_::Shared(h) => h.take_due(now),
            __Inner_DeadlineTable_::Locked(h) => h.lock().unwrap().take_due(now),
        }
    }
    pub fn next_deadline(&self) -> Option<i64> {
        match &self.inner {
            __Inner_DeadlineTable_::Shared(h) => h.next_deadline(),
            __Inner_DeadlineTable_::Locked(h) => h.lock().unwrap().next_deadline(),
        }
    }
    pub fn clear(&self) {
        match &self.inner {
            __Inner_DeadlineTable_::Shared(h) => h.clear(),
            __Inner_DeadlineTable_::Locked(h) => h.lock().unwrap().clear(),
        }
    }
}
crate::lent::lent_by_clone!([] DeadlineTable);

pub struct Deadlines {
    ats: Vec<i64>,
    dones: Vec<crate::scheduler::SalvoReply>,
    running: bool,
    parker: Option<crate::std_runtime::Parker>,
    forgotten: Vec<crate::scheduler::SalvoReply>,
}
crate::lent::lent_by_ref!([] Deadlines);

impl Deadlines {
    pub fn new() -> Self {
        Self {
            ats: vec![],
            dones: vec![],
            running: false,
            parker: None,
            forgotten: vec![]
        }
    }
}

impl crate::std_runtime_timers::__Stateful_DeadlineTable_ for Deadlines {
    fn register(&mut self, at: i64, done: crate::scheduler::SalvoReply) -> bool {
        crate::std_core_list::add_platform_::<i64>(&mut self.ats, at);
        crate::std_core_list::add_platform_::<crate::scheduler::SalvoReply>(&mut self.dones, done);
        if self.running {
            return false;
        };
        self.running = true;
        return true;
    }
    fn wheel_parker(&mut self, p: crate::std_runtime::Parker) {
        self.parker = Some(p);
    }
    fn waker(&mut self) -> Option<crate::std_runtime::Parker> {
        if self.running {
            return (self.parker).clone();
        };
        return None;
    }
    fn take_due(&mut self, now: i64) -> Vec<crate::scheduler::SalvoReply> {
        let mut due: Vec<crate::scheduler::SalvoReply> = vec![];
        let mut i: i32 = 0i32;
        loop {
            if !((i < crate::std_core_list::size_platform_::<i64>(&self.ats))) {
                break;
            };
            if ({
                let mut __pick1_: Option<i64> = crate::std_core_list::List_get_platform_::<_, crate::seq::Stored>(&self.ats, i);
                if __pick1_.is_some() {
                    let mut __kept1_ = __pick1_.unwrap();
                    __kept1_
                } else {
                    panic!("salvo: unreachable at std.runtime.timers:120:32")
                }
            } <= now) {
                let mut _at: Option<i64> = crate::std_core_list::remove_at_platform_::<i64>(&mut self.ats, i);
                let mut __subject__1_: Option<crate::scheduler::SalvoReply> = crate::std_core_list::remove_at_platform_::<crate::scheduler::SalvoReply>(&mut self.dones, i);
                if __subject__1_.is_some() {
                    let mut r = __subject__1_.unwrap();
                    crate::std_core_list::add_platform_::<crate::scheduler::SalvoReply>(&mut due, r);
                };
            } else {
                i = i32::wrapping_add(i, 1i32);
            };
        }
        return due;
    }
    fn next_deadline(&mut self) -> Option<i64> {
        let mut earliest: Option<i64> = None;
        for mut at in self.ats.iter().copied() {
            let mut earlier: bool = if earliest.is_some() {
                let mut e = earliest.unwrap();
                (at < e)
            } else {
                true
            };
            if earlier {
                earliest = Some(at);
            };
        }
        if earliest.is_none() {
            self.running = false;
        };
        return earliest;
    }
    fn clear(&mut self) {
        loop {
            let mut __subject__1_: Option<crate::scheduler::SalvoReply> = crate::std_core_list::remove_first_platform_::<crate::scheduler::SalvoReply>(&mut self.dones);
            if !(__subject__1_.is_some()) {
                break;
            };
            let mut r = __subject__1_.unwrap();
            crate::std_core_list::add_platform_::<crate::scheduler::SalvoReply>(&mut self.forgotten, r);
        }
        loop {
            if !((crate::std_core_list::remove_first_platform_::<i64>(&mut self.ats)).is_some()) {
                break;
            };
        }
        self.running = false;
    }
}

pub fn answer_all(mut due: Vec<crate::scheduler::SalvoReply>, mut now: i64) {
    crate::std_core_list::drain::<crate::scheduler::SalvoReply, ()>(&(), due, &mut |mut __leff0_, mut r| {
        crate::scheduler::salvo_reply_wire::<crate::std_time::Fired>(r, crate::std_time::Fired { at: crate::std_time::Tick { nanos: now } })
    });
}

pub trait __Stateless_Wheel_: Send + Sync {
    fn run(&self);
}

pub trait __Stateful_Wheel_: Send {
    fn run(&mut self);
}

pub struct Wheel {
    inner: __Inner_Wheel_,
}

pub enum __Inner_Wheel_ {
    Shared(std::sync::Arc<dyn __Stateless_Wheel_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_Wheel_>>),
}

impl Clone for Wheel {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_Wheel_::Shared(h) => __Inner_Wheel_::Shared(h.clone()),
            __Inner_Wheel_::Locked(h) => __Inner_Wheel_::Locked(h.clone()),
        } }
    }
}

impl Wheel {
    pub fn shared<__H_: __Stateless_Wheel_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Wheel_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_Wheel_>) -> Self {
        Self { inner: __Inner_Wheel_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_Wheel_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Wheel_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_Wheel_>>) -> Self {
        Self { inner: __Inner_Wheel_::Locked(inner) }
    }
    pub fn run(&self) {
        match &self.inner {
            __Inner_Wheel_::Shared(h) => h.run(),
            __Inner_Wheel_::Locked(h) => h.lock().unwrap().run(),
        }
    }
}
crate::lent::lent_by_clone!([] Wheel);

pub struct Wheeling {
    pub __mailbox_capacity_: i32,
    __addr_: Option<usize>,
}
crate::lent::lent_by_ref!([] Wheeling);

impl Wheeling {
    pub fn new() -> Self {
        Self {
            __mailbox_capacity_: 2i32,
            __addr_: None
        }
    }
}

impl crate::std_runtime_timers::__Stateless_Wheel_ for Wheeling {
    fn run(&self) {
        crate::std_runtime_timers::__module_use0_0_().wheel_parker(crate::std_runtime::this_parker_platform_());
        loop {
            let mut now: i64 = crate::std_runtime::now_nanos();
            let mut due: Vec<crate::scheduler::SalvoReply> = crate::std_runtime_timers::__module_use0_0_().take_due(now);
            crate::std_runtime_timers::answer_all(due, now);
            let mut until: Option<i64> = crate::std_runtime_timers::__module_use0_0_().next_deadline();
            if until.is_none() {
                return;
            };
            let mut until_some = until.unwrap();
            let mut wait: i64 = i64::wrapping_sub(until_some, crate::std_runtime::now_nanos());
            if (wait > 0i64) {
                crate::std_runtime::park_nanos_platform_(&crate::std_runtime::this_parker_platform_(), wait);
            };
        }
        panic!("salvo: unreachable at std.runtime.timers:172:9");
    }
}

pub struct __Actor_Wheeling_ {
    handler: Wheeling,
}

impl __Actor_Wheeling_ {
    pub fn new(handler: Wheeling) -> Self {
        Self { handler }
    }
}

impl crate::scheduler::SalvoActor for __Actor_Wheeling_ {
    fn handle(&mut self, _ctx: &crate::scheduler::SalvoCtx, msg: crate::scheduler::SalvoMsg) {
        self.handler.__addr_ = Some(_ctx.addr);
        let msg = *msg.downcast::<crate::std_runtime_timers::__Msg_Wheel_>().expect("message of this protocol");
        crate::std_runtime_timers::__dispatch_Wheeling_Wheel_(&mut self.handler, msg);
    }

    fn resume(&mut self, _ctx: &crate::scheduler::SalvoCtx, _slot: u64, _value: crate::scheduler::SalvoMsg) {
        unreachable!("this protocol has no continuation targets")
    }
}

pub const __DECODE_Wheeling_: Option<crate::scheduler::MsgDecoder> = Some(__decode_msg_Wheeling_);
fn __decode_msg_Wheeling_(proto: &str, payload: &[u8]) -> Option<crate::scheduler::SalvoMsg> {
    if proto == crate::std_runtime_timers::__PROTO_Wheel_ {
        return crate::wire::salvo_decode::<crate::std_runtime_timers::__Msg_Wheel_>(payload).map(|__m_| std::boxed::Box::new(__m_) as crate::scheduler::SalvoMsg);
    }
    None
}

pub fn after_nanos(mut delay: i64, mut done: crate::scheduler::SalvoReply) {
    let mut wait: i64 = delay;
    if (wait < 0i64) {
        wait = 0i64;
    };
    if crate::std_runtime::virtual_runtime() {
        if crate::std_runtime_timers::__module_use0_0_().register(i64::wrapping_add(crate::std_runtime::now_nanos(), wait), done) {
            crate::std_runtime_timers::arm_clock();
        };
        return;
    };
    if crate::std_runtime_timers::__module_use0_0_().register(i64::wrapping_add(crate::std_runtime::now_nanos(), wait), done) {
        crate::std_runtime_timers::__module_use1_().run();
        return;
    };
    let mut p: Option<crate::std_runtime::Parker> = crate::std_runtime_timers::__module_use0_0_().waker();
    if p.is_some() {
        let mut p_parker = p.as_ref().unwrap();
        crate::std_runtime::unpark_platform_(p_parker);
    };
}

pub fn arm_clock() {
    crate::std_runtime::on_clock(crate::std_runtime::mint_task_on(crate::std_runtime::main_pool(), crate::std_runtime::body_of_platform_(std::boxed::Box::new(move |mut kind: i32, mut slot: i64, mut value: crate::std_runtime::Dyn| {
        crate::std_runtime::drop_dyn_platform_(value);
        crate::std_runtime_timers::advance();
    }))));
}

pub fn advance() {
    let mut until: Option<i64> = crate::std_runtime_timers::__module_use0_0_().next_deadline();
    if until.is_some() {
        let mut at = until.unwrap();
        crate::std_runtime::set_virtual_now(at);
        let mut now: i64 = crate::std_runtime::now_nanos();
        let mut due: Vec<crate::scheduler::SalvoReply> = crate::std_runtime_timers::__module_use0_0_().take_due(now);
        crate::std_runtime_timers::answer_all(due, now);
        if (crate::std_runtime_timers::__module_use0_0_().next_deadline()).is_some() {
            crate::std_runtime_timers::arm_clock();
        };
    };
}

pub fn reset_timers() {
    crate::std_runtime_timers::__module_use0_0_().clear();
}

#[derive(Clone, Debug, PartialEq)]
pub struct Wheel_Run {
}
crate::lent::lent_by_clone!([] Wheel_Run);

impl crate::wire::__Wire_ for Wheel_Run {
    fn __name_() -> String {
        "Wheel.Run".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
        })
    }
}

pub enum __Msg_Wheel_ {
    Run,
}
crate::lent::lent_by_ref!([] __Msg_Wheel_);

impl crate::wire::__Wire_ for __Msg_Wheel_ {
    fn __name_() -> String {
        "__Msg_Wheel_".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            __Msg_Wheel_::Run => crate::wire::__enc_name_("run", out),
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "run" => Some(__Msg_Wheel_::Run),
            _ => None,
        }
    }
}

/// [actor-protocol-hash] The canonical hash of `Wheel`.
pub const __PROTO_Wheel_: &str = "df3353758a650c52";

#[derive(Clone)]
pub struct __Stub_Wheel_ {
    addr_: usize,
}
crate::lent::lent_by_clone!([] __Stub_Wheel_);

impl __Stub_Wheel_ {
    pub fn new(addr_: usize) -> Self {
        Self {
            addr_
        }
    }
}

impl crate::std_runtime_timers::__Stateless_Wheel_ for __Stub_Wheel_ {
    fn run(&self) {
        crate::scheduler::salvo_send_wire(self.addr_, crate::std_runtime_timers::__Msg_Wheel_::Run, crate::std_runtime_timers::__PROTO_Wheel_);
    }
}

pub fn __dispatch_Wheeling_Wheel_(__handler_: &mut crate::std_runtime_timers::Wheeling, mut __msg_: crate::std_runtime_timers::__Msg_Wheel_) {
    if matches!(__msg_, crate::std_runtime_timers::__Msg_Wheel_::Run) {
        let crate::std_runtime_timers::__Msg_Wheel_::Run = __msg_;
        crate::std_runtime_timers::__Stateless_Wheel_::run(&mut *__handler_);
    };
}
