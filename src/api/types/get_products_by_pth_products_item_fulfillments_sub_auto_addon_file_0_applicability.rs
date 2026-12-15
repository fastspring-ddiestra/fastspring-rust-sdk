pub use crate::prelude::*;

/// Specifies if and when the fulfillment action will be applicable in a particular order.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GetProductsByPthProductsItemFulfillmentsSubAutoAddonFile0Applicability {
    Always,
    Base,
    Configuration,
    RebillOnly,
    NonRebillOnly,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for GetProductsByPthProductsItemFulfillmentsSubAutoAddonFile0Applicability {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Always => serializer.serialize_str("ALWAYS"),
            Self::Base => serializer.serialize_str("BASE"),
            Self::Configuration => serializer.serialize_str("CONFIGURATION"),
            Self::RebillOnly => serializer.serialize_str("REBILL_ONLY"),
            Self::NonRebillOnly => serializer.serialize_str("NON_REBILL_ONLY"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de>
    for GetProductsByPthProductsItemFulfillmentsSubAutoAddonFile0Applicability
{
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "ALWAYS" => Ok(Self::Always),
            "BASE" => Ok(Self::Base),
            "CONFIGURATION" => Ok(Self::Configuration),
            "REBILL_ONLY" => Ok(Self::RebillOnly),
            "NON_REBILL_ONLY" => Ok(Self::NonRebillOnly),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for GetProductsByPthProductsItemFulfillmentsSubAutoAddonFile0Applicability {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Always => write!(f, "ALWAYS"),
            Self::Base => write!(f, "BASE"),
            Self::Configuration => write!(f, "CONFIGURATION"),
            Self::RebillOnly => write!(f, "REBILL_ONLY"),
            Self::NonRebillOnly => write!(f, "NON_REBILL_ONLY"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
