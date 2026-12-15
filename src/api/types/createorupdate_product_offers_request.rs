pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateorupdateProductOffersRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub products: Option<Vec<CreateorupdateProductOffersRequestProductsItem>>,
}

impl CreateorupdateProductOffersRequest {
    pub fn builder() -> CreateorupdateProductOffersRequestBuilder {
        <CreateorupdateProductOffersRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateorupdateProductOffersRequestBuilder {
    products: Option<Vec<CreateorupdateProductOffersRequestProductsItem>>,
}

impl CreateorupdateProductOffersRequestBuilder {
    pub fn products(mut self, value: Vec<CreateorupdateProductOffersRequestProductsItem>) -> Self {
        self.products = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateorupdateProductOffersRequest`].
    pub fn build(self) -> Result<CreateorupdateProductOffersRequest, BuildError> {
        Ok(CreateorupdateProductOffersRequest {
            products: self.products,
        })
    }
}
