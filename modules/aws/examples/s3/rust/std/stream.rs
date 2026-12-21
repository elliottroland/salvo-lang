use crate::std_core_bytes::Bytes;
use crate::std_core_checked::Checked;
use crate::std_core_bytes::add_platform_;
use crate::std_core_checked::checked;
use crate::std_core_bytes::clear_platform_;
use crate::std_core_bytes::get_platform_;
use crate::std_core_checked::ignore;
use crate::std_core_bytes::mut_bytes;
use crate::std_core_bytes::size_platform_;


pub fn fresh_handle() -> i64 {
    return crate::std_runtime_streams::fresh_handle();
}

#[derive(Clone, Debug, PartialEq)]
pub enum StreamError {
    InvalidUtf8(crate::std_stream::InvalidUtf8),
    StreamFailed(crate::std_stream::StreamFailed),
}
crate::lent::lent_by_clone!([] StreamError);

impl crate::wire::__Wire_ for StreamError {
    fn __arm_(&self) -> Option<String> {
        Some(match self {
            StreamError::InvalidUtf8(_) => "InvalidUtf8",
            StreamError::StreamFailed(_) => "StreamFailed",
        }.to_string())
    }
    fn __name_() -> String {
        "StreamError".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            StreamError::InvalidUtf8(v) => {
                crate::wire::__enc_name_("InvalidUtf8", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            StreamError::StreamFailed(v) => {
                crate::wire::__enc_name_("StreamFailed", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "InvalidUtf8" => Some(StreamError::InvalidUtf8(crate::wire::__Wire_::__dec_(r)?)),
            "StreamFailed" => Some(StreamError::StreamFailed(crate::wire::__Wire_::__dec_(r)?)),
            _ => None,
        }
    }
}

/// Factories for the host: one per arm of the union [platform-factory].
impl StreamError {
    pub fn invalid_utf8(value: crate::std_stream::InvalidUtf8) -> Self {
        crate::std_stream::StreamError::InvalidUtf8(value)
    }
    pub fn stream_failed(value: crate::std_stream::StreamFailed) -> Self {
        crate::std_stream::StreamError::StreamFailed(value)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct InvalidUtf8 {
    pub source: String,
}
crate::lent::lent_by_clone!([] InvalidUtf8);

impl crate::wire::__Wire_ for InvalidUtf8 {
    fn __name_() -> String {
        "InvalidUtf8".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.source, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            source: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StreamFailed {
    pub source: String,
    pub message: String,
}
crate::lent::lent_by_clone!([] StreamFailed);

impl crate::wire::__Wire_ for StreamFailed {
    fn __name_() -> String {
        "StreamFailed".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.source, out);
        crate::wire::__Wire_::__enc_(&self.message, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            source: crate::wire::__Wire_::__dec_(r)?,
            message: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn to_str(kind: &crate::std_stream::StreamError) -> String {
    return if matches!(kind, crate::std_stream::StreamError::InvalidUtf8(_)) {
        let mut kind_invalidutf8 = match &kind { crate::std_stream::StreamError::InvalidUtf8(__v_) => __v_, _ => unreachable!() };
        return format!("not valid UTF-8: {}", kind_invalidutf8.source);
    } else if matches!(kind, crate::std_stream::StreamError::StreamFailed(_)) {
        let mut kind_streamfailed = match &kind { crate::std_stream::StreamError::StreamFailed(__v_) => __v_, _ => unreachable!() };
        return format!("stream failed: {}: {}", kind_streamfailed.source, kind_streamfailed.message);
    } else {
        panic!("salvo: unhandled union arm at std/stream:136:5");
    };
}

#[derive(Clone, Debug, PartialEq)]
pub struct InStream {
    pub handle: i64,
}
crate::lent::lent_by_ref!([] InStream);

#[derive(Clone, Debug, PartialEq)]
pub struct OutStream {
    pub handle: i64,
}
crate::lent::lent_by_ref!([] OutStream);

#[derive(Clone, Debug, PartialEq)]
pub struct Packet {
    pub bytes: crate::std_core_bytes::Bytes,
    pub stream: crate::std_stream::InStream,
}
crate::lent::lent_by_ref!([] Packet);

#[derive(Clone, Debug, PartialEq)]
pub struct Read_End_ {
}
crate::lent::lent_by_clone!([] Read_End_);

impl crate::wire::__Wire_ for Read_End_ {
    fn __name_() -> String {
        "End".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Read<T, E> {
    Ok(T),
    End(crate::std_stream::Read_End_),
    Err(E),
}
crate::lent::lent_by_clone!([T, E] Read<T, E>);

impl<T: Clone + 'static + crate::wire::__Wire_, E: Clone + 'static + crate::wire::__Wire_> crate::wire::__Wire_ for Read<T, E> {
    fn __arm_(&self) -> Option<String> {
        Some(match self {
            Read::Ok(_) => "Ok",
            Read::End(_) => "End",
            Read::Err(_) => "Err",
        }.to_string())
    }
    fn __name_() -> String {
        format!("Read<{}>", [<T as crate::wire::__Wire_>::__name_(), <E as crate::wire::__Wire_>::__name_()].join(","))
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            Read::Ok(v) => {
                crate::wire::__enc_name_("Ok", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            Read::End(v) => {
                crate::wire::__enc_name_("End", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            Read::Err(v) => {
                crate::wire::__enc_name_("Err", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "Ok" => Some(Read::Ok(crate::wire::__Wire_::__dec_(r)?)),
            "End" => Some(Read::End(crate::wire::__Wire_::__dec_(r)?)),
            "Err" => Some(Read::Err(crate::wire::__Wire_::__dec_(r)?)),
            _ => None,
        }
    }
}

pub fn Packet_close(streams_: &crate::std_stream::Streams, mut p: crate::std_stream::Packet) -> crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> {
    let mut __destructured__1_: crate::std_stream::Packet = p;
    let mut bytes: crate::std_core_bytes::Bytes = __destructured__1_.bytes;
    let mut stream: crate::std_stream::InStream = __destructured__1_.stream;
    return (streams_.in_close(stream)).returned_("returned\u{1f}std/stream:231:5\u{1f}std/stream/Packet.close");
}

pub trait __Stateless_Streams_: Send + Sync {
    fn read_line(&self, s: &crate::std_stream::InStream) -> Option<String>;
    fn read_all(&self, s: &crate::std_stream::InStream) -> crate::std_core_result::Result<String, crate::std_core_checked::Checked<crate::std_stream::StreamError>>;
    fn read_bytes(&self, s: &crate::std_stream::InStream, max: i32) -> crate::std_core_result::Result<crate::std_core_bytes::Bytes, crate::std_core_checked::Checked<crate::std_stream::StreamError>>;
    fn read_to_bytes(&self, s: &crate::std_stream::InStream, buf: &mut crate::std_core_bytes::Bytes, max: i32) -> crate::std_core_result::Result<i32, crate::std_core_checked::Checked<crate::std_stream::StreamError>>;
    fn read_to_str(&self, s: &crate::std_stream::InStream, buf: &mut String) -> crate::std_core_result::Result<i64, crate::std_core_checked::Checked<crate::std_stream::StreamError>>;
    fn read_line_to(&self, s: &crate::std_stream::InStream, buf: &mut String) -> bool;
    fn in_position(&self, s: &crate::std_stream::InStream) -> i64;
    fn in_close(&self, s: crate::std_stream::InStream) -> crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>>;
    fn write(&self, s: &crate::std_stream::OutStream, text: &str) -> i64;
    fn write_line(&self, s: &crate::std_stream::OutStream, text: &str) -> i64;
    fn write_bytes(&self, s: &crate::std_stream::OutStream, data: &crate::std_core_bytes::Bytes) -> i64;
    fn out_position(&self, s: &crate::std_stream::OutStream) -> i64;
    fn flush(&self, s: &crate::std_stream::OutStream) -> crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>>;
    fn out_close(&self, s: crate::std_stream::OutStream) -> crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>>;
    fn receive(&self, s: crate::std_stream::InStream, reply: crate::scheduler::SalvoReply);
    fn from_bytes(&self, data: crate::std_core_bytes::Bytes) -> crate::std_stream::InStream;
}

pub trait __Stateful_Streams_: Send {
    fn read_line(&mut self, s: &crate::std_stream::InStream) -> Option<String>;
    fn read_all(&mut self, s: &crate::std_stream::InStream) -> crate::std_core_result::Result<String, crate::std_core_checked::Checked<crate::std_stream::StreamError>>;
    fn read_bytes(&mut self, s: &crate::std_stream::InStream, max: i32) -> crate::std_core_result::Result<crate::std_core_bytes::Bytes, crate::std_core_checked::Checked<crate::std_stream::StreamError>>;
    fn read_to_bytes(&mut self, s: &crate::std_stream::InStream, buf: &mut crate::std_core_bytes::Bytes, max: i32) -> crate::std_core_result::Result<i32, crate::std_core_checked::Checked<crate::std_stream::StreamError>>;
    fn read_to_str(&mut self, s: &crate::std_stream::InStream, buf: &mut String) -> crate::std_core_result::Result<i64, crate::std_core_checked::Checked<crate::std_stream::StreamError>>;
    fn read_line_to(&mut self, s: &crate::std_stream::InStream, buf: &mut String) -> bool;
    fn in_position(&mut self, s: &crate::std_stream::InStream) -> i64;
    fn in_close(&mut self, s: crate::std_stream::InStream) -> crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>>;
    fn write(&mut self, s: &crate::std_stream::OutStream, text: &str) -> i64;
    fn write_line(&mut self, s: &crate::std_stream::OutStream, text: &str) -> i64;
    fn write_bytes(&mut self, s: &crate::std_stream::OutStream, data: &crate::std_core_bytes::Bytes) -> i64;
    fn out_position(&mut self, s: &crate::std_stream::OutStream) -> i64;
    fn flush(&mut self, s: &crate::std_stream::OutStream) -> crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>>;
    fn out_close(&mut self, s: crate::std_stream::OutStream) -> crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>>;
    fn receive(&mut self, s: crate::std_stream::InStream, reply: crate::scheduler::SalvoReply);
    fn from_bytes(&mut self, data: crate::std_core_bytes::Bytes) -> crate::std_stream::InStream;
}

pub struct Streams {
    inner: __Inner_Streams_,
}

pub enum __Inner_Streams_ {
    Shared(std::sync::Arc<dyn __Stateless_Streams_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_Streams_>>),
}

impl Clone for Streams {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_Streams_::Shared(h) => __Inner_Streams_::Shared(h.clone()),
            __Inner_Streams_::Locked(h) => __Inner_Streams_::Locked(h.clone()),
        } }
    }
}

impl Streams {
    pub fn shared<__H_: __Stateless_Streams_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Streams_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_Streams_>) -> Self {
        Self { inner: __Inner_Streams_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_Streams_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Streams_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_Streams_>>) -> Self {
        Self { inner: __Inner_Streams_::Locked(inner) }
    }
    pub fn read_line(&self, s: &crate::std_stream::InStream) -> Option<String> {
        match &self.inner {
            __Inner_Streams_::Shared(h) => h.read_line(s),
            __Inner_Streams_::Locked(h) => h.lock().unwrap().read_line(s),
        }
    }
    pub fn read_all(&self, s: &crate::std_stream::InStream) -> crate::std_core_result::Result<String, crate::std_core_checked::Checked<crate::std_stream::StreamError>> {
        match &self.inner {
            __Inner_Streams_::Shared(h) => h.read_all(s),
            __Inner_Streams_::Locked(h) => h.lock().unwrap().read_all(s),
        }
    }
    pub fn read_bytes(&self, s: &crate::std_stream::InStream, max: i32) -> crate::std_core_result::Result<crate::std_core_bytes::Bytes, crate::std_core_checked::Checked<crate::std_stream::StreamError>> {
        match &self.inner {
            __Inner_Streams_::Shared(h) => h.read_bytes(s, max),
            __Inner_Streams_::Locked(h) => h.lock().unwrap().read_bytes(s, max),
        }
    }
    pub fn read_to_bytes(&self, s: &crate::std_stream::InStream, buf: &mut crate::std_core_bytes::Bytes, max: i32) -> crate::std_core_result::Result<i32, crate::std_core_checked::Checked<crate::std_stream::StreamError>> {
        match &self.inner {
            __Inner_Streams_::Shared(h) => h.read_to_bytes(s, buf, max),
            __Inner_Streams_::Locked(h) => h.lock().unwrap().read_to_bytes(s, buf, max),
        }
    }
    pub fn read_to_str(&self, s: &crate::std_stream::InStream, buf: &mut String) -> crate::std_core_result::Result<i64, crate::std_core_checked::Checked<crate::std_stream::StreamError>> {
        match &self.inner {
            __Inner_Streams_::Shared(h) => h.read_to_str(s, buf),
            __Inner_Streams_::Locked(h) => h.lock().unwrap().read_to_str(s, buf),
        }
    }
    pub fn read_line_to(&self, s: &crate::std_stream::InStream, buf: &mut String) -> bool {
        match &self.inner {
            __Inner_Streams_::Shared(h) => h.read_line_to(s, buf),
            __Inner_Streams_::Locked(h) => h.lock().unwrap().read_line_to(s, buf),
        }
    }
    pub fn in_position(&self, s: &crate::std_stream::InStream) -> i64 {
        match &self.inner {
            __Inner_Streams_::Shared(h) => h.in_position(s),
            __Inner_Streams_::Locked(h) => h.lock().unwrap().in_position(s),
        }
    }
    pub fn in_close(&self, s: crate::std_stream::InStream) -> crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> {
        match &self.inner {
            __Inner_Streams_::Shared(h) => h.in_close(s),
            __Inner_Streams_::Locked(h) => h.lock().unwrap().in_close(s),
        }
    }
    pub fn write(&self, s: &crate::std_stream::OutStream, text: &str) -> i64 {
        match &self.inner {
            __Inner_Streams_::Shared(h) => h.write(s, text),
            __Inner_Streams_::Locked(h) => h.lock().unwrap().write(s, text),
        }
    }
    pub fn write_line(&self, s: &crate::std_stream::OutStream, text: &str) -> i64 {
        match &self.inner {
            __Inner_Streams_::Shared(h) => h.write_line(s, text),
            __Inner_Streams_::Locked(h) => h.lock().unwrap().write_line(s, text),
        }
    }
    pub fn write_bytes(&self, s: &crate::std_stream::OutStream, data: &crate::std_core_bytes::Bytes) -> i64 {
        match &self.inner {
            __Inner_Streams_::Shared(h) => h.write_bytes(s, data),
            __Inner_Streams_::Locked(h) => h.lock().unwrap().write_bytes(s, data),
        }
    }
    pub fn out_position(&self, s: &crate::std_stream::OutStream) -> i64 {
        match &self.inner {
            __Inner_Streams_::Shared(h) => h.out_position(s),
            __Inner_Streams_::Locked(h) => h.lock().unwrap().out_position(s),
        }
    }
    pub fn flush(&self, s: &crate::std_stream::OutStream) -> crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> {
        match &self.inner {
            __Inner_Streams_::Shared(h) => h.flush(s),
            __Inner_Streams_::Locked(h) => h.lock().unwrap().flush(s),
        }
    }
    pub fn out_close(&self, s: crate::std_stream::OutStream) -> crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> {
        match &self.inner {
            __Inner_Streams_::Shared(h) => h.out_close(s),
            __Inner_Streams_::Locked(h) => h.lock().unwrap().out_close(s),
        }
    }
    pub fn receive(&self, s: crate::std_stream::InStream, reply: crate::scheduler::SalvoReply) {
        match &self.inner {
            __Inner_Streams_::Shared(h) => h.receive(s, reply),
            __Inner_Streams_::Locked(h) => h.lock().unwrap().receive(s, reply),
        }
    }
    pub fn from_bytes(&self, data: crate::std_core_bytes::Bytes) -> crate::std_stream::InStream {
        match &self.inner {
            __Inner_Streams_::Shared(h) => h.from_bytes(data),
            __Inner_Streams_::Locked(h) => h.lock().unwrap().from_bytes(data),
        }
    }
}
crate::lent::lent_by_clone!([] Streams);

pub fn pipe(streams_: &crate::std_stream::Streams, mut from: crate::std_stream::InStream, mut to: crate::std_stream::OutStream, mut done: crate::scheduler::SalvoReply) {
    streams_.receive(from, ({ let __e0_ = streams_.clone(); let __c0_ = to; let __c1_ = done; let __c2_ = 0i64; crate::scheduler::salvo_mint_task(crate::scheduler::salvo_current_pool(), std::boxed::Box::new(move |__v_| crate::std_stream::pipe_step(&__e0_, __c0_, __c1_, __c2_, *__v_.downcast::<crate::std_stream::Read<crate::std_stream::Packet, crate::std_core_checked::Checked<crate::std_stream::StreamError>>>().expect("the awaited answer"))), (|_| None)) }));
}

pub fn pipe_step(streams_: &crate::std_stream::Streams, mut to: crate::std_stream::OutStream, mut done: crate::scheduler::SalvoReply, mut moved: i64, mut got: crate::std_stream::Read<crate::std_stream::Packet, crate::std_core_checked::Checked<crate::std_stream::StreamError>>) {
    if matches!(got, crate::std_stream::Read::Ok(_)) {
        let mut got_ok = match got { crate::std_stream::Read::Ok(__v_) => __v_, _ => unreachable!() };
        let mut __destructured__1_: crate::std_stream::Packet = got_ok;
        let mut bytes: crate::std_core_bytes::Bytes = __destructured__1_.bytes;
        let mut stream: crate::std_stream::InStream = __destructured__1_.stream;
        let mut written: i64 = streams_.write_bytes(&to, &bytes);
        streams_.receive(stream, ({ let __e0_ = streams_.clone(); let __c0_ = to; let __c1_ = done; let __c2_ = i64::wrapping_add(moved, written); crate::scheduler::salvo_mint_task(crate::scheduler::salvo_current_pool(), std::boxed::Box::new(move |__v_| crate::std_stream::pipe_step(&__e0_, __c0_, __c1_, __c2_, *__v_.downcast::<crate::std_stream::Read<crate::std_stream::Packet, crate::std_core_checked::Checked<crate::std_stream::StreamError>>>().expect("the awaited answer"))), (|_| None)) }));
    } else if matches!(got, crate::std_stream::Read::End(_)) {
        let mut got__2_ = match &got { crate::std_stream::Read::End(__v_) => __v_, _ => unreachable!() };
        let mut closed: crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> = streams_.out_close(to);
        if matches!(closed, crate::std_core_result::Result::Ok(_)) {
            let mut closed__3_ = match &closed { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
            crate::scheduler::salvo_reply_wire::<crate::std_core_result::Result<i64, crate::std_core_checked::Checked<crate::std_stream::StreamError>>>(done, crate::std_core_result::Result::Ok(moved));
        } else if matches!(closed, crate::std_core_result::Result::Err(_, ..)) {
            let __trace11_: crate::trace::Trace = (closed).__trace_();
            let mut closed__4_ = match closed { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            crate::scheduler::salvo_reply_wire::<crate::std_core_result::Result<i64, crate::std_core_checked::Checked<crate::std_stream::StreamError>>>(done, (crate::std_core_result::Result::Err(closed__4_, crate::trace::Trace::none())).with_trace_(__trace11_.clone()));
        } else {
            panic!("salvo: unhandled union arm at std/stream:386:13");
        };
    } else if matches!(got, crate::std_stream::Read::Err(_)) {
        let mut got__5_ = match got { crate::std_stream::Read::Err(__v_) => __v_, _ => unreachable!() };
        let mut closed: crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> = streams_.out_close(to);
        if matches!(closed, crate::std_core_result::Result::Ok(_)) {
            let mut closed__6_ = match &closed { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        } else if matches!(closed, crate::std_core_result::Result::Err(_, ..)) {
            let mut closed_err = match closed { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            crate::std_core_checked::ignore::<crate::std_stream::StreamError>(closed_err);
        } else {
            panic!("salvo: unhandled union arm at std/stream:397:13");
        };
        crate::scheduler::salvo_reply_wire::<crate::std_core_result::Result<i64, crate::std_core_checked::Checked<crate::std_stream::StreamError>>>(done, crate::std_core_result::Result::Err(got__5_, crate::trace::Trace::none()));
    } else {
        panic!("salvo: unhandled union arm at std/stream:378:5");
    };
}

#[derive(Clone, Debug, PartialEq)]
pub struct Lines {
    pub s: crate::std_stream::InStream,
}
crate::lent::lent_by_ref!([] Lines);

pub fn lines(mut s: crate::std_stream::InStream) -> crate::std_stream::Lines {
    return crate::std_stream::Lines { s: s };
}

pub fn Lines_next(streams_: &crate::std_stream::Streams, p: &mut crate::std_stream::Lines) -> Option<String> {
    let mut line: Option<String> = streams_.read_line(&p.s);
    return if line.is_some() {
        let mut line__1_ = line.unwrap();
        return Some(line__1_);
    } else if line.is_none() {
        return None;
    } else {
        panic!("salvo: unhandled union arm at std/stream:454:5");
    };
}

pub fn Lines_close(streams_: &crate::std_stream::Streams, mut p: crate::std_stream::Lines) -> crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> {
    return (streams_.in_close(p.s)).returned_("returned\u{1f}std/stream:468:5\u{1f}std/stream/Lines.close");
}

#[derive(Clone, Debug, PartialEq)]
pub struct Chunks {
    pub s: crate::std_stream::InStream,
    pub size: i32,
}
crate::lent::lent_by_ref!([] Chunks);

pub fn chunks(mut s: crate::std_stream::InStream, mut size: i32) -> crate::std_stream::Chunks {
    return crate::std_stream::Chunks { s: s, size: size };
}

pub fn Chunks_next(streams_: &crate::std_stream::Streams, p: &mut crate::std_stream::Chunks) -> Option<crate::std_core_bytes::Bytes> {
    let mut got: crate::std_core_result::Result<crate::std_core_bytes::Bytes, crate::std_core_checked::Checked<crate::std_stream::StreamError>> = streams_.read_bytes(&p.s, p.size);
    return if matches!(got, crate::std_core_result::Result::Err(_, ..)) {
        let mut got_err = match got { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        crate::std_core_checked::ignore::<crate::std_stream::StreamError>(got_err);
        return None;
    } else if matches!(got, crate::std_core_result::Result::Ok(_)) {
        let mut got_ok4 = match got { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        let mut data: crate::std_core_bytes::Bytes = got_ok4;
        if (crate::std_core_bytes::size_platform_(&data) == 0i32) {
            return None;
        };
        return Some(data);
    } else {
        panic!("salvo: unhandled union arm at std/stream:521:5");
    };
}

pub fn Chunks_close(streams_: &crate::std_stream::Streams, mut p: crate::std_stream::Chunks) -> crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> {
    return (streams_.in_close(p.s)).returned_("returned\u{1f}std/stream:541:5\u{1f}std/stream/Chunks.close");
}

pub fn stream_chunk_size() -> i32 {
    return 65536i32;
}

pub fn fill_from(streams_: &crate::std_stream::Streams, s: &crate::std_stream::InStream, buf: &mut crate::std_core_bytes::Bytes) -> crate::std_core_result::Result<i64, crate::std_core_checked::Checked<crate::std_stream::StreamError>> {
    let mut total: i64 = 0i64;
    let mut reading: bool = true;
    loop {
        if !(reading) {
            break;
        };
        let mut got: crate::std_core_result::Result<i32, crate::std_core_checked::Checked<crate::std_stream::StreamError>> = streams_.read_to_bytes(s, &mut *buf, crate::std_stream::stream_chunk_size());
        if matches!(got, crate::std_core_result::Result::Err(_, ..)) {
            let __trace7_: crate::trace::Trace = (got).__trace_();
            let mut got__1_ = match got { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            return ((crate::std_core_result::Result::Err(got__1_, crate::trace::Trace::none())).with_trace_(__trace7_.clone())).returned_("returned\u{1f}std/stream:586:17\u{1f}std/stream/fill_from");
        } else if matches!(got, crate::std_core_result::Result::Ok(_)) {
            let mut got_ok2 = match &got { crate::std_core_result::Result::Ok(__v_) => *__v_, _ => unreachable!() };
            let mut n: i32 = got_ok2;
            total = i64::wrapping_add(total, ((n) as i64));
            if (n == 0i32) {
                reading = false;
            };
        } else {
            panic!("salvo: unhandled union arm at std/stream:584:9");
        };
    }
    return (crate::std_core_result::Result::Ok(total)).returned_("returned\u{1f}std/stream:597:5\u{1f}std/stream/fill_from");
}

pub fn copy_stream(streams_: &crate::std_stream::Streams, s: &crate::std_stream::InStream, w: &crate::std_stream::OutStream) -> crate::std_core_result::Result<i64, crate::std_core_checked::Checked<crate::std_stream::StreamError>> {
    let mut buf: crate::std_core_bytes::Bytes = crate::std_core_bytes::mut_bytes(crate::lent::SalvoArray(vec![]));
    let mut total: i64 = 0i64;
    let mut copying: bool = true;
    loop {
        if !(copying) {
            break;
        };
        crate::std_core_bytes::clear_platform_(&mut buf);
        let mut got: crate::std_core_result::Result<i32, crate::std_core_checked::Checked<crate::std_stream::StreamError>> = streams_.read_to_bytes(s, &mut buf, crate::std_stream::stream_chunk_size());
        if matches!(got, crate::std_core_result::Result::Err(_, ..)) {
            let __trace8_: crate::trace::Trace = (got).__trace_();
            let mut got__1_ = match got { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            return ((crate::std_core_result::Result::Err(got__1_, crate::trace::Trace::none())).with_trace_(__trace8_.clone())).returned_("returned\u{1f}std/stream:618:17\u{1f}std/stream/copy_stream");
        } else if matches!(got, crate::std_core_result::Result::Ok(_)) {
            let mut got_ok3 = match &got { crate::std_core_result::Result::Ok(__v_) => *__v_, _ => unreachable!() };
            let mut n: i32 = got_ok3;
            if (n == 0i32) {
                copying = false;
            } else {
                total = i64::wrapping_add(total, streams_.write_bytes(w, &buf));
            };
        } else {
            panic!("salvo: unhandled union arm at std/stream:616:9");
        };
    }
    return (crate::std_core_result::Result::Ok(total)).returned_("returned\u{1f}std/stream:630:5\u{1f}std/stream/copy_stream");
}

pub fn write_int(streams_: &crate::std_stream::Streams, s: &crate::std_stream::OutStream, mut v: i32) -> i64 {
    return streams_.write_bytes(s, &crate::std_stream::fixed_bytes(((v) as i64), 4i32));
}

pub fn write_long(streams_: &crate::std_stream::Streams, s: &crate::std_stream::OutStream, mut v: i64) -> i64 {
    return streams_.write_bytes(s, &crate::std_stream::fixed_bytes(v, 8i32));
}

pub fn write_value<T: crate::lent::Own>(streams_: &crate::std_stream::Streams, s: &crate::std_stream::OutStream, mut v: T, encode: &mut dyn FnMut(T) -> crate::std_core_bytes::Bytes) -> i64 {
    let mut data: crate::std_core_bytes::Bytes = encode(v);
    let mut n: i64 = crate::std_stream::write_int(streams_, s, crate::std_core_bytes::size_platform_(&data));
    return i64::wrapping_add(n, streams_.write_bytes(s, &data));
}

pub fn read_int(streams_: &crate::std_stream::Streams, s: &crate::std_stream::InStream) -> crate::std_stream::Read<i32, crate::std_core_checked::Checked<crate::std_stream::StreamError>> {
    let mut r: crate::std_stream::Read<i64, crate::std_core_checked::Checked<crate::std_stream::StreamError>> = crate::std_stream::read_fixed(streams_, s, 4i32);
    return if matches!(r, crate::std_stream::Read::Ok(_)) {
        let mut r_ok = match &r { crate::std_stream::Read::Ok(__v_) => *__v_, _ => unreachable!() };
        return crate::std_stream::Read::Ok(((r_ok) as i32));
    } else if matches!(r, crate::std_stream::Read::End(_)) {
        let mut r__1_ = match &r { crate::std_stream::Read::End(__v_) => __v_, _ => unreachable!() };
        return crate::std_stream::Read::End(crate::std_stream::Read_End_ {});
    } else if matches!(r, crate::std_stream::Read::Err(_)) {
        let mut r__2_ = match r { crate::std_stream::Read::Err(__v_) => __v_, _ => unreachable!() };
        return crate::std_stream::Read::Err(r__2_);
    } else {
        panic!("salvo: unhandled union arm at std/stream:703:5");
    };
}

pub fn read_long(streams_: &crate::std_stream::Streams, s: &crate::std_stream::InStream) -> crate::std_stream::Read<i64, crate::std_core_checked::Checked<crate::std_stream::StreamError>> {
    return crate::std_stream::read_fixed(streams_, s, 8i32);
}

pub fn read_value<T: crate::lent::Own>(streams_: &crate::std_stream::Streams, s: &crate::std_stream::InStream, decode: &mut dyn FnMut(&crate::std_core_bytes::Bytes) -> Option<T>) -> crate::std_stream::Read<T, crate::std_core_checked::Checked<crate::std_stream::StreamError>> {
    let mut len: crate::std_stream::Read<i32, crate::std_core_checked::Checked<crate::std_stream::StreamError>> = crate::std_stream::read_int(streams_, s);
    if matches!(len, crate::std_stream::Read::End(_)) {
        let mut len__1_ = match &len { crate::std_stream::Read::End(__v_) => __v_, _ => unreachable!() };
        return crate::std_stream::Read::End(crate::std_stream::Read_End_ {});
    };
    return if matches!(len, crate::std_stream::Read::Err(_)) {
        let mut len__2_ = match len { crate::std_stream::Read::Err(__v_) => __v_, _ => unreachable!() };
        return crate::std_stream::Read::Err(len__2_);
    } else if matches!(len, crate::std_stream::Read::Ok(_)) {
        let mut len_ok = match &len { crate::std_stream::Read::Ok(__v_) => *__v_, _ => unreachable!() };
        let mut n: i32 = len_ok;
        let mut data: crate::std_core_result::Result<crate::std_core_bytes::Bytes, crate::std_core_checked::Checked<crate::std_stream::StreamError>> = streams_.read_bytes(s, n);
        if matches!(data, crate::std_core_result::Result::Err(_, ..)) {
            let mut data_err = match data { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            let mut failed: crate::std_core_checked::Checked<crate::std_stream::StreamError> = data_err;
            return crate::std_stream::Read::Err(failed);
        } else if matches!(data, crate::std_core_result::Result::Ok(_)) {
            let mut data_ok = match &data { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
            let mut bytes = data_ok;
            if (crate::std_core_bytes::size_platform_(bytes) < n) {
                return crate::std_stream::Read::Err(crate::std_core_checked::checked::<crate::std_stream::StreamError>(crate::std_stream::StreamError::StreamFailed(crate::std_stream::StreamFailed { source: String::from("read_value"), message: String::from("the stream ended inside a value") })));
            };
            let mut v: Option<T> = decode(bytes);
            if v.is_none() {
                return crate::std_stream::Read::Err(crate::std_core_checked::checked::<crate::std_stream::StreamError>(crate::std_stream::StreamError::StreamFailed(crate::std_stream::StreamFailed { source: String::from("read_value"), message: String::from("the bytes are not a value of the type asked for") })));
            };
            let mut value = v.unwrap();
            return crate::std_stream::Read::Ok(value);
        } else {
            panic!("salvo: unhandled union arm at std/stream:783:13");
        }
    } else {
        panic!("salvo: unhandled union arm at std/stream:776:5");
    };
}

pub fn fixed_bytes(mut v: i64, mut width: i32) -> crate::std_core_bytes::Bytes {
    let mut out: crate::std_core_bytes::Bytes = crate::std_core_bytes::mut_bytes(crate::lent::SalvoArray(vec![]));
    let mut rest: i64 = v;
    let mut i: i32 = 0i32;
    loop {
        if !((i < width)) {
            break;
        };
        let mut low: i64 = i64::wrapping_rem(rest, 256i64);
        if (low < 0i64) {
            low = i64::wrapping_add(low, 256i64);
        };
        crate::std_core_bytes::add_platform_(&mut out, (((((low) as i32)) as i32) as u8));
        rest = i64::wrapping_div(i64::wrapping_sub(rest, low), 256i64);
        i = i32::wrapping_add(i, 1i32);
    }
    let mut back: crate::std_core_bytes::Bytes = crate::std_core_bytes::mut_bytes(crate::lent::SalvoArray(vec![]));
    let mut j: i32 = i32::wrapping_sub(width, 1i32);
    loop {
        if !((j >= 0i32)) {
            break;
        };
        crate::std_core_bytes::add_platform_(&mut back, {
            let mut __pick1_: Option<u8> = crate::std_core_bytes::get_platform_(&out, j);
            if __pick1_.is_some() {
                let mut __kept1_ = __pick1_.unwrap();
                __kept1_
            } else {
                panic!("salvo: unreachable at std/stream:835:34")
            }
        });
        j = i32::wrapping_sub(j, 1i32);
    }
    return back;
}

pub fn read_fixed(streams_: &crate::std_stream::Streams, s: &crate::std_stream::InStream, mut width: i32) -> crate::std_stream::Read<i64, crate::std_core_checked::Checked<crate::std_stream::StreamError>> {
    let mut r: crate::std_core_result::Result<crate::std_core_bytes::Bytes, crate::std_core_checked::Checked<crate::std_stream::StreamError>> = streams_.read_bytes(s, width);
    return if matches!(r, crate::std_core_result::Result::Err(_, ..)) {
        let mut r_err = match r { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        let mut failed: crate::std_core_checked::Checked<crate::std_stream::StreamError> = r_err;
        return crate::std_stream::Read::Err(failed);
    } else if matches!(r, crate::std_core_result::Result::Ok(_)) {
        let mut r_ok2 = match &r { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        let mut data = r_ok2;
        if (crate::std_core_bytes::size_platform_(data) == 0i32) {
            return crate::std_stream::Read::End(crate::std_stream::Read_End_ {});
        };
        if (crate::std_core_bytes::size_platform_(data) < width) {
            return crate::std_stream::Read::Err(crate::std_core_checked::checked::<crate::std_stream::StreamError>(crate::std_stream::StreamError::StreamFailed(crate::std_stream::StreamFailed { source: String::from("read"), message: String::from("the stream ended inside a number") })));
        };
        let mut first: i64 = (((({
            let mut __pick2_: Option<u8> = crate::std_core_bytes::get_platform_(data, 0i32);
            if __pick2_.is_some() {
                let mut __kept2_ = __pick2_.unwrap();
                __kept2_
            } else {
                panic!("salvo: unreachable at std/stream:859:56")
            }
        }) as i32)) as i64);
        if (first >= 128i64) {
            first = i64::wrapping_sub(first, 256i64);
        };
        let mut v: i64 = first;
        let mut i: i32 = 1i32;
        loop {
            if !((i < width)) {
                break;
            };
            v = i64::wrapping_add(i64::wrapping_mul(v, 256i64), (((({
                let mut __pick3_: Option<u8> = crate::std_core_bytes::get_platform_(data, i);
                if __pick3_.is_some() {
                    let mut __kept3_ = __pick3_.unwrap();
                    __kept3_
                } else {
                    panic!("salvo: unreachable at std/stream:866:63")
                }
            }) as i32)) as i64));
            i = i32::wrapping_add(i, 1i32);
        }
        return crate::std_stream::Read::Ok(v);
    } else {
        panic!("salvo: unhandled union arm at std/stream:844:5");
    };
}
