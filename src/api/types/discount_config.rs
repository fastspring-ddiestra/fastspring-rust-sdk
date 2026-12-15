pub use crate::prelude::*;

/// Discount type and amount configuration.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct DiscountConfig {
    /// Discount type. **(Beta)** Must be `flat` when `orderLevelDiscount` is `true`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<DiscountConfigType>,
    /// Percentage amount to discount. Required when `type` is `percent`. Decimal values are accepted.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub percent: Option<f64>,
    /// Per-currency flat discount amounts. Required when `type` is `flat`. All values must be greater than `0`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<DiscountConfigAmount>,
}

impl DiscountConfig {
    pub fn builder() -> DiscountConfigBuilder {
        <DiscountConfigBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DiscountConfigBuilder {
    r#type: Option<DiscountConfigType>,
    percent: Option<f64>,
    amount: Option<DiscountConfigAmount>,
}

impl DiscountConfigBuilder {
    pub fn r#type(mut self, value: DiscountConfigType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn percent(mut self, value: f64) -> Self {
        self.percent = Some(value);
        self
    }

    pub fn amount(mut self, value: DiscountConfigAmount) -> Self {
        self.amount = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DiscountConfig`].
    pub fn build(self) -> Result<DiscountConfig, BuildError> {
        Ok(DiscountConfig {
            r#type: self.r#type,
            percent: self.percent,
            amount: self.amount,
        })
    }
}
