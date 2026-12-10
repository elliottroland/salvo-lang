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
#[path = "std/core/deque.rs"]
pub mod std_core_deque;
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
#[path = "platform/std/core/deque.rs"]
pub mod platform_std_core_deque;
#[path = "platform/std/core/list.rs"]
pub mod platform_std_core_list;
#[path = "platform/std/core/string.rs"]
pub mod platform_std_core_string;

use crate::std_core_console::Console;
use crate::std_core_deque::add_last_platform_;
use crate::std_core_deque::drain;
use crate::std_core_deque::mut_deque_of;
use crate::std_core_console::println__Str_;
use crate::std_core_deque::remove_first_platform_;
use crate::std_core_deque::size_platform_;


#[derive(Clone, Debug, PartialEq)]
pub struct Ticket {
    pub id: i32,
    pub seat: String,
}
crate::lent::lent_by_ref!([] Ticket);

impl crate::wire::__Wire_ for Ticket {
    fn __name_() -> String {
        "Ticket§main".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.id, out);
        crate::wire::__Wire_::__enc_(&self.seat, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            id: crate::wire::__Wire_::__dec_(r)?,
            seat: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn issue(console_: &crate::std_core_console::Console, mut id: i32, mut seat: String) -> crate::Ticket {
    crate::std_core_console::println__Str_(console_, &format!("1. issued #{} for {}", id, seat));
    return crate::Ticket { id: id, seat: seat };
}

pub fn redeem(console_: &crate::std_core_console::Console, mut ticket: crate::Ticket) {
    crate::std_core_console::println__Str_(console_, &format!("1. redeemed #{}", ticket.id));
}

pub fn one_use(console_: &crate::std_core_console::Console) {
    let mut ticket: crate::Ticket = crate::issue(console_, 1i32, String::from("12A"));
    crate::redeem(console_, ticket);
    crate::std_core_console::println__Str_(console_, &String::from("2. gone after one use"));
}

pub fn describe(console_: &crate::std_core_console::Console, ticket: &crate::Ticket) {
    crate::std_core_console::println__Str_(console_, &format!("3. still holding #{} ({})", ticket.id, ticket.seat));
}

pub fn borrow_then_use(console_: &crate::std_core_console::Console) {
    let mut ticket: crate::Ticket = crate::issue(console_, 2i32, String::from("3C"));
    crate::describe(console_, &ticket);
    crate::describe(console_, &ticket);
    crate::redeem(console_, ticket);
}

pub fn read_a_field(console_: &crate::std_core_console::Console) {
    let mut ticket: crate::Ticket = crate::issue(console_, 3i32, String::from("1A"));
    let mut seat = &ticket.seat;
    crate::std_core_console::println__Str_(console_, &format!("4. read {}, and #{} is still owed", seat, ticket.id));
    crate::redeem(console_, ticket);
}

pub fn hand_over<T: crate::lent::Lent>(console_: &crate::std_core_console::Console, mut value: T, to: impl FnOnce(&crate::std_core_console::Console, T)) {
    to(console_, value);
}

pub fn generic_handoff(console_: &crate::std_core_console::Console) {
    let mut ticket: crate::Ticket = crate::issue(console_, 4i32, String::from("9B"));
    crate::hand_over(console_, ticket, move |mut __leff0_: &crate::std_core_console::Console, mut t: crate::Ticket| {
        crate::redeem(__leff0_, t)
    });
}

pub fn scrap(mut ticket: crate::Ticket) {
}

pub fn a_queue_of_tickets(console_: &crate::std_core_console::Console) {
    let mut queue: std::collections::VecDeque<crate::Ticket> = crate::std_core_deque::mut_deque_of::<crate::Ticket>();
    crate::std_core_deque::add_last_platform_::<crate::Ticket>(&mut queue, crate::issue(console_, 5i32, String::from("2B")));
    crate::std_core_deque::add_last_platform_::<crate::Ticket>(&mut queue, crate::issue(console_, 6i32, String::from("2C")));
    crate::std_core_console::println__Str_(console_, &format!("6. queued {}", crate::std_core_deque::size_platform_::<crate::Ticket>(&queue)));
    let mut first: Option<crate::Ticket> = crate::std_core_deque::remove_first_platform_::<crate::Ticket>(&mut queue);
    if first.is_some() {
        let mut first__1_ = first.unwrap();
        crate::redeem(console_, first__1_);
    } else if first.is_none() {
    } else {
        panic!("salvo: unhandled union arm at main:133:5");
    };
    loop {
        let mut __subject__2_: Option<crate::Ticket> = crate::std_core_deque::remove_first_platform_::<crate::Ticket>(&mut queue);
        if !(__subject__2_.is_some()) {
            break;
        };
        let mut next = __subject__2_.unwrap();
        crate::redeem(console_, next);
    }
    crate::std_core_deque::drain::<crate::Ticket, ()>(&(), queue, &mut |mut __fx0_, mut __a0_| {
        crate::scrap(__a0_)
    });
    crate::std_core_console::println__Str_(console_, &String::from("6. queue drained"));
}

pub fn main() {
    let mut __use__1_: crate::std_core_console::__Platform_StdConsole_ = crate::std_core_console::__Platform_StdConsole_::new();
    let __handle__2_ = crate::std_core_console::Console::shared(__use__1_);
    crate::one_use(&__handle__2_);
    crate::borrow_then_use(&__handle__2_);
    crate::read_a_field(&__handle__2_);
    crate::generic_handoff(&__handle__2_);
    crate::a_queue_of_tickets(&__handle__2_);
}
