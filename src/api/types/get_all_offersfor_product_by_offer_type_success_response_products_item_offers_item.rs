pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetAllOffersforProductByOfferTypeSuccessResponseProductsItemOffersItem {
    /// The type of offer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<GetAllOffersforProductByOfferTypeSuccessResponseProductsItemOffersItemType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display:
        Option<GetAllOffersforProductByOfferTypeSuccessResponseProductsItemOffersItemDisplay>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<String>>,
}

impl GetAllOffersforProductByOfferTypeSuccessResponseProductsItemOffersItem {
    pub fn builder() -> GetAllOffersforProductByOfferTypeSuccessResponseProductsItemOffersItemBuilder
    {
        <GetAllOffersforProductByOfferTypeSuccessResponseProductsItemOffersItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetAllOffersforProductByOfferTypeSuccessResponseProductsItemOffersItemBuilder {
    r#type: Option<GetAllOffersforProductByOfferTypeSuccessResponseProductsItemOffersItemType>,
    display: Option<GetAllOffersforProductByOfferTypeSuccessResponseProductsItemOffersItemDisplay>,
    items: Option<Vec<String>>,
}

impl GetAllOffersforProductByOfferTypeSuccessResponseProductsItemOffersItemBuilder {
    pub fn r#type(
        mut self,
        value: GetAllOffersforProductByOfferTypeSuccessResponseProductsItemOffersItemType,
    ) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn display(
        mut self,
        value: GetAllOffersforProductByOfferTypeSuccessResponseProductsItemOffersItemDisplay,
    ) -> Self {
        self.display = Some(value);
        self
    }

    pub fn items(mut self, value: Vec<String>) -> Self {
        self.items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetAllOffersforProductByOfferTypeSuccessResponseProductsItemOffersItem`].
    pub fn build(
        self,
    ) -> Result<GetAllOffersforProductByOfferTypeSuccessResponseProductsItemOffersItem, BuildError>
    {
        Ok(
            GetAllOffersforProductByOfferTypeSuccessResponseProductsItemOffersItem {
                r#type: self.r#type,
                display: self.display,
                items: self.items,
            },
        )
    }
}
