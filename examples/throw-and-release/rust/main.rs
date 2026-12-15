#![allow(non_snake_case, non_camel_case_types, unused_mut, unused_parens, unused_imports, dead_code, unreachable_code, unused_variables, path_statements, unused_must_use, suspicious_double_ref_op, non_upper_case_globals, unused_braces, unused_assignments)]
#[path = "lent.rs"]
pub mod lent;
#[path = "strings.rs"]
pub mod strings;
#[path = "seq.rs"]
pub mod seq;
#[path = "index.rs"]
pub mod index;
#[path = "hosttime.rs"]
pub mod hosttime;
#[path = "wire.rs"]
pub mod wire;
#[path = "std/core/basic.rs"]
pub mod std_core_basic;
#[path = "std/core/checked.rs"]
pub mod std_core_checked;
#[path = "std/core/compare.rs"]
pub mod std_core_compare;
#[path = "std/core/console.rs"]
pub mod std_core_console;
#[path = "std/core/index.rs"]
pub mod std_core_index;
#[path = "std/core/list.rs"]
pub mod std_core_list;
#[path = "std/core/nonempty.rs"]
pub mod std_core_nonempty;
#[path = "std/core/result.rs"]
pub mod std_core_result;
#[path = "std/core/string.rs"]
pub mod std_core_string;
#[path = "std/throw.rs"]
pub mod std_throw;
#[path = "platform/std/core/console.rs"]
pub mod platform_std_core_console;
#[path = "platform/std/core/list.rs"]
pub mod platform_std_core_list;
#[path = "platform/std/core/string.rs"]
pub mod platform_std_core_string;

use crate::std_core_console::Console;
use crate::std_core_string::parse_int_platform_;
use crate::std_core_console::println__Str_;
use crate::std_core_string::size_platform_;


#[derive(Clone, Debug, PartialEq)]
pub struct FileHandle {
    pub name: String,
}
crate::lent::lent_by_ref!([] FileHandle);

impl crate::wire::__Wire_ for FileHandle {
    fn __name_() -> String {
        "FileHandle§main".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.name, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            name: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn open_file(console_: &crate::std_core_console::Console, mut name: String) -> crate::FileHandle {
    crate::std_core_console::println__Str_(console_, &format!("1. open {}", name));
    return crate::FileHandle { name: name };
}

pub fn close(console_: &crate::std_core_console::Console, mut handle: crate::FileHandle) {
    crate::std_core_console::println__Str_(console_, &format!("1. close {}", handle.name));
}

pub fn read_size(console_: &crate::std_core_console::Console, mut name: String, mut want: i32) -> i32 {
    let mut there_is: i32 = crate::std_core_string::size_platform_(&name);
    let mut handle: crate::FileHandle = crate::open_file(console_, name);
    if (want > there_is) {
        crate::std_core_console::println__Str_(console_, &String::from("1. asked for more than there is"));
        crate::close(console_, handle);
        return there_is;
    };
    crate::close(console_, handle);
    return want;
}

pub fn parse_port(text: &str) -> std::ops::ControlFlow<String, i32> {
    let mut n: Option<i32> = crate::std_core_string::parse_int_platform_(text);
    if n.is_none() {
        return std::ops::ControlFlow::Break(format!("not a number: {}", text));
    };
    let mut n__1_ = n.unwrap();
    if (n__1_ < 1i32) {
        return std::ops::ControlFlow::Break(String::from("port must be positive"));
    };
    let mut n__2_ = n.unwrap();
    return std::ops::ControlFlow::Continue(n__2_);
}

pub fn port_of(config: &str) -> std::ops::ControlFlow<String, i32> {
    let mut port: i32 = (match crate::parse_port(config) { std::ops::ControlFlow::Continue(__v_) => __v_, std::ops::ControlFlow::Break(__m_) => return std::ops::ControlFlow::Break(__m_) });
    return std::ops::ControlFlow::Continue(i32::wrapping_mul(port, 1i32));
}

pub fn port_from_file(console_: &crate::std_core_console::Console, mut name: String, text: &str) -> std::ops::ControlFlow<String, i32> {
    let mut handle: crate::FileHandle = crate::open_file(console_, name);
    let mut from: String = (handle.name).to_string();
    crate::close(console_, handle);
    crate::std_core_console::println__Str_(console_, &format!("2. reading a port out of {}", from));
    return std::ops::ControlFlow::Continue((match crate::parse_port(text) { std::ops::ControlFlow::Continue(__v_) => __v_, std::ops::ControlFlow::Break(__m_) => return std::ops::ControlFlow::Break(__m_) }));
}

pub fn strict_port(text: &str) -> std::ops::ControlFlow<crate::StrOrInt, i32> {
    if (crate::std_core_string::size_platform_(text) == 0i32) {
        return std::ops::ControlFlow::Break(crate::StrOrInt::Str(String::from("empty")));
    };
    let mut n: Option<i32> = crate::std_core_string::parse_int_platform_(text);
    if n.is_none() {
        return std::ops::ControlFlow::Break(crate::StrOrInt::Int(crate::std_core_string::size_platform_(text)));
    };
    let mut n__1_ = n.unwrap();
    return std::ops::ControlFlow::Continue(n__1_);
}

pub fn report(console_: &crate::std_core_console::Console, label: &str, config: &str) {
    let mut outcome: crate::std_core_result::Result<i32, String> = ('try1_: {
        crate::std_core_result::Result::Ok((match crate::port_of(config) { std::ops::ControlFlow::Continue(__v_) => __v_, std::ops::ControlFlow::Break(__m_) => break 'try1_ crate::std_core_result::Result::Err(__m_) }))
    });
    if matches!(outcome, crate::std_core_result::Result::Ok(_)) {
        let mut outcome__1_ = match &outcome { crate::std_core_result::Result::Ok(__v_) => *__v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &format!("3. {}: port {}", label, outcome__1_));
    } else if matches!(outcome, crate::std_core_result::Result::Err(_)) {
        let mut outcome__2_ = match &outcome { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &format!("3. {}: rejected — {}", label, outcome__2_));
    } else {
        panic!("salvo: unhandled union arm at main:115:5");
    };
}

pub fn main() {
    let mut __use__1_: crate::std_core_console::__Platform_StdConsole_ = crate::std_core_console::__Platform_StdConsole_::new();
    let __handle__2_ = crate::std_core_console::Console::shared(__use__1_);
    let mut small: i32 = crate::read_size(&__handle__2_, String::from("notes.txt"), 3i32);
    crate::std_core_console::println__Str_(&__handle__2_, &format!("1. read {}", small));
    let mut clamped: i32 = crate::read_size(&__handle__2_, String::from("notes.txt"), 99i32);
    crate::std_core_console::println__Str_(&__handle__2_, &format!("1. read {}", clamped));
    crate::report(&__handle__2_, &String::from("good"), &String::from("8080"));
    crate::report(&__handle__2_, &String::from("bad"), &String::from("http"));
    let mut guarded: crate::std_core_result::Result<i32, String> = ('try1_: {
        crate::std_core_result::Result::Ok((match crate::port_from_file(&__handle__2_, String::from("ports.txt"), &String::from("-1")) { std::ops::ControlFlow::Continue(__v_) => __v_, std::ops::ControlFlow::Break(__m_) => break 'try1_ crate::std_core_result::Result::Err(__m_) }))
    });
    if matches!(guarded, crate::std_core_result::Result::Ok(_)) {
        let mut guarded__3_ = match &guarded { crate::std_core_result::Result::Ok(__v_) => *__v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(&__handle__2_, &format!("3. guarded: {}", guarded__3_));
    } else if matches!(guarded, crate::std_core_result::Result::Err(_)) {
        let mut guarded__4_ = match &guarded { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(&__handle__2_, &format!("3. guarded: rejected — {}", guarded__4_));
    } else {
        panic!("salvo: unhandled union arm at main:142:5");
    };
    let mut mixed: crate::std_core_result::Result<i32, crate::StrOrInt> = ('try2_: {
        crate::std_core_result::Result::Ok((match crate::strict_port(&String::from("")) { std::ops::ControlFlow::Continue(__v_) => __v_, std::ops::ControlFlow::Break(__m_) => break 'try2_ crate::std_core_result::Result::Err(__m_) }))
    });
    if matches!(mixed, crate::std_core_result::Result::Ok(_)) {
        let mut mixed__5_ = match &mixed { crate::std_core_result::Result::Ok(__v_) => *__v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(&__handle__2_, &format!("3. mixed: {}", mixed__5_));
    } else if matches!(mixed, crate::std_core_result::Result::Err(_)) {
        let mut mixed__6_ = match &mixed { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
        let mut why = mixed__6_;
        if matches!(why, crate::StrOrInt::Str(_)) {
            let mut why__7_ = match &why { crate::StrOrInt::Str(__v_) => __v_, _ => unreachable!() };
            crate::std_core_console::println__Str_(&__handle__2_, &format!("3. mixed: message {}", why__7_));
        } else if matches!(why, crate::StrOrInt::Int(_)) {
            let mut why__8_ = match &why { crate::StrOrInt::Int(__v_) => *__v_, _ => unreachable!() };
            crate::std_core_console::println__Str_(&__handle__2_, &format!("3. mixed: length {}", why__8_));
        } else {
            panic!("salvo: unhandled union arm at main:162:13");
        };
    } else {
        panic!("salvo: unhandled union arm at main:156:5");
    };
    let mut outer: crate::std_core_result::Result<i32, String> = ('try3_: {
        let mut inner: crate::std_core_result::Result<i32, String> = ('try4_: {
            crate::std_core_result::Result::Ok((match crate::parse_port(&String::from("nope")) { std::ops::ControlFlow::Continue(__v_) => __v_, std::ops::ControlFlow::Break(__m_) => break 'try4_ crate::std_core_result::Result::Err(__m_) }))
        });
        crate::std_core_result::Result::Ok(if matches!(inner, crate::std_core_result::Result::Ok(_)) {
            let mut inner__9_ = match &inner { crate::std_core_result::Result::Ok(__v_) => *__v_, _ => unreachable!() };
            let mut got: i32 = inner__9_;
            got
        } else if matches!(inner, crate::std_core_result::Result::Err(_)) {
            let mut inner__10_ = match &inner { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
            crate::std_core_console::println__Str_(&__handle__2_, &format!("3. inner caught: {}", inner__10_));
            (match crate::parse_port(&String::from("also nope")) { std::ops::ControlFlow::Continue(__v_) => __v_, std::ops::ControlFlow::Break(__m_) => break 'try3_ crate::std_core_result::Result::Err(__m_) })
        } else {
            panic!("salvo: unhandled union arm at main:179:9");
        })
    });
    if matches!(outer, crate::std_core_result::Result::Ok(_)) {
        let mut outer__11_ = match &outer { crate::std_core_result::Result::Ok(__v_) => *__v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(&__handle__2_, &format!("3. outer: {}", outer__11_));
    } else if matches!(outer, crate::std_core_result::Result::Err(_)) {
        let mut outer__12_ = match &outer { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(&__handle__2_, &format!("3. outer caught: {}", outer__12_));
    } else {
        panic!("salvo: unhandled union arm at main:190:5");
    };
}

#[derive(Clone, Debug, PartialEq)]
pub enum StrOrInt {
    Str(String),
    Int(i32),
}
crate::lent::lent_by_clone!([] StrOrInt);

impl crate::wire::__Wire_ for StrOrInt {
    fn __arm_(&self) -> Option<String> {
        Some(match self {
            StrOrInt::Str(_) => "Str",
            StrOrInt::Int(_) => "Int",
        }.to_string())
    }
    fn __name_() -> String {
        "StrOrInt§main".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            StrOrInt::Str(v) => {
                crate::wire::__enc_name_("Str", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            StrOrInt::Int(v) => {
                crate::wire::__enc_name_("Int", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "Str" => Some(StrOrInt::Str(crate::wire::__Wire_::__dec_(r)?)),
            "Int" => Some(StrOrInt::Int(crate::wire::__Wire_::__dec_(r)?)),
            _ => None,
        }
    }
}
