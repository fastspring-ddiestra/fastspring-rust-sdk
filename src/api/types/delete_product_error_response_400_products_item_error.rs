pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DeleteProductErrorResponse400ProductsItemError {
    /// The error message indicating the specific problem.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
}

impl DeleteProductErrorResponse400ProductsItemError {
    pub fn builder() -> DeleteProductErrorResponse400ProductsItemErrorBuilder {
        <DeleteProductErrorResponse400ProductsItemErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeleteProductErrorResponse400ProductsItemErrorBuilder {
    product: Option<String>,
}

impl DeleteProductErrorResponse400ProductsItemErrorBuilder {
    pub fn product(mut self, value: impl Into<String>) -> Self {
        self.product = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DeleteProductErrorResponse400ProductsItemError`].
    pub fn build(self) -> Result<DeleteProductErrorResponse400ProductsItemError, BuildError> {
        Ok(DeleteProductErrorResponse400ProductsItemError {
            product: self.product,
        })
    }
}
