pub use crate::prelude::*;

/// Reason for the discount in various languages.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateoneormorenewproductsRequestProductsItemPricingDiscountReason {
    /// Discount reason in English.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub en: Option<String>,
}

impl CreateoneormorenewproductsRequestProductsItemPricingDiscountReason {
    pub fn builder() -> CreateoneormorenewproductsRequestProductsItemPricingDiscountReasonBuilder {
        <CreateoneormorenewproductsRequestProductsItemPricingDiscountReasonBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateoneormorenewproductsRequestProductsItemPricingDiscountReasonBuilder {
    en: Option<String>,
}

impl CreateoneormorenewproductsRequestProductsItemPricingDiscountReasonBuilder {
    pub fn en(mut self, value: impl Into<String>) -> Self {
        self.en = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateoneormorenewproductsRequestProductsItemPricingDiscountReason`].
    pub fn build(
        self,
    ) -> Result<CreateoneormorenewproductsRequestProductsItemPricingDiscountReason, BuildError>
    {
        Ok(CreateoneormorenewproductsRequestProductsItemPricingDiscountReason { en: self.en })
    }
}
