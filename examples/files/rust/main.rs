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
#[path = "scheduler.rs"]
pub mod scheduler;
#[path = "hoststreams.rs"]
pub mod hoststreams;
#[path = "hosttime.rs"]
pub mod hosttime;
#[path = "wire.rs"]
pub mod wire;
#[path = "std/core/actor.rs"]
pub mod std_core_actor;
#[path = "std/core/basic.rs"]
pub mod std_core_basic;
#[path = "std/core/bytes.rs"]
pub mod std_core_bytes;
#[path = "std/core/checked.rs"]
pub mod std_core_checked;
#[path = "std/core/compare.rs"]
pub mod std_core_compare;
#[path = "std/core/console.rs"]
pub mod std_core_console;
#[path = "std/core/deque.rs"]
pub mod std_core_deque;
#[path = "std/core/index.rs"]
pub mod std_core_index;
#[path = "std/core/iterator.rs"]
pub mod std_core_iterator;
#[path = "std/core/list.rs"]
pub mod std_core_list;
#[path = "std/core/map.rs"]
pub mod std_core_map;
#[path = "std/core/nonempty.rs"]
pub mod std_core_nonempty;
#[path = "std/core/result.rs"]
pub mod std_core_result;
#[path = "std/core/set.rs"]
pub mod std_core_set;
#[path = "std/core/string.rs"]
pub mod std_core_string;
#[path = "std/fs.rs"]
pub mod std_fs;
#[path = "std/fs/host.rs"]
pub mod std_fs_host;
#[path = "std/fs/mem.rs"]
pub mod std_fs_mem;
#[path = "std/fs/path.rs"]
pub mod std_fs_path;
#[path = "std/fs/restricted.rs"]
pub mod std_fs_restricted;
#[path = "std/runtime.rs"]
pub mod std_runtime;
#[path = "std/runtime/routing.rs"]
pub mod std_runtime_routing;
#[path = "std/runtime/streams.rs"]
pub mod std_runtime_streams;
#[path = "std/stream.rs"]
pub mod std_stream;
#[path = "std/stream/host.rs"]
pub mod std_stream_host;
#[path = "platform/std/core/bytes.rs"]
pub mod platform_std_core_bytes;
#[path = "platform/std/core/console.rs"]
pub mod platform_std_core_console;
#[path = "platform/std/core/deque.rs"]
pub mod platform_std_core_deque;
#[path = "platform/std/core/list.rs"]
pub mod platform_std_core_list;
#[path = "platform/std/core/map.rs"]
pub mod platform_std_core_map;
#[path = "platform/std/core/set.rs"]
pub mod platform_std_core_set;
#[path = "platform/std/core/string.rs"]
pub mod platform_std_core_string;
#[path = "platform/std/fs/host.rs"]
pub mod platform_std_fs_host;
#[path = "platform/std/runtime/routing.rs"]
pub mod platform_std_runtime_routing;
#[path = "platform/std/runtime/streams.rs"]
pub mod platform_std_runtime_streams;
#[path = "platform/std/runtime.rs"]
pub mod platform_std_runtime;

use crate::std_core_bytes::Bytes;
use crate::std_core_checked::Checked;
use crate::std_stream::Chunks;
use crate::std_core_console::Console;
use crate::std_fs_host::DefaultFs;
use crate::std_stream_host::DefaultStreams;
use crate::std_core_iterator::Finished;
use crate::std_fs::Fs;
use crate::std_fs::FsError;
use crate::std_stream_host::HostRawStreams;
use crate::std_stream::InStream;
use crate::std_stream::Lines;
use crate::std_core_list::List__T_TArray_;
use crate::std_core_string::Mut_Str;
use crate::std_stream::OutStream;
use crate::std_fs_path::Path;
use crate::std_fs_restricted::RestrictedFs;
use crate::std_stream::StreamError;
use crate::std_stream::Streams;
use crate::std_core_list::add_platform_;
use crate::std_core_string::byte_size_platform_;
use crate::std_core_bytes::bytes_of;
use crate::std_stream::close__Chunks_;
use crate::std_stream::close__Lines_;
use crate::std_fs::copy_file;
use crate::std_core_checked::detach;
use crate::std_stream::lines;
use crate::std_core_bytes::mut_bytes;
use crate::std_stream::next__Chunks_;
use crate::std_stream::next__Lines_;
use crate::std_fs::open_chunks;
use crate::std_fs_path::path;
use crate::std_core_console::println__Str_;
use crate::std_fs::read_to_bytes;
use crate::std_fs::read_to_str;
use crate::std_core_bytes::to_hex_platform_;
use crate::std_core_list::to_str;
use crate::std_core_bytes::to_str_platform_;
use crate::std_fs::write_str;


pub fn kind_name__FsError_(kind: &crate::std_fs::FsError) -> String {
    if matches!(kind, crate::std_fs::FsError::NotFound(_)) {
        let mut kind__1_ = match &kind { crate::std_fs::FsError::NotFound(__v_) => __v_, _ => unreachable!() };
        return String::from("not found");
    };
    if matches!(kind, crate::std_fs::FsError::NotADirectory(_)) {
        let mut kind__2_ = match &kind { crate::std_fs::FsError::NotADirectory(__v_) => __v_, _ => unreachable!() };
        return String::from("not a directory");
    };
    if matches!(kind, crate::std_fs::FsError::PathEscapes(_)) {
        let mut kind__3_ = match &kind { crate::std_fs::FsError::PathEscapes(__v_) => __v_, _ => unreachable!() };
        return String::from("escapes the sandbox");
    };
    if matches!(kind, crate::std_fs::FsError::Streaming(_)) {
        let mut kind__4_ = match &kind { crate::std_fs::FsError::Streaming(__v_) => __v_, _ => unreachable!() };
        return crate::kind_name__StreamError_(&kind__4_.error);
    };
    return String::from("other");
}

pub fn kind_name__StreamError_(kind: &crate::std_stream::StreamError) -> String {
    if matches!(kind, crate::std_stream::StreamError::InvalidUtf8(_)) {
        let mut kind__1_ = match &kind { crate::std_stream::StreamError::InvalidUtf8(__v_) => __v_, _ => unreachable!() };
        return String::from("not valid UTF-8");
    };
    return String::from("other");
}

pub fn workflow(fs_: &crate::std_fs::Fs, console_: &crate::std_core_console::Console, streams_: &crate::std_stream::Streams) {
    let mut wrote: crate::std_core_result::Result<i64, crate::std_core_checked::Checked<crate::std_fs::FsError>> = crate::std_fs::write_str(fs_, streams_, &crate::std_fs_path::path(&String::from("notes.txt")), &String::from("alpha\nbeta\ngamma\n"));
    if matches!(wrote, crate::std_core_result::Result::Ok(_)) {
        let mut wrote__1_ = match &wrote { crate::std_core_result::Result::Ok(__v_) => *__v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &format!("wrote {} bytes", wrote__1_));
    } else if matches!(wrote, crate::std_core_result::Result::Err(_)) {
        let mut wrote__2_ = match wrote { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &format!("write failed: {}", crate::kind_name__FsError_(&crate::std_core_checked::detach::<crate::std_fs::FsError>(wrote__2_))));
    } else {
        panic!("salvo: unhandled union arm at main:70:5");
    };
    let mut text: crate::std_core_result::Result<String, crate::std_core_checked::Checked<crate::std_fs::FsError>> = crate::std_fs::read_to_str(fs_, streams_, &crate::std_fs_path::path(&String::from("notes.txt")));
    if matches!(text, crate::std_core_result::Result::Ok(_)) {
        let mut text__3_ = match &text { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &format!("read back {} bytes", crate::std_core_string::byte_size_platform_(text__3_)));
    } else if matches!(text, crate::std_core_result::Result::Err(_)) {
        let mut text__4_ = match text { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &format!("read failed: {}", crate::kind_name__FsError_(&crate::std_core_checked::detach::<crate::std_fs::FsError>(text__4_))));
    } else {
        panic!("salvo: unhandled union arm at main:79:5");
    };
    let mut opened: crate::std_core_result::Result<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> = fs_.open_read(&crate::std_fs_path::path(&String::from("notes.txt")));
    if matches!(opened, crate::std_core_result::Result::Ok(_)) {
        let mut opened__5_ = match opened { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        let mut p: crate::std_stream::Lines = crate::std_stream::lines(opened__5_);
        loop {
            let mut __step__7_: crate::unions::Union2<String, crate::std_core_iterator::Finished> = crate::std_stream::next__Lines_(streams_, &mut p);
            if matches!(__step__7_, crate::unions::Union2::U1(_)) {
                let mut __emitted__8_ = match __step__7_ { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
                let mut line: String = __emitted__8_;
                crate::std_core_console::println__Str_(console_, &format!("line: {}", line));
            } else {
                break;
            };
        }
        let mut closed: crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> = crate::std_stream::close__Lines_(streams_, p);
        if matches!(closed, crate::std_core_result::Result::Err(_)) {
            let mut closed__9_ = match closed { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
            crate::std_core_console::println__Str_(console_, &format!("close failed: {}", crate::kind_name__StreamError_(&crate::std_core_checked::detach::<crate::std_stream::StreamError>(closed__9_))));
        };
    } else if matches!(opened, crate::std_core_result::Result::Err(_)) {
        let mut opened__10_ = match opened { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &format!("open failed: {}", crate::kind_name__FsError_(&crate::std_core_checked::detach::<crate::std_fs::FsError>(opened__10_))));
    } else {
        panic!("salvo: unhandled union arm at main:92:5");
    };
    let mut out: crate::std_core_result::Result<crate::std_stream::OutStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> = fs_.open_append(&crate::std_fs_path::path(&String::from("notes.txt")));
    if matches!(out, crate::std_core_result::Result::Ok(_)) {
        let mut out__11_ = match out { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        let mut w: crate::std_stream::OutStream = out__11_;
        let mut at: i64 = streams_.position__OutStream_(&w);
        let mut n: i64 = streams_.write_line(&w, &String::from("delta"));
        crate::std_core_console::println__Str_(console_, &format!("appended {} bytes at offset {}", n, at));
        let mut shut: crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> = streams_.close__OutStream_(w);
        if matches!(shut, crate::std_core_result::Result::Err(_)) {
            let mut shut__12_ = match shut { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
            crate::std_core_console::println__Str_(console_, &format!("close failed: {}", crate::kind_name__StreamError_(&crate::std_core_checked::detach::<crate::std_stream::StreamError>(shut__12_))));
        };
        let mut resumed: crate::std_core_result::Result<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> = fs_.open_read_at(&crate::std_fs_path::path(&String::from("notes.txt")), at);
        if matches!(resumed, crate::std_core_result::Result::Ok(_)) {
            let mut resumed__13_ = match resumed { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
            let mut s: crate::std_stream::InStream = resumed__13_;
            let mut line: Option<String> = streams_.read_line(&s);
            if line.is_some() {
                let mut line__14_ = line.as_ref().unwrap();
                crate::std_core_console::println__Str_(console_, &format!("at {}: {}", at, line__14_));
            } else if line.is_none() {
                crate::std_core_console::println__Str_(console_, &format!("at {}: end of file", at));
            } else {
                panic!("salvo: unhandled union arm at main:133:21");
            };
            let mut done: crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> = streams_.close__InStream_(s);
            if matches!(done, crate::std_core_result::Result::Err(_)) {
                let mut done__15_ = match done { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
                crate::std_core_console::println__Str_(console_, &format!("close failed: {}", crate::kind_name__StreamError_(&crate::std_core_checked::detach::<crate::std_stream::StreamError>(done__15_))));
            };
        } else if matches!(resumed, crate::std_core_result::Result::Err(_)) {
            let mut resumed__16_ = match resumed { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
            crate::std_core_console::println__Str_(console_, &format!("reopen failed: {}", crate::kind_name__FsError_(&crate::std_core_checked::detach::<crate::std_fs::FsError>(resumed__16_))));
        } else {
            panic!("salvo: unhandled union arm at main:129:13");
        };
    } else if matches!(out, crate::std_core_result::Result::Err(_)) {
        let mut out__17_ = match out { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &format!("append failed: {}", crate::kind_name__FsError_(&crate::std_core_checked::detach::<crate::std_fs::FsError>(out__17_))));
    } else {
        panic!("salvo: unhandled union arm at main:112:5");
    };
    let mut bin: crate::std_core_result::Result<crate::std_stream::OutStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> = fs_.open_write(&crate::std_fs_path::path(&String::from("raw.bin")));
    if matches!(bin, crate::std_core_result::Result::Ok(_)) {
        let mut bin__18_ = match bin { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        let mut w: crate::std_stream::OutStream = bin__18_;
        let mut data: crate::std_core_bytes::Bytes = crate::std_core_bytes::bytes_of(crate::lent::SalvoArray(vec![(((0i32) as i32) as u8), (((255i32) as i32) as u8), (((200i32) as i32) as u8)]));
        let mut n: i64 = streams_.write_bytes(&w, &data);
        let mut m: i64 = streams_.write(&w, &String::from("hé"));
        crate::std_core_console::println__Str_(console_, &format!("wrote {} raw bytes and {} encoded", n, m));
        let mut shut: crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> = streams_.close__OutStream_(w);
        if matches!(shut, crate::std_core_result::Result::Err(_)) {
            let mut shut__19_ = match shut { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
            crate::std_core_console::println__Str_(console_, &format!("close failed: {}", crate::kind_name__StreamError_(&crate::std_core_checked::detach::<crate::std_stream::StreamError>(shut__19_))));
        };
    } else if matches!(bin, crate::std_core_result::Result::Err(_)) {
        let mut bin__20_ = match bin { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &format!("raw open failed: {}", crate::kind_name__FsError_(&crate::std_core_checked::detach::<crate::std_fs::FsError>(bin__20_))));
    } else {
        panic!("salvo: unhandled union arm at main:161:5");
    };
    let mut raw: crate::std_core_result::Result<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> = fs_.open_read(&crate::std_fs_path::path(&String::from("raw.bin")));
    if matches!(raw, crate::std_core_result::Result::Ok(_)) {
        let mut raw__21_ = match raw { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        let mut s: crate::std_stream::InStream = raw__21_;
        let mut head: crate::std_core_result::Result<crate::std_core_bytes::Bytes, crate::std_core_checked::Checked<crate::std_stream::StreamError>> = streams_.read_bytes(&s, 3i32);
        if matches!(head, crate::std_core_result::Result::Ok(_)) {
            let mut head__22_ = match &head { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
            crate::std_core_console::println__Str_(console_, &format!("first three: {} = {}", crate::std_core_bytes::to_str_platform_(head__22_), crate::std_core_bytes::to_hex_platform_(head__22_)));
        } else if matches!(head, crate::std_core_result::Result::Err(_)) {
            let mut head__23_ = match head { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
            crate::std_core_console::println__Str_(console_, &format!("byte read failed: {}", crate::kind_name__StreamError_(&crate::std_core_checked::detach::<crate::std_stream::StreamError>(head__23_))));
        } else {
            panic!("salvo: unhandled union arm at main:184:13");
        };
        let mut tail: crate::std_core_result::Result<String, crate::std_core_checked::Checked<crate::std_stream::StreamError>> = streams_.read_all(&s);
        if matches!(tail, crate::std_core_result::Result::Ok(_)) {
            let mut tail__24_ = match &tail { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
            crate::std_core_console::println__Str_(console_, &format!("the rest, as text: {}", tail__24_));
        } else if matches!(tail, crate::std_core_result::Result::Err(_)) {
            let mut tail__25_ = match tail { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
            crate::std_core_console::println__Str_(console_, &format!("decode failed: {}", crate::kind_name__StreamError_(&crate::std_core_checked::detach::<crate::std_stream::StreamError>(tail__25_))));
        } else {
            panic!("salvo: unhandled union arm at main:195:13");
        };
        let mut done: crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> = streams_.close__InStream_(s);
        if matches!(done, crate::std_core_result::Result::Err(_)) {
            let mut done__26_ = match done { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
            crate::std_core_console::println__Str_(console_, &format!("close failed: {}", crate::kind_name__StreamError_(&crate::std_core_checked::detach::<crate::std_stream::StreamError>(done__26_))));
        };
    } else if matches!(raw, crate::std_core_result::Result::Err(_)) {
        let mut raw__27_ = match raw { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &format!("raw read failed: {}", crate::kind_name__FsError_(&crate::std_core_checked::detach::<crate::std_fs::FsError>(raw__27_))));
    } else {
        panic!("salvo: unhandled union arm at main:180:5");
    };
    let mut split: crate::std_core_result::Result<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> = fs_.open_read_at(&crate::std_fs_path::path(&String::from("raw.bin")), 5i64);
    if matches!(split, crate::std_core_result::Result::Ok(_)) {
        let mut split__28_ = match split { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        let mut s: crate::std_stream::InStream = split__28_;
        let mut broken: crate::std_core_result::Result<String, crate::std_core_checked::Checked<crate::std_stream::StreamError>> = streams_.read_all(&s);
        if matches!(broken, crate::std_core_result::Result::Ok(_)) {
            let mut broken__29_ = match &broken { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
            crate::std_core_console::println__Str_(console_, &format!("unexpected: {} decoded", broken__29_));
        } else if matches!(broken, crate::std_core_result::Result::Err(_)) {
            let mut broken__30_ = match broken { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
            crate::std_core_console::println__Str_(console_, &format!("mid-character: {}", crate::kind_name__StreamError_(&crate::std_core_checked::detach::<crate::std_stream::StreamError>(broken__30_))));
        } else {
            panic!("salvo: unhandled union arm at main:221:13");
        };
        let mut done: crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> = streams_.close__InStream_(s);
        if matches!(done, crate::std_core_result::Result::Ok(_)) {
            let mut done__31_ = match &done { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
            crate::std_core_console::println__Str_(console_, &String::from("unexpected: the failure was not recorded"));
        } else if matches!(done, crate::std_core_result::Result::Err(_)) {
            let mut done__32_ = match done { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
            crate::std_core_console::println__Str_(console_, &format!("and again at close: {}", crate::kind_name__StreamError_(&crate::std_core_checked::detach::<crate::std_stream::StreamError>(done__32_))));
        } else {
            panic!("salvo: unhandled union arm at main:230:13");
        };
    } else if matches!(split, crate::std_core_result::Result::Err(_)) {
        let mut split__33_ = match split { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &format!("split open failed: {}", crate::kind_name__FsError_(&crate::std_core_checked::detach::<crate::std_fs::FsError>(split__33_))));
    } else {
        panic!("salvo: unhandled union arm at main:217:5");
    };
    let mut held: crate::std_core_result::Result<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> = fs_.open_read(&crate::std_fs_path::path(&String::from("raw.bin")));
    if matches!(held, crate::std_core_result::Result::Ok(_)) {
        let mut held__34_ = match held { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        let mut s: crate::std_stream::InStream = held__34_;
        let mut buf: crate::std_core_bytes::Bytes = crate::std_core_bytes::mut_bytes(crate::lent::SalvoArray(vec![]));
        let mut steps: i32 = 0i32;
        let mut moved: i32 = 0i32;
        let mut reading: bool = true;
        loop {
            if !(reading) {
                break;
            };
            crate::std_core_bytes::clear_platform_(&mut buf);
            let mut got: crate::std_core_result::Result<i32, crate::std_core_checked::Checked<crate::std_stream::StreamError>> = streams_.read_to__InStream_Bytes_Int_(&s, &mut buf, 4i32);
            if matches!(got, crate::std_core_result::Result::Ok(_)) {
                let mut got__35_ = match &got { crate::std_core_result::Result::Ok(__v_) => *__v_, _ => unreachable!() };
                let mut n: i32 = got__35_;
                if (n == 0i32) {
                    reading = false;
                } else {
                    steps = i32::wrapping_add(steps, 1i32);
                    moved = i32::wrapping_add(moved, n);
                };
            } else if matches!(got, crate::std_core_result::Result::Err(_)) {
                let mut got__36_ = match got { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
                crate::std_core_console::println__Str_(console_, &format!("fill failed: {}", crate::kind_name__StreamError_(&crate::std_core_checked::detach::<crate::std_stream::StreamError>(got__36_))));
                reading = false;
            } else {
                panic!("salvo: unhandled union arm at main:259:17");
            };
        }
        crate::std_core_console::println__Str_(console_, &format!("filled {} bytes in {} reads, one buffer", moved, steps));
        let mut done: crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> = streams_.close__InStream_(s);
        if matches!(done, crate::std_core_result::Result::Err(_)) {
            let mut done__37_ = match done { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
            crate::std_core_console::println__Str_(console_, &format!("close failed: {}", crate::kind_name__StreamError_(&crate::std_core_checked::detach::<crate::std_stream::StreamError>(done__37_))));
        };
    } else if matches!(held, crate::std_core_result::Result::Err(_)) {
        let mut held__38_ = match held { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &format!("fill open failed: {}", crate::kind_name__FsError_(&crate::std_core_checked::detach::<crate::std_fs::FsError>(held__38_))));
    } else {
        panic!("salvo: unhandled union arm at main:249:5");
    };
    let mut lined: crate::std_core_result::Result<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> = fs_.open_read(&crate::std_fs_path::path(&String::from("notes.txt")));
    if matches!(lined, crate::std_core_result::Result::Ok(_)) {
        let mut lined__39_ = match lined { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        let mut s: crate::std_stream::InStream = lined__39_;
        let mut line: String = crate::std_core_string::Mut_Str(crate::lent::SalvoArray(vec![]));
        let mut longest: i32 = 0i32;
        let mut reading: bool = true;
        loop {
            if !(reading) {
                break;
            };
            crate::std_core_string::clear_platform_(&mut line);
            if streams_.read_line_to(&s, &mut line) {
                if (crate::std_core_string::size_platform_(&line) > longest) {
                    longest = crate::std_core_string::size_platform_(&line);
                };
            } else {
                reading = false;
            };
        }
        crate::std_core_console::println__Str_(console_, &format!("longest line: {} characters", longest));
        let mut done: crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> = streams_.close__InStream_(s);
        if matches!(done, crate::std_core_result::Result::Err(_)) {
            let mut done__40_ = match done { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
            crate::std_core_console::println__Str_(console_, &format!("close failed: {}", crate::kind_name__StreamError_(&crate::std_core_checked::detach::<crate::std_stream::StreamError>(done__40_))));
        };
    } else if matches!(lined, crate::std_core_result::Result::Err(_)) {
        let mut lined__41_ = match lined { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &format!("lines open failed: {}", crate::kind_name__FsError_(&crate::std_core_checked::detach::<crate::std_fs::FsError>(lined__41_))));
    } else {
        panic!("salvo: unhandled union arm at main:288:5");
    };
    let mut ch: crate::std_core_result::Result<crate::std_stream::Chunks, crate::std_core_checked::Checked<crate::std_fs::FsError>> = crate::std_fs::open_chunks(fs_, streams_, &crate::std_fs_path::path(&String::from("raw.bin")), 4i32);
    if matches!(ch, crate::std_core_result::Result::Ok(_)) {
        let mut ch__42_ = match ch { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        let mut p: crate::std_core_result::Result<crate::std_stream::Chunks, crate::std_core_checked::Checked<crate::std_fs::FsError>> = crate::std_core_result::Result::Ok(ch__42_);
        let mut seen: i32 = 0i32;
        loop {
            let mut __step__44_: crate::unions::Union2<crate::std_core_bytes::Bytes, crate::std_core_iterator::Finished> = crate::std_stream::next__Chunks_(streams_, if matches!(p, crate::std_core_result::Result::Ok(_)) {
                let mut __arm1 = match &mut p { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
                &mut *__arm1
            } else {
                panic!("salvo: unhandled union arm at ");
            });
            if matches!(__step__44_, crate::unions::Union2::U1(_)) {
                let mut __emitted__45_ = match __step__44_ { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
                let mut chunk: crate::std_core_bytes::Bytes = __emitted__45_;
                seen = i32::wrapping_add(seen, crate::std_core_bytes::size_platform_(&chunk));
            } else {
                break;
            };
        }
        crate::std_core_console::println__Str_(console_, &format!("chunks saw {} bytes", seen));
        let mut done: crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> = crate::std_stream::close__Chunks_(streams_, if matches!(p, crate::std_core_result::Result::Ok(_)) {
            let mut __arm2 = match p { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
            __arm2
        } else {
            panic!("salvo: unhandled union arm at ");
        });
        if matches!(done, crate::std_core_result::Result::Err(_)) {
            let mut done__46_ = match done { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
            crate::std_core_console::println__Str_(console_, &format!("close failed: {}", crate::kind_name__StreamError_(&crate::std_core_checked::detach::<crate::std_stream::StreamError>(done__46_))));
        };
    } else if matches!(ch, crate::std_core_result::Result::Err(_)) {
        let mut ch__47_ = match ch { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &format!("chunks failed: {}", crate::kind_name__FsError_(&crate::std_core_checked::detach::<crate::std_fs::FsError>(ch__47_))));
    } else {
        panic!("salvo: unhandled union arm at main:319:5");
    };
    let mut copied: crate::std_core_result::Result<i64, crate::std_core_checked::Checked<crate::std_fs::FsError>> = crate::std_fs::copy_file(fs_, streams_, &crate::std_fs_path::path(&String::from("notes.txt")), &crate::std_fs_path::path(&String::from("notes-copy.txt")));
    if matches!(copied, crate::std_core_result::Result::Ok(_)) {
        let mut copied__48_ = match &copied { crate::std_core_result::Result::Ok(__v_) => *__v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &format!("copied {} bytes", copied__48_));
    } else if matches!(copied, crate::std_core_result::Result::Err(_)) {
        let mut copied__49_ = match copied { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &format!("copy failed: {}", crate::kind_name__FsError_(&crate::std_core_checked::detach::<crate::std_fs::FsError>(copied__49_))));
    } else {
        panic!("salvo: unhandled union arm at main:341:5");
    };
    let mut whole: crate::std_core_result::Result<crate::std_core_bytes::Bytes, crate::std_core_checked::Checked<crate::std_fs::FsError>> = crate::std_fs::read_to_bytes(fs_, streams_, &crate::std_fs_path::path(&String::from("raw.bin")));
    if matches!(whole, crate::std_core_result::Result::Ok(_)) {
        let mut whole__50_ = match &whole { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &format!("raw.bin is {} bytes: {}", crate::std_core_bytes::size_platform_(whole__50_), crate::std_core_bytes::to_hex_platform_(whole__50_)));
    } else if matches!(whole, crate::std_core_result::Result::Err(_)) {
        let mut whole__51_ = match whole { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &format!("byte read failed: {}", crate::kind_name__FsError_(&crate::std_core_checked::detach::<crate::std_fs::FsError>(whole__51_))));
    } else {
        panic!("salvo: unhandled union arm at main:350:5");
    };
    let mut failures: Vec<crate::std_fs::FsError> = vec![];
    let mut missing: crate::std_core_result::Result<String, crate::std_core_checked::Checked<crate::std_fs::FsError>> = crate::std_fs::read_to_str(fs_, streams_, &crate::std_fs_path::path(&String::from("nope.txt")));
    if matches!(missing, crate::std_core_result::Result::Ok(_)) {
        let mut missing__52_ = match &missing { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &format!("unexpected: {}", missing__52_));
    } else if matches!(missing, crate::std_core_result::Result::Err(_)) {
        let mut missing__53_ = match missing { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
        crate::std_core_list::add_platform_::<crate::std_fs::FsError>(&mut failures, crate::std_core_checked::detach::<crate::std_fs::FsError>(missing__53_));
    } else {
        panic!("salvo: unhandled union arm at main:364:5");
    };
    let mut not_a_dir: crate::std_core_result::Result<Vec<String>, crate::std_core_checked::Checked<crate::std_fs::FsError>> = fs_.list_dir(&crate::std_fs_path::path(&String::from("notes.txt")));
    if matches!(not_a_dir, crate::std_core_result::Result::Ok(_)) {
        let mut not_a_dir__54_ = match &not_a_dir { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &format!("unexpected: {}", crate::std_core_list::to_str(not_a_dir__54_, &mut |__a0_| format!("{}", __a0_))));
    } else if matches!(not_a_dir, crate::std_core_result::Result::Err(_)) {
        let mut not_a_dir__55_ = match not_a_dir { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
        crate::std_core_list::add_platform_::<crate::std_fs::FsError>(&mut failures, crate::std_core_checked::detach::<crate::std_fs::FsError>(not_a_dir__55_));
    } else {
        panic!("salvo: unhandled union arm at main:373:5");
    };
    crate::std_core_console::println__Str_(console_, &format!("failures: {}", crate::std_core_list::size_platform_::<crate::std_fs::FsError>(&failures)));
    for mut kind in failures.iter() {
        crate::std_core_console::println__Str_(console_, &format!("  {}", crate::kind_name__FsError_(&(kind).clone())));
    }
    for mut name in crate::std_core_list::List__T_TArray_::<String>(String::from("notes.txt"), crate::lent::SalvoArray(vec![String::from("notes-copy.txt"), String::from("raw.bin")])).into_iter() {
        let mut gone: crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_fs::FsError>> = fs_.delete(&crate::std_fs_path::path(&name));
        if matches!(gone, crate::std_core_result::Result::Err(_)) {
            let mut gone__56_ = match gone { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
            crate::std_core_console::println__Str_(console_, &format!("delete failed: {}", crate::kind_name__FsError_(&crate::std_core_checked::detach::<crate::std_fs::FsError>(gone__56_))));
        };
    }
    crate::std_core_console::println__Str_(console_, &String::from("cleaned up"));
}

pub fn sandbox_edges(fs_: &crate::std_fs::Fs, console_: &crate::std_core_console::Console, streams_: &crate::std_stream::Streams) {
    let mut inside: crate::std_core_result::Result<i64, crate::std_core_checked::Checked<crate::std_fs::FsError>> = crate::std_fs::write_str(fs_, streams_, &crate::std_fs_path::path(&String::from("sub/../probe.txt")), &String::from("inside\n"));
    if matches!(inside, crate::std_core_result::Result::Ok(_)) {
        let mut inside__1_ = match &inside { crate::std_core_result::Result::Ok(__v_) => *__v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &format!("through `..`: wrote {} bytes", inside__1_));
    } else if matches!(inside, crate::std_core_result::Result::Err(_)) {
        let mut inside__2_ = match inside { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &format!("through `..`: {}", crate::kind_name__FsError_(&crate::std_core_checked::detach::<crate::std_fs::FsError>(inside__2_))));
    } else {
        panic!("salvo: unhandled union arm at main:402:5");
    };
    let mut up: crate::std_core_result::Result<String, crate::std_core_checked::Checked<crate::std_fs::FsError>> = crate::std_fs::read_to_str(fs_, streams_, &crate::std_fs_path::path(&String::from("../secret.txt")));
    if matches!(up, crate::std_core_result::Result::Ok(_)) {
        let mut up__3_ = match &up { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &String::from("unexpected: read outside the sandbox"));
    } else if matches!(up, crate::std_core_result::Result::Err(_)) {
        let mut up__4_ = match up { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &format!("climbing out: {}", crate::kind_name__FsError_(&crate::std_core_checked::detach::<crate::std_fs::FsError>(up__4_))));
    } else {
        panic!("salvo: unhandled union arm at main:411:5");
    };
    let mut absolute: crate::std_core_result::Result<String, crate::std_core_checked::Checked<crate::std_fs::FsError>> = crate::std_fs::read_to_str(fs_, streams_, &crate::std_fs_path::path(&String::from("/etc/hosts")));
    if matches!(absolute, crate::std_core_result::Result::Ok(_)) {
        let mut absolute__5_ = match &absolute { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &String::from("unexpected: an absolute path resolved"));
    } else if matches!(absolute, crate::std_core_result::Result::Err(_)) {
        let mut absolute__6_ = match absolute { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &format!("absolute path: {}", crate::kind_name__FsError_(&crate::std_core_checked::detach::<crate::std_fs::FsError>(absolute__6_))));
    } else {
        panic!("salvo: unhandled union arm at main:420:5");
    };
    let mut probe: crate::std_fs_path::Path = crate::std_fs_path::path(&String::from("probe.txt"));
    crate::std_core_console::println__Str_(console_, &format!("probe still there: {}", fs_.exists(&probe)));
    let mut gone: crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_fs::FsError>> = fs_.delete(&probe);
    if matches!(gone, crate::std_core_result::Result::Err(_)) {
        let mut gone__7_ = match gone { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &format!("delete failed: {}", crate::kind_name__FsError_(&crate::std_core_checked::detach::<crate::std_fs::FsError>(gone__7_))));
    };
}

pub fn main() {
    crate::scheduler::salvo_set_protocols(vec![("Faults".to_string(), crate::std_core_actor::__PROTO_Faults_.to_string())]);
    let mut __use__1_: crate::std_core_console::__Platform_StdConsole_ = crate::std_core_console::__Platform_StdConsole_::new();
    let __handle__2_ = crate::std_core_console::Console::shared(__use__1_);
    let mut __use__3_: crate::std_stream_host::HostRawStreams = crate::std_stream_host::HostRawStreams::new();
    let __handle__4_ = crate::std_stream_host::RawStreams::shared(__use__3_);
    let mut __use__5_: crate::std_stream_host::DefaultStreams = crate::std_stream_host::DefaultStreams::new(__handle__4_.clone());
    let __handle__6_ = crate::std_stream::Streams::shared(__use__5_);
    let mut __use__7_: crate::std_fs_host::__Platform_HostRawFs_ = crate::std_fs_host::__Platform_HostRawFs_::new();
    let __handle__8_ = crate::std_fs_host::RawFs::locked(__use__7_);
    let mut __use__9_: crate::std_fs_host::DefaultFs = crate::std_fs_host::DefaultFs::new(__handle__8_.clone(), __handle__6_.clone());
    let __handle__10_ = crate::std_fs::Fs::shared(__use__9_);
    let mut root: crate::std_fs_path::Path = crate::std_fs_path::path(&String::from("tmp/files-example"));
    let mut made: crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_fs::FsError>> = __handle__10_.create_dirs(&root);
    if matches!(made, crate::std_core_result::Result::Err(_)) {
        let mut made__11_ = match made { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(&__handle__2_, &format!("cannot create the working directory: {}", crate::kind_name__FsError_(&crate::std_core_checked::detach::<crate::std_fs::FsError>(made__11_))));
        return;
    };
    crate::std_core_console::println__Str_(&__handle__2_, &String::from("-- the real filesystem, scoped to one directory --"));
    {
        let mut __use__12_: crate::std_fs_restricted::RestrictedFs = crate::std_fs_restricted::RestrictedFs::new((root).clone(), __handle__10_.clone(), __handle__6_.clone());
        let __handle__13_ = crate::std_fs::Fs::shared(__use__12_);
        crate::workflow(&__handle__13_, &__handle__2_, &__handle__6_);
        crate::sandbox_edges(&__handle__13_, &__handle__2_, &__handle__6_);
    };
    let mut gone: crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_fs::FsError>> = __handle__10_.delete(&root);
    if matches!(gone, crate::std_core_result::Result::Err(_)) {
        let mut gone__14_ = match gone { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(&__handle__2_, &format!("cleanup failed: {}", crate::kind_name__FsError_(&crate::std_core_checked::detach::<crate::std_fs::FsError>(gone__14_))));
    };
    crate::std_core_console::println__Str_(&__handle__2_, &String::from("-- the same code, with no disk at all --"));
    {
        let __use__15_ = std::sync::Arc::new(std::sync::Mutex::new(crate::std_fs_mem::MemFs::new()));
        let __handle__16_ = crate::std_fs::Fs::share_locked(__use__15_.clone());
        let __handle__17_ = crate::std_stream::Streams::share_locked(__use__15_.clone());
        crate::workflow(&__handle__16_, &__handle__2_, &__handle__17_);
    };
}
