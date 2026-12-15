pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RetrieveSubscriptionsRequestStatus {
    Active,
    Canceled,
    Deactivated,
    Overdue,
    Trial,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for RetrieveSubscriptionsRequestStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Active => serializer.serialize_str("active"),
            Self::Canceled => serializer.serialize_str("canceled"),
            Self::Deactivated => serializer.serialize_str("deactivated"),
            Self::Overdue => serializer.serialize_str("overdue"),
            Self::Trial => serializer.serialize_str("trial"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for RetrieveSubscriptionsRequestStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "active" => Ok(Self::Active),
            "canceled" => Ok(Self::Canceled),
            "deactivated" => Ok(Self::Deactivated),
            "overdue" => Ok(Self::Overdue),
            "trial" => Ok(Self::Trial),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for RetrieveSubscriptionsRequestStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Active => write!(f, "active"),
            Self::Canceled => write!(f, "canceled"),
            Self::Deactivated => write!(f, "deactivated"),
            Self::Overdue => write!(f, "overdue"),
            Self::Trial => write!(f, "trial"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
