pub use crate::prelude::*;

/// Full coupon details.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CouponResponse {
    /// Unique coupon path identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coupon: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount: Option<DiscountResponseConfig>,
    /// Number of billing periods the discount applies to. `null` means unlimited.
    #[serde(rename = "discountPeriodCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_period_count: Option<i64>,
    /// Indicates the discount applies starting in the first billing
    /// period.
    ///
    /// **Note:** Only present in the response when `true`. Absence
    /// of this field indicates `false`.
    #[serde(rename = "applyDiscountImmediately")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub apply_discount_immediately: Option<bool>,
    /// Indicates whether this discount stacks with other active discounts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub combine: Option<bool>,
    /// **(Beta)** Indicates the discount applies to the entire order
    /// subtotal. Only returned for coupons created by accounts enrolled
    /// in the closed Order-Level Coupons beta.
    ///
    /// **Note:** Only present in the response when `true`. Absence
    /// of this field indicates `false`.
    #[serde(rename = "orderLevelDiscount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_level_discount: Option<bool>,
    /// Localized discount description. Returns `{}` when no reason is configured.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<HashMap<String, String>>,
    /// Maximum number of times this discount can be applied. Returns
    /// as a string. `""` means unlimited.
    ///
    /// **Note:** Sending `limit: 0` on create or update is stored
    /// and returned as `""`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<String>,
    /// Active date range for the coupon. Returns `{}` when no date restrictions are configured.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available: Option<CouponResponseAvailable>,
    /// Coupon codes associated with this coupon.
    ///
    /// **Code handling**
    ///
    /// - **Case:** Codes are normalized to uppercase on storage. A
    /// code submitted as `summer10` is stored and returned as
    /// `SUMMER10`. Case is not preserved — treat the uppercased
    /// form as canonical.
    /// - **Pagination:** Limited to 1,000 items on this endpoint.
    /// Use `GET /coupons/{coupon_id}/codes` to retrieve the
    /// full list for coupons with more than 1,000 codes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codes: Option<Vec<String>>,
    /// Product path identifiers this discount applies to. Returns an empty array if the discount applies to all products. Returns full product objects when the `expand` query parameter is `true`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub products: Option<Vec<serde_json::Value>>,
}

impl CouponResponse {
    pub fn builder() -> CouponResponseBuilder {
        <CouponResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CouponResponseBuilder {
    coupon: Option<String>,
    discount: Option<DiscountResponseConfig>,
    discount_period_count: Option<i64>,
    apply_discount_immediately: Option<bool>,
    combine: Option<bool>,
    order_level_discount: Option<bool>,
    reason: Option<HashMap<String, String>>,
    limit: Option<String>,
    available: Option<CouponResponseAvailable>,
    codes: Option<Vec<String>>,
    products: Option<Vec<serde_json::Value>>,
}

impl CouponResponseBuilder {
    pub fn coupon(mut self, value: impl Into<String>) -> Self {
        self.coupon = Some(value.into());
        self
    }

    pub fn discount(mut self, value: DiscountResponseConfig) -> Self {
        self.discount = Some(value);
        self
    }

    pub fn discount_period_count(mut self, value: i64) -> Self {
        self.discount_period_count = Some(value);
        self
    }

    pub fn apply_discount_immediately(mut self, value: bool) -> Self {
        self.apply_discount_immediately = Some(value);
        self
    }

    pub fn combine(mut self, value: bool) -> Self {
        self.combine = Some(value);
        self
    }

    pub fn order_level_discount(mut self, value: bool) -> Self {
        self.order_level_discount = Some(value);
        self
    }

    pub fn reason(mut self, value: HashMap<String, String>) -> Self {
        self.reason = Some(value);
        self
    }

    pub fn limit(mut self, value: impl Into<String>) -> Self {
        self.limit = Some(value.into());
        self
    }

    pub fn available(mut self, value: CouponResponseAvailable) -> Self {
        self.available = Some(value);
        self
    }

    pub fn codes(mut self, value: Vec<String>) -> Self {
        self.codes = Some(value);
        self
    }

    pub fn products(mut self, value: Vec<serde_json::Value>) -> Self {
        self.products = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CouponResponse`].
    pub fn build(self) -> Result<CouponResponse, BuildError> {
        Ok(CouponResponse {
            coupon: self.coupon,
            discount: self.discount,
            discount_period_count: self.discount_period_count,
            apply_discount_immediately: self.apply_discount_immediately,
            combine: self.combine,
            order_level_discount: self.order_level_discount,
            reason: self.reason,
            limit: self.limit,
            available: self.available,
            codes: self.codes,
            products: self.products,
        })
    }
}
