pub use crate::prelude::*;

/// Pricing details of the add-on.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct EstimateSubscriptionSuccessResponseCurrentPlanAddonsItemPricing {
    /// Price of the add-on by currency.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price: Option<EstimateSubscriptionSuccessResponseCurrentPlanAddonsItemPricingPrice>,
}

impl EstimateSubscriptionSuccessResponseCurrentPlanAddonsItemPricing {
    pub fn builder() -> EstimateSubscriptionSuccessResponseCurrentPlanAddonsItemPricingBuilder {
        <EstimateSubscriptionSuccessResponseCurrentPlanAddonsItemPricingBuilder as Default>::default(
        )
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EstimateSubscriptionSuccessResponseCurrentPlanAddonsItemPricingBuilder {
    price: Option<EstimateSubscriptionSuccessResponseCurrentPlanAddonsItemPricingPrice>,
}

impl EstimateSubscriptionSuccessResponseCurrentPlanAddonsItemPricingBuilder {
    pub fn price(
        mut self,
        value: EstimateSubscriptionSuccessResponseCurrentPlanAddonsItemPricingPrice,
    ) -> Self {
        self.price = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EstimateSubscriptionSuccessResponseCurrentPlanAddonsItemPricing`].
    pub fn build(
        self,
    ) -> Result<EstimateSubscriptionSuccessResponseCurrentPlanAddonsItemPricing, BuildError> {
        Ok(EstimateSubscriptionSuccessResponseCurrentPlanAddonsItemPricing { price: self.price })
    }
}
