pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CouponRequest {
    /// Unique coupon path identifier. Accepts alphanumeric characters, hyphens, and underscores only.
    #[serde(default)]
    pub coupon: String,
    /// **(Beta)** Applies the discount to the entire order subtotal
    /// rather than individual line items. The discount is proportionally
    /// allocated across eligible items, excluding add-ons and fees.
    /// Taxes are calculated after the discount is applied.
    ///
    /// **This field is part of the closed, invite-only Order-Level
    /// Coupons beta.** Only accounts enrolled in the beta can set this
    /// field to `true`.
    ///
    /// When `true`, the following values are server-enforced regardless
    /// of what is sent in the request:
    ///
    /// | Field | Enforced value |
    /// |---|---|
    /// | `combine` | `true` |
    /// | `applyDiscountImmediately` | `true` |
    /// | `discountPeriodCount` | `1` |
    ///
    /// The `discount.type` must be `flat` when `orderLevelDiscount`
    /// is `true`.
    #[serde(rename = "orderLevelDiscount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_level_discount: Option<bool>,
    /// Enables multi-tier discount mode for tiered subscription offers.
    /// When `true`, the `discounts` array is required in place of the
    /// `discount` object. Cannot be `true` if `orderLevelDiscount`
    /// is `true`.
    #[serde(rename = "hasMultiDiscount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_multi_discount: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount: Option<DiscountConfig>,
    /// Array of multi-tier discount configurations. Required when
    /// `hasMultiDiscount` is `true`. Tiers are automatically sorted
    /// descending by duration.
    ///
    /// Constraints:
    /// - Must contain between 2 and 25 tiers.
    /// - A product path may only appear in one tier.
    /// - At most one tier may omit the `products` array (applies to
    /// all products).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discounts: Option<Vec<MultiDiscountTier>>,
    /// Number of billing periods the discount applies to. Accepts
    /// values from `0` to `365`. `0` is treated as unlimited and
    /// stored as `null` in the response.
    ///
    /// Ignored and forced to `1` when `orderLevelDiscount` is `true`.
    #[serde(rename = "discountPeriodCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_period_count: Option<i64>,
    /// Applies the discount starting in the first billing period rather
    /// than the next renewal period. Requires a feature flag on your
    /// account.
    ///
    /// Ignored and forced to `true` when `orderLevelDiscount` is `true`.
    #[serde(rename = "applyDiscountImmediately")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub apply_discount_immediately: Option<bool>,
    /// Allows this discount to stack with other active discounts. Forced to `true` when `orderLevelDiscount` is `true`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub combine: Option<bool>,
    /// Automatically selects the most favorable discount for the
    /// customer when multiple discounts are applicable. Only applies
    /// when `combine` is `false`. Requires a feature flag on your
    /// account.
    ///
    /// **Note:** This field is accepted without error but has no effect
    /// until the feature flag is enabled. It is not returned in GET
    /// responses.
    #[serde(rename = "autoSelectDiscount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_select_discount: Option<bool>,
    /// Localized description of the discount, visible to customers at
    /// checkout. Provide each translation as a key-value pair using the
    /// ISO 639-1 language code as the key (e.g. `en`, `de`, `fr`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<CouponRequestReason>,
    /// Maximum number of times this discount can be applied across all
    /// customers and codes. `0` means unlimited.
    ///
    /// **Note:** This value is returned as a string in GET responses.
    /// `0` sent → `""` received. Both represent unlimited.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available: Option<Availability>,
    /// Coupon codes that activate this discount at checkout.
    ///
    /// **Code handling**
    ///
    /// - **Case:** Codes are normalized to uppercase on storage.
    /// `summer10` and `SUMMER10` are stored as the same code.
    /// - **Duplicates:** Duplicate codes within this array are
    /// accepted without error and echoed verbatim in the response,
    /// but storage silently dedupes (case-insensitively) to a
    /// single entry per unique code. Call
    /// `GET /coupons/{coupon_id}/codes` after the write to
    /// confirm the stored state.
    /// - **Format:** Alphanumeric characters, hyphens, and
    /// underscores only. Spaces and other special characters are
    /// rejected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codes: Option<Vec<String>>,
    /// Product path identifiers this discount applies to. An empty array applies the discount to all eligible products.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub products: Option<Vec<String>>,
}

impl CouponRequest {
    pub fn builder() -> CouponRequestBuilder {
        <CouponRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CouponRequestBuilder {
    coupon: Option<String>,
    order_level_discount: Option<bool>,
    has_multi_discount: Option<bool>,
    discount: Option<DiscountConfig>,
    discounts: Option<Vec<MultiDiscountTier>>,
    discount_period_count: Option<i64>,
    apply_discount_immediately: Option<bool>,
    combine: Option<bool>,
    auto_select_discount: Option<bool>,
    reason: Option<CouponRequestReason>,
    limit: Option<i64>,
    available: Option<Availability>,
    codes: Option<Vec<String>>,
    products: Option<Vec<String>>,
}

impl CouponRequestBuilder {
    pub fn coupon(mut self, value: impl Into<String>) -> Self {
        self.coupon = Some(value.into());
        self
    }

    pub fn order_level_discount(mut self, value: bool) -> Self {
        self.order_level_discount = Some(value);
        self
    }

    pub fn has_multi_discount(mut self, value: bool) -> Self {
        self.has_multi_discount = Some(value);
        self
    }

    pub fn discount(mut self, value: DiscountConfig) -> Self {
        self.discount = Some(value);
        self
    }

    pub fn discounts(mut self, value: Vec<MultiDiscountTier>) -> Self {
        self.discounts = Some(value);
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

    pub fn auto_select_discount(mut self, value: bool) -> Self {
        self.auto_select_discount = Some(value);
        self
    }

    pub fn reason(mut self, value: CouponRequestReason) -> Self {
        self.reason = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn available(mut self, value: Availability) -> Self {
        self.available = Some(value);
        self
    }

    pub fn codes(mut self, value: Vec<String>) -> Self {
        self.codes = Some(value);
        self
    }

    pub fn products(mut self, value: Vec<String>) -> Self {
        self.products = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CouponRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`coupon`](CouponRequestBuilder::coupon)
    pub fn build(self) -> Result<CouponRequest, BuildError> {
        Ok(CouponRequest {
            coupon: self
                .coupon
                .ok_or_else(|| BuildError::missing_field("coupon"))?,
            order_level_discount: self.order_level_discount,
            has_multi_discount: self.has_multi_discount,
            discount: self.discount,
            discounts: self.discounts,
            discount_period_count: self.discount_period_count,
            apply_discount_immediately: self.apply_discount_immediately,
            combine: self.combine,
            auto_select_discount: self.auto_select_discount,
            reason: self.reason,
            limit: self.limit,
            available: self.available,
            codes: self.codes,
            products: self.products,
        })
    }
}
