use crate::std_core_checked::Checked;
use crate::std_fs::FileInfo;
use crate::std_fs::FsError;
use crate::std_stream::InStream;
use crate::std_stream::OutStream;
use crate::std_fs_path::Path;
use crate::std_stream::Streams;
use crate::std_core_checked::checked;
use crate::std_fs_path::to_str;


pub trait __Stateless_RawFs_: Send + Sync {
    fn raw_open_read(&self, path: &str) -> crate::std_core_result::Result<i64, crate::std_fs::FsError>;
    fn raw_open_read_at(&self, path: &str, offset: i64) -> crate::std_core_result::Result<i64, crate::std_fs::FsError>;
    fn raw_open_write(&self, path: &str) -> crate::std_core_result::Result<i64, crate::std_fs::FsError>;
    fn raw_open_append(&self, path: &str) -> crate::std_core_result::Result<i64, crate::std_fs::FsError>;
    fn raw_exists(&self, path: &str) -> bool;
    fn raw_metadata(&self, path: &str) -> crate::std_core_result::Result<crate::std_fs::FileInfo, crate::std_fs::FsError>;
    fn raw_list_dir(&self, path: &str) -> crate::std_core_result::Result<Vec<String>, crate::std_fs::FsError>;
    fn raw_create_dirs(&self, path: &str) -> crate::std_core_result::Result<(), crate::std_fs::FsError>;
    fn raw_delete(&self, path: &str) -> crate::std_core_result::Result<(), crate::std_fs::FsError>;
    fn raw_rename_path(&self, from: &str, to: &str) -> crate::std_core_result::Result<(), crate::std_fs::FsError>;
}

pub trait __Stateful_RawFs_: Send {
    fn raw_open_read(&mut self, path: &str) -> crate::std_core_result::Result<i64, crate::std_fs::FsError>;
    fn raw_open_read_at(&mut self, path: &str, offset: i64) -> crate::std_core_result::Result<i64, crate::std_fs::FsError>;
    fn raw_open_write(&mut self, path: &str) -> crate::std_core_result::Result<i64, crate::std_fs::FsError>;
    fn raw_open_append(&mut self, path: &str) -> crate::std_core_result::Result<i64, crate::std_fs::FsError>;
    fn raw_exists(&mut self, path: &str) -> bool;
    fn raw_metadata(&mut self, path: &str) -> crate::std_core_result::Result<crate::std_fs::FileInfo, crate::std_fs::FsError>;
    fn raw_list_dir(&mut self, path: &str) -> crate::std_core_result::Result<Vec<String>, crate::std_fs::FsError>;
    fn raw_create_dirs(&mut self, path: &str) -> crate::std_core_result::Result<(), crate::std_fs::FsError>;
    fn raw_delete(&mut self, path: &str) -> crate::std_core_result::Result<(), crate::std_fs::FsError>;
    fn raw_rename_path(&mut self, from: &str, to: &str) -> crate::std_core_result::Result<(), crate::std_fs::FsError>;
}

pub struct RawFs {
    inner: __Inner_RawFs_,
}

pub enum __Inner_RawFs_ {
    Shared(std::sync::Arc<dyn __Stateless_RawFs_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_RawFs_>>),
}

impl Clone for RawFs {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_RawFs_::Shared(h) => __Inner_RawFs_::Shared(h.clone()),
            __Inner_RawFs_::Locked(h) => __Inner_RawFs_::Locked(h.clone()),
        } }
    }
}

impl RawFs {
    pub fn shared<__H_: __Stateless_RawFs_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_RawFs_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_RawFs_>) -> Self {
        Self { inner: __Inner_RawFs_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_RawFs_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_RawFs_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_RawFs_>>) -> Self {
        Self { inner: __Inner_RawFs_::Locked(inner) }
    }
    pub fn raw_open_read(&self, path: &str) -> crate::std_core_result::Result<i64, crate::std_fs::FsError> {
        match &self.inner {
            __Inner_RawFs_::Shared(h) => h.raw_open_read(path),
            __Inner_RawFs_::Locked(h) => h.lock().unwrap().raw_open_read(path),
        }
    }
    pub fn raw_open_read_at(&self, path: &str, offset: i64) -> crate::std_core_result::Result<i64, crate::std_fs::FsError> {
        match &self.inner {
            __Inner_RawFs_::Shared(h) => h.raw_open_read_at(path, offset),
            __Inner_RawFs_::Locked(h) => h.lock().unwrap().raw_open_read_at(path, offset),
        }
    }
    pub fn raw_open_write(&self, path: &str) -> crate::std_core_result::Result<i64, crate::std_fs::FsError> {
        match &self.inner {
            __Inner_RawFs_::Shared(h) => h.raw_open_write(path),
            __Inner_RawFs_::Locked(h) => h.lock().unwrap().raw_open_write(path),
        }
    }
    pub fn raw_open_append(&self, path: &str) -> crate::std_core_result::Result<i64, crate::std_fs::FsError> {
        match &self.inner {
            __Inner_RawFs_::Shared(h) => h.raw_open_append(path),
            __Inner_RawFs_::Locked(h) => h.lock().unwrap().raw_open_append(path),
        }
    }
    pub fn raw_exists(&self, path: &str) -> bool {
        match &self.inner {
            __Inner_RawFs_::Shared(h) => h.raw_exists(path),
            __Inner_RawFs_::Locked(h) => h.lock().unwrap().raw_exists(path),
        }
    }
    pub fn raw_metadata(&self, path: &str) -> crate::std_core_result::Result<crate::std_fs::FileInfo, crate::std_fs::FsError> {
        match &self.inner {
            __Inner_RawFs_::Shared(h) => h.raw_metadata(path),
            __Inner_RawFs_::Locked(h) => h.lock().unwrap().raw_metadata(path),
        }
    }
    pub fn raw_list_dir(&self, path: &str) -> crate::std_core_result::Result<Vec<String>, crate::std_fs::FsError> {
        match &self.inner {
            __Inner_RawFs_::Shared(h) => h.raw_list_dir(path),
            __Inner_RawFs_::Locked(h) => h.lock().unwrap().raw_list_dir(path),
        }
    }
    pub fn raw_create_dirs(&self, path: &str) -> crate::std_core_result::Result<(), crate::std_fs::FsError> {
        match &self.inner {
            __Inner_RawFs_::Shared(h) => h.raw_create_dirs(path),
            __Inner_RawFs_::Locked(h) => h.lock().unwrap().raw_create_dirs(path),
        }
    }
    pub fn raw_delete(&self, path: &str) -> crate::std_core_result::Result<(), crate::std_fs::FsError> {
        match &self.inner {
            __Inner_RawFs_::Shared(h) => h.raw_delete(path),
            __Inner_RawFs_::Locked(h) => h.lock().unwrap().raw_delete(path),
        }
    }
    pub fn raw_rename_path(&self, from: &str, to: &str) -> crate::std_core_result::Result<(), crate::std_fs::FsError> {
        match &self.inner {
            __Inner_RawFs_::Shared(h) => h.raw_rename_path(from, to),
            __Inner_RawFs_::Locked(h) => h.lock().unwrap().raw_rename_path(from, to),
        }
    }
}
crate::lent::lent_by_clone!([] RawFs);

/// The adapter a `use` of a platform handler of `RawFs` constructs [platform-abi].
pub struct __Platform_RawFs_<T>(pub T);
crate::lent::lent_by_ref!([T] __Platform_RawFs_<T>);

/// What a `platform handler` of `RawFs` implements [platform-abi].
pub trait RawFsPlatform: Send {
    fn raw_open_read(&mut self, path: &str) -> crate::std_core_result::Result<i64, crate::std_fs::FsError>;
    fn raw_open_read_at(&mut self, path: &str, offset: i64) -> crate::std_core_result::Result<i64, crate::std_fs::FsError>;
    fn raw_open_write(&mut self, path: &str) -> crate::std_core_result::Result<i64, crate::std_fs::FsError>;
    fn raw_open_append(&mut self, path: &str) -> crate::std_core_result::Result<i64, crate::std_fs::FsError>;
    fn raw_exists(&mut self, path: &str) -> bool;
    fn raw_metadata(&mut self, path: &str) -> crate::std_core_result::Result<crate::std_fs::FileInfo, crate::std_fs::FsError>;
    fn raw_list_dir(&mut self, path: &str) -> crate::std_core_result::Result<Vec<String>, crate::std_fs::FsError>;
    fn raw_create_dirs(&mut self, path: &str) -> crate::std_core_result::Result<(), crate::std_fs::FsError>;
    fn raw_delete(&mut self, path: &str) -> crate::std_core_result::Result<(), crate::std_fs::FsError>;
    fn raw_rename_path(&mut self, from: &str, to: &str) -> crate::std_core_result::Result<(), crate::std_fs::FsError>;
}

impl<T: RawFsPlatform> __Stateful_RawFs_ for __Platform_RawFs_<T> {
    fn raw_open_read(&mut self, path: &str) -> crate::std_core_result::Result<i64, crate::std_fs::FsError> {
        self.0.raw_open_read(path)
    }
    fn raw_open_read_at(&mut self, path: &str, offset: i64) -> crate::std_core_result::Result<i64, crate::std_fs::FsError> {
        self.0.raw_open_read_at(path, offset)
    }
    fn raw_open_write(&mut self, path: &str) -> crate::std_core_result::Result<i64, crate::std_fs::FsError> {
        self.0.raw_open_write(path)
    }
    fn raw_open_append(&mut self, path: &str) -> crate::std_core_result::Result<i64, crate::std_fs::FsError> {
        self.0.raw_open_append(path)
    }
    fn raw_exists(&mut self, path: &str) -> bool {
        self.0.raw_exists(path)
    }
    fn raw_metadata(&mut self, path: &str) -> crate::std_core_result::Result<crate::std_fs::FileInfo, crate::std_fs::FsError> {
        self.0.raw_metadata(path)
    }
    fn raw_list_dir(&mut self, path: &str) -> crate::std_core_result::Result<Vec<String>, crate::std_fs::FsError> {
        self.0.raw_list_dir(path)
    }
    fn raw_create_dirs(&mut self, path: &str) -> crate::std_core_result::Result<(), crate::std_fs::FsError> {
        self.0.raw_create_dirs(path)
    }
    fn raw_delete(&mut self, path: &str) -> crate::std_core_result::Result<(), crate::std_fs::FsError> {
        self.0.raw_delete(path)
    }
    fn raw_rename_path(&mut self, from: &str, to: &str) -> crate::std_core_result::Result<(), crate::std_fs::FsError> {
        self.0.raw_rename_path(from, to)
    }
}

/// Factories for the host: one per arm of the union [platform-factory].
pub struct RawOpenRead;

impl RawOpenRead {
    pub fn ok(value: i64) -> crate::std_core_result::Result<i64, crate::std_fs::FsError> {
        crate::std_core_result::Result::Ok(value)
    }
    pub fn err(value: crate::std_fs::FsError) -> crate::std_core_result::Result<i64, crate::std_fs::FsError> {
        crate::std_core_result::Result::Err(value, crate::trace::Trace::none())
    }
}

/// Factories for the host: one per arm of the union [platform-factory].
pub struct RawOpenReadAt;

impl RawOpenReadAt {
    pub fn ok(value: i64) -> crate::std_core_result::Result<i64, crate::std_fs::FsError> {
        crate::std_core_result::Result::Ok(value)
    }
    pub fn err(value: crate::std_fs::FsError) -> crate::std_core_result::Result<i64, crate::std_fs::FsError> {
        crate::std_core_result::Result::Err(value, crate::trace::Trace::none())
    }
}

/// Factories for the host: one per arm of the union [platform-factory].
pub struct RawOpenWrite;

impl RawOpenWrite {
    pub fn ok(value: i64) -> crate::std_core_result::Result<i64, crate::std_fs::FsError> {
        crate::std_core_result::Result::Ok(value)
    }
    pub fn err(value: crate::std_fs::FsError) -> crate::std_core_result::Result<i64, crate::std_fs::FsError> {
        crate::std_core_result::Result::Err(value, crate::trace::Trace::none())
    }
}

/// Factories for the host: one per arm of the union [platform-factory].
pub struct RawOpenAppend;

impl RawOpenAppend {
    pub fn ok(value: i64) -> crate::std_core_result::Result<i64, crate::std_fs::FsError> {
        crate::std_core_result::Result::Ok(value)
    }
    pub fn err(value: crate::std_fs::FsError) -> crate::std_core_result::Result<i64, crate::std_fs::FsError> {
        crate::std_core_result::Result::Err(value, crate::trace::Trace::none())
    }
}

/// Factories for the host: one per arm of the union [platform-factory].
pub struct RawMetadata;

impl RawMetadata {
    pub fn ok(value: crate::std_fs::FileInfo) -> crate::std_core_result::Result<crate::std_fs::FileInfo, crate::std_fs::FsError> {
        crate::std_core_result::Result::Ok(value)
    }
    pub fn err(value: crate::std_fs::FsError) -> crate::std_core_result::Result<crate::std_fs::FileInfo, crate::std_fs::FsError> {
        crate::std_core_result::Result::Err(value, crate::trace::Trace::none())
    }
}

/// Factories for the host: one per arm of the union [platform-factory].
pub struct RawListDir;

impl RawListDir {
    pub fn ok(value: Vec<String>) -> crate::std_core_result::Result<Vec<String>, crate::std_fs::FsError> {
        crate::std_core_result::Result::Ok(value)
    }
    pub fn err(value: crate::std_fs::FsError) -> crate::std_core_result::Result<Vec<String>, crate::std_fs::FsError> {
        crate::std_core_result::Result::Err(value, crate::trace::Trace::none())
    }
}

/// Factories for the host: one per arm of the union [platform-factory].
pub struct RawCreateDirs;

impl RawCreateDirs {
    pub fn ok(value: ()) -> crate::std_core_result::Result<(), crate::std_fs::FsError> {
        crate::std_core_result::Result::Ok(value)
    }
    pub fn err(value: crate::std_fs::FsError) -> crate::std_core_result::Result<(), crate::std_fs::FsError> {
        crate::std_core_result::Result::Err(value, crate::trace::Trace::none())
    }
}

/// Factories for the host: one per arm of the union [platform-factory].
pub struct RawDelete;

impl RawDelete {
    pub fn ok(value: ()) -> crate::std_core_result::Result<(), crate::std_fs::FsError> {
        crate::std_core_result::Result::Ok(value)
    }
    pub fn err(value: crate::std_fs::FsError) -> crate::std_core_result::Result<(), crate::std_fs::FsError> {
        crate::std_core_result::Result::Err(value, crate::trace::Trace::none())
    }
}

/// Factories for the host: one per arm of the union [platform-factory].
pub struct RawRenamePath;

impl RawRenamePath {
    pub fn ok(value: ()) -> crate::std_core_result::Result<(), crate::std_fs::FsError> {
        crate::std_core_result::Result::Ok(value)
    }
    pub fn err(value: crate::std_fs::FsError) -> crate::std_core_result::Result<(), crate::std_fs::FsError> {
        crate::std_core_result::Result::Err(value, crate::trace::Trace::none())
    }
}

pub type __Platform_HostRawFs_ = crate::std_fs_host::__Platform_RawFs_<crate::platform_std_fs_host::HostRawFs>;

impl __Platform_HostRawFs_ {
    pub fn new() -> Self {
        crate::std_fs_host::__Platform_RawFs_(crate::platform_std_fs_host::HostRawFs::new())
    }
}

#[derive(Clone)]
pub struct DefaultFs {
    __dep0_: crate::std_fs_host::RawFs,
    __dep1_: crate::std_stream::Streams,
}
crate::lent::lent_by_clone!([] DefaultFs);

impl DefaultFs {
    pub fn new(__dep0_: crate::std_fs_host::RawFs, __dep1_: crate::std_stream::Streams) -> Self {
        Self {
            __dep0_,
            __dep1_
        }
    }
}

impl crate::std_fs::__Stateless_Fs_ for DefaultFs {
    fn open_read(&self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> {
        let mut path_text: String = crate::std_fs_path::to_str(path);
        let mut r: crate::std_core_result::Result<i64, crate::std_fs::FsError> = self.__dep0_.raw_open_read(&path_text);
        return if matches!(r, crate::std_core_result::Result::Ok(_)) {
            let mut r_ok = match &r { crate::std_core_result::Result::Ok(__v_) => *__v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Ok(crate::std_stream::InStream { handle: r_ok })).returned_("returned\u{1f}std/fs/host:107:17\u{1f}std/fs/host/DefaultFs.open_read");
        } else if matches!(r, crate::std_core_result::Result::Err(_, ..)) {
            let mut r_err = match r { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Err(crate::std_core_checked::checked::<crate::std_fs::FsError>(r_err), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs/host:110:17\u{1f}std/fs/host/DefaultFs.open_read");
        } else {
            panic!("salvo: unhandled union arm at std/fs/host:105:9");
        };
    }
    fn open_read_at(&self, path: &crate::std_fs_path::Path, offset: i64) -> crate::std_core_result::Result<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> {
        let mut path_text: String = crate::std_fs_path::to_str(path);
        let mut r: crate::std_core_result::Result<i64, crate::std_fs::FsError> = self.__dep0_.raw_open_read_at(&path_text, offset);
        return if matches!(r, crate::std_core_result::Result::Ok(_)) {
            let mut r_ok2 = match &r { crate::std_core_result::Result::Ok(__v_) => *__v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Ok(crate::std_stream::InStream { handle: r_ok2 })).returned_("returned\u{1f}std/fs/host:120:17\u{1f}std/fs/host/DefaultFs.open_read_at");
        } else if matches!(r, crate::std_core_result::Result::Err(_, ..)) {
            let mut r_err2 = match r { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Err(crate::std_core_checked::checked::<crate::std_fs::FsError>(r_err2), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs/host:123:17\u{1f}std/fs/host/DefaultFs.open_read_at");
        } else {
            panic!("salvo: unhandled union arm at std/fs/host:118:9");
        };
    }
    fn open_write(&self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<crate::std_stream::OutStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> {
        let mut path_text: String = crate::std_fs_path::to_str(path);
        let mut r: crate::std_core_result::Result<i64, crate::std_fs::FsError> = self.__dep0_.raw_open_write(&path_text);
        return if matches!(r, crate::std_core_result::Result::Ok(_)) {
            let mut r_ok3 = match &r { crate::std_core_result::Result::Ok(__v_) => *__v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Ok(crate::std_stream::OutStream { handle: r_ok3 })).returned_("returned\u{1f}std/fs/host:133:17\u{1f}std/fs/host/DefaultFs.open_write");
        } else if matches!(r, crate::std_core_result::Result::Err(_, ..)) {
            let mut r_err3 = match r { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Err(crate::std_core_checked::checked::<crate::std_fs::FsError>(r_err3), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs/host:136:17\u{1f}std/fs/host/DefaultFs.open_write");
        } else {
            panic!("salvo: unhandled union arm at std/fs/host:131:9");
        };
    }
    fn open_append(&self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<crate::std_stream::OutStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> {
        let mut path_text: String = crate::std_fs_path::to_str(path);
        let mut r: crate::std_core_result::Result<i64, crate::std_fs::FsError> = self.__dep0_.raw_open_append(&path_text);
        return if matches!(r, crate::std_core_result::Result::Ok(_)) {
            let mut r_ok4 = match &r { crate::std_core_result::Result::Ok(__v_) => *__v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Ok(crate::std_stream::OutStream { handle: r_ok4 })).returned_("returned\u{1f}std/fs/host:146:17\u{1f}std/fs/host/DefaultFs.open_append");
        } else if matches!(r, crate::std_core_result::Result::Err(_, ..)) {
            let mut r_err4 = match r { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Err(crate::std_core_checked::checked::<crate::std_fs::FsError>(r_err4), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs/host:149:17\u{1f}std/fs/host/DefaultFs.open_append");
        } else {
            panic!("salvo: unhandled union arm at std/fs/host:144:9");
        };
    }
    fn exists(&self, path: &crate::std_fs_path::Path) -> bool {
        let mut path_text: String = crate::std_fs_path::to_str(path);
        return self.__dep0_.raw_exists(&path_text);
    }
    fn metadata(&self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<crate::std_fs::FileInfo, crate::std_core_checked::Checked<crate::std_fs::FsError>> {
        let mut path_text: String = crate::std_fs_path::to_str(path);
        let mut r: crate::std_core_result::Result<crate::std_fs::FileInfo, crate::std_fs::FsError> = self.__dep0_.raw_metadata(&path_text);
        return if matches!(r, crate::std_core_result::Result::Ok(_)) {
            let mut r_ok5 = match r { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Ok(r_ok5)).returned_("returned\u{1f}std/fs/host:164:17\u{1f}std/fs/host/DefaultFs.metadata");
        } else if matches!(r, crate::std_core_result::Result::Err(_, ..)) {
            let mut r_err5 = match r { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Err(crate::std_core_checked::checked::<crate::std_fs::FsError>(r_err5), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs/host:167:17\u{1f}std/fs/host/DefaultFs.metadata");
        } else {
            panic!("salvo: unhandled union arm at std/fs/host:162:9");
        };
    }
    fn list_dir(&self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<Vec<String>, crate::std_core_checked::Checked<crate::std_fs::FsError>> {
        let mut path_text: String = crate::std_fs_path::to_str(path);
        let mut r: crate::std_core_result::Result<Vec<String>, crate::std_fs::FsError> = self.__dep0_.raw_list_dir(&path_text);
        return if matches!(r, crate::std_core_result::Result::Ok(_)) {
            let mut r_ok6 = match r { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Ok(r_ok6)).returned_("returned\u{1f}std/fs/host:177:17\u{1f}std/fs/host/DefaultFs.list_dir");
        } else if matches!(r, crate::std_core_result::Result::Err(_, ..)) {
            let mut r_err6 = match r { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Err(crate::std_core_checked::checked::<crate::std_fs::FsError>(r_err6), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs/host:180:17\u{1f}std/fs/host/DefaultFs.list_dir");
        } else {
            panic!("salvo: unhandled union arm at std/fs/host:175:9");
        };
    }
    fn create_dirs(&self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_fs::FsError>> {
        let mut path_text: String = crate::std_fs_path::to_str(path);
        let mut r: crate::std_core_result::Result<(), crate::std_fs::FsError> = self.__dep0_.raw_create_dirs(&path_text);
        return if matches!(r, crate::std_core_result::Result::Ok(_)) {
            let mut r__1_ = match &r { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Ok(())).returned_("returned\u{1f}std/fs/host:190:17\u{1f}std/fs/host/DefaultFs.create_dirs");
        } else if matches!(r, crate::std_core_result::Result::Err(_, ..)) {
            let mut r_err7 = match r { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Err(crate::std_core_checked::checked::<crate::std_fs::FsError>(r_err7), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs/host:193:17\u{1f}std/fs/host/DefaultFs.create_dirs");
        } else {
            panic!("salvo: unhandled union arm at std/fs/host:188:9");
        };
    }
    fn delete(&self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_fs::FsError>> {
        let mut path_text: String = crate::std_fs_path::to_str(path);
        let mut r: crate::std_core_result::Result<(), crate::std_fs::FsError> = self.__dep0_.raw_delete(&path_text);
        return if matches!(r, crate::std_core_result::Result::Ok(_)) {
            let mut r__1_ = match &r { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Ok(())).returned_("returned\u{1f}std/fs/host:203:17\u{1f}std/fs/host/DefaultFs.delete");
        } else if matches!(r, crate::std_core_result::Result::Err(_, ..)) {
            let mut r_err8 = match r { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Err(crate::std_core_checked::checked::<crate::std_fs::FsError>(r_err8), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs/host:206:17\u{1f}std/fs/host/DefaultFs.delete");
        } else {
            panic!("salvo: unhandled union arm at std/fs/host:201:9");
        };
    }
    fn rename_path(&self, from: &crate::std_fs_path::Path, to: &crate::std_fs_path::Path) -> crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_fs::FsError>> {
        let mut from_text: String = crate::std_fs_path::to_str(from);
        let mut to_text: String = crate::std_fs_path::to_str(to);
        let mut r: crate::std_core_result::Result<(), crate::std_fs::FsError> = self.__dep0_.raw_rename_path(&from_text, &to_text);
        return if matches!(r, crate::std_core_result::Result::Ok(_)) {
            let mut r__1_ = match &r { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Ok(())).returned_("returned\u{1f}std/fs/host:217:17\u{1f}std/fs/host/DefaultFs.rename_path");
        } else if matches!(r, crate::std_core_result::Result::Err(_, ..)) {
            let mut r_err9 = match r { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Err(crate::std_core_checked::checked::<crate::std_fs::FsError>(r_err9), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs/host:220:17\u{1f}std/fs/host/DefaultFs.rename_path");
        } else {
            panic!("salvo: unhandled union arm at std/fs/host:215:9");
        };
    }
}
