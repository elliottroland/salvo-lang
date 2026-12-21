use crate::std_core_string::Int_from_str;
use crate::std_core_string::Str_Mut_new;
use crate::std_core_string::Str_append_platform_;
use crate::std_core_list::add_platform_;
use crate::std_core_string::repeat;
use crate::std_core_string::size_platform_;


#[derive(Clone, Debug, PartialEq)]
pub struct ErrorTraceElementKind_Thrown_ {
}
crate::lent::lent_by_clone!([] ErrorTraceElementKind_Thrown_);

impl crate::wire::__Wire_ for ErrorTraceElementKind_Thrown_ {
    fn __name_() -> String {
        "Thrown".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ErrorTraceElementKind_Called_ {
}
crate::lent::lent_by_clone!([] ErrorTraceElementKind_Called_);

impl crate::wire::__Wire_ for ErrorTraceElementKind_Called_ {
    fn __name_() -> String {
        "Called".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ErrorTraceElementKind_Caught_ {
}
crate::lent::lent_by_clone!([] ErrorTraceElementKind_Caught_);

impl crate::wire::__Wire_ for ErrorTraceElementKind_Caught_ {
    fn __name_() -> String {
        "Caught".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ErrorTraceElementKind_Rethrown_ {
}
crate::lent::lent_by_clone!([] ErrorTraceElementKind_Rethrown_);

impl crate::wire::__Wire_ for ErrorTraceElementKind_Rethrown_ {
    fn __name_() -> String {
        "Rethrown".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ErrorTraceElementKind_Returned_ {
}
crate::lent::lent_by_clone!([] ErrorTraceElementKind_Returned_);

impl crate::wire::__Wire_ for ErrorTraceElementKind_Returned_ {
    fn __name_() -> String {
        "Returned".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ErrorTraceElementKind {
    Thrown(crate::std_throw::ErrorTraceElementKind_Thrown_),
    Called(crate::std_throw::ErrorTraceElementKind_Called_),
    Caught(crate::std_throw::ErrorTraceElementKind_Caught_),
    Rethrown(crate::std_throw::ErrorTraceElementKind_Rethrown_),
    Returned(crate::std_throw::ErrorTraceElementKind_Returned_),
}
crate::lent::lent_by_clone!([] ErrorTraceElementKind);

impl crate::wire::__Wire_ for ErrorTraceElementKind {
    fn __arm_(&self) -> Option<String> {
        Some(match self {
            ErrorTraceElementKind::Thrown(_) => "Thrown",
            ErrorTraceElementKind::Called(_) => "Called",
            ErrorTraceElementKind::Caught(_) => "Caught",
            ErrorTraceElementKind::Rethrown(_) => "Rethrown",
            ErrorTraceElementKind::Returned(_) => "Returned",
        }.to_string())
    }
    fn __name_() -> String {
        "ErrorTraceElementKind".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            ErrorTraceElementKind::Thrown(v) => {
                crate::wire::__enc_name_("Thrown", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            ErrorTraceElementKind::Called(v) => {
                crate::wire::__enc_name_("Called", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            ErrorTraceElementKind::Caught(v) => {
                crate::wire::__enc_name_("Caught", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            ErrorTraceElementKind::Rethrown(v) => {
                crate::wire::__enc_name_("Rethrown", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            ErrorTraceElementKind::Returned(v) => {
                crate::wire::__enc_name_("Returned", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "Thrown" => Some(ErrorTraceElementKind::Thrown(crate::wire::__Wire_::__dec_(r)?)),
            "Called" => Some(ErrorTraceElementKind::Called(crate::wire::__Wire_::__dec_(r)?)),
            "Caught" => Some(ErrorTraceElementKind::Caught(crate::wire::__Wire_::__dec_(r)?)),
            "Rethrown" => Some(ErrorTraceElementKind::Rethrown(crate::wire::__Wire_::__dec_(r)?)),
            "Returned" => Some(ErrorTraceElementKind::Returned(crate::wire::__Wire_::__dec_(r)?)),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ErrorTraceElement {
    pub kind: crate::std_throw::ErrorTraceElementKind,
    pub at: String,
    pub function: String,
}
crate::lent::lent_by_clone!([] ErrorTraceElement);

impl crate::wire::__Wire_ for ErrorTraceElement {
    fn __name_() -> String {
        "ErrorTraceElement".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.kind, out);
        crate::wire::__Wire_::__enc_(&self.at, out);
        crate::wire::__Wire_::__enc_(&self.function, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            kind: crate::wire::__Wire_::__dec_(r)?,
            at: crate::wire::__Wire_::__dec_(r)?,
            function: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ErrorTraceRec_ {
    pub elements: Vec<crate::std_throw::ErrorTraceElement>,
    pub omitted: i32,
    pub cause: Option<crate::std_throw::ErrorTrace>,
    pub causes_omitted: i32,
}
pub type ErrorTrace = Box<ErrorTraceRec_>;

impl Drop for ErrorTraceRec_ {
    fn drop(&mut self) {
        let mut stack: Vec<ErrorTrace> = Vec::new();
        if let Some(c) = self.cause.take() { stack.push(c); }
        while let Some(mut n) = stack.pop() {
            if let Some(c) = n.cause.take() { stack.push(c); }
        }
    }
}
crate::lent::lent_by_clone!([] ErrorTrace);

impl crate::wire::__Wire_ for ErrorTraceRec_ {
    fn __name_() -> String {
        "ErrorTrace".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.elements, out);
        crate::wire::__Wire_::__enc_(&self.omitted, out);
        crate::wire::__Wire_::__enc_(&self.cause, out);
        crate::wire::__Wire_::__enc_(&self.causes_omitted, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            elements: crate::wire::__Wire_::__dec_(r)?,
            omitted: crate::wire::__Wire_::__dec_(r)?,
            cause: crate::wire::__Wire_::__dec_(r)?,
            causes_omitted: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

impl crate::wire::__Wire_ for Box<ErrorTraceRec_> {
    fn __name_() -> String {
        <ErrorTraceRec_ as crate::wire::__Wire_>::__name_()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&**self, out)
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Box::new(<ErrorTraceRec_ as crate::wire::__Wire_>::__dec_(r)?))
    }
}

pub fn error_trace_of_parts(mut parts: Option<Vec<String>>) -> Option<crate::std_throw::ErrorTrace> {
    let mut all: Vec<String> = if parts.is_some() {
        let mut __kept1_ = parts.as_ref().unwrap();
        __kept1_.clone()
    } else {
        return None;
    };
    let mut built: Option<crate::std_throw::ErrorTrace> = None;
    let mut elements: Vec<crate::std_throw::ErrorTraceElement> = vec![];
    let mut omitted: i32 = 0i32;
    let mut causes_omitted: i32 = 0i32;
    let mut in_section: bool = false;
    let mut next: i32 = 0i32;
    let mut kind: crate::std_throw::ErrorTraceElementKind = crate::std_throw::ErrorTraceElementKind::Thrown(crate::std_throw::ErrorTraceElementKind_Thrown_ {});
    let mut at: String = String::from("");
    for mut part in all.iter() {
        if (next == 1i32) {
            causes_omitted = {
                let mut __pick1_: Option<i32> = crate::std_core_string::Int_from_str(part);
                if __pick1_.is_some() {
                    let mut __kept2_ = __pick1_.unwrap();
                    __kept2_
                } else {
                    0i32
                }
            };
            next = 0i32;
        } else if (next == 2i32) {
            omitted = {
                let mut __pick2_: Option<i32> = crate::std_core_string::Int_from_str(part);
                if __pick2_.is_some() {
                    let mut __kept3_ = __pick2_.unwrap();
                    __kept3_
                } else {
                    0i32
                }
            };
            next = 3i32;
        } else if ((next == 3i32) && (&part[..] == &String::from("#")[..])) {
            built = Some(Box::new(crate::std_throw::ErrorTraceRec_ { elements: elements, omitted: omitted, cause: built, causes_omitted: 0i32 }));
            elements = vec![];
            next = 2i32;
        } else if (next == 3i32) {
            kind = crate::std_throw::element_kind(part);
            next = 4i32;
        } else if (next == 4i32) {
            at = (part).to_string();
            next = 5i32;
        } else if (next == 5i32) {
            crate::std_core_list::add_platform_::<crate::std_throw::ErrorTraceElement>(&mut elements, crate::std_throw::ErrorTraceElement { kind: (kind).clone(), at: at, function: (part).to_string() });
            at = String::from("");
            next = 3i32;
        } else if (&part[..] == &String::from("$")[..]) {
            next = 1i32;
        } else {
            in_section = true;
            next = 2i32;
        };
    }
    if !(in_section) {
        return None;
    };
    return Some(Box::new(crate::std_throw::ErrorTraceRec_ { elements: elements, omitted: omitted, cause: built, causes_omitted: causes_omitted }));
}

pub fn element_kind(word: &str) -> crate::std_throw::ErrorTraceElementKind {
    if (&word[..] == &String::from("called")[..]) {
        return crate::std_throw::ErrorTraceElementKind::Called(crate::std_throw::ErrorTraceElementKind_Called_ {});
    };
    if (&word[..] == &String::from("caught")[..]) {
        return crate::std_throw::ErrorTraceElementKind::Caught(crate::std_throw::ErrorTraceElementKind_Caught_ {});
    };
    if (&word[..] == &String::from("rethrown")[..]) {
        return crate::std_throw::ErrorTraceElementKind::Rethrown(crate::std_throw::ErrorTraceElementKind_Rethrown_ {});
    };
    if (&word[..] == &String::from("returned")[..]) {
        return crate::std_throw::ErrorTraceElementKind::Returned(crate::std_throw::ErrorTraceElementKind_Returned_ {});
    };
    return crate::std_throw::ErrorTraceElementKind::Thrown(crate::std_throw::ErrorTraceElementKind_Thrown_ {});
}

pub fn ErrorTrace_to_str(trace: &crate::std_throw::ErrorTrace) -> String {
    let mut out: String = crate::std_core_string::Str_Mut_new(crate::lent::SalvoArray(vec![]));
    crate::std_throw::write_section(&mut out, trace);
    if (trace.causes_omitted > 0i32) {
        crate::std_throw::add_line(&mut out, &format!("... {} {} ...", trace.causes_omitted, crate::std_throw::plural(trace.causes_omitted, &String::from("cause"), &String::from("causes"))));
    };
    return out;
}

pub fn plural(mut n: i32, one: &str, many: &str) -> String {
    if (n == 1i32) {
        return (one).to_string();
    };
    return (many).to_string();
}

pub fn add_line(out: &mut String, text: &str) {
    if (crate::std_core_string::size_platform_(&*out) > 0i32) {
        crate::std_core_string::Str_append_platform_(&mut *out, &String::from("\n"));
    };
    crate::std_core_string::Str_append_platform_(&mut *out, text);
}

pub fn padded(text: &str, mut width: i32) -> String {
    return format!("{}{}", text, crate::std_core_string::repeat(&String::from(" "), i32::wrapping_sub(width, crate::std_core_string::size_platform_(text))));
}

pub fn kind_word(kind: &crate::std_throw::ErrorTraceElementKind) -> String {
    return if matches!(kind, crate::std_throw::ErrorTraceElementKind::Thrown(_)) {
        let mut kind__1_ = match &kind { crate::std_throw::ErrorTraceElementKind::Thrown(__v_) => __v_, _ => unreachable!() };
        String::from("thrown")
    } else if matches!(kind, crate::std_throw::ErrorTraceElementKind::Called(_)) {
        let mut kind__2_ = match &kind { crate::std_throw::ErrorTraceElementKind::Called(__v_) => __v_, _ => unreachable!() };
        String::from("called")
    } else if matches!(kind, crate::std_throw::ErrorTraceElementKind::Caught(_)) {
        let mut kind__3_ = match &kind { crate::std_throw::ErrorTraceElementKind::Caught(__v_) => __v_, _ => unreachable!() };
        String::from("caught")
    } else if matches!(kind, crate::std_throw::ErrorTraceElementKind::Rethrown(_)) {
        let mut kind__4_ = match &kind { crate::std_throw::ErrorTraceElementKind::Rethrown(__v_) => __v_, _ => unreachable!() };
        String::from("rethrown")
    } else if matches!(kind, crate::std_throw::ErrorTraceElementKind::Returned(_)) {
        let mut kind__5_ = match &kind { crate::std_throw::ErrorTraceElementKind::Returned(__v_) => __v_, _ => unreachable!() };
        String::from("returned")
    } else {
        panic!("salvo: unhandled union arm at std/throw:371:12");
    };
}

pub fn write_section(out: &mut String, trace: &crate::std_throw::ErrorTrace) {
    let mut width: i32 = 0i32;
    for mut element in trace.elements.iter() {
        if (crate::std_core_string::size_platform_(&element.at) > width) {
            width = crate::std_core_string::size_platform_(&element.at);
        };
    }
    width = i32::wrapping_add(width, 2i32);
    let mut i: i32 = 0i32;
    for mut element in trace.elements.iter() {
        if ((i == 16i32) && (trace.omitted > 0i32)) {
            crate::std_throw::add_line(&mut *out, &format!("... {} {} ...", trace.omitted, crate::std_throw::plural(trace.omitted, &String::from("element"), &String::from("elements"))));
        };
        crate::std_throw::add_line(&mut *out, &format!("{}{}in {}", crate::std_throw::padded(&crate::std_throw::kind_word(&element.kind), 10i32), crate::std_throw::padded(&element.at, width), element.function));
        i = i32::wrapping_add(i, 1i32);
    }
    if ((i <= 16i32) && (trace.omitted > 0i32)) {
        crate::std_throw::add_line(&mut *out, &format!("... {} {} ...", trace.omitted, crate::std_throw::plural(trace.omitted, &String::from("element"), &String::from("elements"))));
    };
    if trace.cause.is_some() {
        let mut cause = trace.cause.as_ref().unwrap();
        crate::std_throw::add_line(&mut *out, &String::from("caused by:"));
        crate::std_throw::write_section(&mut *out, cause);
    };
}
