#![allow(non_snake_case, non_camel_case_types, unused_mut, unused_parens, unused_imports, dead_code, unreachable_code, unused_variables, path_statements, unused_must_use, suspicious_double_ref_op, non_upper_case_globals, unused_braces, unused_assignments)]
#[path = "lent.rs"]
pub mod lent;
#[path = "strings.rs"]
pub mod strings;
#[path = "seq.rs"]
pub mod seq;
#[path = "index.rs"]
pub mod index;
#[path = "trace.rs"]
pub mod trace;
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
use crate::std_stream::Chunks_close;
use crate::std_stream::Chunks_next;
use crate::std_core_console::Console;
use crate::std_fs_host::DefaultFs;
use crate::std_stream_host::DefaultStreams;
use crate::std_fs::Fs;
use crate::std_fs::FsError;
use crate::std_stream_host::HostRawStreams;
use crate::std_stream::InStream;
use crate::std_stream::Lines;
use crate::std_stream::Lines_close;
use crate::std_stream::Lines_next;
use crate::std_core_list::List_new;
use crate::std_stream::OutStream;
use crate::std_fs_path::Path;
use crate::std_fs_restricted::RestrictedFs;
use crate::std_core_string::Str_Mut_new;
use crate::std_core_console::Str_println;
use crate::std_stream::StreamError;
use crate::std_stream::Streams;
use crate::std_core_list::add_platform_;
use crate::std_core_string::byte_size_platform_;
use crate::std_core_bytes::bytes_of;
use crate::std_fs::copy_file;
use crate::std_core_checked::detach;
use crate::std_stream::lines;
use crate::std_core_bytes::mut_bytes;
use crate::std_fs::open_chunks;
use crate::std_fs_path::path;
use crate::std_fs::read_to_bytes;
use crate::std_fs::read_to_str;
use crate::std_core_bytes::to_hex_platform_;
use crate::std_core_list::to_str;
use crate::std_core_bytes::to_str_platform_;
use crate::std_fs::write_str;


pub fn FsError_kind_name(kind: &crate::std_fs::FsError) -> String {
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
        let mut kind_streaming = match &kind { crate::std_fs::FsError::Streaming(__v_) => __v_, _ => unreachable!() };
        return crate::StreamError_kind_name(&kind_streaming.error);
    };
    return String::from("other");
}

pub fn StreamError_kind_name(kind: &crate::std_stream::StreamError) -> String {
    if matches!(kind, crate::std_stream::StreamError::InvalidUtf8(_)) {
        let mut kind__1_ = match &kind { crate::std_stream::StreamError::InvalidUtf8(__v_) => __v_, _ => unreachable!() };
        return String::from("not valid UTF-8");
    };
    return String::from("other");
}

pub fn workflow(fs_: &crate::std_fs::Fs, console_: &crate::std_core_console::Console, streams_: &crate::std_stream::Streams) {
    let mut wrote: crate::std_core_result::Result<i64, crate::std_core_checked::Checked<crate::std_fs::FsError>> = crate::std_fs::write_str(fs_, streams_, &crate::std_fs_path::path(&String::from("notes.txt")), &String::from("alpha\nbeta\ngamma\n"));
    if matches!(wrote, crate::std_core_result::Result::Ok(_)) {
        let mut wrote_ok = match &wrote { crate::std_core_result::Result::Ok(__v_) => *__v_, _ => unreachable!() };
        crate::std_core_console::Str_println(console_, &format!("wrote {} bytes", wrote_ok));
    } else if matches!(wrote, crate::std_core_result::Result::Err(_, ..)) {
        let mut wrote_err = match wrote { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        crate::std_core_console::Str_println(console_, &format!("write failed: {}", crate::FsError_kind_name(&crate::std_core_checked::detach::<crate::std_fs::FsError>(wrote_err))));
    } else {
        panic!("salvo: unhandled union arm at main:70:5");
    };
    let mut text: crate::std_core_result::Result<String, crate::std_core_checked::Checked<crate::std_fs::FsError>> = crate::std_fs::read_to_str(fs_, streams_, &crate::std_fs_path::path(&String::from("notes.txt")));
    if matches!(text, crate::std_core_result::Result::Ok(_)) {
        let mut text_ok = match &text { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::Str_println(console_, &format!("read back {} bytes", crate::std_core_string::byte_size_platform_(text_ok)));
    } else if matches!(text, crate::std_core_result::Result::Err(_, ..)) {
        let mut text_err = match text { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        crate::std_core_console::Str_println(console_, &format!("read failed: {}", crate::FsError_kind_name(&crate::std_core_checked::detach::<crate::std_fs::FsError>(text_err))));
    } else {
        panic!("salvo: unhandled union arm at main:79:5");
    };
    let mut opened: crate::std_core_result::Result<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> = fs_.open_read(&crate::std_fs_path::path(&String::from("notes.txt")));
    if matches!(opened, crate::std_core_result::Result::Ok(_)) {
        let mut opened_ok = match opened { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        let mut p: crate::std_stream::Lines = crate::std_stream::lines(opened_ok);
        loop {
            let mut __step__2_: Option<String> = crate::std_stream::Lines_next(streams_, &mut p);
            if __step__2_.is_some() {
                let mut __emitted__3_ = __step__2_.unwrap();
                let mut line: String = __emitted__3_;
                crate::std_core_console::Str_println(console_, &format!("line: {}", line));
            } else {
                break;
            };
        }
        let mut closed: crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> = crate::std_stream::Lines_close(streams_, p);
        if matches!(closed, crate::std_core_result::Result::Err(_, ..)) {
            let mut closed_err = match closed { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            crate::std_core_console::Str_println(console_, &format!("close failed: {}", crate::StreamError_kind_name(&crate::std_core_checked::detach::<crate::std_stream::StreamError>(closed_err))));
        };
    } else if matches!(opened, crate::std_core_result::Result::Err(_, ..)) {
        let mut opened_err = match opened { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        crate::std_core_console::Str_println(console_, &format!("open failed: {}", crate::FsError_kind_name(&crate::std_core_checked::detach::<crate::std_fs::FsError>(opened_err))));
    } else {
        panic!("salvo: unhandled union arm at main:92:5");
    };
    let mut out: crate::std_core_result::Result<crate::std_stream::OutStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> = fs_.open_append(&crate::std_fs_path::path(&String::from("notes.txt")));
    if matches!(out, crate::std_core_result::Result::Ok(_)) {
        let mut out_ok = match out { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        let mut w: crate::std_stream::OutStream = out_ok;
        let mut at: i64 = streams_.out_position(&w);
        let mut n: i64 = streams_.write_line(&w, &String::from("delta"));
        crate::std_core_console::Str_println(console_, &format!("appended {} bytes at offset {}", n, at));
        let mut shut: crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> = streams_.out_close(w);
        if matches!(shut, crate::std_core_result::Result::Err(_, ..)) {
            let mut shut_err = match shut { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            crate::std_core_console::Str_println(console_, &format!("close failed: {}", crate::StreamError_kind_name(&crate::std_core_checked::detach::<crate::std_stream::StreamError>(shut_err))));
        };
        let mut resumed: crate::std_core_result::Result<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> = fs_.open_read_at(&crate::std_fs_path::path(&String::from("notes.txt")), at);
        if matches!(resumed, crate::std_core_result::Result::Ok(_)) {
            let mut resumed_ok = match resumed { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
            let mut s: crate::std_stream::InStream = resumed_ok;
            let mut line: Option<String> = streams_.read_line(&s);
            if line.is_some() {
                let mut line_str = line.as_ref().unwrap();
                crate::std_core_console::Str_println(console_, &format!("at {}: {}", at, line_str));
            } else if line.is_none() {
                crate::std_core_console::Str_println(console_, &format!("at {}: end of file", at));
            } else {
                panic!("salvo: unhandled union arm at main:133:21");
            };
            let mut done: crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> = streams_.in_close(s);
            if matches!(done, crate::std_core_result::Result::Err(_, ..)) {
                let mut done_err = match done { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
                crate::std_core_console::Str_println(console_, &format!("close failed: {}", crate::StreamError_kind_name(&crate::std_core_checked::detach::<crate::std_stream::StreamError>(done_err))));
            };
        } else if matches!(resumed, crate::std_core_result::Result::Err(_, ..)) {
            let mut resumed_err = match resumed { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            crate::std_core_console::Str_println(console_, &format!("reopen failed: {}", crate::FsError_kind_name(&crate::std_core_checked::detach::<crate::std_fs::FsError>(resumed_err))));
        } else {
            panic!("salvo: unhandled union arm at main:129:13");
        };
    } else if matches!(out, crate::std_core_result::Result::Err(_, ..)) {
        let mut out_err = match out { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        crate::std_core_console::Str_println(console_, &format!("append failed: {}", crate::FsError_kind_name(&crate::std_core_checked::detach::<crate::std_fs::FsError>(out_err))));
    } else {
        panic!("salvo: unhandled union arm at main:112:5");
    };
    let mut bin: crate::std_core_result::Result<crate::std_stream::OutStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> = fs_.open_write(&crate::std_fs_path::path(&String::from("raw.bin")));
    if matches!(bin, crate::std_core_result::Result::Ok(_)) {
        let mut bin_ok = match bin { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        let mut w: crate::std_stream::OutStream = bin_ok;
        let mut data: crate::std_core_bytes::Bytes = crate::std_core_bytes::bytes_of(crate::lent::SalvoArray(vec![(((0i32) as i32) as u8), (((255i32) as i32) as u8), (((200i32) as i32) as u8)]));
        let mut n: i64 = streams_.write_bytes(&w, &data);
        let mut m: i64 = streams_.write(&w, &String::from("hé"));
        crate::std_core_console::Str_println(console_, &format!("wrote {} raw bytes and {} encoded", n, m));
        let mut shut: crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> = streams_.out_close(w);
        if matches!(shut, crate::std_core_result::Result::Err(_, ..)) {
            let mut shut_err2 = match shut { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            crate::std_core_console::Str_println(console_, &format!("close failed: {}", crate::StreamError_kind_name(&crate::std_core_checked::detach::<crate::std_stream::StreamError>(shut_err2))));
        };
    } else if matches!(bin, crate::std_core_result::Result::Err(_, ..)) {
        let mut bin_err = match bin { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        crate::std_core_console::Str_println(console_, &format!("raw open failed: {}", crate::FsError_kind_name(&crate::std_core_checked::detach::<crate::std_fs::FsError>(bin_err))));
    } else {
        panic!("salvo: unhandled union arm at main:161:5");
    };
    let mut raw: crate::std_core_result::Result<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> = fs_.open_read(&crate::std_fs_path::path(&String::from("raw.bin")));
    if matches!(raw, crate::std_core_result::Result::Ok(_)) {
        let mut raw_ok = match raw { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        let mut s: crate::std_stream::InStream = raw_ok;
        let mut head: crate::std_core_result::Result<crate::std_core_bytes::Bytes, crate::std_core_checked::Checked<crate::std_stream::StreamError>> = streams_.read_bytes(&s, 3i32);
        if matches!(head, crate::std_core_result::Result::Ok(_)) {
            let mut head_ok = match &head { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
            crate::std_core_console::Str_println(console_, &format!("first three: {} = {}", crate::std_core_bytes::to_str_platform_(head_ok), crate::std_core_bytes::to_hex_platform_(head_ok)));
        } else if matches!(head, crate::std_core_result::Result::Err(_, ..)) {
            let mut head_err = match head { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            crate::std_core_console::Str_println(console_, &format!("byte read failed: {}", crate::StreamError_kind_name(&crate::std_core_checked::detach::<crate::std_stream::StreamError>(head_err))));
        } else {
            panic!("salvo: unhandled union arm at main:184:13");
        };
        let mut tail: crate::std_core_result::Result<String, crate::std_core_checked::Checked<crate::std_stream::StreamError>> = streams_.read_all(&s);
        if matches!(tail, crate::std_core_result::Result::Ok(_)) {
            let mut tail_ok = match &tail { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
            crate::std_core_console::Str_println(console_, &format!("the rest, as text: {}", tail_ok));
        } else if matches!(tail, crate::std_core_result::Result::Err(_, ..)) {
            let mut tail_err = match tail { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            crate::std_core_console::Str_println(console_, &format!("decode failed: {}", crate::StreamError_kind_name(&crate::std_core_checked::detach::<crate::std_stream::StreamError>(tail_err))));
        } else {
            panic!("salvo: unhandled union arm at main:195:13");
        };
        let mut done: crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> = streams_.in_close(s);
        if matches!(done, crate::std_core_result::Result::Err(_, ..)) {
            let mut done_err2 = match done { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            crate::std_core_console::Str_println(console_, &format!("close failed: {}", crate::StreamError_kind_name(&crate::std_core_checked::detach::<crate::std_stream::StreamError>(done_err2))));
        };
    } else if matches!(raw, crate::std_core_result::Result::Err(_, ..)) {
        let mut raw_err = match raw { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        crate::std_core_console::Str_println(console_, &format!("raw read failed: {}", crate::FsError_kind_name(&crate::std_core_checked::detach::<crate::std_fs::FsError>(raw_err))));
    } else {
        panic!("salvo: unhandled union arm at main:180:5");
    };
    let mut split: crate::std_core_result::Result<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> = fs_.open_read_at(&crate::std_fs_path::path(&String::from("raw.bin")), 5i64);
    if matches!(split, crate::std_core_result::Result::Ok(_)) {
        let mut split_ok = match split { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        let mut s: crate::std_stream::InStream = split_ok;
        let mut broken: crate::std_core_result::Result<String, crate::std_core_checked::Checked<crate::std_stream::StreamError>> = streams_.read_all(&s);
        if matches!(broken, crate::std_core_result::Result::Ok(_)) {
            let mut broken_ok = match &broken { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
            crate::std_core_console::Str_println(console_, &format!("unexpected: {} decoded", broken_ok));
        } else if matches!(broken, crate::std_core_result::Result::Err(_, ..)) {
            let mut broken_err = match broken { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            crate::std_core_console::Str_println(console_, &format!("mid-character: {}", crate::StreamError_kind_name(&crate::std_core_checked::detach::<crate::std_stream::StreamError>(broken_err))));
        } else {
            panic!("salvo: unhandled union arm at main:221:13");
        };
        let mut done: crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> = streams_.in_close(s);
        if matches!(done, crate::std_core_result::Result::Ok(_)) {
            let mut done__4_ = match &done { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
            crate::std_core_console::Str_println(console_, &String::from("unexpected: the failure was not recorded"));
        } else if matches!(done, crate::std_core_result::Result::Err(_, ..)) {
            let mut done_err3 = match done { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            crate::std_core_console::Str_println(console_, &format!("and again at close: {}", crate::StreamError_kind_name(&crate::std_core_checked::detach::<crate::std_stream::StreamError>(done_err3))));
        } else {
            panic!("salvo: unhandled union arm at main:230:13");
        };
    } else if matches!(split, crate::std_core_result::Result::Err(_, ..)) {
        let mut split_err = match split { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        crate::std_core_console::Str_println(console_, &format!("split open failed: {}", crate::FsError_kind_name(&crate::std_core_checked::detach::<crate::std_fs::FsError>(split_err))));
    } else {
        panic!("salvo: unhandled union arm at main:217:5");
    };
    let mut held: crate::std_core_result::Result<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> = fs_.open_read(&crate::std_fs_path::path(&String::from("raw.bin")));
    if matches!(held, crate::std_core_result::Result::Ok(_)) {
        let mut held_ok = match held { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        let mut s: crate::std_stream::InStream = held_ok;
        let mut buf: crate::std_core_bytes::Bytes = crate::std_core_bytes::mut_bytes(crate::lent::SalvoArray(vec![]));
        let mut steps: i32 = 0i32;
        let mut moved: i32 = 0i32;
        let mut reading: bool = true;
        loop {
            if !(reading) {
                break;
            };
            crate::std_core_bytes::clear_platform_(&mut buf);
            let mut got: crate::std_core_result::Result<i32, crate::std_core_checked::Checked<crate::std_stream::StreamError>> = streams_.read_to_bytes(&s, &mut buf, 4i32);
            if matches!(got, crate::std_core_result::Result::Ok(_)) {
                let mut got_ok = match &got { crate::std_core_result::Result::Ok(__v_) => *__v_, _ => unreachable!() };
                let mut n: i32 = got_ok;
                if (n == 0i32) {
                    reading = false;
                } else {
                    steps = i32::wrapping_add(steps, 1i32);
                    moved = i32::wrapping_add(moved, n);
                };
            } else if matches!(got, crate::std_core_result::Result::Err(_, ..)) {
                let mut got_err = match got { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
                crate::std_core_console::Str_println(console_, &format!("fill failed: {}", crate::StreamError_kind_name(&crate::std_core_checked::detach::<crate::std_stream::StreamError>(got_err))));
                reading = false;
            } else {
                panic!("salvo: unhandled union arm at main:259:17");
            };
        }
        crate::std_core_console::Str_println(console_, &format!("filled {} bytes in {} reads, one buffer", moved, steps));
        let mut done: crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> = streams_.in_close(s);
        if matches!(done, crate::std_core_result::Result::Err(_, ..)) {
            let mut done_err4 = match done { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            crate::std_core_console::Str_println(console_, &format!("close failed: {}", crate::StreamError_kind_name(&crate::std_core_checked::detach::<crate::std_stream::StreamError>(done_err4))));
        };
    } else if matches!(held, crate::std_core_result::Result::Err(_, ..)) {
        let mut held_err = match held { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        crate::std_core_console::Str_println(console_, &format!("fill open failed: {}", crate::FsError_kind_name(&crate::std_core_checked::detach::<crate::std_fs::FsError>(held_err))));
    } else {
        panic!("salvo: unhandled union arm at main:249:5");
    };
    let mut lined: crate::std_core_result::Result<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> = fs_.open_read(&crate::std_fs_path::path(&String::from("notes.txt")));
    if matches!(lined, crate::std_core_result::Result::Ok(_)) {
        let mut lined_ok = match lined { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        let mut s: crate::std_stream::InStream = lined_ok;
        let mut line: String = crate::std_core_string::Str_Mut_new(crate::lent::SalvoArray(vec![]));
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
        crate::std_core_console::Str_println(console_, &format!("longest line: {} characters", longest));
        let mut done: crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> = streams_.in_close(s);
        if matches!(done, crate::std_core_result::Result::Err(_, ..)) {
            let mut done_err5 = match done { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            crate::std_core_console::Str_println(console_, &format!("close failed: {}", crate::StreamError_kind_name(&crate::std_core_checked::detach::<crate::std_stream::StreamError>(done_err5))));
        };
    } else if matches!(lined, crate::std_core_result::Result::Err(_, ..)) {
        let mut lined_err = match lined { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        crate::std_core_console::Str_println(console_, &format!("lines open failed: {}", crate::FsError_kind_name(&crate::std_core_checked::detach::<crate::std_fs::FsError>(lined_err))));
    } else {
        panic!("salvo: unhandled union arm at main:288:5");
    };
    let mut ch: crate::std_core_result::Result<crate::std_stream::Chunks, crate::std_core_checked::Checked<crate::std_fs::FsError>> = crate::std_fs::open_chunks(fs_, streams_, &crate::std_fs_path::path(&String::from("raw.bin")), 4i32);
    if matches!(ch, crate::std_core_result::Result::Ok(_)) {
        let mut ch_ok = match ch { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        let mut p: crate::std_stream::Chunks = ch_ok;
        let mut seen: i32 = 0i32;
        loop {
            let mut __step__6_: Option<crate::std_core_bytes::Bytes> = crate::std_stream::Chunks_next(streams_, &mut p);
            if __step__6_.is_some() {
                let mut __emitted__7_ = __step__6_.unwrap();
                let mut chunk: crate::std_core_bytes::Bytes = __emitted__7_;
                seen = i32::wrapping_add(seen, crate::std_core_bytes::size_platform_(&chunk));
            } else {
                break;
            };
        }
        crate::std_core_console::Str_println(console_, &format!("chunks saw {} bytes", seen));
        let mut done: crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> = crate::std_stream::Chunks_close(streams_, p);
        if matches!(done, crate::std_core_result::Result::Err(_, ..)) {
            let mut done_err6 = match done { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            crate::std_core_console::Str_println(console_, &format!("close failed: {}", crate::StreamError_kind_name(&crate::std_core_checked::detach::<crate::std_stream::StreamError>(done_err6))));
        };
    } else if matches!(ch, crate::std_core_result::Result::Err(_, ..)) {
        let mut ch_err = match ch { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        crate::std_core_console::Str_println(console_, &format!("chunks failed: {}", crate::FsError_kind_name(&crate::std_core_checked::detach::<crate::std_fs::FsError>(ch_err))));
    } else {
        panic!("salvo: unhandled union arm at main:319:5");
    };
    let mut copied: crate::std_core_result::Result<i64, crate::std_core_checked::Checked<crate::std_fs::FsError>> = crate::std_fs::copy_file(fs_, streams_, &crate::std_fs_path::path(&String::from("notes.txt")), &crate::std_fs_path::path(&String::from("notes-copy.txt")));
    if matches!(copied, crate::std_core_result::Result::Ok(_)) {
        let mut copied_ok = match &copied { crate::std_core_result::Result::Ok(__v_) => *__v_, _ => unreachable!() };
        crate::std_core_console::Str_println(console_, &format!("copied {} bytes", copied_ok));
    } else if matches!(copied, crate::std_core_result::Result::Err(_, ..)) {
        let mut copied_err = match copied { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        crate::std_core_console::Str_println(console_, &format!("copy failed: {}", crate::FsError_kind_name(&crate::std_core_checked::detach::<crate::std_fs::FsError>(copied_err))));
    } else {
        panic!("salvo: unhandled union arm at main:341:5");
    };
    let mut whole: crate::std_core_result::Result<crate::std_core_bytes::Bytes, crate::std_core_checked::Checked<crate::std_fs::FsError>> = crate::std_fs::read_to_bytes(fs_, streams_, &crate::std_fs_path::path(&String::from("raw.bin")));
    if matches!(whole, crate::std_core_result::Result::Ok(_)) {
        let mut whole_ok = match &whole { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::Str_println(console_, &format!("raw.bin is {} bytes: {}", crate::std_core_bytes::size_platform_(whole_ok), crate::std_core_bytes::to_hex_platform_(whole_ok)));
    } else if matches!(whole, crate::std_core_result::Result::Err(_, ..)) {
        let mut whole_err = match whole { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        crate::std_core_console::Str_println(console_, &format!("byte read failed: {}", crate::FsError_kind_name(&crate::std_core_checked::detach::<crate::std_fs::FsError>(whole_err))));
    } else {
        panic!("salvo: unhandled union arm at main:350:5");
    };
    let mut failures: Vec<crate::std_fs::FsError> = vec![];
    let mut missing: crate::std_core_result::Result<String, crate::std_core_checked::Checked<crate::std_fs::FsError>> = crate::std_fs::read_to_str(fs_, streams_, &crate::std_fs_path::path(&String::from("nope.txt")));
    if matches!(missing, crate::std_core_result::Result::Ok(_)) {
        let mut missing_ok = match &missing { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::Str_println(console_, &format!("unexpected: {}", missing_ok));
    } else if matches!(missing, crate::std_core_result::Result::Err(_, ..)) {
        let mut missing_err = match missing { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        crate::std_core_list::add_platform_::<crate::std_fs::FsError>(&mut failures, crate::std_core_checked::detach::<crate::std_fs::FsError>(missing_err));
    } else {
        panic!("salvo: unhandled union arm at main:364:5");
    };
    let mut not_a_dir: crate::std_core_result::Result<Vec<String>, crate::std_core_checked::Checked<crate::std_fs::FsError>> = fs_.list_dir(&crate::std_fs_path::path(&String::from("notes.txt")));
    if matches!(not_a_dir, crate::std_core_result::Result::Ok(_)) {
        let mut not_a_dir_ok = match &not_a_dir { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::Str_println(console_, &format!("unexpected: {}", crate::std_core_list::to_str(not_a_dir_ok, &mut |__a0_| format!("{}", __a0_))));
    } else if matches!(not_a_dir, crate::std_core_result::Result::Err(_, ..)) {
        let mut not_a_dir_err = match not_a_dir { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        crate::std_core_list::add_platform_::<crate::std_fs::FsError>(&mut failures, crate::std_core_checked::detach::<crate::std_fs::FsError>(not_a_dir_err));
    } else {
        panic!("salvo: unhandled union arm at main:373:5");
    };
    crate::std_core_console::Str_println(console_, &format!("failures: {}", crate::std_core_list::size_platform_::<crate::std_fs::FsError>(&failures)));
    for mut kind in failures.iter() {
        crate::std_core_console::Str_println(console_, &format!("  {}", crate::FsError_kind_name(&(kind).clone())));
    }
    for mut name in crate::std_core_list::List_new::<String>(String::from("notes.txt"), crate::lent::SalvoArray(vec![String::from("notes-copy.txt"), String::from("raw.bin")])).into_iter() {
        let mut gone: crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_fs::FsError>> = fs_.delete(&crate::std_fs_path::path(&name));
        if matches!(gone, crate::std_core_result::Result::Err(_, ..)) {
            let mut gone_err = match gone { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            crate::std_core_console::Str_println(console_, &format!("delete failed: {}", crate::FsError_kind_name(&crate::std_core_checked::detach::<crate::std_fs::FsError>(gone_err))));
        };
    }
    crate::std_core_console::Str_println(console_, &String::from("cleaned up"));
}

pub fn sandbox_edges(fs_: &crate::std_fs::Fs, console_: &crate::std_core_console::Console, streams_: &crate::std_stream::Streams) {
    let mut inside: crate::std_core_result::Result<i64, crate::std_core_checked::Checked<crate::std_fs::FsError>> = crate::std_fs::write_str(fs_, streams_, &crate::std_fs_path::path(&String::from("sub/../probe.txt")), &String::from("inside\n"));
    if matches!(inside, crate::std_core_result::Result::Ok(_)) {
        let mut inside_ok = match &inside { crate::std_core_result::Result::Ok(__v_) => *__v_, _ => unreachable!() };
        crate::std_core_console::Str_println(console_, &format!("through `..`: wrote {} bytes", inside_ok));
    } else if matches!(inside, crate::std_core_result::Result::Err(_, ..)) {
        let mut inside_err = match inside { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        crate::std_core_console::Str_println(console_, &format!("through `..`: {}", crate::FsError_kind_name(&crate::std_core_checked::detach::<crate::std_fs::FsError>(inside_err))));
    } else {
        panic!("salvo: unhandled union arm at main:402:5");
    };
    let mut up: crate::std_core_result::Result<String, crate::std_core_checked::Checked<crate::std_fs::FsError>> = crate::std_fs::read_to_str(fs_, streams_, &crate::std_fs_path::path(&String::from("../secret.txt")));
    if matches!(up, crate::std_core_result::Result::Ok(_)) {
        let mut up__1_ = match &up { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::Str_println(console_, &String::from("unexpected: read outside the sandbox"));
    } else if matches!(up, crate::std_core_result::Result::Err(_, ..)) {
        let mut up_err = match up { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        crate::std_core_console::Str_println(console_, &format!("climbing out: {}", crate::FsError_kind_name(&crate::std_core_checked::detach::<crate::std_fs::FsError>(up_err))));
    } else {
        panic!("salvo: unhandled union arm at main:411:5");
    };
    let mut absolute: crate::std_core_result::Result<String, crate::std_core_checked::Checked<crate::std_fs::FsError>> = crate::std_fs::read_to_str(fs_, streams_, &crate::std_fs_path::path(&String::from("/etc/hosts")));
    if matches!(absolute, crate::std_core_result::Result::Ok(_)) {
        let mut absolute__2_ = match &absolute { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::Str_println(console_, &String::from("unexpected: an absolute path resolved"));
    } else if matches!(absolute, crate::std_core_result::Result::Err(_, ..)) {
        let mut absolute_err = match absolute { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        crate::std_core_console::Str_println(console_, &format!("absolute path: {}", crate::FsError_kind_name(&crate::std_core_checked::detach::<crate::std_fs::FsError>(absolute_err))));
    } else {
        panic!("salvo: unhandled union arm at main:420:5");
    };
    let mut probe: crate::std_fs_path::Path = crate::std_fs_path::path(&String::from("probe.txt"));
    crate::std_core_console::Str_println(console_, &format!("probe still there: {}", fs_.exists(&probe)));
    let mut gone: crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_fs::FsError>> = fs_.delete(&probe);
    if matches!(gone, crate::std_core_result::Result::Err(_, ..)) {
        let mut gone_err2 = match gone { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        crate::std_core_console::Str_println(console_, &format!("delete failed: {}", crate::FsError_kind_name(&crate::std_core_checked::detach::<crate::std_fs::FsError>(gone_err2))));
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
    if matches!(made, crate::std_core_result::Result::Err(_, ..)) {
        let mut made_err = match made { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        crate::std_core_console::Str_println(&__handle__2_, &format!("cannot create the working directory: {}", crate::FsError_kind_name(&crate::std_core_checked::detach::<crate::std_fs::FsError>(made_err))));
        return;
    };
    crate::std_core_console::Str_println(&__handle__2_, &String::from("-- the real filesystem, scoped to one directory --"));
    {
        let mut __use__11_: crate::std_fs_restricted::RestrictedFs = crate::std_fs_restricted::RestrictedFs::new((root).clone(), __handle__10_.clone(), __handle__6_.clone());
        let __handle__12_ = crate::std_fs::Fs::shared(__use__11_);
        crate::workflow(&__handle__12_, &__handle__2_, &__handle__6_);
        crate::sandbox_edges(&__handle__12_, &__handle__2_, &__handle__6_);
    };
    let mut gone: crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_fs::FsError>> = __handle__10_.delete(&root);
    if matches!(gone, crate::std_core_result::Result::Err(_, ..)) {
        let mut gone_err3 = match gone { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        crate::std_core_console::Str_println(&__handle__2_, &format!("cleanup failed: {}", crate::FsError_kind_name(&crate::std_core_checked::detach::<crate::std_fs::FsError>(gone_err3))));
    };
    crate::std_core_console::Str_println(&__handle__2_, &String::from("-- the same code, with no disk at all --"));
    {
        let __use__13_ = std::sync::Arc::new(std::sync::Mutex::new(crate::std_fs_mem::MemFs::new()));
        let __handle__14_ = crate::std_fs::Fs::share_locked(__use__13_.clone());
        let __handle__15_ = crate::std_stream::Streams::share_locked(__use__13_.clone());
        crate::workflow(&__handle__14_, &__handle__2_, &__handle__15_);
    };
}
