pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateorupdateProductOffersRequestProductsItemOffersItemDisplay {
    /// The offer description in English.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub en: Option<String>,
}

impl CreateorupdateProductOffersRequestProductsItemOffersItemDisplay {
    pub fn builder() -> CreateorupdateProductOffersRequestProductsItemOffersItemDisplayBuilder {
        <CreateorupdateProductOffersRequestProductsItemOffersItemDisplayBuilder as Default>::default(
        )
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateorupdateProductOffersRequestProductsItemOffersItemDisplayBuilder {
    en: Option<String>,
}

impl CreateorupdateProductOffersRequestProductsItemOffersItemDisplayBuilder {
    pub fn en(mut self, value: impl Into<String>) -> Self {
        self.en = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateorupdateProductOffersRequestProductsItemOffersItemDisplay`].
    pub fn build(
        self,
    ) -> Result<CreateorupdateProductOffersRequestProductsItemOffersItemDisplay, BuildError> {
        Ok(CreateorupdateProductOffersRequestProductsItemOffersItemDisplay { en: self.en })
    }
}
