pub use crate::prelude::*;

/// Response schema for listing subscriptions.
///
/// The `subscriptions` array has two possible shapes depending on whether
/// query parameters were supplied on the request:
///
/// - **No query params** — `subscriptions` is an array of subscription
/// ID strings. Pagination fields (`page`, `limit`, `total`) are absent.
/// - **With one or more filters** (`accountId`, `status`, `event`,
/// `products`, `scope`, `begin`/`end`, `page`, `limit`) — each item is a
/// full subscription object (same shape as `GetASubscriptionResponse`),
/// and the pagination fields are populated.
///
/// Consumers should inspect each `subscriptions[i]` element at runtime
/// and branch on whether it is a string or an object.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GetAllSubscriptionsInstancesResponse {
    /// The action performed by the API call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The result of the API request (e.g., success or error).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    /// Current page number. Only returned when the request included query parameters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    /// Maximum number of results per page. Only returned when the request included query parameters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// The next page number of results, or `null` if no additional pages are available.
    #[serde(rename = "nextPage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_page: Option<i64>,
    /// Total number of subscriptions matching the filter. Only returned when the request included query parameters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<i64>,
    /// Either a list of subscription ID strings (when the call was made
    /// with no query parameters) or a list of full subscription objects
    /// (when the call was made with one or more filter parameters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscriptions: Option<Vec<GetAllSubscriptionsInstancesResponseSubscriptionsItem>>,
}

impl GetAllSubscriptionsInstancesResponse {
    pub fn builder() -> GetAllSubscriptionsInstancesResponseBuilder {
        <GetAllSubscriptionsInstancesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetAllSubscriptionsInstancesResponseBuilder {
    action: Option<String>,
    result: Option<String>,
    page: Option<i64>,
    limit: Option<i64>,
    next_page: Option<i64>,
    total: Option<i64>,
    subscriptions: Option<Vec<GetAllSubscriptionsInstancesResponseSubscriptionsItem>>,
}

impl GetAllSubscriptionsInstancesResponseBuilder {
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

    pub fn subscriptions(
        mut self,
        value: Vec<GetAllSubscriptionsInstancesResponseSubscriptionsItem>,
    ) -> Self {
        self.subscriptions = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetAllSubscriptionsInstancesResponse`].
    pub fn build(self) -> Result<GetAllSubscriptionsInstancesResponse, BuildError> {
        Ok(GetAllSubscriptionsInstancesResponse {
            action: self.action,
            result: self.result,
            page: self.page,
            limit: self.limit,
            next_page: self.next_page,
            total: self.total,
            subscriptions: self.subscriptions,
        })
    }
}
