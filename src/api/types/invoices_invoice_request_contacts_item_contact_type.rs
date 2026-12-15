pub use crate::prelude::*;

/// Role of the contact in the invoice.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum InvoiceRequestContactsItemContactType {
    DeliverTo,
    BillTo,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for InvoiceRequestContactsItemContactType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::DeliverTo => serializer.serialize_str("deliverTo"),
            Self::BillTo => serializer.serialize_str("billTo"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for InvoiceRequestContactsItemContactType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "deliverTo" => Ok(Self::DeliverTo),
            "billTo" => Ok(Self::BillTo),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for InvoiceRequestContactsItemContactType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DeliverTo => write!(f, "deliverTo"),
            Self::BillTo => write!(f, "billTo"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
