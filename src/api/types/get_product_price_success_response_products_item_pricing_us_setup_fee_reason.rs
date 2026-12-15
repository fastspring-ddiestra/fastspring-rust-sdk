pub use crate::prelude::*;

/// Reason for the setup fee.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetProductPriceSuccessResponseProductsItemPricingUsSetupFeeReason {
    /// The reason for the setup fee in English.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub en: Option<String>,
}

impl GetProductPriceSuccessResponseProductsItemPricingUsSetupFeeReason {
    pub fn builder() -> GetProductPriceSuccessResponseProductsItemPricingUsSetupFeeReasonBuilder {
        <GetProductPriceSuccessResponseProductsItemPricingUsSetupFeeReasonBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetProductPriceSuccessResponseProductsItemPricingUsSetupFeeReasonBuilder {
    en: Option<String>,
}

impl GetProductPriceSuccessResponseProductsItemPricingUsSetupFeeReasonBuilder {
    pub fn en(mut self, value: impl Into<String>) -> Self {
        self.en = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetProductPriceSuccessResponseProductsItemPricingUsSetupFeeReason`].
    pub fn build(
        self,
    ) -> Result<GetProductPriceSuccessResponseProductsItemPricingUsSetupFeeReason, BuildError> {
        Ok(GetProductPriceSuccessResponseProductsItemPricingUsSetupFeeReason { en: self.en })
    }
}
