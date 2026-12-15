pub use crate::prelude::*;

/// Invoice classification type
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum InvoiceType {
    CreditMemo,
    Invoice,
    FullTaxRefund,
    PartialRefund,
    FullRefund,
    PaymentInvoice,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for InvoiceType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::CreditMemo => serializer.serialize_str("CREDIT_MEMO"),
            Self::Invoice => serializer.serialize_str("INVOICE"),
            Self::FullTaxRefund => serializer.serialize_str("FULL_TAX_REFUND"),
            Self::PartialRefund => serializer.serialize_str("PARTIAL_REFUND"),
            Self::FullRefund => serializer.serialize_str("FULL_REFUND"),
            Self::PaymentInvoice => serializer.serialize_str("PAYMENT_INVOICE"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for InvoiceType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "CREDIT_MEMO" => Ok(Self::CreditMemo),
            "INVOICE" => Ok(Self::Invoice),
            "FULL_TAX_REFUND" => Ok(Self::FullTaxRefund),
            "PARTIAL_REFUND" => Ok(Self::PartialRefund),
            "FULL_REFUND" => Ok(Self::FullRefund),
            "PAYMENT_INVOICE" => Ok(Self::PaymentInvoice),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for InvoiceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CreditMemo => write!(f, "CREDIT_MEMO"),
            Self::Invoice => write!(f, "INVOICE"),
            Self::FullTaxRefund => write!(f, "FULL_TAX_REFUND"),
            Self::PartialRefund => write!(f, "PARTIAL_REFUND"),
            Self::FullRefund => write!(f, "FULL_REFUND"),
            Self::PaymentInvoice => write!(f, "PAYMENT_INVOICE"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
