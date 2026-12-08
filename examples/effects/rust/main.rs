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
#[path = "hosttime.rs"]
pub mod hosttime;
#[path = "wire.rs"]
pub mod wire;
#[path = "std/core/basic.rs"]
pub mod std_core_basic;
#[path = "std/core/checked.rs"]
pub mod std_core_checked;
#[path = "std/core/compare.rs"]
pub mod std_core_compare;
#[path = "std/core/console.rs"]
pub mod std_core_console;
#[path = "std/core/index.rs"]
pub mod std_core_index;
#[path = "std/core/iterator.rs"]
pub mod std_core_iterator;
#[path = "std/core/list.rs"]
pub mod std_core_list;
#[path = "std/core/nonempty.rs"]
pub mod std_core_nonempty;
#[path = "std/core/string.rs"]
pub mod std_core_string;
#[path = "platform/std/core/console.rs"]
pub mod platform_std_core_console;
#[path = "platform/std/core/list.rs"]
pub mod platform_std_core_list;
#[path = "platform/std/core/string.rs"]
pub mod platform_std_core_string;

use crate::std_core_console::Console;
use crate::std_core_console::println__Str_;


pub trait __Stateless_Clock_: Send + Sync {
    fn now(&self) -> i32;
}

pub trait __Stateful_Clock_: Send {
    fn now(&mut self) -> i32;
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
    pub fn now(&self) -> i32 {
        match &self.inner {
            __Inner_Clock_::Shared(h) => h.now(),
            __Inner_Clock_::Locked(h) => h.lock().unwrap().now(),
        }
    }
}
crate::lent::lent_by_clone!([] Clock);

pub struct TickingClock {
    tick: i32,
}
crate::lent::lent_by_ref!([] TickingClock);

impl TickingClock {
    pub fn new() -> Self {
        Self {
            tick: 0i32
        }
    }
}

impl crate::__Stateful_Clock_ for TickingClock {
    fn now(&mut self) -> i32 {
        self.tick = i32::wrapping_add(self.tick, 5i32);
        return self.tick;
    }
}

pub fn stamp(clock_: &crate::Clock, console_: &crate::std_core_console::Console, label: &str) {
    let mut t: i32 = clock_.now();
    crate::banner(console_, &format!("{} at t={}", label, t));
}

pub fn banner(console_: &crate::std_core_console::Console, text: &str) {
    crate::std_core_console::println__Str_(console_, &format!("   {}", text));
}

pub trait __Stateless_Logger_: Send + Sync {
    fn log(&self, message: &str);
}

pub trait __Stateful_Logger_: Send {
    fn log(&mut self, message: &str);
}

pub struct Logger {
    inner: __Inner_Logger_,
}

pub enum __Inner_Logger_ {
    Shared(std::sync::Arc<dyn __Stateless_Logger_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_Logger_>>),
}

impl Clone for Logger {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_Logger_::Shared(h) => __Inner_Logger_::Shared(h.clone()),
            __Inner_Logger_::Locked(h) => __Inner_Logger_::Locked(h.clone()),
        } }
    }
}

impl Logger {
    pub fn shared<__H_: __Stateless_Logger_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Logger_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_Logger_>) -> Self {
        Self { inner: __Inner_Logger_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_Logger_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Logger_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_Logger_>>) -> Self {
        Self { inner: __Inner_Logger_::Locked(inner) }
    }
    pub fn log(&self, message: &str) {
        match &self.inner {
            __Inner_Logger_::Shared(h) => h.log(message),
            __Inner_Logger_::Locked(h) => h.lock().unwrap().log(message),
        }
    }
}
crate::lent::lent_by_clone!([] Logger);

#[derive(Clone)]
pub struct PlainLogger {
    __dep0_: crate::std_core_console::Console,
}
crate::lent::lent_by_clone!([] PlainLogger);

impl PlainLogger {
    pub fn new(__dep0_: crate::std_core_console::Console) -> Self {
        Self {
            __dep0_
        }
    }
}

impl crate::__Stateless_Logger_ for PlainLogger {
    fn log(&self, message: &str) {
        crate::std_core_console::println__Str_(&self.__dep0_, &format!("   {}", message));
    }
}

#[derive(Clone)]
pub struct QuietLogger {
}
crate::lent::lent_by_clone!([] QuietLogger);

impl QuietLogger {
    pub fn new() -> Self {
        Self {
            
        }
    }
}

impl crate::__Stateless_Logger_ for QuietLogger {
    fn log(&self, message: &str) {
    }
}

#[derive(Clone)]
pub struct Stamped {
    __dep0_: crate::Logger,
    __dep1_: crate::Clock,
}
crate::lent::lent_by_clone!([] Stamped);

impl Stamped {
    pub fn new(__dep0_: crate::Logger, __dep1_: crate::Clock) -> Self {
        Self {
            __dep0_,
            __dep1_
        }
    }
}

impl crate::__Stateless_Logger_ for Stamped {
    fn log(&self, message: &str) {
        self.__dep0_.log(&format!("[t={}] {}", self.__dep1_.now(), message));
    }
}

pub struct Numbered {
    __dep0_: crate::Logger,
    seen: i32,
}
crate::lent::lent_by_ref!([] Numbered);

impl Numbered {
    pub fn new(__dep0_: crate::Logger) -> Self {
        Self {
            __dep0_,
            seen: 0i32
        }
    }
}

impl crate::__Stateful_Logger_ for Numbered {
    fn log(&mut self, message: &str) {
        self.seen = i32::wrapping_add(self.seen, 1i32);
        self.__dep0_.log(&format!("#{} {}", self.seen, message));
    }
}

pub fn work(logger_: &crate::Logger, step: &str) {
    logger_.log(step);
}

pub fn interception(logger_: &crate::Logger, clock_: &crate::Clock) {
    crate::work(logger_, &String::from("4. plain"));
    let mut __use__1_: crate::Stamped = crate::Stamped::new(logger_.clone(), clock_.clone());
    let __handle__2_ = crate::Logger::shared(__use__1_);
    crate::work(&__handle__2_, &String::from("4. stamped"));
    let mut __use__3_: crate::Numbered = crate::Numbered::new(__handle__2_.clone());
    let __handle__4_ = crate::Logger::locked(__use__3_);
    crate::work(&__handle__4_, &String::from("4. numbered, then stamped"));
    crate::work(&__handle__4_, &String::from("4. and again"));
}

pub fn scoping(logger_: &crate::Logger) {
    crate::work(logger_, &String::from("5. before the block"));
    {
        let mut __use__1_: crate::QuietLogger = crate::QuietLogger::new();
        let __handle__2_ = crate::Logger::shared(__use__1_);
        crate::work(&__handle__2_, &String::from("5. this line is swallowed"));
    };
    crate::work(logger_, &String::from("5. after the block, logging again"));
}

pub trait __Stateless_Audit_: Send + Sync {
    fn record(&self, what: &str);
}

pub trait __Stateful_Audit_: Send {
    fn record(&mut self, what: &str);
}

pub struct Audit {
    inner: __Inner_Audit_,
}

pub enum __Inner_Audit_ {
    Shared(std::sync::Arc<dyn __Stateless_Audit_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_Audit_>>),
}

impl Clone for Audit {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_Audit_::Shared(h) => __Inner_Audit_::Shared(h.clone()),
            __Inner_Audit_::Locked(h) => __Inner_Audit_::Locked(h.clone()),
        } }
    }
}

impl Audit {
    pub fn shared<__H_: __Stateless_Audit_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Audit_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_Audit_>) -> Self {
        Self { inner: __Inner_Audit_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_Audit_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Audit_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_Audit_>>) -> Self {
        Self { inner: __Inner_Audit_::Locked(inner) }
    }
    pub fn record(&self, what: &str) {
        match &self.inner {
            __Inner_Audit_::Shared(h) => h.record(what),
            __Inner_Audit_::Locked(h) => h.lock().unwrap().record(what),
        }
    }
}
crate::lent::lent_by_clone!([] Audit);

pub trait __Stateless_Metrics_: Send + Sync {
    fn record(&self, what: &str);
}

pub trait __Stateful_Metrics_: Send {
    fn record(&mut self, what: &str);
}

pub struct Metrics {
    inner: __Inner_Metrics_,
}

pub enum __Inner_Metrics_ {
    Shared(std::sync::Arc<dyn __Stateless_Metrics_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_Metrics_>>),
}

impl Clone for Metrics {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_Metrics_::Shared(h) => __Inner_Metrics_::Shared(h.clone()),
            __Inner_Metrics_::Locked(h) => __Inner_Metrics_::Locked(h.clone()),
        } }
    }
}

impl Metrics {
    pub fn shared<__H_: __Stateless_Metrics_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Metrics_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_Metrics_>) -> Self {
        Self { inner: __Inner_Metrics_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_Metrics_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Metrics_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_Metrics_>>) -> Self {
        Self { inner: __Inner_Metrics_::Locked(inner) }
    }
    pub fn record(&self, what: &str) {
        match &self.inner {
            __Inner_Metrics_::Shared(h) => h.record(what),
            __Inner_Metrics_::Locked(h) => h.lock().unwrap().record(what),
        }
    }
}
crate::lent::lent_by_clone!([] Metrics);

#[derive(Clone)]
pub struct ConsoleAudit {
    __dep0_: crate::std_core_console::Console,
}
crate::lent::lent_by_clone!([] ConsoleAudit);

impl ConsoleAudit {
    pub fn new(__dep0_: crate::std_core_console::Console) -> Self {
        Self {
            __dep0_
        }
    }
}

impl crate::__Stateless_Audit_ for ConsoleAudit {
    fn record(&self, what: &str) {
        crate::std_core_console::println__Str_(&self.__dep0_, &format!("   audit: {}", what));
    }
}

#[derive(Clone)]
pub struct ConsoleMetrics {
    __dep0_: crate::std_core_console::Console,
}
crate::lent::lent_by_clone!([] ConsoleMetrics);

impl ConsoleMetrics {
    pub fn new(__dep0_: crate::std_core_console::Console) -> Self {
        Self {
            __dep0_
        }
    }
}

impl crate::__Stateless_Metrics_ for ConsoleMetrics {
    fn record(&self, what: &str) {
        crate::std_core_console::println__Str_(&self.__dep0_, &format!("   metric: {}", what));
    }
}

pub fn audit_only(audit_: &crate::Audit, what: &str) {
    audit_.record(what);
}

pub fn audit_and_measure(audit_: &crate::Audit, metrics_: &crate::Metrics, what: &str) {
    audit_.record(what);
    metrics_.record(what);
}

pub trait __Stateless_Setting_<T: 'static + crate::lent::Lent>: Send + Sync {
    fn setting(&self, copy: &mut dyn FnMut(crate::lent::Ref<'_, T>) -> T) -> T;
}

pub trait __Stateful_Setting_<T: 'static + crate::lent::Lent>: Send {
    fn setting(&mut self, copy: &mut dyn FnMut(crate::lent::Ref<'_, T>) -> T) -> T;
}

pub struct Setting<T: 'static + crate::lent::Lent> {
    inner: __Inner_Setting_<T>,
}

pub enum __Inner_Setting_<T: 'static + crate::lent::Lent> {
    Shared(std::sync::Arc<dyn __Stateless_Setting_<T>>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_Setting_<T>>>),
}

impl<T: 'static + crate::lent::Lent> Clone for Setting<T> {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_Setting_::Shared(h) => __Inner_Setting_::Shared(h.clone()),
            __Inner_Setting_::Locked(h) => __Inner_Setting_::Locked(h.clone()),
        } }
    }
}

impl<T: 'static + crate::lent::Lent> Setting<T> {
    pub fn shared<__H_: __Stateless_Setting_<T> + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Setting_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_Setting_<T>>) -> Self {
        Self { inner: __Inner_Setting_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_Setting_<T> + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Setting_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_Setting_<T>>>) -> Self {
        Self { inner: __Inner_Setting_::Locked(inner) }
    }
    pub fn setting(&self, copy: &mut dyn FnMut(crate::lent::Ref<'_, T>) -> T) -> T {
        match &self.inner {
            __Inner_Setting_::Shared(h) => h.setting(copy),
            __Inner_Setting_::Locked(h) => h.lock().unwrap().setting(copy),
        }
    }
}
crate::lent::lent_by_clone!([T: 'static + crate::lent::Lent] Setting<T>);

#[derive(Clone)]
pub struct Fixed<T: crate::lent::Own + Send + Sync + 'static> {
    value: T,
}
crate::lent::lent_by_clone!([T: crate::lent::Own + Send + Sync + 'static] Fixed<T>);

impl<T: crate::lent::Own + Send + Sync + 'static> Fixed<T> {
    pub fn new(value: T) -> Self {
        Self {
            value
        }
    }
}

impl<T: crate::lent::Own + Send + Sync + 'static> crate::__Stateless_Setting_<T> for Fixed<T> {
    fn setting(&self, copy: &mut dyn FnMut(crate::lent::Ref<'_, T>) -> T) -> T {
        return copy(crate::lent::LentAt::lend(&*&self.value));
    }
}

pub fn settings(setting_: &crate::Setting<i32>, setting_1_: &crate::Setting<String>, console_: &crate::std_core_console::Console) {
    let mut retries: i32 = setting_.setting(&mut |__a0_: i32| __a0_);
    let mut region: String = setting_1_.setting(&mut |__a0_: &str| (__a0_).to_string());
    crate::std_core_console::println__Str_(console_, &format!("   retries={} region={}", retries, region));
}

pub fn main() {
    let mut __use__1_: crate::std_core_console::__Platform_StdConsole_ = crate::std_core_console::__Platform_StdConsole_::new();
    let __handle__2_ = crate::std_core_console::Console::shared(__use__1_);
    let mut __use__3_: crate::TickingClock = crate::TickingClock::new();
    let __handle__4_ = crate::Clock::locked(__use__3_);
    crate::std_core_console::println__Str_(&__handle__2_, &format!("1. the clock reads {}, then {}", __handle__4_.now(), __handle__4_.now()));
    crate::std_core_console::println__Str_(&__handle__2_, &String::from("2. two effects in one signature:"));
    crate::stamp(&__handle__4_, &__handle__2_, &String::from("2. a labelled moment"));
    crate::std_core_console::println__Str_(&__handle__2_, &String::from("3. a logger whose handler needs the console:"));
    let mut __use__5_: crate::PlainLogger = crate::PlainLogger::new(__handle__2_.clone());
    let __handle__6_ = crate::Logger::shared(__use__5_);
    crate::work(&__handle__6_, &String::from("3. logged through the console"));
    crate::std_core_console::println__Str_(&__handle__2_, &String::from("4. interception — each `use` wraps the one before it:"));
    crate::interception(&__handle__6_, &__handle__4_);
    crate::std_core_console::println__Str_(&__handle__2_, &String::from("5. shadowing is not wrapping:"));
    crate::scoping(&__handle__6_);
    crate::std_core_console::println__Str_(&__handle__2_, &String::from("6. two effects, one member name:"));
    let mut __use__7_: crate::ConsoleAudit = crate::ConsoleAudit::new(__handle__2_.clone());
    let __handle__8_ = crate::Audit::shared(__use__7_);
    crate::audit_only(&__handle__8_, &String::from("6. audited only"));
    let mut __use__9_: crate::ConsoleMetrics = crate::ConsoleMetrics::new(__handle__2_.clone());
    let __handle__10_ = crate::Metrics::shared(__use__9_);
    crate::audit_and_measure(&__handle__8_, &__handle__10_, &String::from("6. audited and measured"));
    crate::std_core_console::println__Str_(&__handle__2_, &String::from("7. two instances of one generic effect:"));
    let mut __use__11_: crate::Fixed<i32> = crate::Fixed::new(3i32);
    let __handle__12_ = crate::Setting::shared(__use__11_);
    let mut __use__13_: crate::Fixed<String> = crate::Fixed::new(String::from("eu-west-1"));
    let __handle__14_ = crate::Setting::shared(__use__13_);
    crate::settings(&__handle__12_, &__handle__14_, &__handle__2_);
}
