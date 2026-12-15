pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DeleteCodesSuccessResponse {
    /// Path identifier of the coupon whose codes were deleted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coupon: Option<String>,
    /// The codes that were deleted.
    #[serde(rename = "codes deleted")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codes_deleted: Option<Vec<String>>,
    /// The operation performed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// `success`, or `error` when the operation failed. These errors return `200 OK` with the
    /// reason in `error`: always check `result`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<DeleteCodesSuccessResponseResult>,
    /// Why the operation failed. Present only when `result` is `error`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl DeleteCodesSuccessResponse {
    pub fn builder() -> DeleteCodesSuccessResponseBuilder {
        <DeleteCodesSuccessResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeleteCodesSuccessResponseBuilder {
    coupon: Option<String>,
    codes_deleted: Option<Vec<String>>,
    action: Option<String>,
    result: Option<DeleteCodesSuccessResponseResult>,
    error: Option<String>,
}

impl DeleteCodesSuccessResponseBuilder {
    pub fn coupon(mut self, value: impl Into<String>) -> Self {
        self.coupon = Some(value.into());
        self
    }

    pub fn codes_deleted(mut self, value: Vec<String>) -> Self {
        self.codes_deleted = Some(value);
        self
    }

    pub fn action(mut self, value: impl Into<String>) -> Self {
        self.action = Some(value.into());
        self
    }

    pub fn result(mut self, value: DeleteCodesSuccessResponseResult) -> Self {
        self.result = Some(value);
        self
    }

    pub fn error(mut self, value: impl Into<String>) -> Self {
        self.error = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DeleteCodesSuccessResponse`].
    pub fn build(self) -> Result<DeleteCodesSuccessResponse, BuildError> {
        Ok(DeleteCodesSuccessResponse {
            coupon: self.coupon,
            codes_deleted: self.codes_deleted,
            action: self.action,
            result: self.result,
            error: self.error,
        })
    }
}
