pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PostSubscriptionSyncResponse {
    /// Total number of rows in the report, across all pages.
    #[serde(rename = "totalRows")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_rows: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report: Option<Vec<PostSubscriptionSyncResponseReportItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request: Option<PostSubscriptionSyncResponseRequest>,
}

impl PostSubscriptionSyncResponse {
    pub fn builder() -> PostSubscriptionSyncResponseBuilder {
        <PostSubscriptionSyncResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PostSubscriptionSyncResponseBuilder {
    total_rows: Option<i64>,
    report: Option<Vec<PostSubscriptionSyncResponseReportItem>>,
    request: Option<PostSubscriptionSyncResponseRequest>,
}

impl PostSubscriptionSyncResponseBuilder {
    pub fn total_rows(mut self, value: i64) -> Self {
        self.total_rows = Some(value);
        self
    }

    pub fn report(mut self, value: Vec<PostSubscriptionSyncResponseReportItem>) -> Self {
        self.report = Some(value);
        self
    }

    pub fn request(mut self, value: PostSubscriptionSyncResponseRequest) -> Self {
        self.request = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PostSubscriptionSyncResponse`].
    pub fn build(self) -> Result<PostSubscriptionSyncResponse, BuildError> {
        Ok(PostSubscriptionSyncResponse {
            total_rows: self.total_rows,
            report: self.report,
            request: self.request,
        })
    }
}
