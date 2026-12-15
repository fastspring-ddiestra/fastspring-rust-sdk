pub use crate::prelude::*;

/// Query parameters for retrieve
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ProductsPriceRetrieveQueryRequest {
    /// The country for which the product price is being requested. This helps filter pricing based on the country's specific pricing rules or regional offers (e.g., "US", "DE").
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// The currency in which the product price should be displayed. This allows the system to return the price in a specific currency (e.g., "USD", "EUR").
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
}

impl ProductsPriceRetrieveQueryRequest {
    pub fn builder() -> ProductsPriceRetrieveQueryRequestBuilder {
        <ProductsPriceRetrieveQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProductsPriceRetrieveQueryRequestBuilder {
    country: Option<String>,
    currency: Option<String>,
}

impl ProductsPriceRetrieveQueryRequestBuilder {
    pub fn country(mut self, value: impl Into<String>) -> Self {
        self.country = Some(value.into());
        self
    }

    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ProductsPriceRetrieveQueryRequest`].
    pub fn build(self) -> Result<ProductsPriceRetrieveQueryRequest, BuildError> {
        Ok(ProductsPriceRetrieveQueryRequest {
            country: self.country,
            currency: self.currency,
        })
    }
}
