pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CreateoneormorenewproductsRequest {
    #[serde(default)]
    pub products: Vec<CreateoneormorenewproductsRequestProductsItem>,
}

impl CreateoneormorenewproductsRequest {
    pub fn builder() -> CreateoneormorenewproductsRequestBuilder {
        <CreateoneormorenewproductsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateoneormorenewproductsRequestBuilder {
    products: Option<Vec<CreateoneormorenewproductsRequestProductsItem>>,
}

impl CreateoneormorenewproductsRequestBuilder {
    pub fn products(mut self, value: Vec<CreateoneormorenewproductsRequestProductsItem>) -> Self {
        self.products = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateoneormorenewproductsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`products`](CreateoneormorenewproductsRequestBuilder::products)
    pub fn build(self) -> Result<CreateoneormorenewproductsRequest, BuildError> {
        Ok(CreateoneormorenewproductsRequest {
            products: self
                .products
                .ok_or_else(|| BuildError::missing_field("products"))?,
        })
    }
}
