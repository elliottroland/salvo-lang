use crate::std_core_checked::Checked;
use crate::std_fs::FileInfo;
use crate::std_fs::Fs;
use crate::std_fs::FsError;
use crate::std_stream::InStream;
use crate::std_core_list::List_get_platform_;
use crate::std_stream::OutStream;
use crate::std_fs_path::Path;
use crate::std_fs::PathEscapes;
use crate::std_stream::Streams;
use crate::std_core_list::add_platform_;
use crate::std_core_checked::checked;
use crate::std_core_string::join_platform_;
use crate::std_core_string::split_platform_;
use crate::std_core_string::starts_with_platform_;
use crate::std_fs_path::to_str;


pub fn fs_resolve(root: &str, path: &str) -> Option<String> {
    if crate::std_core_string::starts_with_platform_(path, &String::from("/")) {
        return None;
    };
    let mut segs: Vec<String> = crate::std_core_string::split_platform_(path, &String::from("/"));
    let mut kept: Vec<String> = vec![];
    let mut skip: i32 = 0i32;
    let mut i: i32 = i32::wrapping_sub(crate::std_core_list::size_platform_::<String>(&segs), 1i32);
    loop {
        if !((i >= 0i32)) {
            break;
        };
        let mut seg: &str = {
            let mut __pick1_: Option<&str> = { match crate::std_core_list::List_get_platform_::<_, crate::seq::Owned>(&segs, i) { Some(__l1__) => Some(&segs[__l1__]), None => None } };
            if __pick1_.is_some() {
                let mut __kept1_ = __pick1_.unwrap();
                __kept1_
            } else {
                panic!("salvo: unreachable at std/fs/restricted:78:35")
            }
        };
        if (&seg[..] == &String::from("..")[..]) {
            skip = i32::wrapping_add(skip, 1i32);
        } else {
            if ((crate::std_core_string::size_platform_(seg) == 0i32) || (&seg[..] == &String::from(".")[..])) {
            } else {
                if (skip > 0i32) {
                    skip = i32::wrapping_sub(skip, 1i32);
                } else {
                    crate::std_core_list::add_platform_::<String>(&mut kept, (seg).to_string());
                };
            };
        };
        i = i32::wrapping_sub(i, 1i32);
    }
    if (skip > 0i32) {
        return None;
    };
    let mut parts: Vec<String> = vec![];
    let mut j: i32 = i32::wrapping_sub(crate::std_core_list::size_platform_::<String>(&kept), 1i32);
    loop {
        if !((j >= 0i32)) {
            break;
        };
        crate::std_core_list::add_platform_::<String>(&mut parts, {
            let mut __pick2_: Option<&str> = { match crate::std_core_list::List_get_platform_::<_, crate::seq::Owned>(&kept, j) { Some(__l2__) => Some(&kept[__l2__]), None => None } };
            if __pick2_.is_some() {
                let mut __kept2_ = __pick2_.unwrap();
                (__kept2_).to_string()
            } else {
                panic!("salvo: unreachable at std/fs/restricted:101:40")
            }
        });
        j = i32::wrapping_sub(j, 1i32);
    }
    let mut rel: String = crate::std_core_string::join_platform_(&parts, &String::from("/"));
    if (crate::std_core_string::size_platform_(&rel) == 0i32) {
        return Some((root).to_string());
    };
    return Some(format!("{}/{}", root, rel));
}

pub fn fs_escaped(path: &str) -> crate::std_core_checked::Checked<crate::std_fs::FsError> {
    return crate::std_core_checked::checked::<crate::std_fs::FsError>(crate::std_fs::FsError::PathEscapes(crate::std_fs::PathEscapes { path: (path).to_string() }));
}

#[derive(Clone)]
pub struct RestrictedFs {
    root: crate::std_fs_path::Path,
    __dep0_: crate::std_fs::Fs,
    __dep1_: crate::std_stream::Streams,
}
crate::lent::lent_by_clone!([] RestrictedFs);

impl RestrictedFs {
    pub fn new(root: crate::std_fs_path::Path, __dep0_: crate::std_fs::Fs, __dep1_: crate::std_stream::Streams) -> Self {
        Self {
            root,
            __dep0_,
            __dep1_
        }
    }
}

impl crate::std_fs::__Stateless_Fs_ for RestrictedFs {
    fn open_read(&self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> {
        let mut path_text: String = crate::std_fs_path::to_str(path);
        let mut real: Option<String> = crate::std_fs_restricted::fs_resolve(&crate::std_fs_path::to_str(&self.root), &path_text);
        if real.is_none() {
            return (crate::std_core_result::Result::Err(crate::std_fs_restricted::fs_escaped(&path_text), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs/restricted:145:13\u{1f}std/fs/restricted/RestrictedFs.open_read");
        };
        let mut real_some = real.unwrap();
        return (self.__dep0_.open_read(&crate::std_fs_path::Path { value: real_some })).returned_("returned\u{1f}std/fs/restricted:148:9\u{1f}std/fs/restricted/RestrictedFs.open_read");
    }
    fn open_read_at(&self, path: &crate::std_fs_path::Path, offset: i64) -> crate::std_core_result::Result<crate::std_stream::InStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> {
        let mut path_text: String = crate::std_fs_path::to_str(path);
        let mut real: Option<String> = crate::std_fs_restricted::fs_resolve(&crate::std_fs_path::to_str(&self.root), &path_text);
        if real.is_none() {
            return (crate::std_core_result::Result::Err(crate::std_fs_restricted::fs_escaped(&path_text), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs/restricted:155:13\u{1f}std/fs/restricted/RestrictedFs.open_read_at");
        };
        let mut real_some2 = real.unwrap();
        return (self.__dep0_.open_read_at(&crate::std_fs_path::Path { value: real_some2 }, offset)).returned_("returned\u{1f}std/fs/restricted:158:9\u{1f}std/fs/restricted/RestrictedFs.open_read_at");
    }
    fn open_write(&self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<crate::std_stream::OutStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> {
        let mut path_text: String = crate::std_fs_path::to_str(path);
        let mut real: Option<String> = crate::std_fs_restricted::fs_resolve(&crate::std_fs_path::to_str(&self.root), &path_text);
        if real.is_none() {
            return (crate::std_core_result::Result::Err(crate::std_fs_restricted::fs_escaped(&path_text), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs/restricted:165:13\u{1f}std/fs/restricted/RestrictedFs.open_write");
        };
        let mut real_some3 = real.unwrap();
        return (self.__dep0_.open_write(&crate::std_fs_path::Path { value: real_some3 })).returned_("returned\u{1f}std/fs/restricted:168:9\u{1f}std/fs/restricted/RestrictedFs.open_write");
    }
    fn open_append(&self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<crate::std_stream::OutStream, crate::std_core_checked::Checked<crate::std_fs::FsError>> {
        let mut path_text: String = crate::std_fs_path::to_str(path);
        let mut real: Option<String> = crate::std_fs_restricted::fs_resolve(&crate::std_fs_path::to_str(&self.root), &path_text);
        if real.is_none() {
            return (crate::std_core_result::Result::Err(crate::std_fs_restricted::fs_escaped(&path_text), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs/restricted:175:13\u{1f}std/fs/restricted/RestrictedFs.open_append");
        };
        let mut real_some4 = real.unwrap();
        return (self.__dep0_.open_append(&crate::std_fs_path::Path { value: real_some4 })).returned_("returned\u{1f}std/fs/restricted:178:9\u{1f}std/fs/restricted/RestrictedFs.open_append");
    }
    fn exists(&self, path: &crate::std_fs_path::Path) -> bool {
        let mut path_text: String = crate::std_fs_path::to_str(path);
        let mut real: Option<String> = crate::std_fs_restricted::fs_resolve(&crate::std_fs_path::to_str(&self.root), &path_text);
        if real.is_none() {
            return false;
        };
        let mut real_some5 = real.unwrap();
        return self.__dep0_.exists(&crate::std_fs_path::Path { value: real_some5 });
    }
    fn metadata(&self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<crate::std_fs::FileInfo, crate::std_core_checked::Checked<crate::std_fs::FsError>> {
        let mut path_text: String = crate::std_fs_path::to_str(path);
        let mut real: Option<String> = crate::std_fs_restricted::fs_resolve(&crate::std_fs_path::to_str(&self.root), &path_text);
        if real.is_none() {
            return (crate::std_core_result::Result::Err(crate::std_fs_restricted::fs_escaped(&path_text), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs/restricted:197:13\u{1f}std/fs/restricted/RestrictedFs.metadata");
        };
        let mut real_some6 = real.unwrap();
        return (self.__dep0_.metadata(&crate::std_fs_path::Path { value: real_some6 })).returned_("returned\u{1f}std/fs/restricted:200:9\u{1f}std/fs/restricted/RestrictedFs.metadata");
    }
    fn list_dir(&self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<Vec<String>, crate::std_core_checked::Checked<crate::std_fs::FsError>> {
        let mut path_text: String = crate::std_fs_path::to_str(path);
        let mut real: Option<String> = crate::std_fs_restricted::fs_resolve(&crate::std_fs_path::to_str(&self.root), &path_text);
        if real.is_none() {
            return (crate::std_core_result::Result::Err(crate::std_fs_restricted::fs_escaped(&path_text), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs/restricted:207:13\u{1f}std/fs/restricted/RestrictedFs.list_dir");
        };
        let mut real_some7 = real.unwrap();
        return (self.__dep0_.list_dir(&crate::std_fs_path::Path { value: real_some7 })).returned_("returned\u{1f}std/fs/restricted:210:9\u{1f}std/fs/restricted/RestrictedFs.list_dir");
    }
    fn create_dirs(&self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_fs::FsError>> {
        let mut path_text: String = crate::std_fs_path::to_str(path);
        let mut real: Option<String> = crate::std_fs_restricted::fs_resolve(&crate::std_fs_path::to_str(&self.root), &path_text);
        if real.is_none() {
            return (crate::std_core_result::Result::Err(crate::std_fs_restricted::fs_escaped(&path_text), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs/restricted:217:13\u{1f}std/fs/restricted/RestrictedFs.create_dirs");
        };
        let mut real_some8 = real.unwrap();
        return (self.__dep0_.create_dirs(&crate::std_fs_path::Path { value: real_some8 })).returned_("returned\u{1f}std/fs/restricted:220:9\u{1f}std/fs/restricted/RestrictedFs.create_dirs");
    }
    fn delete(&self, path: &crate::std_fs_path::Path) -> crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_fs::FsError>> {
        let mut path_text: String = crate::std_fs_path::to_str(path);
        let mut real: Option<String> = crate::std_fs_restricted::fs_resolve(&crate::std_fs_path::to_str(&self.root), &path_text);
        if real.is_none() {
            return (crate::std_core_result::Result::Err(crate::std_fs_restricted::fs_escaped(&path_text), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs/restricted:227:13\u{1f}std/fs/restricted/RestrictedFs.delete");
        };
        let mut real_some9 = real.unwrap();
        return (self.__dep0_.delete(&crate::std_fs_path::Path { value: real_some9 })).returned_("returned\u{1f}std/fs/restricted:230:9\u{1f}std/fs/restricted/RestrictedFs.delete");
    }
    fn rename_path(&self, from: &crate::std_fs_path::Path, to: &crate::std_fs_path::Path) -> crate::std_core_result::Result<(), crate::std_core_checked::Checked<crate::std_fs::FsError>> {
        let mut from_text: String = crate::std_fs_path::to_str(from);
        let mut to_text: String = crate::std_fs_path::to_str(to);
        let mut real_from: Option<String> = crate::std_fs_restricted::fs_resolve(&crate::std_fs_path::to_str(&self.root), &from_text);
        if real_from.is_none() {
            return (crate::std_core_result::Result::Err(crate::std_fs_restricted::fs_escaped(&from_text), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs/restricted:239:13\u{1f}std/fs/restricted/RestrictedFs.rename_path");
        };
        let mut real_to: Option<String> = crate::std_fs_restricted::fs_resolve(&crate::std_fs_path::to_str(&self.root), &to_text);
        if real_to.is_none() {
            return (crate::std_core_result::Result::Err(crate::std_fs_restricted::fs_escaped(&to_text), crate::trace::Trace::none())).returned_("returned\u{1f}std/fs/restricted:243:13\u{1f}std/fs/restricted/RestrictedFs.rename_path");
        };
        let mut real_from_some = real_from.unwrap();
        let mut real_to_some = real_to.unwrap();
        return (self.__dep0_.rename_path(&crate::std_fs_path::Path { value: real_from_some }, &crate::std_fs_path::Path { value: real_to_some })).returned_("returned\u{1f}std/fs/restricted:247:9\u{1f}std/fs/restricted/RestrictedFs.rename_path");
    }
}
