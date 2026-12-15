pub use crate::prelude::*;

/// The price of the setup fee in different currencies.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GetProductsByPthProductsItemPricingSetupFeePrice {
    /// Price in USD.
    #[serde(rename = "USD")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub usd: Option<f64>,
}

impl GetProductsByPthProductsItemPricingSetupFeePrice {
    pub fn builder() -> GetProductsByPthProductsItemPricingSetupFeePriceBuilder {
        <GetProductsByPthProductsItemPricingSetupFeePriceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetProductsByPthProductsItemPricingSetupFeePriceBuilder {
    usd: Option<f64>,
}

impl GetProductsByPthProductsItemPricingSetupFeePriceBuilder {
    pub fn usd(mut self, value: f64) -> Self {
        self.usd = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetProductsByPthProductsItemPricingSetupFeePrice`].
    pub fn build(self) -> Result<GetProductsByPthProductsItemPricingSetupFeePrice, BuildError> {
        Ok(GetProductsByPthProductsItemPricingSetupFeePrice { usd: self.usd })
    }
}
