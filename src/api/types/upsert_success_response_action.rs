pub use crate::prelude::*;

/// Indicates whether the coupon was created or updated. Use this field to determine which operation was performed.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UpsertSuccessResponseAction {
    CouponCreate,
    CouponUpdate,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for UpsertSuccessResponseAction {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::CouponCreate => serializer.serialize_str("coupon.create"),
            Self::CouponUpdate => serializer.serialize_str("coupon.update"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for UpsertSuccessResponseAction {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "coupon.create" => Ok(Self::CouponCreate),
            "coupon.update" => Ok(Self::CouponUpdate),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for UpsertSuccessResponseAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CouponCreate => write!(f, "coupon.create"),
            Self::CouponUpdate => write!(f, "coupon.update"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
