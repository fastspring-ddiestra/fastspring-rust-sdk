pub use crate::prelude::*;

/// Discount type. **(Beta)** Must be `flat` when `orderLevelDiscount` is `true`.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum DiscountConfigType {
    Percent,
    Flat,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for DiscountConfigType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Percent => serializer.serialize_str("percent"),
            Self::Flat => serializer.serialize_str("flat"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for DiscountConfigType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "percent" => Ok(Self::Percent),
            "flat" => Ok(Self::Flat),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for DiscountConfigType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Percent => write!(f, "percent"),
            Self::Flat => write!(f, "flat"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
