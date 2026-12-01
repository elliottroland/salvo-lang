#![allow(non_snake_case, non_camel_case_types, unused_mut, unused_parens, unused_imports, dead_code, unreachable_code, unused_variables, path_statements, unused_must_use, suspicious_double_ref_op, non_upper_case_globals, unused_braces, unused_assignments)]
#[path = "unions/mod.rs"]
pub mod unions;
#[path = "lent.rs"]
pub mod lent;
#[path = "seq.rs"]
pub mod seq;
#[path = "index.rs"]
pub mod index;
#[path = "scheduler.rs"]
pub mod scheduler;
#[path = "hosttime.rs"]
pub mod hosttime;
#[path = "wire.rs"]
pub mod wire;
#[path = "aws.rs"]
pub mod aws;
#[path = "aws/sqs.rs"]
pub mod aws_sqs;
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
#[path = "std/core/other.rs"]
pub mod std_core_other;
#[path = "std/core/result.rs"]
pub mod std_core_result;
#[path = "std/core/set.rs"]
pub mod std_core_set;
#[path = "std/core/string.rs"]
pub mod std_core_string;
#[path = "std/runtime.rs"]
pub mod std_runtime;
#[path = "std/runtime/routing.rs"]
pub mod std_runtime_routing;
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
#[path = "platform/std/runtime/routing.rs"]
pub mod platform_std_runtime_routing;
#[path = "platform/std/runtime.rs"]
pub mod platform_std_runtime;

use crate::aws::AwsError;
use crate::std_core_checked::Checked;
use crate::std_core_console::Console;
use crate::aws_sqs::CreateQueueInput;
use crate::aws_sqs::CreateQueueOutput;
use crate::aws_sqs::DeleteMessageInput;
use crate::aws_sqs::DeleteQueueInput;
use crate::aws_sqs::GetQueueUrlInput;
use crate::aws_sqs::GetQueueUrlOutput;
use crate::std_core_list::List;
use crate::std_core_map::Map;
use crate::aws_sqs::Message;
use crate::std_core_map::Mut_Map_platform_;
use crate::aws_sqs::ReceiveMessageInput;
use crate::aws_sqs::ReceiveMessageOutput;
use crate::aws_sqs::SendMessageInput;
use crate::aws_sqs::SendMessageOutput;
use crate::aws_sqs::Sqs;
use crate::aws_sqs::SqsError;
use crate::std_core_list::add_platform_;
use crate::std_core_checked::checked;
use crate::std_core_map::contains_key_platform_;
use crate::std_core_checked::detach;
use crate::std_core_result::err;
use crate::std_core_map::get_platform_;
use crate::std_core_result::ok;
use crate::std_core_console::println__Str_;
use crate::std_core_map::put_platform_;
use crate::std_core_map::remove_platform_;
use crate::std_core_list::size_platform_;
use crate::std_core_list::to_str;


pub fn describe(mut e: crate::unions::Union2<&crate::aws_sqs::SqsError, &crate::aws::AwsError>) -> String {
    if matches!(e, crate::unions::Union2::U2(_)) {
        let mut e__1_ = match e { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        return format!("{}: {}", e__1_.code, e__1_.message);
    };
    let mut e__2_ = match e { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
    if (match &e__2_.code { __v_ => __v_ == &"QueueDoesNotExist", #[allow(unreachable_patterns)] _ => false }) {
        return String::from("no such queue");
    };
    let mut e__3_ = match e { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
    return format!("the service refused: {}", e__3_.code);
}

pub fn round_trip(sqs_: &crate::aws_sqs::Sqs, console_: &crate::std_core_console::Console, name: &str) {
    let mut created: crate::unions::Union2<crate::aws_sqs::CreateQueueOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_sqs::SqsError, crate::aws::AwsError>>> = {
        let (mut r, __wid_) = crate::scheduler::salvo_waiter();
        crate::scheduler::salvo_waiter_decoder(__wid_, (|__b_: &[u8]| crate::wire::salvo_decode::<crate::unions::Union2<crate::aws_sqs::CreateQueueOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_sqs::SqsError, crate::aws::AwsError>>>>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg)));
        sqs_.create_queue(crate::aws_sqs::CreateQueueInput { queue_name: (name).to_string(), attributes: None, tags: None }, r);
        *crate::scheduler::salvo_wait(__wid_).downcast::<crate::unions::Union2<crate::aws_sqs::CreateQueueOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_sqs::SqsError, crate::aws::AwsError>>>>().expect("the awaited answer")
    };
    if matches!(created, crate::unions::Union2::U2(_)) {
        let mut created__1_ = match created { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &format!("create_queue: {}", crate::describe((&(crate::std_core_checked::detach::<crate::unions::Union2<crate::aws_sqs::SqsError, crate::aws::AwsError>>(created__1_))).as_ref())));
        return;
    };
    let mut created__2_ = match &created { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
    let mut url: String = if created__2_.queue_url.is_some() {
        let mut __narrowed__3_ = created__2_.queue_url.as_ref().unwrap();
        __narrowed__3_.to_string()
    } else {
        String::from("?")
    };
    crate::std_core_console::println__Str_(console_, &format!("created {}", url));
    let mut sent: crate::unions::Union2<crate::aws_sqs::SendMessageOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_sqs::SqsError, crate::aws::AwsError>>> = {
        let (mut r, __wid_) = crate::scheduler::salvo_waiter();
        crate::scheduler::salvo_waiter_decoder(__wid_, (|__b_: &[u8]| crate::wire::salvo_decode::<crate::unions::Union2<crate::aws_sqs::SendMessageOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_sqs::SqsError, crate::aws::AwsError>>>>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg)));
        sqs_.send_message(crate::aws_sqs::SendMessageInput { queue_url: (url).to_string(), message_body: String::from("hello from Salvo"), delay_seconds: None, message_attributes: None, message_system_attributes: None, message_deduplication_id: None, message_group_id: None }, r);
        *crate::scheduler::salvo_wait(__wid_).downcast::<crate::unions::Union2<crate::aws_sqs::SendMessageOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_sqs::SqsError, crate::aws::AwsError>>>>().expect("the awaited answer")
    };
    if matches!(sent, crate::unions::Union2::U1(_)) {
        let mut sent__4_ = match &sent { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &format!("sent {}", if sent__4_.message_id.is_some() {
            let mut __narrowed__5_ = sent__4_.message_id.as_ref().unwrap();
            __narrowed__5_.to_string()
        } else {
            String::from("?")
        }));
    } else if matches!(sent, crate::unions::Union2::U2(_)) {
        let mut sent__6_ = match sent { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &format!("send_message: {}", crate::describe((&(crate::std_core_checked::detach::<crate::unions::Union2<crate::aws_sqs::SqsError, crate::aws::AwsError>>(sent__6_))).as_ref())));
    } else {
        panic!("salvo: unhandled union arm at main:47:5");
    };
    let mut got: crate::unions::Union2<crate::aws_sqs::ReceiveMessageOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_sqs::SqsError, crate::aws::AwsError>>> = {
        let (mut r, __wid_) = crate::scheduler::salvo_waiter();
        crate::scheduler::salvo_waiter_decoder(__wid_, (|_| None));
        sqs_.receive_message(crate::aws_sqs::ReceiveMessageInput { queue_url: (url).to_string(), attribute_names: None, message_system_attribute_names: None, message_attribute_names: None, max_number_of_messages: Some(10i32), visibility_timeout: None, wait_time_seconds: None, receive_request_attempt_id: None }, r);
        *crate::scheduler::salvo_wait(__wid_).downcast::<crate::unions::Union2<crate::aws_sqs::ReceiveMessageOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_sqs::SqsError, crate::aws::AwsError>>>>().expect("the awaited answer")
    };
    if matches!(got, crate::unions::Union2::U1(_)) {
        let mut got__7_ = match &got { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
        let mut messages: Vec<crate::aws_sqs::Message> = if got__7_.messages.is_some() {
            let mut __narrowed__8_ = got__7_.messages.as_ref().unwrap();
            __narrowed__8_.clone()
        } else {
            crate::std_core_list::List::<crate::aws_sqs::Message>()
        };
        crate::std_core_console::println__Str_(console_, &format!("received {} message(s)", crate::std_core_list::size_platform_::<crate::aws_sqs::Message>(&messages)));
        for mut m in messages.iter() {
            crate::std_core_console::println__Str_(console_, &format!("  {}", if m.body.is_some() {
                let mut __narrowed__9_ = m.body.as_ref().unwrap();
                __narrowed__9_.to_string()
            } else {
                String::from("")
            }));
        }
    } else if matches!(got, crate::unions::Union2::U2(_)) {
        let mut got__10_ = match got { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &format!("receive_message: {}", crate::describe((&(crate::std_core_checked::detach::<crate::unions::Union2<crate::aws_sqs::SqsError, crate::aws::AwsError>>(got__10_))).as_ref())));
    } else {
        panic!("salvo: unhandled union arm at main:59:5");
    };
    let mut gone: crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_sqs::SqsError, crate::aws::AwsError>>> = {
        let (mut r, __wid_) = crate::scheduler::salvo_waiter();
        crate::scheduler::salvo_waiter_decoder(__wid_, (|__b_: &[u8]| crate::wire::salvo_decode::<crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_sqs::SqsError, crate::aws::AwsError>>>>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg)));
        sqs_.delete_queue(crate::aws_sqs::DeleteQueueInput { queue_url: (url).to_string() }, r);
        *crate::scheduler::salvo_wait(__wid_).downcast::<crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_sqs::SqsError, crate::aws::AwsError>>>>().expect("the awaited answer")
    };
    if matches!(gone, crate::unions::Union2::U1(_)) {
        let mut gone__11_ = match &gone { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &String::from("deleted"));
    } else if matches!(gone, crate::unions::Union2::U2(_)) {
        let mut gone__12_ = match gone { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &format!("delete_queue: {}", crate::describe((&(crate::std_core_checked::detach::<crate::unions::Union2<crate::aws_sqs::SqsError, crate::aws::AwsError>>(gone__12_))).as_ref())));
    } else {
        panic!("salvo: unhandled union arm at main:75:5");
    };
}

pub fn no_queue(mut url: String) -> crate::aws_sqs::SqsError {
    return crate::aws_sqs::SqsError { code: String::from("QueueDoesNotExist"), message: format!("no queue at {}", url), status: 400i32, request_id: None };
}

pub struct MemSqs {
    queues: crate::std_core_map::Map<String, Vec<String>>,
}
crate::lent::lent_by_ref!([] MemSqs);

impl MemSqs {
    pub fn new() -> Self {
        Self {
            queues: crate::std_core_map::Mut_Map_platform_::<String, Vec<String>>(vec![], &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..]))
        }
    }
}

impl crate::aws_sqs::__Stateful_Sqs_ for MemSqs {
    fn create_queue(&mut self, input: crate::aws_sqs::CreateQueueInput, reply: crate::scheduler::SalvoReply) {
        let mut url: String = format!("mem://{}", input.queue_name);
        if !(crate::std_core_map::contains_key_platform_::<String, Vec<String>>(&self.queues, &url, &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..]))) {
            crate::std_core_map::put_platform_::<String, Vec<String>>(&mut self.queues, (url).to_string(), crate::std_core_list::List::<String>(), &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..]));
        };
        crate::scheduler::salvo_reply_wire::<crate::unions::Union2<crate::aws_sqs::CreateQueueOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_sqs::SqsError, crate::aws::AwsError>>>>(reply, crate::unions::Union2::U1(crate::std_core_result::ok::<crate::aws_sqs::CreateQueueOutput>(crate::aws_sqs::CreateQueueOutput { queue_url: Some(url) })));
    }
    fn get_queue_url(&mut self, input: crate::aws_sqs::GetQueueUrlInput, reply: crate::scheduler::SalvoReply) {
        let mut url: String = format!("mem://{}", input.queue_name);
        if !(crate::std_core_map::contains_key_platform_::<String, Vec<String>>(&self.queues, &url, &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..]))) {
            crate::scheduler::salvo_reply_wire::<crate::unions::Union2<crate::aws_sqs::GetQueueUrlOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_sqs::SqsError, crate::aws::AwsError>>>>(reply, crate::unions::Union2::U2(crate::std_core_result::err::<crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_sqs::SqsError, crate::aws::AwsError>>>(crate::std_core_checked::checked::<crate::unions::Union2<crate::aws_sqs::SqsError, crate::aws::AwsError>>(crate::unions::Union2::U1(crate::no_queue(url))))));
            return;
        };
        crate::scheduler::salvo_reply_wire::<crate::unions::Union2<crate::aws_sqs::GetQueueUrlOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_sqs::SqsError, crate::aws::AwsError>>>>(reply, crate::unions::Union2::U1(crate::std_core_result::ok::<crate::aws_sqs::GetQueueUrlOutput>(crate::aws_sqs::GetQueueUrlOutput { queue_url: Some(url) })));
    }
    fn send_message(&mut self, input: crate::aws_sqs::SendMessageInput, reply: crate::scheduler::SalvoReply) {
        let mut held: Option<&Vec<String>> = { match crate::std_core_map::get_platform_(&self.queues, &input.queue_url, &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..])) { Some(__l1__) => Some(&self.queues[__l1__]), None => None } };
        if held.is_none() {
            crate::scheduler::salvo_reply_wire::<crate::unions::Union2<crate::aws_sqs::SendMessageOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_sqs::SqsError, crate::aws::AwsError>>>>(reply, crate::unions::Union2::U2(crate::std_core_result::err::<crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_sqs::SqsError, crate::aws::AwsError>>>(crate::std_core_checked::checked::<crate::unions::Union2<crate::aws_sqs::SqsError, crate::aws::AwsError>>(crate::unions::Union2::U1(crate::no_queue((input.queue_url).to_string()))))));
            return;
        };
        let mut grown: Vec<String> = vec![];
        let mut held__1_ = held.unwrap();
        for mut b in held__1_.iter() {
            crate::std_core_list::add_platform_::<String>(&mut grown, (b).to_string());
        }
        let mut id: String = format!("m{}", i32::wrapping_add(crate::std_core_list::size_platform_::<String>(&grown), 1i32));
        crate::std_core_list::add_platform_::<String>(&mut grown, (input.message_body).to_string());
        let mut stored: Vec<String> = grown.clone();
        crate::std_core_map::put_platform_::<String, Vec<String>>(&mut self.queues, (input.queue_url).to_string(), stored, &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..]));
        crate::scheduler::salvo_reply_wire::<crate::unions::Union2<crate::aws_sqs::SendMessageOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_sqs::SqsError, crate::aws::AwsError>>>>(reply, crate::unions::Union2::U1(crate::std_core_result::ok::<crate::aws_sqs::SendMessageOutput>(crate::aws_sqs::SendMessageOutput { md5_of_message_body: None, md5_of_message_attributes: None, md5_of_message_system_attributes: None, message_id: Some(id), sequence_number: None })));
    }
    fn receive_message(&mut self, input: crate::aws_sqs::ReceiveMessageInput, reply: crate::scheduler::SalvoReply) {
        let mut held: Option<&Vec<String>> = { match crate::std_core_map::get_platform_(&self.queues, &input.queue_url, &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..])) { Some(__l1__) => Some(&self.queues[__l1__]), None => None } };
        if held.is_none() {
            (reply).send(std::boxed::Box::<crate::unions::Union2<crate::aws_sqs::ReceiveMessageOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_sqs::SqsError, crate::aws::AwsError>>>>::new(crate::unions::Union2::U2(crate::std_core_result::err::<crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_sqs::SqsError, crate::aws::AwsError>>>(crate::std_core_checked::checked::<crate::unions::Union2<crate::aws_sqs::SqsError, crate::aws::AwsError>>(crate::unions::Union2::U1(crate::no_queue((input.queue_url).to_string())))))));
            return;
        };
        let mut out: Vec<crate::aws_sqs::Message> = vec![];
        let mut i: i32 = 0i32;
        let mut held__1_ = held.unwrap();
        for mut b in held__1_.iter() {
            i = i32::wrapping_add(i, 1i32);
            crate::std_core_list::add_platform_::<crate::aws_sqs::Message>(&mut out, crate::aws_sqs::Message { message_id: Some(format!("m{}", i)), receipt_handle: Some(format!("m{}", i)), md5_of_body: None, body: Some((b).to_string()), attributes: None, md5_of_message_attributes: None, message_attributes: None });
        }
        let mut messages: Vec<crate::aws_sqs::Message> = out.clone();
        (reply).send(std::boxed::Box::<crate::unions::Union2<crate::aws_sqs::ReceiveMessageOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_sqs::SqsError, crate::aws::AwsError>>>>::new(crate::unions::Union2::U1(crate::std_core_result::ok::<crate::aws_sqs::ReceiveMessageOutput>(crate::aws_sqs::ReceiveMessageOutput { messages: Some(messages) }))));
    }
    fn delete_message(&mut self, input: crate::aws_sqs::DeleteMessageInput, reply: crate::scheduler::SalvoReply) {
        crate::scheduler::salvo_reply_wire::<crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_sqs::SqsError, crate::aws::AwsError>>>>(reply, crate::unions::Union2::U1(crate::std_core_result::ok::<()>(())));
    }
    fn delete_queue(&mut self, input: crate::aws_sqs::DeleteQueueInput, reply: crate::scheduler::SalvoReply) {
        if !(crate::std_core_map::contains_key_platform_::<String, Vec<String>>(&self.queues, &input.queue_url, &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..]))) {
            crate::scheduler::salvo_reply_wire::<crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_sqs::SqsError, crate::aws::AwsError>>>>(reply, crate::unions::Union2::U2(crate::std_core_result::err::<crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_sqs::SqsError, crate::aws::AwsError>>>(crate::std_core_checked::checked::<crate::unions::Union2<crate::aws_sqs::SqsError, crate::aws::AwsError>>(crate::unions::Union2::U1(crate::no_queue((input.queue_url).to_string()))))));
            return;
        };
        crate::std_core_map::remove_platform_::<String, Vec<String>>(&mut self.queues, &input.queue_url, &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..]));
        crate::scheduler::salvo_reply_wire::<crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_sqs::SqsError, crate::aws::AwsError>>>>(reply, crate::unions::Union2::U1(crate::std_core_result::ok::<()>(())));
    }
}

pub fn main() {
    crate::scheduler::salvo_set_protocols(vec![("Faults".to_string(), crate::std_core_actor::__PROTO_Faults_.to_string())]);
    let mut __use__1_: crate::std_core_console::__Platform_StdConsole_ = crate::std_core_console::__Platform_StdConsole_::new();
    let __handle__2_ = crate::std_core_console::Console::shared(__use__1_);
    crate::std_core_console::println__Str_(&__handle__2_, &String::from("-- FakeSqs --"));
    {
        let __use__3_ = std::sync::Arc::new(std::sync::Mutex::new(crate::aws_sqs::FakeSqs::new()));
        let __handle__4_ = crate::aws_sqs::Sqs::share_locked(__use__3_.clone());
        let __handle__5_ = crate::aws_sqs::SqsCalls::share_locked(__use__3_.clone());
        crate::round_trip(&__handle__4_, &__handle__2_, &String::from("orders"));
        crate::std_core_console::println__Str_(&__handle__2_, &format!("calls: {}", crate::std_core_list::to_str(&__handle__5_.calls(), &mut |__a0_| format!("{}", __a0_))));
    };
    crate::std_core_console::println__Str_(&__handle__2_, &String::from("-- MemSqs --"));
    {
        let mut __use__6_: crate::MemSqs = crate::MemSqs::new();
        let __handle__7_ = crate::aws_sqs::Sqs::locked(__use__6_);
        crate::round_trip(&__handle__7_, &__handle__2_, &String::from("orders"));
        let mut missing: crate::unions::Union2<crate::aws_sqs::GetQueueUrlOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_sqs::SqsError, crate::aws::AwsError>>> = {
            let (mut r, __wid_) = crate::scheduler::salvo_waiter();
            crate::scheduler::salvo_waiter_decoder(__wid_, (|__b_: &[u8]| crate::wire::salvo_decode::<crate::unions::Union2<crate::aws_sqs::GetQueueUrlOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_sqs::SqsError, crate::aws::AwsError>>>>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg)));
            __handle__7_.get_queue_url(crate::aws_sqs::GetQueueUrlInput { queue_name: String::from("nowhere"), queue_owner_aws_account_id: None }, r);
            *crate::scheduler::salvo_wait(__wid_).downcast::<crate::unions::Union2<crate::aws_sqs::GetQueueUrlOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_sqs::SqsError, crate::aws::AwsError>>>>().expect("the awaited answer")
        };
        if matches!(missing, crate::unions::Union2::U1(_)) {
            let mut missing__8_ = match &missing { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
            crate::std_core_console::println__Str_(&__handle__2_, &format!("unexpected: {}", if missing__8_.queue_url.is_some() {
                let mut __narrowed__9_ = missing__8_.queue_url.as_ref().unwrap();
                __narrowed__9_.to_string()
            } else {
                String::from("?")
            }));
        } else if matches!(missing, crate::unions::Union2::U2(_)) {
            let mut missing__10_ = match missing { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
            crate::std_core_console::println__Str_(&__handle__2_, &format!("get_queue_url: {}", crate::describe((&(crate::std_core_checked::detach::<crate::unions::Union2<crate::aws_sqs::SqsError, crate::aws::AwsError>>(missing__10_))).as_ref())));
        } else {
            panic!("salvo: unhandled union arm at main:192:9");
        };
    };
}
