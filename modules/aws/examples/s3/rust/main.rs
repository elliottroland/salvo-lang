#![allow(non_snake_case, non_camel_case_types, unused_mut, unused_parens, unused_imports, dead_code, unreachable_code, unused_variables, path_statements, unused_must_use, suspicious_double_ref_op, non_upper_case_globals, unused_braces, unused_assignments)]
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
#[path = "aws.rs"]
pub mod aws;
#[path = "aws/s3.rs"]
pub mod aws_s3;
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
#[path = "std/core/list.rs"]
pub mod std_core_list;
#[path = "std/core/map.rs"]
pub mod std_core_map;
#[path = "std/core/nonempty.rs"]
pub mod std_core_nonempty;
#[path = "std/core/range.rs"]
pub mod std_core_range;
#[path = "std/core/result.rs"]
pub mod std_core_result;
#[path = "std/core/set.rs"]
pub mod std_core_set;
#[path = "std/core/string.rs"]
pub mod std_core_string;
#[path = "std/fs.rs"]
pub mod std_fs;
#[path = "std/fs/mem.rs"]
pub mod std_fs_mem;
#[path = "std/fs/path.rs"]
pub mod std_fs_path;
#[path = "std/runtime.rs"]
pub mod std_runtime;
#[path = "std/runtime/routing.rs"]
pub mod std_runtime_routing;
#[path = "std/runtime/streams.rs"]
pub mod std_runtime_streams;
#[path = "std/runtime/timers.rs"]
pub mod std_runtime_timers;
#[path = "std/stream.rs"]
pub mod std_stream;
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
#[path = "platform/std/runtime/streams.rs"]
pub mod platform_std_runtime_streams;
#[path = "platform/std/runtime.rs"]
pub mod platform_std_runtime;
#[path = "platform/std/time.rs"]
pub mod platform_std_time;

use crate::aws::AwsError;
use crate::std_core_bytes::Bytes;
use crate::std_core_checked::Checked;
use crate::std_core_console::Console;
use crate::std_fs::FileInfo;
use crate::std_fs::Fs;
use crate::std_fs::FsError;
use crate::aws_s3::GetObjectInput;
use crate::aws_s3::GetObjectOutput;
use crate::std_stream::InStream;
use crate::std_core_map::Map;
use crate::std_core_map::Mut_Map_platform_;
use crate::std_stream::OutStream;
use crate::std_fs_path::Path;
use crate::aws_s3::PutObjectInput;
use crate::aws_s3::PutObjectOutput;
use crate::aws_s3::S3;
use crate::aws_s3::S3Error;
use crate::aws_s3::S3Failure;
use crate::std_stream::StreamError;
use crate::std_stream::Streams;
use crate::std_core_checked::checked;
use crate::std_core_checked::detach;
use crate::std_stream::fill_from;
use crate::std_core_map::get_platform_;
use crate::std_core_checked::ignore;
use crate::std_core_bytes::mut_bytes;
use crate::std_fs_path::path;
use crate::std_stream::pipe;
use crate::std_core_console::println__Str_;
use crate::std_core_map::put_platform_;
use crate::std_fs::read_to_str;
use crate::std_fs::write_str;


pub fn describe(e: &crate::aws_s3::S3Failure) -> String {
    return if matches!(e, crate::aws_s3::S3Failure::AwsError(_)) {
        let mut e_awserror = match &e { crate::aws_s3::S3Failure::AwsError(__v_) => __v_, _ => unreachable!() };
        return format!("{}: {}", e_awserror.code, e_awserror.message);
    } else if matches!(e, crate::aws_s3::S3Failure::S3Error(_)) {
        let mut e_s3error = match &e { crate::aws_s3::S3Failure::S3Error(__v_) => __v_, _ => unreachable!() };
        if (match &e_s3error.code { __v_ => __v_ == &"NoSuchKey", #[allow(unreachable_patterns)] _ => false }) {
            return String::from("no such key");
        };
        return format!("the service refused: {}", e_s3error.code);
    } else {
        panic!("salvo: unhandled union arm at main:24:5");
    };
}

pub fn size_of(fs_: &crate::std_fs::Fs, streams_: &crate::std_stream::Streams, path: &crate::std_fs_path::Path) -> Option<i64> {
    let mut info: crate::std_core_result::Result<crate::std_fs::FileInfo, crate::std_core_checked::Checked<crate::std_fs::FsError>> = fs_.metadata(path);
    return if matches!(info, crate::std_core_result::Result::Ok(_)) {
        let mut info_ok = match &info { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        return Some(info_ok.size);
    } else if matches!(info, crate::std_core_result::Result::Err(_)) {
        let mut info_err = match info { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
        crate::std_core_checked::ignore::<crate::std_fs::FsError>(info_err);
        return None;
    } else {
        panic!("salvo: unhandled union arm at main:41:5");
    };
}

pub fn upload(s3_: &crate::aws_s3::S3, fs_: &crate::std_fs::Fs, console_: &crate::std_core_console::Console, streams_: &crate::std_stream::Streams, bucket: &str, key: &str, path: &crate::std_fs_path::Path, mut length: Option<i64>) {
    let mut opened: crate::std_core_result::Result<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> = fs_.open_read(path);
    if matches!(opened, crate::std_core_result::Result::Err(_)) {
        let mut opened_err = match opened { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &format!("open {}: {}", crate::std_fs_path::to_str(path), crate::std_fs::to_str(&crate::std_core_checked::detach::<crate::std_fs::FsError>(opened_err))));
        return;
    } else if matches!(opened, crate::std_core_result::Result::Ok(_)) {
        let mut opened_ok = match opened { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        let mut put: crate::std_core_result::Result<crate::aws_s3::PutObjectOutput, crate::std_core_checked::Checked<crate::aws_s3::S3Failure>> = {
            let (mut r, __wid_) = crate::scheduler::salvo_waiter();
            crate::scheduler::salvo_waiter_decoder(__wid_, (|__b_: &[u8]| crate::wire::salvo_decode::<crate::std_core_result::Result<crate::aws_s3::PutObjectOutput, crate::std_core_checked::Checked<crate::aws_s3::S3Failure>>>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg)));
            s3_.put_object(crate::aws_s3::PutObjectInput { acl: None, body: opened_ok, bucket: (bucket).to_string(), cache_control: None, content_disposition: None, content_encoding: None, content_language: None, content_length: length, content_md5: None, content_type: None, checksum_algorithm: None, checksum_crc32: None, checksum_crc32_c: None, checksum_crc64_nvme: None, checksum_sha1: None, checksum_sha256: None, checksum_sha512: None, checksum_md5: None, checksum_xxhash64: None, checksum_xxhash3: None, checksum_xxhash128: None, if_match: None, if_none_match: None, grant_full_control: None, grant_read: None, grant_read_acp: None, grant_write_acp: None, key: (key).to_string(), write_offset_bytes: None, metadata: None, server_side_encryption: None, storage_class: None, website_redirect_location: None, sse_customer_algorithm: None, sse_customer_key: None, sse_customer_key_md5: None, ssekms_key_id: None, ssekms_encryption_context: None, bucket_key_enabled: None, request_payer: None, tagging: None, object_lock_mode: None, object_lock_retain_until_date: None, object_lock_legal_hold_status: None, object_lock_event_hold: None, object_lock_event_hold_duration_days: None, object_lock_event_hold_duration_years: None, expected_bucket_owner: None }, r);
            *crate::scheduler::salvo_wait(__wid_).downcast::<crate::std_core_result::Result<crate::aws_s3::PutObjectOutput, crate::std_core_checked::Checked<crate::aws_s3::S3Failure>>>().expect("the awaited answer")
        };
        if matches!(put, crate::std_core_result::Result::Ok(_)) {
            let mut put_ok = match &put { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
            crate::std_core_console::println__Str_(console_, &format!("put {}: etag {}", key, if put_ok.e_tag.is_some() {
                let mut __narrowed__1_ = put_ok.e_tag.as_ref().unwrap();
                __narrowed__1_.to_string()
            } else {
                String::from("?")
            }));
        } else if matches!(put, crate::std_core_result::Result::Err(_)) {
            let mut put_err = match put { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
            crate::std_core_console::println__Str_(console_, &format!("put {}: {}", key, crate::describe(&crate::std_core_checked::detach::<crate::aws_s3::S3Failure>(put_err))));
        } else {
            panic!("salvo: unhandled union arm at main:69:13");
        };
    } else {
        panic!("salvo: unhandled union arm at main:57:5");
    };
}

pub fn download(s3_: &crate::aws_s3::S3, fs_: &crate::std_fs::Fs, console_: &crate::std_core_console::Console, streams_: &crate::std_stream::Streams, bucket: &str, key: &str, path: &crate::std_fs_path::Path) {
    let mut got: crate::std_core_result::Result<crate::aws_s3::GetObjectOutput, crate::std_core_checked::Checked<crate::aws_s3::S3Failure>> = {
        let (mut r, __wid_) = crate::scheduler::salvo_waiter();
        crate::scheduler::salvo_waiter_decoder(__wid_, (|_| None));
        s3_.get_object(crate::aws_s3::GetObjectInput { bucket: (bucket).to_string(), if_match: None, if_modified_since: None, if_none_match: None, if_unmodified_since: None, key: (key).to_string(), range: None, response_cache_control: None, response_content_disposition: None, response_content_encoding: None, response_content_language: None, response_content_type: None, response_expires: None, version_id: None, sse_customer_algorithm: None, sse_customer_key: None, sse_customer_key_md5: None, request_payer: None, part_number: None, expected_bucket_owner: None, checksum_mode: None }, r);
        *crate::scheduler::salvo_wait(__wid_).downcast::<crate::std_core_result::Result<crate::aws_s3::GetObjectOutput, crate::std_core_checked::Checked<crate::aws_s3::S3Failure>>>().expect("the awaited answer")
    };
    if matches!(got, crate::std_core_result::Result::Err(_)) {
        let mut got_err = match got { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &format!("get {}: {}", key, crate::describe(&crate::std_core_checked::detach::<crate::aws_s3::S3Failure>(got_err))));
        return;
    } else if matches!(got, crate::std_core_result::Result::Ok(_)) {
        let mut got_ok = match got { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        let mut __destructured__1_: crate::aws_s3::GetObjectOutput = got_ok;
        let mut body: crate::std_stream::InStream = __destructured__1_.body;
        let mut content_length: Option<i64> = __destructured__1_.content_length;
        crate::std_core_console::println__Str_(console_, &format!("get {}: {} bytes", key, if content_length.is_some() {
            let mut content_length__2_ = content_length.unwrap();
            content_length__2_
        } else {
            i64::wrapping_neg(1i64)
        }));
        let mut target: crate::std_core_result::Result<crate::std_stream::OutStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> = fs_.open_write(path);
        if matches!(target, crate::std_core_result::Result::Err(_)) {
            let mut target_err = match target { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
            crate::std_core_console::println__Str_(console_, &format!("open {}: {}", crate::std_fs_path::to_str(path), crate::std_fs::to_str(&crate::std_core_checked::detach::<crate::std_fs::FsError>(target_err))));
            let mut closed: crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> = streams_.close__InStream_(body);
            if matches!(closed, crate::std_core_result::Result::Err(_)) {
                let mut closed_err = match closed { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
                crate::std_core_checked::ignore::<crate::std_stream::StreamError>(closed_err);
            };
            return;
        } else if matches!(target, crate::std_core_result::Result::Ok(_)) {
            let mut target_ok = match target { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
            let mut copied: crate::std_core_result::Result<i64, crate::std_core_checked::Checked<crate::std_stream::StreamError>> = {
                let (mut r, __wid_) = crate::scheduler::salvo_waiter();
                crate::scheduler::salvo_waiter_decoder(__wid_, (|__b_: &[u8]| crate::wire::salvo_decode::<crate::std_core_result::Result<i64, crate::std_core_checked::Checked<crate::std_stream::StreamError>>>(__b_).map(|__v_| std::boxed::Box::new(__v_) as crate::scheduler::SalvoMsg)));
                crate::std_stream::pipe(streams_, body, target_ok, r);
                *crate::scheduler::salvo_wait(__wid_).downcast::<crate::std_core_result::Result<i64, crate::std_core_checked::Checked<crate::std_stream::StreamError>>>().expect("the awaited answer")
            };
            if matches!(copied, crate::std_core_result::Result::Ok(_)) {
                let mut copied_ok = match &copied { crate::std_core_result::Result::Ok(__v_) => *__v_, _ => unreachable!() };
                crate::std_core_console::println__Str_(console_, &format!("piped {} bytes into {}", copied_ok, crate::std_fs_path::to_str(path)));
            } else if matches!(copied, crate::std_core_result::Result::Err(_)) {
                let mut copied_err = match copied { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
                crate::std_core_console::println__Str_(console_, &format!("pipe: {}", crate::std_stream::to_str(&crate::std_core_checked::detach::<crate::std_stream::StreamError>(copied_err))));
            } else {
                panic!("salvo: unhandled union arm at main:109:21");
            };
        } else {
            panic!("salvo: unhandled union arm at main:96:13");
        };
    } else {
        panic!("salvo: unhandled union arm at main:87:5");
    };
}

pub fn round_trip(s3_: &crate::aws_s3::S3, fs_: &crate::std_fs::Fs, console_: &crate::std_core_console::Console, streams_: &crate::std_stream::Streams, key: &str) {
    crate::upload(s3_, fs_, console_, streams_, &String::from("notes"), &(key).to_string(), &crate::std_fs_path::path(&String::from("notes.txt")), crate::size_of(fs_, streams_, &crate::std_fs_path::path(&String::from("notes.txt"))));
    crate::download(s3_, fs_, console_, streams_, &String::from("notes"), &(key).to_string(), &crate::std_fs_path::path(&String::from("back.txt")));
    let mut back: crate::std_core_result::Result<String, crate::std_core_checked::Checked<crate::std_fs::FsError>> = crate::std_fs::read_to_str(fs_, streams_, &crate::std_fs_path::path(&String::from("back.txt")));
    if matches!(back, crate::std_core_result::Result::Ok(_)) {
        let mut back_ok = match &back { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &format!("back.txt: {} bytes", crate::std_core_string::size_platform_(back_ok)));
        console_.print(back_ok);
    } else if matches!(back, crate::std_core_result::Result::Err(_)) {
        let mut back_err = match back { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(console_, &format!("back.txt: {}", crate::std_fs::to_str(&crate::std_core_checked::detach::<crate::std_fs::FsError>(back_err))));
    } else {
        panic!("salvo: unhandled union arm at main:128:5");
    };
}

pub struct MemS3 {
    __dep0_: crate::std_stream::Streams,
    objects: crate::std_core_map::Map<String, crate::std_core_bytes::Bytes>,
}
crate::lent::lent_by_ref!([] MemS3);

impl MemS3 {
    pub fn new(__dep0_: crate::std_stream::Streams) -> Self {
        Self {
            __dep0_,
            objects: crate::std_core_map::Mut_Map_platform_::<String, crate::std_core_bytes::Bytes>(crate::lent::SalvoArray(vec![]), &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..]))
        }
    }
}

impl crate::aws_s3::__Stateful_S3_ for MemS3 {
    fn put_object(&mut self, input: crate::aws_s3::PutObjectInput, reply: crate::scheduler::SalvoReply) {
        let mut __destructured__1_: crate::aws_s3::PutObjectInput = input;
        let mut bucket: String = __destructured__1_.bucket;
        let mut key: String = __destructured__1_.key;
        let mut body: crate::std_stream::InStream = __destructured__1_.body;
        let mut buf: crate::std_core_bytes::Bytes = crate::std_core_bytes::mut_bytes(crate::lent::SalvoArray(vec![]));
        let mut filled: crate::std_core_result::Result<i64, crate::std_core_checked::Checked<crate::std_stream::StreamError>> = crate::std_stream::fill_from(&self.__dep0_, &body, &mut buf);
        let mut closed: crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> = self.__dep0_.close__InStream_(body);
        if matches!(closed, crate::std_core_result::Result::Err(_)) {
            let mut closed_err2 = match closed { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
            crate::std_core_checked::ignore::<crate::std_stream::StreamError>(closed_err2);
        };
        if matches!(filled, crate::std_core_result::Result::Err(_)) {
            let mut filled_err = match filled { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
            crate::scheduler::salvo_reply_wire::<crate::std_core_result::Result<crate::aws_s3::PutObjectOutput, crate::std_core_checked::Checked<crate::aws_s3::S3Failure>>>(reply, crate::std_core_result::Result::Err(crate::std_core_checked::checked::<crate::aws_s3::S3Failure>(crate::aws_s3::S3Failure::AwsError(crate::aws::AwsError { code: String::from("StreamFailed"), message: format!("{}", crate::std_stream::to_str(&crate::std_core_checked::detach::<crate::std_stream::StreamError>(filled_err))) }))));
            return;
        };
        let mut data: crate::std_core_bytes::Bytes = buf.clone();
        let mut tag: String = format!("\"{}\"", crate::std_core_bytes::size_platform_(&data));
        crate::std_core_map::put_platform_::<String, crate::std_core_bytes::Bytes>(&mut self.objects, format!("{}/{}", bucket, key), data, &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..]));
        crate::scheduler::salvo_reply_wire::<crate::std_core_result::Result<crate::aws_s3::PutObjectOutput, crate::std_core_checked::Checked<crate::aws_s3::S3Failure>>>(reply, crate::std_core_result::Result::Ok(crate::aws_s3::PutObjectOutput { expiration: None, e_tag: Some(tag), checksum_crc32: None, checksum_crc32_c: None, checksum_crc64_nvme: None, checksum_sha1: None, checksum_sha256: None, checksum_sha512: None, checksum_md5: None, checksum_xxhash64: None, checksum_xxhash3: None, checksum_xxhash128: None, checksum_type: None, server_side_encryption: None, version_id: None, sse_customer_algorithm: None, sse_customer_key_md5: None, ssekms_key_id: None, ssekms_encryption_context: None, bucket_key_enabled: None, size: None, request_charged: None }));
    }
    fn get_object(&mut self, input: crate::aws_s3::GetObjectInput, reply: crate::scheduler::SalvoReply) {
        let mut __tmp1__ = format!("{}/{}", input.bucket, input.key);
        let mut found: Option<&crate::std_core_bytes::Bytes> = { match crate::std_core_map::get_platform_(&self.objects, &__tmp1__, &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..])) { Some(__l2__) => Some(&self.objects[__l2__]), None => None } };
        if found.is_none() {
            (reply).send(std::boxed::Box::<crate::std_core_result::Result<crate::aws_s3::GetObjectOutput, crate::std_core_checked::Checked<crate::aws_s3::S3Failure>>>::new(crate::std_core_result::Result::Err(crate::std_core_checked::checked::<crate::aws_s3::S3Failure>(crate::aws_s3::S3Failure::S3Error(crate::aws_s3::S3Error { code: String::from("NoSuchKey"), message: String::from("The specified key does not exist."), status: 404i32, request_id: None, storage_class: None, access_tier: None })))));
            return;
        };
        let mut found__1_ = found.unwrap();
        let mut data: crate::std_core_bytes::Bytes = (found__1_).clone();
        let mut length: i64 = ((crate::std_core_bytes::size_platform_(&data)) as i64);
        (reply).send(std::boxed::Box::<crate::std_core_result::Result<crate::aws_s3::GetObjectOutput, crate::std_core_checked::Checked<crate::aws_s3::S3Failure>>>::new(crate::std_core_result::Result::Ok(crate::aws_s3::GetObjectOutput { body: self.__dep0_.from_bytes(data), delete_marker: None, accept_ranges: None, expiration: None, restore: None, last_modified: None, content_length: Some(length), e_tag: None, checksum_crc32: None, checksum_crc32_c: None, checksum_crc64_nvme: None, checksum_sha1: None, checksum_sha256: None, checksum_sha512: None, checksum_md5: None, checksum_xxhash64: None, checksum_xxhash3: None, checksum_xxhash128: None, checksum_type: None, missing_meta: None, version_id: None, cache_control: None, content_disposition: None, content_encoding: None, content_language: None, content_range: None, content_type: None, website_redirect_location: None, server_side_encryption: None, metadata: None, sse_customer_algorithm: None, sse_customer_key_md5: None, ssekms_key_id: None, bucket_key_enabled: None, storage_class: None, request_charged: None, replication_status: None, parts_count: None, tag_count: None, object_lock_mode: None, object_lock_retain_until_date: None, object_lock_legal_hold_status: None, object_lock_event_hold: None, object_lock_event_hold_duration_days: None, object_lock_event_hold_duration_years: None })));
    }
}

pub fn main() {
    crate::scheduler::salvo_set_protocols(vec![("Faults".to_string(), crate::std_core_actor::__PROTO_Faults_.to_string()), ("Timer".to_string(), crate::std_time::__PROTO_Timer_.to_string()), ("TimerCtl".to_string(), crate::std_time::__PROTO_TimerCtl_.to_string()), ("Wheel".to_string(), crate::std_runtime_timers::__PROTO_Wheel_.to_string())]);
    let mut __use__1_: crate::std_core_console::__Platform_StdConsole_ = crate::std_core_console::__Platform_StdConsole_::new();
    let __handle__2_ = crate::std_core_console::Console::shared(__use__1_);
    let __use__3_ = std::sync::Arc::new(std::sync::Mutex::new(crate::std_fs_mem::MemFs::new()));
    let __handle__4_ = crate::std_fs::Fs::share_locked(__use__3_.clone());
    let __handle__5_ = crate::std_stream::Streams::share_locked(__use__3_.clone());
    let mut written: crate::std_core_result::Result<i64, crate::std_core_checked::Checked<crate::std_fs::FsError>> = crate::std_fs::write_str(&__handle__4_, &__handle__5_, &crate::std_fs_path::path(&String::from("notes.txt")), &String::from("hello from Salvo\nsecond line\n"));
    if matches!(written, crate::std_core_result::Result::Err(_)) {
        let mut written_err = match written { crate::std_core_result::Result::Err(__v_) => __v_, _ => unreachable!() };
        crate::std_core_console::println__Str_(&__handle__2_, &format!("write: {}", crate::std_fs::to_str(&crate::std_core_checked::detach::<crate::std_fs::FsError>(written_err))));
        return;
    };
    crate::std_core_console::println__Str_(&__handle__2_, &String::from("-- FakeS3 --"));
    {
        let __use__6_ = std::sync::Arc::new(std::sync::Mutex::new(crate::aws_s3::FakeS3::new(__handle__5_.clone())));
        let __handle__7_ = crate::aws_s3::S3::share_locked(__use__6_.clone());
        let __handle__8_ = crate::aws_s3::S3Calls::share_locked(__use__6_.clone());
        crate::round_trip(&__handle__7_, &__handle__4_, &__handle__2_, &__handle__5_, &String::from("greeting.txt"));
        crate::upload(&__handle__7_, &__handle__4_, &__handle__2_, &__handle__5_, &String::from("notes"), &String::from("unsized.txt"), &crate::std_fs_path::path(&String::from("notes.txt")), None);
        crate::std_core_console::println__Str_(&__handle__2_, &format!("calls: {}", crate::std_core_list::to_str(&__handle__8_.calls(), &mut |__a0_| format!("{}", __a0_))));
    };
    crate::std_core_console::println__Str_(&__handle__2_, &String::from("-- MemS3 --"));
    {
        let mut __use__9_: crate::MemS3 = crate::MemS3::new(__handle__5_.clone());
        let __handle__10_ = crate::aws_s3::S3::locked(__use__9_);
        crate::round_trip(&__handle__10_, &__handle__4_, &__handle__2_, &__handle__5_, &String::from("greeting.txt"));
        crate::download(&__handle__10_, &__handle__4_, &__handle__2_, &__handle__5_, &String::from("notes"), &String::from("missing.txt"), &crate::std_fs_path::path(&String::from("missing.txt")));
    };
}
