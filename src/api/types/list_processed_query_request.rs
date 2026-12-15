pub use crate::prelude::*;

/// Query parameters for listProcessed
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListProcessedQueryRequest {
    /// The number of days for which the data is requested, with a maximum of 30 days. The /events endpoint does not return events that are more than 30 days old. Send either `days` or `begin`; when `days` is present it takes precedence and `begin`/`end` are ignored. Without either, the API returns 200 with `result` `error` ("Begin required.").
    #[serde(skip_serializing_if = "Option::is_none")]
    pub days: Option<i64>,
    /// Filter boundary date. Accepts two formats:
    /// - Date string: YYYY-MM-DD (e.g., 2025-01-15)
    /// - Epoch milliseconds: Unix timestamp in milliseconds (e.g., 1705276800000)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin: Option<String>,
    /// Filter boundary date. Accepts two formats:
    /// - Date string: YYYY-MM-DD (e.g., 2025-01-15)
    /// - Epoch milliseconds: Unix timestamp in milliseconds (e.g., 1705276800000)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<String>,
    /// Filter events by webhook endpoint ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook: Option<String>,
}

impl ListProcessedQueryRequest {
    pub fn builder() -> ListProcessedQueryRequestBuilder {
        <ListProcessedQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListProcessedQueryRequestBuilder {
    days: Option<i64>,
    begin: Option<String>,
    end: Option<String>,
    webhook: Option<String>,
}

impl ListProcessedQueryRequestBuilder {
    pub fn days(mut self, value: i64) -> Self {
        self.days = Some(value);
        self
    }

    pub fn begin(mut self, value: impl Into<String>) -> Self {
        self.begin = Some(value.into());
        self
    }

    pub fn end(mut self, value: impl Into<String>) -> Self {
        self.end = Some(value.into());
        self
    }

    pub fn webhook(mut self, value: impl Into<String>) -> Self {
        self.webhook = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ListProcessedQueryRequest`].
    pub fn build(self) -> Result<ListProcessedQueryRequest, BuildError> {
        Ok(ListProcessedQueryRequest {
            days: self.days,
            begin: self.begin,
            end: self.end,
            webhook: self.webhook,
        })
    }
}
