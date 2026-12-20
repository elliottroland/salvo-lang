use crate::std_core_string::Str_Mut_new;
use crate::std_core_string::Str_append_platform_;


#[derive(Clone, Debug, PartialEq)]
pub struct ProfileCredentials {
    pub profile: String,
    pub path: String,
}
crate::lent::lent_by_clone!([] ProfileCredentials);

impl crate::wire::__Wire_ for ProfileCredentials {
    fn __name_() -> String {
        "ProfileCredentials§aws".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.profile, out);
        crate::wire::__Wire_::__enc_(&self.path, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            profile: crate::wire::__Wire_::__dec_(r)?,
            path: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn ProfileCredentials_to_str(value: &crate::aws::ProfileCredentials) -> String {
    let mut out: String = crate::std_core_string::Str_Mut_new(crate::lent::SalvoArray(vec![String::from("ProfileCredentials {")]));
    crate::std_core_string::Str_append_platform_(&mut out, &String::from(" "));
    crate::std_core_string::Str_append_platform_(&mut out, &format!("profile: {}", value.profile));
    crate::std_core_string::Str_append_platform_(&mut out, &String::from(", "));
    crate::std_core_string::Str_append_platform_(&mut out, &format!("path: {}", value.path));
    crate::std_core_string::Str_append_platform_(&mut out, &String::from(" }"));
    return out;
}

#[derive(Clone, Debug, PartialEq)]
pub struct EnvironmentCredentials {
}
crate::lent::lent_by_clone!([] EnvironmentCredentials);

impl crate::wire::__Wire_ for EnvironmentCredentials {
    fn __name_() -> String {
        "EnvironmentCredentials§aws".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DefaultChain {
}
crate::lent::lent_by_clone!([] DefaultChain);

impl crate::wire::__Wire_ for DefaultChain {
    fn __name_() -> String {
        "DefaultChain§aws".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Credentials {
    ProfileCredentials(crate::aws::ProfileCredentials),
    EnvironmentCredentials(crate::aws::EnvironmentCredentials),
    DefaultChain(crate::aws::DefaultChain),
}
crate::lent::lent_by_clone!([] Credentials);

impl crate::wire::__Wire_ for Credentials {
    fn __arm_(&self) -> Option<String> {
        Some(match self {
            Credentials::ProfileCredentials(_) => "ProfileCredentials",
            Credentials::EnvironmentCredentials(_) => "EnvironmentCredentials",
            Credentials::DefaultChain(_) => "DefaultChain",
        }.to_string())
    }
    fn __name_() -> String {
        "Credentials§aws".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        match self {
            Credentials::ProfileCredentials(v) => {
                crate::wire::__enc_name_("ProfileCredentials", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            Credentials::EnvironmentCredentials(v) => {
                crate::wire::__enc_name_("EnvironmentCredentials", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
            Credentials::DefaultChain(v) => {
                crate::wire::__enc_name_("DefaultChain", out);
                crate::wire::__Wire_::__enc_(v, out);
            }
        }
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        match r.name()?.as_str() {
            "ProfileCredentials" => Some(Credentials::ProfileCredentials(crate::wire::__Wire_::__dec_(r)?)),
            "EnvironmentCredentials" => Some(Credentials::EnvironmentCredentials(crate::wire::__Wire_::__dec_(r)?)),
            "DefaultChain" => Some(Credentials::DefaultChain(crate::wire::__Wire_::__dec_(r)?)),
            _ => None,
        }
    }
}

/// Factories for the host: one per arm of the union [platform-factory].
impl Credentials {
    pub fn profile_credentials(value: crate::aws::ProfileCredentials) -> Self {
        crate::aws::Credentials::ProfileCredentials(value)
    }
    pub fn environment_credentials(value: crate::aws::EnvironmentCredentials) -> Self {
        crate::aws::Credentials::EnvironmentCredentials(value)
    }
    pub fn default_chain(value: crate::aws::DefaultChain) -> Self {
        crate::aws::Credentials::DefaultChain(value)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Region {
    pub code: String,
}
crate::lent::lent_by_clone!([] Region);

impl crate::wire::__Wire_ for Region {
    fn __name_() -> String {
        "Region§aws".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.code, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            code: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AwsConfig {
    pub credentials: crate::aws::Credentials,
    pub region: crate::aws::Region,
    pub endpoint: Option<String>,
}
crate::lent::lent_by_clone!([] AwsConfig);

impl crate::wire::__Wire_ for AwsConfig {
    fn __name_() -> String {
        "AwsConfig§aws".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.credentials, out);
        crate::wire::__Wire_::__enc_(&self.region, out);
        crate::wire::__Wire_::__enc_(&self.endpoint, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            credentials: crate::wire::__Wire_::__dec_(r)?,
            region: crate::wire::__Wire_::__dec_(r)?,
            endpoint: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AwsError {
    pub code: String,
    pub message: String,
}
crate::lent::lent_by_clone!([] AwsError);

impl crate::wire::__Wire_ for AwsError {
    fn __name_() -> String {
        "AwsError§aws".to_string()
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.code, out);
        crate::wire::__Wire_::__enc_(&self.message, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            code: crate::wire::__Wire_::__dec_(r)?,
            message: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}
