pub use crate::prelude::*;

/// One entry per product in the request. Each product is created or updated independently, so a
/// single response can mix created and updated products: check `action` on each entry.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateOrUpdateProductsResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub products: Option<Vec<CreateOrUpdateProductsResponseProductsItem>>,
}

impl CreateOrUpdateProductsResponse {
    pub fn builder() -> CreateOrUpdateProductsResponseBuilder {
        <CreateOrUpdateProductsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateOrUpdateProductsResponseBuilder {
    products: Option<Vec<CreateOrUpdateProductsResponseProductsItem>>,
}

impl CreateOrUpdateProductsResponseBuilder {
    pub fn products(mut self, value: Vec<CreateOrUpdateProductsResponseProductsItem>) -> Self {
        self.products = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateOrUpdateProductsResponse`].
    pub fn build(self) -> Result<CreateOrUpdateProductsResponse, BuildError> {
        Ok(CreateOrUpdateProductsResponse {
            products: self.products,
        })
    }
}
