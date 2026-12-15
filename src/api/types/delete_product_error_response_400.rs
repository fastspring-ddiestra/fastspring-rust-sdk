pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DeleteProductErrorResponse400 {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub products: Option<Vec<DeleteProductErrorResponse400ProductsItem>>,
}

impl DeleteProductErrorResponse400 {
    pub fn builder() -> DeleteProductErrorResponse400Builder {
        <DeleteProductErrorResponse400Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeleteProductErrorResponse400Builder {
    products: Option<Vec<DeleteProductErrorResponse400ProductsItem>>,
}

impl DeleteProductErrorResponse400Builder {
    pub fn products(mut self, value: Vec<DeleteProductErrorResponse400ProductsItem>) -> Self {
        self.products = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DeleteProductErrorResponse400`].
    pub fn build(self) -> Result<DeleteProductErrorResponse400, BuildError> {
        Ok(DeleteProductErrorResponse400 {
            products: self.products,
        })
    }
}
