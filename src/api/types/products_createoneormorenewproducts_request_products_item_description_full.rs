pub use crate::prelude::*;

/// A full detailed description of the product, often used for more in-depth product information.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateoneormorenewproductsRequestProductsItemDescriptionFull {
    /// The full description of the product in English.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub en: Option<String>,
}

impl CreateoneormorenewproductsRequestProductsItemDescriptionFull {
    pub fn builder() -> CreateoneormorenewproductsRequestProductsItemDescriptionFullBuilder {
        <CreateoneormorenewproductsRequestProductsItemDescriptionFullBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateoneormorenewproductsRequestProductsItemDescriptionFullBuilder {
    en: Option<String>,
}

impl CreateoneormorenewproductsRequestProductsItemDescriptionFullBuilder {
    pub fn en(mut self, value: impl Into<String>) -> Self {
        self.en = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateoneormorenewproductsRequestProductsItemDescriptionFull`].
    pub fn build(
        self,
    ) -> Result<CreateoneormorenewproductsRequestProductsItemDescriptionFull, BuildError> {
        Ok(CreateoneormorenewproductsRequestProductsItemDescriptionFull { en: self.en })
    }
}
