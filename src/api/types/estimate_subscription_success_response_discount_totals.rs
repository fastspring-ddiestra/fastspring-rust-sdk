pub use crate::prelude::*;

/// Discount amounts broken down by type.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct EstimateSubscriptionSuccessResponseDiscountTotals {
    /// Total discount from product-level pricing rules.
    #[serde(rename = "productLevelDiscountTotal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub product_level_discount_total: Option<f64>,
    /// Human-readable product-level discount total.
    #[serde(rename = "productLevelDiscountTotalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_level_discount_total_display: Option<String>,
    /// Total discount from applied coupon codes.
    #[serde(rename = "couponLevelDiscountTotal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub coupon_level_discount_total: Option<f64>,
    /// Human-readable coupon-level discount total.
    #[serde(rename = "couponLevelDiscountTotalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coupon_level_discount_total_display: Option<String>,
}

impl EstimateSubscriptionSuccessResponseDiscountTotals {
    pub fn builder() -> EstimateSubscriptionSuccessResponseDiscountTotalsBuilder {
        <EstimateSubscriptionSuccessResponseDiscountTotalsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EstimateSubscriptionSuccessResponseDiscountTotalsBuilder {
    product_level_discount_total: Option<f64>,
    product_level_discount_total_display: Option<String>,
    coupon_level_discount_total: Option<f64>,
    coupon_level_discount_total_display: Option<String>,
}

impl EstimateSubscriptionSuccessResponseDiscountTotalsBuilder {
    pub fn product_level_discount_total(mut self, value: f64) -> Self {
        self.product_level_discount_total = Some(value);
        self
    }

    pub fn product_level_discount_total_display(mut self, value: impl Into<String>) -> Self {
        self.product_level_discount_total_display = Some(value.into());
        self
    }

    pub fn coupon_level_discount_total(mut self, value: f64) -> Self {
        self.coupon_level_discount_total = Some(value);
        self
    }

    pub fn coupon_level_discount_total_display(mut self, value: impl Into<String>) -> Self {
        self.coupon_level_discount_total_display = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`EstimateSubscriptionSuccessResponseDiscountTotals`].
    pub fn build(self) -> Result<EstimateSubscriptionSuccessResponseDiscountTotals, BuildError> {
        Ok(EstimateSubscriptionSuccessResponseDiscountTotals {
            product_level_discount_total: self.product_level_discount_total,
            product_level_discount_total_display: self.product_level_discount_total_display,
            coupon_level_discount_total: self.coupon_level_discount_total,
            coupon_level_discount_total_display: self.coupon_level_discount_total_display,
        })
    }
}
