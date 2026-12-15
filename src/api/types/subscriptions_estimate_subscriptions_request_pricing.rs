pub use crate::prelude::*;

/// Pricing details for the subscription.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct EstimateSubscriptionsRequestPricing {
    /// Per-currency price map for the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price: Option<EstimateSubscriptionsRequestPricingPrice>,
}

impl EstimateSubscriptionsRequestPricing {
    pub fn builder() -> EstimateSubscriptionsRequestPricingBuilder {
        <EstimateSubscriptionsRequestPricingBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EstimateSubscriptionsRequestPricingBuilder {
    price: Option<EstimateSubscriptionsRequestPricingPrice>,
}

impl EstimateSubscriptionsRequestPricingBuilder {
    pub fn price(mut self, value: EstimateSubscriptionsRequestPricingPrice) -> Self {
        self.price = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EstimateSubscriptionsRequestPricing`].
    pub fn build(self) -> Result<EstimateSubscriptionsRequestPricing, BuildError> {
        Ok(EstimateSubscriptionsRequestPricing { price: self.price })
    }
}
