use crate::std_core_list::add_platform_;
use crate::std_core_string::ends_with_platform_;
use crate::std_core_string::is_empty;
use crate::std_core_compare::mix_hash;
use crate::std_core_string::size_platform_;
use crate::std_core_string::split_last;
use crate::std_core_string::split_platform_;
use crate::std_core_string::starts_with_platform_;
use crate::std_core_string::trim_suffix_platform_;


#[derive(Clone, Debug, PartialEq)]
pub struct Path {
    pub value: String,
}
crate::lent::lent_by_clone!([] Path);

impl crate::wire::__Wire_ for Path {
    fn __name_() -> String {
        "Path".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.value, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            value: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn path(text: &str) -> crate::std_fs_path::Path {
    return crate::std_fs_path::Path { value: (text).to_string() };
}

pub fn to_str(p: &crate::std_fs_path::Path) -> String {
    return (p.value).to_string();
}

pub fn is_absolute(p: &crate::std_fs_path::Path) -> bool {
    return crate::std_core_string::starts_with_platform_(&p.value, &String::from("/"));
}

pub fn join__Path_Str_(p: &crate::std_fs_path::Path, child: &str) -> crate::std_fs_path::Path {
    if (crate::std_core_string::starts_with_platform_(child, &String::from("/")) || crate::std_core_string::is_empty(&p.value)) {
        return crate::std_fs_path::path(child);
    };
    if crate::std_core_string::ends_with_platform_(&p.value, &String::from("/")) {
        return crate::std_fs_path::path(&format!("{}{}", p.value, child));
    };
    return crate::std_fs_path::path(&format!("{}/{}", p.value, child));
}

pub fn join__Path_Path_(p: &crate::std_fs_path::Path, child: &crate::std_fs_path::Path) -> crate::std_fs_path::Path {
    return crate::std_fs_path::join__Path_Str_(p, &child.value);
}

pub fn parent(p: &crate::std_fs_path::Path) -> Option<crate::std_fs_path::Path> {
    let mut text: String = crate::std_fs_path::trim_trailing_slashes(&p.value);
    let mut cut: Option<(String, String)> = crate::std_core_string::split_last(&text, &String::from("/"));
    if cut.is_none() {
        return None;
    };
    let mut cut_some = cut.as_ref().unwrap();
    let mut __destructured__1_: (String, String) = cut_some.clone();
    let mut dir: String = __destructured__1_.0;
    let mut _name: String = __destructured__1_.1;
    if crate::std_core_string::is_empty(&dir) {
        if (crate::std_core_string::starts_with_platform_(&text, &String::from("/")) && (crate::std_core_string::size_platform_(&text) > 1i32)) {
            return Some(crate::std_fs_path::path(&String::from("/")));
        };
        return None;
    };
    return Some(crate::std_fs_path::path(&dir));
}

pub fn file_name(p: &crate::std_fs_path::Path) -> Option<String> {
    let mut text: String = crate::std_fs_path::trim_trailing_slashes(&p.value);
    let mut cut: Option<(String, String)> = crate::std_core_string::split_last(&text, &String::from("/"));
    if cut.is_none() {
        if crate::std_core_string::is_empty(&text) {
            return None;
        };
        return Some(text);
    };
    let mut cut_some2 = cut.unwrap();
    let mut __destructured__1_: (String, String) = cut_some2;
    let mut _dir: String = __destructured__1_.0;
    let mut name: String = __destructured__1_.1;
    if crate::std_core_string::is_empty(&name) {
        return None;
    };
    return Some(name);
}

pub fn extension(p: &crate::std_fs_path::Path) -> Option<String> {
    let mut name: Option<String> = crate::std_fs_path::file_name(p);
    if name.is_some() {
        let mut n = name.as_ref().unwrap();
        let mut cut: Option<(String, String)> = crate::std_core_string::split_last(n, &String::from("."));
        if cut.is_none() {
            return None;
        };
        let mut cut_some3 = cut.unwrap();
        let mut __destructured__1_: (String, String) = cut_some3;
        let mut stem: String = __destructured__1_.0;
        let mut ext: String = __destructured__1_.1;
        if crate::std_core_string::is_empty(&stem) {
            return None;
        };
        return Some(ext);
    };
    return None;
}

pub fn stem(p: &crate::std_fs_path::Path) -> Option<String> {
    let mut name: Option<String> = crate::std_fs_path::file_name(p);
    if name.is_some() {
        let mut n = name.unwrap();
        let mut cut: Option<(String, String)> = crate::std_core_string::split_last(&n, &String::from("."));
        if cut.is_none() {
            return Some(n);
        };
        let mut cut_some4 = cut.unwrap();
        let mut __destructured__1_: (String, String) = cut_some4;
        let mut stem: String = __destructured__1_.0;
        let mut _ext: String = __destructured__1_.1;
        if crate::std_core_string::is_empty(&stem) {
            return Some(n);
        };
        return Some(stem);
    };
    return None;
}

pub fn with_extension(p: &crate::std_fs_path::Path, ext: &str) -> crate::std_fs_path::Path {
    let mut s: Option<String> = crate::std_fs_path::stem(p);
    if s.is_some() {
        let mut base = s.as_ref().unwrap();
        let mut name: String = if crate::std_core_string::is_empty(ext) {
            base.to_string()
        } else {
            format!("{}.{}", base, ext)
        };
        let mut up: Option<crate::std_fs_path::Path> = crate::std_fs_path::parent(p);
        if up.is_some() {
            let mut dir = up.as_ref().unwrap();
            return crate::std_fs_path::join__Path_Str_(dir, &name);
        };
        return crate::std_fs_path::path(&name);
    };
    return crate::std_fs_path::path(&(p.value).to_string());
}

pub fn segments(p: &crate::std_fs_path::Path) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for mut part in crate::std_core_string::split_platform_(&p.value, &String::from("/")).into_iter() {
        if !(crate::std_core_string::is_empty(&part)) {
            crate::std_core_list::add_platform_::<String>(&mut out, (part).to_string());
        };
    }
    return out;
}

pub fn trim_trailing_slashes(text: &str) -> String {
    let mut t: String = (text).to_string();
    loop {
        if !(((crate::std_core_string::size_platform_(&t) > 1i32) && crate::std_core_string::ends_with_platform_(&t, &String::from("/")))) {
            break;
        };
        t = crate::std_core_string::trim_suffix_platform_(&t, &String::from("/"));
    }
    return t;
}

pub fn hash(value: &crate::std_fs_path::Path) -> i64 {
    let mut h: i64 = 17i64;
    h = crate::std_core_compare::mix_hash(h, { let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&value.value[..], &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) });
    return h;
}

pub fn eq(a: &crate::std_fs_path::Path, b: &crate::std_fs_path::Path) -> bool {
    if !((&a.value[..] == &b.value[..])) {
        return false;
    };
    return true;
}
