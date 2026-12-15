pub use crate::prelude::*;

/// Query parameters for retrieve
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SubscriptionsRetrieveQueryRequest {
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
    /// Must be used with the `begin` and `end` parameters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event: Option<RetrieveSubscriptionsRequestEvent>,
    /// Filter subscriptions by specific product IDs. Use commas to separate multiple values.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub products: Option<String>,
    /// Specify the scope to filter by `test` or `live` subscriptions. If not provided, both live and test subscriptions are returned by default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<RetrieveSubscriptionsRequestScope>,
    /// Specify the subscription status to filter results. Valid values include `active`, `canceled`, `deactivated`, `overdue`, or `trial`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<RetrieveSubscriptionsRequestStatus>,
}

impl SubscriptionsRetrieveQueryRequest {
    pub fn builder() -> SubscriptionsRetrieveQueryRequestBuilder {
        <SubscriptionsRetrieveQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubscriptionsRetrieveQueryRequestBuilder {
    account_id: Option<String>,
    begin: Option<String>,
    end: Option<String>,
    event: Option<RetrieveSubscriptionsRequestEvent>,
    products: Option<String>,
    scope: Option<RetrieveSubscriptionsRequestScope>,
    status: Option<RetrieveSubscriptionsRequestStatus>,
}

impl SubscriptionsRetrieveQueryRequestBuilder {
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

    pub fn event(mut self, value: RetrieveSubscriptionsRequestEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn products(mut self, value: impl Into<String>) -> Self {
        self.products = Some(value.into());
        self
    }

    pub fn scope(mut self, value: RetrieveSubscriptionsRequestScope) -> Self {
        self.scope = Some(value);
        self
    }

    pub fn status(mut self, value: RetrieveSubscriptionsRequestStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SubscriptionsRetrieveQueryRequest`].
    pub fn build(self) -> Result<SubscriptionsRetrieveQueryRequest, BuildError> {
        Ok(SubscriptionsRetrieveQueryRequest {
            account_id: self.account_id,
            begin: self.begin,
            end: self.end,
            event: self.event,
            products: self.products,
            scope: self.scope,
            status: self.status,
        })
    }
}
