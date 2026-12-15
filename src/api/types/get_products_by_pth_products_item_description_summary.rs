pub use crate::prelude::*;

/// A brief summary of the product.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetProductsByPthProductsItemDescriptionSummary {
    /// The product summary in English.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub en: Option<String>,
}

impl GetProductsByPthProductsItemDescriptionSummary {
    pub fn builder() -> GetProductsByPthProductsItemDescriptionSummaryBuilder {
        <GetProductsByPthProductsItemDescriptionSummaryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetProductsByPthProductsItemDescriptionSummaryBuilder {
    en: Option<String>,
}

impl GetProductsByPthProductsItemDescriptionSummaryBuilder {
    pub fn en(mut self, value: impl Into<String>) -> Self {
        self.en = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetProductsByPthProductsItemDescriptionSummary`].
    pub fn build(self) -> Result<GetProductsByPthProductsItemDescriptionSummary, BuildError> {
        Ok(GetProductsByPthProductsItemDescriptionSummary { en: self.en })
    }
}
