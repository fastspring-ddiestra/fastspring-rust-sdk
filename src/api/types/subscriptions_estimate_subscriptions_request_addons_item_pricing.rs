pub use crate::prelude::*;

/// Price override or discount for the add-on.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct EstimateSubscriptionsRequestAddonsItemPricing {
    /// Per-currency price map for the add-on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price: Option<EstimateSubscriptionsRequestAddonsItemPricingPrice>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount: Option<DiscountSubscription>,
}

impl EstimateSubscriptionsRequestAddonsItemPricing {
    pub fn builder() -> EstimateSubscriptionsRequestAddonsItemPricingBuilder {
        <EstimateSubscriptionsRequestAddonsItemPricingBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EstimateSubscriptionsRequestAddonsItemPricingBuilder {
    price: Option<EstimateSubscriptionsRequestAddonsItemPricingPrice>,
    discount: Option<DiscountSubscription>,
}

impl EstimateSubscriptionsRequestAddonsItemPricingBuilder {
    pub fn price(mut self, value: EstimateSubscriptionsRequestAddonsItemPricingPrice) -> Self {
        self.price = Some(value);
        self
    }

    pub fn discount(mut self, value: DiscountSubscription) -> Self {
        self.discount = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EstimateSubscriptionsRequestAddonsItemPricing`].
    pub fn build(self) -> Result<EstimateSubscriptionsRequestAddonsItemPricing, BuildError> {
        Ok(EstimateSubscriptionsRequestAddonsItemPricing {
            price: self.price,
            discount: self.discount,
        })
    }
}
