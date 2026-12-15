pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CouponCodesResponse {
    /// Path identifier of the coupon.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coupon: Option<String>,
    /// All coupon codes associated with the coupon.
    ///
    /// **Note:** Codes are normalized to uppercase on storage and are
    /// always returned in uppercase, regardless of the case used when
    /// they were submitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codes: Option<Vec<String>>,
}

impl CouponCodesResponse {
    pub fn builder() -> CouponCodesResponseBuilder {
        <CouponCodesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CouponCodesResponseBuilder {
    coupon: Option<String>,
    codes: Option<Vec<String>>,
}

impl CouponCodesResponseBuilder {
    pub fn coupon(mut self, value: impl Into<String>) -> Self {
        self.coupon = Some(value.into());
        self
    }

    pub fn codes(mut self, value: Vec<String>) -> Self {
        self.codes = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CouponCodesResponse`].
    pub fn build(self) -> Result<CouponCodesResponse, BuildError> {
        Ok(CouponCodesResponse {
            coupon: self.coupon,
            codes: self.codes,
        })
    }
}
