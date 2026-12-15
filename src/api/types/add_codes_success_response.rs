pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AddCodesSuccessResponse {
    /// Path identifier of the coupon the codes were added to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coupon: Option<String>,
    /// The codes as they were submitted in the request — echoed
    /// verbatim, including any case variation.
    ///
    /// **Code handling**
    ///
    /// - **Request echo, not stored state:** This array reflects the
    /// request payload, not what was persisted. Codes are
    /// normalized to uppercase on storage, and duplicates
    /// (including case-insensitive duplicates) are silently
    /// deduped. The response is not a reliable indicator of what
    /// was actually stored.
    /// - **Verification:** Call `GET /coupons/{coupon_id}/codes`
    /// after a write to confirm the stored codes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codes: Option<Vec<String>>,
    /// `success`, or `error` when the operation failed. These errors return `200 OK` with the
    /// reason in `error`: always check `result`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<AddCodesSuccessResponseResult>,
    /// Why the operation failed. Present only when `result` is `error`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl AddCodesSuccessResponse {
    pub fn builder() -> AddCodesSuccessResponseBuilder {
        <AddCodesSuccessResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AddCodesSuccessResponseBuilder {
    coupon: Option<String>,
    codes: Option<Vec<String>>,
    result: Option<AddCodesSuccessResponseResult>,
    error: Option<String>,
}

impl AddCodesSuccessResponseBuilder {
    pub fn coupon(mut self, value: impl Into<String>) -> Self {
        self.coupon = Some(value.into());
        self
    }

    pub fn codes(mut self, value: Vec<String>) -> Self {
        self.codes = Some(value);
        self
    }

    pub fn result(mut self, value: AddCodesSuccessResponseResult) -> Self {
        self.result = Some(value);
        self
    }

    pub fn error(mut self, value: impl Into<String>) -> Self {
        self.error = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AddCodesSuccessResponse`].
    pub fn build(self) -> Result<AddCodesSuccessResponse, BuildError> {
        Ok(AddCodesSuccessResponse {
            coupon: self.coupon,
            codes: self.codes,
            result: self.result,
            error: self.error,
        })
    }
}
