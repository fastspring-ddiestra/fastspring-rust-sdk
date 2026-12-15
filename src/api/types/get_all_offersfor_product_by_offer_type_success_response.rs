pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetAllOffersforProductByOfferTypeSuccessResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub products: Option<Vec<GetAllOffersforProductByOfferTypeSuccessResponseProductsItem>>,
}

impl GetAllOffersforProductByOfferTypeSuccessResponse {
    pub fn builder() -> GetAllOffersforProductByOfferTypeSuccessResponseBuilder {
        <GetAllOffersforProductByOfferTypeSuccessResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetAllOffersforProductByOfferTypeSuccessResponseBuilder {
    products: Option<Vec<GetAllOffersforProductByOfferTypeSuccessResponseProductsItem>>,
}

impl GetAllOffersforProductByOfferTypeSuccessResponseBuilder {
    pub fn products(
        mut self,
        value: Vec<GetAllOffersforProductByOfferTypeSuccessResponseProductsItem>,
    ) -> Self {
        self.products = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetAllOffersforProductByOfferTypeSuccessResponse`].
    pub fn build(self) -> Result<GetAllOffersforProductByOfferTypeSuccessResponse, BuildError> {
        Ok(GetAllOffersforProductByOfferTypeSuccessResponse {
            products: self.products,
        })
    }
}
