pub use crate::prelude::*;

/// Base price for the subscription in various currencies.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateSubscriptionsRequestSubscriptionsItemPricingPrice {
    /// Price in USD.
    #[serde(rename = "USD")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub usd: Option<f64>,
}

impl UpdateSubscriptionsRequestSubscriptionsItemPricingPrice {
    pub fn builder() -> UpdateSubscriptionsRequestSubscriptionsItemPricingPriceBuilder {
        <UpdateSubscriptionsRequestSubscriptionsItemPricingPriceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateSubscriptionsRequestSubscriptionsItemPricingPriceBuilder {
    usd: Option<f64>,
}

impl UpdateSubscriptionsRequestSubscriptionsItemPricingPriceBuilder {
    pub fn usd(mut self, value: f64) -> Self {
        self.usd = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateSubscriptionsRequestSubscriptionsItemPricingPrice`].
    pub fn build(
        self,
    ) -> Result<UpdateSubscriptionsRequestSubscriptionsItemPricingPrice, BuildError> {
        Ok(UpdateSubscriptionsRequestSubscriptionsItemPricingPrice { usd: self.usd })
    }
}
