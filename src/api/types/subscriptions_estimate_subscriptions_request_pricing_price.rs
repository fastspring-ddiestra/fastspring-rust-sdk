pub use crate::prelude::*;

/// Per-currency price map for the subscription.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct EstimateSubscriptionsRequestPricingPrice {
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

impl EstimateSubscriptionsRequestPricingPrice {
    pub fn builder() -> EstimateSubscriptionsRequestPricingPriceBuilder {
        <EstimateSubscriptionsRequestPricingPriceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EstimateSubscriptionsRequestPricingPriceBuilder {
    usd: Option<f64>,
    eur: Option<f64>,
}

impl EstimateSubscriptionsRequestPricingPriceBuilder {
    pub fn usd(mut self, value: f64) -> Self {
        self.usd = Some(value);
        self
    }

    pub fn eur(mut self, value: f64) -> Self {
        self.eur = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EstimateSubscriptionsRequestPricingPrice`].
    pub fn build(self) -> Result<EstimateSubscriptionsRequestPricingPrice, BuildError> {
        Ok(EstimateSubscriptionsRequestPricingPrice {
            usd: self.usd,
            eur: self.eur,
        })
    }
}
