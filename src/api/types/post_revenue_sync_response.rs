pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PostRevenueSyncResponse {
    /// Total number of rows in the report, across all pages.
    #[serde(rename = "totalRows")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_rows: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report: Option<Vec<PostRevenueSyncResponseReportItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request: Option<PostRevenueSyncResponseRequest>,
}

impl PostRevenueSyncResponse {
    pub fn builder() -> PostRevenueSyncResponseBuilder {
        <PostRevenueSyncResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PostRevenueSyncResponseBuilder {
    total_rows: Option<i64>,
    report: Option<Vec<PostRevenueSyncResponseReportItem>>,
    request: Option<PostRevenueSyncResponseRequest>,
}

impl PostRevenueSyncResponseBuilder {
    pub fn total_rows(mut self, value: i64) -> Self {
        self.total_rows = Some(value);
        self
    }

    pub fn report(mut self, value: Vec<PostRevenueSyncResponseReportItem>) -> Self {
        self.report = Some(value);
        self
    }

    pub fn request(mut self, value: PostRevenueSyncResponseRequest) -> Self {
        self.request = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PostRevenueSyncResponse`].
    pub fn build(self) -> Result<PostRevenueSyncResponse, BuildError> {
        Ok(PostRevenueSyncResponse {
            total_rows: self.total_rows,
            report: self.report,
            request: self.request,
        })
    }
}
