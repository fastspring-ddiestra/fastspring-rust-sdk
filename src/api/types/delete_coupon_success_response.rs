pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DeleteCouponSuccessResponse {
    /// Path identifier of the deleted coupon.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coupon: Option<String>,
    /// The operation performed. Returned as the literal string `delete coupon` (with a space), not `coupon.delete`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// `success`, or `error` when the operation failed. These errors return `200 OK` with the
    /// reason in `error`: always check `result`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<DeleteCouponSuccessResponseResult>,
    /// Why the operation failed. Present only when `result` is `error`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl DeleteCouponSuccessResponse {
    pub fn builder() -> DeleteCouponSuccessResponseBuilder {
        <DeleteCouponSuccessResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeleteCouponSuccessResponseBuilder {
    coupon: Option<String>,
    action: Option<String>,
    result: Option<DeleteCouponSuccessResponseResult>,
    error: Option<String>,
}

impl DeleteCouponSuccessResponseBuilder {
    pub fn coupon(mut self, value: impl Into<String>) -> Self {
        self.coupon = Some(value.into());
        self
    }

    pub fn action(mut self, value: impl Into<String>) -> Self {
        self.action = Some(value.into());
        self
    }

    pub fn result(mut self, value: DeleteCouponSuccessResponseResult) -> Self {
        self.result = Some(value);
        self
    }

    pub fn error(mut self, value: impl Into<String>) -> Self {
        self.error = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DeleteCouponSuccessResponse`].
    pub fn build(self) -> Result<DeleteCouponSuccessResponse, BuildError> {
        Ok(DeleteCouponSuccessResponse {
            coupon: self.coupon,
            action: self.action,
            result: self.result,
            error: self.error,
        })
    }
}
