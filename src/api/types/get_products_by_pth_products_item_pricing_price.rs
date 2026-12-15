pub use crate::prelude::*;

/// The price for the product in different currencies.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GetProductsByPthProductsItemPricingPrice {
    /// Price in USD.
    #[serde(rename = "USD")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub usd: Option<f64>,
}

impl GetProductsByPthProductsItemPricingPrice {
    pub fn builder() -> GetProductsByPthProductsItemPricingPriceBuilder {
        <GetProductsByPthProductsItemPricingPriceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetProductsByPthProductsItemPricingPriceBuilder {
    usd: Option<f64>,
}

impl GetProductsByPthProductsItemPricingPriceBuilder {
    pub fn usd(mut self, value: f64) -> Self {
        self.usd = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetProductsByPthProductsItemPricingPrice`].
    pub fn build(self) -> Result<GetProductsByPthProductsItemPricingPrice, BuildError> {
        Ok(GetProductsByPthProductsItemPricingPrice { usd: self.usd })
    }
}
