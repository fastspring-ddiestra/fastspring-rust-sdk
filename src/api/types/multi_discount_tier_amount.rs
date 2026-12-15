pub use crate::prelude::*;

/// Per-currency flat discount amounts for this tier. Required when `type` is `flat`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct MultiDiscountTierAmount {
    #[serde(rename = "USD")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub usd: Option<f64>,
    #[serde(rename = "EUR")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub eur: Option<f64>,
    #[serde(rename = "GBP")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub gbp: Option<f64>,
}

impl MultiDiscountTierAmount {
    pub fn builder() -> MultiDiscountTierAmountBuilder {
        <MultiDiscountTierAmountBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MultiDiscountTierAmountBuilder {
    usd: Option<f64>,
    eur: Option<f64>,
    gbp: Option<f64>,
}

impl MultiDiscountTierAmountBuilder {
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

    /// Consumes the builder and constructs a [`MultiDiscountTierAmount`].
    pub fn build(self) -> Result<MultiDiscountTierAmount, BuildError> {
        Ok(MultiDiscountTierAmount {
            usd: self.usd,
            eur: self.eur,
            gbp: self.gbp,
        })
    }
}
