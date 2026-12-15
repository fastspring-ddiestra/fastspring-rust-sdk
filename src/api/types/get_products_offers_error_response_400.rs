pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetProductsOffersErrorResponse400 {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub products: Option<Vec<GetProductsOffersErrorResponse400ProductsItem>>,
}

impl GetProductsOffersErrorResponse400 {
    pub fn builder() -> GetProductsOffersErrorResponse400Builder {
        <GetProductsOffersErrorResponse400Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetProductsOffersErrorResponse400Builder {
    products: Option<Vec<GetProductsOffersErrorResponse400ProductsItem>>,
}

impl GetProductsOffersErrorResponse400Builder {
    pub fn products(mut self, value: Vec<GetProductsOffersErrorResponse400ProductsItem>) -> Self {
        self.products = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetProductsOffersErrorResponse400`].
    pub fn build(self) -> Result<GetProductsOffersErrorResponse400, BuildError> {
        Ok(GetProductsOffersErrorResponse400 {
            products: self.products,
        })
    }
}
