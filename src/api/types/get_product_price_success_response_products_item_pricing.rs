pub use crate::prelude::*;

/// Pricing details for the product in different regions.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GetProductPriceSuccessResponseProductsItemPricing {
    /// Pricing details for the US region.
    #[serde(rename = "US")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub us: Option<GetProductPriceSuccessResponseProductsItemPricingUs>,
}

impl GetProductPriceSuccessResponseProductsItemPricing {
    pub fn builder() -> GetProductPriceSuccessResponseProductsItemPricingBuilder {
        <GetProductPriceSuccessResponseProductsItemPricingBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetProductPriceSuccessResponseProductsItemPricingBuilder {
    us: Option<GetProductPriceSuccessResponseProductsItemPricingUs>,
}

impl GetProductPriceSuccessResponseProductsItemPricingBuilder {
    pub fn us(mut self, value: GetProductPriceSuccessResponseProductsItemPricingUs) -> Self {
        self.us = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetProductPriceSuccessResponseProductsItemPricing`].
    pub fn build(self) -> Result<GetProductPriceSuccessResponseProductsItemPricing, BuildError> {
        Ok(GetProductPriceSuccessResponseProductsItemPricing { us: self.us })
    }
}
