pub use crate::prelude::*;

/// Pricing details for the add-on.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateSubscriptionsRequestSubscriptionsItemAddonsItemPricing {
    /// Price for the add-on in various currencies.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price: Option<UpdateSubscriptionsRequestSubscriptionsItemAddonsItemPricingPrice>,
}

impl UpdateSubscriptionsRequestSubscriptionsItemAddonsItemPricing {
    pub fn builder() -> UpdateSubscriptionsRequestSubscriptionsItemAddonsItemPricingBuilder {
        <UpdateSubscriptionsRequestSubscriptionsItemAddonsItemPricingBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateSubscriptionsRequestSubscriptionsItemAddonsItemPricingBuilder {
    price: Option<UpdateSubscriptionsRequestSubscriptionsItemAddonsItemPricingPrice>,
}

impl UpdateSubscriptionsRequestSubscriptionsItemAddonsItemPricingBuilder {
    pub fn price(
        mut self,
        value: UpdateSubscriptionsRequestSubscriptionsItemAddonsItemPricingPrice,
    ) -> Self {
        self.price = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateSubscriptionsRequestSubscriptionsItemAddonsItemPricing`].
    pub fn build(
        self,
    ) -> Result<UpdateSubscriptionsRequestSubscriptionsItemAddonsItemPricing, BuildError> {
        Ok(UpdateSubscriptionsRequestSubscriptionsItemAddonsItemPricing { price: self.price })
    }
}
