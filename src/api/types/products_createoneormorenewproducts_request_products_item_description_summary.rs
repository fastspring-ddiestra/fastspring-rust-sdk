pub use crate::prelude::*;

/// A brief summary of the product.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateoneormorenewproductsRequestProductsItemDescriptionSummary {
    /// The summary of the product in English.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub en: Option<String>,
}

impl CreateoneormorenewproductsRequestProductsItemDescriptionSummary {
    pub fn builder() -> CreateoneormorenewproductsRequestProductsItemDescriptionSummaryBuilder {
        <CreateoneormorenewproductsRequestProductsItemDescriptionSummaryBuilder as Default>::default(
        )
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateoneormorenewproductsRequestProductsItemDescriptionSummaryBuilder {
    en: Option<String>,
}

impl CreateoneormorenewproductsRequestProductsItemDescriptionSummaryBuilder {
    pub fn en(mut self, value: impl Into<String>) -> Self {
        self.en = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateoneormorenewproductsRequestProductsItemDescriptionSummary`].
    pub fn build(
        self,
    ) -> Result<CreateoneormorenewproductsRequestProductsItemDescriptionSummary, BuildError> {
        Ok(CreateoneormorenewproductsRequestProductsItemDescriptionSummary { en: self.en })
    }
}
