use crate::std_core_bytes::Bytes;
use crate::std_core_checked::Checked;
use crate::std_runtime_streams::Chunk;
use crate::std_stream::End;
use crate::std_runtime_streams::Fault;
use crate::std_runtime_streams::InEntry;
use crate::std_stream::InStream;
use crate::std_stream::InvalidUtf8;
use crate::std_runtime_streams::OutEntry;
use crate::std_stream::OutStream;
use crate::std_stream::Packet;
use crate::std_runtime_streams::Read;
use crate::std_stream::StreamFailed;
use crate::std_core_checked::checked;
use crate::std_runtime_streams::checkin_in;
use crate::std_runtime_streams::checkin_out;
use crate::std_runtime_streams::checkout_in;
use crate::std_runtime_streams::checkout_out;
use crate::std_runtime_streams::close_in;
use crate::std_runtime_streams::close_out;
use crate::std_runtime_streams::decode;
use crate::std_core_result::err;
use crate::std_runtime_streams::flush;
use crate::std_core_result::ok;
use crate::std_runtime_streams::read_all;
use crate::std_runtime_streams::read_line;
use crate::std_runtime_streams::read_up_to;
use crate::std_runtime_streams::receive;
use crate::std_runtime_streams::register_bytes;
use crate::std_core_bytes::size_platform_;
use crate::std_core_bytes::to_bytes_platform_;
use crate::std_runtime_streams::write;


pub trait __Stateless_RawStreams_: Send + Sync {
    fn raw_read_line(&self, handle: i64) -> Option<String>;
    fn raw_read_all(&self, handle: i64) -> crate::unions::Union2_<String, crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>;
    fn raw_read_bytes(&self, handle: i64, max: i32) -> crate::unions::Union2_<crate::std_core_bytes::Bytes, crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>;
    fn raw_read_to_bytes(&self, handle: i64, buf: &mut crate::std_core_bytes::Bytes, max: i32) -> crate::unions::Union2_<i32, crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>;
    fn raw_read_to_str(&self, handle: i64, buf: &mut String) -> crate::unions::Union2_<i64, crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>;
    fn raw_read_line_to_str(&self, handle: i64, buf: &mut String) -> bool;
    fn raw_read_position(&self, handle: i64) -> i64;
    fn raw_close_read(&self, handle: i64) -> crate::unions::Union2_<(), crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>;
    fn raw_write(&self, handle: i64, text: &String) -> i64;
    fn raw_write_bytes(&self, handle: i64, data: &crate::std_core_bytes::Bytes) -> i64;
    fn raw_write_position(&self, handle: i64) -> i64;
    fn raw_flush(&self, handle: i64) -> crate::unions::Union2_<(), crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>;
    fn raw_close_write(&self, handle: i64) -> crate::unions::Union2_<(), crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>;
    fn raw_receive(&self, handle: i64, reply: crate::scheduler::SalvoReply);
    fn raw_from_bytes(&self, data: crate::std_core_bytes::Bytes) -> i64;
}

pub trait __Stateful_RawStreams_: Send {
    fn raw_read_line(&mut self, handle: i64) -> Option<String>;
    fn raw_read_all(&mut self, handle: i64) -> crate::unions::Union2_<String, crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>;
    fn raw_read_bytes(&mut self, handle: i64, max: i32) -> crate::unions::Union2_<crate::std_core_bytes::Bytes, crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>;
    fn raw_read_to_bytes(&mut self, handle: i64, buf: &mut crate::std_core_bytes::Bytes, max: i32) -> crate::unions::Union2_<i32, crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>;
    fn raw_read_to_str(&mut self, handle: i64, buf: &mut String) -> crate::unions::Union2_<i64, crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>;
    fn raw_read_line_to_str(&mut self, handle: i64, buf: &mut String) -> bool;
    fn raw_read_position(&mut self, handle: i64) -> i64;
    fn raw_close_read(&mut self, handle: i64) -> crate::unions::Union2_<(), crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>;
    fn raw_write(&mut self, handle: i64, text: &String) -> i64;
    fn raw_write_bytes(&mut self, handle: i64, data: &crate::std_core_bytes::Bytes) -> i64;
    fn raw_write_position(&mut self, handle: i64) -> i64;
    fn raw_flush(&mut self, handle: i64) -> crate::unions::Union2_<(), crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>;
    fn raw_close_write(&mut self, handle: i64) -> crate::unions::Union2_<(), crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>;
    fn raw_receive(&mut self, handle: i64, reply: crate::scheduler::SalvoReply);
    fn raw_from_bytes(&mut self, data: crate::std_core_bytes::Bytes) -> i64;
}

pub struct RawStreams {
    inner: __Inner_RawStreams_,
}

pub enum __Inner_RawStreams_ {
    Shared(std::sync::Arc<dyn __Stateless_RawStreams_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_RawStreams_>>),
}

impl Clone for RawStreams {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_RawStreams_::Shared(h) => __Inner_RawStreams_::Shared(h.clone()),
            __Inner_RawStreams_::Locked(h) => __Inner_RawStreams_::Locked(h.clone()),
        } }
    }
}

impl RawStreams {
    pub fn shared<__H_: __Stateless_RawStreams_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_RawStreams_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_RawStreams_>) -> Self {
        Self { inner: __Inner_RawStreams_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_RawStreams_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_RawStreams_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_RawStreams_>>) -> Self {
        Self { inner: __Inner_RawStreams_::Locked(inner) }
    }
    pub fn raw_read_line(&self, handle: i64) -> Option<String> {
        match &self.inner {
            __Inner_RawStreams_::Shared(h) => h.raw_read_line(handle),
            __Inner_RawStreams_::Locked(h) => h.lock().unwrap().raw_read_line(handle),
        }
    }
    pub fn raw_read_all(&self, handle: i64) -> crate::unions::Union2_<String, crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>> {
        match &self.inner {
            __Inner_RawStreams_::Shared(h) => h.raw_read_all(handle),
            __Inner_RawStreams_::Locked(h) => h.lock().unwrap().raw_read_all(handle),
        }
    }
    pub fn raw_read_bytes(&self, handle: i64, max: i32) -> crate::unions::Union2_<crate::std_core_bytes::Bytes, crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>> {
        match &self.inner {
            __Inner_RawStreams_::Shared(h) => h.raw_read_bytes(handle, max),
            __Inner_RawStreams_::Locked(h) => h.lock().unwrap().raw_read_bytes(handle, max),
        }
    }
    pub fn raw_read_to_bytes(&self, handle: i64, buf: &mut crate::std_core_bytes::Bytes, max: i32) -> crate::unions::Union2_<i32, crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>> {
        match &self.inner {
            __Inner_RawStreams_::Shared(h) => h.raw_read_to_bytes(handle, buf, max),
            __Inner_RawStreams_::Locked(h) => h.lock().unwrap().raw_read_to_bytes(handle, buf, max),
        }
    }
    pub fn raw_read_to_str(&self, handle: i64, buf: &mut String) -> crate::unions::Union2_<i64, crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>> {
        match &self.inner {
            __Inner_RawStreams_::Shared(h) => h.raw_read_to_str(handle, buf),
            __Inner_RawStreams_::Locked(h) => h.lock().unwrap().raw_read_to_str(handle, buf),
        }
    }
    pub fn raw_read_line_to_str(&self, handle: i64, buf: &mut String) -> bool {
        match &self.inner {
            __Inner_RawStreams_::Shared(h) => h.raw_read_line_to_str(handle, buf),
            __Inner_RawStreams_::Locked(h) => h.lock().unwrap().raw_read_line_to_str(handle, buf),
        }
    }
    pub fn raw_read_position(&self, handle: i64) -> i64 {
        match &self.inner {
            __Inner_RawStreams_::Shared(h) => h.raw_read_position(handle),
            __Inner_RawStreams_::Locked(h) => h.lock().unwrap().raw_read_position(handle),
        }
    }
    pub fn raw_close_read(&self, handle: i64) -> crate::unions::Union2_<(), crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>> {
        match &self.inner {
            __Inner_RawStreams_::Shared(h) => h.raw_close_read(handle),
            __Inner_RawStreams_::Locked(h) => h.lock().unwrap().raw_close_read(handle),
        }
    }
    pub fn raw_write(&self, handle: i64, text: &String) -> i64 {
        match &self.inner {
            __Inner_RawStreams_::Shared(h) => h.raw_write(handle, text),
            __Inner_RawStreams_::Locked(h) => h.lock().unwrap().raw_write(handle, text),
        }
    }
    pub fn raw_write_bytes(&self, handle: i64, data: &crate::std_core_bytes::Bytes) -> i64 {
        match &self.inner {
            __Inner_RawStreams_::Shared(h) => h.raw_write_bytes(handle, data),
            __Inner_RawStreams_::Locked(h) => h.lock().unwrap().raw_write_bytes(handle, data),
        }
    }
    pub fn raw_write_position(&self, handle: i64) -> i64 {
        match &self.inner {
            __Inner_RawStreams_::Shared(h) => h.raw_write_position(handle),
            __Inner_RawStreams_::Locked(h) => h.lock().unwrap().raw_write_position(handle),
        }
    }
    pub fn raw_flush(&self, handle: i64) -> crate::unions::Union2_<(), crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>> {
        match &self.inner {
            __Inner_RawStreams_::Shared(h) => h.raw_flush(handle),
            __Inner_RawStreams_::Locked(h) => h.lock().unwrap().raw_flush(handle),
        }
    }
    pub fn raw_close_write(&self, handle: i64) -> crate::unions::Union2_<(), crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>> {
        match &self.inner {
            __Inner_RawStreams_::Shared(h) => h.raw_close_write(handle),
            __Inner_RawStreams_::Locked(h) => h.lock().unwrap().raw_close_write(handle),
        }
    }
    pub fn raw_receive(&self, handle: i64, reply: crate::scheduler::SalvoReply) {
        match &self.inner {
            __Inner_RawStreams_::Shared(h) => h.raw_receive(handle, reply),
            __Inner_RawStreams_::Locked(h) => h.lock().unwrap().raw_receive(handle, reply),
        }
    }
    pub fn raw_from_bytes(&self, data: crate::std_core_bytes::Bytes) -> i64 {
        match &self.inner {
            __Inner_RawStreams_::Shared(h) => h.raw_from_bytes(data),
            __Inner_RawStreams_::Locked(h) => h.lock().unwrap().raw_from_bytes(data),
        }
    }
}

pub fn host_received(mut reply: crate::scheduler::SalvoReply, mut handle: i64, mut got: crate::unions::Union3_<crate::std_core_bytes::Bytes, crate::std_stream::End, crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>) {
    if matches!(got, crate::unions::Union3_::U1(_)) {
        let mut got__1_ = match got { crate::unions::Union3_::U1(__v_) => __v_, _ => unreachable!() };
        (reply).send(std::boxed::Box::<crate::unions::Union3_<crate::std_stream::Packet, crate::std_stream::End, crate::std_core_checked::Checked<crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>>::new(crate::unions::Union3_::U1(crate::std_core_result::ok::<crate::std_stream::Packet>(crate::std_stream::Packet { bytes: got__1_, stream: crate::std_stream::InStream { handle: handle } }))));
    } else if matches!(got, crate::unions::Union3_::U2(_)) {
        let mut got__2_ = match &got { crate::unions::Union3_::U2(__v_) => __v_, _ => unreachable!() };
        (reply).send(std::boxed::Box::<crate::unions::Union3_<crate::std_stream::Packet, crate::std_stream::End, crate::std_core_checked::Checked<crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>>::new(crate::unions::Union3_::U2(got__2_.clone())));
    } else if matches!(got, crate::unions::Union3_::U3(_)) {
        let mut got__3_ = match got { crate::unions::Union3_::U3(__v_) => __v_, _ => unreachable!() };
        (reply).send(std::boxed::Box::<crate::unions::Union3_<crate::std_stream::Packet, crate::std_stream::End, crate::std_core_checked::Checked<crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>>::new(crate::unions::Union3_::U3(crate::std_core_result::err::<crate::std_core_checked::Checked<crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>(crate::std_core_checked::checked::<crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>(got__3_)))));
    } else {
        panic!("salvo: unhandled union arm at std.stream.host:126:5");
    };
}

#[derive(Clone)]
pub struct HostRawStreams {
}

impl HostRawStreams {
    pub fn new() -> Self {
        Self {
            
        }
    }
}

impl crate::std_stream_host::__Stateless_RawStreams_ for HostRawStreams {
    fn raw_read_line(&self, handle: i64) -> Option<String> {
        return crate::std_stream_host::next_line(handle);
    }
    fn raw_read_all(&self, handle: i64) -> crate::unions::Union2_<String, crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>> {
        let mut e: crate::std_runtime_streams::InEntry = crate::std_runtime_streams::checkout_in(handle);
        let mut r: crate::std_runtime_streams::Read = crate::std_runtime_streams::read_all(&mut e);
        let mut source: String = (e.source).clone();
        if r.fault.is_some() {
            let mut f = r.fault.as_ref().unwrap();
            crate::std_runtime_streams::checkin_in(handle, e);
            return crate::unions::Union2_::U2(crate::std_core_result::err::<crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>(crate::std_stream_host::kind(source, f)));
        };
        let mut text: Option<String> = crate::std_runtime_streams::decode(&mut e, &r.data);
        crate::std_runtime_streams::checkin_in(handle, e);
        if text.is_some() {
            let mut t = text.unwrap();
            return crate::unions::Union2_::U1(crate::std_core_result::ok::<String>(t));
        };
        return crate::unions::Union2_::U2(crate::std_core_result::err::<crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>(crate::std_stream_host::kind(source, &crate::std_runtime_streams::Fault { utf8: true, message: String::from("") })));
    }
    fn raw_read_bytes(&self, handle: i64, max: i32) -> crate::unions::Union2_<crate::std_core_bytes::Bytes, crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>> {
        let mut e: crate::std_runtime_streams::InEntry = crate::std_runtime_streams::checkout_in(handle);
        let mut r: crate::std_runtime_streams::Read = crate::std_runtime_streams::read_up_to(&mut e, max);
        let mut source: String = (e.source).clone();
        crate::std_runtime_streams::checkin_in(handle, e);
        if r.fault.is_some() {
            let mut f = r.fault.as_ref().unwrap();
            return crate::unions::Union2_::U2(crate::std_core_result::err::<crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>(crate::std_stream_host::kind(source, f)));
        };
        return crate::unions::Union2_::U1(crate::std_core_result::ok::<crate::std_core_bytes::Bytes>(r.data.clone()));
    }
    fn raw_read_to_bytes(&self, handle: i64, buf: &mut crate::std_core_bytes::Bytes, max: i32) -> crate::unions::Union2_<i32, crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>> {
        let mut e: crate::std_runtime_streams::InEntry = crate::std_runtime_streams::checkout_in(handle);
        let mut r: crate::std_runtime_streams::Read = crate::std_runtime_streams::read_up_to(&mut e, max);
        let mut source: String = (e.source).clone();
        crate::std_runtime_streams::checkin_in(handle, e);
        if r.fault.is_some() {
            let mut f = r.fault.as_ref().unwrap();
            return crate::unions::Union2_::U2(crate::std_core_result::err::<crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>(crate::std_stream_host::kind(source, f)));
        };
        crate::std_core_bytes::append_platform_(&mut *buf, &r.data);
        return crate::unions::Union2_::U1(crate::std_core_result::ok::<i32>(crate::std_core_bytes::size_platform_(&r.data)));
    }
    fn raw_read_to_str(&self, handle: i64, buf: &mut String) -> crate::unions::Union2_<i64, crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>> {
        let mut e: crate::std_runtime_streams::InEntry = crate::std_runtime_streams::checkout_in(handle);
        let mut r: crate::std_runtime_streams::Read = crate::std_runtime_streams::read_all(&mut e);
        let mut source: String = (e.source).clone();
        if r.fault.is_some() {
            let mut f = r.fault.as_ref().unwrap();
            crate::std_runtime_streams::checkin_in(handle, e);
            return crate::unions::Union2_::U2(crate::std_core_result::err::<crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>(crate::std_stream_host::kind(source, f)));
        };
        let mut count: i64 = ((crate::std_core_bytes::size_platform_(&r.data)) as i64);
        let mut text: Option<String> = crate::std_runtime_streams::decode(&mut e, &r.data);
        crate::std_runtime_streams::checkin_in(handle, e);
        if text.is_some() {
            let mut t = text.as_ref().unwrap();
            crate::std_core_string::append_platform_(&mut *buf, t);
            return crate::unions::Union2_::U1(crate::std_core_result::ok::<i64>(count));
        };
        return crate::unions::Union2_::U2(crate::std_core_result::err::<crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>(crate::std_stream_host::kind(source, &crate::std_runtime_streams::Fault { utf8: true, message: String::from("") })));
    }
    fn raw_read_line_to_str(&self, handle: i64, buf: &mut String) -> bool {
        let mut line: Option<String> = crate::std_stream_host::next_line(handle);
        if line.is_some() {
            let mut t = line.as_ref().unwrap();
            crate::std_core_string::append_platform_(&mut *buf, t);
            return true;
        };
        return false;
    }
    fn raw_read_position(&self, handle: i64) -> i64 {
        let mut e: crate::std_runtime_streams::InEntry = crate::std_runtime_streams::checkout_in(handle);
        let mut at: i64 = e.position;
        crate::std_runtime_streams::checkin_in(handle, e);
        return at;
    }
    fn raw_close_read(&self, handle: i64) -> crate::unions::Union2_<(), crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>> {
        let mut e: crate::std_runtime_streams::InEntry = crate::std_runtime_streams::checkout_in(handle);
        let mut source: String = (e.source).clone();
        let mut failed: Option<crate::std_runtime_streams::Fault> = crate::std_runtime_streams::close_in(handle, e);
        if failed.is_some() {
            let mut f = failed.as_ref().unwrap();
            return crate::unions::Union2_::U2(crate::std_core_result::err::<crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>(crate::std_stream_host::kind(source, f)));
        };
        return crate::unions::Union2_::U1(crate::std_core_result::ok::<()>(()));
    }
    fn raw_write(&self, handle: i64, text: &String) -> i64 {
        let mut e: crate::std_runtime_streams::OutEntry = crate::std_runtime_streams::checkout_out(handle);
        let mut n: i64 = crate::std_runtime_streams::write(&mut e, &crate::std_core_bytes::to_bytes_platform_(text));
        crate::std_runtime_streams::checkin_out(handle, e);
        return n;
    }
    fn raw_write_bytes(&self, handle: i64, data: &crate::std_core_bytes::Bytes) -> i64 {
        let mut e: crate::std_runtime_streams::OutEntry = crate::std_runtime_streams::checkout_out(handle);
        let mut n: i64 = crate::std_runtime_streams::write(&mut e, data);
        crate::std_runtime_streams::checkin_out(handle, e);
        return n;
    }
    fn raw_write_position(&self, handle: i64) -> i64 {
        let mut e: crate::std_runtime_streams::OutEntry = crate::std_runtime_streams::checkout_out(handle);
        let mut at: i64 = e.position;
        crate::std_runtime_streams::checkin_out(handle, e);
        return at;
    }
    fn raw_flush(&self, handle: i64) -> crate::unions::Union2_<(), crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>> {
        let mut e: crate::std_runtime_streams::OutEntry = crate::std_runtime_streams::checkout_out(handle);
        let mut source: String = (e.source).clone();
        let mut failed: Option<crate::std_runtime_streams::Fault> = crate::std_runtime_streams::flush(&mut e);
        crate::std_runtime_streams::checkin_out(handle, e);
        if failed.is_some() {
            let mut f = failed.as_ref().unwrap();
            return crate::unions::Union2_::U2(crate::std_core_result::err::<crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>(crate::std_stream_host::kind(source, f)));
        };
        return crate::unions::Union2_::U1(crate::std_core_result::ok::<()>(()));
    }
    fn raw_close_write(&self, handle: i64) -> crate::unions::Union2_<(), crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>> {
        let mut e: crate::std_runtime_streams::OutEntry = crate::std_runtime_streams::checkout_out(handle);
        let mut source: String = (e.source).clone();
        let mut failed: Option<crate::std_runtime_streams::Fault> = crate::std_runtime_streams::close_out(handle, e);
        if failed.is_some() {
            let mut f = failed.as_ref().unwrap();
            return crate::unions::Union2_::U2(crate::std_core_result::err::<crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>(crate::std_stream_host::kind(source, f)));
        };
        return crate::unions::Union2_::U1(crate::std_core_result::ok::<()>(()));
    }
    fn raw_receive(&self, handle: i64, reply: crate::scheduler::SalvoReply) {
        crate::std_runtime_streams::receive(handle, ({ let __c0_ = reply; crate::scheduler::salvo_mint_task(crate::scheduler::salvo_current_pool(), std::boxed::Box::new(move |__v_| crate::std_stream_host::chunk_received(__c0_, *__v_.downcast::<crate::std_runtime_streams::Chunk>().expect("the awaited answer"))), (|__b_: &[u8]| crate::wire::salvo_decode::<crate::std_runtime_streams::Chunk>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))) }));
    }
    fn raw_from_bytes(&self, data: crate::std_core_bytes::Bytes) -> i64 {
        return crate::std_runtime_streams::register_bytes(data);
    }
}

pub fn chunk_received(mut reply: crate::scheduler::SalvoReply, mut c: crate::std_runtime_streams::Chunk) {
    if c.fault.is_some() {
        let mut f = c.fault.as_ref().unwrap();
        crate::scheduler::salvo_reply_wire::<crate::unions::Union3_<crate::std_core_bytes::Bytes, crate::std_stream::End, crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>(reply, crate::unions::Union3_::U3(crate::std_core_result::err::<crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>(crate::std_stream_host::kind((c.source).clone(), f))));
    } else if c.end {
        crate::scheduler::salvo_reply_wire::<crate::unions::Union3_<crate::std_core_bytes::Bytes, crate::std_stream::End, crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>(reply, crate::unions::Union3_::U2(crate::std_stream::End {}));
    } else {
        crate::scheduler::salvo_reply_wire::<crate::unions::Union3_<crate::std_core_bytes::Bytes, crate::std_stream::End, crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>(reply, crate::unions::Union3_::U1(crate::std_core_result::ok::<crate::std_core_bytes::Bytes>((c.data).clone())));
    };
}

pub fn next_line(mut handle: i64) -> Option<String> {
    let mut e: crate::std_runtime_streams::InEntry = crate::std_runtime_streams::checkout_in(handle);
    let mut r: crate::std_runtime_streams::Read = crate::std_runtime_streams::read_line(&mut e);
    let mut text: Option<String> = None;
    if (!(r.end) && r.fault.is_none()) {
        text = crate::std_runtime_streams::decode(&mut e, &r.data);
    };
    crate::std_runtime_streams::checkin_in(handle, e);
    return text;
}

pub fn kind(mut source: String, f: &crate::std_runtime_streams::Fault) -> crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed> {
    if f.utf8 {
        return crate::unions::Union2_::U1(crate::std_stream::InvalidUtf8 { source: source });
    };
    return crate::unions::Union2_::U2(crate::std_stream::StreamFailed { source: source, message: (f.message).clone() });
}

#[derive(Clone)]
pub struct DefaultStreams {
    __dep0_: crate::std_stream_host::RawStreams,
}

impl DefaultStreams {
    pub fn new(__dep0_: crate::std_stream_host::RawStreams) -> Self {
        Self {
            __dep0_
        }
    }
}

impl crate::std_stream::__Stateless_Streams_ for DefaultStreams {
    fn read_line(&self, s: &crate::std_stream::InStream) -> Option<String> {
        return self.__dep0_.raw_read_line(s.handle);
    }
    fn read_all(&self, s: &crate::std_stream::InStream) -> crate::unions::Union2_<String, crate::std_core_checked::Checked<crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> {
        let mut r: crate::unions::Union2_<String, crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>> = self.__dep0_.raw_read_all(s.handle);
        return if matches!(r, crate::unions::Union2_::U1(_)) {
            let mut r__1_ = match r { crate::unions::Union2_::U1(__v_) => __v_, _ => unreachable!() };
            return crate::unions::Union2_::U1(crate::std_core_result::ok::<String>(r__1_));
        } else if matches!(r, crate::unions::Union2_::U2(_)) {
            let mut r__2_ = match r { crate::unions::Union2_::U2(__v_) => __v_, _ => unreachable!() };
            return crate::unions::Union2_::U2(crate::std_core_result::err::<crate::std_core_checked::Checked<crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>(crate::std_core_checked::checked::<crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>(r__2_)));
        } else {
            panic!("salvo: unhandled union arm at std.stream.host:367:9");
        };
    }
    fn read_bytes(&self, s: &crate::std_stream::InStream, max: i32) -> crate::unions::Union2_<crate::std_core_bytes::Bytes, crate::std_core_checked::Checked<crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> {
        let mut r: crate::unions::Union2_<crate::std_core_bytes::Bytes, crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>> = self.__dep0_.raw_read_bytes(s.handle, max);
        return if matches!(r, crate::unions::Union2_::U1(_)) {
            let mut r__1_ = match r { crate::unions::Union2_::U1(__v_) => __v_, _ => unreachable!() };
            return crate::unions::Union2_::U1(crate::std_core_result::ok::<crate::std_core_bytes::Bytes>(r__1_));
        } else if matches!(r, crate::unions::Union2_::U2(_)) {
            let mut r__2_ = match r { crate::unions::Union2_::U2(__v_) => __v_, _ => unreachable!() };
            return crate::unions::Union2_::U2(crate::std_core_result::err::<crate::std_core_checked::Checked<crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>(crate::std_core_checked::checked::<crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>(r__2_)));
        } else {
            panic!("salvo: unhandled union arm at std.stream.host:379:9");
        };
    }
    fn read_to__InStream_Bytes_Int_(&self, s: &crate::std_stream::InStream, buf: &mut crate::std_core_bytes::Bytes, max: i32) -> crate::unions::Union2_<i32, crate::std_core_checked::Checked<crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> {
        let mut r: crate::unions::Union2_<i32, crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>> = self.__dep0_.raw_read_to_bytes(s.handle, &mut *buf, max);
        return if matches!(r, crate::unions::Union2_::U1(_)) {
            let mut r__1_ = match &r { crate::unions::Union2_::U1(__v_) => *__v_, _ => unreachable!() };
            return crate::unions::Union2_::U1(crate::std_core_result::ok::<i32>(r__1_));
        } else if matches!(r, crate::unions::Union2_::U2(_)) {
            let mut r__2_ = match r { crate::unions::Union2_::U2(__v_) => __v_, _ => unreachable!() };
            return crate::unions::Union2_::U2(crate::std_core_result::err::<crate::std_core_checked::Checked<crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>(crate::std_core_checked::checked::<crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>(r__2_)));
        } else {
            panic!("salvo: unhandled union arm at std.stream.host:391:9");
        };
    }
    fn read_to__InStream_Str_(&self, s: &crate::std_stream::InStream, buf: &mut String) -> crate::unions::Union2_<i64, crate::std_core_checked::Checked<crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> {
        let mut r: crate::unions::Union2_<i64, crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>> = self.__dep0_.raw_read_to_str(s.handle, &mut *buf);
        return if matches!(r, crate::unions::Union2_::U1(_)) {
            let mut r__1_ = match &r { crate::unions::Union2_::U1(__v_) => *__v_, _ => unreachable!() };
            return crate::unions::Union2_::U1(crate::std_core_result::ok::<i64>(r__1_));
        } else if matches!(r, crate::unions::Union2_::U2(_)) {
            let mut r__2_ = match r { crate::unions::Union2_::U2(__v_) => __v_, _ => unreachable!() };
            return crate::unions::Union2_::U2(crate::std_core_result::err::<crate::std_core_checked::Checked<crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>(crate::std_core_checked::checked::<crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>(r__2_)));
        } else {
            panic!("salvo: unhandled union arm at std.stream.host:403:9");
        };
    }
    fn read_line_to(&self, s: &crate::std_stream::InStream, buf: &mut String) -> bool {
        return self.__dep0_.raw_read_line_to_str(s.handle, &mut *buf);
    }
    fn position__InStream_(&self, s: &crate::std_stream::InStream) -> i64 {
        return self.__dep0_.raw_read_position(s.handle);
    }
    fn close__InStream_(&self, s: crate::std_stream::InStream) -> crate::unions::Union2_<(), crate::std_core_checked::Checked<crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> {
        let mut r: crate::unions::Union2_<(), crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>> = self.__dep0_.raw_close_read(s.handle);
        return if matches!(r, crate::unions::Union2_::U1(_)) {
            let mut r__1_ = match &r { crate::unions::Union2_::U1(__v_) => __v_, _ => unreachable!() };
            return crate::unions::Union2_::U1(crate::std_core_result::ok::<()>(()));
        } else if matches!(r, crate::unions::Union2_::U2(_)) {
            let mut r__2_ = match r { crate::unions::Union2_::U2(__v_) => __v_, _ => unreachable!() };
            return crate::unions::Union2_::U2(crate::std_core_result::err::<crate::std_core_checked::Checked<crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>(crate::std_core_checked::checked::<crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>(r__2_)));
        } else {
            panic!("salvo: unhandled union arm at std.stream.host:423:9");
        };
    }
    fn write(&self, s: &crate::std_stream::OutStream, text: &String) -> i64 {
        return self.__dep0_.raw_write(s.handle, text);
    }
    fn write_line(&self, s: &crate::std_stream::OutStream, text: &String) -> i64 {
        return self.__dep0_.raw_write(s.handle, &format!("{}\n", text));
    }
    fn write_bytes(&self, s: &crate::std_stream::OutStream, data: &crate::std_core_bytes::Bytes) -> i64 {
        return self.__dep0_.raw_write_bytes(s.handle, data);
    }
    fn position__OutStream_(&self, s: &crate::std_stream::OutStream) -> i64 {
        return self.__dep0_.raw_write_position(s.handle);
    }
    fn flush(&self, s: &crate::std_stream::OutStream) -> crate::unions::Union2_<(), crate::std_core_checked::Checked<crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> {
        let mut r: crate::unions::Union2_<(), crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>> = self.__dep0_.raw_flush(s.handle);
        return if matches!(r, crate::unions::Union2_::U1(_)) {
            let mut r__1_ = match &r { crate::unions::Union2_::U1(__v_) => __v_, _ => unreachable!() };
            return crate::unions::Union2_::U1(crate::std_core_result::ok::<()>(()));
        } else if matches!(r, crate::unions::Union2_::U2(_)) {
            let mut r__2_ = match r { crate::unions::Union2_::U2(__v_) => __v_, _ => unreachable!() };
            return crate::unions::Union2_::U2(crate::std_core_result::err::<crate::std_core_checked::Checked<crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>(crate::std_core_checked::checked::<crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>(r__2_)));
        } else {
            panic!("salvo: unhandled union arm at std.stream.host:464:9");
        };
    }
    fn close__OutStream_(&self, s: crate::std_stream::OutStream) -> crate::unions::Union2_<(), crate::std_core_checked::Checked<crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> {
        let mut r: crate::unions::Union2_<(), crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>> = self.__dep0_.raw_close_write(s.handle);
        return if matches!(r, crate::unions::Union2_::U1(_)) {
            let mut r__1_ = match &r { crate::unions::Union2_::U1(__v_) => __v_, _ => unreachable!() };
            return crate::unions::Union2_::U1(crate::std_core_result::ok::<()>(()));
        } else if matches!(r, crate::unions::Union2_::U2(_)) {
            let mut r__2_ = match r { crate::unions::Union2_::U2(__v_) => __v_, _ => unreachable!() };
            return crate::unions::Union2_::U2(crate::std_core_result::err::<crate::std_core_checked::Checked<crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>(crate::std_core_checked::checked::<crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>(r__2_)));
        } else {
            panic!("salvo: unhandled union arm at std.stream.host:476:9");
        };
    }
    fn receive(&self, s: crate::std_stream::InStream, reply: crate::scheduler::SalvoReply) {
        let mut handle: i64 = s.handle;
        self.__dep0_.raw_receive(handle, ({ let __c0_ = reply; let __c1_ = handle; crate::scheduler::salvo_mint_task(crate::scheduler::salvo_current_pool(), std::boxed::Box::new(move |__v_| crate::std_stream_host::host_received(__c0_, __c1_, *__v_.downcast::<crate::unions::Union3_<crate::std_core_bytes::Bytes, crate::std_stream::End, crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>().expect("the awaited answer"))), (|__b_: &[u8]| crate::wire::salvo_decode::<crate::unions::Union3_<crate::std_core_bytes::Bytes, crate::std_stream::End, crate::unions::Union2_<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))) }));
    }
    fn from_bytes(&self, data: crate::std_core_bytes::Bytes) -> crate::std_stream::InStream {
        return crate::std_stream::InStream { handle: self.__dep0_.raw_from_bytes(data) };
    }
}
