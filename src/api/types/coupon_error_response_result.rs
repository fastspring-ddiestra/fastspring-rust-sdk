pub use crate::prelude::*;

/// Indicates the operation failed.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum CouponErrorResponseResult {
    #[serde(rename = "error")]
    Error,
}
impl fmt::Display for CouponErrorResponseResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Error => "error",
        };
        write!(f, "{}", s)
    }
}
