pub use crate::prelude::*;

/// Behavior setting for the fulfillment.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GetProductsByPthProductsItemFulfillmentsSubAutoAddonFile0Behavior {
    Current,
    PreferExplicit,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for GetProductsByPthProductsItemFulfillmentsSubAutoAddonFile0Behavior {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Current => serializer.serialize_str("CURRENT"),
            Self::PreferExplicit => serializer.serialize_str("PREFER_EXPLICIT"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for GetProductsByPthProductsItemFulfillmentsSubAutoAddonFile0Behavior {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "CURRENT" => Ok(Self::Current),
            "PREFER_EXPLICIT" => Ok(Self::PreferExplicit),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for GetProductsByPthProductsItemFulfillmentsSubAutoAddonFile0Behavior {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Current => write!(f, "CURRENT"),
            Self::PreferExplicit => write!(f, "PREFER_EXPLICIT"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
