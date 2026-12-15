pub use crate::prelude::*;

/// Availability period for the pricing.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetAllProductPriceSuccessResponseProductsItemPricingUsAvailable {
    /// The start date of the pricing availability.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<String>,
    /// The end date of the pricing availability.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<String>,
}

impl GetAllProductPriceSuccessResponseProductsItemPricingUsAvailable {
    pub fn builder() -> GetAllProductPriceSuccessResponseProductsItemPricingUsAvailableBuilder {
        <GetAllProductPriceSuccessResponseProductsItemPricingUsAvailableBuilder as Default>::default(
        )
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetAllProductPriceSuccessResponseProductsItemPricingUsAvailableBuilder {
    start: Option<String>,
    end: Option<String>,
}

impl GetAllProductPriceSuccessResponseProductsItemPricingUsAvailableBuilder {
    pub fn start(mut self, value: impl Into<String>) -> Self {
        self.start = Some(value.into());
        self
    }

    pub fn end(mut self, value: impl Into<String>) -> Self {
        self.end = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetAllProductPriceSuccessResponseProductsItemPricingUsAvailable`].
    pub fn build(
        self,
    ) -> Result<GetAllProductPriceSuccessResponseProductsItemPricingUsAvailable, BuildError> {
        Ok(
            GetAllProductPriceSuccessResponseProductsItemPricingUsAvailable {
                start: self.start,
                end: self.end,
            },
        )
    }
}
