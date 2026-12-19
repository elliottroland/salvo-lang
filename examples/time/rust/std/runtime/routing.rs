use crate::std_runtime::Body;
use crate::std_core_bytes::Bytes;
use crate::std_runtime::Dyn;
use crate::std_runtime::Exported;
use crate::std_core_list::List_get_platform_;
use crate::std_core_list::List_new_empty;
use crate::std_core_map::Map;
use crate::std_core_map::MapKeyIter;
use crate::std_core_map::MapKeyIter_next;
use crate::std_core_map::Map_Mut_new_platform_;
use crate::std_core_map::Map_get_platform_;
use crate::std_runtime::Parker;
use crate::std_core_set::Set;
use crate::std_core_set::Set_Mut_new_platform_;
use crate::std_runtime::actor_pool;
use crate::std_runtime::answer;
use crate::std_core_map::contains_key_platform_;
use crate::std_core_set::contains_platform_;
use crate::std_runtime::current_pool;
use crate::std_runtime::deliver_remote;
use crate::std_runtime::drop_body_platform_;
use crate::std_runtime::identity_bits;
use crate::std_core_map::keys;
use crate::std_runtime::kill_actor;
use crate::std_runtime::mailbox_dead;
use crate::std_runtime::mailbox_queued;
use crate::std_runtime::mailbox_room;
use crate::std_runtime::mark_proxy;
use crate::std_runtime::mint_task_on;
use crate::std_core_compare::mix_hash;
use crate::std_runtime::new_pool_of;
use crate::std_runtime::park_nanos_platform_;
use crate::std_runtime::park_platform_;
use crate::std_core_map::put_platform_;
use crate::std_core_list::remove_at_platform_;
use crate::std_core_map::remove_platform_;
use crate::std_core_list::size_platform_;
use crate::std_runtime::spawn_inert;
use crate::std_runtime::this_parker_platform_;
use crate::std_runtime::token_to_actor;
use crate::std_runtime::token_to_waiter;
use crate::std_runtime::unpark_platform_;
use crate::std_runtime::waiter_pool;


pub fn __module_use0_() -> &'static std::sync::Arc<std::sync::Mutex<crate::std_runtime_routing::Routes>> {
    static CELL: std::sync::OnceLock<std::sync::Arc<std::sync::Mutex<crate::std_runtime_routing::Routes>>> = std::sync::OnceLock::new();
    CELL.get_or_init(|| std::sync::Arc::new(std::sync::Mutex::new(crate::std_runtime_routing::Routes::new())))
}

pub fn __module_use0_0_() -> &'static crate::std_runtime_routing::RouteTable {
    static CELL: std::sync::OnceLock<crate::std_runtime_routing::RouteTable> = std::sync::OnceLock::new();
    CELL.get_or_init(|| crate::std_runtime_routing::RouteTable::share_locked(crate::std_runtime_routing::__module_use0_().clone()))
}

pub fn decode_message_platform_(mut addr: i32, proto: &str, payload: &crate::std_core_bytes::Bytes) -> Option<crate::std_runtime::Dyn> {
    crate::platform_std_runtime_routing::decode_message(addr, proto, payload)
}

pub fn decode_waiter_answer_platform_(mut wid: i32, payload: &crate::std_core_bytes::Bytes) -> Option<crate::std_runtime::Dyn> {
    crate::platform_std_runtime_routing::decode_waiter_answer(wid, payload)
}

pub fn decode_task_answer_platform_(mut key: i64, payload: &crate::std_core_bytes::Bytes) -> Option<crate::std_runtime::Dyn> {
    crate::platform_std_runtime_routing::decode_task_answer(key, payload)
}

pub fn raw_answer_platform_(mut payload: crate::std_core_bytes::Bytes) -> crate::std_runtime::Dyn {
    crate::platform_std_runtime_routing::raw_answer(payload)
}

pub fn control_message_platform_(mut sink: i32, mut from: i64, payload: &crate::std_core_bytes::Bytes) -> Option<crate::std_runtime::Dyn> {
    crate::platform_std_runtime_routing::control_message(sink, from, payload)
}

pub fn wire_out_platform_(mut from: i64, mut to: crate::std_core_bytes::Bytes, mut frame: crate::std_core_bytes::Bytes) {
    crate::platform_std_runtime_routing::wire_out(from, to, frame)
}

#[derive(Clone, Debug, PartialEq)]
pub struct MsgFrame {
    pub to: i64,
    pub actor: i64,
    pub bits: i64,
    pub from: i64,
    pub proto: String,
    pub payload: crate::std_core_bytes::Bytes,
}
crate::lent::lent_by_clone!([] MsgFrame);

impl crate::wire::__Wire_ for MsgFrame {
    fn __name_() -> String {
        "MsgFrame".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.to, out);
        crate::wire::__Wire_::__enc_(&self.actor, out);
        crate::wire::__Wire_::__enc_(&self.bits, out);
        crate::wire::__Wire_::__enc_(&self.from, out);
        crate::wire::__Wire_::__enc_(&self.proto, out);
        crate::wire::__Wire_::__enc_(&self.payload, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            to: crate::wire::__Wire_::__dec_(r)?,
            actor: crate::wire::__Wire_::__dec_(r)?,
            bits: crate::wire::__Wire_::__dec_(r)?,
            from: crate::wire::__Wire_::__dec_(r)?,
            proto: crate::wire::__Wire_::__dec_(r)?,
            payload: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AnswerFrame {
    pub to: i64,
    pub kind: i32,
    pub id: i64,
    pub slot: i64,
    pub bits: i64,
    pub payload: crate::std_core_bytes::Bytes,
}
crate::lent::lent_by_clone!([] AnswerFrame);

impl crate::wire::__Wire_ for AnswerFrame {
    fn __name_() -> String {
        "AnswerFrame".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.to, out);
        crate::wire::__Wire_::__enc_(&self.kind, out);
        crate::wire::__Wire_::__enc_(&self.id, out);
        crate::wire::__Wire_::__enc_(&self.slot, out);
        crate::wire::__Wire_::__enc_(&self.bits, out);
        crate::wire::__Wire_::__enc_(&self.payload, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            to: crate::wire::__Wire_::__dec_(r)?,
            kind: crate::wire::__Wire_::__dec_(r)?,
            id: crate::wire::__Wire_::__dec_(r)?,
            slot: crate::wire::__Wire_::__dec_(r)?,
            bits: crate::wire::__Wire_::__dec_(r)?,
            payload: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GrantFrame {
    pub to: i64,
    pub host: i64,
    pub actor: i64,
    pub bits: i64,
    pub n: i32,
}
crate::lent::lent_by_clone!([] GrantFrame);

impl crate::wire::__Wire_ for GrantFrame {
    fn __name_() -> String {
        "GrantFrame".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.to, out);
        crate::wire::__Wire_::__enc_(&self.host, out);
        crate::wire::__Wire_::__enc_(&self.actor, out);
        crate::wire::__Wire_::__enc_(&self.bits, out);
        crate::wire::__Wire_::__enc_(&self.n, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            to: crate::wire::__Wire_::__dec_(r)?,
            host: crate::wire::__Wire_::__dec_(r)?,
            actor: crate::wire::__Wire_::__dec_(r)?,
            bits: crate::wire::__Wire_::__dec_(r)?,
            n: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct OpenFrame {
    pub to: i64,
    pub actor: i64,
    pub bits: i64,
    pub from: i64,
}
crate::lent::lent_by_clone!([] OpenFrame);

impl crate::wire::__Wire_ for OpenFrame {
    fn __name_() -> String {
        "OpenFrame".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.to, out);
        crate::wire::__Wire_::__enc_(&self.actor, out);
        crate::wire::__Wire_::__enc_(&self.bits, out);
        crate::wire::__Wire_::__enc_(&self.from, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            to: crate::wire::__Wire_::__dec_(r)?,
            actor: crate::wire::__Wire_::__dec_(r)?,
            bits: crate::wire::__Wire_::__dec_(r)?,
            from: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ControlFrame {
    pub to: i64,
    pub from: i64,
    pub channel: String,
    pub payload: crate::std_core_bytes::Bytes,
}
crate::lent::lent_by_clone!([] ControlFrame);

impl crate::wire::__Wire_ for ControlFrame {
    fn __name_() -> String {
        "ControlFrame".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.to, out);
        crate::wire::__Wire_::__enc_(&self.from, out);
        crate::wire::__Wire_::__enc_(&self.channel, out);
        crate::wire::__Wire_::__enc_(&self.payload, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            to: crate::wire::__Wire_::__dec_(r)?,
            from: crate::wire::__Wire_::__dec_(r)?,
            channel: crate::wire::__Wire_::__dec_(r)?,
            payload: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Frame {
    MsgFrame(crate::std_runtime_routing::MsgFrame),
    AnswerFrame(crate::std_runtime_routing::AnswerFrame),
    GrantFrame(crate::std_runtime_routing::GrantFrame),
    OpenFrame(crate::std_runtime_routing::OpenFrame),
    ControlFrame(crate::std_runtime_routing::ControlFrame),
}
crate::lent::lent_by_clone!([] Frame);

impl crate::wire::__Wire_ for Frame {
    fn __arm_(&self) -> Option<String> {
        Some(match self {
            Frame::MsgFrame(_) => "MsgFrame",
            Frame::AnswerFrame(_) => "AnswerFrame",
            Frame::GrantFrame(_) => "GrantFrame",
            Frame::OpenFrame(_) => "OpenFrame",
            Frame::ControlFrame(_) => "ControlFrame",
        }.to_string())
    }
    fn __name_() -> String {
        "Frame".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            Frame::MsgFrame(v) => {
                crate::wire::__enc_name_("MsgFrame", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            Frame::AnswerFrame(v) => {
                crate::wire::__enc_name_("AnswerFrame", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            Frame::GrantFrame(v) => {
                crate::wire::__enc_name_("GrantFrame", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            Frame::OpenFrame(v) => {
                crate::wire::__enc_name_("OpenFrame", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            Frame::ControlFrame(v) => {
                crate::wire::__enc_name_("ControlFrame", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "MsgFrame" => Some(Frame::MsgFrame(crate::wire::__Wire_::__dec_(r)?)),
            "AnswerFrame" => Some(Frame::AnswerFrame(crate::wire::__Wire_::__dec_(r)?)),
            "GrantFrame" => Some(Frame::GrantFrame(crate::wire::__Wire_::__dec_(r)?)),
            "OpenFrame" => Some(Frame::OpenFrame(crate::wire::__Wire_::__dec_(r)?)),
            "ControlFrame" => Some(Frame::ControlFrame(crate::wire::__Wire_::__dec_(r)?)),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RemoteRef {
    pub node: i64,
    pub actor: i64,
    pub bits: i64,
}
crate::lent::lent_by_clone!([] RemoteRef);

impl crate::wire::__Wire_ for RemoteRef {
    fn __name_() -> String {
        "RemoteRef".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.node, out);
        crate::wire::__Wire_::__enc_(&self.actor, out);
        crate::wire::__Wire_::__enc_(&self.bits, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            node: crate::wire::__Wire_::__dec_(r)?,
            actor: crate::wire::__Wire_::__dec_(r)?,
            bits: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReplyParts {
    pub node: i64,
    pub kind: i32,
    pub id: i64,
    pub slot: i64,
    pub bits: i64,
}
crate::lent::lent_by_clone!([] ReplyParts);

impl crate::wire::__Wire_ for ReplyParts {
    fn __name_() -> String {
        "ReplyParts".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.node, out);
        crate::wire::__Wire_::__enc_(&self.kind, out);
        crate::wire::__Wire_::__enc_(&self.id, out);
        crate::wire::__Wire_::__enc_(&self.slot, out);
        crate::wire::__Wire_::__enc_(&self.bits, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            node: crate::wire::__Wire_::__dec_(r)?,
            kind: crate::wire::__Wire_::__dec_(r)?,
            id: crate::wire::__Wire_::__dec_(r)?,
            slot: crate::wire::__Wire_::__dec_(r)?,
            bits: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ControlKey {
    pub node: i64,
    pub channel: String,
}
crate::lent::lent_by_clone!([] ControlKey);

impl crate::wire::__Wire_ for ControlKey {
    fn __name_() -> String {
        "ControlKey".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.node, out);
        crate::wire::__Wire_::__enc_(&self.channel, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            node: crate::wire::__Wire_::__dec_(r)?,
            channel: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Parked {
    pub from: i64,
    pub to: i64,
    pub frame: crate::std_core_bytes::Bytes,
}
crate::lent::lent_by_clone!([] Parked);

impl crate::wire::__Wire_ for Parked {
    fn __name_() -> String {
        "Parked".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.from, out);
        crate::wire::__Wire_::__enc_(&self.to, out);
        crate::wire::__Wire_::__enc_(&self.frame, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            from: crate::wire::__Wire_::__dec_(r)?,
            to: crate::wire::__Wire_::__dec_(r)?,
            frame: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Staged {
    pub from: i64,
    pub to: crate::std_core_bytes::Bytes,
    pub frame: crate::std_core_bytes::Bytes,
}
crate::lent::lent_by_clone!([] Staged);

impl crate::wire::__Wire_ for Staged {
    fn __name_() -> String {
        "Staged".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.from, out);
        crate::wire::__Wire_::__enc_(&self.to, out);
        crate::wire::__Wire_::__enc_(&self.frame, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            from: crate::wire::__Wire_::__dec_(r)?,
            to: crate::wire::__Wire_::__dec_(r)?,
            frame: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub struct ExportedTask {
    pub pool: i32,
    pub body: crate::std_runtime::Body,
}
crate::lent::lent_by_ref!([] ExportedTask);

impl std::fmt::Debug for ExportedTask {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ExportedTask")
            .field("pool", &self.pool)
            .field("body", &"<opaque>")
            .finish()
    }
}

pub fn drop_exported_task(mut t: crate::std_runtime_routing::ExportedTask) {
    let mut __destructured__1_: crate::std_runtime_routing::ExportedTask = t;
    let mut pool: i32 = __destructured__1_.pool;
    let mut body: crate::std_runtime::Body = __destructured__1_.body;
    crate::std_runtime::drop_body_platform_(body);
}

#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub idx: i32,
}
crate::lent::lent_by_clone!([] Found);

impl crate::wire::__Wire_ for Found {
    fn __name_() -> String {
        "Found§std.runtime.routing".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.idx, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            idx: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MakeProxy {
}
crate::lent::lent_by_clone!([] MakeProxy);

impl crate::wire::__Wire_ for MakeProxy {
    fn __name_() -> String {
        "MakeProxy".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MakeDead {
}
crate::lent::lent_by_clone!([] MakeDead);

impl crate::wire::__Wire_ for MakeDead {
    fn __name_() -> String {
        "MakeDead".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Import {
    Found(crate::std_runtime_routing::Found),
    MakeProxy(crate::std_runtime_routing::MakeProxy),
    MakeDead(crate::std_runtime_routing::MakeDead),
}
crate::lent::lent_by_clone!([] Import);

impl crate::wire::__Wire_ for Import {
    fn __arm_(&self) -> Option<String> {
        Some(match self {
            Import::Found(_) => "Found",
            Import::MakeProxy(_) => "MakeProxy",
            Import::MakeDead(_) => "MakeDead",
        }.to_string())
    }
    fn __name_() -> String {
        "Import".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            Import::Found(v) => {
                crate::wire::__enc_name_("Found", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            Import::MakeProxy(v) => {
                crate::wire::__enc_name_("MakeProxy", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            Import::MakeDead(v) => {
                crate::wire::__enc_name_("MakeDead", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "Found" => Some(Import::Found(crate::wire::__Wire_::__dec_(r)?)),
            "MakeProxy" => Some(Import::MakeProxy(crate::wire::__Wire_::__dec_(r)?)),
            "MakeDead" => Some(Import::MakeDead(crate::wire::__Wire_::__dec_(r)?)),
            _ => None,
        }
    }
}

pub trait __Stateless_RouteTable_: Send + Sync {
    fn node_of_pool(&self, pool: i32) -> i64;
    fn adopt_pool(&self, pool: i32, node: i64);
    fn add_node(&self) -> i64;
    fn hosts(&self, node: i64) -> bool;
    fn identity_of(&self, addr: i32, pool: i32) -> crate::std_runtime_routing::RemoteRef;
    fn find_import(&self, r: &crate::std_runtime_routing::RemoteRef, here: i64) -> crate::std_runtime_routing::Import;
    fn register_proxy(&self, r: crate::std_runtime_routing::RemoteRef, idx: i32, here: i64) -> i32;
    fn register_dead(&self, idx: i32) -> i32;
    fn is_proxy(&self, addr: i32) -> bool;
    fn proxy_ref(&self, addr: i32) -> Option<crate::std_runtime_routing::RemoteRef>;
    fn take_credit(&self, addr: i32, me: crate::std_runtime::Parker) -> i32;
    fn stage(&self, from: i64, to: i64, frame: crate::std_core_bytes::Bytes);
    fn grant(&self, addr: i32, pool: i32, from: i64, n: i32);
    fn take_outbox(&self) -> Vec<crate::std_runtime_routing::Staged>;
    fn add_route(&self, node: i64, at: crate::std_core_bytes::Bytes);
    fn set_outbound(&self, node: i64);
    fn has_outbound(&self, node: i64) -> bool;
    fn accepts(&self, to: i64, actor: i64, claimed: i64) -> bool;
    fn received(&self, idx: i32);
    fn credited(&self, r: crate::std_runtime_routing::RemoteRef, to: i64, n: i32) -> bool;
    fn held(&self, idx: i32) -> i32;
    fn put_task(&self, key: i64, t: crate::std_runtime_routing::ExportedTask);
    fn take_task(&self, key: i64) -> Option<crate::std_runtime_routing::ExportedTask>;
    fn watch_channel(&self, node: i64, channel: String, sink: i32);
    fn channel_sink(&self, node: i64, channel: &str) -> i32;
    fn set_protocols(&self, table: Vec<(String, String)>);
    fn protocols(&self) -> Vec<(String, String)>;
    fn set_peer(&self, node: i64, table: Vec<(String, String)>);
    fn peer_hash(&self, node: i64, protocol: &str) -> Option<String>;
    fn forget_node(&self, node: i64) -> Vec<i32>;
    fn credits_of(&self, addr: i32) -> Option<i32>;
    fn set_view(&self, group: i32, members: Vec<i32>);
    fn view_of(&self, group: i32) -> Vec<i32>;
    fn version_of(&self, group: i32) -> i64;
    fn bump(&self, group: i32);
    fn add_view_waiter(&self, group: i32, seen: i64, me: crate::std_runtime::Parker) -> i64;
    fn drop_view_waiter(&self, id: i64);
}

pub trait __Stateful_RouteTable_: Send {
    fn node_of_pool(&mut self, pool: i32) -> i64;
    fn adopt_pool(&mut self, pool: i32, node: i64);
    fn add_node(&mut self) -> i64;
    fn hosts(&mut self, node: i64) -> bool;
    fn identity_of(&mut self, addr: i32, pool: i32) -> crate::std_runtime_routing::RemoteRef;
    fn find_import(&mut self, r: &crate::std_runtime_routing::RemoteRef, here: i64) -> crate::std_runtime_routing::Import;
    fn register_proxy(&mut self, r: crate::std_runtime_routing::RemoteRef, idx: i32, here: i64) -> i32;
    fn register_dead(&mut self, idx: i32) -> i32;
    fn is_proxy(&mut self, addr: i32) -> bool;
    fn proxy_ref(&mut self, addr: i32) -> Option<crate::std_runtime_routing::RemoteRef>;
    fn take_credit(&mut self, addr: i32, me: crate::std_runtime::Parker) -> i32;
    fn stage(&mut self, from: i64, to: i64, frame: crate::std_core_bytes::Bytes);
    fn grant(&mut self, addr: i32, pool: i32, from: i64, n: i32);
    fn take_outbox(&mut self) -> Vec<crate::std_runtime_routing::Staged>;
    fn add_route(&mut self, node: i64, at: crate::std_core_bytes::Bytes);
    fn set_outbound(&mut self, node: i64);
    fn has_outbound(&mut self, node: i64) -> bool;
    fn accepts(&mut self, to: i64, actor: i64, claimed: i64) -> bool;
    fn received(&mut self, idx: i32);
    fn credited(&mut self, r: crate::std_runtime_routing::RemoteRef, to: i64, n: i32) -> bool;
    fn held(&mut self, idx: i32) -> i32;
    fn put_task(&mut self, key: i64, t: crate::std_runtime_routing::ExportedTask);
    fn take_task(&mut self, key: i64) -> Option<crate::std_runtime_routing::ExportedTask>;
    fn watch_channel(&mut self, node: i64, channel: String, sink: i32);
    fn channel_sink(&mut self, node: i64, channel: &str) -> i32;
    fn set_protocols(&mut self, table: Vec<(String, String)>);
    fn protocols(&mut self) -> Vec<(String, String)>;
    fn set_peer(&mut self, node: i64, table: Vec<(String, String)>);
    fn peer_hash(&mut self, node: i64, protocol: &str) -> Option<String>;
    fn forget_node(&mut self, node: i64) -> Vec<i32>;
    fn credits_of(&mut self, addr: i32) -> Option<i32>;
    fn set_view(&mut self, group: i32, members: Vec<i32>);
    fn view_of(&mut self, group: i32) -> Vec<i32>;
    fn version_of(&mut self, group: i32) -> i64;
    fn bump(&mut self, group: i32);
    fn add_view_waiter(&mut self, group: i32, seen: i64, me: crate::std_runtime::Parker) -> i64;
    fn drop_view_waiter(&mut self, id: i64);
}

pub struct RouteTable {
    inner: __Inner_RouteTable_,
}

pub enum __Inner_RouteTable_ {
    Shared(std::sync::Arc<dyn __Stateless_RouteTable_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_RouteTable_>>),
}

impl Clone for RouteTable {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_RouteTable_::Shared(h) => __Inner_RouteTable_::Shared(h.clone()),
            __Inner_RouteTable_::Locked(h) => __Inner_RouteTable_::Locked(h.clone()),
        } }
    }
}

impl RouteTable {
    pub fn shared<__H_: __Stateless_RouteTable_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_RouteTable_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_RouteTable_>) -> Self {
        Self { inner: __Inner_RouteTable_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_RouteTable_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_RouteTable_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_RouteTable_>>) -> Self {
        Self { inner: __Inner_RouteTable_::Locked(inner) }
    }
    pub fn node_of_pool(&self, pool: i32) -> i64 {
        match &self.inner {
            __Inner_RouteTable_::Shared(h) => h.node_of_pool(pool),
            __Inner_RouteTable_::Locked(h) => h.lock().unwrap().node_of_pool(pool),
        }
    }
    pub fn adopt_pool(&self, pool: i32, node: i64) {
        match &self.inner {
            __Inner_RouteTable_::Shared(h) => h.adopt_pool(pool, node),
            __Inner_RouteTable_::Locked(h) => h.lock().unwrap().adopt_pool(pool, node),
        }
    }
    pub fn add_node(&self) -> i64 {
        match &self.inner {
            __Inner_RouteTable_::Shared(h) => h.add_node(),
            __Inner_RouteTable_::Locked(h) => h.lock().unwrap().add_node(),
        }
    }
    pub fn hosts(&self, node: i64) -> bool {
        match &self.inner {
            __Inner_RouteTable_::Shared(h) => h.hosts(node),
            __Inner_RouteTable_::Locked(h) => h.lock().unwrap().hosts(node),
        }
    }
    pub fn identity_of(&self, addr: i32, pool: i32) -> crate::std_runtime_routing::RemoteRef {
        match &self.inner {
            __Inner_RouteTable_::Shared(h) => h.identity_of(addr, pool),
            __Inner_RouteTable_::Locked(h) => h.lock().unwrap().identity_of(addr, pool),
        }
    }
    pub fn find_import(&self, r: &crate::std_runtime_routing::RemoteRef, here: i64) -> crate::std_runtime_routing::Import {
        match &self.inner {
            __Inner_RouteTable_::Shared(h) => h.find_import(r, here),
            __Inner_RouteTable_::Locked(h) => h.lock().unwrap().find_import(r, here),
        }
    }
    pub fn register_proxy(&self, r: crate::std_runtime_routing::RemoteRef, idx: i32, here: i64) -> i32 {
        match &self.inner {
            __Inner_RouteTable_::Shared(h) => h.register_proxy(r, idx, here),
            __Inner_RouteTable_::Locked(h) => h.lock().unwrap().register_proxy(r, idx, here),
        }
    }
    pub fn register_dead(&self, idx: i32) -> i32 {
        match &self.inner {
            __Inner_RouteTable_::Shared(h) => h.register_dead(idx),
            __Inner_RouteTable_::Locked(h) => h.lock().unwrap().register_dead(idx),
        }
    }
    pub fn is_proxy(&self, addr: i32) -> bool {
        match &self.inner {
            __Inner_RouteTable_::Shared(h) => h.is_proxy(addr),
            __Inner_RouteTable_::Locked(h) => h.lock().unwrap().is_proxy(addr),
        }
    }
    pub fn proxy_ref(&self, addr: i32) -> Option<crate::std_runtime_routing::RemoteRef> {
        match &self.inner {
            __Inner_RouteTable_::Shared(h) => h.proxy_ref(addr),
            __Inner_RouteTable_::Locked(h) => h.lock().unwrap().proxy_ref(addr),
        }
    }
    pub fn take_credit(&self, addr: i32, me: crate::std_runtime::Parker) -> i32 {
        match &self.inner {
            __Inner_RouteTable_::Shared(h) => h.take_credit(addr, me),
            __Inner_RouteTable_::Locked(h) => h.lock().unwrap().take_credit(addr, me),
        }
    }
    pub fn stage(&self, from: i64, to: i64, frame: crate::std_core_bytes::Bytes) {
        match &self.inner {
            __Inner_RouteTable_::Shared(h) => h.stage(from, to, frame),
            __Inner_RouteTable_::Locked(h) => h.lock().unwrap().stage(from, to, frame),
        }
    }
    pub fn grant(&self, addr: i32, pool: i32, from: i64, n: i32) {
        match &self.inner {
            __Inner_RouteTable_::Shared(h) => h.grant(addr, pool, from, n),
            __Inner_RouteTable_::Locked(h) => h.lock().unwrap().grant(addr, pool, from, n),
        }
    }
    pub fn take_outbox(&self) -> Vec<crate::std_runtime_routing::Staged> {
        match &self.inner {
            __Inner_RouteTable_::Shared(h) => h.take_outbox(),
            __Inner_RouteTable_::Locked(h) => h.lock().unwrap().take_outbox(),
        }
    }
    pub fn add_route(&self, node: i64, at: crate::std_core_bytes::Bytes) {
        match &self.inner {
            __Inner_RouteTable_::Shared(h) => h.add_route(node, at),
            __Inner_RouteTable_::Locked(h) => h.lock().unwrap().add_route(node, at),
        }
    }
    pub fn set_outbound(&self, node: i64) {
        match &self.inner {
            __Inner_RouteTable_::Shared(h) => h.set_outbound(node),
            __Inner_RouteTable_::Locked(h) => h.lock().unwrap().set_outbound(node),
        }
    }
    pub fn has_outbound(&self, node: i64) -> bool {
        match &self.inner {
            __Inner_RouteTable_::Shared(h) => h.has_outbound(node),
            __Inner_RouteTable_::Locked(h) => h.lock().unwrap().has_outbound(node),
        }
    }
    pub fn accepts(&self, to: i64, actor: i64, claimed: i64) -> bool {
        match &self.inner {
            __Inner_RouteTable_::Shared(h) => h.accepts(to, actor, claimed),
            __Inner_RouteTable_::Locked(h) => h.lock().unwrap().accepts(to, actor, claimed),
        }
    }
    pub fn received(&self, idx: i32) {
        match &self.inner {
            __Inner_RouteTable_::Shared(h) => h.received(idx),
            __Inner_RouteTable_::Locked(h) => h.lock().unwrap().received(idx),
        }
    }
    pub fn credited(&self, r: crate::std_runtime_routing::RemoteRef, to: i64, n: i32) -> bool {
        match &self.inner {
            __Inner_RouteTable_::Shared(h) => h.credited(r, to, n),
            __Inner_RouteTable_::Locked(h) => h.lock().unwrap().credited(r, to, n),
        }
    }
    pub fn held(&self, idx: i32) -> i32 {
        match &self.inner {
            __Inner_RouteTable_::Shared(h) => h.held(idx),
            __Inner_RouteTable_::Locked(h) => h.lock().unwrap().held(idx),
        }
    }
    pub fn put_task(&self, key: i64, t: crate::std_runtime_routing::ExportedTask) {
        match &self.inner {
            __Inner_RouteTable_::Shared(h) => h.put_task(key, t),
            __Inner_RouteTable_::Locked(h) => h.lock().unwrap().put_task(key, t),
        }
    }
    pub fn take_task(&self, key: i64) -> Option<crate::std_runtime_routing::ExportedTask> {
        match &self.inner {
            __Inner_RouteTable_::Shared(h) => h.take_task(key),
            __Inner_RouteTable_::Locked(h) => h.lock().unwrap().take_task(key),
        }
    }
    pub fn watch_channel(&self, node: i64, channel: String, sink: i32) {
        match &self.inner {
            __Inner_RouteTable_::Shared(h) => h.watch_channel(node, channel, sink),
            __Inner_RouteTable_::Locked(h) => h.lock().unwrap().watch_channel(node, channel, sink),
        }
    }
    pub fn channel_sink(&self, node: i64, channel: &str) -> i32 {
        match &self.inner {
            __Inner_RouteTable_::Shared(h) => h.channel_sink(node, channel),
            __Inner_RouteTable_::Locked(h) => h.lock().unwrap().channel_sink(node, channel),
        }
    }
    pub fn set_protocols(&self, table: Vec<(String, String)>) {
        match &self.inner {
            __Inner_RouteTable_::Shared(h) => h.set_protocols(table),
            __Inner_RouteTable_::Locked(h) => h.lock().unwrap().set_protocols(table),
        }
    }
    pub fn protocols(&self) -> Vec<(String, String)> {
        match &self.inner {
            __Inner_RouteTable_::Shared(h) => h.protocols(),
            __Inner_RouteTable_::Locked(h) => h.lock().unwrap().protocols(),
        }
    }
    pub fn set_peer(&self, node: i64, table: Vec<(String, String)>) {
        match &self.inner {
            __Inner_RouteTable_::Shared(h) => h.set_peer(node, table),
            __Inner_RouteTable_::Locked(h) => h.lock().unwrap().set_peer(node, table),
        }
    }
    pub fn peer_hash(&self, node: i64, protocol: &str) -> Option<String> {
        match &self.inner {
            __Inner_RouteTable_::Shared(h) => h.peer_hash(node, protocol),
            __Inner_RouteTable_::Locked(h) => h.lock().unwrap().peer_hash(node, protocol),
        }
    }
    pub fn forget_node(&self, node: i64) -> Vec<i32> {
        match &self.inner {
            __Inner_RouteTable_::Shared(h) => h.forget_node(node),
            __Inner_RouteTable_::Locked(h) => h.lock().unwrap().forget_node(node),
        }
    }
    pub fn credits_of(&self, addr: i32) -> Option<i32> {
        match &self.inner {
            __Inner_RouteTable_::Shared(h) => h.credits_of(addr),
            __Inner_RouteTable_::Locked(h) => h.lock().unwrap().credits_of(addr),
        }
    }
    pub fn set_view(&self, group: i32, members: Vec<i32>) {
        match &self.inner {
            __Inner_RouteTable_::Shared(h) => h.set_view(group, members),
            __Inner_RouteTable_::Locked(h) => h.lock().unwrap().set_view(group, members),
        }
    }
    pub fn view_of(&self, group: i32) -> Vec<i32> {
        match &self.inner {
            __Inner_RouteTable_::Shared(h) => h.view_of(group),
            __Inner_RouteTable_::Locked(h) => h.lock().unwrap().view_of(group),
        }
    }
    pub fn version_of(&self, group: i32) -> i64 {
        match &self.inner {
            __Inner_RouteTable_::Shared(h) => h.version_of(group),
            __Inner_RouteTable_::Locked(h) => h.lock().unwrap().version_of(group),
        }
    }
    pub fn bump(&self, group: i32) {
        match &self.inner {
            __Inner_RouteTable_::Shared(h) => h.bump(group),
            __Inner_RouteTable_::Locked(h) => h.lock().unwrap().bump(group),
        }
    }
    pub fn add_view_waiter(&self, group: i32, seen: i64, me: crate::std_runtime::Parker) -> i64 {
        match &self.inner {
            __Inner_RouteTable_::Shared(h) => h.add_view_waiter(group, seen, me),
            __Inner_RouteTable_::Locked(h) => h.lock().unwrap().add_view_waiter(group, seen, me),
        }
    }
    pub fn drop_view_waiter(&self, id: i64) {
        match &self.inner {
            __Inner_RouteTable_::Shared(h) => h.drop_view_waiter(id),
            __Inner_RouteTable_::Locked(h) => h.lock().unwrap().drop_view_waiter(id),
        }
    }
}
crate::lent::lent_by_clone!([] RouteTable);

pub fn version_in(versions: &crate::std_core_map::Map<i32, i64>, mut group: i32) -> i64 {
    let mut v: Option<i64> = { match crate::std_core_map::Map_get_platform_(versions, group, &mut |__a0_: i32| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i32, __a1_: i32| ((__a0_) == (__a1_))) { Some(__l1__) => Some(versions[__l1__]), None => None } };
    if v.is_some() {
        let mut n = v.unwrap();
        return n;
    };
    return 0i64;
}

pub fn bump_in(versions: &mut crate::std_core_map::Map<i32, i64>, waiters: &mut Vec<crate::std_runtime_routing::ViewWaiter>, mut group: i32) {
    { let __arg1__ = group; let __arg2__ = i64::wrapping_add(crate::std_runtime_routing::version_in(&*versions, group), 1i64); crate::std_core_map::put_platform_::<i32, i64>(&mut *versions, __arg1__, __arg2__, &mut |__a0_: i32| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i32, __a1_: i32| ((__a0_) == (__a1_))) };
    let mut i: i32 = 0i32;
    loop {
        if !((i < crate::std_core_list::size_platform_::<crate::std_runtime_routing::ViewWaiter>(&*waiters))) {
            break;
        };
        if ({
            let mut __proj__1_: &crate::std_runtime_routing::ViewWaiter = {
                let mut __pick1_: Option<&crate::std_runtime_routing::ViewWaiter> = { match crate::std_core_list::List_get_platform_::<_, crate::seq::Owned>(&*waiters, i) { Some(__l3__) => Some(&waiters[__l3__]), None => None } };
                if __pick1_.is_some() {
                    let mut __kept1_ = __pick1_.unwrap();
                    __kept1_
                } else {
                    panic!("salvo: unreachable at std.runtime.routing:375:32")
                }
            };
            __proj__1_.group
        } == group) {
            let mut w: crate::std_runtime_routing::ViewWaiter = {
                let mut __pick2_: Option<crate::std_runtime_routing::ViewWaiter> = crate::std_core_list::remove_at_platform_::<crate::std_runtime_routing::ViewWaiter>(&mut *waiters, i);
                if __pick2_.is_some() {
                    let mut __kept2_ = __pick2_.unwrap();
                    __kept2_
                } else {
                    panic!("salvo: unreachable at std.runtime.routing:376:52")
                }
            };
            crate::std_runtime::unpark_platform_(&(w.parker).clone());
        } else {
            i = i32::wrapping_add(i, 1i32);
        };
    }
}

#[derive(Clone)]
pub struct ViewWaiter {
    pub group: i32,
    pub id: i64,
    pub parker: crate::std_runtime::Parker,
}
crate::lent::lent_by_clone!([] ViewWaiter);

impl std::fmt::Debug for ViewWaiter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ViewWaiter")
            .field("group", &self.group)
            .field("id", &self.id)
            .field("parker", &"<opaque>")
            .finish()
    }
}

pub struct Routes {
    node_id: i64,
    hosted: crate::std_core_set::Set<i64>,
    pool_node: crate::std_core_map::Map<i32, i64>,
    bits: crate::std_core_map::Map<i32, i64>,
    remote: crate::std_core_map::Map<i32, crate::std_runtime_routing::RemoteRef>,
    proxies: crate::std_core_map::Map<crate::std_runtime_routing::RemoteRef, i32>,
    credits: crate::std_core_map::Map<i32, i32>,
    held_n: crate::std_core_map::Map<i32, i32>,
    routes: crate::std_core_map::Map<i64, crate::std_core_bytes::Bytes>,
    outbound: crate::std_core_set::Set<i64>,
    parked: Vec<crate::std_runtime_routing::Parked>,
    outbox: Vec<crate::std_runtime_routing::Staged>,
    task_keys: Vec<i64>,
    tasks: Vec<crate::std_runtime_routing::ExportedTask>,
    controls: crate::std_core_map::Map<crate::std_runtime_routing::ControlKey, i32>,
    local: Vec<(String, String)>,
    peers: crate::std_core_map::Map<i64, Vec<(String, String)>>,
    dead_entry: i32,
    credit_waiters: Vec<crate::std_runtime::Parker>,
    views: crate::std_core_map::Map<i32, Vec<i32>>,
    versions: crate::std_core_map::Map<i32, i64>,
    view_waiters: Vec<crate::std_runtime_routing::ViewWaiter>,
    next_waiter: i64,
}
crate::lent::lent_by_ref!([] Routes);

impl Routes {
    pub fn new() -> Self {
        let mut __s_ = Self {
            node_id: 0i64,
            hosted: crate::std_core_set::Set_Mut_new_platform_::<i64>(crate::lent::SalvoArray(vec![]), &mut |__a0_: i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i64, __a1_: i64| ((__a0_) == (__a1_))),
            pool_node: crate::std_core_map::Map_Mut_new_platform_::<i32, i64>(crate::lent::SalvoArray(vec![]), &mut |__a0_: i32| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i32, __a1_: i32| ((__a0_) == (__a1_))),
            bits: crate::std_core_map::Map_Mut_new_platform_::<i32, i64>(crate::lent::SalvoArray(vec![]), &mut |__a0_: i32| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i32, __a1_: i32| ((__a0_) == (__a1_))),
            remote: crate::std_core_map::Map_Mut_new_platform_::<i32, crate::std_runtime_routing::RemoteRef>(crate::lent::SalvoArray(vec![]), &mut |__a0_: i32| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i32, __a1_: i32| ((__a0_) == (__a1_))),
            proxies: crate::std_core_map::Map_Mut_new_platform_::<crate::std_runtime_routing::RemoteRef, i32>(crate::lent::SalvoArray(vec![]), &mut |__a0_: &crate::std_runtime_routing::RemoteRef| crate::std_runtime_routing::hash__RemoteRef_(__a0_), &mut |__a0_: &crate::std_runtime_routing::RemoteRef, __a1_: &crate::std_runtime_routing::RemoteRef| crate::std_runtime_routing::eq__RemoteRef_RemoteRef_(__a0_, __a1_)),
            credits: crate::std_core_map::Map_Mut_new_platform_::<i32, i32>(crate::lent::SalvoArray(vec![]), &mut |__a0_: i32| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i32, __a1_: i32| ((__a0_) == (__a1_))),
            held_n: crate::std_core_map::Map_Mut_new_platform_::<i32, i32>(crate::lent::SalvoArray(vec![]), &mut |__a0_: i32| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i32, __a1_: i32| ((__a0_) == (__a1_))),
            routes: crate::std_core_map::Map_Mut_new_platform_::<i64, crate::std_core_bytes::Bytes>(crate::lent::SalvoArray(vec![]), &mut |__a0_: i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i64, __a1_: i64| ((__a0_) == (__a1_))),
            outbound: crate::std_core_set::Set_Mut_new_platform_::<i64>(crate::lent::SalvoArray(vec![]), &mut |__a0_: i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i64, __a1_: i64| ((__a0_) == (__a1_))),
            parked: vec![],
            outbox: vec![],
            task_keys: vec![],
            tasks: vec![],
            controls: crate::std_core_map::Map_Mut_new_platform_::<crate::std_runtime_routing::ControlKey, i32>(crate::lent::SalvoArray(vec![]), &mut |__a0_: &crate::std_runtime_routing::ControlKey| crate::std_runtime_routing::hash__ControlKey_(__a0_), &mut |__a0_: &crate::std_runtime_routing::ControlKey, __a1_: &crate::std_runtime_routing::ControlKey| crate::std_runtime_routing::eq__ControlKey_ControlKey_(__a0_, __a1_)),
            local: crate::std_core_list::List_new_empty::<(String, String)>(),
            peers: crate::std_core_map::Map_Mut_new_platform_::<i64, Vec<(String, String)>>(crate::lent::SalvoArray(vec![]), &mut |__a0_: i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i64, __a1_: i64| ((__a0_) == (__a1_))),
            dead_entry: i32::wrapping_neg(1i32),
            credit_waiters: vec![],
            views: crate::std_core_map::Map_Mut_new_platform_::<i32, Vec<i32>>(crate::lent::SalvoArray(vec![]), &mut |__a0_: i32| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i32, __a1_: i32| ((__a0_) == (__a1_))),
            versions: crate::std_core_map::Map_Mut_new_platform_::<i32, i64>(crate::lent::SalvoArray(vec![]), &mut |__a0_: i32| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i32, __a1_: i32| ((__a0_) == (__a1_))),
            view_waiters: vec![],
            next_waiter: 0i64
        };
        __s_.init();
        __s_
    }
    fn init(&mut self) {
        self.node_id = crate::std_runtime_routing::fresh_node();
        crate::std_core_set::add_platform_::<i64>(&mut self.hosted, self.node_id, &mut |__a0_: i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i64, __a1_: i64| ((__a0_) == (__a1_)));
        crate::std_core_map::put_platform_::<i32, i64>(&mut self.pool_node, 0i32, self.node_id, &mut |__a0_: i32| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i32, __a1_: i32| ((__a0_) == (__a1_)));
    }
}

impl crate::std_runtime_routing::__Stateful_RouteTable_ for Routes {
    fn node_of_pool(&mut self, pool: i32) -> i64 {
        return crate::std_runtime_routing::node_in(&self.pool_node, self.node_id, pool);
    }
    fn adopt_pool(&mut self, pool: i32, node: i64) {
        crate::std_core_map::put_platform_::<i32, i64>(&mut self.pool_node, pool, node, &mut |__a0_: i32| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i32, __a1_: i32| ((__a0_) == (__a1_)));
    }
    fn add_node(&mut self) -> i64 {
        let mut n: i64 = crate::std_runtime_routing::fresh_node();
        crate::std_core_set::add_platform_::<i64>(&mut self.hosted, n, &mut |__a0_: i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i64, __a1_: i64| ((__a0_) == (__a1_)));
        return n;
    }
    fn hosts(&mut self, node: i64) -> bool {
        return crate::std_core_set::contains_platform_::<i64>(&self.hosted, node, &mut |__a0_: i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i64, __a1_: i64| ((__a0_) == (__a1_)));
    }
    fn identity_of(&mut self, addr: i32, pool: i32) -> crate::std_runtime_routing::RemoteRef {
        return crate::std_runtime_routing::identity_in(&self.remote, &mut self.bits, &self.pool_node, self.node_id, addr, pool);
    }
    fn find_import(&mut self, r: &crate::std_runtime_routing::RemoteRef, here: i64) -> crate::std_runtime_routing::Import {
        if (r.node == here) {
            let mut idx: i32 = ((r.actor) as i32);
            let mut b: Option<i64> = { match crate::std_core_map::Map_get_platform_(&self.bits, idx, &mut |__a0_: i32| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i32, __a1_: i32| ((__a0_) == (__a1_))) { Some(__l1__) => Some(self.bits[__l1__]), None => None } };
            if if (!(crate::std_core_map::contains_key_platform_::<i32, crate::std_runtime_routing::RemoteRef>(&self.remote, idx, &mut |__a0_: i32| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i32, __a1_: i32| ((__a0_) == (__a1_)))) && b.is_some()) {
                let mut known = b.unwrap();
                (known == r.bits)
            } else {
                false
            } {
                let mut known = b.unwrap();
                return crate::std_runtime_routing::Import::Found(crate::std_runtime_routing::Found { idx: idx });
            };
            if (self.dead_entry >= 0i32) {
                return crate::std_runtime_routing::Import::Found(crate::std_runtime_routing::Found { idx: self.dead_entry });
            };
            return crate::std_runtime_routing::Import::MakeDead(crate::std_runtime_routing::MakeDead {});
        };
        let mut p: Option<i32> = { match crate::std_core_map::Map_get_platform_(&self.proxies, r, &mut |__a0_: &crate::std_runtime_routing::RemoteRef| crate::std_runtime_routing::hash__RemoteRef_(__a0_), &mut |__a0_: &crate::std_runtime_routing::RemoteRef, __a1_: &crate::std_runtime_routing::RemoteRef| crate::std_runtime_routing::eq__RemoteRef_RemoteRef_(__a0_, __a1_)) { Some(__l2__) => Some(self.proxies[__l2__]), None => None } };
        if p.is_some() {
            let mut idx = p.unwrap();
            return crate::std_runtime_routing::Import::Found(crate::std_runtime_routing::Found { idx: idx });
        };
        return crate::std_runtime_routing::Import::MakeProxy(crate::std_runtime_routing::MakeProxy {});
    }
    fn register_proxy(&mut self, r: crate::std_runtime_routing::RemoteRef, idx: i32, here: i64) -> i32 {
        let mut existing: Option<i32> = { match crate::std_core_map::Map_get_platform_(&self.proxies, &r, &mut |__a0_: &crate::std_runtime_routing::RemoteRef| crate::std_runtime_routing::hash__RemoteRef_(__a0_), &mut |__a0_: &crate::std_runtime_routing::RemoteRef, __a1_: &crate::std_runtime_routing::RemoteRef| crate::std_runtime_routing::eq__RemoteRef_RemoteRef_(__a0_, __a1_)) { Some(__l1__) => Some(self.proxies[__l1__]), None => None } };
        if existing.is_some() {
            let mut e = existing.unwrap();
            return e;
        };
        crate::std_core_map::put_platform_::<i32, crate::std_runtime_routing::RemoteRef>(&mut self.remote, idx, (r).clone(), &mut |__a0_: i32| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i32, __a1_: i32| ((__a0_) == (__a1_)));
        crate::std_core_map::put_platform_::<crate::std_runtime_routing::RemoteRef, i32>(&mut self.proxies, (r).clone(), idx, &mut |__a0_: &crate::std_runtime_routing::RemoteRef| crate::std_runtime_routing::hash__RemoteRef_(__a0_), &mut |__a0_: &crate::std_runtime_routing::RemoteRef, __a1_: &crate::std_runtime_routing::RemoteRef| crate::std_runtime_routing::eq__RemoteRef_RemoteRef_(__a0_, __a1_));
        crate::std_core_map::put_platform_::<i32, i32>(&mut self.credits, idx, 0i32, &mut |__a0_: i32| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i32, __a1_: i32| ((__a0_) == (__a1_)));
        let mut frame: crate::std_core_bytes::Bytes = { let __enc_: crate::std_runtime_routing::Frame = crate::std_runtime_routing::Frame::OpenFrame(crate::std_runtime_routing::OpenFrame { to: r.node, actor: r.actor, bits: r.bits, from: here }); crate::wire::salvo_encode(&__enc_) };
        crate::std_runtime_routing::stage_in(&self.routes, &self.outbound, &mut self.outbox, &mut self.parked, here, r.node, frame);
        return idx;
    }
    fn register_dead(&mut self, idx: i32) -> i32 {
        if (self.dead_entry >= 0i32) {
            return self.dead_entry;
        };
        self.dead_entry = idx;
        return self.dead_entry;
    }
    fn is_proxy(&mut self, addr: i32) -> bool {
        return crate::std_core_map::contains_key_platform_::<i32, crate::std_runtime_routing::RemoteRef>(&self.remote, addr, &mut |__a0_: i32| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i32, __a1_: i32| ((__a0_) == (__a1_)));
    }
    fn proxy_ref(&mut self, addr: i32) -> Option<crate::std_runtime_routing::RemoteRef> {
        let mut r: Option<&crate::std_runtime_routing::RemoteRef> = { match crate::std_core_map::Map_get_platform_(&self.remote, addr, &mut |__a0_: i32| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i32, __a1_: i32| ((__a0_) == (__a1_))) { Some(__l1__) => Some(&self.remote[__l1__]), None => None } };
        if r.is_some() {
            let mut found = r.unwrap();
            return Some((found).clone());
        };
        return None;
    }
    fn take_credit(&mut self, addr: i32, me: crate::std_runtime::Parker) -> i32 {
        let mut c: Option<i32> = { match crate::std_core_map::Map_get_platform_(&self.credits, addr, &mut |__a0_: i32| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i32, __a1_: i32| ((__a0_) == (__a1_))) { Some(__l1__) => Some(self.credits[__l1__]), None => None } };
        if c.is_some() {
            let mut n = c.unwrap();
            if (n > 0i32) {
                crate::std_core_map::put_platform_::<i32, i32>(&mut self.credits, addr, i32::wrapping_sub(n, 1i32), &mut |__a0_: i32| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i32, __a1_: i32| ((__a0_) == (__a1_)));
                { let __arg2__ = addr; let __arg3__ = i32::wrapping_add(crate::std_runtime_routing::held_in(&self.held_n, addr), 1i32); crate::std_core_map::put_platform_::<i32, i32>(&mut self.held_n, __arg2__, __arg3__, &mut |__a0_: i32| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i32, __a1_: i32| ((__a0_) == (__a1_))) };
                return 1i32;
            };
            crate::std_core_list::add_platform_::<crate::std_runtime::Parker>(&mut self.credit_waiters, me);
            return 0i32;
        };
        return i32::wrapping_neg(1i32);
    }
    fn stage(&mut self, from: i64, to: i64, frame: crate::std_core_bytes::Bytes) {
        crate::std_runtime_routing::stage_in(&self.routes, &self.outbound, &mut self.outbox, &mut self.parked, from, to, frame);
    }
    fn grant(&mut self, addr: i32, pool: i32, from: i64, n: i32) {
        { let __arg1__ = addr; let __arg2__ = i32::wrapping_add(crate::std_runtime_routing::held_in(&self.held_n, addr), n); crate::std_core_map::put_platform_::<i32, i32>(&mut self.held_n, __arg1__, __arg2__, &mut |__a0_: i32| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i32, __a1_: i32| ((__a0_) == (__a1_))) };
        let mut me: crate::std_runtime_routing::RemoteRef = crate::std_runtime_routing::identity_in(&self.remote, &mut self.bits, &self.pool_node, self.node_id, addr, pool);
        let mut frame: crate::std_core_bytes::Bytes = { let __enc_: crate::std_runtime_routing::Frame = crate::std_runtime_routing::Frame::GrantFrame(crate::std_runtime_routing::GrantFrame { to: from, host: me.node, actor: me.actor, bits: me.bits, n: n }); crate::wire::salvo_encode(&__enc_) };
        crate::std_runtime_routing::stage_in(&self.routes, &self.outbound, &mut self.outbox, &mut self.parked, me.node, from, frame);
    }
    fn take_outbox(&mut self) -> Vec<crate::std_runtime_routing::Staged> {
        let mut out: Vec<crate::std_runtime_routing::Staged> = vec![];
        loop {
            if !((crate::std_core_list::size_platform_::<crate::std_runtime_routing::Staged>(&self.outbox) > 0i32)) {
                break;
            };
            { let __arg1__ = {
                let mut __pick3_: Option<crate::std_runtime_routing::Staged> = crate::std_core_list::remove_at_platform_::<crate::std_runtime_routing::Staged>(&mut self.outbox, 0i32);
                if __pick3_.is_some() {
                    let mut __kept3_ = __pick3_.unwrap();
                    __kept3_
                } else {
                    panic!("salvo: unreachable at std.runtime.routing:539:46")
                }
            }; crate::std_core_list::add_platform_::<crate::std_runtime_routing::Staged>(&mut out, __arg1__) };
        }
        return out;
    }
    fn add_route(&mut self, node: i64, at: crate::std_core_bytes::Bytes) {
        crate::std_core_map::put_platform_::<i64, crate::std_core_bytes::Bytes>(&mut self.routes, node, at, &mut |__a0_: i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i64, __a1_: i64| ((__a0_) == (__a1_)));
        crate::std_runtime_routing::restage(&self.routes, &self.outbound, &mut self.outbox, &mut self.parked);
    }
    fn set_outbound(&mut self, node: i64) {
        crate::std_core_set::add_platform_::<i64>(&mut self.outbound, node, &mut |__a0_: i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i64, __a1_: i64| ((__a0_) == (__a1_)));
        crate::std_runtime_routing::restage(&self.routes, &self.outbound, &mut self.outbox, &mut self.parked);
    }
    fn has_outbound(&mut self, node: i64) -> bool {
        return crate::std_core_set::contains_platform_::<i64>(&self.outbound, node, &mut |__a0_: i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i64, __a1_: i64| ((__a0_) == (__a1_)));
    }
    fn accepts(&mut self, to: i64, actor: i64, claimed: i64) -> bool {
        if !(crate::std_core_set::contains_platform_::<i64>(&self.hosted, to, &mut |__a0_: i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i64, __a1_: i64| ((__a0_) == (__a1_)))) {
            return false;
        };
        let mut idx: i32 = ((actor) as i32);
        let mut b: Option<i64> = { match crate::std_core_map::Map_get_platform_(&self.bits, idx, &mut |__a0_: i32| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i32, __a1_: i32| ((__a0_) == (__a1_))) { Some(__l1__) => Some(self.bits[__l1__]), None => None } };
        if if (!(crate::std_core_map::contains_key_platform_::<i32, crate::std_runtime_routing::RemoteRef>(&self.remote, idx, &mut |__a0_: i32| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i32, __a1_: i32| ((__a0_) == (__a1_)))) && b.is_some()) {
            let mut known = b.unwrap();
            (known == claimed)
        } else {
            false
        } {
            let mut known = b.unwrap();
            return true;
        };
        return false;
    }
    fn received(&mut self, idx: i32) {
        let mut h: i32 = crate::std_runtime_routing::held_in(&self.held_n, idx);
        if (h > 0i32) {
            crate::std_core_map::put_platform_::<i32, i32>(&mut self.held_n, idx, i32::wrapping_sub(h, 1i32), &mut |__a0_: i32| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i32, __a1_: i32| ((__a0_) == (__a1_)));
        };
    }
    fn credited(&mut self, r: crate::std_runtime_routing::RemoteRef, to: i64, n: i32) -> bool {
        if !(crate::std_core_set::contains_platform_::<i64>(&self.hosted, to, &mut |__a0_: i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i64, __a1_: i64| ((__a0_) == (__a1_)))) {
            return false;
        };
        let mut p: Option<i32> = { match crate::std_core_map::Map_get_platform_(&self.proxies, &r, &mut |__a0_: &crate::std_runtime_routing::RemoteRef| crate::std_runtime_routing::hash__RemoteRef_(__a0_), &mut |__a0_: &crate::std_runtime_routing::RemoteRef, __a1_: &crate::std_runtime_routing::RemoteRef| crate::std_runtime_routing::eq__RemoteRef_RemoteRef_(__a0_, __a1_)) { Some(__l1__) => Some(self.proxies[__l1__]), None => None } };
        if p.is_some() {
            let mut idx = p.unwrap();
            let mut i: i32 = idx;
            let mut c: Option<i32> = { match crate::std_core_map::Map_get_platform_(&self.credits, i, &mut |__a0_: i32| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i32, __a1_: i32| ((__a0_) == (__a1_))) { Some(__l2__) => Some(self.credits[__l2__]), None => None } };
            let mut now: i32 = 0i32;
            if c.is_some() {
                let mut have = c.unwrap();
                now = have;
            };
            crate::std_core_map::put_platform_::<i32, i32>(&mut self.credits, i, i32::wrapping_add(now, n), &mut |__a0_: i32| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i32, __a1_: i32| ((__a0_) == (__a1_)));
            let mut h: i32 = i32::wrapping_sub(crate::std_runtime_routing::held_in(&self.held_n, i), n);
            if (h < 0i32) {
                h = 0i32;
            };
            crate::std_core_map::put_platform_::<i32, i32>(&mut self.held_n, i, h, &mut |__a0_: i32| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i32, __a1_: i32| ((__a0_) == (__a1_)));
            crate::std_runtime_routing::wake_senders(&mut self.credit_waiters);
            return true;
        };
        return false;
    }
    fn held(&mut self, idx: i32) -> i32 {
        return crate::std_runtime_routing::held_in(&self.held_n, idx);
    }
    fn put_task(&mut self, key: i64, t: crate::std_runtime_routing::ExportedTask) {
        crate::std_core_list::add_platform_::<i64>(&mut self.task_keys, key);
        crate::std_core_list::add_platform_::<crate::std_runtime_routing::ExportedTask>(&mut self.tasks, t);
    }
    fn take_task(&mut self, key: i64) -> Option<crate::std_runtime_routing::ExportedTask> {
        let mut i: i32 = 0i32;
        loop {
            if !((i < crate::std_core_list::size_platform_::<i64>(&self.task_keys))) {
                break;
            };
            if ({
                let mut __pick4_: Option<i64> = crate::std_core_list::List_get_platform_::<_, crate::seq::Stored>(&self.task_keys, i);
                if __pick4_.is_some() {
                    let mut __kept4_ = __pick4_.unwrap();
                    __kept4_
                } else {
                    panic!("salvo: unreachable at std.runtime.routing:613:38")
                }
            } == key) {
                let mut _k: Option<i64> = crate::std_core_list::remove_at_platform_::<i64>(&mut self.task_keys, i);
                return crate::std_core_list::remove_at_platform_::<crate::std_runtime_routing::ExportedTask>(&mut self.tasks, i);
            };
            i = i32::wrapping_add(i, 1i32);
        }
        return None;
    }
    fn watch_channel(&mut self, node: i64, channel: String, sink: i32) {
        crate::std_core_map::put_platform_::<crate::std_runtime_routing::ControlKey, i32>(&mut self.controls, crate::std_runtime_routing::ControlKey { node: node, channel: channel }, sink, &mut |__a0_: &crate::std_runtime_routing::ControlKey| crate::std_runtime_routing::hash__ControlKey_(__a0_), &mut |__a0_: &crate::std_runtime_routing::ControlKey, __a1_: &crate::std_runtime_routing::ControlKey| crate::std_runtime_routing::eq__ControlKey_ControlKey_(__a0_, __a1_));
    }
    fn channel_sink(&mut self, node: i64, channel: &str) -> i32 {
        let mut s: Option<i32> = { match crate::std_core_map::Map_get_platform_(&self.controls, &crate::std_runtime_routing::ControlKey { node: node, channel: (channel).to_string() }, &mut |__a0_: &crate::std_runtime_routing::ControlKey| crate::std_runtime_routing::hash__ControlKey_(__a0_), &mut |__a0_: &crate::std_runtime_routing::ControlKey, __a1_: &crate::std_runtime_routing::ControlKey| crate::std_runtime_routing::eq__ControlKey_ControlKey_(__a0_, __a1_)) { Some(__l1__) => Some(self.controls[__l1__]), None => None } };
        if s.is_some() {
            let mut sink = s.unwrap();
            return sink;
        };
        return i32::wrapping_neg(1i32);
    }
    fn set_protocols(&mut self, table: Vec<(String, String)>) {
        self.local = table;
    }
    fn protocols(&mut self) -> Vec<(String, String)> {
        return (self.local).clone();
    }
    fn set_peer(&mut self, node: i64, table: Vec<(String, String)>) {
        crate::std_core_map::put_platform_::<i64, Vec<(String, String)>>(&mut self.peers, node, table, &mut |__a0_: i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i64, __a1_: i64| ((__a0_) == (__a1_)));
    }
    fn peer_hash(&mut self, node: i64, protocol: &str) -> Option<String> {
        let mut t: Option<&Vec<(String, String)>> = { match crate::std_core_map::Map_get_platform_(&self.peers, node, &mut |__a0_: i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i64, __a1_: i64| ((__a0_) == (__a1_))) { Some(__l1__) => Some(&self.peers[__l1__]), None => None } };
        if t.is_some() {
            let mut table = t.unwrap();
            for mut entry in table.iter() {
                let mut __destructured__1_: &(String, String) = entry;
                let mut name = &__destructured__1_.0;
                let mut hash = &__destructured__1_.1;
                if (&name[..] == &protocol[..]) {
                    return Some((hash).to_string());
                };
            }
        };
        return None;
    }
    fn forget_node(&mut self, node: i64) -> Vec<i32> {
        let mut _route: Option<crate::std_core_bytes::Bytes> = crate::std_core_map::remove_platform_::<i64, crate::std_core_bytes::Bytes>(&mut self.routes, node, &mut |__a0_: i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i64, __a1_: i64| ((__a0_) == (__a1_)));
        let mut _peer: Option<Vec<(String, String)>> = crate::std_core_map::remove_platform_::<i64, Vec<(String, String)>>(&mut self.peers, node, &mut |__a0_: i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i64, __a1_: i64| ((__a0_) == (__a1_)));
        let mut gone: Vec<i32> = vec![];
        let mut __pass__1_: crate::std_core_map::MapKeyIter<i32> = crate::std_core_map::keys::<i32, crate::std_runtime_routing::RemoteRef>(&self.remote);
        loop {
            let mut __step__2_: Option<i32> = crate::std_core_map::MapKeyIter_next(&mut __pass__1_);
            if __step__2_.is_some() {
                let mut __emitted__3_ = __step__2_.unwrap();
                let mut idx: i32 = __emitted__3_;
                let mut r: Option<&crate::std_runtime_routing::RemoteRef> = { match crate::std_core_map::Map_get_platform_(&self.remote, idx, &mut |__a0_: i32| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i32, __a1_: i32| ((__a0_) == (__a1_))) { Some(__l1__) => Some(&self.remote[__l1__]), None => None } };
                if r.is_some() {
                    let mut found = r.unwrap();
                    if (found.node == node) {
                        crate::std_core_list::add_platform_::<i32>(&mut gone, idx);
                    };
                };
            } else {
                break;
            };
        }
        crate::std_runtime_routing::wake_senders(&mut self.credit_waiters);
        return gone;
    }
    fn credits_of(&mut self, addr: i32) -> Option<i32> {
        let mut c: Option<i32> = { match crate::std_core_map::Map_get_platform_(&self.credits, addr, &mut |__a0_: i32| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i32, __a1_: i32| ((__a0_) == (__a1_))) { Some(__l1__) => Some(self.credits[__l1__]), None => None } };
        if c.is_some() {
            let mut n = c.unwrap();
            return Some(n);
        };
        return None;
    }
    fn set_view(&mut self, group: i32, members: Vec<i32>) {
        crate::std_core_map::put_platform_::<i32, Vec<i32>>(&mut self.views, group, members, &mut |__a0_: i32| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i32, __a1_: i32| ((__a0_) == (__a1_)));
        crate::std_runtime_routing::bump_in(&mut self.versions, &mut self.view_waiters, group);
    }
    fn view_of(&mut self, group: i32) -> Vec<i32> {
        let mut v: Option<&Vec<i32>> = { match crate::std_core_map::Map_get_platform_(&self.views, group, &mut |__a0_: i32| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i32, __a1_: i32| ((__a0_) == (__a1_))) { Some(__l1__) => Some(&self.views[__l1__]), None => None } };
        if v.is_some() {
            let mut found = v.unwrap();
            return (found).clone();
        };
        return crate::std_core_list::List_new_empty::<i32>();
    }
    fn version_of(&mut self, group: i32) -> i64 {
        return crate::std_runtime_routing::version_in(&self.versions, group);
    }
    fn bump(&mut self, group: i32) {
        crate::std_runtime_routing::bump_in(&mut self.versions, &mut self.view_waiters, group);
    }
    fn add_view_waiter(&mut self, group: i32, seen: i64, me: crate::std_runtime::Parker) -> i64 {
        if (crate::std_runtime_routing::version_in(&self.versions, group) != seen) {
            return i64::wrapping_neg(1i64);
        };
        self.next_waiter = i64::wrapping_add(self.next_waiter, 1i64);
        crate::std_core_list::add_platform_::<crate::std_runtime_routing::ViewWaiter>(&mut self.view_waiters, crate::std_runtime_routing::ViewWaiter { group: group, id: self.next_waiter, parker: me });
        return self.next_waiter;
    }
    fn drop_view_waiter(&mut self, id: i64) {
        let mut i: i32 = 0i32;
        loop {
            if !((i < crate::std_core_list::size_platform_::<crate::std_runtime_routing::ViewWaiter>(&self.view_waiters))) {
                break;
            };
            if ({
                let mut __proj__1_: &crate::std_runtime_routing::ViewWaiter = {
                    let mut __pick5_: Option<&crate::std_runtime_routing::ViewWaiter> = { match crate::std_core_list::List_get_platform_::<_, crate::seq::Owned>(&self.view_waiters, i) { Some(__l1__) => Some(&self.view_waiters[__l1__]), None => None } };
                    if __pick5_.is_some() {
                        let mut __kept5_ = __pick5_.unwrap();
                        __kept5_
                    } else {
                        panic!("salvo: unreachable at std.runtime.routing:708:41")
                    }
                };
                __proj__1_.id
            } == id) {
                let mut _w: Option<crate::std_runtime_routing::ViewWaiter> = crate::std_core_list::remove_at_platform_::<crate::std_runtime_routing::ViewWaiter>(&mut self.view_waiters, i);
                return;
            };
            i = i32::wrapping_add(i, 1i32);
        }
    }
}

pub fn node_in(pool_node: &crate::std_core_map::Map<i32, i64>, mut node_id: i64, mut pool: i32) -> i64 {
    let mut n: Option<i64> = { match crate::std_core_map::Map_get_platform_(pool_node, pool, &mut |__a0_: i32| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i32, __a1_: i32| ((__a0_) == (__a1_))) { Some(__l1__) => Some(pool_node[__l1__]), None => None } };
    if n.is_some() {
        let mut v = n.unwrap();
        return v;
    };
    return node_id;
}

pub fn held_in(held_n: &crate::std_core_map::Map<i32, i32>, mut idx: i32) -> i32 {
    let mut h: Option<i32> = { match crate::std_core_map::Map_get_platform_(held_n, idx, &mut |__a0_: i32| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i32, __a1_: i32| ((__a0_) == (__a1_))) { Some(__l1__) => Some(held_n[__l1__]), None => None } };
    if h.is_some() {
        let mut n = h.unwrap();
        return n;
    };
    return 0i32;
}

pub fn identity_in(remote: &crate::std_core_map::Map<i32, crate::std_runtime_routing::RemoteRef>, bits: &mut crate::std_core_map::Map<i32, i64>, pool_node: &crate::std_core_map::Map<i32, i64>, mut node_id: i64, mut addr: i32, mut pool: i32) -> crate::std_runtime_routing::RemoteRef {
    let mut r: Option<&crate::std_runtime_routing::RemoteRef> = { match crate::std_core_map::Map_get_platform_(remote, addr, &mut |__a0_: i32| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i32, __a1_: i32| ((__a0_) == (__a1_))) { Some(__l1__) => Some(&remote[__l1__]), None => None } };
    if r.is_some() {
        let mut found = r.unwrap();
        return (found).clone();
    };
    let mut n: i64 = crate::std_runtime_routing::node_in(pool_node, node_id, pool);
    let mut b: Option<i64> = { match crate::std_core_map::Map_get_platform_(&*bits, addr, &mut |__a0_: i32| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i32, __a1_: i32| ((__a0_) == (__a1_))) { Some(__l2__) => Some(bits[__l2__]), None => None } };
    if b.is_some() {
        let mut known = b.unwrap();
        return crate::std_runtime_routing::RemoteRef { node: n, actor: ((addr) as i64), bits: known };
    };
    let mut minted: i64 = crate::std_runtime::identity_bits();
    crate::std_core_map::put_platform_::<i32, i64>(&mut *bits, addr, minted, &mut |__a0_: i32| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i32, __a1_: i32| ((__a0_) == (__a1_)));
    return crate::std_runtime_routing::RemoteRef { node: n, actor: ((addr) as i64), bits: minted };
}

pub fn wake_senders(waiters: &mut Vec<crate::std_runtime::Parker>) {
    loop {
        if !((crate::std_core_list::size_platform_::<crate::std_runtime::Parker>(&*waiters) > 0i32)) {
            break;
        };
        { let __arg1__ = {
            let mut __pick6_: Option<crate::std_runtime::Parker> = crate::std_core_list::remove_at_platform_::<crate::std_runtime::Parker>(&mut *waiters, 0i32);
            if __pick6_.is_some() {
                let mut __kept6_ = __pick6_.unwrap();
                __kept6_
            } else {
                panic!("salvo: unreachable at std.runtime.routing:773:41")
            }
        }; crate::std_runtime::unpark_platform_(&__arg1__) };
    }
}

pub fn stage_in(routes: &crate::std_core_map::Map<i64, crate::std_core_bytes::Bytes>, outbound: &crate::std_core_set::Set<i64>, outbox: &mut Vec<crate::std_runtime_routing::Staged>, parked: &mut Vec<crate::std_runtime_routing::Parked>, mut from: i64, mut to: i64, mut frame: crate::std_core_bytes::Bytes) {
    let mut ep: Option<&crate::std_core_bytes::Bytes> = { match crate::std_core_map::Map_get_platform_(routes, to, &mut |__a0_: i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i64, __a1_: i64| ((__a0_) == (__a1_))) { Some(__l1__) => Some(&routes[__l1__]), None => None } };
    if ep.is_some() {
        let mut at = ep.unwrap();
        if crate::std_core_set::contains_platform_::<i64>(outbound, from, &mut |__a0_: i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i64, __a1_: i64| ((__a0_) == (__a1_))) {
            crate::std_core_list::add_platform_::<crate::std_runtime_routing::Staged>(&mut *outbox, crate::std_runtime_routing::Staged { from: from, to: (at).clone(), frame: frame });
            return;
        };
    };
    crate::std_core_list::add_platform_::<crate::std_runtime_routing::Parked>(&mut *parked, crate::std_runtime_routing::Parked { from: from, to: to, frame: frame });
}

pub fn restage(routes: &crate::std_core_map::Map<i64, crate::std_core_bytes::Bytes>, outbound: &crate::std_core_set::Set<i64>, outbox: &mut Vec<crate::std_runtime_routing::Staged>, parked: &mut Vec<crate::std_runtime_routing::Parked>) {
    let mut waiting: Vec<crate::std_runtime_routing::Parked> = vec![];
    loop {
        if !((crate::std_core_list::size_platform_::<crate::std_runtime_routing::Parked>(&*parked) > 0i32)) {
            break;
        };
        { let __arg1__ = {
            let mut __pick7_: Option<crate::std_runtime_routing::Parked> = crate::std_core_list::remove_at_platform_::<crate::std_runtime_routing::Parked>(&mut *parked, 0i32);
            if __pick7_.is_some() {
                let mut __kept7_ = __pick7_.unwrap();
                __kept7_
            } else {
                panic!("salvo: unreachable at std.runtime.routing:804:46")
            }
        }; crate::std_core_list::add_platform_::<crate::std_runtime_routing::Parked>(&mut waiting, __arg1__) };
    }
    for mut p in waiting.iter() {
        crate::std_runtime_routing::stage_in(routes, outbound, &mut *outbox, &mut *parked, p.from, p.to, (p.frame).clone());
    }
}

pub fn fresh_node() -> i64 {
    let mut b: i64 = crate::std_runtime::identity_bits();
    if (b < 0i64) {
        return i64::wrapping_neg(i64::wrapping_add(b, 1i64));
    };
    return b;
}

pub fn here_node() -> i64 {
    return crate::std_runtime_routing::__module_use0_0_().node_of_pool(crate::std_runtime::current_pool());
}

pub fn adopt(mut pool: i32) {
    crate::std_runtime_routing::__module_use0_0_().adopt_pool(pool, crate::std_runtime_routing::here_node());
}

pub fn new_node() -> i64 {
    return crate::std_runtime_routing::__module_use0_0_().add_node();
}

pub fn pool_at(mut node: i64, mut n: i32) -> i32 {
    let mut p: i32 = crate::std_runtime::new_pool_of(n, i32::wrapping_neg(1i32));
    crate::std_runtime_routing::__module_use0_0_().adopt_pool(p, node);
    return p;
}

pub fn identity(mut addr: i32) -> crate::std_runtime_routing::RemoteRef {
    return crate::std_runtime_routing::__module_use0_0_().identity_of(addr, crate::std_runtime::actor_pool(addr));
}

pub fn same_actor(mut a: i32, mut b: i32) -> bool {
    if (a == b) {
        return true;
    };
    if (!(crate::std_runtime_routing::__module_use0_0_().is_proxy(a)) && !(crate::std_runtime_routing::__module_use0_0_().is_proxy(b))) {
        return false;
    };
    return crate::std_runtime_routing::eq__RemoteRef_RemoteRef_(&crate::std_runtime_routing::identity(a), &crate::std_runtime_routing::identity(b));
}

pub fn import_addr(mut node: i64, mut actor: i64, mut bits: i64) -> i32 {
    let mut r: crate::std_runtime_routing::RemoteRef = crate::std_runtime_routing::RemoteRef { node: node, actor: actor, bits: bits };
    let mut here: i64 = crate::std_runtime_routing::here_node();
    let mut found: crate::std_runtime_routing::Import = crate::std_runtime_routing::__module_use0_0_().find_import(&(r).clone(), here);
    if matches!(found, crate::std_runtime_routing::Import::Found(_)) {
        let mut f = match &found { crate::std_runtime_routing::Import::Found(__v_) => __v_, _ => unreachable!() };
        return f.idx;
    };
    let mut idx: i32 = crate::std_runtime::spawn_inert();
    if matches!(found, crate::std_runtime_routing::Import::MakeDead(_)) {
        let mut found__1_ = match &found { crate::std_runtime_routing::Import::MakeDead(__v_) => __v_, _ => unreachable!() };
        crate::std_runtime::kill_actor(idx, String::from("unknown identity"));
        return crate::std_runtime_routing::__module_use0_0_().register_dead(idx);
    };
    let mut got: i32 = crate::std_runtime_routing::__module_use0_0_().register_proxy(r, idx, here);
    if (got == idx) {
        crate::std_runtime::mark_proxy(idx);
    };
    crate::std_runtime_routing::flush();
    return got;
}

pub fn remote(mut addr: i32) -> bool {
    return crate::std_runtime_routing::__module_use0_0_().is_proxy(addr);
}

pub fn send_remote(mut addr: i32, mut proto: String, mut payload: crate::std_core_bytes::Bytes) {
    let mut r: Option<crate::std_runtime_routing::RemoteRef> = crate::std_runtime_routing::__module_use0_0_().proxy_ref(addr);
    if r.is_none() {
        return;
    };
    loop {
        let mut got: i32 = crate::std_runtime_routing::__module_use0_0_().take_credit(addr, crate::std_runtime::this_parker_platform_());
        if (got == 1i32) {
            let mut from: i64 = crate::std_runtime_routing::here_node();
            let mut r_some = r.as_ref().unwrap();
            let mut frame: crate::std_core_bytes::Bytes = { let __enc_: crate::std_runtime_routing::Frame = crate::std_runtime_routing::Frame::MsgFrame(crate::std_runtime_routing::MsgFrame { to: r_some.node, actor: r_some.actor, bits: r_some.bits, from: from, proto: proto, payload: payload }); crate::wire::salvo_encode(&__enc_) };
            crate::std_runtime_routing::__module_use0_0_().stage(from, r_some.node, frame);
            crate::std_runtime_routing::flush();
            return;
        };
        if ((got < 0i32) || crate::std_runtime::mailbox_dead(addr)) {
            return;
        };
        crate::std_runtime::park_platform_(&crate::std_runtime::this_parker_platform_());
        if crate::std_runtime::mailbox_dead(addr) {
            return;
        };
    }
    panic!("salvo: unreachable at std.runtime.routing:925:5");
}

pub fn answer_remote(mut t: crate::std_runtime_routing::ReplyParts, mut payload: crate::std_core_bytes::Bytes) {
    let mut from: i64 = crate::std_runtime_routing::here_node();
    let mut frame: crate::std_core_bytes::Bytes = { let __enc_: crate::std_runtime_routing::Frame = crate::std_runtime_routing::Frame::AnswerFrame(crate::std_runtime_routing::AnswerFrame { to: t.node, kind: t.kind, id: t.id, slot: t.slot, bits: t.bits, payload: payload }); crate::wire::salvo_encode(&__enc_) };
    crate::std_runtime_routing::__module_use0_0_().stage(from, t.node, frame);
    crate::std_runtime_routing::flush();
}

pub fn export_reply(mut e: crate::std_runtime::Exported) -> crate::std_runtime_routing::ReplyParts {
    let mut __destructured__1_: crate::std_runtime::Exported = e;
    let mut kind: i32 = __destructured__1_.kind;
    let mut id: i32 = __destructured__1_.id;
    let mut slot: i64 = __destructured__1_.slot;
    let mut body: Option<crate::std_runtime::Body> = __destructured__1_.body;
    if (kind == 2i32) {
        if body.is_some() {
            let mut b = body.unwrap();
            crate::std_runtime_routing::__module_use0_0_().put_task(slot, crate::std_runtime_routing::ExportedTask { pool: id, body: b });
        };
        return crate::std_runtime_routing::ReplyParts { node: crate::std_runtime_routing::__module_use0_0_().node_of_pool(id), kind: 2i32, id: slot, slot: slot, bits: 0i64 };
    };
    if body.is_some() {
        let mut b = body.unwrap();
        crate::std_runtime::drop_body_platform_(b);
    };
    if (kind == 1i32) {
        return crate::std_runtime_routing::ReplyParts { node: crate::std_runtime_routing::__module_use0_0_().node_of_pool(crate::std_runtime::waiter_pool(id)), kind: 1i32, id: ((id) as i64), slot: slot, bits: 0i64 };
    };
    let mut me: crate::std_runtime_routing::RemoteRef = crate::std_runtime_routing::identity(id);
    return crate::std_runtime_routing::ReplyParts { node: me.node, kind: 0i32, id: me.actor, slot: slot, bits: me.bits };
}

pub fn credit_back(mut addr: i32, mut pool: i32, mut from: i64) {
    crate::std_runtime_routing::__module_use0_0_().grant(addr, pool, from, 1i32);
}

pub fn flush() {
    let mut out: Vec<crate::std_runtime_routing::Staged> = crate::std_runtime_routing::__module_use0_0_().take_outbox();
    for mut s in out.iter() {
        crate::std_runtime_routing::wire_out_platform_(s.from, (s.to).clone(), (s.frame).clone());
    }
}

pub fn route(mut node: i64, mut at: crate::std_core_bytes::Bytes) {
    crate::std_runtime_routing::__module_use0_0_().add_route(node, at);
    crate::std_runtime_routing::flush();
}

pub fn outbound_bound() {
    crate::std_runtime_routing::__module_use0_0_().set_outbound(crate::std_runtime_routing::here_node());
    crate::std_runtime_routing::flush();
}

pub fn connected() -> bool {
    return crate::std_runtime_routing::__module_use0_0_().has_outbound(crate::std_runtime_routing::here_node());
}

pub fn credits(mut addr: i32) -> Option<i32> {
    return crate::std_runtime_routing::__module_use0_0_().credits_of(addr);
}

pub fn pending(mut addr: i32) -> i32 {
    if crate::std_runtime_routing::__module_use0_0_().is_proxy(addr) {
        return crate::std_runtime_routing::__module_use0_0_().held(addr);
    };
    return crate::std_runtime::mailbox_queued(addr);
}

pub fn watch_control(mut channel: String, mut sink: i32) {
    crate::std_runtime_routing::__module_use0_0_().watch_channel(crate::std_runtime_routing::here_node(), channel, sink);
}

pub fn send_control(mut to: i64, mut channel: String, mut payload: crate::std_core_bytes::Bytes) {
    let mut from: i64 = crate::std_runtime_routing::here_node();
    let mut frame: crate::std_core_bytes::Bytes = { let __enc_: crate::std_runtime_routing::Frame = crate::std_runtime_routing::Frame::ControlFrame(crate::std_runtime_routing::ControlFrame { to: to, from: from, channel: channel, payload: payload }); crate::wire::salvo_encode(&__enc_) };
    crate::std_runtime_routing::__module_use0_0_().stage(from, to, frame);
    crate::std_runtime_routing::flush();
}

pub fn control_frame(mut channel: String, mut payload: crate::std_core_bytes::Bytes) -> crate::std_core_bytes::Bytes {
    return { let __enc_: crate::std_runtime_routing::Frame = crate::std_runtime_routing::Frame::ControlFrame(crate::std_runtime_routing::ControlFrame { to: 0i64, from: crate::std_runtime_routing::here_node(), channel: channel, payload: payload }); crate::wire::salvo_encode(&__enc_) };
}

pub fn node_left(mut node: i64) {
    for mut idx in crate::std_runtime_routing::__module_use0_0_().forget_node(node).iter().copied() {
        crate::std_runtime::kill_actor(idx, String::from("node left"));
    }
}

pub fn register_protocols(mut table: Vec<(String, String)>) {
    crate::std_runtime_routing::__module_use0_0_().set_protocols(table);
}

pub fn local_protocols() -> Vec<(String, String)> {
    return crate::std_runtime_routing::__module_use0_0_().protocols();
}

pub fn set_peer_protocols(mut node: i64, mut table: Vec<(String, String)>) {
    crate::std_runtime_routing::__module_use0_0_().set_peer(node, table);
}

pub fn peer_protocol(mut node: i64, protocol: &str) -> Option<String> {
    return crate::std_runtime_routing::__module_use0_0_().peer_hash(node, protocol);
}

pub fn deliver(data: &crate::std_core_bytes::Bytes) -> bool {
    let mut f: Option<crate::std_runtime_routing::Frame> = crate::wire::salvo_decode::<crate::std_runtime_routing::Frame>(&data);
    if matches!(f, Some(crate::std_runtime_routing::Frame::MsgFrame(_))) {
        let mut m = match &f { Some(crate::std_runtime_routing::Frame::MsgFrame(__v_)) => __v_, _ => unreachable!() };
        if !(crate::std_runtime_routing::__module_use0_0_().accepts(m.to, m.actor, m.bits)) {
            return false;
        };
        let mut idx: i32 = ((m.actor) as i32);
        let mut msg: Option<crate::std_runtime::Dyn> = crate::std_runtime_routing::decode_message_platform_(idx, &(m.proto).to_string(), &(m.payload).clone());
        if msg.is_some() {
            let mut v = msg.unwrap();
            crate::std_runtime_routing::__module_use0_0_().received(idx);
            let mut _queued: bool = crate::std_runtime::deliver_remote(idx, v, m.from);
            return true;
        };
        return false;
    };
    if matches!(f, Some(crate::std_runtime_routing::Frame::AnswerFrame(_))) {
        let mut a = match &f { Some(crate::std_runtime_routing::Frame::AnswerFrame(__v_)) => __v_, _ => unreachable!() };
        return crate::std_runtime_routing::deliver_answer(a);
    };
    if matches!(f, Some(crate::std_runtime_routing::Frame::GrantFrame(_))) {
        let mut g = match &f { Some(crate::std_runtime_routing::Frame::GrantFrame(__v_)) => __v_, _ => unreachable!() };
        return crate::std_runtime_routing::__module_use0_0_().credited(crate::std_runtime_routing::RemoteRef { node: g.host, actor: g.actor, bits: g.bits }, g.to, g.n);
    };
    if matches!(f, Some(crate::std_runtime_routing::Frame::OpenFrame(_))) {
        let mut o = match &f { Some(crate::std_runtime_routing::Frame::OpenFrame(__v_)) => __v_, _ => unreachable!() };
        if !(crate::std_runtime_routing::__module_use0_0_().accepts(o.to, o.actor, o.bits)) {
            return false;
        };
        let mut idx: i32 = ((o.actor) as i32);
        let mut room: i32 = i32::wrapping_sub(crate::std_runtime::mailbox_room(idx), crate::std_runtime_routing::__module_use0_0_().held(idx));
        if (room < 1i32) {
            room = 1i32;
        };
        crate::std_runtime_routing::__module_use0_0_().grant(idx, crate::std_runtime::actor_pool(idx), o.from, room);
        crate::std_runtime_routing::flush();
        return true;
    };
    if matches!(f, Some(crate::std_runtime_routing::Frame::ControlFrame(_))) {
        let mut c = match &f { Some(crate::std_runtime_routing::Frame::ControlFrame(__v_)) => __v_, _ => unreachable!() };
        let mut node: i64 = c.to;
        if (node == 0i64) {
            node = crate::std_runtime_routing::here_node();
        };
        if !(crate::std_runtime_routing::__module_use0_0_().hosts(node)) {
            return false;
        };
        let mut sink: i32 = crate::std_runtime_routing::__module_use0_0_().channel_sink(node, &(c.channel).to_string());
        if (sink < 0i32) {
            return false;
        };
        let mut msg: Option<crate::std_runtime::Dyn> = crate::std_runtime_routing::control_message_platform_(sink, c.from, &(c.payload).clone());
        if msg.is_some() {
            let mut v = msg.unwrap();
            let mut queued: bool = crate::std_runtime::deliver_remote(sink, v, ((i32::wrapping_neg(1i32)) as i64));
            return queued;
        };
        return false;
    };
    return false;
}

pub fn deliver_answer(a: &crate::std_runtime_routing::AnswerFrame) -> bool {
    if !(crate::std_runtime_routing::__module_use0_0_().hosts(a.to)) {
        return false;
    };
    if (a.kind == 0i32) {
        if !(crate::std_runtime_routing::__module_use0_0_().accepts(a.to, a.id, a.bits)) {
            return false;
        };
        crate::std_runtime::answer(crate::std_runtime::token_to_actor(((a.id) as i32), a.slot), crate::std_runtime_routing::raw_answer_platform_((a.payload).clone()));
        return true;
    };
    if (a.kind == 1i32) {
        let mut wid: i32 = ((a.id) as i32);
        let mut v: Option<crate::std_runtime::Dyn> = crate::std_runtime_routing::decode_waiter_answer_platform_(wid, &(a.payload).clone());
        if v.is_some() {
            let mut value = v.unwrap();
            crate::std_runtime::answer(crate::std_runtime::token_to_waiter(wid, a.slot), value);
            return true;
        };
        return false;
    };
    let mut t: Option<crate::std_runtime_routing::ExportedTask> = crate::std_runtime_routing::__module_use0_0_().take_task(a.id);
    if t.is_some() {
        let mut task = t.unwrap();
        let mut v: Option<crate::std_runtime::Dyn> = crate::std_runtime_routing::decode_task_answer_platform_(a.id, &(a.payload).clone());
        let mut __destructured__1_: crate::std_runtime_routing::ExportedTask = task;
        let mut pool: i32 = __destructured__1_.pool;
        let mut body: crate::std_runtime::Body = __destructured__1_.body;
        if v.is_some() {
            let mut value = v.unwrap();
            crate::std_runtime::answer(crate::std_runtime::mint_task_on(pool, body), value);
            return true;
        };
        crate::std_runtime::drop_body_platform_(body);
    };
    return false;
}

pub fn view_set(mut group: i32, mut members: Vec<i32>) {
    crate::std_runtime_routing::__module_use0_0_().set_view(group, members);
}

pub fn view_members(mut group: i32) -> Vec<i32> {
    let mut left: Vec<i32> = vec![];
    for mut m in crate::std_runtime_routing::__module_use0_0_().view_of(group).iter().copied() {
        crate::std_core_list::add_platform_::<i32>(&mut left, m);
    }
    let mut out: Vec<i32> = vec![];
    loop {
        if !((crate::std_core_list::size_platform_::<i32>(&left) > 0i32)) {
            break;
        };
        let mut best: i32 = 0i32;
        let mut i: i32 = 1i32;
        loop {
            if !((i < crate::std_core_list::size_platform_::<i32>(&left))) {
                break;
            };
            if crate::std_runtime_routing::before(&crate::std_runtime_routing::identity({
                let mut __pick8_: Option<i32> = crate::std_core_list::List_get_platform_::<_, crate::seq::Stored>(&left, i);
                if __pick8_.is_some() {
                    let mut __kept8_ = __pick8_.unwrap();
                    __kept8_
                } else {
                    panic!("salvo: unreachable at std.runtime.routing:1254:47")
                }
            }), &crate::std_runtime_routing::identity({
                let mut __pick9_: Option<i32> = crate::std_core_list::List_get_platform_::<_, crate::seq::Stored>(&left, best);
                if __pick9_.is_some() {
                    let mut __kept9_ = __pick9_.unwrap();
                    __kept9_
                } else {
                    panic!("salvo: unreachable at std.runtime.routing:1255:50")
                }
            })) {
                best = i;
            };
            i = i32::wrapping_add(i, 1i32);
        }
        { let __arg1__ = {
            let mut __pick10_: Option<i32> = crate::std_core_list::remove_at_platform_::<i32>(&mut left, best);
            if __pick10_.is_some() {
                let mut __kept10_ = __pick10_.unwrap();
                __kept10_
            } else {
                panic!("salvo: unreachable at std.runtime.routing:1261:43")
            }
        }; crate::std_core_list::add_platform_::<i32>(&mut out, __arg1__) };
    }
    return (out).clone();
}

pub fn before(a: &crate::std_runtime_routing::RemoteRef, b: &crate::std_runtime_routing::RemoteRef) -> bool {
    if (a.node != b.node) {
        return (a.node < b.node);
    };
    return (a.actor <= b.actor);
}

pub fn view_version(mut group: i32) -> i64 {
    return crate::std_runtime_routing::__module_use0_0_().version_of(group);
}

pub fn view_refresh(mut group: i32) {
    crate::std_runtime_routing::__module_use0_0_().bump(group);
}

pub fn view_wait(mut group: i32, mut seen: i64, mut nanos: i64) {
    let mut me: crate::std_runtime::Parker = crate::std_runtime::this_parker_platform_();
    let mut id: i64 = crate::std_runtime_routing::__module_use0_0_().add_view_waiter(group, seen, (me).clone());
    if (id < 0i64) {
        return;
    };
    crate::std_runtime::park_nanos_platform_(&me, nanos);
    crate::std_runtime_routing::__module_use0_0_().drop_view_waiter(id);
}

pub fn hash__RemoteRef_(value: &crate::std_runtime_routing::RemoteRef) -> i64 {
    let mut h: i64 = 17i64;
    h = crate::std_core_compare::mix_hash(h, { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(value.node), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) });
    h = crate::std_core_compare::mix_hash(h, { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(value.actor), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) });
    h = crate::std_core_compare::mix_hash(h, { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(value.bits), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) });
    return h;
}

pub fn eq__RemoteRef_RemoteRef_(a: &crate::std_runtime_routing::RemoteRef, b: &crate::std_runtime_routing::RemoteRef) -> bool {
    if !(((a.node) == (b.node))) {
        return false;
    };
    if !(((a.actor) == (b.actor))) {
        return false;
    };
    if !(((a.bits) == (b.bits))) {
        return false;
    };
    return true;
}

pub fn hash__ControlKey_(value: &crate::std_runtime_routing::ControlKey) -> i64 {
    let mut h: i64 = 17i64;
    h = crate::std_core_compare::mix_hash(h, { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(value.node), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) });
    h = crate::std_core_compare::mix_hash(h, { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&value.channel[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) });
    return h;
}

pub fn eq__ControlKey_ControlKey_(a: &crate::std_runtime_routing::ControlKey, b: &crate::std_runtime_routing::ControlKey) -> bool {
    if !(((a.node) == (b.node))) {
        return false;
    };
    if !((&a.channel[..] == &b.channel[..])) {
        return false;
    };
    return true;
}
