pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QueryResponseResponse {
    /// Total number of matching cancel survey records.
    #[serde(rename = "totalRecords")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_records: Option<i64>,
    /// Number of pages based on totalRecords and page size.
    #[serde(rename = "totalPages")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_pages: Option<i64>,
    /// List of cancel survey responses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub surveys: Option<Vec<QueryResponseResponseSurveysItem>>,
}

impl QueryResponseResponse {
    pub fn builder() -> QueryResponseResponseBuilder {
        <QueryResponseResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryResponseResponseBuilder {
    total_records: Option<i64>,
    total_pages: Option<i64>,
    surveys: Option<Vec<QueryResponseResponseSurveysItem>>,
}

impl QueryResponseResponseBuilder {
    pub fn total_records(mut self, value: i64) -> Self {
        self.total_records = Some(value);
        self
    }

    pub fn total_pages(mut self, value: i64) -> Self {
        self.total_pages = Some(value);
        self
    }

    pub fn surveys(mut self, value: Vec<QueryResponseResponseSurveysItem>) -> Self {
        self.surveys = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryResponseResponse`].
    pub fn build(self) -> Result<QueryResponseResponse, BuildError> {
        Ok(QueryResponseResponse {
            total_records: self.total_records,
            total_pages: self.total_pages,
            surveys: self.surveys,
        })
    }
}
