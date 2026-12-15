pub use crate::prelude::*;

/// Flattened response structure used when retrieving group details via GET.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CoTermDetailResponse {
    /// The action performed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The result of the operation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    /// Unique identifier for the co-term group.
    #[serde(rename = "coTermGroupId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub co_term_group_id: Option<String>,
    /// Display name of the group.
    #[serde(rename = "displayName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Account ID associated with the group.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    /// The ID of the order that initiated the group.
    #[serde(rename = "initialOrder")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initial_order: Option<String>,
    /// Timestamp of the next billing period start.
    #[serde(rename = "nextPeriodDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_period_date: Option<i64>,
    /// Human-readable display of the next billing date.
    #[serde(rename = "nextPeriodDateDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_period_date_display: Option<String>,
    /// ISO8601 formatted string of the next billing date.
    #[serde(rename = "nextPeriodDateDisplayISO8601")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_period_date_display_iso8601: Option<String>,
    #[serde(rename = "groupingCriteria")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grouping_criteria: Option<GroupingCriteria>,
    /// List of subscriptions currently in the group.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscriptions: Option<Vec<SubscriptionDetail>>,
}

impl CoTermDetailResponse {
    pub fn builder() -> CoTermDetailResponseBuilder {
        <CoTermDetailResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CoTermDetailResponseBuilder {
    action: Option<String>,
    result: Option<String>,
    co_term_group_id: Option<String>,
    display_name: Option<String>,
    account: Option<String>,
    initial_order: Option<String>,
    next_period_date: Option<i64>,
    next_period_date_display: Option<String>,
    next_period_date_display_iso8601: Option<String>,
    grouping_criteria: Option<GroupingCriteria>,
    subscriptions: Option<Vec<SubscriptionDetail>>,
}

impl CoTermDetailResponseBuilder {
    pub fn action(mut self, value: impl Into<String>) -> Self {
        self.action = Some(value.into());
        self
    }

    pub fn result(mut self, value: impl Into<String>) -> Self {
        self.result = Some(value.into());
        self
    }

    pub fn co_term_group_id(mut self, value: impl Into<String>) -> Self {
        self.co_term_group_id = Some(value.into());
        self
    }

    pub fn display_name(mut self, value: impl Into<String>) -> Self {
        self.display_name = Some(value.into());
        self
    }

    pub fn account(mut self, value: impl Into<String>) -> Self {
        self.account = Some(value.into());
        self
    }

    pub fn initial_order(mut self, value: impl Into<String>) -> Self {
        self.initial_order = Some(value.into());
        self
    }

    pub fn next_period_date(mut self, value: i64) -> Self {
        self.next_period_date = Some(value);
        self
    }

    pub fn next_period_date_display(mut self, value: impl Into<String>) -> Self {
        self.next_period_date_display = Some(value.into());
        self
    }

    pub fn next_period_date_display_iso8601(mut self, value: impl Into<String>) -> Self {
        self.next_period_date_display_iso8601 = Some(value.into());
        self
    }

    pub fn grouping_criteria(mut self, value: GroupingCriteria) -> Self {
        self.grouping_criteria = Some(value);
        self
    }

    pub fn subscriptions(mut self, value: Vec<SubscriptionDetail>) -> Self {
        self.subscriptions = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CoTermDetailResponse`].
    pub fn build(self) -> Result<CoTermDetailResponse, BuildError> {
        Ok(CoTermDetailResponse {
            action: self.action,
            result: self.result,
            co_term_group_id: self.co_term_group_id,
            display_name: self.display_name,
            account: self.account,
            initial_order: self.initial_order,
            next_period_date: self.next_period_date,
            next_period_date_display: self.next_period_date_display,
            next_period_date_display_iso8601: self.next_period_date_display_iso8601,
            grouping_criteria: self.grouping_criteria,
            subscriptions: self.subscriptions,
        })
    }
}
