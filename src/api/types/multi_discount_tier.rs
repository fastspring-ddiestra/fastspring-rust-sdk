pub use crate::prelude::*;

/// A single discount tier within a multi-tier configuration.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct MultiDiscountTier {
    /// Discount type for this tier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<MultiDiscountTierType>,
    /// Percentage amount for this tier. Required when `type` is `percent`. Decimal values are accepted.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub percent: Option<f64>,
    /// Per-currency flat discount amounts for this tier. Required when `type` is `flat`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<MultiDiscountTierAmount>,
    /// Product path identifiers this tier applies to. Omit to apply this tier to all products. At most one tier per coupon may omit this field.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub products: Option<Vec<String>>,
    /// Number of billing periods this tier's discount applies to.
    #[serde(rename = "discountPeriodCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_period_count: Option<i64>,
    /// Applies this tier's discount starting in the first billing period rather than the next renewal period.
    #[serde(rename = "applyDiscountImmediately")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub apply_discount_immediately: Option<bool>,
}

impl MultiDiscountTier {
    pub fn builder() -> MultiDiscountTierBuilder {
        <MultiDiscountTierBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MultiDiscountTierBuilder {
    r#type: Option<MultiDiscountTierType>,
    percent: Option<f64>,
    amount: Option<MultiDiscountTierAmount>,
    products: Option<Vec<String>>,
    discount_period_count: Option<i64>,
    apply_discount_immediately: Option<bool>,
}

impl MultiDiscountTierBuilder {
    pub fn r#type(mut self, value: MultiDiscountTierType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn percent(mut self, value: f64) -> Self {
        self.percent = Some(value);
        self
    }

    pub fn amount(mut self, value: MultiDiscountTierAmount) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn products(mut self, value: Vec<String>) -> Self {
        self.products = Some(value);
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

    /// Consumes the builder and constructs a [`MultiDiscountTier`].
    pub fn build(self) -> Result<MultiDiscountTier, BuildError> {
        Ok(MultiDiscountTier {
            r#type: self.r#type,
            percent: self.percent,
            amount: self.amount,
            products: self.products,
            discount_period_count: self.discount_period_count,
            apply_discount_immediately: self.apply_discount_immediately,
        })
    }
}
