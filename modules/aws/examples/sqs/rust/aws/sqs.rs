use crate::aws::AwsError;
use crate::std_core_bytes::Bytes;
use crate::std_core_checked::Checked;
use crate::std_core_map::Map;
use crate::std_core_list::add_platform_;


#[derive(Clone, Debug, PartialEq)]
pub struct CreateQueueInput {
    pub queue_name: String,
    pub attributes: Option<crate::std_core_map::Map<String, String>>,
    pub tags: Option<crate::std_core_map::Map<String, String>>,
}
crate::lent::lent_by_clone!([] CreateQueueInput);

#[derive(Clone, Debug, PartialEq)]
pub struct CreateQueueOutput {
    pub queue_url: Option<String>,
}
crate::lent::lent_by_clone!([] CreateQueueOutput);

impl crate::wire::__Wire_ for CreateQueueOutput {
    fn __name_() -> String {
        "CreateQueueOutput§aws.sqs".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.queue_url, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            queue_url: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetQueueUrlInput {
    pub queue_name: String,
    pub queue_owner_aws_account_id: Option<String>,
}
crate::lent::lent_by_clone!([] GetQueueUrlInput);

impl crate::wire::__Wire_ for GetQueueUrlInput {
    fn __name_() -> String {
        "GetQueueUrlInput§aws.sqs".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.queue_name, out);
        crate::wire::__Wire_::__enc_(&self.queue_owner_aws_account_id, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            queue_name: crate::wire::__Wire_::__dec_(r)?,
            queue_owner_aws_account_id: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetQueueUrlOutput {
    pub queue_url: Option<String>,
}
crate::lent::lent_by_clone!([] GetQueueUrlOutput);

impl crate::wire::__Wire_ for GetQueueUrlOutput {
    fn __name_() -> String {
        "GetQueueUrlOutput§aws.sqs".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.queue_url, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            queue_url: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SendMessageInput {
    pub queue_url: String,
    pub message_body: String,
    pub delay_seconds: Option<i32>,
    pub message_attributes: Option<crate::std_core_map::Map<String, crate::aws_sqs::MessageAttributeValue>>,
    pub message_system_attributes: Option<crate::std_core_map::Map<String, crate::aws_sqs::MessageSystemAttributeValue>>,
    pub message_deduplication_id: Option<String>,
    pub message_group_id: Option<String>,
}
crate::lent::lent_by_clone!([] SendMessageInput);

#[derive(Clone, Debug, PartialEq)]
pub struct MessageAttributeValue {
    pub string_value: Option<String>,
    pub binary_value: Option<crate::std_core_bytes::Bytes>,
    pub string_list_values: Option<Vec<String>>,
    pub binary_list_values: Option<Vec<crate::std_core_bytes::Bytes>>,
    pub data_type: String,
}
crate::lent::lent_by_clone!([] MessageAttributeValue);

impl crate::wire::__Wire_ for MessageAttributeValue {
    fn __name_() -> String {
        "MessageAttributeValue§aws.sqs".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.string_value, out);
        crate::wire::__Wire_::__enc_(&self.binary_value, out);
        crate::wire::__Wire_::__enc_(&self.string_list_values, out);
        crate::wire::__Wire_::__enc_(&self.binary_list_values, out);
        crate::wire::__Wire_::__enc_(&self.data_type, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            string_value: crate::wire::__Wire_::__dec_(r)?,
            binary_value: crate::wire::__Wire_::__dec_(r)?,
            string_list_values: crate::wire::__Wire_::__dec_(r)?,
            binary_list_values: crate::wire::__Wire_::__dec_(r)?,
            data_type: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MessageSystemAttributeValue {
    pub string_value: Option<String>,
    pub binary_value: Option<crate::std_core_bytes::Bytes>,
    pub string_list_values: Option<Vec<String>>,
    pub binary_list_values: Option<Vec<crate::std_core_bytes::Bytes>>,
    pub data_type: String,
}
crate::lent::lent_by_clone!([] MessageSystemAttributeValue);

impl crate::wire::__Wire_ for MessageSystemAttributeValue {
    fn __name_() -> String {
        "MessageSystemAttributeValue§aws.sqs".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.string_value, out);
        crate::wire::__Wire_::__enc_(&self.binary_value, out);
        crate::wire::__Wire_::__enc_(&self.string_list_values, out);
        crate::wire::__Wire_::__enc_(&self.binary_list_values, out);
        crate::wire::__Wire_::__enc_(&self.data_type, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            string_value: crate::wire::__Wire_::__dec_(r)?,
            binary_value: crate::wire::__Wire_::__dec_(r)?,
            string_list_values: crate::wire::__Wire_::__dec_(r)?,
            binary_list_values: crate::wire::__Wire_::__dec_(r)?,
            data_type: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SendMessageOutput {
    pub md5_of_message_body: Option<String>,
    pub md5_of_message_attributes: Option<String>,
    pub md5_of_message_system_attributes: Option<String>,
    pub message_id: Option<String>,
    pub sequence_number: Option<String>,
}
crate::lent::lent_by_clone!([] SendMessageOutput);

impl crate::wire::__Wire_ for SendMessageOutput {
    fn __name_() -> String {
        "SendMessageOutput§aws.sqs".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.md5_of_message_body, out);
        crate::wire::__Wire_::__enc_(&self.md5_of_message_attributes, out);
        crate::wire::__Wire_::__enc_(&self.md5_of_message_system_attributes, out);
        crate::wire::__Wire_::__enc_(&self.message_id, out);
        crate::wire::__Wire_::__enc_(&self.sequence_number, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            md5_of_message_body: crate::wire::__Wire_::__dec_(r)?,
            md5_of_message_attributes: crate::wire::__Wire_::__dec_(r)?,
            md5_of_message_system_attributes: crate::wire::__Wire_::__dec_(r)?,
            message_id: crate::wire::__Wire_::__dec_(r)?,
            sequence_number: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReceiveMessageInput {
    pub queue_url: String,
    pub attribute_names: Option<Vec<String>>,
    pub message_system_attribute_names: Option<Vec<String>>,
    pub message_attribute_names: Option<Vec<String>>,
    pub max_number_of_messages: Option<i32>,
    pub visibility_timeout: Option<i32>,
    pub wait_time_seconds: Option<i32>,
    pub receive_request_attempt_id: Option<String>,
}
crate::lent::lent_by_clone!([] ReceiveMessageInput);

impl crate::wire::__Wire_ for ReceiveMessageInput {
    fn __name_() -> String {
        "ReceiveMessageInput§aws.sqs".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.queue_url, out);
        crate::wire::__Wire_::__enc_(&self.attribute_names, out);
        crate::wire::__Wire_::__enc_(&self.message_system_attribute_names, out);
        crate::wire::__Wire_::__enc_(&self.message_attribute_names, out);
        crate::wire::__Wire_::__enc_(&self.max_number_of_messages, out);
        crate::wire::__Wire_::__enc_(&self.visibility_timeout, out);
        crate::wire::__Wire_::__enc_(&self.wait_time_seconds, out);
        crate::wire::__Wire_::__enc_(&self.receive_request_attempt_id, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            queue_url: crate::wire::__Wire_::__dec_(r)?,
            attribute_names: crate::wire::__Wire_::__dec_(r)?,
            message_system_attribute_names: crate::wire::__Wire_::__dec_(r)?,
            message_attribute_names: crate::wire::__Wire_::__dec_(r)?,
            max_number_of_messages: crate::wire::__Wire_::__dec_(r)?,
            visibility_timeout: crate::wire::__Wire_::__dec_(r)?,
            wait_time_seconds: crate::wire::__Wire_::__dec_(r)?,
            receive_request_attempt_id: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReceiveMessageOutput {
    pub messages: Option<Vec<crate::aws_sqs::Message>>,
}
crate::lent::lent_by_clone!([] ReceiveMessageOutput);

#[derive(Clone, Debug, PartialEq)]
pub struct Message {
    pub message_id: Option<String>,
    pub receipt_handle: Option<String>,
    pub md5_of_body: Option<String>,
    pub body: Option<String>,
    pub attributes: Option<crate::std_core_map::Map<String, String>>,
    pub md5_of_message_attributes: Option<String>,
    pub message_attributes: Option<crate::std_core_map::Map<String, crate::aws_sqs::MessageAttributeValue>>,
}
crate::lent::lent_by_clone!([] Message);

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteMessageInput {
    pub queue_url: String,
    pub receipt_handle: String,
}
crate::lent::lent_by_clone!([] DeleteMessageInput);

impl crate::wire::__Wire_ for DeleteMessageInput {
    fn __name_() -> String {
        "DeleteMessageInput§aws.sqs".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.queue_url, out);
        crate::wire::__Wire_::__enc_(&self.receipt_handle, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            queue_url: crate::wire::__Wire_::__dec_(r)?,
            receipt_handle: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteQueueInput {
    pub queue_url: String,
}
crate::lent::lent_by_clone!([] DeleteQueueInput);

impl crate::wire::__Wire_ for DeleteQueueInput {
    fn __name_() -> String {
        "DeleteQueueInput§aws.sqs".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.queue_url, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            queue_url: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SqsError {
    pub code: String,
    pub message: String,
    pub status: i32,
    pub request_id: Option<String>,
}
crate::lent::lent_by_clone!([] SqsError);

impl crate::wire::__Wire_ for SqsError {
    fn __name_() -> String {
        "SqsError§aws.sqs".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.code, out);
        crate::wire::__Wire_::__enc_(&self.message, out);
        crate::wire::__Wire_::__enc_(&self.status, out);
        crate::wire::__Wire_::__enc_(&self.request_id, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            code: crate::wire::__Wire_::__dec_(r)?,
            message: crate::wire::__Wire_::__dec_(r)?,
            status: crate::wire::__Wire_::__dec_(r)?,
            request_id: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SqsFailure {
    SqsError(crate::aws_sqs::SqsError),
    AwsError(crate::aws::AwsError),
}
crate::lent::lent_by_clone!([] SqsFailure);

impl crate::wire::__Wire_ for SqsFailure {
    fn __arm_(&self) -> Option<String> {
        Some(match self {
            SqsFailure::SqsError(_) => "SqsError",
            SqsFailure::AwsError(_) => "AwsError",
        }.to_string())
    }
    fn __name_() -> String {
        "SqsFailure§aws.sqs".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            SqsFailure::SqsError(v) => {
                crate::wire::__enc_name_("SqsError", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            SqsFailure::AwsError(v) => {
                crate::wire::__enc_name_("AwsError", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "SqsError" => Some(SqsFailure::SqsError(crate::wire::__Wire_::__dec_(r)?)),
            "AwsError" => Some(SqsFailure::AwsError(crate::wire::__Wire_::__dec_(r)?)),
            _ => None,
        }
    }
}

/// Factories for the host: one per arm of the union [platform-factory].
impl SqsFailure {
    pub fn sqs_error(value: crate::aws_sqs::SqsError) -> Self {
        crate::aws_sqs::SqsFailure::SqsError(value)
    }
    pub fn aws_error(value: crate::aws::AwsError) -> Self {
        crate::aws_sqs::SqsFailure::AwsError(value)
    }
}

pub trait __Stateless_Sqs_: Send + Sync {
    fn create_queue(&self, input: crate::aws_sqs::CreateQueueInput, reply: crate::scheduler::SalvoReply);
    fn get_queue_url(&self, input: crate::aws_sqs::GetQueueUrlInput, reply: crate::scheduler::SalvoReply);
    fn send_message(&self, input: crate::aws_sqs::SendMessageInput, reply: crate::scheduler::SalvoReply);
    fn receive_message(&self, input: crate::aws_sqs::ReceiveMessageInput, reply: crate::scheduler::SalvoReply);
    fn delete_message(&self, input: crate::aws_sqs::DeleteMessageInput, reply: crate::scheduler::SalvoReply);
    fn delete_queue(&self, input: crate::aws_sqs::DeleteQueueInput, reply: crate::scheduler::SalvoReply);
}

pub trait __Stateful_Sqs_: Send {
    fn create_queue(&mut self, input: crate::aws_sqs::CreateQueueInput, reply: crate::scheduler::SalvoReply);
    fn get_queue_url(&mut self, input: crate::aws_sqs::GetQueueUrlInput, reply: crate::scheduler::SalvoReply);
    fn send_message(&mut self, input: crate::aws_sqs::SendMessageInput, reply: crate::scheduler::SalvoReply);
    fn receive_message(&mut self, input: crate::aws_sqs::ReceiveMessageInput, reply: crate::scheduler::SalvoReply);
    fn delete_message(&mut self, input: crate::aws_sqs::DeleteMessageInput, reply: crate::scheduler::SalvoReply);
    fn delete_queue(&mut self, input: crate::aws_sqs::DeleteQueueInput, reply: crate::scheduler::SalvoReply);
}

pub struct Sqs {
    inner: __Inner_Sqs_,
}

pub enum __Inner_Sqs_ {
    Shared(std::sync::Arc<dyn __Stateless_Sqs_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_Sqs_>>),
}

impl Clone for Sqs {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_Sqs_::Shared(h) => __Inner_Sqs_::Shared(h.clone()),
            __Inner_Sqs_::Locked(h) => __Inner_Sqs_::Locked(h.clone()),
        } }
    }
}

impl Sqs {
    pub fn shared<__H_: __Stateless_Sqs_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Sqs_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_Sqs_>) -> Self {
        Self { inner: __Inner_Sqs_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_Sqs_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Sqs_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_Sqs_>>) -> Self {
        Self { inner: __Inner_Sqs_::Locked(inner) }
    }
    pub fn create_queue(&self, input: crate::aws_sqs::CreateQueueInput, reply: crate::scheduler::SalvoReply) {
        match &self.inner {
            __Inner_Sqs_::Shared(h) => h.create_queue(input, reply),
            __Inner_Sqs_::Locked(h) => h.lock().unwrap().create_queue(input, reply),
        }
    }
    pub fn get_queue_url(&self, input: crate::aws_sqs::GetQueueUrlInput, reply: crate::scheduler::SalvoReply) {
        match &self.inner {
            __Inner_Sqs_::Shared(h) => h.get_queue_url(input, reply),
            __Inner_Sqs_::Locked(h) => h.lock().unwrap().get_queue_url(input, reply),
        }
    }
    pub fn send_message(&self, input: crate::aws_sqs::SendMessageInput, reply: crate::scheduler::SalvoReply) {
        match &self.inner {
            __Inner_Sqs_::Shared(h) => h.send_message(input, reply),
            __Inner_Sqs_::Locked(h) => h.lock().unwrap().send_message(input, reply),
        }
    }
    pub fn receive_message(&self, input: crate::aws_sqs::ReceiveMessageInput, reply: crate::scheduler::SalvoReply) {
        match &self.inner {
            __Inner_Sqs_::Shared(h) => h.receive_message(input, reply),
            __Inner_Sqs_::Locked(h) => h.lock().unwrap().receive_message(input, reply),
        }
    }
    pub fn delete_message(&self, input: crate::aws_sqs::DeleteMessageInput, reply: crate::scheduler::SalvoReply) {
        match &self.inner {
            __Inner_Sqs_::Shared(h) => h.delete_message(input, reply),
            __Inner_Sqs_::Locked(h) => h.lock().unwrap().delete_message(input, reply),
        }
    }
    pub fn delete_queue(&self, input: crate::aws_sqs::DeleteQueueInput, reply: crate::scheduler::SalvoReply) {
        match &self.inner {
            __Inner_Sqs_::Shared(h) => h.delete_queue(input, reply),
            __Inner_Sqs_::Locked(h) => h.lock().unwrap().delete_queue(input, reply),
        }
    }
}
crate::lent::lent_by_clone!([] Sqs);

pub trait __Stateless_SqsCalls_: Send + Sync {
    fn calls(&self) -> Vec<String>;
}

pub trait __Stateful_SqsCalls_: Send {
    fn calls(&mut self) -> Vec<String>;
}

pub struct SqsCalls {
    inner: __Inner_SqsCalls_,
}

pub enum __Inner_SqsCalls_ {
    Shared(std::sync::Arc<dyn __Stateless_SqsCalls_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_SqsCalls_>>),
}

impl Clone for SqsCalls {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_SqsCalls_::Shared(h) => __Inner_SqsCalls_::Shared(h.clone()),
            __Inner_SqsCalls_::Locked(h) => __Inner_SqsCalls_::Locked(h.clone()),
        } }
    }
}

impl SqsCalls {
    pub fn shared<__H_: __Stateless_SqsCalls_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_SqsCalls_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_SqsCalls_>) -> Self {
        Self { inner: __Inner_SqsCalls_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_SqsCalls_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_SqsCalls_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_SqsCalls_>>) -> Self {
        Self { inner: __Inner_SqsCalls_::Locked(inner) }
    }
    pub fn calls(&self) -> Vec<String> {
        match &self.inner {
            __Inner_SqsCalls_::Shared(h) => h.calls(),
            __Inner_SqsCalls_::Locked(h) => h.lock().unwrap().calls(),
        }
    }
}
crate::lent::lent_by_clone!([] SqsCalls);

pub struct FakeSqs {
    recorded: Vec<String>,
}
crate::lent::lent_by_ref!([] FakeSqs);

impl FakeSqs {
    pub fn new() -> Self {
        Self {
            recorded: vec![]
        }
    }
}

impl crate::aws_sqs::__Stateful_Sqs_ for FakeSqs {
    fn create_queue(&mut self, input: crate::aws_sqs::CreateQueueInput, reply: crate::scheduler::SalvoReply) {
        crate::std_core_list::add_platform_::<String>(&mut self.recorded, String::from("create_queue"));
        crate::scheduler::salvo_reply_wire::<crate::std_core_result::Result<crate::aws_sqs::CreateQueueOutput, crate::std_core_checked::Checked<crate::aws_sqs::SqsFailure>>>(reply, crate::std_core_result::Result::Ok(crate::aws_sqs::CreateQueueOutput { queue_url: None }));
    }
    fn get_queue_url(&mut self, input: crate::aws_sqs::GetQueueUrlInput, reply: crate::scheduler::SalvoReply) {
        crate::std_core_list::add_platform_::<String>(&mut self.recorded, String::from("get_queue_url"));
        crate::scheduler::salvo_reply_wire::<crate::std_core_result::Result<crate::aws_sqs::GetQueueUrlOutput, crate::std_core_checked::Checked<crate::aws_sqs::SqsFailure>>>(reply, crate::std_core_result::Result::Ok(crate::aws_sqs::GetQueueUrlOutput { queue_url: None }));
    }
    fn send_message(&mut self, input: crate::aws_sqs::SendMessageInput, reply: crate::scheduler::SalvoReply) {
        crate::std_core_list::add_platform_::<String>(&mut self.recorded, String::from("send_message"));
        crate::scheduler::salvo_reply_wire::<crate::std_core_result::Result<crate::aws_sqs::SendMessageOutput, crate::std_core_checked::Checked<crate::aws_sqs::SqsFailure>>>(reply, crate::std_core_result::Result::Ok(crate::aws_sqs::SendMessageOutput { md5_of_message_body: None, md5_of_message_attributes: None, md5_of_message_system_attributes: None, message_id: None, sequence_number: None }));
    }
    fn receive_message(&mut self, input: crate::aws_sqs::ReceiveMessageInput, reply: crate::scheduler::SalvoReply) {
        crate::std_core_list::add_platform_::<String>(&mut self.recorded, String::from("receive_message"));
        (reply).send(std::boxed::Box::<crate::std_core_result::Result<crate::aws_sqs::ReceiveMessageOutput, crate::std_core_checked::Checked<crate::aws_sqs::SqsFailure>>>::new(crate::std_core_result::Result::Ok(crate::aws_sqs::ReceiveMessageOutput { messages: None })));
    }
    fn delete_message(&mut self, input: crate::aws_sqs::DeleteMessageInput, reply: crate::scheduler::SalvoReply) {
        crate::std_core_list::add_platform_::<String>(&mut self.recorded, String::from("delete_message"));
        crate::scheduler::salvo_reply_wire::<crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::aws_sqs::SqsFailure>>>(reply, crate::std_core_result::Result::Ok(()));
    }
    fn delete_queue(&mut self, input: crate::aws_sqs::DeleteQueueInput, reply: crate::scheduler::SalvoReply) {
        crate::std_core_list::add_platform_::<String>(&mut self.recorded, String::from("delete_queue"));
        crate::scheduler::salvo_reply_wire::<crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::aws_sqs::SqsFailure>>>(reply, crate::std_core_result::Result::Ok(()));
    }
}

impl crate::aws_sqs::__Stateful_SqsCalls_ for FakeSqs {
    fn calls(&mut self) -> Vec<String> {
        return (self.recorded).clone();
    }
}
