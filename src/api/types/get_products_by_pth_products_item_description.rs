pub use crate::prelude::*;

/// Description details for the product.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetProductsByPthProductsItemDescription {
    /// A brief summary of the product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<GetProductsByPthProductsItemDescriptionSummary>,
    /// A call to action related to the product, prompting the customer to take an action (e.g., purchase, learn more).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<GetProductsByPthProductsItemDescriptionAction>,
    /// A full detailed description of the product, often used for more in-depth product information.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full: Option<GetProductsByPthProductsItemDescriptionFull>,
}

impl GetProductsByPthProductsItemDescription {
    pub fn builder() -> GetProductsByPthProductsItemDescriptionBuilder {
        <GetProductsByPthProductsItemDescriptionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetProductsByPthProductsItemDescriptionBuilder {
    summary: Option<GetProductsByPthProductsItemDescriptionSummary>,
    action: Option<GetProductsByPthProductsItemDescriptionAction>,
    full: Option<GetProductsByPthProductsItemDescriptionFull>,
}

impl GetProductsByPthProductsItemDescriptionBuilder {
    pub fn summary(mut self, value: GetProductsByPthProductsItemDescriptionSummary) -> Self {
        self.summary = Some(value);
        self
    }

    pub fn action(mut self, value: GetProductsByPthProductsItemDescriptionAction) -> Self {
        self.action = Some(value);
        self
    }

    pub fn full(mut self, value: GetProductsByPthProductsItemDescriptionFull) -> Self {
        self.full = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetProductsByPthProductsItemDescription`].
    pub fn build(self) -> Result<GetProductsByPthProductsItemDescription, BuildError> {
        Ok(GetProductsByPthProductsItemDescription {
            summary: self.summary,
            action: self.action,
            full: self.full,
        })
    }
}
