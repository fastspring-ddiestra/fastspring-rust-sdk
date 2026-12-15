pub use crate::prelude::*;

/// Price for the add-on in various currencies.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateSubscriptionsRequestSubscriptionsItemAddonsItemPricingPrice {
    /// Price in USD.
    #[serde(rename = "USD")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub usd: Option<f64>,
}

impl UpdateSubscriptionsRequestSubscriptionsItemAddonsItemPricingPrice {
    pub fn builder() -> UpdateSubscriptionsRequestSubscriptionsItemAddonsItemPricingPriceBuilder {
        <UpdateSubscriptionsRequestSubscriptionsItemAddonsItemPricingPriceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateSubscriptionsRequestSubscriptionsItemAddonsItemPricingPriceBuilder {
    usd: Option<f64>,
}

impl UpdateSubscriptionsRequestSubscriptionsItemAddonsItemPricingPriceBuilder {
    pub fn usd(mut self, value: f64) -> Self {
        self.usd = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateSubscriptionsRequestSubscriptionsItemAddonsItemPricingPrice`].
    pub fn build(
        self,
    ) -> Result<UpdateSubscriptionsRequestSubscriptionsItemAddonsItemPricingPrice, BuildError> {
        Ok(UpdateSubscriptionsRequestSubscriptionsItemAddonsItemPricingPrice { usd: self.usd })
    }
}
