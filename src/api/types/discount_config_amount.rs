pub use crate::prelude::*;

/// Per-currency flat discount amounts. Required when `type` is `flat`. All values must be greater than `0`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct DiscountConfigAmount {
    /// US Dollar amount.
    #[serde(rename = "USD")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub usd: Option<f64>,
    /// Euro amount.
    #[serde(rename = "EUR")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub eur: Option<f64>,
    /// British Pound amount.
    #[serde(rename = "GBP")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub gbp: Option<f64>,
}

impl DiscountConfigAmount {
    pub fn builder() -> DiscountConfigAmountBuilder {
        <DiscountConfigAmountBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DiscountConfigAmountBuilder {
    usd: Option<f64>,
    eur: Option<f64>,
    gbp: Option<f64>,
}

impl DiscountConfigAmountBuilder {
    pub fn usd(mut self, value: f64) -> Self {
        self.usd = Some(value);
        self
    }

    pub fn eur(mut self, value: f64) -> Self {
        self.eur = Some(value);
        self
    }

    pub fn gbp(mut self, value: f64) -> Self {
        self.gbp = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DiscountConfigAmount`].
    pub fn build(self) -> Result<DiscountConfigAmount, BuildError> {
        Ok(DiscountConfigAmount {
            usd: self.usd,
            eur: self.eur,
            gbp: self.gbp,
        })
    }
}
