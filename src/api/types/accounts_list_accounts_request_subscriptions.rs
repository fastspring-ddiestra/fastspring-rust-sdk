pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ListAccountsRequestSubscriptions {
    Active,
    Ended,
    Canceled,
    Started,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ListAccountsRequestSubscriptions {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Active => serializer.serialize_str("active"),
            Self::Ended => serializer.serialize_str("ended"),
            Self::Canceled => serializer.serialize_str("canceled"),
            Self::Started => serializer.serialize_str("started"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ListAccountsRequestSubscriptions {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "active" => Ok(Self::Active),
            "ended" => Ok(Self::Ended),
            "canceled" => Ok(Self::Canceled),
            "started" => Ok(Self::Started),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ListAccountsRequestSubscriptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Active => write!(f, "active"),
            Self::Ended => write!(f, "ended"),
            Self::Canceled => write!(f, "canceled"),
            Self::Started => write!(f, "started"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
