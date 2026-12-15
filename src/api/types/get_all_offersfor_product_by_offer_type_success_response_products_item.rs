pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetAllOffersforProductByOfferTypeSuccessResponseProductsItem {
    /// The action performed to retrieve the offers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The result of the action (e.g., success or error).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    /// The product path ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offers: Option<Vec<GetAllOffersforProductByOfferTypeSuccessResponseProductsItemOffersItem>>,
}

impl GetAllOffersforProductByOfferTypeSuccessResponseProductsItem {
    pub fn builder() -> GetAllOffersforProductByOfferTypeSuccessResponseProductsItemBuilder {
        <GetAllOffersforProductByOfferTypeSuccessResponseProductsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetAllOffersforProductByOfferTypeSuccessResponseProductsItemBuilder {
    action: Option<String>,
    result: Option<String>,
    product: Option<String>,
    offers: Option<Vec<GetAllOffersforProductByOfferTypeSuccessResponseProductsItemOffersItem>>,
}

impl GetAllOffersforProductByOfferTypeSuccessResponseProductsItemBuilder {
    pub fn action(mut self, value: impl Into<String>) -> Self {
        self.action = Some(value.into());
        self
    }

    pub fn result(mut self, value: impl Into<String>) -> Self {
        self.result = Some(value.into());
        self
    }

    pub fn product(mut self, value: impl Into<String>) -> Self {
        self.product = Some(value.into());
        self
    }

    pub fn offers(
        mut self,
        value: Vec<GetAllOffersforProductByOfferTypeSuccessResponseProductsItemOffersItem>,
    ) -> Self {
        self.offers = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetAllOffersforProductByOfferTypeSuccessResponseProductsItem`].
    pub fn build(
        self,
    ) -> Result<GetAllOffersforProductByOfferTypeSuccessResponseProductsItem, BuildError> {
        Ok(
            GetAllOffersforProductByOfferTypeSuccessResponseProductsItem {
                action: self.action,
                result: self.result,
                product: self.product,
                offers: self.offers,
            },
        )
    }
}
