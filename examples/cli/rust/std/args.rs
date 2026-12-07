use crate::std_core_console::Console;
use crate::std_args_lex::EndToken;
use crate::std_core_result::Err;
use crate::std_core_list::List;
use crate::std_core_list::List__T_TArray_;
use crate::std_args_lex::LongToken;
use crate::std_core_string::Mut_Str;
use crate::std_core_result::Ok;
use crate::std_process::Process;
use crate::std_args_lex::ShortToken;
use crate::std_args_lex::WordToken;
use crate::std_core_list::add_platform_;
use crate::std_core_string::append_platform_;
use crate::std_core_string::char_at_platform_;
use crate::std_core_list::contains;
use crate::std_core_list::get_platform_;
use crate::std_core_string::join_platform_;
use crate::std_args_lex::lex;
use crate::std_core_string::repeat;
use crate::std_core_string::replace_platform_;
use crate::std_core_string::split_last;
use crate::std_core_string::split_once;
use crate::std_core_string::starts_with_platform_;
use crate::std_core_string::substr_platform_;
use crate::std_core_string::to_lower_platform_;
use crate::std_core_string::to_upper_platform_;
use crate::std_core_string::trim_platform_;
use crate::std_core_string::trim_prefix_platform_;
use crate::std_core_string::trim_suffix_platform_;


pub trait __Stateless_Args_: Send + Sync {
    fn args(&self) -> Vec<String>;
}

pub trait __Stateful_Args_: Send {
    fn args(&mut self) -> Vec<String>;
}

pub struct Args {
    inner: __Inner_Args_,
}

pub enum __Inner_Args_ {
    Shared(std::sync::Arc<dyn __Stateless_Args_>),
    Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_Args_>>),
}

impl Clone for Args {
    fn clone(&self) -> Self {
        Self { inner: match &self.inner {
            __Inner_Args_::Shared(h) => __Inner_Args_::Shared(h.clone()),
            __Inner_Args_::Locked(h) => __Inner_Args_::Locked(h.clone()),
        } }
    }
}

impl Args {
    pub fn shared<__H_: __Stateless_Args_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Args_::Shared(std::sync::Arc::new(inner)) }
    }
    pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_Args_>) -> Self {
        Self { inner: __Inner_Args_::Shared(inner) }
    }
    pub fn locked<__H_: __Stateful_Args_ + 'static>(inner: __H_) -> Self {
        Self { inner: __Inner_Args_::Locked(std::sync::Arc::new(std::sync::Mutex::new(inner))) }
    }
    pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_Args_>>) -> Self {
        Self { inner: __Inner_Args_::Locked(inner) }
    }
    pub fn args(&self) -> Vec<String> {
        match &self.inner {
            __Inner_Args_::Shared(h) => h.args(),
            __Inner_Args_::Locked(h) => h.lock().unwrap().args(),
        }
    }
}
crate::lent::lent_by_clone!([] Args);

/// The adapter a `use` of a platform handler of `Args` constructs [platform-abi].
pub struct __Platform_Args_<T>(pub T);
crate::lent::lent_by_ref!([T] __Platform_Args_<T>);

/// What a `threadsafe platform handler` of `Args` implements [platform-abi].
pub trait ArgsPlatformSync: Send + Sync {
    fn args(&self) -> Vec<String>;
}

impl<T: ArgsPlatformSync> __Stateless_Args_ for __Platform_Args_<T> {
    fn args(&self) -> Vec<String> {
        self.0.args()
    }
}

pub type __Platform_HostArgs_ = crate::std_args::__Platform_Args_<crate::platform_std_args::HostArgs>;

impl __Platform_HostArgs_ {
    pub fn new() -> Self {
        crate::std_args::__Platform_Args_(crate::platform_std_args::HostArgs::new())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct UnknownOption {
    pub option: String,
}
crate::lent::lent_by_clone!([] UnknownOption);

impl crate::wire::__Wire_ for UnknownOption {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.option, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            option: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MissingValue {
    pub option: String,
}
crate::lent::lent_by_clone!([] MissingValue);

impl crate::wire::__Wire_ for MissingValue {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.option, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            option: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Missing {
    pub what: String,
}
crate::lent::lent_by_clone!([] Missing);

impl crate::wire::__Wire_ for Missing {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.what, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            what: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Invalid {
    pub what: String,
    pub value: String,
    pub reason: String,
}
crate::lent::lent_by_clone!([] Invalid);

impl crate::wire::__Wire_ for Invalid {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.what, out);
        crate::wire::__Wire_::__enc_(&self.value, out);
        crate::wire::__Wire_::__enc_(&self.reason, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            what: crate::wire::__Wire_::__dec_(r)?,
            value: crate::wire::__Wire_::__dec_(r)?,
            reason: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Unexpected {
    pub value: String,
}
crate::lent::lent_by_clone!([] Unexpected);

impl crate::wire::__Wire_ for Unexpected {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.value, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            value: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Repeated {
    pub option: String,
}
crate::lent::lent_by_clone!([] Repeated);

impl crate::wire::__Wire_ for Repeated {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.option, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            option: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Requires {
    pub option: String,
    pub needs: String,
}
crate::lent::lent_by_clone!([] Requires);

impl crate::wire::__Wire_ for Requires {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.option, out);
        crate::wire::__Wire_::__enc_(&self.needs, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            option: crate::wire::__Wire_::__dec_(r)?,
            needs: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Conflict {
    pub option: String,
    pub other: String,
}
crate::lent::lent_by_clone!([] Conflict);

impl crate::wire::__Wire_ for Conflict {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.option, out);
        crate::wire::__Wire_::__enc_(&self.other, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            option: crate::wire::__Wire_::__dec_(r)?,
            other: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MissingOne {
    pub options: Vec<String>,
}
crate::lent::lent_by_clone!([] MissingOne);

impl crate::wire::__Wire_ for MissingOne {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.options, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            options: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct UnknownCommand {
    pub name: String,
}
crate::lent::lent_by_clone!([] UnknownCommand);

impl crate::wire::__Wire_ for UnknownCommand {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.name, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            name: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct HelpRequested {
    pub text: String,
}
crate::lent::lent_by_clone!([] HelpRequested);

impl crate::wire::__Wire_ for HelpRequested {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.text, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            text: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn message(mut e: crate::unions::Union11<&crate::std_args::UnknownOption, &crate::std_args::MissingValue, &crate::std_args::Missing, &crate::std_args::Invalid, &crate::std_args::Unexpected, &crate::std_args::Repeated, &crate::std_args::Requires, &crate::std_args::Conflict, &crate::std_args::MissingOne, &crate::std_args::UnknownCommand, &crate::std_args::HelpRequested>) -> String {
    return if matches!(e, crate::unions::Union11::U1(_)) {
        let mut e__1_ = match e { crate::unions::Union11::U1(__v_) => __v_, _ => unreachable!() };
        return format!("unknown option '{}'", e__1_.option);
    } else if matches!(e, crate::unions::Union11::U2(_)) {
        let mut e__2_ = match e { crate::unions::Union11::U2(__v_) => __v_, _ => unreachable!() };
        return format!("option '{}' needs a value", e__2_.option);
    } else if matches!(e, crate::unions::Union11::U3(_)) {
        let mut e__3_ = match e { crate::unions::Union11::U3(__v_) => __v_, _ => unreachable!() };
        return format!("'{}' is required", e__3_.what);
    } else if matches!(e, crate::unions::Union11::U4(_)) {
        let mut e__4_ = match e { crate::unions::Union11::U4(__v_) => __v_, _ => unreachable!() };
        return format!("invalid value '{}' for '{}': {}", e__4_.value, e__4_.what, e__4_.reason);
    } else if matches!(e, crate::unions::Union11::U5(_)) {
        let mut e__5_ = match e { crate::unions::Union11::U5(__v_) => __v_, _ => unreachable!() };
        return format!("unexpected argument '{}'", e__5_.value);
    } else if matches!(e, crate::unions::Union11::U6(_)) {
        let mut e__6_ = match e { crate::unions::Union11::U6(__v_) => __v_, _ => unreachable!() };
        return format!("option '{}' was given more than once", e__6_.option);
    } else if matches!(e, crate::unions::Union11::U7(_)) {
        let mut e__7_ = match e { crate::unions::Union11::U7(__v_) => __v_, _ => unreachable!() };
        return format!("'{}' requires '{}'", e__7_.option, e__7_.needs);
    } else if matches!(e, crate::unions::Union11::U8(_)) {
        let mut e__8_ = match e { crate::unions::Union11::U8(__v_) => __v_, _ => unreachable!() };
        return format!("'{}' cannot be used with '{}'", e__8_.option, e__8_.other);
    } else if matches!(e, crate::unions::Union11::U9(_)) {
        let mut e__9_ = match e { crate::unions::Union11::U9(__v_) => __v_, _ => unreachable!() };
        return format!("one of '{}' is required", crate::std_core_string::join_platform_(&e__9_.options, &String::from("', '")));
    } else if matches!(e, crate::unions::Union11::U10(_)) {
        let mut e__10_ = match e { crate::unions::Union11::U10(__v_) => __v_, _ => unreachable!() };
        return format!("unrecognized command '{}'", e__10_.name);
    } else if matches!(e, crate::unions::Union11::U11(_)) {
        let mut e__11_ = match e { crate::unions::Union11::U11(__v_) => __v_, _ => unreachable!() };
        return String::from("help was requested");
    } else {
        panic!("salvo: unhandled union arm at std.args:399:5");
    };
}

#[derive(Clone, Debug, PartialEq)]
pub struct OptSpec {
    pub field: String,
    pub short: Option<char>,
    pub takes_value: bool,
    pub repeats: bool,
    pub required: bool,
    pub help: Option<String>,
    pub default_text: Option<String>,
    pub choices: Vec<String>,
    pub group: Option<String>,
}
crate::lent::lent_by_clone!([] OptSpec);

impl crate::wire::__Wire_ for OptSpec {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.field, out);
        crate::wire::__Wire_::__enc_(&self.short, out);
        crate::wire::__Wire_::__enc_(&self.takes_value, out);
        crate::wire::__Wire_::__enc_(&self.repeats, out);
        crate::wire::__Wire_::__enc_(&self.required, out);
        crate::wire::__Wire_::__enc_(&self.help, out);
        crate::wire::__Wire_::__enc_(&self.default_text, out);
        crate::wire::__Wire_::__enc_(&self.choices, out);
        crate::wire::__Wire_::__enc_(&self.group, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            field: crate::wire::__Wire_::__dec_(r)?,
            short: crate::wire::__Wire_::__dec_(r)?,
            takes_value: crate::wire::__Wire_::__dec_(r)?,
            repeats: crate::wire::__Wire_::__dec_(r)?,
            required: crate::wire::__Wire_::__dec_(r)?,
            help: crate::wire::__Wire_::__dec_(r)?,
            default_text: crate::wire::__Wire_::__dec_(r)?,
            choices: crate::wire::__Wire_::__dec_(r)?,
            group: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GroupSpec {
    pub key: String,
    pub kind: String,
    pub required: bool,
    pub heading: Option<String>,
}
crate::lent::lent_by_clone!([] GroupSpec);

impl crate::wire::__Wire_ for GroupSpec {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.key, out);
        crate::wire::__Wire_::__enc_(&self.kind, out);
        crate::wire::__Wire_::__enc_(&self.required, out);
        crate::wire::__Wire_::__enc_(&self.heading, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            key: crate::wire::__Wire_::__dec_(r)?,
            kind: crate::wire::__Wire_::__dec_(r)?,
            required: crate::wire::__Wire_::__dec_(r)?,
            heading: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ArgSpec {
    pub field: String,
    pub help: Option<String>,
    pub required: bool,
    pub many: bool,
}
crate::lent::lent_by_clone!([] ArgSpec);

impl crate::wire::__Wire_ for ArgSpec {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.field, out);
        crate::wire::__Wire_::__enc_(&self.help, out);
        crate::wire::__Wire_::__enc_(&self.required, out);
        crate::wire::__Wire_::__enc_(&self.many, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            field: crate::wire::__Wire_::__dec_(r)?,
            help: crate::wire::__Wire_::__dec_(r)?,
            required: crate::wire::__Wire_::__dec_(r)?,
            many: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Spec {
    pub name: String,
    pub about: Option<String>,
    pub opts: Vec<crate::std_args::OptSpec>,
    pub args: Vec<crate::std_args::ArgSpec>,
    pub groups: Vec<crate::std_args::GroupSpec>,
    pub commands: Vec<crate::std_args::CmdSpec>,
    pub command_required: bool,
    pub command_fields: i32,
}
crate::lent::lent_by_clone!([] Spec);

impl crate::wire::__Wire_ for Spec {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.name, out);
        crate::wire::__Wire_::__enc_(&self.about, out);
        crate::wire::__Wire_::__enc_(&self.opts, out);
        crate::wire::__Wire_::__enc_(&self.args, out);
        crate::wire::__Wire_::__enc_(&self.groups, out);
        crate::wire::__Wire_::__enc_(&self.commands, out);
        crate::wire::__Wire_::__enc_(&self.command_required, out);
        crate::wire::__Wire_::__enc_(&self.command_fields, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            name: crate::wire::__Wire_::__dec_(r)?,
            about: crate::wire::__Wire_::__dec_(r)?,
            opts: crate::wire::__Wire_::__dec_(r)?,
            args: crate::wire::__Wire_::__dec_(r)?,
            groups: crate::wire::__Wire_::__dec_(r)?,
            commands: crate::wire::__Wire_::__dec_(r)?,
            command_required: crate::wire::__Wire_::__dec_(r)?,
            command_fields: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CmdSpec {
    pub name: String,
    pub about: Option<String>,
}
crate::lent::lent_by_clone!([] CmdSpec);

impl crate::wire::__Wire_ for CmdSpec {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.name, out);
        crate::wire::__Wire_::__enc_(&self.about, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            name: crate::wire::__Wire_::__dec_(r)?,
            about: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn merge_group(opts: &mut Vec<crate::std_args::OptSpec>, groups: &mut Vec<crate::std_args::GroupSpec>, child: &crate::std_args::Spec, key: &str, kind: &str, mut heading: Option<String>) {
    if !(crate::std_core_list::is_empty::<crate::std_args::ArgSpec>(&child.args)) {
        panic!("salvo: {} at std.args:569:9", format!("`{}` is a group of options, and `{}` takes positionals", key, child.name));
    };
    crate::std_core_list::add_platform_::<crate::std_args::GroupSpec>(&mut *groups, crate::std_args::GroupSpec { key: (key).to_string(), kind: (kind).to_string(), required: false, heading: if heading.is_some() {
        let mut heading__1_ = heading.as_ref().unwrap();
        Some(heading__1_.to_string())
    } else {
        (child.about).clone()
    } });
    for mut g in child.groups.iter() {
        crate::std_core_list::add_platform_::<crate::std_args::GroupSpec>(&mut *groups, crate::std_args::GroupSpec { key: format!("{}/{}", key, g.key), kind: (g.kind).to_string(), required: g.required, heading: (g.heading).clone() });
    }
    for mut o in child.opts.iter() {
        let mut group: String = if o.group.is_none() {
            (key).to_string()
        } else {
            let mut __narrowed__2_ = o.group.as_ref().unwrap();
            format!("{}/{}", key, __narrowed__2_)
        };
        crate::std_core_list::add_platform_::<crate::std_args::OptSpec>(&mut *opts, crate::std_args::OptSpec { field: (o.field).to_string(), short: o.short.clone(), takes_value: o.takes_value, repeats: o.repeats, required: o.required, help: (o.help).clone(), default_text: (o.default_text).clone(), choices: (o.choices).clone(), group: Some(group) });
    }
    if ((&kind[..] == &String::from("arm")[..]) && crate::std_core_list::is_empty::<crate::std_args::OptSpec>(&child.opts)) {
        crate::std_core_list::add_platform_::<crate::std_args::OptSpec>(&mut *opts, crate::std_args::OptSpec { field: crate::std_core_string::replace_platform_(&crate::std_args::command_name(&child.name), &String::from("-"), &String::from("_")), short: None, takes_value: false, repeats: false, required: false, help: (child.about).clone(), default_text: None, choices: crate::std_core_list::List::<String>(), group: Some((key).to_string()) });
    };
}

pub fn add_one(groups: &mut Vec<crate::std_args::GroupSpec>, key: &str, mut required: bool, mut heading: Option<String>) {
    crate::std_core_list::add_platform_::<crate::std_args::GroupSpec>(&mut *groups, crate::std_args::GroupSpec { key: (key).to_string(), kind: String::from("one"), required: required, heading: heading });
}

pub fn any_given(found: &crate::std_args::Found, spec: &crate::std_args::Spec) -> bool {
    if crate::std_core_list::is_empty::<crate::std_args::OptSpec>(&spec.opts) {
        return crate::std_args::given(found, &crate::std_core_string::replace_platform_(&crate::std_args::command_name(&spec.name), &String::from("-"), &String::from("_")));
    };
    for mut o in spec.opts.iter() {
        if crate::std_args::given(found, &o.field) {
            return true;
        };
    }
    return false;
}

pub fn long_name(field: &str) -> String {
    return format!("--{}", crate::std_core_string::replace_platform_(field, &String::from("_"), &String::from("-")));
}

pub fn arg_name(field: &str) -> String {
    return format!("<{}>", crate::std_core_string::replace_platform_(field, &String::from("_"), &String::from("-")));
}

pub fn command_name(type_name: &str) -> String {
    let mut last: String = type_name.to_string();
    let mut cut: Option<(String, String)> = crate::std_core_string::split_last(type_name, &String::from("."));
    if !(cut.is_none()) {
        let mut cut__1_ = cut.as_ref().unwrap();
        let mut __destructured__2_: (String, String) = cut__1_.clone();
        let mut __unused__3_: String = __destructured__2_.0;
        let mut tail: String = __destructured__2_.1;
        last = tail.clone();
    };
    let mut out: String = crate::std_core_string::Mut_Str(crate::lent::SalvoArray(vec![String::from("")]));
    let mut first: bool = true;
    for mut c in last.chars() {
        let mut lower: String = crate::std_core_string::to_lower_platform_(&format!("{}", c));
        if (!(first) && !((&lower[..] == &format!("{}", c)[..]))) {
            crate::std_core_string::append_platform_(&mut out, &String::from("-"));
        };
        crate::std_core_string::append_platform_(&mut out, &lower);
        first = false;
    }
    return out;
}

#[derive(Clone, Debug, PartialEq)]
pub struct Hit {
    pub field: String,
    pub value: String,
}
crate::lent::lent_by_clone!([] Hit);

impl crate::wire::__Wire_ for Hit {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.field, out);
        crate::wire::__Wire_::__enc_(&self.value, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            field: crate::wire::__Wire_::__dec_(r)?,
            value: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub hits: Vec<crate::std_args::Hit>,
    pub errors: Vec<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>,
    pub help: bool,
    pub command: Option<String>,
    pub rest: Vec<String>,
    pub path: String,
}
crate::lent::lent_by_clone!([] Found);

impl crate::wire::__Wire_ for Found {
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.hits, out);
        crate::wire::__Wire_::__enc_(&self.errors, out);
        crate::wire::__Wire_::__enc_(&self.help, out);
        crate::wire::__Wire_::__enc_(&self.command, out);
        crate::wire::__Wire_::__enc_(&self.rest, out);
        crate::wire::__Wire_::__enc_(&self.path, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            hits: crate::wire::__Wire_::__dec_(r)?,
            errors: crate::wire::__Wire_::__dec_(r)?,
            help: crate::wire::__Wire_::__dec_(r)?,
            command: crate::wire::__Wire_::__dec_(r)?,
            rest: crate::wire::__Wire_::__dec_(r)?,
            path: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn scan(spec: &crate::std_args::Spec, args: &Vec<String>) -> crate::std_args::Found {
    let mut tokens: Vec<crate::unions::Union4<crate::std_args_lex::LongToken, crate::std_args_lex::ShortToken, crate::std_args_lex::WordToken, crate::std_args_lex::EndToken>> = crate::std_args_lex::lex(args);
    let mut hits: Vec<crate::std_args::Hit> = vec![];
    let mut errors: Vec<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>> = vec![];
    let mut words: Vec<String> = vec![];
    let mut help: bool = false;
    let mut command: Option<String> = None;
    let mut failed_command: bool = false;
    let mut rest: Vec<String> = vec![];
    let mut n: i32 = crate::std_core_list::size_platform_::<crate::unions::Union4<crate::std_args_lex::LongToken, crate::std_args_lex::ShortToken, crate::std_args_lex::WordToken, crate::std_args_lex::EndToken>>(&tokens);
    let mut i: i32 = 0i32;
    loop {
        if !((i < n)) {
            break;
        };
        let mut t: crate::unions::Union4<crate::std_args_lex::LongToken, crate::std_args_lex::ShortToken, crate::std_args_lex::WordToken, crate::std_args_lex::EndToken> = {
            let mut __pick1_: Option<&crate::unions::Union4<crate::std_args_lex::LongToken, crate::std_args_lex::ShortToken, crate::std_args_lex::WordToken, crate::std_args_lex::EndToken>> = { match crate::std_core_list::get_platform_::<_, crate::seq::Owned>(&tokens, i) { Some(__l1__) => Some(&tokens[__l1__]), None => None } };
            if __pick1_.is_some() {
                let mut __pick1__1_ = __pick1_.unwrap();
                (__pick1__1_).clone()
            } else {
                panic!("salvo: unreachable at std.args:721:40")
            }
        };
        i = i32::wrapping_add(i, 1i32);
        if matches!(t, crate::unions::Union4::U4(_)) {
            let mut t__2_ = match &t { crate::unions::Union4::U4(__v_) => __v_, _ => unreachable!() };
        } else if matches!(t, crate::unions::Union4::U3(_)) {
            let mut t__3_ = match &t { crate::unions::Union4::U3(__v_) => __v_, _ => unreachable!() };
            if ((!(crate::std_core_list::is_empty::<crate::std_args::CmdSpec>(&spec.commands)) && command.is_none()) && !(failed_command)) {
                if crate::std_args::has_command(spec, &t__3_.value) {
                    command = Some((t__3_.value).to_string());
                    loop {
                        if !((i < n)) {
                            break;
                        };
                        crate::std_core_list::add_platform_::<String>(&mut rest, {
                            let mut __pick2_: Option<&str> = { match crate::std_core_list::get_platform_::<_, crate::seq::Owned>(args, i) { Some(__l2__) => Some(&args[__l2__]), None => None } };
                            if __pick2_.is_some() {
                                let mut __pick2__4_ = __pick2_.unwrap();
                                (__pick2__4_).to_string()
                            } else {
                                panic!("salvo: unreachable at std.args:732:60")
                            }
                        });
                        i = i32::wrapping_add(i, 1i32);
                    }
                } else {
                    crate::std_core_list::add_platform_::<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>(&mut errors, crate::unions::Union11::U10(crate::std_args::UnknownCommand { name: (t__3_.value).to_string() }));
                    failed_command = true;
                    i = n;
                };
            } else {
                crate::std_core_list::add_platform_::<String>(&mut words, t__3_.value.clone());
            };
        } else if matches!(t, crate::unions::Union4::U1(_)) {
            let mut t__5_ = match t { crate::unions::Union4::U1(__v_) => __v_, _ => unreachable!() };
            if (&t__5_.name[..] == &String::from("help")[..]) {
                help = true;
            } else {
                let mut o: Option<crate::std_args::OptSpec> = crate::std_args::long_opt(spec, &t__5_.name);
                if o.is_none() {
                    crate::std_core_list::add_platform_::<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>(&mut errors, crate::unions::Union11::U1(crate::std_args::UnknownOption { option: format!("--{}", t__5_.name) }));
                } else {
                    let mut o__6_ = o.as_ref().unwrap();
                    let mut flag: String = crate::std_args::long_name(&o__6_.field);
                    let mut attached: Option<String> = t__5_.value;
                    if (!(o__6_.takes_value) && attached.is_none()) {
                        crate::std_core_list::add_platform_::<crate::std_args::Hit>(&mut hits, crate::std_args::Hit { field: (o__6_.field).to_string(), value: String::from("") });
                    } else if !(o__6_.takes_value) {
                        crate::std_core_list::add_platform_::<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>(&mut errors, crate::unions::Union11::U4(crate::std_args::Invalid { what: flag, value: if attached.is_some() {
                            let mut attached__7_ = attached.as_ref().unwrap();
                            attached__7_.to_string()
                        } else {
                            String::from("")
                        }, reason: String::from("the option takes no value") }));
                    } else if !(attached.is_none()) {
                        let mut attached__8_ = attached.unwrap();
                        crate::std_core_list::add_platform_::<crate::std_args::Hit>(&mut hits, crate::std_args::Hit { field: (o__6_.field).to_string(), value: attached__8_ });
                    } else {
                        let mut v: Option<String> = crate::std_args::word_at(&tokens, i);
                        if v.is_none() {
                            crate::std_core_list::add_platform_::<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>(&mut errors, crate::unions::Union11::U2(crate::std_args::MissingValue { option: flag }));
                        } else {
                            let mut v__9_ = v.unwrap();
                            crate::std_core_list::add_platform_::<crate::std_args::Hit>(&mut hits, crate::std_args::Hit { field: (o__6_.field).to_string(), value: v__9_ });
                            i = i32::wrapping_add(i, 1i32);
                        };
                    };
                };
            };
        } else if matches!(t, crate::unions::Union4::U2(_)) {
            let mut t__10_ = match &t { crate::unions::Union4::U2(__v_) => __v_, _ => unreachable!() };
            let mut letters = &t__10_.letters;
            let mut k: i32 = 0i32;
            let mut len: i32 = crate::std_core_string::size_platform_(letters);
            loop {
                if !((k < len)) {
                    break;
                };
                let mut c: char = {
                    let mut __pick3_: Option<char> = crate::std_core_string::char_at_platform_(letters, k);
                    if __pick3_.is_some() {
                        let mut __pick3__11_ = __pick3_.unwrap();
                        __pick3__11_
                    } else {
                        panic!("salvo: unreachable at std.args:785:52")
                    }
                };
                k = i32::wrapping_add(k, 1i32);
                if (c == 'h') {
                    help = true;
                } else {
                    let mut o: Option<crate::std_args::OptSpec> = crate::std_args::short_opt(spec, c);
                    if o.is_none() {
                        crate::std_core_list::add_platform_::<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>(&mut errors, crate::unions::Union11::U1(crate::std_args::UnknownOption { option: format!("-{}", c) }));
                    } else {
                        let mut o__12_ = o.as_ref().unwrap();
                        if !(o__12_.takes_value) {
                            let mut o__13_ = o.as_ref().unwrap();
                            crate::std_core_list::add_platform_::<crate::std_args::Hit>(&mut hits, crate::std_args::Hit { field: (o__13_.field).to_string(), value: String::from("") });
                        } else {
                            if (k < len) {
                                let mut o__14_ = o.as_ref().unwrap();
                                crate::std_core_list::add_platform_::<crate::std_args::Hit>(&mut hits, crate::std_args::Hit { field: (o__14_.field).to_string(), value: {
                                    let mut __pick4_: Option<&str> = crate::std_core_string::substr_platform_(letters, k, len);
                                    if __pick4_.is_some() {
                                        let mut __pick4__15_ = __pick4_.unwrap();
                                        (__pick4__15_).to_string()
                                    } else {
                                        panic!("salvo: unreachable at std.args:803:104")
                                    }
                                } });
                                k = len;
                            } else {
                                let mut v: Option<String> = crate::std_args::word_at(&tokens, i);
                                if v.is_none() {
                                    crate::std_core_list::add_platform_::<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>(&mut errors, crate::unions::Union11::U2(crate::std_args::MissingValue { option: format!("-{}", c) }));
                                } else {
                                    let mut o__16_ = o.as_ref().unwrap();
                                    let mut v__17_ = v.unwrap();
                                    crate::std_core_list::add_platform_::<crate::std_args::Hit>(&mut hits, crate::std_args::Hit { field: (o__16_.field).to_string(), value: v__17_ });
                                    i = i32::wrapping_add(i, 1i32);
                                };
                            };
                        };
                    };
                };
            }
        } else {
            panic!("salvo: unhandled union arm at std.args:723:9");
        };
    }
    for mut o in spec.opts.iter() {
        let mut flag: String = crate::std_args::long_name(&o.field);
        let mut count: i32 = 0i32;
        for mut h in hits.iter() {
            if (&h.field[..] == &o.field[..]) {
                count = i32::wrapping_add(count, 1i32);
                if (!(crate::std_core_list::is_empty::<String>(&o.choices)) && !(crate::std_core_list::contains::<String>(&o.choices, &h.value, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..])))) {
                    crate::std_core_list::add_platform_::<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>(&mut errors, crate::unions::Union11::U4(crate::std_args::Invalid { what: (flag).to_string(), value: (h.value).to_string(), reason: format!("expected one of {}", crate::std_core_string::join_platform_(&o.choices, &String::from(", "))) }));
                };
            };
        }
        if ((count > 1i32) && !(o.repeats)) {
            crate::std_core_list::add_platform_::<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>(&mut errors, crate::unions::Union11::U6(crate::std_args::Repeated { option: (flag).to_string() }));
        };
        if ((count == 0i32) && o.required) {
            let mut why: Option<String> = crate::std_args::unmet_group(spec, &hits, (&o.group).as_deref());
            if why.is_some() {
                let mut why__18_ = why.unwrap();
                crate::std_core_list::add_platform_::<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>(&mut errors, crate::unions::Union11::U7(crate::std_args::Requires { option: why__18_, needs: (flag).to_string() }));
            } else if crate::std_args::live(spec, &hits, (&o.group).as_deref()) {
                crate::std_core_list::add_platform_::<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>(&mut errors, crate::unions::Union11::U3(crate::std_args::Missing { what: (flag).to_string() }));
            } else {
            };
        };
    }
    for mut g in spec.groups.iter() {
        if ((&g.kind[..] == &String::from("one")[..]) && crate::std_args::live(spec, &hits, Some(&g.key))) {
            let mut first: Option<String> = None;
            let mut names: Vec<String> = vec![];
            for mut a in spec.groups.iter() {
                if ((&a.kind[..] == &String::from("arm")[..]) && crate::std_args::parent_is(&a.key, &g.key)) {
                    crate::std_core_list::add_platform_::<String>(&mut names, crate::std_args::first_option(spec, &a.key));
                    let mut here: Option<String> = crate::std_args::given_in(spec, &hits, &a.key);
                    if !(here.is_none()) {
                        if first.is_none() {
                            let mut here__19_ = here.as_ref().unwrap();
                            first = Some(here__19_.to_string());
                        } else {
                            let mut here__20_ = here.unwrap();
                            let mut first__21_ = first.as_ref().unwrap();
                            crate::std_core_list::add_platform_::<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>(&mut errors, crate::unions::Union11::U8(crate::std_args::Conflict { option: here__20_, other: (first__21_).to_string() }));
                        };
                    };
                };
            }
            if (first.is_none() && g.required) {
                crate::std_core_list::add_platform_::<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>(&mut errors, crate::unions::Union11::U9(crate::std_args::MissingOne { options: names }));
            };
        };
    }
    let mut w: i32 = 0i32;
    let mut nw: i32 = crate::std_core_list::size_platform_::<String>(&words);
    for mut a in spec.args.iter() {
        if a.many {
            if ((w == nw) && a.required) {
                crate::std_core_list::add_platform_::<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>(&mut errors, crate::unions::Union11::U3(crate::std_args::Missing { what: crate::std_args::arg_name(&a.field) }));
            };
            loop {
                if !((w < nw)) {
                    break;
                };
                crate::std_core_list::add_platform_::<crate::std_args::Hit>(&mut hits, crate::std_args::Hit { field: (a.field).to_string(), value: {
                    let mut __pick5_: Option<&str> = { match crate::std_core_list::get_platform_::<_, crate::seq::Owned>(&words, w) { Some(__l3__) => Some(&words[__l3__]), None => None } };
                    if __pick5_.is_some() {
                        let mut __pick5__22_ = __pick5_.unwrap();
                        (__pick5__22_).to_string()
                    } else {
                        panic!("salvo: unreachable at std.args:891:84")
                    }
                } });
                w = i32::wrapping_add(w, 1i32);
            }
        } else {
            if (w < nw) {
                crate::std_core_list::add_platform_::<crate::std_args::Hit>(&mut hits, crate::std_args::Hit { field: (a.field).to_string(), value: {
                    let mut __pick6_: Option<&str> = { match crate::std_core_list::get_platform_::<_, crate::seq::Owned>(&words, w) { Some(__l4__) => Some(&words[__l4__]), None => None } };
                    if __pick6_.is_some() {
                        let mut __pick6__23_ = __pick6_.unwrap();
                        (__pick6__23_).to_string()
                    } else {
                        panic!("salvo: unreachable at std.args:897:88")
                    }
                } });
                w = i32::wrapping_add(w, 1i32);
            } else if a.required {
                crate::std_core_list::add_platform_::<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>(&mut errors, crate::unions::Union11::U3(crate::std_args::Missing { what: crate::std_args::arg_name(&a.field) }));
            } else {
            };
        };
    }
    loop {
        if !((w < nw)) {
            break;
        };
        crate::std_core_list::add_platform_::<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>(&mut errors, crate::unions::Union11::U5(crate::std_args::Unexpected { value: {
            let mut __pick7_: Option<&str> = { match crate::std_core_list::get_platform_::<_, crate::seq::Owned>(&words, w) { Some(__l5__) => Some(&words[__l5__]), None => None } };
            if __pick7_.is_some() {
                let mut __pick7__24_ = __pick7_.unwrap();
                (__pick7__24_).to_string()
            } else {
                panic!("salvo: unreachable at std.args:908:63")
            }
        } }));
        w = i32::wrapping_add(w, 1i32);
    }
    if (((!(crate::std_core_list::is_empty::<crate::std_args::CmdSpec>(&spec.commands)) && command.is_none()) && !(failed_command)) && spec.command_required) {
        crate::std_core_list::add_platform_::<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>(&mut errors, crate::unions::Union11::U3(crate::std_args::Missing { what: String::from("<command>") }));
    };
    return crate::std_args::Found { hits: hits, errors: errors, help: help, command: command, rest: rest, path: (spec.name).to_string() };
}

pub fn parent_key(key: &str) -> Option<String> {
    let mut cut: Option<(String, String)> = crate::std_core_string::split_last(key, &String::from("/"));
    if cut.is_none() {
        return None;
    };
    let mut cut__1_ = cut.unwrap();
    let mut __destructured__2_: (String, String) = cut__1_;
    let mut parent: String = __destructured__2_.0;
    let mut __unused__3_: String = __destructured__2_.1;
    return Some(parent);
}

pub fn parent_is(key: &str, parent: &str) -> bool {
    let mut p: Option<String> = crate::std_args::parent_key(key);
    if p.is_none() {
        return false;
    };
    let mut p__1_ = p.as_ref().unwrap();
    return (&p__1_[..] == &parent[..]);
}

pub fn in_group(mut group: Option<&str>, key: &str) -> bool {
    if group.is_none() {
        return false;
    };
    let mut group__1_ = group.unwrap();
    return (&group__1_[..] == &key[..]);
}

pub fn given_in(spec: &crate::std_args::Spec, hits: &Vec<crate::std_args::Hit>, key: &str) -> Option<String> {
    for mut h in hits.iter() {
        for mut o in spec.opts.iter() {
            if ((&o.field[..] == &h.field[..]) && !(o.group.is_none())) {
                let mut __narrowed__1_ = o.group.as_ref().unwrap();
                let mut g: String = (__narrowed__1_).to_string();
                if ((&g[..] == &key[..]) || crate::std_core_string::starts_with_platform_(&g, &format!("{}/", key))) {
                    return Some(crate::std_args::long_name(&o.field));
                };
            };
        }
    }
    return None;
}

pub fn first_option(spec: &crate::std_args::Spec, key: &str) -> String {
    for mut o in spec.opts.iter() {
        if (o.required && crate::std_args::in_group((&o.group).as_deref(), key)) {
            return crate::std_args::long_name(&o.field);
        };
    }
    for mut o in spec.opts.iter() {
        if crate::std_args::in_group((&o.group).as_deref(), key) {
            return crate::std_args::long_name(&o.field);
        };
    }
    return (key).to_string();
}

pub fn live(spec: &crate::std_args::Spec, hits: &Vec<crate::std_args::Hit>, mut key: Option<&str>) -> bool {
    let mut k: Option<String> = (match key { Some(__v_) => Some((__v_).to_string()), None => None, #[allow(unreachable_patterns)] _ => unreachable!("salvo: unreachable union arm") });
    loop {
        if !(!(k.is_none())) {
            break;
        };
        let mut k__1_ = k.as_ref().unwrap();
        let mut here: String = (k__1_).to_string();
        for mut g in spec.groups.iter() {
            if (((&g.key[..] == &here[..]) && ((&g.kind[..] == &String::from("together")[..]) || (&g.kind[..] == &String::from("arm")[..]))) && (crate::std_args::given_in(spec, hits, &here)).is_none()) {
                return false;
            };
        }
        k = crate::std_args::parent_key(&here);
    }
    return true;
}

pub fn unmet_group(spec: &crate::std_args::Spec, hits: &Vec<crate::std_args::Hit>, mut key: Option<&str>) -> Option<String> {
    let mut k: Option<String> = (match key { Some(__v_) => Some((__v_).to_string()), None => None, #[allow(unreachable_patterns)] _ => unreachable!("salvo: unreachable union arm") });
    loop {
        if !(!(k.is_none())) {
            break;
        };
        let mut k__1_ = k.as_ref().unwrap();
        let mut here: String = (k__1_).to_string();
        for mut g in spec.groups.iter() {
            if ((&g.key[..] == &here[..]) && ((&g.kind[..] == &String::from("together")[..]) || (&g.kind[..] == &String::from("arm")[..]))) {
                let mut why: Option<String> = crate::std_args::given_in(spec, hits, &here);
                if (!(why.is_none()) && crate::std_args::live(spec, hits, (&(crate::std_args::parent_key(&here))).as_deref())) {
                    let mut why__2_ = why.unwrap();
                    return Some(why__2_);
                };
                return None;
            };
        }
        k = crate::std_args::parent_key(&here);
    }
    return None;
}

pub fn has_command(spec: &crate::std_args::Spec, name: &str) -> bool {
    for mut c in spec.commands.iter() {
        if (&c.name[..] == &name[..]) {
            return true;
        };
    }
    return false;
}

pub fn is_command(found: &crate::std_args::Found, name: &str) -> bool {
    let mut c: Option<&str> = (&found.command).as_deref();
    if c.is_none() {
        return false;
    };
    let mut c__1_ = c.unwrap();
    return (&c__1_[..] == &name[..]);
}

pub fn long_opt(spec: &crate::std_args::Spec, name: &str) -> Option<crate::std_args::OptSpec> {
    for mut o in spec.opts.iter() {
        if (&crate::std_args::long_name(&o.field)[..] == &format!("--{}", name)[..]) {
            return Some((o).clone());
        };
    }
    return None;
}

pub fn short_opt(spec: &crate::std_args::Spec, mut c: char) -> Option<crate::std_args::OptSpec> {
    for mut o in spec.opts.iter() {
        if {
            let mut __cmp__1_ = &o.short;
            if __cmp__1_.is_some() {
                let mut __arm__2_ = __cmp__1_.unwrap();
                (__arm__2_ == c)
            } else {
                false
            }
        } {
            return Some((o).clone());
        };
    }
    return None;
}

pub fn word_at(tokens: &Vec<crate::unions::Union4<crate::std_args_lex::LongToken, crate::std_args_lex::ShortToken, crate::std_args_lex::WordToken, crate::std_args_lex::EndToken>>, mut i: i32) -> Option<String> {
    let mut t: Option<&crate::unions::Union4<crate::std_args_lex::LongToken, crate::std_args_lex::ShortToken, crate::std_args_lex::WordToken, crate::std_args_lex::EndToken>> = { match crate::std_core_list::get_platform_::<_, crate::seq::Owned>(tokens, i) { Some(__l1__) => Some(&tokens[__l1__]), None => None } };
    if t.is_none() {
        return None;
    };
    let mut t__1_ = t.unwrap();
    let mut w: crate::unions::Union4<crate::std_args_lex::LongToken, crate::std_args_lex::ShortToken, crate::std_args_lex::WordToken, crate::std_args_lex::EndToken> = (t__1_).clone();
    if matches!(w, crate::unions::Union4::U3(_)) {
        let mut w__2_ = match &w { crate::unions::Union4::U3(__v_) => __v_, _ => unreachable!() };
        return Some(w__2_.value.clone());
    };
    return None;
}

pub fn given(found: &crate::std_args::Found, field: &str) -> bool {
    for mut h in found.hits.iter() {
        if (&h.field[..] == &field[..]) {
            return true;
        };
    }
    return false;
}

pub fn value_of(found: &crate::std_args::Found, field: &str) -> Option<String> {
    for mut h in found.hits.iter() {
        if (&h.field[..] == &field[..]) {
            return Some((h.value).to_string());
        };
    }
    return None;
}

pub fn values_of(found: &crate::std_args::Found, field: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for mut h in found.hits.iter() {
        if (&h.field[..] == &field[..]) {
            crate::std_core_list::add_platform_::<String>(&mut out, (h.value).to_string());
        };
    }
    return out;
}

pub fn usage(spec: &crate::std_args::Spec) -> String {
    let mut out: String = crate::std_core_string::Mut_Str(crate::lent::SalvoArray(vec![format!("Usage: {}", spec.name)]));
    if !(crate::std_core_list::is_empty::<crate::std_args::OptSpec>(&spec.opts)) {
        crate::std_core_string::append_platform_(&mut out, &String::from(" [OPTIONS]"));
    };
    let mut none: Vec<crate::std_args::Hit> = crate::std_core_list::List::<crate::std_args::Hit>();
    for mut o in spec.opts.iter() {
        if (o.required && crate::std_args::live(spec, &none, (&o.group).as_deref())) {
            crate::std_core_string::append_platform_(&mut out, &format!(" {} <{}>", crate::std_args::long_name(&o.field), crate::std_args::value_name(&o.field)));
        };
    }
    for mut a in spec.args.iter() {
        let mut name: String = crate::std_args::arg_name(&a.field);
        let mut shown: String = if a.many {
            format!("{}...", name)
        } else {
            name.clone()
        };
        crate::std_core_string::append_platform_(&mut out, &if a.required {
            format!(" {}", shown)
        } else {
            format!(" [{}]", shown)
        });
    }
    if !(crate::std_core_list::is_empty::<crate::std_args::CmdSpec>(&spec.commands)) {
        crate::std_core_string::append_platform_(&mut out, &if spec.command_required {
            String::from(" <COMMAND>")
        } else {
            String::from(" [COMMAND]")
        });
    };
    return out;
}

pub fn value_name(field: &str) -> String {
    return crate::std_core_string::to_upper_platform_(&crate::std_core_string::replace_platform_(field, &String::from("_"), &String::from("-")));
}

pub fn help_text(spec: &crate::std_args::Spec) -> String {
    let mut out: String = crate::std_core_string::Mut_Str(crate::lent::SalvoArray(vec![String::from("")]));
    if !(spec.about.is_none()) {
        let mut __narrowed__1_ = spec.about.as_ref().unwrap();
        crate::std_core_string::append_platform_(&mut out, &format!("{}\n\n", __narrowed__1_));
    };
    crate::std_core_string::append_platform_(&mut out, &format!("{}\n", crate::std_args::usage(spec)));
    let mut lefts: Vec<String> = vec![];
    let mut rights: Vec<String> = vec![];
    for mut a in spec.args.iter() {
        crate::std_core_list::add_platform_::<String>(&mut lefts, if a.many {
            format!("{}...", crate::std_args::arg_name(&a.field))
        } else {
            crate::std_args::arg_name(&a.field)
        });
        crate::std_core_list::add_platform_::<String>(&mut rights, crate::std_args::one_line((&a.help).as_deref()));
    }
    let mut nargs: i32 = crate::std_core_list::size_platform_::<String>(&lefts);
    for mut c in spec.commands.iter() {
        crate::std_core_list::add_platform_::<String>(&mut lefts, (c.name).to_string());
        crate::std_core_list::add_platform_::<String>(&mut rights, crate::std_args::one_line((&c.about).as_deref()));
    }
    let mut ncommands: i32 = i32::wrapping_sub(crate::std_core_list::size_platform_::<String>(&lefts), nargs);
    let mut sections: Vec<String> = vec![];
    let mut section_of: Vec<String> = vec![];
    for mut o in spec.opts.iter() {
        let mut heading: String = crate::std_args::section(spec, (&o.group).as_deref());
        if (!((&heading[..] == &String::from("")[..])) && !(crate::std_core_list::contains::<String>(&sections, &heading, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..])))) {
            crate::std_core_list::add_platform_::<String>(&mut sections, (heading).to_string());
        };
        crate::std_core_list::add_platform_::<String>(&mut section_of, heading);
    }
    for mut o in spec.opts.iter() {
        let mut left: String = crate::std_core_string::Mut_Str(crate::lent::SalvoArray(vec![if o.short.is_none() {
            String::from("    ")
        } else {
            let mut __narrowed__2_ = o.short.unwrap();
            format!("-{}, ", __narrowed__2_)
        }]));
        crate::std_core_string::append_platform_(&mut left, &crate::std_args::long_name(&o.field));
        if o.takes_value {
            crate::std_core_string::append_platform_(&mut left, &format!(" <{}>", crate::std_args::value_name(&o.field)));
        };
        crate::std_core_list::add_platform_::<String>(&mut lefts, (left).clone());
        let mut right: String = crate::std_core_string::Mut_Str(crate::lent::SalvoArray(vec![crate::std_args::one_line((&o.help).as_deref())]));
        if !(crate::std_core_list::is_empty::<String>(&o.choices)) {
            crate::std_core_string::append_platform_(&mut right, &format!(" [possible values: {}]", crate::std_core_string::join_platform_(&o.choices, &String::from(", "))));
        };
        if !(o.default_text.is_none()) {
            let mut __narrowed__3_ = o.default_text.as_ref().unwrap();
            crate::std_core_string::append_platform_(&mut right, &format!(" [default: {}]", __narrowed__3_));
        };
        crate::std_core_list::add_platform_::<String>(&mut rights, crate::std_core_string::trim_platform_(&right));
    }
    crate::std_core_list::add_platform_::<String>(&mut lefts, String::from("-h, --help"));
    crate::std_core_list::add_platform_::<String>(&mut rights, String::from("Print help"));
    let mut width: i32 = 0i32;
    for mut l in lefts.iter() {
        if (crate::std_core_string::size_platform_(l) > width) {
            width = crate::std_core_string::size_platform_(l);
        };
    }
    let mut help_row: i32 = i32::wrapping_sub(crate::std_core_list::size_platform_::<String>(&lefts), 1i32);
    let mut rows: Vec<i32> = vec![];
    if (nargs > 0i32) {
        crate::std_core_string::append_platform_(&mut out, &String::from("\nArguments:\n"));
        let mut i: i32 = 0i32;
        loop {
            if !((i < nargs)) {
                break;
            };
            crate::std_core_list::add_platform_::<i32>(&mut rows, i);
            i = i32::wrapping_add(i, 1i32);
        }
        crate::std_args::help_rows(&mut out, &lefts, &rights, &rows, width);
    };
    if (ncommands > 0i32) {
        crate::std_core_string::append_platform_(&mut out, &String::from("\nCommands:\n"));
        let mut commands: Vec<i32> = vec![];
        let mut c: i32 = 0i32;
        loop {
            if !((c < ncommands)) {
                break;
            };
            crate::std_core_list::add_platform_::<i32>(&mut commands, i32::wrapping_add(nargs, c));
            c = i32::wrapping_add(c, 1i32);
        }
        crate::std_args::help_rows(&mut out, &lefts, &rights, &commands, width);
    };
    let mut first_opt: i32 = i32::wrapping_add(nargs, ncommands);
    let mut mine: Vec<i32> = vec![];
    let mut k: i32 = 0i32;
    for mut s in section_of.iter() {
        if (&s[..] == &String::from("")[..]) {
            crate::std_core_list::add_platform_::<i32>(&mut mine, i32::wrapping_add(first_opt, k));
        };
        k = i32::wrapping_add(k, 1i32);
    }
    crate::std_core_list::add_platform_::<i32>(&mut mine, help_row);
    crate::std_core_string::append_platform_(&mut out, &String::from("\nOptions:\n"));
    crate::std_args::help_rows(&mut out, &lefts, &rights, &mine, width);
    for mut heading in sections.iter() {
        let mut these: Vec<i32> = vec![];
        let mut j: i32 = 0i32;
        for mut s in section_of.iter() {
            if (&s[..] == &heading[..]) {
                crate::std_core_list::add_platform_::<i32>(&mut these, i32::wrapping_add(first_opt, j));
            };
            j = i32::wrapping_add(j, 1i32);
        }
        crate::std_core_string::append_platform_(&mut out, &format!("\n{}:\n", heading));
        crate::std_args::help_rows(&mut out, &lefts, &rights, &these, width);
    }
    return out;
}

pub fn one_line(mut text: Option<&str>) -> String {
    if text.is_none() {
        return String::from("");
    };
    let mut text__1_ = text.unwrap();
    return crate::std_core_string::replace_platform_(text__1_, &String::from("\n"), &String::from(" "));
}

pub fn help_rows(out: &mut String, lefts: &Vec<String>, rights: &Vec<String>, rows: &Vec<i32>, mut width: i32) {
    for mut i in rows.iter().copied() {
        let mut l: &str = {
            let mut __pick8_: Option<&str> = { match crate::std_core_list::get_platform_::<_, crate::seq::Owned>(lefts, i) { Some(__l1__) => Some(&lefts[__l1__]), None => None } };
            if __pick8_.is_some() {
                let mut __pick8__1_ = __pick8_.unwrap();
                __pick8__1_
            } else {
                panic!("salvo: unreachable at std.args:1346:34")
            }
        };
        let mut r: &str = {
            let mut __pick9_: Option<&str> = { match crate::std_core_list::get_platform_::<_, crate::seq::Owned>(rights, i) { Some(__l2__) => Some(&rights[__l2__]), None => None } };
            if __pick9_.is_some() {
                let mut __pick9__2_ = __pick9_.unwrap();
                __pick9__2_
            } else {
                panic!("salvo: unreachable at std.args:1347:35")
            }
        };
        if crate::std_core_string::is_empty(r) {
            crate::std_core_string::append_platform_(&mut *out, &format!("  {}\n", l));
        } else {
            crate::std_core_string::append_platform_(&mut *out, &format!("  {}{}  {}\n", l, crate::std_core_string::repeat(&String::from(" "), i32::wrapping_sub(width, crate::std_core_string::size_platform_(l))), r));
        };
    }
}

pub fn section(spec: &crate::std_args::Spec, mut group: Option<&str>) -> String {
    if group.is_none() {
        return String::from("");
    };
    let mut group__1_ = group.unwrap();
    let mut top: String = (group__1_).to_string();
    let mut cut: Option<(String, String)> = crate::std_core_string::split_once(&top, &String::from("/"));
    if !(cut.is_none()) {
        let mut cut__2_ = cut.as_ref().unwrap();
        let mut __destructured__3_: (String, String) = cut__2_.clone();
        let mut head: String = __destructured__3_.0;
        let mut __unused__4_: String = __destructured__3_.1;
        top = head.clone();
    };
    for mut g in spec.groups.iter() {
        if ((&g.key[..] == &top[..]) && !(g.heading.is_none())) {
            let mut __narrowed__5_ = g.heading.as_ref().unwrap();
            return crate::std_core_string::trim_suffix_platform_(&crate::std_args::one_line(Some(__narrowed__5_)), &String::from("."));
        };
    }
    return String::from("");
}

pub fn parse_args<T: crate::lent::Own>(args: &Vec<String>, arg_spec: &mut dyn FnMut() -> crate::std_args::Spec, from_found: &mut dyn FnMut(&crate::std_args::Found) -> crate::unions::Union2<T, Vec<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>>) -> crate::unions::Union2<T, Vec<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>> {
    return crate::std_args::parse_named::<T>(args, None, &mut *arg_spec, &mut *from_found);
}

pub fn parse_named<T: crate::lent::Own>(args: &Vec<String>, mut prefix: Option<String>, arg_spec: &mut dyn FnMut() -> crate::std_args::Spec, from_found: &mut dyn FnMut(&crate::std_args::Found) -> crate::unions::Union2<T, Vec<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>>) -> crate::unions::Union2<T, Vec<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>> {
    let mut base: crate::std_args::Spec = arg_spec();
    crate::std_args::check_spec(&base);
    let mut spec: crate::std_args::Spec = if prefix.is_none() {
        base.clone()
    } else {
        let mut prefix__1_ = prefix.as_ref().unwrap();
        {
            let mut __part__2_: String = format!("{} {}", prefix__1_, base.name);
            let mut __spread__3_: crate::std_args::Spec = base;
            crate::std_args::Spec { name: __part__2_, about: __spread__3_.about, opts: __spread__3_.opts, args: __spread__3_.args, groups: __spread__3_.groups, commands: __spread__3_.commands, command_required: __spread__3_.command_required, command_fields: __spread__3_.command_fields }
        }
    };
    let mut found: crate::std_args::Found = crate::std_args::scan(&spec, args);
    if found.help {
        let mut help: crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested> = crate::unions::Union11::U11(crate::std_args::HelpRequested { text: crate::std_args::help_text(&spec) });
        return crate::unions::Union2::U2(crate::std_core_result::Err::<Vec<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>>(crate::std_core_list::List__T_TArray_::<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>(help, crate::lent::SalvoArray(vec![]))));
    };
    let mut r: crate::unions::Union2<T, Vec<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>> = from_found(&found);
    if matches!(r, crate::unions::Union2::U2(_)) {
        let mut r__4_ = match &r { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        for mut e in r__4_.iter() {
            let mut one: crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested> = (e).clone();
            if matches!(one, crate::unions::Union11::U11(_)) {
                let mut one__5_ = match &one { crate::unions::Union11::U11(__v_) => __v_, _ => unreachable!() };
                let mut help: crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested> = crate::unions::Union11::U11(one__5_.clone());
                return crate::unions::Union2::U2(crate::std_core_result::Err::<Vec<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>>(crate::std_core_list::List__T_TArray_::<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>(help, crate::lent::SalvoArray(vec![]))));
            };
        }
    };
    return r;
}

pub fn args_or_exit<T: crate::lent::Own>(console_: &crate::std_core_console::Console, process_: &crate::std_process::Process, args: &Vec<String>, arg_spec: &mut dyn FnMut() -> crate::std_args::Spec, from_found: &mut dyn FnMut(&crate::std_args::Found) -> crate::unions::Union2<T, Vec<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>>) -> T {
    let mut parsed: crate::unions::Union2<T, Vec<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>> = crate::std_args::parse_args::<T>(args, &mut *arg_spec, &mut *from_found);
    return if matches!(parsed, crate::unions::Union2::U1(_)) {
        let mut parsed__1_ = match parsed { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
        return parsed__1_;
    } else if matches!(parsed, crate::unions::Union2::U2(_)) {
        let mut parsed__2_ = match &parsed { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        { crate::std_args::exit_with::<T>(console_, process_, parsed__2_, &mut *arg_spec, &mut *from_found); unreachable!() }
    } else {
        panic!("salvo: unhandled union arm at std.args:1724:5");
    };
}

pub fn parse_valid<T: crate::lent::Own, V: crate::lent::Own>(args: &Vec<String>, validate: &mut dyn FnMut(T) -> std::ops::ControlFlow<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>, V>, arg_spec: &mut dyn FnMut() -> crate::std_args::Spec, from_found: &mut dyn FnMut(&crate::std_args::Found) -> crate::unions::Union2<T, Vec<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>>) -> crate::unions::Union2<V, Vec<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>> {
    let mut parsed: crate::unions::Union2<T, Vec<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>> = crate::std_args::parse_args::<T>(args, &mut *arg_spec, &mut *from_found);
    return if matches!(parsed, crate::unions::Union2::U2(_)) {
        let mut parsed__1_ = match parsed { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        return crate::unions::Union2::U2(parsed__1_);
    } else if matches!(parsed, crate::unions::Union2::U1(_)) {
        let mut parsed__2_ = match parsed { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
        let mut checked: crate::unions::Union2<V, crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>> = ('try1_: {
            crate::unions::Union2::U1((match validate(parsed__2_) { std::ops::ControlFlow::Continue(__v_) => __v_, std::ops::ControlFlow::Break(__m_) => break 'try1_ crate::unions::Union2::U2(__m_) }))
        });
        if matches!(checked, crate::unions::Union2::U1(_)) {
            let mut checked__3_ = match checked { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
            return crate::unions::Union2::U1(crate::std_core_result::Ok::<V>(checked__3_));
        } else if matches!(checked, crate::unions::Union2::U2(_)) {
            let mut checked__4_ = match checked { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
            let mut e: crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested> = checked__4_;
            return crate::unions::Union2::U2(crate::std_core_result::Err::<Vec<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>>(crate::std_core_list::List__T_TArray_::<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>(e, crate::lent::SalvoArray(vec![]))));
        } else {
            panic!("salvo: unhandled union arm at std.args:1804:13");
        }
    } else {
        panic!("salvo: unhandled union arm at std.args:1796:5");
    };
}

pub fn valid_args_or_exit<T: crate::lent::Own, V: crate::lent::Own>(console_: &crate::std_core_console::Console, process_: &crate::std_process::Process, args: &Vec<String>, validate: &mut dyn FnMut(T) -> std::ops::ControlFlow<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>, V>, arg_spec: &mut dyn FnMut() -> crate::std_args::Spec, from_found: &mut dyn FnMut(&crate::std_args::Found) -> crate::unions::Union2<T, Vec<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>>) -> V {
    let mut parsed: crate::unions::Union2<V, Vec<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>> = crate::std_args::parse_valid::<T, V>(args, &mut *validate, &mut *arg_spec, &mut *from_found);
    return if matches!(parsed, crate::unions::Union2::U1(_)) {
        let mut parsed__1_ = match parsed { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
        return parsed__1_;
    } else if matches!(parsed, crate::unions::Union2::U2(_)) {
        let mut parsed__2_ = match &parsed { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        { crate::std_args::exit_with::<T>(console_, process_, parsed__2_, &mut *arg_spec, &mut *from_found); unreachable!() }
    } else {
        panic!("salvo: unhandled union arm at std.args:1861:5");
    };
}

pub fn exit_with<T: crate::lent::Own>(console_: &crate::std_core_console::Console, process_: &crate::std_process::Process, errors: &Vec<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>, arg_spec: &mut dyn FnMut() -> crate::std_args::Spec, from_found: &mut dyn FnMut(&crate::std_args::Found) -> crate::unions::Union2<T, Vec<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>>) {
    for mut e in errors.iter() {
        let mut one: crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested> = (e).clone();
        if matches!(one, crate::unions::Union11::U11(_)) {
            let mut one__1_ = match &one { crate::unions::Union11::U11(__v_) => __v_, _ => unreachable!() };
            console_.print(&one__1_.text);
            process_.exit(0i32);
        };
    }
    for mut e in errors.iter() {
        console_.printerr(&format!("error: {}\n", crate::std_args::message((&((e).clone())).as_ref())));
    }
    let mut spec: crate::std_args::Spec = arg_spec();
    console_.printerr(&format!("\n{}\n\nFor more information, try '--help'.\n", crate::std_args::usage(&spec)));
    return { process_.exit(2i32); unreachable!() };
}

pub fn check_spec(spec: &crate::std_args::Spec) {
    let mut shorts: Vec<char> = vec![];
    let mut fields: Vec<String> = vec![];
    for mut o in spec.opts.iter() {
        if crate::std_core_list::contains::<String>(&fields, &o.field, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..])) {
            panic!("salvo: {} at std.args:1903:13", format!("two options of `{}` are spelled `{}`", spec.name, crate::std_args::long_name(&o.field)));
        };
        crate::std_core_list::add_platform_::<String>(&mut fields, (o.field).to_string());
        if (&o.field[..] == &String::from("help")[..]) {
            panic!("salvo: {} at std.args:1907:13", format!("`--help` is the parser's own: name the field of `{}` something else", spec.name));
        };
        let mut s = &o.short;
        if !(s.is_none()) {
            let mut s__1_ = s.unwrap();
            if (s__1_ == 'h') {
                panic!("salvo: {} at std.args:1912:17", format!("`Short('h')` on `{}` takes help's short name", o.field));
            };
            let mut s__2_ = s.unwrap();
            if crate::std_core_list::contains::<char>(&shorts, s__2_, &mut |__a0_: char, __a1_: char| ((__a0_) == (__a1_))) {
                panic!("salvo: {} at std.args:1915:17", format!("two options of `{}` have the short name `-{}`", spec.name, s__2_));
            };
            let mut s__3_ = s.unwrap();
            crate::std_core_list::add_platform_::<char>(&mut shorts, s__3_);
        };
    }
    for mut g in spec.groups.iter() {
        if (&g.kind[..] == &String::from("arm")[..]) {
            let mut count: i32 = 0i32;
            let mut required: bool = false;
            for mut o in spec.opts.iter() {
                if crate::std_args::in_group((&o.group).as_deref(), &g.key) {
                    count = i32::wrapping_add(count, 1i32);
                    required = (required || o.required);
                };
            }
            if (((count > 0i32) && !(required)) && !(((count == 1i32) && !(crate::std_args::opt_takes_value(spec, &g.key))))) {
                panic!("salvo: {} at std.args:1933:17", format!("every option of `{}` is optional, so nothing chooses that arm: make one required", g.key));
            };
        };
    }
    if (!(crate::std_core_list::is_empty::<crate::std_args::CmdSpec>(&spec.commands)) && !(crate::std_core_list::is_empty::<crate::std_args::ArgSpec>(&spec.args))) {
        panic!("salvo: {} at std.args:1939:9", format!("`{}` takes a sub-command and positionals: whether a word is one or the other would depend on its spelling", spec.name));
    };
    if (spec.command_fields > 1i32) {
        panic!("salvo: {} at std.args:1942:9", format!("`{}` has more than one `Subcommand` field", spec.name));
    };
    let mut names: Vec<String> = vec![];
    for mut c in spec.commands.iter() {
        if crate::std_core_list::contains::<String>(&names, &c.name, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..])) {
            panic!("salvo: {} at std.args:1947:13", format!("two sub-commands of `{}` are named `{}`", spec.name, c.name));
        };
        crate::std_core_list::add_platform_::<String>(&mut names, (c.name).to_string());
    }
    let mut optional: bool = false;
    let mut many: bool = false;
    for mut a in spec.args.iter() {
        if many {
            panic!("salvo: {} at std.args:1955:13", format!("positional `{}` follows one that takes every remaining word", a.field));
        };
        if (a.required && optional) {
            panic!("salvo: {} at std.args:1958:13", format!("required positional `{}` follows an optional one", a.field));
        };
        optional = (optional || !(a.required));
        many = a.many;
    }
}

pub fn opt_takes_value(spec: &crate::std_args::Spec, key: &str) -> bool {
    for mut o in spec.opts.iter() {
        if crate::std_args::in_group((&o.group).as_deref(), key) {
            return o.takes_value;
        };
    }
    return true;
}

pub fn eval<Q: crate::lent::Own>(f: impl FnOnce() -> Q) -> Q {
    return f();
}

pub fn read_value<B: crate::lent::Own, Q: crate::lent::Own>(found: &crate::std_args::Found, field: &str, mut default: Option<Q>, refine: &mut dyn FnMut(B) -> Option<Q>, from_str: &mut dyn FnMut(&str) -> Option<B>) -> Q {
    let mut s: Option<String> = crate::std_args::value_of(found, field);
    if !(s.is_none()) {
        let mut s__1_ = s.as_ref().unwrap();
        let mut v: Option<B> = from_str(s__1_);
        if !(v.is_none()) {
            let mut v__2_ = v.unwrap();
            let mut q: Option<Q> = refine(v__2_);
            if !(q.is_none()) {
                let mut q__3_ = q.unwrap();
                return q__3_;
            };
        };
        panic!("salvo: {} at std.args:1999:9", format!("`{}`'s value was checked", field));
    };
    if !(default.is_none()) {
        let mut default__4_ = default.unwrap();
        return default__4_;
    };
    return panic!("salvo: {} at std.args:2004:5", format!("`{}` was checked as required", field));
}

pub fn read_optional<E: crate::lent::Own>(found: &crate::std_args::Found, field: &str, from_str: &mut dyn FnMut(&str) -> Option<E>) -> Option<E> {
    let mut s: Option<String> = crate::std_args::value_of(found, field);
    if s.is_none() {
        return None;
    };
    let mut s__1_ = s.as_ref().unwrap();
    return from_str(s__1_);
}

pub fn read_all<E: crate::lent::Own>(found: &crate::std_args::Found, field: &str, from_str: &mut dyn FnMut(&str) -> Option<E>) -> Vec<E> {
    let mut out: Vec<E> = vec![];
    for mut s in crate::std_args::values_of(found, field).into_iter() {
        let mut v: Option<E> = from_str(&(s).to_string());
        if !(v.is_none()) {
            let mut v__1_ = v.unwrap();
            crate::std_core_list::add_platform_::<E>(&mut out, v__1_);
        };
    }
    return out;
}

pub fn check_value<'i_, B: crate::lent::Own + 'i_>(errors: &mut Vec<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>, found: &crate::std_args::Found, field: &str, shown: &str, what: &str, test: &'i_ mut dyn FnMut(crate::lent::Ref<'_, B>) -> Option<String>, from_str: &mut dyn FnMut(&str) -> Option<B>) {
    for mut s in crate::std_args::values_of(found, field).into_iter() {
        let mut v: Option<B> = from_str(&(s).to_string());
        if v.is_none() {
            crate::std_core_list::add_platform_::<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>(&mut *errors, crate::unions::Union11::U4(crate::std_args::Invalid { what: (shown).to_string(), value: (s).to_string(), reason: format!("expected {}", what) }));
        } else {
            let mut v__1_ = v.as_ref().unwrap();
            let mut why: Option<String> = test(crate::lent::LentAt::lend(&*v__1_));
            if !(why.is_none()) {
                let mut why__2_ = why.unwrap();
                crate::std_core_list::add_platform_::<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>(&mut *errors, crate::unions::Union11::U4(crate::std_args::Invalid { what: (shown).to_string(), value: (s).to_string(), reason: why__2_ }));
            };
        };
    }
}

pub fn shown_name(field: &str, mut positional: bool) -> String {
    if positional {
        return crate::std_args::arg_name(field);
    };
    return crate::std_args::long_name(field);
}

pub fn literal_text(name: &str) -> String {
    return crate::std_core_string::trim_suffix_platform_(&crate::std_core_string::trim_prefix_platform_(name, &String::from("\"")), &String::from("\""));
}

pub fn group_errors<C: crate::lent::Own>(errors: &mut Vec<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>, mut r: crate::unions::Union2<C, Vec<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>>, mut skip: i32) {
    if matches!(r, crate::unions::Union2::U2(_)) {
        let mut r__1_ = match &r { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        let mut i: i32 = 0i32;
        for mut e in r__1_.iter() {
            if (i >= skip) {
                crate::std_core_list::add_platform_::<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>(&mut *errors, (e).clone());
            };
            i = i32::wrapping_add(i, 1i32);
        }
    };
}

pub fn built<C: crate::lent::Own>(mut r: crate::unions::Union2<C, Vec<crate::unions::Union11<crate::std_args::UnknownOption, crate::std_args::MissingValue, crate::std_args::Missing, crate::std_args::Invalid, crate::std_args::Unexpected, crate::std_args::Repeated, crate::std_args::Requires, crate::std_args::Conflict, crate::std_args::MissingOne, crate::std_args::UnknownCommand, crate::std_args::HelpRequested>>>) -> C {
    return if matches!(r, crate::unions::Union2::U1(_)) {
        let mut r__1_ = match r { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
        return r__1_;
    } else if matches!(r, crate::unions::Union2::U2(_)) {
        let mut r__2_ = match &r { crate::unions::Union2::U2(__v_) => __v_, _ => unreachable!() };
        panic!("salvo: a group failed after its checks passed at std.args:2098:13")
    } else {
        panic!("salvo: unhandled union arm at std.args:2093:5");
    };
}
