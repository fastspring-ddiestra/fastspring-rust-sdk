pub use crate::prelude::*;

/// Type of discount (amount or percent).
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum DiscountSubscriptionType {
    Amount,
    Percent,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for DiscountSubscriptionType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Amount => serializer.serialize_str("amount"),
            Self::Percent => serializer.serialize_str("percent"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for DiscountSubscriptionType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "amount" => Ok(Self::Amount),
            "percent" => Ok(Self::Percent),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for DiscountSubscriptionType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Amount => write!(f, "amount"),
            Self::Percent => write!(f, "percent"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
