use crate::std_core_bytes::Bytes;
use crate::std_core_list::List_get_platform_;
use crate::std_runtime::Parker;
use crate::std_core_list::add_platform_;
use crate::std_core_bytes::append_platform_;
use crate::std_core_bytes::bytes_of;
use crate::std_runtime::external_begin;
use crate::std_runtime::external_end;
use crate::std_core_bytes::get_platform_;
use crate::std_core_bytes::index_of_platform_;
use crate::std_core_bytes::mut_bytes;
use crate::std_runtime::park_platform_;
use crate::std_core_list::remove_at_platform_;
use crate::std_core_bytes::slice_platform_;
use crate::std_runtime::start_thread_platform_;
use crate::std_core_bytes::str_of_bytes_platform_;
use crate::std_runtime::this_parker_platform_;
use crate::std_runtime::unpark_platform_;


pub fn __module_use0_() -> &'static std::sync::Arc<std::sync::Mutex<crate::std_runtime_streams::Streams>> {
    static CELL: std::sync::OnceLock<std::sync::Arc<std::sync::Mutex<crate::std_runtime_streams::Streams>>> = std::sync::OnceLock::new();
    CELL.get_or_init(|| std::sync::Arc::new(std::sync::Mutex::new(crate::std_runtime_streams::Streams::new())))
}

pub fn __module_use0_0_() -> &'static crate::std_runtime_streams::StreamTable {
    static CELL: std::sync::OnceLock<crate::std_runtime_streams::StreamTable> = std::sync::OnceLock::new();
    CELL.get_or_init(|| crate::std_runtime_streams::StreamTable::share_locked(crate::std_runtime_streams::__module_use0_().clone()))
}

/// [platform-type] The host's `HostIn`.
pub use crate::platform_std_runtime_streams::HostIn;
const _: fn() = || { fn __contract_<T: Send + 'static + crate::lent::LentMut>() {} __contract_::<HostIn>(); };

/// [platform-type] The host's `HostOut`.
pub use crate::platform_std_runtime_streams::HostOut;
const _: fn() = || { fn __contract_<T: Send + 'static + crate::lent::LentMut>() {} __contract_::<HostOut>(); };

#[derive(Clone, Debug, PartialEq)]
pub struct HostRead {
    pub data: crate::std_core_bytes::Bytes,
    pub error: Option<String>,
}
crate::lent::lent_by_clone!([] HostRead);

impl crate::wire::__Wire_ for HostRead {
    fn __name_() -> String {
        "HostRead".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.data, out);
        crate::wire::__Wire_::__enc_(&self.error, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            data: crate::wire::__Wire_::__dec_(r)?,
            error: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn host_read_platform_(h: &mut crate::std_runtime_streams::HostIn, mut max: i32) -> crate::std_runtime_streams::HostRead {
    crate::platform_std_runtime_streams::host_read(h, max)
}

pub fn host_close_in_platform_(mut h: crate::std_runtime_streams::HostIn) {
    crate::platform_std_runtime_streams::host_close_in(h)
}

pub fn host_write_platform_(h: &mut crate::std_runtime_streams::HostOut, data: &crate::std_core_bytes::Bytes) -> Option<String> {
    crate::platform_std_runtime_streams::host_write(h, data)
}

pub fn host_flush_platform_(h: &mut crate::std_runtime_streams::HostOut) -> Option<String> {
    crate::platform_std_runtime_streams::host_flush(h)
}

pub fn host_close_out_platform_(mut h: crate::std_runtime_streams::HostOut) -> Option<String> {
    crate::platform_std_runtime_streams::host_close_out(h)
}

pub fn host_bytes_in_platform_(mut data: crate::std_core_bytes::Bytes) -> crate::std_runtime_streams::HostIn {
    crate::platform_std_runtime_streams::host_bytes_in(data)
}

pub fn not_ours_platform_(mut handle: i64) {
    crate::platform_std_runtime_streams::not_ours(handle)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Fault {
    pub utf8: bool,
    pub message: String,
}
crate::lent::lent_by_clone!([] Fault);

impl crate::wire::__Wire_ for Fault {
    fn __name_() -> String {
        "Fault§std.runtime.streams".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.utf8, out);
        crate::wire::__Wire_::__enc_(&self.message, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            utf8: crate::wire::__Wire_::__dec_(r)?,
            message: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub struct InEntry {
    pub source: String,
    pub host: crate::std_runtime_streams::HostIn,
    pub position: i64,
    pub ahead: crate::std_core_bytes::Bytes,
    pub failed: Option<crate::std_runtime_streams::Fault>,
}
crate::lent::lent_by_ref!([] InEntry);

impl std::fmt::Debug for InEntry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InEntry")
            .field("source", &self.source)
            .field("host", &"<opaque>")
            .field("position", &self.position)
            .field("ahead", &self.ahead)
            .field("failed", &self.failed)
            .finish()
    }
}

pub struct OutEntry {
    pub source: String,
    pub host: crate::std_runtime_streams::HostOut,
    pub position: i64,
    pub failed: Option<crate::std_runtime_streams::Fault>,
}
crate::lent::lent_by_ref!([] OutEntry);

impl std::fmt::Debug for OutEntry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OutEntry")
            .field("source", &self.source)
            .field("host", &"<opaque>")
            .field("position", &self.position)
            .field("failed", &self.failed)
            .finish()
    }
}

pub fn drop_in_entry(mut e: crate::std_runtime_streams::InEntry) {
    let mut __destructured__1_: crate::std_runtime_streams::InEntry = e;
    let mut source: String = __destructured__1_.source;
    let mut host: crate::std_runtime_streams::HostIn = __destructured__1_.host;
    let mut position: i64 = __destructured__1_.position;
    let mut ahead: crate::std_core_bytes::Bytes = __destructured__1_.ahead;
    let mut failed: Option<crate::std_runtime_streams::Fault> = __destructured__1_.failed;
    crate::std_runtime_streams::host_close_in_platform_(host);
}

pub fn drop_out_entry(mut e: crate::std_runtime_streams::OutEntry) {
    let mut __destructured__1_: crate::std_runtime_streams::OutEntry = e;
    let mut source: String = __destructured__1_.source;
    let mut host: crate::std_runtime_streams::HostOut = __destructured__1_.host;
    let mut position: i64 = __destructured__1_.position;
    let mut failed: Option<crate::std_runtime_streams::Fault> = __destructured__1_.failed;
    let mut _closed: Option<String> = crate::std_runtime_streams::host_close_out_platform_(host);
}

#[derive(Clone, Debug, PartialEq)]
pub struct Busy {
}
crate::lent::lent_by_clone!([] Busy);

impl crate::wire::__Wire_ for Busy {
    fn __name_() -> String {
        "Busy".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Unknown {
}
crate::lent::lent_by_clone!([] Unknown);

impl crate::wire::__Wire_ for Unknown {
    fn __name_() -> String {
        "Unknown".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
        })
    }
}

pub struct Pending {
    pub handle: i64,
    pub done: crate::scheduler::SalvoReply,
}
crate::lent::lent_by_ref!([] Pending);

impl std::fmt::Debug for Pending {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Pending")
            .field("handle", &self.handle)
            .field("done", &"<opaque>")
            .finish()
    }
}

impl crate::wire::__Wire_ for Pending {
    fn __name_() -> String {
        "Pending".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.handle, out);
        crate::wire::__Wire_::__enc_(&self.done, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            handle: crate::wire::__Wire_::__dec_(r)?,
            done: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn drop_pending(mut p: crate::std_runtime_streams::Pending) {
    let mut __destructured__1_: crate::std_runtime_streams::Pending = p;
    let mut handle: i64 = __destructured__1_.handle;
    let mut done: crate::scheduler::SalvoReply = __destructured__1_.done;
    crate::scheduler::salvo_reply_wire::<crate::std_runtime_streams::Chunk>(done, crate::std_runtime_streams::Chunk { data: crate::std_core_bytes::bytes_of(crate::lent::SalvoArray(vec![])), end: true, fault: None, source: String::from("") });
}

pub trait __Stateless_StreamTable_: Send + Sync {
    fn next_handle(&self) -> i64;
    fn put_in(&self, handle: i64, e: crate::std_runtime_streams::InEntry);
    fn put_out(&self, handle: i64, e: crate::std_runtime_streams::OutEntry);
    fn take_in(&self, handle: i64, me: crate::std_runtime::Parker) -> crate::std_runtime_streams::TakenIn;
    fn take_out(&self, handle: i64, me: crate::std_runtime::Parker) -> crate::std_runtime_streams::TakenOut;
    fn forget(&self, handle: i64);
    fn add_pending(&self, p: crate::std_runtime_streams::Pending);
    fn take_pending(&self, handle: i64) -> Option<crate::std_runtime_streams::Pending>;
}

pub trait __Stateful_StreamTable_: Send {
    fn next_handle(&mut self) -> i64;
    fn put_in(&mut self, handle: i64, e: crate::std_runtime_streams::InEntry);
    fn put_out(&mut self, handle: i64, e: crate::std_runtime_streams::OutEntry);
    fn take_in(&mut self, handle: i64, me: crate::std_runtime::Parker) -> crate::std_runtime_streams::TakenIn;
    fn take_out(&mut self, handle: i64, me: crate::std_runtime::Parker) -> crate::std_runtime_streams::TakenOut;
    fn forget(&mut self, handle: i64);
    fn add_pending(&mut self, p: crate::std_runtime_streams::Pending);
    fn take_pending(&mut self, handle: i64) -> Option<crate::std_runtime_streams::Pending>;
}

pub struct StreamTable {
    inner: __Inner_StreamTable_,
}

pub enum __Inner_StreamTable_ {
    Shared(std::sync::Arc<dyn __Stateless_StreamTable_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_StreamTable_>>),
}

impl Clone for StreamTable {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_StreamTable_::Shared(h) => __Inner_StreamTable_::Shared(h.clone()),
            __Inner_StreamTable_::Locked(h) => __Inner_StreamTable_::Locked(h.clone()),
        } }
    }
}

impl StreamTable {
    pub fn shared<__H_: __Stateless_StreamTable_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_StreamTable_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_StreamTable_>) -> Self {
        Self { inner: __Inner_StreamTable_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_StreamTable_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_StreamTable_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_StreamTable_>>) -> Self {
        Self { inner: __Inner_StreamTable_::Locked(inner) }
    }
    pub fn next_handle(&self) -> i64 {
        match &self.inner {
            __Inner_StreamTable_::Shared(h) => h.next_handle(),
            __Inner_StreamTable_::Locked(h) => h.lock().unwrap().next_handle(),
        }
    }
    pub fn put_in(&self, handle: i64, e: crate::std_runtime_streams::InEntry) {
        match &self.inner {
            __Inner_StreamTable_::Shared(h) => h.put_in(handle, e),
            __Inner_StreamTable_::Locked(h) => h.lock().unwrap().put_in(handle, e),
        }
    }
    pub fn put_out(&self, handle: i64, e: crate::std_runtime_streams::OutEntry) {
        match &self.inner {
            __Inner_StreamTable_::Shared(h) => h.put_out(handle, e),
            __Inner_StreamTable_::Locked(h) => h.lock().unwrap().put_out(handle, e),
        }
    }
    pub fn take_in(&self, handle: i64, me: crate::std_runtime::Parker) -> crate::std_runtime_streams::TakenIn {
        match &self.inner {
            __Inner_StreamTable_::Shared(h) => h.take_in(handle, me),
            __Inner_StreamTable_::Locked(h) => h.lock().unwrap().take_in(handle, me),
        }
    }
    pub fn take_out(&self, handle: i64, me: crate::std_runtime::Parker) -> crate::std_runtime_streams::TakenOut {
        match &self.inner {
            __Inner_StreamTable_::Shared(h) => h.take_out(handle, me),
            __Inner_StreamTable_::Locked(h) => h.lock().unwrap().take_out(handle, me),
        }
    }
    pub fn forget(&self, handle: i64) {
        match &self.inner {
            __Inner_StreamTable_::Shared(h) => h.forget(handle),
            __Inner_StreamTable_::Locked(h) => h.lock().unwrap().forget(handle),
        }
    }
    pub fn add_pending(&self, p: crate::std_runtime_streams::Pending) {
        match &self.inner {
            __Inner_StreamTable_::Shared(h) => h.add_pending(p),
            __Inner_StreamTable_::Locked(h) => h.lock().unwrap().add_pending(p),
        }
    }
    pub fn take_pending(&self, handle: i64) -> Option<crate::std_runtime_streams::Pending> {
        match &self.inner {
            __Inner_StreamTable_::Shared(h) => h.take_pending(handle),
            __Inner_StreamTable_::Locked(h) => h.lock().unwrap().take_pending(handle),
        }
    }
}
crate::lent::lent_by_clone!([] StreamTable);

pub struct Streams {
    next: i64,
    in_keys: Vec<i64>,
    ins: Vec<crate::std_runtime_streams::InEntry>,
    out_keys: Vec<i64>,
    outs: Vec<crate::std_runtime_streams::OutEntry>,
    busy: Vec<i64>,
    waiting: Vec<crate::std_runtime::Parker>,
    pending: Vec<crate::std_runtime_streams::Pending>,
}
crate::lent::lent_by_ref!([] Streams);

impl Streams {
    pub fn new() -> Self {
        Self {
            next: 0i64,
            in_keys: vec![],
            ins: vec![],
            out_keys: vec![],
            outs: vec![],
            busy: vec![],
            waiting: vec![],
            pending: vec![]
        }
    }
}

impl crate::std_runtime_streams::__Stateful_StreamTable_ for Streams {
    fn next_handle(&mut self) -> i64 {
        self.next = i64::wrapping_add(self.next, 1i64);
        return self.next;
    }
    fn put_in(&mut self, handle: i64, e: crate::std_runtime_streams::InEntry) {
        let mut e = e;
        crate::std_runtime_streams::unbusy(&mut self.busy, &mut self.waiting, handle);
        crate::std_core_list::add_platform_::<i64>(&mut self.in_keys, handle);
        crate::std_core_list::add_platform_::<crate::std_runtime_streams::InEntry>(&mut self.ins, e);
    }
    fn put_out(&mut self, handle: i64, e: crate::std_runtime_streams::OutEntry) {
        let mut e = e;
        crate::std_runtime_streams::unbusy(&mut self.busy, &mut self.waiting, handle);
        crate::std_core_list::add_platform_::<i64>(&mut self.out_keys, handle);
        crate::std_core_list::add_platform_::<crate::std_runtime_streams::OutEntry>(&mut self.outs, e);
    }
    fn take_in(&mut self, handle: i64, me: crate::std_runtime::Parker) -> crate::std_runtime_streams::TakenIn {
        let mut at: i32 = crate::std_runtime_streams::index_in(&self.in_keys, handle);
        if (at >= 0i32) {
            let mut _k: Option<i64> = crate::std_core_list::remove_at_platform_::<i64>(&mut self.in_keys, at);
            crate::std_core_list::add_platform_::<i64>(&mut self.busy, handle);
            return crate::std_runtime_streams::TakenIn::InEntry({
                let mut __pick1_: Option<crate::std_runtime_streams::InEntry> = crate::std_core_list::remove_at_platform_::<crate::std_runtime_streams::InEntry>(&mut self.ins, at);
                if __pick1_.is_some() {
                    let mut __kept1_ = __pick1_.unwrap();
                    __kept1_
                } else {
                    panic!("salvo: unreachable at std.runtime.streams:231:42")
                }
            });
        };
        if (crate::std_runtime_streams::index_in(&self.busy, handle) >= 0i32) {
            crate::std_core_list::add_platform_::<crate::std_runtime::Parker>(&mut self.waiting, me);
            return crate::std_runtime_streams::TakenIn::Busy(crate::std_runtime_streams::Busy {});
        };
        return crate::std_runtime_streams::TakenIn::Unknown(crate::std_runtime_streams::Unknown {});
    }
    fn take_out(&mut self, handle: i64, me: crate::std_runtime::Parker) -> crate::std_runtime_streams::TakenOut {
        let mut at: i32 = crate::std_runtime_streams::index_in(&self.out_keys, handle);
        if (at >= 0i32) {
            let mut _k: Option<i64> = crate::std_core_list::remove_at_platform_::<i64>(&mut self.out_keys, at);
            crate::std_core_list::add_platform_::<i64>(&mut self.busy, handle);
            return crate::std_runtime_streams::TakenOut::OutEntry({
                let mut __pick2_: Option<crate::std_runtime_streams::OutEntry> = crate::std_core_list::remove_at_platform_::<crate::std_runtime_streams::OutEntry>(&mut self.outs, at);
                if __pick2_.is_some() {
                    let mut __kept2_ = __pick2_.unwrap();
                    __kept2_
                } else {
                    panic!("salvo: unreachable at std.runtime.streams:245:43")
                }
            });
        };
        if (crate::std_runtime_streams::index_in(&self.busy, handle) >= 0i32) {
            crate::std_core_list::add_platform_::<crate::std_runtime::Parker>(&mut self.waiting, me);
            return crate::std_runtime_streams::TakenOut::Busy(crate::std_runtime_streams::Busy {});
        };
        return crate::std_runtime_streams::TakenOut::Unknown(crate::std_runtime_streams::Unknown {});
    }
    fn forget(&mut self, handle: i64) {
        crate::std_runtime_streams::unbusy(&mut self.busy, &mut self.waiting, handle);
    }
    fn add_pending(&mut self, p: crate::std_runtime_streams::Pending) {
        crate::std_core_list::add_platform_::<crate::std_runtime_streams::Pending>(&mut self.pending, p);
    }
    fn take_pending(&mut self, handle: i64) -> Option<crate::std_runtime_streams::Pending> {
        let mut i: i32 = 0i32;
        loop {
            if !((i < crate::std_core_list::size_platform_::<crate::std_runtime_streams::Pending>(&self.pending))) {
                break;
            };
            if ({
                let mut __proj__1_: &crate::std_runtime_streams::Pending = {
                    let mut __pick3_: Option<&crate::std_runtime_streams::Pending> = { match crate::std_core_list::List_get_platform_::<_, crate::seq::Owned>(&self.pending, i) { Some(__l1__) => Some(&self.pending[__l1__]), None => None } };
                    if __pick3_.is_some() {
                        let mut __kept3_ = __pick3_.unwrap();
                        __kept3_
                    } else {
                        panic!("salvo: unreachable at std.runtime.streams:265:36")
                    }
                };
                __proj__1_.handle
            } == handle) {
                return crate::std_core_list::remove_at_platform_::<crate::std_runtime_streams::Pending>(&mut self.pending, i);
            };
            i = i32::wrapping_add(i, 1i32);
        }
        return None;
    }
}

pub fn index_in(keys: &Vec<i64>, mut handle: i64) -> i32 {
    let mut i: i32 = 0i32;
    loop {
        if !((i < crate::std_core_list::size_platform_::<i64>(keys))) {
            break;
        };
        if ({
            let mut __pick4_: Option<i64> = crate::std_core_list::List_get_platform_::<_, crate::seq::Stored>(keys, i);
            if __pick4_.is_some() {
                let mut __kept4_ = __pick4_.unwrap();
                __kept4_
            } else {
                panic!("salvo: unreachable at std.runtime.streams:279:29")
            }
        } == handle) {
            return i;
        };
        i = i32::wrapping_add(i, 1i32);
    }
    return i32::wrapping_neg(1i32);
}

pub fn unbusy(busy: &mut Vec<i64>, waiting: &mut Vec<crate::std_runtime::Parker>, mut handle: i64) {
    let mut at: i32 = crate::std_runtime_streams::index_in(&*busy, handle);
    if (at >= 0i32) {
        let mut _h: Option<i64> = crate::std_core_list::remove_at_platform_::<i64>(&mut *busy, at);
    };
    loop {
        if !((crate::std_core_list::size_platform_::<crate::std_runtime::Parker>(&*waiting) > 0i32)) {
            break;
        };
        { let __arg1__ = {
            let mut __pick5_: Option<crate::std_runtime::Parker> = crate::std_core_list::remove_at_platform_::<crate::std_runtime::Parker>(&mut *waiting, 0i32);
            if __pick5_.is_some() {
                let mut __kept5_ = __pick5_.unwrap();
                __kept5_
            } else {
                panic!("salvo: unreachable at std.runtime.streams:296:41")
            }
        }; crate::std_runtime::unpark_platform_(&__arg1__) };
    }
}

pub fn fresh_handle() -> i64 {
    return crate::std_runtime_streams::__module_use0_0_().next_handle();
}

pub fn register_in(mut source: String, mut host: crate::std_runtime_streams::HostIn, mut position: i64) -> i64 {
    let mut handle: i64 = crate::std_runtime_streams::fresh_handle();
    crate::std_runtime_streams::__module_use0_0_().put_in(handle, crate::std_runtime_streams::InEntry { source: source, host: host, position: position, ahead: crate::std_core_bytes::mut_bytes(crate::lent::SalvoArray(vec![])), failed: None });
    return handle;
}

pub fn register_out(mut source: String, mut host: crate::std_runtime_streams::HostOut, mut position: i64) -> i64 {
    let mut handle: i64 = crate::std_runtime_streams::fresh_handle();
    crate::std_runtime_streams::__module_use0_0_().put_out(handle, crate::std_runtime_streams::OutEntry { source: source, host: host, position: position, failed: None });
    return handle;
}

pub fn register_bytes(mut data: crate::std_core_bytes::Bytes) -> i64 {
    return crate::std_runtime_streams::register_in(String::from("<bytes>"), crate::std_runtime_streams::host_bytes_in_platform_(data), 0i64);
}

pub fn checkout_in(mut handle: i64) -> crate::std_runtime_streams::InEntry {
    loop {
        let mut got: crate::std_runtime_streams::TakenIn = crate::std_runtime_streams::__module_use0_0_().take_in(handle, crate::std_runtime::this_parker_platform_());
        if matches!(got, crate::std_runtime_streams::TakenIn::InEntry(_)) {
            let mut e = match got { crate::std_runtime_streams::TakenIn::InEntry(__v_) => __v_, _ => unreachable!() };
            return e;
        };
        if matches!(got, crate::std_runtime_streams::TakenIn::Unknown(_)) {
            let mut got__1_ = match &got { crate::std_runtime_streams::TakenIn::Unknown(__v_) => __v_, _ => unreachable!() };
            crate::std_runtime_streams::not_ours_platform_(handle);
        };
        crate::std_runtime::park_platform_(&crate::std_runtime::this_parker_platform_());
    }
    panic!("salvo: unreachable at std.runtime.streams:357:5");
    return crate::std_runtime_streams::checkout_in(handle);
}

pub fn checkout_out(mut handle: i64) -> crate::std_runtime_streams::OutEntry {
    loop {
        let mut got: crate::std_runtime_streams::TakenOut = crate::std_runtime_streams::__module_use0_0_().take_out(handle, crate::std_runtime::this_parker_platform_());
        if matches!(got, crate::std_runtime_streams::TakenOut::OutEntry(_)) {
            let mut e = match got { crate::std_runtime_streams::TakenOut::OutEntry(__v_) => __v_, _ => unreachable!() };
            return e;
        };
        if matches!(got, crate::std_runtime_streams::TakenOut::Unknown(_)) {
            let mut got__1_ = match &got { crate::std_runtime_streams::TakenOut::Unknown(__v_) => __v_, _ => unreachable!() };
            crate::std_runtime_streams::not_ours_platform_(handle);
        };
        crate::std_runtime::park_platform_(&crate::std_runtime::this_parker_platform_());
    }
    panic!("salvo: unreachable at std.runtime.streams:373:5");
    return crate::std_runtime_streams::checkout_out(handle);
}

pub fn checkin_in(mut handle: i64, mut e: crate::std_runtime_streams::InEntry) {
    crate::std_runtime_streams::__module_use0_0_().put_in(handle, e);
}

pub fn checkin_out(mut handle: i64, mut e: crate::std_runtime_streams::OutEntry) {
    crate::std_runtime_streams::__module_use0_0_().put_out(handle, e);
}

pub fn close_in(mut handle: i64, mut e: crate::std_runtime_streams::InEntry) -> Option<crate::std_runtime_streams::Fault> {
    crate::std_runtime_streams::__module_use0_0_().forget(handle);
    let mut __destructured__1_: crate::std_runtime_streams::InEntry = e;
    let mut source: String = __destructured__1_.source;
    let mut host: crate::std_runtime_streams::HostIn = __destructured__1_.host;
    let mut position: i64 = __destructured__1_.position;
    let mut ahead: crate::std_core_bytes::Bytes = __destructured__1_.ahead;
    let mut failed: Option<crate::std_runtime_streams::Fault> = __destructured__1_.failed;
    crate::std_runtime_streams::host_close_in_platform_(host);
    return failed;
}

pub fn close_out(mut handle: i64, mut e: crate::std_runtime_streams::OutEntry) -> Option<crate::std_runtime_streams::Fault> {
    crate::std_runtime_streams::__module_use0_0_().forget(handle);
    let mut __destructured__1_: crate::std_runtime_streams::OutEntry = e;
    let mut source: String = __destructured__1_.source;
    let mut host: crate::std_runtime_streams::HostOut = __destructured__1_.host;
    let mut position: i64 = __destructured__1_.position;
    let mut failed: Option<crate::std_runtime_streams::Fault> = __destructured__1_.failed;
    let mut flushing: Option<String> = crate::std_runtime_streams::host_flush_platform_(&mut host);
    let mut closing: Option<String> = crate::std_runtime_streams::host_close_out_platform_(host);
    if failed.is_some() {
        let mut f = failed.unwrap();
        return Some(f);
    };
    if flushing.is_some() {
        let mut message = flushing.unwrap();
        return Some(crate::std_runtime_streams::Fault { utf8: false, message: message });
    };
    if closing.is_some() {
        let mut message = closing.unwrap();
        return Some(crate::std_runtime_streams::Fault { utf8: false, message: message });
    };
    return None;
}

pub fn record(e: &mut crate::std_runtime_streams::InEntry, mut message: String) -> crate::std_runtime_streams::Fault {
    let mut f: crate::std_runtime_streams::Fault = crate::std_runtime_streams::Fault { utf8: false, message: message };
    e.failed = Some((f).clone());
    return f;
}

pub fn take_ahead(e: &mut crate::std_runtime_streams::InEntry, mut n: i32) -> crate::std_core_bytes::Bytes {
    let mut all: i32 = crate::std_core_bytes::size_platform_(&e.ahead);
    let mut front: crate::std_core_bytes::Bytes = {
        let mut __pick6_: Option<crate::std_core_bytes::Bytes> = crate::std_core_bytes::slice_platform_(&e.ahead, 0i32, n);
        if __pick6_.is_some() {
            let mut __kept6_ = __pick6_.unwrap();
            __kept6_
        } else {
            crate::std_core_bytes::bytes_of(crate::lent::SalvoArray(vec![]))
        }
    };
    let mut rest: crate::std_core_bytes::Bytes = {
        let mut __pick7_: Option<crate::std_core_bytes::Bytes> = crate::std_core_bytes::slice_platform_(&e.ahead, n, all);
        if __pick7_.is_some() {
            let mut __kept7_ = __pick7_.unwrap();
            __kept7_
        } else {
            crate::std_core_bytes::bytes_of(crate::lent::SalvoArray(vec![]))
        }
    };
    e.ahead = crate::std_core_bytes::mut_bytes(crate::lent::SalvoArray(vec![rest.clone()]));
    e.position = i64::wrapping_add(e.position, ((n) as i64));
    return front;
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pulled {
    pub data: crate::std_core_bytes::Bytes,
    pub end: bool,
    pub fault: Option<crate::std_runtime_streams::Fault>,
}
crate::lent::lent_by_clone!([] Pulled);

impl crate::wire::__Wire_ for Pulled {
    fn __name_() -> String {
        "Pulled".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.data, out);
        crate::wire::__Wire_::__enc_(&self.end, out);
        crate::wire::__Wire_::__enc_(&self.fault, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            data: crate::wire::__Wire_::__dec_(r)?,
            end: crate::wire::__Wire_::__dec_(r)?,
            fault: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn read_line(e: &mut crate::std_runtime_streams::InEntry) -> crate::std_runtime_streams::Pulled {
    if e.failed.is_some() {
        let mut f = e.failed.as_ref().unwrap();
        return crate::std_runtime_streams::Pulled { data: crate::std_core_bytes::bytes_of(crate::lent::SalvoArray(vec![])), end: true, fault: Some((f).clone()) };
    };
    loop {
        let mut at: Option<i32> = crate::std_core_bytes::index_of_platform_(&e.ahead, (((10i32) as i32) as u8));
        if at.is_some() {
            let mut i = at.unwrap();
            let mut line: crate::std_core_bytes::Bytes = crate::std_runtime_streams::take_ahead(&mut *e, i32::wrapping_add(i, 1i32));
            let mut n: i32 = i32::wrapping_sub(crate::std_core_bytes::size_platform_(&line), 1i32);
            if ((n > 0i32) && ((({
                let mut __pick8_: Option<u8> = crate::std_core_bytes::get_platform_(&line, i32::wrapping_sub(n, 1i32));
                if __pick8_.is_some() {
                    let mut __kept8_ = __pick8_.unwrap();
                    __kept8_
                } else {
                    panic!("salvo: unreachable at std.runtime.streams:477:52")
                }
            }) as i32) == 13i32)) {
                n = i32::wrapping_sub(n, 1i32);
            };
            return crate::std_runtime_streams::Pulled { data: {
                let mut __pick9_: Option<crate::std_core_bytes::Bytes> = crate::std_core_bytes::slice_platform_(&line, 0i32, n);
                if __pick9_.is_some() {
                    let mut __kept9_ = __pick9_.unwrap();
                    __kept9_
                } else {
                    crate::std_core_bytes::bytes_of(crate::lent::SalvoArray(vec![]))
                }
            }, end: false, fault: None };
        };
        let mut got: crate::std_runtime_streams::HostRead = crate::std_runtime_streams::host_read_platform_(&mut e.host, 8192i32);
        if got.error.is_some() {
            let mut message = got.error.as_ref().unwrap();
            return crate::std_runtime_streams::Pulled { data: crate::std_core_bytes::bytes_of(crate::lent::SalvoArray(vec![])), end: true, fault: Some(crate::std_runtime_streams::record(&mut *e, (message).to_string())) };
        };
        if (crate::std_core_bytes::size_platform_(&got.data) == 0i32) {
            if (crate::std_core_bytes::size_platform_(&e.ahead) == 0i32) {
                return crate::std_runtime_streams::Pulled { data: crate::std_core_bytes::bytes_of(crate::lent::SalvoArray(vec![])), end: true, fault: None };
            };
            let mut rest: crate::std_core_bytes::Bytes = { let __arg1__ = crate::std_core_bytes::size_platform_(&e.ahead); crate::std_runtime_streams::take_ahead(&mut *e, __arg1__) };
            return crate::std_runtime_streams::Pulled { data: rest, end: false, fault: None };
        };
        crate::std_core_bytes::append_platform_(&mut e.ahead, &got.data);
    }
    panic!("salvo: unreachable at std.runtime.streams:472:5");
    return crate::std_runtime_streams::read_line(&mut *e);
}

pub fn read_all(e: &mut crate::std_runtime_streams::InEntry) -> crate::std_runtime_streams::Pulled {
    if e.failed.is_some() {
        let mut f = e.failed.as_ref().unwrap();
        return crate::std_runtime_streams::Pulled { data: crate::std_core_bytes::bytes_of(crate::lent::SalvoArray(vec![])), end: true, fault: Some((f).clone()) };
    };
    let mut out: crate::std_core_bytes::Bytes = { let __arg2__ = crate::lent::SalvoArray(vec![{ let __arg1__ = crate::std_core_bytes::size_platform_(&e.ahead); crate::std_runtime_streams::take_ahead(&mut *e, __arg1__) }]); crate::std_core_bytes::mut_bytes(__arg2__) };
    loop {
        let mut got: crate::std_runtime_streams::HostRead = crate::std_runtime_streams::host_read_platform_(&mut e.host, 65536i32);
        if got.error.is_some() {
            let mut message = got.error.as_ref().unwrap();
            return crate::std_runtime_streams::Pulled { data: crate::std_core_bytes::bytes_of(crate::lent::SalvoArray(vec![])), end: true, fault: Some(crate::std_runtime_streams::record(&mut *e, (message).to_string())) };
        };
        if (crate::std_core_bytes::size_platform_(&got.data) == 0i32) {
            return crate::std_runtime_streams::Pulled { data: (out).clone(), end: true, fault: None };
        };
        e.position = i64::wrapping_add(e.position, ((crate::std_core_bytes::size_platform_(&got.data)) as i64));
        crate::std_core_bytes::append_platform_(&mut out, &got.data);
    }
    panic!("salvo: unreachable at std.runtime.streams:506:5");
    return crate::std_runtime_streams::read_all(&mut *e);
}

pub fn read_up_to(e: &mut crate::std_runtime_streams::InEntry, mut max: i32) -> crate::std_runtime_streams::Pulled {
    if e.failed.is_some() {
        let mut f = e.failed.as_ref().unwrap();
        return crate::std_runtime_streams::Pulled { data: crate::std_core_bytes::bytes_of(crate::lent::SalvoArray(vec![])), end: true, fault: Some((f).clone()) };
    };
    if (max <= 0i32) {
        return crate::std_runtime_streams::Pulled { data: crate::std_core_bytes::bytes_of(crate::lent::SalvoArray(vec![])), end: false, fault: None };
    };
    if (crate::std_core_bytes::size_platform_(&e.ahead) > 0i32) {
        let mut n: i32 = max;
        if (crate::std_core_bytes::size_platform_(&e.ahead) < n) {
            n = crate::std_core_bytes::size_platform_(&e.ahead);
        };
        return crate::std_runtime_streams::Pulled { data: crate::std_runtime_streams::take_ahead(&mut *e, n), end: false, fault: None };
    };
    let mut got: crate::std_runtime_streams::HostRead = crate::std_runtime_streams::host_read_platform_(&mut e.host, max);
    if got.error.is_some() {
        let mut message = got.error.as_ref().unwrap();
        return crate::std_runtime_streams::Pulled { data: crate::std_core_bytes::bytes_of(crate::lent::SalvoArray(vec![])), end: true, fault: Some(crate::std_runtime_streams::record(&mut *e, (message).to_string())) };
    };
    e.position = i64::wrapping_add(e.position, ((crate::std_core_bytes::size_platform_(&got.data)) as i64));
    return crate::std_runtime_streams::Pulled { data: (got.data).clone(), end: (crate::std_core_bytes::size_platform_(&got.data) == 0i32), fault: None };
}

pub fn decode(e: &mut crate::std_runtime_streams::InEntry, data: &crate::std_core_bytes::Bytes) -> Option<String> {
    let mut text: Option<String> = crate::std_core_bytes::str_of_bytes_platform_(data);
    if text.is_none() {
        e.failed = Some(crate::std_runtime_streams::Fault { utf8: true, message: String::from("") });
    };
    return text;
}

pub fn record_out(e: &mut crate::std_runtime_streams::OutEntry, mut message: String) {
    e.failed = Some(crate::std_runtime_streams::Fault { utf8: false, message: message });
}

pub fn write(e: &mut crate::std_runtime_streams::OutEntry, data: &crate::std_core_bytes::Bytes) -> i64 {
    if e.failed.is_some() {
        let mut earlier = e.failed.as_ref().unwrap();
        return 0i64;
    };
    let mut failed: Option<String> = crate::std_runtime_streams::host_write_platform_(&mut e.host, data);
    if failed.is_some() {
        let mut message = failed.as_ref().unwrap();
        crate::std_runtime_streams::record_out(&mut *e, (message).to_string());
        return 0i64;
    };
    e.position = i64::wrapping_add(e.position, ((crate::std_core_bytes::size_platform_(data)) as i64));
    return ((crate::std_core_bytes::size_platform_(data)) as i64);
}

pub fn flush(e: &mut crate::std_runtime_streams::OutEntry) -> Option<crate::std_runtime_streams::Fault> {
    let mut failed: Option<String> = crate::std_runtime_streams::host_flush_platform_(&mut e.host);
    if failed.is_some() {
        let mut message = failed.as_ref().unwrap();
        e.failed = Some(crate::std_runtime_streams::Fault { utf8: false, message: (message).to_string() });
    };
    let mut f: Option<crate::std_runtime_streams::Fault> = (e.failed).clone();
    e.failed = None;
    return f;
}

#[derive(Clone, Debug, PartialEq)]
pub struct Chunk {
    pub data: crate::std_core_bytes::Bytes,
    pub end: bool,
    pub fault: Option<crate::std_runtime_streams::Fault>,
    pub source: String,
}
crate::lent::lent_by_clone!([] Chunk);

impl crate::wire::__Wire_ for Chunk {
    fn __name_() -> String {
        "Chunk".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.data, out);
        crate::wire::__Wire_::__enc_(&self.end, out);
        crate::wire::__Wire_::__enc_(&self.fault, out);
        crate::wire::__Wire_::__enc_(&self.source, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            data: crate::wire::__Wire_::__dec_(r)?,
            end: crate::wire::__Wire_::__dec_(r)?,
            fault: crate::wire::__Wire_::__dec_(r)?,
            source: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn receive(mut handle: i64, mut done: crate::scheduler::SalvoReply) {
    crate::std_runtime_streams::__module_use0_0_().add_pending(crate::std_runtime_streams::Pending { handle: handle, done: done });
    crate::std_runtime::external_begin();
    crate::std_runtime_streams::start_reader(handle);
}

pub fn start_reader(mut handle: i64) {
    crate::std_runtime::start_thread_platform_(std::boxed::Box::new({ let mut handle = handle.clone(); move || {
        crate::std_runtime_streams::read_and_answer(handle);
    } }));
}

pub fn read_and_answer(mut handle: i64) {
    let mut e: crate::std_runtime_streams::InEntry = crate::std_runtime_streams::checkout_in(handle);
    let mut got: crate::std_runtime_streams::Pulled = crate::std_runtime_streams::read_up_to(&mut e, 65536i32);
    let mut source: String = (e.source).to_string();
    if (got.end || !(got.fault.is_none())) {
        let mut _closed: Option<crate::std_runtime_streams::Fault> = crate::std_runtime_streams::close_in(handle, e);
    } else {
        crate::std_runtime_streams::checkin_in(handle, e);
    };
    let mut p: Option<crate::std_runtime_streams::Pending> = crate::std_runtime_streams::__module_use0_0_().take_pending(handle);
    if p.is_some() {
        let mut found = p.unwrap();
        let mut __destructured__1_: crate::std_runtime_streams::Pending = found;
        let mut _h: i64 = __destructured__1_.handle;
        let mut done: crate::scheduler::SalvoReply = __destructured__1_.done;
        crate::scheduler::salvo_reply_wire::<crate::std_runtime_streams::Chunk>(done, crate::std_runtime_streams::Chunk { data: got.data.clone(), end: got.end, fault: got.fault.clone(), source: source });
    };
    crate::std_runtime::external_end();
}

pub fn take_for_host(mut handle: i64) -> crate::std_runtime_streams::InEntry {
    let mut e: crate::std_runtime_streams::InEntry = crate::std_runtime_streams::checkout_in(handle);
    crate::std_runtime_streams::__module_use0_0_().forget(handle);
    return e;
}

pub enum TakenIn {
    InEntry(crate::std_runtime_streams::InEntry),
    Busy(crate::std_runtime_streams::Busy),
    Unknown(crate::std_runtime_streams::Unknown),
}
crate::lent::lent_by_ref!([] TakenIn);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TakenIn__Lent<T1, T2, T3> {
    InEntry(T1),
    Busy(T2),
    Unknown(T3),
}

impl<'a, T1: crate::lent::LentAt<'a>, T2: crate::lent::LentAt<'a>, T3: crate::lent::LentAt<'a>> crate::lent::LentAt<'a> for TakenIn__Lent<T1, T2, T3> {
    type Ref = TakenIn__Lent<T1::Ref, T2::Ref, T3::Ref>;
    fn lend(&'a self) -> Self::Ref {
        match self {
            TakenIn__Lent::InEntry(v) => TakenIn__Lent::InEntry(crate::lent::LentAt::lend(v)),
            TakenIn__Lent::Busy(v) => TakenIn__Lent::Busy(crate::lent::LentAt::lend(v)),
            TakenIn__Lent::Unknown(v) => TakenIn__Lent::Unknown(crate::lent::LentAt::lend(v)),
        }
    }
}

impl<T1: crate::lent::Lent, T2: crate::lent::Lent, T3: crate::lent::Lent> crate::lent::Lent for TakenIn__Lent<T1, T2, T3> {
    fn shorten<'b, 'a: 'b>(r: crate::lent::Ref<'a, Self>) -> crate::lent::Ref<'b, Self> {
        match r {
            TakenIn__Lent::InEntry(v) => TakenIn__Lent::InEntry(T1::shorten(v)),
            TakenIn__Lent::Busy(v) => TakenIn__Lent::Busy(T2::shorten(v)),
            TakenIn__Lent::Unknown(v) => TakenIn__Lent::Unknown(T3::shorten(v)),
        }
    }
}

impl<T1: crate::lent::Own, T2: crate::lent::Own, T3: crate::lent::Own> crate::lent::Own for TakenIn__Lent<T1, T2, T3> {
    fn own(r: crate::lent::Ref<'_, Self>) -> Self {
        match r {
            TakenIn__Lent::InEntry(v) => TakenIn__Lent::InEntry(T1::own(v)),
            TakenIn__Lent::Busy(v) => TakenIn__Lent::Busy(T2::own(v)),
            TakenIn__Lent::Unknown(v) => TakenIn__Lent::Unknown(T3::own(v)),
        }
    }
}

impl<'a, T1: crate::lent::LentMutAt<'a>, T2: crate::lent::LentMutAt<'a>, T3: crate::lent::LentMutAt<'a>> crate::lent::LentMutAt<'a> for TakenIn__Lent<T1, T2, T3> {
    type Mut = TakenIn__Lent<T1::Mut, T2::Mut, T3::Mut>;
    fn lend_mut(&'a mut self) -> Self::Mut {
        match self {
            TakenIn__Lent::InEntry(v) => TakenIn__Lent::InEntry(crate::lent::LentMutAt::lend_mut(v)),
            TakenIn__Lent::Busy(v) => TakenIn__Lent::Busy(crate::lent::LentMutAt::lend_mut(v)),
            TakenIn__Lent::Unknown(v) => TakenIn__Lent::Unknown(crate::lent::LentMutAt::lend_mut(v)),
        }
    }
}

impl<T1: crate::lent::LentMut, T2: crate::lent::LentMut, T3: crate::lent::LentMut> crate::lent::LentMut for TakenIn__Lent<T1, T2, T3> {
    fn reborrow<'b, 'a: 'b>(m: &'b mut crate::lent::Mut<'a, Self>) -> crate::lent::Mut<'b, Self> {
        match m {
            TakenIn__Lent::InEntry(v) => TakenIn__Lent::InEntry(T1::reborrow(v)),
            TakenIn__Lent::Busy(v) => TakenIn__Lent::Busy(T2::reborrow(v)),
            TakenIn__Lent::Unknown(v) => TakenIn__Lent::Unknown(T3::reborrow(v)),
        }
    }
    fn read<'b, 'a: 'b>(m: &'b crate::lent::Mut<'a, Self>) -> crate::lent::Ref<'b, Self> {
        match m {
            TakenIn__Lent::InEntry(v) => TakenIn__Lent::InEntry(T1::read(v)),
            TakenIn__Lent::Busy(v) => TakenIn__Lent::Busy(T2::read(v)),
            TakenIn__Lent::Unknown(v) => TakenIn__Lent::Unknown(T3::read(v)),
        }
    }
}

pub enum TakenOut {
    OutEntry(crate::std_runtime_streams::OutEntry),
    Busy(crate::std_runtime_streams::Busy),
    Unknown(crate::std_runtime_streams::Unknown),
}
crate::lent::lent_by_ref!([] TakenOut);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TakenOut__Lent<T1, T2, T3> {
    OutEntry(T1),
    Busy(T2),
    Unknown(T3),
}

impl<'a, T1: crate::lent::LentAt<'a>, T2: crate::lent::LentAt<'a>, T3: crate::lent::LentAt<'a>> crate::lent::LentAt<'a> for TakenOut__Lent<T1, T2, T3> {
    type Ref = TakenOut__Lent<T1::Ref, T2::Ref, T3::Ref>;
    fn lend(&'a self) -> Self::Ref {
        match self {
            TakenOut__Lent::OutEntry(v) => TakenOut__Lent::OutEntry(crate::lent::LentAt::lend(v)),
            TakenOut__Lent::Busy(v) => TakenOut__Lent::Busy(crate::lent::LentAt::lend(v)),
            TakenOut__Lent::Unknown(v) => TakenOut__Lent::Unknown(crate::lent::LentAt::lend(v)),
        }
    }
}

impl<T1: crate::lent::Lent, T2: crate::lent::Lent, T3: crate::lent::Lent> crate::lent::Lent for TakenOut__Lent<T1, T2, T3> {
    fn shorten<'b, 'a: 'b>(r: crate::lent::Ref<'a, Self>) -> crate::lent::Ref<'b, Self> {
        match r {
            TakenOut__Lent::OutEntry(v) => TakenOut__Lent::OutEntry(T1::shorten(v)),
            TakenOut__Lent::Busy(v) => TakenOut__Lent::Busy(T2::shorten(v)),
            TakenOut__Lent::Unknown(v) => TakenOut__Lent::Unknown(T3::shorten(v)),
        }
    }
}

impl<T1: crate::lent::Own, T2: crate::lent::Own, T3: crate::lent::Own> crate::lent::Own for TakenOut__Lent<T1, T2, T3> {
    fn own(r: crate::lent::Ref<'_, Self>) -> Self {
        match r {
            TakenOut__Lent::OutEntry(v) => TakenOut__Lent::OutEntry(T1::own(v)),
            TakenOut__Lent::Busy(v) => TakenOut__Lent::Busy(T2::own(v)),
            TakenOut__Lent::Unknown(v) => TakenOut__Lent::Unknown(T3::own(v)),
        }
    }
}

impl<'a, T1: crate::lent::LentMutAt<'a>, T2: crate::lent::LentMutAt<'a>, T3: crate::lent::LentMutAt<'a>> crate::lent::LentMutAt<'a> for TakenOut__Lent<T1, T2, T3> {
    type Mut = TakenOut__Lent<T1::Mut, T2::Mut, T3::Mut>;
    fn lend_mut(&'a mut self) -> Self::Mut {
        match self {
            TakenOut__Lent::OutEntry(v) => TakenOut__Lent::OutEntry(crate::lent::LentMutAt::lend_mut(v)),
            TakenOut__Lent::Busy(v) => TakenOut__Lent::Busy(crate::lent::LentMutAt::lend_mut(v)),
            TakenOut__Lent::Unknown(v) => TakenOut__Lent::Unknown(crate::lent::LentMutAt::lend_mut(v)),
        }
    }
}

impl<T1: crate::lent::LentMut, T2: crate::lent::LentMut, T3: crate::lent::LentMut> crate::lent::LentMut for TakenOut__Lent<T1, T2, T3> {
    fn reborrow<'b, 'a: 'b>(m: &'b mut crate::lent::Mut<'a, Self>) -> crate::lent::Mut<'b, Self> {
        match m {
            TakenOut__Lent::OutEntry(v) => TakenOut__Lent::OutEntry(T1::reborrow(v)),
            TakenOut__Lent::Busy(v) => TakenOut__Lent::Busy(T2::reborrow(v)),
            TakenOut__Lent::Unknown(v) => TakenOut__Lent::Unknown(T3::reborrow(v)),
        }
    }
    fn read<'b, 'a: 'b>(m: &'b crate::lent::Mut<'a, Self>) -> crate::lent::Ref<'b, Self> {
        match m {
            TakenOut__Lent::OutEntry(v) => TakenOut__Lent::OutEntry(T1::read(v)),
            TakenOut__Lent::Busy(v) => TakenOut__Lent::Busy(T2::read(v)),
            TakenOut__Lent::Unknown(v) => TakenOut__Lent::Unknown(T3::read(v)),
        }
    }
}
