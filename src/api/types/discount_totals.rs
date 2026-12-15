pub use crate::prelude::*;

/// Summary of discount totals.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct DiscountTotals {
    /// Total product-level discounts.
    #[serde(rename = "productLevelDiscountTotal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub product_level_discount_total: Option<f64>,
    /// Formatted total product-level discounts.
    #[serde(rename = "productLevelDiscountTotalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_level_discount_total_display: Option<String>,
    /// Total coupon-level discounts.
    #[serde(rename = "couponLevelDiscountTotal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub coupon_level_discount_total: Option<f64>,
    /// Formatted total coupon-level discounts.
    #[serde(rename = "couponLevelDiscountTotalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coupon_level_discount_total_display: Option<String>,
}

impl DiscountTotals {
    pub fn builder() -> DiscountTotalsBuilder {
        <DiscountTotalsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DiscountTotalsBuilder {
    product_level_discount_total: Option<f64>,
    product_level_discount_total_display: Option<String>,
    coupon_level_discount_total: Option<f64>,
    coupon_level_discount_total_display: Option<String>,
}

impl DiscountTotalsBuilder {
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

    /// Consumes the builder and constructs a [`DiscountTotals`].
    pub fn build(self) -> Result<DiscountTotals, BuildError> {
        Ok(DiscountTotals {
            product_level_discount_total: self.product_level_discount_total,
            product_level_discount_total_display: self.product_level_discount_total_display,
            coupon_level_discount_total: self.coupon_level_discount_total,
            coupon_level_discount_total_display: self.coupon_level_discount_total_display,
        })
    }
}
