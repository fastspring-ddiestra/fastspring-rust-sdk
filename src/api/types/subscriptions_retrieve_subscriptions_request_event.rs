pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RetrieveSubscriptionsRequestEvent {
    Canceled,
    Charged,
    Created,
    Deactivated,
    Trialended,
    Trialstarted,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for RetrieveSubscriptionsRequestEvent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Canceled => serializer.serialize_str("canceled"),
            Self::Charged => serializer.serialize_str("charged"),
            Self::Created => serializer.serialize_str("created"),
            Self::Deactivated => serializer.serialize_str("deactivated"),
            Self::Trialended => serializer.serialize_str("trialended"),
            Self::Trialstarted => serializer.serialize_str("trialstarted"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for RetrieveSubscriptionsRequestEvent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "canceled" => Ok(Self::Canceled),
            "charged" => Ok(Self::Charged),
            "created" => Ok(Self::Created),
            "deactivated" => Ok(Self::Deactivated),
            "trialended" => Ok(Self::Trialended),
            "trialstarted" => Ok(Self::Trialstarted),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for RetrieveSubscriptionsRequestEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Canceled => write!(f, "canceled"),
            Self::Charged => write!(f, "charged"),
            Self::Created => write!(f, "created"),
            Self::Deactivated => write!(f, "deactivated"),
            Self::Trialended => write!(f, "trialended"),
            Self::Trialstarted => write!(f, "trialstarted"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
