pub use crate::prelude::*;

/// Display information for the product in different languages.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetProductsByPthProductsItemDisplay {
    /// The product's name in English.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub en: Option<String>,
}

impl GetProductsByPthProductsItemDisplay {
    pub fn builder() -> GetProductsByPthProductsItemDisplayBuilder {
        <GetProductsByPthProductsItemDisplayBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetProductsByPthProductsItemDisplayBuilder {
    en: Option<String>,
}

impl GetProductsByPthProductsItemDisplayBuilder {
    pub fn en(mut self, value: impl Into<String>) -> Self {
        self.en = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetProductsByPthProductsItemDisplay`].
    pub fn build(self) -> Result<GetProductsByPthProductsItemDisplay, BuildError> {
        Ok(GetProductsByPthProductsItemDisplay { en: self.en })
    }
}
