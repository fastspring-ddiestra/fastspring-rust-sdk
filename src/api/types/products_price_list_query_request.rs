pub use crate::prelude::*;

/// Query parameters for list
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ProductsPriceListQueryRequest {
    /// The country for which the product price is being requested. This helps filter pricing based on the country's specific pricing rules or regional offers (e.g., "US", "DE").
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// The currency in which the product price should be displayed. This allows the system to return the price in a specific currency (e.g., "USD", "EUR").
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Limits the number of objects returned per page (default limit is 50).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Specifies the page number of results to be returned; used together with limit to control pagination.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
}

impl ProductsPriceListQueryRequest {
    pub fn builder() -> ProductsPriceListQueryRequestBuilder {
        <ProductsPriceListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProductsPriceListQueryRequestBuilder {
    country: Option<String>,
    currency: Option<String>,
    limit: Option<i64>,
    page: Option<i64>,
}

impl ProductsPriceListQueryRequestBuilder {
    pub fn country(mut self, value: impl Into<String>) -> Self {
        self.country = Some(value.into());
        self
    }

    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProductsPriceListQueryRequest`].
    pub fn build(self) -> Result<ProductsPriceListQueryRequest, BuildError> {
        Ok(ProductsPriceListQueryRequest {
            country: self.country,
            currency: self.currency,
            limit: self.limit,
            page: self.page,
        })
    }
}
