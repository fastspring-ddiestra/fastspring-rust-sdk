pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AddCodesRequest {
    /// Coupon codes to add to the coupon.
    ///
    /// **Code handling**
    ///
    /// - **Case:** Codes are normalized to uppercase on storage.
    /// `summer10` and `SUMMER10` are stored as the same code.
    /// - **Duplicates:** Duplicate codes within a single request do
    /// not cause the request to be rejected. The API accepts the
    /// request, returns `result: success`, and echoes every
    /// submitted code verbatim in the response. However, storage
    /// silently dedupes (case-insensitively) to a single entry per
    /// unique code. Call `GET /coupons/{coupon_id}/codes`
    /// after the write to confirm the stored state.
    /// - **Format:** Alphanumeric characters, hyphens, and
    /// underscores only. Spaces and other special characters are
    /// rejected.
    #[serde(default)]
    pub codes: Vec<String>,
}

impl AddCodesRequest {
    pub fn builder() -> AddCodesRequestBuilder {
        <AddCodesRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AddCodesRequestBuilder {
    codes: Option<Vec<String>>,
}

impl AddCodesRequestBuilder {
    pub fn codes(mut self, value: Vec<String>) -> Self {
        self.codes = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AddCodesRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`codes`](AddCodesRequestBuilder::codes)
    pub fn build(self) -> Result<AddCodesRequest, BuildError> {
        Ok(AddCodesRequest {
            codes: self
                .codes
                .ok_or_else(|| BuildError::missing_field("codes"))?,
        })
    }
}
