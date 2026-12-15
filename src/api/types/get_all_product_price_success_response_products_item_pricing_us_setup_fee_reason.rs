pub use crate::prelude::*;

/// Reason for the setup fee.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetAllProductPriceSuccessResponseProductsItemPricingUsSetupFeeReason {
    /// The reason for the setup fee in English.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub en: Option<String>,
}

impl GetAllProductPriceSuccessResponseProductsItemPricingUsSetupFeeReason {
    pub fn builder() -> GetAllProductPriceSuccessResponseProductsItemPricingUsSetupFeeReasonBuilder
    {
        <GetAllProductPriceSuccessResponseProductsItemPricingUsSetupFeeReasonBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetAllProductPriceSuccessResponseProductsItemPricingUsSetupFeeReasonBuilder {
    en: Option<String>,
}

impl GetAllProductPriceSuccessResponseProductsItemPricingUsSetupFeeReasonBuilder {
    pub fn en(mut self, value: impl Into<String>) -> Self {
        self.en = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetAllProductPriceSuccessResponseProductsItemPricingUsSetupFeeReason`].
    pub fn build(
        self,
    ) -> Result<GetAllProductPriceSuccessResponseProductsItemPricingUsSetupFeeReason, BuildError>
    {
        Ok(GetAllProductPriceSuccessResponseProductsItemPricingUsSetupFeeReason { en: self.en })
    }
}
