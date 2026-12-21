use crate::std_core_bytes::Bytes;
use crate::std_core_checked::Checked;
use crate::std_stream::Chunks;
use crate::std_stream::InStream;
use crate::std_stream::Lines;
use crate::std_stream::Lines_close;
use crate::std_stream::Lines_next;
use crate::std_stream::OutStream;
use crate::std_fs_path::Path;
use crate::std_stream::StreamError;
use crate::std_stream::Streams;
use crate::std_core_list::add_platform_;
use crate::std_core_checked::checked;
use crate::std_stream::chunks;
use crate::std_stream::copy_stream;
use crate::std_core_checked::detach;
use crate::std_stream::fill_from;
use crate::std_core_checked::ignore;
use crate::std_stream::lines;
use crate::std_core_bytes::mut_bytes;


#[derive(Clone, Debug, PartialEq)]
pub enum FsError {
    NotFound(crate::std_fs::NotFound),
    PermissionDenied(crate::std_fs::PermissionDenied),
    AlreadyExists(crate::std_fs::AlreadyExists),
    NotADirectory(crate::std_fs::NotADirectory),
    PathEscapes(crate::std_fs::PathEscapes),
    IoError(crate::std_fs::IoError),
    Streaming(crate::std_fs::Streaming),
}
crate::lent::lent_by_clone!([] FsError);

impl crate::wire::__Wire_ for FsError {
    fn __arm_(&self) -> Option<String> {
        Some(match self {
            FsError::NotFound(_) => "NotFound",
            FsError::PermissionDenied(_) => "PermissionDenied",
            FsError::AlreadyExists(_) => "AlreadyExists",
            FsError::NotADirectory(_) => "NotADirectory",
            FsError::PathEscapes(_) => "PathEscapes",
            FsError::IoError(_) => "IoError",
            FsError::Streaming(_) => "Streaming",
        }.to_string())
    }
    fn __name_() -> String {
        "FsError".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            FsError::NotFound(v) => {
                crate::wire::__enc_name_("NotFound", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            FsError::PermissionDenied(v) => {
                crate::wire::__enc_name_("PermissionDenied", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            FsError::AlreadyExists(v) => {
                crate::wire::__enc_name_("AlreadyExists", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            FsError::NotADirectory(v) => {
                crate::wire::__enc_name_("NotADirectory", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            FsError::PathEscapes(v) => {
                crate::wire::__enc_name_("PathEscapes", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            FsError::IoError(v) => {
                crate::wire::__enc_name_("IoError", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            FsError::Streaming(v) => {
                crate::wire::__enc_name_("Streaming", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "NotFound" => Some(FsError::NotFound(crate::wire::__Wire_::__dec_(r)?)),
            "PermissionDenied" => Some(FsError::PermissionDenied(crate::wire::__Wire_::__dec_(r)?)),
            "AlreadyExists" => Some(FsError::AlreadyExists(crate::wire::__Wire_::__dec_(r)?)),
            "NotADirectory" => Some(FsError::NotADirectory(crate::wire::__Wire_::__dec_(r)?)),
            "PathEscapes" => Some(FsError::PathEscapes(crate::wire::__Wire_::__dec_(r)?)),
            "IoError" => Some(FsError::IoError(crate::wire::__Wire_::__dec_(r)?)),
            "Streaming" => Some(FsError::Streaming(crate::wire::__Wire_::__dec_(r)?)),
            _ => None,
        }
    }
}

/// Factories for the host: one per arm of the union [platform-factory].
impl FsError {
    pub fn not_found(value: crate::std_fs::NotFound) -> Self {
        crate::std_fs::FsError::NotFound(value)
    }
    pub fn permission_denied(value: crate::std_fs::PermissionDenied) -> Self {
        crate::std_fs::FsError::PermissionDenied(value)
    }
    pub fn already_exists(value: crate::std_fs::AlreadyExists) -> Self {
        crate::std_fs::FsError::AlreadyExists(value)
    }
    pub fn not_a_directory(value: crate::std_fs::NotADirectory) -> Self {
        crate::std_fs::FsError::NotADirectory(value)
    }
    pub fn path_escapes(value: crate::std_fs::PathEscapes) -> Self {
        crate::std_fs::FsError::PathEscapes(value)
    }
    pub fn io_error(value: crate::std_fs::IoError) -> Self {
        crate::std_fs::FsError::IoError(value)
    }
    pub fn streaming(value: crate::std_fs::Streaming) -> Self {
        crate::std_fs::FsError::Streaming(value)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NotFound {
    pub path: String,
}
crate::lent::lent_by_clone!([] NotFound);

impl crate::wire::__Wire_ for NotFound {
    fn __name_() -> String {
        "NotFound".to_string()
    }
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
    fn __name_() -> String {
        "PermissionDenied".to_string()
    }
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
    fn __name_() -> String {
        "AlreadyExists".to_string()
    }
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
    fn __name_() -> String {
        "NotADirectory".to_string()
    }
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
    fn __name_() -> String {
        "PathEscapes".to_string()
    }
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
    fn __name_() -> String {
        "IoError".to_string()
    }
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
    pub error: crate::std_stream::StreamError,
}
crate::lent::lent_by_clone!([] Streaming);

impl crate::wire::__Wire_ for Streaming {
    fn __name_() -> String {
        "Streaming".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.error, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            error: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn to_str(kind: &crate::std_fs::FsError) -> String {
    return if matches!(kind, crate::std_fs::FsError::NotFound(_)) {
        let mut kind_notfound = match &kind { crate::std_fs::FsError::NotFound(__v_) => __v_, _ => unreachable!() };
        return format!("no such file or directory: {}", kind_notfound.path);
    } else if matches!(kind, crate::std_fs::FsError::PermissionDenied(_)) {
        let mut kind_permissiondenied = match &kind { crate::std_fs::FsError::PermissionDenied(__v_) => __v_, _ => unreachable!() };
        return format!("permission denied: {}", kind_permissiondenied.path);
    } else if matches!(kind, crate::std_fs::FsError::AlreadyExists(_)) {
        let mut kind_alreadyexists = match &kind { crate::std_fs::FsError::AlreadyExists(__v_) => __v_, _ => unreachable!() };
        return format!("already exists: {}", kind_alreadyexists.path);
    } else if matches!(kind, crate::std_fs::FsError::NotADirectory(_)) {
        let mut kind_notadirectory = match &kind { crate::std_fs::FsError::NotADirectory(__v_) => __v_, _ => unreachable!() };
        return format!("not a directory: {}", kind_notadirectory.path);
    } else if matches!(kind, crate::std_fs::FsError::PathEscapes(_)) {
        let mut kind_pathescapes = match &kind { crate::std_fs::FsError::PathEscapes(__v_) => __v_, _ => unreachable!() };
        return format!("path escapes the root: {}", kind_pathescapes.path);
    } else if matches!(kind, crate::std_fs::FsError::IoError(_)) {
        let mut kind_ioerror = match &kind { crate::std_fs::FsError::IoError(__v_) => __v_, _ => unreachable!() };
        return format!("io error: {}: {}", kind_ioerror.path, kind_ioerror.message);
    } else if matches!(kind, crate::std_fs::FsError::Streaming(_)) {
        let mut kind_streaming = match &kind { crate::std_fs::FsError::Streaming(__v_) => __v_, _ => unreachable!() };
        return crate::std_stream::to_str(&kind_streaming.error);
    } else {
        panic!("salvo: unhandled union arm at std/fs:205:5");
    };
}

pub fn fs_stream_error(mut e: crate::std_core_checked::Checked<crate::std_stream::StreamError>) -> crate::std_core_checked::Checked<crate::std_fs::FsError> {
    return crate::std_core_checked::checked::<crate::std_fs::FsError>(crate::std_fs::FsError::Streaming(crate::std_fs::Streaming { error: crate::std_core_checked::detach::<crate::std_stream::StreamError>(e) }));
}

#[derive(Clone, Debug, PartialEq)]
pub struct FileInfo {
    pub size: i64,
    pub is_dir: bool,
}
crate::lent::lent_by_clone!([] FileInfo);

impl crate::wire::__Wire_ for FileInfo {
    fn __name_() -> String {
        "FileInfo".to_string()
    }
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
    fn open_read(&self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::std_fs::FsError>>;
    fn open_read_at(&self, path: &crate::std_fs_path::Path, offset: i64) -> crate::std_core_result::Result<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::std_fs::FsError>>;
    fn open_write(&self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<crate::std_stream::OutStream, crate::std_core_checked::Checked<crate::std_fs::FsError>>;
    fn open_append(&self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<crate::std_stream::OutStream, crate::std_core_checked::Checked<crate::std_fs::FsError>>;
    fn exists(&self, path: &crate::std_fs_path::Path) -> bool;
    fn metadata(&self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<crate::std_fs::FileInfo, crate::std_core_checked::Checked<crate::std_fs::FsError>>;
    fn list_dir(&self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<Vec<String>, crate::std_core_checked::Checked<crate::std_fs::FsError>>;
    fn create_dirs(&self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_fs::FsError>>;
    fn delete(&self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_fs::FsError>>;
    fn rename_path(&self, from: &crate::std_fs_path::Path, to: &crate::std_fs_path::Path) -> crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_fs::FsError>>;
}

pub trait __Stateful_Fs_: Send {
    fn open_read(&mut self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::std_fs::FsError>>;
    fn open_read_at(&mut self, path: &crate::std_fs_path::Path, offset: i64) -> crate::std_core_result::Result<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::std_fs::FsError>>;
    fn open_write(&mut self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<crate::std_stream::OutStream, crate::std_core_checked::Checked<crate::std_fs::FsError>>;
    fn open_append(&mut self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<crate::std_stream::OutStream, crate::std_core_checked::Checked<crate::std_fs::FsError>>;
    fn exists(&mut self, path: &crate::std_fs_path::Path) -> bool;
    fn metadata(&mut self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<crate::std_fs::FileInfo, crate::std_core_checked::Checked<crate::std_fs::FsError>>;
    fn list_dir(&mut self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<Vec<String>, crate::std_core_checked::Checked<crate::std_fs::FsError>>;
    fn create_dirs(&mut self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_fs::FsError>>;
    fn delete(&mut self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_fs::FsError>>;
    fn rename_path(&mut self, from: &crate::std_fs_path::Path, to: &crate::std_fs_path::Path) -> crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_fs::FsError>>;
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
    pub fn open_read(&self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> {
        match &self.inner {
            __Inner_Fs_::Shared(h) => h.open_read(path),
            __Inner_Fs_::Locked(h) => h.lock().unwrap().open_read(path),
        }
    }
    pub fn open_read_at(&self, path: &crate::std_fs_path::Path, offset: i64) -> crate::std_core_result::Result<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> {
        match &self.inner {
            __Inner_Fs_::Shared(h) => h.open_read_at(path, offset),
            __Inner_Fs_::Locked(h) => h.lock().unwrap().open_read_at(path, offset),
        }
    }
    pub fn open_write(&self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<crate::std_stream::OutStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> {
        match &self.inner {
            __Inner_Fs_::Shared(h) => h.open_write(path),
            __Inner_Fs_::Locked(h) => h.lock().unwrap().open_write(path),
        }
    }
    pub fn open_append(&self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<crate::std_stream::OutStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> {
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
    pub fn metadata(&self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<crate::std_fs::FileInfo, crate::std_core_checked::Checked<crate::std_fs::FsError>> {
        match &self.inner {
            __Inner_Fs_::Shared(h) => h.metadata(path),
            __Inner_Fs_::Locked(h) => h.lock().unwrap().metadata(path),
        }
    }
    pub fn list_dir(&self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<Vec<String>, crate::std_core_checked::Checked<crate::std_fs::FsError>> {
        match &self.inner {
            __Inner_Fs_::Shared(h) => h.list_dir(path),
            __Inner_Fs_::Locked(h) => h.lock().unwrap().list_dir(path),
        }
    }
    pub fn create_dirs(&self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_fs::FsError>> {
        match &self.inner {
            __Inner_Fs_::Shared(h) => h.create_dirs(path),
            __Inner_Fs_::Locked(h) => h.lock().unwrap().create_dirs(path),
        }
    }
    pub fn delete(&self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_fs::FsError>> {
        match &self.inner {
            __Inner_Fs_::Shared(h) => h.delete(path),
            __Inner_Fs_::Locked(h) => h.lock().unwrap().delete(path),
        }
    }
    pub fn rename_path(&self, from: &crate::std_fs_path::Path, to: &crate::std_fs_path::Path) -> crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_fs::FsError>> {
        match &self.inner {
            __Inner_Fs_::Shared(h) => h.rename_path(from, to),
            __Inner_Fs_::Locked(h) => h.lock().unwrap().rename_path(from, to),
        }
    }
}
crate::lent::lent_by_clone!([] Fs);

pub fn open_lines(fs_: &crate::std_fs::Fs, streams_: &crate::std_stream::Streams, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<crate::std_stream::Lines, crate::std_core_checked::Checked<crate::std_fs::FsError>> {
    let mut opened: crate::std_core_result::Result<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> = fs_.open_read(path);
    return if matches!(opened, crate::std_core_result::Result::Err(_, ..)) {
        let __trace3_: crate::trace::Trace = (opened).__trace_();
        let mut opened__1_ = match opened { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        return ((crate::std_core_result::Result::Err(opened__1_, crate::trace::Trace::none())).with_trace_(__trace3_.clone())).returned_("returned\u{1f}std/fs:349:13\u{1f}std/fs/open_lines");
    } else if matches!(opened, crate::std_core_result::Result::Ok(_)) {
        let mut opened_ok = match opened { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        return (crate::std_core_result::Result::Ok(crate::std_stream::lines(opened_ok))).returned_("returned\u{1f}std/fs:352:13\u{1f}std/fs/open_lines");
    } else {
        panic!("salvo: unhandled union arm at std/fs:347:5");
    };
}

pub fn open_chunks(fs_: &crate::std_fs::Fs, streams_: &crate::std_stream::Streams, path: &crate::std_fs_path::Path, mut size: i32) -> crate::std_core_result::Result<crate::std_stream::Chunks, crate::std_core_checked::Checked<crate::std_fs::FsError>> {
    let mut opened: crate::std_core_result::Result<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> = fs_.open_read(path);
    return if matches!(opened, crate::std_core_result::Result::Err(_, ..)) {
        let __trace3_: crate::trace::Trace = (opened).__trace_();
        let mut opened__1_ = match opened { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        return ((crate::std_core_result::Result::Err(opened__1_, crate::trace::Trace::none())).with_trace_(__trace3_.clone())).returned_("returned\u{1f}std/fs:394:13\u{1f}std/fs/open_chunks");
    } else if matches!(opened, crate::std_core_result::Result::Ok(_)) {
        let mut opened_ok2 = match opened { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        return (crate::std_core_result::Result::Ok(crate::std_stream::chunks(opened_ok2, size))).returned_("returned\u{1f}std/fs:397:13\u{1f}std/fs/open_chunks");
    } else {
        panic!("salvo: unhandled union arm at std/fs:392:5");
    };
}

pub fn read_to_str(fs_: &crate::std_fs::Fs, streams_: &crate::std_stream::Streams, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<String, crate::std_core_checked::Checked<crate::std_fs::FsError>> {
    let mut opened: crate::std_core_result::Result<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> = fs_.open_read(path);
    return if matches!(opened, crate::std_core_result::Result::Err(_, ..)) {
        let __trace3_: crate::trace::Trace = (opened).__trace_();
        let mut opened__1_ = match opened { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        return ((crate::std_core_result::Result::Err(opened__1_, crate::trace::Trace::none())).with_trace_(__trace3_.clone())).returned_("returned\u{1f}std/fs:431:13\u{1f}std/fs/read_to_str");
    } else if matches!(opened, crate::std_core_result::Result::Ok(_)) {
        let mut opened_ok3 = match opened { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        let mut s: crate::std_stream::InStream = opened_ok3;
        let mut content: crate::std_core_result::Result<String, crate::std_core_checked::Checked<crate::std_stream::StreamError>> = streams_.read_all(&s);
        if matches!(content, crate::std_core_result::Result::Err(_, ..)) {
            let mut content_err = match content { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            let mut closed: crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> = streams_.in_close(s);
            if matches!(closed, crate::std_core_result::Result::Err(_, ..)) {
                let mut closed_err = match closed { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
                crate::std_core_checked::ignore::<crate::std_stream::StreamError>(closed_err);
            };
            return (crate::std_core_result::Result::Err(crate::std_fs::fs_stream_error(content_err), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs:444:21\u{1f}std/fs/read_to_str");
        } else if matches!(content, crate::std_core_result::Result::Ok(_)) {
            let mut content_ok = match content { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
            let mut closed: crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> = streams_.in_close(s);
            if matches!(closed, crate::std_core_result::Result::Err(_, ..)) {
                let mut closed_err2 = match closed { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
                return (crate::std_core_result::Result::Err(crate::std_fs::fs_stream_error(closed_err2), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs:449:25\u{1f}std/fs/read_to_str");
            };
            return (crate::std_core_result::Result::Ok(content_ok)).returned_("returned\u{1f}std/fs:451:21\u{1f}std/fs/read_to_str");
        } else {
            panic!("salvo: unhandled union arm at std/fs:436:13");
        }
    } else {
        panic!("salvo: unhandled union arm at std/fs:429:5");
    };
}

pub fn read_lines(fs_: &crate::std_fs::Fs, streams_: &crate::std_stream::Streams, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<Vec<String>, crate::std_core_checked::Checked<crate::std_fs::FsError>> {
    let mut opened: crate::std_core_result::Result<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> = fs_.open_read(path);
    return if matches!(opened, crate::std_core_result::Result::Err(_, ..)) {
        let __trace3_: crate::trace::Trace = (opened).__trace_();
        let mut opened__1_ = match opened { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        return ((crate::std_core_result::Result::Err(opened__1_, crate::trace::Trace::none())).with_trace_(__trace3_.clone())).returned_("returned\u{1f}std/fs:484:13\u{1f}std/fs/read_lines");
    } else if matches!(opened, crate::std_core_result::Result::Ok(_)) {
        let mut opened_ok4 = match opened { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        let mut p: crate::std_stream::Lines = crate::std_stream::lines(opened_ok4);
        let mut out: Vec<String> = vec![];
        loop {
            let mut __step__3_: Option<String> = crate::std_stream::Lines_next(streams_, &mut p);
            if __step__3_.is_some() {
                let mut __emitted__4_ = __step__3_.unwrap();
                let mut line: String = __emitted__4_;
                crate::std_core_list::add_platform_::<String>(&mut out, line);
            } else {
                break;
            };
        }
        let mut closed: crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> = crate::std_stream::Lines_close(streams_, p);
        if matches!(closed, crate::std_core_result::Result::Err(_, ..)) {
            let mut closed_err3 = match closed { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Err(crate::std_fs::fs_stream_error(closed_err3), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs:494:17\u{1f}std/fs/read_lines");
        };
        let mut done: Vec<String> = out.clone();
        return (crate::std_core_result::Result::Ok(done)).returned_("returned\u{1f}std/fs:497:13\u{1f}std/fs/read_lines");
    } else {
        panic!("salvo: unhandled union arm at std/fs:482:5");
    };
}

pub fn write_str(fs_: &crate::std_fs::Fs, streams_: &crate::std_stream::Streams, path: &crate::std_fs_path::Path, content: &str) -> crate::std_core_result::Result<i64, crate::std_core_checked::Checked<crate::std_fs::FsError>> {
    let mut opened: crate::std_core_result::Result<crate::std_stream::OutStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> = fs_.open_write(path);
    return if matches!(opened, crate::std_core_result::Result::Err(_, ..)) {
        let __trace3_: crate::trace::Trace = (opened).__trace_();
        let mut opened__1_ = match opened { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        return ((crate::std_core_result::Result::Err(opened__1_, crate::trace::Trace::none())).with_trace_(__trace3_.clone())).returned_("returned\u{1f}std/fs:524:13\u{1f}std/fs/write_str");
    } else if matches!(opened, crate::std_core_result::Result::Ok(_)) {
        let mut opened_ok5 = match opened { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        let mut s: crate::std_stream::OutStream = opened_ok5;
        let mut written: i64 = streams_.write(&s, content);
        let mut closed: crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> = streams_.out_close(s);
        if matches!(closed, crate::std_core_result::Result::Err(_, ..)) {
            let mut closed_err4 = match closed { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Err(crate::std_fs::fs_stream_error(closed_err4), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs:531:17\u{1f}std/fs/write_str");
        };
        return (crate::std_core_result::Result::Ok(written)).returned_("returned\u{1f}std/fs:533:13\u{1f}std/fs/write_str");
    } else {
        panic!("salvo: unhandled union arm at std/fs:522:5");
    };
}

pub fn read_to_bytes(fs_: &crate::std_fs::Fs, streams_: &crate::std_stream::Streams, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<crate::std_core_bytes::Bytes, crate::std_core_checked::Checked<crate::std_fs::FsError>> {
    let mut opened: crate::std_core_result::Result<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> = fs_.open_read(path);
    return if matches!(opened, crate::std_core_result::Result::Err(_, ..)) {
        let __trace3_: crate::trace::Trace = (opened).__trace_();
        let mut opened__1_ = match opened { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        return ((crate::std_core_result::Result::Err(opened__1_, crate::trace::Trace::none())).with_trace_(__trace3_.clone())).returned_("returned\u{1f}std/fs:560:13\u{1f}std/fs/read_to_bytes");
    } else if matches!(opened, crate::std_core_result::Result::Ok(_)) {
        let mut opened_ok6 = match opened { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        let mut s: crate::std_stream::InStream = opened_ok6;
        let mut buf: crate::std_core_bytes::Bytes = crate::std_core_bytes::mut_bytes(crate::lent::SalvoArray(vec![]));
        let mut filling: crate::std_core_result::Result<i64, crate::std_core_checked::Checked<crate::std_stream::StreamError>> = crate::std_stream::fill_from(streams_, &s, &mut buf);
        if matches!(filling, crate::std_core_result::Result::Err(_, ..)) {
            let mut filling_err = match filling { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            let mut closed: crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> = streams_.in_close(s);
            if matches!(closed, crate::std_core_result::Result::Err(_, ..)) {
                let mut closed_err5 = match closed { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
                crate::std_core_checked::ignore::<crate::std_stream::StreamError>(closed_err5);
            };
            return (crate::std_core_result::Result::Err(crate::std_fs::fs_stream_error(filling_err), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs:571:17\u{1f}std/fs/read_to_bytes");
        };
        let mut closed: crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> = streams_.in_close(s);
        if matches!(closed, crate::std_core_result::Result::Err(_, ..)) {
            let mut closed_err6 = match closed { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Err(crate::std_fs::fs_stream_error(closed_err6), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs:575:17\u{1f}std/fs/read_to_bytes");
        };
        let mut done: crate::std_core_bytes::Bytes = buf.clone();
        return (crate::std_core_result::Result::Ok(done)).returned_("returned\u{1f}std/fs:578:13\u{1f}std/fs/read_to_bytes");
    } else {
        panic!("salvo: unhandled union arm at std/fs:558:5");
    };
}

pub fn write_bytes_to(fs_: &crate::std_fs::Fs, streams_: &crate::std_stream::Streams, path: &crate::std_fs_path::Path, data: &crate::std_core_bytes::Bytes) -> crate::std_core_result::Result<i64, crate::std_core_checked::Checked<crate::std_fs::FsError>> {
    let mut opened: crate::std_core_result::Result<crate::std_stream::OutStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> = fs_.open_write(path);
    return if matches!(opened, crate::std_core_result::Result::Err(_, ..)) {
        let __trace3_: crate::trace::Trace = (opened).__trace_();
        let mut opened__1_ = match opened { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        return ((crate::std_core_result::Result::Err(opened__1_, crate::trace::Trace::none())).with_trace_(__trace3_.clone())).returned_("returned\u{1f}std/fs:602:13\u{1f}std/fs/write_bytes_to");
    } else if matches!(opened, crate::std_core_result::Result::Ok(_)) {
        let mut opened_ok7 = match opened { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        let mut s: crate::std_stream::OutStream = opened_ok7;
        let mut written: i64 = streams_.write_bytes(&s, data);
        let mut closed: crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> = streams_.out_close(s);
        if matches!(closed, crate::std_core_result::Result::Err(_, ..)) {
            let mut closed_err7 = match closed { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Err(crate::std_fs::fs_stream_error(closed_err7), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs:609:17\u{1f}std/fs/write_bytes_to");
        };
        return (crate::std_core_result::Result::Ok(written)).returned_("returned\u{1f}std/fs:611:13\u{1f}std/fs/write_bytes_to");
    } else {
        panic!("salvo: unhandled union arm at std/fs:600:5");
    };
}

pub fn copy_file(fs_: &crate::std_fs::Fs, streams_: &crate::std_stream::Streams, from: &crate::std_fs_path::Path, to: &crate::std_fs_path::Path) -> crate::std_core_result::Result<i64, crate::std_core_checked::Checked<crate::std_fs::FsError>> {
    let mut opened: crate::std_core_result::Result<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> = fs_.open_read(from);
    return if matches!(opened, crate::std_core_result::Result::Err(_, ..)) {
        let __trace3_: crate::trace::Trace = (opened).__trace_();
        let mut opened__1_ = match opened { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        return ((crate::std_core_result::Result::Err(opened__1_, crate::trace::Trace::none())).with_trace_(__trace3_.clone())).returned_("returned\u{1f}std/fs:643:13\u{1f}std/fs/copy_file");
    } else if matches!(opened, crate::std_core_result::Result::Ok(_)) {
        let mut opened_ok8 = match opened { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        let mut s: crate::std_stream::InStream = opened_ok8;
        let mut created: crate::std_core_result::Result<crate::std_stream::OutStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> = fs_.open_write(to);
        if matches!(created, crate::std_core_result::Result::Err(_, ..)) {
            let __trace8_: crate::trace::Trace = (created).__trace_();
            let mut created__2_ = match created { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            let mut closed: crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> = streams_.in_close(s);
            if matches!(closed, crate::std_core_result::Result::Err(_, ..)) {
                let mut closed_err8 = match closed { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
                crate::std_core_checked::ignore::<crate::std_stream::StreamError>(closed_err8);
            };
            return ((crate::std_core_result::Result::Err(created__2_, crate::trace::Trace::none())).with_trace_(__trace8_.clone())).returned_("returned\u{1f}std/fs:654:21\u{1f}std/fs/copy_file");
        } else if matches!(created, crate::std_core_result::Result::Ok(_)) {
            let mut created_ok = match created { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
            let mut w: crate::std_stream::OutStream = created_ok;
            let mut moved: crate::std_core_result::Result<i64, crate::std_core_checked::Checked<crate::std_stream::StreamError>> = crate::std_stream::copy_stream(streams_, &s, &w);
            let mut shut_w: crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> = streams_.out_close(w);
            let mut shut_s: crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> = streams_.in_close(s);
            if matches!(moved, crate::std_core_result::Result::Err(_, ..)) {
                let mut moved_err = match moved { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
                if matches!(shut_w, crate::std_core_result::Result::Err(_, ..)) {
                    let mut shut_w_err = match shut_w { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
                    crate::std_core_checked::ignore::<crate::std_stream::StreamError>(shut_w_err);
                };
                if matches!(shut_s, crate::std_core_result::Result::Err(_, ..)) {
                    let mut shut_s_err = match shut_s { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
                    crate::std_core_checked::ignore::<crate::std_stream::StreamError>(shut_s_err);
                };
                return (crate::std_core_result::Result::Err(crate::std_fs::fs_stream_error(moved_err), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs:672:29\u{1f}std/fs/copy_file");
            } else if matches!(moved, crate::std_core_result::Result::Ok(_)) {
                let mut moved_ok = match &moved { crate::std_core_result::Result::Ok(__v_) => *__v_, _ => unreachable!() };
                if matches!(shut_w, crate::std_core_result::Result::Err(_, ..)) {
                    let mut shut_w_err2 = match shut_w { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
                    if matches!(shut_s, crate::std_core_result::Result::Err(_, ..)) {
                        let mut shut_s_err2 = match shut_s { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
                        crate::std_core_checked::ignore::<crate::std_stream::StreamError>(shut_s_err2);
                    };
                    return (crate::std_core_result::Result::Err(crate::std_fs::fs_stream_error(shut_w_err2), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs:679:33\u{1f}std/fs/copy_file");
                };
                if matches!(shut_s, crate::std_core_result::Result::Err(_, ..)) {
                    let mut shut_s_err3 = match shut_s { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
                    return (crate::std_core_result::Result::Err(crate::std_fs::fs_stream_error(shut_s_err3), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs:682:33\u{1f}std/fs/copy_file");
                };
                return (crate::std_core_result::Result::Ok(moved_ok)).returned_("returned\u{1f}std/fs:684:29\u{1f}std/fs/copy_file");
            } else {
                panic!("salvo: unhandled union arm at std/fs:664:21");
            }
        } else {
            panic!("salvo: unhandled union arm at std/fs:648:13");
        }
    } else {
        panic!("salvo: unhandled union arm at std/fs:641:5");
    };
}
