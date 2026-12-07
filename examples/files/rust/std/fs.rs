use crate::std_core_bytes::Bytes;
use crate::std_core_checked::Checked;
use crate::std_stream::Chunks;
use crate::std_core_iterator::Finished;
use crate::std_stream::InStream;
use crate::std_stream::InvalidUtf8;
use crate::std_stream::Lines;
use crate::std_stream::OutStream;
use crate::std_fs_path::Path;
use crate::std_stream::StreamFailed;
use crate::std_stream::Streams;
use crate::std_core_list::add_platform_;
use crate::std_core_checked::checked;
use crate::std_stream::chunks;
use crate::std_stream::close__Lines_;
use crate::std_stream::copy_stream;
use crate::std_core_checked::detach;
use crate::std_core_result::err;
use crate::std_stream::fill_from;
use crate::std_core_checked::ignore;
use crate::std_stream::lines;
use crate::std_core_bytes::mut_bytes;
use crate::std_stream::next__Lines_;
use crate::std_core_result::ok;


pub type FsError = crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>;

/// Factories for the host: one per arm of the union [platform-factory].
impl FsError {
    pub fn not_found(value: crate::std_fs::NotFound) -> Self {
        crate::unions::Union7::U1(value)
    }
    pub fn permission_denied(value: crate::std_fs::PermissionDenied) -> Self {
        crate::unions::Union7::U2(value)
    }
    pub fn already_exists(value: crate::std_fs::AlreadyExists) -> Self {
        crate::unions::Union7::U3(value)
    }
    pub fn not_a_directory(value: crate::std_fs::NotADirectory) -> Self {
        crate::unions::Union7::U4(value)
    }
    pub fn path_escapes(value: crate::std_fs::PathEscapes) -> Self {
        crate::unions::Union7::U5(value)
    }
    pub fn io_error(value: crate::std_fs::IoError) -> Self {
        crate::unions::Union7::U6(value)
    }
    pub fn streaming(value: crate::std_fs::Streaming) -> Self {
        crate::unions::Union7::U7(value)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NotFound {
    pub path: String,
}
crate::lent::lent_by_clone!([] NotFound);

impl crate::wire::__Wire_ for NotFound {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.path, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            path: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PermissionDenied {
    pub path: String,
}
crate::lent::lent_by_clone!([] PermissionDenied);

impl crate::wire::__Wire_ for PermissionDenied {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.path, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            path: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AlreadyExists {
    pub path: String,
}
crate::lent::lent_by_clone!([] AlreadyExists);

impl crate::wire::__Wire_ for AlreadyExists {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.path, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            path: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NotADirectory {
    pub path: String,
}
crate::lent::lent_by_clone!([] NotADirectory);

impl crate::wire::__Wire_ for NotADirectory {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.path, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            path: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PathEscapes {
    pub path: String,
}
crate::lent::lent_by_clone!([] PathEscapes);

impl crate::wire::__Wire_ for PathEscapes {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.path, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            path: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct IoError {
    pub path: String,
    pub message: String,
}
crate::lent::lent_by_clone!([] IoError);

impl crate::wire::__Wire_ for IoError {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.path, out);
        crate::wire::__Wire_::__enc_(&self.message, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            path: crate::wire::__Wire_::__dec_(r)?,
            message: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Streaming {
    pub error: crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>,
}
crate::lent::lent_by_clone!([] Streaming);

impl crate::wire::__Wire_ for Streaming {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.error, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            error: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn to_str(mut kind: crate::unions::Union7<&crate::std_fs::NotFound, &crate::std_fs::PermissionDenied, &crate::std_fs::AlreadyExists, &crate::std_fs::NotADirectory, &crate::std_fs::PathEscapes, &crate::std_fs::IoError, &crate::std_fs::Streaming>) -> String {
    return if matches!(kind, crate::unions::Union7::U1(_)) {
        let mut kind__1_ = match kind { crate::unions::Union7::U1(__v_) => __v_, _ => unreachable!() };
        return format!("no such file or directory: {}", kind__1_.path);
    } else if matches!(kind, crate::unions::Union7::U2(_)) {
        let mut kind__2_ = match kind { crate::unions::Union7::U2(__v_) => __v_, _ => unreachable!() };
        return format!("permission denied: {}", kind__2_.path);
    } else if matches!(kind, crate::unions::Union7::U3(_)) {
        let mut kind__3_ = match kind { crate::unions::Union7::U3(__v_) => __v_, _ => unreachable!() };
        return format!("already exists: {}", kind__3_.path);
    } else if matches!(kind, crate::unions::Union7::U4(_)) {
        let mut kind__4_ = match kind { crate::unions::Union7::U4(__v_) => __v_, _ => unreachable!() };
        return format!("not a directory: {}", kind__4_.path);
    } else if matches!(kind, crate::unions::Union7::U5(_)) {
        let mut kind__5_ = match kind { crate::unions::Union7::U5(__v_) => __v_, _ => unreachable!() };
        return format!("path escapes the root: {}", kind__5_.path);
    } else if matches!(kind, crate::unions::Union7::U6(_)) {
        let mut kind__6_ = match kind { crate::unions::Union7::U6(__v_) => __v_, _ => unreachable!() };
        return format!("io error: {}: {}", kind__6_.path, kind__6_.message);
    } else if matches!(kind, crate::unions::Union7::U7(_)) {
        let mut kind__7_ = match kind { crate::unions::Union7::U7(__v_) => __v_, _ => unreachable!() };
        return crate::std_stream::to_str((&kind__7_.error).as_ref());
    } else {
        panic!("salvo: unhandled union arm at std.fs:205:5");
    };
}

pub fn fs_stream_error(mut e: crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>) -> crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>> {
    return crate::std_core_checked::checked::<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>(crate::unions::Union7::U7(crate::std_fs::Streaming { error: crate::std_core_checked::detach::<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>(e) }));
}

#[derive(Clone, Debug, PartialEq)]
pub struct FileInfo {
    pub size: i64,
    pub is_dir: bool,
}
crate::lent::lent_by_clone!([] FileInfo);

impl crate::wire::__Wire_ for FileInfo {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.size, out);
        crate::wire::__Wire_::__enc_(&self.is_dir, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            size: crate::wire::__Wire_::__dec_(r)?,
            is_dir: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub trait __Stateless_Fs_: Send + Sync {
    fn open_read(&self, path: &crate::std_fs_path::Path) -> crate::unions::Union2<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>>;
    fn open_read_at(&self, path: &crate::std_fs_path::Path, offset: i64) -> crate::unions::Union2<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>>;
    fn open_write(&self, path: &crate::std_fs_path::Path) -> crate::unions::Union2<crate::std_stream::OutStream, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>>;
    fn open_append(&self, path: &crate::std_fs_path::Path) -> crate::unions::Union2<crate::std_stream::OutStream, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>>;
    fn exists(&self, path: &crate::std_fs_path::Path) -> bool;
    fn metadata(&self, path: &crate::std_fs_path::Path) -> crate::unions::Union2<crate::std_fs::FileInfo, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>>;
    fn list_dir(&self, path: &crate::std_fs_path::Path) -> crate::unions::Union2<Vec<String>, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>>;
    fn create_dirs(&self, path: &crate::std_fs_path::Path) -> crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>>;
    fn delete(&self, path: &crate::std_fs_path::Path) -> crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>>;
    fn rename_path(&self, from: &crate::std_fs_path::Path, to: &crate::std_fs_path::Path) -> crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>>;
}

pub trait __Stateful_Fs_: Send {
    fn open_read(&mut self, path: &crate::std_fs_path::Path) -> crate::unions::Union2<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>>;
    fn open_read_at(&mut self, path: &crate::std_fs_path::Path, offset: i64) -> crate::unions::Union2<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>>;
    fn open_write(&mut self, path: &crate::std_fs_path::Path) -> crate::unions::Union2<crate::std_stream::OutStream, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>>;
    fn open_append(&mut self, path: &crate::std_fs_path::Path) -> crate::unions::Union2<crate::std_stream::OutStream, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>>;
    fn exists(&mut self, path: &crate::std_fs_path::Path) -> bool;
    fn metadata(&mut self, path: &crate::std_fs_path::Path) -> crate::unions::Union2<crate::std_fs::FileInfo, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>>;
    fn list_dir(&mut self, path: &crate::std_fs_path::Path) -> crate::unions::Union2<Vec<String>, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>>;
    fn create_dirs(&mut self, path: &crate::std_fs_path::Path) -> crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>>;
    fn delete(&mut self, path: &crate::std_fs_path::Path) -> crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>>;
    fn rename_path(&mut self, from: &crate::std_fs_path::Path, to: &crate::std_fs_path::Path) -> crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>>;
}

pub struct Fs {
    inner: __Inner_Fs_,
}

pub enum __Inner_Fs_ {
    Shared(std::sync::Arc<dyn __Stateless_Fs_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_Fs_>>),
}

impl Clone for Fs {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_Fs_::Shared(h) => __Inner_Fs_::Shared(h.clone()),
            __Inner_Fs_::Locked(h) => __Inner_Fs_::Locked(h.clone()),
        } }
    }
}

impl Fs {
    pub fn shared<__H_: __Stateless_Fs_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Fs_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_Fs_>) -> Self {
        Self { inner: __Inner_Fs_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_Fs_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Fs_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_Fs_>>) -> Self {
        Self { inner: __Inner_Fs_::Locked(inner) }
    }
    pub fn open_read(&self, path: &crate::std_fs_path::Path) -> crate::unions::Union2<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>> {
        match &self.inner {
            __Inner_Fs_::Shared(h) => h.open_read(path),
            __Inner_Fs_::Locked(h) => h.lock().unwrap().open_read(path),
        }
    }
    pub fn open_read_at(&self, path: &crate::std_fs_path::Path, offset: i64) -> crate::unions::Union2<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>> {
        match &self.inner {
            __Inner_Fs_::Shared(h) => h.open_read_at(path, offset),
            __Inner_Fs_::Locked(h) => h.lock().unwrap().open_read_at(path, offset),
        }
    }
    pub fn open_write(&self, path: &crate::std_fs_path::Path) -> crate::unions::Union2<crate::std_stream::OutStream, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>> {
        match &self.inner {
            __Inner_Fs_::Shared(h) => h.open_write(path),
            __Inner_Fs_::Locked(h) => h.lock().unwrap().open_write(path),
        }
    }
    pub fn open_append(&self, path: &crate::std_fs_path::Path) -> crate::unions::Union2<crate::std_stream::OutStream, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>> {
        match &self.inner {
            __Inner_Fs_::Shared(h) => h.open_append(path),
            __Inner_Fs_::Locked(h) => h.lock().unwrap().open_append(path),
        }
    }
    pub fn exists(&self, path: &crate::std_fs_path::Path) -> bool {
        match &self.inner {
            __Inner_Fs_::Shared(h) => h.exists(path),
            __Inner_Fs_::Locked(h) => h.lock().unwrap().exists(path),
        }
    }
    pub fn metadata(&self, path: &crate::std_fs_path::Path) -> crate::unions::Union2<crate::std_fs::FileInfo, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>> {
        match &self.inner {
            __Inner_Fs_::Shared(h) => h.metadata(path),
            __Inner_Fs_::Locked(h) => h.lock().unwrap().metadata(path),
        }
    }
    pub fn list_dir(&self, path: &crate::std_fs_path::Path) -> crate::unions::Union2<Vec<String>, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>> {
        match &self.inner {
            __Inner_Fs_::Shared(h) => h.list_dir(path),
            __Inner_Fs_::Locked(h) => h.lock().unwrap().list_dir(path),
        }
    }
    pub fn create_dirs(&self, path: &crate::std_fs_path::Path) -> crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>> {
        match &self.inner {
            __Inner_Fs_::Shared(h) => h.create_dirs(path),
            __Inner_Fs_::Locked(h) => h.lock().unwrap().create_dirs(path),
        }
    }
    pub fn delete(&self, path: &crate::std_fs_path::Path) -> crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>> {
        match &self.inner {
            __Inner_Fs_::Shared(h) => h.delete(path),
            __Inner_Fs_::Locked(h) => h.lock().unwrap().delete(path),
        }
    }
    pub fn rename_path(&self, from: &crate::std_fs_path::Path, to: &crate::std_fs_path::Path) -> crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>> {
        match &self.inner {
            __Inner_Fs_::Shared(h) => h.rename_path(from, to),
            __Inner_Fs_::Locked(h) => h.lock().unwrap().rename_path(from, to),
        }
    }
}
crate::lent::lent_by_clone!([] Fs);

pub fn open_lines(fs_: &crate::std_fs::Fs, streams_: &crate::std_stream::Streams, path: &crate::std_fs_path::Path) -> crate::unions::Union2<crate::std_stream::Lines, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>> {
    let mut opened: crate::unions::Union2<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>> = fs_.open_read(path);
    if matches!(opened, crate::unions::Union2::U2(_)) {
        let mut opened__1_ = match opened { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        return crate::unions::Union2::U2(opened__1_);
    };
    let mut opened__2_ = match opened { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
    return crate::unions::Union2::U1(crate::std_core_result::ok::<crate::std_stream::Lines>(crate::std_stream::lines(opened__2_)));
}

pub fn open_chunks(fs_: &crate::std_fs::Fs, streams_: &crate::std_stream::Streams, path: &crate::std_fs_path::Path, mut size: i32) -> crate::unions::Union2<crate::std_stream::Chunks, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>> {
    let mut opened: crate::unions::Union2<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>> = fs_.open_read(path);
    if matches!(opened, crate::unions::Union2::U2(_)) {
        let mut opened__1_ = match opened { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        return crate::unions::Union2::U2(opened__1_);
    };
    let mut opened__2_ = match opened { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
    return crate::unions::Union2::U1(crate::std_core_result::ok::<crate::std_stream::Chunks>(crate::std_stream::chunks(opened__2_, size)));
}

pub fn read_to_str(fs_: &crate::std_fs::Fs, streams_: &crate::std_stream::Streams, path: &crate::std_fs_path::Path) -> crate::unions::Union2<String, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>> {
    let mut opened: crate::unions::Union2<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>> = fs_.open_read(path);
    if matches!(opened, crate::unions::Union2::U2(_)) {
        let mut opened__1_ = match opened { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        return crate::unions::Union2::U2(opened__1_);
    };
    let mut opened__2_ = match opened { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
    let mut s: crate::std_stream::InStream = opened__2_;
    let mut content: crate::unions::Union2<String, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> = streams_.read_all(&s);
    if matches!(content, crate::unions::Union2::U2(_)) {
        let mut content__3_ = match content { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        let mut closed: crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> = streams_.close__InStream_(s);
        if matches!(closed, crate::unions::Union2::U2(_)) {
            let mut closed__4_ = match closed { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
            crate::std_core_checked::ignore::<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>(closed__4_);
        };
        return crate::unions::Union2::U2(crate::std_core_result::err::<crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>>(crate::std_fs::fs_stream_error(content__3_)));
    };
    let mut closed: crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> = streams_.close__InStream_(s);
    if matches!(closed, crate::unions::Union2::U2(_)) {
        let mut closed__5_ = match closed { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        return crate::unions::Union2::U2(crate::std_core_result::err::<crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>>(crate::std_fs::fs_stream_error(closed__5_)));
    };
    let mut content__6_ = match content { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
    return crate::unions::Union2::U1(crate::std_core_result::ok::<String>(content__6_));
}

pub fn read_lines(fs_: &crate::std_fs::Fs, streams_: &crate::std_stream::Streams, path: &crate::std_fs_path::Path) -> crate::unions::Union2<Vec<String>, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>> {
    let mut opened: crate::unions::Union2<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>> = fs_.open_read(path);
    if matches!(opened, crate::unions::Union2::U2(_)) {
        let mut opened__1_ = match opened { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        return crate::unions::Union2::U2(opened__1_);
    };
    let mut opened__2_ = match opened { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
    let mut p: crate::std_stream::Lines = crate::std_stream::lines(opened__2_);
    let mut out: Vec<String> = vec![];
    loop {
        let mut __step__4_: crate::unions::Union2<String, crate::std_core_iterator::Finished> = crate::std_stream::next__Lines_(streams_, &mut p);
        if matches!(__step__4_, crate::unions::Union2::U1(_)) {
            let mut __emitted__5_ = match __step__4_ { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
            let mut line: String = __emitted__5_;
            crate::std_core_list::add_platform_::<String>(&mut out, line);
        } else {
            break;
        };
    }
    let mut closed: crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> = crate::std_stream::close__Lines_(streams_, p);
    if matches!(closed, crate::unions::Union2::U2(_)) {
        let mut closed__6_ = match closed { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        return crate::unions::Union2::U2(crate::std_core_result::err::<crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>>(crate::std_fs::fs_stream_error(closed__6_)));
    };
    let mut done: Vec<String> = out.clone();
    return crate::unions::Union2::U1(crate::std_core_result::ok::<Vec<String>>(done));
}

pub fn write_str(fs_: &crate::std_fs::Fs, streams_: &crate::std_stream::Streams, path: &crate::std_fs_path::Path, content: &str) -> crate::unions::Union2<i64, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>> {
    let mut opened: crate::unions::Union2<crate::std_stream::OutStream, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>> = fs_.open_write(path);
    if matches!(opened, crate::unions::Union2::U2(_)) {
        let mut opened__1_ = match opened { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        return crate::unions::Union2::U2(opened__1_);
    };
    let mut opened__2_ = match opened { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
    let mut s: crate::std_stream::OutStream = opened__2_;
    let mut written: i64 = streams_.write(&s, content);
    let mut closed: crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> = streams_.close__OutStream_(s);
    if matches!(closed, crate::unions::Union2::U2(_)) {
        let mut closed__3_ = match closed { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        return crate::unions::Union2::U2(crate::std_core_result::err::<crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>>(crate::std_fs::fs_stream_error(closed__3_)));
    };
    return crate::unions::Union2::U1(crate::std_core_result::ok::<i64>(written));
}

pub fn read_to_bytes(fs_: &crate::std_fs::Fs, streams_: &crate::std_stream::Streams, path: &crate::std_fs_path::Path) -> crate::unions::Union2<crate::std_core_bytes::Bytes, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>> {
    let mut opened: crate::unions::Union2<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>> = fs_.open_read(path);
    if matches!(opened, crate::unions::Union2::U2(_)) {
        let mut opened__1_ = match opened { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        return crate::unions::Union2::U2(opened__1_);
    };
    let mut opened__2_ = match opened { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
    let mut s: crate::std_stream::InStream = opened__2_;
    let mut buf: crate::std_core_bytes::Bytes = crate::std_core_bytes::mut_bytes(crate::lent::SalvoArray(vec![]));
    let mut filling: crate::unions::Union2<i64, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> = crate::std_stream::fill_from(streams_, &s, &mut buf);
    if matches!(filling, crate::unions::Union2::U2(_)) {
        let mut filling__3_ = match filling { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        let mut closed: crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> = streams_.close__InStream_(s);
        if matches!(closed, crate::unions::Union2::U2(_)) {
            let mut closed__4_ = match closed { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
            crate::std_core_checked::ignore::<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>(closed__4_);
        };
        return crate::unions::Union2::U2(crate::std_core_result::err::<crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>>(crate::std_fs::fs_stream_error(filling__3_)));
    };
    let mut closed: crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> = streams_.close__InStream_(s);
    if matches!(closed, crate::unions::Union2::U2(_)) {
        let mut closed__5_ = match closed { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        return crate::unions::Union2::U2(crate::std_core_result::err::<crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>>(crate::std_fs::fs_stream_error(closed__5_)));
    };
    let mut done: crate::std_core_bytes::Bytes = buf.clone();
    return crate::unions::Union2::U1(crate::std_core_result::ok::<crate::std_core_bytes::Bytes>(done));
}

pub fn write_bytes_to(fs_: &crate::std_fs::Fs, streams_: &crate::std_stream::Streams, path: &crate::std_fs_path::Path, data: &crate::std_core_bytes::Bytes) -> crate::unions::Union2<i64, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>> {
    let mut opened: crate::unions::Union2<crate::std_stream::OutStream, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>> = fs_.open_write(path);
    if matches!(opened, crate::unions::Union2::U2(_)) {
        let mut opened__1_ = match opened { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        return crate::unions::Union2::U2(opened__1_);
    };
    let mut opened__2_ = match opened { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
    let mut s: crate::std_stream::OutStream = opened__2_;
    let mut written: i64 = streams_.write_bytes(&s, data);
    let mut closed: crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> = streams_.close__OutStream_(s);
    if matches!(closed, crate::unions::Union2::U2(_)) {
        let mut closed__3_ = match closed { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        return crate::unions::Union2::U2(crate::std_core_result::err::<crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>>(crate::std_fs::fs_stream_error(closed__3_)));
    };
    return crate::unions::Union2::U1(crate::std_core_result::ok::<i64>(written));
}

pub fn copy_file(fs_: &crate::std_fs::Fs, streams_: &crate::std_stream::Streams, from: &crate::std_fs_path::Path, to: &crate::std_fs_path::Path) -> crate::unions::Union2<i64, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>> {
    let mut opened: crate::unions::Union2<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>> = fs_.open_read(from);
    if matches!(opened, crate::unions::Union2::U2(_)) {
        let mut opened__1_ = match opened { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        return crate::unions::Union2::U2(opened__1_);
    };
    let mut opened__2_ = match opened { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
    let mut s: crate::std_stream::InStream = opened__2_;
    let mut created: crate::unions::Union2<crate::std_stream::OutStream, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>> = fs_.open_write(to);
    if matches!(created, crate::unions::Union2::U2(_)) {
        let mut created__3_ = match created { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        let mut closed: crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> = streams_.close__InStream_(s);
        if matches!(closed, crate::unions::Union2::U2(_)) {
            let mut closed__4_ = match closed { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
            crate::std_core_checked::ignore::<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>(closed__4_);
        };
        return crate::unions::Union2::U2(created__3_);
    };
    let mut created__5_ = match created { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
    let mut w: crate::std_stream::OutStream = created__5_;
    let mut moved: crate::unions::Union2<i64, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> = crate::std_stream::copy_stream(streams_, &s, &w);
    let mut shut_w: crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> = streams_.close__OutStream_(w);
    let mut shut_s: crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> = streams_.close__InStream_(s);
    if matches!(moved, crate::unions::Union2::U2(_)) {
        let mut moved__6_ = match moved { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        if matches!(shut_w, crate::unions::Union2::U2(_)) {
            let mut shut_w__7_ = match shut_w { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
            crate::std_core_checked::ignore::<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>(shut_w__7_);
        };
        if matches!(shut_s, crate::unions::Union2::U2(_)) {
            let mut shut_s__8_ = match shut_s { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
            crate::std_core_checked::ignore::<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>(shut_s__8_);
        };
        return crate::unions::Union2::U2(crate::std_core_result::err::<crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>>(crate::std_fs::fs_stream_error(moved__6_)));
    };
    if matches!(shut_w, crate::unions::Union2::U2(_)) {
        let mut shut_w__9_ = match shut_w { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        if matches!(shut_s, crate::unions::Union2::U2(_)) {
            let mut shut_s__10_ = match shut_s { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
            crate::std_core_checked::ignore::<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>(shut_s__10_);
        };
        return crate::unions::Union2::U2(crate::std_core_result::err::<crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>>(crate::std_fs::fs_stream_error(shut_w__9_)));
    };
    if matches!(shut_s, crate::unions::Union2::U2(_)) {
        let mut shut_s__11_ = match shut_s { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        return crate::unions::Union2::U2(crate::std_core_result::err::<crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>>(crate::std_fs::fs_stream_error(shut_s__11_)));
    };
    let mut moved__12_ = match &moved { crate::unions::Union2::U1(__v_) => *__v_, _ => unreachable!() };
    return crate::unions::Union2::U1(crate::std_core_result::ok::<i64>(moved__12_));
}
