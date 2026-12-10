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
#[path = "std/core/iterator.rs"]
pub mod std_core_iterator;
#[path = "std/core/list.rs"]
pub mod std_core_list;
#[path = "std/core/nonempty.rs"]
pub mod std_core_nonempty;
#[path = "std/core/string.rs"]
pub mod std_core_string;
#[path = "platform/std/core/console.rs"]
pub mod platform_std_core_console;
#[path = "platform/std/core/list.rs"]
pub mod platform_std_core_list;
#[path = "platform/std/core/string.rs"]
pub mod platform_std_core_string;

use crate::std_core_list::List__T_TArray_;
use crate::std_core_list::add_platform_;
use crate::std_core_list::get_platform_;
use crate::std_core_console::println__Str_;
use crate::std_core_list::size_platform_;


pub fn NonEmpty__List_qualifies_<T: crate::lent::Own>(list: &Vec<T>) -> bool {
    return (crate::std_core_list::size_platform_::<T>(list) > 0i32);
}

pub fn head(list: &Vec<i32>) -> i32 {
    let mut first: Option<i32> = crate::std_core_list::get_platform_::<_, crate::seq::Stored>(list, 0i32);
    return if first.is_some() {
        let mut first__1_ = first.unwrap();
        first__1_
    } else {
        panic!("salvo: unreachable at main:30:21")
    };
}

pub fn celsius(mut degrees: i32) -> i32 {
    return degrees;
}

pub fn describe__Int_(mut temp: i32) -> String {
    return format!("{} (no unit)", temp);
}

pub fn describe__CelsiusInt_(mut temp: i32) -> String {
    return format!("{}°C", temp);
}

pub fn sum(list: &Vec<i32>) -> i32 {
    let mut total: i32 = 0i32;
    for mut n in list.iter().copied() {
        total = i32::wrapping_add(total, n);
    }
    return total;
}

pub fn compact(list: &mut Vec<i32>) {
}

#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    pub path: String,
    pub touches: i32,
}
crate::lent::lent_by_clone!([] Request);

impl crate::wire::__Wire_ for Request {
    fn __name_() -> String {
        "Request§main".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.path, out);
        crate::wire::__Wire_::__enc_(&self.touches, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            path: crate::wire::__Wire_::__dec_(r)?,
            touches: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn authenticate(mut request: crate::Request) -> crate::Request {
    return request;
}

pub fn freshen(mut request: crate::Request) -> crate::Request {
    return request;
}

pub fn touch(request: &mut crate::Request) {
    request.touches = i32::wrapping_add(request.touches, 1i32);
}

pub fn handle__Request_(request: &crate::Request) -> String {
    return format!("plain {}", request.path);
}

pub fn handle__AuthenticatedRequest_(request: &crate::Request) -> String {
    return format!("authenticated {}", request.path);
}

pub fn handle__FreshRequest_(request: &crate::Request) -> String {
    return format!("fresh {}", request.path);
}

pub fn main() {
    let mut __use__1_: crate::std_core_console::__Platform_StdConsole_ = crate::std_core_console::__Platform_StdConsole_::new();
    let __handle__2_ = crate::std_core_console::Console::shared(__use__1_);
    let mut xs: Vec<i32> = vec![];
    crate::std_core_list::add_platform_::<i32>(&mut xs, 3i32);
    crate::std_core_console::println__Str_(&__handle__2_, &format!("1. head after add: {}", crate::head(&xs)));
    let mut maybe_empty: Vec<i32> = crate::std_core_list::List__T_TArray_::<i32>(7i32, crate::lent::SalvoArray(vec![8i32]));
    if crate::NonEmpty__List_qualifies_::<i32>(&maybe_empty) {
        crate::std_core_console::println__Str_(&__handle__2_, &format!("2. checked at run time, head is {}", crate::head(&maybe_empty)));
    };
    let mut plain: i32 = 21i32;
    let mut warm: i32 = crate::celsius(21i32);
    crate::std_core_console::println__Str_(&__handle__2_, &format!("2. {} vs {}", crate::describe__Int_(plain), crate::describe__CelsiusInt_(warm)));
    crate::std_core_console::println__Str_(&__handle__2_, &format!("2. dropped: {}", crate::describe__Int_(warm)));
    crate::std_core_console::println__Str_(&__handle__2_, &format!("3. sum {}, head still {}", crate::sum(&xs), crate::head(&xs)));
    crate::compact(&mut xs);
    crate::std_core_list::add_platform_::<i32>(&mut xs, 9i32);
    crate::std_core_console::println__Str_(&__handle__2_, &format!("3. after compact and add, head is {}", crate::head(&xs)));
    let mut session: crate::Request = crate::authenticate(crate::Request { path: String::from("/orders"), touches: 0i32 });
    let mut fresh: crate::Request = crate::freshen(crate::Request { path: String::from("/health"), touches: 0i32 });
    crate::std_core_console::println__Str_(&__handle__2_, &format!("4. before: {} / {}", crate::handle__AuthenticatedRequest_(&session), crate::handle__FreshRequest_(&fresh)));
    crate::touch(&mut session);
    crate::touch(&mut fresh);
    crate::std_core_console::println__Str_(&__handle__2_, &format!("4. after:  {} / {}", crate::handle__AuthenticatedRequest_(&session), crate::handle__Request_(&fresh)));
}
