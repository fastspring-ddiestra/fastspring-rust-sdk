pub use crate::prelude::*;

/// Reason code for the return. The `reason` key in the request body accepts the following 10 unique values:
///
/// | **Key**                      | **Reason**                                 |
/// |------------------------------|--------------------------------------------|
/// | `TAX_REFUND`                 | Tax return                                 |
/// | `PRODUCT_NOT_RECEIVED`       | Product not received                       |
/// | `PRODUCT_DIFFERENCE`         | Product not as expected                    |
/// | `FRAUD`                      | Fraudulent transaction                     |
/// | `ORDER_ERROR`                | Incorrect order or order error             |
/// | `DISCOUNT`                   | Discount or coupon                         |
/// | `DUPLICATE_ORDER`            | Duplicate order                            |
/// | `COMPATIBILITY_ISSUE`        | Compatibility issue                        |
/// | `OTHER`                      | Other reason                               |
/// | `NONE`                       | None                                       |
///
/// If your payload contains a value that doesn't match those in this table, FastSpring will still create the return but insert `None` as the reason for the return.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PostReturnsRequestReturnsItemReason {
    CompatibilityIssue,
    Discount,
    DuplicateOrder,
    Fraud,
    OrderError,
    ProductDifference,
    ProductNotReceived,
    TaxRefund,
    Other,
    None,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PostReturnsRequestReturnsItemReason {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::CompatibilityIssue => serializer.serialize_str("COMPATIBILITY_ISSUE"),
            Self::Discount => serializer.serialize_str("DISCOUNT"),
            Self::DuplicateOrder => serializer.serialize_str("DUPLICATE_ORDER"),
            Self::Fraud => serializer.serialize_str("FRAUD"),
            Self::OrderError => serializer.serialize_str("ORDER_ERROR"),
            Self::ProductDifference => serializer.serialize_str("PRODUCT_DIFFERENCE"),
            Self::ProductNotReceived => serializer.serialize_str("PRODUCT_NOT_RECEIVED"),
            Self::TaxRefund => serializer.serialize_str("TAX_REFUND"),
            Self::Other => serializer.serialize_str("OTHER"),
            Self::None => serializer.serialize_str("NONE"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PostReturnsRequestReturnsItemReason {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "COMPATIBILITY_ISSUE" => Ok(Self::CompatibilityIssue),
            "DISCOUNT" => Ok(Self::Discount),
            "DUPLICATE_ORDER" => Ok(Self::DuplicateOrder),
            "FRAUD" => Ok(Self::Fraud),
            "ORDER_ERROR" => Ok(Self::OrderError),
            "PRODUCT_DIFFERENCE" => Ok(Self::ProductDifference),
            "PRODUCT_NOT_RECEIVED" => Ok(Self::ProductNotReceived),
            "TAX_REFUND" => Ok(Self::TaxRefund),
            "OTHER" => Ok(Self::Other),
            "NONE" => Ok(Self::None),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PostReturnsRequestReturnsItemReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CompatibilityIssue => write!(f, "COMPATIBILITY_ISSUE"),
            Self::Discount => write!(f, "DISCOUNT"),
            Self::DuplicateOrder => write!(f, "DUPLICATE_ORDER"),
            Self::Fraud => write!(f, "FRAUD"),
            Self::OrderError => write!(f, "ORDER_ERROR"),
            Self::ProductDifference => write!(f, "PRODUCT_DIFFERENCE"),
            Self::ProductNotReceived => write!(f, "PRODUCT_NOT_RECEIVED"),
            Self::TaxRefund => write!(f, "TAX_REFUND"),
            Self::Other => write!(f, "OTHER"),
            Self::None => write!(f, "NONE"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
