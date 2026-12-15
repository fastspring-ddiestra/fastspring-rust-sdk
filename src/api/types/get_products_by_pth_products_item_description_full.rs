pub use crate::prelude::*;

/// A full detailed description of the product, often used for more in-depth product information.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetProductsByPthProductsItemDescriptionFull {
    /// The full description of the product in English.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub en: Option<String>,
}

impl GetProductsByPthProductsItemDescriptionFull {
    pub fn builder() -> GetProductsByPthProductsItemDescriptionFullBuilder {
        <GetProductsByPthProductsItemDescriptionFullBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetProductsByPthProductsItemDescriptionFullBuilder {
    en: Option<String>,
}

impl GetProductsByPthProductsItemDescriptionFullBuilder {
    pub fn en(mut self, value: impl Into<String>) -> Self {
        self.en = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetProductsByPthProductsItemDescriptionFull`].
    pub fn build(self) -> Result<GetProductsByPthProductsItemDescriptionFull, BuildError> {
        Ok(GetProductsByPthProductsItemDescriptionFull { en: self.en })
    }
}
