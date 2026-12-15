pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PostRevenueAsyncResponseRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<PostRevenueAsyncResponseRequestFilter>,
    /// Columns to include in the revenue report.
    #[serde(rename = "reportColumns")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_columns: Option<Vec<String>>,
    /// Fields used to group or aggregate the data.
    #[serde(rename = "groupBy")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_by: Option<Vec<String>>,
    /// Number of records to return per page.
    #[serde(rename = "pageCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_count: Option<i64>,
    /// Specifies the page number of results to be returned.
    #[serde(rename = "pageNumber")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// Indicates if the report generation was requested asynchronously.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#async: Option<bool>,
    /// List of emails to notify upon job completion.
    #[serde(rename = "notificationEmails")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notification_emails: Option<Vec<String>>,
}

impl PostRevenueAsyncResponseRequest {
    pub fn builder() -> PostRevenueAsyncResponseRequestBuilder {
        <PostRevenueAsyncResponseRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PostRevenueAsyncResponseRequestBuilder {
    filter: Option<PostRevenueAsyncResponseRequestFilter>,
    report_columns: Option<Vec<String>>,
    group_by: Option<Vec<String>>,
    page_count: Option<i64>,
    page_number: Option<i64>,
    r#async: Option<bool>,
    notification_emails: Option<Vec<String>>,
}

impl PostRevenueAsyncResponseRequestBuilder {
    pub fn filter(mut self, value: PostRevenueAsyncResponseRequestFilter) -> Self {
        self.filter = Some(value);
        self
    }

    pub fn report_columns(mut self, value: Vec<String>) -> Self {
        self.report_columns = Some(value);
        self
    }

    pub fn group_by(mut self, value: Vec<String>) -> Self {
        self.group_by = Some(value);
        self
    }

    pub fn page_count(mut self, value: i64) -> Self {
        self.page_count = Some(value);
        self
    }

    pub fn page_number(mut self, value: i64) -> Self {
        self.page_number = Some(value);
        self
    }

    pub fn r#async(mut self, value: bool) -> Self {
        self.r#async = Some(value);
        self
    }

    pub fn notification_emails(mut self, value: Vec<String>) -> Self {
        self.notification_emails = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PostRevenueAsyncResponseRequest`].
    pub fn build(self) -> Result<PostRevenueAsyncResponseRequest, BuildError> {
        Ok(PostRevenueAsyncResponseRequest {
            filter: self.filter,
            report_columns: self.report_columns,
            group_by: self.group_by,
            page_count: self.page_count,
            page_number: self.page_number,
            r#async: self.r#async,
            notification_emails: self.notification_emails,
        })
    }
}
