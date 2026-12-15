pub use crate::prelude::*;

/// Pricing details of the add-on.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct EstimateSubscriptionSuccessResponseProposedPlanAddonsItemPricing {
    /// Price of the add-on by currency.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price: Option<EstimateSubscriptionSuccessResponseProposedPlanAddonsItemPricingPrice>,
}

impl EstimateSubscriptionSuccessResponseProposedPlanAddonsItemPricing {
    pub fn builder() -> EstimateSubscriptionSuccessResponseProposedPlanAddonsItemPricingBuilder {
        <EstimateSubscriptionSuccessResponseProposedPlanAddonsItemPricingBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EstimateSubscriptionSuccessResponseProposedPlanAddonsItemPricingBuilder {
    price: Option<EstimateSubscriptionSuccessResponseProposedPlanAddonsItemPricingPrice>,
}

impl EstimateSubscriptionSuccessResponseProposedPlanAddonsItemPricingBuilder {
    pub fn price(
        mut self,
        value: EstimateSubscriptionSuccessResponseProposedPlanAddonsItemPricingPrice,
    ) -> Self {
        self.price = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EstimateSubscriptionSuccessResponseProposedPlanAddonsItemPricing`].
    pub fn build(
        self,
    ) -> Result<EstimateSubscriptionSuccessResponseProposedPlanAddonsItemPricing, BuildError> {
        Ok(EstimateSubscriptionSuccessResponseProposedPlanAddonsItemPricing { price: self.price })
    }
}
