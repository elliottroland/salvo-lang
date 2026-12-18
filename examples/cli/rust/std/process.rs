
pub trait __Stateless_Process_: Send + Sync {
    fn exit(&self, code: i32);
}

pub trait __Stateful_Process_: Send {
    fn exit(&mut self, code: i32);
}

pub struct Process {
    inner: __Inner_Process_,
}

pub enum __Inner_Process_ {
    Shared(std::sync::Arc<dyn __Stateless_Process_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_Process_>>),
}

impl Clone for Process {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_Process_::Shared(h) => __Inner_Process_::Shared(h.clone()),
            __Inner_Process_::Locked(h) => __Inner_Process_::Locked(h.clone()),
        } }
    }
}

impl Process {
    pub fn shared<__H_: __Stateless_Process_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Process_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_Process_>) -> Self {
        Self { inner: __Inner_Process_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_Process_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Process_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_Process_>>) -> Self {
        Self { inner: __Inner_Process_::Locked(inner) }
    }
    pub fn exit(&self, code: i32) {
        match &self.inner {
            __Inner_Process_::Shared(h) => h.exit(code),
            __Inner_Process_::Locked(h) => h.lock().unwrap().exit(code),
        }
    }
}
crate::lent::lent_by_clone!([] Process);

/// The adapter a `use` of a platform handler of `Process` constructs [platform-abi].
pub struct __Platform_Process_<T>(pub T);
crate::lent::lent_by_ref!([T] __Platform_Process_<T>);

/// What a `threadsafe platform handler` of `Process` implements [platform-abi].
pub trait ProcessPlatformSync: Send + Sync {
    fn exit(&self, code: i32) -> !;
}

impl<T: ProcessPlatformSync> __Stateless_Process_ for __Platform_Process_<T> {
    fn exit(&self, code: i32) {
        self.0.exit(code)
    }
}

pub type __Platform_HostProcess_ = crate::std_process::__Platform_Process_<crate::platform_std_process::HostProcess>;

impl __Platform_HostProcess_ {
    pub fn new() -> Self {
        crate::std_process::__Platform_Process_(crate::platform_std_process::HostProcess::new())
    }
}
