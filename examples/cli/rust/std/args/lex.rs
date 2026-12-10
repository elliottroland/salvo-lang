use crate::std_core_list::add_platform_;
use crate::std_core_string::char_at_platform_;
use crate::std_core_string::split_once;
use crate::std_core_string::starts_with_platform_;
use crate::std_core_string::trim_prefix_platform_;


#[derive(Clone, Debug, PartialEq)]
pub struct LongToken {
    pub name: String,
    pub value: Option<String>,
}
crate::lent::lent_by_clone!([] LongToken);

impl crate::wire::__Wire_ for LongToken {
    fn __name_() -> String {
        "LongToken".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.name, out);
        crate::wire::__Wire_::__enc_(&self.value, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            name: crate::wire::__Wire_::__dec_(r)?,
            value: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ShortToken {
    pub letters: String,
}
crate::lent::lent_by_clone!([] ShortToken);

impl crate::wire::__Wire_ for ShortToken {
    fn __name_() -> String {
        "ShortToken".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.letters, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            letters: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct WordToken {
    pub value: String,
}
crate::lent::lent_by_clone!([] WordToken);

impl crate::wire::__Wire_ for WordToken {
    fn __name_() -> String {
        "WordToken".to_string()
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
pub struct EndToken {
}
crate::lent::lent_by_clone!([] EndToken);

impl crate::wire::__Wire_ for EndToken {
    fn __name_() -> String {
        "EndToken".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Token {
    LongToken(crate::std_args_lex::LongToken),
    ShortToken(crate::std_args_lex::ShortToken),
    WordToken(crate::std_args_lex::WordToken),
    EndToken(crate::std_args_lex::EndToken),
}
crate::lent::lent_by_clone!([] Token);

impl crate::wire::__Wire_ for Token {
    fn __arm_(&self) -> Option<String> {
        Some(match self {
            Token::LongToken(_) => "LongToken",
            Token::ShortToken(_) => "ShortToken",
            Token::WordToken(_) => "WordToken",
            Token::EndToken(_) => "EndToken",
        }.to_string())
    }
    fn __name_() -> String {
        "Token".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            Token::LongToken(v) => {
                crate::wire::__enc_name_("LongToken", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            Token::ShortToken(v) => {
                crate::wire::__enc_name_("ShortToken", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            Token::WordToken(v) => {
                crate::wire::__enc_name_("WordToken", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            Token::EndToken(v) => {
                crate::wire::__enc_name_("EndToken", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "LongToken" => Some(Token::LongToken(crate::wire::__Wire_::__dec_(r)?)),
            "ShortToken" => Some(Token::ShortToken(crate::wire::__Wire_::__dec_(r)?)),
            "WordToken" => Some(Token::WordToken(crate::wire::__Wire_::__dec_(r)?)),
            "EndToken" => Some(Token::EndToken(crate::wire::__Wire_::__dec_(r)?)),
            _ => None,
        }
    }
}

pub fn lex(args: &Vec<String>) -> Vec<crate::std_args_lex::Token> {
    let mut out: Vec<crate::std_args_lex::Token> = vec![];
    let mut ended: bool = false;
    for mut arg in args.iter() {
        let mut a: String = (arg).to_string();
        if ended {
            crate::std_core_list::add_platform_::<crate::std_args_lex::Token>(&mut out, crate::std_args_lex::Token::WordToken(crate::std_args_lex::WordToken { value: a }));
        } else if (&a[..] == &String::from("--")[..]) {
            ended = true;
            crate::std_core_list::add_platform_::<crate::std_args_lex::Token>(&mut out, crate::std_args_lex::Token::EndToken(crate::std_args_lex::EndToken {}));
        } else if crate::std_core_string::starts_with_platform_(&a, &String::from("--")) {
            let mut body: String = crate::std_core_string::trim_prefix_platform_(&a, &String::from("--"));
            let mut parts: Option<(String, String)> = crate::std_core_string::split_once(&body, &String::from("="));
            if parts.is_none() {
                crate::std_core_list::add_platform_::<crate::std_args_lex::Token>(&mut out, crate::std_args_lex::Token::LongToken(crate::std_args_lex::LongToken { name: body, value: None }));
            } else {
                let mut parts__1_ = parts.unwrap();
                let mut __destructured__2_: (String, String) = parts__1_;
                let mut name: String = __destructured__2_.0;
                let mut value: String = __destructured__2_.1;
                crate::std_core_list::add_platform_::<crate::std_args_lex::Token>(&mut out, crate::std_args_lex::Token::LongToken(crate::std_args_lex::LongToken { name: name, value: Some(value) }));
            };
        } else if ((crate::std_core_string::starts_with_platform_(&a, &String::from("-")) && !((&a[..] == &String::from("-")[..]))) && !(crate::std_args_lex::is_number(&a))) {
            crate::std_core_list::add_platform_::<crate::std_args_lex::Token>(&mut out, crate::std_args_lex::Token::ShortToken(crate::std_args_lex::ShortToken { letters: crate::std_core_string::trim_prefix_platform_(&a, &String::from("-")) }));
        } else {
            crate::std_core_list::add_platform_::<crate::std_args_lex::Token>(&mut out, crate::std_args_lex::Token::WordToken(crate::std_args_lex::WordToken { value: a }));
        };
    }
    return out;
}

pub fn is_number(a: &str) -> bool {
    let mut first: Option<char> = crate::std_core_string::char_at_platform_(a, 1i32);
    if first.is_none() {
        return false;
    };
    let mut first__1_ = first.unwrap();
    if crate::std_args_lex::is_digit(first__1_) {
        return true;
    };
    let mut second: Option<char> = crate::std_core_string::char_at_platform_(a, 2i32);
    let mut first__2_ = first.unwrap();
    if ((first__2_ == '.') && !(second.is_none())) {
        let mut second__3_ = second.unwrap();
        return crate::std_args_lex::is_digit(second__3_);
    };
    return false;
}

pub fn is_digit(mut c: char) -> bool {
    return ((c >= '0') && (c <= '9'));
}
