pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GetAllProductPriceSuccessResponseProductsItem {
    /// The action performed to retrieve the pricing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The result of the action (e.g., success or error).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    /// The product path identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    /// Pricing details for the product in different regions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pricing: Option<GetAllProductPriceSuccessResponseProductsItemPricing>,
}

impl GetAllProductPriceSuccessResponseProductsItem {
    pub fn builder() -> GetAllProductPriceSuccessResponseProductsItemBuilder {
        <GetAllProductPriceSuccessResponseProductsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetAllProductPriceSuccessResponseProductsItemBuilder {
    action: Option<String>,
    result: Option<String>,
    product: Option<String>,
    pricing: Option<GetAllProductPriceSuccessResponseProductsItemPricing>,
}

impl GetAllProductPriceSuccessResponseProductsItemBuilder {
    pub fn action(mut self, value: impl Into<String>) -> Self {
        self.action = Some(value.into());
        self
    }

    pub fn result(mut self, value: impl Into<String>) -> Self {
        self.result = Some(value.into());
        self
    }

    pub fn product(mut self, value: impl Into<String>) -> Self {
        self.product = Some(value.into());
        self
    }

    pub fn pricing(mut self, value: GetAllProductPriceSuccessResponseProductsItemPricing) -> Self {
        self.pricing = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetAllProductPriceSuccessResponseProductsItem`].
    pub fn build(self) -> Result<GetAllProductPriceSuccessResponseProductsItem, BuildError> {
        Ok(GetAllProductPriceSuccessResponseProductsItem {
            action: self.action,
            result: self.result,
            product: self.product,
            pricing: self.pricing,
        })
    }
}
