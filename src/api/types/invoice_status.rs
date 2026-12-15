pub use crate::prelude::*;

/// Invoice lifecycle status (uppercase).
/// - OPEN: Awaiting finalization
/// - PENDING: Awaiting payment
/// - PAYMENT_ACCEPTED: Payment processing
/// - COMPLETE: Fully completed
/// - PAID: Legacy status (deprecated, use COMPLETE)
/// - CANCELED: Canceled before completion
/// - VOID: Voided after completion
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum InvoiceStatus {
    Canceled,
    Open,
    PaymentAccepted,
    Complete,
    Paid,
    Pending,
    Void,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for InvoiceStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Canceled => serializer.serialize_str("CANCELED"),
            Self::Open => serializer.serialize_str("OPEN"),
            Self::PaymentAccepted => serializer.serialize_str("PAYMENT_ACCEPTED"),
            Self::Complete => serializer.serialize_str("COMPLETE"),
            Self::Paid => serializer.serialize_str("PAID"),
            Self::Pending => serializer.serialize_str("PENDING"),
            Self::Void => serializer.serialize_str("VOID"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for InvoiceStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "CANCELED" => Ok(Self::Canceled),
            "OPEN" => Ok(Self::Open),
            "PAYMENT_ACCEPTED" => Ok(Self::PaymentAccepted),
            "COMPLETE" => Ok(Self::Complete),
            "PAID" => Ok(Self::Paid),
            "PENDING" => Ok(Self::Pending),
            "VOID" => Ok(Self::Void),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for InvoiceStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Canceled => write!(f, "CANCELED"),
            Self::Open => write!(f, "OPEN"),
            Self::PaymentAccepted => write!(f, "PAYMENT_ACCEPTED"),
            Self::Complete => write!(f, "COMPLETE"),
            Self::Paid => write!(f, "PAID"),
            Self::Pending => write!(f, "PENDING"),
            Self::Void => write!(f, "VOID"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
