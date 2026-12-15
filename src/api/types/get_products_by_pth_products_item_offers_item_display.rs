pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetProductsByPthProductsItemOffersItemDisplay {
    /// The message or description for the offer in English.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub en: Option<String>,
}

impl GetProductsByPthProductsItemOffersItemDisplay {
    pub fn builder() -> GetProductsByPthProductsItemOffersItemDisplayBuilder {
        <GetProductsByPthProductsItemOffersItemDisplayBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetProductsByPthProductsItemOffersItemDisplayBuilder {
    en: Option<String>,
}

impl GetProductsByPthProductsItemOffersItemDisplayBuilder {
    pub fn en(mut self, value: impl Into<String>) -> Self {
        self.en = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetProductsByPthProductsItemOffersItemDisplay`].
    pub fn build(self) -> Result<GetProductsByPthProductsItemOffersItemDisplay, BuildError> {
        Ok(GetProductsByPthProductsItemOffersItemDisplay { en: self.en })
    }
}
