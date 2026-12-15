pub use crate::prelude::*;

/// One-time setup fee details.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GetProductsByPthProductsItemPricingSetupFee {
    /// The price of the setup fee in different currencies.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price: Option<GetProductsByPthProductsItemPricingSetupFeePrice>,
    /// Title for the setup fee.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<GetProductsByPthProductsItemPricingSetupFeeTitle>,
}

impl GetProductsByPthProductsItemPricingSetupFee {
    pub fn builder() -> GetProductsByPthProductsItemPricingSetupFeeBuilder {
        <GetProductsByPthProductsItemPricingSetupFeeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetProductsByPthProductsItemPricingSetupFeeBuilder {
    price: Option<GetProductsByPthProductsItemPricingSetupFeePrice>,
    title: Option<GetProductsByPthProductsItemPricingSetupFeeTitle>,
}

impl GetProductsByPthProductsItemPricingSetupFeeBuilder {
    pub fn price(mut self, value: GetProductsByPthProductsItemPricingSetupFeePrice) -> Self {
        self.price = Some(value);
        self
    }

    pub fn title(mut self, value: GetProductsByPthProductsItemPricingSetupFeeTitle) -> Self {
        self.title = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetProductsByPthProductsItemPricingSetupFee`].
    pub fn build(self) -> Result<GetProductsByPthProductsItemPricingSetupFee, BuildError> {
        Ok(GetProductsByPthProductsItemPricingSetupFee {
            price: self.price,
            title: self.title,
        })
    }
}
