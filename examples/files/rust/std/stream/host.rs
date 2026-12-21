use crate::std_core_bytes::Bytes;
use crate::std_core_checked::Checked;
use crate::std_runtime_streams::Chunk;
use crate::std_runtime_streams::Fault;
use crate::std_runtime_streams::InEntry;
use crate::std_stream::InStream;
use crate::std_stream::InvalidUtf8;
use crate::std_runtime_streams::OutEntry;
use crate::std_stream::OutStream;
use crate::std_stream::Packet;
use crate::std_runtime_streams::Pulled;
use crate::std_stream::Read;
use crate::std_stream::Read_End_;
use crate::std_core_string::Str_append_platform_;
use crate::std_stream::StreamError;
use crate::std_stream::StreamFailed;
use crate::std_core_bytes::append_platform_;
use crate::std_core_checked::checked;
use crate::std_runtime_streams::checkin_in;
use crate::std_runtime_streams::checkin_out;
use crate::std_runtime_streams::checkout_in;
use crate::std_runtime_streams::checkout_out;
use crate::std_runtime_streams::close_in;
use crate::std_runtime_streams::close_out;
use crate::std_runtime_streams::decode;
use crate::std_runtime_streams::flush;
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
    fn raw_read_all(&self, handle: i64) -> crate::std_core_result::Result<String, crate::std_stream::StreamError>;
    fn raw_read_bytes(&self, handle: i64, max: i32) -> crate::std_core_result::Result<crate::std_core_bytes::Bytes, crate::std_stream::StreamError>;
    fn raw_read_to_bytes(&self, handle: i64, buf: &mut crate::std_core_bytes::Bytes, max: i32) -> crate::std_core_result::Result<i32, crate::std_stream::StreamError>;
    fn raw_read_to_str(&self, handle: i64, buf: &mut String) -> crate::std_core_result::Result<i64, crate::std_stream::StreamError>;
    fn raw_read_line_to_str(&self, handle: i64, buf: &mut String) -> bool;
    fn raw_read_position(&self, handle: i64) -> i64;
    fn raw_close_read(&self, handle: i64) -> crate::std_core_result::Result<(), crate::std_stream::StreamError>;
    fn raw_write(&self, handle: i64, text: &str) -> i64;
    fn raw_write_bytes(&self, handle: i64, data: &crate::std_core_bytes::Bytes) -> i64;
    fn raw_write_position(&self, handle: i64) -> i64;
    fn raw_flush(&self, handle: i64) -> crate::std_core_result::Result<(), crate::std_stream::StreamError>;
    fn raw_close_write(&self, handle: i64) -> crate::std_core_result::Result<(), crate::std_stream::StreamError>;
    fn raw_receive(&self, handle: i64, reply: crate::scheduler::SalvoReply);
    fn raw_from_bytes(&self, data: crate::std_core_bytes::Bytes) -> i64;
}

pub trait __Stateful_RawStreams_: Send {
    fn raw_read_line(&mut self, handle: i64) -> Option<String>;
    fn raw_read_all(&mut self, handle: i64) -> crate::std_core_result::Result<String, crate::std_stream::StreamError>;
    fn raw_read_bytes(&mut self, handle: i64, max: i32) -> crate::std_core_result::Result<crate::std_core_bytes::Bytes, crate::std_stream::StreamError>;
    fn raw_read_to_bytes(&mut self, handle: i64, buf: &mut crate::std_core_bytes::Bytes, max: i32) -> crate::std_core_result::Result<i32, crate::std_stream::StreamError>;
    fn raw_read_to_str(&mut self, handle: i64, buf: &mut String) -> crate::std_core_result::Result<i64, crate::std_stream::StreamError>;
    fn raw_read_line_to_str(&mut self, handle: i64, buf: &mut String) -> bool;
    fn raw_read_position(&mut self, handle: i64) -> i64;
    fn raw_close_read(&mut self, handle: i64) -> crate::std_core_result::Result<(), crate::std_stream::StreamError>;
    fn raw_write(&mut self, handle: i64, text: &str) -> i64;
    fn raw_write_bytes(&mut self, handle: i64, data: &crate::std_core_bytes::Bytes) -> i64;
    fn raw_write_position(&mut self, handle: i64) -> i64;
    fn raw_flush(&mut self, handle: i64) -> crate::std_core_result::Result<(), crate::std_stream::StreamError>;
    fn raw_close_write(&mut self, handle: i64) -> crate::std_core_result::Result<(), crate::std_stream::StreamError>;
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
    pub fn raw_read_all(&self, handle: i64) -> crate::std_core_result::Result<String, crate::std_stream::StreamError> {
        match &self.inner {
            __Inner_RawStreams_::Shared(h) => h.raw_read_all(handle),
            __Inner_RawStreams_::Locked(h) => h.lock().unwrap().raw_read_all(handle),
        }
    }
    pub fn raw_read_bytes(&self, handle: i64, max: i32) -> crate::std_core_result::Result<crate::std_core_bytes::Bytes, crate::std_stream::StreamError> {
        match &self.inner {
            __Inner_RawStreams_::Shared(h) => h.raw_read_bytes(handle, max),
            __Inner_RawStreams_::Locked(h) => h.lock().unwrap().raw_read_bytes(handle, max),
        }
    }
    pub fn raw_read_to_bytes(&self, handle: i64, buf: &mut crate::std_core_bytes::Bytes, max: i32) -> crate::std_core_result::Result<i32, crate::std_stream::StreamError> {
        match &self.inner {
            __Inner_RawStreams_::Shared(h) => h.raw_read_to_bytes(handle, buf, max),
            __Inner_RawStreams_::Locked(h) => h.lock().unwrap().raw_read_to_bytes(handle, buf, max),
        }
    }
    pub fn raw_read_to_str(&self, handle: i64, buf: &mut String) -> crate::std_core_result::Result<i64, crate::std_stream::StreamError> {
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
    pub fn raw_close_read(&self, handle: i64) -> crate::std_core_result::Result<(), crate::std_stream::StreamError> {
        match &self.inner {
            __Inner_RawStreams_::Shared(h) => h.raw_close_read(handle),
            __Inner_RawStreams_::Locked(h) => h.lock().unwrap().raw_close_read(handle),
        }
    }
    pub fn raw_write(&self, handle: i64, text: &str) -> i64 {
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
    pub fn raw_flush(&self, handle: i64) -> crate::std_core_result::Result<(), crate::std_stream::StreamError> {
        match &self.inner {
            __Inner_RawStreams_::Shared(h) => h.raw_flush(handle),
            __Inner_RawStreams_::Locked(h) => h.lock().unwrap().raw_flush(handle),
        }
    }
    pub fn raw_close_write(&self, handle: i64) -> crate::std_core_result::Result<(), crate::std_stream::StreamError> {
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
crate::lent::lent_by_clone!([] RawStreams);

pub fn host_received(mut reply: crate::scheduler::SalvoReply, mut handle: i64, mut got: crate::std_stream::Read<crate::std_core_bytes::Bytes, crate::std_stream::StreamError>) {
    if matches!(got, crate::std_stream::Read::Ok(_)) {
        let mut got_ok = match got { crate::std_stream::Read::Ok(__v_) => __v_, _ => unreachable!() };
        (reply).send(std::boxed::Box::<crate::std_stream::Read<crate::std_stream::Packet, crate::std_core_checked::Checked<crate::std_stream::StreamError>>>::new(crate::std_stream::Read::Ok(crate::std_stream::Packet { bytes: got_ok, stream: crate::std_stream::InStream { handle: handle } })));
    } else if matches!(got, crate::std_stream::Read::End(_)) {
        let mut got__1_ = match &got { crate::std_stream::Read::End(__v_) => __v_, _ => unreachable!() };
        (reply).send(std::boxed::Box::<crate::std_stream::Read<crate::std_stream::Packet, crate::std_core_checked::Checked<crate::std_stream::StreamError>>>::new(crate::std_stream::Read::End(got__1_.clone())));
    } else if matches!(got, crate::std_stream::Read::Err(_)) {
        let mut got_err = match got { crate::std_stream::Read::Err(__v_) => __v_, _ => unreachable!() };
        (reply).send(std::boxed::Box::<crate::std_stream::Read<crate::std_stream::Packet, crate::std_core_checked::Checked<crate::std_stream::StreamError>>>::new(crate::std_stream::Read::Err(crate::std_core_checked::checked::<crate::std_stream::StreamError>(got_err))));
    } else {
        panic!("salvo: unhandled union arm at std/stream/host:126:5");
    };
}

#[derive(Clone)]
pub struct HostRawStreams {
}
crate::lent::lent_by_clone!([] HostRawStreams);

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
    fn raw_read_all(&self, handle: i64) -> crate::std_core_result::Result<String, crate::std_stream::StreamError> {
        let mut e: crate::std_runtime_streams::InEntry = crate::std_runtime_streams::checkout_in(handle);
        let mut r: crate::std_runtime_streams::Pulled = crate::std_runtime_streams::read_all(&mut e);
        let mut source: String = (e.source).to_string();
        if r.fault.is_some() {
            let mut f = r.fault.as_ref().unwrap();
            crate::std_runtime_streams::checkin_in(handle, e);
            return (crate::std_core_result::Result::Err(crate::std_stream_host::kind(source, f), crate::trace::Trace::none())).returned_("returned\u{1f}std/stream/host:162:13\u{1f}std/stream/host/HostRawStreams.raw_read_all");
        };
        let mut text: Option<String> = crate::std_runtime_streams::decode(&mut e, &r.data);
        crate::std_runtime_streams::checkin_in(handle, e);
        if text.is_some() {
            let mut t = text.unwrap();
            return (crate::std_core_result::Result::Ok(t)).returned_("returned\u{1f}std/stream/host:167:13\u{1f}std/stream/host/HostRawStreams.raw_read_all");
        };
        return (crate::std_core_result::Result::Err(crate::std_stream_host::kind(source, &crate::std_runtime_streams::Fault { utf8: true, message: String::from("") }), crate::trace::Trace::none())).returned_("returned\u{1f}std/stream/host:169:9\u{1f}std/stream/host/HostRawStreams.raw_read_all");
    }
    fn raw_read_bytes(&self, handle: i64, max: i32) -> crate::std_core_result::Result<crate::std_core_bytes::Bytes, crate::std_stream::StreamError> {
        let mut e: crate::std_runtime_streams::InEntry = crate::std_runtime_streams::checkout_in(handle);
        let mut r: crate::std_runtime_streams::Pulled = crate::std_runtime_streams::read_up_to(&mut e, max);
        let mut source: String = (e.source).to_string();
        crate::std_runtime_streams::checkin_in(handle, e);
        if r.fault.is_some() {
            let mut f = r.fault.as_ref().unwrap();
            return (crate::std_core_result::Result::Err(crate::std_stream_host::kind(source, f), crate::trace::Trace::none())).returned_("returned\u{1f}std/stream/host:178:13\u{1f}std/stream/host/HostRawStreams.raw_read_bytes");
        };
        return (crate::std_core_result::Result::Ok(r.data.clone())).returned_("returned\u{1f}std/stream/host:180:9\u{1f}std/stream/host/HostRawStreams.raw_read_bytes");
    }
    fn raw_read_to_bytes(&self, handle: i64, buf: &mut crate::std_core_bytes::Bytes, max: i32) -> crate::std_core_result::Result<i32, crate::std_stream::StreamError> {
        let mut e: crate::std_runtime_streams::InEntry = crate::std_runtime_streams::checkout_in(handle);
        let mut r: crate::std_runtime_streams::Pulled = crate::std_runtime_streams::read_up_to(&mut e, max);
        let mut source: String = (e.source).to_string();
        crate::std_runtime_streams::checkin_in(handle, e);
        if r.fault.is_some() {
            let mut f = r.fault.as_ref().unwrap();
            return (crate::std_core_result::Result::Err(crate::std_stream_host::kind(source, f), crate::trace::Trace::none())).returned_("returned\u{1f}std/stream/host:189:13\u{1f}std/stream/host/HostRawStreams.raw_read_to_bytes");
        };
        crate::std_core_bytes::append_platform_(&mut *buf, &r.data);
        return (crate::std_core_result::Result::Ok(crate::std_core_bytes::size_platform_(&r.data))).returned_("returned\u{1f}std/stream/host:192:9\u{1f}std/stream/host/HostRawStreams.raw_read_to_bytes");
    }
    fn raw_read_to_str(&self, handle: i64, buf: &mut String) -> crate::std_core_result::Result<i64, crate::std_stream::StreamError> {
        let mut e: crate::std_runtime_streams::InEntry = crate::std_runtime_streams::checkout_in(handle);
        let mut r: crate::std_runtime_streams::Pulled = crate::std_runtime_streams::read_all(&mut e);
        let mut source: String = (e.source).to_string();
        if r.fault.is_some() {
            let mut f = r.fault.as_ref().unwrap();
            crate::std_runtime_streams::checkin_in(handle, e);
            return (crate::std_core_result::Result::Err(crate::std_stream_host::kind(source, f), crate::trace::Trace::none())).returned_("returned\u{1f}std/stream/host:201:13\u{1f}std/stream/host/HostRawStreams.raw_read_to_str");
        };
        let mut count: i64 = ((crate::std_core_bytes::size_platform_(&r.data)) as i64);
        let mut text: Option<String> = crate::std_runtime_streams::decode(&mut e, &r.data);
        crate::std_runtime_streams::checkin_in(handle, e);
        if text.is_some() {
            let mut t = text.as_ref().unwrap();
            crate::std_core_string::Str_append_platform_(&mut *buf, t);
            return (crate::std_core_result::Result::Ok(count)).returned_("returned\u{1f}std/stream/host:208:13\u{1f}std/stream/host/HostRawStreams.raw_read_to_str");
        };
        return (crate::std_core_result::Result::Err(crate::std_stream_host::kind(source, &crate::std_runtime_streams::Fault { utf8: true, message: String::from("") }), crate::trace::Trace::none())).returned_("returned\u{1f}std/stream/host:210:9\u{1f}std/stream/host/HostRawStreams.raw_read_to_str");
    }
    fn raw_read_line_to_str(&self, handle: i64, buf: &mut String) -> bool {
        let mut line: Option<String> = crate::std_stream_host::next_line(handle);
        if line.is_some() {
            let mut t = line.as_ref().unwrap();
            crate::std_core_string::Str_append_platform_(&mut *buf, t);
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
    fn raw_close_read(&self, handle: i64) -> crate::std_core_result::Result<(), crate::std_stream::StreamError> {
        let mut e: crate::std_runtime_streams::InEntry = crate::std_runtime_streams::checkout_in(handle);
        let mut source: String = (e.source).to_string();
        let mut failed: Option<crate::std_runtime_streams::Fault> = crate::std_runtime_streams::close_in(handle, e);
        if failed.is_some() {
            let mut f = failed.as_ref().unwrap();
            return (crate::std_core_result::Result::Err(crate::std_stream_host::kind(source, f), crate::trace::Trace::none())).returned_("returned\u{1f}std/stream/host:234:13\u{1f}std/stream/host/HostRawStreams.raw_close_read");
        };
        return (crate::std_core_result::Result::Ok(())).returned_("returned\u{1f}std/stream/host:236:9\u{1f}std/stream/host/HostRawStreams.raw_close_read");
    }
    fn raw_write(&self, handle: i64, text: &str) -> i64 {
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
    fn raw_flush(&self, handle: i64) -> crate::std_core_result::Result<(), crate::std_stream::StreamError> {
        let mut e: crate::std_runtime_streams::OutEntry = crate::std_runtime_streams::checkout_out(handle);
        let mut source: String = (e.source).to_string();
        let mut failed: Option<crate::std_runtime_streams::Fault> = crate::std_runtime_streams::flush(&mut e);
        crate::std_runtime_streams::checkin_out(handle, e);
        if failed.is_some() {
            let mut f = failed.as_ref().unwrap();
            return (crate::std_core_result::Result::Err(crate::std_stream_host::kind(source, f), crate::trace::Trace::none())).returned_("returned\u{1f}std/stream/host:266:13\u{1f}std/stream/host/HostRawStreams.raw_flush");
        };
        return (crate::std_core_result::Result::Ok(())).returned_("returned\u{1f}std/stream/host:268:9\u{1f}std/stream/host/HostRawStreams.raw_flush");
    }
    fn raw_close_write(&self, handle: i64) -> crate::std_core_result::Result<(), crate::std_stream::StreamError> {
        let mut e: crate::std_runtime_streams::OutEntry = crate::std_runtime_streams::checkout_out(handle);
        let mut source: String = (e.source).to_string();
        let mut failed: Option<crate::std_runtime_streams::Fault> = crate::std_runtime_streams::close_out(handle, e);
        if failed.is_some() {
            let mut f = failed.as_ref().unwrap();
            return (crate::std_core_result::Result::Err(crate::std_stream_host::kind(source, f), crate::trace::Trace::none())).returned_("returned\u{1f}std/stream/host:276:13\u{1f}std/stream/host/HostRawStreams.raw_close_write");
        };
        return (crate::std_core_result::Result::Ok(())).returned_("returned\u{1f}std/stream/host:278:9\u{1f}std/stream/host/HostRawStreams.raw_close_write");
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
        crate::scheduler::salvo_reply_wire::<crate::std_stream::Read<crate::std_core_bytes::Bytes, crate::std_stream::StreamError>>(reply, crate::std_stream::Read::Err(crate::std_stream_host::kind((c.source).to_string(), f)));
    } else if c.end {
        crate::scheduler::salvo_reply_wire::<crate::std_stream::Read<crate::std_core_bytes::Bytes, crate::std_stream::StreamError>>(reply, crate::std_stream::Read::End(crate::std_stream::Read_End_ {}));
    } else {
        crate::scheduler::salvo_reply_wire::<crate::std_stream::Read<crate::std_core_bytes::Bytes, crate::std_stream::StreamError>>(reply, crate::std_stream::Read::Ok((c.data).clone()));
    };
}

pub fn next_line(mut handle: i64) -> Option<String> {
    let mut e: crate::std_runtime_streams::InEntry = crate::std_runtime_streams::checkout_in(handle);
    let mut r: crate::std_runtime_streams::Pulled = crate::std_runtime_streams::read_line(&mut e);
    let mut text: Option<String> = None;
    if (!(r.end) && r.fault.is_none()) {
        text = crate::std_runtime_streams::decode(&mut e, &r.data);
    };
    crate::std_runtime_streams::checkin_in(handle, e);
    return text;
}

pub fn kind(mut source: String, f: &crate::std_runtime_streams::Fault) -> crate::std_stream::StreamError {
    if f.utf8 {
        return crate::std_stream::StreamError::InvalidUtf8(crate::std_stream::InvalidUtf8 { source: source });
    };
    return crate::std_stream::StreamError::StreamFailed(crate::std_stream::StreamFailed { source: source, message: (f.message).to_string() });
}

#[derive(Clone)]
pub struct DefaultStreams {
    __dep0_: crate::std_stream_host::RawStreams,
}
crate::lent::lent_by_clone!([] DefaultStreams);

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
    fn read_all(&self, s: &crate::std_stream::InStream) -> crate::std_core_result::Result<String, crate::std_core_checked::Checked<crate::std_stream::StreamError>> {
        let mut r: crate::std_core_result::Result<String, crate::std_stream::StreamError> = self.__dep0_.raw_read_all(s.handle);
        return if matches!(r, crate::std_core_result::Result::Ok(_)) {
            let mut r_ok = match r { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Ok(r_ok)).returned_("returned\u{1f}std/stream/host:369:17\u{1f}std/stream/host/DefaultStreams.read_all");
        } else if matches!(r, crate::std_core_result::Result::Err(_, ..)) {
            let mut r_err = match r { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Err(crate::std_core_checked::checked::<crate::std_stream::StreamError>(r_err), crate::trace::Trace::none())).returned_("returned\u{1f}std/stream/host:372:17\u{1f}std/stream/host/DefaultStreams.read_all");
        } else {
            panic!("salvo: unhandled union arm at std/stream/host:367:9");
        };
    }
    fn read_bytes(&self, s: &crate::std_stream::InStream, max: i32) -> crate::std_core_result::Result<crate::std_core_bytes::Bytes, crate::std_core_checked::Checked<crate::std_stream::StreamError>> {
        let mut r: crate::std_core_result::Result<crate::std_core_bytes::Bytes, crate::std_stream::StreamError> = self.__dep0_.raw_read_bytes(s.handle, max);
        return if matches!(r, crate::std_core_result::Result::Ok(_)) {
            let mut r_ok2 = match r { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Ok(r_ok2)).returned_("returned\u{1f}std/stream/host:381:17\u{1f}std/stream/host/DefaultStreams.read_bytes");
        } else if matches!(r, crate::std_core_result::Result::Err(_, ..)) {
            let mut r_err2 = match r { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Err(crate::std_core_checked::checked::<crate::std_stream::StreamError>(r_err2), crate::trace::Trace::none())).returned_("returned\u{1f}std/stream/host:384:17\u{1f}std/stream/host/DefaultStreams.read_bytes");
        } else {
            panic!("salvo: unhandled union arm at std/stream/host:379:9");
        };
    }
    fn read_to_bytes(&self, s: &crate::std_stream::InStream, buf: &mut crate::std_core_bytes::Bytes, max: i32) -> crate::std_core_result::Result<i32, crate::std_core_checked::Checked<crate::std_stream::StreamError>> {
        let mut r: crate::std_core_result::Result<i32, crate::std_stream::StreamError> = self.__dep0_.raw_read_to_bytes(s.handle, &mut *buf, max);
        return if matches!(r, crate::std_core_result::Result::Ok(_)) {
            let mut r_ok3 = match &r { crate::std_core_result::Result::Ok(__v_) => *__v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Ok(r_ok3)).returned_("returned\u{1f}std/stream/host:393:17\u{1f}std/stream/host/DefaultStreams.read_to_bytes");
        } else if matches!(r, crate::std_core_result::Result::Err(_, ..)) {
            let mut r_err3 = match r { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Err(crate::std_core_checked::checked::<crate::std_stream::StreamError>(r_err3), crate::trace::Trace::none())).returned_("returned\u{1f}std/stream/host:396:17\u{1f}std/stream/host/DefaultStreams.read_to_bytes");
        } else {
            panic!("salvo: unhandled union arm at std/stream/host:391:9");
        };
    }
    fn read_to_str(&self, s: &crate::std_stream::InStream, buf: &mut String) -> crate::std_core_result::Result<i64, crate::std_core_checked::Checked<crate::std_stream::StreamError>> {
        let mut r: crate::std_core_result::Result<i64, crate::std_stream::StreamError> = self.__dep0_.raw_read_to_str(s.handle, &mut *buf);
        return if matches!(r, crate::std_core_result::Result::Ok(_)) {
            let mut r_ok4 = match &r { crate::std_core_result::Result::Ok(__v_) => *__v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Ok(r_ok4)).returned_("returned\u{1f}std/stream/host:405:17\u{1f}std/stream/host/DefaultStreams.read_to_str");
        } else if matches!(r, crate::std_core_result::Result::Err(_, ..)) {
            let mut r_err4 = match r { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Err(crate::std_core_checked::checked::<crate::std_stream::StreamError>(r_err4), crate::trace::Trace::none())).returned_("returned\u{1f}std/stream/host:408:17\u{1f}std/stream/host/DefaultStreams.read_to_str");
        } else {
            panic!("salvo: unhandled union arm at std/stream/host:403:9");
        };
    }
    fn read_line_to(&self, s: &crate::std_stream::InStream, buf: &mut String) -> bool {
        return self.__dep0_.raw_read_line_to_str(s.handle, &mut *buf);
    }
    fn in_position(&self, s: &crate::std_stream::InStream) -> i64 {
        return self.__dep0_.raw_read_position(s.handle);
    }
    fn in_close(&self, s: crate::std_stream::InStream) -> crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> {
        let mut r: crate::std_core_result::Result<(), crate::std_stream::StreamError> = self.__dep0_.raw_close_read(s.handle);
        return if matches!(r, crate::std_core_result::Result::Ok(_)) {
            let mut r__1_ = match &r { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Ok(())).returned_("returned\u{1f}std/stream/host:425:17\u{1f}std/stream/host/DefaultStreams.in_close");
        } else if matches!(r, crate::std_core_result::Result::Err(_, ..)) {
            let mut r_err5 = match r { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Err(crate::std_core_checked::checked::<crate::std_stream::StreamError>(r_err5), crate::trace::Trace::none())).returned_("returned\u{1f}std/stream/host:428:17\u{1f}std/stream/host/DefaultStreams.in_close");
        } else {
            panic!("salvo: unhandled union arm at std/stream/host:423:9");
        };
    }
    fn write(&self, s: &crate::std_stream::OutStream, text: &str) -> i64 {
        return self.__dep0_.raw_write(s.handle, text);
    }
    fn write_line(&self, s: &crate::std_stream::OutStream, text: &str) -> i64 {
        return self.__dep0_.raw_write(s.handle, &format!("{}\n", text));
    }
    fn write_bytes(&self, s: &crate::std_stream::OutStream, data: &crate::std_core_bytes::Bytes) -> i64 {
        return self.__dep0_.raw_write_bytes(s.handle, data);
    }
    fn out_position(&self, s: &crate::std_stream::OutStream) -> i64 {
        return self.__dep0_.raw_write_position(s.handle);
    }
    fn flush(&self, s: &crate::std_stream::OutStream) -> crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> {
        let mut r: crate::std_core_result::Result<(), crate::std_stream::StreamError> = self.__dep0_.raw_flush(s.handle);
        return if matches!(r, crate::std_core_result::Result::Ok(_)) {
            let mut r__1_ = match &r { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Ok(())).returned_("returned\u{1f}std/stream/host:466:17\u{1f}std/stream/host/DefaultStreams.flush");
        } else if matches!(r, crate::std_core_result::Result::Err(_, ..)) {
            let mut r_err6 = match r { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Err(crate::std_core_checked::checked::<crate::std_stream::StreamError>(r_err6), crate::trace::Trace::none())).returned_("returned\u{1f}std/stream/host:469:17\u{1f}std/stream/host/DefaultStreams.flush");
        } else {
            panic!("salvo: unhandled union arm at std/stream/host:464:9");
        };
    }
    fn out_close(&self, s: crate::std_stream::OutStream) -> crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> {
        let mut r: crate::std_core_result::Result<(), crate::std_stream::StreamError> = self.__dep0_.raw_close_write(s.handle);
        return if matches!(r, crate::std_core_result::Result::Ok(_)) {
            let mut r__1_ = match &r { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Ok(())).returned_("returned\u{1f}std/stream/host:478:17\u{1f}std/stream/host/DefaultStreams.out_close");
        } else if matches!(r, crate::std_core_result::Result::Err(_, ..)) {
            let mut r_err7 = match r { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Err(crate::std_core_checked::checked::<crate::std_stream::StreamError>(r_err7), crate::trace::Trace::none())).returned_("returned\u{1f}std/stream/host:481:17\u{1f}std/stream/host/DefaultStreams.out_close");
        } else {
            panic!("salvo: unhandled union arm at std/stream/host:476:9");
        };
    }
    fn receive(&self, s: crate::std_stream::InStream, reply: crate::scheduler::SalvoReply) {
        let mut handle: i64 = s.handle;
        self.__dep0_.raw_receive(handle, ({ let __c0_ = reply; let __c1_ = handle; crate::scheduler::salvo_mint_task(crate::scheduler::salvo_current_pool(), std::boxed::Box::new(move |__v_| crate::std_stream_host::host_received(__c0_, __c1_, *__v_.downcast::<crate::std_stream::Read<crate::std_core_bytes::Bytes, crate::std_stream::StreamError>>().expect("the awaited answer"))), (|__b_: &[u8]| crate::wire::salvo_decode::<crate::std_stream::Read<crate::std_core_bytes::Bytes, crate::std_stream::StreamError>>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg))) }));
    }
    fn from_bytes(&self, data: crate::std_core_bytes::Bytes) -> crate::std_stream::InStream {
        return crate::std_stream::InStream { handle: self.__dep0_.raw_from_bytes(data) };
    }
}
