pub use crate::prelude::*;

/// The language code for the response.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CreateProformaInvoiceRequestLanguage {
    Ar,
    Cs,
    Da,
    De,
    En,
    Es,
    Fi,
    Fr,
    He,
    Hr,
    It,
    Ja,
    Ko,
    Nl,
    No,
    Pl,
    Pt,
    Ru,
    Sk,
    Sv,
    Tr,
    Zh,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CreateProformaInvoiceRequestLanguage {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Ar => serializer.serialize_str("ar"),
            Self::Cs => serializer.serialize_str("cs"),
            Self::Da => serializer.serialize_str("da"),
            Self::De => serializer.serialize_str("de"),
            Self::En => serializer.serialize_str("en"),
            Self::Es => serializer.serialize_str("es"),
            Self::Fi => serializer.serialize_str("fi"),
            Self::Fr => serializer.serialize_str("fr"),
            Self::He => serializer.serialize_str("he"),
            Self::Hr => serializer.serialize_str("hr"),
            Self::It => serializer.serialize_str("it"),
            Self::Ja => serializer.serialize_str("ja"),
            Self::Ko => serializer.serialize_str("ko"),
            Self::Nl => serializer.serialize_str("nl"),
            Self::No => serializer.serialize_str("no"),
            Self::Pl => serializer.serialize_str("pl"),
            Self::Pt => serializer.serialize_str("pt"),
            Self::Ru => serializer.serialize_str("ru"),
            Self::Sk => serializer.serialize_str("sk"),
            Self::Sv => serializer.serialize_str("sv"),
            Self::Tr => serializer.serialize_str("tr"),
            Self::Zh => serializer.serialize_str("zh"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for CreateProformaInvoiceRequestLanguage {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "ar" => Ok(Self::Ar),
            "cs" => Ok(Self::Cs),
            "da" => Ok(Self::Da),
            "de" => Ok(Self::De),
            "en" => Ok(Self::En),
            "es" => Ok(Self::Es),
            "fi" => Ok(Self::Fi),
            "fr" => Ok(Self::Fr),
            "he" => Ok(Self::He),
            "hr" => Ok(Self::Hr),
            "it" => Ok(Self::It),
            "ja" => Ok(Self::Ja),
            "ko" => Ok(Self::Ko),
            "nl" => Ok(Self::Nl),
            "no" => Ok(Self::No),
            "pl" => Ok(Self::Pl),
            "pt" => Ok(Self::Pt),
            "ru" => Ok(Self::Ru),
            "sk" => Ok(Self::Sk),
            "sv" => Ok(Self::Sv),
            "tr" => Ok(Self::Tr),
            "zh" => Ok(Self::Zh),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CreateProformaInvoiceRequestLanguage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ar => write!(f, "ar"),
            Self::Cs => write!(f, "cs"),
            Self::Da => write!(f, "da"),
            Self::De => write!(f, "de"),
            Self::En => write!(f, "en"),
            Self::Es => write!(f, "es"),
            Self::Fi => write!(f, "fi"),
            Self::Fr => write!(f, "fr"),
            Self::He => write!(f, "he"),
            Self::Hr => write!(f, "hr"),
            Self::It => write!(f, "it"),
            Self::Ja => write!(f, "ja"),
            Self::Ko => write!(f, "ko"),
            Self::Nl => write!(f, "nl"),
            Self::No => write!(f, "no"),
            Self::Pl => write!(f, "pl"),
            Self::Pt => write!(f, "pt"),
            Self::Ru => write!(f, "ru"),
            Self::Sk => write!(f, "sk"),
            Self::Sv => write!(f, "sv"),
            Self::Tr => write!(f, "tr"),
            Self::Zh => write!(f, "zh"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
