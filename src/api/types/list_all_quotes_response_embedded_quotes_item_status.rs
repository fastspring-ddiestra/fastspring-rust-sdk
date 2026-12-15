pub use crate::prelude::*;

/// Current status of the quote.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ListAllQuotesResponseEmbeddedQuotesItemStatus {
    Open,
    Canceled,
    AwaitingPayment,
    Completed,
    Expired,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ListAllQuotesResponseEmbeddedQuotesItemStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Open => serializer.serialize_str("OPEN"),
            Self::Canceled => serializer.serialize_str("CANCELED"),
            Self::AwaitingPayment => serializer.serialize_str("AWAITING_PAYMENT"),
            Self::Completed => serializer.serialize_str("COMPLETED"),
            Self::Expired => serializer.serialize_str("EXPIRED"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ListAllQuotesResponseEmbeddedQuotesItemStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "OPEN" => Ok(Self::Open),
            "CANCELED" => Ok(Self::Canceled),
            "AWAITING_PAYMENT" => Ok(Self::AwaitingPayment),
            "COMPLETED" => Ok(Self::Completed),
            "EXPIRED" => Ok(Self::Expired),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ListAllQuotesResponseEmbeddedQuotesItemStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Open => write!(f, "OPEN"),
            Self::Canceled => write!(f, "CANCELED"),
            Self::AwaitingPayment => write!(f, "AWAITING_PAYMENT"),
            Self::Completed => write!(f, "COMPLETED"),
            Self::Expired => write!(f, "EXPIRED"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
