pub use crate::prelude::*;

/// Availability period for the pricing.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetProductPriceSuccessResponseProductsItemPricingUsAvailable {
    /// The start date of the pricing availability.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<String>,
    /// The end date of the pricing availability.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<String>,
}

impl GetProductPriceSuccessResponseProductsItemPricingUsAvailable {
    pub fn builder() -> GetProductPriceSuccessResponseProductsItemPricingUsAvailableBuilder {
        <GetProductPriceSuccessResponseProductsItemPricingUsAvailableBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetProductPriceSuccessResponseProductsItemPricingUsAvailableBuilder {
    start: Option<String>,
    end: Option<String>,
}

impl GetProductPriceSuccessResponseProductsItemPricingUsAvailableBuilder {
    pub fn start(mut self, value: impl Into<String>) -> Self {
        self.start = Some(value.into());
        self
    }

    pub fn end(mut self, value: impl Into<String>) -> Self {
        self.end = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetProductPriceSuccessResponseProductsItemPricingUsAvailable`].
    pub fn build(
        self,
    ) -> Result<GetProductPriceSuccessResponseProductsItemPricingUsAvailable, BuildError> {
        Ok(
            GetProductPriceSuccessResponseProductsItemPricingUsAvailable {
                start: self.start,
                end: self.end,
            },
        )
    }
}
