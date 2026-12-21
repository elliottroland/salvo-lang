use crate::aws::AwsError;
use crate::std_core_checked::Checked;
use crate::std_stream::InStream;
use crate::std_time::Instant;
use crate::std_core_map::Map;
use crate::std_stream::StreamError;
use crate::std_stream::Streams;
use crate::std_core_list::add_platform_;
use crate::std_core_bytes::bytes_of;
use crate::std_core_checked::checked;
use crate::std_core_checked::ignore;


#[derive(Clone, Debug, PartialEq)]
pub struct PutObjectInput {
    pub acl: Option<String>,
    pub body: crate::std_stream::InStream,
    pub bucket: String,
    pub cache_control: Option<String>,
    pub content_disposition: Option<String>,
    pub content_encoding: Option<String>,
    pub content_language: Option<String>,
    pub content_length: Option<i64>,
    pub content_md5: Option<String>,
    pub content_type: Option<String>,
    pub checksum_algorithm: Option<String>,
    pub checksum_crc32: Option<String>,
    pub checksum_crc32_c: Option<String>,
    pub checksum_crc64_nvme: Option<String>,
    pub checksum_sha1: Option<String>,
    pub checksum_sha256: Option<String>,
    pub checksum_sha512: Option<String>,
    pub checksum_md5: Option<String>,
    pub checksum_xxhash64: Option<String>,
    pub checksum_xxhash3: Option<String>,
    pub checksum_xxhash128: Option<String>,
    pub if_match: Option<String>,
    pub if_none_match: Option<String>,
    pub grant_full_control: Option<String>,
    pub grant_read: Option<String>,
    pub grant_read_acp: Option<String>,
    pub grant_write_acp: Option<String>,
    pub key: String,
    pub write_offset_bytes: Option<i64>,
    pub metadata: Option<crate::std_core_map::Map<String, String>>,
    pub server_side_encryption: Option<String>,
    pub storage_class: Option<String>,
    pub website_redirect_location: Option<String>,
    pub sse_customer_algorithm: Option<String>,
    pub sse_customer_key: Option<String>,
    pub sse_customer_key_md5: Option<String>,
    pub ssekms_key_id: Option<String>,
    pub ssekms_encryption_context: Option<String>,
    pub bucket_key_enabled: Option<bool>,
    pub request_payer: Option<String>,
    pub tagging: Option<String>,
    pub object_lock_mode: Option<String>,
    pub object_lock_retain_until_date: Option<crate::std_time::Instant>,
    pub object_lock_legal_hold_status: Option<String>,
    pub object_lock_event_hold: Option<String>,
    pub object_lock_event_hold_duration_days: Option<i32>,
    pub object_lock_event_hold_duration_years: Option<i32>,
    pub expected_bucket_owner: Option<String>,
}
crate::lent::lent_by_ref!([] PutObjectInput);

pub fn PutObjectInput_close(streams_: &crate::std_stream::Streams, mut value: crate::aws_s3::PutObjectInput) -> crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> {
    return (streams_.in_close(value.body)).returned_("returned\u{1f}aws/s3:403:5\u{1f}aws/s3/PutObjectInput.close");
}

#[derive(Clone, Debug, PartialEq)]
pub struct PutObjectOutput {
    pub expiration: Option<String>,
    pub e_tag: Option<String>,
    pub checksum_crc32: Option<String>,
    pub checksum_crc32_c: Option<String>,
    pub checksum_crc64_nvme: Option<String>,
    pub checksum_sha1: Option<String>,
    pub checksum_sha256: Option<String>,
    pub checksum_sha512: Option<String>,
    pub checksum_md5: Option<String>,
    pub checksum_xxhash64: Option<String>,
    pub checksum_xxhash3: Option<String>,
    pub checksum_xxhash128: Option<String>,
    pub checksum_type: Option<String>,
    pub server_side_encryption: Option<String>,
    pub version_id: Option<String>,
    pub sse_customer_algorithm: Option<String>,
    pub sse_customer_key_md5: Option<String>,
    pub ssekms_key_id: Option<String>,
    pub ssekms_encryption_context: Option<String>,
    pub bucket_key_enabled: Option<bool>,
    pub size: Option<i64>,
    pub request_charged: Option<String>,
}
crate::lent::lent_by_clone!([] PutObjectOutput);

impl crate::wire::__Wire_ for PutObjectOutput {
    fn __name_() -> String {
        "PutObjectOutput§aws.s3".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.expiration, out);
        crate::wire::__Wire_::__enc_(&self.e_tag, out);
        crate::wire::__Wire_::__enc_(&self.checksum_crc32, out);
        crate::wire::__Wire_::__enc_(&self.checksum_crc32_c, out);
        crate::wire::__Wire_::__enc_(&self.checksum_crc64_nvme, out);
        crate::wire::__Wire_::__enc_(&self.checksum_sha1, out);
        crate::wire::__Wire_::__enc_(&self.checksum_sha256, out);
        crate::wire::__Wire_::__enc_(&self.checksum_sha512, out);
        crate::wire::__Wire_::__enc_(&self.checksum_md5, out);
        crate::wire::__Wire_::__enc_(&self.checksum_xxhash64, out);
        crate::wire::__Wire_::__enc_(&self.checksum_xxhash3, out);
        crate::wire::__Wire_::__enc_(&self.checksum_xxhash128, out);
        crate::wire::__Wire_::__enc_(&self.checksum_type, out);
        crate::wire::__Wire_::__enc_(&self.server_side_encryption, out);
        crate::wire::__Wire_::__enc_(&self.version_id, out);
        crate::wire::__Wire_::__enc_(&self.sse_customer_algorithm, out);
        crate::wire::__Wire_::__enc_(&self.sse_customer_key_md5, out);
        crate::wire::__Wire_::__enc_(&self.ssekms_key_id, out);
        crate::wire::__Wire_::__enc_(&self.ssekms_encryption_context, out);
        crate::wire::__Wire_::__enc_(&self.bucket_key_enabled, out);
        crate::wire::__Wire_::__enc_(&self.size, out);
        crate::wire::__Wire_::__enc_(&self.request_charged, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            expiration: crate::wire::__Wire_::__dec_(r)?,
            e_tag: crate::wire::__Wire_::__dec_(r)?,
            checksum_crc32: crate::wire::__Wire_::__dec_(r)?,
            checksum_crc32_c: crate::wire::__Wire_::__dec_(r)?,
            checksum_crc64_nvme: crate::wire::__Wire_::__dec_(r)?,
            checksum_sha1: crate::wire::__Wire_::__dec_(r)?,
            checksum_sha256: crate::wire::__Wire_::__dec_(r)?,
            checksum_sha512: crate::wire::__Wire_::__dec_(r)?,
            checksum_md5: crate::wire::__Wire_::__dec_(r)?,
            checksum_xxhash64: crate::wire::__Wire_::__dec_(r)?,
            checksum_xxhash3: crate::wire::__Wire_::__dec_(r)?,
            checksum_xxhash128: crate::wire::__Wire_::__dec_(r)?,
            checksum_type: crate::wire::__Wire_::__dec_(r)?,
            server_side_encryption: crate::wire::__Wire_::__dec_(r)?,
            version_id: crate::wire::__Wire_::__dec_(r)?,
            sse_customer_algorithm: crate::wire::__Wire_::__dec_(r)?,
            sse_customer_key_md5: crate::wire::__Wire_::__dec_(r)?,
            ssekms_key_id: crate::wire::__Wire_::__dec_(r)?,
            ssekms_encryption_context: crate::wire::__Wire_::__dec_(r)?,
            bucket_key_enabled: crate::wire::__Wire_::__dec_(r)?,
            size: crate::wire::__Wire_::__dec_(r)?,
            request_charged: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetObjectInput {
    pub bucket: String,
    pub if_match: Option<String>,
    pub if_modified_since: Option<crate::std_time::Instant>,
    pub if_none_match: Option<String>,
    pub if_unmodified_since: Option<crate::std_time::Instant>,
    pub key: String,
    pub range: Option<String>,
    pub response_cache_control: Option<String>,
    pub response_content_disposition: Option<String>,
    pub response_content_encoding: Option<String>,
    pub response_content_language: Option<String>,
    pub response_content_type: Option<String>,
    pub response_expires: Option<crate::std_time::Instant>,
    pub version_id: Option<String>,
    pub sse_customer_algorithm: Option<String>,
    pub sse_customer_key: Option<String>,
    pub sse_customer_key_md5: Option<String>,
    pub request_payer: Option<String>,
    pub part_number: Option<i32>,
    pub expected_bucket_owner: Option<String>,
    pub checksum_mode: Option<String>,
}
crate::lent::lent_by_clone!([] GetObjectInput);

impl crate::wire::__Wire_ for GetObjectInput {
    fn __name_() -> String {
        "GetObjectInput§aws.s3".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.bucket, out);
        crate::wire::__Wire_::__enc_(&self.if_match, out);
        crate::wire::__Wire_::__enc_(&self.if_modified_since, out);
        crate::wire::__Wire_::__enc_(&self.if_none_match, out);
        crate::wire::__Wire_::__enc_(&self.if_unmodified_since, out);
        crate::wire::__Wire_::__enc_(&self.key, out);
        crate::wire::__Wire_::__enc_(&self.range, out);
        crate::wire::__Wire_::__enc_(&self.response_cache_control, out);
        crate::wire::__Wire_::__enc_(&self.response_content_disposition, out);
        crate::wire::__Wire_::__enc_(&self.response_content_encoding, out);
        crate::wire::__Wire_::__enc_(&self.response_content_language, out);
        crate::wire::__Wire_::__enc_(&self.response_content_type, out);
        crate::wire::__Wire_::__enc_(&self.response_expires, out);
        crate::wire::__Wire_::__enc_(&self.version_id, out);
        crate::wire::__Wire_::__enc_(&self.sse_customer_algorithm, out);
        crate::wire::__Wire_::__enc_(&self.sse_customer_key, out);
        crate::wire::__Wire_::__enc_(&self.sse_customer_key_md5, out);
        crate::wire::__Wire_::__enc_(&self.request_payer, out);
        crate::wire::__Wire_::__enc_(&self.part_number, out);
        crate::wire::__Wire_::__enc_(&self.expected_bucket_owner, out);
        crate::wire::__Wire_::__enc_(&self.checksum_mode, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            bucket: crate::wire::__Wire_::__dec_(r)?,
            if_match: crate::wire::__Wire_::__dec_(r)?,
            if_modified_since: crate::wire::__Wire_::__dec_(r)?,
            if_none_match: crate::wire::__Wire_::__dec_(r)?,
            if_unmodified_since: crate::wire::__Wire_::__dec_(r)?,
            key: crate::wire::__Wire_::__dec_(r)?,
            range: crate::wire::__Wire_::__dec_(r)?,
            response_cache_control: crate::wire::__Wire_::__dec_(r)?,
            response_content_disposition: crate::wire::__Wire_::__dec_(r)?,
            response_content_encoding: crate::wire::__Wire_::__dec_(r)?,
            response_content_language: crate::wire::__Wire_::__dec_(r)?,
            response_content_type: crate::wire::__Wire_::__dec_(r)?,
            response_expires: crate::wire::__Wire_::__dec_(r)?,
            version_id: crate::wire::__Wire_::__dec_(r)?,
            sse_customer_algorithm: crate::wire::__Wire_::__dec_(r)?,
            sse_customer_key: crate::wire::__Wire_::__dec_(r)?,
            sse_customer_key_md5: crate::wire::__Wire_::__dec_(r)?,
            request_payer: crate::wire::__Wire_::__dec_(r)?,
            part_number: crate::wire::__Wire_::__dec_(r)?,
            expected_bucket_owner: crate::wire::__Wire_::__dec_(r)?,
            checksum_mode: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetObjectOutput {
    pub body: crate::std_stream::InStream,
    pub delete_marker: Option<bool>,
    pub accept_ranges: Option<String>,
    pub expiration: Option<String>,
    pub restore: Option<String>,
    pub last_modified: Option<crate::std_time::Instant>,
    pub content_length: Option<i64>,
    pub e_tag: Option<String>,
    pub checksum_crc32: Option<String>,
    pub checksum_crc32_c: Option<String>,
    pub checksum_crc64_nvme: Option<String>,
    pub checksum_sha1: Option<String>,
    pub checksum_sha256: Option<String>,
    pub checksum_sha512: Option<String>,
    pub checksum_md5: Option<String>,
    pub checksum_xxhash64: Option<String>,
    pub checksum_xxhash3: Option<String>,
    pub checksum_xxhash128: Option<String>,
    pub checksum_type: Option<String>,
    pub missing_meta: Option<i32>,
    pub version_id: Option<String>,
    pub cache_control: Option<String>,
    pub content_disposition: Option<String>,
    pub content_encoding: Option<String>,
    pub content_language: Option<String>,
    pub content_range: Option<String>,
    pub content_type: Option<String>,
    pub website_redirect_location: Option<String>,
    pub server_side_encryption: Option<String>,
    pub metadata: Option<crate::std_core_map::Map<String, String>>,
    pub sse_customer_algorithm: Option<String>,
    pub sse_customer_key_md5: Option<String>,
    pub ssekms_key_id: Option<String>,
    pub bucket_key_enabled: Option<bool>,
    pub storage_class: Option<String>,
    pub request_charged: Option<String>,
    pub replication_status: Option<String>,
    pub parts_count: Option<i32>,
    pub tag_count: Option<i32>,
    pub object_lock_mode: Option<String>,
    pub object_lock_retain_until_date: Option<crate::std_time::Instant>,
    pub object_lock_legal_hold_status: Option<String>,
    pub object_lock_event_hold: Option<String>,
    pub object_lock_event_hold_duration_days: Option<i32>,
    pub object_lock_event_hold_duration_years: Option<i32>,
}
crate::lent::lent_by_ref!([] GetObjectOutput);

pub fn GetObjectOutput_close(streams_: &crate::std_stream::Streams, mut value: crate::aws_s3::GetObjectOutput) -> crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> {
    return (streams_.in_close(value.body)).returned_("returned\u{1f}aws/s3:739:5\u{1f}aws/s3/GetObjectOutput.close");
}

#[derive(Clone, Debug, PartialEq)]
pub struct S3Error {
    pub code: String,
    pub message: String,
    pub status: i32,
    pub request_id: Option<String>,
    pub storage_class: Option<String>,
    pub access_tier: Option<String>,
}
crate::lent::lent_by_clone!([] S3Error);

impl crate::wire::__Wire_ for S3Error {
    fn __name_() -> String {
        "S3Error§aws.s3".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.code, out);
        crate::wire::__Wire_::__enc_(&self.message, out);
        crate::wire::__Wire_::__enc_(&self.status, out);
        crate::wire::__Wire_::__enc_(&self.request_id, out);
        crate::wire::__Wire_::__enc_(&self.storage_class, out);
        crate::wire::__Wire_::__enc_(&self.access_tier, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            code: crate::wire::__Wire_::__dec_(r)?,
            message: crate::wire::__Wire_::__dec_(r)?,
            status: crate::wire::__Wire_::__dec_(r)?,
            request_id: crate::wire::__Wire_::__dec_(r)?,
            storage_class: crate::wire::__Wire_::__dec_(r)?,
            access_tier: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum S3Failure {
    S3Error(crate::aws_s3::S3Error),
    AwsError(crate::aws::AwsError),
}
crate::lent::lent_by_clone!([] S3Failure);

impl crate::wire::__Wire_ for S3Failure {
    fn __arm_(&self) -> Option<String> {
        Some(match self {
            S3Failure::S3Error(_) => "S3Error",
            S3Failure::AwsError(_) => "AwsError",
        }.to_string())
    }
    fn __name_() -> String {
        "S3Failure§aws.s3".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            S3Failure::S3Error(v) => {
                crate::wire::__enc_name_("S3Error", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            S3Failure::AwsError(v) => {
                crate::wire::__enc_name_("AwsError", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "S3Error" => Some(S3Failure::S3Error(crate::wire::__Wire_::__dec_(r)?)),
            "AwsError" => Some(S3Failure::AwsError(crate::wire::__Wire_::__dec_(r)?)),
            _ => None,
        }
    }
}

/// Factories for the host: one per arm of the union [platform-factory].
impl S3Failure {
    pub fn s3_error(value: crate::aws_s3::S3Error) -> Self {
        crate::aws_s3::S3Failure::S3Error(value)
    }
    pub fn aws_error(value: crate::aws::AwsError) -> Self {
        crate::aws_s3::S3Failure::AwsError(value)
    }
}

pub trait __Stateless_S3_: Send + Sync {
    fn put_object(&self, input: crate::aws_s3::PutObjectInput, reply: crate::scheduler::SalvoReply);
    fn get_object(&self, input: crate::aws_s3::GetObjectInput, reply: crate::scheduler::SalvoReply);
}

pub trait __Stateful_S3_: Send {
    fn put_object(&mut self, input: crate::aws_s3::PutObjectInput, reply: crate::scheduler::SalvoReply);
    fn get_object(&mut self, input: crate::aws_s3::GetObjectInput, reply: crate::scheduler::SalvoReply);
}

pub struct S3 {
    inner: __Inner_S3_,
}

pub enum __Inner_S3_ {
    Shared(std::sync::Arc<dyn __Stateless_S3_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_S3_>>),
}

impl Clone for S3 {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_S3_::Shared(h) => __Inner_S3_::Shared(h.clone()),
            __Inner_S3_::Locked(h) => __Inner_S3_::Locked(h.clone()),
        } }
    }
}

impl S3 {
    pub fn shared<__H_: __Stateless_S3_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_S3_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_S3_>) -> Self {
        Self { inner: __Inner_S3_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_S3_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_S3_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_S3_>>) -> Self {
        Self { inner: __Inner_S3_::Locked(inner) }
    }
    pub fn put_object(&self, input: crate::aws_s3::PutObjectInput, reply: crate::scheduler::SalvoReply) {
        match &self.inner {
            __Inner_S3_::Shared(h) => h.put_object(input, reply),
            __Inner_S3_::Locked(h) => h.lock().unwrap().put_object(input, reply),
        }
    }
    pub fn get_object(&self, input: crate::aws_s3::GetObjectInput, reply: crate::scheduler::SalvoReply) {
        match &self.inner {
            __Inner_S3_::Shared(h) => h.get_object(input, reply),
            __Inner_S3_::Locked(h) => h.lock().unwrap().get_object(input, reply),
        }
    }
}
crate::lent::lent_by_clone!([] S3);

pub trait __Stateless_S3Calls_: Send + Sync {
    fn calls(&self) -> Vec<String>;
}

pub trait __Stateful_S3Calls_: Send {
    fn calls(&mut self) -> Vec<String>;
}

pub struct S3Calls {
    inner: __Inner_S3Calls_,
}

pub enum __Inner_S3Calls_ {
    Shared(std::sync::Arc<dyn __Stateless_S3Calls_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_S3Calls_>>),
}

impl Clone for S3Calls {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_S3Calls_::Shared(h) => __Inner_S3Calls_::Shared(h.clone()),
            __Inner_S3Calls_::Locked(h) => __Inner_S3Calls_::Locked(h.clone()),
        } }
    }
}

impl S3Calls {
    pub fn shared<__H_: __Stateless_S3Calls_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_S3Calls_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_S3Calls_>) -> Self {
        Self { inner: __Inner_S3Calls_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_S3Calls_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_S3Calls_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_S3Calls_>>) -> Self {
        Self { inner: __Inner_S3Calls_::Locked(inner) }
    }
    pub fn calls(&self) -> Vec<String> {
        match &self.inner {
            __Inner_S3Calls_::Shared(h) => h.calls(),
            __Inner_S3Calls_::Locked(h) => h.lock().unwrap().calls(),
        }
    }
}
crate::lent::lent_by_clone!([] S3Calls);

pub struct FakeS3 {
    __dep0_: crate::std_stream::Streams,
    recorded: Vec<String>,
}
crate::lent::lent_by_ref!([] FakeS3);

impl FakeS3 {
    pub fn new(__dep0_: crate::std_stream::Streams) -> Self {
        Self {
            __dep0_,
            recorded: vec![]
        }
    }
}

impl crate::aws_s3::__Stateful_S3_ for FakeS3 {
    fn put_object(&mut self, input: crate::aws_s3::PutObjectInput, reply: crate::scheduler::SalvoReply) {
        crate::std_core_list::add_platform_::<String>(&mut self.recorded, String::from("put_object"));
        let mut r#unsized: bool = input.content_length.is_none();
        let mut closed: crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> = crate::aws_s3::PutObjectInput_close(&self.__dep0_, input);
        if matches!(closed, crate::std_core_result::Result::Err(_, ..)) {
            let mut closed_err = match closed { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            crate::std_core_checked::ignore::<crate::std_stream::StreamError>(closed_err);
        };
        if r#unsized {
            crate::scheduler::salvo_reply_wire::<crate::std_core_result::Result<crate::aws_s3::PutObjectOutput, crate::std_core_checked::Checked<crate::aws_s3::S3Failure>>>(reply, crate::std_core_result::Result::Err(crate::std_core_checked::checked::<crate::aws_s3::S3Failure>(crate::aws_s3::S3Failure::AwsError(crate::aws::AwsError { code: String::from("MissingContentLength"), message: String::from("S3 PutObject streams its body, so the input needs content_length: the body's length in bytes") })), crate::trace::Trace::none()));
            return;
        };
        crate::scheduler::salvo_reply_wire::<crate::std_core_result::Result<crate::aws_s3::PutObjectOutput, crate::std_core_checked::Checked<crate::aws_s3::S3Failure>>>(reply, crate::std_core_result::Result::Ok(crate::aws_s3::PutObjectOutput { expiration: None, e_tag: None, checksum_crc32: None, checksum_crc32_c: None, checksum_crc64_nvme: None, checksum_sha1: None, checksum_sha256: None, checksum_sha512: None, checksum_md5: None, checksum_xxhash64: None, checksum_xxhash3: None, checksum_xxhash128: None, checksum_type: None, server_side_encryption: None, version_id: None, sse_customer_algorithm: None, sse_customer_key_md5: None, ssekms_key_id: None, ssekms_encryption_context: None, bucket_key_enabled: None, size: None, request_charged: None }));
    }
    fn get_object(&mut self, input: crate::aws_s3::GetObjectInput, reply: crate::scheduler::SalvoReply) {
        crate::std_core_list::add_platform_::<String>(&mut self.recorded, String::from("get_object"));
        (reply).send(std::boxed::Box::<crate::std_core_result::Result<crate::aws_s3::GetObjectOutput, crate::std_core_checked::Checked<crate::aws_s3::S3Failure>>>::new(crate::std_core_result::Result::Ok(crate::aws_s3::GetObjectOutput { body: self.__dep0_.from_bytes(crate::std_core_bytes::bytes_of(crate::lent::SalvoArray(vec![]))), delete_marker: None, accept_ranges: None, expiration: None, restore: None, last_modified: None, content_length: None, e_tag: None, checksum_crc32: None, checksum_crc32_c: None, checksum_crc64_nvme: None, checksum_sha1: None, checksum_sha256: None, checksum_sha512: None, checksum_md5: None, checksum_xxhash64: None, checksum_xxhash3: None, checksum_xxhash128: None, checksum_type: None, missing_meta: None, version_id: None, cache_control: None, content_disposition: None, content_encoding: None, content_language: None, content_range: None, content_type: None, website_redirect_location: None, server_side_encryption: None, metadata: None, sse_customer_algorithm: None, sse_customer_key_md5: None, ssekms_key_id: None, bucket_key_enabled: None, storage_class: None, request_charged: None, replication_status: None, parts_count: None, tag_count: None, object_lock_mode: None, object_lock_retain_until_date: None, object_lock_legal_hold_status: None, object_lock_event_hold: None, object_lock_event_hold_duration_days: None, object_lock_event_hold_duration_years: None })));
    }
}

impl crate::aws_s3::__Stateful_S3Calls_ for FakeS3 {
    fn calls(&mut self) -> Vec<String> {
        return (self.recorded).clone();
    }
}
