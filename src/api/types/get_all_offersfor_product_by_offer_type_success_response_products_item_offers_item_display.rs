pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetAllOffersforProductByOfferTypeSuccessResponseProductsItemOffersItemDisplay {
    /// The offer description in English.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub en: Option<String>,
}

impl GetAllOffersforProductByOfferTypeSuccessResponseProductsItemOffersItemDisplay {
    pub fn builder(
    ) -> GetAllOffersforProductByOfferTypeSuccessResponseProductsItemOffersItemDisplayBuilder {
        <GetAllOffersforProductByOfferTypeSuccessResponseProductsItemOffersItemDisplayBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetAllOffersforProductByOfferTypeSuccessResponseProductsItemOffersItemDisplayBuilder {
    en: Option<String>,
}

impl GetAllOffersforProductByOfferTypeSuccessResponseProductsItemOffersItemDisplayBuilder {
    pub fn en(mut self, value: impl Into<String>) -> Self {
        self.en = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetAllOffersforProductByOfferTypeSuccessResponseProductsItemOffersItemDisplay`].
    pub fn build(
        self,
    ) -> Result<
        GetAllOffersforProductByOfferTypeSuccessResponseProductsItemOffersItemDisplay,
        BuildError,
    > {
        Ok(
            GetAllOffersforProductByOfferTypeSuccessResponseProductsItemOffersItemDisplay {
                en: self.en,
            },
        )
    }
}
