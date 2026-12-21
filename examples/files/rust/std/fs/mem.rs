use crate::std_core_bytes::Bytes;
use crate::std_core_checked::Checked;
use crate::std_fs::FileInfo;
use crate::std_fs::FsError;
use crate::std_stream::InStream;
use crate::std_stream::InvalidUtf8;
use crate::std_fs::IoError;
use crate::std_core_map::Map;
use crate::std_core_map::MapEntriesIter;
use crate::std_core_map::MapEntriesIter_next;
use crate::std_core_map::MapEntry;
use crate::std_core_map::Map_Mut_new_platform_;
use crate::std_core_map::Map_get_platform_;
use crate::std_fs::NotADirectory;
use crate::std_fs::NotFound;
use crate::std_stream::OutStream;
use crate::std_stream::Packet;
use crate::std_fs_path::Path;
use crate::std_stream::Read;
use crate::std_stream::Read_End_;
use crate::std_core_set::Set;
use crate::std_core_set::Set_Mut_new_platform_;
use crate::std_core_string::Str_append_platform_;
use crate::std_core_string::Str_index_of_platform_;
use crate::std_core_string::Str_substr_platform_;
use crate::std_stream::StreamError;
use crate::std_stream::StreamFailed;
use crate::std_core_set::add_platform_;
use crate::std_core_bytes::append_platform_;
use crate::std_core_string::byte_size_platform_;
use crate::std_core_checked::checked;
use crate::std_core_map::contains_key_platform_;
use crate::std_stream::fresh_handle;
use crate::std_core_bytes::get_platform_;
use crate::std_core_checked::ignore;
use crate::std_core_map::iter;
use crate::std_core_bytes::mut_bytes;
use crate::std_core_map::put_platform_;
use crate::std_core_map::remove_platform_;
use crate::std_core_bytes::size_platform_;
use crate::std_core_bytes::slice_platform_;
use crate::std_core_list::sort;
use crate::std_core_string::starts_with_platform_;
use crate::std_core_bytes::str_of_bytes_platform_;
use crate::std_core_bytes::to_bytes_platform_;
use crate::std_core_set::to_list_platform_;
use crate::std_fs_path::to_str;
use crate::std_core_string::trim_prefix_platform_;
use crate::std_core_string::trim_suffix_platform_;


#[derive(Clone, Debug, PartialEq)]
pub struct MemRead {
    pub source: String,
    pub data: crate::std_core_bytes::Bytes,
    pub at: i32,
    pub failed: bool,
}
crate::lent::lent_by_clone!([] MemRead);

impl crate::wire::__Wire_ for MemRead {
    fn __name_() -> String {
        "MemRead".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.source, out);
        crate::wire::__Wire_::__enc_(&self.data, out);
        crate::wire::__Wire_::__enc_(&self.at, out);
        crate::wire::__Wire_::__enc_(&self.failed, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            source: crate::wire::__Wire_::__dec_(r)?,
            data: crate::wire::__Wire_::__dec_(r)?,
            at: crate::wire::__Wire_::__dec_(r)?,
            failed: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MemWrite {
    pub path: String,
    pub buffer: crate::std_core_bytes::Bytes,
}
crate::lent::lent_by_clone!([] MemWrite);

impl crate::wire::__Wire_ for MemWrite {
    fn __name_() -> String {
        "MemWrite".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.path, out);
        crate::wire::__Wire_::__enc_(&self.buffer, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            path: crate::wire::__Wire_::__dec_(r)?,
            buffer: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub struct MemFs {
    files: crate::std_core_map::Map<String, crate::std_core_bytes::Bytes>,
    reads: crate::std_core_map::Map<i64, crate::std_fs_mem::MemRead>,
    writes: crate::std_core_map::Map<i64, crate::std_fs_mem::MemWrite>,
}
crate::lent::lent_by_ref!([] MemFs);

impl MemFs {
    pub fn new() -> Self {
        Self {
            files: crate::std_core_map::Map_Mut_new_platform_::<String, crate::std_core_bytes::Bytes>(crate::lent::SalvoArray(vec![]), &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..])),
            reads: crate::std_core_map::Map_Mut_new_platform_::<i64, crate::std_fs_mem::MemRead>(crate::lent::SalvoArray(vec![]), &mut |__a0_: i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i64, __a1_: i64| ((__a0_) == (__a1_))),
            writes: crate::std_core_map::Map_Mut_new_platform_::<i64, crate::std_fs_mem::MemWrite>(crate::lent::SalvoArray(vec![]), &mut |__a0_: i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i64, __a1_: i64| ((__a0_) == (__a1_)))
        }
    }
}

impl crate::std_fs::__Stateful_Fs_ for MemFs {
    fn open_read(&mut self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> {
        let mut path_text: String = crate::std_fs_path::to_str(path);
        let mut content: Option<&crate::std_core_bytes::Bytes> = { match crate::std_core_map::Map_get_platform_(&self.files, &path_text, &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..])) { Some(__l1__) => Some(&self.files[__l1__]), None => None } };
        if content.is_none() {
            return (crate::std_core_result::Result::Err(crate::std_core_checked::checked::<crate::std_fs::FsError>(crate::std_fs::FsError::NotFound(crate::std_fs::NotFound { path: (path_text).to_string() })), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs/mem:120:13\u{1f}std/fs/mem/MemFs.open_read");
        };
        let mut handle: i64 = crate::std_stream::fresh_handle();
        let mut content_some = content.unwrap();
        crate::std_core_map::put_platform_::<i64, crate::std_fs_mem::MemRead>(&mut self.reads, handle, crate::std_fs_mem::MemRead { source: (path_text).to_string(), data: (content_some).clone(), at: 0i32, failed: false }, &mut |__a0_: i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i64, __a1_: i64| ((__a0_) == (__a1_)));
        return (crate::std_core_result::Result::Ok(crate::std_stream::InStream { handle: handle })).returned_("returned\u{1f}std/fs/mem:125:9\u{1f}std/fs/mem/MemFs.open_read");
    }
    fn open_read_at(&mut self, path: &crate::std_fs_path::Path, offset: i64) -> crate::std_core_result::Result<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> {
        let mut path_text: String = crate::std_fs_path::to_str(path);
        let mut content: Option<&crate::std_core_bytes::Bytes> = { match crate::std_core_map::Map_get_platform_(&self.files, &path_text, &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..])) { Some(__l1__) => Some(&self.files[__l1__]), None => None } };
        if content.is_none() {
            return (crate::std_core_result::Result::Err(crate::std_core_checked::checked::<crate::std_fs::FsError>(crate::std_fs::FsError::NotFound(crate::std_fs::NotFound { path: (path_text).to_string() })), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs/mem:132:13\u{1f}std/fs/mem/MemFs.open_read_at");
        };
        let mut at: i32 = ((offset) as i32);
        if (at < 0i32) {
            at = 0i32;
        };
        let mut content_some2 = content.unwrap();
        let mut end: i32 = crate::std_core_bytes::size_platform_(content_some2);
        if (at > end) {
            at = end;
        };
        let mut handle: i64 = crate::std_stream::fresh_handle();
        crate::std_core_map::put_platform_::<i64, crate::std_fs_mem::MemRead>(&mut self.reads, handle, crate::std_fs_mem::MemRead { source: (path_text).to_string(), data: (content_some2).clone(), at: at, failed: false }, &mut |__a0_: i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i64, __a1_: i64| ((__a0_) == (__a1_)));
        return (crate::std_core_result::Result::Ok(crate::std_stream::InStream { handle: handle })).returned_("returned\u{1f}std/fs/mem:148:9\u{1f}std/fs/mem/MemFs.open_read_at");
    }
    fn open_write(&mut self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<crate::std_stream::OutStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> {
        let mut path_text: String = crate::std_fs_path::to_str(path);
        let mut handle: i64 = crate::std_stream::fresh_handle();
        let mut empty: crate::std_core_bytes::Bytes = crate::std_core_bytes::mut_bytes(crate::lent::SalvoArray(vec![]));
        crate::std_core_map::put_platform_::<i64, crate::std_fs_mem::MemWrite>(&mut self.writes, handle, crate::std_fs_mem::MemWrite { path: (path_text).to_string(), buffer: empty }, &mut |__a0_: i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i64, __a1_: i64| ((__a0_) == (__a1_)));
        return (crate::std_core_result::Result::Ok(crate::std_stream::OutStream { handle: handle })).returned_("returned\u{1f}std/fs/mem:156:9\u{1f}std/fs/mem/MemFs.open_write");
    }
    fn open_append(&mut self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<crate::std_stream::OutStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> {
        let mut path_text: String = crate::std_fs_path::to_str(path);
        let mut existing: Option<&crate::std_core_bytes::Bytes> = { match crate::std_core_map::Map_get_platform_(&self.files, &path_text, &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..])) { Some(__l1__) => Some(&self.files[__l1__]), None => None } };
        let mut start: crate::std_core_bytes::Bytes = crate::std_core_bytes::mut_bytes(crate::lent::SalvoArray(vec![]));
        if existing.is_none() {
        } else if existing.is_some() {
            let mut existing_some = existing.unwrap();
            crate::std_core_bytes::append_platform_(&mut start, existing_some);
        };
        let mut handle: i64 = crate::std_stream::fresh_handle();
        crate::std_core_map::put_platform_::<i64, crate::std_fs_mem::MemWrite>(&mut self.writes, handle, crate::std_fs_mem::MemWrite { path: (path_text).to_string(), buffer: start }, &mut |__a0_: i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i64, __a1_: i64| ((__a0_) == (__a1_)));
        return (crate::std_core_result::Result::Ok(crate::std_stream::OutStream { handle: handle })).returned_("returned\u{1f}std/fs/mem:170:9\u{1f}std/fs/mem/MemFs.open_append");
    }
    fn exists(&mut self, path: &crate::std_fs_path::Path) -> bool {
        let mut path_text: String = crate::std_fs_path::to_str(path);
        if crate::std_core_map::contains_key_platform_::<String, crate::std_core_bytes::Bytes>(&self.files, &path_text, &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..])) {
            return true;
        };
        return crate::std_fs_mem::fs_has_children(&self.files, &path_text);
    }
    fn metadata(&mut self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<crate::std_fs::FileInfo, crate::std_core_checked::Checked<crate::std_fs::FsError>> {
        let mut path_text: String = crate::std_fs_path::to_str(path);
        let mut content: Option<&crate::std_core_bytes::Bytes> = { match crate::std_core_map::Map_get_platform_(&self.files, &path_text, &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..])) { Some(__l1__) => Some(&self.files[__l1__]), None => None } };
        if content.is_none() {
            if crate::std_fs_mem::fs_has_children(&self.files, &path_text) {
                return (crate::std_core_result::Result::Ok(crate::std_fs::FileInfo { size: 0i64, is_dir: true })).returned_("returned\u{1f}std/fs/mem:186:17\u{1f}std/fs/mem/MemFs.metadata");
            };
            return (crate::std_core_result::Result::Err(crate::std_core_checked::checked::<crate::std_fs::FsError>(crate::std_fs::FsError::NotFound(crate::std_fs::NotFound { path: (path_text).to_string() })), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs/mem:188:13\u{1f}std/fs/mem/MemFs.metadata");
        };
        let mut content_some3 = content.unwrap();
        return (crate::std_core_result::Result::Ok(crate::std_fs::FileInfo { size: ((crate::std_core_bytes::size_platform_(content_some3)) as i64), is_dir: false })).returned_("returned\u{1f}std/fs/mem:191:9\u{1f}std/fs/mem/MemFs.metadata");
    }
    fn list_dir(&mut self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<Vec<String>, crate::std_core_checked::Checked<crate::std_fs::FsError>> {
        let mut path_text: String = crate::std_fs_path::to_str(path);
        if crate::std_core_map::contains_key_platform_::<String, crate::std_core_bytes::Bytes>(&self.files, &path_text, &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..])) {
            return (crate::std_core_result::Result::Err(crate::std_core_checked::checked::<crate::std_fs::FsError>(crate::std_fs::FsError::NotADirectory(crate::std_fs::NotADirectory { path: (path_text).to_string() })), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs/mem:197:13\u{1f}std/fs/mem/MemFs.list_dir");
        };
        if !(crate::std_fs_mem::fs_has_children(&self.files, &path_text)) {
            return (crate::std_core_result::Result::Err(crate::std_core_checked::checked::<crate::std_fs::FsError>(crate::std_fs::FsError::NotFound(crate::std_fs::NotFound { path: (path_text).to_string() })), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs/mem:200:13\u{1f}std/fs/mem/MemFs.list_dir");
        };
        let mut names: crate::std_core_set::Set<String> = crate::std_core_set::Set_Mut_new_platform_::<String>(crate::lent::SalvoArray(vec![]), &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..]));
        let mut prefix: String = format!("{}/", path_text);
        let mut __pass__1_: crate::std_core_map::MapEntriesIter<'_, String, crate::std_core_bytes::Bytes> = crate::std_core_map::iter(&self.files);
        loop {
            let mut __step__2_: Option<crate::std_core_map::MapEntry<'_, String, crate::std_core_bytes::Bytes>> = crate::std_core_map::MapEntriesIter_next(&mut __pass__1_);
            if __step__2_.is_some() {
                let mut __emitted__3_ = __step__2_.unwrap();
                let mut __elem__4_: crate::std_core_map::MapEntry<'_, String, crate::std_core_bytes::Bytes> = __emitted__3_;
                let mut key: &str = __elem__4_.key;
                if crate::std_core_string::starts_with_platform_(key, &prefix) {
                    let mut rest: String = crate::std_core_string::trim_prefix_platform_(key, &prefix);
                    let mut cut: Option<i32> = crate::std_core_string::Str_index_of_platform_(&rest, &String::from("/"));
                    let mut name: String = rest.clone();
                    if cut.is_some() {
                        let mut cut_int = cut.unwrap();
                        let mut head: Option<&str> = crate::std_core_string::Str_substr_platform_(&rest, 0i32, cut_int);
                        if head.is_some() {
                            let mut head_str = head.unwrap();
                            name = (head_str).to_string();
                        };
                    };
                    Some(crate::std_core_set::add_platform_::<String>(&mut names, (name).to_string(), &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..])));
                };
            } else {
                break;
            };
        }
        let mut sorted: Vec<String> = crate::std_core_list::sort::<String>(&crate::std_core_set::to_list_platform_::<String>(&names), &mut |__a0_: &str, __a1_: &str| (Ord::cmp(&__a0_[..], &__a1_[..]) as i32));
        return (crate::std_core_result::Result::Ok(sorted)).returned_("returned\u{1f}std/fs/mem:221:9\u{1f}std/fs/mem/MemFs.list_dir");
    }
    fn create_dirs(&mut self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_fs::FsError>> {
        let mut path_text: String = crate::std_fs_path::to_str(path);
        return (crate::std_core_result::Result::Ok(())).returned_("returned\u{1f}std/fs/mem:228:9\u{1f}std/fs/mem/MemFs.create_dirs");
    }
    fn delete(&mut self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_fs::FsError>> {
        let mut path_text: String = crate::std_fs_path::to_str(path);
        if crate::std_core_map::contains_key_platform_::<String, crate::std_core_bytes::Bytes>(&self.files, &path_text, &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..])) {
            crate::std_core_map::remove_platform_::<String, crate::std_core_bytes::Bytes>(&mut self.files, &path_text, &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..]));
            return (crate::std_core_result::Result::Ok(())).returned_("returned\u{1f}std/fs/mem:235:13\u{1f}std/fs/mem/MemFs.delete");
        };
        if crate::std_fs_mem::fs_has_children(&self.files, &path_text) {
            return (crate::std_core_result::Result::Err(crate::std_core_checked::checked::<crate::std_fs::FsError>(crate::std_fs::FsError::IoError(crate::std_fs::IoError { path: (path_text).to_string(), message: String::from("directory not empty") })), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs/mem:238:13\u{1f}std/fs/mem/MemFs.delete");
        };
        return (crate::std_core_result::Result::Err(crate::std_core_checked::checked::<crate::std_fs::FsError>(crate::std_fs::FsError::NotFound(crate::std_fs::NotFound { path: (path_text).to_string() })), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs/mem:240:9\u{1f}std/fs/mem/MemFs.delete");
    }
    fn rename_path(&mut self, from: &crate::std_fs_path::Path, to: &crate::std_fs_path::Path) -> crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_fs::FsError>> {
        let mut from_text: String = crate::std_fs_path::to_str(from);
        let mut to_text: String = crate::std_fs_path::to_str(to);
        let mut content: Option<&crate::std_core_bytes::Bytes> = { match crate::std_core_map::Map_get_platform_(&self.files, &from_text, &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..])) { Some(__l1__) => Some(&self.files[__l1__]), None => None } };
        if content.is_none() {
            return (crate::std_core_result::Result::Err(crate::std_core_checked::checked::<crate::std_fs::FsError>(crate::std_fs::FsError::NotFound(crate::std_fs::NotFound { path: (from_text).to_string() })), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs/mem:248:13\u{1f}std/fs/mem/MemFs.rename_path");
        };
        let mut content_some4 = content.unwrap();
        let mut bytes: crate::std_core_bytes::Bytes = (content_some4).clone();
        crate::std_core_map::remove_platform_::<String, crate::std_core_bytes::Bytes>(&mut self.files, &from_text, &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..]));
        crate::std_core_map::put_platform_::<String, crate::std_core_bytes::Bytes>(&mut self.files, (to_text).to_string(), bytes, &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..]));
        return (crate::std_core_result::Result::Ok(())).returned_("returned\u{1f}std/fs/mem:254:9\u{1f}std/fs/mem/MemFs.rename_path");
    }
}

impl crate::std_stream::__Stateful_Streams_ for MemFs {
    fn read_line(&mut self, s: &crate::std_stream::InStream) -> Option<String> {
        return crate::std_fs_mem::mem_read_line(&mut self.reads, s.handle);
    }
    fn read_all(&mut self, s: &crate::std_stream::InStream) -> crate::std_core_result::Result<String, crate::std_core_checked::Checked<crate::std_stream::StreamError>> {
        return (crate::std_fs_mem::mem_read_all(&mut self.reads, s.handle)).returned_("returned\u{1f}std/fs/mem:265:9\u{1f}std/fs/mem/MemFs.read_all");
    }
    fn read_bytes(&mut self, s: &crate::std_stream::InStream, max: i32) -> crate::std_core_result::Result<crate::std_core_bytes::Bytes, crate::std_core_checked::Checked<crate::std_stream::StreamError>> {
        return (crate::std_fs_mem::mem_read_bytes(&mut self.reads, s.handle, max)).returned_("returned\u{1f}std/fs/mem:269:9\u{1f}std/fs/mem/MemFs.read_bytes");
    }
    fn read_to_bytes(&mut self, s: &crate::std_stream::InStream, buf: &mut crate::std_core_bytes::Bytes, max: i32) -> crate::std_core_result::Result<i32, crate::std_core_checked::Checked<crate::std_stream::StreamError>> {
        let mut got: crate::std_core_result::Result<crate::std_core_bytes::Bytes, crate::std_core_checked::Checked<crate::std_stream::StreamError>> = crate::std_fs_mem::mem_read_bytes(&mut self.reads, s.handle, max);
        return if matches!(got, crate::std_core_result::Result::Err(_, ..)) {
            let __trace3_: crate::trace::Trace = (got).__trace_();
            let mut got__1_ = match got { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            return ((crate::std_core_result::Result::Err(got__1_, crate::trace::Trace::none())).with_trace_(__trace3_.clone())).returned_("returned\u{1f}std/fs/mem:280:17\u{1f}std/fs/mem/MemFs.read_to_bytes");
        } else if matches!(got, crate::std_core_result::Result::Ok(_)) {
            let mut got_ok = match &got { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
            let mut data = got_ok;
            crate::std_core_bytes::append_platform_(&mut *buf, data);
            return (crate::std_core_result::Result::Ok(crate::std_core_bytes::size_platform_(data))).returned_("returned\u{1f}std/fs/mem:285:17\u{1f}std/fs/mem/MemFs.read_to_bytes");
        } else {
            panic!("salvo: unhandled union arm at std/fs/mem:278:9");
        };
    }
    fn read_to_str(&mut self, s: &crate::std_stream::InStream, buf: &mut String) -> crate::std_core_result::Result<i64, crate::std_core_checked::Checked<crate::std_stream::StreamError>> {
        let mut got: crate::std_core_result::Result<String, crate::std_core_checked::Checked<crate::std_stream::StreamError>> = crate::std_fs_mem::mem_read_all(&mut self.reads, s.handle);
        return if matches!(got, crate::std_core_result::Result::Err(_, ..)) {
            let __trace3_: crate::trace::Trace = (got).__trace_();
            let mut got__1_ = match got { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            return ((crate::std_core_result::Result::Err(got__1_, crate::trace::Trace::none())).with_trace_(__trace3_.clone())).returned_("returned\u{1f}std/fs/mem:294:17\u{1f}std/fs/mem/MemFs.read_to_str");
        } else if matches!(got, crate::std_core_result::Result::Ok(_)) {
            let mut got_ok2 = match &got { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
            let mut text = got_ok2;
            crate::std_core_string::Str_append_platform_(&mut *buf, text);
            return (crate::std_core_result::Result::Ok(crate::std_core_string::byte_size_platform_(text))).returned_("returned\u{1f}std/fs/mem:299:17\u{1f}std/fs/mem/MemFs.read_to_str");
        } else {
            panic!("salvo: unhandled union arm at std/fs/mem:292:9");
        };
    }
    fn read_line_to(&mut self, s: &crate::std_stream::InStream, buf: &mut String) -> bool {
        let mut line: Option<String> = crate::std_fs_mem::mem_read_line(&mut self.reads, s.handle);
        return if line.is_some() {
            let mut line_str = line.as_ref().unwrap();
            crate::std_core_string::Str_append_platform_(&mut *buf, line_str);
            return true;
        } else if line.is_none() {
            return false;
        } else {
            panic!("salvo: unhandled union arm at std/fs/mem:306:9");
        };
    }
    fn in_position(&mut self, s: &crate::std_stream::InStream) -> i64 {
        return (({
            let mut __proj__1_: crate::std_fs_mem::MemRead = crate::std_fs_mem::mem_read_state(&self.reads, s.handle);
            __proj__1_.at
        }) as i64);
    }
    fn in_close(&mut self, s: crate::std_stream::InStream) -> crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> {
        let mut open: crate::std_fs_mem::MemRead = crate::std_fs_mem::mem_read_state(&self.reads, s.handle);
        let mut failed: bool = open.failed;
        let mut source: String = (open.source).to_string();
        crate::std_core_map::remove_platform_::<i64, crate::std_fs_mem::MemRead>(&mut self.reads, s.handle, &mut |__a0_: i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i64, __a1_: i64| ((__a0_) == (__a1_)));
        if failed {
            return (crate::std_core_result::Result::Err(crate::std_core_checked::checked::<crate::std_stream::StreamError>(crate::std_stream::StreamError::InvalidUtf8(crate::std_stream::InvalidUtf8 { source: source })), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs/mem:328:13\u{1f}std/fs/mem/MemFs.in_close");
        };
        return (crate::std_core_result::Result::Ok(())).returned_("returned\u{1f}std/fs/mem:330:9\u{1f}std/fs/mem/MemFs.in_close");
    }
    fn write(&mut self, s: &crate::std_stream::OutStream, text: &str) -> i64 {
        return crate::std_fs_mem::mem_append(&mut self.writes, s.handle, &crate::std_core_bytes::to_bytes_platform_(text));
    }
    fn write_line(&mut self, s: &crate::std_stream::OutStream, text: &str) -> i64 {
        return crate::std_fs_mem::mem_append(&mut self.writes, s.handle, &crate::std_core_bytes::to_bytes_platform_(&format!("{}\n", text)));
    }
    fn write_bytes(&mut self, s: &crate::std_stream::OutStream, data: &crate::std_core_bytes::Bytes) -> i64 {
        return crate::std_fs_mem::mem_append(&mut self.writes, s.handle, &(data).clone());
    }
    fn out_position(&mut self, s: &crate::std_stream::OutStream) -> i64 {
        return ((crate::std_core_bytes::size_platform_(&{
            let mut __proj__1_: crate::std_fs_mem::MemWrite = crate::std_fs_mem::mem_write_state(&self.writes, s.handle);
            __proj__1_.buffer
        })) as i64);
    }
    fn flush(&mut self, s: &crate::std_stream::OutStream) -> crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> {
        let mut open: crate::std_fs_mem::MemWrite = crate::std_fs_mem::mem_write_state(&self.writes, s.handle);
        crate::std_core_map::put_platform_::<String, crate::std_core_bytes::Bytes>(&mut self.files, (open.path).to_string(), (open.buffer).clone(), &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..]));
        return (crate::std_core_result::Result::Ok(())).returned_("returned\u{1f}std/fs/mem:389:9\u{1f}std/fs/mem/MemFs.flush");
    }
    fn out_close(&mut self, s: crate::std_stream::OutStream) -> crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_stream::StreamError>> {
        let mut open: crate::std_fs_mem::MemWrite = crate::std_fs_mem::mem_write_state(&self.writes, s.handle);
        crate::std_core_map::put_platform_::<String, crate::std_core_bytes::Bytes>(&mut self.files, (open.path).to_string(), (open.buffer).clone(), &mut |__a0_: &str| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..]));
        crate::std_core_map::remove_platform_::<i64, crate::std_fs_mem::MemWrite>(&mut self.writes, s.handle, &mut |__a0_: i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i64, __a1_: i64| ((__a0_) == (__a1_)));
        return (crate::std_core_result::Result::Ok(())).returned_("returned\u{1f}std/fs/mem:396:9\u{1f}std/fs/mem/MemFs.out_close");
    }
    fn receive(&mut self, s: crate::std_stream::InStream, reply: crate::scheduler::SalvoReply) {
        let mut got: crate::std_core_result::Result<crate::std_core_bytes::Bytes, crate::std_core_checked::Checked<crate::std_stream::StreamError>> = crate::std_fs_mem::mem_read_bytes(&mut self.reads, s.handle, 65536i32);
        if matches!(got, crate::std_core_result::Result::Err(_, ..)) {
            let mut got_err = match got { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            let mut open: crate::std_fs_mem::MemRead = crate::std_fs_mem::mem_read_state(&self.reads, s.handle);
            crate::std_core_map::remove_platform_::<i64, crate::std_fs_mem::MemRead>(&mut self.reads, s.handle, &mut |__a0_: i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i64, __a1_: i64| ((__a0_) == (__a1_)));
            (reply).send(std::boxed::Box::<crate::std_stream::Read<crate::std_stream::Packet, crate::std_core_checked::Checked<crate::std_stream::StreamError>>>::new(crate::std_stream::Read::Err(crate::std_core_checked::checked::<crate::std_stream::StreamError>(crate::std_stream::StreamError::StreamFailed(crate::std_stream::StreamFailed { source: (open.source).to_string(), message: String::from("read failed") })))));
            crate::std_core_checked::ignore::<crate::std_stream::StreamError>(got_err);
            return;
        } else if matches!(got, crate::std_core_result::Result::Ok(_)) {
            let mut got_ok3 = match got { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
            let mut data: crate::std_core_bytes::Bytes = got_ok3;
            if (crate::std_core_bytes::size_platform_(&data) == 0i32) {
                crate::std_core_map::remove_platform_::<i64, crate::std_fs_mem::MemRead>(&mut self.reads, s.handle, &mut |__a0_: i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i64, __a1_: i64| ((__a0_) == (__a1_)));
                (reply).send(std::boxed::Box::<crate::std_stream::Read<crate::std_stream::Packet, crate::std_core_checked::Checked<crate::std_stream::StreamError>>>::new(crate::std_stream::Read::End(crate::std_stream::Read_End_ {})));
                return;
            };
            (reply).send(std::boxed::Box::<crate::std_stream::Read<crate::std_stream::Packet, crate::std_core_checked::Checked<crate::std_stream::StreamError>>>::new(crate::std_stream::Read::Ok(crate::std_stream::Packet { bytes: data, stream: s })));
        } else {
            panic!("salvo: unhandled union arm at std/fs/mem:340:9");
        };
    }
    fn from_bytes(&mut self, data: crate::std_core_bytes::Bytes) -> crate::std_stream::InStream {
        let mut handle: i64 = crate::std_stream::fresh_handle();
        crate::std_core_map::put_platform_::<i64, crate::std_fs_mem::MemRead>(&mut self.reads, handle, crate::std_fs_mem::MemRead { source: String::from("<bytes>"), data: data, at: 0i32, failed: false }, &mut |__a0_: i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i64, __a1_: i64| ((__a0_) == (__a1_)));
        return crate::std_stream::InStream { handle: handle };
    }
}

pub fn fs_has_children(files: &crate::std_core_map::Map<String, crate::std_core_bytes::Bytes>, path: &str) -> bool {
    let mut prefix: String = format!("{}/", path);
    let mut __pass__1_: crate::std_core_map::MapEntriesIter<'_, String, crate::std_core_bytes::Bytes> = crate::std_core_map::iter(files);
    loop {
        let mut __step__2_: Option<crate::std_core_map::MapEntry<'_, String, crate::std_core_bytes::Bytes>> = crate::std_core_map::MapEntriesIter_next(&mut __pass__1_);
        if __step__2_.is_some() {
            let mut __emitted__3_ = __step__2_.unwrap();
            let mut __elem__4_: crate::std_core_map::MapEntry<'_, String, crate::std_core_bytes::Bytes> = __emitted__3_;
            let mut key: &str = __elem__4_.key;
            if crate::std_core_string::starts_with_platform_(key, &prefix) {
                return true;
            };
        } else {
            break;
        };
    }
    return false;
}

pub fn mem_find_newline(data: &crate::std_core_bytes::Bytes, mut from: i32) -> i32 {
    let mut end: i32 = crate::std_core_bytes::size_platform_(data);
    let mut i: i32 = from;
    loop {
        if !((i < end)) {
            break;
        };
        if ((({
            let mut __pick1_: Option<u8> = crate::std_core_bytes::get_platform_(data, i);
            if __pick1_.is_some() {
                let mut __kept1_ = __pick1_.unwrap();
                __kept1_
            } else {
                panic!("salvo: unreachable at std/fs/mem:418:35")
            }
        }) as i32) == 10i32) {
            return i;
        };
        i = i32::wrapping_add(i, 1i32);
    }
    return end;
}

pub fn mem_append(writes: &mut crate::std_core_map::Map<i64, crate::std_fs_mem::MemWrite>, mut handle: i64, data: &crate::std_core_bytes::Bytes) -> i64 {
    let mut open: crate::std_fs_mem::MemWrite = crate::std_fs_mem::mem_write_state(&*writes, handle);
    let mut grown: crate::std_core_bytes::Bytes = crate::std_core_bytes::mut_bytes(crate::lent::SalvoArray(vec![open.buffer.clone()]));
    crate::std_core_bytes::append_platform_(&mut grown, data);
    let mut buffer: crate::std_core_bytes::Bytes = grown.clone();
    crate::std_core_map::put_platform_::<i64, crate::std_fs_mem::MemWrite>(&mut *writes, handle, crate::std_fs_mem::MemWrite { path: (open.path).to_string(), buffer: buffer }, &mut |__a0_: i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i64, __a1_: i64| ((__a0_) == (__a1_)));
    return ((crate::std_core_bytes::size_platform_(data)) as i64);
}

pub fn mem_read_state(reads: &crate::std_core_map::Map<i64, crate::std_fs_mem::MemRead>, mut handle: i64) -> crate::std_fs_mem::MemRead {
    let mut open: Option<&crate::std_fs_mem::MemRead> = { match crate::std_core_map::Map_get_platform_(reads, handle, &mut |__a0_: i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i64, __a1_: i64| ((__a0_) == (__a1_))) { Some(__l1__) => Some(&reads[__l1__]), None => None } };
    if open.is_none() {
        panic!("salvo: {} at std/fs/mem:445:9", format!("stream handle {} was not opened by this MemFs: a stream belongs to the provider that minted it [stream-provider]", handle));
    };
    let mut open_some = open.unwrap();
    return crate::std_fs_mem::MemRead { source: (open_some.source).to_string(), data: (open_some.data).clone(), at: open_some.at, failed: open_some.failed };
}

pub fn mem_write_state(writes: &crate::std_core_map::Map<i64, crate::std_fs_mem::MemWrite>, mut handle: i64) -> crate::std_fs_mem::MemWrite {
    let mut open: Option<&crate::std_fs_mem::MemWrite> = { match crate::std_core_map::Map_get_platform_(writes, handle, &mut |__a0_: i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i64, __a1_: i64| ((__a0_) == (__a1_))) { Some(__l1__) => Some(&writes[__l1__]), None => None } };
    if open.is_none() {
        panic!("salvo: {} at std/fs/mem:454:9", format!("stream handle {} was not opened by this MemFs: a stream belongs to the provider that minted it [stream-provider]", handle));
    };
    let mut open_some2 = open.unwrap();
    return crate::std_fs_mem::MemWrite { path: (open_some2.path).to_string(), buffer: (open_some2.buffer).clone() };
}

pub fn mem_read_line(reads: &mut crate::std_core_map::Map<i64, crate::std_fs_mem::MemRead>, mut handle: i64) -> Option<String> {
    let mut open: crate::std_fs_mem::MemRead = crate::std_fs_mem::mem_read_state(&*reads, handle);
    if open.failed {
        return None;
    };
    let mut at: i32 = open.at;
    let mut bytes: crate::std_core_bytes::Bytes = (open.data).clone();
    let mut end: i32 = crate::std_core_bytes::size_platform_(&bytes);
    if (at >= end) {
        return None;
    };
    let mut stop: i32 = crate::std_fs_mem::mem_find_newline(&bytes, at);
    let mut line: crate::std_core_bytes::Bytes = {
        let mut __pick2_: Option<crate::std_core_bytes::Bytes> = crate::std_core_bytes::slice_platform_(&bytes, at, stop);
        if __pick2_.is_some() {
            let mut __kept2_ = __pick2_.unwrap();
            __kept2_
        } else {
            panic!("salvo: unreachable at std/fs/mem:479:42")
        }
    };
    let mut next_at: i32 = stop;
    if (stop < end) {
        next_at = i32::wrapping_add(stop, 1i32);
    };
    let mut text: Option<String> = crate::std_core_bytes::str_of_bytes_platform_(&line);
    if text.is_none() {
        crate::std_core_map::put_platform_::<i64, crate::std_fs_mem::MemRead>(&mut *reads, handle, crate::std_fs_mem::MemRead { source: (open.source).to_string(), data: bytes, at: next_at, failed: true }, &mut |__a0_: i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i64, __a1_: i64| ((__a0_) == (__a1_)));
        return None;
    };
    crate::std_core_map::put_platform_::<i64, crate::std_fs_mem::MemRead>(&mut *reads, handle, crate::std_fs_mem::MemRead { source: (open.source).to_string(), data: bytes, at: next_at, failed: false }, &mut |__a0_: i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i64, __a1_: i64| ((__a0_) == (__a1_)));
    let mut text_some = text.as_ref().unwrap();
    return Some(crate::std_core_string::trim_suffix_platform_(text_some, &String::from("\r")));
}

pub fn mem_read_all(reads: &mut crate::std_core_map::Map<i64, crate::std_fs_mem::MemRead>, mut handle: i64) -> crate::std_core_result::Result<String, crate::std_core_checked::Checked<crate::std_stream::StreamError>> {
    let mut open: crate::std_fs_mem::MemRead = crate::std_fs_mem::mem_read_state(&*reads, handle);
    let mut source: String = (open.source).to_string();
    if open.failed {
        return (crate::std_core_result::Result::Err(crate::std_core_checked::checked::<crate::std_stream::StreamError>(crate::std_stream::StreamError::InvalidUtf8(crate::std_stream::InvalidUtf8 { source: source })), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs/mem:503:9\u{1f}std/fs/mem/mem_read_all");
    };
    let mut bytes: crate::std_core_bytes::Bytes = (open.data).clone();
    let mut end: i32 = crate::std_core_bytes::size_platform_(&bytes);
    let mut rest: crate::std_core_bytes::Bytes = {
        let mut __pick3_: Option<crate::std_core_bytes::Bytes> = crate::std_core_bytes::slice_platform_(&bytes, open.at, end);
        if __pick3_.is_some() {
            let mut __kept3_ = __pick3_.unwrap();
            __kept3_
        } else {
            panic!("salvo: unreachable at std/fs/mem:507:46")
        }
    };
    let mut text: Option<String> = crate::std_core_bytes::str_of_bytes_platform_(&rest);
    if text.is_none() {
        crate::std_core_map::put_platform_::<i64, crate::std_fs_mem::MemRead>(&mut *reads, handle, crate::std_fs_mem::MemRead { source: (source).to_string(), data: bytes, at: end, failed: true }, &mut |__a0_: i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i64, __a1_: i64| ((__a0_) == (__a1_)));
        return (crate::std_core_result::Result::Err(crate::std_core_checked::checked::<crate::std_stream::StreamError>(crate::std_stream::StreamError::InvalidUtf8(crate::std_stream::InvalidUtf8 { source: (source).to_string() })), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs/mem:511:9\u{1f}std/fs/mem/mem_read_all");
    };
    crate::std_core_map::put_platform_::<i64, crate::std_fs_mem::MemRead>(&mut *reads, handle, crate::std_fs_mem::MemRead { source: (source).to_string(), data: bytes, at: end, failed: false }, &mut |__a0_: i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i64, __a1_: i64| ((__a0_) == (__a1_)));
    let mut t = text.unwrap();
    return (crate::std_core_result::Result::Ok(t)).returned_("returned\u{1f}std/fs/mem:515:5\u{1f}std/fs/mem/mem_read_all");
}

pub fn mem_read_bytes(reads: &mut crate::std_core_map::Map<i64, crate::std_fs_mem::MemRead>, mut handle: i64, mut max: i32) -> crate::std_core_result::Result<crate::std_core_bytes::Bytes, crate::std_core_checked::Checked<crate::std_stream::StreamError>> {
    let mut open: crate::std_fs_mem::MemRead = crate::std_fs_mem::mem_read_state(&*reads, handle);
    let mut source: String = (open.source).to_string();
    if open.failed {
        return (crate::std_core_result::Result::Err(crate::std_core_checked::checked::<crate::std_stream::StreamError>(crate::std_stream::StreamError::InvalidUtf8(crate::std_stream::InvalidUtf8 { source: source })), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs/mem:527:9\u{1f}std/fs/mem/mem_read_bytes");
    };
    let mut bytes: crate::std_core_bytes::Bytes = (open.data).clone();
    let mut stop: i32 = i32::wrapping_add(open.at, max);
    if (max < 0i32) {
        stop = open.at;
    };
    let mut end: i32 = crate::std_core_bytes::size_platform_(&bytes);
    if (stop > end) {
        stop = end;
    };
    let mut taken: crate::std_core_bytes::Bytes = {
        let mut __pick4_: Option<crate::std_core_bytes::Bytes> = crate::std_core_bytes::slice_platform_(&bytes, open.at, stop);
        if __pick4_.is_some() {
            let mut __kept4_ = __pick4_.unwrap();
            __kept4_
        } else {
            panic!("salvo: unreachable at std/fs/mem:538:48")
        }
    };
    crate::std_core_map::put_platform_::<i64, crate::std_fs_mem::MemRead>(&mut *reads, handle, crate::std_fs_mem::MemRead { source: (source).to_string(), data: bytes, at: stop, failed: false }, &mut |__a0_: i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: i64, __a1_: i64| ((__a0_) == (__a1_)));
    return (crate::std_core_result::Result::Ok(taken)).returned_("returned\u{1f}std/fs/mem:540:5\u{1f}std/fs/mem/mem_read_bytes");
}
