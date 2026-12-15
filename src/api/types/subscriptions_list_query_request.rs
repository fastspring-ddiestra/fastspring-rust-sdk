pub use crate::prelude::*;

/// Query parameters for list
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SubscriptionsListQueryRequest {
    /// Filter subscriptions by the associated account ID.
    #[serde(rename = "accountId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// Specify the beginning of a date range in yyyy-mm-dd format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin: Option<String>,
    /// Specify the end of a date range in yyyy-mm-dd format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<String>,
    /// Specify the event type to filter results. Valid values include `canceled`, `charged`, `created`, `deactivated`, `trialended`, or `trialstarted`.
    ///
    /// Must be used with the `begin` and `end` parameters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event: Option<ListSubscriptionsRequestEvent>,
    /// Filter subscriptions by specific product IDs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub products: Option<String>,
    /// Specify the scope to filter by `test` or `live` subscriptions. If not provided, both live and test subscriptions are returned by default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<ListSubscriptionsRequestScope>,
    /// Specify the subscription status to filter results. Valid values include `active`, `canceled`, `deactivated`, `overdue`, or `trial`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ListSubscriptionsRequestStatus>,
    /// Specify the page number of results to retrieve. Defaults to 1 if not provided.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    /// Specify the maximum number of results per page. Defaults to 50 if not provided.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl SubscriptionsListQueryRequest {
    pub fn builder() -> SubscriptionsListQueryRequestBuilder {
        <SubscriptionsListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubscriptionsListQueryRequestBuilder {
    account_id: Option<String>,
    begin: Option<String>,
    end: Option<String>,
    event: Option<ListSubscriptionsRequestEvent>,
    products: Option<String>,
    scope: Option<ListSubscriptionsRequestScope>,
    status: Option<ListSubscriptionsRequestStatus>,
    page: Option<i64>,
    limit: Option<i64>,
}

impl SubscriptionsListQueryRequestBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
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

    pub fn event(mut self, value: ListSubscriptionsRequestEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn products(mut self, value: impl Into<String>) -> Self {
        self.products = Some(value.into());
        self
    }

    pub fn scope(mut self, value: ListSubscriptionsRequestScope) -> Self {
        self.scope = Some(value);
        self
    }

    pub fn status(mut self, value: ListSubscriptionsRequestStatus) -> Self {
        self.status = Some(value);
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

    /// Consumes the builder and constructs a [`SubscriptionsListQueryRequest`].
    pub fn build(self) -> Result<SubscriptionsListQueryRequest, BuildError> {
        Ok(SubscriptionsListQueryRequest {
            account_id: self.account_id,
            begin: self.begin,
            end: self.end,
            event: self.event,
            products: self.products,
            scope: self.scope,
            status: self.status,
            page: self.page,
            limit: self.limit,
        })
    }
}
