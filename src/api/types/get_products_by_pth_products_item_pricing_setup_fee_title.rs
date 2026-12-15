pub use crate::prelude::*;

/// Title for the setup fee.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetProductsByPthProductsItemPricingSetupFeeTitle {
    /// The title of the setup fee in English.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub en: Option<String>,
}

impl GetProductsByPthProductsItemPricingSetupFeeTitle {
    pub fn builder() -> GetProductsByPthProductsItemPricingSetupFeeTitleBuilder {
        <GetProductsByPthProductsItemPricingSetupFeeTitleBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetProductsByPthProductsItemPricingSetupFeeTitleBuilder {
    en: Option<String>,
}

impl GetProductsByPthProductsItemPricingSetupFeeTitleBuilder {
    pub fn en(mut self, value: impl Into<String>) -> Self {
        self.en = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetProductsByPthProductsItemPricingSetupFeeTitle`].
    pub fn build(self) -> Result<GetProductsByPthProductsItemPricingSetupFeeTitle, BuildError> {
        Ok(GetProductsByPthProductsItemPricingSetupFeeTitle { en: self.en })
    }
}
