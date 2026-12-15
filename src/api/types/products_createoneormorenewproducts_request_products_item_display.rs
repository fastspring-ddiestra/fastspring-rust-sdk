pub use crate::prelude::*;

/// Display information for the product in different languages.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateoneormorenewproductsRequestProductsItemDisplay {
    /// The product's name in English.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub en: Option<String>,
}

impl CreateoneormorenewproductsRequestProductsItemDisplay {
    pub fn builder() -> CreateoneormorenewproductsRequestProductsItemDisplayBuilder {
        <CreateoneormorenewproductsRequestProductsItemDisplayBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateoneormorenewproductsRequestProductsItemDisplayBuilder {
    en: Option<String>,
}

impl CreateoneormorenewproductsRequestProductsItemDisplayBuilder {
    pub fn en(mut self, value: impl Into<String>) -> Self {
        self.en = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateoneormorenewproductsRequestProductsItemDisplay`].
    pub fn build(self) -> Result<CreateoneormorenewproductsRequestProductsItemDisplay, BuildError> {
        Ok(CreateoneormorenewproductsRequestProductsItemDisplay { en: self.en })
    }
}
