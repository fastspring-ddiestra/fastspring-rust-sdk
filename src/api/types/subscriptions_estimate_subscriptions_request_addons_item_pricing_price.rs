pub use crate::prelude::*;

/// Per-currency price map for the add-on.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct EstimateSubscriptionsRequestAddonsItemPricingPrice {
    /// Price in USD.
    #[serde(rename = "USD")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub usd: Option<f64>,
    /// Price in EUR.
    #[serde(rename = "EUR")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub eur: Option<f64>,
}

impl EstimateSubscriptionsRequestAddonsItemPricingPrice {
    pub fn builder() -> EstimateSubscriptionsRequestAddonsItemPricingPriceBuilder {
        <EstimateSubscriptionsRequestAddonsItemPricingPriceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EstimateSubscriptionsRequestAddonsItemPricingPriceBuilder {
    usd: Option<f64>,
    eur: Option<f64>,
}

impl EstimateSubscriptionsRequestAddonsItemPricingPriceBuilder {
    pub fn usd(mut self, value: f64) -> Self {
        self.usd = Some(value);
        self
    }

    pub fn eur(mut self, value: f64) -> Self {
        self.eur = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EstimateSubscriptionsRequestAddonsItemPricingPrice`].
    pub fn build(self) -> Result<EstimateSubscriptionsRequestAddonsItemPricingPrice, BuildError> {
        Ok(EstimateSubscriptionsRequestAddonsItemPricingPrice {
            usd: self.usd,
            eur: self.eur,
        })
    }
}
