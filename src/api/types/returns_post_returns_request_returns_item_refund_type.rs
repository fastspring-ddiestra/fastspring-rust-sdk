pub use crate::prelude::*;

/// Type of refund. Defaults to `FULL` if omitted.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PostReturnsRequestReturnsItemRefundType {
    Full,
    Partial,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PostReturnsRequestReturnsItemRefundType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Full => serializer.serialize_str("FULL"),
            Self::Partial => serializer.serialize_str("PARTIAL"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PostReturnsRequestReturnsItemRefundType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "FULL" => Ok(Self::Full),
            "PARTIAL" => Ok(Self::Partial),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PostReturnsRequestReturnsItemRefundType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Full => write!(f, "FULL"),
            Self::Partial => write!(f, "PARTIAL"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
