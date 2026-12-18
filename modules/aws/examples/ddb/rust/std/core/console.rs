
pub trait __Stateless_Console_: Send + Sync {
    fn print(&self, message: &str);
    fn printerr(&self, message: &str);
    fn readln(&self) -> Option<String>;
}

pub trait __Stateful_Console_: Send {
    fn print(&mut self, message: &str);
    fn printerr(&mut self, message: &str);
    fn readln(&mut self) -> Option<String>;
}

pub struct Console {
    inner: __Inner_Console_,
}

pub enum __Inner_Console_ {
    Shared(std::sync::Arc<dyn __Stateless_Console_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_Console_>>),
}

impl Clone for Console {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_Console_::Shared(h) => __Inner_Console_::Shared(h.clone()),
            __Inner_Console_::Locked(h) => __Inner_Console_::Locked(h.clone()),
        } }
    }
}

impl Console {
    pub fn shared<__H_: __Stateless_Console_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Console_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_Console_>) -> Self {
        Self { inner: __Inner_Console_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_Console_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Console_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_Console_>>) -> Self {
        Self { inner: __Inner_Console_::Locked(inner) }
    }
    pub fn print(&self, message: &str) {
        match &self.inner {
            __Inner_Console_::Shared(h) => h.print(message),
            __Inner_Console_::Locked(h) => h.lock().unwrap().print(message),
        }
    }
    pub fn printerr(&self, message: &str) {
        match &self.inner {
            __Inner_Console_::Shared(h) => h.printerr(message),
            __Inner_Console_::Locked(h) => h.lock().unwrap().printerr(message),
        }
    }
    pub fn readln(&self) -> Option<String> {
        match &self.inner {
            __Inner_Console_::Shared(h) => h.readln(),
            __Inner_Console_::Locked(h) => h.lock().unwrap().readln(),
        }
    }
}
crate::lent::lent_by_clone!([] Console);

/// The adapter a `use` of a platform handler of `Console` constructs [platform-abi].
pub struct __Platform_Console_<T>(pub T);
crate::lent::lent_by_ref!([T] __Platform_Console_<T>);

/// What a `threadsafe platform handler` of `Console` implements [platform-abi].
pub trait ConsolePlatformSync: Send + Sync {
    fn print(&self, message: &str);
    fn printerr(&self, message: &str);
    fn readln(&self) -> Option<String>;
}

impl<T: ConsolePlatformSync> __Stateless_Console_ for __Platform_Console_<T> {
    fn print(&self, message: &str) {
        self.0.print(message)
    }
    fn printerr(&self, message: &str) {
        self.0.printerr(message)
    }
    fn readln(&self) -> Option<String> {
        self.0.readln()
    }
}

pub type __Platform_StdConsole_ = crate::std_core_console::__Platform_Console_<crate::platform_std_core_console::StdConsole>;

impl __Platform_StdConsole_ {
    pub fn new() -> Self {
        crate::std_core_console::__Platform_Console_(crate::platform_std_core_console::StdConsole::new())
    }
}

pub fn println__Str_(console_: &crate::std_core_console::Console, message: &str) {
    console_.print(message);
    console_.print(&String::from("\n"));
}

pub fn println__T_<'i_, T: crate::lent::Own + 'i_>(console_: &crate::std_core_console::Console, mut value: crate::lent::Ref<'_, T>, to_str: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>) -> String) {
    crate::std_core_console::println__Str_(console_, &to_str(value));
}
