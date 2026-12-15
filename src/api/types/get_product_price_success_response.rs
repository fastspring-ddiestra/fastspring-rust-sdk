pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GetProductPriceSuccessResponse {
    /// The current page number of results.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    /// The number of items per page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub products: Option<Vec<GetProductPriceSuccessResponseProductsItem>>,
}

impl GetProductPriceSuccessResponse {
    pub fn builder() -> GetProductPriceSuccessResponseBuilder {
        <GetProductPriceSuccessResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetProductPriceSuccessResponseBuilder {
    page: Option<i64>,
    limit: Option<i64>,
    products: Option<Vec<GetProductPriceSuccessResponseProductsItem>>,
}

impl GetProductPriceSuccessResponseBuilder {
    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn products(mut self, value: Vec<GetProductPriceSuccessResponseProductsItem>) -> Self {
        self.products = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetProductPriceSuccessResponse`].
    pub fn build(self) -> Result<GetProductPriceSuccessResponse, BuildError> {
        Ok(GetProductPriceSuccessResponse {
            page: self.page,
            limit: self.limit,
            products: self.products,
        })
    }
}
