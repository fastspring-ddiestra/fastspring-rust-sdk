pub use crate::prelude::*;

/// Wrapper object for preview results with pagination and pricing mode metadata.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TaxResponse {
    /// Action identifier for the operation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// Outcome of the operation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    /// Current page number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    /// Page size limit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Total number of items across all result pages.
    #[serde(rename = "totalItems")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_items: Option<i64>,
    /// Total number of pages available.
    #[serde(rename = "totalPages")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_pages: Option<i64>,
    /// Pricing mode used when previewing totals.
    #[serde(rename = "priceMode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_mode: Option<String>,
    /// Per-region results corresponding to request groups.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub results: Option<Vec<TaxResult>>,
}

impl TaxResponse {
    pub fn builder() -> TaxResponseBuilder {
        <TaxResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TaxResponseBuilder {
    action: Option<String>,
    result: Option<String>,
    page: Option<i64>,
    limit: Option<i64>,
    total_items: Option<i64>,
    total_pages: Option<i64>,
    price_mode: Option<String>,
    results: Option<Vec<TaxResult>>,
}

impl TaxResponseBuilder {
    pub fn action(mut self, value: impl Into<String>) -> Self {
        self.action = Some(value.into());
        self
    }

    pub fn result(mut self, value: impl Into<String>) -> Self {
        self.result = Some(value.into());
        self
    }

    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn total_items(mut self, value: i64) -> Self {
        self.total_items = Some(value);
        self
    }

    pub fn total_pages(mut self, value: i64) -> Self {
        self.total_pages = Some(value);
        self
    }

    pub fn price_mode(mut self, value: impl Into<String>) -> Self {
        self.price_mode = Some(value.into());
        self
    }

    pub fn results(mut self, value: Vec<TaxResult>) -> Self {
        self.results = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TaxResponse`].
    pub fn build(self) -> Result<TaxResponse, BuildError> {
        Ok(TaxResponse {
            action: self.action,
            result: self.result,
            page: self.page,
            limit: self.limit,
            total_items: self.total_items,
            total_pages: self.total_pages,
            price_mode: self.price_mode,
            results: self.results,
        })
    }
}
