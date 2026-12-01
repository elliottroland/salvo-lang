use crate::std_fs::AlreadyExists;
use crate::std_core_bytes::Bytes;
use crate::std_core_checked::Checked;
use crate::std_stream::End;
use crate::std_fs::FileInfo;
use crate::std_core_iterator::Finished;
use crate::std_stream::InStream;
use crate::std_stream::InvalidUtf8;
use crate::std_fs::IoError;
use crate::std_core_map::Map;
use crate::std_core_map::MapEntriesIter;
use crate::std_core_map::MapEntry;
use crate::std_core_map::Mut_Map_platform_;
use crate::std_core_set::Mut_Set_platform_;
use crate::std_fs::NotADirectory;
use crate::std_fs::NotFound;
use crate::std_stream::OutStream;
use crate::std_stream::Packet;
use crate::std_fs_path::Path;
use crate::std_fs::PathEscapes;
use crate::std_fs::PermissionDenied;
use crate::std_core_set::Set;
use crate::std_stream::StreamFailed;
use crate::std_fs::Streaming;
use crate::std_core_set::add_platform_;
use crate::std_core_string::byte_size_platform_;
use crate::std_core_checked::checked;
use crate::std_core_map::contains_key_platform_;
use crate::std_core_result::err;
use crate::std_stream::fresh_handle;
use crate::std_core_checked::ignore;
use crate::std_core_string::index_of_platform_;
use crate::std_core_map::iter;
use crate::std_core_bytes::mut_bytes;
use crate::std_core_map::next__MapEntriesIter_;
use crate::std_core_result::ok;
use crate::std_core_map::put_platform_;
use crate::std_core_map::remove_platform_;
use crate::std_core_bytes::size_platform_;
use crate::std_core_bytes::slice_platform_;
use crate::std_core_list::sort;
use crate::std_core_string::starts_with_platform_;
use crate::std_core_bytes::str_of_bytes_platform_;
use crate::std_core_string::substr_platform_;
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
            files: crate::std_core_map::Mut_Map_platform_::<String, crate::std_core_bytes::Bytes>(vec![], &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..])),
            reads: crate::std_core_map::Mut_Map_platform_::<i64, crate::std_fs_mem::MemRead>(vec![], &mut |__a0_: &i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(*__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &i64, __a1_: &i64| ((*__a0_) == (*__a1_))),
            writes: crate::std_core_map::Mut_Map_platform_::<i64, crate::std_fs_mem::MemWrite>(vec![], &mut |__a0_: &i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(*__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &i64, __a1_: &i64| ((*__a0_) == (*__a1_)))
        }
    }
}

impl crate::std_fs::__Stateful_Fs_ for MemFs {
    fn open_read(&mut self, path: &crate::std_fs_path::Path) -> crate::unions::Union2<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>> {
        let mut path_text: String = crate::std_fs_path::to_str(path);
        let mut content: Option<&crate::std_core_bytes::Bytes> = { match crate::std_core_map::get_platform_(&self.files, &path_text, &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..])) { Some(__l1__) => Some(&self.files[__l1__]), None => None } };
        if content.is_none() {
            return crate::unions::Union2::U2(crate::std_core_result::err::<crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>>(crate::std_core_checked::checked::<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>(crate::unions::Union7::U1(crate::std_fs::NotFound { path: (path_text).to_string() }))));
        };
        let mut handle: i64 = crate::std_stream::fresh_handle();
        let mut content__1_ = content.unwrap();
        crate::std_core_map::put_platform_::<i64, crate::std_fs_mem::MemRead>(&mut self.reads, handle, crate::std_fs_mem::MemRead { source: (path_text).to_string(), data: (content__1_).clone(), at: 0i32, failed: false }, &mut |__a0_: &i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(*__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &i64, __a1_: &i64| ((*__a0_) == (*__a1_)));
        return crate::unions::Union2::U1(crate::std_core_result::ok::<crate::std_stream::InStream>(crate::std_stream::InStream { handle: handle }));
    }
    fn open_read_at(&mut self, path: &crate::std_fs_path::Path, offset: i64) -> crate::unions::Union2<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>> {
        let mut path_text: String = crate::std_fs_path::to_str(path);
        let mut content: Option<&crate::std_core_bytes::Bytes> = { match crate::std_core_map::get_platform_(&self.files, &path_text, &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..])) { Some(__l1__) => Some(&self.files[__l1__]), None => None } };
        if content.is_none() {
            return crate::unions::Union2::U2(crate::std_core_result::err::<crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>>(crate::std_core_checked::checked::<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>(crate::unions::Union7::U1(crate::std_fs::NotFound { path: (path_text).to_string() }))));
        };
        let mut at: i32 = ((offset) as i32);
        if (at < 0i32) {
            at = 0i32;
        };
        let mut content__1_ = content.unwrap();
        let mut end: i32 = crate::std_core_bytes::size_platform_(content__1_);
        if (at > end) {
            at = end;
        };
        let mut handle: i64 = crate::std_stream::fresh_handle();
        crate::std_core_map::put_platform_::<i64, crate::std_fs_mem::MemRead>(&mut self.reads, handle, crate::std_fs_mem::MemRead { source: (path_text).to_string(), data: (content__1_).clone(), at: at, failed: false }, &mut |__a0_: &i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(*__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &i64, __a1_: &i64| ((*__a0_) == (*__a1_)));
        return crate::unions::Union2::U1(crate::std_core_result::ok::<crate::std_stream::InStream>(crate::std_stream::InStream { handle: handle }));
    }
    fn open_write(&mut self, path: &crate::std_fs_path::Path) -> crate::unions::Union2<crate::std_stream::OutStream, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>> {
        let mut path_text: String = crate::std_fs_path::to_str(path);
        let mut handle: i64 = crate::std_stream::fresh_handle();
        let mut empty: crate::std_core_bytes::Bytes = crate::std_core_bytes::mut_bytes(vec![]);
        crate::std_core_map::put_platform_::<i64, crate::std_fs_mem::MemWrite>(&mut self.writes, handle, crate::std_fs_mem::MemWrite { path: (path_text).to_string(), buffer: empty }, &mut |__a0_: &i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(*__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &i64, __a1_: &i64| ((*__a0_) == (*__a1_)));
        return crate::unions::Union2::U1(crate::std_core_result::ok::<crate::std_stream::OutStream>(crate::std_stream::OutStream { handle: handle }));
    }
    fn open_append(&mut self, path: &crate::std_fs_path::Path) -> crate::unions::Union2<crate::std_stream::OutStream, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>> {
        let mut path_text: String = crate::std_fs_path::to_str(path);
        let mut existing: Option<&crate::std_core_bytes::Bytes> = { match crate::std_core_map::get_platform_(&self.files, &path_text, &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..])) { Some(__l1__) => Some(&self.files[__l1__]), None => None } };
        let mut start: crate::std_core_bytes::Bytes = crate::std_core_bytes::mut_bytes(vec![]);
        if existing.is_none() {
        } else {
            let mut existing__1_ = existing.unwrap();
            crate::std_core_bytes::append_platform_(&mut start, existing__1_);
        };
        let mut handle: i64 = crate::std_stream::fresh_handle();
        crate::std_core_map::put_platform_::<i64, crate::std_fs_mem::MemWrite>(&mut self.writes, handle, crate::std_fs_mem::MemWrite { path: (path_text).to_string(), buffer: start }, &mut |__a0_: &i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(*__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &i64, __a1_: &i64| ((*__a0_) == (*__a1_)));
        return crate::unions::Union2::U1(crate::std_core_result::ok::<crate::std_stream::OutStream>(crate::std_stream::OutStream { handle: handle }));
    }
    fn exists(&mut self, path: &crate::std_fs_path::Path) -> bool {
        let mut path_text: String = crate::std_fs_path::to_str(path);
        if crate::std_core_map::contains_key_platform_::<String, crate::std_core_bytes::Bytes>(&self.files, &path_text, &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..])) {
            return true;
        };
        return crate::std_fs_mem::fs_has_children(&self.files, &path_text);
    }
    fn metadata(&mut self, path: &crate::std_fs_path::Path) -> crate::unions::Union2<crate::std_fs::FileInfo, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>> {
        let mut path_text: String = crate::std_fs_path::to_str(path);
        let mut content: Option<&crate::std_core_bytes::Bytes> = { match crate::std_core_map::get_platform_(&self.files, &path_text, &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..])) { Some(__l1__) => Some(&self.files[__l1__]), None => None } };
        if content.is_none() {
            if crate::std_fs_mem::fs_has_children(&self.files, &path_text) {
                return crate::unions::Union2::U1(crate::std_core_result::ok::<crate::std_fs::FileInfo>(crate::std_fs::FileInfo { size: 0i64, is_dir: true }));
            };
            return crate::unions::Union2::U2(crate::std_core_result::err::<crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>>(crate::std_core_checked::checked::<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>(crate::unions::Union7::U1(crate::std_fs::NotFound { path: (path_text).to_string() }))));
        };
        let mut content__1_ = content.unwrap();
        return crate::unions::Union2::U1(crate::std_core_result::ok::<crate::std_fs::FileInfo>(crate::std_fs::FileInfo { size: ((crate::std_core_bytes::size_platform_(content__1_)) as i64), is_dir: false }));
    }
    fn list_dir(&mut self, path: &crate::std_fs_path::Path) -> crate::unions::Union2<Vec<String>, crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>> {
        let mut path_text: String = crate::std_fs_path::to_str(path);
        if crate::std_core_map::contains_key_platform_::<String, crate::std_core_bytes::Bytes>(&self.files, &path_text, &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..])) {
            return crate::unions::Union2::U2(crate::std_core_result::err::<crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>>(crate::std_core_checked::checked::<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>(crate::unions::Union7::U4(crate::std_fs::NotADirectory { path: (path_text).to_string() }))));
        };
        if !(crate::std_fs_mem::fs_has_children(&self.files, &path_text)) {
            return crate::unions::Union2::U2(crate::std_core_result::err::<crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>>(crate::std_core_checked::checked::<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>(crate::unions::Union7::U1(crate::std_fs::NotFound { path: (path_text).to_string() }))));
        };
        let mut names: crate::std_core_set::Set<String> = crate::std_core_set::Mut_Set_platform_::<String>(vec![], &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..]));
        let mut prefix: String = format!("{}/", path_text);
        let mut __pass__1_: crate::std_core_map::MapEntriesIter<'_, String, crate::std_core_bytes::Bytes> = crate::std_core_map::iter(&self.files);
        loop {
            let mut __step__2_: crate::unions::Union2<crate::std_core_map::MapEntry<'_, String, crate::std_core_bytes::Bytes>, crate::std_core_iterator::Finished> = crate::std_core_map::next__MapEntriesIter_(&mut __pass__1_);
            if matches!(__step__2_, crate::unions::Union2::U1(_)) {
                let mut __emitted__3_ = match __step__2_ { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
                let mut __elem__4_: crate::std_core_map::MapEntry<'_, String, crate::std_core_bytes::Bytes> = __emitted__3_;
                let mut key: &str = __elem__4_.key;
                if crate::std_core_string::starts_with_platform_(key, &prefix) {
                    let mut rest: String = crate::std_core_string::trim_prefix_platform_(key, &prefix);
                    let mut cut: Option<i32> = crate::std_core_string::index_of_platform_(&rest, &String::from("/"));
                    let mut name: String = rest.clone();
                    if cut.is_some() {
                        let mut cut__5_ = cut.unwrap();
                        let mut head: Option<&str> = crate::std_core_string::substr_platform_(&rest, 0i32, cut__5_);
                        if head.is_some() {
                            let mut head__6_ = head.unwrap();
                            name = (head__6_).to_string();
                        };
                    };
                    Some(crate::std_core_set::add_platform_::<String>(&mut names, (name).to_string(), &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..])));
                };
            } else {
                break;
            };
        }
        let mut sorted: Vec<String> = crate::std_core_list::sort::<String>(&crate::std_core_set::to_list_platform_::<String>(&names), &mut |__a0_: &String, __a1_: &String| (Ord::cmp(&__a0_[..], &__a1_[..]) as i32));
        return crate::unions::Union2::U1(crate::std_core_result::ok::<Vec<String>>(sorted));
    }
    fn create_dirs(&mut self, path: &crate::std_fs_path::Path) -> crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>> {
        let mut path_text: String = crate::std_fs_path::to_str(path);
        return crate::unions::Union2::U1(crate::std_core_result::ok::<()>(()));
    }
    fn delete(&mut self, path: &crate::std_fs_path::Path) -> crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>> {
        let mut path_text: String = crate::std_fs_path::to_str(path);
        if crate::std_core_map::contains_key_platform_::<String, crate::std_core_bytes::Bytes>(&self.files, &path_text, &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..])) {
            crate::std_core_map::remove_platform_::<String, crate::std_core_bytes::Bytes>(&mut self.files, &path_text, &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..]));
            return crate::unions::Union2::U1(crate::std_core_result::ok::<()>(()));
        };
        if crate::std_fs_mem::fs_has_children(&self.files, &path_text) {
            return crate::unions::Union2::U2(crate::std_core_result::err::<crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>>(crate::std_core_checked::checked::<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>(crate::unions::Union7::U6(crate::std_fs::IoError { path: (path_text).to_string(), message: String::from("directory not empty") }))));
        };
        return crate::unions::Union2::U2(crate::std_core_result::err::<crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>>(crate::std_core_checked::checked::<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>(crate::unions::Union7::U1(crate::std_fs::NotFound { path: (path_text).to_string() }))));
    }
    fn rename_path(&mut self, from: &crate::std_fs_path::Path, to: &crate::std_fs_path::Path) -> crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>> {
        let mut from_text: String = crate::std_fs_path::to_str(from);
        let mut to_text: String = crate::std_fs_path::to_str(to);
        let mut content: Option<&crate::std_core_bytes::Bytes> = { match crate::std_core_map::get_platform_(&self.files, &from_text, &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..])) { Some(__l1__) => Some(&self.files[__l1__]), None => None } };
        if content.is_none() {
            return crate::unions::Union2::U2(crate::std_core_result::err::<crate::std_core_checked::Checked<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>>(crate::std_core_checked::checked::<crate::unions::Union7<crate::std_fs::NotFound, crate::std_fs::PermissionDenied, crate::std_fs::AlreadyExists, crate::std_fs::NotADirectory, crate::std_fs::PathEscapes, crate::std_fs::IoError, crate::std_fs::Streaming>>(crate::unions::Union7::U1(crate::std_fs::NotFound { path: (from_text).to_string() }))));
        };
        let mut content__1_ = content.unwrap();
        let mut bytes: crate::std_core_bytes::Bytes = (content__1_).clone();
        crate::std_core_map::remove_platform_::<String, crate::std_core_bytes::Bytes>(&mut self.files, &from_text, &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..]));
        crate::std_core_map::put_platform_::<String, crate::std_core_bytes::Bytes>(&mut self.files, (to_text).to_string(), bytes, &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..]));
        return crate::unions::Union2::U1(crate::std_core_result::ok::<()>(()));
    }
}

impl crate::std_stream::__Stateful_Streams_ for MemFs {
    fn read_line(&mut self, s: &crate::std_stream::InStream) -> Option<String> {
        return crate::std_fs_mem::mem_read_line(&mut self.reads, s.handle);
    }
    fn read_all(&mut self, s: &crate::std_stream::InStream) -> crate::unions::Union2<String, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> {
        return crate::std_fs_mem::mem_read_all(&mut self.reads, s.handle);
    }
    fn read_bytes(&mut self, s: &crate::std_stream::InStream, max: i32) -> crate::unions::Union2<crate::std_core_bytes::Bytes, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> {
        return crate::std_fs_mem::mem_read_bytes(&mut self.reads, s.handle, max);
    }
    fn read_to__InStream_Bytes_Int_(&mut self, s: &crate::std_stream::InStream, buf: &mut crate::std_core_bytes::Bytes, max: i32) -> crate::unions::Union2<i32, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> {
        let mut got: crate::unions::Union2<crate::std_core_bytes::Bytes, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> = crate::std_fs_mem::mem_read_bytes(&mut self.reads, s.handle, max);
        if matches!(got, crate::unions::Union2::U2(_)) {
            let mut got__1_ = match got { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
            return crate::unions::Union2::U2(got__1_);
        };
        let mut got__2_ = match &got { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
        let mut data = got__2_;
        crate::std_core_bytes::append_platform_(&mut *buf, data);
        return crate::unions::Union2::U1(crate::std_core_result::ok::<i32>(crate::std_core_bytes::size_platform_(data)));
    }
    fn read_to__InStream_Str_(&mut self, s: &crate::std_stream::InStream, buf: &mut String) -> crate::unions::Union2<i64, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> {
        let mut got: crate::unions::Union2<String, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> = crate::std_fs_mem::mem_read_all(&mut self.reads, s.handle);
        if matches!(got, crate::unions::Union2::U2(_)) {
            let mut got__1_ = match got { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
            return crate::unions::Union2::U2(got__1_);
        };
        let mut got__2_ = match &got { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
        let mut text = got__2_;
        crate::std_core_string::append_platform_(&mut *buf, text);
        return crate::unions::Union2::U1(crate::std_core_result::ok::<i64>(crate::std_core_string::byte_size_platform_(text)));
    }
    fn read_line_to(&mut self, s: &crate::std_stream::InStream, buf: &mut String) -> bool {
        let mut line: Option<String> = crate::std_fs_mem::mem_read_line(&mut self.reads, s.handle);
        return if line.is_some() {
            let mut line__1_ = line.as_ref().unwrap();
            crate::std_core_string::append_platform_(&mut *buf, line__1_);
            return true;
        } else if line.is_none() {
            return false;
        } else {
            panic!("salvo: unhandled union arm at std.fs.mem:294:9");
        };
    }
    fn position__InStream_(&mut self, s: &crate::std_stream::InStream) -> i64 {
        return (({
            let mut __proj__1_: crate::std_fs_mem::MemRead = crate::std_fs_mem::mem_read_state(&self.reads, s.handle);
            __proj__1_.at
        }) as i64);
    }
    fn close__InStream_(&mut self, s: crate::std_stream::InStream) -> crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> {
        let mut open: crate::std_fs_mem::MemRead = crate::std_fs_mem::mem_read_state(&self.reads, s.handle);
        let mut failed: bool = open.failed;
        let mut source: String = (open.source).to_string();
        crate::std_core_map::remove_platform_::<i64, crate::std_fs_mem::MemRead>(&mut self.reads, &s.handle, &mut |__a0_: &i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(*__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &i64, __a1_: &i64| ((*__a0_) == (*__a1_)));
        if failed {
            return crate::unions::Union2::U2(crate::std_core_result::err::<crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>(crate::std_core_checked::checked::<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>(crate::unions::Union2::U1(crate::std_stream::InvalidUtf8 { source: source }))));
        };
        return crate::unions::Union2::U1(crate::std_core_result::ok::<()>(()));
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
    fn position__OutStream_(&mut self, s: &crate::std_stream::OutStream) -> i64 {
        return ((crate::std_core_bytes::size_platform_(&{
            let mut __proj__1_: crate::std_fs_mem::MemWrite = crate::std_fs_mem::mem_write_state(&self.writes, s.handle);
            __proj__1_.buffer
        })) as i64);
    }
    fn flush(&mut self, s: &crate::std_stream::OutStream) -> crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> {
        let mut open: crate::std_fs_mem::MemWrite = crate::std_fs_mem::mem_write_state(&self.writes, s.handle);
        crate::std_core_map::put_platform_::<String, crate::std_core_bytes::Bytes>(&mut self.files, (open.path).to_string(), (open.buffer).clone(), &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..]));
        return crate::unions::Union2::U1(crate::std_core_result::ok::<()>(()));
    }
    fn close__OutStream_(&mut self, s: crate::std_stream::OutStream) -> crate::unions::Union2<(), crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> {
        let mut open: crate::std_fs_mem::MemWrite = crate::std_fs_mem::mem_write_state(&self.writes, s.handle);
        crate::std_core_map::put_platform_::<String, crate::std_core_bytes::Bytes>(&mut self.files, (open.path).to_string(), (open.buffer).clone(), &mut |__a0_: &String| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&__a0_[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..]));
        crate::std_core_map::remove_platform_::<i64, crate::std_fs_mem::MemWrite>(&mut self.writes, &s.handle, &mut |__a0_: &i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(*__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &i64, __a1_: &i64| ((*__a0_) == (*__a1_)));
        return crate::unions::Union2::U1(crate::std_core_result::ok::<()>(()));
    }
    fn receive(&mut self, s: crate::std_stream::InStream, reply: crate::scheduler::SalvoReply) {
        let mut got: crate::unions::Union2<crate::std_core_bytes::Bytes, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> = crate::std_fs_mem::mem_read_bytes(&mut self.reads, s.handle, 65536i32);
        if matches!(got, crate::unions::Union2::U2(_)) {
            let mut got__1_ = match got { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
            let mut open: crate::std_fs_mem::MemRead = crate::std_fs_mem::mem_read_state(&self.reads, s.handle);
            crate::std_core_map::remove_platform_::<i64, crate::std_fs_mem::MemRead>(&mut self.reads, &s.handle, &mut |__a0_: &i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(*__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &i64, __a1_: &i64| ((*__a0_) == (*__a1_)));
            (reply).send(std::boxed::Box::<crate::unions::Union3<crate::std_stream::Packet, crate::std_stream::End, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>>::new(crate::unions::Union3::U3(crate::std_core_result::err::<crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>(crate::std_core_checked::checked::<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>(crate::unions::Union2::U2(crate::std_stream::StreamFailed { source: (open.source).to_string(), message: String::from("read failed") }))))));
            crate::std_core_checked::ignore::<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>(got__1_);
            return;
        };
        let mut got__2_ = match got { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
        let mut data: crate::std_core_bytes::Bytes = got__2_;
        if (crate::std_core_bytes::size_platform_(&data) == 0i32) {
            crate::std_core_map::remove_platform_::<i64, crate::std_fs_mem::MemRead>(&mut self.reads, &s.handle, &mut |__a0_: &i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(*__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &i64, __a1_: &i64| ((*__a0_) == (*__a1_)));
            (reply).send(std::boxed::Box::<crate::unions::Union3<crate::std_stream::Packet, crate::std_stream::End, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>>::new(crate::unions::Union3::U2(crate::std_stream::End {})));
            return;
        };
        (reply).send(std::boxed::Box::<crate::unions::Union3<crate::std_stream::Packet, crate::std_stream::End, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>>::new(crate::unions::Union3::U1(crate::std_core_result::ok::<crate::std_stream::Packet>(crate::std_stream::Packet { bytes: data, stream: s }))));
    }
    fn from_bytes(&mut self, data: crate::std_core_bytes::Bytes) -> crate::std_stream::InStream {
        let mut handle: i64 = crate::std_stream::fresh_handle();
        crate::std_core_map::put_platform_::<i64, crate::std_fs_mem::MemRead>(&mut self.reads, handle, crate::std_fs_mem::MemRead { source: String::from("<bytes>"), data: data, at: 0i32, failed: false }, &mut |__a0_: &i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(*__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &i64, __a1_: &i64| ((*__a0_) == (*__a1_)));
        return crate::std_stream::InStream { handle: handle };
    }
}

pub fn fs_has_children(files: &crate::std_core_map::Map<String, crate::std_core_bytes::Bytes>, path: &str) -> bool {
    let mut prefix: String = format!("{}/", path);
    let mut __pass__1_: crate::std_core_map::MapEntriesIter<'_, String, crate::std_core_bytes::Bytes> = crate::std_core_map::iter(files);
    loop {
        let mut __step__2_: crate::unions::Union2<crate::std_core_map::MapEntry<'_, String, crate::std_core_bytes::Bytes>, crate::std_core_iterator::Finished> = crate::std_core_map::next__MapEntriesIter_(&mut __pass__1_);
        if matches!(__step__2_, crate::unions::Union2::U1(_)) {
            let mut __emitted__3_ = match __step__2_ { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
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
                let mut __pick1__1_ = __pick1_.unwrap();
                __pick1__1_
            } else {
                panic!("salvo: unreachable at std.fs.mem:400:35")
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
    let mut grown: crate::std_core_bytes::Bytes = crate::std_core_bytes::mut_bytes(vec![open.buffer.clone()]);
    crate::std_core_bytes::append_platform_(&mut grown, data);
    let mut buffer: crate::std_core_bytes::Bytes = grown.clone();
    crate::std_core_map::put_platform_::<i64, crate::std_fs_mem::MemWrite>(&mut *writes, handle, crate::std_fs_mem::MemWrite { path: (open.path).to_string(), buffer: buffer }, &mut |__a0_: &i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(*__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &i64, __a1_: &i64| ((*__a0_) == (*__a1_)));
    return ((crate::std_core_bytes::size_platform_(data)) as i64);
}

pub fn mem_read_state(reads: &crate::std_core_map::Map<i64, crate::std_fs_mem::MemRead>, mut handle: i64) -> crate::std_fs_mem::MemRead {
    let mut open: Option<&crate::std_fs_mem::MemRead> = { match crate::std_core_map::get_platform_(reads, &handle, &mut |__a0_: &i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(*__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &i64, __a1_: &i64| ((*__a0_) == (*__a1_))) { Some(__l1__) => Some(&reads[__l1__]), None => None } };
    if open.is_none() {
        panic!("salvo: {} at std.fs.mem:427:9", format!("stream handle {} was not opened by this MemFs: a stream belongs to the provider that minted it [stream-provider]", handle));
    };
    let mut open__1_ = open.unwrap();
    return crate::std_fs_mem::MemRead { source: (open__1_.source).to_string(), data: (open__1_.data).clone(), at: open__1_.at, failed: open__1_.failed };
}

pub fn mem_write_state(writes: &crate::std_core_map::Map<i64, crate::std_fs_mem::MemWrite>, mut handle: i64) -> crate::std_fs_mem::MemWrite {
    let mut open: Option<&crate::std_fs_mem::MemWrite> = { match crate::std_core_map::get_platform_(writes, &handle, &mut |__a0_: &i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(*__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &i64, __a1_: &i64| ((*__a0_) == (*__a1_))) { Some(__l1__) => Some(&writes[__l1__]), None => None } };
    if open.is_none() {
        panic!("salvo: {} at std.fs.mem:435:9", format!("stream handle {} was not opened by this MemFs: a stream belongs to the provider that minted it [stream-provider]", handle));
    };
    let mut open__1_ = open.unwrap();
    return crate::std_fs_mem::MemWrite { path: (open__1_.path).to_string(), buffer: (open__1_.buffer).clone() };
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
            let mut __pick2__1_ = __pick2_.unwrap();
            __pick2__1_
        } else {
            panic!("salvo: unreachable at std.fs.mem:459:42")
        }
    };
    let mut next_at: i32 = stop;
    if (stop < end) {
        next_at = i32::wrapping_add(stop, 1i32);
    };
    let mut text: Option<String> = crate::std_core_bytes::str_of_bytes_platform_(&line);
    if text.is_none() {
        crate::std_core_map::put_platform_::<i64, crate::std_fs_mem::MemRead>(&mut *reads, handle, crate::std_fs_mem::MemRead { source: (open.source).to_string(), data: bytes, at: next_at, failed: true }, &mut |__a0_: &i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(*__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &i64, __a1_: &i64| ((*__a0_) == (*__a1_)));
        return None;
    };
    crate::std_core_map::put_platform_::<i64, crate::std_fs_mem::MemRead>(&mut *reads, handle, crate::std_fs_mem::MemRead { source: (open.source).to_string(), data: bytes, at: next_at, failed: false }, &mut |__a0_: &i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(*__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &i64, __a1_: &i64| ((*__a0_) == (*__a1_)));
    let mut text__2_ = text.as_ref().unwrap();
    return Some(crate::std_core_string::trim_suffix_platform_(text__2_, &String::from("\r")));
}

pub fn mem_read_all(reads: &mut crate::std_core_map::Map<i64, crate::std_fs_mem::MemRead>, mut handle: i64) -> crate::unions::Union2<String, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> {
    let mut open: crate::std_fs_mem::MemRead = crate::std_fs_mem::mem_read_state(&*reads, handle);
    let mut source: String = (open.source).to_string();
    if open.failed {
        return crate::unions::Union2::U2(crate::std_core_result::err::<crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>(crate::std_core_checked::checked::<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>(crate::unions::Union2::U1(crate::std_stream::InvalidUtf8 { source: source }))));
    };
    let mut bytes: crate::std_core_bytes::Bytes = (open.data).clone();
    let mut end: i32 = crate::std_core_bytes::size_platform_(&bytes);
    let mut rest: crate::std_core_bytes::Bytes = {
        let mut __pick3_: Option<crate::std_core_bytes::Bytes> = crate::std_core_bytes::slice_platform_(&bytes, open.at, end);
        if __pick3_.is_some() {
            let mut __pick3__1_ = __pick3_.unwrap();
            __pick3__1_
        } else {
            panic!("salvo: unreachable at std.fs.mem:486:46")
        }
    };
    let mut text: Option<String> = crate::std_core_bytes::str_of_bytes_platform_(&rest);
    if text.is_none() {
        crate::std_core_map::put_platform_::<i64, crate::std_fs_mem::MemRead>(&mut *reads, handle, crate::std_fs_mem::MemRead { source: (source).to_string(), data: bytes, at: end, failed: true }, &mut |__a0_: &i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(*__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &i64, __a1_: &i64| ((*__a0_) == (*__a1_)));
        return crate::unions::Union2::U2(crate::std_core_result::err::<crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>(crate::std_core_checked::checked::<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>(crate::unions::Union2::U1(crate::std_stream::InvalidUtf8 { source: (source).to_string() }))));
    };
    crate::std_core_map::put_platform_::<i64, crate::std_fs_mem::MemRead>(&mut *reads, handle, crate::std_fs_mem::MemRead { source: (source).to_string(), data: bytes, at: end, failed: false }, &mut |__a0_: &i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(*__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &i64, __a1_: &i64| ((*__a0_) == (*__a1_)));
    let mut text__2_ = text.unwrap();
    return crate::unions::Union2::U1(crate::std_core_result::ok::<String>(text__2_));
}

pub fn mem_read_bytes(reads: &mut crate::std_core_map::Map<i64, crate::std_fs_mem::MemRead>, mut handle: i64, mut max: i32) -> crate::unions::Union2<crate::std_core_bytes::Bytes, crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>> {
    let mut open: crate::std_fs_mem::MemRead = crate::std_fs_mem::mem_read_state(&*reads, handle);
    let mut source: String = (open.source).to_string();
    if open.failed {
        return crate::unions::Union2::U2(crate::std_core_result::err::<crate::std_core_checked::Checked<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>>(crate::std_core_checked::checked::<crate::unions::Union2<crate::std_stream::InvalidUtf8, crate::std_stream::StreamFailed>>(crate::unions::Union2::U1(crate::std_stream::InvalidUtf8 { source: source }))));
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
            let mut __pick4__1_ = __pick4_.unwrap();
            __pick4__1_
        } else {
            panic!("salvo: unreachable at std.fs.mem:516:48")
        }
    };
    crate::std_core_map::put_platform_::<i64, crate::std_fs_mem::MemRead>(&mut *reads, handle, crate::std_fs_mem::MemRead { source: (source).to_string(), data: bytes, at: stop, failed: false }, &mut |__a0_: &i64| { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(*__a0_), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }, &mut |__a0_: &i64, __a1_: &i64| ((*__a0_) == (*__a1_)));
    return crate::unions::Union2::U1(crate::std_core_result::ok::<crate::std_core_bytes::Bytes>(taken));
}
