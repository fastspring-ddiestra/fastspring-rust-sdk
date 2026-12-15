pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ListHistorySubscriptionsRequestScope {
    BasePlan,
    AddOn,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ListHistorySubscriptionsRequestScope {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::BasePlan => serializer.serialize_str("base_plan"),
            Self::AddOn => serializer.serialize_str("add_on"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ListHistorySubscriptionsRequestScope {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "base_plan" => Ok(Self::BasePlan),
            "add_on" => Ok(Self::AddOn),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ListHistorySubscriptionsRequestScope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BasePlan => write!(f, "base_plan"),
            Self::AddOn => write!(f, "add_on"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
