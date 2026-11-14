use crate::std_core_actor::Exit;
use crate::std_core_actor::Idle;
use crate::std_core_deque::add_last_platform_;
use crate::std_core_list::add_platform_;
use crate::std_core_list::at_platform_;
use crate::std_core_string::join_platform_;
use crate::std_core_deque::mut_deque_of;
use crate::std_core_deque::remove_at_platform_;


pub fn __module_use0_() -> &'static std::sync::Arc<crate::std_runtime::__Platform_HostRuntime_> {
    static CELL: std::sync::OnceLock<std::sync::Arc<crate::std_runtime::__Platform_HostRuntime_>> = std::sync::OnceLock::new();
    CELL.get_or_init(|| std::sync::Arc::new(crate::std_runtime::__Platform_HostRuntime_::new()))
}

pub fn __module_use0_0_() -> &'static crate::std_runtime::RuntimeHost {
    static CELL: std::sync::OnceLock<crate::std_runtime::RuntimeHost> = std::sync::OnceLock::new();
    CELL.get_or_init(|| crate::std_runtime::RuntimeHost::share_shared(crate::std_runtime::__module_use0_().clone()))
}

pub fn __module_use1_() -> &'static std::sync::Arc<std::sync::Mutex<crate::std_runtime::Scheduler>> {
    static CELL: std::sync::OnceLock<std::sync::Arc<std::sync::Mutex<crate::std_runtime::Scheduler>>> = std::sync::OnceLock::new();
    CELL.get_or_init(|| std::sync::Arc::new(std::sync::Mutex::new(crate::std_runtime::Scheduler::new())))
}

pub fn __module_use1_0_() -> &'static crate::std_runtime::SchedTable {
    static CELL: std::sync::OnceLock<crate::std_runtime::SchedTable> = std::sync::OnceLock::new();
    CELL.get_or_init(|| crate::std_runtime::SchedTable::share_locked(crate::std_runtime::__module_use1_().clone()))
}

/// [platform-type] The host's `Parker`.
pub use crate::platform_std_runtime::Parker;
const _: fn() = || { fn __contract_<T: Send + 'static + Clone + Sync>() {} __contract_::<Parker>(); };

pub fn this_parker_platform_() -> crate::std_runtime::Parker {
    crate::platform_std_runtime::this_parker()
}

pub fn park_platform_(p: &crate::std_runtime::Parker) {
    crate::platform_std_runtime::park(p)
}

pub fn park_nanos_platform_(p: &crate::std_runtime::Parker, mut nanos: i64) {
    crate::platform_std_runtime::park_nanos(p, nanos)
}

pub fn unpark_platform_(p: &crate::std_runtime::Parker) {
    crate::platform_std_runtime::unpark(p)
}

pub fn start_thread_platform_(body: std::boxed::Box<dyn FnOnce() + Send + 'static>) {
    crate::platform_std_runtime::start_thread(body)
}

pub fn guarded_platform_(body: std::boxed::Box<dyn FnOnce() + Send + 'static>) -> Option<String> {
    crate::platform_std_runtime::guarded(body)
}

pub fn trap_boundary_platform_(body: &mut dyn FnMut() -> Option<String>) -> Option<String> {
    let mut body = body;
    crate::platform_std_runtime::trap_boundary(&mut body)
}

pub fn trap_boundary_once_platform_(body: std::boxed::Box<dyn FnOnce() -> Option<String> + Send + 'static>) -> Option<String> {
    crate::platform_std_runtime::trap_boundary_once(body)
}

pub trait __Stateless_RuntimeHost_: Send + Sync {
    fn secure_bits(&self) -> i64;
    fn report(&self, line: &String);
    fn mono_nanos(&self) -> i64;
}

pub trait __Stateful_RuntimeHost_: Send {
    fn secure_bits(&mut self) -> i64;
    fn report(&mut self, line: &String);
    fn mono_nanos(&mut self) -> i64;
}

pub struct RuntimeHost {
    inner: __Inner_RuntimeHost_,
}

pub enum __Inner_RuntimeHost_ {
    Shared(std::sync::Arc<dyn __Stateless_RuntimeHost_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_RuntimeHost_>>),
}

impl Clone for RuntimeHost {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_RuntimeHost_::Shared(h) => __Inner_RuntimeHost_::Shared(h.clone()),
            __Inner_RuntimeHost_::Locked(h) => __Inner_RuntimeHost_::Locked(h.clone()),
        } }
    }
}

impl RuntimeHost {
    pub fn shared<__H_: __Stateless_RuntimeHost_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_RuntimeHost_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_RuntimeHost_>) -> Self {
        Self { inner: __Inner_RuntimeHost_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_RuntimeHost_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_RuntimeHost_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_RuntimeHost_>>) -> Self {
        Self { inner: __Inner_RuntimeHost_::Locked(inner) }
    }
    pub fn secure_bits(&self) -> i64 {
        match &self.inner {
            __Inner_RuntimeHost_::Shared(h) => h.secure_bits(),
            __Inner_RuntimeHost_::Locked(h) => h.lock().unwrap().secure_bits(),
        }
    }
    pub fn report(&self, line: &String) {
        match &self.inner {
            __Inner_RuntimeHost_::Shared(h) => h.report(line),
            __Inner_RuntimeHost_::Locked(h) => h.lock().unwrap().report(line),
        }
    }
    pub fn mono_nanos(&self) -> i64 {
        match &self.inner {
            __Inner_RuntimeHost_::Shared(h) => h.mono_nanos(),
            __Inner_RuntimeHost_::Locked(h) => h.lock().unwrap().mono_nanos(),
        }
    }
}

/// The adapter a `use` of a platform handler of `RuntimeHost` constructs [platform-abi].
pub struct __Platform_RuntimeHost_<T>(pub T);

/// What a `threadsafe platform handler` of `RuntimeHost` implements [platform-abi].
pub trait RuntimeHostPlatformSync: Send + Sync {
    fn secure_bits(&self) -> i64;
    fn report(&self, line: &String);
    fn mono_nanos(&self) -> i64;
}

impl<T: RuntimeHostPlatformSync> __Stateless_RuntimeHost_ for __Platform_RuntimeHost_<T> {
    fn secure_bits(&self) -> i64 {
        self.0.secure_bits()
    }
    fn report(&self, line: &String) {
        self.0.report(line)
    }
    fn mono_nanos(&self) -> i64 {
        self.0.mono_nanos()
    }
}

pub type __Platform_HostRuntime_ = crate::std_runtime::__Platform_RuntimeHost_<crate::platform_std_runtime::HostRuntime>;

impl __Platform_HostRuntime_ {
    pub fn new() -> Self {
        crate::std_runtime::__Platform_RuntimeHost_(crate::platform_std_runtime::HostRuntime::new())
    }
}

pub fn fresh_bits() -> i64 {
    if crate::std_runtime::__module_use1_0_().is_virtual() {
        return crate::std_runtime::__module_use1_0_().random_bits();
    };
    return crate::std_runtime::__module_use0_0_().secure_bits();
}

pub fn now_nanos() -> i64 {
    if crate::std_runtime::__module_use1_0_().is_virtual() {
        return crate::std_runtime::__module_use1_0_().virtual_now();
    };
    return crate::std_runtime::__module_use0_0_().mono_nanos();
}

/// [platform-type] The host's `Dyn`.
pub use crate::platform_std_runtime::Dyn;
const _: fn() = || { fn __contract_<T: Send + 'static>() {} __contract_::<Dyn>(); };

pub fn erase_platform_<T: Send + 'static>(mut v: T) -> crate::std_runtime::Dyn {
    crate::platform_std_runtime::erase(v)
}

pub fn unerase_platform_<T: Send + 'static>(mut d: crate::std_runtime::Dyn) -> T {
    crate::platform_std_runtime::unerase(d)
}

pub fn drop_dyn_platform_(mut d: crate::std_runtime::Dyn) {
    crate::platform_std_runtime::drop_dyn(d)
}

/// [platform-type] The host's `Body`.
pub use crate::platform_std_runtime::Body;
const _: fn() = || { fn __contract_<T: Send + 'static>() {} __contract_::<Body>(); };

pub fn body_of_platform_(f: std::boxed::Box<dyn FnMut(i32, i64, crate::std_runtime::Dyn) + Send + 'static>) -> crate::std_runtime::Body {
    crate::platform_std_runtime::body_of(f)
}

pub fn activate_platform_(mut b: crate::std_runtime::Body, mut kind: i32, mut slot: i64, mut value: crate::std_runtime::Dyn) -> crate::std_runtime::Ran {
    crate::platform_std_runtime::activate(b, kind, slot, value)
}

pub fn drop_body_platform_(mut b: crate::std_runtime::Body) {
    crate::platform_std_runtime::drop_body(b)
}

pub fn granted_platform_(mut addr: i32, mut pool: i32, mut from: i64) {
    crate::platform_std_runtime::granted(addr, pool, from)
}

pub fn flush_frames_platform_() {
    crate::platform_std_runtime::flush_frames()
}

pub fn exit_process_platform_(mut code: i32) {
    crate::platform_std_runtime::exit_process(code)
}

pub struct Ran {
    pub body: crate::std_runtime::Body,
    pub fault: Option<String>,
}

impl std::fmt::Debug for Ran {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Ran")
            .field("body", &"<opaque>")
            .field("fault", &self.fault)
            .finish()
    }
}

pub fn drop_ran(mut r: crate::std_runtime::Ran) {
    let mut __destructured__1_: crate::std_runtime::Ran = r;
    let mut body: crate::std_runtime::Body = __destructured__1_.body;
    let mut fault: Option<String> = __destructured__1_.fault;
    crate::std_runtime::drop_body_platform_(body);
}

/// [platform-type] The host's `Slot`.
pub use crate::platform_std_runtime::Slot;
const _: fn() = || { fn __contract_<T: Send + 'static>() {} __contract_::<Slot<i32>>(); };

pub fn slot_of_platform_<T: Send + 'static>(mut v: T) -> crate::std_runtime::Slot<T> {
    crate::platform_std_runtime::slot_of(v)
}

pub fn slot_empty_platform_<T: Send + 'static>() -> crate::std_runtime::Slot<T> {
    crate::platform_std_runtime::slot_empty()
}

pub fn slot_take_platform_<T: Send + 'static>(s: &mut crate::std_runtime::Slot<T>) -> Option<T> {
    crate::platform_std_runtime::slot_take(s)
}

pub fn slot_put_platform_<T: Send + 'static>(s: &mut crate::std_runtime::Slot<T>, mut v: T) {
    crate::platform_std_runtime::slot_put(s, v)
}

pub fn drop_slot_platform_<T: Send + 'static>(mut s: crate::std_runtime::Slot<T>) {
    crate::platform_std_runtime::drop_slot(s)
}

pub fn here_pool_platform_() -> i32 {
    crate::platform_std_runtime::here_pool()
}

pub fn here_actor_platform_() -> i32 {
    crate::platform_std_runtime::here_actor()
}

pub fn set_here_platform_(mut pool: i32, mut actor: i32) {
    crate::platform_std_runtime::set_here(pool, actor)
}

pub fn main_pool() -> i32 {
    return 0i32;
}

pub fn no_frame() -> i32 {
    return i32::wrapping_neg(1i32);
}

pub fn task_frame() -> i32 {
    return i32::wrapping_neg(2i32);
}

pub struct Delivered {
    pub msg: crate::std_runtime::Dyn,
    pub from: i64,
}

impl std::fmt::Debug for Delivered {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Delivered")
            .field("msg", &"<opaque>")
            .field("from", &self.from)
            .finish()
    }
}

pub struct Answered {
    pub slot: i64,
    pub value: crate::std_runtime::Dyn,
}

impl std::fmt::Debug for Answered {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Answered")
            .field("slot", &self.slot)
            .field("value", &"<opaque>")
            .finish()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Reported {
    pub reason: String,
}

impl crate::wire::__Wire_ for Reported {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.reason, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            reason: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn drop_delivered(mut d: crate::std_runtime::Delivered) {
    let mut __destructured__1_: crate::std_runtime::Delivered = d;
    let mut msg: crate::std_runtime::Dyn = __destructured__1_.msg;
    let mut from: i64 = __destructured__1_.from;
    crate::std_runtime::drop_dyn_platform_(msg);
}

pub fn drop_answered(mut a: crate::std_runtime::Answered) {
    let mut __destructured__1_: crate::std_runtime::Answered = a;
    let mut slot: i64 = __destructured__1_.slot;
    let mut value: crate::std_runtime::Dyn = __destructured__1_.value;
    crate::std_runtime::drop_dyn_platform_(value);
}

pub fn drop_entry(mut e: crate::unions::Union3_<crate::std_runtime::Delivered, crate::std_runtime::Answered, crate::std_runtime::Reported>) {
    if matches!(e, crate::unions::Union3_::U1(_)) {
        let mut d = match e { crate::unions::Union3_::U1(__v_) => __v_, _ => unreachable!() };
        crate::std_runtime::drop_delivered(d);
    } else if matches!(e, crate::unions::Union3_::U2(_)) {
        let mut a = match e { crate::unions::Union3_::U2(__v_) => __v_, _ => unreachable!() };
        crate::std_runtime::drop_answered(a);
    } else {
    };
}

pub struct ActorRec {
    pub body: crate::std_runtime::Slot<crate::std_runtime::Body>,
    pub pool: i32,
    pub bound: i32,
    pub queue: std::collections::VecDeque<crate::unions::Union3_<crate::std_runtime::Delivered, crate::std_runtime::Answered, crate::std_runtime::Reported>>,
    pub slots: std::collections::VecDeque<i64>,
    pub user_len: i32,
    pub gate: Option<i64>,
    pub running: bool,
    pub dead: bool,
    pub exit_reason: String,
    pub blocked: Vec<crate::std_runtime::Parker>,
    pub watchers: Vec<crate::std_runtime::Token>,
    pub owed: i32,
    pub ready: bool,
    pub proxy: bool,
}

impl std::fmt::Debug for ActorRec {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ActorRec")
            .field("body", &"<opaque>")
            .field("pool", &self.pool)
            .field("bound", &self.bound)
            .field("queue", &"<opaque>")
            .field("slots", &self.slots)
            .field("user_len", &self.user_len)
            .field("gate", &self.gate)
            .field("running", &self.running)
            .field("dead", &self.dead)
            .field("exit_reason", &self.exit_reason)
            .field("blocked", &"<opaque>")
            .field("watchers", &"<opaque>")
            .field("owed", &self.owed)
            .field("ready", &self.ready)
            .field("proxy", &self.proxy)
            .finish()
    }
}

pub fn drop_actor_rec(mut a: crate::std_runtime::ActorRec) {
    let mut __destructured__1_: crate::std_runtime::ActorRec = a;
    let mut body: crate::std_runtime::Slot<crate::std_runtime::Body> = __destructured__1_.body;
    let mut pool: i32 = __destructured__1_.pool;
    let mut bound: i32 = __destructured__1_.bound;
    let mut queue: std::collections::VecDeque<crate::unions::Union3_<crate::std_runtime::Delivered, crate::std_runtime::Answered, crate::std_runtime::Reported>> = __destructured__1_.queue;
    let mut slots: std::collections::VecDeque<i64> = __destructured__1_.slots;
    let mut user_len: i32 = __destructured__1_.user_len;
    let mut gate: Option<i64> = __destructured__1_.gate;
    let mut running: bool = __destructured__1_.running;
    let mut dead: bool = __destructured__1_.dead;
    let mut exit_reason: String = __destructured__1_.exit_reason;
    let mut blocked: Vec<crate::std_runtime::Parker> = __destructured__1_.blocked;
    let mut watchers: Vec<crate::std_runtime::Token> = __destructured__1_.watchers;
    let mut owed: i32 = __destructured__1_.owed;
    let mut ready: bool = __destructured__1_.ready;
    let mut proxy: bool = __destructured__1_.proxy;
    crate::std_runtime::drop_slot_platform_::<crate::std_runtime::Body>(body);
    crate::std_core_deque::drain::<crate::unions::Union3_<crate::std_runtime::Delivered, crate::std_runtime::Answered, crate::std_runtime::Reported>, ()>(&(), queue, &mut |mut __leff0_, mut e| {
        crate::std_runtime::drop_entry(e)
    });
    crate::std_core_list::drain::<crate::std_runtime::Token, ()>(&(), watchers, &mut |mut __leff0_, mut t| {
        crate::std_runtime::drop_token(t)
    });
}

pub struct WaiterRec {
    pub pool: i32,
    pub value: crate::std_runtime::Slot<crate::std_runtime::Dyn>,
    pub filled: bool,
    pub parker: Option<crate::std_runtime::Parker>,
    pub waiting: i32,
    pub waiting_actor: i32,
    pub slot: i64,
}

impl std::fmt::Debug for WaiterRec {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WaiterRec")
            .field("pool", &self.pool)
            .field("value", &"<opaque>")
            .field("filled", &self.filled)
            .field("parker", &"<opaque>")
            .field("waiting", &self.waiting)
            .field("waiting_actor", &self.waiting_actor)
            .field("slot", &self.slot)
            .finish()
    }
}

pub fn drop_waiter_rec(mut w: crate::std_runtime::WaiterRec) {
    let mut __destructured__1_: crate::std_runtime::WaiterRec = w;
    let mut pool: i32 = __destructured__1_.pool;
    let mut value: crate::std_runtime::Slot<crate::std_runtime::Dyn> = __destructured__1_.value;
    let mut filled: bool = __destructured__1_.filled;
    let mut parker: Option<crate::std_runtime::Parker> = __destructured__1_.parker;
    let mut waiting: i32 = __destructured__1_.waiting;
    let mut waiting_actor: i32 = __destructured__1_.waiting_actor;
    let mut slot: i64 = __destructured__1_.slot;
    crate::std_runtime::drop_slot_platform_::<crate::std_runtime::Dyn>(value);
}

pub struct TaskRun {
    pub body: crate::std_runtime::Body,
    pub value: crate::std_runtime::Dyn,
}

impl std::fmt::Debug for TaskRun {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TaskRun")
            .field("body", &"<opaque>")
            .field("value", &"<opaque>")
            .finish()
    }
}

pub fn drop_task_run(mut t: crate::std_runtime::TaskRun) {
    let mut __destructured__1_: crate::std_runtime::TaskRun = t;
    let mut body: crate::std_runtime::Body = __destructured__1_.body;
    let mut value: crate::std_runtime::Dyn = __destructured__1_.value;
    crate::std_runtime::drop_body_platform_(body);
    crate::std_runtime::drop_dyn_platform_(value);
}

pub struct PoolRec {
    pub idle: Vec<crate::std_runtime::Parker>,
    pub tasks: std::collections::VecDeque<crate::std_runtime::TaskRun>,
    pub ready: std::collections::VecDeque<i32>,
    pub sink: i32,
    pub owed: i32,
    pub dedicated: bool,
    pub retired: bool,
}

impl std::fmt::Debug for PoolRec {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PoolRec")
            .field("idle", &"<opaque>")
            .field("tasks", &"<opaque>")
            .field("ready", &self.ready)
            .field("sink", &self.sink)
            .field("owed", &self.owed)
            .field("dedicated", &self.dedicated)
            .field("retired", &self.retired)
            .finish()
    }
}

pub fn drop_pool_rec(mut p: crate::std_runtime::PoolRec) {
    let mut __destructured__1_: crate::std_runtime::PoolRec = p;
    let mut idle: Vec<crate::std_runtime::Parker> = __destructured__1_.idle;
    let mut tasks: std::collections::VecDeque<crate::std_runtime::TaskRun> = __destructured__1_.tasks;
    let mut ready: std::collections::VecDeque<i32> = __destructured__1_.ready;
    let mut sink: i32 = __destructured__1_.sink;
    let mut owed: i32 = __destructured__1_.owed;
    let mut dedicated: bool = __destructured__1_.dedicated;
    let mut retired: bool = __destructured__1_.retired;
    crate::std_core_deque::drain::<crate::std_runtime::TaskRun, ()>(&(), tasks, &mut |mut __leff0_, mut t| {
        crate::std_runtime::drop_task_run(t)
    });
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToActor {
    pub addr: i32,
}

impl crate::wire::__Wire_ for ToActor {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.addr, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            addr: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToWaiter {
    pub wid: i32,
}

impl crate::wire::__Wire_ for ToWaiter {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.wid, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            wid: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub struct ToTask {
    pub pool: i32,
    pub body: crate::std_runtime::Body,
}

impl std::fmt::Debug for ToTask {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ToTask")
            .field("pool", &self.pool)
            .field("body", &"<opaque>")
            .finish()
    }
}

pub fn drop_to_task(mut t: crate::std_runtime::ToTask) {
    let mut __destructured__1_: crate::std_runtime::ToTask = t;
    let mut pool: i32 = __destructured__1_.pool;
    let mut body: crate::std_runtime::Body = __destructured__1_.body;
    crate::std_runtime::drop_body_platform_(body);
}

pub struct Token {
    pub target: crate::unions::Union3_<crate::std_runtime::ToActor, crate::std_runtime::ToWaiter, crate::std_runtime::ToTask>,
    pub slot: i64,
    pub tracked: bool,
}

impl std::fmt::Debug for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Token")
            .field("target", &"<opaque>")
            .field("slot", &self.slot)
            .field("tracked", &self.tracked)
            .finish()
    }
}

pub fn drop_token(mut t: crate::std_runtime::Token) {
    crate::std_runtime::answer(t, crate::std_runtime::erase_platform_::<i32>(0i32));
}

pub struct WaiterMint {
    pub token: crate::std_runtime::Token,
    pub wid: i32,
}

impl std::fmt::Debug for WaiterMint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WaiterMint")
            .field("token", &"<opaque>")
            .field("wid", &self.wid)
            .finish()
    }
}

pub fn drop_waiter_mint(mut m: crate::std_runtime::WaiterMint) {
    let mut __destructured__1_: crate::std_runtime::WaiterMint = m;
    let mut token: crate::std_runtime::Token = __destructured__1_.token;
    let mut wid: i32 = __destructured__1_.wid;
    crate::std_runtime::drop_token(token);
}

pub struct RunActor {
    pub addr: i32,
    pub pool: i32,
    pub kind: i32,
    pub slot: i64,
    pub value: crate::std_runtime::Dyn,
    pub body: crate::std_runtime::Body,
}

impl std::fmt::Debug for RunActor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RunActor")
            .field("addr", &self.addr)
            .field("pool", &self.pool)
            .field("kind", &self.kind)
            .field("slot", &self.slot)
            .field("value", &"<opaque>")
            .field("body", &"<opaque>")
            .finish()
    }
}

pub struct RunTask {
    pub pool: i32,
    pub body: crate::std_runtime::Body,
    pub value: crate::std_runtime::Dyn,
}

impl std::fmt::Debug for RunTask {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RunTask")
            .field("pool", &self.pool)
            .field("body", &"<opaque>")
            .field("value", &"<opaque>")
            .finish()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Retire {
}

impl crate::wire::__Wire_ for Retire {
    fn __enc_(&self, out: &mut Vec<u8>) {
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
        })
    }
}

pub fn drop_run_actor(mut a: crate::std_runtime::RunActor) {
    let mut __destructured__1_: crate::std_runtime::RunActor = a;
    let mut addr: i32 = __destructured__1_.addr;
    let mut pool: i32 = __destructured__1_.pool;
    let mut kind: i32 = __destructured__1_.kind;
    let mut slot: i64 = __destructured__1_.slot;
    let mut value: crate::std_runtime::Dyn = __destructured__1_.value;
    let mut body: crate::std_runtime::Body = __destructured__1_.body;
    crate::std_runtime::drop_dyn_platform_(value);
    crate::std_runtime::drop_body_platform_(body);
}

pub fn drop_run_task(mut t: crate::std_runtime::RunTask) {
    let mut __destructured__1_: crate::std_runtime::RunTask = t;
    let mut pool: i32 = __destructured__1_.pool;
    let mut body: crate::std_runtime::Body = __destructured__1_.body;
    let mut value: crate::std_runtime::Dyn = __destructured__1_.value;
    crate::std_runtime::drop_body_platform_(body);
    crate::std_runtime::drop_dyn_platform_(value);
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sent {
}

impl crate::wire::__Wire_ for Sent {
    fn __enc_(&self, out: &mut Vec<u8>) {
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Dead {
}

impl crate::wire::__Wire_ for Dead {
    fn __enc_(&self, out: &mut Vec<u8>) {
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
        })
    }
}

pub struct Full {
    pub msg: crate::std_runtime::Dyn,
}

impl std::fmt::Debug for Full {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Full")
            .field("msg", &"<opaque>")
            .finish()
    }
}

pub struct Remote {
    pub msg: crate::std_runtime::Dyn,
}

impl std::fmt::Debug for Remote {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Remote")
            .field("msg", &"<opaque>")
            .finish()
    }
}

pub fn drop_remote(mut r: crate::std_runtime::Remote) {
    let mut __destructured__1_: crate::std_runtime::Remote = r;
    let mut msg: crate::std_runtime::Dyn = __destructured__1_.msg;
    crate::std_runtime::drop_dyn_platform_(msg);
}

pub fn drop_full(mut f: crate::std_runtime::Full) {
    let mut __destructured__1_: crate::std_runtime::Full = f;
    let mut msg: crate::std_runtime::Dyn = __destructured__1_.msg;
    crate::std_runtime::drop_dyn_platform_(msg);
}

pub struct IdleHook {
    pub pool: i32,
    pub token: crate::std_runtime::Token,
}

impl std::fmt::Debug for IdleHook {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("IdleHook")
            .field("pool", &self.pool)
            .field("token", &"<opaque>")
            .finish()
    }
}

pub fn drop_idle_hook(mut h: crate::std_runtime::IdleHook) {
    let mut __destructured__1_: crate::std_runtime::IdleHook = h;
    let mut pool: i32 = __destructured__1_.pool;
    let mut token: crate::std_runtime::Token = __destructured__1_.token;
    crate::std_runtime::drop_token(token);
}

pub struct Got {
    pub value: crate::std_runtime::Dyn,
}

impl std::fmt::Debug for Got {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Got")
            .field("value", &"<opaque>")
            .finish()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sleep {
}

impl crate::wire::__Wire_ for Sleep {
    fn __enc_(&self, out: &mut Vec<u8>) {
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Again {
}

impl crate::wire::__Wire_ for Again {
    fn __enc_(&self, out: &mut Vec<u8>) {
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stuck {
    pub report: String,
}

impl crate::wire::__Wire_ for Stuck {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.report, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            report: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn drop_got(mut g: crate::std_runtime::Got) {
    let mut __destructured__1_: crate::std_runtime::Got = g;
    let mut value: crate::std_runtime::Dyn = __destructured__1_.value;
    crate::std_runtime::drop_dyn_platform_(value);
}

pub trait __Stateless_SchedTable_: Send + Sync {
    fn new_pool(&self, sink: i32, dedicated: bool) -> i32;
    fn new_actor(&self, pool: i32, bound: i32, body: crate::std_runtime::Body) -> i32;
    fn enqueue(&self, addr: i32, msg: crate::std_runtime::Dyn, waiter: crate::std_runtime::Parker) -> crate::unions::Union4_<crate::std_runtime::Sent, crate::std_runtime::Dead, crate::std_runtime::Full, crate::std_runtime::Remote>;
    fn set_proxy(&self, addr: i32);
    fn enqueue_remote(&self, addr: i32, msg: crate::std_runtime::Dyn, from: i64) -> bool;
    fn kill(&self, addr: i32, reason: String);
    fn mint_actor(&self, addr: i32, gated: bool) -> crate::std_runtime::Token;
    fn mint_task(&self, pool: i32, body: crate::std_runtime::Body) -> crate::std_runtime::Token;
    fn mint_waiter(&self, pool: i32) -> crate::std_runtime::WaiterMint;
    fn deliver(&self, t: crate::std_runtime::Token, value: crate::std_runtime::Dyn);
    fn watch_actor(&self, addr: i32, t: crate::std_runtime::Token);
    fn idle_hook(&self, pool: i32, t: crate::std_runtime::Token);
    fn next_work(&self, pool: i32, idle: crate::std_runtime::Parker) -> Option<crate::unions::Union3_<crate::std_runtime::RunActor, crate::std_runtime::RunTask, crate::std_runtime::Retire>>;
    fn retired_workers(&self) -> i32;
    fn waiter_records(&self) -> i32;
    fn wait_step(&self, wid: i32, pool: i32, own: i32, frame: i32, me: crate::std_runtime::Parker) -> crate::unions::Union6_<crate::std_runtime::Got, crate::std_runtime::RunActor, crate::std_runtime::RunTask, crate::std_runtime::Sleep, crate::std_runtime::Again, crate::std_runtime::Stuck>;
    fn finish(&self, addr: i32, body: crate::std_runtime::Body, fault: Option<String>);
    fn task_done(&self, pool: i32, fault: Option<String>);
    fn pool_of_actor(&self, addr: i32) -> i32;
    fn pool_of_waiter(&self, wid: i32) -> i32;
    fn external(&self, delta: i32);
    fn room(&self, addr: i32) -> i32;
    fn is_dead(&self, addr: i32) -> bool;
    fn queued(&self, addr: i32) -> i32;
    fn go_virtual(&self, seed: i64);
    fn is_virtual(&self) -> bool;
    fn virtual_now(&self) -> i64;
    fn advance_to(&self, at: i64);
    fn random_bits(&self) -> i64;
    fn random_unit(&self) -> f64;
    fn clock_hook(&self, t: crate::std_runtime::Token);
    fn virtual_work(&self, own: i32) -> Option<crate::unions::Union2_<crate::std_runtime::RunActor, crate::std_runtime::RunTask>>;
}

pub trait __Stateful_SchedTable_: Send {
    fn new_pool(&mut self, sink: i32, dedicated: bool) -> i32;
    fn new_actor(&mut self, pool: i32, bound: i32, body: crate::std_runtime::Body) -> i32;
    fn enqueue(&mut self, addr: i32, msg: crate::std_runtime::Dyn, waiter: crate::std_runtime::Parker) -> crate::unions::Union4_<crate::std_runtime::Sent, crate::std_runtime::Dead, crate::std_runtime::Full, crate::std_runtime::Remote>;
    fn set_proxy(&mut self, addr: i32);
    fn enqueue_remote(&mut self, addr: i32, msg: crate::std_runtime::Dyn, from: i64) -> bool;
    fn kill(&mut self, addr: i32, reason: String);
    fn mint_actor(&mut self, addr: i32, gated: bool) -> crate::std_runtime::Token;
    fn mint_task(&mut self, pool: i32, body: crate::std_runtime::Body) -> crate::std_runtime::Token;
    fn mint_waiter(&mut self, pool: i32) -> crate::std_runtime::WaiterMint;
    fn deliver(&mut self, t: crate::std_runtime::Token, value: crate::std_runtime::Dyn);
    fn watch_actor(&mut self, addr: i32, t: crate::std_runtime::Token);
    fn idle_hook(&mut self, pool: i32, t: crate::std_runtime::Token);
    fn next_work(&mut self, pool: i32, idle: crate::std_runtime::Parker) -> Option<crate::unions::Union3_<crate::std_runtime::RunActor, crate::std_runtime::RunTask, crate::std_runtime::Retire>>;
    fn retired_workers(&mut self) -> i32;
    fn waiter_records(&mut self) -> i32;
    fn wait_step(&mut self, wid: i32, pool: i32, own: i32, frame: i32, me: crate::std_runtime::Parker) -> crate::unions::Union6_<crate::std_runtime::Got, crate::std_runtime::RunActor, crate::std_runtime::RunTask, crate::std_runtime::Sleep, crate::std_runtime::Again, crate::std_runtime::Stuck>;
    fn finish(&mut self, addr: i32, body: crate::std_runtime::Body, fault: Option<String>);
    fn task_done(&mut self, pool: i32, fault: Option<String>);
    fn pool_of_actor(&mut self, addr: i32) -> i32;
    fn pool_of_waiter(&mut self, wid: i32) -> i32;
    fn external(&mut self, delta: i32);
    fn room(&mut self, addr: i32) -> i32;
    fn is_dead(&mut self, addr: i32) -> bool;
    fn queued(&mut self, addr: i32) -> i32;
    fn go_virtual(&mut self, seed: i64);
    fn is_virtual(&mut self) -> bool;
    fn virtual_now(&mut self) -> i64;
    fn advance_to(&mut self, at: i64);
    fn random_bits(&mut self) -> i64;
    fn random_unit(&mut self) -> f64;
    fn clock_hook(&mut self, t: crate::std_runtime::Token);
    fn virtual_work(&mut self, own: i32) -> Option<crate::unions::Union2_<crate::std_runtime::RunActor, crate::std_runtime::RunTask>>;
}

pub struct SchedTable {
    inner: __Inner_SchedTable_,
}

pub enum __Inner_SchedTable_ {
    Shared(std::sync::Arc<dyn __Stateless_SchedTable_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_SchedTable_>>),
}

impl Clone for SchedTable {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_SchedTable_::Shared(h) => __Inner_SchedTable_::Shared(h.clone()),
            __Inner_SchedTable_::Locked(h) => __Inner_SchedTable_::Locked(h.clone()),
        } }
    }
}

impl SchedTable {
    pub fn shared<__H_: __Stateless_SchedTable_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_SchedTable_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_SchedTable_>) -> Self {
        Self { inner: __Inner_SchedTable_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_SchedTable_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_SchedTable_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_SchedTable_>>) -> Self {
        Self { inner: __Inner_SchedTable_::Locked(inner) }
    }
    pub fn new_pool(&self, sink: i32, dedicated: bool) -> i32 {
        match &self.inner {
            __Inner_SchedTable_::Shared(h) => h.new_pool(sink, dedicated),
            __Inner_SchedTable_::Locked(h) => h.lock().unwrap().new_pool(sink, dedicated),
        }
    }
    pub fn new_actor(&self, pool: i32, bound: i32, body: crate::std_runtime::Body) -> i32 {
        match &self.inner {
            __Inner_SchedTable_::Shared(h) => h.new_actor(pool, bound, body),
            __Inner_SchedTable_::Locked(h) => h.lock().unwrap().new_actor(pool, bound, body),
        }
    }
    pub fn enqueue(&self, addr: i32, msg: crate::std_runtime::Dyn, waiter: crate::std_runtime::Parker) -> crate::unions::Union4_<crate::std_runtime::Sent, crate::std_runtime::Dead, crate::std_runtime::Full, crate::std_runtime::Remote> {
        match &self.inner {
            __Inner_SchedTable_::Shared(h) => h.enqueue(addr, msg, waiter),
            __Inner_SchedTable_::Locked(h) => h.lock().unwrap().enqueue(addr, msg, waiter),
        }
    }
    pub fn set_proxy(&self, addr: i32) {
        match &self.inner {
            __Inner_SchedTable_::Shared(h) => h.set_proxy(addr),
            __Inner_SchedTable_::Locked(h) => h.lock().unwrap().set_proxy(addr),
        }
    }
    pub fn enqueue_remote(&self, addr: i32, msg: crate::std_runtime::Dyn, from: i64) -> bool {
        match &self.inner {
            __Inner_SchedTable_::Shared(h) => h.enqueue_remote(addr, msg, from),
            __Inner_SchedTable_::Locked(h) => h.lock().unwrap().enqueue_remote(addr, msg, from),
        }
    }
    pub fn kill(&self, addr: i32, reason: String) {
        match &self.inner {
            __Inner_SchedTable_::Shared(h) => h.kill(addr, reason),
            __Inner_SchedTable_::Locked(h) => h.lock().unwrap().kill(addr, reason),
        }
    }
    pub fn mint_actor(&self, addr: i32, gated: bool) -> crate::std_runtime::Token {
        match &self.inner {
            __Inner_SchedTable_::Shared(h) => h.mint_actor(addr, gated),
            __Inner_SchedTable_::Locked(h) => h.lock().unwrap().mint_actor(addr, gated),
        }
    }
    pub fn mint_task(&self, pool: i32, body: crate::std_runtime::Body) -> crate::std_runtime::Token {
        match &self.inner {
            __Inner_SchedTable_::Shared(h) => h.mint_task(pool, body),
            __Inner_SchedTable_::Locked(h) => h.lock().unwrap().mint_task(pool, body),
        }
    }
    pub fn mint_waiter(&self, pool: i32) -> crate::std_runtime::WaiterMint {
        match &self.inner {
            __Inner_SchedTable_::Shared(h) => h.mint_waiter(pool),
            __Inner_SchedTable_::Locked(h) => h.lock().unwrap().mint_waiter(pool),
        }
    }
    pub fn deliver(&self, t: crate::std_runtime::Token, value: crate::std_runtime::Dyn) {
        match &self.inner {
            __Inner_SchedTable_::Shared(h) => h.deliver(t, value),
            __Inner_SchedTable_::Locked(h) => h.lock().unwrap().deliver(t, value),
        }
    }
    pub fn watch_actor(&self, addr: i32, t: crate::std_runtime::Token) {
        match &self.inner {
            __Inner_SchedTable_::Shared(h) => h.watch_actor(addr, t),
            __Inner_SchedTable_::Locked(h) => h.lock().unwrap().watch_actor(addr, t),
        }
    }
    pub fn idle_hook(&self, pool: i32, t: crate::std_runtime::Token) {
        match &self.inner {
            __Inner_SchedTable_::Shared(h) => h.idle_hook(pool, t),
            __Inner_SchedTable_::Locked(h) => h.lock().unwrap().idle_hook(pool, t),
        }
    }
    pub fn next_work(&self, pool: i32, idle: crate::std_runtime::Parker) -> Option<crate::unions::Union3_<crate::std_runtime::RunActor, crate::std_runtime::RunTask, crate::std_runtime::Retire>> {
        match &self.inner {
            __Inner_SchedTable_::Shared(h) => h.next_work(pool, idle),
            __Inner_SchedTable_::Locked(h) => h.lock().unwrap().next_work(pool, idle),
        }
    }
    pub fn retired_workers(&self) -> i32 {
        match &self.inner {
            __Inner_SchedTable_::Shared(h) => h.retired_workers(),
            __Inner_SchedTable_::Locked(h) => h.lock().unwrap().retired_workers(),
        }
    }
    pub fn waiter_records(&self) -> i32 {
        match &self.inner {
            __Inner_SchedTable_::Shared(h) => h.waiter_records(),
            __Inner_SchedTable_::Locked(h) => h.lock().unwrap().waiter_records(),
        }
    }
    pub fn wait_step(&self, wid: i32, pool: i32, own: i32, frame: i32, me: crate::std_runtime::Parker) -> crate::unions::Union6_<crate::std_runtime::Got, crate::std_runtime::RunActor, crate::std_runtime::RunTask, crate::std_runtime::Sleep, crate::std_runtime::Again, crate::std_runtime::Stuck> {
        match &self.inner {
            __Inner_SchedTable_::Shared(h) => h.wait_step(wid, pool, own, frame, me),
            __Inner_SchedTable_::Locked(h) => h.lock().unwrap().wait_step(wid, pool, own, frame, me),
        }
    }
    pub fn finish(&self, addr: i32, body: crate::std_runtime::Body, fault: Option<String>) {
        match &self.inner {
            __Inner_SchedTable_::Shared(h) => h.finish(addr, body, fault),
            __Inner_SchedTable_::Locked(h) => h.lock().unwrap().finish(addr, body, fault),
        }
    }
    pub fn task_done(&self, pool: i32, fault: Option<String>) {
        match &self.inner {
            __Inner_SchedTable_::Shared(h) => h.task_done(pool, fault),
            __Inner_SchedTable_::Locked(h) => h.lock().unwrap().task_done(pool, fault),
        }
    }
    pub fn pool_of_actor(&self, addr: i32) -> i32 {
        match &self.inner {
            __Inner_SchedTable_::Shared(h) => h.pool_of_actor(addr),
            __Inner_SchedTable_::Locked(h) => h.lock().unwrap().pool_of_actor(addr),
        }
    }
    pub fn pool_of_waiter(&self, wid: i32) -> i32 {
        match &self.inner {
            __Inner_SchedTable_::Shared(h) => h.pool_of_waiter(wid),
            __Inner_SchedTable_::Locked(h) => h.lock().unwrap().pool_of_waiter(wid),
        }
    }
    pub fn external(&self, delta: i32) {
        match &self.inner {
            __Inner_SchedTable_::Shared(h) => h.external(delta),
            __Inner_SchedTable_::Locked(h) => h.lock().unwrap().external(delta),
        }
    }
    pub fn room(&self, addr: i32) -> i32 {
        match &self.inner {
            __Inner_SchedTable_::Shared(h) => h.room(addr),
            __Inner_SchedTable_::Locked(h) => h.lock().unwrap().room(addr),
        }
    }
    pub fn is_dead(&self, addr: i32) -> bool {
        match &self.inner {
            __Inner_SchedTable_::Shared(h) => h.is_dead(addr),
            __Inner_SchedTable_::Locked(h) => h.lock().unwrap().is_dead(addr),
        }
    }
    pub fn queued(&self, addr: i32) -> i32 {
        match &self.inner {
            __Inner_SchedTable_::Shared(h) => h.queued(addr),
            __Inner_SchedTable_::Locked(h) => h.lock().unwrap().queued(addr),
        }
    }
    pub fn go_virtual(&self, seed: i64) {
        match &self.inner {
            __Inner_SchedTable_::Shared(h) => h.go_virtual(seed),
            __Inner_SchedTable_::Locked(h) => h.lock().unwrap().go_virtual(seed),
        }
    }
    pub fn is_virtual(&self) -> bool {
        match &self.inner {
            __Inner_SchedTable_::Shared(h) => h.is_virtual(),
            __Inner_SchedTable_::Locked(h) => h.lock().unwrap().is_virtual(),
        }
    }
    pub fn virtual_now(&self) -> i64 {
        match &self.inner {
            __Inner_SchedTable_::Shared(h) => h.virtual_now(),
            __Inner_SchedTable_::Locked(h) => h.lock().unwrap().virtual_now(),
        }
    }
    pub fn advance_to(&self, at: i64) {
        match &self.inner {
            __Inner_SchedTable_::Shared(h) => h.advance_to(at),
            __Inner_SchedTable_::Locked(h) => h.lock().unwrap().advance_to(at),
        }
    }
    pub fn random_bits(&self) -> i64 {
        match &self.inner {
            __Inner_SchedTable_::Shared(h) => h.random_bits(),
            __Inner_SchedTable_::Locked(h) => h.lock().unwrap().random_bits(),
        }
    }
    pub fn random_unit(&self) -> f64 {
        match &self.inner {
            __Inner_SchedTable_::Shared(h) => h.random_unit(),
            __Inner_SchedTable_::Locked(h) => h.lock().unwrap().random_unit(),
        }
    }
    pub fn clock_hook(&self, t: crate::std_runtime::Token) {
        match &self.inner {
            __Inner_SchedTable_::Shared(h) => h.clock_hook(t),
            __Inner_SchedTable_::Locked(h) => h.lock().unwrap().clock_hook(t),
        }
    }
    pub fn virtual_work(&self, own: i32) -> Option<crate::unions::Union2_<crate::std_runtime::RunActor, crate::std_runtime::RunTask>> {
        match &self.inner {
            __Inner_SchedTable_::Shared(h) => h.virtual_work(own),
            __Inner_SchedTable_::Locked(h) => h.lock().unwrap().virtual_work(own),
        }
    }
}

pub struct Scheduler {
    actors: Vec<crate::std_runtime::ActorRec>,
    waiters: Vec<crate::std_runtime::WaiterRec>,
    free_waiters: Vec<i32>,
    pools: Vec<crate::std_runtime::PoolRec>,
    idle_hooks: Vec<crate::std_runtime::IdleHook>,
    next_slot: i64,
    active: i32,
    parked_frames: i32,
    main_waits: i32,
    externals: i32,
    retired: i32,
    virtual_mode: bool,
    vnow: i64,
    rng: i64,
    rng_seeded: bool,
    clock_hooks: Vec<crate::std_runtime::Token>,
}

impl Scheduler {
    pub fn new() -> Self {
        let mut __s_ = Self {
            actors: vec![],
            waiters: vec![],
            free_waiters: vec![],
            pools: vec![],
            idle_hooks: vec![],
            next_slot: 0i64,
            active: 0i32,
            parked_frames: 0i32,
            main_waits: 0i32,
            externals: 0i32,
            retired: 0i32,
            virtual_mode: false,
            vnow: 0i64,
            rng: 1i64,
            rng_seeded: false,
            clock_hooks: vec![]
        };
        __s_.init();
        __s_
    }
    fn init(&mut self) {
        crate::std_core_list::add_platform_::<crate::std_runtime::PoolRec>(&mut self.pools, crate::std_runtime::PoolRec { idle: vec![], tasks: crate::std_core_deque::mut_deque_of::<crate::std_runtime::TaskRun>(), ready: crate::std_core_deque::mut_deque_of::<i32>(), sink: i32::wrapping_neg(1i32), owed: 0i32, dedicated: false, retired: false });
    }
}

impl crate::std_runtime::__Stateful_SchedTable_ for Scheduler {
    fn new_pool(&mut self, sink: i32, dedicated: bool) -> i32 {
        crate::std_core_list::add_platform_::<crate::std_runtime::PoolRec>(&mut self.pools, crate::std_runtime::PoolRec { idle: vec![], tasks: crate::std_core_deque::mut_deque_of::<crate::std_runtime::TaskRun>(), ready: crate::std_core_deque::mut_deque_of::<i32>(), sink: sink, owed: 0i32, dedicated: dedicated, retired: false });
        return i32::wrapping_sub(crate::std_core_list::size_platform_::<crate::std_runtime::PoolRec>(&self.pools), 1i32);
    }
    fn new_actor(&mut self, pool: i32, bound: i32, body: crate::std_runtime::Body) -> i32 {
        crate::std_core_list::add_platform_::<crate::std_runtime::ActorRec>(&mut self.actors, crate::std_runtime::ActorRec { body: crate::std_runtime::slot_of_platform_::<crate::std_runtime::Body>(body), pool: pool, bound: bound, queue: crate::std_core_deque::mut_deque_of::<crate::unions::Union3_<crate::std_runtime::Delivered, crate::std_runtime::Answered, crate::std_runtime::Reported>>(), slots: crate::std_core_deque::mut_deque_of::<i64>(), user_len: 0i32, gate: None, running: false, dead: false, exit_reason: String::from(""), blocked: vec![], watchers: vec![], owed: 0i32, ready: false, proxy: false });
        return i32::wrapping_sub(crate::std_core_list::size_platform_::<crate::std_runtime::ActorRec>(&self.actors), 1i32);
    }
    fn enqueue(&mut self, addr: i32, msg: crate::std_runtime::Dyn, waiter: crate::std_runtime::Parker) -> crate::unions::Union4_<crate::std_runtime::Sent, crate::std_runtime::Dead, crate::std_runtime::Full, crate::std_runtime::Remote> {
        if ((addr < 0i32) || (addr >= crate::std_core_list::size_platform_::<crate::std_runtime::ActorRec>(&self.actors))) {
            crate::std_runtime::drop_dyn_platform_(msg);
            return crate::unions::Union4_::U2(crate::std_runtime::Dead {});
        };
        let __h1__: usize = crate::std_core_list::at_platform_(&self.actors, addr).expect("salvo: value is absent at std.runtime:884:37");
        if self.actors[__h1__].dead {
            crate::std_runtime::drop_dyn_platform_(msg);
            return crate::unions::Union4_::U2(crate::std_runtime::Dead {});
        };
        if self.actors[__h1__].proxy {
            return crate::unions::Union4_::U4(crate::std_runtime::Remote { msg: msg });
        };
        if (self.actors[__h1__].user_len >= self.actors[__h1__].bound) {
            crate::std_core_list::add_platform_::<crate::std_runtime::Parker>(&mut self.actors[__h1__].blocked, waiter);
            return crate::unions::Union4_::U3(crate::std_runtime::Full { msg: msg });
        };
        let mut e: crate::unions::Union3_<crate::std_runtime::Delivered, crate::std_runtime::Answered, crate::std_runtime::Reported> = crate::unions::Union3_::U1(crate::std_runtime::Delivered { msg: msg, from: ((i32::wrapping_neg(1i32)) as i64) });
        crate::std_core_deque::add_last_platform_::<crate::unions::Union3_<crate::std_runtime::Delivered, crate::std_runtime::Answered, crate::std_runtime::Reported>>(&mut self.actors[__h1__].queue, e);
        crate::std_core_deque::add_last_platform_::<i64>(&mut self.actors[__h1__].slots, ((i32::wrapping_neg(1i32)) as i64));
        self.actors[__h1__].user_len = i32::wrapping_add(self.actors[__h1__].user_len, 1i32);
        if crate::std_runtime::mark_ready(&mut self.actors[__h1__], &mut self.pools, addr) {
            let mut pool: i32 = self.actors[__h1__].pool;
            crate::std_runtime::wake_pool(&mut self.pools, pool);
        };
        return crate::unions::Union4_::U1(crate::std_runtime::Sent {});
    }
    fn set_proxy(&mut self, addr: i32) {
        let __h1__: usize = crate::std_core_list::at_platform_(&self.actors, addr).expect("salvo: value is absent at std.runtime:1160:37");
        self.actors[__h1__].proxy = true;
    }
    fn enqueue_remote(&mut self, addr: i32, msg: crate::std_runtime::Dyn, from: i64) -> bool {
        if ((addr < 0i32) || (addr >= crate::std_core_list::size_platform_::<crate::std_runtime::ActorRec>(&self.actors))) {
            crate::std_runtime::drop_dyn_platform_(msg);
            return false;
        };
        let __h1__: usize = crate::std_core_list::at_platform_(&self.actors, addr).expect("salvo: value is absent at std.runtime:912:37");
        if self.actors[__h1__].dead {
            crate::std_runtime::drop_dyn_platform_(msg);
            return false;
        };
        let mut e: crate::unions::Union3_<crate::std_runtime::Delivered, crate::std_runtime::Answered, crate::std_runtime::Reported> = crate::unions::Union3_::U1(crate::std_runtime::Delivered { msg: msg, from: from });
        crate::std_core_deque::add_last_platform_::<crate::unions::Union3_<crate::std_runtime::Delivered, crate::std_runtime::Answered, crate::std_runtime::Reported>>(&mut self.actors[__h1__].queue, e);
        crate::std_core_deque::add_last_platform_::<i64>(&mut self.actors[__h1__].slots, ((i32::wrapping_neg(1i32)) as i64));
        self.actors[__h1__].user_len = i32::wrapping_add(self.actors[__h1__].user_len, 1i32);
        if crate::std_runtime::mark_ready(&mut self.actors[__h1__], &mut self.pools, addr) {
            let mut pool: i32 = self.actors[__h1__].pool;
            crate::std_runtime::wake_pool(&mut self.pools, pool);
        };
        return true;
    }
    fn kill(&mut self, addr: i32, reason: String) {
        let __h1__: usize = crate::std_core_list::at_platform_(&self.actors, addr).expect("salvo: value is absent at std.runtime:929:37");
        if self.actors[__h1__].dead {
            return;
        };
        self.actors[__h1__].dead = true;
        self.actors[__h1__].exit_reason = (reason).clone();
        loop {
            let mut __subject__2_: Option<crate::std_runtime::Parker> = crate::std_core_list::remove_first_platform_::<crate::std_runtime::Parker>(&mut self.actors[__h1__].blocked);
            if !(__subject__2_.is_some()) {
                break;
            };
            let mut b = __subject__2_.as_ref().unwrap();
            crate::std_runtime::unpark_platform_(b);
        }
        let mut watchers: Vec<crate::std_runtime::Token> = vec![];
        loop {
            let mut __subject__3_: Option<crate::std_runtime::Token> = crate::std_core_list::remove_first_platform_::<crate::std_runtime::Token>(&mut self.actors[__h1__].watchers);
            if !(__subject__3_.is_some()) {
                break;
            };
            let mut t = __subject__3_.unwrap();
            crate::std_core_list::add_platform_::<crate::std_runtime::Token>(&mut watchers, t);
        }
        loop {
            let mut __subject__4_: Option<crate::std_runtime::Token> = crate::std_core_list::remove_first_platform_::<crate::std_runtime::Token>(&mut watchers);
            if !(__subject__4_.is_some()) {
                break;
            };
            let mut t = __subject__4_.unwrap();
            crate::std_runtime::deliver_to(&mut self.actors, &mut self.waiters, &mut self.pools, t, crate::std_runtime::erase_platform_::<crate::std_core_actor::Exit>(crate::std_core_actor::Exit { reason: (reason).clone() }));
        }
        crate::std_core_list::drain::<crate::std_runtime::Token, ()>(&(), watchers, &mut |mut __leff0_, mut t| {
            crate::std_runtime::drop_token(t)
        });
    }
    fn mint_actor(&mut self, addr: i32, gated: bool) -> crate::std_runtime::Token {
        self.next_slot = i64::wrapping_add(self.next_slot, 1i64);
        let mut slot: i64 = self.next_slot;
        let __h1__: usize = crate::std_core_list::at_platform_(&self.actors, addr).expect("salvo: value is absent at std.runtime:951:37");
        if gated {
            self.actors[__h1__].gate = Some(slot);
        };
        self.actors[__h1__].owed = i32::wrapping_add(self.actors[__h1__].owed, 1i32);
        return crate::std_runtime::Token { target: crate::unions::Union3_::U1(crate::std_runtime::ToActor { addr: addr }), slot: slot, tracked: true };
    }
    fn mint_task(&mut self, pool: i32, body: crate::std_runtime::Body) -> crate::std_runtime::Token {
        self.next_slot = i64::wrapping_add(self.next_slot, 1i64);
        let __h1__: usize = crate::std_core_list::at_platform_(&self.pools, pool).expect("salvo: value is absent at std.runtime:961:36");
        self.pools[__h1__].owed = i32::wrapping_add(self.pools[__h1__].owed, 1i32);
        return crate::std_runtime::Token { target: crate::unions::Union3_::U3(crate::std_runtime::ToTask { pool: pool, body: body }), slot: self.next_slot, tracked: true };
    }
    fn mint_waiter(&mut self, pool: i32) -> crate::std_runtime::WaiterMint {
        let __h1__: usize = crate::std_core_list::at_platform_(&self.pools, pool).expect("salvo: value is absent at std.runtime:967:36");
        self.pools[__h1__].owed = i32::wrapping_add(self.pools[__h1__].owed, 1i32);
        self.next_slot = i64::wrapping_add(self.next_slot, 1i64);
        let mut wid: i32 = crate::std_runtime::reuse_waiter(&mut self.waiters, &mut self.free_waiters, pool, self.next_slot);
        let mut t: crate::std_runtime::Token = crate::std_runtime::Token { target: crate::unions::Union3_::U2(crate::std_runtime::ToWaiter { wid: wid }), slot: self.next_slot, tracked: true };
        return crate::std_runtime::WaiterMint { token: t, wid: wid };
    }
    fn deliver(&mut self, t: crate::std_runtime::Token, value: crate::std_runtime::Dyn) {
        crate::std_runtime::deliver_to(&mut self.actors, &mut self.waiters, &mut self.pools, t, value);
    }
    fn watch_actor(&mut self, addr: i32, t: crate::std_runtime::Token) {
        let mut watch: crate::std_runtime::Token = crate::std_runtime::untrack(&mut self.actors, &mut self.waiters, &mut self.pools, t);
        let __h1__: usize = crate::std_core_list::at_platform_(&self.actors, addr).expect("salvo: value is absent at std.runtime:981:37");
        if self.actors[__h1__].dead {
            let mut reason: String = (self.actors[__h1__].exit_reason).clone();
            crate::std_runtime::deliver_to(&mut self.actors, &mut self.waiters, &mut self.pools, watch, crate::std_runtime::erase_platform_::<crate::std_core_actor::Exit>(crate::std_core_actor::Exit { reason: reason }));
            return;
        };
        crate::std_core_list::add_platform_::<crate::std_runtime::Token>(&mut self.actors[__h1__].watchers, watch);
    }
    fn idle_hook(&mut self, pool: i32, t: crate::std_runtime::Token) {
        let mut hook: crate::std_runtime::Token = crate::std_runtime::untrack(&mut self.actors, &mut self.waiters, &mut self.pools, t);
        crate::std_core_list::add_platform_::<crate::std_runtime::IdleHook>(&mut self.idle_hooks, crate::std_runtime::IdleHook { pool: pool, token: hook });
        crate::std_runtime::wake_all_pools(&mut self.pools);
    }
    fn next_work(&mut self, pool: i32, idle: crate::std_runtime::Parker) -> Option<crate::unions::Union3_<crate::std_runtime::RunActor, crate::std_runtime::RunTask, crate::std_runtime::Retire>> {
        if {
            let mut __proj__2_: &crate::std_runtime::PoolRec = {
                let mut __pick8_: Option<&crate::std_runtime::PoolRec> = crate::std_core_list::get_platform_::<crate::std_runtime::PoolRec>(&self.pools, pool);
                if __pick8_.is_some() {
                    let mut __pick8__1_ = __pick8_.unwrap();
                    __pick8__1_
                } else {
                    panic!("salvo: unreachable at std.runtime:1001:33")
                }
            };
            __proj__2_.retired
        } {
            self.retired = i32::wrapping_add(self.retired, 1i32);
            return Some(crate::unions::Union3_::U3(crate::std_runtime::Retire {}));
        };
        let mut w: Option<crate::unions::Union2_<crate::std_runtime::RunActor, crate::std_runtime::RunTask>> = crate::std_runtime::take_work(&mut self.actors, &mut self.pools, pool, i32::wrapping_neg(1i32));
        if matches!(w, Some(crate::unions::Union2_::U1(_))) {
            let mut ra = match w { Some(crate::unions::Union2_::U1(__v_)) => __v_, _ => unreachable!() };
            self.active = i32::wrapping_add(self.active, 1i32);
            return Some(crate::unions::Union3_::U1(ra));
        };
        if matches!(w, Some(crate::unions::Union2_::U2(_))) {
            let mut rt = match w { Some(crate::unions::Union2_::U2(__v_)) => __v_, _ => unreachable!() };
            self.active = i32::wrapping_add(self.active, 1i32);
            return Some(crate::unions::Union3_::U2(rt));
        };
        let __h1__: usize = crate::std_core_list::at_platform_(&self.pools, pool).expect("salvo: value is absent at std.runtime:1014:36");
        crate::std_core_list::add_platform_::<crate::std_runtime::Parker>(&mut self.pools[__h1__].idle, idle);
        if ((self.active == self.parked_frames) && crate::std_runtime::quiet(&mut self.actors, &mut self.waiters, &mut self.pools, self.externals)) {
            if (!((crate::std_core_list::size_platform_::<crate::std_runtime::IdleHook>(&self.idle_hooks) == 0i32)) && (self.active == 0i32)) {
                crate::std_runtime::fire_idle(&mut self.actors, &mut self.waiters, &mut self.pools, &mut self.idle_hooks);
            };
            crate::std_runtime::wake_waiters(&mut self.waiters);
        };
        return None;
    }
    fn retired_workers(&mut self) -> i32 {
        return self.retired;
    }
    fn waiter_records(&mut self) -> i32 {
        return crate::std_core_list::size_platform_::<crate::std_runtime::WaiterRec>(&self.waiters);
    }
    fn wait_step(&mut self, wid: i32, pool: i32, own: i32, frame: i32, me: crate::std_runtime::Parker) -> crate::unions::Union6_<crate::std_runtime::Got, crate::std_runtime::RunActor, crate::std_runtime::RunTask, crate::std_runtime::Sleep, crate::std_runtime::Again, crate::std_runtime::Stuck> {
        let __h1__: usize = crate::std_core_list::at_platform_(&self.waiters, wid).expect("salvo: value is absent at std.runtime:1035:37");
        if (self.waiters[__h1__].waiting == 0i32) {
            self.waiters[__h1__].waiting = frame;
            self.waiters[__h1__].waiting_actor = own;
            if (frame == 1i32) {
                self.parked_frames = i32::wrapping_add(self.parked_frames, 1i32);
            } else {
                self.main_waits = i32::wrapping_add(self.main_waits, 1i32);
            };
        };
        let mut got: Option<crate::std_runtime::Dyn> = crate::std_runtime::slot_take_platform_::<crate::std_runtime::Dyn>(&mut self.waiters[__h1__].value);
        if got.is_some() {
            let mut v = got.unwrap();
            self.waiters[__h1__].filled = false;
            self.waiters[__h1__].parker = None;
            if (self.waiters[__h1__].waiting == 1i32) {
                self.parked_frames = i32::wrapping_sub(self.parked_frames, 1i32);
            } else {
                self.main_waits = i32::wrapping_sub(self.main_waits, 1i32);
            };
            self.waiters[__h1__].waiting = 0i32;
            self.waiters[__h1__].waiting_actor = i32::wrapping_neg(1i32);
            crate::std_core_list::add_platform_::<i32>(&mut self.free_waiters, wid);
            crate::std_runtime::wake_pool(&mut self.pools, pool);
            return crate::unions::Union6_::U1(crate::std_runtime::Got { value: v });
        };
        let mut work: Option<crate::unions::Union2_<crate::std_runtime::RunActor, crate::std_runtime::RunTask>> = crate::std_runtime::take_for(&mut self.actors, &mut self.pools, pool, own, self.virtual_mode);
        if matches!(work, Some(crate::unions::Union2_::U1(_))) {
            let mut ra = match work { Some(crate::unions::Union2_::U1(__v_)) => __v_, _ => unreachable!() };
            self.active = i32::wrapping_add(self.active, 1i32);
            return crate::unions::Union6_::U2(ra);
        };
        if matches!(work, Some(crate::unions::Union2_::U2(_))) {
            let mut rt = match work { Some(crate::unions::Union2_::U2(__v_)) => __v_, _ => unreachable!() };
            self.active = i32::wrapping_add(self.active, 1i32);
            return crate::unions::Union6_::U3(rt);
        };
        let mut q: bool = crate::std_runtime::quiet(&mut self.actors, &mut self.waiters, &mut self.pools, self.externals);
        if ((self.virtual_mode && (crate::std_core_list::size_platform_::<crate::std_runtime::Token>(&self.clock_hooks) > 0i32)) && q) {
            crate::std_runtime::fire_clock(&mut self.actors, &mut self.waiters, &mut self.pools, &mut self.clock_hooks);
            return crate::unions::Union6_::U5(crate::std_runtime::Again {});
        };
        if ((!((crate::std_core_list::size_platform_::<crate::std_runtime::IdleHook>(&self.idle_hooks) == 0i32)) && (self.active == 0i32)) && q) {
            crate::std_runtime::fire_idle(&mut self.actors, &mut self.waiters, &mut self.pools, &mut self.idle_hooks);
            return crate::unions::Union6_::U5(crate::std_runtime::Again {});
        };
        if (self.virtual_mode || (((self.active == self.parked_frames) && (self.main_waits > 0i32)) && q)) {
            return crate::unions::Union6_::U6(crate::std_runtime::Stuck { report: crate::std_runtime::deadlock_report(&mut self.actors, &mut self.waiters, own) });
        };
        let __h2__: usize = crate::std_core_list::at_platform_(&self.waiters, wid).expect("salvo: value is absent at std.runtime:1094:42");
        self.waiters[__h2__].parker = Some((me).clone());
        let __h3__: usize = crate::std_core_list::at_platform_(&self.pools, pool).expect("salvo: value is absent at std.runtime:1096:36");
        crate::std_core_list::add_platform_::<crate::std_runtime::Parker>(&mut self.pools[__h3__].idle, me);
        return crate::unions::Union6_::U4(crate::std_runtime::Sleep {});
    }
    fn finish(&mut self, addr: i32, body: crate::std_runtime::Body, fault: Option<String>) {
        self.active = i32::wrapping_sub(self.active, 1i32);
        let __h1__: usize = crate::std_core_list::at_platform_(&self.actors, addr).expect("salvo: value is absent at std.runtime:1103:37");
        self.actors[__h1__].running = false;
        if fault.is_none() {
            crate::std_runtime::slot_put_platform_::<crate::std_runtime::Body>(&mut self.actors[__h1__].body, body);
            let mut _again: bool = crate::std_runtime::mark_ready(&mut self.actors[__h1__], &mut self.pools, addr);
            return;
        };
        crate::std_runtime::drop_body_platform_(body);
        let mut fault__2_ = fault.as_ref().unwrap();
        let mut reason: String = (fault__2_).clone();
        self.actors[__h1__].dead = true;
        self.actors[__h1__].exit_reason = (reason).clone();
        self.actors[__h1__].gate = None;
        self.actors[__h1__].user_len = 0i32;
        loop {
            if !((crate::std_core_deque::size_platform_::<crate::unions::Union3_<crate::std_runtime::Delivered, crate::std_runtime::Answered, crate::std_runtime::Reported>>(&self.actors[__h1__].queue) > 0i32)) {
                break;
            };
            let mut entry: Option<crate::unions::Union3_<crate::std_runtime::Delivered, crate::std_runtime::Answered, crate::std_runtime::Reported>> = crate::std_core_deque::remove_first_platform_::<crate::unions::Union3_<crate::std_runtime::Delivered, crate::std_runtime::Answered, crate::std_runtime::Reported>>(&mut self.actors[__h1__].queue);
            if !(!(entry.is_none())) { panic!("salvo: assertion failed at std.runtime:1120:13") };
            let mut entry__3_ = (match entry { Some(crate::unions::Union3_::U1(__v_)) => crate::unions::Union3_::U1(__v_), Some(crate::unions::Union3_::U2(__v_)) => crate::unions::Union3_::U2(__v_), Some(crate::unions::Union3_::U3(__v_)) => crate::unions::Union3_::U3(__v_), None => unreachable!("salvo: unreachable union arm"), #[allow(unreachable_patterns)] _ => unreachable!("salvo: unreachable union arm") });
            crate::std_runtime::drop_entry(entry__3_);
        }
        loop {
            if !((crate::std_core_deque::size_platform_::<i64>(&self.actors[__h1__].slots) > 0i32)) {
                break;
            };
            let mut _s: Option<i64> = crate::std_core_deque::remove_first_platform_::<i64>(&mut self.actors[__h1__].slots);
        }
        loop {
            let mut __subject__4_: Option<crate::std_runtime::Parker> = crate::std_core_list::remove_first_platform_::<crate::std_runtime::Parker>(&mut self.actors[__h1__].blocked);
            if !(__subject__4_.is_some()) {
                break;
            };
            let mut b = __subject__4_.as_ref().unwrap();
            crate::std_runtime::unpark_platform_(b);
        }
        let mut pool: i32 = self.actors[__h1__].pool;
        let mut watchers: Vec<crate::std_runtime::Token> = vec![];
        loop {
            let mut __subject__5_: Option<crate::std_runtime::Token> = crate::std_core_list::remove_first_platform_::<crate::std_runtime::Token>(&mut self.actors[__h1__].watchers);
            if !(__subject__5_.is_some()) {
                break;
            };
            let mut t = __subject__5_.unwrap();
            crate::std_core_list::add_platform_::<crate::std_runtime::Token>(&mut watchers, t);
        }
        if (crate::std_core_list::size_platform_::<crate::std_runtime::Token>(&watchers) == 0i32) {
            crate::std_runtime::report_fault(&mut self.actors, &mut self.pools, pool, (reason).clone());
        };
        loop {
            let mut __subject__6_: Option<crate::std_runtime::Token> = crate::std_core_list::remove_first_platform_::<crate::std_runtime::Token>(&mut watchers);
            if !(__subject__6_.is_some()) {
                break;
            };
            let mut t = __subject__6_.unwrap();
            crate::std_runtime::deliver_to(&mut self.actors, &mut self.waiters, &mut self.pools, t, crate::std_runtime::erase_platform_::<crate::std_core_actor::Exit>(crate::std_core_actor::Exit { reason: (reason).clone() }));
        }
        crate::std_core_list::drain::<crate::std_runtime::Token, ()>(&(), watchers, &mut |mut __leff0_, mut t| {
            crate::std_runtime::drop_token(t)
        });
        crate::std_runtime::retire_if_done(&mut self.actors, &mut self.pools, pool);
        crate::std_runtime::wake_all_pools(&mut self.pools);
    }
    fn task_done(&mut self, pool: i32, fault: Option<String>) {
        self.active = i32::wrapping_sub(self.active, 1i32);
        if fault.is_some() {
            let mut reason = fault.as_ref().unwrap();
            crate::std_runtime::report_fault(&mut self.actors, &mut self.pools, pool, (reason).clone());
        };
        crate::std_runtime::retire_if_done(&mut self.actors, &mut self.pools, pool);
    }
    fn pool_of_actor(&mut self, addr: i32) -> i32 {
        return {
            let mut __proj__2_: &crate::std_runtime::ActorRec = {
                let mut __pick14_: Option<&crate::std_runtime::ActorRec> = crate::std_core_list::get_platform_::<crate::std_runtime::ActorRec>(&self.actors, addr);
                if __pick14_.is_some() {
                    let mut __pick14__1_ = __pick14_.unwrap();
                    __pick14__1_
                } else {
                    panic!("salvo: unreachable at std.runtime:1156:43")
                }
            };
            __proj__2_.pool
        };
    }
    fn pool_of_waiter(&mut self, wid: i32) -> i32 {
        return {
            let mut __proj__2_: &crate::std_runtime::WaiterRec = {
                let mut __pick16_: Option<&crate::std_runtime::WaiterRec> = crate::std_core_list::get_platform_::<crate::std_runtime::WaiterRec>(&self.waiters, wid);
                if __pick16_.is_some() {
                    let mut __pick16__1_ = __pick16_.unwrap();
                    __pick16__1_
                } else {
                    panic!("salvo: unreachable at std.runtime:1165:43")
                }
            };
            __proj__2_.pool
        };
    }
    fn external(&mut self, delta: i32) {
        self.externals = i32::wrapping_add(self.externals, delta);
        if (self.externals < 0i32) {
            self.externals = 0i32;
        };
        crate::std_runtime::wake_all_pools(&mut self.pools);
    }
    fn room(&mut self, addr: i32) -> i32 {
        let mut a: &crate::std_runtime::ActorRec = {
            let mut __pick17_: Option<&crate::std_runtime::ActorRec> = crate::std_core_list::get_platform_::<crate::std_runtime::ActorRec>(&self.actors, addr);
            if __pick17_.is_some() {
                let mut __pick17__1_ = __pick17_.unwrap();
                __pick17__1_
            } else {
                panic!("salvo: unreachable at std.runtime:1169:38")
            }
        };
        return i32::wrapping_sub(a.bound, a.user_len);
    }
    fn is_dead(&mut self, addr: i32) -> bool {
        return {
            let mut __proj__2_: &crate::std_runtime::ActorRec = {
                let mut __pick18_: Option<&crate::std_runtime::ActorRec> = crate::std_core_list::get_platform_::<crate::std_runtime::ActorRec>(&self.actors, addr);
                if __pick18_.is_some() {
                    let mut __pick18__1_ = __pick18_.unwrap();
                    __pick18__1_
                } else {
                    panic!("salvo: unreachable at std.runtime:1174:43")
                }
            };
            __proj__2_.dead
        };
    }
    fn queued(&mut self, addr: i32) -> i32 {
        return {
            let mut __proj__2_: &crate::std_runtime::ActorRec = {
                let mut __pick19_: Option<&crate::std_runtime::ActorRec> = crate::std_core_list::get_platform_::<crate::std_runtime::ActorRec>(&self.actors, addr);
                if __pick19_.is_some() {
                    let mut __pick19__1_ = __pick19_.unwrap();
                    __pick19__1_
                } else {
                    panic!("salvo: unreachable at std.runtime:1178:43")
                }
            };
            __proj__2_.user_len
        };
    }
    fn go_virtual(&mut self, seed: i64) {
        self.virtual_mode = true;
        self.vnow = 0i64;
        self.rng = crate::std_runtime::seed_of(seed);
        crate::std_runtime::reset_all(&mut self.actors, &mut self.pools, &mut self.idle_hooks, &mut self.clock_hooks);
        self.active = 0i32;
        self.parked_frames = 0i32;
        self.main_waits = 0i32;
        self.externals = 0i32;
    }
    fn is_virtual(&mut self) -> bool {
        return self.virtual_mode;
    }
    fn virtual_now(&mut self) -> i64 {
        return self.vnow;
    }
    fn advance_to(&mut self, at: i64) {
        if (at > self.vnow) {
            self.vnow = at;
        };
    }
    fn random_bits(&mut self) -> i64 {
        let mut hi: i64 = crate::std_runtime::lehmer(self.rng);
        let mut lo: i64 = crate::std_runtime::lehmer(hi);
        self.rng = lo;
        return i64::wrapping_add(i64::wrapping_mul(hi, 2147483647i64), lo);
    }
    fn random_unit(&mut self) -> f64 {
        if (!(self.virtual_mode) && !(self.rng_seeded)) {
            self.rng = crate::std_runtime::seed_of(crate::std_runtime::__module_use0_0_().secure_bits());
            self.rng_seeded = true;
        };
        let mut hi: i64 = crate::std_runtime::lehmer(self.rng);
        let mut lo: i64 = crate::std_runtime::lehmer(hi);
        self.rng = lo;
        let mut m: i64 = 2147483646i64;
        return (((i64::wrapping_add(i64::wrapping_mul(i64::wrapping_sub(hi, 1i64), m), i64::wrapping_sub(lo, 1i64))) as f64) / (((m) as f64) * ((m) as f64)));
    }
    fn clock_hook(&mut self, t: crate::std_runtime::Token) {
        let mut hook: crate::std_runtime::Token = crate::std_runtime::untrack(&mut self.actors, &mut self.waiters, &mut self.pools, t);
        crate::std_core_list::add_platform_::<crate::std_runtime::Token>(&mut self.clock_hooks, hook);
    }
    fn virtual_work(&mut self, own: i32) -> Option<crate::unions::Union2_<crate::std_runtime::RunActor, crate::std_runtime::RunTask>> {
        let mut w: Option<crate::unions::Union2_<crate::std_runtime::RunActor, crate::std_runtime::RunTask>> = crate::std_runtime::take_for(&mut self.actors, &mut self.pools, 0i32, own, true);
        if matches!(w, Some(crate::unions::Union2_::U1(_))) {
            let mut ra = match w { Some(crate::unions::Union2_::U1(__v_)) => __v_, _ => unreachable!() };
            self.active = i32::wrapping_add(self.active, 1i32);
            return Some(crate::unions::Union2_::U1(ra));
        };
        if matches!(w, Some(crate::unions::Union2_::U2(_))) {
            let mut rt = match w { Some(crate::unions::Union2_::U2(__v_)) => __v_, _ => unreachable!() };
            self.active = i32::wrapping_add(self.active, 1i32);
            return Some(crate::unions::Union2_::U2(rt));
        };
        return None;
    }
}

pub fn lehmer(mut x: i64) -> i64 {
    return i64::wrapping_rem(i64::wrapping_mul(x, 48271i64), 2147483647i64);
}

pub fn seed_of(mut seed: i64) -> i64 {
    let mut s: i64 = i64::wrapping_rem(seed, 2147483646i64);
    if (s < 0i64) {
        s = i64::wrapping_sub(0i64, s);
    };
    return i64::wrapping_add(s, 1i64);
}

pub fn reset_all(actors: &mut Vec<crate::std_runtime::ActorRec>, pools: &mut Vec<crate::std_runtime::PoolRec>, idle_hooks: &mut Vec<crate::std_runtime::IdleHook>, clock_hooks: &mut Vec<crate::std_runtime::Token>) {
    let mut k: i32 = 0i32;
    loop {
        if !((k < crate::std_core_list::size_platform_::<crate::std_runtime::ActorRec>(&*actors))) {
            break;
        };
        let __h1__: usize = crate::std_core_list::at_platform_(&*actors, k).expect("salvo: value is absent at std.runtime:1285:34");
        k = i32::wrapping_add(k, 1i32);
        actors[__h1__].dead = true;
        actors[__h1__].running = false;
        actors[__h1__].ready = false;
        actors[__h1__].gate = None;
        actors[__h1__].user_len = 0i32;
        actors[__h1__].owed = 0i32;
        loop {
            if !((crate::std_core_deque::size_platform_::<crate::unions::Union3_<crate::std_runtime::Delivered, crate::std_runtime::Answered, crate::std_runtime::Reported>>(&actors[__h1__].queue) > 0i32)) {
                break;
            };
            let mut entry: Option<crate::unions::Union3_<crate::std_runtime::Delivered, crate::std_runtime::Answered, crate::std_runtime::Reported>> = crate::std_core_deque::remove_first_platform_::<crate::unions::Union3_<crate::std_runtime::Delivered, crate::std_runtime::Answered, crate::std_runtime::Reported>>(&mut actors[__h1__].queue);
            if !(!(entry.is_none())) { panic!("salvo: assertion failed at std.runtime:1295:13") };
            let mut entry__2_ = (match entry { Some(crate::unions::Union3_::U1(__v_)) => crate::unions::Union3_::U1(__v_), Some(crate::unions::Union3_::U2(__v_)) => crate::unions::Union3_::U2(__v_), Some(crate::unions::Union3_::U3(__v_)) => crate::unions::Union3_::U3(__v_), None => unreachable!("salvo: unreachable union arm"), #[allow(unreachable_patterns)] _ => unreachable!("salvo: unreachable union arm") });
            crate::std_runtime::drop_entry(entry__2_);
        }
        loop {
            if !((crate::std_core_deque::remove_first_platform_::<i64>(&mut actors[__h1__].slots)).is_some()) {
                break;
            };
        }
        loop {
            let mut __subject__3_: Option<crate::std_runtime::Token> = crate::std_core_list::remove_first_platform_::<crate::std_runtime::Token>(&mut actors[__h1__].watchers);
            if !(__subject__3_.is_some()) {
                break;
            };
            let mut t = __subject__3_.unwrap();
            crate::std_runtime::drop_token(t);
        }
        loop {
            if !((crate::std_core_list::remove_first_platform_::<crate::std_runtime::Parker>(&mut actors[__h1__].blocked)).is_some()) {
                break;
            };
        }
        let mut __subject__4_: Option<crate::std_runtime::Body> = crate::std_runtime::slot_take_platform_::<crate::std_runtime::Body>(&mut actors[__h1__].body);
        if __subject__4_.is_some() {
            let mut b = __subject__4_.unwrap();
            crate::std_runtime::drop_body_platform_(b);
        };
    }
    let mut i: i32 = 0i32;
    loop {
        if !((i < crate::std_core_list::size_platform_::<crate::std_runtime::PoolRec>(&*pools))) {
            break;
        };
        let __h2__: usize = crate::std_core_list::at_platform_(&*pools, i).expect("salvo: value is absent at std.runtime:1309:33");
        loop {
            let mut __subject__6_: Option<crate::std_runtime::TaskRun> = crate::std_core_deque::remove_first_platform_::<crate::std_runtime::TaskRun>(&mut pools[__h2__].tasks);
            if !(__subject__6_.is_some()) {
                break;
            };
            let mut t = __subject__6_.unwrap();
            crate::std_runtime::drop_task_run(t);
        }
        loop {
            if !((crate::std_core_deque::remove_first_platform_::<i32>(&mut pools[__h2__].ready)).is_some()) {
                break;
            };
        }
        pools[__h2__].owed = 0i32;
        if (i > 0i32) {
            pools[__h2__].retired = true;
        };
        i = i32::wrapping_add(i, 1i32);
    }
    loop {
        let mut __subject__7_: Option<crate::std_runtime::IdleHook> = crate::std_core_list::remove_first_platform_::<crate::std_runtime::IdleHook>(&mut *idle_hooks);
        if !(__subject__7_.is_some()) {
            break;
        };
        let mut h = __subject__7_.unwrap();
        crate::std_runtime::drop_idle_hook(h);
    }
    loop {
        let mut __subject__8_: Option<crate::std_runtime::Token> = crate::std_core_list::remove_first_platform_::<crate::std_runtime::Token>(&mut *clock_hooks);
        if !(__subject__8_.is_some()) {
            break;
        };
        let mut t = __subject__8_.unwrap();
        crate::std_runtime::drop_token(t);
    }
}

pub fn fire_clock(actors: &mut Vec<crate::std_runtime::ActorRec>, waiters: &mut Vec<crate::std_runtime::WaiterRec>, pools: &mut Vec<crate::std_runtime::PoolRec>, hooks: &mut Vec<crate::std_runtime::Token>) {
    let mut __subject__1_: Option<crate::std_runtime::Token> = crate::std_core_list::remove_first_platform_::<crate::std_runtime::Token>(&mut *hooks);
    if __subject__1_.is_some() {
        let mut t = __subject__1_.unwrap();
        crate::std_runtime::deliver_to(&mut *actors, &mut *waiters, &mut *pools, t, crate::std_runtime::erase_platform_::<i32>(0i32));
    };
}

pub fn take_for(actors: &mut Vec<crate::std_runtime::ActorRec>, pools: &mut Vec<crate::std_runtime::PoolRec>, mut pool: i32, mut exclude: i32, mut any: bool) -> Option<crate::unions::Union2_<crate::std_runtime::RunActor, crate::std_runtime::RunTask>> {
    if !(any) {
        return crate::std_runtime::take_work(&mut *actors, &mut *pools, pool, exclude);
    };
    let mut i: i32 = 0i32;
    loop {
        if !((i < crate::std_core_list::size_platform_::<crate::std_runtime::PoolRec>(&*pools))) {
            break;
        };
        let mut w: Option<crate::unions::Union2_<crate::std_runtime::RunActor, crate::std_runtime::RunTask>> = crate::std_runtime::take_work(&mut *actors, &mut *pools, i, exclude);
        if matches!(w, Some(crate::unions::Union2_::U1(_))) {
            let mut ra = match w { Some(crate::unions::Union2_::U1(__v_)) => __v_, _ => unreachable!() };
            return Some(crate::unions::Union2_::U1(ra));
        };
        if matches!(w, Some(crate::unions::Union2_::U2(_))) {
            let mut rt = match w { Some(crate::unions::Union2_::U2(__v_)) => __v_, _ => unreachable!() };
            return Some(crate::unions::Union2_::U2(rt));
        };
        i = i32::wrapping_add(i, 1i32);
    }
    return None;
}

pub fn untrack(actors: &mut Vec<crate::std_runtime::ActorRec>, waiters: &mut Vec<crate::std_runtime::WaiterRec>, pools: &mut Vec<crate::std_runtime::PoolRec>, mut t: crate::std_runtime::Token) -> crate::std_runtime::Token {
    let mut __destructured__1_: crate::std_runtime::Token = t;
    let mut target: crate::unions::Union3_<crate::std_runtime::ToActor, crate::std_runtime::ToWaiter, crate::std_runtime::ToTask> = __destructured__1_.target;
    let mut slot: i64 = __destructured__1_.slot;
    let mut tracked: bool = __destructured__1_.tracked;
    if tracked {
        crate::std_runtime::release(&mut *actors, &mut *waiters, &mut *pools, (&target).as_ref());
    };
    return crate::std_runtime::Token { target: target, slot: slot, tracked: false };
}

pub fn release(actors: &mut Vec<crate::std_runtime::ActorRec>, waiters: &mut Vec<crate::std_runtime::WaiterRec>, pools: &mut Vec<crate::std_runtime::PoolRec>, mut target: crate::unions::Union3_<&crate::std_runtime::ToActor, &crate::std_runtime::ToWaiter, &crate::std_runtime::ToTask>) {
    if matches!(target, crate::unions::Union3_::U1(_)) {
        let mut to = match target { crate::unions::Union3_::U1(__v_) => __v_, _ => unreachable!() };
        let __h1__: usize = crate::std_core_list::at_platform_(&*actors, to.addr).expect("salvo: value is absent at std.runtime:1397:40");
        if (actors[__h1__].owed > 0i32) {
            actors[__h1__].owed = i32::wrapping_sub(actors[__h1__].owed, 1i32);
        };
    } else if matches!(target, crate::unions::Union3_::U2(_)) {
        let mut tw = match target { crate::unions::Union3_::U2(__v_) => __v_, _ => unreachable!() };
        let mut pool: i32 = {
            let mut __proj__3_: &crate::std_runtime::WaiterRec = {
                let mut __pick23_: Option<&crate::std_runtime::WaiterRec> = crate::std_core_list::get_platform_::<crate::std_runtime::WaiterRec>(&*waiters, tw.wid);
                if __pick23_.is_some() {
                    let mut __pick23__2_ = __pick23_.unwrap();
                    __pick23__2_
                } else {
                    panic!("salvo: unreachable at std.runtime:1402:50")
                }
            };
            __proj__3_.pool
        };
        let __h2__: usize = crate::std_core_list::at_platform_(&*pools, pool).expect("salvo: value is absent at std.runtime:1403:36");
        if (pools[__h2__].owed > 0i32) {
            pools[__h2__].owed = i32::wrapping_sub(pools[__h2__].owed, 1i32);
        };
    } else {
        let mut target__5_ = match target { crate::unions::Union3_::U3(__v_) => __v_, _ => unreachable!() };
        let __h3__: usize = crate::std_core_list::at_platform_(&*pools, target__5_.pool).expect("salvo: value is absent at std.runtime:1408:43");
        if (pools[__h3__].owed > 0i32) {
            pools[__h3__].owed = i32::wrapping_sub(pools[__h3__].owed, 1i32);
        };
    };
}

pub fn reuse_waiter(waiters: &mut Vec<crate::std_runtime::WaiterRec>, free: &mut Vec<i32>, mut pool: i32, mut slot: i64) -> i32 {
    let mut __subject__1_: Option<i32> = crate::std_core_list::remove_first_platform_::<i32>(&mut *free);
    if __subject__1_.is_some() {
        let mut wid = __subject__1_.unwrap();
        let __h1__: usize = crate::std_core_list::at_platform_(&*waiters, wid).expect("salvo: value is absent at std.runtime:1421:37");
        waiters[__h1__].pool = pool;
        waiters[__h1__].filled = false;
        waiters[__h1__].parker = None;
        waiters[__h1__].waiting = 0i32;
        waiters[__h1__].waiting_actor = i32::wrapping_neg(1i32);
        waiters[__h1__].slot = slot;
        return wid;
    };
    crate::std_core_list::add_platform_::<crate::std_runtime::WaiterRec>(&mut *waiters, crate::std_runtime::WaiterRec { pool: pool, value: crate::std_runtime::slot_empty_platform_::<crate::std_runtime::Dyn>(), filled: false, parker: None, waiting: 0i32, waiting_actor: i32::wrapping_neg(1i32), slot: slot });
    return i32::wrapping_sub(crate::std_core_list::size_platform_::<crate::std_runtime::WaiterRec>(&*waiters), 1i32);
}

pub fn deliver_to(actors: &mut Vec<crate::std_runtime::ActorRec>, waiters: &mut Vec<crate::std_runtime::WaiterRec>, pools: &mut Vec<crate::std_runtime::PoolRec>, mut t: crate::std_runtime::Token, mut value: crate::std_runtime::Dyn) {
    let mut __destructured__1_: crate::std_runtime::Token = t;
    let mut target: crate::unions::Union3_<crate::std_runtime::ToActor, crate::std_runtime::ToWaiter, crate::std_runtime::ToTask> = __destructured__1_.target;
    let mut slot: i64 = __destructured__1_.slot;
    let mut tracked: bool = __destructured__1_.tracked;
    if tracked {
        crate::std_runtime::release(&mut *actors, &mut *waiters, &mut *pools, (&target).as_ref());
    };
    if matches!(target, crate::unions::Union3_::U1(_)) {
        let mut to = match &target { crate::unions::Union3_::U1(__v_) => __v_, _ => unreachable!() };
        let __h1__: usize = crate::std_core_list::at_platform_(&*actors, to.addr).expect("salvo: value is absent at std.runtime:1456:40");
        if actors[__h1__].dead {
            crate::std_runtime::drop_dyn_platform_(value);
            return;
        };
        crate::std_core_deque::add_last_platform_::<i64>(&mut actors[__h1__].slots, slot);
        let mut e: crate::unions::Union3_<crate::std_runtime::Delivered, crate::std_runtime::Answered, crate::std_runtime::Reported> = crate::unions::Union3_::U2(crate::std_runtime::Answered { slot: slot, value: value });
        crate::std_core_deque::add_last_platform_::<crate::unions::Union3_<crate::std_runtime::Delivered, crate::std_runtime::Answered, crate::std_runtime::Reported>>(&mut actors[__h1__].queue, e);
        if crate::std_runtime::mark_ready(&mut actors[__h1__], &mut *pools, to.addr) {
            let mut pool: i32 = actors[__h1__].pool;
            crate::std_runtime::wake_pool(&mut *pools, pool);
        };
    } else if matches!(target, crate::unions::Union3_::U2(_)) {
        let mut tw = match &target { crate::unions::Union3_::U2(__v_) => __v_, _ => unreachable!() };
        let __h2__: usize = crate::std_core_list::at_platform_(&*waiters, tw.wid).expect("salvo: value is absent at std.runtime:1469:40");
        if ((waiters[__h2__].slot != slot) || waiters[__h2__].filled) {
            crate::std_runtime::drop_dyn_platform_(value);
            return;
        };
        crate::std_runtime::slot_put_platform_::<crate::std_runtime::Dyn>(&mut waiters[__h2__].value, value);
        waiters[__h2__].filled = true;
        if waiters[__h2__].parker.is_some() {
            let mut p = waiters[__h2__].parker.as_ref().unwrap();
            crate::std_runtime::unpark_platform_(&(p).clone());
        };
    } else {
        let mut target__4_ = match target { crate::unions::Union3_::U3(__v_) => __v_, _ => unreachable!() };
        let mut __destructured__5_: crate::std_runtime::ToTask = target__4_;
        let mut pool: i32 = __destructured__5_.pool;
        let mut body: crate::std_runtime::Body = __destructured__5_.body;
        let __h3__: usize = crate::std_core_list::at_platform_(&*pools, pool).expect("salvo: value is absent at std.runtime:1481:36");
        crate::std_core_deque::add_last_platform_::<crate::std_runtime::TaskRun>(&mut pools[__h3__].tasks, crate::std_runtime::TaskRun { body: body, value: value });
        crate::std_runtime::wake_pool(&mut *pools, pool);
    };
}

pub fn report_fault(actors: &mut Vec<crate::std_runtime::ActorRec>, pools: &mut Vec<crate::std_runtime::PoolRec>, mut pool: i32, mut reason: String) {
    let mut sink: i32 = {
        let mut __proj__2_: &crate::std_runtime::PoolRec = {
            let mut __pick30_: Option<&crate::std_runtime::PoolRec> = crate::std_core_list::get_platform_::<crate::std_runtime::PoolRec>(&*pools, pool);
            if __pick30_.is_some() {
                let mut __pick30__1_ = __pick30_.unwrap();
                __pick30__1_
            } else {
                panic!("salvo: unreachable at std.runtime:1493:42")
            }
        };
        __proj__2_.sink
    };
    if (sink >= 0i32) {
        let __h1__: usize = crate::std_core_list::at_platform_(&*actors, sink).expect("salvo: value is absent at std.runtime:1495:37");
        if !(actors[__h1__].dead) {
            let mut e: crate::unions::Union3_<crate::std_runtime::Delivered, crate::std_runtime::Answered, crate::std_runtime::Reported> = crate::unions::Union3_::U3(crate::std_runtime::Reported { reason: reason });
            crate::std_core_deque::add_last_platform_::<crate::unions::Union3_<crate::std_runtime::Delivered, crate::std_runtime::Answered, crate::std_runtime::Reported>>(&mut actors[__h1__].queue, e);
            crate::std_core_deque::add_last_platform_::<i64>(&mut actors[__h1__].slots, ((i32::wrapping_neg(1i32)) as i64));
            if crate::std_runtime::mark_ready(&mut actors[__h1__], &mut *pools, sink) {
                let mut sink_pool: i32 = actors[__h1__].pool;
                crate::std_runtime::wake_pool(&mut *pools, sink_pool);
            };
            return;
        };
    };
    crate::std_runtime::__module_use0_0_().report(&format!("salvo: an uncaught fault on pool {}: {}", pool, reason));
}

pub fn quiet(actors: &mut Vec<crate::std_runtime::ActorRec>, waiters: &mut Vec<crate::std_runtime::WaiterRec>, pools: &mut Vec<crate::std_runtime::PoolRec>, mut externals: i32) -> bool {
    if (externals > 0i32) {
        return false;
    };
    for mut p in (&mut *pools).iter_mut() {
        if (crate::std_core_deque::size_platform_::<crate::std_runtime::TaskRun>(&p.tasks) > 0i32) {
            return false;
        };
    }
    for mut a in (&mut *actors).iter_mut() {
        if ((!(a.running) && !(a.dead)) && !((crate::std_runtime::deliverable(&a.slots, &a.gate)).is_none())) {
            return false;
        };
    }
    for mut w in (&mut *waiters).iter_mut() {
        if ((w.waiting > 0i32) && w.filled) {
            return false;
        };
    }
    return true;
}

pub fn fire_idle(actors: &mut Vec<crate::std_runtime::ActorRec>, waiters: &mut Vec<crate::std_runtime::WaiterRec>, pools: &mut Vec<crate::std_runtime::PoolRec>, hooks: &mut Vec<crate::std_runtime::IdleHook>) {
    loop {
        let mut __subject__1_: Option<crate::std_runtime::IdleHook> = crate::std_core_list::remove_first_platform_::<crate::std_runtime::IdleHook>(&mut *hooks);
        if !(__subject__1_.is_some()) {
            break;
        };
        let mut h = __subject__1_.unwrap();
        let mut __destructured__2_: crate::std_runtime::IdleHook = h;
        let mut pool: i32 = __destructured__2_.pool;
        let mut token: crate::std_runtime::Token = __destructured__2_.token;
        let mut gates: i32 = 0i32;
        let mut tokens: i32 = {
            let mut __proj__4_: &crate::std_runtime::PoolRec = {
                let mut __pick32_: Option<&crate::std_runtime::PoolRec> = crate::std_core_list::get_platform_::<crate::std_runtime::PoolRec>(&*pools, pool);
                if __pick32_.is_some() {
                    let mut __pick32__3_ = __pick32_.unwrap();
                    __pick32__3_
                } else {
                    panic!("salvo: unreachable at std.runtime:1557:48")
                }
            };
            __proj__4_.owed
        };
        for mut a in (&mut *actors).iter_mut() {
            if (a.pool == pool) {
                tokens = i32::wrapping_add(tokens, a.owed);
                if (!(a.gate.is_none()) && !(a.dead)) {
                    gates = i32::wrapping_add(gates, 1i32);
                };
            };
        }
        crate::std_runtime::deliver_to(&mut *actors, &mut *waiters, &mut *pools, token, crate::std_runtime::erase_platform_::<crate::std_core_actor::Idle>(crate::std_core_actor::Idle { parked_gates: gates, parked_tokens: tokens }));
    }
}

pub fn deadlock_report(actors: &mut Vec<crate::std_runtime::ActorRec>, waiters: &mut Vec<crate::std_runtime::WaiterRec>, mut own: i32) -> String {
    let mut occupied: Vec<String> = vec![];
    for mut w in (&mut *waiters).iter_mut() {
        if ((w.waiting > 0i32) && (w.waiting_actor >= 0i32)) {
            crate::std_core_list::add_platform_::<String>(&mut occupied, format!("actor {}", w.waiting_actor));
        };
    }
    let mut gated: Vec<String> = vec![];
    let mut i: i32 = 0i32;
    for mut a in (&mut *actors).iter_mut() {
        if (!(a.gate.is_none()) && !(a.dead)) {
            crate::std_core_list::add_platform_::<String>(&mut gated, format!("actor {}", i));
        };
        i = i32::wrapping_add(i, 1i32);
    }
    let mut who: String = if (own >= 0i32) {
        format!("actor {}", own)
    } else {
        String::from("main")
    };
    let mut clauses: Vec<String> = vec![];
    if (crate::std_core_list::size_platform_::<String>(&occupied) > 0i32) {
        crate::std_core_list::add_platform_::<String>(&mut clauses, format!("parked in a wait: {}", crate::std_core_string::join_platform_(&occupied, &String::from(", "))));
    };
    if (crate::std_core_list::size_platform_::<String>(&gated) > 0i32) {
        crate::std_core_list::add_platform_::<String>(&mut clauses, format!("parked gates: {}", crate::std_core_string::join_platform_(&gated, &String::from(", "))));
    };
    let mut detail: String = if (crate::std_core_list::size_platform_::<String>(&clauses) == 0i32) {
        String::from("")
    } else {
        format!(" ({})", crate::std_core_string::join_platform_(&clauses, &String::from("; ")))
    };
    return format!("salvo: deadlock: nothing can run while {} waits{}", who, detail);
}

pub fn take_work(actors: &mut Vec<crate::std_runtime::ActorRec>, pools: &mut Vec<crate::std_runtime::PoolRec>, mut pool: i32, mut exclude: i32) -> Option<crate::unions::Union2_<crate::std_runtime::RunActor, crate::std_runtime::RunTask>> {
    let __h1__: usize = crate::std_core_list::at_platform_(&*pools, pool).expect("salvo: value is absent at std.runtime:1616:32");
    let mut task: Option<crate::std_runtime::TaskRun> = crate::std_core_deque::remove_first_platform_::<crate::std_runtime::TaskRun>(&mut pools[__h1__].tasks);
    if task.is_some() {
        let mut t = task.unwrap();
        let mut __destructured__2_: crate::std_runtime::TaskRun = t;
        let mut body: crate::std_runtime::Body = __destructured__2_.body;
        let mut value: crate::std_runtime::Dyn = __destructured__2_.value;
        return Some(crate::unions::Union2_::U2(crate::std_runtime::RunTask { pool: pool, body: body, value: value }));
    };
    loop {
        let mut __subject__3_: Option<i32> = crate::std_core_deque::remove_first_platform_::<i32>(&mut pools[__h1__].ready);
        if !(__subject__3_.is_some()) {
            break;
        };
        let mut i = __subject__3_.unwrap();
        let __h2__: usize = crate::std_core_list::at_platform_(&*actors, i).expect("salvo: value is absent at std.runtime:1623:34");
        actors[__h2__].ready = false;
        if (((i != exclude) && !(actors[__h2__].running)) && !(actors[__h2__].dead)) {
            let mut at: Option<i32> = crate::std_runtime::deliverable(&actors[__h2__].slots, &actors[__h2__].gate);
            if at.is_some() {
                let mut k = at.unwrap();
                let mut _slot: Option<i64> = crate::std_core_deque::remove_at_platform_::<i64>(&mut actors[__h2__].slots, k);
                let mut e: Option<crate::unions::Union3_<crate::std_runtime::Delivered, crate::std_runtime::Answered, crate::std_runtime::Reported>> = crate::std_core_deque::remove_at_platform_::<crate::unions::Union3_<crate::std_runtime::Delivered, crate::std_runtime::Answered, crate::std_runtime::Reported>>(&mut actors[__h2__].queue, k);
                if !(!(e.is_none())) { panic!("salvo: assertion failed at std.runtime:1630:17") };
                actors[__h2__].running = true;
                let mut body: crate::std_runtime::Body = {
                    let mut __pick35_: Option<crate::std_runtime::Body> = crate::std_runtime::slot_take_platform_::<crate::std_runtime::Body>(&mut actors[__h2__].body);
                    if __pick35_.is_some() {
                        let mut __pick35__5_ = __pick35_.unwrap();
                        __pick35__5_
                    } else {
                        panic!("salvo: unreachable at std.runtime:1632:49")
                    }
                };
                let mut e__6_ = (match e { Some(crate::unions::Union3_::U1(__v_)) => crate::unions::Union3_::U1(__v_), Some(crate::unions::Union3_::U2(__v_)) => crate::unions::Union3_::U2(__v_), Some(crate::unions::Union3_::U3(__v_)) => crate::unions::Union3_::U3(__v_), None => unreachable!("salvo: unreachable union arm"), #[allow(unreachable_patterns)] _ => unreachable!("salvo: unreachable union arm") });
                return crate::std_runtime::work_of(&mut actors[__h2__], i, e__6_, body);
            };
        };
    }
    return None;
}

pub fn mark_ready(a: &mut crate::std_runtime::ActorRec, pools: &mut Vec<crate::std_runtime::PoolRec>, mut addr: i32) -> bool {
    if ((a.ready || a.running) || a.dead) {
        return false;
    };
    if (crate::std_runtime::deliverable(&a.slots, &a.gate)).is_none() {
        return false;
    };
    a.ready = true;
    let __h1__: usize = crate::std_core_list::at_platform_(&*pools, a.pool).expect("salvo: value is absent at std.runtime:1651:40");
    crate::std_core_deque::add_last_platform_::<i32>(&mut pools[__h1__].ready, addr);
    return true;
}

pub fn work_of(a: &mut crate::std_runtime::ActorRec, mut addr: i32, mut e: crate::unions::Union3_<crate::std_runtime::Delivered, crate::std_runtime::Answered, crate::std_runtime::Reported>, mut body: crate::std_runtime::Body) -> Option<crate::unions::Union2_<crate::std_runtime::RunActor, crate::std_runtime::RunTask>> {
    if matches!(e, crate::unions::Union3_::U1(_)) {
        let mut d = match e { crate::unions::Union3_::U1(__v_) => __v_, _ => unreachable!() };
        a.user_len = i32::wrapping_sub(a.user_len, 1i32);
        let mut woken: Option<crate::std_runtime::Parker> = crate::std_core_list::remove_first_platform_::<crate::std_runtime::Parker>(&mut a.blocked);
        if woken.is_some() {
            let mut b = woken.as_ref().unwrap();
            crate::std_runtime::unpark_platform_(b);
        };
        let mut __destructured__1_: crate::std_runtime::Delivered = d;
        let mut msg: crate::std_runtime::Dyn = __destructured__1_.msg;
        let mut from: i64 = __destructured__1_.from;
        if (from >= 0i64) {
            crate::std_runtime::granted_platform_(addr, a.pool, from);
        };
        return Some(crate::unions::Union2_::U1(crate::std_runtime::RunActor { addr: addr, pool: a.pool, kind: 0i32, slot: 0i64, value: msg, body: body }));
    };
    if matches!(e, crate::unions::Union3_::U3(_)) {
        let mut r = match &e { crate::unions::Union3_::U3(__v_) => __v_, _ => unreachable!() };
        return Some(crate::unions::Union2_::U1(crate::std_runtime::RunActor { addr: addr, pool: a.pool, kind: 2i32, slot: 0i64, value: crate::std_runtime::erase_platform_::<String>((r.reason).clone()), body: body }));
    };
    let mut e__2_ = match e { crate::unions::Union3_::U2(__v_) => __v_, _ => unreachable!() };
    let mut __destructured__3_: crate::std_runtime::Answered = e__2_;
    let mut slot: i64 = __destructured__3_.slot;
    let mut value: crate::std_runtime::Dyn = __destructured__3_.value;
    let mut opens: bool = false;
    if a.gate.is_some() {
        let mut g = a.gate.unwrap();
        opens = (g == slot);
    };
    if opens {
        a.gate = None;
    };
    return Some(crate::unions::Union2_::U1(crate::std_runtime::RunActor { addr: addr, pool: a.pool, kind: 1i32, slot: slot, value: value, body: body }));
}

pub fn deliverable(slots: &std::collections::VecDeque<i64>, gate: &Option<i64>) -> Option<i32> {
    if (crate::std_core_deque::size_platform_::<i64>(slots) == 0i32) {
        return None;
    };
    if gate.is_none() {
        return Some(0i32);
    };
    let mut i: i32 = 0i32;
    loop {
        if !((i < crate::std_core_deque::size_platform_::<i64>(slots))) {
            break;
        };
        let mut gate__2_ = gate.unwrap();
        if ({
            let mut __pick37_: Option<i64> = crate::std_core_deque::get_platform_::<i64>(slots, i).copied();
            if __pick37_.is_some() {
                let mut __pick37__1_ = __pick37_.unwrap();
                __pick37__1_
            } else {
                panic!("salvo: unreachable at std.runtime:1699:30")
            }
        } == gate__2_) {
            return Some(i);
        };
        i = i32::wrapping_add(i, 1i32);
    }
    return None;
}

pub fn wake_pool(pools: &mut Vec<crate::std_runtime::PoolRec>, mut pool: i32) {
    let __h1__: usize = crate::std_core_list::at_platform_(&*pools, pool).expect("salvo: value is absent at std.runtime:1713:32");
    let mut __subject__2_: Option<crate::std_runtime::Parker> = crate::std_core_list::remove_first_platform_::<crate::std_runtime::Parker>(&mut pools[__h1__].idle);
    if __subject__2_.is_some() {
        let mut w = __subject__2_.as_ref().unwrap();
        crate::std_runtime::unpark_platform_(w);
    };
}

pub fn wake_every(pools: &mut Vec<crate::std_runtime::PoolRec>, mut pool: i32) {
    let __h1__: usize = crate::std_core_list::at_platform_(&*pools, pool).expect("salvo: value is absent at std.runtime:1721:32");
    loop {
        let mut __subject__2_: Option<crate::std_runtime::Parker> = crate::std_core_list::remove_first_platform_::<crate::std_runtime::Parker>(&mut pools[__h1__].idle);
        if !(__subject__2_.is_some()) {
            break;
        };
        let mut w = __subject__2_.as_ref().unwrap();
        crate::std_runtime::unpark_platform_(w);
    }
}

pub fn wake_waiters(waiters: &mut Vec<crate::std_runtime::WaiterRec>) {
    for mut w in (&mut *waiters).iter_mut() {
        if ((w.waiting > 0i32) && w.parker.is_some()) {
            let mut p = w.parker.as_ref().unwrap();
            crate::std_runtime::unpark_platform_(&(p).clone());
        };
    }
}

pub fn retire_if_done(actors: &mut Vec<crate::std_runtime::ActorRec>, pools: &mut Vec<crate::std_runtime::PoolRec>, mut pool: i32) {
    let __h1__: usize = crate::std_core_list::at_platform_(&*pools, pool).expect("salvo: value is absent at std.runtime:1745:32");
    if (((!(pools[__h1__].dedicated) || pools[__h1__].retired) || (crate::std_core_deque::size_platform_::<crate::std_runtime::TaskRun>(&pools[__h1__].tasks) > 0i32)) || (pools[__h1__].owed > 0i32)) {
        return;
    };
    for mut a in (&mut *actors).iter_mut() {
        if ((a.pool == pool) && !(a.dead)) {
            return;
        };
    }
    pools[__h1__].retired = true;
    crate::std_runtime::wake_every(&mut *pools, pool);
}

pub fn wake_all_pools(pools: &mut Vec<crate::std_runtime::PoolRec>) {
    let mut i: i32 = 0i32;
    loop {
        if !((i < crate::std_core_list::size_platform_::<crate::std_runtime::PoolRec>(&*pools))) {
            break;
        };
        crate::std_runtime::wake_every(&mut *pools, i);
        i = i32::wrapping_add(i, 1i32);
    }
}

pub fn new_pool_of(mut n: i32, mut sink: i32) -> i32 {
    return crate::std_runtime::start_pool(n, sink, false);
}

pub fn new_dedicated_pool() -> i32 {
    return crate::std_runtime::start_pool(1i32, i32::wrapping_neg(1i32), true);
}

pub fn waiter_record_count() -> i32 {
    return crate::std_runtime::__module_use1_0_().waiter_records();
}

pub fn retired_worker_count() -> i32 {
    return crate::std_runtime::__module_use1_0_().retired_workers();
}

pub fn start_pool(mut n: i32, mut sink: i32, mut dedicated: bool) -> i32 {
    let mut id: i32 = crate::std_runtime::__module_use1_0_().new_pool(sink, dedicated);
    if crate::std_runtime::__module_use1_0_().is_virtual() {
        return id;
    };
    let mut i: i32 = 0i32;
    loop {
        if !((i < n)) {
            break;
        };
        crate::std_runtime::start_thread_platform_(std::boxed::Box::new({ let mut id = id.clone(); move || {
            crate::std_runtime::serve_pool(id);
        } }));
        i = i32::wrapping_add(i, 1i32);
    }
    return id;
}

pub fn spawn_body(mut pool: i32, mut bound: i32, mut body: crate::std_runtime::Body) -> i32 {
    return crate::std_runtime::__module_use1_0_().new_actor(pool, bound, body);
}

pub fn send_dyn(mut addr: i32, mut msg: crate::std_runtime::Dyn) {
    let mut back: Option<crate::std_runtime::Dyn> = crate::std_runtime::send_or_back(addr, msg);
    if back.is_some() {
        let mut d = back.unwrap();
        crate::std_runtime::drop_dyn_platform_(d);
    };
}

pub fn send_or_back(mut addr: i32, mut msg: crate::std_runtime::Dyn) -> Option<crate::std_runtime::Dyn> {
    let mut r: crate::unions::Union4_<crate::std_runtime::Sent, crate::std_runtime::Dead, crate::std_runtime::Full, crate::std_runtime::Remote> = crate::std_runtime::__module_use1_0_().enqueue(addr, msg, crate::std_runtime::this_parker_platform_());
    loop {
        if !(matches!(r, crate::unions::Union4_::U3(_))) {
            break;
        };
        let mut full = match r { crate::unions::Union4_::U3(__v_) => __v_, _ => unreachable!() };
        if crate::std_runtime::__module_use1_0_().is_virtual() {
            crate::std_runtime::make_room(addr);
            let mut __destructured__1_: crate::std_runtime::Full = full;
            let mut again: crate::std_runtime::Dyn = __destructured__1_.msg;
            r = crate::std_runtime::__module_use1_0_().enqueue(addr, again, crate::std_runtime::this_parker_platform_());
            continue;
        };
        if (((crate::std_runtime::here_pool_platform_() == crate::std_runtime::main_pool()) && (crate::std_runtime::here_actor_platform_() == crate::std_runtime::no_frame())) && (crate::std_runtime::__module_use1_0_().pool_of_actor(addr) == crate::std_runtime::main_pool())) {
            crate::std_runtime::__module_use0_0_().report(&format!("salvo: deadlock: the main pool's actor {} has a full mailbox and the only thread that could drain it is the one sending: the main pool has one worker, `main` itself, and it serves work only inside a `waitfor` — send fewer messages before waiting, raise the handler's `mailbox` capacity, or place the actor on a pool of its own", addr));
            crate::std_runtime::exit_process_platform_(1i32);
        };
        crate::std_runtime::park_platform_(&crate::std_runtime::this_parker_platform_());
        let mut __destructured__2_: crate::std_runtime::Full = full;
        let mut back: crate::std_runtime::Dyn = __destructured__2_.msg;
        r = crate::std_runtime::__module_use1_0_().enqueue(addr, back, crate::std_runtime::this_parker_platform_());
    }
    if matches!(r, crate::unions::Union4_::U3(_)) {
        let mut full = match r { crate::unions::Union4_::U3(__v_) => __v_, _ => unreachable!() };
        crate::std_runtime::drop_full(full);
        return None;
    };
    if matches!(r, crate::unions::Union4_::U4(_)) {
        let mut remote = match r { crate::unions::Union4_::U4(__v_) => __v_, _ => unreachable!() };
        let mut __destructured__3_: crate::std_runtime::Remote = remote;
        let mut back: crate::std_runtime::Dyn = __destructured__3_.msg;
        return Some(back);
    };
    return None;
}

pub fn make_room(mut addr: i32) {
    let mut w: Option<crate::unions::Union2_<crate::std_runtime::RunActor, crate::std_runtime::RunTask>> = crate::std_runtime::__module_use1_0_().virtual_work(crate::std_runtime::here_actor_platform_());
    if matches!(w, Some(crate::unions::Union2_::U1(_))) {
        let mut ra = match w { Some(crate::unions::Union2_::U1(__v_)) => __v_, _ => unreachable!() };
        crate::std_runtime::run_actor(ra);
        return;
    };
    if matches!(w, Some(crate::unions::Union2_::U2(_))) {
        let mut rt = match w { Some(crate::unions::Union2_::U2(__v_)) => __v_, _ => unreachable!() };
        crate::std_runtime::run_task(rt);
        return;
    };
    crate::std_runtime::__module_use0_0_().report(&format!("salvo: deadlock: actor {} has a full mailbox and nothing can run to drain it: an actor test runs every pool on one thread", addr));
    crate::std_runtime::exit_process_platform_(1i32);
}

pub fn mark_proxy(mut addr: i32) {
    crate::std_runtime::__module_use1_0_().set_proxy(addr);
}

pub fn mint(mut addr: i32, mut gated: bool) -> crate::std_runtime::Token {
    return crate::std_runtime::__module_use1_0_().mint_actor(addr, gated);
}

pub fn mint_task_on(mut pool: i32, mut body: crate::std_runtime::Body) -> crate::std_runtime::Token {
    return crate::std_runtime::__module_use1_0_().mint_task(pool, body);
}

pub fn waiter() -> crate::std_runtime::WaiterMint {
    return crate::std_runtime::__module_use1_0_().mint_waiter(crate::std_runtime::here_pool_platform_());
}

pub fn answer(mut t: crate::std_runtime::Token, mut value: crate::std_runtime::Dyn) {
    crate::std_runtime::__module_use1_0_().deliver(t, value);
}

pub fn watch(mut addr: i32, mut t: crate::std_runtime::Token) {
    crate::std_runtime::__module_use1_0_().watch_actor(addr, t);
}

pub fn on_idle(mut pool: i32, mut t: crate::std_runtime::Token) {
    crate::std_runtime::__module_use1_0_().idle_hook(pool, t);
}

pub fn external_begin() {
    if crate::std_runtime::__module_use1_0_().is_virtual() {
        crate::std_runtime::__module_use0_0_().report(&String::from("salvo: an actor test opened a host thread (a platform handler that reads or listens on a thread of its own): the virtual runtime runs everything on one thread, so its work would not be deterministic — use an in-memory fake (`MemTransport`, `MemFs`)"));
        crate::std_runtime::exit_process_platform_(1i32);
    };
    crate::std_runtime::__module_use1_0_().external(1i32);
}

pub fn enter_virtual(mut seed: i64) {
    crate::std_runtime::__module_use1_0_().go_virtual(seed);
}

pub fn random_double() -> f64 {
    return crate::std_runtime::__module_use1_0_().random_unit();
}

pub fn virtual_runtime() -> bool {
    return crate::std_runtime::__module_use1_0_().is_virtual();
}

pub fn set_virtual_now(mut at: i64) {
    crate::std_runtime::__module_use1_0_().advance_to(at);
}

pub fn on_clock(mut t: crate::std_runtime::Token) {
    crate::std_runtime::__module_use1_0_().clock_hook(t);
}

pub fn external_end() {
    crate::std_runtime::__module_use1_0_().external(i32::wrapping_neg(1i32));
}

pub fn await_answer(mut wid: i32) -> crate::std_runtime::Dyn {
    let mut pool: i32 = crate::std_runtime::here_pool_platform_();
    let mut own: i32 = crate::std_runtime::here_actor_platform_();
    let mut frame: i32 = if (own == crate::std_runtime::no_frame()) {
        2i32
    } else {
        1i32
    };
    loop {
        let mut step: crate::unions::Union6_<crate::std_runtime::Got, crate::std_runtime::RunActor, crate::std_runtime::RunTask, crate::std_runtime::Sleep, crate::std_runtime::Again, crate::std_runtime::Stuck> = crate::std_runtime::__module_use1_0_().wait_step(wid, pool, own, frame, crate::std_runtime::this_parker_platform_());
        if matches!(step, crate::unions::Union6_::U1(_)) {
            let mut g = match step { crate::unions::Union6_::U1(__v_) => __v_, _ => unreachable!() };
            let mut __destructured__1_: crate::std_runtime::Got = g;
            let mut value: crate::std_runtime::Dyn = __destructured__1_.value;
            return value;
        };
        if matches!(step, crate::unions::Union6_::U2(_)) {
            let mut ra = match step { crate::unions::Union6_::U2(__v_) => __v_, _ => unreachable!() };
            crate::std_runtime::run_actor(ra);
        } else if matches!(step, crate::unions::Union6_::U3(_)) {
            let mut rt = match step { crate::unions::Union6_::U3(__v_) => __v_, _ => unreachable!() };
            crate::std_runtime::run_task(rt);
        } else if matches!(step, crate::unions::Union6_::U6(_)) {
            let mut s = match &step { crate::unions::Union6_::U6(__v_) => __v_, _ => unreachable!() };
            crate::std_runtime::__module_use0_0_().report(&(s.report).clone());
            crate::std_runtime::exit_process_platform_(1i32);
        } else if matches!(step, crate::unions::Union6_::U4(_)) {
            let mut step__2_ = match &step { crate::unions::Union6_::U4(__v_) => __v_, _ => unreachable!() };
            crate::std_runtime::park_platform_(&crate::std_runtime::this_parker_platform_());
        };
    }
    panic!("salvo: unreachable at std.runtime:2051:5");
    return crate::std_runtime::unerase_platform_::<crate::std_runtime::Dyn>(crate::std_runtime::erase_platform_::<i32>(0i32));
}

pub fn run_actor(mut ra: crate::std_runtime::RunActor) {
    crate::std_runtime::flush_frames_platform_();
    let mut __destructured__1_: crate::std_runtime::RunActor = ra;
    let mut addr: i32 = __destructured__1_.addr;
    let mut pool: i32 = __destructured__1_.pool;
    let mut kind: i32 = __destructured__1_.kind;
    let mut slot: i64 = __destructured__1_.slot;
    let mut value: crate::std_runtime::Dyn = __destructured__1_.value;
    let mut body: crate::std_runtime::Body = __destructured__1_.body;
    let mut saved_pool: i32 = crate::std_runtime::here_pool_platform_();
    let mut saved_actor: i32 = crate::std_runtime::here_actor_platform_();
    crate::std_runtime::set_here_platform_(pool, addr);
    let mut ran: crate::std_runtime::Ran = crate::std_runtime::activate_platform_(body, kind, slot, value);
    crate::std_runtime::set_here_platform_(saved_pool, saved_actor);
    let mut __destructured__2_: crate::std_runtime::Ran = ran;
    let mut back: crate::std_runtime::Body = __destructured__2_.body;
    let mut fault: Option<String> = __destructured__2_.fault;
    crate::std_runtime::__module_use1_0_().finish(addr, back, fault);
}

pub fn run_task(mut rt: crate::std_runtime::RunTask) {
    let mut __destructured__1_: crate::std_runtime::RunTask = rt;
    let mut pool: i32 = __destructured__1_.pool;
    let mut body: crate::std_runtime::Body = __destructured__1_.body;
    let mut value: crate::std_runtime::Dyn = __destructured__1_.value;
    let mut saved_pool: i32 = crate::std_runtime::here_pool_platform_();
    let mut saved_actor: i32 = crate::std_runtime::here_actor_platform_();
    crate::std_runtime::set_here_platform_(pool, crate::std_runtime::task_frame());
    let mut ran: crate::std_runtime::Ran = crate::std_runtime::activate_platform_(body, 1i32, 0i64, value);
    crate::std_runtime::set_here_platform_(saved_pool, saved_actor);
    let mut __destructured__2_: crate::std_runtime::Ran = ran;
    let mut done: crate::std_runtime::Body = __destructured__2_.body;
    let mut fault: Option<String> = __destructured__2_.fault;
    crate::std_runtime::drop_body_platform_(done);
    crate::std_runtime::__module_use1_0_().task_done(pool, fault);
}

pub fn serve_pool(mut pool: i32) {
    crate::std_runtime::set_here_platform_(pool, crate::std_runtime::no_frame());
    loop {
        let mut w: Option<crate::unions::Union3_<crate::std_runtime::RunActor, crate::std_runtime::RunTask, crate::std_runtime::Retire>> = crate::std_runtime::__module_use1_0_().next_work(pool, crate::std_runtime::this_parker_platform_());
        if matches!(w, Some(crate::unions::Union3_::U1(_))) {
            let mut ra = match w { Some(crate::unions::Union3_::U1(__v_)) => __v_, _ => unreachable!() };
            crate::std_runtime::run_actor(ra);
        } else if matches!(w, Some(crate::unions::Union3_::U2(_))) {
            let mut rt = match w { Some(crate::unions::Union3_::U2(__v_)) => __v_, _ => unreachable!() };
            crate::std_runtime::run_task(rt);
        } else if matches!(w, Some(crate::unions::Union3_::U3(_))) {
            let mut w__1_ = match &w { Some(crate::unions::Union3_::U3(__v_)) => __v_, _ => unreachable!() };
            return;
        } else {
            crate::std_runtime::park_platform_(&crate::std_runtime::this_parker_platform_());
        };
    }
    panic!("salvo: unreachable at std.runtime:2099:5");
}

pub fn token_to_actor(mut addr: i32, mut slot: i64) -> crate::std_runtime::Token {
    return crate::std_runtime::Token { target: crate::unions::Union3_::U1(crate::std_runtime::ToActor { addr: addr }), slot: slot, tracked: false };
}

pub fn token_to_waiter(mut wid: i32, mut slot: i64) -> crate::std_runtime::Token {
    return crate::std_runtime::Token { target: crate::unions::Union3_::U2(crate::std_runtime::ToWaiter { wid: wid }), slot: slot, tracked: false };
}

pub struct Exported {
    pub kind: i32,
    pub id: i32,
    pub slot: i64,
    pub body: Option<crate::std_runtime::Body>,
}

impl std::fmt::Debug for Exported {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Exported")
            .field("kind", &self.kind)
            .field("id", &self.id)
            .field("slot", &self.slot)
            .field("body", &"<opaque>")
            .finish()
    }
}

pub fn export_token(mut t: crate::std_runtime::Token) -> crate::std_runtime::Exported {
    let mut __destructured__1_: crate::std_runtime::Token = t;
    let mut target: crate::unions::Union3_<crate::std_runtime::ToActor, crate::std_runtime::ToWaiter, crate::std_runtime::ToTask> = __destructured__1_.target;
    let mut slot: i64 = __destructured__1_.slot;
    let mut tracked: bool = __destructured__1_.tracked;
    if matches!(target, crate::unions::Union3_::U3(_)) {
        let mut tt = match target { crate::unions::Union3_::U3(__v_) => __v_, _ => unreachable!() };
        let mut __destructured__2_: crate::std_runtime::ToTask = tt;
        let mut pool: i32 = __destructured__2_.pool;
        let mut body: crate::std_runtime::Body = __destructured__2_.body;
        return crate::std_runtime::Exported { kind: 2i32, id: pool, slot: slot, body: Some(body) };
    };
    let mut kind: i32 = 0i32;
    let mut id: i32 = 0i32;
    if matches!(target, crate::unions::Union3_::U1(_)) {
        let mut to = match &target { crate::unions::Union3_::U1(__v_) => __v_, _ => unreachable!() };
        id = to.addr;
    } else if matches!(target, crate::unions::Union3_::U2(_)) {
        let mut tw = match &target { crate::unions::Union3_::U2(__v_) => __v_, _ => unreachable!() };
        kind = 1i32;
        id = tw.wid;
    };
    return crate::std_runtime::Exported { kind: kind, id: id, slot: slot, body: None };
}

pub fn drop_exported(mut e: crate::std_runtime::Exported) {
    let mut __destructured__1_: crate::std_runtime::Exported = e;
    let mut kind: i32 = __destructured__1_.kind;
    let mut id: i32 = __destructured__1_.id;
    let mut slot: i64 = __destructured__1_.slot;
    let mut body: Option<crate::std_runtime::Body> = __destructured__1_.body;
    if body.is_some() {
        let mut b = body.unwrap();
        crate::std_runtime::drop_body_platform_(b);
    };
}

pub fn deliver_remote(mut addr: i32, mut msg: crate::std_runtime::Dyn, mut from: i64) -> bool {
    return crate::std_runtime::__module_use1_0_().enqueue_remote(addr, msg, from);
}

pub fn kill_actor(mut addr: i32, mut reason: String) {
    crate::std_runtime::__module_use1_0_().kill(addr, reason);
}

pub fn mailbox_room(mut addr: i32) -> i32 {
    return crate::std_runtime::__module_use1_0_().room(addr);
}

pub fn mailbox_queued(mut addr: i32) -> i32 {
    return crate::std_runtime::__module_use1_0_().queued(addr);
}

pub fn current_pool() -> i32 {
    return crate::std_runtime::here_pool_platform_();
}

pub fn mailbox_dead(mut addr: i32) -> bool {
    return crate::std_runtime::__module_use1_0_().is_dead(addr);
}

pub fn identity_bits() -> i64 {
    return crate::std_runtime::fresh_bits();
}

pub fn actor_pool(mut addr: i32) -> i32 {
    return crate::std_runtime::__module_use1_0_().pool_of_actor(addr);
}

pub fn waiter_pool(mut wid: i32) -> i32 {
    return crate::std_runtime::__module_use1_0_().pool_of_waiter(wid);
}

pub fn spawn_inert() -> i32 {
    return crate::std_runtime::spawn_body(0i32, 0i32, crate::std_runtime::body_of_platform_(std::boxed::Box::new(move |mut kind: i32, mut slot: i64, mut value: crate::std_runtime::Dyn| {
        crate::std_runtime::drop_dyn_platform_(value)
    })));
}
