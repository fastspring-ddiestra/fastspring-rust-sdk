pub use crate::prelude::*;

/// Optional. Simulates the charge outcome instead of performing a real transaction, for testing purposes.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ChargeSubscriptionRequestSubscriptionsItemSimulate {
    Failure,
    Success,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ChargeSubscriptionRequestSubscriptionsItemSimulate {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Failure => serializer.serialize_str("failure"),
            Self::Success => serializer.serialize_str("success"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ChargeSubscriptionRequestSubscriptionsItemSimulate {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "failure" => Ok(Self::Failure),
            "success" => Ok(Self::Success),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ChargeSubscriptionRequestSubscriptionsItemSimulate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Failure => write!(f, "failure"),
            Self::Success => write!(f, "success"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
