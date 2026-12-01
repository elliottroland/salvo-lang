// Host implementation of the platform declarations of Salvo module `runtime`:
// the primitives only the host can provide (the runtime record). Written by
// hand, against the generated `runtime.sv.rs`.

use crate::std_runtime::*;

// `threadsafe platform type Parker` [runtime-parker]: a thread's handle.
// `std::thread::Thread` is `Clone + Send + Sync`, and its `unpark` keeps a
// token, which is the contract `Parker` states.
#[derive(Clone)]
pub struct Parker {
    thread: std::thread::Thread,
}
crate::lent::lent_by_clone!([] Parker);

pub fn this_parker() -> Parker {
    Parker { thread: std::thread::current() }
}

fn own(p: &Parker) {
    if p.thread.id() != std::thread::current().id() {
        panic!("salvo: a thread parked on another thread's parker [runtime-parker]");
    }
}

pub fn park(p: &Parker) {
    own(p);
    std::thread::park();
}

pub fn park_nanos(p: &Parker, nanos: i64) {
    own(p);
    std::thread::park_timeout(std::time::Duration::from_nanos(nanos.max(0) as u64));
}

pub fn unpark(p: &Parker) {
    p.thread.unpark();
}

// [runtime-kept-fn] A daemon thread: Rust's threads do not hold the
// process open, so the program ends when `main` returns.
pub fn start_thread(body: Box<dyn FnOnce() + Send + 'static>) {
    std::thread::spawn(body);
}

// [runtime-kept-fn] The fault boundary: a panic is answered as its message.
pub fn guarded(body: Box<dyn FnOnce() + Send + 'static>) -> Option<String> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(body)) {
        Ok(()) => None,
        Err(p) => Some(
            p.downcast_ref::<&str>()
                .map(|m| (*m).to_string())
                .or_else(|| p.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "fault".to_string()),
        ),
    }
}

// [runtime-sched] `linear platform type Dyn`: an erased value.
pub struct Dyn {
    pub v: Box<dyn std::any::Any + Send>,
}
crate::lent::lent_by_ref!([] Dyn);

pub fn erase<T: Send + 'static>(v: T) -> Dyn {
    Dyn { v: Box::new(v) }
}

pub fn unerase<T: Send + 'static>(d: Dyn) -> T {
    *d.v.downcast::<T>().expect("salvo: an erased value read back as another type [runtime-sched]")
}

pub fn drop_dyn(d: Dyn) {
    drop(d);
}

// [runtime-sched] `linear platform type Body`: what an activation runs.
pub struct Body {
    pub f: Box<dyn FnMut(i32, i64, Dyn) + Send>,
}
crate::lent::lent_by_ref!([] Body);

pub fn body_of(f: Box<dyn FnMut(i32, i64, Dyn) + Send + 'static>) -> Body {
    Body { f }
}

pub fn activate(mut b: Body, kind: i32, slot: i64, msg: Dyn) -> crate::std_runtime::Ran {
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (b.f)(kind, slot, msg)));
    let fault = outcome.err().map(|p| {
        p.downcast_ref::<&str>()
            .map(|m| (*m).to_string())
            .or_else(|| p.downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "fault".to_string())
    });
    crate::std_runtime::Ran { body: b, fault }
}

pub fn drop_body(b: Body) {
    drop(b);
}

// [net-remote-backpressure] The routing layer's: a GRANT staged for the next
// flush, and the flush.
pub fn granted(addr: i32, pool: i32, from: i64) {
    crate::std_runtime_routing::credit_back(addr, pool, from);
}

pub fn flush_frames() {
    crate::std_runtime_routing::flush();
}

pub fn exit_process(code: i32) -> ! {
    std::process::exit(code)
}

// [runtime-sched] `linear platform type Slot<T>`: a cell of at most one value.
pub struct Slot<T: Send + 'static> {
    v: Option<T>,
}
crate::lent::lent_by_ref!([T: Send + 'static] Slot<T>);

pub fn slot_of<T: Send + 'static>(v: T) -> Slot<T> {
    Slot { v: Some(v) }
}

pub fn slot_empty<T: Send + 'static>() -> Slot<T> {
    Slot { v: None }
}

pub fn slot_take<T: Send + 'static>(s: &mut Slot<T>) -> Option<T> {
    s.v.take()
}

pub fn slot_put<T: Send + 'static>(s: &mut Slot<T>, v: T) {
    s.v = Some(v);
}

pub fn drop_slot<T: Send + 'static>(s: Slot<T>) {
    drop(s);
}

// [runtime-sched] Where this thread is: its pool and the actor whose
// activation it is inside (-1 for none). Main's thread starts on pool 0.
thread_local! {
    static HERE: std::cell::Cell<(i32, i32)> = const { std::cell::Cell::new((0, -1)) };
}

pub fn here_pool() -> i32 {
    HERE.with(|h| h.get().0)
}

pub fn here_actor() -> i32 {
    HERE.with(|h| h.get().1)
}

pub fn set_here(pool: i32, actor: i32) {
    HERE.with(|h| h.set((pool, actor)));
}

// `threadsafe platform handler HostRuntime` [runtime-host]: stateless, so
// sharing it across every thread needs no synchronization.
pub struct HostRuntime;

impl HostRuntime {
    pub fn new() -> Self {
        HostRuntime
    }
}

impl crate::std_runtime::RuntimeHostPlatformSync for HostRuntime {
    // [net-addr-capability] OS entropy: `/dev/urandom` where there is one, and
    // the standard library's per-process random hasher keys otherwise.
    fn secure_bits(&self) -> i64 {
        use std::io::Read;
        let mut b = [0u8; 8];
        if std::fs::File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut b)).is_ok() {
            return i64::from_ne_bytes(b);
        }
        use std::hash::{BuildHasher, Hasher};
        let mut h = std::collections::hash_map::RandomState::new().build_hasher();
        h.write_u64(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(0));
        h.finish() as i64
    }

    fn report(&self, line: &str) {
        eprintln!("{line}");
    }

    // [time-timer] The clock `time.tick()` reads.
    fn mono_nanos(&self) -> i64 {
        crate::hosttime::salvo_mono_nanos()
    }
}

// [test-recover] The boundary for a body that runs once and answers: as
// `trap_boundary`, over an owned closure.
pub fn trap_boundary_once(body: Box<dyn FnOnce() -> Option<String> + Send + 'static>) -> Option<String> {
    let mut body = Some(body);
    trap_boundary(&mut || (body.take().expect("salvo: a once body run twice"))())
}

// [test-recover] The boundary for a lent body that answers: its answer, or
// the panic's message, with the default panic hook silenced meanwhile so the
// trap is reported by whoever asked rather than printed.
pub fn trap_boundary(body: &mut dyn FnMut() -> Option<String>) -> Option<String> {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| body()));
    std::panic::set_hook(hook);
    match r {
        Ok(v) => v,
        Err(p) => Some(
            p.downcast_ref::<String>()
                .cloned()
                .or_else(|| p.downcast_ref::<&str>().map(|m| (*m).to_string()))
                .unwrap_or_else(|| "a trap with no message".to_string()),
        ),
    }
}
