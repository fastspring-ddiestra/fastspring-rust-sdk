pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetProductsOffersErrorResponse400ProductsItemError {
    /// The error message indicating the specific problem.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
}

impl GetProductsOffersErrorResponse400ProductsItemError {
    pub fn builder() -> GetProductsOffersErrorResponse400ProductsItemErrorBuilder {
        <GetProductsOffersErrorResponse400ProductsItemErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetProductsOffersErrorResponse400ProductsItemErrorBuilder {
    product: Option<String>,
}

impl GetProductsOffersErrorResponse400ProductsItemErrorBuilder {
    pub fn product(mut self, value: impl Into<String>) -> Self {
        self.product = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetProductsOffersErrorResponse400ProductsItemError`].
    pub fn build(self) -> Result<GetProductsOffersErrorResponse400ProductsItemError, BuildError> {
        Ok(GetProductsOffersErrorResponse400ProductsItemError {
            product: self.product,
        })
    }
}
