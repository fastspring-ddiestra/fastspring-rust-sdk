pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QueryResponseRequest {
    /// Start of the query window (ISO 8601 format).
    #[serde(rename = "startDate")]
    #[serde(default)]
    pub start_date: String,
    /// End of the query window (ISO 8601 format).
    #[serde(rename = "endDate")]
    #[serde(default)]
    pub end_date: String,
    /// Optional filter to limit results to a specific product.
    #[serde(rename = "productPath")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_path: Option<String>,
    #[serde(default)]
    pub pagination: QueryResponseRequestPagination,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sorting: Option<QueryResponseRequestSorting>,
}

impl QueryResponseRequest {
    pub fn builder() -> QueryResponseRequestBuilder {
        <QueryResponseRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryResponseRequestBuilder {
    start_date: Option<String>,
    end_date: Option<String>,
    product_path: Option<String>,
    pagination: Option<QueryResponseRequestPagination>,
    sorting: Option<QueryResponseRequestSorting>,
}

impl QueryResponseRequestBuilder {
    pub fn start_date(mut self, value: impl Into<String>) -> Self {
        self.start_date = Some(value.into());
        self
    }

    pub fn end_date(mut self, value: impl Into<String>) -> Self {
        self.end_date = Some(value.into());
        self
    }

    pub fn product_path(mut self, value: impl Into<String>) -> Self {
        self.product_path = Some(value.into());
        self
    }

    pub fn pagination(mut self, value: QueryResponseRequestPagination) -> Self {
        self.pagination = Some(value);
        self
    }

    pub fn sorting(mut self, value: QueryResponseRequestSorting) -> Self {
        self.sorting = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryResponseRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`start_date`](QueryResponseRequestBuilder::start_date)
    /// - [`end_date`](QueryResponseRequestBuilder::end_date)
    /// - [`pagination`](QueryResponseRequestBuilder::pagination)
    pub fn build(self) -> Result<QueryResponseRequest, BuildError> {
        Ok(QueryResponseRequest {
            start_date: self
                .start_date
                .ok_or_else(|| BuildError::missing_field("start_date"))?,
            end_date: self
                .end_date
                .ok_or_else(|| BuildError::missing_field("end_date"))?,
            product_path: self.product_path,
            pagination: self
                .pagination
                .ok_or_else(|| BuildError::missing_field("pagination"))?,
            sorting: self.sorting,
        })
    }
}
