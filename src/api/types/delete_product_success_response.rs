pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DeleteProductSuccessResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub products: Option<Vec<DeleteProductSuccessResponseProductsItem>>,
}

impl DeleteProductSuccessResponse {
    pub fn builder() -> DeleteProductSuccessResponseBuilder {
        <DeleteProductSuccessResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeleteProductSuccessResponseBuilder {
    products: Option<Vec<DeleteProductSuccessResponseProductsItem>>,
}

impl DeleteProductSuccessResponseBuilder {
    pub fn products(mut self, value: Vec<DeleteProductSuccessResponseProductsItem>) -> Self {
        self.products = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DeleteProductSuccessResponse`].
    pub fn build(self) -> Result<DeleteProductSuccessResponse, BuildError> {
        Ok(DeleteProductSuccessResponse {
            products: self.products,
        })
    }
}
