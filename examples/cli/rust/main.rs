#![allow(non_snake_case, non_camel_case_types, unused_mut, unused_parens, unused_imports, dead_code, unreachable_code, unused_variables, path_statements, unused_must_use, suspicious_double_ref_op, non_upper_case_globals, unused_braces, unused_assignments)]
#[path = "lent.rs"]
pub mod lent;
#[path = "strings.rs"]
pub mod strings;
#[path = "seq.rs"]
pub mod seq;
#[path = "index.rs"]
pub mod index;
#[path = "trace.rs"]
pub mod trace;
#[path = "hosttime.rs"]
pub mod hosttime;
#[path = "wire.rs"]
pub mod wire;
#[path = "std/args.rs"]
pub mod std_args;
#[path = "std/args/lex.rs"]
pub mod std_args_lex;
#[path = "std/core/basic.rs"]
pub mod std_core_basic;
#[path = "std/core/checked.rs"]
pub mod std_core_checked;
#[path = "std/core/compare.rs"]
pub mod std_core_compare;
#[path = "std/core/console.rs"]
pub mod std_core_console;
#[path = "std/core/index.rs"]
pub mod std_core_index;
#[path = "std/core/list.rs"]
pub mod std_core_list;
#[path = "std/core/nonempty.rs"]
pub mod std_core_nonempty;
#[path = "std/core/range.rs"]
pub mod std_core_range;
#[path = "std/core/result.rs"]
pub mod std_core_result;
#[path = "std/core/string.rs"]
pub mod std_core_string;
#[path = "std/process.rs"]
pub mod std_process;
#[path = "platform/std/args.rs"]
pub mod platform_std_args;
#[path = "platform/std/core/console.rs"]
pub mod platform_std_core_console;
#[path = "platform/std/core/list.rs"]
pub mod platform_std_core_list;
#[path = "platform/std/core/string.rs"]
pub mod platform_std_core_string;
#[path = "platform/std/process.rs"]
pub mod platform_std_process;

use crate::std_args::ArgError;
use crate::std_args::ArgSpec;
use crate::std_args::CmdSpec;
use crate::std_core_console::Console;
use crate::std_args::Found;
use crate::std_args::GroupSpec;
use crate::std_core_range::InRange__Int_qualifies_;
use crate::std_core_string::Int_from_str;
use crate::std_core_list::List_new;
use crate::std_core_nonempty::NonEmpty_qualifies_;
use crate::std_args::OptSpec;
use crate::std_args::Spec;
use crate::std_core_string::Str_from_str;
use crate::std_core_console::Str_println;
use crate::std_args::add_one;
use crate::std_core_list::add_platform_;
use crate::std_args::any_given;
use crate::std_args::args_or_exit;
use crate::std_args::built;
use crate::std_args::check_value;
use crate::std_args::command_name;
use crate::std_args::eval;
use crate::std_args::given;
use crate::std_args::group_errors;
use crate::std_args::is_command;
use crate::std_core_list::is_empty;
use crate::std_core_string::join_platform_;
use crate::std_args::literal_text;
use crate::std_args::merge_group;
use crate::std_args::message;
use crate::std_args::parse_args;
use crate::std_args::parse_named;
use crate::std_args::read_all;
use crate::std_args::read_optional;
use crate::std_args::read_value;
use crate::std_args::shown_name;
use crate::std_core_list::size_platform_;
use crate::std_args::value_of;


#[derive(Clone, Debug, PartialEq)]
pub struct Tool {
    pub verbose: bool,
    pub command: Option<crate::ServeOrFetch>,
}
crate::lent::lent_by_clone!([] Tool);

impl crate::wire::__Wire_ for Tool {
    fn __name_() -> String {
        "Tool§main".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.verbose, out);
        crate::wire::__Wire_::__enc_(&self.command, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            verbose: crate::wire::__Wire_::__dec_(r)?,
            command: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn Tool_arg_spec() -> crate::std_args::Spec {
    let mut opts: Vec<crate::std_args::OptSpec> = vec![];
    let mut args: Vec<crate::std_args::ArgSpec> = vec![];
    let mut groups: Vec<crate::std_args::GroupSpec> = vec![];
    let mut commands: Vec<crate::std_args::CmdSpec> = vec![];
    let mut command_required: bool = false;
    let mut command_fields: i32 = 0i32;
    let mut required: bool = false;
    let mut many: bool = false;
    let mut switch: bool = false;
    let mut default_text: Option<String> = None;
    let mut choices: Vec<String> = vec![];
    let mut exclusive: bool = false;
    switch = true;
    if exclusive {
        crate::std_args::add_one(&mut groups, &String::from("verbose"), required, Some(String::from("Print more.")));
    };
    let mut short: Option<char> = None;
    short = Some('v');
    let mut short__1_ = short.unwrap();
    let mut opt: crate::std_args::OptSpec = crate::std_args::OptSpec { field: String::from("verbose"), short: Some(short__1_), takes_value: !(switch), repeats: many, required: (required && !(exclusive)), help: Some(String::from("Print more.")), default_text: default_text, choices: choices, group: None };
    if (!(exclusive) || !(crate::std_core_list::is_empty::<String>(&opt.choices))) {
        crate::std_core_list::add_platform_::<crate::std_args::OptSpec>(&mut opts, opt);
    };
    command_fields = i32::wrapping_add(command_fields, 1i32);
    let mut child: crate::std_args::Spec = crate::Serve_arg_spec();
    crate::std_core_list::add_platform_::<crate::std_args::CmdSpec>(&mut commands, crate::std_args::CmdSpec { name: (child.name).to_string(), about: (child.about).clone() });
    let mut child__2_: crate::std_args::Spec = crate::Fetch_arg_spec();
    crate::std_core_list::add_platform_::<crate::std_args::CmdSpec>(&mut commands, crate::std_args::CmdSpec { name: (child__2_.name).to_string(), about: (child__2_.about).clone() });
    let mut name: String = crate::std_args::command_name(&String::from("Tool"));
    return crate::std_args::Spec { name: name, about: Some(String::from("A toy file server.")), opts: opts, args: args, groups: groups, commands: commands, command_required: command_required, command_fields: command_fields };
}

pub fn Tool_from_found(found: &crate::std_args::Found) -> crate::std_core_result::Result<crate::Tool, Vec<crate::std_args::ArgError>> {
    let mut errors: Vec<crate::std_args::ArgError> = vec![];
    for mut e in found.errors.iter() {
        crate::std_core_list::add_platform_::<crate::std_args::ArgError>(&mut errors, (e).clone());
    }
    let mut s: crate::std_args::Spec = crate::Serve_arg_spec();
    if crate::std_args::is_command(found, &s.name) {
        let mut r: crate::std_core_result::Result<crate::Serve, Vec<crate::std_args::ArgError>> = crate::std_args::parse_named::<crate::Serve>(&found.rest, Some((found.path).to_string()), &mut || crate::Serve_arg_spec(), &mut |__a0_: &crate::std_args::Found| crate::Serve_from_found(__a0_));
        crate::std_args::group_errors::<crate::Serve>(&mut errors, r, 0i32);
    };
    let mut s__1_: crate::std_args::Spec = crate::Fetch_arg_spec();
    if crate::std_args::is_command(found, &s__1_.name) {
        let mut r: crate::std_core_result::Result<crate::Fetch, Vec<crate::std_args::ArgError>> = crate::std_args::parse_named::<crate::Fetch>(&found.rest, Some((found.path).to_string()), &mut || crate::Fetch_arg_spec(), &mut |__a0_: &crate::std_args::Found| crate::Fetch_from_found(__a0_));
        crate::std_args::group_errors::<crate::Fetch>(&mut errors, r, 0i32);
    };
    if crate::std_core_nonempty::NonEmpty_qualifies_::<Vec<crate::std_args::ArgError>>(&errors, &mut |__a0_: &Vec<crate::std_args::ArgError>| crate::std_core_list::size_platform_(__a0_)) {
        return (crate::std_core_result::Result::Err(errors, crate::trace::Trace::none())).returned_("returned\u{1f}main:15:30\u{1f}main/Tool.from_found");
    };
    return (crate::std_core_result::Result::Ok(crate::Tool { verbose: crate::std_args::eval({ let mut found = found.clone(); move || -> bool {
        return crate::std_args::given(&found, &String::from("verbose"));
    } }), command: crate::std_args::eval({ let mut found = found.clone(); let mut s = s.clone(); move || -> Option<crate::ServeOrFetch> {
        let mut s: crate::std_args::Spec = crate::Serve_arg_spec();
        if crate::std_args::is_command(&found, &s.name) {
            return Some(crate::ServeOrFetch::Serve(crate::std_args::built::<crate::Serve>(crate::std_args::parse_named::<crate::Serve>(&found.rest, Some((found.path).to_string()), &mut || crate::Serve_arg_spec(), &mut |__a0_: &crate::std_args::Found| crate::Serve_from_found(__a0_)))));
        };
        let mut s__2_: crate::std_args::Spec = crate::Fetch_arg_spec();
        if crate::std_args::is_command(&found, &s__2_.name) {
            return Some(crate::ServeOrFetch::Fetch(crate::std_args::built::<crate::Fetch>(crate::std_args::parse_named::<crate::Fetch>(&found.rest, Some((found.path).to_string()), &mut || crate::Fetch_arg_spec(), &mut |__a0_: &crate::std_args::Found| crate::Fetch_from_found(__a0_)))));
        };
        return None;
    } }) })).returned_("returned\u{1f}main:15:30\u{1f}main/Tool.from_found");
}

#[derive(Clone, Debug, PartialEq)]
pub struct Serve {
    pub net: crate::Net,
    pub port: i32,
    pub output: String,
    pub tls: Option<crate::Tls>,
    pub files: Vec<String>,
}
crate::lent::lent_by_clone!([] Serve);

impl crate::wire::__Wire_ for Serve {
    fn __name_() -> String {
        "Serve§main".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.net, out);
        crate::wire::__Wire_::__enc_(&self.port, out);
        crate::wire::__Wire_::__enc_(&self.output, out);
        crate::wire::__Wire_::__enc_(&self.tls, out);
        crate::wire::__Wire_::__enc_(&self.files, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            net: crate::wire::__Wire_::__dec_(r)?,
            port: crate::wire::__Wire_::__dec_(r)?,
            output: { let __v_: String = crate::wire::__Wire_::__dec_(r)?; if !(matches!((&__v_).as_str(), "json" | "text")) { return None; } __v_ },
            tls: crate::wire::__Wire_::__dec_(r)?,
            files: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn Serve_arg_spec() -> crate::std_args::Spec {
    let mut opts: Vec<crate::std_args::OptSpec> = vec![];
    let mut args: Vec<crate::std_args::ArgSpec> = vec![];
    let mut groups: Vec<crate::std_args::GroupSpec> = vec![];
    let mut commands: Vec<crate::std_args::CmdSpec> = vec![];
    let mut command_required: bool = false;
    let mut command_fields: i32 = 0i32;
    let mut child: crate::std_args::Spec = crate::Net_arg_spec();
    crate::std_args::merge_group(&mut opts, &mut groups, &child, &String::from("net"), &String::from("flat"), None);
    let mut required: bool = false;
    let mut many: bool = false;
    let mut switch: bool = false;
    let mut default_text: Option<String> = None;
    let mut choices: Vec<String> = vec![];
    let mut exclusive: bool = false;
    default_text = Some(format!("{}", {
        let mut __default__1_: i32 = 8080i32;
        if !(crate::std_core_range::InRange__Int_qualifies_(__default__1_, 1i32, 65535i32)) { panic!("salvo: {} at main:36:16", String::from("the default for field `port` is not `InRange(1, 65535) Int`")) };
        __default__1_
    }));
    if exclusive {
        crate::std_args::add_one(&mut groups, &String::from("port"), required, Some(String::from("Port to listen on.")));
    };
    let mut short: Option<char> = None;
    short = Some('p');
    let mut short__2_ = short.unwrap();
    let mut default_text__3_ = default_text.unwrap();
    let mut opt: crate::std_args::OptSpec = crate::std_args::OptSpec { field: String::from("port"), short: Some(short__2_), takes_value: !(switch), repeats: many, required: (required && !(exclusive)), help: Some(String::from("Port to listen on.")), default_text: Some(default_text__3_), choices: choices, group: None };
    if (!(exclusive) || !(crate::std_core_list::is_empty::<String>(&opt.choices))) {
        crate::std_core_list::add_platform_::<crate::std_args::OptSpec>(&mut opts, opt);
    };
    let mut required__4_: bool = false;
    let mut many__5_: bool = false;
    let mut switch__6_: bool = false;
    let mut default_text__7_: Option<String> = None;
    let mut choices__8_: Vec<String> = vec![];
    let mut exclusive__9_: bool = false;
    default_text__7_ = Some(String::from("text"));
    crate::std_core_list::add_platform_::<String>(&mut choices__8_, crate::std_args::literal_text(&String::from("\"json\"")));
    crate::std_core_list::add_platform_::<String>(&mut choices__8_, crate::std_args::literal_text(&String::from("\"text\"")));
    if exclusive__9_ {
        crate::std_args::add_one(&mut groups, &String::from("output"), required__4_, Some(String::from("Output format.")));
    };
    let mut short__10_: Option<char> = None;
    let mut default_text__11_ = default_text__7_.unwrap();
    let mut opt__12_: crate::std_args::OptSpec = crate::std_args::OptSpec { field: String::from("output"), short: short__10_, takes_value: !(switch__6_), repeats: many__5_, required: (required__4_ && !(exclusive__9_)), help: Some(String::from("Output format.")), default_text: Some(default_text__11_), choices: choices__8_, group: None };
    if (!(exclusive__9_) || !(crate::std_core_list::is_empty::<String>(&opt__12_.choices))) {
        crate::std_core_list::add_platform_::<crate::std_args::OptSpec>(&mut opts, opt__12_);
    };
    let mut child__13_: crate::std_args::Spec = crate::Tls_arg_spec();
    crate::std_args::merge_group(&mut opts, &mut groups, &child__13_, &String::from("tls"), &String::from("together"), Some(String::from("TLS (give both or neither).")));
    let mut required__14_: bool = false;
    let mut many__15_: bool = false;
    let mut switch__16_: bool = false;
    let mut default_text__17_: Option<String> = None;
    let mut choices__18_: Vec<String> = vec![];
    let mut exclusive__19_: bool = false;
    many__15_ = true;
    required__14_ = true;
    if exclusive__19_ {
        crate::std_args::add_one(&mut groups, &String::from("files"), required__14_, Some(String::from("Files to serve.")));
    };
    let mut short__20_: Option<char> = None;
    let mut opt__21_: crate::std_args::OptSpec = crate::std_args::OptSpec { field: String::from("files"), short: short__20_, takes_value: !(switch__16_), repeats: many__15_, required: (required__14_ && !(exclusive__19_)), help: Some(String::from("Files to serve.")), default_text: default_text__17_, choices: choices__18_, group: None };
    if exclusive__19_ {
        panic!("salvo: positional `files` is a choice of option groups at main:49:16");
    };
    crate::std_core_list::add_platform_::<crate::std_args::ArgSpec>(&mut args, crate::std_args::ArgSpec { field: (opt__21_.field).to_string(), help: (opt__21_.help).clone(), required: opt__21_.required, many: opt__21_.repeats });
    let mut name: String = crate::std_args::command_name(&String::from("Serve"));
    return crate::std_args::Spec { name: name, about: Some(String::from("Serve files over HTTP.")), opts: opts, args: args, groups: groups, commands: commands, command_required: command_required, command_fields: command_fields };
}

pub fn Serve_from_found(found: &crate::std_args::Found) -> crate::std_core_result::Result<crate::Serve, Vec<crate::std_args::ArgError>> {
    let mut errors: Vec<crate::std_args::ArgError> = vec![];
    for mut e in found.errors.iter() {
        crate::std_core_list::add_platform_::<crate::std_args::ArgError>(&mut errors, (e).clone());
    }
    let mut r: crate::std_core_result::Result<crate::Net, Vec<crate::std_args::ArgError>> = crate::Net_from_found(found);
    crate::std_args::group_errors::<crate::Net>(&mut errors, r, crate::std_core_list::size_platform_::<crate::std_args::ArgError>(&found.errors));
    let mut positional: bool = false;
    let mut shown: String = crate::std_args::shown_name(&String::from("port"), positional);
    let mut what: String = String::from("a valid value");
    what = String::from("an integer");
    crate::std_args::check_value::<i32>(&mut errors, found, &String::from("port"), &shown, &what, &mut |mut v| -> Option<String> {
        if !(crate::std_core_range::InRange__Int_qualifies_(v, 1i32, 65535i32)) {
            Some(format!("{} is not in 1..65535", v))
        } else {
            None
        }
    }, &mut |__a0_: &str| crate::std_core_string::Int_from_str(__a0_));
    let mut s: crate::std_args::Spec = crate::Tls_arg_spec();
    if crate::std_args::any_given(found, &s) {
        let mut r: crate::std_core_result::Result<crate::Tls, Vec<crate::std_args::ArgError>> = crate::Tls_from_found(found);
        crate::std_args::group_errors::<crate::Tls>(&mut errors, r, crate::std_core_list::size_platform_::<crate::std_args::ArgError>(&found.errors));
    };
    let mut positional__1_: bool = false;
    positional__1_ = true;
    let mut shown__2_: String = crate::std_args::shown_name(&String::from("files"), positional__1_);
    let mut what__3_: String = String::from("a valid value");
    crate::std_args::check_value::<String>(&mut errors, found, &String::from("files"), &shown__2_, &what__3_, &mut |mut _v| -> Option<String> {
        None
    }, &mut |__a0_: &str| crate::std_core_string::Str_from_str(__a0_));
    if crate::std_core_nonempty::NonEmpty_qualifies_::<Vec<crate::std_args::ArgError>>(&errors, &mut |__a0_: &Vec<crate::std_args::ArgError>| crate::std_core_list::size_platform_(__a0_)) {
        return (crate::std_core_result::Result::Err(errors, crate::trace::Trace::none())).returned_("returned\u{1f}main:26:31\u{1f}main/Serve.from_found");
    };
    return (crate::std_core_result::Result::Ok(crate::Serve { net: crate::std_args::eval({ let mut found = found.clone(); move || -> crate::Net {
        return crate::std_args::built::<crate::Net>(crate::Net_from_found(&found));
    } }), port: crate::std_args::eval({ let mut found = found.clone(); move || -> i32 {
        return crate::std_args::read_value::<i32, i32>(&found, &String::from("port"), Some({
            let mut __default__4_: i32 = 8080i32;
            if !(crate::std_core_range::InRange__Int_qualifies_(__default__4_, 1i32, 65535i32)) { panic!("salvo: {} at main:36:16", String::from("the default for field `port` is not `InRange(1, 65535) Int`")) };
            __default__4_
        }), &mut |mut v| -> Option<i32> {
            if crate::std_core_range::InRange__Int_qualifies_(v, 1i32, 65535i32) {
                Some(v)
            } else {
                None
            }
        }, &mut |__a0_: &str| crate::std_core_string::Int_from_str(__a0_));
    } }), output: crate::std_args::eval({ let mut found = found.clone(); move || -> String {
        let mut v: Option<String> = crate::std_args::value_of(&found, &String::from("output"));
        if !(v.is_none()) {
            if (match &v { Some(__v_) => __v_ == &"json", #[allow(unreachable_patterns)] _ => false }) {
                let mut v__5_ = v.unwrap();
                return v__5_;
            };
            if (match &v { Some(__v_) => __v_ == &"text", #[allow(unreachable_patterns)] _ => false }) {
                let mut v__6_ = v.unwrap();
                return v__6_;
            };
        };
        return String::from("text");
    } }), tls: crate::std_args::eval({ let mut found = found.clone(); let mut s = s.clone(); move || -> Option<crate::Tls> {
        let mut s: crate::std_args::Spec = crate::Tls_arg_spec();
        if crate::std_args::any_given(&found, &s) {
            return Some(crate::std_args::built::<crate::Tls>(crate::Tls_from_found(&found)));
        };
        return None;
    } }), files: crate::std_args::eval({ let mut found = found.clone(); move || -> Vec<String> {
        let mut all: Vec<String> = crate::std_args::read_all::<String>(&found, &String::from("files"), &mut |__a0_: &str| crate::std_core_string::Str_from_str(__a0_));
        if crate::std_core_nonempty::NonEmpty_qualifies_::<Vec<String>>(&all, &mut |__a0_: &Vec<String>| crate::std_core_list::size_platform_(__a0_)) {
            return all;
        };
        panic!("salvo: `files` was checked as required at main:49:16")
    } }) })).returned_("returned\u{1f}main:26:31\u{1f}main/Serve.from_found");
}

#[derive(Clone, Debug, PartialEq)]
pub struct Net {
    pub host: String,
    pub workers: Option<i32>,
}
crate::lent::lent_by_clone!([] Net);

impl crate::wire::__Wire_ for Net {
    fn __name_() -> String {
        "Net§main".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.host, out);
        crate::wire::__Wire_::__enc_(&self.workers, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            host: crate::wire::__Wire_::__dec_(r)?,
            workers: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn Net_arg_spec() -> crate::std_args::Spec {
    let mut opts: Vec<crate::std_args::OptSpec> = vec![];
    let mut args: Vec<crate::std_args::ArgSpec> = vec![];
    let mut groups: Vec<crate::std_args::GroupSpec> = vec![];
    let mut commands: Vec<crate::std_args::CmdSpec> = vec![];
    let mut command_required: bool = false;
    let mut command_fields: i32 = 0i32;
    let mut required: bool = false;
    let mut many: bool = false;
    let mut switch: bool = false;
    let mut default_text: Option<String> = None;
    let mut choices: Vec<String> = vec![];
    let mut exclusive: bool = false;
    default_text = Some(String::from("127.0.0.1"));
    if exclusive {
        crate::std_args::add_one(&mut groups, &String::from("host"), required, Some(String::from("Address to bind.")));
    };
    let mut short: Option<char> = None;
    let mut default_text__1_ = default_text.unwrap();
    let mut opt: crate::std_args::OptSpec = crate::std_args::OptSpec { field: String::from("host"), short: short, takes_value: !(switch), repeats: many, required: (required && !(exclusive)), help: Some(String::from("Address to bind.")), default_text: Some(default_text__1_), choices: choices, group: None };
    if (!(exclusive) || !(crate::std_core_list::is_empty::<String>(&opt.choices))) {
        crate::std_core_list::add_platform_::<crate::std_args::OptSpec>(&mut opts, opt);
    };
    let mut required__2_: bool = false;
    let mut many__3_: bool = false;
    let mut switch__4_: bool = false;
    let mut default_text__5_: Option<String> = None;
    let mut choices__6_: Vec<String> = vec![];
    let mut exclusive__7_: bool = false;
    if exclusive__7_ {
        crate::std_args::add_one(&mut groups, &String::from("workers"), required__2_, Some(String::from("Connections served at once.")));
    };
    let mut short__8_: Option<char> = None;
    let mut opt__9_: crate::std_args::OptSpec = crate::std_args::OptSpec { field: String::from("workers"), short: short__8_, takes_value: !(switch__4_), repeats: many__3_, required: (required__2_ && !(exclusive__7_)), help: Some(String::from("Connections served at once.")), default_text: default_text__5_, choices: choices__6_, group: None };
    if (!(exclusive__7_) || !(crate::std_core_list::is_empty::<String>(&opt__9_.choices))) {
        crate::std_core_list::add_platform_::<crate::std_args::OptSpec>(&mut opts, opt__9_);
    };
    let mut name: String = crate::std_args::command_name(&String::from("Net"));
    return crate::std_args::Spec { name: name, about: Some(String::from("Network options.")), opts: opts, args: args, groups: groups, commands: commands, command_required: command_required, command_fields: command_fields };
}

pub fn Net_from_found(found: &crate::std_args::Found) -> crate::std_core_result::Result<crate::Net, Vec<crate::std_args::ArgError>> {
    let mut errors: Vec<crate::std_args::ArgError> = vec![];
    for mut e in found.errors.iter() {
        crate::std_core_list::add_platform_::<crate::std_args::ArgError>(&mut errors, (e).clone());
    }
    let mut positional: bool = false;
    let mut shown: String = crate::std_args::shown_name(&String::from("host"), positional);
    let mut what: String = String::from("a valid value");
    crate::std_args::check_value::<String>(&mut errors, found, &String::from("host"), &shown, &what, &mut |mut v| -> Option<String> {
        None
    }, &mut |__a0_: &str| crate::std_core_string::Str_from_str(__a0_));
    let mut positional__1_: bool = false;
    let mut shown__2_: String = crate::std_args::shown_name(&String::from("workers"), positional__1_);
    let mut what__3_: String = String::from("a valid value");
    what__3_ = String::from("an integer");
    crate::std_args::check_value::<i32>(&mut errors, found, &String::from("workers"), &shown__2_, &what__3_, &mut |mut _v| -> Option<String> {
        None
    }, &mut |__a0_: &str| crate::std_core_string::Int_from_str(__a0_));
    if crate::std_core_nonempty::NonEmpty_qualifies_::<Vec<crate::std_args::ArgError>>(&errors, &mut |__a0_: &Vec<crate::std_args::ArgError>| crate::std_core_list::size_platform_(__a0_)) {
        return (crate::std_core_result::Result::Err(errors, crate::trace::Trace::none())).returned_("returned\u{1f}main:53:29\u{1f}main/Net.from_found");
    };
    return (crate::std_core_result::Result::Ok(crate::Net { host: crate::std_args::eval({ let mut found = found.clone(); move || -> String {
        return crate::std_args::read_value::<String, String>(&found, &String::from("host"), Some(String::from("127.0.0.1")), &mut |mut v| -> Option<String> {
            if true {
                Some(v.clone())
            } else {
                None
            }
        }, &mut |__a0_: &str| crate::std_core_string::Str_from_str(__a0_));
    } }), workers: crate::std_args::eval({ let mut found = found.clone(); move || -> Option<i32> {
        return crate::std_args::read_optional::<i32>(&found, &String::from("workers"), &mut |__a0_: &str| crate::std_core_string::Int_from_str(__a0_));
    } }) })).returned_("returned\u{1f}main:53:29\u{1f}main/Net.from_found");
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tls {
    pub cert: String,
    pub key: String,
}
crate::lent::lent_by_clone!([] Tls);

impl crate::wire::__Wire_ for Tls {
    fn __name_() -> String {
        "Tls§main".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.cert, out);
        crate::wire::__Wire_::__enc_(&self.key, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            cert: crate::wire::__Wire_::__dec_(r)?,
            key: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn Tls_arg_spec() -> crate::std_args::Spec {
    let mut opts: Vec<crate::std_args::OptSpec> = vec![];
    let mut args: Vec<crate::std_args::ArgSpec> = vec![];
    let mut groups: Vec<crate::std_args::GroupSpec> = vec![];
    let mut commands: Vec<crate::std_args::CmdSpec> = vec![];
    let mut command_required: bool = false;
    let mut command_fields: i32 = 0i32;
    let mut required: bool = false;
    let mut many: bool = false;
    let mut switch: bool = false;
    let mut default_text: Option<String> = None;
    let mut choices: Vec<String> = vec![];
    let mut exclusive: bool = false;
    required = true;
    if exclusive {
        crate::std_args::add_one(&mut groups, &String::from("cert"), required, Some(String::from("Certificate file.")));
    };
    let mut short: Option<char> = None;
    let mut opt: crate::std_args::OptSpec = crate::std_args::OptSpec { field: String::from("cert"), short: short, takes_value: !(switch), repeats: many, required: (required && !(exclusive)), help: Some(String::from("Certificate file.")), default_text: default_text, choices: choices, group: None };
    if (!(exclusive) || !(crate::std_core_list::is_empty::<String>(&opt.choices))) {
        crate::std_core_list::add_platform_::<crate::std_args::OptSpec>(&mut opts, opt);
    };
    let mut required__1_: bool = false;
    let mut many__2_: bool = false;
    let mut switch__3_: bool = false;
    let mut default_text__4_: Option<String> = None;
    let mut choices__5_: Vec<String> = vec![];
    let mut exclusive__6_: bool = false;
    required__1_ = true;
    if exclusive__6_ {
        crate::std_args::add_one(&mut groups, &String::from("key"), required__1_, Some(String::from("Private key file.")));
    };
    let mut short__7_: Option<char> = None;
    let mut opt__8_: crate::std_args::OptSpec = crate::std_args::OptSpec { field: String::from("key"), short: short__7_, takes_value: !(switch__3_), repeats: many__2_, required: (required__1_ && !(exclusive__6_)), help: Some(String::from("Private key file.")), default_text: default_text__4_, choices: choices__5_, group: None };
    if (!(exclusive__6_) || !(crate::std_core_list::is_empty::<String>(&opt__8_.choices))) {
        crate::std_core_list::add_platform_::<crate::std_args::OptSpec>(&mut opts, opt__8_);
    };
    let mut name: String = crate::std_args::command_name(&String::from("Tls"));
    return crate::std_args::Spec { name: name, about: None, opts: opts, args: args, groups: groups, commands: commands, command_required: command_required, command_fields: command_fields };
}

pub fn Tls_from_found(found: &crate::std_args::Found) -> crate::std_core_result::Result<crate::Tls, Vec<crate::std_args::ArgError>> {
    let mut errors: Vec<crate::std_args::ArgError> = vec![];
    for mut e in found.errors.iter() {
        crate::std_core_list::add_platform_::<crate::std_args::ArgError>(&mut errors, (e).clone());
    }
    let mut positional: bool = false;
    let mut shown: String = crate::std_args::shown_name(&String::from("cert"), positional);
    let mut what: String = String::from("a valid value");
    crate::std_args::check_value::<String>(&mut errors, found, &String::from("cert"), &shown, &what, &mut |mut v| -> Option<String> {
        None
    }, &mut |__a0_: &str| crate::std_core_string::Str_from_str(__a0_));
    let mut positional__1_: bool = false;
    let mut shown__2_: String = crate::std_args::shown_name(&String::from("key"), positional__1_);
    let mut what__3_: String = String::from("a valid value");
    crate::std_args::check_value::<String>(&mut errors, found, &String::from("key"), &shown__2_, &what__3_, &mut |mut v| -> Option<String> {
        None
    }, &mut |__a0_: &str| crate::std_core_string::Str_from_str(__a0_));
    if crate::std_core_nonempty::NonEmpty_qualifies_::<Vec<crate::std_args::ArgError>>(&errors, &mut |__a0_: &Vec<crate::std_args::ArgError>| crate::std_core_list::size_platform_(__a0_)) {
        return (crate::std_core_result::Result::Err(errors, crate::trace::Trace::none())).returned_("returned\u{1f}main:60:29\u{1f}main/Tls.from_found");
    };
    return (crate::std_core_result::Result::Ok(crate::Tls { cert: crate::std_args::eval({ let mut found = found.clone(); move || -> String {
        return crate::std_args::read_value::<String, String>(&found, &String::from("cert"), None, &mut |mut v| -> Option<String> {
            if true {
                Some(v.clone())
            } else {
                None
            }
        }, &mut |__a0_: &str| crate::std_core_string::Str_from_str(__a0_));
    } }), key: crate::std_args::eval({ let mut found = found.clone(); move || -> String {
        return crate::std_args::read_value::<String, String>(&found, &String::from("key"), None, &mut |mut v| -> Option<String> {
            if true {
                Some(v.clone())
            } else {
                None
            }
        }, &mut |__a0_: &str| crate::std_core_string::Str_from_str(__a0_));
    } }) })).returned_("returned\u{1f}main:60:29\u{1f}main/Tls.from_found");
}

#[derive(Clone, Debug, PartialEq)]
pub struct Fetch {
    pub source: crate::InputSource,
    pub header: Vec<String>,
}
crate::lent::lent_by_clone!([] Fetch);

impl crate::wire::__Wire_ for Fetch {
    fn __name_() -> String {
        "Fetch§main".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.source, out);
        crate::wire::__Wire_::__enc_(&self.header, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            source: crate::wire::__Wire_::__dec_(r)?,
            header: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn Fetch_arg_spec() -> crate::std_args::Spec {
    let mut opts: Vec<crate::std_args::OptSpec> = vec![];
    let mut args: Vec<crate::std_args::ArgSpec> = vec![];
    let mut groups: Vec<crate::std_args::GroupSpec> = vec![];
    let mut commands: Vec<crate::std_args::CmdSpec> = vec![];
    let mut command_required: bool = false;
    let mut command_fields: i32 = 0i32;
    let mut required: bool = false;
    let mut many: bool = false;
    let mut switch: bool = false;
    let mut default_text: Option<String> = None;
    let mut choices: Vec<String> = vec![];
    let mut exclusive: bool = false;
    required = true;
    let mut child: crate::std_args::Spec = crate::FromUrl_arg_spec();
    crate::std_args::merge_group(&mut opts, &mut groups, &child, &String::from("source/FromUrl"), &String::from("arm"), None);
    exclusive = true;
    let mut child__1_: crate::std_args::Spec = crate::FromFile_arg_spec();
    crate::std_args::merge_group(&mut opts, &mut groups, &child__1_, &String::from("source/FromFile"), &String::from("arm"), None);
    exclusive = true;
    let mut child__2_: crate::std_args::Spec = crate::FromStdin_arg_spec();
    crate::std_args::merge_group(&mut opts, &mut groups, &child__2_, &String::from("source/FromStdin"), &String::from("arm"), None);
    exclusive = true;
    if exclusive {
        crate::std_args::add_one(&mut groups, &String::from("source"), required, Some(String::from("Where to read.")));
    };
    let mut short: Option<char> = None;
    let mut opt: crate::std_args::OptSpec = crate::std_args::OptSpec { field: String::from("source"), short: short, takes_value: !(switch), repeats: many, required: (required && !(exclusive)), help: Some(String::from("Where to read.")), default_text: default_text, choices: choices, group: None };
    if (!(exclusive) || !(crate::std_core_list::is_empty::<String>(&opt.choices))) {
        crate::std_core_list::add_platform_::<crate::std_args::OptSpec>(&mut opts, opt);
    };
    let mut required__3_: bool = false;
    let mut many__4_: bool = false;
    let mut switch__5_: bool = false;
    let mut default_text__6_: Option<String> = None;
    let mut choices__7_: Vec<String> = vec![];
    let mut exclusive__8_: bool = false;
    many__4_ = true;
    if exclusive__8_ {
        crate::std_args::add_one(&mut groups, &String::from("header"), required__3_, Some(String::from("A header line to send; repeatable.")));
    };
    let mut short__9_: Option<char> = None;
    let mut opt__10_: crate::std_args::OptSpec = crate::std_args::OptSpec { field: String::from("header"), short: short__9_, takes_value: !(switch__5_), repeats: many__4_, required: (required__3_ && !(exclusive__8_)), help: Some(String::from("A header line to send; repeatable.")), default_text: default_text__6_, choices: choices__7_, group: None };
    if (!(exclusive__8_) || !(crate::std_core_list::is_empty::<String>(&opt__10_.choices))) {
        crate::std_core_list::add_platform_::<crate::std_args::OptSpec>(&mut opts, opt__10_);
    };
    let mut name: String = crate::std_args::command_name(&String::from("Fetch"));
    return crate::std_args::Spec { name: name, about: Some(String::from("Fetch a document.")), opts: opts, args: args, groups: groups, commands: commands, command_required: command_required, command_fields: command_fields };
}

pub fn Fetch_from_found(found: &crate::std_args::Found) -> crate::std_core_result::Result<crate::Fetch, Vec<crate::std_args::ArgError>> {
    let mut errors: Vec<crate::std_args::ArgError> = vec![];
    for mut e in found.errors.iter() {
        crate::std_core_list::add_platform_::<crate::std_args::ArgError>(&mut errors, (e).clone());
    }
    let mut s: crate::std_args::Spec = crate::FromUrl_arg_spec();
    if crate::std_args::any_given(found, &s) {
        let mut r: crate::std_core_result::Result<crate::FromUrl, Vec<crate::std_args::ArgError>> = crate::FromUrl_from_found(found);
        crate::std_args::group_errors::<crate::FromUrl>(&mut errors, r, crate::std_core_list::size_platform_::<crate::std_args::ArgError>(&found.errors));
    };
    let mut s__1_: crate::std_args::Spec = crate::FromFile_arg_spec();
    if crate::std_args::any_given(found, &s__1_) {
        let mut r: crate::std_core_result::Result<crate::FromFile, Vec<crate::std_args::ArgError>> = crate::FromFile_from_found(found);
        crate::std_args::group_errors::<crate::FromFile>(&mut errors, r, crate::std_core_list::size_platform_::<crate::std_args::ArgError>(&found.errors));
    };
    let mut s__2_: crate::std_args::Spec = crate::FromStdin_arg_spec();
    if crate::std_args::any_given(found, &s__2_) {
        let mut r: crate::std_core_result::Result<crate::FromStdin, Vec<crate::std_args::ArgError>> = crate::FromStdin_from_found(found);
        crate::std_args::group_errors::<crate::FromStdin>(&mut errors, r, crate::std_core_list::size_platform_::<crate::std_args::ArgError>(&found.errors));
    };
    let mut positional: bool = false;
    let mut shown: String = crate::std_args::shown_name(&String::from("header"), positional);
    let mut what: String = String::from("a valid value");
    crate::std_args::check_value::<String>(&mut errors, found, &String::from("header"), &shown, &what, &mut |mut _v| -> Option<String> {
        None
    }, &mut |__a0_: &str| crate::std_core_string::Str_from_str(__a0_));
    if crate::std_core_nonempty::NonEmpty_qualifies_::<Vec<crate::std_args::ArgError>>(&errors, &mut |__a0_: &Vec<crate::std_args::ArgError>| crate::std_core_list::size_platform_(__a0_)) {
        return (crate::std_core_result::Result::Err(errors, crate::trace::Trace::none())).returned_("returned\u{1f}main:68:31\u{1f}main/Fetch.from_found");
    };
    return (crate::std_core_result::Result::Ok(crate::Fetch { source: crate::std_args::eval({ let mut found = found.clone(); let mut s = s.clone(); move || -> crate::InputSource {
        let mut s: crate::std_args::Spec = crate::FromUrl_arg_spec();
        if crate::std_args::any_given(&found, &s) {
            return crate::InputSource::FromUrl(crate::std_args::built::<crate::FromUrl>(crate::FromUrl_from_found(&found)));
        };
        let mut s__3_: crate::std_args::Spec = crate::FromFile_arg_spec();
        if crate::std_args::any_given(&found, &s__3_) {
            return crate::InputSource::FromFile(crate::std_args::built::<crate::FromFile>(crate::FromFile_from_found(&found)));
        };
        let mut s__4_: crate::std_args::Spec = crate::FromStdin_arg_spec();
        if crate::std_args::any_given(&found, &s__4_) {
            return crate::InputSource::FromStdin(crate::std_args::built::<crate::FromStdin>(crate::FromStdin_from_found(&found)));
        };
        let mut v: Option<String> = crate::std_args::value_of(&found, &String::from("source"));
        if !(v.is_none()) {
        };
        panic!("salvo: `source` was checked as required at main:73:5")
    } }), header: crate::std_args::eval({ let mut found = found.clone(); move || -> Vec<String> {
        let mut all: Vec<String> = crate::std_args::read_all::<String>(&found, &String::from("header"), &mut |__a0_: &str| crate::std_core_string::Str_from_str(__a0_));
        {
            return all;
        };
        panic!("salvo: `header` was checked as required at main:75:5")
    } }) })).returned_("returned\u{1f}main:68:31\u{1f}main/Fetch.from_found");
}

#[derive(Clone, Debug, PartialEq)]
pub struct FromUrl {
    pub url: String,
    pub timeout: i32,
}
crate::lent::lent_by_clone!([] FromUrl);

impl crate::wire::__Wire_ for FromUrl {
    fn __name_() -> String {
        "FromUrl§main".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.url, out);
        crate::wire::__Wire_::__enc_(&self.timeout, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            url: crate::wire::__Wire_::__dec_(r)?,
            timeout: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn FromUrl_arg_spec() -> crate::std_args::Spec {
    let mut opts: Vec<crate::std_args::OptSpec> = vec![];
    let mut args: Vec<crate::std_args::ArgSpec> = vec![];
    let mut groups: Vec<crate::std_args::GroupSpec> = vec![];
    let mut commands: Vec<crate::std_args::CmdSpec> = vec![];
    let mut command_required: bool = false;
    let mut command_fields: i32 = 0i32;
    let mut required: bool = false;
    let mut many: bool = false;
    let mut switch: bool = false;
    let mut default_text: Option<String> = None;
    let mut choices: Vec<String> = vec![];
    let mut exclusive: bool = false;
    required = true;
    if exclusive {
        crate::std_args::add_one(&mut groups, &String::from("url"), required, Some(String::from("Where to fetch from.")));
    };
    let mut short: Option<char> = None;
    let mut opt: crate::std_args::OptSpec = crate::std_args::OptSpec { field: String::from("url"), short: short, takes_value: !(switch), repeats: many, required: (required && !(exclusive)), help: Some(String::from("Where to fetch from.")), default_text: default_text, choices: choices, group: None };
    if (!(exclusive) || !(crate::std_core_list::is_empty::<String>(&opt.choices))) {
        crate::std_core_list::add_platform_::<crate::std_args::OptSpec>(&mut opts, opt);
    };
    let mut required__1_: bool = false;
    let mut many__2_: bool = false;
    let mut switch__3_: bool = false;
    let mut default_text__4_: Option<String> = None;
    let mut choices__5_: Vec<String> = vec![];
    let mut exclusive__6_: bool = false;
    default_text__4_ = Some(format!("{}", 30i32));
    if exclusive__6_ {
        crate::std_args::add_one(&mut groups, &String::from("timeout"), required__1_, Some(String::from("Seconds to wait.")));
    };
    let mut short__7_: Option<char> = None;
    let mut default_text__8_ = default_text__4_.unwrap();
    let mut opt__9_: crate::std_args::OptSpec = crate::std_args::OptSpec { field: String::from("timeout"), short: short__7_, takes_value: !(switch__3_), repeats: many__2_, required: (required__1_ && !(exclusive__6_)), help: Some(String::from("Seconds to wait.")), default_text: Some(default_text__8_), choices: choices__5_, group: None };
    if (!(exclusive__6_) || !(crate::std_core_list::is_empty::<String>(&opt__9_.choices))) {
        crate::std_core_list::add_platform_::<crate::std_args::OptSpec>(&mut opts, opt__9_);
    };
    let mut name: String = crate::std_args::command_name(&String::from("FromUrl"));
    return crate::std_args::Spec { name: name, about: None, opts: opts, args: args, groups: groups, commands: commands, command_required: command_required, command_fields: command_fields };
}

pub fn FromUrl_from_found(found: &crate::std_args::Found) -> crate::std_core_result::Result<crate::FromUrl, Vec<crate::std_args::ArgError>> {
    let mut errors: Vec<crate::std_args::ArgError> = vec![];
    for mut e in found.errors.iter() {
        crate::std_core_list::add_platform_::<crate::std_args::ArgError>(&mut errors, (e).clone());
    }
    let mut positional: bool = false;
    let mut shown: String = crate::std_args::shown_name(&String::from("url"), positional);
    let mut what: String = String::from("a valid value");
    crate::std_args::check_value::<String>(&mut errors, found, &String::from("url"), &shown, &what, &mut |mut v| -> Option<String> {
        None
    }, &mut |__a0_: &str| crate::std_core_string::Str_from_str(__a0_));
    let mut positional__1_: bool = false;
    let mut shown__2_: String = crate::std_args::shown_name(&String::from("timeout"), positional__1_);
    let mut what__3_: String = String::from("a valid value");
    what__3_ = String::from("an integer");
    crate::std_args::check_value::<i32>(&mut errors, found, &String::from("timeout"), &shown__2_, &what__3_, &mut |mut v| -> Option<String> {
        None
    }, &mut |__a0_: &str| crate::std_core_string::Int_from_str(__a0_));
    if crate::std_core_nonempty::NonEmpty_qualifies_::<Vec<crate::std_args::ArgError>>(&errors, &mut |__a0_: &Vec<crate::std_args::ArgError>| crate::std_core_list::size_platform_(__a0_)) {
        return (crate::std_core_result::Result::Err(errors, crate::trace::Trace::none())).returned_("returned\u{1f}main:78:33\u{1f}main/FromUrl.from_found");
    };
    return (crate::std_core_result::Result::Ok(crate::FromUrl { url: crate::std_args::eval({ let mut found = found.clone(); move || -> String {
        return crate::std_args::read_value::<String, String>(&found, &String::from("url"), None, &mut |mut v| -> Option<String> {
            if true {
                Some(v.clone())
            } else {
                None
            }
        }, &mut |__a0_: &str| crate::std_core_string::Str_from_str(__a0_));
    } }), timeout: crate::std_args::eval({ let mut found = found.clone(); move || -> i32 {
        return crate::std_args::read_value::<i32, i32>(&found, &String::from("timeout"), Some(30i32), &mut |mut v| -> Option<i32> {
            if true {
                Some(v)
            } else {
                None
            }
        }, &mut |__a0_: &str| crate::std_core_string::Int_from_str(__a0_));
    } }) })).returned_("returned\u{1f}main:78:33\u{1f}main/FromUrl.from_found");
}

#[derive(Clone, Debug, PartialEq)]
pub struct FromFile {
    pub file: String,
}
crate::lent::lent_by_clone!([] FromFile);

impl crate::wire::__Wire_ for FromFile {
    fn __name_() -> String {
        "FromFile§main".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.file, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            file: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn FromFile_arg_spec() -> crate::std_args::Spec {
    let mut opts: Vec<crate::std_args::OptSpec> = vec![];
    let mut args: Vec<crate::std_args::ArgSpec> = vec![];
    let mut groups: Vec<crate::std_args::GroupSpec> = vec![];
    let mut commands: Vec<crate::std_args::CmdSpec> = vec![];
    let mut command_required: bool = false;
    let mut command_fields: i32 = 0i32;
    let mut required: bool = false;
    let mut many: bool = false;
    let mut switch: bool = false;
    let mut default_text: Option<String> = None;
    let mut choices: Vec<String> = vec![];
    let mut exclusive: bool = false;
    required = true;
    if exclusive {
        crate::std_args::add_one(&mut groups, &String::from("file"), required, Some(String::from("A file to read instead.")));
    };
    let mut short: Option<char> = None;
    let mut opt: crate::std_args::OptSpec = crate::std_args::OptSpec { field: String::from("file"), short: short, takes_value: !(switch), repeats: many, required: (required && !(exclusive)), help: Some(String::from("A file to read instead.")), default_text: default_text, choices: choices, group: None };
    if (!(exclusive) || !(crate::std_core_list::is_empty::<String>(&opt.choices))) {
        crate::std_core_list::add_platform_::<crate::std_args::OptSpec>(&mut opts, opt);
    };
    let mut name: String = crate::std_args::command_name(&String::from("FromFile"));
    return crate::std_args::Spec { name: name, about: None, opts: opts, args: args, groups: groups, commands: commands, command_required: command_required, command_fields: command_fields };
}

pub fn FromFile_from_found(found: &crate::std_args::Found) -> crate::std_core_result::Result<crate::FromFile, Vec<crate::std_args::ArgError>> {
    let mut errors: Vec<crate::std_args::ArgError> = vec![];
    for mut e in found.errors.iter() {
        crate::std_core_list::add_platform_::<crate::std_args::ArgError>(&mut errors, (e).clone());
    }
    let mut positional: bool = false;
    let mut shown: String = crate::std_args::shown_name(&String::from("file"), positional);
    let mut what: String = String::from("a valid value");
    crate::std_args::check_value::<String>(&mut errors, found, &String::from("file"), &shown, &what, &mut |mut v| -> Option<String> {
        None
    }, &mut |__a0_: &str| crate::std_core_string::Str_from_str(__a0_));
    if crate::std_core_nonempty::NonEmpty_qualifies_::<Vec<crate::std_args::ArgError>>(&errors, &mut |__a0_: &Vec<crate::std_args::ArgError>| crate::std_core_list::size_platform_(__a0_)) {
        return (crate::std_core_result::Result::Err(errors, crate::trace::Trace::none())).returned_("returned\u{1f}main:85:34\u{1f}main/FromFile.from_found");
    };
    return (crate::std_core_result::Result::Ok(crate::FromFile { file: crate::std_args::eval({ let mut found = found.clone(); move || -> String {
        return crate::std_args::read_value::<String, String>(&found, &String::from("file"), None, &mut |mut v| -> Option<String> {
            if true {
                Some(v.clone())
            } else {
                None
            }
        }, &mut |__a0_: &str| crate::std_core_string::Str_from_str(__a0_));
    } }) })).returned_("returned\u{1f}main:85:34\u{1f}main/FromFile.from_found");
}

#[derive(Clone, Debug, PartialEq)]
pub struct FromStdin {
}
crate::lent::lent_by_clone!([] FromStdin);

impl crate::wire::__Wire_ for FromStdin {
    fn __name_() -> String {
        "FromStdin§main".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
        })
    }
}

pub fn FromStdin_arg_spec() -> crate::std_args::Spec {
    let mut opts: Vec<crate::std_args::OptSpec> = vec![];
    let mut args: Vec<crate::std_args::ArgSpec> = vec![];
    let mut groups: Vec<crate::std_args::GroupSpec> = vec![];
    let mut commands: Vec<crate::std_args::CmdSpec> = vec![];
    let mut command_required: bool = false;
    let mut command_fields: i32 = 0i32;
    let mut name: String = crate::std_args::command_name(&String::from("FromStdin"));
    return crate::std_args::Spec { name: name, about: Some(String::from("Read standard input.")), opts: opts, args: args, groups: groups, commands: commands, command_required: command_required, command_fields: command_fields };
}

pub fn FromStdin_from_found(found: &crate::std_args::Found) -> crate::std_core_result::Result<crate::FromStdin, Vec<crate::std_args::ArgError>> {
    let mut errors: Vec<crate::std_args::ArgError> = vec![];
    for mut e in found.errors.iter() {
        crate::std_core_list::add_platform_::<crate::std_args::ArgError>(&mut errors, (e).clone());
    }
    if crate::std_core_nonempty::NonEmpty_qualifies_::<Vec<crate::std_args::ArgError>>(&errors, &mut |__a0_: &Vec<crate::std_args::ArgError>| crate::std_core_list::size_platform_(__a0_)) {
        return (crate::std_core_result::Result::Err(errors, crate::trace::Trace::none())).returned_("returned\u{1f}main:91:35\u{1f}main/FromStdin.from_found");
    };
    return (crate::std_core_result::Result::Ok(crate::FromStdin {})).returned_("returned\u{1f}main:91:35\u{1f}main/FromStdin.from_found");
}

pub fn describe(t: &crate::Tool) -> String {
    let mut c = &t.command;
    return if matches!(c, Some(crate::ServeOrFetch::Serve(_))) {
        let mut c_serve = match &c { Some(crate::ServeOrFetch::Serve(__v_)) => __v_, _ => unreachable!() };
        let mut tls: Option<&crate::Tls> = (&c_serve.tls).as_ref();
        let mut secure: String = if tls.is_some() {
            let mut tls_some = tls.unwrap();
            format!("tls {}", tls_some.cert)
        } else {
            String::from("plain")
        };
        return format!("serve {} on {}:{} as {}, {}, {} worker(s)", crate::std_core_string::join_platform_(&c_serve.files, &String::from(",")), c_serve.net.host, c_serve.port, c_serve.output, secure, if c_serve.net.workers.is_some() {
            let mut __kept1_ = c_serve.net.workers.unwrap();
            __kept1_
        } else {
            1i32
        });
    } else if matches!(c, Some(crate::ServeOrFetch::Fetch(_))) {
        let mut c_fetch = match &c { Some(crate::ServeOrFetch::Fetch(__v_)) => __v_, _ => unreachable!() };
        let mut s = &c_fetch.source;
        let mut from: String = if matches!(s, crate::InputSource::FromUrl(_)) {
            let mut s_fromurl = match &s { crate::InputSource::FromUrl(__v_) => __v_, _ => unreachable!() };
            format!("{} (timeout {}s)", s_fromurl.url, s_fromurl.timeout)
        } else if matches!(s, crate::InputSource::FromFile(_)) {
            let mut s_fromfile = match &s { crate::InputSource::FromFile(__v_) => __v_, _ => unreachable!() };
            format!("file {}", s_fromfile.file)
        } else if matches!(s, crate::InputSource::FromStdin(_)) {
            let mut s__1_ = match &s { crate::InputSource::FromStdin(__v_) => __v_, _ => unreachable!() };
            String::from("standard input")
        } else {
            panic!("salvo: unhandled union arm at main:108:24");
        };
        return format!("fetch {} with {} header(s)", from, crate::std_core_list::size_platform_::<String>(&c_fetch.header));
    } else if c.is_none() {
        return String::from("nothing to do");
    } else {
        panic!("salvo: unhandled union arm at main:96:5");
    };
}

pub fn show(console_: &crate::std_core_console::Console, line: &Vec<String>) {
    crate::std_core_console::Str_println(console_, &format!("$ tool {}", crate::std_core_string::join_platform_(line, &String::from(" "))));
    let mut r: crate::std_core_result::Result<crate::Tool, Vec<crate::std_args::ArgError>> = crate::std_args::parse_args::<crate::Tool>(line, &mut || crate::Tool_arg_spec(), &mut |__a0_: &crate::std_args::Found| crate::Tool_from_found(__a0_));
    if matches!(r, crate::std_core_result::Result::Ok(_)) {
        let mut r_ok = match &r { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        let mut loud: String = if r_ok.verbose {
            String::from(" (verbose)")
        } else {
            String::from("")
        };
        crate::std_core_console::Str_println(console_, &format!("  {}{}", crate::describe(r_ok), loud));
    } else if matches!(r, crate::std_core_result::Result::Err(_, ..)) {
        let mut r_err = match &r { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        for mut e in r_err.iter() {
            let mut one: crate::std_args::ArgError = (e).clone();
            if matches!(one, crate::std_args::ArgError::HelpRequested(_)) {
                let mut one_helprequested = match &one { crate::std_args::ArgError::HelpRequested(__v_) => __v_, _ => unreachable!() };
                console_.print(&one_helprequested.text);
            } else {
                crate::std_core_console::Str_println(console_, &format!("  error: {}", crate::std_args::message(&one)));
            };
        }
    } else {
        panic!("salvo: unhandled union arm at main:132:5");
    };
}

pub fn main() {
    let mut __use__1_: crate::std_core_console::__Platform_StdConsole_ = crate::std_core_console::__Platform_StdConsole_::new();
    let __handle__2_ = crate::std_core_console::Console::shared(__use__1_);
    let mut __use__3_: crate::std_args::__Platform_HostArgs_ = crate::std_args::__Platform_HostArgs_::new();
    let __handle__4_ = crate::std_args::Args::shared(__use__3_);
    let mut __use__5_: crate::std_process::__Platform_HostProcess_ = crate::std_process::__Platform_HostProcess_::new();
    let __handle__6_ = crate::std_process::Process::shared(__use__5_);
    crate::show(&__handle__2_, &crate::std_core_list::List_new::<String>(String::from("serve"), crate::lent::SalvoArray(vec![String::from("-p"), String::from("80"), String::from("index.html"), String::from("app.js")])));
    crate::show(&__handle__2_, &crate::std_core_list::List_new::<String>(String::from("-v"), crate::lent::SalvoArray(vec![String::from("serve"), String::from("--host=0.0.0.0"), String::from("--workers"), String::from("4"), String::from("--cert"), String::from("c.pem"), String::from("--key"), String::from("k.pem"), String::from("--output"), String::from("json"), String::from("site")])));
    crate::show(&__handle__2_, &crate::std_core_list::List_new::<String>(String::from("fetch"), crate::lent::SalvoArray(vec![String::from("--url"), String::from("https://example.com"), String::from("--header"), String::from("Accept: text/html"), String::from("--header"), String::from("X-Id: 7")])));
    crate::show(&__handle__2_, &crate::std_core_list::List_new::<String>(String::from("fetch"), crate::lent::SalvoArray(vec![String::from("--from-stdin")])));
    crate::show(&__handle__2_, &crate::std_core_list::List_new::<String>(String::from("serve"), crate::lent::SalvoArray(vec![String::from("-p"), String::from("0"), String::from("--output"), String::from("xml"), String::from("--cert"), String::from("c.pem")])));
    crate::show(&__handle__2_, &crate::std_core_list::List_new::<String>(String::from("fetch"), crate::lent::SalvoArray(vec![String::from("--url"), String::from("u"), String::from("--file"), String::from("f")])));
    crate::show(&__handle__2_, &crate::std_core_list::List_new::<String>(String::from("deploy"), crate::lent::SalvoArray(vec![])));
    crate::show(&__handle__2_, &crate::std_core_list::List_new::<String>(String::from("--help"), crate::lent::SalvoArray(vec![])));
    crate::show(&__handle__2_, &crate::std_core_list::List_new::<String>(String::from("serve"), crate::lent::SalvoArray(vec![String::from("--help")])));
    let mut tool: crate::Tool = crate::std_args::args_or_exit::<crate::Tool>(&__handle__2_, &__handle__6_, &__handle__4_.args(), &mut || crate::Tool_arg_spec(), &mut |__a0_: &crate::std_args::Found| crate::Tool_from_found(__a0_));
    crate::std_core_console::Str_println(&__handle__2_, &format!("argv: {}", crate::describe(&tool)));
}

#[derive(Clone, Debug, PartialEq)]
pub enum ServeOrFetch {
    Serve(crate::Serve),
    Fetch(crate::Fetch),
}
crate::lent::lent_by_clone!([] ServeOrFetch);

impl crate::wire::__Wire_ for ServeOrFetch {
    fn __arm_(&self) -> Option<String> {
        Some(match self {
            ServeOrFetch::Serve(_) => "Serve",
            ServeOrFetch::Fetch(_) => "Fetch",
        }.to_string())
    }
    fn __name_() -> String {
        "ServeOrFetch§main".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            ServeOrFetch::Serve(v) => {
                crate::wire::__enc_name_("Serve", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            ServeOrFetch::Fetch(v) => {
                crate::wire::__enc_name_("Fetch", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "Serve" => Some(ServeOrFetch::Serve(crate::wire::__Wire_::__dec_(r)?)),
            "Fetch" => Some(ServeOrFetch::Fetch(crate::wire::__Wire_::__dec_(r)?)),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputSource {
    FromUrl(crate::FromUrl),
    FromFile(crate::FromFile),
    FromStdin(crate::FromStdin),
}
crate::lent::lent_by_clone!([] InputSource);

impl crate::wire::__Wire_ for InputSource {
    fn __arm_(&self) -> Option<String> {
        Some(match self {
            InputSource::FromUrl(_) => "FromUrl",
            InputSource::FromFile(_) => "FromFile",
            InputSource::FromStdin(_) => "FromStdin",
        }.to_string())
    }
    fn __name_() -> String {
        "InputSource§main".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            InputSource::FromUrl(v) => {
                crate::wire::__enc_name_("FromUrl", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            InputSource::FromFile(v) => {
                crate::wire::__enc_name_("FromFile", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            InputSource::FromStdin(v) => {
                crate::wire::__enc_name_("FromStdin", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "FromUrl" => Some(InputSource::FromUrl(crate::wire::__Wire_::__dec_(r)?)),
            "FromFile" => Some(InputSource::FromFile(crate::wire::__Wire_::__dec_(r)?)),
            "FromStdin" => Some(InputSource::FromStdin(crate::wire::__Wire_::__dec_(r)?)),
            _ => None,
        }
    }
}
