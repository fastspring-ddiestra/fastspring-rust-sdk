pub use crate::prelude::*;

/// Pricing details for the product in different regions.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GetAllProductPriceSuccessResponseProductsItemPricing {
    /// Pricing details for the US region.
    #[serde(rename = "US")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub us: Option<GetAllProductPriceSuccessResponseProductsItemPricingUs>,
}

impl GetAllProductPriceSuccessResponseProductsItemPricing {
    pub fn builder() -> GetAllProductPriceSuccessResponseProductsItemPricingBuilder {
        <GetAllProductPriceSuccessResponseProductsItemPricingBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetAllProductPriceSuccessResponseProductsItemPricingBuilder {
    us: Option<GetAllProductPriceSuccessResponseProductsItemPricingUs>,
}

impl GetAllProductPriceSuccessResponseProductsItemPricingBuilder {
    pub fn us(mut self, value: GetAllProductPriceSuccessResponseProductsItemPricingUs) -> Self {
        self.us = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetAllProductPriceSuccessResponseProductsItemPricing`].
    pub fn build(self) -> Result<GetAllProductPriceSuccessResponseProductsItemPricing, BuildError> {
        Ok(GetAllProductPriceSuccessResponseProductsItemPricing { us: self.us })
    }
}
