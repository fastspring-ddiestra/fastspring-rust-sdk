pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GetProductsByPth {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub products: Option<Vec<GetProductsByPthProductsItem>>,
}

impl GetProductsByPth {
    pub fn builder() -> GetProductsByPthBuilder {
        <GetProductsByPthBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetProductsByPthBuilder {
    products: Option<Vec<GetProductsByPthProductsItem>>,
}

impl GetProductsByPthBuilder {
    pub fn products(mut self, value: Vec<GetProductsByPthProductsItem>) -> Self {
        self.products = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetProductsByPth`].
    pub fn build(self) -> Result<GetProductsByPth, BuildError> {
        Ok(GetProductsByPth {
            products: self.products,
        })
    }
}
