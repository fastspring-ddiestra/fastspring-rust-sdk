pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateoneormorenewproductsRequestProductsItemDescription {
    /// A brief summary of the product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<CreateoneormorenewproductsRequestProductsItemDescriptionSummary>,
    /// A call to action related to the product, prompting the customer to take an action (e.g., purchase, learn more).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<CreateoneormorenewproductsRequestProductsItemDescriptionAction>,
    /// A full detailed description of the product, often used for more in-depth product information.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full: Option<CreateoneormorenewproductsRequestProductsItemDescriptionFull>,
}

impl CreateoneormorenewproductsRequestProductsItemDescription {
    pub fn builder() -> CreateoneormorenewproductsRequestProductsItemDescriptionBuilder {
        <CreateoneormorenewproductsRequestProductsItemDescriptionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateoneormorenewproductsRequestProductsItemDescriptionBuilder {
    summary: Option<CreateoneormorenewproductsRequestProductsItemDescriptionSummary>,
    action: Option<CreateoneormorenewproductsRequestProductsItemDescriptionAction>,
    full: Option<CreateoneormorenewproductsRequestProductsItemDescriptionFull>,
}

impl CreateoneormorenewproductsRequestProductsItemDescriptionBuilder {
    pub fn summary(
        mut self,
        value: CreateoneormorenewproductsRequestProductsItemDescriptionSummary,
    ) -> Self {
        self.summary = Some(value);
        self
    }

    pub fn action(
        mut self,
        value: CreateoneormorenewproductsRequestProductsItemDescriptionAction,
    ) -> Self {
        self.action = Some(value);
        self
    }

    pub fn full(
        mut self,
        value: CreateoneormorenewproductsRequestProductsItemDescriptionFull,
    ) -> Self {
        self.full = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateoneormorenewproductsRequestProductsItemDescription`].
    pub fn build(
        self,
    ) -> Result<CreateoneormorenewproductsRequestProductsItemDescription, BuildError> {
        Ok(CreateoneormorenewproductsRequestProductsItemDescription {
            summary: self.summary,
            action: self.action,
            full: self.full,
        })
    }
}
