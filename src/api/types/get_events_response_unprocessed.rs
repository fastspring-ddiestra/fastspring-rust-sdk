pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetEventsResponseUnprocessed {
    /// The action performed by the API.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The result of the action (e.g., success or error).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    /// Current page of results, if pagination is used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    /// Maximum number of results per page, if pagination is used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// The next page number of results returned.
    #[serde(rename = "nextPage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_page: Option<i64>,
    /// Total number of events returned in the response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<i64>,
    /// List of events returned by the API.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<Vec<GetEventsResponseUnprocessedEventsItem>>,
    /// Detailed data related to each event, repeating the structure of the 'events' object.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Vec<GetEventsResponseUnprocessedDataItem>>,
    /// Indicates if there are more results available. The response will return up to 25 unique events. If there are more than 25 results, the return contains a "more" attribute.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub more: Option<bool>,
}

impl GetEventsResponseUnprocessed {
    pub fn builder() -> GetEventsResponseUnprocessedBuilder {
        <GetEventsResponseUnprocessedBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetEventsResponseUnprocessedBuilder {
    action: Option<String>,
    result: Option<String>,
    page: Option<i64>,
    limit: Option<i64>,
    next_page: Option<i64>,
    total: Option<i64>,
    events: Option<Vec<GetEventsResponseUnprocessedEventsItem>>,
    data: Option<Vec<GetEventsResponseUnprocessedDataItem>>,
    more: Option<bool>,
}

impl GetEventsResponseUnprocessedBuilder {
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

    pub fn next_page(mut self, value: i64) -> Self {
        self.next_page = Some(value);
        self
    }

    pub fn total(mut self, value: i64) -> Self {
        self.total = Some(value);
        self
    }

    pub fn events(mut self, value: Vec<GetEventsResponseUnprocessedEventsItem>) -> Self {
        self.events = Some(value);
        self
    }

    pub fn data(mut self, value: Vec<GetEventsResponseUnprocessedDataItem>) -> Self {
        self.data = Some(value);
        self
    }

    pub fn more(mut self, value: bool) -> Self {
        self.more = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetEventsResponseUnprocessed`].
    pub fn build(self) -> Result<GetEventsResponseUnprocessed, BuildError> {
        Ok(GetEventsResponseUnprocessed {
            action: self.action,
            result: self.result,
            page: self.page,
            limit: self.limit,
            next_page: self.next_page,
            total: self.total,
            events: self.events,
            data: self.data,
            more: self.more,
        })
    }
}
