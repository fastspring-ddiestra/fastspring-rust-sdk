pub use crate::prelude::*;

/// Price of the add-on by currency.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct EstimateSubscriptionSuccessResponseCurrentPlanAddonsItemPricingPrice {
    /// Price of the add-on in USD.
    #[serde(rename = "USD")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub usd: Option<f64>,
}

impl EstimateSubscriptionSuccessResponseCurrentPlanAddonsItemPricingPrice {
    pub fn builder() -> EstimateSubscriptionSuccessResponseCurrentPlanAddonsItemPricingPriceBuilder
    {
        <EstimateSubscriptionSuccessResponseCurrentPlanAddonsItemPricingPriceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EstimateSubscriptionSuccessResponseCurrentPlanAddonsItemPricingPriceBuilder {
    usd: Option<f64>,
}

impl EstimateSubscriptionSuccessResponseCurrentPlanAddonsItemPricingPriceBuilder {
    pub fn usd(mut self, value: f64) -> Self {
        self.usd = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EstimateSubscriptionSuccessResponseCurrentPlanAddonsItemPricingPrice`].
    pub fn build(
        self,
    ) -> Result<EstimateSubscriptionSuccessResponseCurrentPlanAddonsItemPricingPrice, BuildError>
    {
        Ok(EstimateSubscriptionSuccessResponseCurrentPlanAddonsItemPricingPrice { usd: self.usd })
    }
}
