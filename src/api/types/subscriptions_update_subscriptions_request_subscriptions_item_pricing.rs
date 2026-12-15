pub use crate::prelude::*;

/// Pricing and discount details for the subscription.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateSubscriptionsRequestSubscriptionsItemPricing {
    /// Base price for the subscription in various currencies.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price: Option<UpdateSubscriptionsRequestSubscriptionsItemPricingPrice>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount: Option<DiscountSubscription>,
}

impl UpdateSubscriptionsRequestSubscriptionsItemPricing {
    pub fn builder() -> UpdateSubscriptionsRequestSubscriptionsItemPricingBuilder {
        <UpdateSubscriptionsRequestSubscriptionsItemPricingBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateSubscriptionsRequestSubscriptionsItemPricingBuilder {
    price: Option<UpdateSubscriptionsRequestSubscriptionsItemPricingPrice>,
    discount: Option<DiscountSubscription>,
}

impl UpdateSubscriptionsRequestSubscriptionsItemPricingBuilder {
    pub fn price(mut self, value: UpdateSubscriptionsRequestSubscriptionsItemPricingPrice) -> Self {
        self.price = Some(value);
        self
    }

    pub fn discount(mut self, value: DiscountSubscription) -> Self {
        self.discount = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateSubscriptionsRequestSubscriptionsItemPricing`].
    pub fn build(self) -> Result<UpdateSubscriptionsRequestSubscriptionsItemPricing, BuildError> {
        Ok(UpdateSubscriptionsRequestSubscriptionsItemPricing {
            price: self.price,
            discount: self.discount,
        })
    }
}
