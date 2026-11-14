#![allow(non_snake_case, non_camel_case_types, unused_mut, unused_parens, unused_imports, dead_code, unreachable_code, unused_variables, path_statements, unused_must_use, suspicious_double_ref_op, non_upper_case_globals, unused_braces, unused_assignments)]
#[path = "unions/mod.rs"]
pub mod unions;
#[path = "scheduler.rs"]
pub mod scheduler;
#[path = "hosttime.rs"]
pub mod hosttime;
#[path = "wire.rs"]
pub mod wire;
#[path = "aws.rs"]
pub mod aws;
#[path = "aws/ddb.rs"]
pub mod aws_ddb;
#[path = "std/core/actor.rs"]
pub mod std_core_actor;
#[path = "std/core/basic.rs"]
pub mod std_core_basic;
#[path = "std/core/buffer.rs"]
pub mod std_core_buffer;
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
#[path = "std/core/range.rs"]
pub mod std_core_range;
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
#[path = "std/runtime/timers.rs"]
pub mod std_runtime_timers;
#[path = "std/time.rs"]
pub mod std_time;
#[path = "platform/std/core/buffer.rs"]
pub mod platform_std_core_buffer;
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
#[path = "platform/std/time.rs"]
pub mod platform_std_time;

use crate::aws_ddb::AttributeDefinition;
use crate::aws_ddb::AttributeValueB;
use crate::aws_ddb::AttributeValueBool;
use crate::aws_ddb::AttributeValueBs;
use crate::aws_ddb::AttributeValueL;
use crate::aws_ddb::AttributeValueM;
use crate::aws_ddb::AttributeValueN;
use crate::aws_ddb::AttributeValueNs;
use crate::aws_ddb::AttributeValueNull;
use crate::aws_ddb::AttributeValueS;
use crate::aws_ddb::AttributeValueSs;
use crate::aws::AwsError;
use crate::std_core_bytes::Bytes;
use crate::std_core_checked::Checked;
use crate::std_core_console::Console;
use crate::aws_ddb::CreateTableInput;
use crate::aws_ddb::CreateTableOutput;
use crate::aws_ddb::Ddb;
use crate::aws_ddb::DdbError;
use crate::aws_ddb::DeleteItemInput;
use crate::aws_ddb::DeleteItemOutput;
use crate::aws_ddb::DeleteTableInput;
use crate::aws_ddb::DeleteTableOutput;
use crate::std_core_iterator::Finished;
use crate::aws_ddb::GetItemInput;
use crate::aws_ddb::GetItemOutput;
use crate::aws_ddb::KeySchemaElement;
use crate::std_core_list::List__T_TArray_;
use crate::std_core_map::Map;
use crate::std_core_map::MapEntriesIter;
use crate::std_core_map::MapEntry;
use crate::std_core_map::MapKeyIter;
use crate::std_core_map::Map_platform_;
use crate::std_core_map::Mut_Map_platform_;
use crate::std_core_set::Mut_Set_platform_;
use crate::aws_ddb::PutItemInput;
use crate::aws_ddb::PutItemOutput;
use crate::aws_ddb::QueryInput;
use crate::aws_ddb::QueryOutput;
use crate::std_core_set::Set;
use crate::std_core_checked::checked;
use crate::std_core_map::contains_key_platform_;
use crate::std_core_set::contains_platform_;
use crate::std_core_checked::detach;
use crate::std_core_result::err;
use crate::std_core_map::get_platform_;
use crate::std_core_map::iter;
use crate::std_core_string::join_platform_;
use crate::std_core_map::keys;
use crate::std_core_map::next__MapEntriesIter_;
use crate::std_core_map::next__MapKeyIter_;
use crate::std_core_result::ok;
use crate::std_core_console::println__Str_;
use crate::std_core_map::put_platform_;
use crate::std_core_list::sort;
use crate::std_core_list::to_str;


pub fn show(mut v: crate::unions::Union10<&crate::aws_ddb::AttributeValueS, &crate::aws_ddb::AttributeValueN, &crate::aws_ddb::AttributeValueB, &crate::aws_ddb::AttributeValueSs, &crate::aws_ddb::AttributeValueNs, &crate::aws_ddb::AttributeValueBs, &crate::aws_ddb::AttributeValueM, &crate::aws_ddb::AttributeValueL, &crate::aws_ddb::AttributeValueBool, &crate::aws_ddb::AttributeValueNull>) -> String {
    return if matches!(v, crate::unions::Union10::U1(_)) {
        let mut v__1_ = match v { crate::unions::Union10::U1(__v_) => __v_, _ => unreachable!() };
        return format!("\"{}\"", v__1_.value);
    } else if matches!(v, crate::unions::Union10::U2(_)) {
        let mut v__2_ = match v { crate::unions::Union10::U2(__v_) => __v_, _ => unreachable!() };
        return v__2_.value.clone();
    } else if matches!(v, crate::unions::Union10::U9(_)) {
        let mut v__3_ = match v { crate::unions::Union10::U9(__v_) => __v_, _ => unreachable!() };
        return format!("{}", v__3_.value);
    } else if matches!(v, crate::unions::Union10::U10(_)) {
        let mut v__4_ = match v { crate::unions::Union10::U10(__v_) => __v_, _ => unreachable!() };
        return String::from("null");
    } else if matches!(v, crate::unions::Union10::U4(_)) {
        let mut v__5_ = match v { crate::unions::Union10::U4(__v_) => __v_, _ => unreachable!() };
        return format!("{{{}}}", crate::std_core_string::join_platform_(&v__5_.value, &String::from(", ")));
    } else if matches!(v, crate::unions::Union10::U5(_)) {
        let mut v__6_ = match v { crate::unions::Union10::U5(__v_) => __v_, _ => unreachable!() };
        return format!("{{{}}}", crate::std_core_string::join_platform_(&v__6_.value, &String::from(", ")));
    } else if matches!(v, crate::unions::Union10::U3(_)) {
        let mut v__7_ = match v { crate::unions::Union10::U3(__v_) => __v_, _ => unreachable!() };
        return format!("<{} bytes>", crate::std_core_bytes::size_platform_(&v__7_.value));
    } else if matches!(v, crate::unions::Union10::U6(_)) {
        let mut v__8_ = match v { crate::unions::Union10::U6(__v_) => __v_, _ => unreachable!() };
        return format!("<{} blobs>", crate::std_core_list::size_platform_::<crate::std_core_bytes::Bytes>(&v__8_.value));
    } else if matches!(v, crate::unions::Union10::U8(_)) {
        let mut v__9_ = match v { crate::unions::Union10::U8(__v_) => __v_, _ => unreachable!() };
        return format!("[{} items]", crate::std_core_list::size_platform_::<crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>(&v__9_.value));
    } else if matches!(v, crate::unions::Union10::U7(_)) {
        let mut v__10_ = match v { crate::unions::Union10::U7(__v_) => __v_, _ => unreachable!() };
        return format!("{{{} attrs}}", crate::std_core_map::size_platform_::<String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>(&v__10_.value));
    } else {
        panic!("salvo: unhandled union arm at main:22:5");
    };
}

pub fn show_item(item: &crate::std_core_map::Map<String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>) -> String {
    let mut names: Vec<String> = vec![];
    let mut __pass__1_: crate::std_core_map::MapKeyIter<String> = crate::std_core_map::keys::<String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>(item);
    loop {
        let mut __step__2_: crate::unions::Union2<String, crate::std_core_iterator::Finished> = crate::std_core_map::next__MapKeyIter_(&mut __pass__1_);
        if matches!(__step__2_, crate::unions::Union2::U1(_)) {
            let mut __emitted__3_ = match __step__2_ { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
            let mut k: String = __emitted__3_;
            crate::std_core_list::add_platform_::<String>(&mut names, (k).clone());
        } else {
            break;
        };
    }
    let mut ks: Vec<String> = names.clone();
    let mut parts: Vec<String> = vec![];
    for mut k in crate::std_core_list::sort::<String>(&ks, &mut |__a0_: &String, __a1_: &String| (Ord::cmp(&__a0_[..], &__a1_[..]) as i32)).into_iter() {
        let mut v: Option<&crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>> = crate::std_core_map::get_platform_::<String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>(item, &k, &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..]));
        if v.is_none() {
            continue;
        };
        let mut v__4_ = v.unwrap();
        crate::std_core_list::add_platform_::<String>(&mut parts, format!("{}={}", k, crate::show((&((v__4_).clone())).as_ref())));
    }
    let mut joined: Vec<String> = parts.clone();
    return format!("{{{}}}", crate::std_core_string::join_platform_(&joined, &String::from(", ")));
}

pub fn rebuild(item: &crate::std_core_map::Map<String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>) -> crate::std_core_map::Map<String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>> {
    let mut out: crate::std_core_map::Map<String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>> = crate::std_core_map::Mut_Map_platform_::<String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>(vec![], &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..]));
    let mut __pass__1_: crate::std_core_map::MapEntriesIter<'_, String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>> = crate::std_core_map::iter(item);
    loop {
        let mut __step__2_: crate::unions::Union2<crate::std_core_map::MapEntry<'_, String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>, crate::std_core_iterator::Finished> = crate::std_core_map::next__MapEntriesIter_(&mut __pass__1_);
        if matches!(__step__2_, crate::unions::Union2::U1(_)) {
            let mut __emitted__3_ = match __step__2_ { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
            let mut __elem__4_: crate::std_core_map::MapEntry<'_, String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>> = __emitted__3_;
            let mut key: &String = __elem__4_.key;
            let mut value: &crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull> = __elem__4_.value;
            crate::std_core_map::put_platform_::<String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>(&mut out, (key).clone(), (value).clone(), &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..]));
        } else {
            break;
        };
    }
    let mut result: crate::std_core_map::Map<String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>> = out.clone();
    return result;
}

pub fn s(mut value: String) -> crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull> {
    return crate::unions::Union10::U1(crate::aws_ddb::AttributeValueS { value: value });
}

pub fn n(mut value: String) -> crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull> {
    return crate::unions::Union10::U2(crate::aws_ddb::AttributeValueN { value: value });
}

pub fn boolean(mut value: bool) -> crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull> {
    return crate::unions::Union10::U9(crate::aws_ddb::AttributeValueBool { value: value });
}

pub fn no_table(mut name: String) -> crate::aws_ddb::DdbError {
    return crate::aws_ddb::DdbError { code: String::from("ResourceNotFoundException"), message: format!("no table named {}", name), status: 400i32, request_id: None, item: None, throttling_reasons: None };
}

pub fn round_trip(ddb_: &crate::aws_ddb::Ddb, console_: &crate::std_core_console::Console, table: &String) {
    let mut made: crate::unions::Union2<crate::aws_ddb::CreateTableOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>> = {
        let (mut r, __wid_) = crate::scheduler::salvo_waiter();
        crate::scheduler::salvo_waiter_decoder(__wid_, (|_| None));
        ddb_.create_table(crate::aws_ddb::CreateTableInput { attribute_definitions: Some(crate::std_core_list::List__T_TArray_::<crate::aws_ddb::AttributeDefinition>(crate::aws_ddb::AttributeDefinition { attribute_name: String::from("id"), attribute_type: String::from("S") }, vec![])), table_name: (table).clone(), key_schema: Some(crate::std_core_list::List__T_TArray_::<crate::aws_ddb::KeySchemaElement>(crate::aws_ddb::KeySchemaElement { attribute_name: String::from("id"), key_type: String::from("HASH") }, vec![])), local_secondary_indexes: None, global_secondary_indexes: None, billing_mode: None, provisioned_throughput: None, stream_specification: None, sse_specification: None, tags: None, table_class: None, deletion_protection_enabled: None, warm_throughput: None, resource_policy: None, on_demand_throughput: None, global_table_source_arn: None, global_table_settings_replication_mode: None, vector_indexes: None }, r);
        *crate::scheduler::salvo_wait(__wid_).downcast::<crate::unions::Union2<crate::aws_ddb::CreateTableOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>>>().expect("the awaited answer")
    };
    if matches!(made, crate::unions::Union2::U1(_)) {
        let mut made__1_ = match &made { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &format!("created table {}", table));
    } else if matches!(made, crate::unions::Union2::U2(_)) {
        let mut made__2_ = match made { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &format!("create_table: {}", crate::describe((&(crate::std_core_checked::detach::<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>(made__2_))).as_ref())));
    } else {
        panic!("salvo: unhandled union arm at main:123:5");
    };
    let mut item: crate::std_core_map::Map<String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>> = crate::std_core_map::Map_platform_::<String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>(vec![(String::from("id"), crate::s(String::from("user-42"))), (String::from("name"), crate::s(String::from("Ada"))), (String::from("age"), crate::n(String::from("37"))), (String::from("active"), crate::boolean(true))], &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..]));
    crate::std_core_console::println__Str_(console_, &format!("put {}", crate::show_item(&item)));
    let mut put: crate::unions::Union2<crate::aws_ddb::PutItemOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>> = {
        let (mut r, __wid_) = crate::scheduler::salvo_waiter();
        crate::scheduler::salvo_waiter_decoder(__wid_, (|_| None));
        ddb_.put_item(crate::aws_ddb::PutItemInput { table_name: (table).clone(), item: item, expected: None, return_values: None, return_consumed_capacity: None, return_item_collection_metrics: None, conditional_operator: None, condition_expression: None, expression_attribute_names: None, expression_attribute_values: None, return_values_on_condition_check_failure: None }, r);
        *crate::scheduler::salvo_wait(__wid_).downcast::<crate::unions::Union2<crate::aws_ddb::PutItemOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>>>().expect("the awaited answer")
    };
    if matches!(put, crate::unions::Union2::U1(_)) {
        let mut put__3_ = match &put { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
    } else if matches!(put, crate::unions::Union2::U2(_)) {
        let mut put__4_ = match put { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &format!("put_item: {}", crate::describe((&(crate::std_core_checked::detach::<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>(put__4_))).as_ref())));
    } else {
        panic!("salvo: unhandled union arm at main:144:5");
    };
    let mut got: crate::unions::Union2<crate::aws_ddb::GetItemOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>> = {
        let (mut r, __wid_) = crate::scheduler::salvo_waiter();
        crate::scheduler::salvo_waiter_decoder(__wid_, (|_| None));
        ddb_.get_item(crate::aws_ddb::GetItemInput { table_name: (table).clone(), key: crate::std_core_map::Map_platform_::<String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>(vec![(String::from("id"), crate::s(String::from("user-42")))], &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..])), attributes_to_get: None, consistent_read: None, return_consumed_capacity: None, projection_expression: None, expression_attribute_names: None }, r);
        *crate::scheduler::salvo_wait(__wid_).downcast::<crate::unions::Union2<crate::aws_ddb::GetItemOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>>>().expect("the awaited answer")
    };
    if matches!(got, crate::unions::Union2::U1(_)) {
        let mut got__5_ = match &got { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
        let mut found = &got__5_.item;
        if found.is_none() {
            crate::std_core_console::println__Str_(console_, &String::from("got nothing"));
        } else {
            let mut found__6_ = found.as_ref().unwrap();
            crate::std_core_console::println__Str_(console_, &format!("got {}", crate::show_item(found__6_)));
        };
    } else if matches!(got, crate::unions::Union2::U2(_)) {
        let mut got__7_ = match got { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &format!("get_item: {}", crate::describe((&(crate::std_core_checked::detach::<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>(got__7_))).as_ref())));
    } else {
        panic!("salvo: unhandled union arm at main:155:5");
    };
    let mut gone: crate::unions::Union2<crate::aws_ddb::DeleteItemOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>> = {
        let (mut r, __wid_) = crate::scheduler::salvo_waiter();
        crate::scheduler::salvo_waiter_decoder(__wid_, (|_| None));
        ddb_.delete_item(crate::aws_ddb::DeleteItemInput { table_name: (table).clone(), key: crate::std_core_map::Map_platform_::<String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>(vec![(String::from("id"), crate::s(String::from("user-42")))], &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..])), expected: None, conditional_operator: None, return_values: None, return_consumed_capacity: None, return_item_collection_metrics: None, condition_expression: None, expression_attribute_names: None, expression_attribute_values: None, return_values_on_condition_check_failure: None }, r);
        *crate::scheduler::salvo_wait(__wid_).downcast::<crate::unions::Union2<crate::aws_ddb::DeleteItemOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>>>().expect("the awaited answer")
    };
    if matches!(gone, crate::unions::Union2::U1(_)) {
        let mut gone__8_ = match &gone { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &String::from("deleted user-42"));
    } else if matches!(gone, crate::unions::Union2::U2(_)) {
        let mut gone__9_ = match gone { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &format!("delete_item: {}", crate::describe((&(crate::std_core_checked::detach::<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>(gone__9_))).as_ref())));
    } else {
        panic!("salvo: unhandled union arm at main:173:5");
    };
}

pub fn describe(mut e: crate::unions::Union2<&crate::aws_ddb::DdbError, &crate::aws::AwsError>) -> String {
    if matches!(e, crate::unions::Union2::U2(_)) {
        let mut e__1_ = match e { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        return format!("{}: {}", e__1_.code, e__1_.message);
    };
    let mut e__2_ = match e { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
    if (match &e__2_.code { __v_ => __v_ == &"ResourceNotFoundException", #[allow(unreachable_patterns)] _ => false }) {
        return String::from("no such table");
    };
    let mut e__3_ = match e { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
    return format!("the service refused: {}", e__3_.code);
}

pub struct MemDdb {
    rows: crate::std_core_map::Map<String, crate::std_core_map::Map<String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>>,
    tables: crate::std_core_set::Set<String>,
}

impl MemDdb {
    pub fn new() -> Self {
        Self {
            rows: crate::std_core_map::Mut_Map_platform_::<String, crate::std_core_map::Map<String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>>(vec![], &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..])),
            tables: crate::std_core_set::Mut_Set_platform_::<String>(vec![], &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..]))
        }
    }
}

impl crate::aws_ddb::__Stateful_Ddb_ for MemDdb {
    fn get_item(&mut self, input: crate::aws_ddb::GetItemInput, reply: crate::scheduler::SalvoReply) {
        if !(crate::std_core_set::contains_platform_::<String>(&self.tables, &input.table_name, &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..]))) {
            (reply).send(std::boxed::Box::<crate::unions::Union2<crate::aws_ddb::GetItemOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>>>::new(crate::unions::Union2::U2(crate::std_core_result::err::<crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>>(crate::std_core_checked::checked::<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>(crate::unions::Union2::U1(crate::no_table((input.table_name).clone())))))));
            return;
        };
        let mut row_key: String = format!("{}\t{}", input.table_name, crate::key_text(&input.key, String::from("id")));
        let mut row: Option<&crate::std_core_map::Map<String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>> = crate::std_core_map::get_platform_::<String, crate::std_core_map::Map<String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>>(&self.rows, &row_key, &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..]));
        if row.is_none() {
            (reply).send(std::boxed::Box::<crate::unions::Union2<crate::aws_ddb::GetItemOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>>>::new(crate::unions::Union2::U1(crate::std_core_result::ok::<crate::aws_ddb::GetItemOutput>(crate::aws_ddb::GetItemOutput { item: None, consumed_capacity: None }))));
            return;
        };
        let mut row__1_ = row.unwrap();
        (reply).send(std::boxed::Box::<crate::unions::Union2<crate::aws_ddb::GetItemOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>>>::new(crate::unions::Union2::U1(crate::std_core_result::ok::<crate::aws_ddb::GetItemOutput>(crate::aws_ddb::GetItemOutput { item: Some(crate::rebuild(row__1_)), consumed_capacity: None }))));
    }
    fn put_item(&mut self, input: crate::aws_ddb::PutItemInput, reply: crate::scheduler::SalvoReply) {
        if !(crate::std_core_set::contains_platform_::<String>(&self.tables, &input.table_name, &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..]))) {
            (reply).send(std::boxed::Box::<crate::unions::Union2<crate::aws_ddb::PutItemOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>>>::new(crate::unions::Union2::U2(crate::std_core_result::err::<crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>>(crate::std_core_checked::checked::<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>(crate::unions::Union2::U1(crate::no_table((input.table_name).clone())))))));
            return;
        };
        let mut row_key: String = format!("{}\t{}", input.table_name, crate::key_text(&input.item, String::from("id")));
        crate::std_core_map::put_platform_::<String, crate::std_core_map::Map<String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>>(&mut self.rows, row_key, crate::rebuild(&input.item), &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..]));
        (reply).send(std::boxed::Box::<crate::unions::Union2<crate::aws_ddb::PutItemOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>>>::new(crate::unions::Union2::U1(crate::std_core_result::ok::<crate::aws_ddb::PutItemOutput>(crate::aws_ddb::PutItemOutput { attributes: None, consumed_capacity: None, item_collection_metrics: None }))));
    }
    fn delete_item(&mut self, input: crate::aws_ddb::DeleteItemInput, reply: crate::scheduler::SalvoReply) {
        if !(crate::std_core_set::contains_platform_::<String>(&self.tables, &input.table_name, &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..]))) {
            (reply).send(std::boxed::Box::<crate::unions::Union2<crate::aws_ddb::DeleteItemOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>>>::new(crate::unions::Union2::U2(crate::std_core_result::err::<crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>>(crate::std_core_checked::checked::<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>(crate::unions::Union2::U1(crate::no_table((input.table_name).clone())))))));
            return;
        };
        let mut row_key: String = format!("{}\t{}", input.table_name, crate::key_text(&input.key, String::from("id")));
        if crate::std_core_map::contains_key_platform_::<String, crate::std_core_map::Map<String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>>(&self.rows, &row_key, &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..])) {
            crate::std_core_map::remove_platform_::<String, crate::std_core_map::Map<String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>>(&mut self.rows, &row_key, &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..]));
        };
        (reply).send(std::boxed::Box::<crate::unions::Union2<crate::aws_ddb::DeleteItemOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>>>::new(crate::unions::Union2::U1(crate::std_core_result::ok::<crate::aws_ddb::DeleteItemOutput>(crate::aws_ddb::DeleteItemOutput { attributes: None, consumed_capacity: None, item_collection_metrics: None }))));
    }
    fn query(&mut self, input: crate::aws_ddb::QueryInput, reply: crate::scheduler::SalvoReply) {
        (reply).send(std::boxed::Box::<crate::unions::Union2<crate::aws_ddb::QueryOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>>>::new(crate::unions::Union2::U1(crate::std_core_result::ok::<crate::aws_ddb::QueryOutput>(crate::aws_ddb::QueryOutput { items: None, count: 0i32, scanned_count: 0i32, last_evaluated_key: None, consumed_capacity: None }))));
    }
    fn create_table(&mut self, input: crate::aws_ddb::CreateTableInput, reply: crate::scheduler::SalvoReply) {
        crate::std_core_set::add_platform_::<String>(&mut self.tables, (input.table_name).clone(), &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..]));
        (reply).send(std::boxed::Box::<crate::unions::Union2<crate::aws_ddb::CreateTableOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>>>::new(crate::unions::Union2::U1(crate::std_core_result::ok::<crate::aws_ddb::CreateTableOutput>(crate::aws_ddb::CreateTableOutput { table_description: None }))));
    }
    fn delete_table(&mut self, input: crate::aws_ddb::DeleteTableInput, reply: crate::scheduler::SalvoReply) {
        if !(crate::std_core_set::contains_platform_::<String>(&self.tables, &input.table_name, &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..]))) {
            (reply).send(std::boxed::Box::<crate::unions::Union2<crate::aws_ddb::DeleteTableOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>>>::new(crate::unions::Union2::U2(crate::std_core_result::err::<crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>>(crate::std_core_checked::checked::<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>(crate::unions::Union2::U1(crate::no_table((input.table_name).clone())))))));
            return;
        };
        crate::std_core_set::remove_platform_::<String>(&mut self.tables, &input.table_name, &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..]));
        (reply).send(std::boxed::Box::<crate::unions::Union2<crate::aws_ddb::DeleteTableOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>>>::new(crate::unions::Union2::U1(crate::std_core_result::ok::<crate::aws_ddb::DeleteTableOutput>(crate::aws_ddb::DeleteTableOutput { table_description: None }))));
    }
}

pub fn key_text(item: &crate::std_core_map::Map<String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>, mut name: String) -> String {
    let mut found: Option<&crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>> = crate::std_core_map::get_platform_::<String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>(item, &name, &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..]));
    if found.is_none() {
        return String::from("");
    };
    let mut found__1_ = found.unwrap();
    let mut v: crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull> = (found__1_).clone();
    return if matches!(v, crate::unions::Union10::U1(_)) {
        let mut v__2_ = match &v { crate::unions::Union10::U1(__v_) => __v_, _ => unreachable!() };
        return (v__2_.value).clone();
    } else if matches!(v, crate::unions::Union10::U2(_)) {
        let mut v__3_ = match &v { crate::unions::Union10::U2(__v_) => __v_, _ => unreachable!() };
        return (v__3_.value).clone();
    } else if matches!(v, crate::unions::Union10::U3(_)) {
        let mut v__4_ = match &v { crate::unions::Union10::U3(__v_) => __v_, _ => unreachable!() };
        return String::from("");
    } else if matches!(v, crate::unions::Union10::U4(_)) {
        let mut v__5_ = match &v { crate::unions::Union10::U4(__v_) => __v_, _ => unreachable!() };
        return String::from("");
    } else if matches!(v, crate::unions::Union10::U5(_)) {
        let mut v__6_ = match &v { crate::unions::Union10::U5(__v_) => __v_, _ => unreachable!() };
        return String::from("");
    } else if matches!(v, crate::unions::Union10::U6(_)) {
        let mut v__7_ = match &v { crate::unions::Union10::U6(__v_) => __v_, _ => unreachable!() };
        return String::from("");
    } else if matches!(v, crate::unions::Union10::U7(_)) {
        let mut v__8_ = match &v { crate::unions::Union10::U7(__v_) => __v_, _ => unreachable!() };
        return String::from("");
    } else if matches!(v, crate::unions::Union10::U8(_)) {
        let mut v__9_ = match &v { crate::unions::Union10::U8(__v_) => __v_, _ => unreachable!() };
        return String::from("");
    } else if matches!(v, crate::unions::Union10::U9(_)) {
        let mut v__10_ = match &v { crate::unions::Union10::U9(__v_) => __v_, _ => unreachable!() };
        return String::from("");
    } else if matches!(v, crate::unions::Union10::U10(_)) {
        let mut v__11_ = match &v { crate::unions::Union10::U10(__v_) => __v_, _ => unreachable!() };
        return String::from("");
    } else {
        panic!("salvo: unhandled union arm at main:274:5");
    };
}

pub fn main() {
    crate::scheduler::salvo_set_protocols(vec![("Faults".to_string(), crate::std_core_actor::__PROTO_Faults_.to_string()), ("Timer".to_string(), crate::std_time::__PROTO_Timer_.to_string()), ("TimerCtl".to_string(), crate::std_time::__PROTO_TimerCtl_.to_string()), ("Wheel".to_string(), crate::std_runtime_timers::__PROTO_Wheel_.to_string())]);
    let mut __use__1_: crate::std_core_console::__Platform_StdConsole_ = crate::std_core_console::__Platform_StdConsole_::new();
    let __handle__2_ = crate::std_core_console::Console::shared(__use__1_);
    crate::std_core_console::println__Str_(&__handle__2_, &String::from("-- FakeDdb --"));
    {
        let __use__3_ = std::sync::Arc::new(std::sync::Mutex::new(crate::aws_ddb::FakeDdb::new()));
        let __handle__4_ = crate::aws_ddb::Ddb::share_locked(__use__3_.clone());
        let __handle__5_ = crate::aws_ddb::DdbCalls::share_locked(__use__3_.clone());
        crate::round_trip(&__handle__4_, &__handle__2_, &String::from("users"));
        crate::std_core_console::println__Str_(&__handle__2_, &format!("calls: {}", crate::std_core_list::to_str(&__handle__5_.calls(), &mut |__a0_| format!("{}", __a0_))));
    };
    crate::std_core_console::println__Str_(&__handle__2_, &String::from("-- MemDdb --"));
    {
        let mut __use__6_: crate::MemDdb = crate::MemDdb::new();
        let __handle__7_ = crate::aws_ddb::Ddb::locked(__use__6_);
        crate::round_trip(&__handle__7_, &__handle__2_, &String::from("users"));
        let mut missing: crate::unions::Union2<crate::aws_ddb::GetItemOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>> = {
            let (mut r, __wid_) = crate::scheduler::salvo_waiter();
            crate::scheduler::salvo_waiter_decoder(__wid_, (|_| None));
            __handle__7_.get_item(crate::aws_ddb::GetItemInput { table_name: String::from("nowhere"), key: crate::std_core_map::Map_platform_::<String, crate::unions::Union10<crate::aws_ddb::AttributeValueS, crate::aws_ddb::AttributeValueN, crate::aws_ddb::AttributeValueB, crate::aws_ddb::AttributeValueSs, crate::aws_ddb::AttributeValueNs, crate::aws_ddb::AttributeValueBs, crate::aws_ddb::AttributeValueM, crate::aws_ddb::AttributeValueL, crate::aws_ddb::AttributeValueBool, crate::aws_ddb::AttributeValueNull>>(vec![(String::from("id"), crate::s(String::from("x")))], &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..])), attributes_to_get: None, consistent_read: None, return_consumed_capacity: None, projection_expression: None, expression_attribute_names: None }, r);
            *crate::scheduler::salvo_wait(__wid_).downcast::<crate::unions::Union2<crate::aws_ddb::GetItemOutput, crate::std_core_checked::Checked<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>>>().expect("the awaited answer")
        };
        if matches!(missing, crate::unions::Union2::U1(_)) {
            let mut missing__8_ = match &missing { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
            crate::std_core_console::println__Str_(&__handle__2_, &String::from("unexpected ok"));
        } else if matches!(missing, crate::unions::Union2::U2(_)) {
            let mut missing__9_ = match missing { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
            crate::std_core_console::println__Str_(&__handle__2_, &format!("get_item: {}", crate::describe((&(crate::std_core_checked::detach::<crate::unions::Union2<crate::aws_ddb::DdbError, crate::aws::AwsError>>(missing__9_))).as_ref())));
        } else {
            panic!("salvo: unhandled union arm at main:329:9");
        };
    };
}
