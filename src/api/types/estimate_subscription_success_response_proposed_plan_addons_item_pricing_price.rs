pub use crate::prelude::*;

/// Price of the add-on by currency.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct EstimateSubscriptionSuccessResponseProposedPlanAddonsItemPricingPrice {
    /// Price of the add-on in USD.
    #[serde(rename = "USD")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub usd: Option<f64>,
}

impl EstimateSubscriptionSuccessResponseProposedPlanAddonsItemPricingPrice {
    pub fn builder() -> EstimateSubscriptionSuccessResponseProposedPlanAddonsItemPricingPriceBuilder
    {
        <EstimateSubscriptionSuccessResponseProposedPlanAddonsItemPricingPriceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EstimateSubscriptionSuccessResponseProposedPlanAddonsItemPricingPriceBuilder {
    usd: Option<f64>,
}

impl EstimateSubscriptionSuccessResponseProposedPlanAddonsItemPricingPriceBuilder {
    pub fn usd(mut self, value: f64) -> Self {
        self.usd = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EstimateSubscriptionSuccessResponseProposedPlanAddonsItemPricingPrice`].
    pub fn build(
        self,
    ) -> Result<EstimateSubscriptionSuccessResponseProposedPlanAddonsItemPricingPrice, BuildError>
    {
        Ok(EstimateSubscriptionSuccessResponseProposedPlanAddonsItemPricingPrice { usd: self.usd })
    }
}
