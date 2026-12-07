use crate::std_core_bytes::Bytes;
use crate::std_core_checked::Checked;
use crate::std_core_result::Err;
use crate::std_core_iterator::Finished;
use crate::std_core_result::Ok;
use crate::std_core_bytes::add_platform_;
use crate::std_core_checked::checked;
use crate::std_core_bytes::clear_platform_;
use crate::std_core_iterator::emitted;
use crate::std_core_iterator::finished;
use crate::std_core_bytes::get_platform_;
use crate::std_core_checked::ignore;
use crate::std_core_bytes::mut_bytes;
use crate::std_core_bytes::size_platform_;


pub fn fresh_handle() -> i64 {
    return crate::std_runtime_streams::fresh_handle();
}

pub type StreamError = crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>;

/// Factories for the host: one per arm of the union [platform-factory].
impl StreamError {
    pub fn invalid_utf8(value: crate::std_stream::InvalidUtf8) -> Self {
        crate::unions::Union2::U1(value)
    }
    pub fn stream_failed(value: crate::std_stream::StreamFailed) -> Self {
        crate::unions::Union2::U2(value)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct InvalidUtf8 {
    pub source: String,
}
crate::lent::lent_by_clone!([] InvalidUtf8);

impl crate::wire::__Wire_ for InvalidUtf8 {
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

pub fn to_str(mut kind: crate::unions::Union2<&crate::std_stream::InvalidUtf8, &crate::std_stream::StreamFailed>) -> String {
    return if matches!(kind, crate::unions::Union2::U1(_)) {
        let mut kind__1_ = match kind { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
        return format!("not valid UTF-8: {}", kind__1_.source);
    } else if matches!(kind, crate::unions::Union2::U2(_)) {
        let mut kind__2_ = match kind { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        return format!("stream failed: {}: {}", kind__2_.source, kind__2_.message);
    } else {
        panic!("salvo: unhandled union arm at std.stream:136:5");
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
pub struct End {
}
crate::lent::lent_by_clone!([] End);

impl crate::wire::__Wire_ for End {
    fn __enc_(&self, out: &mut Vec<u8>) {
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
        })
    }
}

pub fn close__Packet_(streams_: &crate::std_stream::Streams, mut p: crate::std_stream::Packet) -> crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> {
    let mut __destructured__1_: crate::std_stream::Packet = p;
    let mut bytes: crate::std_core_bytes::Bytes = __destructured__1_.bytes;
    let mut stream: crate::std_stream::InStream = __destructured__1_.stream;
    return streams_.close__InStream_(stream);
}

pub trait __Stateless_Streams_: Send + Sync {
    fn read_line(&self, s: &crate::std_stream::InStream) -> Option<String>;
    fn read_all(&self, s: &crate::std_stream::InStream) -> crate::unions::Union2<String, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>;
    fn read_bytes(&self, s: &crate::std_stream::InStream, max: i32) -> crate::unions::Union2<crate::std_core_bytes::Bytes, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>;
    fn read_to__InStream_Bytes_Int_(&self, s: &crate::std_stream::InStream, buf: &mut crate::std_core_bytes::Bytes, max: i32) -> crate::unions::Union2<i32, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>;
    fn read_to__InStream_Str_(&self, s: &crate::std_stream::InStream, buf: &mut String) -> crate::unions::Union2<i64, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>;
    fn read_line_to(&self, s: &crate::std_stream::InStream, buf: &mut String) -> bool;
    fn position__InStream_(&self, s: &crate::std_stream::InStream) -> i64;
    fn close__InStream_(&self, s: crate::std_stream::InStream) -> crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>;
    fn write(&self, s: &crate::std_stream::OutStream, text: &str) -> i64;
    fn write_line(&self, s: &crate::std_stream::OutStream, text: &str) -> i64;
    fn write_bytes(&self, s: &crate::std_stream::OutStream, data: &crate::std_core_bytes::Bytes) -> i64;
    fn position__OutStream_(&self, s: &crate::std_stream::OutStream) -> i64;
    fn flush(&self, s: &crate::std_stream::OutStream) -> crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>;
    fn close__OutStream_(&self, s: crate::std_stream::OutStream) -> crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>;
    fn receive(&self, s: crate::std_stream::InStream, reply: crate::scheduler::SalvoReply);
    fn from_bytes(&self, data: crate::std_core_bytes::Bytes) -> crate::std_stream::InStream;
}

pub trait __Stateful_Streams_: Send {
    fn read_line(&mut self, s: &crate::std_stream::InStream) -> Option<String>;
    fn read_all(&mut self, s: &crate::std_stream::InStream) -> crate::unions::Union2<String, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>;
    fn read_bytes(&mut self, s: &crate::std_stream::InStream, max: i32) -> crate::unions::Union2<crate::std_core_bytes::Bytes, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>;
    fn read_to__InStream_Bytes_Int_(&mut self, s: &crate::std_stream::InStream, buf: &mut crate::std_core_bytes::Bytes, max: i32) -> crate::unions::Union2<i32, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>;
    fn read_to__InStream_Str_(&mut self, s: &crate::std_stream::InStream, buf: &mut String) -> crate::unions::Union2<i64, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>;
    fn read_line_to(&mut self, s: &crate::std_stream::InStream, buf: &mut String) -> bool;
    fn position__InStream_(&mut self, s: &crate::std_stream::InStream) -> i64;
    fn close__InStream_(&mut self, s: crate::std_stream::InStream) -> crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>;
    fn write(&mut self, s: &crate::std_stream::OutStream, text: &str) -> i64;
    fn write_line(&mut self, s: &crate::std_stream::OutStream, text: &str) -> i64;
    fn write_bytes(&mut self, s: &crate::std_stream::OutStream, data: &crate::std_core_bytes::Bytes) -> i64;
    fn position__OutStream_(&mut self, s: &crate::std_stream::OutStream) -> i64;
    fn flush(&mut self, s: &crate::std_stream::OutStream) -> crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>;
    fn close__OutStream_(&mut self, s: crate::std_stream::OutStream) -> crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>;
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
    pub fn read_all(&self, s: &crate::std_stream::InStream) -> crate::unions::Union2<String, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> {
        match &self.inner {
            __Inner_Streams_::Shared(h) => h.read_all(s),
            __Inner_Streams_::Locked(h) => h.lock().unwrap().read_all(s),
        }
    }
    pub fn read_bytes(&self, s: &crate::std_stream::InStream, max: i32) -> crate::unions::Union2<crate::std_core_bytes::Bytes, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> {
        match &self.inner {
            __Inner_Streams_::Shared(h) => h.read_bytes(s, max),
            __Inner_Streams_::Locked(h) => h.lock().unwrap().read_bytes(s, max),
        }
    }
    pub fn read_to__InStream_Bytes_Int_(&self, s: &crate::std_stream::InStream, buf: &mut crate::std_core_bytes::Bytes, max: i32) -> crate::unions::Union2<i32, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> {
        match &self.inner {
            __Inner_Streams_::Shared(h) => h.read_to__InStream_Bytes_Int_(s, buf, max),
            __Inner_Streams_::Locked(h) => h.lock().unwrap().read_to__InStream_Bytes_Int_(s, buf, max),
        }
    }
    pub fn read_to__InStream_Str_(&self, s: &crate::std_stream::InStream, buf: &mut String) -> crate::unions::Union2<i64, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> {
        match &self.inner {
            __Inner_Streams_::Shared(h) => h.read_to__InStream_Str_(s, buf),
            __Inner_Streams_::Locked(h) => h.lock().unwrap().read_to__InStream_Str_(s, buf),
        }
    }
    pub fn read_line_to(&self, s: &crate::std_stream::InStream, buf: &mut String) -> bool {
        match &self.inner {
            __Inner_Streams_::Shared(h) => h.read_line_to(s, buf),
            __Inner_Streams_::Locked(h) => h.lock().unwrap().read_line_to(s, buf),
        }
    }
    pub fn position__InStream_(&self, s: &crate::std_stream::InStream) -> i64 {
        match &self.inner {
            __Inner_Streams_::Shared(h) => h.position__InStream_(s),
            __Inner_Streams_::Locked(h) => h.lock().unwrap().position__InStream_(s),
        }
    }
    pub fn close__InStream_(&self, s: crate::std_stream::InStream) -> crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> {
        match &self.inner {
            __Inner_Streams_::Shared(h) => h.close__InStream_(s),
            __Inner_Streams_::Locked(h) => h.lock().unwrap().close__InStream_(s),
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
    pub fn position__OutStream_(&self, s: &crate::std_stream::OutStream) -> i64 {
        match &self.inner {
            __Inner_Streams_::Shared(h) => h.position__OutStream_(s),
            __Inner_Streams_::Locked(h) => h.lock().unwrap().position__OutStream_(s),
        }
    }
    pub fn flush(&self, s: &crate::std_stream::OutStream) -> crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> {
        match &self.inner {
            __Inner_Streams_::Shared(h) => h.flush(s),
            __Inner_Streams_::Locked(h) => h.lock().unwrap().flush(s),
        }
    }
    pub fn close__OutStream_(&self, s: crate::std_stream::OutStream) -> crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> {
        match &self.inner {
            __Inner_Streams_::Shared(h) => h.close__OutStream_(s),
            __Inner_Streams_::Locked(h) => h.lock().unwrap().close__OutStream_(s),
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
    streams_.receive(from, ({ let __e0_ = streams_.clone(); let __c0_ = to; let __c1_ = done; let __c2_ = 0i64; crate::scheduler::salvo_mint_task(crate::scheduler::salvo_current_pool(), std::boxed::Box::new(move |__v_| crate::std_stream::pipe_step(&__e0_, __c0_, __c1_, __c2_, *__v_.downcast::<crate::unions::Union3<crate::std_stream::Packet, crate::std_stream::End, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>>().expect("the awaited answer"))), (|_| None)) }));
}

pub fn pipe_step(streams_: &crate::std_stream::Streams, mut to: crate::std_stream::OutStream, mut done: crate::scheduler::SalvoReply, mut moved: i64, mut got: crate::unions::Union3<crate::std_stream::Packet, crate::std_stream::End, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>) {
    if matches!(got, crate::unions::Union3::U1(_)) {
        let mut got__1_ = match got { crate::unions::Union3::U1(__v_) => __v_, _ => unreachable!() };
        let mut __destructured__2_: crate::std_stream::Packet = got__1_;
        let mut bytes: crate::std_core_bytes::Bytes = __destructured__2_.bytes;
        let mut stream: crate::std_stream::InStream = __destructured__2_.stream;
        let mut written: i64 = streams_.write_bytes(&to, &bytes);
        streams_.receive(stream, ({ let __e0_ = streams_.clone(); let __c0_ = to; let __c1_ = done; let __c2_ = i64::wrapping_add(moved, written); crate::scheduler::salvo_mint_task(crate::scheduler::salvo_current_pool(), std::boxed::Box::new(move |__v_| crate::std_stream::pipe_step(&__e0_, __c0_, __c1_, __c2_, *__v_.downcast::<crate::unions::Union3<crate::std_stream::Packet, crate::std_stream::End, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>>().expect("the awaited answer"))), (|_| None)) }));
    } else if matches!(got, crate::unions::Union3::U2(_)) {
        let mut got__3_ = match &got { crate::unions::Union3::U2(__v_) => __v_, _ => unreachable!() };
        let mut closed: crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> = streams_.close__OutStream_(to);
        if matches!(closed, crate::unions::Union2::U1(_)) {
            let mut closed__4_ = match &closed { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
            crate::scheduler::salvo_reply_wire::<crate::unions::Union2<i64, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>>(done, crate::unions::Union2::U1(crate::std_core_result::Ok::<i64>(moved)));
        } else if matches!(closed, crate::unions::Union2::U2(_)) {
            let mut closed__5_ = match closed { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
            crate::scheduler::salvo_reply_wire::<crate::unions::Union2<i64, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>>(done, crate::unions::Union2::U2(closed__5_));
        } else {
            panic!("salvo: unhandled union arm at std.stream:381:13");
        };
    } else if matches!(got, crate::unions::Union3::U3(_)) {
        let mut got__6_ = match got { crate::unions::Union3::U3(__v_) => __v_, _ => unreachable!() };
        let mut closed: crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> = streams_.close__OutStream_(to);
        if matches!(closed, crate::unions::Union2::U1(_)) {
            let mut closed__7_ = match &closed { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
        } else if matches!(closed, crate::unions::Union2::U2(_)) {
            let mut closed__8_ = match closed { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
            crate::std_core_checked::ignore::<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>(closed__8_);
        } else {
            panic!("salvo: unhandled union arm at std.stream:392:13");
        };
        crate::scheduler::salvo_reply_wire::<crate::unions::Union2<i64, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>>(done, crate::unions::Union2::U2(got__6_));
    } else {
        panic!("salvo: unhandled union arm at std.stream:373:5");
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

pub fn next__Lines_(streams_: &crate::std_stream::Streams, p: &mut crate::std_stream::Lines) -> crate::unions::Union2<String, crate::std_core_iterator::Finished> {
    let mut line: Option<String> = streams_.read_line(&p.s);
    return if line.is_some() {
        let mut line__1_ = line.unwrap();
        return crate::unions::Union2::U1(crate::std_core_iterator::emitted::<String>(line__1_));
    } else if line.is_none() {
        return crate::unions::Union2::U2(crate::std_core_iterator::finished());
    } else {
        panic!("salvo: unhandled union arm at std.stream:449:5");
    };
}

pub fn close__Lines_(streams_: &crate::std_stream::Streams, mut p: crate::std_stream::Lines) -> crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> {
    return streams_.close__InStream_(p.s);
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

pub fn next__Chunks_(streams_: &crate::std_stream::Streams, p: &mut crate::std_stream::Chunks) -> crate::unions::Union2<crate::std_core_bytes::Bytes, crate::std_core_iterator::Finished> {
    let mut got: crate::unions::Union2<crate::std_core_bytes::Bytes, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> = streams_.read_bytes(&p.s, p.size);
    if matches!(got, crate::unions::Union2::U2(_)) {
        let mut got__1_ = match got { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        crate::std_core_checked::ignore::<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>(got__1_);
        return crate::unions::Union2::U2(crate::std_core_iterator::finished());
    };
    let mut got__2_ = match got { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
    let mut data: crate::std_core_bytes::Bytes = got__2_;
    if (crate::std_core_bytes::size_platform_(&data) == 0i32) {
        return crate::unions::Union2::U2(crate::std_core_iterator::finished());
    };
    return crate::unions::Union2::U1(crate::std_core_iterator::emitted::<crate::std_core_bytes::Bytes>(data));
}

pub fn close__Chunks_(streams_: &crate::std_stream::Streams, mut p: crate::std_stream::Chunks) -> crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> {
    return streams_.close__InStream_(p.s);
}

pub fn stream_chunk_size() -> i32 {
    return 65536i32;
}

pub fn fill_from(streams_: &crate::std_stream::Streams, s: &crate::std_stream::InStream, buf: &mut crate::std_core_bytes::Bytes) -> crate::unions::Union2<i64, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> {
    let mut total: i64 = 0i64;
    let mut reading: bool = true;
    loop {
        if !(reading) {
            break;
        };
        let mut got: crate::unions::Union2<i32, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> = streams_.read_to__InStream_Bytes_Int_(s, &mut *buf, crate::std_stream::stream_chunk_size());
        if matches!(got, crate::unions::Union2::U2(_)) {
            let mut got__1_ = match got { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
            return crate::unions::Union2::U2(got__1_);
        };
        let mut got__2_ = match &got { crate::unions::Union2::U1(__v_) => *__v_, _ => unreachable!() };
        let mut n: i32 = got__2_;
        total = i64::wrapping_add(total, ((n) as i64));
        if (n == 0i32) {
            reading = false;
        };
    }
    return crate::unions::Union2::U1(crate::std_core_result::Ok::<i64>(total));
}

pub fn copy_stream(streams_: &crate::std_stream::Streams, s: &crate::std_stream::InStream, w: &crate::std_stream::OutStream) -> crate::unions::Union2<i64, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> {
    let mut buf: crate::std_core_bytes::Bytes = crate::std_core_bytes::mut_bytes(crate::lent::SalvoArray(vec![]));
    let mut total: i64 = 0i64;
    let mut copying: bool = true;
    loop {
        if !(copying) {
            break;
        };
        crate::std_core_bytes::clear_platform_(&mut buf);
        let mut got: crate::unions::Union2<i32, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> = streams_.read_to__InStream_Bytes_Int_(s, &mut buf, crate::std_stream::stream_chunk_size());
        if matches!(got, crate::unions::Union2::U2(_)) {
            let mut got__1_ = match got { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
            return crate::unions::Union2::U2(got__1_);
        };
        let mut got__2_ = match &got { crate::unions::Union2::U1(__v_) => *__v_, _ => unreachable!() };
        let mut n: i32 = got__2_;
        if (n == 0i32) {
            copying = false;
        } else {
            total = i64::wrapping_add(total, streams_.write_bytes(w, &buf));
        };
    }
    return crate::unions::Union2::U1(crate::std_core_result::Ok::<i64>(total));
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

pub fn read_int(streams_: &crate::std_stream::Streams, s: &crate::std_stream::InStream) -> crate::unions::Union3<i32, crate::std_stream::End, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> {
    let mut r: crate::unions::Union3<i64, crate::std_stream::End, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> = crate::std_stream::read_fixed(streams_, s, 4i32);
    return if matches!(r, crate::unions::Union3::U1(_)) {
        let mut r__1_ = match &r { crate::unions::Union3::U1(__v_) => *__v_, _ => unreachable!() };
        return crate::unions::Union3::U1(crate::std_core_result::Ok::<i32>(((r__1_) as i32)));
    } else if matches!(r, crate::unions::Union3::U2(_)) {
        let mut r__2_ = match &r { crate::unions::Union3::U2(__v_) => __v_, _ => unreachable!() };
        return crate::unions::Union3::U2(crate::std_stream::End {});
    } else if matches!(r, crate::unions::Union3::U3(_)) {
        let mut r__3_ = match r { crate::unions::Union3::U3(__v_) => __v_, _ => unreachable!() };
        return crate::unions::Union3::U3(r__3_);
    } else {
        panic!("salvo: unhandled union arm at std.stream:686:5");
    };
}

pub fn read_long(streams_: &crate::std_stream::Streams, s: &crate::std_stream::InStream) -> crate::unions::Union3<i64, crate::std_stream::End, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> {
    return crate::std_stream::read_fixed(streams_, s, 8i32);
}

pub fn read_value<T: crate::lent::Own>(streams_: &crate::std_stream::Streams, s: &crate::std_stream::InStream, decode: &mut dyn FnMut(&crate::std_core_bytes::Bytes) -> Option<T>) -> crate::unions::Union3<T, crate::std_stream::End, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> {
    let mut len: crate::unions::Union3<i32, crate::std_stream::End, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> = crate::std_stream::read_int(streams_, s);
    if matches!(len, crate::unions::Union3::U2(_)) {
        let mut len__1_ = match &len { crate::unions::Union3::U2(__v_) => __v_, _ => unreachable!() };
        return crate::unions::Union3::U2(crate::std_stream::End {});
    };
    if matches!(len, crate::unions::Union3::U3(_)) {
        let mut len__2_ = match len { crate::unions::Union3::U3(__v_) => __v_, _ => unreachable!() };
        return crate::unions::Union3::U3(len__2_);
    };
    let mut len__3_ = match &len { crate::unions::Union3::U1(__v_) => *__v_, _ => unreachable!() };
    let mut n: i32 = len__3_;
    let mut data: crate::unions::Union2<crate::std_core_bytes::Bytes, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> = streams_.read_bytes(s, n);
    if matches!(data, crate::unions::Union2::U2(_)) {
        let mut data__4_ = match data { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        let mut failed: crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>> = data__4_;
        return crate::unions::Union3::U3(crate::std_core_result::Err::<crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>(failed));
    };
    let mut data__5_ = match &data { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
    let mut bytes = data__5_;
    if (crate::std_core_bytes::size_platform_(bytes) < n) {
        return crate::unions::Union3::U3(crate::std_core_result::Err::<crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>(crate::std_core_checked::checked::<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>(crate::unions::Union2::U2(crate::std_stream::StreamFailed { source: String::from("read_value"), message: String::from("the stream ended inside a value") }))));
    };
    let mut v: Option<T> = decode(bytes);
    if v.is_none() {
        return crate::unions::Union3::U3(crate::std_core_result::Err::<crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>(crate::std_core_checked::checked::<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>(crate::unions::Union2::U2(crate::std_stream::StreamFailed { source: String::from("read_value"), message: String::from("the bytes are not a value of the type asked for") }))));
    };
    let mut v__6_ = v.unwrap();
    return crate::unions::Union3::U1(crate::std_core_result::Ok::<T>(v__6_));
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
                let mut __pick1__1_ = __pick1_.unwrap();
                __pick1__1_
            } else {
                panic!("salvo: unreachable at std.stream:804:34")
            }
        });
        j = i32::wrapping_sub(j, 1i32);
    }
    return back;
}

pub fn read_fixed(streams_: &crate::std_stream::Streams, s: &crate::std_stream::InStream, mut width: i32) -> crate::unions::Union3<i64, crate::std_stream::End, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> {
    let mut r: crate::unions::Union2<crate::std_core_bytes::Bytes, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> = streams_.read_bytes(s, width);
    if matches!(r, crate::unions::Union2::U2(_)) {
        let mut r__1_ = match r { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        let mut failed: crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>> = r__1_;
        return crate::unions::Union3::U3(crate::std_core_result::Err::<crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>(failed));
    };
    let mut r__2_ = match &r { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
    let mut data = r__2_;
    if (crate::std_core_bytes::size_platform_(data) == 0i32) {
        return crate::unions::Union3::U2(crate::std_stream::End {});
    };
    if (crate::std_core_bytes::size_platform_(data) < width) {
        return crate::unions::Union3::U3(crate::std_core_result::Err::<crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>(crate::std_core_checked::checked::<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>(crate::unions::Union2::U2(crate::std_stream::StreamFailed { source: String::from("read"), message: String::from("the stream ended inside a number") }))));
    };
    let mut first: i64 = (((({
        let mut __pick2_: Option<u8> = crate::std_core_bytes::get_platform_(data, 0i32);
        if __pick2_.is_some() {
            let mut __pick2__3_ = __pick2_.unwrap();
            __pick2__3_
        } else {
            panic!("salvo: unreachable at std.stream:824:48")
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
                let mut __pick3__4_ = __pick3_.unwrap();
                __pick3__4_
            } else {
                panic!("salvo: unreachable at std.stream:831:55")
            }
        }) as i32)) as i64));
        i = i32::wrapping_add(i, 1i32);
    }
    return crate::unions::Union3::U1(crate::std_core_result::Ok::<i64>(v));
}
