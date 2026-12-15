pub use crate::prelude::*;

/// Defines when the quote is fulfilled (e.g., ON_PAYMENT).
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ListAllQuotesResponseEmbeddedQuotesItemFulfillmentTerm {
    OnPayment,
    OnQuoteAcceptance,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ListAllQuotesResponseEmbeddedQuotesItemFulfillmentTerm {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::OnPayment => serializer.serialize_str("ON_PAYMENT"),
            Self::OnQuoteAcceptance => serializer.serialize_str("ON_QUOTE_ACCEPTANCE"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ListAllQuotesResponseEmbeddedQuotesItemFulfillmentTerm {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "ON_PAYMENT" => Ok(Self::OnPayment),
            "ON_QUOTE_ACCEPTANCE" => Ok(Self::OnQuoteAcceptance),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ListAllQuotesResponseEmbeddedQuotesItemFulfillmentTerm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OnPayment => write!(f, "ON_PAYMENT"),
            Self::OnQuoteAcceptance => write!(f, "ON_QUOTE_ACCEPTANCE"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
