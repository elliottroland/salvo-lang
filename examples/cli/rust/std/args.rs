use crate::std_core_console::Console;
use crate::std_core_list::List_get_platform_;
use crate::std_core_list::List_new;
use crate::std_core_list::List_new_empty;
use crate::std_process::Process;
use crate::std_core_string::Str_Mut_new;
use crate::std_core_string::Str_append_platform_;
use crate::std_core_string::Str_char_at_platform_;
use crate::std_core_string::Str_substr_platform_;
use crate::std_args_lex::Token;
use crate::std_core_list::add_platform_;
use crate::std_core_list::contains;
use crate::std_core_string::join_platform_;
use crate::std_args_lex::lex;
use crate::std_core_string::repeat;
use crate::std_core_string::replace_platform_;
use crate::std_core_string::split_last;
use crate::std_core_string::split_once;
use crate::std_core_string::starts_with_platform_;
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
pub enum ArgError {
    UnknownOption(crate::std_args::UnknownOption),
    MissingValue(crate::std_args::MissingValue),
    Missing(crate::std_args::Missing),
    Invalid(crate::std_args::Invalid),
    Unexpected(crate::std_args::Unexpected),
    Repeated(crate::std_args::Repeated),
    Requires(crate::std_args::Requires),
    Conflict(crate::std_args::Conflict),
    MissingOne(crate::std_args::MissingOne),
    UnknownCommand(crate::std_args::UnknownCommand),
    HelpRequested(crate::std_args::HelpRequested),
}
crate::lent::lent_by_clone!([] ArgError);

impl crate::wire::__Wire_ for ArgError {
    fn __arm_(&self) -> Option<String> {
        Some(match self {
            ArgError::UnknownOption(_) => "UnknownOption",
            ArgError::MissingValue(_) => "MissingValue",
            ArgError::Missing(_) => "Missing",
            ArgError::Invalid(_) => "Invalid",
            ArgError::Unexpected(_) => "Unexpected",
            ArgError::Repeated(_) => "Repeated",
            ArgError::Requires(_) => "Requires",
            ArgError::Conflict(_) => "Conflict",
            ArgError::MissingOne(_) => "MissingOne",
            ArgError::UnknownCommand(_) => "UnknownCommand",
            ArgError::HelpRequested(_) => "HelpRequested",
        }.to_string())
    }
    fn __name_() -> String {
        "ArgError".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            ArgError::UnknownOption(v) => {
                crate::wire::__enc_name_("UnknownOption", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            ArgError::MissingValue(v) => {
                crate::wire::__enc_name_("MissingValue", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            ArgError::Missing(v) => {
                crate::wire::__enc_name_("Missing", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            ArgError::Invalid(v) => {
                crate::wire::__enc_name_("Invalid", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            ArgError::Unexpected(v) => {
                crate::wire::__enc_name_("Unexpected", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            ArgError::Repeated(v) => {
                crate::wire::__enc_name_("Repeated", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            ArgError::Requires(v) => {
                crate::wire::__enc_name_("Requires", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            ArgError::Conflict(v) => {
                crate::wire::__enc_name_("Conflict", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            ArgError::MissingOne(v) => {
                crate::wire::__enc_name_("MissingOne", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            ArgError::UnknownCommand(v) => {
                crate::wire::__enc_name_("UnknownCommand", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            ArgError::HelpRequested(v) => {
                crate::wire::__enc_name_("HelpRequested", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "UnknownOption" => Some(ArgError::UnknownOption(crate::wire::__Wire_::__dec_(r)?)),
            "MissingValue" => Some(ArgError::MissingValue(crate::wire::__Wire_::__dec_(r)?)),
            "Missing" => Some(ArgError::Missing(crate::wire::__Wire_::__dec_(r)?)),
            "Invalid" => Some(ArgError::Invalid(crate::wire::__Wire_::__dec_(r)?)),
            "Unexpected" => Some(ArgError::Unexpected(crate::wire::__Wire_::__dec_(r)?)),
            "Repeated" => Some(ArgError::Repeated(crate::wire::__Wire_::__dec_(r)?)),
            "Requires" => Some(ArgError::Requires(crate::wire::__Wire_::__dec_(r)?)),
            "Conflict" => Some(ArgError::Conflict(crate::wire::__Wire_::__dec_(r)?)),
            "MissingOne" => Some(ArgError::MissingOne(crate::wire::__Wire_::__dec_(r)?)),
            "UnknownCommand" => Some(ArgError::UnknownCommand(crate::wire::__Wire_::__dec_(r)?)),
            "HelpRequested" => Some(ArgError::HelpRequested(crate::wire::__Wire_::__dec_(r)?)),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct UnknownOption {
    pub option: String,
}
crate::lent::lent_by_clone!([] UnknownOption);

impl crate::wire::__Wire_ for UnknownOption {
    fn __name_() -> String {
        "UnknownOption".to_string()
    }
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
    fn __name_() -> String {
        "MissingValue".to_string()
    }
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
    fn __name_() -> String {
        "Missing".to_string()
    }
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
    fn __name_() -> String {
        "Invalid".to_string()
    }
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
    fn __name_() -> String {
        "Unexpected".to_string()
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

#[derive(Clone, Debug, PartialEq)]
pub struct Repeated {
    pub option: String,
}
crate::lent::lent_by_clone!([] Repeated);

impl crate::wire::__Wire_ for Repeated {
    fn __name_() -> String {
        "Repeated".to_string()
    }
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
    fn __name_() -> String {
        "Requires".to_string()
    }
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
    fn __name_() -> String {
        "Conflict".to_string()
    }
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
    fn __name_() -> String {
        "MissingOne".to_string()
    }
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
    fn __name_() -> String {
        "UnknownCommand".to_string()
    }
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
    fn __name_() -> String {
        "HelpRequested".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.text, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            text: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn message(e: &crate::std_args::ArgError) -> String {
    return if matches!(e, crate::std_args::ArgError::UnknownOption(_)) {
        let mut e_unknownoption = match &e { crate::std_args::ArgError::UnknownOption(__v_) => __v_, _ => unreachable!() };
        return format!("unknown option '{}'", e_unknownoption.option);
    } else if matches!(e, crate::std_args::ArgError::MissingValue(_)) {
        let mut e_missingvalue = match &e { crate::std_args::ArgError::MissingValue(__v_) => __v_, _ => unreachable!() };
        return format!("option '{}' needs a value", e_missingvalue.option);
    } else if matches!(e, crate::std_args::ArgError::Missing(_)) {
        let mut e_missing = match &e { crate::std_args::ArgError::Missing(__v_) => __v_, _ => unreachable!() };
        return format!("'{}' is required", e_missing.what);
    } else if matches!(e, crate::std_args::ArgError::Invalid(_)) {
        let mut e_invalid = match &e { crate::std_args::ArgError::Invalid(__v_) => __v_, _ => unreachable!() };
        return format!("invalid value '{}' for '{}': {}", e_invalid.value, e_invalid.what, e_invalid.reason);
    } else if matches!(e, crate::std_args::ArgError::Unexpected(_)) {
        let mut e_unexpected = match &e { crate::std_args::ArgError::Unexpected(__v_) => __v_, _ => unreachable!() };
        return format!("unexpected argument '{}'", e_unexpected.value);
    } else if matches!(e, crate::std_args::ArgError::Repeated(_)) {
        let mut e_repeated = match &e { crate::std_args::ArgError::Repeated(__v_) => __v_, _ => unreachable!() };
        return format!("option '{}' was given more than once", e_repeated.option);
    } else if matches!(e, crate::std_args::ArgError::Requires(_)) {
        let mut e_requires = match &e { crate::std_args::ArgError::Requires(__v_) => __v_, _ => unreachable!() };
        return format!("'{}' requires '{}'", e_requires.option, e_requires.needs);
    } else if matches!(e, crate::std_args::ArgError::Conflict(_)) {
        let mut e_conflict = match &e { crate::std_args::ArgError::Conflict(__v_) => __v_, _ => unreachable!() };
        return format!("'{}' cannot be used with '{}'", e_conflict.option, e_conflict.other);
    } else if matches!(e, crate::std_args::ArgError::MissingOne(_)) {
        let mut e_missingone = match &e { crate::std_args::ArgError::MissingOne(__v_) => __v_, _ => unreachable!() };
        return format!("one of '{}' is required", crate::std_core_string::join_platform_(&e_missingone.options, &String::from("', '")));
    } else if matches!(e, crate::std_args::ArgError::UnknownCommand(_)) {
        let mut e_unknowncommand = match &e { crate::std_args::ArgError::UnknownCommand(__v_) => __v_, _ => unreachable!() };
        return format!("unrecognized command '{}'", e_unknowncommand.name);
    } else if matches!(e, crate::std_args::ArgError::HelpRequested(_)) {
        let mut e__1_ = match &e { crate::std_args::ArgError::HelpRequested(__v_) => __v_, _ => unreachable!() };
        return String::from("help was requested");
    } else {
        panic!("salvo: unhandled union arm at std/args:399:5");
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
    fn __name_() -> String {
        "OptSpec".to_string()
    }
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
    fn __name_() -> String {
        "GroupSpec".to_string()
    }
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
    fn __name_() -> String {
        "ArgSpec".to_string()
    }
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
    fn __name_() -> String {
        "Spec".to_string()
    }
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
    fn __name_() -> String {
        "CmdSpec".to_string()
    }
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
        panic!("salvo: {} at std/args:569:9", format!("`{}` is a group of options, and `{}` takes positionals", key, child.name));
    };
    crate::std_core_list::add_platform_::<crate::std_args::GroupSpec>(&mut *groups, crate::std_args::GroupSpec { key: (key).to_string(), kind: (kind).to_string(), required: false, heading: if heading.is_some() {
        let mut __kept1_ = heading.as_ref().unwrap();
        Some(__kept1_.to_string())
    } else {
        (child.about).clone()
    } });
    for mut g in child.groups.iter() {
        crate::std_core_list::add_platform_::<crate::std_args::GroupSpec>(&mut *groups, crate::std_args::GroupSpec { key: format!("{}/{}", key, g.key), kind: (g.kind).to_string(), required: g.required, heading: (g.heading).clone() });
    }
    for mut o in child.opts.iter() {
        let mut group: String = if o.group.is_some() {
            let mut g = o.group.as_ref().unwrap();
            format!("{}/{}", key, g)
        } else {
            (key).to_string()
        };
        crate::std_core_list::add_platform_::<crate::std_args::OptSpec>(&mut *opts, crate::std_args::OptSpec { field: (o.field).to_string(), short: o.short.clone(), takes_value: o.takes_value, repeats: o.repeats, required: o.required, help: (o.help).clone(), default_text: (o.default_text).clone(), choices: (o.choices).clone(), group: Some(group) });
    }
    if ((&kind[..] == &String::from("arm")[..]) && crate::std_core_list::is_empty::<crate::std_args::OptSpec>(&child.opts)) {
        crate::std_core_list::add_platform_::<crate::std_args::OptSpec>(&mut *opts, crate::std_args::OptSpec { field: crate::std_core_string::replace_platform_(&crate::std_args::command_name(&child.name), &String::from("-"), &String::from("_")), short: None, takes_value: false, repeats: false, required: false, help: (child.about).clone(), default_text: None, choices: crate::std_core_list::List_new_empty::<String>(), group: Some((key).to_string()) });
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
    if cut.is_some() {
        let mut cut_some = cut.as_ref().unwrap();
        let mut __destructured__1_: (String, String) = cut_some.clone();
        let mut __unused__2_: String = __destructured__1_.0;
        let mut tail: String = __destructured__1_.1;
        last = tail.clone();
    };
    let mut out: String = crate::std_core_string::Str_Mut_new(crate::lent::SalvoArray(vec![String::from("")]));
    let mut first: bool = true;
    for mut c in last.chars() {
        let mut lower: String = crate::std_core_string::to_lower_platform_(&format!("{}", c));
        if (!(first) && !((&lower[..] == &format!("{}", c)[..]))) {
            crate::std_core_string::Str_append_platform_(&mut out, &String::from("-"));
        };
        crate::std_core_string::Str_append_platform_(&mut out, &lower);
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
    fn __name_() -> String {
        "Hit".to_string()
    }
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
    pub errors: Vec<crate::std_args::ArgError>,
    pub help: bool,
    pub command: Option<String>,
    pub rest: Vec<String>,
    pub path: String,
}
crate::lent::lent_by_clone!([] Found);

impl crate::wire::__Wire_ for Found {
    fn __name_() -> String {
        "Found".to_string()
    }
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
    let mut tokens: Vec<crate::std_args_lex::Token> = crate::std_args_lex::lex(args);
    let mut hits: Vec<crate::std_args::Hit> = vec![];
    let mut errors: Vec<crate::std_args::ArgError> = vec![];
    let mut words: Vec<String> = vec![];
    let mut help: bool = false;
    let mut command: Option<String> = None;
    let mut failed_command: bool = false;
    let mut rest: Vec<String> = vec![];
    let mut n: i32 = crate::std_core_list::size_platform_::<crate::std_args_lex::Token>(&tokens);
    let mut i: i32 = 0i32;
    loop {
        if !((i < n)) {
            break;
        };
        let mut t: crate::std_args_lex::Token = {
            let mut __pick1_: Option<&crate::std_args_lex::Token> = { match crate::std_core_list::List_get_platform_::<_, crate::seq::Owned>(&tokens, i) { Some(__l1__) => Some(&tokens[__l1__]), None => None } };
            if __pick1_.is_some() {
                let mut __kept2_ = __pick1_.unwrap();
                (__kept2_).clone()
            } else {
                panic!("salvo: unreachable at std/args:721:40")
            }
        };
        i = i32::wrapping_add(i, 1i32);
        if matches!(t, crate::std_args_lex::Token::EndToken(_)) {
            let mut t__1_ = match &t { crate::std_args_lex::Token::EndToken(__v_) => __v_, _ => unreachable!() };
        } else if matches!(t, crate::std_args_lex::Token::WordToken(_)) {
            let mut t_wordtoken = match &t { crate::std_args_lex::Token::WordToken(__v_) => __v_, _ => unreachable!() };
            if ((!(crate::std_core_list::is_empty::<crate::std_args::CmdSpec>(&spec.commands)) && command.is_none()) && !(failed_command)) {
                if crate::std_args::has_command(spec, &t_wordtoken.value) {
                    command = Some((t_wordtoken.value).to_string());
                    loop {
                        if !((i < n)) {
                            break;
                        };
                        crate::std_core_list::add_platform_::<String>(&mut rest, {
                            let mut __pick2_: Option<&str> = { match crate::std_core_list::List_get_platform_::<_, crate::seq::Owned>(args, i) { Some(__l2__) => Some(&args[__l2__]), None => None } };
                            if __pick2_.is_some() {
                                let mut __kept3_ = __pick2_.unwrap();
                                (__kept3_).to_string()
                            } else {
                                panic!("salvo: unreachable at std/args:732:60")
                            }
                        });
                        i = i32::wrapping_add(i, 1i32);
                    }
                } else {
                    crate::std_core_list::add_platform_::<crate::std_args::ArgError>(&mut errors, crate::std_args::ArgError::UnknownCommand(crate::std_args::UnknownCommand { name: (t_wordtoken.value).to_string() }));
                    failed_command = true;
                    i = n;
                };
            } else {
                crate::std_core_list::add_platform_::<String>(&mut words, t_wordtoken.value.clone());
            };
        } else if matches!(t, crate::std_args_lex::Token::LongToken(_)) {
            let mut t_longtoken = match t { crate::std_args_lex::Token::LongToken(__v_) => __v_, _ => unreachable!() };
            if (&t_longtoken.name[..] == &String::from("help")[..]) {
                help = true;
            } else {
                let mut o: Option<crate::std_args::OptSpec> = crate::std_args::long_opt(spec, &t_longtoken.name);
                if o.is_none() {
                    crate::std_core_list::add_platform_::<crate::std_args::ArgError>(&mut errors, crate::std_args::ArgError::UnknownOption(crate::std_args::UnknownOption { option: format!("--{}", t_longtoken.name) }));
                } else if o.is_some() {
                    let mut o_some = o.as_ref().unwrap();
                    let mut flag: String = crate::std_args::long_name(&o_some.field);
                    let mut attached: Option<String> = t_longtoken.value;
                    if (!(o_some.takes_value) && attached.is_none()) {
                        crate::std_core_list::add_platform_::<crate::std_args::Hit>(&mut hits, crate::std_args::Hit { field: (o_some.field).to_string(), value: String::from("") });
                    } else if !(o_some.takes_value) {
                        crate::std_core_list::add_platform_::<crate::std_args::ArgError>(&mut errors, crate::std_args::ArgError::Invalid(crate::std_args::Invalid { what: flag, value: if attached.is_some() {
                            let mut __kept4_ = attached.as_ref().unwrap();
                            __kept4_.to_string()
                        } else {
                            String::from("")
                        }, reason: String::from("the option takes no value") }));
                    } else if attached.is_some() {
                        let mut attached_some = attached.unwrap();
                        crate::std_core_list::add_platform_::<crate::std_args::Hit>(&mut hits, crate::std_args::Hit { field: (o_some.field).to_string(), value: attached_some });
                    } else {
                        let mut v: Option<String> = crate::std_args::word_at(&tokens, i);
                        if v.is_none() {
                            crate::std_core_list::add_platform_::<crate::std_args::ArgError>(&mut errors, crate::std_args::ArgError::MissingValue(crate::std_args::MissingValue { option: flag }));
                        } else if v.is_some() {
                            let mut v_some = v.unwrap();
                            crate::std_core_list::add_platform_::<crate::std_args::Hit>(&mut hits, crate::std_args::Hit { field: (o_some.field).to_string(), value: v_some });
                            i = i32::wrapping_add(i, 1i32);
                        };
                    };
                };
            };
        } else if matches!(t, crate::std_args_lex::Token::ShortToken(_)) {
            let mut t_shorttoken = match &t { crate::std_args_lex::Token::ShortToken(__v_) => __v_, _ => unreachable!() };
            let mut letters = &t_shorttoken.letters;
            let mut k: i32 = 0i32;
            let mut len: i32 = crate::std_core_string::size_platform_(letters);
            loop {
                if !((k < len)) {
                    break;
                };
                let mut c: char = {
                    let mut __pick3_: Option<char> = crate::std_core_string::Str_char_at_platform_(letters, k);
                    if __pick3_.is_some() {
                        let mut __kept5_ = __pick3_.unwrap();
                        __kept5_
                    } else {
                        panic!("salvo: unreachable at std/args:785:52")
                    }
                };
                k = i32::wrapping_add(k, 1i32);
                if (c == 'h') {
                    help = true;
                } else {
                    let mut o: Option<crate::std_args::OptSpec> = crate::std_args::short_opt(spec, c);
                    if o.is_some() {
                        let mut os = o.as_ref().unwrap();
                        if !(os.takes_value) {
                            crate::std_core_list::add_platform_::<crate::std_args::Hit>(&mut hits, crate::std_args::Hit { field: (os.field).to_string(), value: String::from("") });
                        } else if (k < len) {
                            crate::std_core_list::add_platform_::<crate::std_args::Hit>(&mut hits, crate::std_args::Hit { field: (os.field).to_string(), value: {
                                let mut __pick4_: Option<&str> = crate::std_core_string::Str_substr_platform_(letters, k, len);
                                if __pick4_.is_some() {
                                    let mut __kept6_ = __pick4_.unwrap();
                                    (__kept6_).to_string()
                                } else {
                                    panic!("salvo: unreachable at std/args:801:109")
                                }
                            } });
                            k = len;
                        } else {
                            let mut v: Option<String> = crate::std_args::word_at(&tokens, i);
                            if v.is_some() {
                                let mut v_some2 = v.unwrap();
                                crate::std_core_list::add_platform_::<crate::std_args::Hit>(&mut hits, crate::std_args::Hit { field: (os.field).to_string(), value: v_some2 });
                                i = i32::wrapping_add(i, 1i32);
                            } else {
                                crate::std_core_list::add_platform_::<crate::std_args::ArgError>(&mut errors, crate::std_args::ArgError::MissingValue(crate::std_args::MissingValue { option: format!("-{}", c) }));
                            };
                        };
                    } else {
                        crate::std_core_list::add_platform_::<crate::std_args::ArgError>(&mut errors, crate::std_args::ArgError::UnknownOption(crate::std_args::UnknownOption { option: format!("-{}", c) }));
                    };
                };
            }
        } else {
            panic!("salvo: unhandled union arm at std/args:723:9");
        };
    }
    for mut o in spec.opts.iter() {
        let mut flag: String = crate::std_args::long_name(&o.field);
        let mut count: i32 = 0i32;
        for mut h in hits.iter() {
            if (&h.field[..] == &o.field[..]) {
                count = i32::wrapping_add(count, 1i32);
                if (!(crate::std_core_list::is_empty::<String>(&o.choices)) && !(crate::std_core_list::contains::<String>(&o.choices, &h.value, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..])))) {
                    crate::std_core_list::add_platform_::<crate::std_args::ArgError>(&mut errors, crate::std_args::ArgError::Invalid(crate::std_args::Invalid { what: (flag).to_string(), value: (h.value).to_string(), reason: format!("expected one of {}", crate::std_core_string::join_platform_(&o.choices, &String::from(", "))) }));
                };
            };
        }
        if ((count > 1i32) && !(o.repeats)) {
            crate::std_core_list::add_platform_::<crate::std_args::ArgError>(&mut errors, crate::std_args::ArgError::Repeated(crate::std_args::Repeated { option: (flag).to_string() }));
        };
        if ((count == 0i32) && o.required) {
            let mut why: Option<String> = crate::std_args::unmet_group(spec, &hits, (&o.group).as_deref());
            if why.is_some() {
                let mut why_str = why.unwrap();
                crate::std_core_list::add_platform_::<crate::std_args::ArgError>(&mut errors, crate::std_args::ArgError::Requires(crate::std_args::Requires { option: why_str, needs: (flag).to_string() }));
            } else if crate::std_args::live(spec, &hits, (&o.group).as_deref()) {
                crate::std_core_list::add_platform_::<crate::std_args::ArgError>(&mut errors, crate::std_args::ArgError::Missing(crate::std_args::Missing { what: (flag).to_string() }));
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
                    if here.is_some() {
                        let mut here_some = here.unwrap();
                        if first.is_some() {
                            let mut first_some = first.as_ref().unwrap();
                            crate::std_core_list::add_platform_::<crate::std_args::ArgError>(&mut errors, crate::std_args::ArgError::Conflict(crate::std_args::Conflict { option: here_some, other: (first_some).to_string() }));
                        } else {
                            first = Some((here_some).to_string());
                        };
                    };
                };
            }
            if (first.is_none() && g.required) {
                crate::std_core_list::add_platform_::<crate::std_args::ArgError>(&mut errors, crate::std_args::ArgError::MissingOne(crate::std_args::MissingOne { options: names }));
            };
        };
    }
    let mut w: i32 = 0i32;
    let mut nw: i32 = crate::std_core_list::size_platform_::<String>(&words);
    for mut a in spec.args.iter() {
        if a.many {
            if ((w == nw) && a.required) {
                crate::std_core_list::add_platform_::<crate::std_args::ArgError>(&mut errors, crate::std_args::ArgError::Missing(crate::std_args::Missing { what: crate::std_args::arg_name(&a.field) }));
            };
            loop {
                if !((w < nw)) {
                    break;
                };
                crate::std_core_list::add_platform_::<crate::std_args::Hit>(&mut hits, crate::std_args::Hit { field: (a.field).to_string(), value: {
                    let mut __pick5_: Option<&str> = { match crate::std_core_list::List_get_platform_::<_, crate::seq::Owned>(&words, w) { Some(__l3__) => Some(&words[__l3__]), None => None } };
                    if __pick5_.is_some() {
                        let mut __kept7_ = __pick5_.unwrap();
                        (__kept7_).to_string()
                    } else {
                        panic!("salvo: unreachable at std/args:892:84")
                    }
                } });
                w = i32::wrapping_add(w, 1i32);
            }
        } else {
            if (w < nw) {
                crate::std_core_list::add_platform_::<crate::std_args::Hit>(&mut hits, crate::std_args::Hit { field: (a.field).to_string(), value: {
                    let mut __pick6_: Option<&str> = { match crate::std_core_list::List_get_platform_::<_, crate::seq::Owned>(&words, w) { Some(__l4__) => Some(&words[__l4__]), None => None } };
                    if __pick6_.is_some() {
                        let mut __kept8_ = __pick6_.unwrap();
                        (__kept8_).to_string()
                    } else {
                        panic!("salvo: unreachable at std/args:898:88")
                    }
                } });
                w = i32::wrapping_add(w, 1i32);
            } else if a.required {
                crate::std_core_list::add_platform_::<crate::std_args::ArgError>(&mut errors, crate::std_args::ArgError::Missing(crate::std_args::Missing { what: crate::std_args::arg_name(&a.field) }));
            } else {
            };
        };
    }
    loop {
        if !((w < nw)) {
            break;
        };
        crate::std_core_list::add_platform_::<crate::std_args::ArgError>(&mut errors, crate::std_args::ArgError::Unexpected(crate::std_args::Unexpected { value: {
            let mut __pick7_: Option<&str> = { match crate::std_core_list::List_get_platform_::<_, crate::seq::Owned>(&words, w) { Some(__l5__) => Some(&words[__l5__]), None => None } };
            if __pick7_.is_some() {
                let mut __kept9_ = __pick7_.unwrap();
                (__kept9_).to_string()
            } else {
                panic!("salvo: unreachable at std/args:909:63")
            }
        } }));
        w = i32::wrapping_add(w, 1i32);
    }
    if (((!(crate::std_core_list::is_empty::<crate::std_args::CmdSpec>(&spec.commands)) && command.is_none()) && !(failed_command)) && spec.command_required) {
        crate::std_core_list::add_platform_::<crate::std_args::ArgError>(&mut errors, crate::std_args::ArgError::Missing(crate::std_args::Missing { what: String::from("<command>") }));
    };
    return crate::std_args::Found { hits: hits, errors: errors, help: help, command: command, rest: rest, path: (spec.name).to_string() };
}

pub fn parent_key(key: &str) -> Option<String> {
    let mut cut: Option<(String, String)> = crate::std_core_string::split_last(key, &String::from("/"));
    if cut.is_none() {
        return None;
    };
    let mut cut_some2 = cut.unwrap();
    let mut __destructured__1_: (String, String) = cut_some2;
    let mut parent: String = __destructured__1_.0;
    let mut __unused__2_: String = __destructured__1_.1;
    return Some(parent);
}

pub fn parent_is(key: &str, parent: &str) -> bool {
    let mut p: Option<String> = crate::std_args::parent_key(key);
    if p.is_none() {
        return false;
    };
    let mut p_some = p.as_ref().unwrap();
    return (&p_some[..] == &parent[..]);
}

pub fn in_group(mut group: Option<&str>, key: &str) -> bool {
    if group.is_none() {
        return false;
    };
    let mut group_some = group.unwrap();
    return (&group_some[..] == &key[..]);
}

pub fn given_in(spec: &crate::std_args::Spec, hits: &Vec<crate::std_args::Hit>, key: &str) -> Option<String> {
    for mut h in hits.iter() {
        for mut o in spec.opts.iter() {
            if ((&o.field[..] == &h.field[..]) && o.group.is_some()) {
                let mut og = o.group.as_ref().unwrap();
                let mut g: String = (og).to_string();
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
        if !(k.is_some()) {
            break;
        };
        let mut k_some = k.as_ref().unwrap();
        let mut here: String = (k_some).to_string();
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
        if !(k.is_some()) {
            break;
        };
        let mut k_some2 = k.as_ref().unwrap();
        let mut here: String = (k_some2).to_string();
        for mut g in spec.groups.iter() {
            if ((&g.key[..] == &here[..]) && ((&g.kind[..] == &String::from("together")[..]) || (&g.kind[..] == &String::from("arm")[..]))) {
                let mut why: Option<String> = crate::std_args::given_in(spec, hits, &here);
                if (!(why.is_none()) && crate::std_args::live(spec, hits, (&(crate::std_args::parent_key(&here))).as_deref())) {
                    let mut why__1_ = why.unwrap();
                    return Some(why__1_);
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
    let mut c_some = c.unwrap();
    return (&c_some[..] == &name[..]);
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

pub fn word_at(tokens: &Vec<crate::std_args_lex::Token>, mut i: i32) -> Option<String> {
    let mut t: Option<&crate::std_args_lex::Token> = { match crate::std_core_list::List_get_platform_::<_, crate::seq::Owned>(tokens, i) { Some(__l1__) => Some(&tokens[__l1__]), None => None } };
    if t.is_none() {
        return None;
    };
    let mut t_some = t.unwrap();
    let mut w: crate::std_args_lex::Token = (t_some).clone();
    if matches!(w, crate::std_args_lex::Token::WordToken(_)) {
        let mut w_wordtoken = match &w { crate::std_args_lex::Token::WordToken(__v_) => __v_, _ => unreachable!() };
        return Some(w_wordtoken.value.clone());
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
    let mut out: String = crate::std_core_string::Str_Mut_new(crate::lent::SalvoArray(vec![format!("Usage: {}", spec.name)]));
    if !(crate::std_core_list::is_empty::<crate::std_args::OptSpec>(&spec.opts)) {
        crate::std_core_string::Str_append_platform_(&mut out, &String::from(" [OPTIONS]"));
    };
    let mut none: Vec<crate::std_args::Hit> = crate::std_core_list::List_new_empty::<crate::std_args::Hit>();
    for mut o in spec.opts.iter() {
        if (o.required && crate::std_args::live(spec, &none, (&o.group).as_deref())) {
            crate::std_core_string::Str_append_platform_(&mut out, &format!(" {} <{}>", crate::std_args::long_name(&o.field), crate::std_args::value_name(&o.field)));
        };
    }
    for mut a in spec.args.iter() {
        let mut name: String = crate::std_args::arg_name(&a.field);
        let mut shown: String = if a.many {
            format!("{}...", name)
        } else {
            name.clone()
        };
        crate::std_core_string::Str_append_platform_(&mut out, &if a.required {
            format!(" {}", shown)
        } else {
            format!(" [{}]", shown)
        });
    }
    if !(crate::std_core_list::is_empty::<crate::std_args::CmdSpec>(&spec.commands)) {
        crate::std_core_string::Str_append_platform_(&mut out, &if spec.command_required {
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
    let mut out: String = crate::std_core_string::Str_Mut_new(crate::lent::SalvoArray(vec![String::from("")]));
    if spec.about.is_some() {
        let mut about = spec.about.as_ref().unwrap();
        crate::std_core_string::Str_append_platform_(&mut out, &format!("{}\n\n", about));
    };
    crate::std_core_string::Str_append_platform_(&mut out, &format!("{}\n", crate::std_args::usage(spec)));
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
        let mut left: String = crate::std_core_string::Str_Mut_new(crate::lent::SalvoArray(vec![if o.short.is_some() {
            let mut c = o.short.unwrap();
            format!("-{}, ", c)
        } else {
            String::from("    ")
        }]));
        crate::std_core_string::Str_append_platform_(&mut left, &crate::std_args::long_name(&o.field));
        if o.takes_value {
            crate::std_core_string::Str_append_platform_(&mut left, &format!(" <{}>", crate::std_args::value_name(&o.field)));
        };
        crate::std_core_list::add_platform_::<String>(&mut lefts, (left).clone());
        let mut right: String = crate::std_core_string::Str_Mut_new(crate::lent::SalvoArray(vec![crate::std_args::one_line((&o.help).as_deref())]));
        if !(crate::std_core_list::is_empty::<String>(&o.choices)) {
            crate::std_core_string::Str_append_platform_(&mut right, &format!(" [possible values: {}]", crate::std_core_string::join_platform_(&o.choices, &String::from(", "))));
        };
        if o.default_text.is_some() {
            let mut d = o.default_text.as_ref().unwrap();
            crate::std_core_string::Str_append_platform_(&mut right, &format!(" [default: {}]", d));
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
        crate::std_core_string::Str_append_platform_(&mut out, &String::from("\nArguments:\n"));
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
        crate::std_core_string::Str_append_platform_(&mut out, &String::from("\nCommands:\n"));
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
    crate::std_core_string::Str_append_platform_(&mut out, &String::from("\nOptions:\n"));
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
        crate::std_core_string::Str_append_platform_(&mut out, &format!("\n{}:\n", heading));
        crate::std_args::help_rows(&mut out, &lefts, &rights, &these, width);
    }
    return out;
}

pub fn one_line(mut text: Option<&str>) -> String {
    if text.is_none() {
        return String::from("");
    };
    let mut text_some = text.unwrap();
    return crate::std_core_string::replace_platform_(text_some, &String::from("\n"), &String::from(" "));
}

pub fn help_rows(out: &mut String, lefts: &Vec<String>, rights: &Vec<String>, rows: &Vec<i32>, mut width: i32) {
    for mut i in rows.iter().copied() {
        let mut l: &str = {
            let mut __pick8_: Option<&str> = { match crate::std_core_list::List_get_platform_::<_, crate::seq::Owned>(lefts, i) { Some(__l1__) => Some(&lefts[__l1__]), None => None } };
            if __pick8_.is_some() {
                let mut __kept10_ = __pick8_.unwrap();
                __kept10_
            } else {
                panic!("salvo: unreachable at std/args:1353:34")
            }
        };
        let mut r: &str = {
            let mut __pick9_: Option<&str> = { match crate::std_core_list::List_get_platform_::<_, crate::seq::Owned>(rights, i) { Some(__l2__) => Some(&rights[__l2__]), None => None } };
            if __pick9_.is_some() {
                let mut __kept11_ = __pick9_.unwrap();
                __kept11_
            } else {
                panic!("salvo: unreachable at std/args:1354:35")
            }
        };
        if crate::std_core_string::is_empty(r) {
            crate::std_core_string::Str_append_platform_(&mut *out, &format!("  {}\n", l));
        } else {
            crate::std_core_string::Str_append_platform_(&mut *out, &format!("  {}{}  {}\n", l, crate::std_core_string::repeat(&String::from(" "), i32::wrapping_sub(width, crate::std_core_string::size_platform_(l))), r));
        };
    }
}

pub fn section(spec: &crate::std_args::Spec, mut group: Option<&str>) -> String {
    if group.is_none() {
        return String::from("");
    };
    let mut group_some2 = group.unwrap();
    let mut top: String = (group_some2).to_string();
    let mut cut: Option<(String, String)> = crate::std_core_string::split_once(&top, &String::from("/"));
    if cut.is_some() {
        let mut cut_some3 = cut.as_ref().unwrap();
        let mut __destructured__1_: (String, String) = cut_some3.clone();
        let mut head: String = __destructured__1_.0;
        let mut __unused__2_: String = __destructured__1_.1;
        top = head.clone();
    };
    for mut g in spec.groups.iter() {
        if ((&g.key[..] == &top[..]) && !(g.heading.is_none())) {
            let mut __narrowed__3_ = g.heading.as_ref().unwrap();
            return crate::std_core_string::trim_suffix_platform_(&crate::std_args::one_line(Some(__narrowed__3_)), &String::from("."));
        };
    }
    return String::from("");
}

pub fn parse_args<T: crate::lent::Own>(args: &Vec<String>, arg_spec: &mut dyn FnMut() -> crate::std_args::Spec, from_found: &mut dyn FnMut(&crate::std_args::Found) -> crate::std_core_result::Result<T, Vec<crate::std_args::ArgError>>) -> crate::std_core_result::Result<T, Vec<crate::std_args::ArgError>> {
    return (crate::std_args::parse_named::<T>(args, None, &mut *arg_spec, &mut *from_found)).returned_("returned\u{1f}std/args:1626:5\u{1f}std/args/parse_args");
}

pub fn parse_named<T: crate::lent::Own>(args: &Vec<String>, mut prefix: Option<String>, arg_spec: &mut dyn FnMut() -> crate::std_args::Spec, from_found: &mut dyn FnMut(&crate::std_args::Found) -> crate::std_core_result::Result<T, Vec<crate::std_args::ArgError>>) -> crate::std_core_result::Result<T, Vec<crate::std_args::ArgError>> {
    let mut base: crate::std_args::Spec = arg_spec();
    crate::std_args::check_spec(&base);
    let mut spec: crate::std_args::Spec = if prefix.is_some() {
        let mut p = prefix.as_ref().unwrap();
        {
            let mut __part__1_: String = format!("{} {}", p, base.name);
            let mut __spread__2_: crate::std_args::Spec = base;
            crate::std_args::Spec { name: __part__1_, about: __spread__2_.about, opts: __spread__2_.opts, args: __spread__2_.args, groups: __spread__2_.groups, commands: __spread__2_.commands, command_required: __spread__2_.command_required, command_fields: __spread__2_.command_fields }
        }
    } else {
        base.clone()
    };
    let mut found: crate::std_args::Found = crate::std_args::scan(&spec, args);
    if found.help {
        let mut help: crate::std_args::ArgError = crate::std_args::ArgError::HelpRequested(crate::std_args::HelpRequested { text: crate::std_args::help_text(&spec) });
        return (crate::std_core_result::Result::Err(crate::std_core_list::List_new::<crate::std_args::ArgError>(help, crate::lent::SalvoArray(vec![])), crate::trace::Trace::none())).returned_("returned\u{1f}std/args:1671:9\u{1f}std/args/parse_named");
    };
    let mut r: crate::std_core_result::Result<T, Vec<crate::std_args::ArgError>> = from_found(&found);
    if matches!(r, crate::std_core_result::Result::Err(_, ..)) {
        let mut r_err = match &r { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        for mut e in r_err.iter() {
            let mut one: crate::std_args::ArgError = (e).clone();
            if matches!(one, crate::std_args::ArgError::HelpRequested(_)) {
                let mut one__3_ = match &one { crate::std_args::ArgError::HelpRequested(__v_) => __v_, _ => unreachable!() };
                let mut help: crate::std_args::ArgError = (e).clone();
                return (crate::std_core_result::Result::Err(crate::std_core_list::List_new::<crate::std_args::ArgError>(help, crate::lent::SalvoArray(vec![])), crate::trace::Trace::none())).returned_("returned\u{1f}std/args:1680:17\u{1f}std/args/parse_named");
            };
        }
    };
    return (r).returned_("returned\u{1f}std/args:1684:5\u{1f}std/args/parse_named");
}

pub fn args_or_exit<T: crate::lent::Own>(console_: &crate::std_core_console::Console, process_: &crate::std_process::Process, args: &Vec<String>, arg_spec: &mut dyn FnMut() -> crate::std_args::Spec, from_found: &mut dyn FnMut(&crate::std_args::Found) -> crate::std_core_result::Result<T, Vec<crate::std_args::ArgError>>) -> T {
    let mut parsed: crate::std_core_result::Result<T, Vec<crate::std_args::ArgError>> = crate::std_args::parse_args::<T>(args, &mut *arg_spec, &mut *from_found);
    return if matches!(parsed, crate::std_core_result::Result::Ok(_)) {
        let mut parsed_ok = match parsed { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        return parsed_ok;
    } else if matches!(parsed, crate::std_core_result::Result::Err(_, ..)) {
        let mut parsed_err = match &parsed { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        { crate::std_args::exit_with::<T>(console_, process_, parsed_err, &mut *arg_spec, &mut *from_found); unreachable!() }
    } else {
        panic!("salvo: unhandled union arm at std/args:1732:5");
    };
}

pub fn parse_valid<T: crate::lent::Own, V: crate::lent::Own>(args: &Vec<String>, validate: &mut dyn FnMut(T) -> std::ops::ControlFlow<crate::trace::Thrown<crate::std_args::ArgError>, V>, arg_spec: &mut dyn FnMut() -> crate::std_args::Spec, from_found: &mut dyn FnMut(&crate::std_args::Found) -> crate::std_core_result::Result<T, Vec<crate::std_args::ArgError>>) -> crate::std_core_result::Result<V, Vec<crate::std_args::ArgError>> {
    let mut parsed: crate::std_core_result::Result<T, Vec<crate::std_args::ArgError>> = crate::std_args::parse_args::<T>(args, &mut *arg_spec, &mut *from_found);
    return if matches!(parsed, crate::std_core_result::Result::Err(_, ..)) {
        let __trace3_: crate::trace::Trace = (parsed).__trace_();
        let mut parsed__1_ = match parsed { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        return ((crate::std_core_result::Result::Err(parsed__1_, crate::trace::Trace::none())).with_trace_(__trace3_.clone())).returned_("returned\u{1f}std/args:1806:13\u{1f}std/args/parse_valid");
    } else if matches!(parsed, crate::std_core_result::Result::Ok(_)) {
        let mut parsed_ok2 = match parsed { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        let mut checked: crate::std_core_result::Result<V, crate::std_args::ArgError> = ('try1_: {
            crate::std_core_result::Result::Ok((match validate(parsed_ok2) { std::ops::ControlFlow::Continue(__v_) => __v_, std::ops::ControlFlow::Break(__m_) => { let __m_: crate::trace::Thrown<crate::std_args::ArgError> = __m_; { let __t_ = crate::trace::Thrown { msg: __m_.msg, trace: __m_.trace.push("called\u{1f}std/args:1810:17\u{1f}std/args/parse_valid") }; break 'try1_ crate::std_core_result::Result::Err(__t_.msg, __t_.trace.push("caught\u{1f}std/args:1809:27\u{1f}std/args/parse_valid")) } } }))
        });
        if matches!(checked, crate::std_core_result::Result::Ok(_)) {
            let mut checked_ok = match checked { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
            return (crate::std_core_result::Result::Ok(checked_ok)).returned_("returned\u{1f}std/args:1814:21\u{1f}std/args/parse_valid");
        } else if matches!(checked, crate::std_core_result::Result::Err(_, ..)) {
            let mut checked_err = match checked { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
            let mut e: crate::std_args::ArgError = checked_err;
            return (crate::std_core_result::Result::Err(crate::std_core_list::List_new::<crate::std_args::ArgError>(e, crate::lent::SalvoArray(vec![])), crate::trace::Trace::none())).returned_("returned\u{1f}std/args:1818:21\u{1f}std/args/parse_valid");
        } else {
            panic!("salvo: unhandled union arm at std/args:1812:13");
        }
    } else {
        panic!("salvo: unhandled union arm at std/args:1804:5");
    };
}

pub fn valid_args_or_exit<T: crate::lent::Own, V: crate::lent::Own>(console_: &crate::std_core_console::Console, process_: &crate::std_process::Process, args: &Vec<String>, validate: &mut dyn FnMut(T) -> std::ops::ControlFlow<crate::trace::Thrown<crate::std_args::ArgError>, V>, arg_spec: &mut dyn FnMut() -> crate::std_args::Spec, from_found: &mut dyn FnMut(&crate::std_args::Found) -> crate::std_core_result::Result<T, Vec<crate::std_args::ArgError>>) -> V {
    let mut parsed: crate::std_core_result::Result<V, Vec<crate::std_args::ArgError>> = crate::std_args::parse_valid::<T, V>(args, &mut *validate, &mut *arg_spec, &mut *from_found);
    return if matches!(parsed, crate::std_core_result::Result::Ok(_)) {
        let mut parsed_ok3 = match parsed { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        return parsed_ok3;
    } else if matches!(parsed, crate::std_core_result::Result::Err(_, ..)) {
        let mut parsed_err2 = match &parsed { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        { crate::std_args::exit_with::<T>(console_, process_, parsed_err2, &mut *arg_spec, &mut *from_found); unreachable!() }
    } else {
        panic!("salvo: unhandled union arm at std/args:1869:5");
    };
}

pub fn exit_with<T: crate::lent::Own>(console_: &crate::std_core_console::Console, process_: &crate::std_process::Process, errors: &Vec<crate::std_args::ArgError>, arg_spec: &mut dyn FnMut() -> crate::std_args::Spec, from_found: &mut dyn FnMut(&crate::std_args::Found) -> crate::std_core_result::Result<T, Vec<crate::std_args::ArgError>>) {
    for mut e in errors.iter() {
        let mut one: crate::std_args::ArgError = (e).clone();
        if matches!(one, crate::std_args::ArgError::HelpRequested(_)) {
            let mut one_helprequested = match &one { crate::std_args::ArgError::HelpRequested(__v_) => __v_, _ => unreachable!() };
            console_.print(&one_helprequested.text);
            process_.exit(0i32);
        };
    }
    for mut e in errors.iter() {
        console_.printerr(&format!("error: {}\n", crate::std_args::message(&(e).clone())));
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
            panic!("salvo: {} at std/args:1911:13", format!("two options of `{}` are spelled `{}`", spec.name, crate::std_args::long_name(&o.field)));
        };
        crate::std_core_list::add_platform_::<String>(&mut fields, (o.field).to_string());
        if (&o.field[..] == &String::from("help")[..]) {
            panic!("salvo: {} at std/args:1915:13", format!("`--help` is the parser's own: name the field of `{}` something else", spec.name));
        };
        let mut s = &o.short;
        if s.is_some() {
            let mut s_some = s.unwrap();
            if (s_some == 'h') {
                panic!("salvo: {} at std/args:1920:17", format!("`Short('h')` on `{}` takes help's short name", o.field));
            };
            if crate::std_core_list::contains::<char>(&shorts, s_some, &mut |__a0_: char, __a1_: char| ((__a0_) == (__a1_))) {
                panic!("salvo: {} at std/args:1923:17", format!("two options of `{}` have the short name `-{}`", spec.name, s_some));
            };
            crate::std_core_list::add_platform_::<char>(&mut shorts, s_some);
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
                panic!("salvo: {} at std/args:1941:17", format!("every option of `{}` is optional, so nothing chooses that arm: make one required", g.key));
            };
        };
    }
    if (!(crate::std_core_list::is_empty::<crate::std_args::CmdSpec>(&spec.commands)) && !(crate::std_core_list::is_empty::<crate::std_args::ArgSpec>(&spec.args))) {
        panic!("salvo: {} at std/args:1947:9", format!("`{}` takes a sub-command and positionals: whether a word is one or the other would depend on its spelling", spec.name));
    };
    if (spec.command_fields > 1i32) {
        panic!("salvo: {} at std/args:1950:9", format!("`{}` has more than one `Subcommand` field", spec.name));
    };
    let mut names: Vec<String> = vec![];
    for mut c in spec.commands.iter() {
        if crate::std_core_list::contains::<String>(&names, &c.name, &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..])) {
            panic!("salvo: {} at std/args:1955:13", format!("two sub-commands of `{}` are named `{}`", spec.name, c.name));
        };
        crate::std_core_list::add_platform_::<String>(&mut names, (c.name).to_string());
    }
    let mut optional: bool = false;
    let mut many: bool = false;
    for mut a in spec.args.iter() {
        if many {
            panic!("salvo: {} at std/args:1963:13", format!("positional `{}` follows one that takes every remaining word", a.field));
        };
        if (a.required && optional) {
            panic!("salvo: {} at std/args:1966:13", format!("required positional `{}` follows an optional one", a.field));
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
    if s.is_some() {
        let mut s_some = s.as_ref().unwrap();
        let mut v: Option<B> = from_str(s_some);
        if v.is_some() {
            let mut v_some3 = v.unwrap();
            let mut q: Option<Q> = refine(v_some3);
            if q.is_some() {
                let mut q_some = q.unwrap();
                return q_some;
            };
        };
        panic!("salvo: {} at std/args:2007:9", format!("`{}`'s value was checked", field));
    };
    if default.is_some() {
        let mut default_some = default.unwrap();
        return default_some;
    };
    return panic!("salvo: {} at std/args:2012:5", format!("`{}` was checked as required", field));
}

pub fn read_optional<E: crate::lent::Own>(found: &crate::std_args::Found, field: &str, from_str: &mut dyn FnMut(&str) -> Option<E>) -> Option<E> {
    let mut s: Option<String> = crate::std_args::value_of(found, field);
    if s.is_some() {
        let mut s_some = s.as_ref().unwrap();
        return from_str(s_some);
    };
    return None;
}

pub fn read_all<E: crate::lent::Own>(found: &crate::std_args::Found, field: &str, from_str: &mut dyn FnMut(&str) -> Option<E>) -> Vec<E> {
    let mut out: Vec<E> = vec![];
    for mut s in crate::std_args::values_of(found, field).into_iter() {
        let mut v: Option<E> = from_str(&(s).to_string());
        if v.is_some() {
            let mut v_some4 = v.unwrap();
            crate::std_core_list::add_platform_::<E>(&mut out, v_some4);
        };
    }
    return out;
}

pub fn check_value<'i_, B: crate::lent::Own + 'i_>(errors: &mut Vec<crate::std_args::ArgError>, found: &crate::std_args::Found, field: &str, shown: &str, what: &str, test: &'i_ mut dyn FnMut(crate::lent::Ref<'_, B>) -> Option<String>, from_str: &mut dyn FnMut(&str) -> Option<B>) {
    for mut s in crate::std_args::values_of(found, field).into_iter() {
        let mut v: Option<B> = from_str(&(s).to_string());
        if v.is_none() {
            crate::std_core_list::add_platform_::<crate::std_args::ArgError>(&mut *errors, crate::std_args::ArgError::Invalid(crate::std_args::Invalid { what: (shown).to_string(), value: (s).to_string(), reason: format!("expected {}", what) }));
        } else if v.is_some() {
            let mut v_some5 = v.as_ref().unwrap();
            let mut why: Option<String> = test(crate::lent::LentAt::lend(&*v_some5));
            if why.is_some() {
                let mut why_some = why.unwrap();
                crate::std_core_list::add_platform_::<crate::std_args::ArgError>(&mut *errors, crate::std_args::ArgError::Invalid(crate::std_args::Invalid { what: (shown).to_string(), value: (s).to_string(), reason: why_some }));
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

pub fn group_errors<C: crate::lent::Own>(errors: &mut Vec<crate::std_args::ArgError>, mut r: crate::std_core_result::Result<C, Vec<crate::std_args::ArgError>>, mut skip: i32) {
    if matches!(r, crate::std_core_result::Result::Err(_, ..)) {
        let mut r_err2 = match &r { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        let mut i: i32 = 0i32;
        for mut e in r_err2.iter() {
            if (i >= skip) {
                crate::std_core_list::add_platform_::<crate::std_args::ArgError>(&mut *errors, (e).clone());
            };
            i = i32::wrapping_add(i, 1i32);
        }
    };
}

pub fn built<C: crate::lent::Own>(mut r: crate::std_core_result::Result<C, Vec<crate::std_args::ArgError>>) -> C {
    return if matches!(r, crate::std_core_result::Result::Ok(_)) {
        let mut r_ok = match r { crate::std_core_result::Result::Ok(__v_) => __v_, _ => unreachable!() };
        return r_ok;
    } else if matches!(r, crate::std_core_result::Result::Err(_, ..)) {
        let mut r__1_ = match &r { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
        panic!("salvo: a group failed after its checks passed at std/args:2106:13")
    } else {
        panic!("salvo: unhandled union arm at std/args:2101:5");
    };
}
