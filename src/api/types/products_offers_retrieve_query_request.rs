pub use crate::prelude::*;

/// Query parameters for retrieve
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ProductsOffersRetrieveQueryRequest {
    /// A specific type of offer available for the product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<RetrieveOffersRequestType>,
}

impl ProductsOffersRetrieveQueryRequest {
    pub fn builder() -> ProductsOffersRetrieveQueryRequestBuilder {
        <ProductsOffersRetrieveQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProductsOffersRetrieveQueryRequestBuilder {
    r#type: Option<RetrieveOffersRequestType>,
}

impl ProductsOffersRetrieveQueryRequestBuilder {
    pub fn r#type(mut self, value: RetrieveOffersRequestType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProductsOffersRetrieveQueryRequest`].
    pub fn build(self) -> Result<ProductsOffersRetrieveQueryRequest, BuildError> {
        Ok(ProductsOffersRetrieveQueryRequest {
            r#type: self.r#type,
        })
    }
}
