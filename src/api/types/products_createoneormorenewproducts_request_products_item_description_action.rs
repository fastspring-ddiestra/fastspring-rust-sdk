pub use crate::prelude::*;

/// A call to action related to the product, prompting the customer to take an action (e.g., purchase, learn more).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateoneormorenewproductsRequestProductsItemDescriptionAction {
    /// The action text in English.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub en: Option<String>,
}

impl CreateoneormorenewproductsRequestProductsItemDescriptionAction {
    pub fn builder() -> CreateoneormorenewproductsRequestProductsItemDescriptionActionBuilder {
        <CreateoneormorenewproductsRequestProductsItemDescriptionActionBuilder as Default>::default(
        )
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateoneormorenewproductsRequestProductsItemDescriptionActionBuilder {
    en: Option<String>,
}

impl CreateoneormorenewproductsRequestProductsItemDescriptionActionBuilder {
    pub fn en(mut self, value: impl Into<String>) -> Self {
        self.en = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateoneormorenewproductsRequestProductsItemDescriptionAction`].
    pub fn build(
        self,
    ) -> Result<CreateoneormorenewproductsRequestProductsItemDescriptionAction, BuildError> {
        Ok(CreateoneormorenewproductsRequestProductsItemDescriptionAction { en: self.en })
    }
}
