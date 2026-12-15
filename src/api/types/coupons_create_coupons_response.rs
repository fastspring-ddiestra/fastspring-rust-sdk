pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "result")]
#[non_exhaustive]
pub enum CreateCouponsResponse {
    #[serde(rename = "success")]
    #[non_exhaustive]
    Success {
        #[serde(skip_serializing_if = "Option::is_none")]
        coupon: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        action: Option<UpsertSuccessResponseAction>,
    },

    #[serde(rename = "error")]
    #[non_exhaustive]
    Error {
        #[serde(skip_serializing_if = "Option::is_none")]
        coupon: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        action: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        error: Option<String>,
    },

    /// Catch-all variant for unrecognized discriminant values.
    /// If the server sends a discriminant not recognized by the current SDK
    /// version, the raw payload is captured here so callers can still inspect it.
    #[serde(untagged)]
    __Unknown(serde_json::Value),
}

impl CreateCouponsResponse {
    pub fn success() -> Self {
        Self::Success {
            coupon: None,
            action: None,
        }
    }

    pub fn error() -> Self {
        Self::Error {
            coupon: None,
            action: None,
            error: None,
        }
    }

    pub fn success_with_coupon(
        coupon: String,
        action: Option<UpsertSuccessResponseAction>,
    ) -> Self {
        Self::Success {
            coupon: Some(coupon),
            action,
        }
    }

    pub fn success_with_action(
        coupon: Option<String>,
        action: UpsertSuccessResponseAction,
    ) -> Self {
        Self::Success {
            coupon,
            action: Some(action),
        }
    }

    pub fn error_with_coupon(
        coupon: String,
        action: Option<String>,
        error: Option<String>,
    ) -> Self {
        Self::Error {
            coupon: Some(coupon),
            action,
            error,
        }
    }

    pub fn error_with_action(
        coupon: Option<String>,
        action: String,
        error: Option<String>,
    ) -> Self {
        Self::Error {
            coupon,
            action: Some(action),
            error,
        }
    }

    pub fn error_with_error(coupon: Option<String>, action: Option<String>, error: String) -> Self {
        Self::Error {
            coupon,
            action,
            error: Some(error),
        }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
