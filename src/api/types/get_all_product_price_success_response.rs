pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GetAllProductPriceSuccessResponse {
    /// The current page number of results.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    /// The number of items per page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// The next page number of results returned.
    #[serde(rename = "nextPage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_page: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub products: Option<Vec<GetAllProductPriceSuccessResponseProductsItem>>,
}

impl GetAllProductPriceSuccessResponse {
    pub fn builder() -> GetAllProductPriceSuccessResponseBuilder {
        <GetAllProductPriceSuccessResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetAllProductPriceSuccessResponseBuilder {
    page: Option<i64>,
    limit: Option<i64>,
    next_page: Option<i64>,
    products: Option<Vec<GetAllProductPriceSuccessResponseProductsItem>>,
}

impl GetAllProductPriceSuccessResponseBuilder {
    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn next_page(mut self, value: i64) -> Self {
        self.next_page = Some(value);
        self
    }

    pub fn products(mut self, value: Vec<GetAllProductPriceSuccessResponseProductsItem>) -> Self {
        self.products = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetAllProductPriceSuccessResponse`].
    pub fn build(self) -> Result<GetAllProductPriceSuccessResponse, BuildError> {
        Ok(GetAllProductPriceSuccessResponse {
            page: self.page,
            limit: self.limit,
            next_page: self.next_page,
            products: self.products,
        })
    }
}
