pub use crate::prelude::*;

/// Notify the customer of the return via email.
///
/// - `ORIGINAL` = Yes, notify the customer.
/// - `NONE` = No notification.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PostReturnsRequestReturnsItemNotification {
    Original,
    None,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PostReturnsRequestReturnsItemNotification {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Original => serializer.serialize_str("ORIGINAL"),
            Self::None => serializer.serialize_str("NONE"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PostReturnsRequestReturnsItemNotification {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "ORIGINAL" => Ok(Self::Original),
            "NONE" => Ok(Self::None),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PostReturnsRequestReturnsItemNotification {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Original => write!(f, "ORIGINAL"),
            Self::None => write!(f, "NONE"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
